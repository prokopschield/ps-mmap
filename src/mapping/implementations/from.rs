use crate::{MemoryMapping, MemoryMappingInner};

impl From<MemoryMappingInner> for MemoryMapping {
    fn from(inner: MemoryMappingInner) -> Self {
        Self { inner }
    }
}

impl From<memmap2::Mmap> for MemoryMapping {
    fn from(mmap: memmap2::Mmap) -> Self {
        MemoryMappingInner::from_mmap(mmap.into(), true, None, None).into()
    }
}

impl From<memmap2::MmapMut> for MemoryMapping {
    fn from(mmap: memmap2::MmapMut) -> Self {
        MemoryMappingInner::from_mmap(mmap.into(), false, None, None).into()
    }
}
