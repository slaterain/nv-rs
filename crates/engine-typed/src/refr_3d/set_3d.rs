use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine, Ptr};

use super::detach::fn_0056fcb0;
use super::equip::tes_object_refr_remove_weapon;
use super::Frame;
use super::{
    base_form, extra_list, form_type, get_3d, is_actor, model_loader, with_frame, CANCEL_REFERENCE,
    FAMILY, GET_SCALE, GLOBAL_LOADING_OBJECT, GLOBAL_PLAYER, GLOBAL_PORTAL_MARKER_BASE,
    GLOBAL_ROOM_MARKER_BASE, GLOBAL_SAVE_LOAD, GLOBAL_TES, NODE_PARENT, NODE_UPDATE,
    OBJECT_PROCESS_LISTS, UPDATE_DATA_CONSTRUCTOR,
};

// Translated from 005702e0 (decompiled, FalloutNV.exe 1.4.0.525)
/// `TESObjectREFR::Set3D` (Xbox PDB, virtual at `+0x1cc`): replaces the 3D
/// of the reference with `new_node` (null to unload it). Overridable: call
/// with `e.call`, not `typed_call!`.
// Typed from 005702e0
pub fn tes_object_refr_set_3d(e: &mut Engine, this: Ptr, new_node: u32, log_unload: bool) {
    let me = this.addr();
    if get_3d(e, me) == new_node {
        if new_node == 0 {
            let loader = model_loader(e);
            e.call(CANCEL_REFERENCE, &args![loader, me]);
            e.call(0x0057_9ac0, &args![me, 0u32]);
        }
        return;
    }
    if new_node != 0 {
        engine_core::hitch::one(engine_core::hitch::Count::Refs3dAttached);
    }
    let current = get_3d(e, me);
    if current != 0 {
        let current = get_3d(e, me);
        if e.call(NODE_PARENT, &args![current]).u32() == 0 {
            let loader = model_loader(e);
            e.call(CANCEL_REFERENCE, &args![loader, me]);
        }
    }
    // TESObjectREFR::pLoadedData (Xbox PDB) +0x64, LOADED_REF_DATA's 3D at +0x14
    let loaded = e.mem.u32(me + 0x64);
    if loaded != 0
        && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, loaded + 0x14)) != 0
        && new_node == 0
        && is_actor(e, me)
        && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, me)) != 0
        && (e.call(0x0093_1850, &args![me]).u32() as i32) <= 1
    {
        if log_unload {
            let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, loaded + 0x14));
            let name = e.call(0x0041_3f40, &args![node]).u32();
            let name = e.call(0x0043_b1b0, &args![name]).u32();
            e.call(0x005b_5e40, &args![0x0103_0df8u32, name]);
        }
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, me));
        e.vcall(process, 0x79c, &args![0u32]);
        e.vcall(process, 0x794, &args![0u32]);
        e.vcall(process, 0x7a4, &args![0u32]);
        e.call(0x0092_b7f0, &args![process]);
    }
    let loaded = e.mem.u32(me + 0x64);
    if loaded != 0 {
        e.mem.set_u32(loaded + 4, 0);
    }
    let extra = extra_list(e, me);
    let primitive = e.call(super::GET_PRIMITIVE, &args![extra]).u32();
    if new_node == 0 && primitive != 0 {
        e.call(0x004a_4c50, &args![primitive]);
    }
    if new_node == 0 {
        typed_call!(FAMILY, 0x0056_fcb0, fn_0056fcb0(e, this));
    }
    with_frame(e, |e, f| {
        let data = e.call(0x0089_1170, &args![me]).u32();
        // OBJ_REFR::Location (Xbox PDB) +0x10 of the data
        super::copy_words(e, f.at(-0x4c), data + 0x10, 3);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, f.at(-0x3c)));
        let mut scale = e.call(GET_SCALE, &args![me]).f32();
        let mut parent = 0u32;
        let mut actor = 0u32;
        if is_actor(e, me) {
            actor = me;
        }
        if get_3d(e, me) != 0 && new_node != 0 {
            let base = e.mem.u32(me + 0x20);
            if base != 0 && form_type(e, base) == 0x25 {
                return;
            }
        }
        if e.call(0x0045_2370, &args![me]).bool() {
            let extra = extra_list(e, me);
            let health = e.call(0x0041_b6b0, &args![extra]).f64();
            if health != e.global::<f64>(0x0101_2060) {
                if get_3d(e, me) != 0 && new_node == 0 {
                    let base = base_form(e, me);
                    let destruction = e.call(0x0047_5400, &args![base]).u32();
                    e.call(0x0047_78a0, &args![destruction]);
                } else if new_node != 0 && get_3d(e, me) == 0 {
                    let first = base_form(e, me);
                    let second = base_form(e, me);
                    let destruction = e.call(0x0047_5400, &args![second]).u32();
                    e.call(0x0047_7780, &args![destruction, first]);
                }
            }
        }
        let old = f.at(-0x18);
        let current = get_3d(e, me);
        e.call(0x0063_3c90, &args![old, current]);
        let old_node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
        if old_node == 0 {
            if new_node == 0 {
                let loader = model_loader(e);
                e.call(CANCEL_REFERENCE, &args![loader, me]);
            }
        } else {
            let old_node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
            parent = e.call(NODE_PARENT, &args![old_node]).u32();
            if parent != 0 {
                let base = e.mem.u32(me + 0x20);
                let leave_attached = e.call(0x0040_77c0, &args![me]).bool()
                    && base != 0
                    && form_type(e, base) == 0x25;
                if !leave_attached {
                    if e.call(0x008c_7aa0, &args![]).bool() {
                        let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
                        let manager = e.call(0x0045_37b0, &args![]).u32();
                        e.call(0x0087_ac60, &args![manager, node]);
                    } else {
                        let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
                        e.vcall(parent, 0xe8, &args![node]);
                    }
                }
                // the transform of the node being replaced
                let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
                let translate = e.call(0x0043_c490, &args![node]).u32();
                super::copy_words(e, f.at(-0x4c), translate, 3);
                let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
                let rotate = e.call(0x006a_9540, &args![node]).u32();
                super::copy_words(e, f.at(-0x3c), rotate, 9);
                let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
                scale = e.call(0x009c_dae0, &args![node]).f32();
            }
            let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
            let scene = e.call(0x0045_0b80, &args![0u32]).u32();
            e.call(0x00b5_b1c0, &args![scene, node]);
            if e.vcall(me, 0xfc, &args![]).bool() {
                let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
                let scene = e.call(0x0045_0b80, &args![0u32]).u32();
                e.call(0x00b5_edf0, &args![scene, node]);
            }
            if new_node == 0 {
                unload_old_3d(e, f, me, actor, old);
            }
            let cell = e.mem.u32(me + 0x40);
            let in_cell = fn_00570ec0(e, Ptr::new(cell));
            if cell == 0 || !in_cell {
                e.call(0x0097_49b0, &args![OBJECT_PROCESS_LISTS, me]);
                let count = fn_00570f60(e);
                if (count as i32) > 0 {
                    e.call(0x008c_ddd0, &args![me, 1u32]);
                }
            }
            if actor == 0 || actor == e.global::<u32>(GLOBAL_PLAYER) {
                let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
                e.call(0x00c4_5830, &args![node]);
            } else {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                if process != 0
                    && (typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) as i32)
                        <= 1
                {
                    e.vcall(process, 0x4fc, &args![0u32]);
                }
                let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
                e.call(0x0086_8660, &args![node]);
            }
            let held_by_loader = e.call(0x0045_23e0, &args![me, 4u32]).bool();
            e.call(0x0066_b0d0, &args![old, 0u32]);
            fn_00570f70(e, this, 0);
            let base = e.mem.u32(me + 0x20);
            if new_node == 0 && base != 0 {
                if e.call(0x0056_51e0, &args![me]).bool() {
                    let loader = model_loader(e);
                    e.call(CANCEL_REFERENCE, &args![loader, me]);
                } else if !held_by_loader {
                    let base = e.mem.u32(me + 0x20);
                    e.vcall(base, 0x150, &args![me]);
                }
            }
        }
        if new_node == 0 {
            e.call(0x0057_9ac0, &args![me, 0u32]);
        }
        fn_00570f70(e, this, new_node);
        if new_node != 0 && parent != 0 {
            e.call(0x0044_0460, &args![new_node, f.at(-0x4c)]);
            e.call(0x0043_fa80, &args![new_node, f.at(-0x3c)]);
            e.call(0x0044_0490, &args![new_node, scale]);
            e.vcall(parent, 0xdc, &args![new_node, 1u32]);
            e.call(0x00c6_bd00, &args![new_node, 1u32]);
            e.call(0x00a5_a040, &args![new_node]);
            e.call(
                UPDATE_DATA_CONSTRUCTOR,
                &args![f.at(-0x88), 0.0f32, 0u32, 0u32],
            );
            e.call(NODE_UPDATE, &args![new_node, f.at(-0x88)]);
        }
        let base = e.mem.u32(me + 0x20);
        if new_node != 0 && base != 0 && form_type(e, base) != 0x25 {
            e.call(0x0056_c7d0, &args![new_node, me]);
        }
        let save_load = e.global::<u32>(GLOBAL_SAVE_LOAD);
        if !e.call(0x0047_c850, &args![save_load]).bool()
            && new_node == 0
            && e.call(0x0056_8e50, &args![me]).u32() != 0
        {
            // the teleport data of the reference and the cell it leads to
            let teleport = e.call(0x0056_8e50, &args![me]).u32();
            if e.call(0x0043_a2b0, &args![teleport]).u32() != 0 {
                let teleport = e.call(0x0056_8e50, &args![me]).u32();
                let cell = e.call(0x0043_a2b0, &args![teleport]).u32();
                e.call(0x0055_1480, &args![cell, 0u32]);
            }
        }
        if e.vcall(me, 0x15c, &args![]).bool() {
            let manager = e.call(0x006c_0720, &args![]).u32();
            if new_node != 0 {
                e.call(0x006c_0c30, &args![manager, me]);
            } else {
                e.call(0x006c_0c80, &args![manager, me]);
            }
        }
        if new_node == 0 && base_form(e, me) != 0 {
            let base = base_form(e, me);
            if form_type(e, base) == 0x1c {
                let manager = e.call(0x006c_0720, &args![]).u32();
                e.call(0x006c_1060, &args![manager, me]);
            }
        }
        e.call(0x0045_cec0, &args![old]);
    });
}

