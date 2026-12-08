//! `NiOldAnimationConverter` (an Xbox PDB NiAnimation source unit): converts an old
//! `NiPathController` into an `NiPathInterpolator` on an `NiTransformController`. This module
//! covers `ConvertPathController`: the interpolator's flags, words and floats copied from the
//! old controller, the transform controller reused when it has no interpolator or made anew and
//! linked into the target's controller list, and the old controller removed and released.
//!
//! The family runs on both kinds of thread; this function's floats only cross the x87 (a load
//! and a store), so each word is quieted with [`x87_quiet_bits`] exactly where the exe moves one.
//!
//! Fields as the code reads them (Xbox PDB): the old `NiPathController`'s target (+0x2c), next
//! controller (+0x30), flags byte (+0x34), path and percent data (+0x40, +0x44), two floats
//! (+0x50, +0x54), a 16-bit word (+0x58) and a word (+0x60); the path interpolator's 16-bit
//! flags (+0xc) and the fields they go to (+0x28, +0x2c, +0x30, +0x38). Callees already native
//! in this family go through `typed_call!`; every other one goes by address.

use super::{path_interp, transform_controller, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// `NiTransformController::ms_RTTI` (`011f36ec`, as its static initializer names it).
const NI_TRANSFORM_CONTROLLER_RTTI: u32 = 0x011f_36ec;
/// `NiObjectNET::GetController` (`00a5c570`, thiscall, an `NiRTTI` record),
/// `NiObjectNET::RemoveController` (`00a5c480`, thiscall, the controller) and `00a5c000`
/// (thiscall: sets the object's controller list head, +0xc, counted).
const GET_CONTROLLER: u32 = 0x00a5_c570;
const REMOVE_CONTROLLER: u32 = 0x00a5_c480;
const SET_CONTROLLERS: u32 = 0x00a5_c000;
/// `00a424e0` (cdecl, `(old controller, new controller)`): copies the time controller settings
/// across.
const COPY_CONTROLLER_SETTINGS: u32 = 0x00a4_24e0;
/// `InterlockedIncrement` / `InterlockedDecrement` (import slots).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// Virtual slots: `DeleteThis` (`0x04`); on the controller `GetInterpolator` (`0xc4`, an
/// index), `SetInterpolator` (`0xc8`, interpolator and index) and `SetTarget` (`0x98`); on the
/// interpolator `Collapse` (`0xbc`).
const SLOT_DELETE_THIS: u32 = 0x04;
const SLOT_GET_INTERPOLATOR: u32 = 0xc4;
const SLOT_SET_INTERPOLATOR: u32 = 0xc8;
const SLOT_SET_TARGET: u32 = 0x98;
const SLOT_COLLAPSE: u32 = 0xbc;
/// The old controller's fields as the code reads them.
const OLD_TARGET: u32 = 0x2c;
const NEXT_CONTROLLER: u32 = 0x30;
const OLD_FLAGS: u32 = 0x34;
const OLD_PATH_DATA: u32 = 0x40;
const OLD_PERCENT_DATA: u32 = 0x44;
/// The path interpolator's 16-bit flags.
const INTERPOLATOR_FLAGS: u32 = 0x0c;

/// The inline `NiPointer` release: `InterlockedDecrement` of the count at +4 and, when it
/// reaches zero, the object's `DeleteThis`.
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, SLOT_DELETE_THIS, &args![]);
    }
}

/// Sets or clears `mask` in the interpolator's 16-bit flags by bit `bit` of the old
/// controller's flags byte (read again each time, as the exe does).
fn copy_flag(e: &mut Engine, old: u32, interpolator: u32, bit: u32, mask: u16) {
    let set = (e.mem.u8(old.wrapping_add(OLD_FLAGS)) >> bit) & 1 != 0;
    let at = interpolator.wrapping_add(INTERPOLATOR_FLAGS);
    let flags = e.mem.u16(at);
    e.mem
        .set_u16(at, if set { flags | mask } else { flags & !mask });
}

