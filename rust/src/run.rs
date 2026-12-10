//! The run: from wave 1 to the fall of every joined hero (or Stage Clear), and the restart that
//! begins the next one.
//!
//! It is the `Run` autoload, so it outlives the scene: the restart reloads the scene, which
//! rebuilds the heroes, the wave director, the HUD and the Game Over screen, and leaves nothing of
//! the old run behind. The tuning autoload is not reloaded, so values changed with F5 survive, and
//! neither is this one, so the session bests, who has joined and which gamepad each player holds
//! survive until the game closes (M7, research R2). Nothing is written to disk.
//!
//! It also holds the cast freeze, counted apart from the impact freeze, which stops everyone but
//! the caster while a spell is cast, and the random generator that rolls potion drops. A restart
//! clears the freeze and reseeds the generator.

use godot::classes::{
    INode, Input, InputEvent, InputEventJoypadButton, InputMap, Node, RandomNumberGenerator,
};
use godot::global::JoyButton;
use godot::prelude::*;

use crate::hit_stop::HitStopTimer;
use crate::player::{MAX_PLAYERS, PadClaims, PadOutcome, PadPress, PlayerId};
use crate::potion::{PotionKind, drop_from_rolls};

/// The Input Map action that restarts the run, in every build.
const RESTART_ACTION: &str = "game_restart";

/// Where the `HitStop` autoload lives in the scene tree.
const HIT_STOP_PATH: &str = "/root/HitStop";

/// Whether the run is still being played.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunState {
    /// At least one joined hero is up; enemies hunt, the waves come.
    Playing,
    /// Every joined hero has fallen; only the restart does anything.
    GameOver,
    /// The stage's final encounter is cleared; only the restart does anything.
    StageClear,
}

/// Whether a run is played by one player or two: one-player and two-player runs keep separate
/// session bests (clarified, FR-015). A run becomes two-player the moment player 2 joins and stays
/// so; after a restart it is two-player from the start if both are joined.
#[derive(GodotConvert, Debug, Clone, Copy, PartialEq, Eq)]
#[godot(via = i64)]
pub enum RunKind {
    /// Player 1 alone.
    OnePlayer = 1,
    /// Both players.
    TwoPlayer = 2,
}

impl RunKind {
    /// The kind of a run with `joined` players.
    fn from_joined(joined: usize) -> Self {
        if joined >= MAX_PLAYERS {
            Self::TwoPlayer
        } else {
            Self::OnePlayer
        }
    }

    /// The kind's place in the bests' array.
    fn slot(self) -> usize {
        match self {
            Self::OnePlayer => 0,
            Self::TwoPlayer => 1,
        }
    }
}

/// One player's numbers this run.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PlayerStats {
    /// Points this player scored.
    pub score: i64,
    /// Enemies this player killed.
    pub kills: i64,
}

/// The run's state, who has joined and who is down, each player's kills and score, the wave, the
/// elapsed time, and the session bests, with no Godot types, so its rules are unit-tested.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RunRecord {
    state: RunState,
    /// Who has joined: player 1 always; player 2 from their join until the game closes.
    joined: [bool; MAX_PLAYERS],
    /// Who is fallen and not yet revived.
    down: [bool; MAX_PLAYERS],
    /// Each player's numbers this run.
    stats: [PlayerStats; MAX_PLAYERS],
    /// One player or two, for the best.
    kind: RunKind,
    /// The wave whose banner last started; 0 before the first.
    wave: i64,
    /// The highest total of any run this session, by kind; this one counted once it ends.
    bests: [i64; 2],
    /// Seconds played this run, freezes included; stops when the run ends.
    elapsed: f64,
    /// Whether the run ended in Stage Clear by defeating the stage's boss.
    boss_defeated: bool,
}

