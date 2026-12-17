class_name AnimSource
extends RefCounted
## What an [EnemyAnimator] asks about its fighter, each physics step: the clip to show, how far
## through it, and whether a wind-up should glow (M9d).
##
## One small class per Rust fighter class extends this and maps that class's own modes; the animator
## stays the same for all of them. These answers are the safe ones: standing idle, nothing glowing.
## A source keeps no state of its own and never touches the [AnimationPlayer] or a sprite.
## Presentation only: it reads and writes nothing back.

## The answer of [method telegraph_progress] when no wind-up is shown.
const NO_TELEGRAPH := -1.0


## The role to show, given the role showing now (empty if none) and how far through its clip it is,
## from 0 to 1.
func role(_shown: StringName, _shown_at: float) -> StringName:
	return EnemyAnimator.IDLE


## Whether [param wanted] plays on its own, or is set to [method progress] every step.
func is_loop(wanted: StringName) -> bool:
	return wanted == EnemyAnimator.IDLE


## How far through its clip a role that does not loop is, from 0 to 1.
func progress(_wanted: StringName) -> float:
	return 0.0


## Clip seconds per real second for a looping role whose clip is [param length] seconds long; below
## 0 it plays backwards.
func rate(_wanted: StringName, length: float) -> float:
	return Tuning.breath_rate() * length


## How far through a wind-up the fighter is, from 0 to 1, or [constant NO_TELEGRAPH].
func telegraph_progress() -> float:
	return NO_TELEGRAPH


## The fighter's own number, which decides where its loops start.
func instance_id() -> int:
	return get_instance_id()
