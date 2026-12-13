//! Tests of `fn_topics`' commands, called through their records, on a dialogue info and its
//! responses built in the test's memory, with stand-ins of the game's response list and heap.

use super::*;
use crate::game::fixtures::{self, form, WEAP};
use crate::game::{HEAP_ALLOCATE, HEAP_FREE, TYPE_TOPIC_INFO};
use crate::test_support::*;
use std::cell::RefCell;

thread_local! {
    /// The response list's stand-in's calls, and the blocks the heap's stand-in freed.
    static ASKED: RefCell<Vec<(u32, u32)>> = const { RefCell::new(Vec::new()) };
    static FREED: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
}

/// The game's shared response list (a word: its first response), as the stand-in answers it.
const SHARED_LIST: u32 = 0x0300_8000;

fn engine() -> Engine {
    let mut e = crate::test_support::engine(true);
    fixtures::install(&mut e);
    e.register(GET_RESPONSE_LIST, |_, a| {
        ASKED.with(|v| v.borrow_mut().push((a[0], a[1])));
        SHARED_LIST.into_ret()
    });
    e.register(HEAP_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register(HEAP_FREE, |_, a| {
        FREED.with(|v| v.borrow_mut().push(a[1]));
        Ret::default()
    });
    e
}

/// Responses in the list, each with its text and buffer size.
fn responses(e: &mut Engine, texts: &[(&[u8], u16)]) -> Vec<u32> {
    let made: Vec<u32> = texts
        .iter()
        .map(|&(text, size)| {
            let r = e.mem.alloc(0x30);
            let data = e.mem.alloc(u32::from(size) + 1);
            e.mem.write(data, text);
            e.mem.set_u32(r + RESPONSE_TEXT, data);
            e.mem.set_u16(r + RESPONSE_TEXT + 4, text.len() as u16);
            e.mem.set_u16(r + RESPONSE_TEXT + 6, size);
            r
        })
        .collect();
    for pair in made.windows(2) {
        e.mem.set_u32(pair[0] + RESPONSE_NEXT, pair[1]);
    }
    e.mem.set_u32(SHARED_LIST, made[0]);
    made
}

/// A response's text, its length and buffer size.
fn text(e: &Engine, response: u32) -> (Vec<u8>, u16, u16) {
    let s = response + RESPONSE_TEXT;
    let len = e.mem.u16(s + 4);
    let bytes = (0..=u32::from(len))
        .map(|i| e.mem.u8(e.mem.u32(s) + i))
        .collect();
    (bytes, len, e.mem.u16(s + 6))
}

fn set(e: &mut Engine, index: i32, new: &[u8]) -> (u32, f64) {
    call(
        e,
        TOPIC_INFO_SET_NTH_RESPONSE_STRING,
        &[form_arg(1), int(index), s(new)],
    )
}

/// Each opcode is its `SO_fn_Topics` slot's.
#[test]
fn the_opcodes_are_their_slots() {
    let slot = crate::table::slot(TOPIC_INFO_SET_NTH_RESPONSE_STRING).unwrap();
    assert_eq!(
        (slot.name, slot.file),
        ("TopicInfoSetNthResponseString", "SO_fn_Topics")
    );
}

/// TopicInfoSetNthResponseString: the response at the index (from 0) of the list the game reads
/// for the info gets the text, in a new buffer when its own is too small (the old one freed),
/// else in its own; the result 1. An index past the last, an empty text, or a form that is no
/// dialogue info: nothing written, 0 (the last not asking the game for a list).
#[test]
fn the_nth_response_gets_the_text() {
    let mut e = engine();
    let info = form(&mut e, TYPE_TOPIC_INFO, 0x0005_0001);
    script_ref(&mut e, 1, info);
    let made = responses(&mut e, &[(b"Hi", 10), (b"Bye", 3)]);
    let old = e.mem.u32(made[1] + RESPONSE_TEXT);

    assert_eq!(set(&mut e, 1, b"So long"), (1, 1.0));
    assert_eq!(text(&e, made[1]), (b"So long\0".to_vec(), 7, 7));
    assert_eq!(FREED.with(|v| v.borrow_mut().split_off(0)), vec![old]);
    assert_eq!(ASKED.with(|v| v.borrow_mut().split_off(0)), vec![(info, 0)]);

    let own = e.mem.u32(made[0] + RESPONSE_TEXT);
    assert_eq!(set(&mut e, 0, b"Hello"), (1, 1.0));
    assert_eq!(text(&e, made[0]), (b"Hello\0".to_vec(), 5, 10));
    assert_eq!(e.mem.u32(made[0] + RESPONSE_TEXT), own, "its own buffer");
    assert!(FREED.with(|v| v.borrow().is_empty()));

    assert_eq!(set(&mut e, 2, b"Nobody"), (1, 0.0));
    assert_eq!(set(&mut e, 0, b""), (1, 0.0));
    assert_eq!(text(&e, made[0]).0, b"Hello\0".to_vec());
    ASKED.with(|v| v.borrow_mut().clear());
    let w = form(&mut e, WEAP, 0x0001_0001);
    script_ref(&mut e, 1, w);
    assert_eq!(set(&mut e, 0, b"Gun"), (1, 0.0));
    assert!(ASKED.with(|v| v.borrow().is_empty()));
}
