use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const INTERLOCKED_EXCHANGE_ADD: u32 = 0x00fd_f1ec;
const RANDOM_SCALE: u32 = 0x0102_29b8;
const CLIMB_FACES: u32 = 0x00e2_d550;
const ORIGIN_POINT: u32 = 0x0126_7e30;
const TRIANGLE_WEIGHTS: u32 = 0x00cd_7530;
type Vec4 = [f32; 4];
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn negated(e: &Engine, vector: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        let mask = e
            .mem
            .u32(SIGN_MASK + 4 * u32::try_from(lane).expect("index fits in a game word"));
        f32::from_bits(vector[lane].to_bits() ^ mask)
    })
}
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
const SIGN_MASK: u32 = 0x010c_44d0;
// Typed from 00df9840
pub fn the_completion_adds_one_and_releases_the_semaphore(e: &mut Engine, this: Ptr) -> u32 {
    let mut eax = e.mem.u32(this.addr().wrapping_add(0x18));
    if eax != 0 {
        eax = e.call(INTERLOCKED_EXCHANGE_ADD, &args![eax, 1u32]).u32();
    }
    let semaphore = e.mem.u32(this.addr().wrapping_add(0x10));
    if semaphore != 0 {
        eax = typed_call!(FAMILY,0x00d0_43c0, crate::havok::sdk::support_91_passes_the_semaphore_and_count_on::passes_the_semaphore_and_count_on(e, Ptr::new(semaphore), 1u32));
    }
    eax
}

// Typed from 00df9880
pub fn splits_a_kind_zero_job_by_eighty_byte_entries(
    e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    source: u32,
    target: u32,
) -> u32 {
    for block in 0..8u32 {
        for word in 0..4u32 {
            let value = e.mem.u32(source + 16 * block + 4 * word);
            e.mem.set_u32(target + 16 * block + 4 * word, value);
        }
    }
    let kind = e.mem.u8(source);
    if kind != 0 && kind != 1 {
        return 0;
    }
    let step = e.mem.u32(source + 0x20);
    if (e.mem.u32(source + 0x28) as i32) <= (step as i32) {
        return 0;
    }
    e.mem.set_u32(target + 0x28, step);
    let remaining = e.mem.u32(source + 0x28).wrapping_sub(step);
    e.mem.set_u32(source + 0x28, remaining);
    if kind == 1 {
        let advanced = e.mem.u32(source + 0x24).wrapping_add(step << 6);
        e.mem.set_u32(source + 0x24, advanced);
        e.mem.set_u32(source + 0x30, 0);
    } else {
        let advanced = e
            .mem
            .u32(source + 0x24)
            .wrapping_add(step.wrapping_mul(5) << 4);
        e.mem.set_u32(source + 0x24, advanced);
    }
    1
}

// Typed from 00df9ae0
pub fn the_random_float_follows_the_seed(e: &mut Engine, seed: u32) -> f32 {
    let bits = 0x3039u32.wrapping_sub(seed.wrapping_mul(0x3e39_b193)) & 0x7fff_ffff;
    let scale: f64 = e.global(RANDOM_SCALE);
    crate::native::to_float(bits as i32 as f64 * scale)
}

// Typed from 00df9d90
pub fn the_closest_face_is_found_without_walking(
    e: &mut Engine,
    this: Ptr,
    a: Ptr,
    b: Ptr,
    c: Ptr,
) {
    let t = this.addr();
    let mut face = b.addr();
    e.with_stack(0x10, |e, weights| {
        let w = weights.addr();
        let difference = e.mem.u32(t + 0x68);
        let mut round = 0;
        loop {
            for k in 0..3u32 {
                let vertex = e.mem.u32(face + 0x10 * (k + 1));
                copy_vec(e, vertex, difference + 0x10 * k);
            }
            e.call(
                TRIANGLE_WEIGHTS,
                &args![
                    ORIGIN_POINT,
                    difference,
                    difference + 0x10,
                    difference + 0x20,
                    w
                ],
            );
            let s0 = e.mem.f32(w);
            let s1 = e.mem.f32(w + 4);
            let s2 = e.mem.f32(w + 8);
            if s0 < 0.0 || s1 < 0.0 || s2 < 0.0 {
                face = e.call(CLIMB_FACES, &args![a, face]).u32();
                round += 1;
                if round < 10 {
                    continue;
                }
            }
            break;
        }
        let first_points = e.mem.u32(t + 0x60);
        let second_points = e.mem.u32(t + 0x64);
        for k in 0..3u32 {
            let vertex = e.mem.u32(face + 0x10 * (k + 1));
            copy_vec(e, vertex + 0x10, first_points + 0x10 * k);
            copy_vec(e, vertex + 0x20, second_points + 0x10 * k);
        }
        e.mem.set_u32(t + 0x6c, 3);
        let w0 = e.mem.f32(w);
        let w1 = x87_quiet(e.mem.f32(w + 4));
        let w2 = x87_quiet(e.mem.f32(w + 8));
        let a0 = load_vec(e, first_points);
        let a1 = load_vec(e, first_points + 0x10);
        let a2 = load_vec(e, first_points + 0x20);
        let closest: Vec4 =
            std::array::from_fn(|lane| (w1 * a1[lane] + w0 * a0[lane]) + w2 * a2[lane]);
        store_vec(e, c.addr() + 0x10, closest);
        let distance = x87_quiet_bits(e.mem.u32(face + 0x40)) ^ 0x8000_0000;
        e.mem.set_u32(c.addr() + 0x20, distance);
        let normal = negated(e, load_vec(e, face));
        store_vec(e, c.addr(), normal);
    });
}
