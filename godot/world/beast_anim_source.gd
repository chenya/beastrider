class_name BeastAnimSource
extends AnimSource
## What the painted beast shows: maps the Rust [Beast]'s state to the [EnemyAnimator]'s roles (M9e).
##
## The tail sweep belongs to the rider, with the rider's own timing, and the beast reports it: its
## three parts are scrubbed to [method Beast.sweep_progress], so a hero's quicker sweep is drawn as
## quickly. Otherwise a riderless beast stands idle, snorting; a ridden one stands calmly when
## still, walks under a grunt and runs under a hero at its speed along the lane, so a planted foot
## keeps still against the ground, and steps in place when it moves only up or down the lane, as
## the grunts and brutes do. Only a grunt's sweep glows, as the hero's axe never does.
##
## Unlike the other sources it remembers one thing: where the beast was at the last physics step.
## Its speed is how far it really moved, never more than [method Beast.velocity] says, so a beast
## held at the edge of the view stands rather than striding in place, and a jump onto the saddle
## is not a burst of speed. Presentation only: it reads the beast and [code]Run[/code] and writes
## nothing back.

## Mirrors the Rust sweep phase that [method Beast.sweep_phase] returns, by value.
enum SweepPhase { NONE = -1, WIND_UP = 0, ACTIVE = 1, RECOVERY = 2 }

## Standing still under a rider, breathing, without the riderless idle's snort.
const STAND := &"stand"
## Striding under a hero, faster than a grunt ever rides it.
const RUN := &"run"
## Stepping in place, moving only up or down the lane.
const MARCH := &"march"
## The roles that loop on their own; the sweep's three parts are scrubbed.
const LOOPS: Array[StringName] = [EnemyAnimator.IDLE, STAND, EnemyAnimator.WALK, RUN, MARCH]
## The roles of the sweep's parts, in the order of [enum SweepPhase].
const SWEEP_ROLES: Array[StringName] = [
	EnemyAnimator.WIND_UP, EnemyAnimator.STRIKE, EnemyAnimator.RECOVERY]
## Below this speed, in px/s, the beast counts as standing still, as the silhouette did.
const MOVING_SPEED := 1.0

var _beast: Beast
var _config: EnemyVisualConfig
## Where the beast was, and at which physics step, and how fast it has really moved since, in px/s.
var _was := Vector2.INF
var _was_step := -1
var _moved := Vector2.ZERO


func _init(beast: Beast, config: EnemyVisualConfig) -> void:
	_beast = beast
	_config = config


## The role the beast's state calls for; a sweep wins over moving. When the run ends the rules stop
## the rider where it is, so a sweep left unfinished is no longer drawn, as the rider's own isn't.
func role(_shown: StringName, _shown_at: float) -> StringName:
	var phase := _beast.sweep_phase()
	if phase >= 0 and phase < SWEEP_ROLES.size() and Run.is_playing():
		return SWEEP_ROLES[phase]
	if _beast.is_idle():
		return EnemyAnimator.IDLE
	var moved := _moving()
	if absf(moved.x) >= maxf(_config.walk_min_speed, MOVING_SPEED):
		return EnemyAnimator.WALK if _beast.is_enemy_ridden() else RUN
	if moved.length() > MOVING_SPEED:
		return MARCH
	return STAND


func is_loop(wanted: StringName) -> bool:
	return wanted in LOOPS


## How far through its part of the sweep the rider is.
func progress(_wanted: StringName) -> float:
	return _beast.sweep_progress()


## The walk and the run at the beast's speed along the lane, so a planted foot keeps still against
## the ground; the steps in place at its speed up or down the lane, as quickly as a walk would go;
## everything else at the tuned breathing rate.
func rate(wanted: StringName, length: float) -> float:
	var moved := _moving()
	match wanted:
		EnemyAnimator.WALK:
			return absf(moved.x) / _config.walk_reference_speed
		RUN:
			return absf(moved.x) / _config.run_reference_speed
		MARCH:
			return moved.length() / _config.walk_reference_speed
	return Tuning.breath_rate() * length


## How fast the beast has really moved since the last physics step, each way no faster than it says.
## Through a freeze it keeps the speed it had, so nothing changes until the world moves again.
func _moving() -> Vector2:
	var step := Engine.get_physics_frames()
	if step == _was_step:
		return _moved
	if HitStop.is_frozen() or Run.is_cast_frozen():
		_was_step = step
		return _moved
	var at := _beast.global_position
	var said := _beast.velocity()
	_moved = Vector2.ZERO
	if _was != Vector2.INF and step == _was_step + 1:
		var real := (at - _was) * Engine.physics_ticks_per_second
		_moved = Vector2(
				signf(real.x) * minf(absf(real.x), absf(said.x)),
				signf(real.y) * minf(absf(real.y), absf(said.y)))
	_was = at
	_was_step = step
	return _moved


## How far through the wind-up a grunt's sweep is. A hero's sweep never glows, and when the run ends
## a beast stopped in its wind-up must not glow on.
func telegraph_progress() -> float:
	if _beast.sweep_phase() != SweepPhase.WIND_UP or not _beast.is_enemy_ridden():
		return NO_TELEGRAPH
	if not Run.is_playing():
		return NO_TELEGRAPH
	return _beast.sweep_progress()


func instance_id() -> int:
	return _beast.get_instance_id()