impl RunRecord {
    /// A fresh session: playing, player 1 alone, nothing counted, no bests yet.
    pub fn new() -> Self {
        let mut joined = [false; MAX_PLAYERS];
        joined[PlayerId::ONE.slot()] = true;
        Self {
            state: RunState::Playing,
            joined,
            down: [false; MAX_PLAYERS],
            stats: [PlayerStats::default(); MAX_PLAYERS],
            kind: RunKind::OnePlayer,
            wave: 0,
            bests: [0; 2],
            elapsed: 0.0,
            boss_defeated: false,
        }
    }

    /// The run's state.
    pub fn state(&self) -> RunState {
        self.state
    }

    /// Enemies killed this run, by every player.
    pub fn kills(&self) -> i64 {
        self.stats.iter().map(|s| s.kills).sum()
    }

    /// Points scored this run, by every player: the run's total.
    pub fn score(&self) -> i64 {
        self.stats.iter().map(|s| s.score).sum()
    }

    /// `player`'s numbers this run.
    pub fn stats(&self, player: PlayerId) -> PlayerStats {
        self.stats[player.slot()]
    }

    /// Whether `player` has joined.
    pub fn is_joined(&self, player: PlayerId) -> bool {
        self.joined[player.slot()]
    }

    /// Whether `player` is fallen and not yet revived.
    pub fn is_down(&self, player: PlayerId) -> bool {
        self.down[player.slot()]
    }

    /// How many players have joined: 1 or 2.
    pub fn joined_count(&self) -> usize {
        self.joined.iter().filter(|joined| **joined).count()
    }

    /// One player or two.
    pub fn kind(&self) -> RunKind {
        self.kind
    }

    /// The wave reached: the one whose banner last started.
    pub fn wave(&self) -> i64 {
        self.wave
    }

    /// The highest total of any finished run of this run's kind this session.
    pub fn best(&self) -> i64 {
        self.bests[self.kind.slot()]
    }

    /// `player` joins, while playing; true if they were not joined yet. Player 2's join makes the
    /// run a two-player one for good.
    pub fn join(&mut self, player: PlayerId) -> bool {
        match self.state {
            RunState::Playing if !self.is_joined(player) => {
                self.joined[player.slot()] = true;
                self.kind = RunKind::from_joined(self.joined_count());
                true
            }
            RunState::Playing | RunState::GameOver | RunState::StageClear => false,
        }
    }

    /// Counts one kill worth `points` for `player`. An enemy adds its kill when it starts dying,
    /// so only while playing; true if it was counted.
    pub fn add_kill(&mut self, player: PlayerId, points: i64) -> bool {
        match self.state {
            RunState::Playing => {
                let stats = &mut self.stats[player.slot()];
                stats.kills += 1;
                stats.score += points;
                true
            }
            RunState::GameOver | RunState::StageClear => false,
        }
    }

    /// Records the wave whose banner started, while playing.
    pub fn set_wave(&mut self, wave: i64) {
        match self.state {
            RunState::Playing => self.wave = wave,
            RunState::GameOver | RunState::StageClear => {}
        }
    }

    /// `player`'s hero fell; true if that ended the run, which happens once every joined hero is
    /// down (FR-014): with one player, at once.
    pub fn hero_fell(&mut self, player: PlayerId) -> bool {
        if !matches!(self.state, RunState::Playing) {
            return false;
        }
        self.down[player.slot()] = true;
        let all_down = PlayerId::all()
            .into_iter()
            .filter(|p| self.is_joined(*p))
            .all(|p| self.is_down(p));
        all_down && self.end_run()
    }

    /// `player`'s hero got back up.
    pub fn hero_revived(&mut self, player: PlayerId) {
        self.down[player.slot()] = false;
    }

    /// Ends the run, folding its total into its kind's best; true only the first time, so
    /// `game_over` is announced once.
    pub fn end_run(&mut self) -> bool {
        match self.state {
            RunState::Playing => {
                self.state = RunState::GameOver;
                self.fold_best();
                true
            }
            RunState::GameOver | RunState::StageClear => false,
        }
    }

