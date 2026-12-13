//! The item modification menu unit (the Xbox PDB's `fallout/interface/menus/itemmodmenu`
//! source): the menu's constructor and destructor, its class and tile attaching, `Create`, the
//! list entry set-up and sort, the mod fitting, the enter and leave of the list, the gamepad
//! button, the list update, the reset and `InitItemModMenu`. The translation is
//! engine-fallout-interface's `itemmodmenu.rs`, which these functions replace at the same
//! addresses (its `DoClick`, `007838a0`, is an `overridable.tsv` row and stays translated).
//!
//! **Native.** The menu singleton, the item being modified, the four trait ids and the equipped
//! flag are read and written in place, as are the words at +0, +4 and +8 of an entry, a form's
//! type byte, a setting's text, integer and float and the menu's fields. The tiles' getters and
//! setters are the dispatch family's (through `typed_call!`), `_ftol2` the C runtime's; what no
//! family types stays a call by address.
//!
//! **Floats.** The main thread's precision: the x87 steps in the exe's order, a float to an
//! integer through `_ftol2`.

use super::interface_cpp::in_place;
use super::menu_manager_p2::ftol2;
use crate::dispatch;
use engine_core::prelude::*;
use engine_core::typed_call;

/// `ItemModMenu::pMe` (Xbox PDB static): the menu singleton.
const ITEM_MOD_MENU: u32 = 0x011d_9f54;
/// The menu class number.
const ITEM_MOD_MENU_CLASS: u32 = 0x425;
/// `ItemModMenu`'s vtable.
const ITEM_MOD_MENU_VTABLE: u32 = 0x0107_3b7c;
/// The four trait ids the constructor looks up (`iUT_Title`, `iUT_Value`, `iUT_Enabled` and
/// `iUT_IsItemModItem`; which address is which is not confirmed, so they are named by the
/// address of the trait name each is looked up with).
const TITLE_TRAIT: u32 = 0x011d_9f3c;
const VALUE_TRAIT: u32 = 0x011d_9f44;
const ENABLED_TRAIT: u32 = 0x011d_9f48;
const ITEM_MOD_TRAIT: u32 = 0x011d_9f4c;
/// A byte static the constructor clears (the Xbox PDB has one `bool` static, `bIsEquipped`).
const MODDING_UNEQUIPPED: u32 = 0x011d_9f40;
/// The check that all fourteen tiles from +0x28 are set (`007273f0`).
const ALL_TILES_SET: u32 = 0x0072_73f0;

/// The menu's calls by address.
const LIST_BOX_CONSTRUCTOR: u32 = 0x0073_0810;
const TILE_TEXT_TO_TRAIT: u32 = 0x00a0_1860;
const TILE_GET_CHILD_BY_NAME: u32 = 0x00a0_3da0;
const TILE_REMOVE_FADE_CONTROL: u32 = 0x00a0_7dc0;
const TILE_READ_FILE: u32 = 0x00a0_1b00;
const TILE_GET_MENU: u32 = 0x00a0_3c90;
const MENU_SET_MENU_TILE: u32 = 0x00a1_dc70;
const SET_BYTE_AT_0X1C: u32 = 0x0086_7a20;
const PRINT_MESSAGE: u32 = 0x005b_5e40;
const TILE_GET_MAXIMUM_DEPTH: u32 = 0x00a0_1530;
const LIST_BOX_INITIALIZE: u32 = 0x0075_a0d0;
const LIST_BOX_WITH_FLAG: u32 = 0x007a_1930;
const TILE_POKE: u32 = 0x00a0_1290;
const MENU_PREP_FOR_VISIBILITY: u32 = 0x00a1_dc20;
const TILE_IS_VISIBLE: u32 = 0x00a0_40a0;
const ITEM_GET_HEALTH: u32 = 0x004b_cdb0;
const ITEM_GET_MOD_SLOTS: u32 = 0x004b_d820;
const ITEM_GET_FULL_NAME: u32 = 0x004b_e2d0;
const ITEM_GET_ICON_ONE: u32 = 0x004b_e200;
const ITEM_CHANGE_CONSTRUCTOR: u32 = 0x004b_c550;
const WEAPON_MOD: u32 = 0x004b_d570;
const LIST_NUM_UNFILTERED: u32 = 0x0071_ae60;
const LIST_ADD_ITEM: u32 = 0x0071_a320;
const LIST_SELECTED_ITEM: u32 = 0x007a_1910;
const GET_INVENTORY_CHANGES: u32 = 0x004b_f220;
const GET_ITEM_MOD_GROUP: u32 = 0x004d_4ca0;
const OPERATOR_NEW: u32 = 0x0040_1000;
const LIST_ADD_OBJECT: u32 = 0x005a_e3d0;
const SIMPLE_LIST_DESTRUCTOR: u32 = 0x0046_ffb0;
const PIPBOY_MANAGER: u32 = 0x0070_4370;
const MOVE_KNOB: u32 = 0x007f_8610;
const KNOB_STEP_SETTING: u32 = 0x011d_b2f0;
const KNOB_TIME_SETTING: u32 = 0x011d_b358;
/// `DoEnter`'s static: the last highlighted row.
const LAST_ROW: u32 = 0x011d_9fd0;

