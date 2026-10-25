use crate::{MemoryMapping, MemoryMappingAccess};

impl MemoryMapping {
    /// Returns the length of the mapping in bytes.
    #[must_use]
    pub const fn len(&self) -> usize {
        match self.inner.access {
            MemoryMappingAccess::ReadOnly { len, .. } | MemoryMappingAccess::Writable { len } => {
                len
            }
        }
    }
}
