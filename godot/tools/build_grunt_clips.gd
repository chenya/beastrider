extends SceneTree
## Builds the grunt's clips (M9b) from poses, and saves them as [code]world/grunt_clips.tres[/code].
##
## Run headless, then look at the result with [code]checks/grunt_clips.gd[/code]:
## [codeblock]
## godot --headless --path godot -s res://tools/build_grunt_clips.gd
## [/codeblock]
## To change an animation, change its poses here and run this again: the saved clips have a key on
## every pivot at every step, so they are not practical to edit by hand, and a hand edit is lost on
## the next run. Another path after [code]--[/code] saves there instead, to compare first.
##
## A pose names where the feet stand, and the leg turns are worked out from that, so planted feet
## stay put. The walk's speed is printed; [code]world/grunt_visual.tres[/code] must hold the same
## number in [code]walk_reference_speed[/code]. This script changes nothing but the clips.
## Not part of the game: the release export leaves [code]tools/[/code] out.

const OUTPUT := "res://world/grunt_clips.tres"
## The hips' painted place, from the body's feet line, and each leg's joints, each from the one
## above it. They must match the rig in [code]world/grunt.tscn[/code].
const HIPS := Vector2(0.0, -34.65)
const LEGS := {
	"near": {
		"hip": Vector2(1.4, 1.1),
		"knee": Vector2(4.45, 13.95),
		"sole": Vector2(-5.0, 19.6),
	},
	"far": {
		"hip": Vector2(-1.45, 1.1),
		"knee": Vector2(-1.25, 14.6),
		"sole": Vector2(-6.4, 18.95),
	},
}
## The animated properties, in the order [method _solve] gives their values.
const TRACKS: Array[String] = [
	"Shape/Hips:position",
	"Shape/Hips:rotation",
	"Shape/Hips/Torso:rotation",
	"Shape/Hips/Torso/Head:rotation",
	"Shape/Hips/Torso/ArmFar:rotation",
	"Shape/Hips/Torso/ArmNear:rotation",
	"Shape/Hips/Torso/ArmNear/ForearmNear:rotation",
	"Shape/Hips/Torso/ArmNear/ForearmNear/Blade:rotation",
	"Shape/Hips/LegNear:rotation",
	"Shape/Hips/LegNear/ShinNear:rotation",
	"Shape/Hips/LegFar:rotation",
	"Shape/Hips/LegFar/ShinFar:rotation",
]
## Whether the far leg is drawn; keyed once in every clip (M9e).
const FAR_LEG_SHOWN := "Shape/Hips/LegFar:visible"
## The clips in the saddle, where the far leg is hidden behind the beast.
const RIDING: Array[StringName] = [&"ride", &"ride_sweep"]
## Where the legs' turns start in those values.
const NEAR_LEG := 8
const FAR_LEG := 10

## The walk: one cycle's length in seconds, the share of it a foot is planted, and how far the
## planted foot moves back in px.
const WALK_CYCLE := 0.3
const WALK_STANCE := 0.54
const WALK_TRAVEL := 24.0

## How far out of a leg's reach a foot may be before it is reported, in px; less cannot be seen.
const REACH_SLACK := 0.1

## How a pose is reached from the one before it.
const EVEN := &"even"
const SMOOTH := &"smooth"
const FAST_START := &"fast_start"
const SLOW_START := &"slow_start"

