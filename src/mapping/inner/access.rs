use std::ptr::NonNull;

#[derive(Clone, Copy, Debug)]
pub(crate) enum MemoryMappingAccess {
    Writable { len: usize },
    ReadOnly { len: usize, ptr: NonNull<u8> },
}

// SAFETY: `ptr` points into a read-only mapping, which is never written,
// so it may be read from any thread.
unsafe impl Send for MemoryMappingAccess {}

// SAFETY: See the `Send` impl above. Shared references only allow reads of immutable bytes.
unsafe impl Sync for MemoryMappingAccess {}
