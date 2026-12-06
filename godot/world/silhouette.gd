class_name Silhouette
extends HitFlash
## A fighter's body as a near-black silhouette with a rim of light on the side facing the glow.
##
## The body's outline is a few [Polygon2D] pieces under [code]Shape[/code], drawn once, in the
## scene, at [member authored_size]. When ready, this copies every piece into [code]Rim[/code],
## drawn behind the shape; each frame it scales the whole body to the fighter's tuned box size
## ([code]body_size()[/code] on the Rust side, never empty, so the body keeps its size while an
## enemy walks in or fades out), shifts the rim toward the glow by the tuned rim width, and colours
## it. The shape is unshaded (through the flash material) and near-black; the rim is shaded at
## rest, so torches warm it, and unshaded while flared, so a wind-up shows at full strength
## anywhere. Presentation only: everything is read from the fighter and [code]Tuning[/code] each
## frame. [code]hero_body.gd[/code] and [code]enemy_body.gd[/code] extend this; the training dummy
## uses it as is.

## The silhouette's colour: near-black, a touch warm.
const SHAPE_COLOR := Color(0.035, 0.027, 0.03, 1.0)
## Name of the child the rim's copies go into.
const RIM_NODE := ^"Rim"
## Name of the method every fighter class has that returns its tuned box size.
const BODY_SIZE_METHOD := &"body_size"
## The smallest scale the rim's offset is divided by, so a squashed body never divides by zero.
const MIN_SCALE := Vector2(0.01, 0.01)

## The box size the pieces were drawn at, in pixels: the fighter's M4b hurtbox.
@export var authored_size := Vector2(48.0, 96.0)

var _fighter: Node2D
var _rim: Node2D
var _flare_material: CanvasItemMaterial


func _ready() -> void:
	super._ready()
	_fighter = get_parent()
	_rim = get_node(RIM_NODE)
	_flare_material = CanvasItemMaterial.new()
	_flare_material.light_mode = CanvasItemMaterial.LIGHT_MODE_UNSHADED
	for piece: Node in get_node(SHAPE_NODE).get_children():
		if piece is Polygon2D:
			var outline := piece as Polygon2D
			outline.color = SHAPE_COLOR
			var copy := outline.duplicate() as Polygon2D
			copy.color = Color.WHITE
			_rim.add_child(copy)


func _process(_delta: float) -> void:
	var size: Vector2 = _fighter.call(BODY_SIZE_METHOD)
	if size.x > 0.0 and size.y > 0.0:
		scale = size / authored_size * _extra_scale()
	var flared := _rim_flared()
	var width: float = Tuning.windup_rim_width() if flared else _rim_width()
	_rim.modulate = Tuning.windup_rim_color() if flared else _rim_color()
	_rim.material = _flare_material if flared else null
	var screen := get_viewport_rect().size
	var glow := Vector2(Tuning.glow_x(), Tuning.glow_y()) * screen
	var centre := global_position + Vector2(0.0, -size.y / 2.0)
	var toward_glow := centre.direction_to(glow)
	# The rim's offset lives in the body's own space: undo the body's turn and scale so it stays a
	# shift of `width` screen pixels toward the glow, even lying flat or fallen.
	var body_scale := scale.abs().max(MIN_SCALE)
	_rim.position = (toward_glow * width).rotated(-rotation) / body_scale


## The rim's colour at rest; every enemy's and the dummy's unless overridden.
func _rim_color() -> Color:
	return Tuning.enemy_rim_color()


## How far the rim shows at rest, in pixels.
func _rim_width() -> float:
	return Tuning.rim_width()


## Whether the rim is flared (an enemy winding up); never, unless overridden.
func _rim_flared() -> bool:
	return false


## An extra scale on top of the box size, such as a knocked-down enemy lying flat.
func _extra_scale() -> Vector2:
	return Vector2.ONE
