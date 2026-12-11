class_name HeroAnimator
extends AnimationPlayer
## Poses the hero's cutout from the hero's own state, every frame, and never the other way round.
##
## A child of the hero's [code]Body[/code], with its callback mode set to manual: nothing moves the
## animation but [method pose], which [code]hero_body.gd[/code] calls once per physics step, right
## after the hero's own step, so the stride keeps pace with the movement; the rims follow the
## pieces each frame. The timed moves (wind-up, strike, recovery, both staggers, the cast)
## are scrubbed: each frame the clip is set to the hero's [method Hero.phase_progress], so it
## lasts exactly as long as the rules say, at any tuned time, and holds still whenever the hero
## does (the impact freeze). Standing breathes at [code]animation.breath_rate[/code]; walking
## strides at the hero's own speed over [code]animation.stride_length[/code], measured along the
## lane when it moves along it at all (so a planted foot stays put on diagonals too) and up or down
## it otherwise; the fall plays once and holds, and a revived hero (M7) gets up by the fall played
## backwards. Every change of clip cuts on the frame the state changes, except settling from a
## walk into standing, which blends over [code]animation.blend_time[/code]. Presentation only: it
## reads the hero and [code]Tuning[/code] and writes nothing back. A clip that is missing falls
## back to [code]idle[/code], so the game stays playable while clips are added. Riding a beast
## (M8), the hero sits in [code]ride[/code] (breathing like standing) and leans through the tail
## sweep in [code]lean[/code], scrubbed across the whole sweep.

## What the hero is doing; the values of the Rust [code]HeroState[/code].
enum HeroState { FREE = 0, ATTACKING = 1, HIT_STUN = 2, CASTING = 3, DEAD = 4 }
## The part of the swing; the values of the Rust [code]HeroAttackPhase[/code].
enum HeroAttackPhase { WIND_UP = 0, ACTIVE = 1, RECOVERY = 2 }

## Standing: one slow breath per loop.
const IDLE := &"idle"
## Walking: [constant STEPS_PER_WALK_LOOP] steps per loop.
const WALK := &"walk"
## The swing's three parts, on 1-second timelines scrubbed by the phase's progress.
const WIND_UP := &"wind_up"
const STRIKE := &"strike"
const RECOVERY := &"recovery"
## The stagger after a blow from the front, and after one from behind.
const HIT_STUN := &"hit_stun"
const HIT_STUN_BEHIND := &"hit_stun_behind"
## Raising the axe overhead until the spell's impact.
const CAST := &"cast"
## The fall; played once, then held.
const DEATH := &"death"
## Riding a beast: seated, breathing like standing (M8).
const RIDE := &"ride"
## Riding through the tail sweep: one 1-second timeline across its three parts (M8).
const LEAN := &"lean"
## Steps the walk clip takes in one loop.
const STEPS_PER_WALK_LOOP := 2.0
## Below this speed, in px/s, the hero counts as standing.
const STANDING_SPEED := 1.0

# Seconds of the getting-up left: the fall clip played backwards after a revive.
var _rise_left := 0.0


func _ready() -> void:
	callback_mode_process = AnimationMixer.ANIMATION_CALLBACK_MODE_PROCESS_MANUAL


## Starts the getting-up: the fall clip played backwards, from where it lies to standing.
func rise() -> void:
	_rise_left = get_animation(DEATH).length if has_animation(DEATH) else 0.0


## Whether the fall is still playing (it has not reached its last frame yet).
func is_falling() -> bool:
	if assigned_animation != DEATH or _rise_left > 0.0 or not is_playing():
		return false
	return current_animation_position < current_animation_length


## Shows the pose for [param hero]'s state this step, [param delta] seconds after the last.
func pose(hero: Hero, delta: float) -> void:
	if _rise_left > 0.0:
		_get_up(delta)
		return
	var clip := _available(_clip_for(hero))
	if clip == &"":
		return
	if clip != assigned_animation:
		var settling := clip == IDLE and assigned_animation == WALK
		play(clip, Tuning.blend_time() if settling else 0.0)
	if clip == LEAN:
		seek(_sweep_progress(hero) * get_animation(clip).length, true)
		return
	if _is_scrubbed(clip):
		seek(hero.phase_progress() * get_animation(clip).length, true)
		return
	if HitStop.is_frozen():
		return
	advance(delta * _rate(clip, hero))


## The clip [param hero]'s state calls for.
func _clip_for(hero: Hero) -> StringName:
	if hero.is_mounted():
		# A rider is never stunned or fallen: the blow that would do it throws them off first.
		match hero.state() as HeroState:
			HeroState.ATTACKING:
				return LEAN
			HeroState.CASTING:
				return CAST
		return RIDE
	match hero.state() as HeroState:
		HeroState.ATTACKING:
			match hero.attack_phase() as HeroAttackPhase:
				HeroAttackPhase.WIND_UP:
					return WIND_UP
				HeroAttackPhase.ACTIVE:
					return STRIKE
				HeroAttackPhase.RECOVERY:
					return RECOVERY
		HeroState.HIT_STUN:
			return HIT_STUN_BEHIND if hero.is_stunned_from_behind() else HIT_STUN
		HeroState.CASTING:
			return CAST
		HeroState.DEAD:
			return DEATH
	return WALK if hero.velocity().length() > STANDING_SPEED else IDLE


## One step of the getting-up: the fall clip, held at its time left, so it runs backwards.
func _get_up(delta: float) -> void:
	if assigned_animation != DEATH:
		play(DEATH)
	if not HitStop.is_frozen():
		_rise_left = maxf(_rise_left - delta, 0.0)
	seek(_rise_left, true)


## [param wanted] if the library has it, else [constant IDLE], else nothing.
func _available(wanted: StringName) -> StringName:
	if has_animation(wanted):
		return wanted
	if has_animation(IDLE):
		return IDLE
	return &""


## Whether [param clip] follows the hero's progress rather than playing on its own.
func _is_scrubbed(clip: StringName) -> bool:
	return clip in [WIND_UP, STRIKE, RECOVERY, HIT_STUN, HIT_STUN_BEHIND, CAST]


## Clip seconds per real second for a clip that plays on its own; 0 holds it (no tuning yet).
func _rate(clip: StringName, hero: Hero) -> float:
	var length := get_animation(clip).length
	match clip:
		IDLE, RIDE:
			return Tuning.breath_rate() * length
		WALK:
			var stride: float = Tuning.stride_length()
			if stride <= 0.0:
				return 0.0
			return _stride_speed(hero.velocity()) / stride / STEPS_PER_WALK_LOOP * length
	return 1.0


## How far through the whole tail sweep [param hero] is, 0 to 1: each of its three parts a third.
func _sweep_progress(hero: Hero) -> float:
	return (float(hero.attack_phase()) + hero.phase_progress()) / 3.0


## The speed the stride follows: the larger of the along-the-lane and up-or-down speeds. Along the
## lane or on a diagonal it is the along-the-lane speed (the tuned diagonal is faster across than
## up), so a planted foot keeps still against the ground; straight up or down it is that speed.
func _stride_speed(velocity: Vector2) -> float:
	return maxf(absf(velocity.x), absf(velocity.y))
