mod implementations;

use std::{fs::File, sync::Arc};

use memmap2::MmapRaw;
use parking_lot::{ArcRwLockWriteGuard, RawRwLock};

use crate::MemoryMappingRegistration;

/// Keeps the bytes of a mapping mapped.
///
/// The owner is the payload of the lock of its mapping, so every guard of that lock keeps the
/// bytes mapped as well.
pub(crate) enum MemoryMappingOwner {
    /// Owns the memory map itself.
    Map {
        /// Held only to keep the file locked.
        file: Option<File>,
        mmap: MmapRaw,
        readonly: bool,
        /// Held only to release the registration when dropped.
        registration: Option<MemoryMappingRegistration>,
    },
    /// Holds the exclusive lock of the writable mapping that this half was split from, which it
    /// shares with the other half.
    Part(
        #[expect(dead_code, reason = "held only to keep the mapping alive and locked")]
        Arc<ArcRwLockWriteGuard<RawRwLock, Self>>,
    ),
}
