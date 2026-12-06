use crate::MemoryMappingOwner;

/// Schedules writeback of a writable mapping.
///
/// The flush is asynchronous, so dropping never waits for disk I/O. Errors are ignored,
/// since `drop` cannot report them.
///
/// The file lock is not released explicitly, so it is held until the file and all handles
/// duplicated from it are closed.
impl Drop for MemoryMappingOwner {
    fn drop(&mut self) {
        if let Self::Map {
            mmap,
            readonly: false,
            ..
        } = self
        {
            // Miri does not support `msync`.
            if !cfg!(miri) {
                let _ = mmap.flush_async();
            }
        }
    }
}
