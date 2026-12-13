//! The telekinesis listeners (`magic::bhk_telekinesis_listener`) against their translations.
//!
//! What stands in: the reference's vtable, the body and filter setters, the RTTI cast, the
//! listener array and its count and elements, the allocator and constructor, and the finish
//! helper. The walk reaches its unit's own functions, so its test names the magic family and
//! lets them run natively.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::magic::{self, bhk_telekinesis_listener as listener};

use listener::BhkTelekinesisListener;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ok(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// A listener whose slot +0xc is a double, with reference, body and filter set.
fn make_listener(e: &mut Engine, reference: u32) -> u32 {
    let vtable = e.mem.alloc(0x20);
    e.mem.set_u32(vtable + 0xc, 0x0300_000c);
    e.register(0x0300_000c, ok);
    let this = e.mem.alloc(0x1c);
    e.mem.set_u32(this, vtable);
    e.mem.set_u32(this + 0xc, reference);
    e.mem.set_u32(this + 0x10, 0x6000);
    e.mem.set_u32(this + 0x14, 0x0f0f);
    this
}

#[test]
fn finish_restores_the_filter_and_the_fade_node() {
    Diff::new(entry!(
        0x0080_7a10,
        listener::bhk_telekinesis_listener_finish(Ptr<BhkTelekinesisListener>, u32)
    ))
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let reference = {
            let vtable = e.mem.alloc(0x200);
            e.mem.set_u32(vtable + 0x1d0, 0x0300_01d0);
            let reference = e.mem.alloc(8);
            e.mem.set_u32(reference, vtable);
            reference
        };
        e.register(0x0300_01d0, |_, _| ret(0x7000));
        let fade_node = if case.word(0) != 0 { 0x7100 } else { 0 };
        e.register_double(0x00ec_43fb, move |_, _| ret(fade_node));
        for addr in [0x00b4_dec0, 0x0062_6cb0, 0x0080_7cb0] {
            e.register(addr, ok);
        }
        let this = make_listener(e, reference);
        vec![this, 0x77]
    })
    .run()
    .assert_same();
}

#[test]
fn remove_finishes_each_listener_and_restarts_at_one() {
    Diff::new(entry!(
        0x0080_7ac0,
        listener::bhk_telekinesis_listener_remove_telekinesis_listeners(u32)
    ))
    .family_with_doubles(&magic::MAGIC)
    .setup(|e, _| {
        let owner = e.mem.alloc(0x220);
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(owner + 0x214, array);
        e.register_double(0x004a_e750, move |_, _| ret(owner));
        // Three elements; the second is a listener.
        let elements = e.mem.alloc(12);
        e.mem.set_u32(elements, 0x10);
        e.mem.set_u32(elements + 4, 0x20);
        e.mem.set_u32(elements + 8, 0x30);
        e.register(0x0096_a350, |_, _| ret(3));
        e.register_double(0x0062_9ab0, move |_, a| (elements + 4 * a[1]).into_ret());
        let first = make_listener(e, 0);
        e.register_double(0x00ec_43fb, move |_, a| {
            (if a[0] == 0x20 { first } else { 0 }).into_ret()
        });
        e.register(0x0062_6cb0, ok);
        // Finishing takes the listener out of the array.
        e.register_double(0x0080_7cb0, move |e, _| {
            e.mem.set_u32(elements + 4, 0x30);
            Ret::default()
        });
        vec![0x99]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00807b50_makes_the_array_once() {
    Diff::new(entry!(0x0080_7b50, listener::fn_00807b50(u32) -> u32))
        .inputs(&[Input::Flag, Input::Flag])
        .max_cases(16)
        .setup(|e, case| {
            let this = e.mem.alloc(0x220);
            if case.word(0) != 0 {
                e.mem.set_u32(this + 0x214, 0x7004);
            }
            let allocate = if case.word(1) != 0 { 0x7000 } else { 0 };
            e.register_double(0x0080_7bf0, move |_, _| ret(allocate));
            e.register(0x0080_7c50, |_, a| ret(a[0] + 4));
            vec![this]
        })
        .run()
        .assert_same();
}