## The painted pose, and every value a pose can set: the hips' shift ([code]x[/code],
## [code]y[/code], down is positive), turns in radians, and each foot's place along the ground and
## above it. A pose may give [code]legs[/code] instead of feet: the turns of the near thigh, near
## shin, far thigh and far shin.
const REST := {
	"x": 0.0, "y": 0.0, "hips": 0.0, "torso": 0.0, "head": 0.0, "far_arm": 0.0, "arm": 0.0,
	"forearm": 0.0, "blade": 0.0, "near_foot": Vector2(0.85, 0.0),
	"far_foot": Vector2(-9.1, 0.0),
}
## Waiting its turn, weapon ready.
const READY := {
	"x": 1.0, "y": 3.2, "torso": 0.1, "head": -0.1, "far_arm": -0.15, "arm": -0.35,
	"forearm": -0.25, "blade": -0.35, "near_foot": Vector2(7.0, 0.0),
	"far_foot": Vector2(-12.0, 0.0),
}
## On the beast's back.
const SEAT := {
	"x": -2.0, "y": -13.0, "torso": 0.12, "head": -0.1, "far_arm": 0.25, "arm": -0.3,
	"forearm": -0.2, "blade": -0.45, "legs": [-0.75, 0.85, -0.95, 0.95],
}
## Flat on its back, head away from the blow.
const LYING := {
	"x": -6.0, "y": 17.5, "hips": -1.45, "torso": -0.12, "head": -0.05, "far_arm": 0.75,
	"arm": 0.15, "forearm": 1.15, "blade": 0.5, "legs": [0.1, 0.66, 0.14, -0.1],
}
## The blade drawn back.
const DRAWN := {
	"x": -4.0, "y": 4.0, "torso": -0.16, "head": 0.1, "far_arm": -0.35, "arm": -3.45,
	"forearm": 0.25, "blade": 1.1, "near_foot": Vector2(7.0, 0.0),
	"far_foot": Vector2(-12.0, 0.0),
}
## The blow at its widest.
const REACHED := {
	"x": 8.5, "y": 6.0, "torso": 0.34, "head": -0.3, "far_arm": 0.9, "arm": -2.1,
	"forearm": 1.2, "blade": 0.3, "near_foot": Vector2(17.0, 0.0),
	"far_foot": Vector2(-14.0, 0.0),
}
## The blade swung through.
const SWUNG := {
	"x": 9.0, "y": 8.0, "torso": 0.46, "head": -0.4, "far_arm": 1.0, "arm": -0.85,
	"forearm": 0.65, "blade": 0.6, "near_foot": Vector2(17.0, 0.0),
	"far_foot": Vector2(-14.0, 0.0),
}
## Low on both feet.
const CROUCH := {
	"x": -3.0, "y": 13.0, "torso": 0.3, "head": 0.1, "far_arm": 0.4, "arm": 0.1, "forearm": 0.1,
	"blade": -0.4, "near_foot": Vector2(9.0, 0.0), "far_foot": Vector2(-10.0, 0.0),
}

var _library := AnimationLibrary.new()


func _initialize() -> void:
	var arguments := OS.get_cmdline_user_args()
	var output := arguments[0] if arguments.size() > 0 else OUTPUT
	_build_moving()
	_build_attack()
	_build_hurt()
	_build_dying()
	_build_riding()
	var error := ResourceSaver.save(_library, output)
	if error != OK:
		push_error("cannot save %s: %s" % [output, error_string(error)])
		quit(1)
		return
	var speed := WALK_TRAVEL / (WALK_STANCE * WALK_CYCLE)
	print("saved %d clips to %s" % [_library.get_animation_list().size(), output])
	print("walk_reference_speed: %.1f" % speed)
	quit()


func _build_moving() -> void:
	_add_clip(&"idle", 2.5, 24, true, _idle)
	_add_clip(&"walk", WALK_CYCLE, 36, true, _walk)
	_add_clip(&"waiting", 1.2, 24, true, _waiting)


