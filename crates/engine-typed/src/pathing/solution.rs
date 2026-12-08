//! `PathingSolution` (the pathingsolution unit of
//! `engine-fallout-pathfinding`): the object the pathing task hands back — two node arrays
//! (0x30-byte `VirtualPathingNode`s at +0x08, 0x3C-byte `PathingNode`s at +0x20), the door ids
//! at +0x30, the loaded virtual node indices and `bIncompletePath` at +0x40 — and what the game
//! does with the current nodes as a path: the nodes are joined by cubic Hermite curves whose
//! parameter runs from node to node, held in the 0x44-byte curve object whose four weights and
//! two position-and-tangent blocks [`CurveSegment`] lays out, plus the `BSSimpleArray` template
//! code of the two node arrays.
//!
//! Floats as [`super`]'s rule: the curve's weight and blend chains (a sum of products) run in
//! [`Real`] at the running thread's precision and store to a float where the exe does; the path
//! length accumulators add a callee's `float` result in `f64` and store to a float, as the exe's
//! `FADD`/`FSTP` pair does.

// The x87 comparisons (FCOMPP then a flag test) treat NaN as "less" or "not greater"; the
// negated forms below keep that, so the lint must not rewrite them.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use super::layout::{
    PathingLocation, PathingLocationImage, Point2, SimpleArray, SimpleArrayImage,
    VirtualPathingNode,
};
use super::FAMILY;
use super::{double_global, float, float_global, get, real};
use crate::culling::layout::{NiPoint3, NiPoint3Image};
use crate::image;
use crate::native::{float_precision, to_float, Real};
use engine_core::ptr::{Inline, Ptr};
use engine_core::typed::leaf;
use engine_core::x87::{x87_quiet, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

image! {
    /// `PathingSolution` (Xbox PDB), 0x44 bytes on PC: the `NiRefObject` base, the two node
    /// arrays, the loaded virtual node indices, the door ids and `bIncompletePath`.
    pub struct PathingSolution / PathingSolutionImage: 0x44 {
        0x00 head: [u32; 2],
        0x08 virtual_nodes: Inline<SimpleArray> = SimpleArrayImage,
        0x18 first_loaded: i32,
        0x1c last_loaded: i32,
        0x20 current_nodes: Inline<SimpleArray> = SimpleArrayImage,
        0x30 door_ids: Inline<SimpleArray> = SimpleArrayImage,
        0x40 incomplete: u8,
        0x41 pad: [u8; 3],
    }

    /// `PathingNode` (Xbox PDB), 0x3C bytes: flags, a `PathingLocation`, the tangent and the
    /// door reference.
    pub struct PathingNode / PathingNodeImage: 0x3c {
        0x00 flags: u32,
        0x04 location: Inline<PathingLocation> = PathingLocationImage,
        0x2c tangent: Inline<NiPoint3> = NiPoint3Image,
        0x38 door: u32,
    }

    /// The 0x44-byte curve object of the file: the parameter and the four blend weights, then
    /// the start node's position and tangent (at +0x14) and the end node's (at +0x2C).
    pub struct CurveSegment / CurveSegmentImage: 0x44 {
        0x00 parameter: f32,
        0x04 weight_start_position: f32,
        0x08 weight_start_tangent: f32,
        0x0c weight_end_position: f32,
        0x10 weight_end_tangent: f32,
        /// The start node's position and tangent at +0x14 and the end node's at +0x2c.
        0x14 blocks: [u32; 12],
    }
}

/// Size of a `VirtualPathingNode` and of a `PathingNode`.
const VIRTUAL_NODE_SIZE: u32 = 0x30;
const CURRENT_NODE_SIZE: u32 = 0x3c;
/// Size of the solution on PC.
const SOLUTION_SIZE: u32 = 0x44;
/// `bIncompletePath` at +0x40.
const INCOMPLETE: u32 = 0x40;
/// Start and end node of a [`CurveSegment`] (position then tangent).
const SEGMENT_START: u32 = 0x14;
const SEGMENT_END: u32 = 0x2c;
/// Size of the position-and-tangent block of a node.
const SEGMENT_NODE_SIZE: u32 = 0x18;

/// `PathingSolution` vtable (`~NiRefObject` scalar deleting destructor first).
const SOLUTION_VTABLE: u32 = 0x0106_d4bc;
/// Vtables of `BSSimpleArray<VirtualPathingNode,1024>` and `BSSimpleArray<PathingNode,1024>`.
const VIRTUAL_ARRAY_VTABLE: u32 = 0x0106_d4d4;
const CURRENT_ARRAY_VTABLE: u32 = 0x0106_d4e8;
/// The zero point (three `float`s) the game copies as a default position (`011f426c`).
const ZERO_POINT: u32 = 0x011f_426c;
/// `-2.0` and `3.0` (`double`): the cubic weights of [`set_weights`].
const MINUS_TWO: u32 = 0x0106_d4c8;
const THREE: u32 = 0x0102_1928;
/// `1.0` and `0.5` (`double`).
const ONE: u32 = 0x0101_2070;
const HALF: u32 = 0x0101_1588;
/// `10.0` (`float`): the tolerance [`point_along`] hands to [`find_on_curve`].
const TEN: u32 = 0x0101_7b78;
/// `0.99` and `0.01` (`double`): the limits of the search parameter in [`find_on_curve`].
const UPPER_LIMIT: u32 = 0x0106_d508;
const LOWER_LIMIT: u32 = 0x0101_6408;

/// Callees outside the family.
const VIRTUAL_ARRAY_CLEAR: u32 = 0x006c_efa0;
const CURRENT_ARRAY_CLEAR: u32 = 0x006c_f120;
const DOOR_IDS_DESTRUCT: u32 = 0x0043_8690;
const CURRENT_NODE_COUNT: u32 = 0x008b_6800;
const VIRTUAL_NODE_COUNT: u32 = 0x005a_4320;
const ARRAY_IS_EMPTY: u32 = 0x0076_b610;
const NODE_LOCATION: u32 = 0x0071_7e50;
const LOCATION_POINT: u32 = 0x005c_3420;
const SEGMENT_DESTRUCT: u32 = 0x0052_d240;
const CLAMP: u32 = 0x0053_30e0;
const LAST_CURRENT_NODE: u32 = 0x006b_05a0;
const CURRENT_ARRAY_REALLOCATE: u32 = 0x006a_21c0;
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const SAVE_BYTES: u32 = 0x0086_5e50;
const SAVE_SIZED_VALUE: u32 = 0x0086_5f60;
const LOAD_BYTES: u32 = 0x0086_4980;
const LOAD_SIZED_VALUE: u32 = 0x0086_4a60;
const LOAD_FORM_ID: u32 = 0x0086_48e0;
const VIRTUAL_NODE_SAVE: u32 = 0x006f_50b0;
const VIRTUAL_NODE_LOAD: u32 = 0x006f_5100;
const INFO_ARRAY_CONSTRUCT: u32 = 0x006e_3850;
const INFO_ARRAY_DESTRUCT: u32 = 0x006e_38b0;
const INFO_ARRAY_SET_SIZE: u32 = 0x006e_3ad0;
const INFO_SAVE: u32 = 0x006d_c890;
const INFO_LOAD: u32 = 0x006d_c910;
const POINTER_ARRAY_SET_SIZE: u32 = 0x006f_2290;
/// The first load buffer virtual function (offset +0): its low byte is compared with 0x12 to
/// decide whether the door ids were saved.
const LOAD_BUFFER_VERSION_SLOT: u32 = 0;
const DOOR_IDS_VERSION: u32 = 0x12;
/// An array's vtable slot +4: allocate a buffer.
const SLOT_ALLOCATE: u32 = 0x4;

/// Copies `words` 32-bit words.
fn copy_words(e: &mut Engine, from: u32, to: u32, words: u32) {
    for i in 0..words {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}

/// `_ftol2_sse` of a double (the CRT family's): the value truncated, as a signed integer and as
/// its low word (the two ways the exe reads the `EAX` it leaves).
fn float_to_int(e: &mut Engine, value: f64) -> (i32, u32) {
    let whole = typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    );
    let word = crate::crt::low_word(whole);
    (word as i32, word)
}

/// `00717e50` then `005c3420`: copies the position of the node into `buffer`, answers `buffer`.
fn node_position(e: &mut Engine, node: u32, buffer: u32) -> u32 {
    let location = e.call(NODE_LOCATION, &args![node]).u32();
    e.call(LOCATION_POINT, &args![location, buffer]).u32()
}

/// The number of current nodes (`008b6800`).
fn current_node_count(e: &mut Engine, this: Ptr<PathingSolution>) -> u32 {
    e.call(CURRENT_NODE_COUNT, &args![this]).u32()
}

/// The point on the curve at parameter `t` (`006e9ab0`) into `out`; answers `out`.
fn segment_point(e: &mut Engine, segment: Ptr<CurveSegment>, out: u32, t: f32) -> u32 {
    typed_call!(
        FAMILY,
        0x006e_9ab0,
        super::search::segment_point(e, segment.cast(), Ptr::new(out), t)
    )
    .addr()
}

// Typed from 006e76f0
/// `PathingSolution::_scalar_deleting_destructor_` (Xbox PDB): destroys the solution and, when
/// bit 0 of `flags` is set, frees its 0x44 bytes. Answers `this`
/// (`thiscall(this, flags) -> this`).
pub fn scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<PathingSolution>,
    flags: u32,
) -> Ptr<PathingSolution> {
    typed_call!(FAMILY, 0x006e_7720, destructor(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), SOLUTION_SIZE)
        );
    }
    this
}

