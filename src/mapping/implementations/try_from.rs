use std::fs::File;

use crate::{MemoryMapping, MemoryMappingError};

/// Maps a [`File`] into read-only memory.
///
/// Use [`MemoryMapping::map_file`] to map a file into writable memory.
impl TryFrom<File> for MemoryMapping {
    type Error = MemoryMappingError;

    fn try_from(file: File) -> Result<Self, Self::Error> {
        Self::map_file(file, true)
    }
}
