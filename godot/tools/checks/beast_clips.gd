extends "res://tools/checks/grunt_clips.gd"
## The painted beast's clips, measured on the placed pieces' own pixels. Every clip at its widest
## pose, facing right and left, must leave no gap at any joint: near each pivot, the two pieces
## meeting there may enclose no unpainted spot of a screen pixel or more. The feet stand on the
## ground: both soles in the stand, and each planted sole all through its stance in the walk, the
## run and the steps in place, where each also comes down where it rose. Standing, its height, its
## body's width without the tail and its seat are measured; in the sweep, how far the tail's end
## reaches. Each widest pose is also drawn larger than in the game, one image per clip.
## Usage: `godot --path godot -s res://tools/checks/beast_clips.gd -- out=<folder>`.

const BEAST := "res://world/beast.tscn"
const TUNING := "res://data/tuning.json"
## Small enough for the beast and its sweeping tail to fit twice, large enough to see a gap.
const DRAWN := 1.8
const FLOOR_Y := 560.0
const PLACES := [330.0, 950.0]
## The gaits: how long a cycle's planted part is, as a share; the far foot is half a cycle on.
const STANCES := {&"beast_walk": 0.6, &"beast_run": 0.38, &"beast_march": 0.6}
## The gait that steps in place: its planted soles must also come down where they rose, in px.
const IN_PLACE := &"beast_march"
## How far from the ground a sole may be, in px.
const ON_GROUND := 1.0
## Around each pivot, the square searched for a gap, half its side, and its cell, in px.
const NEAR_JOINT := 10.0
const CELL := 0.5
## Fewer enclosed cells than this at a joint, under one screen pixel, cannot show.
const LEAST_GAP := 4
## Painted where the pieces together are at least this opaque.
const SOLID := 0.5
const SWEEP_SAMPLES := 96
const STAND := &"beast_stand"

var _fails := 0
var _bob := 0.0
var _soles := {}
var _images := {}


func _main() -> void:
	_shots = "user://beast_clips/"
	for arg: String in OS.get_cmdline_user_args():
		if arg.begins_with("out="):
			_shots = arg.substr(4).path_join("")
	DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path(_shots))
	_bob = JSON.parse_string(FileAccess.get_file_as_string(TUNING))["beast"]["bob_amount"]
	var source := (load(BEAST) as PackedScene).instantiate()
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
	_measure(clips.get_animation(STAND))
	for clip_name: StringName in STANCES:
		_planted(clip_name, clips.get_animation(clip_name), STANCES[clip_name])
	_reach(clips.get_animation(&"beast_tail_sweep"))
	var gaps := 0
	for clip_name: StringName in clips.get_animation_list():
		var clip := clips.get_animation(clip_name)
		var widest := 0.0
		var widest_at := 0.0
		for step: int in SAMPLES + 1:
			var time := minf(clip.length * step / float(SAMPLES), clip.length * 0.9999)
			_posed(clip, time, _figures[0])
			var area := _bounds(_figures[0]).get_area()
			if area > widest:
				widest = area
				widest_at = time
		var found := 0
		for figure: Node2D in _figures:
			_posed(clip, widest_at, figure)
			found += _gaps(figure)
		if found > 0:
			print("  %s at t=%.2f: %d unpainted cells enclosed near a joint" % [
					clip_name, widest_at, found])
		gaps += found
		await process_frame
		await RenderingServer.frame_post_draw
		var image := root.get_texture().get_image()
		image.save_png(ProjectSettings.globalize_path(_shots + "widest_%s.png" % clip_name))
		print("SHOT %s at t=%.2f of %.2f" % [clip_name, widest_at, clip.length])
	_check(gaps == 0, "no gap at any joint in any clip's widest pose, both ways (%d cells)" % gaps)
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


## Poses [param figure] as the game does: the clip, then the drawing raised by its share of the
## tuned bob.
func _posed(clip: Animation, time: float, figure: Node2D) -> void:
	_pose(clip, time, figure)
	var shape := figure.get_node("Shape") as Node2D
	shape.position.y = (shape.get_node("Bob") as Node2D).position.y * _bob


func _piece(figure: Node2D, path: String) -> Node2D:
	return figure.get_node(path) as Node2D


## Where [param node] is in [param figure]'s space, in game px, up negative.
func _at(figure: Node2D, node: Node2D) -> Vector2:
	return figure.global_transform.affine_inverse() * node.global_position


