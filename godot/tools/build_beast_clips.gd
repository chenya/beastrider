extends SceneTree
## Builds the beast's clips (M9e) from poses, and saves them as
## [code]world/beast_clips.tres[/code]. Made from [code]build_warlord_clips.gd[/code], for a
## two-legged reptile with bird-like legs and a tail in five pieces.
##
## Run headless:
## [codeblock]
## godot --headless --path godot -s res://tools/build_beast_clips.gd
## [/codeblock]
## To change an animation, change its poses here and run this again: the saved clips have a key on
## every pivot at every step, so they are not practical to edit by hand, and a hand edit is lost on
## the next run. Another path after [code]--[/code] saves there instead, to compare first.
##
## The rig is read from [code]world/beast.tscn[/code] as placed, so the standing hip height and
## every joint are the scene's own. A pose names where each ankle is along the ground and how high
## its sole is lifted, and how its foot is tipped; the thigh and shin are worked out to reach the
## ankle, the knee bending forward, and a planted foot lies flat, so its sole stays on the bottom
## of the box. The clips also key [code]Shape/Bob[/code], a share of the bob from 0 to -1, which
## the body raises the whole drawing by; a planted ankle is set lower by the same share of the
## tuned bob, so its sole stays on the ground at the bob the tuning file holds when this is run.
## The walk's and the run's speeds are printed; [code]world/beast_visual.tres[/code] must hold the
## same numbers. This script changes nothing but the clips. Not part of the game: the release
## export leaves [code]tools/[/code] out.

const OUTPUT := "res://world/beast_clips.tres"
const SCENE := "res://world/beast.tscn"
const TUNING := "res://data/tuning.json"
const SHAPE := "Body/Shape/"

## The property that turns the whole drawing round.
const TURN := "Shape:scale"
## The animated properties, in the order [method _tracks] gives their values.
const TRACKS: Array[String] = [
	TURN,
	"Shape/Bob:position:y",
	"Shape/Hips:position",
	"Shape/Hips:rotation",
	"Shape/Hips/Torso:rotation",
	"Shape/Hips/Torso/Neck:rotation",
	"Shape/Hips/Torso/Neck/Head:rotation",
	"Shape/Hips/Torso/ForelimbNear:rotation",
	"Shape/Hips/Torso/ForelimbFar:rotation",
	"Shape/Hips/Torso/TailBase:rotation",
	"Shape/Hips/Torso/TailBase/TailUpper:rotation",
	"Shape/Hips/Torso/TailBase/TailUpper/TailMid:rotation",
	"Shape/Hips/Torso/TailBase/TailUpper/TailMid/TailLower:rotation",
	"Shape/Hips/Torso/TailBase/TailUpper/TailMid/TailLower/TailTip:rotation",
	"Shape/Hips/LegNear:rotation",
	"Shape/Hips/LegNear/ShinNear:rotation",
	"Shape/Hips/LegNear/ShinNear/FootNear:rotation",
	"Shape/Hips/LegFar:rotation",
	"Shape/Hips/LegFar/ShinFar:rotation",
	"Shape/Hips/LegFar/ShinFar/FootFar:rotation",
]
## Each leg's pivots under the hips: thigh, shin and foot.
const LEG_PATHS := {
	"near": ["Hips/LegNear", "Hips/LegNear/ShinNear", "Hips/LegNear/ShinNear/FootNear"],
	"far": ["Hips/LegFar", "Hips/LegFar/ShinFar", "Hips/LegFar/ShinFar/FootFar"],
}

## A gait: one cycle's length in seconds, the share of it a foot is planted, how far the planted
## foot moves back and how high the other's sole is lifted, in px.
const WALK := {"cycle": 0.56, "stance": 0.6, "travel": 57.12, "lift": 9.0}
const RUN := {"cycle": 0.5, "stance": 0.38, "travel": 72.2, "lift": 17.0}
## Stepping in place, moving only up or down the lane: no travel, so a foot comes down where it
## rose.
const MARCH := {"cycle": 0.56, "stance": 0.6, "travel": 0.0, "lift": 8.0}
## How far out of reach an ankle may be before it is reported, in px.
const REACH_SLACK := 0.1
## The narrowest the beast is drawn while it turns round, so it is never edge-on and gone.
const NARROWEST := 0.3

