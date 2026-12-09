//! `fallout shared/havok/cellmopp`: `CellMopp`, the object that builds a cell's collision
//! shapes. `Create` turns a list of scene-graph objects into rigid bodies sharing a heightfield
//! BV-tree shape and keeps the bodies in the array at +8; the rest are the array's teardown, the
//! shape's constructors and small packers.
//!
//! `CellMopp`'s vtable `0104dab4` is confirmed by its RTTI; the rigid-body cinfo is the Xbox
//! PDB's 0xE0-byte `bhkRigidBodyCinfo`, the array at +8 an `NiTArray` of `NiPointer`s.
//!
//! **Threads.** The cell's shapes are built and torn down on the main thread:
//! `Threads::Main`. **Floats.** Main-thread code: plain `f32`, with the x87 quieting the
//! translation does at each load (`x87_quiet_bits`), since a `FLD`/`FSTP` pair only quiets a
//! signalling NaN here.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;
use crate::dispatch;

/// `CellMopp`'s vtable (RTTI name `.?AVCellMopp@@`).
const CELL_MOPP_VTABLE: u32 = 0x0104_dab4;
/// `bhkTriSampledHeightFieldBvTreeShape`'s vtable (RTTI name confirmed).
const TRI_SAMPLED_SHAPE_VTABLE: u32 = 0x0104_dac4;
/// `bhkBvTreeShape`'s vtable (RTTI name confirmed).
const BV_TREE_SHAPE_VTABLE: u32 = 0x0104_dbac;
/// Instance counters: `CellMopp`'s (its destructor decrements it), and those the `bhkBvTreeShape`
/// and `bhkTriSampledHeightFieldBvTreeShape` constructors increment.
const CELL_MOPP_COUNT: u32 = 0x011c_c1c8;
const BV_TREE_SHAPE_COUNT: u32 = 0x0126_82cc;
const TRI_SAMPLED_SHAPE_COUNT: u32 = 0x0126_834c;
/// The `NiRTTI` records returned by the two `GetRTTI` functions.
const BV_TREE_SHAPE_RTTI: u32 = 0x0126_82d0;
const TRI_SAMPLED_SHAPE_RTTI: u32 = 0x0126_8350;
/// A setting object whose word at +4 `Create` reads as a `float`; the getter `00403e20` returns
/// the address of that word (of a static zero for a null object).
const SETTING_OBJECT: u32 = 0x011c_c1d8;
const SETTING_VALUE_ADDRESS: u32 = 0x0040_3e20;
/// The `float` at `0101e704`, which `Create` scales (`004a3e90`) to build the extents vector.
const EXTENT_BASE: u32 = 0x0101_e704;
/// Rigid-body cinfo (`bhkRigidBodyCinfo`, 0xE0 bytes in the Xbox PDB): constructor, destructor,
/// and the setters `Create` calls.
const CINFO_CONSTRUCT: u32 = 0x00c8_f510;
const CINFO_DESTRUCT: u32 = 0x0056_d730;
const CINFO_SET_FIRST_FLOAT: u32 = 0x0050_7610;
const CINFO_SET_SMALL_INTEGER: u32 = 0x0056_d360;
const CINFO_SET_SECOND_FLOAT: u32 = 0x0050_76c0;
const CINFO_SET_PACKED_WORD: u32 = 0x0056_f0f0;
/// `bhkRigidBody::bhkRigidBody` (engine map), takes the cinfo.
const RIGID_BODY_CONSTRUCT: u32 = 0x0056_d380;
/// `bhkWorldObject::SetAVObject` (engine map): `(this, avObject, word)`.
const SET_AV_OBJECT: u32 = 0x00c8_5c10;
/// The word `Create` passes as the second argument of `SetAVObject`.
const SET_AV_OBJECT_ARGUMENT: u32 = 0x011f_4a20;
/// `bhkTriSampledHeightFieldBvTreeShape::Init` (engine map).
const TRI_SAMPLED_SHAPE_INIT: u32 = 0x00cb_0820;
/// `bhkRefObject::bhkRefObject` (engine map).
const REF_OBJECT_CONSTRUCT: u32 = 0x0056_e6f0;
/// `bhkBvTreeShape::~bhkBvTreeShape` and the derived destructor (engine map).
const BV_TREE_SHAPE_DESTRUCT: u32 = 0x00ca_4da0;
const TRI_SAMPLED_SHAPE_DESTRUCT: u32 = 0x00ca_ff80;
/// The allocator: `operator new(size)` and `operator delete(block, size)`.
const ALLOCATE: u32 = 0x00aa_13e0;
const FREE: u32 = 0x00aa_1460;
/// Smart-pointer helpers: store a pointer (`00633c90`; it adds a reference when the pointer is not
/// null) and release it (`0045cec0`).
const SMART_POINTER_SET: u32 = 0x0063_3c90;
const SMART_POINTER_RELEASE: u32 = 0x0045_cec0;
/// The `float` at `011c582c` times a `float` argument, result in `ST0`.
const SCALE_FLOAT: u32 = 0x004a_3e90;
/// Stores four `float`s at `this[0..4]`; the arguments are in memory order.
const SET_VECTOR4: u32 = 0x004b_4d50;
/// Heightfield cinfo helpers: the constructor of the 0x10-byte object `Init` takes, and the
/// routine that works out the minimum and maximum height of the extents object.
const SHAPE_CINFO_CONSTRUCT: u32 = 0x0062_2490;
const EXTENTS_UPDATE_RANGE: u32 = 0x00ca_fef0;
/// `00559450(this + 0xb8)` then `007af430`: the form the object refers to.
const GET_OBJECT_FORM: u32 = 0x0049_ec60;
/// `00622470`: nonzero when the array at `this + 8` has entries.
const HAS_ENTRIES: u32 = 0x0062_2470;
/// Array helpers: element count (`009938b0`, the `u16` at +0xc), element at an index
/// (`00877a30`), the owner's body remover (`005380d0`) and the array's `RemoveAll`.
const LIST_COUNT: u32 = 0x0099_38b0;
const REMOVE_BODY: u32 = 0x0053_80d0;
const LIST_REMOVE_ALL: u32 = 0x004d_ffa0;
/// Base destructor called last by the `CellMopp` destructor.
const BASE_DESTRUCT: u32 = 0x0049_6910;
/// Destructor of the array object at +8.
const LIST_DESTRUCT: u32 = 0x0062_2780;
/// Array insert used by `fn_006227b0`.
const LIST_SET_AT: u32 = 0x0062_28e0;
/// `00621480`: what the owner lookup returns for the first body's +0x94 value.
const OWNER_LOOKUP: u32 = 0x0062_1480;
/// `bhkBvTreeShape::FindShapeCollection` target.
const FIND_SHAPE_COLLECTION: u32 = 0x0057_7190;

