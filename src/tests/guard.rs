use std::{sync::mpsc, thread, time::Duration};

use crate::{tests::util::TempFile, MemoryMappingError};

#[test]
fn write_persists_to_file() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_writable();

    mapping
        .write()
        .expect("Failed to lock")
        .copy_from_slice(b"world");

    assert_eq!(file.contents(), b"world");
}

#[test]
fn writes_are_visible_through_clones() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_writable();
    let clone = mapping.clone();

    mapping
        .write_with(|bytes| bytes.copy_from_slice(b"world"))
        .expect("Failed to lock");

    assert_eq!(&*clone.read().expect("Failed to lock"), b"world");
}

#[test]
fn read_with_returns_closure_result() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_readonly();

    let result = mapping.read_with(|bytes| bytes[1]);

    assert_eq!(result.expect("Failed to lock"), b'e');
}

#[test]
fn write_with_returns_closure_result() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_writable();

    let result = mapping.write_with(|bytes| {
        bytes[0] = b'j';
        bytes.len()
    });

    assert_eq!(result.expect("Failed to lock"), 5);
    assert_eq!(file.contents(), b"jello");
}

#[test]
fn write_to_readonly_mapping_fails_with_readonly() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_readonly();

    assert!(matches!(mapping.write(), Err(MemoryMappingError::ReadOnly)));
    assert!(matches!(
        mapping.write_with(|_| ()),
        Err(MemoryMappingError::ReadOnly)
    ));
}

#[test]
fn read_guards_coexist() {
    let file = TempFile::new(b"hello");

    // Each mapping is dropped before the next one acquires its file lock.
    for readonly in [true, false] {
        let mapping = file.map(readonly);

        let first = mapping.read().expect("Failed to lock");
        let second = mapping.read().expect("Failed to lock");

        assert_eq!(&*first, &*second);
    }
}

#[test]
fn read_while_writing_fails_with_locked() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_writable();
    let _guard = mapping.write().expect("Failed to lock");

    assert!(matches!(mapping.read(), Err(MemoryMappingError::Locked)));
    assert!(matches!(
        mapping.read_with(|_| ()),
        Err(MemoryMappingError::Locked)
    ));
}

#[test]
fn write_while_reading_fails_with_locked() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_writable();
    let _guard = mapping.read().expect("Failed to lock");

    assert!(matches!(mapping.write(), Err(MemoryMappingError::Locked)));
    assert!(matches!(
        mapping.write_with(|_| ()),
        Err(MemoryMappingError::Locked)
    ));
}

#[test]
fn write_while_writing_fails_with_locked() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_writable();
    let _guard = mapping.write().expect("Failed to lock");

    assert!(matches!(mapping.write(), Err(MemoryMappingError::Locked)));
}

#[test]
fn clones_share_the_lock() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_writable();
    let clone = mapping.clone();
    let _guard = mapping.write().expect("Failed to lock");

    assert!(matches!(clone.read(), Err(MemoryMappingError::Locked)));
}

#[test]
fn lock_is_released_when_guard_is_dropped() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_writable();

    drop(mapping.write().expect("Failed to lock"));

    assert!(mapping.read().is_ok());

    drop(mapping.read().expect("Failed to lock"));

    assert!(mapping.write().is_ok());
}

#[test]
fn guard_outlives_mapping() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_writable();
    let mut guard = mapping.write().expect("Failed to lock");

    drop(mapping);

    guard.copy_from_slice(b"world");

    drop(guard);

    assert_eq!(file.contents(), b"world");
}

#[test]
fn guard_moves_across_threads() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_writable();
    let mut guard = mapping.write().expect("Failed to lock");

    thread::spawn(move || guard.copy_from_slice(b"world"))
        .join()
        .expect("Thread panicked");

    assert_eq!(&*mapping.read().expect("Failed to lock"), b"world");
}

#[test]
fn guards_implement_as_ref() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_writable();

    assert_eq!(mapping.read().expect("Failed to lock").as_ref(), b"hello");
    assert_eq!(mapping.write().expect("Failed to lock").as_ref(), b"hello");
}

#[test]
fn formatting_does_not_block_while_a_write_guard_is_held() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_writable();
    let clone = mapping.clone();
    let _guard = mapping.write().expect("Failed to lock");
    let (sender, receiver) = mpsc::channel();

    // A blocking read would wait for this guard forever, so the mapping is formatted on
    // another thread.
    thread::spawn(move || sender.send(format!("{clone:?}")).expect("Failed to send"));

    receiver
        .recv_timeout(Duration::from_secs(10))
        .expect("Formatting blocked");
}

#[test]
fn formatting_a_mapping_does_not_lock_it() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_writable();

    // Only the payload of the lock prints `mmap`, and formatting it requires a shared lock, which
    // would make a concurrent `write` fail.
    assert!(!format!("{mapping:?}").contains("mmap"));
}
