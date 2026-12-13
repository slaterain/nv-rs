//! The lock effects (`magic::lock_effect`) against their translations.
//!
//! What stands in: the allocator, the effect's constructor and vtable slot, the target's
//! non-actor cast, the reference's lock methods, the magnitude and the CRT's truncation. The
//! start reaches `ActiveEffect::Dispel` and `_ftol2` as typed calls, so those two go by address
//! here (their direct branches run in the active effect and CRT tests) and no family is named.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::x87::fistp_chop;
use engine_typed::magic::{self, lock_effect as effect};

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ok(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// An object whose vtable maps the given slots (byte offset, target's answer).
fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x600);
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
fn copy_allocates_constructs_and_copies_data() {
    Diff::new(entry!(0x0080_f3c0, effect::lock_effect_copy(Ptr) -> u32))
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let this = object(e, &[(0x44, 0)]);
            e.mem.set_u32(this + 8, 0x08);
            e.mem.set_u32(this + 0xc, 0x0c);
            e.mem.set_u32(this + 0x28, 0x28);
            let made = case.word(0) != 0;
            let block = e.mem.alloc(0x48);
            e.register_double(0x0040_1000, move |_, _| ret(if made { block } else { 0 }));
            e.register(0x0080_f390, |_, a| ret(a[0]));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn start_locks_the_reference_or_dispels() {
    Diff::new(entry!(0x0080_f470, effect::lock_effect_start(Ptr)))
        .goes_by_address(&[0x0080_4210, 0x00ec_62c0])
        .inputs(&[
            Input::Flag,
            Input::Flag,
            Input::Of(&[0, 1, 2, 3]),
            Input::F64,
        ])
        .max_cases(64)
        .setup(|e, case| {
            let has_target = case.word(0) != 0;
            let has_reference = case.word(1) != 0;
            let flags = case.word(2);
            let magnitude = case.f64(3);
            let target = e.mem.alloc(0x28);
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(target + 0xc, vtable);
            e.mem.set_u32(vtable + 4, vtable + 4);
            e.register_double(vtable + 4, move |_, _| {
                ret(if has_reference { 0x7000 } else { 0 })
            });
            e.register_double(0x0059_bb30, |_, _| ret(0x6000));
            e.register_double(0x00ec_43fb, move |_, _| {
                ret(if has_target { target } else { 0 })
            });
            let old = e.mem.alloc(0xc);
            e.mem.set_u8(old + 8, flags as u8);
            e.register_double(0x0056_9160, move |_, _| {
                ret(if flags == 0 { 0 } else { old })
            });
            let lock = e.mem.alloc(0xc);
            e.register_double(0x0056_90a0, move |_, _| ret(lock));
            e.register_double(0x0049_5460, move |_, _| Ret {
                st0: magnitude,
                ..Ret::default()
            });
            e.register_double(0x00ec_62c0, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                fistp_chop(value).into_ret()
            });
            e.register(0x0057_89b0, ok);
            e.register(0x0056_9250, ok);
            e.register(0x0080_4210, ok);
            vec![e.mem.alloc(0x48)]
        })
        .run()
        .assert_same();
}
