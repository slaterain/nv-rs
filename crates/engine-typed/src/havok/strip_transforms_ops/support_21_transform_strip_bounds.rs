use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BOX_FOURTH_LANE: u32 = 0x0101_1d78;
const BOX_START_HIGH: u32 = 0x0104_e148;
const BOX_START_LOW: u32 = 0x0104_da48;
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
// Typed from 00ca4120
pub fn transform_strip_bounds(e: &mut Engine, this: u32, matrix: u32) {
    for row in 0..4 {
        let lanes = read_lanes(e, matrix + 0x10 * row);
        write_lanes(e, this + 0x20 + 0x10 * row, lanes);
    }
    let low = e.mem.f32(BOX_START_LOW);
    let high = e.mem.f32(BOX_START_HIGH);
    let fourth = e.mem.f32(BOX_FOURTH_LANE);
    write_lanes(e, this + 0x60, [low, low, low, fourth]);
    write_lanes(e, this + 0x70, [high, high, high, fourth]);

    let count = e.mem.u32(this + 0xa0);
    for index in 0..count {
        let entry = e
            .mem
            .u32(e.mem.u32(this + 0x98).wrapping_add(index.wrapping_mul(8)));
        let vertices = e.mem.u32(entry + 0x20);
        let vertex_count = u32::from(e.mem.u16(entry + 8));
        for vertex in 0..vertex_count {
            let at = vertices.wrapping_add(12 * vertex);
            let scale = f64::from(crate::havok::quiet(e.mem.f32(VERTEX_SCALE)));
            let scaled = [0, 4, 8].map(|offset| {
                crate::native::to_float(
                    f64::from(crate::havok::quiet(e.mem.f32(at + offset))) * scale,
                )
            });
            let factor = read_lanes(e, this + 0x80);
            let mut point = [
                factor[0] * scaled[0],
                factor[1] * scaled[1],
                factor[2] * scaled[2],
                factor[3] * 0.0,
            ];
            e.with_stack(0x20, |e, block| {
                write_lanes(e, block.addr(), point);
                typed_call!(
                    FAMILY,
                    0x00c7_f640,
                    crate::havok::maths::set_transformed_pos(
                        e,
                        Ptr::new(block.addr() + 0x10),
                        Ptr::new(matrix),
                        Ptr::new(block.addr())
                    )
                );
                point = read_lanes(e, block.addr() + 0x10);
            });
            let lowest = read_lanes(e, this + 0x60);
            let highest = read_lanes(e, this + 0x70);
            write_lanes(
                e,
                this + 0x60,
                [0, 1, 2, 3].map(|lane| min_lane(lowest[lane], point[lane])),
            );
            write_lanes(
                e,
                this + 0x70,
                [0, 1, 2, 3].map(|lane| max_lane(highest[lane], point[lane])),
            );
        }
    }
}
