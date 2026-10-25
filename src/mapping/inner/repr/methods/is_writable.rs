use crate::MemoryMappingRepresentation;

impl MemoryMappingRepresentation {
    pub(crate) const fn is_writable(&self) -> bool {
        match self {
            Self::MM2Mmap { .. } => false,
            Self::MM2MmapMut { .. } => true,
            Self::Part(part) => part.is_writable(),
        }
    }
}
