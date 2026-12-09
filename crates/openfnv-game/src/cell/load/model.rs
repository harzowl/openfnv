//! Static model selection, conversion, and collision.

use std::collections::BTreeSet;

use bevy::prelude::*;
use openfnv_engine::{ColliderHandle, spawn_converted_nif};
use openfnv_formats::FormId;
use openfnv_formats::asset::{AssetPath, AssetSource};
use openfnv_formats::esm::{RecordInfo, Reference};
use openfnv_formats::nif::NifFile;
use tracing::warn;

use super::super::query;
use super::super::static_models::{PlacedModel, reference_models};
use super::{AssetWorld, CellOutput, LoadSources};

/// Which references one spawn pass owns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ReferenceFilter {
    /// References unloaded with their cell.
    Temporary,

    /// References that outlive their cell.
    Persistent,
}

impl ReferenceFilter {
    /// Returns whether a reference belongs to this pass.
    fn accepts(self, reference: &Reference) -> bool {
        reference.flags.is_persistent() == (self == Self::Persistent)
    }
}

/// The cell records and ownership one spawn pass covers.
pub(super) struct ReferencePass<'a> {
    /// Plugin data for the cell.
    pub(super) sources: &'a LoadSources<'a>,

    /// The cell's records.
    pub(super) records: &'a [RecordInfo],

    /// Which references the pass spawns.
    pub(super) filter: ReferenceFilter,

    /// Parent for the spawned roots.
    pub(super) parent: Entity,
}

/// Counts produced by one cell load.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct CellCounts {
    /// Visible static references selected from the cell.
    pub(super) static_references: usize,

    /// Rapier colliders added for static models.
    pub(super) colliders: usize,
}

/// Converts and spawns every static model selected from the cell references.
pub(super) fn spawn_references(
    commands: &mut Commands,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    colliders: &mut Vec<ColliderHandle>,
    persistent_seen: &mut BTreeSet<FormId>,
    pass: ReferencePass<'_>,
) -> CellCounts {
    let mut counts = CellCounts::default();
    let references = query::collect_references(pass.sources.plugin, pass.records);

    for reference in references {
        if !pass.filter.accepts(&reference) {
            continue;
        }
        if pass.filter == ReferenceFilter::Persistent
            && persistent_seen.contains(&reference.form_id)
        {
            continue;
        }

        let models = reference_models(pass.sources.order, pass.sources.plugin, &reference);
        if models.is_empty() {
            continue;
        }

        if pass.filter == ReferenceFilter::Persistent {
            persistent_seen.insert(reference.form_id);
        }
        counts.static_references += 1;
        for model in &models {
            counts.colliders += spawn_model(
                commands,
                pass.sources.source,
                output,
                assets,
                model,
                pass.parent,
                colliders,
            )
            .unwrap_or(0);
        }
    }

    counts
}

/// Loads one NIF, converts its render tree, and adds its collision bodies.
#[tracing::instrument(level = "debug", skip_all, fields(model = %model.path))]
fn spawn_model(
    commands: &mut Commands,
    source: &AssetSource,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    model: &PlacedModel,
    parent: Entity,
    colliders: &mut Vec<ColliderHandle>,
) -> Option<usize> {
    let (path, nif) = open_model(source, model)?;
    let converted = tracing::debug_span!("convert_nif", model = %path).in_scope(|| {
        output.conversion.convert_nif(
            &path,
            nif.scene(),
            source,
            &mut assets.meshes,
            &mut assets.materials,
            &mut assets.images,
        )
    });
    let roots = spawn_converted_nif(commands, &converted, model.transform);
    for root in roots {
        commands.entity(root).insert(ChildOf(parent));
    }

    let collision =
        tracing::debug_span!("nif_collision", model = %path).in_scope(|| nif.collision());

    match collision {
        Ok(collision) => {
            let handles = output
                .physics
                .add_nif_collision(&collision, model.transform);
            let count = handles.len();
            colliders.extend(handles);

            Some(count)
        }
        Err(error) => {
            warn!(model = %path, %error, "static collision could not be parsed");

            Some(0)
        }
    }
}

/// Reads and parses one placed model.
#[tracing::instrument(level = "debug", skip_all, fields(model = %model.path))]
fn open_model(source: &AssetSource, model: &PlacedModel) -> Option<(AssetPath, NifFile)> {
    let path = match AssetPath::model(&model.path) {
        Ok(path) => path,
        Err(error) => {
            warn!(model = model.path.as_str(), %error, "static model path is invalid");

            return None;
        }
    };
    let bytes = match source.open(&path) {
        Ok(Some(bytes)) => bytes,
        Ok(None) => {
            warn!(model = %path, "static model is missing");

            return None;
        }
        Err(error) => {
            warn!(model = %path, %error, "static model could not be read");

            return None;
        }
    };
    let nif = match NifFile::parse(bytes.to_vec()) {
        Ok(nif) => nif,
        Err(error) => {
            warn!(model = %path, %error, "static model could not be parsed");

            return None;
        }
    };

    Some((path, nif))
}

#[cfg(test)]
mod tests {
    use openfnv_formats::esm::RecordFlags;

    use super::*;

    /// Builds a reference with the given flags.
    fn reference(flags: u32) -> Reference {
        Reference {
            form_id: FormId::from_parts(0, 1),
            flags: RecordFlags::from_raw(flags),
            base: None,
            placement: None,
            scale: None,
            enable_parent: None,
        }
    }

    #[test]
    fn reference_filters_split_persistent_flags() {
        let temporary = reference(0);
        let persistent = reference(RecordFlags::PERSISTENT);

        assert!(ReferenceFilter::Temporary.accepts(&temporary));
        assert!(!ReferenceFilter::Temporary.accepts(&persistent));
        assert!(ReferenceFilter::Persistent.accepts(&persistent));
        assert!(!ReferenceFilter::Persistent.accepts(&temporary));
    }
}
