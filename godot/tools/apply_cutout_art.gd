extends SceneTree
## Places a character's painted cutout pieces into its rig scene (M9a), from a rig map and the
## art folder's [code]pivots.txt[/code], so the same job repeats for every character.
##
## Run headless, after the art is imported:
## [codeblock]
## godot --headless --path godot --import
## godot --headless --path godot -s res://tools/apply_cutout_art.gd -- res://tools/rigs/hero.json
## [/codeblock]
## For each piece it puts the painting on an [code]Art[/code] sprite under the piece's pivot, turned
## so its painted bone lies along the rig's bone and scaled so the whole figure is the rig's
## authored height; it turns pivots that were silhouette polygons into plain [Node2D]s, removes the
## silhouette's decorative pieces, places every joint where the painting has it, shifts the hip
## height keys of every clip to the painted leg length, sets the draw order and adds
## [code]HeroLook[/code]. Pivots the silhouette rig lacks (such as knees) are created where the map
## says so, held straight in every clip, and posed per clip by the map's [code]clip_keys[/code].
## Each piece's material holds its mask and is saved inside the scene, so every instance shares it.
## It prints each change and saves nothing if anything is wrong. The rig map and pivots formats are in
## [code]specs/014-m9a-the-painted-hero/contracts/art-files.md[/code].
##
## A painted enemy's map (M9b, [code]specs/015-m9b-the-grunt/contracts/enemy-rig.md[/code]) also says
## which animator and look the scene uses, that its pieces have no masks and share one material, that
## its clips are in a file of their own and not to be touched, which plain pivots to create, and which
## leg it stands on. Such a map can be run again safely; one with [code]hip_reference[/code] cannot,
## because every run shifts the clips' hip keys.
## Not part of the game: the release export leaves [code]tools/[/code] out.

## The shader every painted piece is drawn with.
const PIECE_SHADER := "res://world/painted_piece.gdshader"
## The material shared by every piece that has no mask.
const SHARED_MATERIAL := "res://world/painted_piece.tres"
## The script that sets the look on every piece, unless the rig map names another.
const LOOK_SCRIPT := "res://world/hero_look.gd"
## The node, under the scene's root, that holds the shape and the animator.
const BODY := ^"Body"
## The animator, under the body, unless the rig map names another.
const ANIMATOR := "HeroAnimator"
## Names of the sprite holding each piece's painting, and of the look node unless the map names
## another.
const ART_NAME := "Art"
const LOOK_NAME := "HeroLook"
## Where the rig map says the clips are: in the scene, adjusted to the painting, or in a file of their
## own, never touched.
const CLIPS_IN_SCENE := "scene"
const CLIPS_EXTERNAL := "external"
## The pivot moved so the figure stands on the ground line.
const HIPS := "Shape/Hips"

var _errors: Array[String] = []
## The animator's name in this rig map.
var _animator_name := ANIMATOR


func _initialize() -> void:
	var args := OS.get_cmdline_user_args()
	if args.size() != 1:
		_fail("usage: -s res://tools/apply_cutout_art.gd -- <rig map .json>")
	else:
		_apply(args[0])
	if not _errors.is_empty():
		for message: String in _errors:
			printerr("apply_cutout_art: ", message)
		printerr("apply_cutout_art: nothing saved")
		quit(1)
		return
	quit(0)


