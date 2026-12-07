extends Label
## The "GO →" sign: blinks at the right of the screen once an encounter is cleared, until the
## hero has walked on and the camera has followed.
##
## Presentation only: each frame it reads [method Stage.is_go_shown], so when it shows and when it
## hides live in Rust alone; the blink is a fixed rate of its own. Part of release builds.

## How many times a second the sign blinks.
const BLINKS_PER_SECOND := 2.0
## The sign's text.
const TEXT := "GO →"

## The stage whose clears the sign follows. Set in the editor.
@export var stage: Stage


func _ready() -> void:
	text = TEXT
	visible = false


func _process(_delta: float) -> void:
	if not stage.is_go_shown():
		visible = false
		return
	var seconds := Time.get_ticks_msec() / 1000.0
	visible = fmod(seconds * BLINKS_PER_SECOND, 1.0) < 0.5
