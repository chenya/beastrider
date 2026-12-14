extends "res://tools/checks/grunt_check.gd"
## Every state of the grunt shows its own clip, and a timed clip is exactly as far along as the rules
## are, at today's tuning and after the times are changed and reloaded:
## - the strike's widest reach falls while the blow can land;
## - knocked down it falls, lies and is up when the time is out; a second spell does not make it fall
##   again, unless it was nearly up; killed while down it stays down, unless it was nearly up;
## - the hit freeze and the cast freeze hold the pose; with the hero dead it stands idle;
## - the Warlord's summoned grunts and Ashen Stand's are the same scene and follow the same rules.
## Changes the tuning file and puts it back.
## Usage: `godot --path godot --fixed-fps 60 --disable-vsync -s res://tools/checks/grunt_states.gd`.

const BLADE_ART := "Shape/Hips/Torso/ArmNear/ForearmNear/Blade/Art"
const TORSO := "Shape/Hips/Torso"
const MILD := {"magic.damage_per_charge": 1}


func _run() -> void:
	await _swings("at today's tuning", {})
	await _swings("after the times are changed and reloaded", {
		"enemies.grunt.attack.wind_up_time": 0.9, "enemies.grunt.attack.active_time": 0.3,
		"enemies.grunt.attack.recovery_time": 0.2, "enemies.grunt.hit_stun_time": 0.7,
		"beast.tail.wind_up_time": 1.0,
	})
	await _knocked_down()
	await _knocked_again(0.3, &"knocked_again")
	await _knocked_again(0.93, &"knocked_down")
	await _killed_down(0.4, &"dying_lying")
	await _killed_down(0.93, &"dying")
	await _frozen()
	await _hero_dead()
	await _elsewhere("Ashen Stand", "res://arena.tscn")
	await _elsewhere("the Warlord's fight", "res://stage.tscn")


func _swings(when: String, changes: Dictionary) -> void:
	await _fresh()
	var grunt := _grunt(Vector2(200.0, 560.0))
	await _steps(30)
	_tune(changes)
	_misfits = 0
	var seen := {}
	var in_active := 0
	var swings := 0
	var reach := 0.0
	var reach_state := -1
	for i: int in 60 * 14:
		await _step()
		_watch(grunt)
		seen[grunt.state()] = true
		if grunt.state() in [WIND_UP, ACTIVE, RECOVERY]:
			var tip := _reach(grunt)
			if tip > reach:
				reach = tip
				reach_state = grunt.state()
		elif reach > 0.0:
			swings += 1
			in_active += 1 if reach_state == ACTIVE else 0
			reach = 0.0
	for tries: int in 5:
		await _until(grunt, WAITING)
		if await _strike(grunt):
			break
	await _step()
	# The stagger, and the wait for its next turn after it.
	for i: int in 90:
		_watch(grunt)
		seen[grunt.state()] = true
		await _step()
	_check(_misfits == 0 and seen.size() >= 7,
			"%s every state shows its clip, in step with the rules (%d states)" % [when, seen.size()])
	_check(swings >= 2 and in_active == swings,
			"%s the widest reach falls while the blow can land (%d of %d swings)"
			% [when, in_active, swings])
	_restore()


## How far the blade's painting reaches ahead of the grunt's feet, in px.
func _reach(grunt: Enemy) -> float:
	var art := _body(grunt).get_node(BLADE_ART) as Sprite2D
	var size := art.texture.get_size()
	var most := -INF
	for corner: Vector2 in [Vector2.ZERO, Vector2(size.x, 0.0), size, Vector2(0.0, size.y)]:
		var at := art.global_transform * (corner + art.offset)
		most = maxf(most, (at.x - grunt.global_position.x) * grunt.facing_x())
	return most


## A waiting grunt beside a hero whose spell only scratches, knocked down.
func _down() -> Enemy:
	_tune(MILD)
	await _fresh()
	var grunt := _grunt(Vector2(480.0, 560.0))
	await _until(grunt, WAITING)
	await _cast(grunt)
	await _until(grunt, KNOCKED_DOWN, 60)
	return grunt


func _hips_turn(grunt: Enemy) -> float:
	return (_body(grunt).get_node("Shape/Hips") as Node2D).rotation


func _knocked_down() -> void:
	var grunt := await _down()
	_misfits = 0
	var steps := 0
	var lay := false
	var last := 0.0
	var clips := {}
	while grunt.state() == KNOCKED_DOWN:
		_watch(grunt)
		clips[_clip(grunt)] = true
		lay = lay or _hips_turn(grunt) < -1.3
		last = _hips_turn(grunt)
		steps += 0 if _run_state.call("is_cast_frozen") or _freeze.call("is_frozen") else 1
		await _step()
	var time: float = JSON.parse_string(_original)["magic"]["knockdown_time"]
	_check(_misfits == 0 and lay and clips.keys() == [&"knocked_down"],
			"knocked down, it falls and lies flat, in step with the rules")
	_check(absf(last) < 0.1 and absf(steps / 60.0 - time) < 0.05,
			"it is back on its feet when the knockdown ends (%.2f s of %.2f)" % [steps / 60.0, time])


func _wait_for_share(grunt: Enemy, share: float) -> void:
	while grunt.state() == KNOCKED_DOWN and grunt.phase_progress() < share:
		await _step()


