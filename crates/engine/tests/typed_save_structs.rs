//! The differential test of every typed function of the save family's stat structs
//! (`engine_typed::save::structs`) against its translation: the form-type index tables, the stats
//! map's constructor/destructor chain, the arithmetic of its report blocks, the `SavedFormData`
//! records and the `NiTMap` that holds them.
//!
//! The world: the globals the exe keeps the index tables and the save manager in, the map and
//! list objects with their vtables, stand-ins that log the calls and answer from their object,
//! and the buffers the report writes into.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::save::{self, structs};

const LOG: u32 = 0x0300_0000;
const MAX_CALLS: usize = 0x400;
/// The answer the stand-ins read from their object.
const ANSWER: u32 = 0x0300_1000;
/// The vtable slot addresses the stand-in objects answer from.
const VT_FN: u32 = 0x00ff_2000;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn log(e: &mut Engine, tag: u32, word: u32) {
    let n = e.mem.u32(LOG + 4);
    assert!(n < MAX_CALLS as u32, "the log overflows: a loop ran away");
    let at = LOG + 8 + n * 8;
    e.mem.set_u32(at, tag);
    e.mem.set_u32(at + 4, word);
    e.mem.set_u32(LOG + 4, n + 1);
}

fn block(e: &mut Engine, size: u32, words: &[u32]) -> u32 {
    let at = e.mem.alloc(size.max(4 * words.len() as u32));
    for (i, w) in words.iter().enumerate() {
        e.mem.set_u32(at + 4 * i as u32, *w);
    }
    at
}

/// The stand-in for a callee: logs its first word and answers the word at [`ANSWER`].
fn slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0xee, a.first().copied().unwrap_or(0));
    ret(e.mem.u32(ANSWER))
}

/// Registers [`slot`] at each address.
fn answering(e: &mut Engine, addresses: &[u32]) {
    for address in addresses {
        e.register(*address, slot);
    }
}

/// A vtable whose slots are stand-ins, and an object with it.
fn object(e: &mut Engine, size: u32, slots: &[u32]) -> u32 {
    let vtable = e.mem.alloc(0x200);
    for slot in slots {
        e.mem.set_u32(vtable + *slot, VT_FN + *slot);
        e.register(VT_FN + *slot, slot_fn);
    }
    let o = block(e, size, &[vtable]);
    o
}

/// The stand-in for a vtable slot: answers 0 for a delete, 1 for a flag test, a name for a getter.
fn slot_fn(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0xf0, a.first().copied().unwrap_or(0));
    ret(0)
}

/// The world: the log, the data segment, the allocator and the free.
fn world(e: &mut Engine) {
    e.map(LOG, 0x40 + MAX_CALLS as u32 * 8);
    e.mem.set_u32(LOG + 4, 0);
    e.map(0x011a_2000, 0x1000);
    e.map(0x011d_e000, 0x1000);
    e.map(0x011d_d000, 0x1000);
    e.map(0x011c_3000, 0x1000);
    e.register(0x0040_1000, |e, a| {
        ret(e.mem.alloc(a[0].min(0x1000).max(4)))
    });
    e.register(0x0040_1030, |e, a| {
        log(e, 0x1030, a[0]);
        ret(0)
    });
    e.register(0x00aa_1070, |e, a| {
        ret(e.mem.alloc(a[0].min(0x1000).max(4)))
    });
    e.register(0x00aa_10f0, |e, a| {
        log(e, 0x10f0, a[0]);
        ret(0)
    });
    e.register(0x0040_3d30, |e, a| {
        for i in 0..a[2].min(0x1000) {
            e.mem.set_u8(a[0] + i, a[1] as u8);
        }
        Ret::default()
    });
}

#[test]
fn structs_00853dc0() {
    Diff::new(entry!(0x00853dc0, structs::fn_00853dc0(Ptr) -> u32))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![block(
                e,
                0x14,
                &[0, 0, 0, c.word(0), c.word(0).wrapping_mul(3)],
            )]
        })
        .run()
        .assert_same();
}

