extends "res://tools/checks/grunt_check.gd"
## What the brute checks share, on top of what the grunt's do: a brute to fight, the brute's own
## glowing pieces, and a blow from behind, which its swing cannot answer. Not run by itself; a
## check extends it and overrides [method _run]. The names are its own, as a parent's constants
## cannot be replaced.

const BRUTE_SCENE := "res://world/brute.tscn"
const BRUTE_GLOWING := [
	"Shape/Hips/Torso/ArmNear/Art/Glow", "Shape/Hips/Torso/ArmNear/ForearmNear/Art/Glow",
	"Shape/Hips/Torso/ArmNear/ForearmNear/Club/Art/Glow",
]


func _brute(at: Vector2) -> Enemy:
	var brute := (load(BRUTE_SCENE) as PackedScene).instantiate() as Enemy
	brute.position = at
	_world().add_child(brute)
	return brute


## How many of [param brute]'s three glowing pieces are drawn.
func _glows_shown(brute: Enemy) -> int:
	var count := 0
	for path: String in BRUTE_GLOWING:
		count += 1 if (_body(brute).get_node(path) as Sprite2D).visible else 0
	return count


## Puts the hero behind [param brute], facing it, and presses attack; the blow lands some steps
## later.
func _swing_from_behind(brute: Enemy) -> void:
	var side := -brute.facing_x()
	var at := brute.position + Vector2(60.0 * side, 0.0)
	_hero().position = at
	await _tap("p1_left" if side > 0.0 else "p1_right", 1)
	_hero().position = at
	Input.action_press("p1_attack")
	await _steps(2)
	Input.action_release("p1_attack")


## Presses [param action] as a key would, for what listens to events.
func _press(action: String) -> void:
	for pressed: bool in [true, false]:
		var event := InputEventAction.new()
		event.action = action
		event.pressed = pressed
		Input.parse_input_event(event)
		await process_frame
