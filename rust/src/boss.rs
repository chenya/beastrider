//! The Ash Warlord: the stage's boss, the first enemy whose behaviour, not its numbers, differs
//! from the others (M6b, research R1).
//!
//! The rules are pure and unit-tested without the engine: [`choose`] picks the next attack by
//! distance and per-phase weights (R3), [`back_off_x`] and [`charge_hits`] shape the Charge (R4),
//! [`is_armoured`] and [`hit_response`] decide what a blow does (R5), and [`crosses_threshold`]
//! when phase two begins (R7). The [`Boss`] node composes the shared fight rules (health, attack
//! timing, approach, knockback, the hit rule), moves through its [`BossMode`]s and talks to the
//! wave director for the Summon and the attack-token reservation (R8).

use godot::classes::{INode2D, Node2D};
use godot::prelude::*;

use crate::combat::{self, Facing};
use crate::enemy::EnemyKind;
use crate::fighter::{
    Approach, AttackPhase, AttackSpec, AttackStep, AttackTimer, Attacker, Countdown, Damage,
    Health, Hit, Knockback, KnockbackSpec, Target, Team, approach_step, pick_target,
    resolve_attack, towards,
};
use crate::fighters::FighterRef;
use crate::hit_stop::HitStopTimer;
use crate::magic::SpellTarget;
use crate::movement::Speeds;
use crate::player::PlayerId;
use crate::run::RunTracker;
use crate::training_dummy::{rect_size, to_rect2};
use crate::tuning::{BossTuning, PhaseTuning, TuningValues};
use crate::tuning_store::TuningStore;
use crate::view::{self, ViewSpan};
use crate::wave_director::WaveDirector;

/// Where the `Tuning` autoload lives in the scene tree.
const TUNING_PATH: &str = "/root/Tuning";

/// Where the `HitStop` autoload lives in the scene tree.
const HIT_STOP_PATH: &str = "/root/HitStop";

/// Where the `Run` autoload lives in the scene tree.
const RUN_PATH: &str = "/root/Run";

/// How close in depth the line-up must get before the Charge's warning, in pixels. A geometric
/// tolerance (half a pixel), not a tuning value.
const ALIGNED: f32 = 0.5;

/// The boss's phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BossPhase {
    /// Until its health first falls to the threshold.
    One,
    /// After: shorter pauses, more Charges, a brighter rim.
    Two,
}

/// What the far-range choice (and the close-range rule) asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BossChoice {
    /// Walk in and Cleave.
    Approach,
    /// Back off, line up and Charge.
    Charge,
}

/// The run of one choice: what it was and how many times in a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ChoiceStreak {
    last: Option<BossChoice>,
    count: u32,
}

impl ChoiceStreak {
    /// This choice was made.
    pub fn record(&mut self, choice: BossChoice) {
        if self.last == Some(choice) {
            self.count += 1;
        } else {
            self.last = Some(choice);
            self.count = 1;
        }
    }
}

/// What the boss is doing (data-model "BossMode"). Every match on it is exhaustive.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BossMode {
    /// Walking in from the right edge; cannot be hit.
    Entering,
    /// The pause between attacks.
    Deciding(Countdown),
    /// Walking in to Cleave, for at most `approach_max_time`.
    Approaching(Countdown),
    /// The Cleave; `landed` once its sweep has hit.
    Cleave {
        /// The attack's timing.
        timer: AttackTimer,
        /// Whether the sweep has hit anyone.
        landed: bool,
    },
    /// Backing off to the edge farther from the target.
    ChargeBackOff,
    /// Moving to the target's depth, for at most `charge.align_max_time`.
    ChargeAlign(Countdown),
    /// The warning: depth and direction locked.
    ChargeWindUp(Countdown),
    /// Running across the screen.
    Charging,
    /// Stunned at the far edge: the punish window.
    ChargeStunned(Countdown),
    /// Staggered by a blow between attacks; then back to the pause it had left.
    Stunned {
        /// The stagger's time left.
        left: Countdown,
        /// The pause left when it was staggered.
        pause_left: f32,
    },
    /// The armoured shift into phase two.
    PhaseShift(Countdown),
    /// Raising the polearm while the grunts come.
    Summon(Countdown),
    /// Flashing, sinking and fading.
    Dying(Countdown),
}

/// What GDScript sees of [`BossMode`], without the data: exported as an integer.
#[derive(GodotConvert, Debug, Clone, Copy, PartialEq, Eq)]
#[godot(via = i64)]
pub enum BossStatus {
    /// Walking in.
    Entering = 0,
    /// Between attacks: pausing or walking in.
    Idle = 1,
    /// Cleaving or charging (backing off and lining up included).
    Attacking = 2,
    /// Stunned: staggered, or at the end of a Charge.
    Stunned = 3,
    /// Shifting into phase two.
    PhaseShift = 4,
    /// Summoning.
    Summon = 5,
    /// Falling.
    Dying = 6,
}

impl From<BossMode> for BossStatus {
    fn from(mode: BossMode) -> Self {
        match mode {
            BossMode::Entering => Self::Entering,
            BossMode::Deciding(_) | BossMode::Approaching(_) => Self::Idle,
            BossMode::Cleave { .. }
            | BossMode::ChargeBackOff
            | BossMode::ChargeAlign(_)
            | BossMode::ChargeWindUp(_)
            | BossMode::Charging => Self::Attacking,
            BossMode::ChargeStunned(_) | BossMode::Stunned { .. } => Self::Stunned,
            BossMode::PhaseShift(_) => Self::PhaseShift,
            BossMode::Summon(_) => Self::Summon,
            BossMode::Dying(_) => Self::Dying,
        }
    }
}

/// Exactly which part of which [`BossMode`] the boss is in, for posing it: every mode, and the
/// Cleave's three parts apart. Exported as an integer, like [`BossStatus`], which stays the coarser
/// view the fight's banner and checks use (M9d).
#[derive(GodotConvert, Debug, Clone, Copy, PartialEq, Eq)]
#[godot(via = i64)]
pub enum BossAction {
    /// Walking in.
    Entering = 0,
    /// Pausing between attacks.
    Deciding = 1,
    /// Walking in to Cleave.
    Approaching = 2,
    /// Drawing the Cleave back: its warning.
    CleaveWindUp = 3,
    /// The Cleave can land.
    CleaveActive = 4,
    /// Recovering from the Cleave.
    CleaveRecovery = 5,
    /// Backing off to the edge before a Charge.
    ChargeBackOff = 6,
    /// Moving to its target's depth.
    ChargeAlign = 7,
    /// The Charge's warning, its direction locked.
    ChargeWindUp = 8,
    /// Running across the screen.
    Charging = 9,
    /// Stunned at the far edge.
    ChargeStunned = 10,
    /// Staggered by a blow.
    Stunned = 11,
    /// Shifting into phase two.
    PhaseShift = 12,
    /// Summoning.
    Summon = 13,
    /// Falling.
    Dying = 14,
}

