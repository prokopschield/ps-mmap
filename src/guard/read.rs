use std::ops::Deref;

use parking_lot::{ArcRwLockReadGuard, RawRwLock};

use crate::MemoryMappingRepresentation;

/// Shared access to a whole mapping.
///
/// Owns its lock guard, which keeps the mapping alive until the guard is dropped.
#[derive(Debug)]
pub struct MemoryMappingReadGuard {
    guard: ArcRwLockReadGuard<RawRwLock, MemoryMappingRepresentation>,
}

impl MemoryMappingReadGuard {
    pub(crate) const fn new(
        guard: ArcRwLockReadGuard<RawRwLock, MemoryMappingRepresentation>,
    ) -> Self {
        Self { guard }
    }
}

impl Deref for MemoryMappingReadGuard {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        self.guard.as_slice()
    }
}

impl AsRef<[u8]> for MemoryMappingReadGuard {
    fn as_ref(&self) -> &[u8] {
        self
    }
}