/// `operator delete` (cdecl, block), the `Menu` and list box destructor bodies.
const OPERATOR_DELETE: u32 = 0x0040_1030;
const MENU_DESTRUCTOR: u32 = 0x00a1_c520;
const LIST_BOX_DESTRUCTOR: u32 = 0x0073_08e0;
/// `ItemChange`'s object (`0044ddc0` is done in place), `GetWorn`, `SetIsModding` and
/// `RemoveIsModding`.
const ITEM_GET_WORN: u32 = 0x004b_ddd0;
const ITEM_SET_IS_MODDING: u32 = 0x004b_db40;
const QUEUE_UNEQUIP: u32 = 0x0088_c790;
const INTERFACE_OPEN_CALL: u32 = 0x0070_46f0;
/// `GetObjectInList` (`this`, object, flag, flag); `GetInventoryChanges` is above.
const GET_OBJECT_IN_LIST: u32 = 0x004b_fba0;
/// `ExtraDataList`'s constructor, `GetCount`, `SetCount`, `DuplicateExtraListForContainer`,
/// `GetWeaponModFlags`, `SetWeaponModSlot`, `CompareListForContainer`, `GetHealth`, `SetHealth`
/// and its clear `00419f80` (flag).
const EXTRA_CONSTRUCTOR: u32 = 0x0041_0360;
const EXTRA_GET_COUNT: u32 = 0x0041_8770;
const EXTRA_SET_COUNT: u32 = 0x0041_9ad0;
const EXTRA_DUPLICATE: u32 = 0x0041_2380;
const EXTRA_GET_MOD_FLAGS: u32 = 0x0042_e560;
const EXTRA_SET_MOD_SLOT: u32 = 0x0042_e380;
const EXTRA_COMPARE: u32 = 0x0041_26c0;
const EXTRA_GET_HEALTH: u32 = 0x0041_86f0;
const EXTRA_SET_HEALTH: u32 = 0x0041_9970;
const EXTRA_CLEAR: u32 = 0x0041_9f80;
/// The simple list's head removal, add, removal (`00905330`).
const SIMPLE_LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
const SIMPLE_LIST_REMOVE: u32 = 0x0090_5330;
/// `MiscStatManager::Increment` (cdecl).
const MISC_STAT_INCREMENT: u32 = 0x004d_5c60;
/// The health rounding `00476b20` (cdecl float) and the damage rounding `004bd510`
/// (value, step).
const ROUND_TO_MULTIPLE: u32 = 0x004b_d510;
const HEALTH_ROUND: u32 = 0x0047_6b20;
/// `CombatFormulas::CalcWeaponDamageForDisplay`, `CalcArmorRating` (cdecl; ST0) and the armour
/// value `004be060` of an object.
const CALC_WEAPON_DAMAGE: u32 = 0x0064_50f0;
const CALC_ARMOR_RATING: u32 = 0x0064_6360;
const ARMOR_VALUE: u32 = 0x004b_e060;
/// The interface's gamepad test, its focus target setter and the tutorial message shower.
const GAMEPAD_IN_USE: u32 = 0x004b_71d0;
const SET_FOCUS_TARGET: u32 = 0x0071_5860;
const SHOW_TUTORIAL: u32 = 0x0071_8630;
/// The `100.0` double.
const FULL_HEALTH: u32 = 0x0101_7a40;
/// The effect of a slot's mod (`004bd880`, slot) and `TESObjectWEAP::GetModEffectValue`
/// (this, effect, flag; ST0).
const WEAPON_MOD_EFFECT: u32 = 0x004b_d880;
const WEAPON_MOD_EFFECT_VALUE: u32 = 0x004b_cf60;
const LIST_SORT: u32 = 0x0073_14c0;

/// The player (`PlayerCharacter *` global).
const PLAYER: u32 = 0x011d_ea3c;
/// The item being modified, an `ItemChange *` static.
const MOD_ITEM: u32 = 0x011d_9f58;

/// The menu file name, the missing-tile message and the list template.
const MENU_FILE: u32 = 0x0107_3c34;
const MISSING_TILE_MESSAGE: u32 = 0x0107_3be0;
const ITEM_TEMPLATE_NAME: u32 = 0x0107_3bc4;
/// The `double` stacking types the depth is set for.
const STACKING_TYPE_ONE: u32 = 0x0107_04f0;
const STACKING_TYPE_TWO: u32 = 0x0107_04e8;
/// Tile traits.
const TRAIT_STACKING_TYPE: i32 = 0xfa7;
const TRAIT_DEPTH: i32 = 0xfad;
const TRAIT_0XFA9: i32 = 0xfa9;
/// Offset of `lbItemModList` (Xbox PDB).
const MOD_LIST: u32 = 0x60;
/// The dimmed alpha of a fitted mod (`float`), the `0.0` double, the alpha below which an
/// entry cannot be chosen and the `100.0` double.
const FITTED_ALPHA: u32 = 0x0107_3c54;
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// The empty text, the description signature and the trait name and float of the description
/// tile.
const EMPTY_TEXT: u32 = 0x0101_1584;
const DESCRIPTION_SIGNATURE: u32 = 0x4353_4544;
const DESCRIPTION_TRAIT_NAME: u32 = 0x0107_27cc;
const DESCRIPTION_FLOAT: u32 = 0x0102_3cd8;
/// The language setting and the string it is compared with, the label child's name.
const LANGUAGE_SETTING: u32 = 0x011c_3cb4;
const LANGUAGE_DEFAULT: u32 = 0x0101_8348;
const LABEL_CHILD_NAME: u32 = 0x0107_3c6c;
const STRING_COMPARE: u32 = 0x0040_8b20;
/// The word at +0 (a string's characters, a list's head), at +4 (a count, a next node) and at +8
/// (an item's object) of an object, done in place.
#[inline]
fn word_at_0(e: &Engine, at: u32) -> u32 {
    e.mem.u32(at)
}
#[inline]
fn word_at_4(e: &Engine, at: u32) -> u32 {
    e.mem.u32(at.wrapping_add(4))
}
#[inline]
fn word_at_8(e: &Engine, at: u32) -> u32 {
    e.mem.u32(at.wrapping_add(8))
}

/// A setting's string (`00403df0`: its word +4).
#[inline]
fn setting_string(e: &mut Engine, setting: u32) -> u32 {
    in_place::setting_text(e, setting)
}

/// A setting's float address (`00403e20`: its +4).
#[inline]
fn setting_float(setting: u32) -> u32 {
    setting.wrapping_add(4)
}

