//! The player-controlled hero: walks the lane, swings at enemies, collects potions, casts the
//! spell, and can be hurt and fall.
//!
//! Rust owns the hero's position, facing, swing, health, magic meter, cast, stun, invulnerability
//! and knockback; the scene only sets where it starts and what it looks like. A cast spends every
//! charge, freezes everyone else for `magic.cast_time` through the run's cast freeze, then hits
//! every enemy whose feet are on screen (see [`crate::magic`]); potions are found through
//! [`POTIONS_GROUP`] and collected only when they would help. Tuning values are read from the `Tuning`
//! autoload when used, never kept beyond one swing, so a reload reaches the hero on its next tick
//! or next swing. Nothing here assumes a single player: every input action is built from
//! `player_index`, and enemies reach heroes through the players' group (constitution, Principle
//! VII).

use godot::classes::{INode2D, Input, InputMap, Node2D, Polygon2D};
use godot::prelude::*;

use crate::beast::{self, MountCheck, MountPress, Rider, SweepView, beast_by_id, mount_candidates};
use crate::boss::Boss;
use crate::combat::{self, Facing};
use crate::enemy::Enemy;
use crate::fighter::{
    AttackAdvance, AttackPhase, AttackSpec, AttackStep, AttackTimer, Attacker, Countdown, Damage,
    Health, Hit, Knockback, Sweep, SwingKind, Target, Team, resolve_attack, sweep_hits,
};
use crate::fighters::FighterRef;
use crate::hit_stop::HitStopTimer;
use crate::magic::{MagicMeter, SpellTarget, on_screen, spell_damage};
use crate::movement::{self, Limits, Speeds};
use crate::player::PlayerId;
use crate::potion::{POTIONS_GROUP, Potion, PotionKind, can_collect, potion_useful, reach_box};
use crate::run::RunTracker;
use crate::training_dummy::{TrainingDummy, rect_size, to_rect2};
use crate::tuning::{AttackTuning, BeastTuning, TuningValues};
use crate::tuning_store::TuningStore;
use crate::view;

/// Name of the child node whose polygon defines the hero's width (built in the editor).
const BODY_PATH: &str = "Body";

/// Where the `Tuning` autoload lives in the scene tree.
const TUNING_PATH: &str = "/root/Tuning";

/// Where the `HitStop` autoload lives in the scene tree.
const HIT_STOP_PATH: &str = "/root/HitStop";

/// Where the `Run` autoload lives in the scene tree.
const RUN_PATH: &str = "/root/Run";

/// A character walked around the lane by one player, who can swing at enemies in front of it.
///
/// The origin is at the hero's feet, so Godot's Y-sort draws it in front of anything whose base
/// is higher on the screen. If its input actions, `Body` child or the autoloads are unusable, it
/// reports one error in `ready()` and never moves. While `Tuning` has no valid values it stands
/// still, and it starts moving on the first tick after a successful reload. While `HitStop` is
/// frozen it does nothing at all.
#[derive(GodotClass)]
#[class(base = Node2D)]
pub struct Hero {
    /// Which player controls this hero; picks the input actions `p{index}_left` and so on.
    #[export]
    player_index: i32,
    /// Everything needed to act; `None` until `ready()` succeeds, and for good if it fails.
    setup: Option<Setup>,
    /// The way the hero faces: the way it last moved horizontally.
    facing: Facing,
    /// What the hero is doing.
    mode: HeroMode,
    /// Health points; `None` until the first tick with tuning, which starts it full.
    health: Option<Health>,
    /// Runs after a blow lands; blows cannot land while it does. Beside the mode, because the
    /// hero walks and swings while blinking.
    invulnerable: Countdown,
    /// The slide from the last blow taken, if it is still under way; runs in every mode.
    knockback: Option<Knockback>,
    /// Targets hit since the game started, one per target per swing.
    hits_landed: i64,
    /// This hero's magic charges; `None` until the first tick with tuning, which starts it empty.
    magic: Option<MagicMeter>,
    /// A magic press seen while play was frozen, acted on at the first step after. A press lasts
    /// one frame, and the panic press right after a hit falls inside the impact freeze, so
    /// without this the emergency cast would be lost.
    magic_pressed: bool,
    /// The hero's own walk in its last step, in px/s after the lane clamp; zero when it did not
    /// walk. For drawing the stride; knockback is not included.
    velocity: Vector2,
    /// The beast the hero rides (M8), beside the mode so riding combines with walking, swinging
    /// and casting (research R2). Any blow that lands clears it first.
    mount: Option<InstanceId>,
    base: Base<Node2D>,
}

/// What the hero is doing. Every use is an exhaustive `match`, so a new mode cannot be forgotten.
enum HeroMode {
    /// Walking (or standing); a press of attack starts a swing.
    Free,
    /// Swinging; the hero neither moves nor turns.
    Attacking(Swing),
    /// Stunned by a blow: no moving or attacking until the countdown runs out.
    HitStun(Stun),
    /// Casting the spell: play is frozen for everyone else, the hero neither moves nor turns, and
    /// no blow can land on it; at the end of the cast the impact resolves (research R4).
    Casting(Cast),
    /// Fallen. Stays so until the restart reloads the scene.
    Dead,
}

/// What the hero is doing, for drawing: [`HeroMode`] without its timers. Exported to GDScript as
/// an integer, which `hero_animator.gd` mirrors in an enum with the same values.
#[derive(GodotConvert, Debug, Clone, Copy, PartialEq, Eq)]
#[godot(via = i64)]
pub enum HeroState {
    /// Walking or standing.
    Free = 0,
    /// Swinging.
    Attacking = 1,
    /// Stunned by a blow.
    HitStun = 2,
    /// Casting the spell.
    Casting = 3,
    /// Fallen.
    Dead = 4,
}

/// The part of the hero's swing, for drawing. Exported to GDScript as an integer, mirrored in
/// `hero_animator.gd`.
#[derive(GodotConvert, Debug, Clone, Copy, PartialEq, Eq)]
#[godot(via = i64)]
pub enum HeroAttackPhase {
    /// Before the blow can land.
    WindUp = 0,
    /// The blow can land.
    Active = 1,
    /// After the blow.
    Recovery = 2,
}

impl From<AttackPhase> for HeroAttackPhase {
    fn from(phase: AttackPhase) -> Self {
        match phase {
            AttackPhase::WindUp => Self::WindUp,
            AttackPhase::Active => Self::Active,
            AttackPhase::Recovery => Self::Recovery,
        }
    }
}

/// The drawn state for `mode`.
fn hero_state(mode: &HeroMode) -> HeroState {
    match mode {
        HeroMode::Free => HeroState::Free,
        HeroMode::Attacking(_) => HeroState::Attacking,
        HeroMode::HitStun(_) => HeroState::HitStun,
        HeroMode::Casting(_) => HeroState::Casting,
        HeroMode::Dead => HeroState::Dead,
    }
}

/// How far through its timed part `mode` is, from 0 to 1: the swing's current phase, the stun or
/// the cast; 0 when free or fallen.
fn mode_progress(mode: &HeroMode) -> f32 {
    match mode {
        HeroMode::Attacking(swing) => swing.timer.progress(),
        HeroMode::HitStun(stun) => stun.progress(),
        HeroMode::Casting(cast) if cast.length > 0.0 => {
            (1.0 - cast.timer.remaining() / cast.length).clamp(0.0, 1.0)
        }
        HeroMode::Casting(_) | HeroMode::Free | HeroMode::Dead => 0.0,
    }
}

