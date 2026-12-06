mod implementations;
mod methods;

use std::sync::Arc;

use parking_lot::RwLock;

use crate::{MemoryMappingOwner, MemoryMappingRegion};

/// An immutable view of frozen bytes of a [`MemoryMapping`](crate::MemoryMapping).
///
/// Views are created by [`freeze_to`](crate::MemoryMapping::freeze_to) and
/// [`frozen`](crate::MemoryMapping::frozen). Frozen bytes are not written while a view of them is
/// alive, so a view dereferences to them without acquiring any lock, and holding a view does not
/// block writes to the rest of the mapping that it was created from.
///
/// A view keeps the mapping alive, and a mapped file locked, until it is dropped, like clones and
/// split halves do. Like a half, a view of a half of a writable mapping also keeps that mapping
/// exclusively locked. Cloning is cheap: a clone refers to the same bytes.
#[derive(Clone)]
pub struct MemoryMappingView {
    /// Keeps the bytes mapped, and keeps every mapping that could unfreeze them locked.
    owner: Arc<RwLock<MemoryMappingOwner>>,
    /// Lies within the frozen prefix of the mapping that the view was created from.
    region: MemoryMappingRegion,
}
