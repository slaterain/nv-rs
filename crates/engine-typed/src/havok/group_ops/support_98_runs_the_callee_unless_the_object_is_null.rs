use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SUBPART_SIZE: u32 = 0x38;
fn subpart_of(key: u32, bits: u32) -> u32 {
    key >> (0x20u32.wrapping_sub(bits) & 31)
}
fn triangle_in_subpart(key: u32, bits: u32) -> u32 {
    (0xffff_ffffu32 >> (bits & 31)) & key
}
const SLOT_GET_TRIANGLE: u32 = 0x14;
const SLOT_NEXT_KEY: u32 = 0x0c;
fn triangle_is_degenerate(e: &mut Engine, triangle: u32, flag: u32) -> bool {
    let tolerance = tolerance_bits(e);
    let at = typed_call!(
        FAMILY,
        0x00ce_b8d0,
        crate::havok::scene_ops::hkptriangleutil::hkp_triangle_util_is_degenerate(
            e,
            Ptr::new(flag),
            Ptr::new(triangle + 0x20),
            Ptr::new(triangle + 0x30),
            Ptr::new(triangle + 0x40),
            f32::from_bits(tolerance)
        )
    )
    .addr();
    e.mem.u8(at) != 0
}
fn with_aligned_frame<R>(e: &mut Engine, below: u32, f: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(below + 0x10, |e, raw| {
        let boundary = (raw.addr() + below + 0xf) & !0xf;
        f(e, boundary - below)
    })
}
fn tolerance_bits(e: &Engine) -> u32 {
    x87_quiet_bits(e.mem.u32(DEGENERATE_TOLERANCE))
}
const DEGENERATE_TOLERANCE: u32 = 0x011b_2e90;
const ZERO_FLOAT: u32 = 0x0101_1d78;
fn max_lane(dst: f32, src: f32) -> f32 {
    if dst > src {
        dst
    } else {
        src
    }
}
fn min_lane(dst: f32, src: f32) -> f32 {
    if dst < src {
        dst
    } else {
        src
    }
}
fn load_vec4(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
type Vec4 = [f32; 4];
fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
    for (i, lane) in v.into_iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            lane.to_bits(),
        );
    }
}
const LARGEST_FLOAT: u32 = 0x0104_da48;
const SMALLEST_FLOAT: u32 = 0x0104_e148;
fn triangle_vertices(e: &Engine, subpart: u32, triangle: u32) -> [u32; 3] {
    let stride = e.mem.u32(subpart + 0x14);
    let indices = stride
        .wrapping_mul(triangle)
        .wrapping_add(e.mem.u32(subpart + 0xc));
    let scale = e.mem.u32(subpart + 4);
    let wide = e.mem.u8(subpart + 0x10) != 1;
    let base = e.mem.u32(subpart);
    [0u32, 1, 2].map(|i| {
        let index = if wide {
            e.mem.u32(indices + 4 * i)
        } else {
            u32::from(e.mem.u16(indices + 2 * i))
        };
        index.wrapping_mul(scale).wrapping_add(base)
    })
}
fn add4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] + b[i])
}
fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] - b[i])
}
const TRIANGLE_SHAPE_VTABLE: u32 = 0x010c_749c;
// Typed from 00dccae0
pub fn runs_the_callee_unless_the_object_is_null(e: &mut Engine, object: Ptr, finishing: u32) {
    if object.addr() != 0 {
        typed_call!(
            FAMILY,
            0x00cb_0a70,
            crate::havok::dispatch_ops::hkstringptr::returns_this_and_changes_nothing(
                e,
                Ptr::new(object.addr() + 4),
                finishing
            )
        );
    }
}

// Typed from 00dccb10
pub fn hands_the_object_to_the_callee(e: &mut Engine, object: Ptr) -> u32 {
    e.call(0x00cb_0c00, &args![object.addr() + 4]).u32()
}

// Typed from 00dccb70
pub fn a_welding_value_is_stored_at_the_triangles_slot(
    e: &mut Engine,
    this: u32,
    key: u32,
    weld: u32,
) {
    let bits = e.mem.u32(this + 0x30);
    let welding = e.mem.u32(this + 0x40);
    let subparts = e.mem.u32(this + 0x34);
    let subpart = subpart_of(key, bits);
    let first = e.mem.u32(
        subparts
            .wrapping_add(subpart.wrapping_mul(SUBPART_SIZE))
            .wrapping_add(0x34),
    );
    let index = triangle_in_subpart(key, bits).wrapping_add(first);
    e.mem.set_u16(
        welding.wrapping_add(index.wrapping_mul(2)),
        u16::from_le_bytes([weld.to_le_bytes()[0], weld.to_le_bytes()[1]]),
    );
}