func _knocked_again(share: float, wanted: StringName) -> void:
	var grunt := await _down()
	# The cast takes a moment in which the knockdown may still run on; start it early enough.
	await _wait_for_share(grunt, share - 0.02)
	var before := _hips_turn(grunt)
	await _cast(grunt)
	await _step()
	var clip := _clip(grunt)
	_check(grunt.state() == KNOCKED_DOWN and clip == wanted,
			"a second spell at %.2f of the knockdown shows %s (%s)" % [share, wanted, clip])
	_check(absf(_hips_turn(grunt) - before) < 0.45,
			"and the body does not jump (%.2f to %.2f)" % [before, _hips_turn(grunt)])
	_misfits = 0
	while grunt.state() == KNOCKED_DOWN:
		_watch(grunt)
		_misfits += 0 if _clip(grunt) == wanted else 1
		await _step()
	_check(_misfits == 0, "and it keeps to that clip until it is up")


func _killed_down(share: float, wanted: StringName) -> void:
	var grunt := await _down()
	await _wait_for_share(grunt, share - 0.02)
	var before := _hips_turn(grunt)
	_restore()
	_tune({"magic.damage_per_charge": 60})
	await _cast(grunt)
	var ok := is_instance_valid(grunt) and grunt.state() == DYING
	_misfits = 0
	var first := _hips_turn(grunt) if ok else INF
	var steps := 0
	while is_instance_valid(grunt) and not grunt.is_queued_for_deletion() and ok:
		_watch(grunt)
		_misfits += 0 if _clip(grunt) == wanted else 1
		steps += 1
		await _step()
	_check(ok and _misfits == 0 and steps > 5,
			"killed at %.2f of the knockdown it shows %s to the end" % [share, wanted])
	_check(absf(first - before) < 0.45, "and the body does not jump (%.2f to %.2f)" % [before, first])
	_restore()


func _frozen() -> void:
	await _fresh()
	var grunt := _grunt(Vector2(200.0, 560.0))
	await _steps(20)
	for moment: String in ["walking", "winding up"]:
		if moment == "winding up":
			await _until(grunt, WIND_UP)
			await _steps(6)
		_freeze.call("freeze", 0.2)
		await _step()
		var held := _pose_of(grunt)
		var same := true
		var count := 0
		while _freeze.call("is_frozen"):
			same = same and _pose_of(grunt) == held
			count += 1
			await _step()
		_check(same and count >= 10, "the hit freeze holds the pose while %s" % moment)
		_hero().refill_magic()
		await _tap("p1_magic", 1)
		for i: int in 10:
			if _run_state.call("is_cast_frozen"):
				break
			await _step()
		await _step()
		held = _pose_of(grunt)
		same = true
		count = 0
		while _run_state.call("is_cast_frozen"):
			same = same and _pose_of(grunt) == held
			count += 1
			await _step()
		_check(same and count >= 10, "the cast freeze holds the pose while %s (%d steps)"
				% [moment, count])
		await _fresh()
		grunt = _grunt(Vector2(200.0, 560.0))


func _pose_of(grunt: Enemy) -> Array:
	var body := _body(grunt)
	return [_clip(grunt), _player(grunt).current_animation_position, _glow(grunt),
			(body.get_node(TORSO) as Node2D).rotation,
			(body.get_node("Shape/Hips/LegNear") as Node2D).rotation]


func _hero_dead() -> void:
	_tune({"enemies.grunt.attack.damage": 100})
	await _fresh()
	var grunts := [_grunt(Vector2(300.0, 560.0)), _grunt(Vector2(980.0, 560.0))]
	for i: int in 60 * 20:
		await _step(true)
		if not _run_state.call("is_playing"):
			break
	await _step(true)
	_misfits = 0
	for i: int in 60:
		await _step(true)
		for grunt: Enemy in grunts:
			_watch(grunt)
			_misfits += 0 if _clip(grunt) == &"idle" and _glow(grunt) == 0.0 else 1
	_check(not _run_state.call("is_playing") and _misfits == 0,
			"with the hero dead every grunt stands idle, no glow")
	_restore()


## Watches every grunt that comes up by itself in [param scene].
func _elsewhere(place: String, scene: String) -> void:
	await _fresh(Vector2(640.0, 560.0), scene)
	if scene.ends_with("stage.tscn"):
		_stage().skip_to_boss()
	_misfits = 0
	_watched = 0
	var seen := {}
	var same_scene := true
	for i: int in 60 * 60:
		await _step()
		if i > 60 * 10 and i % 300 == 0 and scene.ends_with("stage.tscn") and _stage().boss() != null:
			_stage().boss().set_health_near_threshold()
			_hero().refill_magic()
			Input.action_press("p1_magic")
		elif i % 300 == 5:
			Input.action_release("p1_magic")
		for enemy: Enemy in _enemies():
			if str(enemy.kind).to_lower() != "grunt":
				continue
			seen[enemy.get_instance_id()] = true
			same_scene = same_scene and enemy.scene_file_path == GRUNT_SCENE
			_watch(enemy)
	_check(seen.size() > 0 and same_scene, "%s: its %d grunts are the painted scene" % [place, seen.size()])
	_check(_misfits == 0, "%s: clips, timing and glow fit on all %d steps" % [place, _watched])
