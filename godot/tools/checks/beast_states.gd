extends "res://tools/checks/beast_check.gd"
## The painted beast follows the rules' states, on every step: riderless it stands idle; ridden it
## stands when still, walks under a grunt and runs under a hero along the lane, and steps in place
## moving only up or down it; the sweep's three clips follow the rider's sweep, phase and progress,
## at either rider's timing; only a grunt's wind-up glows. A thrown rider cuts it to idle at once.
## The impact and cast freezes hold it still. Once every hero has fallen, a grunt-ridden beast
## starts no sweep and nothing glows. All of it again after the sweep times and the speeds are
## changed and reloaded, as F5 does.
## Usage:
## `godot --path godot --fixed-fps 60 --disable-vsync -s res://tools/checks/beast_states.gd`.

## The changes made and reloaded for the second round: both riders' sweep times and both speeds.
const RETUNED := {
	"beast.tail.wind_up_time": 0.9, "beast.tail.active_time": 0.25,
	"beast.tail.recovery_time": 0.7,
	"beast.tail_by_hero.wind_up_time": 0.3, "beast.tail_by_hero.active_time": 0.2,
	"beast.tail_by_hero.recovery_time": 0.4,
	"beast.grunt_speeds.horizontal_speed": 130, "beast.hero_speeds.horizontal_speed": 300,
}
## As in the animator, a scrubbed clip never reaches its very end.
const SCRUB_END := 0.9999
## Along the lane, slower than this a moving beast steps in place (the beast's config).
const STRIDE_FROM := 20.0
## Slower than this, the beast stands.
const STILL := 1.0
## How far a scrubbed clip may be from the rider's progress, as a share.
const SHARE_SLACK := 0.002

## Steps on which the beast's drawing did not fit its state, out of those watched.
var _beast_misfits := 0
var _beast_watched := 0
## Each beast's place at the last step, and what it called for then: a state another fighter's
## step put it in after its own is drawn from the next step on.
var _beast_was := {}
var _beast_due := {}
## The roles seen, by name.
var _seen := {}


func _run() -> void:
	await _grunt_rides("at today's tuning", {})
	await _hero_rides("at today's tuning", {})
	await _grunt_rides("after the sweep times and speeds are changed and reloaded", RETUNED)
	await _hero_rides("after the sweep times and speeds are changed and reloaded", RETUNED)
	await _thrown()
	await _frozen()
	await _heroes_fallen()


## A grunt rides in and sweeps at the hero a few times; every step is watched.
func _grunt_rides(when: String, changes: Dictionary) -> void:
	var beast := await _ridden_in(changes)
	if beast == null:
		return
	_start_watching()
	var sweeps := 0
	var was_phase: int = Sweep.NONE
	for i: int in 60 * 10:
		# In front of the beast, in the tail's reach, so the rider keeps sweeping.
		if beast.sweep_phase() == Sweep.NONE and i % 90 == 0:
			_hero().position = beast.position + Vector2(beast.facing_x() * 90.0, 2.0)
		await _step()
		if not is_instance_valid(beast):
			break
		_watch_beast(beast)
		if beast.sweep_phase() == Sweep.RECOVERY and was_phase != Sweep.RECOVERY:
			sweeps += 1
		was_phase = beast.sweep_phase()
	_check(sweeps >= 2 and _fits(), "%s under a grunt every step fits: %s (%d sweeps)"
			% [when, _summary(), sweeps])
	_check(_seen.has(WALK) and _seen.has(&"glowed"),
			"%s under a grunt it walks and its wind-up glows" % when)
	_restore()


