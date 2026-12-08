//! The POV search's small members: the edge-reference word getters, the wrapping-add key
//! helper, the 0x24-byte element address and its forwarder, the first-triangle step, the
//! scrap-heap init, the byte-count helper, and two `BSSimpleArray` destructor bodies. Then
//! batch 28b: the node-list unlink, the 8-byte word compares and the array find/append, the
//! nine scalar deleting destructors, the element constructors and construct loops, the
//! `BSSimpleArray` sized initialisers, buffer reserves and the 0x3C-byte element move, the
//! node/vert-handle/scrap array constructors and destructor body, and the A* search loop.

use super::layout::NavMeshTriangle;
use super::{double_global, float, float_global, real, FAMILY};
use crate::archives;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// The vtable of `BSSimpleArray<AStarNode<NavMeshPOVSearchNode, NavMeshPOVSearchLink>,1024>`
/// (`0106b44c`).
const NODE_ARRAY_VTABLE: u32 = 0x0106_b44c;
/// The vtable of `BSSimpleArray<FastNavMeshVertHandle,1024>` (`0106b460`).
const VERT_HANDLE_ARRAY_VTABLE: u32 = 0x0106_b460;

/// Callees.
const ARRAY_RELEASE: u32 = 0x0084_54f0;
const SCRAP_INIT: u32 = 0x00aa_5410;
const BYTES: u32 = 0x0042_f5d0;

/// A `BSSimpleArray`'s buffer (+4); a 0x24-byte element's stride.
const BUFFER: u32 = 4;
const ELEMENT_24: u32 = 0x24;

// Typed from 0069ef40
/// The low 14 bits of the 16-bit word at `this`.
pub fn low_14(e: &mut Engine, this: Ptr) -> u32 {
    u32::from(e.mem.u16(this.addr())) & 0x3fff
}

// Typed from 0069ef60
/// The top two bits of the 16-bit word at `this` (0 to 3).
pub fn top_2(e: &mut Engine, this: Ptr) -> u32 {
    (u32::from(e.mem.u16(this.addr())) & 0xc000) >> 0xe
}

// Typed from 0069f900
/// `a + b` (wrapping); `this` unread.
pub fn wrapping_add(_e: &mut Engine, _this: Ptr, a: u32, b: u32) -> u32 {
    a.wrapping_add(b)
}

// Typed from 006a1490
/// The address of element `index` of a `BSSimpleArray` of 0x24-byte elements (buffer at +4).
pub fn element_24(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    index
        .wrapping_mul(ELEMENT_24)
        .wrapping_add(e.mem.u32(this.addr() + BUFFER))
}

// Typed from 006a1400
/// Forwards to `006a1490`.
pub fn element_24_forward(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let r: u32 = typed_call!(FAMILY, 0x006a_1490, element_24(e, this, index));
    r
}

// Typed from 006a1420
/// `00558dd0(this, 0)`, its result returned.
pub fn first_triangle(e: &mut Engine, this: Ptr) -> u32 {
    let t: Ptr<NavMeshTriangle> = typed_call!(
        FAMILY,
        0x0055_8dd0,
        super::navmesh::triangle_at(e, this.cast(), 0)
    );
    t.addr()
}

// Typed from 006a1f70
/// `00aa5410(this, 0xD000)`; answers `this`.
pub fn scrap_init(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(SCRAP_INIT, &args![this, 0xd000u32]);
    this
}

// Typed from 006a28b0
/// `0042f5d0(first, count * 8)`; `this` unread.
pub fn byte_span(e: &mut Engine, _this: Ptr, first: u32, count: u32) -> u32 {
    e.call(BYTES, &args![first, count << 3]).u32()
}

// Typed from 006a2580
/// The node array's destructor body (by the vtable it sets): vtable `0106b44c`, then the release
/// (`008454f0(this, 1)`).
pub fn node_array_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), NODE_ARRAY_VTABLE);
    e.call(ARRAY_RELEASE, &args![this, 1u32]);
}

// Typed from 006a2900
/// The vert-handle array's destructor body (by the vtable it sets): vtable `0106b460`, then the
/// release (`008454f0(this, 1)`).
pub fn vert_handle_array_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VERT_HANDLE_ARRAY_VTABLE);
    e.call(ARRAY_RELEASE, &args![this, 1u32]);
}

// ---- Batch 28a: the navmeshpovsearch unit's 33 functions ----
//
// Every callee goes by address (`e.call`), also the ones of this batch and the ones already typed,
// so the differential runs log the same calls as the translations.

use crate::native::{float_precision, to_float, Real};

/// The vtables the constructors and destructors store (RTTI read from the exe).
const ARRAY_VTABLE_POV: u32 = 0x0106_b3b0;
const ARRAY_VTABLE_POV_ARRAY: u32 = 0x0106_b3d4;
const ARRAY_VTABLE_NODE: u32 = 0x0106_b3e8;
const ARRAY_VTABLE_LINK: u32 = 0x0106_b3fc;
const ARRAY_VTABLE_VERT_ARRAY: u32 = 0x0106_b410;
const ARRAY_VTABLE_REMOVE_INDEX: u32 = 0x0106_b424;
const POV_SEARCH_VTABLE: u32 = 0x0106_b39c;
const ASTAR_SEARCH_VTABLE: u32 = 0x0106_b3c4;

/// `NavMeshPOVSearch` and `AStarSearch` fields (Xbox PDB names, PC offsets).
const SEARCH_NODE_MAP: u32 = 0x14;
const SEARCH_QUEUE: u32 = 0x1ff4;
const BEST_NODE_SO_FAR: u32 = 0x2048;
const RUNNING_IN_TASKLET: u32 = 0x2054;
const ALL_POVS: u32 = 0x2058;
const POVS: u32 = 0x2068;
const START_POV: u32 = 0x2078;
const GOAL_POV: u32 = 0x207c;
const REQUEST: u32 = 0x2080;
const SOLUTION: u32 = 0x2084;
const NODES: u32 = 0x20d8;
const LINKS: u32 = 0x20e8;

/// Callees.
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const PLUS_EIGHT: u32 = 0x0041_3f40;
const ARRAY_SIZE: u32 = 0x0044_ddc0;
const ARRAY_ELEMENT: u32 = 0x0087_7a30;
const SAME_WORD: u32 = 0x0068_15c0;
const FIRST_WORD: u32 = 0x0055_9450;
const STEP: u32 = 0x0055_8dd0;
const ANGLE: u32 = 0x004b_5570;
const POINT_SET: u32 = 0x0069_85f0;
const POINT_MINUS_2D: u32 = 0x0069_8620;
const QUADRANT: u32 = 0x0069_8680;
const BASE_SET: u32 = 0x006c_4350;
const BASE_CTOR: u32 = 0x0062_40d0;
const ARRAY_FULL: u32 = 0x0043_8b90;
const GROWN_CAPACITY: u32 = 0x009a_3910;
const RECORD_COPY: u32 = 0x006c_f900;
const FIND_INTERSECTING_EDGE: u32 = 0x0069_8160;
const EDGE_HANDLE: u32 = 0x0069_a6c0;
const GET_MATCHING_EDGE: u32 = 0x0068_f670;
const GET_EDGE_EXTRA_INFO: u32 = 0x0068_f230;
const GET_EDGE_VERTICES: u32 = 0x0068_f040;
const SETTING_VALUE: u32 = 0x0040_3e20;
const TRIANGLE: u32 = 0x0055_82f0;
const TRIANGLE_FLAG: u32 = 0x0069_3b90;
const POINT3_SCALE: u32 = 0x0045_bb20;
const SEGMENT_POINT: u32 = 0x006b_a550;
const POINT3_ADD: u32 = 0x0063_c8a0;
const HANDLE_SET: u32 = 0x006b_c870;
const DIRECTION_STEP: u32 = 0x004a_0c10;
const CIRCLE_TEST_A: u32 = 0x006b_b8b0;
const CIRCLE_TEST_B: u32 = 0x006b_ab00;
const ARRAY_FIND: u32 = 0x0071_9b20;
const COMPARE: u32 = 0x006d_4ca0;
const SCALED_POINT: u32 = 0x0069_e0c0;
const POINT3_PLUS: u32 = 0x0043_9e90;
const POINT3_MINUS: u32 = 0x0043_9ef0;
const LENGTH_SQUARED: u32 = 0x004a_7290;
const LENGTH: u32 = 0x0045_7990;
const MAKE_LINE: u32 = 0x004b_3890;
const POINTER_SET: u32 = 0x0063_3c90;
const POINTER_RELEASE: u32 = 0x0045_cec0;
const THREE_WORD_CTOR: u32 = 0x0043_d410;
const UPDATE_PROPERTIES: u32 = 0x00a5_a040;
const ZERO_RECORD_STEP: u32 = 0x00a5_9c60;
const INIT_VERTICES: u32 = 0x006b_3eb0;
const INIT_NODES: u32 = 0x006b_3f40;
const EMPTY_DTOR: u32 = 0x0048_3710;
const NODE_HEAP_DTOR: u32 = 0x0098_2610;
const NODE_MAP_CTOR: u32 = 0x006b_3de0;
const QUEUE_CTOR: u32 = 0x006b_9470;
const THREAD_ID: u32 = 0x0040_fc90;
const BUILD_PATH: u32 = 0x006b_3cb0;
const ARRAY_RESIZE: u32 = 0x009f_6540;
const ARRAY_DESTROY: u32 = 0x0049_fc80;
const ARRAY_RELEASE_B: u32 = 0x0049_faf0;
const FIRST_LIST: u32 = 0x006a_1420;
const RECORD_AT: u32 = 0x0069_50d0;
const VERTEX_LIST_CTOR: u32 = 0x0069_17d0;
const VERTEX_LIST_DTOR: u32 = 0x0069_1800;
const VERTEX_AT: u32 = 0x005e_eda0;
const VERTEX_HANDLE: u32 = 0x0069_a660;
const HANDLE_APPEND: u32 = 0x006d_ba30;
const CORNER_EDGES: u32 = 0x0069_a9d0;
const VERTEX_POSITION: u32 = 0x0068_f0a0;
const EDGE_FLAG: u32 = 0x0068_f1d0;
const ARRAY_PUSH: u32 = 0x007c_b2e0;
const PAIR: u32 = 0x004b_0680;
const ARRAY_REMOVE: u32 = 0x006b_f8f0;
const LOCATION_ASSIGN: u32 = 0x006d_cce0;
const RESOLVE_INFO: u32 = 0x006d_d6f0;
const LOCATION_RESOLVED: u32 = 0x006d_d6a0;
const GET_NAVMESH_AND_TRIANGLE: u32 = 0x006d_d640;
const LOCATION_POSITION: u32 = 0x005c_3420;
const LOCATION_CTOR: u32 = 0x006d_cf20;
const NAVMESH_INFO: u32 = 0x0068_efb0;
const LINK_AT: u32 = 0x006b_30e0;
const START_NODE: u32 = 0x006b_32f0;
const NODE_FOR_KEY: u32 = 0x006b_3420;
const ROOT_TEST: u32 = 0x0052_aa80;
const PATH_MANAGER_INSTANCE: u32 = 0x0047_d0b0;
const PATH_MANAGER_DEBUG: u32 = 0x006e_bbd0;
const NODE_CTOR: u32 = 0x00a5_ecb0;
const ROOT_SET: u32 = 0x0066_b0d0;
const COLOUR: u32 = 0x0041_4430;
const CREATE_SPHERE: u32 = 0x00c5_6680;
const SET_TRANSLATE: u32 = 0x0044_0460;
const PROPERTY_CTOR: u32 = 0x0043_91c0;
const PROPERTY_SET: u32 = 0x0049_ed90;
const ATTACH_PROPERTY: u32 = 0x0043_9410;
const NO_LIGHTING: u32 = 0x004b_6e90;
const PREPARE_OBJECT: u32 = 0x00b5_7e30;
const PARENT_LINK: u32 = 0x007d_6bb0;
const LENGTH_2D: u32 = 0x0059_5c80;
const TANGENTS: u32 = 0x006b_b570;
const CROSS: u32 = 0x004b_3800;
const ABS: u32 = 0x0040_8840;
const NODE_COST: u32 = 0x006b_9130;
const SET_COST: u32 = 0x0052_ce20;
const HOLDER_CTOR: u32 = 0x0042_fb00;
const HOLDER_DTOR: u32 = 0x0042_fa40;
const LOCATION_DTOR: u32 = 0x004f_f7e0;

/// The batch's own addresses, called by address like every other callee.
const DTOR_BODY: u32 = 0x0069_e200;
const POV_CTOR: u32 = 0x0069_e2c0;
const POV_SDD: u32 = 0x0069_efa0;
const ARRAY_CTOR_POV: u32 = 0x006a_14b0;
const ASTAR_DTOR: u32 = 0x006a_15b0;
const ARRAY_CTOR_VERT_ARRAY: u32 = 0x006a_19b0;
const ARRAY_CTOR_REMOVE_INDEX: u32 = 0x006a_1a00;
const CONTAINS_KEY: u32 = 0x006a_1460;
const SET_SIZE: u32 = 0x006a_1720;
const ROTATE: u32 = 0x006a_0520;
const ROTATE_BACK: u32 = 0x006a_0580;
const SEGMENT_ANGLE: u32 = 0x006a_07a0;
const ANGLE_OF: u32 = 0x006a_0840;
const SET_NODE_DATA: u32 = 0x006a_08d0;
const ARC_COST: u32 = 0x006a_0940;
const SEGMENT_COST: u32 = 0x006a_0ac0;
const CHECK_ARC2: u32 = 0x006a_0c50;
const CHECK_SEGMENT: u32 = 0x006a_0ef0;
const DRAW_ARC: u32 = 0x006a_1180;
const DRAW_LINE: u32 = 0x006a_1330;
const RUN_SEARCH: u32 = 0x006a_1630;
const BUILD_POV_LIST: u32 = 0x0069_e3b0;

/// Callees this batch does not port; the tests list them as called plainly by the translations.
const SPHERE_NEW: u32 = 0x006a_04b0;
const DIRECTION_OF: u32 = 0x006a_04e0;
const SEGMENT_NEW: u32 = 0x006a_05e0;
const ARC_CONTAINS: u32 = 0x006a_0660;
const ROTATE_OUT: u32 = 0x006a_0e90;
const RECORD_FROM: u32 = 0x006a_0e50;
const RECORD_CTOR: u32 = 0x006a_0480;
const RECORD_BASE: u32 = 0x006a_0c10;
const REQUEST_RADIUS: u32 = 0x0069_ef80;
const NODE_WORD_54: u32 = 0x006a_1b60;
const FIND_INDEX: u32 = 0x006a_1aa0;
const APPEND_PAIR: u32 = 0x006a_1a50;
const RESERVE_21C0: u32 = 0x006a_21c0;
const CONSTRUCT_POVS: u32 = 0x006a_2000;
const INIT_POV_ARRAYS: u32 = 0x006a_20a0;
const INIT_LINK_ARRAY: u32 = 0x006a_2130;
const INIT_VERT_ARRAYS: u32 = 0x006a_2310;
const INIT_PAIRS: u32 = 0x006a_2470;

/// An array vtable's allocate and reallocate slots.
const SLOT_ALLOCATE: u32 = 0x4;
/// The debug root's attach slot.
const SLOT_ATTACH: u32 = 0xdc;
/// The arc walk's step limit.
const ARC_STEPS: u32 = 0x18;

