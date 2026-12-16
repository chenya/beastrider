extends "res://tools/checks/brute_check.gd"
## The white flash on the painted brute: a blow sets it on all eleven pieces, it fades to nothing,
## and it stays off every other brute. A blow does not break off a brute's wind-up, so there the
## glow is hidden under the flash and back on the first frame after it.
## Usage: `godot --path godot --fixed-fps 60 --disable-vsync -s res://tools/checks/brute_flash.gd`.

const PIECES := 11


func _run() -> void:
	await _waiting()
	await _winding_up()


func _waiting() -> void:
	await _fresh()
	var hit := _brute(Vector2(520.0, 560.0))
	await _until(hit, WAITING)
	# Well out of the blow's reach, wherever the first one has wandered.
	var other := _brute(Vector2(1180.0 if hit.position.x < 640.0 else 100.0, 560.0))
	await _step()
	var flashes := _flashes(hit)
	_check(flashes.size() == PIECES and flashes.max() == 0.0, "eleven painted pieces, none flashing")
	_check(await _strike(hit), "a blow lands")
	var brightest: Array[float] = _flashes(hit)
	var others := 0.0
	for i: int in 10:
		await _step()
		if _flashes(hit).min() > brightest.min():
			brightest = _flashes(hit)
		others = maxf(others, _flashes(other).max())
	_check(brightest.min() > 0.5 and brightest.min() == brightest.max(),
			"all eleven pieces flash alike (%.2f)" % brightest.min())
	_check(others == 0.0, "the brute beside it does not flash")
	await _steps(30)
	_check(_flashes(hit).max() == 0.0, "the flash fades to nothing")


func _winding_up() -> void:
	await _fresh()
	var brute := _brute(Vector2(440.0, 560.0))
	await _until(brute, WIND_UP)
	await _steps(4)
	_check(_glows_shown(brute) == 3, "winding up, three pieces glow")
	var health := brute.health()
	await _swing_from_behind(brute)
	var flashed := 0
	var hidden := true
	var back := -1
	for i: int in 60:
		# Emitted before a frame's own work, so everything read here is of one finished frame.
		await process_frame
		if brute.state() != WIND_UP:
			break
		if _flashes(brute).max() > 0.0:
			flashed += 1
			hidden = hidden and _glows_shown(brute) == 0
		elif flashed > 0:
			back = _glows_shown(brute)
			break
	_check(brute.health() < health and flashed > 0 and hidden,
			"struck in its wind-up, the flash hides the glow (%d frames)" % flashed)
	_check(brute.state() == WIND_UP and back == 3, "and the glow is back on the first frame after it")


func _flashes(brute: Enemy) -> Array[float]:
	var found: Array[float] = []
	var pieces: Array = brute.get_node("Body/Look").call("pieces")
	for piece: Sprite2D in pieces:
		var amount: Variant = piece.get_instance_shader_parameter(&"flash_amount")
		found.append(0.0 if amount == null else float(amount))
	return found
