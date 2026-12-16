extends SceneTree
## Builds the brute's clips (M9c) from poses, and saves them as
## [code]world/brute_clips.tres[/code].
##
## Run headless, then look at the result with [code]checks/brute_clips.gd[/code]:
## [codeblock]
## godot --headless --path godot -s res://tools/build_brute_clips.gd
## [/codeblock]
## To change an animation, change its poses here and run this again: the saved clips have a key on
## every pivot at every step, so they are not practical to edit by hand, and a hand edit is lost on
## the next run. Another path after [code]--[/code] saves there instead, to compare first.
##
## A pose names where the feet stand, and the leg turns are worked out from that, so planted feet
## stay put. The walk's speed is printed; [code]world/brute_visual.tres[/code] must hold the same
## number in [code]walk_reference_speed[/code]. This script changes nothing but the clips.
## Copied from the grunt's builder, so only the joints, the far forearm and the poses differ.
## Not part of the game: the release export leaves [code]tools/[/code] out.

const OUTPUT := "res://world/brute_clips.tres"
## The hips' painted place, from the body's feet line, and each leg's joints, each from the one
## above it. They must match the rig in [code]world/brute.tscn[/code].
const HIPS := Vector2(0.0, -41.7)
const LEGS := {
	"near": {
		"hip": Vector2(1.95, 3.2),
		"knee": Vector2(7.95, 15.0),
		"sole": Vector2(-2.8, 23.5),
	},
	"far": {
		"hip": Vector2(-8.05, 3.2),
		"knee": Vector2(-0.45, 16.95),
		"sole": Vector2(-8.4, 21.55),
	},
}
## The sole's middle, its toe and its heel, along the foot.
const FOOT_ENDS: Array[float] = [0.0, 14.0, -4.0]
## The animated properties, in the order [method _solve] gives their values.
const TRACKS: Array[String] = [
	"Shape/Hips:position",
	"Shape/Hips:rotation",
	"Shape/Hips/Torso:rotation",
	"Shape/Hips/Torso/Head:rotation",
	"Shape/Hips/Torso/ArmFar:rotation",
	"Shape/Hips/Torso/ArmFar/ForearmFar:rotation",
	"Shape/Hips/Torso/ArmNear:rotation",
	"Shape/Hips/Torso/ArmNear/ForearmNear:rotation",
	"Shape/Hips/Torso/ArmNear/ForearmNear/Club:rotation",
	"Shape/Hips/LegNear:rotation",
	"Shape/Hips/LegNear/ShinNear:rotation",
	"Shape/Hips/LegFar:rotation",
	"Shape/Hips/LegFar/ShinFar:rotation",
]
## Where the legs' turns start in those values.
const NEAR_LEG := 9
const FAR_LEG := 11

