use std::fmt::{Debug, Formatter, Result};

use crate::MemoryMappingInner;

/// Formats a mapping without its lock, since formatting a lock acquires it briefly, which would
/// make a concurrent attempt to lock the mapping exclusively fail.
impl Debug for MemoryMappingInner {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.debug_struct("MemoryMappingInner")
            .field("frozen", &self.frozen)
            .field("readonly", &self.readonly)
            .field("region", &self.region)
            .finish_non_exhaustive()
    }
}
