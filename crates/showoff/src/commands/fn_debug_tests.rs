//! Tests of `fn_debug`'s commands, called through their records, on forms built in the test's
//! memory ([`crate::game::fixtures`]).

use super::*;
use crate::game::fixtures::{self, form, reference, WEAP};
use crate::test_support::*;

/// Each opcode is its `SO_fn_Debug` slot's.
#[test]
fn the_opcodes_are_their_slots() {
    let slot = crate::table::slot(IS_BASE_FORM).unwrap();
    assert_eq!((slot.name, slot.file), ("IsBaseForm", "SO_fn_Debug"));
}

/// IsBaseForm: a base form 1, a reference (an actor too) 0, no form 0.
#[test]
fn base_forms_are_no_references() {
    let mut e = engine(true);
    fixtures::install(&mut e);
    let base = form(&mut e, WEAP, 0x0001_0001);
    let placed = reference(&mut e, base, false, 0x0003_0001);
    let actor = reference(&mut e, base, true, 0x0003_0002);
    for (index, form, answer) in [(1, base, 1.0), (2, placed, 0.0), (3, actor, 0.0)] {
        script_ref(&mut e, index, form);
        assert_eq!(call(&mut e, IS_BASE_FORM, &[form_arg(index)]), (1, answer));
    }
    assert_eq!(call(&mut e, IS_BASE_FORM, &[]), (1, 0.0));
}
