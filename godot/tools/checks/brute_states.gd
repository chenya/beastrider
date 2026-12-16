extends "res://tools/checks/brute_check.gd"
## Every state of the brute shows its own clip, and a timed clip is exactly as far along as the
## rules are, at today's tuning and after the times are changed and reloaded:
## - the strike's widest reach falls while the blow can land;
## - a blow in its wind-up, strike or recovery changes neither its clip nor its timing;
## - knocked down it falls, lies and is up when the time is out; a second spell does not make it
##   fall again, unless it was nearly up; killed while down it stays down, unless it was nearly up;
## - the hit freeze and the cast freeze hold the pose; with the hero dead it stands idle;
## - Ashen Stand's brutes, the extra one of a two-player run and one sent with F7 are the same
##   scene and follow the same rules.
## Changes the tuning file and puts it back.
## Usage:
## `godot --path godot --fixed-fps 60 --disable-vsync -s res://tools/checks/brute_states.gd`.

const CLUB_ART := "Shape/Hips/Torso/ArmNear/ForearmNear/Club/Art"
const TORSO := "Shape/Hips/Torso"
const MILD := {"magic.damage_per_charge": 1}


func _run() -> void:
	await _swings("at today's tuning", {})
	await _swings("after the times are changed and reloaded", {
		"enemies.brute.attack.wind_up_time": 0.9, "enemies.brute.attack.active_time": 0.3,
		"enemies.brute.attack.recovery_time": 0.2, "enemies.brute.hit_stun_time": 0.7,
	})
	await _struck_in_its_attack()
	await _knocked_down()
	await _knocked_again(0.3, &"knocked_again")
	await _knocked_again(0.93, &"knocked_down")
	await _killed_down(0.4, &"dying_lying")
	await _killed_down(0.93, &"dying")
	await _frozen()
	await _hero_dead()
	await _elsewhere("Ashen Stand", "res://arena.tscn")
	await _elsewhere("a two-player run", "res://stage.tscn", "p2_attack")
	await _elsewhere("sent with F7", "res://stage.tscn", "debug_spawn_brute")


func _swings(when: String, changes: Dictionary) -> void:
	await _fresh()
	var brute := _brute(Vector2(200.0, 560.0))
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
		_watch(brute)
		seen[brute.state()] = true
		if brute.state() in [WIND_UP, ACTIVE, RECOVERY]:
			var tip := _reach(brute)
			if tip > reach:
				reach = tip
				reach_state = brute.state()
		elif reach > 0.0:
			swings += 1
			in_active += 1 if reach_state == ACTIVE else 0
			reach = 0.0
	for tries: int in 5:
		await _until(brute, WAITING)
		if await _strike(brute):
			break
	await _step()
	# The stagger, and the wait for its next turn after it.
	for i: int in 90:
		_watch(brute)
		seen[brute.state()] = true
		await _step()
	_check(_misfits == 0 and seen.size() >= 7,
			"%s every state shows its clip, in step with the rules (%d states)" % [when, seen.size()])
	_check(swings >= 2 and in_active == swings,
			"%s the widest reach falls while the blow can land (%d of %d swings)"
			% [when, in_active, swings])
	_restore()


## How far the club's painting reaches ahead of the brute's feet, in px.
func _reach(brute: Enemy) -> float:
	var art := _body(brute).get_node(CLUB_ART) as Sprite2D
	var size := art.texture.get_size()
	var most := -INF
	for corner: Vector2 in [Vector2.ZERO, Vector2(size.x, 0.0), size, Vector2(0.0, size.y)]:
		var at := art.global_transform * (corner + art.offset)
		most = maxf(most, (at.x - brute.global_position.x) * brute.facing_x())
	return most


