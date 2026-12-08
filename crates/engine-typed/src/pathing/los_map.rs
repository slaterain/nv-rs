//! The LOS map (`PathingLOSMap`): its folded `NiTMap<unsigned int, unsigned int>` constructors,
//! destructors and deleting destructors, the byte min/max and children-array sizing helpers, the
//! map's set-up from a navmesh list, the score lookups and locators, the debug geometry, and the
//! engine-map `00852950` that adds a value to a key's array.
//!
//! The debug geometry's float chains (the score colour channels, the raised vertices, the
//! circles' heights) are written once over [`Real`] and run at the running thread's precision.

use super::layout::{NavMesh, SimpleArray, SimpleArrayImage};
use super::{double_global, float, FAMILY};
use crate::culling::layout::{NiPoint3, NiPoint3Image};
use crate::image;
use crate::native::{float_precision, Real};
use engine_core::ptr::{Inline, Ptr};
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

image! {
    /// `PathingLOSMap` (Xbox PDB), 0x50 bytes (the size its deleting destructor frees).
    /// `NavMeshToOffsetMap` (+0x08) is an `NiTMap<unsigned int, unsigned int>` and `NavMeshes`
    /// (+0x1C) a `BSSimpleArray<NavMeshPtr,1024>`.
    pub struct LosMap / LosMapImage: 0x50 {
        0x00 vtable: u32,
        0x04 head_4: u32,
        /// `NavMeshToOffsetMap` (Xbox PDB): an `NiTMap<unsigned int, unsigned int>`.
        0x08 offset_map: [u32; 4],
        /// `pTriangleScores` (Xbox PDB): one signed byte per triangle.
        0x18 pTriangleScores: u32,
        /// `NavMeshes` (Xbox PDB): a `BSSimpleArray<NavMeshPtr,1024>`.
        0x1c nav_meshes: Inline<SimpleArray> = SimpleArrayImage,
        /// `iTotalTriangleCount` (Xbox PDB).
        0x2c iTotalTriangleCount: u32,
        /// `iTotalTrianglesSeen` (Xbox PDB).
        0x30 iTotalTrianglesSeen: u32,
        /// `iTotalTrianglesUnseen` (Xbox PDB).
        0x34 iTotalTrianglesUnseen: u32,
        0x38 head_38: u32,
        /// `Center` (Xbox PDB): an `NiPoint3`.
        0x3c center: Inline<NiPoint3> = NiPoint3Image,
        /// `fRadius` (Xbox PDB).
        0x48 fRadius: f32,
        /// `fSightRadius` (Xbox PDB).
        0x4c fSightRadius: f32,
    }
}

/// The vtable of `NiTMap<unsigned int, unsigned int>` (`0106cf68`, by its RTTI).
const NI_T_MAP_VTABLE: u32 = 0x0106_cf68;
/// The vtable of its base `NiTMapBase` (`0106cf88`).
const NI_T_MAP_BASE_VTABLE: u32 = 0x0106_cf88;

/// Callees.
const TABLE_ALLOCATE: u32 = 0x00aa_1070;
const MEMSET: u32 = 0x0040_3d30;
const REMOVE_ALL: u32 = 0x0043_8af0;
const FREE_TABLE: u32 = 0x00aa_10f0;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const CHILDREN_SET_SIZE: u32 = 0x0060_bef0;

/// An `NiNode`'s children array (+0x9C).
const CHILDREN: u32 = 0x9c;

// Typed from 006e20e0
/// The folded map's base constructor: the base vtable `0106cf88` at `+0`, the bucket count at
/// `+4`, 0 at `+0xC`, then the bucket table at `+8`: `count * 4` bytes from `00aa1070`, cleared
/// with `00403d30` (the count and the table are reread after the allocation). Answers `this`.
pub fn construct_base(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    e.mem.set_u32(this.addr(), NI_T_MAP_BASE_VTABLE);
    e.mem.set_u32(this.addr() + 4, buckets);
    e.mem.set_u32(this.addr() + 0xc, 0);
    let size = e.mem.u32(this.addr() + 4).wrapping_mul(4);
    let table = e.call(TABLE_ALLOCATE, &args![size]).u32();
    e.mem.set_u32(this.addr() + 8, table);
    let size = e.mem.u32(this.addr() + 4).wrapping_mul(4);
    let table = e.mem.u32(this.addr() + 8);
    e.call(MEMSET, &args![table, 0u32, size]);
    this
}

