extends "res://tools/checks/brute_check.gd"
## A mixed wave to look at: two brutes and four grunts around a hero who stands and takes it, for a
## recording in which the one winding up must be easy to pick out. Counts the wind-ups it showed.
## Usage: `godot --path godot --write-movie <file>.avi -s res://tools/checks/brute_crowd.gd`; with
## `-- out=<folder>` it saves pictures instead: the first few wind-ups of brutes in the wave, and a
## brute in full wind-up at each edge of the screen, the hero as far into the corner as a hero can
## go.

const SECONDS := 60
const PICTURES := 3
## The grunts from the left and the right, then the brutes.
const GRUNTS_AT := [-60.0, 1340.0, -180.0, 1460.0]
const BRUTES_AT := [-120.0, 1400.0]

var _out := ""


func _run() -> void:
	for arg: String in OS.get_cmdline_user_args():
		if arg.begins_with("out="):
			_out = arg.substr(4).path_join("")
	await _wave()
	if _out != "":
		# The camera stays put for a hero this far right, as it does in a locked encounter.
		_tune({"stage.camera_lead": 1200})
		await _at_the_edge("left", 0.0)
		await _at_the_edge("right", 1280.0)


func _wave() -> void:
	await _fresh(Vector2(640.0, 560.0))
	for i: int in GRUNTS_AT.size():
		_grunt(Vector2(GRUNTS_AT[i], 500.0 + 35.0 * i))
	for i: int in BRUTES_AT.size():
		_brute(Vector2(BRUTES_AT[i], 530.0 + 60.0 * i))
	var wind_ups := {"brute": 0, "grunt": 0}
	var winding := {}
	for i: int in 60 * SECONDS:
		await _step()
		for enemy: Enemy in _enemies():
			var id := enemy.get_instance_id()
			var kind := str(enemy.kind).to_lower()
			var steps: int = winding.get(id, 0)
			if enemy.state() != WIND_UP:
				winding[id] = 0
				continue
			winding[id] = steps + 1
			if steps == 0:
				wind_ups[kind] += 1
				print("  %5.2f s: a %s winds up, x %.0f" % [i / 60.0, kind, enemy.position.x])
			if kind == "brute" and steps == 34 and wind_ups[kind] <= PICTURES:
				await _picture("crowd_%d" % wind_ups[kind])
	_check(wind_ups["brute"] >= 5 and wind_ups["grunt"] >= 5,
			"%d wind-ups by brutes and %d by grunts in %d s"
			% [wind_ups["brute"], wind_ups["grunt"], SECONDS])


## A brute attacking from between the hero and the edge at [param edge], as near to it as it goes.
func _at_the_edge(side: String, edge: float) -> void:
	await _fresh()
	var inward := 1.0 if edge == 0.0 else -1.0
	var brute := _brute(Vector2(edge - inward * 40.0, 560.0))
	var nearest := INF
	var scrolled := 0.0
	for i: int in 60 * 20:
		# The hero is pressed against the edge, so the brute has as little room there as can be.
		_hero().position = Vector2(edge + inward * 130.0, 560.0)
		await _step()
		if brute.state() == WIND_UP and brute.phase_progress() > 0.85:
			var gap := absf(brute.position.x - edge)
			if (brute.position.x - _hero().position.x) * inward < 0.0 and gap < nearest:
				nearest = gap
				scrolled = _stage().camera_x()
				await _picture("edge_" + side)
			await _until(brute, RECOVERY)
	_check(nearest < INF and scrolled < 1.0, "wound up %.0f px from the %s edge, the camera at %.1f"
			% [nearest, side, scrolled])


func _picture(picture: String) -> void:
	if _out == "":
		return
	await RenderingServer.frame_post_draw
	root.get_texture().get_image().save_png(_out + picture + ".png")
