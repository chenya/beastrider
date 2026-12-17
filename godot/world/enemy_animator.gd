class_name EnemyAnimator
extends Node
## Poses any painted enemy's cutout from its fighter's own state, every physics step, and never the
## other way round (M9b).
##
## A child of the fighter's [code]Body[/code], whose script gives it an [AnimSource] and calls
## [method pose] once per physics step, right after the fighter's own step. The source knows the
## fighter's class and answers what to show; this core knows only clips, so every class shares it
## (M9d). Everything about one character is in its [EnemyVisualConfig]. The timed moves are scrubbed:
## each step the clip is set to [method AnimSource.progress], so it lasts exactly as long as the
## rules say, at any tuned time, and holds still whenever the fighter does. The other moves loop at
## [method AnimSource.rate].
##
## While the fighter winds up it also lights the pieces in [member EnemyVisualConfig.glow_pieces]:
## each gets a second, added sprite of the same painting in the tuned telegraph colour, all drawn
## with one shared material. The glow swells over the first [code]look.telegraph_glow_ramp[/code] of
## the wind-up, holds, and is gone the step the blow can land or the wind-up is broken off.
##
## It keeps no record of what the fighter was doing: the source is told what the [AnimationPlayer]
## is already showing. Loops blend into each other over [code]animation.blend_time[/code];
## everything else cuts. Presentation only: it reads the source, [code]Run[/code],
## [code]HitStop[/code] and [code]Tuning[/code] and writes nothing back.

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

## What the fighter is doing. Its body sets it before the first [method pose]; without one nothing
## is shown.
var source: AnimSource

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


## Shows the pose and the glow for this step, [param delta] seconds after the last.
func pose(delta: float) -> void:
	if source == null:
		return
	_glow_level = _glow_for(source.telegraph_progress())
	_show_glow()
	_show_clip(delta)


## How strongly the telegraph glows now, from 0 to 1, whether or not a flash hides it.
func glow_level() -> float:
	return _glow_level


## Hides the glow while [param hidden], so the white hit flash covers every piece alike.
func set_glow_hidden(hidden: bool) -> void:
	_glow_hidden = hidden
	_show_glow()


## Poses the cutout, [param delta] seconds after the last step.
func _show_clip(delta: float) -> void:
	var shown := _shown_role()
	var role := source.role(shown, _shown_at() if shown != &"" else 0.0)
	var clip := _clip_for(role)
	if clip == &"":
		return
	if clip != _player.current_animation:
		_start(clip, role)
	var length := _player.get_animation(clip).length
	if not source.is_loop(role):
		_player.seek(minf(source.progress(role), SCRUB_END) * length, true)
		return
	if HitStop.is_frozen() or Run.is_cast_frozen():
		return
	_advance(delta * source.rate(role, length), length)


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


## Switches to [param clip]. A loop starts at a point of its own for each fighter, so a crowd never
## moves in step.
func _start(clip: StringName, role: StringName) -> void:
	var settling := source.is_loop(role) and source.is_loop(_shown_role())
	_player.play(clip, Tuning.blend_time() if settling else 0.0)
	if source.is_loop(role):
		var share := float(hash(source.instance_id()) % OFFSET_STEPS) / OFFSET_STEPS
		_player.seek(share * _player.get_animation(clip).length)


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


## How strongly the telegraph should glow, from 0 to 1, [param progress] through a wind-up.
func _glow_for(progress: float) -> float:
	if progress == AnimSource.NO_TELEGRAPH:
		return 0.0
	var ramp: float = Tuning.telegraph_glow_ramp()
	return 1.0 if ramp <= 0.0 else minf(progress / ramp, 1.0)


## Puts the current level on every glow, in the tuned colour and strength.
func _show_glow() -> void:
	var lit := _glow_level > 0.0 and not _glow_hidden
	var colour: Color = Tuning.telegraph_glow_color() * Tuning.telegraph_glow_strength()
	colour.a = _glow_level
	for glow: Sprite2D in _glows:
		glow.visible = lit
		glow.self_modulate = colour
