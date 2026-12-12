use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BLEND: u32 = 0x0103_0ff0;
const FOUR_TENTHS: u32 = 0x0102_90c0;
const ONES: u32 = 0x010e_c7f0;
const TOLERANCE: u32 = 0x0101_7d00;
fn all_within(e: &Engine, difference: [f32; 4], tolerance: f32) -> bool {
    difference.iter().enumerate().all(|(lane, value)| {
        let mask = e
            .mem
            .u32(ABS_MASK + 4 * u32::try_from(lane).expect("index fits in a game word"));
        f32::from_bits(value.to_bits() & mask) <= tolerance
    })
}
const ABS_MASK: u32 = 0x0101_7d10;
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
type Vec4 = [f32; 4];
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
fn load_vec(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(address + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn store_vec(e: &mut Engine, address: u32, vector: Vec4) {
    for (lane, value) in vector.into_iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}
fn sum3(lanes: Vec4) -> f32 {
    lanes[2] + (lanes[1] + lanes[0])
}
const HUNDREDTH: u32 = 0x0101_6408;
const RELEASE_REFERENCE: u32 = 0x00c9_05b0;
const SET_BODY_FLOAT: u32 = 0x00ca_88e0;
const HALF_DOUBLE: u32 = 0x0101_1588;
fn apply_impulse(e: &mut Engine, body: u32, vector: [f32; 4]) {
    e.with_stack(0x10, |e, frame| {
        store_vec(e, frame.addr(), vector);
        typed_call!(
            FAMILY,
            0x00c9_c1d0,
            crate::havok::bodies::activate(e, Ptr::new(body))
        );
        e.vcall(body + 0xe0, 0x4c, &args![frame.addr()]);
    });
}
const ADD_REFERENCE: u32 = 0x00c9_0510;
const HUNDRED: u32 = 0x0101_7a40;
const ONE: u32 = 0x0101_2070;
const NAME_TEXT: u32 = 0x010e_c080;
const STRING_ASSIGN: u32 = 0x00cb_0c10;
const VTABLE: u32 = 0x010e_c090;
const ZERO: u32 = 0x0101_1d78;
// Typed from 00e45c90
pub fn step_targets_move_a_held_body_toward_its_slot(
    e: &mut Engine,
    this: Ptr,
    step: f32,
    transform: Ptr,
    body: Ptr,
) {
    let (gun, transform, body) = (this.addr(), transform.addr(), body.addr());
    if e.mem.i32(gun + 0x24) <= 0 {
        return;
    }
    let inverse = crate::native::to_float(e.mem.f64(FOUR_TENTHS) / f64::from(step));
    let tolerance = e.mem.f32(TOLERANCE);
    e.with_stack(0x80, |e, frame| {
        let f = frame.addr();
        let mut index = 0i32;
        while index < e.mem.i32(gun + 0x24) {
            let origin = load_vec(e, gun + 0x40);
            let spacing = load_vec(e, gun + 0x50);
            let point = add_lanes(mul([index as f32; 4], spacing), origin);
            store_vec(e, f + 0x40, point);
            typed_call!(
                FAMILY,
                0x00c7_f640,
                crate::havok::maths::set_transformed_pos(
                    e,
                    Ptr::new(f + 0x50),
                    Ptr::new(transform),
                    Ptr::new(f + 0x40)
                )
            );
            let list = e.mem.u32(gun + 0x20);
            let entity = e.mem.u32(list.wrapping_add((index as u32).wrapping_mul(4)));
            let velocity = load_vec(e, entity + 0x1b0);
            let blend = e.mem.f32(BLEND);
            let ones = load_vec(e, ONES);
            let mixed = add_lanes(
                mul(sub(ones, [blend; 4]), velocity),
                mul(load_vec(e, body + 0x1b0), [blend; 4]),
            );
            let toward = sub(load_vec(e, f + 0x50), load_vec(e, entity + 0x140));
            let wanted = add_lanes(mul(toward, [inverse; 4]), mixed);
            store_vec(e, f + 0x20, wanted);
            let current = load_vec(e, entity + 0x1b0);
            if !all_within(e, sub(wanted, current), tolerance) {
                typed_call!(
                    FAMILY,
                    0x00c9_c1d0,
                    crate::havok::bodies::activate(e, Ptr::new(entity))
                );
                e.vcall(entity + 0xe0, 0x40, &args![f + 0x20]);
            }
            let spin = mul([blend; 4], load_vec(e, entity + 0x1c0));
            let squared = sum3(mul(spin, spin));
            store_vec(e, f + 0x60, spin);
            if 1.0 < squared {
                let current = load_vec(e, entity + 0x1c0);
                if !all_within(e, sub(spin, current), tolerance) {
                    typed_call!(
                        FAMILY,
                        0x00c9_c1d0,
                        crate::havok::bodies::activate(e, Ptr::new(entity))
                    );
                    e.vcall(entity + 0xe0, 0x44, &args![f + 0x60]);
                }
            }
            index += 1;
        }
    });
}

// Typed from 00e45e60
pub fn release_slot_removes_a_held_body_and_scales_its_float(
    e: &mut Engine,
    this: Ptr,
    index: i32,
) -> u32 {
    let gun = this.addr();
    let list = e.mem.u32(gun + 0x20);
    let start = list.wrapping_add((index as u32).wrapping_mul(4));
    let body = e.mem.u32(start);
    let count = e.mem.i32(gun + 0x24).wrapping_sub(1);
    e.mem.set_u32(gun + 0x24, count as u32);
    let bytes = count.wrapping_sub(index).wrapping_mul(4);
    if bytes > 0 {
        let moves = ((bytes - 1) as u32 >> 2) + 1;
        for step in 0..moves {
            let word = e.mem.u32(start.wrapping_add(4 + 4 * step));
            e.mem.set_u32(start.wrapping_add(4 * step), word);
        }
    }
    let scaled = crate::native::to_float(f64::from(e.mem.f32(body + 0x1ac)) * e.mem.f64(HUNDREDTH));
    e.call(SET_BODY_FLOAT, &args![body, x87_quiet(scaled).to_bits()]);
    e.call(RELEASE_REFERENCE, &args![body]);
    body
}

// Typed from 00e45ee0
pub fn gravity_gun_push(e: &mut Engine, this: Ptr, transform: Ptr, body: Ptr, world: Ptr) {
    let gun = this.addr();
    if e.mem.u32(gun + 0x24) != 0 {
        let held = typed_call!(FAMILY,0x00e4_5e60, crate::havok::movement_ops::hkpgravitygun::release_slot_removes_a_held_body_and_scales_its_float(e, this, 0i32));
        let impulse = e.mem.f32(gun + 0x3c);
        let scaled = mul([impulse; 4], load_vec(e, transform.addr()));
        let velocity = load_vec(e, body.addr() + 0x1b0);
        e.with_stack(0x20, |e, frame| {
            let vector = frame.addr();
            store_vec(e, vector, scaled);
            let lifted =
                crate::native::to_float(f64::from(e.mem.f32(vector + 4)) + e.mem.f64(HALF_DOUBLE));
            e.mem.set_f32(vector + 4, lifted);
            let total = add_lanes(velocity, load_vec(e, vector));
            store_vec(e, vector, total);
            typed_call!(
                FAMILY,
                0x0056_16d0,
                crate::havok::keyframe::rigid_set_linear_velocity(
                    e,
                    Ptr::new(held),
                    Ptr::new(vector)
                )
            );
        });
        e.mem.set_u8(held + 0x2a, 6);
        return;
    }
    let picked = typed_call!(
        FAMILY,
        0x00e4_5a60,
        crate::havok::agent_ops::hkpgravitygun::pick_body(e, this, transform, body.addr(), world)
    );
    if picked != 0 {
        let factor = e.mem.f32(gun + 0x38);
        apply_impulse(e, picked, mul([factor; 4], load_vec(e, transform.addr())));
    }
}

// Typed from 00e45fb0
pub fn release_first_only_acts_on_a_held_body(
    e: &mut Engine,
    this: Ptr,
    _a: u32,
    _b: u32,
    _c: u32,
) {
    if e.mem.u32(this.addr() + 0x24) != 0 {
        typed_call!(FAMILY,0x00e4_5e60, crate::havok::movement_ops::hkpgravitygun::release_slot_removes_a_held_body_and_scales_its_float(e, this, 0i32));
    }
}

// Typed from 00e45fc0
pub fn reset(e: &mut Engine, this: Ptr, _unused: u32) {
    let gun = this.addr();
    let mut index = 0i32;
    while index < e.mem.i32(gun + 0x24) {
        let list = e.mem.u32(gun + 0x20);
        let body = e.mem.u32(list.wrapping_add((index as u32).wrapping_mul(4)));
        e.call(RELEASE_REFERENCE, &args![body]);
        index += 1;
    }
    e.mem.set_u32(gun + 0x24, 0);
}

// Typed from 00e46000
pub fn take_object(e: &mut Engine, this: Ptr, body: u32) {
    let list = this.addr() + 0x20;
    e.call(ADD_REFERENCE, &args![body]);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(list + 8) & 0x3fff_ffff;
    if e.mem.u32(list + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(list), 4u32 as i32)
        );
    }
    let data = e.mem.u32(list);
    let size = e.mem.u32(list + 4);
    e.mem.set_u32(data.wrapping_add(size.wrapping_mul(4)), body);
    let size = e.mem.u32(list + 4).wrapping_add(1);
    e.mem.set_u32(list + 4, size);
    let scaled = crate::native::to_float(f64::from(e.mem.f32(body + 0x1ac)) * e.mem.f64(HUNDRED));
    e.call(SET_BODY_FLOAT, &args![body, x87_quiet(scaled).to_bits()]);
}