/// `_ftol2_sse` of a double, as a signed integer.
fn ftol(e: &mut Engine, value: f64) -> i32 {
    ftol2(e, value)
}

fn me(e: &Engine) -> u32 {
    e.global::<u32>(ITEM_MOD_MENU)
}

fn mod_item(e: &Engine) -> u32 {
    e.global::<u32>(MOD_ITEM)
}

/// The element of a list node (`006815c0` in place: the node itself, its first word the item).
#[inline]
fn node_item(e: &Engine, node: u32) -> u32 {
    e.mem.u32(node)
}

/// The first extra data list of an item, or 0 without one.
fn first_extra_list(e: &Engine, item: u32) -> u32 {
    let list = word_at_0(e, item);
    if list == 0 {
        0
    } else {
        node_item(e, list)
    }
}

/// Sets the trait of an entry's tile through `006317a0` (the tile's word at +4).
fn set_entry_trait(e: &mut Engine, tile: u32, trait_id: u32, value: u32) {
    let word = word_at_0(e, tile.wrapping_add(4));
    // `006317a0` (a list node's item, in place): the node's +8.
    let target = e.mem.u32(word.wrapping_add(8));
    set_int(e, target, trait_id as i32, value as i32);
}

/// `Tile::SetInt` (the dispatch family's).
#[inline]
fn set_int(e: &mut Engine, tile: u32, trait_id: i32, value: i32) {
    typed_call!(
        dispatch::FAMILY,
        0x0070_0320,
        dispatch::tile::set_int(e, Ptr::new(tile), trait_id, value)
    );
}

/// `Tile::SetFloat` with the flag 1 (the dispatch family's), the float's bits.
#[inline]
fn set_float(e: &mut Engine, tile: u32, trait_id: i32, bits: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x00a0_12d0,
        dispatch::tile::set_float(e, Ptr::new(tile), trait_id, f32::from_bits(bits), 1)
    );
}

/// `Tile::SetString` with the flag 1 (the dispatch family's).
#[inline]
fn set_string(e: &mut Engine, tile: u32, trait_id: i32, text: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x00a0_1350,
        dispatch::tile::set_string(e, Ptr::new(tile), trait_id, Ptr::new(text), 1)
    );
}

/// `Tile::GetFloat` (the dispatch family's).
#[inline]
fn get_float(e: &mut Engine, tile: u32, trait_id: i32) -> f32 {
    typed_call!(
        dispatch::FAMILY,
        0x00a0_11b0,
        dispatch::tile::get_float(e, Ptr::new(tile), trait_id)
    )
}

// Typed from 00783310
/// `ItemModMenu::ItemModMenu` (Xbox PDB): constructs the `Menu` base, stores the class's vtable,
/// constructs the item list at +0x60, looks up the four trait ids the menu keeps in statics and
/// clears the byte static `011d9f40`. Returns `this`.
pub fn item_mod_menu_item_mod_menu(e: &mut Engine, this: Ptr) -> Ptr {
    super::menu_manager::menu_base(e, this.addr());
    e.mem.set_u32(this.addr(), ITEM_MOD_MENU_VTABLE);
    e.call(LIST_BOX_CONSTRUCTOR, &args![this.byte_add(MOD_LIST)]);
    for (name, slot) in [
        (0x0106_ed20u32, TITLE_TRAIT),
        (0x0106_ed18, VALUE_TRAIT),
        (0x0107_0244, ENABLED_TRAIT),
        (0x0107_3b64, ITEM_MOD_TRAIT),
    ] {
        let id = e.call(TILE_TEXT_TO_TRAIT, &args![name]).u32();
        e.set_global(slot, id);
    }
    e.set_global(MODDING_UNEQUIPPED, 0u8);
    this
}

// Typed from 007833d0
/// `ItemModMenu::GetClass` (Xbox PDB): the class number `0x425`.
pub fn item_mod_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    ITEM_MOD_MENU_CLASS
}

// Typed from 007833e0
/// `ItemModMenu::AttachTileByID` (Xbox PDB): stores `tile` as `pTiles[id]` when `0 <= id < 14`.
pub fn item_mod_menu_attach_tile_by_id(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    if (0..0xe).contains(&id) {
        e.mem
            .set_u32(this.addr().wrapping_add(0x28 + 4 * id as u32), tile);
    }
}

// Typed from 00783440
/// `ItemModMenu::Create` (Xbox PDB, cdecl, no arguments): deletes an open menu of the class,
/// reads the menu file and takes its menu as `pMe`. For a menu of this class: attaches the tile,
/// marks it rendered, checks all fourteen tiles (else prints a message and answers 0), sets the
/// depth for the two stacking types, sets up the item list on the tile at +0x2c, calls
/// `007a1930(list, 0)`, pokes 1.0 into the trait of the tiles at +0x3c and +0x50 and prepares the
/// menu for showing (flag 1). Returns the root tile. A menu of another class is deleted (when it
/// has a tile) and the result is 0.
pub fn item_mod_menu_create(e: &mut Engine) -> u32 {
    let interface = in_place::manager(e);
    let class = typed_call!(super::FAMILY, 0x0078_3640, fn_00783640(e));
    let old = in_place::menu_by_class(e, class as i32);
    if old != 0 {
        e.vcall(old, 0, &args![1u32]);
    }
    let reader = in_place::menus_root(e, interface);
    let root = e.call(TILE_READ_FILE, &args![reader, MENU_FILE]).u32();
    let menu = e.call(TILE_GET_MENU, &args![root]).u32();
    e.set_global(ITEM_MOD_MENU, menu);
    if me(e) != 0 {
        let class = e.vcall(me(e), 0x34, &args![]).u32();
        if class == typed_call!(super::FAMILY, 0x0078_3640, fn_00783640(e)) {
            return finish_create(e, root);
        }
    }
    if me(e) != 0 && word_at_4(e, me(e)) != 0 {
        let menu = me(e);
        e.vcall(menu, 0, &args![1u32]);
    }
    0
}

