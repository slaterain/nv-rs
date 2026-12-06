//! SpeedTreeRT's indexed geometry (the Xbox PDB unit `SpeedTree/indexedgeometry`): `CIndexedGeometry`'s detail
//! levels and strips, the per-vertex arrays the branch builder fills (positions, normals, tangents,
//! binormals, colours, texture coordinates, wind data) and the wind effect on the coordinates.
//!
//! `CIndexedGeometry` (Xbox PDB) is 0x190 bytes on the PC: each of its fifteen `std::vector`s is 8
//! bytes larger than the Xbox PDB says. The fields read here: the retained texture coordinates flag
//! (`+0`), the wind engine (`+4`), the vertex weighting flag (`+8`), the per-vertex "wind computed"
//! bytes (`+0xc`), the valid flag (`+0x12`), the wind method (`+0x14`), the level count (`+0x20`),
//! the vertex counter (`+0x22`), the counter's detail level (`+0x24`), the strip counter (`+0x26`),
//! and the vectors: triangle counts (`+0x28`), strip lengths (`+0x40`), strips (`+0x58`), colours
//! (`+0x70`), coordinates (`+0x88`), original coordinates (`+0xa0`), normals (`+0xb8`), binormals
//! (`+0xd0`), tangents (`+0xe8`), texture coordinates (`+0x100`), original texture coordinates
//! (`+0x118`), texture indices (`+0x130`), second texture coordinates (`+0x148`), wind weights
//! (`+0x160`) and wind matrix indices (`+0x178`).

use super::branch::copy_float;
use super::branch::{checked_iterator, vector_at, vector_len, INVALID_PARAMETER};
use super::{geometry, speedtreert, FAMILY};
use crate::crt;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_add, x87_load32, x87_mul, x87_quiet_bits, x87_store32, x87_sub};
use engine_core::{args, typed_call, Engine};

/// The fields.
const RETAIN_TEX_COORDS: u32 = 0x00;
const WIND_ENGINE: u32 = 0x04;
const VERTEX_WEIGHTING: u32 = 0x08;
const WIND_COMPUTED: u32 = 0x0c;
const VALID: u32 = 0x12;
const WIND_METHOD: u32 = 0x14;
const LEVEL_COUNT: u32 = 0x20;
const VERTEX_COUNTER: u32 = 0x22;
const COUNTER_LEVEL: u32 = 0x24;
const STRIP_COUNTER: u32 = 0x26;
const TRIANGLE_COUNTS: u32 = 0x28;
const STRIP_LENGTHS: u32 = 0x40;
const STRIPS: u32 = 0x58;
const COLORS: u32 = 0x70;
const COORDS: u32 = 0x88;
const ORIGINAL_COORDS: u32 = 0xa0;
const NORMALS: u32 = 0xb8;
const BINORMALS: u32 = 0xd0;
const TANGENTS: u32 = 0xe8;
const TEX_COORDS: u32 = 0x100;
const ORIGINAL_TEX_COORDS: u32 = 0x118;
const TEX_INDICES: u32 = 0x130;
const TEX_COORDS_1: u32 = 0x148;
const WIND_WEIGHTS: u32 = 0x160;
const WIND_MATRIX_INDICES: u32 = 0x178;
/// `CWindEngine`'s starting matrix and matrix span.
const STARTING_MATRIX: u32 = 0x28;
const MATRIX_SPAN: u32 = 0x2c;
/// The `std::vector` instantiations of other units this one calls: the clears of the strip-length
/// and strip vectors, the by-value resizes of those vectors (`RET 0x1c`: the row vector's six
/// words after the count), the constructions of the row vectors, the growths of the int, short,
/// float and byte vectors, the pushes of a float and a byte, the colour push's slow path and the
/// word fill.
const GROW_FLOAT_VECTOR: u32 = 0x0060_b410;
const PUSH_FLOAT: u32 = 0x0065_78e0;
const FILL_WORDS: u32 = 0x00ac_3450;
/// `[011f8d88]`: the table of 0x40-byte wind matrices; `0101e568`: the colour scale (a double).
const WIND_MATRICES: u32 = 0x011f_8d88;
const COLOR_SCALE: u32 = 0x0101_e568;

