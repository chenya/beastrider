extends Silhouette
## The beast's body (M8): a hunched, two-legged reptilian silhouette with a long, heavy tail,
## rim-lit like every fighter. It bobs as it walks (slowly while it stands idle), its legs step with
## its speed, it faces the way its rider faces, and its tail swings through the rider's sweep: drawn
## back in the wind-up while the rim flares, whipped round in the active part, and settled in the
## recovery.
##
## Attached to the beast's [code]Body[/code], never to the beast itself (a script there would
## replace the Rust class's own [code]ready[/code]). Presentation only: every frame it reads the
## beast's [method Beast.velocity], [method Beast.facing_x], [method Beast.sweep_phase],
## [method Beast.sweep_progress] and [method Beast.bob_amount]; the walk and bob clocks below only
## time the drawing. The beast cannot be hit, so its body never flashes.

## Mirrors the Rust sweep phase that [method Beast.sweep_phase] returns, by value.
enum SweepPhase { NONE = -1, WIND_UP = 0, ACTIVE = 1, RECOVERY = 2 }

## The tail's angle at the end of the wind-up, drawn back and up, in radians. Drawing only.
const TAIL_DRAWN_BACK := -0.7
## How far the tail whips round during the active part, in radians past its rest. Drawing only.
const TAIL_WHIPPED := 3.6
## The legs' largest swing while walking, in radians. Drawing only.
const LEG_SWING := 0.35
## Steps per second per pixel per second of speed. Drawing only.
const STEPS_PER_PIXEL := 0.012

var _beast: Beast
var _walk_clock := 0.0
var _bob_clock := 0.0

@onready var _shape: Node2D = $Shape
@onready var _tail_pivot: Node2D = $Shape/TailPivot
@onready var _leg_front: Node2D = $Shape/LegFront
@onready var _leg_back: Node2D = $Shape/LegBack


func _ready() -> void:
	super._ready()
	_beast = get_parent() as Beast


func _pose(delta: float) -> void:
	var speed := _beast.velocity().length()
	if speed > 1.0:
		_walk_clock += delta * speed * STEPS_PER_PIXEL
	else:
		# Standing idle, it breathes at the hero's tuned rate: the slow bob.
		_bob_clock += delta * Tuning.breath_rate()
	var step := sin(_walk_clock * TAU)
	_leg_front.rotation = step * LEG_SWING
	_leg_back.rotation = -step * LEG_SWING
	var bob := absf(step) if speed > 1.0 else (sin(_bob_clock * TAU) + 1.0) / 2.0
	_shape.position.y = -bob * _beast.bob_amount()
	_tail_pivot.rotation = _tail_angle()


func _rim_flared() -> bool:
	return _beast.sweep_phase() == SweepPhase.WIND_UP


func _extra_scale() -> Vector2:
	return Vector2(_beast.facing_x(), 1.0)


# The tail's angle through the sweep, scrubbed to the rider's progress so the drawing never runs
# ahead of or behind the rules.
func _tail_angle() -> float:
	var progress := _beast.sweep_progress()
	match _beast.sweep_phase():
		SweepPhase.WIND_UP:
			return lerpf(0.0, TAIL_DRAWN_BACK, progress)
		SweepPhase.ACTIVE:
			return lerpf(TAIL_DRAWN_BACK, TAIL_WHIPPED, progress)
		SweepPhase.RECOVERY:
			return lerpf(TAIL_WHIPPED, TAU, progress)
		_:
			return 0.0
