//! The barter menu's unit (the Xbox PDB's barter menu source; the translation
//! is engine-fallout-interface's `bartermenu.rs`, which these functions replace at the same
//! addresses): the `ListBox<ItemChange *>` instance's methods the unit holds (its constructor and
//! destructor, `RemoveAll`, `Sort`, `Filter`, `IsEnabled`, `Highlight`, `RestoreListState`, the
//! callback walk, `GetHighlightTarget`, the deleting destructor and the last tile) and `BarterMenu`
//! itself (its life, `Create`, `DoClick`, `DoEnter`, `DoLeave`, the two first-pass filters,
//! `RemoveStolenItems`, `GetSortValue`, `SortFunc`, `GetTransactItem`, `InitFunc`, `DoGamepad`,
//! `DoWheelMove`, `ItemSelectCallback`, the transaction-list edits, `CompleteTransaction`,
//! `SetFilterModeTitle`, `FilterModeFunc`, the refresh request and `DoIdle`).
//!
//! **Native.** The exe's order of work. Calls to functions no family types stay calls by address
//! (the list's constructor, sort and destructor, the base construction and registration, the
//! frees, a node's and an item's deletes, the trait ids by name, the tile's getters and setters,
//! the roundings, the strings, the menu's and the interface manager's functions, the audio, the
//! settings, the inventory and the barter formulas). The family's own functions are called
//! through `typed_call!`; the three `overridable.tsv` rows of the unit (`007304b0`, `007308e0`,
//! `00730950`) are always called with `e.call` and keep their extender checks. What the exe calls
//! that is a plain read or store is done in place: a list node's item and next (`006815c0`,
//! `00726070`), the words at +0/+4/+8/+0xc of an object (`00559450`, `00726070`, `0044ddc0`,
//! `0084e3a0`), the player's process (`008d8520`) and a list's emptiness (`008256d0`); the
//! interface unit's, the item list box's and this family's other in-place lists cover them in the
//! differential tests.
//!
//! **Floats.** The menus run on the main thread ([`Threads::Main`]) at plain `f32` precision. The
//! steps the exe computes in x87 (a value times a multiplier, a discount's share of a hundred, the
//! transaction amount's sum, a page step's division) keep the exact helpers of `engine_core::x87`,
//! each result stored to a `float` where the exe stores one; `_ftol2` stays the C runtime family's
//! call.

use super::interface_cpp::in_place;
use super::menu_manager_p2::{first_node, fn_007242c0, fn_007242f0, set_flag, static_trait};
use crate::dispatch;
use crate::image;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::{
    x87_add, x87_div, x87_fistp64_chop, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32,
    x87_sub, X87Ext,
};

image! {
    /// `ListBox<ItemChange *>` (Xbox PDB), 0x30 bytes: the embedded `BSSimpleList` (`+4` the first
    /// node's item, `+8` the next node), the tile fields and the flags.
    pub struct ListBox / ListBoxImage: 0x30 {
        0x00 vtable: u32,
        0x04 firstItem: u32,
        0x08 secondNode: u32,
        /// `pContainerRect` (Xbox PDB): the tile the items are laid out in.
        0x0c pContainerRect: u32,
        /// `pHighlightedItem` (Xbox PDB).
        0x10 pHighlightedItem: u32,
        /// `pScrollBar` (Xbox PDB).
        0x14 pScrollBar: u32,
        /// `pTemplateName` (Xbox PDB): `const char *`.
        0x18 pTemplateName: u32,
        /// `usNextIndex` (Xbox PDB).
        0x1c usNextIndex: u16,
        0x1e padding_1e: u16,
        /// `fTotalListHeight` (Xbox PDB).
        0x20 fTotalListHeight: f32,
        /// `fSavedHighlightIndex` (Xbox PDB).
        0x24 fSavedHighlightIndex: f32,
        /// `fSavedScrollbarValue` (Xbox PDB).
        0x28 fSavedScrollbarValue: f32,
        /// `usFlags` (Xbox PDB).
        0x2c usFlags: u16,
        0x2e padding_2e: u16,
    }

    /// `BarterMenu` (Xbox PDB), 0x120 bytes; the PC code uses the same field offsets (the
    /// constructor `0072ceb0` writes them).
    pub struct BarterMenu / BarterMenuImage: 0x120 {
        0x00 vtable: u32,
        /// The menu's tile (`Menu`'s).
        0x04 menuTile: u32,
        0x08 padding_08: [u32; 8],
        /// `pTiles` (Xbox PDB): the 0x16 tiles.
        0x28 pTiles: [u32; 0x16],
        /// `pVendorRef` (Xbox PDB): `TESObjectREFR *`.
        0x80 pVendorRef: u32,
        /// `fTransactionAmount` (Xbox PDB).
        0x84 fTransactionAmount: f32,
        /// `iDiscount` (Xbox PDB).
        0x88 iDiscount: i32,
        /// `iPlayerCaps` (Xbox PDB).
        0x8c iPlayerCaps: i32,
        /// `iVendorCaps` (Xbox PDB).
        0x90 iVendorCaps: i32,
        /// `fBuyMult` (Xbox PDB).
        0x94 fBuyMult: f32,
        /// `fSellMult` (Xbox PDB).
        0x98 fSellMult: f32,
        /// `ePlayerFilterMode` (Xbox PDB): 0 to 5.
        0x9c ePlayerFilterMode: i32,
        /// `eVendorFilterMode` (Xbox PDB): 0 to 5.
        0xa0 eVendorFilterMode: i32,
        /// `eFilterSound` (Xbox PDB): a `MENU_SOUNDS` value.
        0xa4 eFilterSound: i32,
        /// `lbPlayerItems` (Xbox PDB).
        0xa8 lbPlayerItems: ListBox = [u8; 0x30],
        /// `lbVendorItems` (Xbox PDB).
        0xd8 lbVendorItems: ListBox = [u8; 0x30],
        /// `plbCurrListbox` (Xbox PDB): the player's (+0xa8) or the vendor's (+0xd8) list.
        0x108 plbCurrListbox: u32,
        /// `ItemsToBuy` (Xbox PDB): a `BSSimpleList<ItemChange *>`.
        0x10c itemsToBuy: u32,
        0x110 padding_110: u32,
        /// `ItemsToSell` (Xbox PDB).
        0x114 itemsToSell: u32,
        0x118 padding_118: u32,
        /// `bItemsTraded` (Xbox PDB).
        0x11c bItemsTraded: u8,
        0x11d padding_11d: [u8; 3],
    }
}

/// `00ec7d40` (`cdecl`, one word): the absolute value of an `int`.
const ABS_VALUE: u32 = 0x00ec_7d40;
/// `__strupr_s` (`00ecbc5b`, `cdecl`, two words).
const STRUPR_S: u32 = 0x00ec_bc5b;

/// The `ListBox<ItemChange_P>` vtable (`01070890`).
const ITEM_CHANGE_LIST_BOX_VTABLE: u32 = 0x0107_0890;
/// The `ListBox<ItemChange_P>` destructor (`007308e0`), called by its address: the crash and
/// leak fixes' repair target part replaces it.
const ITEM_CHANGE_LIST_BOX_DESTRUCTOR: u32 = 0x0073_08e0;
/// `ListBoxBase` construction (`007240c0`) and the embedded list's constructor
/// (`0096a2d0`) and destructor (`0046ffb0`).
const LIST_BOX_BASE_CONSTRUCT: u32 = 0x0072_40c0;
const LIST_DESTRUCT: u32 = 0x0046_ffb0;
/// `00721130` / `007211c0` (`cdecl`): the list box handed to the menu manager's list
/// and taken out of it.
const LIST_BOX_REGISTER: u32 = 0x0072_1130;
const LIST_BOX_UNREGISTER: u32 = 0x0072_11c0;
/// `MemoryManager` free (`00401030`, `cdecl`).
const FREE: u32 = 0x0040_1030;
/// The list node helpers: `006815c0` (the node's item slot) and `00726070` (the next node)
/// are done in place; `004702f0` (deletes the node, `RET 4`) stays a call.
const NODE_DELETE: u32 = 0x0047_02f0;
/// `004459e0` (`thiscall`, `RET 4`): the item data's deleting call, given 1.
const ITEM_DATA_DELETE: u32 = 0x0044_59e0;
/// The byte that keeps item tiles alive when set (`011d8909`).
const KEEP_ITEM_TILES: u32 = 0x011d_8909;
/// Tile functions (the tile unit): `Tile::AddUserTrait` (`cdecl`), `Tile::TextToTrait`
/// (`cdecl`), the float setter `00a012d0` (`RET 0xc`), `00a01290` (`RET 8`), the float
/// getter `00a011b0` (`RET 4`, `ST0`), `00a01230` (`RET 4`, a `bool`).
const ADD_USER_TRAIT: u32 = 0x00a0_0940;
const TEXT_TO_TRAIT: u32 = 0x00a0_1860;
const TILE_SET_FLOAT: u32 = 0x00a0_12d0;
const TILE_POKE: u32 = 0x00a0_1290;
const TILE_GET_FLOAT: u32 = 0x00a0_11b0;
const TILE_IS_TRUE: u32 = 0x00a0_1230;
/// `00700320` (`thiscall`, `RET 8`): sets an integer trait of a tile.
const TILE_SET_INT: u32 = 0x0070_0320;
/// `00715c60` (`thiscall`, `RET 8`): sets an integer value of a tile (the interface manager's).
const TILE_SET_INTEGER_VALUE: u32 = 0x0071_5c60;
/// `Tile::GetMenuTile`-like `00a03d40` and `Tile::GetMenu` `00a03c90` (`thiscall`).
const TILE_GET_MENU_TILE: u32 = 0x00a0_3d40;
const TILE_GET_MENU: u32 = 0x00a0_3c90;
/// `_ftol2_sse` (`00ec62c0`): the `ST0` value truncated (passed as an `f64`).
const FTOL2: u32 = 0x00ec_62c0;
/// `00715860` (`thiscall`, `RET 0xc`): the current focus target; `004b71d0` (no
/// arguments, a `bool`).
const SET_CURRENT_FOCUS_TARGET: u32 = 0x0071_5860;
const GAMEPAD_CONNECTED: u32 = 0x004b_71d0;
/// The embedded list's sort (`0083fd60`, `thiscall`, `RET 4`).
const LIST_SORT: u32 = 0x0083_fd60;
/// `ListBox<StartMenu::Option_P>::InitTilePosition` (`007269d0`, `thiscall`, `RET 4`; the
/// template code the instances share).
const INIT_TILE_POSITION: u32 = 0x0072_69d0;
/// This instance's methods in the list box unit: `Synchronize` (`0071a670`),
/// `UpdateHighlightBoxPos` (`0071a740`), `SetTotalListHeight` (`0071ad30`),
/// `NumUnfiltered` (`0071ae60`).
const ITEM_CHANGE_SYNCHRONIZE: u32 = 0x0071_a670;
const ITEM_CHANGE_UPDATE_HIGHLIGHT_BOX_POS: u32 = 0x0071_a740;
const ITEM_CHANGE_SET_TOTAL_LIST_HEIGHT: u32 = 0x0071_ad30;
const ITEM_CHANGE_NUM_UNFILTERED: u32 = 0x0071_ae60;

/// `"_num_filtered"`, `"_current_value"`, `"_SetInCode"`, `"_enabled"`.
const NUM_FILTERED_TEXT: u32 = 0x0106_f8d0;
const CURRENT_VALUE_TEXT: u32 = 0x0107_02d8;
const SET_IN_CODE_TEXT: u32 = 0x0107_0250;
const ENABLED_TEXT: u32 = 0x0107_0244;
/// `1.0` (`double`).
const ONE_DOUBLE: u32 = 0x0101_2070;

/// A trait id kept in a function-local static: the guard word (bit `bit` says it has been
/// looked up) and the id.
#[derive(Clone, Copy)]
struct StaticTrait {
    guard: u32,
    bit: u32,
    cache: u32,
    name: u32,
}

/// `Filter`'s `"_num_filtered"` id.
const FILTER_TRAIT: StaticTrait = StaticTrait {
    guard: 0x011d_9038,
    bit: 1,
    cache: 0x011d_9034,
    name: NUM_FILTERED_TEXT,
};
/// `IsEnabled`'s `"_enabled"` id.
const ENABLED_TRAIT: StaticTrait = StaticTrait {
    guard: 0x011d_9040,
    bit: 1,
    cache: 0x011d_903c,
    name: ENABLED_TEXT,
};

/// The item word of a list node (`006815c0`: the node itself, read as the item).
#[inline(always)]
fn node_item(e: &Engine, node: u32) -> u32 {
    e.mem.u32(node)
}

/// The next node (`00726070`: the word at +4).
#[inline(always)]
fn next_node(e: &Engine, node: u32) -> u32 {
    e.mem.u32(node.wrapping_add(4))
}

/// The word at +0 (`00559450`), with the null check JIP LN NVSE's game patches add.
#[inline(always)]
fn word_at_0(e: &Engine, at: u32) -> u32 {
    if at == 0 {
        if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
            0
        } else {
            e.mem.u32(0)
        }
    } else {
        e.mem.u32(at)
    }
}

/// The object of an item (`0044ddc0`: the word at +8).
#[inline(always)]
fn item_object(e: &Engine, item: u32) -> u32 {
    e.mem.u32(item.wrapping_add(8))
}

/// The count of an item (`00726070`: the word at +4).
#[inline(always)]
fn item_count(e: &Engine, item: u32) -> u32 {
    e.mem.u32(item.wrapping_add(4))
}

/// The player's process (`008d8520`: the word at +0x68).
#[inline(always)]
fn actor_process(e: &Engine, actor: u32) -> u32 {
    e.mem.u32(actor.wrapping_add(0x68))
}

/// Whether a list is empty (`008256d0`: the words at +4 and +0 are both zero, in that order).
#[inline(always)]
fn list_empty(e: &Engine, at: u32) -> bool {
    e.mem.u32(at.wrapping_add(4)) == 0 && e.mem.u32(at) == 0
}

/// The first node of the embedded list (`this + 4`; the code guards a null `this`).
#[inline(always)]
fn first_node_of(this: Ptr<ListBox>) -> u32 {
    first_node(this.addr())
}

/// Looks the static trait id up the first time (the guard bit is set before
/// `Tile::AddUserTrait(name, -1)` runs, as the code does); returns the id read back.
fn trait_id(e: &mut Engine, which: StaticTrait) -> u32 {
    super::bits(static_trait(
        e,
        which.guard,
        which.bit,
        which.cache,
        which.name,
    ))
}

/// An item tile's index trait (`0xfac`) as the code reads it: the float getter, then
/// `_ftol2`.
fn tile_index(e: &mut Engine, tile: u32) -> i32 {
    let value = e.call(TILE_GET_FLOAT, &args![tile, 0xfacu32]).f64();
    e.call(FTOL2, &args![value]).i32()
}

/// `00a01350(tile, trait, text, 1)`: sets a string trait.
fn set_string(e: &mut Engine, tile: u32, which: u32, text: u32) {
    e.call(TILE_SET_STRING, &args![tile, which, text, 1u32]);
}

/// `Tile::GetString` (`00a011f0`, `RET 4`).
const TILE_GET_STRING: u32 = 0x00a0_11f0;
/// `00a01350` (`RET 0xc`): the string trait setter.
const TILE_SET_STRING: u32 = 0x00a0_1350;

/// A form's type (`00401170`: its byte at +4).
#[inline(always)]
fn form_type(e: &Engine, form: u32) -> u32 {
    u32::from(e.mem.u8(form.wrapping_add(4)))
}

/// `004a8f20`: the smaller of two signed words (the second when they are equal).
#[inline(always)]
fn smaller(first: u32, second: u32) -> i32 {
    let (a, b) = (
        i32::from_ne_bytes(first.to_ne_bytes()),
        i32::from_ne_bytes(second.to_ne_bytes()),
    );
    if a >= b {
        b
    } else {
        a
    }
}

/// `00647b70`: the larger of two signed integers (the second when they are equal).
#[inline(always)]
fn larger(first: i32, second: i32) -> i32 {
    if first > second {
        first
    } else {
        second
    }
}

/// `0040ebd0`: the smaller of two floats as the exe's `FCOMPP` picks it: `b` unless it is
/// above `a` (so `b` for a NaN).
#[inline(always)]
fn smaller_float(a: f32, b: f32) -> f32 {
    if b > a {
        a
    } else {
        b
    }
}

/// `005ae380`: the non-null items of a `BSSimpleList`, walked through its nodes.
#[inline(always)]
fn list_count(e: &Engine, at: u32) -> u32 {
    let mut count = 0u32;
    let mut node = at;
    while node != 0 {
        if e.mem.u32(node) != 0 {
            count = count.wrapping_add(1);
        }
        node = e.mem.u32(node.wrapping_add(4));
    }
    count
}

/// A setting object's value address (`0043d4d0`): its +4, or the zeroed scratch word.
#[inline(always)]
fn setting_value_address(e: &mut Engine, at: u32) -> u32 {
    const SCRATCH_SETTING: u32 = 0x0120_2800;
    if at == 0 {
        e.mem.set_u32(SCRATCH_SETTING, 0);
        SCRATCH_SETTING
    } else {
        at.wrapping_add(4)
    }
}

// Typed from 00730810
/// `ListBox<ItemChange_P>::ListBox<ItemChange_P>` (engine map): the `ListBoxBase` base
/// (`007240c0`), the embedded list (+4, `0096a2d0`), the vtable `01070890`, the fields
/// cleared, `007a1950(this, 0, 1)` and the list box handed to `00721130`. Returns `this`.
pub fn list_box_item_change_list_box(e: &mut Engine, this: Ptr<ListBox>) -> Ptr<ListBox> {
    e.call(LIST_BOX_BASE_CONSTRUCT, &args![this]);
    super::menu_manager::empty_list(e, this.addr() + 4);
    e.mem.set_u32(this.addr(), ITEM_CHANGE_LIST_BOX_VTABLE);
    e.set(this, ListBox::pScrollBar, 0);
    e.set(this, ListBox::pHighlightedItem, 0);
    e.set(this, ListBox::pContainerRect, 0);
    e.set(this, ListBox::pTemplateName, 0);
    e.set(this, ListBox::usFlags, 0);
    e.set(this, ListBox::usNextIndex, 0);
    e.set(this, ListBox::fSavedScrollbarValue, 0.0);
    e.set(this, ListBox::fSavedHighlightIndex, 0.0);
    e.set(this, ListBox::fTotalListHeight, 0.0);
    set_flag(e, this.addr(), 0, true);
    e.call(LIST_BOX_REGISTER, &args![this]);
    this
}

// Typed from 007308e0
/// The `ListBox<ItemChange_P>` destructor (unnamed in the engine map): the vtable,
/// `RemoveAll`, the list box handed to `007211c0`, then the embedded list destroyed
/// (`0046ffb0`). `RemoveAll` is an `overridable.tsv` row: by address.
pub fn fn_007308e0(e: &mut Engine, this: Ptr<ListBox>) {
    e.mem.set_u32(this.addr(), ITEM_CHANGE_LIST_BOX_VTABLE);
    e.call(0x0073_0950, &args![this]);
    e.call(LIST_BOX_UNREGISTER, &args![this]);
    e.call(LIST_DESTRUCT, &args![this.addr() + 4]);
}

/// Deletes the `ListBoxItem` (`pTile` +0, `data` +4) that `item` reads each time: the
/// tile through its deleting destructor (vtable slot 0, flag 1) unless `KEEP_ITEM_TILES`
/// is set, the data (`004459e0` with 1) when flag bit 1 is set, then the item freed.
fn delete_item(
    e: &mut Engine,
    this: Ptr<ListBox>,
    _in_loop: bool,
    item: impl Fn(&mut Engine) -> u32,
) {
    if e.global::<u8>(KEEP_ITEM_TILES) == 0 {
        let entry = item(e);
        let tile = e.mem.u32(entry);
        if tile != 0 {
            e.vcall(tile, 0, &args![1u32]);
        }
    }
    let has_flag = typed_call!(super::FAMILY, 0x0072_42c0, fn_007242c0(e, this.cast(), 1));
    if has_flag {
        let entry = item(e);
        let data = e.mem.u32(entry + 4);
        if data != 0 {
            e.call(ITEM_DATA_DELETE, &args![data, 1u32]);
        }
    }
    let entry = item(e);
    e.call(FREE, &args![entry]);
}

