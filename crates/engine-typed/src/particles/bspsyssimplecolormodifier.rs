//! `BSMain/bspsyssimplecolormodifier.obj` (Xbox PDB source unit), subsystem `BSMain`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

/// `00c31650` (named `NiPSysModifier::LinkObject` in the engine map): the base body the
/// wrapper forwards to; `thiscall`, `this` plus one stack word (`RET 4`).
const LINK_OBJECT_BASE: u32 = 0x00c3_1650;

// Typed from 00c60910
/// Unnamed in the engine map: the `BSPSysSimpleColorModifier` vtable word 010c33d4, right
/// after `BSPSysSimpleColorModifier::LoadBinary` (010c33d0). Forwards `this` and the stream to
/// `00c31650` (`NiPSysModifier::LinkObject`). Returns nothing: Xbox PDB
/// `?LinkObject@NiObject@@UAAXAAVNiStream@@@Z` is void; `stream` is the `NiStream` reference
/// as an address. Parameter count from the `RET 4` of both bodies.
pub fn fn_00c60910(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(LINK_OBJECT_BASE, &args![this, stream]);
}

/// `00c31670` (named `NiPSysModifier::RegisterStreamables` in the engine map): the base
/// body the wrapper forwards to; `thiscall`, `this` plus one stack word (`RET 4`).
const REGISTER_STREAMABLES_BASE: u32 = 0x00c3_1670;

// Typed from 00c60930
/// Unnamed in the engine map: the `BSPSysSimpleColorModifier` vtable word 010c33d8, after the
/// `LinkObject` word 010c33d4 and before `BSPSysSimpleColorModifier::SaveBinary` (010c33dc).
/// Forwards `this` and the stream to `00c31670` (`NiPSysModifier::RegisterStreamables`).
/// Returns the `bool` in `AL`: Xbox PDB `?RegisterStreamables@NiObject@@UAA_NAAVNiStream@@@Z`
/// returns `_N`; `stream` is the `NiStream` reference as an address. Parameter count from the
/// `RET 4` of both bodies.
pub fn fn_00c60930(e: &mut Engine, this: Ptr, stream: Ptr) -> u8 {
    e.call(REGISTER_STREAMABLES_BASE, &args![this, stream]).u8()
}

// Typed from 00c60d40
/// Answers the constant address 01204390 without reading the receiver. The map names this body `BSPSysSimpleColorModifier::GetRTTI`; it takes only `this` (plain `RET`).
pub fn fn_00c60d40(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_4390
}

/// The vtable of `BSPSysSimpleColorModifier` (the constructor stores it).
const BS_PSYS_SIMPLE_COLOR_MODIFIER_VTABLE: u32 = 0x010c_3384;
/// `BSPSysSimpleColorModifier` size (Xbox PDB and the allocations).
const BS_PSYS_SIMPLE_COLOR_MODIFIER_SIZE: u32 = 0x60;
/// `BSPSysSimpleColorModifier` fields (Xbox PDB names; PC offsets as the
/// code uses them): `kColor1` +0x18, `kColor2` +0x28, `kColor3` +0x38
/// (`NiColorA`, alpha at +0x0c of each), `fFadeInPct` +0x48,
/// `fFadeOutPct` +0x4c, `fColor1EndPct` +0x50, `fColor2StartPct` +0x54,
/// `fColor2EndPct` +0x58 and `fColor3StartPct` +0x5c.
const COLOR1: u32 = 0x18;
const COLOR2: u32 = 0x28;
const COLOR3: u32 = 0x38;
const FADE_IN: u32 = 0x48;
const FADE_OUT: u32 = 0x4c;
const COLOR1_END: u32 = 0x50;
const COLOR2_START: u32 = 0x54;
const COLOR2_END: u32 = 0x58;
const COLOR3_START: u32 = 0x5c;

/// `00c31720` (unit `NiPSysModifier`): the `NiPSysModifier` constructor
/// body; `NiPSysModifier::~NiPSysModifier` (`00c31750`); `00c31780` (same
/// unit, `thiscall`, `(destination, cloning)`): its member copy;
/// `NiPSysModifier::LoadBinary` (`00c318b0`).
const PSYS_MODIFIER_CONSTRUCT: u32 = 0x00c3_1720;
const PSYS_MODIFIER_DESTRUCT: u32 = 0x00c3_1750;
const PSYS_MODIFIER_COPY_MEMBERS: u32 = 0x00c3_1780;
const PSYS_MODIFIER_LOAD_BINARY: u32 = 0x00c3_18b0;
/// `00a26df0` (unnamed in the engine map; `cdecl`, `(stream, &float)`):
/// reads one float.
const STREAM_READ_FLOAT: u32 = 0x00a2_6df0;
/// `NiColorA::LoadBinary` (`00a69800`, `thiscall` on the colour).
const COLOR_A_LOAD_BINARY: u32 = 0x00a6_9800;
/// `00aa13e0` (`cdecl`, one word): allocates from the Ni allocator;
/// `00aa1460` (`cdecl`, `(block, size)`): the sized delete.
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;