/// The part of [`item_mod_menu_create`] after the menu of the class was read.
fn finish_create(e: &mut Engine, root: u32) -> u32 {
    let menu = me(e);
    e.call(MENU_SET_MENU_TILE, &args![menu, root, 0u32]);
    let menu = me(e);
    e.call(SET_BYTE_AT_0X1C, &args![menu]);
    let menu = me(e);
    if !e.call(ALL_TILES_SET, &args![menu]).bool() {
        e.call(PRINT_MESSAGE, &args![MISSING_TILE_MESSAGE]);
        return 0;
    }
    let kind = f64::from(get_float(e, root, TRAIT_STACKING_TYPE));
    let matches = kind == e.global::<f64>(STACKING_TYPE_ONE) || {
        let again = f64::from(get_float(e, root, TRAIT_STACKING_TYPE));
        again == e.global::<f64>(STACKING_TYPE_TWO)
    };
    if matches {
        let depth = e.call(TILE_GET_MAXIMUM_DEPTH, &args![]).f64();
        set_float(e, root, TRAIT_DEPTH, x87_store32(depth));
    }
    let container = e.mem.u32(me(e).wrapping_add(0x2c));
    let list = me(e).wrapping_add(MOD_LIST);
    e.call(
        LIST_BOX_INITIALIZE,
        &args![list, container, ITEM_TEMPLATE_NAME],
    );
    let list = me(e).wrapping_add(MOD_LIST);
    e.call(LIST_BOX_WITH_FLAG, &args![list, 0u32]);
    for offset in [0x3cu32, 0x50] {
        let trait_id = e.global::<u32>(VALUE_TRAIT);
        let tile = e.mem.u32(me(e).wrapping_add(offset));
        e.call(TILE_POKE, &args![tile, trait_id, 1.0f32]);
    }
    let menu = me(e);
    e.call(MENU_PREP_FOR_VISIBILITY, &args![menu, 1u32]);
    root
}

// Typed from 00783640
/// The menu class number `0x425`, without an object (no `this`).
pub fn fn_00783640(_e: &mut Engine) -> u32 {
    ITEM_MOD_MENU_CLASS
}

// Typed from 007836d0
/// `ItemModMenu::InitFunc` (Xbox PDB, cdecl: tile, item): sets the entry's trait `0xfaa` to
/// `0xf`, shows it when its row (`0xfac`) is not negative, sets `0xfa3` to 1.0, and dims it
/// (`0xfa9` to the float `01073c54`) when the item is a mod already fitted in one of the
/// weapon's mod slots.
pub fn item_mod_menu_init_func(e: &mut Engine, tile: u32, item: u32) {
    if tile == 0 || item == 0 {
        return;
    }
    let health = e.call(ITEM_GET_HEALTH, &args![item, 1u32]).f64();
    let _ = x87_store32(health);
    set_int(e, tile, 0xfaa, 0xf);
    let row = f64::from(get_float(e, tile, 0xfac));
    // FCOMP; TEST AH,1; JNZ: hidden when below 0.0 or unordered.
    let visible = !(row < e.global::<f64>(ZERO_DOUBLE) || row.is_nan());
    set_int(e, tile, 0xfa3, i32::from(visible));
    set_float(e, tile, 0xfa3, 1.0f32.to_bits());
    let weapon = word_at_8(e, mod_item(e));
    if e.call(ITEM_GET_MOD_SLOTS, &args![mod_item(e)]).u8() == 0 {
        return;
    }
    let object = word_at_8(e, item);
    let fitted = [1u32, 2, 4].into_iter().any(|bit| {
        u32::from(e.call(ITEM_GET_MOD_SLOTS, &args![mod_item(e)]).u8()) & bit != 0
            && object == e.call(WEAPON_MOD, &args![weapon, bit]).u32()
    });
    if fitted {
        let alpha = x87_quiet_bits(e.global::<u32>(FITTED_ALPHA));
        // `007b5370` (in place): the slot `[this + 4] + 8`, this being the tile + 4.
        let slot = e.mem.u32(tile.wrapping_add(8)).wrapping_add(8);
        let target = e.mem.u32(slot);
        set_float(e, target, 0xfa9, alpha);
    }
}

/// Whether an entry's tile (through `006317a0`) is visible.
fn entry_visible(e: &mut Engine, entry: u32) -> bool {
    let tile = e.mem.u32(entry);
    let word = word_at_0(e, tile.wrapping_add(4));
    // `006317a0` (a list node's item, in place): the node's +8.
    let target = e.mem.u32(word.wrapping_add(8));
    e.call(TILE_IS_VISIBLE, &args![target]).bool()
}

// Typed from 00783810
/// Unnamed in the engine map (cdecl, the list's sort): visible entries first (-1 when only `a` is
/// visible, 1 when only `b` is, else 0).
pub fn fn_00783810(e: &mut Engine, a: u32, b: u32) -> i32 {
    let first = entry_visible(e, a);
    let second = entry_visible(e, b);
    if first && !second {
        -1
    } else if !first && second {
        1
    } else {
        0
    }
}

