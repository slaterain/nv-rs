use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BOX_FOURTH_LANE: u32 = 0x0101_1d78;
const BOX_START_HIGH: u32 = 0x0104_e148;
const BOX_START_LOW: u32 = 0x0104_da48;
const FLOAT_MAX_DOUBLE: u32 = 0x0104_e138;
const TOLERANCE: u32 = 0x0101_7d00;
const VERTEX_SCALE: u32 = 0x0126_82c8;
fn max_lane(destination: f32, source: f32) -> f32 {
    if destination > source {
        destination
    } else {
        source
    }
}
fn min_lane(destination: f32, source: f32) -> f32 {
    if destination < source {
        destination
    } else {
        source
    }
}
fn read_lanes(e: &Engine, address: u32) -> [f32; 4] {
    [0, 1, 2, 3].map(|lane| e.mem.f32(address + 4 * lane))
}
fn write_lanes(e: &mut Engine, address: u32, lanes: [f32; 4]) {
    for (lane, value) in lanes.iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            *value,
        );
    }
}
// Typed from 00ca4280
pub fn folds_the_transformed_points_and_grows_the_box(
    e: &mut Engine,
    this: Ptr,
    transform: u32,
    margin: f32,
    bounds: Ptr,
) {
    let this = this.addr();
    let bounds = bounds.addr();
    let reference = e.mem.f32(this + 0x60);
    let largest = e.mem.f64(FLOAT_MAX_DOUBLE);
    let mut shortcut = false;
    if f64::from(reference) != largest {
        let tolerance = e.mem.u32(TOLERANCE);
        let equal = e.with_stack(4, |e, flag| {
            typed_call!(
                FAMILY,
                0x00cb_2160,
                crate::havok::maths::transform_approximately_equal(
                    e,
                    Ptr::new(this + 0x20),
                    flag,
                    Ptr::new(transform),
                    f32::from_bits(x87_quiet_bits(tolerance))
                )
            );
            e.mem.u8(flag.addr()) != 0
        });
        if equal {
            let low = read_lanes(e, this + 0x60);
            let high = read_lanes(e, this + 0x70);
            write_lanes(e, bounds, low);
            write_lanes(e, bounds + 0x10, high);
            shortcut = true;
        }
    }
    if !shortcut {
        let start_min = e.mem.f32(BOX_START_LOW);
        let start_max = e.mem.f32(BOX_START_HIGH);
        let zero = e.mem.f32(BOX_FOURTH_LANE);
        write_lanes(e, bounds, [start_min, start_min, start_min, zero]);
        write_lanes(e, bounds + 0x10, [start_max, start_max, start_max, zero]);
        let count = e.mem.u32(this + 0xa0);
        let mut index = 0u32;
        while index < count {
            let entry = e.mem.u32(e.mem.u32(this + 0x98) + index * 8);
            let mut point = e.mem.u32(entry + 0x20) + 8;
            let mut remaining = u32::from(e.mem.u16(entry + 8));
            while remaining != 0 {
                let scale = e.mem.f32(VERTEX_SCALE);
                let weights = read_lanes(e, this + 0x80);
                let scaled = [
                    crate::native::to_float(f64::from(e.mem.f32(point - 8)) * f64::from(scale)),
                    crate::native::to_float(f64::from(e.mem.f32(point - 4)) * f64::from(scale)),
                    crate::native::to_float(f64::from(scale) * f64::from(e.mem.f32(point))),
                    0.0,
                ];
                let product = [0, 1, 2, 3].map(|i| weights[i] * scaled[i]);
                e.with_stack(0x30, |e, local| {
                    let l = local.addr();
                    write_lanes(e, l, product);
                    typed_call!(
                        FAMILY,
                        0x00c7_f640,
                        crate::havok::maths::set_transformed_pos(
                            e,
                            Ptr::new(l + 0x10),
                            Ptr::new(transform),
                            Ptr::new(l)
                        )
                    );
                    let world = read_lanes(e, l + 0x10);
                    let low = read_lanes(e, bounds);
                    let high = read_lanes(e, bounds + 0x10);
                    // MINPS / MAXPS: the second operand wins unless the first is strictly
                    // smaller / larger (so NaN lanes take the new point).
                    let low = [0, 1, 2, 3].map(|i| min_lane(low[i], world[i]));
                    let high = [0, 1, 2, 3].map(|i| max_lane(high[i], world[i]));
                    write_lanes(e, bounds, low);
                    write_lanes(e, bounds + 0x10, high);
                });
                point += 12;
                remaining -= 1;
            }
            index += 1;
        }
    }
    let grow = crate::native::to_float(f64::from(e.mem.f32(this + 0x90)) + f64::from(margin));
    let low = read_lanes(e, bounds);
    let high = read_lanes(e, bounds + 0x10);
    write_lanes(e, bounds, low.map(|lane| lane - grow));
    write_lanes(e, bounds + 0x10, high.map(|lane| lane + grow));
}
