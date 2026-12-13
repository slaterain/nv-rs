use super::{load_vec, store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const COPY_HIT_OUTPUT: u32 = 0x009c_1aa0;
fn into_transform_frame(e: &Engine, matrix: u32, point: Vec4) -> Vec4 {
    let rows = [
        load_vec(e, matrix),
        load_vec(e, matrix + 0x10),
        load_vec(e, matrix + 0x20),
    ];
    let translation = load_vec(e, matrix + 0x30);
    let v: Vec4 = std::array::from_fn(|lane| point[lane] - translation[lane]);
    let by_y = [rows[0][1], rows[1][1], rows[2][1], rows[2][3]];
    let by_x = [rows[0][0], rows[1][0], rows[2][0], rows[2][1]];
    let by_z = [rows[0][2], rows[1][2], rows[2][2], rows[2][3]];
    std::array::from_fn(|lane| (by_y[lane] * v[1] + by_x[lane] * v[0]) + by_z[lane] * v[2])
}

type Vec4 = [f32; 4];

// Typed from 00e4de10
pub fn hkp_kd_tree_cpu_broadphase_bundle_cast_collector_add_mid_phase_hit(
    e: &mut Engine,
    this: Ptr,
    hit: Ptr,
    word: u32,
) {
    let (this, hit) = (this.addr(), hit.addr());
    let object = e.mem.u32(hit);
    if object == 0 {
        return;
    }
    e.with_stack(0x200, |e, frame| {
        let b = frame.addr();
        let matrix = e.mem.u32(hit + 8);
        let filter = e.mem.u32(this + 4);
        if filter != 0 {
            let bundle = e.mem.u32(this + 8);
            let verdict = e
                .vcall(filter + 0x14, 4, &args![b + 0x3f, bundle, hit])
                .u32();
            if e.mem.u8(verdict) == 0 {
                return;
            }
        }
        let bundle = e.mem.u32(this + 8);
        let points: [Vec4; 8] = [0x00, 0x10, 0x30, 0x40, 0x60, 0x70, 0x90, 0xa0]
            .map(|offset| into_transform_frame(e, matrix, load_vec(e, bundle + offset)));
        for (half, indices) in [[0, 2, 4, 6], [1, 3, 5, 7]].iter().enumerate() {
            for lane in [0usize, 1, 2] {
                let vector: Vec4 = std::array::from_fn(|i| points[indices[i]][lane]);
                store_vec(
                    e,
                    this + 0x10 + 0x30 * u32::try_from(half).expect("index fits in a game word") + 0x10 * u32::try_from(lane).expect("index fits in a game word"),
                    vector,
                );
            }
        }
        store_vec(e, b + 0x90, points[3]);
        typed_call!(FAMILY,0x00d9_8390, crate::havok::sdk::support_97_every_block_gets_one_point_zero_and_the_markers::every_block_gets_one_point_zero_and_the_markers(e, Ptr::new(b + 0xa0)));
        typed_call!(FAMILY,0x00d9_8300, crate::havok::scene_ops::hkpkdtreecollidableraycaster::initialises_four_hit_records(e, Ptr::new(b + 0xa0)));
        e.vcall(object, 0x28, &args![b + 0x90, this + 0x10, b + 0xa0, word]);
        for k in 0..4u32 {
            let block = b + 0xa0 + 0x50 * k;
            let offset = 0x60 * k;
            let flag = this + 0x80 + 4 * k;
            let fraction = e.mem.f32(block + 0x10);
            let below_one = fraction < 1.0;
            if !below_one {
                continue;
            }
            if e.mem.u32(flag) != 0 {
                let context = e.mem.u32(this + 0xc);
                let hits = e.mem.u32(context + 0xc4);
                let closer = e.mem.f32(hits + offset + 0x10) > fraction;
                if !closer {
                    continue;
                }
            }
            let context = e.mem.u32(this + 0xc);
            let slot = e.mem.u32(context + 0xc4).wrapping_add(offset);
            e.call(COPY_HIT_OUTPUT, &args![slot, block]);
            let tail = e.mem.u32(block + 0x50);
            e.mem.set_u32(slot + 0x50, tail);
            let context = e.mem.u32(this + 0xc);
            let slot = e.mem.u32(context + 0xc4).wrapping_add(offset);
            e.mem.set_u32(slot + 0x50, hit);
            let normal = load_vec(e, block);
            let rows = [
                load_vec(e, matrix),
                load_vec(e, matrix + 0x10),
                load_vec(e, matrix + 0x20),
            ];
            let rotated: Vec4 = std::array::from_fn(|lane| {
                (normal[0] * rows[0][lane] + normal[1] * rows[1][lane]) + normal[2] * rows[2][lane]
            });
            let context = e.mem.u32(this + 0xc);
            let slot = e.mem.u32(context + 0xc4).wrapping_add(offset);
            store_vec(e, slot, rotated);
            let context = e.mem.u32(this + 0xc);
            let slot = e.mem.u32(context + 0xc4).wrapping_add(offset);
            let kept = if e.mem.u8(context + 0xc0) != 0 {
                0
            } else {
                x87_quiet_bits(e.mem.u32(slot + 0x10))
            };
            e.mem.set_u32(slot + 0x10, x87_quiet_bits(kept));
            e.mem.set_u32(flag, 1);
        }
    });
}
