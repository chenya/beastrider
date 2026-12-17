extends SceneTree
## Builds the Ash Warlord's clips (M9d) from poses, and saves them as
## [code]world/warlord_clips.tres[/code]. Made from [code]build_grunt_clips.gd[/code], for a figure
## with both hands on its weapon.
##
## Run headless:
## [codeblock]
## godot --headless --path godot -s res://tools/build_warlord_clips.gd
## [/codeblock]
## To change an animation, change its poses here and run this again: the saved clips have a key on
## every pivot at every step, so they are not practical to edit by hand, and a hand edit is lost on
## the next run. Another path after [code]--[/code] saves there instead, to compare first.
##
## A pose names where the feet stand, where the near fist is, how the polearm is turned, and how far
## down the haft the far fist holds it. Every turn of the limbs is worked out from those, so planted
## feet stay put and the far hand stays on the haft at every key. The walk's speed is printed;
## [code]world/warlord_visual.tres[/code] must hold the same number in
## [code]walk_reference_speed[/code]. This script changes nothing but the clips.
## Not part of the game: the release export leaves [code]tools/[/code] out.

const OUTPUT := "res://world/warlord_clips.tres"
## The hips' painted place, from the body's feet line, and each limb's joints, each from the one
## above it; a foot's heel and toe are along the ground from its sole. They must match the rig in
## [code]world/boss.tscn[/code].
const HIPS := Vector2(0.0, -103.0)
const LEGS := {
	"near": {
		"hip": Vector2(5.0, -3.0),
		"knee": Vector2(8.0, 46.0),
		"sole": Vector2(0.0, 60.0),
		"heel": -12.0,
		"toe": 21.0,
	},
	"far": {
		"hip": Vector2(-5.0, -3.0),
		"knee": Vector2(-3.0, 46.0),
		"sole": Vector2(0.0, 60.0),
		"heel": -17.0,
		"toe": 16.0,
	},
}
const ARMS := {
	"near": {
		"shoulder": Vector2(-9.0, -58.0),
		"elbow": Vector2(15.05, 35.95),
		"fist": Vector2(36.95, 2.05),
	},
	"far": {
		"shoulder": Vector2(13.0, -57.0),
		"elbow": Vector2(3.3, 36.85),
		"fist": Vector2(26.7, 24.15),
	},
}
## Where the cloak hangs from, from the hips, with the torso upright.
const CLOAK := Vector2(-14.0, -69.0)
## The share of the torso's lean the hanging cloak follows; the rest is its own weight.
const CLOAK_FOLLOWS := 0.4
## From the near fist to the polearm's tip, in px: what the Charge's reach is measured with.
const TIP := 147.7
## The furthest a levelled polearm's tip may be in front of the feet: 90 px past the hurtbox.
const TIP_LIMIT := 145.0

## The animated properties, in the order [method _solve] gives their values.
const TRACKS: Array[String] = [
	"Shape/Hips:position",
	"Shape/Hips:rotation",
	"Shape/Hips/Torso:rotation",
	"Shape/Hips/Torso/Head:rotation",
	"Shape/Hips/Torso/ArmNear:rotation",
	"Shape/Hips/Torso/ArmNear/ForearmNear:rotation",
	"Shape/Hips/Torso/ArmNear/ForearmNear/Polearm:rotation",
	"Shape/Hips/Torso/ArmFar:rotation",
	"Shape/Hips/Torso/ArmFar/ForearmFar:rotation",
	"Shape/Hips/Cloak:position",
	"Shape/Hips/Cloak:rotation",
	"Shape/Hips/LegNear:rotation",
	"Shape/Hips/LegNear/ShinNear:rotation",
	"Shape/Hips/LegFar:rotation",
	"Shape/Hips/LegFar/ShinFar:rotation",
]

## A gait: one cycle's length in seconds, the share of it a foot is planted, how far the planted
## foot moves back and how high the other is lifted, in px. Backing off is drawn as the same steps
## forward, because the game plays it in reverse.
const WALK := {"cycle": 0.94, "stance": 0.6, "travel": 62.0, "lift": 9.0}
const RUN := {"cycle": 0.4, "stance": 0.3, "travel": 108.0, "lift": 26.0}
## How high a foot is lifted in the small steps that go nowhere along the lane, in px.
const STEP_LIFT := 6.0

## How far out of reach a foot and a far hand may be before it is reported, in px.
const REACH_SLACK := 0.1
const HAND_SLACK := 3.0

