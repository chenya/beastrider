class_name HeroLook
extends Node
## Puts the painted hero's per-hero look on every painted piece (M9a): its player's tint, each
## frame, and the hit flash when the body asks.
##
## A child of the hero's [code]Body[/code]. Each painted piece is a [Sprite2D] named
## [code]Art[/code] under [code]Shape[/code], drawn with [code]painted_piece.gdshader[/code]
## through a material it shares with the other hero's same piece; the tint and the flash are that
## shader's instance uniforms, so they are set here on every piece rather than on the material.
## Presentation only: it reads the hero's player index and [code]Tuning[/code] each frame and
## holds no game state.

## The name every painted piece's sprite has in the rig.
const ART_NAME := &"Art"
## The node, under the body, that holds the pieces.
const SHAPE_NODE := ^"../Shape"
## The shader's instance uniforms.
const FLASH_AMOUNT := &"flash_amount"
const TINT_COLOR := &"tint_color"
const TINT_STRENGTH := &"tint_strength"

var _hero: Hero
## Every painted piece, in tree order.
var _pieces: Array[Sprite2D] = []


func _ready() -> void:
	_hero = get_parent().get_parent() as Hero
	_collect(get_node(SHAPE_NODE))
	set_flash(0.0)


func _process(_delta: float) -> void:
	var player := _hero.player_index()
	var colour: Color = Tuning.player_tint_color(player)
	var strength: float = Tuning.player_tint_strength(player)
	for piece: Sprite2D in _pieces:
		piece.set_instance_shader_parameter(TINT_COLOR, colour)
		piece.set_instance_shader_parameter(TINT_STRENGTH, strength)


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
