//! The repair menu unit (the Xbox PDB's `fallout/interface/menus/repairmenu` source): the menu's
//! constructor and destructor, its class and tile attaching, the all-tiles check, the error
//! message, the leave and gamepad button, the reset and the entry set-up. The translation is
//! engine-fallout-interface's `repairmenu.rs`, which these functions replace at the same
//! addresses.
//!
//! **Native.** The menu singleton, the item being repaired, the four trait ids and the knob
//! index are read and written in place, as are the words at +0, +4 and +8 of an entry, a form's
//! type byte, a setting's text and float address, the menu constructor and the list node's item.
//!
//! **Floats.** The main thread's precision: plain `f32`; the x87 steps of the longer functions
//! go through engine-core's helpers in the exe's order.

use super::interface_cpp::in_place;
use super::interface_cpp_p2::interface_play_menu_sound;
use crate::dispatch;
use engine_core::prelude::*;
use engine_core::typed_call;

/// `RepairMenu::pMe` (Xbox PDB static): the menu singleton.
const REPAIR_MENU: u32 = 0x011d_a75c;
/// The menu class number.
const REPAIR_MENU_CLASS: u32 = 0x40b;
/// `RepairMenu`'s vtable.
const REPAIR_MENU_VTABLE: u32 = 0x0107_5c5c;
/// The four trait ids the constructor looks up (`iUT_Title`, `iUT_Value`, `iUT_Enabled` and
/// `iUT_IsRepairItem`; which address is which is not confirmed).
const TITLE_TRAIT: u32 = 0x011d_a74c;
const VALUE_TRAIT: u32 = 0x011d_a754;
const ENABLED_TRAIT: u32 = 0x011d_a750;
const IS_REPAIR_ITEM_TRAIT: u32 = 0x011d_a748;
/// `RepairMenu::pBrokenItem` (Xbox PDB static): the `ItemChange` being repaired.
const BROKEN_ITEM: u32 = 0x011d_a760;
/// Offset of `lbRepairList` (Xbox PDB).
const REPAIR_LIST: u32 = 0x5c;
/// Tile traits.
const TRAIT_0XFA9: i32 = 0xfa9;

/// `ListBox<ItemChange *>::ListBox<ItemChange *>`.
const LIST_BOX_CONSTRUCTOR: u32 = 0x0073_0810;
/// The list box's destructor body.
const LIST_BOX_DESTRUCTOR: u32 = 0x0073_08e0;
/// `Tile::TextToTrait` (cdecl, one word).
const TILE_TEXT_TO_TRAIT: u32 = 0x00a0_1860;
/// `Tile::RemoveFadeControl` (`this`, trait).
const TILE_REMOVE_FADE_CONTROL: u32 = 0x00a0_7dc0;
/// `operator delete` (cdecl, block).
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `Tile::ReadFile` (`this` + file name), `Tile::GetMenu`.
const TILE_READ_FILE: u32 = 0x00a0_1b00;
const TILE_GET_MENU: u32 = 0x00a0_3c90;
/// `Menu::SetMenuTile` (`this`, tile, flag).
const MENU_SET_MENU_TILE: u32 = 0x00a1_dc70;
/// Sets the byte at +0x1c of `this` to 1 (on a menu `bRenderedMenu`).
const SET_BYTE_AT_0X1C: u32 = 0x0086_7a20;
/// The print function the menu reports a missing tile with (cdecl).
const PRINT_MESSAGE: u32 = 0x005b_5e40;
/// Reads a float trait of a tile (`this`, trait; result in ST0).
const GET_FLOAT_TRAIT: u32 = 0x00a0_11b0;
/// Sets a float trait of a tile (`this`, trait, value, flag).
const SET_FLOAT_TRAIT: u32 = 0x00a0_12d0;
/// `Tile::GetMaximumDepth` (no arguments; result in ST0).
const TILE_GET_MAXIMUM_DEPTH: u32 = 0x00a0_1530;
/// `ListBox<unsigned int>::Initialize` (`this`, container tile, template) and a list box call
/// with one word (`007a1950(0, word)` behind it).
const LIST_BOX_INITIALIZE: u32 = 0x0075_a0d0;
const LIST_BOX_WITH_FLAG: u32 = 0x007a_1930;
/// `Tile::Poke` (`this`, trait, float).
const TILE_POKE: u32 = 0x00a0_1290;
/// `Menu::PrepForVisibility` (`this`, flag).
const MENU_PREP_FOR_VISIBILITY: u32 = 0x00a1_dc20;
/// The `Menu` destructor body.
const MENU_DESTRUCTOR: u32 = 0x00a1_c520;
/// The menu file name, the missing-tile message and the list template.
const MENU_FILE: u32 = 0x0107_5d14;
const MISSING_TILE_MESSAGE: u32 = 0x0107_5cc0;
const ITEM_TEMPLATE_NAME: u32 = 0x0107_5ca4;
/// The `double` stacking types the depth is set for.
const STACKING_TYPE_ONE: u32 = 0x0107_04f0;
const STACKING_TYPE_TWO: u32 = 0x0107_04e8;
const TRAIT_STACKING_TYPE: i32 = 0xfa7;
const TRAIT_DEPTH: i32 = 0xfad;

