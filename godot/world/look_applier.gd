extends Node
## Applies the scene-wide look from the tuning data: the sky and its glow, the landform tones, the
## dusk ambient light and the vignette.
##
## Presentation only: it reads the [code]look[/code] values from the [code]Tuning[/code] autoload
## when ready and again on every successful reload, so F5 retunes the mood live. Fighters, torches
## and potions read their own look values each frame instead, so new ones need nothing from here.

## The full-screen sky rectangle, drawn with [code]sky.gdshader[/code].
@export var sky: ColorRect
## The farthest landform layer.
@export var landform_far: Polygon2D
## The middle landform layer.
@export var landform_middle: Polygon2D
## The nearest landform layer.
@export var landform_near: Polygon2D
## The dusk light the world layer is multiplied by.
@export var ambient: CanvasModulate
## The full-screen vignette rectangle, drawn with [code]vignette.gdshader[/code].
@export var vignette: ColorRect
## The stage's far landmarks, tinted with the far landform's tone; empty in Ashen Stand. Their
## shapes are white, so the tint is their colour.
@export var landmarks_far: CanvasItem
## The stage's middle landmarks, tinted with the middle landform's tone; empty in Ashen Stand.
@export var landmarks_middle: CanvasItem
## The stage's near landmarks, tinted with the near landform's tone; empty in Ashen Stand.
@export var landmarks_near: CanvasItem


func _ready() -> void:
	Tuning.tuning_reloaded.connect(_apply)
	_apply()


func _apply() -> void:
	var screen := get_viewport().get_visible_rect().size
	var sky_material := sky.material as ShaderMaterial
	sky_material.set_shader_parameter(&"zenith", Tuning.sky_zenith())
	sky_material.set_shader_parameter(&"horizon", Tuning.sky_horizon())
	sky_material.set_shader_parameter(&"horizon_line", Tuning.lane_top() / screen.y)
	sky_material.set_shader_parameter(&"glow_color", Tuning.glow_color())
	sky_material.set_shader_parameter(&"glow_centre", Vector2(Tuning.glow_x(), Tuning.glow_y()))
	sky_material.set_shader_parameter(&"glow_radius", Tuning.glow_radius())
	sky_material.set_shader_parameter(&"glow_strength", Tuning.glow_strength())
	sky_material.set_shader_parameter(&"aspect", screen.x / screen.y)
	landform_far.color = Tuning.landform_far()
	landform_middle.color = Tuning.landform_middle()
	landform_near.color = Tuning.landform_near()
	for pair: Array in [
		[landmarks_far, Tuning.landform_far()],
		[landmarks_middle, Tuning.landform_middle()],
		[landmarks_near, Tuning.landform_near()],
	]:
		if pair[0] != null:
			(pair[0] as CanvasItem).modulate = pair[1]
	ambient.color = Tuning.ambient()
	var vignette_material := vignette.material as ShaderMaterial
	vignette_material.set_shader_parameter(&"strength", Tuning.vignette_strength())
	vignette_material.set_shader_parameter(&"softness", Tuning.vignette_softness())
