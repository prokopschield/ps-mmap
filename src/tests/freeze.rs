use std::{fs::TryLockError, ops::Bound};

use crate::{tests::util::TempFile, MemoryMapping, MemoryMappingError};

fn contents(mapping: &MemoryMapping) -> Vec<u8> {
    mapping.read_with(<[u8]>::to_vec).expect("Failed to lock")
}

fn is_locked<T>(result: &Result<T, MemoryMappingError>) -> bool {
    matches!(result, Err(MemoryMappingError::Locked))
}

#[test]
fn view_sees_earlier_writes() {
    let file = TempFile::new(b"hello world");
    let mapping = file.map_writable();

    mapping
        .write_with(|bytes| bytes[..5].copy_from_slice(b"HELLO"))
        .expect("Failed to lock");

    let view = mapping.freeze_to(5).expect("Failed to freeze");

    assert_eq!(&*view, b"HELLO");
    assert_eq!(&*mapping.frozen(), b"HELLO");
}

#[test]
fn frozen_prefix_only_grows() {
    let file = TempFile::new(b"hello world");
    let mapping = file.map_writable();

    assert!(mapping.frozen().is_empty());

    let view = mapping.freeze_to(5).expect("Failed to freeze");
    let shorter = mapping.freeze_to(2).expect("Failed to freeze");

    assert_eq!(&*view, b"hello");
    assert_eq!(&*shorter, b"he");
    assert_eq!(&*mapping.frozen(), b"hello");
    assert_eq!(mapping.write().expect("Failed to lock").offset(), 5);
}

#[test]
fn offset_past_end_is_clamped() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_writable();

    let view = mapping.freeze_to(usize::MAX).expect("Failed to freeze");

    assert_eq!(&*view, b"hello");

    let guard = mapping.write().expect("Failed to lock");

    assert_eq!(guard.offset(), 5);
    assert!(guard.is_empty());
}

#[test]
fn never_frozen_mapping_is_written_whole() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_writable();

    let guard = mapping.write().expect("Failed to lock");

    assert_eq!(guard.offset(), 0);
    assert_eq!(&*guard, b"hello");
    assert!(mapping.frozen().is_empty());
}

#[test]
fn freeze_fails_with_locked_while_write_guard_is_held() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_writable();

    mapping.freeze_to(2).expect("Failed to freeze");

    let guard = mapping.write().expect("Failed to lock");

    assert!(is_locked(&mapping.freeze_to(3)));

    // Bytes that are already frozen need no lock.
    assert_eq!(&*mapping.freeze_to(2).expect("Failed to freeze"), b"he");
    assert_eq!(&*mapping.frozen(), b"he");

    drop(guard);

    assert_eq!(&*mapping.freeze_to(3).expect("Failed to freeze"), b"hel");
}

#[test]
fn freeze_fails_with_locked_while_halves_are_alive() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_writable();

    let halves = mapping.split_at(2).expect("Failed to split");

    assert!(is_locked(&mapping.freeze_to(1)));

    drop(halves);

    assert_eq!(&*mapping.freeze_to(1).expect("Failed to freeze"), b"h");
}

#[test]
fn read_guards_coexist_with_views() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_writable();

    let view = mapping.freeze_to(2).expect("Failed to freeze");
    let guard = mapping.read().expect("Failed to lock");

    // Read guards cover the whole mapping, and freezing only needs a shared lock.
    assert_eq!(&*guard, b"hello");
    assert_eq!(&*view, b"he");
    assert_eq!(&*mapping.freeze_to(4).expect("Failed to freeze"), b"hell");
}

#[test]
fn views_do_not_block_writes() {
    let file = TempFile::new(b"hello world");
    let mapping = file.map_writable();

    let view = mapping.freeze_to(5).expect("Failed to freeze");

    mapping
        .write_with(|bytes| bytes.copy_from_slice(b" WORLD"))
        .expect("Failed to lock");

    assert_eq!(&*view, b"hello");
    assert_eq!(contents(&mapping), b"hello WORLD");
}

