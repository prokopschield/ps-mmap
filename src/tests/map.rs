use std::fs::{File, OpenOptions};

use crate::{
    tests::util::{unique_path, TempFile},
    MemoryMapping, MemoryMappingError,
};

#[test]
fn map_readonly_reads_contents() {
    let file = TempFile::new(b"hello");
    let mapping = MemoryMapping::map_readonly(file.path()).expect("Failed to map");

    assert_eq!(&*mapping.read().expect("Failed to lock"), b"hello");
}

#[test]
fn map_writable_reads_contents() {
    let file = TempFile::new(b"hello");
    let mapping = MemoryMapping::map_writable(file.path()).expect("Failed to map");

    assert_eq!(&*mapping.read().expect("Failed to lock"), b"hello");
}

#[test]
fn map_respects_readonly_flag() {
    let file = TempFile::new(b"hello");
    let readonly = MemoryMapping::map(file.path(), true).expect("Failed to map");

    assert!(matches!(
        readonly.write(),
        Err(MemoryMappingError::ReadOnly)
    ));

    drop(readonly);

    let writable = MemoryMapping::map(file.path(), false).expect("Failed to map");

    assert!(writable.write().is_ok());
}

#[test]
fn map_file_readonly() {
    let file = TempFile::new(b"hello");
    let handle = File::open(file.path()).expect("Failed to open");
    let mapping = MemoryMapping::map_file(handle, true).expect("Failed to map");

    assert_eq!(&*mapping.read().expect("Failed to lock"), b"hello");
    assert!(matches!(mapping.write(), Err(MemoryMappingError::ReadOnly)));
}

#[test]
fn map_file_writable() {
    let file = TempFile::new(b"hello");

    let handle = OpenOptions::new()
        .read(true)
        .write(true)
        .open(file.path())
        .expect("Failed to open");

    let mapping = MemoryMapping::map_file(handle, false).expect("Failed to map");

    mapping
        .write_with(|bytes| bytes.copy_from_slice(b"world"))
        .expect("Failed to lock");

    assert_eq!(file.contents(), b"world");
}

#[test]
fn map_file_writable_without_write_access_fails_with_io() {
    let file = TempFile::new(b"hello");
    let handle = File::open(file.path()).expect("Failed to open");

    let result = MemoryMapping::map_file(handle, false);

    assert!(matches!(result, Err(MemoryMappingError::Io(_))));
}

#[test]
fn missing_path_fails_with_io() {
    let readonly = MemoryMapping::map_readonly(unique_path());
    let writable = MemoryMapping::map_writable(unique_path());

    assert!(matches!(readonly, Err(MemoryMappingError::Io(_))));
    assert!(matches!(writable, Err(MemoryMappingError::Io(_))));
}

#[cfg(unix)]
#[test]
fn fifo_fails_with_io_instead_of_blocking() {
    use std::{sync::mpsc, thread, time::Duration};

    let fifo = TempFile::fifo();
    let path = fifo.path().to_owned();
    let (sender, receiver) = mpsc::channel();

    // A blocking open would wait forever, so the mappings are attempted on another thread.
    thread::spawn(move || {
        for readonly in [true, false] {
            let result = MemoryMapping::map(&path, readonly);

            sender
                .send(matches!(result, Err(MemoryMappingError::Io(_))))
                .expect("Failed to send");
        }
    });

    for _ in 0..2 {
        let failed_with_io = receiver
            .recv_timeout(Duration::from_secs(10))
            .expect("Mapping a FIFO blocked");

        assert!(failed_with_io);
    }
}

#[test]
fn empty_file() {
    let file = TempFile::new(b"");

    // Each mapping is dropped before the next one acquires its file lock.
    for readonly in [true, false] {
        let mapping = file.map(readonly);

        assert!(mapping.is_empty());
        assert!(mapping.read().expect("Failed to lock").is_empty());
    }
}