// Typed from 00730950
/// `ListBox<ItemChange_P>::RemoveAll` (engine map): while the second node (+8) and its item
/// are non-null, deletes the item, clears the node's next pointer (`006ecd40` with 0),
/// deletes the node (`004702f0` with 1) and makes the following node the second; then
/// deletes the first item (+4). Clears the first item, `usNextIndex` and
/// `fTotalListHeight`, sets the container's `"_num_filtered"` to `0.0`, then
/// `SetTotalListHeight` (`0071ad30`), clears `pHighlightedItem` and
/// `UpdateHighlightBoxPos` (`0071a740`).
pub fn list_box_item_change_remove_all(e: &mut Engine, this: Ptr<ListBox>) {
    let base = this.addr();
    loop {
        let second = e.mem.u32(base + 8);
        if second == 0 || node_item(e, second) == 0 {
            break;
        }
        let second = e.mem.u32(base + 8);
        let next = next_node(e, second);
        delete_item(e, this, true, |e| {
            let node = e.mem.u32(base + 8);
            node_item(e, node)
        });
        let second = e.mem.u32(base + 8);
        e.mem.set_u32(second.wrapping_add(4), 0);
        let second = e.mem.u32(base + 8);
        if second != 0 {
            e.call(NODE_DELETE, &args![second, 1u32]);
        }
        e.mem.set_u32(base + 8, next);
    }
    if e.mem.u32(base + 4) != 0 {
        delete_item(e, this, false, |e| e.mem.u32(base + 4));
    }
    e.mem.set_u32(base + 4, 0);
    e.set(this, ListBox::usNextIndex, 0);
    e.set(this, ListBox::fTotalListHeight, 0.0);
    if e.get(this, ListBox::pContainerRect) != 0 {
        let num_filtered = e.call(TEXT_TO_TRAIT, &args![NUM_FILTERED_TEXT]).u32();
        let container = e.get(this, ListBox::pContainerRect);
        e.call(
            TILE_SET_FLOAT,
            &args![container, num_filtered, 0.0f32.to_bits(), 1u32],
        );
    }
    e.call(ITEM_CHANGE_SET_TOTAL_LIST_HEIGHT, &args![this]);
    e.set(this, ListBox::pHighlightedItem, 0);
    e.call(ITEM_CHANGE_UPDATE_HIGHLIGHT_BOX_POS, &args![this]);
}

// Typed from 00730b80
/// `ListBox<ItemChange_P>::Sort` (engine map): sorts the embedded list (`0083fd60` on +4
/// with `compare`), then `Synchronize` (`0071a670`).
pub fn list_box_item_change_sort(e: &mut Engine, this: Ptr<ListBox>, compare: u32) {
    e.call(LIST_SORT, &args![this.addr() + 4, compare]);
    e.call(ITEM_CHANGE_SYNCHRONIZE, &args![this]);
}

// Typed from 00730bb0
/// `ListBox<ItemChange_P>::Filter` (engine map; `thiscall`, `RET 4`): runs `filter`
/// (`cdecl`, the item's data, a `bool`) over every item. An item for which it returns
/// true is marked filtered out (its byte at +8 is 1, its index trait `0xfac` becomes -1,
/// the count of filtered items grows); the others are numbered again from 0 and
/// positioned (`InitTilePosition`). A filtered-out highlighted item is dropped and its old
/// index remembered; the item that takes that index is highlighted, else the list's tile at
/// that index (vtable +0x14 with 0), else `007315b0`. The container's `"_num_filtered"`
/// (a function-local static id) gets the count (`00715c60`), then `SetTotalListHeight` and
/// `UpdateHighlightBoxPos`. A null `filter` filters nothing out.
pub fn list_box_item_change_filter(e: &mut Engine, this: Ptr<ListBox>, filter: u32) {
    let mut filtered_count = 0i32;
    let mut remembered = -1i32;
    trait_id(e, FILTER_TRAIT);
    e.set(this, ListBox::usNextIndex, 0);
    e.set(this, ListBox::fTotalListHeight, 0.0);
    let mut node = first_node_of(this);
    while node != 0 && node_item(e, node) != 0 {
        let filtered = filter != 0 && {
            let item = node_item(e, node);
            let data = e.mem.u32(item + 4);
            e.call(filter, &args![data]).bool()
        };
        let item = node_item(e, node);
        e.mem.set_u8(item + 8, u8::from(filtered));
        let item = node_item(e, node);
        if e.mem.u8(item + 8) == 0 {
            if remembered >= 0 && i32::from(e.get(this, ListBox::usNextIndex)) == remembered {
                let item = node_item(e, node);
                let tile = e.mem.u32(item);
                e.set(this, ListBox::pHighlightedItem, tile);
            }
            let index = e.get(this, ListBox::usNextIndex);
            e.set(this, ListBox::usNextIndex, index.wrapping_add(1));
            let item = node_item(e, node);
            let tile = e.mem.u32(item);
            typed_call!(
                dispatch::FAMILY,
                0x0070_0320,
                dispatch::tile::set_int(e, Ptr::new(tile), 0xfac, i32::from(index))
            );
            let item = node_item(e, node);
            let tile = e.mem.u32(item);
            e.call(INIT_TILE_POSITION, &args![this, tile]);
        } else {
            let item = node_item(e, node);
            let tile = e.mem.u32(item);
            if tile == e.get(this, ListBox::pHighlightedItem) {
                let item = node_item(e, node);
                let tile = e.mem.u32(item);
                remembered = tile_index(e, tile);
                e.set(this, ListBox::pHighlightedItem, 0);
            }
            let item = node_item(e, node);
            let tile = e.mem.u32(item);
            typed_call!(
                dispatch::FAMILY,
                0x0070_0320,
                dispatch::tile::set_int(e, Ptr::new(tile), 0xfac, -1)
            );
            filtered_count += 1;
        }
        node = next_node(e, node);
    }
    let num_filtered = e.mem.u32(FILTER_TRAIT.cache);
    let container = e.get(this, ListBox::pContainerRect);
    e.call(
        TILE_SET_INTEGER_VALUE,
        &args![container, num_filtered, filtered_count],
    );
    e.call(ITEM_CHANGE_SET_TOTAL_LIST_HEIGHT, &args![this]);
    if e.get(this, ListBox::pHighlightedItem) == 0 && remembered >= 0 {
        let tile = e.vcall(this.addr(), 0x14, &args![remembered, 0u32]).u32();
        e.set(this, ListBox::pHighlightedItem, tile);
    }
    if e.get(this, ListBox::pHighlightedItem) == 0 && remembered >= 0 {
        let tile = typed_call!(super::FAMILY, 0x0073_15b0, fn_007315b0(e, this));
        e.set(this, ListBox::pHighlightedItem, tile);
    }
    e.call(ITEM_CHANGE_UPDATE_HIGHLIGHT_BOX_POS, &args![this]);
}

// Typed from 00730e20
/// `ListBox<ItemChange_P>::IsEnabled` (engine map): the container exists and its
/// `"_enabled"` trait (a function-local static id) is true.
pub fn list_box_item_change_is_enabled(e: &mut Engine, this: Ptr<ListBox>) -> bool {
    trait_id(e, ENABLED_TRAIT);
    if e.get(this, ListBox::pContainerRect) == 0 {
        return false;
    }
    let enabled = e.mem.u32(ENABLED_TRAIT.cache);
    let container = e.get(this, ListBox::pContainerRect);
    e.call(TILE_IS_TRUE, &args![container, enabled]).bool()
}

// Typed from 00730ed0
/// `ListBox<ItemChange_P>::Highlight` (engine map): when the list is enabled and `tile` is
/// null, or is one of its items (`007242f0`) and `"_enabled"`, makes it
/// `pHighlightedItem`, moves the highlight box (`0071a740`) and returns true; otherwise
/// false.
pub fn list_box_item_change_highlight(e: &mut Engine, this: Ptr<ListBox>, tile: u32) -> bool {
    if !typed_call!(
        super::FAMILY,
        0x0073_0e20,
        list_box_item_change_is_enabled(e, this)
    ) {
        return false;
    }
    if tile != 0 {
        if !typed_call!(
            super::FAMILY,
            0x0072_42f0,
            fn_007242f0(e, this.cast(), tile)
        ) {
            return false;
        }
        let enabled = e
            .call(ADD_USER_TRAIT, &args![ENABLED_TEXT, 0xffff_ffffu32])
            .u32();
        if !e.call(TILE_IS_TRUE, &args![tile, enabled]).bool() {
            return false;
        }
    }
    e.set(this, ListBox::pHighlightedItem, tile);
    e.call(ITEM_CHANGE_UPDATE_HIGHLIGHT_BOX_POS, &args![this]);
    true
}

// Typed from 00731360
/// `ListBox<ItemChange_P>::RestoreListState` (engine map): with a container and a scroll
/// bar, gives the scroll bar `"_current_value"` (the saved scroll bar value, word 0) and
/// pokes `"_SetInCode"` with `1.0`; takes the tile at index `_ftol(0040ebd0(
/// fSavedHighlightIndex, NumUnfiltered - 1.0))` (vtable +0x14 with 0; `NumUnfiltered` is
/// `0071ae60`), makes it the interface's focus target (`00715860` with trait `0xfc3` and
/// `focus`) and highlights it (vtable +0). Unless `004b71d0` says so, also scrolls the
/// container's menu to it (the menu's vtable +0x14 with the tile's index trait `0xfaa`
/// and the tile, when there is a tile) and highlights nothing.
pub fn list_box_item_change_restore_list_state(e: &mut Engine, this: Ptr<ListBox>, focus: u8) {
    if e.get(this, ListBox::pContainerRect) == 0 || e.get(this, ListBox::pScrollBar) == 0 {
        return;
    }
    let saved_value = e.get(this, ListBox::fSavedScrollbarValue);
    let current_value = e.call(TEXT_TO_TRAIT, &args![CURRENT_VALUE_TEXT]).u32();
    let scroll_bar = e.get(this, ListBox::pScrollBar);
    e.call(
        TILE_SET_FLOAT,
        &args![
            scroll_bar,
            current_value,
            x87_quiet_bits(saved_value.to_bits()),
            0u32
        ],
    );
    let set_in_code = e.call(TEXT_TO_TRAIT, &args![SET_IN_CODE_TEXT]).u32();
    let scroll_bar = e.get(this, ListBox::pScrollBar);
    e.call(TILE_POKE, &args![scroll_bar, set_in_code, 1.0f32.to_bits()]);
    let count = e.call(ITEM_CHANGE_NUM_UNFILTERED, &args![this]).u32();
    let one: f64 = e.global(ONE_DOUBLE);
    let last = x87_store32(x87_sub(f64::from(count), one));
    let saved_index = e.get(this, ListBox::fSavedHighlightIndex);
    let pair = smaller_float(
        f32::from_bits(x87_quiet_bits(saved_index.to_bits())),
        f32::from_bits(x87_quiet_bits(last)),
    );
    let index = super::low_dword_signed(x87_fistp64_chop(X87Ext::from(f64::from(pair))));
    let index = super::bits(index);
    let tile = e.vcall(this.addr(), 0x14, &args![index, 0u32]).u32();
    let owner = in_place::manager(e);
    e.call(
        SET_CURRENT_FOCUS_TARGET,
        &args![owner, tile, 0xfc3u32, u32::from(focus)],
    );
    e.vcall(this.addr(), 0, &args![tile]);
    if e.call(GAMEPAD_CONNECTED, &args![]).bool() {
        return;
    }
    if tile != 0 {
        let container = e.get(this, ListBox::pContainerRect);
        let menu_tile = e.call(TILE_GET_MENU_TILE, &args![container]).u32();
        let menu = e.call(TILE_GET_MENU, &args![menu_tile]).u32();
        let value = e.call(TILE_GET_FLOAT, &args![tile, 0xfaau32]).f64();
        let item_index = e.call(FTOL2, &args![value]).u32();
        e.vcall(menu, 0x14, &args![item_index, tile]);
    }
    e.vcall(this.addr(), 0, &args![0u32]);
}

// Typed from 007314c0
/// Unnamed (`thiscall`, `RET 0xc`: a callback and two indices). Walks the items in order
/// while the node and its item are non-null: stops at the first whose index trait (`0xfac`,
/// read as a float and truncated by `_ftol2`) is at least `end`; for those whose index is at
/// least `start`, calls `callback(tile, data)` (`cdecl`). Signed comparisons.
pub fn fn_007314c0(e: &mut Engine, this: Ptr<ListBox>, callback: u32, start: i32, end: i32) {
    let mut node = first_node_of(this);
    while node != 0 && node_item(e, node) != 0 {
        let item = node_item(e, node);
        let tile = e.mem.u32(item);
        if tile_index(e, tile) >= end {
            return;
        }
        let item = node_item(e, node);
        let tile = e.mem.u32(item);
        if tile_index(e, tile) >= start {
            let item = node_item(e, node);
            let data = e.mem.u32(item + 4);
            let item = node_item(e, node);
            let tile = e.mem.u32(item);
            e.call(callback, &args![tile, data]);
        }
        node = next_node(e, node);
    }
}

// ---- The BarterMenu ----

/// `BarterMenu::pMe` (Xbox PDB static): the menu singleton.
const BARTER_MENU: u32 = 0x011d_8fa4;
/// `BarterMenu::pCurrItem` (Xbox PDB static): the clicked item.
const BARTER_CURRENT_ITEM: u32 = 0x011d_8fa8;
/// The trait ids the constructor looks up, kept in statics: `"_Title"` (`011d8fac`),
/// `"_Value"` (`011d8fb0`), `"_IsBarterSelected"` (`011d8fb4`),
/// `"_IsContainerListSelected"` (`011d8fb8`), `"_ArrowDirection"` (`011d8fbc`).
const TITLE_TRAIT: u32 = 0x011d_8fac;
const VALUE_TRAIT: u32 = 0x011d_8fb0;
const IS_BARTER_SELECTED_TRAIT: u32 = 0x011d_8fb4;
const IS_CONTAINER_LIST_SELECTED_TRAIT: u32 = 0x011d_8fb8;
const ARROW_DIRECTION_TRAIT: u32 = 0x011d_8fbc;
/// A byte static `DoClick` clears and `DoEnter` sets on the item tiles (its name is not
/// confirmed).
const ITEM_ENTERED: u32 = 0x0119_fdb0;
/// The player (`PlayerCharacter *` global) and the data handler (`TESDataHandler *`).
const PLAYER: u32 = 0x011d_ea3c;
const DATA_HANDLER: u32 = 0x011c_3f2c;

/// `BarterMenu`'s vtable (`010706ec`) and its class number.
const BARTER_MENU_VTABLE: u32 = 0x0107_06ec;
const BARTER_MENU_CLASS: u32 = 0x41d;

