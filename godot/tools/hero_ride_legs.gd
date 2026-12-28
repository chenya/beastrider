extends SceneTree
## Hides the hero's far leg while riding and sets its near leg astride the beast (M9e), and saves
## [code]world/hero.tscn[/code].
##
## Run headless:
## [codeblock]
## godot --headless --path godot -s res://tools/hero_ride_legs.gd
## [/codeblock]
## The hero is drawn in front of the beast, so its far leg would show across the beast's flank.
## Every clip gets one key on whether the far leg is drawn: hidden in [code]ride[/code] and
## [code]lean[/code], shown in every other clip, because a clip that does not key it would leave it
## as the last one did. In the riding clips the near thigh and shin are held astride the beast's
## flank, the foot hanging below the saddle, as the grunt's are; their keys are replaced by one key
## each, so the leg does not move between [code]ride[/code] and [code]lean[/code]. The hero's clips
## live in its scene and its rig map cannot be run again, so this small tool does it. It replaces
## what it added before, so it is safe to run again, and it saves nothing if a clip it expects is
## missing. Saving may give a sub-resource a new id; put the old one back before committing, so the
## scene's diff shows only the clips.
## Not part of the game: the release export leaves [code]tools/[/code] out.

const SCENE := "res://world/hero.tscn"
const ANIMATOR := ^"Body/HeroAnimator"
## Whether the far leg is drawn.
const FAR_LEG_SHOWN := "Shape/Hips/LegBack:visible"
## The clips in the saddle.
const RIDING: Array[StringName] = [&"ride", &"lean"]
## The near leg's turns in the saddle: the thigh forward and down the flank, the shin hanging.
const ASTRIDE := {
	"Shape/Hips/LegFront:rotation": -0.75,
	"Shape/Hips/LegFront/ShinFront:rotation": 0.85,
}


func _initialize() -> void:
	var scene := (load(SCENE) as PackedScene).instantiate()
	var animator := scene.get_node(ANIMATOR) as AnimationPlayer
	for clip_name: StringName in RIDING:
		if not animator.has_animation(clip_name):
			push_error("no clip %s in %s" % [clip_name, SCENE])
			scene.free()
			quit(1)
			return
	for clip_name: StringName in animator.get_animation_list():
		var clip := animator.get_animation(clip_name)
		var path := NodePath(FAR_LEG_SHOWN)
		var track := clip.find_track(path, Animation.TYPE_VALUE)
		if track != -1:
			clip.remove_track(track)
		track = clip.add_track(Animation.TYPE_VALUE)
		clip.track_set_path(track, path)
		clip.value_track_set_update_mode(track, Animation.UPDATE_DISCRETE)
		clip.track_insert_key(track, 0.0, clip_name not in RIDING)
		if clip_name in RIDING:
			_hold_astride(clip)
		print("%s: far leg %s" % [clip_name, "hidden" if clip_name in RIDING else "shown"])
	var packed := PackedScene.new()
	var error := packed.pack(scene)
	scene.free()
	if error == OK:
		error = ResourceSaver.save(packed, SCENE)
	if error != OK:
		push_error("cannot save %s: %s" % [SCENE, error_string(error)])
		quit(1)
		return
	print("saved %s" % SCENE)
	quit()


## Replaces a riding clip's keys on the near thigh and shin with one key each, astride.
func _hold_astride(clip: Animation) -> void:
	for path_text: String in ASTRIDE:
		var path := NodePath(path_text)
		var track := clip.find_track(path, Animation.TYPE_VALUE)
		if track == -1:
			track = clip.add_track(Animation.TYPE_VALUE)
			clip.track_set_path(track, path)
		while clip.track_get_key_count(track) > 0:
			clip.track_remove_key(track, 0)
		clip.track_insert_key(track, 0.0, ASTRIDE[path_text])
