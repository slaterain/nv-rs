//! The differential test of every typed function of the misc_arrays family
//! (`engine_typed::misc_arrays`) against its translation: the `NiTArray` classes, their
//! operations, the shut-down callback and the main window procedure.
//!
//! The world: the array objects (capacity, size, counted size, grow by), the exe's global words
//! (`Main`, the cursor flag, the empty element), stand-ins that log the calls and answer from
//! their object, and the vtables the procedure asks.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_core::types::NiTArray;
use engine_typed::misc_arrays;

const LOG: u32 = 0x0300_0000;
const MAX_CALLS: usize = 0x400;
/// The answer the stand-ins read from their object or their global.
const ANSWER: u32 = 0x0300_1000;
/// The vtable slot addresses the stand-in objects answer from.
const VT_FN: u32 = 0x00ff_2000;
const VT_SLOTS: u32 = 0x440;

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

/// The stand-in for every slot: logs its first word and answers the word at [`ANSWER`].
fn slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0, a.first().copied().unwrap_or(0));
    ret(e.mem.u32(ANSWER))
}

/// Registers [`slot`] at `address`.
fn answering(e: &mut Engine, address: u32) {
    e.register(address, slot);
}

/// The world: the log, the data segment, the stand-ins.
fn world(e: &mut Engine) {
    e.map(LOG, 0x40 + MAX_CALLS as u32 * 8);
    e.mem.set_u32(LOG + 4, 0);
    // The exe's data segment (globals) and the empty-element guard.
    e.map(0x011c_0000, 0xc_0000);
    e.map(0x0120_2000, 0x1000);
    // Memory.
    e.register(0x0040_1000, |e, a| {
        ret(e.mem.alloc(a[0].min(0x1_0000).max(4)))
    });
    e.register(0x0040_1030, |e, a| {
        log(e, 0x1030, a[0]);
        ret(0)
    });
    e.register(0x005e_0ba0, |e, a| {
        ret(e.mem.alloc(a[0].min(0x1_0000).max(4)))
    });
    e.register(0x004b_0220, |e, a| {
        log(e, 0xb0220, a[0]);
        ret(0)
    });
    e.register(0x0060_bef0, |e, a| {
        log(e, 0xbef0, a[1]);
        ret(0)
    });
    e.register(0x0096_ae90, |e, a| {
        log(e, 0xae90, a[1]);
        ret(0)
    });
    answering(e, 0x006b_3eb0);
    // The pointer helpers: the empty element is the word at 011de95c.
    e.register(0x0063_3c90, |e, a| {
        log(e, 0x3c90, a[1]);
        ret(0)
    });
    e.register(0x00ec_658f, |_e, _a| ret(0));
    e.register(0x00fd_8df0, |_e, _a| ret(0));
    e.register(0x0063_1820, |e, a| {
        ret(u32::from(e.mem.u32(a[0]) != e.mem.u32(a[1])))
    });
    e.register(0x004b_0460, |e, a| {
        ret(u32::from(e.mem.u32(a[0]) == e.mem.u32(a[1])))
    });
    e.register(0x006e_5cc0, |e, a| {
        log(e, 0x5cc0, a[1]);
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    // The window procedure's callees.
    for address in [
        0x00fd_f2e0u32,
        0x00fd_f2ac,
        0x0087_1c90,
        0x0087_7720,
        0x00a2_3c00,
        0x004f_1540,
        0x0070_ec00,
        0x00a0_9030,
        0x0070_9470,
        0x0087_1d10,
        0x004b_c3f0,
        0x004d_c6e0,
        0x0044_6e10,
        0x005b_6cb0,
        0x004d_c1e0,
        0x004b_7210,
        0x004b_71d0,
    ] {
        answering(e, address);
    }
    // The shut-down callback's callees.
    for address in [
        0x0043_c4b0u32,
        0x0048_3710,
        0x0086_7090,
        0x00c3_e310,
        0x0087_7d30,
        0x00c3_e340,
        0x0044_9030,
        0x00af_f100,
        0x00b0_1130,
        0x0083_04a0,
        0x0082_f9c0,
        0x0045_3a70,
        0x0078_d050,
        0x0070_ad30,
        0x00b0_0a00,
    ] {
        answering(e, address);
    }
}

/// An `NiTArray` (capacity `max`, `size` used, `esize` counted, grow by 2) whose slots hold
/// `values`.
fn array(e: &mut Engine, max: u16, size: u16, esize: u16, values: &[u32]) -> u32 {
    let this = e.mem.alloc(0x10);
    let base = e.mem.alloc(4 * u32::from(max).max(1));
    for (i, v) in values.iter().enumerate() {
        e.mem.set_u32(base + 4 * i as u32, *v);
    }
    e.mem.set_u32(this + 4, base);
    e.mem.set_u16(this + 8, max);
    e.mem.set_u16(this + 0xa, size);
    e.mem.set_u16(this + 0xc, esize);
    e.mem.set_u16(this + 0xe, 2);
    this
}

/// An object with a vtable of stand-in slots, each logging and answering 0.
fn object(e: &mut Engine, size: u32) -> u32 {
    let vt = block(e, VT_SLOTS, &[]);
    for slot in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + slot, VT_FN + slot);
    }
    for slot in (0..VT_SLOTS).step_by(4) {
        e.register(VT_FN + slot, |e, a| {
            log(e, 0xff00, a.first().copied().unwrap_or(0));
            ret(0)
        });
    }
    block(e, size, &[vt])
}

