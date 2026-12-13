//! The cached INI commands of `SHOWOFF-NVSE/functions/SO_fn_Files.cpp` (ShowOff NVSE 1.84 at
//! 3df48c8): `GetINIFloatOrDefault_Cached`, `GetINIStringOrDefault_Cached`,
//! `GetINIFloatOrCreate_Cached`, `GetINIStringOrCreate_Cached`, `SaveCachedIniFile` and
//! `ClearFileCacheShowOff`.
//!
//! An INI file a command names is read once and kept (its text, under its name without case,
//! [`IniCache`]); every later command on it reads and changes the kept text, and only
//! `SaveCachedIniFile` writes it back. The file is `Data\Config\` and the name given (`/` made
//! `\`, `.ini` added when the name has no `.`), or, with no name, the name of the script's
//! mod with its last three letters made `ini` (`GetINIPath`, copied from JIP LN NVSE 57.30
//! (5a30ac4), GPL-3.0, as ShowOff copied it). A file is read and written through the core's seam
//! `engine_core::mod_files`, as JIP LN's INI commands are.
//!
//! The INI text rules are the seam's ([`engine_core::mod_files::ini_value`]: names without case,
//! quotes taken off a value, a comment after a value part of it), not ShowOff's bundled copy of
//! SimpleIni, which is not translated here; where they differ from it:
//! - a key made is written `key=value` (SimpleIni's `key = value`), after the section's last key,
//!   its comment on lines before it;
//! - a value or comment with a line end is not made;
//! - a file saved is its kept text as it is (SimpleIni writes its parsed form back).
//!
//! `ClearFileCacheShowOff`'s second mode forgets a JSON file `ReadFromJSONFile` kept
//! ([`super::fn_files_json`]).

use super::Handlers;
use engine_core::mod_files;
use engine_core::prelude::*;
use nvse::expr::{with_evaluator, Eval, Tok, Ty};
use nvse::{handled, CommandArgs};
use std::collections::HashMap;

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (GET_INI_FLOAT_OR_CREATE, Some(get_ini_float_or_create), None),
    (GET_INI_STRING_OR_CREATE, Some(get_ini_string_or_create), None),
    (GET_INI_FLOAT_OR_DEFAULT, Some(get_ini_float_or_default), None),
    (GET_INI_STRING_OR_DEFAULT, Some(get_ini_string_or_default), None),
    (CLEAR_FILE_CACHE, Some(clear_file_cache), None),
    (SAVE_CACHED_INI_FILE, Some(save_cached_ini_file), None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const GET_INI_FLOAT_OR_CREATE: u32 = 0x3d27;
pub(crate) const GET_INI_STRING_OR_CREATE: u32 = 0x3d28;
pub(crate) const GET_INI_FLOAT_OR_DEFAULT: u32 = 0x3d29;
pub(crate) const GET_INI_STRING_OR_DEFAULT: u32 = 0x3d2a;
pub(crate) const CLEAR_FILE_CACHE: u32 = 0x3d2c;
pub(crate) const SAVE_CACHED_INI_FILE: u32 = 0x3d2d;

/// `GetINIPath`'s folder.
const CONFIG_FOLDER: &[u8] = b"data\\config\\";
/// `g_dataHandler` (`*011C3F2C`): its loaded files (`modList.loadedMods[255]`, +0x21C), a file's
/// name (`ModInfo::name`, +0x20); a script's list of files (`+0x10`, a file's index at +0x40C).
const DATA_HANDLER: u32 = 0x011c_3f2c;
const LOADED_MODS: u32 = 0x21c;
const MOD_NAME: u32 = 0x20;
const FORM_FILES: u32 = 0x10;
const FILE_INDEX: u32 = 0x40c;

/// The INI files read so far, in this run: the file's text under its name as the command gave it
/// (ASCII case folded: `Map<const char*, CSimpleIniA>` compares names without case), `Foo` and
/// `Foo.ini` two entries.
#[derive(Default)]
pub struct IniCache {
    files: HashMap<Vec<u8>, Vec<u8>>,
}

/// An argument as the command's parameter list takes it.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Want {
    Text,
    Number,
    Bool,
}

