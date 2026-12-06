use std::sync::atomic::Ordering;

use crate::{MemoryMapping, MemoryMappingError, MemoryMappingView};

impl MemoryMapping {
    /// Permanently freezes `..offset` and returns a view of it.
    ///
    /// An `offset` past the end is clamped to the length. Frozen bytes are never written again
    /// while the mapping is alive, since write guards only cover the bytes after the frozen
    /// prefix. The frozen prefix never shrinks, so an `offset` within it returns a shorter view
    /// and freezes nothing. A read-only mapping is entirely frozen.
    ///
    /// Freezing a half of a split mapping does not freeze the mapping that was split, which may
    /// write those bytes again once it is unlocked, that is, once both halves and everything
    /// derived from them, including this view, are dropped.
    ///
    /// Freezing acquires a shared lock briefly, unless `..offset` is already frozen. Every write
    /// to the bytes of the view happens before the view is created, so reading a view requires no
    /// lock. Writes to other bytes are not necessarily ordered with the freeze. Read guards cover
    /// the whole mapping, so they coexist with views.
    ///
    /// # Errors
    ///
    /// Returns [`MemoryMappingError::Locked`] if `..offset` is not frozen yet and the mapping is
    /// locked exclusively, which it is while a write guard is held, and while halves split from
    /// it, or anything derived from them, are alive.
    pub fn freeze_to(&self, offset: usize) -> Result<MemoryMappingView, MemoryMappingError> {
        let (region, _) = self.inner.region.split_at(offset);

        // Synchronizes with the freeze that stored the frozen length, which happens after every
        // write below it.
        let is_frozen = || region.len() <= self.inner.frozen.load(Ordering::Acquire);

        if !is_frozen() {
            // A shared lock excludes write guards and split halves, which may still write below
            // `offset`, and synchronizes with the release of the last one.
            if let Some(guard) = self.inner.owner.try_read() {
                self.inner.frozen.fetch_max(region.len(), Ordering::Release);

                drop(guard);
            } else if !is_frozen() {
                // Another thread may have frozen `..offset` since the check above, in which case
                // the holder of the lock cannot write below `offset`, and the view is returned.
                return Err(MemoryMappingError::Locked);
            }
        }

        Ok(MemoryMappingView::new(self.inner.owner.clone(), region))
    }
}
