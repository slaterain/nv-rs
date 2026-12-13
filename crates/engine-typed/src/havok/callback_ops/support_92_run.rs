use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LARGEST_SINGLE: u32 = 0x0104_da48;
fn read_lanes(e: &Engine, at: u32) -> [f32; 4] {
    [0u32, 1, 2, 3].map(|lane| e.mem.f32(at.wrapping_add(lane * 4)))
}
fn transform(v: [f32; 4], m: [[f32; 4]; 4]) -> [f32; 4] {
    [0usize, 1, 2, 3].map(|lane| {
        let first = v[1] * m[1][lane] + v[0] * m[0][lane];
        let second = v[2] * m[2][lane] + m[3][lane];
        first + second
    })
}
fn write_lanes(e: &mut Engine, at: u32, value: [f32; 4]) {
    for (lane, word) in value.into_iter().enumerate() {
        e.mem.set_u32(
            at.wrapping_add(u32::try_from(lane).expect("index fits in a game word") * 4),
            word.to_bits(),
        );
    }
}
// Typed from 00d39150
pub fn run(e: &mut Engine, job: Ptr, _unused_2: u32, settings: u32, result: u32) {
    let (first_pointer, second_pointer) = (e.mem.u32(job.addr()), e.mem.u32(job.addr() + 4));
    let second_object = e.mem.u32(second_pointer);
    let first_object = e.mem.u32(first_pointer);
    let first_matrix_address = e.mem.u32(first_pointer + 8);
    let first_matrix =
        [0u32, 0x10, 0x20, 0x30].map(|offset| read_lanes(e, first_matrix_address + offset));
    e.with_stack(0x100, |e, frame| {
        let t = frame.addr();
        for (index, offset) in [0x20u32, 0x30].into_iter().enumerate() {
            let v = read_lanes(e, first_object + offset);
            let moved = transform(v, first_matrix);
            write_lanes(
                e,
                t + 0x50 + u32::try_from(index).expect("index fits in a game word") * 0x10,
                moved,
            );
        }
        let second_matrix_address = e.mem.u32(second_pointer + 8);
        let second_matrix =
            [0u32, 0x10, 0x20, 0x30].map(|offset| read_lanes(e, second_matrix_address + offset));
        for (index, offset) in [0x20u32, 0x30, 0x40].into_iter().enumerate() {
            let v = read_lanes(e, second_object + offset);
            let moved = transform(v, second_matrix);
            write_lanes(
                e,
                t + 0xd0 + u32::try_from(index).expect("index fits in a game word") * 0x10,
                moved,
            );
        }
        let large = x87_quiet_bits(e.mem.u32(LARGEST_SINGLE));
        let second_radius = x87_quiet_bits(e.mem.u32(second_object + 0x10));
        let first_radius = x87_quiet_bits(e.mem.u32(first_object + 0x10));
        typed_call!(
            FAMILY,
            0x00cd_6520,
            crate::havok::callback_ops::hkpcollidecapsuleutil::hk_collide_capsule_util_caps_vs_tri(
                e,
                Ptr::new(t + 0x50),
                f32::from_bits(first_radius),
                Ptr::new(t + 0xd0),
                f32::from_bits(second_radius),
                Ptr::new(settings.wrapping_add(8)),
                f32::from_bits(large),
                0u32,
                Ptr::new(t + 0x70),
                Ptr::new(0u32)
            )
        );
        let upper = x87_load32(e.mem.u32(t + 0xac));
        let lower = x87_load32(e.mem.u32(t + 0x8c));
        let source = if upper > lower { t + 0x80 } else { t + 0xa0 };
        let chosen = [0u32, 1, 2, 3].map(|lane| e.mem.u32(source + lane * 4));
        for (lane, word) in chosen.into_iter().enumerate() {
            e.mem.set_u32(
                result + u32::try_from(lane).expect("index fits in a game word") * 4,
                word,
            );
        }
    });
}
