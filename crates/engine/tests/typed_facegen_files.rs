//! The differential test of the face family's FaceGen SDK files (`engine_typed::facegen::sdk_files`)
//! against the translations: `fr2Assert` and the last error, `FutBinaryFileC` and
//! `BSFaceGenBinaryFile` (their opens, header checks, reads, writes, seeks and destructors), the
//! control, morph, texture morph and triangle mesh files' readers and the TRI writer, the mesh's
//! assignment and its named and weighted points, the random draws and the path, hex, bit and
//! saturating utilities.
//!
//! One world serves every test: the exe's texts, `double` constants and the two binary files'
//! vtables, and stand-ins over guest memory for what the module reaches by address outside it: the
//! library's strings (0x1c bytes, inline below a capacity of 0x10) and vectors (their first and last
//! pointers at +0xc and +0x10), the C runtime (`fopen` over one in-memory file whose content and
//! room each case sets, `fread`, `fwrite`, `fseek`, the string and memory functions, `rand` over a
//! seed word), the memory manager, the file finder and the loaded files (a game file is a stream
//! over a byte block, read through its function word +8 and its vtable's +0x44, sought through
//! +0x14), and the face family's vector members of other units. Every facegen member is called by
//! address on both sides (the family is not named), so a stand-in may stand over one; what each
//! member does is compared in its own test. The three resizes the translations call in place
//! (`00abb700`, `00abbae0`, `00ab3130`) run for real, over vectors that already hold the count
//! they are asked for.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::x87::fistp_chop64;
use engine_typed::facegen;
use engine_typed::facegen::sdk_files::{self, StringArg};

/// The case's words the stand-ins read and the objects the tests build.
const WORLD: u32 = 0x0300_0000;
const W_OPENS: u32 = WORLD;
const W_OPEN_LIMIT: u32 = WORLD + 4;
const W_FILE_DATA: u32 = WORLD + 8;
const W_FILE_SIZE: u32 = WORLD + 0xc;
const W_FILE_ROOM: u32 = WORLD + 0x10;
const W_LOADED: u32 = WORLD + 0x14;
const W_FINDER: u32 = WORLD + 0x18;
const W_GROUPS: u32 = WORLD + 0x1c;
const W_MODEL: u32 = WORLD + 0x20;
const W_SEED: u32 = WORLD + 0x24;
const W_TIME: u32 = WORLD + 0x28;
const W_STRAYS: u32 = WORLD + 0x2c;
const STREAM_VTABLE: u32 = WORLD + 0x100;
const CUSTOM_VTABLE: u32 = WORLD + 0x180;
const TABLE: u32 = WORLD + 0x200;
const OUT_A: u32 = WORLD + 0x220;
const OUT_B: u32 = WORLD + 0x224;
const MAP: u32 = WORLD + 0x240;
const OBJECT: u32 = WORLD + 0x1000;
const STRING_A: u32 = WORLD + 0x1100;
const STRING_B: u32 = WORLD + 0x1140;
const STRING_C: u32 = WORLD + 0x1180;
const STRING_D: u32 = WORLD + 0x11c0;
const VEC_A: u32 = WORLD + 0x1200;
const VEC_B: u32 = WORLD + 0x1240;
const LINEAR: u32 = WORLD + 0x1300;
const GROUPS: u32 = WORLD + 0x1400;
const MESH: u32 = WORLD + 0x2000;
const SOURCE: u32 = WORLD + 0x2200;
const BUFFER: u32 = WORLD + 0x4000;

/// The stand-ins at addresses of their own: a stream's delete, read function, seek and 16-bit read,
/// and the other binary file's read and write.
const STREAM_DELETE: u32 = 0x0310_0000;
const STREAM_READ: u32 = 0x0310_0010;
const STREAM_SEEK: u32 = 0x0310_0020;
const STREAM_SHORTS: u32 = 0x0310_0030;
const CUSTOM_READ: u32 = 0x0310_0040;
const CUSTOM_WRITE: u32 = 0x0310_0050;

/// The exe's words.
const NPOS: u32 = 0x0101_73f0;
const LAST_ERROR: u32 = 0x011f_6c88;
const LAST_ERROR_MESSAGE: u32 = 0x011f_6c8c;
const SEEDED: u32 = 0x011f_6c78;
const LOADED_FILE_MAP: u32 = 0x011c_3b3c;
const FUT_VTABLE: u32 = 0x010a_2c20;
const BS_VTABLE: u32 = 0x010a_2c38;

/// The exe's texts the module reads.
const TEXTS: &[(u32, &[u8])] = &[
    (0x0106_e79c, b"rb"),
    (0x0106_e798, b"wb"),
    (0x010a_2dd8, b"r+b"),
    (0x010a_2ddc, b"a+b"),
    (0x0108_2cb8, b"r"),
    (0x010a_2c10, b"FRCTL001"),
    (0x010a_2d24, b"FREGM002"),
    (0x010a_2d3c, b"FREGT003"),
    (0x010a_2d54, b"FRTRI003"),
    (0x010a_2d60, b"Invalid morph data during TRI file save."),
    (0x0101_3444, b"\\"),
    (0x0106_3cbc, b"/"),
    (0x0106_3a14, b":"),
    (0x0104_4c28, b"."),
    (0x010a_2f88, b"\\/"),
    (0x0102_0764, b"%d"),
    (0x0104_df70, b" : "),
    (0x010a_2f3c, b"FUT System"),
    (0x0104_df38, b"Error"),
    (0x010a_2f30, b"No errors"),
    (0x010a_2f20, b"File corrupt"),
    (0x010a_2f08, b"File of incorrect type"),
    (0x010a_2ef8, b"File not found"),
    (0x010a_2ee4, b"File not readable"),
    (0x010a_2ed0, b"File not writeable"),
    (0x010a_2ebc, b"File write error"),
    (0x010a_2eac, b"File seek error"),
    (0x010a_2e90, b"OpenGL initialization error"),
    (0x010a_2e70, b"Cannot load incompatible model"),
    (0x010a_2e60, b"Out of memory"),
    (0x010a_2e34, b"Dimension of the image is not power of 2"),
    (0x010a_2e20, b"Undocumented error"),
];

/// The exe's `double` constants the module reads.
const DOUBLES: &[(u32, f64)] = &[
    (0x0102_9790, 32767.0),
    (0x0101_1588, 0.5),
    (0x0103_1140, 32768.0),
    (0x0101_1590, 2.0),
    (0x0101_a6b0, -1.0),
    (0x0106_d4c8, -2.0),
    (0x0109_4ba8, -2_147_483_648.0),
    (0x010a_2f90, 2_147_483_647.0),
];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ret_f64(st0: f64) -> Ret {
    Ret {
        st0,
        ..Ret::default()
    }
}

/// A `double` from two argument words, low first.
fn f64_of(words: &[u32]) -> f64 {
    f64::from_bits(u64::from(words[0]) | (u64::from(words[1]) << 32))
}

