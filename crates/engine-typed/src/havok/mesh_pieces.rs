//! Mesh collection queries. Child keys select triangles, with three vertex indices per key.
use crate::havok;
use engine_core::prelude::*;

fn child(e: &mut Engine, owner: u32, keys: u32, index: u32, buffer: u32) -> u32 {
    let key = e.mem.u32(keys.wrapping_add(index.wrapping_mul(4)));
    e.vcall(owner + 16, 20, &[key, buffer]).u32()
}
fn piece(e: &mut Engine, mesh: u32, index: u32, buffer: u32) -> u32 {
    child(e, e.mem.u32(mesh + 32), e.mem.u32(mesh + 36), index, buffer)
}
fn copy_vertex(e: &mut Engine, src: u32, dst: u32) {
    let words = [0, 4, 8, 12].map(|i| e.mem.u32(src + i));
    for (offset, word) in [0, 4, 8, 12].into_iter().zip(words) {
        e.mem.set_u32(dst + offset, word);
    }
}
// Typed from 00e60690
pub fn collection_child(e: &mut Engine, this: Ptr, index: u32, buffer: Ptr) -> u32 {
    child(
        e,
        e.mem.u32(this.addr() + 12),
        e.mem.u32(this.addr() + 16),
        index,
        buffer.addr(),
    )
}
// Typed from 00e606e0
pub fn spheres(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    let base = this.addr();
    let vertices = e.mem.u32(base + 24);
    let mut i = 0;
    while i < e.mem.i32(base + 28) {
        let offset = (i as u32) * 16;
        copy_vertex(e, vertices + offset, out.addr() + offset);
        e.mem.set_u32(
            out.addr() + offset + 12,
            havok::quiet_bits(e.mem.u32(base + 16)),
        );
        i += 1;
    }
    out.addr()
}
// Typed from 00e60730
pub fn indexed_vertices(e: &mut Engine, this: Ptr, indexes: Ptr, count: i32, out: Ptr) {
    e.with_stack(0x500, |e, frame| {
        let buffer = ((frame.addr() + 0x3fc) & !15) - 0x200;
        for i in 0..count {
            let index = u32::from(e.mem.u16(indexes.addr() + 2 * (i as u32)));
            let shape = piece(e, this.addr(), index / 3, buffer);
            let dst = out.addr() + 16 * (i as u32);
            copy_vertex(e, shape + 16 * (2 + index % 3), dst);
            e.mem.set_u32(dst + 12, index | 0x3f00_0000);
        }
    })
}
// Typed from 00e60800
pub fn world_bounds(e: &mut Engine, this: Ptr, rotation: Ptr, margin: f32, bounds: Ptr) {
    let base = this.addr();
    let low = bounds.addr();
    let high = low + 16;
    let matrix = rotation.addr();
    for (dst, constant) in [(low, 0x0104_da48), (high, 0x0104_e148)] {
        let value = e.mem.u32(constant);
        for lane in [0, 4, 8, 12] {
            e.mem.set_u32(dst + lane, value);
        }
    }
    let vertices = e.mem.u32(base + 24);
    let mut i = 0;
    while i < e.mem.i32(base + 28) {
        let point = vertices + (i as u32) * 16;
        let [x, y, z] = [0, 4, 8].map(|j| e.mem.f32(point + j));
        let world = [0, 4, 8, 12].map(|lane| {
            let col = |j| e.mem.f32(matrix + lane + j);
            (x * col(0) + y * col(16)) + (z * col(32) + col(48))
        });
        for (lane, v) in [0, 4, 8, 12].into_iter().zip(world) {
            let min = e.mem.f32(low + lane);
            let max = e.mem.f32(high + lane);
            e.mem.set_f32(low + lane, if min < v { min } else { v });
            e.mem.set_f32(high + lane, if max > v { max } else { v });
        }
        i += 1;
    }
    let padding = havok::quiet(e.mem.f32(base + 16)) + havok::quiet(margin);
    for lane in [0, 4, 8, 12] {
        e.mem.set_f32(low + lane, e.mem.f32(low + lane) - padding);
        e.mem.set_f32(high + lane, e.mem.f32(high + lane) + padding);
    }
}
// Typed from 00e608d0
pub fn support(e: &mut Engine, this: Ptr, direction: Ptr, out: Ptr) {
    e.with_stack(0x500, |e, frame| {
        let buffer = ((frame.addr() + 0x3fc) & !15) - 0x200;
        let vertex = buffer - 16;
        let mut best = e.mem.f32(0x0104_e148);
        let mut key = 0;
        let mut i = 0;
        while i < e.mem.i32(this.addr() + 40) {
            let shape = piece(e, this.addr(), i as u32, buffer);
            e.vcall(shape, 56, &[direction.addr(), vertex]);
            let [x, y, z] =
                [0, 4, 8].map(|j| e.mem.f32(direction.addr() + j) * e.mem.f32(vertex + j));
            let score = z + (y + x);
            if score > best {
                best = score;
                let local = (e.mem.i32(vertex + 12) & !0x3f00_0000) / 16;
                key = (local as u32).wrapping_add((i as u32) * 3);
                copy_vertex(e, vertex, out.addr());
            }
            i += 1;
        }
        e.mem.set_u32(out.addr() + 12, key | 0x3f00_0000);
    })
}
fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
fn accepted(e: &mut Engine, mesh: u32, input: u32, index: u32, tmp: u32) -> bool {
    let filter = e.mem.u32(input + 36);
    if filter == 0 {
        return true;
    }
    let owner = e.mem.u32(mesh + 32);
    let collection = if owner == 0 { 0 } else { owner + 16 };
    let key = e.mem.u32(e.mem.u32(mesh + 36) + 4 * index);
    let result = e
        .vcall(filter, 0, &[tmp, input, owner, collection, key])
        .u32();
    e.mem.u8(result) != 0
}
// Typed from 00e609c0
pub fn cast(e: &mut Engine, this: Ptr, result: Ptr, input: Ptr, output: Ptr) -> Ptr {
    e.with_stack(0x500, |e, frame| {
        let buffer = ((frame.addr() + 0x3fc) & !15) - 0x200;
        profile_record(e, 0x010e_ce74);
        let depth = output.addr() + 64;
        e.mem.set_u32(depth, e.mem.u32(depth).wrapping_add(1));
        let mut last = None;
        let mut i = 0;
        while i < e.mem.i32(this.addr() + 40) {
            let index = i as u32;
            if accepted(e, this.addr(), input.addr(), index, buffer - 1) {
                let shape = piece(e, this.addr(), index, buffer);
                e.vcall(shape, 32, &[buffer - 13, input.addr(), output.addr()]);
                if e.mem.u8(buffer - 13) != 0 {
                    last = Some(index);
                }
            }
            i += 1;
        }
        let level = e.mem.u32(depth).wrapping_sub(1);
        e.mem.set_u32(depth, level);
        if let Some(key) = last {
            e.mem.set_u32(output.addr() + 32 + level * 4, key);
        }
        profile_record(e, 0x010c_41f8);
        e.mem.set_u8(result.addr(), u8::from(last.is_some()));
        result
    })
}
// Typed from 00e60b00
pub fn collect(e: &mut Engine, this: Ptr, input: Ptr, body: Ptr, collector: Ptr) {
    e.with_stack(0x500, |e, frame| {
        let buffer = ((frame.addr() + 0x3fc) & !15) - 0x200;
        let record = buffer - 16;
        profile_record(e, 0x010e_ce74);
        let mut i = 0;
        while i < e.mem.i32(this.addr() + 40) {
            let index = i as u32;
            if accepted(e, this.addr(), input.addr(), index, record - 1) {
                let shape = piece(e, this.addr(), index, buffer);
                e.mem.set_u32(record + 12, body.addr());
                e.mem.set_u32(record + 8, e.mem.u32(body.addr() + 8));
                e.mem.set_u32(record, shape);
                e.mem.set_u32(record + 4, index);
                e.vcall(shape, 36, &[input.addr(), record, collector.addr()]);
            }
            i += 1;
        }
        profile_record(e, 0x010c_41f8);
    })
}
// Typed from 00e60c20
pub fn destroy_collection(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    havok::object_ops::support_115_stores_the_vtables_and_frees_with_the_size::destroy(
        e,
        Ptr::new(this.addr().wrapping_sub(20)),
        flags,
    )
}
