extends Label
## A player's score, shown under their kill count during play.
##
## Presentation only: it reads [method RunTracker.player_score] for [member player_index] at
## start-up and after each [signal RunTracker.score_changed], deferred so it calls nothing on
## [code]Run[/code] while the signal is being emitted. Shown once its player has joined. Part of
## release builds.

## The player whose score is shown: 1 or 2.
@export var player_index := 1


func _ready() -> void:
	_show_score()
	Run.score_changed.connect(_on_score_changed)


func _process(_delta: float) -> void:
	# Player 2's label waits for their join.
	visible = Run.is_joined(player_index)


func _on_score_changed(_total: int) -> void:
	_show_score.call_deferred()


func _show_score() -> void:
	text = "Score: %d" % Run.player_score(player_index)