func _apply(map_path: String) -> void:
	var map := _read_json(map_path)
	if map.is_empty():
		return
	var art_dir: String = map["art"]
	var prefix: String = map["prefix"]
	var pieces: Dictionary = map["pieces"]
	_animator_name = map.get("animator", ANIMATOR)
	_check_options(map, pieces)
	if not _errors.is_empty():
		return
	var figure := _read_pivots(art_dir.path_join("pivots.txt"), pieces)
	if not _errors.is_empty():
		return
	var scale := float(map["authored_height"]) / float(figure["figure_height"])
	print("scale: art pixel -> rig unit = %.4f" % scale)

	var packed := load(map["scene"]) as PackedScene
	if packed == null:
		_fail("cannot load the scene %s" % map["scene"])
		return
	var scene_root := packed.instantiate()
	var body := scene_root.get_node_or_null(BODY)
	if body == null:
		_fail("the scene has no Body")
		return
	if map.get("clips", CLIPS_IN_SCENE) == CLIPS_IN_SCENE \
			and not body.get_node_or_null(_animator_name) is AnimationPlayer:
		_fail("animator: no AnimationPlayer named %s under Body" % _animator_name)
		return

	for path: String in map.get("nodes", []):
		if body.get_node_or_null(path) == null and _create_pivot(body, path, scene_root) == null:
			_fail("nodes: cannot create %s: no parent" % path)

	# The rig as authored, before anything moves: each pivot's position.
	var authored := {}
	for piece: String in pieces:
		var path: String = pieces[piece]["pivot"]
		var node := body.get_node_or_null(path) as Node2D
		if node == null and pieces[piece].get("create", false):
			node = _create_pivot(body, path, scene_root)
		if node == null:
			_fail("piece %s: no pivot node %s" % [piece, path])
			continue
		authored[piece] = node.position
	if not _errors.is_empty():
		return

	for path: String in map.get("remove", []):
		var gone := body.get_node_or_null(path)
		if gone != null:
			gone.get_parent().remove_child(gone)
			gone.free()
			print("removed %s" % path)

	var pivots := {}
	for piece: String in pieces:
		pivots[piece] = _plain_pivot(body.get_node(pieces[piece]["pivot"]), scene_root)

	# Each piece's painted bone and the turn that lays it along the rig's bone.
	var turn := {}
	var length := {}
	for piece: String in pieces:
		var record: Dictionary = figure["pieces"][piece]
		var bone: Vector2 = record["end"] - record["pivot"]
		var rest := _vector(pieces[piece]["rest_direction"])
		turn[piece] = rest.angle() - bone.angle()
		length[piece] = bone.length() * scale
		_place_art(pivots[piece] as Node2D, piece, record, turn[piece], scale, art_dir, prefix,
				map.get("masks", true), scene_root)

	# Joints where the painting has them, parents before children; copies keep their authored
	# offset from the piece they copy, or the rig map's copy_offset where the painting's body is
	# narrower than the silhouette's.
	var placed := {}
	var remaining: Array = pieces.keys()
	while not remaining.is_empty():
		var progress := false
		for piece: String in remaining.duplicate():
			var entry: Dictionary = pieces[piece]
			var anchor: Variant = entry.get("parent")
			var original: Variant = entry.get("copy_of")
			if anchor != null and not placed.has(anchor):
				continue
			if original != null and not placed.has(original):
				continue
			var node := pivots[piece] as Node2D
			if original != null:
				var apart: Vector2 = authored[piece] - authored[original]
				if entry.has("copy_offset"):
					apart = _vector(entry["copy_offset"])
				node.position = (pivots[original] as Node2D).position + apart
			elif anchor != null:
				var base := Vector2.ZERO
				var anchor_node := pivots[anchor] as Node2D
				if anchor_node != node.get_parent():
					base = anchor_node.position
				var offset: Vector2 = _figure_pivot(figure, piece) - _figure_pivot(figure, anchor)
				node.position = base + offset.rotated(turn[anchor]) * scale
			if node.position != authored[piece]:
				print("joint %s: %s -> %s" % [piece, authored[piece], node.position])
			placed[piece] = true
			remaining.erase(piece)
			progress = true
		if not progress:
			_fail("the rig map's parents or copies form a loop: %s" % [remaining])
			return

	if map.has("stand_on"):
		_stand(map["stand_on"], body, pivots, length)
	if map.get("clips", CLIPS_IN_SCENE) == CLIPS_IN_SCENE:
		_shift_hips(map, pieces, body, pivots, authored, length)
		_hold_created(pieces, body)
		_set_clip_keys(map.get("clip_keys", {}), body)
	_order(map.get("draw_order", {}), body)
	_add_look(body, scene_root, map.get("look_name", LOOK_NAME), map.get("look_script", LOOK_SCRIPT))
	if not _errors.is_empty():
		return

	var out := PackedScene.new()
	var packed_ok := out.pack(scene_root)
	if packed_ok != OK:
		_fail("cannot pack the scene (error %d)" % packed_ok)
		return
	var saved := ResourceSaver.save(out, map["scene"])
	if saved != OK:
		_fail("cannot save %s (error %d)" % [map["scene"], saved])
		return
	print("saved %s (%d pieces)" % [map["scene"], pieces.size()])
	scene_root.free()


