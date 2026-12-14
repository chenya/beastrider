extends "res://tools/checks/grunt_check.gd"
## The white flash on the painted grunt: a blow sets it on all ten pieces, it fades to nothing, and
## it stays off every other grunt; the telegraph's glow is hidden meanwhile.
## Usage: `godot --path godot --fixed-fps 60 --disable-vsync -s res://tools/checks/grunt_flash.gd`.

const PIECES := 10


func _run() -> void:
	await _fresh()
	var hit := _grunt(Vector2(520.0, 560.0))
	await _until(hit, WAITING)
	# Well out of the blow's reach.
	var other := _grunt(Vector2(1150.0, 560.0))
	await _step()
	var flashes := _flashes(hit)
	_check(flashes.size() == PIECES and flashes.max() == 0.0, "ten painted pieces, none flashing")
	_check(await _strike(hit), "a blow lands")
	var brightest: Array[float] = _flashes(hit)
	var others := 0.0
	for i: int in 10:
		await _step()
		if _flashes(hit).min() > brightest.min():
			brightest = _flashes(hit)
		others = maxf(others, _flashes(other).max())
	_check(brightest.min() > 0.5 and brightest.min() == brightest.max(),
			"all ten pieces flash alike (%.2f)" % brightest.min())
	_check(others == 0.0, "the grunt beside it does not flash")
	await _steps(30)
	_check(_flashes(hit).max() == 0.0, "the flash fades to nothing")
	# Struck in its wind-up, the glow is gone under the flash.
	await _until(hit, WIND_UP)
	await _steps(8)
	_check(_glows_shown(hit) == 3, "winding up, three pieces glow")
	hit.emit_signal(&"was_hit", 1.0, 1.0)
	await process_frame
	_check(_glows_shown(hit) == 0, "the flash hides the glow, even if the wind-up goes on")
	await _until(hit, ACTIVE)


func _flashes(grunt: Enemy) -> Array[float]:
	var found: Array[float] = []
	var pieces: Array = grunt.get_node("Body/Look").call("pieces")
	for piece: Sprite2D in pieces:
		var amount: Variant = piece.get_instance_shader_parameter(&"flash_amount")
		found.append(0.0 if amount == null else float(amount))
	return found


func _glows_shown(grunt: Enemy) -> int:
	var count := 0
	for path: String in GLOWING:
		count += 1 if (_body(grunt).get_node(path) as Sprite2D).visible else 0
	return count