/// The part of `Set3D` that runs when the 3D is being unloaded and the
/// reference had a 3D.
fn unload_old_3d(e: &mut Engine, f: &Frame, me: u32, actor: u32, old: u32) {
    let mut owner_has_flag = false;
    let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
    let owner = e.vcall(node, 0x10, &args![]).u32();
    if owner != 0 {
        e.call(0x0056_c7d0, &args![owner, 0u32]);
        owner_has_flag = fn_00570ee0(e, Ptr::new(owner));
    }
    let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
    if fn_00570ea0(e, Ptr::new(node)) {
        let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
        let name = e.vcall(node, 0xc, &args![]).u32();
        e.call(0x0057_8250, &args![name]);
    }
    e.call(0x0056_8480, &args![me]);
    e.call(0x009c_9e90, &args![0x011f_2250u32, me]);
    if !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, me)) {
        let loading = e.global::<u32>(GLOBAL_LOADING_OBJECT);
        if e.call(0x0057_0f00, &args![loading]).bool() {
            let change = change_flags(e, 4);
            if e.call(0x0084_a6d0, &args![loading, me, change]).bool() {
                e.call(0x0044_dee0, &args![f.at(-0x64)]);
                e.call(0x0086_5020, &args![f.at(-0x64), me]);
                let buffer =
                    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, f.at(-0x64)));
                let extra = super::extra_list(e, me);
                e.call(0x0042_2ac0, &args![extra, buffer]);
            }
            let change = change_flags(e, 0x1000_0000);
            if e.call(0x0084_a6d0, &args![loading, me, change]).bool() {
                let mut has_animation = false;
                if !super::is_actor(e, me) {
                    has_animation = e.call(0x0056_3530, &args![me]).bool();
                }
                if has_animation {
                    e.call(0x0044_dee0, &args![f.at(-0x6c)]);
                    e.call(0x0086_4f20, &args![f.at(-0x6c), me]);
                    let buffer =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, f.at(-0x6c)));
                    let extra = super::extra_list(e, me);
                    e.call(0x0042_2940, &args![extra, buffer]);
                } else {
                    e.vcall(me, 0x4c, &args![0x1000_0000u32]);
                }
            }
        }
    }
    // KillLight and SetAnimation
    e.call(0x0057_2a50, &args![me, 0u32]);
    e.call(0x0057_2e50, &args![me, 0u32]);
    if actor != 0 {
        typed_call!(
            FAMILY,
            0x0057_1b50,
            tes_object_refr_remove_weapon(e, Ptr::new(me))
        );
        e.call(0x0045_34f0, &args![me, 0u32]);
        e.call(0x0048_3710, &args![me]);
        e.call(0x0048_3710, &args![me]);
    }
    e.vcall(me, 0x1f0, &args![0u32]);
    let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
    let name = e.vcall(node, 0xc, &args![]).u32();
    let has_addon_flags = e.call(0x0057_84b0, &args![name]).bool();
    e.call(0x0056_c880, &args![me, 2u32, u32::from(has_addon_flags)]);
    if has_addon_flags {
        let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
        e.call(0x0057_8300, &args![node]);
    }
    if actor != 0 {
        let controller = e.call(0x0093_06d0, &args![actor]).u32();
        if controller != 0 {
            e.call(0x00c6_d7a0, &args![controller, 0u32]);
        }
        if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            e.vcall(process, 0x5f4, &args![0u32]);
        }
        // Actor +0xac: an owned object deleted with its deleting destructor
        let owned = e.mem.u32(actor + 0xac);
        if owned != 0 {
            e.vcall(owned, 0, &args![1u32]);
            e.mem.set_u32(actor + 0xac, 0);
        }
        // Actor +0xb0: bhkRagdollPenetrationUtil::Clear's owner
        let ragdoll = e.mem.u32(actor + 0xb0);
        if ragdoll != 0 {
            e.call(0x00ca_20e0, &args![ragdoll]);
        }
    }
    if owner_has_flag || e.vcall(me, 0x224, &args![]).bool() || e.vcall(me, 0xfc, &args![]).bool() {
        let node = super::node_of(e, me);
        let audio = e.call(0x0045_3a70, &args![]).u32();
        e.call(0x00ad_8570, &args![audio, node, 0.0f32, 0u32]);
    }
    e.call(0x0057_a3c0, &args![me, 1u32]);
}

