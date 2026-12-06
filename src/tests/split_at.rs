use std::{
    sync::{Arc, Barrier},
    thread,
};

use crate::{
    tests::util::{split_into_bytes, TempFile},
    MemoryMapping, MemoryMappingError,
};

fn contents(mapping: &MemoryMapping) -> Vec<u8> {
    mapping.read_with(<[u8]>::to_vec).expect("Failed to lock")
}

#[test]
fn halves_cover_both_sides() {
    let file = TempFile::new(b"hello world");

    // Each mapping is dropped before the next one acquires its file lock.
    for readonly in [true, false] {
        let mapping = file.map(readonly);

        let (first, second) = mapping.split_at(5).expect("Failed to split");

        assert_eq!(contents(&first), b"hello");
        assert_eq!(contents(&second), b" world");
        assert_eq!((first.len(), second.len()), (5, 6));
    }
}

#[test]
fn offset_past_end_is_clamped() {
    let file = TempFile::new(b"hello");

    // Each mapping is dropped before the next one acquires its file lock.
    for readonly in [true, false] {
        let mapping = file.map(readonly);

        let (first, second) = mapping.split_at(usize::MAX).expect("Failed to split");

        assert_eq!(contents(&first), b"hello");
        assert!(second.is_empty());
    }
}

#[test]
fn offset_zero_yields_empty_first_half() {
    let file = TempFile::new(b"hello");

    // Each mapping is dropped before the next one acquires its file lock.
    for readonly in [true, false] {
        let mapping = file.map(readonly);

        let (first, second) = mapping.split_at(0).expect("Failed to split");

        assert!(first.is_empty());
        assert_eq!(contents(&second), b"hello");
    }
}

#[test]
fn readonly_halves_are_readonly() {
    let file = TempFile::new(b"hello");
    let (first, second) = file.map_readonly().split_at(2).expect("Failed to split");

    assert!(matches!(first.write(), Err(MemoryMappingError::ReadOnly)));
    assert!(matches!(second.write(), Err(MemoryMappingError::ReadOnly)));
}

#[test]
fn readonly_split_does_not_lock_the_original() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_readonly();
    let _halves = mapping.split_at(2).expect("Failed to split");

    assert_eq!(contents(&mapping), b"hello");
}

#[test]
fn writes_through_halves_persist() {
    let file = TempFile::new(b"hello world");
    let (first, second) = file.map_writable().split_at(5).expect("Failed to split");

    first
        .write_with(|bytes| bytes.copy_from_slice(b"HELLO"))
        .expect("Failed to lock");

    second
        .write_with(|bytes| bytes.copy_from_slice(b" WORLD"))
        .expect("Failed to lock");

    assert_eq!(file.contents(), b"HELLO WORLD");
}

#[test]
fn halves_are_written_concurrently() {
    let file = TempFile::new(&[0; 8]);
    let (first, second) = file.map_writable().split_at(4).expect("Failed to split");
    let barrier = Arc::new(Barrier::new(2));

    let handles = [(first, b'a'), (second, b'b')].map(|(half, byte)| {
        let barrier = barrier.clone();

        thread::spawn(move || {
            let mut guard = half.write().expect("Failed to lock");

            // Both write guards are held at the same time.
            barrier.wait();

            guard.fill(byte);
        })
    });

    for handle in handles {
        handle.join().expect("Thread panicked");
    }

    assert_eq!(file.contents(), b"aaaabbbb");
}

#[test]
fn halves_are_locked_independently() {
    let file = TempFile::new(b"hello");
    let (first, second) = file.map_writable().split_at(2).expect("Failed to split");
    let _guard = first.write().expect("Failed to lock");

    assert!(matches!(first.read(), Err(MemoryMappingError::Locked)));
    assert!(second.write().is_ok());
}

