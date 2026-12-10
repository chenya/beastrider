extends Label
## The invitation for player 2 to join, in their corner of the HUD until they do (M7).
##
## Presentation only: each frame it shows itself while [method RunTracker.is_joined] is false for
## player 2 and hides itself once they have joined; joining itself is the stage's job. It lives
## only on the stage (Ashen Stand is one-player). Part of release builds.

## What it says: player 2's join keys.
const PROMPT := "P2: press Numpad 1 or a gamepad's A to join"
## The player it invites.
const PLAYER := 2


func _ready() -> void:
	text = PROMPT


func _process(_delta: float) -> void:
	visible = not Run.is_joined(PLAYER)
