extends "res://tools/checks/warlord_check.gd"
## Every mode of the Ash Warlord shows its own clip, and a timed clip is exactly as far along as the
## rules are, at today's tuning and after the times are changed and reloaded:
## - the Cleave is widest while the blow can land, and reaches as far as the blow does;
## - blows during an attack, the phase shift and the Summon change neither pose nor timing;
## - a recoil during the Charge's stagger and a death in any mode start with bent knees;
## - the polearm is level and points the way of the run from the first frame of the Charge's
##   warning, its tip at most 90 px past the front of the hurtbox until the run ends;
## - with every hero fallen it stands idle.
## Changes the tuning file and puts it back.
## Usage: `godot --path godot --fixed-fps 60 --disable-vsync
## -s res://tools/checks/warlord_states.gd`.

const CHANGED := {
	"boss.cleave.wind_up_time": 1.4, "boss.cleave.active_time": 0.3,
	"boss.cleave.recovery_time": 0.4, "boss.charge.wind_up_time": 1.1,
	"boss.charge.stun_time": 0.8, "boss.stun_time": 0.8, "boss.phase_shift_time": 1.3,
	"boss.summon_time": 1.5, "boss.death_time": 2.0,
}
const HIPS_AT_REST := -103.0
## The hips at least this far below their place at rest: the knees give.
const BENT := 8.0
const MOST_PAST_FRONT := 90.0


func _run() -> void:
	await _whole_fight("at today's tuning", {})
	await _whole_fight("after the times are changed and reloaded", CHANGED)
	await _widest()
	await _armoured()
	await _levelled("at today's tuning", {})
	await _levelled("with no back-off or line-up to speak of",
			{"boss.charge.back_off_speed": 9000, "boss.charge.align_speed": 9000})
	await _bent_recoil()
	await _bent_deaths()
	await _heroes_fallen()


## Both phases, from the entrance to the fall, the hero near and far by turns and striking between
## attacks.
func _whole_fight(when: String, changes: Dictionary) -> void:
	await _fight(changes.merged({"boss.max_repeat": 1, "boss.max_health": 4000}))
	_misfits = 0
	_watched = 0
	var seen := {}
	var near := true
	var last := -1
	for i: int in 60 * 90:
		var mode: int = _warlord.mode()
		seen[mode] = true
		if mode == Action.DECIDING and last != mode:
			near = not near
			_stand_off(170.0 if near else 520.0)
			_hero().position.y = 540.0 if near else 600.0
		last = mode
		if i == 60 * 40:
			_warlord.set_health_near_threshold()
		if i > 60 * 40 and _warlord.phase() == 1 and mode == Action.DECIDING:
			await _blow_watched()
		elif mode == Action.DECIDING and i % 400 < 100:
			await _blow_watched()
		else:
			await _step()
		_watch_boss()
	_tune(changes.merged({"magic.damage_per_charge": 5000}))
	_hero().refill_magic()
	Input.action_press("p1_magic")
	for i: int in 60 * 8:
		await _step()
		if not is_instance_valid(_warlord) or _warlord.is_queued_for_deletion():
			break
		_watch_boss()
		seen[_warlord.mode()] = true
	Input.action_release("p1_magic")
	_check(_misfits == 0 and seen.size() == 15,
			"%s every mode shows its clip, in step with the rules (%d modes, %d steps)"
			% [when, seen.size(), _watched])
	print("  modes not seen: ", range(15).filter(func(mode: int) -> bool: return not seen.has(mode)))
	_restore()


## A blow on the Warlord, watched on every step of it.
func _blow_watched() -> void:
	var behind := -_warlord.facing_x()
	var toward := "p1_left" if behind > 0.0 else "p1_right"
	Input.action_press(toward)
	for i: int in 30:
		_hero().position = _warlord.position + Vector2(behind * 95.0, 0.0)
		if i == 1:
			Input.action_release(toward)
			Input.action_press("p1_attack")
		elif i == 3:
			Input.action_release("p1_attack")
		await _step()
		_watch_boss()


func _widest() -> void:
	await _met(ONLY_CLEAVES)
	var reach: float = _tuning_at("boss.cleave.reach") + _tuning_at("boss.hurtbox_width") / 2.0
	var swings := 0
	var in_active := 0
	var furthest := 0.0
	for swing: int in 4:
		_stand_off(150.0)
		await _until_mode(Action.CLEAVE_WIND_UP)
		var most := 0.0
		var widest_in := -1
		while _warlord.mode() in [
				Action.CLEAVE_WIND_UP, Action.CLEAVE_ACTIVE, Action.CLEAVE_RECOVERY]:
			var tip := _polearm_reach()
			if tip > most:
				most = tip
				widest_in = _warlord.mode()
			await _step()
		swings += 1
		in_active += 1 if widest_in == Action.CLEAVE_ACTIVE else 0
		furthest = maxf(furthest, most)
	_check(in_active == swings, "the Cleave is widest while the blow can land (%d of %d)"
			% [in_active, swings])
	_check(absf(furthest - reach) < 8.0, "the blade reaches %.0f px, the blow %.0f"
			% [furthest, reach])
	_restore()


