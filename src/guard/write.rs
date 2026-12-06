use std::ops::{Deref, DerefMut};

use parking_lot::{ArcRwLockWriteGuard, RawRwLock};

use crate::{MemoryMappingOwner, MemoryMappingRegion};

/// Exclusive access to the unfrozen suffix of a writable mapping.
///
/// The guard dereferences to the bytes from [`offset`](Self::offset) to the end of the mapping,
/// which are all of its bytes unless a prefix was frozen by
/// [`MemoryMapping::freeze_to`](crate::MemoryMapping::freeze_to).
///
/// Owns its lock guard, which keeps the mapping alive until the guard is dropped.
#[derive(Debug)]
pub struct MemoryMappingWriteGuard {
    #[expect(dead_code, reason = "held only to keep the mapping alive and locked")]
    guard: ArcRwLockWriteGuard<RawRwLock, MemoryMappingOwner>,
    offset: usize,
    /// The unfrozen suffix of the mapping.
    region: MemoryMappingRegion,
}

impl MemoryMappingWriteGuard {
    /// Creates a guard of `region`, which must be the unfrozen suffix of the writable mapping
    /// locked by `guard`, starting at `offset` in that mapping.
    pub(crate) const fn new(
        guard: ArcRwLockWriteGuard<RawRwLock, MemoryMappingOwner>,
        region: MemoryMappingRegion,
        offset: usize,
    ) -> Self {
        Self {
            guard,
            offset,
            region,
        }
    }

    /// Returns the offset in the mapping of the first byte of this guard, which is the length of
    /// the frozen prefix.
    #[must_use]
    pub const fn offset(&self) -> usize {
        self.offset
    }
}

impl Deref for MemoryMappingWriteGuard {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        // SAFETY: The guard keeps the bytes mapped, and holds the exclusive lock, so they are only
        // written through this guard, which the returned slice borrows.
        unsafe { self.region.as_slice() }
    }
}

impl DerefMut for MemoryMappingWriteGuard {
    fn deref_mut(&mut self) -> &mut Self::Target {
        // SAFETY: The guard keeps the bytes mapped, and they are writable. The exclusive lock
        // excludes every other guard, and the region excludes the frozen prefix, which views
        // read without any lock, so the bytes are only accessed through this guard, which the
        // returned slice borrows exclusively.
        unsafe { self.region.as_mut_slice() }
    }
}

impl AsRef<[u8]> for MemoryMappingWriteGuard {
    fn as_ref(&self) -> &[u8] {
        self
    }
}