    /// Ends the run in Stage Clear, folding its total into its kind's best; true only if the run
    /// was still being played, so `stage_cleared` is announced once and never after Game Over.
    pub fn clear_stage(&mut self, boss_defeated: bool) -> bool {
        match self.state {
            RunState::Playing => {
                self.state = RunState::StageClear;
                self.boss_defeated = boss_defeated;
                self.fold_best();
                true
            }
            RunState::GameOver | RunState::StageClear => false,
        }
    }

    /// Whether the run ended in Stage Clear by defeating the stage's boss.
    pub fn boss_defeated(&self) -> bool {
        self.boss_defeated
    }

    /// Seconds played this run, freezes included.
    pub fn elapsed(&self) -> f64 {
        self.elapsed
    }

    /// Adds `delta` seconds to the elapsed time while the run is being played.
    pub fn tick(&mut self, delta: f64) {
        match self.state {
            RunState::Playing => self.elapsed += delta,
            RunState::GameOver | RunState::StageClear => {}
        }
    }

    /// Back to a fresh run with the same players joined (all up, nothing counted), keeping the
    /// bests, with this run's total folded in first (a run ended with R counts too).
    pub fn reset(&mut self) {
        self.fold_best();
        let (joined, bests) = (self.joined, self.bests);
        *self = Self {
            joined,
            bests,
            ..Self::new()
        };
        self.kind = RunKind::from_joined(self.joined_count());
    }

    /// Folds the run's total into its kind's best.
    fn fold_best(&mut self) {
        let slot = self.kind.slot();
        self.bests[slot] = self.bests[slot].max(self.score());
    }
}

impl Default for RunRecord {
    fn default() -> Self {
        Self::new()
    }
}

/// The spell's freeze: while any hero is casting, everything but the casters skips its step.
/// A count, not a flag, so two heroes casting at once end it only when both are done.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CastFreeze {
    casts: u32,
}

impl CastFreeze {
    /// A hero started casting.
    pub fn begin(&mut self) {
        self.casts += 1;
    }

    /// A hero's cast ended; never below none.
    pub fn end(&mut self) {
        self.casts = self.casts.saturating_sub(1);
    }

    /// Whether any cast is in progress.
    pub fn is_frozen(&self) -> bool {
        self.casts > 0
    }
}

/// Keeps the run's state and kills, and restarts the run on `game_restart`; registered as the
/// autoload `Run`.
///
/// The autoload name differs from this class name on purpose: in GDScript an autoload with the
/// same name as a class hides the class and breaks typed code that uses it.
#[derive(GodotClass)]
#[class(base = Node)]
pub struct RunTracker {
    record: RunRecord,
    /// The spell's freeze, in its own count apart from `HitStop`, because the caster keeps running.
    cast_freeze: CastFreeze,
    /// Rolls every death's potion; reseeded on each restart (research R10).
    rng: Gd<RandomNumberGenerator>,
    /// The restart action, once checked to exist; `None` if the Input Map lacks it.
    restart_action: Option<StringName>,
    /// Which gamepad each player holds; kept across restarts until the game closes.
    pads: PadClaims,
    /// A player a gamepad's attack asked to join, waiting for the stage to bring them in.
    join_request: Option<PlayerId>,
    base: Base<Node>,
}

#[godot_api]
impl INode for RunTracker {
    fn init(base: Base<Node>) -> Self {
        // A run is playing from the moment the game starts.
        Self {
            record: RunRecord::new(),
            cast_freeze: CastFreeze::default(),
            rng: RandomNumberGenerator::new_gd(),
            restart_action: None,
            pads: PadClaims::default(),
            join_request: None,
            base,
        }
    }

    fn ready(&mut self) {
        self.rng.randomize();
        if InputMap::singleton().has_action(RESTART_ACTION) {
            self.restart_action = Some(StringName::from(RESTART_ACTION));
        } else {
            godot_error!("Run: input action `{RESTART_ACTION}` is missing from the Input Map");
        }
    }

