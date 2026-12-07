//! Tests of the aux string map commands, called through their records in the world of
//! [`crate::test_support::world`]: where a map goes (mod, saved or temporary), names and keys
//! without case, the values a string map array gives, and the changed flag.

use super::*;
use crate::test_support::world::{self, GONE_ID, MOD, REF_ID};
use crate::test_support::{call, num, s};
use nvse::vars::{Key, Value as VarValue, KEY_NUMBER, KEY_STRING};

fn val(e: &mut Engine, temp: bool, m: u32, name: &[u8], key: &[u8]) -> Option<Value> {
    e.ext::<ShowOff>()
        .string_maps
        .map(temp)
        .get(&m)?
        .get(&Name(name.to_vec()))?
        .get(&Name(key.to_vec()))
        .cloned()
}

fn changed(e: &mut Engine) -> u8 {
    std::mem::take(&mut e.ext::<ShowOff>().saved.changed)
}

fn set_flt(e: &mut Engine, name: &[u8], key: &[u8], v: f64) -> f64 {
    call(e, SET_FLOAT, &[s(name), s(key), num(v)]).1
}

fn get_flt(e: &mut Engine, name: &[u8], key: &[u8]) -> f64 {
    call(e, GET_FLOAT, &[s(name), s(key)]).1
}

fn get_str(e: &mut Engine, name: &[u8], key: &[u8]) -> Vec<u8> {
    let id = call(e, GET_STRING, &[s(name), s(key)]).1;
    nvse::vars::string(e, id as u32).expect("a string variable")
}

fn set_from(e: &mut Engine, name: &[u8], array: u32, append: Option<i32>) -> f64 {
    let mut args = vec![s(name), crate::test_support::int(array as i32)];
    args.extend(append.map(crate::test_support::int));
    call(e, SET_FROM_ARRAY, &args).1
}

fn text(t: &[u8]) -> Value {
    Value::Text {
        kind: 4,
        bytes: t.to_vec(),
    }
}

#[test]
fn opcodes_are_their_slots() {
    for (opcode, name) in [
        (GET_FLOAT, "AuxStringMapArrayGetFloat"),
        (GET_STRING, "AuxStringMapArrayGetString"),
        (SET_FROM_ARRAY, "AuxStringMapArraySetFromArray"),
        (SET_FLOAT, "AuxStringMapArraySetFloat"),
    ] {
        assert_eq!(crate::table::slot(opcode).unwrap().name, name);
    }
}

/// A number set is got back, by its name and key in any case; a saved map (by the script's mod,
/// or shared) marks the string maps changed, a temporary one does not; set leaves the result 0.
#[test]
fn a_number_set_is_got_back() {
    let mut e = world::engine();
    assert_eq!(set_flt(&mut e, b"Map", b"Key", 2.5), 0.0);
    assert_eq!(val(&mut e, false, MOD, b"map", b"key"), Some(Value::Number(2.5)));
    assert_eq!(changed(&mut e), cosave::changed::STRING_MAPS);
    assert_eq!(get_flt(&mut e, b"mAP", b"kEY"), 2.5);
    assert_eq!(get_flt(&mut e, b"Map", b"other"), 0.0);
    assert_eq!(get_flt(&mut e, b"*Map", b"Key"), 0.0, "the temporary maps are apart");
    set_flt(&mut e, b"*Map", b"Key", -1.0);
    assert_eq!(val(&mut e, true, MOD, b"*map", b"key"), Some(Value::Number(-1.0)));
    assert_eq!(changed(&mut e), 0);
    set_flt(&mut e, b"*_Shared", b"k", 3.0);
    assert_eq!(val(&mut e, true, 0xff, b"*_shared", b"k"), Some(Value::Number(3.0)));
    set_flt(&mut e, b"_Shared", b"k", 4.0);
    assert_eq!(val(&mut e, false, 0xff, b"_shared", b"k"), Some(Value::Number(4.0)));
    assert_eq!(changed(&mut e), cosave::changed::STRING_MAPS);
    // The first spelling is kept.
    let maps = &e.ext::<ShowOff>().string_maps.saved;
    let names: Vec<&[u8]> = maps.get(&MOD).unwrap().iter().map(|(k, _)| &k.0[..]).collect();
    assert_eq!(names, [&b"Map"[..]]);
}

/// An empty name or key makes nothing and finds nothing.
#[test]
fn an_empty_name_or_key_is_nothing() {
    let mut e = world::engine();
    set_flt(&mut e, b"", b"k", 1.0);
    set_flt(&mut e, b"m", b"", 1.0);
    assert!(e.ext::<ShowOff>().string_maps.saved.is_empty());
    assert_eq!(changed(&mut e), 0);
    assert_eq!(get_flt(&mut e, b"", b"k"), 0.0);
    assert_eq!(get_str(&mut e, b"", b"k"), b"");
}

