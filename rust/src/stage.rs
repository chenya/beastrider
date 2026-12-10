//! The stage: one level the run crosses from left to right, with encounters that lock the screen
//! until their waves are cleared, and Stage Clear after the last (M6a).
//!
//! The rules are pure and unit-tested without the engine: [`StageProgress`] says where the camera
//! may go, when an encounter locks, what clearing it leads to, when the GO sign shows and where
//! F10 jumps; [`merge`] says what an F5 reload changes. The [`Stage`] node only reads the players,
//! moves the [`StageCamera`], hands an encounter's waves to the [`WaveDirector`] and tells the
//! [`RunTracker`] when the stage is cleared. It lives in the scene, so the restart's scene reload
//! starts it afresh at the stage's left edge.

use godot::classes::{INode, Input, InputMap, Node, Node2D};
use godot::prelude::*;

use crate::boss::Boss;
use crate::enemy::Enemy;
use crate::fighter::Team;
use crate::hero::Hero;
use crate::hit_stop::HitStopTimer;
use crate::player::{MAX_PLAYERS, PlayerId};
use crate::run::RunTracker;
use crate::stage_camera::StageCamera;
use crate::tuning::{EncounterContent, EncounterSpec, StageTuning};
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
    /// The boss encounter locked: bring the boss in (no waves).
    BossLocked(usize),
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
                    match plan.encounters[next].content {
                        EncounterContent::Waves(_) => StageEvent::Locked(next),
                        EncounterContent::Boss => StageEvent::BossLocked(next),
                    }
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

    /// F11: while travelling, every encounter before the boss's counts as reached, so the boss
    /// encounter is next; true if it is (then [`skip_target`](Self::skip_target) leads there).
    pub fn prepare_boss_skip(&mut self, plan: &StagePlan) -> bool {
        let boss = plan
            .encounters
            .iter()
            .position(|e| e.content == EncounterContent::Boss);
        match (self.state, boss) {
            (StageState::Travelling { .. }, Some(index)) if index >= self.reached => {
                self.reached = index;
                true
            }
            _ => false,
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

/// Where the camera aims: `lead` left of the midpoint of the leftmost and rightmost living player
/// (one player: that player, as in M6a), or where it stands (`current`) with none alive
/// (research R6).
pub fn camera_target(players_x: &[f32], lead: f32, current: f32) -> f32 {
    let leftmost = players_x.iter().copied().reduce(f32::min);
    let rightmost = players_x.iter().copied().reduce(f32::max);
    match (leftmost, rightmost) {
        (Some(left), Some(right)) => (left + right) / 2.0 - lead,
        _ => current,
    }
}

/// The farthest right the camera's left edge may go without pushing the leftmost living player
/// (whose body is `half_width` either side of its x) off the screen; no limit with none alive
/// (research R6). The stage adds it to the encounter's ceiling.
pub fn pair_hold(players_x: &[f32], half_width: f32) -> f32 {
    players_x
        .iter()
        .copied()
        .reduce(f32::min)
        .map_or(f32::INFINITY, |leftmost| leftmost - half_width)
}

/// Whether player 2 may join now (research R5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JoinCheck {
    /// Bring them in.
    Now,
    /// Keep the request: a freeze is running.
    Wait,
    /// Drop the request: they have joined, or the run is over (Game Over, Stage Clear).
    Never,
}

/// Whether a join request can be met: never once joined or after the run has ended, later while
/// play is frozen (impact or cast), else now.
pub fn can_join(run_playing: bool, frozen: bool, joined: bool) -> JoinCheck {
    if joined || !run_playing {
        JoinCheck::Never
    } else if frozen {
        JoinCheck::Wait
    } else {
        JoinCheck::Now
    }
}

/// Where a joining hero enters: the current screen's left edge, kept on screen by its
/// `half_width`, at the lane's middle depth.
pub fn join_position(
    view: ViewSpan,
    half_width: f32,
    lane_top: f32,
    lane_bottom: f32,
) -> (f32, f32) {
    (
        view.clamp_x(view.left, half_width),
        (lane_top + lane_bottom) / 2.0,
    )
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
    /// The boss scene (`res://world/boss.tscn`), added when the boss encounter locks. Set in the
    /// editor.
    #[export]
    boss_scene: Option<Gd<PackedScene>>,
    /// The hero scene (`res://world/hero.tscn`), for a player who joins and for joined players
    /// after a restart. Set in the editor.
    #[export]
    hero_scene: Option<Gd<PackedScene>>,
    /// The action player 2 joins with, once checked to exist.
    join_action: Option<StringName>,
    /// Player 2 asked to join (their attack, or a pad's); kept through freezes.
    join_pending: bool,
    /// Whether the players joined before a restart have been brought back in.
    roster_spawned: bool,
    /// The boss while it is in the scene.
    boss: Option<Gd<Boss>>,
    /// The boss has fallen: the stage finishes once it is gone.
    boss_defeated: bool,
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
            boss_scene: None,
            hero_scene: None,
            join_action: None,
            join_pending: false,
            roster_spawned: false,
            boss: None,
            boss_defeated: false,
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
        let action = format!("p{}_attack", PlayerId::TWO.index());
        if InputMap::singleton().has_action(&action) {
            self.join_action = Some(StringName::from(&action));
        } else {
            godot_error!("Stage: input action `{action}` is missing from the Input Map");
        }
        director
            .signals()
            .waves_finished()
            .connect_other(&self.to_gd(), Self::on_waves_finished);
    }

    fn physics_process(&mut self, delta: f64) {
        if self.links.is_none() {
            return;
        }
        if !self.roster_spawned {
            self.roster_spawned = self.spawn_joined_players();
        }
        self.check_join();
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

    /// The boss while it is in the scene (entering, fighting or falling), else null.
    #[func]
    pub fn boss(&self) -> Option<Gd<Boss>> {
        // Checked before cloning: cloning a freed boss panics, and the fallen boss frees itself
        // a frame before `check_boss_gone` forgets it, while the HUD still asks every frame.
        self.boss
            .as_ref()
            .filter(|boss| boss.is_instance_valid())
            .cloned()
    }

    /// The hero of the player with `index` (1 or 2), fallen or not, while that player has joined;
    /// else null.
    #[func]
    pub fn hero(&self, index: i64) -> Option<Gd<Hero>> {
        let player = PlayerId::try_new(index)?;
        self.heroes()
            .into_iter()
            .find(|hero| hero.bind().player() == Some(player))
    }

    /// F11 (the debug overlay calls it; absent from release builds): while travelling, every
    /// encounter before the boss's counts as reached and the camera and players jump to the boss
    /// encounter, as F10 does to the next. Nothing while locked, finished, or with no boss.
    #[func]
    pub fn skip_to_boss(&mut self) {
        let Some(plan) = self.plan.clone() else {
            return;
        };
        if self.progress.prepare_boss_skip(&plan) {
            self.skip_to_next_encounter();
        }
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
        // Every joined hero, the fallen too, so nobody is left behind off screen.
        for mut hero in self.heroes() {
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
        self.check_boss_gone(plan);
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
        let half_width = self.hero_half_width();
        let ceiling = self
            .progress
            .ceiling(plan, camera_x, width)
            .min(pair_hold(&players_x, half_width));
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
                match plan.encounters.get(index).map(|e| &e.content) {
                    Some(EncounterContent::Waves(waves)) => {
                        if let Some(mut director) = self.director.clone() {
                            director.bind_mut().run_waves(waves.clone());
                        }
                    }
                    // The boss arrives in US1 (T017); until then a boss encounter brings nothing.
                    Some(EncounterContent::Boss) | None => {}
                }
                self.signals().encounter_locked().emit(index as i64);
            }
            StageEvent::BossLocked(index) => {
                self.spawn_boss();
                self.signals().encounter_locked().emit(index as i64);
            }
            StageEvent::Cleared { index, finished } => {
                if !finished {
                    // A fallen hero gets back up when the encounter is cleared (FR-014); the
                    // boss's clear ends the stage instead.
                    self.revive_fallen();
                }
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
                run.bind_mut().clear_stage(self.boss_defeated);
            }
        }
        self.signals().stage_finished().emit();
    }

    /// Brings the boss in just beyond the right edge, at the lane's middle depth, before the
    /// hero in the world; it walks in by itself.
    fn spawn_boss(&mut self) {
        let (Some(scene), Some(mut world), Some(links)) = (
            self.boss_scene.clone(),
            self.world.clone(),
            self.links.as_ref(),
        ) else {
            godot_error!("Stage: `boss_scene` must be set in the editor for a boss encounter");
            return;
        };
        let Some(values) = links.tuning.bind().values() else {
            return;
        };
        let Some(mut boss) = scene
            .instantiate()
            .and_then(|node| node.try_cast::<Boss>().ok())
        else {
            godot_error!("Stage: the boss scene does not have a Boss at its root");
            return;
        };
        let half = values.boss().hurtbox_width() / 2.0;
        let x = self.camera_x() + self.screen_width() + half;
        let y = (values.lane_top() + values.lane_bottom()) / 2.0;
        boss.set_position(Vector2::new(x, y));
        if let Some(director) = self.director.clone() {
            boss.bind_mut().set_director(director);
        }
        // Two players face a tougher boss, decided now, when it appears (research R9).
        let scale = if links.run.bind().joined() >= MAX_PLAYERS {
            values.coop().boss_health_multiplier()
        } else {
            1.0
        };
        boss.bind_mut().set_health_scale(scale);
        boss.signals()
            .boss_defeated()
            .connect_other(&self.to_gd(), Self::on_boss_defeated);
        world.add_child(&boss);
        // Before the first hero, so a hero still wins depth ties, as enemies do.
        let first_hero = world
            .get_children()
            .iter_shared()
            .position(|child| child.try_cast::<Hero>().is_ok());
        if let Some(index) = first_hero {
            world.move_child(&boss, index as i32);
        }
        self.boss = Some(boss);
    }

    /// The boss started to fall: the grunts fall with it (no points), and the action freezes
    /// for a beat. The stage finishes once the boss is gone.
    fn on_boss_defeated(&mut self) {
        self.boss_defeated = true;
        for mut enemy in self.enemies() {
            enemy.queue_free();
        }
        if let Some(links) = &self.links
            && let Some(values) = links.tuning.bind().values()
        {
            links
                .hit_stop
                .clone()
                .bind_mut()
                .freeze(values.boss().beat_time());
        }
    }

    /// Once the fallen boss has faded away, its encounter is cleared and the stage finishes.
    fn check_boss_gone(&mut self, plan: &StagePlan) {
        let gone = self
            .boss
            .as_ref()
            .is_some_and(|boss| !boss.is_instance_valid());
        if self.boss_defeated && gone {
            self.boss = None;
            let event = self.progress.waves_finished(plan);
            self.handle(plan, event);
        }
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
        self.heroes()
            .into_iter()
            .filter(|hero| !hero.bind().is_dead())
            .collect()
    }

    /// Every hero in the players' group, fallen ones included.
    fn heroes(&self) -> Vec<Gd<Hero>> {
        self.base()
            .get_tree()
            .get_nodes_in_group(Team::Players.group())
            .iter_shared()
            .filter_map(|node| node.try_cast::<Hero>().ok())
            .collect()
    }

    /// Half a hero's tuned width, for keeping heroes on screen; 0 without values.
    fn hero_half_width(&self) -> f32 {
        self.links
            .as_ref()
            .and_then(|links| links.tuning.bind().values())
            .map_or(0.0, |values| values.hero().hurtbox_width() / 2.0)
    }

    /// Gets every fallen joined hero back up with `coop.revive_health_share` of its health.
    fn revive_fallen(&mut self) {
        let Some(links) = &self.links else {
            return;
        };
        let Some(values) = links.tuning.bind().values() else {
            return;
        };
        let mut run = links.run.clone();
        let share = values.coop().revive_health_share();
        for mut hero in self.heroes() {
            let player = hero.bind().player();
            let got_up = hero.bind_mut().revive(share);
            if let (true, Some(player)) = (got_up, player) {
                run.bind_mut().hero_revived(player);
            }
        }
    }

    /// Player 2's join (research R5): a press of their attack (or a pad's join) is kept as a
    /// request, met when no freeze runs, and dropped once the run has ended.
    fn check_join(&mut self) {
        let Some(links) = &self.links else {
            return;
        };
        let mut run = links.run.clone();
        let pressed = self
            .join_action
            .as_ref()
            .is_some_and(|action| Input::singleton().is_action_just_pressed(action));
        let pad = run.bind_mut().take_join_request() == Some(PlayerId::TWO);
        self.join_pending |= pressed || pad;
        if !self.join_pending {
            return;
        }
        let frozen = links.hit_stop.bind().is_frozen() || run.bind().is_cast_frozen();
        let joined = run.bind().joined() >= MAX_PLAYERS;
        let playing = run.bind().is_playing();
        match can_join(playing, frozen, joined) {
            JoinCheck::Never => self.join_pending = false,
            JoinCheck::Wait => {}
            JoinCheck::Now => {
                self.join_pending = false;
                if self.spawn_hero(PlayerId::TWO) {
                    run.bind_mut().join(PlayerId::TWO);
                }
            }
        }
    }

    /// After a restart, brings back every joined player whose hero is not in the scene; true once
    /// done (the tuning is needed to place them).
    fn spawn_joined_players(&mut self) -> bool {
        let Some(run) = self.links.as_ref().map(|links| links.run.clone()) else {
            return false;
        };
        if self
            .links
            .as_ref()
            .and_then(|links| links.tuning.bind().values())
            .is_none()
        {
            return false;
        }
        for player in PlayerId::all() {
            let joined = run.bind().is_joined(player.index());
            if joined && self.hero(player.index()).is_none() {
                self.spawn_hero(player);
            }
        }
        true
    }

    /// Adds `player`'s hero at the left edge of the screen, at the lane's middle depth, right after
    /// the heroes already in the world (so lower indexes step first and win same-frame ties,
    /// research R5, R11); true if it was added.
    fn spawn_hero(&mut self, player: PlayerId) -> bool {
        let (Some(scene), Some(mut world), Some(links)) = (
            self.hero_scene.clone(),
            self.world.clone(),
            self.links.as_ref(),
        ) else {
            godot_error!("Stage: `hero_scene` must be set in the editor for players to join");
            return false;
        };
        let Some(values) = links.tuning.bind().values() else {
            return false;
        };
        let Some(mut hero) = scene
            .instantiate()
            .and_then(|node| node.try_cast::<Hero>().ok())
        else {
            godot_error!("Stage: the hero scene does not have a Hero at its root");
            return false;
        };
        hero.bind_mut().set_player(player);
        let view = ViewSpan::new(self.camera_x(), self.screen_width());
        let (x, y) = join_position(
            view,
            values.hero().hurtbox_width() / 2.0,
            values.lane_top(),
            values.lane_bottom(),
        );
        hero.set_position(Vector2::new(x, y));
        let last_hero = world
            .get_children()
            .iter_shared()
            .filter(|child| child.clone().try_cast::<Hero>().is_ok())
            .map(|child| child.get_index())
            .max();
        world.add_child(&hero);
        if let Some(index) = last_hero {
            world.move_child(&hero, index + 1);
        }
        true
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
    use crate::stage_camera::camera_step;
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
            content: EncounterContent::Waves(vec![WaveSpec { grunts, brutes: 0 }]),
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
            let event = progress.after_camera(plan, x);
            assert!(
                event == StageEvent::Locked(i) || event == StageEvent::BossLocked(i),
                "{event:?}"
            );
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
    fn the_camera_aims_lead_left_of_the_living_players_midpoint() {
        assert_eq!(
            camera_target(&[1400.0], LEAD, 50.0),
            1100.0,
            "one player, as in M6a"
        );
        assert_eq!(camera_target(&[1000.0, 1400.0], LEAD, 50.0), 900.0);
        assert_eq!(
            camera_target(&[], LEAD, 650.0),
            650.0,
            "holds with none alive"
        );
    }

    // --- The boss encounter (M6b, T015, T040, T044). ---

    /// The test plan with its last encounter made the boss.
    fn boss_plan() -> StagePlan {
        let mut plan = plan();
        if let Some(last) = plan.encounters.last_mut() {
            last.content = EncounterContent::Boss;
        }
        plan
    }

    #[test]
    fn the_boss_encounter_asks_for_the_boss_never_for_waves() {
        let plan = boss_plan();
        let mut progress = locked_at(1, &plan);
        progress.waves_finished(&plan);
        assert_eq!(
            progress.after_camera(&plan, LENGTH - WIDTH),
            StageEvent::BossLocked(2)
        );
        assert_eq!(progress.state(), StageState::Locked { encounter: 2 });
        // Waves encounters still lock as before.
        assert_eq!(
            StageProgress::new().after_camera(&plan, 800.0),
            StageEvent::Locked(0)
        );
    }

    #[test]
    fn the_boss_gone_finishes_the_stage() {
        let plan = boss_plan();
        let mut progress = locked_at(2, &plan);
        assert_eq!(
            progress.waves_finished(&plan),
            StageEvent::Cleared {
                index: 2,
                finished: true
            }
        );
        assert_eq!(progress.state(), StageState::Finished);
    }

    #[test]
    fn f11_marks_the_encounters_before_the_boss_as_reached() {
        let plan = boss_plan();
        let mut progress = StageProgress::new();
        assert!(progress.prepare_boss_skip(&plan));
        assert_eq!(progress.reached(), 2);
        assert_eq!(progress.next_encounter(&plan), Some(2));
        assert_eq!(
            progress.skip_target(&plan, WIDTH, HALF),
            Some((LENGTH - WIDTH, LENGTH - WIDTH + LEAD))
        );
        let mut locked = locked_at(0, &plan);
        assert!(!locked.prepare_boss_skip(&plan), "nothing while locked");
        assert_eq!(locked.reached(), 1);
        let waves_only = super::tests::plan();
        assert!(
            !StageProgress::new().prepare_boss_skip(&waves_only),
            "no boss, nothing"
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

    // --- Two players (M7, T013, T026). ---

    #[test]
    fn player_two_joins_only_while_playing_and_waits_out_freezes() {
        assert_eq!(can_join(true, false, false), JoinCheck::Now);
        assert_eq!(can_join(true, true, false), JoinCheck::Wait);
        assert_eq!(
            can_join(false, false, false),
            JoinCheck::Never,
            "Game Over or Stage Clear"
        );
        assert_eq!(can_join(false, true, false), JoinCheck::Never);
        assert_eq!(
            can_join(true, false, true),
            JoinCheck::Never,
            "already joined"
        );
    }

    #[test]
    fn a_joining_hero_enters_at_the_screens_left_edge_mid_lane() {
        let view = ViewSpan::new(2000.0, 1280.0);
        assert_eq!(join_position(view, 30.0, 400.0, 600.0), (2030.0, 500.0));
    }

    #[test]
    fn the_hold_keeps_the_leftmost_living_player_on_screen() {
        assert_eq!(pair_hold(&[1000.0, 1900.0], 30.0), 970.0);
        assert_eq!(
            pair_hold(&[], 30.0),
            f32::INFINITY,
            "no limit with none alive"
        );
    }

    #[test]
    fn the_camera_never_scrolls_the_trailing_player_off_or_moves_left() {
        // Player 2 stands at the left edge (camera at 970, half width 30); player 1 runs ahead.
        let players = [1000.0, 2200.0];
        let target = camera_target(&players, LEAD, 970.0);
        let ceiling = pair_hold(&players, 30.0);
        let next = camera_step(970.0, target, ceiling, 10_000.0, 6.0, 1.0);
        assert_eq!(next, 970.0, "held where the trailing player still fits");
        // Both walk right: it follows, never left.
        let players = [1300.0, 2200.0];
        let next = camera_step(
            970.0,
            camera_target(&players, LEAD, 970.0),
            pair_hold(&players, 30.0),
            10_000.0,
            6.0,
            1.0,
        );
        assert!(next > 970.0 && next <= 1270.0, "{next}");
        let back = camera_step(next, 0.0, pair_hold(&players, 30.0), 10_000.0, 6.0, 1.0);
        assert_eq!(back, next, "never left");
    }
}