## The walk: one cycle's length in seconds, the share of it a foot is planted, and how far the
## planted foot moves back in px.
const WALK_CYCLE := 0.56
const WALK_STANCE := 0.6
const WALK_TRAVEL := 33.6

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
	"x": 0.0, "y": 0.0, "hips": 0.0, "torso": 0.0, "head": 0.0, "far_arm": 0.0,
	"far_forearm": 0.0, "arm": 0.0, "forearm": 0.0, "club": 0.0,
	"near_foot": Vector2(7.1, 0.0), "far_foot": Vector2(-16.9, 0.0),
}
## Waiting its turn, weight forward, the club just off the ground.
const READY := {
	"x": 1.0, "y": 3.8, "torso": 0.08, "head": -0.05, "far_arm": -0.1, "far_forearm": -0.25,
	"arm": -0.2, "forearm": -0.2, "club": -0.1, "near_foot": Vector2(10.0, 0.0),
	"far_foot": Vector2(-17.0, 0.0),
}
## Flat on its back, the head dropped back, away from the blow.
const LYING := {
	"x": -6.0, "y": 14.0, "hips": -1.42, "torso": -0.14, "head": -0.55, "far_arm": 0.8,
	"far_forearm": 0.0, "arm": -0.03, "forearm": 1.1, "club": -0.4,
	"legs": [-0.12, 0.87, -0.03, -0.25],
}
## The club over the shoulder, half-way through the wind-up.
const RAISED := {
	"x": -4.0, "y": 5.0, "torso": -0.15, "head": 0.08, "far_arm": -0.5, "far_forearm": -0.3,
	"arm": -3.4, "forearm": 0.7, "club": -0.2, "near_foot": Vector2(10.0, 0.0),
	"far_foot": Vector2(-17.0, 0.0),
}
## The club hauled as far back as it goes, where it hangs.
const HAULED := {
	"x": -6.0, "y": 5.5, "torso": -0.24, "head": 0.14, "far_arm": -0.7, "far_forearm": -0.4,
	"arm": -3.65, "forearm": 0.75, "club": -0.55, "near_foot": Vector2(10.0, 0.0),
	"far_foot": Vector2(-17.0, 0.0),
}
## The blow at its widest.
const REACHED := {
	"x": 4.0, "y": 6.5, "torso": 0.26, "head": -0.15, "far_arm": 0.5, "far_forearm": -0.2,
	"arm": -1.77, "forearm": 1.15, "club": -0.26, "near_foot": Vector2(22.0, 0.0),
	"far_foot": Vector2(-20.0, 0.0),
}
## The club on the ground in front, the whole weight behind it.
const SWUNG := {
	"x": 7.0, "y": 9.0, "torso": 0.5, "head": -0.24, "far_arm": 0.6, "far_forearm": -0.3,
	"arm": -1.2, "forearm": 0.9, "club": -0.52, "near_foot": Vector2(22.0, 0.0),
	"far_foot": Vector2(-20.0, 0.0),
}
## Low on both feet, both fists on the ground.
const CROUCH := {
	"x": -8.0, "y": 14.0, "torso": 1.0, "head": -0.26, "far_arm": -0.88, "far_forearm": -1.08,
	"arm": -1.27, "forearm": 1.15, "club": -1.94, "near_foot": Vector2(10.0, 0.0),
	"far_foot": Vector2(-17.0, 0.0),
}

var _library := AnimationLibrary.new()


func _initialize() -> void:
	var arguments := OS.get_cmdline_user_args()
	var output := arguments[0] if arguments.size() > 0 else OUTPUT
	_build_moving()
	_build_attack()
	_build_hurt()
	_build_dying()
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
	_add_clip(&"idle", 3.4, 24, true, _idle)
	_add_clip(&"walk", WALK_CYCLE, 36, true, _walk)
	_add_clip(&"waiting", 2.2, 24, true, _waiting)


func _build_attack() -> void:
	var wind_up: Array[Array] = [
		[0.0, READY, EVEN],
		[0.5, RAISED, SMOOTH],
		[1.0, HAULED, FAST_START],
	]
	_add_scrubbed(&"wind_up", wind_up, 24)

	var strike: Array[Array] = [
		[0.0, _pose(HAULED, {"x": -2.0, "arm": -3.2, "near_foot": Vector2(15.0, 2.0)}), EVEN],
		[0.25, REACHED, EVEN],
		[1.0, SWUNG, FAST_START],
	]
	_add_scrubbed(&"strike", strike, 24)

	var recovery: Array[Array] = [
		[0.0, SWUNG, EVEN],
		[0.12, _pose(SWUNG, {"y": 12.0, "torso": 0.54, "arm": -1.28}), FAST_START],
		[0.5, _pose(SWUNG, {"y": 10.5, "torso": 0.5, "x": 6.0}), SMOOTH],
		[
			0.8,
			_pose(READY, {
				"x": -1.0, "y": 6.0, "torso": 0.2, "arm": -0.55, "forearm": 0.1, "club": -0.2,
				"near_foot": Vector2(14.0, 2.0),
			}),
			SMOOTH,
		],
		[1.0, READY, SMOOTH],
	]
	_add_scrubbed(&"recovery", recovery, 24)