// Typed from 00e46080
pub fn gravity_gun_pull(e: &mut Engine, this: Ptr, transform: Ptr, body: Ptr, world: Ptr) {
    let gun = this.addr();
    let picked = typed_call!(
        FAMILY,
        0x00e4_5a60,
        crate::havok::agent_ops::hkpgravitygun::pick_body(e, this, transform, body.addr(), world)
    );
    if picked == 0 {
        return;
    }
    let product = f64::from(e.mem.f32(gun + 0x30)) * f64::from(e.mem.f32(picked + 0x1ac));
    let light = product < e.mem.f64(ONE);
    if !light && e.mem.i32(gun + 0x24) < e.mem.i32(gun + 0x2c) {
        typed_call!(
            FAMILY,
            0x00e4_6000,
            crate::havok::movement_ops::hkpgravitygun::take_object(e, this, picked)
        );
        return;
    }
    let factor = -e.mem.f32(gun + 0x38);
    apply_impulse(e, picked, mul([factor; 4], load_vec(e, transform.addr())));
}

// Typed from 00e46260
pub fn hkp_gravity_gun(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    typed_call!(
        FAMILY,
        0x00e4_6660,
        crate::havok::scene_ops::hkpfirstpersongun::hkp_first_person_gun_constructor(
            e,
            Ptr::new(t)
        )
    );
    e.mem.set_u32(t, VTABLE);
    e.mem.set_u32(t + 0x28, 0x8000_0000);
    e.mem.set_u32(t + 0x20, 0);
    e.mem.set_u32(t + 0x24, 0);
    for (source, field) in [
        (0x0102_226c, 0x30),
        (0x0101_b268, 0x34),
        (0x0101_6410, 0x38),
        (0x0101_b268, 0x3c),
    ] {
        let bits = x87_quiet_bits(e.mem.u32(source));
        e.mem.set_u32(t + field, bits);
    }
    e.mem.set_u32(t + 0x2c, 10);
    e.mem.set_u8(t + 8, 3);
    e.call(STRING_ASSIGN, &args![t + 0xc, NAME_TEXT]);
    let zero = e.mem.u32(ZERO);
    for (field, lanes) in [
        (0x40, [0x0101_84f4, 0x0101_8180]),
        (0x50, [ZERO, 0x0101_2068]),
    ] {
        let words = [e.mem.u32(lanes[0]), e.mem.u32(lanes[1]), zero, zero];
        for (lane, word) in words.into_iter().enumerate() {
            e.mem.set_u32(
                t + field + 4 * u32::try_from(lane).expect("index fits in a game word"),
                word,
            );
        }
    }
    this
}

