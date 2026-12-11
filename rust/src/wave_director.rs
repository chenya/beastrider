//! Sends the run's enemies in waves: a banner, a stream of the wave's enemies, a breather once the
//! wave is cleared, then the next, larger wave.
//!
//! The rules are pure and unit-tested without the engine: [`composition`] says what a wave holds,
//! [`spawn_queue`] the order its enemies enter, and [`WaveProgress::tick`] when the wave advances
//! and when an enemy enters. The [`WaveDirector`] node only counts living enemies, rolls each
//! enemy's edge and depth, adds it to the world and emits the wave signals. It also runs the crowd
//! rules each frame, after every enemy has moved: it hands out attack tokens and keeps enemies
//! apart ([`crate::crowd`]). It lives in the scene, so the restart's scene reload rebuilds it at
//! wave 1.

use std::collections::VecDeque;

use godot::classes::{INode, Node, Node2D, PackedScene, RandomNumberGenerator};
use godot::prelude::*;

use crate::beast::{self, Beast, Rider};
use crate::combat::Facing;
use crate::crowd::{AttackTokens, TurnRequest, separate};
use crate::enemy::{Enemy, EnemyKind};
use crate::fighter::Countdown;
use crate::hero::Hero;
use crate::hit_stop::HitStopTimer;
use crate::player::MAX_PLAYERS;
use crate::potion::Potion;
use crate::run::RunTracker;
use crate::tuning::{CoopTuning, WaveSpec, WaveTuning};
use crate::tuning_store::TuningStore;
use crate::view;

/// Where the `Tuning` autoload lives in the scene tree.
const TUNING_PATH: &str = "/root/Tuning";

/// Where the `HitStop` autoload lives in the scene tree.
const HIT_STOP_PATH: &str = "/root/HitStop";

/// Where the `Run` autoload lives in the scene tree.
const RUN_PATH: &str = "/root/Run";

/// The director's physics priority: higher runs later, so it always acts after every enemy has
/// moved in the same frame (research R7). An ordering, not a tuning value.
const PHYSICS_PRIORITY: i32 = 1;

/// What wave `number` (from 1) holds: the list's entry while there is one; past the last entry,
/// that entry plus `extra_grunts_per_wave` grunts per wave and one more brute every
/// `brute_every_waves` waves (0: no more brutes). No wave past the list is smaller than the one
/// before it.
pub fn composition(number: u32, waves: &WaveTuning) -> WaveSpec {
    let list = waves.list();
    let written = list.len() as u32;
    let index = number.max(1) - 1;
    if index < written {
        return list[index as usize];
    }
    let last = list[list.len() - 1];
    let past = number.max(1) - written;
    let extra_brutes = match waves.brute_every_waves() {
        0 => 0,
        every => past / every,
    };
    WaveSpec {
        grunts: last
            .grunts
            .saturating_add(past.saturating_mul(waves.extra_grunts_per_wave())),
        brutes: last.brutes.saturating_add(extra_brutes),
        // The endless waves past the list never bring beasts.
        beast_riders: 0,
    }
}

/// The order a wave's enemies enter: its grunts, with its brutes spread evenly through them (brute
/// `i` of `b` at index `round((i + 1) · t / (b + 1)) − 1`), so the brutes neither all come at once
/// nor all come last.
pub fn spawn_queue(spec: WaveSpec) -> Vec<Spawn> {
    let mut queue: Vec<Spawn> = enemy_queue(spec).into_iter().map(Spawn::Enemy).collect();
    // Beast riders enter after the wave's first enemy (research R6), so the pair is seen arriving.
    let at = queue.len().min(1);
    for _ in 0..spec.beast_riders {
        queue.insert(at, Spawn::BeastRider);
    }
    queue
}

/// The grunts and brutes of `spec` in the order they enter (see [`spawn_queue`]).
fn enemy_queue(spec: WaveSpec) -> Vec<EnemyKind> {
    let total = (spec.grunts + spec.brutes) as usize;
    let mut queue = vec![EnemyKind::Grunt; total];
    let brutes = spec.brutes as usize;
    for i in 0..brutes {
        let at = ((i + 1) * total) as f64 / (brutes + 1) as f64;
        let index = (at.round() as usize).saturating_sub(1).min(total - 1);
        // Two brutes can round to one slot when brutes outnumber grunts; take the next free one.
        let free = (index..total)
            .chain(0..index)
            .find(|&slot| queue[slot] == EnemyKind::Grunt)
            .unwrap_or(index);
        queue[free] = EnemyKind::Brute;
    }
    queue
}

/// Where the current wave is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WaveState {
    /// The wave's banner shows; its enemies enter when the countdown runs out.
    Banner(Countdown),
    /// The wave's enemies are entering or alive.
    Fighting,
    /// The wave is cleared; the next banner starts when the countdown runs out.
    Breather(Countdown),
    /// Finite mode: no list is running (before the first, or after the last wave was cleared).
    /// Only F3/F7's one-off enemies enter; nothing is cleared or finished.
    Done,
}

/// How the director's waves come: Ashen Stand's endless escalation, or the stage's encounters,
/// each a finite list handed over by the stage (research R7). Exported to the editor as an
/// integer.
#[derive(GodotConvert, Var, Export, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[godot(via = i64)]
pub enum WaveMode {
    /// Wave 1 starts by itself and the waves escalate for ever (Ashen Stand).
    #[default]
    Endless = 0,
    /// Idle until [`WaveDirector::run_waves`]; runs that list, then emits `waves_finished`.
    Finite = 1,
}

/// One arrival in a wave's queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spawn {
    /// A grunt or a brute on foot.
    Enemy(EnemyKind),
    /// A grunt riding a beast (M8): one enemy in the wave's count, the beast never.
    BeastRider,
}

/// What one tick of [`WaveProgress::tick`] asks the director to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaveEvent {
    /// Nothing.
    None,
    /// Add this arrival.
    Spawn(Spawn),
    /// The wave with this number was cleared; its breather starts.
    Cleared(u32),
    /// The banner of the wave with this number starts.
    Started(u32),
    /// Finite mode: the list's last wave, with this number, was cleared; the list is done.
    Finished(u32),
}

/// What two players add to each wave (clarified: more enemies, never tougher ones): extra grunts
/// in every wave and one extra brute on every nth wave. Zero with one player.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WaveExtras {
    grunts: u32,
    brute_every: u32,
}

impl WaveExtras {
    /// The extras for `players` joined players: the `coop` values with two, none with one.
    pub fn new(players: usize, coop: &CoopTuning) -> Self {
        if players >= MAX_PLAYERS {
            Self {
                grunts: coop.extra_grunts_per_wave(),
                brute_every: coop.extra_brutes_every_n_waves(),
            }
        } else {
            Self::default()
        }
    }

    /// `spec` with the extras for the wave at `wave_index` (0 for an encounter's first wave).
    fn apply(self, spec: WaveSpec, wave_index: u32) -> WaveSpec {
        let extra_brute =
            self.brute_every > 0 && wave_index % self.brute_every == self.brute_every - 1;
        WaveSpec {
            grunts: spec.grunts.saturating_add(self.grunts),
            brutes: spec.brutes.saturating_add(u32::from(extra_brute)),
            // Two players get no extra beasts (research R6).
            beast_riders: spec.beast_riders,
        }
    }
}

