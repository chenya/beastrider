extends "res://tools/checks/grunt_check.gd"
## What the Ash Warlord's checks share, on top of the grunt's: the boss fight reached on the stage,
## a wait for one of its modes, and what the animator, the glow and the seams should be showing in
## each. Not run by itself; a check extends it and overrides [method _run].

## The values of the Rust [code]BossAction[/code], listed again because a check is compiled before
## the autoloads that [BossAnimSource] reads.
enum Action {
	ENTERING, DECIDING, APPROACHING, CLEAVE_WIND_UP, CLEAVE_ACTIVE, CLEAVE_RECOVERY,
	CHARGE_BACK_OFF, CHARGE_ALIGN, CHARGE_WIND_UP, CHARGING, CHARGE_STUNNED, STUNNED, PHASE_SHIFT,
	SUMMON, DYING,
}
## The clip of every mode but approaching, which depends on the boss's speed.
const MODE_CLIPS := {
	Action.ENTERING: &"walk", Action.DECIDING: &"idle", Action.CLEAVE_WIND_UP: &"cleave_wind_up",
	Action.CLEAVE_ACTIVE: &"cleave_strike", Action.CLEAVE_RECOVERY: &"cleave_recovery",
	Action.CHARGE_BACK_OFF: &"back_off", Action.CHARGE_ALIGN: &"align",
	Action.CHARGE_WIND_UP: &"charge_wind_up", Action.CHARGING: &"run",
	Action.CHARGE_STUNNED: &"charge_stagger", Action.STUNNED: &"recoil",
	Action.PHASE_SHIFT: &"phase_shift", Action.SUMMON: &"summon", Action.DYING: &"dying",
}
const LOOPING := [
	Action.ENTERING, Action.DECIDING, Action.APPROACHING, Action.CHARGE_BACK_OFF,
	Action.CHARGE_ALIGN, Action.CHARGING,
]
const WARNINGS := [Action.CLEAVE_WIND_UP, Action.CHARGE_WIND_UP]
const HIPS := "Shape/Hips"
const TORSO := "Shape/Hips/Torso"
const HEAD := "Shape/Hips/Torso/Head"
const POLEARM := "Shape/Hips/Torso/ArmNear/ForearmNear/Polearm"
const EMBER := [
	"Shape/Hips/Torso/ArmFar/Art/Glow", "Shape/Hips/Torso/ArmFar/ForearmFar/Art/Glow",
	"Shape/Hips/Torso/ArmNear/Art/Glow", "Shape/Hips/Torso/ArmNear/ForearmNear/Art/Glow",
	"Shape/Hips/Torso/ArmNear/ForearmNear/Polearm/Art/Glow",
]
const SEAMED := ["Shape/Hips/Torso/Art/Seam", "Shape/Hips/Torso/Head/Art/Seam"]
## Tuning that makes it choose nothing but one attack.
const ONLY_CLEAVES := {
	"boss.max_repeat": 99, "boss.phase_one.cleave_weight": 1, "boss.phase_one.charge_weight": 0,
	"boss.phase_two.cleave_weight": 1, "boss.phase_two.charge_weight": 0,
}
const ONLY_CHARGES := {
	"boss.max_repeat": 99, "boss.phase_one.cleave_weight": 0, "boss.phase_one.charge_weight": 1,
	"boss.phase_two.cleave_weight": 0, "boss.phase_two.charge_weight": 1,
}

var _warlord: Boss
var _seams_due := 0.0
var _outlines := {}


## Opens the stage at the boss fight, with [param changes] to the tuning, and steps until the
## Warlord is on its way in.
func _fight(changes := {}) -> void:
	_tune(changes)
	await _fresh()
	# A hit freeze left over from the last fight holds the stage's first step up, and until then it
	# has nothing to skip to.
	while _freeze.call("is_frozen") or _run_state.call("is_cast_frozen"):
		await _step()
	await _steps(2)
	_stage().skip_to_boss()
	_seams_due = 0.0
	for i: int in 60 * 20:
		await _step()
		_warlord = _stage().boss()
		if _warlord != null:
			return
	_check(false, "the Warlord came")


