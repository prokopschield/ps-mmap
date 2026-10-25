use crate::{tests::util::TempFile, MemoryMappingError};

#[test]
fn len_matches_file_size() {
    let file = TempFile::new(b"hello");

    // Each mapping is dropped before the next one acquires its file lock.
    for readonly in [true, false] {
        let mapping = file.map(readonly);

        assert_eq!(mapping.len(), 5);
        assert!(!mapping.is_empty());
    }
}

#[test]
fn len_does_not_lock() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_writable();
    let _guard = mapping.write().expect("Failed to lock");

    assert!(matches!(mapping.read(), Err(MemoryMappingError::Locked)));
    assert_eq!(mapping.len(), 5);
    assert!(!mapping.is_empty());
}