/// The wave at `wave_index` (0 first) of an encounter as `players` players meet it (research R9);
/// the director applies the same rule through [`WaveExtras`].
#[cfg(test)]
pub fn scaled_wave(spec: WaveSpec, wave_index: u32, players: usize, coop: &CoopTuning) -> WaveSpec {
    WaveExtras::new(players, coop).apply(spec, wave_index)
}

/// How many attack turns there are with `players` joined: the crowd's pool, plus the `coop`
/// extra with two players.
pub fn token_capacity(pool: u32, players: usize, coop: &CoopTuning) -> u32 {
    if players >= MAX_PLAYERS {
        pool.saturating_add(coop.extra_attack_tokens())
    } else {
        pool
    }
}

/// The run's progress through its waves.
#[derive(Debug, Clone, PartialEq)]
pub struct WaveProgress {
    number: u32,
    state: WaveState,
    queue: VecDeque<Spawn>,
    spawn_timer: Countdown,
    /// Whether the current banner's start is still to be reported (wave 1, on the first ready
    /// tick).
    unannounced: bool,
    /// Finite mode: the encounter's waves, wave 1 first; `None` in endless mode, where waves
    /// come from [`composition`].
    fixed: Option<Vec<WaveSpec>>,
    /// What two players add to each wave from the next banner on; the director keeps it current.
    extras: WaveExtras,
}

impl WaveProgress {
    /// The start of a run: wave 1's banner, reported on the first tick with tuning and play.
    pub fn first(waves: &WaveTuning) -> Self {
        Self {
            number: 1,
            state: WaveState::Banner(Countdown::new(waves.banner_time())),
            queue: spawn_queue(composition(1, waves)).into(),
            spawn_timer: Countdown::new(0.0),
            unannounced: true,
            fixed: None,
            extras: WaveExtras::default(),
        }
    }

    /// Finite mode: the start of an encounter's `list` (never empty), with no escalation: wave 1's
    /// banner, reported on the first tick, and after the last wave is cleared, `Finished`.
    #[cfg(test)]
    pub fn finite(list: Vec<WaveSpec>, waves: &WaveTuning) -> Self {
        Self::finite_with(list, waves, WaveExtras::default())
    }

    /// [`finite`](Self::finite) with `extras` added to every wave, wave 1 included.
    pub fn finite_with(list: Vec<WaveSpec>, waves: &WaveTuning, extras: WaveExtras) -> Self {
        let first = list.first().copied().unwrap_or(WaveSpec::new(0, 0));
        Self {
            number: 1,
            state: WaveState::Banner(Countdown::new(waves.banner_time())),
            queue: spawn_queue(extras.apply(first, 0)).into(),
            spawn_timer: Countdown::new(0.0),
            unannounced: true,
            fixed: Some(list),
            extras,
        }
    }

    /// Sets what two players add from the next wave's banner on; the wave already queued or
    /// running keeps its size (research R9).
    pub fn set_extras(&mut self, extras: WaveExtras) {
        self.extras = extras;
    }

    /// Finite mode with no list running: idle until the next encounter, apart from F3/F7.
    pub fn idle() -> Self {
        Self {
            number: 0,
            state: WaveState::Done,
            queue: VecDeque::new(),
            spawn_timer: Countdown::new(0.0),
            unannounced: false,
            fixed: Some(Vec::new()),
            extras: WaveExtras::default(),
        }
    }

    /// Starts the next wave's banner. Its queue is filled now, from the values in use as the
    /// banner starts, so a reload during the banner applies from the wave after.
    fn next_banner(&mut self, waves: &WaveTuning) -> WaveEvent {
        self.number += 1;
        let spec = self.spec_for(self.number, waves);
        let spec = match self.fixed {
            // An encounter's waves get the two-player extras; endless mode is one player's.
            Some(_) => self.extras.apply(spec, self.number - 1),
            None => spec,
        };
        self.queue.extend(spawn_queue(spec));
        self.state = WaveState::Banner(Countdown::new(waves.banner_time()));
        WaveEvent::Started(self.number)
    }

    /// What wave `number` holds: the encounter's entry in finite mode, else [`composition`].
    fn spec_for(&self, number: u32, waves: &WaveTuning) -> WaveSpec {
        match &self.fixed {
            Some(list) => list
                .get(number.max(1) as usize - 1)
                .copied()
                .unwrap_or(WaveSpec::new(0, 0)),
            None => composition(number, waves),
        }
    }

    /// Whether the current wave is the last of a finite list.
    fn is_last(&self) -> bool {
        self.fixed
            .as_ref()
            .is_some_and(|list| self.number as usize >= list.len())
    }

    /// The current wave's number, from 1.
    pub fn number(&self) -> u32 {
        self.number
    }

    /// Where the current wave is.
    pub fn state(&self) -> WaveState {
        self.state
    }

    /// The enemies still to enter in this wave, in order.
    #[cfg(test)]
    pub fn queued(&self) -> Vec<Spawn> {
        self.queue.iter().copied().collect()
    }

    /// One tick of the wave rule. `living` counts the director's enemies that are not dying
    /// (entering ones count). Returns at most one event per tick.
    pub fn tick(&mut self, living: u32, waves: &WaveTuning, delta: f32) -> WaveEvent {
        if self.unannounced {
            self.unannounced = false;
            return WaveEvent::Started(self.number);
        }
        match &mut self.state {
            WaveState::Banner(countdown) => {
                if countdown.tick(delta) {
                    self.state = WaveState::Fighting;
                    self.spawn_timer = Countdown::new(0.0);
                }
                WaveEvent::None
            }
            WaveState::Fighting => {
                if self.queue.is_empty() {
                    if living == 0 {
                        if self.is_last() {
                            self.state = WaveState::Done;
                            return WaveEvent::Finished(self.number);
                        }
                        self.state = WaveState::Breather(Countdown::new(waves.breather_time()));
                        return WaveEvent::Cleared(self.number);
                    }
                    return WaveEvent::None;
                }
                let ready = self.spawn_timer.tick(delta);
                if ready
                    && living < waves.max_on_screen()
                    && let Some(kind) = self.queue.pop_front()
                {
                    self.spawn_timer = Countdown::new(waves.spawn_interval());
                    return WaveEvent::Spawn(kind);
                }
                WaveEvent::None
            }
            WaveState::Breather(countdown) => {
                if living > 0 {
                    // An enemy from F3 or F7 joined the cleared wave; it must be cleared again.
                    self.state = WaveState::Fighting;
                    WaveEvent::None
                } else if countdown.tick(delta) {
                    self.next_banner(waves)
                } else {
                    WaveEvent::None
                }
            }
            WaveState::Done => {
                // Only one-off enemies (F3, F7) enter; nothing is cleared or finished.
                let ready = self.spawn_timer.tick(delta);
                if ready
                    && living < waves.max_on_screen()
                    && let Some(kind) = self.queue.pop_front()
                {
                    self.spawn_timer = Countdown::new(waves.spawn_interval());
                    return WaveEvent::Spawn(kind);
                }
                WaveEvent::None
            }
        }
    }

