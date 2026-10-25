use std::{ptr::NonNull, sync::Arc};

use parking_lot::RwLock;

use crate::{MemoryMappingAccess, MemoryMappingInner, MemoryMappingRepresentation};

impl From<MemoryMappingRepresentation> for MemoryMappingInner {
    fn from(repr: MemoryMappingRepresentation) -> Self {
        let access = if repr.is_writable() {
            MemoryMappingAccess::Writable { len: repr.len() }
        } else {
            let bytes = repr.as_slice();

            MemoryMappingAccess::ReadOnly {
                len: bytes.len(),
                ptr: NonNull::from(bytes).cast(),
            }
        };

        Self {
            access,
            repr: Arc::new(RwLock::new(repr)),
        }
    }
}