// Typed from 00621d90
/// `CellMopp::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor body and, when bit 0
/// of `flags` is set, frees the 0x18-byte object. Returns `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0062_1dc0, destructor_body(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this, 0x18u32]);
    }
    this
}

// Typed from 00621dc0
/// The `CellMopp` destructor body: restores its vtable, decrements the global instance counter,
/// destroys the rigid bodies and the list at +8, then runs the base destructor. The FS:[0]
/// exception-unwinding frame is not modelled.
pub fn destructor_body(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), CELL_MOPP_VTABLE);
    let count = e.mem.u32(CELL_MOPP_COUNT);
    e.mem.set_u32(CELL_MOPP_COUNT, count.wrapping_sub(1));
    typed_call!(FAMILY, 0x0062_1e60, remove_bodies_and_clear(e, this));
    typed_call!(FAMILY, 0x0062_1e40, list_destructor(e, this.byte_add(8)));
    e.call(BASE_DESTRUCT, &args![this]);
}

// Typed from 00621e40
/// Runs the destructor of the array object at +8 (`00622780`: it sets vtable `0104dc94` and
/// frees the buffer at +4).
pub fn list_destructor(e: &mut Engine, this: Ptr) {
    e.call(LIST_DESTRUCT, &args![this]);
}

// Typed from 00621e60
/// Removes the bodies from the owner (`fn_00621e80`), then empties the array at +8
/// (`RemoveAll`).
pub fn remove_bodies_and_clear(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x0062_1e80, remove_bodies(e, this));
    e.call(LIST_REMOVE_ALL, &args![this.byte_add(8)]);
}