    /// F3 or F7: one more enemy of `kind` joins the current wave, first in its queue. During a
    /// breather, the wave is fought again until it is cleared.
    pub fn push_front(&mut self, kind: EnemyKind) {
        self.queue.push_front(Spawn::Enemy(kind));
        self.spawn_timer = Countdown::new(0.0);
        match self.state {
            WaveState::Breather(_) => self.state = WaveState::Fighting,
            WaveState::Banner(_) | WaveState::Fighting | WaveState::Done => {}
        }
    }

    /// F8: the queue is emptied and the next wave's banner starts at once, skipping any breather.
    /// It counts nothing: the director removes the enemies without a hit.
    pub fn skip(&mut self, waves: &WaveTuning) -> WaveEvent {
        self.queue.clear();
        self.unannounced = false;
        match self.state {
            WaveState::Done => WaveEvent::None,
            WaveState::Banner(_) | WaveState::Fighting | WaveState::Breather(_) => {
                if self.is_last() {
                    self.state = WaveState::Done;
                    WaveEvent::Finished(self.number)
                } else {
                    self.next_banner(waves)
                }
            }
        }
    }
}

/// Sends the run's enemies in waves by the rule in [`WaveProgress::tick`], each from a random edge
/// at a random lane depth. If its exports or the autoloads are missing, it reports one error and
/// never spawns.
#[derive(GodotClass)]
#[class(base = Node)]
pub struct WaveDirector {
    /// The grunt scene (`res://world/grunt.tscn`). Set in the editor.
    #[export]
    grunt_scene: Option<Gd<PackedScene>>,
    /// The brute scene (`res://world/brute.tscn`). Set in the editor.
    #[export]
    brute_scene: Option<Gd<PackedScene>>,
    /// The potion scene (`res://world/potion.tscn`), added where an enemy's death left one. Set in
    /// the editor.
    #[export]
    potion_scene: Option<Gd<PackedScene>>,
    /// The beast scene (`res://world/beast.tscn`, M8); empty where there are no beasts (Ashen
    /// Stand). Set in the editor.
    #[export]
    beast_scene: Option<Gd<PackedScene>>,
    /// The Y-sorted node enemies and potions are added to, before the hero. Set in the editor.
    #[export]
    world: Option<Gd<Node2D>>,
    /// Endless (Ashen Stand, the default) or finite (the stage). Set in the editor.
    #[export]
    mode: WaveMode,
    /// The run's waves; `None` until the first tick with tuning.
    progress: Option<WaveProgress>,
    /// Who holds a turn; the pool's size follows `crowd.max_attack_tokens` every tick.
    tokens: AttackTokens<InstanceId>,
    rng: Gd<RandomNumberGenerator>,
    /// The autoloads it reads every tick; `None` until `ready()` finds them, and for good if not.
    links: Option<Links>,
    base: Base<Node>,
}

/// The autoloads the director reads every tick, found once in `ready()`.
struct Links {
    tuning: Gd<TuningStore>,
    hit_stop: Gd<HitStopTimer>,
    run: Gd<RunTracker>,
}

#[godot_api]
impl INode for WaveDirector {
    fn init(base: Base<Node>) -> Self {
        Self {
            grunt_scene: None,
            brute_scene: None,
            beast_scene: None,
            potion_scene: None,
            world: None,
            mode: WaveMode::Endless,
            progress: None,
            tokens: AttackTokens::new(0),
            rng: RandomNumberGenerator::new_gd(),
            links: None,
            base,
        }
    }

    fn ready(&mut self) {
        self.rng.randomize();
        self.base_mut()
            .set_physics_process_priority(PHYSICS_PRIORITY);
        if self.grunt_scene.is_none()
            || self.brute_scene.is_none()
            || self.potion_scene.is_none()
            || self.world.is_none()
        {
            godot_error!(
                "WaveDirector: `grunt_scene`, `brute_scene`, `potion_scene` and `world` must all be \
                 set in the editor"
            );
            return;
        }
        let tuning = self.base().try_get_node_as::<TuningStore>(TUNING_PATH);
        let hit_stop = self.base().try_get_node_as::<HitStopTimer>(HIT_STOP_PATH);
        let run = self.base().try_get_node_as::<RunTracker>(RUN_PATH);
        match (tuning, hit_stop, run) {
            (Some(tuning), Some(hit_stop), Some(run)) => {
                self.links = Some(Links {
                    tuning,
                    hit_stop,
                    run,
                });
            }
            _ => {
                godot_error!(
                    "WaveDirector: the Tuning, HitStop or Run autoload is missing or has the \
                     wrong type"
                );
            }
        }
    }

    fn physics_process(&mut self, delta: f64) {
        if self.links.is_none() {
            return;
        }
        // Before the freeze check: a kill freezes play, and its potion should show at once.
        self.place_drops();
        let Some(links) = &self.links else {
            return;
        };
        if links.hit_stop.bind().is_frozen()
            || links.run.bind().is_cast_frozen()
            || !links.run.bind().is_playing()
        {
            return;
        }
        let Some(waves) = links.tuning.bind().waves() else {
            return;
        };
        let living = self.living_enemies().len() as u32;
        let extras = self.extras();
        let mode = self.mode;
        let progress = self
            .progress
            .get_or_insert_with(|| Self::start(mode, &waves));
        progress.set_extras(extras);
        let event = progress.tick(living, &waves, delta as f32);
        self.handle(event);
        self.run_crowd();
    }
}

#[godot_api]
impl WaveDirector {
    /// Emitted when a wave's banner starts, with the wave's number (1 at the start of a run).
    /// Handlers must not call back into the director.
    #[signal]
    fn wave_started(number: i64);

    /// Emitted when the last enemy of a fully spawned wave has died; the breather starts.
    /// Handlers must not call back into the director.
    #[signal]
    fn wave_cleared(number: i64);

    /// Finite mode: emitted once the last wave of the list handed to
    /// [`run_waves`](Self::run_waves) is cleared (after its `wave_cleared`). Handlers must not
    /// call back into the director.
    #[signal]
    pub fn waves_finished();

    /// The current wave's number, from 1; 0 before the first tick with tuning.
    #[func]
    pub fn wave(&self) -> i64 {
        self.progress.as_ref().map_or(0, |p| i64::from(p.number()))
    }

    /// Finite mode: whether an encounter's waves are in progress (from `run_waves` until
    /// `waves_finished`); always false in endless mode.
    #[func]
    pub fn is_running(&self) -> bool {
        match self.mode {
            WaveMode::Endless => false,
            WaveMode::Finite => self
                .progress
                .as_ref()
                .is_some_and(|progress| progress.state() != WaveState::Done),
        }
    }

    /// The wave's number while its banner shows, else 0. The banner polls it.
    #[func]
    pub fn banner_wave(&self) -> i64 {
        self.progress
            .as_ref()
            .map_or(0, |progress| match progress.state() {
                WaveState::Banner(_) => i64::from(progress.number()),
                WaveState::Fighting | WaveState::Breather(_) | WaveState::Done => 0,
            })
    }