// Typed from 006e2080
/// The folded map's constructor: the base (`006e20e0`), then its own vtable `0106cf68`.
/// Answers `this`.
pub fn construct(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    let _: Ptr = typed_call!(FAMILY, 0x006e_20e0, construct_base(e, this, buckets));
    e.mem.set_u32(this.addr(), NI_T_MAP_VTABLE);
    this
}

// Typed from 006e20b0
/// `NiTMap<unsigned int, unsigned int>`'s scalar deleting destructor (engine map): the
/// destructor (`006e2150`), then `operator delete` when bit 0 of `flags` is set. Answers `this`.
pub fn ni_t_map_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006e_2150, ni_t_map_dtor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006e2150
/// The `NiTMap<unsigned int, unsigned int>` destructor (by the vtable it sets): its own vtable
/// `0106cf68`, removes every item (`00438af0`), then the base destructor (`006e21b0`).
pub fn ni_t_map_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), NI_T_MAP_VTABLE);
    e.call(REMOVE_ALL, &args![this]);
    typed_call!(FAMILY, 0x006e_21b0, ni_t_map_base_dtor(e, this));
}

// Typed from 006e21b0
/// The `NiTMapBase` destructor (by the vtable it sets): the base vtable `0106cf88`, removes every
/// item (`00438af0`), then frees the bucket table at `+8` (`00aa10f0`).
pub fn ni_t_map_base_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), NI_T_MAP_BASE_VTABLE);
    e.call(REMOVE_ALL, &args![this]);
    let table = e.mem.u32(this.addr() + 8);
    e.call(FREE_TABLE, &args![table]);
}

// Typed from 006e21e0
/// The `NiTMapBase` scalar deleting destructor (engine map): the base destructor (`006e21b0`),
/// then `operator delete` when bit 0 of `flags` is set. Answers `this`.
pub fn ni_t_map_base_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006e_21b0, ni_t_map_base_dtor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006e1f80
/// The smaller of two signed bytes (`b` when equal).
pub fn min_byte(_e: &mut Engine, a: i8, b: i8) -> i8 {
    if a < b {
        a
    } else {
        b
    }
}

// Typed from 006e1fb0
/// The larger of two signed bytes (`b` when equal).
pub fn max_byte(_e: &mut Engine, a: i8, b: i8) -> i8 {
    if a > b {
        a
    } else {
        b
    }
}

// Typed from 006e1fe0
/// Sizes an `NiNode`'s children array (+0x9C) for `count` (`0060bef0`).
pub fn children_set_size(e: &mut Engine, this: Ptr, count: u32) {
    e.call(CHILDREN_SET_SIZE, &args![this.byte_add(CHILDREN), count]);
}

/// `PathingLOSMap::NavMeshes` (Xbox PDB), a `BSSimpleArray<NavMeshPtr,1024>`.
const NAV_MESHES: u32 = 0x1c;
/// The `PathingLOSMap` vtable (by its RTTI).
const LOS_MAP_VTABLE: u32 = 0x0106_cf5c;
/// `MemoryManager` allocation (`00401000`, `cdecl`: size).
const ALLOCATE: u32 = 0x0040_1000;
/// The `BSSimpleArray<NavMeshPtr,1024>` destructor (`0042f830`) and add (`0042f850`, `RET 4`:
/// the element's address).
const NAV_MESH_POINTERS_DESTRUCT: u32 = 0x0042_f830;
const NAV_MESH_POINTERS_ADD: u32 = 0x0042_f850;
/// `NiRefObject` destructor body (`00496910`).
const REF_OBJECT_DESTRUCT: u32 = 0x0049_6910;
/// `00558200` (`thiscall`): a navmesh's triangle count (the size of its array at +0x38).
const NAV_MESH_TRIANGLE_COUNT: u32 = 0x0055_8200;
/// `NiTMapBase<...>::SetAt` (engine map; folded), `thiscall`, `RET 8`: (key, value).
const MAP_SET_AT: u32 = 0x0084_4700;
/// `00853130` (`thiscall`, `RET 8`): an `NiTMap` lookup (key, value out); answers whether the
/// key is there.
const MAP_GET_AT: u32 = 0x0085_3130;
/// `0076b610` (`thiscall`): whether a `BSSimpleArray` is empty.
const ARRAY_IS_EMPTY: u32 = 0x0076_b610;
/// `0042f4c0` (`thiscall`, `RET 4`): `NiPointer` assignment from another.
const NI_POINTER_ASSIGN: u32 = 0x0042_f4c0;
/// `0055b980` (`thiscall`): `iTotalTriangleCount` (+0x2C).
const TOTAL_TRIANGLE_COUNT: u32 = 0x0055_b980;
/// `006d7ee0` (`thiscall`, `RET 4`): the score byte of a triangle; and `006d8970` (`thiscall`,
/// `RET 8`): sets it.
const TRIANGLE_SCORE: u32 = 0x006d_7ee0;
const SET_TRIANGLE_SCORE: u32 = 0x006d_8970;
/// The `BSSimpleArray<unsigned int,1024>` constructor (`00438660`) and its add (`007cb2e0`,
/// engine map; folded, `RET 4`: the address of the value).
const UINT_ARRAY_CONSTRUCT: u32 = 0x0043_8660;
const UINT_ARRAY_ADD: u32 = 0x007c_b2e0;

