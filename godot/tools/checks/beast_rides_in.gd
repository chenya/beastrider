extends SceneTree
## The beast rides in. Part 1 (real tuning): in ten fresh runs, skipping to the third
## encounter, a grunt rides a beast in with its first wave. Part 2 (a test tuning whose first wave
## is one beast rider, backed up and restored): 20 sweeps at the hero, who stands in front, behind,
## or steps out by depth or distance once the wind-up shows; the wind-up lasts the tuned time;
## standing in is hit once, stepping out is missed. Part 3: the rider comes off on a blow, and (in a
## fresh run) on a spell; 50 blows and 5 spells leave the beast where it stands.

const TUNING := "res://data/tuning.json"

var _fails := 0
var _original := ""
var _tuning: Node
var _beast_values: Dictionary


func _initialize() -> void:
	_main.call_deferred()


func _check(ok: bool, what: String) -> void:
	print(("PASS " if ok else "FAIL ") + what)
	if not ok:
		_fails += 1


func _frames(count: int) -> void:
	for i: int in count:
		await physics_frame


func _hold(action: String, frames: int = 2) -> void:
	Input.action_press(action)
	await _frames(frames)
	Input.action_release(action)


func _stage() -> Stage:
	return current_scene.get_node("Stage") as Stage


func _fresh() -> void:
	change_scene_to_file("res://stage.tscn")
	await process_frame
	await process_frame
	await _frames(3)


func _ridden_beast() -> Beast:
	for node: Node in get_nodes_in_group("beasts"):
		if (node as Beast).is_enemy_ridden():
			return node as Beast
	return null


func _rider() -> Enemy:
	for child: Node in current_scene.get_node("World").get_children():
		if child is Enemy and (child as Enemy).is_mounted():
			return child as Enemy
	return null


func _write(data: Dictionary) -> void:
	var file := FileAccess.open(TUNING, FileAccess.WRITE)
	file.store_string(JSON.stringify(data, "  "))
	file.close()
	_tuning.reload()


func _restore() -> void:
	var file := FileAccess.open(TUNING, FileAccess.WRITE)
	file.store_string(_original)
	file.close()
	_tuning.reload()


func _main() -> void:
	_original = FileAccess.get_file_as_string(TUNING)
	_tuning = root.get_node("Tuning")
	var data: Dictionary = JSON.parse_string(_original)
	_beast_values = data["beast"]
	await _arrivals()
	# A lone beast rider as the first wave of encounter 1.
	var lone: Dictionary = JSON.parse_string(_original)
	lone["stage"]["encounters"][0]["waves"] = [{"grunts": 0, "brutes": 0, "beast_riders": 1}]
	_write(lone)
	await _sweeps()
	await _knock_off_by_blow()
	await _knock_off_by_spell()
	_restore()
	_check(_tuning.rejected_field() == "", "the original tuning file is back")
	print("FAILURES: %d" % _fails)
	quit()


func _arrivals() -> void:
	var arrived := 0
	for run: int in 10:
		await _fresh()
		var stage := _stage()
		var director := current_scene.get_node("WaveDirector") as WaveDirector
		var skips := 0
		# Through encounters 1 and 2: skip ahead, F8 through a locked encounter's waves.
		while not (stage.current_encounter() == 2 and stage.state() == 1) and skips < 40:
			if stage.state() == 1:
				director.skip_wave()
			else:
				stage.skip_to_next_encounter()
			skips += 1
			await _frames(40)
		var guard := 0
		while _ridden_beast() == null and guard < 60 * 8:
			await physics_frame
			stage.hero(1).refill_health()
			guard += 1
		var beast := _ridden_beast()
		if run == 0:
			print("  run 0: beast %s, encounters reached %d, current %d" % [
				beast != null, stage.encounters_reached(), stage.current_encounter()])
		if beast != null and stage.current_encounter() == 2:
			arrived += 1
		if run == 0 and beast != null:
			var brute_width: float = JSON.parse_string(_original)["enemies"]["brute"][
					"hurtbox_width"]
			_check(beast.body_rect().size.x > brute_width * 2.0,
					"the beast is much larger than a brute (%.0f vs %.0f)"
					% [beast.body_rect().size.x, brute_width])
	_check(arrived == 10, "a grunt rides in on a beast in encounter 3, 10 of 10 (%d)" % arrived)


# Walks into encounter 1 and waits for the lone rider to be ridden in, fully on screen.
func _lone_rider() -> Beast:
	await _fresh()
	var stage := _stage()
	stage.skip_to_next_encounter()
	var guard := 0
	while (_rider() == null or _rider().is_waiting() == false) and guard < 60 * 10:
		await physics_frame
		stage.hero(1).refill_health()
		guard += 1
	return _ridden_beast()


