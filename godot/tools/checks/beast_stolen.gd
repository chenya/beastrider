extends SceneTree
## Take the beast for yourself, on a Shift+F3 beast in the stage's first screen.
## Mount in reach (ten), not out of reach left-right or in depth (ten each); dismount beside it on
## the roomier side, on screen; the riding speed ratio; a sweep through four grunts on both sides
## hits each once, then kills them for player 1; a cast keeps the mount; an attack queued in a
## sweep's recovery sweeps again.

const TUNING := "res://data/tuning.json"

var _fails := 0
var _stage: Stage
var _run: Node
var _director: WaveDirector
var _world: Node2D
var _beast_values: Dictionary
var _grunt_health := 0.0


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


func _beasts() -> Array[Beast]:
	var found: Array[Beast] = []
	for node: Node in get_nodes_in_group("beasts"):
		found.append(node as Beast)
	return found


func _main() -> void:
	var data: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(TUNING))
	_beast_values = data["beast"]
	_grunt_health = data["enemies"]["grunt"]["max_health"]
	_run = root.get_node("Run")
	change_scene_to_file("res://stage.tscn")
	await process_frame
	await process_frame
	await _frames(3)
	_stage = current_scene.get_node("Stage") as Stage
	_director = current_scene.get_node("WaveDirector") as WaveDirector
	_world = current_scene.get_node("World") as Node2D
	var hero := _stage.hero(1)
	hero.position = Vector2(300.0, 560.0)
	await _frames(2)
	var shift := InputEventKey.new()
	shift.physical_keycode = KEY_F3
	shift.shift_pressed = true
	shift.pressed = true
	Input.parse_input_event(shift)
	await _frames(3)
	var release := shift.duplicate() as InputEventKey
	release.pressed = false
	Input.parse_input_event(release)
	await _frames(3)
	var beasts := _beasts()
	_check(beasts.size() == 1, "Shift+F3 placed one beast (%d)" % beasts.size())
	if beasts.is_empty():
		_finish()
		return
	var beast := beasts[0]
	_check(beast.is_idle(), "it is idle")
	var grunts_now := 0
	for child: Node in _world.get_children():
		if child is Enemy:
			grunts_now += 1
	_check(grunts_now == 0, "Shift+F3 sent no grunt (%d)" % grunts_now)
	await _reach(hero, beast)
	await _dismount_side(hero, beast)
	await _speed(hero, beast)
	await _sweep(hero, beast)
	await _cast(hero)
	await _queued(hero, beast)
	_finish()


func _finish() -> void:
	print("FAILURES: %d" % _fails)
	quit()


# Puts the hero at an offset from the beast's feet (its own feet = the beast's + offset).
func _place(hero: Hero, beast: Beast, offset: Vector2) -> void:
	hero.position = beast.position + offset
	await _frames(2)


func _reach(hero: Hero, beast: Beast) -> void:
	var reach: float = _beast_values["mount_reach"]
	var depth: float = _beast_values["mount_depth_tolerance"]
	var mounted := 0
	for i: int in 10:
		await _place(hero, beast, Vector2(reach - 4.0, 0.0))
		await _hold("p1_mount")
		await _frames(2)
		if hero.is_mounted() and beast.rider_player() == 1:
			mounted += 1
		await _hold("p1_mount")
		await _frames(2)
	_check(mounted == 10, "in reach: mounted 10 of 10 (%d)" % mounted)
	var far := 0
	for i: int in 10:
		await _place(hero, beast, Vector2(reach + 6.0, 0.0))
		await _hold("p1_mount")
		await _frames(2)
		if hero.is_mounted():
			far += 1
			await _hold("p1_mount")
	_check(far == 0, "out of reach left-right: nothing 10 of 10 (%d mounted)" % far)
	var deep := 0
	for i: int in 10:
		await _place(hero, beast, Vector2(20.0, depth + 6.0))
		await _hold("p1_mount")
		await _frames(2)
		if hero.is_mounted():
			deep += 1
			await _hold("p1_mount")
	_check(deep == 0, "out of mount depth: nothing 10 of 10 (%d mounted)" % deep)


func _dismount_side(hero: Hero, beast: Beast) -> void:
	await _place(hero, beast, Vector2(30.0, 0.0))
	await _hold("p1_mount")
	await _frames(2)
	_check(hero.is_mounted(), "mounted for the dismount")
	var on_beast := absf(hero.position.x - beast.position.x) < 1.0
	_check(on_beast, "the rider sits over the beast (%.0f vs %.0f)"
			% [hero.position.x, beast.position.x])
	await _hold("p1_mount")
	await _frames(2)
	var half: float = float(_beast_values["body_width"]) / 2.0
	var span_left: float = _stage.camera_x()
	var room_right: float = span_left + 1280.0 - (beast.position.x + half)
	var room_left: float = beast.position.x - half - span_left
	var right_side := hero.position.x > beast.position.x
	_check(not hero.is_mounted() and beast.is_idle(), "dismounted; the beast is idle")
	_check(right_side == (room_right >= room_left),
			"landed on the roomier side (hero %.0f, beast %.0f)"
			% [hero.position.x, beast.position.x])
	_check(absf(hero.position.x - beast.position.x) >= half,
			"landed beside the beast, clear of its body")


