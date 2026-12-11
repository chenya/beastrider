class_name Silhouette
extends HitFlash
## A fighter's body as a near-black silhouette with a rim of light on the side facing the glow.
##
## The body's outline is [Polygon2D] pieces under [code]Shape[/code], at any depth (the hero's sit
## under pivots that its animation turns), drawn in the scene at [member authored_size]. A piece
## may instead be a painted [Sprite2D] (the hero's art, M9a): it keeps its own colours, and its
## rim copy is a sprite of the same texture drawn in one flat colour. When ready, this copies
## every piece into [code]Rim[/code] as one flat list, drawn behind the shape; a rim width of 0
## hides the rim.
## Each physics step it lets a subclass pose the body ([method _pose]), in step with the fighter's
## own movement, so a stride never drifts against the ground. Each frame it scales the whole body
## to the fighter's tuned box size ([code]body_size()[/code] on the Rust side, never empty, so the
## body keeps its size while an enemy walks in or fades out), then sets each rim copy exactly onto
## its piece, moved by the tuned rim width toward the glow in screen space, so the rim stays on
## the glow side of every piece in any pose, facing or flattening. The shape is unshaded (through
## the flash material) and near-black; the rim is shaded at rest, so torches warm it, and unshaded
## while flared, so a wind-up shows at full strength anywhere. Presentation only: everything is
## read from the fighter and [code]Tuning[/code] each frame. [code]hero_body.gd[/code] and
## [code]enemy_body.gd[/code] extend this; the training dummy uses it as is.

## The silhouette's colour: near-black, a touch warm.
const SHAPE_COLOR := Color(0.035, 0.027, 0.03, 1.0)
## Name of the child the rim's copies go into.
const RIM_NODE := ^"Rim"
## Name of the method every fighter class has that returns its tuned box size.
const BODY_SIZE_METHOD := &"body_size"
## Draws a painted piece's rim copy as its shape in one flat colour.
const RIM_FILL_SHADER := preload("res://world/rim_fill.gdshader")

## The box size the pieces were drawn at, in pixels: the fighter's M4b hurtbox.
@export var authored_size := Vector2(48.0, 96.0)

var _fighter: Node2D
var _rim: Node2D
var _flare_material: CanvasItemMaterial
var _rim_fill_material: ShaderMaterial
## Every piece of the shape ([Polygon2D] or painted [Sprite2D]), and its rim copy at the same
## index, of the same kind.
var _pieces: Array[Node2D] = []
var _copies: Array[Node2D] = []


func _ready() -> void:
	super._ready()
	_fighter = get_parent()
	_rim = get_node(RIM_NODE)
	_flare_material = CanvasItemMaterial.new()
	_flare_material.light_mode = CanvasItemMaterial.LIGHT_MODE_UNSHADED
	_rim_fill_material = ShaderMaterial.new()
	_rim_fill_material.shader = RIM_FILL_SHADER
	_collect_pieces(get_node(SHAPE_NODE))
	for piece: Node2D in _pieces:
		var copy := _rim_copy(piece)
		_rim.add_child(copy)
		_copies.append(copy)


func _physics_process(delta: float) -> void:
	_pose(delta)


func _process(_delta: float) -> void:
	var size: Vector2 = _fighter.call(BODY_SIZE_METHOD)
	if size.x > 0.0 and size.y > 0.0:
		scale = size / authored_size * _extra_scale()
	var flared := _rim_flared()
	var width: float = Tuning.windup_rim_width() if flared else _rim_width()
	_rim.visible = width > 0.0
	_rim.modulate = Tuning.windup_rim_color() if flared else _rim_color()
	_rim.material = _flare_material if flared else null
	var screen := get_viewport_rect().size
	# The glow is fixed on the screen (the sky never scrolls); in the world it sits wherever the
	# camera's unshaken view is, so a rim still faces it after the stage has scrolled (M6a).
	var glow := Vector2(Tuning.glow_x(), Tuning.glow_y()) * screen + _view_origin()
	var centre := global_position + Vector2(0.0, -size.y / 2.0)
	# Added in screen space after the piece's own turn, scale and flip, so the rim is always
	# `width` pixels toward the glow, whatever the pose.
	var shift := centre.direction_to(glow) * width
	for index: int in _pieces.size():
		_copies[index].global_transform = _pieces[index].global_transform.translated(shift)


## The world position of the screen's top-left corner, unshaken: the current camera's position
## (anchored top-left), or the origin with no camera.
func _view_origin() -> Vector2:
	var camera := get_viewport().get_camera_2d()
	return camera.global_position if camera != null else Vector2.ZERO


## Poses the body, once per physics step, after the fighter's own step; nothing unless overridden
## (the hero animates here).
func _pose(_delta: float) -> void:
	pass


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


## Sets the rim copy at [param index] to [param color], whichever kind of piece it copies.
func _set_copy_color(index: int, color: Color) -> void:
	var copy := _copies[index]
	if copy is Polygon2D:
		(copy as Polygon2D).color = color
	else:
		copy.self_modulate = color


## Adds every [Polygon2D] and [Sprite2D] under [param node], at any depth, to the pieces, in tree
## order.
func _collect_pieces(node: Node) -> void:
	for child: Node in node.get_children():
		if child is Polygon2D or child is Sprite2D:
			_pieces.append(child as Node2D)
		_collect_pieces(child)


## Makes [param piece]'s rim copy: a white polygon of the same outline for a silhouette piece
## (which turns near-black itself), a flat-white sprite of the same texture for a painted one
## (which keeps its colours). The rim's colour comes from [code]Rim[/code]'s modulate or the
## copy's own colour.
func _rim_copy(piece: Node2D) -> Node2D:
	if piece is Polygon2D:
		var polygon := piece as Polygon2D
		polygon.color = SHAPE_COLOR
		var copy := Polygon2D.new()
		copy.polygon = polygon.polygon
		copy.offset = polygon.offset
		copy.color = Color.WHITE
		copy.use_parent_material = true
		return copy
	var sprite := piece as Sprite2D
	var painted := Sprite2D.new()
	painted.texture = sprite.texture
	painted.offset = sprite.offset
	painted.centered = sprite.centered
	painted.texture_filter = sprite.texture_filter
	painted.material = _rim_fill_material
	return painted