/// `00a5ecb0` (`thiscall`, `RET 4`): the `NiNode` constructor (child count).
const NODE_CONSTRUCT: u32 = 0x00a5_ecb0;
/// `004391c0` (`thiscall`): the constructor of the first property (0x1C bytes).
const FIRST_PROPERTY_CONSTRUCT: u32 = 0x0043_91c0;
/// `00633c90` (`thiscall`, `RET 4`): an `NiPointer` from a pointer; `0045cec0`: its destructor.
const NI_POINTER_FROM: u32 = 0x0063_3c90;
const NI_POINTER_RELEASE: u32 = 0x0045_cec0;
/// The null `NiPointer` constructor (`0042fb00`) and its destructor (`0042fa40`).
const NI_POINTER_CONSTRUCT: u32 = 0x0042_fb00;
const NI_POINTER_DESTRUCT: u32 = 0x0042_fa40;
/// `0049ed90` (`thiscall`, `RET 4`): set on the first property with 1.
const FIRST_PROPERTY_SET: u32 = 0x0049_ed90;
/// `NiMaterialProperty::NiMaterialProperty` (engine map), 0x4C bytes.
const MATERIAL_PROPERTY_CONSTRUCT: u32 = 0x00a7_5650;
/// `004bc450` (`thiscall`, `RET 4`): the material's colour from an `NiColor`.
const MATERIAL_SET_COLOR: u32 = 0x004b_c450;
/// `0068c9f0` (`thiscall`, `RET 4`): the material's alpha.
const MATERIAL_SET_ALPHA: u32 = 0x0068_c9f0;
/// `NiAVObject::AttachProperty` (engine map), `thiscall`, `RET 4`.
const ATTACH_PROPERTY: u32 = 0x0043_9410;
/// `00414430` (`thiscall`, `RET 0x10`): an `NiColorA` from four floats.
const COLOR_A_CONSTRUCT: u32 = 0x0041_4430;
/// `00401050` (`stdcall`, `RET 0x10`): the compiler's vector constructor iterator (array, element
/// size, count, constructor).
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x0040_1050;
/// `006815c0`: the `NiPoint3` constructor the iterator runs.
const POINT_CONSTRUCT: u32 = 0x0068_15c0;
/// `MakeTriangle` (engine map), `cdecl`: three points by value, a colour, a flag.
const MAKE_TRIANGLE: u32 = 0x004b_3570;
/// `00c58f00` (`cdecl`: radius, segments, colour) and `00c58d30` (`cdecl`: three floats, two
/// counts, colour): the circle and the marker geometry.
const MAKE_CIRCLE: u32 = 0x00c5_8f00;
const MAKE_MARKER: u32 = 0x00c5_8d30;
/// `004bc1f0` (`thiscall`, `RET 0xC`): an object's translation from x, y, z.
const SET_TRANSLATE_XYZ: u32 = 0x004b_c1f0;
/// `00440460` (`thiscall`, `RET 4`): an object's translation from a point.
const SET_TRANSLATE: u32 = 0x0044_0460;
/// `AddNoLightingPropertyRecurse` (engine map), `cdecl`.
const ADD_NO_LIGHTING_PROPERTY_RECURSE: u32 = 0x004b_6e90;
/// `BSShaderManager::PrepareObject` (engine map), `cdecl`.
const PREPARE_OBJECT: u32 = 0x00b5_7e30;
/// `NiAVObject::UpdateProperties` (engine map), `thiscall`.
const UPDATE_PROPERTIES: u32 = 0x00a5_a040;
/// `0043d410` (`thiscall`, `RET 0xC`): the update data (time, two words).
const UPDATE_DATA_CONSTRUCT: u32 = 0x0043_d410;
/// `00a59c60` (`thiscall`, `RET 4`): the node's update with the update data.
const NODE_UPDATE: u32 = 0x00a5_9c60;
/// `NiNode`'s child attach slot (vtable +0xDC: child, flag).
const ATTACH_CHILD_SLOT: u32 = 0xdc;

