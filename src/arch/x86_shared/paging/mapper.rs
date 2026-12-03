//! # x86 Shared Paging Mapper

use crate::memory::Frame;

pub unsafe fn page_table_allocator() -> Option<Frame> {
    crate::memory::allocate_frame()
}