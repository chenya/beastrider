//! The stage: one level the run crosses from left to right, with encounters that lock the screen
//! until their waves are cleared, and Stage Clear after the last (M6a).
//!
//! The rules are pure and unit-tested without the engine: [`StageProgress`] says where the camera
//! may go, when an encounter locks, what clearing it leads to, when the GO sign shows and where
//! F10 jumps; [`merge`] says what an F5 reload changes. The [`Stage`] node only reads the players,
//! moves the [`StageCamera`], hands an encounter's waves to the [`WaveDirector`] and tells the
//! [`RunTracker`] when the stage is cleared. It lives in the scene, so the restart's scene reload
//! starts it afresh at the stage's left edge.

use godot::classes::{INode, Node, Node2D};
use godot::prelude::*;

use crate::enemy::Enemy;
use crate::fighter::Team;
use crate::hero::Hero;
use crate::hit_stop::HitStopTimer;
use crate::run::RunTracker;
use crate::stage_camera::StageCamera;
use crate::tuning::{EncounterSpec, StageTuning};
use crate::tuning_store::TuningStore;
use crate::view::ViewSpan;
use crate::wave_director::WaveDirector;

/// Where the `Tuning` autoload lives in the scene tree.
const TUNING_PATH: &str = "/root/Tuning";

/// Where the `HitStop` autoload lives in the scene tree.
const HIT_STOP_PATH: &str = "/root/HitStop";

/// Where the `Run` autoload lives in the scene tree.
const RUN_PATH: &str = "/root/Run";

/// Where the stage is (data-model "StageState"). Every match on it is exhaustive.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StageState {
    /// The camera follows the players; `last_cleared` is the encounter most recently cleared.
    Travelling {
        /// The index of the encounter most recently cleared, if any.
        last_cleared: Option<usize>,
    },
    /// The screen is locked while this encounter's waves run.
    Locked {
        /// The locked encounter's index.
        encounter: usize,
    },
    /// The final encounter is cleared (or nothing is left ahead after a reload).
    Finished,
}

/// What GDScript sees of [`StageState`], without the data: exported as an integer.
#[derive(GodotConvert, Debug, Clone, Copy, PartialEq, Eq)]
#[godot(via = i64)]
pub enum StageStatus {
    /// The camera follows the players.
    Travelling = 0,
    /// An encounter is locked.
    Locked = 1,
    /// The stage is over.
    Finished = 2,
}

impl From<StageState> for StageStatus {
    fn from(state: StageState) -> Self {
        match state {
            StageState::Travelling { .. } => Self::Travelling,
            StageState::Locked { .. } => Self::Locked,
            StageState::Finished => Self::Finished,
        }
    }
}

/// The stage values in use: a copy taken at the start of the run and merged on each reload.
#[derive(Debug, Clone, PartialEq)]
pub struct StagePlan {
    /// The single values: length, camera, potion margin, GO distance.
    pub tuning: StageTuning,
    /// The encounters, left to right.
    pub encounters: Vec<EncounterSpec>,
    /// The `Tuning` revision these came from.
    pub revision: i64,
}

/// What a step of the stage rule asks the node to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StageEvent {
    /// Nothing.
    None,
    /// This encounter locked: hand its waves to the director.
    Locked(usize),
    /// This encounter's waves are done; `finished` if it was the last.
    Cleared {
        /// The cleared encounter's index.
        index: usize,
        /// Whether the stage is now finished.
        finished: bool,
    },
    /// Nothing is left ahead after a reload: the stage is finished.
    Finished,
}

/// The stage's progress: its state, how many encounters were reached (locked or cleared) and
/// where the last lock held the camera.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StageProgress {
    state: StageState,
    reached: usize,
    /// The camera's left edge while the last encounter was locked; the GO sign counts from here.
    last_lock_x: f32,
}

impl Default for StageProgress {
    fn default() -> Self {
        Self::new()
    }
}

impl StageProgress {
    /// The start of a run: travelling, nothing reached.
    pub fn new() -> Self {
        Self {
            state: StageState::Travelling { last_cleared: None },
            reached: 0,
            last_lock_x: 0.0,
        }
    }