    /// F3: one more grunt joins the current wave. Nothing at Game Over.
    #[func]
    pub fn spawn_grunt(&mut self) {
        self.spawn_now(EnemyKind::Grunt);
    }

    /// F7: one more brute joins the current wave. Nothing at Game Over.
    #[func]
    pub fn spawn_brute(&mut self) {
        self.spawn_now(EnemyKind::Brute);
    }

    /// Shift+F3 (debug, M8): an idle beast beside `hero` (see `place_beast_beside`).
    #[func]
    pub fn spawn_beast_beside(&mut self, hero: Gd<Hero>) {
        self.place_beast_beside(&hero);
    }

    /// F8: every enemy is removed with no points or kills (freed directly, never through a hit),
    /// the queue is emptied, and the next wave's banner starts at once. Nothing at Game Over.
    #[func]
    pub fn skip_wave(&mut self) {
        if !self.is_playing() {
            return;
        }
        let Some(waves) = self.links.as_ref().and_then(|l| l.tuning.bind().waves()) else {
            return;
        };
        for mut enemy in self.all_enemies() {
            enemy.queue_free();
        }
        let mode = self.mode;
        let progress = self
            .progress
            .get_or_insert_with(|| Self::start(mode, &waves));
        let event = progress.skip(&waves);
        self.handle(event);
    }
}

impl WaveDirector {
    /// Shift+F3 (debug): an idle beast beside `hero`, on the side with more room, inside the
    /// screen and the lane (FR-014). Nothing without a beast scene (Ashen Stand) or before tuning.
    pub fn place_beast_beside(&mut self, hero: &Gd<Hero>) {
        let Some(values) = self
            .links
            .as_ref()
            .and_then(|links| links.tuning.bind().values())
        else {
            return;
        };
        let (Some(scene), Some(mut world)) = (self.beast_scene.clone(), self.world.clone()) else {
            return;
        };
        let Some(mut idle) = scene
            .instantiate()
            .and_then(|node| node.try_cast::<Beast>().ok())
        else {
            godot_error!("WaveDirector: `beast_scene` does not have a Beast at its root");
            return;
        };
        let position = hero.get_position();
        let span = view::current_span(&world);
        let x = beast::dismount_x(
            position.x,
            values.hero().hurtbox_width() / 2.0,
            values.beast().half_width(),
            span,
        );
        idle.set_position(Vector2::new(x, position.y));
        world.add_child(&idle);
        Self::put_before_hero(&mut world, &idle.upcast::<Node>());
    }

    /// One more enemy of `kind` joins the current wave, first in its queue. Nothing at Game Over
    /// or before the first tick with tuning.
    pub fn spawn_now(&mut self, kind: EnemyKind) {
        if !self.is_playing() {
            return;
        }
        if self.progress.is_none() && self.mode == WaveMode::Finite {
            // A one-off before the first encounter: no tuning is needed to be idle.
            self.progress = Some(WaveProgress::idle());
        }
        if let Some(progress) = &mut self.progress {
            progress.push_front(kind);
        }
    }

    /// The boss (`owner`) is attacking: no turn is granted, and turns not yet swung are taken back,
    /// until [`release_turns`](Self::release_turns) (research R8).
    pub fn reserve_turns(&mut self, owner: InstanceId) {
        self.tokens.reserve(owner);
        // At once, not at the director's own step later this frame: a grunt stepping in between
        // could otherwise start a swing while the boss attacks (SC-006).
        self.revoke_unstarted_turns();
    }

    /// Takes back every turn not yet swung (research R8).
    fn revoke_unstarted_turns(&mut self) {
        for mut enemy in self.living_enemies() {
            if enemy.bind().has_turn() {
                enemy.bind_mut().revoke_turn();
            }
        }
    }

    /// The boss (`owner`) has finished attacking: turns are granted again.
    pub fn release_turns(&mut self, owner: InstanceId) {
        self.tokens.release(owner);
    }

    /// Finite mode: starts running `waves` (an encounter's list, never empty), wave 1's banner
    /// first, reported on the next tick; emits nothing itself, so the stage may call it while it
    /// is bound. Ignored in endless mode, before the director is ready, and while not playing.
    pub fn run_waves(&mut self, waves: Vec<WaveSpec>) {
        if self.mode != WaveMode::Finite || waves.is_empty() || !self.is_playing() {
            return;
        }
        let Some(tuning) = self.links.as_ref().and_then(|l| l.tuning.bind().waves()) else {
            return;
        };
        let extras = self.extras();
        self.progress = Some(WaveProgress::finite_with(waves, &tuning, extras));
    }

    /// What two players add to each wave now, from the joined count and the `coop` values.
    fn extras(&self) -> WaveExtras {
        let Some(links) = &self.links else {
            return WaveExtras::default();
        };
        let Some(values) = links.tuning.bind().values() else {
            return WaveExtras::default();
        };
        WaveExtras::new(links.run.bind().joined(), &values.coop())
    }

    /// How a run's waves start in each mode: wave 1 in endless mode, idle in finite mode.
    fn start(mode: WaveMode, waves: &WaveTuning) -> WaveProgress {
        match mode {
            WaveMode::Endless => WaveProgress::first(waves),
            WaveMode::Finite => WaveProgress::idle(),
        }
    }

    /// One pass of the crowd rules, after every enemy has moved this frame: frees the tokens of
    /// enemies that no longer hold a turn, hands free tokens to waiting enemies (an overdue one
    /// first, else the nearest), and
    /// pushes enemies that came too close apart. Enemies never call back into the director, so no
    /// enemy is bound while this runs.
    fn run_crowd(&mut self) {
        let Some(values) = self.links.as_ref().and_then(|l| l.tuning.bind().values()) else {
            return;
        };
        let crowd = values.crowd();
        let players = self.links.as_ref().map_or(1, |l| l.run.bind().joined());
        let mut enemies = self.living_enemies();
        self.tokens.set_capacity(token_capacity(
            crowd.max_attack_tokens(),
            players,
            &values.coop(),
        ));
        let holding: Vec<InstanceId> = enemies
            .iter()
            .filter(|enemy| enemy.bind().has_turn())
            .map(|enemy| enemy.instance_id())
            .collect();
        self.tokens.reconcile(&holding);
        if self.tokens.is_reserved() {
            // The boss is attacking: turns not yet swung go back (research R8).
            self.revoke_unstarted_turns();
        }
        let waiting: Vec<TurnRequest<InstanceId>> = enemies
            .iter()
            .filter_map(|enemy| {
                let enemy_ref = enemy.bind();
                let (distance, waited) = enemy_ref.turn_request()?;
                Some(TurnRequest {
                    id: enemy.instance_id(),
                    cost: enemy_ref.turn_cost()?,
                    distance,
                    waited,
                })
            })
            .collect();
        for id in self.tokens.grant(&waiting, crowd.max_wait_time()) {
            if let Some(enemy) = enemies.iter_mut().find(|e| e.instance_id() == id) {
                enemy.bind_mut().grant_turn();
            }
        }
        let hero = values.hero();
        let depth_scale = hero.horizontal_speed() / hero.vertical_speed();
        let mut in_pass = Vec::new();
        let mut bodies = Vec::new();
        for enemy in enemies {
            if let Some(body) = enemy.bind().crowd_body() {
                bodies.push(body);
                in_pass.push(enemy.clone());
            }
        }
        let offsets = separate(&bodies, crowd.separation_radius(), depth_scale);
        for (mut enemy, (dx, dy)) in in_pass.into_iter().zip(offsets) {
            if dx != 0.0 || dy != 0.0 {
                enemy.bind_mut().nudge(dx, dy);
            }
        }
    }

