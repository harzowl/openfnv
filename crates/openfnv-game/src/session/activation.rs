//! The reference under the crosshair and load-door activation.

use openfnv_core::FormId;
use openfnv_data::RecordKind;
use openfnv_world::ReferenceHandle;

use super::Session;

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
    origin: [f32; 3],

    /// Unit view direction.
    direction: [f32; 3],

    /// Best visible candidate so far.
    best: Option<FuzzyCandidate>,

    /// Number of line-of-sight rays cast so far.
    checks: u32,
}

impl FuzzySearch<'_> {
    /// Tests one sweep hit and updates the best candidate when it wins.
    fn consider(&mut self, reference: ReferenceHandle, owner: FormId, point: [f32; 3]) {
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
        let (origin, direction) = self.view_ray()?;
        let length = self.activation_pick_length();
        let radius = self.activation_pick_radius();
        let exact = self.exact_pick(origin, direction, length);
        let fuzzy = self.fuzzy_pick(origin, direction, length, radius);
        let chosen = self.choose_pick(exact, fuzzy)?;

        self.can_activate(chosen.0).then_some(chosen.0)
    }

    /// Returns the activation pick reach from the game settings.
    fn activation_pick_length(&self) -> f32 {
        self.world
            .game_setting_int("iActivatePickLength")
            .map_or(DEFAULT_ACTIVATE_PICK_LENGTH, |value| value as f32)
    }

    /// Returns the activation pick sphere radius from the game settings.
    fn activation_pick_radius(&self) -> f32 {
        self.world
            .game_setting_float("fActivatePickSphereRadius")
            .unwrap_or(DEFAULT_ACTIVATE_PICK_RADIUS)
    }

    /// Activates the picked load door.
    ///
    /// Returns whether a door moved the player.
    pub fn activate(&mut self) -> bool {
        let _span = tracing::trace_span!("activate_door").entered();
        let Some(reference) = self.activation_target() else {
            return false;
        };
        let Some(teleport) = self
            .world
            .reference(reference)
            .and_then(|value| value.data().teleport)
        else {
            return false;
        };

        self.teleport(teleport)
    }

    /// Returns the eye position and unit view direction.
    fn view_ray(&self) -> Option<([f32; 3], [f32; 3])> {
        let position = self.physics.character_position(&self.character)?;
        let origin = [
            position[0],
            position[1],
            position[2] + self.character.eye_height(),
        ];
        let (yaw_sine, yaw_cosine) = self.rotation.yaw.sin_cos();
        let (pitch_sine, pitch_cosine) = self.rotation.pitch.sin_cos();
        let direction = [
            -yaw_sine * pitch_cosine,
            yaw_cosine * pitch_cosine,
            pitch_sine,
        ];

        Some((origin, direction))
    }

    /// Returns the first unobstructed reference on the view ray.
    fn exact_pick(
        &self,
        origin: [f32; 3],
        direction: [f32; 3],
        length: f32,
    ) -> Option<(ReferenceHandle, f32)> {
        let hit = self
            .physics
            .ray_hit(origin, direction, length, &self.character)?;
        let owner = hit.owner?;
        let reference = self.reference_for_form(owner)?;

        Some((reference, hit.distance))
    }

    /// Sweeps the pick sphere and returns the best visible fuzzy candidate.
    ///
    /// Static-layer references are skipped, matching the retail view caster's
    /// layer filter; references on other layers are checked against the view
    /// line and the nearest one wins.
    fn fuzzy_pick(
        &self,
        origin: [f32; 3],
        direction: [f32; 3],
        length: f32,
        radius: f32,
    ) -> Option<(ReferenceHandle, f32)> {
        let hits = self
            .physics
            .sphere_sweep(origin, direction, radius, length, &self.character);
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
            let Some(reference) = self.reference_for_form(owner) else {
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
    fn fuzzy_point_visible(&self, origin: [f32; 3], point: [f32; 3], owner: FormId) -> bool {
        let delta = subtract(point, origin);
        let length = vector_length(delta);

        if length <= LINE_EPSILON {
            return true;
        }

        let direction = scale(delta, 1.0 / length);
        let hit = self
            .physics
            .ray_hit(origin, direction, length + LINE_EPSILON, &self.character);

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
        let reference = self.world.reference(reference)?;

        self.world
            .form_data(reference.base())
            .map(|form| form.kind())
    }

    /// Returns whether a reference can be activated as a load door.
    fn can_activate(&self, reference: ReferenceHandle) -> bool {
        self.world.reference_enabled(reference)
            && self
                .world
                .reference(reference)
                .is_some_and(|value| value.data().teleport.is_some())
    }

    /// Resolves a placed-reference FormID back to its handle.
    fn reference_for_form(&self, form: FormId) -> Option<ReferenceHandle> {
        let handle = self.world.form(form)?;

        self.world.reference_by_form(handle)
    }
}

/// Returns the perpendicular distance from a point to a ray line.
fn line_offset(origin: [f32; 3], direction: [f32; 3], point: [f32; 3]) -> f32 {
    let delta = subtract(point, origin);
    let along = dot(delta, direction);
    let nearest = scale(direction, along);
    let perpendicular = subtract(delta, nearest);

    vector_length(perpendicular)
}

/// Returns the distance between two game-space points.
fn distance(left: [f32; 3], right: [f32; 3]) -> f32 {
    vector_length(subtract(left, right))
}

/// Subtracts two game-space vectors.
fn subtract(left: [f32; 3], right: [f32; 3]) -> [f32; 3] {
    [left[0] - right[0], left[1] - right[1], left[2] - right[2]]
}

/// Scales a game-space vector.
fn scale(vector: [f32; 3], factor: f32) -> [f32; 3] {
    [vector[0] * factor, vector[1] * factor, vector[2] * factor]
}

/// Returns the dot product of two game-space vectors.
fn dot(left: [f32; 3], right: [f32; 3]) -> f32 {
    left[0] * right[0] + left[1] * right[1] + left[2] * right[2]
}

/// Returns the length of a game-space vector.
fn vector_length(vector: [f32; 3]) -> f32 {
    dot(vector, vector).sqrt()
}
