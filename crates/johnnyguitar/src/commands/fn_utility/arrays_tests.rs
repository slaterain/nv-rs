//! Tests of `fn_utility::arrays`' commands, called through their records, on forms, arrays and
//! radio lists built in the test's memory.

use super::*;
use crate::test_support::*;
use std::collections::HashMap;

/// The stand-in for a form's `GetEditorID` (vtable +0x130): the text pointer at the form's +0x20.
const GETTER: u32 = 0x0f20_0000;

/// An engine with the form's editor-id getter stood in.
fn engine_with_getter() -> Engine {
    let mut e = engine(true);
    e.register(GETTER, |e, a| e.mem.u32(a[0] + 0x20).into_ret());
    e
}

/// Stands in for `LookupFormByID` over `forms` (id to form); any other id has no form.
fn lookup(e: &mut Engine, forms: &[(u32, u32)]) {
    let table: HashMap<u32, u32> = forms.iter().copied().collect();
    e.register_double(LOOKUP_FORM, move |_, a| {
        table.get(&a[0]).copied().unwrap_or(0).into_ret()
    });
}

/// A form with the getter's vtable, id `id` and editor id `name`; the form and its id as the
/// lookup's pair.
fn named(e: &mut Engine, id: u32, name: &[u8]) -> (u32, u32) {
    let vtable = e.mem.alloc(0x200);
    e.mem.set_u32(vtable + GET_EDITOR_ID_SLOT, GETTER);
    let form = e.mem.alloc(0x40);
    e.mem.set_u32(form, vtable);
    e.mem.set_u32(form + FORM_ID, id);
    let text = e.mem.alloc(0x40);
    e.mem.write(text, name);
    e.mem.set_u8(text + name.len() as u32, 0);
    e.mem.set_u32(form + 0x20, text);
    (id, form)
}

/// A packed array of `data`.
fn array_of(e: &mut Engine, data: &[Value]) -> u32 {
    let id = vars::create_array(e, vars::KEY_NUMBER, true, 0);
    for (i, v) in data.iter().enumerate() {
        vars::set_element(e, id, &Key::Number(i as f64), v.clone());
    }
    id
}

/// The elements of the array a command answered (the result's id).
fn data_of(e: &Engine, array: f64) -> Vec<Data> {
    array_elements(e, array as u32).expect("an array").1
}

/// A tList of `items`, its nodes in game memory; its head.
fn tlist(e: &mut Engine, items: &[u32]) -> u32 {
    let nodes: Vec<u32> = items.iter().map(|_| e.mem.alloc(8)).collect();
    for (i, &item) in items.iter().enumerate() {
        e.mem.set_u32(nodes[i], item);
        e.mem
            .set_u32(nodes[i] + 4, nodes.get(i + 1).copied().unwrap_or(0));
    }
    nodes.first().copied().unwrap_or_else(|| e.mem.alloc(8))
}

/// Each opcode is its `fn_utility` slot's.
#[test]
fn the_opcodes_are_the_slots() {
    for (opcode, name) in [
        (AR_SORT_EDITOR, "ar_SortEditor"),
        (GET_ALL_GAME_RADIOS, "GetAllGameRadios"),
        (GET_AVAILABLE_RADIOS, "GetAvailableRadios"),
        (AR_SHUFFLE, "ar_Shuffle"),
    ] {
        let slot = crate::table::slot(opcode).unwrap();
        assert_eq!((slot.name, slot.file), (name, "fn_utility"));
    }
}

