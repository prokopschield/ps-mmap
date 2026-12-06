use std::fs::File;

use memmap2::MmapRaw;

use crate::{
    MemoryMappingInner, MemoryMappingOwner, MemoryMappingRegion, MemoryMappingRegistration,
};

impl MemoryMappingInner {
    /// Creates a mapping of all bytes of `mmap`.
    ///
    /// A read-only mapping is entirely frozen. The bytes of `mmap` must never be written if
    /// `readonly` is set, and must be writable and only accessed through this mapping otherwise.
    pub(crate) fn from_mmap(
        mmap: MmapRaw,
        readonly: bool,
        file: Option<File>,
        registration: Option<MemoryMappingRegistration>,
    ) -> Self {
        // `MmapRaw` only hands out raw pointers, so no reference to the bytes is created here.
        let region = MemoryMappingRegion::new(mmap.as_mut_ptr(), mmap.len());
        let frozen = if readonly { region.len() } else { 0 };

        let owner = MemoryMappingOwner::Map {
            file,
            mmap,
            readonly,
            registration,
        };

        Self::new(region, readonly, owner, frozen)
    }
}
