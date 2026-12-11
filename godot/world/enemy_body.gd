extends Silhouette
## An enemy's body, for every kind: a silhouette with an ember rim that flares while the enemy
## winds up, so its attack can be seen coming; it flashes when hit, lies flattened while the spell
## has knocked it down, and fades out when the enemy dies. Riding a beast (M8), it is lifted to the
## saddle, and its rim flares with the beast's through the sweep's wind-up.
##
## Attached to the enemy's [code]Body[/code], never to the enemy itself (a script there would
## replace the Rust class's own [code]ready[/code]). Presentation only: it reads
## [method Enemy.is_winding_up] and [method Enemy.is_knocked_down] each frame and reacts to
## [signal Enemy.died], reading the fade length from the [code]Tuning[/code] autoload.

## The body's scale while the enemy is knocked down: wide and flat, lying on the ground.
const KNOCKED_DOWN_SCALE := Vector2(1.4, 0.35)

var _enemy: Enemy


func _ready() -> void:
	super._ready()
	_enemy = get_parent() as Enemy
	_enemy.died.connect(_on_died)


func _process(delta: float) -> void:
	super._process(delta)
	# Lifted to the saddle while riding a beast (M8).
	position.y = -_enemy.mount_lift()


func _rim_flared() -> bool:
	return _enemy.is_winding_up()


func _extra_scale() -> Vector2:
	return KNOCKED_DOWN_SCALE if _enemy.is_knocked_down() else Vector2.ONE


func _on_died() -> void:
	# Fades the whole enemy (body and bar) on its own node; nothing is asked of the enemy.
	var fade := create_tween()
	fade.tween_property(_enemy, "modulate:a", 0.0, Tuning.death_fade_time())
