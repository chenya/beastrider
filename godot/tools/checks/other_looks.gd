extends SceneTree
## Saves pictures of everything that is not a grunt (the brute, the training dummy, the beast and the
## Ash Warlord) standing, moving, winding up, striking, hit and dying, so a run before a change and a
## run after it can be laid side by side. The brute's, the dummy's and the beast's are scripted step
## for step and come out identical; the Warlord's pauses are random, so it is cut out around its feet.
## Usage: `godot --path godot --fixed-fps 60 --disable-vsync -s res://tools/checks/other_looks.gd
## -- out=<folder>`.

const CUT := Vector2(420.0, 320.0)
const STATUS_NAMES := ["entering", "idle", "attacking", "stunned", "phase_shift", "summon", "dying"]

var _out := "user://other_looks/"


func _initialize() -> void:
	for arg: String in OS.get_cmdline_user_args():
		if arg.begins_with("out="):
			_out = arg.substr(4).path_join("")
	DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path(_out))
	_main.call_deferred()


func _main() -> void:
	await _brute()
	await _dummy()
	await _beast()
	await _boss()
	print("done")
	quit()


func _fresh() -> void:
	change_scene_to_file("res://stage.tscn")
	await process_frame
	await process_frame
	await physics_frame


func _world() -> Node2D:
	return current_scene.get_node("World") as Node2D


func _hero() -> Hero:
	return (current_scene.get_node("Stage") as Stage).hero(1)


func _steps(count: int) -> void:
	for i: int in count:
		if not _hero().is_dead():
			_hero().refill_health()
		await physics_frame


func _tap(action: String, steps: int) -> void:
	Input.action_press(action)
	await _steps(steps)
	Input.action_release(action)


func _shot(shot_name: String, around: Node2D) -> void:
	await RenderingServer.frame_post_draw
	var image := root.get_texture().get_image()
	if around != null:
		var feet := around.get_global_transform_with_canvas().origin
		var cut := Rect2(feet - Vector2(CUT.x / 2.0, CUT.y - 40.0), CUT)
		image = image.get_region(Rect2i(cut.intersection(Rect2(Vector2.ZERO, image.get_size()))))
	image.save_png(_out + shot_name + ".png")


func _brute() -> void:
	await _fresh()
	var hero := _hero()
	hero.position = Vector2(640.0, 560.0)
	var brute := (load("res://world/brute.tscn") as PackedScene).instantiate() as Enemy
	brute.position = Vector2(-80.0, 520.0)
	_world().add_child(brute)
	await _steps(120)
	await _shot("brute_walking", brute)
	var wound := false
	for i: int in 60 * 12:
		await _steps(1)
		if brute.is_winding_up() and not wound:
			wound = true
			await _steps(20)
			await _shot("brute_winding_up", brute)
		if brute.attack_box().has_area():
			await _shot("brute_striking", brute)
			break
	await _steps(90)
	await _shot("brute_waiting", brute)
	hero.position = brute.position + Vector2(60.0, 0.0)
	await _tap("p1_left", 1)
	await _tap("p1_attack", 2)
	var health := brute.health()
	for i: int in 40:
		await _steps(1)
		if brute.health() < health:
			await _shot("brute_hit", brute)
			break
	hero.refill_magic()
	await _tap("p1_magic", 2)
	for i: int in 120:
		await _steps(1)
		if brute.is_knocked_down():
			await _steps(20)
			await _shot("brute_knocked_down", brute)
			break
	for cast: int in 8:
		hero.refill_magic()
		await _tap("p1_magic", 2)
		for i: int in 60:
			await _steps(1)
			if not brute.is_alive():
				break
		if not brute.is_alive():
			await _steps(12)
			await _shot("brute_dying", brute)
			break


func _dummy() -> void:
	await _fresh()
	var hero := _hero()
	hero.position = Vector2(500.0, 560.0)
	var dummy := (load("res://world/training_dummy.tscn") as PackedScene).instantiate() as Node2D
	dummy.position = Vector2(570.0, 560.0)
	_world().add_child(dummy)
	await _steps(30)
	await _shot("dummy_standing", dummy)
	await _tap("p1_right", 1)
	await _tap("p1_attack", 2)
	await _steps(14)
	await _shot("dummy_hit", dummy)


func _beast() -> void:
	await _fresh()
	var hero := _hero()
	hero.position = Vector2(400.0, 560.0)
	await _steps(5)
	(current_scene.get_node("WaveDirector") as WaveDirector).spawn_beast_beside(hero)
	await _steps(10)
	var beast := get_nodes_in_group("beasts")[0] as Beast
	await _shot("beast_idle", beast)
	hero.position = beast.position + Vector2(30.0, 0.0)
	await _steps(2)
	await _tap("p1_mount", 2)
	await _tap("p1_right", 25)
	await _shot("beast_walking", beast)
	await _tap("p1_attack", 2)
	var shown := -1
	for i: int in 90:
		await _steps(1)
		if beast.sweep_phase() >= 0 and beast.sweep_phase() != shown and beast.sweep_progress() > 0.5:
			shown = beast.sweep_phase()
			await _shot("beast_sweep_%d" % shown, beast)


func _boss() -> void:
	await _fresh()
	(current_scene.get_node("Stage") as Stage).skip_to_boss()
	var seen := {}
	var hero := _hero()
	for i: int in 60 * 120:
		await _steps(1)
		var boss := (current_scene.get_node("Stage") as Stage).boss()
		if boss == null:
			continue
		if i == 60 * 25:
			boss.set_health_near_threshold()
		if i > 60 * 25 and i % 200 == 0:
			hero.refill_magic()
			Input.action_press("p1_magic")
		elif i % 200 == 5:
			Input.action_release("p1_magic")
		var status: String = STATUS_NAMES[boss.state()]
		if boss.telegraph() > 0.5:
			status += "_warning"
		elif boss.attack_box().has_area():
			status += "_striking"
		if not seen.has(status):
			seen[status] = true
			await _steps(3)
			if is_instance_valid(boss):
				await _shot("boss_" + status, boss)
		if status == "dying":
			break
	print("boss seen: ", seen.keys())
