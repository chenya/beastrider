//! Loading and checking the project-wide tuning data file.
//!
//! Every tunable value lives in [`TUNING_PATH`], never in code (constitution, Principle IV).
//! A missing or invalid value is an error, never a silent fallback. Reading the file
//! ([`read_raw_tuning`]) is kept apart from checking it ([`validate`]), so the rules are plain
//! functions tested without the engine. The current values are held by
//! [`TuningStore`](crate::tuning_store::TuningStore). The file format is described in
//! `specs/006-m4a-waves-and-brute/contracts/tuning-data.md`, with the drop chances and the
//! `potions` and `magic` sections added in `specs/007-m4b-ashen-stand/contracts/tuning-data.md`
//! the `look` section in `specs/008-m5a-the-mood/contracts/tuning-data.md`, the `animation`
//! section in `specs/009-m5b-the-hero/contracts/tuning-data.md`, and the `stage` section in
//! `specs/010-m6a-the-stage/contracts/tuning-data.md`.
//!
//! The hero and every enemy kind use the same key names, each in its own section with a nested
//! `attack` object, and one reader handles them all, so their values cannot drift apart. The wave
//! list is the one value that is not a fixed set of numbers, so it is checked into its own
//! [`WaveTuning`]; everything else stays in the `Copy` [`TuningValues`] that fighters read every
//! tick.

use std::fmt;

use godot::classes::Json;
use godot::classes::file_access::ModeFlags;
use godot::global::Error as GodotError;
use godot::prelude::*;
use godot::tools::GFile;

use crate::enemy::EnemyKind;
use crate::magic::SpellDamageMode;
use crate::player::{MAX_PLAYERS, PlayerId};

/// Godot path of the tuning data file. This is a file location, not a tuning value.
pub const TUNING_PATH: &str = "res://data/tuning.json";

/// Section holding the hero: its movement, health, hurtbox, stun, invulnerability and attack.
const HERO_SECTION: &str = "hero";
/// Section holding one section per enemy kind.
const ENEMIES_SECTION: &str = "enemies";
/// Section holding the training dummy's hurtbox.
const DUMMY_SECTION: &str = "dummy";
/// Section holding the lane's limits and the depth tolerance shared by every attacker.
const LANE_SECTION: &str = "lane";
/// Section holding the hit effects shared by every blow: freeze, flash and shake.
const EFFECTS_SECTION: &str = "effects";
/// Section holding the run's pacing: the death fade.
const RUN_SECTION: &str = "run";
/// Section holding the wave list and how waves grow, enter and pause.
const WAVES_SECTION: &str = "waves";
/// Section holding how a crowd of enemies takes turns and keeps apart.
const CROWD_SECTION: &str = "crowd";
/// Section holding the potions' values.
const POTIONS_SECTION: &str = "potions";
/// Section holding the magic meter's and the spell's values.
const MAGIC_SECTION: &str = "magic";
/// Section holding the look's values: sky, landforms, light, rims, vignette and potion glow.
const LOOK_SECTION: &str = "look";
/// Section holding the hero's animation values: stride, breathing and blend.
const ANIMATION_SECTION: &str = "animation";
/// `animation.stride_length`.
const STRIDE_LENGTH_KEY: &str = "stride_length";
/// `animation.breath_rate`.
const BREATH_RATE_KEY: &str = "breath_rate";
/// `animation.blend_time`.
const BLEND_TIME_KEY: &str = "blend_time";

/// Section holding the stage: its length, the camera, and the encounters along it.
const STAGE_SECTION: &str = "stage";
/// Keys inside [`STAGE_SECTION`].
const STAGE_LENGTH_KEY: &str = "stage_length";
const CAMERA_LEAD_KEY: &str = "camera_lead";
const CAMERA_SMOOTHING_KEY: &str = "camera_smoothing";
const POTION_DESPAWN_MARGIN_KEY: &str = "potion_despawn_margin";
const GO_SIGN_DISTANCE_KEY: &str = "go_sign_distance";
const ENCOUNTERS_KEY: &str = "encounters";
/// Keys inside each entry of `stage.encounters`.
const ENCOUNTER_X_KEY: &str = "x";
const ENCOUNTER_WAVES_KEY: &str = "waves";
const ENCOUNTER_KIND_KEY: &str = "kind";
/// The values of `stage.encounters[i].kind`.
const KIND_WAVES: &str = "waves";
const KIND_BOSS: &str = "boss";

/// Section holding the boss: the Ash Warlord's values (M6b).
const BOSS_SECTION: &str = "boss";
/// The two-player values (M7).
const COOP_SECTION: &str = "coop";
const EXTRA_BRUTES_EVERY_N_WAVES_KEY: &str = "extra_brutes_every_n_waves";
const EXTRA_ATTACK_TOKENS_KEY: &str = "extra_attack_tokens";
const BOSS_HEALTH_MULTIPLIER_KEY: &str = "boss_health_multiplier";
const REVIVE_HEALTH_SHARE_KEY: &str = "revive_health_share";
/// `crowd.target_switch_margin` (M7).
const TARGET_SWITCH_MARGIN_KEY: &str = "target_switch_margin";

/// Section holding the beast's values (M8).
const BEAST_SECTION: &str = "beast";
/// Keys inside [`BEAST_SECTION`].
const BODY_WIDTH_KEY: &str = "body_width";
const BODY_HEIGHT_KEY: &str = "body_height";
const GRUNT_SPEEDS_KEY: &str = "grunt_speeds";
const HERO_SPEEDS_KEY: &str = "hero_speeds";
const TAIL_KEY: &str = "tail";
const TAIL_BY_HERO_KEY: &str = "tail_by_hero";
const MOUNT_REACH_KEY: &str = "mount_reach";
const MOUNT_DEPTH_TOLERANCE_KEY: &str = "mount_depth_tolerance";
const DEPTH_OFFSET_KEY: &str = "depth_offset";
const SADDLE_HEIGHT_KEY: &str = "saddle_height";
const DESPAWN_MARGIN_KEY: &str = "despawn_margin";
const BOB_AMOUNT_KEY: &str = "bob_amount";
/// A wave entry's grunts that enter riding a beast (M8); absent means 0.
const BEAST_RIDERS_KEY: &str = "beast_riders";
/// `look.players` and its entries' keys (M7).
const PLAYERS_KEY: &str = "players";
const RIM_COLOR_KEY: &str = "rim_color";
const WEAPON_TINT_KEY: &str = "weapon_tint";
/// `look.players` entries' optional tint keys (M9a).
const TINT_COLOR_KEY: &str = "tint_color";
const TINT_STRENGTH_KEY: &str = "tint_strength";
/// A player's tint when the file leaves `tint_color` out: white, which a strength of 0 ignores.
const DEFAULT_TINT_COLOR: Rgb = Rgb {
    r: 1.0,
    g: 1.0,
    b: 1.0,
};
/// Keys inside [`BOSS_SECTION`] (it also uses the fighters' size, speed and resistance keys).
const ENTRY_SPEED_KEY: &str = "entry_speed";
const CLOSE_RANGE_KEY: &str = "close_range";
const APPROACH_MAX_TIME_KEY: &str = "approach_max_time";
const PHASE_THRESHOLD_KEY: &str = "phase_threshold";
const MAX_REPEAT_KEY: &str = "max_repeat";
const STUN_TIME_KEY: &str = "stun_time";
const STAGGER_GUARD_TIME_KEY: &str = "stagger_guard_time";
const PHASE_SHIFT_TIME_KEY: &str = "phase_shift_time";
const SUMMON_TIME_KEY: &str = "summon_time";
const SUMMON_COUNT_KEY: &str = "summon_count";
const DEATH_TIME_KEY: &str = "death_time";
const BEAT_TIME_KEY: &str = "beat_time";
const CLEAVE_KEY: &str = "cleave";
const CHARGE_KEY: &str = "charge";
const PHASE_ONE_KEY: &str = "phase_one";
const PHASE_TWO_KEY: &str = "phase_two";
/// Keys inside `boss.charge`.
const BACK_OFF_SPEED_KEY: &str = "back_off_speed";
const ALIGN_SPEED_KEY: &str = "align_speed";
const ALIGN_MAX_TIME_KEY: &str = "align_max_time";
const REACTION_MARGIN_KEY: &str = "reaction_margin";
const SPEED_KEY: &str = "speed";
/// Keys inside `boss.phase_one` and `boss.phase_two`.
const CLEAVE_WEIGHT_KEY: &str = "cleave_weight";
const CHARGE_WEIGHT_KEY: &str = "charge_weight";
const PAUSE_MIN_KEY: &str = "pause_min";
const PAUSE_MAX_KEY: &str = "pause_max";

/// Key of the attack object nested in each fighter's section.
const ATTACK_KEY: &str = "attack";

/// Keys inside a fighter's section (the hero's or an enemy kind's).
const HORIZONTAL_SPEED_KEY: &str = "horizontal_speed";
const VERTICAL_SPEED_KEY: &str = "vertical_speed";
const MAX_HEALTH_KEY: &str = "max_health";
const HURTBOX_WIDTH_KEY: &str = "hurtbox_width";
const HURTBOX_HEIGHT_KEY: &str = "hurtbox_height";
const HIT_STUN_TIME_KEY: &str = "hit_stun_time";
const INVULNERABILITY_TIME_KEY: &str = "invulnerability_time";

/// Keys only an enemy kind's section has.
const KNOCKBACK_RESISTANCE_KEY: &str = "knockback_resistance";
const INTERRUPTIBLE_KEY: &str = "interruptible";
const ATTACK_TOKEN_COST_KEY: &str = "attack_token_cost";
const POINTS_KEY: &str = "points";
const DROP_CHANCE_KEY: &str = "drop_chance";

/// Keys inside a fighter's `attack` object.
const WIND_UP_TIME_KEY: &str = "wind_up_time";
const ACTIVE_TIME_KEY: &str = "active_time";
const RECOVERY_TIME_KEY: &str = "recovery_time";
const REACH_KEY: &str = "reach";
const ATTACK_HEIGHT_KEY: &str = "height";
const DAMAGE_KEY: &str = "damage";
const KNOCKBACK_DISTANCE_KEY: &str = "knockback_distance";
const KNOCKBACK_TIME_KEY: &str = "knockback_time";

/// Keys inside [`LANE_SECTION`].
const LANE_TOP_KEY: &str = "top";
const LANE_BOTTOM_KEY: &str = "bottom";
const DEPTH_TOLERANCE_KEY: &str = "depth_tolerance";

/// Keys inside [`EFFECTS_SECTION`].
const HIT_STOP_TIME_KEY: &str = "hit_stop_time";
const FLASH_TIME_KEY: &str = "flash_time";
const SHAKE_STRENGTH_KEY: &str = "shake_strength";
const SHAKE_TIME_KEY: &str = "shake_time";

/// Keys inside [`RUN_SECTION`].
const DEATH_FADE_TIME_KEY: &str = "death_fade_time";

/// Keys inside [`WAVES_SECTION`] and its list entries.
const LIST_KEY: &str = "list";
const GRUNTS_KEY: &str = "grunts";
const BRUTES_KEY: &str = "brutes";
const EXTRA_GRUNTS_PER_WAVE_KEY: &str = "extra_grunts_per_wave";
const BRUTE_EVERY_WAVES_KEY: &str = "brute_every_waves";
const SPAWN_INTERVAL_KEY: &str = "spawn_interval";
const BREATHER_TIME_KEY: &str = "breather_time";
const BANNER_TIME_KEY: &str = "banner_time";
const MAX_ON_SCREEN_KEY: &str = "max_on_screen";

/// Keys inside [`CROWD_SECTION`].
const MAX_ATTACK_TOKENS_KEY: &str = "max_attack_tokens";
const WAITING_DISTANCE_KEY: &str = "waiting_distance";
const DRIFT_SPEED_KEY: &str = "drift_speed";
const SEPARATION_RADIUS_KEY: &str = "separation_radius";
const MAX_WAIT_TIME_KEY: &str = "max_wait_time";

// Keys of the `potions` section.
const HEALTH_ODDS_KEY: &str = "health_odds";
const LIFETIME_KEY: &str = "lifetime";
const BLINK_TIME_KEY: &str = "blink_time";
const HEAL_AMOUNT_KEY: &str = "heal_amount";
const WIDTH_KEY: &str = "width";
const HEIGHT_KEY: &str = "height";

// Keys of the `magic` section.
const MAX_CHARGES_KEY: &str = "max_charges";
const DAMAGE_MODE_KEY: &str = "damage_mode";
const DAMAGE_PER_CHARGE_KEY: &str = "damage_per_charge";
const FLAT_DAMAGE_KEY: &str = "flat_damage";
const CAST_TIME_KEY: &str = "cast_time";
const KNOCKDOWN_TIME_KEY: &str = "knockdown_time";
const KNOCKDOWN_PUSH_DISTANCE_KEY: &str = "knockdown_push_distance";
const KNOCKDOWN_PUSH_TIME_KEY: &str = "knockdown_push_time";

/// `magic.damage_mode` for [`SpellDamageMode::PerCharge`].
const PER_CHARGE_MODE: &str = "per_charge";
/// `magic.damage_mode` for [`SpellDamageMode::Flat`].
const FLAT_MODE: &str = "flat";

/// Why the tuning data could not be used. Every message names the file and the problem, and
/// the field path where there is one, so the owner can fix the file without reading code.
#[derive(Debug, Clone, PartialEq)]
pub enum TuningError {
    /// The file is missing or cannot be read.
    Unreadable { path: String, reason: String },
    /// The file is not valid JSON.
    InvalidJson {
        path: String,
        line: i32,
        message: String,
    },
    /// A required section or field is absent.
    MissingField { path: String, field: String },
    /// A section or field is present but has an unusable value.
    InvalidValue {
        path: String,
        field: String,
        value: String,
        reason: String,
    },
}

impl fmt::Display for TuningError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable { path, reason } => write!(f, "cannot read {path}: {reason}"),
            Self::InvalidJson {
                path,
                line,
                message,
            } => {
                write!(f, "{path} is not valid JSON (line {line}): {message}")
            }
            Self::MissingField { path, field } => write!(f, "{path}: missing field `{field}`"),
            Self::InvalidValue {
                path,
                field,
                value,
                reason,
            } => {
                write!(
                    f,
                    "{path}: field `{field}` has invalid value {value} ({reason})"
                )
            }
        }
    }
}

impl TuningError {
    /// Where the problem is: the dotted field path (`lane.top`), or the file path when the whole
    /// file is unusable. Shown to the owner next to [`reason`](Self::reason).
    pub fn field(&self) -> &str {
        match self {
            Self::Unreadable { path, .. } | Self::InvalidJson { path, .. } => path,
            Self::MissingField { field, .. } | Self::InvalidValue { field, .. } => field,
        }
    }

    /// Why the value or file was rejected, including the bad value where there is one, without
    /// repeating the file or field.
    pub fn reason(&self) -> String {
        match self {
            Self::Unreadable { reason, .. } => format!("cannot be read: {reason}"),
            Self::InvalidJson { line, message, .. } => {
                format!("not valid JSON (line {line}): {message}")
            }
            Self::MissingField { .. } => "missing".to_string(),
            Self::InvalidValue { value, reason, .. } => format!("{reason}, got {value}"),
        }
    }
}

impl std::error::Error for TuningError {}

/// One fighter's `attack` object as read from the file, before any rule is applied.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RawAttack {
    /// `wind_up_time`, in seconds.
    pub wind_up_time: f64,
    /// `active_time`, in seconds.
    pub active_time: f64,
    /// `recovery_time`, in seconds.
    pub recovery_time: f64,
    /// `reach`, in pixels in front of the body.
    pub reach: f64,
    /// `height`, in pixels above the feet.
    pub height: f64,
    /// `damage`, in health points.
    pub damage: f64,
    /// `knockback_distance`, in pixels.
    pub knockback_distance: f64,
    /// `knockback_time`, in seconds.
    pub knockback_time: f64,
}

/// The keys the hero and every enemy kind share, as read from the file.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RawFighter {
    /// `horizontal_speed`, in pixels per second.
    pub horizontal_speed: f64,
    /// `vertical_speed`, in pixels per second.
    pub vertical_speed: f64,
    /// `max_health`, in health points.
    pub max_health: f64,
    /// `hurtbox_width`, in pixels.
    pub hurtbox_width: f64,
    /// `hurtbox_height`, in pixels above the feet.
    pub hurtbox_height: f64,
    /// `hit_stun_time`, in seconds.
    pub hit_stun_time: f64,
    /// The nested `attack` object.
    pub attack: RawAttack,
}

/// A value that must be `true` or `false`, as read from the file.
#[derive(Debug, Clone, PartialEq)]
pub enum RawFlag {
    /// A JSON boolean.
    Bool(bool),
    /// Anything else, as it reads in the file, so the rejection can show it.
    NotBool(String),
}

/// One enemy kind's section (`enemies.grunt` or `enemies.brute`), as read from the file.
#[derive(Debug, Clone, PartialEq)]
pub struct RawEnemy {
    /// The keys shared with the hero.
    pub fighter: RawFighter,
    /// `knockback_resistance`, a fraction.
    pub knockback_resistance: f64,
    /// `interruptible`.
    pub interruptible: RawFlag,
    /// `attack_token_cost`, in tokens.
    pub attack_token_cost: f64,
    /// `points`, added to the score per kill.
    pub points: f64,
    /// `drop_chance`, a fraction.
    pub drop_chance: f64,
}

/// One entry of `waves.list`, as read from the file.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RawWave {
    /// `grunts`.
    pub grunts: f64,
    /// `brutes`.
    pub brutes: f64,
    /// `beast_riders`; 0 when absent.
    pub beast_riders: f64,
}

/// `waves.list` as read from the file.
#[derive(Debug, Clone, PartialEq)]
pub enum RawList {
    /// A JSON array of wave objects.
    Entries(Vec<RawWave>),
    /// Anything else, as it reads in the file, so the rejection can show it.
    NotArray(String),
}

/// The `waves` section, as read from the file.
#[derive(Debug, Clone, PartialEq)]
pub struct RawWaves {
    /// `list`.
    pub list: RawList,
    /// `extra_grunts_per_wave`.
    pub extra_grunts_per_wave: f64,
    /// `brute_every_waves`.
    pub brute_every_waves: f64,
    /// `spawn_interval`, in seconds.
    pub spawn_interval: f64,
    /// `breather_time`, in seconds.
    pub breather_time: f64,
    /// `banner_time`, in seconds.
    pub banner_time: f64,
    /// `max_on_screen`.
    pub max_on_screen: f64,
}

/// The `crowd` section, as read from the file.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RawCrowd {
    /// `max_attack_tokens`.
    pub max_attack_tokens: f64,
    /// `waiting_distance`, in pixels.
    pub waiting_distance: f64,
    /// `drift_speed`, in pixels per second.
    pub drift_speed: f64,
    /// `separation_radius`, in pixels.
    pub separation_radius: f64,
    /// `max_wait_time`, in seconds.
    pub max_wait_time: f64,
    /// `target_switch_margin`, in pixels.
    pub target_switch_margin: f64,
}

/// The `coop` section, as read from the file.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RawCoop {
    /// `extra_grunts_per_wave`.
    pub extra_grunts_per_wave: f64,
    /// `extra_brutes_every_n_waves`.
    pub extra_brutes_every_n_waves: f64,
    /// `extra_attack_tokens`.
    pub extra_attack_tokens: f64,
    /// `boss_health_multiplier`.
    pub boss_health_multiplier: f64,
    /// `revive_health_share`, a fraction of the maximum.
    pub revive_health_share: f64,
}

/// A pair of walk speeds (`beast.grunt_speeds`, `beast.hero_speeds`), as read from the file.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RawSpeeds {
    /// `horizontal_speed`, in pixels per second.
    pub horizontal_speed: f64,
    /// `vertical_speed`, in pixels per second.
    pub vertical_speed: f64,
}

/// `beast.tail_by_hero`, as read from the file.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RawTailHit {
    /// `wind_up_time`, in seconds.
    pub wind_up_time: f64,
    /// `active_time`, in seconds.
    pub active_time: f64,
    /// `recovery_time`, in seconds.
    pub recovery_time: f64,
    /// `damage`, in health points.
    pub damage: f64,
    /// `knockback_distance`, in pixels.
    pub knockback_distance: f64,
    /// `knockback_time`, in seconds.
    pub knockback_time: f64,
}

/// The `beast` section, as read from the file.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RawBeast {
    /// `body_width`, in pixels.
    pub body_width: f64,
    /// `body_height`, in pixels.
    pub body_height: f64,
    /// `grunt_speeds`.
    pub grunt_speeds: RawSpeeds,
    /// `hero_speeds`.
    pub hero_speeds: RawSpeeds,
    /// `tail`, without its `depth_tolerance`.
    pub tail: RawAttack,
    /// `tail.depth_tolerance`, in pixels of feet height.
    pub tail_depth_tolerance: f64,
    /// `tail_by_hero`.
    pub tail_by_hero: RawTailHit,
    /// `mount_reach`, in pixels.
    pub mount_reach: f64,
    /// `mount_depth_tolerance`, in pixels.
    pub mount_depth_tolerance: f64,
    /// `depth_offset`, in pixels.
    pub depth_offset: f64,
    /// `saddle_height`, in pixels.
    pub saddle_height: f64,
    /// `despawn_margin`, in pixels.
    pub despawn_margin: f64,
    /// `bob_amount`, in pixels.
    pub bob_amount: f64,
}

/// One entry of `look.players`, as read from the file.
#[derive(Debug, Clone, PartialEq)]
pub struct RawPlayerLook {
    /// `rim_color`.
    pub rim_color: RawText,
    /// `weapon_tint`.
    pub weapon_tint: RawText,
    /// `tint_color`, absent → white (M9a).
    pub tint_color: Option<RawText>,
    /// `tint_strength`, absent → 0 (M9a).
    pub tint_strength: Option<f64>,
}

/// `look.players` as read from the file.
#[derive(Debug, Clone, PartialEq)]
pub enum RawPlayerLooks {
    /// A JSON array of entries.
    Entries(Vec<RawPlayerLook>),
    /// Anything else, as it reads in the file.
    NotArray(String),
}

/// The `potions` section, as read from the file.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RawPotions {
    /// `health_odds`, a fraction.
    pub health_odds: f64,
    /// `lifetime`, in seconds.
    pub lifetime: f64,
    /// `blink_time`, in seconds.
    pub blink_time: f64,
    /// `heal_amount`, in health points.
    pub heal_amount: f64,
    /// `width`, in pixels.
    pub width: f64,
    /// `height`, in pixels.
    pub height: f64,
}

/// A value that must be one of a few words, as read from the file.
#[derive(Debug, Clone, PartialEq)]
pub enum RawText {
    /// A JSON string.
    Text(String),
    /// Anything else, as it reads in the file, so the rejection can show it.
    NotText(String),
}

/// The `magic` section, as read from the file.
#[derive(Debug, Clone, PartialEq)]
pub struct RawMagic {
    /// `max_charges`.
    pub max_charges: f64,
    /// `damage_mode`.
    pub damage_mode: RawText,
    /// `damage_per_charge`, in health points.
    pub damage_per_charge: f64,
    /// `flat_damage`, in health points.
    pub flat_damage: f64,
    /// `cast_time`, in seconds.
    pub cast_time: f64,
    /// `knockdown_time`, in seconds.
    pub knockdown_time: f64,
    /// `knockdown_push_distance`, in pixels.
    pub knockdown_push_distance: f64,
    /// `knockdown_push_time`, in seconds.
    pub knockdown_push_time: f64,
}

/// Every tuning value as read from the file, before any rule is applied. Only [`validate`]
/// turns them into values the game may use.
#[derive(Debug, Clone, PartialEq)]
pub struct RawTuning {
    /// The `hero` section, without `invulnerability_time`.
    pub hero: RawFighter,
    /// `hero.invulnerability_time`, in seconds.
    pub invulnerability_time: f64,
    /// The `enemies.grunt` section.
    pub grunt: RawEnemy,
    /// The `enemies.brute` section.
    pub brute: RawEnemy,
    /// `dummy.hurtbox_width`, in pixels.
    pub dummy_hurtbox_width: f64,
    /// `dummy.hurtbox_height`, in pixels above the feet.
    pub dummy_hurtbox_height: f64,
    /// `lane.top`, in pixels from the top of the screen.
    pub lane_top: f64,
    /// `lane.bottom`, in pixels from the top of the screen.
    pub lane_bottom: f64,
    /// `lane.depth_tolerance`, in pixels of feet height.
    pub depth_tolerance: f64,
    /// `effects.hit_stop_time`, in seconds.
    pub hit_stop_time: f64,
    /// `effects.flash_time`, in seconds.
    pub flash_time: f64,
    /// `effects.shake_strength`, in pixels.
    pub shake_strength: f64,
    /// `effects.shake_time`, in seconds.
    pub shake_time: f64,
    /// `run.death_fade_time`, in seconds.
    pub death_fade_time: f64,
    /// The `waves` section.
    pub waves: RawWaves,
    /// The `crowd` section.
    pub crowd: RawCrowd,
    /// The `potions` section.
    pub potions: RawPotions,
    /// The `magic` section.
    pub magic: RawMagic,
    /// The `look` section.
    pub look: RawLook,
    /// The `animation` section.
    pub animation: RawAnimation,
    /// The `stage` section.
    pub stage: RawStage,
    /// The `boss` section.
    pub boss: RawBoss,
    /// The `coop` section.
    pub coop: RawCoop,
    /// `look.players`.
    pub player_looks: RawPlayerLooks,
    /// The `beast` section.
    pub beast: RawBeast,
}

/// The `animation` section, as read from the file.
#[derive(Debug, Clone, PartialEq)]
pub struct RawAnimation {
    /// `animation.stride_length`, in pixels per step.
    pub stride_length: f64,
    /// `animation.breath_rate`, in breaths per second.
    pub breath_rate: f64,
    /// `animation.blend_time`, in seconds.
    pub blend_time: f64,
}

/// The `stage` section, as read from the file.
#[derive(Debug, Clone, PartialEq)]
pub struct RawStage {
    /// `stage.stage_length`, in pixels.
    pub stage_length: f64,
    /// `stage.camera_lead`, in pixels.
    pub camera_lead: f64,
    /// `stage.camera_smoothing`, per second.
    pub camera_smoothing: f64,
    /// `stage.potion_despawn_margin`, in pixels.
    pub potion_despawn_margin: f64,
    /// `stage.go_sign_distance`, in pixels.
    pub go_sign_distance: f64,
    /// `stage.encounters`.
    pub encounters: RawEncounters,
}

