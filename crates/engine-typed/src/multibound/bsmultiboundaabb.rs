//! `BSMain/bsmultiboundaabb.obj` (Xbox PDB source unit), subsystem `BSMain`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! A `BSMultiBoundAABB` is a `BSMultiBoundShape` (0xC bytes: the `NiObject`
//! base and `kCullResult` at +8) followed by an axis-aligned box: the centre
//! (`Center`, +0xC) and the half extents (`HalfExtents`, +0x18), 0x24 bytes in
//! all; its vtable is at `0101e8e4`. Its virtual slots (Xbox PDB names, slot
//! numbers checked against the vtable) are `QType` 0x8c, `CheckBound` 0x94
//! (a `BSMultiBound`) and 0x98 (a bound sphere), `WithinFrustum` 0x9c,
//! `CompletelyWithinFrustum` 0xa0, `GetNiBound` 0xa4, `MakeDebugGeom` 0xa8,
//! `QPointWithin` 0xb4 and `SetCenter` 0xb8.
//!
//! Float comparisons follow the exe's flag tests: the `FCOMP`/`FUCOMPP` +
//! `TEST AH,mask` + `JP`/`JZ` sequences are transcribed per instruction, so
//! unordered (NaN) operands take the branch the exe takes. Values the exe
//! copies through `FLD`/`FSTP` are quieted (a signaling NaN becomes quiet).
//!
//! Functions with the compiler's C++ exception-unwinding frame (`FS:[0]`) or
//! its stack-cookie check (`00ec408c`) are marked `Translation incomplete`.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::types::NiPoint3;

/// Address of the `BSMultiBoundAABB` vtable.
pub(crate) const BS_MULTI_BOUND_AABB_VTABLE: u32 = 0x0101_e8e4;
/// Size of a `BSMultiBoundAABB`.
pub(crate) const BS_MULTI_BOUND_AABB_SIZE: u32 = 0x24;

/// `BSMultiBoundShape::BSMultiBoundShape()` (thiscall).
const SHAPE_CONSTRUCT: u32 = 0x00c4_f980;
/// `BSMultiBoundShape::CopyMembers(this, target, cloneProcess)`.
const SHAPE_COPY_MEMBERS: u32 = 0x00c4_f9b0;
/// `BSMultiBoundShape::LoadBinary(this, stream)`.
const SHAPE_LOAD_BINARY: u32 = 0x00c4_f9f0;
/// The body the map names `BSMultiBoundShape::LinkObject` (identical-code
/// folding with the shape's `SaveBinary`): `(this, stream)`.
const SHAPE_SAVE_BINARY: u32 = 0x00c4_fa60;
/// `BSMultiBoundShape::IsEqual(this, other)`: bool.
const SHAPE_IS_EQUAL: u32 = 0x00c4_fa80;
/// `BSMultiBound::GetViewerStrings(this, strings)` (map name, body in the
/// shape's unit).
const SHAPE_GET_VIEWER_STRINGS: u32 = 0x00c4_fab0;
/// `NiColor::LoadBinary(this, stream)` (map name; the box loads its two
/// points with it).
const POINT_LOAD_BINARY: u32 = 0x00a5_9be0;
/// `NiColor::SaveBinary(this, stream)` (map name).
const POINT_SAVE_BINARY: u32 = 0x00a6_9780;
/// `NiPoint3::GetViewerString(this, name)` (Xbox PDB name): returns the
/// string.
const POINT_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
/// `NiGetViewerString(name)` (cdecl; Xbox PDB name): returns the string.
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
/// The word `01202820`, the argument of the first viewer string.
const TYPE_NAME_WORD: u32 = 0x0120_2820;
/// Adds a string to the viewer strings (`this` the strings; the argument is
/// the address of a word holding the string).
const ADD_VIEWER_STRING: u32 = 0x0096_a610;
/// The viewer-string labels: `"Center"` and `"Half Extents"`.
const CENTER_LABEL: u32 = 0x010c_1040;
const HALF_EXTENTS_LABEL: u32 = 0x010c_1030;
/// `operator new(size)` (cdecl).
const OPERATOR_NEW: u32 = 0x00aa_13e0;
/// `fabs` (`00ec6cde`), double in, double out.
const FABS: u32 = 0x00ec_6cde;

const POINT_SUBTRACT: u32 = 0x0043_9ef0;

