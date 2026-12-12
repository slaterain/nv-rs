use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const DEFAULT_SCORE: u32 = 0x0102_1f44;
#[allow(clippy::too_many_arguments)] // Preserve the parameters of the translated helper.
fn rate_body(
    e: &mut Engine,
    f: u32,
    gun: u32,
    reference: u32,
    exclude: u32,
    world: u32,
    best_score: f32,
    body: u32,
) -> Option<f32> {
    typed_call!(
        FAMILY,
        0x00c7_f690,
        crate::havok::sdk::hkvector4::set_transformed_inverse_pos(
            e,
            Ptr::new(f + 0x40),
            Ptr::new(reference),
            Ptr::new(body + 0x140)
        )
    );
    let x = e.mem.f32(f + 0x40);
    if f64::from(x) < e.mem.f64(TENTH) {
        return None;
    }
    if e.mem.f32(gun + 0x34) < x || body == exclude {
        return None;
    }
    let (y, z) = (e.mem.f32(f + 0x44).abs(), e.mem.f32(f + 0x48).abs());
    let sum = crate::native::to_float(f64::from(z) + f64::from(y));
    let mut score = crate::native::to_float(f64::from(sum) / (f64::from(x) + e.mem.f64(ONE)));
    let mass = crate::native::to_float(f64::from(typed_call!(
        FAMILY,
        0x00c8_6430,
        crate::havok::sdk::hkpmotion::hkp_motion_get_mass(e, Ptr::new(body + 0xe0))
    )));
    if e.mem.f32(gun + 0x30) < mass {
        score = crate::native::to_float(f64::from(score) + e.mem.f64(TENTH));
    }
    if best_score < score {
        return None;
    }
    let held = e.mem.i32(gun + 0x24);
    for index in 0..held {
        let list = e.mem.u32(gun + 0x20);
        if e.mem.u32(list.wrapping_add((index as u32).wrapping_mul(4))) == body {
            return None;
        }
    }
    e.mem.set_u32(f + 0xa4, 0xffff_ffff);
    e.mem.set_f32(f + 0xa0, 1.0);
    e.mem.set_u32(f + 0xb0, 0xffff_ffff);
    e.mem.set_f32(f + 0x84, 1.0);
    copy_words(e, reference + 0x30, f + 0x50, 4);
    copy_words(e, body + 0x140, f + 0x60, 4);
    e.mem.set_u32(f + 0x80, RAY_COLLECTOR_VTABLE);
    e.mem.set_u32(f + 0xe0, 0);
    e.mem.set_u32(f + 0xd0, 0);
    e.mem.set_u8(f + 0x70, 0);
    e.mem.set_u32(f + 0x74, 0);
    typed_call!(
        FAMILY,
        0x00c9_1f70,
        crate::havok::casts::world_cast_ray(e, Ptr::new(world), f + 0x50, f + 0x80)
    );
    let hit = e.mem.u32(f + 0xe0);
    if hit == 0 || hit == body + 0x10 {
        Some(score)
    } else {
        None
    }
}
const ONE: u32 = 0x0101_2070;
const RAY_COLLECTOR_VTABLE: u32 = 0x0103_4ec4;
const TENTH: u32 = 0x0101_ffa0;
fn copy_words(e: &mut Engine, from: u32, to: u32, words: u32) {
    for word in 0..words {
        let value = e.mem.u32(from.wrapping_add(4 * word));
        e.mem.set_u32(to.wrapping_add(4 * word), value);
    }
}
fn notify_listeners(e: &mut Engine, gun: u32, first: u32, second: u32) {
    let mut index = 0i32;
    while index < e.mem.i32(gun + 0x18) {
        let list = e.mem.u32(gun + 0x14);
        let listener = e.mem.u32(list.wrapping_add((index as u32).wrapping_mul(4)));
        e.vcall(listener, 0x14, &args![first, second]);
        index += 1;
    }
}
// Typed from 00e45a60
pub fn pick_body(e: &mut Engine, this: Ptr, reference: Ptr, exclude: u32, world: Ptr) -> u32 {
    let (gun, reference, world) = (this.addr(), reference.addr(), world.addr());
    e.with_stack(0x100, |e, frame| {
        let f = frame.addr();
        let mut best_score = f32::from_bits(x87_quiet_bits(e.mem.u32(DEFAULT_SCORE)));
        let mut best = 0u32;
        let mut header = world + 0x28;
        for _ in 0..2 {
            let mut outer = 0i32;
            while outer < e.mem.i32(header + 4) {
                let objects = e.mem.u32(header);
                let object = e
                    .mem
                    .u32(objects.wrapping_add((outer as u32).wrapping_mul(4)));
                let mut inner = 0i32;
                while inner < e.mem.i32(object + 0x4c) {
                    let bodies = e.mem.u32(object + 0x48);
                    let body = e
                        .mem
                        .u32(bodies.wrapping_add((inner as u32).wrapping_mul(4)));
                    if let Some(score) =
                        rate_body(e, f, gun, reference, exclude, world, best_score, body)
                    {
                        best_score = score;
                        best = body;
                    }
                    inner += 1;
                }
                outer += 1;
            }
            header = world + 0x34;
        }
        best
    })
}

// Typed from 00e46140
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn step_gun(
    e: &mut Engine,
    this: Ptr,
    step: f32,
    world: Ptr,
    body: Ptr,
    transform: Ptr,
    push: u8,
    pull: u8,
) {
    let gun = this.addr();
    e.with_stack(0x40, |e, frame| {
        let f = frame.addr();
        if push != 0 {
            e.call(0x00e4_5ee0, &args![this, transform, body, world]);
            copy_words(e, body.addr() + 0x120, f + 0x10, 4);
            notify_listeners(e, gun, f + 0x10, 0);
        } else if pull != 0 {
            if e.mem.u32(gun + 0x24) == e.mem.u32(gun + 0x2c) {
                e.call(
                    0x00e4_5fb0,
                    &args![this, transform.addr(), body.addr(), world.addr()],
                );
                copy_words(e, body.addr() + 0x120, f + 0x20, 4);
                notify_listeners(e, gun, f + 0x20, 0);
            } else {
                e.call(0x00e4_6080, &args![this, transform, body, world]);
                copy_words(e, transform.addr() + 0x30, f + 0x20, 4);
                copy_words(e, body.addr() + 0x120, f + 0x10, 4);
                notify_listeners(e, gun, f + 0x20, f + 0x10);
            }
        }
    });
    e.call(0x00e4_5c90, &args![this, step, transform, body]);
}
