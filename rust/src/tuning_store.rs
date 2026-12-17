//! The one place the game's current tuning lives, loaded as the `Tuning` autoload.
//!
//! Everything that needs a tuning value asks this node when it uses it, instead of keeping a
//! copy, so a reload reaches the whole game at once (M2a). A reload is all or nothing: the file
//! is read and checked in full before anything changes.

use godot::classes::{INode, Node};
use godot::prelude::*;

use crate::player::PlayerId;
use crate::tuning::{
    self, EncounterSpec, ScreenSize, TuningError, TuningValues, TuningWarning, WaveTuning,
};

/// Loads, checks and holds the current tuning values; registered as the autoload `Tuning`.
///
/// The autoload name differs from this class name on purpose: in GDScript an autoload with the
/// same name as a class hides the class and breaks typed code that uses it.
///
/// Signals report each reload so the debug overlay and other presentation can react without this
/// class knowing they exist.
#[derive(GodotClass)]
#[class(base = Node)]
pub struct TuningStore {
    /// The values in use; `None` only until a load first succeeds.
    values: Option<TuningValues>,
    /// The wave list and its timing, checked together with `values`; `None` exactly when
    /// `values` is.
    waves: Option<WaveTuning>,
    /// The stage's encounters, checked together with `values`; empty exactly when `values` is
    /// `None`.
    encounters: Vec<EncounterSpec>,
    /// How many loads have succeeded; the stage compares it with the one it last used to merge
    /// new encounters only into those not yet reached.
    revision: u64,
    /// Why the last load or reload was rejected; `None` after a success.
    rejection: Option<TuningError>,
    /// What the last successful load or reload warned about; empty when nothing did.
    warnings: Vec<TuningWarning>,
    base: Base<Node>,
}

#[godot_api]
impl INode for TuningStore {
    fn init(base: Base<Node>) -> Self {
        // Nothing is loaded until `ready()`, when the viewport (needed by the lane rule) exists.
        Self {
            values: None,
            waves: None,
            encounters: Vec::new(),
            revision: 0,
            rejection: None,
            warnings: Vec::new(),
            base,
        }
    }

    fn ready(&mut self) {
        // Nobody can be listening yet, so the start-up result is kept for `rejected_field()` and
        // `rejected_reason()` instead of being signalled.
        let _ = self.load();
    }
}

#[godot_api]
impl TuningStore {
    /// Emitted after a successful [`reload`](Self::reload), once the new values are in place.
    #[signal]
    fn tuning_reloaded();

    /// Emitted after a rejected [`reload`](Self::reload); the previous values are still in use.
    /// `field` is the field path (`lane.top`), or the file path when the whole file is unusable.
    #[signal]
    fn tuning_rejected(field: GString, reason: GString);

    /// Rereads and checks the whole tuning file. If every value is valid, they all replace the
    /// current ones and `tuning_reloaded` is emitted; otherwise nothing changes, the error is
    /// written to the output panel and `tuning_rejected` is emitted.
    #[func]
    pub fn reload(&mut self) {
        match self.load() {
            Ok(()) => self.signals().tuning_reloaded().emit(),
            Err(error) => {
                let field = GString::from(error.field());
                let reason = GString::from(&error.reason());
                self.signals().tuning_rejected().emit(&field, &reason);
            }
        }
    }

    /// How many loads have succeeded since the game started: 0 before the first, then 1, raised
    /// by every successful reload.
    #[func]
    pub fn revision(&self) -> i64 {
        i64::try_from(self.revision).unwrap_or(i64::MAX)
    }

    /// The stage's width in pixels (`stage.stage_length`), or `0.0` without values.
    #[func]
    pub fn stage_length(&self) -> f32 {
        self.values.map_or(0.0, |v| v.stage().stage_length())
    }

    /// The light of the boss's seams from phase two on (`look.boss_seam_color`, M9d); black without
    /// values.
    #[func]
    pub fn boss_seam_color(&self) -> Color {
        self.values
            .map_or(Color::BLACK, |v| v.look().boss_seam_color().to_color())
    }

