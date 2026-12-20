//! Session pose, state accessors and movement direction helpers.

use std::f32::consts::{PI, TAU};

use openfnv_core::{FormId, GameTime, PlanarDirection, Position, Radians, Triangle};
use openfnv_data::{Rotation, Transform};
use openfnv_world::{CellHandle, World};

use super::super::{Input, LOOK_LIMIT, MOUSE_SENSITIVITY, Pose, Session};

/// Original default for `fDefaultWorldFOV`, in degrees.
const DEFAULT_WORLD_FOV: f32 = 75.0;

/// Original default for `fNearDistance`.
const DEFAULT_NEAR_DISTANCE: f32 = 5.0;

/// Original fallback and clamp limit for the scene far distance.
const MAX_SCENE_FAR_DISTANCE: f32 = 163_840.0;

/// Original default for `fNoLODFarDistanceMin`.
const DEFAULT_NO_LOD_FAR_MIN: f32 = 1_700.0;

/// Original default for `fNoLODFarDistanceMax`.
const DEFAULT_NO_LOD_FAR_MAX: f32 = 10_240.0;

impl Session {
    /// Returns the retail pitch limit used by first-person looking.
    #[must_use]
    pub fn look_limit() -> Radians {
        Radians::new(LOOK_LIMIT)
    }

    /// Returns the retail starting game hour for a new session.
    #[must_use]
    pub fn initial_game_hour() -> GameTime {
        GameTime::from_hours(super::super::DEFAULT_GAME_HOUR)
    }

    /// Adds one world-space convex hull as static collision.
    ///
    /// Returns whether Rapier accepted the hull.
    pub fn add_static_hull(&mut self, vertices: &[Position]) -> bool {
        self.physics.add_static_convex_hull(vertices).is_some()
    }

    /// Adds one world-space triangle mesh as static collision.
    ///
    /// Returns whether Rapier accepted the mesh.
    pub fn add_static_trimesh(&mut self, vertices: &[Position], triangles: &[Triangle]) -> bool {
        self.physics
            .add_static_trimesh(vertices, triangles)
            .is_some()
    }

    /// Returns the horizontal world FOV in degrees from the game settings.
    ///
    /// The original defaults `fDefaultWorldFOV` to 75 degrees and lets the
    /// setting override it.
    #[must_use]
    pub fn camera_fov_degrees(&self) -> f32 {
        self.world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .game_setting_float("fDefaultWorldFOV")
            .filter(|value| value.is_finite() && *value > 0.0 && *value < 180.0)
            .unwrap_or(DEFAULT_WORLD_FOV)
    }

    /// Returns the camera near plane in world units from `fNearDistance`.
    #[must_use]
    pub fn camera_near(&self) -> f32 {
        self.world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .game_setting_float("fNearDistance")
            .filter(|value| value.is_finite() && *value > 0.0)
            .unwrap_or(DEFAULT_NEAR_DISTANCE)
    }

    /// Returns the scene-graph far distance for the active cell.
    ///
    /// Interiors use the cell's lighting clip distance with the original
    /// validity limit. Exteriors map `fNoLODFarDistancePct` between the
    /// `fNoLODFarDistanceMin` and `fNoLODFarDistanceMax` settings.
    #[must_use]
    pub fn camera_far(&self) -> f32 {
        let limit = MAX_SCENE_FAR_DISTANCE;
        let world = self
            .world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let cell = world.cell(self.cell);

        if self.worldspace.is_none() {
            let clip = cell
                .and_then(|cell| cell.lighting())
                .map(|lighting| lighting.fog_clip)
                .unwrap_or(limit);

            if !clip.is_finite() || clip <= 0.0 || clip > limit {
                limit
            } else {
                clip
            }
        } else {
            let min = crate::character::game_setting_or(
                &world,
                "fNoLODFarDistanceMin",
                DEFAULT_NO_LOD_FAR_MIN,
            );
            let max = crate::character::game_setting_or(
                &world,
                "fNoLODFarDistanceMax",
                DEFAULT_NO_LOD_FAR_MAX,
            );
            let percent = crate::character::game_setting_or(&world, "fNoLODFarDistancePct", 1.0);

            if max <= 0.0 {
                limit
            } else {
                min + percent * (max - min)
            }
        }
    }

