//! Tests of `textures`' commands, called through their records, over a stand-in of the game's
//! file finder: the names it was asked for, and files of the test's bytes whose `Seek`, `DoRead`
//! and destructor work on them (each destroyed file logged).

use super::*;
use crate::test_support::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

/// Stand-in addresses of the file's three methods.
const SEEK_FN: u32 = 0x0f60_0000;
const READ_FN: u32 = 0x0f60_0010;
const DESTROY_FN: u32 = 0x0f60_0020;
/// A stand-in file: its vtable (+0), its bytes' index in [`Finder::contents`] (+4) and its
/// position (+8).
const FILE_SIZE: u32 = 0xc;

/// What the finder stand-in holds and logged.
#[derive(Default)]
struct Finder {
    /// The files by lower-case name.
    files: BTreeMap<Vec<u8>, Vec<u8>>,
    /// Each opened file's bytes, by index.
    contents: Vec<Vec<u8>>,
    /// The names asked for and the other three words.
    asked: Vec<(Vec<u8>, [u32; 3])>,
    /// The files destroyed, with the destructor's flag.
    destroyed: Vec<(u32, u32)>,
}

/// An engine with the finder stand-in, its state, and the console on (each print's format and
/// words kept).
#[allow(clippy::type_complexity)]
fn texture_engine() -> (
    Engine,
    Rc<RefCell<Finder>>,
    Rc<RefCell<Vec<(Vec<u8>, Vec<u32>)>>>,
) {
    let mut e = engine(true);
    let finder = Rc::new(RefCell::new(Finder::default()));
    let vtable = e.mem.alloc(0x50);
    e.mem.set_u32(vtable + FILE_DESTRUCTOR, DESTROY_FN);
    e.mem.set_u32(vtable + FILE_SEEK, SEEK_FN);
    e.mem.set_u32(vtable + FILE_DO_READ, READ_FN);
    let f = finder.clone();
    e.register_double(FILE_FINDER_GET_FILE, move |e, w| {
        let name = e.mem.cstr(w[0]);
        let mut finder = f.borrow_mut();
        finder.asked.push((name.clone(), [w[1], w[2], w[3]]));
        let Some(bytes) = finder.files.get(&name.to_ascii_lowercase()).cloned() else {
            return 0u32.into_ret();
        };
        let file = e.mem.alloc(FILE_SIZE);
        e.mem.set_u32(file, vtable);
        e.mem.set_u32(file + 4, finder.contents.len() as u32);
        e.mem.set_u32(file + 8, 0);
        finder.contents.push(bytes);
        file.into_ret()
    });
    e.register_double(SEEK_FN, |e, w| {
        assert_eq!(w[2], 1, "SEEK_CUR");
        e.mem
            .set_u32(w[0] + 8, e.mem.u32(w[0] + 8).wrapping_add(w[1]));
        Ret::default()
    });
    let f = finder.clone();
    e.register_double(READ_FN, move |e, w| {
        let finder = f.borrow();
        let bytes = &finder.contents[e.mem.u32(w[0] + 4) as usize];
        let at = e.mem.u32(w[0] + 8) as usize;
        let read: Vec<u8> = bytes.iter().skip(at).take(w[2] as usize).copied().collect();
        e.mem.write(w[1], &read);
        e.mem.set_u32(w[0] + 8, (at + read.len()) as u32);
        (read.len() as u32).into_ret()
    });
    let f = finder.clone();
    e.register_double(DESTROY_FN, move |_, w| {
        f.borrow_mut().destroyed.push((w[0], w[1]));
        Ret::default()
    });
    let console = e.mem.alloc(0x10);
    e.register(0x005e_23f0, |_, _| 1u32.into_ret());
    e.register_double(0x0071_b160, move |_, _| console.into_ret());
    let printed = Rc::new(RefCell::new(Vec::new()));
    let p = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        let words = (0..2).map(|i| e.mem.u32(a[2] + 4 * i)).collect();
        p.borrow_mut().push((e.mem.cstr(a[1]), words));
        Ret::default()
    });
    (e, finder, printed)
}

