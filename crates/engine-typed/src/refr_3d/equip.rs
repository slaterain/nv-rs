use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine, Ptr};

use super::queries::{fn_00572160, fn_00572220};
use super::set_3d::tes_object_refr_get_model;
use super::{
    extra_list, get_3d, is_actor, model_loader, node_of, FAMILY, GLOBAL_DATA_HANDLER,
    GLOBAL_LOADING_OBJECT, GLOBAL_PLAYER, GLOBAL_SAVE_LOAD,
};

/// Index into the table of weapon-animation group numbers at `0118a838`
/// for the item `item`.
fn animation_type_entry(e: &mut Engine, item: u32) -> u32 {
    let index = e.call(0x0044_6390, &args![item]).u32() as i32;
    e.mem
        .u32(0x0118_a838u32.wrapping_add((index as u32).wrapping_mul(4)))
}

// Translated from 00571760 (decompiled, FalloutNV.exe 1.4.0.525)
/// Equips the biped model of `item` on the reference. Does nothing without a 3D.
// Typed from 00571760
pub fn fn_00571760(e: &mut Engine, this: Ptr, item: u32) {
    let me = this.addr();
    if get_3d(e, me) == 0 {
        return;
    }
    let name = e.call(0x0055_d520, &args![me]).u32();
    if e.call(0x00ec_7750, &args![name, 0x0102_fdc8u32]).u32() != 0 {
        e.call(0x005b_5e40, &args![0x0103_0e38u32]);
    }
    let mut has_effect = false;
    let mut slots = 0u32;
    let mut actor = 0u32;
    if is_actor(e, me) {
        actor = me;
    }
    let loading = e.global::<u32>(GLOBAL_LOADING_OBJECT);
    if !e.call(0x0042_ce10, &args![loading]).bool() {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        if e.vcall(process, 0x454, &args![]).bool() {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            e.vcall(process, 0x458, &args![actor, 0u32]);
        }
    }
    let player = e.global::<u32>(GLOBAL_PLAYER);
    let mut biped = if me == player {
        e.call(0x0095_0b00, &args![player, 1u32]).u32()
    } else {
        e.vcall(me, 0x1e8, &args![]).u32()
    };
    if me == e.global::<u32>(GLOBAL_PLAYER) {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
        let worn = e.vcall(process, 0x148, &args![]).u32();
        if worn != 0 {
            slots = u32::from(e.call(0x004b_d820, &args![worn]).u8());
            // the float the effect check fills (ebp-0x10), starting at 0.0
            has_effect = e.with_stack(4, |e, value| {
                e.call(0x004b_d8d0, &args![worn, 0xeu32, value]).bool()
            });
        }
        if biped != 0 {
            e.call(0x004a_b750, &args![biped, item, slots]);
        }
        biped = e.call(0x0095_0b00, &args![player, 0u32]).u32();
        if e.call(0x004a_d010, &args![item]).bool()
            && me == e.global::<u32>(GLOBAL_PLAYER)
            && (!e.call(0x004a_d030, &args![item]).bool() || has_effect)
        {
            let hook = e.call(0x0050_4e60, &args![item]).u32();
            e.call(0x0070_9c20, &args![hook]);
        }
    } else {
        let animation = e.vcall(me, 0x1e4, &args![]).u32();
        if animation != 0 {
            let animation = e.vcall(me, 0x1e4, &args![]).u32();
            if e.call(0x0049_6940, &args![animation]).u32() != 0 {
                let entry = animation_type_entry(e, item);
                let group = e
                    .call(0x005f_2370, &args![0u32, entry, 0x18u32, 0u32])
                    .u16();
                let animation = e.vcall(me, 0x1e4, &args![]).u32();
                if !e
                    .call(0x0049_4710, &args![animation, u32::from(group)])
                    .bool()
                    && !e.vcall(me, 0x22c, &args![1u32]).bool()
                {
                    let entry = animation_type_entry(e, item);
                    let path = typed_call!(FAMILY, 0x0057_15d0, tes_object_refr_get_model(e, this));
                    let loader = model_loader(e);
                    let list = e
                        .call(0x0044_7330, &args![loader, path, 1u32, 0u32, entry])
                        .u32();
                    let animation = e.vcall(me, 0x1e4, &args![]).u32();
                    e.call(0x0049_0400, &args![animation, list]);
                }
            }
        }
    }
    // JIP LN's G93 (a fix row): the handler gives the biped the item with
    // the mod flags of the weapon an NPC holds, or answers the model part to attach.
    let jip_part = if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        e.site(0x0057_19ed, &[me, actor, item, biped, slots])
    } else {
        None
    };
    let part = match jip_part {
        Some(part) => part,
        None if biped != 0 => {
            e.call(0x004a_b750, &args![biped, item, slots]);
            0
        }
        // the biped part of the item is embedded at +0x3c
        None if item != 0 => item + 0x3c,
        None => 0,
    };
    if part != 0 {
        e.call(0x004a_eed0, &args![item, part, 5u32, me, 0u32]);
        let loading = e.global::<u32>(GLOBAL_LOADING_OBJECT);
        if !e.call(0x0042_ce10, &args![loading]).bool() {
            let mut drawn = e.call(0x008a_16d0, &args![actor]).u8();
            if drawn == 0 && e.call(0x0046_e8c0, &args![item]).bool() {
                drawn = 1;
            }
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            let animation = e.vcall(actor, 0x1e4, &args![]).u32();
            e.vcall(
                process,
                0x1cc,
                &args![u32::from(drawn), biped, animation, actor],
            );
        }
    }
    if actor != 0 {
        if biped == 0 {
            e.call(0x008b_0b00, &args![actor, 1u32]);
        }
        let node = get_3d(e, me);
        e.call(0x008b_0bd0, &args![actor, node]);
        e.call(0x008c_4640, &args![actor]);
        e.call(0x0089_1190, &args![actor, 1u32]);
        let list = e.call(0x0047_5020, &args![item]).u32();
        if list != 0 && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list)) != 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            e.vcall(process, 0x468, &args![1u32]);
        }
    }
}

