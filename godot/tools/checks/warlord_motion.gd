extends "res://tools/checks/warlord_check.gd"
## The Ash Warlord's feet and cloak: a planted foot keeps still against the ground while it enters,
## walks and backs off; it shuffles when it moves only up and down the lane; the run keeps pace with
## the Charge, also after its speed is changed and reloaded. Also what they follow,
## [code]velocity()[/code] itself: it matches the positions, leaves knockback out and is zero once
## every hero has fallen. The cloak swings as it walks, settles, and holds still in both freezes.
## Changes the tuning file and puts it back.
## Usage: `godot --path godot --fixed-fps 60 --disable-vsync
## -s res://tools/checks/warlord_motion.gd`.

## Each leg's shin, and how much later in the cycle than the near one it is.
const SHINS := {
	"Shape/Hips/LegNear/ShinNear": 0.0, "Shape/Hips/LegFar/ShinFar": 0.5,
}
## The sole, heel and toe from the shin's joint, as in build_warlord_clips.gd.
const SOLE := Vector2(0.0, 60.0)
const ENDS := {"Shape/Hips/LegNear/ShinNear": [-12.0, 0.0, 21.0],
		"Shape/Hips/LegFar/ShinFar": [-17.0, 0.0, 16.0]}
## The share of the walk's cycle a foot is planted, less a little at each end.
const STANCE := [0.02, 0.58]
const MOST_DRIFT := 2.0
const CLOAK_ART := "Shape/Hips/Cloak/Art"
const RUN_SPEED := 900.0


func _run() -> void:
	await _entering()
	await _walking()
	await _backing_off()
	await _in_depth()
	await _running("at today's speed", {})
	await _running("after the speed is changed and reloaded", {"boss.charge.speed": 700})
	await _velocity()
	await _heroes_fallen()
	await _cloak()


func _entering() -> void:
	await _fight()
	await _planted(Action.ENTERING, "entering")


func _walking() -> void:
	await _met(ONLY_CLEAVES)
	_stand_off(700.0)
	await _until_mode(Action.APPROACHING)
	await _planted(Action.APPROACHING, "walking")


func _backing_off() -> void:
	await _met(ONLY_CHARGES)
	_warlord.position.x = _middle()
	_stand_off(200.0)
	await _until_mode(Action.CHARGE_BACK_OFF)
	await _planted(Action.CHARGE_BACK_OFF, "backing off")


## Follows both feet while the Warlord is in [param mode].
func _planted(mode: int, what: String) -> void:
	var from := {}
	var worst := 0.0
	var off_ground := 0.0
	var plants := 0
	var steps := 0
	while _warlord.mode() == mode:
		await _step()
		var share := _boss_share()
		# A clip that blends in is not its own pose yet.
		var held: bool = _freeze.call("is_frozen")
		var striding := absf(_warlord.velocity().x) >= WALK_MIN_SPEED and not held
		steps = steps + 1 if striding else 0
		if _warlord.mode() != mode or steps <= 15:
			from.clear()
			continue
		for shin: String in SHINS:
			var at := fposmod(share + float(SHINS[shin]), 1.0)
			if at < STANCE[0] or at > STANCE[1]:
				from.erase(shin)
				continue
			var place := _piece(shin).global_transform
			var lowest := -INF
			for along: float in ENDS[shin]:
				lowest = maxf(lowest, (place * (SOLE + Vector2(along, 0.0))).y)
			off_ground = maxf(off_ground, absf(lowest - _warlord.global_position.y))
			var sole := (place * SOLE).x
			if not from.has(shin):
				from[shin] = sole
				plants += 1
			worst = maxf(worst, absf(sole - float(from[shin])))
	_check(plants >= 2 and worst <= MOST_DRIFT and off_ground <= MOST_DRIFT,
			"%s, a planted foot drifts %.2f px and leaves the ground line by %.2f at most (%d plants)"
			% [what, worst, off_ground, plants])


func _in_depth() -> void:
	await _met(ONLY_CLEAVES)
	var shuffles := 0
	var strides := 0
	for i: int in 60 * 20:
		var side := signf(_middle() - _warlord.position.x)
		_hero().position.x = _warlord.position.x + side * 160.0
		if _warlord.mode() == Action.DECIDING:
			_hero().position.y = 640.0 if _warlord.position.y < 570.0 else 490.0
		await _step()
		var speed := _warlord.velocity()
		if _warlord.mode() == Action.APPROACHING and absf(speed.x) < WALK_MIN_SPEED:
			shuffles += 1
			strides += 0 if _boss_clip() == &"shuffle" else 1
	_check(shuffles > 20 and strides == 0,
			"moving only in depth, it shuffles (%d steps)" % shuffles)
	_restore()