    fn process(&mut self, delta: f64) {
        // Every frame, freezes included: the spec counts them in the run's time.
        self.record.tick(delta);
        // Read every frame, frozen or not, in every build: the restart must always work.
        let pressed = self
            .restart_action
            .as_ref()
            .is_some_and(|action| Input::singleton().is_action_just_pressed(action));
        if pressed {
            self.restart();
        }
    }

    /// Gamepad presses claim pads (research R4): a button or D-pad press on a free pad gives it to
    /// a player by the clarified rule, and attack on a free pad before player 2 joined asks for
    /// player 2 to join with it. Stick motion never claims. The event is not consumed: the pad's
    /// own actions still see it once `InputSetup` has bound them.
    fn input(&mut self, event: Gd<InputEvent>) {
        let Ok(button) = event.try_cast::<InputEventJoypadButton>() else {
            return;
        };
        if !button.is_pressed() {
            return;
        }
        let press = if button.get_button_index() == JoyButton::A {
            PadPress::Attack
        } else {
            PadPress::Other
        };
        let device = i64::from(button.get_device());
        let p2_joined = self.record.is_joined(PlayerId::TWO);
        match self.pads.press(device, press, p2_joined) {
            PadOutcome::Claimed(player) => {
                self.signals().pad_claimed().emit(player.index(), device);
            }
            PadOutcome::JoinWith(player) => {
                self.join_request = Some(player);
                self.signals().pad_claimed().emit(player.index(), device);
            }
            PadOutcome::Owned(_) | PadOutcome::Ignored => {}
        }
    }
}

#[godot_api]
impl RunTracker {
    /// Emitted once per run, when every joined hero has fallen, with the run's totals Game Over
    /// shows: kills, score and wave reached, the best of this run's kind with this run counted,
    /// and the seconds played; per-player numbers are read through the getters. Handlers use the arguments and call nothing on `Run` during the emit.
    #[signal]
    fn game_over(kills: i64, score: i64, wave: i64, best: i64, time: f64);

    /// Emitted once per run, when the stage's final encounter is cleared, with everything Stage
    /// Clear shows: the run's kills, score and seconds played, the session best with this run
    /// counted, and whether the stage's boss was defeated. Never after Game Over. Handlers use the
    /// arguments and call nothing on `Run` during the emit.
    #[signal]
    fn stage_cleared(kills: i64, score: i64, time: f64, best: i64, boss_defeated: bool);

    /// Emitted when a kill adds points, with the run's new total. Handlers use the argument.
    #[signal]
    fn score_changed(score: i64);

    /// Emitted when a gamepad becomes a player's (`index` 1 or 2), with the pad's device id;
    /// `InputSetup` binds that pad's buttons to the player's actions.
    #[signal]
    fn pad_claimed(index: i64, device: i64);

    /// Emitted when a player joins (`index` 2): the HUD swaps the join prompt for their panel.
    #[signal]
    fn player_joined(index: i64);

    /// Whether the player with `index` (1 or 2) has joined; false for any other number.
    #[func]
    pub fn is_joined(&self, index: i64) -> bool {
        PlayerId::try_new(index).is_some_and(|player| self.record.is_joined(player))
    }

    /// How many players have joined: 1 or 2.
    #[func]
    pub fn joined_count(&self) -> i64 {
        self.record.joined_count() as i64
    }

    /// Whether the player with `index` is fallen and not yet revived.
    #[func]
    pub fn is_down(&self, index: i64) -> bool {
        PlayerId::try_new(index).is_some_and(|player| self.record.is_down(player))
    }

    /// Points the player with `index` scored this run; 0 for any other number.
    #[func]
    pub fn player_score(&self, index: i64) -> i64 {
        PlayerId::try_new(index).map_or(0, |player| self.record.stats(player).score)
    }

    /// Enemies the player with `index` killed this run; 0 for any other number.
    #[func]
    pub fn player_kills(&self, index: i64) -> i64 {
        PlayerId::try_new(index).map_or(0, |player| self.record.stats(player).kills)
    }

