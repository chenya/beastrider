extends SceneTree
## What the grunt checks share: a fresh stage, a grunt to fight, the tuning file changed and put
## back, and what the animator should be showing for an enemy's state. Not run by itself; a check
## extends it and overrides [method _run].

const TUNING := "res://data/tuning.json"
const GRUNT_SCENE := "res://world/grunt.tscn"
## The values of the Rust [code]EnemyState[/code].
enum { ENTERING, WAITING, RETREATING, APPROACHING, WIND_UP, ACTIVE, RECOVERY, HIT_STUN, KNOCKED_DOWN, DYING }
const TIMED := {
	WIND_UP: &"wind_up", ACTIVE: &"strike", RECOVERY: &"recovery", HIT_STUN: &"hit_stun",
}
const DOWN := [&"knocked_down", &"knocked_again"]
const DEATHS := [&"dying", &"dying_lying"]
const WALK_MIN_SPEED := 60.0
const GLOWING := [
	"Shape/Hips/Torso/ArmNear/Art/Glow", "Shape/Hips/Torso/ArmNear/ForearmNear/Art/Glow",
	"Shape/Hips/Torso/ArmNear/ForearmNear/Blade/Art/Glow",
]

var _fails := 0
var _original := ""
var _tuning: Node
var _run_state: Node
var _freeze: Node
## Steps on which what is drawn did not fit an enemy's state, and the first few of them.
var _misfits := 0
var _watched := 0


func _initialize() -> void:
	_main.call_deferred()


func _main() -> void:
	_original = FileAccess.get_file_as_string(TUNING)
	_tuning = root.get_node("Tuning")
	_run_state = root.get_node("Run")
	_freeze = root.get_node("HitStop")
	seed(1)
	await _run()
	_restore()
	print("FAILURES: %d" % _fails)
	quit(1 if _fails > 0 else 0)


## The check itself.
func _run() -> void:
	await process_frame


func _check(ok: bool, what: String) -> void:
	print(("PASS " if ok else "FAIL ") + what)
	if not ok:
		_fails += 1


## Opens the stage anew, with the hero standing at [param hero_at].
func _fresh(hero_at := Vector2(640.0, 560.0), scene := "res://stage.tscn") -> void:
	for action: String in ["p1_left", "p1_right", "p1_up", "p1_down", "p1_attack", "p1_magic"]:
		Input.action_release(action)
	# A finished run stays finished until it is started over, which reloads the scene.
	if not _run_state.call("is_playing"):
		_run_state.call("restart")
		await process_frame
	change_scene_to_file(scene)
	await process_frame
	await process_frame
	await physics_frame
	_hero().position = hero_at


func _stage() -> Stage:
	return current_scene.get_node("Stage") as Stage


func _world() -> Node2D:
	return current_scene.get_node("World") as Node2D


func _hero() -> Hero:
	if current_scene.has_node("Stage"):
		return _stage().hero(1)
	return _world().get_node("Hero") as Hero


func _grunt(at: Vector2) -> Enemy:
	var grunt := (load(GRUNT_SCENE) as PackedScene).instantiate() as Enemy
	grunt.position = at
	_world().add_child(grunt)
	return grunt


func _enemies() -> Array[Enemy]:
	var found: Array[Enemy] = []
	for child: Node in _world().get_children():
		if child is Enemy and not child.is_queued_for_deletion():
			found.append(child as Enemy)
	return found


## One physics step, the hero kept healthy unless [param mortal].
func _step(mortal := false) -> void:
	if not mortal and is_instance_valid(_hero()) and not _hero().is_dead():
		_hero().refill_health()
	await physics_frame


func _steps(count: int) -> void:
	for i: int in count:
		await _step()


func _tap(action: String, steps := 2) -> void:
	Input.action_press(action)
	await _steps(steps)
	Input.action_release(action)


## Steps until [param enemy] is in [param state]; false if it never is within [param limit] steps.
func _until(enemy: Enemy, state: int, limit := 900) -> bool:
	for i: int in limit:
		if not is_instance_valid(enemy):
			return false
		if enemy.state() == state:
			return true
		await _step()
	return false


