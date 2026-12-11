//! Map markers and the 16x16 seen grid.

use std::collections::BTreeMap;

use bevy::prelude::*;
use openfnv_engine::{CellOverlay, to_bevy};
use openfnv_formats::FormId;
use openfnv_formats::esm::{GroupKind, GroupLabel, Record, Signature};
use openfnv_formats::nif::Vector3 as NifVector3;
use serde::{Deserialize, Serialize};

use crate::{CellCoord, CellTarget, Player, PluginLoadOrder};

/// Units between seen-grid samples.
const SEEN_SPACING: f32 = 256.0;

/// Radius in which an unseen sample is marked.
const SEEN_RADIUS: f32 = 1_024.0;

/// Default reveal radius for a map marker without `XRDS`.
pub(crate) const MAP_MARKER_REVEAL_RADIUS: f32 = 1_000.0;

/// Samples needed before a cell counts as fully seen.
const FULLY_SEEN_BITS: u16 = 248;

/// Samples per side.
const SEEN_SIDE: u32 = 16;

/// Samples in one cell.
const SEEN_BITS: u32 = SEEN_SIDE * SEEN_SIDE;

/// One cell's seen grid.
#[derive(Debug, Clone, Copy, Default)]
struct SeenCell {
    /// Bit words in row-major order.
    bits: [u32; 8],

    /// Number of set samples.
    count: u16,

    /// Whether the cell reached the fully-seen threshold.
    fully_seen: bool,
}

impl SeenCell {
    /// Marks samples around a game-space point.
    fn mark(&mut self, coord: CellCoord, x: f32, y: f32) {
        let origin = coord.origin();

        for index in 0..SEEN_BITS {
            let word = (index / 32) as usize;
            let bit = index % 32;

            if self.bits[word] & (1 << bit) != 0 {
                continue;
            }

            let sample_x = origin.x + (index % SEEN_SIDE) as f32 * SEEN_SPACING;
            let sample_y = origin.y + (index / SEEN_SIDE) as f32 * SEEN_SPACING;

            if (sample_x - x).hypot(sample_y - y) < SEEN_RADIUS {
                self.bits[word] |= 1 << bit;
                self.count += 1;
            }
        }

        self.fully_seen = self.count >= FULLY_SEEN_BITS;
    }
}

/// One cell's saved seen grid.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeenSnapshot {
    /// Bit words in row-major order.
    pub bits: [u32; 8],

    /// Number of set samples.
    pub count: u16,

    /// Whether the cell reached the fully-seen threshold.
    pub fully_seen: bool,
}

/// The seen grids and discovered markers carried by a save.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapSnapshot {
    /// Seen grids by exterior cell.
    pub seen: BTreeMap<CellCoord, SeenSnapshot>,

    /// Discovered markers by reference FormID.
    pub markers: BTreeMap<FormId, String>,
}

/// Discovered map markers and seen grids.
#[derive(Debug, Default, Resource)]
pub struct MapState {
    seen: BTreeMap<CellCoord, SeenCell>,
    markers: BTreeMap<FormId, String>,
}

impl MapState {
    /// Returns the seen and marker state carried by a save.
    #[must_use]
    pub fn snapshot(&self) -> MapSnapshot {
        MapSnapshot {
            seen: self
                .seen
                .iter()
                .map(|(coord, cell)| {
                    (
                        *coord,
                        SeenSnapshot {
                            bits: cell.bits,
                            count: cell.count,
                            fully_seen: cell.fully_seen,
                        },
                    )
                })
                .collect(),
            markers: self.markers.clone(),
        }
    }

    /// Replaces the seen and marker state from a save.
    pub fn restore(&mut self, snapshot: MapSnapshot) {
        self.seen = snapshot
            .seen
            .into_iter()
            .map(|(coord, cell)| {
                (
                    coord,
                    SeenCell {
                        bits: cell.bits,
                        count: cell.count,
                        fully_seen: cell.fully_seen,
                    },
                )
            })
            .collect();
        self.markers = snapshot.markers;
    }

    /// Returns the current cell's seen summary.
    fn seen_label(&self, coord: CellCoord) -> String {
        let Some(cell) = self.seen.get(&coord) else {
            return "0/256".to_string();
        };

        if cell.fully_seen {
            format!("{}/256 full", cell.count)
        } else {
            format!("{}/256", cell.count)
        }
    }

    /// Returns the discovered marker count.
    #[must_use]
    pub fn marker_count(&self) -> usize {
        self.markers.len()
    }
}

/// A reference that carries a map marker.
#[derive(Debug, Clone, Component)]
pub struct MapMarkerAnchor {
    /// The reference FormID.
    pub reference: FormId,

    /// The marker's display name.
    pub label: String,

    /// Reveal radius in game units.
    pub radius: f32,

    /// Whether the marker is authored visible.
    pub visible: bool,
}

/// Samples and syncs the map state.
#[derive(Resource)]
struct SeenTimer {
    timer: Timer,
}

impl Default for SeenTimer {
    fn default() -> Self {
        Self {
            timer: Timer::from_seconds(0.2, TimerMode::Repeating),
        }
    }
}

/// Registers seen sampling and marker discovery.
pub struct MapPlugin;

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MapState>()
            .init_resource::<SeenTimer>()
            .add_systems(Startup, spawn_markers)
            .add_systems(Update, (sample_seen, discover_markers, sync_overlay));
    }
}

