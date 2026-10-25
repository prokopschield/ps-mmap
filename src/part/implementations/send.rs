use crate::part::MemoryMappingPart;

// SAFETY: A `ReadOnly` part only reads bytes that are never written. A `Writable` part only
// accesses its own range through `ptr`, and no other part accesses that range while it exists.
unsafe impl Send for MemoryMappingPart {}