## The standing sizes, in game px from the ground under the body's centre.
func _measure(stand: Animation) -> void:
	var figure := _figures[0]
	_posed(stand, 0.0, figure)
	var height := 0.0
	var body := Vector2(INF, -INF)
	for art: Sprite2D in _arts(figure):
		var tail := String(art.get_parent().name).begins_with("Tail")
		var to_figure := figure.global_transform.affine_inverse() * art.global_transform
		var image := _image(art.texture)
		for y: int in image.get_height():
			for x: int in image.get_width():
				if image.get_pixel(x, y).a < 0.5:
					continue
				var at := to_figure * (Vector2(x + 0.5, y + 0.5) + art.offset)
				height = maxf(height, -at.y)
				if not tail:
					body = Vector2(minf(body.x, at.x), maxf(body.y, at.x))
	_check(height >= 100.0 and height <= 115.0, "it stands %.1f px tall (100 to 115)" % height)
	_check(body.y - body.x >= 133.0 and body.x >= -100.0 and body.y <= 100.0,
			"without the tail it is %.1f px wide, x %.1f to %.1f (133 or more, inside -100 to 100)"
			% [body.y - body.x, body.x, body.y])
	var seat := -_at(figure, figure.get_node("Shape/Hips/Torso/Seat") as Node2D).y
	_check(seat >= 66.0 and seat <= 74.0, "the seat is %.1f px above the feet (66 to 74)" % seat)
	var worst := 0.0
	for side: String in ["Near", "Far"]:
		worst = maxf(worst, _sole_height(figure, side))
	_check(worst <= ON_GROUND, "standing, both soles are on the ground (%.2f px off)" % worst)


## Where along the ground [param side]'s sole is: the middle of its painted ends, in px.
func _sole_x(figure: Node2D, side: String) -> float:
	var path := "Shape/Hips/Leg%s/Shin%s/Foot%s/Art" % [side, side, side]
	var art := figure.get_node(path) as Sprite2D
	var to_figure := figure.global_transform.affine_inverse() * art.global_transform
	var total := 0.0
	var ends := _sole(art.texture)
	for point: Vector2 in ends:
		total += (to_figure * (point + art.offset)).x
	return total / maxf(ends.size(), 1.0)


## How far [param side]'s sole is from the ground, in px.
func _sole_height(figure: Node2D, side: String) -> float:
	var path := "Shape/Hips/Leg%s/Shin%s/Foot%s/Art" % [side, side, side]
	var art := figure.get_node(path) as Sprite2D
	var to_figure := figure.global_transform.affine_inverse() * art.global_transform
	var lowest := -INF
	for point: Vector2 in _sole(art.texture):
		lowest = maxf(lowest, (to_figure * (point + art.offset)).y)
	return absf(lowest)


## Every planted moment of a gait: each foot's sole on the ground while it is planted.
func _planted(clip_name: StringName, clip: Animation, stance: float) -> void:
	var figure := _figures[0]
	var worst := 0.0
	var samples := 0
	var along := {"Near": Vector2(INF, -INF), "Far": Vector2(INF, -INF)}
	for step: int in 120:
		var share := step / 120.0
		_posed(clip, share * clip.length, figure)
		for side: String in ["Near", "Far"]:
			var own := fposmod(share + (0.5 if side == "Far" else 0.0), 1.0)
			# The very ends of the stance blend with the swing.
			if own < 0.02 or own > stance - 0.02:
				continue
			samples += 1
			worst = maxf(worst, _sole_height(figure, side))
			var x := _sole_x(figure, side)
			along[side] = Vector2(minf(along[side].x, x), maxf(along[side].y, x))
	_check(samples > 60 and worst <= ON_GROUND,
			"%s: every planted sole on the ground (%.2f px off, %d)" % [clip_name, worst, samples])
	if clip_name == IN_PLACE:
		var spread := maxf(along["Near"].y - along["Near"].x, along["Far"].y - along["Far"].x)
		_check(spread <= ON_GROUND,
				"%s: each foot comes down where it rose (%.2f px apart)" % [clip_name, spread])


## How far the tail's end reaches from the body's centre at the sweep's widest.
func _reach(sweep: Animation) -> void:
	var figure := _figures[0]
	var end := "Shape/Hips/Torso/TailBase/TailUpper/TailMid/TailLower/TailTip/TailEnd"
	var most := 0.0
	for step: int in SWEEP_SAMPLES + 1:
		_posed(sweep, minf(sweep.length * step / float(SWEEP_SAMPLES), sweep.length * 0.9999), figure)
		most = maxf(most, absf(_at(figure, figure.get_node(end) as Node2D).x))
	_check(most >= 135.0 and most <= 160.0,
			"at the sweep's widest the tail's end is %.2f px from the centre (135 to 160)" % most)