#[test]
fn structs_008547f0() {
    Diff::new(entry!(0x008547f0, structs::fn_008547f0(Ptr) -> u32))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![block(
                e,
                0x14,
                &[0, 0, c.word(0), c.word(0).wrapping_mul(3), c.word(0) >> 1],
            )]
        })
        .run()
        .assert_same();
}

#[test]
fn structs_00854810() {
    Diff::new(entry!(0x00854810, structs::fn_00854810(Ptr) -> u32))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            let words = [0u32; 0x102];
            let mut words = words.to_vec();
            words.push(c.word(0));
            words.push(c.word(0).wrapping_mul(5));
            vec![block(e, 0x10c, &words)]
        })
        .run()
        .assert_same();
}

#[test]
fn structs_00854830() {
    Diff::new(entry!(0x00854830, structs::fn_00854830(Ptr) -> Ptr))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![block(e, 0x18, &[c.word(0); 6])]
        })
        .run()
        .assert_same();
}

#[test]
fn structs_00854880() {
    Diff::new(entry!(0x00854880, structs::fn_00854880(Ptr, u32, u32, u32)))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word, Input::Word, Input::Word])
        .setup(|e, c| {
            world(e);
            let this = block(e, 0x18, &[1, 0x100, 0x200, 0x300, 0x7fff_ffff, 0]);
            vec![this, c.word(0), c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn structs_00854900() {
    Diff::new(entry!(0x00854900, structs::fn_00854900(Ptr) -> u32))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![block(
                e,
                0x10,
                &[0, c.word(0), c.word(0) << 1, c.word(0) >> 1],
            )]
        })
        .run()
        .assert_same();
}

#[test]
fn structs_00854920() {
    Diff::new(entry!(0x00854920, structs::fn_00854920(Ptr) -> f32))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, c| {
            world(e);
            vec![block(
                e,
                0x10,
                &[c.word(0), c.word(1), c.word(0), c.word(1)],
            )]
        })
        .run()
        .assert_same();
}

#[test]
fn structs_00854960() {
    Diff::new(entry!(0x00854960, structs::fn_00854960(Ptr, Ptr) -> i32))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, c| {
            world(e);
            vec![
                block(e, 0x14, &[0, 0, c.word(0), 0, 0]),
                block(e, 0x14, &[0, 0, c.word(1), 0, 0]),
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn structs_00854bc0() {
    Diff::new(entry!(0x00854bc0, structs::fn_00854bc0(Ptr, Ptr) -> i32))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, c| {
            world(e);
            let mut a = vec![0u32; 0x102];
            a.push(c.word(0));
            let mut b = vec![0u32; 0x102];
            b.push(c.word(1));
            vec![block(e, 0x10c, &a), block(e, 0x10c, &b)]
        })
        .run()
        .assert_same();
}

#[test]
fn structs_00854af0() {
    Diff::new(entry!(0x00854af0, structs::fn_00854af0(Ptr) -> Ptr))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            world(e);
            e.register(0x0044dee0, |e, a| {
                log(e, 0xdee0, a[0]);
                Ret::default()
            });
            vec![block(e, 0x10, &[0; 4])]
        })
        .run()
        .assert_same();
}

#[test]
fn structs_00854b80() {
    Diff::new(entry!(0x00854b80, structs::fn_00854b80(Ptr, Ptr)))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            e.register(0x0044a670, |e, a| {
                log(e, 0x4a670, a[0]);
                ret(7)
            });
            e.register(0x0047_3180, |e, a| {
                log(e, 0x73180, a[0]);
                log(e, 0x73181, a[1]);
                log(e, 0x73182, a[2]);
                Ret::default()
            });
            let this = block(e, 0x20, &[0; 8]);
            if c.word(0) != 0 {
                let file = block(e, 0x10, &[0; 4]);
                e.mem.set_u32(this + 0x18, file);
            }
            vec![this, block(e, 0x10, &[0x4142_4344; 4])]
        })
        .run()
        .assert_same();
}

