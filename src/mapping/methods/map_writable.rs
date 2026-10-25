use std::path::Path;

use crate::{MemoryMapping, MemoryMappingError};

impl MemoryMapping {
    /// Opens the file at `path` and maps it into writable memory.
    ///
    /// # Errors
    ///
    /// Returns any error of [`MemoryMapping::map`].
    pub fn map_writable<P: AsRef<Path>>(path: P) -> Result<Self, MemoryMappingError> {
        Self::map(path, false)
    }
}