/// The exe's data the batch reads.
const ORIGIN: u32 = 0x011f_426c;
const ZERO: u32 = 0x0101_2060;
const TWO_PI: u32 = 0x0101_ff48;
const GOAL_DISTANCE_SCALE: u32 = 0x0101_de30;
const BLOCKED_COST_TYPE_5: u32 = 0x0101_62c0;
const BLOCKED_COST: u32 = 0x0101_6410;
const EDGE_MIDPOINT_SCALE: u32 = 0x0101_6248;
const EDGE_PULL_SCALE: u32 = 0x0101_3ea4;
const ARC_STEP: u32 = 0x0106_4f64;
const ARC_STEP_REVERSED: u32 = 0x0106_b3a8;
const SETTING: u32 = 0x011d_6ef0;
const DEBUG_DRAW: u32 = 0x011d_6dcc;
const DEBUG_ROOT: u32 = 0x011d_6ddc;
const EDGE_POV_RADIUS: u32 = 0x0101_7b78;
const DUPLICATE_DISTANCE_SQUARED: u32 = 0x0101_81e8;
const SPHERE_ALPHA: u32 = 0x0103_0ff4;
const WEDGE_STEP: u32 = 0x0101_ff34;
const CROSS_LIMIT: u32 = 0x0106_b170;
const HEIGHT_LIMIT: u32 = 0x0104_ed58;
const BLOCKED: u32 = 0x0102_31b0;
const HEIGHT_SCALE: u32 = 0x0102_90f0;
const COLOUR_BLOCKED: u32 = 0x011a_9c20;
const COLOUR_COVERED: u32 = 0x011a_9bf0;
const COLOUR_CLEAR: u32 = 0x011a_9c00;

/// Runs `body` on a block standing in for the function's stack frame, exactly as the translation
/// does: `locals` bytes below EBP, the saved EBP and return address, then the argument words.
fn with_frame<R>(
    e: &mut Engine,
    locals: u32,
    words: &[u32],
    body: impl FnOnce(&mut Engine, u32) -> R,
) -> R {
    let size = locals + 8 + 4 * u32::try_from(words.len()).expect("word count");
    e.with_stack(size, |e, block| {
        let ebp = block.addr() + locals;
        for (i, word) in words.iter().enumerate() {
            e.mem
                .set_u32(ebp + 8 + 4 * u32::try_from(i).expect("index"), *word);
        }
        body(e, ebp)
    })
}

/// Copies `count` words.
fn copy_words(e: &mut Engine, to: u32, from: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}

/// A scalar deleting destructor's tail: `operator delete` on `this` when bit 0 of `flags` is set;
/// returns `this`.
fn delete_if(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

/// The word at +8 of an array: its size.
fn array_size(e: &mut Engine, array: u32) -> u32 {
    e.call(ARRAY_SIZE, &args![array]).u32()
}

/// The address of list `index` of `lists`.
fn list_at(e: &mut Engine, lists: u32, index: u32) -> u32 {
    e.call(STEP, &args![lists, index]).u32()
}

/// The size of list `index` of `lists`.
fn inner_size(e: &mut Engine, lists: u32, index: u32) -> u32 {
    let list = list_at(e, lists, index);
    array_size(e, list)
}

/// The POV at `index` of list `list` of `lists`.
fn pov_at(e: &mut Engine, lists: u32, list: u32, index: u32) -> u32 {
    let inner = list_at(e, lists, list);
    let slot = e.call(ARRAY_ELEMENT, &args![inner, index]).u32();
    e.mem.u32(slot)
}

/// `operator new(0x38)` and, when that gives a block, the `NavMeshPOV` constructor (`0069e2c0`);
/// 0 otherwise.
fn new_pov(e: &mut Engine) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![0x38u32]).u32();
    if block != 0 {
        e.call(POV_CTOR, &args![Ptr::<()>::new(block)]).u32()
    } else {
        0
    }
}

/// The radius float of the request (`0069ef80` on `pRequest`), stored as a float.
fn request_radius(e: &mut Engine, this: u32) -> u32 {
    let request = e.mem.u32(this + REQUEST);
    to_float(
        e.call(REQUEST_RADIUS, &args![Ptr::<()>::new(request)])
            .f64(),
    )
    .to_bits()
}

/// The debug-draw switch.
fn debug_draw(e: &mut Engine) -> bool {
    e.global::<u8>(DEBUG_DRAW) != 0
}

/// The arc step for an arc's flag: the float at `01064f64` when clear, at `0106b3a8` when set.
fn arc_step(e: &mut Engine, flag: u32) -> f32 {
    let constant = if flag == 0 {
        ARC_STEP
    } else {
        ARC_STEP_REVERSED
    };
    float_global(e, constant)
}

/// `0069e0c0` then `00439e90`: `center` plus the 2D vector `direction` scaled by `radius` (bits),
/// into `out` (through a temporary at `temp`).
fn arc_point(e: &mut Engine, center: u32, direction: u32, radius: u32, temp: u32, out: u32) -> u32 {
    let offset = e.call(SCALED_POINT, &args![direction, temp, radius]).u32();
    e.call(POINT3_PLUS, &args![center, out, offset]).u32()
}

/// `!(left > right)` as the exe's `FCOMPP; TEST AH,0x41; JNZ` takes it: less, equal or unordered.
#[inline(always)]
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the exe: an unordered comparison passes.
fn not_greater<R: Real>(left: R, right: R) -> bool {
    !(left > right)
}

/// The radius squared (at the running thread's precision, unstored) against a squared distance
/// (a callee's ST0), as the exe's flag test takes it.
#[inline(always)]
fn radius_not_above<R: Real>(radius: f32, distance: f64) -> bool {
    not_greater(real::<R>(radius) * real::<R>(radius), R::narrow(distance))
}

// Typed from 006a0840
/// The angle of the 2D vector at `this`: `004b5570(y, x)`.
pub fn angle_of(e: &mut Engine, this: Ptr) -> f64 {
    let x = e.mem.u32(this.addr());
    let y = e.mem.u32(this.addr() + 4);
    e.call(ANGLE, &args![y, x]).f64()
}

// Typed from 006a06f0
/// Orders two 2D vectors by angle: with the quadrants (`00698680`, signed) of `this` and `other`,
/// a lower quadrant is true, a higher one false; in the same quadrant, for quadrants 0 and 3 true
/// when `other`'s second coordinate is not below this one's, else true when it is not above it.
pub fn orders_by_angle(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let mine = e.call(QUADRANT, &args![this]).i32();
    let theirs = e.call(QUADRANT, &args![other]).i32();
    if mine < theirs {
        return true;
    }
    if mine > theirs {
        return false;
    }
    let this_y = f32::from_bits(e.mem.u32(this.addr() + 4));
    let other_y = f32::from_bits(e.mem.u32(other.addr() + 4));
    if mine == 0 || mine == 3 {
        other_y >= this_y
    } else {
        other_y <= this_y
    }
}

/// The in-place 2D rotation of `base` by `other` at the running thread's precision `R`:
/// `(x*ox - y*oy, y*ox + x*oy)` for [`rotate`], `(x*ox + y*oy, y*ox - x*oy)` for [`rotate_back`].
#[inline(always)]
fn turn_in_place<R: Real>(e: &mut Engine, base: u32, other: u32, forward: bool) {
    let x = real::<R>(f32::from_bits(e.mem.u32(base)));
    let y = real::<R>(f32::from_bits(e.mem.u32(base + 4)));
    let ox = real::<R>(f32::from_bits(e.mem.u32(other)));
    let oy = real::<R>(f32::from_bits(e.mem.u32(other + 4)));
    if forward {
        e.mem.set_u32(base, float(x * ox - y * oy).to_bits());
        e.mem.set_u32(base + 4, float(y * ox + x * oy).to_bits());
    } else {
        e.mem.set_u32(base, float(x * ox + y * oy).to_bits());
        e.mem.set_u32(base + 4, float(y * ox - x * oy).to_bits());
    }
}

// Typed from 006a0520
/// Rotates the 2D vector `this` by `other` in place (complex product). Returns `this`.
pub fn rotate(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let base = this.addr();
    let other = other.addr();
    if float_precision() {
        turn_in_place::<f32>(e, base, other, true);
    } else {
        turn_in_place::<f64>(e, base, other, true);
    }
    this
}

// Typed from 006a0580
/// Rotates the 2D vector `this` back by `other` in place (product with the conjugate). Returns
/// `this`.
pub fn rotate_back(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let base = this.addr();
    let other = other.addr();
    if float_precision() {
        turn_in_place::<f32>(e, base, other, false);
    } else {
        turn_in_place::<f64>(e, base, other, false);
    }
    this
}

/// The scaled angle of `006a07a0` at the running thread's precision `R`.
#[inline(always)]
fn scaled_segment_angle<R: Real>(
    angle: f32,
    two_pi: f64,
    scale: f32,
    flag: u32,
    negative: bool,
) -> f64 {
    let a = real::<R>(angle);
    let tp = R::narrow(two_pi);
    let s = real::<R>(scale);
    let result = if flag == 0 {
        if negative {
            (a + tp) * s
        } else {
            a * s
        }
    } else if negative {
        -a * s
    } else {
        (tp - a) * s
    };
    f64::from(f32::from_bits(result.store()))
}

// Typed from 006a07a0
/// The angle of the segment's direction (`00698620` with +8 and +0, then `006a0840`), stored as a
/// float `a`, scaled: with the word at +0x10 clear, `(a + 2pi) * scale` for a negative `a`, else
/// `a * scale`; with it set, `-a * scale` for a negative `a`, else `(2pi - a) * scale`. The result
/// stored as a float is returned (ST0).
pub fn segment_angle(e: &mut Engine, this: Ptr, scale: f32) -> f64 {
    let angle_bits = e.with_stack(8, |e, local| {
        e.call(POINT_MINUS_2D, &args![this.addr() + 8, local, this]);
        let angle = e.call(ANGLE_OF, &args![local]).f64();
        to_float(angle).to_bits()
    });
    let angle = f32::from_bits(angle_bits);
    let negative = f64::from(angle) < double_global(e, ZERO);
    let two_pi = double_global(e, TWO_PI);
    if float_precision() {
        scaled_segment_angle::<f32>(
            angle,
            two_pi,
            scale,
            e.mem.u32(this.addr() + 0x10),
            negative,
        )
    } else {
        scaled_segment_angle::<f64>(
            angle,
            two_pi,
            scale,
            e.mem.u32(this.addr() + 0x10),
            negative,
        )
    }
}

// Typed from 006a08a0
/// `NavMeshPOVSearch::IsGoalNode` (Xbox PDB): whether the POV of `node`'s data (`00413f40` gives
/// `node + 8`, whose first word is `pPOV`) has type 4.
pub fn is_goal_node(e: &mut Engine, _this: Ptr, node: Ptr) -> bool {
    let data = e.call(PLUS_EIGHT, &args![node]).u32();
    let pov = e.mem.u32(data);
    e.mem.u32(pov) == 4
}

// Typed from 006a08d0
/// Sets a search node's data (`00413f40`, `node + 8`) to `pov`, `direction` and `index`, and the
/// node's heuristic (+4) to the distance from the POV's center to the goal POV's (`pGoalPov` +4;
/// `00439ef0`, `00457990`) times the double at `0101de30`, stored as a float.
pub fn set_node_data(e: &mut Engine, this: Ptr, node: Ptr, pov: u32, direction: u32, index: u32) {
    let data = e.call(PLUS_EIGHT, &args![node]).u32();
    e.mem.set_u32(data, pov);
    let data = e.call(PLUS_EIGHT, &args![node]).u32();
    e.mem.set_u32(data + 4, direction);
    let data = e.call(PLUS_EIGHT, &args![node]).u32();
    e.mem.set_u32(data + 8, index);
    let goal = e.mem.u32(this.addr() + GOAL_POV);
    let distance = e.with_stack(0xc, |e, local| {
        let difference = e.call(POINT3_MINUS, &args![pov + 4, local, goal + 4]).u32();
        e.call(LENGTH, &args![difference]).f64()
    });
    let scale = double_global(e, GOAL_DISTANCE_SCALE);
    let heuristic = if float_precision() {
        mul_double_store::<f32>(distance, scale)
    } else {
        mul_double_store::<f64>(distance, scale)
    };
    e.mem.set_u32(node.addr() + 4, heuristic.to_bits());
}

/// An ST0 result times a `double` memory operand, stored to a float (`FSTP dword`), at the
/// running thread's precision `R`.
#[inline(always)]
fn mul_double_store<R: Real>(a: f64, d: f64) -> f32 {
    float(R::narrow(a) * R::narrow(d))
}

/// The shared walk of `006a0940` and `006a0ac0` over every POV of every list in `POVs` (+0x2068):
/// skips `exclude`, the node's own POV (`node_slot`, read from memory) and the POVs whose
/// duplicates (`pDuplicates` +0x30) contain it (`00719b20` with `009a3830`); `test` decides on the
/// others and gives the result for the first it accepts. 1.0 when none blocks.
fn first_blocking_pov(
    e: &mut Engine,
    this: Ptr,
    node_slot: u32,
    exclude: u32,
    mut test: impl FnMut(&mut Engine, u32) -> Option<f64>,
) -> f64 {
    let lists = this.addr() + POVS;
    let mut list = 0u32;
    loop {
        let count = array_size(e, lists);
        if list >= count {
            return 1.0;
        }
        let mut index = 0u32;
        loop {
            let inner = list_at(e, lists, list);
            let size = array_size(e, inner);
            if index >= size {
                break;
            }
            let inner = list_at(e, lists, list);
            let slot = e.call(ARRAY_ELEMENT, &args![inner, index]).u32();
            let pov = e.mem.u32(slot);
            if pov != exclude && pov != e.mem.u32(node_slot) {
                let duplicates = e.mem.u32(pov + 0x30);
                let found = e
                    .call(ARRAY_FIND, &args![duplicates, node_slot, 0u32, COMPARE])
                    .u32();
                if found == 0xffff_ffff {
                    if let Some(result) = test(e, pov) {
                        return result;
                    }
                }
            }
            index = index.wrapping_add(1);
        }
        list = list.wrapping_add(1);
    }
}

/// The cost of a blocking POV: the float at `010162c0` for type 5, else the one at `01016410`.
fn blocked_cost(e: &mut Engine, pov: u32) -> f64 {
    let constant = if e.mem.u32(pov) == 5 {
        BLOCKED_COST_TYPE_5
    } else {
        BLOCKED_COST
    };
    f64::from(float_global(e, constant))
}

// Typed from 006a0940
/// The cost factor of the arc around `pov` (ST0). The arc's end is `pov`'s center plus the arc's
/// 2D direction scaled by `pov`'s radius (`0069e0c0`, `00439e90`). Every other POV of `POVs` (see
/// [`first_blocking_pov`]) whose center is not nearer the end than its radius and for which
/// `006bb8b0(circle, arc, other)` is false makes the result its blocked cost; otherwise 1.0.
#[allow(clippy::too_many_arguments)] // The exe's argument words.
pub fn arc_cost(
    e: &mut Engine,
    this: Ptr,
    pov: u32,
    first_x: u32,
    first_y: u32,
    second_x: u32,
    second_y: u32,
    flag: u32,
    exclude: u32,
) -> f64 {
    let words = [pov, first_x, first_y, second_x, second_y, flag, exclude];
    with_frame(e, 0x54, &words, |e, ebp| {
        let circle = ebp - 0x10;
        let radius = e.mem.u32(pov + 0x10);
        super::pov::sphere_new_plain(
            e,
            Ptr::new(circle),
            Ptr::new(pov + 4),
            f32::from_bits(radius),
        );
        let radius = e.mem.u32(ebp - 4);
        let offset = e
            .call(SCALED_POINT, &args![ebp + 0xc, ebp - 0x44, radius])
            .u32();
        let end = ebp - 0x1c;
        e.call(POINT3_PLUS, &args![circle, end, offset]);
        first_blocking_pov(e, this, ebp + 8, exclude, |e, other| {
            let other_circle = ebp - 0x38;
            let radius = e.mem.u32(other + 0x10);
            super::pov::sphere_new_plain(
                e,
                Ptr::new(other_circle),
                Ptr::new(other + 4),
                f32::from_bits(radius),
            );
            let difference = e
                .call(POINT3_MINUS, &args![other_circle, ebp - 0x50, end])
                .u32();
            let distance = e.call(LENGTH_SQUARED, &args![difference]).f64();
            let radius = f32::from_bits(e.mem.u32(ebp - 0x2c));
            let blocks = if float_precision() {
                radius_not_above::<f32>(radius, distance)
            } else {
                radius_not_above::<f64>(radius, distance)
            };
            if blocks
                && e.call(CIRCLE_TEST_A, &args![circle, ebp + 0xc, other_circle])
                    .u8()
                    == 0
            {
                return Some(blocked_cost(e, other));
            }
            None
        })
    })
}

