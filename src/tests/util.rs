use std::{
    fs::{self, File, OpenOptions},
    path::{Path, PathBuf},
    process,
    sync::atomic::{AtomicUsize, Ordering},
};

use crate::MemoryMapping;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

/// Returns a unique path in the system temporary directory.
pub fn unique_path() -> PathBuf {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let name = format!("ps-mmap-test-{}-{id}", process::id());

    std::env::temp_dir().join(name)
}

/// Splits `mapping` into one-byte parts by repeatedly splitting the first byte off the rest.
///
/// Each part is split from the previous remainder, so the parts form a chain.
pub fn split_into_bytes(mapping: &MemoryMapping) -> Vec<MemoryMapping> {
    let mut rest = mapping.clone();
    let mut parts = Vec::new();

    while !rest.is_empty() {
        let (part, remainder) = rest.split_at(1).expect("Failed to split");

        parts.push(part);
        rest = remainder;
    }

    parts
}

/// A temporary file that is removed when dropped.
pub struct TempFile {
    path: PathBuf,
}

impl TempFile {
    pub fn new(contents: &[u8]) -> Self {
        let path = unique_path();

        fs::write(&path, contents).expect("Failed to create a temporary file");

        Self { path }
    }

    /// Creates a FIFO.
    #[cfg(unix)]
    pub fn fifo() -> Self {
        use std::{ffi::CString, os::unix::ffi::OsStrExt};

        let path = unique_path();
        let c_path = CString::new(path.as_os_str().as_bytes()).expect("Failed to convert a path");

        // SAFETY: `c_path` is a NUL-terminated string that outlives the call.
        let result = unsafe { libc::mkfifo(c_path.as_ptr(), 0o600) };

        assert_eq!(result, 0, "Failed to create a FIFO");

        Self { path }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn open(&self) -> File {
        OpenOptions::new()
            .read(true)
            .write(true)
            .open(&self.path)
            .expect("Failed to open a temporary file")
    }

    pub fn contents(&self) -> Vec<u8> {
        fs::read(&self.path).expect("Failed to read a temporary file")
    }

    pub fn map(&self, readonly: bool) -> MemoryMapping {
        MemoryMapping::map(&self.path, readonly).expect("Failed to map a temporary file")
    }

    pub fn map_readonly(&self) -> MemoryMapping {
        self.map(true)
    }

    pub fn map_writable(&self) -> MemoryMapping {
        self.map(false)
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}