## The shudder, and both knockdowns: the fall, or a jolt when already down, then the same way up.
func _build_hurt() -> void:
	var hit_stun: Array[Array] = [
		[
			0.0,
			_pose(READY, {
				"x": -2.5, "y": 6.0, "torso": -0.07, "head": -0.24, "far_arm": 0.15, "arm": 0.0,
				"club": -0.25,
			}),
			EVEN,
		],
		[0.5, _pose(READY, {"x": 2.2, "y": 5.0, "torso": 0.14, "head": 0.06}), SMOOTH],
		[1.0, READY, SMOOTH],
	]
	_add_scrubbed(&"hit_stun", hit_stun, 24)

	var rising: Array[Array] = [
		[0.62, LYING, EVEN],
		[
			0.75,
			{
				"x": -8.0, "y": 21.0, "torso": 0.35, "head": 0.0, "far_arm": 0.1,
				"far_forearm": -0.6, "arm": -0.1, "forearm": 0.2, "club": -1.1,
				"near_foot": Vector2(12.0, 0.0), "far_foot": Vector2(-12.0, 0.0),
			},
			SMOOTH,
		],
		[0.86, CROUCH, SMOOTH],
		[1.0, READY, SMOOTH],
	]

	var knocked_down: Array[Array] = [
		[0.0, _pose(READY, {"x": -2.0, "torso": -0.08}), EVEN],
		[
			0.12,
			{
				"x": -6.0, "y": 4.0, "hips": -0.6, "torso": -0.08, "head": -0.15,
				"far_arm": -0.5, "far_forearm": -0.2, "arm": -0.6, "forearm": 0.5, "club": -0.2,
				"legs": [0.0, 0.1, 0.0, 0.0],
			},
			SLOW_START,
		],
		[0.2, _pose(LYING, {"y": 14.5, "far_arm": 0.6, "arm": -0.3, "head": -0.1}), EVEN],
		[0.25, _pose(LYING, {"y": 11.5, "hips": -1.37, "arm": -0.2}), FAST_START],
		[0.31, LYING, SLOW_START],
	]
	knocked_down.append_array(rising)
	_add_scrubbed(&"knocked_down", knocked_down, 48, true)

	var knocked_again: Array[Array] = [
		[0.0, LYING, EVEN],
		[
			0.05,
			_pose(LYING, {
				"y": 11.5, "head": -0.62, "torso": -0.19, "far_arm": 0.7, "arm": -0.2,
				"legs": [-0.31, 1.0, -0.16, -0.1],
			}),
			FAST_START,
		],
		[0.13, LYING, SLOW_START],
	]
	knocked_again.append_array(rising)
	_add_scrubbed(&"knocked_again", knocked_again, 48, true)


func _build_dying() -> void:
	var kneeling := {
		"x": -2.0, "y": 19.0, "hips": 0.1, "torso": 0.45, "head": 0.1, "far_arm": -0.2,
		"far_forearm": -0.2, "arm": -0.4, "forearm": 0.3, "club": -1.23,
		"near_foot": Vector2(4.0, 0.0), "far_foot": Vector2(-22.0, 0.0),
	}
	var heap := {
		"x": 4.0, "y": 15.5, "hips": 1.25, "torso": 0.2, "head": -0.2, "far_arm": -2.2,
		"far_forearm": -0.65, "arm": -2.15, "forearm": 0.45, "club": -0.66,
		"legs": [0.5, -0.5, 0.2, 0.2],
	}
	var dying: Array[Array] = [
		[
			0.0,
			_pose(CROUCH, {
				"y": 10.0, "torso": 0.45, "far_arm": -0.3, "far_forearm": -0.3, "arm": -0.5,
				"forearm": 0.3, "club": -0.95,
			}),
			EVEN,
		],
		[0.25, kneeling, SMOOTH],
		[0.62, heap, SLOW_START],
		[0.7, _pose(heap, {"y": 13.5}), FAST_START],
		[0.78, heap, SLOW_START],
		[1.0, _pose(heap, {"head": -0.12}), SMOOTH],
	]
	_add_scrubbed(&"dying", dying, 24, true)

	var dying_lying: Array[Array] = [
		[0.0, LYING, EVEN],
		[
			0.25,
			_pose(LYING, {
				"y": 12.0, "head": -0.65, "torso": -0.15, "arm": -0.2, "far_arm": 0.7,
			}),
			FAST_START,
		],
		[
			0.6,
			_pose(LYING, {"head": -0.45, "far_arm": 0.85, "legs": [0.09, 0.4, 0.02, -0.25]}),
			SLOW_START,
		],
		[
			1.0,
			_pose(LYING, {"head": -0.5, "far_arm": 0.88, "legs": [0.14, 0.25, 0.04, -0.25]}),
			SMOOTH,
		],
	]
	_add_scrubbed(&"dying_lying", dying_lying, 24, true)


## Slack, with deep, slow breaths.
func _idle(share: float) -> Array:
	var breath := sin(share * TAU)
	return _solve({
		"y": 1.2 + 0.7 * breath,
		"torso": 0.02 - 0.025 * breath,
		"head": 0.02 + 0.04 * breath,
		"far_arm": 0.03 + 0.04 * breath,
		"far_forearm": -0.05,
		"arm": 0.03 * breath,
		"forearm": -0.04,
		"club": -0.1 - 0.02 * breath,
	})


