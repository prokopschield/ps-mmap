use crate::{MemoryMapping, MemoryMappingError, MemoryMappingReadGuard};

impl MemoryMapping {
    /// Acquires a shared lock on the whole mapping.
    ///
    /// # Errors
    ///
    /// Returns [`MemoryMappingError::Locked`] if the mapping is locked exclusively, which a
    /// writable mapping is while a write guard is held, and while halves split from it, or
    /// anything derived from them, are alive. A read-only mapping is never locked exclusively, not
    /// even by its halves.
    pub fn read(&self) -> Result<MemoryMappingReadGuard, MemoryMappingError> {
        let guard = self
            .inner
            .owner
            .try_read_arc()
            .ok_or(MemoryMappingError::Locked)?;

        Ok(MemoryMappingReadGuard::new(guard, self.inner.region))
    }
}