## How a pose is reached from the one before it.
const EVEN := &"even"
const SMOOTH := &"smooth"
const FAST_START := &"fast_start"
const SLOW_START := &"slow_start"

## Every value a pose can set: the hips' shift ([code]x[/code], [code]y[/code], down is positive);
## which way it is turned, from 1 as it faces to -1 right round; turns of the hips, torso, neck,
## head and forelimbs, and of the tail's five pieces, each from the one before, in radians,
## positive turning the tip up; the bob as a share, 0 to 1; and each ankle's place along the ground
## (from the body's centre) with its sole's height above the ground, and how its foot is tipped,
## positive turning the toes down. Feet at [code]null[/code] stand where they are painted.
const REST := {
	"x": 0.0, "y": 0.0, "turn": 1.0, "hips": 0.0, "torso": 0.0, "neck": 0.0, "head": 0.0, "fore": 0.0,
	"tail": [0.0, 0.0, 0.0, 0.0, 0.0], "bob": 0.0,
	"near_foot": null, "near_tip": 0.0, "far_foot": null, "far_tip": 0.0,
}
## The tail coiled up behind, the feet planted and the head low, at the end of the wind-up.
const DRAWN := {
	"y": 6.0, "torso": 0.05, "neck": 0.06, "head": 0.06, "fore": 0.25,
	"tail": [0.3, 0.34, 0.34, 0.32, 0.3],
}
## Turned right round, the tail at full stretch where the beast was facing.
const LASH := {
	"y": 4.0, "turn": -1.0, "torso": -0.03, "neck": -0.04, "head": 0.05, "fore": -0.2,
	"tail": [0.1, 0.12, -0.05, -0.2, -0.32],
}
## The tail's weight carrying it on and down after the lash.
const SPENT := {
	"y": 4.0, "turn": -1.0, "torso": -0.02, "neck": 0.0, "head": 0.05, "fore": -0.1,
	"tail": [-0.12, -0.08, 0.0, 0.04, 0.06],
}

var _library := AnimationLibrary.new()
## The rig as placed: each pivot's position under its parent, from the scene.
var _rig := {}
## The bob the tuning file holds, in px.
var _bob := 0.0


func _initialize() -> void:
	var arguments := OS.get_cmdline_user_args()
	var output := arguments[0] if arguments.size() > 0 else OUTPUT
	if not _read_rig() or not _read_bob():
		quit(1)
		return
	_build_moving()
	_build_sweep()
	var error := ResourceSaver.save(_library, output)
	if error != OK:
		push_error("cannot save %s: %s" % [output, error_string(error)])
		quit(1)
		return
	print("saved %d clips to %s" % [_library.get_animation_list().size(), output])
	print("hips %.2f above the feet; bob %.1f px" % [-_pos("Hips").y, _bob])
	print("walk_reference_speed: %.1f" % _ground_speed(WALK))
	print("run_reference_speed: %.1f" % _ground_speed(RUN))
	quit()


## Reads every pivot's position under [code]Body/Shape[/code] from the scene's stored data, without
## running its scripts.
func _read_rig() -> bool:
	var state := (load(SCENE) as PackedScene).get_state()
	for index: int in state.get_node_count():
		var path := String(state.get_node_path(index)).trim_prefix("./")
		if not path.begins_with(SHAPE):
			continue
		for property: int in state.get_node_property_count(index):
			if state.get_node_property_name(index, property) == &"position":
				_rig[path.trim_prefix(SHAPE)] = state.get_node_property_value(index, property)
	for side: String in LEG_PATHS:
		for path: String in LEG_PATHS[side]:
			if not _rig.has(path):
				push_error("%s has no %s" % [SCENE, path])
				return false
	if not _rig.has("Hips"):
		push_error("%s has no Shape/Hips" % SCENE)
		return false
	return true


