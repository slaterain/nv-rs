//! The differential test of `engine_typed::game_update::tes_settings` against its translations:
//! `TES`'s water height on a seeded block of world space cells, its pass over the interior cell or
//! a seeded grid, the node pool's free, and the setting constructors and the renderer collection
//! on blocks filled with 0x6b, the collections' slots and the `Setting` bodies standing in.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::game_update::{self, tes_settings};
use engine_typed::{crt, dispatch, draw_f, multibound};

const PAGES: &[u32] = &[
    0x0101_5000,
    0x0101_8000,
    0x011c_5000,
    0x011c_6000,
    0x011d_e000,
    0x011f_3000,
    0x011f_6000,
];
const TES_SINGLETON: u32 = 0x011d_ea10;
const LOWEST_HEIGHT: u32 = 0x0101_5f5c;
const GRIDS_TO_LOAD: u32 = 0x011c_63cc;
const FREE_HEAD: u32 = 0x011c_5f58;
const RENDERER_INSTANCE: u32 = 0x011f_35a4;
/// Folded call hash the stand-ins write.
const HASH: u32 = 0x011c_6f00;
const COLLECTION_SLOTS: u32 = 0x00ff_4000;
/// The folded getters the typed code reads in place.
/// (`005445d0` is the cell's exterior data, which the grid readers read in place.)
const IN_PLACE: &[u32] = &[0x005f_36f0, 0x0043_d4d0, 0x0040_1020, 0x0054_45d0];
/// `RendererSettingCollection`'s vtable, whose add and remove slots the test fills.
const RENDERER_COLLECTION_VTABLE: u32 = 0x0101_8508;
/// The node pool's lock and unlock (the dispatch family's): stood in, their direct branch runs
/// in that family's test.
const LOCKS: &[u32] = &[0x0040_fbf0, 0x0040_fba0];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn fold(e: &mut Engine, tag: u32, words: &[u32]) {
    let mut h = e.mem.u32(HASH).rotate_left(5) ^ tag;
    for w in words {
        h = h.rotate_left(7) ^ w;
    }
    e.mem.set_u32(HASH, h);
}

/// A block of `size` bytes filled with 0x6b.
fn junk(e: &mut Engine, size: u32) -> u32 {
    let b = e.mem.alloc(size);
    for i in 0..size {
        e.mem.set_u8(b + i, 0x6b);
    }
    b
}

fn world(e: &mut Engine) {
    for p in PAGES {
        e.map(*p, 0x1000);
    }
    e.mem.set_u32(LOWEST_HEIGHT, 0xff7f_ffff);
}

/// The families every test here turns on, and the bodies run in place.
trait Families {
    fn families(self) -> Diff;
}

impl Families for Diff {
    fn families(self) -> Diff {
        self.family(&game_update::GAME_UPDATE)
            .family(&multibound::MULTIBOUND)
            .family(&dispatch::DISPATCH)
            .family(&draw_f::DRAW_F)
            .family(&crt::CRT)
            .family(&leaf::LEAVES)
            .ignore_calls(IN_PLACE)
    }
}

/// A cell at (x, y): exterior data at +0x48, flags at +0x24 (bit 0 set when `interior`); the
/// water stand-in answers its word +0x60 and writes its float +0x64.
fn cell(e: &mut Engine, x: i32, y: i32, water: u32, height: f32, interior: bool) -> u32 {
    let c = junk(e, 0x80);
    let data = e.mem.alloc(8);
    e.mem.set_u32(data, x as u32);
    e.mem.set_u32(data + 4, y as u32);
    e.mem.set_u32(c + 0x48, data);
    e.mem.set_u8(c + 0x24, 0x6a | u8::from(interior));
    e.mem.set_u32(c + 0x60, water);
    e.mem.set_f32(c + 0x64, height);
    e.mem.set_f32(c + 0x68, -7.25 - x as f32);
    c
}

