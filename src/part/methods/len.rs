use crate::part::MemoryMappingPart;

impl MemoryMappingPart {
    /// Returns the length of the part in bytes.
    pub(crate) const fn len(&self) -> usize {
        match self {
            Self::ReadOnly { len, .. } | Self::Writable { len, .. } => *len,
        }
    }
}
