//! `NavMeshBounds` (Xbox PDB): a box and the triangles that shape it, with its constructor,
//! destructor and reset, the containment test and the offset to the bounds, its saved data, the copy,
//! and its triangle array (`BSSimpleArray<NavMeshBounds::NavMeshBoundsTriangle,1024>`, 6-byte
//! elements) and vertex array (`BSSimpleArray<NiPoint3,1024>`).
//!
//! Floats: the offsets and the box height are one subtraction of two floats, stored, in plain
//! `f32`; the containment test's `z` bounds are a float and the exe's double 180 combined at the
//! thread's precision and compared before any store.

use super::layout::{SimpleArray, SimpleArrayImage};
use super::{copy_point, double_global, float_global, navmesh, point, pov, FAMILY, FLOAT_MAX};
use crate::culling::layout::{NiPoint3, NiPoint3Image};
use crate::native::{float_precision, round_to_24_bits};
use crate::{crt, dispatch, image, scene};
use engine_core::ptr::{Inline, Ptr};
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

image! {
    /// `NavMeshBounds` (Xbox PDB): the box, the triangles (three `u16` vertex indices each) and the
    /// vertices.
    pub struct NavMeshBounds / NavMeshBoundsImage: 0x38 {
        0x00 min: Inline<NiPoint3> = NiPoint3Image,
        0x0c max: Inline<NiPoint3> = NiPoint3Image,
        0x18 triangles: Inline<SimpleArray> = SimpleArrayImage,
        0x28 vertices: Inline<SimpleArray> = SimpleArrayImage,
    }
}

/// The triangle array's vtable.
const TRIANGLE_ARRAY_VTABLE: u32 = 0x0106_b28c;
/// `-FLT_MAX`.
const FLOAT_LOWEST: u32 = 0x0101_5f5c;
/// The double 180: the margin below and above the box's `z`.
const VERTICAL_MARGIN: u32 = 0x0104_ed58;
/// The zero vector.
const ZERO_VECTOR: u32 = 0x011f_426c;

/// Callees.
const TRIANGLE_ARRAY_INIT: u32 = 0x0069_d140;
const EDGE_POINT: u32 = 0x006b_9c20;
const POINT_NEW: u32 = 0x0068_15c0;
const ALLOCATE: u32 = 0x0040_1000;
const FREE: u32 = 0x0040_1030;
const MEMCPY_S: u32 = 0x004b_7580;
const SWAP_WORD: u32 = 0x0040_1080;
const SWAP_HALF: u32 = 0x0040_7a90;
const SAVE_SWAPS_BYTES: u32 = 0x0040_1500;
const STREAM_SWAPS_BYTES: u32 = 0x0040_1680;
const TRIANGLE_ARRAY_REALLOCATE: u32 = 0x005e_fc90;
const TRIANGLE_ARRAY_CONSTRUCT: u32 = 0x0069_d0f0;
const DESTRUCT_ELEMENTS: u32 = 0x0072_ba80;
const VERTEX_ARRAY_REALLOCATE: u32 = 0x006d_c590;
const VERTEX_ARRAY_CONSTRUCT: u32 = 0x0049_f8f0;
const VERTEX_ARRAY_COPY: u32 = 0x0069_cfe0;
const SLOT_ALLOCATE: u32 = 4;

fn count(e: &mut Engine, array: Ptr<SimpleArray>) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
}

fn is_empty(e: &mut Engine, array: Ptr<SimpleArray>) -> bool {
    typed_call!(
        scene::FAMILY,
        0x0076_b610,
        scene::helpers::word_8_is_zero(e, array.cast())
    )
}

fn clear_array(e: &mut Engine, array: Ptr<SimpleArray>, free: u8) {
    typed_call!(
        dispatch::FAMILY,
        0x0084_54f0,
        dispatch::refs::array_clear(e, array.cast(), free)
    );
}

fn vertex(e: &mut Engine, vertices: Ptr<SimpleArray>, index: u32) -> u32 {
    typed_call!(FAMILY, 0x006a_1440, navmesh::entry_12(e, vertices, index))
}

