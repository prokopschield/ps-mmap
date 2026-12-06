use std::sync::atomic::Ordering;

use crate::{MemoryMapping, MemoryMappingError, MemoryMappingWriteGuard};

impl MemoryMapping {
    /// Acquires an exclusive lock on the unfrozen suffix of the mapping.
    ///
    /// The guard covers the whole mapping unless a prefix was frozen by
    /// [`MemoryMapping::freeze_to`], in which case it starts at
    /// [`MemoryMappingWriteGuard::offset`].
    ///
    /// # Errors
    ///
    /// - [`MemoryMappingError::ReadOnly`] is returned if the mapping is read-only.
    /// - [`MemoryMappingError::Locked`] is returned if the mapping is locked, which it is while any
    ///   other guard is held, while halves split from it, or anything derived from them, are
    ///   alive, and briefly while [`MemoryMapping::freeze_to`] extends the frozen prefix.
    pub fn write(&self) -> Result<MemoryMappingWriteGuard, MemoryMappingError> {
        if self.inner.readonly {
            return Err(MemoryMappingError::ReadOnly);
        }

        let guard = self
            .inner
            .owner
            .try_write_arc()
            .ok_or(MemoryMappingError::Locked)?;

        // The frozen length only changes under the lock, which orders this load after every
        // freeze.
        let frozen = self.inner.frozen.load(Ordering::Relaxed);
        let (_, region) = self.inner.region.split_at(frozen);

        Ok(MemoryMappingWriteGuard::new(guard, region, frozen))
    }
}
