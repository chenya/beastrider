extends "res://tools/checks/beast_check.gd"
## The painted beast for a recording: riderless, then a grunt riding it and sweeping at the hero
## from each side, its tail glowing in each wind-up, then the hero riding it every way and sweeping
## facing each way, with no glow. With [code]out=[/code] it also saves a picture of every clip it
## shows at its widest, for each rider and facing: [code]<rider>_<clip>_<facing>.png[/code]. The
## widest poses of the beast alone, larger, come from [code]beast_clips.gd[/code]. Nothing is
## checked; look at the result. Changes the tuning file and puts it back.
## Usage: `godot --path godot --write-movie <file>.avi --fixed-fps 30 --disable-vsync
## -s res://tools/checks/beast_record.gd -- out=<folder>`.

## The part of the screen saved around the beast's feet, and how much of it lies below them.
const CUT := Vector2(460.0, 320.0)
const BELOW_FEET := 60.0
## The grunt's sweeps from each side.
const GRUNT_SWEEPS := 2

var _out := ""
## The widest the beast was drawn so far, by picture name.
var _widest := {}


func _run() -> void:
	for arg: String in OS.get_cmdline_user_args():
		if arg.begins_with("out="):
			_out = ProjectSettings.globalize_path(arg.substr(4)).path_join("")
			DirAccess.make_dir_recursive_absolute(_out)
	await _grunt_rides()
	await _hero_rides()
	print("SHOTS %d" % _widest.size())


## A grunt rides in and sweeps at the hero, first on one side of it, then on the other.
func _grunt_rides() -> void:
	var beast := await _ridden_in()
	if beast == null:
		return
	for side: float in [1.0, -1.0]:
		var sweeps := 0
		var was_phase: int = Sweep.NONE
		for i: int in 60 * 12:
			if sweeps >= GRUNT_SWEEPS or not is_instance_valid(beast):
				break
			if beast.sweep_phase() == Sweep.NONE and i % 90 == 0:
				_hero().position = beast.position + Vector2(side * 90.0, 2.0)
			await _step()
			await _keep("grunt", beast)
			if beast.sweep_phase() == Sweep.RECOVERY and was_phase != Sweep.RECOVERY:
				sweeps += 1
			was_phase = beast.sweep_phase()
		# Out of reach while the beast turns round.
		_hero().position = beast.position + Vector2(-side * 300.0, 0.0)
		await _look_for("grunt", beast, 45)
	_restore()


## A riderless beast stands idle; the hero climbs on, rides every way and sweeps facing each way.
func _hero_rides() -> void:
	var beast := await _spare_beast()
	if beast == null:
		return
	await _look_for("none", beast, 60)
	if not await _mount(beast):
		print("the hero did not climb on")
		return
	var lane: Dictionary = JSON.parse_string(_original)["lane"]
	var middle := _hero().get_viewport().get_camera_2d().get_screen_center_position().x
	beast.position = Vector2(middle, (lane["top"] + lane["bottom"]) / 2.0)
	_hero().position = beast.position
	await _steps(3)
	for ways: Array in [[], ["p1_right"], ["p1_attack"], [], ["p1_left"], ["p1_attack"], [],
			["p1_up"], ["p1_down"], ["p1_right", "p1_down"], []]:
		for way: String in ways:
			Input.action_press(way)
		for i: int in 40:
			await _step()
			await _keep("hero", beast)
			if i == 2:
				Input.action_release("p1_attack")
		for way: String in ways:
			Input.action_release(way)


## Steps [param count] times, keeping the widest pictures.
func _look_for(who: String, beast: Beast, count: int) -> void:
	for i: int in count:
		await _step()
		if not is_instance_valid(beast):
			return
		await _keep(who, beast)


## Saves the screen around [param beast] if it is drawn wider than before in this clip, for this
## rider and facing.
func _keep(who: String, beast: Beast) -> void:
	if _out == "" or not is_instance_valid(beast):
		return
	var facing := "right" if beast.facing_x() > 0.0 else "left"
	var key := "%s_%s_%s" % [who, _beast_clip(beast), facing]
	var width := _drawn_width(beast)
	var feet := beast.get_global_transform_with_canvas().origin
	if width <= _widest.get(key, 0.0) or feet.x < CUT.x / 2.0 or feet.x > 1280.0 - CUT.x / 2.0:
		return
	_widest[key] = width
	await RenderingServer.frame_post_draw
	var image := root.get_texture().get_image()
	image.get_region(Rect2i(Rect2(feet - Vector2(CUT.x / 2.0, CUT.y - BELOW_FEET), CUT))) \
			.save_png(_out + key + ".png")


## How wide the beast's painted pieces span on the screen, in px.
func _drawn_width(beast: Beast) -> float:
	var left := INF
	var right := -INF
	for art: Sprite2D in _arts(beast.get_node("Body"), []):
		if not art.is_visible_in_tree() or art.texture == null:
			continue
		var size := art.texture.get_size()
		var corner := -size / 2.0 if art.centered else Vector2.ZERO
		var to_screen := art.get_global_transform_with_canvas()
		for point: Vector2 in [corner, corner + Vector2(size.x, 0.0), corner + size,
				corner + Vector2(0.0, size.y)]:
			var x := (to_screen * (point + art.offset)).x
			left = minf(left, x)
			right = maxf(right, x)
	return right - left


## Every painted piece under [param node], at any depth, added to [param found].
func _arts(node: Node, found: Array[Sprite2D]) -> Array[Sprite2D]:
	for child: Node in node.get_children():
		if child is Sprite2D and child.name == PaintedLook.ART_NAME:
			found.append(child as Sprite2D)
		_arts(child, found)
	return found