## Tries at raising a tilted foot onto its toe; each lands closer, and four are exact to the eye.
const STANDING_ATTEMPTS := 4

## How far a heel or toe may dip under the ground before the foot is raised, in px: too little to
## see.
const GROUND_SLACK := 1.5

## How a pose is reached from the one before it.
const EVEN := &"even"
const SMOOTH := &"smooth"
const FAST_START := &"fast_start"
const SLOW_START := &"slow_start"

## The polearm held level, its blade toward the way the Warlord faces.
const LEVEL := PI / 2.0

## The painted pose, and every value a pose can set: the hips' shift ([code]x[/code],
## [code]y[/code], down is positive); turns of the hips, torso, head and cloak, in radians; the near
## fist's place and each foot's, along the ground and above it; the polearm's turn from upright,
## forward being positive; how far down the haft the far fist is; and the way each elbow bends, 1
## down and back or -1 the other way.
const REST := {
	"x": 0.0, "y": 0.0, "hips": 0.0, "torso": 0.0, "head": 0.0, "cloak": 0.0,
	"fist": Vector2(43.0, 123.0), "haft": 0.0, "grip": 24.0, "elbow": 1.0, "far_elbow": 1.0,
	"near_foot": Vector2(13.0, 0.0), "far_foot": Vector2(-5.0, 0.0),
}
## The polearm drawn wide and back, the weight on the far leg.
const DRAWN := {
	"x": -7.0, "y": 9.0, "torso": -0.13, "head": 0.12, "cloak": -0.05,
	"fist": Vector2(-54.0, 186.0), "haft": -1.08, "elbow": -1.0,
	"near_foot": Vector2(26.0, 0.0), "far_foot": Vector2(-29.0, 0.0),
}
## The end of the draw-back, hanging there until the blow.
const DRAWN_FULL := {
	"x": -9.0, "y": 11.0, "torso": -0.19, "head": 0.18, "cloak": -0.08,
	"fist": Vector2(-60.0, 184.0), "haft": -1.2, "elbow": -1.0,
	"near_foot": Vector2(26.0, 0.0), "far_foot": Vector2(-29.0, 0.0),
}
## The sweep at its widest: the blade 205 px in front, which is as far as the blow reaches.
const SWEPT := {
	"x": 12.0, "y": 14.0, "torso": 0.24, "head": -0.12, "cloak": 0.14,
	"fist": Vector2(59.0, 118.0), "haft": 1.69,
	"near_foot": Vector2(38.0, 0.0), "far_foot": Vector2(-30.0, 0.0),
}
## The sweep spent, the blade low in front.
const SWEPT_LOW := {
	"x": 13.0, "y": 20.0, "torso": 0.34, "head": -0.18, "cloak": 0.18,
	"fist": Vector2(45.0, 88.0), "haft": 2.1,
	"near_foot": Vector2(38.0, 0.0), "far_foot": Vector2(-30.0, 0.0),
}
## The polearm levelled, knees bending.
const LEVELLED := {
	"x": -5.0, "y": 11.0, "torso": 0.12, "head": -0.1, "cloak": 0.1,
	"fist": Vector2(-5.0, 108.0), "haft": LEVEL,
	"near_foot": Vector2(33.0, 0.0), "far_foot": Vector2(-38.0, 0.0),
}
## Leaning on the planted polearm after the Charge.
const PROPPED := {
	"x": 7.0, "y": 18.0, "torso": 0.34, "head": 0.26, "cloak": 0.18,
	"fist": Vector2(52.0, 117.0), "haft": -0.3,
	"near_foot": Vector2(30.0, 0.0), "far_foot": Vector2(-22.0, 0.0),
}
## The polearm raised high in both hands.
const RAISED := {
	"y": 1.0, "torso": -0.08, "head": -0.12, "cloak": 0.04,
	"fist": Vector2(26.0, 222.0), "haft": 0.0,
	"near_foot": Vector2(17.0, 0.0), "far_foot": Vector2(-11.0, 0.0),
}
## Knocked back, the knees already giving.
const STRUCK := {
	"x": -8.0, "y": 13.0, "torso": -0.22, "head": -0.16, "cloak": 0.12,
	"fist": Vector2(30.0, 124.0), "haft": -0.2,
	"near_foot": Vector2(16.0, 0.0), "far_foot": Vector2(-24.0, 0.0),
}
## Drawn up tall, the chest open and the blade held low in front.
const OPENED := {
	"x": -2.0, "y": 2.0, "torso": -0.2, "head": -0.2, "cloak": 0.1,
	"fist": Vector2(22.0, 100.0), "haft": 2.3,
	"near_foot": Vector2(18.0, 0.0), "far_foot": Vector2(-16.0, 0.0),
}
## On both knees, held up by the polearm.
const KNEELING := {
	"x": 2.0, "y": 51.0, "torso": 0.2, "head": 0.26, "cloak": 0.6,
	"fist": Vector2(50.0, 117.0), "haft": -0.3,
	"near_foot": Vector2(-46.0, 0.0), "far_foot": Vector2(-58.0, 0.0),
}

