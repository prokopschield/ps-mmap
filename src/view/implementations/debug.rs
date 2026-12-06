use std::fmt::{Debug, Formatter, Result};

use crate::MemoryMappingView;

/// Formats a view without its lock, since formatting a lock acquires it briefly, which would make
/// a concurrent attempt to lock the mapping exclusively fail.
impl Debug for MemoryMappingView {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.debug_struct("MemoryMappingView")
            .field("region", &self.region)
            .finish_non_exhaustive()
    }
}