/// `stage.encounters` as read from the file.
#[derive(Debug, Clone, PartialEq)]
pub enum RawEncounters {
    /// A JSON array of encounter objects.
    Entries(Vec<RawEncounter>),
    /// Anything else, as it reads in the file, so the rejection can show it.
    NotArray(String),
}

/// One entry of `stage.encounters`, as read from the file.
#[derive(Debug, Clone, PartialEq)]
pub struct RawEncounter {
    /// `x`, the camera's left edge while the encounter is locked, in pixels.
    pub x: f64,
    /// `kind`, `"waves"` or `"boss"`; `None` when absent (waves).
    pub kind: Option<RawText>,
    /// `waves`, the encounter's waves in order; `None` when absent (a boss has none).
    pub waves: Option<RawList>,
}

/// The `boss` section, as read from the file.
#[derive(Debug, Clone, PartialEq)]
pub struct RawBoss {
    /// `max_health`.
    pub max_health: f64,
    /// `hurtbox_width`, in pixels.
    pub hurtbox_width: f64,
    /// `hurtbox_height`, in pixels.
    pub hurtbox_height: f64,
    /// `horizontal_speed`, in pixels per second.
    pub horizontal_speed: f64,
    /// `vertical_speed`, in pixels per second.
    pub vertical_speed: f64,
    /// `entry_speed`, in pixels per second.
    pub entry_speed: f64,
    /// `knockback_resistance`, a fraction.
    pub knockback_resistance: f64,
    /// `points`.
    pub points: f64,
    /// `close_range`, in pixels.
    pub close_range: f64,
    /// `approach_max_time`, in seconds.
    pub approach_max_time: f64,
    /// `phase_threshold`, a fraction of the maximum health.
    pub phase_threshold: f64,
    /// `max_repeat`.
    pub max_repeat: f64,
    /// `stun_time`, in seconds.
    pub stun_time: f64,
    /// `stagger_guard_time`, in seconds.
    pub stagger_guard_time: f64,
    /// `phase_shift_time`, in seconds.
    pub phase_shift_time: f64,
    /// `summon_time`, in seconds.
    pub summon_time: f64,
    /// `summon_count`.
    pub summon_count: f64,
    /// `death_time`, in seconds.
    pub death_time: f64,
    /// `beat_time`, in seconds.
    pub beat_time: f64,
    /// `cleave`, an attack object.
    pub cleave: RawAttack,
    /// `charge`.
    pub charge: RawCharge,
    /// `phase_one`.
    pub phase_one: RawPhase,
    /// `phase_two`.
    pub phase_two: RawPhase,
}

/// `boss.charge`, as read from the file.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RawCharge {
    /// `back_off_speed`, in pixels per second.
    pub back_off_speed: f64,
    /// `align_speed`, in pixels per second.
    pub align_speed: f64,
    /// `align_max_time`, in seconds.
    pub align_max_time: f64,
    /// `wind_up_time`, in seconds.
    pub wind_up_time: f64,
    /// `reaction_margin`, in seconds.
    pub reaction_margin: f64,
    /// `speed`, in pixels per second.
    pub speed: f64,
    /// `damage`.
    pub damage: f64,
    /// `knockback_distance`, in pixels.
    pub knockback_distance: f64,
    /// `knockback_time`, in seconds.
    pub knockback_time: f64,
    /// `stun_time`, in seconds.
    pub stun_time: f64,
}

/// `boss.phase_one` or `boss.phase_two`, as read from the file.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RawPhase {
    /// `cleave_weight`.
    pub cleave_weight: f64,
    /// `charge_weight`.
    pub charge_weight: f64,
    /// `pause_min`, in seconds.
    pub pause_min: f64,
    /// `pause_max`, in seconds.
    pub pause_max: f64,
}

/// The size of the screen the rules that depend on it are checked against, in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScreenSize {
    /// The screen's width.
    pub width: f32,
    /// The screen's height.
    pub height: f32,
}

/// Declares a small `Copy` group of checked `f32` tuning values with one accessor per value.
/// Instances are only built by [`validate`].
macro_rules! value_group {
    ($(#[$doc:meta])* $name:ident { $($(#[$field_doc:meta])* $field:ident,)* }) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub struct $name {
            $($field: f32,)*
        }

        impl $name {
            $(
                $(#[$field_doc])*
                pub fn $field(&self) -> f32 {
                    self.$field
                }
            )*
        }
    };
}

value_group! {
    /// The hero's animation values (`animation` section): presentation only, never read by a
    /// rule.
    AnimationTuning {
        /// How far the hero travels per step, in pixels; always above 0. The walk plays at the
        /// hero's speed divided by this, in steps per second.
        stride_length,
        /// How many slow breaths the standing hero takes per second; always above 0.
        breath_rate,
        /// Seconds the pose takes to settle from walking into standing; 0 cuts.
        blend_time,
    }
}

value_group! {
    /// The stage's single values (`stage` section); the encounters are checked apart, into
    /// [`EncounterSpec`]s, because a list cannot be `Copy`.
    StageTuning {
        /// The stage's width, in pixels; at least one screen width.
        stage_length,
        /// How far left of the rightmost living player the camera's left edge aims, in pixels;
        /// from 0 to one screen width.
        camera_lead,
        /// How fast the camera eases toward its target, per second; always above 0.
        camera_smoothing,
        /// How far past the screen's left edge a potion or a training dummy goes before it is
        /// removed, in pixels.
        potion_despawn_margin,
        /// How far the camera moves past a cleared encounter before the GO sign hides, in pixels;
        /// always above 0.
        go_sign_distance,
    }
}

value_group! {
    /// The boss's Charge (`boss.charge`).
    ChargeTuning {
        /// How fast it backs off to the far edge, in pixels per second; always above 0.
        back_off_speed,
        /// How fast it moves to the target's depth, in pixels per second; always above 0.
        align_speed,
        /// The longest it lines up before the warning starts anyway, in seconds; always above 0.
        align_max_time,
        /// How long the warning lasts with depth and direction locked, in seconds; always long
        /// enough to step out of the charge's depth band plus `boss.charge.reaction_margin`
        /// (checked on load; the margin itself is not needed after).
        wind_up_time,
        /// How fast it charges, in pixels per second; always above 0.
        speed,
        /// Health points the charge takes from a hero in its path.
        damage,
        /// How far a hero it hits slides, in pixels.
        knockback_distance,
        /// How long that slide takes, in seconds; above 0 whenever there is a distance.
        knockback_time,
        /// How long it stands stunned at the far edge, in seconds; always above 0.
        stun_time,
    }
}

value_group! {
    /// How the boss behaves in one phase (`boss.phase_one` or `boss.phase_two`).
    PhaseTuning {
        /// The Cleave's weight in the far-range choice; at least one weight is above 0.
        cleave_weight,
        /// The Charge's weight in the far-range choice.
        charge_weight,
        /// The shortest pause between attacks, in seconds; always above 0.
        pause_min,
        /// The longest pause between attacks, in seconds; never below `pause_min`.
        pause_max,
    }
}

impl PhaseTuning {
    /// Builds a phase's values directly, for unit tests elsewhere in the crate.
    #[cfg(test)]
    pub fn for_tests(
        cleave_weight: f32,
        charge_weight: f32,
        pause_min: f32,
        pause_max: f32,
    ) -> Self {
        Self {
            cleave_weight,
            charge_weight,
            pause_min,
            pause_max,
        }
    }
}

/// The boss's values (`boss` section). Built only by [`validate`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BossTuning {
    max_health: f32,
    hurtbox_width: f32,
    hurtbox_height: f32,
    horizontal_speed: f32,
    vertical_speed: f32,
    entry_speed: f32,
    knockback_resistance: f32,
    points: i64,
    close_range: f32,
    approach_max_time: f32,
    phase_threshold: f32,
    max_repeat: u32,
    stun_time: f32,
    stagger_guard_time: f32,
    phase_shift_time: f32,
    summon_time: f32,
    summon_count: u32,
    death_time: f32,
    beat_time: f32,
    cleave: AttackTuning,
    charge: ChargeTuning,
    phase_one: PhaseTuning,
    phase_two: PhaseTuning,
}

impl BossTuning {
    /// Its health when it enters; always above 0.
    pub fn max_health(&self) -> f32 {
        self.max_health
    }
    /// Width of its hurtbox, centred on its feet, in pixels.
    pub fn hurtbox_width(&self) -> f32 {
        self.hurtbox_width
    }
    /// Height of its hurtbox above its feet, in pixels.
    pub fn hurtbox_height(&self) -> f32 {
        self.hurtbox_height
    }
    /// Its walking speed along the lane, in pixels per second.
    pub fn horizontal_speed(&self) -> f32 {
        self.horizontal_speed
    }
    /// Its walking speed in depth, in pixels per second.
    pub fn vertical_speed(&self) -> f32 {
        self.vertical_speed
    }
    /// How fast it walks in from the right edge, in pixels per second.
    pub fn entry_speed(&self) -> f32 {
        self.entry_speed
    }
    /// How much of a stagger's knockback it ignores, from 0 to 1.
    pub fn knockback_resistance(&self) -> f32 {
        self.knockback_resistance
    }
    /// Points its defeat adds to the score; at least 1.
    pub fn points(&self) -> i64 {
        self.points
    }
    /// Within this horizontal distance of its target it always walks in to Cleave, in pixels.
    pub fn close_range(&self) -> f32 {
        self.close_range
    }
    /// The longest an approach lasts before it chooses again, in seconds.
    pub fn approach_max_time(&self) -> f32 {
        self.approach_max_time
    }
    /// The fraction of its maximum health at which phase two begins, between 0 and 1.
    pub fn phase_threshold(&self) -> f32 {
        self.phase_threshold
    }
    /// The most times the far-range choice may repeat itself in a row; at least 1.
    pub fn max_repeat(&self) -> u32 {
        self.max_repeat
    }
    /// How long a stagger between attacks lasts, in seconds.
    pub fn stun_time(&self) -> f32 {
        self.stun_time
    }
    /// How long after a stagger hits cannot stagger it again, in seconds.
    pub fn stagger_guard_time(&self) -> f32 {
        self.stagger_guard_time
    }
    /// How long the armoured phase shift lasts, in seconds.
    pub fn phase_shift_time(&self) -> f32 {
        self.phase_shift_time
    }
    /// How long the Summon lasts, in seconds.
    pub fn summon_time(&self) -> f32 {
        self.summon_time
    }
    /// How many grunts the Summon brings.
    pub fn summon_count(&self) -> u32 {
        self.summon_count
    }
    /// How long it flashes, sinks and fades when it falls, in seconds.
    pub fn death_time(&self) -> f32 {
        self.death_time
    }
    /// How long the action freezes when it falls, in seconds.
    pub fn beat_time(&self) -> f32 {
        self.beat_time
    }
    /// Its Cleave, an attack like any fighter's.
    pub fn cleave(&self) -> AttackTuning {
        self.cleave
    }
    /// Its Charge.
    pub fn charge(&self) -> ChargeTuning {
        self.charge
    }
    /// How it behaves in phase one.
    pub fn phase_one(&self) -> PhaseTuning {
        self.phase_one
    }
    /// How it behaves in phase two.
    pub fn phase_two(&self) -> PhaseTuning {
        self.phase_two
    }
}

value_group! {
    /// One fighter's attack (the `attack` object of `hero` or an enemy kind).
    AttackTuning {
        /// Seconds from the start of the attack until the blow can land.
        wind_up_time,
        /// Seconds during which the blow can land; always above 0.
        active_time,
        /// Seconds after the active part before the attacker is free again.
        recovery_time,
        /// How far the attack reaches in front of the body, in pixels; always above 0.
        reach,
        /// How tall the attack box is above the feet, in pixels.
        height,
        /// Health points a landed blow takes; always above 0.
        damage,
        /// How far a hit target slides, in pixels; 0 turns knockback off.
        knockback_distance,
        /// How long the slide takes, in seconds; above 0 whenever there is a distance.
        knockback_time,
    }
}

value_group! {
    /// The hit effects shared by every blow (`effects` section). A value of 0 turns its effect off.
    EffectsTuning {
        /// How long play freezes on impact, in seconds.
        hit_stop_time,
        /// How long the one hit flashes white, in seconds.
        flash_time,
        /// How far the screen shakes at most, in pixels.
        shake_strength,
        /// How long the screen shakes, in seconds.
        shake_time,
    }
}

value_group! {
    /// The training dummy's hurtbox (`dummy` section).
    DummyTuning {
        /// Width of the hurtbox, centred on the feet, in pixels; always above 0.
        hurtbox_width,
        /// Height of the hurtbox above the feet, in pixels; always above 0.
        hurtbox_height,
    }
}

value_group! {
    /// The run's pacing (`run` section).
    RunTuning {
        /// Seconds a dying enemy takes to fade out before it is removed.
        death_fade_time,
    }
}

value_group! {
    /// The potions' values (`potions` section).
    PotionTuning {
        /// The share of drops that are health potions, from 0 to 1; the rest are magic potions.
        health_odds,
        /// Seconds a potion stays on the ground; always above 0.
        lifetime,
        /// Seconds before the end of its life that a potion blinks; at most the lifetime.
        blink_time,
        /// Health a health potion restores, in health points; always above 0.
        heal_amount,
        /// Width of a potion's pickup box, centred on its feet, in pixels; always above 0.
        width,
        /// Height of a potion's pickup box above its feet, in pixels; always above 0.
        height,
    }
}

/// The magic meter's and the spell's values (`magic` section).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MagicTuning {
    max_charges: u32,
    damage_mode: SpellDamageMode,
    damage_per_charge: f32,
    flat_damage: f32,
    cast_time: f32,
    knockdown_time: f32,
    knockdown_push_distance: f32,
    knockdown_push_time: f32,
}

impl MagicTuning {
    /// The most charges a hero can hold; at least 1.
    pub fn max_charges(&self) -> u32 {
        self.max_charges
    }

    /// How the spell's damage is worked out from the charges spent.
    pub fn damage_mode(&self) -> SpellDamageMode {
        self.damage_mode
    }

    /// Damage per charge spent, in the per-charge mode; always above 0.
    pub fn damage_per_charge(&self) -> f32 {
        self.damage_per_charge
    }

    /// Damage of any cast, in the flat mode; always above 0.
    pub fn flat_damage(&self) -> f32 {
        self.flat_damage
    }

    /// Seconds from the cast to the impact, while play is frozen; always above 0.
    pub fn cast_time(&self) -> f32 {
        self.cast_time
    }

    /// Seconds an enemy stays knocked down; always above 0.
    pub fn knockdown_time(&self) -> f32 {
        self.knockdown_time
    }

    /// How far a knocked-down enemy slides away from the caster, in pixels; 0 for no slide.
    pub fn knockdown_push_distance(&self) -> f32 {
        self.knockdown_push_distance
    }

    /// How long that slide takes, in seconds; always above 0.
    pub fn knockdown_push_time(&self) -> f32 {
        self.knockdown_push_time
    }
}

/// The hero's checked values (the `hero` section, without invulnerability).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FighterTuning {
    horizontal_speed: f32,
    vertical_speed: f32,
    max_health: f32,
    hurtbox_width: f32,
    hurtbox_height: f32,
    hit_stun_time: f32,
    attack: AttackTuning,
}

impl FighterTuning {
    /// Speed along the lane, in pixels per second; always above 0.
    pub fn horizontal_speed(&self) -> f32 {
        self.horizontal_speed
    }

    /// Speed into and out of the lane, in pixels per second; always above 0.
    pub fn vertical_speed(&self) -> f32 {
        self.vertical_speed
    }

    /// Health when full, in health points; always above 0.
    pub fn max_health(&self) -> f32 {
        self.max_health
    }

    /// Width of the hurtbox, centred on the feet, in pixels; always above 0.
    pub fn hurtbox_width(&self) -> f32 {
        self.hurtbox_width
    }

    /// Height of the hurtbox above the feet, in pixels; always above 0.
    pub fn hurtbox_height(&self) -> f32 {
        self.hurtbox_height
    }

    /// Seconds a landed blow stops this fighter from moving or attacking.
    pub fn hit_stun_time(&self) -> f32 {
        self.hit_stun_time
    }

    /// This fighter's attack.
    pub fn attack(&self) -> AttackTuning {
        self.attack
    }
}

/// One enemy kind's checked values (`enemies.grunt` or `enemies.brute`). Both kinds have exactly
/// the same fields, so behaviour code never needs to know which kind it is reading.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnemyTuning {
    fighter: FighterTuning,
    knockback_resistance: f32,
    interruptible: bool,
    attack_token_cost: u32,
    points: i64,
    drop_chance: f32,
}

impl EnemyTuning {
    /// Speed along the lane, in pixels per second; always above 0.
    pub fn horizontal_speed(&self) -> f32 {
        self.fighter.horizontal_speed
    }

    /// Speed into and out of the lane, in pixels per second; always above 0.
    pub fn vertical_speed(&self) -> f32 {
        self.fighter.vertical_speed
    }

    /// Health when full, in health points; always above 0.
    pub fn max_health(&self) -> f32 {
        self.fighter.max_health
    }

    /// Width of the hurtbox, centred on the feet, in pixels; always above 0.
    pub fn hurtbox_width(&self) -> f32 {
        self.fighter.hurtbox_width
    }

    /// Height of the hurtbox above the feet, in pixels; always above 0.
    pub fn hurtbox_height(&self) -> f32 {
        self.fighter.hurtbox_height
    }

    /// Seconds a landed blow stuns this enemy, before its resistance is applied.
    pub fn hit_stun_time(&self) -> f32 {
        self.fighter.hit_stun_time
    }

    /// How much of a blow's push and stun it shrugs off, from 0 (none) to 1 (all).
    pub fn knockback_resistance(&self) -> f32 {
        self.knockback_resistance
    }

    /// Whether a blow during its attack stops the attack; false means its attacks are armored.
    pub fn interruptible(&self) -> bool {
        self.interruptible
    }

    /// Attack tokens it must hold to close in and attack; between 1 and the pool size.
    pub fn attack_token_cost(&self) -> u32 {
        self.attack_token_cost
    }

    /// Points its kill adds to the score; always above 0.
    pub fn points(&self) -> i64 {
        self.points
    }

    /// The chance its death leaves a potion, from 0 to 1.
    pub fn drop_chance(&self) -> f32 {
        self.drop_chance
    }

    /// Its attack.
    pub fn attack(&self) -> AttackTuning {
        self.fighter.attack
    }
}

/// How a crowd takes turns and keeps apart (`crowd` section).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CrowdTuning {
    max_attack_tokens: u32,
    waiting_distance: f32,
    drift_speed: f32,
    separation_radius: f32,
    max_wait_time: f32,
    target_switch_margin: f32,
}

impl CrowdTuning {
    /// How much nearer another hero must be before an enemy turns from its target to them, in
    /// pixels; 0 always takes the nearest (research R8).
    pub fn target_switch_margin(&self) -> f32 {
        self.target_switch_margin
    }

    /// Size of the attack-token pool; at least 1.
    pub fn max_attack_tokens(&self) -> u32 {
        self.max_attack_tokens
    }

    /// How far from its target a waiting enemy's spot is, in pixels; always above 0.
    pub fn waiting_distance(&self) -> f32 {
        self.waiting_distance
    }

    /// How fast a waiting enemy drifts to its spot, in pixels per second; 0 holds it still.
    pub fn drift_speed(&self) -> f32 {
        self.drift_speed
    }

    /// How close two enemies may come before they are pushed apart, in pixels; 0 turns it off.
    pub fn separation_radius(&self) -> f32 {
        self.separation_radius
    }

    /// Seconds a waiting enemy may be passed over for nearer ones before it goes first; 0 means
    /// turns go to the longest waiting.
    pub fn max_wait_time(&self) -> f32 {
        self.max_wait_time
    }
}

/// The two-player values (`coop` section): with two players joined, more enemies (never tougher
/// ones) and a tougher boss; and the share of health a fallen hero gets back up with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoopTuning {
    extra_grunts_per_wave: u32,
    extra_brutes_every_n_waves: u32,
    extra_attack_tokens: u32,
    boss_health_multiplier: f32,
    revive_health_share: f32,
}

impl CoopTuning {
    /// Extra grunts in every wave with two players; 0 or more.
    pub fn extra_grunts_per_wave(&self) -> u32 {
        self.extra_grunts_per_wave
    }

    /// With two players, one extra brute on every nth wave of an encounter; 0 never adds one.
    pub fn extra_brutes_every_n_waves(&self) -> u32 {
        self.extra_brutes_every_n_waves
    }

    /// Extra attack turns with two players; 0 or more.
    pub fn extra_attack_tokens(&self) -> u32 {
        self.extra_attack_tokens
    }

    /// The boss's health multiplier with two players; at least 1.
    pub fn boss_health_multiplier(&self) -> f32 {
        self.boss_health_multiplier
    }

    /// The share of its maximum health a fallen hero gets back up with; above 0, at most 1.
    pub fn revive_health_share(&self) -> f32 {
        self.revive_health_share
    }
}

#[cfg(test)]
impl CoopTuning {
    /// Values for other modules' tests, unchecked: extra grunts, brute interval, extra tokens.
    pub fn for_tests(extra_grunts_per_wave: u32, every: u32, extra_attack_tokens: u32) -> Self {
        Self {
            extra_grunts_per_wave,
            extra_brutes_every_n_waves: every,
            extra_attack_tokens,
            boss_health_multiplier: 1.5,
            revive_health_share: 0.5,
        }
    }
}

value_group! {
    /// A pair of walk speeds for a ridden beast (`beast.grunt_speeds`, `beast.hero_speeds`).
    RideSpeeds {
        /// Speed along the lane, in pixels per second; always above 0.
        horizontal_speed,
        /// Speed into and out of the lane, in pixels per second; always above 0.
        vertical_speed,
    }
}

value_group! {
    /// The tail sweep's timing, damage and push when a hero rides (`beast.tail_by_hero`): its
    /// own timing (playtest, T021) so the hero's sweep can be quick while the grunt's stays
    /// telegraphed; reach, height and depth stay the tail's.
    TailHit {
        /// Seconds before the sweep hits; 0 or more.
        wind_up_time,
        /// Seconds the sweep can hit; always above 0.
        active_time,
        /// Seconds after the sweep before the rider can act; above 0.
        recovery_time,
        /// Health points a landed sweep takes; always above 0.
        damage,
        /// Pixels the target slides; 0 means no push.
        knockback_distance,
        /// Seconds the slide takes; above 0 whenever the distance is.
        knockback_time,
    }
}

/// The beast's values (`beast` section, M8). Built only by [`validate`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BeastTuning {
    body_width: f32,
    body_height: f32,
    grunt_speeds: RideSpeeds,
    hero_speeds: RideSpeeds,
    tail: AttackTuning,
    tail_depth_tolerance: f32,
    tail_by_hero: TailHit,
    mount_reach: f32,
    mount_depth_tolerance: f32,
    depth_offset: f32,
    saddle_height: f32,
    despawn_margin: f32,
    bob_amount: f32,
}

impl BeastTuning {
    /// The beast's drawn width (and the F2 outline's), in pixels; always above 0.
    pub fn body_width(&self) -> f32 {
        self.body_width
    }

    /// The beast's drawn height above its feet, in pixels; always above 0.
    pub fn body_height(&self) -> f32 {
        self.body_height
    }

    /// Half the body width: how far the beast reaches each side of its feet. A mounted rider is
    /// kept on screen by this instead of its own half-width (research R8).
    pub fn half_width(&self) -> f32 {
        self.body_width / 2.0
    }

    /// Walk speeds while a grunt rides it.
    pub fn grunt_speeds(&self) -> RideSpeeds {
        self.grunt_speeds
    }

    /// Walk speeds while a hero rides it.
    pub fn hero_speeds(&self) -> RideSpeeds {
        self.hero_speeds
    }

    /// The tail sweep: timing, reach from the beast's feet to each side, height; its damage and
    /// knockback are the grunt rider's.
    pub fn tail(&self) -> AttackTuning {
        self.tail
    }

    /// The largest feet-height difference at which the sweep still lands; always above 0.
    pub fn tail_depth_tolerance(&self) -> f32 {
        self.tail_depth_tolerance
    }

    /// The sweep's timing, damage and knockback when a hero rides.
    pub fn tail_by_hero(&self) -> TailHit {
        self.tail_by_hero
    }

    /// The largest left-right distance between the beast's and a hero's feet to mount; above 0.
    pub fn mount_reach(&self) -> f32 {
        self.mount_reach
    }

    /// The largest feet-height difference to mount (clarified); always above 0.
    pub fn mount_depth_tolerance(&self) -> f32 {
        self.mount_depth_tolerance
    }

    /// How far in front of the beast (in depth) its rider's feet sit, so Y-sort draws the rider on
    /// top; 0 or more.
    pub fn depth_offset(&self) -> f32 {
        self.depth_offset
    }

    /// How high a rider's drawing and drawn hurtbox are lifted; 0 or more.
    pub fn saddle_height(&self) -> f32 {
        self.saddle_height
    }

    /// How far past the left screen edge, beyond its half-width, an idle beast is freed.
    pub fn despawn_margin(&self) -> f32 {
        self.despawn_margin
    }

    /// The bob's depth, in pixels (drawing only).
    pub fn bob_amount(&self) -> f32 {
        self.bob_amount
    }
}

#[cfg(test)]
impl BeastTuning {
    /// Values for other modules' tests, unchecked: a 200 px body, grunt speeds 100/50, hero speeds
    /// 300/150, a tail with `tail` timing and reach 120, depth 20, grunt damage 10 and hero damage
    /// 30, mount reach 110 and depth 25, depth offset 2, despawn margin 40.
    pub fn for_tests(tail: AttackTuning) -> Self {
        Self {
            body_width: 200.0,
            body_height: 150.0,
            grunt_speeds: RideSpeeds {
                horizontal_speed: 100.0,
                vertical_speed: 50.0,
            },
            hero_speeds: RideSpeeds {
                horizontal_speed: 300.0,
                vertical_speed: 150.0,
            },
            tail,
            tail_depth_tolerance: 20.0,
            tail_by_hero: TailHit {
                wind_up_time: 0.15,
                active_time: 0.12,
                recovery_time: 0.25,
                damage: 30.0,
                knockback_distance: 90.0,
                knockback_time: 0.25,
            },
            mount_reach: 110.0,
            mount_depth_tolerance: 25.0,
            depth_offset: 2.0,
            saddle_height: 60.0,
            despawn_margin: 40.0,
            bob_amount: 3.0,
        }
    }
}