/// Tile functions: the integer setter, the string setter, the float getter and setter, the
/// child by id, `Tile::IsTrue`, `Tile::HasFadeControl`, `Tile::AddFadeControl`.
const TILE_SET_INT: u32 = 0x0070_0320;
const TILE_SET_STRING: u32 = 0x00a0_1350;
const TILE_HAS_FADE_CONTROL: u32 = 0x00a0_7ed0;
const TILE_ADD_FADE_CONTROL: u32 = 0x00a0_7c60;
const TILE_GET_CHILD_BY_ID: u32 = 0x00a0_3eb0;
/// `ItemChange`'s health and worn question, and the player's skill owner.
const ITEM_GET_HEALTH: u32 = 0x004b_cdb0;
const ITEM_GET_WORN: u32 = 0x004b_ddd0;
const PLAYER: u32 = 0x011d_ea3c;
const GET_CLAMPED_ACTOR_VALUE: u32 = 0x0066_ef20;
const GET_REPAIRED_CONDITION: u32 = 0x0064_8090;
/// The `double`s `0.0`, `0.6`, `100.0` and `255.0`.
const ZERO_DOUBLE: u32 = 0x0101_2060;
const SIX_TENTHS_DOUBLE: u32 = 0x0102_90b8;
const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
const TWO_FIFTY_FIVE_DOUBLE: u32 = 0x0101_e568;
/// The list box's unfiltered count.
const LIST_BOX_NUM_UNFILTERED: u32 = 0x0071_ae60;

/// The `float`s the error message's fade control is given: `255.0`, `64.0`, `2.0`.
const FULL_ALPHA_FLOAT: u32 = 0x0102_3cd8;
const SIXTY_FOUR_FLOAT: u32 = 0x0101_e6ec;
const TWO_FLOAT: u32 = 0x0101_62c0;

fn me(e: &Engine) -> u32 {
    e.global::<u32>(REPAIR_MENU)
}

/// The tile word at `offset` of the open menu.
fn menu_tile(e: &Engine, offset: u32) -> u32 {
    e.mem.u32(me(e).wrapping_add(offset))
}

// Typed from 007b5400
/// `RepairMenu::RepairMenu` (Xbox PDB): constructs the `Menu` base, stores the class's vtable,
/// constructs the repair list at +0x5c and looks up the four trait ids the menu keeps in
/// statics. Returns `this`.
pub fn repair_menu_repair_menu(e: &mut Engine, this: Ptr) -> Ptr {
    super::menu_manager::menu_base(e, this.addr());
    e.mem.set_u32(this.addr(), REPAIR_MENU_VTABLE);
    e.call(LIST_BOX_CONSTRUCTOR, &args![this.byte_add(REPAIR_LIST)]);
    for (name, slot) in [
        (0x0106_ed20u32, TITLE_TRAIT),
        (0x0106_ed18, VALUE_TRAIT),
        (0x0107_0244, ENABLED_TRAIT),
        (0x0107_5c44, IS_REPAIR_ITEM_TRAIT),
    ] {
        let id = e.call(TILE_TEXT_TO_TRAIT, &args![name]).u32();
        e.set_global(slot, id);
    }
    this
}