/// The constants it reads: `float`s at `01016264` (the material's and the triangles' alpha),
/// `01016248` (the circles' alpha), `0101e57c` and `010311a8` (the marker's sizes); `double`s at
/// `01011588` (the score scale), `01020998` (the height added to each vertex), `01012060` (the
/// sight radius compared against) and `0104f2f0` (the circles' height step).
const ALPHA: u32 = 0x0101_6264;
const CIRCLE_ALPHA: u32 = 0x0101_6248;
const MARKER_SIZE: u32 = 0x0101_e57c;
const MARKER_HEIGHT: u32 = 0x0103_11a8;
const SCORE_SCALE: u32 = 0x0101_1588;
const VERTEX_RAISE: u32 = 0x0102_0998;
const NO_SIGHT_RADIUS: u32 = 0x0101_2060;
const CIRCLE_STEP: u32 = 0x0104_f2f0;

/// The low 16 bits of a word (the triangle index the exe stores as a `u16`).
#[allow(clippy::cast_possible_truncation)]
#[inline(always)]
fn low_half(word: u32) -> u16 {
    word as u16
}

/// The float bits of `FLD float [address]; FSTP float [ESP]` (a signalling NaN goes quiet).
#[inline(always)]
fn pushed_float(e: &Engine, address: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(address))
}

// Typed from 006e1440
/// `PathingLOSMap::_scalar_deleting_destructor_` (Xbox PDB): the destructor (`006e1470`), then
/// frees 0x50 bytes when bit 0 of `flags` is set. Answers `this`.
pub fn scalar_deleting_dtor(e: &mut Engine, this: Ptr<LosMap>, flags: u32) -> Ptr<LosMap> {
    typed_call!(FAMILY, 0x006e_1470, dtor(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), 0x50u32)
        );
    }
    this
}

// Typed from 006e1470
/// The `PathingLOSMap` destructor (by the vtable it sets): deletes the triangle scores when set,
/// then destroys the navmesh array, the offset map (`006e2150`) and the `NiRefObject` base.
pub fn dtor(e: &mut Engine, this: Ptr<LosMap>) {
    e.mem.set_u32(this.addr(), LOS_MAP_VTABLE);
    let scores = e.get(this, LosMap::pTriangleScores);
    if scores != 0 {
        e.call(OPERATOR_DELETE, &args![scores]);
    }
    e.call(
        NAV_MESH_POINTERS_DESTRUCT,
        &args![this.byte_add(NAV_MESHES)],
    );
    typed_call!(FAMILY, 0x006e_2150, ni_t_map_dtor(e, this.byte_add(8)));
    e.call(REF_OBJECT_DESTRUCT, &args![this]);
}

// Typed from 006e1500
/// Sets the map up from a navmesh array: each navmesh's key maps to the running triangle total
/// (its offset in the scores), the total grows by its triangle count (`00558200`) and the
/// navmesh is added to `NavMeshes`; then the old scores are deleted and new ones allocated (one
/// byte per triangle), all `0x7F`. Answers true.
pub fn set_up(e: &mut Engine, this: Ptr<LosMap>, nav_meshes: Ptr) -> bool {
    e.set(this, LosMap::iTotalTriangleCount, 0);
    let mut i = 0u32;
    while i < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, nav_meshes)) {
        let offset = e.get(this, LosMap::iTotalTriangleCount);
        let slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, nav_meshes, i)
        );
        let mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
        let key = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, mesh));
        e.call(MAP_SET_AT, &args![this.byte_add(8), key, offset]);
        let slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, nav_meshes, i)
        );
        let mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
        let count = e.call(NAV_MESH_TRIANGLE_COUNT, &args![mesh]).u32();
        let total = count.wrapping_add(e.get(this, LosMap::iTotalTriangleCount));
        e.set(this, LosMap::iTotalTriangleCount, total);
        let slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, nav_meshes, i)
        );
        e.call(
            NAV_MESH_POINTERS_ADD,
            &args![this.byte_add(NAV_MESHES), slot],
        );
        i = i.wrapping_add(1);
    }
    let scores = e.get(this, LosMap::pTriangleScores);
    if scores != 0 {
        e.call(OPERATOR_DELETE, &args![scores]);
    }
    let total = e.get(this, LosMap::iTotalTriangleCount);
    let scores = e.call(ALLOCATE, &args![total]).u32();
    e.set(this, LosMap::pTriangleScores, scores);
    let mut j = 0u32;
    while j < e.get(this, LosMap::iTotalTriangleCount) {
        let scores = e.get(this, LosMap::pTriangleScores);
        e.mem.set_u8(scores.wrapping_add(j), 0x7f);
        j = j.wrapping_add(1);
    }
    true
}