// Typed from 006e7720
/// The destructor of `PathingSolution`: sets the vtable, empties the three arrays through
/// [`clear`], runs the member destructors of the `DoorIDs`, current-node and virtual-node
/// arrays in that order, then `~NiRefObject` (`thiscall(this)`).
pub fn destructor(e: &mut Engine, this: Ptr<PathingSolution>) {
    e.mem.set_u32(this.addr(), SOLUTION_VTABLE);
    typed_call!(FAMILY, 0x006e_77b0, clear(e, this));
    e.call(DOOR_IDS_DESTRUCT, &args![this.byte_add(0x30)]);
    typed_call!(
        FAMILY,
        0x006e_9260,
        current_array_dtor(e, this.at(PathingSolution::current_nodes))
    );
    typed_call!(
        FAMILY,
        0x006e_9080,
        virtual_array_dtor(e, this.at(PathingSolution::virtual_nodes))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0049_6910,
        crate::dispatch::refs::ref_object_drop(e, this.cast())
    );
}

// Typed from 006e77b0
/// Empties the three arrays (releasing their buffers) and resets the loaded virtual node
/// indices to -1 and `bIncompletePath` to false (`thiscall(this)`).
pub fn clear(e: &mut Engine, this: Ptr<PathingSolution>) {
    let virtual_nodes = this.at(PathingSolution::virtual_nodes);
    e.call(VIRTUAL_ARRAY_CLEAR, &args![virtual_nodes, 1u32]);
    let current_nodes = this.at(PathingSolution::current_nodes);
    e.call(CURRENT_ARRAY_CLEAR, &args![current_nodes, 1u32]);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, this.at(PathingSolution::door_ids).cast(), 1)
    );
    e.set(this, PathingSolution::first_loaded, -1);
    e.set(this, PathingSolution::last_loaded, -1);
    e.mem.set_u8(this.addr() + INCOMPLETE, 0);
}

// Typed from 006e7800
/// Length of the virtual-node path in the plane: the sum of the distances in x and y between
/// each virtual node and the next, skipping the pairs whose first node has bit 2 of its flags
/// set (`thiscall(this) -> float`).
pub fn virtual_path_length(e: &mut Engine, this: Ptr<PathingSolution>) -> f32 {
    let mut length: f32 = 0.0;
    let count = e.call(VIRTUAL_NODE_COUNT, &args![this]).u32();
    e.with_stack(0x30, |e, frame| {
        let previous_position = frame.addr();
        let difference = frame.addr() + 0x0c;
        let position = frame.addr() + 0x18;
        let mut index = 1u32;
        while index < count {
            let previous = typed_call!(
                FAMILY,
                0x006e_78b0,
                super::search::solution_node(e, this.cast(), index - 1)
            );
            if typed_call!(
                FAMILY,
                0x006c_a0c0,
                super::builder_nodes::virtual_node_is_door(e, previous)
            ) {
                index += 1;
                continue;
            }
            let node = typed_call!(
                FAMILY,
                0x006e_78b0,
                super::search::solution_node(e, this.cast(), index)
            );
            let from = node_position(e, previous, previous_position);
            let to = node_position(e, node, position);
            let delta = typed_call!(
                FAMILY,
                0x0043_9ef0,
                super::point::subtract(
                    e,
                    Ptr::<NiPoint3>::new(to),
                    Ptr::<NiPoint3>::new(difference),
                    Ptr::<NiPoint3>::new(from),
                )
            );
            let step = typed_call!(
                FAMILY,
                0x0058_9850,
                super::point::length_2d(e, delta.cast::<Point2>())
            ) as f64;
            length = to_float(step + f64::from(length));
            index += 1;
        }
    });
    length
}

// Typed from 006e78d0
/// Length of the current-node path: the sum of the 3D distances between each current node and
/// the next (`thiscall(this) -> float`).
pub fn current_path_length(e: &mut Engine, this: Ptr<PathingSolution>) -> f32 {
    let mut length: f32 = 0.0;
    let count = current_node_count(e, this);
    e.with_stack(0x30, |e, frame| {
        let previous_position = frame.addr();
        let difference = frame.addr() + 0x0c;
        let position = frame.addr() + 0x18;
        let mut index = 1u32;
        while index < count {
            let previous = typed_call!(FAMILY, 0x006e_7970, current_node(e, this, index - 1));
            let node = typed_call!(FAMILY, 0x006e_7970, current_node(e, this, index));
            let from = node_position(e, previous.addr(), previous_position);
            let to = node_position(e, node.addr(), position);
            let delta = typed_call!(
                FAMILY,
                0x0043_9ef0,
                super::point::subtract(
                    e,
                    Ptr::<NiPoint3>::new(to),
                    Ptr::<NiPoint3>::new(difference),
                    Ptr::<NiPoint3>::new(from),
                )
            );
            let step = typed_call!(FAMILY, 0x0045_7990, super::point::length(e, delta)) as f64;
            length = to_float(step + f64::from(length));
            index += 1;
        }
    });
    length
}

// Typed from 006e7970
/// The current node `index` (element of the array at +0x20) (`thiscall(this, index) -> node`).
pub fn current_node(e: &mut Engine, this: Ptr<PathingSolution>, index: u32) -> Ptr<PathingNode> {
    typed_call!(
        FAMILY,
        0x006e_8f80,
        current_element(e, this.at(PathingSolution::current_nodes), index)
    )
}

// Typed from 006e7990
/// Distance in 3D between current node `index` and the next one, 0 for the last node (or an
/// index beyond it) (`thiscall(this, index) -> float`).
pub fn distance_to_next(e: &mut Engine, this: Ptr<PathingSolution>, index: i32) -> f32 {
    let last = current_node_count(e, this).wrapping_sub(1) as i32;
    if index >= last {
        return 0.0;
    }
    e.with_stack(0x30, |e, frame| {
        let next_position = frame.addr();
        let difference = frame.addr() + 0x0c;
        let position = frame.addr() + 0x18;
        let next = typed_call!(
            FAMILY,
            0x006e_7970,
            current_node(e, this, index.wrapping_add(1) as u32)
        );
        let to = node_position(e, next.addr(), next_position);
        let node = typed_call!(FAMILY, 0x006e_7970, current_node(e, this, index as u32));
        let from = node_position(e, node.addr(), position);
        let delta = typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(
                e,
                Ptr::<NiPoint3>::new(from),
                Ptr::<NiPoint3>::new(difference),
                Ptr::<NiPoint3>::new(to),
            )
        );
        typed_call!(FAMILY, 0x0045_7990, super::point::length(e, delta))
    })
}

// Typed from 006e7a10
/// Writes the point at path parameter `parameter` (node index plus the fraction towards the
/// next node) of the current nodes to `out`: the last node's position when the parameter is at
/// or beyond it, otherwise the curve between the two nodes at the fraction
/// (`thiscall(this, parameter, out)`).
pub fn point_at(e: &mut Engine, this: Ptr<PathingSolution>, parameter: f32, out: Ptr) {
    let (index, word) = float_to_int(e, f64::from(parameter));
    let fraction = to_float(f64::from(parameter) - f64::from(word));
    let last = current_node_count(e, this).wrapping_sub(1) as i32;
    if index >= last {
        e.with_stack(0x0c, |e, position| {
            let node = typed_call!(FAMILY, 0x006e_7970, current_node(e, this, last as u32));
            let point = node_position(e, node.addr(), position.addr());
            copy_words(e, point, out.addr(), 3);
        });
        return;
    }
    e.with_stack(0x44 + 2 * SEGMENT_NODE_SIZE + 0x0c, |e, frame| {
        let segment = Ptr::<CurveSegment>::new(frame.addr());
        let start_block = frame.addr() + 0x44;
        let end_block = start_block + SEGMENT_NODE_SIZE;
        let result_block = end_block + SEGMENT_NODE_SIZE;
        typed_call!(FAMILY, 0x006e_7b60, curve_new(e, segment));
        typed_call!(FAMILY, 0x006e_7c20, set_parameter(e, segment, fraction));
        let next = typed_call!(
            FAMILY,
            0x006e_7970,
            current_node(e, this, word.wrapping_add(1))
        );
        let end = typed_call!(
            FAMILY,
            0x006e_7e10,
            node_block(e, next, Ptr::new(end_block))
        );
        let node = typed_call!(FAMILY, 0x006e_7970, current_node(e, this, word));
        let start = typed_call!(
            FAMILY,
            0x006e_7e10,
            node_block(e, node, Ptr::new(start_block))
        );
        let point = typed_call!(
            FAMILY,
            0x006e_7cc0,
            curve_point(e, segment, Ptr::new(result_block), start, end)
        );
        copy_words(e, point.addr(), out.addr(), 3);
        e.call(SEGMENT_DESTRUCT, &args![segment]);
    });
}

// Typed from 006e7b60
/// Constructor of the curve object: the no-op base constructor, then the start and end blocks
/// set to the zero point and zero tangent (`thiscall(this) -> this`).
pub fn curve_new(e: &mut Engine, this: Ptr<CurveSegment>) -> Ptr<CurveSegment> {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, this.addr()));
    typed_call!(
        FAMILY,
        0x006e_7bd0,
        zero_block(e, Ptr::new(this.addr() + SEGMENT_START))
    );
    typed_call!(
        FAMILY,
        0x006e_7bd0,
        zero_block(e, Ptr::new(this.addr() + SEGMENT_END))
    );
    this
}

// Typed from 006e7bd0
/// Sets a 24-byte position-and-tangent block to the zero point twice (`thiscall(this) -> this`).
pub fn zero_block(e: &mut Engine, this: Ptr) -> Ptr {
    copy_words(e, ZERO_POINT, this.addr(), 3);
    copy_words(e, ZERO_POINT, this.addr() + 0x0c, 3);
    this
}

// Typed from 006e7c20
/// Sets the curve parameter (forwards to [`set_weights`]) (`thiscall(this, parameter)`).
pub fn set_parameter(e: &mut Engine, this: Ptr<CurveSegment>, parameter: f32) {
    typed_call!(FAMILY, 0x006e_7c40, set_weights(e, this, parameter))
}

