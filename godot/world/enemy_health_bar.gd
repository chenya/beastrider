extends Node2D
## A small health bar above an enemy's head, for every kind, shown only once the enemy is hurt.
##
## Presentation only: each frame it reads the parent enemy's [method Enemy.is_alive],
## [method Enemy.health] and [method Enemy.max_health] and draws two rectangles. An untouched
## enemy shows no bar, so it stays a pure silhouette; the bar appears once a blow or the spell has
## hurt it (health below the maximum; nothing heals an enemy) and hides once it is dying. Unshaded,
## so the dusk never dims it; colours from the palette theme ([code]ui/palette.tres[/code]).

## Bar size, in pixels.
const SIZE := Vector2(48.0, 6.0)
## Gap between the top of the enemy's body and the bar, in pixels.
const GAP := 8.0
## The palette theme, shared with the HUD.
const PALETTE_THEME: Theme = preload("res://ui/palette.tres")
## The theme type holding the palette's colours.
const PALETTE := &"Palette"

## Height of the enemy's drawn body, in pixels: the [code]Body[/code] polygon in its scene. Set in
## [code]grunt.tscn[/code] and [code]brute.tscn[/code].
@export var body_height := 100.0

var _enemy: Enemy


func _ready() -> void:
	_enemy = get_parent() as Enemy
	var unshaded := CanvasItemMaterial.new()
	unshaded.light_mode = CanvasItemMaterial.LIGHT_MODE_UNSHADED
	material = unshaded


func _process(_delta: float) -> void:
	visible = _enemy.is_alive() and _enemy.health() < _enemy.max_health()
	queue_redraw()


func _draw() -> void:
	var top_left := Vector2(-SIZE.x / 2.0, -body_height - GAP - SIZE.y)
	draw_rect(Rect2(top_left, SIZE), PALETTE_THEME.get_color(&"bar_back", PALETTE))
	var max_health := _enemy.max_health()
	if max_health > 0.0:
		var filled := SIZE.x * clampf(_enemy.health() / max_health, 0.0, 1.0)
		draw_rect(Rect2(top_left, Vector2(filled, SIZE.y)), PALETTE_THEME.get_color(&"blood", PALETTE))
