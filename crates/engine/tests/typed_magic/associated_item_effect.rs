//! The associated-item effects (`magic::associated_item_effect`) against their translations.
//!
//! What stands in: the effect's vtable slot +0x44, the `ActiveEffect` base methods, the
//! constructor, the allocator, the RTTI cast, the save-load game's numeric-id readers and
//! writers and the form lookup. The effect's own save function reaches the leaf family's
//! getter, so that test names the leaf family and lets it run natively.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::magic::associated_item_effect::{self as effect, AssociatedItemEffect};

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ok(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// An effect of 0x4c bytes whose vtable slot +0x44 is a double, with the base-class callees
/// doubled and the save-load game pointer set.
fn rig(e: &mut Engine) -> u32 {
    e.map(0x011d_e000, 0x1000);
    e.set_global(0x011d_e45c, 0x0500_0000u32);
    let vtable = e.mem.alloc(0x60);
    e.mem.set_u32(vtable + 0x44, 0x0300_0044);
    e.register(0x0300_0044, |_, _| ret(0));
    let this = e.mem.alloc(0x4c);
    e.mem.set_u32(this, vtable);
    for addr in [0x0080_4090, 0x0080_50d0, 0x0080_5330, 0x0080_5670] {
        e.register(addr, ok);
    }
    this
}

#[test]
fn copy_allocates_constructs_and_copies_data() {
    Diff::new(entry!(
        0x0080_6ca0,
        effect::associated_item_effect_copy(Ptr<AssociatedItemEffect>) -> u32
    ))
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = rig(e);
        e.mem.set_u32(this + 8, 0x08);
        e.mem.set_u32(this + 0xc, 0x0c);
        e.mem.set_u32(this + 0x28, 0x28);
        let block = e.mem.alloc(0x4c);
        let made = case.word(0) != 0;
        e.register_double(0x0040_1000, move |_, _| ret(if made { block } else { 0 }));
        e.register(0x0080_6c20, |_, a| ret(a[0] + 4));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn copy_data_copies_the_item_only_into_an_associated_item_effect() {
    Diff::new(entry!(
        0x0080_6d50,
        effect::associated_item_effect_copy_data(Ptr<AssociatedItemEffect>, u32)
    ))
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = rig(e);
        e.mem.set_u32(this + 0x48, 0x4848);
        let target = e.mem.alloc(0x4c);
        let cast = case.word(0) != 0;
        e.register_double(0x00ec_43fb, move |_, _| ret(if cast { target } else { 0 }));
        vec![this, target]
    })
    .run()
    .assert_same();
}

#[test]
fn save_game_writes_the_item_id_after_the_effect() {
    Diff::new(entry!(
        0x0080_6de0,
        effect::associated_item_effect_save_game(Ptr<AssociatedItemEffect>, u32)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = rig(e);
        let item = e.mem.alloc(0x10);
        e.mem.set_u32(item + 0xc, 0x99);
        e.mem
            .set_u32(this + 0x48, if case.word(0) != 0 { item } else { 0 });
        e.register(0x0085_7a10, ok);
        vec![this, 0x77]
    })
    .run()
    .assert_same();
}

#[test]
fn load_game_reads_the_item_id() {
    Diff::new(entry!(
        0x0080_6e30,
        effect::associated_item_effect_load_game(Ptr<AssociatedItemEffect>, u32)
    ))
    .setup(|e, _| {
        let this = rig(e);
        e.register(0x0085_7aa0, |e, a| {
            e.mem.set_u32(a[1], 0x4242);
            Ret::default()
        });
        vec![this, 0x77]
    })
    .run()
    .assert_same();
}

#[test]
fn init_load_game_resolves_a_set_item() {
    Diff::new(entry!(
        0x0080_6e70,
        effect::associated_item_effect_init_load_game(Ptr<AssociatedItemEffect>, u32)
    ))
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = rig(e);
        e.mem
            .set_u32(this + 0x48, if case.word(0) != 0 { 0x4242 } else { 0 });
        e.register(0x0048_39c0, |_, _| ret(0x9000));
        vec![this, 0x77]
    })
    .run()
    .assert_same();
}
