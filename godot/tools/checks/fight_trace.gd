extends SceneTree
## Records a scripted fight. Run it before a change and after it: equal TRACE and SUMMARY lines mean
## the same boxes, damage, reach, speeds and timing. A grunt and then a brute fight a hero who stands,
## strikes back and casts, traced one line per fighter per physics step. The beast's rider sweeping its
## tail and the Ash Warlord use the run's random numbers, so they are summed up instead: every box
## relative to its owner's feet, every wind-up's length and every damage dealt.
## The rider needs a lone beast rider in encounter 1, so the tuning file is changed and restored.
## Usage: `godot --path godot -s res://tools/checks/fight_trace.gd`; add `--fixed-fps 60 --disable-vsync`
## to run it faster than real time.

const TUNING := "res://data/tuning.json"

var _original := ""
var _tuning: Node
var _part := ""
var _step := 0
## The current summed-up part's facts, each once; empty while a part is traced instead.
var _facts := {}
var _summing := false
var _winding := {}


func _initialize() -> void:
	_main.call_deferred()


func _main() -> void:
	_tuning = root.get_node("Tuning")
	_original = FileAccess.get_file_as_string(TUNING)
	seed(1)
	for kind: String in ["grunt", "brute"]:
		await _duel(kind)
	await _rider()
	await _boss()
	print("TRACE done")
	quit()


func _fresh(part: String) -> void:
	change_scene_to_file("res://stage.tscn")
	await process_frame
	await process_frame
	await physics_frame
	_part = part
	_step = 0
	_summing = part in ["rider", "boss"]
	_facts = {}
	_winding = {}


func _world() -> Node2D:
	return current_scene.get_node("World") as Node2D


func _hero() -> Hero:
	return (current_scene.get_node("Stage") as Stage).hero(1)


func _duel(kind: String) -> void:
	await _fresh(kind)
	var hero := _hero()
	hero.position = Vector2(640.0, 560.0)
	var enemy := (load("res://world/%s.tscn" % kind) as PackedScene).instantiate() as Enemy
	enemy.position = Vector2(-60.0, 520.0)
	_world().add_child(enemy)
	await _steps(60 * 12)
	for blow: int in 2:
		hero.position = enemy.position + Vector2(60.0, 0.0)
		await _tap("p1_left", 1)
		await _tap("p1_attack", 2)
		await _steps(60)
	hero.refill_magic()
	await _tap("p1_magic", 2)
	await _steps(60 * 4)


func _rider() -> void:
	var data: Dictionary = JSON.parse_string(_original)
	data["stage"]["encounters"][0]["waves"] = [{"grunts": 0, "brutes": 0, "beast_riders": 1}]
	_write(JSON.stringify(data, "  "))
	await _fresh("rider")
	(current_scene.get_node("Stage") as Stage).skip_to_next_encounter()
	await _steps(60 * 40)
	_write(_original)
	_sum_up()


func _boss() -> void:
	await _fresh("boss")
	(current_scene.get_node("Stage") as Stage).skip_to_boss()
	await _steps(60 * 60)
	_sum_up()


func _write(text: String) -> void:
	var file := FileAccess.open(TUNING, FileAccess.WRITE)
	file.store_string(text)
	file.close()
	_tuning.reload()


func _tap(action: String, steps: int) -> void:
	Input.action_press(action)
	await _steps(steps)
	Input.action_release(action)


func _steps(count: int) -> void:
	for i: int in count:
		_hero().refill_health()
		await physics_frame
		_step += 1
		if _summing:
			_gather()
		else:
			_trace()


func _trace() -> void:
	var hero := _hero()
	_line("hero", hero, hero.hurtbox(), hero.attack_box(), hero.health(), "")
	for child: Node in _world().get_children():
		if child is Enemy:
			var enemy := child as Enemy
			_line("enemy", enemy, enemy.hurtbox(), enemy.attack_box(), enemy.health(),
					"%s %s" % [enemy.is_winding_up(), enemy.is_mounted()])
		elif child is Boss:
			var boss := child as Boss
			_line("boss", boss, boss.hurtbox(), boss.attack_box(), boss.health(),
					"%.3f" % boss.telegraph())


## Adds this step's facts to the current part's.
func _gather() -> void:
	var hero := _hero()
	if hero.health() < hero.max_health():
		_fact("damage %.1f" % (hero.max_health() - hero.health()))
	for child: Node in _world().get_children():
		if child is Enemy:
			var enemy := child as Enemy
			var who := "rider" if enemy.is_mounted() else "grunt"
			_boxes(who, enemy, enemy.hurtbox(), enemy.attack_box())
			_wind_up(who, enemy, enemy.is_winding_up())
		elif child is Boss:
			var boss := child as Boss
			_boxes("boss", boss, boss.hurtbox(), boss.attack_box())


## Adds [param at]'s boxes relative to its feet, mirrored to one side.
func _boxes(who: String, at: Node2D, hurt: Rect2, attack: Rect2) -> void:
	for pair: Array in [["hurt", hurt], ["attack", attack]]:
		var box: Rect2 = pair[1]
		if not box.has_area():
			continue
		var left := box.position.x - at.position.x
		var offset := minf(absf(left), absf(left + box.size.x))
		_fact("%s %s %.1f off %.1f, %.1f x %.1f" % [who, pair[0], offset,
				box.position.y - at.position.y, box.size.x, box.size.y])


## Adds the length of [param enemy]'s wind-up, in steps, when it ends.
func _wind_up(who: String, enemy: Enemy, winding: bool) -> void:
	var id := enemy.get_instance_id()
	if winding:
		_winding[id] = int(_winding.get(id, 0)) + 1
	elif _winding.get(id, 0) > 0:
		if enemy.attack_box().has_area():
			_fact("%s wind-up %d steps" % [who, _winding[id]])
		_winding[id] = 0


func _fact(what: String) -> void:
	_facts[what] = true


func _sum_up() -> void:
	var lines := _facts.keys()
	lines.sort()
	for line: String in lines:
		print("SUMMARY %s %s" % [_part, line])


func _line(who: String, at: Node2D, hurt: Rect2, attack: Rect2, health: float, more: String) -> void:
	print("TRACE %s %d %s (%.2f %.2f) hurt %s attack %s health %.1f %s" % [_part, _step, who,
			at.position.x, at.position.y, _rect(hurt), _rect(attack), health, more])


func _rect(box: Rect2) -> String:
	return "%.2f %.2f %.2f %.2f" % [box.position.x, box.position.y, box.size.x, box.size.y]
