use crate::{MemoryMapping, MemoryMappingError};

impl MemoryMapping {
    /// Calls `closure` with the unfrozen suffix of the mapping while holding an exclusive lock.
    ///
    /// See [`MemoryMapping::write`] for the bytes passed to `closure`.
    ///
    /// # Errors
    ///
    /// - [`MemoryMappingError::ReadOnly`] is returned if the mapping is read-only.
    /// - [`MemoryMappingError::Locked`] is returned if the mapping is locked, which it is while any
    ///   other guard is held, while halves split from it, or anything derived from them, are
    ///   alive, and briefly while [`MemoryMapping::freeze_to`] extends the frozen prefix.
    pub fn write_with<F, R>(&self, closure: F) -> Result<R, MemoryMappingError>
    where
        F: FnOnce(&mut [u8]) -> R,
    {
        Ok(closure(&mut self.write()?))
    }
}
