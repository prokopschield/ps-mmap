use crate::MemoryMapping;

impl MemoryMapping {
    /// Returns `true` if the mapping has a length of zero.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
