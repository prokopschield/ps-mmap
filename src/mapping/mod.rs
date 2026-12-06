mod implementations;
mod inner;
mod methods;

pub(crate) use inner::{MemoryMappingInner, MemoryMappingOwner, MemoryMappingRegistration};

/// A read-only or writable memory mapping.
///
/// Access goes through [`MemoryMappingReadGuard`](crate::MemoryMappingReadGuard) and
/// [`MemoryMappingWriteGuard`](crate::MemoryMappingWriteGuard), which are acquired without
/// blocking. Frozen bytes are also read through [`MemoryMappingView`](crate::MemoryMappingView),
/// without any lock. A mapping of a file holds a file lock until the mapping and all clones,
/// guards, split halves, and views derived from it are dropped.
///
/// Cloning is cheap: a clone refers to the same mapping and shares its lock.
#[derive(Clone, Debug)]
pub struct MemoryMapping {
    pub(crate) inner: MemoryMappingInner,
}
