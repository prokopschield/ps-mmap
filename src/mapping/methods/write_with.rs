use crate::{MemoryMapping, MemoryMappingError};

impl MemoryMapping {
    /// Calls `closure` with the mapped bytes while holding an exclusive lock.
    ///
    /// # Errors
    ///
    /// - [`MemoryMappingError::ReadOnly`] is returned if the mapping is read-only.
    /// - [`MemoryMappingError::Locked`] is returned if any other guard is held.
    pub fn write_with<F, R>(&self, closure: F) -> Result<R, MemoryMappingError>
    where
        F: FnOnce(&mut [u8]) -> R,
    {
        Ok(closure(&mut self.write()?))
    }
}