    /// How strongly the boss's seams are added (`look.boss_seam_strength`, M9d), or `0.0` without
    /// values.
    #[func]
    pub fn boss_seam_strength(&self) -> f32 {
        self.values.map_or(0.0, |v| v.look().boss_seam_strength())
    }

    /// The share the boss's seams slowly dip by, 0 to 0.5 (`look.boss_seam_pulse`, M9d); 0, the
    /// default, is steady.
    #[func]
    pub fn boss_seam_pulse(&self) -> f32 {
        self.values.map_or(0.0, |v| v.look().boss_seam_pulse())
    }

    /// How much stronger the vignette is while the boss is alive (`look.boss_dim`), or `0.0`
    /// without values.
    #[func]
    pub fn boss_dim(&self) -> f32 {
        self.values.map_or(0.0, |v| v.look().boss_dim())
    }

    /// Whether any load has succeeded; `false` means the game has no tuning to run with yet.
    #[func]
    pub fn has_values(&self) -> bool {
        self.values.is_some()
    }

    /// The hero's speed along the lane in pixels per second, or `0.0` without values.
    #[func]
    pub fn horizontal_speed(&self) -> f32 {
        self.values.map_or(0.0, |v| v.hero().horizontal_speed())
    }

    /// The hero's speed into and out of the lane in pixels per second, or `0.0` without values.
    #[func]
    pub fn vertical_speed(&self) -> f32 {
        self.values.map_or(0.0, |v| v.hero().vertical_speed())
    }

    /// The highest y a character's feet may reach, in pixels, or `0.0` without values.
    #[func]
    pub fn lane_top(&self) -> f32 {
        self.values.map_or(0.0, |v| v.lane_top())
    }

    /// The lowest y a character's feet may reach, in pixels, or `0.0` without values.
    #[func]
    pub fn lane_bottom(&self) -> f32 {
        self.values.map_or(0.0, |v| v.lane_bottom())
    }

    /// How long the one hit flashes white, in seconds, or `0.0` without values (no flash).
    #[func]
    pub fn flash_time(&self) -> f32 {
        self.values.map_or(0.0, |v| v.effects().flash_time())
    }

    /// How far the screen shakes at most on impact, in pixels, or `0.0` without values.
    #[func]
    pub fn shake_strength(&self) -> f32 {
        self.values.map_or(0.0, |v| v.effects().shake_strength())
    }

    /// How long the screen shakes on impact, in seconds, or `0.0` without values.
    #[func]
    pub fn shake_time(&self) -> f32 {
        self.values.map_or(0.0, |v| v.effects().shake_time())
    }

    /// How long a dying enemy takes to fade out, in seconds, or `0.0` without values.
    #[func]
    pub fn death_fade_time(&self) -> f32 {
        self.values.map_or(0.0, |v| v.run().death_fade_time())
    }

    /// The sky's colour at the top of the screen (`look.sky_zenith`); black without values.
    #[func]
    pub fn sky_zenith(&self) -> Color {
        self.values
            .map_or(Color::BLACK, |v| v.look().sky_zenith().to_color())
    }

    /// The sky's colour at the horizon (`look.sky_horizon`); black without values.
    #[func]
    pub fn sky_horizon(&self) -> Color {
        self.values
            .map_or(Color::BLACK, |v| v.look().sky_horizon().to_color())
    }

    /// The colour of the low glow in the sky (`look.glow_color`); black without values.
    #[func]
    pub fn glow_color(&self) -> Color {
        self.values
            .map_or(Color::BLACK, |v| v.look().glow_color().to_color())
    }

    /// The farthest landform layer's tone (`look.landform_far`); black without values.
    #[func]
    pub fn landform_far(&self) -> Color {
        self.values
            .map_or(Color::BLACK, |v| v.look().landform_far().to_color())
    }