    /// Where the stage is.
    pub fn state(&self) -> StageState {
        self.state
    }

    /// Encounters locked or cleared so far.
    pub fn reached(&self) -> usize {
        self.reached
    }

    /// The next encounter to lock while travelling; `None` while locked, finished, or with
    /// nothing left ahead.
    pub fn next_encounter(&self, plan: &StagePlan) -> Option<usize> {
        match self.state {
            StageState::Travelling { .. } => {
                (self.reached < plan.encounters.len()).then_some(self.reached)
            }
            StageState::Locked { .. } | StageState::Finished => None,
        }
    }

    /// How far right the camera may go this tick: the next encounter's `x` (never past the stage's
    /// end, never behind the camera) while travelling; where it stands while locked or finished.
    pub fn ceiling(&self, plan: &StagePlan, camera_x: f32, width: f32) -> f32 {
        let stage_end = plan.tuning.stage_length() - width;
        match self.state {
            // Never behind the camera: an encounter a reload moved back holds it where it is.
            StageState::Travelling { .. } => self
                .next_encounter(plan)
                .map_or(stage_end, |next| plan.encounters[next].x.min(stage_end))
                .max(camera_x),
            StageState::Locked { .. } | StageState::Finished => camera_x,
        }
    }

    /// After the camera moved to `camera_x`: locks the next encounter once the camera has reached
    /// it (at `max(x, camera x)`: an encounter a reload moved behind the camera locks where the
    /// camera stands), or finishes the stage if nothing is left ahead.
    pub fn after_camera(&mut self, plan: &StagePlan, camera_x: f32) -> StageEvent {
        match self.state {
            StageState::Travelling { .. } => match self.next_encounter(plan) {
                Some(next) if camera_x >= plan.encounters[next].x => {
                    self.state = StageState::Locked { encounter: next };
                    self.reached += 1;
                    self.last_lock_x = camera_x;
                    StageEvent::Locked(next)
                }
                Some(_) => StageEvent::None,
                None => {
                    self.state = StageState::Finished;
                    StageEvent::Finished
                }
            },
            StageState::Locked { .. } | StageState::Finished => StageEvent::None,
        }
    }

    /// The director's `waves_finished`: the locked encounter is cleared; travelling again, or
    /// finished if none is left ahead. Nothing while not locked.
    pub fn waves_finished(&mut self, plan: &StagePlan) -> StageEvent {
        match self.state {
            StageState::Locked { encounter } => {
                let finished = self.reached >= plan.encounters.len();
                self.state = if finished {
                    StageState::Finished
                } else {
                    StageState::Travelling {
                        last_cleared: Some(encounter),
                    }
                };
                StageEvent::Cleared {
                    index: encounter,
                    finished,
                }
            }
            StageState::Travelling { .. } | StageState::Finished => StageEvent::None,
        }
    }

    /// Whether the GO sign shows: after a clear, until the camera has moved `go_sign_distance`
    /// past where that encounter held it.
    pub fn is_go_shown(&self, plan: &StagePlan, camera_x: f32) -> bool {
        match self.state {
            StageState::Travelling {
                last_cleared: Some(_),
            } => camera_x < self.last_lock_x + plan.tuning.go_sign_distance(),
            StageState::Travelling { last_cleared: None }
            | StageState::Locked { .. }
            | StageState::Finished => false,
        }
    }

    /// F10: where the camera and the players go to reach the next encounter, `(camera x, player
    /// x)`; `None` while locked, finished or with nothing ahead. The players stand `camera_lead`
    /// right of the camera's left edge, kept on that screen by `half_width` (the caller clamps the
    /// depth), so the encounter locks on the next tick.
    pub fn skip_target(&self, plan: &StagePlan, width: f32, half_width: f32) -> Option<(f32, f32)> {
        let next = self.next_encounter(plan)?;
        let camera_x = plan.encounters[next].x;
        let view = ViewSpan::new(camera_x, width);
        let player_x = view.clamp_x(camera_x + plan.tuning.camera_lead(), half_width);
        Some((camera_x, player_x))
    }
}

