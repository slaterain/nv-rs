//! The differential tests of the point3 blend interpolator's remaining methods
//! (`engine_typed::animation::point3_blend`) against their translations: the point3 support test,
//! the factory, the destructor, the clone, the binary methods, equality and the viewer strings.
//!
//! The world: the exe's constants the interpolator reads (the invalid point, the class RTTI and the
//! point value's name), a stand-in interpolator whose vtable slot answers its own word, and doubles
//! of the base-class methods, the point helpers and the allocator the code calls by address.
//!
//! The methods copy the point as words and compare its lanes through the x87, so every comparison
//! runs bit for bit under both control words (the animation family is `Threads::Both`).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{self, point3_blend};

const VT_SLOTS: u32 = 0x100;
const ONE: u32 = 0x3f80_0000;
const HALF: u32 = 0x3f00_0000;
/// `-FLT_MAX`, the invalid marker; a quiet and a signalling NaN.
const LOWEST: u32 = 0xff7f_ffff;
const NAN: u32 = 0x7fc0_0000;
const SNAN: u32 = 0x7f80_0001;

/// The exe's data the interpolator reads: the invalid point and the class RTTI.
const NO_POINT: u32 = 0x011a_9424;
const RTTI: u32 = 0x011f_406c;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn words(e: &mut Engine, at: u32, w: &[u32]) {
    for (i, v) in (0u32..).zip(w) {
        e.mem.set_u32(at + 4 * i, *v);
    }
}

fn block(e: &mut Engine, size: u32, w: &[u32]) -> u32 {
    let a = e.mem.alloc(size.max(4 * w.len() as u32));
    words(e, a, w);
    a
}

/// The exe's data: the invalid point and the class RTTI.
fn world(e: &mut Engine) {
    e.map(0x011a_9000, 0x1000);
    e.map(0x011f_4000, 0x1000);
    words(e, NO_POINT, &[LOWEST; 3]);
    e.mem.set_u32(RTTI, 0x0109_8000);
}

#[test]
fn point3_blend_interpolator_is_correct_type() {
    // The (unread) blend; the interpolator's answer.
    Diff::new(entry!(
        0x00a5_5a60,
        point3_blend::interpolator_is_correct_type(Ptr, Ptr) -> bool
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 0x1000]), Input::Of(&[0, 1, 0x100])])
    .setup(|e, c| {
        let slots: Vec<u32> = (0..VT_SLOTS / 4).map(|i| 0x7500_0000 + 4 * i).collect();
        e.put_vtable(0x7400_0000, &slots);
        e.register(0x7500_00b0, |e, a| ret(e.mem.u32(a[0] + 4)));
        let interpolator = e.mem.alloc(8);
        e.mem.set_u32(interpolator, 0x7400_0000);
        e.mem.set_u32(interpolator + 4, c.word(1));
        vec![c.word(0), interpolator]
    })
    .run()
    .assert_same();
}