/// A `BGSChangeFlags`-style by-value change mask.
fn change_flags(e: &mut Engine, value: u32) -> u32 {
    e.with_stack(4, |e, slot| {
        e.call(0x008c_71b0, &args![slot, value]);
        e.mem.u32(slot.addr())
    })
}

// Translated from 00570ea0 (decompiled, FalloutNV.exe 1.4.0.525)
/// Tests flag `0x20000` of the node `this`.
// Typed from 00570ea0
pub fn fn_00570ea0(e: &mut Engine, this: Ptr) -> bool {
    typed_call!(
        leaf::FAMILY,
        0x0045_6630,
        leaf::flags_at_30_any(e, this, 0x2_0000u32)
    )
}

// Translated from 00570ec0 (decompiled, FalloutNV.exe 1.4.0.525)
/// True when `00450fd0` (the byte at `+0x26`) of the cell `this` is 1.
// Typed from 00570ec0
pub fn fn_00570ec0(e: &mut Engine, this: Ptr) -> bool {
    e.call(0x0045_0fd0, &args![this]).u32() == 1
}

// Translated from 00570ee0 (decompiled, FalloutNV.exe 1.4.0.525)
/// Wrapper of `00570ea0` (flag `0x20000` of the node `this`).
// Typed from 00570ee0
pub fn fn_00570ee0(e: &mut Engine, this: Ptr) -> bool {
    fn_00570ea0(e, this)
}