## Checks the rig map's optional keys against each other and the pieces, naming what is wrong.
func _check_options(map: Dictionary, pieces: Dictionary) -> void:
	var clips: Variant = map.get("clips", CLIPS_IN_SCENE)
	if not clips in [CLIPS_IN_SCENE, CLIPS_EXTERNAL]:
		_fail("clips: must be \"%s\" or \"%s\", not %s" % [CLIPS_IN_SCENE, CLIPS_EXTERNAL, clips])
	if clips == CLIPS_EXTERNAL:
		for key: String in ["clip_keys", "hip_reference"]:
			if map.has(key):
				_fail("%s: changes clips, but this map's clips are external" % key)
	if not map.get("masks", true) is bool:
		_fail("masks: must be true or false")
	if map.has("stand_on"):
		var chain: Variant = map["stand_on"]
		if not chain is Array or (chain as Array).is_empty():
			_fail("stand_on: must list leg pieces from hip to sole")
		else:
			for piece: Variant in chain:
				if not pieces.has(piece):
					_fail("stand_on: unknown piece %s" % piece)
	var look: String = map.get("look_script", LOOK_SCRIPT)
	if not ResourceLoader.exists(look):
		_fail("look_script: no %s" % look)


## Reads a JSON object from [param path]; empty (and an error) if it is not one.
func _read_json(path: String) -> Dictionary:
	var text := FileAccess.get_file_as_string(path)
	var data: Variant = JSON.parse_string(text)
	if not data is Dictionary:
		_fail("%s is not a JSON object" % path)
		return {}
	return data


## Reads [code]pivots.txt[/code]: [code]figure_height[/code] and one record per piece. Every piece
## of the rig map must have exactly one record, and no other piece may appear.
func _read_pivots(path: String, pieces: Dictionary) -> Dictionary:
	var figure := {"figure_height": 0.0, "pieces": {}}
	if not FileAccess.file_exists(path):
		_fail("no %s" % path)
		return figure
	var records: Dictionary = figure["pieces"]
	for raw: String in FileAccess.get_file_as_string(path).split("\n"):
		var line := raw.split("#")[0].strip_edges()
		if line.is_empty():
			continue
		var fields := line.split(" ", false)
		if fields[0] == "figure_height" and fields.size() == 2:
			figure["figure_height"] = fields[1].to_float()
			continue
		if fields.size() != 7:
			_fail("pivots.txt: cannot read \"%s\"" % line)
			continue
		var piece := fields[0]
		if not pieces.has(piece):
			_fail("pivots.txt: unknown piece %s" % piece)
			continue
		if records.has(piece):
			_fail("pivots.txt: piece %s twice" % piece)
			continue
		records[piece] = {
			"pivot": Vector2(fields[1].to_float(), fields[2].to_float()),
			"end": Vector2(fields[3].to_float(), fields[4].to_float()),
			"origin": Vector2(fields[5].to_float(), fields[6].to_float()),
		}
	for piece: String in pieces:
		if not records.has(piece):
			_fail("pivots.txt: missing piece %s" % piece)
	if float(figure["figure_height"]) <= 0.0:
		_fail("pivots.txt: figure_height missing or not above 0")
	return figure


## A piece's joint in the whole figure's pixels.
func _figure_pivot(figure: Dictionary, piece: String) -> Vector2:
	var record: Dictionary = figure["pieces"][piece]
	return record["origin"] + record["pivot"]


## Turns a pivot that is a silhouette polygon into a plain [Node2D] with the same name, transform
## and children, so the clips' tracks still find it; returns the pivot.
func _plain_pivot(node: Node, scene_root: Node) -> Node2D:
	if not node is Polygon2D:
		return node as Node2D
	var plain := Node2D.new()
	plain.name = node.name
	plain.transform = (node as Node2D).transform
	node.replace_by(plain, true)
	plain.owner = scene_root
	node.free()
	print("pivot %s: Polygon2D -> Node2D" % plain.name)
	return plain