/// A DDS header (`DDS ` and 124 bytes) of the height, width, mipmap count and four-character
/// code.
fn dds(height: u32, width: u32, mip_maps: u32, four_cc: &[u8; 4]) -> Vec<u8> {
    let mut file = vec![0u8; 0x80];
    file[..4].copy_from_slice(b"DDS ");
    file[0x0c..0x10].copy_from_slice(&height.to_le_bytes());
    file[0x10..0x14].copy_from_slice(&width.to_le_bytes());
    file[0x1c..0x20].copy_from_slice(&mip_maps.to_le_bytes());
    file[0x54..0x58].copy_from_slice(four_cc);
    file
}

/// Each opcode is its `fn_file` slot's.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (GET_TEXTURE_WIDTH, "GetTextureWidth"),
        (GET_TEXTURE_HEIGHT, "GetTextureHeight"),
        (GET_TEXTURE_FORMAT, "GetTextureFormat"),
        (GET_TEXTURE_MIP_MAP_COUNT, "GetTextureMipMapCount"),
    ] {
        let slot = crate::table::slot(opcode).unwrap();
        assert_eq!((slot.name, slot.file), (name, "fn_file"));
    }
}

/// The four values read from the header of the file the finder opens (read only, size -1, every
/// archive type), each file destroyed and freed, each echoed `<command> >> %.f`; the path under
/// `textures\` whether given with `data\`, with `textures\` or with neither.
#[test]
fn header_values_are_read() {
    let (mut e, finder, printed) = texture_engine();
    finder.borrow_mut().files.insert(
        b"textures\\clutter\\apple.dds".to_vec(),
        dds(256, 512, 10, b"DXT5"),
    );
    let get = |e: &mut Engine, opcode: u32, path: &[u8]| call(e, opcode, &[s(path)]).1;
    assert_eq!(
        get(&mut e, GET_TEXTURE_HEIGHT, b"clutter\\apple.dds"),
        256.0
    );
    assert_eq!(
        call(
            &mut e,
            GET_TEXTURE_WIDTH,
            &[s(b"Data\\Textures\\clutter\\apple.dds"), int(1)]
        )
        .1,
        512.0
    );
    assert_eq!(
        get(
            &mut e,
            GET_TEXTURE_MIP_MAP_COUNT,
            b"TEXTURES\\clutter\\apple.dds"
        ),
        10.0
    );
    assert_eq!(get(&mut e, GET_TEXTURE_FORMAT, b"clutter\\apple.dds"), 5.0);
    let finder = finder.borrow();
    let asked: Vec<_> = finder.asked.iter().map(|(name, _)| name.clone()).collect();
    assert_eq!(
        asked,
        [
            &b"textures\\clutter\\apple.dds"[..],
            b"Textures\\clutter\\apple.dds",
            b"TEXTURES\\clutter\\apple.dds",
            b"textures\\clutter\\apple.dds",
        ]
    );
    assert!(finder
        .asked
        .iter()
        .all(|(_, words)| *words == [0, u32::MAX, u32::MAX]));
    assert_eq!(finder.destroyed.len(), 4);
    assert!(finder.destroyed.iter().all(|&(_, flag)| flag == 1));
    let echoed: Vec<_> = printed
        .borrow()
        .iter()
        .map(|(format, words)| {
            let value = f64::from_bits(u64::from(words[0]) | (u64::from(words[1]) << 32));
            (String::from_utf8(format.clone()).unwrap(), value)
        })
        .collect();
    assert_eq!(
        echoed,
        [
            ("GetTextureHeight >> %.f".to_string(), 256.0),
            ("GetTextureWidth >> %.f".to_string(), 512.0),
            ("GetTextureMipMapCount >> %.f".to_string(), 10.0),
            ("GetTextureFormat >> %.f".to_string(), 5.0),
        ]
    );
}