func _running(when: String, changes: Dictionary) -> void:
	await _met(ONLY_CHARGES.merged(changes))
	var speed: float = changes.get("boss.charge.speed", RUN_SPEED)
	_stand_off(420.0)
	await _until_mode(Action.CHARGING)
	await _steps(3)
	var worst := 0.0
	var steps := 0
	var length := _boss_player().current_animation_length
	var before := _boss_player().current_animation_position
	while true:
		await _step()
		if _warlord.mode() != Action.CHARGING:
			break
		var now := _boss_player().current_animation_position
		if not _freeze.call("is_frozen") and absf(_warlord.velocity().x) > speed - 1.0:
			var moved := fposmod(now - before, length)
			worst = maxf(worst, absf(moved * 60.0 - speed / RUN_SPEED))
			steps += 1
		before = now
	_check(steps > 20 and worst < 0.01, "%s the run keeps pace with the Charge (%d steps)"
			% [when, steps])
	_restore()


func _velocity() -> void:
	await _met({"boss.max_repeat": 1})
	var worst := 0.0
	var moved := 0
	var slid := 0.0
	var still := true
	var last := -1
	var near := false
	var before := _warlord.position
	for i: int in 60 * 30:
		if _warlord.mode() == Action.DECIDING and last != Action.DECIDING:
			near = not near
			_stand_off(170.0 if near else 520.0)
		last = _warlord.mode()
		before = _warlord.position
		await _step()
		if _freeze.call("is_frozen") or _run_state.call("is_cast_frozen"):
			continue
		var went := (_warlord.position - before) * 60.0
		if _warlord.mode() == last:
			worst = maxf(worst, (went - _warlord.velocity()).length())
			moved += 1 if went.length() > 10.0 else 0
	_check(moved > 200 and worst < 1.0, "velocity() matches the positions (%d steps, %.2f px/s off)"
			% [moved, worst])
	await _until_mode(Action.DECIDING)
	for tries: int in 8:
		await _until_mode(Action.DECIDING)
		await _blow()
		if await _until_mode(Action.STUNNED, 4):
			break
	while _freeze.call("is_frozen"):
		await _step()
	before = _warlord.position
	await _step()
	while _warlord.mode() == Action.STUNNED:
		still = still and _warlord.velocity() == Vector2.ZERO
		await _step()
	slid = absf(_warlord.position.x - before.x)
	_check(still and slid > 5.0, "slid %.0f px by a blow, velocity() is zero" % slid)


func _heroes_fallen() -> void:
	await _met(ONLY_CHARGES.merged({"boss.charge.damage": 1000}))
	_stand_off(420.0)
	for i: int in 60 * 20:
		await _step(true)
		if not _run_state.call("is_playing"):
			break
	# The blow's own freeze holds its last step.
	while _freeze.call("is_frozen"):
		await _step(true)
	await _step(true)
	_check(not _run_state.call("is_playing") and _warlord.velocity() == Vector2.ZERO,
			"once every hero has fallen, velocity() is zero")
	_restore()


func _cloak() -> void:
	await _fight()
	await _steps(60)
	var cloak := _piece(CLOAK_ART)
	var trailing := cloak.rotation
	_check(trailing > 0.05, "the cloak trails as it walks in (%.2f)" % trailing)
	_check(await _holds_in_hit_freeze(), "the hit freeze holds the pose and the cloak")
	_check(await _holds_in_cast(), "the cast freeze holds the pose and the cloak")
	_tune({"boss.phase_one.pause_min": 8, "boss.phase_one.pause_max": 8})
	await _until_mode(Action.DECIDING)
	var swung := {}
	for i: int in 60:
		await _step()
		swung[snappedf(cloak.rotation, 0.001)] = true
	await _steps(120)
	_check(swung.size() > 10 and absf(cloak.rotation) < 0.005,
			"it swings on when the Warlord stops, then settles (%.3f)" % cloak.rotation)
	_restore()