fn new_point(e: &mut Engine, at: u32, x: u32, y: u32, z: u32) -> Ptr<NiPoint3> {
    Ptr::new(typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, at, x, y, z)
    ))
}

fn swaps(e: &mut Engine) -> bool {
    e.call(SAVE_SWAPS_BYTES, &[]).bool()
}

fn stream_swaps(e: &mut Engine, stream: Ptr) -> bool {
    e.call(STREAM_SWAPS_BYTES, &args![stream]).bool()
}

fn swap_words(e: &mut Engine, at: u32) {
    for offset in [0u32, 4, 8] {
        e.call(SWAP_WORD, &args![at.wrapping_add(offset), 0u32]);
    }
}

fn swap_half(e: &mut Engine, at: u32) {
    e.call(SWAP_HALF, &args![at, 0u32]);
}

/// The byte count asked of `operator new`: `count * size`, or `0xffffffff` when it overflows.
fn allocation_size(count: u32, size: u32) -> u32 {
    count.saturating_mul(size)
}

/// The three corners of triangle `index` copied to the 36 bytes at `points`.
fn copy_triangle(e: &mut Engine, this: Ptr<NavMeshBounds>, index: u32, points: u32) {
    let triangles = this.at(NavMeshBounds::triangles);
    let vertices = this.at(NavMeshBounds::vertices);
    for corner in 0..3u32 {
        let triangle = typed_call!(FAMILY, 0x0069_ccf0, triangle_at(e, triangles, index));
        let at = u32::from(e.mem.u16(triangle.wrapping_add(2 * corner)));
        let from = vertex(e, vertices, at);
        copy_point(e, Ptr::new(from), Ptr::new(points + 0xc * corner));
    }
}

/// The height of the box: `max.z - min.z`.
fn height(e: &Engine, this: Ptr<NavMeshBounds>) -> f32 {
    let (min, max) = (this.at(NavMeshBounds::min), this.at(NavMeshBounds::max));
    e.get(max, NiPoint3::z) - e.get(min, NiPoint3::z)
}

/// The height test `006b9cf0` of `position` over the triangle at `points`, its result to `output`.
fn over_triangle(
    e: &mut Engine,
    points: u32,
    position: Ptr<NiPoint3>,
    output: u32,
    height: f32,
) -> bool {
    typed_call!(
        FAMILY,
        0x006b_9cf0,
        pov::height_in(
            e,
            Ptr::new(points),
            Ptr::new(points + 0xc),
            Ptr::new(points + 0x18),
            position,
            Ptr::new(output),
            height,
            height
        )
    )
}

// Typed from 0069bcf0
/// The constructor (`thiscall(bounds)`): the box from `-FLT_MAX` to `FLT_MAX` on each axis, then
/// the triangle array ([`triangle_array_new`]) and the vertex array (`0049f1c0`). Returns `this`.
pub fn new(e: &mut Engine, this: Ptr<NavMeshBounds>) -> Ptr<NavMeshBounds> {
    let lowest = x87_quiet_bits(e.global::<u32>(FLOAT_LOWEST));
    new_point(
        e,
        this.at(NavMeshBounds::min).addr(),
        lowest,
        lowest,
        lowest,
    );
    let highest = x87_quiet_bits(e.global::<u32>(FLOAT_MAX));
    new_point(
        e,
        this.at(NavMeshBounds::max).addr(),
        highest,
        highest,
        highest,
    );
    typed_call!(
        FAMILY,
        0x0069_cd10,
        triangle_array_new(e, this.at(NavMeshBounds::triangles))
    );
    typed_call!(
        scene::FAMILY,
        0x0049_f1c0,
        scene::containers::point_array_new(e, this.at(NavMeshBounds::vertices).cast())
    );
    this
}

// Typed from 0069bda0
/// The destructor (`thiscall(bounds)`): the vertex array (`0049f1f0`), then the triangle array
/// ([`triangle_array_drop`]).
pub fn destroy(e: &mut Engine, this: Ptr<NavMeshBounds>) {
    typed_call!(
        scene::FAMILY,
        0x0049_f1f0,
        scene::containers::point_array_destruct(e, this.at(NavMeshBounds::vertices).cast())
    );
    typed_call!(
        FAMILY,
        0x0069_cd40,
        triangle_array_drop(e, this.at(NavMeshBounds::triangles))
    );
}