impl From<BossMode> for BossAction {
    fn from(mode: BossMode) -> Self {
        match mode {
            BossMode::Entering => Self::Entering,
            BossMode::Deciding(_) => Self::Deciding,
            BossMode::Approaching(_) => Self::Approaching,
            BossMode::Cleave { timer, .. } => match timer.phase() {
                AttackPhase::WindUp => Self::CleaveWindUp,
                AttackPhase::Active => Self::CleaveActive,
                AttackPhase::Recovery => Self::CleaveRecovery,
            },
            BossMode::ChargeBackOff => Self::ChargeBackOff,
            BossMode::ChargeAlign(_) => Self::ChargeAlign,
            BossMode::ChargeWindUp(_) => Self::ChargeWindUp,
            BossMode::Charging => Self::Charging,
            BossMode::ChargeStunned(_) => Self::ChargeStunned,
            BossMode::Stunned { .. } => Self::Stunned,
            BossMode::PhaseShift(_) => Self::PhaseShift,
            BossMode::Summon(_) => Self::Summon,
            BossMode::Dying(_) => Self::Dying,
        }
    }
}

/// What a blow that survives does to the boss.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitResponse {
    /// It cannot be hit now (entering or dying): nothing.
    Ignored,
    /// Damage and the hit effects only (armoured, or the stagger guard is up).
    Damage,
    /// Damage and a stagger.
    Stagger,
}

/// The next attack after a pause (research R3): within `close_range` of its target always an
/// approach to Cleave; beyond it a Charge when `roll` (0 to 1) falls under the phase's charge
/// share, else an approach, except that after `max_repeat` identical far-range choices the other
/// is forced.
pub fn choose(
    distance_x: f32,
    close_range: f32,
    phase: &PhaseTuning,
    roll: f32,
    streak: ChoiceStreak,
    max_repeat: u32,
) -> BossChoice {
    if distance_x <= close_range {
        return BossChoice::Approach;
    }
    if let Some(last) = streak.last
        && streak.count >= max_repeat
    {
        return match last {
            BossChoice::Approach => BossChoice::Charge,
            BossChoice::Charge => BossChoice::Approach,
        };
    }
    let total = phase.cleave_weight() + phase.charge_weight();
    if roll < phase.charge_weight() / total {
        BossChoice::Charge
    } else {
        BossChoice::Approach
    }
}

/// Whether the armour is on: hits do damage and effects but never stun or move it. True in every
/// attack mode (the whole Charge, from backing off) and while it shifts phase or summons.
pub fn is_armoured(mode: &BossMode) -> bool {
    match mode {
        BossMode::Cleave { .. }
        | BossMode::ChargeBackOff
        | BossMode::ChargeAlign(_)
        | BossMode::ChargeWindUp(_)
        | BossMode::Charging
        | BossMode::PhaseShift(_)
        | BossMode::Summon(_) => true,
        BossMode::Entering
        | BossMode::Deciding(_)
        | BossMode::Approaching(_)
        | BossMode::ChargeStunned(_)
        | BossMode::Stunned { .. }
        | BossMode::Dying(_) => false,
    }
}

/// What a surviving blow does in `mode` with the stagger guard up or not (research R5).
pub fn hit_response(mode: &BossMode, guard_up: bool) -> HitResponse {
    match mode {
        BossMode::Entering | BossMode::Dying(_) => HitResponse::Ignored,
        BossMode::Deciding(_) | BossMode::Approaching(_) | BossMode::ChargeStunned(_) => {
            if guard_up {
                HitResponse::Damage
            } else {
                HitResponse::Stagger
            }
        }
        // Armoured, or already staggered (a stagger is not extended by another blow).
        BossMode::Cleave { .. }
        | BossMode::ChargeBackOff
        | BossMode::ChargeAlign(_)
        | BossMode::ChargeWindUp(_)
        | BossMode::Charging
        | BossMode::Stunned { .. }
        | BossMode::PhaseShift(_)
        | BossMode::Summon(_) => HitResponse::Damage,
    }
}

/// Whether going from `before` to `after` health crosses `threshold` of `max` (phase two), with
/// the boss still alive.
pub fn crosses_threshold(before: f32, after: f32, max: f32, threshold: f32) -> bool {
    let line = max * threshold;
    after > 0.0 && before > line && after <= line
}

/// Whether entering `mode` makes the boss re-pick its target: as it starts deciding what to do,
/// and as it lines up a Charge (research R8); never mid-attack.
pub fn retargets_on_entry(mode: &BossMode) -> bool {
    match mode {
        BossMode::Deciding(_) | BossMode::ChargeAlign(_) => true,
        BossMode::Entering
        | BossMode::Approaching(_)
        | BossMode::Cleave { .. }
        | BossMode::ChargeBackOff
        | BossMode::ChargeWindUp(_)
        | BossMode::Charging
        | BossMode::ChargeStunned(_)
        | BossMode::Stunned { .. }
        | BossMode::PhaseShift(_)
        | BossMode::Summon(_)
        | BossMode::Dying(_) => false,
    }
}

/// The x the boss backs off to: the edge of `view` (by its `half_width`) farther from the target,
/// so it charges the longest way across.
pub fn back_off_x(view: ViewSpan, target_x: f32, half_width: f32) -> f32 {
    let left = view.left + half_width;
    let right = view.right - half_width;
    if (target_x - left).abs() >= (target_x - right).abs() {
        left
    } else {
        right
    }
}

/// What the Charge does to a hero it meets.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChargeBlow {
    /// Health points it takes.
    pub damage: f32,
    /// The push direction: the run's, −1 left or 1 right.
    pub direction: f32,
    /// How far and for how long the hero slides.
    pub knockback: KnockbackSpec,
}

/// The Charge's blows this tick: its body (`body`) is the attack box, so every target in it at its
/// locked depth is hit, each once per charge (`already_hit`), pushed along the run.
pub fn charge_hits<T: Copy + PartialEq>(
    body: &combat::Rect,
    feet_y: f32,
    depth_tolerance: f32,
    targets: &[Target<T>],
    already_hit: &[T],
    blow: ChargeBlow,
) -> Vec<Hit<T>> {
    let open: Vec<(T, combat::Rect, f32)> = targets
        .iter()
        .filter(|t| t.team == Team::Players && t.alive && !t.invulnerable)
        .map(|t| (t.id, t.hurtbox, t.feet_y))
        .collect();
    combat::new_hits(body, feet_y, depth_tolerance, &open, already_hit)
        .into_iter()
        .map(|target| Hit {
            target,
            damage: blow.damage,
            direction: blow.direction,
            knockback: blow.knockback,
            by: None,
        })
        .collect()
}

/// How far a warning has gone, 0 to 1, for the flare and the lean: the Cleave's wind-up, the
/// Charge's wind-up and the phase shift; 0 otherwise.
pub fn telegraph(mode: &BossMode, boss: &BossTuning) -> f32 {
    let progress = |countdown: &Countdown, length: f32| {
        if length > 0.0 {
            (1.0 - countdown.remaining() / length).clamp(0.0, 1.0)
        } else {
            1.0
        }
    };
    match mode {
        BossMode::Cleave { timer, .. } => match timer.phase() {
            AttackPhase::WindUp => timer.progress(),
            AttackPhase::Active | AttackPhase::Recovery => 0.0,
        },
        BossMode::ChargeWindUp(countdown) => progress(countdown, boss.charge().wind_up_time()),
        BossMode::PhaseShift(countdown) => progress(countdown, boss.phase_shift_time()),
        BossMode::Entering
        | BossMode::Deciding(_)
        | BossMode::Approaching(_)
        | BossMode::ChargeBackOff
        | BossMode::ChargeAlign(_)
        | BossMode::Charging
        | BossMode::ChargeStunned(_)
        | BossMode::Stunned { .. }
        | BossMode::Summon(_)
        | BossMode::Dying(_) => 0.0,
    }
}

