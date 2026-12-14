extends SceneTree
## The painted hero's scene: no polygons under Shape; each pivot holds one Art sprite with a texture
## and a painted_piece material with its mask; the soles stay on the ground line in the standing
## clips, sampled through their length. Usage:
## `godot --headless --path godot -s res://tools/checks/hero_rig.gd`.

const PIVOTS := [
	"Shape/Hips/Torso", "Shape/Hips/LegFront", "Shape/Hips/LegBack",
	"Shape/Hips/LegFront/ShinFront", "Shape/Hips/LegBack/ShinBack", "Shape/Hips/Torso/Head",
	"Shape/Hips/Torso/ArmFront", "Shape/Hips/Torso/ArmFront/ForearmFront",
	"Shape/Hips/Torso/ArmFront/ForearmFront/Axe", "Shape/Hips/Torso/ArmBack",
	"Shape/Hips/Torso/ArmBack/ForearmBack",
]
const SHINS := {
	"Shape/Hips/LegFront/ShinFront": "shin_near", "Shape/Hips/LegBack/ShinBack": "shin_far",
}
const STANDING_CLIPS := [&"idle", &"walk"]
## How far the lower sole may sit from the ground line, in rig units.
const GROUND_TOLERANCE := 1.5

var _fails := 0


func _check(ok: bool, what: String) -> void:
	print(("PASS " if ok else "FAIL ") + what)
	if not ok:
		_fails += 1


func _initialize() -> void:
	var ends := _sole_ends()
	var scene := (load("res://world/hero.tscn") as PackedScene).instantiate()
	var body := scene.get_node("Body")
	var polygons := 0
	for child: Node in _all(body.get_node("Shape")):
		if child is Polygon2D:
			polygons += 1
	_check(polygons == 0, "no Polygon2D left under Shape (%d)" % polygons)
	var arts_ok := true
	for pivot: String in PIVOTS:
		var arts := 0
		var good := false
		for child: Node in body.get_node(pivot).get_children():
			if child.name == &"Art":
				arts += 1
				var art := child as Sprite2D
				var material := art.material as ShaderMaterial
				good = art.texture != null and material != null and material.shader != null \
						and material.shader.resource_path == "res://world/painted_piece.gdshader" \
						and material.get_shader_parameter(&"mask") != null
		if arts != 1 or not good:
			arts_ok = false
			print("  bad Art under %s (%d)" % [pivot, arts])
	_check(arts_ok, "each of the %d pivots has one Art with a texture, the shader and a mask"
			% PIVOTS.size())
	var animator := body.get_node("HeroAnimator") as AnimationPlayer
	var worst := 0.0
	var worst_at := ""
	for clip_name: StringName in STANDING_CLIPS:
		var clip := animator.get_animation(clip_name)
		for step: int in 25:
			var time := clip.length * step / 24.0
			_pose(clip, time, body)
			var painted := -INF
			for shin: String in SHINS:
				var art := body.get_node(shin + "/Art") as Sprite2D
				painted = maxf(painted, (_to_body(art, body) * (ends[SHINS[shin]] + art.offset)).y)
			if absf(painted) > worst:
				worst = absf(painted)
				worst_at = "%s t=%.2f (%.2f)" % [clip_name, time, painted]
	print("  worst distance from the ground %.2f units at %s" % [worst, worst_at])
	_check(worst <= GROUND_TOLERANCE, "the soles stay on the ground line standing and walking")
	scene.free()
	print("FAILURES: %d" % _fails)
	quit(1 if _fails > 0 else 0)


## Each shin's sole (its bone end) in the piece's own pixels, from pivots.txt.
func _sole_ends() -> Dictionary:
	var found := {}
	for line: String in FileAccess.get_file_as_string("res://art/hero/pivots.txt").split("\n"):
		var fields := line.split("#")[0].split(" ", false)
		if fields.size() == 7 and fields[0].begins_with("shin_"):
			found[fields[0]] = Vector2(float(fields[3]), float(fields[4]))
	return found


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


## The transform from [param node]'s space to [param body]'s, without the scene tree.
func _to_body(node: Node, body: Node) -> Transform2D:
	var xform := Transform2D.IDENTITY
	var at := node
	while at != body:
		xform = (at as Node2D).transform * xform
		at = at.get_parent()
	return xform


func _all(node: Node) -> Array[Node]:
	var found: Array[Node] = []
	for child: Node in node.get_children():
		found.append(child)
		found.append_array(_all(child))
	return found
