//! Tests of `text`'s commands, called through their records on memory built in the test.

use super::*;
use crate::systems::test_forms::{class, form, r, refs};
use crate::test_support::{int, line, s, LIST, RESULT};
use std::cell::RefCell;
use std::rc::Rc;

/// An argument the reader refuses: a global by script reference 0 (none).
fn unreadable() -> Vec<u8> {
    vec![b'G', 0, 0]
}

/// The game's heap stood in (each free logged in the answer), the player and the map menu unset.
fn engine() -> (Engine, Rc<RefCell<Vec<u32>>>) {
    let (mut e, freed) = crate::systems::test_forms::engine(true);
    for page in [PLAYER & !0xfff, MAP_MENU & !0xfff] {
        if !e.mem.is_mapped(page) {
            e.map(page, 0x1000);
        }
    }
    (e, freed)
}

/// Calls the command with `preset` in the result: the result after it.
fn run(e: &mut Engine, opcode: u32, args: &[Vec<u8>], preset: f64) -> f64 {
    let words = line(e, opcode, args);
    e.mem.set_f64(RESULT, preset);
    let execute = e.mem.u32(nvse::table::record_of(e, opcode) + 0x18);
    assert_eq!(e.call(execute, &words).eax & 0xff, 1);
    e.mem.f64(RESULT)
}

/// One call of a game function: its address, its words and the texts at the words `texts` names.
type Call = (u32, Vec<u32>, Vec<Vec<u8>>);

/// The game functions `addrs` (each with the indexes of its words that are texts) logged, in the
/// order they are called, into one log.
fn record(e: &mut Engine, addrs: &[(u32, Vec<usize>)]) -> Rc<RefCell<Vec<Call>>> {
    let calls = Rc::new(RefCell::new(Vec::new()));
    for (addr, texts) in addrs.iter().cloned() {
        let log = calls.clone();
        e.register_double(addr, move |e, a| {
            let texts = texts.iter().map(|&i| e.mem.cstr(a[i])).collect();
            log.borrow_mut().push((addr, a.to_vec(), texts));
            Ret::default()
        });
    }
    calls
}

/// The console's echoes in console mode, each its format and the first `n` words after it.
type Printed = Rc<RefCell<Vec<(Vec<u8>, Vec<u32>)>>>;
/// Each `GetColor` call's manager and type.
type Asked = Rc<RefCell<Vec<(u32, u32)>>>;

fn console(e: &mut Engine, n: u32) -> Printed {
    let console = e.mem.alloc(0x10);
    e.register(0x005e_23f0, |_, _| 1u32.into_ret());
    e.register_double(0x0071_b160, move |_, _| console.into_ret());
    let printed = Rc::new(RefCell::new(Vec::new()));
    let p = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        let words = (0..n).map(|i| e.mem.u32(a[2] + 4 * i)).collect();
        p.borrow_mut().push((e.mem.cstr(a[1]), words));
        Ret::default()
    });
    printed
}

/// The system colour manager stood in: the manager's address, and each `GetColor` call's type,
/// answered with the type in the top byte over `0x00112244` (its low byte the one the commands
/// drop).
fn colors(e: &mut Engine) -> (u32, Asked) {
    let manager = e.mem.alloc(0x10);
    e.register_double(SYSTEM_COLOR_MANAGER, move |_, _| manager.into_ret());
    let asked = Rc::new(RefCell::new(Vec::new()));
    let log = asked.clone();
    e.register_double(GET_COLOR, move |_, a| {
        log.borrow_mut().push((a[0], a[1]));
        ((a[1] << 24) | 0x0011_2244).into_ret()
    });
    (manager, asked)
}

/// Script locals 1 to `n` in the call's event list (`LIST` +0xC), each -1, at
/// `LIST + 0x200 + 0x10 * (id - 1)` (the value +8).
fn set_locals(e: &mut Engine, n: u32) {
    let first = LIST + 0x200;
    for i in 0..n {
        let local = first + 0x10 * i;
        e.mem.set_u32(local, i + 1);
        e.mem.set_f64(local + 8, -1.0);
        let node = LIST + 0x100 + 8 * i;
        e.mem.set_u32(node, local);
        e.mem
            .set_u32(node + 4, if i + 1 < n { node + 8 } else { 0 });
    }
    e.mem.set_u32(LIST + 0xc, LIST + 0x100);
}

fn local_value(e: &Engine, id: u32) -> f64 {
    e.mem.f64(LIST + 0x200 + 0x10 * (id - 1) + 8)
}

/// A script local argument (`f` and its id).
fn local_arg(id: u16) -> Vec<u8> {
    let mut b = vec![b'f'];
    b.extend_from_slice(&id.to_le_bytes());
    b
}