/// ar_SortEditor: the forms come out in `strcmp` order of their editor ids, descending with a flag
/// above 0, and a second form with an editor id already there is left out (the first is kept).
#[test]
fn sort_editor_orders_by_editor_id() {
    let mut e = engine_with_getter();
    let pairs = [
        named(&mut e, 0x11, b"Charlie"),
        named(&mut e, 0x12, b"alpha"),
        named(&mut e, 0x13, b"Bravo"),
        named(&mut e, 0x14, b"Charlie"),
    ];
    lookup(&mut e, &pairs);
    let input = array_of(&mut e, &pairs.map(|(id, _)| Value::Form(id)));
    let (_, r) = call(&mut e, AR_SORT_EDITOR, &[int(input as i32)]);
    assert_eq!(
        data_of(&e, r),
        [Data::Form(0x13), Data::Form(0x11), Data::Form(0x12)]
    );
    let (_, r) = call(&mut e, AR_SORT_EDITOR, &[int(input as i32), int(1)]);
    assert_eq!(
        data_of(&e, r),
        [Data::Form(0x12), Data::Form(0x11), Data::Form(0x13)]
    );
    let (_, r) = call(&mut e, AR_SORT_EDITOR, &[int(input as i32), int(0)]);
    assert_eq!(data_of(&e, r).len(), 3);
}

/// ar_SortEditor: an element that is not a form, no such array or an empty one: no array is
/// assigned (the result 0); an empty array answers an empty array.
#[test]
fn sort_editor_fails_without_forms() {
    let mut e = engine_with_getter();
    let (id, form) = named(&mut e, 0x11, b"A");
    lookup(&mut e, &[(id, form)]);
    let mixed = array_of(&mut e, &[Value::Form(id), Value::Number(3.0)]);
    assert_eq!(call(&mut e, AR_SORT_EDITOR, &[int(mixed as i32)]), (1, 0.0));
    let gone = array_of(&mut e, &[Value::Form(0x99)]);
    assert_eq!(call(&mut e, AR_SORT_EDITOR, &[int(gone as i32)]), (1, 0.0));
    assert_eq!(call(&mut e, AR_SORT_EDITOR, &[int(0x7777)]), (1, 0.0));
    let empty = array_of(&mut e, &[]);
    let (_, r) = call(&mut e, AR_SORT_EDITOR, &[int(empty as i32)]);
    assert!(r != 0.0 && data_of(&e, r).is_empty());
}

/// ar_Shuffle: the answer is a permutation of the input (numbers, forms, strings and arrays
/// alike) with element 0 in place; the input is left as it was.
#[test]
fn shuffle_permutes_all_but_the_first() {
    let mut e = engine_with_getter();
    let (id, form) = named(&mut e, 0x11, b"A");
    lookup(&mut e, &[(id, form)]);
    let inner = array_of(&mut e, &[]);
    let values = [
        Value::Number(100.0),
        Value::Number(1.0),
        Value::Form(id),
        Value::Str(b"text".to_vec()),
        Value::Array(inner),
        Value::Number(2.0),
        Value::Number(3.0),
    ];
    let input = array_of(&mut e, &values);
    let before = data_of(&e, f64::from(input));
    let mut moved = false;
    for _ in 0..20 {
        let (_, r) = call(&mut e, AR_SHUFFLE, &[int(input as i32)]);
        let out = data_of(&e, r);
        assert_eq!(out[0], Data::Number(100.0));
        assert_eq!(out.len(), before.len());
        for item in &before {
            assert_eq!(
                out.iter().filter(|d| *d == item).count(),
                before.iter().filter(|d| *d == item).count()
            );
        }
        moved |= out != before;
    }
    assert!(
        moved,
        "twenty shuffles of six movable elements left them all in place"
    );
    assert_eq!(data_of(&e, f64::from(input)), before);
}

/// ar_Shuffle draws from a generator of its own: xNVSE's `MT19937` (`Rand`'s) gives the same
/// next number after a shuffle as it would have without one.
#[test]
fn shuffle_leaves_the_shared_random_stream_alone() {
    let mut e = engine_with_getter();
    let values: Vec<Value> = (0..8).map(|i| Value::Number(f64::from(i))).collect();
    let input = array_of(&mut e, &values);
    e.ext::<nvse::Nvse>().mt.init_genrand(5489);
    let mut expected = e.ext::<nvse::Nvse>().mt.clone();
    call(&mut e, AR_SHUFFLE, &[int(input as i32)]);
    assert_eq!(
        e.ext::<nvse::Nvse>().mt.genrand_int32(),
        expected.genrand_int32()
    );
}

