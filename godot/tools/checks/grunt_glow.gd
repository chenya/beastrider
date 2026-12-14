extends "res://tools/checks/grunt_check.gd"
## The telegraph's glow on the grunt's striking arm and blade: up to full by the tuned share of the
## wind-up, held, and gone on the first step the blow can land; gone at once when hit, knocked down or
## killed, and when the hero falls; held through both freezes; each grunt shows its own. Its colour,
## strength and ramp follow the tuning on the step after a reload, and a bad value is turned down by
## name. Changes the tuning file and puts it back.
## Usage: `godot --path godot --fixed-fps 60 --disable-vsync -s res://tools/checks/grunt_glow.gd`.


func _run() -> void:
	await _swell()
	await _cut_short()
	await _frozen()
	await _each_its_own()
	await _live()
	await _hero_falls()


func _winding(at := Vector2(440.0, 560.0)) -> Enemy:
	await _fresh()
	var grunt := _grunt(at)
	await _until(grunt, WIND_UP)
	return grunt


func _swell() -> void:
	var grunt := await _winding()
	var ramp: float = _tuning.call("telegraph_glow_ramp")
	var last := 0.0
	var rising := true
	var held := true
	var first_full := -1.0
	while grunt.state() == WIND_UP:
		var level := _glow(grunt)
		rising = rising and level >= last
		last = level
		if level >= 1.0 and first_full < 0.0:
			first_full = grunt.phase_progress()
		if first_full >= 0.0:
			held = held and level == 1.0 and _shown(grunt) == 3
		await _step()
	_check(rising and held and first_full >= ramp and first_full < ramp + 0.05,
			"full by %.2f of the wind-up (tuned %.2f), then held" % [first_full, ramp])
	_check(grunt.state() == ACTIVE and _glow(grunt) == 0.0 and _shown(grunt) == 0,
			"gone on the first step the blow can land")


func _cut_short() -> void:
	var grunt := await _winding()
	await _strike(grunt)
	_check(grunt.state() == HIT_STUN and _glow(grunt) == 0.0 and _shown(grunt) == 0, "gone when hit")
	_tune({"magic.damage_per_charge": 1})
	grunt = await _winding()
	await _cast(grunt)
	_check(grunt.state() == KNOCKED_DOWN and _glow(grunt) == 0.0 and _shown(grunt) == 0,
			"gone when knocked down")
	_tune({"magic.damage_per_charge": 60})
	grunt = await _winding()
	await _cast(grunt)
	_check(is_instance_valid(grunt) and grunt.state() == DYING and _glow(grunt) == 0.0
			and _shown(grunt) == 0, "gone when killed")
	_restore()


func _frozen() -> void:
	var grunt := await _winding()
	await _steps(2)
	_freeze.call("freeze", 0.2)
	await _step()
	var level := _glow(grunt)
	var same := true
	while _freeze.call("is_frozen"):
		same = same and _glow(grunt) == level and _shown(grunt) == 3
		await _step()
	_check(same and level > 0.0 and level < 1.0, "the hit freeze holds it at %.2f" % level)
	_hero().refill_magic()
	await _tap("p1_magic", 1)
	for i: int in 10:
		if _run_state.call("is_cast_frozen"):
			break
		await _step()
	await _step()
	level = _glow(grunt)
	same = _run_state.call("is_cast_frozen")
	while _run_state.call("is_cast_frozen"):
		same = same and _glow(grunt) == level and _shown(grunt) == 3
		await _step()
	_check(same and level > 0.0, "the cast freeze holds it at %.2f" % level)


func _each_its_own() -> void:
	await _fresh()
	var grunts: Array[Enemy] = [_grunt(Vector2(380.0, 560.0)), _grunt(Vector2(960.0, 560.0)),
			_grunt(Vector2(300.0, 600.0)), _grunt(Vector2(1000.0, 520.0))]
	var both := 0
	var differed := 0
	_misfits = 0
	for i: int in 60 * 40:
		await _step()
		var levels: Array[float] = []
		for grunt: Enemy in grunts:
			_watch(grunt)
			if grunt.state() == WIND_UP:
				levels.append(_glow(grunt))
		if levels.size() >= 2:
			both += 1
			differed += 1 if levels.max() != levels.min() else 0
	_check(_misfits == 0, "four grunts, each glowing only in its own wind-up")
	print("  steps with two winding up at once: %d, at different levels on %d" % [both, differed])


func _live() -> void:
	var grunt := await _winding()
	await _steps(8)
	_tune({"look.telegraph_glow_color": "#204080"})
	await _step()
	await _step()
	_check(_modulate(grunt).b > _modulate(grunt).r, "a new colour shows on the next step")
	_tune({"look.telegraph_glow_strength": 0.5})
	await _step()
	await _step()
	var half := _modulate(grunt).r
	_restore()
	await _step()
	await _step()
	_check(is_equal_approx(_modulate(grunt).r, half * 3.0), "a new strength shows on the next step")
	_tune({"look.telegraph_glow_ramp": 1.0})
	await _step()
	await _step()
	_check(grunt.state() == WIND_UP and absf(_glow(grunt) - grunt.phase_progress()) < 0.001,
			"a new ramp shows on the next step")
	_tune({"look.telegraph_glow_ramp": 0})
	grunt = await _winding()
	_check(_glow(grunt) == 1.0, "a ramp of 0 is full from the first step")
	_restore()
	for bad: Array in [["look.telegraph_glow_color", "ember"], ["look.telegraph_glow_strength", -1],
			["look.telegraph_glow_ramp", 1.5], ["look.enemy_world_rim", -1]]:
		_tune({"look.telegraph_glow_color": "#204080"})
		var kept: Color = _tuning.call("telegraph_glow_color")
		_tune({bad[0]: bad[1]})
		var field: String = _tuning.call("rejected_field")
		_check(field == bad[0] and _tuning.call("telegraph_glow_color") == kept,
				"%s = %s is turned down by name (%s), the look kept" % [bad[0], bad[1], field])
	_restore()


func _hero_falls() -> void:
	_tune({"enemies.grunt.attack.damage": 100})
	await _fresh()
	var grunts := [_grunt(Vector2(380.0, 560.0)), _grunt(Vector2(960.0, 560.0))]
	var caught := false
	for i: int in 60 * 30:
		await _step(true)
		if not _run_state.call("is_playing"):
			break
	await _step(true)
	var dark := true
	for grunt: Enemy in grunts:
		caught = caught or grunt.state() == WIND_UP
		dark = dark and _glow(grunt) == 0.0 and _shown(grunt) == 0
	_check(not _run_state.call("is_playing") and dark, "off once the hero has fallen")
	print("  a grunt was caught in its wind-up: %s" % caught)
	_restore()


func _modulate(grunt: Enemy) -> Color:
	return (_body(grunt).get_node(GLOWING[2]) as Sprite2D).self_modulate


func _shown(grunt: Enemy) -> int:
	var count := 0
	for path: String in GLOWING:
		count += 1 if (_body(grunt).get_node(path) as Sprite2D).visible else 0
	return count