/// How far through the current part of `mode` the boss is, 0 at its start towards 1 at its end, from
/// that part's own timer; 0 in a part with no length of its own, 1 in one tuned to length 0.
pub fn mode_progress(mode: &BossMode) -> f32 {
    match mode {
        BossMode::Entering | BossMode::ChargeBackOff | BossMode::Charging => 0.0,
        BossMode::Cleave { timer, .. } => timer.progress(),
        BossMode::Deciding(countdown)
        | BossMode::Approaching(countdown)
        | BossMode::ChargeAlign(countdown)
        | BossMode::ChargeWindUp(countdown)
        | BossMode::ChargeStunned(countdown)
        | BossMode::Stunned {
            left: countdown, ..
        }
        | BossMode::PhaseShift(countdown)
        | BossMode::Summon(countdown)
        | BossMode::Dying(countdown) => countdown.progress(),
    }
}

/// Whether the boss moves itself in `mode`, by walking or running.
fn moves_itself(mode: &BossMode) -> bool {
    match mode {
        BossMode::Entering
        | BossMode::Approaching(_)
        | BossMode::ChargeBackOff
        | BossMode::ChargeAlign(_)
        | BossMode::Charging => true,
        BossMode::Deciding(_)
        | BossMode::Cleave { .. }
        | BossMode::ChargeWindUp(_)
        | BossMode::ChargeStunned(_)
        | BossMode::Stunned { .. }
        | BossMode::PhaseShift(_)
        | BossMode::Summon(_)
        | BossMode::Dying(_) => false,
    }
}

/// The Ash Warlord. See the module documentation. The `Stage` adds it when the boss encounter
/// locks and gives it the director; if the autoloads are missing it reports one error and stands
/// still.
#[derive(GodotClass)]
#[class(base = Node2D)]
pub struct Boss {
    mode: BossMode,
    phase: BossPhase,
    /// The threshold was crossed while armoured: shift when the armoured mode ends.
    phase_pending: bool,
    health: Option<Health>,
    facing: Facing,
    /// The stagger guard: while it runs, blows cannot stagger.
    guard: Countdown,
    streak: ChoiceStreak,
    knockback: Option<Knockback>,
    /// The Charge's locked depth, direction and end, from its warning on.
    charge_depth: f32,
    charge_direction: f32,
    charge_end_x: f32,
    /// Who this Charge has hit.
    charge_hit: Vec<InstanceId>,
    /// Whether it holds the attack tokens back (it is armoured).
    reserving: bool,
    director: Option<Gd<WaveDirector>>,
    links: Option<Links>,
    /// The player whose blow or spell last struck it: its fall is theirs (research R11).
    last_hit_by: Option<PlayerId>,
    /// The hero it goes for: re-picked as it starts deciding and as it lines up a Charge, so a
    /// warning never turns to the other hero mid-way (research R8).
    target: Option<InstanceId>,
    /// Its tuned maximum health is multiplied by this, set once by the stage when it appears:
    /// `coop.boss_health_multiplier` with two players joined, else 1 (research R9).
    health_scale: f32,
    /// Its own walk or run in its last step, for drawing only; see [`Boss::velocity`].
    velocity: Vector2,
    base: Base<Node2D>,
}

/// The autoloads the boss reads every tick, found once in `ready()`.
struct Links {
    tuning: Gd<TuningStore>,
    hit_stop: Gd<HitStopTimer>,
    run: Gd<RunTracker>,
}

#[godot_api]
impl INode2D for Boss {
    fn init(base: Base<Node2D>) -> Self {
        Self {
            mode: BossMode::Entering,
            phase: BossPhase::One,
            phase_pending: false,
            health: None,
            facing: Facing::Left,
            guard: Countdown::new(0.0),
            streak: ChoiceStreak::default(),
            knockback: None,
            charge_depth: 0.0,
            charge_direction: 0.0,
            charge_end_x: 0.0,
            charge_hit: Vec::new(),
            reserving: false,
            director: None,
            links: None,
            last_hit_by: None,
            target: None,
            health_scale: 1.0,
            velocity: Vector2::ZERO,
            base,
        }
    }

    fn ready(&mut self) {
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
                    "Boss: the Tuning, HitStop or Run autoload is missing or has the wrong type"
                );
            }
        }
    }

    fn physics_process(&mut self, delta: f64) {
        let Some(links) = &self.links else {
            return;
        };
        if links.hit_stop.bind().is_frozen() || links.run.bind().is_cast_frozen() {
            return;
        }
        let Some(values) = links.tuning.bind().values() else {
            return;
        };
        let playing = links.run.bind().is_playing();
        let delta = delta as f32;
        self.velocity = Vector2::ZERO;
        let boss = values.boss();
        match &mut self.health {
            Some(health) => health.set_max(boss.max_health() * self.health_scale),
            None => self.health = Some(Health::new(boss.max_health() * self.health_scale)),
        }
        // Once the hero has fallen it stops; a falling boss finishes its fall.
        if !playing && !matches!(self.mode, BossMode::Dying(_)) {
            return;
        }
        self.guard.tick(delta);
        self.slide(&values, delta);
        let before = self.mode;
        // Its held target fell (or it has none yet): it turns to the nearest living hero.
        let held_living = self
            .target
            .is_some_and(|id| self.living_heroes().iter().any(|t| t.id == id));
        if !held_living {
            self.retarget(0.0);
        }
        let start = self.base().get_position();
        self.mode = self.step(before, &values, delta);
        if retargets_on_entry(&self.mode)
            && std::mem::discriminant(&before) != std::mem::discriminant(&self.mode)
        {
            self.retarget(0.0);
        }
        self.update_reservation();
        if !matches!(self.mode, BossMode::Entering) {
            self.keep_inside(&values);
        }
        if moves_itself(&before) && delta > 0.0 {
            self.velocity = (self.base().get_position() - start) / delta;
        }
    }
}

#[godot_api]
impl Boss {
    /// Emitted at the moment of each blow or spell that lands, with the push direction and the
    /// slide's distance (0 while armoured); the flash and the shake react to it.
    #[signal]
    fn was_hit(direction: f32, strength: f32);

    /// Emitted once, when its health reaches zero and it starts to fall.
    #[signal]
    pub fn boss_defeated();

    /// What it is doing, without the details.
    #[func]
    pub fn state(&self) -> BossStatus {
        self.mode.into()
    }

    /// Exactly which part of which mode it is in. Chooses its animation (M9d).
    #[func]
    pub fn mode(&self) -> BossAction {
        self.mode.into()
    }

    /// 0 to 1 through the current part of its mode; 0 while entering, backing off and charging,
    /// which have no length of their own. Drives the pose of every timed part, so the drawing never
    /// runs ahead of or behind the rules (M9d).
    #[func]
    pub fn mode_progress(&self) -> f32 {
        mode_progress(&self.mode)
    }

    /// Its own walk or run in its last step, in px/s after the lane and edge clamps: zero when it did
    /// not move itself, or stopped because every hero has fallen. A blow's push is not included. Sets
    /// the pace of its stride (M9d).
    #[func]
    pub fn velocity(&self) -> Vector2 {
        self.velocity
    }

