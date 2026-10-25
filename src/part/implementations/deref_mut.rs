use std::{ops::DerefMut, slice};

use crate::part::MemoryMappingPart;

impl DerefMut for MemoryMappingPart {
    fn deref_mut(&mut self) -> &mut Self::Target {
        match self {
            Self::ReadOnly { .. } => &mut [],
            Self::Writable { ptr, len, .. } => {
                // SAFETY: `ptr..ptr + len` lies within the mapping, which the write guard of this
                // part keeps alive and locked. `ptr` was derived from an exclusive borrow, so it
                // may be written through. Parts sharing that guard cover disjoint ranges, a part
                // stays locked while it is split, and `&mut self` excludes other borrows of this
                // part.
                unsafe { slice::from_raw_parts_mut(ptr.as_ptr(), *len) }
            }
        }
    }
}
