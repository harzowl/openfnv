//! Model path, role and attachment records shared by placements.

/// Archive model path and render classification for one placement.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedModel {
    /// Archive model path resolved from the static or collection part.
    pub path: String,

    /// Whether the owning reference has the special render imposter flag.
    pub imposter: bool,

    /// Whether this model belongs to a runtime actor rendered separately.
    pub actor: bool,
}

impl PlacedModel {
    /// Returns the archive model path.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Returns whether the owning reference has the render imposter flag.
    #[must_use]
    pub const fn is_imposter(&self) -> bool {
        self.imposter
    }

    /// Returns whether this model belongs to a separately rendered actor.
    #[must_use]
    pub const fn is_actor(&self) -> bool {
        self.actor
    }
}

/// Bone model and node name used to place an attached actor part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoneAttachment {
    /// Archive path of the skeleton or head model holding the bone.
    pub model: String,

    /// Named node whose model-space matrix receives the attached part.
    pub bone: String,
}

/// Role of one humanoid actor render part.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActorPartKind {
    /// Head mesh carrying the face geometry.
    Head,

    /// Face feature mesh attached to the head bone.
    Face,

    /// Upper body or hand mesh.
    Body,

    /// Hair style mesh attached to the head bone.
    Hair,
}

/// Model path and optional bone attachment of one actor render part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActorPartModel {
    /// Archive model path of the part.
    pub path: String,

    /// Skeleton bone the part attaches to, when it follows a bone.
    pub bone_attachment: Option<BoneAttachment>,
}
