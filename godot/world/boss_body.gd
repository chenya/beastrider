extends Silhouette
## The Ash Warlord's body, painted (M9d): the painting carries its own light, so there is no
## silhouette, no flaring rim and no lean. It is posed every physics step by its [EnemyAnimator],
## mirrored to the way the boss faces, and flashed through its [PaintedLook]. From phase two on its
## [WarlordSeams] smoulder. When the boss falls it kneels first and then fades, ending exactly with
## the rules' death time.
##
## Attached to the boss's [code]Body[/code], never to the boss itself (a script there would replace
## the Rust class's own [code]ready[/code]). A world-space rim, [code]look.enemy_world_rim[/code]
## pixels wide and hidden at its default of 0, is the same fallback as the other painted enemies'.
## Presentation only.

## The share of the death after which the fade begins, so the kneeling is seen first.
const FADE_FROM := 0.5

var _boss: Boss

@onready var _look: PaintedLook = $Look
@onready var _animator: EnemyAnimator = $EnemyAnimator
@onready var _seams: WarlordSeams = $Seams


func _ready() -> void:
	super._ready()
	_boss = get_parent() as Boss
	_animator.source = BossAnimSource.new(_boss, _animator.config)


func _process(delta: float) -> void:
	super._process(delta)
	_boss.modulate.a = 1.0 - clampf(inverse_lerp(FADE_FROM, 1.0, _boss.dying_progress()), 0.0, 1.0)


func _pose(delta: float) -> void:
	_animator.pose(delta)
	_seams.show_level(_boss)


func _rim_width() -> float:
	return Tuning.enemy_world_rim()


## The warning is the pose and the glow on the arms and the polearm, not the rim.
func _rim_flared() -> bool:
	return false


func _extra_scale() -> Vector2:
	# Painted facing right; mirrored to face left.
	return Vector2(_boss.facing_x(), 1.0)


func _set_flash(amount: float) -> void:
	_look.set_flash(amount)
	_animator.set_glow_hidden(amount > 0.0)
	_seams.set_hidden(amount > 0.0)