fn le(words: &[u32]) -> Vec<u8> {
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

fn copy(e: &mut Engine, to: u32, from: u32, n: u32) {
    if n == 0 {
        return;
    }
    let mut bytes = vec![0u8; n as usize];
    e.mem.read(from, &mut bytes);
    e.mem.write(to, &bytes);
}

fn bytes_at(e: &Engine, at: u32, n: u32) -> Vec<u8> {
    let mut bytes = vec![0u8; n.min(0x1000) as usize];
    if !bytes.is_empty() {
        e.mem.read(at, &mut bytes);
    }
    bytes
}

// ---- The library's strings ----

fn chars(e: &Engine, string: u32) -> u32 {
    if e.mem.u32(string + 0x18) < 0x10 {
        string + 4
    } else {
        e.mem.u32(string + 4)
    }
}

fn text(e: &Engine, string: u32) -> Vec<u8> {
    let length = e.mem.u32(string + 0x14);
    bytes_at(e, chars(e, string), length)
}

fn set_text(e: &mut Engine, string: u32, bytes: &[u8]) {
    let n = bytes.len() as u32;
    let at = if n < 0x10 {
        e.mem.set_u32(string + 0x18, 0xf);
        string + 4
    } else {
        let at = e.mem.alloc(n + 1);
        e.mem.set_u32(string + 4, at);
        e.mem.set_u32(string + 0x18, n);
        at
    };
    if n != 0 {
        e.mem.write(at, bytes);
    }
    e.mem.set_u8(at + n, 0);
    e.mem.set_u32(string + 0x14, n);
}

/// `count` bytes from `position`, both cut to the text.
fn part(text: &[u8], position: u32, count: u32) -> Vec<u8> {
    let from = (position as usize).min(text.len());
    let n = (count as usize).min(text.len() - from);
    text[from..from + n].to_vec()
}

fn rfind(text: &[u8], needle: &[u8], position: u32) -> u32 {
    if needle.len() > text.len() {
        return u32::MAX;
    }
    let start = (position as usize).min(text.len() - needle.len());
    (0..=start)
        .rev()
        .find(|&i| text[i..i + needle.len()] == *needle)
        .map_or(u32::MAX, |i| i as u32)
}

/// A string's seven by-value words, its text placed in a block of its own.
fn string_arg(e: &mut Engine, bytes: &[u8]) -> Vec<u32> {
    let string = e.mem.alloc(0x1c);
    set_text(e, string, bytes);
    (0..7).map(|i| e.mem.u32(string + 4 * i)).collect()
}

fn letters(n: u32) -> Vec<u8> {
    (0..n).map(|i| b'a' + (i % 26) as u8).collect()
}

// ---- Vectors ----

fn set_vector(e: &mut Engine, vector: u32, first: u32, bytes: u32) {
    e.mem.set_u32(vector + 0xc, first);
    e.mem.set_u32(vector + 0x10, first + bytes);
    e.mem.set_u32(vector + 0x14, first + bytes);
}

fn proxy(e: &mut Engine, vector: u32) {
    let proxy = e.mem.alloc(8);
    e.mem.set_u32(proxy, vector);
    e.mem.set_u32(vector, proxy);
    e.mem.set_u32(vector + 4, 0);
    e.mem.set_u32(vector + 8, 0);
}

/// A vector holding `bytes`.
fn vector(e: &mut Engine, vector: u32, bytes: &[u8]) {
    proxy(e, vector);
    if bytes.is_empty() {
        set_vector(e, vector, 0, 0);
        return;
    }
    let first = e.mem.alloc(bytes.len() as u32);
    e.mem.write(first, bytes);
    set_vector(e, vector, first, bytes.len() as u32);
}

/// A destructor stand-in's look at the vector at `vector` it is given: when its proxy names another
/// vector (a copy of the one the proxy was made for), the strays word counts it, and that word
/// compares. So a destructor handed a copy of a value instead of the value itself shows.
fn check_owner(e: &mut Engine, vector: u32) {
    let proxy = e.mem.u32(vector);
    if proxy != 0 && e.mem.u32(proxy) != vector {
        let strays = e.mem.u32(W_STRAYS);
        e.mem.set_u32(W_STRAYS, strays + 1);
    }
}

/// A vector resized to `count` elements of `size` bytes, the new ones `value`.
fn resize(e: &mut Engine, vector: u32, count: u32, size: u32, value: &[u8]) {
    if e.mem.u32(vector) == 0 {
        proxy(e, vector);
    }
    let first = e.mem.u32(vector + 0xc);
    let old = e.mem.u32(vector + 0x10).wrapping_sub(first) / size;
    if old == count {
        return;
    }
    let bytes = count * size;
    let new = if bytes == 0 { 0 } else { e.mem.alloc(bytes) };
    copy(e, new, first, old.min(count) * size);
    for i in old.min(count)..count {
        e.mem.write(new + i * size, value);
    }
    set_vector(e, vector, new, bytes);
}

/// `value` appended to a vector.
fn append(e: &mut Engine, vector: u32, value: &[u8]) {
    if e.mem.u32(vector) == 0 {
        proxy(e, vector);
    }
    let first = e.mem.u32(vector + 0xc);
    let used = e.mem.u32(vector + 0x10).wrapping_sub(first);
    let n = value.len() as u32;
    let new = e.mem.alloc(used + n);
    copy(e, new, first, used);
    e.mem.write(new + used, value);
    set_vector(e, vector, new, used + n);
}

fn clear(e: &mut Engine, vector: u32) {
    let first = e.mem.u32(vector + 0xc);
    e.mem.set_u32(vector + 0x10, first);
}

/// An element with an empty string `string` bytes in.
fn with_empty_string(size: u32, string: u32) -> Vec<u8> {
    let mut value = vec![0u8; size as usize];
    value[(string + 0x18) as usize] = 0xf;
    value
}

// ---- Files ----

/// The one in-memory file `fopen` opens: `opens` opens succeed, then none.
fn file_content(e: &mut Engine, opens: u32, content: &[u8], room: u32) {
    let size = content.len() as u32;
    let data = e.mem.alloc(size.max(room).max(4));
    if size != 0 {
        e.mem.write(data, content);
    }
    e.mem.set_u32(W_FILE_DATA, data);
    e.mem.set_u32(W_FILE_SIZE, size);
    e.mem.set_u32(W_FILE_ROOM, room);
    e.mem.set_u32(W_OPEN_LIMIT, opens);
    e.mem.set_u32(W_OPENS, 0);
}

/// A `FILE` over the in-memory file: its data, size, position and room.
fn c_file(e: &mut Engine) -> u32 {
    let file = e.mem.alloc(0x10);
    let data = e.mem.u32(W_FILE_DATA);
    let size = e.mem.u32(W_FILE_SIZE);
    let room = e.mem.u32(W_FILE_ROOM);
    e.mem.set_u32(file, data);
    e.mem.set_u32(file + 4, size);
    e.mem.set_u32(file + 8, 0);
    e.mem.set_u32(file + 0xc, room);
    file
}

/// A game file: its vtable, position (+4), read function (+8) and its bytes (+0x20, +0x24).
fn stream(e: &mut Engine, bytes: &[u8]) -> u32 {
    let stream = e.mem.alloc(0x30);
    e.mem.zero(stream, 0x30);
    e.mem.set_u32(stream, STREAM_VTABLE);
    e.mem.set_u32(stream + 8, STREAM_READ);
    let data = e.mem.alloc((bytes.len() as u32).max(4));
    if !bytes.is_empty() {
        e.mem.write(data, bytes);
    }
    e.mem.set_u32(stream + 0x20, data);
    e.mem.set_u32(stream + 0x24, bytes.len() as u32);
    stream
}

/// Up to `bytes` of the stream from its position copied to `buffer`; how many.
fn stream_take(e: &mut Engine, stream: u32, buffer: u32, bytes: u32) -> u32 {
    let position = e.mem.u32(stream + 4);
    let n = bytes.min(e.mem.u32(stream + 0x24).saturating_sub(position));
    let from = e.mem.u32(stream + 0x20) + position;
    copy(e, buffer, from, n);
    n
}

/// A loaded file sharing `stream`: its references (+4), its file (+8) and its used byte (+0xd).
fn loaded_file(e: &mut Engine, stream: u32) -> u32 {
    let loaded = e.mem.alloc(0x10);
    e.mem.zero(loaded, 0x10);
    e.mem.set_u32(loaded + 8, stream);
    loaded
}

/// A binary file at `at` with the vtable and the id; no file open.
fn binary_file(e: &mut Engine, at: u32, vtable: u32, id: &[u8]) {
    e.mem.zero(at, 0x48);
    e.mem.set_u32(at, vtable);
    set_text(e, at + 4, b"");
    set_text(e, at + 0x20, id);
}

/// A header as a file might hold it: the id itself, a later version, another id, cut short.
fn header_variant(id: &[u8], k: u32) -> Vec<u8> {
    let mut header = id.to_vec();
    match k {
        1 => header[5] = b'3',
        2 => header = b"FRXXX003".to_vec(),
        3 => header.truncate(4),
        _ => header.extend_from_slice(b"rest"),
    }
    header
}

// ---- The world ----

fn world(e: &mut Engine) {
    e.map(0x0101_0000, 0xa_0000);
    e.map(0x011c_3000, 0x1000);
    e.map(0x011f_6000, 0x1000);
    e.map(WORLD, 0x1_0000);
    e.mem.set_u32(NPOS, u32::MAX);
    for (at, text) in TEXTS {
        e.mem.set_cstr(*at, text);
    }
    for (at, value) in DOUBLES {
        e.mem.set_f64(*at, *value);
    }
    let fut = [
        0x00aa_ab00,
        0x00ac_43b0,
        0x00ac_4910,
        0x00ac_5340,
        0x00ac_5370,
    ];
    for (i, slot) in (0u32..).zip(fut) {
        e.mem.set_u32(FUT_VTABLE + 4 * i, slot);
    }
    let bs = [
        0x00aa_ab90,
        0x00ac_43b0,
        0x00ac_4910,
        0x00ac_5340,
        0x00ac_5cf0,
        0x00ac_5540,
    ];
    for (i, slot) in (0u32..).zip(bs) {
        e.mem.set_u32(BS_VTABLE + 4 * i, slot);
    }
    e.mem.set_u32(STREAM_VTABLE, STREAM_DELETE);
    e.mem.set_u32(STREAM_VTABLE + 0x14, STREAM_SEEK);
    e.mem.set_u32(STREAM_VTABLE + 0x44, STREAM_SHORTS);
    e.mem.set_u32(CUSTOM_VTABLE, STREAM_DELETE);
    e.mem.set_u32(CUSTOM_VTABLE + 0xc, CUSTOM_WRITE);
    e.mem.set_u32(CUSTOM_VTABLE + 0x10, CUSTOM_READ);
    e.mem.set_u32(W_TIME, 0x5f00_1234);
    e.mem.set_u32(W_SEED, 1);
    for string in [STRING_A, STRING_B, STRING_C, STRING_D] {
        set_text(e, string, b"");
    }
    string_doubles(e);
    runtime_doubles(e);
    file_doubles(e);
    vector_doubles(e);
}

fn string_doubles(e: &mut Engine) {
    // `_Tidy`, from a C string, the copy, `assign(string, position, count)`,
    // `assign(chars, count)`, `erase`, `append(chars, count)`, `append(count, char)`, `rfind`,
    // `substr`, `compare`, `resize`, and `string + text`, `string + string`.
    e.register_double(0x0044_a730, |e, a| {
        set_text(e, a[0], b"");
        ret(a[0])
    });
    e.register_double(0x0044_a4c0, |e, a| {
        let t = e.mem.cstr(a[1]);
        set_text(e, a[0], &t);
        ret(a[0])
    });
    e.register_double(0x0044_a500, |e, a| {
        let t = text(e, a[1]);
        set_text(e, a[0], &t);
        ret(a[0])
    });
    e.register_double(0x0044_a580, |e, a| {
        let t = part(&text(e, a[1]), a[2], a[3]);
        set_text(e, a[0], &t);
        ret(a[0])
    });
    e.register_double(0x0044_a7f0, |e, a| {
        let t = bytes_at(e, a[1], a[2]);
        set_text(e, a[0], &t);
        ret(a[0])
    });
    e.register_double(0x0044_a690, |e, a| {
        let mut t = text(e, a[0]);
        let from = (a[1] as usize).min(t.len());
        let n = (a[2] as usize).min(t.len() - from);
        t.drain(from..from + n);
        set_text(e, a[0], &t);
        ret(a[0])
    });
    e.register_double(0x00a0_c430, |e, a| {
        let mut t = text(e, a[0]);
        t.extend(bytes_at(e, a[1], a[2]));
        set_text(e, a[0], &t);
        ret(a[0])
    });
    e.register_double(0x00aa_deb0, |e, a| {
        let mut t = text(e, a[0]);
        let n = t.len() + a[1].min(0x100) as usize;
        t.resize(n, a[2] as u8);
        set_text(e, a[0], &t);
        ret(a[0])
    });
    e.register_double(0x00a0_c300, |e, a| {
        let needle = bytes_at(e, a[1], a[3]);
        ret(rfind(&text(e, a[0]), &needle, a[2]))
    });
    e.register_double(0x007a_b000, |e, a| {
        let t = part(&text(e, a[0]), a[2], a[3]);
        set_text(e, a[1], &t);
        ret(a[1])
    });
    e.register_double(0x00ac_6100, |e, a| {
        let own = part(&text(e, a[0]), a[1], a[2]);
        let other = bytes_at(e, a[3], a[4]);
        ret(match own.cmp(&other) {
            std::cmp::Ordering::Less => u32::MAX,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => 1,
        })
    });
    e.register_double(0x00ab_a370, |e, a| {
        let mut t = text(e, a[0]);
        t.resize(a[1].min(0x100) as usize, a[2] as u8);
        set_text(e, a[0], &t);
        ret(0)
    });
    e.register_double(0x00ad_4210, |e, a| {
        let mut t = text(e, a[1]);
        t.extend(e.mem.cstr(a[2]));
        set_text(e, a[0], &t);
        ret(a[0])
    });
    e.register_double(0x00ad_42e0, |e, a| {
        let mut t = text(e, a[1]);
        t.extend(text(e, a[2]));
        set_text(e, a[0], &t);
        ret(a[0])
    });
}

fn runtime_doubles(e: &mut Engine) {
    // `_invalid_parameter_noinfo`, `strlen`, `memcpy`, `memset`, `memmove_s`, `strchr`, `strpbrk`,
    // `sprintf("%d")`, `_ftol2`, `_exit`, `_time64`, `srand`, `rand`, `_fabs`, `log`, `sqrt`,
    // `floor`.
    e.register_double(0x00ec_7c56, |_, _| ret(0));
    e.register_double(0x00ec_6130, |e, a| ret(e.mem.cstr(a[0]).len() as u32));
    e.register_double(0x00ec_44d0, |e, a| {
        copy(e, a[0], a[1], a[2]);
        ret(a[0])
    });
    e.register_double(0x00ec_61c0, |e, a| {
        if a[2] != 0 {
            e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
        }
        ret(a[0])
    });
    e.register_double(0x00ec_7ce3, |e, a| {
        copy(e, a[0], a[2], a[3]);
        ret(0)
    });
    e.register_double(0x00ec_7690, |e, a| {
        let t = e.mem.cstr(a[0]);
        let c = a[1] as u8;
        if c == 0 {
            return ret(a[0] + t.len() as u32);
        }
        ret(t
            .iter()
            .position(|&b| b == c)
            .map_or(0, |i| a[0] + i as u32))
    });
    e.register_double(0x00ec_bf20, |e, a| {
        let t = e.mem.cstr(a[0]);
        let set = e.mem.cstr(a[1]);
        ret(t
            .iter()
            .position(|b| set.contains(b))
            .map_or(0, |i| a[0] + i as u32))
    });
    e.register_double(0x00ec_623a, |e, a| {
        let number = (a[2] as i32).to_string();
        e.mem.set_cstr(a[0], number.as_bytes());
        ret(number.len() as u32)
    });
    e.register_double(0x00ec_62c0, |_, a| ret(fistp_chop64(f64_of(a)) as u32));
    e.register_double(0x00ec_cec5, |_, _| ret(0));
    e.register_double(0x00ec_adda, |e, _| ret(e.mem.u32(W_TIME)));
    e.register_double(0x00ec_ada6, |e, a| {
        e.mem.set_u32(W_SEED, a[0]);
        ret(0)
    });
    e.register_double(0x00ec_adb8, |e, _| {
        let seed = e
            .mem
            .u32(W_SEED)
            .wrapping_mul(214_013)
            .wrapping_add(2_531_011);
        e.mem.set_u32(W_SEED, seed);
        ret((seed >> 16) & 0x7fff)
    });
    e.register_double(0x00ec_6cde, |_, a| ret_f64(f64_of(a).abs()));
    e.register_double(0x00ec_a920, |_, a| ret_f64(f64_of(a).ln()));
    e.register_double(0x00ec_6054, |_, a| ret_f64(f64_of(a).sqrt()));
    e.register_double(0x00ec_6940, |_, a| ret_f64(f64_of(a).floor()));
    // The C runtime's vector destructor iterator: byte vectors (`0065f060`) are checked.
    e.register_double(0x00ec_5fce, |e, a| {
        if a[3] == 0x0065_f060 {
            for k in 0..a[2] {
                check_owner(e, a[0] + k * a[1]);
            }
        }
        ret(0)
    });
    // The memory manager's allocate and free; `fr2Assert`'s printer.
    e.register_double(0x00aa_3e40, |e, a| ret(e.mem.alloc(a[1].max(4))));
    e.register_double(0x00aa_4060, |_, _| ret(0));
    e.register_double(0x005b_5e40, |_, _| ret(0));
}

fn file_doubles(e: &mut Engine) {
    // `fopen`, `fclose`, `fread`, `fwrite`, `fseek` over the in-memory file.
    e.register_double(0x00ec_9a47, |e, _| {
        let n = e.mem.u32(W_OPENS);
        e.mem.set_u32(W_OPENS, n + 1);
        if n >= e.mem.u32(W_OPEN_LIMIT) {
            return ret(0);
        }
        ret(c_file(e))
    });
    e.register_double(0x00ec_9907, |_, _| ret(0));
    e.register_double(0x00ec_b3a8, |e, a| {
        let (buffer, size, count, file) = (a[0], a[1], a[2], a[3]);
        if size == 0 || count == 0 {
            return ret(0);
        }
        let position = e.mem.u32(file + 8);
        let left = e.mem.u32(file + 4).saturating_sub(position);
        let n = count.min(left / size);
        let from = e.mem.u32(file) + position;
        copy(e, buffer, from, n * size);
        e.mem.set_u32(file + 8, position + n * size);
        ret(n)
    });
    e.register_double(0x00ec_b086, |e, a| {
        let (buffer, size, count, file) = (a[0], a[1], a[2], a[3]);
        if size == 0 || count == 0 {
            return ret(0);
        }
        let position = e.mem.u32(file + 8);
        let left = e.mem.u32(file + 0xc).saturating_sub(position);
        let n = count.min(left / size);
        let to = e.mem.u32(file) + position;
        copy(e, to, buffer, n * size);
        e.mem.set_u32(file + 8, position + n * size);
        let size_now = e.mem.u32(file + 4).max(position + n * size);
        e.mem.set_u32(file + 4, size_now);
        ret(n)
    });
    e.register_double(0x00ec_b65a, |e, a| {
        if a[1] > e.mem.u32(a[0] + 4) {
            return ret(u32::MAX);
        }
        e.mem.set_u32(a[0] + 8, a[1]);
        ret(0)
    });
    // The loaded files' lookup, reference and release; the file finder.
    e.register_double(0x0044_83a0, |e, _| ret(e.mem.u32(W_LOADED)));
    e.register_double(0x0044_b0f0, |e, a| {
        let n = e.mem.u32(a[0] + 4);
        e.mem.set_u32(a[0] + 4, n.wrapping_add(1));
        ret(0)
    });
    e.register_double(0x0044_b180, |e, a| {
        let n = e.mem.u32(a[0] + 4);
        e.mem.set_u32(a[0] + 4, n.wrapping_sub(1));
        ret(0)
    });
    e.register_double(0x00af_df20, |e, _| ret(e.mem.u32(W_FINDER)));
    // The game file's delete, read function, seek and 16-bit read.
    e.register_double(STREAM_DELETE, |_, a| ret(a[0]));
    e.register_double(STREAM_READ, |e, a| ret(stream_take(e, a[0], a[1], a[2])));
    e.register_double(STREAM_SEEK, |e, a| {
        e.mem.set_u32(a[0] + 4, a[1]);
        ret(0)
    });
    e.register_double(STREAM_SHORTS, |e, a| ret(stream_take(e, a[0], a[1], a[2])));
    // The other binary file: reads its stream (+0x40) itself, writes always work.
    e.register_double(CUSTOM_READ, |e, a| {
        let stream = e.mem.u32(a[0] + 0x40);
        let bytes = a[2].wrapping_mul(a[3]);
        let n = stream_take(e, stream, a[1], bytes);
        let position = e.mem.u32(stream + 4);
        e.mem.set_u32(stream + 4, position + n);
        ret(u32::from(n == bytes))
    });
    e.register_double(CUSTOM_WRITE, |_, _| ret(1));
    // The control groups' reader.
    e.register_double(0x00aa_af10, |e, _| ret(e.mem.u32(W_GROUPS)));
}

fn vector_doubles(e: &mut Engine) {
    // The byte vector's construct-n, `_Tidy`, proxy free; the vector base; `_Buy`.
    e.register_double(0x00ab_a0d0, |e, a| {
        proxy(e, a[0]);
        let first = if a[1] == 0 {
            0
        } else {
            let first = e.mem.alloc(a[1]);
            e.mem.zero(first, a[1]);
            first
        };
        set_vector(e, a[0], first, a[1]);
        ret(a[0])
    });
    e.register_double(0x00ab_c0a0, |e, a| {
        set_vector(e, a[0], 0, 0);
        ret(0)
    });
    e.register_double(0x00ab_c120, |_, _| ret(0));
    for base in [0x00ad_33c0, 0x0065_c630, 0x00ab_a4f0] {
        e.register_double(base, |e, a| {
            proxy(e, a[0]);
            set_vector(e, a[0], 0, 0);
            ret(a[0])
        });
    }
    e.register_double(0x00ac_03a0, |e, a| {
        if a[1] == 0 {
            return ret(0);
        }
        let first = e.mem.alloc(a[1]);
        e.mem.set_u32(a[0] + 0xc, first);
        e.mem.set_u32(a[0] + 0x10, first);
        e.mem.set_u32(a[0] + 0x14, first + a[1]);
        ret(1)
    });
    // The resizes with a value in words: 12, 16, 8, 4 and 0x2c bytes.
    for (at, size, words) in [
        (0x00ab_a7b0, 12, 3),
        (0x00ab_aaa0, 16, 4),
        (0x00ab_ad80, 8, 2),
        (0x00ab_a5d0, 4, 1),
        (0x00ab_b3c0, 0x2c, 11),
        (0x0060_b410, 4, 1),
    ] {
        e.register_double(at, move |e, a| {
            let value = le(&a[2..2 + words]);
            resize(e, a[0], a[1], size, &value);
            ret(0)
        });
    }
    // The resizes with a default element: 0x20 (a word, a string), the controls (0x3c, the label
    // at +0x20), the morphs (0x1c); the 6-byte and byte vectors' with a value.
    e.register_double(0x00ab_9eb0, |e, a| {
        resize(e, a[0], a[1], 0x20, &with_empty_string(0x20, 4));
        ret(0)
    });
    e.register_double(0x00aa_dde0, |e, a| {
        resize(e, a[0], a[1], 0x3c, &with_empty_string(0x3c, 0x20));
        ret(0)
    });
    e.register_double(0x00ab_0a30, |e, a| {
        resize(e, a[0], a[1], 0x1c, &[0; 0x1c]);
        ret(0)
    });
    e.register_double(0x00ab_0b60, |e, a| {
        let value = le(&a[2..4]);
        resize(e, a[0], a[1], 6, &value[..6]);
        ret(0)
    });
    e.register_double(0x00ab_2f50, |e, a| {
        resize(e, a[0], a[1], 1, &[a[2] as u8]);
        ret(0)
    });
    // The clears (the texture morphs' leaves its morphs: the vectors hold the count the resize
    // asks for), the 12-byte `push_back`, the element addresses.
    for at in [0x00ab_9cd0, 0x00ab_9dc0, 0x0065_cd70, 0x00ac_ae90] {
        e.register_double(at, |e, a| {
            clear(e, a[0]);
            ret(0)
        });
    }
    e.register_double(0x0065_cef0, |_, _| ret(0));
    e.register_double(0x00ab_9bc0, |e, a| {
        let value = bytes_at(e, a[1], 12);
        append(e, a[0], &value);
        ret(0)
    });
    e.register_double(0x00ac_ad60, |e, a| {
        let value = [e.mem.u8(a[1])];
        append(e, a[0], &value);
        ret(0)
    });
    e.register_double(0x0065_78b0, |e, a| ret(e.mem.u32(a[0] + 0xc) + 4 * a[1]));
    e.register_double(0x0065_cc70, |e, a| ret(e.mem.u32(a[0] + 0xc) + a[1]));
    e.register_double(0x00ac_ad30, |e, a| ret(e.mem.u32(a[0] + 0xc) + a[1]));
    e.register_double(0x0060_b370, |e, a| {
        let at = e.mem.u32(a[0] + 0xc) + 4 * a[2];
        e.mem.set_u32(a[1], at);
        ret(a[1])
    });
    // The element iterators: made, compared, dereferenced, stepped.
    e.register_double(0x00ab_beb0, |e, a| {
        e.mem.set_u32(a[0], a[2]);
        e.mem.set_u32(a[0] + 4, a[1]);
        ret(a[0])
    });
    e.register_double(0x00ab_bf00, |e, a| {
        ret(u32::from(e.mem.u32(a[0] + 4) == e.mem.u32(a[1] + 4)))
    });
    e.register_double(0x00ab_bf50, |e, a| ret(e.mem.u32(a[0] + 4)));
    for (at, size) in [
        (0x00ab_9f10, 0x20),
        (0x00ab_9f80, 0x2c),
        (0x00ab_9ff0, 0x34),
        (0x00ab_a060, 0x38),
    ] {
        e.register_double(at, move |e, a| {
            let pointer = e.mem.u32(a[0] + 4);
            e.mem.set_u32(a[0] + 4, pointer + size);
            ret(a[0])
        });
    }
    // The model vertex count; the 0x34- and 0x38-byte elements' destructors (their vectors at
    // +0x1c and +0x20 checked); the texture morph's constructor (its three byte vectors from +0x10
    // with proxies).
    e.register_double(0x0065_a5a0, |e, _| ret(e.mem.u32(W_MODEL)));
    e.register_double(0x0065_ed70, |e, a| {
        check_owner(e, a[0] + 0x1c);
        ret(0)
    });
    e.register_double(0x0065_edd0, |e, a| {
        check_owner(e, a[0] + 0x20);
        ret(0)
    });
    e.register_double(0x00ab_2e40, |e, a| {
        e.mem.zero(a[0], 0x58);
        for k in 0..3 {
            let plane = a[0] + 0x10 + 0x18 * k;
            proxy(e, plane);
            set_vector(e, plane, 0, 0);
        }
        ret(a[0])
    });
}

/// A setup on the world.
fn on_world(
    f: impl Fn(&mut Engine, &Case) -> Vec<u32> + 'static,
) -> impl Fn(&mut Engine, &Case) -> Vec<u32> + 'static {
    move |e: &mut Engine, case: &Case| {
        world(e);
        f(e, case)
    }
}

