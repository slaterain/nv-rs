//! `NiLightDimmerController` (an Xbox PDB NiAnimation source unit): the controller that dims a
//! light from its interpolator. This module covers its update (the interpolator's float value
//! stored in the light, bumping its revision), the dimmer value it reads from the target,
//! equality, and its cloning, factory, destruction and viewer strings.
//!
//! The family runs on both kinds of thread; here every float only crosses the x87 (a load and a
//! store), so each word is quieted with [`x87_quiet_bits`] exactly where the exe moves one,
//! and there is no arithmetic to do at a thread's precision.
//!
//! Fields as the code reads them (Xbox PDB): a time controller's flags byte (+8), scaled time
//! (+0x28), target (+0x2c) and interpolator (+0x34); the light's revision word (+0xa8) and
//! dimmer float (+0xc4). Callees already native in this family go through `typed_call!`; every
//! other one goes by address.

use super::{controllers, forwarding, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// A time controller's fields.
const TIME_FLAGS: u32 = 0x08;
const SCALED_TIME: u32 = 0x28;
const TARGET: u32 = 0x2c;
const INTERPOLATOR: u32 = 0x34;
/// The light's revision word and dimmer float.
const LIGHT_REVISION: u32 = 0xa8;
const LIGHT_DIMMER: u32 = 0xc4;
/// The float a forced controller's scaled time becomes (`01096324`).
const FORCED_TIME: u32 = 0x0109_6324;
/// `NiLight::ms_RTTI`, for the dynamic cast of the target.
const NI_LIGHT_RTTI: u32 = 0x011f_4a28;
/// `00653290` (thiscall on an object, an `NiRTTI` record): the object when it is of that class,
/// else 0.
const DYNAMIC_CAST: u32 = 0x0065_3290;
/// `00aa13e0` (cdecl, one word): allocates from the Ni allocator; the sized delete
/// (`00aa1460`, cdecl).
const NI_ALLOCATE: u32 = 0x00aa_13e0;
/// The base `CopyMembers` (`00a57620`), `GetViewerStrings` (`00a576c0`) and the
/// `NiFloatInterpController` constructor (`00a57640`), all thiscall; the `NiTimeController`
/// destructor (`00a6d290`).
const BASE_COPY_MEMBERS: u32 = 0x00a5_7620;
const BASE_GET_VIEWER_STRINGS: u32 = 0x00a5_76c0;
const FLOAT_INTERP_CONTROLLER_CONSTRUCT: u32 = 0x00a5_7640;
const TIME_CONTROLLER_DESTRUCT: u32 = 0x00a6_d290;
/// `InterlockedDecrement` (import slot) and `DeleteThis` (virtual slot 1).
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const SLOT_DELETE_THIS: u32 = 0x04;
/// The interpolator's slots `0xd4` (always update) and `0x9c` (float update).
const SLOT_ALWAYS_UPDATE: u32 = 0xd4;
const SLOT_UPDATE_FLOAT: u32 = 0x9c;
/// `NiGetViewerString` (`00a7d330`, cdecl) and the viewer-string array's resize
/// (`0096ad30`) and `SetAt` (`0096ae90`).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const VIEWER_STRINGS_GROW: u32 = 0x0096_ad30;
const VIEWER_STRINGS_SET_AT: u32 = 0x0096_ae90;
/// The class's `NiRTTI` record (`011f3fa0`), its vtable and the size its destructor frees.
const NI_LIGHT_DIMMER_CONTROLLER_RTTI: u32 = 0x011f_3fa0;
const NI_LIGHT_DIMMER_CONTROLLER_VTABLE: u32 = 0x0109_8ccc;
const NI_LIGHT_DIMMER_CONTROLLER_SIZE: u32 = 0x38;

// Typed from 00a4cf50
/// `NiLightDimmerController::IsEqual` (Xbox PDB; thiscall on `this`, the other object): whether
/// the base's `IsEqual` (`00a57c10`) succeeded.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x00a5_7c10,
        forwarding::ni_bool_interp_controller_is_equal(e, this, other)
    )
}

// Typed from 00a4cf70
/// `NiLightDimmerController::GetTargetFloatValue` (Xbox PDB; thiscall on `this`, the output
/// float): with a target, its dimmer (+0xc4) stored in `value` through the x87 (a signalling
/// NaN stored quiet); nothing without one.
pub fn get_target_float_value(e: &mut Engine, this: Ptr, value: Ptr) {
    let target = e.mem.u32(this.addr().wrapping_add(TARGET));
    if target == 0 {
        return;
    }
    let dimmer = x87_quiet_bits(e.mem.u32(target.wrapping_add(LIGHT_DIMMER)));
    e.mem.set_u32(value.addr(), dimmer);
}