func _sweeps() -> void:
	var beast := await _lone_rider()
	_check(beast != null, "the lone rider arrived")
	if beast == null:
		return
	var stage := _stage()
	var hero := stage.hero(1)
	var hits := [0]
	hero.connect("was_hit", func(_d: float, _s: float) -> void: hits[0] += 1)
	var wind_up: float = _beast_values["tail"]["wind_up_time"]
	var reach: float = _beast_values["tail"]["reach"]
	var depth: float = _beast_values["tail"]["depth_tolerance"]
	var stood_hit := 0
	var stood := 0
	var dodged_missed := 0
	var dodged := 0
	var wind_ups_right := 0
	# Cases: stand in front, stand behind, step out by depth, step out by distance.
	for sweep: int in 20:
		var case := sweep % 4
		hero.refill_health()
		var guard := 0
		# Wait until the hero can be hit again.
		while hero.is_invulnerable() and guard < 240:
			await physics_frame
			guard += 1
		if _rider() == null:
			break
		# Keep the hero in front of the rider, in reach, until the wind-up shows.
		guard = 0
		var side := 1.0
		while beast.sweep_phase() != 0 and guard < 60 * 8:
			side = 1.0 if hero.position.x >= beast.position.x else -1.0
			hero.position = beast.position + Vector2(side * reach * 0.6, 2.0)
			hero.refill_health()
			await physics_frame
			guard += 1
		if beast.sweep_phase() != 0:
			_check(false, "sweep %d never started" % sweep)
			continue
		var before: int = hits[0]
		match case:
			1:
				# Behind the beast: the tail sweeps both sides.
				hero.position.x = beast.position.x - side * reach * 0.6
			2:
				var down := beast.position.y + 2.0 + depth + 30.0
				var up := beast.position.y + 2.0 - depth - 30.0
				hero.position.y = down if down <= _tuning.lane_bottom() else up
			3:
				# Away from the beast on whichever side has room on screen.
				var left_edge := _stage().camera_x()
				var away := beast.position.x + side * (reach + 80.0)
				if away < left_edge + 40.0 or away > left_edge + 1240.0:
					away = beast.position.x - side * (reach + 80.0)
				hero.position.x = away
		var frames := 1
		while beast.sweep_phase() == 0:
			await physics_frame
			frames += 1
		var measured := frames / float(Engine.physics_ticks_per_second)
		if absf(measured - wind_up) <= 2.5 / Engine.physics_ticks_per_second:
			wind_ups_right += 1
		while beast.sweep_phase() == 1:
			await physics_frame
		var got: int = hits[0] - before
		if case >= 2 and got != 0:
			print("  dodge case %d hit: hero (%.0f, %.0f) beast (%.0f, %.0f)" % [
				case, hero.position.x, hero.position.y, beast.position.x, beast.position.y])
		if case < 2:
			stood += 1
			if got == 1:
				stood_hit += 1
		else:
			dodged += 1
			if got == 0:
				dodged_missed += 1
		await _frames(5)
	_check(wind_ups_right == 20, "each sweep's wind-up lasted the tuned %.2f s (%d of 20)"
			% [wind_up, wind_ups_right])
	_check(stood == 10 and stood_hit == 10,
			"standing in front or behind: hit once, %d of %d" % [stood_hit, stood])
	_check(dodged == 10 and dodged_missed == 10,
			"stepping out by depth or distance: missed, %d of %d" % [dodged_missed, dodged])


func _knock_off_by_blow() -> void:
	var beast := await _lone_rider()
	var rider := _rider()
	if beast == null or rider == null:
		_check(false, "a rider to knock off")
		return
	var hero := _stage().hero(1)
	var health := rider.health()
	var landed := false
	for attempt: int in 10:
		hero.refill_health()
		hero.position = rider.position + Vector2(-60.0, 0.0)
		await _hold("p1_right", 1)
		await _hold("p1_attack")
		await _frames(15)
		if not rider.is_mounted():
			landed = true
			break
	_check(landed and rider.health() < health, "a blow on the rider takes health and knocks it off")
	_check(beast.is_idle() and beast.enemy_thrown(), "the beast stands idle, an enemy thrown")
	var foot := rider.is_alive() and rider.mount_lift() == 0.0
	_check(foot, "the rider fights on as a grunt on foot")
	# 50 blows and 5 spells at the idle beast: it never moves or takes a rider.
	if is_instance_valid(rider):
		rider.queue_free()
	await _frames(3)
	var where := beast.position
	for blow: int in 50:
		hero.refill_health()
		hero.position = beast.position + Vector2(-70.0, 0.0)
		await _hold("p1_right", 1)
		await _hold("p1_attack")
		await _frames(18)
	for cast: int in 5:
		hero.refill_magic()
		await _hold("p1_magic")
		var guard := 0
		while hero.is_casting() and guard < 400:
			await physics_frame
			guard += 1
		await _frames(5)
	_check(beast.position == where and beast.is_idle(),
			"50 blows and 5 spells leave the beast where it stands (%s vs %s)"
			% [beast.position, where])


func _knock_off_by_spell() -> void:
	var beast := await _lone_rider()
	var rider := _rider()
	if beast == null or rider == null:
		_check(false, "a rider for the spell")
		return
	var hero := _stage().hero(1)
	hero.refill_magic()
	await _hold("p1_magic")
	var guard := 0
	while hero.is_casting() and guard < 400:
		await physics_frame
		guard += 1
	await _frames(3)
	_check(not is_instance_valid(rider) or not rider.is_mounted(), "the spell knocks the rider off")
	_check(beast.is_idle() and beast.enemy_thrown(), "and leaves the beast idle")
