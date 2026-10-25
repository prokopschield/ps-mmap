mod implementations;
mod methods;

use std::fs::File;

use crate::MemoryMappingRegistration;

#[derive(Debug)]
pub(crate) enum MemoryMappingRepresentation {
    MM2Mmap {
        #[expect(dead_code, reason = "held only to keep the file locked")]
        file: Option<File>,
        mmap: memmap2::Mmap,
        #[expect(
            dead_code,
            reason = "held only to release the registration when dropped"
        )]
        registration: Option<MemoryMappingRegistration>,
    },
    MM2MmapMut {
        #[expect(dead_code, reason = "held only to keep the file locked")]
        file: Option<File>,
        mmap: memmap2::MmapMut,
        #[expect(
            dead_code,
            reason = "held only to release the registration when dropped"
        )]
        registration: Option<MemoryMappingRegistration>,
    },
    Part(crate::MemoryMappingPart),
}
