use std::{
    collections::{btree_map::Entry, BTreeMap},
    fs::{File, TryLockError},
    io,
};

use parking_lot::Mutex;

use crate::MemoryMappingError;

/// The mappings of one file held by this process.
#[derive(Debug)]
enum Mappings {
    ReadOnly { count: usize },
    Writable,
}

/// The files mapped by this process, keyed by [`id`].
static MAPPED_FILES: Mutex<BTreeMap<(u64, u64), Mappings>> = Mutex::new(BTreeMap::new());

/// A registration of a file mapping in a process-wide registry, which rejects conflicting
/// mappings of the same file.
///
/// File locks do not suffice on Unix, where they belong to open file descriptions, so
/// handles duplicated from one another share a lock instead of conflicting.
///
/// The registration is released when dropped.
#[derive(Debug)]
pub(crate) struct MemoryMappingRegistration {
    id: Option<(u64, u64)>,
}

impl MemoryMappingRegistration {
    /// Registers a read-only or writable mapping of `file`.
    ///
    /// Read-only mappings of a file may coexist, but a writable mapping must be its only one.
    ///
    /// # Errors
    ///
    /// - [`MemoryMappingError::Io`] is returned if the file cannot be identified.
    /// - [`MemoryMappingError::LockFailed`] is returned if the file is already mapped in a
    ///   conflicting way.
    pub(crate) fn new(file: &File, readonly: bool) -> Result<Self, MemoryMappingError> {
        let id = id(file)?;

        if let Some(id) = id {
            match MAPPED_FILES.lock().entry(id) {
                Entry::Vacant(entry) => {
                    entry.insert(if readonly {
                        Mappings::ReadOnly { count: 1 }
                    } else {
                        Mappings::Writable
                    });
                }
                Entry::Occupied(mut entry) => match entry.get_mut() {
                    Mappings::ReadOnly { count } if readonly => {
                        // Each registration is a live object, so the count cannot overflow.
                        *count = count.saturating_add(1);
                    }
                    Mappings::ReadOnly { .. } | Mappings::Writable => {
                        return Err(TryLockError::WouldBlock.into());
                    }
                },
            }
        }

        Ok(Self { id })
    }
}

impl Drop for MemoryMappingRegistration {
    fn drop(&mut self) {
        let Some(id) = self.id else {
            return;
        };

        if let Entry::Occupied(mut entry) = MAPPED_FILES.lock().entry(id) {
            match entry.get_mut() {
                Mappings::ReadOnly { count } if *count > 1 => {
                    *count = count.saturating_sub(1);
                }
                Mappings::ReadOnly { .. } | Mappings::Writable => {
                    entry.remove();
                }
            }
        }
    }
}

/// Identifies `file` by its device and inode numbers.
#[cfg(unix)]
fn id(file: &File) -> io::Result<Option<(u64, u64)>> {
    use std::os::unix::fs::MetadataExt;

    let metadata = file.metadata()?;

    Ok(Some((metadata.dev(), metadata.ino())))
}

/// Returns `None`, since files need not be registered on this platform.
///
/// Locked regions conflict on Windows even between duplicated handles, so the file lock
/// alone rejects conflicting mappings. Other platforms do not support file locks, so their
/// files cannot be mapped.
#[cfg(not(unix))]
#[expect(
    clippy::unnecessary_wraps,
    reason = "matches the signature of the Unix implementation"
)]
const fn id(_: &File) -> io::Result<Option<(u64, u64)>> {
    Ok(None)
}
