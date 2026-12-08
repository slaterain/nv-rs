//! Tests of `fn_files_ini`'s commands, called through their records on INI text kept in
//! the cache (the platform's files are not there in these tests: a file not kept is not found).

use super::*;
use crate::test_support::*;
use nvse::vars;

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

/// An expression command's call: the count and each one-token expression; `al` and the result.
fn run(e: &mut Engine, opcode: u32, tokens: &[Vec<u8>]) -> (u32, f64) {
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
    let ok = e
        .call(execute, &[params, DATA, 0, 0, SCRIPT, LIST, RESULT, OFFSET])
        .eax;
    (ok & 0xff, e.mem.f64(RESULT))
}

fn string_of(e: &Engine, id: f64) -> Vec<u8> {
    vars::string(e, id as u32).unwrap()
}

fn engine_with(files: &[(&str, &str)]) -> Engine {
    let mut e = engine(true);
    for (name, body) in files {
        e.ext::<IniCache>()
            .files
            .insert(name.as_bytes().to_vec(), body.as_bytes().to_vec());
    }
    e
}

fn kept(e: &mut Engine, name: &str) -> Option<String> {
    let text = e.ext::<IniCache>().files.get(name.as_bytes()).cloned()?;
    Some(String::from_utf8(text).unwrap())
}

/// The six commands sit at the slots of their names.
#[test]
fn opcodes_are_the_slots_of_their_names() {
    for (opcode, name) in [
        (GET_INI_FLOAT_OR_CREATE, "GetINIFloatOrCreate_Cached"),
        (GET_INI_STRING_OR_CREATE, "GetINIStringOrCreate_Cached"),
        (GET_INI_FLOAT_OR_DEFAULT, "GetINIFloatOrDefault_Cached"),
        (GET_INI_STRING_OR_DEFAULT, "GetINIStringOrDefault_Cached"),
        (CLEAR_FILE_CACHE, "ClearFileCacheShowOff"),
        (SAVE_CACHED_INI_FILE, "SaveCachedIniFile"),
    ] {
        assert_eq!(crate::table::slot(opcode).unwrap().name, name);
    }
}

/// The float: the key's value as a whole number; the default (0 without one) for a key not there,
/// a value that is not a number, a name with no key, an INI file not kept (`my` is not `my.ini`);
/// the INI's name and section and key compared without case, `/` and `\` as `:`.
#[test]
fn float_or_default_reads_the_kept_file() {
    let mut e = engine_with(&[("my.ini", "[Main]\nSpeed=2.5\nName=abc\n")]);
    let get = |e: &mut Engine, args: &[Vec<u8>]| run(e, GET_INI_FLOAT_OR_DEFAULT, args).1;
    assert_eq!(get(&mut e, &[text("Main:Speed"), text("my.ini")]), 2.5);
    assert_eq!(get(&mut e, &[text("Main:Speed"), text("my")]), 0.0);
    assert_eq!(get(&mut e, &[text("MAIN\\speed"), text("MY.INI")]), 2.5);
    assert_eq!(get(&mut e, &[text("MAIN\\speed"), text("My.ini")]), 2.5);
    assert_eq!(get(&mut e, &[text("Main/Speed"), text("my.ini")]), 2.5);
    assert_eq!(get(&mut e, &[text("Main:Gone"), text("my.ini"), number(7.5)]), 7.5);
    assert_eq!(get(&mut e, &[text("Main:Name"), text("my.ini"), number(3.0)]), 0.0);
    assert_eq!(get(&mut e, &[text("Main"), text("my.ini"), number(4.0)]), 4.0);
    assert_eq!(get(&mut e, &[text("Main:"), text("my.ini"), number(4.0)]), 4.0);
    assert_eq!(get(&mut e, &[text("Main:Speed"), text("other"), number(9.0)]), 9.0);
    assert_eq!(kept(&mut e, "other"), None);
}