    /// Its phase: 1 or 2.
    #[func]
    pub fn phase(&self) -> i64 {
        match self.phase {
            BossPhase::One => 1,
            BossPhase::Two => 2,
        }
    }

    /// Its health now, or `0.0` before the first tick with tuning.
    #[func]
    pub fn health(&self) -> f32 {
        self.health.as_ref().map_or(0.0, Health::current)
    }

    /// Its maximum health, or `0.0` before the first tick with tuning.
    #[func]
    pub fn max_health(&self) -> f32 {
        self.health.as_ref().map_or(0.0, Health::max)
    }

    /// Whether it is alive and has finished entering, so blows can land.
    #[func]
    pub fn is_alive(&self) -> bool {
        !matches!(self.mode, BossMode::Entering | BossMode::Dying(_))
    }

    /// Its hurtbox in world pixels; empty while it enters or falls.
    #[func]
    pub fn hurtbox(&self) -> Rect2 {
        match self.mode {
            BossMode::Entering | BossMode::Dying(_) => Rect2::default(),
            _ => self.body_rect().map_or(Rect2::default(), |r| to_rect2(&r)),
        }
    }

    /// Where a blow can land now: the Cleave's box while it sweeps, its body while it charges;
    /// empty otherwise.
    #[func]
    pub fn attack_box(&self) -> Rect2 {
        match self.mode {
            BossMode::Cleave { timer, .. } if timer.phase() == AttackPhase::Active => self
                .cleave_attacker(&timer.spec())
                .map_or(Rect2::default(), |a| to_rect2(&a.attack_box())),
            BossMode::Charging => self.body_rect().map_or(Rect2::default(), |r| to_rect2(&r)),
            _ => Rect2::default(),
        }
    }

    /// The tuned size of its hurtbox, for drawing its body; `Vector2.ZERO` without tuning.
    #[func]
    pub fn body_size(&self) -> Vector2 {
        self.body_rect().map_or(Vector2::ZERO, |r| rect_size(&r))
    }

    /// How far through a warning it is, 0 to 1 (the Cleave's wind-up, the Charge's warning, the
    /// phase shift), for the flare and the lean.
    #[func]
    pub fn telegraph(&self) -> f32 {
        self.values()
            .map_or(0.0, |values| telegraph(&self.mode, &values.boss()))
    }

    /// −1 when it faces left, 1 when it faces right.
    #[func]
    pub fn facing_x(&self) -> f32 {
        self.facing.sign()
    }

    /// How far through its fall it is, 0 to 1; 0 while alive.
    #[func]
    pub fn dying_progress(&self) -> f32 {
        match (self.mode, self.values()) {
            (BossMode::Dying(left), Some(values)) => {
                let total = values.boss().death_time();
                (1.0 - left.remaining() / total).clamp(0.0, 1.0)
            }
            _ => 0.0,
        }
    }

    /// F12 (debug builds): in phase one, its health drops to one point above the threshold, so
    /// the next blow starts phase two. Nothing in phase two, while entering or while falling.
    #[func]
    pub fn set_health_near_threshold(&mut self) {
        if self.phase != BossPhase::One || self.phase_pending || !self.is_alive() {
            return;
        }
        let Some(values) = self.values() else {
            return;
        };
        let boss = values.boss();
        if let Some(health) = &mut self.health {
            let target = boss.max_health() * self.health_scale * boss.phase_threshold() + 1.0;
            if health.current() > target {
                health.damage(health.current() - target);
            }
        }
    }
}

impl Boss {
    /// The director that runs the Summon and holds the attack tokens; the `Stage` sets it.
    pub fn set_director(&mut self, director: Gd<WaveDirector>) {
        self.director = Some(director);
    }

    /// How the hit rule sees it, or `None` while it cannot be hit.
    pub fn target(&self) -> Option<Target<InstanceId>> {
        if !self.is_alive() {
            return None;
        }
        Some(Target {
            id: self.base().instance_id(),
            team: Team::Enemies,
            hurtbox: self.body_rect()?,
            feet_y: self.base().get_position().y,
            alive: true,
            invulnerable: false,
        })
    }

    /// A blow lands (the hero's swing, through the shared hit rule).
    pub fn take_hit(&mut self, hit: &Hit<InstanceId>) {
        if hit.by.is_some() {
            self.last_hit_by = hit.by;
        }
        self.take_damage(hit.damage, hit.direction, Some(hit.knockback));
    }

    /// Damage from a blow (with its push) or the spell (no push), with every consequence:
    /// staggers (R5), the phase switch (R7) and the fall.
    fn take_damage(&mut self, amount: f32, direction: f32, knockback: Option<KnockbackSpec>) {
        let response = hit_response(&self.mode, self.guard.is_running());
        if response == HitResponse::Ignored {
            return;
        }
        let Some(values) = self.values() else {
            return;
        };
        let boss = values.boss();
        let Some(health) = &mut self.health else {
            return;
        };
        let before = health.current();
        let damage = health.damage(amount);
        let after = health.current();
        match damage {
            Damage::Killed => {
                self.signals().was_hit().emit(direction, 0.0);
                self.fall(&values);
                return;
            }
            Damage::AlreadyDead => return,
            Damage::Survived => {}
        }
        if self.phase == BossPhase::One
            && crosses_threshold(
                before,
                after,
                boss.max_health() * self.health_scale,
                boss.phase_threshold(),
            )
        {
            self.phase_pending = true;
        }
        let mut strength = 0.0;
        if !is_armoured(&self.mode) && self.phase_pending {
            // Not attacking: the shift starts at once.
            self.mode = self.start_phase_shift(&values);
        } else if response == HitResponse::Stagger
            && let Some(spec) = knockback
        {
            let pause_left = match self.mode {
                BossMode::Deciding(pause) => pause.remaining(),
                _ => 0.0,
            };
            self.mode = BossMode::Stunned {
                left: Countdown::new(boss.stun_time()),
                pause_left,
            };
            let push = KnockbackSpec {
                distance: spec.distance * (1.0 - boss.knockback_resistance()),
                time: spec.time,
            };
            let start_x = self.base().get_position().x;
            self.knockback = Knockback::start(start_x, direction, push);
            strength = push.distance;
        }
        self.signals().was_hit().emit(direction, strength);
        self.update_reservation();
    }

    /// Multiplies its tuned maximum health by `scale` (at least 1): the stage sets it once, when
    /// the boss appears, from how many players are joined (research R9). A boss that has not
    /// taken its first tick starts full at the scaled maximum.
    pub fn set_health_scale(&mut self, scale: f32) {
        self.health_scale = scale.max(1.0);
    }

    /// Its health reached zero: it falls, counts once, and lets the grunts be.
    fn fall(&mut self, values: &TuningValues) {
        let boss = values.boss();
        self.mode = BossMode::Dying(Countdown::new(boss.death_time()));
        self.knockback = None;
        self.base_mut().remove_from_group(Team::Enemies.group());
        self.update_reservation();
        if let (Some(links), Some(player)) = (&self.links, self.last_hit_by) {
            let mut run = links.run.clone();
            run.bind_mut().add_kill(player, boss.points());
        }
        self.signals().boss_defeated().emit();
    }