/// [`set_weights`] at the running thread's precision (`R`): `t^2` and `t^3` stored to floats,
/// the end position weight `-2 t^3 + 3 t^2`, the start position weight `1` minus that, the end
/// tangent weight `t^3 - t^2` and the start tangent weight `t^3 - 2 t^2 + t`.
fn set_weights_r<R: Real>(e: &mut Engine, this: Ptr<CurveSegment>, t: f32) {
    let t: R = real(t);
    e.set(this, CurveSegment::parameter, float(t));
    let square = float(t * t);
    let cube = float(real::<R>(square) * t);
    let end_position = real::<R>(cube) * R::narrow(double_global(e, MINUS_TWO))
        + real::<R>(square) * R::narrow(double_global(e, THREE));
    e.set(this, CurveSegment::weight_end_position, float(end_position));
    // `FLD` the stored weight back, `FCHS`, `FADD` the double 1.0.
    let stored: R = get(e, this, CurveSegment::weight_end_position);
    e.set(
        this,
        CurveSegment::weight_start_position,
        float(-stored + R::narrow(double_global(e, ONE))),
    );
    let end_tangent = real::<R>(cube) - real::<R>(square);
    e.set(this, CurveSegment::weight_end_tangent, float(end_tangent));
    let stored: R = get(e, this, CurveSegment::weight_end_tangent);
    e.set(
        this,
        CurveSegment::weight_start_tangent,
        float(stored - real::<R>(square) + t),
    );
}

// Typed from 006e7c40
/// Stores the parameter `t` and its four cubic weights (`thiscall(this, t)`).
pub fn set_weights(e: &mut Engine, this: Ptr<CurveSegment>, t: f32) {
    // Every value goes through the x87 stack (`FLD`/`FMUL`/`FSTP`): a signalling NaN parameter
    // is quieted on the way.
    let t = x87_quiet(t);
    if float_precision() {
        set_weights_r::<f32>(e, this, t);
    } else {
        set_weights_r::<f64>(e, this, t);
    }
}

// Typed from 006e7cc0
/// Loads the start and end blocks of the curve from `start` and `end` (24 bytes each) and
/// blends them at the current parameter into `out` (three floats); answers `out`
/// (`thiscall(this, out, start, end) -> out`).
pub fn curve_point(e: &mut Engine, this: Ptr<CurveSegment>, out: Ptr, start: Ptr, end: Ptr) -> Ptr {
    typed_call!(
        FAMILY,
        0x006e_7d10,
        copy_block(e, Ptr::new(this.addr() + SEGMENT_START), start)
    );
    typed_call!(
        FAMILY,
        0x006e_7d10,
        copy_block(e, Ptr::new(this.addr() + SEGMENT_END), end)
    );
    typed_call!(FAMILY, 0x006e_7d60, blend(e, this, out, start, end));
    out
}

// Typed from 006e7d10
/// Copies a 24-byte position-and-tangent block (two points) from `other`
/// (`thiscall(this, other) -> this`).
pub fn copy_block(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    copy_words(e, other.addr(), this.addr(), 3);
    copy_words(e, other.addr() + 0x0c, this.addr() + 0x0c, 3);
    this
}

// Typed from 006e7d60
/// Blends two position-and-tangent blocks with the curve's weights into the point `out`: x and
/// y use [`curve_sum`] with both tangents, z with zero tangents. Answers `out`
/// (`thiscall(this, out, start, end) -> out`).
pub fn blend(e: &mut Engine, this: Ptr<CurveSegment>, out: Ptr, start: Ptr, end: Ptr) -> Ptr {
    e.with_stack(0x10, |e, frame| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, frame));
        let x = typed_call!(
            FAMILY,
            0x006e_9000,
            curve_sum(
                e,
                this,
                start,
                end,
                Ptr::new(start.addr() + 0x0c),
                Ptr::new(end.addr() + 0x0c),
            )
        );
        let y = typed_call!(
            FAMILY,
            0x006e_9000,
            curve_sum(
                e,
                this,
                Ptr::new(start.addr() + 4),
                Ptr::new(end.addr() + 4),
                Ptr::new(start.addr() + 0x10),
                Ptr::new(end.addr() + 0x10),
            )
        );
        // Two zeroed floats stand in for the z tangents.
        let zero_start_tangent = Ptr::new(frame.addr() + 4);
        let zero_end_tangent = Ptr::new(frame.addr() + 8);
        e.mem.set_f32(zero_start_tangent.addr(), 0.0);
        e.mem.set_f32(zero_end_tangent.addr(), 0.0);
        let z = typed_call!(
            FAMILY,
            0x006e_9000,
            curve_sum(
                e,
                this,
                Ptr::new(start.addr() + 8),
                Ptr::new(end.addr() + 8),
                zero_start_tangent,
                zero_end_tangent,
            )
        );
        e.mem.set_f32(out.addr(), x);
        e.mem.set_f32(out.addr() + 4, y);
        e.mem.set_f32(out.addr() + 8, z);
    });
    out
}

// Typed from 006e7e10
/// Builds the position-and-tangent block of a current node into `out`: the node's position
/// (through `005c3420` on the node's `Location`) and its tangent. Answers `out`
/// (`thiscall(this, out) -> out`).
pub fn node_block(e: &mut Engine, this: Ptr<PathingNode>, out: Ptr) -> Ptr {
    e.with_stack(0x18 + 0x0c, |e, frame| {
        let block = frame.addr();
        let position = frame.addr() + 0x18;
        typed_call!(FAMILY, 0x006e_7bd0, zero_block(e, Ptr::new(block)));
        let point = e
            .call(LOCATION_POINT, &args![this.addr() + 4, position])
            .u32();
        copy_words(e, point, block, 3);
        copy_words(e, this.addr() + 0x2c, block + 0x0c, 3);
        typed_call!(FAMILY, 0x006e_7d10, copy_block(e, out, Ptr::new(block)));
    });
    out
}

// Typed from 006e7e70
/// Walks along the current-node curves from path parameter `position` for `distance` units
/// (forward when `forward`, backward otherwise) and reports where it ends: `out_parameter` (a
/// `float*`, may be null) gets the path parameter reached, `out_point` (three floats, may be
/// null) the point. Returns true when the distance was used up inside the path, false when the
/// walk ran off an end of the path (`thiscall(this, position, distance, forward, out_parameter,
/// out_point) -> bool`).
#[allow(clippy::too_many_arguments)]
pub fn walk(
    e: &mut Engine,
    this: Ptr<PathingSolution>,
    position: f32,
    distance: f32,
    forward: bool,
    out_parameter: Ptr,
    out_point: Ptr,
) -> bool {
    if current_node_count(e, this) == 0 {
        return false;
    }
    let nodes = this.at(PathingSolution::current_nodes);
    e.with_stack(0x44 + 2 * SEGMENT_NODE_SIZE + 0x0c, |e, frame| {
        let segment = Ptr::<CurveSegment>::new(frame.addr());
        let start_block = Ptr::<()>::new(frame.addr() + 0x44);
        let end_block = Ptr::<()>::new(start_block.addr() + SEGMENT_NODE_SIZE);
        let point_buffer = frame.addr() + 0x44 + 2 * SEGMENT_NODE_SIZE;
        if forward {
            let last = current_node_count(e, this).wrapping_sub(1) as i32;
            if f64::from(position) >= last as f64 {
                if !out_parameter.is_null() {
                    e.mem.set_f32(out_parameter.addr(), last as f32);
                }
                if !out_point.is_null() {
                    let node = e.call(LAST_CURRENT_NODE, &args![this]).u32();
                    let point = node_position(e, node, point_buffer);
                    copy_words(e, point, out_point.addr(), 3);
                }
                return false;
            }
            let (mut index, mut word) = float_to_int(e, f64::from(position));
            let mut parameter = position;
            let mut remaining = distance;
            typed_call!(FAMILY, 0x006e_7b60, curve_new(e, segment));
            let next = typed_call!(
                FAMILY,
                0x006e_8f80,
                current_element(e, nodes, word.wrapping_add(1))
            );
            let end = typed_call!(FAMILY, 0x006e_7e10, node_block(e, next, end_block));
            let node = typed_call!(FAMILY, 0x006e_8f80, current_element(e, nodes, word));
            let start = typed_call!(FAMILY, 0x006e_7e10, node_block(e, node, start_block));
            typed_call!(FAMILY, 0x006e_8450, load_blocks(e, segment, start, end));
            let mut found = typed_call!(
                FAMILY,
                0x006e_9830,
                find_on_curve(
                    e,
                    segment,
                    to_float(f64::from(parameter) - index as f64),
                    remaining,
                    forward,
                    out_parameter,
                    out_point,
                    1.0,
                )
            );
            while !found {
                let length = typed_call!(
                    FAMILY,
                    0x006e_9af0,
                    curve_length(
                        e,
                        segment,
                        to_float(f64::from(parameter) - index as f64),
                        1.0,
                        2
                    )
                );
                remaining = to_float(f64::from(remaining) - f64::from(length));
                index = index.wrapping_add(1);
                word = word.wrapping_add(1);
                parameter = index as f32;
                if !(index < last.wrapping_sub(1)) {
                    if !out_parameter.is_null() {
                        e.mem.set_f32(out_parameter.addr(), last as f32);
                    }
                    if !out_point.is_null() {
                        let node = e.call(LAST_CURRENT_NODE, &args![this]).u32();
                        let point = node_position(e, node, point_buffer);
                        copy_words(e, point, out_point.addr(), 3);
                    }
                    e.call(SEGMENT_DESTRUCT, &args![segment]);
                    return false;
                }
                let next = typed_call!(
                    FAMILY,
                    0x006e_8f80,
                    current_element(e, nodes, word.wrapping_add(1))
                );
                let end = typed_call!(FAMILY, 0x006e_7e10, node_block(e, next, end_block));
                let node = typed_call!(FAMILY, 0x006e_8f80, current_element(e, nodes, word));
                let start = typed_call!(FAMILY, 0x006e_7e10, node_block(e, node, start_block));
                typed_call!(FAMILY, 0x006e_8450, load_blocks(e, segment, start, end));
                found = typed_call!(
                    FAMILY,
                    0x006e_9830,
                    find_on_curve(
                        e,
                        segment,
                        0.0,
                        remaining,
                        forward,
                        out_parameter,
                        out_point,
                        1.0
                    )
                );
            }
            if !out_parameter.is_null() {
                let reached = e.mem.f32(out_parameter.addr());
                e.mem.set_f32(
                    out_parameter.addr(),
                    to_float(index as f64 + f64::from(reached)),
                );
            }
            e.call(SEGMENT_DESTRUCT, &args![segment]);
            return true;
        }

        // Backward.
        if f64::from(position) <= 0.0 {
            if !out_parameter.is_null() {
                e.mem.set_f32(out_parameter.addr(), 0.0);
            }
            if !out_point.is_null() {
                let node = typed_call!(FAMILY, 0x006e_8480, first_current_node(e, this));
                let point = node_position(e, node.addr(), point_buffer);
                copy_words(e, point, out_point.addr(), 3);
            }
            return false;
        }
        let (mut index, mut word) = float_to_int(e, f64::from(position));
        if index < 0 {
            index = 0;
            word = 0;
        }
        let size = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, nodes));
        if index >= size.wrapping_sub(1) as i32 {
            index = index.wrapping_sub(1);
            word = word.wrapping_sub(1);
        }
        let mut parameter = position;
        let mut remaining = distance;
        typed_call!(FAMILY, 0x006e_7b60, curve_new(e, segment));
        let next = typed_call!(
            FAMILY,
            0x006e_8f80,
            current_element(e, nodes, word.wrapping_add(1))
        );
        let end = typed_call!(FAMILY, 0x006e_7e10, node_block(e, next, end_block));
        let node = typed_call!(FAMILY, 0x006e_8f80, current_element(e, nodes, word));
        let start = typed_call!(FAMILY, 0x006e_7e10, node_block(e, node, start_block));
        typed_call!(FAMILY, 0x006e_8450, load_blocks(e, segment, start, end));
        let mut found = typed_call!(
            FAMILY,
            0x006e_9830,
            find_on_curve(
                e,
                segment,
                to_float(f64::from(parameter) - index as f64),
                remaining,
                forward,
                out_parameter,
                out_point,
                1.0,
            )
        );
        while !found {
            let length = typed_call!(
                FAMILY,
                0x006e_9af0,
                curve_length(
                    e,
                    segment,
                    0.0,
                    to_float(f64::from(parameter) - index as f64),
                    2
                )
            );
            remaining = to_float(f64::from(remaining) - f64::from(length));
            index = index.wrapping_sub(1);
            word = word.wrapping_sub(1);
            parameter = index.wrapping_add(1) as f32;
            if index < 0 {
                if !out_parameter.is_null() {
                    e.mem.set_f32(out_parameter.addr(), 0.0);
                }
                if !out_point.is_null() {
                    let node = typed_call!(FAMILY, 0x006e_8480, first_current_node(e, this));
                    let point = node_position(e, node.addr(), point_buffer);
                    copy_words(e, point, out_point.addr(), 3);
                }
                e.call(SEGMENT_DESTRUCT, &args![segment]);
                return false;
            }
            let next = typed_call!(
                FAMILY,
                0x006e_8f80,
                current_element(e, nodes, word.wrapping_add(1))
            );
            let end = typed_call!(FAMILY, 0x006e_7e10, node_block(e, next, end_block));
            let node = typed_call!(FAMILY, 0x006e_8f80, current_element(e, nodes, word));
            let start = typed_call!(FAMILY, 0x006e_7e10, node_block(e, node, start_block));
            typed_call!(FAMILY, 0x006e_8450, load_blocks(e, segment, start, end));
            found = typed_call!(
                FAMILY,
                0x006e_9830,
                find_on_curve(
                    e,
                    segment,
                    1.0,
                    remaining,
                    forward,
                    out_parameter,
                    out_point,
                    1.0
                )
            );
        }
        if !out_parameter.is_null() {
            let reached = e.mem.f32(out_parameter.addr());
            e.mem.set_f32(
                out_parameter.addr(),
                to_float(index as f64 + f64::from(reached)),
            );
        }
        e.call(SEGMENT_DESTRUCT, &args![segment]);
        true
    })
}

