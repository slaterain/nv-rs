//! `JG/functions/fn_file.cpp` (JohnnyGuitar NVSE 5.28), the file hashes: a file of the game's
//! folder hashed with MD5 (`MD5File`) or SHA-1 (`SHA1File`) as upper-case hex, the string
//! result. JohnnyGuitar carries its own MD5 (`JG/internal/md5`, RFC 1321's reference code) and
//! SHA-1 (`JG/internal/sha1`, Michael D. Leonhard's), translated here: both are the standard
//! digests, SHA-1's length counted in a 32-bit byte count as JohnnyGuitar's is. The file is read
//! through the mods' files seam ([`super::paths::game_folder_file`]).

use super::paths::{game_folder_file, MAX_PATH};
use crate::commands::{console_echo, Handlers};
use engine_core::prelude::*;
use nvse::commands::string::assign_to_string_var;
use nvse::commands::Read;
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (MD5_FILE, md5_file, None),
    (SHA1_FILE, sha1_file, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const MD5_FILE: u32 = 0x3107;
pub(crate) const SHA1_FILE: u32 = 0x3108;

/// MD5's sine constants (`MD5Transform`'s `ac`, in its order).
#[rustfmt::skip]
const MD5_SINES: [u32; 64] = [
    0xd76a_a478, 0xe8c7_b756, 0x2420_70db, 0xc1bd_ceee,
    0xf57c_0faf, 0x4787_c62a, 0xa830_4613, 0xfd46_9501,
    0x6980_98d8, 0x8b44_f7af, 0xffff_5bb1, 0x895c_d7be,
    0x6b90_1122, 0xfd98_7193, 0xa679_438e, 0x49b4_0821,
    0xf61e_2562, 0xc040_b340, 0x265e_5a51, 0xe9b6_c7aa,
    0xd62f_105d, 0x0244_1453, 0xd8a1_e681, 0xe7d3_fbc8,
    0x21e1_cde6, 0xc337_07d6, 0xf4d5_0d87, 0x455a_14ed,
    0xa9e3_e905, 0xfcef_a3f8, 0x676f_02d9, 0x8d2a_4c8a,
    0xfffa_3942, 0x8771_f681, 0x6d9d_6122, 0xfde5_380c,
    0xa4be_ea44, 0x4bde_cfa9, 0xf6bb_4b60, 0xbebf_bc70,
    0x289b_7ec6, 0xeaa1_27fa, 0xd4ef_3085, 0x0488_1d05,
    0xd9d4_d039, 0xe6db_99e5, 0x1fa2_7cf8, 0xc4ac_5665,
    0xf429_2244, 0x432a_ff97, 0xab94_23a7, 0xfc93_a039,
    0x655b_59c3, 0x8f0c_cc92, 0xffef_f47d, 0x8584_5dd1,
    0x6fa8_7e4f, 0xfe2c_e6e0, 0xa301_4314, 0x4e08_11a1,
    0xf753_7e82, 0xbd3a_f235, 0x2ad7_d2bb, 0xeb86_d391,
];
/// MD5's rotations by round (`S11`-`S44`).
const MD5_SHIFTS: [[u32; 4]; 4] = [
    [7, 12, 17, 22],
    [5, 9, 14, 20],
    [4, 11, 16, 23],
    [6, 10, 15, 21],
];

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/md5/md5.cpp: MD5::MD5Transform.
/// One 64-byte block into the state: the four rounds of sixteen steps (`F`, `G`, `H`, `I`), the
/// block's words little-endian (`Decode`), taken in each round's order.
fn md5_block(state: &mut [u32; 4], block: &[u8]) {
    let x: Vec<u32> = block
        .chunks_exact(4)
        .map(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]]))
        .collect();
    let [mut a, mut b, mut c, mut d] = *state;
    for (i, &sine) in MD5_SINES.iter().enumerate() {
        let (f, g) = match i / 16 {
            0 => ((b & c) | (!b & d), i),
            1 => ((b & d) | (c & !d), (5 * i + 1) % 16),
            2 => (b ^ c ^ d, (3 * i + 5) % 16),
            _ => (c ^ (b | !d), (7 * i) % 16),
        };
        let sum = a.wrapping_add(f).wrapping_add(x[g]).wrapping_add(sine);
        let next = b.wrapping_add(sum.rotate_left(MD5_SHIFTS[i / 16][i % 4]));
        (a, b, c, d) = (d, next, b, c);
    }
    for (word, add) in state.iter_mut().zip([a, b, c, d]) {
        *word = word.wrapping_add(add);
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/md5/md5.cpp: MD5::MD5Init,
// MD5::MD5Update and MD5::MD5Final.
/// The MD5 digest of `bytes`: padded with 0x80 and zeros to 56 bytes past a block's start, then
/// the length in bits (64 bits, little-endian); the state's words little-endian (`Encode`).
pub(crate) fn md5(bytes: &[u8]) -> [u8; 16] {
    let mut state = [0x6745_2301, 0xefcd_ab89, 0x98ba_dcfe, 0x1032_5476];
    let mut message = bytes.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&((bytes.len() as u64).wrapping_mul(8)).to_le_bytes());
    for block in message.chunks_exact(64) {
        md5_block(&mut state, block);
    }
    let mut digest = [0; 16];
    for (out, word) in digest.chunks_exact_mut(4).zip(state) {
        out.copy_from_slice(&word.to_le_bytes());
    }
    digest
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/sha1/sha1.cpp: SHA1::process.
/// One 64-byte block into the state: its sixteen words big-endian, expanded to eighty
/// (`lrot(W[t-3] ^ W[t-8] ^ W[t-14] ^ W[t-16], 1)`), and the eighty steps.
fn sha1_block(h: &mut [u32; 5], block: &[u8]) {
    let mut w = [0u32; 80];
    for (t, word) in block.chunks_exact(4).enumerate() {
        w[t] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
    }
    for t in 16..80 {
        w[t] = (w[t - 3] ^ w[t - 8] ^ w[t - 14] ^ w[t - 16]).rotate_left(1);
    }
    let [mut a, mut b, mut c, mut d, mut e] = *h;
    for (t, &word) in w.iter().enumerate() {
        let (k, f) = match t / 20 {
            0 => (0x5a82_7999, (b & c) | (!b & d)),
            1 => (0x6ed9_eba1, b ^ c ^ d),
            2 => (0x8f1b_bcdc, (b & c) | (b & d) | (c & d)),
            _ => (0xca62_c1d6, b ^ c ^ d),
        };
        let temp = a
            .rotate_left(5)
            .wrapping_add(f)
            .wrapping_add(e)
            .wrapping_add(word)
            .wrapping_add(k);
        (e, d, c, b, a) = (d, c, b.rotate_left(30), a, temp);
    }
    for (word, add) in h.iter_mut().zip([a, b, c, d, e]) {
        *word = word.wrapping_add(add);
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/sha1/sha1.cpp: SHA1::SHA1,
// SHA1::addBytes and SHA1::getDigest.
/// The SHA-1 digest of `bytes`: padded with 0x80 and zeros to 56 bytes past a block's start,
/// then the length in bits from the 32-bit byte count (`size << 3` and `size >> 29`, big-endian);
/// the state's words big-endian.
pub(crate) fn sha1(bytes: &[u8]) -> [u8; 20] {
    let mut h = [
        0x6745_2301,
        0xefcd_ab89,
        0x98ba_dcfe,
        0x1032_5476,
        0xc3d2_e1f0,
    ];
    let size = bytes.len() as u32;
    let mut message = bytes.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&(size >> 29).to_be_bytes());
    message.extend_from_slice(&(size << 3).to_be_bytes());
    for block in message.chunks_exact(64) {
        sha1_block(&mut h, block);
    }
    let mut digest = [0; 20];
    for (out, word) in digest.chunks_exact_mut(4).zip(h) {
        out.copy_from_slice(&word.to_be_bytes());
    }
    digest
}

/// The digest as `sprintf_s("%02X")` writes each byte.
fn upper_hex(digest: &[u8]) -> String {
    digest.iter().map(|b| format!("{b:02X}")).collect()
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_file.cpp: Cmd_MD5File_Execute
// and Cmd_SHA1File_Execute (with JG/internal/utility.cpp: GetMD5File and GetSHA1File).
/// A path in the game's folder (the text read into a `MAX_PATH` buffer). Not read, empty, or with
/// `..\` in it: nothing assigned. Otherwise the file's digest (`""` for a file that is not there
/// or cannot be read, [`game_folder_file`]) echoed in console mode as the whole line, then
/// assigned as the string result.
fn file_hash(e: &mut Engine, w: &[u32], command: &str, digest: fn(&[u8]) -> String) -> Ret {
    let a = CommandArgs::new(w);
    let read = Read::of(e, &a);
    let path = nvse::commands::arg_in_buffer(e, &read, 0, MAX_PATH, command);
    if !read.ok || path.is_empty() || path.windows(3).any(|w| w == b"..\\") {
        return handled(true);
    }
    let hash = game_folder_file(e, &path, command)
        .map(|bytes| digest(&bytes))
        .unwrap_or_default();
    console_echo(e, &hash, &[]);
    assign_to_string_var(e, &a, hash.as_bytes());
    handled(true)
}

/// `MD5File`: [`file_hash`] with MD5, 32 hex digits.
fn md5_file(e: &mut Engine, w: &[u32]) -> Ret {
    file_hash(e, w, "MD5File", |bytes| upper_hex(&md5(bytes)))
}

/// `SHA1File`: [`file_hash`] with SHA-1, 40 hex digits.
fn sha1_file(e: &mut Engine, w: &[u32]) -> Ret {
    file_hash(e, w, "SHA1File", |bytes| upper_hex(&sha1(bytes)))
}

#[cfg(test)]
#[path = "hash_tests.rs"]
mod tests;
