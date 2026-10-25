use crate::part::MemoryMappingPart;

impl MemoryMappingPart {
    /// Returns `true` if the part is writable.
    pub(crate) const fn is_writable(&self) -> bool {
        matches!(self, Self::Writable { .. })
    }
}