func _armoured() -> void:
	await _met(ONLY_CLEAVES)
	_stand_off(150.0)
	await _until_mode(Action.CLEAVE_WIND_UP)
	await _struck_in(Action.CLEAVE_WIND_UP, "the Cleave's warning", "boss.cleave.wind_up_time")
	await _met(ONLY_CHARGES)
	_stand_off(400.0)
	await _until_mode(Action.CHARGE_WIND_UP)
	await _struck_in(Action.CHARGE_WIND_UP, "the Charge's warning", "boss.charge.wind_up_time")
	await _met()
	_check(await _to_shift(), "it shifts into phase two")
	await _struck_in(Action.PHASE_SHIFT, "the phase shift", "boss.phase_shift_time")
	await _until_mode(Action.SUMMON)
	await _struck_in(Action.SUMMON, "the Summon", "boss.summon_time")


## Strikes it in [param mode], which it is in already, and checks that the mode runs its time out.
func _struck_in(mode: int, what: String, time_at: String) -> void:
	var run_out := _tuning_at(time_at) * (1.0 - _warlord.mode_progress())
	_misfits = 0
	var health := _warlord.health()
	var steps := 0
	# From the side the hero faces already: a swing that is still running cannot turn.
	var facing := _hero().facing_x()
	while _warlord.mode() == mode:
		_hero().position = _warlord.position - Vector2(facing * 95.0, 0.0)
		if steps % 12 == 1:
			Input.action_press("p1_attack")
		elif steps % 12 == 3:
			Input.action_release("p1_attack")
		if not _freeze.call("is_frozen"):
			steps += 1
		await _step()
		if _warlord.mode() == mode:
			_watch_boss()
	Input.action_release("p1_attack")
	_check(_warlord.health() < health and _misfits == 0 and absf(steps / 60.0 - run_out) < 0.05,
			"struck in %s, neither its pose nor its timing changes (%.2f s of %.2f)"
			% [what, steps / 60.0, run_out])


func _levelled(when: String, changes: Dictionary) -> void:
	await _met(ONLY_CHARGES.merged(changes))
	var front := _warlord.body_size().x / 2.0
	var off := 0.0
	var past := 0.0
	var pointed := true
	var steps := 0
	for charge: int in 2:
		_stand_off(420.0)
		await _until_mode(Action.CHARGE_WIND_UP)
		var way := _warlord.facing_x()
		while _warlord.mode() in [Action.CHARGE_WIND_UP, Action.CHARGING]:
			steps += 1
			off = maxf(off, _off_level())
			past = maxf(past, _polearm_reach() - front)
			if _warlord.mode() == Action.CHARGING and _warlord.velocity().x != 0.0:
				pointed = pointed and signf(_warlord.velocity().x) == way
			await _step()
		await _until_mode(Action.DECIDING)
	_check(steps > 90 and off < 0.02 and pointed,
			"%s the polearm is level and points the way of the run all through (%.3f off)"
			% [when, off])
	_check(past <= MOST_PAST_FRONT, "%s its tip is %.1f px past the hurtbox at most" % [when, past])
	_restore()


func _bent_recoil() -> void:
	await _met(ONLY_CHARGES)
	_stand_off(420.0)
	await _until_mode(Action.CHARGE_STUNNED)
	# Past the guard against being staggered twice, if there is one.
	await _steps(10)
	_check(await _blow(), "a blow lands in the Charge's stagger")
	await _until_mode(Action.STUNNED, 5)
	while _freeze.call("is_frozen"):
		await _step()
	await _step()
	_check(_warlord.mode() == Action.STUNNED and _boss_clip() == &"recoil" and _bend() >= BENT,
			"and its recoil starts with bent knees (%.0f px)" % _bend())
	_restore()


func _bent_deaths() -> void:
	for case: Array in [
			[Action.DECIDING, "deciding", {}], [Action.CLEAVE_WIND_UP, "winding up", ONLY_CLEAVES],
			[Action.CHARGE_STUNNED, "staggering", ONLY_CHARGES],
			[Action.CHARGE_WIND_UP, "levelling", ONLY_CHARGES]]:
		await _met((case[2] as Dictionary).merged({"magic.damage_per_charge": 500}))
		_stand_off(150.0 if case[0] == Action.CLEAVE_WIND_UP else 420.0)
		await _until_mode(case[0])
		_hero().refill_magic()
		await _tap("p1_magic", 1)
		await _until_mode(Action.DYING, 240)
		while is_instance_valid(_warlord) and _warlord.mode_progress() == 0.0:
			await _step()
		var first := _bend()
		var ember := _ember()
		var lowest := first
		var last := 1.0
		while is_instance_valid(_warlord) and not _warlord.is_queued_for_deletion():
			lowest = maxf(lowest, _bend())
			last = _warlord.modulate.a
			await _step(true)
		_check(first >= BENT and ember == 0.0 and lowest > 45.0 and last < 0.1,
				"killed while %s, its knees give at once (%.0f px), it kneels (%.0f) and fades"
				% [case[1], first, lowest])
	_restore()


## How far the hips are below their place at rest, in px.
func _bend() -> float:
	return _piece(HIPS).position.y - HIPS_AT_REST


func _heroes_fallen() -> void:
	await _met(ONLY_CLEAVES.merged({"boss.cleave.damage": 1000}))
	_stand_off(120.0)
	for i: int in 60 * 20:
		await _step(true)
		if not _run_state.call("is_playing"):
			break
	await _step(true)
	_misfits = 0
	for i: int in 60:
		await _step(true)
		_watch_boss()
		_misfits += 0 if _boss_clip() == &"idle" and _ember() == 0.0 else 1
	_check(not _run_state.call("is_playing") and _misfits == 0,
			"with every hero fallen it stands idle, no glow")
	_restore()


## The number at [param field] in today's tuning file.
func _tuning_at(field: String) -> float:
	var at: Variant = JSON.parse_string(_original)
	for part: String in field.split("."):
		at = at[part]
	return at
