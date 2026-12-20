class_name BeastAnimSource
extends AnimSource
## What the painted beast shows: maps the Rust [Beast]'s state to the [EnemyAnimator]'s roles (M9e).
##
## The tail sweep belongs to the rider, with the rider's own timing, and the beast reports it: its
## three parts are scrubbed to [method Beast.sweep_progress], so a hero's quicker sweep is drawn as
## quickly. Otherwise a riderless beast stands idle, snorting; a ridden one stands calmly when
## still, walks under a grunt and runs under a hero, at its own speed, which counts movement up or
## down the lane too. Only a grunt's sweep glows, as the hero's axe never does. It keeps no state.
## Presentation only: it reads the beast and [code]Run[/code] and writes nothing back.

## Mirrors the Rust sweep phase that [method Beast.sweep_phase] returns, by value.
enum SweepPhase { NONE = -1, WIND_UP = 0, ACTIVE = 1, RECOVERY = 2 }

## Standing still under a rider, breathing, without the riderless idle's snort.
const STAND := &"stand"
## Striding under a hero, faster than a grunt ever rides it.
const RUN := &"run"
## The roles that loop on their own; the sweep's three parts are scrubbed.
const LOOPS: Array[StringName] = [EnemyAnimator.IDLE, STAND, EnemyAnimator.WALK, RUN]
## The roles of the sweep's parts, in the order of [enum SweepPhase].
const SWEEP_ROLES: Array[StringName] = [
	EnemyAnimator.WIND_UP, EnemyAnimator.STRIKE, EnemyAnimator.RECOVERY]
## Below this speed, in px/s, the beast counts as standing still, as the silhouette did.
const MOVING_SPEED := 1.0

var _beast: Beast
var _config: EnemyVisualConfig


func _init(beast: Beast, config: EnemyVisualConfig) -> void:
	_beast = beast
	_config = config


## The role the beast's state calls for; a sweep wins over moving.
func role(_shown: StringName, _shown_at: float) -> StringName:
	var phase := _beast.sweep_phase()
	if phase >= 0 and phase < SWEEP_ROLES.size():
		return SWEEP_ROLES[phase]
	if _beast.is_idle():
		return EnemyAnimator.IDLE
	if _beast.velocity().length() > MOVING_SPEED:
		return EnemyAnimator.WALK if _beast.is_enemy_ridden() else RUN
	return STAND


func is_loop(wanted: StringName) -> bool:
	return wanted in LOOPS


## How far through its part of the sweep the rider is.
func progress(_wanted: StringName) -> float:
	return _beast.sweep_progress()


## The walk and the run at the beast's own speed, so a planted foot keeps still against the ground;
## everything else at the tuned breathing rate.
func rate(wanted: StringName, length: float) -> float:
	match wanted:
		EnemyAnimator.WALK:
			return _beast.velocity().length() / _config.walk_reference_speed
		RUN:
			return _beast.velocity().length() / _config.run_reference_speed
	return Tuning.breath_rate() * length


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