// Typed from 00dccbc0
pub fn the_first_triangle_is_checked_only_when_there_are_subparts(
    e: &mut Engine,
    this: u32,
) -> u32 {
    if e.mem.u32(this + 0x28) == 0 {
        return 0xffff_ffff;
    }
    // The exe aligns ESP, then `SUB ESP,0x20c` and one push: a 0x210-byte frame, the triangle
    // buffer at +0x10 (00dccbe2), the answer byte at +0xf (00dccc03).
    let degenerate = with_aligned_frame(e, 0x210, |e, frame| {
        let triangle = e
            .vcall(this, SLOT_GET_TRIANGLE, &args![0u32, frame + 0x10])
            .u32();
        triangle_is_degenerate(e, triangle, frame + 0xf)
    });
    if !degenerate {
        return 0;
    }
    e.vcall(this, SLOT_NEXT_KEY, &args![0u32]).u32()
}

// Typed from 00dccd00
pub fn a_table_word_is_answered_through_the_interface(e: &mut Engine, this: u32, key: u32) -> u32 {
    let object = this.wrapping_sub(0x10);
    let slot = typed_call!(FAMILY,0x00dc_d410, crate::havok::sdk::support_98_mode_six_frees_the_welding_array::a_material_is_read_as_a_byte_or_a_halfword(e, object, key));
    if slot != 0xffff_ffff {
        let subparts = e.mem.u32(object + 0x34);
        let bits = e.mem.u32(object + 0x30);
        let subpart = subparts.wrapping_add(subpart_of(key, bits).wrapping_mul(SUBPART_SIZE));
        let stride = e.mem.u32(subpart + 0x2c);
        let table = e.mem.u32(subpart + 0x28);
        let at = stride.wrapping_mul(slot).wrapping_add(table);
        if at != 0 {
            return e.mem.u32(at);
        }
    }
    0
}

// Typed from 00dccd50
pub fn a_vertex_is_scaled_transformed_and_merged_into_the_bounds(
    e: &mut Engine,
    vertex: u32,
    scale: u32,
    bounds: u32,
    transform: u32,
) {
    let zero = e.mem.u32(ZERO_FLOAT);
    let mut lanes = [0u32; 4];
    for (lane, slot) in lanes.iter_mut().take(3).enumerate() {
        let a = e
            .mem
            .u32(vertex + 4 * u32::try_from(lane).expect("index fits in a game word"));
        let b = e
            .mem
            .u32(scale + 4 * u32::try_from(lane).expect("index fits in a game word"));
        *slot = store_float(rounded(x87_load32(a) * x87_m32(b)));
    }
    lanes[3] = zero;
    // The exe aligns ESP, then `SUB ESP,0x30`: a 0x30-byte frame, the scaled vertex at +0x10, the
    // transformed one at +0x20 (00dccd88..00dccd9b).
    with_aligned_frame(e, 0x30, |e, frame| {
        let local = frame + 0x10;
        let result = frame + 0x20;
        for (i, bits) in lanes.into_iter().enumerate() {
            e.mem.set_u32(
                local + 4 * u32::try_from(i).expect("index fits in a game word"),
                bits,
            );
        }
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(result),
                Ptr::new(transform),
                Ptr::new(local)
            )
        );
        let transformed = load_vec4(e, result);
        let minimum = load_vec4(e, bounds);
        let merged: Vec4 = [0, 1, 2, 3].map(|i| min_lane(minimum[i], transformed[i]));
        store_vec4(e, bounds, merged);
        let maximum = load_vec4(e, bounds + 0x10);
        let merged: Vec4 = [0, 1, 2, 3].map(|i| max_lane(maximum[i], transformed[i]));
        store_vec4(e, bounds + 0x10, merged);
    });
}

// Typed from 00dccdd0
pub fn the_bounding_box_covers_every_triangle_and_the_margin(
    e: &mut Engine,
    this: u32,
    transform: u32,
    margin: f32,
    out: u32,
) {
    let largest = e.mem.u32(LARGEST_FLOAT);
    let zero = e.mem.u32(ZERO_FLOAT);
    let smallest = e.mem.u32(SMALLEST_FLOAT);
    for (i, bits) in [largest, largest, largest, zero].into_iter().enumerate() {
        e.mem.set_u32(
            out + 4 * u32::try_from(i).expect("index fits in a game word"),
            bits,
        );
    }
    for (i, bits) in [smallest, smallest, smallest, zero].into_iter().enumerate() {
        e.mem.set_u32(
            out + 0x10 + 4 * u32::try_from(i).expect("index fits in a game word"),
            bits,
        );
    }
    if e.mem.i32(this + 0x38) > 0 {
        let mut subpart_index = 0i32;
        loop {
            let subpart = e
                .mem
                .u32(this + 0x34)
                .wrapping_add((subpart_index as u32).wrapping_mul(SUBPART_SIZE));
            if e.mem.i32(subpart + 0x1c) > 0 {
                let mut triangle = 0i32;
                loop {
                    let vertices = triangle_vertices(e, subpart, triangle as u32);
                    for vertex in vertices {
                        typed_call!(FAMILY,0x00dc_cd50, crate::havok::group_ops::support_98_runs_the_callee_unless_the_object_is_null::a_vertex_is_scaled_transformed_and_merged_into_the_bounds(e, vertex, this + 0x20, out, transform));
                    }
                    triangle += 1;
                    if triangle >= e.mem.i32(subpart + 0x1c) {
                        break;
                    }
                }
            }
            subpart_index += 1;
            if subpart_index >= e.mem.i32(this + 0x38) {
                break;
            }
        }
    }
    let radius = e.mem.u32(this + 0x50);
    let expanded = f32::from_bits(store_float(rounded(
        x87_load32(radius) + x87_m32(margin.to_bits()),
    )));
    let splat = [expanded; 4];
    let minimum = load_vec4(e, out);
    store_vec4(e, out, sub4(minimum, splat));
    let maximum = load_vec4(e, out + 0x10);
    store_vec4(e, out + 0x10, add4(splat, maximum));
}