var _library := AnimationLibrary.new()


func _initialize() -> void:
	var arguments := OS.get_cmdline_user_args()
	var output := arguments[0] if arguments.size() > 0 else OUTPUT
	_build_moving()
	_build_cleave()
	_build_charge()
	_build_reactions()
	var error := ResourceSaver.save(_library, output)
	if error != OK:
		push_error("cannot save %s: %s" % [output, error_string(error)])
		quit(1)
		return
	print("saved %d clips to %s" % [_library.get_animation_list().size(), output])
	print("walk_reference_speed: %.1f" % _ground_speed(WALK))
	print("run_reference_speed: %.1f" % _ground_speed(RUN))
	quit()


func _build_moving() -> void:
	_add_clip(&"idle", 2.5, 24, true, _breath)
	_add_clip(&"walk", WALK["cycle"], 36, true, _walk)
	_add_clip(&"shuffle", 0.9, 24, true, _shuffle)
	_add_clip(&"back_off", WALK["cycle"], 36, true, _back_off)
	_add_clip(&"align", 1.0, 24, true, _align)
	_add_clip(&"run", RUN["cycle"], 24, true, _run)


func _build_cleave() -> void:
	var wind_up: Array[Array] = [
		[0.0, REST, EVEN],
		[
			0.26,
			{
				"x": -2.0, "y": 5.0, "torso": -0.05, "head": 0.05, "fist": Vector2(4.0, 146.0),
				"haft": -0.5, "near_foot": Vector2(22.0, 3.0), "far_foot": Vector2(-18.0, 0.0),
			},
			SLOW_START,
		],
		[0.55, DRAWN, FAST_START],
		[1.0, DRAWN_FULL, SMOOTH],
	]
	_add_scrubbed(&"cleave_wind_up", wind_up, 36)
	var strike: Array[Array] = [
		[0.0, DRAWN_FULL, EVEN],
		[0.4, SWEPT, EVEN],
		[1.0, SWEPT_LOW, FAST_START],
	]
	_add_scrubbed(&"cleave_strike", strike, 30)
	var recovery: Array[Array] = [
		[0.0, SWEPT_LOW, EVEN],
		[
			0.3,
			_pose(SWEPT_LOW, {"y": 23.0, "torso": 0.36, "head": -0.2, "haft": 2.16}),
			SMOOTH,
		],
		[
			0.7,
			{
				"x": 2.0, "y": 8.0, "torso": 0.12, "head": -0.08, "fist": Vector2(40.0, 112.0),
				"haft": 0.9, "near_foot": Vector2(22.0, 4.0), "far_foot": Vector2(-16.0, 0.0),
			},
			SMOOTH,
		],
		[1.0, REST, SMOOTH],
	]
	_add_scrubbed(&"cleave_recovery", recovery, 30)


func _build_charge() -> void:
	var wind_up: Array[Array] = [
		[0.0, LEVELLED, EVEN],
		[
			0.55,
			_pose(LEVELLED, {
				"x": -9.0, "y": 24.0, "torso": 0.24, "head": -0.2, "cloak": 0.2,
				"fist": Vector2(-9.0, 95.0),
			}),
			SMOOTH,
		],
		[
			1.0,
			_pose(LEVELLED, {
				"x": -12.0, "y": 28.0, "torso": 0.3, "head": -0.26, "cloak": 0.24,
				"fist": Vector2(-13.0, 90.0),
			}),
			SMOOTH,
		],
	]
	_add_scrubbed(&"charge_wind_up", wind_up, 24)
	for key: Array in wind_up:
		var tip: float = key[1]["fist"].x + TIP
		if tip > TIP_LIMIT:
			push_warning("levelled polearm's tip %.1f px in front of the feet" % tip)
	var stagger: Array[Array] = [
		[
			0.0,
			{
				"x": 10.0, "y": 20.0, "torso": 0.4, "head": 0.1, "cloak": 0.3,
				"fist": Vector2(40.0, 104.0), "haft": 0.5,
				"near_foot": Vector2(34.0, 0.0), "far_foot": Vector2(-26.0, 0.0),
			},
			EVEN,
		],
		[0.14, PROPPED, FAST_START],
		[
			0.36,
			_pose(PROPPED, {"x": -3.0, "y": 11.0, "torso": 0.06, "head": 0.16, "cloak": 0.05}),
			SMOOTH,
		],
		[0.58, _pose(PROPPED, {"x": 6.0, "y": 16.0, "torso": 0.28, "head": 0.24}), SMOOTH],
		[0.74, _pose(PROPPED, {"x": 3.0, "y": 13.0, "torso": 0.2, "head": 0.14}), SMOOTH],
		[1.0, REST, SMOOTH],
	]
	_add_scrubbed(&"charge_stagger", stagger, 42)


