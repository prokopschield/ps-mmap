mod implementations;
mod methods;

use std::{ptr::NonNull, sync::Arc};

use crate::{MemoryMapping, MemoryMappingWriteGuard};

pub(crate) enum MemoryMappingPart {
    ReadOnly {
        inner: MemoryMapping,
        offset: usize,
        len: usize,
    },
    Writable {
        /// Keeps the mapping alive and locked.
        ///
        /// Never dereferenced, since that would create a reference to the whole mapping,
        /// which overlaps the ranges of other parts.
        #[expect(dead_code, reason = "held only to keep the mapping alive and locked")]
        inner: Arc<MemoryMappingWriteGuard>,
        /// Start of this part's range, derived from an exclusive borrow of the mapping.
        ptr: NonNull<u8>,
        len: usize,
    },
}
