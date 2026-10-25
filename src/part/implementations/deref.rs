use std::{ops::Deref, slice};

use crate::{part::MemoryMappingPart, MemoryMappingAccess};

impl Deref for MemoryMappingPart {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        match self {
            Self::ReadOnly { inner, offset, len } => {
                let MemoryMappingAccess::ReadOnly { ptr, .. } = inner.inner.access else {
                    // `ReadOnly` parts are only created from read-only mappings.
                    return &[];
                };

                // SAFETY: `offset..offset + len` lies within the mapping, which `inner` keeps
                // alive, and a read-only mapping is never written.
                unsafe { slice::from_raw_parts(ptr.as_ptr().add(*offset), *len) }
            }
            Self::Writable { ptr, len, .. } => {
                // SAFETY: `ptr..ptr + len` lies within the mapping, which the write guard of this
                // part keeps alive and locked. Parts sharing that guard cover disjoint ranges,
                // and a part stays locked while it is split, so these bytes are only accessed
                // through this part.
                unsafe { slice::from_raw_parts(ptr.as_ptr(), *len) }
            }
        }
    }
}