## Short, heavy steps: the bulk drops as each foot takes the weight and rolls over it.
func _walk(share: float) -> Array:
	var stride := cos(share * TAU)
	var dip := cos(share * TAU * 2.0 - 1.1)
	return _solve({
		"x": 1.0,
		"y": 5.2 + 1.7 * dip,
		"torso": 0.13 + 0.035 * dip + 0.03 * stride,
		"head": -0.1 - 0.05 * dip,
		"far_arm": -0.1 - 0.24 * stride,
		"far_forearm": -0.25 - 0.08 * stride,
		"arm": -0.13 + 0.12 * stride,
		"forearm": -0.22 + 0.04 * stride,
		"club": -0.22 - 0.06 * dip,
		"near_foot": _walking_foot(share, 5.0),
		"far_foot": _walking_foot(share + 0.5, -7.0),
	})


## Where a walking foot is, [param share] of the way through its cycle: back along the ground at a
## steady speed, then forward through the air. [param centre] is the middle of its travel.
func _walking_foot(share: float, centre: float) -> Vector2:
	share = fposmod(share, 1.0)
	if share < WALK_STANCE:
		return Vector2(centre + WALK_TRAVEL * (0.5 - share / WALK_STANCE), 0.0)
	var swing := (share - WALK_STANCE) / (1.0 - WALK_STANCE)
	var eased := swing * swing * (3.0 - 2.0 * swing)
	return Vector2(centre + WALK_TRAVEL * (eased - 0.5), sin(swing * PI) * 5.0)


## Feet planted, the whole bulk swaying slowly from one to the other.
func _waiting(share: float) -> Array:
	var sway := sin(share * TAU)
	var late := sin(share * TAU - 0.7)
	return _solve(_pose(READY, {
		"x": 1.0 + 2.6 * sway,
		"y": 3.8 + 0.8 * cos(share * TAU * 2.0),
		"torso": 0.08 + 0.05 * late,
		"head": -0.05 - 0.05 * late,
		"far_arm": -0.1 - 0.1 * late,
		"far_forearm": -0.25 - 0.06 * late,
		"arm": -0.2 - 0.07 * late,
		"forearm": -0.2 - 0.04 * late,
		"club": -0.1 - 0.06 * late,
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
		legs = _standing_leg("near", pose["near_foot"], hips)
		legs += _standing_leg("far", pose["far_foot"], hips)
	var values := [hips]
	for part: String in [
			"hips", "torso", "head", "far_arm", "far_forearm", "arm", "forearm", "club"]:
		values.append(pose[part])
	return values + legs


## [method _leg_turns] with the heel raised as far as it takes to keep the toe of a bent leg's foot
## out of the ground: the feet are part of the shins, and these ones are long. The foot turns about
## its toe, which stays where it would be with the foot flat.
func _standing_leg(side: String, foot: Vector2, hips: Vector2) -> Array:
	var turns := _leg_turns(side, foot, hips)
	for attempt: int in 12:
		var toe := Vector2(FOOT_ENDS[1], 0.0).rotated(maxf(turns[0] + turns[1], 0.0))
		var heel := Vector2(FOOT_ENDS[2], 0.0).rotated(minf(turns[0] + turns[1], 0.0))
		var raised := Vector2(
				foot.x + FOOT_ENDS[1] - toe.x, maxf(foot.y, maxf(toe.y, heel.y)))
		turns = _leg_turns(side, raised, hips)
	return turns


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
		for along: float in FOOT_ENDS:
			var point := sole + Vector2(along, 0.0)
			lowest = maxf(lowest, (knee_at + point.rotated(shin_turn)).y)
	return lowest


## Adds a clip with a key on every track at each of [param steps] steps; [param values_at] gives
## the track values at a share of the clip.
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
	_library.add_animation(clip_name, clip)


## Keeps one key on a track that never changes.
func _drop_repeats(clip: Animation, track: int) -> void:
	var first: Variant = clip.track_get_key_value(track, 0)
	for key: int in clip.track_get_key_count(track):
		if clip.track_get_key_value(track, key) != first:
			return
	while clip.track_get_key_count(track) > 1:
		clip.track_remove_key(track, 1)
