class_name EnemyVisualConfig
extends Resource
## What [EnemyAnimator] needs to know about one character: everything that differs between painted
## enemies and isn't a picture or a clip (M9b). One [code].tres[/code] per character, beside its
## scene. These values describe the drawing and change only when a clip is redrawn, so they are kept
## with the art and not in the tuning data. Presentation only.

## The character's [AnimationPlayer], from the animator.
@export var player_path: NodePath = ^"../Clips"
## The clip for each role (the [EnemyAnimator] role constants); a role left out falls back to idle.
@export var clips: Dictionary[StringName, StringName] = {}
## The speed, in px/s, at which a planted foot in the walk clip keeps still against the ground.
@export_range(1.0, 1000.0, 0.1, "or_greater") var walk_reference_speed := 100.0
## The same for the run clip, for a fighter that runs.
@export_range(1.0, 1000.0, 0.1, "or_greater") var run_reference_speed := 100.0
## Below this speed along the lane, in px/s, the enemy shuffles instead of striding.
@export_range(0.0, 1000.0, 1.0, "or_greater") var walk_min_speed := 60.0
## The share of the knocked-down clips after which the figure is more than halfway up.
@export_range(0.0, 1.0, 0.01) var rise_from := 0.8
## The pivots under the body whose painting glows while the enemy winds up: the striking limb and
## its weapon.
@export var glow_pieces: Array[NodePath] = []
