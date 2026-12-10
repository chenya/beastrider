extends ColorRect
## The spell's flash: the whole screen brightens as the cast builds, peaks at the impact, then
## fades.
##
## Presentation only: while any hero casts (either player's, M7), its alpha follows that hero's
## [method Hero.cast_progress]; on [signal Hero.spell_impact] it holds the peak and fades over
## [constant FADE_TIME]. Heroes are found in the players' group each frame, so a hero who joins
## mid-run flashes too. The handler calls nothing back on the hero. It never catches the mouse.
## Its colour is the palette's bone ([code]ui/palette.tres[/code]).

## Alpha at the moment of impact.
const PEAK_ALPHA := 0.85
## Seconds the flash takes to fade after the impact.
const FADE_TIME := 0.35
## The theme type holding the palette's colours.
const PALETTE := &"Palette"
## The Godot group every hero is in (the Rust [code]Team::Players[/code] group).
const PLAYERS_GROUP := &"team_players"

## Player 1's hero, set in the editor; kept so Ashen Stand's wiring stays as it was. Every hero in
## the players' group is followed, this one included.
@export var hero: Hero

# Seconds of fade left after an impact; presentation state only.
var _fade_left := 0.0
# The heroes whose impact signal is connected; presentation wiring only.
var _connected: Array[Hero] = []


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	color = get_theme_color(&"bone", PALETTE)
	modulate.a = 0.0


func _process(delta: float) -> void:
	var casting: Hero = null
	for node: Node in get_tree().get_nodes_in_group(PLAYERS_GROUP):
		if not node is Hero:
			continue
		var each := node as Hero
		if not each in _connected:
			each.spell_impact.connect(_on_spell_impact)
			_connected.append(each)
		if each.is_casting():
			casting = each
	if casting != null:
		modulate.a = casting.cast_progress() * PEAK_ALPHA
	elif _fade_left > 0.0:
		_fade_left = maxf(_fade_left - delta, 0.0)
		modulate.a = PEAK_ALPHA * _fade_left / FADE_TIME
	else:
		modulate.a = 0.0


func _on_spell_impact() -> void:
	_fade_left = FADE_TIME
	modulate.a = PEAK_ALPHA
