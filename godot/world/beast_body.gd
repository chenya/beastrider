extends Silhouette
## The beast's body, painted (M9e): the painting carries its own light, so there is no silhouette
## and no flaring rim. It is posed every physics step by its [EnemyAnimator] from a
## [BeastAnimSource], and mirrored to the way the beast faces. The warning before a grunt's tail
## sweep is the pose and the glow along the tail. The beast cannot be hit, so it never flashes.
##
## The clips key [code]Shape/Bob[/code] as a share of the bob, from 0 at rest to -1 at its highest;
## after each pose the whole drawing is raised by that share of [method Beast.bob_amount], so the
## tuned bob, and F5, keep meaning what they say. A grunt rider follows that height, and riders sit
## on the [code]%Seat[/code] marker on the torso (see [RiderSeat]).
##
## Attached to the beast's [code]Body[/code], never to the beast itself (a script there would
## replace the Rust class's own [code]ready[/code]). A world-space rim,
## [code]look.enemy_world_rim[/code] pixels wide and hidden at its default of 0, is the same
## fallback as the painted enemies'. Presentation only: every step it reads the beast's
## [method Beast.facing_x] and [method Beast.bob_amount], and its source reads the rest; nothing is
## written back.

## The physics priority of the beast's body: after every fighter's own step (priority 0), so the
## sweep a rider has just started or ended this step is posed and lit on that same step.
const AFTER_RIDERS := 1

var _beast: Beast

@onready var _animator: EnemyAnimator = $EnemyAnimator
@onready var _shape: Node2D = $Shape
@onready var _bob: Node2D = $Shape/Bob


func _ready() -> void:
	super._ready()
	process_physics_priority = AFTER_RIDERS
	_beast = get_parent() as Beast
	_animator.source = BeastAnimSource.new(_beast, _animator.config)


func _pose(delta: float) -> void:
	_animator.pose(delta)
	_shape.position.y = _bob.position.y * _beast.bob_amount()


func _rim_width() -> float:
	return Tuning.enemy_world_rim()


## The warning is the pose and the tail's glow, not the rim.
func _rim_flared() -> bool:
	return false


func _extra_scale() -> Vector2:
	# Painted facing right; mirrored to face left.
	return Vector2(_beast.facing_x(), 1.0)
