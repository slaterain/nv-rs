//! Tests of `fn_dial`'s commands, called through their records.

use super::*;
use crate::systems::test_forms::*;
use crate::test_support::{call, int};

/// The opcodes are their slots' commands.
#[test]
fn the_opcodes_are_their_slots() {
    let name = |op| crate::table::slot(op).unwrap().name;
    assert_eq!(
        name(DIALOG_RESPONSE_ADD_RELATED_TOPIC),
        "DialogResponseAddRelatedTopic"
    );
    assert_eq!(
        name(SET_DIALOG_RESPONSE_OVERRIDE_VALUES),
        "SetDialogResponseOverrideValues"
    );
}

/// DialogResponseAddRelatedTopic, as TweaksTTW calls it (`info topic 1 0`): the lists made for an
/// info without them, a choice put at the position (the start when not given, -2 the end, none
/// past the list), a follow up in its own list; another kind or another form adds nothing.
#[test]
fn a_topic_info_gets_related_topics() {
    let (mut e, _) = engine(true);
    e.register_double(0x0061_ce40, |e, a| {
        e.mem.write(a[0], &[0u8; 0x18]);
        a[0].into_ret()
    });
    let info = form(&mut e, TOPIC_INFO_VTABLE, 0x46, 0x0010_0001);
    let other = class(&mut e, false, false);
    let topics: Vec<u32> = (0..4)
        .map(|i| form(&mut e, other, 0x45, 0x0010_0010 + i))
        .collect();
    let mut forms = vec![info];
    forms.extend(&topics);
    refs(&mut e, &forms);
    let op = DIALOG_RESPONSE_ADD_RELATED_TOPIC;
    call(&mut e, op, &[r(1), r(2), int(3)]);
    call(&mut e, op, &[r(2), r(3), int(1)]);
    assert_eq!(e.mem.u32(info + 0x38), 0);
    call(&mut e, op, &[r(1), r(2), int(1), int(0)]);
    call(&mut e, op, &[r(1), r(3), int(1)]);
    call(&mut e, op, &[r(1), r(4), int(1), int(-2)]);
    call(&mut e, op, &[r(1), r(5), int(1), int(1)]);
    call(&mut e, op, &[r(1), r(5), int(1), int(9)]);
    call(&mut e, op, &[r(1), r(2), int(2), int(0)]);
    let related = e.mem.u32(info + 0x38);
    let items = |e: &Engine, list| crate::systems::list_items(e, list);
    assert_eq!(items(&e, related), []);
    assert_eq!(
        items(&e, related + 8),
        [topics[1], topics[3], topics[0], topics[2]]
    );
    assert_eq!(items(&e, related + 0x10), [topics[0]]);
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
