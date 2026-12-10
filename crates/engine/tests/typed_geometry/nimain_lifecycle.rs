//! The NiMain start-up and shut-down objects and the small global-state steps of
//! `gamebryo-039`, against their translations: the singletons in their globals, the material
//! library and map, the held interface object, the block chains and the pool block, the
//! `NiLinesData` constructor and factory, the buffer pair, the copy and the growth size.

use super::geometry;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::{entry, Engine};
use engine_typed::geometry::nimain_lifecycle as lifecycle;

const BUILD_OBJECT: u32 = 0x00a5_9b50;
const BUILT_OBJECT_SLOT: u32 = 0x011f_4aa8;
const INSTANCE: u32 = 0x011f_4ab4;
const FREE_BLOCK: u32 = 0x00aa_10f0;
const LIBRARY_LIST: u32 = 0x011f_5e44;
const MATERIAL_MAP: u32 = 0x011f_5e34;
const OBJECT_COUNT: u32 = 0x011f_4400;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const MAP_REMOVE: u32 = 0x00aa_0250;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const LIST_REALLOC: u32 = 0x00a3_11e0;
const BASE_COPY_MEMBERS: u32 = 0x00a5_dc80;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const TABLE_ALLOCATE: u32 = 0x00aa_1070;
const MEMSET: u32 = 0x00ec_61c0;
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const MATERIAL_LIBRARY_CONSTRUCTOR: u32 = 0x00a8_fce0;
const HELD_OBJECT: u32 = 0x011f_5e34;
const FLAG_OBJECT: u32 = 0x011f_5d30;

/// The globals these functions read: the NiMain start-up page and the fixed strings' page.
fn globals(e: &mut Engine) {
    e.map(0x011f_4000, 0x3000);
    e.map(0x0109_b000, 0x1000);
    e.mem.set_u32(EMPTY_FIXED_STRING, 0x0109_b228);
    e.mem.set_u32(OBJECT_COUNT, 5);
}

#[test]
fn built_object_and_instance() {
    Diff::new(entry!(0x00a7_e930, lifecycle::build_object()))
        .family(&geometry::GEOMETRY)
        .inputs(&[])
        .setup(|e, _| {
            globals(e);
            e.register(BUILD_OBJECT, |_, _| 0x0abc_def0u32.into_ret());
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a7_e940, lifecycle::free_object()))
        .family(&geometry::GEOMETRY)
        .inputs(&[])
        .setup(|e, _| {
            globals(e);
            e.register(FREE_BLOCK, |_, _| Ret::default());
            e.mem.set_u32(BUILT_OBJECT_SLOT, 0x7000);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a7_f810, lifecycle::instance_construct(Ptr) -> Ptr))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            globals(e);
            vec![e.mem.alloc(8)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a7_f820, lifecycle::instance_destruct(Ptr)))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            globals(e);
            e.mem.set_u32(INSTANCE, 0x1234);
            vec![e.mem.alloc(8)]
        })
        .run()
        .assert_same();
}