func _build_reactions() -> void:
	var summon: Array[Array] = [
		[0.0, REST, EVEN],
		[
			0.12,
			{
				"y": 9.0, "torso": 0.08, "head": 0.06, "fist": Vector2(42.0, 116.0),
				"near_foot": Vector2(16.0, 0.0), "far_foot": Vector2(-10.0, 0.0),
			},
			SMOOTH,
		],
		[0.36, RAISED, FAST_START],
		[0.8, _pose(RAISED, {"torso": -0.12, "head": -0.16}), SMOOTH],
		[1.0, REST, SMOOTH],
	]
	_add_scrubbed(&"summon", summon, 36)
	var recoil: Array[Array] = [
		[0.0, STRUCK, EVEN],
		[0.3, _pose(STRUCK, {"x": -10.0, "y": 15.0, "torso": -0.26}), FAST_START],
		[1.0, REST, SMOOTH],
	]
	_add_scrubbed(&"recoil", recoil, 24)
	var shift: Array[Array] = [
		[
			0.0,
			{
				"y": 12.0, "torso": 0.2, "head": 0.2, "cloak": 0.12,
				"fist": Vector2(34.0, 96.0), "haft": 2.1,
				"near_foot": Vector2(18.0, 0.0), "far_foot": Vector2(-14.0, 0.0),
			},
			EVEN,
		],
		[0.4, OPENED, SMOOTH],
		[0.75, _pose(OPENED, {"torso": -0.24, "head": -0.26}), SMOOTH],
		[1.0, REST, SMOOTH],
	]
	_add_scrubbed(&"phase_shift", shift, 30)
	var dying: Array[Array] = [
		[0.0, _pose(STRUCK, {"head": 0.1}), EVEN],
		[
			0.22,
			{
				"x": -2.0, "y": 24.0, "torso": 0.1, "head": 0.2, "fist": Vector2(45.0, 118.0),
				"haft": -0.24, "near_foot": Vector2(10.0, 0.0), "far_foot": Vector2(-14.0, 0.0),
			},
			SMOOTH,
		],
		[0.46, KNEELING, SLOW_START],
		[0.75, _pose(KNEELING, {"torso": 0.3, "head": 0.42}), SMOOTH],
		[1.0, _pose(KNEELING, {"torso": 0.34, "head": 0.5}), SMOOTH],
	]
	_add_scrubbed(&"dying", dying, 42)


## A long, unhurried stride, the polearm carried upright and rocking with it.
func _walk(share: float) -> Array:
	var stride := cos(share * TAU)
	var bob := cos(share * TAU * 2.0 - 0.6)
	return _solve({
		"x": 1.0,
		"y": 6.5 + 1.6 * bob,
		"torso": 0.07 + 0.02 * bob,
		"head": -0.05 - 0.02 * bob,
		"cloak": 0.1 + 0.03 * sin(share * TAU * 2.0),
		"fist": Vector2(45.0 - 4.0 * stride, 117.0 - 2.0 * bob),
		"haft": 0.05 - 0.05 * stride,
		"near_foot": _striding_foot(WALK, share, 3.0),
		"far_foot": _striding_foot(WALK, share + 0.5, -2.0),
	})


## Upright, breathing slowly; it begins and ends in the painted pose, which the timed clips return
## to.
func _breath(share: float) -> Array:
	var breath := 0.5 - 0.5 * cos(share * TAU)
	return _solve({
		"torso": -0.025 * breath,
		"head": 0.02 * breath,
		"cloak": 0.02 * breath,
		"fist": Vector2(43.0, 123.0 + 1.5 * breath),
	})