/// Length of a `NiPoint3` (`tes` range; the float is returned in `ST0`).
const POINT_LENGTH: u32 = 0x0045_7990;
/// `BSMultiBoundOBB::GetVertices(this, out)` (map name).
const OBB_GET_VERTICES: u32 = 0x00c3_7a00;
/// `NiTriShapeData::GetTriList` (Xbox PDB name; `this` the data).
const GET_TRI_LIST: u32 = 0x00a7_b850;
/// The double compared against (0.0, `01012060`) and the tolerance
/// (`01016408`, 0.01).
const ZERO: u32 = 0x0101_2060;
const TOLERANCE: u32 = 0x0101_6408;
/// The four colour words of the lines (`011a9be0`).
const LINE_COLOR: u32 = 0x011a_9be0;

/// Vtable slots (byte offsets).
const SLOT_TYPE: u32 = 0x8c;
const SLOT_CHECK_BOUND_SPHERE: u32 = 0x98;
const SLOT_GET_NI_BOUND: u32 = 0xa4;
const SLOT_SET_CENTER: u32 = 0xb8;

/// The edges of the debug box as pairs of vertex indices (12 edges).
const EDGE_VERTICES: [u16; 24] = [
    0, 1, 0, 2, 1, 3, 3, 2, 4, 5, 4, 6, 5, 7, 7, 6, 0, 4, 1, 5, 2, 6, 3, 7,
];
/// The triangles of the debug box as vertex indices (12 triangles).
const TRIANGLE_VERTICES: [u16; 36] = [
    2, 3, 1, 2, 1, 0, 5, 7, 6, 5, 6, 4, 7, 2, 6, 7, 3, 2, 4, 0, 5, 5, 0, 1, 6, 0, 4, 6, 2, 0, 3, 7,
    1, 7, 5, 1,
];

crate::image! {
    /// `BSMultiBoundAABB` (Xbox PDB), 0x24 bytes on PC.
    pub struct BSMultiBoundAABB / BSMultiBoundAABBImage: 0x24 {
0x0 reserved_0: [u8; 12],
0x0C Center: Inline<NiPoint3>,
0xc reserved_c: [u8; 12],
0x18 HalfExtents: Inline<NiPoint3>,
0x18 reserved_18: [u8; 12],
}
}

/// A float the exe copies through `FLD` and `FSTP`: a signaling NaN comes
/// out quiet.
fn quiet(value: f32) -> f32 {
    engine_core::x87::x87_quiet(value)
}

/// `|value|` as the exe computes it for a float: copy through the x87 stack,
/// `fabs` of the double (`00ec6cde`), store as a float.
fn absolute(e: &mut Engine, value: f32) -> f32 {
    let magnitude = crate::native::to_float(e.call(FABS, &args![quiet(value) as f64]).f64());
    quiet(magnitude)
}

/// Copies `count` words from `from` to `to`.
fn copy_words(e: &mut Engine, from: u32, to: u32, count: u32) {
    for word in 0..count {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}

/// The point test of `QPointWithin` and `FastPointWithin`: the point minus the
/// box centre (`00439ef0`), and for each axis the magnitude minus the half
/// extent must not exceed the tolerance `01016408` (the comparison is
/// "greater", so an unordered value passes).
fn point_within(e: &mut Engine, this: Ptr<BSMultiBoundAABB>, point: Ptr) -> bool {
    let center = this.at(BSMultiBoundAABB::Center);
    let half = this.at(BSMultiBoundAABB::HalfExtents);
    e.with_stack(12, |e, offset| {
        e.call(POINT_SUBTRACT, &args![point, offset, center]);
        let tolerance: f64 = e.global(TOLERANCE);
        for axis in 0..3u32 {
            let value = e.mem.f32(offset.addr() + 4 * axis);
            let magnitude = absolute(e, value);
            let extent = e.mem.f32(half.addr() + 4 * axis);
            if magnitude as f64 - extent as f64 > tolerance {
                return false;
            }
        }
        true
    })
}

// Typed from 00c37ec0
/// `BSMultiBoundAABB::BSMultiBoundAABB` (Xbox PDB): builds the shape base and
/// sets the vtable. Returns `this`.
pub fn bs_multi_bound_aabb_bs_multi_bound_aabb(
    e: &mut Engine,
    this: Ptr<BSMultiBoundAABB>,
) -> Ptr<BSMultiBoundAABB> {
    e.call(SHAPE_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), BS_MULTI_BOUND_AABB_VTABLE);
    this
}