/// The vertex counter, read afresh as the exe does.
#[inline]
fn vertex_counter(e: &Engine, base: u32) -> u32 {
    u32::from(e.mem.u16(base.wrapping_add(VERTEX_COUNTER)))
}

/// `push_back` of the float at `value` onto the float vector at `vector` (`006578e0`).
#[inline]
fn push_float(e: &mut Engine, vector: u32, value: u32) {
    e.call(PUSH_FLOAT, &args![vector, value]);
}

/// The three floats at `point` copied through the x87 into a local, then pushed one by one.
fn push_vec3_copy(e: &mut Engine, vector: u32, point: u32) {
    e.with_stack(0x0c, |e, local| {
        for axis in [0u32, 4, 8] {
            copy_float(e, local.addr() + axis, point.wrapping_add(axis));
        }
        for axis in [0u32, 4, 8] {
            push_float(e, vector, local.addr() + axis);
        }
    });
}

/// The low word of the vertex count (the coordinate count over three), as the exe keeps it.
#[allow(clippy::cast_possible_truncation)]
#[inline]
fn vertex_count(e: &Engine, base: u32) -> u16 {
    (vector_len(e, base.wrapping_add(COORDS), 4) / 3) as u16
}

/// The low byte of a word.
#[allow(clippy::cast_possible_truncation)]
#[inline]
fn low8(value: u32) -> u8 {
    value as u8
}

/// The resize receives the six words of the row vector by value.
fn resize_rows(e: &mut Engine, rows: u32, count: u16, strips: bool) {
    e.with_stack(0x18, |e, row| {
        if strips {
            typed_call!(
                FAMILY,
                0x00b1_7db0,
                super::branch_sort::construct_word_vector(e, row)
            );
        } else {
            typed_call!(
                FAMILY,
                0x00b3_36a0,
                super::run_00b32410::short_vector_default_construct(e, row.cast())
            );
        }
        let [w0, w1, w2, w3, w4, w5] =
            [0, 4, 8, 12, 16, 20].map(|offset| e.mem.u32(row.addr() + offset));
        let rows = Ptr::new(rows);
        let count = u32::from(count);
        if strips {
            typed_call!(
                FAMILY,
                0x00b3_2de0,
                super::run_00b32410::word_vectors_resize(e, rows, count, w0, w1, w2, w3, w4, w5)
            );
        } else {
            typed_call!(
                FAMILY,
                0x00b3_2880,
                super::run_00b32410::short_vectors_resize(e, rows, count, w0, w1, w2, w3, w4, w5)
            );
        }
    });
}

// Typed from 00b2fb30
/// `CIndexedGeometry::SetNumLodLevels` (Xbox PDB): the strip-length, strip and triangle-count
/// vectors emptied, the level count stored, the strip-length and strip vectors resized to `count`
/// empty rows (each a fresh row vector passed by value, `00b32880` and `00b32de0`), the triangle
/// counts grown to `count` zeros, and each triangle count zeroed.
pub fn set_num_lod_levels(e: &mut Engine, this: Ptr, count: u16) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00b3_19e0,
        super::strip_vectors::clear_lengths(e, Ptr::new(base.wrapping_add(STRIP_LENGTHS)))
    );
    typed_call!(
        FAMILY,
        0x00b3_2120,
        super::strip_vectors::clear_strips(e, Ptr::new(base.wrapping_add(STRIPS)))
    );
    typed_call!(
        FAMILY,
        0x00b3_2350,
        super::branch::clear_ints(e, Ptr::new(base.wrapping_add(TRIANGLE_COUNTS)))
    );
    e.mem.set_u16(base.wrapping_add(LEVEL_COUNT), count);
    resize_rows(e, base.wrapping_add(STRIP_LENGTHS), count, false);
    resize_rows(e, base.wrapping_add(STRIPS), count, true);
    typed_call!(
        FAMILY,
        0x00b3_33e0,
        super::run_00b32410::word_vector_resize(
            e,
            Ptr::new(base.wrapping_add(TRIANGLE_COUNTS)),
            u32::from(count),
            0u32
        )
    );
    let mut level = 0u32;
    while (level as i32) < i32::from(count) {
        let slot = vector_at(e, base.wrapping_add(TRIANGLE_COUNTS), level, 4);
        e.mem.set_u32(slot, 0);
        level += 1;
    }
}