// Typed from 00783af0
/// `ItemModMenu::ItemModItem` (Xbox PDB): fits the mod `item` to one free mod slot of the weapon
/// being modified: splits one weapon off its extra list (a new list with count 1, the old count
/// reduced), marks the slot whose mod is `item`'s object, merges the new list into an equal one of
/// the player's stack (or adds it, or for a single weapon marks the old list itself), adds the
/// mod's health effect (`0xa`) to the list's health and counts stat `0x21`. Answers whether a slot
/// was fitted.
pub fn item_mod_menu_item_mod_item(e: &mut Engine, _this: Ptr, item: u32) -> bool {
    let object = word_at_8(e, mod_item(e));
    let player = e.global::<u32>(PLAYER);
    let changes = e.call(GET_INVENTORY_CHANGES, &args![player]).u32();
    let entry = e
        .call(GET_OBJECT_IN_LIST, &args![changes, object, 1u32, 0u32])
        .u32();
    let old_extra = first_extra_list(e, mod_item(e));
    let block = e.call(OPERATOR_NEW, &args![0x20u32]).u32();
    let new_extra = if block != 0 {
        e.call(EXTRA_CONSTRUCTOR, &args![block]).u32()
    } else {
        0
    };
    e.with_stack(8, |e, lists| {
        e.mem.set_u32(lists.addr(), new_extra);
        e.mem.set_u32(lists.addr() + 4, old_extra);
        let new_slot = lists.addr();
        let old_slot = lists.addr() + 4;
        let mut merged = false;
        let mut fitted = false;
        let weapon = word_at_8(e, mod_item(e));
        let mod_object = word_at_8(e, item);
        let count = i32::from(e.call(EXTRA_GET_COUNT, &args![old_extra]).u16() as i16);
        e.call(EXTRA_DUPLICATE, &args![new_extra, old_extra]);
        e.call(EXTRA_SET_COUNT, &args![new_extra, 1u32]);
        let list = word_at_0(e, mod_item(e));
        e.call(SIMPLE_LIST_REMOVE_HEAD, &args![list]);
        if count > 1 {
            e.call(EXTRA_SET_COUNT, &args![old_extra, count - 1]);
        }
        let mut slot = 0u8;
        for bit in [1u8, 2, 4] {
            let flags = e.call(EXTRA_GET_MOD_FLAGS, &args![new_extra]).u8();
            if flags & bit == 0
                && e.call(WEAPON_MOD, &args![weapon, u32::from(bit)]).u32() == mod_object
            {
                e.call(EXTRA_SET_MOD_SLOT, &args![new_extra, u32::from(bit)]);
                slot = bit;
                fitted = true;
                break;
            }
        }
        let mut node = word_at_0(e, entry);
        while node != 0 {
            if node_item(e, node) == 0 {
                break;
            }
            let other = node_item(e, node);
            let same = !e
                .call(EXTRA_COMPARE, &args![other, new_extra, 1u32, 0u32])
                .bool()
                && {
                    let other = node_item(e, node);
                    !e.call(EXTRA_COMPARE, &args![new_extra, other, 1u32, 0u32])
                        .bool()
                };
            if same {
                let other = node_item(e, node);
                let other_count = e.call(EXTRA_GET_COUNT, &args![other]).u16() as i16;
                let other = node_item(e, node);
                e.call(
                    EXTRA_SET_COUNT,
                    &args![other, i32::from(other_count).wrapping_add(1)],
                );
                let list = word_at_0(e, mod_item(e));
                e.call(LIST_ADD_OBJECT, &args![list, node]);
                merged = true;
            }
            node = word_at_4(e, node);
        }
        let mut result = 0u32;
        if !merged {
            if count > 1 {
                let list = word_at_0(e, entry);
                e.call(LIST_ADD_OBJECT, &args![list, new_slot]);
                let list = word_at_0(e, mod_item(e));
                e.call(LIST_ADD_OBJECT, &args![list, new_slot]);
                result = e.mem.u32(new_slot);
            } else {
                e.call(EXTRA_SET_MOD_SLOT, &args![old_extra, u32::from(slot)]);
                let list = word_at_0(e, mod_item(e));
                e.call(LIST_ADD_OBJECT, &args![list, old_slot]);
                result = e.mem.u32(old_slot);
            }
        } else if count == 1 {
            let list = word_at_0(e, entry);
            e.call(SIMPLE_LIST_REMOVE, &args![list, old_slot]);
        }
        if merged || count == 1 {
            let new_extra = e.mem.u32(new_slot);
            e.call(EXTRA_CLEAR, &args![new_extra, 0u32]);
            let new_extra = e.mem.u32(new_slot);
            if new_extra != 0 {
                e.vcall(new_extra, 0, &args![1u32]);
            }
            if result == e.mem.u32(new_slot) {
                result = 0;
            }
        }
        if e.call(WEAPON_MOD_EFFECT, &args![weapon, u32::from(slot)])
            .u32()
            == 0xa
            && result != 0
        {
            let health = e.call(EXTRA_GET_HEALTH, &args![result]).f64();
            let value = e
                .call(WEAPON_MOD_EFFECT_VALUE, &args![weapon, 0xau32, 0u32])
                .f64();
            let health = x87_store32(x87_add(value, health));
            e.call(EXTRA_SET_HEALTH, &args![result, health]);
        }
        if fitted {
            e.call(MISC_STAT_INCREMENT, &args![0x21u32]);
        }
        fitted
    })
}