## Small steps in the idle stance, for moving up and down the lane.
func _shuffle(share: float) -> Array:
	var bob := cos(share * TAU * 2.0)
	return _solve({
		"y": 4.0 + 1.2 * bob,
		"torso": 0.03,
		"head": -0.02,
		"cloak": 0.02 * sin(share * TAU),
		"fist": Vector2(43.0, 120.0 - 1.2 * bob),
		"near_foot": Vector2(13.0, _small_step(share)),
		"far_foot": Vector2(-5.0, _small_step(share + 0.5)),
	})


## Steps at the walk's ground speed, upright and wary, the polearm held across the body.
func _back_off(share: float) -> Array:
	var stride := cos(share * TAU)
	var bob := cos(share * TAU * 2.0 - 0.6)
	return _solve({
		"y": 8.0 + 1.6 * bob,
		"torso": -0.04 + 0.02 * bob,
		"head": 0.03,
		"cloak": -0.08,
		"fist": Vector2(37.0 - 2.0 * stride, 122.0 - 2.0 * bob),
		"haft": 0.5 + 0.03 * stride,
		"near_foot": _striding_foot(WALK, share, 3.0),
		"far_foot": _striding_foot(WALK, share + 0.5, -2.0),
	})


## Small steps into line, the knees bending and the polearm only half lowered: its way is not fixed
## until the warning begins.
func _align(share: float) -> Array:
	var bob := cos(share * TAU * 2.0)
	return _solve({
		"x": -2.0,
		"y": 11.0 + 1.2 * bob,
		"torso": 0.08,
		"head": -0.06,
		"cloak": 0.05,
		"fist": Vector2(24.0, 114.0 - 1.2 * bob),
		"haft": 0.9,
		"near_foot": Vector2(24.0, _small_step(share)),
		"far_foot": Vector2(-22.0, _small_step(share + 0.5)),
	})


## The Charge's run: low and leaning, the polearm level and steady.
func _run(share: float) -> Array:
	var bob := cos(share * TAU * 2.0 - 1.0)
	return _solve({
		"x": -2.0,
		"y": 19.0 + 3.0 * bob,
		"torso": 0.32 + 0.02 * bob,
		"head": -0.26,
		"cloak": 0.3 + 0.05 * sin(share * TAU * 2.0),
		"fist": Vector2(-6.0, 98.0 - 2.0 * bob),
		"haft": LEVEL,
		"near_foot": _striding_foot(RUN, share, 0.0),
		"far_foot": _striding_foot(RUN, share + 0.5, -4.0),
	})


## The speed a gait's planted feet move back at, in px/s.
func _ground_speed(gait: Dictionary) -> float:
	return gait["travel"] / (gait["stance"] * gait["cycle"])


## How high a foot is in a step on the spot: lifted in the first half of its share, then down.
func _small_step(share: float) -> float:
	return maxf(sin(share * TAU), 0.0) * STEP_LIFT


## Where a foot is, [param share] of the way through its [param gait]: back along the ground at a
## steady speed, then forward through the air. [param centre] is the middle of its travel.
func _striding_foot(gait: Dictionary, share: float, centre: float) -> Vector2:
	var stance: float = gait["stance"]
	var travel: float = gait["travel"]
	share = fposmod(share, 1.0)
	if share < stance:
		return Vector2(centre + travel * (0.5 - share / stance), 0.0)
	var swing := (share - stance) / (1.0 - stance)
	var eased := swing * swing * (3.0 - 2.0 * swing)
	return Vector2(centre + travel * (eased - 0.5), sin(swing * PI) * gait["lift"])


## [param base] with [param changes] over it.
func _pose(base: Dictionary, changes: Dictionary) -> Dictionary:
	var pose := base.duplicate()
	pose.merge(changes, true)
	return pose


## The value of every track in [constant TRACKS] for a pose.
func _solve(changes: Dictionary) -> Array:
	return _tracks(_held(_pose(REST, changes)))


## [param pose] with the near arm's turns, [code]arm[/code], [code]forearm[/code] and
## [code]polearm[/code], worked out from where the fist is and how the haft is turned.
func _held(pose: Dictionary) -> Dictionary:
	var held := pose.duplicate()
	var fist: Vector2 = pose["fist"]
	var lean: float = pose["hips"] + pose["torso"]
	var at := (Vector2(fist.x, -fist.y) - _hips_at(pose)).rotated(-lean)
	var turns := _arm_turns("near", at, pose["elbow"])
	held["arm"] = turns[0]
	held["forearm"] = turns[1]
	held["polearm"] = pose["haft"] - lean - turns[0] - turns[1]
	return held


