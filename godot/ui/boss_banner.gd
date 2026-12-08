extends Label
## The boss's name banner: shown at the top of the screen while the boss walks in.
##
## Presentation only: each frame it reads [method Stage.boss] and [method Boss.state]. Part of
## release builds.

## Mirrors the Rust [code]BossStatus[/code] that [method Boss.state] returns, by value.
enum BossStatus {
	ENTERING = 0,
	IDLE = 1,
	ATTACKING = 2,
	STUNNED = 3,
	PHASE_SHIFT = 4,
	SUMMON = 5,
	DYING = 6,
}

## The banner's text.
const NAME := "Ash Warlord"

## The stage whose boss the banner announces. Set in the editor.
@export var stage: Stage


func _ready() -> void:
	text = NAME
	visible = false


func _process(_delta: float) -> void:
	var boss := stage.boss()
	visible = boss != null and (boss.state() as BossStatus) == BossStatus.ENTERING