// Typed from 006a0ac0
/// The cost factor of the segment to `point` (ST0). Every other POV of `POVs` (see
/// [`first_blocking_pov`]) whose center is not nearer `point` than its radius and for which
/// `006bab00(center, radius, point, extra)` is true makes the result its blocked cost; otherwise
/// 1.0.
pub fn segment_cost(
    e: &mut Engine,
    this: Ptr,
    pov: u32,
    point: u32,
    extra: u32,
    exclude: u32,
) -> f64 {
    with_frame(e, 0x1c, &[pov, point, extra, exclude], |e, ebp| {
        first_blocking_pov(e, this, ebp + 8, exclude, |e, other| {
            let difference = e
                .call(POINT3_MINUS, &args![other + 4, ebp - 0x18, point])
                .u32();
            let distance = e.call(LENGTH_SQUARED, &args![difference]).f64();
            let radius = f32::from_bits(e.mem.u32(other + 0x10));
            let blocks = if float_precision() {
                radius_not_above::<f32>(radius, distance)
            } else {
                radius_not_above::<f64>(radius, distance)
            };
            if blocks
                && e.call(
                    CIRCLE_TEST_B,
                    &args![other + 4, radius.to_bits(), point, extra],
                )
                .u8()
                    != 0
            {
                return Some(blocked_cost(e, other));
            }
            None
        })
    })
}

// Typed from 006a0ef0
/// `NavMeshPOVSearch::CheckSegmentAgainstNavMesh` (Xbox PDB): walks the navmesh from `from` (a
/// triangle handle with a point at +0xC) towards the point `to`, edge by edge
/// (`NavMesh::FindInterectingEdge2`). When no edge is crossed the end record (`006a0c10` with the
/// handle and `to`) goes to `out` (`006cf900`) and the result is true. A crossed edge is passable
/// when it has a matching edge (`GetMatchingEdge_ov4`), unless the setting at `011d6ef0` is below
/// the request's float (+0x68 of `pRequest`) and the next triangle's flag (`005582f0`,
/// `00693b90`) is set, or the edge's extra info (`GetEdgeExtraInfo`) has type 1; an impassable
/// edge writes the record at the crossing to `out` and gives false. On a change of navmesh the
/// walk restarts from a point pulled towards the matching edge's middle (`GetEdgeVertices`,
/// `0045bb20`, `006ba550`, `0063c8a0`), else from the crossing; the handle moves on (`006bc870`).
pub fn check_segment_against_navmesh(
    e: &mut Engine,
    this: Ptr,
    from: Ptr,
    to: Ptr,
    out: Ptr,
) -> bool {
    with_frame(e, 0xf0, &[from.addr(), to.addr(), out.addr()], |e, ebp| {
        let start = ebp - 0x30;
        let end = ebp - 0x24;
        copy_words(e, start, from.addr() + 0xc, 3);
        copy_words(e, end, to.addr(), 3);
        e.call(POINT3_MINUS, &args![end, ebp - 0x3c, start]);
        e.call(DIRECTION_STEP, &args![ebp - 0x3c]);
        let position = ebp - 0x18;
        copy_words(e, position, start, 3);
        let handle = ebp - 0xc;
        e.call(BASE_SET, &args![handle, from]);
        loop {
            let crossing = ebp - 0x50;
            let navmesh = e.mem.u32(handle);
            let triangle = u32::from(e.mem.u16(handle + 4));
            let extra = e.mem.u32(handle + 8);
            e.call(
                FIND_INTERSECTING_EDGE,
                &args![navmesh, crossing, triangle, extra, position, end],
            );
            if e.mem.u32(crossing) == 0 {
                let record = e
                    .call(
                        RECORD_BASE,
                        &args![Ptr::<()>::new(ebp - 0x9c), handle, Ptr::<()>::new(end)],
                    )
                    .u32();
                e.call(RECORD_COPY, &args![out, record]);
                return true;
            }
            let edge = ebp - 0x5c;
            let navmesh = e.mem.u32(handle);
            let triangle = u32::from(e.mem.u16(handle + 4));
            let edge_index = e.mem.u32(crossing + 4);
            e.call(EDGE_HANDLE, &args![edge, navmesh, triangle, edge_index]);
            let matching = ebp - 0x6c;
            e.call(BASE_CTOR, &args![matching]);
            let edge_navmesh = e.mem.u32(edge);
            let found = e
                .call(GET_MATCHING_EDGE, &args![edge_navmesh, edge, matching])
                .u8();
            e.mem.set_u8(ebp - 0x5d, found);
            if found != 0 {
                let request = e.mem.u32(this.addr() + REQUEST);
                let limit = e
                    .call(REQUEST_RADIUS, &args![Ptr::<()>::new(request)])
                    .f64();
                let setting = e.call(SETTING_VALUE, &args![SETTING]).u32();
                let value = f64::from(f32::from_bits(e.mem.u32(setting)));
                if value < limit {
                    let next_navmesh = e.mem.u32(matching);
                    let next_triangle = u32::from(e.mem.u16(matching + 4));
                    let record = e.call(TRIANGLE, &args![next_navmesh, next_triangle]).u32();
                    if e.call(TRIANGLE_FLAG, &args![record]).u8() != 0 {
                        e.mem.set_u8(ebp - 0x5d, 0);
                    }
                }
                let edge_navmesh = e.mem.u32(edge);
                let edge_triangle = u32::from(e.mem.u16(edge + 4));
                let edge_index = e.mem.u32(edge + 8);
                let info = e
                    .call(
                        GET_EDGE_EXTRA_INFO,
                        &args![edge_navmesh, edge_triangle, edge_index],
                    )
                    .u32();
                if info != 0 && e.mem.u32(info) == 1 {
                    e.mem.set_u8(ebp - 0x5d, 0);
                }
            }
            if e.mem.u8(ebp - 0x5d) == 0 {
                let record = e
                    .call(
                        RECORD_BASE,
                        &args![Ptr::<()>::new(ebp - 0xe4), edge, crossing + 8],
                    )
                    .u32();
                e.call(RECORD_COPY, &args![out, record]);
                return false;
            }
            if e.mem.u32(handle) != e.mem.u32(matching) {
                let next_navmesh = e.mem.u32(matching);
                let next_triangle = u32::from(e.mem.u16(matching + 4));
                let next_edge = e.mem.u32(matching + 8);
                let vertices = ebp - 0x84;
                e.call(
                    GET_EDGE_VERTICES,
                    &args![next_navmesh, vertices, next_triangle, next_edge],
                );
                let half = float_global(e, EDGE_MIDPOINT_SCALE).to_bits();
                let first = e.mem.u32(vertices);
                let second = e.mem.u32(vertices + 4);
                let middle = ebp - 0x7c;
                let sum = e.call(POINT3_PLUS, &args![first, ebp - 0xa8, second]).u32();
                e.call(POINT3_SCALE, &args![sum, middle, half]);
                let first = e.mem.u32(vertices);
                let second = e.mem.u32(vertices + 4);
                let point = e
                    .call(
                        SEGMENT_POINT,
                        &args![ebp - 0xb4, first, second, crossing + 8, end],
                    )
                    .u32();
                copy_words(e, position, point, 3);
                let pull = float_global(e, EDGE_PULL_SCALE).to_bits();
                let towards = e
                    .call(POINT3_MINUS, &args![middle, ebp - 0xc0, position])
                    .u32();
                let step = e
                    .call(POINT3_SCALE, &args![towards, ebp - 0xcc, pull])
                    .u32();
                e.call(POINT3_ADD, &args![position, step]);
            } else {
                copy_words(e, position, crossing + 8, 3);
            }
            e.call(HANDLE_SET, &args![handle, matching]);
        }
    })
}

// Typed from 006a0c50
/// `NavMeshPOVSearch::CheckArcAgainstNavMesh2` (Xbox PDB): walks the arc around `pov` (center and
/// radius +0xC) in at most 0x18 steps of the arc step angle (`006a04e0`, rotations `006a0e90`),
/// checking each chord against the navmesh (`006a0ef0`) from the record built from `start`
/// (`006a0e50`); the last chord runs to the arc's end (its second point). A failed chord, or a
/// walk that takes all 0x18 steps, gives false; the record reached goes to `out` (`006cf900`) on
/// every exit.
#[allow(clippy::too_many_arguments)] // The exe's argument words.
pub fn check_arc_against_navmesh2(
    e: &mut Engine,
    this: Ptr,
    start: Ptr,
    pov: Ptr,
    first_x: u32,
    first_y: u32,
    second_x: u32,
    second_y: u32,
    flag: u32,
    out: Ptr,
) -> bool {
    let words = [
        start.addr(),
        pov.addr(),
        first_x,
        first_y,
        second_x,
        second_y,
        flag,
        out.addr(),
    ];
    with_frame(e, 0xa8, &words, |e, ebp| {
        let center = pov.addr();
        let step = arc_step(e, flag);
        let rotation = ebp - 0x68;
        e.call(
            DIRECTION_OF,
            &args![Ptr::<()>::new(rotation), step.to_bits()],
        );
        let current = ebp - 0x38;
        let next = ebp - 0x5c;
        e.call(POINT_SET, &args![current, ebp + 0x10]);
        e.call(ROTATE_OUT, &args![current, next, rotation]);
        let radius = e.mem.u32(center + 0xc);
        let point = ebp - 0x24;
        arc_point(e, center, current, radius, ebp - 0x74, point);
        let record = ebp - 0x54;
        e.call(RECORD_FROM, &args![Ptr::<()>::new(record), start]);
        let reached = ebp - 0x18;
        e.call(RECORD_CTOR, &args![Ptr::<()>::new(reached)]);
        e.mem.set_u32(ebp - 0x3c, 0xffff_ffff);
        let mut steps = 0u32;
        while e
            .call(
                ARC_CONTAINS,
                &args![Ptr::<()>::new(ebp + 0x10), Ptr::<()>::new(next)],
            )
            .bool()
            && steps < ARC_STEPS
        {
            e.mem.set_u32(ebp - 0x4c, 0xffff_ffff);
            let clear = e
                .call(
                    CHECK_SEGMENT,
                    &args![
                        this,
                        Ptr::<()>::new(record),
                        Ptr::<()>::new(point),
                        Ptr::<()>::new(reached)
                    ],
                )
                .bool();
            if !clear {
                e.call(RECORD_COPY, &args![out, reached]);
                return false;
            }
            e.call(RECORD_COPY, &args![record, reached]);
            e.call(POINT_SET, &args![current, next]);
            let rotated = e
                .call(ROTATE_OUT, &args![current, ebp - 0x7c, rotation])
                .u32();
            e.call(POINT_SET, &args![next, rotated]);
            let radius = e.mem.u32(center + 0xc);
            let sum = arc_point(e, center, next, radius, ebp - 0x88, ebp - 0x94);
            copy_words(e, point, sum, 3);
            let reached_word = e.mem.u32(ebp - 0x10);
            e.mem.set_u32(ebp - 0x3c, reached_word);
            steps = steps.wrapping_add(1);
        }
        if steps == ARC_STEPS {
            e.call(RECORD_COPY, &args![out, reached]);
            return false;
        }
        let radius = e.mem.u32(center + 0xc);
        let last = ebp - 0x30;
        arc_point(e, center, ebp + 0x18, radius, ebp - 0xa0, last);
        e.mem.set_u32(ebp - 0x4c, 0xffff_ffff);
        let clear = e
            .call(
                CHECK_SEGMENT,
                &args![
                    this,
                    Ptr::<()>::new(record),
                    Ptr::<()>::new(last),
                    Ptr::<()>::new(reached)
                ],
            )
            .bool();
        e.call(RECORD_COPY, &args![out, reached]);
        clear
    })
}

// Typed from 006a1330
/// `NavMeshPOVSearch::DrawLine` (Xbox PDB; cdecl: two points, a colour): builds a debug line
/// (`004b3890(from, colour, to, colour, 1)`) into a smart pointer (`00633c90`), runs `00a5a040`
/// and `00a59c60` (with a zero point from `0043d410(0.0, 0, 0)`) on it, attaches it to the node of
/// the smart pointer at `011d6ddc` (vtable slot +0xDC with the line and 1) and releases the
/// pointer (`0045cec0`).
pub fn draw_line(e: &mut Engine, from: Ptr, to: Ptr, colour: u32) {
    let line = e
        .call(MAKE_LINE, &args![from, colour, to, colour, 1u32])
        .u32();
    with_frame(e, 0x20, &[from.addr(), to.addr(), colour], |e, ebp| {
        let pointer = ebp - 0x10;
        let zero = ebp - 0x1c;
        e.call(POINTER_SET, &args![pointer, line]);
        e.call(THREE_WORD_CTOR, &args![zero, 0.0f32.to_bits(), 0u32, 0u32]);
        let object = e.call(FIRST_WORD, &args![pointer]).u32();
        e.call(UPDATE_PROPERTIES, &args![object]);
        let object = e.call(FIRST_WORD, &args![pointer]).u32();
        e.call(ZERO_RECORD_STEP, &args![object, zero]);
        let root = e.call(FIRST_WORD, &args![DEBUG_ROOT]).u32();
        let object = e.call(FIRST_WORD, &args![pointer]).u32();
        e.vcall(root, SLOT_ATTACH, &args![object, 1u32]);
        e.call(POINTER_RELEASE, &args![pointer]);
    });
}

// Typed from 006a1180
/// `NavMeshPOVSearch::DrawArc` (Xbox PDB; cdecl: center, radius, the arc's two 2D points and
/// flag, a colour): draws the arc around `center` as up to 0x18 chords (`006a1330`), stepping by
/// the arc step angle as `006a0c50` does. When the walk stops before 0x18 steps the last chord is
/// drawn again between the two points it already has.
pub fn draw_arc(
    e: &mut Engine,
    center: Ptr,
    radius: f32,
    first: Ptr,
    second: Ptr,
    flag: u32,
    colour: u32,
) {
    with_frame(e, 0x9c, &[], |e, ebp| {
        let center = center.addr();
        let radius = radius.to_bits();
        let segment = ebp - 0x40;
        e.call(
            SEGMENT_NEW,
            &args![Ptr::<()>::new(segment), first, second, flag],
        );
        let step = arc_step(e, flag);
        let rotation = ebp - 0x54;
        e.call(
            DIRECTION_OF,
            &args![Ptr::<()>::new(rotation), step.to_bits()],
        );
        let current = ebp - 0x2c;
        let next = ebp - 0x48;
        e.call(POINT_SET, &args![current, first]);
        e.call(ROTATE_OUT, &args![current, next, rotation]);
        let from = ebp - 0x18;
        let to = ebp - 0xc;
        arc_point(e, center, current, radius, ebp - 0x60, from);
        arc_point(e, center, next, radius, ebp - 0x6c, to);
        let mut steps = 0u32;
        while e
            .call(
                ARC_CONTAINS,
                &args![Ptr::<()>::new(segment), Ptr::<()>::new(next)],
            )
            .bool()
            && steps < ARC_STEPS
        {
            e.call(
                DRAW_LINE,
                &args![Ptr::<()>::new(from), Ptr::<()>::new(to), colour],
            );
            copy_words(e, from, to, 3);
            e.call(POINT_SET, &args![current, next]);
            let rotated = e
                .call(ROTATE_OUT, &args![current, ebp - 0x74, rotation])
                .u32();
            e.call(POINT_SET, &args![next, rotated]);
            let sum = arc_point(e, center, next, radius, ebp - 0x80, ebp - 0x8c);
            copy_words(e, to, sum, 3);
            steps = steps.wrapping_add(1);
        }
        if steps != ARC_STEPS {
            arc_point(e, center, second.addr(), radius, ebp - 0x98, ebp - 0x24);
            e.call(
                DRAW_LINE,
                &args![Ptr::<()>::new(from), Ptr::<()>::new(to), colour],
            );
        }
    });
}

// Typed from 006a1900
/// `0042f5d0(first, count * 0x40)`, its result returned.
pub fn byte_span_40(e: &mut Engine, _this: Ptr, first: u32, count: u32) -> u32 {
    e.call(BYTES, &args![first, count << 6]).u32()
}