/// The `Menu` destructor body (`00a1c520`).
const MENU_DESTRUCT: u32 = 0x00a1_c520;
/// `BSSimpleList` clearing (`00470470`, `thiscall`).
const LIST_CLEAR: u32 = 0x0047_0470;
/// `TESDataHandler::ClearBarterContainer` (`0046faf0`) and its set counterpart
/// (`0046f310`, `RET 4`: the vendor).
const CLEAR_BARTER_CONTAINER: u32 = 0x0046_faf0;
const SET_BARTER_CONTAINER: u32 = 0x0046_f310;
/// `Tile::ReadFile` (`00a01b00`, `RET 4`), `Tile::GetMenuByClass` (`00a09030`, cdecl),
/// `Tile::GetChildByName` (`00a03da0`, `RET 4`), the string trait setter (`00a01350`,
/// `RET 0xc`), `Tile::GetString` (`00a011f0`, `RET 4`) and `Tile::GetMaximumDepth`
/// (`00a01530`, no arguments, `ST0`).
const TILE_READ_FILE: u32 = 0x00a0_1b00;
const TILE_GET_CHILD_BY_NAME: u32 = 0x00a0_3da0;
const TILE_GET_MAXIMUM_DEPTH: u32 = 0x00a0_1530;
/// `Menu::SetMenuTile` (`00a1dc70`, `RET 8`), `Menu::PrepForVisibility` (`00a1dc20`,
/// `RET 4`), `Menu::StartFadeOut` (`00a1d910`).
const MENU_SET_MENU_TILE: u32 = 0x00a1_dc70;
const MENU_PREP_FOR_VISIBILITY: u32 = 0x00a1_dc20;
const MENU_START_FADE_OUT: u32 = 0x00a1_d910;
/// `00796f90` (`thiscall`, a `bool`): whether the menu's tiles are all present
/// (the engine map's name; the body is not confirmed here).
const TILES_PRESENT: u32 = 0x0079_6f90;
/// The print function a missing vendor or menu is reported with (`005b5e40`, cdecl).
const PRINT_MESSAGE: u32 = 0x005b_5e40;
/// `DialogMenu::ServiceStart` (`00763ff0`) and `ServiceEnd` (`007640a0`, cdecl).
const DIALOG_SERVICE_START: u32 = 0x0076_3ff0;
const DIALOG_SERVICE_END: u32 = 0x0076_40a0;
/// The tutorial message shower (`00718630`, `this` = interface + 0x4d4, `RET 0xc`).
const SHOW_TUTORIAL: u32 = 0x0071_8630;
/// `ListBox<unsigned int>::Initialize` (`0075a0d0`, `RET 8`).
const LIST_BOX_INITIALIZE: u32 = 0x0075_a0d0;
/// A setting's string (`00403df0`) and value address (`0043d4d0`), `thiscall` on the
/// setting.
/// `00647b70` and `004a8f20` (cdecl, two words each): the discount is passed through the
/// first with -100 and the second with 100.
/// `ActorValueOwner::GetClampedActorValue` (`0066ef20`, `RET 4`) and
/// `GamePlayFormulas::GetBarterMultipliers` (`00649050`, cdecl, three words).
const GET_CLAMPED_ACTOR_VALUE: u32 = 0x0066_ef20;
const GET_BARTER_MULTIPLIERS: u32 = 0x0064_9050;
/// `InterfaceManager::PlayMenuSound` (`00717280`, cdecl) and `Interface::PlayMenuSound`
/// (`00706f30`, cdecl).
const MANAGER_PLAY_MENU_SOUND: u32 = 0x0071_7280;
const PLAY_MENU_SOUND: u32 = 0x0070_6f30;
/// `PlayerCharacter::UpdatePlayer3d` (`00950030`).
const UPDATE_PLAYER_3D: u32 = 0x0095_0030;
/// `TESTopic::GetTopic` (`0061a2d0`, cdecl, two words).
const GET_TOPIC: u32 = 0x0061_a2d0;
/// `Interface::GetMessageMenuResult` (`00703fa0`, no arguments).
const GET_MESSAGE_MENU_RESULT: u32 = 0x0070_3fa0;
/// `Interface::IsConsoleVisible` (`00703d50`), the console print (`00703c00`, cdecl,
/// variadic) and the message box (`00703e80`, cdecl, variadic).
const IS_CONSOLE_VISIBLE: u32 = 0x0070_3d50;
const CONSOLE_PRINT: u32 = 0x0070_3c00;
const SHOW_MESSAGE_BOX: u32 = 0x0070_3e80;
/// `ExtraDataList::GetOriginalReference` (`00418630`) and the form id getter
/// `0084e3a0` (`thiscall`).
const GET_ORIGINAL_REFERENCE: u32 = 0x0041_8630;
/// `0x00406d90` (cdecl, one `float`): the `float` as an integer.
const FLOAT_TO_INT: u32 = 0x0040_6d90;
/// `ListBox::SaveListState` (`007312e0`, the map's name from the map menu unit) and
/// `QuantityMenu::Create` (`007aba00`, cdecl, three words).
const LIST_SAVE_STATE: u32 = 0x0073_12e0;
const QUANTITY_MENU_CREATE: u32 = 0x007a_ba00;
/// The list count (`005ae380`, `thiscall`; the map's folded name is `VATS::GetCount`).
/// `Actor::GetGoldAmount` (`00891d70`), the data handler's barter container
/// (`00740960`), `InventoryChanges::GetGoldAmount` (`004cb320`).
const ACTOR_GET_GOLD_AMOUNT: u32 = 0x0089_1d70;
const BARTER_CONTAINER: u32 = 0x0074_0960;
const INVENTORY_GET_GOLD_AMOUNT: u32 = 0x004c_b320;
/// `_snprintf`-like formatter (`00406d00`, cdecl, variadic) and copier (`00406d30`,
/// cdecl, three words).
const FORMAT_TEXT: u32 = 0x0040_6d00;
const COPY_TEXT: u32 = 0x0040_6d30;
/// `InventoryChanges::GetInventoryChanges` (`004bf220`, cdecl),
/// `InventoryChanges::GetItemGroup` (`004d4b00`, `RET 8`).
const GET_INVENTORY_CHANGES: u32 = 0x004b_f220;
const GET_ITEM_GROUP: u32 = 0x004d_4b00;
/// `ListBox<ItemChange *>`'s `RemoveItemGroup` (`0071a200`), `AddItem` (`0071a320`),
/// the inventory fill (`00719ef0`, `RET 0x18`) and the item count (`00726c40`).
const LIST_REMOVE_ITEM_GROUP: u32 = 0x0071_a200;
const LIST_ADD_ITEM: u32 = 0x0071_a320;
const LIST_FILL: u32 = 0x0071_9ef0;
const LIST_ITEM_COUNT: u32 = 0x0072_6c40;
/// `ItemChange::GetFullName` (`004be2d0`), the item's object (`0044ddc0`),
/// `ItemChange::ItemChange` (`004bc550`, `RET 8`), `ItemChange::GetItemValue`
/// (`004bd400`, `ST0`).
const ITEM_FULL_NAME: u32 = 0x004b_e2d0;
const ITEM_CHANGE_CONSTRUCT: u32 = 0x004b_c550;
const ITEM_GET_VALUE: u32 = 0x004b_d400;
/// `00401000` (`operator new`, cdecl).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `005ae3d0` (`thiscall`, `RET 4`): adds the word at the given address to a list.
const LOCAL_LIST_ADD: u32 = 0x005a_e3d0;
/// `007d6e90` (`thiscall`): the list's highlighted tile.
const LIST_HIGHLIGHTED: u32 = 0x007d_6e90;
/// `007a1910` (`thiscall`): the list's selected item.
const LIST_SELECTED: u32 = 0x007a_1910;
/// `Interface::PopulateItemStatsDisplay` (`00707e30`, cdecl, two words) and `00707e10`
/// (`thiscall`, `RET 4`).
const ITEM_CARD: u32 = 0x0070_7e30;
const TILE_SET_ITEM: u32 = 0x0070_7e10;
/// `ItemChange::GetIconOne` (`004be200`, `thiscall`, `RET 8`) on the clicked item.
const ITEM_DESCRIPTION: u32 = 0x004b_e200;
/// `TESBipedModelForm::GetFormAsBipedModel` (`00480db0`, cdecl) and `GetPlayable`
/// (`00480d90`).
const AS_BIPED_MODEL: u32 = 0x0048_0db0;
const BIPED_IS_PLAYABLE: u32 = 0x0048_0d90;
/// `__RTDynamicCast` (`00ec43fb`, cdecl, five words) and its two type descriptors.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const CAST_SOURCE_TYPE: u32 = 0x0118_3108;
const CAST_TARGET_TYPE: u32 = 0x0118_3158;
/// A form's type (`00401170`).
/// `TESContainer::IsGold` (`00481f10`, cdecl).
const IS_GOLD: u32 = 0x0048_1f10;
/// `0048cee0` (`thiscall`) on the cast form, `0047bcf0` on a form of type 0x28 and
/// `004c94d0` on a form of type 0x29 (`thiscall`, `bool`).
const CAST_TEST: u32 = 0x0048_cee0;
const TYPE_28_TEST: u32 = 0x0047_bcf0;
const TYPE_29_TEST: u32 = 0x004c_94d0;
/// `004181e0` (`thiscall`, plain `RET`, no stack word) on the vendor, then `0047efe0`
/// on the result + 0x90 (`RET 4`: the flag, a `bool`).
const VENDOR_SERVICES: u32 = 0x0041_81e0;
const SERVICE_FLAG: u32 = 0x0047_efe0;
/// `TESValueForm::GetFormValue` (`0048e8a0`, cdecl) and `BGSEquipType::GetEquipType`
/// (`00479430`, cdecl).
const GET_FORM_VALUE: u32 = 0x0048_e8a0;
const GET_EQUIP_TYPE: u32 = 0x0047_9430;
/// `TESObjectREFR`'s constructor (`0055a2f0`) and destructor (`0055a430`), the setters
/// `00567ad0`, `TESObjectREFR::SetGlobal` (`00567b50`), `00567bd0`,
/// `TESObjectREFR::SetObjectReference` (`00575690`), and `TESObjectREFR::IsAnOwner`
/// (`005785e0`, `RET 8`).
const REFERENCE_CONSTRUCT: u32 = 0x0055_a2f0;
const REFERENCE_DESTRUCT: u32 = 0x0055_a430;
const REFERENCE_SET_OWNER: u32 = 0x0056_7ad0;
const REFERENCE_SET_GLOBAL: u32 = 0x0056_7b50;
const REFERENCE_SET_RANK: u32 = 0x0056_7bd0;
const REFERENCE_SET_OBJECT: u32 = 0x0057_5690;
const REFERENCE_IS_AN_OWNER: u32 = 0x0057_85e0;
/// The extra data list's owner (`00418660`), `ExtraDataList::GetGlobal` (`00418690`),
/// `ExtraDataList::GetRank` (`004186c0`), `ExtraDataList::GetCount` (`00418770`, a
/// 16-bit count).
const EXTRA_OWNER: u32 = 0x0041_8660;
const EXTRA_GET_GLOBAL: u32 = 0x0041_8690;
const EXTRA_GET_RANK: u32 = 0x0041_86c0;
const EXTRA_GET_COUNT: u32 = 0x0041_8770;
/// `00905330` (`thiscall`, `RET 4`) on the item's extra list: removes an entry.
const EXTRA_REMOVE: u32 = 0x0090_5330;
/// `BGSEntryPoint::HandleEntryPoint` (`005e58f0`, cdecl, variadic).
const HANDLE_ENTRY_POINT: u32 = 0x005e_58f0;
/// `00408860` (cdecl, a `float`, `ST0`), `004bd510` (cdecl, two `float`s, `ST0`),
/// `00404010` (cdecl, two `float`s, `ST0`).
const CLAMP_VALUE: u32 = 0x0040_8860;
const ROUND_PAIR: u32 = 0x004b_d510;
const BUY_PAIR: u32 = 0x0040_4010;
/// `00469880` (cdecl, two strings): the string comparison `SortFunc` answers.
const STRING_COMPARE: u32 = 0x0046_9880;
/// `ItemChange::GetWorn` (`004bddd0`, `thiscall`, `RET 4`) on the item (the trait it
/// sets is `"_IsEquipped"`).
const ITEM_IS_EQUIPPED: u32 = 0x004b_ddd0;
/// `Interface::IsTopMenuID` (`00702450`, cdecl, a menu class).
const MENU_IS_TOP: u32 = 0x0070_2450;
/// `0070ec70` (`thiscall` on the interface manager): the wheel direction.
const WHEEL_DIRECTION: u32 = 0x0070_ec70;
/// `ListBox<StartMenu::Option_P>::GetTileFor` (`007a22d0`, the template code the
/// instances share; `RET 4`: the address of an item word).
const LIST_GET_TILE_FOR: u32 = 0x007a_22d0;
/// `008aded0` (`thiscall` on the player, `RET 0xc`, the actor unit).
const PLAYER_BARTER: u32 = 0x008a_ded0;
/// `00406ce0` (cdecl, a `float`, `ST0`).
const ROUND_VALUE: u32 = 0x0040_6ce0;
/// `00905820` (`thiscall` on a `BSSimpleList`, `RET 4`: the address of an item word):
/// adds the item.
const LIST_APPEND: u32 = 0x0090_5820;
/// `"%d"` (`01020764`).
const INTEGER_FORMAT: u32 = 0x0102_0764;
/// The amount's alphas: 64.0 (`0101e6ec`) and 255.0 (`01023cd8`).
const DIM_ALPHA: u32 = 0x0101_e6ec;
const FULL_ALPHA: u32 = 0x0102_3cd8;
/// `"_scroll_delta"` (`0106f90c`).
const SCROLL_DELTA_TEXT: u32 = 0x0106_f90c;
/// `BSAudio::GetSoundHandleByName` (`00ad7550`, `RET 0x10`) and `BSSoundHandle::Play`
/// (`00ad8830`, `RET 4`).
const AUDIO_SOUND_BY_NAME: u32 = 0x00ad_7550;
const SOUND_HANDLE_PLAY: u32 = 0x00ad_8830;
/// The security cookie (`.data`).
const SECURITY_COOKIE: u32 = 0x011c_16bc;
/// `005d43c0` (`thiscall`, the script functions unit): the reference's extra data list,
/// and `ExtraDataList::GetMerchantContainer` (`00421400`).
const EXTRA_LIST: u32 = 0x005d_43c0;
const GET_MERCHANT_CONTAINER: u32 = 0x0042_1400;
/// `Script::SetActionFlag` (`005ac750`, cdecl, three words).
const SET_ACTION_FLAG: u32 = 0x005a_c750;
/// `TESDataHandler::RemoveItemBarterContainer` (`0046f640`, `RET 0xc`).
const REMOVE_ITEM_BARTER_CONTAINER: u32 = 0x0046_f640;
/// `MiscStatManager::ModVal` (`004d5e10`, cdecl, two words).
const MISC_STAT_MOD_VAL: u32 = 0x004d_5e10;
/// `004839c0` (cdecl, one word, the form unit): the form the caps `ItemChange` is made of.
const CAPS_FORM: u32 = 0x0048_39c0;
/// The `ItemChange` destructor (`004bc5f0`).
const ITEM_CHANGE_DESTRUCT: u32 = 0x004b_c5f0;
/// `InventoryChanges::RemoveGold` (`004cb4b0`, `RET 0xc`) and
/// `InventoryChanges::GetObjectCount` (`004c8f30`, `RET 4`).
const INVENTORY_REMOVE_GOLD: u32 = 0x004c_b4b0;
const GET_OBJECT_COUNT: u32 = 0x004c_8f30;
/// `"ITMBottlecapsUp"` (`0107087c`) and `"ITMBottlecapsDown"` (`01070868`).
const CAPS_UP_SOUND: u32 = 0x0107_087c;
const CAPS_DOWN_SOUND: u32 = 0x0107_0868;
/// The language setting (`011c3cb4`), `"ENGLISH"` (`01018348`) and the comparison
/// `00408b20` (cdecl, two strings).
const LANGUAGE_SETTING: u32 = 0x011c_3cb4;
const ENGLISH_TEXT: u32 = 0x0101_8348;
const COMPARE_NAME: u32 = 0x0040_8b20;
/// The display name of a reference (`0055d520`, `thiscall`).
const REFERENCE_NAME: u32 = 0x0055_d520;
/// The byte that asks `DoIdle` for a list refresh (`011d8fc0`; its name is not
/// confirmed).
const REFRESH_REQUESTED: u32 = 0x011d_8fc0;
/// `00719790` (cdecl, five words, the interface manager's): the item stats display.
const SHOW_ITEM_STATS: u32 = 0x0071_9790;
const STAT_DT: u32 = 0x004b_e180;
const STAT_DR: u32 = 0x004b_e060;

/// `"Barter menu called with NULL vendor!  Oh, noes!"` (`010707d0`),
/// The barter menu's XML file (`010707b4`), `"MENUS: Barter Menu Creation Failed...
/// Are your menu and art resources up to date?"` (`01070760`), `"BM_CapsLabel"`,
/// `"WeightInfo"`, `"ValueInfo"`, `"CM_list_template"`, `"_NumBartered"`, the two
/// `"Original Container Ref: ..."` formats, `"%s   %d"`, `"_Title"`, `"_Value"`,
/// `"_IsBarterSelected"`, `"_IsContainerListSelected"`, `"_ArrowDirection"`,
/// `"%s (%d)"`, `"_IsEquipped"`, `"--"`, `"%.1f"`, `"%.0f"`.
const NULL_VENDOR_TEXT: u32 = 0x0107_07d0;
const BARTER_MENU_FILE: u32 = 0x0107_07b4;
const CREATION_FAILED_TEXT: u32 = 0x0107_0760;
const CAPS_LABEL_NAME: u32 = 0x0107_074c;
const WEIGHT_INFO_NAME: u32 = 0x0107_0740;
const VALUE_INFO_NAME: u32 = 0x0107_0734;
const LIST_TEMPLATE_NAME: u32 = 0x0107_04d4;
const NUM_BARTERED_TEXT: u32 = 0x0107_0844;
const ORIGINAL_REFERENCE_FORMAT: u32 = 0x0107_0820;
const NO_ORIGINAL_REFERENCE_TEXT: u32 = 0x0107_0800;
const CAPS_FORMAT: u32 = 0x0107_0854;
const TITLE_TEXT: u32 = 0x0106_ed20;
const VALUE_TEXT: u32 = 0x0106_ed18;
const IS_BARTER_SELECTED_TEXT: u32 = 0x0107_06d0;
const IS_CONTAINER_LIST_SELECTED_TEXT: u32 = 0x0107_06b4;
const ARROW_DIRECTION_TEXT: u32 = 0x0107_06a4;
const NAME_COUNT_FORMAT: u32 = 0x0106_eb00;
const IS_EQUIPPED_TEXT: u32 = 0x0107_085c;
const NO_VALUE_TEXT: u32 = 0x0104_7008;
const ONE_DECIMAL_FORMAT: u32 = 0x0102_0768;
const NO_DECIMAL_FORMAT: u32 = 0x0106_ecc8;
/// The doubles 6006.0 (`010704f0`) and 102.0 (`010704e8`) the menu's stacking type is
/// compared with, 0.0 (`01012060`) and 100.0 (`01017a40`); the floats -1.0 (`01012054`)
/// and 0.1 (`0101e2bc`).
const STACKING_TYPE_ONE: u32 = 0x0107_04f0;
const STACKING_TYPE_TWO: u32 = 0x0107_04e8;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
const TENTH_FLOAT: u32 = 0x0101_e2bc;

/// The menu singleton's address.
fn barter_menu(e: &Engine) -> Ptr<BarterMenu> {
    Ptr::new(e.global::<u32>(BARTER_MENU))
}

/// The word of `pTiles` at `index` (`this + 0x28 + 4 * index`).
fn barter_tile(e: &Engine, this: Ptr<BarterMenu>, index: u32) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x28 + 4 * index))
}

/// The item word at a list node (`006815c0`, read), or 0 for a null node or item: the
/// loop condition the code repeats for every `BSSimpleList` walk.
fn walk_item(e: &mut Engine, node: u32) -> u32 {
    if node == 0 {
        0
    } else {
        node_item(e, node)
    }
}

/// The extra data list's first item (`[006815c0(00559450(object))]`), or 0 when the
/// object's first word is null.
fn first_extra(e: &mut Engine, object: u32) -> u32 {
    let list = word_at_0(e, object);
    if list == 0 {
        return 0;
    }
    node_item(e, list)
}

/// [`first_extra`] of a node's item, the item read through the node (`006815c0`) each
/// time, as the code does.
fn node_first_extra(e: &mut Engine, node: u32) -> u32 {
    let item = node_item(e, node);
    if word_at_0(e, item) == 0 {
        return 0;
    }
    let item = node_item(e, node);
    let list = word_at_0(e, item);
    node_item(e, list)
}

// Typed from 0072ceb0
/// `BarterMenu::BarterMenu` (Xbox PDB): the `Menu` base (`00a1c4a0`), the vtable
/// `010706ec`, both item lists (`0x00730810` on +0xa8 and +0xd8), the buy and sell lists
/// (`0096a2d0` on +0x10c and +0x114); looks up the five trait ids into their statics,
/// clears `pCurrItem`, `plbCurrListbox`, both cap counts, `bItemsTraded` and the filter
/// modes, sets both multipliers to 1.0 and the filter sound to 3. Returns `this`.
pub fn barter_menu_barter_menu(e: &mut Engine, this: Ptr<BarterMenu>) -> Ptr<BarterMenu> {
    let base = this.addr();
    super::menu_manager::menu_base(e, base);
    e.mem.set_u32(base, BARTER_MENU_VTABLE);
    let player_items = Ptr::new(base + 0xa8);
    typed_call!(
        super::FAMILY,
        0x0073_0810,
        list_box_item_change_list_box(e, player_items)
    );
    let vendor_items = Ptr::new(base + 0xd8);
    typed_call!(
        super::FAMILY,
        0x0073_0810,
        list_box_item_change_list_box(e, vendor_items)
    );
    super::menu_manager::empty_list(e, base + 0x10c);
    super::menu_manager::empty_list(e, base + 0x114);
    for (name, cache) in [
        (TITLE_TEXT, TITLE_TRAIT),
        (VALUE_TEXT, VALUE_TRAIT),
        (IS_BARTER_SELECTED_TEXT, IS_BARTER_SELECTED_TRAIT),
        (
            IS_CONTAINER_LIST_SELECTED_TEXT,
            IS_CONTAINER_LIST_SELECTED_TRAIT,
        ),
        (ARROW_DIRECTION_TEXT, ARROW_DIRECTION_TRAIT),
    ] {
        let id = e.call(TEXT_TO_TRAIT, &args![name]).u32();
        e.set_global(cache, id);
    }
    e.set_global(BARTER_CURRENT_ITEM, 0u32);
    e.set(this, BarterMenu::plbCurrListbox, 0);
    e.set(this, BarterMenu::iPlayerCaps, 0);
    e.set(this, BarterMenu::iVendorCaps, 0);
    e.set(this, BarterMenu::fBuyMult, 1.0);
    e.set(this, BarterMenu::fSellMult, 1.0);
    e.set(this, BarterMenu::bItemsTraded, 0);
    e.set(this, BarterMenu::ePlayerFilterMode, 0);
    e.set(this, BarterMenu::eVendorFilterMode, 0);
    e.set(this, BarterMenu::eFilterSound, 3);
    this
}

// Typed from 0072d030
/// `BarterMenu::GetClass` (Xbox PDB): the class number `0x41d`.
pub fn barter_menu_get_class(_e: &mut Engine, _this: Ptr<BarterMenu>) -> u32 {
    BARTER_MENU_CLASS
}

