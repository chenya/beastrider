extends "res://tools/checks/beast_check.gd"
## Riders on the painted saddle (FR-012 to FR-014, SC-004): in every beast clip and every rider
## clip, facing both ways, the hips of the hero, of player 2's hero and of a grunt stay within 4 px
## of the beast's seat; player 2's hero keeps its blue tint on the beast; a thrown rider is drawn on
## its own feet again, its [code]Shape[/code] back at zero, on the frame after the throw.
## Changes the tuning file (a lone beast rider in the first encounter) and puts it back.
## Usage: `godot --path godot --fixed-fps 60 --disable-vsync -s res://tools/checks/beast_seat.gd`;
## with `-- out=<folder>` it also saves a picture of each rider in each beast clip, facing each way.

## How far the hips may be from the seat, in px.
const LIMIT := 4.0
## How many 60ths of a second to watch the grunt ride for.
const GRUNT_STEPS := 60 * 30
const HIPS := ^"Body/Shape/Hips"
const SHAPE := ^"Body/Shape"
## The size of a picture, and how far above the beast's feet its bottom edge is, in px.
const CUT := Vector2(460.0, 320.0)
const BELOW_FEET := 60.0

## The worst gap seen, and what was seen with it: beast clips, rider clips and facings.
var _worst := 0.0
var _worst_at := ""
var _beast_clips := {}
var _rider_clips := {}
var _facings := {}
var _out := ""
var _shots := {}


func _run() -> void:
	for arg: String in OS.get_cmdline_user_args():
		if arg.begins_with("out="):
			_out = arg.substr(4).path_join("")
	await _grunt_rides()
	await _hero_rides(1)
	await _hero_rides(2)


## A grunt rides in and fights; the hero crosses over every few seconds so the grunt rides and
## sweeps facing both ways. Then it is struck off.
func _grunt_rides() -> void:
	var beast := await _ridden_in()
	if beast == null:
		return
	var rider := _beast_rider()
	_start()
	for i: int in GRUNT_STEPS:
		if i % 480 == 0:
			_cross(beast, 160.0)
		await _step()
		await RenderingServer.frame_post_draw
		if not is_instance_valid(rider) or not rider.is_mounted():
			break
		_measure(rider, beast, _clip(rider))
		_picture("grunt", beast)
	_report("a grunt", rider.is_mounted(), [WALK, STAND] + SWEEP_CLIPS)
	await _grunt_thrown(rider, beast)
	_restore()


## Strikes the grunt off its beast; on the frame after, it is drawn on its own feet.
func _grunt_thrown(rider: Enemy, beast: Beast) -> void:
	for attempt: int in 10:
		_hero().position = rider.position + Vector2(-60.0, 0.0)
		await _tap("p1_right", 1)
		Input.action_press("p1_attack")
		for i: int in 20:
			await _step()
			if i == 1:
				Input.action_release("p1_attack")
			if not rider.is_mounted():
				break
		if not rider.is_mounted():
			break
	if rider.is_mounted():
		_check(false, "the grunt was struck off")
		return
	await RenderingServer.frame_post_draw
	var at := (rider.get_node(SHAPE) as Node2D).position
	_check(at.is_zero_approx() and beast.is_idle(),
			"the grunt, thrown, is drawn on its own feet the frame after (Shape at %s)" % at)


## Player [param player]'s hero climbs on a riderless beast, stands, runs both ways, steps in
## place, moves on a slant and sweeps facing each way; then it is struck off by a grunt.
func _hero_rides(player: int) -> void:
	var beast := await _spare_beast()
	if beast == null:
		return
	var hero := _hero()
	var prefix := "p%d_" % player
	if player == 2:
		await _tap("p2_attack")
		await _steps(40)
		hero = _stage().hero(2)
		if hero == null:
			_check(false, "player 2 joined")
			return
	var who := "player %d's hero" % player
	if not await _climb(hero, beast, prefix):
		_check(false, "%s climbs on" % who)
		return
	var lane: Dictionary = JSON.parse_string(_original)["lane"]
	var middle := hero.get_viewport().get_camera_2d().get_screen_center_position().x
	hero.position = Vector2(middle, (lane["top"] + lane["bottom"]) / 2.0)
	await _steps(3)
	_start()
	var tinted := true
	for ways: Array in [[], ["right"], ["left"], ["up"], [], ["down"], ["right", "down"], [],
			["attack"], [], ["right"], ["attack"], [], ["left"], ["attack"], []]:
		for way: String in ways:
			Input.action_press(prefix + way)
		for i: int in 30:
			hero.refill_health()
			await _step()
			if i == 2:
				Input.action_release(prefix + "attack")
			await RenderingServer.frame_post_draw
			if not hero.is_mounted():
				break
			_measure(hero, beast, _hero_clip(hero))
			_picture("hero%d" % player, beast)
			tinted = tinted and _tinted(hero, player)
		for way: String in ways:
			Input.action_release(prefix + way)
	_report(who, hero.is_mounted(), [STAND, RUN, MARCH] + SWEEP_CLIPS)
	_check(tinted, "%s keeps its player's tint on the beast" % who)
	await _hero_thrown(hero, beast, who)
	_restore()


