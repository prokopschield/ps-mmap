use crate::part::MemoryMappingPart;

// SAFETY: `&MemoryMappingPart` only allows reads of the part's own range. Those bytes are
// either never written (`ReadOnly`) or only written through `&mut` to this part (`Writable`).
unsafe impl Sync for MemoryMappingPart {}
