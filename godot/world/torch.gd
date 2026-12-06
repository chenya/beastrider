extends Node2D
## A torch standing in the lane: a dark brazier, a flame, and a warm light that flickers gently,
## lighting the ground and the rims of fighters near it.
##
## Presentation only: each frame it reads the torch values from the [code]Tuning[/code] autoload
## and moves its light's energy and its flame's size by smoothed noise, so the flicker never
## strobes. Its own clock and noise seed are its only state. Its origin is at its base and it sits
## in the Y-sorted world, so fighters pass in front of it or behind it by depth, as they did with
## M1's pillars; it has no collision, as they had none.

## How far the light reaches from the flame, in pixels.
const TORCH_REACH := 360.0
## How much the flame's size follows the flicker, as a fraction of its size.
const FLAME_SWAY := 0.15
## The noise's frequency per sample; with the clock scaled by the flicker speed, sets how smooth
## the flicker is.
const NOISE_FREQUENCY := 0.5

var _noise := FastNoiseLite.new()
var _clock := 0.0

@onready var _light: PointLight2D = $Light
@onready var _flame: Polygon2D = $Flame


func _ready() -> void:
	_noise.noise_type = FastNoiseLite.TYPE_SIMPLEX_SMOOTH
	_noise.frequency = NOISE_FREQUENCY
	_noise.seed = int(get_instance_id() % 100000)
	var texture_width := float(_light.texture.get_width())
	if texture_width > 0.0:
		_light.texture_scale = TORCH_REACH * 2.0 / texture_width


func _process(delta: float) -> void:
	_clock += delta
	var flicker: float = _noise.get_noise_1d(_clock * Tuning.torch_flicker_speed())
	_light.energy = Tuning.torch_energy() * (1.0 + Tuning.torch_flicker() * flicker)
	_light.color = Tuning.torch_color()
	_flame.scale = Vector2.ONE * (1.0 + FLAME_SWAY * flicker)
