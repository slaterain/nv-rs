use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine, Ptr};

use super::{copy_words, extra_list, FORM_TYPE};

// Translated from 00572160 (decompiled, FalloutNV.exe 1.4.0.525)
/// Releases the attached effects of the node `this`.
// Typed from 00572160
pub fn fn_00572160(e: &mut Engine, this: Ptr) {
    let array = this.addr() + 0x9c;
    let count = e.call(0x0065_8930, &args![array]).u32();
    let mut index = 0u32;
    while index < count {
        let slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, array, index)
        );
        let effect = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
        if effect != 0 {
            e.call(0x0050_f5a0, &args![effect]);
        }
        index += 1;
    }
    e.call(0x004d_ffa0, &args![array]);
}

// Translated from 005721e0 (decompiled, FalloutNV.exe 1.4.0.525)
/// True when either of the bytes at `+0x64f` and `+0x64d` of the player is set.
pub fn fn_005721e0(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr() + 0x64f) != 0 || e.mem.u8(this.addr() + 0x64d) != 0
}

// Translated from 00572220 (decompiled, FalloutNV.exe 1.4.0.525)
/// Stores `value` in the byte at `011dcfa7` (cdecl).
// Typed from 00572220
pub fn fn_00572220(e: &mut Engine, value: u8) {
    e.set_global(0x011d_cfa7, value);
}

// Translated from 00572230 (decompiled, FalloutNV.exe 1.4.0.525)
/// `TESObjectREFR::MarkAsPickedUp` (Xbox PDB).
// Typed from 00572230
pub fn tes_object_refr_mark_as_picked_up(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let extra = extra_list(e, me);
    let dropper = e.call(0x0041_de00, &args![extra]).u32();
    if dropper != 0 {
        let dropper_extra = extra_list(e, dropper);
        e.call(0x0041_e0d0, &args![dropper_extra, me]);
    }
    tes_object_refr_mark_as_deleted(e, this);
}

// Translated from 00572270 (decompiled, FalloutNV.exe 1.4.0.525)
/// `TESObjectREFR::MarkAsDeleted` (Xbox PDB): three virtual calls on the reference.
// Typed from 00572270
pub fn tes_object_refr_mark_as_deleted(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    e.vcall(me, 0xc4, &args![1u32]);
    e.vcall(me, 0xc8, &args![1u32]);
    e.vcall(me, 0x1cc, &args![0u32, 0u32]);
}

// Translated from 005722c0 (decompiled, FalloutNV.exe 1.4.0.525)
/// `TESObjectREFR::IsDead` (Xbox PDB).
// Typed from 005722c0
pub fn tes_object_refr_is_dead(e: &mut Engine, this: Ptr, _unused_1: u32) -> bool {
    let me = this.addr();
    if super::is_actor(e, me) && typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, me)) != 7
    {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me));
        let health = e.call(0x0048_73d0, &args![base]).u32();
        let health = f64::from(health as f32);
        health <= e.global::<f64>(0x0101_2060)
    } else {
        e.call(0x0047_7ba0, &args![me]).bool()
    }
}

// Translated from 00572380 (decompiled, FalloutNV.exe 1.4.0.525)
/// Distance from the reference `this` to the position `position`.
// Typed from 00572380
pub fn fn_00572380(e: &mut Engine, this: Ptr, position: u32) -> f32 {
    let me = this.addr();
    e.with_stack(0xc, |e, difference| {
        // OBJ_REFR::Location (Xbox PDB) +0x30
        e.call(0x0043_9ef0, &args![position, difference, me + 0x30]);
        e.call(0x0045_7990, &args![difference]).f32()
    })
}

