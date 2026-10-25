mod access;
mod implementations;
mod registration;
mod repr;

use std::sync::Arc;

pub(crate) use access::MemoryMappingAccess;
use parking_lot::RwLock;
pub(crate) use registration::MemoryMappingRegistration;
pub(crate) use repr::MemoryMappingRepresentation;

#[derive(Clone, Debug)]
pub(crate) struct MemoryMappingInner {
    pub(crate) access: MemoryMappingAccess,
    pub(crate) repr: Arc<RwLock<MemoryMappingRepresentation>>,
}
