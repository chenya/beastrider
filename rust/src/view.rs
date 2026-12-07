//! The part of the world on screen, along the lane: the one rule every fighter obeys now that the
//! screen can move (research R1).
//!
//! [`ViewSpan`] is pure and unit-tested; [`current_span`] reads it from the viewport's current
//! `Camera2D`. The camera is anchored top-left and shakes through its `offset`, so its position is
//! the unshaken view. Ashen Stand's camera stands at 0, so there the span is `[0, screen width]`,
//! exactly the fixed screen every fighter used before.

use godot::classes::Node;

/// The world x range on screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewSpan {
    /// World x of the screen's left edge.
    pub left: f32,
    /// World x of the screen's right edge.
    pub right: f32,
}

impl ViewSpan {
    /// The span of a screen `width` wide whose left edge is at `left`.
    pub fn new(left: f32, width: f32) -> Self {
        Self {
            left,
            right: left + width,
        }
    }

    /// `x` kept so a body `half_width` either side of it stays on screen. If the body is wider than
    /// the screen, it is kept at the left edge.
    pub fn clamp_x(&self, x: f32, half_width: f32) -> f32 {
        let low = self.left + half_width;
        x.clamp(low, (self.right - half_width).max(low))
    }

    /// Whether a body `half_width` either side of `x` is wholly on screen (edges count).
    pub fn fully_inside(&self, x: f32, half_width: f32) -> bool {
        x - half_width >= self.left && x + half_width <= self.right
    }

    /// Whether something at `x` (a potion, a training dummy) is left behind: more than `margin`
    /// past the screen's left edge. In Ashen Stand nothing can be, since the screen starts at 0
    /// and the lane keeps everything on it.
    pub fn left_behind(&self, x: f32, margin: f32) -> bool {
        x < self.left - margin
    }
}

/// The span on screen now, from the viewport's current `Camera2D`; `[0, width]` with no camera.
pub fn current_span(node: &Node) -> ViewSpan {
    let width = node
        .get_viewport()
        .map_or(0.0, |viewport| viewport.get_visible_rect().size.x);
    let left = node
        .get_viewport()
        .and_then(|viewport| viewport.get_camera_2d())
        .map_or(0.0, |camera| camera.get_global_position().x);
    ViewSpan::new(left, width)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Values deliberately different from the screen and the starting values in tuning.json.
    const WIDTH: f32 = 1000.0;
    const HALF: f32 = 25.0;

    #[test]
    fn a_span_runs_from_its_left_edge_one_screen_wide() {
        let span = ViewSpan::new(300.0, WIDTH);
        assert_eq!(span.left, 300.0);
        assert_eq!(span.right, 1300.0);
    }

    #[test]
    fn a_span_at_zero_clamps_as_the_fixed_screen_did() {
        let span = ViewSpan::new(0.0, WIDTH);
        assert_eq!(span.clamp_x(-50.0, HALF), HALF);
        assert_eq!(span.clamp_x(990.0, HALF), WIDTH - HALF);
        assert_eq!(span.clamp_x(500.0, HALF), 500.0);
    }

    #[test]
    fn a_moved_span_holds_a_body_behind_its_left_edge() {
        let span = ViewSpan::new(2000.0, WIDTH);
        assert_eq!(span.clamp_x(1990.0, HALF), 2000.0 + HALF);
        assert_eq!(span.clamp_x(3100.0, HALF), 3000.0 - HALF);
        assert_eq!(span.clamp_x(2500.0, HALF), 2500.0);
    }

    #[test]
    fn a_body_wider_than_the_screen_is_kept_at_the_left_edge() {
        let span = ViewSpan::new(100.0, 40.0);
        assert_eq!(span.clamp_x(500.0, HALF), 100.0 + HALF);
    }

    #[test]
    fn an_entering_body_is_inside_only_once_wholly_on_screen() {
        let span = ViewSpan::new(2000.0, WIDTH);
        assert!(
            !span.fully_inside(2000.0 - HALF, HALF),
            "just beyond the left edge"
        );
        assert!(!span.fully_inside(2000.0 + HALF - 1.0, HALF), "partly in");
        assert!(
            span.fully_inside(2000.0 + HALF, HALF),
            "touching the edge counts"
        );
        assert!(span.fully_inside(3000.0 - HALF, HALF));
        assert!(
            !span.fully_inside(3000.0 + HALF, HALF),
            "just beyond the right edge"
        );
    }

    #[test]
    fn things_more_than_the_margin_past_the_left_edge_are_left_behind() {
        // Potions and training dummies share this rule (T017).
        let span = ViewSpan::new(2000.0, WIDTH);
        assert!(span.left_behind(2000.0 - 50.0 - 1.0, 50.0));
        assert!(!span.left_behind(2000.0 - 50.0 + 1.0, 50.0));
        assert!(
            !span.left_behind(2000.0 - 50.0, 50.0),
            "exactly at the margin stays"
        );
        assert!(!span.left_behind(2500.0, 50.0));
        assert!(
            span.left_behind(1999.0, 0.0),
            "a margin of 0 removes at the edge"
        );
    }

    #[test]
    fn nothing_on_ashen_stands_screen_is_ever_left_behind() {
        let span = ViewSpan::new(0.0, WIDTH);
        for x in [0.0, 12.0, 500.0, WIDTH] {
            assert!(!span.left_behind(x, 50.0), "{x}");
        }
    }
}
