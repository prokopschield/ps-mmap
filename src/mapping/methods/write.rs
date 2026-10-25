use crate::{MemoryMapping, MemoryMappingAccess, MemoryMappingError, MemoryMappingWriteGuard};

impl MemoryMapping {
    /// Acquires an exclusive lock on the whole mapping.
    ///
    /// # Errors
    ///
    /// - [`MemoryMappingError::ReadOnly`] is returned if the mapping is read-only.
    /// - [`MemoryMappingError::Locked`] is returned if any other guard is held.
    pub fn write(&self) -> Result<MemoryMappingWriteGuard, MemoryMappingError> {
        if let MemoryMappingAccess::ReadOnly { .. } = self.inner.access {
            return Err(MemoryMappingError::ReadOnly);
        }

        let guard = self
            .inner
            .repr
            .try_write_arc()
            .ok_or(MemoryMappingError::Locked)?;

        Ok(MemoryMappingWriteGuard::new(guard))
    }
}
