//! Virtualized LRU page table for 100+ UDIM tiles (`1001..1100`) streaming into GPU `D2Array` slots.

use std::collections::HashMap;

/// Maps arbitrary UDIM IDs (`1001..1100`) onto a bounded pool of resident GPU `D2Array` slots.
#[derive(Debug, Clone)]
pub struct VirtualUdimPageTable {
    tick: u64,
    tile_to_slot: HashMap<u32, usize>,
    slot_to_tile: Vec<Option<u32>>,
    slot_last_used: Vec<u64>,
}

impl VirtualUdimPageTable {
    /// Creates a virtual page table backed by `max_resident_slots` GPU array layers.
    #[must_use]
    pub fn new(max_resident_slots: usize) -> Self {
        let cap = max_resident_slots.clamp(1, 64);
        Self {
            tick: 0,
            tile_to_slot: HashMap::new(),
            slot_to_tile: vec![None; cap],
            slot_last_used: vec![0; cap],
        }
    }

    /// Touches `udim_id`, returning `(gpu_slot, newly_allocated, evicted_udim_id)`.
    pub fn touch_tile(&mut self, udim_id: u32) -> (usize, bool, Option<u32>) {
        self.tick += 1;
        if let Some(&slot) = self.tile_to_slot.get(&udim_id) {
            self.slot_last_used[slot] = self.tick;
            return (slot, false, None);
        }

        if let Some(free_slot) = self.slot_to_tile.iter().position(Option::is_none) {
            self.slot_to_tile[free_slot] = Some(udim_id);
            self.slot_last_used[free_slot] = self.tick;
            self.tile_to_slot.insert(udim_id, free_slot);
            return (free_slot, true, None);
        }

        let victim_slot = self
            .slot_last_used
            .iter()
            .enumerate()
            .min_by_key(|(_, &t)| t)
            .map_or(0, |(idx, _)| idx);
        let evicted = self.slot_to_tile[victim_slot].take();
        if let Some(old_id) = evicted {
            self.tile_to_slot.remove(&old_id);
        }
        self.slot_to_tile[victim_slot] = Some(udim_id);
        self.slot_last_used[victim_slot] = self.tick;
        self.tile_to_slot.insert(udim_id, victim_slot);
        (victim_slot, true, evicted)
    }

    /// Returns the resident GPU slot for `udim_id`, if currently paged in.
    #[must_use]
    pub fn slot_for_tile(&self, udim_id: u32) -> Option<usize> {
        self.tile_to_slot.get(&udim_id).copied()
    }

    /// Returns the number of currently resident UDIM tiles.
    #[must_use]
    pub fn resident_count(&self) -> usize {
        self.tile_to_slot.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_virtual_udim_lru_100_tiles_streaming() {
        let mut table = VirtualUdimPageTable::new(8);
        let mut evictions = 0usize;
        for id in 1001..=1100 {
            let (slot, allocated, evicted) = table.touch_tile(id);
            assert!(slot < 8);
            assert!(allocated);
            if evicted.is_some() {
                evictions += 1;
            }
        }
        assert_eq!(table.resident_count(), 8);
        assert_eq!(evictions, 92);
        assert!(table.slot_for_tile(1100).is_some());
    }
}
