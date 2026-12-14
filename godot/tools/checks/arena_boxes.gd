extends SceneTree
## Records every fighter's box in the arena relative to its owner's feet (size and offset), so a run
## before a change and a run after it can be compared.
## Usage: `godot --path godot -s res://tools/checks/arena_boxes.gd -- out=<file>`.

const POTION_SCENE := "res://world/potion.tscn"
const DUMMY_SCENE := "res://world/training_dummy.tscn"

var _world: Node
var _hero: Hero
var _boxes: Dictionary = {}


func _rel(owner: Node2D, box: Rect2) -> Array:
	return [box.position.x - owner.position.x, box.position.y - owner.position.y, box.size.x, box.size.y]


func _initialize() -> void:
	_run.call_deferred()


func _run() -> void:
	var out := ""
	for arg: String in OS.get_cmdline_user_args():
		if arg.begins_with("out="):
			out = arg.substr(4)
	change_scene_to_file("res://arena.tscn")
	await process_frame
	await process_frame
	_world = current_scene.get_node("World")
	_hero = _world.get_node("Hero") as Hero
	var director := current_scene.get_node("WaveDirector") as WaveDirector
	await physics_frame
	_boxes["hero_hurtbox"] = _rel(_hero, _hero.hurtbox())
	# The hero's swing, facing right then left, read in its active part.
	for side: String in ["p1_right", "p1_left"]:
		Input.action_press(side)
		await physics_frame
		Input.action_release(side)
		Input.action_press("p1_attack")
		for i: int in 40:
			await physics_frame
			if _hero.attack_box().size.x > 0.0:
				_boxes["hero_attack_" + side] = _rel(_hero, _hero.attack_box())
				break
		Input.action_release("p1_attack")
		for i: int in 40:
			await physics_frame
	# A dummy, a grunt and a brute.
	var dummy := (load(DUMMY_SCENE) as PackedScene).instantiate() as TrainingDummy
	dummy.position = Vector2(300.0, 560.0)
	_world.add_child(dummy)
	await physics_frame
	await physics_frame
	_boxes["dummy_hurtbox"] = _rel(dummy, dummy.hurtbox())
	director.spawn_grunt()
	director.spawn_brute()
	var seen := {}
	for i: int in 60 * 30:
		_hero.refill_health()
		for child: Node in _world.get_children():
			if child is Enemy and (child as Enemy).is_alive():
				var e := child as Enemy
				var k := str(e.kind).to_lower()
				if e.hurtbox().size.x > 0.0 and not seen.has(k + "_hurtbox"):
					seen[k + "_hurtbox"] = _rel(e, e.hurtbox())
				if e.attack_box().size.x > 0.0 and not seen.has(k + "_attack"):
					seen[k + "_attack"] = _rel(e, e.attack_box())
		if seen.size() == 4:
			break
		await physics_frame
	_boxes.merge(seen)
	# Potions of each kind.
	for kind: String in ["Health", "Magic"]:
		var potion := (load(POTION_SCENE) as PackedScene).instantiate() as Potion
		potion.kind = kind
		potion.position = Vector2(900.0, 600.0)
		_world.add_child(potion)
		await physics_frame
		await physics_frame
		_boxes["potion_" + kind.to_lower()] = _rel(potion, potion.pickup_box())
	var keys := _boxes.keys()
	keys.sort()
	for k: String in keys:
		print("%-24s %s" % [k, _boxes[k]])
	print("recorded %d boxes" % _boxes.size())
	if out != "":
		var f := FileAccess.open(out, FileAccess.WRITE)
		f.store_string(JSON.stringify(_boxes, "  ", true))
		f.close()
	quit(0 if _boxes.size() == 10 else 1)