// Typed from 006a1920
/// Reserves one more element of a `BSSimpleArray` of 0x3C-byte elements. When full (`00438b90`):
/// with no capacity, a buffer of 4 (vtable slot +4); otherwise the grown capacity (`009a3910`)
/// through `006a21c0` with the current size. Then the size grows by one; returns the new element's
/// index.
pub fn reserve_one(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    if e.call(ARRAY_FULL, &args![this]).u8() != 0 {
        if e.mem.u32(base + 0xc) == 0 {
            let capacity = 4u32;
            let buffer = e.vcall(base, SLOT_ALLOCATE, &args![capacity]).u32();
            e.mem.set_u32(base + 4, buffer);
            e.mem.set_u32(base + 0xc, capacity);
        } else {
            let capacity = e.call(GROWN_CAPACITY, &args![this]).u32();
            let count = e.mem.u32(base + 8);
            e.call(RESERVE_21C0, &args![this, capacity, count]);
            e.mem.set_u32(base + 0xc, capacity);
        }
    }
    let size = e.mem.u32(base + 8).wrapping_add(1);
    e.mem.set_u32(base + 8, size);
    e.mem.u32(base + 8).wrapping_sub(1)
}

// Typed from 006a1460
/// Whether the array holds an element `006a1b80` matches with `key` (`006a1aa0` from 0).
pub fn contains_key(e: &mut Engine, this: Ptr, key: u32) -> bool {
    e.call(FIND_INDEX, &args![this, key, 0u32, 0x006a_1b80])
        .u32()
        != 0xffff_ffff
}

// Typed from 006a1720
/// Sets the size of a `BSSimpleArray` of `BSSimpleArray<NavMeshPOV*,1024>` elements (0x10 bytes)
/// to `count`. A zero count releases it (`0049faf0(this, shrink)`). Above the capacity it
/// allocates (vtable slot +4, no capacity yet) or grows (`009f6540` with the size) and sets the
/// capacity, then constructs the new elements (`006a2000`). Below the size it destroys the rest
/// (`0049fc80`) and, with `shrink` set and the count at most a quarter of the capacity, shrinks
/// the buffer to the count (`009f6540`). Otherwise it constructs the new elements. The size
/// becomes `count`.
pub fn set_size(e: &mut Engine, this: Ptr, count: u32, shrink: u8) {
    let base = this.addr();
    if count == 0 {
        e.call(ARRAY_RELEASE_B, &args![this, u32::from(shrink)]);
        return;
    }
    if count > e.mem.u32(base + 0xc) {
        if e.mem.u32(base + 0xc) == 0 {
            let buffer = e.vcall(base, SLOT_ALLOCATE, &args![count]).u32();
            e.mem.set_u32(base + 4, buffer);
            e.mem.set_u32(base + 0xc, count);
        } else {
            let size = e.mem.u32(base + 8);
            e.call(ARRAY_RESIZE, &args![this, count, size]);
            e.mem.set_u32(base + 0xc, count);
        }
        let size = e.mem.u32(base + 8);
        let first = (size << 4).wrapping_add(e.mem.u32(base + 4));
        e.call(
            CONSTRUCT_POVS,
            &args![this, first, count.wrapping_sub(size)],
        );
        e.mem.set_u32(base + 8, count);
    } else if count < e.mem.u32(base + 8) {
        let rest = e.mem.u32(base + 8).wrapping_sub(count);
        let first = (count << 4).wrapping_add(e.mem.u32(base + 4));
        e.call(ARRAY_DESTROY, &args![this, first, rest]);
        e.mem.set_u32(base + 8, count);
        if shrink != 0 && count <= e.mem.u32(base + 0xc) >> 2 {
            e.call(ARRAY_RESIZE, &args![this, count, count]);
            e.mem.set_u32(base + 0xc, count);
        }
    } else {
        let size = e.mem.u32(base + 8);
        let first = (size << 4).wrapping_add(e.mem.u32(base + 4));
        e.call(
            CONSTRUCT_POVS,
            &args![this, first, count.wrapping_sub(size)],
        );
        e.mem.set_u32(base + 8, count);
    }
}

// Typed from 006a1630
/// Runs the search. Sets `bIsRunningInTasklet` from the object `00b00a00` returns (vtable slot
/// +0xC with `0040fc90`'s word), runs the loop (`006a1cf0`); with a found node (result true), or
/// without one when `use_best` is set (result false, `BestNodeSoFar`), builds the path from it
/// (`006b3cb0(this, node, first, second)`).
pub fn run_search(e: &mut Engine, this: Ptr, first: u32, second: u32, use_best: u8) -> bool {
    let base = this.addr();
    let manager = typed_call!(
        archives::FAMILY,
        0x00b0_0a00,
        archives::tasklets::q_instance(e)
    );
    let word = e.call(THREAD_ID, &args![]).u32();
    let tasklet = e.vcall(manager, 0xc, &args![word]).u8();
    e.mem.set_u8(base + RUNNING_IN_TASKLET, tasklet);
    let found = e.call(0x006a_1cf0, &args![this]).u32();
    let (result, node) = if found != 0 {
        (true, found)
    } else if use_best != 0 {
        (false, e.mem.u32(base + BEST_NODE_SO_FAR))
    } else {
        (false, 0)
    };
    if node != 0 {
        e.call(BUILD_PATH, &args![this, node, first, second]);
    }
    result
}

// Typed from 006a14b0
/// The constructor of `BSSimpleArray<NavMeshPOV*,1024>`: the vtable `0106b3b0`, then
/// `006b3eb0(this, 0, 0)`. Returns `this`.
pub fn array_ctor_pov(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), ARRAY_VTABLE_POV);
    e.call(INIT_VERTICES, &args![this, 0u32, 0u32]);
    this
}

// Typed from 006a1500
/// The constructor of `AStarSearch<NavMeshPOVSearchNode,NavMeshPOVSearchLink>`: the vtable
/// `0106b3c4`, the node heap (+4, `006a1f70`), node map (+0x14, `006b3de0`) and queue (+0x1FF4,
/// `006b9470`), then `BestNodeSoFar`, `pLastSearchedNode`, `pStartAStarNode` and
/// `bIsRunningInTasklet` cleared. Returns `this`.
pub fn astar_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, ASTAR_SEARCH_VTABLE);
    e.call(0x006a_1f70, &args![base + 4]);
    e.call(NODE_MAP_CTOR, &args![base + SEARCH_NODE_MAP]);
    e.call(QUEUE_CTOR, &args![base + SEARCH_QUEUE]);
    e.mem.set_u32(base + BEST_NODE_SO_FAR, 0);
    e.mem.set_u32(base + 0x204c, 0);
    e.mem.set_u32(base + 0x2050, 0);
    e.mem.set_u8(base + RUNNING_IN_TASKLET, 0);
    this
}

// Typed from 006a15b0
/// The destructor body of `AStarSearch<NavMeshPOVSearchNode,NavMeshPOVSearchLink>`: the vtable
/// `0106b3c4`, the queue (+0x1FF4) and node map (+0x14) destructors (`00483710`), then the node
/// heap's (`00982610` on +4).
pub fn astar_dtor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, ASTAR_SEARCH_VTABLE);
    e.call(EMPTY_DTOR, &args![base + SEARCH_QUEUE]);
    e.call(EMPTY_DTOR, &args![base + SEARCH_NODE_MAP]);
    e.call(NODE_HEAP_DTOR, &args![base + 4]);
}

// Typed from 006a16d0
/// The constructor of `BSSimpleArray<BSSimpleArray<NavMeshPOV*,1024>,1024>`: the vtable
/// `0106b3d4`, then `006a20a0(this, 0, 0)`. Returns `this`.
pub fn array_ctor_pov_array(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), ARRAY_VTABLE_POV_ARRAY);
    e.call(INIT_POV_ARRAYS, &args![this, 0u32, 0u32]);
    this
}

// Typed from 006a1860
/// The constructor of `BSSimpleArray<NavMeshPOVSearchNode,1024>`: the vtable `0106b3e8`, then
/// `006b3f40(this, 0, 0)`. Returns `this`.
pub fn array_ctor_node(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), ARRAY_VTABLE_NODE);
    e.call(INIT_NODES, &args![this, 0u32, 0u32]);
    this
}

// Typed from 006a18b0
/// The constructor of `BSSimpleArray<NavMeshPOVSearchLink,1024>`: the vtable `0106b3fc`, then
/// `006a2130(this, 0, 0)`. Returns `this`.
pub fn array_ctor_link(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), ARRAY_VTABLE_LINK);
    e.call(INIT_LINK_ARRAY, &args![this, 0u32, 0u32]);
    this
}

// Typed from 006a19b0
/// The constructor of `BSSimpleArray<BSSimpleArray<FastNavMeshVertHandle,1024>,1024>` with a size:
/// the vtable `0106b410`, then `006a2310(this, count, count)`. Returns `this`.
pub fn array_ctor_vert_array(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    e.mem.set_u32(this.addr(), ARRAY_VTABLE_VERT_ARRAY);
    e.call(INIT_VERT_ARRAYS, &args![this, count, count]);
    this
}

// Typed from 006a1a00
/// The constructor of `BSSimpleArray<RemoveIndex,1024>`: the vtable `0106b424`, then
/// `006a2470(this, 0, 0)`. Returns `this`.
pub fn array_ctor_remove_index(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), ARRAY_VTABLE_REMOVE_INDEX);
    e.call(INIT_PAIRS, &args![this, 0u32, 0u32]);
    this
}

// Typed from 0069e2c0
/// A constructor (the `0069efa0` object, 0x34 bytes): -1 at +0, the three words at `011f426c` at
/// +4, 0.0 at +0x10, `006815c0` on +0x14 and +0x20, 1.0 at +0x2C, and at +0x30 a new
/// `BSSimpleArray<NavMeshPOV*,1024>` (`operator new(0x10)`, `006a14b0`; null when the allocation
/// fails). Returns `this`.
pub fn pov_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, 0xffff_ffff);
    copy_words(e, base + 4, ORIGIN, 3);
    e.mem.set_u32(base + 0x10, 0.0f32.to_bits());
    e.call(SAME_WORD, &args![base + 0x14]);
    e.call(SAME_WORD, &args![base + 0x20]);
    e.mem.set_u32(base + 0x2c, 1.0f32.to_bits());
    let block = e.call(OPERATOR_NEW, &args![0x10u32]).u32();
    let array = if block != 0 {
        e.call(ARRAY_CTOR_POV, &args![Ptr::<()>::new(block)]).u32()
    } else {
        0
    };
    e.mem.set_u32(base + 0x30, array);
    this
}

// Typed from 0069efa0
/// The scalar deleting destructor of the `0069e2c0` object: `0069efd0`, then `operator delete`
/// when bit 0 of `flags` is set. Returns `this`.
pub fn pov_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0069_efd0, &args![this]);
    delete_if(e, this, flags)
}

// Typed from 0069e200
/// The destructor body of `NavMeshPOVSearch`: the vtable `0106b39c`, `Links` (+0x20E8, `006a18e0`),
/// `Nodes` (+0x20D8, `006a1890`), the goal and start `PathingLocation`s (+0x20B0, +0x2088,
/// `004ff7e0`), `POVs` (+0x2068, `006a1700`), `allPOVs` (+0x2058, `006a14e0`), then the
/// `AStarSearch` base (`006a15b0`).
pub fn dtor_body(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, POV_SEARCH_VTABLE);
    e.call(0x006a_18e0, &args![base + LINKS]);
    e.call(0x006a_1890, &args![base + NODES]);
    e.call(LOCATION_DTOR, &args![base + 0x20b0]);
    e.call(LOCATION_DTOR, &args![base + 0x2088]);
    e.call(0x006a_1700, &args![base + POVS]);
    e.call(0x006a_14e0, &args![base + ALL_POVS]);
    e.call(ASTAR_DTOR, &args![this]);
}

// Typed from 0069e1d0
/// `NavMeshPOVSearch::scalar deleting destructor` (Xbox PDB): `0069e200`, then `operator delete`
/// when bit 0 of `flags` is set. Returns `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(DTOR_BODY, &args![this]);
    delete_if(e, this, flags)
}

/// The edge-reference word getters of `0069e3b0`: the low 14 bits (`0069ef40`) and the top two
/// bits (`0069ef60`) of a 16-bit word.
const LOW_14: u32 = 0x0069_ef40;
const TOP_2: u32 = 0x0069_ef60;
/// `0069a830`, `0069a940`: fill the vertex list with a triangle's vertices of two kinds.
const CORNER_VERTICES: u32 = 0x0069_a830;
const EDGE_VERTICES: u32 = 0x0069_a940;

/// The first loop of `0069e3b0` over one triangle: the vertices `fill` lists (`0069a830` or
/// `0069a940`) go, as handles built at `handle`, into list `index` of `target` unless list `index`
/// of `first` (or, with `second`, of that too) has them already.
fn collect_vertices(
    e: &mut Engine,
    triangles: u32,
    index: u32,
    vertices: u32,
    fill: u32,
    handle: u32,
    lists: (u32, Option<u32>),
) {
    let element = e.call(RECORD_AT, &args![triangles, index]).u32();
    let triangle = u32::from(e.mem.u16(element + 4));
    let element = e.call(RECORD_AT, &args![triangles, index]).u32();
    let navmesh = e.mem.u32(element);
    let count = e.call(fill, &args![navmesh, triangle, vertices]).u32();
    let (first, second) = lists;
    let mut vertex = 0u32;
    while vertex < count {
        let slot = e.call(VERTEX_AT, &args![vertices, vertex]).u32();
        let id = u32::from(e.mem.u16(slot));
        let element = e.call(RECORD_AT, &args![triangles, index]).u32();
        let navmesh = e.mem.u32(element);
        e.call(VERTEX_HANDLE, &args![handle, navmesh, id]);
        let list = list_at(e, first, index);
        if !e
            .call(CONTAINS_KEY, &args![Ptr::<()>::new(list), handle])
            .bool()
        {
            let target = match second {
                None => first,
                Some(second) => {
                    let list = list_at(e, second, index);
                    if e.call(CONTAINS_KEY, &args![Ptr::<()>::new(list), handle])
                        .bool()
                    {
                        vertex = vertex.wrapping_add(1);
                        continue;
                    }
                    second
                }
            };
            let list = list_at(e, target, index);
            e.call(HANDLE_APPEND, &args![list, handle]);
        }
        vertex = vertex.wrapping_add(1);
    }
}

/// The duplicate test of `0069e3b0` for POV `l` of list `i` against POV `k` of list `j`: closer
/// than the squared distance at `EBP-0x40` (strictly, ordered), the pair `(i, l)` (`004b0680`) is
/// added to the removals (`006a1a50`) unless they hold it (`006a1aa0` with `006a1b00`).
fn mark_duplicate(
    e: &mut Engine,
    ebp: u32,
    povs: u32,
    at: (u32, u32, u32, u32),
    temps: (u32, u32, u32),
) {
    let (i, l, j, k) = at;
    let (difference, first_key, second_key) = temps;
    let other = pov_at(e, povs, j, k);
    let mine = pov_at(e, povs, i, l);
    let delta = e
        .call(POINT3_MINUS, &args![mine + 4, difference, other + 4])
        .u32();
    let distance = e.call(LENGTH_SQUARED, &args![delta]).f64();
    let limit = f64::from(f32::from_bits(e.mem.u32(ebp - 0x40)));
    if limit > distance {
        let removals = ebp - 0x1c;
        let key = e.call(PAIR, &args![first_key, i, l]).u32();
        if e.call(
            FIND_INDEX,
            &args![Ptr::<()>::new(removals), key, 0u32, 0x006a_1b00],
        )
        .u32()
            == 0xffff_ffff
        {
            let key = e.call(PAIR, &args![second_key, i, l]).u32();
            e.call(
                APPEND_PAIR,
                &args![Ptr::<()>::new(removals), Ptr::<()>::new(key)],
            );
        }
    }
}

