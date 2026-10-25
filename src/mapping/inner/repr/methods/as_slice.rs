use crate::MemoryMappingRepresentation;

impl MemoryMappingRepresentation {
    pub(crate) fn as_slice(&self) -> &[u8] {
        match self {
            Self::MM2Mmap { mmap, .. } => &mmap[..],
            Self::MM2MmapMut { mmap, .. } => &mmap[..],
            Self::Part(part) => &part[..],
        }
    }
}
