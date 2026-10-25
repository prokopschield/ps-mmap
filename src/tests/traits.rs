use crate::{MemoryMapping, MemoryMappingError, MemoryMappingReadGuard, MemoryMappingWriteGuard};

const fn assert_send_sync<T: Send + Sync>() {}

#[test]
fn public_types_are_send_and_sync() {
    assert_send_sync::<MemoryMapping>();
    assert_send_sync::<MemoryMappingReadGuard>();
    assert_send_sync::<MemoryMappingWriteGuard>();
    assert_send_sync::<MemoryMappingError>();
}