/// The comparison: the face family not named, so every call into it goes by address on both
/// sides, its words compared.
trait Common {
    fn common(self) -> Diff;
}

impl Common for Diff {
    fn common(self) -> Diff {
        let members: Vec<u32> = (facegen::FACEGEN.funcs)().iter().map(|f| f.0).collect();
        self.goes_by_address(&members).max_cases(96)
    }
}

// ---- fr2Assert, fr2Error and the last error ----

#[test]
fn facegen_files_fr2_assert() {
    Diff::new(entry!(0x00aa_fb90, sdk_files::fr2_assert(u32, u32)))
        .common()
        .inputs(&[Input::Of(&[0x010a_2d98, 0]), Input::Of(&[0x22, 0])])
        .setup(on_world(|_, case| case.words()))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_fr2_error() {
    Diff::new(entry!(0x00aa_fbb0, sdk_files::fr2_error(u32, u32, u32)))
        .common()
        .inputs(&[
            Input::Of(&[0x010a_2f3c, 0]),
            Input::Of(&[0, 7]),
            Input::Of(&[0x0104_df38, 0]),
        ])
        .setup(on_world(|_, case| case.words()))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_set_last_error() {
    Diff::new(entry!(
        0x00ac_6430,
        sdk_files::fut_set_last_error(u32, StringArg)
    ))
    .common()
    .inputs(&[
        Input::Of(&[1, 4]),
        Input::Of(&[0, 2]),
        Input::Of(&[0, 5, 0x20, 0xff, 0x100, 0x120]),
    ])
    .setup(on_world(|e, case| {
        e.mem.set_u32(LAST_ERROR, case.word(1));
        let mut words = vec![case.word(0)];
        words.extend(string_arg(e, &letters(case.word(2))));
        words
    }))
    .run()
    .assert_same();
}

/// The last error as the case says: its code and whether it has a message.
fn last_error(e: &mut Engine, code: u32, message: u32) {
    e.mem.set_u32(LAST_ERROR, code);
    let text: &[u8] = if message != 0 { b"head.egm" } else { b"" };
    e.mem.set_cstr(LAST_ERROR_MESSAGE, text);
}

#[test]
fn facegen_files_last_error_into_string() {
    Diff::new(entry!(0x00ac_6510, sdk_files::fn_00ac6510(u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 3]), Input::Flag])
        .setup(on_world(|e, case| {
            last_error(e, case.word(0), case.word(1));
            set_text(e, STRING_A, b"old");
            vec![STRING_A]
        }))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_last_error_message() {
    Diff::new(entry!(
        0x00ac_6540,
        sdk_files::fut_get_last_error_message(u32) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 4, 11, 12, 13, 40]), Input::Flag])
    .setup(on_world(|e, case| {
        last_error(e, case.word(0), case.word(1));
        set_text(e, STRING_A, &letters(20));
        vec![STRING_A]
    }))
    .run()
    .assert_same();
}