#[cfg(test)]
impl AttackTuning {
    /// An attack for other modules' tests, unchecked: `(wind_up, active, recovery)` seconds,
    /// `reach`, height 50, `damage`, knockback 40 px over 0.2 s.
    pub fn for_tests(timing: (f32, f32, f32), reach: f32, damage: f32) -> Self {
        let (wind_up_time, active_time, recovery_time) = timing;
        Self {
            wind_up_time,
            active_time,
            recovery_time,
            reach,
            height: 50.0,
            damage,
            knockback_distance: 40.0,
            knockback_time: 0.2,
        }
    }
}

/// One player's colours (`look.players[i]`): the hero's rim and its weapon's rim, and the tint
/// the painted hero's masked areas move to (M9a).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayerLook {
    rim_color: Rgb,
    weapon_tint: Rgb,
    tint_color: Rgb,
    tint_strength: f32,
}

impl PlayerLook {
    /// The hero's rim light.
    pub fn rim_color(&self) -> Rgb {
        self.rim_color
    }

    /// The rim light on the hero's weapon.
    pub fn weapon_tint(&self) -> Rgb {
        self.weapon_tint
    }

    /// The colour the painted hero's cloth, fur trim and painted rim move to; white by default.
    pub fn tint_color(&self) -> Rgb {
        self.tint_color
    }

    /// How far they move, from 0 (as painted, the default) to 1.
    pub fn tint_strength(&self) -> f32 {
        self.tint_strength
    }
}

/// A colour from the tuning file: red, green and blue, each from 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgb {
    r: f32,
    g: f32,
    b: f32,
}

impl Rgb {
    /// Reads `#` followed by exactly six hex digits, in either case; anything else is `None`.
    pub fn parse_hex(text: &str) -> Option<Self> {
        let digits = text.strip_prefix('#')?;
        if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        // Every byte is an ASCII hex digit, so each two-byte slice is on a character boundary.
        let channel = |at: usize| {
            u8::from_str_radix(&digits[at..at + 2], 16)
                .ok()
                .map(|value| f32::from(value) / 255.0)
        };
        Some(Self {
            r: channel(0)?,
            g: channel(2)?,
            b: channel(4)?,
        })
    }

    /// The same colour as a fully opaque Godot colour.
    pub fn to_color(self) -> Color {
        Color::from_rgb(self.r, self.g, self.b)
    }
}