## The hero climbs on, rides every way, stands, and sweeps; every step is watched, and nothing
## ever glows.
func _hero_rides(when: String, changes: Dictionary) -> void:
	var beast := await _spare_beast(changes)
	if beast == null:
		return
	_start_watching()
	for i: int in 20:
		await _step()
		_watch_beast(beast)
	_check(_beast_clip(beast) == IDLE, "%s a riderless beast stands idle" % when)
	if not await _mount(beast):
		_check(false, "%s the hero climbs on" % when)
		return
	var lane: Dictionary = JSON.parse_string(_original)["lane"]
	var middle := _hero().get_viewport().get_camera_2d().get_screen_center_position().x
	beast.position = Vector2(middle, (lane["top"] + lane["bottom"]) / 2.0)
	_hero().position = beast.position
	# The move to the middle is no stride; watching starts once the beast stands there.
	await _steps(3)
	_beast_was.clear()
	_beast_due.clear()
	for ways: Array in [["p1_right"], [], ["p1_left"], ["p1_up"], [], ["p1_down"],
			["p1_right", "p1_down"], [], ["p1_attack"], [], ["p1_attack"], []]:
		for way: String in ways:
			Input.action_press(way)
		for i: int in 30:
			await _step()
			_watch_beast(beast)
			if i == 2:
				Input.action_release("p1_attack")
		for way: String in ways:
			Input.action_release(way)
	_check(_fits() and not _seen.has(&"glowed"),
			"%s under the hero every step fits and nothing glows: %s" % [when, _summary()])
	_check(_seen.has(STAND) and _seen.has(RUN) and _seen.has(MARCH)
			and SWEEP_CLIPS.all(func(clip: StringName) -> bool: return _seen.has(clip)),
			"%s under the hero it stands, runs, steps in place and sweeps (%s)"
			% [when, ", ".join(_seen.keys())])
	_restore()


## Knocks the grunt off: the beast shows its idle on the very next step it is drawn.
func _thrown() -> void:
	var beast := await _ridden_in()
	if beast == null:
		return
	var rider := _beast_rider()
	var cut := false
	for attempt: int in 10:
		_hero().position = rider.position + Vector2(-60.0, 0.0)
		await _tap("p1_right", 1)
		Input.action_press("p1_attack")
		for i: int in 20:
			await _step()
			if i == 1:
				Input.action_release("p1_attack")
			if beast.is_idle():
				# Drawn on the next step, never blended in.
				await _step()
				cut = _beast_clip(beast) == IDLE
				break
		if beast.is_idle():
			break
	_check(beast.is_idle() and cut, "a thrown rider cuts the beast to its idle")


## The impact freeze and the cast freeze hold the beast's pose while it walks and while it winds
## up.
func _frozen() -> void:
	for moment: String in ["walking", "winding up"]:
		var beast := await _ridden_in()
		if beast == null:
			return
		_hero().position = beast.position + Vector2(-500.0, 0.0)
		await _steps(20)
		if moment == "winding up":
			_hero().position = beast.position + Vector2(beast.facing_x() * 90.0, 2.0)
			for i: int in 60 * 6:
				await _step()
				if beast.sweep_phase() == Sweep.WIND_UP and beast.sweep_progress() > 0.2:
					break
		var what := "%s (%s)" % [moment, _beast_clip(beast)]
		_freeze.call("freeze", 0.2)
		await _step()
		var held := _pose_of(beast)
		var same := true
		var count := 0
		while _freeze.call("is_frozen"):
			same = same and _pose_of(beast) == held
			count += 1
			await _step()
		_check(same and count >= 10, "the hit freeze holds the beast while %s" % what)
		_hero().refill_magic()
		await _tap("p1_magic", 1)
		for i: int in 10:
			if _run_state.call("is_cast_frozen"):
				break
			await _step()
		await _step()
		held = _pose_of(beast)
		same = true
		count = 0
		while _run_state.call("is_cast_frozen"):
			same = same and _pose_of(beast) == held
			count += 1
			await _step()
		_check(same and count >= 10, "the cast freeze holds the beast while %s (%d steps)"
				% [what, count])


## Lets the grunt's sweeps kill the hero; then the beast starts no sweep and nothing glows.
func _heroes_fallen() -> void:
	var beast := await _ridden_in()
	if beast == null:
		return
	# Deadly only once the rider waits, as F5 would make it, so the hero lives to see it arrive.
	_tune({"beast.tail.damage": 100, "enemies.grunt.attack.damage": 100})
	for i: int in 60 * 20:
		if beast.sweep_phase() == Sweep.NONE and i % 90 == 0 and not _hero().is_dead():
			_hero().position = beast.position + Vector2(beast.facing_x() * 90.0, 2.0)
		await _step(true)
		if not _run_state.call("is_playing"):
			break
	await _step(true)
	var sweeps := 0
	var wrong := 0
	var shown := {}
	var was_phase := beast.sweep_phase()
	for i: int in 60 * 3:
		await _step(true)
		var phase := beast.sweep_phase()
		if phase == Sweep.WIND_UP and was_phase != Sweep.WIND_UP:
			sweeps += 1
		was_phase = phase
		var clip := _beast_clip(beast)
		shown[clip] = true
		if _beast_glow(beast) != 0.0 or not clip in [STAND, WALK, MARCH]:
			wrong += 1
	_check(not _run_state.call("is_playing") and sweeps == 0 and wrong == 0,
			"with the hero fallen the beast starts no sweep, stands or walks, and nothing glows "
			+ "(%s; %d wrong)"
			% [", ".join(shown.keys()), wrong])
	_restore()


