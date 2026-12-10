//! The differential tests of the animation family's `BSBipNode` functions the bip node's unit
//! leaves (`engine_typed::animation::bip`): the thread's update state, the point and matrix copies
//! and the bip-only update.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation;

const VTABLE: u32 = 0x7000_0000;
const SLOT_UPDATE: u32 = 0x7100_0094;
const MULTI_TARGET_RTTI: u32 = 0x011f_36bc;
const TREAD_RTTI: u32 = 0x011f_36e4;

/// The `typed_call!` addresses that go by address here: their direct branches run in other tests.
const BY_ADDRESS: &[u32] = &[
    0x0043_b230, // dispatch: the first controller
    0x0043_d410, // game update: the update data's constructor
    0x0045_bad0, // multibound: the exact-RTTI test
    0x004a_8a90, // dispatch: the next controller
    0x004e_ff50, // dispatch: the object controllers' update
];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

#[test]
fn bip_set_update_state() {
    Diff::new(entry!(0x004f_0020, animation::bip::set_update_state(u32)))
        .inputs(&[Input::Word])
        .setup(|_, case| vec![case.word(0)])
        .family(&animation::ANIMATION)
        .goes_by_address(BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn bip_copy_point() {
    Diff::new(entry!(
        0x004f_00e0,
        animation::bip::copy_bip_point(Ptr, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 0x1111, 0xffff_ffff])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x98);
        for i in 0..0x26u32 {
            e.mem.set_u32(this + 4 * i, 0xaaaa_aaaa);
        }
        let point = e.mem.alloc(0xc);
        for i in 0..3u32 {
            e.mem.set_u32(point + 4 * i, case.word(0) ^ i);
        }
        vec![this, point]
    })
    .family(&animation::ANIMATION)
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn bip_copy_matrix() {
    Diff::new(entry!(
        0x004f_0110,
        animation::bip::copy_bip_matrix(Ptr, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 0x1111, 0xffff_ffff])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x98);
        for i in 0..0x26u32 {
            e.mem.set_u32(this + 4 * i, 0xaaaa_aaaa);
        }
        let matrix = e.mem.alloc(0x24);
        for i in 0..9u32 {
            e.mem.set_u32(matrix + 4 * i, case.word(0) ^ i);
        }
        vec![this, matrix]
    })
    .family(&animation::ANIMATION)
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn bip_update_bip_only() {
    Diff::new(entry!(
        0x004e_fe80,
        animation::bip::update_bip_only(Ptr, f32, Ptr)
    ))
    .translation_calls_plainly(&[0x004f_0020])
    .goes_by_address(&[
        0x0043_b230,
        0x004a_8a90,
        0x0045_bad0,
        0x0043_d410,
        0x004e_ff50,
    ])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0x3f80_0000, 0x7f80_0001]),
        Input::Flag,
    ])
    .setup(|e, case| {
        let mut table = vec![0u32; 0x98 / 4];
        table[0x94 / 4] = SLOT_UPDATE;
        e.put_vtable(VTABLE, &table);
        e.register(SLOT_UPDATE, |_, _| Ret::default());
        e.register(0x0043_b230, |e, a| ret(e.mem.u32(a[0] + 0x40)));
        e.register(0x004a_8a90, |e, a| ret(e.mem.u32(a[0] + 0x40)));
        e.register(0x0045_bad0, |e, a| {
            ret(u32::from(e.mem.u32(a[1] + 0x44) == a[0]))
        });
        e.register(0x0043_d410, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            e.mem.set_u32(a[0] + 4, a[2]);
            e.mem.set_u32(a[0] + 8, a[3]);
            ret(a[0])
        });
        e.register(0x004e_ff50, |e, a| {
            e.mem.set_u32(0x0300_0000, a[0]);
            e.mem.set_u32(0x0300_0004, a[2]);
            Ret::default()
        });
        e.map(0x0300_0000, 0x1000);
        let this = e.mem.alloc(0x50);
        e.mem.set_u32(this, VTABLE);
        // The controller chain: each controller's next at +0x40, its RTTI at +0x44.
        let plain = e.mem.alloc(0x50);
        e.mem.set_u32(plain, VTABLE);
        let second = e.mem.alloc(0x50);
        e.mem.set_u32(second, VTABLE);
        e.mem.set_u32(second + 0x44, MULTI_TARGET_RTTI);
        e.mem.set_u32(plain + 0x40, second);
        let tread = e.mem.alloc(0x50);
        e.mem.set_u32(tread, VTABLE);
        e.mem.set_u32(tread + 0x44, TREAD_RTTI);
        e.mem.set_u32(tread + 0x40, plain);
        let multi = e.mem.alloc(0x50);
        e.mem.set_u32(multi, VTABLE);
        e.mem.set_u32(multi + 0x44, MULTI_TARGET_RTTI);
        e.mem.set_u32(multi + 0x40, tread);
        e.mem.set_u32(
            this + 0x40,
            match case.word(0) {
                0 => 0,
                1 => plain,
                2 => multi,
                _ => tread,
            },
        );
        let node = if case.word(2) != 0 {
            let n = e.mem.alloc(0x50);
            e.mem.set_u32(n, VTABLE);
            n
        } else {
            0
        };
        vec![this, case.word(1), node]
    })
    .family(&animation::ANIMATION)
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}
