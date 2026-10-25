#![allow(clippy::significant_drop_tightening)]

use std::{ptr::NonNull, sync::Arc};

use crate::{
    MemoryMapping, MemoryMappingAccess, MemoryMappingError, MemoryMappingPart,
    MemoryMappingWriteGuard,
};

impl MemoryMapping {
    /// Splits the mapping into one half covering `..offset` and one covering `offset..`.
    ///
    /// An `offset` past the end is clamped to the length, in which case the second part is empty.
    ///
    /// Splitting a writable mapping acquires its exclusive lock, which is held until both
    /// halves are dropped. Each half gets its own lock, so the halves can be written
    /// concurrently.
    ///
    /// # Errors
    ///
    /// Returns [`MemoryMappingError::Locked`] if a writable mapping is locked by another guard.
    pub fn split_at(&self, offset: usize) -> Result<(Self, Self), MemoryMappingError> {
        match self.inner.access {
            MemoryMappingAccess::ReadOnly { len, .. } => {
                let offset = offset.min(len);

                let first = MemoryMappingPart::ReadOnly {
                    inner: self.clone(),
                    offset: 0,
                    len: offset,
                };

                let second = MemoryMappingPart::ReadOnly {
                    inner: self.clone(),
                    offset,
                    len: len.saturating_sub(offset),
                };

                Ok((first.into(), second.into()))
            }
            MemoryMappingAccess::Writable { .. } => {
                let guard = self
                    .inner
                    .repr
                    .try_write_arc()
                    .ok_or(MemoryMappingError::Locked)?;

                let mut guard = MemoryMappingWriteGuard::new(guard);

                // The pointer is taken while the guard is still exclusively borrowed, since
                // a pointer taken through a shared reference would not permit writes. The
                // length is taken from the same slice, so the two agree even for a read-only
                // representation, whose slice is empty.
                let bytes: &mut [u8] = &mut guard;
                let len = bytes.len();
                let ptr = NonNull::from(bytes).cast();

                let inner = Arc::new(guard);
                let offset = offset.min(len);

                let first = MemoryMappingPart::Writable {
                    inner: inner.clone(),
                    ptr,
                    len: offset,
                };

                let second = MemoryMappingPart::Writable {
                    inner,
                    // SAFETY: `offset` is at most `len`, so the result lies within the mapping
                    // or one byte past its end.
                    ptr: unsafe { ptr.add(offset) },
                    len: len.saturating_sub(offset),
                };

                Ok((first.into(), second.into()))
            }
        }
    }
}