#[test]
fn tes_settings_water_height() {
    // Word 0: how the cell comes (0 given, 1 interior in TES, 2 under the position, 3 none
    // anywhere); 1: which block cell has water (9 none, 4 the cell itself); 2: the cell's flag.
    Diff::new(entry!(
        0x0045_cbc0,
        tes_settings::water_height(Ptr, Ptr, Ptr) -> f32
    ))
    .families()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[9, 4, 0, 5, 8, 7]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        let (mode, wet, flag) = (case.word(0), case.word(1), case.word(2) != 0);
        let space = junk(e, 0x90);
        e.mem.set_f32(space + 0x7c, -55.5);
        let tes = junk(e, 0xc4);
        e.mem.set_u32(tes + 0x88, space);
        e.mem.set_u32(tes + 0x34, 0);
        e.mem.set_u32(TES_SINGLETON, tes);
        let block = e.mem.alloc(9 * 4);
        let mut centre = 0;
        for i in 0..9u32 {
            let (x, y) = (10 + i as i32 / 3 - 1, -3 + i as i32 % 3 - 1);
            let c = if i == 3 {
                0
            } else {
                cell(e, x, y, u32::from(i == wet), 3.5 + i as f32, i == 4 && flag)
            };
            if i == 4 {
                centre = c;
            }
            e.mem.set_u32(block + 4 * i, c);
        }
        e.register(0x0054_7250, |e, a| {
            fold(e, 0x7250, &a[..3]);
            let h = e.mem.f32(a[0] + 0x64);
            e.mem.set_f32(a[2], h);
            ret(e.mem.u32(a[0] + 0x60))
        });
        e.register(0x0054_71e0, |e, a| {
            fold(e, 0x71e0, &a[..1]);
            Ret {
                st0: f64::from(e.mem.f32(a[0] + 0x68)),
                ..Ret::default()
            }
        });
        e.register_double(0x0058_7550, move |e, a| {
            fold(e, 0x7550, &a[..2]);
            ret(if mode == 2 { centre } else { 0 })
        });
        e.register_double(0x0058_75a0, move |e, a| {
            fold(e, 0x75a0, &a[..3]);
            let (dx, dy) = ((a[1] as i32) - 9, (a[2] as i32) + 4);
            if (0..3).contains(&dx) && (0..3).contains(&dy) {
                ret(e.mem.u32(block + 4 * (dx * 3 + dy) as u32))
            } else {
                ret(0)
            }
        });
        let position = junk(e, 12);
        let given = match mode {
            0 => centre,
            1 => {
                e.mem.set_u32(tes + 0x34, centre);
                0
            }
            _ => 0,
        };
        vec![tes, position, given]
    })
    .run()
    .assert_same();
}

#[test]
fn tes_settings_world_space_height_and_held_word() {
    Diff::new(entry!(
        0x0045_cd80,
        tes_settings::world_space_water_height(Ptr) -> f32
    ))
    .families()
    .inputs(&[Input::F32])
    .setup(|e, case| {
        let s = junk(e, 0x80);
        e.mem.set_f32(s + 0x7c, case.f32(0));
        vec![s]
    })
    .allow_nan_payloads()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0045_cb90,
        tes_settings::held_word_set(Ptr) -> bool
    ))
    .families()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 0x8000_0000])])
    .setup(|e, case| {
        let this = junk(e, 0x30);
        let held = if case.word(0) != 0 {
            let h = junk(e, 8);
            e.mem.set_u32(h + 4, case.word(1));
            h
        } else {
            0
        };
        e.mem.set_u32(this + 0x28, held);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn tes_settings_visit_loaded_cells() {
    // Word 0: interior; 1: uGridsToLoad (0, 1, 3).
    Diff::new(entry!(0x0045_cda0, tes_settings::visit_loaded_cells(Ptr)))
        .families()
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 3])])
        .setup(|e, case| {
            world(e);
            let side = case.word(1);
            e.mem.set_u32(GRIDS_TO_LOAD + 4, side);
            let grid = junk(e, 0x28);
            e.mem.set_u32(grid + 0xc, side);
            let slots = e.mem.alloc(4 * 9 + 4);
            for i in 0..9 {
                let c = if i % 4 == 1 { 0 } else { 0x0420_0000 + i };
                e.mem.set_u32(slots + 4 * i, c);
            }
            e.mem.set_u32(grid + 0x10, slots);
            e.register(0x0055_8c90, |e, a| {
                fold(e, 0x8c90, &a[..1]);
                let n = e.mem.u32(HASH + 4) + 1;
                e.mem.set_u32(HASH + 4, n);
                ret(0)
            });
            let tes = junk(e, 0xc4);
            e.mem.set_u32(tes + 8, grid);
            e.mem
                .set_u32(tes + 0x34, if case.word(0) != 0 { 0x0430_0000 } else { 0 });
            vec![tes]
        })
        .run()
        .assert_same();
}