// Typed from 00c60240
/// Unnamed in the engine map: the `BSPSysSimpleColorModifier` constructor.
/// The `NiPSysModifier` constructor body (`00c31720`), the vtable, then the
/// three colours set to 0.0 (x87 `FLDZ`/`FSTP`). The percentages are left
/// as they are. Returns `this`.
pub fn fn_00c60240(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(PSYS_MODIFIER_CONSTRUCT, &args![this]);
    let object = this.addr();
    e.mem.set_u32(object, BS_PSYS_SIMPLE_COLOR_MODIFIER_VTABLE);
    for color in [COLOR1, COLOR2, COLOR3] {
        for k in 0..4 {
            e.mem.set_f32(object.wrapping_add(color + 4 * k), 0.0);
        }
    }
    this
}

// Typed from 00c60670
// Translation incomplete: 00c60670 - the C++ exception-unwinding frame (FS:[0] chain, handler at 00f30042, state variable) is not translated
/// `BSPSysSimpleColorModifier::CreateClone` (Xbox PDB): allocates 0x60
/// bytes, constructs a modifier in it when that succeeds (`00c60240`), runs
/// the member copy (`00c60700`) into it (into address 0 when the
/// allocation failed) and returns it.
pub fn bs_psys_simple_color_modifier_create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let block = e
        .call(NI_ALLOCATE, &args![BS_PSYS_SIMPLE_COLOR_MODIFIER_SIZE])
        .u32();
    let object = if block == 0 {
        Ptr::new(0)
    } else {
        typed_call!(FAMILY, 0x00c6_0240, fn_00c60240(e, Ptr::new(block)))
    };
    typed_call!(FAMILY, 0x00c6_0700, fn_00c60700(e, this, object, cloning));
    object
}

// Typed from 00c60700
/// Unnamed in the engine map: `BSPSysSimpleColorModifier`'s member copy
/// into `destination` for a clone made by `cloning`. The `NiPSysModifier`
/// copy (`00c31780`), the three colours word by word, then the six
/// percentages through the x87 stack.
pub fn fn_00c60700(e: &mut Engine, this: Ptr, destination: Ptr, cloning: u32) {
    e.call(
        PSYS_MODIFIER_COPY_MEMBERS,
        &args![this, destination, cloning],
    );
    let source = this.addr();
    let destination = destination.addr();
    for offset in (COLOR1..FADE_IN).step_by(4) {
        let word = e.mem.u32(source.wrapping_add(offset));
        e.mem.set_u32(destination.wrapping_add(offset), word);
    }
    for offset in (FADE_IN..BS_PSYS_SIMPLE_COLOR_MODIFIER_SIZE).step_by(4) {
        let value = x87_quiet_bits(e.mem.u32(source.wrapping_add(offset)));
        e.mem.set_u32(destination.wrapping_add(offset), value);
    }
}

// Typed from 00c607d0
// Translation incomplete: 00c607d0 - the C++ exception-unwinding frame (FS:[0] chain, handler at 00f3006c, state variable) is not translated
/// Unnamed in the engine map (the `BSPSysSimpleColorModifier` factory, no
/// arguments): allocates 0x60 bytes and constructs a modifier in it
/// (`00c60240`) when that succeeds. Returns it, or 0.
pub fn fn_00c607d0(e: &mut Engine) -> Ptr {
    let block = e
        .call(NI_ALLOCATE, &args![BS_PSYS_SIMPLE_COLOR_MODIFIER_SIZE])
        .u32();
    if block == 0 {
        return Ptr::new(0);
    }
    typed_call!(FAMILY, 0x00c6_0240, fn_00c60240(e, Ptr::new(block)))
}

// Typed from 00c60850
/// `BSPSysSimpleColorModifier::LoadBinary` (Xbox PDB):
/// `NiPSysModifier::LoadBinary`, the six percentages (`00a26df0` each, in
/// field order), then the three colours (`NiColorA::LoadBinary`).
pub fn bs_psys_simple_color_modifier_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(PSYS_MODIFIER_LOAD_BINARY, &args![this, stream]);
    let object = this.addr();
    for offset in (FADE_IN..BS_PSYS_SIMPLE_COLOR_MODIFIER_SIZE).step_by(4) {
        e.call(
            STREAM_READ_FLOAT,
            &args![stream, object.wrapping_add(offset)],
        );
    }
    for color in [COLOR1, COLOR2, COLOR3] {
        e.call(
            COLOR_A_LOAD_BINARY,
            &args![object.wrapping_add(color), stream],
        );
    }
}

