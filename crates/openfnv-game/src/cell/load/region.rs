//! Region containment, weights and weather overrides.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use openfnv_engine::{CellOverlay, SkyWeather};
use openfnv_formats::FormId;
use openfnv_formats::esm::{
    ClimateWeather, LoadOrder, Plugin as EsmPlugin, Record, Region, RegionData, RegionPayload,
    RegionPoint, Worldspace,
};

use super::super::PluginLoadOrder;
use super::super::target::CellSpace;
use super::state::CellRingState;
use super::weather;
use crate::Player;

/// How often the player's region is sampled, in seconds.
const SAMPLE_SECONDS: f32 = 0.2;

/// Regions for the active worldspace.
#[derive(Resource, Default)]
pub struct RegionCatalog {
    /// The weather selected by the worldspace climate without a region.
    base_weather: Option<FormId>,

    /// Every region in the worldspace.
    regions: Vec<Region>,
}

impl RegionCatalog {
    /// Builds the catalog for one worldspace.
    pub(super) fn build(
        order: &LoadOrder,
        plugin: &EsmPlugin,
        worldspace: Option<&Worldspace>,
    ) -> Self {
        let Some(worldspace) = worldspace else {
            return Self::default();
        };

        let mut regions = Vec::new();

        for info in plugin.records() {
            if info.signature != openfnv_formats::esm::Signature::REGN {
                continue;
            }

            let Ok(Some(Record::Region { region })) = plugin.record(info.form_id) else {
                continue;
            };

            if region.worldspace == Some(worldspace.form_id) {
                regions.push(region);
            }
        }

        Self {
            base_weather: weather::worldspace_weather(order, plugin, worldspace),
            regions,
        }
    }

    /// Returns the highest-weight region containing a point.
    #[must_use]
    pub fn sample(&self, point: RegionPoint) -> Option<(&Region, f32)> {
        let mut best: Option<(&Region, f32)> = None;

        for region in &self.regions {
            let weight = region.weight(point);

            if weight <= 0.0 {
                continue;
            }

            if best.is_none_or(|(_, best_weight)| weight > best_weight) {
                best = Some((region, weight));
            }
        }

        best
    }

    /// Returns the weather override that wins at a point.
    #[must_use]
    pub fn weather_at(&self, point: RegionPoint) -> Option<(&Region, &[ClimateWeather], f32)> {
        let mut best: Option<(&Region, &RegionData, f32)> = None;

        for region in &self.regions {
            let weight = region.weight(point);

            if weight <= 0.0 {
                continue;
            }

            for entry in &region.data {
                let RegionPayload::Weather { entries } = &entry.payload else {
                    continue;
                };

                if entries.is_empty() {
                    continue;
                }

                let better = match best {
                    None => true,
                    Some((_, current, current_weight)) => {
                        (entry.overrides, entry.priority) > (current.overrides, current.priority)
                            || ((entry.overrides, entry.priority)
                                == (current.overrides, current.priority)
                                && weight > current_weight)
                    }
                };

                if better {
                    best = Some((region, entry, weight));
                }
            }
        }

        best.and_then(|(region, entry, weight)| match &entry.payload {
            RegionPayload::Weather { entries } => Some((region, entries.as_slice(), weight)),
            _ => None,
        })
    }
}

/// The player's current region and the weather it applied.
#[derive(Resource)]
pub struct RegionState {
    /// The active region label, or `None` outside every region.
    label: Option<String>,

    /// The weather currently applied for the active region.
    applied_weather: Option<FormId>,

    /// Whether the base worldspace weather is currently applied.
    base_applied: bool,

    /// Sample timer.
    timer: Timer,
}

impl Default for RegionState {
    fn default() -> Self {
        Self {
            label: None,
            applied_weather: None,
            base_applied: true,
            timer: Timer::from_seconds(SAMPLE_SECONDS, TimerMode::Repeating),
        }
    }
}

/// Region resources shared by the sampler.
#[derive(SystemParam)]
pub(super) struct RegionRuntime<'w> {
    /// Frame time.
    time: Res<'w, Time>,

    /// The validated load order.
    order: Option<Res<'w, PluginLoadOrder>>,

    /// Regions for the active worldspace.
    catalog: Res<'w, RegionCatalog>,

    /// Active region state.
    state: ResMut<'w, RegionState>,

    /// Render sky.
    sky: ResMut<'w, SkyWeather>,

    /// Debug overlay.
    overlay: Option<ResMut<'w, CellOverlay>>,

    /// Loaded cell space.
    ring: Option<Res<'w, CellRingState>>,
}

/// Samples the player's region and applies its weather override.
pub(super) fn update(mut runtime: RegionRuntime, players: Query<&Player>) {
    runtime.state.timer.tick(runtime.time.delta());

    if !runtime.state.timer.just_finished() {
        return;
    }

    if skip_interior(
        runtime.ring.as_deref(),
        &mut runtime.state,
        &mut runtime.overlay,
    ) {
        return;
    }

    let Ok(player) = players.single() else {
        return;
    };

    let point = RegionPoint {
        x: player.position.x,
        y: -player.position.z,
    };
    runtime.state.label = runtime
        .catalog
        .sample(point)
        .and_then(|(region, _)| region.editor_id.as_ref())
        .map(|editor_id| editor_id.as_str().to_string());

    if let Some(overlay) = runtime.overlay.as_mut() {
        overlay.region.clone_from(&runtime.state.label);
    }

    let Some(order) = runtime.order.as_deref() else {
        return;
    };
    let Some(plugin) = order.order.plugins().first() else {
        return;
    };

    request_weather(
        order.order.as_ref(),
        plugin,
        &runtime.catalog,
        &mut runtime.state,
        &mut runtime.sky,
        point,
    );
}

