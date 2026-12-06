extends Silhouette
## The hero's body: a cutout silhouette with a pale bone rim, so the hero stands out in any crowd;
## posed every physics step by its [HeroAnimator] (the fall included), turned to the hero's facing,
## flashed when hit, and blinking while the hero cannot be hit.
##
## Attached to the hero's [code]Body[/code], never to the hero itself (a script there would replace
## the Rust class's own [code]ready[/code]). Presentation only: it reads [method Hero.facing_x] and
## [method Hero.is_invulnerable] each frame, hands the hero to the animator, and reacts to
## [signal Hero.died]. The blink acts on the whole body, rim included.

## Seconds between blinks while the hero cannot be hit.
const BLINK_SECONDS := 0.08

var _hero: Hero
var _blink_time := 0.0
var _fallen := false

@onready var _animator: HeroAnimator = $HeroAnimator


func _ready() -> void:
	super._ready()
	_hero = get_parent() as Hero
	_hero.died.connect(_on_died)


func _process(delta: float) -> void:
	super._process(delta)
	if _fallen or not _hero.is_invulnerable():
		visible = true
		_blink_time = 0.0
		return
	_blink_time += delta
	visible = int(_blink_time / BLINK_SECONDS) % 2 == 0


func _pose(delta: float) -> void:
	_animator.pose(_hero, delta)


func _rim_color() -> Color:
	return Tuning.hero_rim_color()


func _extra_scale() -> Vector2:
	return Vector2(_hero.facing_x(), 1.0)


## The fall itself is the animator's [code]death[/code] clip; here the blink stops for good.
func _on_died() -> void:
	_fallen = true
	visible = true