/// Allocates a `BSMultiBoundAABB` and constructs it (null when the
/// allocation failed).
fn new_aabb(e: &mut Engine) -> Ptr<BSMultiBoundAABB> {
    let block = e
        .call(OPERATOR_NEW, &args![BS_MULTI_BOUND_AABB_SIZE])
        .ptr::<BSMultiBoundAABB>();
    if block.is_null() {
        Ptr::NULL
    } else {
        typed_call!(
            FAMILY,
            0x00c3_7ec0,
            bs_multi_bound_aabb_bs_multi_bound_aabb(e, block)
        )
    }
}

// Typed from 00c37ee0
// Translation incomplete: 00c37ee0 - C++ exception unwinding frame (FS:[0]) is not translated.
/// `BSMultiBoundAABB::CreateClone` (Xbox PDB): allocates and constructs a
/// box, copies this one's members into it and returns it (null if the
/// allocation failed; `CopyMembers` still runs, as in the game).
pub fn bs_multi_bound_aabb_create_clone(
    e: &mut Engine,
    this: Ptr<BSMultiBoundAABB>,
    clone_process: u32,
) -> Ptr<BSMultiBoundAABB> {
    let clone = new_aabb(e);
    typed_call!(
        FAMILY,
        0x00c3_7f70,
        bs_multi_bound_aabb_copy_members(e, this, clone, clone_process)
    );
    clone
}

// Typed from 00c37f70
/// `BSMultiBoundAABB::CopyMembers` (Xbox PDB): the shape's `CopyMembers`,
/// then the target's `SetCenter` (slot 0xb8) with this box's centre, then
/// the half extents copied word by word.
pub fn bs_multi_bound_aabb_copy_members(
    e: &mut Engine,
    this: Ptr<BSMultiBoundAABB>,
    target: Ptr<BSMultiBoundAABB>,
    clone_process: u32,
) {
    e.call(SHAPE_COPY_MEMBERS, &args![this, target, clone_process]);
    let center = this.at(BSMultiBoundAABB::Center);
    e.vcall(target.addr(), SLOT_SET_CENTER, &args![center]);
    let half = this.at(BSMultiBoundAABB::HalfExtents);
    let target_half = target.at(BSMultiBoundAABB::HalfExtents);
    copy_words(e, half.addr(), target_half.addr(), 3);
}

// Typed from 00c37fc0
/// `BSMultiBoundAABB::LoadBinary` (Xbox PDB): the shape's `LoadBinary`, then
/// the centre and the half extents loaded as points.
pub fn bs_multi_bound_aabb_load_binary(e: &mut Engine, this: Ptr<BSMultiBoundAABB>, stream: Ptr) {
    e.call(SHAPE_LOAD_BINARY, &args![this, stream]);
    let center = this.at(BSMultiBoundAABB::Center);
    e.call(POINT_LOAD_BINARY, &args![center, stream]);
    let half = this.at(BSMultiBoundAABB::HalfExtents);
    e.call(POINT_LOAD_BINARY, &args![half, stream]);
}

// Typed from 00c38050
/// `BSMultiBoundAABB::SaveBinary` (Xbox PDB): the shape's save body, then
/// the centre and the half extents saved as points.
pub fn bs_multi_bound_aabb_save_binary(e: &mut Engine, this: Ptr<BSMultiBoundAABB>, stream: Ptr) {
    e.call(SHAPE_SAVE_BINARY, &args![this, stream]);
    let center = this.at(BSMultiBoundAABB::Center);
    e.call(POINT_SAVE_BINARY, &args![center, stream]);
    let half = this.at(BSMultiBoundAABB::HalfExtents);
    e.call(POINT_SAVE_BINARY, &args![half, stream]);
}

/// Whether the three floats at `a` and `b` are all equal (`FUCOMPP`: a NaN
/// is never equal).
fn points_equal(e: &Engine, a: u32, b: u32) -> bool {
    (0..3).all(|axis| e.mem.f32(a + 4 * axis) == e.mem.f32(b + 4 * axis))
}