## A grunt beside the riding [param hero] strikes it off; on the frame after, it is drawn on its
## own feet.
func _hero_thrown(hero: Hero, beast: Beast, who: String) -> void:
	_grunt(hero.position + Vector2(90.0 * hero.facing_x(), 0.0))
	for i: int in 60 * 10:
		hero.refill_health()
		await _step()
		if not hero.is_mounted():
			break
	if hero.is_mounted():
		_check(false, "%s was struck off" % who)
		return
	await RenderingServer.frame_post_draw
	var at := (hero.get_node(SHAPE) as Node2D).position
	_check(at.is_zero_approx() and beast.is_idle(),
			"%s, thrown, is drawn on its own feet the frame after (Shape at %s)" % [who, at])


## Puts [param hero] beside [param beast] and presses its mount; true once it rides.
func _climb(hero: Hero, beast: Beast, prefix: String) -> bool:
	hero.position = beast.position + Vector2(20.0, 0.0)
	await _steps(2)
	await _tap(prefix + "mount")
	await _steps(2)
	return hero.is_mounted()


func _start() -> void:
	_worst = 0.0
	_worst_at = ""
	_beast_clips.clear()
	_rider_clips.clear()
	_facings.clear()


## How far the hips of [param rider] are from [param beast]'s seat, as drawn this frame.
func _measure(rider: Node2D, beast: Beast, rider_clip: StringName) -> void:
	var hips := (rider.get_node(HIPS) as Node2D).global_position
	var seat := (beast.get_node(^"%Seat") as Node2D).global_position
	var gap := hips.distance_to(seat)
	var beast_clip := _beast_clip(beast)
	var facing := "right" if beast.facing_x() > 0.0 else "left"
	_beast_clips[beast_clip] = true
	_rider_clips[rider_clip] = true
	_facings[facing] = true
	if gap > _worst:
		_worst = gap
		_worst_at = "%s under %s, facing %s" % [beast_clip, rider_clip, facing]


## Reports what one rider showed: still on, the worst gap, every expected beast clip and both
## facings.
func _report(who: String, mounted: bool, expected: Array) -> void:
	var missing := expected.filter(func(clip: StringName) -> bool:
		return not _beast_clips.has(clip))
	_check(mounted, "%s stays on the beast while watched" % who)
	_check(_worst <= LIMIT, "%s: hips within %.2f px of the seat (worst in %s)"
			% [who, _worst, _worst_at])
	_check(missing.is_empty() and _facings.size() == 2,
			"%s rode through every beast clip both ways (beast %s; rider %s; missing %s)"
			% [who, ", ".join(_beast_clips.keys()), ", ".join(_rider_clips.keys()), missing])


func _hero_clip(hero: Hero) -> StringName:
	return StringName((hero.get_node(^"Body/HeroAnimator") as AnimationPlayer).current_animation)


## Whether every painted piece of [param hero] carries player [param player]'s tint.
func _tinted(hero: Hero, player: int) -> bool:
	var colour: Color = _tuning.call("player_tint_color", player)
	var strength: float = _tuning.call("player_tint_strength", player)
	for piece: Node in (hero.get_node(SHAPE) as Node).find_children("*", "Sprite2D"):
		var art := piece as Sprite2D
		if art.get_instance_shader_parameter(&"tint_color") != colour \
				or not is_equal_approx(art.get_instance_shader_parameter(&"tint_strength"), strength):
			return false
	return true


## Saves one picture of [param who] in each beast clip, facing each way, when the beast is well
## inside the screen: the sweep's parts halfway through, the loops wherever they are.
func _picture(who: String, beast: Beast) -> void:
	if _out == "" or (_beast_clip(beast) in SWEEP_CLIPS and _beast_share(beast) < 0.5):
		return
	var facing := "right" if beast.facing_x() > 0.0 else "left"
	var key := "%s_%s_%s" % [who, _beast_clip(beast), facing]
	var feet := beast.get_global_transform_with_canvas().origin
	if _shots.has(key) or feet.x < CUT.x / 2.0 or feet.x > 1280.0 - CUT.x / 2.0:
		return
	_shots[key] = true
	var image := root.get_texture().get_image()
	image.get_region(Rect2i(Rect2(feet - Vector2(CUT.x / 2.0, CUT.y - BELOW_FEET), CUT))) \
			.save_png(_out + key + ".png")
