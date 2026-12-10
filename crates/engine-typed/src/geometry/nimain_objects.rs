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

/// `00a68d40`: the member copy of the base class (`thiscall`: clone, cloning process).
const BASE_COPY_MEMBERS: u32 = 0x00a6_8d40;

// Typed from 00a71ec0
/// A light's member copy (`thiscall`, clone and cloning process): the base class's member
/// copy (`00a68d40`), then the float at +0xC4 through the x87 stack (`FLD`/`FSTP`, a
/// signalling NaN comes out quiet) and the words +0xC8 to +0xE8 as they are.
pub fn light_copy_members(e: &mut Engine, this: Ptr, clone: Ptr, cloning: Ptr) {
    e.call(BASE_COPY_MEMBERS, &args![this, clone, cloning]);
    let source = this.addr();
    let target = clone.addr();
    let first = engine_core::x87::x87_quiet_bits(e.mem.u32(source + 0xc4));
    e.mem.set_u32(target + 0xc4, first);
    for offset in (0xc8..=0xe8).step_by(4) {
        let word = e.mem.u32(source + offset);
        e.mem.set_u32(target + offset, word);
    }
}

/// The `NiLight` constructor (`00a71f60`, thiscall), the `NiPointLight` vtable and size.
const NI_LIGHT_CONSTRUCT: u32 = 0x00a7_1f60;
const NI_POINT_LIGHT_VTABLE: u32 = 0x0109_dd0c;
const NI_POINT_LIGHT_SIZE: u32 = 0xfc;
/// The JIP seam that sizes the light (`0xA7D6E2`, asked while JIP is installed).
const POINT_LIGHT_SIZE_SEAM: u32 = 0x00a7_d6e2;

/// The size the create function allocates at: 0xFC, or the JIP seam's answer while JIP is
/// installed.
fn point_light_size(e: &mut Engine) -> u32 {
    if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
        e.site(POINT_LIGHT_SIZE_SEAM, &[])
            .unwrap_or(NI_POINT_LIGHT_SIZE)
    } else {
        NI_POINT_LIGHT_SIZE
    }
}

// Typed from 00a7d670
/// The `NiPointLight` constructor: the `NiLight` base (`00a71f60`), the attenuations
/// `m_fAtten0` (+0xF0) 0.0, `m_fAtten1` (+0xF4) 1.0 and `m_fAtten2` (+0xF8) 0.0, the class
/// vtable and 2 in the byte at +0x9D. Returns `this`.
pub fn point_light_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    e.call(NI_LIGHT_CONSTRUCT, &args![this]);
    e.mem.set_f32(t + 0xf0, 0.0);
    e.mem.set_u32(t, NI_POINT_LIGHT_VTABLE);
    e.mem.set_u8(t + 0x9d, 2);
    e.mem.set_f32(t + 0xf4, 1.0);
    e.mem.set_f32(t + 0xf8, 0.0);
    this
}

// Typed from 00a7d6e0
/// The `NiPointLight` create function: allocates at [`point_light_size`] and runs the
/// constructor's body on the block (inlined in the exe), or returns null when the
/// allocation fails.
pub fn point_light_create(e: &mut Engine) -> Ptr {
    let size = point_light_size(e);
    let block = e.call(OPERATOR_NEW, &args![size]).u32();
    if block == 0 {
        return Ptr::new(0);
    }
    point_light_construct(e, Ptr::new(block))
}

// Typed from 00a7d6a0
/// The `NiPointLight` member copy (`thiscall`, clone and cloning process, `RET 8`): the
/// light base's copy (`00a71ec0`), then the three attenuations (+0xF0, +0xF4, +0xF8)
/// copied into the clone with `FLD`/`FSTP`, which quiets a signalling NaN.
pub fn point_light_copy_members(e: &mut Engine, this: Ptr, clone: Ptr, cloning_process: Ptr) {
    typed_call!(
        FAMILY,
        0x00a7_1ec0,
        light_copy_members(e, this, clone, cloning_process)
    );
    for offset in [0xf0u32, 0xf4, 0xf8] {
        let value = engine_core::x87::x87_quiet_bits(e.mem.u32(this.addr() + offset));
        e.mem.set_u32(clone.addr() + offset, value);
    }
}