// Typed from 0069be00
/// Resets the bounds (`thiscall(bounds)`): the constructor's box, built in temporaries and copied,
/// then both arrays emptied with their buffers freed (`008454f0` with 1).
pub fn reset(e: &mut Engine, this: Ptr<NavMeshBounds>) {
    e.with_stack(0x18, |e, temporaries| {
        let lowest = x87_quiet_bits(e.global::<u32>(FLOAT_LOWEST));
        let built = new_point(e, temporaries.addr() + 0xc, lowest, lowest, lowest);
        copy_point(e, built, this.at(NavMeshBounds::min));
        let highest = x87_quiet_bits(e.global::<u32>(FLOAT_MAX));
        let built = new_point(e, temporaries.addr(), highest, highest, highest);
        copy_point(e, built, this.at(NavMeshBounds::max));
    });
    clear_array(e, this.at(NavMeshBounds::vertices), 1);
    clear_array(e, this.at(NavMeshBounds::triangles), 1);
}

// Typed from 0069bea0
/// Whether the bounds hold `position` (`thiscall(bounds, position)`): `x` and `y` within the box
/// and `z` within it widened by the double 180 below and above, each widened bound rounded to the
/// thread's precision as `FSUB`/`FADD qword` round it (each comparison failing on a NaN); then true without vertices (`0076b610`), else when the height test `006b9cf0` (the box's height
/// twice) passes over one triangle.
pub fn contains(e: &mut Engine, this: Ptr<NavMeshBounds>, position: Ptr<NiPoint3>) -> bool {
    let (min, max) = (this.at(NavMeshBounds::min), this.at(NavMeshBounds::max));
    for axis in [NiPoint3::x, NiPoint3::y] {
        let p = e.get(position, axis);
        let within = e.get(min, axis) <= p && e.get(max, axis) >= p;
        if !within {
            return false;
        }
    }
    let round: fn(f64) -> f64 = if float_precision() {
        round_to_24_bits
    } else {
        std::convert::identity
    };
    let margin = double_global(e, VERTICAL_MARGIN);
    let z = f64::from(e.get(position, NiPoint3::z));
    let floor = round(f64::from(e.get(min, NiPoint3::z)) - margin);
    let above_floor = z >= floor;
    if !above_floor {
        return false;
    }
    let ceiling = round(f64::from(e.get(max, NiPoint3::z)) + margin);
    let below_ceiling = z <= ceiling;
    if !below_ceiling {
        return false;
    }
    if is_empty(e, this.at(NavMeshBounds::vertices)) {
        return true;
    }
    let height = height(e, this);
    let triangles = this.at(NavMeshBounds::triangles);
    e.with_stack(0x28, |e, locals| {
        let points = locals.addr();
        let output = points + 0x24;
        let mut index = 0u32;
        while index < count(e, triangles) {
            copy_triangle(e, this, index, points);
            if over_triangle(e, points, position, output, height) {
                return true;
            }
            index = index.wrapping_add(1);
        }
        false
    })
}