pub(super) enum Got {
    Text(Vec<u8>),
    Number(f64),
    Bool(bool),
}

/// The text up to its first 0, as a C string reads it.
pub(super) fn cstr(text: &[u8]) -> &[u8] {
    text.split(|&b| b == 0).next().unwrap_or_default()
}

/// `PluginExpressionEvaluator::ExtractArgs` over `wants` (`required` of them not optional): each
/// argument given, `None` when there are too many or too few or one cannot be that type.
pub(super) fn extract(
    e: &mut Engine,
    ev: &Eval,
    toks: Option<Vec<Tok>>,
    wants: &[Want],
    required: usize,
) -> Option<Vec<Got>> {
    let toks = toks.filter(|t| (required..=wants.len()).contains(&t.len()))?;
    let mut out = Vec::new();
    for (tok, want) in toks.iter().zip(wants) {
        out.push(match want {
            Want::Text if ev.can_convert(e, tok, Ty::String) => Got::Text(ev.get_string(e, tok)),
            Want::Number if ev.can_convert(e, tok, Ty::Number) => {
                Got::Number(ev.get_number(e, tok))
            }
            Want::Bool if ev.can_convert(e, tok, Ty::Boolean) => Got::Bool(ev.get_bool(e, tok)),
            _ => return None,
        });
    }
    Some(out)
}

/// The command's run in its evaluator (`PluginExpressionEvaluator eval(PASS_COMMAND_ARGS)`).
pub(super) fn with_eval(e: &mut Engine, a: &CommandArgs, f: impl FnOnce(&mut Engine, &mut Eval, Option<Vec<Tok>>)) {
    let mut ev = Eval::new(e, a);
    with_evaluator(e, |e| {
        let toks = ev.extract_args(e);
        f(e, &mut ev, toks);
    });
    nvse::expr::report(e, &ev);
}

pub(super) fn text_at(args: &[Got], i: usize) -> Vec<u8> {
    match args.get(i) {
        Some(Got::Text(t)) => cstr(t).to_vec(),
        _ => Vec::new(),
    }
}

pub(super) fn bool_at(args: &[Got], i: usize) -> bool {
    matches!(args.get(i), Some(Got::Bool(true)))
}

pub(super) fn number_at(args: &[Got], i: usize) -> Option<f64> {
    match args.get(i) {
        Some(Got::Number(n)) => Some(*n),
        _ => None,
    }
}