// Translated from 00570f00 (decompiled, FalloutNV.exe 1.4.0.525)
/// True when `00462480` holds and `00570f40` holds for `this`.
pub fn fn_00570f00(e: &mut Engine, this: Ptr) -> bool {
    e.call(0x0046_2480, &args![this]).bool() && e.call(0x0057_0f40, &args![this]).bool()
}

// Translated from 00570f40 (decompiled, FalloutNV.exe 1.4.0.525)
/// True when bit 0 of the word at `+0x244` of `this` is clear.
pub fn fn_00570f40(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr() + 0x244) & 1 == 0
}

// Translated from 00570f60 (decompiled, FalloutNV.exe 1.4.0.525)
/// The global at `011dfc98` (a count the callers compare with 0).
// Typed from 00570f60
pub fn fn_00570f60(e: &mut Engine) -> u32 {
    e.global::<u32>(0x011d_fc98)
}

// Translated from 00570f70 (decompiled, FalloutNV.exe 1.4.0.525)
/// Tail of `Set3D`: tells the nav-mesh obstacle manager about the reference.
// Typed from 00570f70
pub fn fn_00570f70(e: &mut Engine, this: Ptr, node: u32) {
    let me = this.addr();
    if e.vcall(me, 0x15c, &args![]).bool() {
        let manager = e.call(0x006c_0720, &args![]).u32();
        if node != 0 {
            e.call(0x006c_0c30, &args![manager, me]);
        } else {
            e.call(0x006c_0c80, &args![manager, me]);
        }
    }
    if node == 0 && base_form(e, me) != 0 {
        let base = base_form(e, me);
        if form_type(e, base) == 0x1c {
            let manager = e.call(0x006c_0720, &args![]).u32();
            e.call(0x006c_1060, &args![manager, me]);
        }
    }
    if node == 0 && base_form(e, me) == e.global::<u32>(GLOBAL_ROOM_MARKER_BASE) {
        let extra = extra_list(e, me);
        e.call(0x0042_0f00, &args![extra, 0u32]);
    } else if node == 0 && base_form(e, me) == e.global::<u32>(GLOBAL_PORTAL_MARKER_BASE) {
        let extra = extra_list(e, me);
        e.call(0x0042_0e00, &args![extra, 0u32]);
    }
    if e.call(0x008c_7aa0, &args![]).bool() {
        let queue = e.call(0x0045_37b0, &args![]).u32();
        e.call(0x0087_b2b0, &args![queue, me]);
    } else {
        e.vcall(me, 0x1c0, &args![]);
    }
    tes_object_refr_set_3d_very_simple(e, this, node);
}