    /// The middle landform layer's tone (`look.landform_middle`); black without values.
    #[func]
    pub fn landform_middle(&self) -> Color {
        self.values
            .map_or(Color::BLACK, |v| v.look().landform_middle().to_color())
    }

    /// The nearest landform layer's tone (`look.landform_near`); black without values.
    #[func]
    pub fn landform_near(&self) -> Color {
        self.values
            .map_or(Color::BLACK, |v| v.look().landform_near().to_color())
    }

    /// The dusk light the world layer is multiplied by (`look.ambient`); black without values.
    #[func]
    pub fn ambient(&self) -> Color {
        self.values
            .map_or(Color::BLACK, |v| v.look().ambient().to_color())
    }

    /// The rim light of the hero of the player with `index` (`look.players[index − 1].rim_color`);
    /// black without values or for an index other than 1 or 2.
    #[func]
    pub fn player_rim_color(&self, index: i64) -> Color {
        match (self.values, PlayerId::try_new(index)) {
            (Some(v), Some(player)) => v.player_look(player).rim_color().to_color(),
            _ => Color::BLACK,
        }
    }

    /// The rim light on the weapon of the hero of the player with `index`
    /// (`look.players[index − 1].weapon_tint`); black without values or for another index.
    #[func]
    pub fn player_weapon_tint(&self, index: i64) -> Color {
        match (self.values, PlayerId::try_new(index)) {
            (Some(v), Some(player)) => v.player_look(player).weapon_tint().to_color(),
            _ => Color::BLACK,
        }
    }

    /// The colour the painted hero of the player with `index` tints its cloth, fur trim and painted
    /// rim toward (`look.players[index − 1].tint_color`, M9a); white without values or for an
    /// index other than 1 or 2.
    #[func]
    pub fn player_tint_color(&self, index: i64) -> Color {
        match (self.values, PlayerId::try_new(index)) {
            (Some(v), Some(player)) => v.player_look(player).tint_color().to_color(),
            _ => Color::WHITE,
        }
    }

    /// How strongly that hero is tinted, from 0 (as painted) to 1
    /// (`look.players[index − 1].tint_strength`, M9a); 0 without values or for another index.
    #[func]
    pub fn player_tint_strength(&self, index: i64) -> f32 {
        match (self.values, PlayerId::try_new(index)) {
            (Some(v), Some(player)) => v.player_look(player).tint_strength(),
            _ => 0.0,
        }
    }

    /// How far the painted hero's world-space rim shows, in pixels (`look.hero_world_rim`, M9a);
    /// 0, hidden, without values.
    #[func]
    pub fn hero_world_rim(&self) -> f32 {
        self.values.map_or(0.0, |v| v.look().hero_world_rim())
    }

    /// How far a painted enemy's world-space rim shows, in pixels (`look.enemy_world_rim`, M9b); 0,
    /// hidden, without values.
    #[func]
    pub fn enemy_world_rim(&self) -> f32 {
        self.values.map_or(0.0, |v| v.look().enemy_world_rim())
    }

    /// The light of a painted enemy's telegraph (`look.telegraph_glow_color`, M9b); black, which
    /// adds nothing, without values.
    #[func]
    pub fn telegraph_glow_color(&self) -> Color {
        self.values
            .map_or(Color::BLACK, |v| v.look().telegraph_glow_color().to_color())
    }

    /// How strongly the telegraph glow is added (`look.telegraph_glow_strength`, M9b), or `0.0`
    /// without values.
    #[func]
    pub fn telegraph_glow_strength(&self) -> f32 {
        self.values
            .map_or(0.0, |v| v.look().telegraph_glow_strength())
    }

    /// The share of the wind-up the telegraph glow takes to reach full strength, 0 to 1
    /// (`look.telegraph_glow_ramp`, M9b), or `0.0` without values.
    #[func]
    pub fn telegraph_glow_ramp(&self) -> f32 {
        self.values.map_or(0.0, |v| v.look().telegraph_glow_ramp())
    }

