//! `NiRollController`: the float controller that rolls its target's local rotation about the z
//! axis every frame, its clone and object factories, its deleting destructor and its viewer
//! strings.
//!
//! Fields as the code reads them (Xbox PDB, PC offsets): `NiTimeController`'s flags (`u16` +8),
//! last time (+0x20), scaled time (+0x28), target (+0x2c) and the last key index (+0x34);
//! `NiFloatController`'s float data (+0x38). The class's vtable is `01098634` and its `NiRTTI`
//! record `011f3f58`; a target's local rotation matrix is nine floats at +0x34.
//!
//! **Floats.** The animation family runs on main and on the AI threads: every x87 step is
//! written with engine-core's x87 helpers ([`engine_core::x87`]), which round as the running
//! thread's control word does (24-bit on main, 53-bit on the other threads). The key value's
//! store, the angle's load, negation and store, `FSINCOS` and the rotation rows' stores are
//! exactly the exe's; the matrix product is a callee.

use super::{controllers, float_controller, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_fsincos32, x87_load32, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// `NiTimeController`'s scaled time and target, and the last key index the roll keys keep at
/// +0x34; `NiFloatController`'s float data.
const SCALED_TIME: u32 = 0x28;
const TARGET: u32 = 0x2c;
const LAST_INDEX: u32 = 0x34;
const FLOAT_DATA: u32 = 0x38;
/// A target's local rotation matrix (+0x34, nine floats).
const TARGET_ROTATION: u32 = 0x34;
/// The class's size, vtable and `NiRTTI` record.
const SIZE: u32 = 0x3c;
const VTABLE: u32 = 0x0109_8634;
const RTTI: u32 = 0x011f_3f58;
/// `NiTimeController`'s constructor (`00a6d220`), `GetViewerStrings` (`00a6d830`) and the
/// viewer-string array's `SetSize` (`0096ad30`) and `SetAt` (`0096ae90`); `NiGetViewerString`
/// (`00a7d330`, cdecl, the text).
const TIME_CONTROLLER_CONSTRUCT: u32 = 0x00a6_d220;
const TIME_CONTROLLER_GET_VIEWER_STRINGS: u32 = 0x00a6_d830;
const STRINGS_SET_SIZE: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
/// `NiFloatKey::GenInterp` (`00a26b40`, cdecl: time, keys, key type, key count, &last index,
/// key size; the value in ST0) and `NiMatrix3::operator*` (`0043f8d0`, thiscall on the left
/// matrix: result, right; answers the result).
const FLOAT_KEY_GEN_INTERP: u32 = 0x00a2_6b40;
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;

/// Copies `words` 4-byte words from `from` to `to`.
fn copy_words(e: &mut Engine, from: u32, to: u32, words: u32) {
    for i in 0..words {
        let value = e.mem.u32(from.wrapping_add(4 * i));
        e.mem.set_u32(to.wrapping_add(4 * i), value);
    }
}

/// The members a new roll controller gets after the `NiTimeController` constructor: no float
/// data, last key index 0, the class's vtable.
fn init_roll_controller(e: &mut Engine, object: u32) {
    e.call(TIME_CONTROLLER_CONSTRUCT, &args![object]);
    e.mem.set_u32(object.wrapping_add(FLOAT_DATA), 0);
    e.mem.set_u32(object.wrapping_add(LAST_INDEX), 0);
    e.mem.set_u32(object, VTABLE);
}

// Typed from 00a485c0
/// `NiFloatController::_scalar_deleting_destructor_` (Xbox PDB; `thiscall`, the flags): the
/// destructor body (`NiFloatController::destructor`, `00a57990`) and, with bit 0 of `flags` set,
/// the sized delete of 0x3c bytes. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00a5_7990, float_controller::destructor(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), SIZE)
        );
    }
    this
}