/// One stun under way.
struct Stun {
    /// Time left.
    timer: Countdown,
    /// The stun's whole length, for its progress.
    length: f32,
    /// Whether the blow came from behind the hero, so it is drawn lurching forwards.
    from_behind: bool,
}

impl Stun {
    /// A stun of `length` seconds from a blow pushing the hero along `push_direction` (−1 or 1)
    /// while it faces `facing`: a push the way it faces means the blow came from behind.
    fn new(length: f32, push_direction: f32, facing: Facing) -> Self {
        Self {
            timer: Countdown::new(length),
            length,
            from_behind: push_direction * facing.sign() > 0.0,
        }
    }

    /// From 0 at the blow to 1 when the stun ends; 1 for a stun of length 0.
    fn progress(&self) -> f32 {
        if self.length > 0.0 {
            (1.0 - self.timer.remaining() / self.length).clamp(0.0, 1.0)
        } else {
            1.0
        }
    }
}

/// One swing under way.
struct Swing {
    /// The attack's part, time and values (copied at the start, so a reload applies next swing).
    timer: AttackTimer,
    /// Whether attack was pressed during recovery, to swing again the moment this one ends.
    queued: bool,
    /// Targets this swing has hit, so each is hit at most once per swing.
    hit_this_swing: Vec<InstanceId>,
    /// The axe, or the beast's tail while riding; fixed at the start.
    kind: SwingKind,
}

impl Swing {
    /// A new swing of `kind` with `spec`.
    fn new(kind: SwingKind, spec: AttackSpec) -> Self {
        Self {
            timer: AttackTimer::new(spec),
            queued: false,
            hit_this_swing: Vec::new(),
            kind,
        }
    }
}

/// The swing a hero starts: the axe on foot, the beast's tail sweep while mounted, with the hero
/// rider's damage set (research R3, clarified). A swing queued in a sweep's recovery is started
/// the same way, so a rider never swings the axe.
fn swing_for(mounted: bool, axe: &AttackTuning, beast: &BeastTuning) -> (SwingKind, AttackSpec) {
    if mounted {
        (SwingKind::Tail, beast::tail_spec(beast, Team::Players))
    } else {
        (SwingKind::Weapon, AttackSpec::from_tuning(axe))
    }
}

/// The hero's walk speeds: its own on foot, the beast's hero speeds while mounted.
fn walk_speeds(own: Speeds, beast: &BeastTuning, mounted: bool) -> Speeds {
    if mounted {
        let ride = beast.hero_speeds();
        Speeds {
            horizontal: ride.horizontal_speed(),
            vertical: ride.vertical_speed(),
        }
    } else {
        own
    }
}

/// Whether a blow lands on a hero: not while fallen, blinking after a blow, or casting. Only a
/// blow that lands throws a rider off, so a cast never loses the beast (FR-009).
fn blow_lands(dead: bool, invulnerable: bool, casting: bool) -> bool {
    !(dead || invulnerable || casting)
}

/// One cast under way.
struct Cast {
    /// Time to the impact.
    timer: Countdown,
    /// The cast's whole length, for its progress (copied at the start, so a reload applies next
    /// cast).
    length: f32,
    /// The charges it spent.
    charges: u32,
}

/// Whether a hero in `mode` may start a cast: at once from walking, a swing or a stun (the spell
/// is an emergency escape, spec clarification), never while casting or fallen.
fn can_cast(mode: &HeroMode) -> bool {
    match mode {
        HeroMode::Free | HeroMode::Attacking(_) | HeroMode::HitStun(_) => true,
        HeroMode::Casting(_) | HeroMode::Dead => false,
    }
}

/// Whether a magic press is kept for the next step: yes through an impact freeze (the panic cast
/// right after a hit, M4b), never during a cast freeze, so a cast during another cast does nothing
/// and spends nothing (FR-012, research R10).
fn keep_magic_press(cast_frozen: bool) -> bool {
    !cast_frozen
}

/// The health a fallen hero gets back up with: `share` of `max`, at least one point.
fn revived_health(share: f32, max: f32) -> f32 {
    (share * max).max(1.0).min(max)
}

/// What a hero checks once in `ready()`: the parts that a tuning reload cannot fix.
struct Setup {
    /// The player controlling this hero, checked from `player_index`.
    player: PlayerId,
    actions: PlayerActions,
    /// Half the `Body` width: keeps the hero on screen and is where its swing starts.
    half_width: f32,
    /// The single source of every tuning value, read when needed.
    tuning: Gd<TuningStore>,
    /// The shared impact freeze.
    hit_stop: Gd<HitStopTimer>,
    /// The run, told when the hero falls.
    run: Gd<RunTracker>,
}

/// One player's input actions, built once so no action name is typed elsewhere.
struct PlayerActions {
    left: StringName,
    right: StringName,
    up: StringName,
    down: StringName,
    attack: StringName,
    magic: StringName,
    mount: StringName,
}

impl PlayerActions {
    /// Builds the action names for `player` and checks each exists in the Input Map.
    fn try_new(player: PlayerId) -> Result<Self, String> {
        let player_index = player.index();
        let name = |action_kind: &str| -> Result<StringName, String> {
            let action = format!("p{player_index}_{action_kind}");
            if InputMap::singleton().has_action(&action) {
                Ok(StringName::from(&action))
            } else {
                Err(format!(
                    "input action `{action}` for player {player_index} is missing from the \
                     Input Map"
                ))
            }
        };
        Ok(Self {
            left: name("left")?,
            right: name("right")?,
            up: name("up")?,
            down: name("down")?,
            attack: name("attack")?,
            magic: name("magic")?,
            mount: name("mount")?,
        })
    }
}

#[godot_api]
impl INode2D for Hero {
    fn init(base: Base<Node2D>) -> Self {
        // Player 1 is the default controller for a hero placed in the editor; the scene can
        // change it. A hero starts free, facing right, with no hits; health is filled on the
        // first tick with tuning, and `setup` by `ready()`.
        Self {
            player_index: 1,
            setup: None,
            facing: Facing::Right,
            mode: HeroMode::Free,
            health: None,
            invulnerable: Countdown::default(),
            knockback: None,
            hits_landed: 0,
            magic: None,
            magic_pressed: false,
            velocity: Vector2::ZERO,
            mount: None,
            base,
        }
    }

    fn ready(&mut self) {
        match self.set_up() {
            Ok(setup) => {
                self.setup = Some(setup);
                self.base_mut().add_to_group(Team::Players.group());
            }
            Err(message) => {
                godot_error!("Hero: {message}");
            }
        }
    }

