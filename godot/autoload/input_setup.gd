extends Node
## Binds a claimed gamepad to its player's input actions (M7, research R4).
##
## Glue only: which player holds which pad is decided in Rust by the [code]Run[/code] autoload
## (the first player to press a button on a free pad gets it). On
## [signal RunTracker.pad_claimed], and once at start for every pad [code]Run[/code] still holds
## (after the game's first frame), this adds that pad's left stick and D-pad to the player's
## [code]p<n>_left/right/up/down[/code], its bottom face button to [code]p<n>_attack[/code] and
## its right face button to [code]p<n>_magic[/code], each event for that pad's device only, so one
## player's pad never moves the other's hero. Keys stay bound for both players. Holds no game
## state: the Input Map is rebuilt from [code]Run[/code]'s claims.

## How far a stick must be pushed before it counts, as the project's other actions use.
const STICK_DEADZONE := 0.5
## Players that can hold a pad.
const PLAYERS: Array[int] = [1, 2]


func _ready() -> void:
	Run.pad_claimed.connect(_on_pad_claimed)
	for player: int in PLAYERS:
		var device: int = Run.pad_device(player)
		if device >= 0:
			_bind(player, device)


func _on_pad_claimed(player: int, device: int) -> void:
	_bind(player, device)


## Adds [param device]'s stick, D-pad and two face buttons to [param player]'s actions.
func _bind(player: int, device: int) -> void:
	var prefix := "p%d_" % player
	_add(prefix + "left", _motion(device, JOY_AXIS_LEFT_X, -1.0))
	_add(prefix + "left", _button(device, JOY_BUTTON_DPAD_LEFT))
	_add(prefix + "right", _motion(device, JOY_AXIS_LEFT_X, 1.0))
	_add(prefix + "right", _button(device, JOY_BUTTON_DPAD_RIGHT))
	_add(prefix + "up", _motion(device, JOY_AXIS_LEFT_Y, -1.0))
	_add(prefix + "up", _button(device, JOY_BUTTON_DPAD_UP))
	_add(prefix + "down", _motion(device, JOY_AXIS_LEFT_Y, 1.0))
	_add(prefix + "down", _button(device, JOY_BUTTON_DPAD_DOWN))
	_add(prefix + "attack", _button(device, JOY_BUTTON_A))
	_add(prefix + "magic", _button(device, JOY_BUTTON_B))
	_add(prefix + "mount", _button(device, JOY_BUTTON_Y))


## Adds [param event] to [param action] unless it is there already.
func _add(action: String, event: InputEvent) -> void:
	if not InputMap.has_action(action):
		push_error("InputSetup: input action `%s` is missing from the Input Map" % action)
		return
	if InputMap.action_has_event(action, event):
		return
	InputMap.action_add_event(action, event)
	InputMap.action_set_deadzone(action, STICK_DEADZONE)


func _motion(device: int, axis: JoyAxis, direction: float) -> InputEventJoypadMotion:
	var event := InputEventJoypadMotion.new()
	event.device = device
	event.axis = axis
	event.axis_value = direction
	return event


func _button(device: int, button: JoyButton) -> InputEventJoypadButton:
	var event := InputEventJoypadButton.new()
	event.device = device
	event.button_index = button
	return event
