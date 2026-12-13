use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const WRITER_DESTRUCT: u32 = 0x00d2_7520;
const WRITER_SEEK: u32 = 0x00d2_7380;
// Typed from 00dc1070
pub fn hk_version_util_copy_defaults(e: &mut Engine, buffer: u32, old_class: Ptr, new_class: Ptr) {
    let size = typed_call!(
        FAMILY,
        0x00d4_70d0,
        crate::havok::fields::hk_class_get_object_size(e, new_class)
    ) as u32;
    e.with_stack(0x1c, |e, writer| {
        typed_call!(FAMILY,0x00d2_74c0, crate::havok::sdk::hkbufferedstreamwriter::hk_buffered_stream_writer_hk_buffered_stream_writer_ov2(e, writer, buffer, size, 0u8));
        let mut index = 0u32;
        let mut members = typed_call!(FAMILY,0x00d4_6f00, crate::havok::reflection::hk_class_get_num_members(e, new_class));
        if members > 0 {
            loop {
                let member = typed_call!(FAMILY,0x00d4_6f20, crate::havok::reflection::hk_class_get_member(e, new_class, index as i32));
                let name = e.mem.u32(member);
                let found = typed_call!(FAMILY,0x00d4_6fe0, crate::havok::reflection::hk_class_get_member_by_name(e, old_class, name));
                if found == 0 {
                    let offset = u32::from(e.mem.u16(member + 0x12));
                    e.call(WRITER_SEEK, &args![writer, offset, 0u32]);
                    typed_call!(FAMILY,0x00d4_71c0, crate::havok::reflection::hk_class_get_default(e, new_class, index as i32, writer));
                }
                index += 1;
                members = typed_call!(FAMILY,0x00d4_6f00, crate::havok::reflection::hk_class_get_num_members(e, new_class));
                if (index as i32) >= members {
                    break;
                }
            }
        }
        e.call(WRITER_DESTRUCT, &args![writer]);
    });
}
