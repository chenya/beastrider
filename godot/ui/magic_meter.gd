extends Control
## A hero's magic meter beside its health bar: one pip per charge it can hold, filled for each
## charge held. Its hero is the exported one when set (player 1, and Ashen Stand); otherwise the
## stage's hero for [member player_index], drawn once that player has joined (M7).
##
## Presentation only: each frame it reads [method Hero.charges] and [method Hero.max_charges] and
## draws the pips. On [signal Hero.cast_failed_empty] it shakes for a moment, so a press with an
## empty meter is seen; the handler calls nothing back on the hero. It sits on the HUD's canvas
## layer, so the screen shake does not move it, and it is part of release builds. Its colours come
## from the palette theme ([code]ui/palette.tres[/code]): ember pips, empty ones dark.

## Size of one pip, in pixels.
const PIP_SIZE := Vector2(14.0, 14.0)
## Gap between two pips, in pixels.
const PIP_GAP := 6.0
## The theme type holding the palette's colours.
const PALETTE := &"Palette"
## How long the empty-meter shake lasts, in seconds.
const SHAKE_TIME := 0.25
## How far the meter swings to each side while it shakes, in pixels.
const SHAKE_DISTANCE := 4.0
## How many times a second the shake swings.
const SHAKE_RATE := 30.0

## The hero whose charges are shown, when fixed in the editor (player 1).
@export var hero: Hero
## The player whose hero is shown when no hero is set: 1 or 2.
@export var player_index := 1
## The stage that finds a joined player's hero; empty in Ashen Stand. Set in the editor.
@export var stage: Stage

# Seconds of shake left; presentation state only.
var _shake_left := 0.0
# The hero whose empty-meter signal is connected; presentation wiring only.
var _connected: Hero


func _process(delta: float) -> void:
	var shown := _hero()
	if shown != null and shown != _connected:
		shown.cast_failed_empty.connect(_on_cast_failed_empty)
		_connected = shown
	_shake_left = maxf(_shake_left - delta, 0.0)
	queue_redraw()


func _draw() -> void:
	var shown := _hero()
	if shown == null:
		return
	var offset := 0.0
	if _shake_left > 0.0:
		offset = sin(_shake_left * SHAKE_RATE * TAU) * SHAKE_DISTANCE
	var filled := shown.charges()
	var full := get_theme_color(&"ember", PALETTE)
	var empty := get_theme_color(&"bar_back", PALETTE)
	for i: int in shown.max_charges():
		var at := Vector2(offset + i * (PIP_SIZE.x + PIP_GAP), 0.0)
		draw_rect(Rect2(at, PIP_SIZE), full if i < filled else empty)


## The hero shown: the exported one, else the stage's hero for [member player_index], else none.
func _hero() -> Hero:
	if hero != null:
		return hero
	if stage != null:
		return stage.hero(player_index)
	return null


func _on_cast_failed_empty() -> void:
	_shake_left = SHAKE_TIME