/// ar_Shuffle: a one-element array answers that element; an empty array, a map, a string map and no
/// such array assign nothing (the result stays as it was).
#[test]
fn shuffle_leaves_other_containers_alone() {
    let mut e = engine_with_getter();
    let one = array_of(&mut e, &[Value::Number(5.0)]);
    let (_, r) = call(&mut e, AR_SHUFFLE, &[int(one as i32)]);
    assert_eq!(data_of(&e, r), [Data::Number(5.0)]);
    let empty = array_of(&mut e, &[]);
    let map = vars::create_array(&mut e, vars::KEY_NUMBER, false, 0);
    vars::set_element(&mut e, map, &Key::Number(4.0), Value::Number(1.0));
    let strings = vars::create_array(&mut e, vars::KEY_STRING, false, 0);
    vars::set_element(
        &mut e,
        strings,
        &Key::Str(b"k".to_vec()),
        Value::Number(1.0),
    );
    for id in [empty, map, strings, 0x7777] {
        assert_eq!(call(&mut e, AR_SHUFFLE, &[int(id as i32)]), (1, 0.0));
    }
}

/// GetAllGameRadios: the list at 0x11C8264, each non-null item, as forms; an empty list answers
/// an empty array.
#[test]
fn all_game_radios_lists_the_non_null_items() {
    let mut e = engine_with_getter();
    if !e.mem.is_mapped(GAME_RADIOS) {
        e.map(GAME_RADIOS & !0xfff, 0x1000);
    }
    let (_, empty) = call(&mut e, GET_ALL_GAME_RADIOS, &[]);
    assert!(empty != 0.0 && data_of(&e, empty).is_empty());
    let first = named(&mut e, 0x21, b"RadioA").1;
    let second = named(&mut e, 0x22, b"RadioB").1;
    let head = tlist(&mut e, &[first, 0, second]);
    e.mem.set_u32(GAME_RADIOS, e.mem.u32(head));
    e.mem.set_u32(GAME_RADIOS + 4, e.mem.u32(head + 4));
    let (_, r) = call(&mut e, GET_ALL_GAME_RADIOS, &[]);
    assert_eq!(data_of(&e, r), [Data::Form(0x21), Data::Form(0x22)]);
}

/// GetAvailableRadios: of the radios 004FF1A0 collects for the calling reference, those not hidden
/// (0079BE30) and in the discovered list (0079C080) are answered, in the collected order.
#[test]
fn available_radios_are_collected_not_hidden_and_discovered() {
    let mut e = engine_with_getter();
    let radios: Vec<u32> = (0x31..0x36)
        .map(|id| named(&mut e, id, b"Radio").1)
        .collect();
    let collected = radios.clone();
    e.register_double(COLLECT_RADIOS, move |e, a| {
        assert_eq!(a[2], 0);
        assert_eq!((e.mem.u32(a[1]), e.mem.u32(a[1] + 4)), (0, 0));
        let head = tlist(
            e,
            &[collected[0], 0, collected[1], collected[2], collected[3]],
        );
        e.mem.set_u32(a[1], e.mem.u32(head));
        e.mem.set_u32(a[1] + 4, e.mem.u32(head + 4));
        Ret::default()
    });
    let hidden = radios[2];
    e.register_double(RADIO_HIDDEN, move |_, a| {
        u32::from(a[0] == hidden).into_ret()
    });
    let discovered = tlist(&mut e, &[radios[0], radios[2], radios[3], radios[4]]);
    e.register_double(DISCOVERED_RADIOS, move |_, _| discovered.into_ret());
    let (_, r) = call(&mut e, GET_AVAILABLE_RADIOS, &[]);
    assert_eq!(data_of(&e, r), [Data::Form(0x31), Data::Form(0x34)]);
}
