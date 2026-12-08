use crate::mesh::{Mesh, MeshError, VertexKey};
use core_math::{vec2, Vec2};
use std::collections::HashMap;

/// Mari/VFX standard UDIM tile identifier (`1001 + u + 10 * v`, `u in 0..10`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UdimTileId(u32);

impl UdimTileId {
    /// Creates a `UdimTileId` from a raw tile number (must be `>= 1001`).
    #[must_use = "handle or propagate the validation result"]
    pub fn new(raw: u32) -> Result<Self, MeshError> {
        if raw < 1001 {
            return Err(MeshError::InvariantFailed(format!(
                "UDIM tile id must be >= 1001, got {raw}"
            )));
        }
        Ok(Self(raw))
    }

    /// Creates a `UdimTileId` from 0-based `(u_tile, v_tile)` coordinates (`u_tile < 10`).
    #[must_use = "handle or propagate the validation result"]
    pub fn from_grid(u_tile: u32, v_tile: u32) -> Result<Self, MeshError> {
        if u_tile >= 10 {
            return Err(MeshError::InvariantFailed(format!(
                "UDIM u_tile must be < 10, got {u_tile}"
            )));
        }
        let raw = 1001 + u_tile + 10 * v_tile;
        Ok(Self(raw))
    }

    /// Returns the raw UDIM tile number (e.g., `1001`).
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.0
    }

    /// Returns 0-based `(u_tile, v_tile)` grid coordinates.
    #[must_use]
    pub const fn grid_coords(self) -> (u32, u32) {
        let offset = self.0 - 1001;
        (offset % 10, offset / 10)
    }

    /// Returns the UV origin offset `(u_tile as f32, v_tile as f32)`.
    #[must_use]
    pub fn uv_origin(self) -> Vec2 {
        let (u, v) = self.grid_coords();
        vec2(u as f32, v as f32)
    }
}

/// Configuration for multi-tile UDIM UV packing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UdimPackConfig {
    pub max_tiles_u: u32,
    pub max_tiles_v: u32,
    pub margin: f32,
}

impl Default for UdimPackConfig {
    fn default() -> Self {
        Self {
            max_tiles_u: 10,
            max_tiles_v: 4,
            margin: 0.01,
        }
    }
}

/// Placement result for a single UV chart inside a UDIM tile.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UdimChartAssignment {
    pub chart_index: usize,
    pub tile: UdimTileId,
    pub uv_offset: Vec2,
    pub scale: f32,
}

/// Summary report returned after multi-tile UDIM packing.
#[derive(Debug, Clone, PartialEq)]
pub struct UdimPackReport {
    pub assignments: Vec<UdimChartAssignment>,
    pub used_tiles: Vec<UdimTileId>,
}

struct ChartBounds {
    chart_index: usize,
    min: Vec2,
    size: Vec2,
}

impl Mesh {
    /// Partitions existing UV charts by seams/connectivity and packs them across
    /// multi-tile UDIM layout (`1001`, `1002`, ...).
    #[must_use = "handle or propagate the UDIM packing result"]
    pub fn pack_existing_uvs_udim(
        &mut self,
        config: UdimPackConfig,
    ) -> Result<UdimPackReport, MeshError> {
        let charts = self.partition_uv_charts();
        let mut charts_uvs = Vec::with_capacity(charts.len());
        for chart in &charts {
            let mut chart_map = HashMap::new();
            for &fk in chart {
                for vk in self.face_vertices(fk) {
                    chart_map.insert(vk, self.vertices[vk].uv);
                }
            }
            if !chart_map.is_empty() {
                charts_uvs.push(chart_map);
            }
        }
        self.pack_uv_islands_udim(&charts_uvs, config)
    }