// Typed from 006e8450
/// Loads the curve's start and end blocks (24 bytes each) (`thiscall(this, start, end)`).
pub fn load_blocks(e: &mut Engine, this: Ptr<CurveSegment>, start: Ptr, end: Ptr) {
    typed_call!(
        FAMILY,
        0x006e_7d10,
        copy_block(e, Ptr::new(this.addr() + SEGMENT_START), start)
    );
    typed_call!(
        FAMILY,
        0x006e_7d10,
        copy_block(e, Ptr::new(this.addr() + SEGMENT_END), end)
    );
}

// Typed from 006e8480
/// The first current node, or null when there are none (`thiscall(this) -> node`).
pub fn first_current_node(e: &mut Engine, this: Ptr<PathingSolution>) -> Ptr<PathingNode> {
    let nodes = this.at(PathingSolution::current_nodes);
    if e.call(ARRAY_IS_EMPTY, &args![nodes]).bool() {
        Ptr::NULL
    } else {
        typed_call!(FAMILY, 0x006e_8fc0, current_first(e, nodes))
    }
}

// Typed from 006e84b0
/// Length of the current-node path up to path parameter `parameter`: the whole path length
/// ([`current_path_length`]) when the parameter is at or beyond the last node, otherwise the
/// sum of the lengths of the complete segments before it and of the partial segment, each
/// measured by [`curve_length`] with two steps; 0 without nodes (`thiscall(this, parameter) ->
/// float`).
pub fn length_up_to(e: &mut Engine, this: Ptr<PathingSolution>, parameter: f32) -> f32 {
    if current_node_count(e, this) == 0 {
        return 0.0;
    }
    let last = current_node_count(e, this).wrapping_sub(1);
    if f64::from(parameter) >= f64::from(last) {
        return typed_call!(FAMILY, 0x006e_78d0, current_path_length(e, this));
    }
    let (whole, whole_word) = float_to_int(e, f64::from(parameter));
    let mut length: f32 = 0.0;
    e.with_stack(0x44 + 2 * SEGMENT_NODE_SIZE, |e, frame| {
        let segment = Ptr::<CurveSegment>::new(frame.addr());
        let start_block = Ptr::<()>::new(frame.addr() + 0x44);
        let end_block = Ptr::<()>::new(start_block.addr() + SEGMENT_NODE_SIZE);
        typed_call!(FAMILY, 0x006e_7b60, curve_new(e, segment));
        let mut index = 0i32;
        while index < whole {
            let next = typed_call!(
                FAMILY,
                0x006e_7970,
                current_node(e, this, index.wrapping_add(1) as u32)
            );
            let end = typed_call!(FAMILY, 0x006e_7e10, node_block(e, next, end_block));
            let node = typed_call!(FAMILY, 0x006e_7970, current_node(e, this, index as u32));
            let start = typed_call!(FAMILY, 0x006e_7e10, node_block(e, node, start_block));
            typed_call!(FAMILY, 0x006e_8450, load_blocks(e, segment, start, end));
            let part = typed_call!(FAMILY, 0x006e_9af0, curve_length(e, segment, 0.0, 1.0, 2));
            length = to_float(f64::from(part) + f64::from(length));
            index += 1;
        }
        let next = typed_call!(
            FAMILY,
            0x006e_7970,
            current_node(e, this, whole_word.wrapping_add(1))
        );
        let end = typed_call!(FAMILY, 0x006e_7e10, node_block(e, next, end_block));
        let node = typed_call!(FAMILY, 0x006e_7970, current_node(e, this, whole_word));
        let start = typed_call!(FAMILY, 0x006e_7e10, node_block(e, node, start_block));
        typed_call!(FAMILY, 0x006e_8450, load_blocks(e, segment, start, end));
        let fraction = to_float(f64::from(parameter) - whole as f64);
        let part = typed_call!(
            FAMILY,
            0x006e_9af0,
            curve_length(e, segment, 0.0, fraction, 2)
        );
        length = to_float(f64::from(part) + f64::from(length));
        e.call(SEGMENT_DESTRUCT, &args![segment]);
    });
    length
}

// Typed from 006e8680
/// Finds the segment of the current-node path that contains the fraction `fraction` (clamped to
/// 0..1) of the total length `total`: writes the segment's index to `out_index` and returns that
/// index plus how far into the segment the point lies (0..1). A path shorter than the fraction
/// gives the second-to-last segment and 1 (`thiscall(this, fraction, total, out_index) ->
/// float`).
pub fn segment_at_fraction(
    e: &mut Engine,
    this: Ptr<PathingSolution>,
    fraction: f32,
    total: f32,
    out_index: Ptr,
) -> f32 {
    let clamped = e.with_stack(4, |e, slot| {
        e.mem.set_f32(slot.addr(), fraction);
        e.call(CLAMP, &args![slot, 0.0f32, 1.0f32]);
        e.mem.f32(slot.addr())
    });
    let target = to_float(f64::from(clamped) * f64::from(total));
    let mut walked: f32 = 0.0;
    let mut found = false;
    e.mem.set_u32(out_index.addr(), 0);
    let mut inside: f32 = 0.0;
    let mut index = 0u32;
    loop {
        let last = current_node_count(e, this).wrapping_sub(1);
        if index >= last {
            break;
        }
        let length = typed_call!(FAMILY, 0x006e_7990, distance_to_next(e, this, index as i32));
        if f64::from(target) <= f64::from(walked) + f64::from(length) {
            e.mem.set_u32(out_index.addr(), index);
            inside = if length != 0.0 {
                to_float((f64::from(target) - f64::from(walked)) / f64::from(length))
            } else {
                0.0
            };
            found = true;
            break;
        }
        walked = to_float(f64::from(walked) + f64::from(length));
        index += 1;
    }
    if !found {
        let count = current_node_count(e, this);
        e.mem.set_u32(out_index.addr(), count.wrapping_sub(2));
        inside = 1.0;
    }
    let index = e.mem.u32(out_index.addr());
    to_float(f64::from(index) + f64::from(inside))
}