func _read_bob() -> bool:
	var data: Variant = JSON.parse_string(FileAccess.get_file_as_string(TUNING))
	if not data is Dictionary or not data.get("beast", {}).has("bob_amount"):
		push_error("no beast.bob_amount in %s" % TUNING)
		return false
	_bob = float(data["beast"]["bob_amount"])
	return true


func _pos(path: String) -> Vector2:
	return _rig[path]


func _build_moving() -> void:
	_add_clip(&"beast_idle", 4.0, 80, true, _idle)
	_add_clip(&"beast_stand", 2.4, 48, true, _stand)
	_add_clip(&"beast_walk", WALK["cycle"], 42, true, _walk)
	_add_clip(&"beast_run", RUN["cycle"], 30, true, _run)
	_add_clip(&"beast_march", MARCH["cycle"], 42, true, _march)


## The sweep is a spin: the tail coils behind, the beast turns right round so the tail lashes out in
## front of it, and it turns back. The turn is the wind-up's last part, so the tail is arriving
## where the beast faced when the blow can first land. The rider turns with it (see [RiderSeat]).
func _build_sweep() -> void:
	var arriving := _pose(LASH, {"turn": -0.9, "tail": [0.18, 0.18, 0.1, 0.06, 0.06]})
	var whirl := _pose(DRAWN, {"turn": 0.3, "tail": [0.22, 0.24, 0.28, 0.32, 0.36]})
	var wind_up: Array[Array] = [
		[0.0, {}, EVEN],
		[0.3, _pose(DRAWN, {"y": 4.0, "tail": [0.2, 0.14, 0.08, 0.02, -0.06]}), SMOOTH],
		[0.55, _pose(DRAWN, {"tail": [0.3, 0.32, 0.28, 0.2, 0.1]}), SMOOTH],
		[0.78, DRAWN, SMOOTH],
		[0.88, whirl, SLOW_START],
		[0.89, _pose(whirl, {"turn": -0.3}), EVEN],
		[1.0, arriving, EVEN],
	]
	_add_scrubbed(&"beast_tail_wind_up", wind_up, 60)
	var strike: Array[Array] = [
		[0.0, arriving, EVEN],
		[0.3, LASH, FAST_START],
		[1.0, _pose(LASH, {"tail": [0.04, 0.1, -0.04, -0.16, -0.26]}), SMOOTH],
	]
	_add_scrubbed(&"beast_tail_sweep", strike, 30)
	var recovery: Array[Array] = [
		[0.0, _pose(LASH, {"tail": [0.04, 0.1, -0.04, -0.16, -0.26]}), EVEN],
		[0.3, SPENT, SMOOTH],
		[0.44, _pose(SPENT, {"turn": -0.3, "tail": [0.0, 0.04, 0.08, 0.1, 0.12]}), SLOW_START],
		[0.45, _pose(SPENT, {"turn": 0.3, "tail": [0.0, 0.04, 0.08, 0.1, 0.12]}), EVEN],
		[0.6, {"y": 2.5, "tail": [-0.04, 0.04, 0.12, 0.18, 0.22]}, FAST_START],
		[0.8, {"y": 1.0, "tail": [0.03, 0.0, -0.04, -0.06, -0.06]}, SMOOTH],
		[1.0, {}, SMOOTH],
	]
	_add_scrubbed(&"beast_tail_recover", recovery, 60)


## A wave running down the tail, each piece a little later than the one before and swinging wider.
func _wave(phase: float, size: float) -> Array:
	var turns := []
	for piece: int in 5:
		turns.append(size * (0.5 + 0.2 * piece) * sin(phase - 0.75 * piece))
	return turns


