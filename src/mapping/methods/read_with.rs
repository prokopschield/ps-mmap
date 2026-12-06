use crate::{MemoryMapping, MemoryMappingError};

impl MemoryMapping {
    /// Calls `closure` with the mapped bytes while holding a shared lock.
    ///
    /// # Errors
    ///
    /// Returns [`MemoryMappingError::Locked`] if the mapping is locked exclusively, which a
    /// writable mapping is while a write guard is held, and while halves split from it, or
    /// anything derived from them, are alive. A read-only mapping is never locked exclusively, not
    /// even by its halves.
    pub fn read_with<F, R>(&self, closure: F) -> Result<R, MemoryMappingError>
    where
        F: FnOnce(&[u8]) -> R,
    {
        Ok(closure(&self.read()?))
    }
}
