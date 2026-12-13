//! The interface family: the game's menus, its Pip-Boy, the HUD's menu side and the interface
//! manager's static wrappers (`fallout/interface`, the translations in `engine-fallout-interface`),
//! native file by file. Each function does the exe's work in the exe's order: the calls it makes to
//! functions no family types stay calls by address (a function a fix or a built-in may replace,
//! `overridable.tsv`, always by address), the family's functions and the other families' typed ones
//! are called through `typed_call!`, and what the exe calls but is a plain read or store of memory
//! (a getter, a setter, the manager singleton, the menu by class) is done in place.
//!
//! - [`interface_cpp`] and [`interface_cpp_p3`]: the interface unit's functions from
//!   the start up to `00705a90` and from `00709b50` on: the static `Interface::` wrappers over the interface
//!   manager (menu ids on the stack, the Pip-Boy's state, the console, the faders, the HUD and map
//!   menu forwards), the camera frustum set-up and a `BSSimpleArray<Tile::Value *>`'s constructor
//!   and destructors.
//! - [`interface_ranges`]: the unnamed `run_*` ranges of the same unit: the small constructors,
//!   destructors, getters and helpers between and after the named functions (the menu packer's
//!   arrays and records, the inventory's hot-key models, the vector deleting destructors, the map
//!   menu's flag, the rendered terminal, a boolean setting, the blackjack, book, character
//!   generation, companion wheel, credits, dialog, loading, level-up, message and player name
//!   entry menus, the shell sort and the list's bubble pass).
//! - [`interface_cpp_p2`]: the same unit from `00705a90` up to `00709b50`: more of the static
//!   wrappers (the loading, hacking, computers and level-up menus' creation, save and load, the roots,
//!   the screen sizes, timers, the enter stack, model files, rendered menus, the queued menu opens),
//!   the tab line's layout, the item card's stats text, and the `Tile`, `TileRect` and `TileMenu`
//!   type names, constructors and deleting destructors.
//! - [`menu_manager`]: the menu manager unit up to `00721060`: `MenuManager` (its instance, the menu
//!   factory, reloading, deleting, the frontmost menu, whether a menu is open) and the constructors,
//!   destructors, classes and tile attaching of the menus the factory makes that were emitted there.
//! - [`menu_manager_p2`]: the same unit from `00721060` to its end: the six `ListBox<T>` instances
//!   (construction, emptying, sorting, highlighting and its moves, the indices, the highlight box,
//!   the scroll steps, the unfiltered count) and the pages' `BSSimpleArray`s.
//! - [`item_list_box`]: the `ListBox<ItemChange *>` instance (the inventory-style lists: adding,
//!   removing an item or a group, synchronizing, the highlight box, the scroll steps, the unfiltered
//!   count) and the item lists' helpers (the fill from a reference's inventory, the sorts'
//!   comparisons, the filters by form type, a word setting, a `BSSimpleArray<Tile *>`'s destructor).
//! - [`small_units`]: a destructor of an object with two string lists, the word-sized elements'
//!   placement loop, a list box's item count, and an object with a string, a flags byte and a tile
//!   value.
//! - [`stats_menu`]: the stats menu's unit, its first part: the status data list's clean-ups, the
//!   fade object, the idle, the pages, the actor values, perks, healing options and mode, the
//!   SPECIAL and skill rows, the face image, the radiation meter, the sorts and availability
//!   callbacks, the status data list's `Register` (with JIP LN's G107 seam) and two list boxes'
//!   `AddItem`.
//! - [`map_menu`]: the map menu's unit, its first part: the five `ListBox<T *>` instances of the
//!   Pip-Boy's data pages (quests, notes, radio stations, objectives, challenges) over the template's
//!   bodies, with their `SetEnabled`, `Filter` and last tile, the notes' list state saved and
//!   restored, the list box helpers emitted there and the menu's `BSSimpleArray` of strings.
//! - [`map_menu_p2`]: the map menu's unit, its second part: the menu's life (`Create`, the
//!   constructor and destructors, `UpdateMenu`), its small members, the data pages (the current
//!   page, the notes, challenges, quests and radio stations with their filters and sorts, the radio
//!   waveform), the string array's removal and the conversation's deleting destructor.
//! - [`map_menu_p3`]: the map menu's unit, its third part: the idle, the enter and leave of the data
//!   pages, the note's and challenge's loads and the note's sounds, the marker under the cursor, the
//!   coordinates, the wheel and the zoom, the world and local maps, the quest, companion and player
//!   markers, the waypoint path and the local map's making step. `DoClick`, `DoGamepad`,
//!   `AddMapIcons` and `AddCompanionMarkers` stay translated (extenders patch or hook them).
//! - [`menutopic`]: the dialogue topic menu's `MenuTopicManager` and `MenuTopic` functions (the
//!   topic lists, the current topic, the greeting, the fill and the speech challenge) and the
//!   older save format's reader and writer of a `MenuTopic`.
//! - [`conversation`], [`dialogue_item`], [`dialogue_response`] and [`dialogue_run`]: the
//!   conversation of dialogue items and the items and responses it holds, from the same
//!   folder's other units: their life, their queries, their sound precache, and the older and
//!   newer save formats' size, writer and reader of each.
//!
//! **Floats.** The menus run on the main thread ([`Threads::Main`]), at the float precision the
//! exe's main thread computes in once Direct3D set it: plain `f32` (the camera frustum's products;
//! a product by one of the exe's double factors is exact in an `f64` and rounded once to the float).
//! The item card's ratios, the screen ratio and the tab line's share take a double operand of the
//! exe's (a constant, an integer loaded whole): each such step is the `f64` result rounded once to the
//! float, the 24-bit step; so do the list boxes' scroll steps (a whole count times a float, a float
//! over the whole number of steps). The rest are stores of integers as floats, and the menu
//! manager's compares of tile traits (a float against a float or a double, exact either way).