// Typed from 0069e3b0
/// `NavMeshPOVSearch::BuildPOVListForTriangles` (Xbox PDB): sizes `POVs` to one list per triangle
/// and one more (`006a1720`), collects each triangle's corner vertices (`0069a830`) and edge
/// vertices (`0069a940`, those not corners) per list, then makes the POVs (`0069e2c0`): for a
/// corner with two edges (`0069a9d0`) one of type 0 (type 1 when either edge's flag `0068f1d0` is
/// set) with the request's radius and both edges' directions (flat: z 0); for an edge vertex two
/// of type 2 (the request's radius, and the radius at `01017b78` with the cost factor at
/// `010162c0`), each in the other's duplicates. POVs closer than the squared distance at
/// `010181e8` to a later one are deleted (`0069efa0`) and removed (`006bf8f0`), last first.
/// Returns true.
pub fn build_pov_list_for_triangles(e: &mut Engine, this: Ptr, triangles: Ptr, povs: Ptr) -> bool {
    with_frame(e, 0x150, &[triangles.addr(), povs.addr()], |e, ebp| {
        let base = this.addr();
        let all = base + POVS;
        let triangles = triangles.addr();
        let povs = povs.addr();
        let count = array_size(e, triangles);
        e.call(
            SET_SIZE,
            &args![Ptr::<()>::new(all), count.wrapping_add(1), 1u32],
        );
        let corners = ebp - 0x50;
        let edges = ebp - 0x2c;
        let size = array_size(e, all);
        e.call(ARRAY_CTOR_VERT_ARRAY, &args![Ptr::<()>::new(corners), size])
            .u32();
        let size = array_size(e, all);
        e.call(ARRAY_CTOR_VERT_ARRAY, &args![Ptr::<()>::new(edges), size])
            .u32();
        let vertices = ebp - 0x3c;
        e.call(VERTEX_LIST_CTOR, &args![vertices]);

        let mut index = 0u32;
        while index < array_size(e, triangles) {
            collect_vertices(
                e,
                triangles,
                index,
                vertices,
                CORNER_VERTICES,
                ebp - 0x64,
                (corners, None),
            );
            collect_vertices(
                e,
                triangles,
                index,
                vertices,
                EDGE_VERTICES,
                ebp - 0x70,
                (corners, Some(edges)),
            );
            index = index.wrapping_add(1);
        }

        let mut list = 0u32;
        while list < array_size(e, corners) {
            let mut entry = 0u32;
            while entry < inner_size(e, corners, list) {
                let inner = list_at(e, corners, list);
                let handle = e.call(RECORD_AT, &args![inner, entry]).u32();
                let edge_refs = ebp - 0x9c;
                let navmesh = e.mem.u32(handle);
                let vertex = u32::from(e.mem.u16(handle + 4));
                if e.call(CORNER_EDGES, &args![navmesh, vertex, edge_refs])
                    .u8()
                    == 0
                {
                    entry = entry.wrapping_add(1);
                    continue;
                }
                let pov = new_pov(e);
                e.mem.set_u32(ebp - 0x98, pov);
                e.mem.set_u32(pov, 0);
                let navmesh = e.mem.u32(handle);
                let vertex = u32::from(e.mem.u16(handle + 4));
                let position = e.call(VERTEX_POSITION, &args![navmesh, vertex]).u32();
                copy_words(e, pov + 4, position, 3);
                let radius = request_radius(e, base);
                e.mem.set_u32(pov + 0x10, radius);
                let vertex = e.mem.u16(handle + 4);
                e.mem.set_u16(pov + 0x34, vertex);
                let first_triangle = e.call(LOW_14, &args![edge_refs]).u32() & 0xffff;
                let navmesh = e.mem.u32(handle);
                let first = e.call(TRIANGLE, &args![navmesh, first_triangle]).u32();
                e.mem.set_u32(ebp - 0x80, first);
                let second_triangle = e.call(LOW_14, &args![edge_refs + 2]).u32() & 0xffff;
                let navmesh = e.mem.u32(handle);
                let second = e.call(TRIANGLE, &args![navmesh, second_triangle]).u32();
                e.mem.set_u32(ebp - 0x7c, second);
                let first_edge = e.call(TOP_2, &args![edge_refs]).u32();
                let flagged = e
                    .call(EDGE_FLAG, &args![e.mem.u32(ebp - 0x80), first_edge])
                    .u8()
                    != 0
                    || {
                        let second_edge = e.call(TOP_2, &args![edge_refs + 2]).u32();
                        e.call(EDGE_FLAG, &args![e.mem.u32(ebp - 0x7c), second_edge])
                            .u8()
                            != 0
                    };
                if flagged {
                    e.mem.set_u32(pov, 1);
                }
                for (refs, out) in [(edge_refs, ebp - 0x8c), (edge_refs + 2, ebp - 0x94)] {
                    let edge = e.call(TOP_2, &args![refs]).u32();
                    let triangle = e.call(LOW_14, &args![refs]).u32() & 0xffff;
                    let navmesh = e.mem.u32(handle);
                    e.call(GET_EDGE_VERTICES, &args![navmesh, out, triangle, edge]);
                }
                for (out, temp, field) in [
                    (ebp - 0x8c, ebp - 0xdc, 0x14u32),
                    (ebp - 0x94, ebp - 0xe8, 0x20),
                ] {
                    let start = e.mem.u32(out);
                    let end = e.mem.u32(out + 4);
                    let direction = e.call(POINT3_MINUS, &args![end, temp, start]).u32();
                    copy_words(e, pov + field, direction, 3);
                }
                e.mem.set_u32(pov + 0x1c, 0.0f32.to_bits());
                e.mem.set_u32(pov + 0x28, 0.0f32.to_bits());
                let target = list_at(e, povs, list);
                e.call(ARRAY_PUSH, &args![target, ebp - 0x98]);
                entry = entry.wrapping_add(1);
            }
            list = list.wrapping_add(1);
        }

        let mut list = 0u32;
        while list < array_size(e, edges) {
            let mut entry = 0u32;
            while entry < inner_size(e, edges, list) {
                let inner = list_at(e, edges, list);
                let handle = e.call(RECORD_AT, &args![inner, entry]).u32();
                let near = new_pov(e);
                e.mem.set_u32(ebp - 0xb0, near);
                e.mem.set_u32(near, 2);
                let navmesh = e.mem.u32(handle);
                let vertex = u32::from(e.mem.u16(handle + 4));
                let position = e.call(VERTEX_POSITION, &args![navmesh, vertex]).u32();
                copy_words(e, near + 4, position, 3);
                let radius = request_radius(e, base);
                e.mem.set_u32(near + 0x10, radius);
                let vertex = e.mem.u16(handle + 4);
                e.mem.set_u16(near + 0x34, vertex);
                let target = list_at(e, povs, list);
                e.call(ARRAY_PUSH, &args![target, ebp - 0xb0]);

                let far = new_pov(e);
                e.mem.set_u32(ebp - 0xac, far);
                e.mem.set_u32(far, 2);
                let navmesh = e.mem.u32(handle);
                let vertex = u32::from(e.mem.u16(handle + 4));
                let position = e.call(VERTEX_POSITION, &args![navmesh, vertex]).u32();
                copy_words(e, far + 4, position, 3);
                let radius = e.global::<u32>(EDGE_POV_RADIUS);
                e.mem.set_u32(far + 0x10, radius);
                let vertex = e.mem.u16(handle + 4);
                e.mem.set_u16(far + 0x34, vertex);
                let factor = e.global::<u32>(BLOCKED_COST_TYPE_5);
                e.mem.set_u32(far + 0x2c, factor);
                let target = list_at(e, povs, list);
                e.call(ARRAY_PUSH, &args![target, ebp - 0xac]);
                let near_duplicates = e.mem.u32(e.mem.u32(ebp - 0xb0) + 0x30);
                e.call(ARRAY_PUSH, &args![near_duplicates, ebp - 0xac]);
                let far_duplicates = e.mem.u32(e.mem.u32(ebp - 0xac) + 0x30);
                e.call(ARRAY_PUSH, &args![far_duplicates, ebp - 0xb0]);
                entry = entry.wrapping_add(1);
            }
            list = list.wrapping_add(1);
        }

        let removals = ebp - 0x1c;
        e.call(ARRAY_CTOR_REMOVE_INDEX, &args![Ptr::<()>::new(removals)]);
        let limit = e.global::<u32>(DUPLICATE_DISTANCE_SQUARED);
        e.mem.set_u32(ebp - 0x40, limit);
        let mut i = 0u32;
        while i < array_size(e, povs) {
            let mut l = 0u32;
            while l < inner_size(e, povs, i) {
                let mut j = i;
                while j < array_size(e, povs) {
                    if j == i {
                        let mut k = l.wrapping_add(1);
                        while k < inner_size(e, povs, j) {
                            mark_duplicate(
                                e,
                                ebp,
                                povs,
                                (i, l, j, k),
                                (ebp - 0x104, ebp - 0x10c, ebp - 0x114),
                            );
                            k = k.wrapping_add(1);
                        }
                    } else {
                        let mut k = 0u32;
                        while k < inner_size(e, povs, j) {
                            mark_duplicate(
                                e,
                                ebp,
                                povs,
                                (i, l, j, k),
                                (ebp - 0x120, ebp - 0x128, ebp - 0x130),
                            );
                            k = k.wrapping_add(1);
                        }
                    }
                    j = j.wrapping_add(1);
                }
                l = l.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }

        let mut index = array_size(e, removals).wrapping_sub(1) as i32;
        while index >= 0 {
            let record = e.call(RECORD_AT, &args![removals, index as u32]).u32();
            let position = e.mem.u32(record + 4);
            let record = e.call(RECORD_AT, &args![removals, index as u32]).u32();
            let list = e.mem.u32(record);
            let pov = pov_at(e, all, list, position);
            if pov != 0 {
                e.call(POV_SDD, &args![Ptr::<()>::new(pov), 1u32]);
            }
            let record = e.call(RECORD_AT, &args![removals, index as u32]).u32();
            let position = e.mem.u32(record + 4);
            let record = e.call(RECORD_AT, &args![removals, index as u32]).u32();
            let list = e.mem.u32(record);
            let inner = list_at(e, all, list);
            e.call(ARRAY_REMOVE, &args![inner, position, 1u32]);
            index = index.wrapping_sub(1);
        }

        e.call(0x006a_1a30, &args![removals]);
        e.call(VERTEX_LIST_DTOR, &args![vertices]);
        e.call(0x006a_19e0, &args![edges]);
        e.call(0x006a_19e0, &args![corners]);
        true
    })
}

/// `a / b` of two doubles at the running thread's precision `R`, unstored.
#[inline(always)]
fn div_unstored<R: Real>(a: f64, b: f64) -> R {
    R::narrow(a) / R::narrow(b)
}

/// The debug drawing of one POV in `0069f010`: a sphere of the POV's radius
/// (`BSTestObjects::CreateSphere`, 10 by 10, coloured by the list index) at its center, with a
/// new property (`004391c0`) attached, no lighting, prepared and updated, attached to the debug
/// root.
fn draw_pov(e: &mut Engine, ebp: u32, lists: u32, list: u32, index: u32) {
    let alpha = e.global::<u32>(SPHERE_ALPHA);
    let count = array_size(e, lists);
    let fraction = if float_precision() {
        float(div_unstored::<f32>(f64::from(list), f64::from(count))).to_bits()
    } else {
        float(div_unstored::<f64>(f64::from(list), f64::from(count))).to_bits()
    };
    let count = array_size(e, lists);
    let rest = if float_precision() {
        float(f32::ONE - div_unstored::<f32>(f64::from(list), f64::from(count))).to_bits()
    } else {
        float(f64::ONE - div_unstored::<f64>(f64::from(list), f64::from(count))).to_bits()
    };
    let colour = ebp - 0x34;
    e.call(
        COLOUR,
        &args![colour, 0.0f32.to_bits(), rest, fraction, alpha],
    );
    let pov = pov_at(e, lists, list, index);
    let radius = e.mem.u32(pov + 0x10);
    let sphere = e
        .call(CREATE_SPHERE, &args![radius, 10u32, 10u32, colour])
        .u32();
    let pointer = ebp - 0x48;
    e.call(POINTER_SET, &args![pointer, sphere]);
    let pov = pov_at(e, lists, list, index);
    let object = e.call(FIRST_WORD, &args![pointer]).u32();
    e.call(SET_TRANSLATE, &args![object, pov + 4]);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x1cu32)
    );
    let property = if block != 0 {
        e.call(PROPERTY_CTOR, &args![block]).u32()
    } else {
        0
    };
    e.mem.set_u32(ebp - 0x38, property);
    e.call(PROPERTY_SET, &args![property, 1u32]);
    let object = e.call(FIRST_WORD, &args![pointer]).u32();
    e.call(ATTACH_PROPERTY, &args![object, property]);
    let object = e.call(FIRST_WORD, &args![pointer]).u32();
    e.call(NO_LIGHTING, &args![object]);
    let object = e.call(FIRST_WORD, &args![pointer]).u32();
    e.call(PREPARE_OBJECT, &args![object, 0u32, 0u32]);
    let object = e.call(FIRST_WORD, &args![pointer]).u32();
    e.call(UPDATE_PROPERTIES, &args![object]);
    let zero = ebp - 0x44;
    e.call(THREE_WORD_CTOR, &args![zero, 0.0f32.to_bits(), 0u32, 0u32]);
    let object = e.call(FIRST_WORD, &args![pointer]).u32();
    e.call(ZERO_RECORD_STEP, &args![object, zero]);
    let root = e.call(FIRST_WORD, &args![DEBUG_ROOT]).u32();
    let object = e.call(FIRST_WORD, &args![pointer]).u32();
    e.vcall(root, SLOT_ATTACH, &args![object, 1u32]);
    e.call(POINTER_RELEASE, &args![pointer]);
}

/// The start and goal POVs of `0069f010`: a new POV of type `kind` at the location's position
/// (`005c3420` into `temp`), radius 0, vertex 0xFFFF, stored at `this + field` and appended
/// (`007cb2e0`) to the first list (`006a1420`) or, with `next_to_last`, to the next to last.
fn place_end_pov(
    e: &mut Engine,
    base: u32,
    field: u32,
    kind: u32,
    location: u32,
    temp: u32,
    next_to_last: bool,
) {
    let pov = new_pov(e);
    e.mem.set_u32(base + field, pov);
    let pov = e.mem.u32(base + field);
    e.mem.set_u32(pov, kind);
    let position = e.call(LOCATION_POSITION, &args![location, temp]).u32();
    let pov = e.mem.u32(base + field);
    copy_words(e, pov + 4, position, 3);
    let pov = e.mem.u32(base + field);
    e.mem.set_u32(pov + 0x10, 0.0f32.to_bits());
    let pov = e.mem.u32(base + field);
    e.mem.set_u16(pov + 0x34, 0xffff);
    let lists = base + POVS;
    let list = if next_to_last {
        let count = array_size(e, lists);
        list_at(e, lists, count.wrapping_sub(2))
    } else {
        e.call(FIRST_LIST, &args![lists]).u32()
    };
    e.call(ARRAY_PUSH, &args![list, base + field]);
}