## Riderless: slow breaths, the weight going over to one leg and back, a snort that tosses the head.
func _idle(share: float) -> Array:
	var breath := sin(share * TAU * 2.0)
	var snort := exp(-pow((share - 0.62) / 0.035, 2.0)) - 0.6 * exp(-pow((share - 0.7) / 0.04, 2.0))
	return _solve({
		"x": 2.0 * sin(share * TAU),
		"y": 1.5 + 0.9 * breath,
		"torso": 0.012 * breath,
		"neck": 0.06 + 0.02 * breath - 0.07 * snort,
		"head": 0.05 + 0.03 * sin(share * TAU * 2.0 - 0.6) - 0.1 * snort,
		"fore": 0.06 * breath,
		"tail": _wave(share * TAU, 0.11),
	})


## Standing under a rider: calm breathing, the tail's end never quite still.
func _stand(share: float) -> Array:
	var breath := sin(share * TAU)
	return _solve({
		"y": 0.8 + 0.7 * breath,
		"neck": 0.02 * breath,
		"head": 0.025 * sin(share * TAU - 0.7),
		"fore": 0.04 * breath,
		"tail": _wave(share * TAU, 0.07),
	})


## A heavy, rolling stride on the toes, the body level enough to sit on, a wave running down the
## tail.
func _walk(share: float) -> Array:
	var sway := share * TAU
	return _solve({
		"y": 2.0 + 1.2 * cos(sway * 2.0),
		"torso": 0.018 * sin(sway * 2.0),
		"neck": 0.03 - 0.03 * cos(sway * 2.0 - 0.5),
		"head": 0.035 * cos(sway * 2.0 - 1.0),
		"fore": 0.12 * sin(sway),
		"tail": _wave(sway, 0.13),
		"bob": 0.5 + 0.5 * cos((share - 0.3) * TAU * 2.0),
		"near_foot": _striding_foot(WALK, share, -17.0),
		"near_tip": _toes(WALK, share),
		"far_foot": _striding_foot(WALK, share + 0.5, -7.0),
		"far_tip": _toes(WALK, share + 0.5),
	})


## A low, driving run under a hero: the head reaches forward, the tail streams out level behind.
func _run(share: float) -> Array:
	var sway := share * TAU
	var tail := _wave(sway * 2.0, 0.08)
	tail[0] += 0.08
	return _solve({
		"y": 3.0 + 2.0 * cos(sway * 2.0 - 0.8),
		"torso": 0.04 + 0.02 * sin(sway * 2.0),
		"neck": 0.05 - 0.04 * cos(sway * 2.0 - 0.6),
		"head": -0.04 + 0.04 * cos(sway * 2.0 - 1.2),
		"fore": 0.3 + 0.12 * sin(sway),
		"tail": tail,
		"bob": 0.5 + 0.5 * cos((share - 0.2) * TAU * 2.0),
		"near_foot": _striding_foot(RUN, share, -19.0),
		"near_tip": _toes(RUN, share),
		"far_foot": _striding_foot(RUN, share + 0.5, -9.0),
		"far_tip": _toes(RUN, share + 0.5),
	})


## Moving only up or down the lane: the walk's roll and tail, each foot lifted in turn and put down
## again where it is painted, so neither slides along the ground.
func _march(share: float) -> Array:
	var sway := share * TAU
	return _solve({
		"y": 2.0 + 0.8 * cos(sway * 2.0),
		"torso": 0.012 * sin(sway * 2.0),
		"neck": 0.03 - 0.02 * cos(sway * 2.0 - 0.5),
		"head": 0.025 * cos(sway * 2.0 - 1.0),
		"fore": 0.08 * sin(sway),
		"tail": _wave(sway, 0.1),
		"bob": 0.25 + 0.25 * cos((share - 0.3) * TAU * 2.0),
		"near_foot": _striding_foot(MARCH, share, _painted_ankle("near").x),
		"near_tip": _toes(MARCH, share),
		"far_foot": _striding_foot(MARCH, share + 0.5, _painted_ankle("far").x),
		"far_tip": _toes(MARCH, share + 0.5),
	})


