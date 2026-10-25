use std::fs::File;

use memmap2::{Mmap, MmapMut};

use crate::{
    MemoryMapping, MemoryMappingError, MemoryMappingRegistration, MemoryMappingRepresentation,
};

impl MemoryMapping {
    /// Maps a [`File`] into memory.
    ///
    /// A read-only mapping acquires a shared file lock, and a writable mapping acquires
    /// an exclusive one. Neither blocks: mapping fails if the lock cannot be acquired.
    /// Mapping also fails if this process already maps the file in a conflicting way, even
    /// through a handle duplicated from `file`.
    ///
    /// The lock is released once the mapping and all handles duplicated from `file` are dropped.
    ///
    /// # Errors
    ///
    /// - [`MemoryMappingError::Io`] is returned if identifying, locking, or mapping the file fails.
    /// - [`MemoryMappingError::LockFailed`] is returned if the file lock cannot be acquired, or
    ///   if this process already maps the file in a conflicting way.
    pub fn map_file(file: File, readonly: bool) -> Result<Self, MemoryMappingError> {
        // The registration precedes the file lock, since locking a duplicated handle would
        // convert the lock held by an existing mapping.
        let registration = Some(MemoryMappingRegistration::new(&file, readonly)?);

        if readonly {
            file.try_lock_shared()?;

            // SAFETY: The registration prevents this process, and the shared lock prevents
            // cooperating processes, from mapping the file mutably.
            // File locks are advisory, so this relies on other processes honoring them.
            let mmap = unsafe { Mmap::map(&file)? };

            let file = Some(file);

            Ok(MemoryMappingRepresentation::MM2Mmap {
                file,
                mmap,
                registration,
            }
            .into())
        } else {
            file.try_lock()?;

            // SAFETY: The registration prevents this process from mapping the file again, and
            // the exclusive lock prevents cooperating processes from accessing it.
            // File locks are advisory, so this relies on other processes honoring them.
            let mmap = unsafe { MmapMut::map_mut(&file)? };

            let file = Some(file);

            Ok(MemoryMappingRepresentation::MM2MmapMut {
                file,
                mmap,
                registration,
            }
            .into())
        }
    }
}