#[test]
fn write_guard_covers_the_unfrozen_suffix() {
    let file = TempFile::new(b"hello world");
    let mapping = file.map_writable();

    mapping.freeze_to(6).expect("Failed to freeze");

    let mut guard = mapping.write().expect("Failed to lock");

    assert_eq!(guard.offset(), 6);
    assert_eq!(&*guard, b"world");

    guard.copy_from_slice(b"WORLD");

    drop(guard);

    assert_eq!(contents(&mapping), b"hello WORLD");
}

#[test]
fn write_with_gets_the_unfrozen_suffix() {
    let file = TempFile::new(b"hello world");
    let mapping = file.map_writable();

    mapping.freeze_to(6).expect("Failed to freeze");

    let suffix = mapping
        .write_with(|bytes| {
            let suffix = bytes.to_vec();

            bytes.fill(b'x');

            suffix
        })
        .expect("Failed to lock");

    assert_eq!(suffix, b"world");
    assert_eq!(contents(&mapping), b"hello xxxxx");
}

#[test]
fn split_at_propagates_the_frozen_prefix() {
    let file = TempFile::new(b"hello world");
    let mapping = file.map_writable();

    mapping.freeze_to(4).expect("Failed to freeze");

    // Splits below, at, and above the frozen length.
    for (offset, first_frozen, second_frozen) in [
        (2, &b"he"[..], &b"ll"[..]),
        (4, b"hell", b""),
        (6, b"hell", b""),
    ] {
        let (first, second) = mapping.split_at(offset).expect("Failed to split");

        assert_eq!(&*first.frozen(), first_frozen);
        assert_eq!(&*second.frozen(), second_frozen);

        let first_guard = first.write().expect("Failed to lock");
        let second_guard = second.write().expect("Failed to lock");

        assert_eq!(first_guard.offset(), first_frozen.len());
        assert_eq!(second_guard.offset(), second_frozen.len());
    }
}

#[test]
fn halves_only_write_their_unfrozen_bytes() {
    let file = TempFile::new(b"hello world");
    let mapping = file.map_writable();

    mapping.freeze_to(4).expect("Failed to freeze");

    for (offset, expected) in [(2, b"hellyyyyyyy"), (6, b"hellxxyyyyy")] {
        let (first, second) = mapping.split_at(offset).expect("Failed to split");

        first
            .write_with(|bytes| bytes.fill(b'x'))
            .expect("Failed to lock");

        second
            .write_with(|bytes| bytes.fill(b'y'))
            .expect("Failed to lock");

        drop((first, second));

        assert_eq!(contents(&mapping), expected);
    }
}

#[test]
fn freezing_a_half_does_not_freeze_the_original() {
    let file = TempFile::new(b"hello world");
    let mapping = file.map_writable();

    let (first, second) = mapping.split_at(5).expect("Failed to split");
    let view = second.freeze_to(3).expect("Failed to freeze");

    assert_eq!(&*view, b" wo");
    assert!(mapping.frozen().is_empty());

    drop((first, second));

    // The view keeps its half alive, and the half keeps the original locked.
    assert!(is_locked(&mapping.write()));

    drop(view);

    assert_eq!(mapping.write().expect("Failed to lock").offset(), 0);
}

#[test]
fn view_outlives_its_mapping_and_keeps_the_file_locked() {
    let file = TempFile::new(b"hello");

    let view = file.map_writable().freeze_to(3).expect("Failed to freeze");

    assert!(matches!(
        MemoryMapping::map_writable(file.path()),
        Err(MemoryMappingError::LockFailed)
    ));

    // The registration alone makes a second mapping fail, so the file lock itself is checked
    // through a new handle.
    assert!(matches!(
        file.open().try_lock(),
        Err(TryLockError::WouldBlock)
    ));

    assert_eq!(&*view, b"hel");

    drop(view);

    assert!(file.open().try_lock().is_ok());
    assert!(MemoryMapping::map_writable(file.path()).is_ok());
}