    /// One player or two: 1 or 2 (`RunKind` by value).
    #[func]
    pub fn run_kind(&self) -> RunKind {
        self.record.kind()
    }

    /// The device id of the gamepad the player with `index` holds, or −1 for none.
    #[func]
    pub fn pad_device(&self, index: i64) -> i64 {
        PlayerId::try_new(index)
            .and_then(|player| self.pads.device(player))
            .unwrap_or(-1)
    }

    /// Enemies killed this run, by every player.
    #[func]
    pub fn kills(&self) -> i64 {
        self.record.kills()
    }

    /// Points scored this run, by every player: the run's total.
    #[func]
    pub fn score(&self) -> i64 {
        self.record.score()
    }

    /// The wave reached this run; 0 before the first banner.
    #[func]
    pub fn wave(&self) -> i64 {
        self.record.wave()
    }

    /// The highest total of any finished run of this run's kind (one player or two) since the
    /// game was launched.
    #[func]
    pub fn best(&self) -> i64 {
        self.record.best()
    }

    /// Seconds played this run, freezes included; it stops when the run ends.
    #[func]
    pub fn elapsed_time(&self) -> f64 {
        self.record.elapsed()
    }

    /// Whether the run ended in Stage Clear.
    #[func]
    pub fn is_stage_clear(&self) -> bool {
        match self.record.state() {
            RunState::StageClear => true,
            RunState::Playing | RunState::GameOver => false,
        }
    }

    /// Whether the run is being played; false once every joined hero has fallen or the stage is
    /// cleared, until the restart.
    #[func]
    pub fn is_playing(&self) -> bool {
        match self.record.state() {
            RunState::Playing => true,
            RunState::GameOver | RunState::StageClear => false,
        }
    }

    /// Whether a spell's cast is freezing play; every object but the caster skips its step.
    #[func]
    pub fn is_cast_frozen(&self) -> bool {
        self.cast_freeze.is_frozen()
    }

    /// Starts a fresh run with the same players joined and their gamepads kept: state, kills,
    /// scores, wave and time reset (the bests kept, with this run's total folded in), any freeze
    /// (an impact's or a cast's) cleared, and the current scene reloaded, so every fighter of the
    /// old run is gone, the stage brings in every joined player and the director starts wave 1.
    #[func]
    pub fn restart(&mut self) {
        self.record.reset();
        self.join_request = None;
        self.cast_freeze = CastFreeze::default();
        self.rng.randomize();
        match self.base().try_get_node_as::<HitStopTimer>(HIT_STOP_PATH) {
            Some(mut hit_stop) => hit_stop.bind_mut().clear(),
            None => {
                godot_error!("Run: the HitStop autoload is missing or is not a HitStopTimer");
            }
        }
        let result = self.base().get_tree().reload_current_scene();
        if result != godot::global::Error::OK {
            godot_error!("Run: reloading the scene failed: {result:?}");
        }
    }
}

impl RunTracker {
    /// A hero started casting: everything but the casters stops until [`end_cast`](Self::end_cast).
    pub fn begin_cast(&mut self) {
        self.cast_freeze.begin();
    }

    /// A hero's cast reached its impact.
    pub fn end_cast(&mut self) {
        self.cast_freeze.end();
    }

    /// A random number from 0 to 1 from the run's generator, for the boss's pauses and choices.
    pub fn roll(&mut self) -> f32 {
        self.rng.randf()
    }

    /// The potion a death leaves, if any: a drop at `chance`, then a health potion at
    /// `health_odds`, else a magic one (see [`drop_from_rolls`]).
    pub fn roll_drop(&mut self, chance: f32, health_odds: f32) -> Option<PotionKind> {
        let roll_a = self.rng.randf();
        let roll_b = self.rng.randf();
        drop_from_rolls(chance, health_odds, roll_a, roll_b)
    }