/// Spawns discovery anchors for every map marker in the active worldspace.
fn spawn_markers(
    mut commands: Commands,
    order: Option<Res<PluginLoadOrder>>,
    target: Option<Res<CellTarget>>,
) {
    let (Some(order), Some(target)) = (order, target) else {
        return;
    };
    let Some(plugin) = order.order.plugins().first() else {
        return;
    };
    let Some(worldspace) = active_worldspace(plugin, &target.worldspace) else {
        return;
    };

    for info in plugin.records() {
        if info.signature != Signature::REFR || !belongs_to_worldspace(plugin, info, worldspace) {
            continue;
        }

        let Ok(Some(Record::Reference { reference })) = plugin.record(info.form_id) else {
            continue;
        };
        let (Some(marker), Some(placement)) = (reference.map_marker, reference.placement) else {
            continue;
        };

        let label = marker
            .name
            .as_ref()
            .map_or_else(|| "Marker".to_string(), |name| name.as_str().to_string());

        commands.spawn((
            MapMarkerAnchor {
                reference: reference.form_id,
                label,
                radius: reference.marker_radius.unwrap_or(MAP_MARKER_REVEAL_RADIUS),
                visible: marker.flags & 1 != 0,
            },
            Transform::from_translation(to_bevy(NifVector3::new(
                placement.position.x,
                placement.position.y,
                placement.position.z,
            ))),
        ));
    }
}

/// Returns the active worldspace FormID.
fn active_worldspace(plugin: &openfnv_formats::esm::Plugin, editor_id: &str) -> Option<FormId> {
    for info in plugin.records() {
        if info.signature != Signature::WRLD {
            continue;
        }

        if let Ok(Some(Record::Worldspace { worldspace })) = plugin.record(info.form_id)
            && worldspace.editor_id.as_deref() == Some(editor_id)
        {
            return Some(info.form_id);
        }
    }

    None
}

/// Returns whether a record sits under the active worldspace group.
fn belongs_to_worldspace(
    plugin: &openfnv_formats::esm::Plugin,
    info: &openfnv_formats::esm::RecordInfo,
    worldspace: FormId,
) -> bool {
    let mut group_index = info.group;

    while let Some(index) = group_index {
        let group = &plugin.groups()[index];

        if group.kind == GroupKind::WorldChildren
            && group.label
                == (GroupLabel::FormId {
                    form_id: worldspace,
                })
        {
            return true;
        }

        group_index = group.parent;
    }

    false
}

/// Marks the seen grid around the player.
fn sample_seen(
    time: Res<Time>,
    mut timer: ResMut<SeenTimer>,
    players: Query<&Player>,
    mut map: ResMut<MapState>,
) {
    timer.timer.tick(time.delta());

    if !timer.timer.just_finished() {
        return;
    }

    let Ok(player) = players.single() else {
        return;
    };

    let coord = CellCoord::from_world(player.position);
    let cell = map.seen.entry(coord).or_default();
    cell.mark(coord, player.position.x, -player.position.z);
}

/// Records markers as their cells load.
fn discover_markers(
    players: Query<&Player>,
    mut map: ResMut<MapState>,
    markers: Query<(&MapMarkerAnchor, &GlobalTransform)>,
) {
    let player = players.single().ok().map(|player| player.position);

    for (marker, transform) in &markers {
        if map.markers.contains_key(&marker.reference) {
            continue;
        }

        let nearby = player
            .is_some_and(|position| transform.translation().distance(position) <= marker.radius);

        if marker.visible || nearby {
            map.markers.insert(marker.reference, marker.label.clone());
        }
    }
}

/// Writes the seen and marker summary into the debug overlay.
fn sync_overlay(
    players: Query<&Player>,
    map: Res<MapState>,
    mut overlay: Option<ResMut<CellOverlay>>,
) {
    let Some(overlay) = overlay.as_mut() else {
        return;
    };

    let interior = overlay
        .label
        .as_deref()
        .is_some_and(|label| label.ends_with("(interior)"));

    if interior {
        overlay.seen = None;
    } else if let Ok(player) = players.single() {
        let coord = CellCoord::from_world(player.position);
        overlay.seen = Some(map.seen_label(coord));
    }

    overlay.markers = map.marker_count();
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::Arc;

    use bevy::app::App;
    use bevy::prelude::MinimalPlugins;
    use openfnv_formats::esm::{LoadOrder, Plugin};

    use super::*;
    use crate::{CellTarget, PluginLoadOrder};

    #[test]
    fn retail_worldspace_spawns_map_markers() {
        let Ok(root) = std::env::var("OPENFNV_GAME_DATA_DIR") else {
            return;
        };
        let Ok(bytes) = std::fs::read(PathBuf::from(root).join("FalloutNV.esm")) else {
            return;
        };
        let Ok(plugin) = Plugin::open("FalloutNV.esm", bytes) else {
            return;
        };
        let Ok(order) = LoadOrder::new(vec![plugin]) else {
            return;
        };
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(PluginLoadOrder {
                order: Arc::new(order),
            })
            .insert_resource(CellTarget::new("WastelandNV", "Goodsprings"))
            .add_plugins(MapPlugin);

        app.update();

        let count = app
            .world_mut()
            .query::<&MapMarkerAnchor>()
            .iter(app.world())
            .count();

        assert!(count > 0);
    }

    #[test]
    fn seen_marks_samples_around_the_player() {
        let coord = CellCoord::new(0, 0);
        let mut cell = SeenCell::default();
        let centre = coord.centre();

        cell.mark(coord, centre.x, centre.y);

        assert!(cell.count > 0);
        assert!(cell.count < SEEN_BITS as u16);
        assert!(!cell.fully_seen);
    }
}