    /// Packs multiple UV charts across a multi-tile UDIM layout (`1001`, `1002`, ...)
    /// and writes the resulting UVs onto `self.vertices`.
    #[must_use = "handle or propagate the UDIM packing result"]
    pub fn pack_uv_islands_udim(
        &mut self,
        charts_uvs: &[HashMap<VertexKey, Vec2>],
        config: UdimPackConfig,
    ) -> Result<UdimPackReport, MeshError> {
        validate_udim_config(config)?;
        if charts_uvs.is_empty() {
            return Ok(UdimPackReport {
                assignments: Vec::new(),
                used_tiles: Vec::new(),
            });
        }

        let mut charts = collect_chart_bounds(charts_uvs);
        if charts.is_empty() {
            return Ok(UdimPackReport {
                assignments: Vec::new(),
                used_tiles: Vec::new(),
            });
        }

        charts.sort_by(|a, b| {
            b.size
                .y
                .partial_cmp(&a.size.y)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        let usable = (1.0 - 2.0 * config.margin).max(0.05);
        let padding = config.margin;
        let max_tiles = (config.max_tiles_u * config.max_tiles_v) as usize;

        let mut tile_idx: usize = 0;
        let mut cur_x = config.margin;
        let mut cur_y = config.margin;
        let mut row_h = 0.0_f32;
        let mut assignments = Vec::with_capacity(charts.len());
        let mut used_tiles = Vec::new();

        for chart in &charts {
            let max_dim = chart.size.x.max(chart.size.y).max(1e-4);
            let scale = if max_dim > usable {
                usable / max_dim
            } else {
                1.0
            };
            let w = chart.size.x * scale;
            let h = chart.size.y * scale;

            if cur_x + w > 1.0 - config.margin {
                cur_x = config.margin;
                cur_y += row_h + padding;
                row_h = 0.0;
            }
            if cur_y + h > 1.0 - config.margin {
                tile_idx += 1;
                if tile_idx >= max_tiles {
                    return Err(MeshError::InvariantFailed(format!(
                        "Charts exceed configured UDIM budget of {max_tiles} tiles"
                    )));
                }
                cur_x = config.margin;
                cur_y = config.margin;
                row_h = 0.0;
            }

            let u_tile = (tile_idx as u32) % config.max_tiles_u;
            let v_tile = (tile_idx as u32) / config.max_tiles_u;
            let tile = UdimTileId::from_grid(u_tile, v_tile)?;
            if used_tiles.last().copied() != Some(tile) {
                used_tiles.push(tile);
            }

            let tile_origin = tile.uv_origin();
            let local_origin = vec2(cur_x, cur_y);
            let uv_offset = tile_origin + local_origin;

            for (&vk, &raw_uv) in &charts_uvs[chart.chart_index] {
                if let Some(vertex) = self.vertices.get_mut(vk) {
                    vertex.uv = uv_offset + (raw_uv - chart.min) * scale;
                }
            }

            assignments.push(UdimChartAssignment {
                chart_index: chart.chart_index,
                tile,
                uv_offset,
                scale,
            });

            cur_x += w + padding;
            row_h = row_h.max(h);
        }

        Ok(UdimPackReport {
            assignments,
            used_tiles,
        })
    }
}

fn validate_udim_config(config: UdimPackConfig) -> Result<(), MeshError> {
    if config.max_tiles_u == 0 || config.max_tiles_u > 10 {
        return Err(MeshError::InvariantFailed(format!(
            "max_tiles_u must be in 1..=10, got {}",
            config.max_tiles_u
        )));
    }
    if config.max_tiles_v == 0 {
        return Err(MeshError::InvariantFailed(
            "max_tiles_v must be >= 1".to_string(),
        ));
    }
    if !config.margin.is_finite() || !(0.0..=0.25).contains(&config.margin) {
        return Err(MeshError::InvariantFailed(format!(
            "UDIM margin must be finite and in [0.0, 0.25], got {}",
            config.margin
        )));
    }
    Ok(())
}

fn collect_chart_bounds(charts_uvs: &[HashMap<VertexKey, Vec2>]) -> Vec<ChartBounds> {
    let mut charts = Vec::with_capacity(charts_uvs.len());
    for (idx, chart) in charts_uvs.iter().enumerate() {
        if chart.is_empty() {
            continue;
        }
        let mut min = Vec2::splat(f32::INFINITY);
        let mut max = Vec2::splat(f32::NEG_INFINITY);
        for &uv in chart.values() {
            min = min.min(uv);
            max = max.max(uv);
        }
        let size = max - min;
        charts.push(ChartBounds {
            chart_index: idx,
            min,
            size: vec2(size.x.max(0.01), size.y.max(0.01)),
        });
    }
    charts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_udim_tile_id_when_valid_grid_should_roundtrip() {
        let tile = UdimTileId::from_grid(2, 1).expect("valid UDIM grid");
        assert_eq!(tile.raw(), 1013);
        assert_eq!(tile.grid_coords(), (2, 1));
        assert_eq!(tile.uv_origin(), vec2(2.0, 1.0));
    }

    #[test]
    fn test_pack_uv_islands_udim_when_charts_overflow_tile_should_spill_to_1002() {
        let mut mesh = Primitives::create_cube(1.0);
        let keys: Vec<VertexKey> = mesh.vertices.keys().collect();
        let mut chart_a = HashMap::new();
        let mut chart_b = HashMap::new();
        for (i, &vk) in keys.iter().enumerate() {
            if i < 4 {
                chart_a.insert(vk, vec2((i % 2) as f32 * 0.8, (i / 2) as f32 * 0.8));
            } else {
                chart_b.insert(vk, vec2(((i - 4) % 2) as f32 * 0.8, ((i - 4) / 2) as f32 * 0.8));
            }
        }

        let report = mesh
            .pack_uv_islands_udim(
                &[chart_a, chart_b],
                UdimPackConfig {
                    max_tiles_u: 4,
                    max_tiles_v: 1,
                    margin: 0.05,
                },
            )
            .expect("UDIM pack should succeed");

        assert_eq!(report.assignments.len(), 2);
        assert_eq!(report.used_tiles.len(), 2);
        assert_eq!(report.used_tiles[0].raw(), 1001);
        assert_eq!(report.used_tiles[1].raw(), 1002);
    }
}