/// An F5 reload, applied to `plan` with `reached` encounters reached (research R8): those keep
/// their old entries; later ones come from `encounters` at the same index; every single value
/// takes its new number. A new list shorter than `reached` leaves nothing ahead.
pub fn merge(
    plan: &StagePlan,
    reached: usize,
    tuning: StageTuning,
    encounters: &[EncounterSpec],
    revision: i64,
) -> StagePlan {
    let mut kept: Vec<EncounterSpec> = plan.encounters.iter().take(reached).cloned().collect();
    kept.extend(encounters.iter().skip(reached).cloned());
    StagePlan {
        tuning,
        encounters: kept,
        revision,
    }
}

/// Where the camera aims: `lead` left of the rightmost living player, or where it stands
/// (`current`) with none alive.
pub fn camera_target(players_x: &[f32], lead: f32, current: f32) -> f32 {
    players_x
        .iter()
        .copied()
        .reduce(f32::max)
        .map_or(current, |rightmost| rightmost - lead)
}

/// Runs the stage. See the module documentation. If its exports or the autoloads are missing, it
/// reports one error and does nothing.
#[derive(GodotClass)]
#[class(base = Node)]
pub struct Stage {
    /// The stage's camera. Set in the editor.
    #[export]
    camera: Option<Gd<StageCamera>>,
    /// The director, in finite mode, that runs each encounter's waves. Set in the editor.
    #[export]
    director: Option<Gd<WaveDirector>>,
    /// The Y-sorted node the fighters live in. Set in the editor.
    #[export]
    world: Option<Gd<Node2D>>,
    /// The stage values in use; `None` until the first tick with tuning.
    plan: Option<StagePlan>,
    progress: StageProgress,
    /// The autoloads it reads; `None` until `ready()` finds them, and for good if not.
    links: Option<Links>,
    base: Base<Node>,
}

/// The autoloads the stage reads, found once in `ready()`.
struct Links {
    tuning: Gd<TuningStore>,
    hit_stop: Gd<HitStopTimer>,
    run: Gd<RunTracker>,
}

#[godot_api]
impl INode for Stage {
    fn init(base: Base<Node>) -> Self {
        Self {
            camera: None,
            director: None,
            world: None,
            plan: None,
            progress: StageProgress::default(),
            links: None,
            base,
        }
    }

    fn ready(&mut self) {
        let (Some(_), Some(director), Some(_)) = (&self.camera, self.director.clone(), &self.world)
        else {
            godot_error!("Stage: `camera`, `director` and `world` must all be set in the editor");
            return;
        };
        let tuning = self.base().try_get_node_as::<TuningStore>(TUNING_PATH);
        let hit_stop = self.base().try_get_node_as::<HitStopTimer>(HIT_STOP_PATH);
        let run = self.base().try_get_node_as::<RunTracker>(RUN_PATH);
        let (Some(tuning), Some(hit_stop), Some(run)) = (tuning, hit_stop, run) else {
            godot_error!(
                "Stage: the Tuning, HitStop or Run autoload is missing or has the wrong type"
            );
            return;
        };
        self.links = Some(Links {
            tuning,
            hit_stop,
            run,
        });
        director
            .signals()
            .waves_finished()
            .connect_other(&self.to_gd(), Self::on_waves_finished);
    }

    fn physics_process(&mut self, delta: f64) {
        let Some(links) = &self.links else {
            return;
        };
        // Nothing moves during the impact or the cast freeze, so the camera holds too.
        if links.hit_stop.bind().is_frozen() || links.run.bind().is_cast_frozen() {
            return;
        }
        let tuning = links.tuning.clone();
        let tuning = tuning.bind();
        let Some(values) = tuning.values() else {
            return;
        };
        let revision = tuning.revision();
        let plan = match self.plan.take() {
            None => StagePlan {
                tuning: values.stage(),
                encounters: tuning.encounters(),
                revision,
            },
            Some(plan) if plan.revision < revision => merge(
                &plan,
                self.progress.reached(),
                values.stage(),
                &tuning.encounters(),
                revision,
            ),
            Some(plan) => plan,
        };
        drop(tuning);
        self.step(&plan, delta as f32);
        self.plan = Some(plan);
    }
}

