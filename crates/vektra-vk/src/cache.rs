//! Retained GPU tile cache keyed by scale tier and tile coordinate.

use std::collections::HashMap;

use vektra_core::ScaleTier;

use crate::dirty::{DirtyTracker, Rect};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TileKey {
    pub tier: i32,
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Debug)]
pub struct Tile {
    pub key: TileKey,
    pub generation: u64,
    pub dirty: bool,
}

#[derive(Debug, Default)]
pub struct TileCache {
    tiles: HashMap<TileKey, Tile>,
    generation: u64,
    pub dirty: DirtyTracker,
}

impl TileCache {
    pub fn new() -> Self {
        Self {
            tiles: HashMap::new(),
            generation: 1,
            dirty: DirtyTracker::new(),
        }
    }

    /// Raster budget for one retained tile. Keys themselves live in tier units.
    pub fn tile_size_px() -> f32 {
        256.0
    }

    /// One tile spans this many mantissa units on `tier`.
    ///
    /// `WorldPoint` mantissas sit near unit magnitude, so a 256-pixel tile is
    /// **not** 256 world units. Callers pass tier-relative `world_x` / `world_y`.
    pub fn tile_size_tier_units() -> f64 {
        1.0
    }

    pub fn key_for(tier: ScaleTier, world_x: f64, world_y: f64) -> TileKey {
        let size = Self::tile_size_tier_units();
        TileKey {
            tier: tier.0,
            x: (world_x / size).floor() as i32,
            y: (world_y / size).floor() as i32,
        }
    }

    pub fn ensure(&mut self, key: TileKey) -> &Tile {
        self.tiles.entry(key).or_insert(Tile {
            key,
            generation: self.generation,
            dirty: true,
        })
    }

    pub fn invalidate_rect(&mut self, rect: Rect) {
        self.dirty.invalidate(rect);
        self.generation = self.generation.saturating_add(1);
        for tile in self.tiles.values_mut() {
            tile.dirty = true;
            tile.generation = self.generation;
        }
    }

    pub fn mark_clean(&mut self, key: TileKey) {
        if let Some(tile) = self.tiles.get_mut(&key) {
            tile.dirty = false;
        }
    }

    pub fn dirty_tiles(&self) -> impl Iterator<Item = &Tile> {
        self.tiles.values().filter(|t| t.dirty)
    }
}