    /// Whether the run is being played.
    fn is_playing(&self) -> bool {
        self.links
            .as_ref()
            .is_some_and(|links| links.run.bind().is_playing())
    }

    /// Acts on one event of the wave rule.
    fn handle(&mut self, event: WaveEvent) {
        match event {
            WaveEvent::None => {}
            WaveEvent::Spawn(Spawn::Enemy(kind)) => self.spawn(kind),
            WaveEvent::Spawn(Spawn::BeastRider) => self.spawn_rider(),
            WaveEvent::Cleared(number) => {
                self.signals().wave_cleared().emit(i64::from(number));
            }
            WaveEvent::Finished(number) => {
                self.signals().wave_cleared().emit(i64::from(number));
                self.signals().waves_finished().emit();
            }
            WaveEvent::Started(number) => {
                if let Some(links) = self.links.as_mut() {
                    links.run.bind_mut().set_wave(i64::from(number));
                }
                self.signals().wave_started().emit(i64::from(number));
            }
        }
    }

    /// Every enemy in the world, dying ones included.
    fn all_enemies(&self) -> Vec<Gd<Enemy>> {
        self.world.as_ref().map_or_else(Vec::new, |world| {
            world
                .get_children()
                .iter_shared()
                .filter_map(|child| child.try_cast::<Enemy>().ok())
                .collect()
        })
    }

    /// The enemies in the world that are not dying; entering ones count.
    fn living_enemies(&self) -> Vec<Gd<Enemy>> {
        self.all_enemies()
            .into_iter()
            .filter(|enemy| enemy.bind().is_alive())
            .collect()
    }

    /// Adds a potion where each enemy that died since the last tick left one, its feet kept in
    /// the lane, before the hero in the world (as enemies are). F8's removals leave none, because
    /// they are not deaths.
    fn place_drops(&mut self) {
        let Some(values) = self
            .links
            .as_ref()
            .and_then(|links| links.tuning.bind().values())
        else {
            return;
        };
        let (Some(scene), Some(mut world)) = (self.potion_scene.clone(), self.world.clone()) else {
            return;
        };
        for mut enemy in self.all_enemies() {
            let Some((kind, position)) = enemy.bind_mut().take_drop() else {
                continue;
            };
            let Some(mut potion) = scene
                .instantiate()
                .and_then(|node| node.try_cast::<Potion>().ok())
            else {
                godot_error!("WaveDirector: `potion_scene` does not have a Potion at its root");
                return;
            };
            let y = position.y.clamp(values.lane_top(), values.lane_bottom());
            potion.bind_mut().place(kind, Vector2::new(position.x, y));
            world.add_child(&potion);
            Self::put_before_hero(&mut world, &potion.upcast::<Node>());
        }
    }

    /// Moves `node` before the hero among `world`'s children, so the hero wins depth ties.
    fn put_before_hero(world: &mut Gd<Node2D>, node: &Gd<Node>) {
        let hero_index = world
            .get_children()
            .iter_shared()
            .find_map(|child| child.try_cast::<Hero>().ok())
            .map(|hero| hero.get_index());
        if let Some(index) = hero_index {
            world.move_child(node, index);
        }
    }

    /// A grunt riding a beast enters from a random edge at a random depth (research R6): the beast
    /// just off the edge, the grunt seated on it before either enters the tree, so the pair walks
    /// in together. Without a beast scene the grunt enters on foot.
    fn spawn_rider(&mut self) {
        let Some(values) = self
            .links
            .as_ref()
            .and_then(|links| links.tuning.bind().values())
        else {
            return;
        };
        let (Some(beast_scene), Some(grunt_scene), Some(mut world)) = (
            self.beast_scene.clone(),
            self.grunt_scene.clone(),
            self.world.clone(),
        ) else {
            self.spawn(EnemyKind::Grunt);
            return;
        };
        let Some(mut ridden) = beast_scene
            .instantiate()
            .and_then(|node| node.try_cast::<Beast>().ok())
        else {
            godot_error!("WaveDirector: `beast_scene` does not have a Beast at its root");
            return;
        };
        let Some(mut grunt) = grunt_scene
            .instantiate()
            .and_then(|node| node.try_cast::<Enemy>().ok())
        else {
            godot_error!("WaveDirector: the Grunt scene does not have an Enemy at its root");
            return;
        };
        let beast_values = values.beast();
        let half_width = beast_values.half_width();
        let span = view::current_span(&world);
        let edge = if self.rng.randi_range(0, 1) == 0 {
            Facing::Left
        } else {
            Facing::Right
        };
        let x = match edge {
            Facing::Left => span.left - half_width,
            Facing::Right => span.right + half_width,
        };
        let offset = beast_values.depth_offset();
        let rider_y = self
            .rng
            .randf_range(values.lane_top() + offset, values.lane_bottom())
            .max(values.lane_top());
        let feet = beast::beast_feet((x, rider_y), offset);
        ridden.set_position(Vector2::new(feet.0, feet.1));
        grunt.bind_mut().place(edge, Vector2::new(x, rider_y));
        let rider = Rider::Enemy(grunt.instance_id());
        if ridden.bind_mut().take_rider(rider) {
            grunt.bind_mut().ride(ridden.instance_id());
        }
        world.add_child(&ridden);
        Self::put_before_hero(&mut world, &ridden.clone().upcast::<Node>());
        world.add_child(&grunt);
        Self::put_before_hero(&mut world, &grunt.upcast::<Node>());
    }

    /// The boss's Summon: one enemy of `kind` enters at once from `edge` (no wave, no banner),
    /// with its usual values, drops and points.
    pub fn spawn_from(&mut self, kind: EnemyKind, edge: Facing) {
        if self.is_playing() {
            self.spawn_at(kind, Some(edge));
        }
    }

    /// Adds one enemy of `kind` just off a random edge at a random lane depth, before the hero in
    /// the world, so the hero still wins depth ties.
    fn spawn(&mut self, kind: EnemyKind) {
        self.spawn_at(kind, None);
    }