// Typed from 006e8790
/// Writes to `out` the point `distance` units further along the current-node path from path
/// parameter `parameter`: the zero point without nodes, the last node's position when the
/// parameter is at or beyond it or the distance runs past the end of the path, otherwise the
/// point found by [`find_on_curve`] on the segment where the distance runs out (the segment's
/// end position when that search fails). Answers `out` (`thiscall(this, out, parameter,
/// distance) -> out`).
pub fn point_along(
    e: &mut Engine,
    this: Ptr<PathingSolution>,
    out: Ptr,
    parameter: f32,
    distance: f32,
) -> Ptr {
    if current_node_count(e, this) == 0 {
        copy_words(e, ZERO_POINT, out.addr(), 3);
        return out;
    }
    let last = current_node_count(e, this).wrapping_sub(1);
    if f64::from(parameter) >= f64::from(last) {
        let node = e.call(LAST_CURRENT_NODE, &args![this]).u32();
        node_position(e, node, out.addr());
        return out;
    }
    let mut remaining = distance;
    let (mut index, mut word) = float_to_int(e, f64::from(parameter));
    let mut fraction = to_float(f64::from(parameter) - index as f64);
    e.with_stack(0x44 + 3 * SEGMENT_NODE_SIZE + 0x14, |e, frame| {
        let segment = Ptr::<CurveSegment>::new(frame.addr());
        let end_block = Ptr::<()>::new(frame.addr() + 0x44);
        let start_block = Ptr::<()>::new(end_block.addr() + SEGMENT_NODE_SIZE);
        let scratch_block = Ptr::<()>::new(start_block.addr() + SEGMENT_NODE_SIZE);
        let found_parameter = scratch_block.addr() + SEGMENT_NODE_SIZE;
        let found_point = found_parameter + 4;
        let next = typed_call!(
            FAMILY,
            0x006e_7970,
            current_node(e, this, word.wrapping_add(1))
        );
        typed_call!(FAMILY, 0x006e_7e10, node_block(e, next, end_block));
        let node = typed_call!(FAMILY, 0x006e_7970, current_node(e, this, word));
        typed_call!(FAMILY, 0x006e_7e10, node_block(e, node, start_block));
        typed_call!(FAMILY, 0x006e_7b60, curve_new(e, segment));
        typed_call!(
            FAMILY,
            0x006e_8450,
            load_blocks(e, segment, start_block, end_block)
        );
        let mut segment_length = typed_call!(
            FAMILY,
            0x006e_9af0,
            curve_length(e, segment, fraction, 1.0, 2)
        );
        loop {
            let limit = current_node_count(e, this).wrapping_sub(2) as i32;
            if index >= limit {
                break;
            }
            if !(f64::from(remaining) > f64::from(segment_length)) {
                break;
            }
            remaining = to_float(f64::from(remaining) - f64::from(segment_length));
            index = index.wrapping_add(1);
            word = word.wrapping_add(1);
            typed_call!(FAMILY, 0x006e_7d10, copy_block(e, start_block, end_block));
            let next = typed_call!(
                FAMILY,
                0x006e_7970,
                current_node(e, this, word.wrapping_add(1))
            );
            let block = typed_call!(FAMILY, 0x006e_7e10, node_block(e, next, scratch_block));
            typed_call!(FAMILY, 0x006e_7d10, copy_block(e, end_block, block));
            typed_call!(
                FAMILY,
                0x006e_8450,
                load_blocks(e, segment, start_block, end_block)
            );
            fraction = 0.0;
            segment_length =
                typed_call!(FAMILY, 0x006e_9af0, curve_length(e, segment, 0.0, 1.0, 2));
        }
        if f64::from(remaining) < f64::from(segment_length) {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, found_point));
            let tolerance = float_global(e, TEN);
            let ok = typed_call!(
                FAMILY,
                0x006e_9830,
                find_on_curve(
                    e,
                    segment,
                    fraction,
                    remaining,
                    true,
                    Ptr::new(found_parameter),
                    Ptr::new(found_point),
                    tolerance,
                )
            );
            if !ok {
                copy_words(e, end_block.addr(), found_point, 3);
            }
            copy_words(e, found_point, out.addr(), 3);
            e.call(SEGMENT_DESTRUCT, &args![segment]);
        } else {
            let node = e.call(LAST_CURRENT_NODE, &args![this]).u32();
            node_position(e, node, out.addr());
            e.call(SEGMENT_DESTRUCT, &args![segment]);
        }
    });
    out
}

// Typed from 006e8ab0
/// Copies the solution into `other`: the two loaded virtual node indices, `bIncompletePath`,
/// and the virtual and current node arrays (not the door ids) (`thiscall(this, other)`).
pub fn copy_to(e: &mut Engine, this: Ptr<PathingSolution>, other: Ptr<PathingSolution>) {
    let first = e.get(this, PathingSolution::first_loaded);
    e.set(other, PathingSolution::first_loaded, first);
    let last = e.get(this, PathingSolution::last_loaded);
    e.set(other, PathingSolution::last_loaded, last);
    let incomplete = e.mem.u8(this.addr() + INCOMPLETE);
    e.mem.set_u8(other.addr() + INCOMPLETE, incomplete);
    typed_call!(
        FAMILY,
        0x006e_9410,
        copy_virtual_array(
            e,
            this.at(PathingSolution::virtual_nodes),
            other.at(PathingSolution::virtual_nodes),
        )
    );
    typed_call!(
        FAMILY,
        0x006e_9470,
        copy_current_array(
            e,
            this.at(PathingSolution::current_nodes),
            other.at(PathingSolution::current_nodes),
        )
    );
}

// Typed from 006e8b10
/// `PathingSolution::SaveGame` (Xbox PDB): writes `bIncompletePath` (1 byte), the two loaded
/// virtual node indices (4 bytes each), the virtual nodes (count, then each node), the current
/// nodes (count, then each), a local array of `NavMeshInfo` entries (count, then each) and the
/// door ids (count, then each as a form id) (`thiscall(this, buffer)`).
pub fn save_game(e: &mut Engine, this: Ptr<PathingSolution>, buffer: Ptr) {
    let incomplete = this.addr() + INCOMPLETE;
    e.call(SAVE_BYTES, &args![buffer, incomplete, 1u32, 0u32]);
    let first = this.addr() + 0x18;
    e.call(SAVE_BYTES, &args![buffer, first, 4u32, 0u32]);
    let last = this.addr() + 0x1c;
    e.call(SAVE_BYTES, &args![buffer, last, 4u32, 0u32]);

    let virtual_nodes = this.at(PathingSolution::virtual_nodes);
    // The array at `+0x08` is tested against null before the size is read; it never is.
    let virtual_count = if virtual_nodes.addr() != 0 {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, virtual_nodes))
    } else {
        0
    };
    e.call(SAVE_SIZED_VALUE, &args![buffer, virtual_count]);
    for index in 0..virtual_count {
        let node = typed_call!(
            FAMILY,
            0x006e_8f60,
            virtual_element_at(e, virtual_nodes, index)
        );
        e.call(VIRTUAL_NODE_SAVE, &args![node, buffer]);
    }

    let current_nodes = this.at(PathingSolution::current_nodes);
    let current_count = if current_nodes.addr() != 0 {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, current_nodes))
    } else {
        0
    };
    e.call(SAVE_SIZED_VALUE, &args![buffer, current_count]);
    for index in 0..current_count {
        let node = typed_call!(
            FAMILY,
            0x006e_8fa0,
            current_element_at(e, current_nodes, index)
        );
        typed_call!(
            FAMILY,
            0x006e_2350,
            super::requests::save_2350(e, node.cast(), buffer.addr())
        );
    }

    // The info array is 0x18 bytes: 006e3850 builds a simple array and a second object at +0x10;
    // EBP-0x24 in the exe.
    e.with_stack(0x18, |e, infos| {
        e.call(INFO_ARRAY_CONSTRUCT, &args![infos]);
        let info_count = if infos.addr() != 0 {
            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, infos))
        } else {
            0
        };
        e.call(SAVE_SIZED_VALUE, &args![buffer, info_count]);
        for index in 0..info_count {
            let info = typed_call!(
                FAMILY,
                0x006a_1400,
                super::pov_search::element_24_forward(e, infos, index)
            );
            e.call(INFO_SAVE, &args![info, buffer]);
        }

        let door_ids = this.addr() + 0x30;
        let door_count = if door_ids != 0 {
            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, door_ids))
        } else {
            0
        };
        e.call(SAVE_SIZED_VALUE, &args![buffer, door_count]);
        for index in 0..door_count {
            let slot = typed_call!(
                FAMILY,
                0x006a_7ad0,
                super::search::element(e, Ptr::new(door_ids), index)
            );
            let id = e.mem.u32(slot);
            typed_call!(
                crate::save::FAMILY,
                0x0086_5db0,
                crate::save::refs::save_numeric_form_id(e, buffer, id, 0u32)
            );
        }
        e.call(INFO_ARRAY_DESTRUCT, &args![infos]);
    });
}