    /// How opaque a fallen hero is while it waits for the revive (`look.fallen_hero_alpha`), or
    /// `1.0` without values.
    #[func]
    pub fn fallen_hero_alpha(&self) -> f32 {
        self.values.map_or(1.0, |v| v.look().fallen_hero_alpha())
    }

    /// Every enemy's and the dummy's rim light (`look.enemy_rim_color`); black without values.
    #[func]
    pub fn enemy_rim_color(&self) -> Color {
        self.values
            .map_or(Color::BLACK, |v| v.look().enemy_rim_color().to_color())
    }

    /// An enemy's rim while it winds up (`look.windup_rim_color`); black without values.
    #[func]
    pub fn windup_rim_color(&self) -> Color {
        self.values
            .map_or(Color::BLACK, |v| v.look().windup_rim_color().to_color())
    }

    /// The torches' light (`look.torch_color`); black without values.
    #[func]
    pub fn torch_color(&self) -> Color {
        self.values
            .map_or(Color::BLACK, |v| v.look().torch_color().to_color())
    }

    /// The glow's centre across the screen, 0 (left) to 1 (right) (`look.glow_x`), or `0.0` without
    /// values.
    #[func]
    pub fn glow_x(&self) -> f32 {
        self.values.map_or(0.0, |v| v.look().glow_x())
    }

    /// The glow's centre down the screen, 0 (top) to 1 (bottom) (`look.glow_y`), or `0.0` without
    /// values.
    #[func]
    pub fn glow_y(&self) -> f32 {
        self.values.map_or(0.0, |v| v.look().glow_y())
    }

    /// The glow's radius as a fraction of the screen height (`look.glow_radius`), or `0.0` without
    /// values.
    #[func]
    pub fn glow_radius(&self) -> f32 {
        self.values.map_or(0.0, |v| v.look().glow_radius())
    }

    /// How strongly the glow adds to the sky, 0 to 1 (`look.glow_strength`), or `0.0` without
    /// values.
    #[func]
    pub fn glow_strength(&self) -> f32 {
        self.values.map_or(0.0, |v| v.look().glow_strength())
    }

    /// How far the rim shows past a fighter's shape, in pixels (`look.rim_width`), or `0.0` without
    /// values.
    #[func]
    pub fn rim_width(&self) -> f32 {
        self.values.map_or(0.0, |v| v.look().rim_width())
    }

    /// How far the rim shows during a wind-up, in pixels (`look.windup_rim_width`), or `0.0`
    /// without values.
    #[func]
    pub fn windup_rim_width(&self) -> f32 {
        self.values.map_or(0.0, |v| v.look().windup_rim_width())
    }

    /// The torches' brightness (`look.torch_energy`), or `0.0` without values.
    #[func]
    pub fn torch_energy(&self) -> f32 {
        self.values.map_or(0.0, |v| v.look().torch_energy())
    }

    /// How much the torches' brightness varies, 0 to 1 (`look.torch_flicker`), or `0.0` without
    /// values.
    #[func]
    pub fn torch_flicker(&self) -> f32 {
        self.values.map_or(0.0, |v| v.look().torch_flicker())
    }

    /// How fast the torches flicker, in noise steps per second (`look.torch_flicker_speed`), or
    /// `0.0` without values.
    #[func]
    pub fn torch_flicker_speed(&self) -> f32 {
        self.values.map_or(0.0, |v| v.look().torch_flicker_speed())
    }

    /// How dark the screen edges get, 0 to 1 (`look.vignette_strength`), or `0.0` without values.
    #[func]
    pub fn vignette_strength(&self) -> f32 {
        self.values.map_or(0.0, |v| v.look().vignette_strength())
    }

    /// How gradually the edges darken, 0 to 1 (`look.vignette_softness`), or `0.0` without values.
    #[func]
    pub fn vignette_softness(&self) -> f32 {
        self.values.map_or(0.0, |v| v.look().vignette_softness())
    }

