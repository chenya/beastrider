extends SceneTree
## The beast's boxes, tuning and debug keys:
## - F2's boxes match the tuning: a beast's body outline (body_width x body_height over its feet,
##   not a hurtbox), a mounted hero's hurtbox lifted by saddle_height, the sweep's box both sides;
## - F5: new beast values apply (body size and saddle at once, the mount reach at the next press,
##   the riding speed at once); bad values (a tail wind-up shorter than the grunt's, a negative
##   beast_riders, a riding speed of 0) are rejected with the field named, the old values kept;
## - Shift+F3 twice gives two idle beasts; F3 sends one grunt and no beast;
## - the overlay shows the rider and the beasts.
## Backs up the tuning file and restores it.

const TUNING := "res://data/tuning.json"

var _fails := 0
var _original := ""
var _tuning: Node
var _stage: Stage
var _world: Node2D


func _initialize() -> void:
	_main.call_deferred()


func _check(ok: bool, what: String) -> void:
	print(("PASS " if ok else "FAIL ") + what)
	if not ok:
		_fails += 1


func _frames(count: int) -> void:
	for i: int in count:
		await physics_frame


func _hold(action: String, frames: int = 2) -> void:
	Input.action_press(action)
	await _frames(frames)
	Input.action_release(action)


func _key(code: Key, shift: bool) -> void:
	for pressed: bool in [true, false]:
		var event := InputEventKey.new()
		event.physical_keycode = code
		event.shift_pressed = shift
		event.pressed = pressed
		Input.parse_input_event(event)
		await _frames(2)


func _write(data: Dictionary) -> void:
	var file := FileAccess.open(TUNING, FileAccess.WRITE)
	file.store_string(JSON.stringify(data, "  "))
	file.close()
	_tuning.reload()
	await _frames(2)


func _beasts() -> Array[Beast]:
	var found: Array[Beast] = []
	for node: Node in get_nodes_in_group("beasts"):
		found.append(node as Beast)
	return found


func _enemies() -> int:
	var count := 0
	for child: Node in _world.get_children():
		if child is Enemy:
			count += 1
	return count


func _near(a: Rect2, b: Rect2) -> bool:
	return a.position.distance_to(b.position) < 0.6 and a.size.distance_to(b.size) < 0.6


