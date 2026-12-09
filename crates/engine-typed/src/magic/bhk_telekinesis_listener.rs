//! `bhkTelekinesisListener` (the Xbox PDB unit `fallout shared/magic/bhktelekinesislistener`,
//! translated in `bhktelekinesislistener.rs`), native: the listener's finish (restoring the body's
//! filter and the fade node's LOD mult type), the walk that finishes every listener in an array,
//! and the array's lazy creation.
//!
//! **Native.** Calls into this family go through `typed_call!`; the reference's vtable, the body,
//! the RTTI cast, the array and the allocator stay by address.
//!
//! **Floats.** None.

use super::FAMILY;
use crate::image;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

image! {
    /// `bhkTelekinesisListener` (Xbox PDB), 0x1c bytes: three listener bases (vtables at
    /// +0, +4, +8), then the fields below.
    pub struct BhkTelekinesisListener / BhkTelekinesisListenerImage: 0x1c {
        0x00 padding_00: [u8; 0xc],
        0x0c pRef: u32,
        0x10 pBody: u32,
        0x14 DefaultFilter: u32,
        0x18 bCanFinish: u8,
        0x19 padding_19: [u8; 3],
    }
}

/// `__RTDynamicCast` (`00ec43fb`, cdecl: object, vfDelta, source type, target type, isReference).
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// `NiAVObject`'s RTTI type descriptor (`.?AVNiAVObject@@`).
const NI_AV_OBJECT_TYPE: u32 = 0x0118_6044;
/// `BSFadeNode`'s RTTI type descriptor (`.?AVBSFadeNode@@`).
const BS_FADE_NODE_TYPE: u32 = 0x0119_ba28;
/// `hkpEntityActivationListener`'s RTTI type descriptor (`.?AVhkpEntityActivationListener@@`).
const HKP_ENTITY_ACTIVATION_LISTENER_TYPE: u32 = 0x0119_d900;
/// `bhkTelekinesisListener`'s RTTI type descriptor (`.?AVbhkTelekinesisListener@@`).
const BHK_TELEKINESIS_LISTENER_TYPE: u32 = 0x011a_0eac;
/// `BSFadeNode::SetLODMultType` (`00b4dec0`, thiscall: one word).
const BS_FADE_NODE_SET_LOD_MULT_TYPE: u32 = 0x00b4_dec0;
/// `00626cb0` (thiscall on the body: the filter word; unnamed).
const BODY_SET_FILTER: u32 = 0x0062_6cb0;
/// `00807cb0` (cdecl: the listener, one word; unnamed).
const FINISH_HELPER: u32 = 0x0080_7cb0;
/// `004ae750` (thiscall, returns a pointer; the map's name `bhkCharacterProxy::operatorP`
/// may come from folded code).
const OWNER: u32 = 0x004a_e750;
/// `0096a350` (thiscall on the listener array, returns its count; unnamed).
const ARRAY_COUNT: u32 = 0x0096_a350;
/// `00629ab0` (thiscall on the listener array: index; returns the address of the element).
const ARRAY_ELEMENT: u32 = 0x0062_9ab0;
/// `00807bf0` (cdecl: size; an allocator).
const ALLOCATE: u32 = 0x0080_7bf0;
/// `00807c50` (thiscall on a new 0x10-byte block; unnamed constructor).
const CONSTRUCTOR: u32 = 0x0080_7c50;

// Typed from 00807a10
/// `bhkTelekinesisListener::Finish` (Xbox PDB): with a reference, its slot +0x1d0 object,
/// when it is a `BSFadeNode` (`__RTDynamicCast` from `NiAVObject`), gets LOD mult type 2;
/// the body gets the default filter back (`00626cb0`); `00807cb0` runs with `this` and
/// `argument`; then the listener destroys itself (slot +0xc with 1; skipped for null).
pub fn bhk_telekinesis_listener_finish(
    e: &mut Engine,
    this: Ptr<BhkTelekinesisListener>,
    argument: u32,
) {
    let reference = e.get(this, BhkTelekinesisListener::pRef);
    if reference != 0 {
        let reference = e.get(this, BhkTelekinesisListener::pRef);
        let object = e.vcall(reference, 0x1d0, &[]).u32();
        let node = e
            .call(
                RT_DYNAMIC_CAST,
                &args![object, 0u32, NI_AV_OBJECT_TYPE, BS_FADE_NODE_TYPE, 0u32],
            )
            .u32();
        if node != 0 {
            e.call(BS_FADE_NODE_SET_LOD_MULT_TYPE, &args![node, 2u32]);
        }
    }
    let filter = e.get(this, BhkTelekinesisListener::DefaultFilter);
    let body = e.get(this, BhkTelekinesisListener::pBody);
    e.call(BODY_SET_FILTER, &args![body, filter]);
    e.call(FINISH_HELPER, &args![this, argument]);
    if this.addr() != 0 {
        e.vcall(this.addr(), 0xc, &args![1u32]);
    }
}

// Typed from 00807ac0
/// `bhkTelekinesisListener::RemoveTelekinesisListeners` (Xbox PDB, cdecl: one word): walks
/// the listener array of the object `004ae750` gives for `argument` (`00807b50`; its
/// count `0096a350` read again each step). Each element that is a `bhkTelekinesisListener`
/// (`__RTDynamicCast` from `hkpEntityActivationListener`) is finished (`Finish` with that
/// object); the index then goes back to 0 and the step makes it 1.
pub fn bhk_telekinesis_listener_remove_telekinesis_listeners(e: &mut Engine, argument: u32) {
    let owner = e.call(OWNER, &args![argument]).u32();
    let mut index = 0i32;
    loop {
        let array = typed_call!(FAMILY, 0x0080_7b50, fn_00807b50(e, owner));
        if index >= e.call(ARRAY_COUNT, &args![array]).i32() {
            break;
        }
        let array = typed_call!(FAMILY, 0x0080_7b50, fn_00807b50(e, owner));
        let slot = e.call(ARRAY_ELEMENT, &args![array, index]).u32();
        let element = e.mem.u32(slot);
        let listener = e
            .call(
                RT_DYNAMIC_CAST,
                &args![
                    element,
                    0u32,
                    HKP_ENTITY_ACTIVATION_LISTENER_TYPE,
                    BHK_TELEKINESIS_LISTENER_TYPE,
                    0u32
                ],
            )
            .u32();
        if listener != 0 {
            typed_call!(
                FAMILY,
                0x0080_7a10,
                bhk_telekinesis_listener_finish(e, Ptr::new(listener), owner)
            );
            index = 0;
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 00807b50
/// Unnamed (`bhktelekinesislistener`): the object at +0x214 of `this`, made on first
/// use (`00807bf0` with 0x10, then `00807c50`; null when the allocation fails).
pub fn fn_00807b50(e: &mut Engine, this: u32) -> u32 {
    if e.mem.u32(this + 0x214) == 0 {
        let block = e.call(ALLOCATE, &args![0x10u32]).u32();
        let object = if block == 0 {
            0
        } else {
            e.call(CONSTRUCTOR, &args![block]).u32()
        };
        e.mem.set_u32(this + 0x214, object);
    }
    e.mem.u32(this + 0x214)
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0080_7a10,
            bhk_telekinesis_listener_finish(Ptr<BhkTelekinesisListener>, u32)
        ),
        entry!(
            0x0080_7ac0,
            bhk_telekinesis_listener_remove_telekinesis_listeners(u32)
        ),
        entry!(0x0080_7b50, fn_00807b50(u32) -> u32),
    ]
}