    /// One tick of the current mode; returns the next.
    fn step(&mut self, mode: BossMode, values: &TuningValues, delta: f32) -> BossMode {
        let boss = values.boss();
        match mode {
            BossMode::Entering => self.enter(&boss, delta),
            BossMode::Deciding(mut pause) => {
                self.face_target();
                if pause.tick(delta) {
                    self.decide(values)
                } else {
                    BossMode::Deciding(pause)
                }
            }
            BossMode::Approaching(mut limit) => {
                let Some(target) = self.nearest_target() else {
                    return BossMode::Approaching(limit);
                };
                self.face_target();
                if self.cleave_in_reach(&target, values) {
                    return BossMode::Cleave {
                        timer: AttackTimer::new(AttackSpec::from_tuning(&boss.cleave())),
                        landed: false,
                    };
                }
                if limit.tick(delta) {
                    return self.decide_far(values);
                }
                self.walk_towards(&target, values, delta);
                BossMode::Approaching(limit)
            }
            BossMode::Cleave { mut timer, landed } => {
                let advance = timer.advance(delta);
                let mut landed = landed;
                if advance.was_active && !landed {
                    landed = self.land_cleave(&timer.spec(), values);
                }
                match advance.step {
                    AttackStep::Continue => BossMode::Cleave { timer, landed },
                    AttackStep::Finished => self.after_attack(values),
                }
            }
            BossMode::ChargeBackOff => {
                let Some(target) = self.nearest_target() else {
                    return BossMode::ChargeBackOff;
                };
                let half = boss.hurtbox_width() / 2.0;
                let target_x = (target.hurtbox.left + target.hurtbox.right) / 2.0;
                let edge = back_off_x(view::current_span(&self.base()), target_x, half);
                let mut position = self.base().get_position();
                position.x = towards(position.x, edge, boss.charge().back_off_speed() * delta);
                self.base_mut().set_position(position);
                if position.x == edge {
                    BossMode::ChargeAlign(Countdown::new(boss.charge().align_max_time()))
                } else {
                    BossMode::ChargeBackOff
                }
            }
            BossMode::ChargeAlign(mut limit) => {
                let Some(target) = self.nearest_target() else {
                    return BossMode::ChargeAlign(limit);
                };
                let mut position = self.base().get_position();
                position.y = towards(
                    position.y,
                    target.feet_y,
                    boss.charge().align_speed() * delta,
                );
                self.base_mut().set_position(position);
                let lined_up = (position.y - target.feet_y).abs() <= ALIGNED;
                if lined_up || limit.tick(delta) {
                    self.lock_charge(&boss);
                    BossMode::ChargeWindUp(Countdown::new(boss.charge().wind_up_time()))
                } else {
                    BossMode::ChargeAlign(limit)
                }
            }
            BossMode::ChargeWindUp(mut warning) => {
                if warning.tick(delta) {
                    BossMode::Charging
                } else {
                    BossMode::ChargeWindUp(warning)
                }
            }
            BossMode::Charging => self.charge(values, delta),
            BossMode::ChargeStunned(mut stun) => {
                if stun.tick(delta) {
                    self.after_attack(values)
                } else {
                    BossMode::ChargeStunned(stun)
                }
            }
            BossMode::Stunned {
                mut left,
                pause_left,
            } => {
                if left.tick(delta) {
                    self.guard = Countdown::new(boss.stagger_guard_time());
                    if self.phase_pending {
                        self.start_phase_shift(values)
                    } else {
                        BossMode::Deciding(Countdown::new(pause_left))
                    }
                } else {
                    BossMode::Stunned { left, pause_left }
                }
            }
            BossMode::PhaseShift(mut shift) => {
                if shift.tick(delta) {
                    self.summon(&boss);
                    BossMode::Summon(Countdown::new(boss.summon_time()))
                } else {
                    BossMode::PhaseShift(shift)
                }
            }
            BossMode::Summon(mut summon) => {
                if summon.tick(delta) {
                    self.pause(values)
                } else {
                    BossMode::Summon(summon)
                }
            }
            BossMode::Dying(mut fall) => {
                if fall.tick(delta) {
                    self.base_mut().queue_free();
                }
                BossMode::Dying(fall)
            }
        }
    }

    /// Walks in from the right edge; joins the enemies once fully on screen.
    fn enter(&mut self, boss: &BossTuning, delta: f32) -> BossMode {
        let half = boss.hurtbox_width() / 2.0;
        let mut position = self.base().get_position();
        position.x -= boss.entry_speed() * delta;
        self.base_mut().set_position(position);
        self.facing = Facing::Left;
        if view::current_span(&self.base()).fully_inside(position.x, half) {
            self.base_mut().add_to_group(Team::Enemies.group());
            self.pause_for(self.phase_tuning(boss), 0.5)
        } else {
            BossMode::Entering
        }
    }

    /// After an attack (or the Charge's stun): the phase shift if it was crossed meanwhile, else
    /// the next pause.
    fn after_attack(&mut self, values: &TuningValues) -> BossMode {
        if self.phase_pending {
            self.start_phase_shift(values)
        } else {
            self.pause(values)
        }
    }

    /// Phase two begins: armoured, then the Summon.
    fn start_phase_shift(&mut self, values: &TuningValues) -> BossMode {
        self.phase_pending = false;
        self.phase = BossPhase::Two;
        BossMode::PhaseShift(Countdown::new(values.boss().phase_shift_time()))
    }

    /// The pause before the next attack, drawn from the phase's range with Run's generator.
    fn pause(&mut self, values: &TuningValues) -> BossMode {
        let roll = self.roll();
        self.pause_for(self.phase_tuning(&values.boss()), roll)
    }

    /// A pause at `roll` (0 to 1) through `phase`'s range.
    fn pause_for(&self, phase: PhaseTuning, roll: f32) -> BossMode {
        let length = phase.pause_min() + (phase.pause_max() - phase.pause_min()) * roll;
        BossMode::Deciding(Countdown::new(length))
    }

    /// The pause is over: the choice rule (R3).
    fn decide(&mut self, values: &TuningValues) -> BossMode {
        let Some(target) = self.nearest_target() else {
            return self.pause(values);
        };
        let boss = values.boss();
        let target_x = (target.hurtbox.left + target.hurtbox.right) / 2.0;
        let distance = (target_x - self.base().get_position().x).abs();
        let roll = self.roll();
        let choice = choose(
            distance,
            boss.close_range(),
            &self.phase_tuning(&boss),
            roll,
            self.streak,
            boss.max_repeat(),
        );
        if distance > boss.close_range() {
            self.streak.record(choice);
        }
        self.start(choice, &boss)
    }

    /// An approach ran out of time: a new far-range choice.
    fn decide_far(&mut self, values: &TuningValues) -> BossMode {
        let boss = values.boss();
        let roll = self.roll();
        let choice = choose(
            f32::INFINITY,
            boss.close_range(),
            &self.phase_tuning(&boss),
            roll,
            self.streak,
            boss.max_repeat(),
        );
        self.streak.record(choice);
        self.start(choice, &boss)
    }

    /// The first mode of a choice.
    fn start(&mut self, choice: BossChoice, boss: &BossTuning) -> BossMode {
        match choice {
            BossChoice::Approach => BossMode::Approaching(Countdown::new(boss.approach_max_time())),
            BossChoice::Charge => BossMode::ChargeBackOff,
        }
    }

