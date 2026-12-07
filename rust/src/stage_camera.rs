//! The stage's camera: a `Camera2D` whose left edge only ever moves right (research R3).
//!
//! It has no process step of its own: the [`Stage`](crate::stage::Stage) moves it each physics
//! tick with [`StageCamera::follow`], so its rule is the pure [`camera_step`] and the order against
//! the fighters is fixed. It writes only `position`; the screen shake, a GDScript on the same
//! node, writes only `offset` (research R4). It is anchored top-left with Godot's own smoothing and
//! limits off, set in the editor, so its position is the view's unshaken left edge.

use godot::classes::{Camera2D, ICamera2D};
use godot::prelude::*;

/// One physics tick of the camera's left edge: from `x`, eased toward `target` at `rate` per
/// second, never moving left, never past `min(ceiling, max_x)`, never below 0. A ceiling or stage
/// end behind `x` (after an F5 that shortens the stage or moves an encounter back) holds it where
/// it is: the upper bound never falls below `x`.
pub fn camera_step(x: f32, target: f32, ceiling: f32, max_x: f32, rate: f32, delta: f32) -> f32 {
    let upper = x.max(ceiling.min(max_x));
    let eased = x + (target - x) * (1.0 - (-rate * delta).exp());
    eased.clamp(x, upper).max(0.0)
}

/// The camera that scrolls the stage. See the module documentation.
#[derive(GodotClass)]
#[class(base = Camera2D)]
pub struct StageCamera {
    base: Base<Camera2D>,
}

#[godot_api]
impl ICamera2D for StageCamera {
    // Only the constructor: no process step, so a GDScript on the node (the shake) overrides
    // nothing of it (research R4).
    fn init(base: Base<Camera2D>) -> Self {
        Self { base }
    }
}

#[godot_api]
impl StageCamera {
    /// The world x of the view's left edge, unshaken.
    #[func]
    pub fn view_left(&self) -> f32 {
        self.base().get_position().x
    }
}

impl StageCamera {
    /// Moves the camera one tick by [`camera_step`].
    pub fn follow(&mut self, target_x: f32, ceiling_x: f32, max_x: f32, rate: f32, delta: f32) {
        let mut position = self.base().get_position();
        position.x = camera_step(position.x, target_x, ceiling_x, max_x, rate, delta);
        self.base_mut().set_position(position);
    }

    /// Puts the camera's left edge at `x` (never below 0) at once: the start of a run and F10.
    pub fn place(&mut self, x: f32) {
        let mut position = self.base().get_position();
        position.x = x.max(0.0);
        self.base_mut().set_position(position);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Values deliberately different from the starting values in tuning.json, and a tick unlike
    // 60 fps.
    const RATE: f32 = 4.0;
    const TICK: f32 = 0.05;
    const MAX_X: f32 = 3000.0;

    #[test]
    fn a_target_to_the_left_holds_the_camera() {
        assert_eq!(camera_step(500.0, 100.0, 2000.0, MAX_X, RATE, TICK), 500.0);
        assert_eq!(camera_step(500.0, 499.0, 2000.0, MAX_X, RATE, TICK), 500.0);
    }

    #[test]
    fn it_eases_part_of_the_way_each_tick() {
        let x = camera_step(0.0, 1000.0, 2000.0, MAX_X, RATE, TICK);
        let expected = 1000.0 * (1.0 - (-RATE * TICK).exp());
        assert!((x - expected).abs() < 1e-3, "{x} vs {expected}");
        assert!(x > 0.0 && x < 1000.0);
        // Over many ticks it closes in on the target without passing it.
        let mut x = 0.0;
        for _ in 0..400 {
            x = camera_step(x, 1000.0, 2000.0, MAX_X, RATE, TICK);
            assert!(x <= 1000.0);
        }
        assert!((x - 1000.0).abs() < 0.5, "{x}");
    }

    #[test]
    fn it_stops_exactly_at_the_ceiling_never_past() {
        let mut x = 1400.0;
        for _ in 0..200 {
            x = camera_step(x, 5000.0, 1500.0, MAX_X, RATE, TICK);
            assert!(x <= 1500.0, "{x}");
        }
        assert_eq!(x, 1500.0);
    }

    #[test]
    fn it_never_passes_the_stage_end_or_goes_below_zero() {
        assert_eq!(
            camera_step(2990.0, 9000.0, 9000.0, MAX_X, 1000.0, 1.0),
            MAX_X
        );
        assert_eq!(camera_step(0.0, -500.0, 2000.0, MAX_X, RATE, TICK), 0.0);
    }

    #[test]
    fn with_no_living_player_it_holds() {
        // The stage passes the current x as the target when no player is alive.
        assert_eq!(camera_step(700.0, 700.0, 2000.0, MAX_X, RATE, TICK), 700.0);
    }

    #[test]
    fn a_ceiling_or_stage_end_behind_it_holds_it_without_panicking() {
        assert_eq!(
            camera_step(2500.0, 4000.0, 1000.0, MAX_X, RATE, TICK),
            2500.0
        );
        assert_eq!(
            camera_step(2500.0, 4000.0, 9000.0, 2000.0, RATE, TICK),
            2500.0
        );
    }
}