    /// Counts one kill worth `points` for `player` (an enemy calls it when it starts dying),
    /// announcing the new total.
    pub fn add_kill(&mut self, player: PlayerId, points: i64) {
        if self.record.add_kill(player, points) {
            let score = self.record.score();
            self.signals().score_changed().emit(score);
        }
    }

    /// Records the wave whose banner started (the director calls it).
    pub fn set_wave(&mut self, wave: i64) {
        self.record.set_wave(wave);
    }

    /// `player` joins (the stage calls it once their hero is in), announcing `player_joined`.
    pub fn join(&mut self, player: PlayerId) {
        if self.record.join(player) {
            self.signals().player_joined().emit(player.index());
        }
    }

    /// The player a gamepad's attack asked to join, once; the stage takes it each tick.
    pub fn take_join_request(&mut self) -> Option<PlayerId> {
        self.join_request.take()
    }

    /// How many players have joined.
    pub fn joined(&self) -> usize {
        self.record.joined_count()
    }

    /// `player`'s hero got back up.
    pub fn hero_revived(&mut self, player: PlayerId) {
        self.record.hero_revived(player);
    }

    /// `player`'s hero fell; once every joined hero is down the run ends, announcing `game_over`
    /// the first time only.
    pub fn hero_fell(&mut self, player: PlayerId) {
        if self.record.hero_fell(player) {
            let r = self.record;
            self.signals()
                .game_over()
                .emit(r.kills(), r.score(), r.wave(), r.best(), r.elapsed());
        }
    }