// Typed from 00a485e0
/// `NiRollController::Update` (Xbox PDB; `thiscall`, the update data, whose first float is the
/// time): with a target and `NiTimeController::DontDoUpdate` saying to go on, the float keys
/// (`NiFloatController::GetAnim`) give the roll at the scaled time (`NiFloatKey::GenInterp`, the
/// last index at +0x34); the target's rotation is multiplied by the rotation about the z axis by
/// minus the roll (`FSINCOS`: rows `(cos, sin, 0)`, `(-sin, cos, 0)`, `(0, 0, 1)`) and stored
/// back.
pub fn update(e: &mut Engine, this: Ptr, update: Ptr) {
    let at = this.addr();
    if e.mem.u32(at.wrapping_add(TARGET)) == 0 {
        return;
    }
    let time = x87_quiet_bits(e.mem.u32(update.addr()));
    if typed_call!(
        FAMILY,
        0x00a3_6250,
        controllers::dont_do_update(e, this, f32::from_bits(time))
    ) {
        return;
    }
    // The frame: the key count +0, the key size +4, the key type +8, the target's rotation +0xc,
    // the roll rotation +0x30 and the product +0x54.
    e.with_stack(0x78, |e, locals| {
        let base = locals.addr();
        let count_slot = base;
        let size_slot = base.wrapping_add(4);
        let type_slot = base.wrapping_add(8);
        let rotation = base.wrapping_add(0xc);
        let roll = base.wrapping_add(0x30);
        let product = base.wrapping_add(0x54);
        let keys = typed_call!(
            FAMILY,
            0x00a5_79f0,
            float_controller::get_anim(
                e,
                this,
                Ptr::new(count_slot),
                Ptr::new(type_slot),
                Ptr::new(size_slot)
            )
        );
        let scaled_time = x87_quiet_bits(e.mem.u32(at.wrapping_add(SCALED_TIME)));
        let size = u32::from(e.mem.u8(size_slot));
        let count = e.mem.u32(count_slot);
        let key_type = e.mem.u32(type_slot);
        let value = e
            .call(
                FLOAT_KEY_GEN_INTERP,
                &args![
                    scaled_time,
                    keys,
                    key_type,
                    count,
                    at.wrapping_add(LAST_INDEX),
                    size
                ],
            )
            .f64();
        let value = x87_store32(value);
        let angle = x87_store32(-x87_load32(value));
        let target = e.mem.u32(at.wrapping_add(TARGET));
        copy_words(e, target.wrapping_add(TARGET_ROTATION), rotation, 9);
        let (sin, cos) = x87_fsincos32(angle);
        let zero = x87_store32(0.0);
        let rows = [
            cos,
            sin,
            zero,
            x87_store32(-x87_load32(sin)),
            cos,
            zero,
            zero,
            zero,
            x87_store32(1.0),
        ];
        for (word, w) in (0u32..).zip(rows) {
            e.mem.set_u32(roll.wrapping_add(4 * word), w);
        }
        let result = e
            .call(MATRIX_MULTIPLY, &args![rotation, product, roll])
            .u32();
        copy_words(e, result, rotation, 9);
        let target = e.mem.u32(at.wrapping_add(TARGET));
        copy_words(e, rotation, target.wrapping_add(TARGET_ROTATION), 9);
    });
}

// Typed from 00a486f0
/// `NiRollController::CreateClone` (Xbox PDB; `thiscall`, the cloning process): a new
/// 0x3c-byte controller ([`init_roll_controller`]) given this one's members
/// (`NiFloatController::copy_members`, also run with a null clone when the allocation fails).
/// Answers the clone, or null.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, SIZE)
    );
    if object != 0 {
        init_roll_controller(e, object);
    }
    typed_call!(
        FAMILY,
        0x00a5_7b50,
        float_controller::copy_members(e, this, Ptr::new(object), Ptr::new(cloning))
    );
    Ptr::new(object)
}

// Typed from 00a48750
/// Unnamed in the engine map (by its body the creation function of `NiRollController`): a
/// 0x3c-byte controller built as `CreateClone` builds one ([`init_roll_controller`]), or null
/// when the allocation fails.
pub fn create(e: &mut Engine) -> Ptr {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, SIZE)
    );
    if object == 0 {
        return Ptr::new(0);
    }
    init_roll_controller(e, object);
    Ptr::new(object)
}

// Typed from 00a48790
/// `NiRollController::GetViewerStrings` (Xbox PDB; `thiscall`, the viewer-string array):
/// `NiTimeController::GetViewerStrings`, then the class name (the first word of the `NiRTTI`
/// record at `011f3f58`) appended: the array grown by its step when full, then `SetAt` at the
/// old size with the address of the string's stack word.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(TIME_CONTROLLER_GET_VIEWER_STRINGS, &args![this, strings]);
    let strings = strings.addr();
    let class_name = e.global::<u32>(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    let size = u32::from(e.mem.u16(strings.wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(strings.wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.wrapping_add(0xe)));
        e.call(STRINGS_SET_SIZE, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}
