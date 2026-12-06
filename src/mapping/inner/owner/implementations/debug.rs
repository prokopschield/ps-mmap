use std::fmt::{Debug, Formatter, Result};

use crate::MemoryMappingOwner;

/// Formats a half without the mapping that it was split from, so formatting does not recurse
/// once per level of a nested split.
impl Debug for MemoryMappingOwner {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::Map {
                file,
                mmap,
                readonly,
                registration,
            } => f
                .debug_struct("Map")
                .field("file", file)
                .field("mmap", mmap)
                .field("readonly", readonly)
                .field("registration", registration)
                .finish(),
            Self::Part(_) => f.debug_tuple("Part").finish_non_exhaustive(),
        }
    }
}
