use std::{
    fs::{File, TryLockError},
    io,
};

use crate::{tests::util::TempFile, MemoryMapping, MemoryMappingError};

fn is_lock_failed(result: &Result<MemoryMapping, MemoryMappingError>) -> bool {
    matches!(result, Err(MemoryMappingError::LockFailed))
}

/// Maps `file` through a handle, then again through a handle duplicated from it.
fn map_duplicated(
    file: &TempFile,
    first_readonly: bool,
    second_readonly: bool,
) -> (MemoryMapping, Result<MemoryMapping, MemoryMappingError>) {
    let handle = file.open();
    let duplicate = handle.try_clone().expect("Failed to duplicate a handle");
    let first = MemoryMapping::map_file(handle, first_readonly).expect("Failed to map");

    (first, MemoryMapping::map_file(duplicate, second_readonly))
}

#[test]
fn second_writable_mapping_fails_with_lock_failed() {
    let file = TempFile::new(b"hello");
    let _mapping = file.map_writable();

    assert!(is_lock_failed(&MemoryMapping::map_writable(file.path())));
}

#[test]
fn readonly_mapping_of_writably_mapped_file_fails_with_lock_failed() {
    let file = TempFile::new(b"hello");
    let _mapping = file.map_writable();

    assert!(is_lock_failed(&MemoryMapping::map_readonly(file.path())));
}

#[test]
fn writable_mapping_of_readonly_mapped_file_fails_with_lock_failed() {
    let file = TempFile::new(b"hello");
    let _mapping = file.map_readonly();

    assert!(is_lock_failed(&MemoryMapping::map_writable(file.path())));
}

#[test]
fn readonly_mappings_share_the_lock() {
    let file = TempFile::new(b"hello");
    let first = file.map_readonly();
    let second = file.map_readonly();

    assert_eq!(&*first.read().expect("Failed to lock"), b"hello");
    assert_eq!(&*second.read().expect("Failed to lock"), b"hello");
}

#[test]
fn lock_is_released_when_mapping_is_dropped() {
    let file = TempFile::new(b"hello");

    drop(file.map_writable());

    assert!(MemoryMapping::map_writable(file.path()).is_ok());
}

#[test]
fn lock_is_held_while_a_clone_is_alive() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_writable();
    let clone = mapping.clone();

    drop(mapping);

    assert!(is_lock_failed(&MemoryMapping::map_writable(file.path())));

    drop(clone);

    assert!(MemoryMapping::map_writable(file.path()).is_ok());
}

#[test]
fn lock_is_held_while_a_guard_is_alive() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_writable();
    let guard = mapping.read().expect("Failed to lock");

    drop(mapping);

    assert!(is_lock_failed(&MemoryMapping::map_writable(file.path())));

    drop(guard);

    assert!(MemoryMapping::map_writable(file.path()).is_ok());
}

#[test]
fn lock_is_held_while_a_split_half_is_alive() {
    let file = TempFile::new(b"hello");
    let (first, second) = file.map_writable().split_at(2).expect("Failed to split");

    drop(first);

    assert!(is_lock_failed(&MemoryMapping::map_writable(file.path())));

    drop(second);

    assert!(MemoryMapping::map_writable(file.path()).is_ok());
}

#[test]
fn writable_mapping_of_a_duplicated_writably_mapped_handle_fails_with_lock_failed() {
    let file = TempFile::new(b"hello");
    let (_first, second) = map_duplicated(&file, false, false);

    assert!(is_lock_failed(&second));
}

#[test]
fn readonly_mapping_of_a_duplicated_writably_mapped_handle_fails_with_lock_failed() {
    let file = TempFile::new(b"hello");
    let (_first, second) = map_duplicated(&file, false, true);

    assert!(is_lock_failed(&second));
}

#[test]
fn writable_mapping_of_a_duplicated_readonly_mapped_handle_fails_with_lock_failed() {
    let file = TempFile::new(b"hello");
    let (_first, second) = map_duplicated(&file, true, false);

    assert!(is_lock_failed(&second));
}

#[test]
fn readonly_mappings_of_duplicated_handles_coexist() {
    let file = TempFile::new(b"hello");
    let (first, second) = map_duplicated(&file, true, true);
    let second = second.expect("Failed to map");

    assert_eq!(&*first.read().expect("Failed to lock"), b"hello");
    assert_eq!(&*second.read().expect("Failed to lock"), b"hello");
}

#[test]
fn lock_is_held_while_a_readonly_mapping_of_a_duplicated_handle_is_alive() {
    let file = TempFile::new(b"hello");
    let handle = file.open();
    let duplicate = || handle.try_clone().expect("Failed to duplicate a handle");
    let first = MemoryMapping::map_file(duplicate(), true).expect("Failed to map");
    let second = MemoryMapping::map_file(duplicate(), true).expect("Failed to map");

    drop(first);

    // Duplicated handles share the file lock, so only the registration rejects this mapping.
    assert!(is_lock_failed(&MemoryMapping::map_file(duplicate(), false)));

    drop(second);

    assert!(MemoryMapping::map_file(duplicate(), false).is_ok());
}

#[test]
fn lock_is_held_while_a_duplicated_handle_is_alive() {
    let file = TempFile::new(b"hello");
    let handle = file.open();
    let duplicate = handle.try_clone().expect("Failed to duplicate a handle");

    drop(MemoryMapping::map_file(handle, false).expect("Failed to map"));

    assert!(is_lock_failed(&MemoryMapping::map_writable(file.path())));

    drop(duplicate);

    assert!(MemoryMapping::map_writable(file.path()).is_ok());
}

#[test]
fn failed_lock_call_is_reported_as_io() {
    let contended = MemoryMappingError::from(TryLockError::WouldBlock);
    let failed = MemoryMappingError::from(TryLockError::Error(io::Error::other("failed")));

    assert!(matches!(contended, MemoryMappingError::LockFailed));
    assert!(matches!(failed, MemoryMappingError::Io(_)));
}

#[test]
fn failed_mapping_releases_the_lock() {
    let file = TempFile::new(b"hello");
    let handle = File::open(file.path()).expect("Failed to open");

    // Mapping a read-only handle writably fails after the file is registered and locked.
    assert!(matches!(
        MemoryMapping::map_file(handle, false),
        Err(MemoryMappingError::Io(_))
    ));

    assert!(MemoryMapping::map_writable(file.path()).is_ok());
}

#[test]
fn failed_lock_releases_the_registration() {
    let file = TempFile::new(b"hello");
    let holder = file.open();

    holder.try_lock().expect("Failed to lock");

    // The registration succeeds, since this process maps nothing, but locking fails, since
    // another handle holds the lock.
    assert!(is_lock_failed(&MemoryMapping::map_writable(file.path())));

    drop(holder);

    assert!(MemoryMapping::map_writable(file.path()).is_ok());
}
