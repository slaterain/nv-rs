use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
fn add_reference(e: &mut Engine, object: u32) {
    if object != 0 {
        e.call(ADD_REFERENCE, &args![object]);
    }
}
fn assign_reference_array(e: &mut Engine, this_array: u32, source_array: u32, skip_same: bool) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let old_size = e.mem.i32(this_array + 4);
    let new_size = e.mem.i32(source_array + 4);
    let allocator = e.mem.u32(router + 0x10);
    let common = if new_size > old_size {
        old_size
    } else {
        new_size
    };
    let capacity = (e.mem.u32(this_array + 8) & 0x3fff_ffff) as i32;
    if capacity < new_size {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if new_size < doubled {
            doubled
        } else {
            new_size
        };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(this_array),
                wanted,
                4u32 as i32
            )
        );
    }
    let data = e.mem.u32(this_array);
    let extra = old_size.wrapping_sub(new_size);
    let tail = data.wrapping_add((new_size as u32).wrapping_mul(4));
    for i in 0..extra.max(0) as u32 {
        let slot = tail.wrapping_add(i * 4);
        let element = e.mem.u32(slot);
        remove_reference(e, element);
        e.mem.set_u32(slot, 0);
    }
    let source_data = e.mem.u32(source_array);
    let this_data = e.mem.u32(this_array);
    for i in 0..common.max(0) as u32 {
        let destination = this_data.wrapping_add(i * 4);
        let source = source_data.wrapping_add(i * 4);
        if skip_same {
            if destination != source {
                let element = e.mem.u32(source);
                add_reference(e, element);
                let old = e.mem.u32(destination);
                remove_reference(e, old);
                e.mem.set_u32(destination, element);
            }
        } else {
            let element = e.mem.u32(source);
            add_reference(e, element);
            let old = e.mem.u32(destination);
            remove_reference(e, old);
            let element = e.mem.u32(source);
            e.mem.set_u32(destination, element);
        }
    }
    let source_data = e.mem.u32(source_array);
    let this_data = e.mem.u32(this_array);
    let skip = (common as u32).wrapping_mul(4);
    for i in 0..new_size.wrapping_sub(common).max(0) as u32 {
        let source = source_data.wrapping_add(skip).wrapping_add(i * 4);
        let destination = this_data.wrapping_add(skip).wrapping_add(i * 4);
        if destination != 0 {
            let element = e.mem.u32(source);
            add_reference(e, element);
            let element = e.mem.u32(source);
            e.mem.set_u32(destination, element);
        }
    }
    e.mem.set_i32(this_array + 4, new_size);
}
fn remove_reference(e: &mut Engine, object: u32) {
    if object != 0 {
        e.call(REMOVE_REFERENCE, &args![object]);
    }
}
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const SIGN_MASK: u32 = 0x010c_44d0;
fn rotate_by_columns(rows: [Vec4; 3], v: Vec4) -> Vec4 {
    let low = unpcklps(rows[0], rows[1]);
    let high = unpckhps(rows[0], rows[1]);
    let column_x = movlhps(low, rows[2]);
    let moved = movhlps(column_x, low);
    let column_y = shufps(moved, rows[2], 0xd4);
    let column_z = shufps(high, rows[2], 0xe4);
    let by_y = mul4(splat(v, 1), column_y);
    let by_x = mul4(splat(v, 0), column_x);
    let by_z = mul4(splat(v, 2), column_z);
    add4(add4(by_y, by_x), by_z)
}
fn splat(v: Vec4, lane: usize) -> Vec4 {
    [v[lane]; 4]
}
fn xor_mask(e: &Engine, v: Vec4, mask: u32) -> Vec4 {
    let mut result = v;
    for (lane, value) in result.iter_mut().enumerate() {
        *value = f32::from_bits(
            value.to_bits()
                ^ e.mem
                    .u32(mask + 4 * u32::try_from(lane).expect("index fits in a game word")),
        );
    }
    result
}
fn add4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] + b[i])
}
fn load_vec4(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
fn movhlps(dst: Vec4, src: Vec4) -> Vec4 {
    [src[2], src[3], dst[2], dst[3]]
}
fn movlhps(dst: Vec4, src: Vec4) -> Vec4 {
    [dst[0], dst[1], src[0], src[1]]
}
fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}
fn shufps(dst: Vec4, src: Vec4, imm: u32) -> Vec4 {
    [
        dst[(imm & 3) as usize],
        dst[((imm >> 2) & 3) as usize],
        src[((imm >> 4) & 3) as usize],
        src[((imm >> 6) & 3) as usize],
    ]
}
fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
    for (i, lane) in v.into_iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            lane.to_bits(),
        );
    }
}
fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] - b[i])
}
fn unpckhps(dst: Vec4, src: Vec4) -> Vec4 {
    [dst[2], src[2], dst[3], src[3]]
}
fn unpcklps(dst: Vec4, src: Vec4) -> Vec4 {
    [dst[0], src[0], dst[1], src[1]]
}
// Typed from 00e61770
pub fn assigns_pointers_and_arrays_with_reference_counts(
    e: &mut Engine,
    this: Ptr,
    source: Ptr,
) -> Ptr {
    let t = this.addr();
    let s = source.addr();
    let word = e.mem.u16(s + 4);
    e.mem.set_u16(t + 4, word);
    let word = e.mem.u16(s + 6);
    e.mem.set_u16(t + 6, word);
    for (pointer, array, skip_same) in [(8u32, 0xcu32, false), (0x18, 0x1c, true)] {
        let incoming = e.mem.u32(s + pointer);
        add_reference(e, incoming);
        let old = e.mem.u32(t + pointer);
        remove_reference(e, old);
        let incoming = e.mem.u32(s + pointer);
        e.mem.set_u32(t + pointer, incoming);
        assign_reference_array(e, t + array, s + array, skip_same);
    }
    this
}

