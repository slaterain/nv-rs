//! The crash and leak fixes of the menus: the Pip-Boy inventory, containers, the repair menu, the
//! companion wheel and the HUD ([`super`]).
//!
//! Written clean-room from behaviour specs; every address and offset below was checked in
//! FalloutNV.exe 1.4.0.525.

use super::Part;
use engine::engine_typed::interface::item_list_box;
use engine::prelude::*;
use engine::units::fallout_ai::actor_magic::actor_drink_potion;
use engine::units::fallout_interface::bartermenu::{fn_007308e0, list_box_item_change_remove_all};
use engine::units::fallout_interface::companionwheelmenu::companion_wheel_menu_do_use_stim;
use engine::units::fallout_interface::containermenu::container_menu_do_idle;
use engine::units::fallout_interface::hudmainmenu::{
    fn_0077f420, fn_0077f490, hud_main_menu_create_checked, hud_main_menu_set_target_type,
    hud_main_menu_set_worldspace_text,
};
use engine::units::fallout_interface::inventorymenu::{
    inventory_menu_do_click, inventory_menu_drop_current_item, inventory_menu_select_current_item,
};
use std::cell::Cell;

/// `InventoryMenu::DoClick`, `DropCurrentItem` and `SelectCurrentItem` (Xbox PDB).
pub const DO_CLICK: u32 = 0x0078_0140;
pub const DROP_CURRENT_ITEM: u32 = 0x0078_0c50;
pub const SELECT_CURRENT_ITEM: u32 = 0x0078_0d60;
/// `ContainerMenu::DoIdle` (Xbox PDB).
pub const CONTAINER_DO_IDLE: u32 = 0x0075_eac0;
/// The item list box's "remove all" (`ListBox<ItemChange *>`, engine map) and its destructor,
/// which empties the list the same way first.
pub const LIST_REMOVE_ALL: u32 = 0x0073_0950;
pub const LIST_DESTRUCTOR: u32 = 0x0073_08e0;
/// `CompanionWheelMenu::Do_UseStim` (engine map) and `Actor::DrinkPotion` (Xbox PDB).
pub const DO_USE_STIM: u32 = 0x0075_6490;
pub const DRINK_POTION: u32 = 0x008c_1f80;

/// `HUDMainMenu::Create` (Xbox PDB). Its normal tile check is after layout, too late
/// to prevent `Tile::SetInt` from reading a missing tile's trait array at +0x14.
pub const HUD_CREATE: u32 = 0x0076_bfe0;
pub const HUD_SET_WORLDSPACE_TEXT: u32 = 0x0077_2c30;
pub const HUD_SET_TARGET_TYPE: u32 = 0x0077_2d10;
pub const HUD_PLAYER_HIT: u32 = 0x0077_f420;
pub const HUD_TARGET_HIT: u32 = 0x0077_f490;
const HUD_MENU: u32 = 0x011d_96c0;
pub const MISSING_HUD_TILE: Part = Part {
    name: "missing HUD tile",
    env: "NV_CRASH_FIX_MISSING_HUD_TILE",
    addresses: &[HUD_CREATE, HUD_SET_WORLDSPACE_TEXT, HUD_SET_TARGET_TYPE, HUD_PLAYER_HIT, HUD_TARGET_HIT],
    summary: "if a required HUD tile is missing, log its name and close the incomplete HUD; skip target, location and hit indicator updates while the HUD is absent",
    install: install_missing_hud_tile,
};

fn install_missing_hud_tile(e: &mut Engine) {
    e.register(HUD_CREATE, |e, _| {
        hud_main_menu_create_checked(e).addr().into_ret()
    });
    e.register(HUD_SET_TARGET_TYPE, hud_set_target_type);
    e.register(HUD_SET_WORLDSPACE_TEXT, |e, a| {
        // PositionPlayer can supply a name even without a HUD. The game's no-name
        // path initializes the hold trait but skips the HUD +0x68 read (00772c9c).
        let name = if e.mem.u32(HUD_MENU) == 0 { 0 } else { a[0] };
        hud_main_menu_set_worldspace_text(e, Ptr::new(name));
        Ret::default()
    });
    // Hit notifications write their timers at HUD +0x24c and +0x250 before
    // testing visibility (0077f433 and 0077f4a3). Neither has work without a HUD.
    e.register(HUD_PLAYER_HIT, |e, a| {
        if e.mem.u32(HUD_MENU) != 0 {
            fn_0077f420(e, a[0] as u8);
        }
        Ret::default()
    });
    e.register(HUD_TARGET_HIT, |e, a| {
        if e.mem.u32(HUD_MENU) != 0 {
            fn_0077f490(e, a[0] as u8);
        }
        Ret::default()
    });
}

/// Player updates continue after Create closes an incomplete HUD. The game's null-HUD
/// branch (00772d30) still reads the enemy tile at HUD +0x120 (00772fac). Skip only
/// the tile work, keeping the blocked target's flag writes at 0077302b and 0077303a.
fn hud_set_target_type(e: &mut Engine, a: &[u32]) -> Ret {
    let enabled = a[1] as u8 != 0;
    if e.mem.u32(HUD_MENU) == 0 {
        e.mem.set_u8(0x011d_96ba, 0);
        e.mem.set_u8(0x011d_96b9, u8::from(enabled));
    } else {
        hud_main_menu_set_target_type(e, Ptr::new(a[0]), enabled);
    }
    Ret::default()
}

/// The inventory's highlighted entry (an `ItemChange`; 0 when none is highlighted) and the
/// container menu's.
const INVENTORY_ENTRY: u32 = 0x011d_9ea8;
const CONTAINER_ENTRY: u32 = 0x011d_93fc;
/// An inventory entry's form (`0044ddc0`: the word at +8).
fn entry_form(e: &mut Engine, entry: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry))
}

/// The inventory's use button: equip, hot-key, or (with the keyring open) swap ammunition.
const USE_BUTTON: i32 = 0x1d;

/// The use button with no entry highlighted.
pub const INVENTORY_USE: Part = Part {
    name: "inventory use with nothing selected",
    env: "NV_CRASH_FIX_INVENTORY_USE",
    addresses: &[DO_CLICK],
    summary: "the Pip-Boy inventory's use click (or its gamepad button) with no item selected does nothing instead of stopping the game",
    install: install_inventory_use,
};

fn install_inventory_use(e: &mut Engine) {
    e.register(DO_CLICK, inventory_click);
}