#[test]
fn structs_00854ce0() {
    Diff::new(entry!(0x00854ce0, structs::fn_00854ce0(Ptr, u32) -> Ptr))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            let count = c.word(0) & 7;
            vec![block(e, 0x10, &[0; 4]), count]
        })
        .run()
        .assert_same();
}

#[test]
fn structs_00854db0() {
    Diff::new(entry!(0x00854db0, structs::fn_00854db0(Ptr)))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            world(e);
            e.register(0x0043_8af0, |e, a| {
                log(e, 0x8af0, a[0]);
                Ret::default()
            });
            let this = block(e, 0x10, &[0, 0, 0x1234, 0]);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn structs_00854d50() {
    Diff::new(entry!(0x00854d50, structs::fn_00854d50(Ptr)))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            world(e);
            e.register(0x0043_8af0, |e, a| {
                log(e, 0x8af0, a[0]);
                Ret::default()
            });
            vec![block(e, 0x10, &[0, 0, 0x1234, 0])]
        })
        .run()
        .assert_same();
}

#[test]
fn structs_00854c80() {
    Diff::new(entry!(0x00854c80, structs::fn_00854c80(Ptr, u32) -> Ptr))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![block(e, 0x10, &[0; 4]), c.word(0) & 7]
        })
        .run()
        .assert_same();
}