#[test]
fn point3_blend_create() {
    // Whether the allocation succeeds.
    Diff::new(entry!(0x00a5_5a80, point3_blend::create() -> Ptr))
        .family(&animation::ANIMATION)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            let allocated = c.word(0) != 0;
            e.register_double(0x00aa_13e0, move |e, a| {
                if allocated {
                    ret(e.mem.alloc(a[0]))
                } else {
                    ret(0)
                }
            });
            // Junk the construction must replace.
            e.register(0x00a3_6890, |e, a| {
                e.mem.set_u32(a[0], 0xdead_beef);
                for i in 0..3 {
                    e.mem.set_u32(a[0] + 0x30 + 4 * i, 0xdead_beef);
                }
                e.mem.set_u8(a[0] + 0x3c, 0x77);
                Ret::default()
            });
            vec![]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn point3_blend_save_binary() {
    Diff::new(entry!(0x00a5_5ad0, point3_blend::save_binary(Ptr, Ptr)))
        .setup(|e, _| {
            world(e);
            e.register(0x00a3_7ec0, |_, _| Ret::default());
            e.register(0x00a6_9780, |e, a| {
                for i in 0..3 {
                    let w = e.mem.u32(a[0] + 4 * i);
                    e.mem.set_u32(a[1] + 4 * i, w);
                }
                Ret::default()
            });
            let this = block(e, 0x40, &[0x5555_5555; 16]);
            words(e, this + 0x30, &[LOWEST, 0x4000_0000, NAN]);
            let stream = block(e, 0x20, &[0x7777_7777; 8]);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn point3_blend_scalar_deleting_destructor() {
    // The object; the flags (bit 0 decides the delete).
    Diff::new(entry!(
        0x00a5_5b00,
        point3_blend::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .inputs(&[
        Input::Of(&[0x5000, 0x6000]),
        Input::Of(&[0, 1, 2, 0xffff_fffe, 0xffff_ffff]),
    ])
    .setup(|e, c| {
        e.register(0x00a3_7170, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        vec![c.word(0), c.word(1)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn point3_blend_create_clone() {
    // Whether the allocation succeeds; the cloning word; the "has value" byte.
    Diff::new(entry!(
        0x00a5_5b20,
        point3_blend::create_clone(Ptr, Ptr) -> Ptr
    ))
    .inputs(&[Input::Flag, Input::Word, Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        // The clone's writes when the allocation fails reach the null page, as in the exe.
        e.map(0, 0x1000);
        let allocated = c.word(0) != 0;
        e.register_double(0x00aa_13e0, move |e, a| {
            if allocated {
                ret(e.mem.alloc(a[0]))
            } else {
                ret(0)
            }
        });
        // Junk the construction must replace.
        e.register(0x00a3_6890, |e, a| {
            e.mem.set_u32(a[0], 0xdead_beef);
            for i in 0..3 {
                e.mem.set_u32(a[0] + 0x30 + 4 * i, 0xdead_beef);
            }
            e.mem.set_u8(a[0] + 0x3c, 0x77);
            Ret::default()
        });
        e.register(0x00a3_7510, |e, a| {
            e.mem.set_u32(a[1] + 0x10, 0xabcdef);
            Ret::default()
        });
        let this = block(e, 0x40, &[0x5555_5555; 16]);
        words(e, this + 0x30, &[LOWEST, NAN, 0x4048_0000]);
        e.mem.set_u8(this + 0x3c, c.word(2) as u8);
        vec![this, c.word(1)]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn point3_blend_load_binary() {
    // The point the stream gives, lane by lane: the invalid point's lanes, NaNs, zeros, ordinary
    // values.
    Diff::new(entry!(0x00a5_5e60, point3_blend::load_binary(Ptr, Ptr)))
        .inputs(&[
            Input::Of(&[LOWEST, NAN, SNAN, 0, ONE]),
            Input::Of(&[LOWEST, NAN, SNAN, 0, HALF]),
            Input::Of(&[LOWEST, NAN, SNAN, 0x8000_0000, ONE]),
        ])
        .setup(|e, c| {
            world(e);
            e.register(0x00a3_7980, |e, a| {
                e.mem.set_u32(a[0] + 0x10, 0x1111_1111);
                Ret::default()
            });
            e.register(0x00a5_9be0, |e, a| {
                for i in 0..3 {
                    let w = e.mem.u32(a[1] + 4 * i);
                    e.mem.set_u32(a[0] + 4 * i, w);
                }
                Ret::default()
            });
            let this = block(e, 0x40, &[0x5555_5555; 16]);
            e.mem.set_u8(this + 0x3c, 0);
            let stream = block(e, 0x10, &[c.word(0), c.word(1), c.word(2), 0]);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn point3_blend_is_equal() {
    // The base class's answer; whether the points match; two floats.
    Diff::new(entry!(0x00a5_5ec0, point3_blend::is_equal(Ptr, Ptr) -> bool))
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::F32,
            Input::F32,
        ])
        .setup(|e, c| {
            world(e);
            e.register(0x00a3_6fd0, |e, a| ret(e.mem.u32(a[0] + 8)));
            e.register(0x0043_9090, |e, a| {
                let differs = (0..3).any(|i| e.mem.u32(a[0] + 4 * i) != e.mem.u32(a[1] + 4 * i));
                ret(u32::from(differs))
            });
            let this = block(e, 0x40, &[0x5555_5555; 16]);
            let other = block(e, 0x40, &[0x5555_5555; 16]);
            e.mem.set_u32(this + 8, c.word(0));
            for i in 0..3u32 {
                let w = c.f32(2 + (i % 2) as usize).to_bits();
                e.mem.set_u32(this + 0x30 + 4 * i, w);
                let o = if c.word(1) == 1 { w } else { w ^ 1 };
                e.mem.set_u32(other + 0x30 + 4 * i, o);
            }
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn point3_blend_get_viewer_strings() {
    // The strings array's size and capacity; the class name's string; the array's grow step; the
    // point value's string.
    Diff::new(entry!(
        0x00a5_5ef0,
        point3_blend::get_viewer_strings(Ptr, Ptr)
    ))
    .inputs(&[
        Input::Of(&[
            0x0002_0004,
            0x0003_0003,
            0x0004_0000,
            0x0000_0005,
            0xffff_0000,
            0x0001_ffff,
        ]),
        Input::Of(&[0x7777_0001, 0, 0xffff_ffff]),
        Input::Of(&[0, 5, 0xffff]),
        Input::Of(&[0x1234_5678, 0, 0xffff_ffff]),
    ])
    .setup(|e, c| {
        world(e);
        e.register(0x00a3_8080, |_, _| Ret::default());
        let class_text = c.word(1);
        e.register_double(0x00a7_d330, move |_, _| class_text.into_ret());
        let point_text = c.word(3);
        e.register_double(0x00a5_9af0, move |_, _| point_text.into_ret());
        e.register(0x0096_ad30, |e, a| {
            e.mem.set_u32(a[0] + 0x18, a[1]);
            Ret::default()
        });
        e.register(0x0096_ae90, |e, a| {
            e.mem.set_u32(a[0] + 0x10, e.mem.u32(a[2]));
            e.mem.set_u32(a[0] + 0x14, a[1]);
            Ret::default()
        });
        let this = block(e, 0x40, &[0x5555_5555; 16]);
        let strings = block(e, 0x20, &[0x7777_7777; 8]);
        e.mem.set_u16(strings + 8, (c.word(0) >> 16) as u16);
        e.mem.set_u16(strings + 0xa, c.word(0) as u16);
        e.mem.set_u16(strings + 0xe, c.word(2) as u16);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
