use std::sync::atomic::Ordering;

use crate::{MemoryMapping, MemoryMappingView};

impl MemoryMapping {
    /// Returns a view of the frozen prefix without acquiring any lock.
    ///
    /// A read-only mapping is entirely frozen. The frozen prefix of a writable mapping is empty,
    /// or, for a half of a split mapping, the part of the frozen prefix that the half covers,
    /// until [`MemoryMapping::freeze_to`] extends it.
    #[must_use]
    pub fn frozen(&self) -> MemoryMappingView {
        // Synchronizes with the freeze that stored the frozen length, which happens after every
        // write below it.
        let frozen = self.inner.frozen.load(Ordering::Acquire);
        let (region, _) = self.inner.region.split_at(frozen);

        MemoryMappingView::new(self.inner.owner.clone(), region)
    }
}
