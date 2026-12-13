//! Tests of `fn_files_json`'s command, called through its record on JSON kept in the cache (the
//! platform's files are not there in these tests: a file not kept is not found).

use super::*;
use crate::commands::fn_files_ini::CLEAR_FILE_CACHE;
use crate::test_support::*;
use nvse::vars::{self, Data};
use serde_json::json;

fn text(t: &str) -> Vec<u8> {
    let mut b = vec![b'S'];
    b.extend_from_slice(&(t.len() as u16).to_le_bytes());
    b.extend_from_slice(t.as_bytes());
    b
}

fn number(v: f64) -> Vec<u8> {
    let mut b = vec![b'Z'];
    b.extend_from_slice(&v.to_le_bytes());
    b
}

/// An expression command's call: the count and each one-token expression; the result.
fn run(e: &mut Engine, opcode: u32, tokens: &[Vec<u8>]) -> f64 {
    let mut bytes = vec![tokens.len() as u8];
    for t in tokens {
        bytes.extend_from_slice(&(t.len() as u16 + 2).to_le_bytes());
        bytes.extend_from_slice(t);
    }
    e.mem.set_u16(DATA, opcode as u16);
    e.mem.set_u16(DATA + 2, bytes.len() as u16);
    e.mem.write(DATA + 4, &bytes);
    e.mem.set_u32(OFFSET, 4);
    e.mem.set_f64(RESULT, 0.0);
    let record = nvse::table::record_of(e, opcode);
    let (params, execute) = (e.mem.u32(record + 0x14), e.mem.u32(record + 0x18));
    e.call(execute, &[params, DATA, 0, 0, SCRIPT, LIST, RESULT, OFFSET]);
    e.mem.f64(RESULT)
}

fn engine_with(files: &[(&str, Value)]) -> Engine {
    let mut e = engine(true);
    e.register(0x00fd_f088, |_, _| 0xffff_ffffu32.into_ret());
    for (name, value) in files {
        e.ext::<JsonCache>()
            .files
            .insert(name.as_bytes().to_vec(), Arc::new(value.clone()));
    }
    e
}

fn read(e: &mut Engine, args: &[Vec<u8>]) -> f64 {
    run(e, READ_FROM_JSON_FILE, args)
}

fn at(e: &mut Engine, array: f64, key: Key) -> Data {
    vars::get_element(e, array as u32, &key).unwrap().data
}

fn key(name: &str) -> Key {
    Key::Str(name.as_bytes().to_vec())
}

#[test]
fn opcode_is_the_slot_of_its_name() {
    assert_eq!(
        crate::table::slot(READ_FROM_JSON_FILE).unwrap().name,
        "ReadFromJSONFile"
    );
}

/// An object is a string map, an array an array, a number its double, a string its text, a
/// boolean 1 or 0, a null an invalid array (id 0), nested to any depth; a whole file that is a
/// number, a string or a null is itself the result, not in an array.
#[test]
fn values_become_array_elements() {
    let doc = json!({
        "name": "Doc",
        "n": 2.5,
        "yes": true,
        "no": false,
        "none": null,
        "list": [1, "two", [3], {"k": 4}],
    });
    let mut e = engine_with(&[("data\\a.json", doc)]);
    let root = read(&mut e, &[text("Data/a.json")]);
    assert_eq!(at(&mut e, root, key("name")), Data::Str(b"Doc".to_vec()));
    assert_eq!(at(&mut e, root, key("N")), Data::Number(2.5));
    assert_eq!(at(&mut e, root, key("yes")), Data::Number(1.0));
    assert_eq!(at(&mut e, root, key("no")), Data::Number(0.0));
    assert_eq!(at(&mut e, root, key("none")), Data::Array(0));
    let Data::Array(list) = at(&mut e, root, key("list")) else {
        panic!("an array")
    };
    assert_eq!(at(&mut e, list.into(), Key::Number(0.0)), Data::Number(1.0));
    assert_eq!(
        at(&mut e, list.into(), Key::Number(1.0)),
        Data::Str(b"two".to_vec())
    );
    let Data::Array(inner) = at(&mut e, list.into(), Key::Number(2.0)) else {
        panic!("an array")
    };
    assert_eq!(at(&mut e, inner.into(), Key::Number(0.0)), Data::Number(3.0));
    let Data::Array(map) = at(&mut e, list.into(), Key::Number(3.0)) else {
        panic!("a string map")
    };
    assert_eq!(at(&mut e, map.into(), key("k")), Data::Number(4.0));
}