// Typed from 00783ed0
/// `ItemModMenu::DoEnter` (Xbox PDB): entering the list (`0xf`) moves the Pip-Boy knob when the
/// highlighted row changed, clears the description and, for a highlighted item with a weapon
/// being modified, shows the item's description (`DESC`), its icon and the description trait's
/// float.
pub fn item_mod_menu_do_enter(e: &mut Engine, this: Ptr, id: i32, _unused_2: u32) {
    let base = this.addr();
    if id != 0xf {
        return;
    }
    let item = e.call(LIST_SELECTED_ITEM, &args![base + MOD_LIST]).u32();
    let row = if item != 0 {
        let tile = e.vcall(base + MOD_LIST, 4, &args![]).u32();
        let value = f64::from(get_float(e, tile, 0xfac));
        ftol(e, value)
    } else {
        0
    };
    if e.global::<i32>(LAST_ROW) != row {
        let step = setting_float(KNOB_STEP_SETTING);
        let step = if e.global::<i32>(LAST_ROW) < row {
            x87_quiet_bits(e.mem.u32(step))
        } else {
            x87_store32(-x87_load32(e.mem.u32(step)))
        };
        let time = setting_float(KNOB_TIME_SETTING);
        let time = x87_quiet_bits(e.mem.u32(time));
        let manager = in_place::manager(e);
        let pipboy = e.call(PIPBOY_MANAGER, &args![manager]).u32();
        e.call(MOVE_KNOB, &args![pipboy, 0u32, step, time, 1u32]);
        e.set_global(LAST_ROW, row);
    }
    let description = e.mem.u32(base + 0x5c);
    set_string(e, description, 0xfc4, EMPTY_TEXT);
    if item == 0 || mod_item(e) == 0 {
        return;
    }
    let object = word_at_8(e, item);
    let text = e
        .vcall(
            object.wrapping_add(0x74),
            0x10,
            &args![0u32, DESCRIPTION_SIGNATURE],
        )
        .u32();
    let description = e.mem.u32(base + 0x5c);
    set_string(e, description, 0xfc4, text);
    let icon = e.call(ITEM_GET_ICON_ONE, &args![item, 0u32]).u32();
    let image = e.mem.u32(me(e).wrapping_add(0x34));
    set_string(e, image, 0xfcc, icon);
    let value = x87_quiet_bits(e.global::<u32>(DESCRIPTION_FLOAT));
    let trait_id = e
        .call(TILE_TEXT_TO_TRAIT, &args![DESCRIPTION_TRAIT_NAME])
        .u32();
    let tile = e.mem.u32(base + 0x54);
    set_float(e, tile, trait_id as i32, value);
}

// Typed from 00784050
/// `ItemModMenu::DoLeave` (Xbox PDB): leaving the list (`0xf`) hides the tile at +0x4c and, with
/// more than one unfiltered entry, the tile at +0x48.
pub fn item_mod_menu_do_leave(e: &mut Engine, this: Ptr, id: i32, _unused_2: u32) {
    let base = this.addr();
    if id != 0xf {
        return;
    }
    let tile = e.mem.u32(base + 0x4c);
    set_int(e, tile, 0xfa3, 0);
    if e.call(LIST_NUM_UNFILTERED, &args![base + MOD_LIST]).u32() > 1 {
        let tile = e.mem.u32(base + 0x48);
        set_int(e, tile, 0xfa3, 0);
    }
}

// Typed from 007840a0
/// `ItemModMenu::DoGamepadUpEvent` (Xbox PDB): buttons 6 and `0xa` play menu sound 3 and click
/// `0xc` (close); answers whether it handled the button.
pub fn item_mod_menu_do_gamepad_up_event(
    e: &mut Engine,
    this: Ptr,
    button: i32,
    _unused_2: u32,
) -> bool {
    if button != 6 && button != 0xa {
        return false;
    }
    typed_call!(
        super::FAMILY,
        0x0070_6f30,
        super::interface_cpp_p2::interface_play_menu_sound(e, 3)
    );
    e.vcall(this.addr(), 0xc, &args![0xcu32, 0u32]);
    true
}

/// Adds `item` to the mod list with its full name and sets the entry's trait `011d9f4c` to 1;
/// answers the entry.
fn add_mod_entry(e: &mut Engine, item: u32) -> u32 {
    let name = e.call(ITEM_GET_FULL_NAME, &args![item]).u32();
    let list = me(e) + MOD_LIST;
    let entry = e
        .call(LIST_ADD_ITEM, &args![list, item, name, 0u32, 0u32])
        .u32();
    let trait_id = e.global::<u32>(ITEM_MOD_TRAIT);
    set_int(e, entry, trait_id as i32, 1);
    entry
}

/// A new `ItemChange` of `count` of `object` (0x0c bytes; 0 when the allocation fails).
fn new_item_change(e: &mut Engine, object: impl FnOnce(&mut Engine) -> u32) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![0xcu32]).u32();
    if block == 0 {
        return 0;
    }
    let object = object(e);
    e.call(ITEM_CHANGE_CONSTRUCTOR, &args![block, object, 1u32])
        .u32()
}

// Typed from 007840f0
/// `ItemModMenu::Update` (Xbox PDB, no arguments): fills the list for the weapon being modified:
/// an entry for the mod of each of its mod slots, then the player's mods of its group
/// (`GetItemModGroup`) other than those, one entry per item of each stack (copies carry the
/// stack's extra lists); relabels for another language.
pub fn item_mod_menu_update(e: &mut Engine) {
    if mod_item(e) == 0 {
        return;
    }
    let weapon = word_at_8(e, mod_item(e));
    let mut mods = [0u32; 3];
    let slots = e.call(ITEM_GET_MOD_SLOTS, &args![mod_item(e)]).u8() as i8;
    if slots != 0 {
        for (i, bit) in [1u32, 2, 4].into_iter().enumerate() {
            if (slots as i32 as u32) & bit == 0 {
                continue;
            }
            mods[i] = e.call(WEAPON_MOD, &args![weapon, bit]).u32();
            let mod_object = mods[i];
            let item = new_item_change(e, |_| mod_object);
            let entry = add_mod_entry(e, item);
            set_entry_trait(e, entry, 0xfa3, 1);
        }
    }
    e.with_stack(8, |e, group| {
        super::menu_manager::empty_list(e, group.addr());
        let player = e.global::<u32>(PLAYER);
        let changes = e.call(GET_INVENTORY_CHANGES, &args![player]).u32();
        let object = word_at_8(e, mod_item(e));
        e.call(GET_ITEM_MOD_GROUP, &args![changes, object, group]);
        let mut node = group.addr();
        while node != 0 && node_item(e, node) != 0 {
            let mut k = 0i32;
            loop {
                let stack = node_item(e, node);
                if k >= word_at_4(e, stack) as i32 {
                    break;
                }
                let stack = node_item(e, node);
                let is_fitted = |e: &mut Engine| {
                    mods.iter().any(|&fitted| {
                        let object = word_at_8(e, stack);
                        object == fitted
                    })
                };
                if !is_fitted(e) {
                    if k == 0 {
                        add_mod_entry(e, stack);
                    } else {
                        let copy = new_item_change(e, |e| {
                            let stack = node_item(e, node);
                            word_at_8(e, stack)
                        });
                        let stack = node_item(e, node);
                        let mut extra = word_at_0(e, stack);
                        while extra != 0 && node_item(e, extra) != 0 {
                            let element = extra;
                            let list = word_at_0(e, copy);
                            e.call(LIST_ADD_OBJECT, &args![list, element]);
                            extra = word_at_4(e, extra);
                        }
                        add_mod_entry(e, copy);
                    }
                }
                k += 1;
            }
            node = word_at_4(e, node);
        }
        let language = setting_string(e, LANGUAGE_SETTING);
        if e.call(STRING_COMPARE, &args![language, LANGUAGE_DEFAULT])
            .i32()
            != 0
        {
            relabel(e);
        }
        e.call(SIMPLE_LIST_DESTRUCTOR, &args![group]);
    });
}

