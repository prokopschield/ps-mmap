use crate::MemoryMappingRegion;

// SAFETY: See the `Send` impl.
unsafe impl Sync for MemoryMappingRegion {}
