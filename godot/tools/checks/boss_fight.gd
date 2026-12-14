extends SceneTree
## The boss fight's guarantees, in phases, on the stage.
## A: the entrance. B: every attack can be avoided, and standing in it is hit. C: armour, staggers
## and the stagger guard. D: the spell. E: phase two, the Summon and grunts waiting. F: the fall,
## Stage Clear and the restart. Usage: `godot --path godot -s res://tools/checks/boss_fight.gd`.

const STATUS_ENTERING := 0
const STATUS_IDLE := 1
const STATUS_ATTACKING := 2
const STATUS_STUNNED := 3
const STATUS_PHASE_SHIFT := 4
const STATUS_SUMMON := 5
const STATUS_DYING := 6

var _fails := 0
var _stage: Stage
var _hero: Hero
var _director: WaveDirector
var _world: Node2D
var _tuning: Node
var _top := 0.0
var _bottom := 0.0


func _initialize() -> void:
	_run.call_deferred()


func _check(ok: bool, what: String) -> void:
	if ok:
		print("PASS ", what)
	else:
		_fails += 1
		print("FAIL ", what)


func _boss() -> Boss:
	return _stage.boss()


func _armoured(status: int) -> bool:
	return status in [STATUS_ATTACKING, STATUS_PHASE_SHIFT, STATUS_SUMMON]


func _grunts() -> Array[Enemy]:
	var found: Array[Enemy] = []
	for child: Node in _world.get_children():
		if child is Enemy and (child as Enemy).is_alive():
			found.append(child as Enemy)
	return found


# Places the hero `dx` from the boss (in front of it, by its facing) at `dy` from its depth.
func _place_hero(dx: float, dy: float) -> void:
	var boss := _boss()
	var y := clampf(boss.position.y + dy, _top, _bottom)
	_hero.position = Vector2(boss.position.x + dx, y)


# Presses attack for a moment, facing the boss.
func _swing() -> void:
	var toward := "p1_left" if _hero.position.x > _boss().position.x else "p1_right"
	Input.action_press(toward)
	await physics_frame
	Input.action_release(toward)
	Input.action_press("p1_attack")
	await physics_frame
	await physics_frame
	Input.action_release("p1_attack")


func _setup() -> void:
	change_scene_to_file("res://stage.tscn")
	await process_frame
	await process_frame
	await physics_frame
	_stage = current_scene.get_node("Stage") as Stage
	_hero = current_scene.get_node("World/Hero") as Hero
	_director = current_scene.get_node("WaveDirector") as WaveDirector
	_world = current_scene.get_node("World") as Node2D
	_tuning = root.get_node("Tuning")
	_top = _tuning.lane_top()
	_bottom = _tuning.lane_bottom()


func _run() -> void:
	await _setup()
	await _phase_a()
	await _phase_b()
	await _phase_c()
	await _phase_d()
	await _phase_e()
	await _phase_f()
	print("FAILURES: %d" % _fails)
	quit()


func _phase_a() -> void:
	_stage.skip_to_boss()
	var banner_seen := false
	var waves_seen := false
	var hittable_while_entering := false
	var entered_from_right := false
	var bar := current_scene.get_node("Hud/BossBar") as Control
	var boss_banner := current_scene.get_node("Hud/BossBanner") as Label
	for i: int in 60 * 20:
		_hero.refill_health()
		await physics_frame
		if _director.banner_wave() > 0:
			waves_seen = true
		var arriving := _boss()
		if arriving == null:
			continue
		if arriving.state() == STATUS_ENTERING:
			if boss_banner.visible:
				banner_seen = true
			if arriving.hurtbox().has_area():
				hittable_while_entering = true
			var camera := current_scene.get_node("StageCamera") as Camera2D
			if arriving.position.x > camera.position.x + 1280.0 - 60.0:
				entered_from_right = true
		else:
			break
	var boss := _boss()
	_check(boss != null and boss.state() != STATUS_ENTERING, "the boss entered")
	_check(entered_from_right, "it walked in from the right edge")
	_check(banner_seen, "its name banner showed while it entered")
	_check(not hittable_while_entering, "it could not be hit while entering")
	_check(not waves_seen and _grunts().is_empty(), "no ordinary waves and no grunts")
	_check(bar.visible, "the bottom health bar shows")
	_check(is_equal_approx(boss.health(), boss.max_health()), "at full health")
	var vignette := current_scene.get_node("Vignette/VignetteRect") as ColorRect
	var strength: float = (vignette.material as ShaderMaterial).get_shader_parameter(&"strength")
	_check(is_equal_approx(strength, minf(_tuning.vignette_strength() + _tuning.boss_dim(), 1.0)),
			"the screen darkens by boss_dim (%.2f)" % strength)


