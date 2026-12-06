use std::fs::File;

use memmap2::{MmapOptions, MmapRaw};

use crate::{MemoryMapping, MemoryMappingError, MemoryMappingInner, MemoryMappingRegistration};

impl MemoryMapping {
    /// Maps a [`File`] into memory.
    ///
    /// A read-only mapping acquires a shared file lock, and a writable mapping acquires
    /// an exclusive one. Neither blocks: mapping fails if the lock cannot be acquired.
    /// Mapping also fails if this process already maps the file in a conflicting way, even
    /// through a handle duplicated from `file`.
    ///
    /// The lock is released once the mapping, everything derived from it, and all handles
    /// duplicated from `file` are dropped.
    ///
    /// # Errors
    ///
    /// - [`MemoryMappingError::Io`] is returned if identifying, locking, or mapping the file fails.
    /// - [`MemoryMappingError::LockFailed`] is returned if the file lock cannot be acquired, or
    ///   if this process already maps the file in a conflicting way.
    pub fn map_file(file: File, readonly: bool) -> Result<Self, MemoryMappingError> {
        // The registration precedes the file lock, since locking a duplicated handle would
        // convert the lock held by an existing mapping.
        let registration = MemoryMappingRegistration::new(&file, readonly)?;

        // File locks are advisory, so both branches rely on other processes honoring them.
        let mmap = if readonly {
            // The registration prevents this process, and the shared lock prevents cooperating
            // processes, from mapping the file mutably, so the mapped bytes are never written.
            file.try_lock_shared()?;

            MmapOptions::new().map_raw_read_only(&file)?
        } else {
            // The registration prevents this process from mapping the file again, and the
            // exclusive lock prevents cooperating processes from accessing it, so the mapped
            // bytes are only accessed through this mapping.
            file.try_lock()?;

            MmapRaw::map_raw(&file)?
        };

        Ok(MemoryMappingInner::from_mmap(mmap, readonly, Some(file), Some(registration)).into())
    }
}
