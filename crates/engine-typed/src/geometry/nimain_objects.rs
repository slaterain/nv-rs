//! The NiMain objects of this batch that are only a constructor, a destructor or a factory: the
//! palette's creation (`00a6f000`), the base object constructor (`00a6fae0`), the triangle
//! shapes' and strips' constructors and factories (`00a71ce0`, `00a744a0` to `00a744d0`,
//! `00a75dc0`, `00a75e20`, `00a89740`, `00a89760`, `00a8a920`, `00a8a990`), the screen elements
//! (`00a877a0`, `00a8ff50`), the vector extra data (`00a91fe0`) and the collision object
//! (`00a80fa0`, `00a80fc0`).
//!
//! Each is the translation's exact call and store sequence; a callee of this batch goes through
//! `typed_call!`, every other one by address.

use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// The game's `operator new` (`cdecl`, the size).
const OPERATOR_NEW: u32 = 0x00aa_13e0;
/// `NiObject`'s constructor (`00a5d3a0`, thiscall).
const OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
/// The palette's map bucket table allocator (`cdecl`, the size).
const TABLE_ALLOCATE: u32 = 0x00aa_1070;
/// `_memset` (`cdecl`, (destination, value, size)).
const MEMSET: u32 = 0x00ec_61c0;
/// The `NiDefaultAVObjectPalette` and its map's two vtables.
const PALETTE_VTABLE: u32 = 0x0109_6284;
const FIXED_STRING_MAP_BASE_VTABLE: u32 = 0x0109_6114;
const FIXED_STRING_MAP_VTABLE: u32 = 0x0109_618c;
/// `00a5a390` (the NiAVObject unit's base constructor): what `00a6fae0` jumps to.
const AV_OBJECT_TAIL: u32 = 0x00a5_a390;
/// The `NiTriStrips` vtable.
const TRI_STRIPS_VTABLE: u32 = 0x0109_cd44;
/// The `NiTriShape` vtable and its size.
const TRI_SHAPE_VTABLE: u32 = 0x0109_d454;
const TRI_SHAPE_SIZE: u32 = 0xc4;
/// The jump target of `00a744c0` (`00a9b140`, `NiParticleMeshes::CopyMembers`' continuation).
const COPY_MEMBERS_TARGET: u32 = 0x00a9_b140;
/// The `NiTriStripsData` vtable and its fields (`Xbox PDB`, PC offsets).
const TRI_STRIPS_DATA_VTABLE: u32 = 0x0109_d8ac;
const STRIPS: u32 = 0x44;
const STRIP_LENGTHS: u32 = 0x48;
const STRIP_LISTS: u32 = 0x4c;
/// The `NiTriBasedGeomData` constructor taking eight words (`RET 0x20`) and its default
/// constructor.
const TRI_BASED_GEOM_DATA_CONSTRUCT: u32 = 0x00a8_a920;
const TRI_BASED_GEOM_DATA_DEFAULT: u32 = 0x00a8_a970;
/// The `NiTriBasedGeom` vtable and its base's constructor and destructor.
const TRI_BASED_GEOM_VTABLE: u32 = 0x0109_ed94;
const GEOMETRY_CONSTRUCT: u32 = 0x00a8_0540;
const GEOMETRY_DESTRUCT: u32 = 0x00a8_0580;
/// The `NiTriBasedGeomData` vtable and its base's destructor body.
const TRI_BASED_GEOM_DATA_VTABLE: u32 = 0x0109_f2f4;
const GEOMETRY_DATA_DESTRUCT: u32 = 0x00a6_7c70;
/// The `NiGeometryData` constructor taking the geometry's words.
const GEOMETRY_DATA_CONSTRUCT: u32 = 0x00a6_7b20;
/// The `NiScreenElements` vtable, the base constructor it runs and its size.
const SCREEN_ELEMENTS_VTABLE: u32 = 0x0109_e984;
const SCREEN_ELEMENTS_BASE: u32 = 0x00a7_44a0;
const SCREEN_ELEMENTS_SIZE: u32 = 0xc4;
/// The `NiVectorExtraData` vtable, its base constructor and its size.
const VECTOR_EXTRA_DATA_VTABLE: u32 = 0x0109_fb94;
const VECTOR_EXTRA_DATA_BASE: u32 = 0x00a7_b2e0;
const VECTOR_EXTRA_DATA_SIZE: u32 = 0x1c;
/// The `NiCollisionObject` vtable, the `NiObject` constructor and destructor body.
const COLLISION_OBJECT_VTABLE: u32 = 0x0109_e174;
const NI_OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const NI_OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
/// `NiCollisionObject::m_pkSceneObject` (Xbox PDB).
const SCENE_OBJECT: u32 = 0x08;
/// The `NiScreenGeometryData::ScreenElement` vtable.
const SCREEN_ELEMENT_VTABLE: u32 = 0x0109_f814;