## Puts [param piece]'s painting on its pivot's [code]Art[/code] sprite: with its own material
## holding its mask if [param masked], else with the material shared by every unmasked piece.
func _place_art(pivot: Node2D, piece: String, record: Dictionary, angle: float, scale: float,
		art_dir: String, prefix: String, masked: bool, scene_root: Node) -> void:
	var file := art_dir.path_join("%s_%s.png" % [prefix, piece])
	var mask_file := art_dir.path_join("%s_%s_mask.png" % [prefix, piece])
	var texture := load(file) as Texture2D
	var mask := (load(mask_file) if masked else null) as Texture2D
	if texture == null or (masked and mask == null):
		_fail("piece %s: cannot load %s%s (imported?)"
				% [piece, file, " or " + mask_file if masked else ""])
		return
	var art := pivot.get_node_or_null(ART_NAME) as Sprite2D
	if art == null:
		art = Sprite2D.new()
		art.name = ART_NAME
		pivot.add_child(art)
		art.owner = scene_root
	art.texture = texture
	art.centered = false
	art.offset = -(record["pivot"] as Vector2)
	art.rotation = angle
	art.scale = Vector2(scale, scale)
	art.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR
	if masked:
		_mask_material(art).set_shader_parameter(&"mask", mask)
	else:
		art.material = load(SHARED_MATERIAL) as ShaderMaterial
	print("art %s: %s, turned %.1f deg" % [piece, file.get_file(), rad_to_deg(angle)])


## [param art]'s own piece material, made if it has none.
func _mask_material(art: Sprite2D) -> ShaderMaterial:
	var material := art.material as ShaderMaterial
	if material == null:
		material = ShaderMaterial.new()
		material.shader = load(PIECE_SHADER) as Shader
		material.resource_local_to_scene = false
		art.material = material
	return material


## Sets the hips' height so the figure, its legs straight, stands with its sole on the body's feet
## line (0): [param chain] is the leg's pieces from hip to sole. An absolute height, so running the
## tool again changes nothing.
func _stand(chain: Array, body: Node, pivots: Dictionary, length: Dictionary) -> void:
	var leg := float(length[chain[-1]])
	for piece: String in chain:
		leg += (pivots[piece] as Node2D).position.y
	var hips := body.get_node(HIPS) as Node2D
	hips.position.y = -leg
	print("hips: %.2f above the ground" % leg)


## Moves every hip height key by the change in leg length, so the feet stay on the ground. The
## map's [code]hip_reference[/code] is the leg's piece, or its chain of pieces from hip to sole
## (thigh, shin): the silhouette's foot is the first piece's joint plus its rest length, the
## painting's is the chain's joints, straight, plus the last piece's painted bone.
func _shift_hips(map: Dictionary, pieces: Dictionary, body: Node, pivots: Dictionary,
		authored: Dictionary, length: Dictionary) -> void:
	var reference: Variant = map.get("hip_reference", "")
	var chain: Array = reference if reference is Array else ([reference] if reference != "" else [])
	if chain.is_empty():
		return
	var leg: String = chain[0]
	var old_foot: float = (authored[leg] as Vector2).y + float(pieces[leg]["rest_length"])
	var new_foot: float = float(length[chain[-1]])
	for piece: String in chain:
		new_foot += (pivots[piece] as Node2D).position.y
	var delta := new_foot - old_foot
	if is_zero_approx(delta):
		return
	var track_path := NodePath(map["hip_key_track"])
	var hips := body.get_node(NodePath(String(track_path.get_concatenated_names()))) as Node2D
	hips.position.y -= delta
	var animator := body.get_node(_animator_name) as AnimationPlayer
	var shifted := 0
	for clip: Animation in _clips(animator):
		var track := clip.find_track(track_path, Animation.TYPE_VALUE)
		if track < 0:
			continue
		for key: int in clip.track_get_key_count(track):
			var value: Vector2 = clip.track_get_key_value(track, key)
			clip.track_set_key_value(track, key, value - Vector2(0.0, delta))
			shifted += 1
	print("hips: lowered by %.2f (painted leg); %d keys shifted" % [-delta, shifted])


