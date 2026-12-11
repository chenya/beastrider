// A painted cutout piece (M9a): the painting as it is, its masked areas tinted toward a player's
// colour, and the hit flash on top.
//
// Unshaded, as the flash: the painting carries its own dusk light, and the flash must reach full
// brightness however dark the scene (M5a research R2). The mask is the one value that differs
// per piece, so it is a material uniform and each piece has one material, shared by every hero;
// the flash and the tint differ per hero, so they are instance uniforms, set on each piece by
// HeroLook (a canvas item's instance uniforms work in the Compatibility renderer; samplers
// cannot be instance uniforms, hence the material for the mask).
shader_type canvas_item;
render_mode unshaded;

// The piece's tint mask, the piece's size: 1 on cloth, fur trim and painted rim light.
uniform sampler2D mask : hint_default_black, filter_linear;
// The palette's bone: the flash's colour at its peak (as flash.gdshader).
uniform vec4 flash_color : source_color = vec4(0.94, 0.9, 0.82, 1.0);

// How far toward bone, for the flash when a blow lands.
instance uniform float flash_amount : hint_range(0.0, 1.0) = 0.0;
// The player's tint; its own brightness does not matter, only its hue and saturation.
instance uniform vec4 tint_color : source_color = vec4(1.0, 1.0, 1.0, 1.0);
// How far the masked areas move to the tint; 0 leaves the painting as painted.
instance uniform float tint_strength : hint_range(0.0, 1.0) = 0.0;

// Relative luminance weights (Rec. 601), enough to keep light and shade.
const vec3 LUMA = vec3(0.299, 0.587, 0.114);

void fragment() {
	// COLOR is the texture times the vertex colour, so modulate (the blink, a fallen hero's fade,
	// a black fill) still works.
	vec3 painted = COLOR.rgb;
	// The tint at the painted pixel's own brightness, so the painted light and shade survive.
	float brightness = dot(painted, LUMA);
	float tint_brightness = max(dot(tint_color.rgb, LUMA), 0.001);
	vec3 tinted = clamp(tint_color.rgb * (brightness / tint_brightness), 0.0, 1.0);
	float amount = texture(mask, UV).r * tint_strength;
	vec3 coloured = mix(painted, tinted, amount);
	COLOR.rgb = mix(coloured, flash_color.rgb, flash_amount);
}
