//! Region polygons and point weights from `REGN` records.

use crate::bytes;
use crate::climate::ClimateWeather;
use crate::error::{DataError, Result};
use crate::signature::{EDID, RDAT, RDWT, RPLD, RPLI, WNAM};
use openfnv_core::FormId;
use openfnv_formats_esm::Signature;

/// Region weather data type in an `RDAT` entry.
const WEATHER_DATA_TYPE: u32 = 3;

/// One point in a region polygon, in world X/Y.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RegionPoint {
    /// World X.
    pub x: f32,

    /// World Y.
    pub y: f32,
}

/// One polygon belonging to a region.
#[derive(Debug, Clone, PartialEq)]
pub struct RegionShape {
    /// Distance from the border over which the region weight tapers in.
    pub edge_falloff: u32,

    /// Polygon vertices in file order.
    pub points: Vec<RegionPoint>,
}

impl RegionShape {
    /// Returns whether a point lies inside the polygon.
    #[must_use]
    pub fn contains(&self, point: RegionPoint) -> bool {
        if self.points.len() < 3 {
            return false;
        }

        let mut inside = false;
        let mut previous = self.points.len() - 1;

        for current in 0..self.points.len() {
            let a = self.points[current];
            let b = self.points[previous];
            let crosses = (a.y > point.y) != (b.y > point.y)
                && point.x < (b.x - a.x) * (point.y - a.y) / (b.y - a.y) + a.x;

            if crosses {
                inside = !inside;
            }

            previous = current;
        }

        inside
    }

    /// Returns the region weight at a point, from zero at the border to one
    /// beyond the edge falloff distance.
    #[must_use]
    pub fn weight(&self, point: RegionPoint) -> f32 {
        if !self.contains(point) {
            return 0.0;
        }

        if self.edge_falloff == 0 {
            return 1.0;
        }

        let distance = self.distance_to_edge(point);
        let falloff = self.edge_falloff as f32;

        (distance / falloff).min(1.0)
    }

    /// Returns the shortest distance from a point to an edge.
    fn distance_to_edge(&self, point: RegionPoint) -> f32 {
        let mut shortest = f32::INFINITY;
        let mut previous = self.points.len() - 1;

        for current in 0..self.points.len() {
            let distance = segment_distance(point, self.points[previous], self.points[current]);

            if distance < shortest {
                shortest = distance;
            }

            previous = current;
        }

        shortest
    }
}

/// Returns the distance from a point to a line segment.
fn segment_distance(point: RegionPoint, a: RegionPoint, b: RegionPoint) -> f32 {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let length_squared = dx * dx + dy * dy;

    if length_squared <= f32::EPSILON {
        return (point.x - a.x).hypot(point.y - a.y);
    }

    let projection = ((point.x - a.x) * dx + (point.y - a.y) * dy) / length_squared;
    let clamped = projection.clamp(0.0, 1.0);
    let near_x = a.x + clamped * dx;
    let near_y = a.y + clamped * dy;

    (point.x - near_x).hypot(point.y - near_y)
}

/// A `REGN` record's polygons and parent worldspace.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Region {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Parent worldspace from `WNAM`.
    pub worldspace: Option<FormId>,

    /// Polygons in file order.
    pub shapes: Vec<RegionShape>,

    /// Weather chance list from a weather data entry.
    pub weathers: Vec<ClimateWeather>,

    /// Whether the weather data entry overrides non-override regions.
    pub weather_override: bool,

    /// Weather data priority from the entry header; higher wins.
    pub weather_priority: u8,
}

impl Region {
    /// Decodes a `REGN` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut region = Self::default();
        let mut shape: Option<RegionShape> = None;
        let mut weather_entry = false;

        for (signature, data) in fields {
            match signature {
                EDID => region.editor_id = Some(bytes::text(signature, data)?),
                WNAM => {
                    region.worldspace = Some(FormId::from_raw(bytes::u32_value(signature, data)?));
                }
                RDAT => {
                    if data.len() < 6 {
                        return Err(DataError::WrongSize {
                            signature,
                            size: data.len(),
                            expected: 8,
                        });
                    }

                    weather_entry = bytes::u32_value(signature, &data[..4])? == WEATHER_DATA_TYPE;

                    if weather_entry {
                        region.weather_override = data[4] != 0;
                        region.weather_priority = data[5];
                    }
                }
                RDWT => {
                    if weather_entry {
                        let entries = crate::climate::weather_entries(signature, data)?;

                        if !entries.is_empty() {
                            region.weathers = entries;
                        }
                    }
                }
                RPLI => {
                    push_shape(&mut region, shape.take());

                    shape = Some(RegionShape {
                        edge_falloff: bytes::u32_value(signature, data)?,
                        points: Vec::new(),
                    });
                }
                RPLD => {
                    if let Some(shape) = &mut shape {
                        for point in data.as_chunks::<8>().0 {
                            shape.points.push(RegionPoint {
                                x: f32::from_le_bytes([point[0], point[1], point[2], point[3]]),
                                y: f32::from_le_bytes([point[4], point[5], point[6], point[7]]),
                            });
                        }
                    }
                }
                _ => {}
            }
        }

