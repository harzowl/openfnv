//! Deterministic cell and reference indexes maintained by world mutations.

use openfnv_core::FormId;

use crate::form::{Form, FormHandle, FormLink};
use crate::world::World;

/// Key for an exterior cell grid bucket in a worldspace index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct GridKey {
    /// Worldspace owning the exterior grid; interior cells use `None` separately.
    worldspace: Option<FormHandle>,

    /// Exterior grid X coordinate in cell units.
    grid_x: i32,

    /// Exterior grid Y coordinate in cell units.
    grid_y: i32,
}

impl GridKey {
    /// Builds a bucket key from a worldspace and exterior grid coordinates.
    pub(crate) const fn new(worldspace: Option<FormHandle>, grid_x: i32, grid_y: i32) -> Self {
        Self {
            worldspace,
            grid_x,
            grid_y,
        }
    }
}

/// One form handle paired with its stored header.
#[derive(Clone, Copy)]
pub struct FormEntry<'a> {
    /// Handle identifying the form in the world arena.
    pub link: FormLink,

    /// Form header referenced by `handle`.
    pub form: &'a Form,
}
impl std::ops::Deref for FormEntry<'_> {
    type Target = FormLink;

    fn deref(&self) -> &Self::Target {
        &self.link
    }
}

impl std::ops::DerefMut for FormEntry<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.link
    }
}

impl World {
    /// `None` when no form uses the ID.
    #[must_use]
    pub fn form(&self, id: FormId) -> Option<FormHandle> {
        self.forms.handle(id)
    }

    /// `None` for a stale handle.
    #[must_use]
    pub fn form_data(&self, form: FormHandle) -> Option<&Form> {
        self.forms.get(form)
    }

    /// Iterates form headers in insertion order.
    pub fn forms(&self) -> impl Iterator<Item = FormEntry<'_>> {
        self.forms.iter().map(|entry| FormEntry {
            link: FormLink::new(entry.handle),
            form: entry.value.get(),
        })
    }
}