/// `DoClick`'s use case tests the highlighted entry, but its "no entry" branch falls into the
/// ammunition step after it, which reads the entry's form (`0x78062d`). With no entry the use
/// click does nothing more; every other click, and every click with an entry, is the game's.
fn inventory_click(e: &mut Engine, a: &[u32]) -> Ret {
    let (this, id, tile) = (a[0], a[1] as i32, a[2]);
    if id == USE_BUTTON && e.global::<u32>(INVENTORY_ENTRY) == 0 {
        return Ret::default();
    }
    inventory_menu_do_click(e, Ptr::new(this), id, tile);
    Ret::default()
}

/// The quantity menu's drop after the stack is gone.
pub const QUANTITY_DROP: Part = Part {
    name: "quantity drop after the item is gone",
    env: "NV_CRASH_FIX_QUANTITY_DROP",
    addresses: &[DROP_CURRENT_ITEM],
    summary: "confirming the Pip-Boy's \"how many\" drop after the stack was taken away drops nothing instead of stopping the game",
    install: install_quantity_drop,
};

fn install_quantity_drop(e: &mut Engine) {
    e.register(DROP_CURRENT_ITEM, drop_current_entry);
}

/// The drop (the quantity menu's callback) reads the entry's form and extra list before any
/// test. With no entry nothing is dropped.
fn drop_current_entry(e: &mut Engine, a: &[u32]) -> Ret {
    if e.global::<u32>(INVENTORY_ENTRY) != 0 {
        inventory_menu_drop_current_item(e, a[0] as i32);
    }
    Ret::default()
}

/// Equip or unequip with no entry highlighted.
pub const INVENTORY_EQUIP: Part = Part {
    name: "inventory equip with nothing selected",
    env: "NV_CRASH_FIX_INVENTORY_EQUIP",
    addresses: &[SELECT_CURRENT_ITEM],
    summary: "equipping or unequipping from the Pip-Boy inventory with no item selected does nothing instead of stopping the game",
    install: install_inventory_equip,
};

fn install_inventory_equip(e: &mut Engine) {
    e.register(SELECT_CURRENT_ITEM, select_current_entry);
}

/// Equipping reads the entry's form and extra list before any test. With no entry: nothing
/// equipped, nothing unequipped, the menu not refreshed.
fn select_current_entry(e: &mut Engine, a: &[u32]) -> Ret {
    if e.global::<u32>(INVENTORY_ENTRY) != 0 {
        inventory_menu_select_current_item(e, Ptr::new(a[0]));
    }
    Ret::default()
}

/// The container menu's hover over an entry whose item has no form.
pub const CONTAINER_HOVER: Part = Part {
    name: "container hover over an item without a form",
    env: "NV_CRASH_FIX_CONTAINER_HOVER",
    addresses: &[CONTAINER_DO_IDLE],
    summary: "pointing at a container or companion inventory entry whose item has no form any more shows no item card instead of stopping the game",
    install: install_container_hover,
};

fn install_container_hover(e: &mut Engine) {
    e.register(CONTAINER_DO_IDLE, container_idle);
}

/// `ContainerMenu`'s subtitle clear time (`DoIdle` reads `+0xfc`).
const SUBTITLE_CLEAR_TIME: u32 = 0xfc;
/// The clock (`00457fe0`), `Tile::GetChildByName`-like lookup (`00a08b20`), the subtitle tile's
/// name `"CM_Subtitle"`, the string trait setter (`00a01350`), the string trait and the empty
/// string.
const CURRENT_TIME: u32 = 0x0045_7fe0;
const TILE_FIND_CHILD: u32 = 0x00a0_8b20;
const SUBTITLE_NAME: u32 = 0x0107_21f4;
const SET_STRING_TRAIT: u32 = 0x00a0_1350;
const TRAIT_STRING: u32 = 0xfc4;
const EMPTY_STRING: u32 = 0x0101_1584;
const CONTAINER_MENU: u32 = 0x011d_93f8;

/// `DoIdle` first clears a subtitle whose time is up, then fills the item card of the hovered
/// entry: its form's type picks a weapon's card (`0x28`), then an armour's (`0x18`), and the type
/// is read through the form with no test. An entry whose form is gone ends `DoIdle` after the
/// subtitle step, as an entry that is neither does; any other idle is the game's.
fn container_idle(e: &mut Engine, a: &[u32]) -> Ret {
    let this = a[0];
    let entry = e.global::<u32>(CONTAINER_ENTRY);
    if entry != 0 && entry_form(e, entry) == 0 {
        clear_subtitle_when_due(e, this);
    } else {
        container_menu_do_idle(e, Ptr::new(this));
    }
    Ret::default()
}

/// `DoIdle`'s first step: a subtitle whose time is up is cleared.
fn clear_subtitle_when_due(e: &mut Engine, this: u32) {
    let due = e.mem.u32(this + SUBTITLE_CLEAR_TIME);
    if due == 0 || e.call(CURRENT_TIME, &args![]).u32() <= due {
        return;
    }
    e.mem.set_u32(this + SUBTITLE_CLEAR_TIME, 0);
    let menu = e.global::<u32>(CONTAINER_MENU);
    let menu_tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, menu));
    let subtitle = e
        .call(TILE_FIND_CHILD, &args![menu_tile, SUBTITLE_NAME])
        .u32();
    if subtitle != 0 {
        e.call(
            SET_STRING_TRAIT,
            &args![subtitle, TRAIT_STRING, EMPTY_STRING, true],
        );
    }
}

/// The repair menu's item freed with the list behind it.
pub const REPAIR_TARGET: Part = Part {
    name: "repair target kept while the repair menu is open",
    env: "NV_CRASH_FIX_REPAIR_TARGET",
    addresses: &[LIST_REMOVE_ALL, LIST_DESTRUCTOR],
    summary: "an item list rebuilt behind the open repair menu no longer frees the item being repaired, so the menu keeps the right item and values and the repair no longer stops the game",
    install: install_repair_target,
};

fn install_repair_target(e: &mut Engine) {
    e.register(LIST_REMOVE_ALL, remove_all_keeping_repair_target);
    e.register(LIST_DESTRUCTOR, destroy_keeping_repair_target);
}

/// `RepairMenu::pMe` and `RepairMenu::pBrokenItem` (Xbox PDB): the open repair menu and the
/// entry it repairs. The menu's destructor clears only the first.
const REPAIR_MENU: u32 = 0x011d_a75c;
const REPAIR_TARGET_ENTRY: u32 = 0x011d_a760;