func _build_attack() -> void:
	var wind_up: Array[Array] = [
		[0.0, READY, EVEN],
		[0.5, DRAWN, FAST_START],
		[1.0, _pose(DRAWN, {"x": -5.5, "torso": -0.22, "arm": -3.6, "blade": 1.25}), SMOOTH],
	]
	_add_scrubbed(&"wind_up", wind_up, 24)

	var strike: Array[Array] = [
		[0.0, _pose(DRAWN, {"x": -2.0, "arm": -3.2, "near_foot": Vector2(12.0, 2.0)}), EVEN],
		[0.25, REACHED, EVEN],
		[1.0, SWUNG, FAST_START],
	]
	_add_scrubbed(&"strike", strike, 24)

	var recovery: Array[Array] = [
		[0.0, SWUNG, EVEN],
		[0.35, _pose(SWUNG, {"y": 8.6, "torso": 0.5}), FAST_START],
		[
			0.75,
			_pose(READY, {"near_foot": Vector2(9.0, 2.0), "blade": 0.1, "torso": 0.16}),
			SMOOTH,
		],
		[1.0, READY, SMOOTH],
	]
	_add_scrubbed(&"recovery", recovery, 24)


## The stun, and both knockdowns: the fall, or a jolt when already down, then the same way up.
func _build_hurt() -> void:
	var hit_stun: Array[Array] = [
		[0.0, _pose(READY, {"x": -2.0, "torso": -0.2, "head": -0.3}), EVEN],
		[
			0.2,
			{
				"x": -6.0, "y": 3.5, "torso": -0.42, "head": -0.35, "far_arm": -0.8, "arm": 0.5,
				"forearm": 0.25, "blade": 0.1, "near_foot": Vector2(6.0, 4.0),
				"far_foot": Vector2(-15.0, 0.0),
			},
			FAST_START,
		],
		[
			0.6,
			{
				"x": -4.0, "y": 5.0, "torso": 0.12, "head": 0.2, "far_arm": 0.1, "arm": 0.35,
				"forearm": 0.1, "blade": 0.0, "near_foot": Vector2(5.0, 0.0),
				"far_foot": Vector2(-15.0, 0.0),
			},
			SMOOTH,
		],
		[1.0, READY, SMOOTH],
	]
	_add_scrubbed(&"hit_stun", hit_stun, 24)

	var rising: Array[Array] = [
		[0.64, LYING, EVEN],
		[
			0.76,
			{
				"x": -6.0, "y": 22.5, "hips": -0.6, "torso": 0.3, "head": 0.2, "far_arm": 0.5,
				"arm": 0.2, "forearm": 0.0, "blade": -0.2, "legs": [-1.0, 1.55, -0.7, 1.5],
			},
			SMOOTH,
		],
		[0.87, _pose(CROUCH, {"y": 15.0}), SMOOTH],
		[1.0, READY, SMOOTH],
	]

	var knocked_down: Array[Array] = [
		[0.0, _pose(READY, {"x": -2.0, "torso": -0.15}), EVEN],
		[
			0.07,
			{
				"x": -4.0, "y": 6.0, "hips": -0.6, "torso": -0.2, "head": -0.2, "far_arm": -0.9,
				"arm": -0.8, "forearm": 0.3, "blade": 0.4, "legs": [-0.5, 0.5, -0.1, 0.1],
			},
			EVEN,
		],
		[
			0.16,
			_pose(LYING, {"y": 18.5, "head": 0.1, "far_arm": -0.5, "arm": -0.4}),
			SLOW_START,
		],
		[
			0.21,
			_pose(LYING, {
				"y": 15.5, "hips": -1.35, "far_arm": -0.2, "arm": -0.3,
				"legs": [-0.3, 0.7, -0.1, 0.1],
			}),
			FAST_START,
		],
		[0.27, LYING, SLOW_START],
	]
	knocked_down.append_array(rising)
	_add_scrubbed(&"knocked_down", knocked_down, 48, true)

	var knocked_again: Array[Array] = [
		[0.0, LYING, EVEN],
		[
			0.05,
			_pose(LYING, {
				"y": 14.5, "head": -0.2, "torso": -0.2, "far_arm": 0.0, "arm": -0.3,
				"legs": [-0.3, 0.8, -0.15, 0.1],
			}),
			FAST_START,
		],
		[0.13, LYING, SLOW_START],
	]
	knocked_again.append_array(rising)
	_add_scrubbed(&"knocked_again", knocked_again, 48, true)


