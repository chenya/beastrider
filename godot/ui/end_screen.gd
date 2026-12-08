extends CanvasLayer
## The stage's end screen: Stage Clear after the final encounter, or Game Over when the hero falls,
## each with the run's score, kills, time and the session best, and the restart hint. Game Over also
## says how far the hero got ("Encounter 3 of 4").
##
## Presentation only: it reacts to [signal RunTracker.stage_cleared] and
## [signal RunTracker.game_over] and uses the values passed with them, calling nothing on
## [code]Run[/code] while they are emitted. The encounter reached comes from the stage, which is
## free to read then: the run ends from the hero's step, never while the stage is acting. The
## restart itself is the [code]Run[/code] autoload's job.

## The title after the final encounter.
const CLEAR_TITLE := "Stage Clear"
## The title when the hero falls.
const OVER_TITLE := "Game Over"
## The hint after Stage Clear.
const CLEAR_HINT := "Press R to play again"
## The hint after Game Over.
const OVER_HINT := "Press R to restart"
## The line after Stage Clear when the boss fell.
const BOSS_LINE := "Ash Warlord defeated"

## The stage whose encounters Game Over counts. Set in the editor.
@export var stage: Stage

@onready var _title: Label = $Box/Title
@onready var _score: Label = $Box/Score
@onready var _kills: Label = $Box/Kills
@onready var _time: Label = $Box/Time
@onready var _best: Label = $Box/Best
@onready var _encounter: Label = $Box/Encounter
@onready var _boss: Label = get_node_or_null(^"Box/Boss")
@onready var _hint: Label = $Box/Hint


func _ready() -> void:
	visible = false
	Run.stage_cleared.connect(_on_stage_cleared)
	Run.game_over.connect(_on_game_over)


func _on_stage_cleared(kills: int, score: int, time: float, best: int, boss: bool) -> void:
	_show(CLEAR_TITLE, CLEAR_HINT, kills, score, time, best)
	_encounter.visible = false
	if _boss != null:
		_boss.text = BOSS_LINE
		_boss.visible = boss


func _on_game_over(kills: int, score: int, _wave: int, best: int, time: float) -> void:
	_show(OVER_TITLE, OVER_HINT, kills, score, time, best)
	var reached: int = maxi(stage.encounters_reached(), 1)
	_encounter.text = "Encounter %d of %d" % [reached, stage.encounter_count()]
	_encounter.visible = true
	if _boss != null:
		_boss.visible = false


func _show(title: String, hint: String, kills: int, score: int, time: float, best: int) -> void:
	_title.text = title
	_score.text = "Score: %d" % score
	_kills.text = "Kills: %d" % kills
	_time.text = "Time: %s" % _clock(time)
	_best.text = "Best this session: %d" % best
	_hint.text = hint
	visible = true


# Whole seconds as minutes and seconds: 83.4 → "1:23".
func _clock(seconds: float) -> String:
	var whole := floori(seconds)
	return "%d:%02d" % [floori(whole / 60.0), whole % 60]