// Typed from 00dccf40
pub fn the_scale_vector_is_copied(e: &mut Engine, this: u32, source: u32) {
    for i in 0..4 {
        let word = e.mem.u32(source + 4 * i);
        e.mem.set_u32(this + 0x20 + 4 * i, word);
    }
}

// Typed from 00dccf60
pub fn the_child_shape_answers_the_buffer(e: &mut Engine, this: u32, key: u32, result: u32) -> u32 {
    let bits = e.mem.u32(this + 0x20);
    let triangle = triangle_in_subpart(key, bits);
    let subpart_index = subpart_of(key, bits);
    let subpart = e
        .mem
        .u32(this + 0x24)
        .wrapping_add(subpart_index.wrapping_mul(SUBPART_SIZE));
    let scale = e.mem.u32(subpart + 4);
    let pick = e.mem.u32(subpart + 0x18) & triangle;
    let stride = e.mem.u32(subpart + 0x14);
    let indices = stride
        .wrapping_mul(triangle)
        .wrapping_add(e.mem.u32(subpart + 0xc));
    let base = e.mem.u32(subpart);
    let wide = e.mem.u8(subpart + 0x10) != 1;
    let index_at = |e: &Engine, n: u32| {
        if wide {
            e.mem.u32(indices + 4 * n)
        } else {
            u32::from(e.mem.u16(indices + 2 * n))
        }
    };
    let first = index_at(e, 0);
    let second = index_at(e, pick + 1);
    let third = index_at(e, (pick ^ 1) + 1);
    let v0 = first.wrapping_mul(scale).wrapping_add(base);
    let v1 = second.wrapping_mul(scale).wrapping_add(base);
    let v2 = third
        .wrapping_mul(e.mem.u32(subpart + 4))
        .wrapping_add(e.mem.u32(subpart));
    let zero = e.mem.u32(ZERO_FLOAT);
    let factors = [
        e.mem.u32(this + 0x10),
        e.mem.u32(this + 0x14),
        e.mem.u32(this + 0x18),
    ];
    let mut vectors = [[0u32; 4]; 3];
    for lane in 0..3u32 {
        let factor = factors[lane as usize];
        // The first vertex loads its lane first; the second and third load the factor first
        // for lane 0 and the lane first for lanes 1 and 2 (the order of the exe's `FLD`s).
        let product = |vertex: u32, factor_first: bool| {
            let lane_bits = e.mem.u32(vertex + 4 * lane);
            let value = if factor_first {
                rounded(x87_load32(factor) * x87_m32(lane_bits))
            } else {
                rounded(x87_load32(lane_bits) * x87_m32(factor))
            };
            store_float(value)
        };
        vectors[0][lane as usize] = product(v0, false);
        vectors[1][lane as usize] = product(v1, lane == 0);
        vectors[2][lane as usize] = product(v2, lane == 0);
    }
    for vector in &mut vectors {
        vector[3] = zero;
    }
    let material = if e.mem.u32(this + 0x34) == 0 {
        0
    } else {
        let first = e.mem.u32(subpart + 0x34).wrapping_add(triangle);
        let welding = e.mem.u32(this + 0x30);
        u32::from(e.mem.u16(welding.wrapping_add(first.wrapping_mul(2))))
    };
    let target = if result == 0 {
        0
    } else {
        let radius = x87_quiet_bits(e.mem.u32(this + 0x40));
        let flag = e.mem.u8(this + 0x3c);
        e.mem.set_u32(result + 0x10, radius);
        e.mem.set_u16(result + 6, 1);
        e.mem.set_u32(result + 8, 0);
        e.mem.set_u32(result + 0xc, 3);
        e.mem.set_u32(result, TRIANGLE_SHAPE_VTABLE);
        e.mem.set_u16(
            result + 0x14,
            u16::from_le_bytes([material.to_le_bytes()[0], material.to_le_bytes()[1]]),
        );
        e.mem.set_u8(result + 0x16, flag);
        for i in 0..4 {
            e.mem.set_u32(result + 0x50 + 4 * i, 0);
        }
        e.mem.set_u8(result + 0x17, 0);
        result
    };
    for (n, vector) in vectors.into_iter().enumerate() {
        for (lane, bits) in vector.into_iter().enumerate() {
            e.mem.set_u32(
                target.wrapping_add(
                    0x20 + 0x10 * u32::try_from(n).expect("index fits in a game word")
                        + 4 * u32::try_from(lane).expect("index fits in a game word"),
                ),
                bits,
            );
        }
    }
    target
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
