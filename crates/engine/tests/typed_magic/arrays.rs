//! The 4-byte element array helpers (`magic::arrays`) against their translations.
//!
//! The placement call answers the element's own address except where a flag in memory says it
//! fails; the pointer constructor, the `NiPointer` destructor and the free are stand-ins, and
//! the array object's vtable slot 4 answers the fixed block.

use super::ret;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::magic::{self, arrays};

const BLOCK: u32 = 0x0330_0000;
const SEEN: u32 = 0x0330_1000;
const FAIL_AT: u32 = 0x0330_2000;

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// The world: the block, the placement call (failing at the element whose word is set),
/// the pointer constructor and destructor, and the array object's vtable.
fn world(e: &mut Engine) {
    e.mem.map(BLOCK, 0x1000);
    e.mem.map(SEEN, 0x1000);
    e.mem.map(FAIL_AT, 0x1000);
    e.register_double(0x006e_6da0, |e, a| {
        let addr = a[1];
        let fail = e.mem.u32(FAIL_AT);
        ret(if addr == fail { 0 } else { addr })
    });
    e.register_double(0x0063_3c90, |e, a| {
        e.mem.set_u32(SEEN + a[1] % 0x100, a[0]);
        Ret::default()
    });
    e.register_double(0x0045_cec0, |e, a| {
        e.mem.set_u32(SEEN + 0x400 + a[0] % 0x100, 0xdead);
        Ret::default()
    });
    e.register_double(0x0040_1030, nothing);
    e.mem.set_u32(BLOCK, 0x0330_0f00);
    e.mem.set_u32(0x0330_0f00 + 4, 0x00ff_3004);
    e.register_double(0x00ff_3004, |_, _| ret(BLOCK + 0x800));
}

#[test]
fn construct_elements() {
    Diff::new(entry!(
        0x0082_2780,
        arrays::construct_elements(Ptr, u32, u32)
    ))
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 3]), Input::Flag])
    .setup(|e, c| {
        world(e);
        let base = BLOCK + c.word(0) * 0x100;
        e.mem
            .set_u32(FAIL_AT, if c.word(2) != 0 { base + 4 } else { 0 });
        vec![0x99, base, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn array_object_construct() {
    Diff::new(entry!(
        0x0082_2860,
        arrays::array_object_construct(Ptr, u32, u32)
    ))
    .family(&magic::MAGIC)
    .inputs(&[Input::Of(&[0, 2, 5]), Input::Of(&[0, 1, 3])])
    .setup(|e, c| {
        world(e);
        let this = BLOCK;
        vec![this, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn destroy_elements() {
    Diff::new(entry!(0x0082_2820, arrays::destroy_elements(Ptr, u32, u32)))
        .family(&magic::MAGIC)
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 3])])
        .setup(|e, c| {
            world(e);
            vec![0x99, BLOCK + c.word(0) * 0x100, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn element_delete() {
    Diff::new(entry!(0x0082_28f0, arrays::element_delete(Ptr, u32) -> Ptr))
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            world(e);
            vec![BLOCK + c.word(0) * 0x100, c.word(1)]
        })
        .run()
        .assert_same();
}
