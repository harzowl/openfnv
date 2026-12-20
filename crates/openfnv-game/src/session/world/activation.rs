//! The reference under the crosshair and load-door activation.

use openfnv_core::{Direction, FormId, GameUnits, Offset, Position};
use openfnv_data::{ItemKind, RecordKind};
use openfnv_world::ReferenceHandle;

use super::super::Session;

/// Retail built-in default for `iActivatePickLength`.
const DEFAULT_ACTIVATE_PICK_LENGTH: f32 = 150.0;

/// Retail `fActivatePickSphereRadius` default from `Fallout_default.ini`.
const DEFAULT_ACTIVATE_PICK_RADIUS: f32 = 16.0;

/// Maximum fuzzy candidates the view caster ray-checks (`iMaxViewCasterPicksFuzzy`).
const MAX_FUZZY_CHECKS: u32 = 5;

/// Extra reach when confirming a fuzzy candidate's line of sight.
const LINE_EPSILON: f32 = 1.0e-3;

/// One fuzzy candidate found by the sphere sweep.
struct FuzzyCandidate {
    /// Candidate reference.
    reference: ReferenceHandle,

    /// Distance from the eye to the touching point.
    distance: f32,

    /// Perpendicular distance from the view line to the touching point.
    offset: f32,
}

/// State carried while scanning the sphere sweep for a fuzzy pick.
struct FuzzySearch<'a> {
    /// Session supplying the world and physics queries.
    session: &'a Session,

    /// Eye position at the start of the view ray.
    origin: Position,

    /// Unit view direction.
    direction: Direction,

    /// Best visible candidate so far.
    best: Option<FuzzyCandidate>,

    /// Number of line-of-sight rays cast so far.
    checks: u32,
}

impl FuzzySearch<'_> {
    /// Tests one sweep hit and updates the best candidate when it wins.
    fn consider(&mut self, reference: ReferenceHandle, owner: FormId, point: Position) {
        let offset = line_offset(self.origin, self.direction, point);

        if self
            .best
            .as_ref()
            .is_some_and(|candidate| offset >= candidate.offset)
        {
            return;
        }

        if self.checks >= MAX_FUZZY_CHECKS {
            return;
        }

        let same_reference = self
            .best
            .as_ref()
            .is_some_and(|candidate| candidate.reference == reference);

        if !same_reference {
            self.checks += 1;

            if !self.session.fuzzy_point_visible(self.origin, point, owner) {
                return;
            }
        }

        self.best = Some(FuzzyCandidate {
            reference,
            distance: distance(self.origin, point),
            offset,
        });
    }
}

impl Session {
    /// Returns the activatable reference under the crosshair, or `None`.
    ///
    /// The pick follows the retail view caster: a ray resolves the exact
    /// target and a sphere sweep supplies fuzzy candidates, which replace
    /// static geometry. Only an unobstructed load door within reach counts as
    /// an activation target.
    #[must_use]
    pub fn activation_target(&self) -> Option<ReferenceHandle> {
        let picked = self.picked_reference()?;

        self.can_activate(picked).then_some(picked)
    }

    /// Returns the reference under the view ray before activation filtering.
    fn picked_reference(&self) -> Option<ReferenceHandle> {
        let (origin, direction) = self.view_ray()?;
        let length = self.activation_pick_length();
        let radius = self.activation_pick_radius();
        let exact = self.exact_pick(origin, direction, length);
        let fuzzy = self.fuzzy_pick(origin, direction, length, radius);

        self.choose_pick(exact, fuzzy).map(|chosen| chosen.0)
    }

    /// Returns the interactable reference under the crosshair, or `None`.
    ///
    /// Retail fills the reticle for any enabled reference with an activation
    /// action, not only load doors. Disabled non-actors and world geometry
    /// leave the default reticle.
    #[must_use]
    pub fn crosshair_target(&self) -> Option<ReferenceHandle> {
        let picked = self.picked_reference()?;

        self.crosshair_interactable(picked).then_some(picked)
    }

