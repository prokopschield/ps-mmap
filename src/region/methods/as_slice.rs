use std::slice;

use crate::MemoryMappingRegion;

impl MemoryMappingRegion {
    /// Returns the bytes of the region.
    ///
    /// # Safety
    ///
    /// For as long as the returned slice is alive, the bytes must stay mapped, and they must not
    /// be written.
    pub(crate) const unsafe fn as_slice(&self) -> &[u8] {
        // SAFETY: A region lies within a mapping, so `ptr` is non-null and valid for reads of
        // `len` bytes, which the caller guarantees to stay mapped and unwritten.
        unsafe { slice::from_raw_parts(self.ptr, self.len) }
    }
}
