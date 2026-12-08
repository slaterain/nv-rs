//! `ReadFromJSONFile` of `SHOWOFF-NVSE/functions/SO_fn_Files.cpp` (ShowOff NVSE 1.84 at 3df48c8):
//! a JSON file read, a value of it picked by a JSON pointer, and that value as the command's
//! result: an object a string map, an array an array, a number, a string, a boolean (1 or 0), a
//! `null` an invalid array (0), a string that starts with `@` the form its text names after the
//! `@` ([`string_to_ref`]: `Mod.esm:1A2B`, or a saved form id in hexadecimal).
//!
//! The file is the path given (`/` made `\`) in the game's folder, read through the core's seam
//! `engine_core::mod_files`. With the cache flag the parsed file is kept under that path (without
//! case) and every later call on the path, with the flag or not, uses it
//! (`ClearFileCacheShowOff`'s mode 1 forgets it, [`forget`]).
//!
//! Parser 0 is taocpp/json's: RFC 8259 JSON, which `serde_json` parses the same (no comments, no
//! trailing commas, no byte order mark); where it differs: numbers too big for a `u64` are doubles
//! in both, a nesting deeper than 128 is refused here. Parsers 1 (JAXN) and 2 (taocpp/config) read
//! plain JSON the same; their extensions (comments, bare keys, hexadecimal numbers, ...) are not
//! built: a file that fails to parse in those modes is 1.84's parse failure ("Failed to parse
//! file", the result 0) with a line in the log that says so. A string value is turned from UTF-8
//! to code page 1252 (a character it lacks is `?`; Windows' best fit, `-` for U+2212, is not
//! applied: the core's table, `mod_files::text`, has none). A JSON pointer's escapes are checked
//! as taocpp does (`~` only before `0` or `1`).

use super::fn_files_ini::{bool_at, cstr, extract, number_at, text_at, with_eval, Want};
use engine_core::mod_files;
use engine_core::prelude::*;
use jip::commands::arrays::{create_array, create_string_map, set_element, Element};
use jip::commands::ref_id;
use jip::containers::str_hash_ci;
use jip::cosave::lookup_form;
use nvse::expr::expect_return_type;
use nvse::table::Returns;
use nvse::vars::Key;
use nvse::{handled, CommandArgs};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (READ_FROM_JSON_FILE, Some(read_from_json_file), None),
];

pub(crate) const READ_FROM_JSON_FILE: u32 = 0x3d1a;

use super::Handlers;

/// The JSON files kept, in this run: under their path as the command gave it (`/` made `\`, ASCII
/// case folded: `UnorderedMap<const char*, ..>` finds a name by its case-blind hash).
#[derive(Default)]
pub struct JsonCache {
    files: HashMap<Vec<u8>, Arc<Value>>,
    /// `s_strRefs`: [`string_to_ref`]'s answers for the run, by the text's `StrHashCI` alone.
    refs: HashMap<u32, u32>,
}

/// `kParser_JSON`, `kParser_JAXN`, `kParser_TaoConfig`; a number from 3 up is invalid.
const PARSER_JSON: i32 = 0;
const PARSER_CONFIG: i32 = 2;
const PARSERS: i32 = 3;

fn cache_key(path: &[u8]) -> Vec<u8> {
    path.iter()
        .map(|&b| if b == b'/' { b'\\' } else { b.to_ascii_lowercase() })
        .collect()
}

/// Forgets the kept JSON file of the path: whether there was one (`false` for no path).
pub(super) fn forget(e: &mut Engine, path: &[u8]) -> bool {
    let path = cstr(path);
    !path.is_empty()
        && e.ext::<JsonCache>()
            .files
            .remove(&cache_key(path))
            .is_some()
}

/// The file's JSON, or what the failure to parse it says.
fn parse(bytes: &[u8], parser: i32) -> Result<Value, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|err| err.to_string())?;
    if parser == PARSER_CONFIG && !value.is_object() {
        return Err("the config parser reads an object at the root".to_string());
    }
    Ok(value)
}