// Typed from 006e1610
/// The address of a navmesh's first score (the scores plus the key's offset), 0 when the key is
/// not in the map.
pub fn first_score(e: &mut Engine, this: Ptr<LosMap>, key: u32) -> u32 {
    e.with_stack(4, |e, offset| {
        if e.call(MAP_GET_AT, &args![this.byte_add(8), key, offset])
            .bool()
        {
            let scores = e.get(this, LosMap::pTriangleScores);
            scores.wrapping_add(e.mem.u32(offset.addr()))
        } else {
            0
        }
    })
}

// Typed from 006e1650
/// The offset of a key into the out word (`00853130` on the offset map); answers that lookup's
/// result word.
pub fn offset_lookup(e: &mut Engine, this: Ptr<LosMap>, key: u32, offset: Ptr) -> u32 {
    e.call(MAP_GET_AT, &args![this.byte_add(8), key, offset])
        .u32()
}

// Typed from 006e1670
/// The navmesh and triangle of a score index. False with no navmeshes, or when a navmesh's key
/// is missing from the offset map. Walks the navmeshes until one starts past `index`; the
/// previous one (index `i - 1`, wrapping) goes into the `NiPointer` out argument (`0042f4c0`) and
/// `index` minus its offset into the 16-bit triangle; past the last navmesh the last one is taken
/// the same way.
pub fn locate(e: &mut Engine, this: Ptr<LosMap>, index: u32, nav_mesh: Ptr, triangle: Ptr) -> bool {
    let nav_meshes = this.byte_add(NAV_MESHES);
    if e.call(ARRAY_IS_EMPTY, &args![nav_meshes]).bool() {
        return false;
    }
    let mut previous = 0u32;
    let mut i = 0u32;
    let offset_slot = e.mem.alloc(4);
    loop {
        if i >= typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, nav_meshes)) {
            break;
        }
        let slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, nav_meshes, i)
        );
        let mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
        let key = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, mesh));
        if !e
            .call(MAP_GET_AT, &args![this.byte_add(8), key, offset_slot])
            .bool()
        {
            e.mem.free(offset_slot);
            return false;
        }
        let offset = e.mem.u32(offset_slot);
        if offset > index {
            break;
        }
        previous = offset;
        i = i.wrapping_add(1);
    }
    e.mem.free(offset_slot);
    e.mem
        .set_u16(triangle.addr(), low_half(index.wrapping_sub(previous)));
    let slot = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, nav_meshes, i.wrapping_sub(1))
    );
    e.call(NI_POINTER_ASSIGN, &args![nav_mesh, slot]);
    true
}

// Typed from 006e1770
/// False with no navmeshes; else the first triangle whose score is not positive (signed) and
/// whose navmesh and triangle `006e1670` finds goes into the out arguments: true; false when
/// there is none.
pub fn first_unseen(e: &mut Engine, this: Ptr<LosMap>, nav_mesh: Ptr, triangle: Ptr) -> bool {
    if e.call(ARRAY_IS_EMPTY, &args![this.byte_add(NAV_MESHES)])
        .bool()
    {
        return false;
    }
    let mut i = 0u32;
    while i < e.call(TOTAL_TRIANGLE_COUNT, &args![this]).u32() {
        let score = e.call(TRIANGLE_SCORE, &args![this, i]).u8() as i8;
        if score <= 0 && typed_call!(FAMILY, 0x006e_1670, locate(e, this, i, nav_mesh, triangle)) {
            return true;
        }
        i = i.wrapping_add(1);
    }
    false
}