// Typed from 0069c070
/// The offset from `position` to the bounds (`thiscall(bounds, result, position)`), to `result`
/// (returned). Without vertices (`0076b610`): the zero vector `011f426c` inside the box; outside,
/// per axis `p - max` when `max < p`, else `p - min` when `min > p`, else 0, all three computed
/// before any is stored (`result` may overlap `position`). With vertices: `(0, 0,
/// h)` from the first triangle whose height test `006b9cf0` passes; else the closest of the
/// triangles' edge points (`006b9c20`, strictly nearer by squared distance from `FLT_MAX`) minus
/// the position.
pub fn offset(
    e: &mut Engine,
    this: Ptr<NavMeshBounds>,
    result: Ptr<NiPoint3>,
    position: Ptr<NiPoint3>,
) -> Ptr<NiPoint3> {
    let (min, max) = (this.at(NavMeshBounds::min), this.at(NavMeshBounds::max));
    let axes = [NiPoint3::x, NiPoint3::y, NiPoint3::z];
    if is_empty(e, this.at(NavMeshBounds::vertices)) {
        let inside = axes.iter().all(|&axis| {
            let p = e.get(position, axis);
            e.get(min, axis) <= p && e.get(max, axis) >= p
        });
        if inside {
            copy_point(e, Ptr::new(ZERO_VECTOR), result);
            return result;
        }
        let offsets = axes.map(|axis| {
            let p = e.get(position, axis);
            let (low, high) = (e.get(min, axis), e.get(max, axis));
            if high < p {
                p - high
            } else if low > p {
                p - low
            } else {
                0.0
            }
        });
        for (axis, offset) in axes.into_iter().zip(offsets) {
            e.set(result, axis, offset);
        }
        return result;
    }
    e.with_stack(0x4c, |e, locals| {
        let closest = locals.addr();
        let points = closest + 0xc;
        let edge_point = closest + 0x30;
        let difference = closest + 0x3c;
        let output = closest + 0x48;
        let mut best = float_global(e, FLOAT_MAX);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, closest));
        let triangles = this.at(NavMeshBounds::triangles);
        let mut index = 0u32;
        while index < count(e, triangles) {
            typed_call!(
                dispatch::FAMILY,
                0x0040_1050,
                dispatch::math::construct_array(e, points, 0xc, 3, POINT_NEW)
            );
            copy_triangle(e, this, index, points);
            let height = height(e, this);
            if over_triangle(e, points, position, output, height) {
                let z = e.mem.u32(output);
                new_point(e, result.addr(), 0, 0, x87_quiet_bits(z));
                return;
            }
            for edge in 0..3u32 {
                let next = (edge + 1) % 3;
                e.call(
                    EDGE_POINT,
                    &args![
                        edge_point,
                        position,
                        points + edge * 0xc,
                        points + next * 0xc
                    ],
                );
                let vector = typed_call!(
                    FAMILY,
                    0x0043_9ef0,
                    point::subtract(e, position, Ptr::new(difference), Ptr::new(edge_point))
                );
                let distance = typed_call!(FAMILY, 0x004a_7290, point::length_squared(e, vector));
                if best > distance {
                    copy_point(e, Ptr::new(edge_point), Ptr::new(closest));
                    best = distance;
                }
            }
            index = index.wrapping_add(1);
        }
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            point::subtract(e, Ptr::new(closest), result, position)
        );
    });
    result
}

// Typed from 0069c460
/// The size of the saved data (`thiscall(bounds)`): 0x1c (the box and two counts), 12 bytes per
/// vertex and 6 per triangle.
pub fn save_size(e: &mut Engine, this: Ptr<NavMeshBounds>) -> u32 {
    let vertices = count(e, this.at(NavMeshBounds::vertices));
    let size = vertices.wrapping_mul(0xc).wrapping_add(0x1c);
    let triangles = count(e, this.at(NavMeshBounds::triangles));
    triangles.wrapping_mul(6).wrapping_add(size)
}

