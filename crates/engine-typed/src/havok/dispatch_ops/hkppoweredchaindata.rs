use super::{load_bits, load_vec, shufps, store_bits, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
fn cross_yzx(a: Vec4, b: Vec4) -> Vec4 {
    let plus = zip_with(shufps(a, a, 0xc9), shufps(b, b, 0xd2), |x, y| x * y);
    let minus = zip_with(shufps(a, a, 0xd2), shufps(b, b, 0xc9), |x, y| x * y);
    zip_with(plus, minus, |x, y| x - y)
}
const SIGN_MASK: u32 = 0x010c_44d0;

const POWERED_CHAIN_VTABLE: u32 = 0x010e_b9d4;
const BASE_VTABLE: u32 = 0x0102_e388;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const DONT_DEALLOCATE: u32 = 0x8000_0000;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00e3b680
pub fn quaternion_difference_flips_when_the_dot_product_is_negative(
    e: &mut Engine,
    a: u32,
    b: u32,
    out: u32,
) {
    let cross = cross_yzx(load_vec(e, b), load_vec(e, a));
    store_vec(e, out, cross);
    let a_vec = load_vec(e, a);
    let b_vec = load_vec(e, b);
    let with_w = zip_with(
        zip_with([a_vec[3]; 4], b_vec, |x, y| x * y),
        cross,
        |x, y| x + y,
    );
    store_vec(e, out, with_w);
    let b_vec = load_vec(e, b);
    let a_vec = load_vec(e, a);
    let scaled = zip_with([b_vec[3]; 4], a_vec, |x, y| x * y);
    let diff = zip_with(with_w, scaled, |x, y| x - y);
    let doubled = zip_with(diff, diff, |x, y| x + y);
    store_vec(e, out, doubled);
    let a_vec = load_vec(e, a);
    let b_vec = load_vec(e, b);
    let product = zip_with(b_vec, a_vec, |x, y| x * y);
    let pairs = zip_with(shufps(product, product, 0x4e), product, |x, y| x + y);
    let dot = zip_with(shufps(pairs, pairs, 0xb1), pairs, |x, y| x + y)[0];
    if dot.is_sign_negative() {
        let mask = load_bits(e, SIGN_MASK);
        let flipped = std::array::from_fn(|lane| doubled[lane].to_bits() ^ mask[lane]);
        store_bits(e, out, flipped);
    }
}

// Typed from 00e3b960
pub fn flag_constructor_initialises_the_atom_twice_only_when_the_flag_is_set(
    e: &mut Engine,
    this: Ptr,
    flag: u32,
) -> Ptr {
    let data = this.addr();
    e.mem.set_u32(data, POWERED_CHAIN_VTABLE);
    let atom = data + 0xc;
    if flag != 0 {
        let word = e.mem.u32(atom + 8);
        typed_call!(
            FAMILY,
            0x00d2_1ce0,
            crate::havok::dispatch_ops::hkpconstraintatom::hkp_bridge_constraint_atom_init(
                e,
                Ptr::new(atom),
                Ptr::new(word)
            )
        );
        if flag != 0 {
            typed_call!(
                FAMILY,
                0x00d2_1ce0,
                crate::havok::dispatch_ops::hkpconstraintatom::hkp_bridge_constraint_atom_init(
                    e,
                    Ptr::new(atom),
                    Ptr::new(data)
                )
            );
        }
    }
    this
}

// Typed from 00e3b9a0
pub fn destructor_releases_every_motor_and_frees_the_array(e: &mut Engine, this: Ptr) {
    let data = this.addr();
    e.mem.set_u32(data, POWERED_CHAIN_VTABLE);
    let mut link: i32 = 0;
    while link < e.mem.i32(data + 0x1c) {
        for motor in 0..3u32 {
            let slot = e
                .mem
                .u32(data + 0x18)
                .wrapping_add((link as u32).wrapping_mul(0x50))
                .wrapping_add(0x40 + 4 * motor);
            let object = e.mem.u32(slot);
            if object != 0 {
                e.call(REMOVE_REFERENCE, &args![object]);
            }
        }
        link += 1;
    }
    let allocator = allocator(e);
    let flags = e.mem.u32(data + 0x20);
    e.mem.set_u32(data + 0x1c, 0);
    if flags & DONT_DEALLOCATE == 0 {
        let array = e.mem.u32(data + 0x18);
        let bytes = (flags & CAPACITY_MASK).wrapping_mul(0x50);
        e.vcall(allocator, 0x10, &args![array, bytes]);
    }
    e.mem.set_u32(data + 0x18, 0);
    e.mem.set_u32(data + 0x20, DONT_DEALLOCATE);
    e.mem.set_u32(data, BASE_VTABLE);
}
