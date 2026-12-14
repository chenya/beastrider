class_name EnemyAnimator
extends Node
## Poses any painted enemy's cutout from the enemy's own state, every physics step, and never the
## other way round (M9b).
##
## A child of the enemy's [code]Body[/code]; [code]painted_enemy_body.gd[/code] calls
## [method pose] once per physics step, right after the enemy's own step. Everything about one
## character is in its [EnemyVisualConfig]. The timed moves (wind-up, strike, recovery, stun,
## knockdown and death) are scrubbed: each step the clip is set to [method Enemy.phase_progress], so
## it lasts exactly as long as the rules say, at any tuned time, and holds still whenever the enemy
## does. The walk plays at the enemy's own speed along the lane, backwards when it backs away from
## the hero it faces; slower than [member EnemyVisualConfig.walk_min_speed], or moving only up or
## down the lane, it shuffles in the waiting clip. Riding a beast it sits, and leans through the tail
## sweep. With no hero left to fight it stands idle.
##
## While the enemy winds up it also lights the pieces in [member EnemyVisualConfig.glow_pieces]: each
## gets a second, added sprite of the same painting in the tuned telegraph colour, all drawn with one
## shared material. The glow swells over the first [code]look.telegraph_glow_ramp[/code] of the
## wind-up, holds, and is gone the step the blow can land or the wind-up is broken off.
##
## It keeps no record of what the enemy was doing: where that matters (a second knockdown, or a death
## on the ground) it looks at what the [AnimationPlayer] is already showing. Loops blend into each
## other over [code]animation.blend_time[/code]; everything else cuts. Presentation only: it reads
## the enemy, [code]Run[/code], [code]HitStop[/code] and [code]Tuning[/code] and writes nothing back.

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

## The roles a clip can play; [member EnemyVisualConfig.clips] names the clip for each.
## Standing with nobody left to fight.
const IDLE := &"idle"
## Walking at the enemy's own speed.
const WALK := &"walk"
## Waiting for a turn, weapon ready; also the shuffle.
const WAITING := &"waiting"
## The swing's three parts.
const WIND_UP := &"wind_up"
const STRIKE := &"strike"
const RECOVERY := &"recovery"
## The stagger after a blow.
const HIT_STUN := &"hit_stun"
## Falling, lying and getting up; and the same for an enemy that was already lying.
const KNOCKED_DOWN := &"knocked_down"
const KNOCKED_AGAIN := &"knocked_again"
## Crumpling; and the same for an enemy that was lying.
const DYING := &"dying"
const DYING_LYING := &"dying_lying"
## Riding a beast; and leaning through its tail sweep, one timeline across the three parts.
const RIDE := &"ride"
const RIDE_SWEEP := &"ride_sweep"

## The roles that loop on their own; every other one is scrubbed to the enemy's progress.
const LOOPS: Array[StringName] = [IDLE, WALK, WAITING, RIDE]
const DOWN_ROLES: Array[StringName] = [KNOCKED_DOWN, KNOCKED_AGAIN]
const DEATH_ROLES: Array[StringName] = [DYING, DYING_LYING]
## Parts in a sweep: wind-up, active and recovery.
const SWEEP_PARTS := 3.0
## How far back progress must jump, as a share of the clip, to count as a second knockdown. Only a
## margin against rounding.
const SECOND_KNOCKDOWN_MARGIN := 0.05
## The last point of a clip that is scrubbed to, as a share of it: just short of its end, where the
## player would count it as finished and forget it.
const SCRUB_END := 0.9999
## Steps in the spread of starting points of the looping clips.
const OFFSET_STEPS := 997
## The material every enemy's glow is drawn with: added to what is behind it, whatever the light.
const GLOW_MATERIAL := preload("res://world/telegraph_glow.tres")
## The name of a glow's sprite, under the painting it lights.
const GLOW_NAME := &"Glow"

## The character's clips, speeds and glowing pieces.
@export var config: EnemyVisualConfig

var _player: AnimationPlayer
var _glows: Array[Sprite2D] = []
var _glow_level := 0.0
var _glow_hidden := false


func _ready() -> void:
	_player = get_node(config.player_path) as AnimationPlayer
	_player.callback_mode_process = AnimationMixer.ANIMATION_CALLBACK_MODE_PROCESS_MANUAL
	# The body is ready after its children and takes every sprite it finds then for a piece; the
	# glows come after that.
	get_parent().ready.connect(_make_glows, CONNECT_ONE_SHOT)


## Shows the pose and the glow for [param enemy]'s state this step, [param delta] seconds after the
## last.
func pose(enemy: Enemy, delta: float) -> void:
	_glow_level = _glow_for(enemy)
	_show_glow()
	_show_clip(enemy, delta)


## How strongly the telegraph glows now, from 0 to 1, whether or not a flash hides it.
func glow_level() -> float:
	return _glow_level


## Hides the glow while [param hidden], so the white hit flash covers every piece alike.
func set_glow_hidden(hidden: bool) -> void:
	_glow_hidden = hidden
	_show_glow()


## Poses the cutout for [param enemy]'s state, [param delta] seconds after the last step.
func _show_clip(enemy: Enemy, delta: float) -> void:
	var role := _role_for(enemy)
	var clip := _clip_for(role)
	if clip == &"":
		return
	if clip != _player.current_animation:
		_start(clip, role, enemy)
	var length := _player.get_animation(clip).length
	if not role in LOOPS:
		_player.seek(minf(_scrub_to(role, enemy), SCRUB_END) * length, true)
		return
	if HitStop.is_frozen() or Run.is_cast_frozen():
		return
	_advance(delta * _rate(role, length, enemy), length)


