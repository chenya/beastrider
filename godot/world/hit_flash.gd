class_name HitFlash
extends Polygon2D
## Flashes a fighter's body when the fighter is hit.
##
## Attached to the fighter's [code]Body[/code], not to the fighter itself: a script on a Rust
## fighter would replace the Rust class's own [code]ready[/code]. Works for every fighter class
## (hero, grunt, brute, training dummy), since each has a [code]was_hit[/code] signal; a body
## whose parent has none (the beast, which cannot be hit) simply never flashes.
## Presentation only: it reacts to the parent's [code]was_hit[/code] and reads the flash length
## from the [code]Tuning[/code] autoload each time. It drives the flash shader on the body's
## [code]Shape[/code] node, whose pieces share that material. A flash length of 0 turns the flash
## off. [Silhouette] extends this.
##
## The body itself stays a [Polygon2D] whose polygon is the fighter's M4b box, made invisible with
## [member CanvasItem.self_modulate]: the hero's Rust [code]ready[/code] reads that polygon's width
## for how far it may walk to the screen edge and where its swing starts, a rule M5a must not
## change. Only the children are seen.

## Name of the shader parameter in [code]flash.gdshader[/code] that blends towards bone.
const FLASH_PARAMETER := &"flash_amount"
## Name of the signal every fighter emits when a blow lands on it.
const WAS_HIT_SIGNAL := &"was_hit"
## Name of the child holding the body's dark pieces and the flash material.
const SHAPE_NODE := ^"Shape"

var _flash_tween: Tween
var _material: ShaderMaterial


func _ready() -> void:
	var shape: CanvasItem = get_node(SHAPE_NODE)
	_material = shape.material
	# The beast (M8) has no was_hit: nothing can hurt it, so its body never flashes.
	if get_parent().has_signal(WAS_HIT_SIGNAL):
		Signal(get_parent(), WAS_HIT_SIGNAL).connect(_on_was_hit)


func _on_was_hit(_direction: float, _strength: float) -> void:
	var flash_time: float = Tuning.flash_time()
	if flash_time <= 0.0:
		return
	if _flash_tween:
		_flash_tween.kill()
	_set_flash(1.0)
	_flash_tween = create_tween()
	_flash_tween.tween_method(_set_flash, 1.0, 0.0, flash_time)


## Sets how far the body flashes toward bone, from 0 to 1; on the [code]Shape[/code] material
## unless overridden (the painted hero sets it on every piece, M9a).
func _set_flash(amount: float) -> void:
	_material.set_shader_parameter(FLASH_PARAMETER, amount)