// Typed from 0069f010
/// Runs the POV search. Keeps `pRequest` and `pSolution`; builds the POV lists (`0069e3b0`; with
/// debug drawing on, a new debug root node first and a sphere per POV); sets the start and goal
/// locations (`006dcce0`) and resolves the start (`006dd6f0`): an unresolved start (`006dd6a0`)
/// gives false. Adds the start POV (type 3, first list) and the goal POV (type 4, the next to last
/// list), puts the start node in (`006b32f0`, heuristic the distance between the locations times
/// the double at `0101de30`), searches (`006a1630` with `Nodes`, `Links`, 1), appends both ends of
/// every link to the solution (`0069f920` with `PathingLocation`s made by `006dcf20`), hands the
/// debug root back when drawing, deletes every POV of `allPOVs` (`0069efa0`) and returns the
/// search's result.
pub fn run_pov_search(
    e: &mut Engine,
    this: Ptr,
    start: Ptr,
    goal: Ptr,
    triangles: Ptr,
    request: u32,
    solution: u32,
) -> bool {
    let words = [
        start.addr(),
        goal.addr(),
        triangles.addr(),
        request,
        solution,
    ];
    with_frame(e, 0x168, &words, |e, ebp| {
        let base = this.addr();
        e.mem.set_u32(base + REQUEST, request);
        e.mem.set_u32(base + SOLUTION, solution);
        if debug_draw(e) {
            if e.call(ROOT_TEST, &args![DEBUG_ROOT, 0u32]).u8() != 0 {
                let manager = e.call(PATH_MANAGER_INSTANCE, &args![]).u32();
                e.call(PATH_MANAGER_DEBUG, &args![manager, DEBUG_ROOT, 0u32]);
            }
            let block = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, 0xacu32)
            );
            let node = if block != 0 {
                e.call(NODE_CTOR, &args![block, 0u32]).u32()
            } else {
                0
            };
            e.call(ROOT_SET, &args![DEBUG_ROOT, node]);
        }
        let lists = base + POVS;
        e.call(
            BUILD_POV_LIST,
            &args![this, triangles, Ptr::<()>::new(lists)],
        )
        .bool();
        if debug_draw(e) {
            let mut list = 0u32;
            while list < array_size(e, lists) {
                let mut index = 0u32;
                while index < inner_size(e, lists, list) {
                    draw_pov(e, ebp, lists, list, index);
                    index = index.wrapping_add(1);
                }
                list = list.wrapping_add(1);
            }
        }
        e.call(LOCATION_ASSIGN, &args![base + 0x2088, start]);
        e.call(LOCATION_ASSIGN, &args![base + 0x20b0, goal]);
        e.call(RESOLVE_INFO, &args![base + 0x2088, 0u32]);
        if e.call(LOCATION_RESOLVED, &args![base + 0x2088]).u8() == 0 {
            return false;
        }
        place_end_pov(e, base, START_POV, 3, start.addr(), ebp - 0xd0, false);
        place_end_pov(e, base, GOAL_POV, 4, goal.addr(), ebp - 0xe4, true);

        let start_data = ebp - 0x18;
        let start_pov = e.mem.u32(base + START_POV);
        e.mem.set_u32(start_data, start_pov);
        e.mem.set_u32(start_data + 4, 0);
        e.mem.set_u32(start_data + 8, 0);
        let from = e
            .call(LOCATION_POSITION, &args![base + 0x2088, ebp - 0xfc])
            .u32();
        let to = e
            .call(LOCATION_POSITION, &args![base + 0x20b0, ebp - 0xf0])
            .u32();
        let difference = e.call(POINT3_MINUS, &args![to, ebp - 0x108, from]).u32();
        let distance = e.call(LENGTH, &args![difference]).f64();
        let scale = double_global(e, GOAL_DISTANCE_SCALE);
        let heuristic = if float_precision() {
            mul_double_store::<f32>(distance, scale)
        } else {
            mul_double_store::<f64>(distance, scale)
        };
        let start_pov = e.mem.u32(base + START_POV);
        let key = e.call(0x0069_f900, &args![this, start_pov, 0u32]).u32();
        e.call(
            START_NODE,
            &args![this, key, start_data, heuristic.to_bits()],
        );
        let found = e
            .call(RUN_SEARCH, &args![this, base + NODES, base + LINKS, 1u32])
            .bool();
        e.mem.set_u8(ebp - 0x19, u8::from(found));

        let links = base + LINKS;
        let mut index = 0u32;
        while index < array_size(e, links) {
            for (navmesh_field, position_field, location) in
                [(0x10u32, 0x1cu32, ebp - 0x74), (0x28, 0x34, ebp - 0x9c)]
            {
                let link = e.call(LINK_AT, &args![links, index]).u32();
                let navmesh = e.mem.u32(link + navmesh_field);
                let info = e.call(NAVMESH_INFO, &args![navmesh]).u32();
                let link = e.call(LINK_AT, &args![links, index]).u32();
                e.call(LOCATION_CTOR, &args![location, link + position_field, info]);
                e.call(0x0069_f920, &args![solution, location, ORIGIN])
                    .u32();
            }
            e.call(LOCATION_DTOR, &args![ebp - 0x9c]);
            e.call(LOCATION_DTOR, &args![ebp - 0x74]);
            index = index.wrapping_add(1);
        }
        if debug_draw(e) {
            let root = e.call(FIRST_WORD, &args![DEBUG_ROOT]).u32();
            e.call(UPDATE_PROPERTIES, &args![root]);
            let zero = ebp - 0xa8;
            e.call(THREE_WORD_CTOR, &args![zero, 0.0f32.to_bits(), 0u32, 0u32]);
            let root = e.call(FIRST_WORD, &args![DEBUG_ROOT]).u32();
            e.call(ZERO_RECORD_STEP, &args![root, zero]);
            let manager = e.call(PATH_MANAGER_INSTANCE, &args![]).u32();
            e.call(PATH_MANAGER_DEBUG, &args![manager, DEBUG_ROOT, 1u32]);
        }
        let all = base + ALL_POVS;
        let mut index = 0u32;
        while index < array_size(e, all) {
            let slot = e.call(ARRAY_ELEMENT, &args![all, index]).u32();
            let pov = e.mem.u32(slot);
            if pov != 0 {
                e.call(POV_SDD, &args![Ptr::<()>::new(pov), 1u32]);
            }
            index = index.wrapping_add(1);
        }
        e.mem.u8(ebp - 0x19) != 0
    })
}

/// The two-element array constructor `006a0870` runs on the tangent list.
const ARC_CTOR2: u32 = 0x006a_0870;
/// The segment copy constructor `006a0620`.
const SEGMENT_COPY: u32 = 0x006a_0620;

/// An ST0 result plus a float in memory, stored to a float, at the running thread's precision.
#[inline(always)]
fn add_st0_f32<R: Real>(a: f64, b: f32) -> f32 {
    float(R::narrow(a) + real::<R>(b))
}

/// The values `connect_tangent` shares across a POV's tangents in `0069f9d0`.
struct Connection {
    ebp: u32,
    node: u32,
    data: u32,
    link: u32,
    other: u32,
    list: u32,
    connections: u32,
}

/// The five words of the 0x14-byte segment at `segment`, copied as `006a0620` copies it into the
/// outgoing arguments.
fn segment_words(e: &mut Engine, segment: u32) -> [u32; 5] {
    e.with_stack(0x14, |e, copy| {
        e.call(SEGMENT_COPY, &args![copy, Ptr::<()>::new(segment)]);
        let mut words = [0u32; 5];
        for (i, word) in words.iter_mut().enumerate() {
            *word = e
                .mem
                .u32(copy.addr() + 4 * u32::try_from(i).expect("index"));
        }
        words
    })
}

/// The arc drawn for the wedge segment at `EBP-0x130` around circle A.
fn draw_wedge_arc(e: &mut Engine, ebp: u32, colour: u32) {
    let radius = f32::from_bits(e.mem.u32(ebp - 0x38));
    let flag = e.mem.u32(ebp - 0x120);
    e.call(
        DRAW_ARC,
        &args![
            Ptr::<()>::new(ebp - 0x44),
            radius.to_bits(),
            Ptr::<()>::new(ebp - 0x130),
            Ptr::<()>::new(ebp - 0x128),
            flag,
            colour,
        ],
    );
}

/// The absolute height (`00408840` on the float at +8) of `point - other` (`00439ef0` into
/// `temp`): whether it is below the limit at `0104ed58` or unordered (the exe's `TEST AH,1`).
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the exe: an unordered comparison takes its branch.
fn height_ok(e: &mut Engine, point: u32, temp: u32, other: u32) -> bool {
    let difference = e.call(POINT3_MINUS, &args![point, temp, other]).u32();
    let height = f32::from_bits(e.mem.u32(difference + 8));
    let height = e.call(ABS, &args![height.to_bits()]).f64();
    let limit = double_global(e, HEIGHT_LIMIT);
    !(height >= limit)
}

/// One tangent `k` of `0069f9d0` between the node's POV circle (A at `EBP-0x44`) and `other`'s
/// (B at `EBP-0x88`); false when the whole function returns false.
fn connect_tangent(e: &mut Engine, this: Ptr, c: &Connection, k: u32) -> bool {
    let base = this.addr();
    let ebp = c.ebp;
    let node = Ptr::<()>::new(c.node);
    let entry = (ebp - 0x74).wrapping_add(k.wrapping_mul(0x14));
    let first = entry + 4;
    let second = entry + 0xc;
    if e.call(NODE_WORD_54, &args![node]).u32() != 0 {
        let side = ebp - 0x138;
        e.call(SAME_WORD, &args![side]);
        e.call(POINT_SET, &args![side, c.link + 8]);
        let step = float_global(e, WEDGE_STEP);
        if e.mem.u32(c.data + 4) == 0 {
            let rotation = e
                .call(
                    DIRECTION_OF,
                    &args![Ptr::<()>::new(ebp - 0x178), step.to_bits()],
                )
                .u32();
            e.call(
                ROTATE,
                &args![Ptr::<()>::new(side), Ptr::<()>::new(rotation)],
            );
        } else {
            let rotation = e
                .call(
                    DIRECTION_OF,
                    &args![Ptr::<()>::new(ebp - 0x180), step.to_bits()],
                )
                .u32();
            e.call(
                ROTATE_BACK,
                &args![Ptr::<()>::new(side), Ptr::<()>::new(rotation)],
            );
        }
        let wedge = ebp - 0x14c;
        let direction = e.mem.u32(c.data + 4);
        e.call(
            SEGMENT_NEW,
            &args![
                Ptr::<()>::new(wedge),
                Ptr::<()>::new(side),
                Ptr::<()>::new(c.link + 8),
                direction
            ],
        );
        if e.call(
            ARC_CONTAINS,
            &args![Ptr::<()>::new(wedge), Ptr::<()>::new(first)],
        )
        .bool()
        {
            return true;
        }
    }
    copy_words(e, ebp - 0xec, ORIGIN, 3);
    copy_words(e, ebp - 0xa0, ORIGIN, 3);
    let radius_a = e.mem.u32(ebp - 0x38);
    let on_a = e
        .call(SCALED_POINT, &args![first, ebp - 0x1b0, radius_a])
        .u32();
    let radius_b = e.mem.u32(ebp - 0x7c);
    let on_b = e
        .call(SCALED_POINT, &args![second, ebp - 0x18c, radius_b])
        .u32();
    let touch_b = e
        .call(POINT3_PLUS, &args![ebp - 0x88, ebp - 0x198, on_b])
        .u32();
    let from_a = e
        .call(POINT3_MINUS, &args![touch_b, ebp - 0x1a4, ebp - 0x44])
        .u32();
    let tangent = ebp - 0x11c;
    e.call(POINT3_MINUS, &args![from_a, tangent, on_a]);
    let other = c.other;
    let pov = e.mem.u32(c.data);
    if e.mem.u32(pov) != 3 && e.mem.u32(other) == 0 {
        e.mem.set_u32(ebp - 0x168, 1.0f32.to_bits());
        e.mem.set_u32(ebp - 0x2c, 0.0f32.to_bits());
        copy_words(e, ebp - 0x164, other + 0x14, 3);
        e.mem.set_u32(ebp - 0x15c, 0.0f32.to_bits());
        copy_words(e, ebp - 0x158, other + 0x20, 3);
        e.mem.set_u32(ebp - 0x150, 0.0f32.to_bits());
        let cross = e
            .call(CROSS, &args![ebp - 0x164, ebp - 0x1bc, tangent])
            .u32();
        copy_words(e, ebp - 0xec, cross, 3);
        let cross = e
            .call(CROSS, &args![ebp - 0x158, ebp - 0x1c8, tangent])
            .u32();
        copy_words(e, ebp - 0xa0, cross, 3);
        let one = f64::from(f32::from_bits(e.mem.u32(ebp - 0x168)));
        if one < f64::from(f32::from_bits(e.mem.u32(ebp - 0xe4)))
            && one < f64::from(f32::from_bits(e.mem.u32(ebp - 0x98)))
        {
            return true;
        }
    }
    let pov = e.mem.u32(c.data);
    if e.mem.u32(pov) != 3 && e.mem.u32(other) == 0 {
        let height = if e.mem.u32(entry) == 0 {
            f64::from(f32::from_bits(e.mem.u32(ebp - 0x98)))
        } else {
            f64::from(f32::from_bits(e.mem.u32(ebp - 0xe4)))
        };
        let limit = double_global(e, CROSS_LIMIT);
        if height < limit {
            return true;
        }
    }
    let segment = ebp - 0x130;
    let direction = e.mem.u32(c.data + 4);
    e.call(
        SEGMENT_NEW,
        &args![
            Ptr::<()>::new(segment),
            Ptr::<()>::new(c.link + 8),
            Ptr::<()>::new(first),
            direction
        ],
    );
    let from = ebp - 0x110;
    e.call(RECORD_CTOR, &args![Ptr::<()>::new(from)]);
    if e.call(NODE_WORD_54, &args![node]).u32() == 0 {
        let holder = ebp - 0x170;
        e.call(HOLDER_CTOR, &args![holder]);
        let found = e
            .call(
                GET_NAVMESH_AND_TRIANGLE,
                &args![base + 0x2088, holder, ebp - 0x16c],
            )
            .u8();
        if found == 0 {
            e.call(HOLDER_DTOR, &args![holder]);
            return false;
        }
        let navmesh = e.call(FIRST_WORD, &args![holder]).u32();
        e.mem.set_u32(from, navmesh);
        let triangle = e.mem.u16(ebp - 0x16c);
        e.mem.set_u16(from + 4, triangle);
        e.mem.set_u32(from + 8, 0xffff_ffff);
        let position = e
            .call(LOCATION_POSITION, &args![base + 0x2088, ebp - 0x1d8])
            .u32();
        copy_words(e, from + 0xc, position, 3);
        e.call(HOLDER_DTOR, &args![holder]);
    } else {
        e.call(RECORD_COPY, &args![from, c.link + 0x28]);
    }
    e.mem.set_u32(ebp - 0xe0, 1.0f32.to_bits());
    let reached = ebp - 0xdc;
    e.call(RECORD_CTOR, &args![Ptr::<()>::new(reached)]);
    let blocked = double_global(e, BLOCKED);
    if e.call(NODE_WORD_54, &args![node]).u32() == 0 {
        e.call(RECORD_COPY, &args![reached, from]);
    } else {
        let words = segment_words(e, segment);
        let clear = e
            .call(
                CHECK_ARC2,
                &args![
                    this,
                    Ptr::<()>::new(from),
                    Ptr::<()>::new(ebp - 0x44),
                    words[0],
                    words[1],
                    words[2],
                    words[3],
                    words[4],
                    Ptr::<()>::new(reached),
                ],
            )
            .bool();
        if !clear {
            if debug_draw(e) {
                draw_wedge_arc(e, ebp, COLOUR_BLOCKED);
            }
            return true;
        }
        if !height_ok(e, reached + 0xc, ebp - 0x1e8, ebp - 0x44) {
            return true;
        }
        let words = segment_words(e, segment);
        let pov = e.mem.u32(c.data);
        let cost = e
            .call(
                ARC_COST,
                &args![this, pov, words[0], words[1], words[2], words[3], words[4], other,],
            )
            .f64();
        e.mem.set_u32(ebp - 0xe0, to_float(cost).to_bits());
        if f64::from(f32::from_bits(e.mem.u32(ebp - 0xe0))) == blocked {
            if debug_draw(e) {
                draw_wedge_arc(e, ebp, COLOUR_COVERED);
            }
            return true;
        }
    }
    let target = ebp - 0xc4;
    e.call(RECORD_CTOR, &args![Ptr::<()>::new(target)]);
    let radius_b = e.mem.u32(ebp - 0x7c);
    let on_b = e
        .call(SCALED_POINT, &args![second, ebp - 0x1f8, radius_b])
        .u32();
    let touch_b = ebp - 0xf8;
    e.call(POINT3_PLUS, &args![ebp - 0x88, touch_b, on_b]);
    let clear = e
        .call(
            CHECK_SEGMENT,
            &args![
                this,
                Ptr::<()>::new(reached),
                Ptr::<()>::new(touch_b),
                Ptr::<()>::new(target)
            ],
        )
        .bool();
    let start_point = reached + 0xc;
    let end_point = target + 0xc;
    if !clear {
        if debug_draw(e) {
            e.call(
                DRAW_LINE,
                &args![
                    Ptr::<()>::new(start_point),
                    Ptr::<()>::new(end_point),
                    COLOUR_BLOCKED
                ],
            );
        }
        return true;
    }
    if !height_ok(e, end_point, ebp - 0x204, ebp - 0x88) {
        return true;
    }
    let pov = e.mem.u32(c.data);
    let cost = e
        .call(
            SEGMENT_COST,
            &args![this, pov, start_point, end_point, other],
        )
        .f64();
    e.mem.set_u32(ebp - 0xa4, to_float(cost).to_bits());
    if f64::from(f32::from_bits(e.mem.u32(ebp - 0xa4))) == blocked {
        if debug_draw(e) {
            e.call(
                DRAW_LINE,
                &args![
                    Ptr::<()>::new(start_point),
                    Ptr::<()>::new(end_point),
                    COLOUR_COVERED
                ],
            );
        }
        return true;
    }
    if debug_draw(e) {
        if e.call(NODE_WORD_54, &args![node]).u32() != 0 {
            draw_wedge_arc(e, ebp, COLOUR_CLEAR);
        }
        e.call(
            DRAW_LINE,
            &args![
                Ptr::<()>::new(start_point),
                Ptr::<()>::new(end_point),
                COLOUR_CLEAR
            ],
        );
    }
    let so_far = e.call(NODE_COST, &args![node]).f64();
    e.mem.set_u32(ebp - 0xac, to_float(so_far).to_bits());
    if e.call(NODE_WORD_54, &args![node]).u32() != 0 {
        let pov = e.mem.u32(c.data);
        let radius = f32::from_bits(e.mem.u32(pov + 0x10));
        let arc = e
            .call(
                SEGMENT_ANGLE,
                &args![Ptr::<()>::new(segment), radius.to_bits()],
            )
            .f64();
        let factor = f32::from_bits(e.mem.u32(other + 0x2c));
        let e0 = f32::from_bits(e.mem.u32(ebp - 0xe0));
        let ea4 = f32::from_bits(e.mem.u32(ebp - 0xa4));
        let eac = f32::from_bits(e.mem.u32(ebp - 0xac));
        let total = if float_precision() {
            let sum = real::<f32>(factor) + real::<f32>(e0);
            let sum = sum + real::<f32>(ea4);
            let total = f32::from_bits(to_float(arc).to_bits()) * sum + real::<f32>(eac);
            float(total)
        } else {
            let sum = real::<f64>(factor) + real::<f64>(e0);
            let sum = sum + real::<f64>(ea4);
            let total = arc * sum + real::<f64>(eac);
            float(total)
        };
        e.mem.set_u32(ebp - 0xac, total.to_bits());
    }
    let difference = e
        .call(POINT3_MINUS, &args![end_point, ebp - 0x210, start_point])
        .u32();
    let length = e.call(LENGTH, &args![difference]).f64();
    let total = if float_precision() {
        add_st0_f32::<f32>(length, f32::from_bits(e.mem.u32(ebp - 0xac)))
    } else {
        add_st0_f32::<f64>(length, f32::from_bits(e.mem.u32(ebp - 0xac)))
    };
    e.mem.set_u32(ebp - 0xac, total.to_bits());
    let cost = e.mem.u32(ebp - 0xac);
    let direction = e.mem.u32(entry);
    let key = e.call(0x0069_f900, &args![this, other, direction]).u32();
    let result = e
        .call(NODE_FOR_KEY, &args![this, key, cost, ebp - 0xa8])
        .u32();
    match result {
        0 => {
            let new_node = e.mem.u32(ebp - 0xa8);
            let direction = e.mem.u32(entry);
            e.call(
                SET_NODE_DATA,
                &args![this, Ptr::<()>::new(new_node), other, direction, c.list],
            );
        }
        1 => {}
        _ => return true,
    }
    let new_node = e.mem.u32(ebp - 0xa8);
    e.call(RECORD_COPY, &args![new_node + 0x24, reached]);
    let new_node = e.mem.u32(ebp - 0xa8);
    e.call(RECORD_COPY, &args![new_node + 0x3c, target]);
    let new_node = e.mem.u32(ebp - 0xa8);
    e.call(POINT_SET, &args![new_node + 0x14, first]);
    let new_node = e.mem.u32(ebp - 0xa8);
    e.call(POINT_SET, &args![new_node + 0x1c, second]);
    let new_node = e.mem.u32(ebp - 0xa8);
    let cost = e.mem.u32(ebp - 0xac);
    e.call(SET_COST, &args![Ptr::<()>::new(new_node), cost]);
    e.call(ARRAY_PUSH, &args![c.connections, ebp - 0xa8]);
    true
}