## The value of every track for a pose whose near arm is worked out already. The far arm is worked
## out here, from where the polearm ends up, so its hand is on the haft in every blend of two poses.
func _tracks(pose: Dictionary) -> Array:
	var near: Dictionary = ARMS["near"]
	var shoulder: Vector2 = near["shoulder"]
	var elbow: Vector2 = near["elbow"]
	var fist: Vector2 = near["fist"]
	var arm: float = pose["arm"]
	var forearm: float = arm + pose["forearm"]
	var haft: float = forearm + pose["polearm"]
	var near_fist := shoulder + elbow.rotated(arm) + fist.rotated(forearm)
	var far_fist := near_fist + Vector2(0.0, pose["grip"]).rotated(haft)
	var far := _arm_turns("far", far_fist, pose["far_elbow"])
	var torso: float = pose["torso"]
	var hips := _hips_at(pose)
	var values := [
		hips, pose["hips"], torso, pose["head"], arm, pose["forearm"], pose["polearm"], far[0],
		far[1], CLOAK.rotated(torso), torso * CLOAK_FOLLOWS + pose["cloak"],
	]
	values += _standing("near", pose["near_foot"], hips)
	return values + _standing("far", pose["far_foot"], hips)


func _hips_at(pose: Dictionary) -> Vector2:
	return HIPS + Vector2(pose["x"], pose["y"])


## The upper arm's and forearm's turns that put a fist at [param at], from the torso's joint. A hand
## out of the arm's reach is reported, and the arm points at it.
func _arm_turns(side: String, at: Vector2, bend_way: float) -> Array[float]:
	var elbow: Vector2 = ARMS[side]["elbow"]
	var fist: Vector2 = ARMS[side]["fist"]
	var to_fist: Vector2 = at - ARMS[side]["shoulder"]
	var upper := elbow.length()
	var lower := fist.length()
	var missing := maxf(
			to_fist.length() - upper - lower, absf(upper - lower) - to_fist.length())
	if missing > (HAND_SLACK if side == "far" else REACH_SLACK):
		push_warning("%s hand out of reach by %.2f px" % [side, missing])
	var distance := clampf(
			to_fist.length(), absf(upper - lower) + 0.1, upper + lower - 0.02)
	var bend := acos(
			(upper * upper + distance * distance - lower * lower) / (2.0 * upper * distance))
	var elbow_angle := to_fist.angle() + bend * bend_way
	var to_hand := to_fist.normalized() * distance - Vector2.from_angle(elbow_angle) * upper
	var arm := elbow_angle - elbow.angle()
	var forearm := to_hand.angle() - fist.angle() - arm
	return [wrapf(arm, -PI, PI), wrapf(forearm, -PI, PI)]


## The turns of the leg with its sole at [param foot], raised as far as needed for neither heel nor
## toe to go under the ground: the foot is one piece with the shin, so a tilted shin stands on its
## toe.
func _standing(side: String, foot: Vector2, hips: Vector2) -> Array:
	var sole: Vector2 = LEGS[side]["sole"]
	var raised := foot
	for attempt: int in STANDING_ATTEMPTS:
		var turns := _leg_turns(side, raised, hips)
		var tilt: float = turns[0] + turns[1]
		var lowest := -INF
		for along: float in [LEGS[side]["heel"], 0.0, LEGS[side]["toe"]]:
			lowest = maxf(lowest, (sole + Vector2(along, 0.0)).rotated(tilt).y)
		raised.y = maxf(foot.y, lowest - sole.rotated(tilt).y - GROUND_SLACK)
	return _leg_turns(side, raised, hips)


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


## The track values at [param share] of a clip given as [code][share, pose, easing][/code] keys. The
## near arm is blended by its turns, so the fist swings in an arc; the feet by their places, so a
## planted foot stays planted.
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
	var from := _held(_pose(REST, keys[index][1]))
	var to := _held(_pose(REST, keys[index + 1][1]))
	# The short way round for the arm, and whatever the polearm then needs to end at its own turn.
	for part: String in ["arm", "forearm"]:
		var nearest: float = from[part] + angle_difference(from[part], to[part])
		to["polearm"] += to[part] - nearest
		to[part] = nearest
	var pose := {}
	for part: String in from:
		pose[part] = lerp(from[part], to[part], weight)
	pose["far_elbow"] = to["far_elbow"]
	return _tracks(pose)


## Adds a clip one second long, which the animator scrubs to Rust's progress.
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