/// The colour channel of a score: `score / bound * scale + scale` on the x87 stack (`FILD`,
/// `FIDIV`, `FMUL`/`FADD double`), stored as a `float`, at the running thread's precision `R`.
fn score_channel<R: Real>(e: &Engine, score: i8, bound: i8) -> u32 {
    let scale = double_global(e, SCORE_SCALE);
    let ratio = R::narrow(f64::from(score)) / R::narrow(f64::from(bound));
    float(ratio * R::narrow(scale) + R::narrow(scale)).to_bits()
}

/// The two colour channels of a score (red for the negative scores' share of `lowest`, green for
/// the positive scores' share of `highest`, at the running thread's precision `R`).
fn score_channels<R: Real>(e: &Engine, score: i8, lowest: i8, highest: i8) -> (u32, u32) {
    let red = if score < 0 {
        score_channel::<R>(e, score, lowest)
    } else {
        0
    };
    let green = if score > 0 {
        score_channel::<R>(e, score, highest)
    } else {
        0
    };
    (red, green)
}

/// A vertex's z raised by the constant at `01020998` (`FLD float`, `FADD double`, `FSTP float`),
/// at the running thread's precision `R`.
fn raised_z<R: Real>(bits: u32, raise: f64) -> u32 {
    float(R::load(bits) + R::narrow(raise)).to_bits()
}

/// A circle's height: `k * step + center.z` (`FILD qword`, `FMUL double`, `FADD float`, `FSTP
/// float`), at the running thread's precision `R`.
fn circle_height<R: Real>(center_z_bits: u32, k: u32, step: f64) -> u32 {
    float(R::narrow(f64::from(k)) * R::narrow(step) + R::load(center_z_bits)).to_bits()
}

// Typed from 006e1800
/// Builds the LOS map's debug geometry and answers its node. A new `NiNode` (0xAC bytes) gets
/// two properties (a 0x1C-byte one set with 1, and a material of colour 1,1,1 and the alpha at
/// `01016264`). Every triangle with a score (not `0x7F`) is drawn: its colour's red is the
/// negative scores' share of the lowest score, green the positive scores' share of the highest
/// (`score / bound * 0.5 + 0.5`), blue 0; the triangle is raised by the constant at `01020998`
/// and skipped when it has flag `0x20`. With an `fRadius` other than the constant at `01012060`
/// (NaN included), a second node gets five circles of that radius (its `float` bits), stacked
/// upwards from the center's z, and a marker at the center. Then the node's properties and an
/// update.
pub fn debug_geometry(e: &mut Engine, this: Ptr<LosMap>) -> u32 {
    if float_precision() {
        geometry::<f32>(e, this)
    } else {
        geometry::<f64>(e, this)
    }
}