/// Whether the text is a JSON pointer as taocpp's `pointer` takes it (RFC 6901): empty, or
/// starting with `/`, every `~` followed by `0` or `1`.
fn is_pointer(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.is_empty()
        || (bytes[0] == b'/'
            && bytes
                .iter()
                .enumerate()
                .all(|(i, &b)| b != b'~' || matches!(bytes.get(i + 1), Some(b'0' | b'1'))))
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/internal/utility.cpp: HexToUInt.
/// The hexadecimal number in the first eight bytes of the text, read from the last of them back,
/// up to the first byte that is not a digit; 0 for none.
fn hex_to_uint(text: &[u8]) -> u32 {
    let text = &cstr(text)[..cstr(text).len().min(8)];
    let (mut result, mut mult) = (0u32, 1u32);
    for &b in text.iter().rev() {
        let c = (0x20 | b) as i8;
        let digit = match c {
            ..=0x2f => break,
            0x30..=0x39 => c - b'0' as i8,
            0x3a..=0x60 => break,
            0x61..=0x66 => c - b'W' as i8,
            _ => break,
        };
        result = result.wrapping_add((digit as u32).wrapping_mul(mult));
        mult <<= 4;
    }
    result
}

/// `g_dataHandler`'s list of files (`modList.modInfoList`, +0x210), a file's name (+0x20) and
/// index (`modIndex`, +0x40C).
const DATA_HANDLER: u32 = 0x011c_3f2c;
const MOD_INFO_LIST: u32 = 0x210;
const MOD_NAME: u32 = 0x20;
const MOD_INDEX: u32 = 0x40c;

// Translated from xNVSE 6.4.9 (xNVSE/NVSE at 0ccd23a), GameData.cpp: DataHandler::GetModIndex
// (as ShowOff's copy of it, nvse/GameData.cpp, has it).
/// The index of the first file whose whole name is the text (ASCII case aside); 0xFF for none.
fn mod_index(e: &Engine, name: &[u8]) -> u8 {
    let handler = e.mem.u32(DATA_HANDLER);
    if handler == 0 {
        return 0xff;
    }
    let mut node = handler + MOD_INFO_LIST;
    while node != 0 {
        let info = e.mem.u32(node);
        if info != 0
            && nvse::table::guest_text(e, info + MOD_NAME).eq_ignore_ascii_case(name)
        {
            return e.mem.u8(info + MOD_INDEX);
        }
        node = e.mem.u32(node + 4);
    }
    0xff
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/internal/utility.cpp: StringToRef.
/// A form id from a text, kept for the run by the text's hash: `mod:hex` (the file by name, its
/// index in the top byte; an unknown file 0; nothing before the colon is file 0xFF), else the
/// text as a saved form id in hexadecimal, resolved to today's load order by xNVSE's list of the
/// save's files (0 when the file is not in it or is no longer loaded).
fn string_to_ref(e: &mut Engine, text: &[u8]) -> u32 {
    let text = cstr(text);
    let hash = str_hash_ci(text);
    if let Some(&id) = e.ext::<JsonCache>().refs.get(&hash) {
        return id;
    }
    e.ext::<JsonCache>().refs.insert(hash, 0);
    let id = match text.iter().position(|&b| b == b':') {
        Some(colon) => {
            let index = if colon == 0 {
                0xff
            } else {
                match mod_index(e, &text[..colon]) {
                    0xff => return 0,
                    index => u32::from(index),
                }
            };
            (index << 24) | hex_to_uint(&text[colon + 1..])
        }
        None => nvse::saveload::resolve_ref_id(e, hex_to_uint(text)).unwrap_or(0),
    };
    e.ext::<JsonCache>().refs.insert(hash, id);
    id
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Files.cpp:
// JsonToNVSE::BasicJsonValueToArrayElem, SubElementsToNVSEArray.
/// A JSON value as the element an array holds; an array or object made (an array's elements
/// first, an object before its members) owned by the script's mod.
fn element(e: &mut Engine, script: u32, value: &Value) -> Element {
    match value {
        Value::Array(items) => {
            let elements: Vec<Element> = items.iter().map(|v| element(e, script, v)).collect();
            Element::Array(create_array(e, script, &elements))
        }
        Value::Object(members) => {
            let id = create_string_map(e, script, &[], &[]);
            for (key, member) in members {
                let element = element(e, script, member);
                set_element(e, id, &Key::Str(cstr(key.as_bytes()).to_vec()), &element);
            }
            Element::Array(id)
        }
        Value::String(text) => match text.strip_prefix('@') {
            Some(form) => {
                let id = string_to_ref(e, form.as_bytes());
                Element::Form(lookup_form(e, id))
            }
            None => Element::Str(cstr(&ansi(text)).to_vec()),
        },
        Value::Null => Element::Array(0),
        Value::Number(n) => Element::Number(n.as_f64().unwrap_or(0.0)),
        Value::Bool(b) => Element::Number(f64::from(u8::from(*b))),
    }
}

/// A JSON string in the game's code page, 1252 (`Utf8ToAnsi`: `WideCharToMultiByte`'s default for
/// a character it lacks is `?`); the names of an object's members are kept as they are.
fn ansi(text: &str) -> Vec<u8> {
    text.chars().map(mod_files::text::cp1252_byte).collect()
}

/// `AssignCommandResult` of an element: a number, a text as a string, a form's id, an array's id.
fn assign(e: &mut Engine, a: &CommandArgs, element: &Element) {
    match element {
        Element::Number(n) => a.set_result(e, *n),
        Element::Str(text) => {
            nvse::commands::string::assign_to_string_var(e, a, text);
            expect_return_type(e, Returns::String);
        }
        Element::Form(form) => {
            let id = if *form == 0 { 0 } else { ref_id(e, *form) };
            a.set_form_result(e, id);
            expect_return_type(e, Returns::Form);
        }
        Element::Array(id) => {
            a.set_result(e, f64::from(*id));
            expect_return_type(e, Returns::Array);
        }
    }
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Files.cpp:
// JsonToNVSE::ReadJSONWithParser.
/// The file's value: the one kept for the path, else the file read and parsed (and kept with the
/// cache flag). A failure is the evaluator's error and a line in the log, `None`.
fn load(
    e: &mut Engine,
    ev: &mut nvse::expr::Eval,
    path: &[u8],
    parser: i32,
    cache: bool,
) -> Option<Arc<Value>> {
    let key = cache_key(path);
    if let Some(kept) = e.ext::<JsonCache>().files.get(&key) {
        return Some(Arc::clone(kept));
    }
    let name: Vec<u8> = path
        .iter()
        .map(|&b| if b == b'/' { b'\\' } else { b })
        .collect();
    let shown = String::from_utf8_lossy(&name).into_owned();
    let Some(bytes) = mod_files::read(e, &name) else {
        ev.error_text(format!("File not found ({shown})"));
        nvse::log::message(
            e,
            format!("ReadArrayFromJSONFile >> FILE NOT FOUND ({shown})").as_bytes(),
        );
        return None;
    };
    match parse(&bytes, parser) {
        Ok(value) => {
            let value = Arc::new(value);
            if cache {
                e.ext::<JsonCache>()
                    .files
                    .insert(key, Arc::clone(&value));
            }
            Some(value)
        }
        Err(why) => {
            ev.error_text(format!("Failed to parse file ({why})"));
            let line = match parser {
                PARSER_JSON => format!("ReadArrayFromJSONFile >> PARSE ERROR ({why})"),
                1 => format!("ReadArrayFromJSONFile >> PARSE ERROR ({why}); the JAXN parser's extensions are not built yet"),
                _ => format!("ReadArrayFromJSONFile >> PARSE ERROR ({why}); the config parser's extensions are not built yet"),
            };
            nvse::log::message(e, line.as_bytes());
            None
        }
    }
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Files.cpp:
// Cmd_ReadFromJSONFile_Execute, JsonToNVSE::TryReadFromJSONFile, GetJSONValueAtJSONPointer.
/// `ReadFromJSONFile "path" ["/json/pointer"] [parser] [cache]`: the value of the JSON file at
/// the JSON pointer (`""` the whole file) as an array element, an object a string map and an
/// array an array (0 when it cannot be read, parsed or found: the evaluator's error says which).
fn read_from_json_file(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    with_eval(e, &a, |e, ev, toks| {
        expect_return_type(e, Returns::Default);
        let wants = [Want::Text, Want::Text, Want::Number, Want::Bool];
        let Some(args) = extract(e, ev, toks, &wants, 1) else {
            return;
        };
        let path = text_at(&args, 0);
        if path.is_empty() {
            return;
        }
        let pointer = text_at(&args, 1);
        let parser = number_at(&args, 2).map_or(PARSER_JSON, |n| n as i32);
        if !(0..PARSERS).contains(&parser) {
            return;
        }
        let cache = bool_at(&args, 3);
        let Some(file) = load(e, ev, &path, parser, cache) else {
            return;
        };
        let found = std::str::from_utf8(&pointer)
            .ok()
            .filter(|p| is_pointer(p))
            .and_then(|p| file.pointer(p));
        let Some(found) = found else {
            let shown = String::from_utf8_lossy(&pointer).into_owned();
            ev.error_text(format!("Invalid JSON pointer arg ({shown})."));
            nvse::log::message(
                e,
                format!("ReadFromJSONFile >> JSON POINTER ERROR ({shown})").as_bytes(),
            );
            return;
        };
        let result = element(e, a.script, found);
        assign(e, &a, &result);
    });
    handled(true)
}

#[cfg(test)]
#[path = "fn_files_json_tests.rs"]
mod tests;
