use super::{load_vec_wrapping as load_vec, sse_lane, store_vec_wrapping as store_vec};
use engine_core::prelude::*;
type Vec4 = [f32; 4];
fn cmpeqps(dest: Vec4, source: Vec4) -> Vec4 {
    from_lane_bits(std::array::from_fn(|lane| {
        if dest[lane] == source[lane] {
            u32::MAX
        } else {
            0
        }
    }))
}
fn from_lane_bits(bits: [u32; 4]) -> Vec4 {
    std::array::from_fn(|lane| f32::from_bits(bits[lane]))
}
fn cmpltps(dest: Vec4, source: Vec4) -> Vec4 {
    from_lane_bits(std::array::from_fn(|lane| {
        if dest[lane] < source[lane] {
            u32::MAX
        } else {
            0
        }
    }))
}

fn movmskps(v: Vec4) -> u32 {
    (0..4).fold(0, |mask, lane| mask | ((v[lane].to_bits() >> 31) << lane))
}
fn subps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a - b))
}

// Typed from 00d98630
pub fn the_sign_test_wants_each_difference_all_negative_zero_or_positive_on_the_masked_lanes(
    e: &mut Engine,
    out: u32,
    b: u32,
    a: u32,
    mask: u32,
) -> u32 {
    e.mem.set_u8(out, 1);
    let zero: Vec4 = [0.0; 4];
    let mut all = true;
    for index in 0..3u32 {
        let b_vector = load_vec(e, b.wrapping_add(16 * index));
        let a_vector = load_vec(e, a.wrapping_add(16 * index));
        let difference = subps(a_vector, b_vector);
        let negative = movmskps(cmpltps(difference, zero)) & mask == mask;
        let same = negative
            || movmskps(cmpeqps(difference, zero)) & mask == mask
            || movmskps(cmpltps(zero, difference)) & mask == mask;
        all = all && same;
    }
    e.mem.set_u8(out, u8::from(all));
    out
}

// Typed from 00d99fc0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn the_wrapper_scans_with_the_bounds_of_its_object(
    e: &mut Engine,
    p: u32,
    a1: u32,
    a2: u32,
    f3: f32,
    f4: f32,
    f5: f32,
    a6: u32,
) {
    let object = e.mem.u32(p);
    let copy_words: Vec<u32> = (0..4u32).map(|i| e.mem.u32(p + 0x30 + 4 * i)).collect();
    let far = load_vec(e, p + 0x40);
    let near = load_vec(e, p + 0x30);
    let held = e.mem.u32(p + 0x1c);
    let direction = subps(far, near);
    e.with_stack(0x20, |e, frame| {
        let frame = frame.addr();
        for (i, word) in copy_words.iter().enumerate() {
            e.mem.set_u32(
                frame + 4 * u32::try_from(i).expect("index fits in a game word"),
                *word,
            );
        }
        store_vec(e, frame + 0x10, direction);
        e.call(
            0x00d9_86c0,
            &args![
                object,
                object,
                held,
                frame + 0x10,
                frame,
                a1,
                a2,
                f32::from_bits(x87_quiet_bits(f3.to_bits())),
                f32::from_bits(x87_quiet_bits(f4.to_bits())),
                f32::from_bits(x87_quiet_bits(f5.to_bits())),
                a6,
            ],
        );
    });
}