func _main() -> void:
	_original = FileAccess.get_file_as_string(TUNING)
	_tuning = root.get_node("Tuning")
	var data: Dictionary = JSON.parse_string(_original)
	var beast_data: Dictionary = data["beast"]
	change_scene_to_file("res://stage.tscn")
	await process_frame
	await process_frame
	await _frames(3)
	_stage = current_scene.get_node("Stage") as Stage
	_world = current_scene.get_node("World") as Node2D
	var hero := _stage.hero(1)
	hero.position = Vector2(400.0, 560.0)
	await _frames(2)
	# Shift+F3 twice, then F3.
	await _key(KEY_F3, true)
	await _key(KEY_F3, true)
	await _frames(3)
	var beasts := _beasts()
	_check(beasts.size() == 2 and beasts[0].is_idle() and beasts[1].is_idle(),
			"Shift+F3 twice: two idle beasts (%d)" % beasts.size())
	_check(_enemies() == 0, "and no grunt")
	for each: Beast in beasts:
		var body := each.body_rect()
		_check(body.position.x >= _stage.camera_x() and body.end.x <= _stage.camera_x() + 1280.0
				and each.position.y >= _tuning.lane_top() and each.position.y <= _tuning.lane_bottom(),
				"each placed inside the screen and the lane")
	await _key(KEY_F3, false)
	await _frames(3)
	_check(_enemies() == 1 and _beasts().size() == 2, "F3: one grunt, no beast")
	for child: Node in _world.get_children():
		if child is Enemy:
			child.queue_free()
	var beast := beasts[0]
	beasts[1].queue_free()
	await _frames(3)
	# F2 boxes.
	var width: float = beast_data["body_width"]
	var height: float = beast_data["body_height"]
	var expected_body := Rect2(beast.position.x - width / 2.0, beast.position.y - height,
			width, height)
	_check(_near(beast.body_rect(), expected_body), "the beast's outline is body_width x body_height "
			+ "over its feet (%s)" % beast.body_rect())
	hero.position = beast.position + Vector2(30.0, 0.0)
	await _frames(2)
	await _hold("p1_mount")
	await _frames(2)
	var saddle: float = beast_data["saddle_height"]
	var hurt_w: float = data["hero"]["hurtbox_width"]
	var hurt_h: float = data["hero"]["hurtbox_height"]
	var expected_hurt := Rect2(hero.position.x - hurt_w / 2.0, hero.position.y - hurt_h - saddle,
			hurt_w, hurt_h)
	_check(_near(hero.hurtbox(), expected_hurt), "a mounted hero's hurtbox is its own, lifted by "
			+ "saddle_height (%s vs %s)" % [hero.hurtbox(), expected_hurt])
	await _hold("p1_attack")
	var guard := 0
	while beast.sweep_phase() != 1 and guard < 120:
		await physics_frame
		guard += 1
	var reach: float = beast_data["tail"]["reach"]
	var tail_h: float = beast_data["tail"]["height"]
	var expected_sweep := Rect2(beast.position.x - reach, beast.position.y - tail_h,
			2.0 * reach, tail_h)
	_check(_near(hero.attack_box(), expected_sweep), "the sweep's box spans the tail's reach both "
			+ "sides (%s vs %s)" % [hero.attack_box(), expected_sweep])
	guard = 0
	while beast.sweep_phase() != -1 and guard < 240:
		await physics_frame
		guard += 1
	# The overlay's lines.
	await _key(KEY_F1, false)
	await _frames(3)
	var texts := _label_texts(current_scene)
	var riding := false
	var listed := false
	for text: String in texts:
		if text.begins_with("P1:") and text.ends_with("riding"):
			riding = true
		if text == "Beasts: ridden by P1":
			listed = true
	_check(riding and listed, "the overlay shows player 1 riding and the beast's rider")
	# F5: good values.
	var good: Dictionary = JSON.parse_string(_original)
	good["beast"]["body_width"] = 260
	good["beast"]["saddle_height"] = 90
	good["beast"]["mount_reach"] = 200
	good["beast"]["hero_speeds"]["horizontal_speed"] = 500
	await _write(good)
	_check(is_equal_approx(beast.body_rect().size.x, 260.0), "F5: the body size applies at once")
	_check(is_equal_approx(hero.mount_lift(), 90.0), "F5: the saddle height applies at once")
	var start := hero.position.x
	await _hold("p1_right", 20)
	var moved := absf(hero.position.x - start)
	await _hold("p1_left", 20)
	var expected := 500.0 * 20.0 / Engine.physics_ticks_per_second
	_check(absf(moved - expected) < expected * 0.08,
			"F5: the riding speed applies at once (%.0f px in 20 frames, expected %.0f)"
			% [moved, expected])
	await _hold("p1_mount")
	await _frames(2)
	hero.position = beast.position + Vector2(180.0, 0.0)
	await _frames(2)
	await _hold("p1_mount")
	await _frames(2)
	_check(hero.is_mounted(), "F5: the new mount reach applies at the next press")
	await _hold("p1_mount")
	await _frames(2)
	# F5: bad values, each rejected with its field named; the good values above stay.
	var bad_cases := [
		["beast.tail.wind_up_time", func(d: Dictionary) -> void: d["beast"]["tail"]["wind_up_time"] = 0.3],
		["stage.encounters[2].waves[0].beast_riders",
				func(d: Dictionary) -> void: d["stage"]["encounters"][2]["waves"][0]["beast_riders"] = -1],
		["beast.hero_speeds.horizontal_speed",
				func(d: Dictionary) -> void: d["beast"]["hero_speeds"]["horizontal_speed"] = 0],
	]
	for case: Array in bad_cases:
		var bad: Dictionary = good.duplicate(true)
		(case[1] as Callable).call(bad)
		await _write(bad)
		var field: String = _tuning.rejected_field()
		_check(field == case[0], "F5 rejects %s (got \"%s\")" % [case[0], field])
		_check(is_equal_approx(beast.body_rect().size.x, 260.0), "and keeps the previous values")
	var file := FileAccess.open(TUNING, FileAccess.WRITE)
	file.store_string(_original)
	file.close()
	_tuning.reload()
	await _frames(2)
	_check(_tuning.rejected_field() == "", "the original tuning file is back")
	print("FAILURES: %d" % _fails)
	quit()


func _label_texts(node: Node) -> Array[String]:
	var texts: Array[String] = []
	if node is Label:
		texts.append((node as Label).text)
	for child: Node in node.get_children():
		texts.append_array(_label_texts(child))
	return texts