// Typed from 0069c4c0
/// Saves the bounds to `buffer` (`thiscall(bounds, buffer)`): the box, the vertex and triangle
/// counts as `u16`, then with vertices (`0076b610`) the vertices and the triangles, each copied
/// through a temporary byte-swapped when `00401500` says so, then out (`00401460`).
pub fn save(e: &mut Engine, this: Ptr<NavMeshBounds>, buffer: u32) {
    let mut out = buffer;
    e.with_stack(0x10, |e, locals| {
        let vector = locals.addr();
        let held = vector + 0xc;
        for corner in [NavMeshBounds::min, NavMeshBounds::max] {
            copy_point(e, this.at(corner), Ptr::new(vector));
            if swaps(e) {
                swap_words(e, vector);
            }
            memcpy(e, out, vector, 0xc);
            out = out.wrapping_add(0xc);
        }
        for array in [NavMeshBounds::vertices, NavMeshBounds::triangles] {
            #[allow(clippy::cast_possible_truncation)]
            let size = count(e, this.at(array)) as u16;
            e.mem.set_u16(held, size);
            if swaps(e) {
                swap_half(e, held);
            }
            memcpy(e, out, held, 2);
            out = out.wrapping_add(2);
        }
    });
    let vertices = this.at(NavMeshBounds::vertices);
    if is_empty(e, vertices) {
        return;
    }
    let n = count(e, vertices);
    let bytes = n.wrapping_mul(0xc);
    let block = e.call(ALLOCATE, &args![allocation_size(n, 0xc)]).u32();
    if block != 0 {
        typed_call!(
            dispatch::FAMILY,
            0x0040_1050,
            dispatch::math::construct_array(e, block, 0xc, n as i32, POINT_NEW)
        );
    }
    let first = vertex(e, vertices, 0);
    memcpy(e, block, first, bytes);
    if swaps(e) {
        for index in 0..n {
            swap_words(e, index.wrapping_mul(0xc).wrapping_add(block));
        }
    }
    memcpy(e, out, block, bytes);
    out = out.wrapping_add(bytes);
    e.call(FREE, &args![block]);

    let triangles = this.at(NavMeshBounds::triangles);
    let n = count(e, triangles);
    let bytes = n.wrapping_mul(6);
    let block = e.call(ALLOCATE, &args![allocation_size(n, 6)]).u32();
    let first = typed_call!(FAMILY, 0x0069_ccf0, triangle_at(e, triangles, 0));
    memcpy(e, block, first, bytes);
    if swaps(e) {
        for index in 0..n {
            for corner in 0..3u32 {
                let half = index
                    .wrapping_mul(6)
                    .wrapping_add(block)
                    .wrapping_add(corner * 2);
                swap_half(e, half);
            }
        }
    }
    memcpy(e, out, block, bytes);
    e.call(FREE, &args![block]);
}

/// `00401460(to, from, n)`: the game's `memcpy` wrapper.
fn memcpy(e: &mut Engine, to: u32, from: u32, n: u32) {
    typed_call!(
        crt::FAMILY,
        0x0040_1460,
        crt::mem::memcpy_wrapper(e, Ptr::new(to), Ptr::new(from), n)
    );
}

// Typed from 0069c8f0
/// Loads the bounds from `data` (`thiscall(bounds, data, stream, unused)`, the layout [`save`]
/// writes): [`reset`], the box, both arrays sized to the saved counts ([`vertex_array_set_size`],
/// [`triangle_array_set_size`], shrinking) and with vertices the vertices and the triangles copied
/// in (`004b7580`). Words and halves are byte-swapped when the stream says so (`00401680`).
pub fn load(e: &mut Engine, this: Ptr<NavMeshBounds>, data: u32, stream: Ptr, _unused: u32) {
    typed_call!(FAMILY, 0x0069_be00, reset(e, this));
    let mut data = data;
    for corner in [NavMeshBounds::min, NavMeshBounds::max] {
        let field = this.at(corner);
        copy_point(e, Ptr::new(data), field);
        if stream_swaps(e, stream) {
            swap_words(e, field.addr());
        }
        data = data.wrapping_add(0xc);
    }
    let vertices = this.at(NavMeshBounds::vertices);
    let triangles = this.at(NavMeshBounds::triangles);
    e.with_stack(8, |e, locals| {
        let vertex_count = locals.addr();
        let triangle_count = vertex_count + 4;

        let saved = e.mem.u16(data);
        e.mem.set_u16(vertex_count, saved);
        if stream_swaps(e, stream) {
            swap_half(e, vertex_count);
        }
        let n = u32::from(e.mem.u16(vertex_count));
        typed_call!(
            FAMILY,
            0x0069_cea0,
            vertex_array_set_size(e, vertices, n, 1)
        );
        data = data.wrapping_add(2);

        let saved = e.mem.u16(data);
        e.mem.set_u16(triangle_count, saved);
        if stream_swaps(e, stream) {
            swap_half(e, triangle_count);
        }
        let n = u32::from(e.mem.u16(triangle_count));
        typed_call!(
            FAMILY,
            0x0069_cd60,
            triangle_array_set_size(e, triangles, n, 1)
        );
        data = data.wrapping_add(2);

        if is_empty(e, vertices) {
            return;
        }
        let bytes = count(e, vertices).wrapping_mul(0xc);
        let room = count(e, vertices).wrapping_mul(0xc);
        let first = vertex(e, vertices, 0);
        e.call(MEMCPY_S, &args![first, room, data, bytes]);
        if stream_swaps(e, stream) {
            let mut index = 0u32;
            while index < u32::from(e.mem.u16(vertex_count)) {
                for offset in [0u32, 4, 8] {
                    let at = vertex(e, vertices, index);
                    e.call(SWAP_WORD, &args![at.wrapping_add(offset), 0u32]);
                }
                index = index.wrapping_add(1);
            }
        }
        let advance = count(e, vertices).wrapping_mul(0xc);
        data = data.wrapping_add(advance);

        let bytes = count(e, triangles).wrapping_mul(6);
        let room = count(e, triangles).wrapping_mul(6);
        let first = typed_call!(FAMILY, 0x0069_ccf0, triangle_at(e, triangles, 0));
        e.call(MEMCPY_S, &args![first, room, data, bytes]);
        if stream_swaps(e, stream) {
            let mut index = 0u32;
            while index < u32::from(e.mem.u16(triangle_count)) {
                for offset in [0u32, 2, 4] {
                    let at = typed_call!(FAMILY, 0x0069_ccf0, triangle_at(e, triangles, index));
                    swap_half(e, at.wrapping_add(offset));
                }
                index = index.wrapping_add(1);
            }
        }
        count(e, triangles);
    });
}

