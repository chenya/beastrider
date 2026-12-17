extends "res://tools/checks/warlord_check.gd"
## The white flash on the painted Ash Warlord: a blow sets it on all twelve pieces and it fades to
## nothing; struck in a warning in phase two, the ember glow and the seams are both hidden under the
## flash, and back on the first frame after it.
## Usage: `godot --path godot --fixed-fps 60 --disable-vsync
## -s res://tools/checks/warlord_flash.gd`.

const PIECES := 12


func _run() -> void:
	await _met(ONLY_CLEAVES)
	var flashes := _flashes()
	_check(flashes.size() == PIECES and flashes.max() == 0.0, "twelve painted pieces, none flashing")
	_check(await _blow(), "a blow lands")
	var brightest: Array[float] = _flashes()
	for i: int in 10:
		await _step()
		if _flashes().min() > brightest.min():
			brightest = _flashes()
	_check(brightest.min() > 0.5 and brightest.min() == brightest.max(),
			"all twelve pieces flash alike (%.2f)" % brightest.min())
	await _steps(30)
	_check(_flashes().max() == 0.0, "the flash fades to nothing")
	_check(await _to_shift(), "it shifts into phase two")
	await _until_mode(Action.DECIDING)
	_stand_off(150.0)
	await _until_mode(Action.CLEAVE_WIND_UP)
	await _steps(16)
	_check(_showing(EMBER) == EMBER.size() and _showing(SEAMED) == SEAMED.size(),
			"winding up in phase two, five pieces glow and both seams are lit")
	_warlord.emit_signal(&"was_hit", 1.0, 1.0)
	await process_frame
	_check(_showing(EMBER) == 0 and _showing(SEAMED) == 0, "the flash hides both")
	var mixed := false
	var back := false
	for i: int in 40:
		await process_frame
		var flashing: bool = _flashes().max() > 0.0
		var shown := _showing(EMBER) + _showing(SEAMED)
		mixed = mixed or shown != (0 if flashing else EMBER.size() + SEAMED.size())
		if not flashing:
			back = true
			break
	_check(back and not mixed and _warlord.mode() == Action.CLEAVE_WIND_UP,
			"both are back on the first frame after it")


func _flashes() -> Array[float]:
	var found: Array[float] = []
	var pieces: Array = _warlord.get_node("Body/Look").call("pieces")
	for piece: Sprite2D in pieces:
		var amount: Variant = piece.get_instance_shader_parameter(&"flash_amount")
		found.append(0.0 if amount == null else float(amount))
	return found