    fn physics_process(&mut self, delta: f64) {
        let Some(setup) = &self.setup else {
            return;
        };
        // Read before any freeze check, so a press during an impact freeze is kept for the next
        // step. A press during a cast freeze (another hero's spell, or this hero's own) is dropped:
        // a cast during a cast does nothing and spends nothing (FR-012, research R10).
        if setup.run.bind().is_playing()
            && Input::singleton().is_action_just_pressed(&setup.actions.magic)
        {
            self.magic_pressed = keep_magic_press(setup.run.bind().is_cast_frozen());
        }
        if setup.hit_stop.bind().is_frozen() {
            return;
        }
        // During a cast only the casters step; another hero waits like everyone else.
        if setup.run.bind().is_cast_frozen() && !self.is_casting() {
            return;
        }
        let Some(values) = setup.tuning.bind().values() else {
            return;
        };
        let playing = setup.run.bind().is_playing();
        let attack_pressed =
            playing && Input::singleton().is_action_just_pressed(&setup.actions.attack);
        let mount_pressed =
            playing && Input::singleton().is_action_just_pressed(&setup.actions.mount);
        let magic_pressed = std::mem::take(&mut self.magic_pressed) && playing;
        let delta = delta as f32;
        self.velocity = Vector2::ZERO;
        let max_health = values.hero().max_health();
        match &mut self.health {
            Some(health) => health.set_max(max_health),
            None => self.health = Some(Health::new(max_health)),
        }
        let max_charges = values.magic().max_charges();
        match &mut self.magic {
            Some(magic) => magic.set_max(max_charges),
            None => self.magic = Some(MagicMeter::new(max_charges)),
        }
        self.invulnerable.tick(delta);
        self.check_mount();
        if mount_pressed {
            self.press_mount(&values);
        }
        if magic_pressed && can_cast(&self.mode) {
            self.try_cast(&values);
        }
        self.slide(&values, delta);
        let mode = std::mem::replace(&mut self.mode, HeroMode::Free);
        self.mode = match mode {
            HeroMode::Free if attack_pressed => HeroMode::Attacking(self.new_swing(&values)),
            HeroMode::Free => {
                if playing {
                    self.walk(&values, delta);
                }
                HeroMode::Free
            }
            HeroMode::Attacking(swing) => self.swing(swing, attack_pressed, &values, delta),
            HeroMode::HitStun(mut stun) => {
                if stun.timer.tick(delta) {
                    HeroMode::Free
                } else {
                    HeroMode::HitStun(stun)
                }
            }
            HeroMode::Casting(mut cast) => {
                if cast.timer.tick(delta) {
                    self.impact(&values, cast.charges);
                    HeroMode::Free
                } else {
                    HeroMode::Casting(cast)
                }
            }
            HeroMode::Dead => HeroMode::Dead,
        };
        self.carry_beast(&values);
        if !self.is_dead() {
            self.collect_potions(&values);
        }
    }
}

#[godot_api]
impl Hero {
    /// Magic was pressed while the hero may cast: with charges, the cast starts at once, spending
    /// them all, dropping a swing or a stun and any slide, freezing everyone else and clearing any
    /// impact freeze; with none, only `cast_failed_empty` is emitted.
    fn try_cast(&mut self, values: &TuningValues) {
        let Some(magic) = &mut self.magic else {
            return;
        };
        if magic.is_empty() {
            self.signals().cast_failed_empty().emit();
            return;
        }
        let charges = magic.spend_all();
        let Some(setup) = &self.setup else {
            return;
        };
        let (mut run, mut hit_stop) = (setup.run.clone(), setup.hit_stop.clone());
        let length = values.magic().cast_time();
        self.mode = HeroMode::Casting(Cast {
            timer: Countdown::new(length),
            length,
            charges,
        });
        self.knockback = None;
        run.bind_mut().begin_cast();
        hit_stop.bind_mut().clear();
        self.signals().cast_started().emit(i64::from(charges));
        self.announce_magic();
    }

    /// The cast's impact (research R6): every enemy and dummy whose feet are on screen is hit once
    /// with the spell's damage; then the freeze ends and `spell_impact` is emitted. Targets are the
    /// children of the hero's parent (`World`), not the enemies' group, which an entering enemy has
    /// not joined yet.
    fn impact(&mut self, values: &TuningValues, charges: u32) {
        let magic = values.magic();
        let damage = spell_damage(
            magic.damage_mode(),
            magic.damage_per_charge(),
            magic.flat_damage(),
            charges,
        );
        let x = self.base().get_position().x;
        let span = view::current_span(&self.base());
        let rect = self.base().get_viewport_rect();
        let screen = combat::Rect {
            left: span.left,
            right: span.right,
            top: rect.position.y,
            bottom: rect.position.y + rect.size.y,
        };
        let caster = self.setup.as_ref().map(|setup| setup.player);
        if let (Some(world), Some(caster)) = (self.base().get_parent(), caster) {
            for child in world.get_children().iter_shared() {
                cast_spell_on(child, damage, x, caster, &screen);
            }
        }
        if let Some(setup) = &self.setup {
            let mut run = setup.run.clone();
            run.bind_mut().end_cast();
        }
        self.signals().spell_impact().emit();
    }

    /// Emits `magic_changed` with the meter's charges and maximum.
    fn announce_magic(&mut self) {
        if let Some(magic) = self.magic {
            self.signals()
                .magic_changed()
                .emit(i64::from(magic.charges()), i64::from(magic.max()));
        }
    }

    /// Collects every potion the hero stands on at about its depth that would do something
    /// (research R9): a health potion heals, a magic one adds a charge. A potion that would do
    /// nothing stays on the ground. A rider also collects with the beast's body, since the beast
    /// keeps it further from the screen's edge than a hero on foot.
    fn collect_potions(&mut self, values: &TuningValues) {
        let Some(hero_box) = self.hurtbox_rect() else {
            return;
        };
        let position = self.base().get_position();
        let feet_y = position.y;
        let beast_body = self.mount.is_some().then(|| {
            let beast_values = values.beast();
            combat::hurtbox(
                beast::beast_feet((position.x, position.y), beast_values.depth_offset()),
                beast_values.body_width(),
                beast_values.body_height(),
            )
        });
        let hero_box = reach_box(&hero_box, beast_body.as_ref());
        let potions = self.base().get_tree().get_nodes_in_group(POTIONS_GROUP);
        for node in potions.iter_shared() {
            let Ok(mut potion) = node.try_cast::<Potion>() else {
                continue;
            };
            if potion.is_queued_for_deletion() {
                continue;
            }
            let (kind, potion_box, potion_feet_y) = {
                let potion = potion.bind();
                let Some(potion_box) = potion.pickup_rect() else {
                    continue;
                };
                (potion.potion_kind(), potion_box, potion.feet_y())
            };
            let reached = can_collect(
                &hero_box,
                feet_y,
                &potion_box,
                potion_feet_y,
                values.depth_tolerance(),
            );
            let health_full = self.health.is_none_or(|h| h.is_full());
            let meter_full = self.magic.is_none_or(|m| m.is_full());
            if !reached || !potion_useful(kind, health_full, meter_full) {
                continue;
            }
            match kind {
                PotionKind::Health => {
                    if let Some(health) = &mut self.health {
                        health.heal(values.potions().heal_amount());
                    }
                }
                PotionKind::Magic => {
                    if let Some(magic) = &mut self.magic {
                        magic.add_charge();
                    }
                    self.announce_magic();
                }
            }
            potion.queue_free();
            self.signals().potion_collected().emit(&kind.to_godot());
        }
    }

    /// Emitted when a blow lands on the hero. `direction` is the push (−1 left, 1 right);
    /// `strength` is the knockback distance in pixels. Handlers must not call back into the hero.
    #[signal]
    fn was_hit(direction: f32, strength: f32);