#[test]
fn original_is_locked_while_halves_are_alive() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_writable();
    let (first, second) = mapping.split_at(2).expect("Failed to split");

    assert!(matches!(mapping.read(), Err(MemoryMappingError::Locked)));
    assert!(matches!(
        mapping.split_at(2),
        Err(MemoryMappingError::Locked)
    ));

    drop(first);

    assert!(matches!(mapping.read(), Err(MemoryMappingError::Locked)));

    drop(second);

    assert!(mapping.write().is_ok());
}

#[test]
fn split_of_locked_mapping_fails_with_locked() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_writable();

    let guard = mapping.read().expect("Failed to lock");

    assert!(matches!(
        mapping.split_at(2),
        Err(MemoryMappingError::Locked)
    ));

    drop(guard);

    let guard = mapping.write().expect("Failed to lock");

    assert!(matches!(
        mapping.split_at(2),
        Err(MemoryMappingError::Locked)
    ));

    drop(guard);
}

#[test]
fn nested_readonly_split() {
    let file = TempFile::new(b"abcdefgh");
    let (first, second) = file.map_readonly().split_at(4).expect("Failed to split");
    let (a, b) = first.split_at(2).expect("Failed to split");
    let (c, d) = second.split_at(1).expect("Failed to split");

    assert_eq!(contents(&a), b"ab");
    assert_eq!(contents(&b), b"cd");
    assert_eq!(contents(&c), b"e");
    assert_eq!(contents(&d), b"fgh");
}

#[test]
fn nested_writable_split() {
    let file = TempFile::new(b"abcdefgh");
    let (first, second) = file.map_writable().split_at(4).expect("Failed to split");
    let (a, b) = first.split_at(2).expect("Failed to split");
    let (c, d) = second.split_at(1).expect("Failed to split");

    assert_eq!(contents(&a), b"ab");
    assert_eq!(contents(&b), b"cd");
    assert_eq!(contents(&c), b"e");
    assert_eq!(contents(&d), b"fgh");

    for (part, byte) in [(&a, b'1'), (&b, b'2'), (&c, b'3'), (&d, b'4')] {
        part.write_with(|bytes| bytes.fill(byte))
            .expect("Failed to lock");
    }

    assert_eq!(file.contents(), b"11223444");
    assert!(matches!(first.read(), Err(MemoryMappingError::Locked)));
}

#[test]
fn repeated_splits_yield_each_byte() {
    let bytes: Vec<u8> = (0..=255).collect();
    let file = TempFile::new(&bytes);

    // Each mapping is dropped before the next one acquires its file lock.
    for readonly in [true, false] {
        let mapping = file.map(readonly);
        let parts = split_into_bytes(&mapping);

        assert_eq!(parts.len(), bytes.len());

        for (part, byte) in parts.iter().zip(&bytes) {
            assert_eq!(contents(part), [*byte]);
        }
    }
}

#[test]
fn empty_mapping_splits_into_empty_halves() {
    let file = TempFile::new(b"");

    // Each mapping is dropped before the next one acquires its file lock.
    for readonly in [true, false] {
        let mapping = file.map(readonly);
        let (first, second) = mapping.split_at(0).expect("Failed to split");

        assert_eq!(contents(&first), b"");
        assert_eq!(contents(&second), b"");
    }
}

#[test]
fn formatting_a_guard_of_a_writable_half_does_not_format_the_original() {
    let file = TempFile::new(b"hello world");
    let mapping = file.map_writable();
    let (first, second) = mapping.split_at(5).expect("Failed to split");

    let read_guard = first.read().expect("Failed to lock");
    let write_guard = second.write().expect("Failed to lock");

    // A guard formats the owner that it locks. Only the owner of the original prints `mmap`, so
    // formatting a guard of a half must not reach it, or formatting would recurse once per level
    // of a nested split.
    assert!(!format!("{read_guard:?}").contains("mmap"));
    assert!(!format!("{write_guard:?}").contains("mmap"));
}