// Translated from 00571080 (decompiled, FalloutNV.exe 1.4.0.525)
/// `TESObjectREFR::Set3DVerySimple` (Xbox PDB): with a node, makes sure the
/// loaded data exists and stores the node; without one, clears the loaded data.
// Typed from 00571080
pub fn tes_object_refr_set_3d_very_simple(e: &mut Engine, this: Ptr, node: u32) {
    if node != 0 {
        e.call(0x0057_c180, &args![this]);
        // The seam at this call (`0x00571090`, ADR-0016): the script extender's OnRefSet3D.
        e.site(0x0057_1090, &[this.addr()]);
        // TESObjectREFR::pLoadedData (Xbox PDB) +0x64
        let loaded = e.mem.u32(this.addr() + 0x64);
        e.call(0x0066_b0d0, &args![loaded + 0x14, node]);
    } else {
        // The seam at this call (`0x005710AC`, ADR-0016): the script extender's OnRefUnset3D.
        e.site(0x0057_10ac, &[this.addr()]);
        e.call(0x0057_c300, &args![this]);
    }
}

// Translated from 005710c0 (decompiled, FalloutNV.exe 1.4.0.525)
/// Attaches the worn models of the base object of a reference to its 3D.
// Typed from 005710c0
pub fn fn_005710c0(e: &mut Engine, this: Ptr) -> bool {
    let me = this.addr();
    let base = e.mem.u32(me + 0x20);
    let biped = e.vcall(me, 0x1e8, &args![]).u32();
    let mut done = false;
    let animation = e.vcall(me, 0x1e4, &args![]).u32();
    if animation != 0 {
        e.call(0x0049_6280, &args![animation]);
    }
    let node = get_3d(e, me);
    match form_type(e, base) {
        0x2a => {
            if biped != 0 {
                e.call(0x0060_5d70, &args![base, me]);
            }
            done = true;
        }
        0x2b => {
            if node != 0 {
                attach_creature_models(e, me, base, node);
            }
            done = true;
        }
        _ => {}
    }
    if !done {
        let base = e.mem.u32(me + 0x20);
        done = e.vcall(base, 0x160, &args![]).bool();
    }
    done
}