// Translated from JIP LN NVSE 57.30 (5a30ac4), nvse/GameForms.cpp: TESForm::GetOverridingModIdx.
/// The load-order index of the last file in the script's list of files, 0xFF for none.
fn overriding_mod(e: &Engine, script: u32) -> u32 {
    if script == 0 {
        return 0xff;
    }
    let mut node = script + FORM_FILES;
    loop {
        let next = e.mem.u32(node + 4);
        if next == 0 {
            break;
        }
        node = next;
    }
    let file = e.mem.u32(node);
    if file == 0 {
        0xff
    } else {
        u32::from(e.mem.u8(file + FILE_INDEX))
    }
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Files.cpp:
// IniToNVSE::GetModINIPath.
/// The name of the script's mod with its last three letters made `ini`; `None` for a script of
/// no file (index 0xFF), a slot with no file or a name of under three letters.
fn mod_ini_name(e: &Engine, script: u32) -> Option<Vec<u8>> {
    let index = overriding_mod(e, script);
    if index == 0xff {
        return None;
    }
    let info = e
        .mem
        .u32(e.mem.u32(DATA_HANDLER) + LOADED_MODS + 4 * index);
    if info == 0 {
        return None;
    }
    let mut name = nvse::table::guest_text(e, info + MOD_NAME);
    let start = name.len().checked_sub(3)?;
    name.truncate(start);
    name.extend_from_slice(b"ini");
    Some(name)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Files.cpp:
// IniToNVSE::GetINIPath, GetFullINIPath (copied there from JIP LN's GetINIPath).
/// The name a command's INI file goes by in the cache (the name given, or the script's mod's) and
/// the file's path: `data\config\`, the name with `/` made `\`, `.ini` after a name with no `.`.
fn ini_names(e: &Engine, script: u32, given: &[u8]) -> Option<(Vec<u8>, Vec<u8>)> {
    let name = if given.is_empty() {
        mod_ini_name(e, script)?
    } else {
        given.to_vec()
    };
    let mut path = name.clone();
    for b in &mut path {
        if *b == b'/' {
            *b = b'\\';
        }
    }
    if !path.contains(&b'.') {
        path.extend_from_slice(b".ini");
    }
    Some((name.to_ascii_lowercase(), [CONFIG_FOLDER, &path].concat()))
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/internal/utility.cpp:
// SplitStringBySingleDelimiter, as ExtractIniArgs calls it.
/// `section:key` split at its first `:`, `/` or `\`; `None` with none or with the key empty.
fn split_section_key(text: &[u8]) -> Option<(&[u8], &[u8])> {
    let at = text
        .iter()
        .position(|&b| matches!(b, b':' | b'/' | b'\\'))?;
    let key = &text[at + 1..];
    (!key.is_empty()).then_some((&text[..at], key))
}

/// A value as a number the way `strtod` reads it, taking what leads the text and leaving the rest
/// (`2.5 ; note` is 2.5, `abc` is 0): blanks, a sign, then `inf`, `nan`, a hexadecimal number
/// (`0x1A`, with a fraction and a `p` exponent) or a decimal one with an `e` exponent. `None` for
/// a text of 64 bytes or more, which the numeric read refuses (its 64-byte buffer).
fn parse_number(value: &[u8]) -> Option<f64> {
    if value.len() >= 64 {
        return None;
    }
    let blanks = value.iter().take_while(|b| b.is_ascii_whitespace()).count();
    let text = &value[blanks..];
    let (negative, body) = match text.first() {
        Some(b'-') => (true, &text[1..]),
        Some(b'+') => (false, &text[1..]),
        _ => (false, text),
    };
    let lower = body.to_ascii_lowercase();
    let magnitude = if lower.starts_with(b"inf") {
        f64::INFINITY
    } else if lower.starts_with(b"nan") {
        f64::NAN
    } else if lower.starts_with(b"0x")
        && (lower.get(2).is_some_and(|b| hex_value(*b).is_some())
            || (lower.get(2) == Some(&b'.') && lower.get(3).is_some_and(|b| hex_value(*b).is_some())))
    {
        hex_prefix(&lower[2..])
    } else {
        decimal_prefix(body)
    };
    Some(if negative { -magnitude } else { magnitude })
}

fn hex_value(b: u8) -> Option<u32> {
    char::from(b).to_digit(16)
}

/// The hexadecimal number leading the text: its whole part, a `.` and a fraction, a `p` and a
/// binary exponent.
fn hex_prefix(text: &[u8]) -> f64 {
    let mut i = 0;
    let mut value = 0.0;
    while let Some(d) = text.get(i).and_then(|b| hex_value(*b)) {
        value = value * 16.0 + f64::from(d);
        i += 1;
    }
    if text.get(i) == Some(&b'.') {
        let mut scale = 1.0;
        i += 1;
        while let Some(d) = text.get(i).and_then(|b| hex_value(*b)) {
            scale /= 16.0;
            value += f64::from(d) * scale;
            i += 1;
        }
    }
    if text.get(i) == Some(&b'p') {
        if let Some(exponent) = exponent_at(&text[i + 1..]) {
            value *= 2f64.powi(exponent);
        }
    }
    value
}

/// A signed exponent at the start of the text (after the `e` or `p`).
fn exponent_at(text: &[u8]) -> Option<i32> {
    let (negative, rest) = match text.first() {
        Some(b'-') => (true, &text[1..]),
        Some(b'+') => (false, &text[1..]),
        _ => (false, text),
    };
    let count = rest.iter().take_while(|b| b.is_ascii_digit()).count();
    let n: i32 = std::str::from_utf8(&rest[..count])
        .ok()?
        .parse()
        .unwrap_or(i32::MAX);
    (count > 0).then_some(if negative { -n } else { n })
}

/// The decimal number leading the text: a whole part, a `.` and a fraction (one figure at least),
/// then an `e` and an exponent when figures follow it; 0 when there is none.
fn decimal_prefix(text: &[u8]) -> f64 {
    let figures = |from: usize| text[from..].iter().take_while(|b| b.is_ascii_digit()).count();
    let whole = figures(0);
    let mut end = whole;
    if text.get(end) == Some(&b'.') {
        let fraction = figures(end + 1);
        if whole + fraction > 0 {
            end += 1 + fraction;
        }
    }
    if end == 0 {
        return 0.0;
    }
    if matches!(text.get(end), Some(b'e' | b'E')) {
        let sign = usize::from(matches!(text.get(end + 1), Some(b'+' | b'-')));
        let exponent = figures(end + 1 + sign);
        if exponent > 0 {
            end += 1 + sign + exponent;
        }
    }
    std::str::from_utf8(&text[..end])
        .ok()
        .and_then(|t| t.parse().ok())
        .unwrap_or(0.0)
}

/// `%f`, as a number is written to an INI file.
fn number_text(value: f64) -> Vec<u8> {
    format!("{value:.6}").into_bytes()
}

/// A comment as lines of the file: each of its lines after `;`, unless it starts with `;` or `#`.
fn comment_lines(comment: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    for line in comment.split(|&b| b == b'\n') {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        if !matches!(line.first(), Some(b';' | b'#')) {
            out.extend_from_slice(b"; ");
        }
        out.extend_from_slice(line);
        out.extend_from_slice(b"\r\n");
    }
    out
}

/// The INI text with `key=value` made in `section` (the section too, when it is not there), the
/// comment on the lines before it; `None` for a value or comment with a line end in it.
fn with_new_key(
    text: &[u8],
    section: &[u8],
    key: &[u8],
    value: &[u8],
    comment: &[u8],
) -> Option<Vec<u8>> {
    let is_line_end = |b: &u8| matches!(b, b'\r' | b'\n');
    if value.iter().any(is_line_end) || section.iter().any(is_line_end) || key.iter().any(is_line_end)
    {
        return None;
    }
    let written = mod_files::written_profile(text, section, key, value);
    if comment.is_empty() {
        return Some(written);
    }
    let at = key_line_start(&written, section, key)?;
    let mut out = Vec::with_capacity(written.len() + comment.len() + 4);
    out.extend_from_slice(&written[..at]);
    out.extend_from_slice(&comment_lines(comment));
    out.extend_from_slice(&written[at..]);
    Some(out)
}

/// The text's lines with their ends, as the profile writer splits them: at an LF, or at a CR
/// followed by any other byte (a CR LF is one end; a CR at the very end is none).
fn profile_lines(text: &[u8]) -> Vec<&[u8]> {
    let mut lines = Vec::new();
    let mut start = 0;
    for (i, &b) in text.iter().enumerate() {
        let ends = match b {
            b'\n' => true,
            b'\r' => text.get(i + 1).is_some_and(|&next| next != b'\n'),
            _ => false,
        };
        if ends {
            lines.push(&text[start..=i]);
            start = i + 1;
        }
    }
    if start < text.len() {
        lines.push(&text[start..]);
    }
    lines
}

/// Where the line of `key` in the first section named `section` starts in the INI text (names
/// without case; lines of `;` are not keys).
fn key_line_start(text: &[u8], section: &[u8], key: &[u8]) -> Option<usize> {
    let (section, key) = (mod_files::trim_spaces(section), mod_files::trim_spaces(key));
    let mut inside = false;
    let mut start = 0;
    for line in profile_lines(text) {
        let trimmed = mod_files::trim_spaces(line);
        if let Some(name) = trimmed.strip_prefix(b"[") {
            if inside {
                return None;
            }
            let name = name.split(|&b| b == b']').next().unwrap_or(name);
            inside = mod_files::trim_spaces(name).eq_ignore_ascii_case(section);
        } else if inside && trimmed.first() != Some(&b';') {
            if let Some(eq) = line.iter().position(|&b| b == b'=') {
                if mod_files::trim_spaces(&line[..eq]).eq_ignore_ascii_case(key) {
                    return Some(start);
                }
            }
        }
        start += line.len();
    }
    None
}

/// What a get command asks: the value `section:key` has in the file, else the default; with
/// `create`, the default made in the kept text when the key is not there.
struct Ask<'a> {
    section_and_key: &'a [u8],
    path: &'a [u8],
    default: Value,
    comment: &'a [u8],
    create: bool,
}

#[derive(Clone)]
enum Value {
    Number(f64),
    Text(Vec<u8>),
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Files.cpp:
// IniToNVSE::GetINIValue::Call_GetOrDefault, Call_GetOrCreate.
/// The value the command answers: the file's (read and kept when it was not), else the default.
/// A file that cannot be read is not kept (and made, with `create`, from nothing, kept when a key
/// was made in it).
fn lookup(e: &mut Engine, script: u32, ask: &Ask) -> Value {
    let Some((section, key)) = split_section_key(ask.section_and_key) else {
        return ask.default.clone();
    };
    let Some((name, path)) = ini_names(e, script, ask.path) else {
        return ask.default.clone();
    };
    let kept = e.ext::<IniCache>().files.get(&name).cloned();
    let read = if kept.is_some() {
        None
    } else {
        mod_files::read(e, &path)
    };
    let existed = kept.is_some() || read.is_some();
    let text = match kept.or(read) {
        Some(text) => text,
        None if ask.create => Vec::new(),
        None => return ask.default.clone(),
    };
    let mut answer = ask.default.clone();
    let mut changed = None;
    let found =
        mod_files::ini_value(&text, section, key).filter(|v| !v.is_empty() || !ask.create);
    match found {
        Some(found) => match &ask.default {
            Value::Number(_) => {
                if let Some(n) = parse_number(&found).filter(|_| !found.is_empty()) {
                    answer = Value::Number(n);
                }
            }
            Value::Text(_) => answer = Value::Text(found),
        },
        None if ask.create => {
            let value = match &ask.default {
                Value::Number(n) => number_text(*n),
                Value::Text(t) => t.clone(),
            };
            changed = with_new_key(&text, section, key, &value, ask.comment);
        }
        None => {}
    }
    if existed || changed.is_some() {
        e.ext::<IniCache>()
            .files
            .insert(name, changed.unwrap_or(text));
    }
    answer
}

/// The arguments of the four get commands: the name `section:key`, the INI's name, the default
/// and the comment, as far as the command's list takes them.
fn get(
    e: &mut Engine,
    w: &[u32],
    wants: &[Want],
    default_at: usize,
    comment_at: Option<usize>,
    create: bool,
) -> (CommandArgs, Option<Value>) {
    let a = CommandArgs::new(w);
    let mut answer = None;
    with_eval(e, &a, |e, ev, toks| {
        let Some(args) = extract(e, ev, toks, wants, 1) else {
            return;
        };
        let default = match wants[default_at] {
            Want::Text => Value::Text(text_at(&args, default_at)),
            _ => Value::Number(number_at(&args, default_at).unwrap_or(0.0)),
        };
        let section_and_key = text_at(&args, 0);
        let path = text_at(&args, 1);
        let comment = comment_at.map(|i| text_at(&args, i)).unwrap_or_default();
        answer = Some(lookup(
            e,
            a.script,
            &Ask {
                section_and_key: &section_and_key,
                path: &path,
                default,
                comment: &comment,
                create,
            },
        ));
    });
    (a, answer)
}

fn answer_number(e: &mut Engine, a: &CommandArgs, answer: Option<Value>) -> Ret {
    let value = match answer {
        Some(Value::Number(n)) => n,
        _ => 0.0,
    };
    a.set_result(e, value);
    handled(true)
}

fn answer_text(e: &mut Engine, a: &CommandArgs, answer: Option<Value>) -> Ret {
    let text = match answer {
        Some(Value::Text(t)) => cstr(&t).to_vec(),
        _ => Vec::new(),
    };
    nvse::commands::string::assign_to_string_var(e, a, &text);
    handled(true)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Files.cpp:
// Cmd_GetINIFloatOrDefault_Cached_Execute.
/// `GetINIFloatOrDefault_Cached "Section:Key" ["file"] [default]`: the key's value as a number,
/// else the default (0); a value that is not a whole number is the default.
fn get_ini_float_or_default(e: &mut Engine, w: &[u32]) -> Ret {
    let wants = [Want::Text, Want::Text, Want::Number];
    let (a, answer) = get(e, w, &wants, 2, None, false);
    answer_number(e, &a, answer)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Files.cpp:
// Cmd_GetINIStringOrDefault_Cached_Execute.
/// `GetINIStringOrDefault_Cached "Section:Key" ["file"] [default]`: the key's value as a string,
/// else the default (`""`).
fn get_ini_string_or_default(e: &mut Engine, w: &[u32]) -> Ret {
    let wants = [Want::Text, Want::Text, Want::Text];
    let (a, answer) = get(e, w, &wants, 2, None, false);
    answer_text(e, &a, answer)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Files.cpp:
// Cmd_GetINIFloatOrCreate_Cached_Execute.
/// `GetINIFloatOrCreate_Cached "Section:Key" ["file"] [default] [comment]`: the key's value as a
/// number; when the key is not there, the default (0) made in the kept file and answered.
fn get_ini_float_or_create(e: &mut Engine, w: &[u32]) -> Ret {
    let wants = [Want::Text, Want::Text, Want::Number, Want::Text];
    let (a, answer) = get(e, w, &wants, 2, Some(3), true);
    answer_number(e, &a, answer)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Files.cpp:
// Cmd_GetINIStringOrCreate_Cached_Execute.
/// `GetINIStringOrCreate_Cached "Section:Key" ["file"] [default] [comment]`: the key's value as a
/// string; when the key is not there, the default (`""`) made in the kept file and answered.
fn get_ini_string_or_create(e: &mut Engine, w: &[u32]) -> Ret {
    let wants = [Want::Text, Want::Text, Want::Text, Want::Text];
    let (a, answer) = get(e, w, &wants, 2, Some(3), true);
    answer_text(e, &a, answer)
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Files.cpp:
// Cmd_SaveCachedIniFile_Execute.
/// `SaveCachedIniFile ["file"]`: 1 when the kept text of the file is written to it; 0 for a file
/// not kept or not written. A call with no name from a script of no file fails.
fn save_cached_ini_file(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let mut fails = false;
    with_eval(e, &a, |e, ev, toks| {
        let Some(args) = extract(e, ev, toks, &[Want::Text], 0) else {
            return;
        };
        let Some((name, path)) = ini_names(e, a.script, &text_at(&args, 0)) else {
            fails = true;
            return;
        };
        if let Some(text) = e.ext::<IniCache>().files.get(&name).cloned() {
            if mod_files::write_or_error(e, &path, &text).is_ok() {
                a.set_result(e, 1.0);
            }
        }
    });
    handled(!fails)
}

/// `CacheToClear`: the INI files kept, or the JSON files kept.
const CACHE_INI: u32 = 0;
const CACHE_JSON: u32 = 1;

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/functions/SO_fn_Files.cpp:
// Cmd_ClearFileCacheShowOff_Execute.
/// `ClearFileCacheShowOff "file" mode`: with mode 0 the INI file's kept text forgotten (the name
/// as the INI commands gave it, the mod's own with none); 1 when it was kept. Mode 1 forgets a
/// JSON file by its path as `ReadFromJSONFile` gave it (none with no path).
fn clear_file_cache(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    with_eval(e, &a, |e, ev, toks| {
        let wants = [Want::Text, Want::Number];
        let Some(args) = extract(e, ev, toks, &wants, 2) else {
            return;
        };
        let mode = number_at(&args, 1).map_or(0, |n| n as i64 as u8);
        let given = text_at(&args, 0);
        let cleared = if u32::from(mode) == CACHE_INI {
            ini_names(e, a.script, &given)
                .is_some_and(|(name, _)| e.ext::<IniCache>().files.remove(&name).is_some())
        } else if u32::from(mode) == CACHE_JSON {
            super::fn_files_json::forget(e, &given)
        } else {
            false
        };
        if cleared {
            a.set_result(e, 1.0);
        }
    });
    handled(true)
}

#[cfg(test)]
#[path = "fn_files_ini_tests.rs"]
mod tests;
