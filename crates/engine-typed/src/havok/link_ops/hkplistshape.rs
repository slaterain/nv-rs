use super::layouts::HkpListShape;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ARRAY_FINISH: u32 = 0x00c9_0670;
const SHAPE_BASE_CONSTRUCTOR: u32 = 0x00d2_1410;
// Typed from 00cf54d0
pub fn hkp_list_shape_set_shapes(
    e: &mut Engine,
    this: Ptr<HkpListShape>,
    shapes: Ptr,
    count: i32,
    filter_infos: Ptr,
    flag: u32,
) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let array = this.addr() + 0x18;
    let capacity = (e.get(this, HkpListShape::m_childInfoCapacityAndFlags) & 0x3fff_ffff) as i32;
    if capacity < count {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = doubled.max(count);
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                wanted,
                0x10u32 as i32
            )
        );
    }
    e.mem.set_u32(array + 4, count as u32);
    if count > 0 {
        let mut source = shapes.addr();
        let mut offset = 0u32;
        for _ in 0..count {
            let shape = e.mem.u32(source);
            if shape != 0 {
                let entry = e.mem.u32(array).wrapping_add(offset);
                e.mem.set_u32(entry, shape);
                let filter = if filter_infos.addr() != 0 {
                    e.mem.u32(
                        filter_infos
                            .addr()
                            .wrapping_add(source.wrapping_sub(shapes.addr())),
                    )
                } else {
                    0
                };
                e.mem.set_u32(entry + 4, filter);
                e.mem.set_u32(entry + 0xc, count as u32);
                e.mem.set_u32(entry + 8, 0);
            }
            source = source.wrapping_add(4);
            offset = offset.wrapping_add(0x10);
        }
    }
    if flag == 1 {
        let size = e.mem.u32(this.addr() + 0x1c);
        let data = e.mem.u32(array);
        e.call(ARRAY_FINISH, &args![data, size, 0x10u32]);
    }
    e.call(0x00cf_5420, &args![this]);
}

// Typed from 00cf5640
pub fn hkp_list_shape_constructor(
    e: &mut Engine,
    this: Ptr<HkpListShape>,
    shapes: Ptr,
    count: i32,
    flag: u32,
) -> Ptr<HkpListShape> {
    let me = this.addr();
    e.call(SHAPE_BASE_CONSTRUCTOR, &args![this, 9u32, 0u32]);
    e.mem.set_u32(me, 0x010c_c3d8);
    e.mem.set_u32(me + 0x10, 0x010c_c3b8);
    let array = me + 0x18;
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < 4 {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = doubled.max(4);
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                wanted,
                0x10u32 as i32
            )
        );
    }
    typed_call!(
        FAMILY,
        0x00cf_54d0,
        crate::havok::link_ops::hkplistshape::hkp_list_shape_set_shapes(
            e,
            this.cast(),
            shapes,
            count,
            Ptr::NULL,
            flag
        )
    );
    for word in 0..8 {
        e.mem.set_u32(me + 0x50 + 4 * word, 0xffff_ffff);
    }
    e.mem.set_u16(me + 0x26, 0);
    e.mem.set_u16(me + 0x24, 0);
    this
}