/// One coordinate triple of `00b2fc50`: copied through the x87 into a local, multiplied by
/// `transform` (`00b05000`, into the slot after it), the product copied back into the local and the
/// local written over the triple with `memcpy`.
fn transform_triple(e: &mut Engine, point: u32, transform: Ptr) {
    e.with_stack(0x18, |e, frame| {
        let local = frame.addr();
        let slot = frame.addr() + 0x0c;
        for axis in [0u32, 4, 8] {
            copy_float(e, local + axis, point.wrapping_add(axis));
        }
        let product = typed_call!(
            FAMILY,
            0x00b0_5000,
            speedtreert::transform_point(e, Ptr::new(local), Ptr::new(slot), transform)
        )
        .addr();
        for axis in [0u32, 4, 8] {
            let word = e.mem.u32(product.wrapping_add(axis));
            e.mem.set_u32(local + axis, word);
        }
        typed_call!(
            crt::FAMILY,
            0x00ec_44d0,
            crt::mem::memcpy(e, point, local, 12)
        );
    });
}

// Typed from 00b2fc50
/// Every vertex's coordinate triple (`00b30f80`) transformed in place by `transform`; with vertex
/// weighting (`+8`) and original coordinates, the vertex's original triple (`00b31020`) too.
pub fn transform_coords(e: &mut Engine, this: Ptr, transform: Ptr) {
    let base = this.addr();
    let vertices = vertex_count(e, base);
    let mut vertex = 0i32;
    while vertex < i32::from(vertices) {
        let point = typed_call!(
            FAMILY,
            0x00b3_0f80,
            super::geometry_access::coordinates(e, this.cast(), vertex as u32)
        );
        transform_triple(e, point, transform);
        if e.mem.u8(base.wrapping_add(VERTEX_WEIGHTING)) != 0
            && vector_len(e, base.wrapping_add(ORIGINAL_COORDS), 4) != 0
        {
            let original =
                typed_call!(FAMILY, 0x00b3_1020, original_coords(e, this, vertex as u32));
            transform_triple(e, original.addr(), transform);
        }
        vertex += 1;
    }
}

// Typed from 00b2fdc0
/// A strip of detail level `level` at the strip counter (`+0x26`): the level's strip-length row
/// (`00b337f0`) and strip row (`00b333e0`) grown to the counter plus one, `length` and `address`
/// stored there, and `length - 2` added to the level's triangle count.
pub fn add_strip(e: &mut Engine, this: Ptr, level: u16, address: u32, length: u16) {
    let base = this.addr();
    let level = u32::from(level);
    let strip = |e: &Engine| u32::from(e.mem.u16(base.wrapping_add(STRIP_COUNTER)));
    let row = vector_at(e, base.wrapping_add(STRIP_LENGTHS), level, 0x18);
    let size = strip(e) + 1;
    typed_call!(
        FAMILY,
        0x00b3_37f0,
        super::run_00b32410::short_vector_resize(e, Ptr::new(row), size, 0u32)
    );
    let row = vector_at(e, base.wrapping_add(STRIP_LENGTHS), level, 0x18);
    let slot = vector_at(e, row, strip(e), 2);
    e.mem.set_u16(slot, length);
    let row = vector_at(e, base.wrapping_add(STRIPS), level, 0x18);
    let size = strip(e) + 1;
    typed_call!(
        FAMILY,
        0x00b3_33e0,
        super::run_00b32410::word_vector_resize(e, Ptr::new(row), size, 0u32)
    );
    let row = vector_at(e, base.wrapping_add(STRIPS), level, 0x18);
    let slot = vector_at(e, row, strip(e), 4);
    e.mem.set_u32(slot, address);
    let counts = vector_at(e, base.wrapping_add(TRIANGLE_COUNTS), level, 4);
    let total = u32::from(length)
        .wrapping_add(e.mem.u32(counts))
        .wrapping_sub(2);
    e.mem.set_u32(counts, total);
}

