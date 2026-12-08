//! Tests of `fn_av`'s commands, called through their records.

use super::*;
use crate::systems::test_forms::*;
use crate::test_support::{line, RESULT};

/// The opcode is its slot's command, under its alias too.
#[test]
fn the_opcode_is_its_slot() {
    let slot = crate::table::slot(GET_THRESHOLDED_ACTOR_VALUE).unwrap();
    assert_eq!(
        (slot.name, slot.alias),
        ("GetThresholdedActorValue", "GetThresholdAV")
    );
}

/// An actor value argument as the compiler writes it: its 16-bit code.
fn av(code: u16) -> Vec<u8> {
    code.to_le_bytes().to_vec()
}

/// Calls the command with `this` as the calling reference: the result.
fn threshold_of(e: &mut Engine, this: u32, code: u16) -> f64 {
    let mut words = line(e, GET_THRESHOLDED_ACTOR_VALUE, &[av(code)]);
    words[2] = this;
    e.mem.set_f64(RESULT, 9.0);
    let execute = e
        .mem
        .u32(nvse::table::record_of(e, GET_THRESHOLDED_ACTOR_VALUE) + 0x18);
    e.call(execute, &words);
    e.mem.f64(RESULT)
}

/// GetThresholdAV (as `Player.GetThresholdAV Perception`): the game's
/// thresholded value of the code read, asked of the actor's value owner (+0xA4); another reference
/// is not asked and answers 0.
#[test]
fn the_game_thresholds_the_value() {
    let (mut e, _) = engine(true);
    let asked = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let log = asked.clone();
    e.register_double(THRESHOLDED_ACTOR_VALUE, move |_, a| {
        log.borrow_mut().push((a[0], a[1]));
        (a[1] as f32 + 0.5).into_ret()
    });
    let actor_class = class(&mut e, true, true);
    let actor = form(&mut e, actor_class, 0x3b, 0x0010_0001);
    assert_eq!(threshold_of(&mut e, actor, 6), 6.5);
    assert_eq!(*asked.borrow(), [(actor + AV_OWNER, 6)]);
    let plain = class(&mut e, true, false);
    let reference = form(&mut e, plain, 0x3a, 0x0010_0002);
    assert_eq!(threshold_of(&mut e, reference, 6), 0.0);
    assert_eq!(asked.borrow().len(), 1);
}