/// The opcodes of the commands built here are their 5.28 slots'.
#[test]
fn the_opcodes_are_the_slots() {
    for (opcode, name) in [
        (QUEUE_OBJECTIVE_TEXT, "QueueObjectiveText"),
        (QUEUE_CINEMATIC_TEXT, "QueueCinematicText"),
        (GET_SYSTEM_COLOR, "GetSystemColor"),
        (GET_SYSTEM_COLOR_ALT, "GetSystemColorAlt"),
        (PUSH_UI_QUEST_TO_TOP, "PushUIQuestToTop"),
    ] {
        assert_eq!(crate::table::slot(opcode).unwrap().name, name);
    }
}

/// QueueObjectiveText: `0077A5B0` with the text, the first integer as it is and 1 for a second
/// integer of 0 (else 0); without the integers the flags are 0 and 1. The result 1; a failed
/// read calls nothing and answers 0.
#[test]
fn an_objective_line_is_queued() {
    let (mut e, _) = engine();
    let calls = record(&mut e, &[(SHOW_QUEST_OBJECTIVE, vec![0])]);
    let op = QUEUE_OBJECTIVE_TEXT;
    assert_eq!(
        run(&mut e, op, &[s(b"Find the chip"), int(1), int(0)], 9.0),
        1.0
    );
    assert_eq!(run(&mut e, op, &[s(b"Again"), int(7), int(3)], 9.0), 1.0);
    assert_eq!(run(&mut e, op, &[s(b"Plain")], 9.0), 1.0);
    assert_eq!(run(&mut e, op, &[s(b"x"), unreadable()], 9.0), 0.0);
    let calls = calls.borrow();
    let words: Vec<_> = calls.iter().map(|(_, w, _)| w[1..].to_vec()).collect();
    assert_eq!(words, [vec![1u32, 1], vec![7, 0], vec![0, 1]]);
    let texts: Vec<_> = calls.iter().map(|(_, _, t)| t[0].clone()).collect();
    assert_eq!(
        texts,
        [
            b"Find the chip".to_vec(),
            b"Again".to_vec(),
            b"Plain".to_vec()
        ]
    );
}

/// QueueCinematicText with only its two texts: `0076B960` with the title, the subtitle, 1 (queue
/// priority 0 appends), justification 0, fonts -1 and an empty sound; the quest name is not
/// hidden. The result 1.
#[test]
fn cinematic_text_takes_its_defaults() {
    let (mut e, _) = engine();
    let calls = record(
        &mut e,
        &[
            (KILL_QUEST_NAME, vec![]),
            (SET_CUSTOM_QUEST_TEXT, vec![0, 1, 6]),
        ],
    );
    let result = run(
        &mut e,
        QUEUE_CINEMATIC_TEXT,
        &[s(b"Chapter One"), s(b"The Mojave")],
        9.0,
    );
    assert_eq!(result, 1.0);
    let calls = calls.borrow();
    assert_eq!(calls.len(), 1);
    let (addr, words, texts) = &calls[0];
    assert_eq!(*addr, SET_CUSTOM_QUEST_TEXT);
    assert_eq!(words[2..6], [1, 0, u32::MAX, u32::MAX]);
    assert_eq!(
        texts,
        &[b"Chapter One".to_vec(), b"The Mojave".to_vec(), Vec::new()]
    );
}

/// QueueCinematicText with everything given: priority 1 passes 0; priority 2 passes 0 and first
/// hides the quest name (`0077F500`); a justification above 2 (also a negative one, read
/// unsigned) passes 2; the fonts and the sound as given. A failed read calls nothing and answers
/// 0.
#[test]
fn cinematic_text_takes_its_arguments() {
    let (mut e, _) = engine();
    let calls = record(
        &mut e,
        &[
            (KILL_QUEST_NAME, vec![]),
            (SET_CUSTOM_QUEST_TEXT, vec![0, 1, 6]),
        ],
    );
    let op = QUEUE_CINEMATIC_TEXT;
    let args = |priority: i32, justification: i32| {
        vec![
            s(b"T"),
            s(b"S"),
            s(b"UIQuestUpdate"),
            int(priority),
            int(justification),
            int(3),
            int(5),
        ]
    };
    assert_eq!(run(&mut e, op, &args(1, 1), 9.0), 1.0);
    assert_eq!(run(&mut e, op, &args(2, 7), 9.0), 1.0);
    assert_eq!(run(&mut e, op, &args(0, -1), 9.0), 1.0);
    let failed = [s(b"T"), s(b"S"), s(b""), unreadable()];
    assert_eq!(run(&mut e, op, &failed, 9.0), 0.0);
    let calls = calls.borrow();
    let summary: Vec<_> = calls
        .iter()
        .map(|(addr, words, _)| {
            if *addr == KILL_QUEST_NAME {
                (*addr, Vec::new())
            } else {
                (*addr, words[2..6].to_vec())
            }
        })
        .collect();
    assert_eq!(
        summary,
        [
            (SET_CUSTOM_QUEST_TEXT, vec![0, 1, 3, 5]),
            (KILL_QUEST_NAME, Vec::new()),
            (SET_CUSTOM_QUEST_TEXT, vec![0, 2, 3, 5]),
            (SET_CUSTOM_QUEST_TEXT, vec![1, 2, 3, 5]),
        ]
    );
    assert_eq!(
        calls[0].2,
        [b"T".to_vec(), b"S".to_vec(), b"UIQuestUpdate".to_vec()]
    );
}