// Typed from 00b30020
/// The colour at `color` packed (`00b30060`) and appended to the colour vector (`00b32210`)
/// through a local.
pub fn add_color(e: &mut Engine, this: Ptr, color: Ptr) {
    let packed = typed_call!(FAMILY, 0x00b3_0060, pack_color(e, this, color));
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), packed);
        let colors = Ptr::new(this.addr().wrapping_add(COLORS));
        typed_call!(FAMILY, 0x00b3_2210, push_color(e, colors, slot));
    });
}

// Typed from 00b30060
/// Three float channels packed into `0xffBBGGRR`: each `FLD c; FMUL qword scale` truncated by
/// `_ftol2`, red the low byte, green shifted by 8, blue by 16, plus `0xff000000`. `this` is not read.
pub fn pack_color(e: &mut Engine, _this: Ptr, color: Ptr) -> u32 {
    let scale = e.mem.f64(COLOR_SCALE);
    let channel = |e: &mut Engine, offset: u32| {
        let value = x87_mul(
            x87_load32(e.mem.u32(color.addr().wrapping_add(offset))),
            scale,
        );
        crt::low_word(typed_call!(
            crt::FAMILY,
            0x00ec_62c0,
            crt::math::ftol2_sse(e, value)
        ))
    };
    let red = channel(e, 0);
    let green = channel(e, 4);
    let blue = channel(e, 8);
    red.wrapping_add(green << 8)
        .wrapping_add(blue << 16)
        .wrapping_add(0xff00_0000)
}

// Typed from 00b300c0
/// A vertex position appended to the coordinates (`+0x88`) as three floats copied through a local,
/// and to the original coordinates (`+0xa0`) with vertex weighting and wind method 1.
pub fn add_position(e: &mut Engine, this: Ptr, point: Ptr) {
    let base = this.addr();
    e.with_stack(0x0c, |e, local| {
        for axis in [0u32, 4, 8] {
            copy_float(e, local.addr() + axis, point.addr().wrapping_add(axis));
        }
        for axis in [0u32, 4, 8] {
            push_float(e, base.wrapping_add(COORDS), local.addr() + axis);
        }
        if e.mem.u8(base.wrapping_add(VERTEX_WEIGHTING)) != 0
            && e.mem.u32(base.wrapping_add(WIND_METHOD)) == 1
        {
            for axis in [0u32, 4, 8] {
                push_float(e, base.wrapping_add(ORIGINAL_COORDS), local.addr() + axis);
            }
        }
    });
}

// Typed from 00b30190
/// A normal appended to the normals (`+0xb8`), each float pushed from its place in `normal`.
pub fn add_normal(e: &mut Engine, this: Ptr, normal: Ptr) {
    for axis in [0u32, 4, 8] {
        push_float(
            e,
            this.addr().wrapping_add(NORMALS),
            normal.addr().wrapping_add(axis),
        );
    }
}

// Typed from 00b301f0
/// The texture coordinates (two floats at `coords`) of the vertex at the counter (`+0x22`): when
/// the counter is half the coordinate count the vectors are grown first (two floats; with a
/// texture index above -1 and retained coordinates also the index bytes and the original
/// coordinates). The index's low byte and the original coordinates are stored under the same
/// condition; the coordinates always, the second negated when `00b0d7a0` says so.
pub fn add_tex_coords(e: &mut Engine, this: Ptr, coords: Ptr, texture_index: i16) {
    let base = this.addr();
    let tex_coords = base.wrapping_add(TEX_COORDS);
    let originals = base.wrapping_add(ORIGINAL_TEX_COORDS);
    let indices = base.wrapping_add(TEX_INDICES);
    let retained =
        |e: &Engine| texture_index > -1 && e.mem.u8(base.wrapping_add(RETAIN_TEX_COORDS)) != 0;
    if vertex_counter(e, base) == vector_len(e, tex_coords, 4) >> 1 {
        let size = vector_len(e, tex_coords, 4).wrapping_add(2);
        e.call(GROW_FLOAT_VECTOR, &args![tex_coords, size, 0.0f32]);
        if retained(e) {
            let size = vector_len(e, indices, 1).wrapping_add(1);
            typed_call!(
                FAMILY,
                0x00b0_e200,
                super::basic_vectors::resize_bytes(e, Ptr::new(indices), size, 0)
            );
            let size = vector_len(e, originals, 4).wrapping_add(2);
            e.call(GROW_FLOAT_VECTOR, &args![originals, size, 0.0f32]);
        }
    }
    let at = coords.addr();
    if retained(e) {
        let slot = vector_at(e, indices, vertex_counter(e, base), 1);
        e.mem.set_u8(slot, low8(texture_index as u32));
        let slot = vector_at(e, originals, vertex_counter(e, base) << 1, 4);
        copy_float(e, slot, at);
        let index = vertex_counter(e, base).wrapping_mul(2).wrapping_add(1);
        let slot = vector_at(e, originals, index, 4);
        copy_float(e, slot, at.wrapping_add(4));
    }
    let slot = vector_at(e, tex_coords, vertex_counter(e, base) << 1, 4);
    copy_float(e, slot, at);
    let flip = (typed_call!(FAMILY, 0x00b0_d7a0, super::geometry_access::texture_flip(e)) != 0);
    let second = x87_quiet_bits(e.mem.u32(at.wrapping_add(4)));
    let second = if flip { second ^ 0x8000_0000 } else { second };
    let index = vertex_counter(e, base).wrapping_mul(2).wrapping_add(1);
    let slot = vector_at(e, tex_coords, index, 4);
    e.mem.set_u32(slot, second);
}

