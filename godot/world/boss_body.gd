extends Silhouette
## The Ash Warlord's body: a large silhouette with an ember rim that flares while it warns of an
## attack, leaning toward the way it faces as the warning builds; in phase two its rim burns in a
## brighter colour; when it falls it sinks and fades.
##
## Attached to the boss's [code]Body[/code], never to the boss itself (a script there would replace
## the Rust class's own [code]ready[/code]). Presentation only: each frame it reads
## [method Boss.telegraph], [method Boss.phase], [method Boss.facing_x] and
## [method Boss.dying_progress], and the lean and colours from the [code]Tuning[/code] autoload.

## How far the body sinks into the ground as it falls, in pixels: a presentation length, like
## M5b's fall.
const SINK_DISTANCE := 60.0

var _boss: Boss
var _shape: Node2D


func _ready() -> void:
	super._ready()
	_boss = get_parent() as Boss
	_shape = get_node(SHAPE_NODE) as Node2D


func _process(delta: float) -> void:
	super._process(delta)
	# The lean: the whole shape tilts forward about the feet. The body is already mirrored to the
	# way it faces, so a positive turn leans forward either way.
	_shape.rotation_degrees = _boss.telegraph() * Tuning.boss_lean_degrees()
	var fall := _boss.dying_progress()
	position.y = SINK_DISTANCE * fall
	_boss.modulate.a = 1.0 - fall


func _rim_flared() -> bool:
	return _boss.telegraph() > 0.0


func _extra_scale() -> Vector2:
	# Drawn facing right; mirrored to face left.
	return Vector2(_boss.facing_x(), 1.0)


func _rim_color() -> Color:
	return Tuning.boss_phase_two_rim_color() if _boss.phase() == 2 else Tuning.enemy_rim_color()
