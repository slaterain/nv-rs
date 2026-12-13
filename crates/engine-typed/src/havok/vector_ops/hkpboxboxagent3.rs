use super::{load_vec, store_vec};
use engine_core::prelude::*;
const CALC_MANIFOLD: u32 = 0x00db_2960;
const END_LABEL: u32 = 0x010c_41f8;
const SKIN_WIDTH: u32 = 0x0101_3ea4;
const START_LABEL: u32 = 0x010c_f1b4;
type Vec4 = [f32; 4];
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}

fn profile_record(e: &mut Engine, label: u32) {
    let index: u32 = e.global(MONITOR_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![index]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const MONITOR_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes(elapsed.as_nanos().to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
// Typed from 00d3fe90
pub fn hk_box_box_agent3_process(
    e: &mut Engine,
    input: Ptr,
    entry: Ptr,
    output: Ptr,
    _unused_4: u32,
    state: Ptr,
) -> Ptr {
    profile_record(e, START_LABEL);
    let (input, entry, output) = (input.addr(), entry.addr(), output.addr());
    e.with_stack(0x1a0, |e, frame| {
        // The detection object (the exe's `s + 0x70`).
        let this = frame.addr() + 0x70;
        let body_a = e.mem.u32(input);
        let shape_a = e.mem.u32(body_a);
        let radius_a = x87_quiet(e.mem.f32(shape_a + 0x10));
        let half_a = load_vec(e, shape_a + 0x20);
        let motion_a = e.mem.u32(body_a + 8);
        let body_b = e.mem.u32(input + 4);
        let shape_b = e.mem.u32(body_b);
        let half_b = load_vec(e, shape_b + 0x20);
        let radius_b = x87_quiet(e.mem.f32(shape_b + 0x10));
        let collision_input = e.mem.u32(input + 0xc);
        let motion_b = e.mem.u32(body_b + 8);
        let tolerance = x87_quiet(e.mem.f32(collision_input + 8));
        e.mem.set_u32(this, body_a);
        e.mem.set_u32(this + 8, collision_input);
        let word = e.mem.u32(input + 0x10);
        e.mem.set_u32(this + 0xc, word);
        e.mem.set_u32(this + 0x10, state.addr());
        for quarter in 0..4 {
            copy_vec(
                e,
                input + 0x20 + 0x10 * quarter,
                this + 0x20 + 0x10 * quarter,
            );
        }
        let grown_a: Vec4 = std::array::from_fn(|lane| radius_a + half_a[lane]);
        let grown_b: Vec4 = std::array::from_fn(|lane| radius_b + half_b[lane]);
        store_vec(e, this + 0x60, grown_a);
        e.mem.set_u32(this + 4, body_b);
        e.mem.set_u32(this + 0x14, motion_a);
        e.mem.set_u32(this + 0x18, motion_b);
        store_vec(e, this + 0x70, grown_b);
        store_vec(e, this + 0x80, [tolerance; 4]);
        e.mem.set_f32(this + 0xb0, tolerance);
        let skin = x87_quiet(e.mem.f32(SKIN_WIDTH));
        e.mem.set_f32(this + 0xb4, skin);
        let widened_a: Vec4 = std::array::from_fn(|lane| tolerance + grown_a[lane]);
        let widened_b: Vec4 = std::array::from_fn(|lane| tolerance + grown_b[lane]);
        store_vec(e, this + 0x90, widened_a);
        store_vec(e, this + 0xa0, widened_b);
        e.call(CALC_MANIFOLD, &args![this, output]);
    });
    let flag = e.mem.u8(output + 0x21);
    e.mem.set_u8(entry + 2, flag);
    profile_record(e, END_LABEL);
    Ptr::new(output + 0x40)
}
