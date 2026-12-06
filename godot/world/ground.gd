extends Polygon2D
## The scorched ground: dark earth from the lane's back edge down past the bottom of the screen,
## lighter at the back where it meets the horizon glow. It replaces M4b's flat lane band.
##
## Holds no game state: it builds its shape from the lane limits in the [code]Tuning[/code]
## autoload when ready and again after every successful reload. It reaches [constant EDGE_MARGIN]
## past the left, right and bottom edges so the screen shake never shows an edge. It is shaded, so
## the dusk ambient darkens it and the torches light it.

## How far the ground reaches past each screen edge, in pixels; well above the shake's strength.
const EDGE_MARGIN := 64.0
## The ground's colour at the lane's back edge, lit by the horizon glow.
const BACK_EDGE_COLOR := Color(0.46, 0.22, 0.15, 1.0)
## The ground's colour at the bottom of the screen, nearest the player.
const FOREGROUND_COLOR := Color(0.13, 0.07, 0.06, 1.0)


func _ready() -> void:
	Tuning.tuning_reloaded.connect(_place)
	_place()


func _place() -> void:
	var screen := get_viewport_rect().size
	var top: float = Tuning.lane_top()
	var left := -EDGE_MARGIN
	var right := screen.x + EDGE_MARGIN
	var bottom := screen.y + EDGE_MARGIN
	polygon = PackedVector2Array([
		Vector2(left, top), Vector2(right, top), Vector2(right, bottom), Vector2(left, bottom),
	])
	vertex_colors = PackedColorArray([
		BACK_EDGE_COLOR, BACK_EDGE_COLOR, FOREGROUND_COLOR, FOREGROUND_COLOR,
	])
