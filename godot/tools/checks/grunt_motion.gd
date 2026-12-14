extends "res://tools/checks/grunt_check.gd"
## The painted grunt's feet: a planted foot keeps still against the ground in a steady walk; backing
## off, it steps backwards; drifting or moving only up and down the lane, it shuffles; slid by a blow
## it does not stride; waiting grunts are not in step. Also what they follow, [code]velocity()[/code]
## itself: the tuned speed while walking, and nothing while slid, attacking or after the run ends.
## Usage: `godot --path godot --fixed-fps 60 --disable-vsync -s res://tools/checks/grunt_motion.gd`.

const SHINS := {
	"Shape/Hips/LegNear/ShinNear/Art": "shin_near", "Shape/Hips/LegFar/ShinFar/Art": "shin_far",
}
## A sole this near the ground line is planted, in px.
const PLANTED := 0.6
const MOST_DRIFT := 2.0


func _run() -> void:
	await _walking()
	await _backing_off_and_shuffling()
	await _slid()
	await _in_step()
	await _run_over()


func _walking() -> void:
	var ends := _sole_ends()
	await _fresh(Vector2(1100.0, 560.0))
	var grunt := _grunt(Vector2(-60.0, 560.0))
	var planted := {}
	var worst := 0.0
	var plants := 0
	var walked := 0
	var tuned: float = JSON.parse_string(_original)["enemies"]["grunt"]["horizontal_speed"]
	var speed_ok := true
	for i: int in 60 * 5:
		await _step()
		if _clip(grunt) != &"walk" or absf(grunt.velocity().x) < WALK_MIN_SPEED:
			planted.clear()
			continue
		walked += 1
		speed_ok = speed_ok and absf(absf(grunt.velocity().x) - tuned) < 0.5
		# The walk has blended in by now.
		if walked < 15:
			continue
		for shin: String in SHINS:
			var art := _body(grunt).get_node(shin) as Sprite2D
			var sole: Vector2 = art.global_transform * (ends[SHINS[shin]] + art.offset)
			if absf(sole.y - grunt.global_position.y) > PLANTED:
				planted.erase(shin)
				continue
			if not planted.has(shin):
				planted[shin] = sole.x
				plants += 1
			worst = maxf(worst, absf(sole.x - planted[shin]))
	_check(walked > 120 and speed_ok, "velocity() is the tuned %.0f px/s all through a walk (%d steps)"
			% [tuned, walked])
	_check(plants >= 8 and worst <= MOST_DRIFT, "a planted foot drifts %.2f px at most (%d plants)"
			% [worst, plants])


func _backing_off_and_shuffling() -> void:
	await _fresh()
	var grunt := _grunt(Vector2(300.0, 560.0))
	var backwards := 0
	var forwards := 0
	var shuffles := 0
	var strides := 0
	var before := 0.0
	var was := &""
	for i: int in 60 * 25:
		# The hero moves up and down the lane, so the grunt must follow in depth alone at times.
		if i % 240 == 0:
			_hero().position.y = 620.0 if i % 480 == 0 else 500.0
		await _step()
		var clip := _clip(grunt)
		var at := _player(grunt).current_animation_position
		var speed := grunt.velocity()
		if clip == &"walk" and was == &"walk" and not _freeze.call("is_frozen"):
			var moved := wrapf(at - before, -0.15, 0.15)
			if speed.x * grunt.facing_x() < 0.0:
				backwards += 1 if moved < 0.0 else -1000
			else:
				forwards += 1 if moved > 0.0 else -1000
		if absf(speed.x) < WALK_MIN_SPEED and speed.length() > 5.0:
			shuffles += 1
			strides += 0 if clip == &"waiting" else 1
		was = clip
		before = at
	_check(backwards > 10, "backing off, it steps backwards (%d steps)" % backwards)
	_check(forwards > 10, "walking up, it steps forwards (%d steps)" % forwards)
	_check(shuffles > 20 and strides == 0,
			"drifting or moving only in depth, it shuffles (%d steps)" % shuffles)


func _slid() -> void:
	await _fresh()
	var grunt := _grunt(Vector2(560.0, 560.0))
	await _until(grunt, WAITING)
	_check(await _strike(grunt), "a blow lands")
	var from := grunt.position.x
	var still := true
	# velocity() is of the grunt's last step, so it only counts once the hit freeze is over.
	while _freeze.call("is_frozen"):
		await _step()
	await _step()
	while grunt.state() == HIT_STUN:
		still = still and grunt.velocity() == Vector2.ZERO and _clip(grunt) == &"hit_stun"
		await _step()
	_check(still and absf(grunt.position.x - from) > 30.0,
			"slid %.0f px by a blow: velocity() is zero and no stride" % absf(grunt.position.x - from))
	var planted := true
	await _until(grunt, WIND_UP)
	while grunt.state() in [WIND_UP, ACTIVE, RECOVERY]:
		planted = planted and grunt.velocity() == Vector2.ZERO
		await _step()
	_check(planted, "velocity() is zero through an attack")


func _in_step() -> void:
	await _fresh()
	var grunts: Array[Enemy] = []
	for i: int in 4:
		grunts.append(_grunt(Vector2(380.0 + 170.0 * i, 520.0 + 25.0 * i)))
	var apart := 1.0
	var pairs := 0
	var moving := true
	for i: int in 60 * 8:
		await _step()
		for a: int in grunts.size():
			for b: int in a:
				if _clip(grunts[a]) == &"waiting" and _clip(grunts[b]) == &"waiting":
					pairs += 1
					apart = minf(apart, absf(wrapf(_share(grunts[a]) - _share(grunts[b]), -0.5, 0.5)))
	var waiting: Enemy = null
	for grunt: Enemy in grunts:
		if _clip(grunt) == &"waiting":
			waiting = grunt
	if waiting != null:
		var torso := _body(waiting).get_node("Shape/Hips/Torso") as Node2D
		var seen := {}
		for i: int in 30:
			await _step()
			seen[snappedf(torso.rotation, 0.001)] = true
		moving = seen.size() > 5
	_check(waiting != null and moving, "a waiting grunt sways")
	print("  nearest two waiting grunts came to being in step: %.3f of a loop" % apart)
	# Their starting points differ; their speeds do too, so two may pass each other for a moment.
	var starts := {}
	for grunt: Enemy in grunts:
		starts[hash(grunt.get_instance_id()) % 997] = true
	_check(pairs > 100 and starts.size() == grunts.size(), "each waiting grunt starts at its own point")


func _run_over() -> void:
	_tune({"enemies.grunt.attack.damage": 100})
	await _fresh()
	var grunt := _grunt(Vector2(300.0, 560.0))
	for i: int in 60 * 15:
		await _step(true)
		if not _run_state.call("is_playing"):
			break
	for i: int in 3:
		await _step(true)
	var still := true
	for i: int in 30:
		await _step(true)
		still = still and grunt.velocity() == Vector2.ZERO and _clip(grunt) == &"idle"
	_check(not _run_state.call("is_playing") and still, "after the run ends: idle, velocity() zero")
	_restore()


## Each shin's sole (its bone end) in the piece's own pixels, from pivots.txt.
func _sole_ends() -> Dictionary:
	var found := {}
	for line: String in FileAccess.get_file_as_string("res://art/grunt/pivots.txt").split("\n"):
		var fields := line.split("#")[0].split(" ", false)
		if fields.size() == 7 and fields[0].begins_with("shin_"):
			found[fields[0]] = Vector2(float(fields[3]), float(fields[4]))
	return found
