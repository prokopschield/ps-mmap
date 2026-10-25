use crate::{MemoryMapping, MemoryMappingError, MemoryMappingReadGuard};

impl MemoryMapping {
    /// Acquires a shared lock on the whole mapping.
    ///
    /// # Errors
    ///
    /// Returns [`MemoryMappingError::Locked`] if a write guard is held.
    pub fn read(&self) -> Result<MemoryMappingReadGuard, MemoryMappingError> {
        let guard = self
            .inner
            .repr
            .try_read_arc()
            .ok_or(MemoryMappingError::Locked)?;

        Ok(MemoryMappingReadGuard::new(guard))
    }
}