    /// Emitted once, when the hero's health reaches zero and it falls. Handlers must not call back
    /// into the hero.
    #[signal]
    fn died();

    /// Emitted when the hero's charges change (a potion, a cast, F9), with the charges and the most
    /// it can hold. Handlers must not call back into the hero.
    #[signal]
    fn magic_changed(charges: i64, max: i64);

    /// Emitted when the hero collects a potion, with its kind (`"Health"` or `"Magic"`). Handlers
    /// must not call back into the hero.
    #[signal]
    fn potion_collected(kind: GString);

    /// Emitted when a cast starts, with the charges it spends. Handlers must not call back into the
    /// hero.
    #[signal]
    fn cast_started(charges: i64);

    /// Emitted when a cast's impact has resolved and the freeze has ended. Handlers must not call
    /// back into the hero.
    #[signal]
    fn spell_impact();

    /// Emitted when magic is pressed with no charges; nothing else happens. Handlers must not call
    /// back into the hero.
    #[signal]
    fn cast_failed_empty();

    /// Emitted when a fallen hero gets back up (its encounter was cleared). Handlers must not call
    /// back into the hero.
    #[signal]
    fn revived();

    /// The number of the player controlling this hero: 1 or 2 (as set in the scene or by the
    /// stage before the hero is added).
    #[func]
    pub fn player_index(&self) -> i64 {
        i64::from(self.player_index)
    }

    /// Whether the hero is casting the spell.
    #[func]
    pub fn is_casting(&self) -> bool {
        matches!(self.mode, HeroMode::Casting(_))
    }

    /// How far the cast is from its start (0) to its impact (1); 0 when not casting. Drives the
    /// screen flash.
    #[func]
    pub fn cast_progress(&self) -> f32 {
        if self.is_casting() {
            mode_progress(&self.mode)
        } else {
            0.0
        }
    }

    /// What the hero is doing, for drawing its pose.
    #[func]
    pub fn state(&self) -> HeroState {
        hero_state(&self.mode)
    }

    /// The part of the swing under way, for drawing; `WindUp` when not swinging.
    #[func]
    pub fn attack_phase(&self) -> HeroAttackPhase {
        match &self.mode {
            HeroMode::Attacking(swing) => swing.timer.phase().into(),
            HeroMode::Free | HeroMode::HitStun(_) | HeroMode::Casting(_) | HeroMode::Dead => {
                HeroAttackPhase::WindUp
            }
        }
    }

    /// 0 to 1 through the current swing phase, the hit-stun or the cast; 0 when free or dead.
    /// Drives the pose of every timed move, so the drawing never runs ahead of or behind the rules.
    #[func]
    pub fn phase_progress(&self) -> f32 {
        mode_progress(&self.mode)
    }

    /// The hero's own walk in its last step, in px/s after the lane clamp: zero when standing,
    /// pressing into a lane limit, swinging, stunned, casting or fallen, and during a knockback
    /// slide that is not a walk. Sets the pace of the stride.
    #[func]
    pub fn velocity(&self) -> Vector2 {
        self.velocity
    }

    /// −1 when the hero faces left, 1 when it faces right; flips its drawing.
    #[func]
    pub fn facing_x(&self) -> f32 {
        self.facing.sign()
    }

    /// Whether the blow that started the current hit-stun came from behind; false when not
    /// stunned. Picks the stagger drawn.
    #[func]
    pub fn is_stunned_from_behind(&self) -> bool {
        match &self.mode {
            HeroMode::HitStun(stun) => stun.from_behind,
            HeroMode::Free | HeroMode::Attacking(_) | HeroMode::Casting(_) | HeroMode::Dead => {
                false
            }
        }
    }

    /// Magic charges held, for the meter; 0 before the first tick with tuning.
    #[func]
    pub fn charges(&self) -> i64 {
        self.magic.map_or(0, |m| i64::from(m.charges()))
    }

    /// The most charges the hero can hold, for the meter's pips; 0 before the first tick with
    /// tuning.
    #[func]
    pub fn max_charges(&self) -> i64 {
        self.magic.map_or(0, |m| i64::from(m.max()))
    }

    /// Fills the magic meter (the F9 cheat). Does nothing once the hero has fallen or before the
    /// first tick with tuning.
    #[func]
    pub fn refill_magic(&mut self) {
        if self.is_dead() {
            return;
        }
        if let Some(magic) = &mut self.magic {
            magic.refill();
            self.announce_magic();
        }
    }

    /// Targets hit since the game started, one per target per swing. Shown by the debug overlay.
    #[func]
    pub fn hits_landed(&self) -> i64 {
        self.hits_landed
    }

    /// Health points left, for the health bar; `0.0` before the first tick with tuning.
    #[func]
    pub fn health(&self) -> f32 {
        self.health.map_or(0.0, |h| h.current())
    }

    /// Health points when full, for the health bar; `0.0` before the first tick with tuning.
    #[func]
    pub fn max_health(&self) -> f32 {
        self.health.map_or(0.0, |h| h.max())
    }

    /// Whether blows cannot land on the hero right now (just after being hit); drives the blink.
    #[func]
    pub fn is_invulnerable(&self) -> bool {
        self.invulnerable.is_running()
    }

    /// Whether the hero has fallen.
    #[func]
    pub fn is_dead(&self) -> bool {
        match self.mode {
            HeroMode::Dead => true,
            HeroMode::Free
            | HeroMode::Attacking(_)
            | HeroMode::HitStun(_)
            | HeroMode::Casting(_) => false,
        }
    }

    /// Back to full health (the F4 cheat). Does nothing once the hero has fallen.
    #[func]
    pub fn refill_health(&mut self) {
        if self.is_dead() {
            return;
        }
        if let Some(health) = &mut self.health {
            health.refill();
        }
    }

    /// The hero's hurtbox in screen pixels, from `hero.hurtbox_width` and `hurtbox_height`; an empty
    /// rectangle while there is no tuning. For the debug hitbox drawing.
    #[func]
    pub fn hurtbox(&self) -> Rect2 {
        // Drawn lifted to the saddle while riding; the hit rules compare left-right overlap and
        // feet depth, so the lift changes no hit (research R2).
        let lift = Vector2::new(0.0, -self.mount_lift());
        self.hurtbox_rect().map_or_else(Rect2::default, |hurt| {
            let rect = to_rect2(&hurt);
            Rect2::new(rect.position + lift, rect.size)
        })
    }

    /// Whether the hero rides a beast (M8).
    #[func]
    pub fn is_mounted(&self) -> bool {
        self.mount.is_some()
    }

    /// The beast it rides, so its drawing can sit on the saddle (M9e); null on foot.
    #[func]
    pub fn ridden_beast(&self) -> Option<Gd<beast::Beast>> {
        self.mount.and_then(beast_by_id)
    }

    /// How far the hero's drawing is lifted: `beast.saddle_height` while riding, else 0.
    #[func]
    pub fn mount_lift(&self) -> f32 {
        if self.mount.is_none() {
            return 0.0;
        }
        self.setup
            .as_ref()
            .and_then(|setup| setup.tuning.bind().values())
            .map_or(0.0, |values| values.beast().saddle_height())
    }