// Typed from 007b54b0
/// `RepairMenu::GetClass` (Xbox PDB): the class number `0x40b`.
pub fn repair_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    REPAIR_MENU_CLASS
}

// Typed from 007b54c0
/// `RepairMenu::AttachTileByID` (Xbox PDB): stores `tile` as `pTiles[id]` when `0 <= id < 13`.
pub fn repair_menu_attach_tile_by_id(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    if (0..0xd).contains(&id) {
        e.mem.set_u32(this.addr() + 0x28 + 4 * id as u32, tile);
    }
}

// Typed from 007b54f0
/// `RepairMenu::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor and, when bit 0 of
/// `flags` is set, frees the object. Returns `this`.
pub fn repair_menu_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x007b_5770, fn_007b5770(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 007b5720
/// The menu class number `0x40b`, without an object (no `this`).
pub fn fn_007b5720(_e: &mut Engine) -> u32 {
    REPAIR_MENU_CLASS
}

// Typed from 007b5730
/// Whether all thirteen tiles of `pTiles` are set.
pub fn fn_007b5730(e: &mut Engine, this: Ptr) -> bool {
    (0..0xd).all(|i| e.mem.u32(this.addr() + 0x28 + 4 * i) != 0)
}

// Typed from 007b5770
/// The `RepairMenu` destructor: stores the class's vtable, removes the fade control `0xfa9` of
/// the tile at +0x48, clears `pMe`, destroys the repair list and runs the `Menu` destructor.
pub fn fn_007b5770(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), REPAIR_MENU_VTABLE);
    let tile = e.mem.u32(this.addr().wrapping_add(0x48));
    e.call(TILE_REMOVE_FADE_CONTROL, &args![tile, TRAIT_0XFA9]);
    e.set_global(REPAIR_MENU, 0u32);
    e.call(LIST_BOX_DESTRUCTOR, &args![this.byte_add(REPAIR_LIST)]);
    e.call(MENU_DESTRUCTOR, &args![this]);
}

// Typed from 007b5520
/// `RepairMenu::Create` (Xbox PDB, cdecl, no arguments): deletes an open menu of the class,
/// reads the menu file and takes its menu as `pMe`. For a menu of this class: attaches the tile,
/// marks it rendered, checks all thirteen tiles (else prints a message and answers 0), sets the
/// depth for the two stacking types, sets up the repair list on the tile at +0x2c, calls
/// `007a1930(list, 0)`, pokes 1.0 into the trait of the tiles at +0x3c and +0x50 and prepares the
/// menu for showing (flag 1). Returns the root tile. A menu of another class is deleted (when it
/// has a tile) and the result is 0.
pub fn repair_menu_create(e: &mut Engine) -> u32 {
    let interface = in_place::manager(e);
    let class = typed_call!(super::FAMILY, 0x007b_5720, fn_007b5720(e));
    let old = in_place::menu_by_class(e, class as i32);
    if old != 0 {
        e.vcall(old, 0, &args![1u32]);
    }
    let reader = in_place::menus_root(e, interface);
    let root = e.call(TILE_READ_FILE, &args![reader, MENU_FILE]).u32();
    let menu = e.call(TILE_GET_MENU, &args![root]).u32();
    e.set_global(REPAIR_MENU, menu);
    if me(e) != 0 {
        let class = e.vcall(me(e), 0x34, &args![]).u32();
        if class == typed_call!(super::FAMILY, 0x007b_5720, fn_007b5720(e)) {
            return finish_create(e, root);
        }
    }
    if me(e) != 0 && e.mem.u32(me(e).wrapping_add(4)) != 0 {
        let menu = me(e);
        e.vcall(menu, 0, &args![1u32]);
    }
    0
}

