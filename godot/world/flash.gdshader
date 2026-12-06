// Blends a fighter's shape towards bone by `flash_amount`, for the flash when a blow lands.
// Unshaded, so neither the dusk ambient nor the torches dim it: the flash reaches full
// brightness however dark the scene (M5a research R2). A shader rather than a colour change, so it
// keeps working when the shapes become art.
shader_type canvas_item;
render_mode unshaded;

uniform float flash_amount : hint_range(0.0, 1.0) = 0.0;
// The palette's bone: the flash's colour at its peak.
uniform vec4 flash_color : source_color = vec4(0.94, 0.9, 0.82, 1.0);

void fragment() {
	COLOR.rgb = mix(COLOR.rgb, flash_color.rgb, flash_amount);
}
