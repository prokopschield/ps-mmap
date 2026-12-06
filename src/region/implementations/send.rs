use crate::MemoryMappingRegion;

// SAFETY: The bytes of a region are only accessed through its unsafe methods, whose callers
// guarantee that the bytes are mapped and that the access does not conflict with any other.
unsafe impl Send for MemoryMappingRegion {}