    /// The tuned size of the hero's hurtbox (`hero.hurtbox_width` by `hurtbox_height`), for
    /// drawing its body; `Vector2.ZERO` while there is no tuning. Never empty otherwise.
    #[func]
    pub fn body_size(&self) -> Vector2 {
        self.hurtbox_rect()
            .map_or(Vector2::ZERO, |hurt| rect_size(&hurt))
    }

    /// The area the swing can land in, in screen pixels, while it is in its active part; an empty
    /// rectangle otherwise. For the debug hitbox drawing only.
    #[func]
    pub fn attack_box(&self) -> Rect2 {
        match &self.mode {
            HeroMode::Attacking(swing) => match (swing.timer.phase(), swing.kind) {
                (AttackPhase::Active, SwingKind::Weapon) => self
                    .attacker(&swing.timer.spec(), 0.0)
                    .map_or_else(Rect2::default, |a| to_rect2(&a.attack_box())),
                (AttackPhase::Active, SwingKind::Tail) => self
                    .setup
                    .as_ref()
                    .and_then(|setup| setup.tuning.bind().values())
                    .and_then(|values| self.sweep(&swing.timer.spec(), &values))
                    .map_or_else(Rect2::default, |sweep| to_rect2(&sweep.reach_box())),
                (AttackPhase::WindUp | AttackPhase::Recovery, _) => Rect2::default(),
            },
            HeroMode::Free | HeroMode::HitStun(_) | HeroMode::Casting(_) | HeroMode::Dead => {
                Rect2::default()
            }
        }
    }

    /// Where the debug overlay should put a new training dummy: in front of the hero at its depth,
    /// just inside reach, stepping half a dummy's width further along the facing for each spot
    /// already taken, and kept on screen. The hero's own position if there is no tuning.
    #[func]
    pub fn dummy_spawn_point(&self) -> Vector2 {
        let position = self.base().get_position();
        let Some(setup) = &self.setup else {
            return position;
        };
        let Some(values) = setup.tuning.bind().values() else {
            return position;
        };
        let others_x: Vec<f32> = self
            .dummies()
            .iter()
            .map(|dummy| dummy.get_position().x)
            .collect();
        let (x, y) = combat::spawn_point(
            (position.x, position.y),
            self.facing,
            setup.half_width,
            values.hero().attack().reach(),
            values.dummy().hurtbox_width(),
            &others_x,
            view::current_span(&self.base()),
        );
        Vector2::new(x, y)
    }
}

impl Hero {
    /// Sets who controls this hero; the stage calls it before adding a joining hero to the scene,
    /// since the input actions are chosen in `ready()`.
    pub fn set_player(&mut self, player: PlayerId) {
        self.player_index = player.index() as i32;
    }

    /// The player controlling this hero, once `ready()` has checked it.
    pub fn player(&self) -> Option<PlayerId> {
        self.setup.as_ref().map(|setup| setup.player)
    }

    /// Gets a fallen hero back up (its encounter was cleared, FR-014): `share` of its maximum
    /// health (at least one point), its magic kept, walking again, briefly unhittable, put back
    /// onto the screen, and `revived` emitted. A living hero is left as it is; returns whether it
    /// got up.
    pub fn revive(&mut self, share: f32) -> bool {
        if !self.is_dead() {
            return false;
        }
        let Some(values) = self
            .setup
            .as_ref()
            .and_then(|setup| setup.tuning.bind().values())
        else {
            return false;
        };
        let Some(health) = &mut self.health else {
            return false;
        };
        let points = revived_health(share, health.max());
        health.revive(points);
        self.mode = HeroMode::Free;
        self.knockback = None;
        self.invulnerable = Countdown::new(values.invulnerability_time());
        let position = self.base().get_position();
        let clamped = self.clamped(position, &values);
        self.base_mut().set_position(clamped);
        self.signals().revived().emit();
        true
    }

    /// How the hit rule sees the hero, or `None` while there is no tuning.
    pub fn target(&self) -> Option<Target<InstanceId>> {
        Some(Target {
            id: self.base().instance_id(),
            team: Team::Players,
            hurtbox: self.hurtbox_rect()?,
            feet_y: self.base().get_position().y,
            alive: !self.is_dead(),
            invulnerable: self.invulnerable.is_running() || self.is_casting(),
        })
    }

    /// Takes a blow from an enemy, unless fallen or invulnerable: health drops, the knockback
    /// starts and `was_hit` is emitted; a surviving hero is stunned (any swing is cancelled) and
    /// becomes invulnerable for a while; a killed hero falls and the run ends.
    pub fn take_hit(&mut self, hit: &Hit<InstanceId>) {
        if !blow_lands(
            self.is_dead(),
            self.invulnerable.is_running(),
            self.is_casting(),
        ) {
            return;
        }
        // A blow that lands throws a rider off before anything else, beside the beast on the side
        // the blow pushes (FR-009, research R5); the slide starts from there.
        self.throw_off(hit.direction);
        let Some(setup) = &self.setup else {
            return;
        };
        let Some(values) = setup.tuning.bind().values() else {
            return;
        };
        let mut run = setup.run.clone();
        let player = setup.player;
        let Some(health) = &mut self.health else {
            return;
        };
        let damage = health.damage(hit.damage);
        let start_x = self.base().get_position().x;
        self.knockback = Knockback::start(start_x, hit.direction, hit.knockback);
        self.signals()
            .was_hit()
            .emit(hit.direction, hit.knockback.distance);
        match damage {
            Damage::Survived => {
                self.mode = HeroMode::HitStun(Stun::new(
                    values.hero().hit_stun_time(),
                    hit.direction,
                    self.facing,
                ));
                self.invulnerable = Countdown::new(values.invulnerability_time());
            }
            Damage::Killed => {
                self.mode = HeroMode::Dead;
                self.signals().died().emit();
                // Not the run's end unless every joined hero is down (FR-014).
                run.bind_mut().hero_fell(player);
            }
            Damage::AlreadyDead => {}
        }
    }

    /// A new swing with the current values: the axe, or the tail sweep while mounted.
    fn new_swing(&self, values: &TuningValues) -> Swing {
        let (kind, spec) = swing_for(
            self.mount.is_some(),
            &values.hero().attack(),
            &values.beast(),
        );
        Swing::new(kind, spec)
    }

    /// Walks one tick, as in M1, and turns towards any horizontal input.
    fn walk(&mut self, values: &TuningValues, delta: f32) {
        let Some(setup) = &self.setup else {
            return;
        };
        let actions = &setup.actions;
        let input = Input::singleton().get_vector(
            &actions.left,
            &actions.right,
            &actions.up,
            &actions.down,
        );
        let hero = values.hero();
        let mounted = self.mount.is_some();
        let speeds = walk_speeds(
            Speeds {
                horizontal: hero.horizontal_speed(),
                vertical: hero.vertical_speed(),
            },
            &values.beast(),
            mounted,
        );
        let span = view::current_span(&self.base());
        let limits = if mounted {
            self.ride_limits(values)
        } else {
            Limits {
                min_x: span.left + setup.half_width,
                max_x: (span.right - setup.half_width).max(span.left + setup.half_width),
                min_y: values.lane_top(),
                max_y: values.lane_bottom(),
            }
        };
        let position = self.base().get_position();
        let (x, y) = movement::step(
            (position.x, position.y),
            (input.x, input.y),
            speeds,
            delta,
            limits,
        );
        self.facing = self.facing.after_input(input.x);
        if delta > 0.0 {
            self.velocity = Vector2::new(x - position.x, y - position.y) / delta;
        }
        self.base_mut().set_position(Vector2::new(x, y));
    }