    /// The Charge's warning starts: its depth, direction and end are locked.
    fn lock_charge(&mut self, boss: &BossTuning) {
        let half = boss.hurtbox_width() / 2.0;
        let span = view::current_span(&self.base());
        let position = self.base().get_position();
        let (left, right) = (span.left + half, span.right - half);
        let (end, direction) = if (position.x - left).abs() < (position.x - right).abs() {
            (right, 1.0)
        } else {
            (left, -1.0)
        };
        self.charge_depth = position.y;
        self.charge_direction = direction;
        self.charge_end_x = end;
        self.charge_hit.clear();
        self.facing = if direction > 0.0 {
            Facing::Right
        } else {
            Facing::Left
        };
    }

    /// One tick of the run: straight along its locked depth to the far edge, hitting whoever its
    /// body meets, each once.
    fn charge(&mut self, values: &TuningValues, delta: f32) -> BossMode {
        let charge = values.boss().charge();
        let mut position = self.base().get_position();
        position.x = towards(position.x, self.charge_end_x, charge.speed() * delta);
        position.y = self.charge_depth;
        self.base_mut().set_position(position);
        if let Some(body) = self.body_rect() {
            let mut heroes = FighterRef::in_team(&self.base().get_tree(), Team::Players);
            let targets: Vec<Target<InstanceId>> =
                heroes.iter().filter_map(FighterRef::target).collect();
            let hits = charge_hits(
                &body,
                position.y,
                values.depth_tolerance(),
                &targets,
                &self.charge_hit,
                ChargeBlow {
                    damage: charge.damage(),
                    direction: self.charge_direction,
                    knockback: KnockbackSpec {
                        distance: charge.knockback_distance(),
                        time: charge.knockback_time(),
                    },
                },
            );
            for hit in &hits {
                self.charge_hit.push(hit.target);
                if let Some(hero) = heroes.iter_mut().find(|h| h.id() == hit.target) {
                    hero.take_hit(hit);
                }
            }
            self.freeze_on(&hits, values);
        }
        if position.x == self.charge_end_x {
            BossMode::ChargeStunned(Countdown::new(charge.stun_time()))
        } else {
            BossMode::Charging
        }
    }

    /// The Cleave's sweep lands on every hero it reaches; true if it hit anyone.
    fn land_cleave(&mut self, spec: &AttackSpec, values: &TuningValues) -> bool {
        let Some(attacker) = self.cleave_attacker(spec) else {
            return false;
        };
        let mut heroes = FighterRef::in_team(&self.base().get_tree(), Team::Players);
        let targets: Vec<Target<InstanceId>> =
            heroes.iter().filter_map(FighterRef::target).collect();
        let hits = resolve_attack(&attacker, &targets, &[]);
        for hit in &hits {
            if let Some(hero) = heroes.iter_mut().find(|h| h.id() == hit.target) {
                hero.take_hit(hit);
            }
        }
        self.freeze_on(&hits, values);
        !hits.is_empty()
    }

    /// The impact freeze after a landed blow, as every fighter's.
    fn freeze_on(&self, hits: &[Hit<InstanceId>], values: &TuningValues) {
        let freeze = values.effects().hit_stop_time();
        if !hits.is_empty()
            && freeze > 0.0
            && let Some(links) = &self.links
        {
            links.hit_stop.clone().bind_mut().freeze(freeze);
        }
    }

    /// The Summon: the tuned number of grunts, one from each edge in turn.
    fn summon(&mut self, boss: &BossTuning) {
        let Some(mut director) = self.director.clone() else {
            return;
        };
        for i in 0..boss.summon_count() {
            let edge = if i % 2 == 0 {
                Facing::Left
            } else {
                Facing::Right
            };
            director.bind_mut().spawn_from(EnemyKind::Grunt, edge);
        }
    }

    /// Holds the attack tokens back while armoured and lets them go after (R8).
    fn update_reservation(&mut self) {
        let armoured = is_armoured(&self.mode);
        if armoured == self.reserving {
            return;
        }
        self.reserving = armoured;
        let id = self.base().instance_id();
        if let Some(mut director) = self.director.clone() {
            if armoured {
                director.bind_mut().reserve_turns(id);
            } else {
                director.bind_mut().release_turns(id);
            }
        }
    }

    /// Whether the Cleave would reach `target` now (in front, within reach and depth).
    fn cleave_in_reach(&self, target: &Target<InstanceId>, values: &TuningValues) -> bool {
        let spec = AttackSpec::from_tuning(&values.boss().cleave());
        self.cleave_attacker(&spec).is_some_and(|attacker| {
            !resolve_attack(&attacker, std::slice::from_ref(target), &[]).is_empty()
        })
    }

    /// The boss as the hit rule sees it while it cleaves.
    fn cleave_attacker(&self, spec: &AttackSpec) -> Option<Attacker> {
        let values = self.values()?;
        let position = self.base().get_position();
        Some(Attacker {
            team: Team::Enemies,
            origin: (position.x, position.y),
            facing: self.facing,
            half_width: values.boss().hurtbox_width() / 2.0,
            spec: *spec,
            depth_tolerance: values.depth_tolerance(),
            by: None,
        })
    }

    /// Walks in towards `target` with the shared approach rule.
    fn walk_towards(&mut self, target: &Target<InstanceId>, values: &TuningValues, delta: f32) {
        let boss = values.boss();
        let position = self.base().get_position();
        let target_x = (target.hurtbox.left + target.hurtbox.right) / 2.0;
        let approach = Approach {
            reach: boss.cleave().reach(),
            own_half_width: boss.hurtbox_width() / 2.0,
            target_half_width: (target.hurtbox.right - target.hurtbox.left) / 2.0,
            speeds: Speeds {
                horizontal: boss.horizontal_speed(),
                vertical: boss.vertical_speed(),
            },
            depth_tolerance: values.depth_tolerance(),
        };
        let (x, y) = approach_step(
            (position.x, position.y),
            (target_x, target.feet_y),
            &approach,
            delta,
        );
        self.base_mut().set_position(Vector2::new(x, y));
    }

    /// Turns to face the nearest living hero.
    fn face_target(&mut self) {
        if let Some(target) = self.nearest_target() {
            let target_x = (target.hurtbox.left + target.hurtbox.right) / 2.0;
            self.facing = self
                .facing
                .after_input(target_x - self.base().get_position().x);
        }
    }

    /// Moves a stagger's slide on by one tick.
    fn slide(&mut self, values: &TuningValues, delta: f32) {
        let Some(mut knockback) = self.knockback else {
            return;
        };
        let _ = values;
        let mut position = self.base().get_position();
        position.x = knockback.advance(delta);
        self.base_mut().set_position(position);
        self.knockback = (!knockback.is_done()).then_some(knockback);
    }

    /// Keeps it inside the screen and the lane once it has entered.
    fn keep_inside(&mut self, values: &TuningValues) {
        let half = values.boss().hurtbox_width() / 2.0;
        let position = self.base().get_position();
        let (x, y) = combat::clamp_to_area(
            (position.x, position.y),
            half,
            view::current_span(&self.base()),
            values.lane_top(),
            values.lane_bottom(),
        );
        if x != position.x {
            self.knockback = None;
        }
        self.base_mut().set_position(Vector2::new(x, y));
    }

    /// The nearest living hero, by the shared rule's view.
    fn nearest_target(&self) -> Option<Target<InstanceId>> {
        let living = self.living_heroes();
        let held = self
            .target
            .and_then(|id| living.iter().find(|t| t.id == id).copied());
        held.or_else(|| {
            let candidates = self.hero_distances(&living);
            let id = pick_target(None, &candidates, 0.0)?;
            living.iter().find(|t| t.id == id).copied()
        })
    }

