extends SceneTree
## Knocked off a beast, and back on:
## - the whole beast stays on screen at both edges while ridden; a left-behind idle beast is freed;
## - F10 carries a ridden beast; R leaves no beast and no rider behind;
## - hits from a grunt and a brute throw the rider beside a beast that can be mounted at once;
## - a mounted hero collects a potion, and one by the screen's edge with the beast's body;
## - co-op: one rider at a time, either can ride, player 1 wins a same-frame press;
## - a hit to 0 throws and fells the hero, who gets back up on foot when the encounter is cleared;
## - the boss's attacks throw the rider; the thrown grunt never remounts over an encounter.
## Backs up the tuning file and restores it.

const TUNING := "res://data/tuning.json"

var _fails := 0
var _original := ""
var _tuning: Node
var _run: Node
var _beast_values: Dictionary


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


func _stage() -> Stage:
	return current_scene.get_node("Stage") as Stage


func _director() -> WaveDirector:
	return current_scene.get_node("WaveDirector") as WaveDirector


func _world() -> Node2D:
	return current_scene.get_node("World") as Node2D


func _fresh() -> void:
	change_scene_to_file("res://stage.tscn")
	await process_frame
	await process_frame
	await _frames(3)


func _beasts() -> Array[Beast]:
	var found: Array[Beast] = []
	for node: Node in get_nodes_in_group("beasts"):
		if not node.is_queued_for_deletion():
			found.append(node as Beast)
	return found


# An idle beast beside [param hero], mounted by it; null if that fails.
func _mounted_beast(hero: Hero) -> Beast:
	_director().spawn_beast_beside(hero)
	await _frames(2)
	var beast: Beast = null
	for each: Beast in _beasts():
		if each.is_idle():
			beast = each
	if beast == null:
		return null
	hero.position = beast.position + Vector2(30.0, 0.0)
	await _frames(2)
	var action := "p%d_mount" % hero.player_index()
	await _hold(action)
	await _frames(2)
	return beast if hero.is_mounted() else null


func _write(data: Dictionary) -> void:
	var file := FileAccess.open(TUNING, FileAccess.WRITE)
	file.store_string(JSON.stringify(data, "  "))
	file.close()
	_tuning.reload()


func _restore() -> void:
	var file := FileAccess.open(TUNING, FileAccess.WRITE)
	file.store_string(_original)
	file.close()
	_tuning.reload()


func _main() -> void:
	_original = FileAccess.get_file_as_string(TUNING)
	_tuning = root.get_node("Tuning")
	_run = root.get_node("Run")
	_beast_values = (JSON.parse_string(_original) as Dictionary)["beast"]
	await _edges_and_left_behind()
	await _skip_and_restart()
	await _thrown_by_enemies()
	await _potion()
	await _coop()
	await _fall_and_revive()
	await _boss()
	_restore()
	_check(_tuning.rejected_field() == "", "the original tuning file is back")
	print("FAILURES: %d" % _fails)
	quit()


# Whether the beast's whole body is on screen.
func _beast_on_screen(beast: Beast) -> bool:
	var left := _stage().camera_x()
	var body := beast.body_rect()
	return body.position.x >= left - 0.5 and body.end.x <= left + 1280.0 + 0.5


func _edges_and_left_behind() -> void:
	await _fresh()
	var hero := _stage().hero(1)
	hero.position = Vector2(400.0, 560.0)
	await _frames(2)
	var beast := await _mounted_beast(hero)
	_check(beast != null, "mounted a Shift+F3 beast")
	if beast == null:
		return
	# The left edge of the screen at the start, then the right edge inside the first encounter.
	await _hold("p1_left", 90)
	var left_ok := _beast_on_screen(beast)
	_check(left_ok, "at the left edge the whole beast stays on screen (body %s, camera %.0f)"
			% [beast.body_rect(), _stage().camera_x()])
	_stage().skip_to_next_encounter()
	await _frames(30)
	_check(_stage().state() == 1, "encounter 1 is locked")
	await _hold("p1_right", 150)
	_check(_beast_on_screen(beast), "at a locked screen's right edge the whole beast stays on screen")
	await _hold("p1_left", 150)
	_check(_beast_on_screen(beast), "and at its left edge")
	# A beast left behind: dismount, clear the encounter, travel on.
	await _hold("p1_mount")
	await _frames(2)
	var left_behind := beast
	var guard := 0
	while _stage().state() == 1 and guard < 20:
		_director().skip_wave()
		await _frames(40)
		guard += 1
	# On through encounter 2, so the screen moves well past where the beast was left.
	_stage().skip_to_next_encounter()
	await _frames(30)
	guard = 0
	while _stage().state() == 1 and guard < 20:
		_director().skip_wave()
		await _frames(40)
		guard += 1
	_stage().skip_to_next_encounter()
	await _frames(30)
	print("  left behind: camera %.0f, beast %s" % [_stage().camera_x(),
			left_behind.position if is_instance_valid(left_behind) else Vector2.ZERO])
	var gone := not is_instance_valid(left_behind) or left_behind.is_queued_for_deletion()
	_check(gone, "an idle beast left behind is freed once it is off the left of the screen")