// Typed from 00e62b20
pub fn makes_the_support_point_of_the_difference(
    e: &mut Engine,
    this: Ptr,
    direction: Ptr,
    out: Ptr,
) {
    let t = this.addr();
    let o = out.addr();
    let negated = xor_mask(e, load_vec4(e, direction.addr()), SIGN_MASK);
    let rows = [
        load_vec4(e, t),
        load_vec4(e, t + 0x10),
        load_vec4(e, t + 0x20),
    ];
    let first_object = e.mem.u32(t + 0x54);
    let local = rotate_by_columns(rows, negated);
    e.with_stack(0x24, |e, frame| {
        let f = frame.addr();
        store_vec4(e, f + 4, local);
        e.vcall(first_object, 4, &args![direction, o + 0x10]);
        let second_object = e.mem.u32(t + 0x58);
        e.vcall(second_object, 4, &args![f + 4, f + 0x14]);
        let support = load_vec4(e, f + 0x14);
        let row1 = load_vec4(e, t + 0x10);
        let row0 = load_vec4(e, t);
        let by_y = mul4(splat(support, 1), row1);
        let by_x = mul4(splat(support, 0), row0);
        let row2 = load_vec4(e, t + 0x20);
        let sum = add4(by_y, by_x);
        let by_z = mul4(splat(support, 2), row2);
        let row3 = load_vec4(e, t + 0x30);
        let moved = add4(sum, add4(by_z, row3));
        let first = load_vec4(e, o + 0x10);
        store_vec4(e, o, sub4(first, moved));
        store_vec4(e, o + 0x20, support);
    });
}

// Typed from 00e62c10
pub fn appends_three_vectors_to_three_arrays(e: &mut Engine, this: Ptr, rows: Ptr) {
    let t = this.addr();
    let index = e.mem.u32(t + 0x6c);
    let offset = index << 4;
    let first = load_vec4(e, rows.addr());
    let array = e.mem.u32(t + 0x68);
    store_vec4(e, array.wrapping_add(offset), first);
    let second = load_vec4(e, rows.addr() + 0x10);
    let array = e.mem.u32(t + 0x60);
    store_vec4(e, array.wrapping_add(offset), second);
    let array = e.mem.u32(t + 0x64);
    let third = load_vec4(e, rows.addr() + 0x20);
    store_vec4(e, array.wrapping_add(offset), third);
    e.mem.set_u32(t + 0x6c, index.wrapping_add(1));
}