    /// Adds one enemy of `kind` just off `edge` (a random one with `None`) at a random lane depth,
    /// before the hero in the world.
    fn spawn_at(&mut self, kind: EnemyKind, edge: Option<Facing>) {
        let Some(values) = self
            .links
            .as_ref()
            .and_then(|links| links.tuning.bind().values())
        else {
            return;
        };
        // The director's one choice by kind: which scene to add.
        let scene = match kind {
            EnemyKind::Grunt => self.grunt_scene.clone(),
            EnemyKind::Brute => self.brute_scene.clone(),
        };
        let (Some(scene), Some(mut world)) = (scene, self.world.clone()) else {
            return;
        };
        let Some(mut enemy) = scene
            .instantiate()
            .and_then(|node| node.try_cast::<Enemy>().ok())
        else {
            godot_error!("WaveDirector: the {kind:?} scene does not have an Enemy at its root");
            return;
        };
        let half_width = values.enemy(kind).hurtbox_width() / 2.0;
        // Just beyond an edge of the screen as it is now, the locked screen during an encounter.
        let span = view::current_span(&world);
        let edge = edge.unwrap_or_else(|| {
            if self.rng.randi_range(0, 1) == 0 {
                Facing::Left
            } else {
                Facing::Right
            }
        });
        let x = match edge {
            Facing::Left => span.left - half_width,
            Facing::Right => span.right + half_width,
        };
        let depth = self
            .rng
            .randf_range(values.lane_top(), values.lane_bottom());
        enemy.bind_mut().place(edge, Vector2::new(x, depth));
        world.add_child(&enemy);
        Self::put_before_hero(&mut world, &enemy.upcast::<Node>());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Values deliberately different from the starting values in tuning.json, and exact in binary
    // so whole numbers of ticks add up to them without rounding.
    const INTERVAL: f32 = 0.5;
    const BREATHER: f32 = 1.25;
    const BANNER: f32 = 0.75;
    const MAX_ON_SCREEN: u32 = 4;
    const TICK: f32 = 0.125;

    fn spec(grunts: u32, brutes: u32) -> WaveSpec {
        WaveSpec::new(grunts, brutes)
    }

    fn waves_with(extra: u32, every: u32) -> WaveTuning {
        WaveTuning::for_tests(
            vec![spec(1, 0), spec(3, 0), spec(2, 1)],
            extra,
            every,
            (INTERVAL, BREATHER, BANNER),
            MAX_ON_SCREEN,
        )
    }

    fn waves() -> WaveTuning {
        waves_with(2, 3)
    }

    /// Ticks `progress` with `living` enemies until `seconds` have passed, collecting the events.
    fn run_for(
        progress: &mut WaveProgress,
        living: u32,
        waves: &WaveTuning,
        seconds: f32,
    ) -> Vec<WaveEvent> {
        let ticks = (seconds / TICK).round() as usize;
        (0..ticks)
            .map(|_| progress.tick(living, waves, TICK))
            .filter(|event| *event != WaveEvent::None)
            .collect()
    }

    /// A progress past wave 1's banner, in `Fighting` with its queue full.
    fn fighting() -> (WaveProgress, WaveTuning) {
        let waves = waves();
        let mut progress = WaveProgress::first(&waves);
        assert_eq!(progress.tick(0, &waves, TICK), WaveEvent::Started(1));
        run_for(&mut progress, 0, &waves, BANNER);
        assert_eq!(progress.state(), WaveState::Fighting);
        (progress, waves)
    }

    // --- Composition. ---

    #[test]
    fn written_waves_come_from_the_list() {
        let waves = waves();
        assert_eq!(composition(1, &waves), spec(1, 0));
        assert_eq!(composition(2, &waves), spec(3, 0));
        assert_eq!(composition(3, &waves), spec(2, 1));
    }

    #[test]
    fn waves_past_the_list_follow_the_escalation_rule() {
        let waves = waves();
        // Last written wave: 2 grunts, 1 brute. +2 grunts per wave, +1 brute every 3 waves.
        assert_eq!(composition(4, &waves), spec(4, 1));
        assert_eq!(composition(5, &waves), spec(6, 1));
        assert_eq!(composition(6, &waves), spec(8, 2));
        assert_eq!(composition(9, &waves), spec(14, 3));
    }

    #[test]
    fn brute_every_zero_adds_no_brutes() {
        let waves = waves_with(1, 0);
        assert_eq!(composition(10, &waves), spec(9, 1));
    }

    #[test]
    fn no_wave_is_smaller_than_the_one_before_past_the_list() {
        for (extra, every) in [(2, 3), (0, 1), (1, 0)] {
            let waves = waves_with(extra, every);
            let last_written = waves.list().len() as u32;
            for n in last_written..last_written + 20 {
                assert!(
                    composition(n + 1, &waves).total() >= composition(n, &waves).total(),
                    "wave {n} → {} with {extra}/{every}",
                    n + 1
                );
            }
        }
    }

    #[test]
    fn the_spawn_queue_spreads_brutes() {
        const G: Spawn = Spawn::Enemy(EnemyKind::Grunt);
        const B: Spawn = Spawn::Enemy(EnemyKind::Brute);
        assert_eq!(spawn_queue(spec(3, 1)), vec![G, B, G, G]);
        assert_eq!(spawn_queue(spec(4, 0)), vec![G, G, G, G]);
        assert_eq!(spawn_queue(spec(0, 2)), vec![B, B]);
        let queue = spawn_queue(spec(7, 2));
        assert_eq!(queue.len(), 9);
        assert_eq!(queue.iter().filter(|k| **k == B).count(), 2);
        assert_ne!(queue[queue.len() - 1], B, "brutes do not all come last");
        assert_ne!(queue[0], B, "brutes do not all come first");
    }

    // --- The wave tick. ---

    #[test]
    fn a_run_starts_with_wave_ones_banner() {
        let waves = waves();
        let mut progress = WaveProgress::first(&waves);
        assert_eq!(progress.number(), 1);
        assert!(matches!(progress.state(), WaveState::Banner(_)));
        assert_eq!(progress.tick(0, &waves, TICK), WaveEvent::Started(1));
        // The queue is filled as the banner starts; the banner holds for its time.
        assert_eq!(progress.queued(), vec![Spawn::Enemy(EnemyKind::Grunt)]);
        let events = run_for(&mut progress, 0, &waves, BANNER - TICK);
        assert!(events.is_empty(), "{events:?}");
        assert!(matches!(progress.state(), WaveState::Banner(_)));
        progress.tick(0, &waves, TICK);
        assert_eq!(progress.state(), WaveState::Fighting);
    }

    #[test]
    fn a_reload_during_the_banner_applies_from_the_next_wave() {
        let waves = waves();
        let mut progress = WaveProgress::first(&waves);
        progress.tick(0, &waves, TICK);
        let reloaded = WaveTuning::for_tests(
            vec![spec(4, 0), spec(5, 0)],
            1,
            0,
            (INTERVAL, BREATHER, BANNER),
            MAX_ON_SCREEN,
        );
        run_for(&mut progress, 0, &reloaded, BANNER);
        assert_eq!(
            progress.queued(),
            vec![Spawn::Enemy(EnemyKind::Grunt)],
            "wave 1 keeps its queue"
        );
        assert_eq!(progress.skip(&reloaded), WaveEvent::Started(2));
        assert_eq!(
            progress.queued().len(),
            5,
            "wave 2 follows the reloaded list"
        );
    }

    #[test]
    fn enemies_enter_one_interval_apart() {
        let waves = WaveTuning::for_tests(
            vec![spec(3, 0)],
            1,
            0,
            (INTERVAL, BREATHER, BANNER),
            MAX_ON_SCREEN,
        );
        let mut progress = WaveProgress::first(&waves);
        progress.tick(0, &waves, TICK);
        run_for(&mut progress, 0, &waves, BANNER);
        // First at once, then one every INTERVAL.
        assert_eq!(
            progress.tick(0, &waves, TICK),
            WaveEvent::Spawn(Spawn::Enemy(EnemyKind::Grunt))
        );
        let events = run_for(&mut progress, 1, &waves, INTERVAL - TICK);
        assert!(events.is_empty(), "{events:?}");
        assert_eq!(
            progress.tick(1, &waves, TICK),
            WaveEvent::Spawn(Spawn::Enemy(EnemyKind::Grunt))
        );
    }

    #[test]
    fn the_on_screen_maximum_holds_the_queue() {
        let (mut progress, waves) = fighting();
        progress.push_front(EnemyKind::Grunt);
        let events = run_for(&mut progress, MAX_ON_SCREEN, &waves, 3.0);
        assert!(events.is_empty(), "{events:?}");
        assert_eq!(
            progress.tick(MAX_ON_SCREEN - 1, &waves, TICK),
            WaveEvent::Spawn(Spawn::Enemy(EnemyKind::Grunt))
        );
    }

    #[test]
    fn no_clear_while_enemies_live_or_wait_to_enter() {
        let (mut progress, waves) = fighting();
        // Queue not empty: no clear even with none alive.
        assert_eq!(
            progress.tick(0, &waves, TICK),
            WaveEvent::Spawn(Spawn::Enemy(EnemyKind::Grunt))
        );
        // Queue empty, one alive: still fighting.
        let events = run_for(&mut progress, 1, &waves, 5.0);
        assert!(events.is_empty(), "{events:?}");
        assert_eq!(progress.state(), WaveState::Fighting);
        // The last one dies.
        assert_eq!(progress.tick(0, &waves, TICK), WaveEvent::Cleared(1));
        assert!(matches!(progress.state(), WaveState::Breather(_)));
    }

    #[test]
    fn the_breather_then_the_next_banner() {
        let (mut progress, waves) = fighting();
        progress.tick(0, &waves, TICK);
        assert_eq!(progress.tick(0, &waves, TICK), WaveEvent::Cleared(1));
        let events = run_for(&mut progress, 0, &waves, BREATHER - TICK);
        assert!(events.is_empty(), "{events:?}");
        assert_eq!(progress.tick(0, &waves, TICK), WaveEvent::Started(2));
        assert_eq!(progress.number(), 2);
        assert!(matches!(progress.state(), WaveState::Banner(_)));
        assert_eq!(progress.queued().len(), 3);
    }

    #[test]
    fn an_enemy_during_the_breather_returns_to_fighting() {
        let (mut progress, waves) = fighting();
        progress.tick(0, &waves, TICK);
        assert_eq!(progress.tick(0, &waves, TICK), WaveEvent::Cleared(1));
        progress.tick(0, &waves, TICK);
        assert_eq!(progress.tick(1, &waves, TICK), WaveEvent::None);
        assert_eq!(progress.state(), WaveState::Fighting);
        assert_eq!(progress.number(), 1);
        assert_eq!(progress.tick(0, &waves, TICK), WaveEvent::Cleared(1));
    }

    #[test]
    fn push_front_puts_a_kind_first_and_zeroes_the_timer() {
        let (mut progress, waves) = fighting();
        assert_eq!(
            progress.tick(0, &waves, TICK),
            WaveEvent::Spawn(Spawn::Enemy(EnemyKind::Grunt))
        );
        progress.push_front(EnemyKind::Brute);
        assert_eq!(progress.queued(), vec![Spawn::Enemy(EnemyKind::Brute)]);
        // No interval wait: it enters on the next tick.
        assert_eq!(
            progress.tick(1, &waves, TICK),
            WaveEvent::Spawn(Spawn::Enemy(EnemyKind::Brute))
        );
    }

    #[test]
    fn a_kind_pushed_during_the_banner_stays_first() {
        let waves = waves();
        let mut progress = WaveProgress::first(&waves);
        progress.tick(0, &waves, TICK);
        progress.push_front(EnemyKind::Brute);
        assert!(matches!(progress.state(), WaveState::Banner(_)));
        run_for(&mut progress, 0, &waves, BANNER);
        assert_eq!(
            progress.queued(),
            vec![
                Spawn::Enemy(EnemyKind::Brute),
                Spawn::Enemy(EnemyKind::Grunt)
            ]
        );
    }

    #[test]
    fn push_front_during_the_breather_returns_to_fighting() {
        let (mut progress, waves) = fighting();
        progress.tick(0, &waves, TICK);
        assert_eq!(progress.tick(0, &waves, TICK), WaveEvent::Cleared(1));
        progress.push_front(EnemyKind::Grunt);
        assert_eq!(progress.state(), WaveState::Fighting);
        assert_eq!(
            progress.tick(0, &waves, TICK),
            WaveEvent::Spawn(Spawn::Enemy(EnemyKind::Grunt))
        );
    }

    #[test]
    fn skip_empties_the_queue_and_starts_the_next_banner() {
        let (mut progress, waves) = fighting();
        progress.push_front(EnemyKind::Brute);
        assert_eq!(progress.skip(&waves), WaveEvent::Started(2));
        assert_eq!(progress.number(), 2);
        // Only wave 2's own queue: nothing of wave 1's is left.
        assert_eq!(progress.queued().len(), 3);
        assert!(!progress.queued().contains(&Spawn::Enemy(EnemyKind::Brute)));
        assert!(matches!(progress.state(), WaveState::Banner(_)));
        // From a breather too, with no wait.
        let (mut progress, waves) = fighting();
        progress.tick(0, &waves, TICK);
        progress.tick(0, &waves, TICK);
        assert!(matches!(progress.state(), WaveState::Breather(_)));
        assert_eq!(progress.skip(&waves), WaveEvent::Started(2));
    }

    // --- Finite mode. ---

    /// An encounter's list, deliberately unlike `waves()`'s list.
    fn encounter() -> Vec<WaveSpec> {
        vec![spec(2, 0), spec(0, 1), spec(1, 1)]
    }

    /// Plays a finite progress through: each banner, each enemy entering and dying at once.
    /// Returns every event in order.
    fn play_through(progress: &mut WaveProgress, waves: &WaveTuning) -> Vec<WaveEvent> {
        let mut events = Vec::new();
        for _ in 0..10_000 {
            let event = progress.tick(0, waves, TICK);
            if event != WaveEvent::None {
                events.push(event);
            }
            if matches!(event, WaveEvent::Finished(_)) {
                break;
            }
        }
        events
    }

    #[test]
    fn a_finite_list_runs_exactly_its_waves_in_order() {
        // Escalation values that would add enemies to every wave if they applied.
        let waves = waves_with(5, 1);
        let mut progress = WaveProgress::finite(encounter(), &waves);
        let events = play_through(&mut progress, &waves);
        const G: Spawn = Spawn::Enemy(EnemyKind::Grunt);
        const B: Spawn = Spawn::Enemy(EnemyKind::Brute);
        use WaveEvent::{Cleared, Finished, Started};
        let spawn = WaveEvent::Spawn;
        assert_eq!(
            events,
            vec![
                Started(1),
                spawn(G),
                spawn(G),
                Cleared(1),
                Started(2),
                spawn(B),
                Cleared(2),
                Started(3),
                // spawn_queue's spreading rule puts a lone brute first in a wave of two.
                spawn(B),
                spawn(G),
                Finished(3),
            ]
        );
    }

    #[test]
    fn the_last_wave_finishes_once_with_no_breather_after_it() {
        let waves = waves();
        let mut progress = WaveProgress::finite(vec![spec(1, 0)], &waves);
        let events = play_through(&mut progress, &waves);
        assert_eq!(events.last(), Some(&WaveEvent::Finished(1)));
        assert_eq!(progress.state(), WaveState::Done);
        let after = run_for(&mut progress, 0, &waves, BREATHER * 4.0);
        assert!(after.is_empty(), "nothing after the list: {after:?}");
    }

    #[test]
    fn a_finite_wave_waits_for_its_enemies_like_an_endless_one() {
        let waves = waves();
        let mut progress = WaveProgress::finite(vec![spec(1, 0)], &waves);
        progress.tick(0, &waves, TICK);
        run_for(&mut progress, 0, &waves, BANNER);
        assert_eq!(
            progress.tick(0, &waves, TICK),
            WaveEvent::Spawn(Spawn::Enemy(EnemyKind::Grunt))
        );
        let held = run_for(&mut progress, 1, &waves, 5.0);
        assert!(held.is_empty(), "one enemy still alive: {held:?}");
        assert_eq!(progress.tick(0, &waves, TICK), WaveEvent::Finished(1));
    }

    #[test]
    fn skip_moves_to_the_next_wave_and_finishes_after_the_last() {
        let waves = waves();
        let mut progress = WaveProgress::finite(encounter(), &waves);
        progress.tick(0, &waves, TICK);
        assert_eq!(progress.skip(&waves), WaveEvent::Started(2));
        assert_eq!(progress.queued(), vec![Spawn::Enemy(EnemyKind::Brute)]);
        assert_eq!(progress.skip(&waves), WaveEvent::Started(3));
        assert_eq!(progress.skip(&waves), WaveEvent::Finished(3));
        assert_eq!(progress.state(), WaveState::Done);
        assert!(progress.queued().is_empty());
        assert_eq!(
            progress.skip(&waves),
            WaveEvent::None,
            "nothing to skip when done"
        );
    }

    #[test]
    fn a_one_off_enemy_with_no_list_running_spawns_and_finishes_nothing() {
        let waves = waves();
        for mut progress in [WaveProgress::idle(), {
            let mut done = WaveProgress::finite(vec![spec(1, 0)], &waves);
            play_through(&mut done, &waves);
            done
        }] {
            progress.push_front(EnemyKind::Brute);
            assert_eq!(progress.state(), WaveState::Done);
            assert_eq!(
                progress.tick(0, &waves, TICK),
                WaveEvent::Spawn(Spawn::Enemy(EnemyKind::Brute))
            );
            let after = run_for(&mut progress, 0, &waves, BREATHER * 4.0);
            assert!(after.is_empty(), "no clear, finish or banner: {after:?}");
            assert_eq!(progress.state(), WaveState::Done);
        }
    }

    #[test]
    fn an_idle_progress_announces_nothing() {
        let waves = waves();
        let mut progress = WaveProgress::idle();
        let events = run_for(&mut progress, 0, &waves, 10.0);
        assert!(events.is_empty(), "{events:?}");
    }

    // --- Two players (M7, T038). ---

    #[test]
    fn one_player_meets_the_encounter_as_written() {
        let coop = CoopTuning::for_tests(2, 2, 1);
        for index in 0..4 {
            assert_eq!(scaled_wave(spec(3, 1), index, 1, &coop), spec(3, 1));
        }
        assert_eq!(token_capacity(2, 1, &coop), 2);
    }

    #[test]
    fn two_players_add_grunts_to_every_wave_and_a_brute_to_every_nth() {
        let coop = CoopTuning::for_tests(2, 2, 1);
        assert_eq!(scaled_wave(spec(3, 0), 0, 2, &coop), spec(5, 0));
        assert_eq!(scaled_wave(spec(3, 0), 1, 2, &coop), spec(5, 1));
        assert_eq!(scaled_wave(spec(3, 1), 2, 2, &coop), spec(5, 1));
        assert_eq!(scaled_wave(spec(3, 1), 3, 2, &coop), spec(5, 2));
        assert_eq!(token_capacity(2, 2, &coop), 3);
    }

    #[test]
    fn an_interval_of_zero_never_adds_a_brute() {
        let coop = CoopTuning::for_tests(1, 0, 0);
        for index in 0..5 {
            assert_eq!(scaled_wave(spec(2, 0), index, 2, &coop), spec(3, 0));
        }
    }

    #[test]
    fn extras_set_mid_wave_apply_from_the_next_banner() {
        let waves = waves();
        let coop = CoopTuning::for_tests(2, 1, 0);
        let mut progress = WaveProgress::finite(vec![spec(1, 0), spec(1, 0)], &waves);
        // Wave 1 was queued for one player; player 2 joins during it.
        progress.set_extras(WaveExtras::new(2, &coop));
        assert_eq!(
            progress.queued().len(),
            1,
            "the running wave keeps its size"
        );
        let banner = progress.next_banner(&waves);
        assert_eq!(banner, WaveEvent::Started(2));
        // Wave 2: 1 grunt + 2 extra, and with an interval of 1 an extra brute.
        assert_eq!(progress.queued().len(), 1 + 3 + 1);
    }

    #[test]
    fn an_encounter_started_with_two_players_scales_its_first_wave() {
        let waves = waves();
        let coop = CoopTuning::for_tests(2, 0, 0);
        let progress =
            WaveProgress::finite_with(vec![spec(1, 0)], &waves, WaveExtras::new(2, &coop));
        assert_eq!(progress.queued().len(), 3);
    }

    // --- Beast riders (M8). ---

    #[test]
    fn a_beast_rider_enters_after_the_first_enemy_and_counts_once() {
        let riding = WaveSpec {
            beast_riders: 1,
            ..spec(4, 0)
        };
        let queue = spawn_queue(riding);
        assert_eq!(queue.len(), 5);
        assert_eq!(queue[1], Spawn::BeastRider);
        assert_eq!(queue.iter().filter(|s| **s == Spawn::BeastRider).count(), 1);
        assert_eq!(riding.total(), 5);
        let alone = WaveSpec {
            beast_riders: 1,
            ..spec(0, 0)
        };
        assert_eq!(spawn_queue(alone), vec![Spawn::BeastRider]);
    }

    #[test]
    fn two_players_and_endless_waves_add_no_beasts() {
        let coop = CoopTuning::for_tests(2, 1, 0);
        let riding = WaveSpec {
            beast_riders: 1,
            ..spec(4, 0)
        };
        let scaled = scaled_wave(riding, 0, 2, &coop);
        assert_eq!(scaled.beast_riders, 1);
        assert_eq!(scaled.grunts, 6);
        let waves = waves_with(1, 2);
        assert_eq!(composition(20, &waves).beast_riders, 0);
    }
}