func _build_dying() -> void:
	var heap := {
		"x": 0.0, "y": 24.5, "hips": 0.35, "torso": 0.75, "head": 0.5, "far_arm": -1.5,
		"arm": -2.2, "forearm": 0.75, "blade": 0.35, "legs": [-1.5, 2.3, -0.9, 2.0],
	}
	var dying: Array[Array] = [
		[0.0, CROUCH, EVEN],
		[0.45, heap, SLOW_START],
		[0.6, _pose(heap, {"y": 23.6, "torso": 0.7}), FAST_START],
		[1.0, _pose(heap, {"torso": 0.82, "head": 0.6}), SMOOTH],
	]
	_add_scrubbed(&"dying", dying, 24, true)

	var dying_lying: Array[Array] = [
		[0.0, LYING, EVEN],
		[
			0.25,
			_pose(LYING, {
				"y": 15.5, "head": -0.25, "torso": -0.2, "arm": -0.35, "far_arm": 0.1,
			}),
			FAST_START,
		],
		[
			0.6,
			_pose(LYING, {
				"y": 17.8, "head": 0.1, "far_arm": 1.0, "arm": 0.2,
				"legs": [0.22, 0.2, 0.16, -0.1],
			}),
			SLOW_START,
		],
		[
			1.0,
			_pose(LYING, {
				"y": 18.0, "head": 0.14, "far_arm": 1.05, "arm": 0.22,
				"legs": [0.25, 0.1, 0.17, -0.1],
			}),
			SMOOTH,
		],
	]
	_add_scrubbed(&"dying_lying", dying_lying, 24, true)


## The sweep is in thirds, as the beast's tail is: lean back, swing, sit up.
func _build_riding() -> void:
	_add_clip(&"ride", 2.5, 24, true, _ride)

	var third := 1.0 / 3.0
	var back := _pose(SEAT, {
		"x": -4.0, "torso": -0.2, "head": 0.05, "far_arm": -0.2, "arm": -3.3, "forearm": 0.2,
		"blade": 1.1,
	})
	var lean := _pose(SEAT, {
		"x": 1.0, "torso": 0.55, "head": -0.4, "far_arm": 0.6, "arm": -1.7, "forearm": 1.0,
		"blade": 0.4,
	})
	var low := _pose(SEAT, {
		"x": 1.0, "torso": 0.62, "head": -0.45, "far_arm": 0.7, "arm": -0.6, "forearm": 0.6,
		"blade": 0.6,
	})
	var ride_sweep: Array[Array] = [
		[0.0, SEAT, EVEN],
		[third * 0.6, back, FAST_START],
		[third, _pose(back, {"torso": -0.25}), SMOOTH],
		[third * 1.5, lean, EVEN],
		[third * 2.0, low, FAST_START],
		[1.0, SEAT, SMOOTH],
	]
	_add_scrubbed(&"ride_sweep", ride_sweep, 48)


func _idle(share: float) -> Array:
	var sway := sin(share * TAU)
	return _solve({
		"y": 0.5 + 0.35 * sway,
		"torso": 0.015 * sway,
		"head": -0.03 * sway,
		"far_arm": 0.06 + 0.04 * sway,
		"arm": 0.05 + 0.02 * sway,
		"forearm": 0.08,
		"blade": 0.05 + 0.02 * sway,
	})


func _walk(share: float) -> Array:
	var stride := cos(share * TAU)
	var bob := cos(share * TAU * 2.0 - 0.6)
	return _solve({
		"x": 1.0,
		"y": 3.0 + 0.9 * bob,
		"torso": 0.2 + 0.03 * bob,
		"head": -0.16 - 0.04 * bob,
		"far_arm": -0.05 - 0.22 * stride,
		"arm": 0.1 + 0.26 * stride,
		"forearm": -0.12 + 0.1 * stride,
		"blade": 0.1 - 0.12 * stride,
		"near_foot": _walking_foot(share, 0.5),
		"far_foot": _walking_foot(share + 0.5, -2.0),
	})