// Typed from 0069cc80
/// Copies the bounds into `other` (`thiscall(bounds, other)`): the box's words, the vertex array
/// (`0069cfe0`) and the triangle array ([`triangle_array_copy`]).
pub fn copy(e: &mut Engine, this: Ptr<NavMeshBounds>, other: Ptr<NavMeshBounds>) {
    copy_point(e, this.at(NavMeshBounds::min), other.at(NavMeshBounds::min));
    copy_point(e, this.at(NavMeshBounds::max), other.at(NavMeshBounds::max));
    let (from, to) = (
        this.at(NavMeshBounds::vertices),
        other.at(NavMeshBounds::vertices),
    );
    e.call(VERTEX_ARRAY_COPY, &args![from, to]);
    let (from, to) = (
        this.at(NavMeshBounds::triangles),
        other.at(NavMeshBounds::triangles),
    );
    typed_call!(FAMILY, 0x0069_d050, triangle_array_copy(e, from, to));
}

// Typed from 0069ccf0
/// The address of triangle `index` (`thiscall(array, index)`): the buffer plus `index * 6`.
pub fn triangle_at(e: &mut Engine, this: Ptr<SimpleArray>, index: u32) -> u32 {
    index
        .wrapping_mul(6)
        .wrapping_add(e.get(this, SimpleArray::data))
}

// Typed from 0069cd10
/// The triangle array's constructor (`thiscall(array)`): its vtable, then `0069d140(0, 0)`.
/// Returns `this`.
pub fn triangle_array_new(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    e.set(this, SimpleArray::vtable, TRIANGLE_ARRAY_VTABLE);
    e.call(TRIANGLE_ARRAY_INIT, &args![this, 0u32, 0u32]);
    this
}

// Typed from 0069cd40
/// The triangle array's destructor (`thiscall(array)`): its vtable, then emptied with the buffer
/// freed (`008454f0` with 1).
pub fn triangle_array_drop(e: &mut Engine, this: Ptr<SimpleArray>) {
    e.set(this, SimpleArray::vtable, TRIANGLE_ARRAY_VTABLE);
    clear_array(e, this, 1);
}