        push_shape(&mut region, shape);

        Ok(region)
    }

    /// Returns whether any polygon contains the point.
    #[must_use]
    pub fn contains(&self, point: RegionPoint) -> bool {
        self.shapes.iter().any(|shape| shape.contains(point))
    }

    /// Returns the highest weight among all polygons at a point.
    #[must_use]
    pub fn weight(&self, point: RegionPoint) -> f32 {
        self.shapes
            .iter()
            .map(|shape| shape.weight(point))
            .fold(0.0, f32::max)
    }
}

/// Keeps one polygon when it has enough points.
fn push_shape(region: &mut Region, shape: Option<RegionShape>) {
    if let Some(shape) = shape
        && shape.points.len() >= 3
    {
        region.shapes.push(shape);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::list::weather_list;

    #[test]
    fn decodes_a_region_polygon() {
        let mut points = Vec::new();

        for (x, y) in [(0.0f32, 0.0f32), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)] {
            points.extend_from_slice(&x.to_le_bytes());
            points.extend_from_slice(&y.to_le_bytes());
        }

        let region = Region::decode([
            (Signature::new(*b"EDID"), b"TestRegion\0".as_slice()),
            (Signature::new(*b"WNAM"), 0x800u32.to_le_bytes().as_slice()),
            (Signature::new(*b"RPLI"), 4u32.to_le_bytes().as_slice()),
            (Signature::new(*b"RPLD"), points.as_slice()),
        ])
        .expect("region");

        assert_eq!(region.editor_id.as_deref(), Some("TestRegion"));
        assert_eq!(region.worldspace, Some(FormId::from_raw(0x800)));
        assert_eq!(region.shapes.len(), 1);
        assert_eq!(region.shapes[0].edge_falloff, 4);
        assert!((region.weight(RegionPoint { x: 5.0, y: 5.0 }) - 1.0).abs() < 1e-3);
        assert_eq!(region.weight(RegionPoint { x: 20.0, y: 5.0 }), 0.0);
    }

    #[test]
    fn decodes_region_weather_data() {
        let mut data_entry = 3u32.to_le_bytes().to_vec();
        data_entry.extend_from_slice(&[0, 100, 0, 0]);

        let mut weather = Vec::new();
        weather.extend_from_slice(&0x800u32.to_le_bytes());
        weather.extend_from_slice(&100u32.to_le_bytes());
        weather.extend_from_slice(&0x801u32.to_le_bytes());

        let region = Region::decode([
            (Signature::new(*b"EDID"), b"WeatherRegion\0".as_slice()),
            (Signature::new(*b"RDAT"), &data_entry),
            (Signature::new(*b"RDWT"), &weather),
        ])
        .expect("region");

        assert_eq!(
            region.weathers,
            [ClimateWeather {
                weather: FormId::from_raw(0x800),
                chance: 100,
                global: Some(FormId::from_raw(0x801)),
            }]
        );
        assert!(!region.weather_override);
        assert_eq!(region.weather_priority, 100);
    }

    #[test]
    fn region_weather_list_replaces_and_sorts() {
        let mut data_entry = 3u32.to_le_bytes().to_vec();
        data_entry.extend_from_slice(&[0, 100, 0, 0]);

        let first = weather_list(&[(0x810, 10), (0x811, 80)]);
        let second = weather_list(&[(0x812, 5)]);
        let decode = |lists: &[&[u8]]| {
            let mut fields = vec![(Signature::new(*b"RDAT"), data_entry.as_slice())];
            fields.extend(lists.iter().map(|list| (Signature::new(*b"RDWT"), *list)));

            let region = Region::decode(fields).expect("region");
            region
                .weathers
                .iter()
                .map(|entry| entry.weather.raw())
                .collect::<Vec<_>>()
        };

        assert_eq!(decode(&[first.as_slice(), &[], second.as_slice()]), [0x812]);
        assert_eq!(decode(&[first.as_slice()]), [0x811, 0x810]);
    }
}
