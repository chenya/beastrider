extends Label
## A player's kill count, shown under their health bar during play.
##
## Presentation only: each frame it reads [method RunTracker.player_kills] for
## [member player_index] from the [code]Run[/code] autoload, shown once that player has joined.
## Part of release builds.

## The player whose kills are shown: 1 or 2.
@export var player_index := 1


func _process(_delta: float) -> void:
	text = "Kills: %d" % Run.player_kills(player_index)
	# Player 2's label waits for their join.
	visible = Run.is_joined(player_index)
