extends "res://tools/checks/beast_check.gd"
## The frame rate with the painted beast as busy as it gets (FR-024): a grunt rides it in, a cast
## throws the grunt off and the hero climbs on, player 2 joins, ten more grunts fill the stage, the
## hero sweeps the tail again and again (climbing back on whenever a grunt knocks it off), and
## player 2 casts every five seconds, with the debug overlay open, for one minute. The grunts are
## given health enough to live through it all. Reports the frames in each second and the slowest
## frame. Run it in a window that stays in view, with V-Sync on and nothing else on the command
## line: `godot --path godot -s res://tools/checks/beast_fps.gd`. Changes the tuning file and puts
## it back.

const GRUNTS := 10
const SECONDS := 60
const WANTED := 60
const CAST_EVERY := 5
## Frames between the riding hero's tail sweeps.
const SWEEP_EVERY := 40
## The share of the minute the hero must spend riding.
const RIDING := 0.9


func _run() -> void:
	var beast := await _ridden_in({"magic.damage_per_charge": 1,
			"enemies.grunt.max_health": 100000})
	if beast == null:
		return
	if not await _stolen(beast):
		return
	await _press("debug_toggle_overlay")
	await _tap("p2_attack")
	await _steps(5)
	var second := _stage().hero(2)
	_check(second != null, "player 2 has joined")
	if second == null:
		return
	second.position = Vector2(760.0, 600.0)
	for i: int in GRUNTS:
		_grunt(Vector2(160.0 + 100.0 * i, 500.0 + 22.0 * (i % 6)))
	await _steps(60)
	var per_second: Array[int] = []
	var slowest := 0.0
	var fewest := GRUNTS
	var casts := 0
	var sweeps := 0
	var frames := 0
	var count := 0
	var riding := 0
	var remounts := 0
	var start := Time.get_ticks_usec()
	var last := start
	var mark := start
	while per_second.size() < SECONDS:
		for hero: Hero in [_hero(), second]:
			hero.refill_health()
		fewest = mini(fewest, _enemies().size())
		count += 1
		if _hero().is_mounted():
			riding += 1
		elif count % 20 == 0 and not _freeze.call("is_frozen") and is_instance_valid(beast) \
				and beast.is_idle():
			_hero().position = beast.position + Vector2(20.0, 0.0)
			Input.action_press("p1_mount")
			remounts += 1
		elif count % 20 == 2:
			Input.action_release("p1_mount")
		if count % SWEEP_EVERY == 0:
			Input.action_press("p1_attack")
			sweeps += 1
		elif count % SWEEP_EVERY == 2:
			Input.action_release("p1_attack")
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
				second.refill_magic()
				Input.action_press("p2_magic")
				casts += 1
			else:
				Input.action_release("p2_magic")
	for action: String in ["p1_attack", "p1_mount", "p2_magic"]:
		Input.action_release(action)
	print("  frames per second: ", per_second)
	print("  slowest frame %.1f ms, %d casts, %d sweeps, %d times back on, never fewer than %d grunts"
			% [slowest, casts, sweeps, remounts, fewest])
	_check(riding >= RIDING * count, "the hero rode the beast for %d%% of the minute or more (%d%%)"
			% [roundi(RIDING * 100.0), roundi(100.0 * riding / count)])
	_check(fewest >= GRUNTS, "ten grunts or more all the way through")
	# A second's count can miss one frame that fell just past its end.
	_check(per_second.min() >= WANTED - 1, "%d frames or more in every second (%d)"
			% [WANTED - 1, per_second.min()])


## Throws the beast's grunt off with a cast and climbs on in its place; true once the hero rides.
func _stolen(beast: Beast) -> bool:
	var rider := _beast_rider()
	_hero().position = beast.position + Vector2(beast.facing_x() * 120.0, 2.0)
	_hero().refill_magic()
	await _tap("p1_magic", 1)
	for i: int in 240:
		await _step()
		if not is_instance_valid(rider) or not rider.is_mounted():
			break
	_check(not is_instance_valid(rider) or not rider.is_mounted(), "a cast threw the grunt off")
	while _freeze.call("is_frozen") or _run_state.call("is_cast_frozen"):
		await _step()
	await _steps(30)
	var riding := await _mount(beast)
	_check(riding, "the hero climbed on the stolen beast")
	return riding


func _press(action: String) -> void:
	for pressed: bool in [true, false]:
		var event := InputEventAction.new()
		event.action = action
		event.pressed = pressed
		Input.parse_input_event(event)
		await process_frame
