//! `fallout shared/havok/hitcaster`'s `HitCaster::Add`: gives the caster's phantom the world
//! (the phantom's slot 0x9c) and, when the world is not null, a debug colour for it.
//!
//! `HitCaster` (Xbox PDB) is 0x3B0 bytes: an `hkpAllCdPointCollector` at +0, then the phantom at
//! +0x3A0 as a `NiPointer`.
//!
//! **Threads.** Main: `Threads::Main`. **Floats.** None (a colour word, not a float).

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// `HitCaster::spShapePhantom` (Xbox PDB): `NiPointer<bhkSimpleShapePhantom>` at +0x3A0.
const PHANTOM: u32 = 0x3a0;
/// `hkColor::rgbFromChars` (engine map name of `00cabb00`; cdecl, four bytes).
const RGB_FROM_CHARS: u32 = 0x00ca_bb00;
/// `bhkWorld::SetDebugObjectColor` (engine map name of `00c68e30`): `this` is the world, the
/// stack takes `(object, color)`.
const SET_DEBUG_OBJECT_COLOR: u32 = 0x00c6_8e30;
/// The phantom's virtual function at +0x9c (one argument; the Xbox PDB's `bhkWorldObject::Add`
/// is at that slot).
const SLOT_9C: u32 = 0x9c;

// Typed from 00626d20
/// `HitCaster::Add` (Xbox PDB name, from the engine map): when the caster has a phantom, calls
/// the phantom's virtual function at +0x9c with `world`, and when `world` is not null gives
/// `world` the debug colour `rgbFromChars(0x58, 0xad, 0x56, 0x28)` for the phantom.
pub fn hit_caster_add(e: &mut Engine, this: Ptr, world: u32) {
    let pointer = this.addr().wrapping_add(PHANTOM);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer)) == 0 {
        return;
    }
    let phantom = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
    e.vcall(phantom, SLOT_9C, &args![world]);
    if world != 0 {
        let color = e
            .call(RGB_FROM_CHARS, &args![0x58u32, 0xadu32, 0x56u32, 0x28u32])
            .u32();
        let phantom = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
        e.call(SET_DEBUG_OBJECT_COLOR, &args![world, phantom, color]);
    }
}