    /// Returns whether the reticle is filled for the current view target.
    #[must_use]
    pub fn crosshair_filled(&self) -> bool {
        self.crosshair_target().is_some()
    }

    /// Returns whether the reticle hides for the current session state.
    ///
    /// Retail hides the reticle for dialogue, blocking menus and disabled
    /// movement controls. Normal exploration, including no target, keeps it
    /// visible.
    #[must_use]
    pub fn crosshair_visible(&self) -> bool {
        !self.opening_modal_open()
            && self.active_dialogue_line().is_none()
            && !self.dialogue_menu_open()
            && !self.disabled_controls().movement
    }

    /// Returns whether one picked reference counts as an activation target.
    fn crosshair_interactable(&self, reference: ReferenceHandle) -> bool {
        let world = self.read_world();
        let Some(entry) = world.reference(reference) else {
            return false;
        };

        if !world.reference_enabled(reference) {
            return false;
        }

        if entry.data().teleport.is_some() {
            return true;
        }

        let base_handle = entry.base();
        let Some(form) = world.form_data(base_handle) else {
            return false;
        };

        match form.kind() {
            RecordKind::Door
            | RecordKind::Furniture
            | RecordKind::Activator
            | RecordKind::TalkingActivator
            | RecordKind::Terminal
            | RecordKind::PlaceableWater => true,
            RecordKind::Item => world
                .item_data(base_handle)
                .is_none_or(|item| item.kind != ItemKind::Light),
            RecordKind::ActorBase => true,
            _ => false,
        }
    }

    /// Returns the activation pick reach from the game settings.
    fn activation_pick_length(&self) -> f32 {
        self.world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .game_setting_int("iActivatePickLength")
            .map_or(DEFAULT_ACTIVATE_PICK_LENGTH, |value| value as f32)
    }

    /// Returns the activation pick sphere radius from the game settings.
    fn activation_pick_radius(&self) -> f32 {
        self.world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .game_setting_float("fActivatePickSphereRadius")
            .unwrap_or(DEFAULT_ACTIVATE_PICK_RADIUS)
    }

    /// Activates the picked load door.
    ///
    /// Returns whether a door moved the player.
    pub fn activate(&mut self) -> bool {
        let _span = tracing::trace_span!("activate_door").entered();

        if let Some(reference) = self.activation_target() {
            let teleport = self
                .read_world()
                .reference(reference)
                .and_then(|value| value.data().teleport);

            if let Some(teleport) = teleport {
                return self.teleport(teleport);
            }
        }

        self.activate_opening_reference()
    }

    /// Returns the eye position and unit view direction.
    fn view_ray(&self) -> Option<(Position, Direction)> {
        let position = self.physics.character_position(&self.character)?;
        let origin = Position::new(
            position.x,
            position.y,
            position.z + self.character.eye_height(),
        );
        let (yaw_sine, yaw_cosine) = self.rotation.yaw.sin_cos();
        let (pitch_sine, pitch_cosine) = self.rotation.pitch.sin_cos();
        let direction = Direction::new(
            -yaw_sine * pitch_cosine,
            yaw_cosine * pitch_cosine,
            pitch_sine,
        );

        Some((origin, direction))
    }

    /// Returns the first unobstructed reference on the view ray.
    fn exact_pick(
        &self,
        origin: Position,
        direction: Direction,
        length: f32,
    ) -> Option<(ReferenceHandle, f32)> {
        let hit =
            self.physics
                .ray_hit(origin, direction, GameUnits::new(length), &self.character)?;
        let owner = hit.owner?;
        let reference = self.reference_handle(owner)?;

        Some((reference, hit.distance))
    }

