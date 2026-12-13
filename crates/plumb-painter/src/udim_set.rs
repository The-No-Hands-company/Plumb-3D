//! Mari-style UDIM multi-tile layer stack manager (`1001`, `1002`, ...).

use std::collections::BTreeMap;

use geo_kernel::uv::udim::UdimTileId;

use crate::layer_stack::LayerStack;

/// Stores independent [`LayerStack`] canvases keyed by [`UdimTileId`].
#[derive(Debug, Clone)]
pub struct UdimTileSet {
    pub active_tile: UdimTileId,
    pub tiles: BTreeMap<UdimTileId, LayerStack>,
}

impl UdimTileSet {
    /// Creates a tile set initialized with the primary `1001` tile.
    #[must_use]
    pub fn new(width: usize, height: usize) -> Self {
        let first = UdimTileId::new(1001).unwrap_or_else(|_| unreachable!());
        let mut tiles = BTreeMap::new();
        tiles.insert(first, LayerStack::new(width, height));
        Self {
            active_tile: first,
            tiles,
        }
    }

    /// Returns all registered UDIM tile identifiers in ascending order.
    #[must_use]
    pub fn tile_ids(&self) -> Vec<UdimTileId> {
        self.tiles.keys().copied().collect()
    }

    /// Adds the next sequential UDIM tile (`1002`, `1003`, ...) matching the active resolution.
    pub fn add_next_tile(&mut self) -> Option<UdimTileId> {
        let (w, h) = self
            .tiles
            .get(&self.active_tile)
            .map_or((1024, 1024), |s| (s.width, s.height));
        let last_raw = self.tiles.keys().next_back().map_or(1000, |t| t.raw());
        let next = UdimTileId::new(last_raw + 1).ok()?;
        self.tiles.insert(next, LayerStack::new(w, h));
        self.active_tile = next;
        Some(next)
    }

    /// Removes the active tile if more than one tile exists.
    pub fn remove_active_tile(&mut self) -> bool {
        if self.tiles.len() <= 1 {
            return false;
        }
        self.tiles.remove(&self.active_tile);
        if let Some(&first) = self.tiles.keys().next() {
            self.active_tile = first;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_udim_tile_set_when_adding_tiles_should_increment_from_1001() {
        let mut set = UdimTileSet::new(64, 64);
        assert_eq!(set.active_tile.raw(), 1001);
        let t2 = set.add_next_tile();
        assert_eq!(t2.map(UdimTileId::raw), Some(1002));
        assert_eq!(set.tile_ids().len(), 2);
        assert!(set.remove_active_tile());
        assert_eq!(set.tile_ids().len(), 1);
    }
}
