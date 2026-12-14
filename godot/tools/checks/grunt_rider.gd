extends "res://tools/checks/grunt_check.gd"
## The grunt that rides a beast: it stays in the saddle through the beast's bob, sits, leans through
## the tail sweep in step with it, and glows only in the sweep's wind-up; struck out of the saddle,
## knocked off it by the spell or killed on it, it goes straight to its on-foot clips at ground level.
## Changes the tuning file (a lone rider in the first encounter) and puts it back.
## Usage: `godot --path godot --fixed-fps 60 --disable-vsync -s res://tools/checks/grunt_rider.gd`;
## with `-- out=<folder>` it also saves pictures of the ride, facing both ways.

const CUT := Vector2(460.0, 320.0)
const PARTS := ["wind_up", "active", "recovery"]
## How many 60ths of a second to watch the ride for.
const RIDE_STEPS := 60 * 40

var _out := ""
var _shots := {}


func _run() -> void:
	for arg: String in OS.get_cmdline_user_args():
		if arg.begins_with("out="):
			_out = arg.substr(4).path_join("")
	await _riding()
	await _off("struck", HIT_STUN, 1, false)
	await _off("knocked off by the spell", KNOCKED_DOWN, 1, true)
	await _off("killed by the spell", DYING, 60, true)


## A fresh stage whose first enemies are one grunt on a beast; returns the grunt once it is fighting.
func _rider(spell_damage: int) -> Enemy:
	var data: Dictionary = JSON.parse_string(_original)
	data["stage"]["encounters"][0]["waves"] = [{"grunts": 0, "brutes": 0, "beast_riders": 1}]
	data["magic"]["damage_per_charge"] = spell_damage
	_write(JSON.stringify(data, "  "))
	await _fresh()
	_stage().skip_to_next_encounter()
	for i: int in 60 * 20:
		await _step()
		for enemy: Enemy in _enemies():
			if enemy.is_mounted() and enemy.state() != ENTERING and _clip(enemy) != &"":
				return enemy
	return null


func _riding() -> void:
	var rider := await _rider(1)
	_check(rider != null, "a grunt rides in")
	if rider == null:
		return
	var beast := rider.ridden_beast()
	var shape := beast.get_node("Body/Shape") as Node2D
	var lift: float = JSON.parse_string(_original)["beast"]["saddle_height"]
	var slip := 0.0
	var bob := 0.0
	_misfits = 0
	var parts := {}
	var sweep_in_step := true
	for i: int in RIDE_STEPS:
		await _step()
		if not rider.is_mounted():
			break
		_watch(rider)
		if beast.sweep_phase() >= 0:
			parts[beast.sweep_phase()] = true
			var due := (beast.sweep_phase() + beast.sweep_progress()) / 3.0
			sweep_in_step = sweep_in_step and _clip(rider) == &"ride_sweep" \
					and absf(_share(rider) - due) < 0.002
		# Every few seconds the hero crosses over, so it rides both ways.
		if i % 480 == 0:
			_hero().position.x = beast.position.x + (220.0 if i % 960 == 0 else -220.0)
		# The bodies are placed just before the frame is drawn.
		await RenderingServer.frame_post_draw
		if not is_instance_valid(rider) or not rider.is_mounted():
			break
		var saddle := rider.global_position.y - lift \
				+ shape.position.y * (beast.get_node("Body") as Node2D).scale.y
		slip = maxf(slip, absf(_body(rider).global_position.y - saddle))
		bob = maxf(bob, absf(shape.position.y))
		await _picture(rider, beast)
	_check(slip <= 1.0 and bob > 1.0, "it stays within %.2f px of the saddle through a %.1f px bob"
			% [slip, bob])
	_check(_misfits == 0, "riding and sweeping clips and the glow fit on every step (%d)" % _watched)
	_check(parts.size() == 3 and sweep_in_step, "it leans in step with the tail, all three parts")


func _off(how: String, state: int, spell_damage: int, spell: bool) -> void:
	var rider := await _rider(spell_damage)
	var gone := false
	for tries: int in 12:
		if spell:
			await _cast(rider)
		else:
			_hero().position = rider.position + Vector2(90.0, 0.0)
			await _strike(rider)
		if is_instance_valid(rider) and rider.state() == state:
			gone = true
			break
		await _steps(20)
	if not gone:
		_check(false, "%s: reached the state" % how)
		return
	await _step()
	await _step()
	await process_frame
	var clip := _clip(rider)
	var fits: bool = TIMED.get(state, &"") == clip or (state == KNOCKED_DOWN and clip == &"knocked_down") \
			or (state == DYING and clip == &"dying")
	_check(fits and not rider.is_mounted() and is_zero_approx(_body(rider).position.y)
			and _glow(rider) == 0.0, "%s: on the ground at once, showing %s, no glow" % [how, clip])


## Saves one picture of each thing the rider does, facing each way.
func _picture(rider: Enemy, beast: Beast) -> void:
	if _out == "":
		return
	var what := "ride"
	if beast.sweep_phase() >= 0:
		if beast.sweep_progress() < 0.5:
			return
		what = "sweep_" + str(PARTS[beast.sweep_phase()])
	var key := "rider_%s_%s" % [what, "right" if rider.facing_x() > 0.0 else "left"]
	var feet := beast.get_global_transform_with_canvas().origin
	if _shots.has(key) or feet.x < 240.0 or feet.x > 1040.0:
		return
	_shots[key] = true
	await RenderingServer.frame_post_draw
	var image := root.get_texture().get_image()
	image.get_region(Rect2i(Rect2(feet - Vector2(CUT.x / 2.0, CUT.y - 60.0), CUT))) \
			.save_png(_out + key + ".png")