// Typed from 00621e80
/// For each entry of the array at +8, takes the pointer the entry holds and, when it is not
/// null, hands it to the owner found by `fn_00621ef0` (`005380d0`). Does nothing when there is
/// no owner.
pub fn remove_bodies(e: &mut Engine, this: Ptr) {
    let owner = typed_call!(FAMILY, 0x0062_1ef0, owner_of_bodies(e, this));
    if owner == 0 {
        return;
    }
    let list = this.byte_add(8);
    let mut index = 0u32;
    loop {
        let count = e.call(LIST_COUNT, &args![list]).u32();
        if index >= count {
            break;
        }
        let entry = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, list, index)
        );
        let body = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
        if body != 0 {
            e.call(REMOVE_BODY, &args![owner, body]);
        }
        index += 1;
    }
}

// Typed from 00621ef0
/// The owner of the bodies: 0 when the array at +8 is empty or its first entry holds nothing;
/// otherwise `00621480` applied to what the first body's virtual function at +0x94 returns.
pub fn owner_of_bodies(e: &mut Engine, this: Ptr) -> u32 {
    let list = this.byte_add(8);
    if e.call(LIST_COUNT, &args![list]).u32() == 0 {
        return 0;
    }
    let first = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, list, 0u32)
    );
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, first)) == 0 {
        return 0;
    }
    let first = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, list, 0u32)
    );
    let body = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, first));
    let value = e.vcall(body, 0x94, &args![]).u32();
    e.call(OWNER_LOOKUP, &args![value]).u32()
}

