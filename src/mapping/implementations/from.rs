use crate::{MemoryMapping, MemoryMappingInner, MemoryMappingPart, MemoryMappingRepresentation};

impl From<MemoryMappingInner> for MemoryMapping {
    fn from(inner: MemoryMappingInner) -> Self {
        Self { inner }
    }
}

impl From<MemoryMappingRepresentation> for MemoryMapping {
    fn from(repr: MemoryMappingRepresentation) -> Self {
        MemoryMappingInner::from(repr).into()
    }
}

impl From<MemoryMappingPart> for MemoryMapping {
    fn from(part: MemoryMappingPart) -> Self {
        MemoryMappingRepresentation::from(part).into()
    }
}

impl From<memmap2::Mmap> for MemoryMapping {
    fn from(mmap: memmap2::Mmap) -> Self {
        MemoryMappingRepresentation::from(mmap).into()
    }
}

impl From<memmap2::MmapMut> for MemoryMapping {
    fn from(mmap: memmap2::MmapMut) -> Self {
        MemoryMappingRepresentation::from(mmap).into()
    }
}
