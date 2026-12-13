use super::{load_vec, store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
const NEGATE_XYZ_MASK: u32 = 0x010c_4c00;
fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}

fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_u32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}

// Typed from 00d3c590
pub fn hkp_sphere_box_agent_get_penetrations(
    e: &mut Engine,
    _this: u32,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
) {
    typed_call!(
        FAMILY,
        0x00d3_c440,
        crate::havok::dispatch_ops::hkpsphereboxagent::hkp_sphere_box_agent_static_get_penetrations(
            e, a, b, c, d
        )
    );
}

// Typed from 00d3d080
pub fn hkp_symmetric_agent_linear_cast_sphere_box_agent_process_collision(
    e: &mut Engine,
    this: u32,
    a: u32,
    b: u32,
    c: u32,
    out: u32,
) {
    let saved = x87_quiet(e.mem.f32(out + 0x3030));
    let start = e.mem.u32(out);
    typed_call!(
        FAMILY,
        0x00d3_c5b0,
        crate::havok::dispatch_ops::hkpsphereboxagent::hkp_sphere_box_agent_process_collision(
            e, this, b, a, c, out
        )
    );
    let negate = load_bits(e, NEGATE_XYZ_MASK);
    let mut contact = start;
    while contact < e.mem.u32(out) {
        let normal = load_vec(e, contact + 0x10);
        let position = load_vec(e, contact);
        let moved: Vec4 = std::array::from_fn(|lane| normal[3] * normal[lane] + position[lane]);
        store_vec(e, contact, moved);
        let bits = normal.map(f32::to_bits);
        let flipped: [u32; 4] = std::array::from_fn(|lane| bits[lane] ^ negate[lane]);
        store_bits(e, contact + 0x10, flipped);
        contact = contact.wrapping_add(0x30);
    }
    let current = x87_quiet(e.mem.f32(out + 0x3030));
    if saved != current {
        let vector = load_bits(e, out + 0x3020);
        let flipped: [u32; 4] = std::array::from_fn(|lane| vector[lane] ^ negate[lane]);
        store_bits(e, out + 0x3020, flipped);
        let nibbles = e.mem.u8(out + 0x304a);
        e.mem
            .set_u8(out + 0x304a, (nibbles >> 4) | ((nibbles & 0xf) << 4));
        let second = e.mem.u8(out + 0x3049);
        let first = e.mem.u8(out + 0x3048);
        e.mem.set_u8(out + 0x3049, first);
        e.mem.set_u8(out + 0x3048, second);
        let index = u32::from(second)
            .wrapping_add(u32::from(first))
            .wrapping_sub(1);
        let other = out.wrapping_add(0x3040).wrapping_add(index.wrapping_mul(2));
        let head = e.mem.u16(out + 0x3040);
        let swapped = e.mem.u16(other);
        e.mem.set_u16(out + 0x3040, swapped);
        e.mem.set_u16(other, head);
        let both = e.mem.u8(out + 0x3048) & e.mem.u8(out + 0x3049);
        if both == 2 {
            let left = e.mem.u16(out + 0x3042);
            let right = e.mem.u16(out + 0x3044);
            e.mem.set_u16(out + 0x3042, right);
            e.mem.set_u16(out + 0x3044, left);
        }
    }
}
