extends "res://tools/checks/warlord_check.gd"
## The Ash Warlord's Cleave, Charge and Summon for a recording, in both phases and facing each way.
## With [code]out=[/code] it also saves a picture of a warning at each edge of the screen, and of
## the Summon at the far side of the lane. Nothing is checked; look at the result. Changes the
## tuning file and puts it back.
## Usage: `godot --path godot --write-movie <file>.avi --fixed-fps 30 --disable-vsync
## -s res://tools/checks/warlord_record.gd -- out=<folder>`.

var _shots := ""


func _run() -> void:
	for arg: String in OS.get_cmdline_user_args():
		if arg.begins_with("out="):
			_shots = arg.substr(4).path_join("")
			DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path(_shots))
	await _met({"boss.max_health": 4000})
	for phase: int in [1, 2]:
		if phase == 2:
			_tune({"boss.max_health": 4000})
			await _to_shift()
			await _until_mode(Action.SUMMON)
			_warlord.position.y = 500.0
			while _warlord.mode_progress() < 0.6:
				await _step()
			await _shoot("summon_far_side")
			await _until_mode(Action.DECIDING)
		for way: float in [-1.0, 1.0]:
			_tune(ONLY_CLEAVES.merged({"boss.max_health": 4000}))
			await _until_mode(Action.DECIDING)
			_warlord.position.x = _middle()
			_hero().position = _warlord.position + Vector2(way * 150.0, 0.0)
			await _until_mode(Action.CLEAVE_WIND_UP)
			await _until_mode(Action.DECIDING)
			_tune(ONLY_CHARGES.merged({"boss.max_health": 4000}))
			_warlord.position.x = _middle() - way * 480.0
			_hero().position = _warlord.position + Vector2(way * 560.0, 0.0)
			await _until_mode(Action.CHARGE_WIND_UP)
			while _warlord.mode_progress() < 0.7:
				await _step()
			if phase == 1:
				await _shoot("edge_%s" % ("right" if _warlord.position.x > _middle() else "left"))
			await _until_mode(Action.DECIDING)
	_restore()


func _shoot(shot: String) -> void:
	if _shots == "":
		return
	await RenderingServer.frame_post_draw
	var path := ProjectSettings.globalize_path(_shots + shot + ".png")
	root.get_texture().get_image().save_png(path)
