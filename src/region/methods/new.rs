use crate::MemoryMappingRegion;

impl MemoryMappingRegion {
    /// Creates a region of the `len` bytes starting at `ptr`.
    pub(crate) const fn new(ptr: *mut u8, len: usize) -> Self {
        Self { len, ptr }
    }
}
