use super::{
    addps, load_vec_wrapping as load_vec, mulps, sse_lane, store_vec_wrapping as store_vec,
};
use engine_core::prelude::*;
type Vec4 = [f32; 4];
fn rotate_transposed(e: &Engine, rotation: u32, v: Vec4) -> Vec4 {
    let c0 = load_vec(e, rotation);
    let c1 = load_vec(e, rotation + 0x10);
    let c2 = load_vec(e, rotation + 0x20);
    let low = unpcklps(c0, c1);
    let high = unpckhps(c0, c1);
    let row_x = movlhps(low, c2);
    let from_low = movhlps(row_x, low);
    let row_y = shufps(from_low, c2, 0xd4);
    let row_z = shufps(high, c2, 0xe4);
    let by_y = mulps(shufps(v, v, 0x55), row_y);
    let by_x = mulps(shufps(v, v, 0x00), row_x);
    let sum = addps(by_y, by_x);
    let by_z = mulps(row_z, shufps(v, v, 0xaa));
    addps(sum, by_z)
}

fn movhlps(dest: Vec4, source: Vec4) -> Vec4 {
    [source[2], source[3], dest[2], dest[3]]
}
fn movlhps(dest: Vec4, source: Vec4) -> Vec4 {
    [dest[0], dest[1], source[0], source[1]]
}

fn shufps(dest: Vec4, source: Vec4, selector: u8) -> Vec4 {
    [
        dest[usize::from(selector & 3)],
        dest[usize::from((selector >> 2) & 3)],
        source[usize::from((selector >> 4) & 3)],
        source[usize::from((selector >> 6) & 3)],
    ]
}

fn subps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a - b))
}
fn unpckhps(dest: Vec4, source: Vec4) -> Vec4 {
    [dest[2], source[2], dest[3], source[3]]
}
fn unpcklps(dest: Vec4, source: Vec4) -> Vec4 {
    [dest[0], source[0], dest[1], source[1]]
}
// Typed from 00d9a070
pub fn the_ray_query_with_a_collector_calls_slot_0x24_and_keeps_its_fraction(
    e: &mut Engine,
    this: Ptr,
    query: u32,
) {
    let this = this.addr();
    let shape = e.mem.u32(query);
    if shape == 0 {
        return;
    }
    // The exe's frame: the byte result at `+0x1b`, the shape at `+0x1c`, the ray frame at
    // `+0x20` (0x28 bytes).
    e.with_stack(0x50, |e, frame| {
        let frame = frame.addr();
        e.mem.set_u32(frame + 0x1c, shape);
        let first = e.mem.u32(this + 0xc);
        if first != 0 {
            let second = e.mem.u32(this + 8);
            let table = e.mem.u32(first);
            let function = e.mem.u32(table + 4);
            let flag = e
                .call(function, &args![first, frame + 0x1b, second, query])
                .u32();
            if e.mem.u8(flag) == 0 {
                return;
            }
        }
        let transform = e.mem.u32(query + 8);
        let ray = e.mem.u32(this + 8);
        e.mem.set_u32(frame + 0x40, 0);
        e.mem.set_u32(frame + 0x44, 0);
        let translation = load_vec(e, transform + 0x30);
        let from = load_vec(e, ray);
        let from_local = rotate_transposed(e, transform, subps(from, translation));
        store_vec(e, frame + 0x20, from_local);
        let translation = load_vec(e, transform + 0x30);
        let to = load_vec(e, ray + 0x10);
        let to_local = rotate_transposed(e, transform, subps(to, translation));
        store_vec(e, frame + 0x30, to_local);
        let word = e.mem.u32(ray + 0x24);
        let held = e.mem.u32(this + 0x10);
        e.mem.set_u32(frame + 0x44, held);
        let handler = e.mem.u32(this + 0x18);
        e.mem.set_u32(frame + 0x40, word);
        let object = e.mem.u32(frame + 0x1c);
        let table = e.mem.u32(object);
        if handler != 0 {
            let function = e.mem.u32(table + 0x24);
            e.call(function, &args![object, frame + 0x20, query, handler]);
            let handler = e.mem.u32(this + 0x18);
            let fraction = x87_quiet_bits(e.mem.u32(handler + 4));
            e.mem.set_u32(this + 0x1c, fraction);
            return;
        }
        let holder = e.mem.u32(this + 0x14);
        let function = e.mem.u32(table + 0x20);
        e.call(function, &args![object, frame + 0x1b, frame + 0x20, holder]);
        if e.mem.u8(frame + 0x1b) == 0 {
            return;
        }
        let holder = e.mem.u32(this + 0x14);
        e.mem.set_u32(holder + 0x50, query);
        let holder = e.mem.u32(this + 0x14);
        let v = load_vec(e, holder);
        let c1 = load_vec(e, transform + 0x10);
        let c0 = load_vec(e, transform);
        let by_y = mulps(shufps(v, v, 0x55), c1);
        let by_x = mulps(shufps(v, v, 0x00), c0);
        let sum = addps(by_y, by_x);
        let c2 = load_vec(e, transform + 0x20);
        let by_z = mulps(shufps(v, v, 0xaa), c2);
        store_vec(e, holder, addps(sum, by_z));
        let holder = e.mem.u32(this + 0x14);
        let fraction = x87_quiet_bits(e.mem.u32(holder + 0x10));
        e.mem.set_u32(this + 0x1c, fraction);
    });
}

// Typed from 00d9a410
pub fn the_dispatching_callback_calls_the_function_the_table_picks(
    e: &mut Engine,
    this: Ptr,
    arg: u32,
) {
    let this = this.addr();
    let shape = e.mem.u32(arg);
    if shape == 0 {
        return;
    }
    let held = e.mem.u32(this + 0x18);
    if held == arg {
        return;
    }
    let first = e.mem.u32(this + 0xc);
    let table = e.mem.u32(first);
    let function = e.mem.u32(table + 4);
    e.with_stack(8, |e, scratch| {
        let flag = e
            .call(function, &args![first, scratch.addr(), held, arg])
            .u32();
        if e.mem.u8(flag) == 0 {
            return;
        }
        let kind = e.mem.u32(this + 0x1c);
        let dispatcher = e.mem.u32(this + 0x20);
        let row = kind
            .wrapping_add(0xd)
            .wrapping_shl(5)
            .wrapping_add(e.mem.u32(shape + 0xc));
        let third = e.mem.u32(this + 0x14);
        let selector = u32::from(e.mem.u8(row.wrapping_add(dispatcher)));
        let second = e.mem.u32(this + 0x10);
        let function = e.mem.u32(
            dispatcher
                .wrapping_add(selector.wrapping_mul(5).wrapping_mul(4))
                .wrapping_add(0x9ac),
        );
        let held = e.mem.u32(this + 0x18);
        e.call(function, &args![held, arg, this + 0x20, second, third]);
    });
}