# B: each warning is either dodged (the hero steps 90 px out of the boss's depth when it starts)
# or stood in; dodged attacks never hit, stood-in ones always do.
func _phase_b() -> void:
	var results := {"cleave_dodged": [], "cleave_stood": [], "charge_dodged": [], "charge_stood": []}
	var warned := false
	var kind := ""
	var dodge := false
	var hit := false
	var near := true
	var count := 0
	var blinking_while_warned := false
	for frame: int in 60 * 150:
		var boss := _boss()
		var status := boss.state()
		_hero.refill_health()
		var before := _hero.health()
		if status == STATUS_IDLE:
			warned = false
			# Alternate near (Cleaves) and far (Charges) between attacks.
			var dx := 150.0 if near else 520.0
			var side := -1.0 if boss.position.x > current_scene.get_node("StageCamera").position.x + 640.0 else 1.0
			_place_hero(side * dx, 0.0)
		elif status == STATUS_ATTACKING and not warned and boss.telegraph() > 0.0:
			warned = true
			kind = "charge" if absf(_hero.position.x - boss.position.x) > 300.0 else "cleave"
			# Dodge two attacks, stand in two, so near and far each get both.
			dodge = count % 4 < 2
			hit = false
			if dodge:
				var dy := 90.0 if boss.position.y < (_top + _bottom) / 2.0 else -90.0
				_hero.position.y = clampf(_hero.position.y + dy, _top, _bottom)
		await physics_frame
		if warned and _hero.health() < before:
			hit = true
		if warned and not dodge and _hero.is_invulnerable():
			blinking_while_warned = true
		if warned and boss.state() != STATUS_ATTACKING:
			if not dodge and not hit:
				print("  missed stood-in %s: hero (%.0f, %.0f) boss (%.0f, %.0f), blinking %s"
						% [kind, _hero.position.x, _hero.position.y, boss.position.x,
						boss.position.y, blinking_while_warned])
			blinking_while_warned = false
			results[kind + ("_dodged" if dodge else "_stood")].append(hit)
			warned = false
			count += 1
			near = not near
		if count >= 32:
			break
	print("phase B results: ", results)
	_check(not results["cleave_dodged"].has(true) and results["cleave_dodged"].size() >= 3,
			"every dodged Cleave missed (%d)" % results["cleave_dodged"].size())
	_check(not results["charge_dodged"].has(true) and results["charge_dodged"].size() >= 3,
			"every dodged Charge missed (%d)" % results["charge_dodged"].size())
	_check(not results["cleave_stood"].has(false) and results["cleave_stood"].size() >= 2,
			"every stood-in Cleave hit (%d)" % results["cleave_stood"].size())
	_check(not results["charge_stood"].has(false) and results["charge_stood"].size() >= 2,
			"every stood-in Charge hit (%d)" % results["charge_stood"].size())


# C: the hero stands beside the boss and swings for 40 s. Each blow is judged on the frame it lands.
func _phase_c() -> void:
	var armoured_hits := 0
	var armoured_interrupted := 0
	var staggers := 0
	var longest_without_attack := 0.0
	var since_attack := 0.0
	var boss_tuning_pause := 2.0
	var boss := _boss()
	for frame: int in 60 * 40:
		# Stop well before the threshold: phase two is phase E's.
		if (staggers >= 1 and armoured_hits >= 1) or boss.health() < boss.max_health() * 0.85:
			break
		_hero.refill_health()
		var status_before := boss.state()
		var health_before := boss.health()
		# The health budget above is small (about six hits): once one armoured hit is in, hold back
		# while it attacks, and the other way round.
		var armoured := _armoured(status_before)
		var hold_back := armoured_hits >= 1 if armoured else staggers >= 1
		# Not while holding back: a hero glued to its back near the middle of the screen keeps
		# changing which edge it backs off to, and the Charge never starts.
		if not (armoured and hold_back):
			_place_hero(-110.0 * boss.facing_x(), 0.0)
		var toward := "p1_left" if _hero.position.x > boss.position.x else "p1_right"
		if frame % 4 == 0 and not hold_back:
			Input.action_press(toward)
			Input.action_press("p1_attack")
		else:
			Input.action_release(toward)
			Input.action_release("p1_attack")
		await physics_frame
		var status_after := boss.state()
		if boss.health() < health_before:
			if _armoured(status_before) and status_after != STATUS_STUNNED:
				armoured_hits += 1
			elif _armoured(status_before):
				armoured_interrupted += 1
			elif status_after == STATUS_STUNNED:
				staggers += 1
		if status_after == STATUS_ATTACKING:
			since_attack = 0.0
		else:
			since_attack += 1.0 / 60.0
			longest_without_attack = maxf(longest_without_attack, since_attack)
	for action: String in ["p1_left", "p1_right", "p1_attack"]:
		Input.action_release(action)
	print("phase C: armoured hits %d, staggers %d, longest without attacking %.2f s"
			% [armoured_hits, staggers, longest_without_attack])
	_check(armoured_hits >= 1 and armoured_interrupted == 0,
			"hits during attacks never stagger it (%d hits)" % armoured_hits)
	_check(staggers >= 1, "a hit between attacks staggers it")
	# Pause (≤ 2.0) + stun (0.5) + guard (1.5) + a walk in, with margin: never pinned down.
	_check(longest_without_attack < boss_tuning_pause + 0.5 + 1.5 + 4.0,
			"non-stop hits never keep it from attacking (%.2f s)" % longest_without_attack)