/// The string: the value, else the default (`""`), as a string.
#[test]
fn string_or_default_reads_the_kept_file() {
    let mut e = engine_with(&[("my.ini", "[Main]\nName = abc\nQuoted=\"x y\"\n")]);
    let (_, r) = run(&mut e, GET_INI_STRING_OR_DEFAULT, &[text("Main:Name"), text("my.ini")]);
    assert_eq!(string_of(&e, r), b"abc");
    let (_, r) = run(&mut e, GET_INI_STRING_OR_DEFAULT, &[text("Main:Quoted"), text("my.ini")]);
    assert_eq!(string_of(&e, r), b"x y");
    let args = [text("Main:No"), text("my.ini"), text("fallback")];
    let (_, r) = run(&mut e, GET_INI_STRING_OR_DEFAULT, &args);
    assert_eq!(string_of(&e, r), b"fallback");
    let (_, r) = run(&mut e, GET_INI_STRING_OR_DEFAULT, &[text("Main:No"), text("my.ini")]);
    assert_eq!(string_of(&e, r), b"");
}

/// OrCreate: a key not there is made in the kept text (a float as `%f`, with its comment above it,
/// the section too when it is not there) and answered; a key there is answered and left; a file
/// not kept and not there is made from nothing and kept; a float with no number leading it is 0
/// (`strtod`'s) and left as it is.
#[test]
fn or_create_makes_the_key_in_the_kept_text() {
    let mut e = engine_with(&[("my.ini", "[Main]\nSpeed=2.5\nName=abc\n")]);
    let args = [text("Main:Speed"), text("my.ini"), number(9.0), text("never")];
    assert_eq!(run(&mut e, GET_INI_FLOAT_OR_CREATE, &args).1, 2.5);
    assert_eq!(kept(&mut e, "my.ini").unwrap(), "[Main]\nSpeed=2.5\nName=abc\n");
    let args = [text("Main:Name"), text("my.ini"), number(9.0)];
    assert_eq!(run(&mut e, GET_INI_FLOAT_OR_CREATE, &args).1, 0.0);
    assert_eq!(kept(&mut e, "my.ini").unwrap(), "[Main]\nSpeed=2.5\nName=abc\n");

    let args = [text("Main:Jump"), text("my.ini"), number(1.5), text("How high")];
    assert_eq!(run(&mut e, GET_INI_FLOAT_OR_CREATE, &args).1, 1.5);
    assert_eq!(
        kept(&mut e, "my.ini").unwrap(),
        "[Main]\nSpeed=2.5\nName=abc\n; How high\r\nJump=1.500000\r\n"
    );

    let args = [text("New:Word"), text("fresh"), text("hello"), text("# note")];
    let (_, r) = run(&mut e, GET_INI_STRING_OR_CREATE, &args);
    assert_eq!(string_of(&e, r), b"hello");
    assert_eq!(
        kept(&mut e, "fresh").unwrap(),
        "[New]\r\n# note\r\nWord=hello\r\n"
    );
    let (_, r) = run(&mut e, GET_INI_STRING_OR_DEFAULT, &[text("New:Word"), text("fresh")]);
    assert_eq!(string_of(&e, r), b"hello");

    let (_, r) = run(&mut e, GET_INI_STRING_OR_CREATE, &[text("A:B"), text("empty")]);
    assert_eq!(string_of(&e, r), b"");
    assert_eq!(kept(&mut e, "empty").unwrap(), "[A]\r\nB=\r\n");
}

/// A value with a line end is not made.
#[test]
fn a_value_with_a_line_end_is_not_made() {
    let mut e = engine(true);
    let args = [text("A:B"), text("f"), text("x\ny")];
    let (_, r) = run(&mut e, GET_INI_STRING_OR_CREATE, &args);
    assert_eq!(string_of(&e, r), b"x\ny");
    assert_eq!(kept(&mut e, "f"), None);
}

/// A call with too many or too few arguments, or one of the wrong type, does nothing: the result 0.
#[test]
fn bad_arguments_give_the_zero_result() {
    let mut e = engine_with(&[("my.ini", "[M]\nK=5\n")]);
    assert_eq!(run(&mut e, GET_INI_FLOAT_OR_DEFAULT, &[]).1, 0.0);
    let args = [text("M:K"), text("my.ini"), number(1.0), number(2.0)];
    assert_eq!(run(&mut e, GET_INI_FLOAT_OR_DEFAULT, &args).1, 0.0);
    assert_eq!(run(&mut e, GET_INI_FLOAT_OR_DEFAULT, &[text("M:K"), text("my.ini")]).1, 5.0);
}

