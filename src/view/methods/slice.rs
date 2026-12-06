use std::ops::{Bound, RangeBounds};

use crate::MemoryMappingView;

impl MemoryMappingView {
    /// Returns a view of `range` of this view, or `None` if `range` is out of bounds.
    #[must_use]
    pub fn slice<R: RangeBounds<usize>>(&self, range: R) -> Option<Self> {
        let start = match range.start_bound() {
            Bound::Included(&start) => start,
            Bound::Excluded(&start) => start.checked_add(1)?,
            Bound::Unbounded => 0,
        };

        let end = match range.end_bound() {
            Bound::Included(&end) => end.checked_add(1)?,
            Bound::Excluded(&end) => end,
            Bound::Unbounded => self.len(),
        };

        if start > end || end > self.len() {
            return None;
        }

        let (region, _) = self.region.split_at(end);
        let (_, region) = region.split_at(start);

        Some(Self::new(self.owner.clone(), region))
    }
}