## Strikes it once in each part of its attack, from behind.
func _struck_in_its_attack() -> void:
	var times := {WIND_UP: 0.7, ACTIVE: 0.5, RECOVERY: 0.6}
	_tune({
		"enemies.brute.attack.wind_up_time": times[WIND_UP],
		"enemies.brute.attack.active_time": times[ACTIVE],
		"enemies.brute.attack.recovery_time": times[RECOVERY],
	})
	for part: int in times:
		await _fresh()
		var brute := _brute(Vector2(440.0, 560.0))
		# Behind it before the blow can land, or the hero would be struck first.
		await _until(brute, WIND_UP)
		while part != WIND_UP and brute.state() == WIND_UP:
			if brute.phase_progress() > 0.9:
				_hero().position = brute.position - Vector2(60.0 * brute.facing_x(), 0.0)
			await _step()
		await _until(brute, part)
		var health := brute.health()
		var before := brute.phase_progress()
		_misfits = 0
		_swing_from_behind(brute)
		var steps := 0
		var struck_in := -1
		while brute.state() == part:
			_watch(brute)
			if struck_in < 0 and brute.health() < health:
				struck_in = brute.state()
			steps += 0 if _freeze.call("is_frozen") else 1
			await _step()
		var left: float = times[part] * (1.0 - before)
		_check(struck_in == part and _misfits == 0 and absf(steps / 60.0 - left) < 0.05,
				"struck in its %s it keeps its clip and its timing (%.2f s of %.2f)"
				% [TIMED[part], steps / 60.0, left])
	_restore()


## A waiting brute beside a hero whose spell only scratches, knocked down.
func _down() -> Enemy:
	_tune(MILD)
	await _fresh()
	var brute := _brute(Vector2(480.0, 560.0))
	await _until(brute, WAITING)
	await _cast(brute)
	await _until(brute, KNOCKED_DOWN, 60)
	return brute


func _hips_turn(brute: Enemy) -> float:
	return (_body(brute).get_node("Shape/Hips") as Node2D).rotation


func _knocked_down() -> void:
	var brute := await _down()
	_misfits = 0
	var steps := 0
	var lay := false
	var last := 0.0
	var clips := {}
	while brute.state() == KNOCKED_DOWN:
		_watch(brute)
		clips[_clip(brute)] = true
		lay = lay or _hips_turn(brute) < -1.2
		last = _hips_turn(brute)
		steps += 0 if _run_state.call("is_cast_frozen") or _freeze.call("is_frozen") else 1
		await _step()
	var time: float = JSON.parse_string(_original)["magic"]["knockdown_time"]
	_check(_misfits == 0 and lay and clips.keys() == [&"knocked_down"],
			"knocked down, it falls and lies flat, in step with the rules")
	_check(absf(last) < 0.1 and absf(steps / 60.0 - time) < 0.05,
			"it is back on its feet when the knockdown ends (%.2f s of %.2f)" % [steps / 60.0, time])


func _wait_for_share(brute: Enemy, share: float) -> void:
	while brute.state() == KNOCKED_DOWN and brute.phase_progress() < share:
		await _step()


func _knocked_again(share: float, wanted: StringName) -> void:
	var brute := await _down()
	# The cast takes a moment in which the knockdown may still run on; start it early enough.
	await _wait_for_share(brute, share - 0.02)
	var before := _hips_turn(brute)
	await _cast(brute)
	await _step()
	var clip := _clip(brute)
	_check(brute.state() == KNOCKED_DOWN and clip == wanted,
			"a second spell at %.2f of the knockdown shows %s (%s)" % [share, wanted, clip])
	_check(absf(_hips_turn(brute) - before) < 0.45,
			"and the body does not jump (%.2f to %.2f)" % [before, _hips_turn(brute)])
	_misfits = 0
	while brute.state() == KNOCKED_DOWN:
		_watch(brute)
		_misfits += 0 if _clip(brute) == wanted else 1
		await _step()
	_check(_misfits == 0, "and it keeps to that clip until it is up")


