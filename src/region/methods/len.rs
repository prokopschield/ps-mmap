use crate::MemoryMappingRegion;

impl MemoryMappingRegion {
    /// Returns the length of the region in bytes.
    pub(crate) const fn len(&self) -> usize {
        self.len
    }
}
