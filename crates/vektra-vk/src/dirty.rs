//! Dirty-rect tracker for retained tile invalidation.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn union(self, other: Self) -> Self {
        let min_x = self.x.min(other.x);
        let min_y = self.y.min(other.y);
        let max_x = (self.x + self.w).max(other.x + other.w);
        let max_y = (self.y + self.h).max(other.y + other.h);
        Self {
            x: min_x,
            y: min_y,
            w: (max_x - min_x).max(0.0),
            h: (max_y - min_y).max(0.0),
        }
    }

    pub fn is_empty(self) -> bool {
        self.w <= 0.0 || self.h <= 0.0
    }
}

#[derive(Clone, Debug, Default)]
pub struct DirtyTracker {
    dirty: Option<Rect>,
}

impl DirtyTracker {
    pub fn new() -> Self {
        Self { dirty: None }
    }

    pub fn invalidate(&mut self, rect: Rect) {
        if rect.is_empty() {
            return;
        }
        self.dirty = Some(match self.dirty {
            Some(cur) => cur.union(rect),
            None => rect,
        });
    }

    pub fn take(&mut self) -> Option<Rect> {
        self.dirty.take()
    }

    pub fn peek(&self) -> Option<Rect> {
        self.dirty
    }
}
