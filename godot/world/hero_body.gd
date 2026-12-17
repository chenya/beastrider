extends Silhouette
## The hero's body: a cutout silhouette with its player's rim, so each hero stands out in any crowd
## and the two players' heroes are told apart (player 2's rim is a cold blue, M7); posed every
## physics step by its [HeroAnimator] (the fall and the getting up included), turned to the hero's
## facing, flashed when hit, and blinking while the hero cannot be hit.
##
## Attached to the hero's [code]Body[/code], never to the hero itself (a script there would replace
## the Rust class's own [code]ready[/code]). Presentation only: it reads [method Hero.facing_x],
## [method Hero.is_invulnerable] and [method Hero.player_index] each frame, and its player's
## colours from [code]Tuning[/code] ([code]look.players[/code]), hands the hero to the animator, and
## reacts to [signal Hero.died] and [signal Hero.revived]. The blink acts on the whole body, rim
## included; a fallen hero fades to [code]look.fallen_hero_alpha[/code] once its fall has played.
##
## With painted pieces (M9a) the painting carries its own warm edge, so the world-space rim is a
## fallback, [code]look.hero_world_rim[/code] pixels wide and hidden at its default of 0, and the
## flash and the player's tint go through the body's [HeroLook] to every painted piece.

## Seconds between blinks while the hero cannot be hit.
const BLINK_SECONDS := 0.08
## The node holding the weapon's pieces, whose rim takes the player's weapon tint.
const WEAPON_NODE := ^"Shape/Hips/Torso/ArmFront/ForearmFront/Axe"

var _hero: Hero
## The painted pieces' look; null while the hero is still the M5b silhouette.
var _look: HeroLook
var _blink_time := 0.0
var _fallen := false
## Whether each rim copy (by index) belongs to the weapon.
var _weapon_copy: Array[bool] = []

@onready var _animator: HeroAnimator = $HeroAnimator
@onready var _shape: Node2D = $Shape
@onready var _hips: Node2D = $Shape/Hips


func _ready() -> void:
	super._ready()
	# After the beast's body each frame, so its turn and bob are in place when the hero sits (M9e).
	process_priority = RiderSeat.AFTER_BEAST
	_hero = get_parent() as Hero
	_hero.died.connect(_on_died)
	_hero.revived.connect(_on_revived)
	_look = get_node_or_null(^"HeroLook") as HeroLook
	var weapon := get_node_or_null(WEAPON_NODE)
	for piece: Node2D in _pieces:
		_weapon_copy.append(weapon != null and (piece == weapon or weapon.is_ancestor_of(piece)))


func _process(delta: float) -> void:
	super._process(delta)
	# Lifted to the saddle while riding a beast (M8), and the hips put on its painted seat (M9e).
	position.y = -_hero.mount_lift()
	RiderSeat.place(self, _shape, _hips, _hero.ridden_beast())
	_tint_rim()
	if _fallen:
		visible = true
		_blink_time = 0.0
		modulate.a = Tuning.fallen_hero_alpha() if not _animator.is_falling() else 1.0
		return
	modulate.a = 1.0
	if not _hero.is_invulnerable():
		visible = true
		_blink_time = 0.0
		return
	_blink_time += delta
	visible = int(_blink_time / BLINK_SECONDS) % 2 == 0


func _pose(delta: float) -> void:
	_animator.pose(_hero, delta)


func _rim_color() -> Color:
	return Tuning.player_rim_color(_hero.player_index())


func _rim_width() -> float:
	# The painted hero's world rim is a fallback, off by default (M9a); the silhouette keeps M5a's.
	return Tuning.hero_world_rim() if _look != null else Tuning.rim_width()


func _set_flash(amount: float) -> void:
	if _look != null:
		_look.set_flash(amount)
	else:
		super._set_flash(amount)


func _extra_scale() -> Vector2:
	return Vector2(_hero.facing_x(), 1.0)


## The rim in its player's colours: the body's rim, and the weapon's rim in the weapon tint. The
## silhouette tints the whole rim at once; here each copy carries its own colour instead.
func _tint_rim() -> void:
	var index := _hero.player_index()
	var rim: Color = Tuning.player_rim_color(index)
	var weapon: Color = Tuning.player_weapon_tint(index)
	_rim.modulate = Color.WHITE
	for i: int in _copies.size():
		_set_copy_color(i, weapon if _weapon_copy[i] else rim)


## The fall itself is the animator's [code]death[/code] clip; here the blink stops until the hero
## gets back up.
func _on_died() -> void:
	_fallen = true
	visible = true


## The hero got back up (its encounter was cleared): full opacity, the usual blink while it cannot
## be hit, and the fall played backwards.
func _on_revived() -> void:
	_fallen = false
	modulate.a = 1.0
	_animator.rise()