// Typed from 00c38090
/// `BSMultiBoundAABB::IsEqual` (Xbox PDB): the shape's `IsEqual`, and when it
/// holds, both the centres and the half extents equal componentwise.
pub fn bs_multi_bound_aabb_is_equal(
    e: &mut Engine,
    this: Ptr<BSMultiBoundAABB>,
    other: Ptr<BSMultiBoundAABB>,
) -> bool {
    if !e.call(SHAPE_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let center = points_equal(
        e,
        other.at(BSMultiBoundAABB::Center).addr(),
        this.at(BSMultiBoundAABB::Center).addr(),
    );
    let half = points_equal(
        e,
        other.at(BSMultiBoundAABB::HalfExtents).addr(),
        this.at(BSMultiBoundAABB::HalfExtents).addr(),
    );
    center && half
}

// Typed from 00c381a0
// Translation incomplete: 00c381a0 - C++ exception unwinding frame (FS:[0]) is not translated.
/// Allocates and constructs a box (no arguments; the map has no name and
/// Ghidra's is a folded library name): a creator function. Returns the new
/// box, or null if the allocation failed.
pub fn fn_00c381a0(e: &mut Engine) -> Ptr<BSMultiBoundAABB> {
    new_aabb(e)
}

// Typed from 00c38220
/// `BSMultiBoundAABB::GetViewerStrings` (Xbox PDB): the base viewer strings,
/// then the string for the word at `01202820`, then the centre and half
/// extents strings, each added through `0096a610` with the address of a
/// local word holding the string.
pub fn bs_multi_bound_aabb_get_viewer_strings(
    e: &mut Engine,
    this: Ptr<BSMultiBoundAABB>,
    strings: Ptr,
) {
    e.call(SHAPE_GET_VIEWER_STRINGS, &args![this, strings]);
    let type_name = e.mem.u32(TYPE_NAME_WORD);
    let first = e.call(GET_VIEWER_STRING, &args![type_name]).u32();
    add_viewer_string(e, strings, first);
    let center = this.at(BSMultiBoundAABB::Center);
    let second = e
        .call(POINT_GET_VIEWER_STRING, &args![center, CENTER_LABEL])
        .u32();
    add_viewer_string(e, strings, second);
    let half = this.at(BSMultiBoundAABB::HalfExtents);
    let third = e
        .call(POINT_GET_VIEWER_STRING, &args![half, HALF_EXTENTS_LABEL])
        .u32();
    add_viewer_string(e, strings, third);
}

/// Adds `string` to `strings` the way the exe does: through a local word
/// holding it.
fn add_viewer_string(e: &mut Engine, strings: Ptr, string: u32) {
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), string);
        e.call(ADD_VIEWER_STRING, &args![strings, local]);
    });
}

// Typed from 00c382a0
/// `BSMultiBoundAABB::QType` (Xbox PDB name of vtable slot 0x8c, which holds
/// this body): returns 1.
pub fn bs_multi_bound_aabb_q_type(_e: &mut Engine, _this: Ptr<BSMultiBoundAABB>) -> bool {
    true
}

// Typed from 00c382b0
/// `BSMultiBoundAABB::CheckBound` for a bound sphere (Xbox PDB, slot 0x98;
/// `sphere` points to centre x, y, z and radius). Returns 2 when the sphere
/// is inside the box on every axis (distance minus (half extent minus
/// radius) not above zero), 1 when it overlaps it (distance minus (half
/// extent plus radius) not above zero), 0 otherwise. The two tests are
/// carried per axis and the later axes are skipped once neither holds; an
/// unordered value fails its test. The radius is copied through the x87
/// stack (quieted).
pub fn bs_multi_bound_aabb_check_bound(
    e: &mut Engine,
    this: Ptr<BSMultiBoundAABB>,
    sphere: Ptr,
) -> u32 {
    let zero: f64 = e.global(ZERO);
    let radius = quiet(e.mem.f32(sphere.addr() + 0xc));
    let mut inside = true;
    let mut overlapping = true;
    for axis in 0..3u32 {
        if axis > 0 && !inside && !overlapping {
            break;
        }
        let point = e.mem.f32(sphere.addr() + 4 * axis);
        let center = e.mem.f32(this.addr() + 0xc + 4 * axis);
        let half = e.mem.f32(this.addr() + 0x18 + 4 * axis);
        let difference = point - center;
        let distance = absolute(e, difference) as f64;
        inside &= distance - (half as f64 - radius as f64) <= zero;
        overlapping &= distance - (half as f64 + radius as f64) <= zero;
    }
    if inside {
        2
    } else {
        overlapping as u32
    }
}