/// `BSSimpleArray::SetSize(count, shrink)` for `size`-byte elements, with the array's reallocation
/// and element construction.
fn set_size(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    count: u32,
    shrink: u8,
    size: u32,
    reallocate: u32,
    construct: u32,
) {
    if count == 0 {
        clear_array(e, this, shrink);
        return;
    }
    let grow = |e: &mut Engine| {
        let held = e.get(this, SimpleArray::size);
        let at = held
            .wrapping_mul(size)
            .wrapping_add(e.get(this, SimpleArray::data));
        e.call(construct, &args![this, at, count.wrapping_sub(held)]);
        e.set(this, SimpleArray::size, count);
    };
    if count > e.get(this, SimpleArray::capacity) {
        if e.get(this, SimpleArray::capacity) == 0 {
            let data = e.vcall(this.addr(), SLOT_ALLOCATE, &args![count]).u32();
            e.set(this, SimpleArray::data, data);
        } else {
            let held = e.get(this, SimpleArray::size);
            e.call(reallocate, &args![this, count, held]);
        }
        e.set(this, SimpleArray::capacity, count);
        grow(e);
    } else if count < e.get(this, SimpleArray::size) {
        let held = e.get(this, SimpleArray::size);
        let at = count
            .wrapping_mul(size)
            .wrapping_add(e.get(this, SimpleArray::data));
        e.call(
            DESTRUCT_ELEMENTS,
            &args![this, at, held.wrapping_sub(count)],
        );
        e.set(this, SimpleArray::size, count);
        if shrink != 0 && count <= e.get(this, SimpleArray::capacity) >> 2 {
            e.call(reallocate, &args![this, count, count]);
            e.set(this, SimpleArray::capacity, count);
        }
    } else {
        grow(e);
    }
}

// Typed from 0069cd60
/// The triangle array's `SetSize` (`thiscall(array, count, shrink)`): 0 empties it (`008454f0`);
/// above the capacity a buffer from the allocate slot (none yet) or the reallocation `005efc90`,
/// and the new elements built (`0069d0f0`); below the size the rest destroyed (`0072ba80`) and,
/// shrinking to a quarter of the capacity or less, the buffer reallocated to the count; else the new
/// elements built.
pub fn triangle_array_set_size(e: &mut Engine, this: Ptr<SimpleArray>, count: u32, shrink: u8) {
    set_size(
        e,
        this,
        count,
        shrink,
        6,
        TRIANGLE_ARRAY_REALLOCATE,
        TRIANGLE_ARRAY_CONSTRUCT,
    );
}

// Typed from 0069cea0
/// The vertex array's `SetSize` (`thiscall(array, count, shrink)`): as
/// [`triangle_array_set_size`] with 12-byte elements, the reallocation `006dc590` and the
/// construction `0049f8f0`.
pub fn vertex_array_set_size(e: &mut Engine, this: Ptr<SimpleArray>, count: u32, shrink: u8) {
    set_size(
        e,
        this,
        count,
        shrink,
        0xc,
        VERTEX_ARRAY_REALLOCATE,
        VERTEX_ARRAY_CONSTRUCT,
    );
}

// Typed from 0069d050
/// Copies the triangle array into `destination` (`thiscall(array, destination)`): sizes it
/// ([`triangle_array_set_size`] with the count and 1), then each triangle's word and half to
/// [`triangle_at`] of the destination, the count read again on each pass.
pub fn triangle_array_copy(e: &mut Engine, this: Ptr<SimpleArray>, destination: Ptr<SimpleArray>) {
    let n = e.get(this, SimpleArray::size);
    typed_call!(
        FAMILY,
        0x0069_cd60,
        triangle_array_set_size(e, destination, n, 1)
    );
    let mut index = 0u32;
    while index < e.get(this, SimpleArray::size) {
        let source = e
            .get(this, SimpleArray::data)
            .wrapping_add(index.wrapping_mul(6));
        let target = typed_call!(FAMILY, 0x0069_ccf0, triangle_at(e, destination, index));
        let word = e.mem.u32(source);
        e.mem.set_u32(target, word);
        let half = e.mem.u16(source.wrapping_add(4));
        e.mem.set_u16(target.wrapping_add(4), half);
        index = index.wrapping_add(1);
    }
}