// Typed from 00621f60
/// `CellMopp::Create` (Xbox PDB): returns false when the array at +8 already has entries
/// (`00622470`). Otherwise, when `av_objects` is not null, constructs one rigid-body cinfo and,
/// for each non-null entry of the `count`-element array `av_objects`, builds a
/// `bhkTriSampledHeightField BvTreeShape` from a 0x11 by 0x11 sample grid (extents from
/// `004a3e90`, scale `scale`), makes a `bhkRigidBody` from the cinfo carrying that shape,
/// attaches the entry to the body (`bhkWorldObject::SetAVObject`) and stores the body in the
/// array at +8 (`fn_006227b0`); the cinfo is destroyed after the loop. Returns true. The FS:[0]
/// exception frame and the /GS cookie check are not modelled.
pub fn cell_mopp_create(
    e: &mut Engine,
    this: Ptr,
    av_objects: u32,
    count: u32,
    scale: f32,
) -> bool {
    if e.call(HAS_ENTRIES, &args![this]).bool() {
        return false;
    }
    if av_objects == 0 {
        return true;
    }
    // The game's stack frame: `EBP` is `frame + 0x190`; the objects sit at their EBP-relative
    // offsets.
    e.with_stack(0x190, |e, frame| {
        let ebp = frame.addr().wrapping_add(0x190);
        let cinfo = ebp.wrapping_sub(0x100);
        let color_word = ebp.wrapping_sub(0x104);
        let shape_cinfo = ebp.wrapping_sub(0x160);
        let extents = ebp.wrapping_sub(0x150);
        let shape_pointer = ebp.wrapping_sub(0x170);
        let body_pointer = ebp.wrapping_sub(0x184);

        e.call(CINFO_CONSTRUCT, &args![cinfo]);
        e.call(CINFO_SET_FIRST_FLOAT, &args![cinfo, 0.0f32]);
        e.call(CINFO_SET_SMALL_INTEGER, &args![cinfo, 5u32]);
        let lookup = e.call(SETTING_VALUE_ADDRESS, &args![SETTING_OBJECT]).u32();
        let lookup_value = x87_quiet_bits(e.mem.u32(lookup));
        e.call(CINFO_SET_SECOND_FLOAT, &args![cinfo, lookup_value]);
        typed_call!(
            FAMILY,
            0x0062_2290,
            pack3(e, Ptr::new(color_word), 0x11, 1, 0)
        );
        let color = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, color_word));
        e.call(CINFO_SET_PACKED_WORD, &args![cinfo, color]);

        for index in 0..count {
            let object = e.mem.u32(av_objects.wrapping_add(index.wrapping_mul(4)));
            if object == 0 {
                continue;
            }
            e.call(SHAPE_CINFO_CONSTRUCT, &args![shape_cinfo]);
            e.mem.set_u32(ebp.wrapping_sub(0x13c), 0x11);
            e.mem.set_u32(ebp.wrapping_sub(0x140), 0x11);
            let base = x87_quiet_bits(e.mem.u32(EXTENT_BASE));
            let first = e.call(SCALE_FLOAT, &args![base]).f32();
            let second = e.call(SCALE_FLOAT, &args![1.0f32]).f32();
            let third = e.call(SCALE_FLOAT, &args![base]).f32();
            e.call(SET_VECTOR4, &args![extents, third, second, first, 0.0f32]);
            let form = e.call(GET_OBJECT_FORM, &args![object]).u32();
            e.mem.set_u32(ebp.wrapping_sub(0x120), form);
            e.mem
                .set_u32(ebp.wrapping_sub(0x11c), x87_quiet_bits(scale.to_bits()));
            e.call(EXTENTS_UPDATE_RANGE, &args![extents]);

            let shape_memory = e.call(ALLOCATE, &args![0x14u32]).u32();
            let shape = if shape_memory == 0 {
                0
            } else {
                typed_call!(
                    FAMILY,
                    0x0062_2310,
                    tri_sampled_height_field_bv_tree_shape_construct(
                        e,
                        Ptr::new(shape_memory),
                        shape_cinfo,
                    )
                )
                .addr()
            };
            e.call(SMART_POINTER_SET, &args![shape_pointer, shape]);
            let held_shape =
                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, shape_pointer));
            let shape_id = typed_call!(
                dispatch::FAMILY,
                0x0062_0b80,
                dispatch::scene::word_8(e, held_shape)
            );
            typed_call!(
                FAMILY,
                0x0062_22f0,
                set_shape_words(e, Ptr::new(cinfo), shape_id)
            );

            let body_memory = e.call(ALLOCATE, &args![0x1cu32]).u32();
            let body = if body_memory == 0 {
                0
            } else {
                e.call(RIGID_BODY_CONSTRUCT, &args![body_memory, cinfo])
                    .u32()
            };
            e.call(SET_AV_OBJECT, &args![body, object, SET_AV_OBJECT_ARGUMENT]);
            e.call(SMART_POINTER_SET, &args![body_pointer, body]);
            let list = this.byte_add(8);
            typed_call!(FAMILY, 0x0062_27b0, list_push(e, list, body_pointer));
            e.call(SMART_POINTER_RELEASE, &args![body_pointer]);
            e.call(SMART_POINTER_RELEASE, &args![shape_pointer]);
        }
        e.call(CINFO_DESTRUCT, &args![cinfo]);
    });
    true
}

// Typed from 00622290
/// Packs three bytes' worth of values into the word at `this` (see `pack3_body`) and returns
/// `this`.
pub fn pack3(e: &mut Engine, this: Ptr, low: u32, middle: u32, high: u32) -> Ptr {
    typed_call!(FAMILY, 0x0062_22c0, pack3_body(e, this, low, middle, high));
    this
}

// Typed from 006222c0
/// Stores `(middle << 16) | (high << 8) | low` at `this`, the argument order being the stack order
/// of the call.
pub fn pack3_body(e: &mut Engine, this: Ptr, low: u32, middle: u32, high: u32) {
    e.mem
        .set_u32(this.addr(), (middle << 16) | (high << 8) | low);
}