/// GetSystemColor: the manager's colour of the type without its low byte, echoed with the type
/// and the colour; types 0 and 6, and a failed read, ask nothing and leave the result alone.
#[test]
fn a_system_color_is_packed() {
    let (mut e, _) = engine();
    let (manager, asked) = colors(&mut e);
    let printed = console(&mut e, 2);
    assert_eq!(
        run(&mut e, GET_SYSTEM_COLOR, &[int(2)], 9.0),
        f64::from(0x0002_1122u32)
    );
    for args in [vec![int(0)], vec![int(6)], vec![unreadable()]] {
        assert_eq!(run(&mut e, GET_SYSTEM_COLOR, &args, 9.0), 9.0);
    }
    assert_eq!(asked.borrow().as_slice(), &[(manager, 2)]);
    assert_eq!(
        printed.borrow().as_slice(),
        &[(b"GetSystemColor %d >> 0x%X".to_vec(), vec![2, 0x0002_1122])]
    );
}

/// GetSystemColorAlt: red, green and blue of the type's colour into the three variables, echoed
/// with the type and each component's double as two words; the result 0. Type 6 writes nothing
/// and answers 0.
#[test]
fn a_system_color_is_split() {
    let (mut e, _) = engine();
    let (manager, asked) = colors(&mut e);
    let printed = console(&mut e, 7);
    set_locals(&mut e, 3);
    let vars = [local_arg(1), local_arg(2), local_arg(3)];
    let args = |kind: i32| {
        let mut args = vec![int(kind)];
        args.extend(vars.iter().cloned());
        args
    };
    assert_eq!(run(&mut e, GET_SYSTEM_COLOR_ALT, &args(6), 9.0), 0.0);
    assert_eq!(
        (local_value(&e, 1), local_value(&e, 2), local_value(&e, 3)),
        (-1.0, -1.0, -1.0)
    );
    assert_eq!(run(&mut e, GET_SYSTEM_COLOR_ALT, &args(5), 9.0), 0.0);
    // 0x05112244 >> 8: red 0x05, green 0x11, blue 0x22.
    assert_eq!(
        (local_value(&e, 1), local_value(&e, 2), local_value(&e, 3)),
        (5.0, 17.0, 34.0)
    );
    assert_eq!(asked.borrow().as_slice(), &[(manager, 5)]);
    let mut words = vec![5];
    for v in [5.0, 17.0, 34.0] {
        words.extend(double_words(v));
    }
    assert_eq!(
        printed.borrow().as_slice(),
        &[(b"GetSystemColor %d >> %d %d %d".to_vec(), words)]
    );
}

/// An objective of `quest` (`BGSQuestObjective::quest` at +0x10).
fn objective(e: &mut Engine, quest: u32) -> u32 {
    let objective = e.mem.alloc(0x24);
    e.mem.set_u32(objective + OBJECTIVE_QUEST, quest);
    objective
}

/// The player with its objective list holding `items` (the head node in place, the others
/// fresh): the head node and the other nodes.
fn player_objectives(e: &mut Engine, items: &[u32]) -> (u32, Vec<u32>) {
    let player = e.mem.alloc(0x800);
    e.mem.set_u32(PLAYER, player);
    let head = player + PLAYER_OBJECTIVES;
    let mut nodes = Vec::new();
    let mut node = head;
    for (i, &item) in items.iter().enumerate() {
        e.mem.set_u32(node, item);
        let next = if i + 1 < items.len() {
            let next = e.mem.alloc(8);
            nodes.push(next);
            next
        } else {
            0
        };
        e.mem.set_u32(node + NODE_NEXT, next);
        node = next;
    }
    (head, nodes)
}

/// The items of the list from its head node, in order.
fn items(e: &Engine, head: u32) -> Vec<u32> {
    let mut items = Vec::new();
    let mut node = head;
    while node != 0 {
        items.push(e.mem.u32(node));
        node = e.mem.u32(node + NODE_NEXT);
    }
    items
}

