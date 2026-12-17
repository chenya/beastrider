class_name WarlordSeams
extends Node
## The cracks and seams of the Ash Warlord's crown and armour (M9d): dark in phase one, lighting up
## through the phase shift, then smouldering steadily until it falls.
##
## Once the body is ready, each listed piece gets a sprite of its seams over its painting, which so
## moves with it. They light the crown and the armour only, never an arm or the polearm, where the
## telegraph's ember glow shows. The colour, strength and pulse come from the [code]Tuning[/code]
## autoload on every step, so F5 shows on the next one. Presentation only.

const SEAM_NAME := &"Seam"
const SEAM_MATERIAL := preload("res://world/warlord_seams.tres")
## One slow dip of the pulse, in seconds.
const PULSE_TIME := 2.4

## The image of each piece's seams, by the piece's pivot under the body. An image has the same
## canvas as its piece.
@export var seams: Dictionary[NodePath, Texture2D] = {}

var _lit: Array[Sprite2D] = []
var _level := 0.0
var _hidden := false


func _ready() -> void:
	# The body takes every sprite it finds when ready for a piece; the seams come after that.
	get_parent().ready.connect(_make_seams, CONNECT_ONE_SHOT)


## Shows the seams as far lit as [param boss] calls for. A boss killed in its phase shift keeps the
## level it had.
func show_level(boss: Boss) -> void:
	var action := boss.mode() as BossAnimSource.BossAction
	if action == BossAnimSource.BossAction.PHASE_SHIFT:
		_level = maxf(_level, boss.mode_progress())
	elif action != BossAnimSource.BossAction.DYING:
		_level = 1.0 if boss.phase() == 2 else 0.0
	_show()


## How far the seams are lit, from 0 to 1, whether or not a flash hides them.
func level() -> float:
	return _level


## Hides the seams while [param hidden], so the white hit flash covers every piece alike.
func set_hidden(hidden: bool) -> void:
	_hidden = hidden
	_show()


func _make_seams() -> void:
	for pivot: NodePath in seams:
		var art := get_parent().get_node(pivot).get_node(NodePath(PaintedLook.ART_NAME)) as Sprite2D
		var seam := Sprite2D.new()
		seam.name = SEAM_NAME
		seam.texture = seams[pivot]
		seam.centered = art.centered
		seam.offset = art.offset
		seam.texture_filter = art.texture_filter
		seam.material = SEAM_MATERIAL
		seam.visible = false
		art.add_child(seam)
		_lit.append(seam)


func _show() -> void:
	var colour: Color = Tuning.boss_seam_color() * Tuning.boss_seam_strength()
	var seconds := float(Engine.get_physics_frames()) / Engine.physics_ticks_per_second
	var dip := 0.5 - 0.5 * cos(seconds / PULSE_TIME * TAU)
	colour.a = _level * (1.0 - Tuning.boss_seam_pulse() * dip)
	for seam: Sprite2D in _lit:
		seam.visible = _level > 0.0 and not _hidden
		seam.self_modulate = colour
