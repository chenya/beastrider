//! The beast (M8): one original creature that a grunt rides into the stage and the heroes can
//! steal. It is in neither team's group, so no attack, spell or potion rule can reach it, and it
//! has no health: "nothing can hurt it" is true by construction (research R1).
//!
//! The beast never moves itself. Its rider keeps its own place in the tree, holds the beast's id
//! beside its mode, and each tick carries the beast to just behind its own feet (research R2). The
//! rules a rider needs (mounting, dismounting, the limits while riding, the tail sweep's values) are
//! pure functions here, tested without the engine.

use godot::classes::{INode2D, Node2D};
use godot::prelude::*;

use crate::combat::{self, Facing};
use crate::fighter::{AttackPhase, AttackSpec, KnockbackSpec, Team};
use crate::hit_stop::HitStopTimer;
use crate::movement::Limits;
use crate::player::PlayerId;
use crate::run::RunTracker;
use crate::training_dummy::to_rect2;
use crate::tuning::BeastTuning;
use crate::tuning_store::TuningStore;
use crate::view::{self, ViewSpan};

/// The group every beast joins, so riders and the debug tools can find them.
pub const BEASTS_GROUP: &str = "beasts";

/// Godot path of the tuning autoload.
const TUNING_PATH: &str = "/root/Tuning";
/// Godot path of the impact-freeze autoload.
const HIT_STOP_PATH: &str = "/root/HitStop";
/// Godot path of the run autoload.
const RUN_PATH: &str = "/root/Run";

/// Who rides a beast. Every use is an exhaustive `match`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rider {
    /// A grunt, by its instance id.
    Enemy(InstanceId),
    /// A player's hero.
    Player(PlayerId),
}

/// Whether a beast carries a rider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BeastState {
    /// No rider: it stands where it was left.
    Idle,
    /// Carrying this rider.
    Ridden(Rider),
}

/// A beast's seat: who rides it, and whether an enemy has been thrown from it. Pure, so the "one
/// rider" and "no enemy remounts" rules are tested without the engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Saddle {
    state: BeastState,
    enemy_thrown: bool,
}

impl Saddle {
    /// An empty saddle.
    pub fn new() -> Self {
        Self {
            state: BeastState::Idle,
            enemy_thrown: false,
        }
    }

    /// Who rides, if anyone.
    pub fn state(&self) -> BeastState {
        self.state
    }

    /// Whether an enemy rider has come off; then no enemy is ever given the beast again.
    pub fn enemy_thrown(&self) -> bool {
        self.enemy_thrown
    }

    /// Seats `rider` if the saddle is empty and, for an enemy, no enemy has been thrown from it.
    /// Returns whether it did: a beast never carries two riders (FR-010).
    pub fn take_rider(&mut self, rider: Rider) -> bool {
        let allowed = match (self.state, rider) {
            (BeastState::Ridden(_), _) => false,
            (BeastState::Idle, Rider::Enemy(_)) => !self.enemy_thrown,
            (BeastState::Idle, Rider::Player(_)) => true,
        };
        if allowed {
            self.state = BeastState::Ridden(rider);
        }
        allowed
    }

    /// Empties the saddle; an enemy rider coming off marks the beast as never to be given to an
    /// enemy again (FR-004).
    pub fn throw_rider(&mut self) {
        if let BeastState::Ridden(Rider::Enemy(_)) = self.state {
            self.enemy_thrown = true;
        }
        self.state = BeastState::Idle;
    }
}

impl Default for Saddle {
    fn default() -> Self {
        Self::new()
    }
}

/// What a hero's mount press does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MountCheck<T> {
    /// Climb on this beast.
    Mount(T),
    /// Climb down beside the beast ridden now.
    Dismount,
    /// Nothing: not free, frozen, or no idle beast in reach.
    Nothing,
}

/// A beast a hero might mount, as the mount rule sees it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MountCandidate<T> {
    /// Which beast.
    pub id: T,
    /// Its feet.
    pub feet: (f32, f32),
    /// Whether it has no rider.
    pub idle: bool,
}

/// The hero side of a mount press.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MountPress {
    /// The hero's feet.
    pub feet: (f32, f32),
    /// Whether the hero is walking or standing (not attacking, stunned, casting or fallen).
    pub free: bool,
    /// Whether the hero rides a beast now.
    pub mounted: bool,
    /// Whether play runs: no end screen, no impact freeze, no cast freeze.
    pub running: bool,
}