// Typed from 00b304f0
/// `CIndexedGeometry::AddVertexTexCoord1` (Xbox PDB): the two floats at `coords` appended to the
/// second texture coordinates (`+0x148`), the second negated (through a local) when `00b0d7a0`
/// says so.
pub fn add_tex_coord1(e: &mut Engine, this: Ptr, coords: Ptr) {
    let vector = this.addr().wrapping_add(TEX_COORDS_1);
    push_float(e, vector, coords.addr());
    if (typed_call!(FAMILY, 0x00b0_d7a0, super::geometry_access::texture_flip(e)) != 0) {
        let negated = x87_quiet_bits(e.mem.u32(coords.addr().wrapping_add(4))) ^ 0x8000_0000;
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), negated);
            push_float(e, vector, slot.addr());
        });
    } else {
        push_float(e, vector, coords.addr().wrapping_add(4));
    }
}

// Typed from 00b30560
/// A vertex's wind data: `1 - weight` appended to the wind weights (`+0x160`) and
/// `group % span + start` (a byte; the wind engine's matrix span and starting matrix) to the wind
/// matrix indices (`+0x178`), both through locals. A zero span is the exe's division fault.
pub fn add_wind(e: &mut Engine, this: Ptr, weight: f32, group: u8) {
    let base = this.addr();
    // `FLD weight; FLD1; FSUBRP`.
    let weight = x87_store32(x87_sub(1.0, x87_load32(weight.to_bits())));
    let wind = e.mem.u32(base.wrapping_add(WIND_ENGINE));
    let start = e.mem.u32(wind.wrapping_add(STARTING_MATRIX));
    let span = e.mem.u32(wind.wrapping_add(MATRIX_SPAN));
    let group = low8((u32::from(group) % span).wrapping_add(start));
    e.with_stack(8, |e, slots| {
        e.mem.set_u32(slots.addr(), weight);
        push_float(e, base.wrapping_add(WIND_WEIGHTS), slots.addr());
        e.mem.set_u8(slots.addr() + 4, group);
        typed_call!(
            FAMILY,
            0x00b0_dae0,
            super::basic_vectors::append_byte(
                e,
                Ptr::new(base.wrapping_add(WIND_MATRIX_INDICES)),
                Ptr::new(slots.addr() + 4)
            )
        );
    });
}

// Typed from 00b305f0
/// A tangent appended to the tangents (`+0xe8`), copied through a local.
pub fn add_tangent(e: &mut Engine, this: Ptr, tangent: Ptr) {
    push_vec3_copy(e, this.addr().wrapping_add(TANGENTS), tangent.addr());
}

// Typed from 00b30660
/// A binormal appended to the binormals (`+0xd0`), copied through a local.
pub fn add_binormal(e: &mut Engine, this: Ptr, binormal: Ptr) {
    push_vec3_copy(e, this.addr().wrapping_add(BINORMALS), binormal.addr());
}