// Typed from 00a6f000
/// The creation function of `NiDefaultAVObjectPalette` (no arguments, by the RTTI of the
/// vtable it stores): a new 0x1c-byte block from `operator new`, null when that fails.
/// Otherwise the object constructor, the palette vtable, at +8 a map (base vtable, 0x25
/// buckets at +0xC, count +0x14 zero, a 0x94-byte bucket table at +0x10 cleared to bucket
/// count × 4 bytes, then the map vtable) and +0x18 zero. Answers the block.
pub fn palette_create(e: &mut Engine) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![0x1cu32]).u32();
    if block == 0 {
        return 0;
    }
    e.call(OBJECT_CONSTRUCT, &args![block]);
    e.mem.set_u32(block, PALETTE_VTABLE);
    e.mem
        .set_u32(block.wrapping_add(8), FIXED_STRING_MAP_BASE_VTABLE);
    e.mem.set_u32(block.wrapping_add(0xc), 0x25);
    e.mem.set_u32(block.wrapping_add(0x14), 0);
    let table = e.call(TABLE_ALLOCATE, &args![0x94u32]).u32();
    let buckets = e.mem.u32(block.wrapping_add(0xc));
    e.mem.set_u32(block.wrapping_add(0x10), table);
    e.call(MEMSET, &args![table, 0u32, buckets.wrapping_mul(4)]);
    e.mem
        .set_u32(block.wrapping_add(8), FIXED_STRING_MAP_VTABLE);
    e.mem.set_u32(block.wrapping_add(0x18), 0);
    block
}

// Typed from 00a6fae0
/// Unnamed in the engine map (`thiscall`, no stack word): stores the vtable `0109cb9c` and
/// continues in `00a5a390` with the same `this`, passing its answer on.
pub fn av_object_construct(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.set_u32(this.addr(), 0x0109_cb9c);
    e.call(AV_OBJECT_TAIL, &args![this]).u32()
}

// Typed from 00a71ce0
/// The creation function of `NiTriStrips` (no arguments, by the RTTI of the vtable it
/// stores): a new 0xc4-byte block, null when that fails; otherwise the
/// [`tri_based_geom_construct`] base and the `NiTriStrips` vtable. Answers the block.
pub fn tri_strips_create(e: &mut Engine) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![0xc4u32]).u32();
    if block == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x00a8_9740,
        tri_based_geom_construct(e, Ptr::new(block))
    );
    e.mem.set_u32(block, TRI_STRIPS_VTABLE);
    block
}

// Typed from 00a744a0
/// The `NiTriShape` default constructor: the `NiTriBasedGeom` constructor
/// ([`tri_based_geom_construct`]), then the class's vtable. Answers `this`.
pub fn tri_shape_construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x00a8_9740, tri_based_geom_construct(e, this));
    e.mem.set_u32(this.addr(), TRI_SHAPE_VTABLE);
    this
}