// Typed from 0072d070
/// `BarterMenu::`scalar deleting destructor'` (Xbox PDB): the destructor body
/// (`0072d0a0`), then the block freed (`00401030`) when bit 0 of `flags` is set.
/// Returns `this`.
pub fn barter_menu_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<BarterMenu>,
    flags: u32,
) -> Ptr<BarterMenu> {
    typed_call!(super::FAMILY, 0x0072_d0a0, fn_0072d0a0(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

/// Walks a `BSSimpleList<ItemChange *>` from `node`, deleting every item
/// (`004459e0` with 1).
fn delete_list_items(e: &mut Engine, mut node: u32) {
    while walk_item(e, node) != 0 {
        let item = node_item(e, node);
        if item != 0 {
            e.call(ITEM_DATA_DELETE, &args![item, 1u32]);
        }
        node = next_node(e, node);
    }
}

// Typed from 0072d0a0
/// The `BarterMenu` destructor body (unnamed in the engine map): the vtable; when the
/// singleton is set, deletes every item of its buy and sell lists (`004459e0` with 1)
/// and clears both lists (`00470470`); clears the data handler's barter container
/// (`0046faf0`) and the singleton, destroys the sell and buy lists (`0046ffb0`), the
/// vendor's and the player's item lists (`007308e0`) and runs the `Menu` destructor.
pub fn fn_0072d0a0(e: &mut Engine, this: Ptr<BarterMenu>) {
    let base = this.addr();
    e.mem.set_u32(base, BARTER_MENU_VTABLE);
    if barter_menu(e).addr() != 0 {
        delete_list_items(e, barter_menu(e).addr() + 0x10c);
        delete_list_items(e, barter_menu(e).addr() + 0x114);
        let me = barter_menu(e).addr();
        e.call(LIST_CLEAR, &args![me + 0x10c]);
        let me = barter_menu(e).addr();
        e.call(LIST_CLEAR, &args![me + 0x114]);
    }
    let handler = e.global::<u32>(DATA_HANDLER);
    e.call(CLEAR_BARTER_CONTAINER, &args![handler]);
    e.set_global(BARTER_MENU, 0u32);
    e.call(LIST_DESTRUCT, &args![base + 0x114]);
    e.call(LIST_DESTRUCT, &args![base + 0x10c]);
    e.call(ITEM_CHANGE_LIST_BOX_DESTRUCTOR, &args![base + 0xd8]);
    e.call(ITEM_CHANGE_LIST_BOX_DESTRUCTOR, &args![base + 0xa8]);
    e.call(MENU_DESTRUCT, &args![this]);
}

// Typed from 0072d250
/// `BarterMenu::Create` (Xbox PDB, cdecl): opens the barter menu on `vendor` with the
/// discount `discount`. Without a vendor prints `"Barter menu called with NULL
/// vendor!..."` (with 0x12) and answers 0. Deletes an open menu of the class, reads
/// the barter menu's XML file and, for a menu of this class: attaches the tile;
/// without all its tiles (`00796f90`) prints the creation-failed message and answers 0;
/// sets the depth trait `0xfad` to the maximum depth for the stacking types 6006 and 102
/// (trait `0xfa7`); starts the dialogue service, shows tutorial message 0x17, sets up
/// both item lists (`"CM_list_template"`), labels the title tiles from their settings
/// and the five tab tiles that exist (trait `"_Title"`), stores the vendor, the discount
/// bounded by -100 and 100 (`00647b70`, `004a8f20`), a zero transaction amount and the
/// barter multipliers (actor value 0x20 of the player), plays menu sound 0x24, prepares
/// the menu for showing and fills the lists (`0072dc30` with 0). Returns the root tile.
/// A menu of another class is deleted (when it has a tile) and the answer is 0.
pub fn barter_menu_create(e: &mut Engine, vendor: u32, discount: i32) -> u32 {
    let interface = in_place::manager(e);
    if vendor == 0 {
        e.call(PRINT_MESSAGE, &args![0x12u32, NULL_VENDOR_TEXT]);
        return 0;
    }
    let class = typed_call!(super::FAMILY, 0x0072_d6c0, fn_0072d6c0(e));
    let old = in_place::menu_by_class(e, super::low_dword_signed(i64::from(class)));
    if old != 0 {
        e.vcall(old, 0, &args![1u32]);
    }
    let reader = in_place::menus_root(e, interface);
    let root = e
        .call(TILE_READ_FILE, &args![reader, BARTER_MENU_FILE])
        .u32();
    let found = if root != 0 {
        e.call(TILE_GET_MENU, &args![root]).u32()
    } else {
        0
    };
    e.set_global(BARTER_MENU, found);
    if barter_menu(e).addr() != 0 {
        let me = barter_menu(e).addr();
        let class = e.vcall(me, 0x34, &args![]).u32();
        if class == typed_call!(super::FAMILY, 0x0072_d6c0, fn_0072d6c0(e)) {
            return finish_barter_create(e, root, interface, vendor, discount);
        }
    }
    if barter_menu(e).addr() != 0 {
        let me = barter_menu(e).addr();
        if next_node(e, me) != 0 {
            let me = barter_menu(e).addr();
            if me != 0 {
                e.vcall(me, 0, &args![1u32]);
            }
        }
    }
    0
}

/// The part of [`barter_menu_create`] after a menu of the class was read.
fn finish_barter_create(
    e: &mut Engine,
    root: u32,
    interface: u32,
    vendor: u32,
    discount: i32,
) -> u32 {
    let me = barter_menu(e).addr();
    e.call(MENU_SET_MENU_TILE, &args![me, root, 0u32]);
    let me = barter_menu(e).addr();
    if !e.call(TILES_PRESENT, &args![me]).bool() {
        e.call(PRINT_MESSAGE, &args![CREATION_FAILED_TEXT]);
        return 0;
    }
    let kind = e.call(TILE_GET_FLOAT, &args![root, 0xfa7u32]).f64();
    let matches = kind == e.global::<f64>(STACKING_TYPE_ONE) || {
        let again = e.call(TILE_GET_FLOAT, &args![root, 0xfa7u32]).f64();
        again == e.global::<f64>(STACKING_TYPE_TWO)
    };
    if matches {
        let depth = e.call(TILE_GET_MAXIMUM_DEPTH, &args![]).f64();
        e.call(
            TILE_SET_FLOAT,
            &args![root, 0xfadu32, x87_store32(depth), 1u32],
        );
    }
    e.call(DIALOG_SERVICE_START, &args![]);
    let class = typed_call!(super::FAMILY, 0x0072_d6c0, fn_0072d6c0(e));
    e.call(
        SHOW_TUTORIAL,
        &args![interface.wrapping_add(0x4d4), 0x17u32, class, 0x200u32],
    );
    for (list, container) in [(0xa8u32, 0x40u32), (0xd8, 0x54)] {
        let me = barter_menu(e).addr();
        let tile = e.mem.u32(me + container);
        e.call(
            LIST_BOX_INITIALIZE,
            &args![me + list, tile, LIST_TEMPLATE_NAME],
        );
    }
    let text = in_place::setting_text(e, 0x011d_4378u32);
    let tile = barter_tile(e, barter_menu(e), 3);
    set_string(e, tile, 0xfc4, text);
    let text = in_place::setting_text(e, 0x011d_25b0u32);
    let label = e
        .call(TILE_GET_CHILD_BY_NAME, &args![root, CAPS_LABEL_NAME])
        .u32();
    set_string(e, label, 0xfc4, text);
    let text = in_place::setting_text(e, 0x011d_26f4u32);
    let tile = barter_tile(e, barter_menu(e), 0xd);
    set_string(e, tile, 0xfc4, text);
    let text = in_place::setting_text(e, 0x011d_33fcu32);
    let tile = barter_tile(e, barter_menu(e), 0x13);
    set_string(e, tile, 0xfc4, text);
    let title = e.call(TEXT_TO_TRAIT, &args![TITLE_TEXT]).u32();
    for (name, setting) in [
        (WEIGHT_INFO_NAME, 0x011d_2aa8u32),
        (VALUE_INFO_NAME, 0x011d_26a0),
    ] {
        let child = e.call(TILE_GET_CHILD_BY_NAME, &args![root, name]).u32();
        if child != 0 {
            let text = in_place::setting_text(e, setting);
            set_string(e, child, title, text);
        }
    }
    for (offset, setting) in [
        (0x60u32, 0x011d_2c7cu32),
        (0x64, 0x011d_412c),
        (0x68, 0x011d_330c),
        (0x6c, 0x011d_20c4),
        (0x70, 0x011d_396c),
    ] {
        if e.mem.u32(barter_menu(e).addr() + offset) != 0 {
            let text = in_place::setting_text(e, setting);
            let tile = e.mem.u32(barter_menu(e).addr() + offset);
            set_string(e, tile, title, text);
        }
    }
    let me = barter_menu(e);
    e.set(me, BarterMenu::pVendorRef, vendor);
    let low = super::bits(larger(discount, -100));
    let bounded = smaller(low, 100);
    let me = barter_menu(e);
    e.set(me, BarterMenu::iDiscount, bounded);
    let me = barter_menu(e);
    e.set(me, BarterMenu::fTransactionAmount, 0.0);
    let me = barter_menu(e).addr();
    let player = e.global::<u32>(PLAYER);
    let value = e
        .call(
            GET_CLAMPED_ACTOR_VALUE,
            &args![player.wrapping_add(0xa4), 0x20u32],
        )
        .u32();
    e.call(GET_BARTER_MULTIPLIERS, &args![value, me + 0x94, me + 0x98]);
    e.call(MANAGER_PLAY_MENU_SOUND, &args![0x24u32]);
    let me = barter_menu(e).addr();
    e.call(MENU_PREP_FOR_VISIBILITY, &args![me, 0u32]);
    let me = barter_menu(e);
    // `0x72D661` (JIP LN NVSE's `InitBarterMenuHook`, G56, with the fix row on): JIP titles the
    // vendor's tab (`SetFilterModeTitle(pTiles[8])`) before the fill; the answer is not used.
    // One load while off.
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        e.site(0x0072_d661, &[me.addr()]);
    }
    typed_call!(super::FAMILY, 0x0072_dc30, fn_0072dc30(e, me, 0));
    root
}

// Typed from 0072d6c0
/// Unnamed (no arguments): the barter menu's class number `0x41d`.
pub fn fn_0072d6c0(_e: &mut Engine) -> u32 {
    BARTER_MENU_CLASS
}

// Typed from 0072d6d0
/// Unnamed (no arguments; the barter menu's close): with a menu open, updates the
/// player's 3D when its process asks for it (slot +0x474 with 1), ends the dialogue
/// service with topic `GetTopic(5, 4)` when `bItemsTraded` is set (else none), sets the
/// menu tile's trait `0x1772` to 1 and starts the fade out.
pub fn fn_0072d6d0(e: &mut Engine) {
    if barter_menu(e).addr() == 0 {
        return;
    }
    let player = e.global::<u32>(PLAYER);
    let process = actor_process(e, player);
    if e.vcall(process, 0x474, &args![1u32]).bool() {
        let player = e.global::<u32>(PLAYER);
        e.call(UPDATE_PLAYER_3D, &args![player]);
    }
    let mut topic = 0;
    if e.get(barter_menu(e), BarterMenu::bItemsTraded) != 0 {
        topic = e.call(GET_TOPIC, &args![5u32, 4u32]).u32();
    }
    e.call(DIALOG_SERVICE_END, &args![topic]);
    let menu_tile = e.get(barter_menu(e), BarterMenu::menuTile);
    e.call(TILE_SET_INT, &args![menu_tile, 0x1772u32, 1u32]);
    let me = barter_menu(e).addr();
    e.call(MENU_START_FADE_OUT, &args![me]);
}

/// The filter-tab steps of `DoClick` for one side: plays the filter sound, then moves the
/// side's filter mode by `step` (wrapping 0..=5), retitles (`SetFilterModeTitle`) and
/// filters the list (`FilterModeFunc`) until it shows an item or the mode is 0.
fn step_filter_mode(
    e: &mut Engine,
    this: Ptr<BarterMenu>,
    mode: u32,
    title: u32,
    list: u32,
    step: i32,
) {
    let base = this.addr();
    let sound = e.get(this, BarterMenu::eFilterSound);
    e.call(PLAY_MENU_SOUND, &args![sound]);
    loop {
        let value = e.mem.i32(base + mode).wrapping_add(step);
        e.mem.set_i32(base + mode, value);
        if e.mem.i32(base + mode) < 0 {
            e.mem.set_i32(base + mode, 5);
        } else if e.mem.i32(base + mode) > 5 {
            e.mem.set_i32(base + mode, 0);
        }
        let tile = e.mem.u32(base + title);
        typed_call!(
            super::FAMILY,
            0x0073_01f0,
            barter_menu_set_filter_mode_title(e, this, tile)
        );
        typed_call!(
            super::FAMILY,
            0x0073_0bb0,
            list_box_item_change_filter(e, Ptr::new(base + list), 0x0073_04b0)
        );
        let shown = e
            .call(ITEM_CHANGE_NUM_UNFILTERED, &args![base + list])
            .u32();
        if shown != 0 || e.mem.i32(base + mode) == 0 {
            break;
        }
    }
}

// Typed from 0072d770
/// `BarterMenu::DoClick` (Xbox PDB): `tile` defaults to `pTiles[id]` for ids below 0x16.
/// Ids 2-4 step the player's filter mode (2 back, 3 and 4 forward), 7-9 the vendor's
/// (7 back); 0xd completes the transaction (`CompleteTransaction`) and refills the
/// lists; 0x13 leaves: with items to buy or sell it asks first (the message box with
/// the three settings' texts and callback `0072db40`), else closes (`0072d6d0`). 0x17
/// (an item, with a current item and a tile) clears the byte at `0119fdb0`; with the
/// console open it prints the current item's original container reference, otherwise,
/// when more of the item remain than the setting at `011d2418`, saves the list state,
/// un-highlights and opens the quantity menu (`ItemSelectCallback`), else selects one
/// (`ItemSelectCallback(1)`). The switch's jump tables (`0072db08`, `0072db20`) are the
/// `match` arms.
pub fn barter_menu_do_click(e: &mut Engine, this: Ptr<BarterMenu>, id: i32, tile: u32) {
    let base = this.addr();
    let mut tile = tile;
    if tile == 0 && (0..0x16).contains(&id) {
        tile = barter_tile(e, this, id as u32);
    }
    match id {
        2..=4 => step_filter_mode(e, this, 0x9c, 0x34, 0xa8, if id != 2 { 1 } else { -1 }),
        7..=9 => step_filter_mode(e, this, 0xa0, 0x48, 0xd8, if id != 7 { 1 } else { -1 }),
        0xd => {
            e.set_global(ITEM_ENTERED, 0u8);
            typed_call!(
                super::FAMILY,
                0x0072_fd10,
                barter_menu_complete_transaction(e, this)
            );
            typed_call!(super::FAMILY, 0x0072_dc30, fn_0072dc30(e, this, 0));
        }
        0x13 => {
            let buying = list_count(e, base + 0x10c);
            let pending = buying != 0 || list_count(e, base + 0x114) != 0;
            if pending {
                let no = in_place::setting_text(e, 0x011d_3684u32);
                let yes = in_place::setting_text(e, 0x011d_34f8u32);
                let text = in_place::setting_text(e, 0x011d_1fa4u32);
                e.call(
                    SHOW_MESSAGE_BOX,
                    &args![
                        0u32,
                        0u32,
                        text,
                        0x0072_db40u32,
                        0u32,
                        0x17u32,
                        x87_store32(0.0),
                        x87_store32(0.0),
                        yes,
                        no,
                        0u32
                    ],
                );
            } else {
                typed_call!(super::FAMILY, 0x0072_d6d0, fn_0072d6d0(e));
            }
        }
        0x17 => {
            if e.global::<u32>(BARTER_CURRENT_ITEM) == 0 || tile == 0 {
                return;
            }
            e.set_global(ITEM_ENTERED, 0u8);
            let item = e.global::<u32>(BARTER_CURRENT_ITEM);
            let count = item_count(e, item) as i32;
            let numbered = e.call(TEXT_TO_TRAIT, &args![NUM_BARTERED_TEXT]).u32();
            let value = e.call(TILE_GET_FLOAT, &args![tile, numbered]).f64();
            let bartered = e.call(FLOAT_TO_INT, &args![x87_store32(value)]).i32();
            let remaining = count.wrapping_sub(bartered);
            if e.call(IS_CONSOLE_VISIBLE, &args![]).bool() {
                let item = e.global::<u32>(BARTER_CURRENT_ITEM);
                let extra = first_extra(e, item);
                let reference = if extra != 0 {
                    let item = e.global::<u32>(BARTER_CURRENT_ITEM);
                    let list = word_at_0(e, item);
                    let first = node_item(e, list);
                    e.call(GET_ORIGINAL_REFERENCE, &args![first]).u32()
                } else {
                    0
                };
                if reference != 0 {
                    let id = e.mem.u32(reference.wrapping_add(0xc));
                    let name = e.vcall(reference, 0x130, &args![]).u32();
                    e.call(CONSOLE_PRINT, &args![ORIGINAL_REFERENCE_FORMAT, name, id]);
                } else {
                    e.call(CONSOLE_PRINT, &args![NO_ORIGINAL_REFERENCE_TEXT]);
                }
            } else if let Some(chosen) = jip_quantity_keys(e, remaining) {
                // `0x72D8B4` (JIP LN NVSE's `QttSelectBarterHook`, O9): Ctrl takes one, Shift all
                // not yet bartered, straight to the callback.
                typed_call!(
                    super::FAMILY,
                    0x0072_f6f0,
                    barter_menu_item_select_callback(e, super::low_dword_signed(i64::from(chosen)))
                );
            } else {
                let limit = setting_value_address(e, 0x011d_2418);
                if remaining > e.mem.i32(limit) {
                    let list = e.get(this, BarterMenu::plbCurrListbox);
                    e.call(LIST_SAVE_STATE, &args![list]);
                    let list = e.get(this, BarterMenu::plbCurrListbox);
                    e.vcall(list, 0, &args![0u32]);
                    e.call(
                        QUANTITY_MENU_CREATE,
                        &args![remaining, 0x0072_f6f0u32, 0x7fff_ffffu32],
                    );
                } else {
                    typed_call!(
                        super::FAMILY,
                        0x0072_f6f0,
                        barter_menu_item_select_callback(e, 1)
                    );
                }
            }
        }
        _ => {}
    }
}

/// JIP LN NVSE's quantity short keys (O9, `bQttSelectShortKeys`, step 3.9 GB-4) at `0x72D8B4` with
/// the count not yet bartered: the count to take without the quantity menu, `None` for the exe's
/// test (and with the switch's bit clear, the only load).
fn jip_quantity_keys(e: &mut Engine, count: i32) -> Option<u32> {
    if e.jip_patches() & engine_core::extend::jip_patches::QTT_SELECT_SHORT_KEYS == 0 {
        return None;
    }
    e.site(0x0072_d8b4, &[count as u32])
}

// Typed from 0072db40
/// Unnamed (no arguments; the leave question's callback): closes the menu (`0072d6d0`)
/// unless the message menu answered with a non-zero button
/// (`Interface::GetMessageMenuResult`).
pub fn fn_0072db40(e: &mut Engine) {
    if e.call(GET_MESSAGE_MENU_RESULT, &args![]).u8() == 0 {
        typed_call!(super::FAMILY, 0x0072_d6d0, fn_0072d6d0(e));
    }
}

// Typed from 0072db60
/// `BarterMenu::UpdateCapsLabels` (Xbox PDB): reads the player's caps
/// (`Actor::GetGoldAmount`) and the vendor container's (`00740960`,
/// `InventoryChanges::GetGoldAmount`) into `iPlayerCaps` and `iVendorCaps`, and writes
/// `"%s   %d"` of the caps label setting (`011d25b0`) and each count into the string
/// trait `0xfc4` of `pTiles[5]` and `pTiles[0xa]` (a 0x40-byte buffer on the stack).
pub fn barter_menu_update_caps_labels(e: &mut Engine, this: Ptr<BarterMenu>) {
    let base = this.addr();
    let player = e.global::<u32>(PLAYER);
    let caps = e.call(ACTOR_GET_GOLD_AMOUNT, &args![player]).i32();
    e.set(this, BarterMenu::iPlayerCaps, caps);
    let handler = e.global::<u32>(DATA_HANDLER);
    let container = e.call(BARTER_CONTAINER, &args![handler]).u32();
    let caps = e.call(INVENTORY_GET_GOLD_AMOUNT, &args![container]).i32();
    e.set(this, BarterMenu::iVendorCaps, caps);
    // The frame below `EBP`: the buffer is at `EBP - 0x48`.
    e.with_stack(0x48, |e, frame| {
        let buffer = frame.addr();
        for (count, tile) in [(0x8cu32, 0x3cu32), (0x90, 0x50)] {
            let caps = e.mem.u32(base + count);
            let label = in_place::setting_text(e, 0x011d_25b0u32);
            e.call(
                FORMAT_TEXT,
                &args![buffer, 0x40u32, CAPS_FORMAT, label, caps],
            );
            let tile = e.mem.u32(base + tile);
            set_string(e, tile, 0xfc4, buffer);
        }
    });
}

/// One side of `0072dc30`'s refresh for a form: the inventory's items of the group
/// (`GetItemGroup` into the list at `group`), the list's entries for the form removed,
/// then each item the side's first-pass filter keeps added (with its full name) and the
/// others deleted (`004459e0` with 1); the group list is cleared.
fn refresh_group(
    e: &mut Engine,
    this: Ptr<BarterMenu>,
    inventory: u32,
    form: u32,
    group: u32,
    list: u32,
    vendor_side: bool,
) {
    let base = this.addr();
    e.call(GET_ITEM_GROUP, &args![inventory, form, group]);
    e.call(LIST_REMOVE_ITEM_GROUP, &args![base + list, form]);
    let mut node = group;
    while walk_item(e, node) != 0 {
        let item = node_item(e, node);
        let filtered = if vendor_side {
            typed_call!(
                super::FAMILY,
                0x0072_e6c0,
                barter_menu_vendor_first_pass_filter_func(e, item)
            )
        } else {
            typed_call!(
                super::FAMILY,
                0x0072_e570,
                barter_menu_player_first_pass_filter_func(e, item)
            )
        };
        if !filtered {
            let item = node_item(e, node);
            let name = e.call(ITEM_FULL_NAME, &args![item]).u32();
            let item = node_item(e, node);
            e.call(LIST_ADD_ITEM, &args![base + list, item, name, 0u32, 0u32]);
        } else {
            let item = node_item(e, node);
            if item != 0 {
                e.call(ITEM_DATA_DELETE, &args![item, 1u32]);
            }
        }
        node = next_node(e, node);
    }
    e.call(LIST_CLEAR, &args![group]);
}

/// One transaction list of `0072dc30` (`ItemsToBuy` or `ItemsToSell`): for every item
/// (of `form`, or all with a null form) a new `ItemChange` (`operator new(0xc)`,
/// `ItemChange::ItemChange(object, count)`), the item's first extra data added to it
/// (`005ae3d0` on its list, with the local holding it) when there is one, then added to
/// the list `list` with its name and its `"_IsBarterSelected"` trait set to 1.
fn readd_transaction_items(
    e: &mut Engine,
    this: Ptr<BarterMenu>,
    form: u32,
    items: u32,
    list: u32,
) {
    let base = this.addr();
    let mut node = base + items;
    while walk_item(e, node) != 0 {
        let matches = form == 0 || {
            let item = node_item(e, node);
            item_object(e, item) == form
        };
        if matches {
            let block = e.call(OPERATOR_NEW, &args![0xcu32]).u32();
            let change = if block != 0 {
                let item = node_item(e, node);
                let count = item_count(e, item);
                let item = node_item(e, node);
                let object = item_object(e, item);
                e.call(ITEM_CHANGE_CONSTRUCT, &args![block, object, count])
                    .u32()
            } else {
                0
            };
            let extra = node_first_extra(e, node);
            e.with_stack(4, |e, local| {
                e.mem.set_u32(local.addr(), extra);
                if extra != 0 {
                    let list = word_at_0(e, change);
                    e.call(LOCAL_LIST_ADD, &args![list, local]);
                }
            });
            let name = e.call(ITEM_FULL_NAME, &args![change]).u32();
            let tile = e
                .call(LIST_ADD_ITEM, &args![base + list, change, name, 0u32, 0u32])
                .u32();
            let selected = e.global::<u32>(IS_BARTER_SELECTED_TRAIT);
            e.call(TILE_SET_INT, &args![tile, selected, 1u32]);
        }
        node = next_node(e, node);
    }
}

// Typed from 0072dc30
/// Unnamed (`thiscall`, `RET 4`: a form; the barter menu's list refresh). Saves the
/// current list's state when it has items (its slot +4). With a form, refreshes only the
/// form's items: the player's inventory (`GetInventoryChanges` of the player) and the
/// vendor container (`00740960`), each through a local list (`BSSimpleList`, built and
/// destroyed here) and the side's first-pass filter. Without one, gives the vendor to the
/// data handler (`0046f310`) and fills both lists from scratch (`00719ef0`: the player
/// with `PlayerFirstPassFilterFunc`, the vendor with `VendorFirstPassFilterFunc` and
/// last word 1). Then re-adds the items to buy to the player's list and the items to sell
/// to the vendor's, marks the stolen items (`RemoveStolenItems`, player's list) and
/// initialises both lists (`InitFunc`), filters them (`FilterModeFunc`) and sorts them
/// (slot +0x20 with `SortFunc`). Without a current list and with a gamepad, the vendor's
/// list becomes current. A current list with items gets its state restored; an empty one
/// switches tabs (slot +0xc with 4 or 9, the filter sound off then 3), then restores the
/// state or (when still empty) enters the other side (slot +0x10) and, with a gamepad,
/// focuses its highlighted tile. Ends with `UpdateCapsLabels`.
pub fn fn_0072dc30(e: &mut Engine, this: Ptr<BarterMenu>, form: u32) {
    let base = this.addr();
    let current = e.get(this, BarterMenu::plbCurrListbox);
    if current != 0 {
        let current = e.get(this, BarterMenu::plbCurrListbox);
        if e.vcall(current, 4, &args![]).u32() != 0 {
            let current = e.get(this, BarterMenu::plbCurrListbox);
            e.call(LIST_SAVE_STATE, &args![current]);
        }
    }
    if form != 0 {
        // The frame below `EBP`: the local list is at `EBP - 0x20`.
        e.with_stack(8, |e, group| {
            let group = group.addr();
            super::menu_manager::empty_list(e, group);
            let player = e.global::<u32>(PLAYER);
            let inventory = e.call(GET_INVENTORY_CHANGES, &args![player]).u32();
            let handler = e.global::<u32>(DATA_HANDLER);
            let container = e.call(BARTER_CONTAINER, &args![handler]).u32();
            if inventory != 0 {
                refresh_group(e, this, inventory, form, group, 0xa8, false);
            }
            if container != 0 {
                refresh_group(e, this, container, form, group, 0xd8, true);
            }
            e.call(LIST_DESTRUCT, &args![group]);
        });
    } else {
        let handler = e.global::<u32>(DATA_HANDLER);
        let vendor = e.get(this, BarterMenu::pVendorRef);
        e.call(SET_BARTER_CONTAINER, &args![handler, vendor]);
        let player = e.global::<u32>(PLAYER);
        e.call(
            LIST_FILL,
            &args![base + 0xa8, player, 0x0072_e570u32, 0u32, 0u32, 0u32, 0u32],
        );
        let vendor = e.get(this, BarterMenu::pVendorRef);
        e.call(
            LIST_FILL,
            &args![base + 0xd8, vendor, 0x0072_e6c0u32, 0u32, 0u32, 0u32, 1u32],
        );
    }
    readd_transaction_items(e, this, form, 0x10c, 0xa8);
    readd_transaction_items(e, this, form, 0x114, 0xd8);
    let player_list = Ptr::new(base + 0xa8);
    let vendor_list = Ptr::new(base + 0xd8);
    typed_call!(
        super::FAMILY,
        0x0073_14c0,
        fn_007314c0(e, player_list, 0x0072_eac0, 0, 0x7fff_ffff)
    );
    typed_call!(
        super::FAMILY,
        0x0073_14c0,
        fn_007314c0(e, player_list, 0x0072_f210, 0, 0x7fff_ffff)
    );
    typed_call!(
        super::FAMILY,
        0x0073_0bb0,
        list_box_item_change_filter(e, player_list, 0x0073_04b0)
    );
    e.vcall(base + 0xa8, 0x20, &args![0x0072_f070u32]);
    typed_call!(
        super::FAMILY,
        0x0073_14c0,
        fn_007314c0(e, vendor_list, 0x0072_f210, 0, 0x7fff_ffff)
    );
    typed_call!(
        super::FAMILY,
        0x0073_0bb0,
        list_box_item_change_filter(e, vendor_list, 0x0073_04b0)
    );
    e.vcall(base + 0xd8, 0x20, &args![0x0072_f070u32]);
    if e.get(this, BarterMenu::plbCurrListbox) == 0 && e.call(GAMEPAD_CONNECTED, &args![]).bool() {
        e.set(this, BarterMenu::plbCurrListbox, base + 0xd8);
    }
    if e.get(this, BarterMenu::plbCurrListbox) == 0 {
        typed_call!(
            super::FAMILY,
            0x0072_db60,
            barter_menu_update_caps_labels(e, this)
        );
        return;
    }
    let current = e.get(this, BarterMenu::plbCurrListbox);
    if e.call(ITEM_CHANGE_NUM_UNFILTERED, &args![current]).u32() != 0 {
        let current = e.get(this, BarterMenu::plbCurrListbox);
        typed_call!(
            super::FAMILY,
            0x0073_1360,
            list_box_item_change_restore_list_state(e, Ptr::new(current), 1)
        );
    } else {
        e.set(this, BarterMenu::eFilterSound, -1);
        let tab = if e.get(this, BarterMenu::plbCurrListbox) != base + 0xa8 {
            9u32
        } else {
            4
        };
        e.vcall(base, 0xc, &args![tab, 0u32]);
        e.set(this, BarterMenu::eFilterSound, 3);
        let current = e.get(this, BarterMenu::plbCurrListbox);
        if e.call(ITEM_CHANGE_NUM_UNFILTERED, &args![current]).u32() != 0 {
            let current = e.get(this, BarterMenu::plbCurrListbox);
            typed_call!(
                super::FAMILY,
                0x0073_1360,
                list_box_item_change_restore_list_state(e, Ptr::new(current), 1)
            );
        } else {
            let player_side = u32::from(e.get(this, BarterMenu::plbCurrListbox) == base + 0xa8);
            e.vcall(base, 0x10, &args![player_side, 0u32]);
            if e.call(GAMEPAD_CONNECTED, &args![]).bool() {
                let current = e.get(this, BarterMenu::plbCurrListbox);
                let tile = e.call(LIST_HIGHLIGHTED, &args![current]).u32();
                let owner = in_place::manager(e);
                e.call(
                    SET_CURRENT_FOCUS_TARGET,
                    &args![owner, tile, 0xfc3u32, 1u32],
                );
            }
        }
    }
    typed_call!(
        super::FAMILY,
        0x0072_db60,
        barter_menu_update_caps_labels(e, this)
    );
}

// Typed from 0072e370
/// `BarterMenu::DoEnter` (Xbox PDB): `tile` defaults to `pTiles[id]` for ids below
/// 0x16. Id 0 (the player's side): leaves tile 0x17 (slot +0x14), un-highlights the
/// vendor's list, clears the menu tile's `"_IsContainerListSelected"` and makes the
/// player's list current; id 1 the mirror (the trait set to 1, the vendor's list
/// current). Id 0x17 (an item) sets the byte at `0119fdb0`; without a current list
/// enters the side the tile belongs to (slot +0x10: 1 for the vendor's list); the current
/// list's selected item becomes `pCurrItem` (`007a1910`) and, when there is one, shows
/// its card (`00707e30` with `pTiles[0x15]`) and description (`004be200(0, 1)` into
/// `pTiles[0x14]`'s trait `0xfcc`), with both tiles' trait `0xfa3` set to 1.
pub fn barter_menu_do_enter(e: &mut Engine, this: Ptr<BarterMenu>, id: i32, tile: u32) {
    let base = this.addr();
    let mut tile = tile;
    if tile == 0 && (0..0x16).contains(&id) {
        tile = barter_tile(e, this, id as u32);
    }
    match id {
        0 | 1 => {
            let (other, selected, current) = if id == 0 {
                (0xd8u32, 0u32, 0xa8u32)
            } else {
                (0xa8, 1, 0xd8)
            };
            e.vcall(base, 0x14, &args![0x17u32, 0u32]);
            e.vcall(base + other, 0, &args![0u32]);
            let which = e.global::<u32>(IS_CONTAINER_LIST_SELECTED_TRAIT);
            let menu_tile = next_node(e, base);
            e.call(TILE_SET_INT, &args![menu_tile, which, selected]);
            e.set(this, BarterMenu::plbCurrListbox, base + current);
        }
        0x17 => {
            e.set_global(ITEM_ENTERED, 1u8);
            if e.get(this, BarterMenu::plbCurrListbox) == 0 {
                let vendor_side = typed_call!(
                    super::FAMILY,
                    0x0072_42f0,
                    fn_007242f0(e, this.cast(), tile)
                );
                e.vcall(base, 0x10, &args![u32::from(vendor_side), 0u32]);
            }
            let current = e.get(this, BarterMenu::plbCurrListbox);
            let item = e.call(LIST_SELECTED, &args![current]).u32();
            e.set_global(BARTER_CURRENT_ITEM, item);
            if e.global::<u32>(BARTER_CURRENT_ITEM) == 0 {
                return;
            }
            let card = barter_tile(e, this, 0x15);
            let item = e.global::<u32>(BARTER_CURRENT_ITEM);
            e.call(ITEM_CARD, &args![item, card]);
            let card = barter_tile(e, this, 0x15);
            e.call(TILE_SET_INT, &args![card, 0xfa3u32, 1u32]);
            let item = e.global::<u32>(BARTER_CURRENT_ITEM);
            let text = e.call(ITEM_DESCRIPTION, &args![item, 0u32, 1u32]).u32();
            let description = barter_tile(e, this, 0x14);
            set_string(e, description, 0xfcc, text);
            let description = barter_tile(e, this, 0x14);
            e.call(TILE_SET_INT, &args![description, 0xfa3u32, 1u32]);
        }
        _ => {}
    }
}

// Typed from 0072e530
/// `BarterMenu::DoLeave` (Xbox PDB, `RET 8`; neither word is read): hides the item card
/// and description (trait `0xfa3` of `pTiles[0x15]` and `pTiles[0x14]` set to 0).
pub fn barter_menu_do_leave(e: &mut Engine, this: Ptr<BarterMenu>, _unused_1: u32, _unused_2: u32) {
    let card = barter_tile(e, this, 0x15);
    e.call(TILE_SET_INT, &args![card, 0xfa3u32, 0u32]);
    let description = barter_tile(e, this, 0x14);
    e.call(TILE_SET_INT, &args![description, 0xfa3u32, 0u32]);
}

/// The tests both first-pass filters end with, on the item's object: a playable biped
/// form (when it is one, `00480d90`), not gold, a cast form (`__RTDynamicCast` from
/// `01183108` to `01183158`) for which `0048cee0` holds, and for objects of type 0x28 and
/// 0x29 their tests (`0047bcf0`, `004c94d0`). Returns the object, the biped form, the
/// cast form and the two typed objects in the exe's order of evaluation.
fn first_pass_inputs(e: &mut Engine, item: u32, object: u32) -> (u32, u32, u32, u32) {
    let biped = e.call(AS_BIPED_MODEL, &args![object]).u32();
    let cast = e
        .call(
            RT_DYNAMIC_CAST,
            &args![object, 0u32, CAST_SOURCE_TYPE, CAST_TARGET_TYPE, 0u32],
        )
        .u32();
    let typed = |e: &mut Engine, kind: u32| {
        let found = item_object(e, item);
        if form_type(e, found) == kind {
            item_object(e, item)
        } else {
            0
        }
    };
    let type_28 = typed(e, 0x28);
    let type_29 = typed(e, 0x29);
    (biped, cast, type_28, type_29)
}

// Typed from 0072e570
/// `BarterMenu::PlayerFirstPassFilterFunc` (Xbox PDB, cdecl): true (filtered out) for a
/// null object, an unplayable biped form, an object whose slot +0x94 answers true, gold,
/// a form that does not cast (or whose `0048cee0` is 0), a type-0x28 or type-0x29 object
/// that fails its test, or an object of type 0x2e. The item's object is read again
/// without a null check, as the code does.
pub fn barter_menu_player_first_pass_filter_func(e: &mut Engine, item: u32) -> bool {
    let object = if item != 0 { item_object(e, item) } else { 0 };
    let (biped, cast, type_28, type_29) = first_pass_inputs(e, item, object);
    if object == 0 {
        return true;
    }
    if biped != 0 && !e.call(BIPED_IS_PLAYABLE, &args![biped]).bool() {
        return true;
    }
    if e.vcall(object, 0x94, &args![]).bool() {
        return true;
    }
    if e.call(IS_GOLD, &args![object]).bool() {
        return true;
    }
    if cast == 0 || e.call(CAST_TEST, &args![cast]).u32() == 0 {
        return true;
    }
    if type_28 != 0 && !e.call(TYPE_28_TEST, &args![type_28]).bool() {
        return true;
    }
    if type_29 != 0 && !e.call(TYPE_29_TEST, &args![type_29]).bool() {
        return true;
    }
    form_type(e, object) == 0x2e
}

/// Whether the vendor does not take items of a service flag: `!0047efe0(004181e0(vendor)
/// + 0x90, flag)`.
fn vendor_refuses(e: &mut Engine, vendor: u32, flag: u32) -> bool {
    // 0072e783 and the other cases: `004181e0` takes no stack word (plain RET); the
    // pushed flag is the word of `0047efe0` (RET 4).
    let services = e.call(VENDOR_SERVICES, &args![vendor]).u32();
    !e.call(SERVICE_FLAG, &args![services.wrapping_add(0x90), flag])
        .bool()
}

// Typed from 0072e6c0
/// `BarterMenu::VendorFirstPassFilterFunc` (Xbox PDB, cdecl): with a vendor that is an
/// actor (slot +0x100), first filters by the item's form type (the jump tables `0072ea3c`
/// and `0072ea5c` as `match` arms): 0x18 needs service flag 2, 0x19 flag 8, 0x1f, 0x32 and
/// 0x67 flag 0x400, 0x28 and 0x29 flag 1, 0x2e is always filtered, 0x31 with a value
/// (`GetFormValue` > 0) flag 0x400, and 0x2f by its equip type (10: 0x20, 11: 0x40, 12:
/// 0x10, 13: 4; jump table `0072eaac`). Then filters (whatever the result so far) a null
/// object, an unplayable biped form, gold, a form that does not cast, and a type-0x28 or
/// type-0x29 object that fails its test.
pub fn barter_menu_vendor_first_pass_filter_func(e: &mut Engine, item: u32) -> bool {
    let mut filtered = false;
    let me = barter_menu(e);
    let mut vendor = 0;
    if e.get(me, BarterMenu::pVendorRef) != 0 {
        let reference = e.get(barter_menu(e), BarterMenu::pVendorRef);
        if e.vcall(reference, 0x100, &args![]).bool() {
            vendor = e.get(barter_menu(e), BarterMenu::pVendorRef);
        }
    }
    let object = if item != 0 { item_object(e, item) } else { 0 };
    if vendor != 0 {
        let found = item_object(e, item);
        let kind = form_type(e, found);
        match kind {
            0x18 => filtered = vendor_refuses(e, vendor, 2),
            0x19 => filtered = vendor_refuses(e, vendor, 8),
            0x1f | 0x32 | 0x67 => filtered = vendor_refuses(e, vendor, 0x400),
            0x28 | 0x29 => filtered = vendor_refuses(e, vendor, 1),
            0x2e => filtered = true,
            0x31 => {
                filtered = if object != 0 && e.call(GET_FORM_VALUE, &args![object]).i32() > 0 {
                    vendor_refuses(e, vendor, 0x400)
                } else {
                    true
                };
            }
            0x2f => {
                let found = item_object(e, item);
                match e.call(GET_EQUIP_TYPE, &args![found]).u32() {
                    10 => filtered = vendor_refuses(e, vendor, 0x20),
                    11 => filtered = vendor_refuses(e, vendor, 0x40),
                    12 => filtered = vendor_refuses(e, vendor, 0x10),
                    13 => filtered = vendor_refuses(e, vendor, 4),
                    _ => {}
                }
            }
            _ => {}
        }
    }
    let (biped, cast, type_28, type_29) = first_pass_inputs(e, item, object);
    if object == 0 {
        return true;
    }
    if biped != 0 && !e.call(BIPED_IS_PLAYABLE, &args![biped]).bool() {
        return true;
    }
    if e.call(IS_GOLD, &args![object]).bool() {
        return true;
    }
    if cast == 0 || e.call(CAST_TEST, &args![cast]).u32() == 0 {
        return true;
    }
    if type_28 != 0 && !e.call(TYPE_28_TEST, &args![type_28]).bool() {
        return true;
    }
    if type_29 != 0 && !e.call(TYPE_29_TEST, &args![type_29]).bool() {
        return true;
    }
    filtered
}

// Typed from 0072eac0
/// `BarterMenu::RemoveStolenItems` (Xbox PDB, cdecl: the tile, which is not read, and
/// the item; a callback of `007314c0`). With a vendor that is an actor (slot +0x100),
/// every extra data entry of the item that has an owner (`00418660`) is tried on a local
/// `TESObjectREFR` (constructed and destroyed here) given that owner, its global, its rank
/// and the item's object: when the vendor is an owner (`IsAnOwner(vendor, 1)`) the entry
/// goes into a local list (`005ae3d0`). Then for each listed entry the item's count is
/// lowered by the entry's count (`ExtraDataList::GetCount`, 16 bits, sign-extended) and
/// the entry removed from the item's extra list (`00905330` with the node's item slot);
/// the local list is cleared and destroyed.
pub fn barter_menu_remove_stolen_items(e: &mut Engine, _unused_1: u32, item: u32) {
    let mut vendor = 0;
    if e.get(barter_menu(e), BarterMenu::pVendorRef) != 0 {
        let reference = e.get(barter_menu(e), BarterMenu::pVendorRef);
        if e.vcall(reference, 0x100, &args![]).bool() {
            vendor = e.get(barter_menu(e), BarterMenu::pVendorRef);
        }
    }
    // The frame below `EBP`: the list at `EBP - 0x14`, the entry at `EBP - 0x20`, the
    // reference at `EBP - 0x8c` (to `EBP - 0x24`, 0x68 bytes: 0055a2f0 writes +0x64).
    e.with_stack(0x74, |e, frame| {
        let list = frame.addr();
        let entry_local = frame.addr() + 8;
        let reference = frame.addr() + 0xc;
        super::menu_manager::empty_list(e, list);
        let mut node = word_at_0(e, item);
        while walk_item(e, node) != 0 {
            let entry = node_item(e, node);
            e.mem.set_u32(entry_local, entry);
            if vendor != 0 && e.call(EXTRA_OWNER, &args![entry]).u32() != 0 {
                e.call(REFERENCE_CONSTRUCT, &args![reference]);
                let owner = e.call(EXTRA_OWNER, &args![entry]).u32();
                e.call(REFERENCE_SET_OWNER, &args![reference, owner]);
                let global = e.call(EXTRA_GET_GLOBAL, &args![entry]).u32();
                e.call(REFERENCE_SET_GLOBAL, &args![reference, global]);
                let rank = e.call(EXTRA_GET_RANK, &args![entry]).u32();
                e.call(REFERENCE_SET_RANK, &args![reference, rank]);
                let object = item_object(e, item);
                e.call(REFERENCE_SET_OBJECT, &args![reference, object]);
                if e.call(REFERENCE_IS_AN_OWNER, &args![reference, vendor, 1u32])
                    .bool()
                {
                    e.call(LOCAL_LIST_ADD, &args![list, entry_local]);
                }
                e.call(REFERENCE_DESTRUCT, &args![reference]);
            }
            node = next_node(e, node);
        }
        let mut node = list;
        while walk_item(e, node) != 0 {
            let count = item_count(e, item) as i32;
            let entry = node_item(e, node);
            let removed = i32::from(e.call(EXTRA_GET_COUNT, &args![entry]).u16() as i16);
            e.mem.set_u32(
                item.wrapping_add(4),
                super::bits(count.wrapping_sub(removed)),
            );
            let slot = node;
            let extras = word_at_0(e, item);
            e.call(EXTRA_REMOVE, &args![extras, slot]);
            node = next_node(e, node);
        }
        e.call(LIST_CLEAR, &args![list]);
        e.call(LIST_DESTRUCT, &args![list]);
    });
}

/// One side of `GetSortValue`: the item's value times the multiplier (1.0 for objects of
/// type 0x6c and 0x74), changed by the discount (`buying`: a positive discount lowers
/// it, else raises it), passed through the barter entry point (0x11, the player, the
/// object, its address), then `004bd510` with 1.0 when `00408860` of it is above 1.0, else
/// with 0.1. Returns the value as stored.
fn sort_side_value(e: &mut Engine, item: u32, value: u32, multiplier: u32, buying: bool) -> u32 {
    let me = barter_menu(e).addr();
    let found = item_object(e, item);
    let special = form_type(e, found) == 0x6c || {
        let found = item_object(e, item);
        form_type(e, found) == 0x74
    };
    let scale = if special {
        x87_store32(1.0)
    } else {
        x87_quiet_bits(e.mem.u32(me + multiplier))
    };
    let mut value = x87_store32(x87_mul(x87_load32(value), x87_m32(scale)));
    let hundred: f64 = e.global(HUNDRED_DOUBLE);
    let one: f64 = e.global(ONE_DOUBLE);
    if e.get(barter_menu(e), BarterMenu::iDiscount) > 0 {
        let discount = e.get(barter_menu(e), BarterMenu::iDiscount);
        let amount = e.call(ABS_VALUE, &args![discount]).i32();
        let part = x87_div(f64::from(amount), hundred);
        let factor = if buying {
            x87_sub(1.0, part)
        } else {
            x87_add(part, one)
        };
        value = x87_store32(x87_mul(factor, x87_m32(value)));
    } else if e.get(barter_menu(e), BarterMenu::iDiscount) < 0 {
        let discount = e.get(barter_menu(e), BarterMenu::iDiscount);
        let amount = e.call(ABS_VALUE, &args![discount]).i32();
        let part = x87_div(f64::from(amount), hundred);
        let factor = if buying {
            x87_add(part, one)
        } else {
            x87_sub(1.0, part)
        };
        value = x87_store32(x87_mul(factor, x87_m32(value)));
    }
    if buying {
        e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), value);
            let found = item_object(e, item);
            let player = e.global::<u32>(PLAYER);
            e.call(
                HANDLE_ENTRY_POINT,
                &args![0x11u32, player, found, local.addr()],
            );
            value = e.mem.u32(local.addr());
        });
    }
    let checked = e.call(CLAMP_VALUE, &args![x87_quiet_bits(value)]).f64();
    // FCOMP against 1.0; TEST AH,0x41; JNZ: the 1.0 pair only when strictly above.
    let bound = if checked > one {
        x87_store32(1.0)
    } else {
        x87_quiet_bits(e.global::<u32>(TENTH_FLOAT))
    };
    let result = e
        .call(ROUND_PAIR, &args![x87_quiet_bits(value), bound])
        .f64();
    x87_store32(result)
}

