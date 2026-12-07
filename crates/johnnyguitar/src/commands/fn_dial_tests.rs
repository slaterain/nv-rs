//! Tests of `fn_dial`'s commands, called through their records.

use super::*;
use crate::systems::test_forms::*;
use crate::test_support::{call, int};

/// The opcode is its slot's command.
#[test]
fn the_opcode_is_its_slot() {
    let slot = crate::table::slot(SET_DIALOG_RESPONSE_OVERRIDE_VALUES).unwrap();
    assert_eq!(slot.name, "SetDialogResponseOverrideValues");
}

/// SetDialogResponseOverrideValues on a topic info: set with its values (the idles the X marker
/// and the flags all ones when not given), then taken out with a set-or-remove of 0; another form
/// sets nothing.
#[test]
fn a_topic_info_takes_and_drops_its_override() {
    let (mut e, _) = engine(true);
    let info = form(&mut e, TOPIC_INFO_VTABLE, 0x46, 0x0010_0001);
    let other = class(&mut e, false, false);
    let x_marker = form(&mut e, other, 0x20, 0x0000_003b);
    let speaker = form(&mut e, 0x0104_9d0c, 0x48, 0x0010_0002);
    let listener = form(&mut e, 0x0104_9d0c, 0x48, 0x0010_0003);
    let quest = form(&mut e, other, 0x47, 0x0010_0004);
    e.mem.set_u32(X_MARKER, x_marker);
    refs(&mut e, &[info, speaker, listener, quest]);
    let op = SET_DIALOG_RESPONSE_OVERRIDE_VALUES;
    call(&mut e, op, &[r(1), int(2), int(1), int(3), int(40)]);
    assert_eq!(
        dialogue_override::get(&mut e, 0x0010_0001, 2),
        Some(Override {
            emotion: 3,
            emotion_value: 40,
            speaker_idle: x_marker,
            listener_idle: x_marker,
            flags: u32::MAX,
        })
    );
    let args = [r(1), int(1), int(1), int(9), int(-1), r(2), r(3), int(1)];
    call(&mut e, op, &args);
    assert_eq!(
        dialogue_override::get(&mut e, 0x0010_0001, 1),
        Some(Override {
            emotion: 9,
            emotion_value: -1,
            speaker_idle: speaker,
            listener_idle: listener,
            flags: 1,
        })
    );
    call(&mut e, op, &[r(1), int(2), int(0), int(0), int(0)]);
    assert_eq!(dialogue_override::get(&mut e, 0x0010_0001, 2), None);
    assert!(dialogue_override::get(&mut e, 0x0010_0001, 1).is_some());
    call(&mut e, op, &[r(4), int(2), int(1), int(3), int(40)]);
    assert_eq!(dialogue_override::get(&mut e, 0x0010_0004, 2), None);
}