/// Emptying an item list deletes every entry's data (`004459e0`, when the list owns it), the
/// open repair menu's target among them, and the menu then works on freed memory. While the
/// repair menu is open, the list item that holds the target gives it up first: the list empties
/// as the game's, every other entry's data freed, and the target stays where the menu keeps it.
/// The target is not freed later: the inventory's highlighted entry may name it too, and one
/// entry a rebuild is too small to matter.
fn remove_all_keeping_repair_target(e: &mut Engine, a: &[u32]) -> Ret {
    keep_repair_target(e, a[0]);
    list_box_item_change_remove_all(e, Ptr::new(a[0]));
    Ret::default()
}

/// The destructor empties the list the same way first. Its other callers reach it by its address
/// too: the barter menu's destructor (`0072d0a0`, its two item lists) and the list's deleting
/// destructor (`00731580`); its own "remove all" runs after the keep.
fn destroy_keeping_repair_target(e: &mut Engine, a: &[u32]) -> Ret {
    keep_repair_target(e, a[0]);
    fn_007308e0(e, Ptr::new(a[0]));
    Ret::default()
}

/// The list items "remove all" reaches (the list's first item at +4, then the nodes from +8,
/// item at +0 and next at +4, up to the first node with no item, as its walk goes): the one
/// whose data (+4) is the repair menu's target forgets it.
fn keep_repair_target(e: &mut Engine, list: u32) {
    let target = e.global::<u32>(REPAIR_TARGET_ENTRY);
    if e.global::<u32>(REPAIR_MENU) == 0 || target == 0 {
        return;
    }
    let mut items = Vec::new();
    let mut node = e.mem.u32(list + 8);
    while node != 0 {
        let item = e.mem.u32(node);
        if item == 0 {
            break;
        }
        items.push(item);
        node = e.mem.u32(node + 4);
    }
    items.push(e.mem.u32(list + 4));
    for item in items.into_iter().filter(|&i| i != 0) {
        if e.mem.u32(item + 4) == target {
            e.mem.set_u32(item + 4, 0);
        }
    }
}

/// The wheel's stimpak taken from the companion too.
pub const WHEEL_STIMPAK: Part = Part {
    name: "companion wheel stimpak taken once",
    env: "NV_CRASH_FIX_WHEEL_STIMPAK",
    addresses: &[DO_USE_STIM, DRINK_POTION],
    summary: "\"Use Stimpak\" in the companion wheel takes one stimpak, the player's, and no longer one of the companion's own as well",
    install: install_wheel_stimpak,
};

fn install_wheel_stimpak(e: &mut Engine) {
    e.register(DO_USE_STIM, wheel_use_stimpak);
    e.register(DRINK_POTION, drink_potion);
}

thread_local! {
    /// The companion of the wheel's stimpak use running on this thread (0 when none runs).
    static WHEEL_COMPANION: Cell<u32> = const { Cell::new(0) };
}

/// The wheel's companion (`CompanionWheelMenu` +0x68, the actor its stimpak use makes drink).
const WHEEL_MENU_COMPANION: u32 = 0x68;

/// Puts back what [`WHEEL_COMPANION`] held when the use ends, a stop included.
struct WheelStimpak(u32);

impl WheelStimpak {
    fn begin(companion: u32) -> WheelStimpak {
        WheelStimpak(WHEEL_COMPANION.with(|c| c.replace(companion)))
    }
}

impl Drop for WheelStimpak {
    fn drop(&mut self) {
        WHEEL_COMPANION.with(|c| c.set(self.0));
    }
}

/// The stimpak button's use (`CompanionWheelMenu::DoClick`, button 1, calls it by its address),
/// marked with the wheel's companion while it runs.
fn wheel_use_stimpak(e: &mut Engine, a: &[u32]) -> Ret {
    let companion = e.mem.u32(a[0] + WHEEL_MENU_COMPANION);
    let _use = WheelStimpak::begin(companion);
    companion_wheel_menu_do_use_stim(e, Ptr::new(a[0]));
    Ret::default()
}

/// The player (`011dea3c`), an actor's magic caster (+0x88), the caster's cast slot (+0x40,
/// given the potion's effect list at +0x30) and `MagicCaster::ReleaseCast` (`00815870`).
const PLAYER: u32 = 0x011d_ea3c;
const MAGIC_CASTER: u32 = 0x88;
const CAST_SLOT: u32 = 0x40;
const POTION_EFFECTS: u32 = 0x30;
const RELEASE_CAST: u32 = 0x0081_5870;

/// `Do_UseStim` makes the companion drink the player's stimpak, and for an actor other than the
/// player `DrinkPotion` casts the potion and then removes one of it from the drinker (its
/// `+0x17c`), the companion; the wheel then removes the player's. Inside the wheel's use the
/// wheel's companion's drink casts as the game's and removes nothing; every other drink (another
/// actor's included) is the game's.
fn drink_potion(e: &mut Engine, a: &[u32]) -> Ret {
    let (actor, potion, extra, consume_now) = (a[0], a[1], a[2], a[3] as u8 != 0);
    let companion = WHEEL_COMPANION.with(Cell::get);
    if companion == 0 || actor != companion || actor == e.global::<u32>(PLAYER) {
        let drunk = actor_drink_potion(
            e,
            Ptr::new(actor),
            Ptr::new(potion),
            Ptr::new(extra),
            consume_now,
        );
        return u32::from(drunk).into_ret();
    }
    if potion == 0 {
        return 0u32.into_ret();
    }
    let caster = actor + MAGIC_CASTER;
    e.vcall(caster, CAST_SLOT, &args![potion + POTION_EFFECTS]);
    e.call(RELEASE_CAST, &args![caster, 0u32]);
    1u32.into_ret()
}

/// An item list with an item whose form has no name.
pub const NAMELESS_ITEM: Part = Part {
    name: "item list with a nameless item",
    env: "NV_CRASH_FIX_NAMELESS_ITEM",
    addresses: &[],
    summary: "a container, barter or Pip-Boy list with an item whose form has no name lists it blank instead of stopping the game",
    install: install_nameless_item,
};