#[test]
fn facegen_files_clear_last_error() {
    Diff::new(entry!(0x00ac_6830, sdk_files::fn_00ac6830()))
        .common()
        .inputs(&[Input::Of(&[0, 5]), Input::Flag])
        .setup(on_world(|e, case| {
            last_error(e, case.word(0), case.word(1));
            vec![]
        }))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_print_last_error() {
    Diff::new(entry!(0x00ac_6850, sdk_files::fut_print_last_error()))
        .common()
        .inputs(&[Input::Of(&[0, 5]), Input::Flag])
        .setup(on_world(|e, case| {
            last_error(e, case.word(0), case.word(1));
            vec![]
        }))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_has_last_error() {
    Diff::new(entry!(0x00ac_63f0, sdk_files::has_last_error() -> bool))
        .common()
        .inputs(&[Input::Of(&[0, 3, 0x100])])
        .setup(on_world(|e, case| {
            e.mem.set_u32(LAST_ERROR, case.word(0));
            vec![]
        }))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_set_last_error_code() {
    Diff::new(entry!(0x00ac_6410, sdk_files::set_last_error_code(u32)))
        .common()
        .inputs(&[Input::Of(&[0, 3]), Input::Of(&[0, 7])])
        .setup(on_world(|e, case| {
            last_error(e, case.word(0), 1);
            vec![case.word(1)]
        }))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_exit_on_error() {
    Diff::new(entry!(0x00ac_68e0, sdk_files::exit_on_error()))
        .common()
        .inputs(&[Input::Of(&[0, 3]), Input::Flag])
        .setup(on_world(|e, case| {
            last_error(e, case.word(0), case.word(1));
            vec![]
        }))
        .run()
        .assert_same();
}

// ---- FutBinaryFileC ----

/// An id of `n` characters: `"FREGM002"` cut or lengthened.
fn id_of(n: u32) -> Vec<u8> {
    let mut id = b"FREGM002".to_vec();
    id.resize(n as usize, b'x');
    id
}

#[test]
fn facegen_files_fut_construct() {
    Diff::new(entry!(
        0x00ac_3df0,
        sdk_files::fut_construct(Ptr, StringArg) -> Ptr
    ))
    .common()
    .inputs(&[Input::Of(&[8, 3, 4, 5, 20])])
    .setup(on_world(|e, case| {
        let mut words = vec![OBJECT];
        words.extend(string_arg(e, &id_of(case.word(0))));
        words
    }))
    .run()
    .assert_same();
}

#[test]
fn facegen_files_fut_set_id() {
    Diff::new(entry!(0x00ac_3f40, sdk_files::fut_set_id(Ptr, u32)))
        .common()
        .inputs(&[Input::Of(&[8, 3, 20]), Input::Flag])
        .setup(on_world(|e, case| {
            binary_file(e, OBJECT, FUT_VTABLE, b"FRTRI003");
            if case.word(1) == 1 {
                file_content(e, 0, b"", 0x10);
                let file = c_file(e);
                e.mem.set_u32(OBJECT + 0x3c, file);
            }
            set_text(e, STRING_A, &id_of(case.word(0)));
            vec![OBJECT, STRING_A]
        }))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_fut_check_file() {
    Diff::new(entry!(0x00ac_3fe0, sdk_files::fut_check_file(Ptr, u32) -> bool))
        .common()
        .inputs(&[Input::Of(&[1, 0]), Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(on_world(|e, case| {
            let id: &[u8] = if case.word(2) == 1 {
                b"FREGM302"
            } else {
                b"FREGM002"
            };
            binary_file(e, OBJECT, FUT_VTABLE, id);
            file_content(
                e,
                case.word(0),
                &header_variant(b"FREGM002", case.word(1)),
                0x40,
            );
            set_text(e, STRING_A, b"head.egm");
            vec![OBJECT, STRING_A]
        }))
        .run()
        .assert_same();
}

/// A `FutBinaryFileC` at `OBJECT` with a file open over the in-memory file (`open`), named.
fn open_fut(e: &mut Engine, open: u32, content: &[u8], room: u32) {
    binary_file(e, OBJECT, FUT_VTABLE, b"FRTRI003");
    set_text(e, OBJECT + 4, b"C:\\data\\face.tri");
    file_content(e, 0, content, room);
    if open == 1 {
        let file = c_file(e);
        e.mem.set_u32(OBJECT + 0x3c, file);
    }
}

#[test]
fn facegen_files_fut_close() {
    Diff::new(entry!(0x00ac_5430, sdk_files::fut_binary_file_c_close(Ptr)))
        .common()
        .inputs(&[Input::Flag])
        .setup(on_world(|e, case| {
            open_fut(e, case.word(0), b"", 0);
            vec![OBJECT]
        }))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_fut_write_header() {
    Diff::new(entry!(
        0x00ac_5220,
        sdk_files::fut_binary_file_c_write_header(Ptr, u32, u32, u32) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Of(&[0x100, 6]),
        Input::Of(&[1, 4]),
        Input::Of(&[0, 3]),
    ])
    .setup(on_world(|e, case| {
        open_fut(e, case.word(0), b"", case.word(1));
        e.mem.write(BUFFER, &letters(16));
        vec![OBJECT, BUFFER, case.word(2), case.word(3)]
    }))
    .run()
    .assert_same();
}

#[test]
fn facegen_files_fut_read_header() {
    Diff::new(entry!(
        0x00ac_52b0,
        sdk_files::fut_binary_file_c_read_header(Ptr, u32, u32, u32) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Of(&[0x40, 6]),
        Input::Of(&[1, 4]),
        Input::Of(&[0, 3]),
    ])
    .setup(on_world(|e, case| {
        open_fut(e, case.word(0), &letters(case.word(1)), 0);
        vec![OBJECT, BUFFER, case.word(2), case.word(3)]
    }))
    .run()
    .assert_same();
}

#[test]
fn facegen_files_fut_write() {
    Diff::new(entry!(
        0x00ac_5340,
        sdk_files::fut_binary_file_c_write(Ptr, u32, u32, u32) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Of(&[0x100, 6]),
        Input::Of(&[1, 4]),
        Input::Of(&[0, 3]),
    ])
    .setup(on_world(|e, case| {
        open_fut(e, case.word(0), b"", case.word(1));
        e.mem.write(BUFFER, &letters(16));
        vec![OBJECT, BUFFER, case.word(2), case.word(3)]
    }))
    .run()
    .assert_same();
}

#[test]
fn facegen_files_fut_read() {
    Diff::new(entry!(
        0x00ac_5370,
        sdk_files::fut_binary_file_c_read(Ptr, u32, u32, u32) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Of(&[0x40, 6]),
        Input::Of(&[1, 4]),
        Input::Of(&[0, 3]),
    ])
    .setup(on_world(|e, case| {
        open_fut(e, case.word(0), &letters(case.word(1)), 0);
        vec![OBJECT, BUFFER, case.word(2), case.word(3)]
    }))
    .run()
    .assert_same();
}

#[test]
fn facegen_files_fut_seek() {
    Diff::new(entry!(
        0x00ac_53a0,
        sdk_files::fut_binary_file_c_seek(Ptr, u32) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 4, 0x1000])])
    .setup(on_world(|e, case| {
        open_fut(e, case.word(0), &letters(0x10), 0);
        vec![OBJECT, case.word(1)]
    }))
    .run()
    .assert_same();
}

/// A `FutBinaryFileC` at `OBJECT` with the id (its version as the case says), maybe a file already
/// open, and the in-memory file holding a header variant; `opens` opens succeed.
fn fut_to_open(e: &mut Engine, opens: u32, header: u32, later_id: u32, open: u32) {
    let id: &[u8] = if later_id == 1 {
        b"FREGM302"
    } else {
        b"FREGM002"
    };
    binary_file(e, OBJECT, FUT_VTABLE, id);
    file_content(e, opens, &header_variant(b"FREGM002", header), 0x40);
    if open == 1 {
        let file = c_file(e);
        e.mem.set_u32(OBJECT + 0x3c, file);
    }
}

#[test]
fn facegen_files_fut_open_for_read() {
    Diff::new(entry!(
        0x00ac_43b0,
        sdk_files::fut_binary_file_c_open_for_read(Ptr, StringArg) -> bool
    ))
    .common()
    .inputs(&[
        Input::Of(&[1, 0]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
        Input::Flag,
    ])
    .setup(on_world(|e, case| {
        fut_to_open(e, case.word(0), case.word(1), case.word(2), case.word(3));
        let mut words = vec![OBJECT];
        words.extend(string_arg(e, b"C:\\data\\head.egm"));
        words
    }))
    .run()
    .assert_same();
}

#[test]
fn facegen_files_fut_open_for_overwrite() {
    Diff::new(entry!(
        0x00ac_4910,
        sdk_files::fut_binary_file_c_open_for_overwrite(Ptr, StringArg) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[1, 0]), Input::Of(&[0x100, 4]), Input::Flag])
    .setup(on_world(|e, case| {
        binary_file(e, OBJECT, FUT_VTABLE, b"FRTRI003");
        file_content(e, case.word(0), b"", case.word(1));
        if case.word(2) == 1 {
            let file = c_file(e);
            e.mem.set_u32(OBJECT + 0x3c, file);
        }
        let mut words = vec![OBJECT];
        words.extend(string_arg(e, b"face.tri"));
        words
    }))
    .run()
    .assert_same();
}

#[test]
fn facegen_files_fut_open_for_update() {
    Diff::new(entry!(
        0x00ac_4b00,
        sdk_files::fut_open_for_update(Ptr, u32) -> bool
    ))
    .common()
    .inputs(&[
        Input::Of(&[1, 0]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
        Input::Flag,
    ])
    .setup(on_world(|e, case| {
        fut_to_open(e, case.word(0), case.word(1), case.word(2), case.word(3));
        set_text(e, STRING_A, b"head.egm");
        vec![OBJECT, STRING_A]
    }))
    .run()
    .assert_same();
}

#[test]
fn facegen_files_fut_open_for_append() {
    Diff::new(entry!(
        0x00ac_4f00,
        sdk_files::fut_open_for_append(Ptr, u32) -> bool
    ))
    .common()
    .inputs(&[
        Input::Of(&[1, 0]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
        Input::Flag,
    ])
    .setup(on_world(|e, case| {
        fut_to_open(e, case.word(0), case.word(1), case.word(2), case.word(3));
        set_text(e, STRING_A, b"a much longer name.egm");
        vec![OBJECT, STRING_A]
    }))
    .run()
    .assert_same();
}

#[test]
fn facegen_files_close_file_holder() {
    Diff::new(entry!(0x00ac_5ed0, sdk_files::close_file_holder(Ptr)))
        .common()
        .inputs(&[Input::Flag])
        .setup(on_world(|e, case| {
            file_content(e, 0, b"", 0);
            let file = if case.word(0) == 1 { c_file(e) } else { 0 };
            e.mem.set_u32(OBJECT, file);
            vec![OBJECT]
        }))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_byte_vector_copy() {
    Diff::new(entry!(0x00ac_5f00, sdk_files::fn_00ac5f00(Ptr, Ptr) -> Ptr))
        .common()
        .inputs(&[Input::Of(&[0, 1, 9])])
        .setup(on_world(|e, case| {
            vector(e, VEC_B, &letters(case.word(0)));
            vec![VEC_A, VEC_B]
        }))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_byte_copy() {
    Diff::new(entry!(
        0x00ac_61c0,
        sdk_files::fn_00ac61c0(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 5])])
    .setup(on_world(|e, case| {
        e.mem.write(BUFFER, &letters(8));
        vec![
            VEC_A,
            BUFFER,
            VEC_A,
            BUFFER + case.word(0),
            BUFFER + 0x100,
            VEC_B,
        ]
    }))
    .run()
    .assert_same();
}

#[test]
fn facegen_files_fut_destruct() {
    Diff::new(entry!(0x00aa_aa80, sdk_files::fut_destruct(Ptr)))
        .common()
        .inputs(&[Input::Flag])
        .setup(on_world(|e, case| {
            open_fut(e, case.word(0), b"", 0);
            e.mem.set_u32(OBJECT, BS_VTABLE);
            vec![OBJECT]
        }))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_fut_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00aa_ab00,
        sdk_files::fut_binary_file_c_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(on_world(|e, case| {
        open_fut(e, case.word(1), b"", 0);
        vec![OBJECT, case.word(0)]
    }))
    .run()
    .assert_same();
}

// ---- BSFaceGenBinaryFile ----

/// A `BSFaceGenBinaryFile` at `OBJECT` (the vtable as given) with a game file over `content`
/// (`game`), shared through a loaded file (`loaded`), and maybe a C file open too.
fn game_file(e: &mut Engine, vtable: u32, game: u32, loaded: u32, content: &[u8]) {
    binary_file(e, OBJECT, vtable, b"FREGM002");
    set_text(e, OBJECT + 4, b"head.egm");
    if game == 1 {
        let stream = stream(e, content);
        e.mem.set_u32(OBJECT + 0x40, stream);
        if loaded == 1 {
            let shared = loaded_file(e, stream);
            e.mem.set_u32(OBJECT + 0x44, shared);
        }
    }
}

#[test]
fn facegen_files_bs_construct() {
    Diff::new(entry!(
        0x00ac_5490,
        sdk_files::bs_face_gen_binary_file_constructor(Ptr, StringArg) -> Ptr
    ))
    .common()
    .inputs(&[Input::Of(&[8, 3, 20])])
    .setup(on_world(|e, case| {
        let mut words = vec![OBJECT];
        words.extend(string_arg(e, &id_of(case.word(0))));
        words
    }))
    .run()
    .assert_same();
}

#[test]
fn facegen_files_bs_open_for_read() {
    Diff::new(entry!(
        0x00ac_5540,
        sdk_files::bs_face_gen_binary_file_open_for_read(Ptr, StringArg, u8) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Of(&[1, 0]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
        Input::Flag,
    ])
    .setup(on_world(|e, case| {
        let id: &[u8] = if case.word(5) == 1 {
            b"FREGM302"
        } else {
            b"FREGM002"
        };
        binary_file(e, OBJECT, BS_VTABLE, id);
        let content = header_variant(b"FREGM002", case.word(3));
        if case.word(0) == 1 {
            e.mem.set_u32(LOADED_FILE_MAP, MAP);
        }
        if case.word(1) == 1 {
            let shared = stream(e, &content);
            let loaded = loaded_file(e, shared);
            e.mem.set_u32(W_LOADED, loaded);
        }
        if case.word(2) == 1 {
            let found = stream(e, &content);
            e.mem.set_u32(W_FINDER, found);
        }
        let mut words = vec![OBJECT];
        words.extend(string_arg(e, b"meshes\\head.egm"));
        words.push(case.word(4));
        words
    }))
    .run()
    .assert_same();
}

#[test]
fn facegen_files_bs_close_game_file() {
    Diff::new(entry!(0x00ac_5c00, sdk_files::close_game_file_of(Ptr)))
        .common()
        .inputs(&[Input::Flag, Input::Flag])
        .setup(on_world(|e, case| {
            game_file(e, BS_VTABLE, case.word(0), case.word(1), b"FREGM002");
            vec![OBJECT]
        }))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_bs_read_shorts() {
    Diff::new(entry!(
        0x00ac_5c70,
        sdk_files::read_shorts(Ptr, u32, u32) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 2, 100])])
    .setup(on_world(|e, case| {
        game_file(e, BS_VTABLE, case.word(0), 0, &letters(0x40));
        vec![OBJECT, BUFFER, case.word(1)]
    }))
    .run()
    .assert_same();
}

#[test]
fn facegen_files_bs_read() {
    Diff::new(entry!(
        0x00ac_5cf0,
        sdk_files::bs_face_gen_binary_file_read(Ptr, u32, u32, u32) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Of(&[1, 2, 4, 8, 3, 0, 6]),
        Input::Of(&[0, 2, 50]),
    ])
    .setup(on_world(|e, case| {
        game_file(e, BS_VTABLE, case.word(0), 0, &letters(0x40));
        vec![OBJECT, BUFFER, case.word(1), case.word(2)]
    }))
    .run()
    .assert_same();
}

#[test]
fn facegen_files_bs_read_header() {
    Diff::new(entry!(
        0x00ac_5e00,
        sdk_files::bs_face_gen_binary_file_read_header(Ptr, u32, u32, u32) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Of(&[8, 0x100]),
        Input::Of(&[1, 0, 2]),
        Input::Flag,
        Input::Flag,
    ])
    .setup(on_world(|e, case| {
        let vtable = if case.word(3) == 1 {
            CUSTOM_VTABLE
        } else {
            BS_VTABLE
        };
        game_file(e, vtable, case.word(0), case.word(4), &letters(0x40));
        vec![OBJECT, BUFFER, case.word(1), case.word(2)]
    }))
    .run()
    .assert_same();
}

#[test]
fn facegen_files_bs_seek() {
    Diff::new(entry!(0x00ac_5e90, sdk_files::seek_game_file(Ptr, u32) -> bool))
        .common()
        .inputs(&[Input::Flag, Input::Of(&[0, 8])])
        .setup(on_world(|e, case| {
            game_file(e, BS_VTABLE, case.word(0), 0, &letters(0x10));
            vec![OBJECT, case.word(1)]
        }))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_bs_destruct() {
    Diff::new(entry!(0x00aa_ab30, sdk_files::bs_destruct(Ptr)))
        .common()
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(on_world(|e, case| {
            file_content(e, 0, b"", 0);
            game_file(e, FUT_VTABLE, case.word(0), case.word(1), b"FREGM002");
            if case.word(2) == 1 {
                let file = c_file(e);
                e.mem.set_u32(OBJECT + 0x3c, file);
            }
            vec![OBJECT]
        }))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_bs_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00aa_ab90,
        sdk_files::bs_face_gen_binary_file_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag, Input::Flag])
    .setup(on_world(|e, case| {
        game_file(e, BS_VTABLE, case.word(1), case.word(2), b"FREGM002");
        vec![OBJECT, case.word(0)]
    }))
    .run()
    .assert_same();
}

// ---- The empty header callbacks ----

#[test]
fn facegen_files_control_header_done() {
    Diff::new(entry!(0x00aa_a720, sdk_files::control_header_done(Ptr)))
        .common()
        .inputs(&[Input::Of(&[BUFFER, 0])])
        .setup(on_world(|_, case| case.words()))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_egm_header_done() {
    Diff::new(entry!(0x00aa_fbd0, sdk_files::egm_header_done(Ptr)))
        .common()
        .inputs(&[Input::Of(&[BUFFER, 0])])
        .setup(on_world(|_, case| case.words()))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_egt_header_done() {
    Diff::new(entry!(0x00ab_2630, sdk_files::egt_header_done(Ptr)))
        .common()
        .inputs(&[Input::Of(&[BUFFER, 0])])
        .setup(on_world(|_, case| case.words()))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_tri_header_done() {
    Diff::new(entry!(0x00ab_46e0, sdk_files::tri_header_done(Ptr)))
        .common()
        .inputs(&[Input::Of(&[BUFFER, 0])])
        .setup(on_world(|_, case| case.words()))
        .run()
        .assert_same();
}

// ---- The control file ----

/// The four groups of linear controls for the column table `[1, 2, 0, 1]`: one control with a
/// three-character label; one with two floats and no label; one with no floats and a two-character
/// label; two, with a one-character label and a 20-character one.
fn control_groups() -> Vec<u8> {
    let mut out = Vec::new();
    out.extend(le(&[1, 1.5f32.to_bits(), 3]));
    out.extend_from_slice(b"abc");
    out.extend(le(&[1, 0.25f32.to_bits(), (-2.0f32).to_bits(), 0]));
    out.extend(le(&[1, 2]));
    out.extend_from_slice(b"yz");
    out.extend(le(&[2, 3.0f32.to_bits(), 1]));
    out.extend_from_slice(b"x");
    out.extend(le(&[4.0f32.to_bits(), 20]));
    out.extend(letters(20));
    out
}

/// The control file: the id, the header (two words, the column table) and the groups.
fn control_file() -> Vec<u8> {
    let mut out = b"FRCTL001".to_vec();
    out.extend(le(&[0x11, 0x22, 1, 2, 0, 1]));
    out.extend(control_groups());
    out
}

#[test]
fn facegen_files_read_ctl_file() {
    Diff::new(entry!(
        0x00aa_a7d0,
        sdk_files::fan_read_ctl_file(u32, u32, u32, u32, u32, u32) -> bool
    ))
    .common()
    .inputs(&[
        Input::Of(&[1, 0]),
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
        Input::Flag,
    ])
    .setup(on_world(|e, case| {
        let content = control_file();
        let cuts = [
            content.len(),
            4,
            8 + 0x10,
            8 + 0x18 + 2,
            8 + 0x18 + 6,
            8 + 0x18 + 10,
            8 + 0x18 + 13,
            content.len() - 5,
        ];
        let cut = cuts[case.word(1) as usize];
        if case.word(0) == 1 {
            let found = stream(e, &content[..cut]);
            e.mem.set_u32(W_FINDER, found);
        }
        e.mem.set_u32(W_GROUPS, case.word(2));
        e.mem.zero(LINEAR, 0x60);
        set_text(e, STRING_A, b"fgmain.ctl");
        vec![STRING_A, OUT_A, OUT_B, TABLE, LINEAR, GROUPS]
    }))
    .run()
    .assert_same();
}

#[test]
fn facegen_files_read_linear_controls() {
    Diff::new(entry!(
        0x00aa_ac10,
        sdk_files::read_linear_controls(Ptr, Ptr, u32) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Flag])
    .setup(on_world(|e, case| {
        let content = control_groups();
        let cuts = [content.len(), 2, 6, 10, 13, content.len() - 5];
        let cut = cuts[case.word(0) as usize];
        let vtable = if case.word(1) == 1 {
            CUSTOM_VTABLE
        } else {
            BS_VTABLE
        };
        binary_file(e, OBJECT, vtable, b"FRCTL001");
        let groups = stream(e, &content[..cut]);
        e.mem.set_u32(OBJECT + 0x40, groups);
        for (i, columns) in (0u32..).zip([1, 2, 0, 1]) {
            e.mem.set_u32(TABLE + 4 * i, columns);
        }
        e.mem.zero(LINEAR, 0x60);
        vec![LINEAR, OBJECT, TABLE]
    }))
    .run()
    .assert_same();
}

// ---- The morph file (EGM) ----

/// The morph file: five vertices, two symmetric morphs and one asymmetric, each a scale and the
/// vertices' three `short`s.
fn morph_file() -> Vec<u8> {
    let mut out = b"FREGM002".to_vec();
    let mut header = [0u32; 14];
    header[..4].copy_from_slice(&[5, 2, 1, 0x0bad_f00d]);
    out.extend(le(&header));
    for morph in 0..3u32 {
        out.extend(le(&[(0.5f32 + morph as f32).to_bits()]));
        out.extend((0..30u8).map(|i| i.wrapping_mul(7).wrapping_add(morph as u8)));
    }
    out
}

#[test]
fn facegen_files_read_egm_file() {
    Diff::new(entry!(
        0x00aa_fc80,
        sdk_files::fff_read_egm_file(u32, u32, Ptr, Ptr) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[1, 0]), Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(on_world(|e, case| {
        let content = morph_file();
        let cuts = [
            content.len(),
            8 + 0x20,
            8 + 0x38 + 2,
            8 + 0x38 + 14,
            8 + 0x38 + 36,
            content.len() - 3,
        ];
        let cut = cuts[case.word(1) as usize];
        if case.word(0) == 1 {
            let found = stream(e, &content[..cut]);
            e.mem.set_u32(W_FINDER, found);
        }
        e.mem.zero(VEC_A, 0x18);
        e.mem.zero(VEC_B, 0x18);
        set_text(e, STRING_A, b"head.egm");
        vec![STRING_A, OUT_A, VEC_A, VEC_B]
    }))
    .run()
    .assert_same();
}

// ---- The texture morph file (EGT) ----

/// The texture morph file: two rows of `width` texels, one symmetric and one asymmetric morph, each
/// a scale word and three planes.
fn texture_morph_file(width: u32) -> Vec<u8> {
    let mut out = b"FREGT003".to_vec();
    let mut header = [0u32; 14];
    header[..5].copy_from_slice(&[2, width, 1, 1, 0x77]);
    out.extend(le(&header));
    for morph in 0..2u8 {
        out.extend(le(&[0x3f00_0000 + u32::from(morph)]));
        out.extend((0..3 * 2 * width).map(|i| (i as u8).wrapping_mul(3).wrapping_add(morph)));
    }
    out
}

#[test]
fn facegen_files_read_egt_file() {
    Diff::new(entry!(
        0x00ab_2640,
        sdk_files::fff_read_egt_file(u32, u32, Ptr, Ptr) -> bool
    ))
    .common()
    .translation_calls_plainly(&[0x00ab_3130])
    .local_at(0x00ec_5fce, 0, 0x48)
    .inputs(&[
        Input::Of(&[1, 0]),
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Of(&[3, 8]),
    ])
    .setup(on_world(|e, case| {
        let width = case.word(2);
        let content = texture_morph_file(width);
        let morph = (4 + 3 * 2 * width) as usize;
        let cuts = [
            content.len(),
            8 + 0x38 + 2,
            8 + 0x38 + 4 + 2,
            8 + 0x38 + 4 + 7,
            8 + 0x38 + morph + 5,
            content.len() - 1,
        ];
        let cut = cuts[case.word(1) as usize];
        if case.word(0) == 1 {
            let found = stream(e, &content[..cut]);
            e.mem.set_u32(W_FINDER, found);
        }
        vector(e, VEC_A, &[0; 0x58]);
        vector(e, VEC_B, &[0; 0x58]);
        set_text(e, STRING_A, b"head.egt");
        vec![STRING_A, OUT_A, VEC_A, VEC_B]
    }))
    .run()
    .assert_same();
}

// ---- The triangle mesh ----

#[test]
fn facegen_files_construct_weighted() {
    Diff::new(entry!(0x00ab_a220, sdk_files::construct_weighted(Ptr) -> Ptr))
        .common()
        .inputs(&[Input::Of(&[0])])
        .setup(on_world(|e, _| {
            e.mem.write(BUFFER, &[0xcc; 0x2c]);
            vec![BUFFER]
        }))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_construct_named_34() {
    Diff::new(entry!(0x00ab_a270, sdk_files::construct_named_34(Ptr) -> Ptr))
        .common()
        .inputs(&[Input::Of(&[0])])
        .setup(on_world(|e, _| {
            e.mem.write(BUFFER, &[0xcc; 0x34]);
            vec![BUFFER]
        }))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_construct_named_38() {
    Diff::new(entry!(0x00ab_a2f0, sdk_files::construct_named_38(Ptr) -> Ptr))
        .common()
        .inputs(&[Input::Of(&[0])])
        .setup(on_world(|e, _| {
            e.mem.write(BUFFER, &[0xcc; 0x38]);
            vec![BUFFER]
        }))
        .run()
        .assert_same();
}

fn floats(values: &[f32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

/// A named element: `size` bytes, its string `string` bytes in holding `name`, `words` at the
/// start.
fn named(e: &mut Engine, size: u32, string: u32, name: &[u8], words: &[u32]) -> Vec<u8> {
    let block = e.mem.alloc(size);
    e.mem.zero(block, size);
    if !words.is_empty() {
        e.mem.write(block, &le(words));
    }
    set_text(e, block + string, name);
    bytes_at(e, block, size)
}

/// A mesh at `at`: three vertices (two of the model, one extra), a triangle, a quad, texture data as
/// `texture` says (0: a pair a model vertex; 1: three pairs and a triangle's and a quad's worth; 2:
/// three pairs alone), a named vertex, a modifier, a differential morph (two offsets) and a
/// statistical morph (`indices` indices).
fn mesh(e: &mut Engine, at: u32, texture: u32, indices: u32) {
    e.mem.zero(at, 0xf0);
    let vertices = floats(&[1.0, -2.5, 0.125, 3.0, 4.0, -5.0, 0.0, -0.0, 1.0e-3]);
    vector(e, at, &vertices);
    vector(e, at + 0x18, &le(&[0, 1, 2]));
    vector(e, at + 0x30, &le(&[0, 1, 2, 0]));
    let pairs = if texture == 0 { 2 } else { 3 };
    vector(e, at + 0x48, &floats(&vec![0.5; 2 * pairs]));
    let (triangles, quads) = if texture == 1 { (1, 1) } else { (0, 0) };
    vector(e, at + 0x60, &le(&vec![7; 3 * triangles]));
    vector(e, at + 0x78, &le(&vec![9; 4 * quads]));
    let entry = named(e, 0x20, 4, b"nm", &[1]);
    vector(e, at + 0x90, &entry);
    let modifier = named(
        e,
        0x2c,
        0x10,
        b"mod",
        &[0, 0.5f32.to_bits(), 0.25f32.to_bits(), 0.25f32.to_bits()],
    );
    vector(e, at + 0xa8, &modifier);
    let morph = named(e, 0x34, 0, b"diff", &[]);
    vector(e, at + 0xc0, &morph);
    let offsets = e.mem.u32(at + 0xc0 + 0xc) + 0x1c;
    vector(
        e,
        offsets,
        &floats(&[0.5, -1.0, 0.0, 2.0, 1.0e-6, -32767.0]),
    );
    let statistical = named(e, 0x38, 0, b"stat", &[0, 0, 0, 0, 0, 0, 0, 2]);
    vector(e, at + 0xd8, &statistical);
    let list = e.mem.u32(at + 0xd8 + 0xc) + 0x20;
    vector(e, list, &le(&vec![2; indices as usize]));
}

#[test]
fn facegen_files_assign_mesh() {
    Diff::new(entry!(0x00ab_46f0, sdk_files::assign_mesh(Ptr, Ptr)))
        .common()
        .translation_calls_plainly(&[0x00ab_b700, 0x00ab_bae0])
        .local_at(0x0065_ed70, 0, 0x34)
        .local_at(0x0065_edd0, 0, 0x38)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
        .setup(on_world(|e, case| {
            mesh(e, SOURCE, case.word(0), 1);
            if case.word(1) == 1 {
                mesh(e, MESH, 2 - case.word(0).min(2), 2);
            } else {
                e.mem.zero(MESH, 0xf0);
                let morph = named(e, 0x34, 0, b"", &[]);
                vector(e, MESH + 0xc0, &morph);
                let statistical = named(e, 0x38, 0, b"", &[]);
                vector(e, MESH + 0xd8, &statistical);
            }
            vec![MESH, SOURCE]
        }))
        .run()
        .assert_same();
}

/// The float bits the point tests take.
const POINT_FLOATS: [u32; 8] = [
    0x3f80_0000,
    0xc020_0000,
    0x0000_0000,
    0x8000_0000,
    0x0000_0001,
    0x7f7f_ffff,
    0x7fc0_0000,
    0x7f80_0000,
];

#[test]
fn facegen_files_point_add() {
    Diff::new(entry!(
        0x00ac_10c0,
        sdk_files::point_add(Ptr, Ptr, Ptr) -> Ptr
    ))
    .common()
    .allow_nan_payloads()
    .inputs(&[Input::Of(&POINT_FLOATS), Input::Of(&POINT_FLOATS)])
    .setup(on_world(|e, case| {
        e.mem
            .write(BUFFER, &le(&[case.word(0), 0x3e80_0000, 0xff80_0000]));
        e.mem.write(
            BUFFER + 0x10,
            &le(&[case.word(1), 0x4040_0000, 0x7f80_0000]),
        );
        vec![BUFFER, BUFFER + 0x20, BUFFER + 0x10]
    }))
    .run()
    .assert_same();
}

/// [`POINT_FLOATS`] and a product that is a denormal: the main thread's x87 rounds it to 24 bits
/// before the float store rounds it again.
const SCALED_FLOATS: [u32; 10] = [
    0x3f80_0000,
    0xc020_0000,
    0x0000_0000,
    0x8000_0000,
    0x0000_0001,
    0x7f7f_ffff,
    0x7fc0_0000,
    0x7f80_0000,
    0x0080_0001,
    0x3f00_0004,
];

#[test]
fn facegen_files_point_scale() {
    Diff::new(entry!(
        0x00ac_1120,
        sdk_files::point_scale(Ptr, Ptr, f32) -> Ptr
    ))
    .common()
    .allow_nan_payloads()
    .inputs(&[Input::Of(&SCALED_FLOATS), Input::Of(&SCALED_FLOATS)])
    .setup(on_world(|e, case| {
        e.mem
            .write(BUFFER, &le(&[case.word(0), 0x3e80_0000, 0x0000_0000]));
        vec![BUFFER, BUFFER + 0x20, case.word(1)]
    }))
    .run()
    .assert_same();
}

#[test]
fn facegen_files_weighted_points() {
    Diff::new(entry!(0x00ab_5720, sdk_files::weighted_points(Ptr, u32)))
        .common()
        .allow_nan_payloads()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
        .setup(on_world(|e, case| {
            e.mem.zero(MESH, 0xf0);
            let vertices = floats(&[
                1.0, 2.0, 3.0, -1.0, 0.5, 0.0, 4.0, -8.0, 16.0, 0.25, 0.125, -0.0,
            ]);
            vector(e, MESH, &vertices);
            vector(e, MESH + 0x18, &le(&[0, 1, 2]));
            let quads = if case.word(1) == 1 {
                le(&[0, 1, 2, 3])
            } else {
                Vec::new()
            };
            vector(e, MESH + 0x30, &quads);
            let weights: [[f32; 3]; 3] = [
                [0.5, 0.25, 0.25],
                [1.0, -1.0, 3.5],
                [f32::NAN, 0.0, f32::MAX],
            ];
            let w = weights[case.word(0) as usize];
            let mut elements = Vec::new();
            for face in [0u32, 1, 2, 3, u32::MAX] {
                let element = named(
                    e,
                    0x2c,
                    0x10,
                    b"w",
                    &[face, w[0].to_bits(), w[1].to_bits(), w[2].to_bits()],
                );
                elements.extend(element);
            }
            vector(e, MESH + 0xa8, &elements);
            vector(e, VEC_A, &floats(&[9.0, 9.0, 9.0]));
            vec![MESH, VEC_A]
        }))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_named_points() {
    Diff::new(entry!(0x00ab_5ce0, sdk_files::named_points(Ptr, u32)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 4])])
        .setup(on_world(|e, case| {
            e.mem.zero(MESH, 0xf0);
            vector(
                e,
                MESH,
                &floats(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0]),
            );
            let mut elements = Vec::new();
            for vertex in [0u32, 7, 2, 3, 1].iter().take(case.word(0) as usize) {
                elements.extend(named(e, 0x20, 4, b"n", &[*vertex]));
            }
            vector(e, MESH + 0x90, &elements);
            vector(e, VEC_A, &[]);
            vec![MESH, VEC_A]
        }))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_is_egm_file() {
    Diff::new(entry!(0x00aa_fbe0, sdk_files::is_egm_file(u32) -> u8))
        .common()
        .inputs(&[Input::Of(&[1, 0]), Input::Of(&[0, 1, 2, 3])])
        .setup(on_world(|e, case| {
            file_content(
                e,
                case.word(0),
                &header_variant(b"FREGM002", case.word(1)),
                0,
            );
            set_text(e, STRING_A, b"head.egm");
            vec![STRING_A]
        }))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_is_tri_file() {
    Diff::new(entry!(0x00ab_5e20, sdk_files::is_tri_file(u32) -> u8))
        .common()
        .inputs(&[Input::Of(&[1, 0]), Input::Of(&[0, 1, 2, 3])])
        .setup(on_world(|e, case| {
            file_content(
                e,
                case.word(0),
                &header_variant(b"FRTRI003", case.word(1)),
                0,
            );
            set_text(e, STRING_A, b"head.tri");
            vec![STRING_A]
        }))
        .run()
        .assert_same();
}

/// A name in a TRI file: its length word and its bytes (the last a 0).
fn tri_name(out: &mut Vec<u8>, name: &[u8]) {
    if name.is_empty() {
        out.extend(le(&[0]));
        return;
    }
    out.extend(le(&[name.len() as u32 + 1]));
    out.extend_from_slice(name);
    out.push(0);
}

/// A TRI file of the shape (0: texture pairs a model vertex; 1: texture pairs with their triangles
/// and quads; 2: no texture flag, and statistical indices that do not add up; 3: names of one byte
/// and none), and the places worth cutting it at.
fn tri_file(shape: u32) -> (Vec<u8>, Vec<usize>) {
    let mut out = b"FRTRI003".to_vec();
    let mut marks = vec![6];
    let (pairs, flags, indices) = match shape {
        1 => (2, 1, 1),
        2 => (0, 0, 2),
        _ => (0, 1, 1),
    };
    let mut header = [0u32; 14];
    header[..10].copy_from_slice(&[2, 1, 1, 1, 1, pairs, flags, 1, 1, 1]);
    out.extend(le(&header));
    marks.push(out.len() - 6);
    marks.push(out.len() + 2);
    out.extend(floats(&[1.0, 2.0, 3.0, -4.0, 5.0, 6.5, 0.0, 0.0, 1.0]));
    marks.push(out.len() + 2);
    out.extend(le(&[0, 1, 2]));
    marks.push(out.len() + 2);
    out.extend(le(&[0, 1, 2, 0]));
    let (name, short): (&[u8], &[u8]) = if shape == 3 {
        (b"", b"")
    } else {
        (b"nose", b"ab")
    };
    marks.push(out.len() + 2);
    out.extend(le(&[1]));
    marks.push(out.len() + 2);
    if shape == 3 {
        out.extend(le(&[1]));
        out.push(0);
    } else {
        tri_name(&mut out, name);
    }
    marks.push(out.len() - 1);
    out.extend(le(&[0]));
    marks.push(out.len() + 2);
    out.extend(floats(&[0.5, 0.25, 0.25]));
    marks.push(out.len() + 2);
    tri_name(&mut out, short);
    if flags == 1 {
        marks.push(out.len() + 2);
        if pairs == 0 {
            out.extend(floats(&[0.0, 1.0, 1.0, 0.0]));
        } else {
            out.extend(floats(&[0.0, 1.0, 1.0, 0.0]));
            out.extend(le(&[0, 1, 0]));
            out.extend(le(&[1, 0, 1, 0]));
        }
    }
    marks.push(out.len() + 2);
    tri_name(&mut out, b"smile");
    marks.push(out.len() + 2);
    out.extend(le(&[0.001f32.to_bits()]));
    marks.push(out.len() + 3);
    for value in [1i16, -2, 3, 32767, -32768, 0] {
        out.extend_from_slice(&value.to_le_bytes());
    }
    marks.push(out.len() + 2);
    tri_name(&mut out, if shape == 3 { b"" } else { b"blink" });
    marks.push(out.len() + 2);
    out.extend(le(&[indices]));
    marks.push(out.len() + 2);
    out.extend(le(&vec![1; indices as usize]));
    (out, marks)
}

#[test]
fn facegen_files_read_tri_file() {
    Diff::new(entry!(
        0x00ab_5ec0,
        sdk_files::fff_read_tri_file(Ptr, u32) -> bool
    ))
    .common()
    .translation_calls_plainly(&[0x00ab_b700, 0x00ab_bae0])
    .local_at(0x0065_ed70, 0, 0x34)
    .local_at(0x0065_edd0, 0, 0x38)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        // The whole file, cut at each mark, or no file (19).
        Input::Of(&[
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
        ]),
    ])
    .setup(on_world(|e, case| {
        let (content, marks) = tri_file(case.word(0));
        let k = case.word(1) as usize;
        let cut = if k == 0 {
            content.len()
        } else {
            marks[(k - 1).min(marks.len() - 1)].min(content.len())
        };
        if k != 19 {
            let found = stream(e, &content[..cut]);
            e.mem.set_u32(W_FINDER, found);
        }
        e.mem.zero(MESH, 0xf0);
        let morph = named(e, 0x34, 0, b"", &[]);
        vector(e, MESH + 0xc0, &morph);
        let statistical = named(e, 0x38, 0, b"", &[]);
        vector(e, MESH + 0xd8, &statistical);
        set_text(e, STRING_A, b"head.tri");
        vec![STRING_A, MESH]
    }))
    .run()
    .assert_same();
}

/// The room the written file has: everything, then cuts through the id, the header, the vertices,
/// the faces, the named entries, the modifiers, the texture data and the morphs.
const WRITE_ROOMS: [u32; 18] = [
    0x1000, 4, 0x20, 0x50, 0x68, 0x74, 0x84, 0x88, 0x8c, 0x95, 0x9a, 0xa0, 0xa8, 0xb8, 0xc0, 0xc8,
    0xd0, 0xd8,
];

#[test]
fn facegen_files_write_tri_file() {
    Diff::new(entry!(
        0x00ab_7e30,
        sdk_files::fff_write_tri_file(Ptr, u32) -> bool
    ))
    .common()
    .allow_nan_payloads()
    .max_cases(128)
    .inputs(&[
        Input::Of(&[1, 0]),
        Input::Of(&WRITE_ROOMS),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[1, 2]),
    ])
    .setup(on_world(|e, case| {
        file_content(e, case.word(0), b"", case.word(1));
        e.mem.set_u32(W_MODEL, 2);
        mesh(e, MESH, case.word(2), case.word(3));
        set_text(e, STRING_A, b"C:\\out\\head.tri");
        vec![STRING_A, MESH]
    }))
    .run()
    .assert_same();
}

#[test]
fn facegen_files_write_tri_file_body() {
    Diff::new(entry!(
        0x00ab_7f40,
        sdk_files::fff_write_tri_file_ov2(Ptr, u32) -> bool
    ))
    .common()
    .allow_nan_payloads()
    .max_cases(128)
    .inputs(&[
        Input::Of(&WRITE_ROOMS),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[1, 2]),
        Input::Flag,
        Input::Of(&[2, 1]),
    ])
    .setup(on_world(|e, case| {
        open_fut(e, 1, b"", case.word(0));
        if case.word(3) == 1 {
            e.mem.set_u32(OBJECT, CUSTOM_VTABLE);
        }
        e.mem.set_u32(W_MODEL, case.word(4));
        mesh(e, MESH, case.word(1), case.word(2));
        vec![OBJECT, MESH]
    }))
    .run()
    .assert_same();
}

// ---- The random draws ----

/// The generator as the case says: seeded or not, and its seed.
fn generator(e: &mut Engine, seeded: u32, seed: u32) {
    e.mem.set_u8(SEEDED, seeded as u8);
    e.mem.set_u32(W_SEED, seed);
}

#[test]
fn facegen_files_uniform_draw() {
    Diff::new(entry!(0x00ac_6220, sdk_files::uniform_draw() -> f64))
        .common()
        .inputs(&[
            Input::Flag,
            Input::Of(&[1, 12345, 0xdead_beef, 0x7fff_ffff]),
        ])
        .setup(on_world(|e, case| {
            generator(e, case.word(0), case.word(1));
            vec![]
        }))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_normal_draw() {
    Diff::new(entry!(0x00ac_6360, sdk_files::normal_draw() -> f64))
        .common()
        .inputs(&[
            Input::Flag,
            Input::Of(&[1, 12345, 0xdead_beef, 0x7fff_ffff, 99]),
        ])
        .setup(on_world(|e, case| {
            generator(e, case.word(0), case.word(1));
            vec![]
        }))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_normal_draw_about() {
    Diff::new(entry!(0x00ac_62b0, sdk_files::normal_draw_about(Ptr) -> f64))
        .common()
        .allow_nan_payloads()
        .inputs(&[
            Input::Of(&[1, 12345, 0xdead_beef]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1]),
        ])
        .setup(on_world(|e, case| {
            generator(e, 1, case.word(0));
            let (mean, deviation) =
                [(0.0, 1.0), (10.5, 0.1), (-3.0, 0.0), (1.0e300, 3.0)][case.word(1) as usize];
            e.mem.set_f64(BUFFER, mean);
            e.mem.set_f64(BUFFER + 8, 7.0);
            e.mem.set_f64(BUFFER + 0x10, deviation);
            // A `log` that rewrites the mean and the deviation: the exe reads both before it.
            if case.word(2) == 1 {
                e.register_double(0x00ec_a920, |e, a| {
                    e.mem.set_f64(BUFFER, -42.25);
                    e.mem.set_f64(BUFFER + 0x10, 8.0);
                    ret_f64(f64_of(a).ln())
                });
            }
            vec![BUFFER]
        }))
        .run()
        .assert_same();
}

// ---- The utilities ----

#[test]
fn facegen_files_highest_bit() {
    Diff::new(entry!(0x00ac_6900, sdk_files::highest_bit(u32) -> u32))
        .common()
        .inputs(&[Input::Word])
        .setup(on_world(|_, case| case.words()))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_bits_for() {
    Diff::new(entry!(0x00ac_6950, sdk_files::bits_for(u32) -> u32))
        .common()
        .inputs(&[Input::Word])
        .setup(on_world(|_, case| case.words()))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_pair_at() {
    Diff::new(entry!(0x00ac_6990, sdk_files::pair_at(u32, u32, u32, u32)))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 2, 4]),
            Input::Of(&[0, 1, 3, 5, 6, u32::MAX]),
            Input::Flag,
        ])
        .setup(on_world(|_, case| {
            let second = if case.word(2) == 1 { OUT_A } else { OUT_B };
            vec![case.word(0), case.word(1), OUT_A, second]
        }))
        .run()
        .assert_same();
}

/// The paths the path tests take.
const PATHS: [&[u8]; 12] = [
    b"C:\\dir\\name.ext",
    b"name",
    b"dir/",
    b"a.b/c",
    b"C:x:y",
    b".hidden",
    b"dir\\.ext",
    b"a:b\\c.d",
    b"x.",
    b"dir/sub.d/file",
    b"some\\longer\\path\\to\\file.name.tri",
    b"a/b:c",
];

#[test]
fn facegen_files_split_path() {
    Diff::new(entry!(
        0x00ac_6a30,
        sdk_files::split_path(StringArg, u32, u32, u32) -> bool
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]),
        Input::Flag,
    ])
    .setup(on_world(|e, case| {
        if case.word(1) == 1 {
            set_text(e, STRING_B, b"old directory name");
            set_text(e, STRING_C, b"old");
        }
        let mut words = string_arg(e, PATHS[case.word(0) as usize]);
        words.extend([STRING_B, STRING_C, STRING_D]);
        words
    }))
    .run()
    .assert_same();
}

#[test]
fn facegen_files_file_exists() {
    Diff::new(entry!(0x00ac_6e10, sdk_files::file_exists(u32) -> bool))
        .common()
        .inputs(&[Input::Of(&[1, 0])])
        .setup(on_world(|e, case| {
            file_content(e, case.word(0), b"text", 0);
            set_text(e, STRING_A, b"C:\\data\\fgmain.ctl");
            vec![STRING_A]
        }))
        .run()
        .assert_same();
}

/// The C strings the root test takes (index 0 is a null pointer).
const ROOTS: [&[u8]; 11] = [
    b"",
    b"C:",
    b"C:\\dir\\file",
    b"C:file",
    b"\\\\server\\share\\rest",
    b"\\\\server",
    b"\\\\server\\share",
    b"dir/file",
    b"file",
    b"\\",
    b"/a/",
];

#[test]
fn facegen_files_path_after_root() {
    Diff::new(entry!(0x00ac_6e70, sdk_files::path_after_root(u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])])
        .setup(on_world(|e, case| {
            let k = case.word(0) as usize;
            if k == 0 {
                return vec![0];
            }
            e.mem.set_cstr(BUFFER, ROOTS[k - 1]);
            vec![BUFFER]
        }))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_unused_file_name() {
    Diff::new(entry!(
        0x00ac_6fa0,
        sdk_files::unused_file_name(u32, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(on_world(|e, case| {
        file_content(e, case.word(0), b"text", 0);
        set_text(e, STRING_A, b"stale");
        set_text(e, STRING_B, b"C:\\faces\\");
        set_text(e, STRING_C, b"face");
        set_text(e, STRING_D, b"tri");
        vec![STRING_A, STRING_B, STRING_C, STRING_D]
    }))
    .run()
    .assert_same();
}

#[test]
fn facegen_files_without_unsafe_characters() {
    Diff::new(entry!(
        0x00ac_71f0,
        sdk_files::without_unsafe_characters(u32, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(on_world(|e, case| {
        let sources: [&[u8]; 5] = [
            b"",
            b"plain",
            b"a*b?c\"d<e>f|g:h\\i/j k",
            b"   ",
            b"a long name with spaces in it.tri",
        ];
        set_text(e, STRING_B, sources[case.word(0) as usize]);
        set_text(e, STRING_A, b"stale");
        vec![STRING_A, STRING_B]
    }))
    .run()
    .assert_same();
}

#[test]
fn facegen_files_bytes_to_hex() {
    Diff::new(entry!(0x00ac_7380, sdk_files::bytes_to_hex(u32, u32)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(on_world(|e, case| {
            let bytes: [&[u8]; 5] = [
                &[],
                &[0x0f],
                &[0xab, 0x01],
                &[1, 2, 3],
                &[0, 0xff, 0x10, 0x9a, 0x5c],
            ];
            vector(e, VEC_A, bytes[case.word(0) as usize]);
            vector(e, VEC_B, b"old");
            vec![VEC_A, VEC_B]
        }))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_hex_to_bytes() {
    Diff::new(entry!(0x00ac_74a0, sdk_files::hex_to_bytes(u32, u32)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(on_world(|e, case| {
            let texts: [&[u8]; 8] = [
                b"",
                b"0",
                b"0A ff",
                b"zz",
                b"12\0",
                b"a b",
                b"1G 9f",
                b"00 11 22 3",
            ];
            vector(e, VEC_A, texts[case.word(0) as usize]);
            vector(e, VEC_B, b"old");
            vec![VEC_A, VEC_B]
        }))
        .run()
        .assert_same();
}

/// Bytes, signed bytes and `short`s at and around their limits, some with high bits set.
const SMALL: [u32; 10] = [
    0,
    1,
    0x7f,
    0x80,
    0xff,
    0x7fff,
    0x8000,
    0xffff,
    0xffff_ff80,
    0x1_0005,
];

#[test]
fn facegen_files_add_saturated_u8() {
    Diff::new(entry!(0x00ac_7870, sdk_files::add_saturated_u8(u8, u8) -> u8))
        .common()
        .inputs(&[Input::Of(&SMALL), Input::Of(&SMALL)])
        .setup(on_world(|_, case| case.words()))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_add_saturated_i8() {
    Diff::new(entry!(0x00ac_78b0, sdk_files::add_saturated_i8(i8, i8) -> u8))
        .common()
        .inputs(&[Input::Of(&SMALL), Input::Of(&SMALL)])
        .setup(on_world(|_, case| case.words()))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_add_saturated_i16() {
    Diff::new(entry!(0x00ac_7920, sdk_files::add_saturated_i16(i16, i16) -> i16))
        .common()
        .inputs(&[Input::Of(&SMALL), Input::Of(&SMALL)])
        .setup(on_world(|_, case| case.words()))
        .run()
        .assert_same();
}

#[test]
fn facegen_files_add_saturated_i32() {
    Diff::new(entry!(0x00ac_7990, sdk_files::add_saturated_i32(i32, i32) -> u32))
        .common()
        .inputs(&[Input::Word, Input::Word])
        .setup(on_world(|_, case| case.words()))
        .run()
        .assert_same();
}