    /// Ends the run in Stage Clear when the stage's final encounter is cleared, announcing
    /// `stage_cleared` the first time only, and never after Game Over (the stage calls it).
    pub fn clear_stage(&mut self, boss_defeated: bool) {
        if self.record.clear_stage(boss_defeated) {
            let r = self.record;
            self.signals().stage_cleared().emit(
                r.kills(),
                r.score(),
                r.elapsed(),
                r.best(),
                r.boss_defeated(),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const P1: PlayerId = PlayerId::ONE;
    const P2: PlayerId = PlayerId::TWO;

    #[test]
    fn kills_and_points_count_only_while_playing() {
        let mut run = RunRecord::new();
        assert!(run.add_kill(P1, 10));
        assert!(run.add_kill(P1, 30));
        assert_eq!((run.kills(), run.score()), (2, 40));
        run.end_run();
        assert!(!run.add_kill(P1, 10));
        assert_eq!((run.kills(), run.score()), (2, 40));
    }

    #[test]
    fn the_wave_is_set_only_while_playing() {
        let mut run = RunRecord::new();
        assert_eq!(run.wave(), 0);
        run.set_wave(3);
        assert_eq!(run.wave(), 3);
        run.end_run();
        run.set_wave(4);
        assert_eq!(run.wave(), 3);
    }

    #[test]
    fn the_run_ends_once_and_sets_the_best() {
        let mut run = RunRecord::new();
        run.add_kill(P1, 50);
        assert!(run.end_run());
        assert_eq!(run.state(), RunState::GameOver);
        assert_eq!(run.best(), 50);
        assert!(!run.end_run());
        assert_eq!(run.best(), 50);
    }

    #[test]
    fn the_cast_freeze_ends_only_when_every_cast_has_ended() {
        let mut freeze = CastFreeze::default();
        assert!(!freeze.is_frozen());
        freeze.begin();
        freeze.begin();
        freeze.end();
        assert!(freeze.is_frozen(), "one cast still in progress");
        freeze.end();
        assert!(!freeze.is_frozen());
        freeze.end();
        assert!(
            !freeze.is_frozen(),
            "an end with none in progress stays at none"
        );
        freeze.begin();
        assert!(freeze.is_frozen());
    }

    #[test]
    fn restart_resets_the_run_and_keeps_the_best() {
        let mut run = RunRecord::new();
        let mut bests = Vec::new();
        for score in [50, 20, 80] {
            run.set_wave(2);
            run.add_kill(P1, score);
            run.end_run();
            bests.push(run.best());
            run.reset();
            assert_eq!(
                (run.state(), run.kills(), run.score(), run.wave()),
                (RunState::Playing, 0, 0, 0)
            );
        }
        assert_eq!(bests, [50, 50, 80]);
        assert_eq!(run.best(), 80);
    }

    #[test]
    fn a_run_ended_with_restart_counts_for_the_best() {
        let mut run = RunRecord::new();
        run.add_kill(P1, 40);
        run.end_run();
        run.reset();
        run.add_kill(P1, 70);
        run.reset();
        assert_eq!(run.best(), 70);
        run.add_kill(P1, 10);
        run.reset();
        assert_eq!(run.best(), 70);
    }

    // A tick deliberately unlike a 60 fps frame, exact in binary.
    const TICK: f64 = 0.25;

    #[test]
    fn time_runs_only_while_playing() {
        let mut run = RunRecord::new();
        assert_eq!(run.elapsed(), 0.0);
        run.tick(TICK);
        run.tick(TICK);
        assert_eq!(run.elapsed(), 0.5);
        run.end_run();
        run.tick(TICK);
        assert_eq!(run.elapsed(), 0.5, "stopped at Game Over");
        let mut cleared = RunRecord::new();
        cleared.tick(TICK);
        cleared.clear_stage(false);
        cleared.tick(TICK);
        assert_eq!(cleared.elapsed(), TICK, "stopped at Stage Clear");
    }

    #[test]
    fn the_stage_clears_once_and_sets_the_best() {
        let mut run = RunRecord::new();
        run.add_kill(P1, 60);
        assert!(run.clear_stage(false));
        assert_eq!(run.state(), RunState::StageClear);
        assert_eq!(run.best(), 60);
        assert!(!run.clear_stage(false));
        assert!(!run.add_kill(P1, 10), "no kills after the clear");
        assert_eq!(run.best(), 60);
    }

    #[test]
    fn the_first_ending_of_a_tick_stands() {
        let mut died_first = RunRecord::new();
        died_first.add_kill(P1, 30);
        assert!(died_first.end_run());
        assert!(
            !died_first.clear_stage(false),
            "a clear after the fall is ignored"
        );
        assert_eq!(died_first.state(), RunState::GameOver);
        assert_eq!(died_first.best(), 30);
        let mut cleared_first = RunRecord::new();
        cleared_first.add_kill(P1, 30);
        assert!(cleared_first.clear_stage(false));
        assert!(
            !cleared_first.end_run(),
            "a fall after the clear is ignored"
        );
        assert_eq!(cleared_first.state(), RunState::StageClear);
    }

    #[test]
    fn restart_resets_the_time_and_keeps_the_best_of_either_ending() {
        let mut run = RunRecord::new();
        run.tick(TICK);
        run.add_kill(P1, 90);
        run.clear_stage(false);
        run.reset();
        assert_eq!((run.state(), run.elapsed()), (RunState::Playing, 0.0));
        assert_eq!(run.best(), 90);
        run.add_kill(P1, 40);
        run.end_run();
        run.reset();
        assert_eq!(run.best(), 90);
    }

    #[test]
    fn a_stage_cleared_by_defeating_the_boss_says_so() {
        let mut run = RunRecord::new();
        assert!(!run.boss_defeated());
        assert!(run.clear_stage(true));
        assert!(run.boss_defeated());
        run.reset();
        assert!(!run.boss_defeated(), "a restart clears it");
        assert!(run.clear_stage(false));
        assert!(!run.boss_defeated());
        let mut fallen = RunRecord::new();
        fallen.end_run();
        assert!(!fallen.clear_stage(true), "nothing after Game Over");
        assert!(!fallen.boss_defeated());
    }

    #[test]
    fn only_add_kill_changes_kills_and_score() {
        // skip_wave frees enemies directly and never calls add_kill, so it awards nothing.
        let mut run = RunRecord::new();
        run.add_kill(P1, 10);
        let before = (run.kills(), run.score());
        run.set_wave(5);
        assert_eq!((run.kills(), run.score()), before);
    }

    // --- The roster (M7, T004). ---

    #[test]
    fn player_one_plays_alone_until_player_two_joins() {
        let mut run = RunRecord::new();
        assert!(run.is_joined(P1));
        assert!(!run.is_joined(P2));
        assert_eq!((run.joined_count(), run.kind()), (1, RunKind::OnePlayer));
        assert!(run.join(P2));
        assert!(!run.join(P2), "nobody joins twice");
        assert_eq!((run.joined_count(), run.kind()), (2, RunKind::TwoPlayer));
    }

    #[test]
    fn nobody_joins_after_the_run_ended() {
        let mut run = RunRecord::new();
        run.end_run();
        assert!(!run.join(P2));
        let mut cleared = RunRecord::new();
        cleared.clear_stage(false);
        assert!(!cleared.join(P2));
    }

    #[test]
    fn kills_count_for_the_player_who_made_them() {
        let mut run = RunRecord::new();
        run.join(P2);
        run.add_kill(P1, 10);
        run.add_kill(P2, 30);
        run.add_kill(P2, 5);
        assert_eq!(
            run.stats(P1),
            PlayerStats {
                score: 10,
                kills: 1
            }
        );
        assert_eq!(
            run.stats(P2),
            PlayerStats {
                score: 35,
                kills: 2
            }
        );
        assert_eq!((run.score(), run.kills()), (45, 3));
    }

    #[test]
    fn a_lone_hero_falling_ends_the_run_at_once() {
        let mut run = RunRecord::new();
        assert!(run.hero_fell(P1));
        assert_eq!(run.state(), RunState::GameOver);
    }

    #[test]
    fn the_run_ends_only_when_every_joined_hero_is_down() {
        let mut run = RunRecord::new();
        run.join(P2);
        assert!(!run.hero_fell(P2));
        assert_eq!(run.state(), RunState::Playing);
        run.hero_revived(P2);
        assert!(!run.hero_fell(P1));
        assert!(run.hero_fell(P2));
        assert_eq!(run.state(), RunState::GameOver);
        assert!(!run.hero_fell(P1), "announced once");
    }

    #[test]
    fn a_fall_after_the_clear_changes_nothing() {
        let mut run = RunRecord::new();
        run.clear_stage(true);
        assert!(!run.hero_fell(P1));
        assert_eq!(run.state(), RunState::StageClear);
    }

    #[test]
    fn one_and_two_player_runs_keep_their_own_bests() {
        let mut run = RunRecord::new();
        run.add_kill(P1, 100);
        run.end_run();
        assert_eq!(run.best(), 100);
        run.reset();
        run.join(P2);
        assert_eq!(run.best(), 0, "no two-player run has ended yet");
        run.add_kill(P1, 30);
        run.add_kill(P2, 40);
        run.end_run();
        assert_eq!(run.best(), 70, "the total, against the two-player best");
        run.reset();
        assert_eq!((run.kind(), run.best()), (RunKind::TwoPlayer, 70));
    }

    #[test]
    fn a_run_joined_midway_counts_as_two_player() {
        let mut run = RunRecord::new();
        run.add_kill(P1, 50);
        run.join(P2);
        run.end_run();
        assert_eq!(run.best(), 50);
        let mut solo = run;
        solo.reset();
        assert_eq!(solo.kind(), RunKind::TwoPlayer, "both still joined");
    }

    #[test]
    fn restart_keeps_who_joined_and_clears_the_rest() {
        let mut run = RunRecord::new();
        run.join(P2);
        run.add_kill(P2, 20);
        run.hero_fell(P2);
        run.set_wave(3);
        run.reset();
        assert!(run.is_joined(P2));
        assert!(!run.is_down(P2));
        assert_eq!(run.stats(P2), PlayerStats::default());
        assert_eq!(
            (run.state(), run.wave(), run.kind()),
            (RunState::Playing, 0, RunKind::TwoPlayer)
        );
    }
}