/// The creature branch of `fn_005710c0`: attaches the model of each package to `node`.
fn attach_creature_models(e: &mut Engine, me: u32, base: u32, node: u32) {
    if is_actor(e, me) {
        let package = e.call(0x0093_44a0, &args![me]).u32();
        if package != 0 {
            e.call(0x0044_1b00, &args![package]);
        }
    }
    e.call(0x005f_a0a0, &args![base, me]);
    let mut list = e.call(0x0071_7e50, &args![base + 0x114]).u32();
    while list != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
        with_frame(e, |e, f| {
            let path = tes_object_refr_get_model(e, Ptr::new(me));
            let buffer = f.at(-0x14c);
            e.call(0x0040_6d30, &args![buffer, 0x104u32, path]);
            let slash = e.call(0x0040_ab30, &args![buffer, 0x5cu32]).u32();
            let file = super::node_item(e, list);
            let room = 0x104u32
                .wrapping_sub(slash.wrapping_sub(buffer))
                .wrapping_sub(1);
            e.call(0x0040_6d30, &args![slash + 1, room, file]);
            let loader = model_loader(e);
            let model = e
                .call(
                    0x0044_7080,
                    &args![loader, buffer, 3u32, 1u32, 0u32, 0u32, 0u32],
                )
                .u32();
            if model != 0 {
                let cloning = f.at(-0x180);
                let scale = e.call(GET_SCALE, &args![me]).f32();
                e.call(0x004a_d050, &args![cloning, scale]);
                let holder = f.at(-0x15c);
                e.call(0x0063_3c90, &args![holder, 0u32]);
                let cloned = if e.call(0x004b_5bf0, &args![model]).bool() {
                    let tes = e.global::<u32>(GLOBAL_TES);
                    let copy = e.call(0x0045_7ba0, &args![tes, model, cloning]).u32();
                    e.call(0x0066_b0d0, &args![holder, copy]);
                    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder))
                } else {
                    e.call(0x00a5_d2c0, &args![model, cloning]).u32()
                };
                let skinned = e.call(0x0049_10d0, &args![cloned]).bool();
                let name = fn_00571550(e);
                let found = fn_00571530(e, Ptr::new(me), node, name);
                if skinned && found != 0 {
                    let fixed = f.at(-0x188);
                    let key = e.call(0x0043_8170, &args![fixed, 0x0101_f724u32]).u32();
                    let child = e.vcall(found, 0x9c, &args![key]).u32();
                    e.call(0x0043_81b0, &args![fixed]);
                    if child != 0 {
                        e.vcall(child, 0xdc, &args![cloned, 1u32]);
                    } else {
                        let parent = e.call(NODE_PARENT, &args![found]).u32();
                        e.vcall(parent, 0xdc, &args![cloned, 1u32]);
                    }
                    e.call(0x004a_de40, &args![node, cloned, 0u32, 1u32]);
                } else {
                    e.call(
                        0x004a_e250,
                        &args![node, cloned, 0u32, 0u32, 0xffff_ffffu32, 0u32],
                    );
                }
                e.call(0x0045_cec0, &args![holder]);
                e.call(0x004a_d270, &args![cloning]);
            }
        });
        list = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list));
    }
}

// Translated from 00571530 (decompiled, FalloutNV.exe 1.4.0.525)
/// Finds the child of `root` named `name`.
// Typed from 00571530
pub fn fn_00571530(e: &mut Engine, _this: Ptr, root: u32, name: u32) -> u32 {
    e.call(0x00c4_b470, &args![root, name, 1u32]).u32()
}