## The speed a gait's planted feet move back at, in px/s.
func _ground_speed(gait: Dictionary) -> float:
	return gait["travel"] / (gait["stance"] * gait["cycle"])


## Where an ankle is, [param share] of the way through its [param gait]: back along the ground at a
## steady speed, then forward through the air. [param centre] is the middle of its travel; y is the
## sole's height above the ground.
func _striding_foot(gait: Dictionary, share: float, centre: float) -> Vector2:
	var stance: float = gait["stance"]
	var travel: float = gait["travel"]
	share = fposmod(share, 1.0)
	if share < stance:
		return Vector2(centre + travel * (0.5 - share / stance), 0.0)
	var swing := (share - stance) / (1.0 - stance)
	var eased := swing * swing * (3.0 - 2.0 * swing)
	return Vector2(centre + travel * (eased - 0.5), sin(swing * PI) * gait["lift"])


## How far the toes hang down, [param share] of the way through a [param gait]: flat while planted,
## curled under in the air.
func _toes(gait: Dictionary, share: float) -> float:
	share = fposmod(share, 1.0)
	var stance: float = gait["stance"]
	if share < stance:
		return 0.0
	return 0.55 * sin((share - stance) / (1.0 - stance) * PI)


## [param base] with [param changes] over it.
func _pose(base: Dictionary, changes: Dictionary) -> Dictionary:
	var pose := base.duplicate(true)
	pose.merge(changes, true)
	return pose


## The value of every track in [constant TRACKS] for a pose.
func _solve(changes: Dictionary) -> Array:
	return _tracks(_pose(REST, changes))


func _tracks(pose: Dictionary) -> Array:
	var hips: Vector2 = _pos("Hips") + Vector2(pose["x"], pose["y"])
	var tail: Array = pose["tail"]
	var turn: float = pose["turn"]
	turn = maxf(turn, NARROWEST) if turn >= 0.0 else minf(turn, -NARROWEST)
	var values := [
		Vector2(turn, 1.0), -float(pose["bob"]), hips, pose["hips"], pose["torso"],
		pose["neck"], pose["head"],
		pose["fore"], pose["fore"] * 0.8,
	]
	values += tail
	for side: String in ["near", "far"]:
		values += _leg(side, pose[side + "_foot"], pose[side + "_tip"], hips, pose)
	return values


## Where a leg's ankle is painted, along the ground, and its height above the sole.
func _painted_ankle(side: String) -> Vector2:
	var at := _pos("Hips")
	for path: String in LEG_PATHS[side]:
		at += _pos(path)
	return Vector2(at.x, -at.y)


## The thigh's, shin's and foot's turns that put the ankle above [param foot] (its place along the
## ground and its sole's height; [code]null[/code] for where it is painted), the knee bending
## forward, the foot tipped by [param tip] from flat.
func _leg(side: String, foot: Variant, tip: float, hips: Vector2, pose: Dictionary) -> Array:
	var paths: Array = LEG_PATHS[side]
	var painted := _painted_ankle(side)
	var place: Vector2 = painted * Vector2(1.0, 0.0) if foot == null else foot
	# The ground, seen from the drawing, is lower by the bob the body will raise the drawing by.
	var ankle := Vector2(place.x, _bob * pose["bob"] - painted.y - place.y)
	var hip := hips + _pos(paths[0]).rotated(pose["hips"])
	var thigh_bone: Vector2 = _pos(paths[1])
	var shin_bone: Vector2 = _pos(paths[2])
	var thigh_length := thigh_bone.length()
	var shin_length := shin_bone.length()
	var to_ankle := ankle - hip
	var reach := thigh_length + shin_length
	if to_ankle.length() > reach + REACH_SLACK:
		push_warning("%s ankle out of reach by %.2f px" % [side, to_ankle.length() - reach])
	var distance := clampf(
			to_ankle.length(), absf(thigh_length - shin_length) + 0.1, reach - 0.02)
	var bend := acos(
			(thigh_length * thigh_length + distance * distance - shin_length * shin_length)
			/ (2.0 * thigh_length * distance))
	var knee_angle := to_ankle.angle() - bend
	var thigh_turn := knee_angle - thigh_bone.angle()
	var knee := hip + Vector2.from_angle(knee_angle) * thigh_length
	var reached := hip + to_ankle.normalized() * distance
	var shin_turn := (reached - knee).angle() - shin_bone.angle()
	return [
		wrapf(thigh_turn - pose["hips"], -PI, PI),
		wrapf(shin_turn - thigh_turn, -PI, PI),
		wrapf(tip - shin_turn, -PI, PI),
	]