/// The connections of the node's POV to `other` in `0069f9d0`; false when the whole function
/// returns false.
fn connect_pov(e: &mut Engine, this: Ptr, c: &Connection) -> bool {
    let ebp = c.ebp;
    let node = Ptr::<()>::new(c.node);
    let other = c.other;
    if other == e.mem.u32(c.data) {
        return true;
    }
    if e.call(NODE_WORD_54, &args![node]).u32() != 0 {
        let parent = e.call(NODE_WORD_54, &args![node]).u32();
        let parent_data = e.call(PLUS_EIGHT, &args![parent]).u32();
        if other == e.mem.u32(parent_data) {
            return true;
        }
    }
    let pov = e.mem.u32(c.data);
    e.call(POINT3_MINUS, &args![other + 4, ebp - 0x34, pov + 4]);
    let horizontal = e.call(LENGTH_2D, &args![ebp - 0x34]).f64();
    e.mem.set_u32(ebp - 0x48, to_float(horizontal).to_bits());
    let height = f32::from_bits(e.mem.u32(ebp - 0x2c));
    let scale = double_global(e, HEIGHT_SCALE);
    let squared = if float_precision() {
        float(real::<f32>(height) * real::<f32>(height))
    } else {
        float(real::<f64>(height) * real::<f64>(height))
    };
    e.mem.set_u32(ebp - 0x90, squared.to_bits());
    let h = f32::from_bits(e.mem.u32(ebp - 0x48));
    let over = if float_precision() {
        let limit = (real::<f32>(h) * f32::from_bits(to_float(scale).to_bits()))
            * f32::from_bits(to_float(scale).to_bits());
        real::<f32>(squared) > limit
    } else {
        let limit = (real::<f64>(h) * scale) * scale;
        real::<f64>(squared) > limit
    };
    if over {
        return true;
    }
    let pov = e.mem.u32(c.data);
    let radius = f32::from_bits(e.mem.u32(pov + 0x10));
    e.call(
        SPHERE_NEW,
        &args![
            Ptr::<()>::new(ebp - 0x44),
            Ptr::<()>::new(pov + 4),
            radius.to_bits()
        ],
    );
    let radius = f32::from_bits(e.mem.u32(other + 0x10));
    e.call(
        SPHERE_NEW,
        &args![
            Ptr::<()>::new(ebp - 0x88),
            Ptr::<()>::new(other + 4),
            radius.to_bits()
        ],
    );
    e.call(ARC_CTOR2, &args![ebp - 0x78]);
    let direction = e.mem.u32(c.data + 4);
    let count = e
        .call(
            TANGENTS,
            &args![ebp - 0x44, ebp - 0x88, direction, ebp - 0x78],
        )
        .u32();
    e.mem.set_u32(ebp - 0x4c, count);
    if count == 0 {
        return true;
    }
    let mut k = 0i32;
    while k < e.mem.u32(ebp - 0x4c) as i32 {
        if !connect_tangent(e, this, c, k as u32) {
            return false;
        }
        k = k.wrapping_add(1);
    }
    true
}

// Typed from 0069f9d0
/// `NavMeshPOVSearch::GetNodeConnections` (Xbox PDB): for every POV of the node's list
/// (`iMasterIndex`) and the lists after it, other than the node's own POV and its parent's, whose
/// height difference squared is not above the horizontal distance times the double at `010290f0`
/// twice: the tangents between the two circles (`006bb570`), each skipped when it starts inside
/// the parent link's wedge or (for a corner POV and not the start) points into the corner's
/// edges (`004b3800` against the limits). The path along the arc (from the parent link, `006a0c50`,
/// costed by `006a0940`) and the tangent (`006a0ef0`, costed by `006a0ac0`) must be clear of the
/// navmesh, below the height limit at `0104ed58` and not blocked; the cost (`006a7f50`, the arc's
/// angle `006a07a0` times the cost factors, plus the length) goes to the node for the key
/// (`006b3420`; a new one is set up by `006a08d0`), with both records, both tangent points and the
/// cost (`0052ce20`), appended to `connections`. Without a parent the arc starts at the start
/// location (`GetNavMeshAndTriangle`; when that fails the result is false). With debug drawing
/// on, every check is drawn. Returns true.
pub fn get_node_connections(e: &mut Engine, this: Ptr, node: Ptr, connections: Ptr) -> bool {
    with_frame(e, 0x220, &[node.addr(), connections.addr()], |e, ebp| {
        let base = this.addr();
        let data = e.call(PLUS_EIGHT, &args![node]).u32();
        let link = e.call(PARENT_LINK, &args![node]).u32();
        let lists = base + POVS;
        let count = array_size(e, lists);
        let mut list = e.mem.u32(data + 8);
        while list < count {
            let inner = list_at(e, lists, list);
            let size = array_size(e, inner);
            let mut index = 0u32;
            while index < size {
                let slot = e.call(ARRAY_ELEMENT, &args![inner, index]).u32();
                let other = e.mem.u32(slot);
                let connection = Connection {
                    ebp,
                    node: node.addr(),
                    data,
                    link,
                    other,
                    list,
                    connections: connections.addr(),
                };
                if !connect_pov(e, this, &connection) {
                    return false;
                }
                index = index.wrapping_add(1);
            }
            list = list.wrapping_add(1);
        }
        true
    })
}

use engine_core::typed::leaf;
/// The vtable of `BSScrapArray<AStarNode<...>*,1024>` (`0106b438`).
const SCRAP_ARRAY_VTABLE: u32 = 0x0106_b438;
const ARRAY_RESERVE: u32 = 0x0084_5460;
const FREE_BUFFER: u32 = 0x006a_8500;
const MOVE_2480: u32 = 0x0069_2480;
const MEMMOVE: u32 = 0x00ec_7230;
const PLACEMENT_NEW: u32 = 0x006e_6da0;
const LINK_CTOR: u32 = 0x006b_1d80;
const POV_ARRAY_CTOR: u32 = 0x006a_14b0;
const ARRAY_INIT_3EB0: u32 = 0x006b_3eb0;
const ARRAY_INIT_C440: u32 = 0x006d_c440;
const SCRAP_HOLDER: u32 = 0x0040_1020;
const SCRAP_HEAP: u32 = 0x00aa_42e0;
const QUEUE_POP: u32 = 0x006b_4350;
const QUEUE_PUSH: u32 = 0x006b_3e10;
const YIELD: u32 = 0x0040_fca0;

/// The batch's own functions, called by address so the differential runs log them.
const CONSTRUCT_POV_ARRAYS: u32 = 0x006a_2000;
const CONSTRUCT_WORDS: u32 = 0x006a_23a0;
const CONSTRUCT_40S: u32 = 0x006a_2630;
const CONSTRUCT_HANDLE_ARRAYS: u32 = 0x006a_26d0;
const ELEMENT_FFFF: u32 = 0x006a_2440;
const HANDLE_ARRAY_CTOR: u32 = 0x006a_2880;
const MOVE_3C: u32 = 0x006a_2270;
const NODE_ARRAY_CTOR: u32 = 0x006a_2850;
const SCRAP_ARRAY_CTOR: u32 = 0x006a_2500;
const SCRAP_ARRAY_DTOR: u32 = 0x006a_25d0;
const UNLINK: u32 = 0x006a_1fb0;
const SIZE: u32 = 8;
const CAPACITY: u32 = 0xc;
const SLOT_REALLOCATE: u32 = 0xc;

/// The A* search's members: the queue, the best node so far, the last searched node, the
/// tasklet flag, and a node's parent and list links.
const QUEUE: u32 = 0x1ff4;
const BEST_NODE: u32 = 0x2048;
const LAST_NODE: u32 = 0x204c;
const IN_TASKLET: u32 = 0x2054;
const PARENT: u32 = 0x54;
const LINK_BACK: u32 = 0x58;
const LINK_NEXT: u32 = 0x5c;

// ---- Batch 28b ----

// Typed from 006a1fb0
/// Unlinks `node` from its list: when its back link (+0x58) is set, the word at that address gets
/// the node's next (+0x5C); when the next is set, that node's back link gets this node's back;
/// then both are cleared. `this` unread.
pub fn unlink(e: &mut Engine, _this: Ptr, node: Ptr) {
    let base = node.addr();
    let back = e.mem.u32(base + LINK_BACK);
    if back != 0 {
        let next = e.mem.u32(base + LINK_NEXT);
        e.mem.set_u32(back, next);
    }
    let next = e.mem.u32(base + LINK_NEXT);
    if next != 0 {
        let back = e.mem.u32(base + LINK_BACK);
        e.mem.set_u32(next + LINK_BACK, back);
    }
    e.mem.set_u32(base + LINK_BACK, 0);
    e.mem.set_u32(base + LINK_NEXT, 0);
}

// Typed from 006a1b20
/// Whether the two words at `this` equal those at `other`.
pub fn words_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    e.mem.u32(other.addr()) == e.mem.u32(this.addr())
        && e.mem.u32(other.addr() + 4) == e.mem.u32(this.addr() + 4)
}

// Typed from 006a1b00
/// `006a1b20(first, second)` (cdecl, two words).
pub fn words_equal_forward(e: &mut Engine, first: Ptr, second: Ptr) -> bool {
    e.call(0x006a_1b20, &args![first, second]).bool()
}

// Typed from 006a1b80
/// `006d4ca0(first, second)` (cdecl, two words), its EAX returned.
pub fn compare_words(e: &mut Engine, first: u32, second: u32) -> u32 {
    e.call(COMPARE, &args![first, second]).u32()
}

// Typed from 006a1aa0
/// The index of the first element from `start` of a `BSSimpleArray` of 8-byte elements for which
/// the cdecl `compare(element, key)` returns a non-zero byte (elements are only tested while the
/// buffer is set), or -1.
pub fn find_from(e: &mut Engine, this: Ptr, key: u32, start: u32, compare: u32) -> u32 {
    let base = this.addr();
    let mut index = start;
    while index < e.mem.u32(base + SIZE) {
        let buffer = e.mem.u32(base + BUFFER);
        if buffer != 0 {
            let element = buffer.wrapping_add(index.wrapping_mul(8));
            if e.call(compare, &args![element, key]).u8() != 0 {
                return index;
            }
        }
        index = index.wrapping_add(1);
    }
    0xffff_ffff
}

// Typed from 006a1a50
/// Appends the 8-byte value at `value` to a `BSSimpleArray` of 8-byte elements: reserves an index
/// (`00845460`), constructs the element (`006a23a0` with one) and copies both words. Returns the
/// index.
pub fn append_value(e: &mut Engine, this: Ptr, value: Ptr) -> u32 {
    let base = this.addr();
    let index = e.call(ARRAY_RESERVE, &args![this]).u32();
    let place = e.mem.u32(base + BUFFER).wrapping_add(index.wrapping_mul(8));
    e.call(CONSTRUCT_WORDS, &args![this, place, 1u32]);
    let low = e.mem.u32(value.addr());
    let high = e.mem.u32(value.addr() + 4);
    let element = e.mem.u32(base + BUFFER).wrapping_add(index.wrapping_mul(8));
    e.mem.set_u32(element, low);
    e.mem.set_u32(element + 4, high);
    index
}

/// A scalar deleting destructor's body: the destructor at `destroy` on `this` (by address, so a
/// native body runs), then `operator delete` when bit 0 of `flags` is set; returns `this`.
fn scalar_deleting(e: &mut Engine, this: Ptr, flags: u32, destroy: u32) -> Ptr {
    e.call(destroy, &args![this]);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006a1ba0
/// `BSSimpleArray<NavMeshPOV*,1024>::scalar deleting destructor`: `006a14e0`, then `operator
/// delete` when bit 0 of `flags` is set.
pub fn pov_array_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting(e, this, flags, 0x006a_14e0)
}