// Translated from 00571550 (decompiled, FalloutNV.exe 1.4.0.525)
/// The global at `011c61a4` (the name of the node the skinned models hang under).
// Typed from 00571550
pub fn fn_00571550(e: &mut Engine) -> u32 {
    e.global::<u32>(0x011c_61a4)
}

// Translated from 00571560 (decompiled, FalloutNV.exe 1.4.0.525)
/// `TESObjectREFR::ClearInterpolators` (Xbox PDB).
// Typed from 00571560
pub fn tes_object_refr_clear_interpolators(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let animation = e.vcall(me, 0x1e4, &args![]).u32();
    if animation == 0 {
        return;
    }
    e.call(0x0049_8910, &args![animation, 1u32, 0u32]);
    e.call(0x0049_6080, &args![animation, 0x14u32, 0.0f32]);
    let manager = e.call(0x0049_6940, &args![animation]).u32();
    e.call(0x0048_fef0, &args![manager, 0.0f32]);
    let controllers = e.call(0x0055_85e0, &args![animation]).u32();
    e.call(0x0049_9160, &args![controllers]);
    e.call(0x0049_9080, &args![animation]);
}

// Translated from 005715d0 (decompiled, FalloutNV.exe 1.4.0.525)
/// `TESObjectREFR::GetModel` (Xbox PDB): the path of the reference's `TESModel`.
// Typed from 005715d0
pub fn tes_object_refr_get_model(e: &mut Engine, this: Ptr) -> u32 {
    let model = tes_object_refr_get_tes_model(e, this);
    if model == 0 {
        return 0;
    }
    e.vcall(model, 0x14, &args![]).u32()
}

// Translated from 00571600 (decompiled, FalloutNV.exe 1.4.0.525)
/// `TESObjectREFR::GetModelBoundSize` (Xbox PDB).
// Typed from 00571600
pub fn tes_object_refr_get_model_bound_size(e: &mut Engine, this: Ptr) -> f32 {
    if base_form(e, this.addr()) == 0 {
        return 0.0;
    }
    let base = base_form(e, this.addr());
    e.call(0x0050_ebf0, &args![base]).f32()
}

// Translated from 00571630 (decompiled, FalloutNV.exe 1.4.0.525)
/// `TESObjectREFR::GetTESModel` (Xbox PDB): the model of the reference.
// Typed from 00571630
pub fn tes_object_refr_get_tes_model(e: &mut Engine, this: Ptr) -> u32 {
    let me = this.addr();
    let extra = extra_list(e, me);
    let mut model = e.call(0x0042_e250, &args![extra]).u32();
    if model == 0 && base_form(e, me) != 0 {
        let base = base_form(e, me);
        if form_type(e, base) == 0x28 {
            let weapon = base_form(e, me);
            let extra = extra_list(e, me);
            if e.call(0x0042_e560, &args![extra]).bool() {
                let extra = extra_list(e, me);
                let flags = e.call(0x0042_e560, &args![extra]).u8();
                model = e
                    .call(0x0052_2df0, &args![weapon, u32::from(flags), 0u32])
                    .u32();
            } else {
                model = e.call(0x0052_2d80, &args![weapon]).u32();
            }
        } else {
            let base = base_form(e, me);
            model = e
                .call(
                    0x00ec_43fb,
                    &args![base, 0u32, 0x0118_3108u32, 0x0118_31e8u32, 0u32],
                )
                .u32();
        }
    }
    if model == 0 {
        let base = base_form(e, me);
        let biped_form = e.call(0x0048_0db0, &args![base]).u32();
        if biped_form != 0 {
            let mut sex = 0u32;
            let owner = e.call(0x0056_7790, &args![me]).u32();
            if owner != 0 && form_type(e, owner) == 0x2a {
                sex = e.call(0x005f_0cc0, &args![owner]).u32();
            }
            model = e.call(0x0048_1110, &args![biped_form, sex]).u32();
        }
    }
    model
}
