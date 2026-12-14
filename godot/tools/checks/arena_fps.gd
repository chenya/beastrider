extends SceneTree
## The arena's frame rate on this machine: ten enemies near the torches, F2 on, the debug
## panel open, a cast, 60 s; reports the frames-per-second each second and the slowest frames.

var _per_second: Array[int] = []


func _press(action: String) -> void:
	for pressed: bool in [true, false]:
		var event := InputEventAction.new()
		event.action = action
		event.pressed = pressed
		Input.parse_input_event(event)
		await process_frame


func _initialize() -> void:
	_run.call_deferred()


func _run() -> void:
	change_scene_to_file("res://arena.tscn")
	await process_frame
	await process_frame
	var main := current_scene
	var hero := main.get_node("World/Hero") as Hero
	var director := main.get_node("WaveDirector") as WaveDirector
	await _press("debug_toggle_overlay")
	await _press("debug_show_hitboxes")
	for i: int in 6:
		director.spawn_grunt()
	for i: int in 4:
		director.spawn_brute()
	hero.position = Vector2(640.0, 520.0)
	var frames := 0
	var second_start := Time.get_ticks_usec()
	var slowest_ms := 0.0
	var last := Time.get_ticks_usec()
	var cast_done := false
	var start := Time.get_ticks_usec()
	while Time.get_ticks_usec() - start < 60_000_000:
		hero.refill_health()
		if not cast_done and Time.get_ticks_usec() - start > 20_000_000:
			hero.refill_magic()
			await _press("p1_magic")
			cast_done = true
		await process_frame
		var now := Time.get_ticks_usec()
		if now - start > 1_000_000:
			slowest_ms = maxf(slowest_ms, (now - last) / 1000.0)
		last = now
		frames += 1
		if now - second_start >= 1_000_000:
			_per_second.append(frames)
			frames = 0
			second_start = now
	var alive := 0
	for child: Node in main.get_node("World").get_children():
		if child is Enemy and (child as Enemy).is_alive():
			alive += 1
	print("fps per second: ", _per_second)
	print("min after the first second: %d; slowest frame %.1f ms; enemies alive at the end: %d; cast: %s" % [_per_second.slice(1).min(), slowest_ms, alive, cast_done])
	quit()