// Typed from 00b306d0
/// `CIndexedGeometry::ResetStripCounter` (Xbox PDB): `level` the counter's detail level (`+0x24`),
/// the strip counter (`+0x26`) and the level's triangle count zeroed.
pub fn reset_strip_counter(e: &mut Engine, this: Ptr, level: u16) {
    let base = this.addr();
    e.mem.set_u16(base.wrapping_add(COUNTER_LEVEL), level);
    e.mem.set_u16(base.wrapping_add(STRIP_COUNTER), 0);
    let slot = vector_at(e, base.wrapping_add(TRIANGLE_COUNTS), u32::from(level), 4);
    e.mem.set_u32(slot, 0);
}

// Typed from 00b30730
/// The address of detail level `level`'s first strip pointer (the first element of its row of the
/// strip vector, `+0x58`), or null when that row is empty.
pub fn first_strip(e: &mut Engine, this: Ptr, level: u16) -> Ptr {
    let strips = this.addr().wrapping_add(STRIPS);
    let row = vector_at(e, strips, u32::from(level), 0x18);
    if vector_len(e, row, 4) == 0 {
        return Ptr::NULL;
    }
    let row = vector_at(e, strips, u32::from(level), 0x18);
    // The row was just found non-empty: the checked `[0]` never calls the invalid-parameter path.
    if vector_len(e, row, 4) == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    Ptr::new(e.mem.u32(row.wrapping_add(0x0c)))
}

// Typed from 00b30800
/// `CIndexedGeometry::ComputeWindEffect` (Xbox PDB): nothing (false) once the geometry is valid
/// (`+0x12`). Otherwise the per-vertex "wind computed" bytes allocated if missing and cleared, and
/// each vertex of each strip of level `level` not done yet moved from its original triple: the
/// original times the vertex's wind matrix (`00b05000`, the table at `[011f8d88]` by the vertex's
/// matrix index) blended back by the vertex's wind weight, `(rotated - original) * weight +
/// original` per axis (z, y, x), written with `memcpy`. Then the geometry is valid; true.
pub fn compute_wind_effect(e: &mut Engine, this: Ptr, level: u16) -> bool {
    let base = this.addr();
    if e.mem.u8(base.wrapping_add(VALID)) != 0 {
        return false;
    }
    let vertices = vertex_count(e, base);
    if e.mem.u32(base.wrapping_add(WIND_COMPUTED)) == 0 {
        let memory = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, u32::from(vertices))
        )
        .addr();
        e.mem.set_u32(base.wrapping_add(WIND_COMPUTED), memory);
    }
    let flags = |e: &Engine| e.mem.u32(base.wrapping_add(WIND_COMPUTED));
    let mut vertex = 0i32;
    while vertex < i32::from(vertices) {
        let at = flags(e).wrapping_add(vertex as u32);
        e.mem.set_u8(at, 0);
        vertex += 1;
    }
    // The rotated point (0x00), the callee's result slot (0x0c) and the blended point (0x18).
    e.with_stack(0x24, |e, frame| {
        let point = frame.addr();
        let slot = frame.addr() + 0x0c;
        let blended = frame.addr() + 0x18;
        let mut strip = 0i32;
        while strip
            < i32::from(typed_call!(
                FAMILY,
                0x00b0_a9a0,
                geometry::strip_count(e, this, level)
            ))
        {
            let mut index = 0i32;
            loop {
                let row = vector_at(e, base.wrapping_add(STRIP_LENGTHS), u32::from(level), 0x18);
                let length_slot = vector_at(e, row, strip as u32, 2);
                if index >= i32::from(e.mem.u16(length_slot)) {
                    break;
                }
                let row = vector_at(e, base.wrapping_add(STRIPS), u32::from(level), 0x18);
                let strip_slot = vector_at(e, row, strip as u32, 4);
                let indices = e.mem.u32(strip_slot);
                let vertex = u32::from(e.mem.u16(indices.wrapping_add(index as u32 * 2)));
                if e.mem.u8(flags(e).wrapping_add(vertex)) == 0 {
                    let weight_slot = vector_at(e, base.wrapping_add(WIND_WEIGHTS), vertex, 4);
                    let weight = x87_load32(e.mem.u32(weight_slot));
                    if vector_len(e, base.wrapping_add(ORIGINAL_COORDS), 4) == 0 {
                        e.call(INVALID_PARAMETER, &args![]);
                    }
                    let original = e
                        .mem
                        .u32(base.wrapping_add(ORIGINAL_COORDS + 0x0c))
                        .wrapping_add(vertex * 12);
                    for axis in [0u32, 4, 8] {
                        copy_float(e, point + axis, original.wrapping_add(axis));
                    }
                    let matrix_slot =
                        vector_at(e, base.wrapping_add(WIND_MATRIX_INDICES), vertex, 1);
                    let matrix_index = u32::from(e.mem.u8(matrix_slot));
                    let matrix = (matrix_index << 6).wrapping_add(e.mem.u32(WIND_MATRICES));
                    let rotated = typed_call!(
                        FAMILY,
                        0x00b0_5000,
                        speedtreert::transform_point(
                            e,
                            Ptr::new(point),
                            Ptr::new(slot),
                            Ptr::new(matrix)
                        )
                    )
                    .addr();
                    for axis in [0u32, 4, 8] {
                        let word = e.mem.u32(rotated.wrapping_add(axis));
                        e.mem.set_u32(point + axis, word);
                    }
                    for axis in [8u32, 4, 0] {
                        let from = x87_load32(e.mem.u32(original.wrapping_add(axis)));
                        let moved = x87_load32(e.mem.u32(point + axis));
                        let value = x87_add(x87_mul(x87_sub(moved, from), weight), from);
                        e.mem.set_u32(blended + axis, x87_store32(value));
                    }
                    if vector_len(e, base.wrapping_add(COORDS), 4) == 0 {
                        e.call(INVALID_PARAMETER, &args![]);
                    }
                    let destination = e
                        .mem
                        .u32(base.wrapping_add(COORDS + 0x0c))
                        .wrapping_add(vertex * 12);
                    typed_call!(
                        crt::FAMILY,
                        0x00ec_44d0,
                        crt::mem::memcpy(e, destination, blended, 12)
                    );
                    let at = flags(e).wrapping_add(vertex);
                    e.mem.set_u8(at, 1);
                }
                index += 1;
            }
            strip += 1;
        }
    });
    e.mem.set_u8(base.wrapping_add(VALID), 1);
    true
}