    /// `position` kept inside the lane and the current screen by the hero's half width.
    fn clamped(&self, position: Vector2, values: &TuningValues) -> Vector2 {
        let half_width = self.setup.as_ref().map_or(0.0, |setup| setup.half_width);
        let (x, y) = combat::clamp_to_area(
            (position.x, position.y),
            half_width,
            view::current_span(&self.base()),
            values.lane_top(),
            values.lane_bottom(),
        );
        Vector2::new(x, y)
    }

    /// Moves any knockback slide on by one tick, keeping the hero inside the lane and the screen.
    fn slide(&mut self, values: &TuningValues, delta: f32) {
        let Some(half_width) = self.setup.as_ref().map(|s| s.half_width) else {
            return;
        };
        let Some(mut knockback) = self.knockback else {
            return;
        };
        let mut position = self.base().get_position();
        position.x = knockback.advance(delta);
        let (x, y) = combat::clamp_to_area(
            (position.x, position.y),
            half_width,
            view::current_span(&self.base()),
            values.lane_top(),
            values.lane_bottom(),
        );
        let stopped_at_limit = x != position.x;
        self.knockback = (!knockback.is_done() && !stopped_at_limit).then_some(knockback);
        self.base_mut().set_position(Vector2::new(x, y));
    }

    /// Moves a swing on by one tick: remembers a press made in recovery, lands the blow on any
    /// new target while the swing is active, and says what the hero does next.
    fn swing(
        &mut self,
        mut swing: Swing,
        attack_pressed: bool,
        values: &TuningValues,
        delta: f32,
    ) -> HeroMode {
        if attack_pressed {
            match swing.timer.phase() {
                AttackPhase::Recovery => swing.queued = true,
                AttackPhase::WindUp | AttackPhase::Active => {}
            }
        }
        let AttackAdvance { step, was_active } = swing.timer.advance(delta);
        if was_active {
            self.land_blow(
                &swing.timer.spec(),
                values,
                &mut swing.hit_this_swing,
                swing.kind,
            );
        }
        match step {
            AttackStep::Continue => HeroMode::Attacking(swing),
            AttackStep::Finished if swing.queued => HeroMode::Attacking(self.new_swing(values)),
            AttackStep::Finished => HeroMode::Free,
        }
    }

    /// Hits every enemy the active swing reaches that it has not hit yet: each takes the hit,
    /// the counter goes up, and play freezes once for the swing, however many targets it hits.
    fn land_blow(
        &mut self,
        spec: &AttackSpec,
        values: &TuningValues,
        hit_this_swing: &mut Vec<InstanceId>,
        kind: SwingKind,
    ) {
        let mut enemies = FighterRef::in_team(&self.base().get_tree(), Team::Enemies);
        let targets: Vec<Target<InstanceId>> =
            enemies.iter().filter_map(FighterRef::target).collect();
        let hits = match kind {
            SwingKind::Weapon => {
                let Some(attacker) = self.attacker(spec, values.depth_tolerance()) else {
                    return;
                };
                resolve_attack(&attacker, &targets, hit_this_swing)
            }
            SwingKind::Tail => {
                let Some(sweep) = self.sweep(spec, values) else {
                    return;
                };
                sweep_hits(&sweep, &targets, hit_this_swing)
            }
        };
        if hits.is_empty() {
            return;
        }
        for hit in &hits {
            if let Some(enemy) = enemies.iter_mut().find(|e| e.id() == hit.target) {
                enemy.take_hit(hit);
            }
        }
        hit_this_swing.extend(hits.iter().map(|hit| hit.target));
        self.hits_landed += hits.len() as i64;
        let freeze = values.effects().hit_stop_time();
        if freeze > 0.0
            && let Some(setup) = &self.setup
        {
            setup.hit_stop.clone().bind_mut().freeze(freeze);
        }
    }

    /// Drops the mount if its beast no longer exists.
    fn check_mount(&mut self) {
        if let Some(id) = self.mount
            && beast_by_id(id).is_none()
        {
            self.mount = None;
        }
    }

    /// A mount press (research R4): mounts the nearest idle beast in reach, climbs down beside the
    /// beast ridden now, or does nothing, by [`beast::mount_check`]. Heroes step in player order,
    /// and the first to mount makes the beast ridden, so player 1 wins a press on the same frame.
    fn press_mount(&mut self, values: &TuningValues) {
        let Some((player, half_width)) = self.setup.as_ref().map(|s| (s.player, s.half_width))
        else {
            return;
        };
        let position = self.base().get_position();
        let press = MountPress {
            feet: (position.x, position.y),
            free: matches!(self.mode, HeroMode::Free),
            mounted: self.mount.is_some(),
            // Only called during running play, after the freeze checks.
            running: true,
        };
        let beast_values = values.beast();
        let candidates = mount_candidates(&self.base().get_tree());
        match beast::mount_check(
            press,
            &candidates,
            beast_values.mount_reach(),
            beast_values.mount_depth_tolerance(),
        ) {
            MountCheck::Mount(id) => {
                let Some(mut ridden) = beast_by_id(id) else {
                    return;
                };
                if !ridden.bind_mut().take_rider(Rider::Player(player)) {
                    return;
                }
                self.mount = Some(id);
                self.knockback = None;
                let limits = self.ride_limits(values);
                let feet =
                    beast::saddle_feet(ridden.bind().feet(), beast_values.depth_offset(), limits);
                self.base_mut().set_position(Vector2::new(feet.0, feet.1));
            }
            MountCheck::Dismount => {
                if let Some(ridden) = self.mount.and_then(beast_by_id) {
                    let (x, y) = ridden.bind().feet();
                    let span = view::current_span(&self.base());
                    let landing = beast::dismount_x(x, beast_values.half_width(), half_width, span);
                    let depth = y.clamp(values.lane_top(), values.lane_bottom());
                    self.base_mut().set_position(Vector2::new(landing, depth));
                }
                self.dismount();
            }
            MountCheck::Nothing => {}
        }
    }

    /// Thrown off the beast ridden, if any, by a blow pushing `direction`: lands beside it, clear
    /// of its body (see [`beast::thrown_x`]), and leaves it idle.
    fn throw_off(&mut self, direction: f32) {
        let Some(ridden) = self.mount.and_then(beast_by_id) else {
            self.mount = None;
            return;
        };
        let values = self
            .setup
            .as_ref()
            .and_then(|setup| setup.tuning.bind().values());
        if let (Some(values), Some(half_width)) =
            (values, self.setup.as_ref().map(|s| s.half_width))
        {
            let (x, y) = ridden.bind().feet();
            let landing = beast::thrown_x(
                x,
                values.beast().half_width(),
                half_width,
                direction,
                view::current_span(&self.base()),
            );
            let depth = y.clamp(values.lane_top(), values.lane_bottom());
            self.base_mut().set_position(Vector2::new(landing, depth));
        }
        self.dismount();
    }

    /// Leaves the beast ridden, if any, idle where it stands.
    fn dismount(&mut self) {
        if let Some(mut ridden) = self.mount.take().and_then(beast_by_id) {
            ridden.bind_mut().throw_rider();
        }
    }