// Typed from 00a42900
/// `NiOldAnimationConverter::ConvertPathController` (Xbox PDB; cdecl, the old controller): an
/// `NiPathInterpolator` (0x5c bytes, `00a3f060` on the old path and percent data; a failed
/// allocation leaves a null interpolator the exe then writes through) takes the old
/// controller's flag bits 2, 3, 4 (also running `00a3ea40`), 5, 6 and 1 as its flag bits
/// 0x4, 0x8, 0x10, 0x20, 0x40 and 0x2, its word +0x38 (from +0x60), floats +0x28/+0x2c (from
/// +0x50/+0x54) and 16-bit word +0x30 (from +0x58). When the target already has an
/// `NiTransformController` (`GetController`, counted) whose interpolator 0 is empty, the
/// interpolator goes there (`SetInterpolator(.., 0)`) and the settings are copied
/// (`00a424e0`). Otherwise a new `NiTransformController` (0x38 bytes) replaces it (counted;
/// the old reference released), gets the interpolator, the target (`SetTarget`) and the
/// settings, and is moved behind the old controller in the target's list (`00a5c000` with
/// the new controller's next, then the new one's next becomes the old one's and the old
/// one's next the new one, all counted). Then the interpolator collapses (slot `0xbc`), the
/// old controller is removed from the target (when there is one) and the controller
/// reference is dropped (`DeleteThis` at zero).
pub fn convert_path_controller(e: &mut Engine, old: Ptr) {
    let old = old.addr();
    let target = e.mem.u32(old.wrapping_add(OLD_TARGET));
    let mut controller = e
        .call(GET_CONTROLLER, &args![target, NI_TRANSFORM_CONTROLLER_RTTI])
        .u32();
    if controller != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![controller.wrapping_add(4)]);
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x5cu32)
    );
    let interpolator = if block != 0 {
        let path = e.mem.u32(old.wrapping_add(OLD_PATH_DATA));
        let percent = e.mem.u32(old.wrapping_add(OLD_PERCENT_DATA));
        typed_call!(
            FAMILY,
            0x00a3_f060,
            path_interp::construct(e, Ptr::new(block), Ptr::new(path), Ptr::new(percent))
        )
        .addr()
    } else {
        0
    };
    copy_flag(e, old, interpolator, 2, 0x4);
    copy_flag(e, old, interpolator, 3, 0x8);
    let word = e.mem.u32(old.wrapping_add(0x60));
    e.mem.set_u32(interpolator.wrapping_add(0x38), word);
    if (e.mem.u8(old.wrapping_add(OLD_FLAGS)) >> 4) & 1 != 0 {
        let at = interpolator.wrapping_add(INTERPOLATOR_FLAGS);
        e.mem.set_u16(at, e.mem.u16(at) | 0x10);
        typed_call!(
            FAMILY,
            0x00a3_ea40,
            path_interp::refresh_total_length(e, Ptr::new(interpolator))
        );
    } else {
        let at = interpolator.wrapping_add(INTERPOLATOR_FLAGS);
        e.mem.set_u16(at, e.mem.u16(at) & 0xffef);
    }
    copy_flag(e, old, interpolator, 5, 0x20);
    let value = x87_quiet_bits(e.mem.u32(old.wrapping_add(0x50)));
    e.mem.set_u32(interpolator.wrapping_add(0x28), value);
    let value = x87_quiet_bits(e.mem.u32(old.wrapping_add(0x54)));
    e.mem.set_u32(interpolator.wrapping_add(0x2c), value);
    let half = e.mem.u16(old.wrapping_add(0x58));
    e.mem.set_u16(interpolator.wrapping_add(0x30), half);
    copy_flag(e, old, interpolator, 6, 0x40);
    copy_flag(e, old, interpolator, 1, 0x2);
    let reuse = controller != 0
        && e.vcall(controller, SLOT_GET_INTERPOLATOR, &args![0u32])
            .u32()
            == 0;
    if reuse {
        e.vcall(
            controller,
            SLOT_SET_INTERPOLATOR,
            &args![interpolator, 0u32],
        );
        e.call(COPY_CONTROLLER_SETTINGS, &args![old, controller]);
    } else {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x38u32)
        );
        let made = if block != 0 {
            typed_call!(
                FAMILY,
                0x00a3_6560,
                transform_controller::fn_00a36560(e, Ptr::new(block))
            )
            .addr()
        } else {
            0
        };
        if controller != made {
            if controller != 0 {
                release(e, controller);
            }
            controller = made;
            if made != 0 {
                e.call(INTERLOCKED_INCREMENT, &args![made.wrapping_add(4)]);
            }
        }
        e.vcall(
            controller,
            SLOT_SET_INTERPOLATOR,
            &args![interpolator, 0u32],
        );
        e.vcall(controller, SLOT_SET_TARGET, &args![target]);
        e.call(COPY_CONTROLLER_SETTINGS, &args![old, controller]);
        let next = e.mem.u32(controller.wrapping_add(NEXT_CONTROLLER));
        e.call(SET_CONTROLLERS, &args![target, next]);
        let old_next = e.mem.u32(old.wrapping_add(NEXT_CONTROLLER));
        let new_next = e.mem.u32(controller.wrapping_add(NEXT_CONTROLLER));
        if new_next != old_next {
            if new_next != 0 {
                release(e, new_next);
            }
            e.mem
                .set_u32(controller.wrapping_add(NEXT_CONTROLLER), old_next);
            if old_next != 0 {
                e.call(INTERLOCKED_INCREMENT, &args![old_next.wrapping_add(4)]);
            }
        }
        let current = e.mem.u32(old.wrapping_add(NEXT_CONTROLLER));
        if current != controller {
            if current != 0 {
                release(e, current);
            }
            e.mem.set_u32(old.wrapping_add(NEXT_CONTROLLER), controller);
            e.call(INTERLOCKED_INCREMENT, &args![controller.wrapping_add(4)]);
        }
    }
    e.vcall(interpolator, SLOT_COLLAPSE, &args![]);
    if target != 0 {
        e.call(REMOVE_CONTROLLER, &args![target, old]);
    }
    release(e, controller);
}
