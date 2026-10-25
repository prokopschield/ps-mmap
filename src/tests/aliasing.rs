//! Tests of aliasing between split halves, run on anonymous mappings so that Miri can run them.
//!
//! Run with `cargo +nightly miri test tests::aliasing`, optionally with
//! `MIRIFLAGS=-Zmiri-tree-borrows`.

use std::{
    sync::{Arc, Barrier},
    thread,
};

use memmap2::MmapMut;

use crate::{tests::util::split_into_bytes, MemoryMapping};

fn anonymous(contents: &[u8]) -> MemoryMapping {
    let mut mmap = MmapMut::map_anon(contents.len()).expect("Failed to map anonymous memory");

    mmap.copy_from_slice(contents);

    mmap.into()
}

fn contents(mapping: &MemoryMapping) -> Vec<u8> {
    mapping.read_with(<[u8]>::to_vec).expect("Failed to lock")
}

#[test]
fn halves_are_writable() {
    let mapping = anonymous(b"hello world");
    let (first, second) = mapping.split_at(5).expect("Failed to split");

    first
        .write_with(|bytes| bytes.copy_from_slice(b"HELLO"))
        .expect("Failed to lock");

    second
        .write_with(|bytes| bytes.copy_from_slice(b" WORLD"))
        .expect("Failed to lock");

    drop((first, second));

    assert_eq!(contents(&mapping), b"HELLO WORLD");
}

#[test]
fn reading_a_half_preserves_borrows_of_the_other() {
    let mapping = anonymous(b"abcd");
    let (first, second) = mapping.split_at(2).expect("Failed to split");
    let mut guard = second.write().expect("Failed to lock");
    let bytes: &mut [u8] = &mut guard;

    bytes[0] = b'C';

    assert_eq!(contents(&first), b"ab");

    bytes[1] = b'D';

    drop(guard);
    drop((first, second));

    assert_eq!(contents(&mapping), b"abCD");
}

#[test]
fn formatting_a_half_preserves_borrows_of_the_other() {
    let mapping = anonymous(b"abcd");
    let (first, second) = mapping.split_at(2).expect("Failed to split");
    let mut guard = second.write().expect("Failed to lock");
    let bytes: &mut [u8] = &mut guard;

    bytes[0] = b'C';

    // Only the part's `Debug` prints `ptr`, so this shows that formatting reached it.
    assert!(format!("{first:?}").contains("ptr"));

    bytes[1] = b'D';

    drop(guard);
    drop((first, second));

    assert_eq!(contents(&mapping), b"abCD");
}

#[test]
fn nested_halves_are_written_concurrently() {
    let mapping = anonymous(&[0; 6]);
    let (first, rest) = mapping.split_at(2).expect("Failed to split");
    let (second, third) = rest.split_at(2).expect("Failed to split");
    let barrier = Arc::new(Barrier::new(3));

    let handles = [(first, b'a'), (second, b'b'), (third, b'c')].map(|(part, byte)| {
        let barrier = barrier.clone();

        thread::spawn(move || {
            let mut guard = part.write().expect("Failed to lock");
            let bytes: &mut [u8] = &mut guard;

            bytes.fill(byte);

            // All three parts are borrowed mutably at the same time.
            barrier.wait();

            bytes.fill(byte.to_ascii_uppercase());

            drop(guard);
        })
    });

    for handle in handles {
        handle.join().expect("Thread panicked");
    }

    drop(rest);

    assert_eq!(contents(&mapping), b"AABBCC");
}

#[test]
fn repeatedly_split_parts_are_writable() {
    let mapping = anonymous(&[0; 64]);
    let parts = split_into_bytes(&mapping);

    for (part, byte) in parts.iter().zip(0..) {
        part.write_with(|bytes| bytes.fill(byte))
            .expect("Failed to lock");
    }

    drop(parts);

    assert_eq!(contents(&mapping), (0..64).collect::<Vec<u8>>());
}

#[test]
fn empty_halves_are_writable() {
    let mapping = anonymous(b"abcd");

    // The empty half starts at the start of the mapping, then one byte past its end.
    for offset in [0, 4] {
        let (first, second) = mapping.split_at(offset).expect("Failed to split");

        for half in [&first, &second] {
            half.write_with(|bytes| bytes.fill(b'x'))
                .expect("Failed to lock");
        }
    }

    assert_eq!(contents(&mapping), b"xxxx");
}