/// The one mount rule (research R4): a free, unmounted hero in running play mounts the nearest
/// idle beast within `reach` left-right and `depth_tolerance` in depth (clarified); a free mounted
/// hero dismounts; anything else does nothing.
pub fn mount_check<T: Copy>(
    press: MountPress,
    beasts: &[MountCandidate<T>],
    reach: f32,
    depth_tolerance: f32,
) -> MountCheck<T> {
    if !press.free || !press.running {
        return MountCheck::Nothing;
    }
    if press.mounted {
        return MountCheck::Dismount;
    }
    beasts
        .iter()
        .filter(|beast| beast.idle)
        .map(|beast| {
            let dx = (beast.feet.0 - press.feet.0).abs();
            let dy = (beast.feet.1 - press.feet.1).abs();
            (beast.id, dx, dy)
        })
        .filter(|&(_, dx, dy)| dx <= reach && dy <= depth_tolerance)
        .min_by(|a, b| a.1.hypot(a.2).total_cmp(&b.1.hypot(b.2)))
        .map_or(MountCheck::Nothing, |(id, _, _)| MountCheck::Mount(id))
}

/// Where a dismounting hero lands: beside the beast on the side with more room on screen, kept on
/// screen by its own half-width (FR-008).
pub fn dismount_x(
    beast_x: f32,
    beast_half_width: f32,
    hero_half_width: f32,
    span: ViewSpan,
) -> f32 {
    let room_right = span.right - (beast_x + beast_half_width);
    let room_left = (beast_x - beast_half_width) - span.left;
    let side = if room_right >= room_left { 1.0 } else { -1.0 };
    let x = beast_x + side * (beast_half_width + hero_half_width);
    span.clamp_x(x, hero_half_width)
}

/// Where a rider thrown off by a blow lands (FR-004, FR-009): beside the beast, clear of its body,
/// on the side the blow pushes it (`direction`, −1 or 1), or on the other side if that would be
/// off screen; kept on screen by its own half-width. The blow's slide then starts from there.
pub fn thrown_x(
    beast_x: f32,
    beast_half_width: f32,
    rider_half_width: f32,
    direction: f32,
    span: ViewSpan,
) -> f32 {
    let side = if direction < 0.0 { -1.0 } else { 1.0 };
    let clear = beast_half_width + rider_half_width;
    let pushed = beast_x + side * clear;
    let x = if span.fully_inside(pushed, rider_half_width) {
        pushed
    } else {
        beast_x - side * clear
    };
    span.clamp_x(x, rider_half_width)
}

/// The box a mounted rider's feet must stay inside (research R8): the whole beast on screen (its
/// half-width each side instead of the rider's), and the beast's feet, `depth_offset` behind the
/// rider's, inside the lane.
pub fn ride_limits(
    span: ViewSpan,
    beast_half_width: f32,
    lane_top: f32,
    lane_bottom: f32,
    depth_offset: f32,
) -> Limits {
    let min_x = span.left + beast_half_width;
    let min_y = (lane_top + depth_offset).min(lane_bottom);
    Limits {
        min_x,
        max_x: (span.right - beast_half_width).max(min_x),
        min_y,
        max_y: lane_bottom,
    }
}

/// Where the beast's feet go for a rider whose feet are at `rider_feet`: `depth_offset` behind, so
/// Y-sort draws the rider on top.
pub fn beast_feet(rider_feet: (f32, f32), depth_offset: f32) -> (f32, f32) {
    (rider_feet.0, rider_feet.1 - depth_offset)
}

/// Where a rider's feet go on mounting the beast at `beast_feet`, kept inside `limits`.
pub fn saddle_feet(beast_feet: (f32, f32), depth_offset: f32, limits: Limits) -> (f32, f32) {
    (
        beast_feet.0.clamp(limits.min_x, limits.max_x),
        (beast_feet.1 + depth_offset).clamp(limits.min_y, limits.max_y),
    )
}

/// The tail sweep's values for a rider of `team` (research R3): the tail's reach and height for
/// both; the tail's own timing, damage and knockback when a grunt rides, `tail_by_hero`'s when a
/// hero rides (clarified; the hero's own timing from the T021 playtest).
pub fn tail_spec(beast: &BeastTuning, team: Team) -> AttackSpec {
    let spec = AttackSpec::from_tuning(&beast.tail());
    match team {
        Team::Enemies => spec,
        Team::Players => {
            let by_hero = beast.tail_by_hero();
            AttackSpec {
                wind_up: by_hero.wind_up_time(),
                active: by_hero.active_time(),
                recovery: by_hero.recovery_time(),
                damage: by_hero.damage(),
                knockback: KnockbackSpec {
                    distance: by_hero.knockback_distance(),
                    time: by_hero.knockback_time(),
                },
                ..spec
            }
        }
    }
}

