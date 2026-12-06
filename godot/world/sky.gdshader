// The dusk sky behind the world: a ramp from near-black at the top to crimson at the horizon,
// with a low, swollen sun glowing through it. Drawn on its own canvas layer, so the world's dusk
// light and torches never touch it. Every value is set by look_applier.gd from the tuning data;
// the defaults below are neutral (black, no glow), so the tuning file is the only source.
shader_type canvas_item;

// The sky's colour at the top of the screen.
uniform vec4 zenith : source_color = vec4(0.0, 0.0, 0.0, 1.0);
// The sky's colour at the horizon line and below it.
uniform vec4 horizon : source_color = vec4(0.0, 0.0, 0.0, 1.0);
// Where the horizon is, as a fraction of the screen height from the top.
uniform float horizon_line = 0.5;
// The glow's colour, centre (fractions of the screen) and radius (fraction of the height).
uniform vec4 glow_color : source_color = vec4(0.0, 0.0, 0.0, 1.0);
uniform vec2 glow_centre = vec2(0.5, 0.5);
uniform float glow_radius = 0.1;
// How strongly the glow shows, from 0 (none) to 1.
uniform float glow_strength = 0.0;
// Screen width divided by height, so the glow is round rather than stretched.
uniform float aspect = 1.7777778;

// How far the sun's bright disc reaches (a fraction of the glow radius) and how wide its edge is.
const float DISC = 0.32;
const float DISC_EDGE = 0.06;
// How quickly the halo around the disc fades.
const float HALO_FALLOFF = 2.2;

void fragment() {
	// Darker for longer near the top: the square keeps most of the crimson near the horizon.
	float height = clamp(UV.y / horizon_line, 0.0, 1.0);
	vec3 sky = mix(zenith.rgb, horizon.rgb, height * height);
	vec2 offset = (UV - glow_centre) * vec2(aspect, 1.0);
	float distance_to_sun = length(offset) / glow_radius;
	float halo = exp(-distance_to_sun * distance_to_sun * HALO_FALLOFF);
	float disc = 1.0 - smoothstep(DISC, DISC + DISC_EDGE, distance_to_sun);
	float amount = clamp((0.75 * halo + disc) * glow_strength, 0.0, 1.0);
	COLOR = vec4(mix(sky, glow_color.rgb, amount), 1.0);
}
