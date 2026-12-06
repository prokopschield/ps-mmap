//! Tests of aliasing between split halves and views of frozen prefixes, run on anonymous mappings
//! so that Miri can run them.
//!
//! Run with `cargo +nightly miri test tests::aliasing`, optionally with
//! `MIRIFLAGS=-Zmiri-tree-borrows`.

use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Barrier,
    },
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

    // Formatting a half must not access the bytes of either half.
    let _ = format!("{first:?}");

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

#[test]
fn view_is_read_across_a_mutable_borrow_of_the_tail() {
    let mapping = anonymous(b"abcd");
    let view = mapping.freeze_to(2).expect("Failed to freeze");
    let mut guard = mapping.write().expect("Failed to lock");
    let bytes: &mut [u8] = &mut guard;

    bytes[0] = b'C';

    assert_eq!(&*view, b"ab");

    bytes[1] = b'D';

    drop(guard);

    assert_eq!(contents(&mapping), b"abCD");
    assert_eq!(&*view, b"ab");
}

#[test]
fn slice_is_read_across_a_mutable_borrow_of_the_tail() {
    let mapping = anonymous(b"abcd");
    let view = mapping.freeze_to(2).expect("Failed to freeze");
    let slice = view.slice(1..).expect("Out of bounds");

    drop(view);

    let mut guard = mapping.write().expect("Failed to lock");
    let bytes: &mut [u8] = &mut guard;

    bytes[0] = b'C';

    assert_eq!(&*slice, b"b");

    bytes[1] = b'D';

    drop(guard);

    assert_eq!(contents(&mapping), b"abCD");
    assert_eq!(&*slice, b"b");
}

#[test]
fn views_are_read_while_another_thread_writes_and_freezes() {
    const HALF: usize = 8;

    let expected: Arc<[u8]> = (1..=16).collect();
    let mapping = anonymous(&[0; 16]);
    let barrier = Arc::new(Barrier::new(2));
    let finished = Arc::new(AtomicBool::new(false));

    let writer = {
        let expected = expected.clone();
        let mapping = mapping.clone();
        let barrier = barrier.clone();
        let finished = finished.clone();

        thread::spawn(move || {
            // Each write sets the first unfrozen byte, which the following freeze covers.
            for (offset, &byte) in (1..).zip(expected.iter()) {
                mapping
                    .write_with(|bytes| bytes[0] = byte)
                    .expect("Failed to lock");

                mapping.freeze_to(offset).expect("Failed to freeze");

                // The reader takes a view between these two waits, so it holds a view of the
                // first half before the second half is written.
                if offset == HALF {
                    barrier.wait();
                    barrier.wait();
                }
            }

            finished.store(true, Ordering::Release);
        })
    };

    let reader = thread::spawn(move || {
        barrier.wait();

        let half = mapping.frozen();

        barrier.wait();

        let mut previous = half.clone();

        // Polling ends when the writer finishes, not when the frozen prefix is complete, so a
        // prefix that stops growing fails the final assertion instead of hanging the test. The
        // completion is checked before each view is taken, so the last view is taken after it.
        loop {
            let is_finished = finished.load(Ordering::Acquire);
            let view = mapping.frozen();

            // Bytes read earlier are unchanged by the writes since.
            assert_eq!(*previous, expected[..previous.len()]);
            assert_eq!(*view, expected[..view.len()]);

            previous = view;

            if is_finished {
                break;
            }

            thread::yield_now();
        }

        assert_eq!(*half, expected[..HALF]);
        assert_eq!(*previous, *expected);
    });

    writer.join().expect("Thread panicked");
    reader.join().expect("Thread panicked");
}

#[test]
fn prefix_is_frozen_concurrently() {
    let mapping = anonymous(b"abcdefgh");
    let barrier = Arc::new(Barrier::new(4));

    let handles = [2, 4, 6, 8].map(|offset| {
        let mapping = mapping.clone();
        let barrier = barrier.clone();

        thread::spawn(move || {
            barrier.wait();

            // Freezing only needs the shared lock, so no freeze fails because of another.
            let view = mapping.freeze_to(offset).expect("Failed to freeze");

            assert_eq!(*view, b"abcdefgh"[..offset]);
        })
    });

    for handle in handles {
        handle.join().expect("Thread panicked");
    }

    assert_eq!(&*mapping.frozen(), b"abcdefgh");
}

#[test]
fn half_is_frozen_while_both_halves_are_written() {
    let mapping = anonymous(b"abcd");
    let (first, second) = mapping.split_at(2).expect("Failed to split");
    let view = first.freeze_to(1).expect("Failed to freeze");
    let mut guard = second.write().expect("Failed to lock");
    let bytes: &mut [u8] = &mut guard;

    bytes[0] = b'C';

    first
        .write_with(|bytes| bytes.copy_from_slice(b"B"))
        .expect("Failed to lock");

    assert_eq!(&*view, b"a");

    bytes[1] = b'D';

    drop(guard);
    drop((first, second));

    assert_eq!(&*view, b"a");

    // The view keeps its half alive, which keeps the original locked.
    drop(view);

    assert_eq!(contents(&mapping), b"aBCD");
}

#[test]
fn frozen_mapping_is_split_while_a_view_is_read() {
    let mapping = anonymous(b"abcdef");
    let view = mapping.freeze_to(3).expect("Failed to freeze");
    let (first, second) = mapping.split_at(4).expect("Failed to split");
    let mut first_guard = first.write().expect("Failed to lock");
    let mut second_guard = second.write().expect("Failed to lock");
    let first_bytes: &mut [u8] = &mut first_guard;
    let second_bytes: &mut [u8] = &mut second_guard;

    first_bytes.copy_from_slice(b"D");

    assert_eq!(&*view, b"abc");
    assert_eq!(&*first.frozen(), b"abc");

    second_bytes.copy_from_slice(b"EF");

    drop((first_guard, second_guard));
    drop((first, second));

    assert_eq!(contents(&mapping), b"abcDEF");
    assert_eq!(&*view, b"abc");
}

#[test]
fn mapping_is_written_after_being_read() {
    let mapping = anonymous(b"abcd");

    mapping
        .write_with(|bytes| bytes.fill(b'x'))
        .expect("Failed to lock");

    // A read between two writes must not invalidate the pointer that the writes go through.
    assert_eq!(contents(&mapping), b"xxxx");

    mapping
        .write_with(|bytes| bytes.fill(b'y'))
        .expect("Failed to lock");

    assert_eq!(contents(&mapping), b"yyyy");
}
