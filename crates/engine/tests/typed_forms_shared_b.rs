//! The differential test of the forms family's component collection walks, the actor data's
//! buffered save and faction functions, and the small component members
//! (`engine_typed::forms::{component_collection, actor_data_factions, component_members}`) against
//! their translations.
//!
//! The world: objects filled with `0x6b` and distinct fields, components and forms whose vtable
//! slots are stand-ins, factions at fixed addresses, and doubles for the callees by address. Each
//! double answers a word the case sets ([`ANSWERS`]), so the answers vary from case to case.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::dispatch::DISPATCH;
use engine_typed::forms::{actor_data_factions, component_collection, component_members, FORMS};

/// The doubles' answers: one word per callee, at `ANSWERS + 4 * index`.
const ANSWERS: u32 = 0x0400_0000;
/// The stand-ins of the vtable slots.
const STAND_INS: u32 = 0x00ff_6000;
const COMPONENT_VTABLE: u32 = 0x0400_1000;
const FORM_VTABLE: u32 = 0x0400_1100;
/// The fixed factions (each 0x100 bytes; flags at +0x34).
const FACTIONS: u32 = 0x0500_0000;
const FACTION_A: u32 = FACTIONS;
const FACTION_B: u32 = FACTIONS + 0x100;
const FACTION_C: u32 = FACTIONS + 0x200;
const FACTION_D: u32 = FACTIONS + 0x300;
const FACTION_FLAGS: u32 = 0x34;
const PLAYER_REFERENCE: u32 = 0x011d_ea3c;
const BGS_SAVE_LOAD_GAME: u32 = 0x011d_df38;

/// The one-line bodies the native code does in place: left out of the translation's calls.
const IN_PLACE: &[u32] = &[
    0x0042_8110, // a save buffer's save kind
    0x0042_80f0, // its bits
    0x0046_1580, // the base flags' test
    0x005d_8a70, // the faction list's head
    0x0041_81e0, // a reference's base object
    0x0040_2d30, // the base component's constructor
    0x0096_a2d0, // the empty list's
    0x008c_71b0, // the store of a word (`SetFlagBit`'s change flags)
];

const SLOTS: u32 = 0x26;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn answer_at(index: u32) -> u32 {
    ANSWERS + 4 * index
}

/// A double at `addr` answering the word at [`answer_at`]`(index)`, after storing its first two
/// words beside it so a wrong word shows in memory too.
fn answered(e: &mut Engine, addr: u32, index: u32) {
    e.register_double(addr, move |e, a| {
        let seen = answer_at(0x100 + 2 * index);
        e.mem.set_u32(seen, a.first().copied().unwrap_or(0));
        e.mem.set_u32(seen + 4, a.get(1).copied().unwrap_or(0));
        ret(e.mem.u32(answer_at(index)))
    });
}

fn world(e: &mut Engine) {
    e.map(ANSWERS, 0x2000);
    e.map(FACTIONS, 0x1000);
    e.map(0x011d_d000, 0x2000);
    for i in 0..0x400 {
        e.mem.set_u32(FACTIONS + 4 * i, 0x6b6b_6b6b ^ i);
    }
    // Slots 0x0 to 0x0c of a component; slots 0x48 and 0x4c of a form.
    let component_slots: Vec<u32> = (0..4).map(|i| STAND_INS + 0x10 * i).collect();
    e.put_vtable(COMPONENT_VTABLE, &component_slots);
    let mut form_slots = vec![0u32; 0x14];
    form_slots[0x12] = STAND_INS + 0x100;
    form_slots[0x13] = STAND_INS + 0x110;
    e.put_vtable(FORM_VTABLE, &form_slots);
    for (i, s) in component_slots.into_iter().enumerate() {
        // Each component answers the word at +4 of itself (its compare answer).
        e.register_double(s, move |e, a| {
            let seen = e.mem.u32(a[0] + 8).wrapping_add(i as u32 + 1);
            e.mem.set_u32(a[0] + 8, seen);
            ret(e.mem.u32(a[0] + 4))
        });
    }
    answered(e, STAND_INS + 0x100, 0x20);
    answered(e, STAND_INS + 0x110, 0x21);
}

fn fill(e: &mut Engine, size: u32) -> u32 {
    let block = e.mem.alloc(size);
    for i in 0..size / 4 {
        e.mem.set_u32(block + 4 * i, 0x6b6b_6b6b);
    }
    block
}