    /// The potions' halo opacity, 0 to 1 (`look.potion_glow_alpha`), or `0.0` without values.
    #[func]
    pub fn potion_glow_alpha(&self) -> f32 {
        self.values.map_or(0.0, |v| v.look().potion_glow_alpha())
    }

    /// The potions' halo size relative to the flask (`look.potion_glow_scale`), or `0.0` without
    /// values.
    #[func]
    pub fn potion_glow_scale(&self) -> f32 {
        self.values.map_or(0.0, |v| v.look().potion_glow_scale())
    }

    /// How far the hero travels per step, in pixels (`animation.stride_length`), or `0.0` without
    /// values. The walk plays at the hero's speed divided by this.
    #[func]
    pub fn stride_length(&self) -> f32 {
        self.values.map_or(0.0, |v| v.animation().stride_length())
    }

    /// Slow breaths per second while the hero stands (`animation.breath_rate`), or `0.0` without
    /// values.
    #[func]
    pub fn breath_rate(&self) -> f32 {
        self.values.map_or(0.0, |v| v.animation().breath_rate())
    }

    /// Seconds the hero's pose takes to settle from walking into standing
    /// (`animation.blend_time`), or `0.0` without values.
    #[func]
    pub fn blend_time(&self) -> f32 {
        self.values.map_or(0.0, |v| v.animation().blend_time())
    }

    /// The first warning of the last successful load or reload, or `""` when there is none (every
    /// warning is printed to the output panel). The values are in use either way; a warning only
    /// flags a combination that is probably a slip.
    #[func]
    pub fn warning(&self) -> GString {
        self.warnings
            .first()
            .map_or_else(GString::new, |w| GString::from(&w.to_string()))
    }

    /// Where the last load or reload failed (a field path or the file path), or `""` if it
    /// succeeded. Lets the overlay show a start-up error it was not around to hear.
    #[func]
    pub fn rejected_field(&self) -> GString {
        self.rejection
            .as_ref()
            .map_or_else(GString::new, |e| GString::from(e.field()))
    }

    /// Why the last load or reload failed, or `""` if it succeeded.
    #[func]
    pub fn rejected_reason(&self) -> GString {
        self.rejection
            .as_ref()
            .map_or_else(GString::new, |e| GString::from(&e.reason()))
    }
}

impl TuningStore {
    /// The values in use, copied, or `None` while no load has succeeded. Rust callers read this
    /// every time they need tuning instead of keeping their own copy.
    pub fn values(&self) -> Option<TuningValues> {
        self.values
    }

    /// The wave list and its timing, cloned, or `None` while no load has succeeded. Only the wave
    /// director reads it, once per tick; it is apart from [`values`](Self::values) because a list
    /// cannot be `Copy`.
    pub fn waves(&self) -> Option<WaveTuning> {
        self.waves.clone()
    }

    /// The stage's encounters, cloned, left to right; empty while no load has succeeded. Only
    /// the stage reads it, when the [`revision`](Self::revision) changes.
    pub fn encounters(&self) -> Vec<EncounterSpec> {
        self.encounters.clone()
    }

    /// Reads and checks the file, and swaps the values in only if all of them are valid.
    fn load(&mut self) -> Result<(), TuningError> {
        let size = self
            .base()
            .get_viewport()
            .map_or(Vector2::ZERO, |viewport| viewport.get_visible_rect().size);
        let screen = ScreenSize {
            width: size.x,
            height: size.y,
        };
        let result = tuning::read_raw_tuning().and_then(|raw| tuning::validate(&raw, screen));
        match result {
            Ok(checked) => {
                self.warnings = tuning::warnings(&checked.values);
                for warning in &self.warnings {
                    godot_warn!("Tuning: {warning}");
                }
                self.values = Some(checked.values);
                self.waves = Some(checked.waves);
                self.encounters = checked.encounters;
                self.revision += 1;
                self.rejection = None;
                Ok(())
            }
            Err(error) => {
                godot_error!("Tuning: {error}");
                self.rejection = Some(error.clone());
                Err(error)
            }
        }
    }
}
