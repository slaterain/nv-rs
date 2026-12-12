use engine_core::prelude::*;
fn lanes(e: &Engine, at: u32) -> [f32; 4] {
    [0u32, 1, 2, 3].map(|lane| e.mem.f32(at.wrapping_add(lane * 4)))
}
fn shufps(dst: [f32; 4], src: [f32; 4], selector: u8) -> [f32; 4] {
    let pick = |from: [f32; 4], shift: u8| from[usize::from((selector >> shift) & 3)];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
fn store_lanes(e: &mut Engine, at: u32, value: [f32; 4]) {
    for (lane, word) in value.into_iter().enumerate() {
        e.mem.set_u32(
            at.wrapping_add(u32::try_from(lane).expect("index fits in a game word") * 4),
            word.to_bits(),
        );
    }
}
fn rcp_estimate(x: f32) -> f32 {
    engine_core::estimate::rcp(x)
}
// Typed from 00d1bb50
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn transposes_and_takes_reciprocals_of_the_differences(
    e: &mut Engine,
    out: u32,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
    fifth: u32,
    sixth: u32,
    seventh: u32,
    eighth: u32,
    extra: u32,
) {
    let v0 = lanes(e, first);
    let v1 = lanes(e, second);
    let v2 = lanes(e, third);
    let v3 = lanes(e, fourth);
    let v4 = lanes(e, fifth);
    let v5 = lanes(e, sixth);
    let v6 = lanes(e, seventh);
    let v7 = lanes(e, eighth);
    let high_a = shufps(v0, v2, 0xee);
    let low_a = shufps(v0, v2, 0x44);
    let low_c = shufps(v4, v6, 0x44);
    let high_c = shufps(v4, v6, 0xee);
    let a_z = shufps(high_a, high_c, 0x88);
    let a_x = shufps(low_a, low_c, 0x88);
    let a_y = shufps(low_a, low_c, 0xdd);
    let low_b = shufps(v1, v3, 0x44);
    let high_b = shufps(v1, v3, 0xee);
    let low_d = shufps(v5, v7, 0x44);
    let high_d = shufps(v5, v7, 0xee);
    let b_z = shufps(high_b, high_d, 0x88);
    let b_x = shufps(low_b, low_d, 0x88);
    let b_y = shufps(low_b, low_d, 0xdd);
    e.mem.set_u32(out.wrapping_add(0x60), extra);
    let compare = lanes(e, 0x0126_7e30);
    let replacement = lanes(e, 0x010c_d670);
    let one = lanes(e, 0x010c_7170);
    store_lanes(e, out.wrapping_add(0x20), a_z);
    store_lanes(e, out, a_x);
    store_lanes(e, out.wrapping_add(0x10), a_y);
    for (group, (a, b)) in [(a_x, b_x), (a_y, b_y), (a_z, b_z)].into_iter().enumerate() {
        let difference = [0usize, 1, 2, 3].map(|lane| b[lane] - a[lane]);
        let result = [0usize, 1, 2, 3].map(|lane| {
            let is_zero = difference[lane] == compare[lane];
            let divisor = if is_zero { one[lane] } else { difference[lane] };
            let estimate = rcp_estimate(divisor);
            let refined = (estimate + estimate) - (estimate * divisor) * estimate;
            if is_zero {
                replacement[lane]
            } else {
                refined
            }
        });
        store_lanes(
            e,
            out.wrapping_add(
                0x30 + u32::try_from(group).expect("index fits in a game word") * 0x10,
            ),
            result,
        );
    }
}
