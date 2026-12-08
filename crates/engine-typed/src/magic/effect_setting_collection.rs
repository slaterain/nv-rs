//! `EffectSettingCollection` (Xbox PDB), native (the Xbox PDB unit
//! `fallout shared/magic/effectsettingcollection`, translated in `effectsettingcollection.rs`): the
//! game's list of effect settings (a `BSSimpleList<EffectSetting *>` at `011c3400`), its clearing
//! and destruction, the walk that calls each effect's slot 0x88, the making of one built-in effect
//! setting and of the six the game creates by default, and the usage monitor effect it keeps.
//!
//! Floats: the one float, the built-in effect's value, is passed on through `FLD`/`FSTP dword`
//! (a signalling NaN quieted, everything else as it is).

use super::effect_setting::{self, EffectSetting};
use super::FAMILY;
use crate::forms;
use crate::scene;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// The effect setting list (`011c3400`, its first node inline).
const EFFECT_SETTINGS: u32 = 0x011c_3400;
/// The usage monitor effect setting (`CreateDefaultEffects` stores the last effect it makes here).
const USAGE_MONITOR_EFFECT: u32 = 0x011c_33f4;
/// The allocator (`cdecl(size)`) and the `EffectSetting` constructor (`thiscall`, 0xb0 bytes).
const ALLOCATE: u32 = 0x0040_1000;
const EFFECT_SETTING_SIZE: u32 = 0xb0;
const EFFECT_SETTING_CONSTRUCT: u32 = 0x0040_7020;
/// The setters [`create_effect`] calls on the new effect setting (`thiscall`, one word each,
/// folded code of other classes), by the `EffectSetting` word each stores: the flags at +0x58
/// (`005a8060`), the base cost float at +0x5c (`004ee4b0`), the actor value at +0x9c (`00810570`),
/// the words at +0x64 (`008d8500`) and +0x68 (`00407800`), and the archetype at +0x98
/// (`004078a0`).
const SET_FLAGS: u32 = 0x005a_8060;
const SET_BASE_COST: u32 = 0x004e_e4b0;
const SET_ACTOR_VALUE: u32 = 0x0081_0570;
const SET_WORD_64: u32 = 0x008d_8500;
const SET_WORD_68: u32 = 0x0040_7800;
const SET_ARCHETYPE: u32 = 0x0040_78a0;
/// Adds an effect setting to the list (`cdecl(effect)`).
const ADD_EFFECT_SETTING: u32 = 0x0040_9060;
/// Virtual slots: the deleting destructor, the slot the walk calls, the form id setter and the editor
/// id setter.
const SLOT_DELETE: u32 = 0x10;
const SLOT_88: u32 = 0x88;
const SLOT_SET_FORM_ID: u32 = 0x128;
const SLOT_SET_EDITOR_ID: u32 = 0x134;
/// The word passed for "none" to the built-in effects' setters.
const NONE: u32 = 0xffff_ffff;

/// The address of a list node's item (`006815c0`).
fn node_item(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node))
}

/// A list node's next node (`00726070`).
fn node_next(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

// Typed from 00408b50
/// `EffectSettingCollection::GetUsageMonitorEffectSetting` (`cdecl()`): the word at `011c33f4`.
pub fn usage_monitor_effect(e: &mut Engine) -> u32 {
    e.mem.u32(USAGE_MONITOR_EFFECT)
}

// Typed from 00408b60
/// The collection's destructor (`thiscall(list)`): [`clear_data`], then the list destroyed
/// (`0046ffb0`).
pub fn destroy(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x0040_8bc0, clear_data(e, this));
    typed_call!(
        scene::FAMILY,
        0x0046_ffb0,
        scene::containers::list_destruct(e, this)
    );
}

// Typed from 00408bc0
/// `EffectSettingCollection::ClearData` (`thiscall(list)`): each item, up to the first null one,
/// deleted (its slot 0x10 with 1); then every item removed from the list (`00470470`).
pub fn clear_data(e: &mut Engine, this: Ptr) {
    let mut node = this.addr();
    while node != 0 {
        let at = node_item(e, node);
        let item = e.mem.u32(at);
        if item == 0 {
            break;
        }
        e.vcall(item, SLOT_DELETE, &args![1u32]);
        node = node_next(e, node);
    }
    typed_call!(
        scene::FAMILY,
        0x0047_0470,
        scene::containers::list_clear(e, this)
    );
}

// Typed from 00408de0
/// `EffectSettingCollection::Reset` (`cdecl()`): [`clear_data`] on the list at `011c3400`.
pub fn reset(e: &mut Engine) {
    typed_call!(
        FAMILY,
        0x0040_8bc0,
        clear_data(e, Ptr::new(EFFECT_SETTINGS))
    );
}

// Typed from 00408df0
/// Calls slot 0x88 of each effect setting in the list at `011c3400`, up to the first null item
/// (`cdecl()`).
pub fn for_each_slot_88(e: &mut Engine) {
    let mut node = EFFECT_SETTINGS;
    while node != 0 {
        let at = node_item(e, node);
        let item = e.mem.u32(at);
        if item == 0 {
            break;
        }
        e.vcall(item, SLOT_88, &[]);
        node = node_next(e, node);
    }
}

