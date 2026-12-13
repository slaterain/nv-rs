use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LAYOUT_CONSTRUCT: u32 = 0x00dc_1670;
const MAP_DESTRUCT: u32 = 0x00a2_9680;
// Typed from 00dc1230
pub fn the_map_starts_as_zero_zero_minus_one(e: &mut Engine, classes: Ptr, extra: u32) {
    typed_call!(
        FAMILY,
        0x00e0_4d90,
        crate::havok::records::update_class_list(e, classes, extra)
    );
    e.with_stack(0x10, |e, frame| {
        let layout = frame.addr();
        let map = frame.addr() + 4;
        e.call(LAYOUT_CONSTRUCT, &args![layout]);
        e.mem.set_u32(map, 0);
        e.mem.set_u32(map + 4, 0);
        e.mem.set_u32(map + 8, 0xffff_ffff);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00cb_1fe0,
            crate::havok::group_ops::hkmap::hk_map_base_u32_reserve(
                e,
                Ptr::new(map),
                Ptr::new(allocator),
                0u32 as i32
            )
        );
        let mut index = 0u32;
        let mut class = e.mem.u32(classes.addr());
        while class != 0 {
            typed_call!(
                FAMILY,
                0x00dc_1bb0,
                crate::havok::callback_ops::support_98_run::run(e, layout, class, map, 1u32)
            );
            class = e.mem.u32(classes.addr().wrapping_add(4 * (index + 1)));
            index += 1;
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00cb_1a90,
            crate::havok::group_ops::hkmap::hk_map_base_u32_clear_and_deallocate(
                e,
                Ptr::new(map),
                Ptr::new(allocator)
            )
        );
        e.call(MAP_DESTRUCT, &args![map]);
    });
}
