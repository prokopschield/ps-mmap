use std::fs::OpenOptions;

use memmap2::MmapOptions;

use crate::{tests::util::TempFile, MemoryMapping, MemoryMappingError};

#[test]
fn anonymous_mmap_mut_is_writable() {
    let mmap = MmapOptions::new().len(4).map_anon().expect("Failed to map");
    let mapping = MemoryMapping::from(mmap);

    mapping
        .write_with(|bytes| bytes.copy_from_slice(b"abcd"))
        .expect("Failed to lock");

    assert_eq!(mapping.len(), 4);
    assert_eq!(&*mapping.read().expect("Failed to lock"), b"abcd");
}

#[test]
fn mmap_is_readonly() {
    let mmap = MmapOptions::new()
        .len(4)
        .map_anon()
        .and_then(memmap2::MmapMut::make_read_only)
        .expect("Failed to map");

    let mapping = MemoryMapping::from(mmap);

    assert_eq!(mapping.len(), 4);
    assert_eq!(&*mapping.read().expect("Failed to lock"), &[0; 4]);
    assert!(matches!(mapping.write(), Err(MemoryMappingError::ReadOnly)));
}

#[test]
fn file_is_mapped_readonly() {
    let file = TempFile::new(b"hello");

    let handle = OpenOptions::new()
        .read(true)
        .write(true)
        .open(file.path())
        .expect("Failed to open");

    let mapping = MemoryMapping::try_from(handle).expect("Failed to map");

    assert_eq!(&*mapping.read().expect("Failed to lock"), b"hello");
    assert!(matches!(mapping.write(), Err(MemoryMappingError::ReadOnly)));
}