func _start_watching() -> void:
	_beast_misfits = 0
	_beast_watched = 0
	_beast_was.clear()
	_beast_due.clear()
	_seen.clear()


func _fits() -> bool:
	return _beast_watched > 100 and _beast_misfits == 0


func _summary() -> String:
	return "%d misfits in %d steps" % [_beast_misfits, _beast_watched]


## What [param beast]'s state calls for now: its clip, how far through a scrubbed one (or −1), and
## its glow. Its speed is measured from where it was at the last step, each way no faster than it
## says, as its source measures it.
func _due(beast: Beast, moved: Vector2) -> Array:
	var phase := beast.sweep_phase()
	if phase >= 0 and phase < SWEEP_CLIPS.size() and _run_state.call("is_playing"):
		var glow := 0.0
		if phase == Sweep.WIND_UP and beast.is_enemy_ridden() and _run_state.call("is_playing"):
			var ramp: float = _tuning.call("telegraph_glow_ramp")
			glow = 1.0 if ramp <= 0.0 else minf(beast.sweep_progress() / ramp, 1.0)
		return [SWEEP_CLIPS[phase], minf(beast.sweep_progress(), SCRUB_END), glow]
	if beast.is_idle():
		return [IDLE, -1.0, 0.0]
	if absf(moved.x) >= STRIDE_FROM:
		return [WALK if beast.is_enemy_ridden() else RUN, -1.0, 0.0]
	if moved.length() > STILL:
		return [MARCH, -1.0, 0.0]
	return [STAND, -1.0, 0.0]


## Compares what [param beast] shows with what its state called for on this step or the one before,
## and counts every misfit. Freezes are left out, as the freeze checks see to them, but what the
## state called for is kept through them.
func _watch_beast(beast: Beast) -> void:
	var at := beast.global_position
	if not _beast_was.has(beast):
		# No earlier place to measure its speed from, so nothing to judge it by yet.
		_beast_was[beast] = at
		return
	var said := beast.velocity()
	var real: Vector2 = (at - _beast_was[beast]) * Engine.physics_ticks_per_second
	_beast_was[beast] = at
	var moved := Vector2(signf(real.x) * minf(absf(real.x), absf(said.x)),
			signf(real.y) * minf(absf(real.y), absf(said.y)))
	if _freeze.call("is_frozen") or _run_state.call("is_cast_frozen"):
		# Nothing moves; what the state calls for is drawn on the first step after.
		if beast.sweep_phase() != Sweep.NONE or not _beast_due.has(beast):
			_beast_due[beast] = _due(beast, moved)
		return
	var due := _due(beast, moved)
	var before: Array = _beast_due.get(beast, due)
	_beast_due[beast] = due
	var clip := _beast_clip(beast)
	_seen[clip] = true
	if _beast_glow(beast) > 0.0:
		_seen[&"glowed"] = true
	_beast_watched += 1
	if _shows(beast, due) or _shows(beast, before):
		return
	_beast_misfits += 1
	if _beast_misfits <= 5:
		print("  misfit: phase %d at %.3f, moved (%.0f, %.0f) shows %s at %.3f, glow %.2f, due %s"
				% [beast.sweep_phase(), beast.sweep_progress(), moved.x, moved.y, clip,
				_beast_share(beast), _beast_glow(beast), due])


## Whether [param beast] shows [param due]: its clip, its share if scrubbed, and its glow.
func _shows(beast: Beast, due: Array) -> bool:
	if _beast_clip(beast) != due[0] or absf(_beast_glow(beast) - due[2]) > 0.001:
		return false
	return due[1] < 0.0 or absf(_beast_share(beast) - due[1]) < SHARE_SLACK


func _pose_of(beast: Beast) -> Array:
	var body := beast.get_node("Body")
	return [_beast_clip(beast), _beast_player(beast).current_animation_position,
			_beast_glow(beast), (body.get_node("Shape/Hips/Torso") as Node2D).rotation,
			(body.get_node("Shape/Hips/Torso/TailBase") as Node2D).rotation,
			(body.get_node("Shape/Hips/LegNear") as Node2D).rotation]