// Typed from 0072ed00
/// `BarterMenu::GetSortValue` (Xbox PDB, cdecl: the tile, the item; a `float` in `ST0`):
/// the item's value (`ItemChange::GetItemValue`); -1.0 when it is below 0.0. An item that
/// is on the vendor's side and not selected, or on the player's side and selected (the
/// vendor's list test `007242f0`, `"_IsBarterSelected"`), is valued at the buy price
/// (`fBuyMult`, the barter entry point, then `00404010` with the original value); the
/// others at the sell price (`fSellMult`, no entry point, then `0040ebd0`). The two
/// branches that answer 0.0 cannot be reached (the conditions cover every case) but are
/// kept as the code has them.
pub fn barter_menu_get_sort_value(e: &mut Engine, tile: u32, item: u32) -> f32 {
    let value = e.call(ITEM_GET_VALUE, &args![item]).f64();
    let value = x87_store32(value);
    let original = x87_quiet_bits(value);
    let me = barter_menu(e).addr();
    let vendor_side = typed_call!(
        super::FAMILY,
        0x0072_42f0,
        fn_007242f0(e, Ptr::new(me + 0xd8), tile)
    );
    let selected_trait = e.global::<u32>(IS_BARTER_SELECTED_TRAIT);
    let selected = e.call(TILE_IS_TRUE, &args![tile, selected_trait]).u8() != 0;
    let mut result = x87_store32(0.0);
    // FCOMP against 0.0; TEST AH,5; JP: -1.0 only when the value is below 0.0.
    if x87_load32(value) < e.global::<f64>(ZERO_DOUBLE) {
        result = x87_quiet_bits(e.global::<u32>(MINUS_ONE_FLOAT));
    } else if (vendor_side && !selected) || (!vendor_side && selected) {
        let value = sort_side_value(e, item, value, 0x94, true);
        result = x87_store32(e.call(BUY_PAIR, &args![value, original]).f64());
    } else if (vendor_side && selected) || (!vendor_side && !selected) {
        let value = sort_side_value(e, item, value, 0x98, false);
        result = x87_store32(f64::from(smaller_float(
            f32::from_bits(value),
            f32::from_bits(original),
        )));
    }
    f32::from_bits(x87_quiet_bits(result))
}