func _skip_and_restart() -> void:
	await _fresh()
	var hero := _stage().hero(1)
	hero.position = Vector2(400.0, 560.0)
	await _frames(2)
	var beast := await _mounted_beast(hero)
	if beast == null:
		_check(false, "mounted for F10")
		return
	_stage().skip_to_next_encounter()
	await _frames(10)
	var carried := absf(beast.position.x - hero.position.x) < 1.0 and beast.rider_player() == 1
	_check(carried, "F10 carries the ridden beast with its rider (%.0f vs %.0f)"
			% [beast.position.x, hero.position.x])
	_run.restart()
	await process_frame
	await process_frame
	await _frames(5)
	var fresh_hero := _stage().hero(1)
	_check(_beasts().is_empty() and not fresh_hero.is_mounted(),
			"R leaves no beast and no rider behind (%d beasts)" % _beasts().size())


func _grunt_or_brute(brute: bool) -> Enemy:
	if brute:
		_director().spawn_brute()
	else:
		_director().spawn_grunt()
	var guard := 0
	while guard < 600:
		await physics_frame
		guard += 1
		for child: Node in _world().get_children():
			if child is Enemy and (child as Enemy).is_waiting():
				return child as Enemy
	return null


func _thrown_by_enemies() -> void:
	await _fresh()
	# Before encounter 1: no waves, only the enemy each case sends.
	var hero := _stage().hero(1)
	hero.position = Vector2(400.0, 560.0)
	await _frames(5)
	for brute: bool in [false, true]:
		var name := "a brute" if brute else "a grunt"
		var beast := await _mounted_beast(hero)
		if beast == null:
			_check(false, "mounted for %s" % name)
			continue
		var health := hero.health()
		var enemy := await _grunt_or_brute(brute)
		if enemy == null:
			_check(false, "%s came in" % name)
			continue
		var guard := 0
		while hero.is_mounted() and guard < 60 * 20:
			await physics_frame
			guard += 1
		print("  %s: thrown after %d frames, beast valid %s, idle %s, hero state %d, health %.0f" % [
			name, guard, is_instance_valid(beast), beast.is_idle() if is_instance_valid(beast) else false,
			hero.state(), hero.health()])
		var thrown := not hero.is_mounted() and hero.health() < health
		_check(thrown, "%s's blow deals its damage and throws the rider (%.0f -> %.0f)"
				% [name, health, hero.health()])
		var beside := absf(hero.position.x - beast.position.x) < 250.0
		_check(beside and beast.is_idle() and not beast.enemy_thrown(),
				"the rider lands beside an idle beast (%.0f from it)"
				% absf(hero.position.x - beast.position.x))
		# Back on at once: as soon as the stagger ends.
		guard = 0
		while hero.state() != 0 and guard < 120:
			await physics_frame
			guard += 1
		hero.position = beast.position + Vector2(30.0, 0.0)
		await _frames(1)
		await _hold("p1_mount")
		await _frames(2)
		_check(hero.is_mounted(), "and climbs straight back on")
		await _hold("p1_mount")
		for child: Node in _world().get_children():
			if child is Enemy:
				child.queue_free()
		for node: Beast in _beasts():
			node.queue_free()
		await _frames(30)


func _hurt_both() -> void:
	var data: Dictionary = JSON.parse_string(_original)
	data["hero"]["max_health"] = 1
	_write(data)
	await _frames(2)
	_restore()
	await _frames(2)


func _potion() -> void:
	await _fresh()
	var hero := _stage().hero(1)
	hero.position = Vector2(400.0, 560.0)
	await _frames(2)
	var beast := await _mounted_beast(hero)
	if beast == null:
		_check(false, "mounted for the potion")
		return
	await _hurt_both()
	var potion := (load("res://world/potion.tscn") as PackedScene).instantiate() as Node2D
	potion.set("kind", "Health")
	potion.position = hero.position
	_world().add_child(potion)
	await _frames(5)
	_check(hero.health() > 1.0 and hero.is_mounted(),
			"a mounted hero collects a potion (%.0f)" % hero.health())
	# At the screen's edge the beast keeps its rider 100 px in, out of reach of a potion an enemy
	# left by the edge; riding over it with the beast's body collects it.
	await _hold("p1_left", 90)
	await _hurt_both()
	var edge := (load("res://world/potion.tscn") as PackedScene).instantiate() as Node2D
	edge.set("kind", "Health")
	edge.position = Vector2(_stage().camera_x() + 24.0, hero.position.y)
	_world().add_child(edge)
	var gap := hero.position.x - edge.position.x
	await _frames(5)
	_check(hero.health() > 1.0 and hero.is_mounted() and gap > 50.0,
			"riding over a potion by the screen's edge collects it (%.0f px from the rider, %.0f)"
			% [gap, hero.health()])