#[test]
fn buffer_pair_store_and_free() {
    Diff::new(entry!(
        0x00a8_f080,
        lifecycle::store_buffer_pair(Ptr, u32, u32)
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| vec![e.mem.alloc(0x10), c.word(0), c.word(1)])
    .run()
    .assert_same();
    Diff::new(entry!(0x00a8_f060, lifecycle::free_buffer_pair(Ptr)))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            e.register(FREE_BLOCK, |_, _| Ret::default());
            let this = e.mem.alloc(0x60);
            for i in 0..4u32 {
                e.mem.set_u32(this + 0x50 + 4 * i, c.word(0) ^ (0x5000 + i));
            }
            e.mem.set_u32(this + 0x4c, 9);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn held_object_and_flag() {
    Diff::new(entry!(0x00a8_f730, lifecycle::destroy_held_object()))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            globals(e);
            e.put_vtable(0x0150_0000, &[0x0150_1000]);
            e.register(0x0150_1000, |_, _| Ret::default());
            if c.word(0) != 0 {
                let object = e.mem.alloc(8);
                e.mem.set_u32(object, 0x0150_0000);
                e.mem.set_u32(HELD_OBJECT, object);
            } else {
                e.mem.set_u32(HELD_OBJECT, 0);
            }
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a8_f750, lifecycle::flag_object() -> u32))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            globals(e);
            e.mem.set_u8(FLAG_OBJECT, c.word(0) as u8);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn material_destructor() {
    Diff::new(entry!(0x00a8_f810, lifecycle::material_destruct(Ptr)))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            globals(e);
            e.mem.set_u32(MATERIAL_MAP, 0x0500_0000);
            e.register(MAP_REMOVE, |_, _| Ret::default());
            e.register_double(INTERLOCKED_DECREMENT, |e, a| {
                let count = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], count);
                count.into_ret()
            });
            let text = e.mem.alloc(0x20);
            e.mem.set_u32(text, 2);
            let this = e.mem.alloc(0x10);
            if c.word(0) != 0 {
                e.mem.set_u32(this + 8, 0x0109_b228);
            } else {
                e.mem.set_u32(this + 8, text + 8);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn table_object_build_and_library_create() {
    for succeeds in [true, false] {
        Diff::new(entry!(0x00a8_fa50, lifecycle::table_object_build()))
            .family(&geometry::GEOMETRY)
            .inputs(&[])
            .setup(move |e, _| {
                globals(e);
                e.mem.set_u8(FLAG_OBJECT, 1);
                e.mem.set_u32(HELD_OBJECT, 0x1234);
                e.register_double(MEMORY_MANAGER_ALLOCATE, move |e, a| {
                    assert_eq!(&a[..2], &[MEMORY_MANAGER, 0x10]);
                    if succeeds {
                        e.mem.alloc(0x10).into_ret()
                    } else {
                        0u32.into_ret()
                    }
                });
                e.register_double(TABLE_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
                e.register(MEMSET, |_, _| Ret::default());
                vec![]
            })
            .run()
            .assert_same();
    }
    for succeeds in [true, false] {
        Diff::new(entry!(0x00a8_fd80, lifecycle::material_library_create()))
            .family(&geometry::GEOMETRY)
            .inputs(&[])
            .setup(move |e, _| {
                globals(e);
                e.register_double(NI_ALLOCATE, move |e, a| {
                    assert_eq!(a[0], 0x14);
                    if succeeds {
                        e.mem.alloc(0x14).into_ret()
                    } else {
                        0u32.into_ret()
                    }
                });
                e.register_double(MATERIAL_LIBRARY_CONSTRUCTOR, |e, _a| {
                    e.mem.alloc(0x18).into_ret()
                });
                vec![]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn material_library_destruct_and_clear() {
    Diff::new(entry!(
        0x00a8_fdb0,
        lifecycle::material_library_destruct(Ptr)
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Of(&[0, 1, 3, 4, 0xffff_ffff])])
    .setup(|e, c| {
        globals(e);
        e.register_double(INTERLOCKED_DECREMENT, |e, a| {
            let count = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], count);
            count.into_ret()
        });
        let this = e.mem.alloc(0xc);
        let data = e.mem.alloc(0x10);
        let entries = [0x10u32, this, 0x30, 0x40];
        for (index, item) in entries.into_iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, item);
        }
        e.mem.set_u32(LIBRARY_LIST, data);
        e.mem.set_u32(LIBRARY_LIST + 8, 4);
        let text = e.mem.alloc(0x20);
        e.mem.set_u32(
            this + 8,
            match c.word(0) {
                0 => 0x0109_b228,
                1 => text + 8,
                3 => text + 0xc,
                4 => text + 0x10,
                _ => text + 0x14,
            },
        );
        vec![this]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00a8_ff30, lifecycle::material_library_clear()))
        .family(&geometry::GEOMETRY)
        .inputs(&[])
        .setup(|e, _| {
            globals(e);
            e.mem.set_u32(LIBRARY_LIST + 8, 3);
            e.register(LIST_REALLOC, |e, a| {
                assert_eq!(e.mem.u32(a[0] + 8), 0);
                Ret::default()
            });
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn material_lookup() {
    Diff::new(entry!(0x00a8_fe20, lifecycle::material_lookup(Ptr) -> u32))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| {
            globals(e);
            let map = e.mem.alloc(0xc);
            let buckets = e.mem.alloc(0xc);
            e.mem.set_u32(map + 4, 3);
            e.mem.set_u32(map + 8, buckets);
            e.mem.set_u32(MATERIAL_MAP, map);
            let text = e.mem.alloc(0x20);
            let handle = text + 0x10;
            e.mem.set_u32(handle - 4, 5);
            let other = e.mem.alloc(0xc);
            let node = e.mem.alloc(0xc);
            e.mem.set_u32(other, node);
            e.mem.set_u32(other + 4, handle ^ 3);
            e.mem.set_u32(node + 4, handle);
            e.mem.set_u32(node + 8, 0x7777);
            e.mem.set_u32(buckets + 4 * (handle % 3), other);
            let name = e.mem.alloc(4);
            e.mem.set_u32(name, handle);
            match c.word(0) {
                0 => {}
                1 => e.mem.set_u32(node + 4, handle + 6),
                2 => e.mem.set_u32(buckets + 4 * (handle % 3), 0),
                3 => e.mem.set_u32(handle - 4, 0),
                4 => e.mem.set_u32(name, 0x0109_b228),
                _ => {
                    let zero = e.mem.alloc(8);
                    e.mem.set_u32(zero, 0);
                    e.mem.set_u32(name, zero + 4);
                }
            }
            vec![name]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_two_fields() {
    Diff::new(entry!(
        0x00a9_3c00,
        lifecycle::copy_two_fields(Ptr, Ptr, Ptr)
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        e.register(BASE_COPY_MEMBERS, |_, _| Ret::default());
        let this = e.mem.alloc(0xb4);
        let clone = e.mem.alloc(0xb4);
        e.mem.set_u32(this + 0xac, c.word(0) ^ 0x1234_5678);
        e.mem.set_u32(this + 0xb0, c.word(0).rotate_left(3));
        e.mem.set_u16(clone + 0xae, 0xeeee);
        vec![this, clone, 0x33]
    })
    .run()
    .assert_same();
}

#[test]
fn growth_size() {
    Diff::new(entry!(0x00a8_8ac0, lifecycle::growth_size(u32) -> u32))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Word])
        .setup(|_e, c| vec![c.word(0)])
        .run()
        .assert_same();
}

/// The held interface object: its page, its two vtable slots and the interface functions.
const INTERFACE_OBJECT: u32 = 0x011f_5b04;
const GEOMETRY_DATA_CONSTRUCT: u32 = 0x00a6_7b20;
const GEOMETRY_DATA_DEFAULT_CONSTRUCT: u32 = 0x00a6_7c00;
const DEALLOCATE: u32 = 0x00aa_4060;
const UNREGISTER_NAME: u32 = 0x00a6_3520;
/// The calls the shutdown makes after the names, and its last step.
const SHUTDOWN_STEPS: [u32; 19] = [
    0x00a9_fda0,
    0x00a9_28b0,
    0x00a5_cf60,
    0x00a9_a120,
    0x00a7_5a40,
    0x00a9_bb60,
    0x00a8_1590,
    0x00a6_f4d0,
    0x00a6_a6f0,
    0x00a8_f620,
    0x00a7_6b30,
    0x00a6_32b0,
    0x00a6_2ae0,
    0x00a9_1930,
    0x00a6_2280,
    0x00a7_e940,
    0x00a8_f730,
    0x00a8_fcc0,
    0x00a8_ff30,
];
const SHUTDOWN_LAST_STEP: u32 = 0x00a5_b660;
const INTERFACE_FINISH: u32 = 0x0071_4900;
const INTERFACE_START: u32 = 0x0071_4960;
const SLOT_ZERO: u32 = 0x0150_1000;
const SLOT_9C: u32 = 0x0150_109c;
const SLOT_A0: u32 = 0x0150_10a0;

/// An engine with the held object (its vtable slots `+0`, `+0x9c` and `+0xa0` registered
/// doubles) and doubles for the two interface functions.
fn interface_engine(e: &mut Engine) {
    e.map(0x011f_5000, 0x1000);
    let vtable = e.mem.alloc(0x100);
    e.mem.set_u32(vtable, SLOT_ZERO);
    e.mem.set_u32(vtable + 0x9c, SLOT_9C);
    e.mem.set_u32(vtable + 0xa0, SLOT_A0);
    for slot in [SLOT_ZERO, SLOT_9C, SLOT_A0] {
        e.register(slot, |_, _| Ret::default());
    }
    e.register(INTERFACE_FINISH, |_, _| Ret::default());
    e.register(INTERFACE_START, |_, _| Ret::default());
    let object = e.mem.alloc(0x1c0);
    e.mem.set_u32(object, vtable);
    for index in 0..4u32 {
        e.mem.set_u32(object + 0x10 + 0x10 * index, 0xffff_ffff);
    }
    e.mem.set_u32(INTERFACE_OBJECT, object);
    e.call_log = Some(vec![]);
}

#[test]
fn interface_object_release_and_start() {
    Diff::new(entry!(0x00a8_19e0, lifecycle::release_interface_object()))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            interface_engine(e);
            let clears = c.word(0) == 2;
            e.register_double(SLOT_9C, move |e, _| {
                if clears {
                    e.mem.set_u32(INTERFACE_OBJECT, 0);
                }
                Ret::default()
            });
            if c.word(0) == 0 {
                e.mem.set_u32(INTERFACE_OBJECT, 0);
            }
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a8_1a20, lifecycle::start_interface_object()))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            interface_engine(e);
            if c.word(0) == 0 {
                e.mem.set_u32(INTERFACE_OBJECT, 0);
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn ring_count_and_flush() {
    Diff::new(entry!(0x00a8_1a40, lifecycle::ring_count(Ptr, u32) -> u32))
        .family(&geometry::GEOMETRY)
        .inputs(&[
            Input::Of(&[0, 1, 3]),
            Input::Of(&[0, 10]),
            Input::Of(&[0xffff_ffff, 3, 7]),
            Input::Of(&[0, 3, 7]),
        ])
        .setup(|e, c| {
            let this = e.mem.alloc(0x50);
            let record = this + 8 + 0x10 * (c.word(0) & 3);
            e.mem.set_u32(record + 4, c.word(1));
            e.mem.set_u32(record + 8, c.word(2));
            e.mem.set_u32(record + 0xc, c.word(3));
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a8_1a80, lifecycle::flush_interface_object()))
        .family(&geometry::GEOMETRY)
        .translation_calls_plainly(&[0x00a8_1a40])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| {
            interface_engine(e);
            let object = e.mem.u32(INTERFACE_OBJECT);
            let selector = c.word(0);
            match selector {
                0 => {}
                1..=4 => {
                    let head_at = object + 0x10 * selector;
                    e.mem.set_u32(head_at - 4, 10);
                    e.mem.set_u32(head_at, 2);
                    e.mem.set_u32(head_at + 4, 5);
                }
                _ => {
                    e.mem.set_u32(INTERFACE_OBJECT, 0);
                }
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn pool_block_and_lines_data() {
    Diff::new(entry!(0x00a8_a620, lifecycle::pool_block_construct(Ptr, u32) -> Ptr))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Of(&[0, 0x40, 0x100])])
        .setup(|e, c| {
            e.register(TABLE_ALLOCATE, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
            let block = e.mem.alloc(0x10);
            for off in (0..0x10u32).step_by(4) {
                e.mem.set_u32(block + off, 0xdead_beef);
            }
            vec![block, c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a8_a670, lifecycle::pool_block_free(Ptr)))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            e.register(FREE_BLOCK, |_, _| Ret::default());
            let block = e.mem.alloc(0x10);
            e.mem.set_u32(block + 4, c.word(0));
            vec![block]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00a8_a680,
        lifecycle::lines_data_construct(Ptr, u32, u32, u32, u32, u32, u32, u32) -> Ptr
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Of(&[0, 5, 0x1_0005]), Input::Flag])
    .setup(|e, c| {
        e.register(TABLE_ALLOCATE, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        e.register(GEOMETRY_DATA_CONSTRUCT, |_, _| Ret::default());
        let this = e.mem.alloc(0x44);
        e.mem.write(this, &[0xaa; 0x44]);
        vec![
            this,
            c.word(0),
            2,
            3,
            4,
            5,
            6,
            if c.word(1) != 0 { 0x7777 } else { 0 },
        ]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00a8_a700, lifecycle::lines_data_create() -> Ptr))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let succeeds = c.word(0) != 0;
            e.register_double(NI_ALLOCATE, move |e, a| {
                if succeeds {
                    e.mem.alloc(a[0]).into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            e.register(GEOMETRY_DATA_DEFAULT_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0] + 0x40, 0xdead);
                Ret::default()
            });
            vec![]
        })
        .run()
        .assert_same();
}

/// The shutdown's world: its globals, the class-name unregister, every step it calls (the
/// family's own members run for real on both sides) and the allocators doubled.
fn shutdown_globals(e: &mut Engine) {
    e.map(0x011f_4000, 0x3000);
    e.map(0x011c_5000, 0x1000);
    e.mem.set_u32(0x011c_5f54, 0);
    e.mem.set_u32(0x011f_6034, 0);
    e.register(UNREGISTER_NAME, |_, _| Ret::default());
    for step in SHUTDOWN_STEPS {
        if [0x00a7_e940, 0x00a8_1590, 0x00a8_f730, 0x00a8_ff30].contains(&step) {
            continue;
        }
        e.register(step, |_, _| Ret::default());
    }
    e.register(FREE_BLOCK, |_, _| Ret::default());
    e.register(LIST_REALLOC, |_, _| Ret::default());
    e.register(SHUTDOWN_LAST_STEP, |_, _| Ret::default());
    e.register(DEALLOCATE, |_, _| Ret::default());
}

#[test]
fn block_chains_and_shutdown() {
    Diff::new(entry!(0x00a8_a200, lifecycle::free_first_chain()))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Of(&[0, 3])])
        .setup(|e, c| {
            e.register(DEALLOCATE, |_, _| Ret::default());
            e.map(0x011c_5000, 0x1000);
            let list: Vec<u32> = (0..c.word(0)).map(|_| e.mem.alloc(8)).collect();
            for pair in list.windows(2) {
                e.mem.set_u32(pair[0], pair[1]);
            }
            e.mem
                .set_u32(0x011c_5f54, list.first().copied().unwrap_or(0));
            e.mem.set_u32(0x011c_5f58, 0x55);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a8_a240, lifecycle::free_second_chain()))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, c| {
            e.register(DEALLOCATE, |_, _| Ret::default());
            e.map(0x011f_6000, 0x1000);
            let list: Vec<u32> = (0..c.word(0)).map(|_| e.mem.alloc(8)).collect();
            for pair in list.windows(2) {
                e.mem.set_u32(pair[0], pair[1]);
            }
            e.mem
                .set_u32(0x011f_6034, list.first().copied().unwrap_or(0));
            e.mem.set_u32(0x011f_6038, 0x55);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a8_a280, lifecycle::shutdown_module()))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            shutdown_globals(e);
            e.mem.set_u8(0x011f_5b80, 0);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a8_a280, lifecycle::shutdown_module()))
        .family(&geometry::GEOMETRY)
        .translation_calls_plainly(&[0x00a8_a200, 0x00a8_a240])
        .inputs(&[Input::Of(&[1])])
        .setup(|e, _| {
            shutdown_globals(e);
            e.mem.set_u8(0x011f_5b80, 1);
            vec![]
        })
        .run()
        .assert_same();
}
