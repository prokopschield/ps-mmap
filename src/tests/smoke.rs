use std::{fs::File, io::Read};

use crate::MemoryMapping;

#[test]
fn read() {
    let mmap = MemoryMapping::map_readonly("Cargo.toml").expect("Failed to map Cargo.toml");
    let guard = mmap.read().expect("Failed to lock Cargo.toml");

    assert_eq!(guard[15], b'=', "read() returned incorrect bytes!");

    assert_eq!(
        &guard[..9],
        b"[package]",
        "Failed to read [package] from Cargo.toml"
    );
}

#[test]
fn write_with() {
    let mmap = MemoryMapping::map_writable(".gitignore").expect("Failed to map .gitignore");

    mmap.write_with(|bytes| bytes[7] = b'L')
        .expect("Couldn't write to .gitignore");

    let mut buf = [0u8; 11];
    let mut gitignore = File::open(".gitignore").expect("Could not open .gitignore");

    File::read_exact(&mut gitignore, &mut buf).expect("Could not read bytes from .gitignore");

    assert_eq!(buf, *b"/Cargo.Lock");

    mmap.write_with(|bytes| bytes[7] = b'l')
        .expect("Couldn't write to .gitignore");
}
