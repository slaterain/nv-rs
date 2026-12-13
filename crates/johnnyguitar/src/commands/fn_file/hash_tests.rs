//! Tests of `hash`'s digests (the published test vectors) and its commands, called through their
//! records, over the test seam's files ([`super::super::test_files`]).

use super::super::test_files as files;
use super::*;
use crate::test_support::*;
use std::cell::RefCell;
use std::rc::Rc;

/// The console on, each print's format kept.
fn console(e: &mut Engine) -> Rc<RefCell<Vec<Vec<u8>>>> {
    let console = e.mem.alloc(0x10);
    e.register(0x005e_23f0, |_, _| 1u32.into_ret());
    e.register_double(0x0071_b160, move |_, _| console.into_ret());
    let printed = Rc::new(RefCell::new(Vec::new()));
    let p = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        p.borrow_mut().push(e.mem.cstr(a[1]));
        Ret::default()
    });
    printed
}

/// Calls `opcode` with the path (the result 9 before): the string answered, or `None` when
/// nothing was assigned.
fn hash_of(e: &mut Engine, opcode: u32, path: &[u8]) -> Option<String> {
    let words = line(e, opcode, &[s(path)]);
    e.mem.set_f64(RESULT, 9.0);
    let execute = e.mem.u32(nvse::table::record_of(e, opcode) + 0x18);
    assert_eq!(e.call(execute, &words).eax & 0xff, 1);
    let result = e.mem.f64(RESULT);
    (result != 9.0).then(|| {
        let text = nvse::vars::string(e, result as u32).expect("a string");
        String::from_utf8(text).unwrap()
    })
}

/// Each opcode is its `fn_file` slot's.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [(MD5_FILE, "MD5File"), (SHA1_FILE, "SHA1File")] {
        let slot = crate::table::slot(opcode).unwrap();
        assert_eq!((slot.name, slot.file), (name, "fn_file"));
    }
}

/// The digests are RFC 1321's and FIPS 180's: the empty text, short texts, and texts of more
/// than one block.
#[test]
fn the_digests_are_the_standard_ones() {
    let eighty =
        b"12345678901234567890123456789012345678901234567890123456789012345678901234567890";
    let fox = b"The quick brown fox jumps over the lazy dog";
    for (text, want) in [
        (&b""[..], "D41D8CD98F00B204E9800998ECF8427E"),
        (b"abc", "900150983CD24FB0D6963F7D28E17F72"),
        (fox, "9E107D9D372BB6826BD81D3542A419D6"),
        (eighty, "57EDF4A22BE3C955AC49DA2E2107B67A"),
    ] {
        assert_eq!(upper_hex(&md5(text)), want);
    }
    let two_blocks = b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
    for (text, want) in [
        (&b""[..], "DA39A3EE5E6B4B0D3255BFEF95601890AFD80709"),
        (b"abc", "A9993E364706816ABA3E25717850C26C9CD0D89D"),
        (fox, "2FD4E1C67A2D28FCED849EE1BB76E7391B93EB12"),
        (two_blocks, "84983E441C3BD26EBAAE4AA1F95129E5E54670F1"),
    ] {
        assert_eq!(upper_hex(&sha1(text)), want);
    }
}

/// MD5File and SHA1File: a file of the game's folder hashed as upper-case hex, echoed as the
/// console line; a file the seam does not give: `""`, echoed empty. The name reaches the seam as
/// given (a full path or a drive too: the seam refuses those).
#[test]
fn files_are_hashed_through_the_seam() {
    files::fresh();
    let mut e = engine(true);
    let printed = console(&mut e);
    files::put("Data\\Config\\x.txt", b"abc");
    assert_eq!(
        hash_of(&mut e, MD5_FILE, b"data\\config\\X.txt").as_deref(),
        Some("900150983CD24FB0D6963F7D28E17F72")
    );
    assert_eq!(
        hash_of(&mut e, SHA1_FILE, b"Data\\Config\\x.txt").as_deref(),
        Some("A9993E364706816ABA3E25717850C26C9CD0D89D")
    );
    assert_eq!(
        hash_of(&mut e, MD5_FILE, b"missing.txt").as_deref(),
        Some("")
    );
    assert_eq!(
        hash_of(&mut e, SHA1_FILE, b"C:\\Windows\\win.ini").as_deref(),
        Some("")
    );
    assert_eq!(
        files::asked(),
        vec![
            b"data\\config\\X.txt".to_vec(),
            b"Data\\Config\\x.txt".to_vec(),
            b"missing.txt".to_vec(),
            b"C:\\Windows\\win.ini".to_vec(),
        ]
    );
    assert_eq!(
        *printed.borrow(),
        vec![
            b"900150983CD24FB0D6963F7D28E17F72".to_vec(),
            b"A9993E364706816ABA3E25717850C26C9CD0D89D".to_vec(),
            Vec::new(),
            Vec::new(),
        ]
    );
}

/// A path with `..\` in it, or an empty one: nothing read, echoed or assigned.
#[test]
fn a_dotdot_path_is_refused_before_the_seam() {
    files::fresh();
    let mut e = engine(true);
    let printed = console(&mut e);
    files::put("x.txt", b"abc");
    for path in [&b"Data\\..\\x.txt"[..], b"..\\FalloutNV.exe", b""] {
        assert_eq!(hash_of(&mut e, MD5_FILE, path), None);
        assert_eq!(hash_of(&mut e, SHA1_FILE, path), None);
    }
    assert!(files::asked().is_empty());
    assert!(printed.borrow().is_empty());
}

/// A path too long for what the executable's path leaves of JohnnyGuitar's buffer stops the
/// port, as 5.28's `strcpy_s` stops the game.
#[test]
#[should_panic(expected = "MD5File: a path of 250 bytes runs past")]
fn a_path_past_the_buffer_stops() {
    files::fresh();
    let mut e = engine(true);
    e.kernel.current_directory = b"Z:\\Games\\FNV".to_vec();
    hash_of(&mut e, MD5_FILE, &[b'a'; 250]);
}
