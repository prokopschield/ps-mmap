#![allow(clippy::significant_drop_tightening)]

use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

use crate::{
    MemoryMapping, MemoryMappingError, MemoryMappingInner, MemoryMappingOwner, MemoryMappingRegion,
};

impl MemoryMapping {
    /// Splits the mapping into one half covering `..offset` and one covering `offset..`.
    ///
    /// An `offset` past the end is clamped to the length, in which case the second part is empty.
    ///
    /// Splitting a writable mapping acquires its exclusive lock, which is held until both
    /// halves, and all clones, guards, halves, and views derived from them, are dropped. Each
    /// half gets its own lock, so the halves can be written concurrently. Each half inherits the
    /// part of the frozen prefix that it covers.
    ///
    /// # Errors
    ///
    /// Returns [`MemoryMappingError::Locked`] if a writable mapping is locked, which it is while
    /// a guard is held, while halves split from it, or anything derived from them, are alive, and
    /// briefly while [`MemoryMapping::freeze_to`] extends the frozen prefix.
    pub fn split_at(&self, offset: usize) -> Result<(Self, Self), MemoryMappingError> {
        let (first, second) = self.inner.region.split_at(offset);

        if self.inner.readonly {
            // A read-only mapping is never locked exclusively, so its halves share its lock,
            // whose payload keeps their bytes mapped. Each half is entirely frozen.
            let half = |region: MemoryMappingRegion| MemoryMappingInner {
                frozen: Arc::new(AtomicUsize::new(region.len())),
                owner: self.inner.owner.clone(),
                readonly: true,
                region,
            };

            return Ok((half(first).into(), half(second).into()));
        }

        let guard = self
            .inner
            .owner
            .try_write_arc()
            .ok_or(MemoryMappingError::Locked)?;

        // Both halves hold the lock, which is released once the last of them is dropped.
        let guard = Arc::new(guard);

        // The frozen length only changes under the lock, which orders this load after every
        // freeze.
        let frozen = self.inner.frozen.load(Ordering::Relaxed);

        // Views of the frozen prefix may be read at any time, so neither half may write it.
        let first_frozen = frozen.min(first.len());
        let second_frozen = frozen.saturating_sub(first.len());

        let first_owner = MemoryMappingOwner::Part(guard.clone());
        let second_owner = MemoryMappingOwner::Part(guard);

        Ok((
            MemoryMappingInner::new(first, false, first_owner, first_frozen).into(),
            MemoryMappingInner::new(second, false, second_owner, second_frozen).into(),
        ))
    }
}