// Typed from 00c384f0
/// `BSMultiBoundAABB::CheckBound` for another bound (`other` a
/// `BSMultiBound`; Xbox PDB, slot 0x94): asks its shape (word at +0xc) for
/// its type through slot 0x8c. Type 1 (the value this class's own `QType`
/// returns): the centre difference (`00439ef0`) magnitudes plus the other
/// half extents minus this box's must all be not above zero for 2, else 0
/// (an unordered value does not count as above). Type 2: 0 unless the
/// other's centre passes `FastPointWithin`, then the other shape's eight
/// vertices (`00c37a00`, named `BSMultiBoundOBB::GetVertices` in the map; the
/// type is not confirmed as the oriented box) must all pass: 2, else 0.
/// Type 3: the shape's `GetNiBound` (slot 0xa4) fills a bound sphere that is
/// checked with this box's slot 0x98. Any other type: 0.
pub fn bs_multi_bound_aabb_check_bound_ov2(
    e: &mut Engine,
    this: Ptr<BSMultiBoundAABB>,
    other: Ptr,
) -> u32 {
    let shape = e.mem.u32(other.addr() + 0xc);
    match e.vcall(shape, SLOT_TYPE, &args![]).u32() {
        1 => {
            let zero: f64 = e.global(ZERO);
            let center = this.at(BSMultiBoundAABB::Center);
            let half = this.at(BSMultiBoundAABB::HalfExtents);
            e.with_stack(12, |e, offset| {
                e.call(POINT_SUBTRACT, &args![center, offset, shape + 0xc]);
                let mut excess = [0f32; 3];
                for axis in 0..3u32 {
                    let value = e.mem.f32(offset.addr() + 4 * axis);
                    let magnitude = absolute(e, value);
                    let other_half = e.mem.f32(shape + 0x18 + 4 * axis);
                    let own_half = e.mem.f32(half.addr() + 4 * axis);
                    excess[axis as usize] = crate::native::to_float(
                        (f64::from(magnitude) + f64::from(other_half)) - f64::from(own_half),
                    );
                }
                if excess.iter().any(|value| *value as f64 > zero) {
                    0
                } else {
                    2
                }
            })
        }
        2 => {
            let center = e.mem.f32(shape + 0xc);
            let center_y = e.mem.f32(shape + 0x10);
            let center_z = e.mem.f32(shape + 0x14);
            if !typed_call!(
                FAMILY,
                0x00c3_9560,
                bs_multi_bound_aabb_fast_point_within(e, this, center, center_y, center_z)
            ) {
                return 0;
            }
            e.with_stack(96, |e, vertices| {
                e.call(OBB_GET_VERTICES, &args![shape, vertices]);
                for vertex in 0..8u32 {
                    let at = vertices.addr() + 12 * vertex;
                    let (x, y, z) = (e.mem.f32(at), e.mem.f32(at + 4), e.mem.f32(at + 8));
                    if !typed_call!(
                        FAMILY,
                        0x00c3_9560,
                        bs_multi_bound_aabb_fast_point_within(e, this, x, y, z)
                    ) {
                        return 0;
                    }
                }
                2
            })
        }
        3 => e.with_stack(16, |e, sphere| {
            e.vcall(shape, SLOT_GET_NI_BOUND, &args![sphere]);
            e.vcall(this.addr(), SLOT_CHECK_BOUND_SPHERE, &args![sphere])
                .u32()
        }),
        _ => 0,
    }
}

// Typed from 00c38920
/// `BSMultiBoundAABB::CompletelyWithinFrustum` (Xbox PDB): false as soon as
/// any vertex tests 2 ("outside") against any plane of the frustum's mask
/// (word at +0x60), true otherwise.
pub fn bs_multi_bound_aabb_completely_within_frustum(
    e: &mut Engine,
    this: Ptr<BSMultiBoundAABB>,
    frustum: Ptr,
) -> bool {
    e.with_stack(96, |e, vertices| {
        e.call(0x00c3_9270, &args![this, vertices]);
        for plane in 0..6u32 {
            if (1u32 << plane) & e.mem.u32(frustum.addr() + 0x60) == 0 {
                continue;
            }
            for vertex in 0..8u32 {
                let side = typed_call!(
                    leaf::FAMILY,
                    0x0049_da80,
                    leaf::plane_side(
                        e,
                        frustum.byte_add(plane << 4),
                        vertices.byte_add(12 * vertex)
                    )
                );
                if side == 2 {
                    return false;
                }
            }
        }
        true
    })
}

