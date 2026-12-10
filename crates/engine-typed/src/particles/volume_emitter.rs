//! `NiPSysVolumeEmitter`'s functions other than its `ComputeInitialPositionAndVelocity` (already
//! native): its deleting destructor and RTTI, its stream load and save, its link step, its clone
//! hook, its equality, its 17-word constructor and its viewer strings.
//!
//! **Floats.** The constructor only re-stores its float words through the x87 (`FLD`/`FSTP`), so a
//! signalling NaN is quieted; written here as the bit operation.

use super::shared::push_viewer_string;
use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// `NiPSysEmitter`'s `m_pkTarget` is `NiPSysModifier`'s +0x10; this class's `m_pkEmitterObj` is
/// +0x54.
const EMITTER_OBJECT: u32 = 0x54;
/// An `NiAVObject`'s `m_kName` (+8, the fixed string's handle).
const OBJECT_NAME: u32 = 0x08;
/// The class's vtable and `NiRTTI` record.
const VTABLE: u32 = 0x010c_0a8c;
const RTTI: u32 = 0x0120_27d8;
/// `NiPSysEmitter::LoadBinary` (`00c223b0`), the modifier link thunk (`00c2d6d0`), the modifier's
/// `ProcessClone` (`00c317e0`), the emitter's `SaveBinary` (`00c22530`), `IsEqual`
/// (`00c226a0`), `GetViewerStrings` (`00c22780`) and constructor (`00c21fe0`).
const EMITTER_LOAD_BINARY: u32 = 0x00c2_23b0;
const MODIFIER_LINK_OBJECT_THUNK: u32 = 0x00c2_d6d0;
const MODIFIER_PROCESS_CLONE: u32 = 0x00c3_17e0;
const EMITTER_SAVE_BINARY: u32 = 0x00c2_2530;
const EMITTER_IS_EQUAL: u32 = 0x00c2_26a0;
const EMITTER_GET_VIEWER_STRINGS: u32 = 0x00c2_2780;
const EMITTER_CONSTRUCTOR: u32 = 0x00c2_1fe0;
/// The order the constructor passes on in place of its second word.
const EMITTER_ORDER: u32 = 0x3e8;
/// `NiStream::GetObjectFromLinkID` (`00a63430`), `00a645b0` (which reads a link id into the
/// stream's list) and the cloning process's map lookup (`00a53c30`).
const GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const READ_LINK_ID: u32 = 0x00a6_45b0;
const CLONE_MAP_LOOKUP: u32 = 0x00a5_3c30;
/// The stream's `SaveLinkID` slot (+0x30).
const SAVE_LINK_ID_SLOT: u32 = 0x30;
/// The destructor body (`00c31750`) and the sized delete (`00aa1460`).
const DESTRUCTOR_BODY: u32 = 0x00c3_1750;
const SIZED_DELETE: u32 = 0x00aa_1460;
/// `NiGetViewerString` (`00a7d330`) and its text overload (`00a7d5e0`), and "Emitter Object".
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
const EMITTER_OBJECT_NAME: u32 = 0x010b_d7e0;

// Typed from 00c31c70
/// `NiPSysVolumeEmitter::_scalar_deleting_destructor_`: the destructor body, then, with bit 0 of
/// `flags`, the sized delete of 0x58 bytes. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(DESTRUCTOR_BODY, &args![this]);
    if flags & 1 != 0 {
        e.call(SIZED_DELETE, &args![this, 0x58u32]);
    }
    this
}

// Typed from 00c31bc0
/// `NiPSysVolumeEmitter::GetRTTI`: the class's `NiRTTI` record.
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c31b20
/// `NiPSysVolumeEmitter::LoadBinary`: the emitter part, then a link id (the emitter object).
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(EMITTER_LOAD_BINARY, &args![this, stream]);
    e.call(READ_LINK_ID, &args![stream]);
}

// Typed from 00c31b40
/// `NiPSysVolumeEmitter::LinkObject`: the modifier link step (through its jump), then the linked
/// object becomes the emitter object.
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(MODIFIER_LINK_OBJECT_THUNK, &args![this, stream]);
    let object = e.call(GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
    e.mem.set_u32(this.addr() + EMITTER_OBJECT, object);
}

