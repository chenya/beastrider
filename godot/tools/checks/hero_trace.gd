extends SceneTree
## Prints the hero's F2 boxes each physics frame through the same scripted moments in the stage
## (standing, a full axe swing, a walk, a turn, a swing to the left), so a run before a change and a
## run after it can be compared.

var _frame := 0


func _initialize() -> void:
	_main.call_deferred()


func _frames(hero: Hero, count: int, label: String) -> void:
	for i: int in count:
		await physics_frame
		_frame += 1
		print("TRACE %s %d hurt %s attack %s pos %s" % [label, i, _r(hero.hurtbox()),
				_r(hero.attack_box()), _v(hero.position)])


func _r(box: Rect2) -> String:
	return "(%.2f %.2f %.2f %.2f)" % [box.position.x, box.position.y, box.size.x, box.size.y]


func _v(at: Vector2) -> String:
	return "(%.2f %.2f)" % [at.x, at.y]


func _main() -> void:
	change_scene_to_file("res://stage.tscn")
	await process_frame
	await process_frame
	for i: int in 3:
		await physics_frame
	var stage := current_scene.get_node("Stage") as Stage
	var hero := stage.hero(1)
	hero.position = Vector2(400.0, 560.0)
	await _frames(hero, 5, "stand")
	Input.action_press("p1_attack")
	await _frames(hero, 2, "swing")
	Input.action_release("p1_attack")
	await _frames(hero, 50, "swing")
	Input.action_press("p1_right")
	await _frames(hero, 30, "walk")
	Input.action_release("p1_right")
	Input.action_press("p1_left")
	await _frames(hero, 10, "turn")
	Input.action_release("p1_left")
	Input.action_press("p1_attack")
	await _frames(hero, 2, "swing_left")
	Input.action_release("p1_attack")
	await _frames(hero, 50, "swing_left")
	print("TRACE done %d frames" % _frame)
	quit()