// Typed from 006222f0
/// Stores `value` at +4 and at +0x24 of a rigid-body cinfo (the Xbox PDB's `bhkRigidBodyCinfo`
/// has `m_shape` at +4 and the Havok cinfo's shape at +0x24, the shape pointer written to both).
pub fn set_shape_words(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr().wrapping_add(4), value);
    e.mem.set_u32(this.addr().wrapping_add(0x24), value);
}

// Typed from 00622310
/// `bhkTriSampledHeightFieldBvTreeShape::bhkTriSampledHeightFieldBvTreeShape` (Xbox PDB): the
/// `bhkBvTreeShape` base constructor, the derived vtable, `Init(cinfo)` and the instance
/// counter. Returns `this`. The FS:[0] exception frame is not modelled.
pub fn tri_sampled_height_field_bv_tree_shape_construct(
    e: &mut Engine,
    this: Ptr,
    cinfo: u32,
) -> Ptr {
    typed_call!(FAMILY, 0x0062_2390, bv_tree_shape_construct(e, this));
    e.mem.set_u32(this.addr(), TRI_SAMPLED_SHAPE_VTABLE);
    e.call(TRI_SAMPLED_SHAPE_INIT, &args![this, cinfo]);
    let count = e.mem.u32(TRI_SAMPLED_SHAPE_COUNT);
    e.mem
        .set_u32(TRI_SAMPLED_SHAPE_COUNT, count.wrapping_add(1));
    this
}

// Typed from 00622390
/// The `bhkBvTreeShape` constructor (vtable `0104dbac`, RTTI confirmed): the `bhkRefObject`
/// constructor, the vtable and the instance counter. Returns `this`.
pub fn bv_tree_shape_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(REF_OBJECT_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), BV_TREE_SHAPE_VTABLE);
    let count = e.mem.u32(BV_TREE_SHAPE_COUNT);
    e.mem.set_u32(BV_TREE_SHAPE_COUNT, count.wrapping_add(1));
    this
}

// Typed from 006223c0
/// `bhkBvTreeShape::GetRTTI` (Xbox PDB): the class's `NiRTTI` record.
pub fn bv_tree_shape_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    BV_TREE_SHAPE_RTTI
}

// Typed from 006223d0
/// `bhkBvTreeShape::FindShapeCollection` (Xbox PDB): forwards to `00577190` and returns its
/// result.
pub fn bv_tree_shape_find_shape_collection(e: &mut Engine, this: Ptr) -> u32 {
    e.call(FIND_SHAPE_COLLECTION, &args![this]).u32()
}

// Typed from 006223f0
/// `bhkBvTreeShape::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor and, when bit 0
/// of `flags` is set, frees the 0x14-byte object. Returns `this`.
pub fn bv_tree_shape_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(BV_TREE_SHAPE_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(FREE, &args![this, 0x14u32]);
    }
    this
}

// Typed from 00622420
/// `bhkTriSampledHeightFieldBvTreeShape::GetRTTI` (Xbox PDB): the class's `NiRTTI` record.
pub fn tri_sampled_height_field_bv_tree_shape_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    TRI_SAMPLED_SHAPE_RTTI
}

// Typed from 00622440
/// `bhkTriSampledHeightFieldBvTreeShape::_scalar_deleting_destructor_` (Xbox PDB): runs the
/// destructor and, when bit 0 of `flags` is set, frees the 0x14-byte object. Returns `this`.
pub fn tri_sampled_height_field_bv_tree_shape_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.call(TRI_SAMPLED_SHAPE_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(FREE, &args![this, 0x14u32]);
    }
    this
}

// Typed from 006227b0
/// Calls `006228e0(this, index, value)` with the `u16` at `this + 0xa` as the index (`006228e0`
/// makes room when the `u16` at +8 is not above the index, then stores `value` through
/// `00622920`) and returns its result.
pub fn list_push(e: &mut Engine, this: Ptr, value: u32) -> u32 {
    let index = u32::from(e.mem.u16(this.addr().wrapping_add(0xa)));
    e.call(LIST_SET_AT, &args![this, index, value]).u32()
}