/// The visit count of the 3 x 3 grid (two of nine slots empty), on the Diff's own world.
#[test]
fn tes_settings_visit_count() {
    let mut e = Engine::new();
    world(&mut e);
    e.mem.set_u32(GRIDS_TO_LOAD + 4, 3);
    let grid = junk(&mut e, 0x28);
    e.mem.set_u32(grid + 0xc, 3);
    let slots = e.mem.alloc(40);
    for i in 0..9 {
        e.mem
            .set_u32(slots + 4 * i, if i % 4 == 1 { 0 } else { 0x0420_0000 + i });
    }
    e.mem.set_u32(grid + 0x10, slots);
    e.register(0x0055_8c90, |e, _| {
        let n = e.mem.u32(HASH + 4) + 1;
        e.mem.set_u32(HASH + 4, n);
        ret(0)
    });
    let tes = junk(&mut e, 0xc4);
    e.mem.set_u32(tes + 8, grid);
    e.mem.set_u32(tes + 0x34, 0);
    e.call(0x0045_cda0, &args![tes]);
    assert_eq!(e.mem.u32(HASH + 4), 7);
}

#[test]
fn tes_settings_counters_and_setters() {
    Diff::new(entry!(0x0045_ce40, tes_settings::counter_up(Ptr)))
        .families()
        .inputs(&[Input::Of(&[0, 1, 0xffff_ffff, 0x8000_0000])])
        .setup(|e, case| {
            let t = junk(e, 0xc0);
            e.mem.set_u32(t + 0xb8, case.word(0));
            vec![t]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x0045_ce60, tes_settings::counter_down(Ptr)))
        .families()
        .inputs(&[Input::Of(&[0, 1, 0xffff_ffff, 0x8000_0000])])
        .setup(|e, case| {
            let t = junk(e, 0xc0);
            e.mem.set_u32(t + 0xb8, case.word(0));
            vec![t]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x0045_ce80, tes_settings::set_word_4_through(Ptr, u32) -> Ptr))
        .families()
        .inputs(&[Input::Flag, Input::Of(&[0x1234_5678, 0])])
        .setup(|e, case| {
            let t = if case.word(0) != 0 { junk(e, 8) } else { 0 };
            vec![t, case.word(1)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x0045_cea0, tes_settings::set_word_4(Ptr, u32) -> Ptr))
        .families()
        .inputs(&[Input::Flag, Input::Of(&[0x1234_5678, 0])])
        .setup(|e, case| {
            let t = if case.word(0) != 0 { junk(e, 8) } else { 0 };
            vec![t, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn tes_settings_free_node() {
    Diff::new(entry!(0x0045_cee0, tes_settings::free_node(Ptr, Ptr)))
        .family(&game_update::GAME_UPDATE)
        .goes_by_address(LOCKS)
        .inputs(&[Input::Of(&[0, 0x0400_1230])])
        .setup(|e, case| {
            world(e);
            // The lock's stand-ins fold the free list's head as they find it.
            for lock in LOCKS {
                let at = *lock;
                e.register_double(at, move |e, a| {
                    let head = e.mem.u32(FREE_HEAD);
                    fold(e, at, &[a[0], head]);
                    ret(0)
                });
            }
            e.mem.set_u32(FREE_HEAD, case.word(0));
            let node = junk(e, 8);
            vec![0x9999, node]
        })
        .run()
        .assert_same();
}

/// The collections, their slots, the `Setting` bodies and the memory manager standing in.
fn settings_world(e: &mut Engine, singleton: bool) -> u32 {
    world(e);
    let vtable = e.mem.alloc(12);
    for v in [vtable, RENDERER_COLLECTION_VTABLE] {
        e.mem.set_u32(v + 4, COLLECTION_SLOTS + 4);
        e.mem.set_u32(v + 8, COLLECTION_SLOTS + 8);
    }
    let ini = junk(e, 0x114);
    e.mem.set_u32(ini, vtable);
    let renderer = junk(e, 0x114);
    e.mem.set_u32(renderer, vtable);
    e.mem
        .set_u32(RENDERER_INSTANCE, if singleton { renderer } else { 0 });
    for slot in [4u32, 8] {
        e.register_double(COLLECTION_SLOTS + slot, move |e, a| {
            fold(e, slot, &a[..2]);
            let v = e.mem.u32(a[1]);
            fold(e, 0x55, &[v]);
            ret(0)
        });
    }
    e.register_double(0x0044_f560, move |e, _| {
        fold(e, 0xf560, &[]);
        ret(ini)
    });
    for (addr, n) in [(0x0040_4920u32, 3usize), (0x0040_e130, 3), (0x0040_4950, 1)] {
        e.register_double(addr, move |e, a| {
            fold(e, addr, &a[..n]);
            e.mem.set_u32(a[0], 0x0101_2120);
            ret(a[0])
        });
    }
    e.register(0x0044_f600, |e, a| {
        fold(e, 0xf600, &a[..1]);
        e.mem.set_u32(a[0], 0x0101_772c);
        ret(a[0])
    });
    e.register(0x0087_7a10, |e, a| {
        fold(e, 0x7a10, &a[..1]);
        ret(0x77)
    });
    e.register(0x00aa_4060, |e, a| {
        fold(e, 0x4060, &a[..2]);
        ret(0)
    });
    renderer
}

#[test]
fn tes_settings_setting_constructors() {
    Diff::new(entry!(0x0045_cf30, tes_settings::ini_setting_byte(Ptr, Ptr, u8) -> Ptr))
        .families()
        .inputs(&[Input::Of(&[0x1ff, 0, 0x8000_0001])])
        .setup(|e, case| {
            settings_world(e, true);
            let s = junk(e, 12);
            vec![s, 0x0100_0030, case.word(0)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x0045_cfb0, tes_settings::setting_byte(Ptr, Ptr, u8) -> Ptr))
        .families()
        .inputs(&[Input::Of(&[0x1ff, 0, 0x8000_0001])])
        .setup(|e, case| {
            settings_world(e, true);
            let s = junk(e, 12);
            vec![s, 0x0100_0030, case.word(0)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x0045_cfe0, tes_settings::ini_setting_word(Ptr, Ptr, u32) -> Ptr))
        .families()
        .inputs(&[Input::Of(&[0x1ff, 0, 0x8000_0001])])
        .setup(|e, case| {
            settings_world(e, true);
            let s = junk(e, 12);
            vec![s, 0x0100_0030, case.word(0)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x0045_d060,
        tes_settings::renderer_setting_float(Ptr, Ptr, f32) -> Ptr
    ))
    .families()
    .inputs(&[Input::Flag, Input::F32])
    .setup(|e, case| {
        settings_world(e, case.word(0) != 0);
        e.register_double(0x00aa_3e40, |e, a| {
            fold(e, 0x3e40, &a[..2]);
            ret(junk(e, a[1]))
        });
        let s = junk(e, 12);
        vec![s, 0x0100_0040, case.f32(1).to_bits()]
    })
    .allow_nan_payloads()
    .run()
    .assert_same();
}

#[test]
fn tes_settings_renderer_destructors_and_singleton() {
    Diff::new(entry!(
        0x0045_d0e0,
        tes_settings::renderer_setting_delete(Ptr, u32) -> Ptr
    ))
    .families()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        settings_world(e, true);
        vec![junk(e, 12), case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0045_d110,
        tes_settings::renderer_setting_destruct(Ptr)
    ))
    .families()
    .setup(|e, _| {
        settings_world(e, true);
        vec![junk(e, 12)]
    })
    .run()
    .assert_same();
    // Word 0: the singleton exists; 1: the allocation fails.
    Diff::new(entry!(0x0045_d180, tes_settings::renderer_collection() -> Ptr))
        .families()
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            settings_world(e, case.word(0) != 0);
            let fails = case.word(1) != 0;
            e.register_double(0x00aa_3e40, move |e, a| {
                fold(e, 0x3e40, &a[..2]);
                ret(if fails { 0 } else { junk(e, a[1]) })
            });
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x0045_d190,
        tes_settings::make_renderer_collection()
    ))
    .families()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        settings_world(e, case.word(0) != 0);
        let fails = case.word(1) != 0;
        e.register_double(0x00aa_3e40, move |e, a| {
            fold(e, 0x3e40, &a[..2]);
            ret(if fails { 0 } else { junk(e, a[1]) })
        });
        vec![]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x0045_d220, tes_settings::renderer_collection_construct(Ptr) -> Ptr))
        .families()
        .setup(|e, _| {
            settings_world(e, true);
            vec![junk(e, 0x114)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x0045_d240,
        tes_settings::renderer_collection_destruct(Ptr)
    ))
    .families()
    .setup(|e, _| {
        settings_world(e, true);
        vec![junk(e, 0x114)]
    })
    .run()
    .assert_same();
}