trait Base {
    fn b(self) -> Diff;
    fn flag_setter(self) -> Diff;
    fn constructor(self, initialize: Option<u32>) -> Diff;
    fn destructor(self) -> Diff;
}

impl Base for Diff {
    fn b(self) -> Diff {
        base(self)
    }
    fn flag_setter(self) -> Diff {
        faction_flag_setter(self)
    }
    fn constructor(self, initialize: Option<u32>) -> Diff {
        constructor(self, initialize)
    }
    fn destructor(self) -> Diff {
        destructor(self)
    }
}

fn base(d: Diff) -> Diff {
    d.family(&FORMS)
        .family(&leaf::LEAVES)
        .family(&DISPATCH)
        .ignore_calls(IN_PLACE)
}

// ---- The component collection ----

/// Which slots hold a component: none, all, the first and the last, every third, the last only.
const LAYOUTS: &[u32] = &[0, 1, 2, 3, 4];

fn has_slot(layout: u32, slot: u32) -> bool {
    match layout {
        0 => false,
        1 => true,
        2 => slot == 0 || slot == SLOTS - 1,
        3 => slot % 3 == 1,
        _ => slot == SLOTS - 1,
    }
}

/// A collection of `layout`'s components; each answers `compare(slot)` and starts a count at +8.
fn collection(e: &mut Engine, layout: u32, compare: impl Fn(u32) -> u32) -> u32 {
    let array = fill(e, SLOTS * 4);
    for slot in 0..SLOTS {
        let word = if has_slot(layout, slot) {
            let c = fill(e, 0x10);
            e.mem.set_u32(c, COMPONENT_VTABLE);
            e.mem.set_u32(c + 4, compare(slot));
            e.mem.set_u32(c + 8, 0x1000 * slot);
            c
        } else {
            0
        };
        e.mem.set_u32(array + 4 * slot, word);
    }
    array
}

/// What a component's compare answers: never, `AL` 0 with `EAH` set, at slot 19, at the last slot.
const COMPARES: &[u32] = &[0, 1, 2, 3];

fn compare_answer(mode: u32, slot: u32) -> u32 {
    match mode {
        0 => 0,
        1 => 0x100,
        2 => u32::from(slot == 19),
        _ => {
            if slot == SLOTS - 1 {
                0xff
            } else {
                0x6b00
            }
        }
    }
}

#[test]
fn collection_initialize_all() {
    Diff::new(entry!(
        0x0047_c560,
        component_collection::initialize_all(u32)
    ))
    .b()
    .inputs(&[Input::Of(LAYOUTS)])
    .setup(|e, case| {
        world(e);
        vec![collection(e, case.word(0), |_| 0)]
    })
    .run()
    .assert_same();
}

