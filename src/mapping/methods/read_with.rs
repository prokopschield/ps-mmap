use crate::{MemoryMapping, MemoryMappingError};

impl MemoryMapping {
    /// Calls `closure` with the mapped bytes while holding a shared lock.
    ///
    /// # Errors
    ///
    /// Returns [`MemoryMappingError::Locked`] if a write guard is held.
    pub fn read_with<F, R>(&self, closure: F) -> Result<R, MemoryMappingError>
    where
        F: FnOnce(&[u8]) -> R,
    {
        Ok(closure(&self.read()?))
    }
}
