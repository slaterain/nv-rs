//! `NiAlphaController` : the target's alpha
//! value, the clone and object factories, the viewer strings and the target type test. Its update
//! is [`super::colors::alpha_update`], and its `GetRTTI` is [`super::rtti`]'s.
//!
//! Fields as the code reads them (Xbox PDB): a time controller's target (+0x2c); a material's
//! alpha (+0x3c); the controller's vtable word (the class's at `0109a76c`) and its size (0x38).

use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, Engine};

/// A time controller's target.
const TARGET: u32 = 0x2c;
/// A material's alpha.
const TARGET_ALPHA: u32 = 0x3c;
/// `NiAlphaController`'s vtable and its size (the `CreateObject` allocation).
const VTABLE: u32 = 0x0109_a76c;
const SIZE: u32 = 0x38;
/// The class's `NiRTTI` record (the first word is the class name).
const RTTI: u32 = 0x011f_4084;
/// `NiMaterialProperty`'s `NiRTTI` record.
const MATERIAL_PROPERTY_RTTI: u32 = 0x011f_4a5c;
/// `00a57640`: the constructor body `CreateObject` and `CreateClone` run (it stores the
/// `NiFloatInterpController` vtable); `00a57620`: the member copy `CreateClone` runs; `00aa13e0`:
/// the Ni allocator.
const FLOAT_INTERP_CONTROLLER_CONSTRUCT: u32 = 0x00a5_7640;
const COPY_MEMBERS: u32 = 0x00a5_7620;
/// The viewer-string calls: the parent class's `GetViewerStrings`, `NiGetViewerString`, and the
/// string array's grow and set-at.
const PARENT_GET_VIEWER_STRINGS: u32 = 0x00a5_76c0;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

// Typed from 00a569f0
/// `NiAlphaController::GetTargetFloatValue` (Xbox PDB; `thiscall(this, value)`, `RET 4`): the
/// target's alpha (+0x3c) stored to `value`, moved through the x87 (a signalling NaN is stored
/// quiet).
pub fn get_target_float_value(e: &mut Engine, this: Ptr, value: Ptr) {
    let target = e.mem.u32(this.addr().wrapping_add(TARGET));
    let alpha = x87_quiet_bits(e.mem.u32(target.wrapping_add(TARGET_ALPHA)));
    e.mem.set_u32(value.addr(), alpha);
}

// Typed from 00a56ae0
/// `NiAlphaController::CreateClone` (Xbox PDB; `thiscall(this, cloning) -> this`): allocates 0x38
/// bytes and, when that succeeds, runs the constructor body `00a57640` and stores the vtable;
/// then the member copy (`00a57620`) into it, and returns it. When the allocation fails the member
/// copy still runs, into address 0, and 0 is returned.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let object = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, SIZE)
    );
    if object == 0 {
        e.call(COPY_MEMBERS, &args![this, 0u32, cloning]);
        return Ptr::new(0);
    }
    e.call(FLOAT_INTERP_CONTROLLER_CONSTRUCT, &args![object]);
    e.mem.set_u32(object, VTABLE);
    e.call(COPY_MEMBERS, &args![this, object, cloning]);
    Ptr::new(object)
}

// Typed from 00a56b30
/// `NiAlphaController::CreateObject` (registered through `NiStream::RegisterLoader` for
/// `"NiAlphaController"` at `00a2d8ad`; Ghidra has no function here): allocates 0x38 bytes and,
/// when that succeeds, runs the constructor body `00a57640` and stores the vtable. Returns the
/// object, or 0.
pub fn create_object(e: &mut Engine) -> Ptr {
    let object = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, SIZE)
    );
    if object == 0 {
        return Ptr::new(0);
    }
    e.call(FLOAT_INTERP_CONTROLLER_CONSTRUCT, &args![object]);
    e.mem.set_u32(object, VTABLE);
    Ptr::new(object)
}

// Typed from 00a56b60
/// `NiAlphaController::GetViewerStrings` (Xbox PDB; `thiscall(this, strings)`, `RET 4`): runs the
/// parent class's `GetViewerStrings` (`00a576c0`) on `strings`, then appends the class name (the
/// first word of the `NiRTTI` record at `011f4084`, passed through `NiGetViewerString`) to the
/// viewer-string array: when the 16-bit size (`+0xA`) has reached the capacity (`+0x8`) the array
/// is grown by the step (`+0xE`) plus the size first, then the string is stored at the old size.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(PARENT_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.mem.u32(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    let size = u32::from(e.mem.u16(strings.addr().wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(strings.addr().wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.addr().wrapping_add(0xe)));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}

// Typed from 00bc3050
/// `NiAlphaController::InterpTargetIsCorrectType` (Xbox PDB; `thiscall(this, target)`, `RET 4`):
/// whether the target is an `NiMaterialProperty` (its `GetRTTI`, vtable +8, and then each base,
/// `NiRTTI` +4, compared with `NiMaterialProperty::ms_RTTI`); false for a null target. `this` is
/// not read.
pub fn interp_target_is_correct_type(e: &mut Engine, _this: Ptr, target: Ptr) -> bool {
    if target.is_null() {
        return false;
    }
    let mut class = e.vcall(target.addr(), 8, &args![]).u32();
    while class != 0 {
        if class == MATERIAL_PROPERTY_RTTI {
            return true;
        }
        class = e.mem.u32(class.wrapping_add(4));
    }
    false
}