// Typed from 006e8d50
/// `PathingSolution::LoadGame` (Xbox PDB): reads what [`save_game`] wrote, sizing the arrays
/// first. The door ids are read only when the buffer's version byte (its first virtual
/// function) is at least 0x12 (`thiscall(this, buffer)`).
pub fn load_game(e: &mut Engine, this: Ptr<PathingSolution>, buffer: Ptr) {
    let incomplete = this.addr() + INCOMPLETE;
    e.call(LOAD_BYTES, &args![buffer, incomplete, 1u32]);
    let first = this.addr() + 0x18;
    e.call(LOAD_BYTES, &args![buffer, first, 4u32]);
    let last = this.addr() + 0x1c;
    e.call(LOAD_BYTES, &args![buffer, last, 4u32]);

    let virtual_nodes = this.at(PathingSolution::virtual_nodes);
    let virtual_count = e.call(LOAD_SIZED_VALUE, &args![buffer]).u32();
    typed_call!(
        FAMILY,
        0x006e_90a0,
        virtual_set_size(e, virtual_nodes, virtual_count, true)
    );
    for index in 0..virtual_count {
        let node = typed_call!(
            FAMILY,
            0x006e_8f60,
            virtual_element_at(e, virtual_nodes, index)
        );
        e.call(VIRTUAL_NODE_LOAD, &args![node, buffer]);
    }

    let current_nodes = this.at(PathingSolution::current_nodes);
    let current_count = e.call(LOAD_SIZED_VALUE, &args![buffer]).u32();
    typed_call!(
        FAMILY,
        0x006e_9280,
        current_set_size(e, current_nodes, current_count, true)
    );
    for index in 0..current_count {
        let node = typed_call!(
            FAMILY,
            0x006e_8fa0,
            current_element_at(e, current_nodes, index)
        );
        typed_call!(
            FAMILY,
            0x006e_23b0,
            super::requests::load_23b0(e, node.cast(), buffer.addr())
        );
    }

    // The info array is 0x18 bytes: 006e3850 builds a simple array and a second object at +0x10;
    // EBP-0x24 in the exe.
    e.with_stack(0x18, |e, infos| {
        e.call(INFO_ARRAY_CONSTRUCT, &args![infos]);
        let info_count = e.call(LOAD_SIZED_VALUE, &args![buffer]).u32();
        e.call(INFO_ARRAY_SET_SIZE, &args![infos, info_count, 1u32]);
        for index in 0..info_count {
            let info = typed_call!(
                FAMILY,
                0x006a_1400,
                super::pov_search::element_24_forward(e, infos, index)
            );
            e.call(INFO_LOAD, &args![info, buffer]);
        }

        let version = e.vcall(buffer.addr(), LOAD_BUFFER_VERSION_SLOT, &[]).u8();
        if u32::from(version) >= DOOR_IDS_VERSION {
            let door_ids = this.addr() + 0x30;
            let door_count = e.call(LOAD_SIZED_VALUE, &args![buffer]).u32();
            e.call(POINTER_ARRAY_SET_SIZE, &args![door_ids, door_count, 1u32]);
            for index in 0..door_count {
                let slot = typed_call!(
                    FAMILY,
                    0x006a_7ad0,
                    super::search::element(e, Ptr::new(door_ids), index)
                );
                e.call(LOAD_FORM_ID, &args![buffer, slot]);
            }
        }
        e.call(INFO_ARRAY_DESTRUCT, &args![infos]);
    });
}

// Typed from 006e8f40
/// Address of element `index` of a `BSSimpleArray<VirtualPathingNode,1024>` (0x30 bytes each)
/// (`thiscall(array, index) -> element`).
pub fn virtual_element(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    index: u32,
) -> Ptr<VirtualPathingNode> {
    let buffer = e.get(this, SimpleArray::data);
    Ptr::new(index.wrapping_mul(VIRTUAL_NODE_SIZE).wrapping_add(buffer))
}

// Typed from 006e8f60
/// The same element accessor as [`virtual_element`].
pub fn virtual_element_at(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    index: u32,
) -> Ptr<VirtualPathingNode> {
    typed_call!(FAMILY, 0x006e_8f40, virtual_element(e, this, index))
}

// Typed from 006e8f80
/// Address of element `index` of a `BSSimpleArray<PathingNode,1024>` (0x3C bytes each)
/// (`thiscall(array, index) -> element`).
pub fn current_element(e: &mut Engine, this: Ptr<SimpleArray>, index: u32) -> Ptr<PathingNode> {
    let buffer = e.get(this, SimpleArray::data);
    Ptr::new(index.wrapping_mul(CURRENT_NODE_SIZE).wrapping_add(buffer))
}

// Typed from 006e8fa0
/// The same element accessor as [`current_element`].
pub fn current_element_at(e: &mut Engine, this: Ptr<SimpleArray>, index: u32) -> Ptr<PathingNode> {
    typed_call!(FAMILY, 0x006e_8f80, current_element(e, this, index))
}