/// Clears region state when the player is in an interior cell.
fn skip_interior(
    ring: Option<&CellRingState>,
    state: &mut RegionState,
    overlay: &mut Option<ResMut<CellOverlay>>,
) -> bool {
    if !ring
        .and_then(|ring| ring.space)
        .is_some_and(CellSpace::is_interior)
    {
        return false;
    }

    state.label = None;
    state.applied_weather = None;
    state.base_applied = true;

    if let Some(overlay) = overlay.as_mut()
        && overlay.region.is_some()
    {
        overlay.region = None;
    }

    true
}

/// Requests the winning region weather, or restores the worldspace weather.
fn request_weather(
    order: &LoadOrder,
    plugin: &EsmPlugin,
    catalog: &RegionCatalog,
    state: &mut RegionState,
    sky: &mut SkyWeather,
    point: RegionPoint,
) {
    let region_weather = catalog
        .weather_at(point)
        .and_then(|(_, weathers, _)| weather::select_region(order, plugin, weathers));

    let Some(weather_id) = region_weather else {
        if state.base_applied {
            return;
        }

        if let Some(weather_id) = catalog.base_weather
            && weather::request_weather(order, plugin, weather_id, sky).is_some()
        {
            info!(weather = ?sky.label, "worldspace weather restored");
        }

        state.applied_weather = None;
        state.base_applied = true;

        return;
    };

    let unchanged = state.applied_weather == Some(weather_id) && !state.base_applied;

    if !unchanged && weather::request_weather(order, plugin, weather_id, sky).is_some() {
        state.applied_weather = Some(weather_id);
        state.base_applied = false;
        info!(
            region = ?state.label,
            weather = ?sky.label,
            "region weather applied"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openfnv_formats::esm::{RegionData, RegionDataType, RegionShape};

    fn region(name: &str, points: Vec<RegionPoint>) -> Region {
        Region {
            form_id: FormId::from_raw(0x10),
            editor_id: Some(openfnv_formats::esm::GameString::from_bytes(
                name.as_bytes(),
            )),
            worldspace: None,
            color: None,
            shapes: vec![RegionShape {
                edge_falloff: 0,
                points,
            }],
            data: Vec::new(),
        }
    }

    fn square() -> Vec<RegionPoint> {
        vec![
            RegionPoint { x: 0.0, y: 0.0 },
            RegionPoint { x: 100.0, y: 0.0 },
            RegionPoint { x: 100.0, y: 100.0 },
            RegionPoint { x: 0.0, y: 100.0 },
        ]
    }

    fn weather(priority: u8, overrides: bool, id: u32) -> RegionData {
        RegionData {
            kind: RegionDataType::Weather,
            overrides,
            priority,
            payload: RegionPayload::Weather {
                entries: vec![ClimateWeather {
                    weather: FormId::from_raw(id),
                    chance: 100,
                    global: None,
                }],
            },
        }
    }

    #[test]
    fn interior_clears_the_region_label() {
        let ring = CellRingState {
            space: Some(CellSpace::Interior),
            ..Default::default()
        };
        let mut state = RegionState {
            label: Some("StripImposterBlackMountain".to_string()),
            ..Default::default()
        };
        let mut overlay = None;

        assert!(skip_interior(Some(&ring), &mut state, &mut overlay));
        assert!(state.label.is_none());
    }

    #[test]
    fn exterior_keeps_the_region_label() {
        let ring = CellRingState {
            space: Some(CellSpace::Exterior {
                coord: crate::CellCoord::new(0, 0),
            }),
            ..Default::default()
        };
        let mut state = RegionState::default();
        let mut overlay = None;

        assert!(!skip_interior(Some(&ring), &mut state, &mut overlay));
    }

    #[test]
    fn highest_priority_weather_wins() {
        let mut low = region("Low", square());
        low.data.push(weather(20, false, 1));

        let mut high = region("High", square());
        high.data.push(weather(80, true, 2));

        let catalog = RegionCatalog {
            base_weather: None,
            regions: vec![low, high],
        };

        let (region, weathers, _) = catalog
            .weather_at(RegionPoint { x: 50.0, y: 50.0 })
            .expect("a region weather");

        assert_eq!(
            region.editor_id.as_ref().map(|id| id.as_str()),
            Some("High")
        );
        assert_eq!(weathers[0].weather, FormId::from_raw(2));
    }

    #[test]
    fn a_region_outside_the_point_is_ignored() {
        let inside = region("Inside", square());
        let mut outside = region(
            "Outside",
            vec![
                RegionPoint { x: 200.0, y: 0.0 },
                RegionPoint { x: 300.0, y: 0.0 },
                RegionPoint { x: 300.0, y: 100.0 },
                RegionPoint { x: 200.0, y: 100.0 },
            ],
        );
        outside.data.push(weather(100, true, 3));

        let catalog = RegionCatalog {
            base_weather: None,
            regions: vec![inside, outside],
        };

        let (region, _) = catalog
            .sample(RegionPoint { x: 50.0, y: 50.0 })
            .expect("a region");

        assert_eq!(
            region.editor_id.as_ref().map(|id| id.as_str()),
            Some("Inside")
        );
        assert!(
            catalog
                .weather_at(RegionPoint { x: 50.0, y: 50.0 })
                .is_none()
        );
    }
}