/// The part of [`repair_menu_create`] after the menu of the class was read.
fn finish_create(e: &mut Engine, root: u32) -> u32 {
    let menu = me(e);
    e.call(MENU_SET_MENU_TILE, &args![menu, root, 0u32]);
    let menu = me(e);
    e.call(SET_BYTE_AT_0X1C, &args![menu]);
    if !typed_call!(super::FAMILY, 0x007b_5730, fn_007b5730(e, Ptr::new(me(e)))) {
        e.call(PRINT_MESSAGE, &args![MISSING_TILE_MESSAGE]);
        return 0;
    }
    let kind = e
        .call(GET_FLOAT_TRAIT, &args![root, TRAIT_STACKING_TYPE])
        .f64();
    let matches = kind == e.global::<f64>(STACKING_TYPE_ONE) || {
        let again = e
            .call(GET_FLOAT_TRAIT, &args![root, TRAIT_STACKING_TYPE])
            .f64();
        again == e.global::<f64>(STACKING_TYPE_TWO)
    };
    if matches {
        let depth = e.call(TILE_GET_MAXIMUM_DEPTH, &args![]).f64();
        e.call(
            SET_FLOAT_TRAIT,
            &args![root, TRAIT_DEPTH, x87_store32(depth), true],
        );
    }
    let container = e.mem.u32(me(e).wrapping_add(0x2c));
    let list = me(e).wrapping_add(REPAIR_LIST);
    e.call(
        LIST_BOX_INITIALIZE,
        &args![list, container, ITEM_TEMPLATE_NAME],
    );
    let list = me(e).wrapping_add(REPAIR_LIST);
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

// Typed from 007b6970
/// `RepairMenu::ShowErrorMessage` (Xbox PDB; `RET 4`: the text): shows it in the tile at +0x48
/// (and that tile, hiding the one at +0x4c) and, unless it has one, gives it a fade control on
/// its alpha (`0xfa9`: 255, 64, 2.0, 1).
pub fn repair_menu_show_error_message(e: &mut Engine, this: Ptr, text: u32) {
    let base = this.addr();
    let tile = e.mem.u32(base + 0x48);
    e.call(TILE_SET_STRING, &args![tile, 0xfc4u32, text, 1u32]);
    let tile = e.mem.u32(base + 0x4c);
    e.call(TILE_SET_INT, &args![tile, 0xfa3u32, 0u32]);
    let tile = e.mem.u32(base + 0x48);
    e.call(TILE_SET_INT, &args![tile, 0xfa3u32, 1u32]);
    let tile = e.mem.u32(base + 0x48);
    if !e.call(TILE_HAS_FADE_CONTROL, &args![tile, 0xfa9u32]).bool() {
        let full = x87_quiet_bits(e.global::<u32>(FULL_ALPHA_FLOAT));
        let low = x87_quiet_bits(e.global::<u32>(SIXTY_FOUR_FLOAT));
        let period = x87_quiet_bits(e.global::<u32>(TWO_FLOAT));
        let tile = e.mem.u32(base + 0x48);
        e.call(
            TILE_ADD_FADE_CONTROL,
            &args![tile, 0xfa9u32, full, low, period, 1u32],
        );
    }
}

// Typed from 007b6a00
/// `RepairMenu::DoLeave` (Xbox PDB; `RET 8`: id, tile): id 0xe hides the tile at +0x4c and, when
/// the list has more than one item, the one at +0x48.
pub fn repair_menu_do_leave(e: &mut Engine, this: Ptr, id: i32, _tile: u32) {
    if id != 0xe {
        return;
    }
    let base = this.addr();
    let tile = e.mem.u32(base + 0x4c);
    e.call(TILE_SET_INT, &args![tile, 0xfa3u32, 0u32]);
    if e.call(LIST_BOX_NUM_UNFILTERED, &args![base + REPAIR_LIST])
        .u32()
        > 1
    {
        let tile = e.mem.u32(base + 0x48);
        e.call(TILE_SET_INT, &args![tile, 0xfa3u32, 0u32]);
    }
}

// Typed from 007b6a50
/// `RepairMenu::DoGamepadUpEvent` (Xbox PDB; `RET 8`: a button code and an unused word): codes 6
/// and 10 play menu sound 3 and click (vtable +0xc) id 0xc. Returns false (the code never sets
/// its result).
pub fn repair_menu_do_gamepad_up_event(
    e: &mut Engine,
    this: Ptr,
    code: u32,
    _unused_2: u32,
) -> bool {
    if code == 6 || code == 0xa {
        typed_call!(super::FAMILY, 0x0070_6f30, interface_play_menu_sound(e, 3));
        e.vcall(this.addr(), 0xc, &args![0xcu32, 0u32]);
    }
    false
}

// Typed from 007b6fb0
/// `RepairMenu::ResetMenu` (Xbox PDB, no arguments): empties the list (vtable +0x1c), clears
/// `pBrokenItem`, moves the focus to tile 0xe (vtable +0x14), removes the fade control of the
/// tile at +0x48 and hides it.
pub fn repair_menu_reset_menu(e: &mut Engine) {
    let list = me(e) + REPAIR_LIST;
    e.vcall(list, 0x1c, &args![]);
    e.set_global(BROKEN_ITEM, 0u32);
    let menu = me(e);
    e.vcall(menu, 0x14, &args![0xeu32, 0u32]);
    let tile = menu_tile(e, 0x48);
    e.call(TILE_REMOVE_FADE_CONTROL, &args![tile, TRAIT_0XFA9]);
    let tile = menu_tile(e, 0x48);
    e.call(TILE_SET_INT, &args![tile, 0xfa3u32, 0u32]);
}

/// `0040ebd0`: the smaller of two floats (`a` when `b > a`, else `b`, also when either is NaN),
/// quieted as its `FLD` does.
fn float_min(a: u32, b: u32) -> f64 {
    let (a, b) = (x87_load32(a), x87_load32(b));
    if b > a {
        a
    } else {
        b
    }
}

// Typed from 007b57f0
/// `RepairMenu::InitFunc` (Xbox PDB, `cdecl`: a tile and its `ItemChange`): with both, gives the
/// tile trait `0xfaa` 0xe, shows it (`0xfa3`) when its index (`0xfac`) is not below `0.0`, sets
/// the health bar (`0xfb1` of child 0xf) to the item's health times 0.6, marks a worn item
/// (`0xfa3` of the tile list's element), and sets `0x1004` to the condition the broken item
/// would reach repaired with it (`GetRepairedCondition / 100`, at most 1).
pub fn repair_menu_init_func(e: &mut Engine, tile: u32, item: u32) {
    if tile == 0 || item == 0 {
        return;
    }
    let health = x87_store32(e.call(ITEM_GET_HEALTH, &args![item, 1u32]).f64());
    set_int(e, tile, 0xfaa, 0xe);
    let index = f64::from(get_float(e, tile, 0xfac));
    let zero: f64 = e.global(ZERO_DOUBLE);
    // `FCOMP double 0.0; TEST AH,1; JNZ`: hidden when below `0.0` or NaN.
    let shown = !matches!(
        index.partial_cmp(&zero),
        Some(std::cmp::Ordering::Less) | None
    );
    set_int(e, tile, 0xfa3, i32::from(shown));
    let factor: f64 = e.global(SIX_TENTHS_DOUBLE);
    let bar = x87_store32(x87_mul(x87_m32(health), factor));
    let child = e.call(TILE_GET_CHILD_BY_ID, &args![tile, 0xfu32]).u32();
    set_float(e, child, 0xfb1, x87_quiet_bits(bar));
    if e.call(ITEM_GET_WORN, &args![item, 0u32]).bool() {
        // `00559450` and `006317a0` (in place): the tile list's head node, then its item.
        let node = e.mem.u32(tile.wrapping_add(4));
        let worn = e.mem.u32(node.wrapping_add(8));
        set_int(e, worn, 0xfa3, 1);
    }
    let broken = broken(e);
    let broken_health = x87_store32(e.call(ITEM_GET_HEALTH, &args![broken, 1u32]).f64());
    // `0x7B58DB` (JIP LN NVSE's `SetRepairListValuesHook`, O2, with `bEnableFO3Repair`): JIP's
    // repair amount from the two healths replaces the condition below (to `0x7B592A`). One load
    // while off.
    let jip = if e.jip_patches() & engine_core::extend::jip_patches::ENABLE_FO3_REPAIR != 0 {
        e.site(0x007b_58db, &[health, broken_health])
    } else {
        None
    };
    let limited = match jip {
        Some(bits) => f64::from(f32::from_bits(bits)),
        None => repaired_limit(e, health, broken_health),
    };
    set_float(e, tile, 0x1004, x87_store32(limited));
}

/// The menu singleton.
fn broken(e: &Engine) -> u32 {
    e.global::<u32>(BROKEN_ITEM)
}

/// [`repair_menu_init_func`]'s condition the broken item (health `broken_health`) would reach
/// repaired with an item of health `health`: `GetRepairedCondition / 100`, at most 1.
fn repaired_limit(e: &mut Engine, health: u32, broken_health: u32) -> f64 {
    let fraction = e.with_stack(4, |e, extra| {
        e.mem.set_u32(extra.addr(), 0xffff_ffff);
        let player = e.global::<u32>(PLAYER);
        let skill = e
            .call(GET_CLAMPED_ACTOR_VALUE, &args![player + 0xa4, 0x27u32])
            .u32();
        let condition = e
            .call(
                GET_REPAIRED_CONDITION,
                &args![skill, broken_health, health, extra],
            )
            .f64();
        let hundred: f64 = e.global(HUNDRED_DOUBLE);
        x87_store32(x87_div(condition, hundred))
    });
    // `0040ebd0` (in place): the smaller of the two floats, 1.0 as its bits.
    float_min(fraction, 1.0f32.to_bits())
}

/// [`fn_007b5950`]'s "below full alpha": the alpha (`0xfa9`) of the item's tile below `255.0`
/// (`FCOMP; TEST AH,5; JP`: ordered).
fn below_full_alpha(e: &mut Engine, tile: u32) -> bool {
    // `007b5370` (in place): the slot `[tile + 4 + 4] + 8`.
    let slot = e.mem.u32(tile.wrapping_add(8)).wrapping_add(8);
    let item_tile = e.mem.u32(slot);
    let alpha = f64::from(get_float(e, item_tile, 0xfa9));
    alpha < e.global::<f64>(TWO_FIFTY_FIVE_DOUBLE)
}

/// The health order of two `ItemChange`s as the compare functions read it: 1 when the second's
/// health is above the first's, -1 when below, 0 otherwise (or unordered).
fn health_order(e: &mut Engine, first: u32, second: u32, flag: u32) -> i32 {
    let a = e.call(ITEM_GET_HEALTH, &args![first, flag]).f64();
    let b = e.call(ITEM_GET_HEALTH, &args![second, flag]).f64();
    if b > a {
        return 1;
    }
    let a = e.call(ITEM_GET_HEALTH, &args![first, flag]).f64();
    let b = e.call(ITEM_GET_HEALTH, &args![second, flag]).f64();
    if b < a {
        -1
    } else {
        0
    }
}

// Typed from 007b5950
/// Unnamed (`cdecl`: two list items; the repair list's sort order): items whose tile has
/// `iUT_IsRepairItem`-like trait set come first, then items at full alpha; then by health
/// (higher first, the order reversed when both are below full alpha); then worn items first.
pub fn fn_007b5950(e: &mut Engine, first: u32, second: u32) -> i32 {
    let trait_id = e.global::<u32>(IS_REPAIR_ITEM_TRAIT);
    let first_tile = e.mem.u32(first);
    let first_set = set_true(e, first_tile, trait_id);
    let trait_id = e.global::<u32>(IS_REPAIR_ITEM_TRAIT);
    let second_tile = e.mem.u32(second);
    let second_set = set_true(e, second_tile, trait_id);
    let first_tile = e.mem.u32(first);
    let first_dim = below_full_alpha(e, first_tile);
    let second_tile = e.mem.u32(second);
    let second_dim = below_full_alpha(e, second_tile);
    if first_set && !second_set {
        return -1;
    }
    if !first_set && second_set {
        return 1;
    }
    if first_dim && !second_dim {
        return 1;
    }
    if !first_dim && second_dim {
        return -1;
    }
    let first_item = e.mem.u32(first + 4);
    let second_item = e.mem.u32(second + 4);
    let mut order = health_order(e, first_item, second_item, 1);
    if first_dim && second_dim {
        order = order.wrapping_neg();
    }
    if order == 0 {
        if e.call(ITEM_GET_WORN, &args![first_item, 0u32]).bool() {
            order = -1;
        } else if e.call(ITEM_GET_WORN, &args![second_item, 0u32]).bool() {
            order = 1;
        }
    }
    order
}

/// `Tile::IsTrue` (the dispatch family's).
fn set_true(e: &mut Engine, tile: u32, trait_id: u32) -> bool {
    typed_call!(
        dispatch::FAMILY,
        0x00a0_1230,
        dispatch::tile::is_true(e, Ptr::new(tile), trait_id as i32)
    )
}

/// `Tile::GetFloat` (the dispatch family's).
fn get_float(e: &mut Engine, tile: u32, trait_id: i32) -> f32 {
    typed_call!(
        dispatch::FAMILY,
        0x00a0_11b0,
        dispatch::tile::get_float(e, Ptr::new(tile), trait_id)
    )
}

/// `Tile::SetFloat` with the flag 1 (the dispatch family's), the float's bits.
fn set_float(e: &mut Engine, tile: u32, trait_id: i32, bits: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x00a0_12d0,
        dispatch::tile::set_float(e, Ptr::new(tile), trait_id, f32::from_bits(bits), 1)
    );
}