// Typed from 00c60d10
/// `BSPSysSimpleColorModifier::_scalar_deleting_destructor_` (Xbox PDB):
/// `NiPSysModifier::~NiPSysModifier`, then the sized delete of 0x60 bytes
/// when bit 0 of `flags` is set. Returns `this`.
pub fn bs_psys_simple_color_modifier_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.call(PSYS_MODIFIER_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(
            NI_SIZED_DELETE,
            &args![this, BS_PSYS_SIMPLE_COLOR_MODIFIER_SIZE],
        );
    }
    this
}

/// `NiPSysModifier::SaveBinary` (`00c31950`), `NiPSysModifier::IsEqual` (`00c31830`) and
/// `NiPSysModifier::GetViewerStrings` (`00c319e0`), `thiscall` with one word.
const PSYS_MODIFIER_SAVE_BINARY: u32 = 0x00c3_1950;
const PSYS_MODIFIER_IS_EQUAL: u32 = 0x00c3_1830;
const PSYS_MODIFIER_GET_VIEWER_STRINGS: u32 = 0x00c3_19e0;
/// `NiStreamSaveBinary<float>` (`00a3da50`, `cdecl`, `(stream, &float)`).
const STREAM_SAVE_FLOAT: u32 = 0x00a3_da50;
/// `NiColorA::SaveBinary` (`00a698a0`, `thiscall` on the colour, `(stream)`), the colour
/// comparison `004a4cc0` (`thiscall` on a colour, `(&other)`, answers a byte) and
/// `NiColorA::GetViewerString` (`00a69720`, `thiscall` on the colour, `(label)`).
const COLOR_A_SAVE_BINARY: u32 = 0x00a6_98a0;
const COLOR_A_EQUAL: u32 = 0x004a_4cc0;
const COLOR_A_GET_VIEWER_STRING: u32 = 0x00a6_9720;
/// `NiGetViewerString` (`00a7d330`, `(name)`), its `(label, float)` form `00a7d550` and the
/// viewer-string array's add (`0096a610`, `thiscall`, `(&string)`).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
const VIEWER_STRINGS_ADD: u32 = 0x0096_a610;
/// The class's `ms_RTTI` (its first word is the class name) and the double the
/// percentages are shown multiplied by (`01017a40`, 100.0 in the exe).
const RTTI: u32 = 0x0120_4390;
const PERCENT_SCALE: u32 = 0x0101_7a40;
/// The viewer labels of the percentages (`fColor1EndPct`, `fColor2StartPct`,
/// `fColor2EndPct`, `fColor3StartPct`, `fFadeInPct`, `fFadeOutPct`, in the code's order)
/// and of the three colours.
const COLOR1_END_LABEL: u32 = 0x010c_3494;
const COLOR2_START_LABEL: u32 = 0x010c_3480;
const COLOR2_END_LABEL: u32 = 0x010c_3470;
const COLOR3_START_LABEL: u32 = 0x010c_345c;
const FADE_IN_LABEL: u32 = 0x010c_3450;
const FADE_OUT_LABEL: u32 = 0x010c_3440;
const COLOR1_LABEL: u32 = 0x010c_3438;
const COLOR2_LABEL: u32 = 0x010c_3430;
const COLOR3_LABEL: u32 = 0x010c_3428;

// Typed from 00c60950
/// `BSPSysSimpleColorModifier::SaveBinary` (Xbox PDB, engine map): `NiPSysModifier::SaveBinary`,
/// the six percentages from `fFadeInPct` to `fColor3StartPct` (`NiStreamSaveBinary<float>`,
/// in memory order), then the three colours (`NiColorA::SaveBinary`).
pub fn bs_psys_simple_color_modifier_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(PSYS_MODIFIER_SAVE_BINARY, &args![this, stream]);
    let object = this.addr();
    for field in [
        FADE_IN,
        FADE_OUT,
        COLOR1_END,
        COLOR2_START,
        COLOR2_END,
        COLOR3_START,
    ] {
        e.call(
            STREAM_SAVE_FLOAT,
            &args![stream, object.wrapping_add(field)],
        );
    }
    for color in [COLOR1, COLOR2, COLOR3] {
        e.call(
            COLOR_A_SAVE_BINARY,
            &args![object.wrapping_add(color), stream],
        );
    }
}