// Typed from 0072f070
/// `BarterMenu::SortFunc` (Xbox PDB, cdecl: two list items, each a tile then its data):
/// selected items (`"_IsBarterSelected"`) first (-1 when only the first is, 1 when only
/// the second is), otherwise `00469880` of the two tiles' strings (trait `0xfc4`; the
/// second's read first). The items' data words are read and not used.
pub fn barter_menu_sort_func(e: &mut Engine, first: u32, second: u32) -> i32 {
    let _first_data = e.mem.u32(first.wrapping_add(4));
    let _second_data = e.mem.u32(second.wrapping_add(4));
    let selected = e.global::<u32>(IS_BARTER_SELECTED_TRAIT);
    let first_tile = e.mem.u32(first);
    let first_selected = e.call(TILE_IS_TRUE, &args![first_tile, selected]).u8() != 0;
    let selected = e.global::<u32>(IS_BARTER_SELECTED_TRAIT);
    let second_tile = e.mem.u32(second);
    let second_selected = e.call(TILE_IS_TRUE, &args![second_tile, selected]).u8() != 0;
    if first_selected && !second_selected {
        return -1;
    }
    if !first_selected && second_selected {
        return 1;
    }
    let second_tile = e.mem.u32(second);
    let second_text = e.call(TILE_GET_STRING, &args![second_tile, 0xfc4u32]).u32();
    let first_tile = e.mem.u32(first);
    let first_text = e.call(TILE_GET_STRING, &args![first_tile, 0xfc4u32]).u32();
    e.call(STRING_COMPARE, &args![first_text, second_text])
        .i32()
}

// Typed from 0072f120
/// `BarterMenu::GetTransactItem` (Xbox PDB, `thiscall`, `RET 8`: a list node, an item;
/// `this` is not read): the first item of the list with the same object (`0044ddc0`) and
/// the same first extra data as `item`, or null.
pub fn barter_menu_get_transact_item(
    e: &mut Engine,
    _this: Ptr<BarterMenu>,
    list: u32,
    item: u32,
) -> u32 {
    let mut found = 0;
    let mut node = list;
    while found == 0 && walk_item(e, node) != 0 {
        let candidate = node_item(e, node);
        let object = item_object(e, item);
        if object == item_object(e, candidate) {
            let wanted = first_extra(e, item);
            let extra = first_extra(e, candidate);
            if wanted == extra {
                found = candidate;
            }
        }
        node = next_node(e, node);
    }
    found
}

// Typed from 0072f210
/// `BarterMenu::InitFunc` (Xbox PDB, cdecl: the tile, the item): the count shown is the
/// item's count, less the count of the same item in the buy or sell list (`GetTransactItem`)
/// for an unselected tile, whose `"_NumBartered"` trait gets that transaction count. With
/// more than one, the name trait `0xfc4` reads `"%s (%d)"`. An equipped item
/// (`ItemChange::GetWorn(0)`) on an unselected tile gets `"_IsEquipped"` 1. The value
/// trait (`"_Value"`) reads `"--"` for a value at most 0, `"%.1f"` below 1, else `"%.0f"`
/// (of `GetSortValue`). Then `00707e10` with the item's name and the trait `0xfb0` set to
/// 0.0. A 0x80-byte buffer on the stack.
pub fn barter_menu_init_func(e: &mut Engine, tile: u32, item: u32) {
    let value = typed_call!(
        super::FAMILY,
        0x0072_ed00,
        barter_menu_get_sort_value(e, tile, item)
    )
    .to_bits();
    let value = x87_quiet_bits(value);
    let selected = e.global::<u32>(IS_BARTER_SELECTED_TRAIT);
    let count = if !e.call(TILE_IS_TRUE, &args![tile, selected]).bool() {
        let me = barter_menu(e);
        let mut transact = typed_call!(
            super::FAMILY,
            0x0072_f120,
            barter_menu_get_transact_item(e, me, me.addr() + 0x10c, item)
        );
        if transact == 0 {
            let me = barter_menu(e);
            transact = typed_call!(
                super::FAMILY,
                0x0072_f120,
                barter_menu_get_transact_item(e, me, me.addr() + 0x114, item)
            );
        }
        let traded = if transact != 0 {
            item_count(e, transact) as i32
        } else {
            0
        };
        let count = (item_count(e, item) as i32).wrapping_sub(traded);
        let traded = if transact != 0 {
            item_count(e, transact)
        } else {
            0
        };
        let numbered = e.call(TEXT_TO_TRAIT, &args![NUM_BARTERED_TEXT]).u32();
        e.call(TILE_SET_INT, &args![tile, numbered, traded]);
        count
    } else {
        item_count(e, item) as i32
    };
    // The frame below `EBP`: the buffer is at `EBP - 0x88`.
    e.with_stack(0x80, |e, buffer| {
        let buffer = buffer.addr();
        // `0x72F33D` (JIP LN NVSE's `ConstructItemEntryNameHook`, G82, with the fix row on; JIP's
        // bytes at `0x72F337` load the count shown first): JIP names the entry ("Name+ (count)")
        // and the exe's block is skipped. One load while off.
        let named = e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0
            && e.site(0x0072_f33d, &[tile, item, count as u32]).is_some();
        if !named && count > 1 {
            let name = e.call(ITEM_FULL_NAME, &args![item]).u32();
            e.call(
                FORMAT_TEXT,
                &args![buffer, 0x80u32, NAME_COUNT_FORMAT, name, count],
            );
            set_string(e, tile, 0xfc4, buffer);
        }
        if e.call(ITEM_IS_EQUIPPED, &args![item, 0u32]).bool() {
            let selected = e.global::<u32>(IS_BARTER_SELECTED_TRAIT);
            if !e.call(TILE_IS_TRUE, &args![tile, selected]).bool() {
                let equipped = e
                    .call(ADD_USER_TRAIT, &args![IS_EQUIPPED_TEXT, 0xffff_ffffu32])
                    .u32();
                e.call(TILE_SET_INT, &args![tile, equipped, 1u32]);
            }
        }
        let zero: f64 = e.global(ZERO_DOUBLE);
        let one: f64 = e.global(ONE_DOUBLE);
        let shown = x87_load32(value);
        // FCOMP against 0.0; TEST AH,0x41; JP: "--" for a value at most 0.0 (not NaN).
        if shown <= zero {
            e.call(COPY_TEXT, &args![buffer, 0x80u32, NO_VALUE_TEXT]);
        } else {
            let bits = shown.to_bits();
            // TEST AH,0x41 then TEST AH,5: one decimal only above 0.0 and below 1.0.
            let format = if shown > zero && shown < one {
                ONE_DECIMAL_FORMAT
            } else {
                NO_DECIMAL_FORMAT
            };
            e.call(
                FORMAT_TEXT,
                &args![
                    buffer,
                    0x80u32,
                    format,
                    super::low_dword(bits),
                    super::low_dword(bits >> 32)
                ],
            );
        }
        let value_trait = e.global::<u32>(VALUE_TRAIT);
        set_string(e, tile, value_trait, buffer);
    });
    let name = e.call(ITEM_FULL_NAME, &args![item]).u32();
    e.call(TILE_SET_ITEM, &args![tile, name]);
    e.call(
        TILE_SET_FLOAT,
        &args![tile, 0xfb0u32, x87_store32(0.0), 1u32],
    );
}

// Typed from 0072f4b0
/// `BarterMenu::DoGamepad` (Xbox PDB, `RET 8`; the second word is not read): only while
/// the barter menu is on top (`Interface::IsTopMenuID(0x41d)`). Buttons 3 and 4 switch
/// the current side's filter tab (slot +0xc with 2 or 4 on the player's side, 7 or 9 on
/// the vendor's, after saving that list's state) and restore the list state without
/// focus; 0xd and 0xe enter the player's or the vendor's side when that list is not yet
/// enabled and has items (saving the other list's state, slot +0x10 with 0 or 1, then
/// restoring with focus). Returns whether it handled the button (jump tables
/// `0072f658`, `0072f668`).
pub fn barter_menu_do_gamepad(
    e: &mut Engine,
    this: Ptr<BarterMenu>,
    button: i32,
    _unused_2: u32,
) -> bool {
    let base = this.addr();
    let mut handled = false;
    if !e.call(MENU_IS_TOP, &args![BARTER_MENU_CLASS]).bool() {
        return handled;
    }
    match button {
        3 | 4 => {
            let forward = u32::from(button != 4);
            if e.get(this, BarterMenu::plbCurrListbox) == base + 0xa8 {
                e.call(LIST_SAVE_STATE, &args![base + 0xa8]);
                e.vcall(base, 0xc, &args![forward * 2 + 2, 0u32]);
                typed_call!(
                    super::FAMILY,
                    0x0073_1360,
                    list_box_item_change_restore_list_state(e, Ptr::new(base + 0xa8), 0)
                );
            } else {
                e.call(LIST_SAVE_STATE, &args![base + 0xd8]);
                e.vcall(base, 0xc, &args![forward * 2 + 7, 0u32]);
                typed_call!(
                    super::FAMILY,
                    0x0073_1360,
                    list_box_item_change_restore_list_state(e, Ptr::new(base + 0xd8), 0)
                );
            }
            handled = true;
        }
        0xd | 0xe => {
            let (list, other, side) = if button == 0xd {
                (0xa8u32, 0xd8u32, 0u32)
            } else {
                (0xd8, 0xa8, 1)
            };
            if !typed_call!(
                super::FAMILY,
                0x0073_0e20,
                list_box_item_change_is_enabled(e, Ptr::new(base + list))
            ) && e.call(LIST_ITEM_COUNT, &args![base + list]).u32() != 0
            {
                e.call(LIST_SAVE_STATE, &args![base + other]);
                e.vcall(base, 0x10, &args![side, 0u32]);
                typed_call!(
                    super::FAMILY,
                    0x0073_1360,
                    list_box_item_change_restore_list_state(e, Ptr::new(base + list), 1)
                );
                handled = true;
            }
        }
        _ => {}
    }
    handled
}

// Typed from 0072f680
/// `BarterMenu::DoWheelMove` (Xbox PDB, `RET 8`; the second word is not read): on tile 3
/// or 8 (a side's filter tab) clicks the side's back tab (2 or 7) when the interface
/// manager's wheel direction (`0070ec70`) is negative, else its forward tab (4 or 9).
pub fn barter_menu_do_wheel_move(e: &mut Engine, this: Ptr<BarterMenu>, id: i32, _unused_2: u32) {
    if id != 3 && id != 8 {
        return;
    }
    let manager = in_place::manager(e);
    let back = if id != 3 { 5u32 } else { 0 };
    if e.call(WHEEL_DIRECTION, &args![manager]).i32() < 0 {
        e.vcall(this.addr(), 0xc, &args![back + 2, 0u32]);
    } else {
        e.vcall(this.addr(), 0xc, &args![back + 4, 0u32]);
    }
}

