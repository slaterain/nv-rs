use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const TEXT_QUATERNION_ATTRIBUTE: u32 = 0x010e_cd5c;
fn copy_16(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn report_attribute_missing(e: &mut Engine, this: Ptr, kind: u32, name: u32, line: u32) {
    e.with_stack(0xc + MESSAGE_SIZE, |e, stream| {
        let buffer = stream.addr() + 0xc;
        typed_call!(
            FAMILY,
            0x00cb_1600,
            crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(
                e,
                stream,
                buffer,
                MESSAGE_SIZE
            )
        );
        let s = typed_call!(
            FAMILY,
            0x00cc_01c0,
            crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
                e,
                stream,
                Ptr::new(kind)
            )
        )
        .addr();
        let s = typed_call!(
            FAMILY,
            0x00cc_01c0,
            crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
                e,
                Ptr::new(s),
                Ptr::new(name)
            )
        )
        .addr();
        let s = typed_call!(
            FAMILY,
            0x00cc_01c0,
            crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
                e,
                Ptr::new(s),
                Ptr::new(TEXT_NOT_FOUND_IN)
            )
        )
        .addr();
        let s = typed_call!(
            FAMILY,
            0x00cc_05a0,
            crate::havok::object_ops::hkostream::hk_ostream_shl_ov6(e, Ptr::new(s), this)
        )
        .addr();
        typed_call!(
            FAMILY,
            0x00cc_01c0,
            crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
                e,
                Ptr::new(s),
                Ptr::new(TEXT_ATTRIBUTE_GROUP)
            )
        );
        let handler: u32 = e.global(ERROR_HANDLER);
        e.vcall(
            handler,
            0xc,
            &args![
                1u32,
                ERROR_ID_ATTRIBUTE_MISSING,
                buffer,
                SOURCE_FILE_GROUP,
                line
            ],
        );
        typed_call!(
            FAMILY,
            0x00cc_00e0,
            crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
                e,
                stream.cast()
            )
        );
    });
}
const ERROR_HANDLER: u32 = 0x0126_8360;
const ERROR_ID_ATTRIBUTE_MISSING: u32 = 0xabba_ab81;
const MESSAGE_SIZE: u32 = 0x200;
const SOURCE_FILE_GROUP: u32 = 0x010e_ccc8;
const TEXT_ATTRIBUTE_GROUP: u32 = 0x010e_cd0c;
const TEXT_NOT_FOUND_IN: u32 = 0x010e_ccfc;
const TEXT_MATRIX_ATTRIBUTE: u32 = 0x010e_cd74;
// Typed from 00e5cb40
pub fn hkx_attribute_group_get_quaternion_value(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    report: u8,
    out: Ptr,
) -> u32 {
    let attribute = typed_call!(
        FAMILY,
        0x00e5_c670,
        crate::havok::dispatch_ops::hkxattributegroup::the_two_finders_pass_their_class_records(
            e, this, name
        )
    );
    if attribute != 0 {
        let value = e.mem.u32(attribute + 8);
        copy_16(e, value, out.addr());
        return 0;
    }
    if report != 0 {
        report_attribute_missing(e, this, TEXT_QUATERNION_ATTRIBUTE, name, 0xb3);
    }
    1
}

// Typed from 00e5cc00
pub fn hkx_attribute_group_get_matrix_value(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    report: u8,
    out: Ptr,
) -> u32 {
    let attribute = typed_call!(
        FAMILY,
        0x00e5_c690,
        crate::havok::dispatch_ops::hkxattributegroup::the_two_finders_pass_their_class_records_ov2(
            e, this, name
        )
    );
    if attribute != 0 {
        let value = e.mem.u32(attribute + 8);
        for row in 0..4 {
            copy_16(e, value + 0x10 * row, out.addr() + 0x10 * row);
        }
        return 0;
    }
    if report != 0 {
        report_attribute_missing(e, this, TEXT_MATRIX_ATTRIBUTE, name, 0xc4);
    }
    1
}

// Typed from 00e5cec0
pub fn splice_with_room_does_not_reserve_and_the_insert_form_deletes_nothing(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    index: i32,
    source: u32,
    count: i32,
) {
    typed_call!(
        FAMILY,
        0x00e5_cdb0,
        crate::havok::dispatch_ops::hkxattributegroup::hk_array_base_hkx_attribute_splice_into(
            e, this, allocator, index, 0_i32, source, count
        )
    );
}
