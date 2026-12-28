extends "res://tools/checks/beast_check.gd"
## The painted beast's feet: a planted sole keeps still against the ground in a steady walk under a
## grunt and a steady run under a hero, either way and on a slant. Moving only up or down the lane,
## it steps in place at that speed, its planted feet still. Held at the edge of the view, it stands
## rather than striding in place. Also what they follow, the beast's movement itself: the tuned
## speeds.
## Usage:
## `godot --path godot --fixed-fps 60 --disable-vsync -s res://tools/checks/beast_motion.gd`.

## How long each gait's planted part is, as a share of its cycle (as the clips were built); the far
## foot is half a cycle on. The very ends of a stance blend with the swing.
const STANCES := {WALK: 0.6, RUN: 0.38, MARCH: 0.6}
const STANCE_EDGE := 0.02
const MOST_DRIFT := 2.0
## Steps for a gait to blend in before its feet are followed.
const BLENDED := 15


func _run() -> void:
	var speeds: Dictionary = JSON.parse_string(_original)["beast"]
	await _grunt_walk(speeds["grunt_speeds"]["horizontal_speed"])
	await _hero_run(speeds["hero_speeds"])


func _grunt_walk(tuned: float) -> void:
	var beast := await _ridden_in()
	if beast == null:
		return
	# Far away along the lane, so the rider rides straight at the hero.
	_hero().position = Vector2(beast.position.x - 700.0, beast.position.y)
	var seen := await _follow(beast, Vector2(tuned, 0.0), WALK, 60 * 4, true)
	_check(seen["steps"] > 60 and seen["plants"] >= 6 and seen["drift"] <= MOST_DRIFT,
			"under a grunt, at %.0f px/s, a planted sole drifts %.2f px at most " % [
			tuned, seen["drift"]] + "(%d steps, %d plants)" % [seen["steps"], seen["plants"]])


func _hero_run(speeds: Dictionary) -> void:
	var beast := await _spare_beast()
	if beast == null:
		return
	_check(await _mount(beast), "the hero climbs on")
	var along := Vector2(speeds["horizontal_speed"], 0.0)
	# Short runs, so the beast never reaches the edge of the view.
	for way: String in ["p1_right", "p1_left"]:
		Input.action_press(way)
		var seen := await _follow(beast, along, RUN, 70, false)
		Input.action_release(way)
		_check(seen["steps"] > 40 and seen["plants"] >= 4 and seen["drift"] <= MOST_DRIFT,
				"under the hero, %s at %.0f px/s, a planted sole drifts %.2f px at most " % [
				way.substr(3), along.x, seen["drift"]]
				+ "(%d steps, %d plants)" % [seen["steps"], seen["plants"]])
		await _steps(20)
	var depth := Vector2(0.0, speeds["vertical_speed"])
	var config := beast.get_node("Body/EnemyAnimator").get("config") as EnemyVisualConfig
	var lane: Dictionary = JSON.parse_string(_original)["lane"]
	for way: String in ["p1_up", "p1_down"]:
		_place(beast, lane, way)
		await _steps(2)
		Input.action_press(way)
		var seen := await _follow(beast, depth, MARCH, 60, false)
		Input.action_release(way)
		var due := depth.y / config.walk_reference_speed
		_check(seen["steps"] > 20 and seen["plants"] >= 2 and seen["drift"] <= MOST_DRIFT
				and absf(seen["rate"] - due) < 0.01,
				"%s the lane only, at %.0f px/s, it steps in place at %.3f of the walk's rate "
				% [way.substr(3), depth.y, seen["rate"]] + "(%.3f due), " % due
				+ "a planted sole drifting %.2f px at most (%d plants)"
				% [seen["drift"], seen["plants"]])
		await _steps(20)
	for ways: Array in [["p1_right", "p1_up"], ["p1_left", "p1_down"]]:
		_place(beast, lane, ways[1])
		await _steps(2)
		for way: String in ways:
			Input.action_press(way)
		# On a slant the speeds are the hero's own; measured, not assumed.
		await _steps(5)
		var was := beast.global_position
		await _steps(5)
		var slant := ((beast.global_position - was) * Engine.physics_ticks_per_second / 5.0).abs()
		print("  %s and %s at once: %.1f px/s along the lane, %.1f up or down"
				% [ways[0].substr(3), ways[1].substr(3), slant.x, slant.y])
		var seen := await _follow(beast, slant, RUN, 45, false)
		for way: String in ways:
			Input.action_release(way)
		_check(seen["steps"] > 20 and seen["plants"] >= 2 and seen["drift"] <= MOST_DRIFT,
				"%s and %s at once, a planted sole drifts %.2f px at most (%d steps, %d plants)"
				% [ways[0].substr(3), ways[1].substr(3), seen["drift"], seen["steps"],
				seen["plants"]])
		await _steps(20)
	await _at_the_edge(beast)