#[test]
fn readonly_mapping_is_entirely_frozen() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_readonly();

    assert_eq!(&*mapping.frozen(), b"hello");
    assert_eq!(&*mapping.freeze_to(2).expect("Failed to freeze"), b"he");
    assert_eq!(
        &*mapping.freeze_to(usize::MAX).expect("Failed to freeze"),
        b"hello"
    );

    let (_, second) = mapping.split_at(2).expect("Failed to split");

    assert_eq!(&*second.frozen(), b"llo");
}

#[test]
fn slice_returns_views_of_ranges() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_writable();

    let view = mapping.freeze_to(5).expect("Failed to freeze");
    let slice = view.slice(1..4).expect("Out of bounds");

    assert_eq!(&*slice, b"ell");
    assert_eq!(&*slice.slice(1..).expect("Out of bounds"), b"ll");
    assert!(view.slice(5..).expect("Out of bounds").is_empty());
}

#[test]
fn slice_out_of_bounds_returns_none() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_writable();

    let view = mapping.freeze_to(3).expect("Failed to freeze");

    assert!(view.slice(..4).is_none());
    assert!(view.slice(4..).is_none());
    assert!(view.slice(..=3).is_none());
}

#[test]
fn formatting_a_view_does_not_lock_the_mapping() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_writable();
    let view = mapping.freeze_to(3).expect("Failed to freeze");

    // Only the payload of the lock prints `mmap`, and formatting it requires a shared lock, which
    // would make a concurrent `write` fail.
    assert!(!format!("{view:?}").contains("mmap"));
}

#[test]
fn clones_share_the_frozen_prefix() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_writable();
    let clone = mapping.clone();

    clone.freeze_to(3).expect("Failed to freeze");

    assert_eq!(&*mapping.frozen(), b"hel");
    assert_eq!(mapping.write().expect("Failed to lock").offset(), 3);
}

#[test]
fn nested_split_propagates_the_frozen_prefix() {
    let file = TempFile::new(b"hello world");
    let mapping = file.map_writable();

    mapping.freeze_to(7).expect("Failed to freeze");

    let (first, second) = mapping.split_at(3).expect("Failed to split");
    let (third, fourth) = second.split_at(2).expect("Failed to split");

    assert_eq!(&*first.frozen(), b"hel");
    assert_eq!(&*second.frozen(), b"lo w");
    assert_eq!(&*third.frozen(), b"lo");
    assert_eq!(&*fourth.frozen(), b" w");

    for half in [&first, &third, &fourth] {
        half.write_with(|bytes| bytes.fill(b'x'))
            .expect("Failed to lock");
    }

    drop((first, second, third, fourth));

    assert_eq!(contents(&mapping), b"hello wxxxx");
}

#[test]
fn slice_resolves_excluded_and_overflowing_bounds() {
    let file = TempFile::new(b"hello");
    let mapping = file.map_writable();

    let view = mapping.freeze_to(5).expect("Failed to freeze");
    let slice = |start, end| view.slice::<(Bound<usize>, Bound<usize>)>((start, end));

    assert_eq!(
        &*slice(Bound::Excluded(1), Bound::Included(3)).expect("Out of bounds"),
        b"ll"
    );

    assert!(slice(Bound::Excluded(4), Bound::Unbounded)
        .expect("Out of bounds")
        .is_empty());

    assert!(slice(Bound::Excluded(5), Bound::Unbounded).is_none());
    assert!(slice(Bound::Excluded(usize::MAX), Bound::Unbounded).is_none());
    assert!(slice(Bound::Unbounded, Bound::Included(usize::MAX)).is_none());
    assert!(slice(Bound::Included(usize::MAX), Bound::Unbounded).is_none());
}
