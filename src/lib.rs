//! Memory mappings with non-blocking, lock-guarded access.
//!
//! A [`MemoryMapping`] maps a file, or wraps an existing `memmap2` mapping, as read-only or
//! writable. Its bytes are accessed through [`MemoryMappingReadGuard`] and
//! [`MemoryMappingWriteGuard`]. No method blocks: a contended lock is reported as
//! [`MemoryMappingError::Locked`], and a conflicting mapping or file lock as
//! [`MemoryMappingError::LockFailed`].
//!
//! A prefix of a writable mapping can be frozen with [`MemoryMapping::freeze_to`]. Frozen bytes
//! are immutable for the rest of the mapping's lifetime, so they are read through a
//! [`MemoryMappingView`] without any lock, while write guards cover the rest of the mapping.
//! Freezing a half returned by [`MemoryMapping::split_at`] only freezes that half, not the mapping
//! that was split.

mod error;
mod guard;
mod mapping;
mod region;
mod view;

#[cfg(test)]
mod tests;

pub use error::MemoryMappingError;
pub use guard::{MemoryMappingReadGuard, MemoryMappingWriteGuard};
pub use mapping::MemoryMapping;
pub(crate) use mapping::{MemoryMappingInner, MemoryMappingOwner, MemoryMappingRegistration};
pub(crate) use region::MemoryMappingRegion;
pub use view::MemoryMappingView;
