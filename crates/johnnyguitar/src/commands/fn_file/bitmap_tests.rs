//! Tests of `GetPixelFromBMP`, called through its record, over bitmaps put in the test seam's
//! files ([`super::super::test_files`]) and variables built in the calling script.

use super::super::test_files as files;
use super::*;
use crate::commands::{LOCAL_DATA, SCRIPT_VAR_LIST, VAR_INFO_NAME};
use crate::test_support::*;

/// A 24-bit bitmap of `width` by the rows given top first (each pixel red, green, blue), stored
/// bottom-up with each row padded to four bytes.
fn bitmap(width: i32, rows: &[&[[u8; 3]]]) -> Vec<u8> {
    let mut file = vec![0u8; HEADER_SIZE];
    file[..2].copy_from_slice(b"BM");
    file[HEADER_WIDTH..HEADER_WIDTH + 4].copy_from_slice(&width.to_le_bytes());
    file[HEADER_HEIGHT..HEADER_HEIGHT + 4].copy_from_slice(&(rows.len() as i32).to_le_bytes());
    let padded = ((width * 3 + 3) & !3) as usize;
    for row in rows.iter().rev() {
        let start = file.len();
        for [r, g, b] in row.iter() {
            file.extend_from_slice(&[*b, *g, *r]);
        }
        file.resize(start + padded, 0xee);
    }
    file
}

/// The script's variables, in its list's order: each name with a local of its index in the event
/// list, or none (`false`); the locals' addresses (0 for none), each holding -1.
fn variables(e: &mut Engine, vars: &[(&str, bool)]) -> Vec<u32> {
    e.mem.set_u32(SCRIPT + SCRIPT_VAR_LIST, 0);
    e.mem.set_u32(SCRIPT + SCRIPT_VAR_LIST + 4, 0);
    e.mem.set_u32(LIST + 0xc, 0);
    let mut locals = Vec::new();
    let (mut var_tail, mut local_tail) = (0u32, 0u32);
    for (i, (name, has_local)) in vars.iter().enumerate() {
        let id = i as u32 + 1;
        let info = e.mem.alloc(0x20);
        e.mem.set_u32(info, id);
        let text = e.mem.alloc(name.len() as u32 + 1);
        e.mem.write(text, name.as_bytes());
        e.mem.set_u32(info + VAR_INFO_NAME, text);
        e.mem.set_u16(info + VAR_INFO_NAME + 4, name.len() as u16);
        let node = if var_tail == 0 {
            SCRIPT + SCRIPT_VAR_LIST
        } else {
            let node = e.mem.alloc(8);
            e.mem.set_u32(var_tail + 4, node);
            node
        };
        e.mem.set_u32(node, info);
        var_tail = node;
        if !has_local {
            locals.push(0);
            continue;
        }
        let local = e.mem.alloc(0x10);
        e.mem.set_u32(local, id);
        e.mem.set_f64(local + LOCAL_DATA, -1.0);
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, local);
        if local_tail == 0 {
            e.mem.set_u32(LIST + 0xc, node);
        } else {
            e.mem.set_u32(local_tail + 4, node);
        }
        local_tail = node;
        locals.push(local);
    }
    locals
}

/// Calls GetPixelFromBMP (the result 9 before, which it never changes).
fn pixel(e: &mut Engine, path: &[u8], names: [&[u8]; 3], x: i32, y: i32) {
    let words = line(
        e,
        GET_PIXEL_FROM_BMP,
        &[
            s(path),
            s(names[0]),
            s(names[1]),
            s(names[2]),
            int(x),
            int(y),
        ],
    );
    e.mem.set_f64(RESULT, 9.0);
    let execute = e
        .mem
        .u32(nvse::table::record_of(e, GET_PIXEL_FROM_BMP) + 0x18);
    assert_eq!(e.call(execute, &words).eax & 0xff, 1);
    assert_eq!(e.mem.f64(RESULT), 9.0);
}

/// The values the locals hold.
fn values(e: &Engine, locals: &[u32]) -> Vec<f64> {
    locals.iter().map(|&l| e.mem.f64(l + LOCAL_DATA)).collect()
}

