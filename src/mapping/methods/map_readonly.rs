use std::path::Path;

use crate::{MemoryMapping, MemoryMappingError};

impl MemoryMapping {
    /// Opens the file at `path` and maps it into read-only memory.
    ///
    /// # Errors
    ///
    /// Returns any error of [`MemoryMapping::map`].
    pub fn map_readonly<P: AsRef<Path>>(path: P) -> Result<Self, MemoryMappingError> {
        Self::map(path, true)
    }
}