## Where a walking foot is, [param share] of the way through its cycle: back along the ground at a
## steady speed, then forward through the air. [param centre] is the middle of its travel.
func _walking_foot(share: float, centre: float) -> Vector2:
	share = fposmod(share, 1.0)
	if share < WALK_STANCE:
		return Vector2(centre + WALK_TRAVEL * (0.5 - share / WALK_STANCE), 0.0)
	var swing := (share - WALK_STANCE) / (1.0 - WALK_STANCE)
	var eased := swing * swing * (3.0 - 2.0 * swing)
	return Vector2(centre + WALK_TRAVEL * (eased - 0.5), sin(swing * PI) * 6.5)


## A restless shuffle: the near foot lifts in the first half, the far foot in the second.
func _waiting(share: float) -> Array:
	var sway := sin(share * TAU)
	var turn := cos(share * TAU)
	var lift := maxf(sin(share * TAU * 2.0), 0.0) * 2.2
	return _solve(_pose(READY, {
		"x": 1.0 + 1.6 * sway,
		"y": 3.4 + 0.7 * cos(share * TAU * 2.0),
		"torso": 0.1 + 0.045 * sway,
		"head": -0.1 - 0.07 * sway + 0.03 * turn,
		"far_arm": -0.15 + 0.16 * turn,
		"arm": -0.35 + 0.06 * sway,
		"forearm": -0.25 + 0.1 * turn,
		"blade": -0.35 + 0.12 * sin(share * TAU * 2.0),
		"near_foot": Vector2(7.0, lift if share < 0.5 else 0.0),
		"far_foot": Vector2(-12.0, lift if share >= 0.5 else 0.0),
	}))


func _ride(share: float) -> Array:
	var sway := sin(share * TAU)
	return _solve(_pose(SEAT, {
		"torso": 0.12 + 0.025 * sway,
		"head": -0.1 - 0.03 * sway,
		"far_arm": 0.25 + 0.05 * sway,
		"arm": -0.3 + 0.03 * sway,
	}))


## [param base] with [param changes] over it. Naming a foot drops the base's leg turns.
func _pose(base: Dictionary, changes: Dictionary) -> Dictionary:
	var pose := base.duplicate()
	if changes.has("near_foot") or changes.has("far_foot"):
		pose.erase("legs")
	pose.merge(changes, true)
	return pose


## The value of every track in [constant TRACKS] for a pose.
func _solve(changes: Dictionary) -> Array:
	var pose := _pose(REST, changes)
	var hips := HIPS + Vector2(pose["x"], pose["y"])
	var legs: Array
	if pose.has("legs"):
		legs = pose["legs"]
	else:
		legs = _leg_turns("near", pose["near_foot"], hips)
		legs += _leg_turns("far", pose["far_foot"], hips)
	var values := [hips]
	for part: String in ["hips", "torso", "head", "far_arm", "arm", "forearm", "blade"]:
		values.append(pose[part])
	return values + legs