    /// Returns the FormID of the cell currently containing the player.
    #[must_use]
    pub const fn active_cell_id(&self) -> openfnv_core::FormId {
        self.cell_id
    }

    /// Returns the current cell and pose, including the eye and centre offsets.
    #[must_use]
    pub fn pose(&self) -> Option<Pose> {
        let position = self.physics.character_position(&self.character)?;

        Some(Pose {
            cell: self.cell_id,
            transform: Transform::new(position, self.rotation),
            eye_height: self.character.eye_height(),
            center_height: self.character.center_height(),
        })
    }

    /// Teleports the player capsule to a world-space feet position.
    ///
    /// Used by scripted `MoveTo`/`SetPos` results, save restoration tests and
    /// opening trigger checkpoints.
    pub fn teleport_player_to(&mut self, feet: Position) {
        let position = Position::new(feet.x, feet.y, feet.z + self.character.center_height());
        self.physics
            .teleport_character(&mut self.character, position);
    }

    /// Returns whether the temporary fly mode is active.
    #[must_use]
    pub const fn is_flying(&self) -> bool {
        self.flying
    }

    /// Hour used by the sky and weather; advanced by the session clock.
    #[must_use]
    pub const fn game_hour(&self) -> GameTime {
        GameTime::from_hours(self.game_hour)
    }

    /// Sets the hour of day, wrapping values outside `0..24`.
    pub fn set_game_hour(&mut self, hour: GameTime) {
        self.game_hour = hour.wrapped().hours();
        self.update_weather();
    }

    /// Returns whole game days passed since the session started.
    #[must_use]
    pub const fn days_passed(&self) -> u32 {
        self.days_passed
    }

    /// Returns the global time multiplier requested by scripts.
    #[must_use]
    pub const fn global_time_multiplier(&self) -> f32 {
        self.global_time_multiplier
    }

    /// Returns whether audio should ignore the global time multiplier.
    #[must_use]
    pub const fn audio_ignores_time_multiplier(&self) -> bool {
        self.audio_ignore_time_multiplier
    }

    /// Sets the global time multiplier and audio ignore flag.
    ///
    /// Non-finite and negative multipliers are stored as given but freeze
    /// simulation until replaced with a finite non-negative value.
    pub fn set_global_time_multiplier(&mut self, multiplier: f32, ignore_audio: bool) {
        // TODO(#413): reset the multiplier when the dialogue menu opens.
        // TODO(#414): reset the multiplier when the VATS menu closes.
        self.global_time_multiplier = multiplier;
        self.audio_ignore_time_multiplier = ignore_audio;
    }

    /// Returns whether quest script processing is enabled.
    #[must_use]
    pub fn script_processing_enabled(&self) -> bool {
        self.script.script_processing_enabled()
    }

    /// Toggles quest script processing and returns the new state.
    pub fn toggle_script_processing(&mut self) -> bool {
        self.script.toggle_script_processing()
    }

    /// Returns a script-written global value when one exists.
    #[must_use]
    pub fn global_override(&self, form: FormId) -> Option<f32> {
        self.script.global_override(form)
    }

    /// Returns whether an imposter reference is in an active cell region list.
    #[must_use]
    pub fn is_imposter_active(&self, reference: FormId) -> bool {
        self.active_imposters.contains(&reference)
    }

    /// Returns the current cell, which follows the player across the exterior grid.
    #[must_use]
    pub const fn cell(&self) -> CellHandle {
        self.cell
    }

    /// Returns the exterior cell window radius used for terrain.
    #[must_use]
    pub const fn cell_radius(&self) -> i32 {
        self.cell_radius
    }