#[godot_api]
impl Stage {
    /// Emitted when an encounter locks, with its index (0 is the first). Handlers must not call
    /// back into the stage.
    #[signal]
    fn encounter_locked(index: i64);

    /// Emitted when an encounter's last wave is cleared, with its index. Handlers must not call
    /// back into the stage.
    #[signal]
    fn encounter_cleared(index: i64);

    /// Emitted once, when the stage is over (after the last `encounter_cleared`). Handlers must
    /// not call back into the stage.
    #[signal]
    fn stage_finished();

    /// Where the stage is: travelling, locked or finished.
    #[func]
    pub fn state(&self) -> StageStatus {
        self.progress.state().into()
    }

    /// The locked encounter's index while locked, else the next one's; -1 when none is left.
    #[func]
    pub fn current_encounter(&self) -> i64 {
        let index = match self.progress.state() {
            StageState::Locked { encounter } => Some(encounter),
            StageState::Travelling { .. } => self
                .plan
                .as_ref()
                .and_then(|plan| self.progress.next_encounter(plan)),
            StageState::Finished => None,
        };
        index.map_or(-1, |i| i as i64)
    }

    /// How many encounters the stage has.
    #[func]
    pub fn encounter_count(&self) -> i64 {
        self.plan
            .as_ref()
            .map_or(0, |plan| plan.encounters.len() as i64)
    }

    /// How many encounters were reached (locked or cleared) this run.
    #[func]
    pub fn encounters_reached(&self) -> i64 {
        self.progress.reached() as i64
    }

    /// The world x of the view's left edge, unshaken.
    #[func]
    pub fn camera_x(&self) -> f32 {
        self.camera
            .as_ref()
            .map_or(0.0, |camera| camera.get_position().x)
    }

    /// Whether the GO sign shows: after a clear, until the camera has moved on.
    #[func]
    pub fn is_go_shown(&self) -> bool {
        let camera_x = self.camera_x();
        self.plan
            .as_ref()
            .is_some_and(|plan| self.progress.is_go_shown(plan, camera_x))
    }

    /// F10 (the debug overlay calls it; absent from release builds): while travelling, removes
    /// every enemy with no points or kills, puts the camera at the next encounter and the living
    /// players `camera_lead` right of it, so the encounter locks on the next tick. Nothing while
    /// locked or finished.
    #[func]
    pub fn skip_to_next_encounter(&mut self) {
        let (Some(plan), Some(mut camera), Some(links)) =
            (self.plan.clone(), self.camera.clone(), self.links.as_ref())
        else {
            return;
        };
        if !links.run.bind().is_playing() {
            return;
        }
        let width = self.screen_width();
        let Some((camera_x, _)) = self.progress.skip_target(&plan, width, 0.0) else {
            return;
        };
        // Freed directly, never through a hit, so no points and no kills (as F8).
        for mut enemy in self.enemies() {
            enemy.queue_free();
        }
        camera.bind_mut().place(camera_x);
        for mut hero in self.living_players() {
            let half_width = hero.bind().body_size().x / 2.0;
            if let Some((_, player_x)) = self.progress.skip_target(&plan, width, half_width) {
                let mut position = hero.get_position();
                position.x = player_x;
                hero.set_position(position);
            }
        }
    }
}

impl Stage {
    /// One tick: aim and move the camera, then lock the next encounter if it was reached.
    fn step(&mut self, plan: &StagePlan, delta: f32) {
        let Some(mut camera) = self.camera.clone() else {
            return;
        };
        let width = self.screen_width();
        let camera_x = camera.get_position().x;
        let players_x: Vec<f32> = self
            .living_players()
            .iter()
            .map(|hero| hero.get_position().x)
            .collect();
        let target = camera_target(&players_x, plan.tuning.camera_lead(), camera_x);
        let ceiling = self.progress.ceiling(plan, camera_x, width);
        let max_x = plan.tuning.stage_length() - width;
        camera.bind_mut().follow(
            target,
            ceiling,
            max_x,
            plan.tuning.camera_smoothing(),
            delta,
        );
        let camera_x = camera.get_position().x;
        let event = self.progress.after_camera(plan, camera_x);
        self.handle(plan, event);
    }