## Rides the beast right until the view stops it, and keeps pushing: it must stand, not stride. The
## stage's grunts are kept well behind it, so none knocks the hero off on the way.
func _at_the_edge(beast: Beast) -> void:
	Input.action_press("p1_right")
	var held := 0
	var was := beast.global_position.x
	for i: int in 60 * 8:
		for enemy: Enemy in _enemies():
			if absf(enemy.position.x - beast.position.x) < 500.0:
				enemy.position.x = beast.position.x - 600.0
		await _step()
		held = held + 1 if absf(beast.global_position.x - was) < 0.01 else 0
		was = beast.global_position.x
		if held >= 30:
			break
	var clip := _beast_clip(beast)
	Input.action_release("p1_right")
	_check(held >= 30 and clip == STAND and _hero().is_mounted(),
			"pushed against the edge of the view it stands (%s after %d still steps)"
			% [clip, held])


## Puts the ridden beast in the middle of the view, at the side of the lane away from [param way],
## so a short ride never reaches an edge.
func _place(beast: Beast, lane: Dictionary, way: String) -> void:
	var middle := _hero().get_viewport().get_camera_2d().get_screen_center_position().x
	var y: float = lane["top"] + 10.0 if way in ["p1_down"] else lane["bottom"] - 10.0
	beast.position = Vector2(middle, y)
	_hero().position = beast.position


## Follows [param beast]'s planted soles while it really moves at [param speed] (either way)
## showing [param clip], for up to [param limit] steps; the hero is kept out of the rider's reach
## when [param keep_away]. Gives the steps followed, the worst drift, the plants and the rate the
## clip ran at.
func _follow(beast: Beast, speed: Vector2, clip: StringName, limit: int,
		keep_away: bool) -> Dictionary:
	var planted := {}
	var worst := 0.0
	var plants := 0
	var followed := 0
	var moving := 0
	var ran := 0.0
	var was := beast.global_position
	var shown_at := _beast_player(beast).current_animation_position
	for i: int in limit:
		if keep_away and absf(_hero().position.x - beast.position.x) < 400.0:
			_hero().position.x = beast.position.x + 700.0 * beast.facing_x()
		await _step()
		var moved := (beast.global_position - was) * Engine.physics_ticks_per_second
		was = beast.global_position
		var player := _beast_player(beast)
		var advanced := fposmod(player.current_animation_position - shown_at,
				player.current_animation_length)
		shown_at = player.current_animation_position
		var steady := absf(absf(moved.x) - speed.x) < 1.0 and absf(absf(moved.y) - speed.y) < 1.0
		if not steady or _beast_clip(beast) != clip:
			planted.clear()
			moving = 0
			continue
		moving += 1
		if moving < BLENDED:
			continue
		followed += 1
		ran += advanced
		var ground := beast.global_position.y
		var share := player.current_animation_position / player.current_animation_length
		var ends := _sole_ends(beast)
		for side: String in ends:
			var own := fposmod(share + (0.5 if side == "far" else 0.0), 1.0)
			var stance: float = STANCES[clip]
			var down := own >= STANCE_EDGE and own <= stance - STANCE_EDGE
			for e: int in ends[side].size():
				var key := "%s %d" % [side, e]
				if not down:
					planted.erase(key)
					continue
				# The ground line is the beast's depth, so up or down the lane a planted sole is
				# followed against it: what is left is its slide along the ground.
				var on: Vector2 = ends[side][e] - Vector2(0.0, ground)
				if not planted.has(key):
					planted[key] = on
					plants += 1
				worst = maxf(worst, on.distance_to(planted[key]))
	# Seconds of clip per second of play: 1 at the gait's reference speed.
	var rate := ran * Engine.physics_ticks_per_second / maxf(followed, 1.0)
	return {"steps": followed, "drift": worst, "plants": plants, "rate": rate}