    /// Changes the exterior cell window radius for future terrain rebuilds.
    pub fn set_cell_radius(&mut self, cell_radius: i32) {
        self.cell_radius = cell_radius;

        if let Err(error) = self.ensure_window(self.cell) {
            tracing::warn!(%error, "cell window payload could not be loaded");
        }
    }

    /// Runs a read-only closure with the runtime world under a short read lock.
    ///
    /// The guard never escapes the closure, so callers cannot hold the world
    /// lock across parsing, asset preparation or other expensive work.
    pub fn with_world<R>(&self, f: impl FnOnce(&World) -> R) -> R {
        let world = self
            .world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        f(&world)
    }

    /// Runs a mutating closure with the runtime world under a short write lock.
    ///
    /// The guard never escapes the closure, so callers cannot hold the world
    /// lock across parsing, asset preparation or other expensive work.
    pub fn with_world_mut<R>(&mut self, f: impl FnOnce(&mut World) -> R) -> R {
        let mut world = self
            .world
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        f(&mut world)
    }

    /// Returns a handle that a background scene or collision builder can own.
    #[must_use]
    pub fn world_handle(&self) -> std::sync::Arc<std::sync::RwLock<World>> {
        std::sync::Arc::clone(&self.world)
    }

    /// Applies a mouse-look delta to the player rotation.
    ///
    /// `MobileObject::SetLooking` clamps the looking angle and the heading
    /// wraps to `[-pi, pi)`. The look is per host frame, so it lands even when
    /// the clock returns no fixed step.
    pub(crate) fn apply_look(&mut self, look: Rotation) {
        self.rotation.yaw = wrap_angle(self.rotation.yaw + look.yaw);
        self.rotation.pitch = (self.rotation.pitch + look.pitch).clamp(-LOOK_LIMIT, LOOK_LIMIT);
    }

    /// Maps the axes to a world-space horizontal direction.
    pub(crate) fn direction(&self, input: Input) -> PlanarDirection {
        let (sine, cosine) = self.rotation.yaw.sin_cos();

        PlanarDirection::new(
            -sine * input.forward + cosine * input.right,
            cosine * input.forward + sine * input.right,
        )
    }
}

/// Converts a reference rotation to the player look basis.
///
/// Gamebryo reference yaw turns clockwise from +Y, while the player look basis
/// turns counter-clockwise. The reference pitch points down; the player look
/// pitch points up. Roll has no first-person look component.
pub(crate) fn player_rotation(rotation: Rotation) -> Rotation {
    Rotation::new(
        Radians::new(-rotation.pitch),
        Radians::new(0.0),
        Radians::new(-rotation.yaw),
    )
}

/// Mouse motion in screen units for one frame.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct MouseMotion {
    /// Horizontal motion, positive to the right.
    pub horizontal: f32,

    /// Vertical motion, positive down.
    pub vertical: f32,
}

impl MouseMotion {
    /// Builds mouse motion from its named axes.
    #[must_use]
    pub const fn new(horizontal: f32, vertical: f32) -> Self {
        Self {
            horizontal,
            vertical,
        }
    }
}

/// Converts accumulated mouse motion into a look delta in radians.
///
/// The host reports horizontal motion to the right and vertical motion down.
/// Both axes are negated so moving right turns right and moving down looks down.
#[must_use]
pub fn mouse_look(motion: MouseMotion) -> Rotation {
    Rotation::new(
        Radians::new(-motion.vertical * MOUSE_SENSITIVITY),
        Radians::new(0.0),
        Radians::new(-motion.horizontal * MOUSE_SENSITIVITY),
    )
}

/// Wraps an angle to `[-pi, pi)`.
fn wrap_angle(angle: f32) -> f32 {
    let angle = angle.rem_euclid(TAU);

    if angle >= PI { angle - TAU } else { angle }
}
