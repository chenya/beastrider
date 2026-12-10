extends Node2D
## Debug drawing of the hit areas: every fighter's hurtbox (each hero, enemies, training dummies;
## an enemy waiting for a turn in grey), each attack box while its blow can land, and each potion's
## pickup box. Every hero in the world is drawn, so player 2's boxes show too (M7).
##
## Shown and hidden with F2 by the debug overlay. Holds no game state: each frame it is shown, it
## reads the boxes from the Rust classes, which decide every hit. Sits outside the Y-sorted
## [code]World[/code] with a higher [member CanvasItem.z_index], so it is drawn over everything.

## Outline colour of the hero's attack box.
const ATTACK_COLOR := Color(1.0, 0.3, 0.2, 1.0)
## Outline colour of each dummy's hurtbox.
const HURTBOX_COLOR := Color(0.3, 1.0, 0.4, 1.0)
## Outline colour of the hero's hurtbox.
const HERO_HURTBOX_COLOR := Color(0.3, 0.7, 1.0, 1.0)
## Outline colour of each enemy's hurtbox.
const ENEMY_HURTBOX_COLOR := Color(0.9, 0.4, 1.0, 1.0)
## Outline colour of each enemy's hurtbox while it waits for a turn.
const WAITING_HURTBOX_COLOR := Color(0.55, 0.55, 0.6, 1.0)
## Outline colour of each enemy's attack box.
const ENEMY_ATTACK_COLOR := Color(1.0, 0.85, 0.2, 1.0)
## Outline colour of each potion's pickup box.
const POTION_COLOR := Color(1.0, 1.0, 1.0, 1.0)
## Outline width, in pixels.
const LINE_WIDTH := 2.0

## Player 1's hero, set in the editor; every hero in [member world] is drawn, this one included.
@export var hero: Hero
## The node holding the enemies, training dummies and potions. Set in the editor.
@export var world: Node2D


func _process(_delta: float) -> void:
	if visible:
		queue_redraw()


func _draw() -> void:
	for child: Node in world.get_children():
		if child is TrainingDummy:
			_outline((child as TrainingDummy).hurtbox(), HURTBOX_COLOR)
		elif child is Enemy:
			var enemy := child as Enemy
			var color := WAITING_HURTBOX_COLOR if enemy.is_waiting() else ENEMY_HURTBOX_COLOR
			_outline(enemy.hurtbox(), color)
			_outline(enemy.attack_box(), ENEMY_ATTACK_COLOR)
		elif child is Boss:
			var boss := child as Boss
			_outline(boss.hurtbox(), ENEMY_HURTBOX_COLOR)
			_outline(boss.attack_box(), ENEMY_ATTACK_COLOR)
		elif child is Potion:
			_outline((child as Potion).pickup_box(), POTION_COLOR)
		elif child is Hero:
			var each := child as Hero
			_outline(each.hurtbox(), HERO_HURTBOX_COLOR)
			var attack := each.attack_box()
			if attack.has_area():
				_outline(attack, ATTACK_COLOR)


func _outline(box: Rect2, color: Color) -> void:
	if not box.has_area():
		return
	draw_rect(Rect2(to_local(box.position), box.size), color, false, LINE_WIDTH)