/// The opcode is its `fn_file` slot's.
#[test]
fn the_opcode_is_its_slot() {
    let slot = crate::table::slot(GET_PIXEL_FROM_BMP).unwrap();
    assert_eq!((slot.name, slot.file), ("GetPixelFromBMP", "fn_file"));
}

/// A pixel counted from the top left: its red, green and blue in the named variables; a variable
/// of that name without a local is passed over for a later one.
#[test]
fn a_pixel_is_put_in_the_named_variables() {
    files::fresh();
    let mut e = engine(true);
    files::put(
        "Data\\Textures\\map.bmp",
        &bitmap(
            3,
            &[
                &[[1, 2, 3], [4, 5, 6], [7, 8, 9]],
                &[[10, 11, 12], [13, 14, 15], [16, 17, 18]],
            ],
        ),
    );
    let locals = variables(
        &mut e,
        &[
            ("red", false),
            ("red", true),
            ("green", true),
            ("blue", true),
        ],
    );
    let path = b"Data\\Textures\\map.bmp";
    pixel(&mut e, path, [b"red", b"green", b"blue"], 0, 0);
    assert_eq!(values(&e, &locals[1..]), [1.0, 2.0, 3.0]);
    pixel(&mut e, path, [b"red", b"green", b"blue"], 2, 1);
    assert_eq!(values(&e, &locals[1..]), [16.0, 17.0, 18.0]);
    pixel(&mut e, path, [b"blue", b"red", b"green"], 1, 0);
    assert_eq!(values(&e, &locals[1..]), [5.0, 6.0, 4.0]);
    pixel(&mut e, path, [b"nothing", b"Green", b"blue"], 1, 1);
    assert_eq!(
        values(&e, &locals[1..]),
        [5.0, 6.0, 15.0],
        "a name no variable has (the case counts) sets nothing"
    );
}

/// A variable whose name's text is null (which 5.28 reads unchecked when the lengths match) is
/// passed over for a later one of the name.
#[test]
fn a_variable_without_its_name_text_is_passed_over() {
    files::fresh();
    let mut e = engine(true);
    files::put("x.bmp", &bitmap(1, &[&[[1, 2, 3]]]));
    let locals = variables(
        &mut e,
        &[("r", true), ("r", true), ("g", true), ("b", true)],
    );
    let first = e.mem.u32(SCRIPT + SCRIPT_VAR_LIST);
    e.mem.set_u32(first + VAR_INFO_NAME, 0);
    pixel(&mut e, b"x.bmp", [b"r", b"g", b"b"], 0, 0);
    assert_eq!(values(&e, &locals), [-1.0, 1.0, 2.0, 3.0]);
}

/// A column or row past the bitmap's width or height, a file the seam does not give (a `..` that
/// leaves the game's folder reaches the seam, which refuses it), or no path: nothing set.
#[test]
fn nothing_is_set_without_a_pixel() {
    files::fresh();
    let mut e = engine(true);
    files::put("x.bmp", &bitmap(1, &[&[[1, 2, 3]]]));
    let locals = variables(&mut e, &[("r", true), ("g", true), ("b", true)]);
    for (path, x, y) in [
        (&b"x.bmp"[..], 2, 0),
        (b"x.bmp", 0, 2),
        (b"y.bmp", 0, 0),
        (b"..\\..\\x.bmp", 0, 0),
        (b"", 0, 0),
    ] {
        pixel(&mut e, path, [b"r", b"g", b"b"], x, y);
        assert_eq!(values(&e, &locals), [-1.0; 3]);
    }
    assert_eq!(
        files::asked(),
        [&b"x.bmp"[..], b"x.bmp", b"y.bmp", b"..\\..\\x.bmp"]
    );
}

/// The pixel read past the file's end, or past the row JohnnyGuitar reads, is 0 here.
#[test]
fn bytes_past_the_file_read_zero() {
    let mut file = bitmap(2, &[&[[1, 2, 3], [4, 5, 6]]]);
    file.truncate(HEADER_SIZE + 4);
    assert_eq!(read_bmp24(&file, 0, 0), Some([3, 2, 1]));
    assert_eq!(read_bmp24(&file, 1, 0), Some([6, 0, 0]));
    assert_eq!(read_bmp24(&file, 2, 0), Some([0, 0, 0]));
}
