extends SceneTree
## Every clip of the Ash Warlord sampled through its length; its widest pose (the largest painted
## bounds) is drawn larger than in the game, facing right and facing left, in phase one and, with
## its seams lit, in phase two, and saved one image per clip and phase. Also measures
## the placed rig at rest against the sizes it was painted to.
## Usage: `godot --path godot -s res://tools/checks/warlord_clips.gd -- out=<folder>`.

const ZOOM := 1.75
const SAMPLES := 24
const GROUND_Y := 690.0
const XS := [320.0, 960.0]
## The shoulder armour's lower edge, above the ground: the body is the torso below it, and the head.
const ARMOUR_EDGE := 134.0
const TORSO := "Shape/Hips/Torso"
const HEAD := "Shape/Hips/Torso/Head"
const OTHERS := ["Shape/Hips/Cloak", "Shape/Hips/Torso/ArmNear",
		"Shape/Hips/Torso/ArmNear/ForearmNear", "Shape/Hips/Torso/ArmFar",
		"Shape/Hips/Torso/ArmFar/ForearmFar"]

var _bodies: Array[Node2D] = []
var _fails := 0
var _outlines := {}
## The folder the images go into.
var _shots := "user://warlord_clips/"


func _initialize() -> void:
	_main.call_deferred()


func _main() -> void:
	for arg: String in OS.get_cmdline_user_args():
		if arg.begins_with("out="):
			_shots = arg.substr(4).path_join("")
	DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path(_shots))
	var backdrop := ColorRect.new()
	backdrop.color = Color("#4a4550")
	backdrop.size = Vector2(1280.0, 720.0)
	root.add_child(backdrop)
	for i: int in XS.size():
		var boss := (load("res://world/boss.tscn") as PackedScene).instantiate() as Node2D
		boss.process_mode = Node.PROCESS_MODE_DISABLED
		boss.position = Vector2(XS[i], GROUND_Y)
		boss.scale = Vector2(-ZOOM if i == 1 else ZOOM, ZOOM)
		root.add_child(boss)
		(boss.get_node("Body/Rim") as Node2D).visible = false
		_bodies.append(boss.get_node("Body") as Node2D)
	await process_frame
	_sizes()
	var player := _bodies[0].get_node("Clips") as AnimationPlayer
	for clip_name: StringName in player.get_animation_list():
		var length := player.get_animation(clip_name).length
		var widest := 0.0
		var widest_at := 0.0
		for step: int in SAMPLES + 1:
			var time := minf(length * step / float(SAMPLES), length * 0.9999)
			_pose(_bodies[0], clip_name, time)
			var bounds := _bounds(_bodies[0], _arts(_bodies[0]))
			if bounds.get_area() > widest:
				widest = bounds.get_area()
				widest_at = time
		for phase: int in [1, 2]:
			for body: Node2D in _bodies:
				_pose(body, clip_name, widest_at)
				body.get_node("Seams").set("_level", 1.0 if phase == 2 else 0.0)
				body.get_node("Seams").call("set_hidden", false)
			await process_frame
			await RenderingServer.frame_post_draw
			var path := _shots + "widest_%s_phase_%d.png" % [clip_name, phase]
			root.get_texture().get_image().save_png(ProjectSettings.globalize_path(path))
		print("SHOT %s at t=%.2f of %.2f (bounds %.0f)" % [clip_name, widest_at, length, widest])
	print("FAILURES: %d" % _fails)
	quit(1 if _fails > 0 else 0)


## The placed rig at rest, in in-game px on painted pixels.
func _sizes() -> void:
	var body := _bodies[0]
	_pose(body, &"idle", 0.0)
	var head: Array[Sprite2D] = [body.get_node(HEAD + "/Art") as Sprite2D]
	var torso: Array[Sprite2D] = [body.get_node(TORSO + "/Art") as Sprite2D]
	var others: Array[Sprite2D] = []
	for path: String in OTHERS:
		others.append(body.get_node(path + "/Art") as Sprite2D)
	var height := -_bounds(body, head).position.y
	var trunk := _bounds(body, head).merge(_bounds(body, torso, -ARMOUR_EDGE))
	var wide := _bounds(body, others).merge(_bounds(body, torso))
	_check(height >= 230.0 and height <= 245.0, "%.1f px tall to the crown's tip" % height)
	_check(trunk.size.x >= 74.0 and trunk.position.x >= -55.0 and trunk.end.x <= 55.0,
			"the body is %.1f px wide, x %.1f to %.1f" % [
			trunk.size.x, trunk.position.x, trunk.end.x])
	_check(wide.position.x >= -63.0 and wide.end.x <= 63.0,
			"arms, armour and cloak x %.1f to %.1f" % [wide.position.x, wide.end.x])


func _check(ok: bool, what: String) -> void:
	print(("PASS " if ok else "FAIL ") + what)
	_fails += 0 if ok else 1


func _pose(body: Node2D, clip: StringName, time: float) -> void:
	var player := body.get_node("Clips") as AnimationPlayer
	player.play(clip)
	player.seek(time, true)


## The painted pieces under [param figure].
func _arts(figure: Node) -> Array[Sprite2D]:
	var found: Array[Sprite2D] = []
	for child: Node in figure.get_children():
		if child is Sprite2D and child.name == &"Art":
			found.append(child as Sprite2D)
		found.append_array(_arts(child))
	return found


## The bounds of the painted pixels of [param arts] in [param body]'s space, of those under
## [param below] only.
func _bounds(body: Node2D, arts: Array[Sprite2D], below := -INF) -> Rect2:
	var low := Vector2(INF, INF)
	var high := Vector2(-INF, -INF)
	for art: Sprite2D in arts:
		var to_body := body.global_transform.affine_inverse() * art.global_transform
		for point: Vector2 in _outline(art.texture):
			var at := to_body * (point + art.offset)
			if at.y >= below:
				low = low.min(at)
				high = high.max(at)
	return Rect2(low, high - low)


## The outermost painted pixels of [param texture], row by row.
func _outline(texture: Texture2D) -> PackedVector2Array:
	if _outlines.has(texture):
		return _outlines[texture]
	var image := texture.get_image()
	var found := PackedVector2Array()
	for y: int in image.get_height():
		var first := -1
		var last := -1
		for x: int in image.get_width():
			if image.get_pixel(x, y).a > 0.5:
				first = x if first < 0 else first
				last = x
		if first >= 0:
			found.append_array([Vector2(first, y), Vector2(last + 1, y),
					Vector2(first, y + 1), Vector2(last + 1, y + 1)])
	_outlines[texture] = found
	return found