## The unpainted cells near any joint of [param figure] that the two pieces meeting there enclose:
## the piece turning at the pivot and the one it hangs from (the torso, for a thigh). Pieces that
## only overlap, such as the two legs, may leave the ground showing between them.
func _gaps(figure: Node2D) -> int:
	var torso := figure.get_node("Shape/Hips/Torso/Art") as Sprite2D
	var found := 0
	for pivot: Node2D in _pivots(figure.get_node("Shape")):
		var partner := _painted_parent(pivot)
		if partner == null and pivot.name != &"Torso":
			partner = torso
		if partner == null:
			continue
		var arts: Array[Sprite2D] = [pivot.get_node("Art") as Sprite2D, partner]
		var from_figure: Array[Transform2D] = []
		for art: Sprite2D in arts:
			from_figure.append(art.global_transform.affine_inverse() * figure.global_transform)
		var centre := _at(figure, pivot)
		var cells := int(NEAR_JOINT * 2.0 / CELL)
		var painted := PackedByteArray()
		painted.resize(cells * cells)
		for j: int in cells:
			for i: int in cells:
				var at := centre + Vector2(i + 0.5, j + 0.5) * CELL - Vector2.ONE * NEAR_JOINT
				var clear := 1.0
				for k: int in arts.size():
					clear *= 1.0 - _alpha(arts[k], from_figure[k] * at - arts[k].offset)
				painted[j * cells + i] = 1 if 1.0 - clear >= SOLID else 0
		var here := _enclosed(painted, cells)
		here = here if here >= LEAST_GAP else 0
		if here > 0:
			print("    %d cells at %s" % [here, pivot.name])
		found += here
	return found


## The painted piece [param pivot] hangs from, if any.
func _painted_parent(pivot: Node2D) -> Sprite2D:
	var above := pivot.get_parent()
	while above is Node2D:
		if above.has_node("Art"):
			return above.get_node("Art") as Sprite2D
		above = above.get_parent()
	return null


## The pivots where two painted pieces meet: every node with a painted child piece.
func _pivots(node: Node) -> Array[Node2D]:
	var found: Array[Node2D] = []
	for child: Node in node.get_children():
		if child is Node2D and not child is Sprite2D and child.has_node("Art"):
			found.append(child as Node2D)
		found.append_array(_pivots(child))
	return found


func _alpha(art: Sprite2D, pixel: Vector2) -> float:
	var image := _image(art.texture)
	var x := int(floorf(pixel.x))
	var y := int(floorf(pixel.y))
	if x < 0 or y < 0 or x >= image.get_width() or y >= image.get_height():
		return 0.0
	return image.get_pixel(x, y).a


## The unpainted cells of a square that cannot reach its edge through other unpainted cells.
func _enclosed(painted: PackedByteArray, cells: int) -> int:
	var reached := PackedByteArray()
	reached.resize(cells * cells)
	var queue: Array[int] = []
	for i: int in cells * cells:
		var x := i % cells
		var y := floori(i / float(cells))
		var edge := x == 0 or y == 0 or x == cells - 1 or y == cells - 1
		if edge and painted[i] == 0:
			reached[i] = 1
			queue.append(i)
	while not queue.is_empty():
		var i: int = queue.pop_back()
		var x := i % cells
		var y := floori(i / float(cells))
		for next: Vector2i in [Vector2i(x + 1, y), Vector2i(x - 1, y), Vector2i(x, y + 1),
				Vector2i(x, y - 1)]:
			if next.x < 0 or next.y < 0 or next.x >= cells or next.y >= cells:
				continue
			var n := next.y * cells + next.x
			if painted[n] == 0 and reached[n] == 0:
				reached[n] = 1
				queue.append(n)
	var count := 0
	for i: int in cells * cells:
		count += 1 if painted[i] == 0 and reached[i] == 0 else 0
	return count


func _image(texture: Texture2D) -> Image:
	if not _images.has(texture):
		_images[texture] = texture.get_image()
	return _images[texture]


## The left and right end of [param texture]'s lowest painted row, in its own pixels.
func _sole(texture: Texture2D) -> Array[Vector2]:
	if _soles.has(texture):
		return _soles[texture]
	var image := _image(texture)
	var lowest := 0
	for y: int in image.get_height():
		for x: int in image.get_width():
			if image.get_pixel(x, y).a > 0.5:
				lowest = y
				break
	var left := INF
	var right := -INF
	for x: int in image.get_width():
		if image.get_pixel(x, lowest).a > 0.5:
			left = minf(left, x)
			right = maxf(right, x + 1.0)
	var ends: Array[Vector2] = [Vector2(left, lowest + 1.0), Vector2(right, lowest + 1.0)]
	_soles[texture] = ends
	return ends