/// [`debug_geometry`] at the running thread's precision `R`. The frame's locals sit where the
/// translation puts them (its callees reach them by address).
fn geometry<R: Real>(e: &mut Engine, this: Ptr<LosMap>) -> u32 {
    // The function's frame: the locals the callees reach by address, at their `EBP` offsets.
    const FRAME: u32 = 0x100;
    let frame = e.mem.alloc(FRAME);
    let local = |offset: u32| frame + FRAME - offset;
    let (first, material) = (local(0x18), local(0x14));

    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xacu32)
    );
    let node = if block != 0 {
        e.call(NODE_CONSTRUCT, &args![block, 0u32]).u32()
    } else {
        0
    };
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x1cu32)
    );
    let property = if block != 0 {
        e.call(FIRST_PROPERTY_CONSTRUCT, &args![block]).u32()
    } else {
        0
    };
    e.call(NI_POINTER_FROM, &args![first, property]);
    let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, first));
    e.call(FIRST_PROPERTY_SET, &args![target, 1u32]);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x4cu32)
    );
    let property = if block != 0 {
        e.call(MATERIAL_PROPERTY_CONSTRUCT, &args![block]).u32()
    } else {
        0
    };
    e.call(NI_POINTER_FROM, &args![material, property]);
    let one = 1.0f32.to_bits();
    let color = typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, local(0xd0), one, one, one)
    );
    let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, material));
    e.call(MATERIAL_SET_COLOR, &args![target, color]);
    let alpha = pushed_float(e, ALPHA);
    let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, material));
    e.call(MATERIAL_SET_ALPHA, &args![target, alpha]);
    let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, first));
    e.call(ATTACH_PROPERTY, &args![node, target]);
    let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, material));
    e.call(ATTACH_PROPERTY, &args![node, target]);

    // The highest and lowest scores (signed bytes; 0x7F is "no score").
    let mut highest = 0x81u8 as i8;
    let mut lowest = 0x7fi8;
    let mut i = 0u32;
    while i < e.call(TOTAL_TRIANGLE_COUNT, &args![this]).u32() {
        let score = e.call(TRIANGLE_SCORE, &args![this, i]).u8() as i8;
        if score != 0x7f {
            highest = typed_call!(FAMILY, 0x006e_1fb0, max_byte(e, highest, score));
            lowest = typed_call!(FAMILY, 0x006e_1f80, min_byte(e, lowest, score));
        }
        i = i.wrapping_add(1);
    }
    let count = e.call(TOTAL_TRIANGLE_COUNT, &args![this]).u32();
    typed_call!(
        FAMILY,
        0x006e_1fe0,
        children_set_size(e, Ptr::new(node), count.wrapping_add(10))
    );

    let (mesh_pointer, triangle_slot) = (local(0x60), local(0x5c));
    let (color_a, points, geometry_slot) = (local(0x54), local(0x84), local(0x88));
    let raise = double_global(e, VERTEX_RAISE);
    let mut i = 0u32;
    while i < e.call(TOTAL_TRIANGLE_COUNT, &args![this]).u32() {
        e.call(NI_POINTER_CONSTRUCT, &args![mesh_pointer]);
        if !typed_call!(
            FAMILY,
            0x006e_1670,
            locate(e, this, i, Ptr::new(mesh_pointer), Ptr::new(triangle_slot))
        ) {
            e.call(NI_POINTER_DESTRUCT, &args![mesh_pointer]);
            i = i.wrapping_add(1);
            continue;
        }
        let score = e.call(TRIANGLE_SCORE, &args![this, i]).u8() as i8;
        if score == 0x7f {
            e.call(NI_POINTER_DESTRUCT, &args![mesh_pointer]);
            i = i.wrapping_add(1);
            continue;
        }
        let (red, green) = score_channels::<R>(e, score, lowest, highest);
        let alpha = pushed_float(e, ALPHA);
        e.call(COLOR_A_CONSTRUCT, &args![color_a, red, green, 0u32, alpha]);
        e.call(
            VECTOR_CONSTRUCTOR_ITERATOR,
            &args![points, 0xcu32, 3u32, POINT_CONSTRUCT],
        );
        let triangle_index = u32::from(e.mem.u16(triangle_slot));
        let mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, mesh_pointer));
        let triangle = typed_call!(
            FAMILY,
            0x0055_82f0,
            super::navmesh::triangle(e, Ptr::<NavMesh>::new(mesh), low_half(triangle_index))
        );
        if !typed_call!(
            FAMILY,
            0x0069_1140,
            super::navmesh::has_flags(e, triangle, 0x20u32)
        ) {
            for k in 0..3u32 {
                let vertex =
                    typed_call!(FAMILY, 0x0055_82d0, super::navmesh::vertex(e, triangle, k));
                let mesh = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, mesh_pointer));
                let position = typed_call!(
                    FAMILY,
                    0x0068_f0a0,
                    super::navmesh::vertex_point(e, Ptr::<NavMesh>::new(mesh), vertex)
                );
                let point = points + 0xc * k;
                for w in 0..3 {
                    let word = e.mem.u32(position.addr() + 4 * w);
                    e.mem.set_u32(point + 4 * w, word);
                }
                let z = raised_z::<R>(e.mem.u32(point + 8), raise);
                e.mem.set_u32(point + 8, z);
            }
            let mut words = Vec::with_capacity(11);
            for w in 0..9 {
                words.push(e.mem.u32(points + 4 * w));
            }
            words.push(color_a);
            words.push(1);
            let made = e.call(MAKE_TRIANGLE, &words).u32();
            e.call(NI_POINTER_FROM, &args![geometry_slot, made]);
            let child = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, geometry_slot));
            e.vcall(node, ATTACH_CHILD_SLOT, &args![child, 1u32]);
            e.call(NI_POINTER_RELEASE, &args![geometry_slot]);
        }
        e.call(NI_POINTER_DESTRUCT, &args![mesh_pointer]);
        i = i.wrapping_add(1);
    }

    // FCOMP double; TEST AH,0x44; JNP: skipped only when equal.
    let no_sight = double_global(e, NO_SIGHT_RADIUS);
    let radius = e.get(this, LosMap::fRadius);
    if f64::from(radius) != no_sight {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0xacu32)
        );
        let circles = if block != 0 {
            e.call(NODE_CONSTRUCT, &args![block, 0u32]).u32()
        } else {
            0
        };
        let circle_color = local(0x9c);
        let circle_alpha = pushed_float(e, CIRCLE_ALPHA);
        e.call(
            COLOR_A_CONSTRUCT,
            &args![circle_color, one, one, 0u32, circle_alpha],
        );
        let step = double_global(e, CIRCLE_STEP);
        for k in 0..5u32 {
            let radius = pushed_float(e, this.addr() + 0x48);
            let circle = e
                .call(MAKE_CIRCLE, &args![radius, 0x24u32, circle_color])
                .u32();
            let height = circle_height::<R>(e.mem.u32(this.addr() + 0x44), k, step);
            let x = pushed_float(e, this.addr() + 0x3c);
            let y = pushed_float(e, this.addr() + 0x40);
            e.call(SET_TRANSLATE_XYZ, &args![circle, x, y, height]);
            e.vcall(circles, ATTACH_CHILD_SLOT, &args![circle, 1u32]);
        }
        let size = pushed_float(e, MARKER_SIZE);
        let height = pushed_float(e, MARKER_HEIGHT);
        let marker = e
            .call(
                MAKE_MARKER,
                &args![size, size, height, 10u32, 10u32, circle_color],
            )
            .u32();
        e.call(SET_TRANSLATE, &args![marker, this.addr() + 0x3c]);
        e.vcall(circles, ATTACH_CHILD_SLOT, &args![marker, 1u32]);
        e.call(ADD_NO_LIGHTING_PROPERTY_RECURSE, &args![circles]);
        e.call(PREPARE_OBJECT, &args![circles, 0u32, 0u32]);
        e.vcall(node, ATTACH_CHILD_SLOT, &args![circles, 1u32]);
    }
    e.call(UPDATE_PROPERTIES, &args![node]);
    let update = local(0x28);
    e.call(UPDATE_DATA_CONSTRUCT, &args![update, 0u32, 0u32, 0u32]);
    e.call(NODE_UPDATE, &args![node, update]);
    e.call(NI_POINTER_RELEASE, &args![material]);
    e.call(NI_POINTER_RELEASE, &args![first]);
    e.mem.free(frame);
    node
}