// Typed from 00a744c0
/// Unnamed in the engine map (Ghidra names it `CopyMembers`): a jump to `00a9b140`,
/// passing on `this`, the clone and the cloning process.
pub fn tri_shape_copy_members(e: &mut Engine, this: Ptr, clone: Ptr, cloning_process: Ptr) {
    e.call(COPY_MEMBERS_TARGET, &args![this, clone, cloning_process]);
}

// Typed from 00a744d0
/// `NiTriShape::CreateObject` (the class's stream factory): a new 0xC4-byte object from the
/// Gamebryo allocator with the [`tri_based_geom_construct`] constructor and the class's
/// vtable; null when the allocation fails.
pub fn tri_shape_create_object(e: &mut Engine) -> Ptr {
    let object = e.call(OPERATOR_NEW, &args![TRI_SHAPE_SIZE]).u32();
    if object == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        FAMILY,
        0x00a8_9740,
        tri_based_geom_construct(e, Ptr::new(object))
    );
    e.mem.set_u32(object, TRI_SHAPE_VTABLE);
    Ptr::new(object)
}

// Typed from 00a75dc0
/// `NiTriStripsData`'s constructor (by the vtable it stores; `RET 0x2c`): the eight geometry
/// words go to the `NiTriBasedGeomData` constructor (`00a8a920`), then the strip lengths, the
/// vtable, the strip count (the low half of its word) and the strip lists. Answers `this`.
#[allow(clippy::too_many_arguments)]
pub fn tri_strips_data_construct(
    e: &mut Engine,
    this: Ptr,
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    a7: u32,
    a8: u32,
    strips: u32,
    strip_lengths: u32,
    strip_lists: u32,
) -> Ptr {
    let base = this.addr();
    let geometry = [a1, a2, a3, a4, a5, a6, a7, a8];
    let mut words = vec![base];
    words.extend_from_slice(&geometry);
    e.call(TRI_BASED_GEOM_DATA_CONSTRUCT, &words);
    e.mem
        .set_u32(base.wrapping_add(STRIP_LENGTHS), strip_lengths);
    e.mem.set_u32(base, TRI_STRIPS_DATA_VTABLE);
    e.mem
        .set_u16(base.wrapping_add(STRIPS), super::low_half(strips));
    e.mem.set_u32(base.wrapping_add(STRIP_LISTS), strip_lists);
    this
}

// Typed from 00a75e20
/// `NiTriStripsData`'s default constructor (by the vtable it stores): the
/// `NiTriBasedGeomData` default constructor, then the strip count (16 bits), the strip
/// lengths and the strip lists cleared and the vtable. Answers `this`.
pub fn tri_strips_data_default(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(TRI_BASED_GEOM_DATA_DEFAULT, &args![base]);
    e.mem.set_u16(base.wrapping_add(STRIPS), 0);
    e.mem.set_u32(base.wrapping_add(STRIP_LENGTHS), 0);
    e.mem.set_u32(base.wrapping_add(STRIP_LISTS), 0);
    e.mem.set_u32(base, TRI_STRIPS_DATA_VTABLE);
    this
}

// Typed from 00a877a0
/// The create function of `NiScreenElements` (a data reference from `00a89fce` points at
/// it): a new 0xc4-byte object, null when the allocation fails; otherwise the base
/// constructor `00a744a0` and the `NiScreenElements` vtable.
pub fn screen_elements_create(e: &mut Engine) -> Ptr {
    let object = e.call(OPERATOR_NEW, &args![SCREEN_ELEMENTS_SIZE]).u32();
    if object == 0 {
        return Ptr::NULL;
    }
    e.call(SCREEN_ELEMENTS_BASE, &args![object]);
    e.mem.set_u32(object, SCREEN_ELEMENTS_VTABLE);
    Ptr::new(object)
}

// Typed from 00a89740
/// `NiTriBasedGeom`'s default constructor: the `NiGeometry` constructor, then the vtable
/// `0109ed94`. Answers `this`.
pub fn tri_based_geom_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(GEOMETRY_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), TRI_BASED_GEOM_VTABLE);
    this
}