/// `Tile::SetInt` (the dispatch family's).
fn set_int(e: &mut Engine, tile: u32, trait_id: i32, value: i32) {
    typed_call!(
        dispatch::FAMILY,
        0x0070_0320,
        dispatch::tile::set_int(e, Ptr::new(tile), trait_id, value)
    );
}

/// This unit's native functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x007b_5400, repair_menu_repair_menu(Ptr) -> Ptr),
        entry!(0x007b_54b0, repair_menu_get_class(Ptr) -> u32),
        entry!(0x007b_54c0, repair_menu_attach_tile_by_id(Ptr, i32, u32)),
        entry!(
            0x007b_54f0,
            repair_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x007b_5520, repair_menu_create() -> u32),
        entry!(0x007b_5720, fn_007b5720() -> u32),
        entry!(0x007b_5730, fn_007b5730(Ptr) -> bool),
        entry!(0x007b_5770, fn_007b5770(Ptr)),
        entry!(0x007b_57f0, repair_menu_init_func(u32, u32)),
        entry!(0x007b_5950, fn_007b5950(u32, u32) -> i32),
        entry!(0x007b_6970, repair_menu_show_error_message(Ptr, u32)),
        entry!(0x007b_6a00, repair_menu_do_leave(Ptr, i32, u32)),
        entry!(
            0x007b_6a50,
            repair_menu_do_gamepad_up_event(Ptr, u32, u32) -> bool
        ),
        entry!(0x007b_6fb0, repair_menu_reset_menu()),
    ]
}