/// Whether an idle beast is left behind for good: wholly more than `margin` past the screen's
/// left edge (FR-011). A ridden beast never is.
pub fn left_behind(idle: bool, x: f32, half_width: f32, margin: f32, span: ViewSpan) -> bool {
    idle && span.left_behind(x + half_width, margin)
}

/// The rider's sweep as the beast's drawing reads it: the phase and the progress through it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SweepView {
    /// Which part of the sweep.
    pub phase: AttackPhase,
    /// 0 to 1 through that part.
    pub progress: f32,
}

/// The beast, origin at its feet so Y-sort draws it by depth. Placed by the wave director (with a
/// grunt rider, or idle for Shift+F3). Never give its root node a script: a GDScript `_ready` would
/// replace this class's `ready()`.
#[derive(GodotClass)]
#[class(base = Node2D)]
pub struct Beast {
    /// The autoloads it reads every tick; `None` until `ready()` finds them, and for good if not.
    links: Option<Links>,
    /// Who rides it.
    saddle: Saddle,
    /// The way it faces: its rider's.
    facing: Facing,
    /// Its rider's last move, px/s; zero while idle. For drawing.
    velocity: Vector2,
    /// Its rider's sweep, if one is under way. For drawing.
    sweep: Option<SweepView>,
    base: Base<Node2D>,
}

/// The autoloads a beast reads every tick, found once in `ready()`.
struct Links {
    tuning: Gd<TuningStore>,
    hit_stop: Gd<HitStopTimer>,
    run: Gd<RunTracker>,
}

#[godot_api]
impl INode2D for Beast {
    fn init(base: Base<Node2D>) -> Self {
        Self {
            links: None,
            saddle: Saddle::new(),
            facing: Facing::Right,
            velocity: Vector2::ZERO,
            sweep: None,
            base,
        }
    }

    fn ready(&mut self) {
        self.base_mut().add_to_group(BEASTS_GROUP);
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
                    "Beast: the Tuning, HitStop or Run autoload is missing or has the wrong type"
                );
            }
        }
    }

    fn physics_process(&mut self, _delta: f64) {
        let Some(links) = &self.links else {
            return;
        };
        if links.hit_stop.bind().is_frozen() || links.run.bind().is_cast_frozen() {
            return;
        }
        let Some(values) = links.tuning.bind().values() else {
            return;
        };
        match self.saddle.state() {
            BeastState::Idle => {
                self.velocity = Vector2::ZERO;
                self.sweep = None;
                let beast = values.beast();
                let x = self.base().get_position().x;
                let span = view::current_span(&self.base());
                if left_behind(true, x, beast.half_width(), beast.despawn_margin(), span) {
                    self.base_mut().queue_free();
                }
            }
            // A rider freed without coming off (it cannot happen through the rules, which throw
            // the rider on death) leaves the beast idle rather than ridden by nobody.
            BeastState::Ridden(Rider::Enemy(id)) => {
                if Gd::<Node>::try_from_instance_id(id).is_err() {
                    self.saddle.throw_rider();
                }
            }
            BeastState::Ridden(Rider::Player(_)) => {}
        }
    }
}

#[godot_api]
impl Beast {
    /// Whether it has no rider.
    #[func]
    pub fn is_idle(&self) -> bool {
        self.saddle.state() == BeastState::Idle
    }

    /// The riding player's index; 0 when idle or ridden by an enemy.
    #[func]
    pub fn rider_player(&self) -> i64 {
        match self.saddle.state() {
            BeastState::Ridden(Rider::Player(player)) => player.index(),
            BeastState::Ridden(Rider::Enemy(_)) | BeastState::Idle => 0,
        }
    }

    /// Whether a grunt rides it.
    #[func]
    pub fn is_enemy_ridden(&self) -> bool {
        matches!(self.saddle.state(), BeastState::Ridden(Rider::Enemy(_)))
    }

    /// Whether an enemy rider has come off it (then no enemy is given it again).
    #[func]
    pub fn enemy_thrown(&self) -> bool {
        self.saddle.enemy_thrown()
    }

