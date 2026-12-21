//! The reference under the crosshair and load-door activation.

use openfnv_core::{Direction, FormId, GameUnits, Offset, Position};
use openfnv_data::RecordKind;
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

/// Eye position and unit direction used for one activation view cast.
struct ViewRay {
    /// Eye position above the character's capsule centre, in game coordinates.
    origin: Position,

    /// Unit view direction derived from the camera yaw and pitch.
    direction: Direction,
}

/// One reference picked by the exact ray or fuzzy sphere sweep.
struct ActivationPick {
    /// Picked reference handle before eligibility confirmation.
    reference: ReferenceHandle,
}

/// One fuzzy candidate found by the sphere sweep.
struct FuzzyCandidate {
    /// Candidate reference.
    reference: ReferenceHandle,

    /// Perpendicular distance from the view line to the touching point.
    offset: f32,
}

/// Line-of-sight ray count budget consumed by one fuzzy search.
#[derive(Debug, Clone, Copy, Default)]
struct FuzzyCheckCount {
    /// Number of line-of-sight rays cast so far.
    value: u32,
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
    checks: FuzzyCheckCount,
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

        if self.checks.value >= MAX_FUZZY_CHECKS {
            return;
        }

        let same_reference = self
            .best
            .as_ref()
            .is_some_and(|candidate| candidate.reference == reference);

        if !same_reference {
            self.checks.value += 1;

            if !self.session.fuzzy_point_visible(self.origin, point, owner) {
                return;
            }
        }

        self.best = Some(FuzzyCandidate { reference, offset });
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
        let view = self.view_ray()?;
        let length = self.activation_pick_length();
        let radius = self.activation_pick_radius();
        let exact = self.exact_pick(view.origin, view.direction, length);
        let fuzzy = self.fuzzy_pick(view.origin, view.direction, length, radius);
        let chosen = self.choose_pick(exact, fuzzy)?;

        self.can_activate(chosen.reference)
            .then_some(chosen.reference)
    }

    /// Returns the activation pick reach from the game settings.
    fn activation_pick_length(&self) -> f32 {
        self.world_state
            .world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .game_setting_int("iActivatePickLength")
            .map_or(DEFAULT_ACTIVATE_PICK_LENGTH, |value| value as f32)
    }

    /// Returns the activation pick sphere radius from the game settings.
    fn activation_pick_radius(&self) -> f32 {
        self.world_state
            .world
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
    fn view_ray(&self) -> Option<ViewRay> {
        let position = self.physics.character_position(&self.player.character)?;
        let origin = Position::new(
            position.x,
            position.y,
            position.z + self.player.character.eye_height(),
        );
        let (yaw_sine, yaw_cosine) = self.player.rotation.yaw.sin_cos();
        let (pitch_sine, pitch_cosine) = self.player.rotation.pitch.sin_cos();
        let direction = Direction::new(
            -yaw_sine * pitch_cosine,
            yaw_cosine * pitch_cosine,
            pitch_sine,
        );

        Some(ViewRay { origin, direction })
    }

    /// Returns the first unobstructed reference on the view ray.
    fn exact_pick(
        &self,
        origin: Position,
        direction: Direction,
        length: f32,
    ) -> Option<ActivationPick> {
        let hit = self.physics.ray_hit(
            origin,
            direction,
            GameUnits::new(length),
            &self.player.character,
        )?;
        let owner = hit.owner?;
        let reference = self.reference_handle(owner)?;

        Some(ActivationPick { reference })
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
    ) -> Option<ActivationPick> {
        let hits = self.physics.sphere_sweep(
            origin,
            direction,
            GameUnits::new(radius),
            GameUnits::new(length),
            &self.player.character,
        );
        let mut search = FuzzySearch {
            session: self,
            origin,
            direction,
            best: None,
            checks: FuzzyCheckCount::default(),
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

        search.best.map(|candidate| ActivationPick {
            reference: candidate.reference,
        })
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
            &self.player.character,
        );

        match hit {
            None => true,
            Some(hit) => hit.owner == Some(owner),
        }
    }

    /// Chooses the exact pick unless a fuzzy candidate may replace it.
    fn choose_pick(
        &self,
        exact: Option<ActivationPick>,
        fuzzy: Option<ActivationPick>,
    ) -> Option<ActivationPick> {
        match (exact, fuzzy) {
            (Some(exact), Some(fuzzy))
                if exact.reference != fuzzy.reference && self.fuzzy_replaces(exact.reference) =>
            {
                Some(fuzzy)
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
            .world_state
            .world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let reference = world.reference(reference)?;

        world.form_data(reference.base()).map(|form| form.kind())
    }

    /// Returns whether a reference can be activated as a load door.
    fn can_activate(&self, reference: ReferenceHandle) -> bool {
        let world = self
            .world_state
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
    let perpendicular = delta.plus(nearest.scaled(-1.0));

    vector_length(perpendicular)
}

/// Returns the dot product of a displacement and a direction.
fn dot(left: Offset, right: Direction) -> f32 {
    left.x * right.x + left.y * right.y + left.z * right.z
}

/// Returns the length of a game-space displacement.
fn vector_length(vector: Offset) -> f32 {
    (vector.x * vector.x + vector.y * vector.y + vector.z * vector.z).sqrt()
}
