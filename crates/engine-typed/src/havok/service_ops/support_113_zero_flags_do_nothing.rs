use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ALIGNMENT_TABLE: u32 = 0x010e_b3b8;
fn advance_by_size(e: &mut Engine, kind: u32, cursor: Ptr) {
    let size = e.mem.u32(SIZE_TABLE.wrapping_add(kind.wrapping_mul(4)));
    let at = e.mem.u32(cursor.addr());
    e.mem.set_u32(cursor.addr(), at.wrapping_add(size));
}
const SIZE_TABLE: u32 = 0x010e_b3d0;
// Typed from 00e31010
pub fn zero_flags_do_nothing(e: &mut Engine, flags: u8, count: i32, kind: u32, cursor: Ptr) {
    if flags == 0 {
        return;
    }
    let alignment = e
        .mem
        .u32(ALIGNMENT_TABLE.wrapping_add(kind.wrapping_mul(4)));
    let offset = e.mem.u32(cursor.addr());
    let aligned = offset.wrapping_add(alignment).wrapping_sub(1) & !alignment.wrapping_sub(1);
    e.mem.set_u32(cursor.addr(), aligned);
    if flags & 0xf0 == 0 {
        typed_call!(
            FAMILY,
            0x00e3_0ff0,
            crate::havok::dispatch_ops::support_113_calls_the_table_entry::calls_the_table_entry(
                e, kind, aligned
            )
        );
        advance_by_size(e, kind, cursor);
    } else if count >= 0 {
        let mut remaining = count.wrapping_add(1);
        loop {
            let at = e.mem.u32(cursor.addr());
            typed_call!(FAMILY,0x00e3_0ff0, crate::havok::dispatch_ops::support_113_calls_the_table_entry::calls_the_table_entry(e, kind, at));
            advance_by_size(e, kind, cursor);
            remaining = remaining.wrapping_sub(1);
            if remaining == 0 {
                break;
            }
        }
    }
}