/// The labels [`item_mod_menu_update`] sets for another language.
fn relabel(e: &mut Engine) {
    let text = setting_string(e, 0x011d_4378);
    let menu_tile = word_at_4(e, me(e));
    let child = e
        .call(TILE_GET_CHILD_BY_NAME, &args![menu_tile, LABEL_CHILD_NAME])
        .u32();
    set_string(e, child, 0xfc4, text);
    let title = e.global::<u32>(TITLE_TRAIT);
    for offset in [0x38u32, 0x4c] {
        let text = setting_string(e, 0x011d_4da4);
        let tile = e.mem.u32(me(e).wrapping_add(offset));
        set_string(e, tile, title as i32, text);
    }
    for (offset, setting) in [(0x54u32, 0x011d_1f2cu32), (0x58, 0x011d_29f4)] {
        let text = setting_string(e, setting);
        let tile = e.mem.u32(me(e).wrapping_add(offset));
        set_string(e, tile, 0xfc4, text);
    }
}

// Typed from 007846a0
/// `ItemModMenu::ResetMenu` (Xbox PDB, no arguments): clears the list (vtable `+0x1c`), the item
/// being modified, leaves the list, removes the tile at +0x48's fade control `0xfa9` and hides
/// it.
pub fn item_mod_menu_reset_menu(e: &mut Engine) {
    e.vcall(me(e) + MOD_LIST, 0x1c, &args![]);
    e.set_global(MOD_ITEM, 0u32);
    e.vcall(me(e), 0x14, &args![0xfu32, 0u32]);
    let tile = e.mem.u32(me(e) + 0x48);
    e.call(TILE_REMOVE_FADE_CONTROL, &args![tile, TRAIT_0XFA9]);
    let tile = e.mem.u32(me(e) + 0x48);
    set_int(e, tile, 0xfa3, 0);
}

// Typed from 00783410
/// `ItemModMenu::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor and, when bit 0 of
/// `flags` is set, frees the object. Returns `this`.
pub fn item_mod_menu_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x0078_3650,
        item_mod_menu_destructor(e, this)
    );
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00783650
/// The `ItemModMenu` destructor: stores the class's vtable, removes the fade control `0xfa9` of the
/// tile at +0x48, clears `pMe`, destroys the item list and runs the `Menu` destructor.
pub fn item_mod_menu_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), ITEM_MOD_MENU_VTABLE);
    let tile = e.mem.u32(this.addr().wrapping_add(0x48));
    e.call(TILE_REMOVE_FADE_CONTROL, &args![tile, TRAIT_0XFA9]);
    e.set_global(ITEM_MOD_MENU, 0u32);
    e.call(LIST_BOX_DESTRUCTOR, &args![this.byte_add(MOD_LIST)]);
    e.call(MENU_DESTRUCTOR, &args![this]);
}

