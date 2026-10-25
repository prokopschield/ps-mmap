use std::{fs, io};

use thiserror::Error;

/// An error returned by a [`MemoryMapping`](crate::MemoryMapping) operation.
#[derive(Error, Debug)]
pub enum MemoryMappingError {
    /// The mapping is read-only, so it cannot be written.
    #[error("Mapping is read-only.")]
    ReadOnly,
    /// The mapping is locked by another guard.
    #[error("Mapping is locked by another guard.")]
    Locked,
    /// Opening, locking, or mapping a file failed.
    #[error(transparent)]
    Io(#[from] io::Error),
    /// The file could not be locked because this process already maps it in a conflicting
    /// way, or because another handle holds a conflicting file lock.
    #[error("Failed to acquire a file lock (the file may be in use by this or another process).")]
    LockFailed,
}

/// Maps a contended lock to [`MemoryMappingError::LockFailed`], and a failed lock call to
/// [`MemoryMappingError::Io`].
impl From<fs::TryLockError> for MemoryMappingError {
    fn from(error: fs::TryLockError) -> Self {
        match error {
            fs::TryLockError::WouldBlock => Self::LockFailed,
            fs::TryLockError::Error(error) => Self::Io(error),
        }
    }
}
