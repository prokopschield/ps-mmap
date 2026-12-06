use std::sync::Arc;

use parking_lot::RwLock;

use crate::{MemoryMappingOwner, MemoryMappingRegion, MemoryMappingView};

impl MemoryMappingView {
    /// Creates a view of `region`, which must lie within the frozen prefix of the mapping whose
    /// lock is `owner`.
    pub(crate) const fn new(
        owner: Arc<RwLock<MemoryMappingOwner>>,
        region: MemoryMappingRegion,
    ) -> Self {
        Self { owner, region }
    }
}