## Creates the plain pivot at [param path] under the body, at its parent's origin; the joint is
## placed later like any other.
func _create_pivot(body: Node, path: String, scene_root: Node) -> Node2D:
	var parent := body.get_node_or_null(path.get_base_dir())
	if parent == null:
		return null
	var pivot := Node2D.new()
	pivot.name = path.get_file()
	parent.add_child(pivot)
	pivot.owner = scene_root
	print("pivot %s: created" % path)
	return pivot


## Gives every created pivot a straight rotation key in each clip that has no track for it, so a
## pose one clip sets never carries into the next.
func _hold_created(pieces: Dictionary, body: Node) -> void:
	var animator := body.get_node(_animator_name) as AnimationPlayer
	for piece: String in pieces:
		if not pieces[piece].get("create", false):
			continue
		var track_path := NodePath("%s:rotation" % pieces[piece]["pivot"])
		var held := 0
		for clip: Animation in _clips(animator):
			if clip.find_track(track_path, Animation.TYPE_VALUE) >= 0:
				continue
			var track := clip.add_track(Animation.TYPE_VALUE)
			clip.track_set_path(track, track_path)
			clip.track_insert_key(track, 0.0, 0.0)
			held += 1
		print("held %s straight in %d clips" % [track_path, held])


## Sets every key of each listed track in each listed clip to the map's value (a number, or a
## pair for a vector); a missing track gets one key.
func _set_clip_keys(clip_keys: Dictionary, body: Node) -> void:
	var animator := body.get_node(_animator_name) as AnimationPlayer
	for clip_name: String in clip_keys:
		if not animator.has_animation(clip_name):
			_fail("clip_keys: no clip %s" % clip_name)
			continue
		var clip := animator.get_animation(clip_name)
		for track_name: String in clip_keys[clip_name]:
			var raw: Variant = clip_keys[clip_name][track_name]
			var value: Variant = raw
			if raw is Array:
				value = _vector(raw)
			else:
				value = float(raw)
			var track_path := NodePath(track_name)
			var track := clip.find_track(track_path, Animation.TYPE_VALUE)
			if track < 0:
				track = clip.add_track(Animation.TYPE_VALUE)
				clip.track_set_path(track, track_path)
				clip.track_insert_key(track, 0.0, value)
			for key: int in clip.track_get_key_count(track):
				clip.track_set_key_value(track, key, value)
			print("clip %s: %s = %s" % [clip_name, track_name, value])


## Every clip of [param animator], in every library.
func _clips(animator: AnimationPlayer) -> Array[Animation]:
	var found: Array[Animation] = []
	for library_name: StringName in animator.get_animation_library_list():
		var library := animator.get_animation_library(library_name)
		for clip_name: StringName in library.get_animation_list():
			found.append(library.get_animation(clip_name))
	return found


## Puts the listed children first, in the listed order, under each listed node.
func _order(order: Dictionary, body: Node) -> void:
	for parent_path: String in order:
		var parent := body.get_node_or_null(parent_path)
		if parent == null:
			_fail("draw order: no node %s" % parent_path)
			continue
		var index := 0
		for child_name: String in order[parent_path]:
			var child := parent.get_node_or_null(child_name)
			if child == null:
				_fail("draw order: no %s under %s" % [child_name, parent_path])
				continue
			parent.move_child(child, index)
			index += 1


## Adds the look node under the body if it is not there.
func _add_look(body: Node, scene_root: Node, look_name: String, look_script: String) -> void:
	if body.get_node_or_null(look_name) != null:
		return
	var look := Node.new()
	look.name = look_name
	look.set_script(load(look_script))
	body.add_child(look)
	look.owner = scene_root
	print("added %s" % look_name)


func _vector(pair: Array) -> Vector2:
	return Vector2(float(pair[0]), float(pair[1]))


func _fail(message: String) -> void:
	_errors.append(message)
