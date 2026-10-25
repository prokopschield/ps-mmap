//! Memory mappings with non-blocking, lock-guarded access.
//!
//! A [`MemoryMapping`] maps a file, or wraps an existing `memmap2` mapping, as read-only or
//! writable. Its bytes are accessed through [`MemoryMappingReadGuard`] and
//! [`MemoryMappingWriteGuard`]. No method blocks: a contended lock is reported as
//! [`MemoryMappingError::Locked`], and a conflicting mapping or file lock as
//! [`MemoryMappingError::LockFailed`].

mod error;
mod guard;
mod mapping;
mod part;

#[cfg(test)]
mod tests;

pub use error::MemoryMappingError;
pub use guard::{MemoryMappingReadGuard, MemoryMappingWriteGuard};
pub use mapping::MemoryMapping;
pub(crate) use mapping::{
    MemoryMappingAccess, MemoryMappingInner, MemoryMappingRegistration, MemoryMappingRepresentation,
};
pub(crate) use part::MemoryMappingPart;
