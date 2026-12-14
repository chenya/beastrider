extends "res://tools/checks/grunt_check.gd"
## A crowded wave to look at: six grunts around a hero who stands and takes it, for a recording in
## which the one winding up must be easy to pick out. Counts the wind-ups it showed.
## Usage: `godot --path godot --write-movie <file>.avi -s res://tools/checks/grunt_crowd.gd`; with
## `-- out=<folder>` it saves a picture of the first few wind-ups instead.

const SECONDS := 12
const PICTURES := 4


func _run() -> void:
	var out := ""
	for arg: String in OS.get_cmdline_user_args():
		if arg.begins_with("out="):
			out = arg.substr(4).path_join("")
	await _fresh(Vector2(640.0, 560.0))
	for i: int in 6:
		_grunt(Vector2(-60.0 - 60.0 * i if i % 2 == 0 else 1340.0 + 60.0 * i, 500.0 + 25.0 * i))
	var wind_ups := 0
	var winding := {}
	for i: int in 60 * SECONDS:
		await _step()
		for enemy: Enemy in _enemies():
			var id := enemy.get_instance_id()
			var now := enemy.state() == WIND_UP
			if now and int(winding.get(id, 0)) == 0:
				wind_ups += 1
			if out != "" and now and _glow(enemy) >= 1.0 and wind_ups <= PICTURES \
					and int(winding.get(id, 0)) == 12:
				await RenderingServer.frame_post_draw
				root.get_texture().get_image().save_png(out + "crowd_%d.png" % wind_ups)
			winding[id] = int(winding.get(id, 0)) + 1 if now else 0
	_check(wind_ups >= 5, "%d wind-ups in %d s" % [wind_ups, SECONDS])