#[test]
fn collection_clear_all() {
    Diff::new(entry!(0x0047_c5b0, component_collection::clear_all(u32)))
        .b()
        .inputs(&[Input::Of(LAYOUTS)])
        .setup(|e, case| {
            world(e);
            vec![collection(e, case.word(0), |_| 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn collection_copy_all() {
    Diff::new(entry!(
        0x0047_c600,
        component_collection::copy_all(u32, u32)
    ))
    .b()
    .inputs(&[Input::Of(LAYOUTS), Input::Of(LAYOUTS), Input::Flag])
    .setup(|e, case| {
        world(e);
        let this = collection(e, case.word(0), |_| 0);
        let other = collection(e, case.word(1), |_| 0);
        vec![this, if case.word(2) != 0 { other } else { 0 }]
    })
    .run()
    .assert_same();
}

#[test]
fn collection_differs() {
    Diff::new(entry!(0x0047_c670, component_collection::differs(u32, u32) -> bool))
        .b()
        .inputs(&[
            Input::Of(LAYOUTS),
            Input::Of(LAYOUTS),
            Input::Of(COMPARES),
            Input::Flag,
        ])
        .max_cases(400)
        .setup(|e, case| {
            world(e);
            let mode = case.word(2);
            let this = collection(e, case.word(0), |slot| compare_answer(mode, slot));
            let other = collection(e, case.word(1), |slot| compare_answer(mode, slot));
            vec![this, if case.word(3) != 0 { other } else { 0 }]
        })
        .run()
        .assert_same();
}

// ---- The actor data and its factions ----

const SAVE_KINDS: &[u32] = &[0, 2, 3, 0xffff_fffd, 0xffff_ffff, 0x0100_0002];
const BASE_FLAGS: &[u32] = &[0, 1, 0x6b6b_6b6a, 0xffff_ffff];

/// An actor base data component at +0x30 of a form (vtable [`FORM_VTABLE`]), its base flags.
fn actor_data(e: &mut Engine, flags: u32) -> u32 {
    let form = fill(e, 0x30 + 0x34);
    e.mem.set_u32(form, FORM_VTABLE);
    let this = form + 0x30;
    for i in 0..0x18 {
        e.mem.set_u8(this + 4 + i, (0x31 + 5 * i) as u8);
    }
    e.mem.set_u32(this + 4, flags);
    this
}

fn save_buffer(e: &mut Engine, kind: u32) -> u32 {
    let buffer = fill(e, 0x20);
    e.mem.set_u32(buffer + 0x17, kind);
    buffer
}

#[test]
fn actor_data_save_to_buffer() {
    Diff::new(entry!(
        0x0047_ea30,
        actor_data_factions::save_to_buffer(u32, u32)
    ))
    .b()
    .inputs(&[Input::Of(SAVE_KINDS), Input::Of(BASE_FLAGS)])
    .setup(|e, case| {
        world(e);
        answered(e, 0x0086_5e50, 0);
        e.mem.set_u32(answer_at(0), 0x5a5a_0001);
        let this = actor_data(e, case.word(1));
        vec![this, save_buffer(e, case.word(0))]
    })
    .run()
    .assert_same();
}

#[test]
fn actor_data_load_from_buffer() {
    Diff::new(entry!(
        0x0047_ea70,
        actor_data_factions::load_from_buffer(u32, u32)
    ))
    .b()
    .inputs(&[
        Input::Of(SAVE_KINDS),
        Input::Of(BASE_FLAGS),
        // The flags the read brings, whether the form cast finds the form, `GetChange`'s answer.
        Input::Of(&[0, 1, 0x0000_0101, 0xffff_fffe]),
        Input::Flag,
        Input::Of(&[0, 1, 0x100]),
    ])
    .max_cases(300)
    .setup(|e, case| {
        world(e);
        let this = actor_data(e, case.word(1));
        let loaded = case.word(2);
        e.register_double(0x0086_4980, move |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[1] + i, (0x77 + 3 * i) as u8);
            }
            e.mem.set_u32(a[1], loaded);
            ret(a[0])
        });
        answered(e, 0x00ec_43fb, 1);
        e.mem.set_u32(
            answer_at(1),
            if case.word(3) != 0 { this - 0x30 } else { 0 },
        );
        answered(e, 0x0084_a6d0, 2);
        e.mem.set_u32(answer_at(2), case.word(4));
        e.mem.set_u32(BGS_SAVE_LOAD_GAME, 0x0bad_5a1e);
        vec![this, save_buffer(e, case.word(0))]
    })
    .run()
    .assert_same();
}

/// A faction list's items: none, A B C, A (null) C, A A B A, C D.
const LISTS: &[u32] = &[0, 1, 2, 3, 4];

fn list_items(list: u32) -> &'static [u32] {
    match list {
        0 => &[0],
        1 => &[FACTION_A, FACTION_B, FACTION_C],
        2 => &[FACTION_A, 0, FACTION_C],
        3 => &[FACTION_A, FACTION_A, FACTION_B, FACTION_A],
        _ => &[FACTION_C, FACTION_D],
    }
}

/// An actor base data with the list's items (each a `FACTION_RANK` of the faction and a rank
/// byte) from its head node at +0x2c.
fn with_factions(e: &mut Engine, list: u32, rank: u8) -> u32 {
    let this = actor_data(e, 0x6b6b_6b6b);
    let mut node = this + 0x2c;
    let items = list_items(list);
    for (i, faction) in items.iter().enumerate() {
        let item = if *faction == 0 {
            0
        } else {
            let r = fill(e, 8);
            e.mem.set_u32(r, *faction);
            e.mem.set_u8(r + 4, rank.wrapping_add(i as u8));
            r
        };
        e.mem.set_u32(node, item);
        let next = if i + 1 < items.len() { fill(e, 8) } else { 0 };
        e.mem.set_u32(node + 4, next);
        node = next;
    }
    this
}

#[test]
fn actor_data_flag_player_factions() {
    Diff::new(entry!(
        0x0047_ead0,
        actor_data_factions::flag_player_factions(u32, u32)
    ))
    .b()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 0xffff_ffff]),
        Input::Of(LISTS),
        // The player's own list, and which factions have flag 8 (never matched).
        Input::Of(&[0, 1, 3, 4]),
        Input::Of(&[0, 8, 0xffff_fff7]),
    ])
    .max_cases(400)
    .setup(|e, case| {
        world(e);
        e.mem.set_u32(FACTION_A + FACTION_FLAGS, case.word(3));
        e.mem.set_u32(FACTION_C + FACTION_FLAGS, !case.word(3));
        let this = with_factions(e, case.word(1), 1);
        let player_data = with_factions(e, case.word(2), 0xfe);
        let player = fill(e, 0x24);
        e.mem.set_u32(player + 0x20, player_data - 0x30);
        e.mem.set_u32(PLAYER_REFERENCE, player);
        answered(e, 0x005f_c970, 3);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

fn faction_flag_setter(d: Diff) -> Diff {
    d.b()
        .inputs(&[Input::Of(&[0, 1, 0xff, 0x100, 0x6b6b_6b01])])
        .setup(|e, case| {
            world(e);
            answered(e, 0x005f_c970, 3);
            vec![FACTION_B, case.word(0)]
        })
}

#[test]
fn faction_set_flag_10() {
    Diff::new(entry!(
        0x0047_eb90,
        actor_data_factions::set_flag_10(u32, u8)
    ))
    .flag_setter()
    .run()
    .assert_same();
}

#[test]
fn faction_set_flag_40() {
    Diff::new(entry!(
        0x0047_ebb0,
        actor_data_factions::set_flag_40(u32, u8)
    ))
    .flag_setter()
    .run()
    .assert_same();
}

#[test]
fn faction_set_flag_20() {
    Diff::new(entry!(
        0x0047_ebd0,
        actor_data_factions::set_flag_20(u32, u8)
    ))
    .flag_setter()
    .run()
    .assert_same();
}

#[test]
fn actor_data_has_faction() {
    Diff::new(entry!(0x0047_ebf0, actor_data_factions::has_faction(u32, u32) -> bool))
        .b()
        .inputs(&[
            Input::Of(LISTS),
            Input::Of(&[FACTION_A, FACTION_B, FACTION_C, FACTION_D, 0]),
        ])
        .setup(|e, case| {
            world(e);
            vec![with_factions(e, case.word(0), 3), case.word(1)]
        })
        .run()
        .assert_same();
}

// ---- Component members ----

fn component(e: &mut Engine, size: u32) -> u32 {
    let c = fill(e, size);
    for i in 0..size {
        e.mem.set_u8(c + i, (0x13 + 11 * i) as u8);
    }
    c
}

fn constructor(d: Diff, initialize: Option<u32>) -> Diff {
    d.b().setup(move |e, _| {
        world(e);
        if let Some(init) = initialize {
            answered(e, init, 4);
        }
        vec![component(e, 0x10)]
    })
}

fn destructor(d: Diff) -> Diff {
    d.b().setup(|e, _| {
        world(e);
        vec![component(e, 0x10)]
    })
}

#[test]
fn members_construct_attack_damage() {
    Diff::new(entry!(0x0047_fdc0, component_members::construct_attack_damage(u32) -> u32))
        .constructor(Some(0x0047_fe10))
        .run()
        .assert_same();
}

#[test]
fn members_construct_attributes() {
    Diff::new(entry!(0x0047_ff70, component_members::construct_attributes(u32) -> u32))
        .constructor(None)
        .run()
        .assert_same();
}

#[test]
fn members_construct_description() {
    Diff::new(entry!(0x0048_2c50, component_members::construct_description(u32) -> u32))
        .constructor(Some(0x0048_2c80))
        .run()
        .assert_same();
}

#[test]
fn members_construct_enchantable() {
    Diff::new(entry!(0x0048_30a0, component_members::construct_enchantable(u32) -> u32))
        .constructor(Some(0x0048_30d0))
        .run()
        .assert_same();
}

#[test]
fn members_destruct_attack_damage() {
    Diff::new(entry!(
        0x0047_fdf0,
        component_members::destruct_attack_damage(u32)
    ))
    .destructor()
    .run()
    .assert_same();
}

#[test]
fn members_destruct_attributes() {
    Diff::new(entry!(
        0x0047_ffa0,
        component_members::destruct_attributes(u32)
    ))
    .destructor()
    .run()
    .assert_same();
}

#[test]
fn members_set_attack_damage() {
    Diff::new(entry!(
        0x0047_ff50,
        component_members::set_attack_damage(u32, u16)
    ))
    .b()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        vec![component(e, 0x10), case.word(0)]
    })
    .run()
    .assert_same();
}