#[test]
fn misc_arrays_array_operations() {
    // 00869600: the shrink count.
    Diff::new(entry!(0x0086_9600, misc_arrays::arrays::fn_00869600(Ptr) -> u32))
        .family(&misc_arrays::MISC_ARRAYS)
        .inputs(&[Input::Of(&[0, 7, 0x800, 0x801, 0x1000])])
        .setup(|e, c| {
            world(e);
            vec![array(e, 2, 1, 1, &[c.word(0)])]
        })
        .run()
        .assert_same();
    // 00869640: SetAtGrow of a plain array, at and past the capacity.
    Diff::new(entry!(
        0x0086_9640,
        misc_arrays::arrays::fn_00869640(Ptr<NiTArray>, u32, u32) -> u32
    ))
    .family(&misc_arrays::MISC_ARRAYS)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Word])
    .setup(|e, c| {
        world(e);
        vec![array(e, 2, 1, 1, &[0x11, 0x22]), c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
    // 00869680: SetAtGrow of a pointer array.
    Diff::new(entry!(
        0x0086_9680,
        misc_arrays::arrays::fn_00869680(Ptr<NiTArray>, u32, Ptr) -> u32
    ))
    .family(&misc_arrays::MISC_ARRAYS)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Word])
    .setup(|e, c| {
        world(e);
        let element = block(e, 4, &[c.word(1)]);
        vec![array(e, 2, 1, 1, &[0x11, 0x22]), c.word(0), element]
    })
    .run()
    .assert_same();
    // 008696c0: the deallocation.
    Diff::new(entry!(0x0086_96c0, misc_arrays::arrays::fn_008696c0(u32)))
        .family(&misc_arrays::MISC_ARRAYS)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    // 008696e0: SetSize, the same capacity, a grow, a shrink, to zero.
    Diff::new(entry!(
        0x0086_96e0,
        misc_arrays::arrays::fn_008696e0(Ptr<NiTArray>, u32)
    ))
    .family(&misc_arrays::MISC_ARRAYS)
    .inputs(&[Input::Of(&[2, 4, 1, 0])])
    .setup(|e, c| {
        world(e);
        vec![array(e, 2, 2, 2, &[0x11, 0x22]), c.word(0)]
    })
    .run()
    .assert_same();
    // 00869840: four bytes per element, saturating.
    Diff::new(entry!(0x0086_9840, misc_arrays::arrays::fn_00869840(u32) -> u32))
        .family(&misc_arrays::MISC_ARRAYS)
        .inputs(&[Input::Of(&[0, 3, 0x4000_0000, 0x3fff_ffff])])
        .setup(|e, c| {
            world(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    // 00869870: SetAt of a pointer array (past the size, inside it empty and not).
    Diff::new(entry!(
        0x0086_9870,
        misc_arrays::arrays::fn_00869870(Ptr<NiTArray>, u32, Ptr)
    ))
    .family(&misc_arrays::MISC_ARRAYS)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        let element = block(e, 4, &[c.word(1)]);
        vec![array(e, 4, 2, 1, &[0x11, 0]), c.word(0), element]
    })
    .run()
    .assert_same();
}

#[test]
fn misc_arrays_array_classes() {
    // The four destructors.
    Diff::new(entry!(0x0086_9a40, misc_arrays::arrays::fn_00869a40(Ptr)))
        .family(&misc_arrays::MISC_ARRAYS)
        .setup(|e, _| {
            world(e);
            vec![array(e, 2, 1, 1, &[0x11])]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_9b90, misc_arrays::arrays::fn_00869b90(Ptr)))
        .family(&misc_arrays::MISC_ARRAYS)
        .setup(|e, _| {
            world(e);
            vec![array(e, 2, 1, 1, &[0x11])]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_9ce0, misc_arrays::arrays::fn_00869ce0(Ptr)))
        .family(&misc_arrays::MISC_ARRAYS)
        .setup(|e, _| {
            world(e);
            vec![array(e, 2, 1, 1, &[0x11])]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_9e30, misc_arrays::arrays::fn_00869e30(Ptr)))
        .family(&misc_arrays::MISC_ARRAYS)
        .setup(|e, _| {
            world(e);
            vec![array(e, 2, 1, 1, &[0x11])]
        })
        .run()
        .assert_same();
    // The four forwarders.
    Diff::new(entry!(0x00869a20, misc_arrays::arrays::fn_00869a20(Ptr)))
        .family(&misc_arrays::MISC_ARRAYS)
        .setup(|e, _| {
            world(e);
            vec![array(e, 2, 1, 1, &[0x11])]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00869b70, misc_arrays::arrays::fn_00869b70(Ptr)))
        .family(&misc_arrays::MISC_ARRAYS)
        .setup(|e, _| {
            world(e);
            vec![array(e, 2, 1, 1, &[0x11])]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00869cc0, misc_arrays::arrays::fn_00869cc0(Ptr)))
        .family(&misc_arrays::MISC_ARRAYS)
        .setup(|e, _| {
            world(e);
            vec![array(e, 2, 1, 1, &[0x11])]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00869e10, misc_arrays::arrays::fn_00869e10(Ptr)))
        .family(&misc_arrays::MISC_ARRAYS)
        .setup(|e, _| {
            world(e);
            vec![array(e, 2, 1, 1, &[0x11])]
        })
        .run()
        .assert_same();
    // The four base constructors, an empty and a full one.
    Diff::new(entry!(
        0x0086_9aa0,
        misc_arrays::arrays::fn_00869aa0(Ptr<NiTArray>, u32, u32) -> Ptr<NiTArray>
    ))
    .family(&misc_arrays::MISC_ARRAYS)
    .inputs(&[Input::Of(&[0, 3]), Input::Word])
    .setup(|e, c| {
        world(e);
        vec![block(e, 0x10, &[0; 4]), c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0086_9bf0,
        misc_arrays::arrays::fn_00869bf0(Ptr<NiTArray>, u32, u32) -> Ptr<NiTArray>
    ))
    .family(&misc_arrays::MISC_ARRAYS)
    .inputs(&[Input::Of(&[0, 3]), Input::Word])
    .setup(|e, c| {
        world(e);
        vec![block(e, 0x10, &[0; 4]), c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0086_9d40,
        misc_arrays::arrays::fn_00869d40(Ptr<NiTArray>, u32, u32) -> Ptr<NiTArray>
    ))
    .family(&misc_arrays::MISC_ARRAYS)
    .inputs(&[Input::Of(&[0, 3]), Input::Word])
    .setup(|e, c| {
        world(e);
        vec![block(e, 0x10, &[0; 4]), c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0086_9e90,
        misc_arrays::arrays::fn_00869e90(Ptr<NiTArray>, u32, u32) -> Ptr<NiTArray>
    ))
    .family(&misc_arrays::MISC_ARRAYS)
    .inputs(&[Input::Of(&[0, 3]), Input::Word])
    .setup(|e, c| {
        world(e);
        vec![block(e, 0x10, &[0; 4]), c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
    // The five vtable constructors.
    Diff::new(entry!(0x008699c0, misc_arrays::arrays::fn_008699c0(Ptr, u32, u32) -> Ptr))
        .family(&misc_arrays::MISC_ARRAYS)
        .inputs(&[Input::Of(&[0, 3]), Input::Word])
        .setup(|e, c| {
            world(e);
            vec![block(e, 0x10, &[0; 4]), c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00869b10, misc_arrays::arrays::fn_00869b10(Ptr, u32, u32) -> Ptr))
        .family(&misc_arrays::MISC_ARRAYS)
        .inputs(&[Input::Of(&[0, 3]), Input::Word])
        .setup(|e, c| {
            world(e);
            vec![block(e, 0x10, &[0; 4]), c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00869c60, misc_arrays::arrays::fn_00869c60(Ptr, u32, u32) -> Ptr))
        .family(&misc_arrays::MISC_ARRAYS)
        .inputs(&[Input::Of(&[0, 3]), Input::Word])
        .setup(|e, c| {
            world(e);
            vec![block(e, 0x10, &[0; 4]), c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00869db0, misc_arrays::arrays::fn_00869db0(Ptr, u32, u32) -> Ptr))
        .family(&misc_arrays::MISC_ARRAYS)
        .inputs(&[Input::Of(&[0, 3]), Input::Word])
        .setup(|e, c| {
            world(e);
            vec![block(e, 0x10, &[0; 4]), c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00869f00, misc_arrays::arrays::fn_00869f00(Ptr, u32, u32) -> Ptr))
        .family(&misc_arrays::MISC_ARRAYS)
        .inputs(&[Input::Of(&[0, 3]), Input::Word])
        .setup(|e, c| {
            world(e);
            vec![block(e, 0x10, &[0; 4]), c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn misc_arrays_scalar_deleting_destructors() {
    // Flags 0, 1 and 2, each scalar deleting destructor.
    Diff::new(entry!(0x008699f0, misc_arrays::arrays::fn_008699f0(Ptr, u32) -> Ptr))
        .family(&misc_arrays::MISC_ARRAYS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            vec![array(e, 2, 1, 1, &[0x11]), c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00869a70, misc_arrays::arrays::fn_00869a70(Ptr, u32) -> Ptr))
        .family(&misc_arrays::MISC_ARRAYS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            vec![array(e, 2, 1, 1, &[0x11]), c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00869b40, misc_arrays::arrays::fn_00869b40(Ptr, u32) -> Ptr))
        .family(&misc_arrays::MISC_ARRAYS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            vec![array(e, 2, 1, 1, &[0x11]), c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00869bc0, misc_arrays::arrays::fn_00869bc0(Ptr, u32) -> Ptr))
        .family(&misc_arrays::MISC_ARRAYS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            vec![array(e, 2, 1, 1, &[0x11]), c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00869c90, misc_arrays::arrays::fn_00869c90(Ptr, u32) -> Ptr))
        .family(&misc_arrays::MISC_ARRAYS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            vec![array(e, 2, 1, 1, &[0x11]), c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00869d10, misc_arrays::arrays::fn_00869d10(Ptr, u32) -> Ptr))
        .family(&misc_arrays::MISC_ARRAYS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            vec![array(e, 2, 1, 1, &[0x11]), c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00869de0, misc_arrays::arrays::fn_00869de0(Ptr, u32) -> Ptr))
        .family(&misc_arrays::MISC_ARRAYS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            vec![array(e, 2, 1, 1, &[0x11]), c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00869e60, misc_arrays::arrays::fn_00869e60(Ptr, u32) -> Ptr))
        .family(&misc_arrays::MISC_ARRAYS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            vec![array(e, 2, 1, 1, &[0x11]), c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn misc_arrays_window_procedure() {
    // 0086a460: the byte at +3.
    Diff::new(entry!(0x0086_a460, misc_arrays::arrays::fn_0086a460(Ptr) -> u8))
        .family(&misc_arrays::MISC_ARRAYS)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![block(e, 8, &[0xa1a2_a3a4u32.wrapping_add(c.word(0))])]
        })
        .run()
        .assert_same();
    // 0086a020: the model loader's slot, present or not.
    Diff::new(entry!(0x0086_a020, misc_arrays::arrays::fn_0086a020() -> u32))
        .family(&misc_arrays::MISC_ARRAYS)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            world(e);
            let loader = if c.word(0) == 1 { object(e, 0x10) } else { 0 };
            e.mem.set_u32(ANSWER, loader);
            answering(e, 0x0043_c4b0);
            Vec::new()
        })
        .run()
        .assert_same();
    // 00869f30: kinds other than 2 do nothing; kind 2 runs the whole shut-down.
    Diff::new(entry!(0x0086_9f30, misc_arrays::arrays::fn_00869f30(u32)))
        .family(&misc_arrays::MISC_ARRAYS)
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, c| {
            world(e);
            // The instances the callback asks for: a real object with a vtable.
            let instance = object(e, 0x10);
            e.mem.set_u32(ANSWER, instance);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    // 0086a0a0: the main window procedure, one case per branch.
    Diff::new(entry!(
        0x0086_a0a0,
        misc_arrays::arrays::fn_0086a0a0(u32, u32, u32, u32) -> u32
    ))
    .family(&misc_arrays::MISC_ARRAYS)
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Of(&[
            0x281, 0x6, 0x86, 0x84, 0x200, 0x5, 0x105, 0x47, 0x2, 0x14, 0x112, 0x999,
        ]),
        Input::Of(&[0, 1, 2, 0xf140, 0xf170]),
        Input::Of(&[0, 0x0011_0022, 0x0102_0304]),
        Input::Of(&[0, 1, 2, 4]),
    ])
    .setup(|e, c| {
        world(e);
        // Main is set, so the branches that ask for it run.
        e.mem.set_u32(0x011d_ea0c, 0x0100_3000);
        vec![c.word(0), c.word(1), c.word(2), c.word(3)]
    })
    .run()
    .assert_same();
}
