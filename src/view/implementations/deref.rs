use std::ops::Deref;

use crate::MemoryMappingView;

impl Deref for MemoryMappingView {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        // SAFETY: `owner` keeps the bytes mapped. The region lies within a frozen prefix, which no
        // write guard covers, so the bytes are never written while `owner` is alive.
        unsafe { self.region.as_slice() }
    }
}
