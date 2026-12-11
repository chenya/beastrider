// A sprite's shape in one flat colour (M9a): the painted piece's alpha in its vertex colour
// (modulate), for the world-space rim copies of painted pieces, as the M5a rim does with flat
// polygons. Shaded, as the M5a rim at rest, so torches warm it.
shader_type canvas_item;

// The vertex colour before the texture is multiplied in.
varying vec4 flat_color;

void vertex() {
	flat_color = COLOR;
}

void fragment() {
	COLOR = vec4(flat_color.rgb, flat_color.a * texture(TEXTURE, UV).a);
}