// Typed from 00e46300
pub fn flagged_constructor_sets_the_mode_byte_only_with_the_flag(
    e: &mut Engine,
    this: Ptr,
    flag: u32,
) -> Ptr {
    let t = this.addr();
    typed_call!(FAMILY,0x00e4_66a0, crate::havok::scene_ops::hkpfirstpersongun::flagged_constructor_clears_the_byte_only_with_a_flag(e, Ptr::new(t), flag));
    e.mem.set_u32(t, VTABLE);
    e.mem.set_u32(t + 0x20, 0);
    e.mem.set_u32(t + 0x24, 0);
    e.mem.set_u32(t + 0x28, 0x8000_0000);
    if flag != 0 {
        e.mem.set_u8(t + 8, 3);
    }
    this
}

// Typed from 00e46340
pub fn deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    let t = this.addr();
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.i32(t + 0x28);
    e.mem.set_u32(t + 0x24, 0);
    if capacity >= 0 {
        let block = e.mem.u32(t + 0x20);
        e.vcall(
            allocator,
            0x10,
            &args![block, (capacity as u32 & 0x3fff_ffff) << 2],
        );
    }
    e.mem.set_u32(t + 0x20, 0);
    e.mem.set_u32(t + 0x28, 0x8000_0000);
    typed_call!(
        FAMILY,
        0x00e4_66e0,
        crate::havok::scene_ops::hkpfirstpersongun::hkp_first_person_gun_destructor(e, Ptr::new(t))
    );
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let size = u32::from(e.mem.u16(t + 4));
        e.vcall(allocator, 8, &args![t, size]);
    }
    this
}
