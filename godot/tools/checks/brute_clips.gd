extends "res://tools/checks/grunt_clips.gd"
## The brute's painted sizes at rest, measured on the placed pieces' own pixels, and every brute
## clip at its widest pose, drawn larger than in the game facing right and left, one image per
## clip.
## Usage: `godot --path godot -s res://tools/checks/brute_clips.gd -- out=<folder>`.

const BRUTE := "res://world/brute.tscn"
## Small enough for a toppled brute and its club to fit, large enough to see a gap.
const DRAWN := 2.4
const FLOOR_Y := 600.0
const PLACES := [300.0, 980.0]
## The shoulder armour's lower edge, in px above the feet: above it the brute may pass its hurtbox.
const ARMOUR_EDGE := 67.4
const HURTBOX_HALF := 36.0
const PASSES_BY := 8.0
const LEAST_BODY := 48.0

var _fails := 0


func _main() -> void:
	_shots = "user://brute_clips/"
	for arg: String in OS.get_cmdline_user_args():
		if arg.begins_with("out="):
			_shots = arg.substr(4).path_join("")
	DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path(_shots))
	var source := (load(BRUTE) as PackedScene).instantiate()
	var clips := source.get_node("Body/Clips") as AnimationPlayer
	var shape := source.get_node("Body/Shape") as Node2D
	var stage := Node2D.new()
	root.add_child(stage)
	_slab(stage, Color("#4a4550"), Rect2(0.0, 0.0, 1280.0, 720.0))
	_slab(stage, Color("#2a2630"), Rect2(0.0, FLOOR_Y, 1280.0, 720.0 - FLOOR_Y))
	for i: int in PLACES.size():
		var figure := Node2D.new()
		figure.name = "Body"
		figure.position = Vector2(PLACES[i], FLOOR_Y)
		figure.scale = Vector2(-DRAWN if i == 1 else DRAWN, DRAWN)
		figure.add_child(shape.duplicate())
		stage.add_child(figure)
		_figures.append(figure)
	await process_frame
	_measure(_figures[0])
	for clip_name: StringName in clips.get_animation_list():
		var clip := clips.get_animation(clip_name)
		var widest := 0.0
		var widest_at := 0.0
		for step: int in SAMPLES + 1:
			var time := clip.length * step / float(SAMPLES)
			_pose(clip, time, _figures[0])
			var area := _bounds(_figures[0]).get_area()
			if area > widest:
				widest = area
				widest_at = time
		for figure: Node2D in _figures:
			_pose(clip, widest_at, figure)
		await process_frame
		await RenderingServer.frame_post_draw
		var image := root.get_texture().get_image()
		image.save_png(ProjectSettings.globalize_path(_shots + "widest_%s.png" % clip_name))
		print("SHOT %s at t=%.2f of %.2f" % [clip_name, widest_at, clip.length])
	source.free()
	print("FAILURES: %d" % _fails)
	quit(1 if _fails > 0 else 0)


func _slab(parent: Node, color: Color, area: Rect2) -> void:
	var slab := ColorRect.new()
	slab.color = color
	slab.position = area.position
	slab.size = area.size
	parent.add_child(slab)


func _check(ok: bool, what: String) -> void:
	print(("PASS " if ok else "FAIL ") + what)
	_fails += 0 if ok else 1


## The resting sizes, in game px from the middle of the feet, against the hurtbox.
func _measure(figure: Node2D) -> void:
	var height := 0.0
	var body := Vector2(INF, -INF)
	var wide := Vector2(INF, -INF)
	for art: Sprite2D in _arts(figure):
		var piece := String(art.get_parent().name)
		var to_figure := figure.global_transform.affine_inverse() * art.global_transform
		var image := art.texture.get_image()
		for y: int in image.get_height():
			for x: int in image.get_width():
				if image.get_pixel(x, y).a < 0.5:
					continue
				var at := to_figure * (Vector2(x + 0.5, y + 0.5) + art.offset)
				if piece != "Club":
					height = maxf(height, -at.y)
				if piece == "Head" or (piece == "Torso" and at.y > -ARMOUR_EDGE):
					body = Vector2(minf(body.x, at.x), maxf(body.y, at.x))
				elif piece == "Torso" or piece.contains("Arm") or piece.contains("arm"):
					wide = Vector2(minf(wide.x, at.x), maxf(wide.y, at.x))
	_check(height >= 120.0 and height <= 130.0, "it stands %.1f px tall (120 to 130)" % height)
	_check(body.y - body.x >= LEAST_BODY and body.x >= -HURTBOX_HALF and body.y <= HURTBOX_HALF,
			"head and body are %.1f px wide, %.1f to %.1f (at least %.0f, inside the hurtbox)"
			% [body.y - body.x, body.x, body.y, LEAST_BODY])
	var limit := HURTBOX_HALF + PASSES_BY
	_check(wide.x >= -limit and wide.y <= limit,
			"armour and arms reach %.1f to %.1f (at most %.0f past each side of the hurtbox)"
			% [wide.x, wide.y, PASSES_BY])
