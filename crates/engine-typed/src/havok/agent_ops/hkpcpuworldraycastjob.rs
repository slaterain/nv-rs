use super::{load_vec, store_vec};
use engine_core::prelude::*;
const ADD_RAY_HIT_HOOK: u32 = 0x0126_ec04;
const ADD_RAY_HIT_TARGET: u32 = 0x00e2_b9b0;
const COLLECTOR_VTABLE: u32 = 0x010d_bb04;
const ONE: u32 = 0x3f80_0000;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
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
fn store_words(e: &mut Engine, addr: u32, words: [u32; 4]) {
    for (lane, word) in words.into_iter().enumerate() {
        e.mem.set_u32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            word,
        );
    }
}

type Vec4 = [f32; 4];

// Typed from 00df89b0
pub fn preparing_a_ray_with_a_collector_fills_state_collector_and_cell(
    e: &mut Engine,
    owner: u32,
    request: Ptr,
    state: Ptr,
    collector: Ptr,
) -> u32 {
    let (request, state, collector) = (request.addr(), state.addr(), collector.addr());
    e.with_stack(0x20, |e, block| {
        let block = block.addr();
        copy_vec(e, request, block);
        e.mem.set_u32(state + 0x20, request);
        let value = e.mem.u32(request + 0x24);
        e.mem.set_u32(state + 0x50, value);
        let cell = e.mem.u32(request + 0x30);
        e.mem.set_u32(state + 0x24, cell);
        e.mem.set_u32(state + 0x28, cell);
        e.mem.set_u32(state + 0x1c, request);
        e.mem.set_u32(block + 0x14, request + 0x10);
        e.mem.set_u32(block + 0x18, 0x10);
        e.mem.set_u32(block + 0x1c, 0);
        e.mem.set_u32(block + 0x10, 1);
        let heap = e.mem.u32(state + 0x10);
        let neighbour = if e.mem.u8(request + 0x20) != 0 && heap != 0 {
            heap + 0x10
        } else {
            0
        };
        e.mem.set_u32(state + 0x54, neighbour);
        if e.mem.u8(request + 0x3c) == 0 {
            e.mem.set_u32(state + 0x60, 0);
        } else if collector == 0 {
            e.mem.set_u32(state + 0x60, 0);
            e.set_global(ADD_RAY_HIT_HOOK, ADD_RAY_HIT_TARGET);
        } else {
            let (first, second) = (e.mem.u32(request + 0x30), e.mem.u32(request + 0x34));
            e.mem.set_u32(collector + 4, ONE);
            e.mem.set_u32(collector, COLLECTOR_VTABLE);
            e.mem.set_u32(collector + 8, first);
            e.mem.set_u32(collector + 0xc, first);
            e.mem.set_u32(collector + 0x10, second);
            e.mem.set_u32(collector + 0x14, 0);
            e.mem.set_u32(collector + 0x18, 0);
            e.mem.set_u32(state + 0x60, collector);
            e.set_global(ADD_RAY_HIT_HOOK, ADD_RAY_HIT_TARGET);
        }
        let cell = e.mem.u32(request + 0x30);
        e.mem.set_u32(cell + 0x10, ONE);
        e.mem.set_u32(cell + 0x14, 0xffff_ffff);
        e.mem.set_u32(cell + 0x20, 0xffff_ffff);
        e.mem.set_u32(cell + 0x50, 0);
        e.mem.set_u32(cell + 0x40, 0);
        e.vcall(owner, 0x5c, &args![block, state, 0u32]).u32()
    })
}