    /// Acts on what the stage rule asked for.
    fn handle(&mut self, plan: &StagePlan, event: StageEvent) {
        match event {
            StageEvent::None => {}
            StageEvent::Locked(index) => {
                if let (Some(mut director), Some(encounter)) =
                    (self.director.clone(), plan.encounters.get(index))
                {
                    director.bind_mut().run_waves(encounter.waves.clone());
                }
                self.signals().encounter_locked().emit(index as i64);
            }
            StageEvent::Cleared { index, finished } => {
                self.signals().encounter_cleared().emit(index as i64);
                if finished {
                    self.finish();
                }
            }
            StageEvent::Finished => self.finish(),
        }
    }

    /// The stage is over: Stage Clear, unless the hero fell earlier in the same frame (then Game
    /// Over stands; spec edge case), and `stage_finished` either way.
    fn finish(&mut self) {
        if let Some(links) = &self.links {
            let mut run = links.run.clone();
            let playing = run.bind().is_playing();
            if playing {
                run.bind_mut().clear_stage();
            }
        }
        self.signals().stage_finished().emit();
    }

    /// The director's `waves_finished`.
    fn on_waves_finished(&mut self) {
        let Some(plan) = self.plan.take() else {
            return;
        };
        let event = self.progress.waves_finished(&plan);
        self.handle(&plan, event);
        self.plan = Some(plan);
    }

    /// The members of the players' group that are alive.
    fn living_players(&self) -> Vec<Gd<Hero>> {
        self.base()
            .get_tree()
            .get_nodes_in_group(Team::Players.group())
            .iter_shared()
            .filter_map(|node| node.try_cast::<Hero>().ok())
            .filter(|hero| !hero.bind().is_dead())
            .collect()
    }

    /// The viewport's width, in pixels.
    fn screen_width(&self) -> f32 {
        self.base()
            .get_viewport()
            .map_or(0.0, |viewport| viewport.get_visible_rect().size.x)
    }

