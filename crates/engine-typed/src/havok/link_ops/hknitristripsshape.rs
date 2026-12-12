use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ARRAY_VTABLE: u32 = 0x010c_7600;
const BOX_FOURTH_LANE: u32 = 0x0101_1d78;
const BOX_START_HIGH: u32 = 0x0104_e148;
const BOX_START_LOW: u32 = 0x0104_da48;
const CONTAINER_VTABLE: u32 = 0x010c_75a4;
const SHAPE_BASE_CONSTRUCT: u32 = 0x00d2_1410;
const SHAPE_VTABLE: u32 = 0x010c_75c4;
// Typed from 00ca4bc0
pub fn hk_ni_tri_strips_shape_hk_ni_tri_strips_shape(e: &mut Engine, this: u32, info: u32) -> u32 {
    e.call(SHAPE_BASE_CONSTRUCT, &args![this, 0x1eu32, 3u32]);
    e.mem.set_u32(this, SHAPE_VTABLE);
    e.mem.set_u32(this + 0x10, CONTAINER_VTABLE);
    let float = x87_quiet_bits(e.mem.u32(info + 4));
    e.mem.set_u32(this + 0x90, float);
    let array = this + 0x94;
    for offset in [8, 0xc, 0x10, 4] {
        e.mem.set_u32(array + offset, 0);
    }
    e.mem.set_u32(array + 0x14, 1);
    e.mem.set_u32(array, ARRAY_VTABLE);
    let float = x87_quiet_bits(e.mem.u32(info + 4));
    e.mem.set_u32(this + 0x90, float);
    for lane in 0..4 {
        let value = e.mem.u32(info + 0x20 + 4 * lane);
        e.mem.set_u32(this + 0x80 + 4 * lane, value);
    }
    let mut index = 0i32;
    while index < e.mem.i32(info + 0x14) {
        let entry = e.mem.u32(info + 0xc).wrapping_add(index as u32 * 8);
        let used = e.mem.u32(array + 0xc);
        if used >= e.mem.u32(array + 8) {
            let step = e.mem.u32(array + 0x14);
            typed_call!(FAMILY,0x00ca_47f0, crate::havok::service_ops::hknitristripsshape::ni_t_large_array_hk_ni_tri_strips_data_set_size(e, array, step.wrapping_add(used)));
        }
        typed_call!(FAMILY,0x00ca_49a0, crate::havok::service_ops::hknitristripsshape::ni_t_large_array_hk_ni_tri_strips_data_set_at(e, array, used, entry));
        index += 1;
    }
    let low = e.mem.u32(BOX_START_LOW);
    let high = e.mem.u32(BOX_START_HIGH);
    let fourth = e.mem.u32(BOX_FOURTH_LANE);
    for (offset, value) in [(0x60, low), (0x70, high)] {
        for lane in 0..3 {
            e.mem.set_u32(this + offset + 4 * lane, value);
        }
        e.mem.set_u32(this + offset + 12, fourth);
    }
    e.mem.set_u8(this + 0x14, 1);
    this
}
