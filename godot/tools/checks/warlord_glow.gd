extends "res://tools/checks/warlord_check.gd"
## The Ash Warlord's ember glow: both arms and the polearm light up in the Cleave's and the Charge's
## warning and in no other mode, the Summon and the phase shift included; full by the tuned share of
## the warning, then held; gone on the first step the blow can land or the run begins, at once on
## death and when the last hero falls; held through both freezes; it follows changed warning times.
## Changes the tuning file and puts it back.
## Usage: `godot --path godot --fixed-fps 60 --disable-vsync -s res://tools/checks/warlord_glow.gd`.


func _run() -> void:
	await _swell("the Cleave", ONLY_CLEAVES, Action.CLEAVE_WIND_UP, Action.CLEAVE_ACTIVE, 150.0)
	await _swell("the Charge", ONLY_CHARGES, Action.CHARGE_WIND_UP, Action.CHARGING, 420.0)
	await _swell("the Cleave, its warning made longer",
			ONLY_CLEAVES.merged({"boss.cleave.wind_up_time": 1.7}), Action.CLEAVE_WIND_UP,
			Action.CLEAVE_ACTIVE, 150.0)
	await _swell("the Charge, its warning made longer",
			ONLY_CHARGES.merged({"boss.charge.wind_up_time": 1.5}), Action.CHARGE_WIND_UP,
			Action.CHARGING, 420.0)
	await _only_in_warnings()
	await _frozen()
	await _killed()
	await _heroes_fallen()


func _swell(what: String, changes: Dictionary, warning: int, next: int, stand: float) -> void:
	await _met(changes)
	_stand_off(stand)
	await _until_mode(warning)
	var ramp: float = _tuning.call("telegraph_glow_ramp")
	var last := 0.0
	var rising := true
	var held := true
	var first_full := -1.0
	var steps := 0
	while _warlord.mode() == warning:
		var level := _ember()
		rising = rising and level >= last
		last = level
		if level >= 1.0 and first_full < 0.0:
			first_full = _warlord.mode_progress()
		if first_full >= 0.0:
			held = held and level == 1.0 and _showing(EMBER) == EMBER.size()
		steps += 1
		await _step()
	_check(rising and held and first_full >= ramp and first_full < ramp + 0.05,
			"%s: full by %.2f of the warning (tuned %.2f), then held (%.2f s)"
			% [what, first_full, ramp, steps / 60.0])
	_check(_warlord.mode() == next and _ember() == 0.0 and _showing(EMBER) == 0,
			"%s: gone on the first step it is dangerous" % what)
	_restore()


func _only_in_warnings() -> void:
	await _met({"boss.max_repeat": 1})
	var wrong := {}
	var seen := {}
	var last := -1
	var near := false
	for i: int in 60 * 60:
		var mode: int = _warlord.mode()
		if mode == Action.DECIDING and last != mode:
			near = not near
			_stand_off(170.0 if near else 520.0)
		last = mode
		if i == 60 * 25:
			await _to_shift()
		await _step()
		mode = _warlord.mode()
		seen[mode] = true
		if not mode in WARNINGS and (_ember() > 0.0 or _showing(EMBER) > 0):
			wrong[mode] = true
	_check(wrong.is_empty() and seen.has(Action.SUMMON) and seen.has(Action.PHASE_SHIFT)
			and seen.has(Action.CHARGING),
			"dark in every mode but the two warnings (%d modes seen, lit in %s)"
			% [seen.size(), wrong.keys()])


func _frozen() -> void:
	await _met(ONLY_CLEAVES)
	_stand_off(150.0)
	await _until_mode(Action.CLEAVE_WIND_UP)
	await _steps(5)
	var level := _ember()
	_check(await _holds_in_hit_freeze() and level > 0.0 and level < 1.0,
			"the hit freeze holds it at %.2f" % level)
	await _met(ONLY_CLEAVES)
	_stand_off(150.0)
	await _until_mode(Action.CLEAVE_WIND_UP)
	_check(await _holds_in_cast() and _ember() > 0.0, "the cast freeze holds it")


func _killed() -> void:
	await _met(ONLY_CLEAVES.merged({"magic.damage_per_charge": 500}))
	_stand_off(150.0)
	await _until_mode(Action.CLEAVE_WIND_UP)
	_hero().refill_magic()
	await _tap("p1_magic", 1)
	await _until_mode(Action.DYING, 240)
	while is_instance_valid(_warlord) and _warlord.mode_progress() == 0.0:
		await _step()
	_check(_warlord.mode() == Action.DYING and _ember() == 0.0 and _showing(EMBER) == 0,
			"gone when it is killed")
	_restore()


func _heroes_fallen() -> void:
	await _met(ONLY_CLEAVES)
	_stand_off(150.0)
	await _until_mode(Action.CLEAVE_WIND_UP)
	await _steps(20)
	var lit := _ember()
	_tune(ONLY_CLEAVES.merged({"boss.cleave.damage": 1000}))
	for i: int in 60 * 10:
		await _step(true)
		if not _run_state.call("is_playing"):
			break
	await _step(true)
	_check(lit > 0.0 and not _run_state.call("is_playing") and _ember() == 0.0
			and _showing(EMBER) == 0, "off once every hero has fallen")
	_restore()
