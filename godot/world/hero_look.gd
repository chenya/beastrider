class_name HeroLook
extends PaintedLook
## Puts the painted hero's look on every painted piece (M9a): its player's tint, each frame, on top
## of the hit flash every painted character has ([PaintedLook]).
##
## A child of the hero's [code]Body[/code]. Both heroes share each piece's material; the tint is the
## shader's instance uniforms, so it is set here on every piece. Presentation only: it reads the
## hero's player index and [code]Tuning[/code] each frame and holds no game state.

## The shader's instance uniforms for the tint.
const TINT_COLOR := &"tint_color"
const TINT_STRENGTH := &"tint_strength"

var _hero: Hero


func _ready() -> void:
	super._ready()
	_hero = get_parent().get_parent() as Hero


func _process(_delta: float) -> void:
	var player := _hero.player_index()
	var colour: Color = Tuning.player_tint_color(player)
	var strength: float = Tuning.player_tint_strength(player)
	for piece: Sprite2D in _pieces:
		piece.set_instance_shader_parameter(TINT_COLOR, colour)
		piece.set_instance_shader_parameter(TINT_STRENGTH, strength)