func _killed_down(share: float, wanted: StringName) -> void:
	var brute := await _down()
	await _wait_for_share(brute, share - 0.02)
	var before := _hips_turn(brute)
	_restore()
	_tune({"magic.damage_per_charge": 200})
	await _cast(brute)
	var ok := is_instance_valid(brute) and brute.state() == DYING
	_misfits = 0
	var first := _hips_turn(brute) if ok else INF
	var steps := 0
	while is_instance_valid(brute) and not brute.is_queued_for_deletion() and ok:
		_watch(brute)
		_misfits += 0 if _clip(brute) == wanted else 1
		steps += 1
		await _step()
	_check(ok and _misfits == 0 and steps > 5,
			"killed at %.2f of the knockdown it shows %s to the end" % [share, wanted])
	_check(absf(first - before) < 0.45, "and the body does not jump (%.2f to %.2f)" % [before, first])
	_restore()


func _frozen() -> void:
	await _fresh()
	var brute := _brute(Vector2(200.0, 560.0))
	await _steps(20)
	for moment: String in ["walking", "winding up"]:
		if moment == "winding up":
			await _until(brute, WIND_UP)
			await _steps(6)
		_freeze.call("freeze", 0.2)
		await _step()
		var held := _pose_of(brute)
		var same := true
		var count := 0
		while _freeze.call("is_frozen"):
			same = same and _pose_of(brute) == held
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
		held = _pose_of(brute)
		same = true
		count = 0
		while _run_state.call("is_cast_frozen"):
			same = same and _pose_of(brute) == held
			count += 1
			await _step()
		_check(same and count >= 10, "the cast freeze holds the pose while %s (%d steps)"
				% [moment, count])
		await _fresh()
		brute = _brute(Vector2(200.0, 560.0))


func _pose_of(brute: Enemy) -> Array:
	var body := _body(brute)
	return [_clip(brute), _player(brute).current_animation_position, _glow(brute),
			(body.get_node(TORSO) as Node2D).rotation,
			(body.get_node("Shape/Hips/LegNear") as Node2D).rotation]


func _hero_dead() -> void:
	_tune({"enemies.brute.attack.damage": 100})
	await _fresh()
	var brutes := [_brute(Vector2(300.0, 560.0)), _brute(Vector2(980.0, 560.0))]
	for i: int in 60 * 20:
		await _step(true)
		if not _run_state.call("is_playing"):
			break
	await _step(true)
	_misfits = 0
	for i: int in 60:
		await _step(true)
		for brute: Enemy in brutes:
			_watch(brute)
			_misfits += 0 if _clip(brute) == &"idle" and _glow(brute) == 0.0 else 1
	_check(not _run_state.call("is_playing") and _misfits == 0,
			"with the hero dead every brute stands idle, no glow")
	_restore()


## Watches every brute that comes up by itself in [param scene], after [param press] if given. A
## strong spell every few seconds clears the waves on the way to them.
func _elsewhere(place: String, scene: String, press := "") -> void:
	_tune({"magic.damage_per_charge": 200})
	await _fresh(Vector2(640.0, 560.0), scene)
	_misfits = 0
	_watched = 0
	var seen := {}
	var same_scene := true
	for i: int in 60 * 60:
		await _step()
		if i == 60 and press == "debug_spawn_brute":
			await _press(press)
		elif i == 60 and press != "":
			await _tap(press)
			# Its second wave has no brute for one player, and one for two.
			_stage().skip_to_next_encounter()
		if i % 420 == 400:
			_hero().refill_magic()
			Input.action_press("p1_magic")
		elif i % 420 == 405:
			Input.action_release("p1_magic")
		for enemy: Enemy in _enemies():
			if str(enemy.kind).to_lower() != "brute":
				continue
			seen[enemy.get_instance_id()] = true
			same_scene = same_scene and enemy.scene_file_path == BRUTE_SCENE
			_watch(enemy)
		# The first one is enough there: later waves have brutes of their own.
		if press != "" and not seen.is_empty() and not _has_brute():
			break
	_restore()
	var joined := press != "p2_attack" or _stage().hero(2) != null
	_check(seen.size() > 0 and same_scene and joined,
			"%s: %d brutes, each the painted scene" % [place, seen.size()])
	_check(_misfits == 0 and _watched > 100,
			"%s: clips, timing and glow fit on all %d steps" % [place, _watched])


func _has_brute() -> bool:
	for enemy: Enemy in _enemies():
		if str(enemy.kind).to_lower() == "brute":
			return true
	return false
