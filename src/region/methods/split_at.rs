use crate::MemoryMappingRegion;

impl MemoryMappingRegion {
    /// Splits the region into one covering `..offset` and one covering `offset..`.
    ///
    /// An `offset` past the end is clamped to the length.
    pub(crate) fn split_at(self, offset: usize) -> (Self, Self) {
        let offset = offset.min(self.len);

        let first = Self::new(self.ptr, offset);

        // The pointer is offset without creating a reference to the bytes, and stays within the
        // region or one byte past its end.
        let second = Self::new(
            self.ptr.wrapping_add(offset),
            self.len.saturating_sub(offset),
        );

        (first, second)
    }
}