// Translated from 005723b0 (decompiled, FalloutNV.exe 1.4.0.525)
/// `TESObjectREFR::GetDistanceFromReference` (Xbox PDB).
// Typed from 005723b0
pub fn tes_object_refr_get_distance_from_reference(
    e: &mut Engine,
    this: Ptr,
    other: Ptr,
    include_disabled: u8,
    ignore_cells: u8,
) -> f32 {
    let me = this.addr();
    let other = other.addr();
    let far_away = e.global::<f32>(0x0101_6970);
    if other == 0 {
        return far_away;
    }
    if typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, other))
        && include_disabled == 0
    {
        return far_away;
    }
    if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, other)) {
        return far_away;
    }
    let mut same_space = true;
    if ignore_cells == 0 {
        let mut interior_checked = false;
        let other_cell = e.call(super::GET_PARENT_CELL, &args![other]).u32();
        let this_cell = e.call(super::GET_PARENT_CELL, &args![me]).u32();
        if other_cell != 0
            && this_cell != 0
            && (e.call(0x0042_5fd0, &args![other_cell]).bool()
                || e.call(0x0042_5fd0, &args![this_cell]).bool())
        {
            if other_cell != this_cell {
                same_space = false;
            }
            interior_checked = true;
        }
        if same_space && !interior_checked {
            let other_space = if other_cell != 0 {
                e.call(0x0054_ddd0, &args![other_cell]).u32()
            } else {
                e.call(0x0057_5d70, &args![me]).u32()
            };
            let this_space = if this_cell != 0 {
                e.call(0x0054_ddd0, &args![this_cell]).u32()
            } else {
                e.call(0x0057_5d70, &args![other]).u32()
            };
            if other_space != this_space || other_space == 0 {
                same_space = false;
            }
        }
    }
    if same_space || ignore_cells != 0 {
        let position = e.vcall(other, 0x1f4, &args![]).u32();
        fn_00572380(e, this, position)
    } else {
        far_away
    }
}

// Translated from 00572500 (decompiled, FalloutNV.exe 1.4.0.525)
/// `TESObjectREFR::GetDeltaForAngle` (Xbox PDB).
// Typed from 00572500
pub fn tes_object_refr_get_delta_for_angle(e: &mut Engine, this: Ptr, out: Ptr, angle: f32) -> Ptr {
    let me = this.addr();
    let rotation = e.call(0x0043_0830, &args![me]).u32();
    #[allow(clippy::cast_possible_truncation)] // The exe stores the result as float.
    let sum = (f64::from(e.mem.f32(rotation + 8)) + f64::from(angle)) as f32;
    let clamped = e.call(0x004b_1480, &args![sum]).f32();
    e.with_stack(0x3c, |e, frame| {
        let vector = frame.addr();
        let rotated_copy = vector + 0xc;
        let matrix = vector + 0x18;
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, vector, 0.0f32, 1.0f32, 0.0f32)
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
        e.call(0x004a_0c90, &args![matrix, clamped]);
        let rotated = e
            .call(0x004b_4500, &args![matrix, rotated_copy, vector])
            .u32();
        copy_words(e, vector, rotated, 3);
        e.call(0x004a_0c10, &args![vector]);
        copy_words(e, out.addr(), vector, 3);
    });
    out
}

// Translated from 005725b0 (decompiled, FalloutNV.exe 1.4.0.525)
/// True when the form type of the reference is in `0x3d..=0x40` or is `0x69`.
pub fn fn_005725b0(e: &mut Engine, this: Ptr) -> bool {
    let kind = e.call(FORM_TYPE, &args![this]).i32();
    (0x3d..=0x40).contains(&kind) || kind == 0x69
}

// Translated from 005725f0 (decompiled, FalloutNV.exe 1.4.0.525)
/// `ExtraDataList` accessor `00418250` on the reference's extra list.
pub fn fn_005725f0(e: &mut Engine, this: Ptr) -> u32 {
    let extra = extra_list(e, this.addr());
    e.call(0x0041_8250, &args![extra]).u32()
}

// Translated from 005726c0 (decompiled, FalloutNV.exe 1.4.0.525)
/// Constructor of the 8-byte holder: `00633c90(this, 0)`; returns `this`.
// Typed from 005726c0
pub fn fn_005726c0(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(0x0063_3c90, &args![this, 0u32]);
    this
}

/// What `fn_00572610` and `fn_00572770` share: allocates the 8-byte holder,
/// constructs it, stores `value` in it, and passes it to `setter`.
fn store_light_holder(e: &mut Engine, me: u32, value: u32, setter: u32) {
    let holder = e.call(0x0040_1000, &args![8u32]).u32();
    let holder = if holder == 0 {
        0
    } else {
        fn_005726c0(e, Ptr::new(holder)).addr()
    };
    e.call(0x0066_b0d0, &args![holder, value]);
    e.mem.set_f32(holder + 4, 1.0);
    let extra = extra_list(e, me);
    e.call(setter, &args![extra, holder]);
}

// Translated from 00572610 (decompiled, FalloutNV.exe 1.4.0.525)
/// Creates the 8-byte holder around `value` and hands it to `00418e30`.
// Typed from 00572610
pub fn fn_00572610(e: &mut Engine, this: Ptr, value: u32) {
    store_light_holder(e, this.addr(), value, 0x0041_8e30);
}