/// A string map array's elements become the map's values: a number, a text (whole, not cut at
/// JIP's 0x1FFF), a form's id (0 for one gone), an array's id in the low word; the getters read a
/// number as a number and a text as a text, anything else as 0 or "".
#[test]
fn a_string_map_array_sets_the_values() {
    let mut e = world::engine();
    let long = vec![b'x'; 0x2100];
    let inner = nvse::vars::create_array(&mut e, KEY_NUMBER, true, 7);
    let map = nvse::vars::create_array(&mut e, KEY_STRING, false, 7);
    for (k, v) in [
        (&b"n"[..], VarValue::Number(1.5)),
        (&b"t"[..], VarValue::Str(b"text".to_vec())),
        (&b"long"[..], VarValue::Str(long.clone())),
        (&b"f"[..], VarValue::Form(REF_ID)),
        (&b"gone"[..], VarValue::Form(GONE_ID)),
        (&b"a"[..], VarValue::Array(inner)),
    ] {
        nvse::vars::set_element(&mut e, map, &Key::Str(k.to_vec()), v);
    }
    assert_eq!(set_from(&mut e, b"m", map, None), 0.0);
    assert_eq!(changed(&mut e), cosave::changed::STRING_MAPS);
    assert_eq!(val(&mut e, false, MOD, b"m", b"n"), Some(Value::Number(1.5)));
    assert_eq!(val(&mut e, false, MOD, b"m", b"t"), Some(text(b"text")));
    assert_eq!(val(&mut e, false, MOD, b"m", b"long"), Some(text(&long)));
    assert_eq!(val(&mut e, false, MOD, b"m", b"f"), Some(Value::Form(REF_ID)));
    assert_eq!(val(&mut e, false, MOD, b"m", b"gone"), Some(Value::Form(0)));
    assert_eq!(
        val(&mut e, false, MOD, b"m", b"a"),
        Some(Value::Number(f64::from_bits(u64::from(inner))))
    );
    assert_eq!(get_flt(&mut e, b"m", b"n"), 1.5);
    assert_eq!(get_flt(&mut e, b"m", b"t"), 0.0);
    assert_eq!(get_str(&mut e, b"m", b"t"), b"text");
    assert_eq!(get_str(&mut e, b"m", b"n"), b"");
    assert_eq!(get_str(&mut e, b"m", b"f"), b"");
    assert_eq!(get_str(&mut e, b"m", b"none"), b"");
}

/// Without appending the map is replaced (its mod goes when it was the last); appending keeps
/// it. An array that is not a string map clears and adds nothing, and marks a saved map changed;
/// no array clears and does not mark.
#[test]
fn set_from_array_replaces_or_appends() {
    let mut e = world::engine();
    let map = nvse::vars::create_array(&mut e, KEY_STRING, false, 7);
    nvse::vars::set_element(&mut e, map, &Key::Str(b"new".to_vec()), VarValue::Number(2.0));
    set_flt(&mut e, b"*m", b"old", 1.0);
    set_from(&mut e, b"*m", map, Some(1));
    assert_eq!(val(&mut e, true, MOD, b"*m", b"old"), Some(Value::Number(1.0)));
    assert_eq!(val(&mut e, true, MOD, b"*m", b"new"), Some(Value::Number(2.0)));
    set_flt(&mut e, b"*m", b"old", 1.0);
    set_from(&mut e, b"*m", map, Some(0));
    assert_eq!(val(&mut e, true, MOD, b"*m", b"old"), None);
    assert_eq!(val(&mut e, true, MOD, b"*m", b"new"), Some(Value::Number(2.0)));
    assert_eq!(changed(&mut e), 0, "temporary");
    let list = nvse::vars::create_array(&mut e, KEY_NUMBER, true, 7);
    nvse::vars::set_element(&mut e, list, &Key::Number(0.0), VarValue::Number(5.0));
    set_from(&mut e, b"*m", list, None);
    assert!(e.ext::<ShowOff>().string_maps.temp.is_empty(), "map and mod gone");
    set_flt(&mut e, b"m", b"old", 1.0);
    changed(&mut e);
    set_from(&mut e, b"m", list, None);
    assert!(e.ext::<ShowOff>().string_maps.saved.is_empty());
    assert_eq!(changed(&mut e), cosave::changed::STRING_MAPS);
    set_flt(&mut e, b"m", b"old", 1.0);
    set_flt(&mut e, b"m2", b"k", 1.0);
    changed(&mut e);
    set_from(&mut e, b"m", 0x7777, None);
    assert_eq!(val(&mut e, false, MOD, b"m", b"old"), None);
    assert_eq!(val(&mut e, false, MOD, b"m2", b"k"), Some(Value::Number(1.0)));
    assert_eq!(changed(&mut e), 0, "no array: not marked");
}