// Typed from 0072f6f0
/// `BarterMenu::ItemSelectCallback` (Xbox PDB, cdecl: the count; also the quantity
/// menu's callback). With a count, a current item and its tile in the current list
/// (`GetTileFor`), adds `GetSortValue * count` (negated on the vendor's side) to
/// `fTransactionAmount`, tells the player (`008aded0` with the object, whether the
/// vendor's list is current, 0), removes the item from the transaction when its tile is
/// selected (`RemoveTransactItem`), else adds it (`AddTransactItem`), and refreshes the
/// lists for its object (`0072dc30`). Unless both transaction lists are empty
/// (`008256d0`; then the amount and the trade button are hidden), shows the amount: the
/// arrow (`"_ArrowDirection"` of the menu tile: 2 when the amount is above 0, else 1),
/// `"%d"` of `0072fa60(004a8f20(int amount, iVendorCaps))` in `pTiles[0xc]`'s `"_Value"`
/// (made visible, trait `0xfa3`), the trade button's trait `0xfaf` (`pTiles[0xd]`) and
/// the amount's alpha (trait `0xfa9`: 255 when affordable and not above the vendor's
/// caps, 64 otherwise). Affordable: an amount above 0, or one at most 0 whose negation is
/// at most the player's caps. A 0x10-byte buffer on the stack.
pub fn barter_menu_item_select_callback(e: &mut Engine, count: i32) {
    let me = barter_menu(e);
    let current = e.get(me, BarterMenu::plbCurrListbox);
    let tile = e
        .call(LIST_GET_TILE_FOR, &args![current, BARTER_CURRENT_ITEM])
        .u32();
    if count == 0 || e.global::<u32>(BARTER_CURRENT_ITEM) == 0 || tile == 0 {
        return;
    }
    let item = e.global::<u32>(BARTER_CURRENT_ITEM);
    let value = typed_call!(
        super::FAMILY,
        0x0072_ed00,
        barter_menu_get_sort_value(e, tile, item)
    );
    let me = barter_menu(e);
    let sign = if e.get(me, BarterMenu::plbCurrListbox) == me.addr() + 0xa8 {
        1
    } else {
        -1
    };
    let amount = x87_mul(x87_load32(value.to_bits()), f64::from(sign));
    let amount = x87_mul(amount, f64::from(count));
    let amount = x87_add(amount, x87_m32(e.mem.u32(me.addr() + 0x84)));
    e.set(
        barter_menu(e),
        BarterMenu::fTransactionAmount,
        f32::from_bits(x87_store32(amount)),
    );
    let me = barter_menu(e);
    let vendor_side = u32::from(e.get(me, BarterMenu::plbCurrListbox) == me.addr() + 0xd8);
    let item = e.global::<u32>(BARTER_CURRENT_ITEM);
    let object = item_object(e, item);
    let player = e.global::<u32>(PLAYER);
    e.call(PLAYER_BARTER, &args![player, object, vendor_side, 0u32]);
    let selected = e.global::<u32>(IS_BARTER_SELECTED_TRAIT);
    if e.call(TILE_IS_TRUE, &args![tile, selected]).bool() {
        let me = barter_menu(e);
        typed_call!(
            super::FAMILY,
            0x0072_fc30,
            barter_menu_remove_transact_item(e, me, count)
        );
    } else {
        let me = barter_menu(e);
        typed_call!(
            super::FAMILY,
            0x0072_faa0,
            barter_menu_add_transact_item(e, me, count)
        );
    }
    let item = e.global::<u32>(BARTER_CURRENT_ITEM);
    let object = item_object(e, item);
    let me = barter_menu(e);
    typed_call!(super::FAMILY, 0x0072_dc30, fn_0072dc30(e, me, object));
    let me = barter_menu(e).addr();
    let empty = list_empty(e, me + 0x10c) && {
        let me = barter_menu(e).addr();
        list_empty(e, me + 0x114)
    };
    let amount_tile = |e: &Engine| barter_tile(e, barter_menu(e), 0xc);
    let trade_tile = |e: &Engine| barter_tile(e, barter_menu(e), 0xd);
    if empty {
        let tile = trade_tile(e);
        e.call(TILE_SET_INT, &args![tile, 0xfafu32, 0u32]);
        let tile = amount_tile(e);
        e.call(TILE_SET_INT, &args![tile, 0xfa3u32, 0u32]);
        return;
    }
    let amount_bits = e.mem.u32(barter_menu(e).addr() + 0x84);
    let rounded = e
        .call(ROUND_VALUE, &args![x87_quiet_bits(amount_bits)])
        .f64();
    let whole = e.call(FLOAT_TO_INT, &args![x87_store32(rounded)]).i32();
    let zero: f64 = e.global(ZERO_DOUBLE);
    let amount = |e: &Engine| x87_load32(e.mem.u32(barter_menu(e).addr() + 0x84));
    // FCOMP against 0.0; TEST AH,0x41; JNZ: 2 only when the amount is above 0.0.
    let arrow = if amount(e) > zero { 2u32 } else { 1 };
    let which = e.global::<u32>(ARROW_DIRECTION_TRAIT);
    let me = barter_menu(e).addr();
    let menu_tile = next_node(e, me);
    e.call(TILE_SET_INT, &args![menu_tile, which, arrow]);
    let vendor_caps = e.get(barter_menu(e), BarterMenu::iVendorCaps);
    let bounded = smaller(super::bits(whole), super::bits(vendor_caps));
    let shown = typed_call!(super::FAMILY, 0x0072_fa60, fn_0072fa60(e, bounded));
    // The frame below `EBP`: the buffer is at `EBP - 0x18`.
    e.with_stack(0x10, |e, buffer| {
        let buffer = buffer.addr();
        e.call(FORMAT_TEXT, &args![buffer, 0x10u32, INTEGER_FORMAT, shown]);
        let value_trait = e.global::<u32>(VALUE_TRAIT);
        let tile = amount_tile(e);
        set_string(e, tile, value_trait, buffer);
    });
    let tile = amount_tile(e);
    e.call(TILE_SET_INT, &args![tile, 0xfa3u32, 1u32]);
    let player_caps = |e: &Engine| f64::from(e.get(barter_menu(e), BarterMenu::iPlayerCaps));
    // TEST AH,0x41; JZ: above 0.0 is affordable; else (TEST AH,0x41; JP) NaN is not, and
    // the negated amount must not be above the player's caps (FCOMPP, TEST AH,0x41; JP).
    let affordable = amount(e) > zero || (amount(e) <= zero && -amount(e) <= player_caps(e));
    let dim: u32 = e.global(DIM_ALPHA);
    if affordable {
        let tile = trade_tile(e);
        e.call(TILE_SET_INT, &args![tile, 0xfafu32, 1u32]);
        let vendor_caps = f64::from(e.get(barter_menu(e), BarterMenu::iVendorCaps));
        // Both TEST AH,0x41; JNZ: dimmed only when the amount is above 0.0 and above the
        // vendor's caps.
        let alpha = if amount(e) > zero && amount(e) > vendor_caps {
            dim
        } else {
            e.global(FULL_ALPHA)
        };
        let tile = amount_tile(e);
        e.call(
            TILE_SET_FLOAT,
            &args![tile, 0xfa9u32, x87_quiet_bits(alpha), 1u32],
        );
    } else {
        let tile = trade_tile(e);
        e.call(TILE_SET_INT, &args![tile, 0xfafu32, 0u32]);
        let tile = amount_tile(e);
        e.call(
            TILE_SET_FLOAT,
            &args![tile, 0xfa9u32, x87_quiet_bits(dim), 1u32],
        );
    }
}

/// The transaction list the current side adds to (`ItemsToSell` from the player's
/// list, `ItemsToBuy` from the vendor's) or removes from (the other one).
fn transaction_list(e: &Engine, this: Ptr<BarterMenu>, adding: bool) -> u32 {
    let base = this.addr();
    let player_side = e.get(this, BarterMenu::plbCurrListbox) == base + 0xa8;
    if player_side == adding {
        base + 0x114
    } else {
        base + 0x10c
    }
}

// Typed from 0072faa0
/// `BarterMenu::AddTransactItem` (Xbox PDB, `RET 4`: the count): in the transaction
/// list of the current side (`ItemsToSell` for the player's list, else `ItemsToBuy`),
/// adds the count to the current item's entry (`GetTransactItem`, `006ecd40`); without
/// one, makes a new `ItemChange` of the item's object and the count (`operator new(0xc)`,
/// `004bc550`), gives it the item's first extra data (`005ae3d0`, through a local) and
/// adds it to the list (`00905820`, through a local). The entry's own first extra data
/// is read and not used.
pub fn barter_menu_add_transact_item(e: &mut Engine, this: Ptr<BarterMenu>, count: i32) {
    let list = transaction_list(e, this, true);
    let item = e.global::<u32>(BARTER_CURRENT_ITEM);
    let entry = typed_call!(
        super::FAMILY,
        0x0072_f120,
        barter_menu_get_transact_item(e, this, list, item)
    );
    let _entry_extra = if entry != 0 { first_extra(e, entry) } else { 0 };
    if entry != 0 {
        let total = (item_count(e, entry) as i32).wrapping_add(count);
        e.mem.set_u32(entry.wrapping_add(4), super::bits(total));
        return;
    }
    let item = e.global::<u32>(BARTER_CURRENT_ITEM);
    let extra = if item != 0 { first_extra(e, item) } else { 0 };
    // The frame below `EBP`: the new entry at `EBP - 0x18`, the extra data at `EBP - 0x1c`.
    e.with_stack(8, |e, locals| {
        let entry_local = locals.addr();
        let extra_local = locals.addr() + 4;
        e.mem.set_u32(extra_local, extra);
        let block = e.call(OPERATOR_NEW, &args![0xcu32]).u32();
        let change = if block != 0 {
            let item = e.global::<u32>(BARTER_CURRENT_ITEM);
            let object = item_object(e, item);
            e.call(ITEM_CHANGE_CONSTRUCT, &args![block, object, count])
                .u32()
        } else {
            0
        };
        e.mem.set_u32(entry_local, change);
        if e.mem.u32(extra_local) != 0 {
            let change = e.mem.u32(entry_local);
            let extras = word_at_0(e, change);
            e.call(LOCAL_LIST_ADD, &args![extras, extra_local]);
        }
        e.call(LIST_APPEND, &args![list, entry_local]);
    });
}

// Typed from 0072fc30
/// `BarterMenu::RemoveTransactItem` (Xbox PDB, `RET 4`: the count): in the transaction
/// list the current side's items came from (`ItemsToBuy` for the player's list, else
/// `ItemsToSell`), lowers the current item's entry by the count (`006ecd40`), or when
/// nothing would remain removes it from the list (`00905330`, through a local) and
/// deletes it (`004459e0` with 1). The entry's first extra data is read and not used; the
/// entry is not checked for null.
pub fn barter_menu_remove_transact_item(e: &mut Engine, this: Ptr<BarterMenu>, count: i32) {
    let list = transaction_list(e, this, false);
    let item = e.global::<u32>(BARTER_CURRENT_ITEM);
    let entry = typed_call!(
        super::FAMILY,
        0x0072_f120,
        barter_menu_get_transact_item(e, this, list, item)
    );
    let _entry_extra = first_extra(e, entry);
    let left = (item_count(e, entry) as i32).wrapping_sub(count);
    if left > 0 {
        let left = (item_count(e, entry) as i32).wrapping_sub(count);
        e.mem.set_u32(entry.wrapping_add(4), super::bits(left));
        return;
    }
    // The frame below `EBP`: the entry at `EBP - 0xc`.
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), entry);
        e.call(EXTRA_REMOVE, &args![list, local]);
        let entry = e.mem.u32(local.addr());
        if entry != 0 {
            e.call(ITEM_DATA_DELETE, &args![entry, 1u32]);
        }
    });
}

/// Plays a sound by name (`BSAudio::GetSoundHandleByName(QInstance(), handle, name,
/// 0x101)`) and destroys the handle (`00483710`). The 0 pushed first (00730061 /
/// 00730109) is not popped by 00ad7550 (`RET 0xc`, past the no-argument getter
/// 00453a70); it is the word `BSSoundHandle::Play` (00ad8830, `RET 4`) reads.
fn play_transaction_sound(e: &mut Engine, name: u32) {
    // The handle at `EBP - 0x5c` (or `- 0x68`), 0xc bytes.
    e.with_stack(0xc, |e, handle| {
        let audio = e.mem.u32(0x011f_6d98);
        let sound = e
            .call(AUDIO_SOUND_BY_NAME, &args![audio, handle, name, 0x101u32])
            .u32();
        e.call(SOUND_HANDLE_PLAY, &args![sound, 0u32]);
    });
}

// Typed from 0072fd10
/// `BarterMenu::CompleteTransaction` (Xbox PDB). The buyer is the vendor's merchant
/// container (`ExtraDataList::GetMerchantContainer` of `005d43c0(vendor)`) or the vendor;
/// the player's current weapon comes from the player's process (slot +0x14c). Each item
/// to buy: its first extra data gets `Script::SetActionFlag(vendor, extra, 0x4000)`, it
/// leaves the barter container (`RemoveItemBarterContainer(item, count, vendor)`) and is
/// deleted. Each item to sell: the same flag with the player, the player's slot +0x17c
/// (object, extra, count, 0, 0, buyer, 0, 0, 1, 0) moves it, and it is deleted. Hides
/// the trade button (`0xfaf`) and the amount (`0xfa3`), counts the caps (misc stat 0x27
/// with the absolute amount); a positive amount takes the caps from the vendor
/// (`RemoveItemBarterContainer` of a local `ItemChange` of the caps form
/// `004839c0(0xf)`, bounded by the vendor's caps) and plays `"ITMBottlecapsUp"`; a
/// negative one removes the gold from the player (`InventoryChanges::RemoveGold(player,
/// -amount, buyer)`) and plays `"ITMBottlecapsDown"`. Clears the amount and both
/// transaction lists, sets `bItemsTraded`, and when the player no longer has the weapon
/// (`InventoryChanges::GetObjectCount` 0) tells the process (slot +0x168 with 0).
pub fn barter_menu_complete_transaction(e: &mut Engine, this: Ptr<BarterMenu>) {
    let base = this.addr();
    // The frame's saved security cookie (pushed at 0072fd2e, the frame's stack
    // top); the frame's `EBP` is modelled by the block below.
    e.with_stack(0xa0, |e, frame| {
        let ebp = frame.addr() + 0xa0;
        let cookie = e.global::<u32>(SECURITY_COOKIE) ^ ebp;
        e.mem.set_u32(ebp - 0x9c, cookie);
        complete_transaction_body(e, this, base);
    });
}

/// The body of [`barter_menu_complete_transaction`].
fn complete_transaction_body(e: &mut Engine, this: Ptr<BarterMenu>, base: u32) {
    let vendor = e.get(this, BarterMenu::pVendorRef);
    let extras = e.call(EXTRA_LIST, &args![vendor]).u32();
    let buyer = if e.call(GET_MERCHANT_CONTAINER, &args![extras]).u32() != 0 {
        let vendor = e.get(this, BarterMenu::pVendorRef);
        let extras = e.call(EXTRA_LIST, &args![vendor]).u32();
        e.call(GET_MERCHANT_CONTAINER, &args![extras]).u32()
    } else {
        e.get(this, BarterMenu::pVendorRef)
    };
    let player = e.global::<u32>(PLAYER);
    let process = actor_process(e, player);
    let weapon = e.vcall(process, 0x14c, &args![]).u32();
    let mut node = base + 0x10c;
    while walk_item(e, node) != 0 {
        let item = node_item(e, node);
        let extra = first_extra(e, item);
        if extra != 0 {
            let vendor = e.get(this, BarterMenu::pVendorRef);
            {
                // JIP LN NVSE's MarkScriptEvent reads this call's caller's first stack word. This
                // function takes none (`thiscall`), so JIP reads the word above its return address:
                // `DoClick`'s saved ESI (its only push before the call, 0072d776; the call 0072d920).
                // `DoClick` runs only through the menu's click slot (+0xc), from the interface
                // manager's mouse clicks (0070d36c, 0070e3ce), gamepad (0070f6e0) and focus step
                // (00715860). Up that chain ESI is written only with the rendered menu or the Pip-Boy
                // manager (the manager's +0x16c / +0x174: 0070d69d, and the main loop 0086e71b) or
                // is the caller's own. A menu object (vtables 0107841c, 010780ac) fails JIP's
                // IsValidReference and is no form in its disabled-events map, so JIP takes the plain
                // path, as it does for 0: 0 is handed on.
                let _caller = e.mark_caller_word(engine_core::extend::Hook::MarkScriptEvent, 0);
                e.call(SET_ACTION_FLAG, &args![vendor, extra, 0x4000u32]);
            }
        }
        let vendor = e.get(this, BarterMenu::pVendorRef);
        // The seam at the count's read (`0x0072FE3E`, ADR-0016): the script extender's OnSell,
        // the vendor selling the entry's item.
        e.site(0x0072_fe3e, &[item, vendor]);
        let count = item_count(e, item);
        let handler = e.global::<u32>(DATA_HANDLER);
        e.call(
            REMOVE_ITEM_BARTER_CONTAINER,
            &args![handler, item, count, vendor],
        );
        if item != 0 {
            e.call(ITEM_DATA_DELETE, &args![item, 1u32]);
        }
        node = next_node(e, node);
    }
    let mut node = base + 0x114;
    while walk_item(e, node) != 0 {
        let item = node_item(e, node);
        let extra = first_extra(e, item);
        if extra != 0 {
            let player = e.global::<u32>(PLAYER);
            {
                // JIP LN NVSE's MarkScriptEvent reads `DoClick`'s saved ESI here too, a menu object
                // or the caller's own word, never a reference (see the buying loop): 0 is handed on.
                let _caller = e.mark_caller_word(engine_core::extend::Hook::MarkScriptEvent, 0);
                e.call(SET_ACTION_FLAG, &args![player, extra, 0x4000u32]);
            }
        }
        // The seam at the count's read (`0x0072FF20`, ADR-0016): the script extender's OnSell,
        // the player selling the entry's item.
        let player = e.global::<u32>(PLAYER);
        e.site(0x0072_ff20, &[item, player]);
        let count = item_count(e, item);
        let object = item_object(e, item);
        let player = e.global::<u32>(PLAYER);
        e.vcall(
            player,
            0x17c,
            &args![object, extra, count, 0u32, 0u32, buyer, 0u32, 0u32, 1u32, 0u32],
        );
        if item != 0 {
            e.call(ITEM_DATA_DELETE, &args![item, 1u32]);
        }
        node = next_node(e, node);
    }
    let trade = barter_tile(e, barter_menu(e), 0xd);
    e.call(TILE_SET_INT, &args![trade, 0xfafu32, 0u32]);
    let amount_tile = barter_tile(e, barter_menu(e), 0xc);
    e.call(TILE_SET_INT, &args![amount_tile, 0xfa3u32, 0u32]);
    let amount_bits = e.mem.u32(base + 0x84);
    let rounded = e
        .call(ROUND_VALUE, &args![x87_quiet_bits(amount_bits)])
        .f64();
    let whole = e.call(FLOAT_TO_INT, &args![x87_store32(rounded)]).i32();
    let size = e.call(ABS_VALUE, &args![whole]).u32();
    e.call(MISC_STAT_MOD_VAL, &args![0x27u32, size]);
    let zero: f64 = e.global(ZERO_DOUBLE);
    let amount = x87_load32(e.mem.u32(base + 0x84));
    // FCOMP against 0.0: TEST AH,0x41; JNZ, then TEST AH,5; JP.
    if amount > zero {
        // The local `ItemChange` at `EBP - 0x40`.
        e.with_stack(0xc, |e, change| {
            let caps = e.call(CAPS_FORM, &args![0xfu32]).u32();
            e.call(ITEM_CHANGE_CONSTRUCT, &args![change, caps, 0u32]);
            let inventory = e.call(GET_INVENTORY_CHANGES, &args![buyer]).u32();
            if inventory != 0 {
                let vendor = e.get(this, BarterMenu::pVendorRef);
                let vendor_caps = e.get(this, BarterMenu::iVendorCaps);
                let bounded = super::bits(smaller(super::bits(whole), super::bits(vendor_caps)));
                let handler = e.global::<u32>(DATA_HANDLER);
                // `0x73005C` (JIP LN NVSE's `BarterSellFixHook`, G64, with the fix row on): JIP's
                // `FixVendorCaps(handler, inventory)` runs before the call (a buyer's caps over
                // 32,767 split into stacks); the answer is not used. One load while off.
                if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
                    e.site(0x0073_005c, &[handler, inventory]);
                }
                e.call(
                    REMOVE_ITEM_BARTER_CONTAINER,
                    &args![handler, change, bounded, vendor],
                );
            }
            play_transaction_sound(e, CAPS_UP_SOUND);
            e.call(ITEM_CHANGE_DESTRUCT, &args![change]);
        });
    } else if amount < zero {
        let player = e.global::<u32>(PLAYER);
        let inventory = e.call(GET_INVENTORY_CHANGES, &args![player]).u32();
        if inventory != 0 {
            let player = e.global::<u32>(PLAYER);
            e.call(
                INVENTORY_REMOVE_GOLD,
                &args![inventory, player, whole.wrapping_neg(), buyer],
            );
        }
        play_transaction_sound(e, CAPS_DOWN_SOUND);
    }
    e.set(barter_menu(e), BarterMenu::fTransactionAmount, 0.0);
    e.call(LIST_CLEAR, &args![base + 0x10c]);
    e.call(LIST_CLEAR, &args![base + 0x114]);
    e.set(this, BarterMenu::bItemsTraded, 1);
    if weapon != 0 {
        let object = item_object(e, weapon);
        let player = e.global::<u32>(PLAYER);
        let inventory = e.call(GET_INVENTORY_CHANGES, &args![player]).u32();
        if e.call(GET_OBJECT_COUNT, &args![inventory, object]).u32() == 0 {
            let player = e.global::<u32>(PLAYER);
            let process = actor_process(e, player);
            e.vcall(process, 0x168, &args![0u32]);
        }
    }
}