// Translated from 005726e0 (decompiled, FalloutNV.exe 1.4.0.525)
/// `TESObjectREFR::SetLight` (Xbox PDB).
// Typed from 005726e0
pub fn tes_object_refr_set_light(e: &mut Engine, _this: Ptr, node: u32, flag: u8) {
    if node == 0 {
        return;
    }
    let off = e.call(0x004a_ae30, &args![node, 0x0103_0e54u32]).u32();
    if off != 0 {
        e.call(0x0045_0f90, &args![off, u32::from(flag)]);
    }
    let on = e.call(0x004a_ae30, &args![node, 0x0103_0e48u32]).u32();
    if on != 0 {
        e.call(0x0045_0f90, &args![on, u32::from(flag == 0)]);
    }
}

// Translated from 00572750 (decompiled, FalloutNV.exe 1.4.0.525)
/// `TESObjectREFR::GetSpellEffectLight` (Xbox PDB).
// Typed from 00572750
pub fn tes_object_refr_get_spell_effect_light(e: &mut Engine, this: Ptr) -> u32 {
    let extra = extra_list(e, this.addr());
    e.call(0x0041_8280, &args![extra]).u32()
}

// Translated from 00572770 (decompiled, FalloutNV.exe 1.4.0.525)
/// Same as `fn_00572610` with the setter `00418f60`.
// Typed from 00572770
pub fn fn_00572770(e: &mut Engine, this: Ptr, value: u32) {
    store_light_holder(e, this.addr(), value, 0x0041_8f60);
}

/// The light holder the extra list keeps for the reference.
fn light_holder(e: &mut Engine, me: u32, spell_effect: bool) -> u32 {
    let extra = extra_list(e, me);
    if spell_effect {
        e.call(0x0041_8280, &args![extra]).u32()
    } else {
        e.call(0x0041_8250, &args![extra]).u32()
    }
}

// Translated from 00572820 (decompiled, FalloutNV.exe 1.4.0.525)
/// For a reference whose base object has form type `0x1e`, calls `0050de20`.
// Typed from 00572820
pub fn fn_00572820(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let extra = extra_list(e, me);
    let light = e.call(0x0041_8250, &args![extra]).u32();
    let mut base_light = 0u32;
    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me)) != 0 {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me));
        if e.call(FORM_TYPE, &args![base]).i32() == 0x1e {
            base_light = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me));
        }
    }
    if light != 0 && base_light != 0 {
        e.call(0x0050_de20, &args![base_light, light, 0u32]);
    }
    let extra = extra_list(e, me);
    let spell_light = e.call(0x0041_8280, &args![extra]).u32();
    if spell_light != 0 && base_light != 0 {
        e.call(0x0050_de20, &args![base_light, spell_light, 0u32]);
    }
}

// Translated from 005728c0 (decompiled, FalloutNV.exe 1.4.0.525)
/// Adds the light of the reference to the shadow scene node.
// Typed from 005728c0
pub fn fn_005728c0(e: &mut Engine, this: Ptr, spell_effect: u8) {
    let me = this.addr();
    if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, me))
        || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, me))
    {
        return;
    }
    let light = light_holder(e, me, spell_effect != 0);
    if light == 0 || typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, light)) == 0 {
        return;
    }
    let extra = extra_list(e, me);
    if e.call(0x0041_f810, &args![extra]).u32() != 0 {
        let extra = extra_list(e, me);
        if e.call(0x0041_f810, &args![extra]).u32() == 0 {
            return;
        }
        let extra = extra_list(e, me);
        let lit_water = e.call(0x0041_f810, &args![extra]).u32();
        if !typed_call!(
            leaf::FAMILY,
            0x0082_56d0,
            leaf::both_words_zero(e, lit_water)
        ) {
            return;
        }
    }
    let mut shadow = 1u8;
    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me)) != 0 {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me));
        if e.call(FORM_TYPE, &args![base]).i32() == 0x1e {
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me));
            shadow = e.call(0x0050_dd90, &args![base]).u8();
        }
    }
    let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, light));
    let scene = e.call(0x0045_0b80, &args![0u32]).u32();
    e.call(0x00b5_c940, &args![scene, node, u32::from(shadow)]);
}