/// The format is the code's last byte (a signed `char`) less `'0'`; a file too short for a value
/// reads its missing bytes as 0.
#[test]
fn formats_and_short_files() {
    let (mut e, finder, _) = texture_engine();
    let mut files = finder.borrow_mut();
    files
        .files
        .insert(b"textures\\a.dds".to_vec(), dds(4, 4, 1, b"DXT1"));
    files
        .files
        .insert(b"textures\\b.dds".to_vec(), dds(4, 4, 1, b"\0\0\0\0"));
    files
        .files
        .insert(b"textures\\c.dds".to_vec(), dds(4, 4, 1, b"\0\0\0\xff"));
    files.files.insert(
        b"textures\\d.dds".to_vec(),
        dds(0x0102_0304, 4, 1, b"DXT1")[..0x0e].to_vec(),
    );
    drop(files);
    let get = |e: &mut Engine, opcode: u32, path: &[u8]| call(e, opcode, &[s(path)]).1;
    assert_eq!(get(&mut e, GET_TEXTURE_FORMAT, b"a.dds"), 1.0);
    assert_eq!(get(&mut e, GET_TEXTURE_FORMAT, b"b.dds"), -48.0);
    assert_eq!(get(&mut e, GET_TEXTURE_FORMAT, b"c.dds"), -49.0);
    assert_eq!(
        get(&mut e, GET_TEXTURE_HEIGHT, b"d.dds"),
        f64::from(0x0304u32)
    );
    assert_eq!(get(&mut e, GET_TEXTURE_FORMAT, b"d.dds"), -48.0);
}

/// A texture the finder does not have: 0, no echo, nothing destroyed. A path that could leave the
/// game's folder, names a drive, a stream or a device: 0, and the finder is never asked.
#[test]
fn missing_and_refused_textures_answer_zero() {
    let (mut e, finder, printed) = texture_engine();
    finder
        .borrow_mut()
        .files
        .insert(b"textures\\x.dds".to_vec(), dds(4, 4, 1, b"DXT1"));
    let get = |e: &mut Engine, path: &[u8]| {
        let words = line(e, GET_TEXTURE_HEIGHT, &[s(path)]);
        e.mem.set_f64(RESULT, 9.0);
        let execute = e
            .mem
            .u32(nvse::table::record_of(e, GET_TEXTURE_HEIGHT) + 0x18);
        e.call(execute, &words);
        e.mem.f64(RESULT)
    };
    assert_eq!(get(&mut e, b"y.dds"), 0.0);
    assert_eq!(get(&mut e, b""), 0.0);
    for path in [
        &b"textures\\..\\..\\FalloutNV.exe"[..],
        b"textures\\..\\..\\..\\outside\\x.dds",
        b"data\\..\\..\\x.dds",
        b"C:\\x.dds",
        b"textures\\x.dds:s",
        b"textures\\nul",
        b"textures\\...\\x.dds",
    ] {
        assert_eq!(get(&mut e, path), 0.0, "{}", String::from_utf8_lossy(path));
    }
    assert_eq!(get(&mut e, b"..\\textures\\x.dds"), 0.0);
    let finder = finder.borrow();
    let asked: Vec<_> = finder.asked.iter().map(|(name, _)| name.clone()).collect();
    assert_eq!(
        asked,
        [&b"textures\\y.dds"[..], b"textures\\..\\textures\\x.dds"],
        "a `..` that stays inside reaches the finder as written"
    );
    assert!(finder.destroyed.is_empty());
    assert!(printed.borrow().is_empty());
}

/// A path that does not fit JohnnyGuitar's buffer once `textures\` is put before it stops the
/// port, as 5.28's `sprintf_s` stops the game.
#[test]
#[should_panic(expected = "GetTextureHeight: the path textures\\")]
fn a_path_past_the_buffer_stops() {
    let (mut e, _, _) = texture_engine();
    call(&mut e, GET_TEXTURE_HEIGHT, &[s(&[b'a'; 255])]);
}

/// A path past JohnnyGuitar's buffer that already begins with `textures\`, read whole
/// (`NV_NVSE_LIST_GUARD`): handed on whole, in a buffer of its own size, and the caller's frame
/// above the command's own is left as it was.
#[test]
fn a_long_path_read_whole_stays_in_its_buffer() {
    let (mut e, finder, _) = texture_engine();
    nvse::commands::array::set_fix(&mut e, nvse::commands::array::LIST_GUARD, true);
    let mut path = b"textures\\".to_vec();
    path.resize(512, b'a');
    finder
        .borrow_mut()
        .files
        .insert(path.clone(), dds(4, 300, 1, b"DXT1"));
    e.with_stack(0x800, |e, caller| {
        for i in 0..0x800 {
            e.mem.set_u8(caller.addr() + i, 0xcc);
        }
        assert_eq!(call(e, GET_TEXTURE_WIDTH, &[s(&path)]).1, 300.0);
        assert!((0..0x800).all(|i| e.mem.u8(caller.addr() + i) == 0xcc));
    });
    assert_eq!(finder.borrow().asked[0].0, path);
}