## As [method _fight], until it has walked in.
func _met(changes := {}) -> void:
	await _fight(changes)
	await _until_mode(Action.DECIDING, 60 * 15)


## Steps until the Warlord is in [param wanted]; false if it never is within [param limit] steps.
func _until_mode(wanted: int, limit := 60 * 20) -> bool:
	for i: int in limit:
		if not is_instance_valid(_warlord):
			return false
		if _warlord.mode() == wanted:
			return true
		await _step()
	return false


## Steps until the Warlord has left [param mode].
func _while_mode(mode: int) -> void:
	while is_instance_valid(_warlord) and _warlord.mode() == mode:
		await _step()


## The middle of the view, in the world.
func _middle() -> float:
	return (current_scene.get_node("StageCamera") as Camera2D).position.x + 640.0


## Puts the hero [param dx] px from the Warlord, toward the middle of the view, at its depth.
func _stand_off(dx: float) -> void:
	var side := 1.0 if _warlord.position.x < _middle() else -1.0
	_hero().position = _warlord.position + Vector2(side * dx, 0.0)


## One blow on the Warlord from behind, where its own miss; true once it has landed.
func _blow() -> bool:
	var health := _warlord.health()
	var behind := -_warlord.facing_x()
	var toward := "p1_left" if behind > 0.0 else "p1_right"
	_hero().position = _warlord.position + Vector2(behind * 95.0, 0.0)
	await _tap(toward, 1)
	Input.action_press("p1_attack")
	for i: int in 40:
		_hero().position = _warlord.position + Vector2(behind * 95.0, 0.0)
		await _step()
		if i == 1:
			Input.action_release("p1_attack")
		if _warlord.health() < health:
			return true
	return false


## Steps into phase two: health to the threshold, then blows until the shift begins.
func _to_shift() -> bool:
	_warlord.set_health_near_threshold()
	for i: int in 12:
		await _blow()
		if await _until_mode(Action.PHASE_SHIFT, 60 * 3):
			return true
	return false


func _boss_body() -> Node2D:
	return _warlord.get_node("Body") as Node2D


func _boss_player() -> AnimationPlayer:
	return _warlord.get_node("Body/Clips") as AnimationPlayer


func _boss_clip() -> StringName:
	return StringName(_boss_player().current_animation)


func _boss_share() -> float:
	return _boss_player().current_animation_position / _boss_player().current_animation_length


func _ember() -> float:
	return _warlord.get_node("Body/EnemyAnimator").call("glow_level")


func _seam_level() -> float:
	return _warlord.get_node("Body/Seams").call("level")


func _piece(path: String) -> Node2D:
	return _boss_body().get_node(path) as Node2D


## How many of the sprites at [param paths] are showing.
func _showing(paths: Array) -> int:
	var count := 0
	for path: String in paths:
		count += 1 if (_boss_body().get_node(path) as Sprite2D).visible else 0
	return count


func _due_ember() -> float:
	if not _warlord.mode() in WARNINGS or not _run_state.call("is_playing"):
		return 0.0
	var ramp: float = _tuning.call("telegraph_glow_ramp")
	return 1.0 if ramp <= 0.0 else minf(_warlord.mode_progress() / ramp, 1.0)