## Casts until [param enemy] has taken it; the spell's own freeze passes meanwhile.
func _cast(enemy: Enemy) -> void:
	var health := enemy.health()
	_hero().refill_magic()
	await _tap("p1_magic")
	for i: int in 120:
		await _step()
		if not is_instance_valid(enemy) or enemy.health() < health:
			return


## Strikes [param enemy] once from its right, and steps until the blow has landed.
func _strike(enemy: Enemy) -> bool:
	var health := enemy.health()
	_hero().position = enemy.position + Vector2(60.0, 0.0)
	await _tap("p1_left", 1)
	_hero().position = enemy.position + Vector2(60.0, 0.0)
	Input.action_press("p1_attack")
	for i: int in 40:
		await _step()
		if i == 1:
			Input.action_release("p1_attack")
		if enemy.health() < health:
			return true
	return false


## Writes [param changes] (a dotted field to its value) over the original tuning and reloads it.
func _tune(changes: Dictionary) -> void:
	var data: Dictionary = JSON.parse_string(_original)
	for field: String in changes:
		var at: Dictionary = data
		var parts := field.split(".")
		for part: String in parts.slice(0, -1):
			at = at[part]
		at[parts[-1]] = changes[field]
	_write(JSON.stringify(data, "  "))


func _restore() -> void:
	_write(_original)


func _write(text: String) -> void:
	var file := FileAccess.open(TUNING, FileAccess.WRITE)
	file.store_string(text)
	file.close()
	_tuning.call("reload")


func _body(enemy: Enemy) -> Node2D:
	return enemy.get_node("Body") as Node2D


func _player(enemy: Enemy) -> AnimationPlayer:
	return enemy.get_node("Body/Clips") as AnimationPlayer


## The clip showing on [param enemy].
func _clip(enemy: Enemy) -> StringName:
	return StringName(_player(enemy).current_animation)


## How far through its clip [param enemy] is shown, from 0 to 1.
func _share(enemy: Enemy) -> float:
	var player := _player(enemy)
	return player.current_animation_position / player.current_animation_length


func _glow(enemy: Enemy) -> float:
	return enemy.get_node("Body/EnemyAnimator").call("glow_level")


## The glow [param enemy]'s state calls for.
func _due_glow(enemy: Enemy) -> float:
	if enemy.state() != WIND_UP or not _run_state.call("is_playing"):
		return 0.0
	var ramp: float = _tuning.call("telegraph_glow_ramp")
	return 1.0 if ramp <= 0.0 else minf(enemy.phase_progress() / ramp, 1.0)


## Compares what [param enemy] shows with what its state calls for, on this step, and counts every
## misfit: the clip, how far through a timed one it is, and the glow.
## A state somebody else's step has just put it in, after its own, is drawn from the next step on, and
## so is an enemy that has not had a step yet.
func _watch(enemy: Enemy) -> void:
	var state: int = enemy.state()
	var clip := _clip(enemy)
	if clip == &"" or (state >= HIT_STUN and enemy.phase_progress() == 0.0):
		return
	_watched += 1
	var wanted: Array = []
	var share := enemy.phase_progress()
	if state == KNOCKED_DOWN:
		wanted = DOWN
	elif state == DYING:
		wanted = DEATHS
	elif not _run_state.call("is_playing"):
		wanted = [&"ride" if enemy.is_mounted() else &"idle"]
		share = -1.0
	elif enemy.is_mounted():
		var swinging := state >= WIND_UP and state <= RECOVERY
		wanted = [&"ride_sweep" if swinging else &"ride"]
		share = (float(state - WIND_UP) + share) / 3.0 if swinging else -1.0
	elif TIMED.has(state):
		wanted = [TIMED[state]]
	else:
		wanted = [&"walk" if absf(enemy.velocity().x) >= WALK_MIN_SPEED else &"waiting"]
		share = -1.0
	var fits := clip in wanted and absf(_glow(enemy) - _due_glow(enemy)) < 0.001
	if share >= 0.0:
		fits = fits and absf(_share(enemy) - share) < 0.002
	if not fits:
		_misfits += 1
		if _misfits <= 5:
			print("  misfit: state %d at %.3f shows %s at %.3f, glow %.2f, due %s" % [state,
					enemy.phase_progress(), clip, _share(enemy), _glow(enemy), wanted])
