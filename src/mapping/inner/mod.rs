mod implementations;
mod methods;
mod owner;
mod registration;

use std::sync::{atomic::AtomicUsize, Arc};

pub(crate) use owner::MemoryMappingOwner;
use parking_lot::RwLock;
pub(crate) use registration::MemoryMappingRegistration;

use crate::MemoryMappingRegion;

#[derive(Clone)]
pub(crate) struct MemoryMappingInner {
    /// The length of the frozen prefix of `region`, which is all of a read-only mapping.
    ///
    /// Only grows, and only while the lock is held, so a write guard sees a fixed value.
    pub(crate) frozen: Arc<AtomicUsize>,
    /// The lock of the unfrozen bytes of `region`, whose payload keeps all of `region` mapped.
    pub(crate) owner: Arc<RwLock<MemoryMappingOwner>>,
    pub(crate) readonly: bool,
    /// The bytes of the mapping.
    pub(crate) region: MemoryMappingRegion,
}
