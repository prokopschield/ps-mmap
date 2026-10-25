mod implementations;
mod inner;
mod methods;

pub(crate) use inner::{
    MemoryMappingAccess, MemoryMappingInner, MemoryMappingRegistration, MemoryMappingRepresentation,
};

/// A read-only or writable memory mapping.
///
/// Access goes through [`MemoryMappingReadGuard`](crate::MemoryMappingReadGuard) and
/// [`MemoryMappingWriteGuard`](crate::MemoryMappingWriteGuard), which are acquired without
/// blocking. A mapping of a file holds a file lock until the mapping and all clones, guards,
/// and split halves derived from it are dropped.
///
/// Cloning is cheap: a clone refers to the same mapping and shares its lock.
#[derive(Clone, Debug)]
pub struct MemoryMapping {
    pub(crate) inner: MemoryMappingInner,
}
