use crate::MemoryMappingView;

impl AsRef<[u8]> for MemoryMappingView {
    fn as_ref(&self) -> &[u8] {
        self
    }
}