## The thigh's and shin's turns that put a sole at [param foot], the knee bending forward. A foot
## out of the leg's reach is reported, and the leg points at it.
func _leg_turns(side: String, foot: Vector2, hips: Vector2) -> Array:
	var hip: Vector2 = LEGS[side]["hip"]
	var knee: Vector2 = LEGS[side]["knee"]
	var sole: Vector2 = LEGS[side]["sole"]
	var thigh_length := knee.length()
	var shin_length := sole.length()
	var to_foot := Vector2(foot.x, -foot.y) - hips - hip
	var reach := thigh_length + shin_length
	if to_foot.length() > reach + REACH_SLACK:
		push_warning("%s foot out of reach by %.2f px" % [side, to_foot.length() - reach])
	var distance := clampf(
			to_foot.length(), absf(thigh_length - shin_length) + 0.1, reach - 0.02)
	var bend := acos(
			(thigh_length * thigh_length + distance * distance - shin_length * shin_length)
			/ (2.0 * thigh_length * distance))
	var knee_angle := to_foot.angle() - bend
	var thigh := knee_angle - knee.angle()
	var to_sole := to_foot.normalized() * distance - Vector2.from_angle(knee_angle) * thigh_length
	var shin := to_sole.angle() - sole.angle()
	return [wrapf(thigh, -PI, PI), wrapf(shin - thigh, -PI, PI)]


## The track values at [param share] of a clip given as [code][share, pose, easing][/code] keys.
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
	if not from.has("legs") and not to.has("legs"):
		# Blend the feet, not the turns, so a planted foot stays planted.
		var pose := {}
		for part: String in from:
			pose[part] = lerp(from[part], to[part], weight)
		return _solve(pose)
	var from_values := _solve(from)
	var to_values := _solve(to)
	var values := []
	for track: int in TRACKS.size():
		values.append(lerp(from_values[track], to_values[track], weight))
	return values


## Adds a clip one second long, which the animator scrubs to Rust's progress. [param grounded]
## lifts the body wherever a turned hip would push a sole under the ground.
func _add_scrubbed(
		clip_name: StringName, keys: Array[Array], steps: int, grounded := false) -> void:
	_add_clip(clip_name, 1.0, steps, false, func(share: float) -> Array:
		var values := _between(keys, share)
		if grounded:
			values[0] -= Vector2(0.0, maxf(_lowest_sole(values) - 1.0, 0.0))
		return values)


## How far the lower sole is below the feet line; negative when both are above it.
func _lowest_sole(values: Array) -> float:
	var lowest := -INF
	var hips: Vector2 = values[0]
	var hips_turn: float = values[1]
	for side: String in LEGS:
		var leg := NEAR_LEG if side == "near" else FAR_LEG
		var thigh_turn: float = hips_turn + values[leg]
		var shin_turn: float = thigh_turn + values[leg + 1]
		var hip: Vector2 = LEGS[side]["hip"]
		var knee: Vector2 = LEGS[side]["knee"]
		var sole: Vector2 = LEGS[side]["sole"]
		var knee_at := hips + hip.rotated(hips_turn) + knee.rotated(thigh_turn)
		# The sole itself, its toe and its heel.
		for along: float in [0.0, 8.0, -3.0]:
			var point := sole + Vector2(along, 0.0)
			lowest = maxf(lowest, (knee_at + point.rotated(shin_turn)).y)
	return lowest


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
		clip.value_track_set_update_mode(track, Animation.UPDATE_CONTINUOUS)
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
	_add_far_leg(clip, clip_name)
	_library.add_animation(clip_name, clip)


## Hides the far leg while riding, where it would show across the beast's flank, and shows it in
## every other clip, because a clip that does not key it would leave it as the last one did (M9e).
func _add_far_leg(clip: Animation, clip_name: StringName) -> void:
	var track := clip.add_track(Animation.TYPE_VALUE)
	clip.track_set_path(track, NodePath(FAR_LEG_SHOWN))
	clip.value_track_set_update_mode(track, Animation.UPDATE_DISCRETE)
	clip.track_insert_key(track, 0.0, clip_name not in RIDING)


## Keeps one key on a track that never changes.
func _drop_repeats(clip: Animation, track: int) -> void:
	var first: Variant = clip.track_get_key_value(track, 0)
	for key: int in clip.track_get_key_count(track):
		if clip.track_get_key_value(track, key) != first:
			return
	while clip.track_get_key_count(track) > 1:
		clip.track_remove_key(track, 1)
