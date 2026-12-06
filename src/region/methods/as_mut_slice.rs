use std::slice;

use crate::MemoryMappingRegion;

impl MemoryMappingRegion {
    /// Returns the bytes of the region mutably.
    ///
    /// # Safety
    ///
    /// The bytes must be mapped writably. For as long as the returned slice is alive, they must
    /// stay mapped, and they must not be accessed in any other way.
    pub(crate) const unsafe fn as_mut_slice(&mut self) -> &mut [u8] {
        // SAFETY: A region lies within a mapping, so `ptr` is non-null and valid for reads and
        // writes of `len` bytes, which the caller guarantees to stay mapped and unaliased.
        unsafe { slice::from_raw_parts_mut(self.ptr, self.len) }
    }
}
