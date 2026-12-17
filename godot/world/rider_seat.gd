class_name RiderSeat
extends RefCounted
## Puts a rider's painted hips on the beast's painted saddle (M9e), for the hero and the grunt.
##
## Only the rider's [code]Shape[/code] moves, which no clip keys: the rider's [code]Body[/code],
## its feet, its depth and its hurtbox stay where the rules and M8 put them, so a knock-off or a hit
## is unchanged. The beast's [code]Seat[/code] marker rides on its torso, so the hips follow every
## bob, lunge and turn into the sweep. Presentation only: it reads positions, writes nothing back.

## The beast's seat marker, a unique name in the beast's scene.
const SEAT := ^"%Seat"
## The process priority of a rider's body: above the beast body's default of 0, so the beast's
## turn and bob for the frame are in place before the rider sits.
const AFTER_BEAST := 1


## Puts the hips of the rider drawn by [param body] on the seat of [param beast] by moving
## [param shape] only, or back on the rider's own feet when [param beast] is null or has no seat.
## [param hips] is the rider's hips pivot, a child of [param shape].
static func place(body: Node2D, shape: Node2D, hips: Node2D, beast: Beast) -> void:
	var seat: Node2D = null
	if beast != null:
		seat = beast.get_node_or_null(SEAT) as Node2D
	if seat == null:
		shape.position = Vector2.ZERO
		return
	shape.position = body.global_transform.affine_inverse() * seat.global_position - hips.position