// Typed from 00c389e0
/// `BSMultiBoundAABB::GetNiBound` (Xbox PDB name of vtable slot 0xa4, which
/// holds this body): fills the bound at `out` with the centre and, as the
/// radius, the length of the half extents (`00457990`, returned in `ST0`
/// and stored as a float).
pub fn bs_multi_bound_aabb_get_ni_bound(e: &mut Engine, this: Ptr<BSMultiBoundAABB>, out: Ptr) {
    let half = this.at(BSMultiBoundAABB::HalfExtents);
    let radius = crate::native::to_float(e.call(POINT_LENGTH, &args![half]).f64());
    let center = this.at(BSMultiBoundAABB::Center);
    copy_words(e, center.addr(), out.addr(), 3);
    e.mem.set_f32(out.addr() + 0xc, quiet(radius));
}

// Typed from 00c38a20
/// `BSMultiBoundAABB::QPointWithin` (Xbox PDB): whether the point at `point`
/// is within the box, with the tolerance `01016408` on every axis.
pub fn bs_multi_bound_aabb_q_point_within(
    e: &mut Engine,
    this: Ptr<BSMultiBoundAABB>,
    point: Ptr,
) -> bool {
    point_within(e, this, point)
}

// Typed from 00c38b00
// Translation incomplete: 00c38b00 - the stack-cookie check (00ec408c) at the end is not translated.
/// `BSMultiBoundAABB::MakeDebugGeom` (Xbox PDB, slot 0xa8): fills two
/// debug geometries from the box's eight vertices. `lines` gets its position
/// (+0x58) set to the box centre and 24 line vertices (each box edge's two
/// vertices relative to the centre, `00439ef0`) written into its data
/// (the data pointer is at +0xb8: positions at +0x20, colours at +0x28,
/// flags at +0x40), coloured with the four words at `011a9be0`, with the
/// flag bytes 1, 0 alternating. `triangles` gets the same position, 36
/// vertices (the box's 12 triangles) coloured with the four given colour
/// words, and its triangle list (`NiTriShapeData::GetTriList`) filled with
/// the identity indices 0..35.
#[allow(clippy::too_many_arguments)]
pub fn bs_multi_bound_aabb_make_debug_geom(
    e: &mut Engine,
    this: Ptr<BSMultiBoundAABB>,
    lines: Ptr,
    triangles: Ptr,
    color_0: u32,
    color_1: u32,
    color_2: u32,
    color_3: u32,
) {
    let center = this.at(BSMultiBoundAABB::Center);
    e.with_stack(96, |e, vertices| {
        e.call(0x00c3_9270, &args![this, vertices]);
        let line_color = [
            e.mem.u32(LINE_COLOR),
            e.mem.u32(LINE_COLOR + 4),
            e.mem.u32(LINE_COLOR + 8),
            e.mem.u32(LINE_COLOR + 12),
        ];
        let triangle_color = [color_0, color_1, color_2, color_3];
        let line_data = e.mem.u32(lines.addr() + 0xb8);
        let positions = e.mem.u32(line_data + 0x20);
        let colors = e.mem.u32(line_data + 0x28);
        let flags = e.mem.u32(line_data + 0x40);
        copy_words(e, center.addr(), lines.addr() + 0x58, 3);
        e.with_stack(12, |e, offset| {
            for edge in 0..12u32 {
                for end in 0..2u32 {
                    let vertex = EDGE_VERTICES[(edge * 2 + end) as usize] as u32;
                    let relative = e
                        .call(
                            POINT_SUBTRACT,
                            &args![vertices.byte_add(12 * vertex), offset, center],
                        )
                        .u32();
                    let slot = edge * 2 + end;
                    copy_words(e, relative, positions + 12 * slot, 3);
                    for (word, value) in line_color.iter().enumerate() {
                        e.mem.set_u32(
                            colors + 16 * slot + 4 * u32::try_from(word).expect("four channels"),
                            *value,
                        );
                    }
                    if end == 0 {
                        e.mem.set_u8(flags + slot, 1);
                    } else {
                        e.mem.set_u8(flags + slot, 0);
                    }
                }
            }
            let triangle_data = e.mem.u32(triangles.addr() + 0xb8);
            let positions = e.mem.u32(triangle_data + 0x20);
            let colors = e.mem.u32(triangle_data + 0x28);
            let list = e.call(GET_TRI_LIST, &args![triangle_data]).u32();
            copy_words(e, center.addr(), triangles.addr() + 0x58, 3);
            for triangle in 0..12u32 {
                for corner in 0..3u32 {
                    let slot = triangle * 3 + corner;
                    let vertex = TRIANGLE_VERTICES[slot as usize] as u32;
                    let relative = e
                        .call(
                            POINT_SUBTRACT,
                            &args![vertices.byte_add(12 * vertex), offset, center],
                        )
                        .u32();
                    copy_words(e, relative, positions + 12 * slot, 3);
                    for (word, value) in triangle_color.iter().enumerate() {
                        e.mem.set_u32(
                            colors + 16 * slot + 4 * u32::try_from(word).expect("four channels"),
                            *value,
                        );
                    }
                    e.mem
                        .set_u16(list + 2 * slot, u16::try_from(slot).expect("36 indices"));
                }
            }
        });
    });
}

