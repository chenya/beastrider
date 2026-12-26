extends "res://tools/checks/grunt_check.gd"
## What the beast's checks share, on top of the grunt's: a lone beast rider as the first wave (the
## tuning changed and put back), a riderless beast placed with Shift+F3, a hero climbing on, the
## hero crossing to the beast's other side, and what the beast is showing. Not run by itself; a
## check extends it and overrides [method _run].

## The values of the Rust sweep phase, by value, as [method Beast.sweep_phase] returns them.
enum Sweep { NONE = -1, WIND_UP = 0, ACTIVE = 1, RECOVERY = 2 }
## The beast's clips, by the role the animator gives them.
const IDLE := &"beast_idle"
const STAND := &"beast_stand"
const WALK := &"beast_walk"
const RUN := &"beast_run"
const MARCH := &"beast_march"
const SWEEP_CLIPS: Array[StringName] = [
	&"beast_tail_wind_up", &"beast_tail_sweep", &"beast_tail_recover"]
const FEET := {
	"near": "Shape/Hips/LegNear/ShinNear/FootNear/Art",
	"far": "Shape/Hips/LegFar/ShinFar/FootFar/Art",
}
## A sole's lowest painted pixels, this far above its lowest row, count as the sole, in px.
const SOLE_DEPTH := 1.5

var _soles := {}


## Opens the stage with one beast rider as the first encounter's only wave, and [param changes] to
## the tuning; steps until the grunt has ridden in and waits. Null if it never does.
func _ridden_in(changes := {}) -> Beast:
	var data: Dictionary = JSON.parse_string(_original)
	for field: String in changes:
		var at: Dictionary = data
		var parts := field.split(".")
		for part: String in parts.slice(0, -1):
			at = at[part]
		at[parts[-1]] = changes[field]
	data["stage"]["encounters"][0]["waves"] = [{"grunts": 0, "brutes": 0, "beast_riders": 1}]
	_write(JSON.stringify(data, "  "))
	await _fresh(Vector2(300.0, 560.0))
	while _freeze.call("is_frozen") or _run_state.call("is_cast_frozen"):
		await _step()
	await _steps(2)
	_stage().skip_to_next_encounter()
	for i: int in 60 * 12:
		await _step()
		var rider := _beast_rider()
		if rider != null and rider.is_waiting():
			return rider.ridden_beast()
	_check(false, "the beast rider rode in")
	return null


## The grunt on a beast, if there is one.
func _beast_rider() -> Enemy:
	for enemy: Enemy in _enemies():
		if enemy.is_mounted():
			return enemy
	return null


## Places a riderless beast beside the hero with Shift+F3, on a fresh stage with the tuning
## [param changes]. Null if none came.
func _spare_beast(changes := {}) -> Beast:
	_tune(changes)
	await _fresh(Vector2(300.0, 560.0))
	await _steps(2)
	var key := InputEventKey.new()
	key.physical_keycode = KEY_F3
	key.shift_pressed = true
	key.pressed = true
	Input.parse_input_event(key)
	await _steps(3)
	var release := key.duplicate() as InputEventKey
	release.pressed = false
	Input.parse_input_event(release)
	await _steps(3)
	var found := get_nodes_in_group("beasts")
	_check(found.size() == 1, "Shift+F3 placed a beast")
	return null if found.is_empty() else found[0] as Beast


## Puts the hero beside [param beast] and climbs on; true once it rides.
func _mount(beast: Beast) -> bool:
	_hero().position = beast.position + Vector2(20.0, 0.0)
	await _steps(2)
	await _tap("p1_mount")
	await _steps(2)
	return _hero().is_mounted()


## Moves the hero to [param beast]'s other side, [param distance] px away.
func _cross(beast: Beast, distance := 220.0) -> void:
	var side := -signf(_hero().position.x - beast.position.x)
	_hero().position = Vector2(beast.position.x + side * distance, beast.position.y)


func _beast_player(beast: Beast) -> AnimationPlayer:
	return beast.get_node("Body/Clips") as AnimationPlayer


func _beast_clip(beast: Beast) -> StringName:
	return StringName(_beast_player(beast).current_animation)


func _beast_share(beast: Beast) -> float:
	var player := _beast_player(beast)
	return player.current_animation_position / player.current_animation_length


func _beast_glow(beast: Beast) -> float:
	return beast.get_node("Body/EnemyAnimator").call("glow_level")


## The two ends of each sole of [param beast] in the world, by leg: heel and toe.
func _sole_ends(beast: Beast) -> Dictionary:
	var ends := {}
	for side: String in FEET:
		var art := beast.get_node("Body/" + FEET[side]) as Sprite2D
		var to_world := art.global_transform
		var found: Array[Vector2] = []
		for point: Vector2 in _sole(art.texture):
			found.append(to_world * (point + art.offset))
		ends[side] = found
	return ends


## The left and right end of [param texture]'s sole, in its own pixels.
func _sole(texture: Texture2D) -> Array[Vector2]:
	if _soles.has(texture):
		return _soles[texture]
	var image := texture.get_image()
	var lowest := -1
	for y: int in image.get_height():
		for x: int in image.get_width():
			if image.get_pixel(x, y).a > 0.5:
				lowest = y
				break
	var left := INF
	var right := -INF
	for y: int in range(maxi(0, lowest - int(SOLE_DEPTH)), lowest + 1):
		for x: int in image.get_width():
			if image.get_pixel(x, y).a > 0.5:
				left = minf(left, x)
				right = maxf(right, x + 1.0)
	var ends: Array[Vector2] = [Vector2(left, lowest + 1.0), Vector2(right, lowest + 1.0)]
	_soles[texture] = ends
	return ends