    /// Sweeps the pick sphere and returns the best visible fuzzy candidate.
    ///
    /// Static-layer references are skipped, matching the retail view caster's
    /// layer filter; references on other layers are checked against the view
    /// line and the nearest one wins.
    fn fuzzy_pick(
        &self,
        origin: Position,
        direction: Direction,
        length: f32,
        radius: f32,
    ) -> Option<(ReferenceHandle, f32)> {
        let hits = self.physics.sphere_sweep(
            origin,
            direction,
            GameUnits::new(radius),
            GameUnits::new(length),
            &self.character,
        );
        let mut search = FuzzySearch {
            session: self,
            origin,
            direction,
            best: None,
            checks: 0,
        };

        for hit in hits {
            let Some(owner) = hit.owner else {
                continue;
            };
            let Some(reference) = self.reference_handle(owner) else {
                continue;
            };

            if !self.fuzzy_eligible(reference) {
                continue;
            }

            search.consider(reference, owner, hit.point);
        }

        search
            .best
            .map(|candidate| (candidate.reference, candidate.distance))
    }

    /// Returns whether a fuzzy candidate's touching point is unobstructed.
    fn fuzzy_point_visible(&self, origin: Position, point: Position, owner: FormId) -> bool {
        let delta = origin.offset_to(point);
        let length = vector_length(delta);

        if length <= LINE_EPSILON {
            return true;
        }

        let direction = Direction::new(delta.x / length, delta.y / length, delta.z / length);
        let hit = self.physics.ray_hit(
            origin,
            direction,
            GameUnits::new(length + LINE_EPSILON),
            &self.character,
        );

        match hit {
            None => true,
            Some(hit) => hit.owner == Some(owner),
        }
    }

    /// Chooses the exact pick unless a fuzzy candidate may replace it.
    fn choose_pick(
        &self,
        exact: Option<(ReferenceHandle, f32)>,
        fuzzy: Option<(ReferenceHandle, f32)>,
    ) -> Option<(ReferenceHandle, f32)> {
        match (exact, fuzzy) {
            (Some((exact_ref, _)), Some((fuzzy_ref, fuzzy_distance)))
                if exact_ref != fuzzy_ref && self.fuzzy_replaces(exact_ref) =>
            {
                Some((fuzzy_ref, fuzzy_distance))
            }
            (None, Some(fuzzy)) => Some(fuzzy),
            (exact, _) => exact,
        }
    }

    /// Returns whether the reference's collision is off the static layer.
    fn fuzzy_eligible(&self, reference: ReferenceHandle) -> bool {
        !matches!(
            self.reference_kind(reference),
            Some(RecordKind::Static | RecordKind::StaticCollection | RecordKind::Door)
        )
    }

    /// Returns whether a fuzzy candidate replaces an exact reference.
    fn fuzzy_replaces(&self, reference: ReferenceHandle) -> bool {
        match self.reference_kind(reference) {
            Some(RecordKind::Static | RecordKind::StaticCollection) => true,
            Some(_) => false,
            None => true,
        }
    }

    /// Returns the base form kind of a reference, when both exist.
    fn reference_kind(&self, reference: ReferenceHandle) -> Option<RecordKind> {
        let world = self
            .world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let reference = world.reference(reference)?;

        world.form_data(reference.base()).map(|form| form.kind())
    }

    /// Returns whether a reference can be activated as a load door.
    fn can_activate(&self, reference: ReferenceHandle) -> bool {
        let world = self
            .world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        world.reference_enabled(reference)
            && world
                .reference(reference)
                .is_some_and(|value| value.data().teleport.is_some())
    }
}

/// Returns the perpendicular distance from a point to a ray line.
fn line_offset(origin: Position, direction: Direction, point: Position) -> f32 {
    let delta = origin.offset_to(point);
    let along = dot(delta, direction);
    let nearest = Offset::new(
        direction.x * along,
        direction.y * along,
        direction.z * along,
    );
    let perpendicular = delta.offset_by(nearest.scaled(-1.0));

    vector_length(perpendicular)
}

/// Returns the distance between two game-space points.
fn distance(left: Position, right: Position) -> f32 {
    vector_length(left.offset_to(right))
}

/// Returns the dot product of a displacement and a direction.
fn dot(left: Offset, right: Direction) -> f32 {
    left.x * right.x + left.y * right.y + left.z * right.z
}

/// Returns the length of a game-space displacement.
fn vector_length(vector: Offset) -> f32 {
    (vector.x * vector.x + vector.y * vector.y + vector.z * vector.z).sqrt()
}
