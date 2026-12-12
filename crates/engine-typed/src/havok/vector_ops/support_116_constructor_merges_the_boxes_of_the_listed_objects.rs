use super::{load_vec_wrapping as load_vec, mulps, store_vec_wrapping as store_vec};
use engine_core::prelude::*;
type Vec4 = [f32; 4];
const BUILD_FROM_AABB: u32 = 0x00e5_d040;
const QUERY_TRANSFORM: u32 = 0x0126_8370;

fn maxps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        if dest[lane] > source[lane] {
            dest[lane]
        } else {
            source[lane]
        }
    })
}
fn minps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        if dest[lane] < source[lane] {
            dest[lane]
        } else {
            source[lane]
        }
    })
}

const AABB_MAXIMUM: u32 = 0x010e_a628;
const AABB_MINIMUM: u32 = 0x010e_c1b0;
const SHAPE_VTABLE: u32 = 0x010c_749c;

// Typed from 00e485d0
pub fn constructor_merges_the_boxes_of_the_listed_objects(
    e: &mut Engine,
    this: Ptr,
    source: u32,
    resolver: u32,
    list: u32,
) -> u32 {
    let this = this.addr();
    e.mem.set_u16(this.wrapping_add(6), 1);
    e.mem.set_u32(this.wrapping_add(8), 0x010e_8894);
    e.mem.set_u32(this, 0x010e_88b4);
    e.mem.set_u32(this.wrapping_add(8), 0x010e_88a4);
    e.mem.set_u32(this.wrapping_add(0xc), 0);
    e.mem.set_u32(this.wrapping_add(0x10), 0);
    e.mem.set_u32(this.wrapping_add(0x14), 0x8000_0000);
    if e.mem.u32(list.wrapping_add(4)) == 0 {
        return this;
    }
    e.with_stack(0x250, |e, frame| {
        let frame = frame.addr();
        let (accumulated, item_box, buffer) = (
            frame.wrapping_add(0x10),
            frame.wrapping_add(0x30),
            frame.wrapping_add(0x50),
        );
        let data = e.mem.u32(list);
        let first = e.mem.u32(data);
        let query = e.vcall(resolver, 0x14, &args![first, buffer]).u32();
        e.vcall(query, 0x1c, &args![QUERY_TRANSFORM, 0.0f32, accumulated]);
        let mut index = 1i32;
        while e.mem.i32(list.wrapping_add(4)) > index {
            let data = e.mem.u32(list);
            let item = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
            let query = e.vcall(resolver, 0x14, &args![item, buffer]).u32();
            e.vcall(query, 0x1c, &args![QUERY_TRANSFORM, 0.0f32, item_box]);
            let minimum = load_vec(e, item_box);
            let merged = minps(load_vec(e, accumulated), minimum);
            store_vec(e, accumulated, merged);
            let maximum = load_vec(e, item_box.wrapping_add(0x10));
            let merged = maxps(load_vec(e, accumulated.wrapping_add(0x10)), maximum);
            index += 1;
            store_vec(e, accumulated.wrapping_add(0x10), merged);
        }
        e.mem.set_u32(this.wrapping_add(0x18), list);
        e.call(
            BUILD_FROM_AABB,
            &args![source, accumulated, this.wrapping_add(8)],
        );
        e.mem.set_u32(this.wrapping_add(0x18), 0);
    });
    this
}