// Typed from 00c31c90
/// `NiPSysVolumeEmitter::ProcessClone`: the modifier's `ProcessClone`, then the clone of `this`
/// from the process's map (into a stack word cleared first); with an emitter object, the clone's
/// emitter object is the object's clone when the map has one (the lookup answers true), else the
/// same object.
pub fn process_clone(e: &mut Engine, this: Ptr, process: Ptr) {
    e.call(MODIFIER_PROCESS_CLONE, &args![this, process]);
    e.with_stack(4, |e, slot| {
        let map = e.mem.u32(process.addr());
        e.mem.set_u32(slot.addr(), 0);
        e.call(CLONE_MAP_LOOKUP, &args![map, this, slot]);
        let clone: Ptr = Ptr::new(e.mem.u32(slot.addr()));
        let object = e.mem.u32(this.addr() + EMITTER_OBJECT);
        if object == 0 {
            return;
        }
        let map = e.mem.u32(process.addr());
        if e.call(CLONE_MAP_LOOKUP, &args![map, object, slot]).bool() {
            let object_clone = e.mem.u32(slot.addr());
            e.mem.set_u32(clone.addr() + EMITTER_OBJECT, object_clone);
            return;
        }
        let object = e.mem.u32(this.addr() + EMITTER_OBJECT);
        e.mem.set_u32(clone.addr() + EMITTER_OBJECT, object);
    });
}

// Typed from 00c31b60
/// `NiPSysVolumeEmitter::SaveBinary`: the emitter part, then the emitter object's link id (the
/// stream's slot +0x30).
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(EMITTER_SAVE_BINARY, &args![this, stream]);
    let object = e.mem.u32(this.addr() + EMITTER_OBJECT);
    e.vcall(stream.addr(), SAVE_LINK_ID_SLOT, &args![object]);
}

// Typed from 00c31b80
/// `NiPSysVolumeEmitter::IsEqual`: the emitter comparison, then both emitter objects null or both
/// set (the objects themselves are not compared).
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(EMITTER_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let mine = e.mem.u32(this.addr() + EMITTER_OBJECT);
    let theirs = e.mem.u32(other.addr() + EMITTER_OBJECT);
    (mine != 0) == (theirs != 0)
}

// Typed from 00c31bd0
/// The `NiPSysVolumeEmitter` constructor (`thiscall`, `RET 0x40`: the name, the emitter object,
/// speed, speed variation, declination, its variation, planar angle, its variation, the initial
/// colour's four words, radius, radius variation, life span and its variation). The emitter
/// constructor gets the name, the order 1000 in place of the emitter object, the float words
/// quieted and the colour words as they are; then the vtable and the emitter object are set.
/// Answers `this`.
#[allow(clippy::too_many_arguments)]
pub fn constructor(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    emitter_object: u32,
    speed: u32,
    speed_variation: u32,
    declination: u32,
    declination_variation: u32,
    planar_angle: u32,
    planar_angle_variation: u32,
    red: u32,
    green: u32,
    blue: u32,
    alpha: u32,
    radius: u32,
    radius_variation: u32,
    life_span: u32,
    life_span_variation: u32,
) -> Ptr {
    let q = super::data::quiet;
    e.call(
        EMITTER_CONSTRUCTOR,
        &args![
            this,
            name,
            EMITTER_ORDER,
            q(speed),
            q(speed_variation),
            q(declination),
            q(declination_variation),
            q(planar_angle),
            q(planar_angle_variation),
            red,
            green,
            blue,
            alpha,
            q(radius),
            q(radius_variation),
            q(life_span),
            q(life_span_variation)
        ],
    );
    e.mem.set_u32(this.addr(), VTABLE);
    e.mem.set_u32(this.addr() + EMITTER_OBJECT, emitter_object);
    this
}

// Typed from 00c31db0
/// `NiPSysVolumeEmitter::GetViewerStrings`: the emitter strings, the class name and, with an
/// emitter object, "Emitter Object" with the object's name (its fixed string at +8).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(EMITTER_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.global::<u32>(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings, text);
    let object = e.mem.u32(this.addr() + EMITTER_OBJECT);
    if object != 0 {
        let name = e.mem.u32(object + OBJECT_NAME);
        let text = e
            .call(NI_GET_VIEWER_STRING_TEXT, &args![EMITTER_OBJECT_NAME, name])
            .u32();
        push_viewer_string(e, strings, text);
    }
}
