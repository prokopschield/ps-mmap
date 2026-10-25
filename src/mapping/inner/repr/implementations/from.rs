use crate::{MemoryMappingPart, MemoryMappingRepresentation};

impl From<memmap2::Mmap> for MemoryMappingRepresentation {
    fn from(mmap: memmap2::Mmap) -> Self {
        Self::MM2Mmap {
            file: None,
            mmap,
            registration: None,
        }
    }
}

impl From<memmap2::MmapMut> for MemoryMappingRepresentation {
    fn from(mmap: memmap2::MmapMut) -> Self {
        Self::MM2MmapMut {
            file: None,
            mmap,
            registration: None,
        }
    }
}

impl From<MemoryMappingPart> for MemoryMappingRepresentation {
    fn from(part: MemoryMappingPart) -> Self {
        Self::Part(part)
    }
}
