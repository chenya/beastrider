extends Control
## A hero's health bar: player 1's in the top-left corner, player 2's in the top-right (M7).
##
## Presentation only: each frame it reads its hero's [method Hero.health] and
## [method Hero.max_health] and draws two rectangles. Its hero is the exported one when set (player
## 1, and Ashen Stand); otherwise the stage's hero for [member player_index], drawn only once that
## player has joined. It sits on the HUD's canvas layer, so the screen shake does not move it, and
## it is part of release builds. Its colours come from the palette theme
## ([code]ui/palette.tres[/code]).

## Bar size, in pixels.
const SIZE := Vector2(240.0, 14.0)
## The theme type holding the palette's colours.
const PALETTE := &"Palette"

## The hero whose health is shown, when fixed in the editor (player 1).
@export var hero: Hero
## The player whose hero is shown when no hero is set: 1 or 2.
@export var player_index := 1
## The stage that finds a joined player's hero; empty in Ashen Stand. Set in the editor.
@export var stage: Stage


func _process(_delta: float) -> void:
	queue_redraw()


func _draw() -> void:
	var shown := _hero()
	if shown == null:
		return
	draw_rect(Rect2(Vector2.ZERO, SIZE), get_theme_color(&"bar_back", PALETTE))
	var max_health := shown.max_health()
	if max_health > 0.0:
		var filled := SIZE.x * clampf(shown.health() / max_health, 0.0, 1.0)
		draw_rect(Rect2(Vector2.ZERO, Vector2(filled, SIZE.y)), get_theme_color(&"blood", PALETTE))


## The hero shown: the exported one, else the stage's hero for [member player_index], else none.
func _hero() -> Hero:
	if hero != null:
		return hero
	if stage != null:
		return stage.hero(player_index)
	return null