    /// Carries the beast ridden, if any, to just behind the hero's feet, facing and moving with the
    /// hero and showing its sweep (research R2).
    fn carry_beast(&mut self, values: &TuningValues) {
        let Some(id) = self.mount else {
            return;
        };
        let Some(mut ridden) = beast_by_id(id) else {
            self.mount = None;
            return;
        };
        let position = self.base().get_position();
        let feet = beast::beast_feet((position.x, position.y), values.beast().depth_offset());
        let sweep = match &self.mode {
            HeroMode::Attacking(swing) => match swing.kind {
                SwingKind::Tail => Some(SweepView {
                    phase: swing.timer.phase(),
                    progress: swing.timer.progress(),
                }),
                SwingKind::Weapon => None,
            },
            HeroMode::Free | HeroMode::HitStun(_) | HeroMode::Casting(_) | HeroMode::Dead => None,
        };
        ridden
            .bind_mut()
            .carry(feet, self.facing, self.velocity, sweep);
    }

    /// The box the hero's feet must stay in while riding: the whole beast on screen (research R8).
    fn ride_limits(&self, values: &TuningValues) -> Limits {
        let beast_values = values.beast();
        beast::ride_limits(
            view::current_span(&self.base()),
            beast_values.half_width(),
            values.lane_top(),
            values.lane_bottom(),
            beast_values.depth_offset(),
        )
    }

    /// The hero's tail sweep with `spec`, from the beast's feet; `None` before set-up.
    fn sweep(&self, spec: &AttackSpec, values: &TuningValues) -> Option<Sweep> {
        let position = self.base().get_position();
        Some(Sweep {
            team: Team::Players,
            origin: beast::beast_feet((position.x, position.y), values.beast().depth_offset()),
            spec: *spec,
            depth_tolerance: values.beast().tail_depth_tolerance(),
            by: Some(self.setup.as_ref()?.player),
        })
    }

    /// The hero as an attacker with `spec`, from its current position and facing.
    fn attacker(&self, spec: &AttackSpec, depth_tolerance: f32) -> Option<Attacker> {
        let position = self.base().get_position();
        Some(Attacker {
            team: Team::Players,
            origin: (position.x, position.y),
            facing: self.facing,
            half_width: self.setup.as_ref()?.half_width,
            spec: *spec,
            depth_tolerance,
            by: Some(self.setup.as_ref()?.player),
        })
    }

    /// The hurtbox in screen pixels, or `None` while there is no tuning.
    fn hurtbox_rect(&self) -> Option<combat::Rect> {
        let values = self.setup.as_ref()?.tuning.bind().values()?;
        let position = self.base().get_position();
        Some(combat::hurtbox(
            (position.x, position.y),
            values.hero().hurtbox_width(),
            values.hero().hurtbox_height(),
        ))
    }

    /// Every training dummy among the enemies.
    fn dummies(&self) -> Vec<Gd<TrainingDummy>> {
        FighterRef::in_team(&self.base().get_tree(), Team::Enemies)
            .into_iter()
            .filter_map(|fighter| match fighter {
                FighterRef::Dummy(dummy) => Some(dummy),
                FighterRef::Hero(_) | FighterRef::Enemy(_) | FighterRef::Boss(_) => None,
            })
            .collect()
    }

    /// Checks the player index, input actions, `Body` and the three autoloads, in that order, and
    /// returns a ready-to-print message for the first problem. Tuning values are not checked
    /// here: they are read when needed, so a later reload can still fix them.
    fn set_up(&self) -> Result<Setup, String> {
        let player = PlayerId::try_new(i64::from(self.player_index))
            .ok_or_else(|| format!("player_index must be 1 or 2, but is {}", self.player_index))?;
        let actions = PlayerActions::try_new(player)?;
        let half_width = self.body_half_width()?;
        let tuning = self
            .base()
            .try_get_node_as::<TuningStore>(TUNING_PATH)
            .ok_or_else(|| "the Tuning autoload is missing or is not a TuningStore".to_string())?;
        let hit_stop = self
            .base()
            .try_get_node_as::<HitStopTimer>(HIT_STOP_PATH)
            .ok_or_else(|| {
                "the HitStop autoload is missing or is not a HitStopTimer".to_string()
            })?;
        let run = self
            .base()
            .try_get_node_as::<RunTracker>(RUN_PATH)
            .ok_or_else(|| "the Run autoload is missing or is not a RunTracker".to_string())?;
        Ok(Setup {
            player,
            actions,
            half_width,
            tuning,
            hit_stop,
            run,
        })
    }

    /// Half the horizontal extent of the `Body` polygon, measured from the hero's origin.
    fn body_half_width(&self) -> Result<f32, String> {
        let body = self
            .base()
            .try_get_node_as::<Polygon2D>(BODY_PATH)
            .ok_or_else(|| format!("child `{BODY_PATH}` is missing or is not a Polygon2D"))?;
        let offset = body.get_position().x;
        let polygon = body.get_polygon();
        let (min, max) = polygon
            .as_slice()
            .iter()
            .map(|point| point.x + offset)
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), x| {
                (lo.min(x), hi.max(x))
            });
        let width = max - min;
        if width > 0.0 {
            Ok(width / 2.0)
        } else {
            Err(format!(
                "child `{BODY_PATH}` must have a polygon wider than 0, but its width is {width}"
            ))
        }
    }
}

/// Strikes `node` with `caster`'s spell if it is a spell target (an enemy, the training dummy,
/// the boss) whose feet are on `screen` and that can be struck now; anything else is left alone.
fn cast_spell_on(
    node: Gd<Node>,
    damage: f32,
    from_x: f32,
    caster: PlayerId,
    screen: &combat::Rect,
) {
    let node = match node.try_cast::<Enemy>() {
        Ok(enemy) => return strike(enemy, damage, from_x, caster, screen),
        Err(node) => node,
    };
    let node = match node.try_cast::<TrainingDummy>() {
        Ok(dummy) => return strike(dummy, damage, from_x, caster, screen),
        Err(node) => node,
    };
    if let Ok(boss) = node.try_cast::<Boss>() {
        strike(boss, damage, from_x, caster, screen);
    }
}

