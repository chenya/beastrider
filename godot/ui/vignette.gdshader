// A soft vignette: the screen darkens toward its edges and darkest in the corners. Drawn over
// the world and under the HUD; unshaded so nothing lights it. Strength and softness come from
// the tuning data through look_applier.gd; the defaults below are neutral (no vignette).
shader_type canvas_item;
render_mode unshaded;

// How dark the corners get, from 0 (no vignette) to 1 (black).
uniform float strength = 0.0;
// How gradually the darkening starts, from 0 (only the very corners) to 1 (from the centre).
uniform float softness = 0.5;

// The distance from the centre to a corner in UV units, so `reach` is 1 in each corner.
const float CORNER = 0.70710678;

void fragment() {
	// Measured in UV, so the shape follows the screen: the long edges darken less than the corners.
	float reach = length(UV - vec2(0.5)) / CORNER;
	float darkness = smoothstep(1.0 - softness, 1.0, reach) * strength;
	COLOR = vec4(0.0, 0.0, 0.0, darkness);
}
