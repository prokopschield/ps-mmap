use std::sync::{atomic::AtomicUsize, Arc};

use parking_lot::RwLock;

use crate::{MemoryMappingInner, MemoryMappingOwner, MemoryMappingRegion};

impl MemoryMappingInner {
    /// Creates a mapping of `region` with its own lock and a frozen prefix of `frozen` bytes.
    ///
    /// `owner` must keep `region` mapped.
    pub(crate) fn new(
        region: MemoryMappingRegion,
        readonly: bool,
        owner: MemoryMappingOwner,
        frozen: usize,
    ) -> Self {
        Self {
            frozen: Arc::new(AtomicUsize::new(frozen)),
            owner: Arc::new(RwLock::new(owner)),
            readonly,
            region,
        }
    }
}
