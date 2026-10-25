use std::fmt;

use crate::part::MemoryMappingPart;

/// Formats a part without touching the write guard of a `Writable` part.
///
/// Formatting that guard would create a reference to the whole mapping, which overlaps the
/// ranges of other parts.
impl fmt::Debug for MemoryMappingPart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ReadOnly { inner, offset, len } => f
                .debug_struct("ReadOnly")
                .field("inner", inner)
                .field("offset", offset)
                .field("len", len)
                .finish(),
            Self::Writable { ptr, len, .. } => f
                .debug_struct("Writable")
                .field("ptr", ptr)
                .field("len", len)
                .finish_non_exhaustive(),
        }
    }
}