// Typed from 006e2000
/// Every triangle whose score is not positive (signed) gets the score `0x7F` (`006d8970`).
pub fn clear_scores(e: &mut Engine, this: Ptr<LosMap>) {
    let mut i = 0u32;
    while i < e.call(TOTAL_TRIANGLE_COUNT, &args![this]).u32() {
        let score = e.call(TRIANGLE_SCORE, &args![this, i]).u8() as i8;
        if score <= 0 {
            e.call(SET_TRIANGLE_SCORE, &args![this, i, 0x7fu32]);
        }
        i = i.wrapping_add(1);
    }
}

// Typed from 006e2050
/// Whether the offset map has the key (the lookup's result word; the offset goes into a local
/// and is dropped).
pub fn has_key(e: &mut Engine, this: Ptr<LosMap>, key: u32) -> u32 {
    e.with_stack(4, |e, offset| {
        e.call(MAP_GET_AT, &args![this.byte_add(8), key, offset])
            .u32()
    })
}

// Typed from 00852950
/// Named `PathingLOSMap::Setup` by the engine map, but the body works on an `NiTMap` of
/// `BSSimpleArray<unsigned int,1024>` pointers (`this`): the array of `key` (`00853130`), made
/// when missing (0x10 bytes, `00438660`, null when the allocation fails) and set in the map
/// (`00844700`); then `value` is added to it (`007cb2e0`, which takes the address of the
/// argument word: here a stack word holding `value`).
pub fn add_to_key_array(e: &mut Engine, this: Ptr, key: u32, value: u32) {
    let array = e.with_stack(4, |e, array| {
        if !e.call(MAP_GET_AT, &args![this, key, array]).bool() {
            let block = e.call(ALLOCATE, &args![0x10u32]).u32();
            let made = if block != 0 {
                e.call(UINT_ARRAY_CONSTRUCT, &args![block]).u32()
            } else {
                0
            };
            e.mem.set_u32(array.addr(), made);
            e.call(MAP_SET_AT, &args![this, key, made]);
        }
        e.mem.u32(array.addr())
    });
    e.with_stack(4, |e, argument| {
        e.mem.set_u32(argument.addr(), value);
        e.call(UINT_ARRAY_ADD, &args![array, argument]);
    });
}
