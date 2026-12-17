class_name BossAnimSource
extends AnimSource
## What the Ash Warlord shows: maps the Rust [Boss]'s exact mode to the [EnemyAnimator]'s roles
## (M9d).
##
## Everything with a length of its own (the Cleave's parts, the Charge's warning and stagger, the
## recoil, the phase shift, the summoning and the death) follows [method Boss.mode_progress]. The
## rest loops: walking and backing off at the boss's own speed, the run at the Charge's, small steps
## while it lines up or moves only up or down the lane, and a slow breath while it decides. With no
## hero left to fight it stands idle.
## Only the Cleave's and the Charge's warnings report a wind-up to glow with: the phase shift also
## raises [method Boss.telegraph], and summoning hurts nobody.

## What the boss is doing; the values of the Rust [code]BossAction[/code].
enum BossAction {
	ENTERING = 0,
	DECIDING = 1,
	APPROACHING = 2,
	CLEAVE_WIND_UP = 3,
	CLEAVE_ACTIVE = 4,
	CLEAVE_RECOVERY = 5,
	CHARGE_BACK_OFF = 6,
	CHARGE_ALIGN = 7,
	CHARGE_WIND_UP = 8,
	CHARGING = 9,
	CHARGE_STUNNED = 10,
	STUNNED = 11,
	PHASE_SHIFT = 12,
	SUMMON = 13,
	DYING = 14,
}

## The roles only the Warlord plays; the rest are the [EnemyAnimator]'s.
## Backing off to the edge before a Charge, at the walk's ground speed.
const BACK_OFF := &"back_off"
## Small steps into line with its target, its direction not yet fixed.
const ALIGN := &"align"
## The Charge: its warning, its run and the stagger at the far edge.
const CHARGE_WIND_UP := &"charge_wind_up"
const RUN := &"run"
const CHARGE_STAGGER := &"charge_stagger"
## The shift into phase two.
const PHASE_SHIFT := &"phase_shift"
## Calling grunts.
const SUMMON := &"summon"

## The roles that loop on their own; every other one is scrubbed to the boss's progress.
const LOOPS: Array[StringName] = [
	EnemyAnimator.IDLE, EnemyAnimator.WALK, EnemyAnimator.WAITING, BACK_OFF, ALIGN, RUN]
## The role of each action, but for approaching, which depends on the boss's speed.
const ROLES: Dictionary[BossAction, StringName] = {
	BossAction.ENTERING: EnemyAnimator.WALK,
	BossAction.DECIDING: EnemyAnimator.IDLE,
	BossAction.CLEAVE_WIND_UP: EnemyAnimator.WIND_UP,
	BossAction.CLEAVE_ACTIVE: EnemyAnimator.STRIKE,
	BossAction.CLEAVE_RECOVERY: EnemyAnimator.RECOVERY,
	BossAction.CHARGE_BACK_OFF: BACK_OFF,
	BossAction.CHARGE_ALIGN: ALIGN,
	BossAction.CHARGE_WIND_UP: CHARGE_WIND_UP,
	BossAction.CHARGING: RUN,
	BossAction.CHARGE_STUNNED: CHARGE_STAGGER,
	BossAction.STUNNED: EnemyAnimator.HIT_STUN,
	BossAction.PHASE_SHIFT: PHASE_SHIFT,
	BossAction.SUMMON: SUMMON,
	BossAction.DYING: EnemyAnimator.DYING,
}

var _boss: Boss
var _config: EnemyVisualConfig


func _init(boss: Boss, config: EnemyVisualConfig) -> void:
	_boss = boss
	_config = config


func role(_shown: StringName, _shown_at: float) -> StringName:
	var action := _boss.mode() as BossAction
	if action == BossAction.DYING:
		return EnemyAnimator.DYING
	if not Run.is_playing():
		# The rules stop it where it is; whatever it was doing, it has nobody to do it to.
		return EnemyAnimator.IDLE
	if action == BossAction.APPROACHING:
		if absf(_boss.velocity().x) >= _config.walk_min_speed:
			return EnemyAnimator.WALK
		return EnemyAnimator.WAITING
	return ROLES[action]


func is_loop(wanted: StringName) -> bool:
	return wanted in LOOPS


func progress(_wanted: StringName) -> float:
	return _boss.mode_progress()


func rate(wanted: StringName, length: float) -> float:
	var forward := _boss.velocity().x * _boss.facing_x()
	match wanted:
		EnemyAnimator.WALK, BACK_OFF:
			return forward / _config.walk_reference_speed
		RUN:
			return forward / _config.run_reference_speed
		EnemyAnimator.WAITING, ALIGN:
			if _config.walk_min_speed <= 0.0:
				return 1.0
			return maxf(_boss.velocity().length() / _config.walk_min_speed, 1.0)
	return Tuning.breath_rate() * length


## How far through a warning the boss is. When the run ends it is stopped in it for good, so it must
## not glow on.
func telegraph_progress() -> float:
	var action := _boss.mode() as BossAction
	if not Run.is_playing():
		return NO_TELEGRAPH
	if action in [BossAction.CLEAVE_WIND_UP, BossAction.CHARGE_WIND_UP]:
		return _boss.mode_progress()
	return NO_TELEGRAPH


func instance_id() -> int:
	return _boss.get_instance_id()