// Typed from 00c60a10
/// `BSPSysSimpleColorModifier::IsEqual` (Xbox PDB, engine map): `NiPSysModifier::IsEqual`,
/// then the six percentages in memory order (x87 `FUCOMPP`: unordered is not equal) and
/// the three colours (`004a4cc0` on the other's colour with this one's), all equal.
pub fn bs_psys_simple_color_modifier_is_equal(e: &mut Engine, this: Ptr, other: u32) -> bool {
    if e.call(PSYS_MODIFIER_IS_EQUAL, &args![this, other]).u8() == 0 {
        return false;
    }
    let object = this.addr();
    for field in [
        FADE_IN,
        FADE_OUT,
        COLOR1_END,
        COLOR2_START,
        COLOR2_END,
        COLOR3_START,
    ] {
        let theirs = x87_load32(e.mem.u32(other.wrapping_add(field)));
        let mine = x87_load32(e.mem.u32(object.wrapping_add(field)));
        if mine != theirs {
            return false;
        }
    }
    for color in [COLOR1, COLOR2, COLOR3] {
        let equal = e
            .call(
                COLOR_A_EQUAL,
                &args![other.wrapping_add(color), object.wrapping_add(color)],
            )
            .u8();
        if equal == 0 {
            return false;
        }
    }
    true
}

// Typed from 00c60b20
/// `BSPSysSimpleColorModifier::GetViewerStrings` (Xbox PDB, engine map):
/// `NiPSysModifier::GetViewerStrings`, the class name, each percentage times the double at
/// `01017a40` (x87 `FMUL`, stored as a `float`) with its label, then each colour's own
/// viewer string (`NiColorA::GetViewerString`), each added to the list.
pub fn bs_psys_simple_color_modifier_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(PSYS_MODIFIER_GET_VIEWER_STRINGS, &args![this, strings]);
    let object = this.addr();
    // The ten string locals, from EBP-0x28 (the last) to EBP-4 (the first).
    e.with_stack(0x28, |e, slots| {
        let mut slot = slots.addr().wrapping_add(0x24);
        let name = e.global::<u32>(RTTI);
        let text = e.call(NI_GET_VIEWER_STRING, &args![name]).u32();
        e.mem.set_u32(slot, text);
        e.call(VIEWER_STRINGS_ADD, &args![strings, slot]);
        let scale = e.mem.f64(PERCENT_SCALE);
        for (field, label) in [
            (COLOR1_END, COLOR1_END_LABEL),
            (COLOR2_START, COLOR2_START_LABEL),
            (COLOR2_END, COLOR2_END_LABEL),
            (COLOR3_START, COLOR3_START_LABEL),
            (FADE_IN, FADE_IN_LABEL),
            (FADE_OUT, FADE_OUT_LABEL),
        ] {
            let value = rounded(x87_load32(e.mem.u32(object.wrapping_add(field))) * scale);
            let shown = x87_quiet_bits(store_float(value));
            let text = e
                .call(NI_GET_VIEWER_STRING_FLOAT, &args![label, shown])
                .u32();
            slot = slot.wrapping_sub(4);
            e.mem.set_u32(slot, text);
            e.call(VIEWER_STRINGS_ADD, &args![strings, slot]);
        }
        for (color, label) in [
            (COLOR1, COLOR1_LABEL),
            (COLOR2, COLOR2_LABEL),
            (COLOR3, COLOR3_LABEL),
        ] {
            let text = e
                .call(
                    COLOR_A_GET_VIEWER_STRING,
                    &args![object.wrapping_add(color), label],
                )
                .u32();
            slot = slot.wrapping_sub(4);
            e.mem.set_u32(slot, text);
            e.call(VIEWER_STRINGS_ADD, &args![strings, slot]);
        }
    });
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00c6_0950,
            bs_psys_simple_color_modifier_save_binary(Ptr, Ptr)
        ),
        entry!(0x00c6_0a10, bs_psys_simple_color_modifier_is_equal(Ptr, u32)-> bool),
        entry!(
            0x00c6_0b20,
            bs_psys_simple_color_modifier_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00c6_0d40, fn_00c60d40(Ptr)-> u32),
        entry!(0x00c6_0910, fn_00c60910(Ptr, Ptr)),
        entry!(0x00c6_0930, fn_00c60930(Ptr, Ptr)-> u8),
        entry!(0x00c6_0240, fn_00c60240(Ptr)-> Ptr),
        entry!(0x00c6_0670, bs_psys_simple_color_modifier_create_clone(Ptr, u32)-> Ptr),
        entry!(0x00c6_0700, fn_00c60700(Ptr, Ptr, u32)),
        entry!(0x00c6_07d0, fn_00c607d0()-> Ptr),
        entry!(
            0x00c6_0850,
            bs_psys_simple_color_modifier_load_binary(Ptr, Ptr)
        ),
        entry!(0x00c6_0d10, bs_psys_simple_color_modifier_scalar_deleting_destructor(Ptr, u32)-> Ptr),
    ]
}