// Translated from 005729e0 (decompiled, FalloutNV.exe 1.4.0.525)
/// `TESObjectREFR::RemoveLight` (Xbox PDB).
// Typed from 005729e0
pub fn tes_object_refr_remove_light(e: &mut Engine, this: Ptr, spell_effect: u8) {
    let light = light_holder(e, this.addr(), spell_effect != 0);
    if light != 0 && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, light)) != 0 {
        let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, light));
        let scene = e.call(0x0045_0b80, &args![0u32]).u32();
        e.call(0x00b5_eed0, &args![scene, node]);
    }
}

// Translated from 00572a50 (decompiled, FalloutNV.exe 1.4.0.525)
/// `TESObjectREFR::KillLight` (Xbox PDB).
// Typed from 00572a50
pub fn tes_object_refr_kill_light(e: &mut Engine, this: Ptr, spell_effect: u8) {
    let me = this.addr();
    let light = light_holder(e, me, spell_effect != 0);
    if light != 0 {
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, light)) != 0 {
            let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, light));
            let scene = e.call(0x0045_0b80, &args![0u32]).u32();
            e.call(0x00b5_eed0, &args![scene, node]);
            e.call(0x0066_b0d0, &args![light, 0u32]);
        }
        let extra = extra_list(e, me);
        if spell_effect != 0 {
            e.call(0x0041_ae50, &args![extra]);
        } else {
            e.call(0x0041_ae30, &args![extra]);
        }
    }
}

// Translated from 00572b00 (decompiled, FalloutNV.exe 1.4.0.525)
/// Reads the `NiPoint3` at `+0x18` of the extra data of type `0xf`.
// Typed from 00572b00
pub fn fn_00572b00(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let me = this.addr();
    let extra = extra_list(e, me);
    e.call(0x0041_b080, &args![extra, out, me]);
    out
}

// Translated from 00572b30 (decompiled, FalloutNV.exe 1.4.0.525)
/// Reads the `NiPoint3` at `+0xc` of the extra data of type `0xf`.
// Typed from 00572b30
pub fn fn_00572b30(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let me = this.addr();
    let extra = extra_list(e, me);
    e.call(0x0041_b0d0, &args![extra, out, me]);
    out
}

// Translated from 00572b60 (decompiled, FalloutNV.exe 1.4.0.525)
/// Stores the starting position and rotation in the extra data of type `0xf`.
// Typed from 00572b60
pub fn fn_00572b60(e: &mut Engine, this: Ptr, x: u32, y: u32, z: u32) {
    let me = this.addr();
    e.with_stack(0x10, |e, guard| {
        e.call(
            0x0040_4eb0,
            &args![guard, 0x31u32, 1u32, 0x0102_fc20u32, 0x3b01u32],
        );
        // the vector argument lives in the caller's stack words
        let given = e.with_stack(0xc, |e, vector| {
            e.mem.set_u32(vector.addr(), x);
            e.mem.set_u32(vector.addr() + 4, y);
            e.mem.set_u32(vector.addr() + 8, z);
            e.call(0x0043_9090, &args![vector, 0x011f_426cu32]).bool()
        });
        let (px, py, pz) = if given {
            (x, y, z)
        } else {
            let position = e.vcall(me, 0x1f4, &args![]).u32();
            (
                e.mem.u32(position),
                e.mem.u32(position + 4),
                e.mem.u32(position + 8),
            )
        };
        e.with_stack(0xc, |e, result| {
            let extra = extra_list(e, me);
            e.call(0x0041_b180, &args![extra, result, me, px, py, pz]);
        });
        let rotation = e.call(0x0043_0830, &args![me]).u32();
        let (rx, ry, rz) = (
            e.mem.u32(rotation),
            e.mem.u32(rotation + 4),
            e.mem.u32(rotation + 8),
        );
        e.with_stack(0xc, |e, result| {
            let extra = extra_list(e, me);
            e.call(0x0041_b120, &args![extra, result, me, rx, ry, rz]);
        });
        e.call(0x0040_4ee0, &args![guard]);
    });
}

// Translated from 00572c80 (decompiled, FalloutNV.exe 1.4.0.525)
/// True when the form id is above `0xfeffffff` as `TESDataHandler` says.
// Typed from 00572c80
pub fn fn_00572c80(e: &mut Engine, this: Ptr) -> bool {
    let me = this.addr();
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, me));
    let handler = e.global::<u32>(super::GLOBAL_DATA_HANDLER);
    if e.call(0x0046_9860, &args![handler, id]).bool() {
        return true;
    }
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me));
    match e.call(FORM_TYPE, &args![base]).i32() {
        0x20 => e.call(0x0044_4ed0, &args![me]).bool(),
        0x21 | 0x25..=0x27 => false,
        _ => true,
    }
}
