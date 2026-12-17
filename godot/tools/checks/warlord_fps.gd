extends "res://tools/checks/warlord_check.gd"
## The frame rate in the Ash Warlord's second phase: its seams lit, the two grunts it summoned, two
## heroes, and a spell cast every five seconds, with the debug overlay open, for one minute. The
## fighters are given health enough to live through it all. Reports the frames in each second and
## the slowest frame. Run it in a window that stays in view, with V-Sync on and nothing else on the
## command line: `godot --path godot -s res://tools/checks/warlord_fps.gd`. Changes the tuning file
## and puts it back.

const GRUNTS := 2
const SECONDS := 60
const WANTED := 60
const CAST_EVERY := 5


func _run() -> void:
	await _met({"magic.damage_per_charge": 1, "enemies.grunt.max_health": 100000,
			"boss.max_health": 100000})
	await _press("debug_toggle_overlay")
	await _tap("p2_attack")
	await _steps(5)
	var second := _stage().hero(2)
	_check(second != null, "player 2 has joined")
	_check(await _to_shift(), "it shifts into phase two")
	await _until_mode(Action.SUMMON)
	await _while_mode(Action.SUMMON)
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
	print("  slowest frame %.1f ms, %d casts, never fewer than %d grunts" % [
			slowest, casts, fewest])
	_check(_warlord.phase() == 2 and _showing(SEAMED) == SEAMED.size(), "in phase two, seams lit")
	_check(fewest == GRUNTS, "two grunts all the way through")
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
