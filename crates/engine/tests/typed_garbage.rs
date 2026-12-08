//! The differential test of every typed function of the garbage family
//! (`engine_typed::garbage`) against its translation: the `GarbageCollector`'s
//! Add overloads, Update, the clear functions and the array helpers.
//!
//! The world: the exe's data segment (the arrays, the lock, the active kinds), the
//! thread-local flag, stand-ins for the object and array helpers, and array objects
//! built in guest memory.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_core::types::NiTArray;
use engine_typed::garbage;
use engine_typed::garbage::collector::GarbageCollectorGuard;

const LOG: u32 = 0x0300_0000;
const MAX_CALLS: usize = 0x800;
/// The answer the stand-ins read from their object.
const ANSWER: u32 = 0x0301_0000;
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

/// The stand-in for every callee: logs its first word and answers the word at [`ANSWER`].
fn slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0, a.first().copied().unwrap_or(0));
    ret(e.mem.u32(ANSWER))
}

/// An object with a vtable of stand-in slots.
fn object(e: &mut Engine, size: u32) -> u32 {
    let vt = block(e, VT_SLOTS, &[]);
    for s in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + s, VT_FN + s);
        e.register(VT_FN + s, slot);
    }
    block(e, size, &[vt])
}

/// An `NiTArray` whose slots hold `values`.
fn array(e: &mut Engine, max: u16, size: u16, values: &[u32]) -> u32 {
    let this = e.mem.alloc(0x10);
    let base = e.mem.alloc(4 * u32::from(max).max(1));
    for (i, v) in values.iter().enumerate() {
        e.mem.set_u32(base + 4 * i as u32, *v);
    }
    e.mem.set_u32(this + 4, base);
    e.mem.set_u16(this + 8, max);
    e.mem.set_u16(this + 0xa, size);
    e.mem.set_u16(this + 0xc, size);
    e.mem.set_u16(this + 0xe, 2);
    this
}

/// A `BSSimpleArray` (vtable, buffer, count, capacity) whose buffer holds `values`.
fn simple_array(e: &mut Engine, values: &[u32]) -> u32 {
    let buffer = block(e, 4 * (values.len() as u32 + 4), values);
    // Its grow slot (+4) allocates a fresh buffer.
    e.register(VT_FN + 4, |e, a| ret(e.mem.alloc(a[0].min(0x1000).max(4))));
    let vt = block(e, 8, &[0, VT_FN + 4]);
    block(
        e,
        0x10,
        &[vt, buffer, values.len() as u32, values.len() as u32],
    )
}

/// The world: the log, the data segment, the TLS block and the callees.
fn world(e: &mut Engine) {
    e.map(LOG, 0x40 + MAX_CALLS as u32 * 8);
    e.mem.set_u32(LOG + 4, 0);
    e.map(0x011c_0000, 0xc_0000);
    e.map(0x0120_0000, 0x4000);
    e.map(ANSWER & !0xfff, 0x1000);
    // The stand-ins answer one element/size unless a case sets another.
    e.mem.set_u32(ANSWER, 1);
    let tls = e.tls();
    e.map(tls & !0xfff, 0x2000);
    for address in [
        0x0040_1030u32,
        0x0040_1970,
        0x0040_f6e0,
        0x0040_fba0,
        0x0040_fbf0,
        0x0041_8d20,
        0x0042_0ba0,
        0x0042_ce10,
        0x0044_5430,
        0x0044_5570,
        0x0044_6ef0,
        0x0045_2530,
        0x0045_8b50,
        0x0048_39c0,
        0x0048_3c70,
        0x0048_fef0,
        0x0048_ff50,
        0x0049_6940,
        0x004a_ae50,
        0x004a_af10,
        0x0052_aa80,
        0x0054_9580,
        0x0055_85e0,
        0x0056_4d80,
        0x0056_fcb0,
        0x0057_5d70,
        0x0058_6170,
        0x005d_e0a0,
        0x0066_7120,
        0x006f_cf30,
        0x0078_d1f0,
        0x0078_d200,
        0x0087_8360,
        0x00a5_c480,
        0x00a5_c570,
        0x00fd_f0e4,
        // The AI family's BSSimpleArray add: not this test's family.
        0x007c_b2e0,
    ] {
        e.register(address, slot);
    }
    // The allocation the Add overloads make (operator new).
    e.register(0x0040_1000, |e, a| {
        ret(e.mem.alloc(a[0].min(0x1000).max(4)))
    });
}