// Typed from 006e8fc0
/// The first element of a `BSSimpleArray<PathingNode,1024>` (`thiscall(array) -> element`).
pub fn current_first(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<PathingNode> {
    typed_call!(FAMILY, 0x006e_8f80, current_element(e, this, 0))
}

// Typed from 006e8fe0
/// The last element of a `BSSimpleArray<PathingNode,1024>` (`iSize - 1`)
/// (`thiscall(array) -> element`).
pub fn current_last(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<PathingNode> {
    let size = e.get(this, SimpleArray::size);
    typed_call!(
        FAMILY,
        0x006e_8f80,
        current_element(e, this, size.wrapping_sub(1))
    )
}

/// [`curve_sum`] at the running thread's precision: the weighted sum of four floats read
/// through pointers, `((w0*v0 + w1*v1) + w2*v2) + w3*v3`, stored to a float.
fn curve_sum_r<R: Real>(
    e: &Engine,
    this: Ptr<CurveSegment>,
    start: Ptr,
    end: Ptr,
    start_tangent: Ptr,
    end_tangent: Ptr,
) -> f32 {
    // Each weight is loaded (`FLD`, quiet) and multiplied by the value in memory (`FMUL dword
    // ptr`); the products are summed with `FADDP`.
    let w0: R = R::load(x87_quiet_bits(
        e.get(this, CurveSegment::weight_start_position).to_bits(),
    ));
    let w1: R = R::load(x87_quiet_bits(
        e.get(this, CurveSegment::weight_start_tangent).to_bits(),
    ));
    let w2: R = R::load(x87_quiet_bits(
        e.get(this, CurveSegment::weight_end_position).to_bits(),
    ));
    let w3: R = R::load(x87_quiet_bits(
        e.get(this, CurveSegment::weight_end_tangent).to_bits(),
    ));
    let v0: R = R::load(e.mem.u32(start.addr()));
    let v1: R = R::load(e.mem.u32(start_tangent.addr()));
    let v2: R = R::load(e.mem.u32(end.addr()));
    let v3: R = R::load(e.mem.u32(end_tangent.addr()));
    let sum = w0 * v0 + w1 * v1;
    let sum = sum + w2 * v2;
    float(sum + w3 * v3)
}

// Typed from 006e9000
/// The curve's weighted sum of four floats read through pointers: start position (`start`)
/// times the start-position weight, `start_tangent` times the start-tangent weight, `end`
/// times the end-position weight and `end_tangent` times the end-tangent weight, rounded to
/// `float` (`thiscall(this, start, end, start_tangent, end_tangent) -> float`).
pub fn curve_sum(
    e: &mut Engine,
    this: Ptr<CurveSegment>,
    start: Ptr,
    end: Ptr,
    start_tangent: Ptr,
    end_tangent: Ptr,
) -> f32 {
    if float_precision() {
        curve_sum_r::<f32>(e, this, start, end, start_tangent, end_tangent)
    } else {
        curve_sum_r::<f64>(e, this, start, end, start_tangent, end_tangent)
    }
}

// Typed from 006e9050
/// Constructor of `BSSimpleArray<VirtualPathingNode,1024>`: sets the vtable and builds an
/// empty array ([`virtual_array_init`] with no capacity and no size) (`thiscall(this) ->
/// this`).
pub fn virtual_array_new(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    e.mem.set_u32(this.addr(), VIRTUAL_ARRAY_VTABLE);
    typed_call!(FAMILY, 0x006e_9670, virtual_array_init(e, this, 0, 0));
    this
}

// Typed from 006e9080
/// Destructor of `BSSimpleArray<VirtualPathingNode,1024>`: sets the vtable and empties the
/// array, releasing the buffer (`thiscall(this)`).
pub fn virtual_array_dtor(e: &mut Engine, this: Ptr<SimpleArray>) {
    e.mem.set_u32(this.addr(), VIRTUAL_ARRAY_VTABLE);
    e.call(VIRTUAL_ARRAY_CLEAR, &args![this, 1u32]);
}

// Typed from 006e90a0
/// `SetSize(newSize, shrink)` of `BSSimpleArray<VirtualPathingNode,1024>`: 0 empties it;
/// growing allocates (virtual slot +4) or reallocates when the reserve is too small, then
/// constructs the new elements; shrinking destroys the tail and, when `shrink` and the new
/// size is at most a quarter of the reserve, reallocates down to the new size
/// (`thiscall(this, new_size, shrink)`).
pub fn virtual_set_size(e: &mut Engine, this: Ptr<SimpleArray>, new_size: u32, shrink: bool) {
    if new_size == 0 {
        e.call(VIRTUAL_ARRAY_CLEAR, &args![this, shrink]);
        return;
    }
    let reserved = e.get(this, SimpleArray::capacity);
    if new_size > reserved {
        if reserved == 0 {
            let buffer = e.vcall(this.addr(), SLOT_ALLOCATE, &args![new_size]).u32();
            e.set(this, SimpleArray::data, buffer);
            e.set(this, SimpleArray::capacity, new_size);
        } else {
            let size = e.get(this, SimpleArray::size);
            typed_call!(
                FAMILY,
                0x006c_fe70,
                super::arrays::grow_fe70(e, this, new_size, size)
            );
            e.set(this, SimpleArray::capacity, new_size);
        }
        let size = e.get(this, SimpleArray::size);
        let buffer = e.get(this, SimpleArray::data);
        let tail = size.wrapping_mul(VIRTUAL_NODE_SIZE).wrapping_add(buffer);
        typed_call!(
            FAMILY,
            0x006e_95d0,
            super::search::construct_virtual_nodes(
                e,
                this.cast(),
                tail,
                new_size.wrapping_sub(size)
            )
        );
        e.set(this, SimpleArray::size, new_size);
        return;
    }
    let size = e.get(this, SimpleArray::size);
    if new_size < size {
        let buffer = e.get(this, SimpleArray::data);
        let tail = new_size
            .wrapping_mul(VIRTUAL_NODE_SIZE)
            .wrapping_add(buffer);
        typed_call!(
            FAMILY,
            0x006c_fe30,
            super::arrays::destruct_fe30(e, this.cast(), tail, size - new_size)
        );
        e.set(this, SimpleArray::size, new_size);
        if shrink && new_size <= reserved >> 2 {
            typed_call!(
                FAMILY,
                0x006c_fe70,
                super::arrays::grow_fe70(e, this, new_size, new_size)
            );
            e.set(this, SimpleArray::capacity, new_size);
        }
    } else {
        let buffer = e.get(this, SimpleArray::data);
        let tail = size.wrapping_mul(VIRTUAL_NODE_SIZE).wrapping_add(buffer);
        typed_call!(
            FAMILY,
            0x006e_95d0,
            super::search::construct_virtual_nodes(e, this.cast(), tail, new_size - size)
        );
        e.set(this, SimpleArray::size, new_size);
    }
}

// Typed from 006e91e0
/// `BSSimpleArray<VirtualPathingNode,1024>::_Allocate` (Xbox PDB): `operator new` of
/// `count * 0x30` bytes (`thiscall(this, count) -> buffer`).
pub fn virtual_allocate(e: &mut Engine, _this: Ptr<SimpleArray>, count: u32) -> u32 {
    e.call(OPERATOR_NEW, &args![count.wrapping_mul(VIRTUAL_NODE_SIZE)])
        .u32()
}

// Typed from 006e9210
/// `BSSimpleArray<VirtualPathingNode,1024>::_Reallocate` (Xbox PDB): the reallocation primitive
/// `(from, count * 0x30)` (`0042f5d0`); answers what it answers
/// (`thiscall(this, from, count) -> buffer`).
pub fn virtual_reallocate(e: &mut Engine, _this: Ptr<SimpleArray>, from: u32, count: u32) -> u32 {
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f5d0,
        crate::extra_data::arrays::reallocate(e, from, count.wrapping_mul(VIRTUAL_NODE_SIZE))
    )
}

// Typed from 006e9230
/// Constructor of `BSSimpleArray<PathingNode,1024>`: sets the vtable and builds an empty array
/// ([`current_array_init`] with no capacity and no size) (`thiscall(this) -> this`).
pub fn current_array_new(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    e.mem.set_u32(this.addr(), CURRENT_ARRAY_VTABLE);
    typed_call!(FAMILY, 0x006e_97a0, current_array_init(e, this, 0, 0));
    this
}

// Typed from 006e9260
/// Destructor of `BSSimpleArray<PathingNode,1024>`: sets the vtable and empties the array,
/// releasing the buffer (`thiscall(this)`).
pub fn current_array_dtor(e: &mut Engine, this: Ptr<SimpleArray>) {
    e.mem.set_u32(this.addr(), CURRENT_ARRAY_VTABLE);
    e.call(CURRENT_ARRAY_CLEAR, &args![this, 1u32]);
}

// Typed from 006e9280
/// `SetSize(newSize, shrink)` of `BSSimpleArray<PathingNode,1024>`: the same logic as
/// [`virtual_set_size`] with 0x3C-byte elements (reallocation `006a21c0`, destruction
/// `006cff20`, construction `006e9700`) (`thiscall(this, new_size, shrink)`).
pub fn current_set_size(e: &mut Engine, this: Ptr<SimpleArray>, new_size: u32, shrink: bool) {
    if new_size == 0 {
        e.call(CURRENT_ARRAY_CLEAR, &args![this, shrink]);
        return;
    }
    let reserved = e.get(this, SimpleArray::capacity);
    if new_size > reserved {
        if reserved == 0 {
            let buffer = e.vcall(this.addr(), SLOT_ALLOCATE, &args![new_size]).u32();
            e.set(this, SimpleArray::data, buffer);
            e.set(this, SimpleArray::capacity, new_size);
        } else {
            let size = e.get(this, SimpleArray::size);
            e.call(CURRENT_ARRAY_REALLOCATE, &args![this, new_size, size]);
            e.set(this, SimpleArray::capacity, new_size);
        }
        let size = e.get(this, SimpleArray::size);
        let buffer = e.get(this, SimpleArray::data);
        let tail = size.wrapping_mul(CURRENT_NODE_SIZE).wrapping_add(buffer);
        typed_call!(
            FAMILY,
            0x006e_9700,
            super::search::construct_current_nodes(
                e,
                this.cast(),
                tail,
                new_size.wrapping_sub(size)
            )
        );
        e.set(this, SimpleArray::size, new_size);
        return;
    }
    let size = e.get(this, SimpleArray::size);
    if new_size < size {
        let buffer = e.get(this, SimpleArray::data);
        let tail = new_size
            .wrapping_mul(CURRENT_NODE_SIZE)
            .wrapping_add(buffer);
        typed_call!(
            FAMILY,
            0x006c_ff20,
            super::arrays::destruct_ff20(e, this.cast(), tail, size - new_size)
        );
        e.set(this, SimpleArray::size, new_size);
        if shrink && new_size <= reserved >> 2 {
            e.call(CURRENT_ARRAY_REALLOCATE, &args![this, new_size, new_size]);
            e.set(this, SimpleArray::capacity, new_size);
        }
    } else {
        let buffer = e.get(this, SimpleArray::data);
        let tail = size.wrapping_mul(CURRENT_NODE_SIZE).wrapping_add(buffer);
        typed_call!(
            FAMILY,
            0x006e_9700,
            super::search::construct_current_nodes(e, this.cast(), tail, new_size - size)
        );
        e.set(this, SimpleArray::size, new_size);
    }
}

// Typed from 006e93c0
/// `BSSimpleArray<PathingNode,1024>::_Allocate` (Xbox PDB): `operator new` of `count * 0x3C`
/// bytes (`thiscall(this, count) -> buffer`).
pub fn current_allocate(e: &mut Engine, _this: Ptr<SimpleArray>, count: u32) -> u32 {
    e.call(OPERATOR_NEW, &args![count.wrapping_mul(CURRENT_NODE_SIZE)])
        .u32()
}

// Typed from 006e93f0
/// `BSSimpleArray<PathingNode,1024>::_Reallocate` (Xbox PDB): the reallocation primitive
/// `(from, count * 0x3C)` (`0042f5d0`); answers what it answers
/// (`thiscall(this, from, count) -> buffer`).
pub fn current_reallocate(e: &mut Engine, _this: Ptr<SimpleArray>, from: u32, count: u32) -> u32 {
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f5d0,
        crate::extra_data::arrays::reallocate(e, from, count.wrapping_mul(CURRENT_NODE_SIZE))
    )
}

// Typed from 006e9410
/// Copies a `BSSimpleArray<VirtualPathingNode,1024>` into `other`: sizes `other` to this
/// array's size (shrinking allowed) and copy-constructs each element ([`virtual_node_assign`])
/// (`thiscall(this, other)`).
pub fn copy_virtual_array(e: &mut Engine, this: Ptr<SimpleArray>, other: Ptr<SimpleArray>) {
    let size = e.get(this, SimpleArray::size);
    typed_call!(FAMILY, 0x006e_90a0, virtual_set_size(e, other, size, true));
    let mut index = 0u32;
    while index < e.get(this, SimpleArray::size) {
        let buffer = e.get(this, SimpleArray::data);
        let from = index.wrapping_mul(VIRTUAL_NODE_SIZE).wrapping_add(buffer);
        let to = typed_call!(FAMILY, 0x006e_8f40, virtual_element(e, other, index));
        typed_call!(
            FAMILY,
            0x006e_9530,
            virtual_node_assign(e, to, Ptr::new(from))
        );
        index += 1;
    }
}

// Typed from 006e9470
/// Copies a `BSSimpleArray<PathingNode,1024>` into `other`: sizes `other` to this array's size
/// (shrinking allowed) and copy-constructs each element ([`current_node_assign`])
/// (`thiscall(this, other)`).
pub fn copy_current_array(e: &mut Engine, this: Ptr<SimpleArray>, other: Ptr<SimpleArray>) {
    let size = e.get(this, SimpleArray::size);
    typed_call!(FAMILY, 0x006e_9280, current_set_size(e, other, size, true));
    let mut index = 0u32;
    while index < e.get(this, SimpleArray::size) {
        let buffer = e.get(this, SimpleArray::data);
        let from = index.wrapping_mul(CURRENT_NODE_SIZE).wrapping_add(buffer);
        let to = typed_call!(FAMILY, 0x006e_8f80, current_element(e, other, index));
        typed_call!(
            FAMILY,
            0x006e_9570,
            current_node_assign(e, to, Ptr::new(from))
        );
        index += 1;
    }
}

