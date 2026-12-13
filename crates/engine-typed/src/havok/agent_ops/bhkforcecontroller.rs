use engine_core::prelude::*;
const CONTROLLER_RTTI: u32 = 0x0126_83f4;
const FIND_CONTROLLER: u32 = 0x00a5_c570;
const STORED_LIMIT: u32 = 0x0101_df44;
fn create_controller(e: &mut Engine) -> u32 {
    let controller = aligned_allocate(e, 0x70);
    e.call(BASE_CONSTRUCT, &args![controller]);
    e.mem.set_u32(controller, CONTROLLER_VTABLE);
    for lane in 0..4 {
        let word = e.mem.u32(DEFAULT_VECTOR + 4 * lane);
        e.mem.set_u32(controller + 0x40 + 4 * lane, word);
    }
    e.mem.set_u32(controller + 0x50, 0);
    controller
}
fn finish_controller(e: &mut Engine, controller: u32, limit: f32, force: [f32; 4]) {
    e.mem.set_f32(controller + 0x14, 0.0);
    e.mem.set_f32(controller + 0x18, limit);
    let flags = e.mem.u16(controller + 8);
    e.mem.set_u16(controller + 8, (flags & 0xfff5) | 5);
    e.mem.set_f32(controller + 0x10, 0.0);
    e.mem.set_f32(controller + 0xc, 1.0);
    for (lane, value) in force.iter().enumerate() {
        e.mem.set_f32(
            controller + 0x40 + 4 * u32::try_from(lane).expect("index fits in a game word"),
            *value,
        );
    }
    let step = x87_quiet(e.mem.f32(STORED_STEP));
    e.vcall(controller, 0x8c, &args![step]);
}
fn force_vector(
    e: &mut Engine,
    node: u32,
    input: [f32; 4],
    scaled_vector: fn(f32, f32, f32) -> f32,
) -> [f32; 4] {
    let cast = if node == 0 {
        0
    } else {
        e.call(IS_KIND_OF, &args![node, FORCE_TARGET_RTTI]).u32()
    };
    if cast == 0 {
        return input;
    }
    let holder = e.mem.u32(cast + 0x10);
    if holder == 0 {
        return input;
    }
    let magnitude = x87_quiet(e.call(GET_MAGNITUDE, &args![holder]).f32());
    let factor = x87_quiet(e.mem.f32(MAGNITUDE_FACTOR));
    let source = e.mem.u32(holder + 8);
    let scaled = crate::native::to_float(f64::from(factor) * f64::from(magnitude));
    let speed_source = x87_quiet(e.mem.f32(source + 0x194));
    let speed = crate::native::to_float(f64::from(speed_source) * e.mem.f64(SPEED_FACTOR));
    let mut out = [0.0; 4];
    for (lane, value) in input.iter().enumerate() {
        out[lane] = scaled_vector(scaled, speed, *value);
    }
    out
}
const BASE_CONSTRUCT: u32 = 0x00a6_d220;
const CONTROLLER_VTABLE: u32 = 0x010c_8a2c;
const DEFAULT_VECTOR: u32 = 0x0126_7e30;
const FORCE_TARGET_RTTI: u32 = 0x0120_43f8;
const GET_MAGNITUDE: u32 = 0x0062_ab20;
const IS_KIND_OF: u32 = 0x0065_3290;
const MAGNITUDE_FACTOR: u32 = 0x011b_1d3c;
const SPEED_FACTOR: u32 = 0x0101_de30;
const STORED_STEP: u32 = 0x0101_5f5c;
fn aligned_allocate(e: &mut Engine, size: u32) -> u32 {
    let block = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, size])
        .u32();
    let distance = 0x10 - (block.to_le_bytes()[0] & 0xf);
    let aligned = block.wrapping_add(u32::from(distance));
    e.mem.set_u8(aligned.wrapping_sub(1), distance);
    aligned
}
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
// Typed from 00cb9320
pub fn first_add_force_creates_a_controller_and_stores_the_scaled_vector(
    e: &mut Engine,
    node: u32,
    vector: u32,
    target: u32,
) {
    let target = if target == 0 { node } else { target };
    let mut controller = e
        .call(FIND_CONTROLLER, &args![target, CONTROLLER_RTTI])
        .u32();
    if controller == 0 {
        controller = create_controller(e);
        e.vcall(controller, 0x98, &args![target]);
    }
    let cast_node = e.mem.u32(target + 0x1c);
    let mut input = [0.0; 4];
    for (lane, value) in input.iter_mut().enumerate() {
        *value = e
            .mem
            .f32(vector + 4 * u32::try_from(lane).expect("index fits in a game word"));
    }
    let force = force_vector(e, cast_node, input, |m, s, l| {
        let t = m * l;
        s * t + t
    });
    let limit = x87_quiet(e.mem.f32(STORED_LIMIT));
    finish_controller(e, controller, limit, force);
}

// Typed from 00cb94a0
pub fn second_add_force_uses_the_other_lane_formula_and_the_limit_argument(
    e: &mut Engine,
    node: u32,
    vector: u32,
    limit: f32,
) {
    let (word, saved) = enter_scope(e);
    let mut controller = e.call(FIND_CONTROLLER, &args![node, CONTROLLER_RTTI]).u32();
    if controller == 0 {
        controller = create_controller(e);
        e.vcall(controller, 0x98, &args![node]);
    }
    let cast_node = e.mem.u32(node + 0x1c);
    let mut input = [0.0; 4];
    for (lane, value) in input.iter_mut().enumerate() {
        *value = e
            .mem
            .f32(vector + 4 * u32::try_from(lane).expect("index fits in a game word"));
    }
    let force = force_vector(e, cast_node, input, |m, s, l| s * l + m * l);
    finish_controller(e, controller, x87_quiet(limit), force);
    e.mem.set_u32(word, saved);
}