/// ClearFileCacheShowOff: mode 0 forgets the INI file kept under the name given (1; 0 when none
/// was); another mode forgets nothing, and a call with one argument does nothing.
#[test]
fn clear_forgets_the_kept_file() {
    let mut e = engine_with(&[("my.ini", "[M]\nK=5\n"), ("other", "[M]\nK=6\n")]);
    assert_eq!(run(&mut e, CLEAR_FILE_CACHE, &[text("my"), number(0.0)]).1, 0.0);
    assert_eq!(run(&mut e, CLEAR_FILE_CACHE, &[text("MY.ini"), number(1.0)]).1, 0.0);
    assert!(kept(&mut e, "my.ini").is_some());
    assert_eq!(run(&mut e, CLEAR_FILE_CACHE, &[text("MY.ini")]).1, 0.0);
    assert_eq!(run(&mut e, CLEAR_FILE_CACHE, &[text("MY.ini"), number(0.0)]).1, 1.0);
    assert_eq!(kept(&mut e, "my.ini"), None);
    assert_eq!(run(&mut e, CLEAR_FILE_CACHE, &[text("Other"), number(0.0)]).1, 1.0);
    assert_eq!(run(&mut e, CLEAR_FILE_CACHE, &[text("Other"), number(0.0)]).1, 0.0);
}

/// With no name the script's mod's INI (its name's last three letters made `ini`) is the file;
/// a script of no file does nothing, and SaveCachedIniFile with no name from it fails.
#[test]
fn no_name_is_the_script_mods_ini() {
    let mut e = engine(true);
    let handler = e.mem.alloc(0x800);
    let info = e.mem.alloc(0x80);
    e.mem.write(info + MOD_NAME, b"MyMod.esp\0");
    e.mem.set_u32(handler + LOADED_MODS + 4 * 3, info);
    if !e.mem.is_mapped(DATA_HANDLER) {
        e.map(DATA_HANDLER & !0xfff, 0x1000);
    }
    e.mem.set_u32(DATA_HANDLER, handler);
    let file = e.mem.alloc(0x420);
    e.mem.set_u8(file + FILE_INDEX, 3);
    e.mem.set_u32(SCRIPT + FORM_FILES, file);
    e.mem.set_u32(SCRIPT + FORM_FILES + 4, 0);

    let args = [text("S:K"), text(""), number(4.0)];
    assert_eq!(run(&mut e, GET_INI_FLOAT_OR_CREATE, &args).1, 4.0);
    assert_eq!(kept(&mut e, "mymod.ini").unwrap(), "[S]\r\nK=4.000000\r\n");
    assert_eq!(run(&mut e, GET_INI_FLOAT_OR_DEFAULT, &[text("S:K")]).1, 4.0);
    assert_eq!(run(&mut e, CLEAR_FILE_CACHE, &[text(""), number(0.0)]).1, 1.0);
    assert_eq!(kept(&mut e, "mymod.ini"), None);

    e.mem.set_u32(SCRIPT + FORM_FILES, 0);
    assert_eq!(run(&mut e, GET_INI_FLOAT_OR_CREATE, &args).1, 4.0);
    assert_eq!(e.ext::<IniCache>().files.len(), 0);
    assert_eq!(run(&mut e, SAVE_CACHED_INI_FILE, &[]), (0, 0.0));
    assert_eq!(run(&mut e, CLEAR_FILE_CACHE, &[text(""), number(0.0)]).1, 0.0);
}

