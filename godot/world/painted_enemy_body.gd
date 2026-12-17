extends "res://world/enemy_body.gd"
## A painted enemy's body, for every painted kind (M9b): the painting carries its own light, so there
## is no silhouette, no flaring rim and no flattening when knocked down. It is posed every physics
## step by its [EnemyAnimator], turned to the enemy's facing, and flashed through its [PaintedLook].
##
## Attached to the enemy's [code]Body[/code], never to the enemy itself (a script there would replace
## the Rust class's own [code]ready[/code]). The fade on death and the lift to the saddle are the
## silhouette enemies' own; in the saddle it also follows the beast's bob, so it stays seated, and
## [RiderSeat] puts its hips on the beast's painted seat by moving [code]Shape[/code] only (M9e). A
## world-space rim, [code]look.enemy_world_rim[/code] pixels wide and
## hidden at its default of 0, is the same fallback as the hero's. Presentation only.

## The part of a beast's body that bobs as it walks.
const BEAST_BODY := ^"Body"
const BEAST_SHAPE := ^"Body/Shape"

@onready var _look: PaintedLook = $Look
@onready var _animator: EnemyAnimator = $EnemyAnimator
@onready var _shape: Node2D = $Shape
@onready var _hips: Node2D = $Shape/Hips


func _ready() -> void:
	super._ready()
	# After the beast's body each frame, so its turn and bob are in place when the rider sits (M9e).
	process_priority = RiderSeat.AFTER_BEAST
	_animator.source = EnemyAnimSource.new(_enemy, _animator.config)


func _process(delta: float) -> void:
	super._process(delta)
	position.y += _saddle_bob()
	# The hips on the beast's painted seat; only the picture moves (M9e).
	RiderSeat.place(self, _shape, _hips, _enemy.ridden_beast())


func _pose(delta: float) -> void:
	_animator.pose(delta)


func _rim_width() -> float:
	return Tuning.enemy_world_rim()


## The telegraph is the wind-up pose and the glow on the striking limb, not the rim.
func _rim_flared() -> bool:
	return false


func _extra_scale() -> Vector2:
	return Vector2(_enemy.facing_x(), 1.0)


func _set_flash(amount: float) -> void:
	_look.set_flash(amount)
	_animator.set_glow_hidden(amount > 0.0)


## How far the bob has moved the saddle of the beast being ridden, in pixels; 0 on foot. The bob is
## only drawn, in the physics step, so it is read from the beast's own drawing.
func _saddle_bob() -> float:
	var beast := _enemy.ridden_beast()
	if beast == null:
		return 0.0
	var body := beast.get_node(BEAST_BODY) as Node2D
	var shape := beast.get_node(BEAST_SHAPE) as Node2D
	return shape.position.y * body.scale.y