# D: the spell damages it and never staggers it.
func _phase_d() -> void:
	var boss := _boss()
	var ok := true
	# Two casts (60 each) keep it above the threshold: phase two is phase E's.
	for i: int in 2:
		while boss.state() == STATUS_ATTACKING or boss.state() == STATUS_STUNNED:
			_hero.refill_health()
			await physics_frame
		_hero.refill_magic()
		_place_hero(-200.0, 60.0)
		var before := boss.health()
		Input.action_press("p1_magic")
		for held: int in 3:
			await physics_frame
		Input.action_release("p1_magic")
		var staggered := false
		for f: int in 90:
			_hero.refill_health()
			await physics_frame
			if boss.state() == STATUS_STUNNED:
				staggered = true
		if boss.health() >= before or staggered:
			ok = false
			print("cast %d: health %.0f -> %.0f, staggered %s" % [i, before, boss.health(), staggered])
	_check(ok, "the spell damages it and never knocks it down or staggers it")


# E: one hit from the threshold, then phase two, the Summon, and grunts that wait.
func _phase_e() -> void:
	var boss := _boss()
	var grunts_before := _grunts().size()
	print("phase E start: phase %d, health %.0f/%.0f, grunts %d" % [boss.phase(), boss.health(),
			boss.max_health(), grunts_before])
	boss.set_health_near_threshold()
	var phase_two_at := -1
	for frame: int in 60 * 10:
		_hero.refill_health()
		_place_hero(-110.0 * boss.facing_x(), 0.0)
		await _swing()
		if boss.phase() == 2:
			phase_two_at = frame
			break
	_check(phase_two_at >= 0, "a hit past the threshold starts phase two")
	var summoned := 0
	for frame: int in 60 * 4:
		_hero.refill_health()
		await physics_frame
		summoned = maxi(summoned, _grunts().size() - grunts_before)
	_check(summoned == 2, "the Summon brought two grunts (%d)" % summoned)
	# Grunts never start a swing while the boss is armoured.
	var was_winding := {}
	var violations := 0
	var armoured_frames := 0
	var hero_spot := Vector2(_hero.position)
	for frame: int in 60 * 30:
		_hero.refill_health()
		await physics_frame
		var armoured := _armoured(boss.state())
		if armoured:
			armoured_frames += 1
		for grunt: Enemy in _grunts():
			var id := grunt.get_instance_id()
			var winding := grunt.is_winding_up()
			if winding and not was_winding.get(id, false) and armoured:
				violations += 1
			was_winding[id] = winding
	print("phase E: %d armoured frames, %d grunt swings started while armoured"
			% [armoured_frames, violations])
	_check(armoured_frames > 60 and violations == 0,
			"summoned grunts never start a swing while the boss attacks")
	var _unused := hero_spot


# F: the fall, Stage Clear, and the restart.
func _phase_f() -> void:
	var run := root.get_node("Run")
	var hit_stop := root.get_node("HitStop")
	var boss := _boss()
	var kills_before: int = run.kills()
	var froze := false
	var grunts_gone := false
	var defeated := false
	for frame: int in 60 * 60:
		if frame % 120 == 0 and boss != null and is_instance_valid(boss):
			print("F t=%d: boss state %d health %.0f, hero state %d casting %s charges %d" % [
					frame, boss.state(), boss.health(), _hero.state(), _hero.is_casting(),
					_hero.charges()])
		_hero.refill_health()
		if boss != null and is_instance_valid(boss) and boss.state() != STATUS_DYING:
			_hero.refill_magic()
			_place_hero(-200.0, 60.0)
			Input.action_press("p1_magic")
			for held: int in 3:
				await physics_frame
			Input.action_release("p1_magic")
			await physics_frame
		else:
			if not defeated:
				defeated = true
				froze = hit_stop.is_frozen()
				await physics_frame
				grunts_gone = _grunts().is_empty()
			await physics_frame
		if run.is_stage_clear():
			break
	await process_frame
	_check(defeated, "the boss fell")
	_check(froze, "the action froze for a beat")
	_check(grunts_gone, "the summoned grunts fell with it")
	_check(run.is_stage_clear(), "Stage Clear followed")
	var line := current_scene.get_node("EndScreen/Box/Boss") as Label
	_check(line.visible and line.text == "Ash Warlord defeated", "Stage Clear names it")
	_check(run.kills() > kills_before, "its defeat counts as a kill")
	# The restart: back at the start, the boss at full health in phase one.
	var old := current_scene
	run.restart()
	while current_scene == old or current_scene == null or not current_scene.is_node_ready():
		await process_frame
	await _setup()
	_stage.skip_to_boss()
	for frame: int in 60 * 15:
		_hero.refill_health()
		await physics_frame
		if _boss() != null and _boss().state() != STATUS_ENTERING:
			break
	var fresh := _boss()
	_check(fresh != null and fresh.phase() == 1 and is_equal_approx(fresh.health(), fresh.max_health()),
			"after R the boss is back at full health in phase one")