    /// Every living hero as the hit rule sees it.
    fn living_heroes(&self) -> Vec<Target<InstanceId>> {
        FighterRef::in_team(&self.base().get_tree(), Team::Players)
            .iter()
            .filter_map(FighterRef::target)
            .filter(|target| target.alive)
            .collect()
    }

    /// Each of `heroes` with its distance from this fighter's feet.
    fn hero_distances(&self, heroes: &[Target<InstanceId>]) -> Vec<(InstanceId, f32)> {
        let position = self.base().get_position();
        heroes
            .iter()
            .map(|t| {
                let x = (t.hurtbox.left + t.hurtbox.right) / 2.0;
                (t.id, (x - position.x).hypot(t.feet_y - position.y))
            })
            .collect()
    }

    /// Picks the hero to go for: the nearest (`margin` 0 re-picks outright), keeping the current
    /// one unless another is nearer by more than `margin` (research R8).
    fn retarget(&mut self, margin: f32) {
        let living = self.living_heroes();
        let candidates = self.hero_distances(&living);
        self.target = pick_target(self.target, &candidates, margin);
    }

    /// Its body: the hurtbox's size at its feet, or `None` without tuning.
    fn body_rect(&self) -> Option<combat::Rect> {
        let boss = self.values()?.boss();
        let position = self.base().get_position();
        Some(combat::hurtbox(
            (position.x, position.y),
            boss.hurtbox_width(),
            boss.hurtbox_height(),
        ))
    }

    /// The current phase's values.
    fn phase_tuning(&self, boss: &BossTuning) -> PhaseTuning {
        match self.phase {
            BossPhase::One => boss.phase_one(),
            BossPhase::Two => boss.phase_two(),
        }
    }

    /// A number from 0 to 1 from Run's generator (0.5 without the autoload).
    fn roll(&self) -> f32 {
        self.links
            .as_ref()
            .map_or(0.5, |links| links.run.clone().bind_mut().roll())
    }

    /// The tuning in use, or `None` without it.
    fn values(&self) -> Option<TuningValues> {
        self.links.as_ref()?.tuning.bind().values()
    }
}

impl SpellTarget for Boss {
    /// Struck only once it has entered, and not while it falls.
    fn can_take_spell(&self) -> bool {
        self.is_alive()
    }

    /// Damage only: never knocked down, whatever it is doing.
    fn take_spell(&mut self, damage: f32, from_x: f32, caster: PlayerId) {
        self.last_hit_by = Some(caster);
        let direction = if self.base().get_position().x >= from_x {
            1.0
        } else {
            -1.0
        };
        self.take_damage(damage, direction, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Values deliberately different from the starting values in tuning.json.
    const CLOSE: f32 = 200.0;
    const HALF: f32 = 50.0;

    fn phase(cleave: f32, charge: f32) -> PhaseTuning {
        PhaseTuning::for_tests(cleave, charge, 1.0, 2.0)
    }

    fn streak(last: BossChoice, count: u32) -> ChoiceStreak {
        ChoiceStreak {
            last: Some(last),
            count,
        }
    }

    // --- What the animations read (M9d). ---

    /// A countdown of `length` seconds with `spent` of them gone.
    fn spent(length: f32, spent: f32) -> Countdown {
        let mut countdown = Countdown::new(length);
        countdown.tick(spent);
        countdown
    }

    /// A Cleave of 0.4 s wind-up, 0.2 s active and 0.8 s recovery, `spent` seconds in.
    fn cleave_at(spent: f32) -> BossMode {
        let mut timer = AttackTimer::new(AttackSpec {
            wind_up: 0.4,
            active: 0.2,
            recovery: 0.8,
            reach: 100.0,
            height: 90.0,
            damage: 1.0,
            knockback: KnockbackSpec {
                distance: 0.0,
                time: 0.0,
            },
        });
        timer.advance(spent);
        BossMode::Cleave {
            timer,
            landed: false,
        }
    }

    /// Every mode timed by a countdown, given that countdown.
    fn timed_modes(countdown: Countdown) -> [BossMode; 9] {
        [
            BossMode::Deciding(countdown),
            BossMode::Approaching(countdown),
            BossMode::ChargeAlign(countdown),
            BossMode::ChargeWindUp(countdown),
            BossMode::ChargeStunned(countdown),
            BossMode::Stunned {
                left: countdown,
                pause_left: 0.7,
            },
            BossMode::PhaseShift(countdown),
            BossMode::Summon(countdown),
            BossMode::Dying(countdown),
        ]
    }

    #[test]
    fn every_mode_has_its_own_action_and_keeps_its_status() {
        let c = Countdown::new(1.0);
        let stunned = BossMode::Stunned {
            left: c,
            pause_left: 0.0,
        };
        let table = [
            (BossMode::Entering, 0, 0),
            (BossMode::Deciding(c), 1, 1),
            (BossMode::Approaching(c), 2, 1),
            (cleave_at(0.1), 3, 2),
            (cleave_at(0.5), 4, 2),
            (cleave_at(1.0), 5, 2),
            (BossMode::ChargeBackOff, 6, 2),
            (BossMode::ChargeAlign(c), 7, 2),
            (BossMode::ChargeWindUp(c), 8, 2),
            (BossMode::Charging, 9, 2),
            (BossMode::ChargeStunned(c), 10, 3),
            (stunned, 11, 3),
            (BossMode::PhaseShift(c), 12, 4),
            (BossMode::Summon(c), 13, 5),
            (BossMode::Dying(c), 14, 6),
        ];
        for (mode, action, status) in table {
            assert_eq!(BossAction::from(mode) as i64, action, "{mode:?}");
            assert_eq!(BossStatus::from(mode) as i64, status, "{mode:?}");
        }
    }

    #[test]
    fn progress_follows_each_timed_mode_from_start_to_end() {
        for (gone, expected) in [(0.0, 0.0), (1.0, 0.5), (2.0, 1.0)] {
            for mode in timed_modes(spent(2.0, gone)) {
                assert!((mode_progress(&mode) - expected).abs() < 1e-5, "{mode:?}");
            }
        }
    }

    #[test]
    fn progress_restarts_in_each_part_of_the_cleave() {
        for (gone, expected) in [(0.0, 0.0), (0.2, 0.5), (0.5, 0.5), (1.0, 0.5)] {
            let progress = mode_progress(&cleave_at(gone));
            assert!((progress - expected).abs() < 1e-4, "{gone}: {progress}");
        }
    }

    #[test]
    fn progress_without_a_length() {
        for mode in [
            BossMode::Entering,
            BossMode::ChargeBackOff,
            BossMode::Charging,
        ] {
            assert_eq!(mode_progress(&mode), 0.0, "{mode:?}");
        }
        for mode in timed_modes(Countdown::new(0.0)) {
            assert_eq!(mode_progress(&mode), 1.0, "{mode:?}");
        }
    }

    // --- The choice (T024). ---

    #[test]
    fn close_range_always_approaches_to_cleave() {
        let all_charge = phase(0.0, 1.0);
        for roll in [0.0, 0.5, 0.99] {
            assert_eq!(
                choose(CLOSE, CLOSE, &all_charge, roll, ChoiceStreak::default(), 1),
                BossChoice::Approach
            );
        }
        assert_eq!(
            choose(
                50.0,
                CLOSE,
                &all_charge,
                0.0,
                streak(BossChoice::Approach, 9),
                1
            ),
            BossChoice::Approach,
            "max_repeat does not apply at close range"
        );
    }

    #[test]
    fn far_range_rolls_by_the_phases_weights() {
        // Charge share 1 / (3 + 1) = 0.25.
        let p = phase(3.0, 1.0);
        let none = ChoiceStreak::default();
        assert_eq!(choose(500.0, CLOSE, &p, 0.2, none, 5), BossChoice::Charge);
        assert_eq!(choose(500.0, CLOSE, &p, 0.3, none, 5), BossChoice::Approach);
        let charges_only = phase(0.0, 2.0);
        assert_eq!(
            choose(500.0, CLOSE, &charges_only, 0.99, none, 5),
            BossChoice::Charge
        );
    }

    #[test]
    fn max_repeat_forces_the_other_choice_at_far_range() {
        let p = phase(1.0, 1.0);
        assert_eq!(
            choose(500.0, CLOSE, &p, 0.0, streak(BossChoice::Charge, 2), 2),
            BossChoice::Approach
        );
        assert_eq!(
            choose(500.0, CLOSE, &p, 0.99, streak(BossChoice::Approach, 2), 2),
            BossChoice::Charge
        );
        assert_eq!(
            choose(500.0, CLOSE, &p, 0.0, streak(BossChoice::Charge, 1), 2),
            BossChoice::Charge,
            "one below the limit is still free"
        );
    }

    #[test]
    fn a_streak_counts_repeats_and_resets_on_a_change() {
        let mut s = ChoiceStreak::default();
        s.record(BossChoice::Charge);
        s.record(BossChoice::Charge);
        assert_eq!(s, streak(BossChoice::Charge, 2));
        s.record(BossChoice::Approach);
        assert_eq!(s, streak(BossChoice::Approach, 1));
    }

    // --- The Charge (T026). ---

    #[test]
    fn it_backs_off_to_the_edge_farther_from_the_target() {
        let view = ViewSpan::new(2000.0, 1000.0);
        assert_eq!(back_off_x(view, 2200.0, HALF), 3000.0 - HALF);
        assert_eq!(back_off_x(view, 2900.0, HALF), 2000.0 + HALF);
    }

    fn target(id: u32, x: f32, y: f32) -> Target<u32> {
        Target {
            id,
            team: Team::Players,
            hurtbox: combat::hurtbox((x, y), 40.0, 90.0),
            feet_y: y,
            alive: true,
            invulnerable: false,
        }
    }

    #[test]
    fn the_charge_hits_whoever_its_body_meets_at_its_depth_once() {
        let body = combat::hurtbox((1000.0, 500.0), 100.0, 200.0);
        let blow = ChargeBlow {
            damage: 20.0,
            direction: -1.0,
            knockback: KnockbackSpec {
                distance: 80.0,
                time: 0.2,
            },
        };
        let in_path = target(1, 1030.0, 505.0);
        let stepped_aside = target(2, 1000.0, 560.0);
        let hits = charge_hits(&body, 500.0, 15.0, &[in_path, stepped_aside], &[], blow);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].target, 1);
        assert_eq!(hits[0].direction, -1.0, "pushed along the run");
        assert_eq!(hits[0].damage, 20.0);
        let again = charge_hits(&body, 500.0, 15.0, &[in_path], &[1], blow);
        assert!(again.is_empty(), "each target once per charge");
    }