// Typed from 00784710
/// `ItemModMenu::InitItemModMenu` (Xbox PDB, cdecl: item, flag): with a menu, takes `item` as the
/// item being modified (when given); with the flag, a worn weapon is unequipped for modding (the
/// byte static set). Sets the health bar, the damage (weapons, `CalcWeaponDamageForDisplay`) or
/// armour rating line, the name; for a given item rebuilds the list (`Update`) with the icon;
/// sorts the list, focuses its first entry with a gamepad, enters it, and for a given item opens
/// the menu and shows tutorial 6.
pub fn item_mod_menu_init_item_mod_menu(e: &mut Engine, item: u32, flag: u8) {
    if flag != 0 {
        e.set_global(MODDING_UNEQUIPPED, 0u8);
    }
    if me(e) == 0 {
        return;
    }
    if item != 0 {
        e.set_global(MOD_ITEM, item);
    }
    if mod_item(e) != 0 && flag != 0 && e.call(ITEM_GET_WORN, &args![mod_item(e), 0u32]).bool() {
        e.call(ITEM_SET_IS_MODDING, &args![mod_item(e)]);
        let extra = first_extra_list(e, mod_item(e));
        let count = word_at_4(e, mod_item(e));
        let object = word_at_8(e, mod_item(e));
        let player = e.global::<u32>(PLAYER);
        e.call(
            QUEUE_UNEQUIP,
            &args![player, object, count, extra, 0u32, 0u32, 1u32],
        );
        e.set_global(MODDING_UNEQUIPPED, 1u8);
    }
    let health = e.call(ITEM_GET_HEALTH, &args![mod_item(e), 1u32]).f64();
    let ratio = x87_store32(x87_div(health, e.global::<f64>(FULL_HEALTH)));
    let bar = e.mem.u32(me(e) + 0x38);
    set_float(e, bar, 0x1004, ratio);
    let bar = e.mem.u32(me(e) + 0x38);
    set_int(e, bar, 0xfa3, 1);
    let object = word_at_8(e, mod_item(e));
    let title = e.global::<u32>(TITLE_TRAIT);
    let value_trait = VALUE_TRAIT;
    if u32::from(e.mem.u8(object.wrapping_add(4))) == 0x28 {
        let text = setting_string(e, 0x011d_2c7cu32);
        let tile = e.mem.u32(me(e) + 0x3c);
        set_string(e, tile, title as i32, text);
        let object = word_at_8(e, mod_item(e));
        // 00784856: the cdecl `006450f0` reads four words (its [EBP+0x14] too); the fourth is
        // the 0 pushed at 0078483d (ADD ESP,0xc pops only three, the slot is reused for
        // `004bd510`'s first word).
        let damage = e
            .call(CALC_WEAPON_DAMAGE, &args![object, ratio, item, 0u32])
            .f64();
        let rounded = e
            .call(
                ROUND_TO_MULTIPLE,
                &args![x87_store32(damage), 1.0f32.to_bits()],
            )
            .f64();
        let damage = ftol(e, rounded);
        let trait_id = e.global::<u32>(value_trait);
        let tile = e.mem.u32(me(e) + 0x3c);
        set_int(e, tile, trait_id as i32, damage);
        let object = word_at_8(e, mod_item(e));
        let name = super::interface_cpp_p2::name_characters(e, object.wrapping_add(0x30));
        let tile = e.mem.u32(me(e) + 0x28);
        set_string(e, tile, 0xfc4, name);
    } else {
        let text = setting_string(e, 0x011d_20c4u32);
        let tile = e.mem.u32(me(e) + 0x3c);
        set_string(e, tile, title as i32, text);
        let object = word_at_8(e, mod_item(e));
        let armor = e.call(ARMOR_VALUE, &args![object]).f64();
        let armor = ftol(e, armor);
        // 007848f1: the cdecl `00646360` takes (armour, ratio); its second word is the
        // ratio pushed at 007848d2 (ADD ESP,4 pops only the first, the slot is reused
        // for `00476b20`).
        let rating = e.call(CALC_ARMOR_RATING, &args![armor, ratio]).f64();
        let rounded = e.call(HEALTH_ROUND, &args![x87_store32(rating)]).f64();
        let rating = ftol(e, rounded);
        let trait_id = e.global::<u32>(value_trait);
        let tile = e.mem.u32(me(e) + 0x3c);
        set_int(e, tile, trait_id as i32, rating);
    }
    if item != 0 {
        e.vcall(me(e) + MOD_LIST, 0x1c, &args![]);
        let icon = e.call(ITEM_GET_ICON_ONE, &args![mod_item(e), 0u32]).u32();
        let image = e.mem.u32(me(e) + 0x34);
        set_string(e, image, 0xfcc, icon);
        typed_call!(super::FAMILY, 0x0078_40f0, item_mod_menu_update(e));
    }
    let list = me(e) + MOD_LIST;
    e.call(
        LIST_SORT,
        &args![list, 0x0078_36d0u32, 0u32, 0x7fff_ffffu32],
    );
    e.vcall(me(e) + MOD_LIST, 0x20, &args![0x0078_3810u32]);
    if item != 0 && e.call(GAMEPAD_IN_USE, &args![]).bool() {
        // 007849ca: the list's +0x14 (`007a30a0`, RET 8) takes the 1 and 0 pushed last;
        // the 0xfc3 and 1 pushed first are the last two words of `00715860` (RET 0xc).
        let first = e.vcall(me(e) + MOD_LIST, 0x14, &args![1u32, 0u32]).u32();
        let manager = in_place::manager(e);
        e.call(SET_FOCUS_TARGET, &args![manager, first, 0xfc3u32, 1u32]);
    }
    let highlighted = e.vcall(me(e) + MOD_LIST, 4, &args![]).u32();
    e.vcall(me(e), 0x10, &args![0xfu32, highlighted]);
    if item != 0 {
        e.call(INTERFACE_OPEN_CALL, &args![1u32, 0u32, 0u32]);
        let class = typed_call!(super::FAMILY, 0x0078_3640, fn_00783640(e));
        let manager = in_place::manager(e);
        e.call(
            SHOW_TUTORIAL,
            &args![manager.wrapping_add(0x4d4), 6u32, class, 0x1f4u32],
        );
    }
}

/// This unit's functions, by exe address (its `DoClick`, `007838a0`, is overridable: callers keep
/// calling it by address).
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0078_3310, item_mod_menu_item_mod_menu(Ptr) -> Ptr),
        entry!(0x0078_33d0, item_mod_menu_get_class(Ptr) -> u32),
        entry!(0x0078_33e0, item_mod_menu_attach_tile_by_id(Ptr, i32, u32)),
        entry!(
            0x0078_3410,
            item_mod_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x0078_3440, item_mod_menu_create() -> u32),
        entry!(0x0078_3640, fn_00783640() -> u32),
        entry!(0x0078_3650, item_mod_menu_destructor(Ptr)),
        entry!(0x0078_36d0, item_mod_menu_init_func(u32, u32)),
        entry!(0x0078_3810, fn_00783810(u32, u32) -> i32),
        entry!(0x0078_3af0, item_mod_menu_item_mod_item(Ptr, u32) -> bool),
        entry!(0x0078_3ed0, item_mod_menu_do_enter(Ptr, i32, u32)),
        entry!(0x0078_4050, item_mod_menu_do_leave(Ptr, i32, u32)),
        entry!(
            0x0078_40a0,
            item_mod_menu_do_gamepad_up_event(Ptr, i32, u32) -> bool
        ),
        entry!(0x0078_40f0, item_mod_menu_update()),
        entry!(0x0078_46a0, item_mod_menu_reset_menu()),
        entry!(0x0078_4710, item_mod_menu_init_item_mod_menu(u32, u8)),
    ]
}