/// SaveCachedIniFile: 0 for a file not kept; for one kept, 0 too when the platform's file layer
/// writes nothing (it is not installed here), the kept text unchanged.
#[test]
fn save_leaves_the_kept_text() {
    let mut e = engine_with(&[("my.ini", "[M]\nK=5\n")]);
    assert_eq!(run(&mut e, SAVE_CACHED_INI_FILE, &[text("nope")]), (1, 0.0));
    assert_eq!(run(&mut e, SAVE_CACHED_INI_FILE, &[text("my.ini")]), (1, 0.0));
    assert_eq!(kept(&mut e, "my.ini").unwrap(), "[M]\nK=5\n");
}

/// A float reads the number that leads the value as `strtod` does (`2.5 ; note` is 2.5, `0x10` is
/// 16, `-.5e1` is -5, `abc` is 0), an empty value being the default; the same for OrDefault and
/// OrCreate.
#[test]
fn a_float_is_the_number_that_leads_the_value() {
    let ini = "[M]\nA=2.5 ; note\nB=0x10\nC=-.5e1\nD=abc\nE=\nF=1e\nG=0x.8p1\nH=0x1.8\nI=0xp1\n";
    let mut e = engine_with(&[("m.ini", ini)]);
    for (key, want) in [("A", 2.5), ("B", 16.0), ("C", -5.0), ("D", 0.0), ("E", 7.0), ("F", 1.0), ("G", 1.0), ("H", 1.5), ("I", 0.0)] {
        let args = [text(&format!("M:{key}")), text("m.ini"), number(7.0)];
        assert_eq!(run(&mut e, GET_INI_FLOAT_OR_DEFAULT, &args).1, want, "{key}");
    }
    let args = [text("M:A"), text("m.ini"), number(9.0)];
    assert_eq!(run(&mut e, GET_INI_FLOAT_OR_CREATE, &args).1, 2.5);
}

/// A key with an empty value is made again by OrCreate (the default stored in its place), and
/// the string OrDefault answers its empty value.
#[test]
fn or_create_fills_an_empty_value() {
    let mut e = engine_with(&[("a.ini", "[Main]\nName=\nOther=1\n")]);
    let args = [text("Main:Name"), text("a.ini"), text("hello")];
    let (_, r) = run(&mut e, GET_INI_STRING_OR_CREATE, &args);
    assert_eq!(string_of(&e, r), b"hello");
    assert_eq!(kept(&mut e, "a.ini").unwrap(), "[Main]\nName=hello\nOther=1\n");
    let args = [text("Main:Name"), text("a.ini"), text("again")];
    let (_, r) = run(&mut e, GET_INI_STRING_OR_CREATE, &args);
    assert_eq!(string_of(&e, r), b"hello");

    let mut e = engine_with(&[("b.ini", "[Main]\nName=\n")]);
    let args = [text("Main:Name"), text("b.ini"), text("dflt")];
    let (_, r) = run(&mut e, GET_INI_STRING_OR_DEFAULT, &args);
    assert_eq!(string_of(&e, r), b"");
}

/// The comment of a key made goes above that key in its section, not above another section's
/// line that reads the same.
#[test]
fn the_comment_goes_above_the_new_key_in_its_section() {
    let mut e = engine_with(&[("c.ini", "[A]\nKey=x\n[B]\n")]);
    let args = [text("B:Key"), text("c.ini"), text("x"), text("why")];
    let (_, r) = run(&mut e, GET_INI_STRING_OR_CREATE, &args);
    assert_eq!(string_of(&e, r), b"x");
    assert_eq!(kept(&mut e, "c.ini").unwrap(), "[A]\nKey=x\n[B]\n; why\r\nKey=x\r\n");
}

/// A file whose lines end at a lone CR: the empty value is filled and its comment goes above it.
#[test]
fn a_cr_file_gets_the_key_and_its_comment() {
    let mut e = engine_with(&[("cr.ini", "[Main]\rName=\rOther=1\r\n")]);
    let args = [text("Main:Name"), text("cr.ini"), text("hi"), text("why")];
    let (_, r) = run(&mut e, GET_INI_STRING_OR_CREATE, &args);
    assert_eq!(string_of(&e, r), b"hi");
    assert_eq!(
        kept(&mut e, "cr.ini").unwrap(),
        "[Main]\r; why\r\nName=hi\rOther=1\r\n"
    );
}