/// Whether the node list `list` holds an entry whose name equals the string
/// at `01030e44`.
fn list_has_named_entry(e: &mut Engine, list: u32) -> bool {
    let mut index = 0u32;
    while index < e.call(0x0043_b480, &args![list]).u32() {
        let item = e.call(0x0043_b4a0, &args![list, index]).u32();
        if item != 0 {
            let text = e.call(0x0041_3f40, &args![item]).u32();
            if e.call(0x0043_b1b0, &args![text]).u32() != 0 {
                let text = e.call(0x0041_3f40, &args![item]).u32();
                let text = e.call(0x0043_b1b0, &args![text]).u32();
                if e.call(0x0040_8b20, &args![text, 0x0103_0e44u32]).u32() == 0 {
                    return true;
                }
            }
        }
        index += 1;
    }
    false
}

/// Takes `object` out of the shadow scene node and clears its attached effects.
fn remove_from_scene(e: &mut Engine, object: u32) {
    let scene = e.call(0x0045_0b80, &args![0u32]).u32();
    e.call(0x00b5_b1c0, &args![scene, object]);
    typed_call!(FAMILY, 0x0057_2160, fn_00572160(e, Ptr::new(object)));
}

// Translated from 00571b50 (decompiled, FalloutNV.exe 1.4.0.525)
/// `TESObjectREFR::RemoveWeapon` (Xbox PDB): takes the weapon of an actor
/// out of its 3D. Does nothing without a 3D.
// Typed from 00571b50
pub fn tes_object_refr_remove_weapon(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    if get_3d(e, me) == 0 {
        return;
    }
    let mut worn_form = 0u32;
    let extra = extra_list(e, me);
    let changes = e.call(0x0041_8520, &args![extra]).u32();
    if changes != 0 {
        let entry = e.call(0x004c_8c10, &args![changes, 5u32, 0u32]).u32();
        if entry != 0 {
            worn_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
            e.call(0x0044_59e0, &args![entry, 1u32]);
        }
    }
    let player = e.global::<u32>(GLOBAL_PLAYER);
    let mut biped;
    if me == player {
        if e.call(0x008b_bc10, &args![player]).bool()
            && (e.mem.u8(player + 0x64f) != 0 || e.mem.u8(player + 0x64d) != 0)
        {
            e.call(0x008b_b650, &args![player, 0u32, 0u32, 0u32]);
        }
        biped = e.call(0x0095_0b00, &args![player, 1u32]).u32();
    } else {
        biped = e.vcall(me, 0x1e8, &args![]).u32();
    }
    let mut actor = 0u32;
    if is_actor(e, me) {
        actor = me;
    }
    if me == e.global::<u32>(GLOBAL_PLAYER) {
        biped = e.call(0x0095_0b00, &args![player, 1u32]).u32();
        e.call(0x009c_8950, &args![0x011f_2250u32, 0u32, 1u32]);
        if biped != 0 {
            e.call(0x004a_b5b0, &args![biped]);
        }
        biped = e.call(0x0095_0b00, &args![player, 0u32]).u32();
        if e.call(0x008b_bc10, &args![player]).bool() {
            e.call(0x0070_9c40, &args![0u32]);
        }
        e.call(0x0070_9ca0, &args![]);
    }
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    if biped != 0 {
        typed_call!(FAMILY, 0x0057_2220, fn_00572220(e, 1));
        e.call(0x004a_b5b0, &args![biped]);
        typed_call!(FAMILY, 0x0057_2220, fn_00572220(e, 0));
    } else {
        let mut weapon_found = false;
        let node = node_of(e, me);
        let backpack = e.call(0x004a_ae30, &args![node, 0x0101_f5ccu32]).u32();
        if backpack != 0 {
            let parent = e.call(super::NODE_PARENT, &args![backpack]).u32();
            e.vcall(parent, 0xe8, &args![backpack]);
        }
        if process != 0 {
            let held = e.vcall(process, 0x1a0, &args![0u32]).u32();
            weapon_found = held != 0 && e.call(0x0045_3470, &args![held]).u32() != 0;
            if !weapon_found {
                let list = e.vcall(process, 0x1a4, &args![0u32]).u32();
                let mut found = false;
                if list != 0 {
                    found = list_has_named_entry(e, list);
                }
                if found {
                    weapon_found = list != 0 && e.call(0x0045_3470, &args![list]).u32() != 0;
                }
                if !weapon_found {
                    let node = node_of(e, me);
                    if node != 0 {
                        let weapon = e.call(0x004a_ae30, &args![node, 0x0101_3be8u32]).u32();
                        if weapon != 0 {
                            weapon_found = true;
                        }
                    }
                }
            }
        }
        if worn_form != 0 {
            // the TESModel part of the worn form is embedded at +0x3c
            let model = worn_form + 0x3c;
            if weapon_found {
                let path = e.vcall(model, 0x14, &args![]).u32();
                let loader = model_loader(e);
                e.call(0x0045_a5e0, &args![loader, path]);
            }
        }
    }
    if process != 0 {
        let held = e.vcall(process, 0x1a0, &args![0u32]).u32();
        if held != 0 {
            let scene = e.call(0x0045_0b80, &args![0u32]).u32();
            e.call(0x00b5_b1c0, &args![scene, held]);
            let skip = if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
                e.site(0x0057_1f65, &[held]).is_some()
            } else {
                false
            };
            if !skip {
                typed_call!(FAMILY, 0x0057_2160, fn_00572160(e, Ptr::new(held)));
            }
        }
        if e.vcall(me, 0x21c, &args![]).bool() {
            let node = node_of(e, me);
            if node != 0 {
                let weapon = e.call(0x004a_ae30, &args![node, 0x0101_3be8u32]).u32();
                if weapon != 0 {
                    let scene = e.call(0x0045_0b80, &args![0u32]).u32();
                    e.call(0x00b5_b1c0, &args![scene, weapon]);
                    let skip = if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
                        e.site(0x0057_1fdf, &[weapon]).is_some()
                    } else {
                        false
                    };
                    if !skip {
                        typed_call!(FAMILY, 0x0057_2160, fn_00572160(e, Ptr::new(weapon)));
                    }
                }
            }
        }
        let list = e.vcall(process, 0x1a4, &args![0u32]).u32();
        if list != 0 && list_has_named_entry(e, list) {
            remove_from_scene(e, list);
        }
    }
    if actor != 0 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        let data_handler = e.global::<u32>(GLOBAL_DATA_HANDLER);
        let save_load = e.global::<u32>(GLOBAL_SAVE_LOAD);
        if biped == 0
            && process != 0
            && !e.call(0x0042_26e0, &args![data_handler]).bool()
            && !e.call(0x0047_c850, &args![save_load]).bool()
        {
            e.call(0x008b_0b00, &args![actor, 0u32]);
        }
        let node = get_3d(e, me);
        e.call(0x008b_0bd0, &args![actor, node]);
        if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
            let list = e.call(0x0047_5020, &args![worn_form]).u32();
            if list != 0 && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list)) != 0 {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                e.vcall(process, 0x468, &args![1u32]);
            }
        }
    }
}