// Typed from 00e487a0
pub fn second_constructor_passes_the_fixed_aabb(
    e: &mut Engine,
    this: Ptr,
    source: u32,
    value: u32,
) -> u32 {
    let this = this.addr();
    let maximum = f32::from_bits(e.mem.u32(AABB_MAXIMUM));
    e.mem.set_u16(this.wrapping_add(6), 1);
    e.mem.set_u32(this.wrapping_add(8), 0x010e_8894);
    e.mem.set_u32(this.wrapping_add(0xc), 0);
    e.mem.set_u32(this.wrapping_add(0x10), 0);
    e.mem.set_u32(this.wrapping_add(0x14), 0x8000_0000);
    e.mem.set_u32(this.wrapping_add(8), 0x010e_c1b8);
    let minimum = f32::from_bits(e.mem.u32(AABB_MINIMUM));
    e.mem.set_u32(this.wrapping_add(0x18), 0);
    e.mem.set_u32(this, 0x010e_c1a4);
    e.mem.set_u32(this.wrapping_add(0x1c), value);
    e.with_stack(0x20, |e, aabb| {
        let aabb = aabb.addr();
        store_vec(e, aabb, [minimum; 4]);
        store_vec(e, aabb.wrapping_add(0x10), [maximum; 4]);
        e.call(BUILD_FROM_AABB, &args![source, aabb, this.wrapping_add(8)]);
    });
    e.mem.set_u32(this.wrapping_add(0x1c), 0);
    this
}

// Typed from 00e48cb0
pub fn the_triangle_answers_the_buffer(e: &mut Engine, this: Ptr, index: u32, out: u32) -> u32 {
    let this = this.addr();
    let mesh = e.mem.u32(this.wrapping_add(0x24));
    let record_stride = e.mem.u32(mesh.wrapping_add(0x14));
    let mask = e.mem.u32(mesh.wrapping_add(0x18));
    let vertex_stride = e.mem.u32(mesh.wrapping_add(4));
    let record = record_stride
        .wrapping_mul(index)
        .wrapping_add(e.mem.u32(mesh.wrapping_add(0xc)));
    let slot = mask & index;
    let vertex_base = e.mem.u32(mesh);
    let first = u32::from(e.mem.u16(record))
        .wrapping_mul(vertex_stride)
        .wrapping_add(vertex_base);
    let second_word = e
        .mem
        .u16(record.wrapping_add(slot.wrapping_mul(2)).wrapping_add(2));
    let second = u32::from(second_word)
        .wrapping_mul(vertex_stride)
        .wrapping_add(vertex_base);
    let third_word = e.mem.u16(
        record
            .wrapping_add((slot ^ 1).wrapping_mul(2))
            .wrapping_add(2),
    );
    let third = u32::from(third_word)
        .wrapping_mul(e.mem.u32(mesh.wrapping_add(4)))
        .wrapping_add(e.mem.u32(mesh));
    let user_data = if e.mem.u32(this.wrapping_add(0x34)) == 0 {
        0
    } else {
        let at = e
            .mem
            .u32(mesh.wrapping_add(0x34))
            .wrapping_add(index)
            .wrapping_mul(2)
            .wrapping_add(e.mem.u32(this.wrapping_add(0x30)));
        e.mem.u16(at)
    };
    if out != 0 {
        let radius = x87_quiet(e.mem.f32(this.wrapping_add(0x40)));
        let flag = e.mem.u8(this.wrapping_add(0x3c));
        e.mem.set_u16(out.wrapping_add(6), 1);
        e.mem.set_f32(out.wrapping_add(0x10), radius);
        e.mem.set_u32(out.wrapping_add(8), 0);
        e.mem.set_u32(out.wrapping_add(0xc), 3);
        e.mem.set_u32(out, SHAPE_VTABLE);
        e.mem.set_u16(out.wrapping_add(0x14), user_data);
        e.mem.set_u8(out.wrapping_add(0x16), flag);
        store_vec(e, out.wrapping_add(0x50), [0.0; 4]);
        e.mem.set_u8(out.wrapping_add(0x17), 0);
    }
    let factor = load_vec(e, this.wrapping_add(0x10));
    let product = mulps(load_vec(e, first), factor);
    store_vec(e, out.wrapping_add(0x20), product);
    let product = mulps(load_vec(e, second), load_vec(e, this.wrapping_add(0x10)));
    store_vec(e, out.wrapping_add(0x30), product);
    let product = mulps(load_vec(e, third), load_vec(e, this.wrapping_add(0x10)));
    store_vec(e, out.wrapping_add(0x40), product);
    out
}