## Compares what the Warlord shows with what its mode calls for on this step, and counts every
## misfit: the clip, how far through a timed one it is, the ember glow and the seams. A mode a
## hero's blow has just put it in, after its own step, is drawn from the next step on.
func _watch_boss() -> void:
	if not is_instance_valid(_warlord) or _boss_clip() == &"":
		return
	var mode: int = _warlord.mode()
	var progress := _warlord.mode_progress()
	if mode in [Action.STUNNED, Action.PHASE_SHIFT, Action.DYING] and progress == 0.0:
		return
	_watched += 1
	var wanted: StringName = MODE_CLIPS.get(mode, &"walk")
	var timed := not mode in LOOPING
	if mode == Action.APPROACHING and absf(_warlord.velocity().x) < WALK_MIN_SPEED:
		wanted = &"shuffle"
	if mode != Action.DYING and not _run_state.call("is_playing"):
		wanted = &"idle"
		timed = false
	if mode == Action.PHASE_SHIFT:
		_seams_due = maxf(_seams_due, progress)
	elif mode != Action.DYING:
		_seams_due = 1.0 if _warlord.phase() == 2 else 0.0
	var fits := _boss_clip() == wanted and absf(_ember() - _due_ember()) < 0.001
	fits = fits and absf(_seam_level() - _seams_due) < 0.001
	if timed:
		fits = fits and absf(_boss_share() - progress) < 0.002
	if not fits:
		_misfits += 1
		if _misfits <= 5:
			print("  misfit: mode %d at %.3f shows %s at %.3f, due %s; ember %.2f of %.2f, " % [mode,
					progress, _boss_clip(), _boss_share(), wanted, _ember(), _due_ember()]
					+ "seams %.2f of %.2f" % [_seam_level(), _seams_due])


## The outermost painted pixels of [param art], row by row, in its texture's pixels.
func _outline(art: Sprite2D) -> PackedVector2Array:
	if _outlines.has(art.texture):
		return _outlines[art.texture]
	var image := art.texture.get_image()
	var found := PackedVector2Array()
	for y: int in image.get_height():
		var first := -1
		var last := -1
		for x: int in image.get_width():
			if image.get_pixel(x, y).a > 0.5:
				first = x if first < 0 else first
				last = x
		if first >= 0:
			found.append_array([Vector2(first, y), Vector2(last + 1, y),
					Vector2(first, y + 1), Vector2(last + 1, y + 1)])
	_outlines[art.texture] = found
	return found


## How far the polearm's painting reaches in front of the Warlord's middle, in px.
func _polearm_reach() -> float:
	var art := _piece(POLEARM + "/Art") as Sprite2D
	var to_world := art.global_transform
	var most := -INF
	for point: Vector2 in _outline(art):
		var at := to_world * (point + art.offset)
		most = maxf(most, (at.x - _warlord.global_position.x) * _warlord.facing_x())
	return most


## How far the polearm is from level, blade forward, in radians.
func _off_level() -> float:
	var along := _piece(POLEARM).global_transform.basis_xform(Vector2.UP).normalized()
	return absf(along.angle_to(Vector2(_warlord.facing_x(), 0.0)))


## Everything that should hold still in a freeze.
func _held_pose() -> Array:
	return [_boss_clip(), _boss_player().current_animation_position, _ember(), _seam_level(),
			_piece(TORSO).rotation, _piece("Shape/Hips/Cloak/Art").rotation]


## Freezes the action as a landed blow does, and reports whether the Warlord held still.
func _holds_in_hit_freeze() -> bool:
	_freeze.call("freeze", 0.2)
	await _step()
	var held := _held_pose()
	var same := true
	var count := 0
	while _freeze.call("is_frozen"):
		same = same and _held_pose() == held
		count += 1
		await _step()
	return same and count >= 10


## Casts, and reports whether the Warlord held still meanwhile.
func _holds_in_cast() -> bool:
	_hero().refill_magic()
	await _tap("p1_magic", 1)
	for i: int in 10:
		if _run_state.call("is_cast_frozen"):
			break
		await _step()
	await _step()
	var held := _held_pose()
	var same := true
	var count := 0
	while _run_state.call("is_cast_frozen"):
		same = same and _held_pose() == held
		count += 1
		await _step()
	return same and count >= 10