/// The list's fill from a container (`00719ef0`) is the interface family's native code: the fix
/// acts there, behind the run's switch, and nothing is registered at the fill
/// ([`item_list_box::set_nameless_item_guard`]). The fill casts each item's form to `TESFullName`
/// and reads its name through the cast twice (`00408da0` at `0x71a019` and `0x71a02d`) with no
/// test of it; with the switch, a missing name component reads as the empty string in both places
/// and the item is listed, blank. The part needs the interface family on (as in play): with the
/// family turned off (`NV_TYPED`, an engineering switch) the fill is the translation, which has no
/// guard, and the part does nothing.
fn install_nameless_item(e: &mut Engine) {
    item_list_box::set_nameless_item_guard(e, true);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::panic::{catch_unwind, AssertUnwindSafe};
    use std::rc::Rc;

    /// A test engine with `part` installed or not, the pages of the globals mapped and every
    /// call logged.
    fn engine(part: &Part, fixed: bool) -> Engine {
        let mut e = Engine::new();
        if fixed {
            (part.install)(&mut e);
        }
        // The globals read, and the item tiles' keep flag (`011d8909`) and the drop position
        // (`011f426c`) the game's functions read.
        for page in [
            INVENTORY_ENTRY,
            CONTAINER_ENTRY,
            REPAIR_MENU,
            PLAYER,
            EMPTY_STRING,
            0x011d_8909,
            0x011f_426c,
        ] {
            e.map(page & !0xfff, 0x1000);
        }
        e.call_log = Some(vec![]);
        e
    }

    /// The stop's text, or `None` when `f` ran to its end.
    fn stop(f: impl FnOnce()) -> Option<String> {
        let out = catch_unwind(AssertUnwindSafe(f)).err()?;
        Some(
            out.downcast_ref::<String>()
                .cloned()
                .or_else(|| out.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default(),
        )
    }

    /// A call's answer, not looked at.
    fn answered(_: Ret) {}

    fn calls(e: &Engine) -> Vec<u32> {
        e.call_log.as_ref().unwrap().iter().map(|c| c.0).collect()
    }

    fn calls_to(e: &Engine, callee: u32) -> usize {
        calls(e).iter().filter(|&&c| c == callee).count()
    }

    /// Whether the run called nothing but `at` (the test's own call).
    fn only(e: &Engine, at: u32) -> bool {
        calls(e).iter().all(|&c| c == at)
    }

    /// An entry at memory nobody mapped: what any read through it stops at.
    const GONE: u32 = 0x0f00_0000;

    #[test]
    fn target_updates_without_a_hud_keep_the_flags_but_skip_the_tiles() {
        for (target, enabled) in [(0u32, true), (GONE, false)] {
            let mut vanilla = engine(&MISSING_HUD_TILE, false);
            let args = args![target, enabled];
            let stopped = stop(|| answered(vanilla.call(HUD_SET_TARGET_TYPE, &args)));
            assert!(stopped.unwrap().contains("00000120"));

            let mut e = engine(&MISSING_HUD_TILE, true);
            e.mem.set_u8(0x011d_96ba, 1);
            e.mem.set_u8(0x011d_96b9, u8::from(!enabled));
            e.call(HUD_SET_TARGET_TYPE, &args);
            assert!(only(&e, HUD_SET_TARGET_TYPE));
            assert_eq!(e.mem.u8(0x011d_96ba), 0);
            assert_eq!(e.mem.u8(0x011d_96b9), u8::from(enabled));
        }
    }

    #[test]
    fn location_and_hit_updates_do_not_access_a_closed_hud() {
        for (address, fault) in [
            (HUD_SET_WORLDSPACE_TEXT, "00000068"),
            (HUD_PLAYER_HIT, "0000024c"),
            (HUD_TARGET_HIT, "00000250"),
        ] {
            for fixed in [false, true] {
                let mut e = engine(&MISSING_HUD_TILE, fixed);
                e.register_double(0x00a0_1860, |_, _| 42u32.into_ret());
                e.register_double(0x0082_5c00, |_, _| 123u32.into_ret());
                let stopped = stop(|| answered(e.call(address, &args![1u32])));
                if !fixed {
                    assert!(stopped.unwrap().contains(fault));
                } else {
                    assert_eq!(stopped, None);
                    if address == HUD_SET_WORLDSPACE_TEXT {
                        assert_eq!(e.mem.u32(0x011d_9af4), 42);
                    } else {
                        assert!(only(&e, address));
                    }
                }
            }
        }
    }

    #[test]
    fn hud_updates_resume_when_the_hud_is_recreated() {
        let mut e = engine(&MISSING_HUD_TILE, true);
        e.call(HUD_SET_TARGET_TYPE, &args![0u32, false]);
        let menu = e.mem.alloc(0x278);
        e.mem.set_u32(HUD_MENU, menu);
        e.mem.set_u32(menu + 0x120, 0x4000);
        e.map(0x0101_2000, 0x1000);
        e.mem.set_f64(0x0101_2070, 1.0);
        e.register_double(0x00a0_11b0, |_, a| {
            assert_eq!(a, &[0x4000, 0xff4]);
            Ret::default()
        });
        e.call(HUD_SET_TARGET_TYPE, &args![0u32, true]);
        assert_eq!(calls_to(&e, 0x00a0_11b0), 1);

        e.mem.set_u32(menu + 0x68, 0x5000);
        e.mem.set_u32(0x011d_9af8, 1);
        e.register_double(0x00a0_11b0, |_, a| {
            assert_eq!(a, &[0x5000, 0xfa9]);
            1.0f64.into_ret()
        });
        e.call(HUD_SET_WORLDSPACE_TEXT, &args![1u32]);
        assert_eq!(calls_to(&e, 0x00a0_11b0), 2);

        e.register_double(0x0082_5c00, |_, _| 123u32.into_ret());
        e.call(HUD_PLAYER_HIT, &args![1u32]);
        e.call(HUD_TARGET_HIT, &args![1u32]);
        assert_eq!(e.mem.u32(menu + 0x24c), 123);
        assert_eq!(e.mem.u32(menu + 0x250), 123);
    }

    /// The use click with no entry: the game's falls into the ammunition step and reads the
    /// entry's form at address 8; fixed it returns having called nothing. An entry the click can
    /// read is the game's either way (here one at unmapped memory: the same stop).
    #[test]
    fn the_use_click_with_no_entry() {
        for fixed in [false, true] {
            let mut e = engine(&INVENTORY_USE, fixed);
            let this = e.mem.alloc(0x130);
            e.set_global(INVENTORY_ENTRY, 0u32);
            let stopped = stop(|| {
                e.call(DO_CLICK, &args![this, USE_BUTTON, 0u32]);
            });
            if fixed {
                assert_eq!(stopped, None);
                assert!(only(&e, DO_CLICK), "{:x?}", calls(&e));
            } else {
                assert!(stopped.unwrap().contains("00000008"));
            }
            let mut e = engine(&INVENTORY_USE, fixed);
            e.set_global(INVENTORY_ENTRY, GONE);
            let stopped = stop(|| {
                e.call(DO_CLICK, &args![this, USE_BUTTON, 0u32]);
            });
            assert!(stopped.is_some());
        }
    }

    /// The other buttons that need an entry test it themselves: the same answers either way.
    #[test]
    fn other_clicks_with_no_entry_are_the_games() {
        for fixed in [false, true] {
            for id in [7, 8, 0x13] {
                let mut e = engine(&INVENTORY_USE, fixed);
                let this = e.mem.alloc(0x130);
                assert_eq!(
                    stop(|| answered(e.call(DO_CLICK, &args![this, id, 0u32]))),
                    None
                );
                assert!(only(&e, DO_CLICK), "{:x?}", calls(&e));
            }
        }
    }

    /// The quantity menu's drop of 1 with the stack gone: the game's stops at the form read;
    /// fixed nothing is dropped and nothing called. With a count of 0 the same. An entry still
    /// there goes to the game's drop.
    #[test]
    fn the_quantity_drop_with_no_entry() {
        for count in [1i32, 0] {
            for fixed in [false, true] {
                let mut e = engine(&QUANTITY_DROP, fixed);
                let stopped = stop(|| answered(e.call(DROP_CURRENT_ITEM, &args![count])));
                if fixed {
                    assert_eq!(stopped, None);
                    assert!(only(&e, DROP_CURRENT_ITEM), "{:x?}", calls(&e));
                } else {
                    assert!(stopped.unwrap().contains("00000008"));
                }
            }
        }
        let mut e = engine(&QUANTITY_DROP, true);
        e.set_global(INVENTORY_ENTRY, GONE);
        assert!(stop(|| answered(e.call(DROP_CURRENT_ITEM, &args![1i32]))).is_some());
    }

    /// Equipping with no entry: the game's stops at the form read; fixed no equip, no unequip,
    /// no menu update.
    #[test]
    fn the_equip_with_no_entry() {
        for fixed in [false, true] {
            let mut e = engine(&INVENTORY_EQUIP, fixed);
            let this = e.mem.alloc(0x130);
            let stopped = stop(|| answered(e.call(SELECT_CURRENT_ITEM, &args![this])));
            if fixed {
                assert_eq!(stopped, None);
                assert!(only(&e, SELECT_CURRENT_ITEM), "{:x?}", calls(&e));
            } else {
                assert!(stopped.unwrap().contains("00000008"));
            }
        }
        let mut e = engine(&INVENTORY_EQUIP, true);
        let this = e.mem.alloc(0x130);
        e.set_global(INVENTORY_ENTRY, GONE);
        assert!(stop(|| answered(e.call(SELECT_CURRENT_ITEM, &args![this]))).is_some());
    }

    const LIST_COUNT: u32 = 0x0072_6c40;
    const ITEM_ENTERED: u32 = 0x011a_002c;
    const SET_ITEM_CARD: u32 = 0x0071_9790;

    /// A container menu whose list has items, an entry entered, the hovered entry's form `form`
    /// and a subtitle due at `due` (the clock answers 10).
    fn container(fixed: bool, form: u32, due: u32) -> (Engine, u32) {
        let mut e = engine(&CONTAINER_HOVER, fixed);
        e.map(ITEM_ENTERED & !0xfff, 0x1000);
        e.mem.set_u8(ITEM_ENTERED, 1);
        let this = e.mem.alloc(0x100);
        e.mem.set_u32(this + SUBTITLE_CLEAR_TIME, due);
        e.set_global(CONTAINER_MENU, this);
        let entry = e.mem.alloc(0xc);
        e.mem.set_u32(entry + 8, form);
        e.set_global(CONTAINER_ENTRY, entry);
        e.register(LIST_COUNT, |_, _| 1u32.into_ret());
        e.register(CURRENT_TIME, |_, _| 10u32.into_ret());
        e.register(TILE_FIND_CHILD, |_, _| 0u32.into_ret());
        e.register(SET_ITEM_CARD, |_, _| Ret::default());
        (e, this)
    }

    /// Hovering an entry whose form is gone: the game's stops reading the type at address 4;
    /// fixed `DoIdle` ends with no card, after clearing the subtitle that was due.
    #[test]
    fn the_container_hover_over_an_entry_without_a_form() {
        for fixed in [false, true] {
            let (mut e, this) = container(fixed, 0, 5);
            let stopped = stop(|| answered(e.call(CONTAINER_DO_IDLE, &args![this])));
            if fixed {
                assert_eq!(stopped, None);
                assert_eq!(calls_to(&e, SET_ITEM_CARD), 0);
                assert_eq!(e.mem.u32(this + SUBTITLE_CLEAR_TIME), 0);
            } else {
                assert!(stopped.unwrap().contains("00000004"));
            }
        }
        // A subtitle not yet due stays.
        let (mut e, this) = container(true, 0, 50);
        e.call(CONTAINER_DO_IDLE, &args![this]);
        assert_eq!(e.mem.u32(this + SUBTITLE_CLEAR_TIME), 50);
    }

    /// A weapon's entry gets its card either way, through the game's `DoIdle`.
    #[test]
    fn the_container_hover_over_a_weapon_is_the_games() {
        for fixed in [false, true] {
            let (mut e, this) = container(fixed, 0, 0);
            let weapon = e.mem.alloc(0x10);
            e.mem.set_u8(weapon + 4, 0x28);
            let entry = e.global::<u32>(CONTAINER_ENTRY);
            e.mem.set_u32(entry + 8, weapon);
            e.call(CONTAINER_DO_IDLE, &args![this]);
            assert_eq!(calls_to(&e, SET_ITEM_CARD), 1);
        }
    }

    const ITEM_DELETE: u32 = 0x0044_59e0;
    const LIST_HAS_FLAG: u32 = 0x0072_42c0;
    const FREE: u32 = 0x0040_1030;
    /// The list's deleting destructor (`ListBox<ItemChange_P>`, Xbox PDB): the destructor, then
    /// the block freed when asked.
    const LIST_DELETING_DESTRUCTOR: u32 = 0x0073_1580;

    /// A list of three items whose data blocks are `data`, owning them; the repair menu open on
    /// `target` when given; emptied by calling `at` (with flags 0 for the deleting destructor:
    /// no free). The tiles are none, the nodes are freed by the test's free, the rest of "remove
    /// all" answers nothing. The data blocks deleted, in order.
    fn empty_list(fixed: bool, target: Option<usize>, at: u32) -> (Vec<u32>, Vec<u32>, u32) {
        let mut e = engine(&REPAIR_TARGET, fixed);
        let data: Vec<u32> = (0..3).map(|_| e.mem.alloc(0xc)).collect();
        let items: Vec<u32> = data
            .iter()
            .map(|&d| {
                let item = e.mem.alloc(8);
                e.mem.set_u32(item + 4, d);
                item
            })
            .collect();
        let list = e.mem.alloc(0x30);
        e.mem.set_u32(list + 4, items[0]);
        let mut next = 0;
        for &item in items[1..].iter().rev() {
            let node = e.mem.alloc(8);
            e.mem.set_u32(node, item);
            e.mem.set_u32(node + 4, next);
            next = node;
        }
        e.mem.set_u32(list + 8, next);
        if let Some(t) = target {
            let menu = e.mem.alloc(0x10);
            e.set_global(REPAIR_MENU, menu);
            e.set_global(REPAIR_TARGET_ENTRY, data[t]);
        }
        let deleted = Rc::new(std::cell::RefCell::new(Vec::new()));
        let log = deleted.clone();
        e.register_double(ITEM_DELETE, move |_, a| {
            log.borrow_mut().push(a[0]);
            Ret::default()
        });
        e.register(LIST_HAS_FLAG, |_, _| 1u32.into_ret());
        // The item's free, the node's next and delete, the list's height and highlight, and the
        // destructor's own two (`007211c0`, `0046ffb0`).
        for stub in [
            FREE,
            0x006e_cd40,
            0x0047_02f0,
            0x0071_ad30,
            0x0071_a740,
            0x0072_11c0,
            0x0046_ffb0,
        ] {
            e.register(stub, |_, _| Ret::default());
        }
        e.call(at, &args![list, 0u32]);
        assert_eq!(e.mem.u32(list + 4), 0, "the list ends empty");
        let kept = target.map_or(0, |t| e.mem.u32(data[t]));
        let deleted = deleted.borrow().clone();
        (deleted, data, kept)
    }

    /// The repair target as the first, middle and last entry: the game's deletes all three;
    /// fixed every other entry's data is deleted and the target's stays.
    #[test]
    fn emptying_a_list_behind_the_repair_menu_keeps_its_target() {
        for target in 0..3 {
            let (deleted, data, _) = empty_list(false, Some(target), LIST_REMOVE_ALL);
            let mut sorted = deleted.clone();
            sorted.sort_unstable();
            assert_eq!(sorted, data);
            let (deleted, data, _) = empty_list(true, Some(target), LIST_REMOVE_ALL);
            let mut want = data.clone();
            want.remove(target);
            let mut sorted = deleted.clone();
            sorted.sort_unstable();
            assert_eq!(sorted, want, "target {target}");
        }
    }

    /// With no repair menu open, emptying deletes every entry's data, fixed or not, and in the
    /// same order.
    #[test]
    fn emptying_a_list_with_no_repair_target_is_the_games() {
        let (game, _, _) = empty_list(false, None, LIST_REMOVE_ALL);
        let (fixed, _, _) = empty_list(true, None, LIST_REMOVE_ALL);
        assert_eq!(game.len(), 3);
        assert_eq!(game, fixed);
    }

    /// A list destroyed behind the open repair menu keeps the target too, by the destructor or by
    /// the deleting destructor, which reaches the destructor by its address.
    #[test]
    fn destroying_a_list_behind_the_repair_menu_keeps_its_target() {
        for at in [LIST_DESTRUCTOR, LIST_DELETING_DESTRUCTOR] {
            let (deleted, data, _) = empty_list(true, Some(1), at);
            let mut sorted = deleted.clone();
            sorted.sort_unstable();
            assert_eq!(sorted, vec![data[0], data[2]], "{at:08x}");
            let (deleted, _, _) = empty_list(false, Some(1), at);
            assert_eq!(deleted.len(), 3, "{at:08x}");
        }
    }

    /// The companion's caster and removal slots (test vtables), what they were given.
    struct Drinker {
        e: Engine,
        companion: u32,
        potion: u32,
        casts: Rc<std::cell::RefCell<Vec<u32>>>,
        removals: Rc<std::cell::RefCell<Vec<u32>>>,
    }

    const CAST: u32 = 0x00c5_0040;
    const REMOVE: u32 = 0x00c5_117c;

    fn drinker(fixed: bool) -> Drinker {
        let mut e = engine(&WHEEL_STIMPAK, fixed);
        let companion = e.mem.alloc(0x200);
        let vtable = e.mem.alloc(0x200);
        e.mem.set_u32(companion, vtable);
        e.mem.set_u32(vtable + 0x17c, REMOVE);
        let caster_vtable = e.mem.alloc(0x100);
        e.mem.set_u32(companion + MAGIC_CASTER, caster_vtable);
        e.mem.set_u32(caster_vtable + CAST_SLOT, CAST);
        let player = e.mem.alloc(0x200);
        e.set_global(PLAYER, player);
        let potion = e.mem.alloc(0x40);
        let casts = Rc::new(std::cell::RefCell::new(Vec::new()));
        let removals = Rc::new(std::cell::RefCell::new(Vec::new()));
        let log = casts.clone();
        e.register_double(CAST, move |_, a| {
            log.borrow_mut().push(a[1]);
            Ret::default()
        });
        let log = removals.clone();
        e.register_double(REMOVE, move |_, a| {
            log.borrow_mut().push(a[0]);
            Ret::default()
        });
        e.register(RELEASE_CAST, |_, _| Ret::default());
        Drinker {
            e,
            companion,
            potion,
            casts,
            removals,
        }
    }

    /// Inside the wheel's use the companion's drink casts the potion and takes none of the
    /// companion's; the game's (and any drink outside the wheel, or by another actor inside it)
    /// casts and takes one.
    #[test]
    fn the_wheels_drink_takes_nothing_from_the_companion() {
        for fixed in [false, true] {
            let mut d = drinker(fixed);
            let (companion, potion) = (d.companion, d.potion);
            let drunk = {
                let _use = WheelStimpak::begin(companion);
                d.e.call(DRINK_POTION, &args![companion, potion, 0u32, 1u32])
                    .u32()
            };
            assert_eq!(drunk, 1);
            assert_eq!(*d.casts.borrow(), vec![potion + POTION_EFFECTS]);
            assert_eq!(d.removals.borrow().len(), usize::from(!fixed));
            assert_eq!(calls_to(&d.e, RELEASE_CAST), 1);
            // Outside the wheel the drink is the game's.
            d.e.call(DRINK_POTION, &args![companion, potion, 0u32, 1u32]);
            assert_eq!(d.removals.borrow().len(), usize::from(!fixed) + 1);
            // So is another actor's inside the wheel's use.
            let other = d.e.mem.alloc(4);
            let _use = WheelStimpak::begin(other);
            d.e.call(DRINK_POTION, &args![companion, potion, 0u32, 1u32]);
            assert_eq!(d.removals.borrow().len(), usize::from(!fixed) + 2);
        }
        assert_eq!(WHEEL_COMPANION.with(Cell::get), 0);
    }

    /// No potion: no drink, inside the wheel or not.
    #[test]
    fn the_wheels_drink_of_no_potion_is_none() {
        let mut d = drinker(true);
        let companion = d.companion;
        let _use = WheelStimpak::begin(companion);
        assert_eq!(
            d.e.call(DRINK_POTION, &args![companion, 0u32, 0u32, 1u32])
                .u32(),
            0
        );
        assert!(d.casts.borrow().is_empty() && d.removals.borrow().is_empty());
    }

    /// The wheel's use marks its own run with the wheel's companion and unmarks it when it ends,
    /// a stop included (a companion with no stimpak entry: the game's use reads the default object
    /// first).
    #[test]
    fn the_wheels_use_marks_only_its_own_run() {
        let mut e = engine(&WHEEL_STIMPAK, true);
        let seen = Rc::new(Cell::new(0));
        let log = seen.clone();
        e.register_double(0x0058_db10, move |_, _| {
            log.set(WHEEL_COMPANION.with(Cell::get));
            panic!("stop after the first call");
        });
        let menu = e.mem.alloc(0x100);
        let companion = e.mem.alloc(0x10);
        e.mem.set_u32(menu + WHEEL_MENU_COMPANION, companion);
        e.set_global(PLAYER, companion + 4);
        assert!(stop(|| answered(e.call(DO_USE_STIM, &args![menu]))).is_some());
        assert_eq!(seen.get(), companion);
        assert_eq!(WHEEL_COMPANION.with(Cell::get), 0);
    }

    /// `CompanionWheelMenu::DoClick` (`007552e0`), the only caller of the stimpak use, and what
    /// the use and the button call: `Interface::IsTopMenuID`, the default object (the stimpak),
    /// `__RTDynamicCast`, the player's inventory entry for it, the companion's health and body
    /// part conditions, its magic update and value restores, the bark topic, the entry's delete,
    /// and `BSAudio::QInstance` (the button's highlight sound, the first call after the use).
    const WHEEL_DO_CLICK: u32 = 0x0075_52e0;
    const IS_TOP_MENU_ID: u32 = 0x0070_2450;
    const GET_DEFAULT_OBJECT: u32 = 0x0058_db10;
    const GET_INVENTORY_ITEM: u32 = 0x0057_6260;
    const GET_HEALTH_PERCENTAGE: u32 = 0x0089_3590;
    const GET_BODY_PART_CONDITION: u32 = 0x0064_6800;
    const UPDATE_MAGIC: u32 = 0x008c_3c40;
    const RESTORE_ACTOR_VALUE: u32 = 0x0088_b740;
    const GET_BARK_TOPIC_BY_TYPE: u32 = 0x008d_5910;
    const AUDIO_INSTANCE: u32 = 0x0045_3a70;
    /// The doubles 0.0 and 1.0 and the restore's `float` the use reads.
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const ONE_DOUBLE: u32 = 0x0101_2070;
    const RESTORE_AMOUNT: u32 = 0x0101_3974;

    /// The wheel's stimpak button clicked (button 1) for a hurt companion: the player's and the
    /// companion's removals (their `+0x17c`). The game's takes one stimpak from each; fixed, one
    /// from the player only, and the potion is cast on the companion either way. The click is
    /// stopped at its highlight sound (the test has no sound or tiles).
    fn wheel_click(fixed: bool) -> (Vec<u32>, Vec<u32>, u32, u32) {
        let mut d = drinker(fixed);
        let (companion, potion) = (d.companion, d.potion);
        let player = d.e.global::<u32>(PLAYER);
        let player_vtable = d.e.mem.alloc(0x200);
        d.e.mem.set_u32(player, player_vtable);
        d.e.mem.set_u32(player_vtable + 0x17c, REMOVE);
        let menu = d.e.mem.alloc(0x100);
        d.e.mem.set_u32(menu + WHEEL_MENU_COMPANION, companion);
        let entry = d.e.mem.alloc(0x10);
        d.e.mem.set_u32(entry + 8, potion);
        for page in [ZERO_DOUBLE, RESTORE_AMOUNT] {
            d.e.map(page & !0xfff, 0x1000);
        }
        d.e.set_global(ZERO_DOUBLE, 0.0f64);
        d.e.set_global(ONE_DOUBLE, 1.0f64);
        d.e.set_global(RESTORE_AMOUNT, 25.0f32);
        let object = d.e.mem.alloc(0x40);
        d.e.register_double(IS_TOP_MENU_ID, |_, _| 1u32.into_ret());
        d.e.register_double(GET_DEFAULT_OBJECT, move |_, _| object.into_ret());
        d.e.register_double(DYNAMIC_CAST, |_, a| a[0].into_ret());
        d.e.register_double(GET_INVENTORY_ITEM, move |_, _| entry.into_ret());
        d.e.register_double(GET_HEALTH_PERCENTAGE, |_, _| 0.5f64.into_ret());
        d.e.register_double(GET_BODY_PART_CONDITION, |_, _| 1.0f64.into_ret());
        d.e.register_double(GET_BARK_TOPIC_BY_TYPE, |_, _| 0u32.into_ret());
        for callee in [UPDATE_MAGIC, RESTORE_ACTOR_VALUE, ITEM_DELETE] {
            d.e.register_double(callee, |_, _| Ret::default());
        }
        let highlight = Rc::new(Cell::new(false));
        let reached = highlight.clone();
        d.e.register_double(AUDIO_INSTANCE, move |_, _| {
            reached.set(true);
            panic!("the button's highlight");
        });
        let stopped = stop(|| answered(d.e.call(WHEEL_DO_CLICK, &args![menu, 1u32, 0u32])));
        assert!(stopped.is_some() && highlight.get(), "{stopped:?}");
        assert_eq!(WHEEL_COMPANION.with(Cell::get), 0);
        let removals = d.removals.borrow().clone();
        let casts = d.casts.borrow().clone();
        (removals, casts, player, companion)
    }

    /// Through the wheel's own button: the game's takes the companion's stimpak as well as the
    /// player's, fixed only the player's; both cast the potion on the companion once.
    #[test]
    fn the_wheels_button_takes_one_stimpak_the_players() {
        for fixed in [false, true] {
            let (removals, casts, player, companion) = wheel_click(fixed);
            let from = |actor: u32| removals.iter().filter(|&&a| a == actor).count();
            assert_eq!(from(player), 1, "fixed {fixed}");
            assert_eq!(from(companion), usize::from(!fixed), "fixed {fixed}");
            assert_eq!(casts.len(), 1, "fixed {fixed}");
        }
    }

    /// The list's fill from a container (the interface family's native code) and what it calls
    /// here: `__RTDynamicCast`, the iterator's delete, the item's "has mods", the inventory walk
    /// and its next item, the allocator, a new item and its copy, and the list's add.
    const LIST_FILL: u32 = 0x0071_9ef0;
    const DYNAMIC_CAST: u32 = 0x00ec_43fb;
    const ITERATOR_DELETE: u32 = 0x004b_f630;
    const ITEM_HAS_MODS: u32 = 0x004b_d820;
    const INVENTORY_WALK: u32 = 0x0057_5510;
    const NEXT_ITEM: u32 = 0x004c_a330;
    const ALLOCATE: u32 = 0x0040_1000;
    const ITEM_CONSTRUCTOR: u32 = 0x0076_b630;
    const ITEM_COPY: u32 = 0x004b_c810;
    const LIST_ADD_ITEM: u32 = 0x0071_a320;

    /// A list filled from one item whose name component is `name` (`None`: none), split or not:
    /// the texts the list was given, or the stop's text.
    fn fill(
        fixed: bool,
        name: Option<&str>,
        count: i32,
        split: bool,
    ) -> Result<Vec<String>, String> {
        let mut e = engine(&NAMELESS_ITEM, fixed);
        // Set either way: a key an earlier test's engine left at the same kernel address must not
        // decide this run (the part's install sets it on when fixed).
        item_list_box::set_nameless_item_guard(&e, fixed);
        let this = e.mem.alloc(0x30);
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(this, vtable);
        e.mem.set_u32(vtable + 0x1c, 0x00c6_001c);
        e.mem.set_u32(this + 0xc, 1);
        e.mem.set_u32(this + 0x18, 1);
        let item = e.mem.alloc(0xc);
        e.mem.set_u32(item + 4, count as u32);
        let form = e.mem.alloc(0x10);
        e.mem.set_u32(item + 8, form);
        let full_name = match name {
            None => 0,
            Some(text) => {
                let chars = e.mem.alloc(0x40);
                for (i, b) in text.bytes().enumerate() {
                    e.mem.set_u8(chars + i as u32, b);
                }
                let full_name = e.mem.alloc(0xc);
                e.mem.set_u32(full_name + 4, chars);
                e.mem.set_u16(full_name + 8, text.len() as u16);
                full_name
            }
        };
        e.register_double(DYNAMIC_CAST, move |_, _| full_name.into_ret());
        for stub in [0x00c6_001c, ITERATOR_DELETE, ITEM_COPY] {
            e.register(stub, |_, _| Ret::default());
        }
        e.register(ITEM_HAS_MODS, |_, _| 0u32.into_ret());
        e.register(INVENTORY_WALK, |e, a| {
            e.mem.set_u32(a[2], 1);
            e.mem.set_u32(a[3], 1);
            Ret::default()
        });
        let handed = Rc::new(Cell::new(false));
        let once = handed.clone();
        e.register_double(NEXT_ITEM, move |_, _| {
            if once.replace(true) {
                0u32.into_ret()
            } else {
                item.into_ret()
            }
        });
        e.register(ALLOCATE, |e, _| e.mem.alloc(0xc).into_ret());
        e.register(ITEM_CONSTRUCTOR, |_, a| a[0].into_ret());
        let texts = Rc::new(std::cell::RefCell::new(Vec::new()));
        let log = texts.clone();
        e.register_double(LIST_ADD_ITEM, move |e, a| {
            let mut text = String::new();
            let mut at = a[2];
            while e.mem.u8(at) != 0 {
                text.push(e.mem.u8(at) as char);
                at += 1;
            }
            log.borrow_mut().push(text);
            0u32.into_ret()
        });
        let args = args![this, 1u32, 0u32, 0u32, 0u32, u32::from(split), 0u32];
        let stopped = stop(|| answered(e.call(LIST_FILL, &args)));
        // The switch is the run's: off again before this engine (and its run's key) goes.
        item_list_box::set_nameless_item_guard(&e, false);
        let out = texts.borrow().clone();
        match stopped {
            None => Ok(out),
            Some(text) => Err(text),
        }
    }

    /// An item whose form has no name component: the game's fill stops reading the name at
    /// address 4; fixed it is listed blank, once per unit when split.
    #[test]
    fn a_nameless_item_is_listed_blank() {
        for split in [false, true] {
            let stopped = fill(false, None, 1, split).unwrap_err();
            assert!(stopped.contains("00000004"), "{stopped}");
        }
        assert_eq!(fill(true, None, 1, false), Ok(vec![String::new()]));
        assert_eq!(fill(true, None, 3, true), Ok(vec![String::new(); 3]));
    }

    /// A named item is listed by its name, fixed or not.
    #[test]
    fn a_named_item_is_listed_as_the_game_lists_it() {
        for split in [false, true] {
            let game = fill(false, Some("Stimpak"), 2, split);
            assert_eq!(fill(true, Some("Stimpak"), 2, split), game);
            let want = if split { 2 } else { 1 };
            assert_eq!(game, Ok(vec!["Stimpak".to_string(); want]));
        }
    }

    /// The part registers nothing: the fill stays the interface family's native code, and the
    /// family keeps its direct calls (a body registered at the fill would send the whole family by
    /// address). Its switch is its run's own: another run's fill is the game's.
    #[test]
    fn the_nameless_item_part_is_a_switch_of_its_run() {
        assert!(NAMELESS_ITEM.addresses.is_empty());
        let other = Engine::new();
        item_list_box::set_nameless_item_guard(&other, false);
        let mut e = Engine::new();
        let family = engine::engine_typed::interface::FAMILY;
        let before = e.typed_direct(family, LIST_FILL);
        (NAMELESS_ITEM.install)(&mut e);
        assert_eq!(e.typed_direct(family, LIST_FILL), before);
        assert!(item_list_box::nameless_item_guard_on(&e));
        assert!(
            !item_list_box::nameless_item_guard_on(&other),
            "another run's switch"
        );
        let stopped = fill(false, None, 1, false).unwrap_err();
        assert!(stopped.contains("00000004"), "{stopped}");
        item_list_box::set_nameless_item_guard(&e, false);
        assert!(!item_list_box::nameless_item_guard_on(&e));
    }
}
