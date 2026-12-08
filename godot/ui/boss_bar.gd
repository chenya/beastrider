extends Control
## The boss's health bar: a long bar at the bottom of the screen with its name, shown while the
## boss is in the fight.
##
## Presentation only: each frame it reads [method Stage.boss] and that boss's
## [method Boss.health] and [method Boss.max_health]; it holds nothing. Part of release builds.

## The name on the bar.
const NAME := "Ash Warlord"

## The stage whose boss the bar shows. Set in the editor.
@export var stage: Stage

@onready var _bar: ProgressBar = $Bar
@onready var _name: Label = $Name


func _ready() -> void:
	_name.text = NAME
	visible = false


func _process(_delta: float) -> void:
	var boss := stage.boss()
	visible = boss != null and boss.dying_progress() == 0.0
	if not visible:
		return
	_bar.max_value = boss.max_health()
	_bar.value = boss.health()