    /// −1 facing left, 1 facing right.
    #[func]
    pub fn facing_x(&self) -> f32 {
        self.facing.sign()
    }

    /// Its last move, px/s; zero while idle.
    #[func]
    pub fn velocity(&self) -> Vector2 {
        self.velocity
    }

    /// The rider's sweep: −1 none, 0 wind-up, 1 active, 2 recovery.
    #[func]
    pub fn sweep_phase(&self) -> i64 {
        match self.sweep.map(|sweep| sweep.phase) {
            None => -1,
            Some(AttackPhase::WindUp) => 0,
            Some(AttackPhase::Active) => 1,
            Some(AttackPhase::Recovery) => 2,
        }
    }

    /// 0 to 1 through the current sweep phase; 0 with no sweep.
    #[func]
    pub fn sweep_progress(&self) -> f32 {
        self.sweep.map_or(0.0, |sweep| sweep.progress)
    }

    /// Its body outline (`beast.body_width` × `body_height` over its feet), for F2 and its drawing.
    /// Not a hurtbox: nothing can hit it. Empty before tuning.
    #[func]
    pub fn body_rect(&self) -> Rect2 {
        let Some(beast) = self.tuning() else {
            return Rect2::default();
        };
        let position = self.base().get_position();
        to_rect2(&combat::hurtbox(
            (position.x, position.y),
            beast.body_width(),
            beast.body_height(),
        ))
    }

    /// Its tuned size (`beast.body_width` by `body_height`), which its silhouette is scaled to;
    /// `Vector2.ZERO` before tuning.
    #[func]
    pub fn body_size(&self) -> Vector2 {
        self.tuning().map_or(Vector2::ZERO, |beast| {
            Vector2::new(beast.body_width(), beast.body_height())
        })
    }

    /// The bob's depth in pixels, for its drawing; 0 before tuning.
    #[func]
    pub fn bob_amount(&self) -> f32 {
        self.tuning().map_or(0.0, |beast| beast.bob_amount())
    }
}

impl Beast {
    /// Seats `rider` if it may ride (see [`Saddle::take_rider`]).
    pub fn take_rider(&mut self, rider: Rider) -> bool {
        self.saddle.take_rider(rider)
    }

    /// Empties the saddle; the beast stands where it is.
    pub fn throw_rider(&mut self) {
        self.saddle.throw_rider();
        self.velocity = Vector2::ZERO;
        self.sweep = None;
    }

    /// Moves the beast under its rider: its feet to `feet`, facing and moving as the rider does,
    /// showing the rider's sweep.
    pub fn carry(
        &mut self,
        feet: (f32, f32),
        facing: Facing,
        velocity: Vector2,
        sweep: Option<SweepView>,
    ) {
        self.base_mut().set_position(Vector2::new(feet.0, feet.1));
        self.facing = facing;
        self.velocity = velocity;
        self.sweep = sweep;
    }

    /// Its feet.
    pub fn feet(&self) -> (f32, f32) {
        let position = self.base().get_position();
        (position.x, position.y)
    }

    /// The beast's tuning, or `None` before it has any.
    fn tuning(&self) -> Option<BeastTuning> {
        let values = self.links.as_ref()?.tuning.bind().values()?;
        Some(values.beast())
    }
}

/// The beast with instance id `id`, if it still exists.
pub fn beast_by_id(id: InstanceId) -> Option<Gd<Beast>> {
    Gd::<Beast>::try_from_instance_id(id).ok()
}