// Typed from 00c39560
/// `BSMultiBoundAABB::FastPointWithin` (Xbox PDB): [`bs_multi_bound_aabb_q_point_within`]
/// with the point passed by value (three floats).
pub fn bs_multi_bound_aabb_fast_point_within(
    e: &mut Engine,
    this: Ptr<BSMultiBoundAABB>,
    x: f32,
    y: f32,
    z: f32,
) -> bool {
    e.with_stack(12, |e, point| {
        e.mem.set_f32(point.addr(), x);
        e.mem.set_f32(point.addr() + 4, y);
        e.mem.set_f32(point.addr() + 8, z);
        point_within(e, this, point)
    })
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00c3_7ec0,
            bs_multi_bound_aabb_bs_multi_bound_aabb(Ptr<BSMultiBoundAABB>) -> Ptr<BSMultiBoundAABB>
        ),
        entry!(
            0x00c3_7ee0,
            bs_multi_bound_aabb_create_clone(Ptr<BSMultiBoundAABB>, u32) -> Ptr<BSMultiBoundAABB>
        ),
        entry!(
            0x00c3_7f70,
            bs_multi_bound_aabb_copy_members(Ptr<BSMultiBoundAABB>, Ptr<BSMultiBoundAABB>, u32)
        ),
        entry!(
            0x00c3_7fc0,
            bs_multi_bound_aabb_load_binary(Ptr<BSMultiBoundAABB>, Ptr)
        ),
        entry!(
            0x00c3_8050,
            bs_multi_bound_aabb_save_binary(Ptr<BSMultiBoundAABB>, Ptr)
        ),
        entry!(
            0x00c3_8090,
            bs_multi_bound_aabb_is_equal(Ptr<BSMultiBoundAABB>, Ptr<BSMultiBoundAABB>) -> bool
        ),
        entry!(0x00c3_81a0, fn_00c381a0()-> Ptr<BSMultiBoundAABB>),
        entry!(
            0x00c3_8220,
            bs_multi_bound_aabb_get_viewer_strings(Ptr<BSMultiBoundAABB>, Ptr)
        ),
        entry!(
            0x00c3_82a0,
            bs_multi_bound_aabb_q_type(Ptr<BSMultiBoundAABB>) -> bool
        ),
        entry!(
            0x00c3_82b0,
            bs_multi_bound_aabb_check_bound(Ptr<BSMultiBoundAABB>, Ptr) -> u32
        ),
        entry!(
            0x00c3_84f0,
            bs_multi_bound_aabb_check_bound_ov2(Ptr<BSMultiBoundAABB>, Ptr) -> u32
        ),
        entry!(
            0x00c3_8920,
            bs_multi_bound_aabb_completely_within_frustum(Ptr<BSMultiBoundAABB>, Ptr) -> bool
        ),
        entry!(
            0x00c3_89e0,
            bs_multi_bound_aabb_get_ni_bound(Ptr<BSMultiBoundAABB>, Ptr)
        ),
        entry!(
            0x00c3_8a20,
            bs_multi_bound_aabb_q_point_within(Ptr<BSMultiBoundAABB>, Ptr) -> bool
        ),
        entry!(
            0x00c3_8b00,
            bs_multi_bound_aabb_make_debug_geom(
                Ptr<BSMultiBoundAABB>,
                Ptr,
                Ptr,
                u32,
                u32,
                u32,
                u32,
            )
        ),
        entry!(
            0x00c3_9560,
            bs_multi_bound_aabb_fast_point_within(Ptr<BSMultiBoundAABB>, f32, f32, f32) -> bool
        ),
    ]
}