/// Declares the `look` section once: its raw form ([`RawLook`]), its checked form
/// ([`LookTuning`]) with one accessor per value, the reader and the checker, so a field cannot be
/// added to one and forgotten in another. Colours are `"#rrggbb"` text; each number names the
/// check it must pass.
macro_rules! look_section {
    (
        colours { $($(#[$colour_doc:meta])* $colour:ident,)* }
        numbers { $($(#[$number_doc:meta])* $number:ident: $rule:ident,)* }
        optional_numbers {
            $($(#[$optional_doc:meta])* $optional:ident: $optional_rule:ident = $default:expr,)*
        }
    ) => {
        /// The `look` section, as read from the file.
        #[derive(Debug, Clone, PartialEq)]
        pub struct RawLook {
            $(
                #[doc = concat!("`", stringify!($colour), "`, a colour as text.")]
                pub $colour: RawText,
            )*
            $(
                #[doc = concat!("`", stringify!($number), "`.")]
                pub $number: f64,
            )*
            $(
                #[doc = concat!("`", stringify!($optional), "`; `None` when left out.")]
                pub $optional: Option<f64>,
            )*
        }

        /// The look's values (`look` section): presentation only, never read by a rule.
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub struct LookTuning {
            $($colour: Rgb,)*
            $($number: f32,)*
            $($optional: f32,)*
        }

        impl LookTuning {
            $(
                $(#[$colour_doc])*
                pub fn $colour(&self) -> Rgb {
                    self.$colour
                }
            )*
            $(
                $(#[$number_doc])*
                pub fn $number(&self) -> f32 {
                    self.$number
                }
            )*
            $(
                $(#[$optional_doc])*
                pub fn $optional(&self) -> f32 {
                    self.$optional
                }
            )*
        }

        /// Checks the `look` section.
        fn look(raw: &RawLook) -> Result<LookTuning, TuningError> {
            Ok(LookTuning {
                $($colour: colour(&raw.$colour, LOOK_SECTION, stringify!($colour))?,)*
                $($number: $rule(raw.$number, LOOK_SECTION, stringify!($number))?,)*
                $(
                    $optional: $optional_rule(
                        raw.$optional.unwrap_or($default),
                        LOOK_SECTION,
                        stringify!($optional),
                    )?,
                )*
            })
        }

        /// Reads the `look` section from the already-read `look` object.
        fn read_look(object: &VarDictionary) -> Result<RawLook, TuningError> {
            Ok(RawLook {
                $($colour: text_in(object, LOOK_SECTION, stringify!($colour))?,)*
                $($number: number_in(object, LOOK_SECTION, stringify!($number))?,)*
                $($optional: optional_number_in(object, LOOK_SECTION, stringify!($optional))?,)*
            })
        }
    };
}

look_section! {
    colours {
        /// The sky's colour at the top of the screen.
        sky_zenith,
        /// The sky's colour at the horizon (the lane's top).
        sky_horizon,
        /// The colour of the low glow in the sky.
        glow_color,
        /// The farthest landform layer's tone.
        landform_far,
        /// The middle landform layer's tone.
        landform_middle,
        /// The nearest landform layer's tone.
        landform_near,
        /// The dusk light the world layer is multiplied by.
        ambient,
        /// Every enemy's and the training dummy's rim light.
        enemy_rim_color,
        /// An enemy's rim while it winds up: the telegraph.
        windup_rim_color,
        /// The light added over a painted enemy's striking limb and weapon while it winds up: its
        /// telegraph (M9b).
        telegraph_glow_color,
        /// The torches' light.
        torch_color,
        /// The light of the cracks in the boss's crown and armour from phase two on (M9d).
        boss_seam_color,
    }
    numbers {
        /// The glow's centre across the screen, from 0 (left) to 1 (right).
        glow_x: fraction,
        /// The glow's centre down the screen, from 0 (top) to 1 (bottom).
        glow_y: fraction,
        /// The glow's radius as a fraction of the screen height; always above 0.
        glow_radius: positive,
        /// How strongly the glow adds to the sky, from 0 to 1.
        glow_strength: fraction,
        /// How far the rim shows past a fighter's shape, in pixels; 0 hides it.
        rim_width: non_negative,
        /// How far the rim shows during a wind-up, in pixels.
        windup_rim_width: non_negative,
        /// How strongly the telegraph glow is added; 0 turns it off, and above 1 it lights even the
        /// darkest paint (M9b).
        telegraph_glow_strength: non_negative,
        /// The share of the wind-up the telegraph glow takes to reach full strength, from 0 (at
        /// once) to 1 (M9b).
        telegraph_glow_ramp: fraction,
        /// The torches' brightness; 0 turns their light off.
        torch_energy: non_negative,
        /// How much the torches' brightness varies, as a fraction of it, from 0 to 1.
        torch_flicker: fraction,
        /// How fast the torches flicker, in noise steps per second.
        torch_flicker_speed: non_negative,
        /// How dark the screen edges get, from 0 to 1.
        vignette_strength: fraction,
        /// How gradually the edges darken, from 0 to 1.
        vignette_softness: fraction,
        /// The potions' halo opacity, from 0 to 1.
        potion_glow_alpha: fraction,
        /// The potions' halo size relative to the flask; at least 1.
        potion_glow_scale: at_least_one,
        /// How strongly the boss's seams are added; 0 turns them off (M9d).
        boss_seam_strength: non_negative,
        /// How much stronger the vignette is while the boss is alive, from 0 to 1.
        boss_dim: fraction,
        /// How opaque a fallen hero is while it lies waiting for the revive; above 0, at most 1.
        fallen_hero_alpha: positive_fraction,
    }
    optional_numbers {
        /// How far the painted hero's world-space rim shows, in pixels; 0 (the default) hides it
        /// (M9a's fallback for facing left).
        hero_world_rim: non_negative = 0.0,
        /// How far a painted enemy's world-space rim shows, in pixels; 0 (the default) hides it
        /// (M9b).
        enemy_world_rim: non_negative = 0.0,
        /// The share the boss's seams slowly dip by, from 0 (the default, steady) to 0.5, so they
        /// never go dark (M9d).
        boss_seam_pulse: up_to_half = 0.0,
    }
}

/// Every checked tuning value but the wave list. It can only be built by [`validate`], so an
/// instance always holds values that passed every rule. It is `Copy`, so fighters read it every
/// tick without cloning.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TuningValues {
    hero: FighterTuning,
    invulnerability_time: f32,
    grunt: EnemyTuning,
    brute: EnemyTuning,
    dummy: DummyTuning,
    lane_top: f32,
    lane_bottom: f32,
    depth_tolerance: f32,
    effects: EffectsTuning,
    run: RunTuning,
    crowd: CrowdTuning,
    potions: PotionTuning,
    magic: MagicTuning,
    look: LookTuning,
    animation: AnimationTuning,
    stage: StageTuning,
    boss: BossTuning,
    coop: CoopTuning,
    player_looks: [PlayerLook; MAX_PLAYERS],
    beast: BeastTuning,
}

impl TuningValues {
    /// The hero's values.
    pub fn hero(&self) -> FighterTuning {
        self.hero
    }

    /// Seconds the hero cannot be hit after a blow lands on it.
    pub fn invulnerability_time(&self) -> f32 {
        self.invulnerability_time
    }

    /// The values of one enemy kind. This is the one place that chooses values by kind.
    pub fn enemy(&self, kind: EnemyKind) -> EnemyTuning {
        match kind {
            EnemyKind::Grunt => self.grunt,
            EnemyKind::Brute => self.brute,
        }
    }

    /// The training dummy's hurtbox.
    pub fn dummy(&self) -> DummyTuning {
        self.dummy
    }

    /// The highest y (furthest into the lane) a character's feet may reach.
    pub fn lane_top(&self) -> f32 {
        self.lane_top
    }

    /// The lowest y (nearest the player) a character's feet may reach.
    pub fn lane_bottom(&self) -> f32 {
        self.lane_bottom
    }

    /// The largest difference in feet height at which a blow still lands, for every attacker.
    pub fn depth_tolerance(&self) -> f32 {
        self.depth_tolerance
    }

    /// The hit effects shared by every blow.
    pub fn effects(&self) -> EffectsTuning {
        self.effects
    }

    /// The run's pacing.
    pub fn run(&self) -> RunTuning {
        self.run
    }

    /// How a crowd takes turns and keeps apart.
    pub fn crowd(&self) -> CrowdTuning {
        self.crowd
    }

    /// The potions' values.
    pub fn potions(&self) -> PotionTuning {
        self.potions
    }

    /// The magic meter's and the spell's values.
    pub fn magic(&self) -> MagicTuning {
        self.magic
    }

    /// The look's values: sky, landforms, light, rims, vignette and potion glow.
    pub fn look(&self) -> LookTuning {
        self.look
    }

    /// The hero's animation values: stride, breathing and blend.
    pub fn animation(&self) -> AnimationTuning {
        self.animation
    }

    /// The stage's single values: its length, the camera, and the potion and GO distances.
    pub fn stage(&self) -> StageTuning {
        self.stage
    }

    /// The boss's values.
    pub fn boss(&self) -> BossTuning {
        self.boss
    }

    /// The two-player values (`coop` section).
    pub fn coop(&self) -> CoopTuning {
        self.coop
    }

    /// `player`'s colours (`look.players`).
    pub fn player_look(&self, player: PlayerId) -> PlayerLook {
        self.player_looks[player.slot()]
    }

    /// The beast's values (`beast` section).
    pub fn beast(&self) -> BeastTuning {
        self.beast
    }
}

/// How many grunts and brutes one wave brings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WaveSpec {
    /// Grunts in the wave.
    pub grunts: u32,
    /// Brutes in the wave.
    pub brutes: u32,
    /// Grunts that enter riding a beast (M8), on top of `grunts`.
    pub beast_riders: u32,
}

impl WaveSpec {
    /// A wave of `grunts` and `brutes` with no beast riders.
    pub fn new(grunts: u32, brutes: u32) -> Self {
        Self {
            grunts,
            brutes,
            beast_riders: 0,
        }
    }

    /// Enemies in the wave: each beast rider counts once, as the grunt it is.
    pub fn total(&self) -> u32 {
        self.grunts + self.brutes + self.beast_riders
    }
}

impl StageTuning {
    /// Builds stage values directly, for unit tests elsewhere in the crate; the game only gets
    /// them from [`validate`].
    #[cfg(test)]
    pub fn for_tests(
        stage_length: f32,
        camera_lead: f32,
        camera_smoothing: f32,
        potion_despawn_margin: f32,
        go_sign_distance: f32,
    ) -> Self {
        Self {
            stage_length,
            camera_lead,
            camera_smoothing,
            potion_despawn_margin,
            go_sign_distance,
        }
    }
}

/// One checked encounter of the stage. Built only by [`validate`]: its `x` lies inside the stage
/// and is greater than the previous encounter's; a waves encounter holds at least one wave, each
/// with at least one enemy; a boss encounter is the last.
#[derive(Debug, Clone, PartialEq)]
pub struct EncounterSpec {
    /// The camera's left edge while the encounter is locked, in pixels.
    pub x: f32,
    /// What the encounter brings.
    pub content: EncounterContent,
}

/// What an encounter brings once it locks.
#[derive(Debug, Clone, PartialEq)]
pub enum EncounterContent {
    /// These waves, in order; never empty.
    Waves(Vec<WaveSpec>),
    /// The boss (only ever the last encounter).
    Boss,
}

/// Everything [`validate`] accepted, in the three shapes the game reads it in.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedTuning {
    /// Every single value, `Copy`, read by fighters every tick.
    pub values: TuningValues,
    /// The endless wave list and the wave timing.
    pub waves: WaveTuning,
    /// The stage's encounters, left to right; never empty.
    pub encounters: Vec<EncounterSpec>,
}

/// The checked `waves` section. Built only by [`validate`]; the list always holds at least one
/// wave and every wave at least one enemy.
#[derive(Debug, Clone, PartialEq)]
pub struct WaveTuning {
    list: Vec<WaveSpec>,
    extra_grunts_per_wave: u32,
    brute_every_waves: u32,
    spawn_interval: f32,
    breather_time: f32,
    banner_time: f32,
    max_on_screen: u32,
}

impl WaveTuning {
    /// Builds wave values directly, for unit tests elsewhere in the crate; the game only gets
    /// them from [`validate`].
    #[cfg(test)]
    pub fn for_tests(
        list: Vec<WaveSpec>,
        extra_grunts_per_wave: u32,
        brute_every_waves: u32,
        timing: (f32, f32, f32),
        max_on_screen: u32,
    ) -> Self {
        let (spawn_interval, breather_time, banner_time) = timing;
        Self {
            list,
            extra_grunts_per_wave,
            brute_every_waves,
            spawn_interval,
            breather_time,
            banner_time,
            max_on_screen,
        }
    }

    /// The written waves, wave 1 first; never empty.
    pub fn list(&self) -> &[WaveSpec] {
        &self.list
    }

    /// Grunts each wave past the list adds.
    pub fn extra_grunts_per_wave(&self) -> u32 {
        self.extra_grunts_per_wave
    }

    /// Every how many waves past the list one more brute comes; 0 means no more brutes.
    pub fn brute_every_waves(&self) -> u32 {
        self.brute_every_waves
    }

    /// Seconds between two enemies of a wave entering.
    pub fn spawn_interval(&self) -> f32 {
        self.spawn_interval
    }

    /// Seconds of quiet between a wave's last death and the next banner.
    pub fn breather_time(&self) -> f32 {
        self.breather_time
    }

    /// Seconds a wave's banner shows before its enemies start entering.
    pub fn banner_time(&self) -> f32 {
        self.banner_time
    }

    /// The most enemies in play at once; at least 1.
    pub fn max_on_screen(&self) -> u32 {
        self.max_on_screen
    }
}

/// A combination of values that is allowed but probably not meant. The values are still used;
/// the warning is shown so a slip is not silent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TuningWarning {
    /// An enemy kind's wind-up is not longer than the hero's, so its attack may not be seen
    /// coming.
    EnemyWindUpNotLonger {
        kind: EnemyKind,
        hero: f32,
        enemy: f32,
    },
    /// The brute's wind-up is not longer than the grunt's, so it does not telegraph its heavier
    /// blow any better.
    BruteWindUpNotLonger { grunt: f32, brute: f32 },
    /// Brutes are not more likely to drop a potion than grunts, though they are harder to kill.
    BruteDropsNotMore { grunt: f32, brute: f32 },
}

impl fmt::Display for TuningWarning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EnemyWindUpNotLonger { kind, hero, enemy } => write!(
                f,
                "{}: not longer than {} ({hero}), got {enemy}; the {}'s attack may not be seen \
                 coming",
                attack_path(&enemy_section(*kind), WIND_UP_TIME_KEY),
                attack_path(HERO_SECTION, WIND_UP_TIME_KEY),
                kind_key(*kind),
            ),
            Self::BruteWindUpNotLonger { grunt, brute } => write!(
                f,
                "{}: not longer than {} ({grunt}), got {brute}; the brute should telegraph longer \
                 than the grunt",
                attack_path(&enemy_section(EnemyKind::Brute), WIND_UP_TIME_KEY),
                attack_path(&enemy_section(EnemyKind::Grunt), WIND_UP_TIME_KEY),
            ),
            Self::BruteDropsNotMore { grunt, brute } => write!(
                f,
                "{}: not higher than {} ({grunt}), got {brute}; brutes should drop more often",
                field_path(&enemy_section(EnemyKind::Brute), DROP_CHANCE_KEY),
                field_path(&enemy_section(EnemyKind::Grunt), DROP_CHANCE_KEY),
            ),
        }
    }
}

/// The warnings that apply to values that already passed [`validate`], in a fixed order: each
/// enemy kind against the hero, then the brute against the grunt, then their drop chances.
pub fn warnings(values: &TuningValues) -> Vec<TuningWarning> {
    let hero = values.hero.attack.wind_up_time;
    let grunt = values.grunt.fighter.attack.wind_up_time;
    let brute = values.brute.fighter.attack.wind_up_time;
    let mut found = Vec::new();
    for (kind, enemy) in [(EnemyKind::Grunt, grunt), (EnemyKind::Brute, brute)] {
        if enemy <= hero {
            found.push(TuningWarning::EnemyWindUpNotLonger { kind, hero, enemy });
        }
    }
    if brute <= grunt {
        found.push(TuningWarning::BruteWindUpNotLonger { grunt, brute });
    }
    let (grunt, brute) = (values.grunt.drop_chance, values.brute.drop_chance);
    if brute <= grunt {
        found.push(TuningWarning::BruteDropsNotMore { grunt, brute });
    }
    found
}

/// Applies every tuning rule to `raw` and returns the values only if all of them pass, so a
/// caller can never use a mix of good and bad values.
///
/// Start-up and reload both call this, so the same rules apply to both. Each value is converted
/// to `f32` first, so a huge finite number that overflows is rejected too. The rules are listed in
/// `specs/006-m4a-waves-and-brute/contracts/tuning-data.md`,
/// `specs/007-m4b-ashen-stand/contracts/tuning-data.md` and
/// `specs/008-m5a-the-mood/contracts/tuning-data.md`; they are applied in file order, except
/// that each enemy's token cost is compared with the pool once the `crowd` section has passed.
pub fn validate(raw: &RawTuning, screen: ScreenSize) -> Result<CheckedTuning, TuningError> {
    let screen_height = screen.height;
    let hero = fighter(&raw.hero, HERO_SECTION)?;
    let invulnerability_time = non_negative(
        raw.invulnerability_time,
        HERO_SECTION,
        INVULNERABILITY_TIME_KEY,
    )?;
    let grunt = enemy(&raw.grunt, EnemyKind::Grunt)?;
    let brute = enemy(&raw.brute, EnemyKind::Brute)?;
    let dummy = DummyTuning {
        hurtbox_width: positive(raw.dummy_hurtbox_width, DUMMY_SECTION, HURTBOX_WIDTH_KEY)?,
        hurtbox_height: positive(raw.dummy_hurtbox_height, DUMMY_SECTION, HURTBOX_HEIGHT_KEY)?,
    };
    let bottom = checked(
        raw.lane_bottom,
        LANE_SECTION,
        LANE_BOTTOM_KEY,
        "must be a finite number",
        |_| true,
    )?;
    let top = checked(
        raw.lane_top,
        LANE_SECTION,
        LANE_TOP_KEY,
        "must be a finite number >= 0",
        |v| v >= 0.0,
    )?;
    if top >= bottom {
        return Err(invalid_value(
            &field_path(LANE_SECTION, LANE_TOP_KEY),
            raw.lane_top.to_string(),
            format!(
                "must be less than {} ({})",
                field_path(LANE_SECTION, LANE_BOTTOM_KEY),
                raw.lane_bottom
            ),
        ));
    }
    if bottom > screen_height {
        return Err(invalid_value(
            &field_path(LANE_SECTION, LANE_BOTTOM_KEY),
            raw.lane_bottom.to_string(),
            format!("must be at most the screen height ({screen_height})"),
        ));
    }
    let depth_tolerance = non_negative(raw.depth_tolerance, LANE_SECTION, DEPTH_TOLERANCE_KEY)?;
    let effects = EffectsTuning {
        hit_stop_time: non_negative(raw.hit_stop_time, EFFECTS_SECTION, HIT_STOP_TIME_KEY)?,
        flash_time: non_negative(raw.flash_time, EFFECTS_SECTION, FLASH_TIME_KEY)?,
        shake_strength: non_negative(raw.shake_strength, EFFECTS_SECTION, SHAKE_STRENGTH_KEY)?,
        shake_time: non_negative(raw.shake_time, EFFECTS_SECTION, SHAKE_TIME_KEY)?,
    };
    let run = RunTuning {
        death_fade_time: non_negative(raw.death_fade_time, RUN_SECTION, DEATH_FADE_TIME_KEY)?,
    };
    let waves = waves(&raw.waves)?;
    let crowd = crowd(&raw.crowd)?;
    for (kind, values, raw_enemy) in [
        (EnemyKind::Grunt, &grunt, &raw.grunt),
        (EnemyKind::Brute, &brute, &raw.brute),
    ] {
        if values.attack_token_cost > crowd.max_attack_tokens {
            return Err(invalid_value(
                &field_path(&enemy_section(kind), ATTACK_TOKEN_COST_KEY),
                raw_enemy.attack_token_cost.to_string(),
                format!(
                    "must be at most {} ({})",
                    field_path(CROWD_SECTION, MAX_ATTACK_TOKENS_KEY),
                    crowd.max_attack_tokens
                ),
            ));
        }
    }
    let potions = potions(&raw.potions)?;
    let magic = magic(&raw.magic)?;
    let look = look(&raw.look)?;
    let animation = AnimationTuning {
        stride_length: positive(
            raw.animation.stride_length,
            ANIMATION_SECTION,
            STRIDE_LENGTH_KEY,
        )?,
        breath_rate: positive(
            raw.animation.breath_rate,
            ANIMATION_SECTION,
            BREATH_RATE_KEY,
        )?,
        blend_time: non_negative(raw.animation.blend_time, ANIMATION_SECTION, BLEND_TIME_KEY)?,
    };
    let values = TuningValues {
        hero,
        invulnerability_time,
        grunt,
        brute,
        dummy,
        lane_top: top,
        lane_bottom: bottom,
        depth_tolerance,
        effects,
        run,
        crowd,
        potions,
        magic,
        look,
        animation,
        stage: stage_values(&raw.stage, screen.width)?,
        boss: boss_values(&raw.boss, depth_tolerance, hero.vertical_speed)?,
        coop: coop(&raw.coop)?,
        player_looks: player_looks(&raw.player_looks)?,
        beast: beast(&raw.beast, grunt.attack().wind_up_time())?,
    };
    let encounters = encounters(&raw.stage, values.stage.stage_length, screen.width)?;
    Ok(CheckedTuning {
        values,
        waves,
        encounters,
    })
}

/// Checks the keys every fighter has; `section` is its dotted path, used in field paths.
fn fighter(raw: &RawFighter, section: &str) -> Result<FighterTuning, TuningError> {
    Ok(FighterTuning {
        horizontal_speed: positive(raw.horizontal_speed, section, HORIZONTAL_SPEED_KEY)?,
        vertical_speed: positive(raw.vertical_speed, section, VERTICAL_SPEED_KEY)?,
        max_health: positive(raw.max_health, section, MAX_HEALTH_KEY)?,
        hurtbox_width: positive(raw.hurtbox_width, section, HURTBOX_WIDTH_KEY)?,
        hurtbox_height: positive(raw.hurtbox_height, section, HURTBOX_HEIGHT_KEY)?,
        hit_stun_time: non_negative(raw.hit_stun_time, section, HIT_STUN_TIME_KEY)?,
        attack: attack(&raw.attack, &field_path(section, ATTACK_KEY))?,
    })
}

/// Checks one enemy kind's section, except its token cost against the pool (see [`validate`]).
fn enemy(raw: &RawEnemy, kind: EnemyKind) -> Result<EnemyTuning, TuningError> {
    let section = enemy_section(kind);
    let fighter = fighter(&raw.fighter, &section)?;
    let knockback_resistance =
        fraction(raw.knockback_resistance, &section, KNOCKBACK_RESISTANCE_KEY)?;
    let interruptible = match &raw.interruptible {
        RawFlag::Bool(value) => *value,
        RawFlag::NotBool(shown) => {
            return Err(invalid_value(
                &field_path(&section, INTERRUPTIBLE_KEY),
                shown.clone(),
                "must be true or false".to_string(),
            ));
        }
    };
    let attack_token_cost = whole(raw.attack_token_cost, &section, ATTACK_TOKEN_COST_KEY, 1)?;
    let points = whole(raw.points, &section, POINTS_KEY, 1)?;
    let drop_chance = fraction(raw.drop_chance, &section, DROP_CHANCE_KEY)?;
    Ok(EnemyTuning {
        fighter,
        knockback_resistance,
        interruptible,
        attack_token_cost,
        points: i64::from(points),
        drop_chance,
    })
}

/// Checks one `attack` object; `path` is its dotted path, such as `enemies.grunt.attack`.
fn attack(raw: &RawAttack, path: &str) -> Result<AttackTuning, TuningError> {
    let wind_up_time = non_negative(raw.wind_up_time, path, WIND_UP_TIME_KEY)?;
    let active_time = positive(raw.active_time, path, ACTIVE_TIME_KEY)?;
    let recovery_time = non_negative(raw.recovery_time, path, RECOVERY_TIME_KEY)?;
    let reach = positive(raw.reach, path, REACH_KEY)?;
    let height = non_negative(raw.height, path, ATTACK_HEIGHT_KEY)?;
    let damage = positive(raw.damage, path, DAMAGE_KEY)?;
    let knockback_distance = non_negative(raw.knockback_distance, path, KNOCKBACK_DISTANCE_KEY)?;
    let knockback_time = non_negative(raw.knockback_time, path, KNOCKBACK_TIME_KEY)?;
    if knockback_distance > 0.0 && knockback_time == 0.0 {
        return Err(invalid_value(
            &field_path(path, KNOCKBACK_TIME_KEY),
            raw.knockback_time.to_string(),
            format!(
                "must be greater than 0 while {} is {}",
                field_path(path, KNOCKBACK_DISTANCE_KEY),
                raw.knockback_distance
            ),
        ));
    }
    Ok(AttackTuning {
        wind_up_time,
        active_time,
        recovery_time,
        reach,
        height,
        damage,
        knockback_distance,
        knockback_time,
    })
}

/// Checks a list of waves read from `list_path` (`waves.list`, or an encounter's `waves`): an
/// array holding at least one wave, each with whole numbers of grunts and brutes and at least one
/// enemy.
fn wave_list(raw: &RawList, list_path: &str) -> Result<Vec<WaveSpec>, TuningError> {
    let entries = match raw {
        RawList::Entries(entries) => entries,
        RawList::NotArray(shown) => {
            return Err(invalid_value(
                list_path,
                shown.clone(),
                "must be an array of waves".to_string(),
            ));
        }
    };
    if entries.is_empty() {
        return Err(invalid_value(
            list_path,
            "[]".to_string(),
            "must hold at least one wave".to_string(),
        ));
    }
    let mut list = Vec::with_capacity(entries.len());
    for (index, entry) in entries.iter().enumerate() {
        let path = indexed_path(list_path, index);
        let spec = WaveSpec {
            grunts: whole(entry.grunts, &path, GRUNTS_KEY, 0)?,
            brutes: whole(entry.brutes, &path, BRUTES_KEY, 0)?,
            beast_riders: whole(entry.beast_riders, &path, BEAST_RIDERS_KEY, 0)?,
        };
        if spec.total() == 0 {
            return Err(invalid_value(
                &path,
                "0 grunts and 0 brutes".to_string(),
                "must hold at least one enemy".to_string(),
            ));
        }
        list.push(spec);
    }
    Ok(list)
}

/// Checks the `stage` section's single values against the screen's `width`.
fn stage_values(raw: &RawStage, width: f32) -> Result<StageTuning, TuningError> {
    let stage_length = checked(
        raw.stage_length,
        STAGE_SECTION,
        STAGE_LENGTH_KEY,
        &format!("must be a finite number >= the screen width ({width})"),
        |v| v >= width,
    )?;
    let camera_lead = checked(
        raw.camera_lead,
        STAGE_SECTION,
        CAMERA_LEAD_KEY,
        &format!("must be a finite number from 0 to the screen width ({width})"),
        |v| (0.0..=width).contains(&v),
    )?;
    Ok(StageTuning {
        stage_length,
        camera_lead,
        camera_smoothing: positive(raw.camera_smoothing, STAGE_SECTION, CAMERA_SMOOTHING_KEY)?,
        potion_despawn_margin: non_negative(
            raw.potion_despawn_margin,
            STAGE_SECTION,
            POTION_DESPAWN_MARGIN_KEY,
        )?,
        go_sign_distance: positive(raw.go_sign_distance, STAGE_SECTION, GO_SIGN_DISTANCE_KEY)?,
    })
}

/// Checks `stage.encounters` against the checked `stage_length` and the screen's `width`.
fn encounters(
    raw: &RawStage,
    stage_length: f32,
    width: f32,
) -> Result<Vec<EncounterSpec>, TuningError> {
    let path = field_path(STAGE_SECTION, ENCOUNTERS_KEY);
    let entries = match &raw.encounters {
        RawEncounters::Entries(entries) => entries,
        RawEncounters::NotArray(shown) => {
            return Err(invalid_value(
                &path,
                shown.clone(),
                "must be an array of encounters".to_string(),
            ));
        }
    };
    if entries.is_empty() {
        return Err(invalid_value(
            &path,
            "[]".to_string(),
            "must hold at least one encounter".to_string(),
        ));
    }
    let last_x = stage_length - width;
    let mut encounters: Vec<EncounterSpec> = Vec::with_capacity(entries.len());
    for (index, entry) in entries.iter().enumerate() {
        let entry_path = indexed_path(&path, index);
        let x = checked(
            entry.x,
            &entry_path,
            ENCOUNTER_X_KEY,
            &format!(
                "must be a finite number from 0 to {} - the screen width ({last_x})",
                field_path(STAGE_SECTION, STAGE_LENGTH_KEY)
            ),
            |v| (0.0..=last_x).contains(&v),
        )?;
        if let Some(previous) = encounters.last()
            && x <= previous.x
        {
            return Err(invalid_value(
                &field_path(&entry_path, ENCOUNTER_X_KEY),
                entry.x.to_string(),
                format!(
                    "must be greater than the previous encounter's x ({})",
                    previous.x
                ),
            ));
        }
        let waves_path = field_path(&entry_path, ENCOUNTER_WAVES_KEY);
        let kind_path = field_path(&entry_path, ENCOUNTER_KIND_KEY);
        let is_boss = match &entry.kind {
            None => false,
            Some(RawText::Text(kind)) if kind == KIND_WAVES => false,
            Some(RawText::Text(kind)) if kind == KIND_BOSS => true,
            Some(RawText::Text(kind)) => {
                return Err(invalid_value(
                    &kind_path,
                    format!("{kind:?}"),
                    format!("must be \"{KIND_WAVES}\" or \"{KIND_BOSS}\""),
                ));
            }
            Some(RawText::NotText(shown)) => {
                return Err(invalid_value(
                    &kind_path,
                    shown.clone(),
                    format!("must be \"{KIND_WAVES}\" or \"{KIND_BOSS}\""),
                ));
            }
        };
        let content = if is_boss {
            if entry.waves.is_some() {
                return Err(invalid_value(
                    &waves_path,
                    "a list".to_string(),
                    "must be absent: a boss encounter has no waves".to_string(),
                ));
            }
            if index + 1 != entries.len() {
                return Err(invalid_value(
                    &kind_path,
                    format!("{KIND_BOSS:?}"),
                    "is allowed only on the last encounter".to_string(),
                ));
            }
            EncounterContent::Boss
        } else {
            let Some(list) = &entry.waves else {
                return Err(TuningError::MissingField {
                    path: TUNING_PATH.to_string(),
                    field: waves_path,
                });
            };
            EncounterContent::Waves(wave_list(list, &waves_path)?)
        };
        encounters.push(EncounterSpec { x, content });
    }
    Ok(encounters)
}

/// Checks the `boss` section. The Charge's warning must leave the time to step out of its depth
/// band (`depth_tolerance` at the hero's `hero_vertical_speed`) plus its reaction margin (FR-005).
fn boss_values(
    raw: &RawBoss,
    depth_tolerance: f32,
    hero_vertical_speed: f32,
) -> Result<BossTuning, TuningError> {
    let s = BOSS_SECTION;
    let charge_path = field_path(s, CHARGE_KEY);
    let c = &charge_path;
    let charge_knockback_distance =
        non_negative(raw.charge.knockback_distance, c, KNOCKBACK_DISTANCE_KEY)?;
    let charge_knockback_time = non_negative(raw.charge.knockback_time, c, KNOCKBACK_TIME_KEY)?;
    if charge_knockback_distance > 0.0 && charge_knockback_time == 0.0 {
        return Err(invalid_value(
            &field_path(c, KNOCKBACK_TIME_KEY),
            raw.charge.knockback_time.to_string(),
            format!(
                "must be greater than 0 while {} is {}",
                field_path(c, KNOCKBACK_DISTANCE_KEY),
                raw.charge.knockback_distance
            ),
        ));
    }
    let reaction_margin = non_negative(raw.charge.reaction_margin, c, REACTION_MARGIN_KEY)?;
    let floor = depth_tolerance / hero_vertical_speed + reaction_margin;
    let wind_up_time = checked(
        raw.charge.wind_up_time,
        c,
        WIND_UP_TIME_KEY,
        &format!(
            "must be at least {floor} (the time to step out of the charge's depth band, \
             lane.depth_tolerance / hero.vertical_speed, plus {})",
            field_path(c, REACTION_MARGIN_KEY)
        ),
        |v| v >= floor,
    )?;
    let charge = ChargeTuning {
        back_off_speed: positive(raw.charge.back_off_speed, c, BACK_OFF_SPEED_KEY)?,
        align_speed: positive(raw.charge.align_speed, c, ALIGN_SPEED_KEY)?,
        align_max_time: positive(raw.charge.align_max_time, c, ALIGN_MAX_TIME_KEY)?,
        wind_up_time,
        speed: positive(raw.charge.speed, c, SPEED_KEY)?,
        damage: non_negative(raw.charge.damage, c, DAMAGE_KEY)?,
        knockback_distance: charge_knockback_distance,
        knockback_time: charge_knockback_time,
        stun_time: positive(raw.charge.stun_time, c, STUN_TIME_KEY)?,
    };
    let phase_one = phase_values(&raw.phase_one, &field_path(s, PHASE_ONE_KEY))?;
    let phase_two = phase_values(&raw.phase_two, &field_path(s, PHASE_TWO_KEY))?;
    if phase_two.pause_max > phase_one.pause_max {
        return Err(invalid_value(
            &field_path(&field_path(s, PHASE_TWO_KEY), PAUSE_MAX_KEY),
            raw.phase_two.pause_max.to_string(),
            format!(
                "must be at most {} ({}): phase two attacks more often",
                field_path(&field_path(s, PHASE_ONE_KEY), PAUSE_MAX_KEY),
                raw.phase_one.pause_max
            ),
        ));
    }
    Ok(BossTuning {
        max_health: positive(raw.max_health, s, MAX_HEALTH_KEY)?,
        hurtbox_width: positive(raw.hurtbox_width, s, HURTBOX_WIDTH_KEY)?,
        hurtbox_height: positive(raw.hurtbox_height, s, HURTBOX_HEIGHT_KEY)?,
        horizontal_speed: positive(raw.horizontal_speed, s, HORIZONTAL_SPEED_KEY)?,
        vertical_speed: positive(raw.vertical_speed, s, VERTICAL_SPEED_KEY)?,
        entry_speed: positive(raw.entry_speed, s, ENTRY_SPEED_KEY)?,
        knockback_resistance: fraction(raw.knockback_resistance, s, KNOCKBACK_RESISTANCE_KEY)?,
        points: i64::from(whole(raw.points, s, POINTS_KEY, 1)?),
        close_range: positive(raw.close_range, s, CLOSE_RANGE_KEY)?,
        approach_max_time: positive(raw.approach_max_time, s, APPROACH_MAX_TIME_KEY)?,
        phase_threshold: checked(
            raw.phase_threshold,
            s,
            PHASE_THRESHOLD_KEY,
            "must be a finite number above 0 and below 1",
            |v| v > 0.0 && v < 1.0,
        )?,
        max_repeat: whole(raw.max_repeat, s, MAX_REPEAT_KEY, 1)?,
        stun_time: positive(raw.stun_time, s, STUN_TIME_KEY)?,
        stagger_guard_time: non_negative(raw.stagger_guard_time, s, STAGGER_GUARD_TIME_KEY)?,
        phase_shift_time: positive(raw.phase_shift_time, s, PHASE_SHIFT_TIME_KEY)?,
        summon_time: positive(raw.summon_time, s, SUMMON_TIME_KEY)?,
        summon_count: whole(raw.summon_count, s, SUMMON_COUNT_KEY, 0)?,
        death_time: positive(raw.death_time, s, DEATH_TIME_KEY)?,
        beat_time: positive(raw.beat_time, s, BEAT_TIME_KEY)?,
        cleave: attack(&raw.cleave, &field_path(s, CLEAVE_KEY))?,
        charge,
        phase_one,
        phase_two,
    })
}

/// Checks one of the boss's phases; `path` is `boss.phase_one` or `boss.phase_two`.
fn phase_values(raw: &RawPhase, path: &str) -> Result<PhaseTuning, TuningError> {
    let cleave_weight = non_negative(raw.cleave_weight, path, CLEAVE_WEIGHT_KEY)?;
    let charge_weight = non_negative(raw.charge_weight, path, CHARGE_WEIGHT_KEY)?;
    if cleave_weight == 0.0 && charge_weight == 0.0 {
        return Err(invalid_value(
            &field_path(path, CLEAVE_WEIGHT_KEY),
            "0".to_string(),
            format!(
                "must be above 0 while {} is 0",
                field_path(path, CHARGE_WEIGHT_KEY)
            ),
        ));
    }
    let pause_min = positive(raw.pause_min, path, PAUSE_MIN_KEY)?;
    let pause_max = checked(
        raw.pause_max,
        path,
        PAUSE_MAX_KEY,
        &format!(
            "must be a finite number >= {} ({})",
            field_path(path, PAUSE_MIN_KEY),
            raw.pause_min
        ),
        |v| v >= pause_min,
    )?;
    Ok(PhaseTuning {
        cleave_weight,
        charge_weight,
        pause_min,
        pause_max,
    })
}

/// Checks the `waves` section.
fn waves(raw: &RawWaves) -> Result<WaveTuning, TuningError> {
    let list = wave_list(&raw.list, &field_path(WAVES_SECTION, LIST_KEY))?;
    let extra_grunts_per_wave = whole(
        raw.extra_grunts_per_wave,
        WAVES_SECTION,
        EXTRA_GRUNTS_PER_WAVE_KEY,
        0,
    )?;
    let brute_every_waves = whole(
        raw.brute_every_waves,
        WAVES_SECTION,
        BRUTE_EVERY_WAVES_KEY,
        0,
    )?;
    if extra_grunts_per_wave == 0 && brute_every_waves == 0 {
        return Err(invalid_value(
            &field_path(WAVES_SECTION, EXTRA_GRUNTS_PER_WAVE_KEY),
            "0".to_string(),
            format!(
                "must be above 0 while {} is 0, so waves keep growing",
                field_path(WAVES_SECTION, BRUTE_EVERY_WAVES_KEY)
            ),
        ));
    }
    Ok(WaveTuning {
        list,
        extra_grunts_per_wave,
        brute_every_waves,
        spawn_interval: non_negative(raw.spawn_interval, WAVES_SECTION, SPAWN_INTERVAL_KEY)?,
        breather_time: non_negative(raw.breather_time, WAVES_SECTION, BREATHER_TIME_KEY)?,
        banner_time: non_negative(raw.banner_time, WAVES_SECTION, BANNER_TIME_KEY)?,
        max_on_screen: whole(raw.max_on_screen, WAVES_SECTION, MAX_ON_SCREEN_KEY, 1)?,
    })
}

/// Checks the `crowd` section.
fn crowd(raw: &RawCrowd) -> Result<CrowdTuning, TuningError> {
    Ok(CrowdTuning {
        max_attack_tokens: whole(
            raw.max_attack_tokens,
            CROWD_SECTION,
            MAX_ATTACK_TOKENS_KEY,
            1,
        )?,
        waiting_distance: positive(raw.waiting_distance, CROWD_SECTION, WAITING_DISTANCE_KEY)?,
        drift_speed: non_negative(raw.drift_speed, CROWD_SECTION, DRIFT_SPEED_KEY)?,
        separation_radius: non_negative(
            raw.separation_radius,
            CROWD_SECTION,
            SEPARATION_RADIUS_KEY,
        )?,
        max_wait_time: non_negative(raw.max_wait_time, CROWD_SECTION, MAX_WAIT_TIME_KEY)?,
        target_switch_margin: non_negative(
            raw.target_switch_margin,
            CROWD_SECTION,
            TARGET_SWITCH_MARGIN_KEY,
        )?,
    })
}

/// Checks the `coop` section.
fn coop(raw: &RawCoop) -> Result<CoopTuning, TuningError> {
    let s = COOP_SECTION;
    Ok(CoopTuning {
        extra_grunts_per_wave: whole(raw.extra_grunts_per_wave, s, EXTRA_GRUNTS_PER_WAVE_KEY, 0)?,
        extra_brutes_every_n_waves: whole(
            raw.extra_brutes_every_n_waves,
            s,
            EXTRA_BRUTES_EVERY_N_WAVES_KEY,
            0,
        )?,
        extra_attack_tokens: whole(raw.extra_attack_tokens, s, EXTRA_ATTACK_TOKENS_KEY, 0)?,
        boss_health_multiplier: at_least_one(
            raw.boss_health_multiplier,
            s,
            BOSS_HEALTH_MULTIPLIER_KEY,
        )?,
        revive_health_share: positive_fraction(
            raw.revive_health_share,
            s,
            REVIVE_HEALTH_SHARE_KEY,
        )?,
    })
}

/// Checks the `beast` section. The tail's wind-up may not be shorter than the grunt's, so the
/// enemy beast's warning is at least as readable as a grunt's blow (research R11). The hero
/// rider's sweep has its own timing in `tail_by_hero`, which this floor does not bound.
fn beast(raw: &RawBeast, grunt_wind_up: f32) -> Result<BeastTuning, TuningError> {
    let speeds = |raw: &RawSpeeds, key: &str| -> Result<RideSpeeds, TuningError> {
        let path = field_path(BEAST_SECTION, key);
        Ok(RideSpeeds {
            horizontal_speed: positive(raw.horizontal_speed, &path, HORIZONTAL_SPEED_KEY)?,
            vertical_speed: positive(raw.vertical_speed, &path, VERTICAL_SPEED_KEY)?,
        })
    };
    let tail_path = field_path(BEAST_SECTION, TAIL_KEY);
    checked(
        raw.tail.wind_up_time,
        &tail_path,
        WIND_UP_TIME_KEY,
        &format!(
            "must be a finite number > 0 and >= {} ({grunt_wind_up})",
            attack_path(&enemy_section(EnemyKind::Grunt), WIND_UP_TIME_KEY)
        ),
        |v| v > 0.0 && v >= grunt_wind_up,
    )?;
    positive(raw.tail.recovery_time, &tail_path, RECOVERY_TIME_KEY)?;
    positive(raw.tail.height, &tail_path, ATTACK_HEIGHT_KEY)?;
    let tail = attack(&raw.tail, &tail_path)?;
    let by_hero_path = field_path(BEAST_SECTION, TAIL_BY_HERO_KEY);
    let by_hero = attack(
        &RawAttack {
            wind_up_time: raw.tail_by_hero.wind_up_time,
            active_time: raw.tail_by_hero.active_time,
            recovery_time: raw.tail_by_hero.recovery_time,
            damage: raw.tail_by_hero.damage,
            knockback_distance: raw.tail_by_hero.knockback_distance,
            knockback_time: raw.tail_by_hero.knockback_time,
            ..raw.tail
        },
        &by_hero_path,
    )?;
    positive(
        raw.tail_by_hero.recovery_time,
        &by_hero_path,
        RECOVERY_TIME_KEY,
    )?;
    Ok(BeastTuning {
        body_width: positive(raw.body_width, BEAST_SECTION, BODY_WIDTH_KEY)?,
        body_height: positive(raw.body_height, BEAST_SECTION, BODY_HEIGHT_KEY)?,
        grunt_speeds: speeds(&raw.grunt_speeds, GRUNT_SPEEDS_KEY)?,
        hero_speeds: speeds(&raw.hero_speeds, HERO_SPEEDS_KEY)?,
        tail,
        tail_depth_tolerance: positive(raw.tail_depth_tolerance, &tail_path, DEPTH_TOLERANCE_KEY)?,
        tail_by_hero: TailHit {
            wind_up_time: by_hero.wind_up_time,
            active_time: by_hero.active_time,
            recovery_time: by_hero.recovery_time,
            damage: by_hero.damage,
            knockback_distance: by_hero.knockback_distance,
            knockback_time: by_hero.knockback_time,
        },
        mount_reach: positive(raw.mount_reach, BEAST_SECTION, MOUNT_REACH_KEY)?,
        mount_depth_tolerance: positive(
            raw.mount_depth_tolerance,
            BEAST_SECTION,
            MOUNT_DEPTH_TOLERANCE_KEY,
        )?,
        depth_offset: non_negative(raw.depth_offset, BEAST_SECTION, DEPTH_OFFSET_KEY)?,
        saddle_height: non_negative(raw.saddle_height, BEAST_SECTION, SADDLE_HEIGHT_KEY)?,
        despawn_margin: non_negative(raw.despawn_margin, BEAST_SECTION, DESPAWN_MARGIN_KEY)?,
        bob_amount: non_negative(raw.bob_amount, BEAST_SECTION, BOB_AMOUNT_KEY)?,
    })
}

/// Checks `look.players`: exactly [`MAX_PLAYERS`] entries, each with two colours and an optional
/// tint.
fn player_looks(raw: &RawPlayerLooks) -> Result<[PlayerLook; MAX_PLAYERS], TuningError> {
    let path = field_path(LOOK_SECTION, PLAYERS_KEY);
    let entries = match raw {
        RawPlayerLooks::Entries(entries) if entries.len() == MAX_PLAYERS => entries,
        RawPlayerLooks::Entries(entries) => {
            return Err(invalid_value(
                &path,
                format!("{} entries", entries.len()),
                format!("must have exactly {MAX_PLAYERS} entries, one per player"),
            ));
        }
        RawPlayerLooks::NotArray(shown) => {
            return Err(invalid_value(
                &path,
                shown.clone(),
                "must be a JSON array".to_string(),
            ));
        }
    };
    let look = |index: usize| -> Result<PlayerLook, TuningError> {
        let entry_path = indexed_path(&path, index);
        let entry = &entries[index];
        Ok(PlayerLook {
            rim_color: colour(&entry.rim_color, &entry_path, RIM_COLOR_KEY)?,
            weapon_tint: colour(&entry.weapon_tint, &entry_path, WEAPON_TINT_KEY)?,
            tint_color: match &entry.tint_color {
                Some(raw) => colour(raw, &entry_path, TINT_COLOR_KEY)?,
                None => DEFAULT_TINT_COLOR,
            },
            tint_strength: fraction(
                entry.tint_strength.unwrap_or(0.0),
                &entry_path,
                TINT_STRENGTH_KEY,
            )?,
        })
    };
    Ok([look(0)?, look(1)?])
}

/// Checks the `potions` section.
fn potions(raw: &RawPotions) -> Result<PotionTuning, TuningError> {
    let lifetime = positive(raw.lifetime, POTIONS_SECTION, LIFETIME_KEY)?;
    let blink_time = non_negative(raw.blink_time, POTIONS_SECTION, BLINK_TIME_KEY)?;
    if blink_time > lifetime {
        return Err(invalid_value(
            &field_path(POTIONS_SECTION, BLINK_TIME_KEY),
            raw.blink_time.to_string(),
            format!(
                "must be at most {} ({})",
                field_path(POTIONS_SECTION, LIFETIME_KEY),
                raw.lifetime
            ),
        ));
    }
    Ok(PotionTuning {
        health_odds: fraction(raw.health_odds, POTIONS_SECTION, HEALTH_ODDS_KEY)?,
        lifetime,
        blink_time,
        heal_amount: positive(raw.heal_amount, POTIONS_SECTION, HEAL_AMOUNT_KEY)?,
        width: positive(raw.width, POTIONS_SECTION, WIDTH_KEY)?,
        height: positive(raw.height, POTIONS_SECTION, HEIGHT_KEY)?,
    })
}

/// Checks the `magic` section.
fn magic(raw: &RawMagic) -> Result<MagicTuning, TuningError> {
    let max_charges = whole(raw.max_charges, MAGIC_SECTION, MAX_CHARGES_KEY, 1)?;
    let damage_mode = match &raw.damage_mode {
        RawText::Text(text) if text == PER_CHARGE_MODE => SpellDamageMode::PerCharge,
        RawText::Text(text) if text == FLAT_MODE => SpellDamageMode::Flat,
        RawText::Text(shown) | RawText::NotText(shown) => {
            return Err(invalid_value(
                &field_path(MAGIC_SECTION, DAMAGE_MODE_KEY),
                format!("{shown:?}"),
                format!("must be \"{PER_CHARGE_MODE}\" or \"{FLAT_MODE}\""),
            ));
        }
    };
    Ok(MagicTuning {
        max_charges,
        damage_mode,
        damage_per_charge: positive(raw.damage_per_charge, MAGIC_SECTION, DAMAGE_PER_CHARGE_KEY)?,
        flat_damage: positive(raw.flat_damage, MAGIC_SECTION, FLAT_DAMAGE_KEY)?,
        cast_time: positive(raw.cast_time, MAGIC_SECTION, CAST_TIME_KEY)?,
        knockdown_time: positive(raw.knockdown_time, MAGIC_SECTION, KNOCKDOWN_TIME_KEY)?,
        knockdown_push_distance: non_negative(
            raw.knockdown_push_distance,
            MAGIC_SECTION,
            KNOCKDOWN_PUSH_DISTANCE_KEY,
        )?,
        knockdown_push_time: positive(
            raw.knockdown_push_time,
            MAGIC_SECTION,
            KNOCKDOWN_PUSH_TIME_KEY,
        )?,
    })
}

/// Accepts a finite fraction from 0 to 1, naming `section.key` otherwise.
fn fraction(raw: f64, section: &str, key: &str) -> Result<f32, TuningError> {
    checked(
        raw,
        section,
        key,
        "must be a finite number from 0 to 1",
        |v| (0.0..=1.0).contains(&v),
    )
}

/// Accepts a finite fraction from 0 to 0.5, naming `section.key` otherwise.
fn up_to_half(raw: f64, section: &str, key: &str) -> Result<f32, TuningError> {
    checked(
        raw,
        section,
        key,
        "must be a finite number from 0 to 0.5",
        |v| (0.0..=0.5).contains(&v),
    )
}

/// Accepts a finite fraction above 0 and at most 1, naming `section.key` otherwise.
fn positive_fraction(raw: f64, section: &str, key: &str) -> Result<f32, TuningError> {
    checked(
        raw,
        section,
        key,
        "must be a finite number above 0 and at most 1",
        |v| v > 0.0 && v <= 1.0,
    )
}

/// Accepts a finite value `>= 1`, naming `section.key` otherwise.
fn at_least_one(raw: f64, section: &str, key: &str) -> Result<f32, TuningError> {
    checked(raw, section, key, "must be a finite number >= 1", |v| {
        v >= 1.0
    })
}

/// Accepts `"#rrggbb"` text as a colour, naming `section.key` otherwise.
fn colour(raw: &RawText, section: &str, key: &str) -> Result<Rgb, TuningError> {
    let parsed = match raw {
        RawText::Text(text) => Rgb::parse_hex(text),
        RawText::NotText(_) => None,
    };
    parsed.ok_or_else(|| {
        let (RawText::Text(shown) | RawText::NotText(shown)) = raw;
        invalid_value(
            &field_path(section, key),
            format!("{shown:?}"),
            "must be a colour like \"#9a2412\" (# and six hex digits)".to_string(),
        )
    })
}

/// Accepts a finite value `>= 0`, naming `section.key` otherwise.
fn non_negative(raw: f64, section: &str, key: &str) -> Result<f32, TuningError> {
    checked(raw, section, key, "must be a finite number >= 0", |v| {
        v >= 0.0
    })
}

/// Accepts a finite value `> 0`, naming `section.key` otherwise.
fn positive(raw: f64, section: &str, key: &str) -> Result<f32, TuningError> {
    checked(raw, section, key, "must be a finite number > 0", |v| {
        v > 0.0
    })
}

/// Accepts a whole number from `min` up to `u32::MAX`, naming `section.key` otherwise.
fn whole(raw: f64, section: &str, key: &str, min: u32) -> Result<u32, TuningError> {
    let fits = raw.is_finite() && raw.fract() == 0.0 && raw >= f64::from(min);
    if fits && raw <= f64::from(u32::MAX) {
        Ok(raw as u32)
    } else {
        Err(invalid_value(
            &field_path(section, key),
            raw.to_string(),
            format!("must be a whole number >= {min}"),
        ))
    }
}

/// The key of an enemy kind's section inside `enemies`.
fn kind_key(kind: EnemyKind) -> &'static str {
    match kind {
        EnemyKind::Grunt => "grunt",
        EnemyKind::Brute => "brute",
    }
}

/// The dotted path of an enemy kind's section, such as `enemies.brute`.
fn enemy_section(kind: EnemyKind) -> String {
    field_path(ENEMIES_SECTION, kind_key(kind))
}

/// The path of one entry of the list at `list_path`, counted from 0 as in the file:
/// `waves.list[2]`, `stage.encounters[1]`.
fn indexed_path(list_path: &str, index: usize) -> String {
    format!("{list_path}[{index}]")
}

/// The dotted path of a key in a fighter's `attack` object, such as `enemies.grunt.attack.reach`.
fn attack_path(section: &str, key: &str) -> String {
    field_path(&field_path(section, ATTACK_KEY), key)
}

/// Reads [`TUNING_PATH`] and returns its values unchecked; [`validate`] checks them.
///
/// Every call rereads the file from disk, so edits made while the game runs are picked up.
/// Unknown keys are ignored, so sections can be added before the code that reads them.
pub fn read_raw_tuning() -> Result<RawTuning, TuningError> {
    let root = read_json_object()?;
    let hero = object_field(&root, HERO_SECTION, HERO_SECTION)?;
    let enemies = object_field(&root, ENEMIES_SECTION, ENEMIES_SECTION)?;
    let dummy = object_field(&root, DUMMY_SECTION, DUMMY_SECTION)?;
    let lane = object_field(&root, LANE_SECTION, LANE_SECTION)?;
    let effects = object_field(&root, EFFECTS_SECTION, EFFECTS_SECTION)?;
    let run = object_field(&root, RUN_SECTION, RUN_SECTION)?;
    let waves = object_field(&root, WAVES_SECTION, WAVES_SECTION)?;
    let crowd = object_field(&root, CROWD_SECTION, CROWD_SECTION)?;
    let potions = object_field(&root, POTIONS_SECTION, POTIONS_SECTION)?;
    let magic = object_field(&root, MAGIC_SECTION, MAGIC_SECTION)?;
    let look = object_field(&root, LOOK_SECTION, LOOK_SECTION)?;
    let animation = object_field(&root, ANIMATION_SECTION, ANIMATION_SECTION)?;
    let stage = object_field(&root, STAGE_SECTION, STAGE_SECTION)?;
    let boss = object_field(&root, BOSS_SECTION, BOSS_SECTION)?;
    let coop = object_field(&root, COOP_SECTION, COOP_SECTION)?;
    let beast = object_field(&root, BEAST_SECTION, BEAST_SECTION)?;
    Ok(RawTuning {
        hero: read_fighter(&hero, HERO_SECTION)?,
        invulnerability_time: number_in(&hero, HERO_SECTION, INVULNERABILITY_TIME_KEY)?,
        grunt: read_enemy(&enemies, EnemyKind::Grunt)?,
        brute: read_enemy(&enemies, EnemyKind::Brute)?,
        dummy_hurtbox_width: number_in(&dummy, DUMMY_SECTION, HURTBOX_WIDTH_KEY)?,
        dummy_hurtbox_height: number_in(&dummy, DUMMY_SECTION, HURTBOX_HEIGHT_KEY)?,
        lane_top: number_in(&lane, LANE_SECTION, LANE_TOP_KEY)?,
        lane_bottom: number_in(&lane, LANE_SECTION, LANE_BOTTOM_KEY)?,
        depth_tolerance: number_in(&lane, LANE_SECTION, DEPTH_TOLERANCE_KEY)?,
        hit_stop_time: number_in(&effects, EFFECTS_SECTION, HIT_STOP_TIME_KEY)?,
        flash_time: number_in(&effects, EFFECTS_SECTION, FLASH_TIME_KEY)?,
        shake_strength: number_in(&effects, EFFECTS_SECTION, SHAKE_STRENGTH_KEY)?,
        shake_time: number_in(&effects, EFFECTS_SECTION, SHAKE_TIME_KEY)?,
        death_fade_time: number_in(&run, RUN_SECTION, DEATH_FADE_TIME_KEY)?,
        waves: read_waves(&waves)?,
        crowd: RawCrowd {
            max_attack_tokens: number_in(&crowd, CROWD_SECTION, MAX_ATTACK_TOKENS_KEY)?,
            waiting_distance: number_in(&crowd, CROWD_SECTION, WAITING_DISTANCE_KEY)?,
            drift_speed: number_in(&crowd, CROWD_SECTION, DRIFT_SPEED_KEY)?,
            separation_radius: number_in(&crowd, CROWD_SECTION, SEPARATION_RADIUS_KEY)?,
            max_wait_time: number_in(&crowd, CROWD_SECTION, MAX_WAIT_TIME_KEY)?,
            target_switch_margin: number_in(&crowd, CROWD_SECTION, TARGET_SWITCH_MARGIN_KEY)?,
        },
        potions: RawPotions {
            health_odds: number_in(&potions, POTIONS_SECTION, HEALTH_ODDS_KEY)?,
            lifetime: number_in(&potions, POTIONS_SECTION, LIFETIME_KEY)?,
            blink_time: number_in(&potions, POTIONS_SECTION, BLINK_TIME_KEY)?,
            heal_amount: number_in(&potions, POTIONS_SECTION, HEAL_AMOUNT_KEY)?,
            width: number_in(&potions, POTIONS_SECTION, WIDTH_KEY)?,
            height: number_in(&potions, POTIONS_SECTION, HEIGHT_KEY)?,
        },
        magic: RawMagic {
            max_charges: number_in(&magic, MAGIC_SECTION, MAX_CHARGES_KEY)?,
            damage_mode: text_in(&magic, MAGIC_SECTION, DAMAGE_MODE_KEY)?,
            damage_per_charge: number_in(&magic, MAGIC_SECTION, DAMAGE_PER_CHARGE_KEY)?,
            flat_damage: number_in(&magic, MAGIC_SECTION, FLAT_DAMAGE_KEY)?,
            cast_time: number_in(&magic, MAGIC_SECTION, CAST_TIME_KEY)?,
            knockdown_time: number_in(&magic, MAGIC_SECTION, KNOCKDOWN_TIME_KEY)?,
            knockdown_push_distance: number_in(&magic, MAGIC_SECTION, KNOCKDOWN_PUSH_DISTANCE_KEY)?,
            knockdown_push_time: number_in(&magic, MAGIC_SECTION, KNOCKDOWN_PUSH_TIME_KEY)?,
        },
        look: read_look(&look)?,
        animation: RawAnimation {
            stride_length: number_in(&animation, ANIMATION_SECTION, STRIDE_LENGTH_KEY)?,
            breath_rate: number_in(&animation, ANIMATION_SECTION, BREATH_RATE_KEY)?,
            blend_time: number_in(&animation, ANIMATION_SECTION, BLEND_TIME_KEY)?,
        },
        stage: read_stage(&stage)?,
        boss: read_boss(&boss)?,
        coop: RawCoop {
            extra_grunts_per_wave: number_in(&coop, COOP_SECTION, EXTRA_GRUNTS_PER_WAVE_KEY)?,
            extra_brutes_every_n_waves: number_in(
                &coop,
                COOP_SECTION,
                EXTRA_BRUTES_EVERY_N_WAVES_KEY,
            )?,
            extra_attack_tokens: number_in(&coop, COOP_SECTION, EXTRA_ATTACK_TOKENS_KEY)?,
            boss_health_multiplier: number_in(&coop, COOP_SECTION, BOSS_HEALTH_MULTIPLIER_KEY)?,
            revive_health_share: number_in(&coop, COOP_SECTION, REVIVE_HEALTH_SHARE_KEY)?,
        },
        player_looks: read_player_looks(&look)?,
        beast: read_beast(&beast)?,
    })
}

/// Reads the `beast` section, including its speeds, `tail` and `tail_by_hero` objects.
fn read_beast(object: &VarDictionary) -> Result<RawBeast, TuningError> {
    let speeds = |key: &str| -> Result<RawSpeeds, TuningError> {
        let path = field_path(BEAST_SECTION, key);
        let speeds = object_field(object, key, &path)?;
        Ok(RawSpeeds {
            horizontal_speed: number_in(&speeds, &path, HORIZONTAL_SPEED_KEY)?,
            vertical_speed: number_in(&speeds, &path, VERTICAL_SPEED_KEY)?,
        })
    };
    let tail_path = field_path(BEAST_SECTION, TAIL_KEY);
    let tail = object_field(object, TAIL_KEY, &tail_path)?;
    let by_hero_path = field_path(BEAST_SECTION, TAIL_BY_HERO_KEY);
    let by_hero = object_field(object, TAIL_BY_HERO_KEY, &by_hero_path)?;
    Ok(RawBeast {
        body_width: number_in(object, BEAST_SECTION, BODY_WIDTH_KEY)?,
        body_height: number_in(object, BEAST_SECTION, BODY_HEIGHT_KEY)?,
        grunt_speeds: speeds(GRUNT_SPEEDS_KEY)?,
        hero_speeds: speeds(HERO_SPEEDS_KEY)?,
        tail: read_attack(&tail, &tail_path)?,
        tail_depth_tolerance: number_in(&tail, &tail_path, DEPTH_TOLERANCE_KEY)?,
        tail_by_hero: RawTailHit {
            wind_up_time: number_in(&by_hero, &by_hero_path, WIND_UP_TIME_KEY)?,
            active_time: number_in(&by_hero, &by_hero_path, ACTIVE_TIME_KEY)?,
            recovery_time: number_in(&by_hero, &by_hero_path, RECOVERY_TIME_KEY)?,
            damage: number_in(&by_hero, &by_hero_path, DAMAGE_KEY)?,
            knockback_distance: number_in(&by_hero, &by_hero_path, KNOCKBACK_DISTANCE_KEY)?,
            knockback_time: number_in(&by_hero, &by_hero_path, KNOCKBACK_TIME_KEY)?,
        },
        mount_reach: number_in(object, BEAST_SECTION, MOUNT_REACH_KEY)?,
        mount_depth_tolerance: number_in(object, BEAST_SECTION, MOUNT_DEPTH_TOLERANCE_KEY)?,
        depth_offset: number_in(object, BEAST_SECTION, DEPTH_OFFSET_KEY)?,
        saddle_height: number_in(object, BEAST_SECTION, SADDLE_HEIGHT_KEY)?,
        despawn_margin: number_in(object, BEAST_SECTION, DESPAWN_MARGIN_KEY)?,
        bob_amount: number_in(object, BEAST_SECTION, BOB_AMOUNT_KEY)?,
    })
}

/// Reads `look.players` from the already-read `look` object.
fn read_player_looks(look: &VarDictionary) -> Result<RawPlayerLooks, TuningError> {
    let path = field_path(LOOK_SECTION, PLAYERS_KEY);
    let value = required(look, PLAYERS_KEY, &path)?;
    let Ok(array) = value.try_to::<VarArray>() else {
        return Ok(RawPlayerLooks::NotArray(value.to_string()));
    };
    let mut entries = Vec::with_capacity(array.len());
    for (index, item) in array.iter_shared().enumerate() {
        let entry_path = indexed_path(&path, index);
        let entry = item.try_to::<VarDictionary>().map_err(|_| {
            invalid_value(
                &entry_path,
                item.to_string(),
                "must be a JSON object".into(),
            )
        })?;
        let tint_color = match entry.get(&TINT_COLOR_KEY.to_variant()) {
            None => None,
            Some(_) => Some(text_in(&entry, &entry_path, TINT_COLOR_KEY)?),
        };
        entries.push(RawPlayerLook {
            rim_color: text_in(&entry, &entry_path, RIM_COLOR_KEY)?,
            weapon_tint: text_in(&entry, &entry_path, WEAPON_TINT_KEY)?,
            tint_color,
            tint_strength: optional_number_in(&entry, &entry_path, TINT_STRENGTH_KEY)?,
        });
    }
    Ok(RawPlayerLooks::Entries(entries))
}

/// Reads the `boss` section, including its `cleave`, `charge` and phase objects.
fn read_boss(object: &VarDictionary) -> Result<RawBoss, TuningError> {
    let s = BOSS_SECTION;
    let cleave_path = field_path(s, CLEAVE_KEY);
    let cleave = object_field(object, CLEAVE_KEY, &cleave_path)?;
    let charge_path = field_path(s, CHARGE_KEY);
    let charge = object_field(object, CHARGE_KEY, &charge_path)?;
    let phase = |key: &str| -> Result<RawPhase, TuningError> {
        let path = field_path(s, key);
        let phase = object_field(object, key, &path)?;
        Ok(RawPhase {
            cleave_weight: number_in(&phase, &path, CLEAVE_WEIGHT_KEY)?,
            charge_weight: number_in(&phase, &path, CHARGE_WEIGHT_KEY)?,
            pause_min: number_in(&phase, &path, PAUSE_MIN_KEY)?,
            pause_max: number_in(&phase, &path, PAUSE_MAX_KEY)?,
        })
    };
    let c = &charge_path;
    Ok(RawBoss {
        max_health: number_in(object, s, MAX_HEALTH_KEY)?,
        hurtbox_width: number_in(object, s, HURTBOX_WIDTH_KEY)?,
        hurtbox_height: number_in(object, s, HURTBOX_HEIGHT_KEY)?,
        horizontal_speed: number_in(object, s, HORIZONTAL_SPEED_KEY)?,
        vertical_speed: number_in(object, s, VERTICAL_SPEED_KEY)?,
        entry_speed: number_in(object, s, ENTRY_SPEED_KEY)?,
        knockback_resistance: number_in(object, s, KNOCKBACK_RESISTANCE_KEY)?,
        points: number_in(object, s, POINTS_KEY)?,
        close_range: number_in(object, s, CLOSE_RANGE_KEY)?,
        approach_max_time: number_in(object, s, APPROACH_MAX_TIME_KEY)?,
        phase_threshold: number_in(object, s, PHASE_THRESHOLD_KEY)?,
        max_repeat: number_in(object, s, MAX_REPEAT_KEY)?,
        stun_time: number_in(object, s, STUN_TIME_KEY)?,
        stagger_guard_time: number_in(object, s, STAGGER_GUARD_TIME_KEY)?,
        phase_shift_time: number_in(object, s, PHASE_SHIFT_TIME_KEY)?,
        summon_time: number_in(object, s, SUMMON_TIME_KEY)?,
        summon_count: number_in(object, s, SUMMON_COUNT_KEY)?,
        death_time: number_in(object, s, DEATH_TIME_KEY)?,
        beat_time: number_in(object, s, BEAT_TIME_KEY)?,
        cleave: read_attack(&cleave, &cleave_path)?,
        charge: RawCharge {
            back_off_speed: number_in(&charge, c, BACK_OFF_SPEED_KEY)?,
            align_speed: number_in(&charge, c, ALIGN_SPEED_KEY)?,
            align_max_time: number_in(&charge, c, ALIGN_MAX_TIME_KEY)?,
            wind_up_time: number_in(&charge, c, WIND_UP_TIME_KEY)?,
            reaction_margin: number_in(&charge, c, REACTION_MARGIN_KEY)?,
            speed: number_in(&charge, c, SPEED_KEY)?,
            damage: number_in(&charge, c, DAMAGE_KEY)?,
            knockback_distance: number_in(&charge, c, KNOCKBACK_DISTANCE_KEY)?,
            knockback_time: number_in(&charge, c, KNOCKBACK_TIME_KEY)?,
            stun_time: number_in(&charge, c, STUN_TIME_KEY)?,
        },
        phase_one: phase(PHASE_ONE_KEY)?,
        phase_two: phase(PHASE_TWO_KEY)?,
    })
}

/// Reads the `stage` section, including its encounters and each encounter's waves.
fn read_stage(object: &VarDictionary) -> Result<RawStage, TuningError> {
    let path = field_path(STAGE_SECTION, ENCOUNTERS_KEY);
    let value = required(object, ENCOUNTERS_KEY, &path)?;
    let encounters = match value.try_to::<VarArray>() {
        Err(_) => RawEncounters::NotArray(value.to_string()),
        Ok(array) => {
            let mut entries = Vec::with_capacity(array.len());
            for (index, item) in array.iter_shared().enumerate() {
                let entry_path = indexed_path(&path, index);
                let entry = item.try_to::<VarDictionary>().map_err(|_| {
                    invalid_value(
                        &entry_path,
                        item.to_string(),
                        "must be a JSON object".into(),
                    )
                })?;
                let kind = match entry.get(&ENCOUNTER_KIND_KEY.to_variant()) {
                    None => None,
                    Some(_) => Some(text_in(&entry, &entry_path, ENCOUNTER_KIND_KEY)?),
                };
                let waves = match entry.get(&ENCOUNTER_WAVES_KEY.to_variant()) {
                    None => None,
                    Some(_) => Some(list_in(
                        &entry,
                        ENCOUNTER_WAVES_KEY,
                        &field_path(&entry_path, ENCOUNTER_WAVES_KEY),
                    )?),
                };
                entries.push(RawEncounter {
                    x: number_in(&entry, &entry_path, ENCOUNTER_X_KEY)?,
                    kind,
                    waves,
                });
            }
            RawEncounters::Entries(entries)
        }
    };
    Ok(RawStage {
        stage_length: number_in(object, STAGE_SECTION, STAGE_LENGTH_KEY)?,
        camera_lead: number_in(object, STAGE_SECTION, CAMERA_LEAD_KEY)?,
        camera_smoothing: number_in(object, STAGE_SECTION, CAMERA_SMOOTHING_KEY)?,
        potion_despawn_margin: number_in(object, STAGE_SECTION, POTION_DESPAWN_MARGIN_KEY)?,
        go_sign_distance: number_in(object, STAGE_SECTION, GO_SIGN_DISTANCE_KEY)?,
        encounters,
    })
}

/// Reads the keys every fighter has, including its nested `attack` object.
fn read_fighter(object: &VarDictionary, section: &str) -> Result<RawFighter, TuningError> {
    let attack_section = field_path(section, ATTACK_KEY);
    let attack = object_field(object, ATTACK_KEY, &attack_section)?;
    Ok(RawFighter {
        horizontal_speed: number_in(object, section, HORIZONTAL_SPEED_KEY)?,
        vertical_speed: number_in(object, section, VERTICAL_SPEED_KEY)?,
        max_health: number_in(object, section, MAX_HEALTH_KEY)?,
        hurtbox_width: number_in(object, section, HURTBOX_WIDTH_KEY)?,
        hurtbox_height: number_in(object, section, HURTBOX_HEIGHT_KEY)?,
        hit_stun_time: number_in(object, section, HIT_STUN_TIME_KEY)?,
        attack: read_attack(&attack, &attack_section)?,
    })
}

/// Reads an attack object (a fighter's `attack`, the boss's `cleave`); `path` is its full path.
fn read_attack(attack: &VarDictionary, path: &str) -> Result<RawAttack, TuningError> {
    Ok(RawAttack {
        wind_up_time: number_in(attack, path, WIND_UP_TIME_KEY)?,
        active_time: number_in(attack, path, ACTIVE_TIME_KEY)?,
        recovery_time: number_in(attack, path, RECOVERY_TIME_KEY)?,
        reach: number_in(attack, path, REACH_KEY)?,
        height: number_in(attack, path, ATTACK_HEIGHT_KEY)?,
        damage: number_in(attack, path, DAMAGE_KEY)?,
        knockback_distance: number_in(attack, path, KNOCKBACK_DISTANCE_KEY)?,
        knockback_time: number_in(attack, path, KNOCKBACK_TIME_KEY)?,
    })
}

/// Reads one enemy kind's section from the `enemies` object. One reader serves every kind.
fn read_enemy(enemies: &VarDictionary, kind: EnemyKind) -> Result<RawEnemy, TuningError> {
    let section = enemy_section(kind);
    let object = object_field(enemies, kind_key(kind), &section)?;
    Ok(RawEnemy {
        fighter: read_fighter(&object, &section)?,
        knockback_resistance: number_in(&object, &section, KNOCKBACK_RESISTANCE_KEY)?,
        interruptible: bool_in(&object, &section, INTERRUPTIBLE_KEY)?,
        attack_token_cost: number_in(&object, &section, ATTACK_TOKEN_COST_KEY)?,
        points: number_in(&object, &section, POINTS_KEY)?,
        drop_chance: number_in(&object, &section, DROP_CHANCE_KEY)?,
    })
}

/// Reads the `waves` section, including its list.
fn read_waves(object: &VarDictionary) -> Result<RawWaves, TuningError> {
    Ok(RawWaves {
        list: list_in(object, LIST_KEY, &field_path(WAVES_SECTION, LIST_KEY))?,
        extra_grunts_per_wave: number_in(object, WAVES_SECTION, EXTRA_GRUNTS_PER_WAVE_KEY)?,
        brute_every_waves: number_in(object, WAVES_SECTION, BRUTE_EVERY_WAVES_KEY)?,
        spawn_interval: number_in(object, WAVES_SECTION, SPAWN_INTERVAL_KEY)?,
        breather_time: number_in(object, WAVES_SECTION, BREATHER_TIME_KEY)?,
        banner_time: number_in(object, WAVES_SECTION, BANNER_TIME_KEY)?,
        max_on_screen: number_in(object, WAVES_SECTION, MAX_ON_SCREEN_KEY)?,
    })
}

/// Reads a list of waves (`waves.list`, or an encounter's `waves`) stored under `key`; `path` is
/// its full path: an array of `{ grunts, brutes }` objects. Anything that is not an array is kept
/// as text for [`validate`] to reject; an entry that is not an object is rejected here.
fn list_in(object: &VarDictionary, key: &str, path: &str) -> Result<RawList, TuningError> {
    let value = required(object, key, path)?;
    let Ok(array) = value.try_to::<VarArray>() else {
        return Ok(RawList::NotArray(value.to_string()));
    };
    let mut entries = Vec::with_capacity(array.len());
    for (index, item) in array.iter_shared().enumerate() {
        let entry_path = indexed_path(path, index);
        let object = item.try_to::<VarDictionary>().map_err(|_| {
            invalid_value(
                &entry_path,
                item.to_string(),
                "must be a JSON object".into(),
            )
        })?;
        let beast_riders = match object.get(&BEAST_RIDERS_KEY.to_variant()) {
            None => 0.0,
            Some(_) => number_in(&object, &entry_path, BEAST_RIDERS_KEY)?,
        };
        entries.push(RawWave {
            grunts: number_in(&object, &entry_path, GRUNTS_KEY)?,
            brutes: number_in(&object, &entry_path, BRUTES_KEY)?,
            beast_riders,
        });
    }
    Ok(RawList::Entries(entries))
}

/// Reads the number at `section.key` from the already-read `section` object.
fn number_in(object: &VarDictionary, section: &str, key: &str) -> Result<f64, TuningError> {
    number_field(object, key, &field_path(section, key))
}

/// Reads the value at `section.key` as a number when the file has it, `None` when it leaves the
/// key out (an optional value with a default, M9a).
fn optional_number_in(
    object: &VarDictionary,
    section: &str,
    key: &str,
) -> Result<Option<f64>, TuningError> {
    match object.get(&key.to_variant()) {
        None => Ok(None),
        Some(_) => number_in(object, section, key).map(Some),
    }
}

/// Reads the value at `section.key` as a flag; anything but a boolean is kept as text for
/// [`validate`] to reject.
fn bool_in(object: &VarDictionary, section: &str, key: &str) -> Result<RawFlag, TuningError> {
    let value = required(object, key, &field_path(section, key))?;
    Ok(match value.get_type() {
        VariantType::BOOL => RawFlag::Bool(value.to::<bool>()),
        _ => RawFlag::NotBool(value.to_string()),
    })
}

/// Reads the value at `section.key` as text; anything but a string is kept as text for
/// [`validate`] to reject.
fn text_in(object: &VarDictionary, section: &str, key: &str) -> Result<RawText, TuningError> {
    let value = required(object, key, &field_path(section, key))?;
    Ok(match value.get_type() {
        VariantType::STRING => RawText::Text(value.to::<GString>().to_string()),
        _ => RawText::NotText(value.to_string()),
    })
}

/// Converts `raw` to `f32` and accepts it only if it is finite and passes `rule`; otherwise
/// returns an error naming `section.key`, the raw value and `requirement`.
fn checked(
    raw: f64,
    section: &str,
    key: &str,
    requirement: &str,
    rule: impl Fn(f32) -> bool,
) -> Result<f32, TuningError> {
    let value = raw as f32;
    if value.is_finite() && rule(value) {
        Ok(value)
    } else {
        Err(invalid_value(
            &field_path(section, key),
            raw.to_string(),
            requirement.to_string(),
        ))
    }
}

/// Reads and parses the tuning file, requiring a JSON object at the top level.
fn read_json_object() -> Result<VarDictionary, TuningError> {
    let unreadable = |e: std::io::Error| TuningError::Unreadable {
        path: TUNING_PATH.to_string(),
        reason: e.to_string(),
    };
    let mut file = GFile::open(TUNING_PATH, ModeFlags::READ).map_err(unreadable)?;
    let text = file.read_as_gstring_entire().map_err(unreadable)?;

    let mut json = Json::new_gd();
    if json.parse(&text) != GodotError::OK {
        return Err(TuningError::InvalidJson {
            path: TUNING_PATH.to_string(),
            // Godot counts lines from 0; editors, and the owner, count from 1.
            line: json.get_error_line() + 1,
            message: json.get_error_message().to_string(),
        });
    }
    let data = json.get_data();
    data.try_to::<VarDictionary>().map_err(|_| {
        invalid_value(
            "(top level)",
            data.to_string(),
            "must be a JSON object".into(),
        )
    })
}

/// Returns the JSON object stored under `key`; `field` is its full path, used in errors.
fn object_field(
    parent: &VarDictionary,
    key: &str,
    field: &str,
) -> Result<VarDictionary, TuningError> {
    let value = required(parent, key, field)?;
    value
        .try_to::<VarDictionary>()
        .map_err(|_| invalid_value(field, value.to_string(), "must be a JSON object".into()))
}

/// Returns the JSON number stored under `key`; `field` is its full path, used in errors.
fn number_field(parent: &VarDictionary, key: &str, field: &str) -> Result<f64, TuningError> {
    let value = required(parent, key, field)?;
    // Godot's JSON parser yields FLOAT for every number; INT is accepted in case that changes.
    match value.get_type() {
        VariantType::FLOAT => value.try_to::<f64>(),
        VariantType::INT => value.try_to::<i64>().map(|n| n as f64),
        other => {
            return Err(invalid_value(
                field,
                format!("{value:?}"),
                format!(
                    "must be a number, not {}",
                    format!("{other:?}").to_lowercase()
                ),
            ));
        }
    }
    .map_err(|e| invalid_value(field, value.to_string(), e.to_string()))
}

/// Looks up `key`, turning absence into a [`TuningError::MissingField`] naming `field`.
fn required(parent: &VarDictionary, key: &str, field: &str) -> Result<Variant, TuningError> {
    parent
        .get(&key.to_variant())
        .ok_or_else(|| TuningError::MissingField {
            path: TUNING_PATH.to_string(),
            field: field.to_string(),
        })
}

fn invalid_value(field: &str, value: String, reason: String) -> TuningError {
    TuningError::InvalidValue {
        path: TUNING_PATH.to_string(),
        field: field.to_string(),
        value,
        reason,
    }
}

/// The dotted path of a field, as written in error messages (for example `hero.vertical_speed`).
fn field_path(section: &str, key: &str) -> String {
    format!("{section}.{key}")
}

#[cfg(test)]
mod tests {
    use super::*;

    // Valid values, deliberately different from the starting values in tuning.json.
    const SCREEN: ScreenSize = ScreenSize {
        width: 1000.0,
        height: 720.0,
    };
    const TOP: f64 = 400.0;
    const BOTTOM: f64 = 650.0;
    const POOL: f64 = 3.0;
    const NOT_FINITE: [f64; 3] = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY];

    /// A valid `beast` section: the tail's wind-up (0.6) is longer than the grunt's (0.5).
    fn raw_beast() -> RawBeast {
        RawBeast {
            body_width: 180.0,
            body_height: 140.0,
            grunt_speeds: RawSpeeds {
                horizontal_speed: 160.0,
                vertical_speed: 90.0,
            },
            hero_speeds: RawSpeeds {
                horizontal_speed: 360.0,
                vertical_speed: 200.0,
            },
            tail: RawAttack {
                damage: 18.0,
                ..raw_attack(0.6)
            },
            tail_depth_tolerance: 22.0,
            tail_by_hero: RawTailHit {
                wind_up_time: 0.15,
                active_time: 0.12,
                recovery_time: 0.25,
                damage: 27.0,
                knockback_distance: 130.0,
                knockback_time: 0.3,
            },
            mount_reach: 115.0,
            mount_depth_tolerance: 28.0,
            depth_offset: 2.0,
            saddle_height: 65.0,
            despawn_margin: 60.0,
            bob_amount: 3.0,
        }
    }

    fn raw_attack(wind_up_time: f64) -> RawAttack {
        RawAttack {
            wind_up_time,
            active_time: 0.12,
            recovery_time: 0.2,
            reach: 80.0,
            height: 50.0,
            damage: 7.0,
            knockback_distance: 50.0,
            knockback_time: 0.25,
        }
    }

    fn raw_enemy(health: f64, wind_up: f64, resistance: f64, cost: f64, points: f64) -> RawEnemy {
        RawEnemy {
            fighter: RawFighter {
                horizontal_speed: 120.0,
                vertical_speed: 70.0,
                max_health: health,
                hurtbox_width: 44.0,
                hurtbox_height: 110.0,
                hit_stun_time: 0.35,
                attack: RawAttack {
                    damage: 12.0,
                    knockback_distance: 70.0,
                    knockback_time: 0.3,
                    ..raw_attack(wind_up)
                },
            },
            knockback_resistance: resistance,
            interruptible: RawFlag::Bool(resistance == 0.0),
            attack_token_cost: cost,
            points,
            drop_chance: 0.2,
        }
    }

    fn raw() -> RawTuning {
        RawTuning {
            hero: RawFighter {
                horizontal_speed: 250.0,
                vertical_speed: 150.0,
                max_health: 80.0,
                hurtbox_width: 40.0,
                hurtbox_height: 90.0,
                hit_stun_time: 0.2,
                attack: raw_attack(0.05),
            },
            invulnerability_time: 0.8,
            grunt: raw_enemy(25.0, 0.5, 0.0, 1.0, 15.0),
            brute: RawEnemy {
                drop_chance: 0.7,
                ..raw_enemy(90.0, 0.8, 0.6, 3.0, 40.0)
            },
            dummy_hurtbox_width: 38.0,
            dummy_hurtbox_height: 100.0,
            lane_top: TOP,
            lane_bottom: BOTTOM,
            depth_tolerance: 15.0,
            hit_stop_time: 0.05,
            flash_time: 0.1,
            shake_strength: 4.0,
            shake_time: 0.1,
            death_fade_time: 0.4,
            waves: RawWaves {
                list: RawList::Entries(vec![
                    RawWave {
                        grunts: 1.0,
                        brutes: 0.0,
                        beast_riders: 0.0,
                    },
                    RawWave {
                        grunts: 2.0,
                        brutes: 1.0,
                        beast_riders: 0.0,
                    },
                    RawWave {
                        grunts: 0.0,
                        brutes: 2.0,
                        beast_riders: 0.0,
                    },
                ]),
                extra_grunts_per_wave: 2.0,
                brute_every_waves: 4.0,
                spawn_interval: 0.5,
                breather_time: 1.5,
                banner_time: 1.0,
                max_on_screen: 8.0,
            },
            crowd: RawCrowd {
                max_attack_tokens: POOL,
                waiting_distance: 150.0,
                drift_speed: 30.0,
                separation_radius: 48.0,
                max_wait_time: 3.5,
                target_switch_margin: 40.0,
            },
            potions: RawPotions {
                health_odds: 0.55,
                lifetime: 9.0,
                blink_time: 0.8,
                heal_amount: 25.0,
                width: 20.0,
                height: 28.0,
            },
            magic: RawMagic {
                max_charges: 4.0,
                damage_mode: RawText::Text("per_charge".to_string()),
                damage_per_charge: 15.0,
                flat_damage: 35.0,
                cast_time: 0.5,
                knockdown_time: 1.0,
                knockdown_push_distance: 50.0,
                knockdown_push_time: 0.2,
            },
            look: raw_look(),
            animation: RawAnimation {
                stride_length: 52.0,
                breath_rate: 0.3,
                blend_time: 0.05,
            },
            stage: RawStage {
                stage_length: 4000.0,
                camera_lead: 400.0,
                camera_smoothing: 5.0,
                potion_despawn_margin: 50.0,
                go_sign_distance: 200.0,
                encounters: RawEncounters::Entries(vec![
                    raw_encounter(500.0, &[(2.0, 0.0)]),
                    raw_encounter(2000.0, &[(1.0, 1.0), (3.0, 0.0)]),
                    raw_encounter(3000.0, &[(4.0, 2.0)]),
                ]),
            },
            boss: raw_boss(),
            coop: RawCoop {
                extra_grunts_per_wave: 1.0,
                extra_brutes_every_n_waves: 2.0,
                extra_attack_tokens: 1.0,
                boss_health_multiplier: 1.5,
                revive_health_share: 0.5,
            },
            player_looks: RawPlayerLooks::Entries(vec![
                RawPlayerLook {
                    rim_color: RawText::Text("#e0d8c0".to_string()),
                    weapon_tint: RawText::Text("#d0c8b0".to_string()),
                    tint_color: None,
                    tint_strength: None,
                },
                RawPlayerLook {
                    rim_color: RawText::Text("#70a0ff".to_string()),
                    weapon_tint: RawText::Text("#a0c0e0".to_string()),
                    tint_color: Some(RawText::Text("#4070d0".to_string())),
                    tint_strength: Some(0.7),
                },
            ]),
            beast: raw_beast(),
        }
    }

    /// A valid `boss` section, deliberately unlike `tuning.json`. With the fixture's hero
    /// (vertical speed 150) and lane (depth tolerance 15), the Charge's fairness floor is
    /// 15 / 150 + 0.25 = 0.35 s.
    fn raw_boss() -> RawBoss {
        RawBoss {
            max_health: 300.0,
            hurtbox_width: 100.0,
            hurtbox_height: 200.0,
            horizontal_speed: 90.0,
            vertical_speed: 50.0,
            entry_speed: 80.0,
            knockback_resistance: 0.5,
            points: 400.0,
            close_range: 180.0,
            approach_max_time: 2.5,
            phase_threshold: 0.4,
            max_repeat: 3.0,
            stun_time: 0.4,
            stagger_guard_time: 1.0,
            phase_shift_time: 0.6,
            summon_time: 0.9,
            summon_count: 3.0,
            death_time: 1.0,
            beat_time: 0.5,
            cleave: raw_attack(0.9),
            charge: RawCharge {
                back_off_speed: 200.0,
                align_speed: 120.0,
                align_max_time: 0.8,
                wind_up_time: 0.7,
                reaction_margin: 0.25,
                speed: 800.0,
                damage: 25.0,
                knockback_distance: 100.0,
                knockback_time: 0.2,
                stun_time: 1.2,
            },
            phase_one: RawPhase {
                cleave_weight: 2.0,
                charge_weight: 1.0,
                pause_min: 1.0,
                pause_max: 1.8,
            },
            phase_two: RawPhase {
                cleave_weight: 1.0,
                charge_weight: 3.0,
                pause_min: 0.5,
                pause_max: 1.0,
            },
        }
    }

    /// One encounter of `stage.encounters` at `x` with the given `(grunts, brutes)` waves.
    fn raw_encounter(x: f64, waves: &[(f64, f64)]) -> RawEncounter {
        RawEncounter {
            x,
            kind: None,
            waves: Some(RawList::Entries(
                waves
                    .iter()
                    .map(|&(grunts, brutes)| RawWave {
                        grunts,
                        brutes,
                        beast_riders: 0.0,
                    })
                    .collect(),
            )),
        }
    }

    /// The raw encounters of a [`RawTuning`], to change one in a test.
    fn encounters_of(raw: &mut RawTuning) -> &mut Vec<RawEncounter> {
        match &mut raw.stage.encounters {
            RawEncounters::Entries(entries) => entries,
            RawEncounters::NotArray(_) => panic!("the test file has an encounter array"),
        }
    }

    /// A valid `look` section, deliberately different from the one in tuning.json.
    fn raw_look() -> RawLook {
        let colour = |hex: &str| RawText::Text(hex.to_string());
        RawLook {
            sky_zenith: colour("#100808"),
            sky_horizon: colour("#802010"),
            glow_color: colour("#ffa050"),
            landform_far: colour("#301010"),
            landform_middle: colour("#200a0a"),
            landform_near: colour("#100505"),
            ambient: colour("#706060"),
            enemy_rim_color: colour("#f07020"),
            windup_rim_color: colour("#ffe080"),
            telegraph_glow_color: colour("#ff9040"),
            torch_color: colour("#ff8030"),
            glow_x: 0.6,
            glow_y: 0.5,
            glow_radius: 0.3,
            glow_strength: 0.8,
            rim_width: 2.0,
            windup_rim_width: 5.0,
            telegraph_glow_strength: 1.2,
            telegraph_glow_ramp: 0.3,
            torch_energy: 1.2,
            torch_flicker: 0.3,
            torch_flicker_speed: 5.0,
            vignette_strength: 0.5,
            vignette_softness: 0.4,
            potion_glow_alpha: 0.4,
            potion_glow_scale: 2.0,
            boss_seam_color: colour("#c01828"),
            boss_seam_strength: 1.1,
            boss_dim: 0.2,
            fallen_hero_alpha: 0.4,
            hero_world_rim: None,
            enemy_world_rim: None,
            boss_seam_pulse: None,
        }
    }

    fn rejected(raw: RawTuning) -> TuningError {
        validate(&raw, SCREEN).expect_err("should be rejected")
    }

    fn accepted(raw: &RawTuning) -> (TuningValues, WaveTuning) {
        let checked = validate(raw, SCREEN).expect("should be accepted");
        (checked.values, checked.waves)
    }

    /// Sets one number of a [`RawTuning`].
    type Setter = fn(&mut RawTuning, f64);

    /// Every field that must be finite and `> 0`, with its path and a setter.
    fn positive_fields() -> Vec<(&'static str, Setter)> {
        vec![
            ("hero.horizontal_speed", |r, v| r.hero.horizontal_speed = v),
            ("hero.vertical_speed", |r, v| r.hero.vertical_speed = v),
            ("hero.max_health", |r, v| r.hero.max_health = v),
            ("hero.hurtbox_width", |r, v| r.hero.hurtbox_width = v),
            ("hero.hurtbox_height", |r, v| r.hero.hurtbox_height = v),
            ("hero.attack.active_time", |r, v| {
                r.hero.attack.active_time = v
            }),
            ("hero.attack.reach", |r, v| r.hero.attack.reach = v),
            ("hero.attack.damage", |r, v| r.hero.attack.damage = v),
            ("enemies.grunt.horizontal_speed", |r, v| {
                r.grunt.fighter.horizontal_speed = v
            }),
            ("enemies.grunt.vertical_speed", |r, v| {
                r.grunt.fighter.vertical_speed = v
            }),
            ("enemies.grunt.max_health", |r, v| {
                r.grunt.fighter.max_health = v
            }),
            ("enemies.grunt.hurtbox_width", |r, v| {
                r.grunt.fighter.hurtbox_width = v
            }),
            ("enemies.grunt.hurtbox_height", |r, v| {
                r.grunt.fighter.hurtbox_height = v
            }),
            ("enemies.grunt.attack.active_time", |r, v| {
                r.grunt.fighter.attack.active_time = v
            }),
            ("enemies.grunt.attack.reach", |r, v| {
                r.grunt.fighter.attack.reach = v
            }),
            ("enemies.grunt.attack.damage", |r, v| {
                r.grunt.fighter.attack.damage = v
            }),
            ("enemies.brute.horizontal_speed", |r, v| {
                r.brute.fighter.horizontal_speed = v
            }),
            ("enemies.brute.max_health", |r, v| {
                r.brute.fighter.max_health = v
            }),
            ("enemies.brute.attack.damage", |r, v| {
                r.brute.fighter.attack.damage = v
            }),
            ("dummy.hurtbox_width", |r, v| r.dummy_hurtbox_width = v),
            ("dummy.hurtbox_height", |r, v| r.dummy_hurtbox_height = v),
            ("crowd.waiting_distance", |r, v| {
                r.crowd.waiting_distance = v
            }),
            ("potions.lifetime", |r, v| r.potions.lifetime = v),
            ("potions.heal_amount", |r, v| r.potions.heal_amount = v),
            ("potions.width", |r, v| r.potions.width = v),
            ("potions.height", |r, v| r.potions.height = v),
            ("magic.damage_per_charge", |r, v| {
                r.magic.damage_per_charge = v
            }),
            ("magic.flat_damage", |r, v| r.magic.flat_damage = v),
            ("magic.cast_time", |r, v| r.magic.cast_time = v),
            ("magic.knockdown_time", |r, v| r.magic.knockdown_time = v),
            ("magic.knockdown_push_time", |r, v| {
                r.magic.knockdown_push_time = v
            }),
        ]
    }

    /// Every field that only has to be finite and `>= 0`, with its path and a setter.
    fn non_negative_fields() -> Vec<(&'static str, Setter)> {
        vec![
            ("hero.hit_stun_time", |r, v| r.hero.hit_stun_time = v),
            ("hero.invulnerability_time", |r, v| {
                r.invulnerability_time = v
            }),
            ("hero.attack.wind_up_time", |r, v| {
                r.hero.attack.wind_up_time = v
            }),
            ("hero.attack.recovery_time", |r, v| {
                r.hero.attack.recovery_time = v
            }),
            ("hero.attack.height", |r, v| r.hero.attack.height = v),
            ("hero.attack.knockback_distance", |r, v| {
                r.hero.attack.knockback_distance = v
            }),
            ("enemies.grunt.hit_stun_time", |r, v| {
                r.grunt.fighter.hit_stun_time = v
            }),
            ("enemies.grunt.attack.wind_up_time", |r, v| {
                r.grunt.fighter.attack.wind_up_time = v
            }),
            ("enemies.grunt.attack.recovery_time", |r, v| {
                r.grunt.fighter.attack.recovery_time = v
            }),
            ("enemies.grunt.attack.knockback_distance", |r, v| {
                r.grunt.fighter.attack.knockback_distance = v
            }),
            ("enemies.brute.hit_stun_time", |r, v| {
                r.brute.fighter.hit_stun_time = v
            }),
            ("enemies.brute.attack.wind_up_time", |r, v| {
                r.brute.fighter.attack.wind_up_time = v
            }),
            ("lane.depth_tolerance", |r, v| r.depth_tolerance = v),
            ("effects.hit_stop_time", |r, v| r.hit_stop_time = v),
            ("effects.flash_time", |r, v| r.flash_time = v),
            ("effects.shake_strength", |r, v| r.shake_strength = v),
            ("effects.shake_time", |r, v| r.shake_time = v),
            ("run.death_fade_time", |r, v| r.death_fade_time = v),
            ("waves.spawn_interval", |r, v| r.waves.spawn_interval = v),
            ("waves.breather_time", |r, v| r.waves.breather_time = v),
            ("waves.banner_time", |r, v| r.waves.banner_time = v),
            ("crowd.drift_speed", |r, v| r.crowd.drift_speed = v),
            ("crowd.separation_radius", |r, v| {
                r.crowd.separation_radius = v
            }),
            ("crowd.max_wait_time", |r, v| r.crowd.max_wait_time = v),
            ("potions.blink_time", |r, v| r.potions.blink_time = v),
            ("magic.knockdown_push_distance", |r, v| {
                r.magic.knockdown_push_distance = v
            }),
        ]
    }

    /// Sets `waves.list` to `entries` as (grunts, brutes) pairs.
    fn with_list(entries: &[(f64, f64)]) -> RawTuning {
        let mut r = raw();
        r.waves.list = RawList::Entries(
            entries
                .iter()
                .map(|&(grunts, brutes)| RawWave {
                    grunts,
                    brutes,
                    beast_riders: 0.0,
                })
                .collect(),
        );
        r
    }

    // --- Values are read into the right places. ---

    #[test]
    fn validate_accepts_valid_values_and_keeps_them_apart() {
        let (values, waves) = accepted(&raw());
        let hero = values.hero();
        assert_eq!(hero.horizontal_speed(), 250.0);
        assert_eq!(hero.max_health(), 80.0);
        assert_eq!(hero.attack().wind_up_time(), 0.05);
        assert_eq!(values.invulnerability_time(), 0.8);
        let grunt = values.enemy(EnemyKind::Grunt);
        assert_eq!(grunt.max_health(), 25.0);
        assert_eq!(grunt.hit_stun_time(), 0.35);
        assert_eq!(grunt.attack().wind_up_time(), 0.5);
        assert_eq!(grunt.attack().damage(), 12.0);
        assert_eq!(grunt.knockback_resistance(), 0.0);
        assert!(grunt.interruptible());
        assert_eq!(grunt.attack_token_cost(), 1);
        assert_eq!(grunt.points(), 15);
        let brute = values.enemy(EnemyKind::Brute);
        assert_eq!(brute.max_health(), 90.0);
        assert_eq!(brute.attack().wind_up_time(), 0.8);
        assert_eq!(brute.knockback_resistance(), 0.6);
        assert!(!brute.interruptible());
        assert_eq!(brute.attack_token_cost(), 3);
        assert_eq!(brute.points(), 40);
        assert_eq!(values.dummy().hurtbox_width(), 38.0);
        assert_eq!(values.lane_top(), 400.0);
        assert_eq!(values.depth_tolerance(), 15.0);
        assert_eq!(values.effects().shake_strength(), 4.0);
        assert_eq!(values.run().death_fade_time(), 0.4);
        let crowd = values.crowd();
        assert_eq!(crowd.max_attack_tokens(), 3);
        assert_eq!(crowd.waiting_distance(), 150.0);
        assert_eq!(crowd.drift_speed(), 30.0);
        assert_eq!(crowd.separation_radius(), 48.0);
        assert_eq!(crowd.max_wait_time(), 3.5);
        assert_eq!(
            waves.list(),
            &[
                WaveSpec::new(1, 0),
                WaveSpec::new(2, 1),
                WaveSpec::new(0, 2),
            ]
        );
        assert_eq!(waves.extra_grunts_per_wave(), 2);
        assert_eq!(waves.brute_every_waves(), 4);
        assert_eq!(waves.spawn_interval(), 0.5);
        assert_eq!(waves.breather_time(), 1.5);
        assert_eq!(waves.banner_time(), 1.0);
        assert_eq!(waves.max_on_screen(), 8);
        assert_eq!(grunt.drop_chance(), 0.2);
        assert_eq!(brute.drop_chance(), 0.7);
        let potions = values.potions();
        assert_eq!(potions.health_odds(), 0.55);
        assert_eq!(potions.lifetime(), 9.0);
        assert_eq!(potions.blink_time(), 0.8);
        assert_eq!(potions.heal_amount(), 25.0);
        assert_eq!((potions.width(), potions.height()), (20.0, 28.0));
        let magic = values.magic();
        assert_eq!(magic.max_charges(), 4);
        assert_eq!(magic.damage_mode(), SpellDamageMode::PerCharge);
        assert_eq!(magic.damage_per_charge(), 15.0);
        assert_eq!(magic.flat_damage(), 35.0);
        assert_eq!(magic.cast_time(), 0.5);
        assert_eq!(magic.knockdown_time(), 1.0);
        assert_eq!(magic.knockdown_push_distance(), 50.0);
        assert_eq!(magic.knockdown_push_time(), 0.2);
    }

    // --- M4b: potions and magic. ---

    /// Every field that must be a fraction from 0 to 1, with its path and a setter.
    fn fraction_fields() -> Vec<(&'static str, Setter)> {
        vec![
            ("enemies.grunt.drop_chance", |r, v| r.grunt.drop_chance = v),
            ("enemies.brute.drop_chance", |r, v| r.brute.drop_chance = v),
            ("potions.health_odds", |r, v| r.potions.health_odds = v),
        ]
    }

    #[test]
    fn validate_chances_and_odds_must_be_fractions() {
        for (path, set) in fraction_fields() {
            for ok in [0.0, 1.0] {
                let mut good = raw();
                set(&mut good, ok);
                assert!(validate(&good, SCREEN).is_ok(), "{path} = {ok} should pass");
            }
            for bad in [-0.1, 1.1, f64::NAN] {
                let mut wrong = raw();
                set(&mut wrong, bad);
                assert_eq!(rejected(wrong).field(), path, "{path} = {bad}");
            }
        }
    }

    #[test]
    fn validate_blink_time_must_fit_in_the_lifetime() {
        let mut ok = raw();
        ok.potions.blink_time = ok.potions.lifetime;
        assert!(validate(&ok, SCREEN).is_ok());
        let mut wrong = raw();
        wrong.potions.blink_time = wrong.potions.lifetime + 0.1;
        let error = rejected(wrong);
        assert_eq!(error.field(), "potions.blink_time");
        assert!(
            error.reason().contains("potions.lifetime"),
            "{}",
            error.reason()
        );
    }

    #[test]
    fn validate_max_charges_must_be_a_whole_number_of_at_least_one() {
        let mut ok = raw();
        ok.magic.max_charges = 1.0;
        assert_eq!(accepted(&ok).0.magic().max_charges(), 1);
        for bad in [0.0, 1.5, -1.0, f64::NAN] {
            let mut wrong = raw();
            wrong.magic.max_charges = bad;
            assert_eq!(rejected(wrong).field(), "magic.max_charges", "{bad}");
        }
    }

    #[test]
    fn validate_damage_mode_must_be_per_charge_or_flat() {
        let mut flat = raw();
        flat.magic.damage_mode = RawText::Text("flat".to_string());
        assert_eq!(
            accepted(&flat).0.magic().damage_mode(),
            SpellDamageMode::Flat
        );
        for bad in [
            RawText::Text("big".to_string()),
            RawText::NotText("3".to_string()),
        ] {
            let mut wrong = raw();
            wrong.magic.damage_mode = bad;
            let error = rejected(wrong);
            assert_eq!(error.field(), "magic.damage_mode");
            assert!(
                error.reason().contains("\"per_charge\" or \"flat\""),
                "{}",
                error.reason()
            );
        }
    }

    #[test]
    fn warnings_flag_brutes_that_do_not_drop_more_often() {
        for brute_chance in [0.2, 0.1] {
            let mut low = raw();
            low.brute.drop_chance = brute_chance;
            let (values, _) = accepted(&low);
            assert_eq!(
                warnings(&values),
                vec![TuningWarning::BruteDropsNotMore {
                    grunt: 0.2,
                    brute: brute_chance as f32,
                }],
                "{brute_chance}"
            );
        }
        let message = TuningWarning::BruteDropsNotMore {
            grunt: 0.2,
            brute: 0.1,
        }
        .to_string();
        assert!(
            message.starts_with("enemies.brute.drop_chance"),
            "{message}"
        );
        assert!(
            message.contains("enemies.grunt.drop_chance (0.2)"),
            "{message}"
        );
        assert!(message.contains("got 0.1"), "{message}");
    }

    // --- One passing and one failing case per rule. ---

    #[test]
    fn validate_positive_fields_must_be_above_zero_and_finite() {
        for (path, set) in positive_fields() {
            let mut ok = raw();
            // A slow hero raises the Charge's fairness floor; a long warning keeps it met.
            ok.boss.charge.wind_up_time = 100.0;
            set(&mut ok, 1.0);
            assert!(validate(&ok, SCREEN).is_ok(), "{path} = 1 should pass");
            for bad in [0.0, -5.0, 1e300].into_iter().chain(NOT_FINITE) {
                let mut wrong = raw();
                set(&mut wrong, bad);
                assert_eq!(rejected(wrong).field(), path, "{path} = {bad}");
            }
        }
    }

    #[test]
    fn validate_other_fields_may_be_zero_but_not_negative_or_not_finite() {
        for (path, set) in non_negative_fields() {
            let mut ok = raw();
            set(&mut ok, 0.0);
            // A zero knockback distance allows a zero time; the time stays valid here anyway.
            assert!(validate(&ok, SCREEN).is_ok(), "{path} = 0 should pass");
            for bad in [-1.0, f64::NAN] {
                let mut wrong = raw();
                set(&mut wrong, bad);
                assert_eq!(rejected(wrong).field(), path, "{path} = {bad}");
            }
        }
    }

    #[test]
    fn validate_knockback_time_must_be_above_zero_while_there_is_a_distance() {
        let mut off = raw();
        off.hero.attack.knockback_distance = 0.0;
        off.hero.attack.knockback_time = 0.0;
        off.brute.fighter.attack.knockback_distance = 0.0;
        off.brute.fighter.attack.knockback_time = 0.0;
        assert!(validate(&off, SCREEN).is_ok());
        for section in ["hero", "enemies.grunt", "enemies.brute"] {
            let mut wrong = raw();
            match section {
                "hero" => wrong.hero.attack.knockback_time = 0.0,
                "enemies.grunt" => wrong.grunt.fighter.attack.knockback_time = 0.0,
                _ => wrong.brute.fighter.attack.knockback_time = 0.0,
            }
            let error = rejected(wrong);
            assert_eq!(error.field(), format!("{section}.attack.knockback_time"));
            let reason = error.reason();
            assert!(
                reason.contains(&format!("{section}.attack.knockback_distance")),
                "{reason}"
            );
        }
    }

    #[test]
    fn validate_lane_top_must_be_finite_not_negative_and_above_the_bottom() {
        let ok = RawTuning {
            lane_top: 0.0,
            ..raw()
        };
        assert!(validate(&ok, SCREEN).is_ok());
        for bad in [-1.0, f64::NAN, BOTTOM, BOTTOM + 1.0] {
            let error = rejected(RawTuning {
                lane_top: bad,
                ..raw()
            });
            assert_eq!(error.field(), "lane.top", "{bad}");
        }
        let above = rejected(RawTuning {
            lane_top: BOTTOM,
            ..raw()
        });
        assert!(above.reason().contains("lane.bottom"), "{}", above.reason());
    }

    #[test]
    fn validate_lane_bottom_must_be_finite_and_on_the_screen() {
        let ok = RawTuning {
            lane_bottom: 720.0,
            ..raw()
        };
        assert!(validate(&ok, SCREEN).is_ok());
        for bad in [721.0, f64::INFINITY] {
            let error = rejected(RawTuning {
                lane_bottom: bad,
                ..raw()
            });
            assert_eq!(error.field(), "lane.bottom", "{bad}");
        }
    }

    #[test]
    fn validate_knockback_resistance_must_be_from_zero_to_one() {
        for ok_value in [0.0, 1.0] {
            let mut ok = raw();
            ok.brute.knockback_resistance = ok_value;
            assert!(validate(&ok, SCREEN).is_ok(), "{ok_value}");
        }
        for bad in [-0.1, 1.1, f64::NAN] {
            let mut wrong = raw();
            wrong.grunt.knockback_resistance = bad;
            assert_eq!(
                rejected(wrong).field(),
                "enemies.grunt.knockback_resistance",
                "{bad}"
            );
        }
    }

    #[test]
    fn validate_interruptible_must_be_true_or_false() {
        for ok_value in [true, false] {
            let mut ok = raw();
            ok.brute.interruptible = RawFlag::Bool(ok_value);
            assert!(validate(&ok, SCREEN).is_ok());
        }
        for shown in ["1", "no"] {
            let mut wrong = raw();
            wrong.brute.interruptible = RawFlag::NotBool(shown.to_string());
            let error = rejected(wrong);
            assert_eq!(error.field(), "enemies.brute.interruptible");
            assert!(
                error.reason().contains("true or false"),
                "{}",
                error.reason()
            );
            assert!(error.reason().contains(shown), "{}", error.reason());
        }
    }

    #[test]
    fn validate_token_cost_must_be_whole_and_fit_the_pool() {
        for ok_value in [1.0, POOL] {
            let mut ok = raw();
            ok.grunt.attack_token_cost = ok_value;
            assert!(validate(&ok, SCREEN).is_ok(), "{ok_value}");
        }
        for bad in [0.0, 1.5, -1.0, POOL + 1.0] {
            let mut wrong = raw();
            wrong.brute.attack_token_cost = bad;
            assert_eq!(
                rejected(wrong).field(),
                "enemies.brute.attack_token_cost",
                "{bad}"
            );
        }
        let mut too_big = raw();
        too_big.brute.attack_token_cost = POOL + 1.0;
        let reason = rejected(too_big).reason();
        assert!(reason.contains("crowd.max_attack_tokens (3)"), "{reason}");
    }

    #[test]
    fn validate_points_must_be_whole_and_above_zero() {
        let mut ok = raw();
        ok.grunt.points = 1.0;
        assert!(validate(&ok, SCREEN).is_ok());
        for bad in [0.0, 2.5, -10.0] {
            let mut wrong = raw();
            wrong.grunt.points = bad;
            assert_eq!(rejected(wrong).field(), "enemies.grunt.points", "{bad}");
        }
    }

    #[test]
    fn validate_wave_list_must_be_a_non_empty_array() {
        let empty = with_list(&[]);
        let error = rejected(empty);
        assert_eq!(error.field(), "waves.list");
        let mut not_array = raw();
        not_array.waves.list = RawList::NotArray("5".to_string());
        assert_eq!(rejected(not_array).field(), "waves.list");
        assert!(validate(&with_list(&[(1.0, 0.0)]), SCREEN).is_ok());
    }

    #[test]
    fn validate_wave_entries_must_be_whole_and_hold_an_enemy() {
        assert!(validate(&with_list(&[(1.0, 0.0), (0.0, 1.0)]), SCREEN).is_ok());
        for bad in [-1.0, 0.5] {
            let error = rejected(with_list(&[(1.0, 0.0), (bad, 1.0)]));
            assert_eq!(error.field(), "waves.list[1].grunts", "{bad}");
        }
        let error = rejected(with_list(&[(1.0, 0.0), (2.0, 0.25)]));
        assert_eq!(error.field(), "waves.list[1].brutes");
        let error = rejected(with_list(&[(1.0, 0.0), (0.0, 0.0)]));
        assert_eq!(error.field(), "waves.list[1]");
    }

    #[test]
    fn validate_wave_growth_must_be_whole_and_not_both_zero() {
        let mut only_grunts = raw();
        only_grunts.waves.brute_every_waves = 0.0;
        assert!(validate(&only_grunts, SCREEN).is_ok());
        let mut only_brutes = raw();
        only_brutes.waves.extra_grunts_per_wave = 0.0;
        assert!(validate(&only_brutes, SCREEN).is_ok());
        let mut none = raw();
        none.waves.extra_grunts_per_wave = 0.0;
        none.waves.brute_every_waves = 0.0;
        let error = rejected(none);
        assert_eq!(error.field(), "waves.extra_grunts_per_wave");
        assert!(
            error.reason().contains("keep growing"),
            "{}",
            error.reason()
        );
        for bad in [-1.0, 1.5] {
            let mut wrong = raw();
            wrong.waves.brute_every_waves = bad;
            assert_eq!(rejected(wrong).field(), "waves.brute_every_waves", "{bad}");
        }
    }

    #[test]
    fn validate_counts_of_one_or_more_must_be_whole() {
        type CountSetter = (&'static str, Setter);
        let counts: [CountSetter; 2] = [
            ("waves.max_on_screen", |r, v| r.waves.max_on_screen = v),
            ("crowd.max_attack_tokens", |r, v| {
                r.crowd.max_attack_tokens = v;
                // Keep every cost inside the pool, so only the pool itself is judged.
                r.brute.attack_token_cost = 1.0;
            }),
        ];
        for (path, set) in counts {
            let mut ok = raw();
            set(&mut ok, 1.0);
            assert!(validate(&ok, SCREEN).is_ok(), "{path} = 1");
            for bad in [0.0, 2.5, f64::NAN] {
                let mut wrong = raw();
                set(&mut wrong, bad);
                assert_eq!(rejected(wrong).field(), path, "{path} = {bad}");
            }
        }
    }

    #[test]
    fn validate_rejection_gives_field_reason_and_full_message() {
        let mut wrong = raw();
        wrong.grunt.fighter.max_health = -3.0;
        let error = rejected(wrong);
        assert_eq!(error.field(), "enemies.grunt.max_health");
        let reason = error.reason();
        assert!(reason.contains("> 0"), "{reason}");
        assert!(reason.contains("-3"), "{reason}");
        assert!(!reason.contains("res://"), "{reason}");
        let message = error.to_string();
        assert!(message.contains("res://data/tuning.json"), "{message}");
        assert!(message.contains("enemies.grunt.max_health"), "{message}");
    }

    // --- The wind-up warnings: accepted, but flagged. ---

    #[test]
    fn warnings_flag_an_enemy_wind_up_not_longer_than_the_heros() {
        let (values, _) = accepted(&raw());
        assert!(warnings(&values).is_empty());
        for grunt_wind_up in [0.05, 0.03, 0.0] {
            let mut short = raw();
            short.grunt.fighter.attack.wind_up_time = grunt_wind_up;
            let (values, _) = accepted(&short);
            assert_eq!(
                warnings(&values),
                vec![TuningWarning::EnemyWindUpNotLonger {
                    kind: EnemyKind::Grunt,
                    hero: 0.05,
                    enemy: grunt_wind_up as f32,
                }],
                "{grunt_wind_up}"
            );
        }
    }

    #[test]
    fn warnings_flag_a_brute_wind_up_not_longer_than_the_grunts() {
        for brute_wind_up in [0.5, 0.3] {
            let mut short = raw();
            short.brute.fighter.attack.wind_up_time = brute_wind_up;
            let (values, _) = accepted(&short);
            assert_eq!(
                warnings(&values),
                vec![TuningWarning::BruteWindUpNotLonger {
                    grunt: 0.5,
                    brute: brute_wind_up as f32,
                }],
                "{brute_wind_up}"
            );
        }
        let mut both = raw();
        both.brute.fighter.attack.wind_up_time = 0.04;
        let (values, _) = accepted(&both);
        assert_eq!(warnings(&values).len(), 2, "brute below hero and grunt");
    }

    #[test]
    fn warning_messages_name_both_fields_and_values() {
        let message = TuningWarning::EnemyWindUpNotLonger {
            kind: EnemyKind::Brute,
            hero: 0.05,
            enemy: 0.03,
        }
        .to_string();
        assert!(
            message.starts_with("enemies.brute.attack.wind_up_time"),
            "{message}"
        );
        assert!(
            message.contains("hero.attack.wind_up_time (0.05)"),
            "{message}"
        );
        assert!(message.contains("got 0.03"), "{message}");
        assert!(message.contains("the brute's attack"), "{message}");
        let message = TuningWarning::BruteWindUpNotLonger {
            grunt: 0.5,
            brute: 0.4,
        }
        .to_string();
        assert!(
            message.starts_with("enemies.brute.attack.wind_up_time"),
            "{message}"
        );
        assert!(
            message.contains("enemies.grunt.attack.wind_up_time (0.5)"),
            "{message}"
        );
    }

    #[test]
    fn file_level_errors_use_the_file_as_their_field() {
        let unreadable = TuningError::Unreadable {
            path: TUNING_PATH.to_string(),
            reason: "not found".to_string(),
        };
        assert_eq!(unreadable.field(), TUNING_PATH);
        assert!(unreadable.reason().contains("not found"));
        let missing = TuningError::MissingField {
            path: TUNING_PATH.to_string(),
            field: "enemies.brute.attack".to_string(),
        };
        assert_eq!(missing.field(), "enemies.brute.attack");
        assert_eq!(missing.reason(), "missing");
    }

    // --- M5a: the look. ---

    #[test]
    fn rgb_parses_hash_and_six_hex_digits_in_either_case() {
        let rgb = Rgb::parse_hex("#a1B2c3").expect("valid colour");
        assert_eq!(
            rgb.to_color(),
            Color::from_rgb(161.0 / 255.0, 178.0 / 255.0, 195.0 / 255.0)
        );
        assert_eq!(
            Rgb::parse_hex("#FFffFF").map(Rgb::to_color),
            Some(Color::from_rgb(1.0, 1.0, 1.0))
        );
        for bad in [
            "a1b2c3", "#a1b2c", "#a1b2c3d", "#g1b2c3", "", "#", "##a1b2c3",
        ] {
            assert_eq!(Rgb::parse_hex(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn validate_accepts_the_look_and_keeps_its_values() {
        let look = accepted(&raw()).0.look();
        assert_eq!(
            look.sky_zenith().to_color(),
            Color::from_rgb(16.0 / 255.0, 8.0 / 255.0, 8.0 / 255.0)
        );
        assert_eq!(look.enemy_rim_color(), Rgb::parse_hex("#f07020").unwrap());
        assert_eq!((look.glow_x(), look.glow_y()), (0.6, 0.5));
        assert_eq!((look.rim_width(), look.windup_rim_width()), (2.0, 5.0));
        assert_eq!(look.torch_flicker_speed(), 5.0);
        assert_eq!(look.potion_glow_scale(), 2.0);
        assert_eq!(
            look.telegraph_glow_color(),
            Rgb::parse_hex("#ff9040").unwrap()
        );
        assert_eq!(look.telegraph_glow_strength(), 1.2);
        assert_eq!(look.telegraph_glow_ramp(), 0.3);
    }

    /// Sets one text value of a [`RawTuning`].
    type TextSetter = fn(&mut RawTuning, RawText);

    /// Every colour field of the look, with its path and a setter.
    fn colour_fields() -> Vec<(&'static str, TextSetter)> {
        vec![
            ("look.sky_zenith", |r, v| r.look.sky_zenith = v),
            ("look.sky_horizon", |r, v| r.look.sky_horizon = v),
            ("look.glow_color", |r, v| r.look.glow_color = v),
            ("look.landform_far", |r, v| r.look.landform_far = v),
            ("look.landform_middle", |r, v| r.look.landform_middle = v),
            ("look.landform_near", |r, v| r.look.landform_near = v),
            ("look.ambient", |r, v| r.look.ambient = v),
            ("look.enemy_rim_color", |r, v| r.look.enemy_rim_color = v),
            ("look.windup_rim_color", |r, v| r.look.windup_rim_color = v),
            ("look.telegraph_glow_color", |r, v| {
                r.look.telegraph_glow_color = v
            }),
            ("look.torch_color", |r, v| r.look.torch_color = v),
            ("look.boss_seam_color", |r, v| r.look.boss_seam_color = v),
        ]
    }

    #[test]
    fn validate_every_look_colour_must_be_hash_and_six_hex_digits() {
        for (path, set) in colour_fields() {
            let mut ok = raw();
            set(&mut ok, RawText::Text("#AbCdEf".to_string()));
            assert!(validate(&ok, SCREEN).is_ok(), "{path} upper and lower case");
            for bad in [
                RawText::Text("red".to_string()),
                RawText::Text("a1b2c3".to_string()),
                RawText::Text("#a1b2c".to_string()),
                RawText::Text("#a1b2c3d".to_string()),
                RawText::Text("#g1b2c3".to_string()),
                RawText::NotText("12".to_string()),
            ] {
                let mut wrong = raw();
                set(&mut wrong, bad.clone());
                let error = rejected(wrong);
                assert_eq!(error.field(), path, "{bad:?}");
                assert!(error.reason().contains("colour"), "{}", error.reason());
            }
        }
    }

    #[test]
    fn validate_look_fractions_must_be_from_zero_to_one() {
        let fields: [(&str, Setter); 8] = [
            ("look.telegraph_glow_ramp", |r, v| {
                r.look.telegraph_glow_ramp = v
            }),
            ("look.glow_x", |r, v| r.look.glow_x = v),
            ("look.glow_y", |r, v| r.look.glow_y = v),
            ("look.glow_strength", |r, v| r.look.glow_strength = v),
            ("look.torch_flicker", |r, v| r.look.torch_flicker = v),
            ("look.vignette_strength", |r, v| {
                r.look.vignette_strength = v
            }),
            ("look.vignette_softness", |r, v| {
                r.look.vignette_softness = v
            }),
            ("look.potion_glow_alpha", |r, v| {
                r.look.potion_glow_alpha = v
            }),
        ];
        for (path, set) in fields {
            for ok in [0.0, 1.0] {
                let mut good = raw();
                set(&mut good, ok);
                assert!(validate(&good, SCREEN).is_ok(), "{path} = {ok} should pass");
            }
            for bad in [-0.01, 1.01, f64::NAN] {
                let mut wrong = raw();
                set(&mut wrong, bad);
                assert_eq!(rejected(wrong).field(), path, "{path} = {bad}");
            }
        }
    }

    #[test]
    fn validate_look_glow_radius_must_be_above_zero() {
        let mut ok = raw();
        ok.look.glow_radius = 0.01;
        assert!(validate(&ok, SCREEN).is_ok());
        for bad in [0.0, -0.2, f64::INFINITY] {
            let mut wrong = raw();
            wrong.look.glow_radius = bad;
            assert_eq!(rejected(wrong).field(), "look.glow_radius", "{bad}");
        }
    }

    #[test]
    fn validate_look_widths_energy_and_speed_may_be_zero_but_not_negative() {
        let fields: [(&str, Setter); 6] = [
            ("look.boss_seam_strength", |r, v| {
                r.look.boss_seam_strength = v
            }),
            ("look.telegraph_glow_strength", |r, v| {
                r.look.telegraph_glow_strength = v
            }),
            ("look.rim_width", |r, v| r.look.rim_width = v),
            ("look.windup_rim_width", |r, v| r.look.windup_rim_width = v),
            ("look.torch_energy", |r, v| r.look.torch_energy = v),
            ("look.torch_flicker_speed", |r, v| {
                r.look.torch_flicker_speed = v
            }),
        ];
        for (path, set) in fields {
            let mut ok = raw();
            set(&mut ok, 0.0);
            assert!(validate(&ok, SCREEN).is_ok(), "{path} = 0 should pass");
            for bad in [-0.5, f64::NAN] {
                let mut wrong = raw();
                set(&mut wrong, bad);
                assert_eq!(rejected(wrong).field(), path, "{path} = {bad}");
            }
        }
    }

    #[test]
    fn validate_look_potion_glow_scale_must_be_at_least_one() {
        let mut ok = raw();
        ok.look.potion_glow_scale = 1.0;
        assert!(validate(&ok, SCREEN).is_ok());
        for bad in [0.5, 0.0, -1.0, f64::NAN] {
            let mut wrong = raw();
            wrong.look.potion_glow_scale = bad;
            assert_eq!(rejected(wrong).field(), "look.potion_glow_scale", "{bad}");
        }
    }

    #[test]
    fn validate_accepts_the_animation_and_keeps_its_values() {
        let (values, _) = accepted(&raw());
        let animation = values.animation();
        assert_eq!(animation.stride_length(), 52.0);
        assert_eq!(animation.breath_rate(), 0.3);
        assert_eq!(animation.blend_time(), 0.05);
    }

    #[test]
    fn validate_animation_stride_and_breath_must_be_above_zero() {
        let fields: [(&str, Setter); 2] = [
            ("animation.stride_length", |r, v| {
                r.animation.stride_length = v
            }),
            ("animation.breath_rate", |r, v| r.animation.breath_rate = v),
        ];
        for (path, set) in fields {
            let mut ok = raw();
            set(&mut ok, 0.01);
            assert!(validate(&ok, SCREEN).is_ok(), "{path} = 0.01 should pass");
            for bad in [0.0, -1.0, f64::NAN] {
                let mut wrong = raw();
                set(&mut wrong, bad);
                assert_eq!(rejected(wrong).field(), path, "{path} = {bad}");
            }
        }
    }

    #[test]
    fn validate_animation_blend_time_may_be_zero_but_not_negative() {
        let mut ok = raw();
        ok.animation.blend_time = 0.0;
        assert!(validate(&ok, SCREEN).is_ok());
        for bad in [-0.01, f64::INFINITY, f64::NAN] {
            let mut wrong = raw();
            wrong.animation.blend_time = bad;
            assert_eq!(rejected(wrong).field(), "animation.blend_time", "{bad}");
        }
    }

    #[test]
    fn validate_accepts_the_stage_and_keeps_its_values() {
        let checked = validate(&raw(), SCREEN).expect("should be accepted");
        let stage = checked.values.stage();
        assert_eq!(stage.stage_length(), 4000.0);
        assert_eq!(stage.camera_lead(), 400.0);
        assert_eq!(stage.camera_smoothing(), 5.0);
        assert_eq!(stage.potion_despawn_margin(), 50.0);
        assert_eq!(stage.go_sign_distance(), 200.0);
        assert_eq!(
            checked.encounters,
            vec![
                EncounterSpec {
                    x: 500.0,
                    content: EncounterContent::Waves(vec![WaveSpec::new(2, 0)]),
                },
                EncounterSpec {
                    x: 2000.0,
                    content: EncounterContent::Waves(vec![
                        WaveSpec::new(1, 1),
                        WaveSpec::new(3, 0),
                    ]),
                },
                EncounterSpec {
                    x: 3000.0,
                    content: EncounterContent::Waves(vec![WaveSpec::new(4, 2)]),
                },
            ]
        );
    }

    #[test]
    fn validate_stage_length_must_be_at_least_one_screen_width() {
        let mut ok = raw();
        ok.stage.stage_length = 1000.0;
        encounters_of(&mut ok).truncate(1);
        encounters_of(&mut ok)[0].x = 0.0;
        assert!(validate(&ok, SCREEN).is_ok(), "exactly one screen");
        for bad in [999.0, -1.0, f64::NAN, f64::INFINITY] {
            let mut wrong = raw();
            wrong.stage.stage_length = bad;
            let error = rejected(wrong);
            assert_eq!(error.field(), "stage.stage_length", "{bad}");
            assert!(error.reason().contains("1000"), "{}", error.reason());
        }
    }

    #[test]
    fn validate_camera_lead_must_be_from_zero_to_one_screen_width() {
        for ok_value in [0.0, 1000.0] {
            let mut ok = raw();
            ok.stage.camera_lead = ok_value;
            assert!(validate(&ok, SCREEN).is_ok(), "{ok_value}");
        }
        for bad in [-1.0, 1000.5, f64::NAN] {
            let mut wrong = raw();
            wrong.stage.camera_lead = bad;
            assert_eq!(rejected(wrong).field(), "stage.camera_lead", "{bad}");
        }
    }

    #[test]
    fn validate_camera_smoothing_and_go_distance_must_be_above_zero() {
        let fields: [(&str, Setter); 2] = [
            ("stage.camera_smoothing", |r, v| {
                r.stage.camera_smoothing = v
            }),
            ("stage.go_sign_distance", |r, v| {
                r.stage.go_sign_distance = v
            }),
        ];
        for (path, set) in fields {
            for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
                let mut wrong = raw();
                set(&mut wrong, bad);
                assert_eq!(rejected(wrong).field(), path, "{bad}");
            }
        }
    }

    #[test]
    fn validate_potion_despawn_margin_may_be_zero_but_not_negative() {
        let mut ok = raw();
        ok.stage.potion_despawn_margin = 0.0;
        assert!(validate(&ok, SCREEN).is_ok());
        for bad in [-1.0, f64::NAN] {
            let mut wrong = raw();
            wrong.stage.potion_despawn_margin = bad;
            assert_eq!(
                rejected(wrong).field(),
                "stage.potion_despawn_margin",
                "{bad}"
            );
        }
    }

    #[test]
    fn validate_encounters_must_be_a_non_empty_array() {
        let mut not_array = raw();
        not_array.stage.encounters = RawEncounters::NotArray("5".to_string());
        assert_eq!(rejected(not_array).field(), "stage.encounters");
        let mut empty = raw();
        encounters_of(&mut empty).clear();
        assert_eq!(rejected(empty).field(), "stage.encounters");
    }

    #[test]
    fn validate_encounter_x_must_lie_inside_the_stage() {
        let mut ok = raw();
        encounters_of(&mut ok)[0].x = 0.0;
        encounters_of(&mut ok)[2].x = 3000.0;
        assert!(validate(&ok, SCREEN).is_ok(), "0 and stage_length - width");
        for (index, bad) in [(0, -1.0), (2, 3000.5), (0, f64::NAN)] {
            let mut wrong = raw();
            encounters_of(&mut wrong)[index].x = bad;
            let error = rejected(wrong);
            assert_eq!(
                error.field(),
                format!("stage.encounters[{index}].x"),
                "{bad}"
            );
        }
    }

    #[test]
    fn validate_encounter_x_must_be_strictly_increasing() {
        for bad in [2000.0, 1999.0] {
            let mut wrong = raw();
            encounters_of(&mut wrong)[2].x = bad;
            let error = rejected(wrong);
            assert_eq!(error.field(), "stage.encounters[2].x", "{bad}");
            assert!(error.reason().contains("2000"), "{}", error.reason());
        }
    }

    #[test]
    fn validate_encounter_waves_are_checked_like_the_wave_list() {
        let mut no_waves = raw();
        encounters_of(&mut no_waves)[1].waves = Some(RawList::Entries(vec![]));
        assert_eq!(rejected(no_waves).field(), "stage.encounters[1].waves");
        let mut not_array = raw();
        encounters_of(&mut not_array)[1].waves = Some(RawList::NotArray("3".to_string()));
        assert_eq!(rejected(not_array).field(), "stage.encounters[1].waves");
        let mut empty_wave = raw();
        encounters_of(&mut empty_wave)[1] = raw_encounter(2000.0, &[(1.0, 0.0), (0.0, 0.0)]);
        assert_eq!(rejected(empty_wave).field(), "stage.encounters[1].waves[1]");
        let mut fraction = raw();
        encounters_of(&mut fraction)[1] = raw_encounter(2000.0, &[(1.5, 0.0)]);
        assert_eq!(
            rejected(fraction).field(),
            "stage.encounters[1].waves[0].grunts"
        );
    }

    // --- The boss (M6b). ---

    /// The fixture with its last encounter made the boss.
    fn with_boss() -> RawTuning {
        let mut raw = raw();
        let last = encounters_of(&mut raw).last_mut().expect("encounters");
        last.kind = Some(RawText::Text("boss".to_string()));
        last.waves = None;
        raw
    }

    #[test]
    fn validate_accepts_the_boss_and_keeps_its_values() {
        let checked = validate(&with_boss(), SCREEN).expect("should be accepted");
        let boss = checked.values.boss();
        assert_eq!(boss.max_health(), 300.0);
        assert_eq!(boss.points(), 400);
        assert_eq!(boss.max_repeat(), 3);
        assert_eq!(boss.summon_count(), 3);
        assert_eq!(boss.phase_threshold(), 0.4);
        assert_eq!(boss.cleave().wind_up_time(), 0.9);
        assert_eq!(boss.charge().wind_up_time(), 0.7);
        assert_eq!(boss.phase_two().charge_weight(), 3.0);
        assert_eq!(
            checked.encounters.last().map(|e| e.content.clone()),
            Some(EncounterContent::Boss)
        );
        let look = checked.values.look();
        assert_eq!(look.boss_dim(), 0.2);
        assert_eq!(look.boss_seam_color(), Rgb::parse_hex("#c01828").unwrap());
        assert_eq!(look.boss_seam_strength(), 1.1);
    }

    #[test]
    fn validate_boss_positive_fields_must_be_above_zero() {
        let fields: Vec<(&str, Setter)> = vec![
            ("boss.max_health", |r, v| r.boss.max_health = v),
            ("boss.hurtbox_width", |r, v| r.boss.hurtbox_width = v),
            ("boss.hurtbox_height", |r, v| r.boss.hurtbox_height = v),
            ("boss.horizontal_speed", |r, v| r.boss.horizontal_speed = v),
            ("boss.vertical_speed", |r, v| r.boss.vertical_speed = v),
            ("boss.entry_speed", |r, v| r.boss.entry_speed = v),
            ("boss.close_range", |r, v| r.boss.close_range = v),
            ("boss.approach_max_time", |r, v| {
                r.boss.approach_max_time = v
            }),
            ("boss.stun_time", |r, v| r.boss.stun_time = v),
            ("boss.phase_shift_time", |r, v| r.boss.phase_shift_time = v),
            ("boss.summon_time", |r, v| r.boss.summon_time = v),
            ("boss.death_time", |r, v| r.boss.death_time = v),
            ("boss.beat_time", |r, v| r.boss.beat_time = v),
            ("boss.charge.back_off_speed", |r, v| {
                r.boss.charge.back_off_speed = v
            }),
            ("boss.charge.align_speed", |r, v| {
                r.boss.charge.align_speed = v
            }),
            ("boss.charge.align_max_time", |r, v| {
                r.boss.charge.align_max_time = v
            }),
            ("boss.charge.speed", |r, v| r.boss.charge.speed = v),
            ("boss.charge.stun_time", |r, v| r.boss.charge.stun_time = v),
            ("boss.phase_one.pause_min", |r, v| {
                r.boss.phase_one.pause_min = v
            }),
            ("boss.phase_two.pause_min", |r, v| {
                r.boss.phase_two.pause_min = v
            }),
        ];
        for (path, set) in fields {
            for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
                let mut wrong = raw();
                set(&mut wrong, bad);
                assert_eq!(rejected(wrong).field(), path, "{bad}");
            }
        }
    }

    #[test]
    fn validate_boss_fields_that_may_be_zero_but_not_negative() {
        let fields: Vec<(&str, Setter)> = vec![
            ("boss.stagger_guard_time", |r, v| {
                r.boss.stagger_guard_time = v
            }),
            ("boss.charge.reaction_margin", |r, v| {
                r.boss.charge.reaction_margin = v
            }),
            ("boss.charge.damage", |r, v| r.boss.charge.damage = v),
        ];
        for (path, set) in fields {
            let mut ok = raw();
            set(&mut ok, 0.0);
            assert!(validate(&ok, SCREEN).is_ok(), "{path} = 0 should pass");
            for bad in [-1.0, f64::NAN] {
                let mut wrong = raw();
                set(&mut wrong, bad);
                assert_eq!(rejected(wrong).field(), path, "{bad}");
            }
        }
    }

    #[test]
    fn validate_boss_whole_numbers_fractions_and_threshold() {
        let cases: Vec<(&str, Setter, f64, f64)> = vec![
            ("boss.points", |r, v| r.boss.points = v, 1.0, 0.0),
            ("boss.points", |r, v| r.boss.points = v, 1.0, 2.5),
            ("boss.max_repeat", |r, v| r.boss.max_repeat = v, 1.0, 0.0),
            (
                "boss.summon_count",
                |r, v| r.boss.summon_count = v,
                0.0,
                1.5,
            ),
            (
                "boss.knockback_resistance",
                |r, v| r.boss.knockback_resistance = v,
                1.0,
                1.1,
            ),
            (
                "boss.phase_threshold",
                |r, v| r.boss.phase_threshold = v,
                0.01,
                0.0,
            ),
            (
                "boss.phase_threshold",
                |r, v| r.boss.phase_threshold = v,
                0.99,
                1.0,
            ),
        ];
        for (path, set, ok_value, bad) in cases {
            let mut ok = raw();
            set(&mut ok, ok_value);
            assert!(
                validate(&ok, SCREEN).is_ok(),
                "{path} = {ok_value} should pass"
            );
            let mut wrong = raw();
            set(&mut wrong, bad);
            assert_eq!(rejected(wrong).field(), path, "{bad}");
        }
    }

    #[test]
    fn validate_boss_cleave_is_checked_like_any_attack() {
        let mut wrong = raw();
        wrong.boss.cleave.reach = 0.0;
        assert_eq!(rejected(wrong).field(), "boss.cleave.reach");
        let mut wrong = raw();
        wrong.boss.cleave.knockback_time = 0.0;
        assert_eq!(rejected(wrong).field(), "boss.cleave.knockback_time");
    }

    #[test]
    fn validate_boss_charge_knockback_needs_a_time_while_it_has_a_distance() {
        let mut ok = raw();
        ok.boss.charge.knockback_distance = 0.0;
        ok.boss.charge.knockback_time = 0.0;
        assert!(validate(&ok, SCREEN).is_ok());
        let mut wrong = raw();
        wrong.boss.charge.knockback_time = 0.0;
        assert_eq!(rejected(wrong).field(), "boss.charge.knockback_time");
    }

    #[test]
    fn validate_the_charge_warning_must_leave_time_to_step_aside() {
        // Floor: 15 / 150 + 0.25 = 0.35 s.
        let mut ok = raw();
        ok.boss.charge.wind_up_time = 0.35;
        assert!(validate(&ok, SCREEN).is_ok(), "exactly the floor");
        let mut wrong = raw();
        wrong.boss.charge.wind_up_time = 0.34;
        let error = rejected(wrong);
        assert_eq!(error.field(), "boss.charge.wind_up_time");
        assert!(error.reason().contains("0.35"), "{}", error.reason());
        let mut slower_margin = raw();
        slower_margin.boss.charge.reaction_margin = 0.7;
        assert_eq!(
            rejected(slower_margin).field(),
            "boss.charge.wind_up_time",
            "a bigger margin raises the floor"
        );
    }

    #[test]
    fn validate_boss_phase_weights_and_pauses() {
        let mut none = raw();
        none.boss.phase_one.cleave_weight = 0.0;
        none.boss.phase_one.charge_weight = 0.0;
        assert_eq!(rejected(none).field(), "boss.phase_one.cleave_weight");
        let mut only_charges = raw();
        only_charges.boss.phase_two.cleave_weight = 0.0;
        assert!(validate(&only_charges, SCREEN).is_ok());
        let mut negative = raw();
        negative.boss.phase_two.charge_weight = -1.0;
        assert_eq!(rejected(negative).field(), "boss.phase_two.charge_weight");
        let mut reversed = raw();
        reversed.boss.phase_one.pause_max = 0.9;
        assert_eq!(rejected(reversed).field(), "boss.phase_one.pause_max");
        let mut slower_second = raw();
        slower_second.boss.phase_two.pause_max = 1.9;
        let error = rejected(slower_second);
        assert_eq!(error.field(), "boss.phase_two.pause_max");
        assert!(error.reason().contains("phase_one"), "{}", error.reason());
    }

    #[test]
    fn validate_boss_look_keys() {
        let mut wrong = raw();
        wrong.look.boss_dim = 1.1;
        assert_eq!(rejected(wrong).field(), "look.boss_dim");
    }

    #[test]
    fn validate_encounter_kinds() {
        assert!(validate(&with_boss(), SCREEN).is_ok());
        let mut unknown = raw();
        encounters_of(&mut unknown)[0].kind = Some(RawText::Text("dragon".to_string()));
        assert_eq!(rejected(unknown).field(), "stage.encounters[0].kind");
        let mut waves_kind = raw();
        encounters_of(&mut waves_kind)[0].kind = Some(RawText::Text("waves".to_string()));
        assert!(
            validate(&waves_kind, SCREEN).is_ok(),
            "\"waves\" is the default spelled out"
        );
        let mut boss_with_waves = with_boss();
        encounters_of(&mut boss_with_waves)
            .last_mut()
            .expect("encounters")
            .waves = Some(RawList::Entries(vec![RawWave {
            grunts: 1.0,
            brutes: 0.0,
            beast_riders: 0.0,
        }]));
        assert_eq!(
            rejected(boss_with_waves).field(),
            "stage.encounters[2].waves"
        );
        let mut boss_first = raw();
        encounters_of(&mut boss_first)[0].kind = Some(RawText::Text("boss".to_string()));
        encounters_of(&mut boss_first)[0].waves = None;
        assert_eq!(rejected(boss_first).field(), "stage.encounters[0].kind");
        let mut no_waves = raw();
        encounters_of(&mut no_waves)[1].waves = None;
        assert_eq!(rejected(no_waves).field(), "stage.encounters[1].waves");
    }

    // --- Co-op values (M7, T005). ---

    #[test]
    fn validate_accepts_the_coop_values_and_each_players_colours() {
        let values = accepted(&raw()).0;
        let coop = values.coop();
        assert_eq!(coop.extra_grunts_per_wave(), 1);
        assert_eq!(coop.extra_brutes_every_n_waves(), 2);
        assert_eq!(coop.extra_attack_tokens(), 1);
        assert_eq!(coop.boss_health_multiplier(), 1.5);
        assert_eq!(coop.revive_health_share(), 0.5);
        assert_eq!(values.crowd().target_switch_margin(), 40.0);
        assert_eq!(values.look().fallen_hero_alpha(), 0.4);
        assert_eq!(
            values.player_look(PlayerId::ONE).rim_color(),
            Rgb::parse_hex("#e0d8c0").unwrap()
        );
        assert_eq!(
            values.player_look(PlayerId::TWO).weapon_tint(),
            Rgb::parse_hex("#a0c0e0").unwrap()
        );
    }

    #[test]
    fn validate_rejects_bad_coop_values_naming_the_field() {
        type Setter = fn(&mut RawTuning, f64);
        let cases: [(&str, Setter, f64); 9] = [
            (
                "coop.extra_grunts_per_wave",
                |r, v| r.coop.extra_grunts_per_wave = v,
                -1.0,
            ),
            (
                "coop.extra_grunts_per_wave",
                |r, v| r.coop.extra_grunts_per_wave = v,
                1.5,
            ),
            (
                "coop.extra_brutes_every_n_waves",
                |r, v| r.coop.extra_brutes_every_n_waves = v,
                -1.0,
            ),
            (
                "coop.extra_attack_tokens",
                |r, v| r.coop.extra_attack_tokens = v,
                -2.0,
            ),
            (
                "coop.boss_health_multiplier",
                |r, v| r.coop.boss_health_multiplier = v,
                0.5,
            ),
            (
                "coop.revive_health_share",
                |r, v| r.coop.revive_health_share = v,
                0.0,
            ),
            (
                "coop.revive_health_share",
                |r, v| r.coop.revive_health_share = v,
                1.1,
            ),
            (
                "crowd.target_switch_margin",
                |r, v| r.crowd.target_switch_margin = v,
                -1.0,
            ),
            (
                "look.fallen_hero_alpha",
                |r, v| r.look.fallen_hero_alpha = v,
                0.0,
            ),
        ];
        for (path, set, bad) in cases {
            let mut wrong = raw();
            set(&mut wrong, bad);
            assert_eq!(rejected(wrong).field(), path, "{bad}");
        }
    }

    #[test]
    fn zero_extras_are_allowed() {
        let mut none = raw();
        none.coop.extra_grunts_per_wave = 0.0;
        none.coop.extra_brutes_every_n_waves = 0.0;
        none.coop.extra_attack_tokens = 0.0;
        none.coop.boss_health_multiplier = 1.0;
        none.coop.revive_health_share = 1.0;
        assert!(validate(&none, SCREEN).is_ok());
    }

    #[test]
    fn look_players_must_list_exactly_two_players_with_colours() {
        let mut one = raw();
        if let RawPlayerLooks::Entries(entries) = &mut one.player_looks {
            entries.pop();
        }
        assert_eq!(rejected(one).field(), "look.players");
        let mut not_list = raw();
        not_list.player_looks = RawPlayerLooks::NotArray("{}".to_string());
        assert_eq!(rejected(not_list).field(), "look.players");
        let mut bad_colour = raw();
        if let RawPlayerLooks::Entries(entries) = &mut bad_colour.player_looks {
            entries[1].rim_color = RawText::Text("blue".to_string());
        }
        assert_eq!(rejected(bad_colour).field(), "look.players[1].rim_color");
        let mut bad_tint = raw();
        if let RawPlayerLooks::Entries(entries) = &mut bad_tint.player_looks {
            entries[0].weapon_tint = RawText::NotText("3".to_string());
        }
        assert_eq!(rejected(bad_tint).field(), "look.players[0].weapon_tint");
    }

    #[test]
    fn the_player_tint_and_hero_world_rim_default_when_absent() {
        let (values, _) = accepted(&raw());
        let one = values.player_look(PlayerId::ONE);
        assert_eq!(one.tint_color(), Rgb::parse_hex("#ffffff").unwrap());
        assert_eq!(one.tint_strength(), 0.0);
        assert_eq!(values.look().hero_world_rim(), 0.0);
    }

    #[test]
    fn the_player_tint_and_hero_world_rim_are_read_when_present() {
        let mut present = raw();
        present.look.hero_world_rim = Some(3.0);
        let (values, _) = accepted(&present);
        let two = values.player_look(PlayerId::TWO);
        assert_eq!(two.tint_color(), Rgb::parse_hex("#4070d0").unwrap());
        assert_eq!(two.tint_strength(), 0.7);
        assert_eq!(values.look().hero_world_rim(), 3.0);
    }

    #[test]
    fn bad_player_tints_and_hero_world_rim_are_rejected_naming_the_field() {
        for bad in [-0.1, 1.5, f64::NAN] {
            let mut wrong = raw();
            if let RawPlayerLooks::Entries(entries) = &mut wrong.player_looks {
                entries[1].tint_strength = Some(bad);
            }
            assert_eq!(
                rejected(wrong).field(),
                "look.players[1].tint_strength",
                "{bad}"
            );
        }
        let mut not_colour = raw();
        if let RawPlayerLooks::Entries(entries) = &mut not_colour.player_looks {
            entries[0].tint_color = Some(RawText::Text("blue".to_string()));
        }
        assert_eq!(rejected(not_colour).field(), "look.players[0].tint_color");
        for bad in [-1.0, f64::INFINITY] {
            let mut wrong = raw();
            wrong.look.hero_world_rim = Some(bad);
            assert_eq!(rejected(wrong).field(), "look.hero_world_rim", "{bad}");
        }
    }

    #[test]
    fn the_enemy_world_rim_is_optional_and_never_negative() {
        assert_eq!(accepted(&raw()).0.look().enemy_world_rim(), 0.0);
        let mut present = raw();
        present.look.enemy_world_rim = Some(2.0);
        assert_eq!(accepted(&present).0.look().enemy_world_rim(), 2.0);
        for bad in [-1.0, f64::INFINITY] {
            let mut wrong = raw();
            wrong.look.enemy_world_rim = Some(bad);
            assert_eq!(rejected(wrong).field(), "look.enemy_world_rim", "{bad}");
        }
    }

    #[test]
    fn the_boss_seam_pulse_is_optional_and_at_most_a_half() {
        assert_eq!(accepted(&raw()).0.look().boss_seam_pulse(), 0.0);
        let mut present = raw();
        present.look.boss_seam_pulse = Some(0.5);
        assert_eq!(accepted(&present).0.look().boss_seam_pulse(), 0.5);
        for bad in [-0.1, 0.6, f64::NAN] {
            let mut wrong = raw();
            wrong.look.boss_seam_pulse = Some(bad);
            assert_eq!(rejected(wrong).field(), "look.boss_seam_pulse", "{bad}");
        }
    }

    #[test]
    fn validate_accepts_the_beast_values() {
        let (values, _) = accepted(&raw());
        let beast = values.beast();
        assert_eq!(beast.body_width(), 180.0);
        assert_eq!(beast.half_width(), 90.0);
        assert_eq!(beast.grunt_speeds().horizontal_speed(), 160.0);
        assert_eq!(beast.hero_speeds().vertical_speed(), 200.0);
        assert_eq!(beast.tail().wind_up_time(), 0.6);
        assert_eq!(beast.tail().damage(), 18.0);
        assert_eq!(beast.tail_depth_tolerance(), 22.0);
        assert_eq!(beast.tail_by_hero().damage(), 27.0);
        assert_eq!(beast.tail_by_hero().knockback_distance(), 130.0);
        assert_eq!(beast.tail_by_hero().wind_up_time(), 0.15);
        assert_eq!(beast.tail_by_hero().active_time(), 0.12);
        assert_eq!(beast.tail_by_hero().recovery_time(), 0.25);
        assert_eq!(beast.mount_reach(), 115.0);
        assert_eq!(beast.mount_depth_tolerance(), 28.0);
        assert_eq!(beast.depth_offset(), 2.0);
        assert_eq!(beast.saddle_height(), 65.0);
        assert_eq!(beast.despawn_margin(), 60.0);
        assert_eq!(beast.bob_amount(), 3.0);
    }

    #[test]
    fn validate_rejects_bad_beast_values_naming_the_field() {
        type Setter = fn(&mut RawTuning, f64);
        let cases: [(&str, Setter, f64); 26] = [
            ("beast.body_width", |r, v| r.beast.body_width = v, 0.0),
            ("beast.body_height", |r, v| r.beast.body_height = v, -1.0),
            (
                "beast.grunt_speeds.horizontal_speed",
                |r, v| r.beast.grunt_speeds.horizontal_speed = v,
                0.0,
            ),
            (
                "beast.grunt_speeds.vertical_speed",
                |r, v| r.beast.grunt_speeds.vertical_speed = v,
                -5.0,
            ),
            (
                "beast.hero_speeds.horizontal_speed",
                |r, v| r.beast.hero_speeds.horizontal_speed = v,
                0.0,
            ),
            (
                "beast.hero_speeds.vertical_speed",
                |r, v| r.beast.hero_speeds.vertical_speed = v,
                f64::NAN,
            ),
            // Shorter than the grunt's 0.5: the enemy beast's warning must be at least as long.
            (
                "beast.tail.wind_up_time",
                |r, v| r.beast.tail.wind_up_time = v,
                0.4,
            ),
            (
                "beast.tail.active_time",
                |r, v| r.beast.tail.active_time = v,
                0.0,
            ),
            (
                "beast.tail.recovery_time",
                |r, v| r.beast.tail.recovery_time = v,
                0.0,
            ),
            ("beast.tail.reach", |r, v| r.beast.tail.reach = v, 0.0),
            ("beast.tail.height", |r, v| r.beast.tail.height = v, 0.0),
            ("beast.tail.damage", |r, v| r.beast.tail.damage = v, 0.0),
            (
                "beast.tail.knockback_distance",
                |r, v| r.beast.tail.knockback_distance = v,
                -1.0,
            ),
            (
                "beast.tail.depth_tolerance",
                |r, v| r.beast.tail_depth_tolerance = v,
                0.0,
            ),
            (
                "beast.tail_by_hero.wind_up_time",
                |r, v| r.beast.tail_by_hero.wind_up_time = v,
                -0.1,
            ),
            (
                "beast.tail_by_hero.active_time",
                |r, v| r.beast.tail_by_hero.active_time = v,
                0.0,
            ),
            (
                "beast.tail_by_hero.recovery_time",
                |r, v| r.beast.tail_by_hero.recovery_time = v,
                0.0,
            ),
            (
                "beast.tail_by_hero.recovery_time",
                |r, v| r.beast.tail_by_hero.recovery_time = v,
                f64::INFINITY,
            ),
            (
                "beast.tail_by_hero.damage",
                |r, v| r.beast.tail_by_hero.damage = v,
                -3.0,
            ),
            (
                "beast.tail_by_hero.knockback_time",
                |r, v| r.beast.tail_by_hero.knockback_time = v,
                0.0,
            ),
            ("beast.mount_reach", |r, v| r.beast.mount_reach = v, 0.0),
            (
                "beast.mount_depth_tolerance",
                |r, v| r.beast.mount_depth_tolerance = v,
                0.0,
            ),
            ("beast.depth_offset", |r, v| r.beast.depth_offset = v, -1.0),
            (
                "beast.saddle_height",
                |r, v| r.beast.saddle_height = v,
                -1.0,
            ),
            (
                "beast.despawn_margin",
                |r, v| r.beast.despawn_margin = v,
                -1.0,
            ),
            ("beast.bob_amount", |r, v| r.beast.bob_amount = v, -0.5),
        ];
        for (path, set, bad) in cases {
            let mut wrong = raw();
            set(&mut wrong, bad);
            assert_eq!(rejected(wrong).field(), path, "{bad}");
        }
    }

    #[test]
    fn a_tail_wind_up_equal_to_the_grunts_is_allowed() {
        let mut equal = raw();
        equal.beast.tail.wind_up_time = 0.5;
        assert_eq!(accepted(&equal).0.beast().tail().wind_up_time(), 0.5);
    }

    #[test]
    fn the_hero_riders_wind_up_is_not_bound_by_the_grunts() {
        let mut quick = raw();
        quick.beast.tail_by_hero.wind_up_time = 0.0;
        let (values, _) = accepted(&quick);
        assert_eq!(values.beast().tail_by_hero().wind_up_time(), 0.0);
        assert_eq!(values.beast().tail().wind_up_time(), 0.6);
    }

    #[test]
    fn beast_riders_count_once_and_must_be_whole() {
        let mut riders = raw();
        if let RawEncounters::Entries(entries) = &mut riders.stage.encounters
            && let Some(RawList::Entries(waves)) = &mut entries[2].waves
        {
            waves[0].beast_riders = 1.0;
        }
        let checked = validate(&riders, SCREEN).expect("should be accepted");
        let EncounterContent::Waves(waves) = &checked.encounters[2].content else {
            panic!("encounter 3 holds waves");
        };
        assert_eq!(waves[0].beast_riders, 1);
        assert_eq!(waves[0].total(), 4 + 2 + 1);
        for bad in [-1.0, 0.5] {
            let mut wrong = raw();
            if let RawEncounters::Entries(entries) = &mut wrong.stage.encounters
                && let Some(RawList::Entries(waves)) = &mut entries[2].waves
            {
                waves[0].beast_riders = bad;
            }
            assert_eq!(
                rejected(wrong).field(),
                "stage.encounters[2].waves[0].beast_riders",
                "{bad}"
            );
        }
    }

    #[test]
    fn a_wave_of_only_beast_riders_holds_an_enemy() {
        let mut only = with_list(&[(0.0, 0.0)]);
        if let RawList::Entries(waves) = &mut only.waves.list {
            waves[0].beast_riders = 1.0;
        }
        assert!(validate(&only, SCREEN).is_ok());
        assert_eq!(WaveSpec::new(2, 1).beast_riders, 0);
    }
}