/// Every idle-or-ridden beast in the scene as the mount rule sees it.
pub fn mount_candidates(tree: &Gd<godot::classes::SceneTree>) -> Vec<MountCandidate<InstanceId>> {
    tree.clone()
        .get_nodes_in_group(BEASTS_GROUP)
        .iter_shared()
        .filter_map(|node| node.try_cast::<Beast>().ok())
        .filter(|beast| !beast.is_queued_for_deletion())
        .map(|beast| {
            let bound = beast.bind();
            MountCandidate {
                id: beast.instance_id(),
                feet: bound.feet(),
                idle: bound.is_idle(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tuning::AttackTuning;

    fn enemy(n: u64) -> Rider {
        Rider::Enemy(InstanceId::from_i64(n as i64))
    }

    #[test]
    fn a_beast_given_a_grunt_is_ridden_by_it() {
        let mut saddle = Saddle::new();
        assert!(saddle.take_rider(enemy(7)));
        assert_eq!(saddle.state(), BeastState::Ridden(enemy(7)));
    }

    #[test]
    fn a_ridden_beast_takes_no_second_rider() {
        let mut saddle = Saddle::new();
        assert!(saddle.take_rider(Rider::Player(PlayerId::ONE)));
        assert!(!saddle.take_rider(Rider::Player(PlayerId::TWO)));
        assert!(!saddle.take_rider(enemy(3)));
        assert_eq!(
            saddle.state(),
            BeastState::Ridden(Rider::Player(PlayerId::ONE))
        );
    }

    #[test]
    fn throwing_an_enemy_marks_the_beast_but_a_player_does_not() {
        let mut saddle = Saddle::new();
        assert!(saddle.take_rider(Rider::Player(PlayerId::TWO)));
        saddle.throw_rider();
        assert_eq!(saddle.state(), BeastState::Idle);
        assert!(!saddle.enemy_thrown());
        assert!(saddle.take_rider(enemy(1)));
        saddle.throw_rider();
        assert_eq!(saddle.state(), BeastState::Idle);
        assert!(saddle.enemy_thrown());
    }

    #[test]
    fn no_enemy_rides_a_beast_an_enemy_was_thrown_from_but_a_player_still_can() {
        let mut saddle = Saddle::new();
        assert!(saddle.take_rider(enemy(1)));
        saddle.throw_rider();
        assert!(!saddle.take_rider(enemy(2)));
        assert_eq!(saddle.state(), BeastState::Idle);
        assert!(saddle.take_rider(Rider::Player(PlayerId::ONE)));
    }

    #[test]
    fn an_idle_beast_wholly_past_the_margin_is_left_behind_and_a_ridden_one_never() {
        let span = ViewSpan::new(1000.0, 1280.0);
        // Half-width 100, margin 50: its right edge must be left of 950.
        assert!(left_behind(true, 849.0, 100.0, 50.0, span));
        assert!(!left_behind(true, 851.0, 100.0, 50.0, span));
        assert!(!left_behind(false, 0.0, 100.0, 50.0, span));
    }

    fn press(feet: (f32, f32)) -> MountPress {
        MountPress {
            feet,
            free: true,
            mounted: false,
            running: true,
        }
    }

    fn candidate(id: u32, feet: (f32, f32), idle: bool) -> MountCandidate<u32> {
        MountCandidate { id, feet, idle }
    }

    #[test]
    fn a_free_hero_in_reach_and_depth_mounts_the_nearest_idle_beast() {
        let beasts = [
            candidate(1, (300.0, 500.0), true),
            candidate(2, (180.0, 505.0), true),
        ];
        assert_eq!(
            mount_check(press((200.0, 500.0)), &beasts, 110.0, 25.0),
            MountCheck::Mount(2)
        );
        // At the very edge of reach and depth.
        let edge = [candidate(5, (310.0, 525.0), true)];
        assert_eq!(
            mount_check(press((200.0, 500.0)), &edge, 110.0, 25.0),
            MountCheck::Mount(5)
        );
    }

    #[test]
    fn out_of_reach_or_depth_or_ridden_beasts_give_nothing() {
        let far = [candidate(1, (311.0, 500.0), true)];
        assert_eq!(
            mount_check(press((200.0, 500.0)), &far, 110.0, 25.0),
            MountCheck::Nothing
        );
        let deep = [candidate(1, (200.0, 526.0), true)];
        assert_eq!(
            mount_check(press((200.0, 500.0)), &deep, 110.0, 25.0),
            MountCheck::Nothing
        );
        let ridden = [candidate(1, (200.0, 500.0), false)];
        assert_eq!(
            mount_check(press((200.0, 500.0)), &ridden, 110.0, 25.0),
            MountCheck::Nothing
        );
        assert_eq!(
            mount_check::<u32>(press((200.0, 500.0)), &[], 110.0, 25.0),
            MountCheck::Nothing
        );
    }

    #[test]
    fn a_busy_or_frozen_hero_does_nothing_and_a_mounted_one_dismounts() {
        let beasts = [candidate(1, (200.0, 500.0), true)];
        let busy = MountPress {
            free: false,
            ..press((200.0, 500.0))
        };
        assert_eq!(mount_check(busy, &beasts, 110.0, 25.0), MountCheck::Nothing);
        let frozen = MountPress {
            running: false,
            ..press((200.0, 500.0))
        };
        assert_eq!(
            mount_check(frozen, &beasts, 110.0, 25.0),
            MountCheck::Nothing
        );
        let riding = MountPress {
            mounted: true,
            ..press((200.0, 500.0))
        };
        assert_eq!(
            mount_check(riding, &beasts, 110.0, 25.0),
            MountCheck::Dismount
        );
        let riding_busy = MountPress {
            mounted: true,
            free: false,
            ..press((200.0, 500.0))
        };
        assert_eq!(
            mount_check(riding_busy, &beasts, 110.0, 25.0),
            MountCheck::Nothing
        );
    }

    #[test]
    fn a_dismount_lands_beside_the_beast_on_the_roomier_side_and_on_screen() {
        let span = ViewSpan::new(0.0, 1280.0);
        // More room on the right.
        assert_eq!(dismount_x(300.0, 100.0, 24.0, span), 424.0);
        // More room on the left.
        assert_eq!(dismount_x(1000.0, 100.0, 24.0, span), 876.0);
        // Against the right edge: lands left, on screen.
        let x = dismount_x(1180.0, 100.0, 24.0, span);
        assert!(span.fully_inside(x, 24.0) && x < 1180.0, "{x}");
        // A screen barely wider than the beast: still on screen.
        let narrow = ViewSpan::new(0.0, 210.0);
        let x = dismount_x(105.0, 100.0, 24.0, narrow);
        assert!(narrow.fully_inside(x, 24.0), "{x}");
    }

    #[test]
    fn a_thrown_rider_lands_beside_the_beast_on_the_pushed_side_and_on_screen() {
        let span = ViewSpan::new(0.0, 1280.0);
        assert_eq!(thrown_x(600.0, 100.0, 24.0, 1.0, span), 724.0);
        assert_eq!(thrown_x(600.0, 100.0, 24.0, -1.0, span), 476.0);
        // Pushed towards the right edge with no room there: lands on the other side.
        assert_eq!(thrown_x(1180.0, 100.0, 24.0, 1.0, span), 1056.0);
        // And towards the left edge.
        assert_eq!(thrown_x(100.0, 100.0, 24.0, -1.0, span), 224.0);
    }

    #[test]
    fn a_rider_is_held_by_the_beasts_half_width_and_its_feet_in_the_lane() {
        let span = ViewSpan::new(500.0, 1280.0);
        let limits = ride_limits(span, 100.0, 430.0, 700.0, 2.0);
        assert_eq!(limits.min_x, 600.0);
        assert_eq!(limits.max_x, 1680.0);
        assert_eq!(limits.min_y, 432.0);
        assert_eq!(limits.max_y, 700.0);
        // The beast behind the rider stays inside the lane at both edges.
        assert_eq!(beast_feet((600.0, limits.min_y), 2.0).1, 430.0);
        assert_eq!(beast_feet((600.0, limits.max_y), 2.0).1, 698.0);
    }

    #[test]
    fn mounting_snaps_the_rider_onto_the_beast_inside_the_limits() {
        let span = ViewSpan::new(0.0, 1280.0);
        let limits = ride_limits(span, 100.0, 430.0, 700.0, 2.0);
        assert_eq!(saddle_feet((640.0, 500.0), 2.0, limits), (640.0, 502.0));
        // A beast at the lane's near edge and half off the left edge: pulled inside.
        assert_eq!(saddle_feet((40.0, 700.0), 2.0, limits), (100.0, 700.0));
    }

    #[test]
    fn the_tail_hits_with_the_riders_own_timing_and_damage_set() {
        let tail = AttackTuning::for_tests((0.6, 0.15, 0.5), 140.0, 12.0);
        let beast = BeastTuning::for_tests(tail);
        let grunt = tail_spec(&beast, Team::Enemies);
        let hero = tail_spec(&beast, Team::Players);
        assert_eq!(grunt.damage, 12.0);
        assert_eq!(grunt.knockback.distance, 40.0);
        assert_eq!(hero.damage, 30.0);
        assert_eq!(hero.knockback.distance, 90.0);
        assert_eq!(hero.knockback.time, 0.25);
        assert_eq!(
            (grunt.wind_up, grunt.active, grunt.recovery),
            (0.6, 0.15, 0.5)
        );
        assert_eq!(
            (hero.wind_up, hero.active, hero.recovery),
            (0.15, 0.12, 0.25)
        );
        for spec in [grunt, hero] {
            assert_eq!(spec.reach, 140.0);
        }
    }
}