#[test]
fn structs_00854cb0() {
    Diff::new(entry!(
        0x00854cb0,
        structs::ni_t_map_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&save::SAVE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        e.register(0x0043_8af0, |e, a| {
            log(e, 0x8af0, a[0]);
            Ret::default()
        });
        vec![block(e, 0x10, &[0, 0, 0x1234, 0]), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn structs_00854de0() {
    Diff::new(entry!(
        0x00854de0,
        structs::ni_t_map_base_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&save::SAVE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        e.register(0x0043_8af0, |e, a| {
            log(e, 0x8af0, a[0]);
            Ret::default()
        });
        vec![block(e, 0x10, &[0, 0, 0x1234, 0]), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn structs_008535e0() {
    Diff::new(entry!(0x008535e0, structs::fn_008535e0()))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            for i in 0..0x37u32 {
                e.mem.set_u32(0x011a_2428 + 4 * i, i % 0x79);
            }
            e.mem.set_u32(0x011d_e3e0, 0);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn structs_00853640() {
    Diff::new(entry!(0x00853640, structs::fn_00853640(Ptr) -> u32))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            for i in 0..0x40u32 {
                e.mem.set_u32(0x011a_2428 + 4 * i, 0x1000 + i);
            }
            let this = block(e, 4, &[c.word(0)]);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn structs_00853670() {
    Diff::new(entry!(
        0x00853670,
        structs::bgs_save_load_form_info_set_form_type(Ptr, u32)
    ))
    .family(&save::SAVE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        for i in 0..0x100u32 {
            e.mem.set_u8(
                0x011d_e360 + i,
                if i % 3 == 0 { 0xff } else { i as u8 % 0x40 },
            );
        }
        e.mem.set_u32(0x011d_e3e0, 0x37);
        e.register(0x0046_12b0, |e, a| {
            log(e, 0x12b0, a[0]);
            ret(0x1234)
        });

        vec![block(e, 4, &[c.word(0)]), c.word(1) & 0xff]
    })
    .run()
    .assert_same();
}

#[test]
fn structs_00854c10() {
    Diff::new(entry!(0x00854c10, structs::fn_00854c10(Ptr, u32, u32, u32)))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word, Input::Word, Input::Word])
        .setup(|e, c| {
            world(e);
            e.register(0x0040_6d30, |e, a| {
                log(e, 0x6d30, a[0]);
                log(e, 0x6d31, a[2]);
                Ret::default()
            });
            e.register(0x007a_7eb0, |e, a| {
                log(e, 0x7eb0, a[0]);
                log(e, 0x7eb1, a[1]);
                log(e, 0x7eb2, a[2]);
                Ret::default()
            });
            let this = block(e, 0x20, &[0; 8]);
            vec![this, c.word(0), c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
}

/// A C string block.
fn text(e: &mut Engine, s: &str) -> u32 {
    let p = e.mem.alloc(s.len() as u32 + 1);
    e.mem.set_cstr(p, s.as_bytes());
    p
}

#[test]
fn structs_00853de0() {
    Diff::new(entry!(0x00853de0, structs::fn_00853de0(u32) -> u32))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 2, 999, 1000, 1001])])
        .setup(|e, c| {
            world(e);
            e.map(0x011a_1000, 0x1000);
            e.map(0x011a_3000, 0x1000);
            e.mem.set_u32(0x011a_216c, 0xaaaa);
            e.mem.set_u32(0x011a_216c + 2 * 4, 0xbbbb);
            e.mem.set_u32(0x011a_216c + 999 * 4, 0xcccc);
            e.mem.set_u32(0x011a_11fc, 0xdddd);
            e.mem.set_u32(0x011a_11fc + 1000 * 4, 0xeeee);
            e.mem.set_u32(0x011a_11fc + 1001 * 4, 0xffff);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn structs_008539e0() {
    Diff::new(entry!(0x008539e0, structs::fn_008539e0(Ptr)))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            let this = block(e, 0x20, &[0; 8]);
            if c.word(0) != 0 {
                let file = object(e, 0x10, &[0]);
                e.mem.set_u32(this + 0x18, file);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn structs_00854b10() {
    Diff::new(entry!(0x00854b10, structs::fn_00854b10(Ptr, Ptr, u32, Ptr)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(0x011d_e134, 0x7777);
            for address in [0x0084_7db0u32, 0x0086_5ad0, 0x0050_f9c0, 0x0084_eb80] {
                e.register(address, slot);
            }
            e.register(0x0040_1170, |_, _| ret(0x28));
            let form = object(e, 0x60, &[0x54]);
            e.mem.set_u32(form + 0xc, c.word(0));
            vec![
                block(e, 0x20, &[0; 8]),
                form,
                c.word(0) & 0xff,
                block(e, 0x24, &[0; 9]),
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn structs_008536d0() {
    /// The word the slot doubles read.
    const MARKER: u32 = LOG + 0x100;
    Diff::new(entry!(
        0x008536d0,
        structs::saved_form_data_get_form_name(Ptr, Ptr, u32)
    ))
    .family(&save::SAVE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 4, 8, 9, 0xe, 0xf, 0x10, 0x12, 0x16])])
    .setup(|e, c| {
        world(e);
        let marker = c.word(0);
        e.mem.set_u32(MARKER, marker);
        e.map(0x0108_0000, 0x1000);
        e.mem.set_cstr(0x0108_0164, b"UNLOADED");
        let loaded = text(e, "Rifle");
        let full = text(e, "Full Name");
        let fallback = text(e, "Fallback");
        let place = text(e, "Place");
        e.register(0x0040_6d30, |e, a| {
            let s = if a[2] == 0 {
                Vec::new()
            } else {
                e.mem.cstr(a[2])
            };
            e.mem.set_cstr(a[0], &s);
            ret(a[0])
        });
        e.register(0x0044_a670, |e, a| ret(e.mem.cstr(a[0]).len() as u32));
        e.register_double(0x0055_d520, move |_, _| ret(loaded));
        e.register_double(0x0048_2720, move |e, _| {
            if e.mem.u32(MARKER) & 2 != 0 { 0 } else { full }.into_ret()
        });
        e.register_double(0x0040_1170, move |e, _| {
            if e.mem.u32(MARKER) & 8 != 0 {
                0x46u32
            } else {
                0x45
            }
            .into_ret()
        });
        let location = object(e, 0x20, &[0x138]);
        e.register_double(0x0067_33e0, move |_, _| location.into_ret());
        let form = object(e, 0x20, &[0xf0, 0x130]);
        e.register_double(VT_FN + 0xf0, move |e, _| {
            u32::from(e.mem.u32(MARKER) & 1 != 0).into_ret()
        });
        e.register_double(VT_FN + 0x130, move |e, _| {
            if e.mem.u32(MARKER) & 4 != 0 {
                fallback
            } else {
                0
            }
            .into_ret()
        });
        e.register_double(VT_FN + 0x138, move |_, _| place.into_ret());
        let this = block(e, 0x20, &[0; 8]);
        if marker & 0x10 == 0 {
            e.mem.set_u32(this + 0x14, form);
        }
        vec![this, block(e, 0x40, &[0; 16]), 0x40]
    })
    .run()
    .assert_same();
}

#[test]
fn structs_00853810() {
    Diff::new(entry!(0x00853810, structs::fn_00853810(Ptr) -> Ptr))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            world(e);
            e.register(0x0096_a2d0, slot);
            vec![block(e, 0x20, &[0; 8])]
        })
        .run()
        .assert_same();
}

/// A stats map for the destructors: the file, one list of two records and the misc list.
fn stats_map(e: &mut Engine) -> u32 {
    let this = block(e, 0x20, &[0; 8]);
    let buckets = e.mem.alloc(0x10);
    e.mem.set_u32(this + 8, buckets);
    let file = object(e, 0x10, &[0]);
    e.mem.set_u32(this + 0x18, file);
    let second = block(e, 8, &[0x222, 0]);
    let first = block(e, 8, &[0x111, second]);
    e.mem.set_u32(this + 0x10, 0x333);
    e.mem.set_u32(this + 0x14, 0);
    e.register(0x004b_9ba0, |_, _| ret(1));
    e.register_double(0x006b_7f20, move |e, a| {
        e.mem.set_u32(a[1], 0);
        e.mem.set_u32(a[2], 7);
        e.mem.set_u32(a[3], first);
        Ret::default()
    });
    for address in [0x0046_ffb0u32, 0x0043_8af0, 0x00aa_10f0] {
        e.register(address, slot);
    }
    this
}

#[test]
fn structs_008538b0() {
    Diff::new(entry!(0x008538b0, structs::fn_008538b0(Ptr)))
        .family(&save::SAVE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            world(e);
            vec![stats_map(e)]
        })
        .run()
        .assert_same();
}

#[test]
fn structs_00853880() {
    Diff::new(entry!(
        0x00853880,
        structs::bgs_save_load_stats_map_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&save::SAVE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world(e);
        let this = stats_map(e);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn structs_008549b0() {
    Diff::new(entry!(
        0x008549b0,
        structs::fn_008549b0(Ptr, u32, u32, u32, u32, u32, u32, u32, u8)
    ))
    .family(&save::SAVE)
    .family(&engine_typed::dispatch::DISPATCH)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1]), Input::Flag])
    .setup(|e, c| {
        world(e);
        e.register(0x0044_dee0, slot);
        e.register(0x007a_7eb0, slot);
        e.register(0x0096_a2d0, |_, a| ret(a[0]));
        let vt = e.mem.alloc(0x20);
        for s in [0u32, 4, 8, 0xc, 0x14] {
            e.mem.set_u32(vt + s, VT_FN + s);
        }
        e.register(VT_FN + 4, |_, a| ret(a[1] & 1));
        e.register(VT_FN + 8, |_, a| ret(u32::from(a[1] == a[2])));
        e.register(VT_FN + 0xc, |e, a| {
            e.mem.set_u32(a[1] + 4, a[2]);
            e.mem.set_u32(a[1] + 8, a[3]);
            Ret::default()
        });
        e.register(VT_FN + 0x14, |e, _| ret(e.mem.alloc(0xc)));
        let this = block(e, 0x10, &[vt, 0x25, 0, 1]);
        let table = e.mem.alloc(4 * 0x25);
        e.mem.set_u32(this + 8, table);
        let list = block(e, 8, &[0x555, 0]);
        let node = block(e, 0xc, &[0, 1, list]);
        e.mem.set_u32(table + 4, node);
        vec![
            this,
            c.word(0),
            0x20,
            c.word(0),
            0x40,
            0x50,
            0x60,
            0x70,
            c.word(1),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn structs_00853a30() {
    Diff::new(entry!(0x00853a30, structs::fn_00853a30(Ptr)))
        .family(&leaf::LEAVES)
        .goes_by_address(&[
            0x0085_3810,
            0x0085_3b90,
            0x0085_3e10,
            0x0085_39e0,
            0x0085_38b0,
        ])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            e.map(0x0103_9000, 0x1000);
            e.map(0x0108_0000, 0x1000);
            e.mem.set_cstr(0x0103_9788, b".txt");
            e.mem.set_cstr(0x0108_0264, b"MISC\n");
            let manager = block(e, 4, &[0]);
            e.mem.set_u32(0x011d_df38, manager);
            let file = object(e, 0x158, &[0]);
            for address in [
                0x0086_59c0u32,
                0x0084_7db0,
                0x0086_5c10,
                0x0096_a2d0,
                0x0040_6d00,
                0x0040_6d50,
                0x004b_9ba0,
                0x0084_bcd0,
                0x0044_1110,
                0x0062_0b80,
                0x0044_a670,
                0x0047_3180,
                0x00fd_f278,
                0x0086_5c10,
                0x0084_5d00,
            ] {
                e.register(address, slot);
            }
            e.register(0x004b_9ba0, |_, _| ret(0));
            e.register(0x0084_bcd0, |_, _| ret(0));
            e.register(0x0044_1110, |_, _| ret(0));
            e.register(0x0062_0b80, |_, _| ret(0));
            e.register(0x0044_a670, |_, _| ret(3));
            e.register(0x0040_6d00, |_, _| Ret::default());
            e.register(0x0040_6d50, |_, _| Ret::default());
            let existing = c.word(0) != 0;
            e.register_double(0x00ec_bf05, move |_, _| {
                ret(if existing { 0 } else { 0xffff_ffff })
            });
            e.register(0x00fd_f0d4, slot);
            e.register_double(0x00b0_0260, move |_, _| ret(file));
            e.register_double(0x0098_4f60, move |e, a| {
                e.mem.set_u32(a[0] + 0x18, a[1]);
                Ret::default()
            });
            vec![block(e, 0x20, &[0; 8])]
        })
        .run()
        .assert_same();
}

/// The word-map vtable the stats map's inserts go through, and its slots.
fn map_vtable(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(0x20);
    for s in [0u32, 4, 8, 0xc, 0x14] {
        e.mem.set_u32(vt + s, VT_FN + s);
    }
    e.register(VT_FN + 4, |_, a| ret(a[1] & 1));
    e.register(VT_FN + 8, |_, a| ret(u32::from(a[1] == a[2])));
    e.register(VT_FN + 0xc, |e, a| {
        e.mem.set_u32(a[1] + 4, a[2]);
        e.mem.set_u32(a[1] + 8, a[3]);
        Ret::default()
    });
    e.register(VT_FN + 0x14, |e, _| ret(e.mem.alloc(0xc)));
    vt
}

#[test]
fn structs_00853b90() {
    Diff::new(entry!(0x00853b90, structs::fn_00853b90(Ptr)))
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&leaf::LEAVES)
        .goes_by_address(&[
            0x0085_49b0,
            0x0085_4b10,
            0x0085_3dc0,
            0x0085_4830,
            0x0085_4b80,
            0x0085_3de0,
            0x0085_4c10,
        ])
        .inputs(&[Input::Word])
        .setup(|e, _| {
            world(e);
            e.map(0x011a_1000, 0x1000);
            let vt = map_vtable(e);
            let this = block(e, 0x10, &[vt, 0x25, 0, 1]);
            let table = e.mem.alloc(4 * 0x25);
            e.mem.set_u32(this + 8, table);
            let manager = block(e, 4, &[0]);
            e.mem.set_u32(0x011d_df38, manager);
            let map = block(e, 0x10, &[0; 4]);
            e.mem.set_u32(manager, map);
            let unloaded = block(e, 0x10, &[0xaa, 1, 0, 0]);
            let loaded = block(e, 0x10, &[0xbb, 0, 0, 0]);
            e.register(0x004b_9ba0, |_, _| ret(1));
            e.register_double(0x006b_7f20, move |e, a| {
                let n = e.mem.u32(LOG + 8);
                e.mem.set_u32(LOG + 8, n + 1);
                let (key, item) = if n == 0 {
                    (0x10, unloaded)
                } else {
                    (0x20, loaded)
                };
                e.mem.set_u32(a[1], u32::from(n == 0));
                e.mem.set_u32(a[2], key);
                e.mem.set_u32(a[3], item);
                Ret::default()
            });
            let form = object(e, 0x60, &[0x54]);
            e.mem.set_u32(form + 0xc, 0x500);
            e.register_double(0x7100_0054, move |e, a| {
                e.mem.set_u32(a[1], 0xcc);
                Ret::default()
            });
            for (address, result) in [
                (0x0086_59c0u32, 0),
                (0x0084_b450, 5),
                (0x0086_6450, 0x20),
                (0x0086_63e0, 0x30),
                (0x0084_9220, 0x77),
                (0x0084_7db0, 0),
                (0x0040_1170, 0x28),
                (0x0086_5ad0, 0),
                (0x0050_f9c0, 0),
                (0x0086_5c10, 0),
                (0x008a_81c0, 3),
                (0x0044_edb0, 0x40),
                (0x0086_5b10, 0x50),
                (0x007a_7eb0, 0),
                (0x0044_dee0, 0),
                (0x0096_a2d0, 0x9000),
                (0x0040_6d30, 0),
            ] {
                e.register_double(address, move |_, _| ret(result));
            }
            e.register(0x0096_a2d0, |_, a| ret(a[0]));
            e.register_double(0x0048_39c0, move |_, _| ret(form));
            e.register_double(0x0084_eb80, move |e, a| {
                e.mem.set_u32(a[0] + 0xc, 0x300);
                e.mem.set_u32(a[0] + 0x10, 0x100);
                Ret::default()
            });
            e.register(0x0084_bcd0, |_, a| {
                u32::from(a[0] == 2 || a[0] == 1000).into_ret()
            });
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn structs_00853e10() {
    Diff::new(entry!(
        0x00853e10,
        structs::bgs_save_load_stats_map_output_stats(Ptr)
    ))
    .family(&save::SAVE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        world(e);
        e.map(0x0118_7000, 0x1000);
        e.map(0x0108_0000, 0x1000);
        e.mem.set_cstr(0x0108_0264, b"MISC\n");
        let this = block(e, 0x20, &[0, 0, 0, 0]);
        let file = object(e, 0x10, &[0]);
        e.mem.set_u32(this + 0x18, file);
        e.register(0x004b_9ba0, |_, _| ret(0));
        e.register(0x0040_6d00, |e, a| {
            e.mem.set_u8(a[0], b'H');
            e.mem.set_u8(a[0] + 1, 0);
            ret(0)
        });
        e.register(0x0044_a670, |e, a| ret(e.mem.cstr(a[0]).len() as u32));
        e.register(0x0047_3180, |_, _| Ret::default());
        e.register(0x0044_1110, |_, _| ret(0x4242));
        e.register(0x0062_0b80, |_, _| ret(0));
        vec![this]
    })
    .run()
    .assert_same();
}
