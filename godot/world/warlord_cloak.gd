extends Node2D
## The Ash Warlord's cloak (M9d): hangs from the shoulders and swings after the boss's own walk or
## run, on top of whatever its clips pose.
##
## The clips turn this pivot; the swing turns only its [code]Art[/code] sprite, which no clip
## touches, so the two add up and nothing piles up while the clips stand still. It is a damped
## spring toward a trailing angle, and holds still with everything else during an impact freeze and
## a cast.
## Presentation only.

## How hard the cloak is pulled toward the angle it trails at, per second squared.
@export var stiffness := 60.0
## How quickly its swinging dies down, per second.
@export var damping := 6.5
## How far it trails for each px/s of forward speed, in radians.
@export var trail := 0.0012
## The furthest it swings either way, in radians.
@export var limit := 0.22

var _turn_speed := 0.0

@onready var _boss := owner as Boss
@onready var _art: Sprite2D = $Art


func _physics_process(delta: float) -> void:
	if HitStop.is_frozen() or Run.is_cast_frozen():
		return
	var forward := _boss.velocity().x * _boss.facing_x()
	var wanted := clampf(forward * trail, -limit, limit)
	_turn_speed += (stiffness * (wanted - _art.rotation) - damping * _turn_speed) * delta
	var turned := _art.rotation + _turn_speed * delta
	_art.rotation = clampf(turned, -limit, limit)
	if turned != _art.rotation:
		_turn_speed = 0.0