/// The pointer picks the value (RFC 6901: `/a/0`, `~1` for `/`, `~0` for `~`); a pointer that is
/// not one or finds nothing gives 0; no pointer is the whole file.
#[test]
fn the_json_pointer_picks_a_value() {
    let doc = json!({"a": [10, 20], "b/c": {"~": "tilde"}, "s": "text"});
    let mut e = engine_with(&[("a.json", doc)]);
    assert_eq!(read(&mut e, &[text("a.json"), text("/a/1")]), 20.0);
    assert_eq!(read(&mut e, &[text("a.json"), text("/b~1c/~")]), 0.0);
    let id = read(&mut e, &[text("a.json"), text("/b~1c/~0")]);
    assert_eq!(vars::string(&e, id as u32).unwrap(), b"tilde");
    let id = read(&mut e, &[text("a.json"), text("/s")]);
    assert_eq!(vars::string(&e, id as u32).unwrap(), b"text");
    assert_ne!(read(&mut e, &[text("a.json"), text("")]), 0.0);
    assert_eq!(read(&mut e, &[text("a.json"), text("/a/2")]), 0.0);
    assert_eq!(read(&mut e, &[text("a.json"), text("/zzz")]), 0.0);
    assert_eq!(read(&mut e, &[text("a.json"), text("a")]), 0.0);
    assert_eq!(read(&mut e, &[text("a.json"), text("/a/x")]), 0.0);
}

/// A path is found without case and with `/` or `\`; a parser number outside 0 to 2, a path
/// that is empty and a call with too many arguments give 0 even for a file kept.
#[test]
fn the_path_and_the_parser_are_checked() {
    let mut e = engine_with(&[("dir\\a.json", json!(7))]);
    assert_eq!(read(&mut e, &[text("DIR\\A.json")]), 7.0);
    assert_eq!(read(&mut e, &[text("dir/a.json"), text(""), number(0.0)]), 7.0);
    assert_eq!(read(&mut e, &[text("dir/a.json"), text(""), number(3.0)]), 0.0);
    assert_eq!(read(&mut e, &[text("dir/a.json"), text(""), number(-1.0)]), 0.0);
    assert_eq!(read(&mut e, &[text("")]), 0.0);
    let args = [text("dir/a.json"), text(""), number(0.0), number(1.0), number(1.0)];
    assert_eq!(read(&mut e, &args), 0.0);
    assert_eq!(read(&mut e, &[]), 0.0);
}

/// A file that is not kept and cannot be read is 0 and is not kept.
#[test]
fn a_file_not_there_is_zero() {
    let mut e = engine_with(&[]);
    assert_eq!(read(&mut e, &[text("nope.json"), text(""), number(0.0), number(1.0)]), 0.0);
    assert!(e.ext::<JsonCache>().files.is_empty());
}

/// ClearFileCacheShowOff mode 1 forgets the kept file by its path (without case, `/` as `\`): 1
/// once, then 0 and the file is read again (here: not found); mode 0 does not touch it.
#[test]
fn clearing_mode_one_forgets_the_json_file() {
    let mut e = engine_with(&[("dir\\a.json", json!(7))]);
    assert_eq!(run(&mut e, CLEAR_FILE_CACHE, &[text("dir/a.json"), number(0.0)]), 0.0);
    assert_eq!(read(&mut e, &[text("dir/a.json")]), 7.0);
    assert_eq!(run(&mut e, CLEAR_FILE_CACHE, &[text(""), number(1.0)]), 0.0);
    assert_eq!(run(&mut e, CLEAR_FILE_CACHE, &[text("DIR/A.json"), number(1.0)]), 1.0);
    assert_eq!(run(&mut e, CLEAR_FILE_CACHE, &[text("DIR/A.json"), number(1.0)]), 0.0);
    assert_eq!(read(&mut e, &[text("dir/a.json")]), 0.0);
}

