use std::ops::Deref;

use parking_lot::{ArcRwLockReadGuard, RawRwLock};

use crate::{MemoryMappingOwner, MemoryMappingRegion};

/// Shared access to a whole mapping.
///
/// Owns its lock guard, which keeps the mapping alive until the guard is dropped.
#[derive(Debug)]
pub struct MemoryMappingReadGuard {
    #[expect(dead_code, reason = "held only to keep the mapping alive and locked")]
    guard: ArcRwLockReadGuard<RawRwLock, MemoryMappingOwner>,
    region: MemoryMappingRegion,
}

impl MemoryMappingReadGuard {
    /// Creates a guard of `region`, which must be the bytes of the mapping locked by `guard`.
    pub(crate) const fn new(
        guard: ArcRwLockReadGuard<RawRwLock, MemoryMappingOwner>,
        region: MemoryMappingRegion,
    ) -> Self {
        Self { guard, region }
    }
}

impl Deref for MemoryMappingReadGuard {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        // SAFETY: The guard keeps the bytes mapped. Only write guards write them, and the shared
        // lock excludes those of this mapping, and those of every half split from it.
        unsafe { self.region.as_slice() }
    }
}

impl AsRef<[u8]> for MemoryMappingReadGuard {
    fn as_ref(&self) -> &[u8] {
        self
    }
}
