extends "res://tools/checks/warlord_check.gd"
## The cracks and seams of the Ash Warlord's crown and armour: dark in phase one; nothing lit by a
## threshold crossed in the middle of an attack until the attack is over; rising through the phase
## shift; steady at full in every mode after it, facing either way, and once every hero has fallen;
## never lit when it is killed from phase one. New values show after a reload, and a bad one is
## turned down by name. Saves a picture of a warning in phase two, crimson beside orange.
## Changes the tuning file and puts it back.
## Usage: `godot --path godot --fixed-fps 60 --disable-vsync -s res://tools/checks/warlord_seams.gd
## -- out=<folder>`.

var _shots := "user://warlord_seams/"


func _run() -> void:
	for arg: String in OS.get_cmdline_user_args():
		if arg.begins_with("out="):
			_shots = arg.substr(4).path_join("")
	DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path(_shots))
	await _crossed_in_an_attack()
	await _phase_two()
	await _side_by_side()
	await _killed_in_phase_one()
	await _live()
	await _heroes_fallen()


func _crossed_in_an_attack() -> void:
	await _met(ONLY_CLEAVES)
	var dark := _seam_level() == 0.0 and _showing(SEAMED) == 0
	_stand_off(150.0)
	await _until_mode(Action.CLEAVE_WIND_UP)
	_warlord.set_health_near_threshold()
	_check(await _blow() and _warlord.mode() == Action.CLEAVE_WIND_UP,
			"a blow in the Cleave's warning crosses the threshold")
	while _warlord.mode() != Action.PHASE_SHIFT:
		dark = dark and _seam_level() == 0.0 and _showing(SEAMED) == 0
		await _step()
	_check(dark, "dark all through phase one, until that attack is over")
	var rising := true
	var last := 0.0
	while _warlord.mode() == Action.PHASE_SHIFT:
		rising = rising and _seam_level() >= last
		last = _seam_level()
		await _step()
	_check(rising and last > 0.9 and _seam_level() == 1.0, "they rise through the phase shift")
	_restore()


func _phase_two() -> void:
	await _met({"boss.max_repeat": 1, "boss.max_health": 4000})
	_check(await _to_shift(), "it shifts into phase two")
	await _while_mode(Action.PHASE_SHIFT)
	var steady := true
	var seen := {}
	var ways := {}
	var last := -1
	var near := true
	for i: int in 60 * 50:
		var mode: int = _warlord.mode()
		if mode == Action.DECIDING and last != mode:
			near = not near
			_stand_off(200.0 if near else 520.0)
			if i % 4 == 0:
				await _blow()
		last = mode
		await _step()
		seen[_warlord.mode()] = true
		ways[_warlord.facing_x()] = true
		steady = steady and _seam_level() == 1.0
		var lit := (_piece(SEAMED[0]) as Sprite2D).self_modulate.a
		steady = steady and is_equal_approx(lit, 1.0)
	_check(steady and seen.size() >= 10 and ways.size() == 2,
			"steady at full in every mode of phase two, facing either way (%d modes)" % seen.size())
	_restore()


## The picture of both glows at once, in the middle of the view.
func _side_by_side() -> void:
	await _met(ONLY_CLEAVES)
	await _to_shift()
	await _until_mode(Action.DECIDING)
	_warlord.position.x = _middle()
	_stand_off(150.0)
	await _until_mode(Action.CLEAVE_WIND_UP)
	while _warlord.mode_progress() < 0.6:
		await _step()
	await _shoot("phase_two_wind_up")
	_check(_ember() == 1.0 and _seam_level() == 1.0, "a warning in phase two shows both glows")
	_restore()


func _killed_in_phase_one() -> void:
	await _met({"magic.damage_per_charge": 5000})
	_hero().refill_magic()
	await _tap("p1_magic", 1)
	await _until_mode(Action.DYING, 240)
	var dark := _warlord.mode() == Action.DYING
	while is_instance_valid(_warlord) and not _warlord.is_queued_for_deletion():
		dark = dark and _seam_level() == 0.0 and _showing(SEAMED) == 0
		await _step(true)
	_check(dark, "killed from phase one, they never light")
	_restore()


func _live() -> void:
	await _met()
	await _to_shift()
	await _until_mode(Action.DECIDING)
	var seam := _piece(SEAMED[0]) as Sprite2D
	_tune({"look.boss_seam_color": "#2040ff"})
	await _steps(2)
	_check(seam.self_modulate.b > seam.self_modulate.r, "a new colour shows on the next step")
	_tune({"look.boss_seam_strength": 0.6})
	await _steps(2)
	var half := seam.self_modulate.r
	_restore()
	await _steps(2)
	var whole: float = _tuning.call("boss_seam_strength")
	_check(is_equal_approx(seam.self_modulate.r * 0.6, half * whole),
			"a new strength shows on the next step")
	_tune({"look.boss_seam_pulse": 0.5})
	var dimmest := 1.0
	var brightest := 0.0
	for i: int in 160:
		await _step()
		dimmest = minf(dimmest, seam.self_modulate.a)
		brightest = maxf(brightest, seam.self_modulate.a)
	_check(dimmest < 0.52 and dimmest >= 0.5 and brightest > 0.98,
			"the widest pulse dips to half, never dark (%.2f to %.2f)" % [dimmest, brightest])
	for bad: Array in [["look.boss_seam_color", "crimson"], ["look.boss_seam_strength", -1],
			["look.boss_seam_pulse", 0.6]]:
		_tune({bad[0]: bad[1]})
		var field: String = _tuning.call("rejected_field")
		_check(field == bad[0], "%s = %s is turned down by name (%s)" % [bad[0], bad[1], field])
	_restore()


func _heroes_fallen() -> void:
	await _met()
	await _to_shift()
	_tune({"boss.cleave.damage": 1000, "boss.charge.damage": 1000})
	for i: int in 60 * 30:
		if _warlord.mode() == Action.DECIDING:
			_stand_off(150.0)
		await _step(true)
		if not _run_state.call("is_playing"):
			break
	await _step(true)
	_check(not _run_state.call("is_playing") and _seam_level() == 1.0
			and _showing(SEAMED) == SEAMED.size(), "still lit once every hero has fallen")
	_restore()


func _shoot(shot: String) -> void:
	await RenderingServer.frame_post_draw
	var path := ProjectSettings.globalize_path(_shots + shot + ".png")
	root.get_texture().get_image().save_png(path)