// Typed from 00b31020
/// The address of vertex `index`'s original triple (`+0xa0`'s first plus `index * 12`), after the
/// invalid-parameter call when that vector is empty.
pub fn original_coords(e: &mut Engine, this: Ptr, index: u32) -> Ptr {
    let vector = this.addr().wrapping_add(ORIGINAL_COORDS);
    if vector_len(e, vector, 4) == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    Ptr::new(
        e.mem
            .u32(vector.wrapping_add(0x0c))
            .wrapping_add(index.wrapping_mul(12)),
    )
}

// Typed from 00b32210
/// The colour vector's `push_back`: with spare room the word at `value` stored at the end
/// (`00ac3450`) and the end advanced; otherwise the checked insert (`00b33240`) at the end.
pub fn push_color(e: &mut Engine, this: Ptr, value: Ptr) {
    let base = this.addr();
    let size = vector_len(e, base, 4);
    let capacity = if e.mem.u32(base.wrapping_add(0x0c)) == 0 {
        0
    } else {
        let bytes = e
            .mem
            .u32(base.wrapping_add(0x14))
            .wrapping_sub(e.mem.u32(base.wrapping_add(0x0c))) as i32;
        (bytes >> 2) as u32
    };
    let last = e.mem.u32(base.wrapping_add(0x10));
    if size < capacity {
        e.call(FILL_WORDS, &args![last, 1u32, value]);
        e.mem.set_u32(base.wrapping_add(0x10), last.wrapping_add(4));
    } else {
        let proxy = checked_iterator(e, base, last);
        e.with_stack(8, |e, out| {
            typed_call!(
                FAMILY,
                0x00b3_3240,
                super::run_00b32410::word_vector_insert_one(
                    e,
                    this.cast(),
                    out.cast(),
                    proxy,
                    last,
                    value.addr()
                )
            );
        });
    }
}