/// The spell on one target of class `T`: on screen and able to be struck, it takes the spell.
fn strike<T>(mut target: Gd<T>, damage: f32, from_x: f32, caster: PlayerId, screen: &combat::Rect)
where
    T: SpellTarget
        + Inherits<Node2D>
        + GodotClass
        + godot::obj::Bounds<Declarer = godot::obj::bounds::DeclUser>,
{
    let feet = target.clone().upcast::<Node2D>().get_position();
    if on_screen((feet.x, feet.y), screen) && target.bind().can_take_spell() {
        target.bind_mut().take_spell(damage, from_x, caster);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fighter::KnockbackSpec;

    #[test]
    fn a_cast_starts_from_walking_a_swing_or_a_stun_but_not_while_casting_or_fallen() {
        let swing = Swing::new(
            SwingKind::Weapon,
            AttackSpec {
                wind_up: 0.07,
                active: 0.09,
                recovery: 0.2,
                reach: 65.0,
                height: 55.0,
                damage: 9.0,
                knockback: KnockbackSpec {
                    distance: 50.0,
                    time: 0.15,
                },
            },
        );
        let cast = Cast {
            timer: Countdown::new(0.5),
            length: 0.5,
            charges: 2,
        };
        assert!(can_cast(&HeroMode::Free));
        assert!(can_cast(&HeroMode::Attacking(swing)));
        assert!(can_cast(&HeroMode::HitStun(Stun::new(
            0.2,
            -1.0,
            Facing::Right
        ))));
        assert!(!can_cast(&HeroMode::Casting(cast)));
        assert!(!can_cast(&HeroMode::Dead));
    }

    fn test_swing() -> Swing {
        Swing::new(
            SwingKind::Weapon,
            AttackSpec {
                wind_up: 0.1,
                active: 0.2,
                recovery: 0.4,
                reach: 65.0,
                height: 55.0,
                damage: 9.0,
                knockback: KnockbackSpec {
                    distance: 50.0,
                    time: 0.15,
                },
            },
        )
    }

    #[test]
    fn a_stun_reports_its_progress() {
        let mut stun = Stun::new(0.4, -1.0, Facing::Right);
        assert_eq!(stun.progress(), 0.0);
        stun.timer.tick(0.1);
        assert!((stun.progress() - 0.25).abs() < 1e-6);
        stun.timer.tick(0.3);
        assert_eq!(stun.progress(), 1.0);
        assert_eq!(Stun::new(0.0, 1.0, Facing::Right).progress(), 1.0);
    }

    #[test]
    fn a_blow_from_behind_pushes_the_hero_the_way_it_faces() {
        // Facing right, pushed left: struck from the front.
        assert!(!Stun::new(0.3, -1.0, Facing::Right).from_behind);
        // Facing right, pushed right: struck from behind.
        assert!(Stun::new(0.3, 1.0, Facing::Right).from_behind);
        assert!(!Stun::new(0.3, 1.0, Facing::Left).from_behind);
        assert!(Stun::new(0.3, -1.0, Facing::Left).from_behind);
    }

    #[test]
    fn every_mode_maps_to_its_drawn_state() {
        let cast = Cast {
            timer: Countdown::new(0.5),
            length: 0.5,
            charges: 1,
        };
        assert_eq!(hero_state(&HeroMode::Free), HeroState::Free);
        assert_eq!(
            hero_state(&HeroMode::Attacking(test_swing())),
            HeroState::Attacking
        );
        assert_eq!(
            hero_state(&HeroMode::HitStun(Stun::new(0.3, 1.0, Facing::Left))),
            HeroState::HitStun
        );
        assert_eq!(hero_state(&HeroMode::Casting(cast)), HeroState::Casting);
        assert_eq!(hero_state(&HeroMode::Dead), HeroState::Dead);
    }

    #[test]
    fn every_attack_phase_maps_to_its_drawn_phase() {
        assert_eq!(
            HeroAttackPhase::from(AttackPhase::WindUp),
            HeroAttackPhase::WindUp
        );
        assert_eq!(
            HeroAttackPhase::from(AttackPhase::Active),
            HeroAttackPhase::Active
        );
        assert_eq!(
            HeroAttackPhase::from(AttackPhase::Recovery),
            HeroAttackPhase::Recovery
        );
    }

    #[test]
    fn progress_follows_the_swing_the_stun_and_the_cast() {
        let mut swing = test_swing();
        swing.timer.advance(0.05);
        assert!((mode_progress(&HeroMode::Attacking(swing)) - 0.5).abs() < 1e-6);
        let mut stun = Stun::new(0.4, 1.0, Facing::Right);
        stun.timer.tick(0.3);
        assert!((mode_progress(&HeroMode::HitStun(stun)) - 0.75).abs() < 1e-6);
        let mut cast = Cast {
            timer: Countdown::new(0.5),
            length: 0.5,
            charges: 1,
        };
        cast.timer.tick(0.1);
        assert!((mode_progress(&HeroMode::Casting(cast)) - 0.2).abs() < 1e-6);
        assert_eq!(mode_progress(&HeroMode::Free), 0.0);
        assert_eq!(mode_progress(&HeroMode::Dead), 0.0);
    }

    // --- Co-op (M7, T031, T039). ---

    #[test]
    fn a_magic_press_survives_an_impact_freeze_but_not_a_cast_freeze() {
        assert!(
            keep_magic_press(false),
            "kept through an impact freeze or none"
        );
        assert!(
            !keep_magic_press(true),
            "dropped during another hero's cast"
        );
    }

    #[test]
    fn a_revived_hero_gets_the_share_of_its_health_and_at_least_one_point() {
        assert_eq!(revived_health(0.5, 100.0), 50.0);
        assert_eq!(revived_health(0.001, 100.0), 1.0);
        assert_eq!(revived_health(1.0, 100.0), 100.0);
    }

    // --- Riding a beast (M8). ---

    fn beast_values() -> BeastTuning {
        BeastTuning::for_tests(AttackTuning::for_tests((0.6, 0.15, 0.5), 140.0, 12.0))
    }

    fn axe() -> AttackTuning {
        AttackTuning::for_tests((0.08, 0.1, 0.18), 70.0, 10.0)
    }

    #[test]
    fn the_ridden_speeds_apply_only_while_mounted() {
        let own = Speeds {
            horizontal: 250.0,
            vertical: 150.0,
        };
        assert_eq!(walk_speeds(own, &beast_values(), false), own);
        let riding = walk_speeds(own, &beast_values(), true);
        assert_eq!((riding.horizontal, riding.vertical), (300.0, 150.0));
    }

    #[test]
    fn a_mounted_attack_is_a_tail_sweep_with_the_hero_riders_damage_and_timing() {
        let (kind, spec) = swing_for(true, &axe(), &beast_values());
        assert_eq!(kind, SwingKind::Tail);
        assert_eq!(spec.damage, 30.0);
        assert_eq!(spec.knockback.distance, 90.0);
        assert_eq!(
            (spec.wind_up, spec.active, spec.recovery),
            (0.15, 0.12, 0.25)
        );
        assert_eq!(spec.reach, 140.0);
    }

    #[test]
    fn a_swing_on_foot_stays_the_axe() {
        let (kind, spec) = swing_for(false, &axe(), &beast_values());
        assert_eq!(kind, SwingKind::Weapon);
        assert_eq!(spec.damage, 10.0);
        assert_eq!(spec.reach, 70.0);
    }

    #[test]
    fn an_attack_queued_in_a_sweeps_recovery_starts_another_sweep() {
        // A queued swing is started by the same rule as a fresh one, from the mount at that
        // moment: still mounted, so a sweep, never the axe.
        let mut sweep = Swing::new(SwingKind::Tail, swing_for(true, &axe(), &beast_values()).1);
        sweep.queued = true;
        let (next, _) = swing_for(true, &axe(), &beast_values());
        assert_eq!(next, SwingKind::Tail);
        assert_eq!(sweep.kind, SwingKind::Tail);
    }

    #[test]
    fn only_a_blow_that_lands_throws_a_rider_so_a_cast_keeps_the_beast() {
        assert!(blow_lands(false, false, false));
        assert!(!blow_lands(false, false, true), "casting: no blow lands");
        assert!(!blow_lands(false, true, false), "blinking after a blow");
        assert!(!blow_lands(true, false, false), "fallen");
    }
}
