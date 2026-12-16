extends "res://tools/checks/brute_check.gd"
## The telegraph's glow on the brute's striking arm and club: up to full by the tuned share of the
## wind-up, held, and gone on the first step the blow can land, also once the wind-up's time is
## changed and reloaded; gone at once when knocked down or killed, and when the hero falls; held
## through both freezes; each brute shows its own. A blow does not break a brute's wind-up off, so
## that is in [code]brute_flash.gd[/code], and what the shared glow values do is in
## [code]grunt_glow.gd[/code].
## Changes the tuning file and puts it back.
## Usage: `godot --path godot --fixed-fps 60 --disable-vsync -s res://tools/checks/brute_glow.gd`.


func _run() -> void:
	await _swell("at today's tuning")
	_tune({"enemies.brute.attack.wind_up_time": 1.2})
	await _swell("with a longer wind-up, reloaded")
	_restore()
	await _cut_short()
	await _frozen()
	await _each_its_own()
	await _hero_falls()


func _winding(at := Vector2(440.0, 560.0)) -> Enemy:
	await _fresh()
	var brute := _brute(at)
	await _until(brute, WIND_UP)
	return brute


func _swell(when: String) -> void:
	var brute := await _winding()
	var ramp: float = _tuning.call("telegraph_glow_ramp")
	var last := 0.0
	var rising := true
	var held := true
	var first_full := -1.0
	while brute.state() == WIND_UP:
		var level := _glow(brute)
		rising = rising and level >= last
		last = level
		if level >= 1.0 and first_full < 0.0:
			first_full = brute.phase_progress()
		if first_full >= 0.0:
			held = held and level == 1.0 and _glows_shown(brute) == 3
		await _step()
	_check(rising and held and first_full >= ramp and first_full < ramp + 0.05,
			"%s: full by %.2f of the wind-up (tuned %.2f), then held" % [when, first_full, ramp])
	_check(brute.state() == ACTIVE and _glow(brute) == 0.0 and _glows_shown(brute) == 0,
			"%s: gone on the first step the blow can land" % when)


func _cut_short() -> void:
	_tune({"magic.damage_per_charge": 1})
	var brute := await _winding()
	await _cast(brute)
	_check(brute.state() == KNOCKED_DOWN and _glow(brute) == 0.0 and _glows_shown(brute) == 0,
			"gone when knocked down")
	_tune({"magic.damage_per_charge": 200})
	brute = await _winding()
	await _cast(brute)
	_check(is_instance_valid(brute) and brute.state() == DYING and _glow(brute) == 0.0
			and _glows_shown(brute) == 0, "gone when killed")
	_restore()


func _frozen() -> void:
	var brute := await _winding()
	await _steps(2)
	_freeze.call("freeze", 0.2)
	await _step()
	var level := _glow(brute)
	var same := true
	while _freeze.call("is_frozen"):
		same = same and _glow(brute) == level and _glows_shown(brute) == 3
		await _step()
	_check(same and level > 0.0 and level < 1.0, "the hit freeze holds it at %.2f" % level)
	_hero().refill_magic()
	await _tap("p1_magic", 1)
	for i: int in 10:
		if _run_state.call("is_cast_frozen"):
			break
		await _step()
	await _step()
	level = _glow(brute)
	same = _run_state.call("is_cast_frozen")
	while _run_state.call("is_cast_frozen"):
		same = same and _glow(brute) == level and _glows_shown(brute) == 3
		await _step()
	_check(same and level > 0.0, "the cast freeze holds it at %.2f" % level)


func _each_its_own() -> void:
	# A brute takes two turns to attack; four let two of them wind up together.
	_tune({"crowd.max_attack_tokens": 4})
	await _fresh()
	var brutes: Array[Enemy] = [_brute(Vector2(380.0, 560.0)), _brute(Vector2(960.0, 560.0)),
			_brute(Vector2(300.0, 600.0)), _brute(Vector2(1000.0, 520.0))]
	var both := 0
	var differed := 0
	_misfits = 0
	for i: int in 60 * 40:
		await _step()
		var levels: Array[float] = []
		for brute: Enemy in brutes:
			_watch(brute)
			if brute.state() == WIND_UP:
				levels.append(_glow(brute))
		if levels.size() >= 2:
			both += 1
			differed += 1 if levels.max() != levels.min() else 0
	_check(_misfits == 0, "%d brutes, each glowing only in its own wind-up" % brutes.size())
	_check(both > 0 and differed > 0,
			"two winding up at once (%d steps) show their own levels (%d)" % [both, differed])
	_restore()


func _hero_falls() -> void:
	_tune({"enemies.brute.attack.damage": 100})
	await _fresh()
	var brutes := [_brute(Vector2(380.0, 560.0)), _brute(Vector2(960.0, 560.0))]
	var caught := false
	for i: int in 60 * 30:
		await _step(true)
		if not _run_state.call("is_playing"):
			break
	await _step(true)
	var dark := true
	for brute: Enemy in brutes:
		caught = caught or brute.state() == WIND_UP
		dark = dark and _glow(brute) == 0.0 and _glows_shown(brute) == 0
	_check(not _run_state.call("is_playing") and dark, "off once the hero has fallen")
	print("  a brute was caught in its wind-up: %s" % caught)
	_restore()
