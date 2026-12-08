extends Node
## The boss fight's mood: the vignette grows a little stronger while the boss is alive, and is
## back as it was when it falls.
##
## Presentation only: each frame it reads [method Stage.boss] and sets the vignette's strength to
## the [code]look[/code] value plus [method TuningStore.boss_dim] while a living boss is in the
## fight, so F5 applies at once.

## The stage whose boss sets the mood. Set in the editor.
@export var stage: Stage
## The full-screen vignette rectangle (its material holds the strength). Set in the editor.
@export var vignette: ColorRect


func _process(_delta: float) -> void:
	var boss := stage.boss()
	var dim: float = Tuning.boss_dim() if boss != null and boss.dying_progress() == 0.0 else 0.0
	var strength := minf(Tuning.vignette_strength() + dim, 1.0)
	(vignette.material as ShaderMaterial).set_shader_parameter(&"strength", strength)