// Typed from 007301f0
/// `BarterMenu::SetFilterModeTitle` (Xbox PDB, `RET 4`: the tab tile): the title of the
/// side's filter mode (`ePlayerFilterMode` for `pTiles[3]`, else `eVendorFilterMode`;
/// jump table `00730478`): mode 0 is the player label setting (`011d4378`) on the
/// player's tab or the vendor's name (`0055d520`), modes 1-5 the settings `011d29b8`,
/// `011d4d50`, `011d40b4`, `011d2acc`, `011d4918`. Copied into a 0x104-byte buffer
/// (`00406d30`) and, except for the vendor's name, upper-cased (`00730490`) unless the
/// language setting (`011c3cb4`) differs from `"ENGLISH"` (`00408b20`). The tile's string
/// trait `0xfc4` gets the buffer (left as the stack held it for a mode above 5).
pub fn barter_menu_set_filter_mode_title(e: &mut Engine, this: Ptr<BarterMenu>, tile: u32) {
    let base = this.addr();
    let mode = if tile == e.mem.u32(base + 0x34) {
        e.get(this, BarterMenu::ePlayerFilterMode)
    } else {
        e.get(this, BarterMenu::eVendorFilterMode)
    };
    let language = in_place::setting_text(e, LANGUAGE_SETTING);
    let foreign = e.call(COMPARE_NAME, &args![language, ENGLISH_TEXT]).u32() != 0;
    // The frame below `EBP`: the buffer is at `EBP - 0x110`.
    e.with_stack(0x104, |e, buffer| {
        let buffer = buffer.addr();
        let copy_setting = |e: &mut Engine, setting: u32| {
            let text = in_place::setting_text(e, setting);
            e.call(COPY_TEXT, &args![buffer, 0x104u32, text]);
            if !foreign {
                typed_call!(super::FAMILY, 0x0073_0490, fn_00730490(e, buffer, 0x104));
            }
        };
        match mode {
            0 => {
                if tile == e.mem.u32(base + 0x34) {
                    copy_setting(e, 0x011d_4378);
                } else {
                    let vendor = e.get(this, BarterMenu::pVendorRef);
                    let name = e.call(REFERENCE_NAME, &args![vendor]).u32();
                    e.call(COPY_TEXT, &args![buffer, 0x104u32, name]);
                }
            }
            1 => copy_setting(e, 0x011d_29b8),
            2 => copy_setting(e, 0x011d_4d50),
            3 => copy_setting(e, 0x011d_40b4),
            4 => copy_setting(e, 0x011d_2acc),
            5 => copy_setting(e, 0x011d_4918),
            _ => {}
        }
        set_string(e, tile, 0xfc4, buffer);
    });
}

// Typed from 007304b0
/// `BarterMenu::FilterModeFunc` (Xbox PDB, cdecl: the item): the item's tile in the
/// player's list (`GetTileFor` with the address of the argument) or else the vendor's,
/// and that side's filter mode (jump table `00730678`): mode 1 keeps type 0x28, 2 types
/// 0x18 and 0x1a, 3 types 0x1d, 0x2f and 0x19, 4 filters out the types 0x28, 0x18, 0x1a,
/// 0x1d, 0x2f, 0x29, 0x19, 0x6c, 0x73 and 0x74, 5 keeps type 0x29; other modes keep
/// everything. A kept item on a tile is still filtered out when its count less the tile's
/// `"_NumBartered"` is at most 0.0. True means filtered out. An `overridable.tsv` row.
pub fn barter_menu_filter_mode_func(e: &mut Engine, item: u32) -> bool {
    // The argument's own stack slot, whose address the code passes on.
    e.with_stack(4, |e, argument| {
        let argument = argument.addr();
        e.mem.set_u32(argument, item);
        let mut filtered = false;
        let object = item_object(e, item);
        let kind = form_type(e, object);
        let me = barter_menu(e).addr();
        let mut tile = e.call(LIST_GET_TILE_FOR, &args![me + 0xa8, argument]).u32();
        let mode = if tile != 0 {
            e.get(barter_menu(e), BarterMenu::ePlayerFilterMode)
        } else {
            let me = barter_menu(e).addr();
            tile = e.call(LIST_GET_TILE_FOR, &args![me + 0xd8, argument]).u32();
            e.get(barter_menu(e), BarterMenu::eVendorFilterMode)
        };
        match mode {
            1 => filtered = kind != 0x28,
            2 => filtered = kind != 0x18 && kind != 0x1a,
            3 => filtered = kind != 0x1d && kind != 0x2f && kind != 0x19,
            4 => {
                filtered = matches!(
                    kind,
                    0x28 | 0x18 | 0x1a | 0x1d | 0x2f | 0x29 | 0x19 | 0x6c | 0x73 | 0x74
                );
            }
            5 => filtered = kind != 0x29,
            _ => {}
        }
        if tile != 0 && !filtered {
            let item = e.mem.u32(argument);
            let count = item_count(e, item) as i32;
            let count = f64::from(count);
            let numbered = e.call(TEXT_TO_TRAIT, &args![NUM_BARTERED_TEXT]).u32();
            let bartered = e.call(TILE_GET_FLOAT, &args![tile, numbered]).f64();
            let left = x87_sub(count, bartered);
            // FCOMP against 0.0; TEST AH,0x41; JNP: filtered when at most 0.0 (not NaN).
            filtered = left <= e.global::<f64>(ZERO_DOUBLE);
        }
        filtered
    })
}

// Typed from 00730690
/// Unnamed (cdecl, a `bool`): with true, refreshes the open barter menu's lists
/// (`0072dc30` with 0) and clears the refresh request byte at `011d8fc0`; with false,
/// sets it (the next `DoIdle` refreshes).
pub fn fn_00730690(e: &mut Engine, now: u8) {
    if now != 0 {
        if barter_menu(e).addr() != 0 {
            let me = barter_menu(e);
            typed_call!(super::FAMILY, 0x0072_dc30, fn_0072dc30(e, me, 0));
        }
        e.set_global(REFRESH_REQUESTED, 0u8);
    } else {
        e.set_global(REFRESH_REQUESTED, 1u8);
    }
}

// Typed from 007306d0
/// `BarterMenu::DoIdle` (Xbox PDB): runs a requested refresh (`00730690(1)` when the
/// byte at `011d8fc0` is 1); while the byte at `0119fdb0` is set, shows the current
/// item's stats (`00719790`, cdecl): for an object of type 0x28 with `pTiles[0xe]`,
/// `pTiles[0xf]` and `pTiles[0x10]`; for type 0x18 with `pTiles[0x11]` when
/// `004be060` of the object is not 0.0 and `pTiles[0x12]` when `004be180` of it is not
/// 0.0 (each else none), then the item and 0.
pub fn barter_menu_do_idle(e: &mut Engine, this: Ptr<BarterMenu>) {
    let base = this.addr();
    if e.global::<u8>(REFRESH_REQUESTED) == 1 {
        typed_call!(super::FAMILY, 0x0073_0690, fn_00730690(e, 1));
    }
    if e.global::<u8>(ITEM_ENTERED) == 0 {
        return;
    }
    let item_kind = |e: &mut Engine| {
        let item = e.global::<u32>(BARTER_CURRENT_ITEM);
        let object = item_object(e, item);
        form_type(e, object)
    };
    if e.global::<u32>(BARTER_CURRENT_ITEM) != 0 && item_kind(e) == 0x28 {
        let item = e.global::<u32>(BARTER_CURRENT_ITEM);
        let tiles = [0x60u32, 0x64, 0x68].map(|offset| e.mem.u32(base + offset));
        e.call(
            SHOW_ITEM_STATS,
            &args![tiles[0], tiles[1], tiles[2], item, 0u32],
        );
        return;
    }
    if e.global::<u32>(BARTER_CURRENT_ITEM) == 0 || item_kind(e) != 0x18 {
        return;
    }
    let zero: f64 = e.global(ZERO_DOUBLE);
    let stat_shown = |e: &mut Engine, getter: u32| {
        if e.global::<u32>(BARTER_CURRENT_ITEM) == 0 {
            return false;
        }
        let item = e.global::<u32>(BARTER_CURRENT_ITEM);
        let object = item_object(e, item);
        let value = e.call(getter, &args![object]).f64();
        // FCOMP against 0.0; TEST AH,0x44; JNP: none only when equal.
        value != zero
    };
    let has_dt = stat_shown(e, STAT_DT);
    let second = if has_dt { e.mem.u32(base + 0x70) } else { 0 };
    let first = if stat_shown(e, STAT_DR) {
        e.mem.u32(base + 0x6c)
    } else {
        0
    };
    let item = e.global::<u32>(BARTER_CURRENT_ITEM);
    e.call(SHOW_ITEM_STATS, &args![first, second, 0u32, item, 0u32]);
}

/// Whether a tile's `"_enabled"` trait (looked up by `Tile::AddUserTrait` each time) is
/// true.
fn tile_enabled(e: &mut Engine, tile: u32) -> bool {
    let enabled = e
        .call(ADD_USER_TRAIT, &args![ENABLED_TEXT, 0xffff_ffffu32])
        .u32();
    e.call(TILE_IS_TRUE, &args![tile, enabled]).bool()
}

/// The page step of `GetHighlightTarget`: 0 without a container; otherwise the
/// container's trait `0xfb0` (negated for a page up, `FCHS`) divided (`FDIVR`) by its
/// `"_scroll_delta"`, stored as a `float`, passed with 1.0 to `004bd510` and truncated
/// (`_ftol2`).
fn page_step(e: &mut Engine, this: Ptr<ListBox>, up: bool) -> i32 {
    if e.get(this, ListBox::pContainerRect) == 0 {
        return 0;
    }
    let container = e.get(this, ListBox::pContainerRect);
    let extent = e.call(TILE_GET_FLOAT, &args![container, 0xfb0u32]).f64();
    let numerator = if up { -extent } else { extent };
    let scroll_delta = e.call(TEXT_TO_TRAIT, &args![SCROLL_DELTA_TEXT]).u32();
    let container = e.get(this, ListBox::pContainerRect);
    let delta = e
        .call(TILE_GET_FLOAT, &args![container, scroll_delta])
        .f64();
    let step = x87_store32(x87_div(numerator, delta));
    let rounded = e.call(ROUND_PAIR, &args![step, x87_store32(1.0)]).f64();
    e.call(FTOL2, &args![rounded]).i32()
}

// Typed from 00730f40
/// `ListBox<ItemChange_P>::GetHighlightTarget` (Xbox PDB, `RET 4`): the tile a move in
/// `direction` highlights (1 up, 2 down, 0xf page up, 0x10 page down, by the jump tables
/// `007312bc`/`007312d0`; others do not move), or 0 when there is none or it is the one
/// already highlighted. With the list enabled, a step and items: the index starts from
/// the highlighted tile's index (`0xfac`) plus the step, kept within the items (else 0
/// for a step down, the last for a step up), and the item tile at that index is taken; a
/// disabled one (`"_enabled"`) moves the index on by one and searches again, and past
/// either end the tiles at the indices from the other side (slot +0x14) are tried until
/// an enabled one is found or the indices run out.
pub fn list_box_item_change_get_highlight_target(
    e: &mut Engine,
    this: Ptr<ListBox>,
    direction: u32,
) -> u32 {
    let mut target = 0u32;
    let step = match direction {
        1 => -1,
        2 => 1,
        0xf => page_step(e, this, true),
        0x10 => page_step(e, this, false),
        _ => 0,
    };
    let searching = typed_call!(
        super::FAMILY,
        0x0073_0e20,
        list_box_item_change_is_enabled(e, this)
    ) && step != 0
        && e.get(this, ListBox::usNextIndex) != 0;
    if searching {
        let last = i32::from(e.get(this, ListBox::usNextIndex)) - 1;
        let mut index = if e.get(this, ListBox::pHighlightedItem) != 0 {
            let highlighted = e.get(this, ListBox::pHighlightedItem);
            let value = e.call(TILE_GET_FLOAT, &args![highlighted, 0xfacu32]).f64();
            let moved = e.call(FTOL2, &args![value]).i32().wrapping_add(step);
            if moved < 0 {
                0
            } else if moved > last {
                last
            } else {
                moved
            }
        } else if step > 0 {
            0
        } else {
            last
        };
        'search: loop {
            let mut node = first_node_of(this);
            while target == 0 && walk_item(e, node) != 0 {
                let item = node_item(e, node);
                let tile = e.mem.u32(item);
                let value = e.call(TILE_GET_FLOAT, &args![tile, 0xfacu32]).f64();
                // FILD index; FUCOMPP; TEST AH,0x44; JP: taken only when equal.
                if f64::from(index) == value {
                    let item = node_item(e, node);
                    target = e.mem.u32(item);
                }
                node = next_node(e, node);
            }
            if target == 0 || tile_enabled(e, target) {
                break;
            }
            target = 0;
            if step > 0 {
                index = index.wrapping_add(1);
                if index > last {
                    index = last - 1;
                    loop {
                        if target != 0 && tile_enabled(e, target) {
                            break 'search;
                        }
                        if index < 0 {
                            break 'search;
                        }
                        target = e.vcall(this.addr(), 0x14, &args![index, 0u32]).u32();
                        index -= 1;
                    }
                }
            }
            if step < 0 {
                index = index.wrapping_sub(1);
                if index < 0 {
                    index = 1;
                    loop {
                        if target != 0 && tile_enabled(e, target) {
                            break 'search;
                        }
                        if index > last {
                            break 'search;
                        }
                        target = e.vcall(this.addr(), 0x14, &args![index, 0u32]).u32();
                        index += 1;
                    }
                }
            }
        }
    }
    if target != e.get(this, ListBox::pHighlightedItem) {
        target
    } else {
        0
    }
}

// Typed from 00731580
/// `ListBox<ItemChange_P>::`scalar deleting destructor'` (Xbox PDB): the destructor body
/// (`007308e0`), then the block freed (`00401030`) when bit 0 of `flags` is set. Returns
/// `this`.
pub fn list_box_item_change_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<ListBox>,
    flags: u32,
) -> Ptr<ListBox> {
    e.call(ITEM_CHANGE_LIST_BOX_DESTRUCTOR, &args![this]);
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 007315b0
/// Unnamed (`thiscall` on a `ListBox<ItemChange *>`): the tile of its last unfiltered
/// item (slot +0x14 with `NumUnfiltered - 1` and 0).
pub fn fn_007315b0(e: &mut Engine, this: Ptr<ListBox>) -> u32 {
    let count = e.call(ITEM_CHANGE_NUM_UNFILTERED, &args![this]).u32();
    e.vcall(this.addr(), 0x14, &args![count.wrapping_sub(1), 0u32])
        .u32()
}

// Typed from 0072fa60
/// Unnamed (`cdecl`, one word): `0072fa80(value)`, its `EAX` returned (the decompiler
/// shows no return; `SetFilterModeTitle` and other callers use it).
pub fn fn_0072fa60(e: &mut Engine, value: i32) -> i32 {
    typed_call!(super::FAMILY, 0x0072_fa80, fn_0072fa80(e, value))
}

// Typed from 0072fa80
/// Unnamed (`cdecl`, one word): `00ec7d40(value)` (the absolute value), its `EAX`
/// returned.
pub fn fn_0072fa80(e: &mut Engine, value: i32) -> i32 {
    e.call(ABS_VALUE, &args![value]).i32()
}

// Typed from 00730490
/// Unnamed (`cdecl`, two words): `__strupr_s(text, size)`, its `EAX` returned.
pub fn fn_00730490(e: &mut Engine, text: u32, size: u32) -> u32 {
    e.call(STRUPR_S, &args![text, size]).u32()
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0072_fa60, fn_0072fa60(i32) -> i32),
        entry!(0x0072_fa80, fn_0072fa80(i32) -> i32),
        entry!(0x0073_0490, fn_00730490(u32, u32) -> u32),
        entry!(
            0x0073_0810,
            list_box_item_change_list_box(Ptr<ListBox>) -> Ptr<ListBox>
        ),
        entry!(0x0073_08e0, fn_007308e0(Ptr<ListBox>)),
        entry!(0x0073_0950, list_box_item_change_remove_all(Ptr<ListBox>)),
        entry!(0x0073_0b80, list_box_item_change_sort(Ptr<ListBox>, u32)),
        entry!(0x0073_0bb0, list_box_item_change_filter(Ptr<ListBox>, u32)),
        entry!(
            0x0073_0e20,
            list_box_item_change_is_enabled(Ptr<ListBox>) -> bool
        ),
        entry!(
            0x0073_0ed0,
            list_box_item_change_highlight(Ptr<ListBox>, u32) -> bool
        ),
        entry!(
            0x0073_1360,
            list_box_item_change_restore_list_state(Ptr<ListBox>, u8)
        ),
        entry!(0x0073_14c0, fn_007314c0(Ptr<ListBox>, u32, i32, i32)),
        entry!(
            0x0072_ceb0,
            barter_menu_barter_menu(Ptr<BarterMenu>) -> Ptr<BarterMenu>
        ),
        entry!(0x0072_d030, barter_menu_get_class(Ptr<BarterMenu>) -> u32),
        entry!(
            0x0072_d070,
            barter_menu_scalar_deleting_destructor(Ptr<BarterMenu>, u32) -> Ptr<BarterMenu>
        ),
        entry!(0x0072_d0a0, fn_0072d0a0(Ptr<BarterMenu>)),
        entry!(0x0072_d250, barter_menu_create(u32, i32) -> u32),
        entry!(0x0072_d6c0, fn_0072d6c0() -> u32),
        entry!(0x0072_d6d0, fn_0072d6d0()),
        entry!(0x0072_d770, barter_menu_do_click(Ptr<BarterMenu>, i32, u32)),
        entry!(0x0072_db40, fn_0072db40()),
        entry!(0x0072_db60, barter_menu_update_caps_labels(Ptr<BarterMenu>)),
        entry!(0x0072_dc30, fn_0072dc30(Ptr<BarterMenu>, u32)),
        entry!(0x0072_e370, barter_menu_do_enter(Ptr<BarterMenu>, i32, u32)),
        entry!(0x0072_e530, barter_menu_do_leave(Ptr<BarterMenu>, u32, u32)),
        entry!(0x0072_e570, barter_menu_player_first_pass_filter_func(u32) -> bool),
        entry!(0x0072_e6c0, barter_menu_vendor_first_pass_filter_func(u32) -> bool),
        entry!(0x0072_eac0, barter_menu_remove_stolen_items(u32, u32)),
        entry!(0x0072_ed00, barter_menu_get_sort_value(u32, u32) -> f32),
        entry!(0x0072_f070, barter_menu_sort_func(u32, u32) -> i32),
        entry!(
            0x0072_f120,
            barter_menu_get_transact_item(Ptr<BarterMenu>, u32, u32) -> u32
        ),
        entry!(0x0072_f210, barter_menu_init_func(u32, u32)),
        entry!(
            0x0072_f4b0,
            barter_menu_do_gamepad(Ptr<BarterMenu>, i32, u32) -> bool
        ),
        entry!(
            0x0072_f680,
            barter_menu_do_wheel_move(Ptr<BarterMenu>, i32, u32)
        ),
        entry!(0x0072_f6f0, barter_menu_item_select_callback(i32)),
        entry!(
            0x0072_faa0,
            barter_menu_add_transact_item(Ptr<BarterMenu>, i32)
        ),
        entry!(
            0x0072_fc30,
            barter_menu_remove_transact_item(Ptr<BarterMenu>, i32)
        ),
        entry!(
            0x0072_fd10,
            barter_menu_complete_transaction(Ptr<BarterMenu>)
        ),
        entry!(
            0x0073_01f0,
            barter_menu_set_filter_mode_title(Ptr<BarterMenu>, u32)
        ),
        entry!(0x0073_04b0, barter_menu_filter_mode_func(u32) -> bool),
        entry!(0x0073_0690, fn_00730690(u8)),
        entry!(0x0073_06d0, barter_menu_do_idle(Ptr<BarterMenu>)),
        entry!(
            0x0073_0f40,
            list_box_item_change_get_highlight_target(Ptr<ListBox>, u32) -> u32
        ),
        entry!(
            0x0073_1580,
            list_box_item_change_scalar_deleting_destructor(Ptr<ListBox>, u32) -> Ptr<ListBox>
        ),
        entry!(0x0073_15b0, fn_007315b0(Ptr<ListBox>) -> u32),
    ]
}
