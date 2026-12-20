//! Cell-name, reference identity and worldspace lookup helpers for scripts.

use openfnv_core::FormId;
use openfnv_data::{ObjectBounds, RecordKind, ReferencePrimitive};

use crate::cell::CellHandle;
use crate::form::FormHandle;
use crate::world::World;

impl World {
    /// Finds an interior cell by case-insensitive editor ID or display name.
    #[must_use]
    pub fn interior_cell_by_editor_id(&self, name: &str) -> Option<CellHandle> {
        self.cells().find_map(|(handle, cell)| {
            if cell.worldspace().is_some() {
                return None;
            }

            cell_matches_name(
                cell.data().named.editor_id.as_deref(),
                cell.data().named.name.as_deref(),
                name,
            )
            .then_some(handle)
        })
    }

    /// Returns the first loaded worldspace in form insertion order.
    #[must_use]
    pub fn first_worldspace(&self) -> Option<FormHandle> {
        self.forms()
            .find_map(|(handle, form)| (form.kind() == RecordKind::Worldspace).then_some(handle))
    }

    /// Returns the first loaded cell in a worldspace in insertion order.
    #[must_use]
    pub fn first_worldspace_cell(&self, worldspace: FormHandle) -> Option<CellHandle> {
        self.cells()
            .find_map(|(handle, cell)| (cell.worldspace() == Some(worldspace)).then_some(handle))
    }

    /// Returns a worldspace form ID by case-insensitive editor ID or name.
    #[must_use]
    pub fn worldspace_form_by_name(&self, name: &str) -> Option<FormId> {
        let handle = self.worldspace_by_editor_id(name)?;

        self.form_data(handle).map(|form| form.id())
    }

    /// Returns whether two cells share a display name or editor ID.
    #[must_use]
    pub fn cells_share_name(&self, left: CellHandle, right: CellHandle) -> bool {
        let Some(left) = self.cell(left) else {
            return false;
        };
        let Some(right) = self.cell(right) else {
            return false;
        };
        let left = left.data().named.clone();
        let right = right.data().named.clone();

        names_overlap(&left, &right)
    }

    /// Returns whether a reference's cell has the target cell's name.
    #[must_use]
    pub fn reference_in_cell_named(&self, reference: CellHandle, cell: CellHandle) -> bool {
        self.cells_share_name(reference, cell)
    }

    /// Returns whether a loaded reference has the supplied base form.
    #[must_use]
    pub fn reference_base_is(&self, form: FormId, base: FormId) -> bool {
        self.reference_base(form) == Some(base)
    }

    /// Returns whether a placed reference exists for a FormID.
    #[must_use]
    pub fn has_reference(&self, form: FormId) -> bool {
        self.form(form)
            .and_then(|handle| self.reference_by_form(handle))
            .is_some()
    }

    /// Counts loaded references whose record header sets the persistent flag.
    #[must_use]
    pub fn persistent_reference_count(&self) -> usize {
        self.references()
            .filter(|(_, reference)| {
                self.form_data(reference.form())
                    .is_some_and(|form| form.flags() & 0x400 != 0)
            })
            .count()
    }

    /// Finds a placed reference by case-insensitive editor ID.
    #[must_use]
    pub fn reference_by_editor_id(&self, name: &str) -> Option<FormId> {
        self.references().find_map(|(_, reference)| {
            let matches = reference
                .data()
                .editor_id
                .as_deref()
                .is_some_and(|value| value.eq_ignore_ascii_case(name));

            if !matches {
                return None;
            }

            self.reference_by_form(reference.form())?;

            self.form_data(reference.form()).map(|form| form.id())
        })
    }

    /// Returns a reference record for a placed reference form.
    fn reference_record(&self, form: FormId) -> Option<&openfnv_data::Reference> {
        let handle = self.form(form)?;
        let reference = self.reference_by_form(handle)?;

        self.reference(reference)
            .map(crate::reference::Reference::data)
    }

    /// Returns a reference's linked reference form when present.
    #[must_use]
    pub fn reference_linked_ref(&self, form: FormId) -> Option<FormId> {
        self.reference_record(form)?.linked_ref
    }

    /// Returns a reference's enable-state parent form when present.
    #[must_use]
    pub fn reference_parent_ref(&self, form: FormId) -> Option<FormId> {
        self.reference_record(form)?
            .enable_parent
            .map(|parent| parent.parent)
    }

    /// Returns whether a form is loaded with the water record kind.
    #[must_use]
    pub fn has_water_type(&self, form: FormId) -> bool {
        self.form(form)
            .and_then(|handle| self.form_data(handle))
            .is_some_and(|form| form.kind() == RecordKind::Water)
    }

    /// Returns whether a reference record marks itself open by default.
    #[must_use]
    pub fn reference_open_by_default(&self, form: FormId) -> Option<bool> {
        let handle = self.form(form)?;
        let reference = self.reference_by_form(handle)?;

        Some(self.reference(reference)?.data().open_by_default)
    }

    /// Returns a reference record's initial lock data.
    #[must_use]
    pub fn reference_lock_data(&self, form: FormId) -> Option<openfnv_data::LockData> {
        let handle = self.form(form)?;
        let reference = self.reference_by_form(handle)?;

        self.reference(reference)?.data().lock
    }

    /// Returns a reference's decoded `XPRM` collision primitive, when present.
    #[must_use]
    pub fn reference_primitive(&self, form: FormId) -> Option<ReferencePrimitive> {
        self.reference_record(form)?.primitive
    }

