//! The shader layer's small unnamed helpers (`engine_typed::shader::misc`) against the translations:
//! the borrowed byte and the word at +0xc, and the `SaveBinary` jump.
//!
//! The jump's target is a translation, so it runs on both sides; its stream world is left empty, so
//! both stop at the same place, after the jump's call has been compared.

use super::Common;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader;

#[test]
fn misc_field_setters() {
    // The byte at +2: any word's low byte.
    Diff::new(entry!(
        0x00ba_3750,
        shader::misc::set_borrowed_byte(Ptr<_>, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 0x1234_5601, 0xffff_ffff])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x10);
        e.mem.write(this, &[0xcc; 0x10]);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
    // The word at +0xc.
    Diff::new(entry!(
        0x00ba_3760,
        shader::misc::set_word_at_c(Ptr<_>, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0x1234_5678, 0xffff_ffff])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x10);
        e.mem.write(this, &[0xcc; 0x10]);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn misc_save_binary_jump_forwards() {
    // The jump passes the property and the stream on; the target is a translation whose world is
    // empty here, so both sides stop at the same read after the call is compared.
    Diff::new(entry!(
        0x00bb_7160,
        shader::misc::shader_property_save_binary(Ptr<_>, u32)
    ))
    .common()
    .expect_stops(|_| true)
    .inputs(&[Input::Of(&[0, 0x1234])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x40);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}