// Typed from 00a4cfa0
/// `NiLightDimmerController::Update` (Xbox PDB; thiscall on `this`, the update data): a forced
/// controller (flag bit 5 of the byte at +8) sets its scaled time to the float at `01096324`;
/// otherwise, when `DontDoUpdate` (with the update's time) says so, it stops unless the
/// interpolator's slot `0xd4` answers true. The interpolator's float update (slot `0x9c`:
/// scaled time, target, and the argument's own stack word as the out float, which still holds
/// the update's address when the interpolator writes nothing) gives the dimmer; with a target,
/// the light (`00653290` with `NiLight`'s record) counts a revision (+0xa8) and takes it
/// (+0xc4).
pub fn update(e: &mut Engine, this: Ptr, update: Ptr) {
    let object = this.addr();
    if (e.mem.u8(object.wrapping_add(TIME_FLAGS)) >> 5) & 1 != 0 {
        let forced = x87_quiet_bits(e.mem.u32(FORCED_TIME));
        e.mem.set_u32(object.wrapping_add(SCALED_TIME), forced);
    } else {
        let time = x87_quiet_bits(e.mem.u32(update.addr()));
        if typed_call!(
            FAMILY,
            0x00a3_6250,
            controllers::dont_do_update(e, this, f32::from_bits(time))
        ) {
            let interpolator = e.mem.u32(object.wrapping_add(INTERPOLATOR));
            if interpolator == 0 {
                return;
            }
            if !e.vcall(interpolator, SLOT_ALWAYS_UPDATE, &args![]).bool() {
                return;
            }
        }
    }
    let interpolator = e.mem.u32(object.wrapping_add(INTERPOLATOR));
    if interpolator == 0 {
        return;
    }
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        e.mem.set_u32(slot, update.addr());
        let time = x87_quiet_bits(e.mem.u32(object.wrapping_add(SCALED_TIME)));
        let target = e.mem.u32(object.wrapping_add(TARGET));
        if !e
            .vcall(interpolator, SLOT_UPDATE_FLOAT, &args![time, target, slot])
            .bool()
        {
            return;
        }
        let target = e.mem.u32(object.wrapping_add(TARGET));
        if target == 0 {
            return;
        }
        let light = e.call(DYNAMIC_CAST, &args![target, NI_LIGHT_RTTI]).u32();
        let dimmer = x87_quiet_bits(e.mem.u32(slot));
        let revision = e.mem.u32(light.wrapping_add(LIGHT_REVISION));
        e.mem
            .set_u32(light.wrapping_add(LIGHT_REVISION), revision.wrapping_add(1));
        e.mem.set_u32(light.wrapping_add(LIGHT_DIMMER), dimmer);
    });
}

// Typed from 00a4d030
/// `NiLightDimmerController::_scalar_deleting_destructor_` (Xbox PDB; thiscall on `this`, the
/// flags): stores the vtable, releases the interpolator, runs the `NiTimeController`
/// destructor (`00a6d290`) and frees the 0x38 bytes when bit 0 of `flags` is set. Returns
/// `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem
        .set_u32(this.addr(), NI_LIGHT_DIMMER_CONTROLLER_VTABLE);
    let interpolator = e.mem.u32(this.addr().wrapping_add(INTERPOLATOR));
    if interpolator != 0
        && e.call(INTERLOCKED_DECREMENT, &args![interpolator.wrapping_add(4)])
            .u32()
            == 0
    {
        e.vcall(interpolator, SLOT_DELETE_THIS, &args![]);
    }
    e.call(TIME_CONTROLLER_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), NI_LIGHT_DIMMER_CONTROLLER_SIZE)
        );
    }
    this
}

// Typed from 00a4d080
/// `NiLightDimmerController::CreateClone` (Xbox PDB; thiscall on `this`, the cloning process):
/// a new controller (0x38 bytes; the `NiFloatInterpController` constructor `00a57640`, then the
/// vtable) and the base's `CopyMembers` (`00a57620`) into it; when the allocation fails the
/// member copy runs into address 0 and 0 is returned.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> u32 {
    let object = e
        .call(NI_ALLOCATE, &args![NI_LIGHT_DIMMER_CONTROLLER_SIZE])
        .u32();
    if object == 0 {
        e.call(BASE_COPY_MEMBERS, &args![this, 0u32, cloning]);
        return 0;
    }
    e.call(FLOAT_INTERP_CONTROLLER_CONSTRUCT, &args![object]);
    e.mem.set_u32(object, NI_LIGHT_DIMMER_CONTROLLER_VTABLE);
    e.call(BASE_COPY_MEMBERS, &args![this, object, cloning]);
    object
}

// Typed from 00a4d0d0
/// `NiLightDimmerController::CreateObject` (the `"NiLightDimmerController"` loader at
/// `00a2bde0`): allocates 0x38 bytes and, when that succeeds, runs the
/// `NiFloatInterpController` constructor (`00a57640`) and stores the vtable. Returns it, or 0.
pub fn create_object(e: &mut Engine) -> u32 {
    let object = e
        .call(NI_ALLOCATE, &args![NI_LIGHT_DIMMER_CONTROLLER_SIZE])
        .u32();
    if object == 0 {
        return 0;
    }
    e.call(FLOAT_INTERP_CONTROLLER_CONSTRUCT, &args![object]);
    e.mem.set_u32(object, NI_LIGHT_DIMMER_CONTROLLER_VTABLE);
    object
}

// Typed from 00a4d100
/// `NiLightDimmerController::GetViewerStrings` (Xbox PDB; thiscall on `this`, the strings
/// array): the base's `GetViewerStrings` (`00a576c0`), then the class name (the first word of
/// the `NiRTTI` record at `011f3fa0`, through `NiGetViewerString`) appended to the array
/// (grown by its step when full), held in the argument's own stack word.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(BASE_GET_VIEWER_STRINGS, &args![this, strings]);
    let strings = strings.addr();
    let class_name = e.mem.u32(NI_LIGHT_DIMMER_CONTROLLER_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    let size = u32::from(e.mem.u16(strings.wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(strings.wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.wrapping_add(0xe)));
        e.call(
            VIEWER_STRINGS_GROW,
            &args![strings, step.wrapping_add(size)],
        );
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(VIEWER_STRINGS_SET_AT, &args![strings, size, slot]);
    });
}