// Typed from 00a89760
/// `NiTriBasedGeom`'s destructor body: stores the vtable `0109ed94` and jumps to
/// `NiGeometry::~NiGeometry` (`00a80580`).
pub fn tri_based_geom_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), TRI_BASED_GEOM_VTABLE);
    e.call(GEOMETRY_DESTRUCT, &args![this]);
}

// Typed from 00a8a920
/// The `NiTriBasedGeomData` constructor (`RET 0x20`): the `NiGeometryData` constructor
/// `00a67b20` with the first seven stack words in order, the vtable, and the low half of the
/// eighth word in `m_usTriangles` (+0x40). Answers `this`.
#[allow(clippy::too_many_arguments)]
pub fn tri_based_geom_data_construct(
    e: &mut Engine,
    this: Ptr,
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    a7: u32,
    triangles: u32,
) -> Ptr {
    e.call(
        GEOMETRY_DATA_CONSTRUCT,
        &args![this, a1, a2, a3, a4, a5, a6, a7],
    );
    e.mem.set_u32(this.addr(), TRI_BASED_GEOM_DATA_VTABLE);
    e.mem
        .set_u16(this.addr().wrapping_add(0x40), super::low_half(triangles));
    this
}

// Typed from 00a8a990
/// The `NiTriBasedGeomData` destructor: stores the class vtable, then jumps to the
/// `NiGeometryData` destructor body (`00a67c70`).
pub fn tri_based_geom_data_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), TRI_BASED_GEOM_DATA_VTABLE);
    e.call(GEOMETRY_DATA_DESTRUCT, &args![this]);
}

// Typed from 00a8ff50
/// The `NiScreenGeometryData::ScreenElement` constructor by the vtable it stores: the two
/// 16-bit words at +4 and +6 and the words at +8, +0xc and +0x10 cleared. Answers `this`.
pub fn screen_element_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, SCREEN_ELEMENT_VTABLE);
    e.mem.set_u16(base.wrapping_add(4), 0);
    e.mem.set_u16(base.wrapping_add(6), 0);
    for offset in [8u32, 0xc, 0x10] {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    this
}

// Typed from 00a91fe0
/// The create function of `NiVectorExtraData` (a data reference from `00a8a16c` points at
/// it): a new 0x1c-byte object, null when the allocation fails; otherwise the base
/// constructor `00a7b2e0`, the four floats at +0x18, +0x14, +0x10 and +0x0c cleared and the
/// `NiVectorExtraData` vtable.
pub fn vector_extra_data_create(e: &mut Engine) -> Ptr {
    let object = e.call(OPERATOR_NEW, &args![VECTOR_EXTRA_DATA_SIZE]).u32();
    if object == 0 {
        return Ptr::NULL;
    }
    e.call(VECTOR_EXTRA_DATA_BASE, &args![object]);
    for offset in [0x18u32, 0x14, 0x10, 0x0c] {
        e.mem.set_f32(object.wrapping_add(offset), 0.0);
    }
    e.mem.set_u32(object, VECTOR_EXTRA_DATA_VTABLE);
    Ptr::new(object)
}

// Typed from 00a80fa0
/// The `NiCollisionObject` default constructor: runs the `NiObject` constructor, stores
/// the class's vtable and clears the scene object. Returns `this`.
pub fn collision_object_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(NI_OBJECT_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), COLLISION_OBJECT_VTABLE);
    e.mem.set_u32(this.addr().wrapping_add(SCENE_OBJECT), 0);
    this
}

// Typed from 00a80fc0
/// The `NiCollisionObject` destructor body: stores the class's vtable and continues into
/// the `NiObject` destructor body (a tail jump).
pub fn collision_object_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), COLLISION_OBJECT_VTABLE);
    e.call(NI_OBJECT_DESTRUCT, &args![this]);
}
