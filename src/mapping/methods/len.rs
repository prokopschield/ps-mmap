use crate::MemoryMapping;

impl MemoryMapping {
    /// Returns the length of the mapping in bytes.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.inner.region.len()
    }
}
