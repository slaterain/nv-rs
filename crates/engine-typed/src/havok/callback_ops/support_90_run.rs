use super::{load_vec, store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const FILL_LOCAL: u32 = 0x00c7_4ac0;
const LENGTH_FLAG: u32 = 0x00ce_1500;
fn copy_float(e: &mut Engine, from: u32, to: u32) {
    let bits = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn addps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] + b[lane])
}
fn mulps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] * b[lane])
}
fn splat(value: f32) -> Vec4 {
    [value; 4]
}
fn subps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] - b[lane])
}

type Vec4 = [f32; 4];

// Typed from 00cf2180
pub fn run(e: &mut Engine, position: Ptr, first: Ptr, second: Ptr, state: Ptr) {
    let block = state.addr();
    copy_vector(e, block + 0x50, block + 0x40);
    copy_vector(e, block + 0x70, block + 0x60);
    copy_vector(e, first.addr(), block + 0x50);
    copy_vector(e, second.addr(), block + 0x70);
    e.with_stack(0x10, |e, local| {
        e.call(FILL_LOCAL, &args![local, second, block + 0x60]);
        let scalar = f64::from(typed_call!(
            FAMILY,
            0x00c7_4c20,
            crate::havok::maths::quaternion_angle(e, local)
        ));
        let scalar_bits = store_float(scalar);
        let vector = e.with_stack(4, |e, flag| {
            let reply = e.call(LENGTH_FLAG, &args![local, flag]).u32();
            if e.mem.u8(reply) != 0 {
                e.with_stack(0x10, |e, made| {
                    typed_call!(
                        FAMILY,
                        0x00c7_4c90,
                        crate::havok::keyframe::quaternion_axis(e, local, made)
                    );
                    load_vec(e, made.addr())
                })
            } else {
                [0.0; 4]
            }
        });
        let scaled = mulps(splat(f32::from_bits(scalar_bits)), vector);
        store_vec(e, block + 0x90, scaled);
        e.mem.set_u32(block + 0x9c, x87_quiet_bits(scalar_bits));
    });
    copy_float(e, position.addr(), block + 0x4c);
    copy_float(e, position.addr() + 0xc, block + 0x5c);
    typed_call!(
        FAMILY,
        0x00cb_2d90,
        crate::havok::maths::rotation_from_quaternion(e, state, Ptr::new(block + 0x70))
    );
    let offset = load_vec(e, block + 0x80);
    let rows = [
        load_vec(e, block + 0x10),
        load_vec(e, block),
        load_vec(e, block + 0x20),
    ];
    let sum = addps(
        mulps(splat(offset[1]), rows[0]),
        mulps(splat(offset[0]), rows[1]),
    );
    let sum = addps(sum, mulps(splat(offset[2]), rows[2]));
    let base = load_vec(e, block + 0x50);
    store_vec(e, block + 0x30, subps(base, sum));
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
