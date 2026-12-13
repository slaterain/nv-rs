//! The detect life effects (`magic::detect_life_effect`) against their translations.
//!
//! What stands in: the base destructor, the effect's vtable slot, the allocator and
//! constructor, the target object and its reference slot, the player pointer and the clear
//! helper. The scalar deleting destructor reaches its unit's destructor, so its test names the
//! magic family.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::magic::{self, detect_life_effect as effect};

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ok(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

#[test]
fn fn_0080cd90_stores_the_vtable_then_forwards_this() {
    Diff::new(entry!(0x0080_cd90, effect::fn_0080cd90(Ptr)))
        .setup(|e, _| {
            let this = e.mem.alloc(8);
            e.mem.write(this, &[0xcd; 8]);
            // The double copies the vtable word it finds when it runs to `+4`.
            e.register(0x0080_d930, |e, a| {
                let seen = e.mem.u32(a[0]);
                e.mem.set_u32(a[0] + 4, seen);
                Ret::default()
            });
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn scalar_deleting_destructor_deletes_only_with_bit_0() {
    Diff::new(entry!(
        0x0080_cd60,
        effect::detect_life_effect_scalar_deleting_destructor(Ptr, u32) -> u32
    ))
    .family_with_doubles(&magic::MAGIC)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = e.mem.alloc(0x4c);
        e.register(0x0080_d930, ok);
        e.register(0x0040_1030, ok);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn copy_allocates_constructs_and_copies_data() {
    Diff::new(entry!(0x0080_cdb0, effect::detect_life_effect_copy(Ptr) -> u32))
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let vtable = e.mem.alloc(0x60);
            e.mem.set_u32(vtable + 0x44, vtable + 0x44);
            e.register(vtable + 0x44, ok);
            let this = e.mem.alloc(0x4c);
            e.mem.set_u32(this, vtable);
            e.mem.set_u32(this + 8, 0x08);
            e.mem.set_u32(this + 0xc, 0x0c);
            e.mem.set_u32(this + 0x28, 0x28);
            let made = case.word(0) != 0;
            e.register_double(0x0040_1000, move |_, _| ret(if made { 0x9000 } else { 0 }));
            e.register(0x0080_cd30, |_, _| ret(0x9004));
            vec![this]
        })
        .run()
        .assert_same();
}

/// The world of start and finish: the player pointer, the target object whose slot +4 is the
/// reference, and the helpers.
fn rig(e: &mut Engine, reference: u32) -> u32 {
    e.map(0x011d_e000, 0x1000);
    e.set_global(0x011d_ea3c, 0x0700_0000u32);
    let target = object(e, &[(4, reference)]);
    e.register_double(0x0059_bb30, move |_, _| ret(target));
    for addr in [0x0082_c000, 0x0082_c810, 0x0080_cec0] {
        e.register(addr, ok);
    }
    let vtable = e.mem.alloc(0x60);
    let this = e.mem.alloc(0x4c);
    e.mem.set_u32(this, vtable);
    this
}

/// An object whose vtable slots answer the given words; each slot's double sits at the slot's
/// own address.
fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x100);
    for (offset, value) in slots {
        let value = *value;
        e.mem.set_u32(vtable + offset, vtable + offset);
        e.register_double(vtable + offset, move |_, _| ret(value));
    }
    let this = e.mem.alloc(0x100);
    e.mem.set_u32(this, vtable);
    this
}

#[test]
fn start_clears_for_the_player_only() {
    Diff::new(entry!(0x0080_ce60, effect::detect_life_effect_start(Ptr)))
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let reference = if case.word(0) != 0 {
                0x0700_0000
            } else {
                0x0700_0004
            };
            vec![rig(e, reference)]
        })
        .run()
        .assert_same();
}

#[test]
fn finish_clears_for_the_player_only() {
    Diff::new(entry!(0x0080_d0e0, effect::detect_life_effect_finish(Ptr)))
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let reference = if case.word(0) != 0 {
                0x0700_0000
            } else {
                0x0700_0004
            };
            vec![rig(e, reference)]
        })
        .run()
        .assert_same();
}