const SEXES: &[u32] = &[0, 1, 2, 0xffff_ffff];

/// The answers of the file name test: per call in order, from the case's word.
fn name_test(e: &mut Engine, case: &Case, at: usize) {
    let answers = case.word(at);
    e.mem.set_u32(answer_at(5), answers);
    // The string's length (`004048e0`), which the native string part length (`0048cee0`) asks.
    e.register_double(0x0040_48e0, |e, a| {
        let left = e.mem.u32(answer_at(5));
        e.mem.set_u32(answer_at(5), left >> 8);
        e.mem.set_u32(answer_at(0x180), a[0]);
        ret(left & 0xff)
    });
}

#[test]
fn members_icon_text() {
    Diff::new(entry!(0x0048_1230, component_members::icon_text(u32, u32) -> u32))
        .b()
        .inputs(&[Input::Of(SEXES), Input::Of(&[0, 1, 0x0100, 0x0101])])
        .setup(|e, case| {
            world(e);
            name_test(e, case, 1);
            answered(e, 0x0040_8da0, 6);
            e.mem.set_u32(answer_at(6), 0x0101_1584 ^ case.word(1));
            vec![component(e, 0xdc), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn members_message_icon_text() {
    Diff::new(entry!(0x0048_1280, component_members::message_icon_text(u32, u32) -> u32))
        .b()
        .inputs(&[Input::Of(SEXES), Input::Of(&[0, 1, 0x0100, 0x0101])])
        .setup(|e, case| {
            world(e);
            name_test(e, case, 1);
            answered(e, 0x0047_a300, 7);
            e.mem.set_u32(answer_at(7), 0x0202_0000 ^ case.word(1));
            vec![component(e, 0xdc), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn members_message_icon_has_name() {
    Diff::new(entry!(0x0048_12d0, component_members::message_icon_has_name(u32) -> u32))
        .b()
        .inputs(&[Input::Of(&[0, 1, 0xff])])
        .setup(|e, case| {
            world(e);
            name_test(e, case, 0);
            vec![component(e, 0x10)]
        })
        .run()
        .assert_same();
}

#[test]
fn members_find_substring() {
    Diff::new(entry!(0x0048_12f0, component_members::find_substring(u32, u32) -> u32))
        .b()
        .inputs(&[Input::Of(&[0x1234, 0x0300_0010]), Input::Of(&[0, 0x5678])])
        .setup(|e, case| {
            world(e);
            answered(e, 0x00ec_7750, 8);
            e.mem.set_u32(answer_at(8), case.word(0) ^ case.word(1));
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

/// Container lists of items whose keys (+4) are: none, 1 2 1, 7 7 7, 1 2 3, 4 (null) 4, 5 6 5 6.
const KEY_LISTS: &[u32] = &[0, 1, 2, 3, 4, 5];

fn keys(list: u32) -> &'static [u32] {
    match list {
        0 => &[0],
        1 => &[1, 2, 1],
        2 => &[7, 7, 7],
        3 => &[1, 2, 3],
        4 => &[4, 0, 4],
        _ => &[5, 6, 5, 6],
    }
}

/// The list doubles as the exe's bodies do them. The add (`005ae3d0`) puts the item at the front:
/// a null item adds nothing, an empty head takes it, otherwise a new node holds the head's old item
/// and next and the head the new item (`005ae44f`-`005ae46c`); the head is read for any non-null
/// item, so a null list stops. The removal (`00905330`) skips a null item or an empty list and
/// unlinks the first node from the given one on whose item equals it: the head takes the second
/// node's words (or is cleared when alone), a later node is unlinked; the node let go has its next
/// cleared.
fn list_doubles(e: &mut Engine) {
    e.register_double(0x005a_e3d0, |e, a| {
        let item = e.mem.u32(a[1]);
        if item == 0 {
            return ret(0);
        }
        let head = a[0];
        if e.mem.u32(head) == 0 {
            e.mem.set_u32(head, item);
            return ret(0);
        }
        let fresh = fill(e, 8);
        e.mem.set_u32(fresh, e.mem.u32(head));
        e.mem.set_u32(fresh + 4, e.mem.u32(head + 4));
        e.mem.set_u32(head + 4, fresh);
        e.mem.set_u32(head, item);
        ret(0)
    });
    e.register_double(0x0090_5330, |e, a| {
        let item = e.mem.u32(a[1]);
        let head = a[0];
        if item == 0 || (e.mem.u32(head + 4) == 0 && e.mem.u32(head) == 0) {
            return ret(0);
        }
        let (mut node, mut previous) = (head, head);
        while node != 0 && e.mem.u32(node) != item {
            previous = node;
            node = e.mem.u32(node + 4);
        }
        if node == 0 {
            return ret(0);
        }
        if node == head {
            let second = e.mem.u32(head + 4);
            if second == 0 {
                e.mem.set_u32(head, 0);
            } else {
                e.mem.set_u32(head + 4, e.mem.u32(second + 4));
                e.mem.set_u32(head, e.mem.u32(second));
                e.mem.set_u32(second + 4, 0);
            }
        } else {
            e.mem.set_u32(previous + 4, e.mem.u32(node + 4));
            e.mem.set_u32(node + 4, 0);
        }
        ret(0)
    });
}

#[test]
fn members_unique_items() {
    Diff::new(entry!(0x0048_2b00, component_members::unique_items(u32) -> u32))
        .b()
        .goes_by_address(&[0x0040_1000])
        .inputs(&[Input::Of(KEY_LISTS), Input::Flag])
        // A failed allocation leaves a null list, which the add reads for a non-null first item.
        .expect_stops(|case| case.word(1) == 0 && case.word(0) != 0)
        .setup(|e, case| {
            world(e);
            list_doubles(e);
            let block = fill(e, 8);
            answered(e, 0x0040_1000, 9);
            e.mem
                .set_u32(answer_at(9), if case.word(1) != 0 { block } else { 0 });
            let this = fill(e, 0xc);
            let mut node = this + 4;
            let list = keys(case.word(0));
            for (i, key) in list.iter().enumerate() {
                let item = if *key == 0 {
                    0
                } else {
                    let item = fill(e, 8);
                    e.mem.set_u32(item + 4, *key);
                    item
                };
                e.mem.set_u32(node, item);
                let next = if i + 1 < list.len() { fill(e, 8) } else { 0 };
                e.mem.set_u32(node + 4, next);
                node = next;
            }
            vec![this]
        })
        .run()
        .assert_same();
}

/// The add puts each item at the front, so the new list is the source reversed, and the removal
/// keeps the first of each key in that order: from items of keys 5 6 5 6, the fourth item (6) then
/// the third (5), the second node's next null.
#[test]
fn members_unique_items_keeps_front_inserted_items() {
    let mut e = Engine::new();
    e.set_call_budget(Some(100_000));
    list_doubles(&mut e);
    let this = fill(&mut e, 0xc);
    let mut items = vec![];
    let mut node = this + 4;
    for (i, key) in keys(5).iter().enumerate() {
        let item = fill(&mut e, 8);
        e.mem.set_u32(item + 4, *key);
        items.push(item);
        e.mem.set_u32(node, item);
        let next = if i + 1 < 4 { fill(&mut e, 8) } else { 0 };
        e.mem.set_u32(node + 4, next);
        node = next;
    }
    let list = component_members::unique_items(&mut e, this);
    assert_eq!(e.mem.u32(list), items[3]);
    let second = e.mem.u32(list + 4);
    assert_ne!(second, 0);
    assert_eq!(e.mem.u32(second), items[2]);
    assert_eq!(e.mem.u32(second + 4), 0);
}

#[test]
fn members_destruct_map_base() {
    Diff::new(entry!(
        0x0048_6a60,
        component_members::destruct_map_base(u32)
    ))
    .b()
    .setup(|e, _| {
        world(e);
        // The removal leaves a new bucket array behind: the free has to read it after.
        e.register_double(0x0043_8af0, |e, a| {
            e.mem.set_u32(a[0] + 8, 0x0777_0000);
            ret(0)
        });
        answered(e, 0x00aa_10f0, 10);
        vec![component(e, 0x10)]
    })
    .run()
    .assert_same();
}

#[test]
fn members_string_map_base_scalar_deleting_destructor() {
    Diff::new(entry!(0x0048_6f10, component_members::string_map_base_scalar_deleting_destructor(u32, u32) -> u32))
    .b()
    .goes_by_address(&[0x0040_1030, 0x0048_6c80])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_fffe, 0xffff_ffff])])
    .setup(|e, case| {
        world(e);
        answered(e, 0x0048_6c80, 11);
        answered(e, 0x0040_1030, 12);
        vec![component(e, 0x10), case.word(0)]
    })
    .run()
    .assert_same();
}