// Typed from 00408e40
/// Makes a built-in effect setting (`cdecl`, nine words, the fifth a float): 0 when a form already
/// has `form_id` (`004839c0`); otherwise a new `EffectSetting` (0xb0 bytes, `00407020`, null when the
/// allocation fails, which the code then calls on), its form id (slot 0x128 with 1) and editor id
/// (slot 0x134), then the flags (`005a8060(word_7)`), the full name
/// ([`effect_setting::set_full_name`]), the base cost (`004ee4b0(value)`), the actor value
/// (`00810570(word_6)`), the words at +0x64 (`008d8500(word_4)`) and +0x68 (`00407800(word_8)`) and
/// the archetype (`004078a0(word_9)`), and the list's add (`00409060`). Answers it.
#[allow(clippy::too_many_arguments)]
pub fn create_effect(
    e: &mut Engine,
    form_id: u32,
    editor_id: u32,
    name: Ptr,
    word_4: u32,
    value: f32,
    word_6: u32,
    word_7: u32,
    word_8: u32,
    word_9: u32,
) -> u32 {
    let existing = typed_call!(
        forms::FAMILY,
        0x0048_39c0,
        forms::tesform::form_by_id(e, form_id)
    );
    if existing != 0 {
        return 0;
    }
    let block = e.call(ALLOCATE, &args![EFFECT_SETTING_SIZE]).u32();
    let setting = if block == 0 {
        0
    } else {
        e.call(EFFECT_SETTING_CONSTRUCT, &args![block]).u32()
    };
    e.vcall(setting, SLOT_SET_FORM_ID, &args![form_id, 1u32]);
    e.vcall(setting, SLOT_SET_EDITOR_ID, &args![editor_id]);
    e.call(SET_FLAGS, &args![setting, word_7]);
    let effect: Ptr<EffectSetting> = Ptr::new(setting);
    typed_call!(
        FAMILY,
        0x0040_8570,
        effect_setting::set_full_name(e, effect, name)
    );
    e.call(
        SET_BASE_COST,
        &args![setting, x87_quiet_bits(value.to_bits())],
    );
    e.call(SET_ACTOR_VALUE, &args![setting, word_6]);
    e.call(SET_WORD_64, &args![setting, word_4]);
    e.call(SET_WORD_68, &args![setting, word_8]);
    e.call(SET_ARCHETYPE, &args![setting, word_9]);
    e.call(ADD_EFFECT_SETTING, &args![setting]);
    setting
}

// Typed from 00408f60
/// `EffectSettingCollection::CreateDefaultEffects` (`cdecl()`): the six built-in effect settings
/// ([`create_effect`], each with no word 4 and the value 0.0): "ScriptEffect" (0x14a), "FireDamage"
/// (0x14b), "FrostDamage" (0x14c), "ShockDamage" (0x14d), "RestoreHealth" (0x14e) and the usage
/// monitor (0x14f), whose answer is kept at `011c33f4`.
pub fn create_default_effects(e: &mut Engine) {
    // The form id, the editor id and name strings, then words 6 to 9.
    let effects: [(u32, u32, u32, u32, u32, u32, u32); 6] = [
        (0x14a, 0x0101_2dec, 0x0101_2dfc, NONE, 0x170, NONE, 1),
        (0x14b, 0x0101_2dd4, 0x0101_2de0, 0x10, 0x2000_0475, 0x34, 0),
        (0x14c, 0x0101_2db8, 0x0101_2dc4, 0x10, 0x2000_0475, NONE, 0),
        (0x14d, 0x0101_2d9c, 0x0101_2da8, 0x10, 0x2000_0475, NONE, 0),
        (0x14e, 0x0101_2d7c, 0x0101_2d8c, 0x10, 0x70, NONE, 0),
        (0x14f, 0x0101_2d5c, 0x0101_2d64, NONE, 0x12, NONE, 1),
    ];
    let mut last = 0;
    for (form_id, editor_id, name, word_6, word_7, word_8, word_9) in effects {
        last = typed_call!(
            FAMILY,
            0x0040_8e40,
            create_effect(
                e,
                form_id,
                editor_id,
                Ptr::new(name),
                NONE,
                0.0f32,
                word_6,
                word_7,
                word_8,
                word_9
            )
        );
    }
    e.mem.set_u32(USAGE_MONITOR_EFFECT, last);
}

/// The unit's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_8b50, usage_monitor_effect() -> u32),
        entry!(0x0040_8b60, destroy(Ptr)),
        entry!(0x0040_8bc0, clear_data(Ptr)),
        entry!(0x0040_8de0, reset()),
        entry!(0x0040_8df0, for_each_slot_88()),
        entry!(
            0x0040_8e40,
            create_effect(u32, u32, Ptr, u32, f32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x0040_8f60, create_default_effects()),
    ]
}