// Typed from 00df8aa0
pub fn a_null_object_only_clears_the_output_byte(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    hit: Ptr,
) -> Ptr {
    let (this, hit) = (this.addr(), hit.addr());
    e.mem.set_u8(out.addr(), 0);
    let object = e.mem.u32(hit);
    if object == 0 {
        return out;
    }
    e.with_stack(0x90, |e, frame| {
        let f = frame.addr();
        let cell = f + 0x13;
        let filter = e.mem.u32(this + 0x10) + 0x14;
        let ray = e.mem.u32(this + 0x20);
        let verdict = e.vcall(filter, 4, &args![cell, ray, hit]).u32();
        if e.mem.u8(verdict) == 0 {
            return;
        }
        let matrix = e.mem.u32(hit + 8);
        let current = x87_quiet_bits(e.mem.u32(this + 0x14));
        let start = into_transform_frame(e, matrix, load_vec(e, ray));
        store_vec(e, this + 0x30, start);
        e.mem.set_u32(f + 0x30, current);
        let end = into_transform_frame(e, matrix, load_vec(e, ray + 0x10));
        e.mem.set_u32(f + 0x34, 0xffff_ffff);
        e.mem.set_u32(f + 0x40, 0xffff_ffff);
        store_vec(e, this + 0x40, end);
        e.mem.set_u32(f + 0x60, 0);
        let collector = e.mem.u32(this + 0x60);
        if collector != 0 {
            e.vcall(object, 0x24, &args![this + 0x30, hit, collector]);
            let owner = e.mem.u32(this + 0x1c);
            let count = e.mem.u32(collector + 0x14);
            e.mem.set_u32(owner + 0x38, count);
            let fraction = e.mem.u32(collector + 4);
            store_words(e, this + 0x70, [fraction; 4]);
            return;
        }
        e.vcall(object, 0x20, &args![cell, this + 0x30, f + 0x20]);
        let found = e.mem.u8(cell);
        e.mem.set_u8(out.addr(), found);
        if found == 0 {
            return;
        }
        let owner = e.mem.u32(this + 0x1c);
        let count = e.mem.i32(owner + 0x38);
        let capacity = e.mem.i32(owner + 0x34);
        let base = e.mem.u32(this + 0x24);
        let (slot, limit) = if count < capacity {
            let slot = e.mem.u32(this + 0x28);
            e.mem.set_i32(owner + 0x38, count.wrapping_add(1));
            e.mem
                .set_u32(this + 0x28, e.mem.u32(this + 0x28).wrapping_add(0x60));
            (slot, ONE)
        } else {
            let mut greatest = base;
            let mut next = base.wrapping_add(0x60);
            for _ in 1..count {
                if e.mem.f32(greatest + 0x10) < e.mem.f32(next + 0x10) {
                    greatest = next;
                }
                next = next.wrapping_add(0x60);
            }
            if e.mem.f32(greatest + 0x10) > e.mem.f32(f + 0x30) {
                (greatest, x87_quiet_bits(e.mem.u32(greatest + 0x10)))
            } else {
                return;
            }
        };
        e.mem.set_u32(f + 0x18, limit);
        e.mem.set_u32(f + 0x14, slot);
        if slot == 0 {
            return;
        }
        let normal = load_vec(e, f + 0x20);
        let rows = [
            load_vec(e, matrix),
            load_vec(e, matrix + 0x10),
            load_vec(e, matrix + 0x20),
        ];
        let rotated: Vec4 = std::array::from_fn(|lane| {
            (normal[1] * rows[1][lane] + normal[0] * rows[0][lane]) + normal[2] * rows[2][lane]
        });
        store_vec(e, f + 0x20, rotated);
        for offset in 0..0x18 {
            let word = e.mem.u32(f + 0x20 + 4 * offset);
            e.mem.set_u32(slot + 4 * offset, word);
        }
        e.mem.set_u32(slot + 0x50, hit);
        let owner = e.mem.u32(this + 0x1c);
        if e.mem.u8(owner + 0x3d) != 0 {
            e.mem.set_u32(f + 0x30, 0);
        }
        let chosen = if e.mem.i32(owner + 0x34) == 1 {
            e.mem.u32(f + 0x30)
        } else {
            e.mem.u32(f + 0x18)
        };
        let limit = x87_quiet_bits(x87_quiet_bits(chosen));
        e.mem.set_u32(f + 0x18, limit);
        e.mem.set_u32(this + 0x14, limit);
        e.mem.set_u8(this + 0x18, 1);
        store_words(e, this + 0x70, [limit; 4]);
    });
    out
}