func _coop() -> void:
	await _fresh()
	await _hold("p2_attack")
	await _frames(40)
	var one := _stage().hero(1)
	var two := _stage().hero(2)
	if two == null:
		_check(false, "player 2 joined")
		return
	one.position = Vector2(400.0, 560.0)
	await _frames(2)
	var beast := await _mounted_beast(one)
	if beast == null:
		_check(false, "player 1 mounted for co-op")
		return
	two.position = beast.position + Vector2(-40.0, 0.0)
	await _frames(2)
	await _hold("p2_mount")
	await _frames(2)
	_check(not two.is_mounted() and beast.rider_player() == 1,
			"player 2's press on a ridden beast does nothing")
	await _hold("p1_mount")
	await _frames(2)
	two.position = beast.position + Vector2(-40.0, 0.0)
	await _frames(2)
	await _hold("p2_mount")
	await _frames(2)
	_check(two.is_mounted() and beast.rider_player() == 2, "after the dismount, player 2 rides")
	await _hold("p2_mount")
	await _frames(2)
	one.position = beast.position + Vector2(40.0, 0.0)
	two.position = beast.position + Vector2(-40.0, 0.0)
	await _frames(2)
	Input.action_press("p1_mount")
	Input.action_press("p2_mount")
	await _frames(2)
	Input.action_release("p1_mount")
	Input.action_release("p2_mount")
	await _frames(2)
	_check(one.is_mounted() and not two.is_mounted() and beast.rider_player() == 1,
			"pressing on the same frame, player 1 mounts")
	var shared := false
	for frame: int in 120:
		await physics_frame
		if one.is_mounted() and two.is_mounted():
			shared = true
	_check(not shared, "never two riders at once")


func _fall_and_revive() -> void:
	await _fresh()
	await _hold("p2_attack")
	await _frames(40)
	var one := _stage().hero(1)
	var two := _stage().hero(2)
	if two == null:
		return
	two.position = Vector2(400.0, 560.0)
	await _frames(2)
	_stage().skip_to_next_encounter()
	await _frames(20)
	var beast := await _mounted_beast(two)
	if beast == null:
		_check(false, "player 2 mounted for the fall")
		return
	await _hurt_both()
	one.position = Vector2(_stage().camera_x() + 60.0, 440.0)
	var guard := 0
	while not two.is_dead() and guard < 60 * 25:
		await physics_frame
		one.refill_health()
		guard += 1
	_check(two.is_dead() and not two.is_mounted() and beast.is_idle(),
			"a hit to 0 throws the rider and fells them beside an idle beast")
	# Clear the encounter: the fallen hero gets back up on foot.
	guard = 0
	while _stage().state() == 1 and guard < 30:
		_director().skip_wave()
		await _frames(40)
		guard += 1
	await _frames(30)
	_check(not two.is_dead() and not two.is_mounted(), "and gets back up on foot after the clear")


func _boss() -> void:
	await _fresh()
	var hero := _stage().hero(1)
	var guard := 0
	while not (_stage().current_encounter() == 3 and _stage().state() == 1) and guard < 60:
		if _stage().state() == 1:
			_director().skip_wave()
		else:
			_stage().skip_to_next_encounter()
		await _frames(40)
		guard += 1
	var boss := _stage().boss()
	guard = 0
	while (boss == null or not boss.is_alive()) and guard < 600:
		await physics_frame
		boss = _stage().boss()
		guard += 1
	if boss == null:
		print("  boss: current %d, state %d" % [_stage().current_encounter(), _stage().state()])
		_check(false, "the boss arrived")
		return
	var throws := 0
	for attempt: int in 3:
		hero.refill_health()
		var beast := await _mounted_beast(hero)
		if beast == null:
			print("  boss attempt %d: could not mount" % attempt)
			continue
		guard = 0
		while hero.is_mounted() and guard < 60 * 30:
			await physics_frame
			hero.refill_health()
			guard += 1
		if not hero.is_mounted():
			throws += 1
		else:
			print("  boss attempt %d: still mounted after 30 s" % attempt)
		for each: Beast in _beasts():
			each.queue_free()
		await _frames(90)
	_check(throws == 3, "the boss's attacks throw the rider, 3 of 3 (%d)" % throws)
