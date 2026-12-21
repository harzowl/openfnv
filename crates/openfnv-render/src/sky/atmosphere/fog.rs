//! Shared distance-fog profile types for interior and weather fog.

use openfnv_core::Rgb;

/// Near, far and falloff distances for one distance-fog profile.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FogDistances {
    /// Distance where fog begins, in world units.
    near: f32,

    /// Distance where fog is fully opaque, in world units.
    far: f32,

    /// Falloff exponent applied to the normalised fog distance.
    power: f32,
}

impl FogDistances {
    /// Builds distances from their named near, far and falloff values.
    #[must_use]
    pub(crate) const fn new(near: f32, far: f32, power: f32) -> Self {
        Self { near, far, power }
    }

    /// Returns the distance where fog begins, in world units.
    #[must_use]
    pub(crate) const fn near(self) -> f32 {
        self.near
    }

    /// Returns the distance where fog is fully opaque, in world units.
    #[must_use]
    pub(crate) const fn far(self) -> f32 {
        self.far
    }

    /// Returns the falloff exponent applied to the normalised fog distance.
    #[must_use]
    pub(crate) const fn power(self) -> f32 {
        self.power
    }

    /// Blends two fog-distance sets by the share assigned to `self`.
    #[must_use]
    pub(crate) fn blend(self, previous: Self, share: f32) -> Self {
        let inverse = 1.0 - share;

        Self {
            near: self.near * share + previous.near * inverse,
            far: self.far * share + previous.far * inverse,
            power: self.power * share + previous.power * inverse,
        }
    }
}

/// Generic distance-fog inputs written into the camera fog uniform.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FogValues {
    /// Fog colour in normalized RGB.
    color: Rgb,

    /// Near, far and falloff fog distances.
    distances: FogDistances,
}

impl FogValues {
    /// Builds a fog profile from its colour and distance values.
    #[must_use]
    pub(crate) const fn new(color: Rgb, distances: FogDistances) -> Self {
        Self { color, distances }
    }

    /// Returns the fog colour in normalized RGB.
    #[must_use]
    pub(crate) const fn color(self) -> Rgb {
        self.color
    }

    /// Returns the near, far and falloff fog distances.
    #[must_use]
    pub(crate) const fn distances(self) -> FogDistances {
        self.distances
    }

    /// Returns the distance where fog begins, in world units.
    #[must_use]
    pub(crate) const fn near(self) -> f32 {
        self.distances().near()
    }

    /// Returns the distance where fog is fully opaque, in world units.
    #[must_use]
    pub(crate) const fn far(self) -> f32 {
        self.distances().far()
    }

    /// Returns the falloff exponent applied to the normalised fog distance.
    #[must_use]
    pub(crate) const fn power(self) -> f32 {
        self.distances().power()
    }
}