/// `011f5ae8`: the pointer `00a81520` stores the object it builds in.
const SHADE_PROPERTY_SLOT: u32 = 0x011f_5ae8;
/// `00a5c200`: the `NiObject` base constructor the shade property runs.
const OBJECT_BASE_CONSTRUCTOR: u32 = 0x00a5_c200;
/// Import slot of `InterlockedDecrement` and `InterlockedIncrement`.
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

// Typed from 00a81520
/// Builds a 0x20-byte object (allocation `00aa13e0`, base constructor `00a5c200`, vtable
/// `0109e274`, the word at `+0x1c` set to -1, the 16-bit word at `+0x18` to 1) and stores
/// it, counted, in `011f5ae8`, releasing the object held there before. A failed allocation
/// stores null.
pub fn shade_property_build(e: &mut Engine) {
    let block = e.call(OPERATOR_NEW, &args![0x20u32]).u32();
    let object = if block == 0 {
        0
    } else {
        e.call(OBJECT_BASE_CONSTRUCTOR, &args![block]);
        e.mem.set_u32(block, 0x0109_e274);
        e.mem.set_u32(block + 0x1c, 0xffff_ffff);
        e.mem.set_u16(block + 0x18, 1);
        block
    };
    let old = e.mem.u32(SHADE_PROPERTY_SLOT);
    if old != object {
        if old != 0 && e.call(INTERLOCKED_DECREMENT, &args![old + 4]).u32() == 0 {
            e.vcall(old, 4, &args![]);
        }
        e.mem.set_u32(SHADE_PROPERTY_SLOT, object);
        if object != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![object + 4]);
        }
    }
}

// Typed from 00a81590
/// Releases the object that `00a81520` stores in `011f5ae8`: when it is not null, drops one
/// reference (`InterlockedDecrement` of the count at +4; at zero it calls the object's
/// vtable slot +4) and clears the pointer.
pub fn shade_property_release(e: &mut Engine) {
    let object = e.mem.u32(SHADE_PROPERTY_SLOT);
    if object != 0 {
        let count = e
            .call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
            .u32();
        if count == 0 {
            e.vcall(object, 4, &args![]);
        }
        e.mem.set_u32(SHADE_PROPERTY_SLOT, 0);
    }
}

// Typed from 00a814e0
/// The creation function of `NiShadeProperty` (its vtable `0109e274` names the class): a new
/// 0x20-byte object (allocation `00aa13e0`, base constructor `00a5c200`, the 16-bit flags at
/// +0x18 set to 1, the vtable, the word at +0x1c set to -1), or null when the allocation
/// fails.
pub fn shade_property_create(e: &mut Engine) -> Ptr {
    let block = e.call(OPERATOR_NEW, &args![0x20u32]).u32();
    if block == 0 {
        return Ptr::new(0);
    }
    e.call(OBJECT_BASE_CONSTRUCTOR, &args![block]);
    e.mem.set_u16(block + 0x18, 1);
    e.mem.set_u32(block, 0x0109_e274);
    e.mem.set_u32(block + 0x1c, 0xffff_ffff);
    Ptr::new(block)
}

/// The `NiSkinPartition::Partition` vtable.
const PARTITION_VTABLE: u32 = 0x0109_e470;

// Typed from 00a81ba0
/// The `NiSkinPartition::Partition` constructor: the vtable, the six array pointers (+4 to
/// +0x18), the strip count (+0x22) and the renderer data (+0x28) cleared; the other counts
/// are left. Returns `this`.
pub fn partition_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, PARTITION_VTABLE);
    for offset in [4u32, 8, 0xc, 0x10, 0x14, 0x18] {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_u16(base + 0x22, 0);
    e.mem.set_u32(base + 0x28, 0);
    this
}

