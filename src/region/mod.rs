mod implementations;
mod methods;

/// A range of mapped bytes.
///
/// A region neither keeps its bytes mapped nor locks them, so its bytes are only accessed through
/// its unsafe methods.
///
/// Every region is derived from the pointer of a mapping without creating a reference to its
/// bytes, so an access to one region never invalidates a pointer or a reference to bytes outside
/// of that region.
#[derive(Clone, Copy, Debug)]
pub(crate) struct MemoryMappingRegion {
    len: usize,
    ptr: *mut u8,
}