use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::AbiFn;

pub mod barter_menu;
pub mod blackjack_menu;
pub mod caravan_menu;
pub mod companion_wheel_menu;
pub mod conversation;
pub mod dialogue_item;
pub mod dialogue_response;
pub mod dialogue_run;
pub mod hotkeys_wheel;
pub mod interface_cpp;
pub mod interface_cpp_p2;
pub mod interface_cpp_p3;
pub mod interface_ranges;
pub mod item_list_box;
pub mod item_mod_menu;
pub mod lock_pick_menu;
pub mod map_menu;
pub mod map_menu_p2;
pub mod map_menu_p3;
pub mod menu_console;
pub mod menu_manager;
pub mod menu_manager_p2;
pub mod menutopic;
pub mod player_name_entry_menu;
pub mod quantity_menu;
pub mod repair_menu;
pub mod repair_services_menu;
pub mod roulette_menu;
pub mod small_units;
pub mod stats_menu;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(44);

/// `NV_TYPED=interface`. Native code, so on by its differential tests and planted mutants (the
/// native-code rule of 2026-11-11) unless `NV_TYPED` says otherwise.
pub static INTERFACE: Family = Family {
    name: "interface",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Main,
    stage2: false,
    funcs,
};

/// The family's functions, by exe address: each file's list.
fn funcs() -> Vec<(u32, AbiFn)> {
    let mut all = barter_menu::funcs();
    all.extend(blackjack_menu::funcs());
    all.extend(caravan_menu::funcs());
    all.extend(companion_wheel_menu::funcs());
    all.extend(conversation::funcs());
    all.extend(dialogue_item::funcs());
    all.extend(dialogue_response::funcs());
    all.extend(dialogue_run::funcs());
    all.extend(interface_cpp::funcs());
    all.extend(hotkeys_wheel::funcs());
    all.extend(interface_cpp_p2::funcs());
    all.extend(interface_cpp_p3::funcs());
    all.extend(interface_ranges::funcs());
    all.extend(repair_services_menu::funcs());
    all.extend(roulette_menu::funcs());
    all.extend(menu_manager::funcs());
    all.extend(menu_manager_p2::funcs());
    all.extend(player_name_entry_menu::funcs());
    all.extend(quantity_menu::funcs());
    all.extend(repair_menu::funcs());
    all.extend(item_list_box::funcs());
    all.extend(item_mod_menu::funcs());
    all.extend(lock_pick_menu::funcs());
    all.extend(menu_console::funcs());
    all.extend(small_units::funcs());
    all.extend(stats_menu::funcs());
    all.extend(map_menu::funcs());
    all.extend(map_menu_p2::funcs());
    all.extend(map_menu_p3::funcs());
    all.extend(menutopic::funcs());
    all
}

/// A double result as the float the exe stores.
#[allow(clippy::cast_possible_truncation)]
pub(crate) fn narrow(value: f64) -> f32 {
    value as f32
}

/// A count of words as the guest's 32-bit word (counts here are a few words).
#[allow(clippy::cast_possible_truncation)]
pub(crate) fn word(count: usize) -> u32 {
    count as u32
}

/// The low word of a 64-bit result (`_ftol2`'s `EAX`).
#[allow(clippy::cast_possible_truncation)]
pub(crate) fn low_dword(value: u64) -> u32 {
    value as u32
}

/// The low word of a 64-bit integer store, read as a signed dword (what `FISTP qword` leaves there).
#[allow(clippy::cast_possible_truncation)]
pub(crate) fn low_dword_signed(value: i64) -> i32 {
    value as i32
}

/// An integer's bits as the guest's unsigned word (what a trait or format argument takes).
#[allow(clippy::cast_sign_loss)]
pub(crate) fn bits(value: i32) -> u32 {
    value as u32
}