/// Strict JSON as taocpp/json reads it: no comments, no trailing comma, no byte order mark,
/// nothing after the value (every parser mode reads it so, the extensions of modes 1 and 2 being
/// not built).
#[test]
fn the_parser_reads_strict_json() {
    assert_eq!(parse(b" {\"a\": [1, 2e2]} \n", 0).unwrap(), json!({"a": [1, 200.0]}));
    assert_eq!(parse(br#"{"n":7}"#, 1).unwrap().pointer("/n"), Some(&json!(7)));
    assert!(parse(b"{\"a\": 1,}", 0).is_err());
    assert!(parse(b"{\"a\": 1} // c", 0).is_err());
    assert!(parse(b"\xef\xbb\xbf{}", 0).is_err());
    assert!(parse(b"{} {}", 0).is_err());
    assert!(parse(b"", 0).is_err());
    assert!(parse(b"\"\xff\"", 0).is_err());
    assert!(parse(b"[1,2]", 1).is_ok());
    assert!(parse(b"[1,2]", 2).is_err());
    assert!(parse(br#"{"a":[1]}"#, 2).is_ok());
}

/// A pointer's `~` is an escape only before 0 or 1: `/b~1c/~` is malformed and finds nothing
/// where an unchecked lookup would find the member `~`.
#[test]
fn a_pointer_escape_is_checked() {
    assert!(is_pointer("") && is_pointer("/a~0b/~1") && is_pointer("//"));
    assert!(!is_pointer("a") && !is_pointer("/~") && !is_pointer("/a~") && !is_pointer("/~2"));
    let mut e = engine_with(&[("a.json", json!({"b/c": {"~": "tilde"}}))]);
    assert_eq!(read(&mut e, &[text("a.json"), text("/b~1c/~")]), 0.0);
    let id = read(&mut e, &[text("a.json"), text("/b~1c/~0")]);
    assert_eq!(vars::string(&e, id as u32).unwrap(), b"tilde");
}

/// The cache flag is converted as a boolean, not as a number: a string flag on a file that is not
/// kept still reads the file (it is not there here, and that is logged through the file call).
#[test]
fn the_cache_flag_is_a_boolean() {
    thread_local!(static LOGGED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) });
    let mut e = engine_with(&[]);
    e.register(0x00fd_f088, |_, _| {
        LOGGED.with(|n| n.set(n.get() + 1));
        0xffff_ffffu32.into_ret()
    });
    let args = [text("no.json"), text(""), number(0.0), text("yes")];
    assert_eq!(read(&mut e, &args), 0.0);
    assert!(LOGGED.with(std::cell::Cell::get) > 0, "the file was looked for");
    let before = LOGGED.with(std::cell::Cell::get);
    let args = [text("no.json"), text(""), number(0.0), number(1.0), number(1.0)];
    read(&mut e, &args);
    assert_eq!(LOGGED.with(std::cell::Cell::get), before, "five arguments are refused");
}

/// `HexToUInt` reads the first eight bytes from the last back to the first non-digit; `StringToRef`
/// takes `:hex` as file 0xFF, a saved form id as hexadecimal (a file no longer loaded 0), and
/// keeps its answer.
#[test]
fn form_strings_are_hexadecimal_ids() {
    assert_eq!(hex_to_uint(b"1A2b"), 0x1a2b);
    assert_eq!(hex_to_uint(b"zz1F"), 0x1f);
    assert_eq!(hex_to_uint(b"123456789"), 0x1234_5678);
    assert_eq!(hex_to_uint(b""), 0);
    assert_eq!(hex_to_uint(b"g"), 0);
    let mut e = engine(true);
    assert_eq!(string_to_ref(&mut e, b":1F"), 0xff00_001f);
    assert_eq!(string_to_ref(&mut e, b":1F"), 0xff00_001f);
    assert_eq!(string_to_ref(&mut e, b"ff000010"), 0xff00_0010);
}

/// A string value is in code page 1252: `é` and the euro sign are their bytes, a character the
/// page lacks is `?`; a member's name is left as it is.
#[test]
fn strings_are_in_the_ansi_code_page() {
    let mut e = engine_with(&[("a.json", json!({"k\u{e9}": "caf\u{e9} \u{20ac} \u{4e2d}"}))]);
    let root = read(&mut e, &[text("a.json")]);
    let want = Data::Str(b"caf\xe9 \x80 ?".to_vec());
    assert_eq!(at(&mut e, root, Key::Str("k\u{e9}".as_bytes().to_vec())), want);
}

/// A saved id with no NVSE list of the save's files is 0, as xNVSE's `ResolveRefID` answers; with
/// one it is mapped to the file loaded now. A file is found by its whole name (two names of one
/// hash are two files): `nzxmvfux.esp` and `udolwopy.esp` hash alike.
#[test]
fn form_strings_resolve_as_xnvse_does() {
    let mut e = engine(true);
    assert_eq!(string_to_ref(&mut e, b"00000014"), 0);
    e.ext::<nvse::Nvse>().saveload.preload_mods = vec![0, 5];
    assert_eq!(string_to_ref(&mut e, b"01000015"), 0x0500_0015);
    assert_eq!(string_to_ref(&mut e, b"ff000016"), 0xff00_0016);
    assert_eq!(string_to_ref(&mut e, b"07000017"), 0);

    let handler = e.mem.alloc(0x800);
    if !e.mem.is_mapped(DATA_HANDLER) {
        e.map(DATA_HANDLER & !0xfff, 0x1000);
    }
    e.mem.set_u32(DATA_HANDLER, handler);
    assert_eq!(str_hash_ci(b"nzxmvfux.esp"), str_hash_ci(b"udolwopy.esp"));
    let mut infos = Vec::new();
    for (name, index) in [(&b"nzxmvfux.esp"[..], 1u8), (&b"udolwopy.esp"[..], 2)] {
        let info = e.mem.alloc(0x420);
        e.mem.write(info + MOD_NAME, name);
        e.mem.set_u8(info + MOD_INDEX, index);
        infos.push(info);
    }
    let second = e.mem.alloc(8);
    e.mem.set_u32(second, infos[1]);
    e.mem.set_u32(handler + MOD_INFO_LIST, infos[0]);
    e.mem.set_u32(handler + MOD_INFO_LIST + 4, second);
    assert_eq!(string_to_ref(&mut e, b"UDOLWOPY.esp:10"), 0x0200_0010);
}
