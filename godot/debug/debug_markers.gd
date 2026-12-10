extends Node2D
## Debug markers drawn over the world: the lane's top and bottom limits and every hero's origin.
##
## Shown and hidden by the debug overlay. Sits outside the Y-sorted [code]World[/code] with a
## higher [member CanvasItem.z_index], so it is drawn over every pillar and the heroes. Reads the
## limits from the [code]Tuning[/code] autoload and the origins from the players' group each time
## it draws; it redraws only when a hero moves or tuning is reloaded.

## Height of each lane bar, in pixels. The bar straddles the limit, so the hero's feet, whose
## bottom edge sits on the limit, meet the middle of the bar. Debug presentation, not tuning.
const BAR_THICKNESS := 2.0
## Half the length of each arm of the origin cross, in pixels.
const CROSS_HALF_SIZE := 6.0
## Line width of the origin cross, in pixels.
const CROSS_WIDTH := 2.0
## Colour of the lane bars.
const BAR_COLOR := Color(0.3, 0.9, 1.0, 0.9)
## Colour of the origin cross.
const CROSS_COLOR := Color(1.0, 0.25, 0.85, 1.0)

## The Godot group every hero is in (the Rust [code]Team::Players[/code] group).
const PLAYERS_GROUP := &"team_players"

## Player 1's hero, set in the editor; every hero in the players' group is marked (M7).
@export var hero: Hero

# Where the heroes were at the last redraw; only decides whether to repaint, holds no game state.
var _drawn_positions: Array[Vector2] = []
# Where the view's left edge was at the last redraw, for the same reason.
var _drawn_view_x := INF


func _ready() -> void:
	Tuning.tuning_reloaded.connect(queue_redraw)


func _process(_delta: float) -> void:
	if visible and (_hero_positions() != _drawn_positions or _view_x() != _drawn_view_x):
		queue_redraw()


func _draw() -> void:
	_drawn_positions = _hero_positions()
	_drawn_view_x = _view_x()
	if Tuning.has_values():
		var width := get_viewport_rect().size.x
		for limit: float in [Tuning.lane_top(), Tuning.lane_bottom()]:
			var bar := Rect2(_drawn_view_x, limit - BAR_THICKNESS / 2.0, width, BAR_THICKNESS)
			draw_rect(_to_local_rect(bar), BAR_COLOR)
	for hero_position: Vector2 in _drawn_positions:
		var origin := to_local(hero_position)
		draw_line(origin - Vector2(CROSS_HALF_SIZE, 0.0), origin + Vector2(CROSS_HALF_SIZE, 0.0),
				CROSS_COLOR, CROSS_WIDTH)
		draw_line(origin - Vector2(0.0, CROSS_HALF_SIZE), origin + Vector2(0.0, CROSS_HALF_SIZE),
				CROSS_COLOR, CROSS_WIDTH)


# Every hero's origin, in the group's order.
func _hero_positions() -> Array[Vector2]:
	var positions: Array[Vector2] = []
	for node: Node in get_tree().get_nodes_in_group(PLAYERS_GROUP):
		if node is Node2D:
			positions.append((node as Node2D).global_position)
	return positions


# Converts a rectangle in world (canvas) coordinates to this node's local coordinates.
func _to_local_rect(rect: Rect2) -> Rect2:
	return Rect2(to_local(rect.position), rect.size)


# The world x of the view's left edge, unshaken: the current camera's, or 0 with none.
func _view_x() -> float:
	var camera := get_viewport().get_camera_2d()
	return camera.global_position.x if camera != null else 0.0