// Typed from 006e94d0
/// `BSSimpleArray<VirtualPathingNode,1024>::_scalar_deleting_destructor_` (Xbox PDB):
/// destroys the array and, when bit 0 of `flags` is set, frees the object (`operator delete`).
/// Answers `this` (`thiscall(this, flags) -> this`).
pub fn virtual_array_scalar_delete(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    flags: u32,
) -> Ptr<SimpleArray> {
    typed_call!(FAMILY, 0x006e_9080, virtual_array_dtor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006e9500
/// `BSSimpleArray<PathingNode,1024>::_scalar_deleting_destructor_` (Xbox PDB): destroys the
/// array and, when bit 0 of `flags` is set, frees the object (`operator delete`). Answers
/// `this` (`thiscall(this, flags) -> this`).
pub fn current_array_scalar_delete(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    flags: u32,
) -> Ptr<SimpleArray> {
    typed_call!(FAMILY, 0x006e_9260, current_array_dtor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006e9530
/// Copy-assigns a `VirtualPathingNode` from `other`: flags, location
/// (`PathingLocation::operator=`) and door reference. Answers `this`
/// (`thiscall(this, other) -> this`).
pub fn virtual_node_assign(
    e: &mut Engine,
    this: Ptr<VirtualPathingNode>,
    other: Ptr<VirtualPathingNode>,
) -> Ptr<VirtualPathingNode> {
    let flags = e.get(other, VirtualPathingNode::flags);
    e.set(this, VirtualPathingNode::flags, flags);
    typed_call!(
        FAMILY,
        0x006d_cce0,
        super::location::assign(
            e,
            this.at(VirtualPathingNode::location),
            other.at(VirtualPathingNode::location),
        )
    );
    let door = e.get(other, VirtualPathingNode::door);
    e.set(this, VirtualPathingNode::door, door);
    this
}

// Typed from 006e9570
/// Copy-assigns a `PathingNode` from `other`: flags, location (`PathingLocation::operator=`),
/// the 12-byte tangent and the door reference. Answers `this`
/// (`thiscall(this, other) -> this`).
pub fn current_node_assign(
    e: &mut Engine,
    this: Ptr<PathingNode>,
    other: Ptr<PathingNode>,
) -> Ptr<PathingNode> {
    let flags = e.get(other, PathingNode::flags);
    e.set(this, PathingNode::flags, flags);
    typed_call!(
        FAMILY,
        0x006d_cce0,
        super::location::assign(
            e,
            this.at(PathingNode::location),
            other.at(PathingNode::location)
        )
    );
    copy_words(e, other.addr() + 0x2c, this.addr() + 0x2c, 3);
    let door = e.get(other, PathingNode::door);
    e.set(this, PathingNode::door, door);
    this
}

// Typed from 006e9670
/// Constructor with sizes for `BSSimpleArray<VirtualPathingNode,1024>`: an empty array, then
/// `capacity` (raised to `size` when smaller) elements allocated through the virtual
/// `_Allocate` (slot +4) and `size` elements constructed (`thiscall(this, capacity, size)`).
pub fn virtual_array_init(e: &mut Engine, this: Ptr<SimpleArray>, capacity: u32, size: u32) {
    e.set(this, SimpleArray::data, 0);
    e.set(this, SimpleArray::size, 0);
    e.set(this, SimpleArray::capacity, 0);
    let capacity = capacity.max(size);
    if capacity > 0 {
        let buffer = e.vcall(this.addr(), SLOT_ALLOCATE, &args![capacity]).u32();
        e.set(this, SimpleArray::data, buffer);
        e.set(this, SimpleArray::capacity, capacity);
    }
    if size > 0 {
        let buffer = e.get(this, SimpleArray::data);
        typed_call!(
            FAMILY,
            0x006e_95d0,
            super::search::construct_virtual_nodes(e, this.cast(), buffer, size)
        );
        e.set(this, SimpleArray::size, size);
    }
}

// Typed from 006e97a0
/// Constructor with sizes for `BSSimpleArray<PathingNode,1024>`: the same as
/// [`virtual_array_init`] with the `PathingNode` construction loop
/// (`thiscall(this, capacity, size)`).
pub fn current_array_init(e: &mut Engine, this: Ptr<SimpleArray>, capacity: u32, size: u32) {
    e.set(this, SimpleArray::data, 0);
    e.set(this, SimpleArray::size, 0);
    e.set(this, SimpleArray::capacity, 0);
    let capacity = capacity.max(size);
    if capacity > 0 {
        let buffer = e.vcall(this.addr(), SLOT_ALLOCATE, &args![capacity]).u32();
        e.set(this, SimpleArray::data, buffer);
        e.set(this, SimpleArray::capacity, capacity);
    }
    if size > 0 {
        let buffer = e.get(this, SimpleArray::data);
        typed_call!(
            FAMILY,
            0x006e_9700,
            super::search::construct_current_nodes(e, this.cast(), buffer, size)
        );
        e.set(this, SimpleArray::size, size);
    }
}

// Typed from 006e9830
/// Looks on the curve for the point whose distance from the point at parameter `start` is about
/// `distance` (within `tolerance`), going forward from `start` when `forward` and backward
/// otherwise.
///
/// A `distance` within `tolerance` returns `start` itself. Otherwise the search is a bisection
/// of the parameter range (`start`..1 forward, 0..`start` backward) that keeps comparing the
/// squared distance with `(distance - tolerance)^2` and `(distance + tolerance)^2`; it fails
/// (returns false) when the interval collapses against 0.99 (forward) or 0.01 (backward). On
/// success `out_parameter` (a `float*`) gets the parameter and `out_point` (three floats) the
/// point; on failure `out_parameter` gets 1 and the end node's position (forward) or 0 and
/// the start node's position (backward) and false is returned
/// (`thiscall(this, start, distance, forward, out_parameter, out_point, tolerance) -> bool`).
#[allow(clippy::too_many_arguments)]
pub fn find_on_curve(
    e: &mut Engine,
    this: Ptr<CurveSegment>,
    start: f32,
    distance: f32,
    forward: bool,
    out_parameter: Ptr,
    out_point: Ptr,
    tolerance: f32,
) -> bool {
    e.with_stack(0x60, |e, frame| {
        // Locals of the game's frame (offsets from its `EBP`).
        let scratch = frame.addr(); // ebp-0x40 .. ebp-0x34: the point at `start` (short path)
        let base = frame.addr() + 0x10; // ebp-0x10: the point at `start`
        let current = frame.addr() + 0x20; // ebp-0x20: the point being tested
        let difference = frame.addr() + 0x30; // ebp-0x5c: base - current
        let mut start = start;

        if f64::from(tolerance) >= f64::from(distance) {
            let point = segment_point(e, this, scratch, start);
            copy_words(e, point, out_point.addr(), 3);
            e.mem.set_f32(out_parameter.addr(), start);
            return true;
        }

        let outer_squared = to_float(
            (f64::from(distance) + f64::from(tolerance))
                * (f64::from(distance) + f64::from(tolerance)),
        );
        let inner_squared = to_float(
            (f64::from(distance) - f64::from(tolerance))
                * (f64::from(distance) - f64::from(tolerance)),
        );
        // Clamp the `start` argument slot to 0..1.
        start = e.with_stack(4, |e, slot| {
            e.mem.set_f32(slot.addr(), start);
            e.call(CLAMP, &args![slot, 0.0f32, 1.0f32]);
            e.mem.f32(slot.addr())
        });
        let (mut low, mut high, mut middle): (f32, f32, f32) = if forward {
            (start, 1.0, 1.0)
        } else {
            (0.0, start, 0.0)
        };
        segment_point(e, this, base, start);
        let bounds = if forward {
            this.addr() + SEGMENT_END
        } else {
            this.addr() + SEGMENT_START
        };
        copy_words(e, bounds, current, 3);
        let mut found = false;
        let upper_limit = double_global(e, UPPER_LIMIT);
        let lower_limit = double_global(e, LOWER_LIMIT);
        let half = double_global(e, HALF);
        while !found {
            let scratch_point = frame.addr() + 0x40;
            let point = segment_point(e, this, scratch_point, middle);
            copy_words(e, point, current, 3);
            let delta = typed_call!(
                FAMILY,
                0x0043_9ef0,
                super::point::subtract(
                    e,
                    Ptr::<NiPoint3>::new(base),
                    Ptr::<NiPoint3>::new(difference),
                    Ptr::<NiPoint3>::new(current),
                )
            );
            let squared = typed_call!(FAMILY, 0x004a_7290, super::point::length_squared(e, delta));
            let near = f64::from(squared) < f64::from(inner_squared);
            let far = f64::from(outer_squared) < f64::from(squared);
            // Which way the interval moves: 1 raises `low`, 2 lowers `high`, 0 stops (the point
            // is acceptable).
            let action = if forward {
                if near {
                    1
                } else if far {
                    2
                } else {
                    0
                }
            } else if far {
                1
            } else if near {
                2
            } else {
                0
            };
            match action {
                1 => {
                    if !(f64::from(middle) >= upper_limit) {
                        low = middle;
                    } else {
                        break;
                    }
                }
                2 => {
                    if !(f64::from(middle) <= lower_limit) {
                        high = middle;
                    } else {
                        break;
                    }
                }
                _ => {
                    found = true;
                    continue;
                }
            }
            middle = to_float((f64::from(low) + f64::from(high)) * half);
        }
        if !found {
            if forward {
                e.mem.set_f32(out_parameter.addr(), 1.0);
                copy_words(e, this.addr() + SEGMENT_END, out_point.addr(), 3);
            } else {
                e.mem.set_f32(out_parameter.addr(), 0.0);
                copy_words(e, this.addr() + SEGMENT_START, out_point.addr(), 3);
            }
            return false;
        }
        e.mem.set_f32(out_parameter.addr(), middle);
        copy_words(e, current, out_point.addr(), 3);
        true
    })
}

// Typed from 006e9af0
/// Length of the curve between parameters `from` and `to` measured as the sum of `steps`
/// straight pieces between the points at equally spaced parameters (clamped to 0..1)
/// (`thiscall(this, from, to, steps) -> float`).
pub fn curve_length(
    e: &mut Engine,
    this: Ptr<CurveSegment>,
    from: f32,
    to: f32,
    steps: u32,
) -> f32 {
    e.with_stack(0x30, |e, frame| {
        let previous = frame.addr();
        let current = frame.addr() + 0x0c;
        let difference = frame.addr() + 0x18;
        let mut length: f32 = 0.0;
        segment_point(e, this, previous, from);
        let mut index = 0u32;
        while index < steps {
            let parameter = to_float(
                (f64::from(to) - f64::from(from)) * (index as u64 + 1) as f64 / steps as f64
                    + f64::from(from),
            );
            let parameter = e.with_stack(4, |e, slot| {
                e.mem.set_f32(slot.addr(), parameter);
                e.call(CLAMP, &args![slot, 0.0f32, 1.0f32]);
                e.mem.f32(slot.addr())
            });
            segment_point(e, this, current, parameter);
            let delta = typed_call!(
                FAMILY,
                0x0043_9ef0,
                super::point::subtract(
                    e,
                    Ptr::<NiPoint3>::new(current),
                    Ptr::<NiPoint3>::new(difference),
                    Ptr::<NiPoint3>::new(previous),
                )
            );
            let piece = typed_call!(FAMILY, 0x0045_7990, super::point::length(e, delta)) as f64;
            length = to_float(piece + f64::from(length));
            copy_words(e, current, previous, 3);
            index += 1;
        }
        length
    })
}