## The track values at [param share] of a clip given as [code][share, pose, easing][/code] keys,
## blended pose by pose, so a planted foot stays planted.
func _between(keys: Array[Array], share: float) -> Array:
	var index := 0
	while index < keys.size() - 2 and share > keys[index + 1][0]:
		index += 1
	var start: float = keys[index][0]
	var end: float = keys[index + 1][0]
	var weight := clampf((share - start) / maxf(end - start, 0.0001), 0.0, 1.0)
	match keys[index + 1][2]:
		SMOOTH:
			weight = weight * weight * (3.0 - 2.0 * weight)
		FAST_START:
			weight = 1.0 - pow(1.0 - weight, 2.5)
		SLOW_START:
			weight = weight * weight
	var from := _pose(REST, keys[index][1])
	var to := _pose(REST, keys[index + 1][1])
	var pose := {}
	for part: String in from:
		if from[part] == null or to[part] == null:
			pose[part] = to[part]
		elif from[part] is Array:
			var blended := []
			for piece: int in (from[part] as Array).size():
				blended.append(lerpf(from[part][piece], to[part][piece], weight))
			pose[part] = blended
		else:
			pose[part] = lerp(from[part], to[part], weight)
	return _tracks(pose)


## Adds a clip one second long, which the animator scrubs to the rider's progress.
func _add_scrubbed(clip_name: StringName, keys: Array[Array], steps: int) -> void:
	_add_clip(clip_name, 1.0, steps, false, func(share: float) -> Array:
		return _between(keys, share))


## Adds a clip with a key on every track at each of [param steps] steps; [param values_at] gives the
## track values at a share of the clip.
func _add_clip(
		clip_name: StringName, length: float, steps: int, loops: bool, values_at: Callable) -> void:
	var clip := Animation.new()
	clip.resource_name = clip_name
	clip.length = length
	clip.step = length / steps
	clip.loop_mode = Animation.LOOP_LINEAR if loops else Animation.LOOP_NONE
	for path: String in TRACKS:
		var track := clip.add_track(Animation.TYPE_VALUE)
		clip.track_set_path(track, NodePath(path))
		# The turn steps from one side to the other: blended, it would pass through no width at all.
		clip.value_track_set_update_mode(track, Animation.UPDATE_DISCRETE if path == TURN
				else Animation.UPDATE_CONTINUOUS)
		clip.track_set_interpolation_loop_wrap(track, loops)
	for step: int in (steps if loops else steps + 1):
		var share := float(step) / steps
		var values: Array = values_at.call(share)
		for track: int in TRACKS.size():
			var precision: Variant = 0.0001
			if values[track] is Vector2:
				precision = Vector2(0.001, 0.001)
			clip.track_insert_key(track, share * length, snapped(values[track], precision))
	for track: int in TRACKS.size():
		_drop_repeats(clip, track)
	_library.add_animation(clip_name, clip)


## Keeps one key on a track that never changes.
func _drop_repeats(clip: Animation, track: int) -> void:
	var first: Variant = clip.track_get_key_value(track, 0)
	for key: int in clip.track_get_key_count(track):
		if clip.track_get_key_value(track, key) != first:
			return
	while clip.track_get_key_count(track) > 1:
		clip.track_remove_key(track, 1)
