use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
fn build_triangle_from_entry(
    e: &mut Engine,
    this: u32,
    out: u32,
    high: u32,
    index: u32,
    sub_index: u32,
) -> u32 {
    let low = index & e.mem.u32(this.wrapping_add(0x14));
    let first_entry = high.wrapping_sub(1);
    let entries = e.mem.u32(this.wrapping_add(0x68));
    let record = entries.wrapping_add(first_entry.wrapping_mul(0x50));
    let mut transform: [Vec4; 4] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0; 4],
    ];
    let transform_tag = e.mem.u16(record.wrapping_add(0x46));
    if transform_tag != 0xffff {
        let source =
            (u32::from(transform_tag) << 6).wrapping_add(e.mem.u32(this.wrapping_add(0x44)));
        transform = load_rows(e, source);
    }
    let entry_tag = e.mem.u16(record.wrapping_add(0x44));
    let entry_index = if entry_tag != 0xffff {
        u32::from(entry_tag)
    } else {
        first_entry
    };
    let scale = x87_quiet(e.mem.f32(this.wrapping_add(0x80)));
    let entry = entry_index
        .wrapping_mul(0x50)
        .wrapping_add(e.mem.u32(this.wrapping_add(0x68)));
    let words = e.mem.u32(entry.wrapping_add(0x34));
    let tail = e.mem.u16(words.wrapping_add(low.wrapping_mul(2)));
    let triangles = e.mem.u32(entry.wrapping_add(0x1c));
    e.mem.set_u16(out.wrapping_add(0x14), tail);
    let at = triangles.wrapping_add(low.wrapping_mul(2));
    let third = u32::from(e.mem.u16(at.wrapping_add(4))).wrapping_mul(3);
    let second = u32::from(e.mem.u16(at.wrapping_add(2))).wrapping_mul(3);
    let first = u32::from(e.mem.u16(at)).wrapping_mul(3);
    let (corners, factor) = e.with_stack(0x80, |e, frame| {
        let frame = frame.addr();
        let (matrix, third_corner, second_corner, first_corner) = (
            frame,
            frame.wrapping_add(0x40),
            frame.wrapping_add(0x50),
            frame.wrapping_add(0x60),
        );
        store_rows(e, matrix, &transform);
        typed_call!(FAMILY,0x00e3_cd50, crate::havok::dispatch_ops::support_113_quantised_box_takes_the_largest_triple_values::three_corners_are_scaled_and_offset(e, Ptr::new(entry), first, second, third, scale, first_corner, second_corner, third_corner));
        for corner in [first_corner, second_corner, third_corner] {
            typed_call!(FAMILY,0x00c7_f640, crate::havok::maths::set_transformed_pos(e, Ptr::new(corner), Ptr::new(matrix), Ptr::new(corner)));
        }
        let corners = [
            load_vec(e, first_corner),
            load_vec(e, second_corner),
            load_vec(e, third_corner),
        ];
        (corners, load_vec(e, this.wrapping_add(0xd0)))
    });
    let first_slot = sub_index.wrapping_add(1).wrapping_shl(5);
    let third_slot = (sub_index ^ 1).wrapping_add(1).wrapping_shl(5);
    store_vec(e, first_slot.wrapping_add(out), mulps(corners[0], factor));
    store_vec(e, out.wrapping_add(0x30), mulps(corners[1], factor));
    store_vec(e, third_slot.wrapping_add(out), mulps(corners[2], factor));
    out
}
fn build_triangle_from_table(e: &mut Engine, this: u32, out: u32, index: u32) -> u32 {
    let table = e.mem.u32(this.wrapping_add(0x5c));
    let entry = table.wrapping_add(index << 4);
    let tail = e.mem.u16(entry.wrapping_add(0xc));
    let first = e.mem.u16(entry);
    e.mem.set_u16(out.wrapping_add(0x14), tail);
    let vertices = e.mem.u32(this.wrapping_add(0x50));
    let vertex = load_vec(e, vertices.wrapping_add(u32::from(first) << 4));
    let second = e.mem.u16(entry.wrapping_add(2));
    let third = e.mem.u16(entry.wrapping_add(4));
    store_vec(e, out.wrapping_add(0x20), vertex);
    let vertex = load_vec(e, vertices.wrapping_add(u32::from(second) << 4));
    store_vec(e, out.wrapping_add(0x30), vertex);
    let vertex = load_vec(e, vertices.wrapping_add(u32::from(third) << 4));
    store_vec(e, out.wrapping_add(0x40), vertex);
    let factor = load_vec(e, this.wrapping_add(0xd0));
    let product = mulps(factor, load_vec(e, out.wrapping_add(0x20)));
    store_vec(e, out.wrapping_add(0x20), product);
    let product = mulps(load_vec(e, out.wrapping_add(0x30)), factor);
    store_vec(e, out.wrapping_add(0x30), product);
    let product = mulps(load_vec(e, out.wrapping_add(0x40)), factor);
    store_vec(e, out.wrapping_add(0x40), product);
    out
}
fn build_whole_shape(e: &mut Engine, this: u32, out: u32, index: u32) -> u32 {
    let mut transform = load_rows(e, DEFAULT_TRANSFORM);
    let result = if out != 0 {
        let radius = x87_quiet(e.mem.f32(this.wrapping_add(0x18)));
        typed_call!(
            FAMILY,
            0x00d5_9710,
            crate::havok::sdk::hkpconvexverticesshape::empties_the_shape(e, Ptr::new(out), radius)
        )
        .addr()
    } else {
        0
    };
    let records = e.mem.u32(this.wrapping_add(0x74));
    let record = (index << 6).wrapping_add(records);
    let transform_tag = e.mem.u16(record.wrapping_add(0x36));
    if transform_tag != 0xffff {
        let source =
            (u32::from(transform_tag) << 6).wrapping_add(e.mem.u32(this.wrapping_add(0x44)));
        transform = load_rows(e, source);
    }
    let record_tag = e.mem.u16(record.wrapping_add(0x34));
    let leaf_index = if record_tag != 0xffff {
        u32::from(record_tag)
    } else {
        index
    };
    let leaf = (leaf_index << 6).wrapping_add(records);
    let mut cursor = e.mem.u32(leaf.wrapping_add(0x10));
    let point_count = e.mem.i32(leaf.wrapping_add(0x14));
    let triples = point_count / 3;
    let batches = triples.wrapping_add(3) >> 2;
    let mut low = [f32::from_bits(e.mem.u32(BOX_MINIMUM_START)); 4];
    let mut high = [f32::from_bits(e.mem.u32(BOX_MAXIMUM_START)); 4];
    if batches > 0 {
        let scale = f32::from_bits(e.mem.u32(this.wrapping_add(0x80)));
        e.with_stack(0x90, |e, frame| {
            let frame = frame.addr();
            let position = frame.wrapping_add(0x40);
            let slots = frame.wrapping_add(0x50);
            store_rows(e, frame, &transform);
            let mut output = POINT_BUFFER + 0x10;
            let mut counter = 0i32;
            for _ in 0..batches {
                for slot in 0..4u32 {
                    let parts = quantised_parts(e, cursor);
                    let point = scaled_offset(e, parts, scale, leaf);
                    store_vec(e, position, point);
                    let slot_address = slots.wrapping_add(16 * slot);
                    typed_call!(
                        FAMILY,
                        0x00c7_f640,
                        crate::havok::maths::set_transformed_pos(
                            e,
                            Ptr::new(slot_address),
                            Ptr::new(frame),
                            Ptr::new(position)
                        )
                    );
                    let seen = load_vec(e, position);
                    low = minps(low, seen);
                    high = maxps(high, seen);
                    if counter < triples.wrapping_sub(1) {
                        counter += 1;
                        cursor = cursor.wrapping_add(6);
                    }
                }
                let [first, second, third, fourth] = load_rows(e, slots);
                let low_pair_a = shufps(first, second, 0x44);
                let high_pair_a = shufps(first, second, 0xee);
                let low_pair_b = shufps(third, fourth, 0x44);
                let high_pair_b = shufps(third, fourth, 0xee);
                let xs = shufps(low_pair_a, low_pair_b, 0x88);
                let ys = shufps(low_pair_a, low_pair_b, 0xdd);
                let zs = shufps(high_pair_a, high_pair_b, 0x88);
                store_vec(e, output.wrapping_sub(0x10), xs);
                store_vec(e, output, ys);
                store_vec(e, output.wrapping_add(0x10), zs);
                output = output.wrapping_add(0x30);
                let ws = shufps(high_pair_a, high_pair_b, 0xdd);
                store_rows(e, slots, &[xs, ys, zs, ws]);
            }
        });
    }
    e.mem.set_u32(result.wrapping_add(0x40), POINT_BUFFER);
    e.mem.set_u32(result.wrapping_add(0x44), batches as u32);
    e.mem.set_u32(result.wrapping_add(0x48), 8);
    e.mem.set_u32(result.wrapping_add(0x4c), triples as u32);
    e.mem.set_u32(result.wrapping_add(0x50), leaf);
    let half = load_vec(e, HALF_VECTOR);
    let extent = mulps(subps(high, low), half);
    store_vec(e, result.wrapping_add(0x20), extent);
    let half = load_vec(e, HALF_VECTOR);
    let centre = mulps(addps(high, low), half);
    store_vec(e, result.wrapping_add(0x30), centre);
    result
}
fn high_mask(shift: u32) -> u32 {
    1u32.wrapping_shl(0x20u32.wrapping_sub(shift))
        .wrapping_sub(1)
}
fn start_second_form(e: &mut Engine, this: u32, out: u32) {
    if out != 0 {
        let radius = x87_quiet(f32::from_bits(e.mem.u32(DEFAULT_RADIUS)));
        e.mem.set_f32(out.wrapping_add(0x10), radius);
        e.mem.set_u16(out.wrapping_add(6), 1);
        e.mem.set_u32(out.wrapping_add(8), 0);
        e.mem.set_u32(out.wrapping_add(0xc), 3);
        e.mem.set_u32(out, SECOND_FORM_VTABLE);
        e.mem.set_u16(out.wrapping_add(0x14), 0);
        e.mem.set_u8(out.wrapping_add(0x16), 6);
        store_vec(e, out.wrapping_add(0x50), [0.0; 4]);
        e.mem.set_u8(out.wrapping_add(0x17), 0);
    }
    let radius = x87_quiet(e.mem.f32(this.wrapping_add(0x18)));
    let flag = e.mem.u8(this.wrapping_add(0x1c));
    e.mem.set_f32(out.wrapping_add(0x10), radius);
    e.mem.set_u8(out.wrapping_add(0x16), flag);
}
const BOX_MAXIMUM_START: u32 = 0x0104_e148;
const BOX_MINIMUM_START: u32 = 0x0104_da48;
const DEFAULT_RADIUS: u32 = 0x011b_153c;
const DEFAULT_TRANSFORM: u32 = 0x0126_8370;
const HALF_VECTOR: u32 = 0x010c_71d0;
const POINT_BUFFER: u32 = 0x0126_ec10;
const SECOND_FORM_VTABLE: u32 = 0x010c_749c;
fn load_rows(e: &Engine, source: u32) -> [Vec4; 4] {
    std::array::from_fn(|row| {
        load_vec(
            e,
            source.wrapping_add(16 * u32::try_from(row).expect("index fits in a game word")),
        )
    })
}
fn quantised_parts(e: &Engine, address: u32) -> [f32; 3] {
    [
        f32::from(e.mem.u16(address)),
        f32::from(e.mem.u16(address.wrapping_add(2))),
        f32::from(e.mem.u16(address.wrapping_add(4))),
    ]
}
fn scaled_offset(e: &Engine, parts: [f32; 3], scale: f32, base: u32) -> Vec4 {
    let lane_three = f32::from_bits(e.mem.u32(LANE_THREE));
    let packed = [parts[0], parts[1], parts[2], lane_three];
    let scaled = mulps(packed, [scale; 4]);
    addps(scaled, load_vec(e, base))
}
fn store_rows(e: &mut Engine, target: u32, rows: &[Vec4; 4]) {
    for (row, vector) in rows.iter().enumerate() {
        store_vec(
            e,
            target.wrapping_add(16 * u32::try_from(row).expect("index fits in a game word")),
            *vector,
        );
    }
}
const LANE_THREE: u32 = 0x0101_1d78;
fn addps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a + b))
}
fn sse_lane(dest: f32, source: f32, op: fn(f32, f32) -> f32) -> f32 {
    if dest.is_nan() {
        sse_quiet(dest)
    } else if source.is_nan() {
        sse_quiet(source)
    } else {
        op(dest, source)
    }
}
fn sse_quiet(value: f32) -> f32 {
    f32::from_bits(value.to_bits() | 0x0040_0000)
}
fn load_vec(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(address.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}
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
fn mulps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a * b))
}
fn shufps(dest: Vec4, source: Vec4, selector: u8) -> Vec4 {
    [
        dest[usize::from(selector & 3)],
        dest[usize::from((selector >> 2) & 3)],
        source[usize::from((selector >> 4) & 3)],
        source[usize::from((selector >> 6) & 3)],
    ]
}
fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
    for (lane, part) in value.iter().enumerate() {
        e.mem.set_f32(
            address.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            *part,
        );
    }
}
fn subps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a - b))
}
// Typed from 00e3cd20
pub fn box_function_reads_the_table_inside_the_object(
    e: &mut Engine,
    this: Ptr,
    scale: f32,
    out: u32,
    factor: u32,
) {
    let table = this.addr().wrapping_add(0x10);
    typed_call!(FAMILY,0x00e3_cc20, crate::havok::dispatch_ops::support_113_quantised_box_takes_the_largest_triple_values::quantised_box_takes_the_largest_triple_values(e, table, this.addr(), x87_quiet(scale), out, factor));
}

// Typed from 00e3d3f0
pub fn whole_shape_writes_the_transposed_points_and_the_box(
    e: &mut Engine,
    this: Ptr,
    key: u32,
    out: u32,
) -> u32 {
    let this = this.addr();
    let shift = e.mem.u32(this.wrapping_add(0xc));
    let high = key.wrapping_shr(shift);
    let index = e.mem.u32(this.wrapping_add(0x10)) & key;
    let sub_index = (index as i32).wrapping_shr(e.mem.u32(this.wrapping_add(8))) as u32;
    let mask = high_mask(shift);
    if high == mask {
        return build_whole_shape(e, this, out, index);
    }
    start_second_form(e, this, out);
    if high == 0 {
        build_triangle_from_table(e, this, out, index)
    } else {
        build_triangle_from_entry(e, this, out, high, index, sub_index)
    }
}