func _speed(hero: Hero, beast: Beast) -> void:
	await _place(hero, beast, Vector2(30.0, 0.0))
	var start := hero.position.x
	await _hold("p1_left", 20)
	var on_foot := absf(hero.position.x - start)
	await _place(hero, beast, Vector2(30.0, 0.0))
	await _hold("p1_mount")
	await _frames(2)
	start = hero.position.x
	await _hold("p1_left", 20)
	var riding := absf(hero.position.x - start)
	var expected: float = float(_beast_values["hero_speeds"]["horizontal_speed"]) \
			/ float(data_hero_speed())
	var ratio := riding / maxf(on_foot, 1.0)
	_check(absf(ratio - expected) < 0.08,
			"riding is faster by the tuned ratio (%.2f, expected %.2f)" % [ratio, expected])
	await _hold("p1_mount")
	await _frames(2)


func data_hero_speed() -> float:
	var data: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(TUNING))
	return data["hero"]["horizontal_speed"]


func _grunts_in_place(count: int) -> Array[Enemy]:
	for i: int in count:
		_director.spawn_grunt()
	var grunts: Array[Enemy] = []
	var guard := 0
	while grunts.size() < count and guard < 600:
		await physics_frame
		guard += 1
		grunts.clear()
		for child: Node in _world.get_children():
			if child is Enemy and (child as Enemy).is_waiting():
				grunts.append(child as Enemy)
	return grunts


func _sweep(hero: Hero, beast: Beast) -> void:
	await _place(hero, beast, Vector2(20.0, 0.0))
	await _hold("p1_mount")
	await _frames(2)
	_check(hero.is_mounted(), "mounted for the sweep")
	var reach: float = _beast_values["tail"]["reach"]
	# Four training dummies, two each side: they take hits and never strike back.
	var offsets := [-reach + 30.0, -reach * 0.5, reach * 0.5, reach - 30.0]
	var pushes := [0.0, 0.0, 0.0, 0.0]
	var counts := [0, 0, 0, 0]
	var dummies: Array[Node2D] = []
	var dummy_scene := load("res://world/training_dummy.tscn") as PackedScene
	for i: int in 4:
		var dummy := dummy_scene.instantiate() as Node2D
		dummy.position = beast.position + Vector2(offsets[i], 0.0)
		_world.add_child(dummy)
		var index := i
		dummy.connect("was_hit", func(direction: float, _strength: float) -> void:
			counts[index] += 1
			pushes[index] = direction)
		dummies.append(dummy)
	await _frames(3)
	var hits_before := hero.hits_landed()
	await _hold("p1_attack")
	var guard := 0
	while beast.sweep_phase() != -1 and guard < 240:
		await physics_frame
		guard += 1
	_check(counts == [1, 1, 1, 1], "one sweep hit each of four dummies once (%s)" % [counts])
	_check(pushes[0] < 0.0 and pushes[1] < 0.0 and pushes[2] > 0.0 and pushes[3] > 0.0,
			"each pushed away from the beast on its own side (%s)" % [pushes])
	_check(hero.hits_landed() - hits_before == 4, "counted as four hits")
	for dummy: Node2D in dummies:
		dummy.queue_free()
	await _frames(3)
	# Kill credit: one grunt, swept twice (the hero rider's damage set kills a grunt in two).
	var grunts := await _grunts_in_place(1)
	_check(grunts.size() == 1, "a grunt in play")
	if grunts.is_empty():
		return
	var kills_before: int = _run.player_kills(1)
	for sweep: int in 2:
		if not hero.is_mounted():
			await _place(hero, beast, Vector2(20.0, 0.0))
			await _hold("p1_mount")
			await _frames(2)
		# Near the tail's far end: beyond the grunt's own reach of the rider.
		if is_instance_valid(grunts[0]):
			grunts[0].position = beast.position + Vector2(reach - 20.0, 0.0)
		hero.refill_health()
		await _hold("p1_attack")
		guard = 0
		while beast.sweep_phase() != -1 and guard < 240:
			await physics_frame
			guard += 1
			if beast.sweep_phase() == 0 and is_instance_valid(grunts[0]):
				grunts[0].position = beast.position + Vector2(reach - 20.0, 0.0)
		await _frames(10)
		print("  after sweep %d: mounted %s, state %d, grunt valid %s, health %.0f, alive %s" % [
			sweep, hero.is_mounted(), hero.state(), is_instance_valid(grunts[0]),
			grunts[0].health() if is_instance_valid(grunts[0]) else -1.0,
			grunts[0].is_alive() if is_instance_valid(grunts[0]) else false])
	var kills: int = _run.player_kills(1) - kills_before
	_check(kills == 1, "the sweep's kill is player 1's (%d)" % kills)
	if not hero.is_mounted():
		await _place(hero, beast, Vector2(20.0, 0.0))
		await _hold("p1_mount")
		await _frames(2)


func _cast(hero: Hero) -> void:
	print("  before the cast: mounted %s, state %d" % [hero.is_mounted(), hero.state()])
	hero.refill_magic()
	await _hold("p1_magic")
	var guard := 0
	while hero.is_casting() and guard < 400:
		await physics_frame
		guard += 1
	await _frames(5)
	_check(hero.is_mounted(), "a cast while riding keeps the mount")


func _queued(hero: Hero, beast: Beast) -> void:
	if not hero.is_mounted():
		return
	await _hold("p1_attack")
	var guard := 0
	while beast.sweep_phase() != 2 and guard < 240:
		await physics_frame
		guard += 1
	await _hold("p1_attack")
	guard = 0
	while beast.sweep_phase() == 2 and guard < 240:
		await physics_frame
		guard += 1
	_check(beast.sweep_phase() == 0, "an attack queued in the recovery sweeps again (phase %d)"
			% beast.sweep_phase())
	_check(hero.attack_phase() == 0 and hero.is_mounted(), "and never swings the axe")
