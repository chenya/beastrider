class_name PaintedLook
extends Node
## Puts a painted character's look on every painted piece: the hit flash, when the body asks (M9b).
##
## A child of the character's [code]Body[/code]. Each painted piece is a [Sprite2D] named
## [code]Art[/code] under [code]Shape[/code], drawn with [code]painted_piece.gdshader[/code]
## through a material it shares with every other instance of the same piece; the flash is that
## shader's instance uniform, so it is set here on every piece rather than on the material.
## Knows no character: enemies use it as it is, and [HeroLook] adds the player's tint.
## Presentation only: it holds no game state.

## The name every painted piece's sprite has in the rig.
const ART_NAME := &"Art"
## The node, under the body, that holds the pieces.
const SHAPE_NODE := ^"../Shape"
## The shader's instance uniform that blends towards bone.
const FLASH_AMOUNT := &"flash_amount"

## Every painted piece, in tree order.
var _pieces: Array[Sprite2D] = []


func _ready() -> void:
	_collect(get_node(SHAPE_NODE))
	set_flash(0.0)


## Sets how far every painted piece flashes toward bone, from 0 to 1.
func set_flash(amount: float) -> void:
	for piece: Sprite2D in _pieces:
		piece.set_instance_shader_parameter(FLASH_AMOUNT, amount)


## The painted pieces, for checks.
func pieces() -> Array[Sprite2D]:
	return _pieces


## Adds every [Sprite2D] named [constant ART_NAME] under [param node], at any depth, in tree order.
func _collect(node: Node) -> void:
	for child: Node in node.get_children():
		if child is Sprite2D and child.name == ART_NAME:
			_pieces.append(child as Sprite2D)
		_collect(child)
