use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_SHAPE_VTABLE: u32 = 0x0103_05a8;
const CYLINDER_VTABLE: u32 = 0x010d_0f1c;
const TYPE_FINAL: u32 = 2;
const TYPE_INTERIM: u32 = 0x12;
fn settle_index_offset(e: &mut Engine) {
    let current: f32 = e.global(INDEX_OFFSET);
    if 0.0 > current {
        let found = typed_call!(FAMILY,0x00d5_71d0, crate::havok::dispatch_ops::hkpcylindershape::the_search_stops_at_the_first_step_that_rounds_to_one(e));
        e.set_global(
            INDEX_OFFSET,
            crate::native::to_float(1.0 - f64::from(found)),
        );
    }
}
const INDEX_OFFSET: u32 = 0x011b_5be8;
// Typed from 00d57b20
pub fn loaded_object_constructor_only_settles_the_constant_when_asked(
    e: &mut Engine,
    this: Ptr,
    flag: u32,
) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me, BASE_SHAPE_VTABLE);
    if flag != 0 {
        e.mem.set_u32(me + 0xc, 0);
    }
    e.mem.set_u32(me + 0xc, TYPE_INTERIM);
    e.mem.set_u32(me, CYLINDER_VTABLE);
    if flag != 0 {
        settle_index_offset(e);
    }
    e.mem.set_u32(me + 0xc, TYPE_FINAL);
    this
}