    /// Returns the `OBND` bounds of a reference's base record.
    #[must_use]
    pub fn reference_base_bounds(&self, form: FormId) -> Option<ObjectBounds> {
        let handle = self.form(form)?;
        let reference = self.reference_by_form(handle)?;
        let base = self.reference(reference)?.base();

        self.static_data(base)
            .and_then(|data| data.bounds)
            .or_else(|| self.furniture_data(base).and_then(|data| data.bounds))
    }
}

/// Returns whether one cell's names match another's, ignoring ASCII case.
fn names_overlap(left: &openfnv_data::Named, right: &openfnv_data::Named) -> bool {
    let others = [right.editor_id.as_deref(), right.name.as_deref()];

    [left.editor_id.as_deref(), left.name.as_deref()]
        .into_iter()
        .flatten()
        .any(|name| {
            others
                .iter()
                .flatten()
                .any(|other| name.eq_ignore_ascii_case(other))
        })
}

/// Returns whether a cell name matches either the editor ID or display name.
fn cell_matches_name(editor_id: Option<&str>, name: Option<&str>, query: &str) -> bool {
    form_name_matches(editor_id, name, query)
}

impl World {
    /// Resolves a FormID, reference name, cell name or named record query.
    #[must_use]
    pub fn form_by_query(&self, query: &str) -> Option<FormId> {
        if let Some(id) = parse_form_query(query)
            && self.form(id).is_some()
        {
            return Some(id);
        }

        if let Some(id) = self.reference_by_editor_id(query) {
            return Some(id);
        }

        if let Some(handle) = self.cell_by_editor_id(query)
            && let Some(cell) = self.cell(handle)
            && let Some(form) = self.form_data(cell.form())
        {
            return Some(form.id());
        }

        self.forms().find_map(|(handle, form)| {
            if !self.form_query_matches(handle, form.kind(), query) {
                return None;
            }

            self.form_data(handle).map(|form| form.id())
        })
    }

    /// Resolves a weather form by FormID or editor ID.
    #[must_use]
    pub fn weather_form_by_query(&self, query: &str) -> Option<FormId> {
        if let Some(id) = parse_form_query(query)
            && self
                .form(id)
                .and_then(|handle| self.weather_data(handle))
                .is_some()
        {
            return Some(id);
        }

        self.weather_by_editor_id(query)
    }

    /// Tests one loaded form's naming fields against a console query.
    fn form_query_matches(&self, handle: FormHandle, kind: RecordKind, query: &str) -> bool {
        let Some(id) = self.form_data(handle).map(|form| form.id()) else {
            return false;
        };

        match kind {
            RecordKind::ActorBase => self.actor_base_by_form(id).is_some_and(|actor| {
                form_name_matches(actor.editor_id.as_deref(), actor.name.as_deref(), query)
            }),
            RecordKind::Faction => self.faction_by_form(id).is_some_and(|faction| {
                form_name_matches(faction.editor_id.as_deref(), faction.name.as_deref(), query)
            }),
            RecordKind::Race => self.race_by_form(id).is_some_and(|race| {
                form_name_matches(race.editor_id.as_deref(), race.name.as_deref(), query)
            }),
            RecordKind::Hair => self.hair_by_form(id).is_some_and(|hair| {
                form_name_matches(hair.editor_id.as_deref(), hair.name.as_deref(), query)
            }),
            RecordKind::Eyes => self.eyes_by_form(id).is_some_and(|eyes| {
                form_name_matches(eyes.editor_id.as_deref(), eyes.name.as_deref(), query)
            }),
            RecordKind::Class => self.class_by_form(id).is_some_and(|class| {
                form_name_matches(class.editor_id.as_deref(), class.name.as_deref(), query)
            }),
            RecordKind::Perk => self.perk_by_form(id).is_some_and(|perk| {
                form_name_matches(perk.editor_id.as_deref(), perk.name.as_deref(), query)
            }),
            RecordKind::VoiceType => self
                .voice_type_by_form(id)
                .is_some_and(|voice| form_name_matches(voice.editor_id.as_deref(), None, query)),
            RecordKind::Item => self.item_by_form(id).is_some_and(|item| {
                form_name_matches(item.editor_id.as_deref(), item.name.as_deref(), query)
            }),
            RecordKind::Weather => self.weather_data(handle).is_some_and(|weather| {
                form_name_matches(weather.editor_id.as_deref(), None, query)
            }),
            RecordKind::Worldspace => self.worldspace_data(handle).is_some_and(|worldspace| {
                form_name_matches(
                    worldspace.named.editor_id.as_deref(),
                    worldspace.named.name.as_deref(),
                    query,
                )
            }),
            RecordKind::Global => self
                .global_data(handle)
                .is_some_and(|global| form_name_matches(global.editor_id.as_deref(), None, query)),
            _ => false,
        }
    }
}

/// Parses an optional-`0x` hexadecimal form query.
fn parse_form_query(query: &str) -> Option<FormId> {
    let digits = query
        .strip_prefix("0x")
        .or_else(|| query.strip_prefix("0X"))
        .unwrap_or(query);

    if digits.is_empty()
        || !digits
            .chars()
            .all(|character| character.is_ascii_hexdigit())
    {
        return None;
    }

    u32::from_str_radix(digits, 16).ok().map(FormId::from_raw)
}

/// Returns whether one record's editor or display name matches a query.
fn form_name_matches(editor_id: Option<&str>, name: Option<&str>, query: &str) -> bool {
    [editor_id, name]
        .into_iter()
        .flatten()
        .any(|value| value.eq_ignore_ascii_case(query))
}
