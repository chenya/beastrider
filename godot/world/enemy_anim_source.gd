class_name EnemyAnimSource
extends AnimSource
## What a grunt or a brute shows: maps the Rust [Enemy]'s state to the [EnemyAnimator]'s roles
## (M9b; its own class since M9d).
##
## The timed moves (wind-up, strike, recovery, stun, knockdown and death) follow
## [method Enemy.phase_progress]. The walk plays at the enemy's own speed along the lane, backwards
## when it backs away from the hero it faces; slower than
## [member EnemyVisualConfig.walk_min_speed], or moving only up or down the lane, it shuffles in
## the waiting clip. Riding a beast it sits, and leans through the tail sweep. With no hero left to fight
## it stands idle.

## What the enemy is doing; the values of the Rust [code]EnemyState[/code].
enum EnemyState {
	ENTERING = 0,
	WAITING = 1,
	RETREATING = 2,
	APPROACHING = 3,
	WIND_UP = 4,
	ACTIVE = 5,
	RECOVERY = 6,
	HIT_STUN = 7,
	KNOCKED_DOWN = 8,
	DYING = 9,
}

## The roles that loop on their own; every other one is scrubbed to the enemy's progress.
const LOOPS: Array[StringName] = [
	EnemyAnimator.IDLE, EnemyAnimator.WALK, EnemyAnimator.WAITING, EnemyAnimator.RIDE]
const DOWN_ROLES: Array[StringName] = [EnemyAnimator.KNOCKED_DOWN, EnemyAnimator.KNOCKED_AGAIN]
const DEATH_ROLES: Array[StringName] = [EnemyAnimator.DYING, EnemyAnimator.DYING_LYING]
## Parts in a sweep: wind-up, active and recovery.
const SWEEP_PARTS := 3.0
## How far back progress must jump, as a share of the clip, to count as a second knockdown. Only a
## margin against rounding.
const SECOND_KNOCKDOWN_MARGIN := 0.05

var _enemy: Enemy
var _config: EnemyVisualConfig


func _init(enemy: Enemy, config: EnemyVisualConfig) -> void:
	_enemy = enemy
	_config = config


## The role the enemy's state calls for.
func role(shown: StringName, shown_at: float) -> StringName:
	var state := _enemy.state() as EnemyState
	match state:
		EnemyState.KNOCKED_DOWN:
			return _down_role(shown, shown_at)
		EnemyState.DYING:
			return _death_role(shown, shown_at)
	if not Run.is_playing():
		# The rules stop every living enemy where it is; whatever it was doing, it has nobody to
		# do it to.
		return EnemyAnimator.RIDE if _enemy.is_mounted() else EnemyAnimator.IDLE
	if _enemy.is_mounted():
		return EnemyAnimator.RIDE_SWEEP if _is_swinging(state) else EnemyAnimator.RIDE
	match state:
		EnemyState.WIND_UP:
			return EnemyAnimator.WIND_UP
		EnemyState.ACTIVE:
			return EnemyAnimator.STRIKE
		EnemyState.RECOVERY:
			return EnemyAnimator.RECOVERY
		EnemyState.HIT_STUN:
			return EnemyAnimator.HIT_STUN
	if absf(_enemy.velocity().x) >= _config.walk_min_speed:
		return EnemyAnimator.WALK
	return EnemyAnimator.WAITING


## Whether [param wanted] plays on its own.
func is_loop(wanted: StringName) -> bool:
	return wanted in LOOPS


## The knocked-down role: the one showing, unless progress has jumped back, which means the enemy
## was knocked down again. Still lying, it must not fall from standing; nearly up, it must not snap
## flat.
func _down_role(shown: StringName, shown_at: float) -> StringName:
	if not shown in DOWN_ROLES:
		return EnemyAnimator.KNOCKED_DOWN
	if _enemy.phase_progress() < shown_at - SECOND_KNOCKDOWN_MARGIN:
		if shown_at < _config.rise_from:
			return EnemyAnimator.KNOCKED_AGAIN
		return EnemyAnimator.KNOCKED_DOWN
	return shown


## The death role: the one showing, else crumpling, or from the ground if the enemy was lying there.
func _death_role(shown: StringName, shown_at: float) -> StringName:
	if shown in DEATH_ROLES:
		return shown
	if shown in DOWN_ROLES and shown_at < _config.rise_from:
		return EnemyAnimator.DYING_LYING
	return EnemyAnimator.DYING


func _is_swinging(state: EnemyState) -> bool:
	return state in [EnemyState.WIND_UP, EnemyState.ACTIVE, EnemyState.RECOVERY]


## How far through its clip the scrubbed role [param wanted] is, from 0 to 1.
func progress(wanted: StringName) -> float:
	if wanted == EnemyAnimator.RIDE_SWEEP:
		return (float(_enemy.state() - EnemyState.WIND_UP) + _enemy.phase_progress()) / SWEEP_PARTS
	return _enemy.phase_progress()


## Clip seconds per real second for the looping role [param wanted], [param length] seconds long;
## below 0 it plays backwards.
func rate(wanted: StringName, length: float) -> float:
	match wanted:
		EnemyAnimator.WALK:
			return _enemy.velocity().x * _enemy.facing_x() / _config.walk_reference_speed
		EnemyAnimator.WAITING:
			if _config.walk_min_speed <= 0.0:
				return 1.0
			return maxf(_enemy.velocity().length() / _config.walk_min_speed, 1.0)
	return Tuning.breath_rate() * length


## How far through its wind-up the enemy is. When the run ends, an enemy is stopped in its wind-up
## for good, so it must not glow on.
func telegraph_progress() -> float:
	if _enemy.state() != EnemyState.WIND_UP or not Run.is_playing():
		return NO_TELEGRAPH
	return _enemy.phase_progress()


func instance_id() -> int:
	return _enemy.get_instance_id()
