extends "res://tools/checks/grunt_check.gd"
## The frame rate with the stage as full as it gets: ten painted grunts, two heroes, a beast, and a
## spell cast every five seconds, with the debug overlay open, for one minute. The grunts are given
## health enough to live through it all. Reports the frames in each second and the slowest
## frame. Run it in a window that stays in view, with V-Sync on and nothing else on the command line:
## `godot --path godot -s res://tools/checks/grunt_fps.gd`. Changes the tuning file and puts it back.

const GRUNTS := 10
const SECONDS := 60
const WANTED := 60
const CAST_EVERY := 5


func _run() -> void:
	_tune({"magic.damage_per_charge": 1, "enemies.grunt.max_health": 1000})
	await _fresh()
	await _press("debug_toggle_overlay")
	await _tap("p2_attack")
	await _steps(5)
	var second := _stage().hero(2)
	_check(second != null, "player 2 has joined")
	second.position = Vector2(760.0, 600.0)
	(current_scene.get_node("WaveDirector") as WaveDirector).spawn_beast_beside(_hero())
	for i: int in GRUNTS:
		_grunt(Vector2(160.0 + 100.0 * i, 500.0 + 22.0 * (i % 6)))
	await _steps(60)
	var per_second: Array[int] = []
	var slowest := 0.0
	var fewest := GRUNTS
	var casts := 0
	var frames := 0
	var start := Time.get_ticks_usec()
	var last := start
	var mark := start
	while per_second.size() < SECONDS:
		for hero: Hero in [_hero(), second]:
			hero.refill_health()
		fewest = mini(fewest, _enemies().size())
		await process_frame
		var now := Time.get_ticks_usec()
		slowest = maxf(slowest, (now - last) / 1000.0)
		last = now
		frames += 1
		if now - mark >= 1_000_000:
			per_second.append(frames)
			frames = 0
			mark = now
			if per_second.size() % CAST_EVERY == 0:
				_hero().refill_magic()
				Input.action_press("p1_magic")
				casts += 1
			else:
				Input.action_release("p1_magic")
	Input.action_release("p1_magic")
	print("  frames per second: ", per_second)
	print("  slowest frame %.1f ms, %d casts, never fewer than %d grunts, %d beasts" % [slowest, casts,
			fewest, get_nodes_in_group("beasts").size()])
	_check(fewest == GRUNTS, "ten grunts all the way through")
	# A second's count can miss one frame that fell just past its end.
	_check(per_second.min() >= WANTED - 1, "%d frames or more in every second (%d)"
			% [WANTED - 1, per_second.min()])


func _press(action: String) -> void:
	for pressed: bool in [true, false]:
		var event := InputEventAction.new()
		event.action = action
		event.pressed = pressed
		Input.parse_input_event(event)
		await process_frame