    // --- Armour and the guard (T033). ---

    fn every_mode() -> Vec<BossMode> {
        let c = Countdown::new(1.0);
        let timer = AttackTimer::new(AttackSpec {
            wind_up: 1.0,
            active: 0.1,
            recovery: 0.5,
            reach: 100.0,
            height: 80.0,
            damage: 10.0,
            knockback: KnockbackSpec {
                distance: 0.0,
                time: 0.0,
            },
        });
        vec![
            BossMode::Entering,
            BossMode::Deciding(c),
            BossMode::Approaching(c),
            BossMode::Cleave {
                timer,
                landed: false,
            },
            BossMode::ChargeBackOff,
            BossMode::ChargeAlign(c),
            BossMode::ChargeWindUp(c),
            BossMode::Charging,
            BossMode::ChargeStunned(c),
            BossMode::Stunned {
                left: c,
                pause_left: 0.5,
            },
            BossMode::PhaseShift(c),
            BossMode::Summon(c),
            BossMode::Dying(c),
        ]
    }

    #[test]
    fn the_armour_is_on_in_every_attack_mode_and_the_phase_shift() {
        for mode in every_mode() {
            let expected = matches!(
                mode,
                BossMode::Cleave { .. }
                    | BossMode::ChargeBackOff
                    | BossMode::ChargeAlign(_)
                    | BossMode::ChargeWindUp(_)
                    | BossMode::Charging
                    | BossMode::Summon(_)
                    | BossMode::PhaseShift(_)
            );
            assert_eq!(is_armoured(&mode), expected, "{mode:?}");
        }
    }

    #[test]
    fn blows_stagger_only_between_attacks_and_only_without_the_guard() {
        for mode in every_mode() {
            let expected = match mode {
                BossMode::Entering | BossMode::Dying(_) => HitResponse::Ignored,
                BossMode::Deciding(_) | BossMode::Approaching(_) | BossMode::ChargeStunned(_) => {
                    HitResponse::Stagger
                }
                _ => HitResponse::Damage,
            };
            assert_eq!(hit_response(&mode, false), expected, "{mode:?}");
            let guarded = match expected {
                HitResponse::Stagger => HitResponse::Damage,
                other => other,
            };
            assert_eq!(
                hit_response(&mode, true),
                guarded,
                "{mode:?} with the guard up"
            );
        }
    }

    // --- Phases (T034). ---

    #[test]
    fn the_threshold_is_crossed_once_by_a_surviving_blow() {
        assert!(crosses_threshold(210.0, 190.0, 400.0, 0.5));
        assert!(
            crosses_threshold(210.0, 200.0, 400.0, 0.5),
            "exactly at the threshold"
        );
        assert!(
            !crosses_threshold(190.0, 170.0, 400.0, 0.5),
            "already below"
        );
        assert!(!crosses_threshold(250.0, 210.0, 400.0, 0.5), "still above");
        assert!(
            !crosses_threshold(210.0, 0.0, 400.0, 0.5),
            "a kill crosses no phase"
        );
    }

    // --- Two heroes (M7, T040). ---

    #[test]
    fn the_boss_re_picks_its_target_only_as_it_decides_or_lines_up_a_charge() {
        let timer = Countdown::new(1.0);
        assert!(retargets_on_entry(&BossMode::Deciding(timer)));
        assert!(retargets_on_entry(&BossMode::ChargeAlign(timer)));
        for mode in [
            BossMode::Entering,
            BossMode::Approaching(timer),
            BossMode::ChargeBackOff,
            BossMode::ChargeWindUp(timer),
            BossMode::Charging,
            BossMode::ChargeStunned(timer),
            BossMode::PhaseShift(timer),
            BossMode::Summon(timer),
            BossMode::Dying(timer),
        ] {
            assert!(!retargets_on_entry(&mode), "{mode:?}");
        }
    }
}
