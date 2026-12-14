extends SceneTree
## Every hero clip sampled through its length; its widest pose (the largest painted bounds) is
## drawn four times the in-game size facing right, facing left, and as player 2 (tinted), and saved
## one image per clip. Usage: `godot --path godot -s res://tools/checks/hero_clips.gd -- out=<folder>`.

const ZOOM := 4.0
const SAMPLES := 24
const GROUND_Y := 640.0
const XS := [260.0, 640.0, 1020.0]
const TINT := Color("#5a8fd8")

var _figures: Array[Node2D] = []
## The folder the images go into.
var _shots := "user://hero_clips/"


func _initialize() -> void:
	_main.call_deferred()


func _main() -> void:
	for arg: String in OS.get_cmdline_user_args():
		if arg.begins_with("out="):
			_shots = arg.substr(4).path_join("")
	var source := (load("res://world/hero.tscn") as PackedScene).instantiate()
	var animator := source.get_node("Body/HeroAnimator") as AnimationPlayer
	var shape := source.get_node("Body/Shape") as Node2D
	var stage := Node2D.new()
	root.add_child(stage)
	var backdrop := ColorRect.new()
	backdrop.color = Color("#4a4550")
	backdrop.size = Vector2(1280.0, 720.0)
	stage.add_child(backdrop)
	var ground := ColorRect.new()
	ground.color = Color("#2a2630")
	ground.position = Vector2(0.0, GROUND_Y)
	ground.size = Vector2(1280.0, 80.0)
	stage.add_child(ground)
	for i: int in 3:
		var figure := Node2D.new()
		figure.name = "Body"
		figure.position = Vector2(XS[i], GROUND_Y)
		figure.scale = Vector2(-ZOOM if i == 1 else ZOOM, ZOOM)
		figure.add_child(shape.duplicate())
		stage.add_child(figure)
		_figures.append(figure)
	await process_frame
	for art: Sprite2D in _arts(_figures[2]):
		art.set_instance_shader_parameter(&"tint_color", TINT)
		art.set_instance_shader_parameter(&"tint_strength", 0.8)
	DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path(_shots))
	for clip_name: StringName in animator.get_animation_list():
		var clip := animator.get_animation(clip_name)
		var widest := 0.0
		var widest_at := 0.0
		for step: int in SAMPLES + 1:
			var time := clip.length * step / float(SAMPLES)
			_pose(clip, time, _figures[0])
			var bounds := _bounds(_figures[0])
			if bounds.get_area() > widest:
				widest = bounds.get_area()
				widest_at = time
		for figure: Node2D in _figures:
			_pose(clip, widest_at, figure)
		await process_frame
		await RenderingServer.frame_post_draw
		var image := root.get_texture().get_image()
		image.save_png(ProjectSettings.globalize_path(_shots + "widest_%s.png" % clip_name))
		print("SHOT %s at t=%.2f of %.2f (bounds %.0f)" % [clip_name, widest_at, clip.length, widest])
	source.free()
	quit()


## The painted pieces under [param figure].
func _arts(figure: Node) -> Array[Sprite2D]:
	var found: Array[Sprite2D] = []
	for child: Node in figure.get_children():
		if child is Sprite2D and child.name == &"Art":
			found.append(child as Sprite2D)
		found.append_array(_arts(child))
	return found


## The painted pieces' bounds in [param figure]'s space.
func _bounds(figure: Node2D) -> Rect2:
	var box := Rect2()
	var first := true
	for art: Sprite2D in _arts(figure):
		var xform := figure.global_transform.affine_inverse() * art.global_transform
		var size := art.texture.get_size()
		for corner: Vector2 in [Vector2.ZERO, Vector2(size.x, 0.0), size, Vector2(0.0, size.y)]:
			var at := xform * (corner + art.offset)
			if first:
				box = Rect2(at, Vector2.ZERO)
				first = false
			else:
				box = box.expand(at)
	return box


## Applies every value track of [param clip] at [param time] to the nodes under [param body].
func _pose(clip: Animation, time: float, body: Node) -> void:
	for track: int in clip.get_track_count():
		if clip.track_get_type(track) != Animation.TYPE_VALUE:
			continue
		var path := clip.track_get_path(track)
		var target := body.get_node_or_null(NodePath(String(path.get_concatenated_names())))
		if target == null:
			continue
		target.set_indexed(NodePath(String(path.get_concatenated_subnames())),
				clip.value_track_interpolate(track, time))