    /// Every enemy in the world, dying ones included.
    fn enemies(&self) -> Vec<Gd<Enemy>> {
        self.world.as_ref().map_or_else(Vec::new, |world| {
            world
                .get_children()
                .iter_shared()
                .filter_map(|child: Gd<Node>| child.try_cast::<Enemy>().ok())
                .collect()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tuning::WaveSpec;

    // Values deliberately different from the starting values in tuning.json.
    const WIDTH: f32 = 1000.0;
    const LENGTH: f32 = 5000.0;
    const LEAD: f32 = 300.0;
    const GO: f32 = 150.0;
    const HALF: f32 = 20.0;

    fn tuning(length: f32, lead: f32) -> StageTuning {
        StageTuning::for_tests(length, lead, 3.0, 40.0, GO)
    }

    fn encounter(x: f32, grunts: u32) -> EncounterSpec {
        EncounterSpec {
            x,
            waves: vec![WaveSpec { grunts, brutes: 0 }],
        }
    }

    /// Three encounters, the last at the stage's end (`LENGTH − WIDTH`).
    fn plan() -> StagePlan {
        StagePlan {
            tuning: tuning(LENGTH, LEAD),
            encounters: vec![
                encounter(800.0, 1),
                encounter(2000.0, 2),
                encounter(LENGTH - WIDTH, 3),
            ],
            revision: 1,
        }
    }

    /// Locks encounter `index` from a fresh progress by clearing the ones before it.
    fn locked_at(index: usize, plan: &StagePlan) -> StageProgress {
        let mut progress = StageProgress::new();
        for i in 0..=index {
            let x = plan.encounters[i].x;
            assert_eq!(progress.after_camera(plan, x), StageEvent::Locked(i));
            if i < index {
                progress.waves_finished(plan);
            }
        }
        progress
    }

    // --- Travelling and locking (US1, US2). ---

    #[test]
    fn a_run_starts_travelling_toward_the_first_encounter() {
        let plan = plan();
        let progress = StageProgress::new();
        assert_eq!(
            progress.state(),
            StageState::Travelling { last_cleared: None }
        );
        assert_eq!(progress.reached(), 0);
        assert_eq!(progress.next_encounter(&plan), Some(0));
        assert_eq!(progress.ceiling(&plan, 0.0, WIDTH), 800.0);
    }

    #[test]
    fn the_ceiling_never_passes_the_stage_end() {
        let mut plan = plan();
        plan.encounters = vec![encounter(LENGTH - WIDTH, 1)];
        plan.tuning = tuning(LENGTH, LEAD);
        let progress = StageProgress::new();
        assert_eq!(progress.ceiling(&plan, 0.0, WIDTH), LENGTH - WIDTH);
    }

    #[test]
    fn reaching_an_encounter_locks_it_and_the_ceiling_holds() {
        let plan = plan();
        let mut progress = StageProgress::new();
        assert_eq!(progress.after_camera(&plan, 799.0), StageEvent::None);
        assert_eq!(progress.after_camera(&plan, 800.0), StageEvent::Locked(0));
        assert_eq!(progress.state(), StageState::Locked { encounter: 0 });
        assert_eq!(progress.reached(), 1);
        assert_eq!(progress.ceiling(&plan, 800.0, WIDTH), 800.0);
        assert_eq!(progress.next_encounter(&plan), None, "none while locked");
        assert_eq!(progress.after_camera(&plan, 800.0), StageEvent::None);
    }

    #[test]
    fn a_clear_returns_to_travelling_and_the_last_finishes() {
        let plan = plan();
        let mut progress = locked_at(0, &plan);
        assert_eq!(
            progress.waves_finished(&plan),
            StageEvent::Cleared {
                index: 0,
                finished: false
            }
        );
        assert_eq!(
            progress.state(),
            StageState::Travelling {
                last_cleared: Some(0)
            }
        );
        assert_eq!(progress.ceiling(&plan, 800.0, WIDTH), 2000.0);
        let mut progress = locked_at(2, &plan);
        assert_eq!(
            progress.waves_finished(&plan),
            StageEvent::Cleared {
                index: 2,
                finished: true
            }
        );
        assert_eq!(progress.state(), StageState::Finished);
        assert_eq!(
            progress.ceiling(&plan, LENGTH - WIDTH, WIDTH),
            LENGTH - WIDTH
        );
    }

    #[test]
    fn a_cleared_encounter_never_locks_again() {
        let plan = plan();
        let mut progress = locked_at(0, &plan);
        progress.waves_finished(&plan);
        assert_eq!(progress.after_camera(&plan, 800.0), StageEvent::None);
        assert_eq!(progress.after_camera(&plan, 1500.0), StageEvent::None);
        assert_eq!(progress.next_encounter(&plan), Some(1));
    }

    #[test]
    fn waves_finished_while_not_locked_does_nothing() {
        let plan = plan();
        let mut progress = StageProgress::new();
        assert_eq!(progress.waves_finished(&plan), StageEvent::None);
        assert_eq!(progress.reached(), 0);
    }

    #[test]
    fn the_go_sign_shows_after_a_clear_until_the_camera_moves_on() {
        let plan = plan();
        let mut progress = locked_at(0, &plan);
        assert!(!progress.is_go_shown(&plan, 800.0), "not while locked");
        progress.waves_finished(&plan);
        assert!(progress.is_go_shown(&plan, 800.0));
        assert!(progress.is_go_shown(&plan, 800.0 + GO - 1.0));
        assert!(!progress.is_go_shown(&plan, 800.0 + GO));
        assert!(
            !StageProgress::new().is_go_shown(&plan, 0.0),
            "not before any clear"
        );
        let mut done = locked_at(2, &plan);
        done.waves_finished(&plan);
        assert!(
            !done.is_go_shown(&plan, LENGTH - WIDTH),
            "not when finished"
        );
    }

    #[test]
    fn the_camera_aims_lead_left_of_the_rightmost_living_player() {
        assert_eq!(camera_target(&[1000.0, 1400.0], LEAD, 50.0), 1100.0);
        assert_eq!(
            camera_target(&[], LEAD, 650.0),
            650.0,
            "holds with none alive"
        );
    }

    // --- F5 (US4). ---

    #[test]
    fn a_merge_keeps_reached_encounters_and_takes_later_ones() {
        let old = plan();
        let new_list = vec![
            encounter(100.0, 9),
            encounter(1900.0, 8),
            encounter(3000.0, 7),
        ];
        let new_tuning = tuning(LENGTH + 1000.0, LEAD + 50.0);
        let merged = merge(&old, 2, new_tuning, &new_list, 2);
        assert_eq!(merged.encounters[0], old.encounters[0]);
        assert_eq!(
            merged.encounters[1], old.encounters[1],
            "the locked one is kept"
        );
        assert_eq!(merged.encounters[2], new_list[2]);
        assert_eq!(merged.tuning, new_tuning, "single values apply at once");
        assert_eq!(merged.revision, 2);
    }

    #[test]
    fn a_shorter_list_leaves_nothing_ahead() {
        let old = plan();
        let merged = merge(&old, 2, old.tuning, &[encounter(500.0, 1)], 2);
        assert_eq!(merged.encounters.len(), 2, "reached ones stay");
        // Locked in the second: clearing it finishes the stage.
        let mut progress = locked_at(1, &old);
        assert_eq!(
            progress.waves_finished(&merged),
            StageEvent::Cleared {
                index: 1,
                finished: true
            }
        );
        // Travelling after the first clear with nothing ahead: finished at once.
        let mut travelling = locked_at(0, &old);
        travelling.waves_finished(&old);
        let none_ahead = merge(&old, 1, old.tuning, &[encounter(500.0, 1)], 2);
        assert_eq!(
            travelling.after_camera(&none_ahead, 900.0),
            StageEvent::Finished
        );
        assert_eq!(travelling.state(), StageState::Finished);
    }

    #[test]
    fn an_encounter_moved_behind_the_camera_locks_where_the_camera_stands() {
        let old = plan();
        let mut progress = locked_at(0, &old);
        progress.waves_finished(&old);
        let moved = merge(
            &old,
            1,
            old.tuning,
            &[
                encounter(800.0, 1),
                encounter(900.0, 5),
                encounter(4000.0, 3),
            ],
            2,
        );
        // The camera stands at 1200, past the new x of 900.
        assert_eq!(progress.ceiling(&moved, 1200.0, WIDTH), 1200.0);
        assert_eq!(progress.after_camera(&moved, 1200.0), StageEvent::Locked(1));
        progress.waves_finished(&moved);
        assert!(
            progress.is_go_shown(&moved, 1200.0),
            "GO counts from where it locked"
        );
        assert!(!progress.is_go_shown(&moved, 1200.0 + GO));
    }

    // --- F10 (US4). ---

    #[test]
    fn f10_targets_the_next_encounter_while_travelling_only() {
        let plan = plan();
        let progress = StageProgress::new();
        assert_eq!(
            progress.skip_target(&plan, WIDTH, HALF),
            Some((800.0, 800.0 + LEAD))
        );
        let locked = locked_at(0, &plan);
        assert_eq!(locked.skip_target(&plan, WIDTH, HALF), None);
        let mut done = locked_at(2, &plan);
        done.waves_finished(&plan);
        assert_eq!(done.skip_target(&plan, WIDTH, HALF), None);
    }

    #[test]
    fn f10_keeps_the_players_on_the_new_screen() {
        let mut plan = plan();
        plan.tuning = tuning(LENGTH, WIDTH);
        let target = StageProgress::new().skip_target(&plan, WIDTH, HALF);
        assert_eq!(target, Some((800.0, 800.0 + WIDTH - HALF)));
    }
}
