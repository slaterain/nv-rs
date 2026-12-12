use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00e31740
pub fn walks_a_field(e: &mut Engine, flags: u8, extra: u32, cursor: Ptr) {
    if flags == 0 {
        return;
    }
    let length = typed_call!(
        FAMILY,
        0x00e3_1570,
        crate::havok::service_ops::support_113_reads_the_length::reads_the_length(e, flags, cursor)
    );
    typed_call!(
        FAMILY,
        0x00e3_15a0,
        crate::havok::service_ops::support_113_reads_the_length::steps_over_the_selected_fields(
            e,
            flags,
            length as i32,
            extra,
            cursor
        )
    );
    let at = e.mem.u32(cursor.addr());
    e.mem
        .set_u32(cursor.addr(), at.wrapping_add(3) & 0xffff_fffc);
}

// Typed from 00e31780
pub fn walks_a_field_through(e: &mut Engine, flags: u8, extra: u32, cursor: Ptr) {
    if flags == 0 {
        return;
    }
    let length = typed_call!(
        FAMILY,
        0x00e3_1570,
        crate::havok::service_ops::support_113_reads_the_length::reads_the_length(e, flags, cursor)
    );
    typed_call!(
        FAMILY,
        0x00e3_1010,
        crate::havok::service_ops::support_113_zero_flags_do_nothing::zero_flags_do_nothing(
            e,
            flags,
            length as i32,
            extra,
            cursor
        )
    );
    let at = e.mem.u32(cursor.addr());
    e.mem
        .set_u32(cursor.addr(), at.wrapping_add(3) & 0xffff_fffc);
}
