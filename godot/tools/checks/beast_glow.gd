extends "res://tools/checks/beast_check.gd"
## The telegraph's glow along the beast's tail: it shows only in a grunt rider's wind-up, swells to
## full by the tuned share of it and is held, and is gone on the step the sweep begins; the grunt's
## own arm and blade glow start and end with it. It goes when the rider is thrown in its wind-up and
## when the run ends. Under a hero nothing ever glows. Changes the tuning file and puts it back.
## Usage:
## `godot --path godot --fixed-fps 60 --disable-vsync -s res://tools/checks/beast_glow.gd`.

## Sweeps watched under a grunt.
const SWEEPS := 4


func _run() -> void:
	await _grunt_sweeps()
	await _thrown_in_wind_up()
	await _hero_sweeps()
	await _run_ends()


## A grunt sweeps at the hero again and again; every step of each sweep is watched.
func _grunt_sweeps() -> void:
	var beast := await _ridden_in()
	if beast == null:
		return
	var rider := _beast_rider()
	var ramp: float = _tuning.call("telegraph_glow_ramp")
	var sweeps := 0
	var wrong := 0
	var apart := 0
	var rising := true
	var full_at: Array[float] = []
	var ended := 0
	var last := 0.0
	var was_phase: int = Sweep.NONE
	for i: int in 60 * 30:
		if sweeps >= SWEEPS:
			break
		if beast.sweep_phase() == Sweep.NONE and i % 90 == 0:
			_hero().position = beast.position + Vector2(beast.facing_x() * 90.0, 2.0)
		await _step()
		if not is_instance_valid(beast) or not is_instance_valid(rider):
			break
		var phase := beast.sweep_phase()
		var level := _beast_glow(beast)
		var due := 0.0
		if phase == Sweep.WIND_UP:
			due = 1.0 if ramp <= 0.0 else minf(beast.sweep_progress() / ramp, 1.0)
			if was_phase != Sweep.WIND_UP:
				last = 0.0
			rising = rising and level >= last
			if level >= 1.0 and (full_at.size() == sweeps):
				full_at.append(beast.sweep_progress())
			last = level
		if absf(level - due) > 0.001 or _tail_shown(beast) != (0 if due == 0.0 else _tail_count()):
			wrong += 1
		if absf(_glow(rider) - level) > 0.001:
			apart += 1
		if phase == Sweep.ACTIVE and was_phase == Sweep.WIND_UP:
			sweeps += 1
			if level == 0.0 and _tail_shown(beast) == 0 and _glow(rider) == 0.0:
				ended += 1
		was_phase = phase
	var on_time := full_at.all(func(at: float) -> bool: return at >= ramp and at < ramp + 0.05)
	_check(sweeps >= SWEEPS and wrong == 0 and rising and on_time and full_at.size() >= SWEEPS,
			"under a grunt the tail glows only in the wind-up, full by %s of it (tuned %.2f), held "
			% [", ".join(full_at.map(func(at: float) -> String: return "%.2f" % at)), ramp]
			+ "(%d sweeps, %d wrong steps)" % [sweeps, wrong])
	_check(ended == sweeps, "gone on the step each sweep begins (%d of %d)" % [ended, sweeps])
	_check(apart == 0, "the grunt's arm and blade glow start and end with the tail (%d apart)"
			% apart)


## Throws the grunt with a cast while it winds up: the tail's glow goes with it.
func _thrown_in_wind_up() -> void:
	var beast := await _ridden_in()
	if beast == null:
		return
	var rider := _beast_rider()
	var lit := false
	for i: int in 60 * 10:
		if beast.sweep_phase() == Sweep.NONE and i % 90 == 0:
			_hero().position = beast.position + Vector2(beast.facing_x() * 90.0, 2.0)
		await _step()
		if beast.sweep_phase() == Sweep.WIND_UP and _beast_glow(beast) > 0.0:
			lit = true
			break
	if not lit:
		_check(false, "the grunt wound up a sweep")
		return
	_hero().refill_magic()
	await _tap("p1_magic", 1)
	var late := -1
	for i: int in 240:
		await _step()
		if beast.is_idle() or not is_instance_valid(rider) or not rider.is_mounted():
			late = 0
			while _beast_glow(beast) > 0.0 or _tail_shown(beast) > 0:
				late += 1
				if late > 2:
					break
				await _step()
			break
	_check(late >= 0 and late <= 1, "a rider thrown in its wind-up takes the glow with it "
			+ "(%d steps late)" % late)


## The hero climbs on and sweeps again and again: no step ever glows.
func _hero_sweeps() -> void:
	var beast := await _spare_beast()
	if beast == null:
		return
	if not await _mount(beast):
		_check(false, "the hero climbs on")
		return
	var sweeps := 0
	var lit := 0
	var was_phase: int = Sweep.NONE
	for i: int in 60 * 12:
		if i % 40 == 0:
			Input.action_press("p1_attack")
		elif i % 40 == 3:
			Input.action_release("p1_attack")
		await _step()
		if _beast_glow(beast) > 0.0 or _tail_shown(beast) > 0:
			lit += 1
		var phase := beast.sweep_phase()
		if phase == Sweep.WIND_UP and was_phase != Sweep.WIND_UP:
			sweeps += 1
		was_phase = phase
	Input.action_release("p1_attack")
	_check(sweeps >= 5 and lit == 0, "under the hero no sweep glows (%d sweeps, %d lit steps)"
			% [sweeps, lit])
	_restore()


## Lets the grunt's sweeps kill the hero: from the step the run ends, nothing glows.
func _run_ends() -> void:
	var beast := await _ridden_in()
	if beast == null:
		return
	var rider := _beast_rider()
	_tune({"beast.tail.damage": 100, "enemies.grunt.attack.damage": 100})
	var ended := false
	for i: int in 60 * 20:
		if beast.sweep_phase() == Sweep.NONE and i % 90 == 0 and not _hero().is_dead():
			_hero().position = beast.position + Vector2(beast.facing_x() * 90.0, 2.0)
		await _step(true)
		if not _run_state.call("is_playing"):
			ended = true
			break
	var lit := 0
	for i: int in 60 * 3:
		await _step(true)
		if _beast_glow(beast) > 0.0 or _tail_shown(beast) > 0 or _glow(rider) > 0.0:
			lit += 1
	_check(ended and lit == 0, "once every hero has fallen, nothing glows (%d lit steps)" % lit)
	_restore()


## How many of the tail's glow sprites show on [param beast].
func _tail_shown(beast: Beast) -> int:
	var count := 0
	for glow: Sprite2D in _tail_glows(beast):
		count += 1 if glow.visible else 0
	return count


func _tail_count() -> int:
	return _config().glow_pieces.size()


func _tail_glows(beast: Beast) -> Array[Sprite2D]:
	var found: Array[Sprite2D] = []
	var body := beast.get_node("Body")
	for pivot: NodePath in _config().glow_pieces:
		found.append(body.get_node(String(pivot) + "/Art/Glow") as Sprite2D)
	return found


func _config() -> EnemyVisualConfig:
	return load("res://world/beast_visual.tres") as EnemyVisualConfig