## The role [param enemy]'s state calls for.
func _role_for(enemy: Enemy) -> StringName:
	var state := enemy.state() as EnemyState
	match state:
		EnemyState.KNOCKED_DOWN:
			return _down_role(enemy)
		EnemyState.DYING:
			return _death_role()
	if not Run.is_playing():
		# The rules stop every living enemy where it is; whatever it was doing, it has nobody to
		# do it to.
		return RIDE if enemy.is_mounted() else IDLE
	if enemy.is_mounted():
		return RIDE_SWEEP if _is_swinging(state) else RIDE
	match state:
		EnemyState.WIND_UP:
			return WIND_UP
		EnemyState.ACTIVE:
			return STRIKE
		EnemyState.RECOVERY:
			return RECOVERY
		EnemyState.HIT_STUN:
			return HIT_STUN
	return WALK if absf(enemy.velocity().x) >= config.walk_min_speed else WAITING


## The knocked-down role: the one showing, unless progress has jumped back, which means the enemy was
## knocked down again. Still lying, it must not fall from standing; nearly up, it must not snap flat.
func _down_role(enemy: Enemy) -> StringName:
	var shown := _shown_role()
	if not shown in DOWN_ROLES:
		return KNOCKED_DOWN
	var at := _shown_at()
	if enemy.phase_progress() < at - SECOND_KNOCKDOWN_MARGIN:
		return KNOCKED_AGAIN if at < config.rise_from else KNOCKED_DOWN
	return shown


## The death role: the one showing, else crumpling, or from the ground if the enemy was lying there.
func _death_role() -> StringName:
	var shown := _shown_role()
	if shown in DEATH_ROLES:
		return shown
	if shown in DOWN_ROLES and _shown_at() < config.rise_from:
		return DYING_LYING
	return DYING


func _is_swinging(state: EnemyState) -> bool:
	return state in [EnemyState.WIND_UP, EnemyState.ACTIVE, EnemyState.RECOVERY]


## The clip for [param role]: its own if the library has it, else idle's, else none, so the game stays
## playable while clips are added.
func _clip_for(role: StringName) -> StringName:
	for wanted: StringName in [role, IDLE]:
		var clip: StringName = config.clips.get(wanted, &"")
		if clip != &"" and _player.has_animation(clip):
			return clip
	return &""


## The role of the clip showing now; empty if none is.
func _shown_role() -> StringName:
	var clip := StringName(_player.current_animation)
	if clip == &"":
		return &""
	for role: StringName in config.clips:
		if config.clips[role] == clip:
			return role
	return &""


## How far through the clip showing now the player is, from 0 to 1.
func _shown_at() -> float:
	return _player.current_animation_position / _player.current_animation_length


## Switches to [param clip]. A loop starts at a point of its own for each enemy, so a crowd never
## moves in step.
func _start(clip: StringName, role: StringName, enemy: Enemy) -> void:
	var settling := role in LOOPS and _shown_role() in LOOPS
	_player.play(clip, Tuning.blend_time() if settling else 0.0)
	if role in LOOPS:
		var share := float(hash(enemy.get_instance_id()) % OFFSET_STEPS) / OFFSET_STEPS
		_player.seek(share * _player.get_animation(clip).length)


## How far through its clip a scrubbed [param role] is, from 0 to 1.
func _scrub_to(role: StringName, enemy: Enemy) -> float:
	if role == RIDE_SWEEP:
		return (float(enemy.state() - EnemyState.WIND_UP) + enemy.phase_progress()) / SWEEP_PARTS
	return enemy.phase_progress()


## Clip seconds per real second for a looping [param role], [param length] seconds long; below 0 it
## plays backwards.
func _rate(role: StringName, length: float, enemy: Enemy) -> float:
	match role:
		WALK:
			return enemy.velocity().x * enemy.facing_x() / config.walk_reference_speed
		WAITING:
			if config.walk_min_speed <= 0.0:
				return 1.0
			return maxf(enemy.velocity().length() / config.walk_min_speed, 1.0)
	return Tuning.breath_rate() * length


## Moves a loop [param length] seconds long on by [param step] seconds, which may be negative.
func _advance(step: float, length: float) -> void:
	if _player.current_animation_position + step < 0.0:
		_player.seek(fposmod(_player.current_animation_position + step, length), true)
	else:
		_player.advance(step)


## Adds a glow over the painting of each glowing piece.
func _make_glows() -> void:
	for pivot: NodePath in config.glow_pieces:
		var art := get_parent().get_node(pivot).get_node(NodePath(PaintedLook.ART_NAME)) as Sprite2D
		var glow := Sprite2D.new()
		glow.name = GLOW_NAME
		glow.texture = art.texture
		glow.centered = art.centered
		glow.offset = art.offset
		glow.texture_filter = art.texture_filter
		glow.material = GLOW_MATERIAL
		glow.visible = false
		art.add_child(glow)
		_glows.append(glow)


## How strongly [param enemy]'s telegraph should glow, from 0 to 1. When the run ends, an enemy is
## stopped in its wind-up for good, so it must not glow on.
func _glow_for(enemy: Enemy) -> float:
	if enemy.state() != EnemyState.WIND_UP or not Run.is_playing():
		return 0.0
	var ramp: float = Tuning.telegraph_glow_ramp()
	return 1.0 if ramp <= 0.0 else minf(enemy.phase_progress() / ramp, 1.0)


## Puts the current level on every glow, in the tuned colour and strength.
func _show_glow() -> void:
	var lit := _glow_level > 0.0 and not _glow_hidden
	var colour: Color = Tuning.telegraph_glow_color() * Tuning.telegraph_glow_strength()
	colour.a = _glow_level
	for glow: Sprite2D in _glows:
		glow.visible = lit
		glow.self_modulate = colour