// Typed from 00a81bd0
/// The `NiSkinPartition::Partition` destructor body: the vtable, then the six arrays (+4 to
/// +0x18) freed with `NiFree`.
pub fn partition_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let first = e.mem.u32(base + 4);
    e.mem.set_u32(base, PARTITION_VTABLE);
    e.call(NI_FREE_BLOCK, &args![first]);
    for offset in [8u32, 0xc, 0x10, 0x14, 0x18] {
        let block = e.mem.u32(base + offset);
        e.call(NI_FREE_BLOCK, &args![block]);
    }
}

/// `NiFree` (`00aa10f0`, cdecl, the block).
const NI_FREE_BLOCK: u32 = 0x00aa_10f0;

// Typed from 00a81b30
/// A sort comparison on the float at +4 of each, highest first: -1 when the first is
/// greater, 1 when it is smaller, 0 when they are equal or either is a NaN. The floats are
/// copied into the argument words first (`FLD`/`FSTP`, quieting a signalling NaN) and
/// compared with `FCOM`.
pub fn compare_floats(e: &mut Engine, first: Ptr, second: Ptr) -> i32 {
    let a = engine_core::x87::x87_load32(engine_core::x87::x87_quiet_bits(
        e.mem.u32(first.addr() + 4),
    ));
    let b = engine_core::x87::x87_load32(engine_core::x87::x87_quiet_bits(
        e.mem.u32(second.addr() + 4),
    ));
    if b < a {
        -1
    } else if b > a {
        1
    } else {
        0
    }
}

// Typed from 00a81b80
/// A sort comparison on the 16-bit word at +0 of each, lowest first: -1 when the second is
/// greater, 1 when it is smaller, 0 when equal.
pub fn compare_halfwords(e: &mut Engine, first: Ptr, second: Ptr) -> i32 {
    let a = e.mem.u16(first.addr());
    let b = e.mem.u16(second.addr());
    match b.cmp(&a) {
        std::cmp::Ordering::Greater => -1,
        std::cmp::Ordering::Less => 1,
        std::cmp::Ordering::Equal => 0,
    }
}

/// `NiMatrix3::SaveBinary` (`00a59a90`) and the three-float save (`00a69780`).
const MATRIX_SAVE_BINARY: u32 = 0x00a5_9a90;
const THREE_FLOATS_SAVE_BINARY: u32 = 0x00a6_9780;

// Typed from 00a86cd0
/// A transform's stream save (`thiscall`, the stream; `RET 4`): the rotation matrix at +0
/// (`00a59a90`), the three floats at +0x24 (`00a69780`), then the 4-byte scale at +0x30
/// through the stream output's write function (position +4 advanced by its answer), the
/// byte count in the stream argument's own word.
pub fn transform_save(e: &mut Engine, this: Ptr, stream: Ptr) {
    let this = this.addr();
    e.call(MATRIX_SAVE_BINARY, &args![this, stream]);
    e.call(THREE_FLOATS_SAVE_BINARY, &args![this + 0x24, stream]);
    e.with_stack(4, |e, count| {
        let count = count.addr();
        e.mem.set_u32(count, stream.addr());
        let output = e.mem.u32(stream.addr() + 0x250);
        let write = e.mem.u32(output + 0xc);
        e.mem.set_u32(count, 4);
        let done = e
            .call(write, &args![output, this + 0x30, 4u32, count, 1u32])
            .u32();
        let position = e.mem.u32(output + 4).wrapping_add(done);
        e.mem.set_u32(output + 4, position);
    });
}

/// `NiFrustumPlanes::Set` (`00a74e10`).
const FRUSTUM_PLANES_SET: u32 = 0x00a7_4e10;

// Typed from 00a755d0
/// `NiFrustumPlanes::Set` on `this` with the object's +0xDC and +0x68.
pub fn frustum_planes_set(e: &mut Engine, this: Ptr, object: Ptr) {
    let object = object.addr();
    e.call(
        FRUSTUM_PLANES_SET,
        &args![this, object.wrapping_add(0xdc), object.wrapping_add(0x68)],
    );
}
