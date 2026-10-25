#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
use std::{fs::OpenOptions, path::Path};

use crate::{MemoryMapping, MemoryMappingError};

impl MemoryMapping {
    /// Opens the file at `path` and maps it into memory.
    ///
    /// See [`MemoryMapping::map_file`] for the locking behavior. Opening the file never
    /// blocks, so mapping a FIFO fails instead of waiting for its other end to be opened.
    ///
    /// # Errors
    ///
    /// - [`MemoryMappingError::Io`] is returned if opening the file fails.
    /// - Any error of [`MemoryMapping::map_file`] is returned if mapping the file fails.
    pub fn map<P: AsRef<Path>>(path: P, readonly: bool) -> Result<Self, MemoryMappingError> {
        let mut options = OpenOptions::new();

        options.read(true).write(!readonly);

        // Opening a FIFO would wait for its other end to be opened. A non-blocking open
        // succeeds instead, and mapping the FIFO then fails.
        #[cfg(unix)]
        options.custom_flags(libc::O_NONBLOCK);

        let file = options.open(path)?;

        Self::map_file(file, readonly)
    }
}
