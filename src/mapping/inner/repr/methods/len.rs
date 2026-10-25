use crate::MemoryMappingRepresentation;

impl MemoryMappingRepresentation {
    pub(crate) fn len(&self) -> usize {
        match self {
            Self::MM2Mmap { mmap, .. } => mmap.len(),
            Self::MM2MmapMut { mmap, .. } => mmap.len(),
            Self::Part(part) => part.len(),
        }
    }
}