// Typed from 006a1bd0
/// `AStarSearch<NavMeshPOVSearchNode,NavMeshPOVSearchLink>::scalar deleting destructor`:
/// `006a15b0`, then `operator delete` when bit 0 of `flags` is set.
pub fn search_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting(e, this, flags, 0x006a_15b0)
}

// Typed from 006a1c00
/// `BSSimpleArray<BSSimpleArray<NavMeshPOV*,1024>,1024>::scalar deleting destructor`: `006a1700`,
/// then `operator delete` when bit 0 of `flags` is set.
pub fn pov_list_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting(e, this, flags, 0x006a_1700)
}

// Typed from 006a1c30
/// `BSSimpleArray<NavMeshPOVSearchNode,1024>::scalar deleting destructor`: `006a1890`, then
/// `operator delete` when bit 0 of `flags` is set.
pub fn search_node_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting(e, this, flags, 0x006a_1890)
}

// Typed from 006a1c60
/// `BSSimpleArray<NavMeshPOVSearchLink,1024>::scalar deleting destructor`: `006a18e0`, then
/// `operator delete` when bit 0 of `flags` is set.
pub fn search_link_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting(e, this, flags, 0x006a_18e0)
}

// Typed from 006a1c90
/// `BSSimpleArray<BSSimpleArray<FastNavMeshVertHandle,1024>,1024>::scalar deleting destructor`:
/// `006a19e0`, then `operator delete` when bit 0 of `flags` is set.
pub fn handle_list_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting(e, this, flags, 0x006a_19e0)
}

// Typed from 006a1cc0
/// `BSSimpleArray<RemoveIndex,1024>::scalar deleting destructor`: `006a1a30`, then `operator
/// delete` when bit 0 of `flags` is set.
pub fn remove_index_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting(e, this, flags, 0x006a_1a30)
}

// Typed from 006a25a0
/// `BSSimpleArray<AStarNode<...>*,1024>::scalar deleting destructor`: `006a2580`, then `operator
/// delete` when bit 0 of `flags` is set.
pub fn node_array_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting(e, this, flags, 0x006a_2580)
}

// Typed from 006a2820
/// `BSScrapArray<AStarNode<...>*,1024>::scalar deleting destructor`: `006a25d0`, then `operator
/// delete` when bit 0 of `flags` is set.
pub fn scrap_array_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting(e, this, flags, SCRAP_ARRAY_DTOR)
}

// Typed from 006a28d0
/// `BSSimpleArray<FastNavMeshVertHandle,1024>::scalar deleting destructor`: `006a2900`, then
/// `operator delete` when bit 0 of `flags` is set.
pub fn vert_handle_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting(e, this, flags, 0x006a_2900)
}

// Typed from 006a2440
/// A constructor setting both words of the 8-byte element to -1. Returns `this`.
pub fn element_ffff(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), 0xffff_ffff);
    e.mem.set_u32(this.addr() + 4, 0xffff_ffff);
    this
}

/// The shared body of the element-constructing loops `006a2000`, `006a23a0` and `006a26d0`: for
/// each of `count` elements of `size` bytes from `first`, placement `new`
/// (`006e6da0(size, place)`) and, when that gives a place, the constructor at `construct` on it.
fn construct_elements(e: &mut Engine, first: u32, count: u32, size: u32, construct: u32) {
    let mut index = 0u32;
    while index < count {
        let place = index.wrapping_mul(size).wrapping_add(first);
        let element = e.call(PLACEMENT_NEW, &args![size, place]).u32();
        if element != 0 {
            e.call(construct, &args![element]);
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 006a2000
/// Constructs `count` `BSSimpleArray<NavMeshPOV*,1024>` elements (0x10 bytes, `006a14b0`) from
/// `first`, each after placement `new`. `this` unread.
pub fn construct_pov_arrays(e: &mut Engine, _this: Ptr, first: u32, count: u32) {
    construct_elements(e, first, count, 0x10, POV_ARRAY_CTOR);
}

// Typed from 006a23a0
/// Constructs `count` 8-byte elements (`006a2440`) from `first`, each after placement `new`.
/// `this` unread.
pub fn construct_words(e: &mut Engine, _this: Ptr, first: u32, count: u32) {
    construct_elements(e, first, count, 8, ELEMENT_FFFF);
}

// Typed from 006a2630
/// Constructs `count` 0x40-byte elements from `first`: placement `new` (`006e6da0(0x40, place)`)
/// and, when that gives a place, `006b1d80` on it. `this` unread.
pub fn construct_40s(e: &mut Engine, _this: Ptr, first: u32, count: u32) {
    construct_elements(e, first, count, 0x40, LINK_CTOR);
}

// Typed from 006a26d0
/// Constructs `count` `BSSimpleArray<FastNavMeshVertHandle,1024>` elements (0x10 bytes,
/// `006a2880`) from `first`, each after placement `new`. `this` unread.
pub fn construct_handle_arrays(e: &mut Engine, _this: Ptr, first: u32, count: u32) {
    construct_elements(e, first, count, 0x10, HANDLE_ARRAY_CTOR);
}

/// The shared body of the `BSSimpleArray` initialisations `006a2130`, `006a20a0`, `006a2310` and
/// `006a2470`: clears buffer, size and capacity; the reserve is raised to `size` when smaller
/// (unsigned); a non-zero reserve allocates through vtable slot +4 and sets the capacity; a
/// non-zero size constructs the elements (at `construct`) and sets the size.
fn array_initialize(e: &mut Engine, this: Ptr, reserve: u32, size: u32, construct: u32) {
    let base = this.addr();
    e.mem.set_u32(base + BUFFER, 0);
    e.mem.set_u32(base + SIZE, 0);
    e.mem.set_u32(base + CAPACITY, 0);
    let mut reserve = reserve;
    if size > reserve {
        reserve = size;
    }
    if reserve > 0 {
        let buffer = e.vcall(base, SLOT_ALLOCATE, &args![reserve]).u32();
        e.mem.set_u32(base + BUFFER, buffer);
        e.mem.set_u32(base + CAPACITY, reserve);
    }
    if size > 0 {
        let buffer = e.mem.u32(base + BUFFER);
        e.call(construct, &args![this, buffer, size]);
        e.mem.set_u32(base + SIZE, size);
    }
}

// Typed from 006a2130
/// The initialisation of a `BSSimpleArray` of 0x40-byte elements (elements by `006a2630`).
pub fn init_40s(e: &mut Engine, this: Ptr, reserve: u32, size: u32) {
    array_initialize(e, this, reserve, size, CONSTRUCT_40S);
}

// Typed from 006a20a0
/// The initialisation of a `BSSimpleArray` of `BSSimpleArray<NavMeshPOV*,1024>` elements (elements
/// by `006a2000`).
pub fn init_pov_arrays(e: &mut Engine, this: Ptr, reserve: u32, size: u32) {
    array_initialize(e, this, reserve, size, CONSTRUCT_POV_ARRAYS);
}

// Typed from 006a2310
/// The initialisation of a `BSSimpleArray` of `BSSimpleArray<FastNavMeshVertHandle,1024>`
/// elements (elements by `006a26d0`).
pub fn init_handle_lists(e: &mut Engine, this: Ptr, reserve: u32, size: u32) {
    array_initialize(e, this, reserve, size, CONSTRUCT_HANDLE_ARRAYS);
}

// Typed from 006a2470
/// The initialisation of a `BSSimpleArray` of 8-byte elements (elements by `006a23a0`).
pub fn init_words(e: &mut Engine, this: Ptr, reserve: u32, size: u32) {
    array_initialize(e, this, reserve, size, CONSTRUCT_WORDS);
}

// Typed from 006a2270
/// Moves `count` 0x3C-byte elements from `source` to `destination` one `memmove` each: forwards
/// when the destination is below the source, backwards (a signed index from `count - 1` down to
/// 0) when above; nothing when equal or for a zero count. `this` unread.
pub fn move_3c(e: &mut Engine, _this: Ptr, destination: u32, source: u32, count: u32) {
    if count == 0 {
        return;
    }
    if destination < source {
        let mut index = 0u32;
        while index < count {
            let to = index.wrapping_mul(0x3c).wrapping_add(destination);
            let from = index.wrapping_mul(0x3c).wrapping_add(source);
            e.call(MEMMOVE, &args![to, from, 0x3cu32]);
            index = index.wrapping_add(1);
        }
    } else if destination > source {
        let mut index = count.wrapping_sub(1) as i32;
        while index >= 0 {
            let to = (index as u32).wrapping_mul(0x3c).wrapping_add(destination);
            let from = (index as u32).wrapping_mul(0x3c).wrapping_add(source);
            e.call(MEMMOVE, &args![to, from, 0x3cu32]);
            index = index.wrapping_sub(1);
        }
    }
}

/// The shared body of `006a21c0` and `006a2770` (a `BSSimpleArray`'s buffer change to `capacity`,
/// keeping `count` elements, the mover at `mover` moving them to a new buffer).
fn reserve(e: &mut Engine, this: Ptr, capacity: u32, count: u32, mover: u32) {
    let base = this.addr();
    if e.mem.u32(base + BUFFER) != 0 {
        if count == e.mem.u32(base + CAPACITY) {
            let old = e.mem.u32(base + BUFFER);
            let buffer = e.vcall(base, SLOT_REALLOCATE, &args![old, capacity]).u32();
            e.mem.set_u32(base + BUFFER, buffer);
        } else {
            let buffer = e.vcall(base, SLOT_ALLOCATE, &args![capacity]).u32();
            let old = e.mem.u32(base + BUFFER);
            e.call(mover, &args![this, buffer, old, count]);
            e.call(FREE_BUFFER, &args![this]);
            e.mem.set_u32(base + BUFFER, buffer);
        }
    } else {
        let buffer = e.vcall(base, SLOT_ALLOCATE, &args![capacity]).u32();
        e.mem.set_u32(base + BUFFER, buffer);
        e.mem.set_u32(base + CAPACITY, capacity);
    }
}

// Typed from 006a21c0
/// Changes the buffer of a `BSSimpleArray` of 0x3C-byte elements to `capacity` (the elements
/// moved by `006a2270`).
pub fn reserve_3c(e: &mut Engine, this: Ptr, capacity: u32, count: u32) {
    reserve(e, this, capacity, count, MOVE_3C);
}

// Typed from 006a2770
/// As `006a21c0`, with the elements moved by `00692480`.
pub fn reserve_moved(e: &mut Engine, this: Ptr, capacity: u32, count: u32) {
    reserve(e, this, capacity, count, MOVE_2480);
}

// Typed from 006a2850
/// The constructor of `BSSimpleArray<AStarNode<NavMeshPOVSearchNode,NavMeshPOVSearchLink>*,1024>`
/// (by the vtable it stores): the vtable, then `006b3eb0(this, 0, 0)`. Returns `this`.
pub fn node_array_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), NODE_ARRAY_VTABLE);
    e.call(ARRAY_INIT_3EB0, &args![this, 0u32, 0u32]);
    this
}

// Typed from 006a2880
/// The constructor of `BSSimpleArray<FastNavMeshVertHandle,1024>` (by the vtable it stores): the
/// vtable, then `006dc440(this, 0, 0)`. Returns `this`.
pub fn vert_handle_array_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), VERT_HANDLE_ARRAY_VTABLE);
    e.call(ARRAY_INIT_C440, &args![this, 0u32, 0u32]);
    this
}

// Typed from 006a2500
/// The constructor of the `BSScrapArray` of `AStarNode` pointers (by the vtable it stores): the
/// `BSSimpleArray` base (`006a2850`), its own vtable, the scrap heap at +0x10 (`00aa42e0` on the
/// holder `00401020` returns), then `006b3eb0(this, 0, 0)`. Returns `this`.
pub fn scrap_array_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(NODE_ARRAY_CTOR, &args![this]);
    e.mem.set_u32(this.addr(), SCRAP_ARRAY_VTABLE);
    let holder = e.call(SCRAP_HOLDER, &args![]).u32();
    let heap = e.call(SCRAP_HEAP, &args![holder]).u32();
    e.mem.set_u32(this.addr() + 0x10, heap);
    e.call(ARRAY_INIT_3EB0, &args![this, 0u32, 0u32]);
    this
}

// Typed from 006a25d0
/// The destructor body of the `BSScrapArray` of `AStarNode` pointers (by the vtable it stores):
/// its vtable, `008454f0(this, 1)`, then the `BSSimpleArray` base destructor body (`006a2580`).
pub fn scrap_array_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), SCRAP_ARRAY_VTABLE);
    e.call(ARRAY_RELEASE, &args![this, 1u32]);
    e.call(0x006a_2580, &args![this]);
}

// Typed from 006a1cf0
/// The A* search loop of `AStarSearch<NavMeshPOVSearchNode,NavMeshPOVSearchLink>`. Takes nodes
/// from the queue (`006b4350`) into `pLastSearchedNode` until it is empty; a goal node (vtable
/// slot +8) becomes `BestNodeSoFar` and is returned. For the others the connections (vtable
/// slot +4, into a local `BSScrapArray`, emptied by `008454f0(array, 0)` first) are unlinked
/// (`006a1fb0`), parented to the current node and queued (`006b3e10`); a connection that is the
/// current node's parent ends the search with 0, and one cheaper than `BestNodeSoFar`
/// (`006b9130`, strictly, ordered) becomes it. On a tasklet every 50th node runs `0040fca0(0)`.
/// An empty queue restores the last node and returns 0.
pub fn search_loop(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let queue = base + QUEUE;
    e.with_stack(0x14, |e, array| {
        e.call(SCRAP_ARRAY_CTOR, &args![array]);
        let mut previous = e.mem.u32(base + LAST_NODE);
        let next = e.call(QUEUE_POP, &args![queue]).u32();
        e.mem.set_u32(base + LAST_NODE, next);
        if e.mem.u32(base + LAST_NODE) == 0 {
            e.call(SCRAP_ARRAY_DTOR, &args![array]);
            return 0;
        }
        let current = e.mem.u32(base + LAST_NODE);
        e.mem.set_u32(base + BEST_NODE, current);
        let mut ticks = 0u32;
        while e.mem.u32(base + LAST_NODE) != 0 {
            let current = e.mem.u32(base + LAST_NODE);
            if e.vcall(base, 8, &args![current]).u8() != 0 {
                let current = e.mem.u32(base + LAST_NODE);
                e.mem.set_u32(base + BEST_NODE, current);
                let found = e.mem.u32(base + LAST_NODE);
                e.call(SCRAP_ARRAY_DTOR, &args![array]);
                return found;
            }
            e.call(ARRAY_RELEASE, &args![array, 0u32]);
            let current = e.mem.u32(base + LAST_NODE);
            e.vcall(base, 4, &args![current, array]);
            let mut index = 0u32;
            while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array)) {
                let slot = typed_call!(
                    leaf::FAMILY,
                    0x0087_7a30,
                    leaf::array_element(e, array, index)
                );
                let node = e.mem.u32(slot);
                e.call(UNLINK, &args![queue, node]);
                let current = e.mem.u32(base + LAST_NODE);
                if e.mem.u32(current + PARENT) == node {
                    e.call(SCRAP_ARRAY_DTOR, &args![array]);
                    return 0;
                }
                let current = e.mem.u32(base + LAST_NODE);
                e.mem.set_u32(node + PARENT, current);
                e.call(QUEUE_PUSH, &args![queue, node]);
                let cost = e.call(NODE_COST, &args![node]).f64();
                let best = e.mem.u32(base + BEST_NODE);
                let best_cost = e.call(NODE_COST, &args![best]).f64();
                if best_cost > cost {
                    e.mem.set_u32(base + BEST_NODE, node);
                }
                index = index.wrapping_add(1);
            }
            if e.mem.u8(base + IN_TASKLET) != 0 {
                ticks = ticks.wrapping_add(1);
                if ticks == 0x32 {
                    ticks = 0;
                    e.call(YIELD, &args![0u32]);
                }
            }
            previous = e.mem.u32(base + LAST_NODE);
            let next = e.call(QUEUE_POP, &args![queue]).u32();
            e.mem.set_u32(base + LAST_NODE, next);
        }
        e.mem.set_u32(base + LAST_NODE, previous);
        e.call(SCRAP_ARRAY_DTOR, &args![array]);
        0
    })
}
