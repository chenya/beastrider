extends Polygon2D
## The scorched ground: dark earth from the lane's back edge down past the bottom of the screen,
## lighter at the back where it meets the horizon glow. It replaces M4b's flat lane band.
##
## Holds no game state: it builds its shape from the lane limits (and, on the stage, the stage's
## length) in the [code]Tuning[/code] autoload when ready and again after every successful
## reload. It reaches [constant EDGE_MARGIN] past the left, right and bottom edges so the screen
## shake never shows an edge. It is shaded, so the dusk ambient darkens it and the torches light
## it.
##
## In Ashen Stand it is one screen-wide polygon. On the stage ([member spans_stage]) it is one
## child polygon per screen width across the whole stage, so no single drawn piece is reached by
## more than the few torches near it (research R6).

## How far the ground reaches past each screen edge, in pixels; well above the shake's strength.
const EDGE_MARGIN := 64.0
## The ground's colour at the lane's back edge, lit by the horizon glow.
const BACK_EDGE_COLOR := Color(0.46, 0.22, 0.15, 1.0)
## The ground's colour at the bottom of the screen, nearest the player.
const FOREGROUND_COLOR := Color(0.13, 0.07, 0.06, 1.0)

## Whether the ground covers the stage's whole length in screen-wide pieces (the stage) rather
## than one screen (Ashen Stand). Set in the editor.
@export var spans_stage := false


func _ready() -> void:
	Tuning.tuning_reloaded.connect(_place)
	_place()


func _place() -> void:
	var screen := get_viewport_rect().size
	if not spans_stage:
		_shape(self, -EDGE_MARGIN, screen.x + EDGE_MARGIN, screen.y)
		return
	polygon = PackedVector2Array()
	for piece: Node in get_children():
		remove_child(piece)
		piece.queue_free()
	var length: float = maxf(Tuning.stage_length(), screen.x)
	var pieces := ceili(length / screen.x)
	for index: int in pieces:
		var piece := Polygon2D.new()
		var left := index * screen.x
		var right := minf(left + screen.x, length)
		# The outer pieces reach past the stage's ends; neighbours meet edge to edge.
		_shape(piece, left - (EDGE_MARGIN if index == 0 else 0.0),
				right + (EDGE_MARGIN if index == pieces - 1 else 0.0), screen.y)
		add_child(piece)


# Gives `piece` the ground's shape from `left` to `right`, the lane's back edge down past the
# bottom of a screen `height` tall.
func _shape(piece: Polygon2D, left: float, right: float, height: float) -> void:
	var top: float = Tuning.lane_top()
	var bottom := height + EDGE_MARGIN
	piece.polygon = PackedVector2Array([
		Vector2(left, top), Vector2(right, top), Vector2(right, bottom), Vector2(left, bottom),
	])
	piece.vertex_colors = PackedColorArray([
		BACK_EDGE_COLOR, BACK_EDGE_COLOR, FOREGROUND_COLOR, FOREGROUND_COLOR,
	])
