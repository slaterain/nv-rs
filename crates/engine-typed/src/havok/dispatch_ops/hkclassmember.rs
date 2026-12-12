use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const TYPE_PROPERTIES: u32 = 0x011b_6ab0;
fn type_property(e: &Engine, kind: u32, offset: u32) -> i32 {
    i32::from(e.mem.i16(TYPE_PROPERTIES + kind.wrapping_mul(12) + offset))
}
// Typed from 00d868a0
pub fn hk_class_member_get_class_member_type_properties(_e: &mut Engine, kind: u32) -> u32 {
    TYPE_PROPERTIES.wrapping_add(kind.wrapping_mul(12))
}

// Typed from 00d86940
pub fn hk_class_member_get_cstyle_array_size(e: &mut Engine, this: Ptr) -> i32 {
    i32::from(e.mem.i16(this.addr() + 0xe))
}

// Typed from 00d86a90
pub fn hk_class_member_get_alignment(e: &mut Engine, this: Ptr) -> i32 {
    visit_hk_class_member_get_alignment(e, this)
}

fn visit_hk_class_member_get_alignment(e: &mut Engine, this: Ptr) -> i32 {
    let t = this.addr();
    let mut kind = u32::from(e.mem.u8(t + 0xc));
    if kind == 0x18 || kind == 0x1f {
        kind = u32::from(e.mem.u8(t + 0xd));
    }
    let mut alignment = if kind == 0x19 {
        let mut largest = (kind - 0x18) as i32;
        let mut index = 0i32;
        let class = e.mem.u32(t + 4);
        if typed_call!(
            FAMILY,
            0x00d4_6f00,
            crate::havok::reflection::hk_class_get_num_members(e, Ptr::new(class))
        ) > 0
        {
            loop {
                let class = e.mem.u32(t + 4);
                let member = typed_call!(
                    FAMILY,
                    0x00d4_6f20,
                    crate::havok::reflection::hk_class_get_member(e, Ptr::new(class), index)
                );
                if visit_hk_class_member_get_alignment(e, Ptr::new(member)) > largest {
                    largest = visit_hk_class_member_get_alignment(e, Ptr::new(member));
                }
                let class = e.mem.u32(t + 4);
                index = index.wrapping_add(1);
                if index
                    >= typed_call!(
                        FAMILY,
                        0x00d4_6f00,
                        crate::havok::reflection::hk_class_get_num_members(e, Ptr::new(class))
                    )
                {
                    break;
                }
            }
        }
        largest
    } else {
        type_property(e, kind, 0xa)
    };
    let flags = u32::from(e.mem.u16(t + 0x10));
    if flags & 0x180 != 0 {
        let raised = i32::from((flags >> 8) & 1 != 0) * 8 + 8;
        if raised > alignment {
            alignment = raised;
        }
    }
    alignment
}

// Typed from 00d86b30
pub fn simple_accessors_read_their_fields(e: &mut Engine, this: Ptr) -> u32 {
    u32::from(e.mem.u8(this.addr() + 0xd))
}
