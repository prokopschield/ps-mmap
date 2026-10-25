use std::ops::{Deref, DerefMut};

use parking_lot::{ArcRwLockWriteGuard, RawRwLock};

use crate::MemoryMappingRepresentation;

/// Exclusive access to a whole writable mapping.
///
/// Owns its lock guard, which keeps the mapping alive until the guard is dropped.
#[derive(Debug)]
pub struct MemoryMappingWriteGuard {
    guard: ArcRwLockWriteGuard<RawRwLock, MemoryMappingRepresentation>,
}

impl MemoryMappingWriteGuard {
    pub(crate) const fn new(
        guard: ArcRwLockWriteGuard<RawRwLock, MemoryMappingRepresentation>,
    ) -> Self {
        Self { guard }
    }
}

impl Deref for MemoryMappingWriteGuard {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        self.guard.as_slice()
    }
}

impl DerefMut for MemoryMappingWriteGuard {
    fn deref_mut(&mut self) -> &mut Self::Target {
        match &mut *self.guard {
            MemoryMappingRepresentation::MM2MmapMut { mmap, .. } => &mut mmap[..],
            MemoryMappingRepresentation::Part(part) => &mut part[..],
            // `MemoryMapping::write` only creates write guards for writable mappings.
            MemoryMappingRepresentation::MM2Mmap { .. } => &mut [],
        }
    }
}

impl AsRef<[u8]> for MemoryMappingWriteGuard {
    fn as_ref(&self) -> &[u8] {
        self
    }
}