#[test]
fn garbage_simple_helpers() {
    // 00867f50: a setter of the thread-local flag.
    Diff::new(entry!(0x00867f50, garbage::collector::fn_00867f50(u32)))
        .family(&garbage::GARBAGE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    // 00867f70: the thread-local flag.
    Diff::new(entry!(0x00867f70, garbage::collector::fn_00867f70() -> bool))
        .family(&garbage::GARBAGE)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            Vec::new()
        })
        .run()
        .assert_same();
    // 00869180: the active-kinds test.
    Diff::new(entry!(0x00869180, garbage::collector::fn_00869180(u32) -> bool))
        .family(&garbage::GARBAGE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    // 00869190: the clearing-all flag.
    Diff::new(entry!(0x00869190, garbage::collector::fn_00869190(u8)))
        .family(&garbage::GARBAGE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn garbage_guard() {
    // 008681c0: a guard set for a kind, already set or not.
    #[test]
    fn diff_011d_e804() {
        Diff::new(entry!(
            0x008681c0,
            garbage::collector::fn_008681c0(
                Ptr<GarbageCollectorGuard>,
                u32,
                u32,
            ) -> Ptr<GarbageCollectorGuard>
        ))
        .family(&garbage::GARBAGE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(0x011d_e804, c.word(1));
            vec![block(e, 8, &[0; 2]), c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
    }
    // 00868210: undoing it, set or not.
    Diff::new(entry!(
        0x00868210,
        garbage::collector::fn_00868210(Ptr<GarbageCollectorGuard>)
    ))
    .family(&garbage::GARBAGE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        let guard = block(e, 8, &[c.word(0), c.word(0)]);
        vec![guard]
    })
    .run()
    .assert_same();
    // 00868250: whether the object may be destroyed in place.
    #[test]
    fn diff_011d_df38() {
        Diff::new(entry!(0x00868250, garbage::collector::fn_00868250(Ptr) -> bool))
            .family(&garbage::GARBAGE)
            .family(&leaf::LEAVES)
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                world(e);
                let owner = if c.word(0) == 1 { object(e, 0x10) } else { 0 };
                e.mem.set_u32(0x011d_df38, owner);
                vec![object(e, 0x10)]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn garbage_array_helpers() {
    // 008691d0: the element address of an array.
    Diff::new(entry!(0x008691d0, garbage::collector::fn_008691d0(Ptr, u32) -> u32))
        .family(&garbage::GARBAGE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, c| {
            world(e);
            vec![array(e, 4, 2, &[0x11, 0x22]), c.word(0)]
        })
        .run()
        .assert_same();
    // 008691b0: whether an array is empty.
    Diff::new(entry!(0x008691b0, garbage::collector::fn_008691b0(Ptr) -> bool))
        .family(&garbage::GARBAGE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, c| {
            world(e);
            vec![array(e, 4, c.word(0) as u16, &[0x11, 0x22])]
        })
        .run()
        .assert_same();
    // 00869420..00869560: the array-kind helpers.
    Diff::new(entry!(
        0x00869420,
        garbage::collector::fn_00869420(u32, u32)
    ))
    .family(&garbage::GARBAGE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        vec![array(e, 4, 2, &[0, 0]), array(e, 4, 0, &[])]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008694c0,
        garbage::collector::fn_008694c0(u32, u32)
    ))
    .family(&garbage::GARBAGE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        vec![array(e, 4, 2, &[0, 0]), array(e, 4, 0, &[])]
    })
    .run()
    .assert_same();
}

#[test]
fn garbage_array_classes() {
    // 00418e00: SetSize of an NiTArray of biped animations.
    Diff::new(entry!(0x00418e00, garbage::collector::fn_00418e00(Ptr, u32) -> Ptr))
        .family(&garbage::GARBAGE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 3])])
        .setup(|e, c| {
            world(e);
            vec![array(e, 2, 1, &[0x11]), c.word(0)]
        })
        .run()
        .assert_same();
    // 004b0220: the NiPointer vector deleting destructor.
    Diff::new(entry!(0x004b0220, garbage::collector::fn_004b0220(Ptr) -> u32))
        .family(&garbage::GARBAGE)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            vec![array(e, 2, 1, &[0x11])]
        })
        .run()
        .assert_same();
    // 004dffa0: remove all of the temp effect array.
    Diff::new(entry!(
        0x004dffa0,
        garbage::collector::ni_t_array_ni_pointer_bs_temp_effect_remove_all(Ptr<NiTArray>)
    ))
    .family(&garbage::GARBAGE)
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        world(e);
        vec![array(e, 2, 1, &[0x11])]
    })
    .run()
    .assert_same();
    // 00869260: remove at an index of an NiPointer array.
    Diff::new(entry!(
        0x00869260,
        garbage::collector::ni_t_array_ni_pointer_ni_av_object_remove_at(Ptr, Ptr, u32) -> Ptr
    ))
    .family(&garbage::GARBAGE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, c| {
        world(e);
        let array = array(e, 4, 3, &[0x11, 0x22, 0x33]);
        vec![array, block(e, 4, &[0]), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn garbage_collector_core() {
    // 00867f80: no arguments.
    Diff::new(entry!(0x00867f80, garbage::collector::fn_00867f80()))
        .family(&garbage::GARBAGE)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            Vec::new()
        })
        .run()
        .assert_same();
    // 00867f90: the Add overload (a reference).

    // 00868270: the remove.
    Diff::new(entry!(
        0x00868270,
        garbage::collector::garbage_collector_remove(u32)
    ))
    .family(&garbage::GARBAGE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        vec![c.word(0)]
    })
    .run()
    .assert_same();
    // 00868740, 00868770: the array helpers.
    Diff::new(entry!(0x00868740, garbage::collector::fn_00868740(Ptr)))
        .family(&garbage::GARBAGE)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            vec![array(e, 2, 1, &[0x11])]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00868770,
        garbage::collector::fn_00868770(u32, u32)
    ))
    .family(&garbage::GARBAGE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        vec![simple_array(e, &[0, 0x44]), simple_array(e, &[])]
    })
    .run()
    .assert_same();
    // 00868ce0: a reference's clean-up.
    Diff::new(entry!(0x00868ce0, garbage::collector::fn_00868ce0(Ptr)))
        .family(&garbage::GARBAGE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            world(e);
            let _ = c.word(0);
            vec![object(e, 0x40)]
        })
        .run()
        .assert_same();
}