/// A map menu whose quest list's `FreeAllTiles` logs its `this`, with an item count of 4.
fn map_menu(e: &mut Engine) -> (u32, Rc<RefCell<Vec<u32>>>) {
    let map = e.mem.alloc(0x230);
    e.mem.set_u32(MAP_MENU, map);
    let vtable = e.mem.alloc(0x40);
    let free_all_tiles = e.mem.alloc(0x10);
    e.mem.set_u32(vtable + FREE_ALL_TILES, free_all_tiles);
    e.mem.set_u32(map + MAP_QUEST_LIST, vtable);
    e.mem.set_u16(map + MAP_QUEST_LIST + LIST_BOX_ITEM_COUNT, 4);
    let freed = Rc::new(RefCell::new(Vec::new()));
    let log = freed.clone();
    e.register_double(free_all_tiles, move |_, a| {
        log.borrow_mut().push(a[0]);
        Ret::default()
    });
    (map, freed)
}

/// Two quests (form type 0x47) and a faction, references 1 to 3 of the script.
fn quests(e: &mut Engine) -> [u32; 3] {
    let vtable = class(e, false, false);
    let first = form(e, vtable, 0x47, 0x0010_0001);
    let second = form(e, vtable, 0x47, 0x0010_0002);
    let faction = form(e, vtable, 0x08, 0x0010_0003);
    refs(e, &[first, second, faction]);
    [first, second, faction]
}

/// PushUIQuestToTop: the quest's objectives first, then the others, each in its order, an empty
/// node dropped; the nodes past the head node freed and the list rebuilt in new ones from the
/// game's heap; the map menu's quest list frees its tiles and counts 0. The result 1.
#[test]
fn a_quests_objectives_go_to_the_top() {
    let (mut e, freed) = engine();
    let [quest, other, _] = quests(&mut e);
    let [a, b, c, d] = [other, quest, other, quest].map(|q| objective(&mut e, q));
    let (head, nodes) = player_objectives(&mut e, &[a, b, 0, c, d]);
    let (map, tiles_freed) = map_menu(&mut e);
    assert_eq!(run(&mut e, PUSH_UI_QUEST_TO_TOP, &[r(1)], 9.0), 1.0);
    assert_eq!(items(&e, head), [b, d, a, c]);
    assert_eq!(freed.borrow().as_slice(), nodes.as_slice());
    assert_eq!(tiles_freed.borrow().as_slice(), &[map + MAP_QUEST_LIST]);
    assert_eq!(e.mem.u16(map + MAP_QUEST_LIST + LIST_BOX_ITEM_COUNT), 0);
}

/// PushUIQuestToTop without a map menu still rebuilds the list and answers 1; a list of only the
/// quest's objective keeps its head node and frees nothing.
#[test]
fn the_list_is_rebuilt_without_a_map_menu() {
    let (mut e, freed) = engine();
    let [quest, other, _] = quests(&mut e);
    let [a, b] = [other, quest].map(|q| objective(&mut e, q));
    let (head, nodes) = player_objectives(&mut e, &[a, b]);
    assert_eq!(run(&mut e, PUSH_UI_QUEST_TO_TOP, &[r(1)], 9.0), 1.0);
    assert_eq!(items(&e, head), [b, a]);
    assert_eq!(freed.borrow().as_slice(), nodes.as_slice());
    let (head, _) = player_objectives(&mut e, &[b]);
    freed.borrow_mut().clear();
    assert_eq!(run(&mut e, PUSH_UI_QUEST_TO_TOP, &[r(1)], 9.0), 1.0);
    assert_eq!(items(&e, head), [b]);
    assert!(freed.borrow().is_empty());
}

/// PushUIQuestToTop answers 0 and changes nothing with no player, a head node holding no
/// objective (even with the quest's objective after it), no objective of the quest, or a form
/// that is not a quest (a failed read).
#[test]
fn nothing_moves_without_the_quests_objectives() {
    let (mut e, freed) = engine();
    let [quest, other, _] = quests(&mut e);
    let (map, tiles_freed) = map_menu(&mut e);
    assert_eq!(run(&mut e, PUSH_UI_QUEST_TO_TOP, &[r(1)], 9.0), 0.0);
    let [a, b] = [other, quest].map(|q| objective(&mut e, q));
    let cases: [(Vec<u32>, u16); 3] = [(vec![0, b], 1), (vec![a, a], 1), (vec![a, b], 3)];
    for (list, reference) in cases {
        let (head, _) = player_objectives(&mut e, &list);
        let result = run(&mut e, PUSH_UI_QUEST_TO_TOP, &[r(reference)], 9.0);
        assert_eq!(result, 0.0, "{list:?} {reference}");
        assert_eq!(items(&e, head), list);
    }
    assert!(freed.borrow().is_empty());
    assert!(tiles_freed.borrow().is_empty());
    assert_eq!(e.mem.u16(map + MAP_QUEST_LIST + LIST_BOX_ITEM_COUNT), 4);
}
