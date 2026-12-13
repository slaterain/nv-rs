//! `JG/functions/fn_file.cpp` (JohnnyGuitar NVSE 5.28), the texture readers: a DDS texture's
//! height (`GetTextureHeight`), width (`GetTextureWidth`), mipmap count
//! (`GetTextureMipMapCount`) and format digit (`GetTextureFormat`), each read from the file's
//! header where `DDS_HEADER` keeps it. The texture is opened through the game's file finder
//! (`FileFinder::GetFile`), which looks in the loaded archives and the loose files of the game's
//! folder and its `Data`, after the path has passed the port's check ([`super::paths::confined`]).

use super::paths::{confined, MAX_PATH};
use crate::commands::{console_echo, Handlers};
use engine_core::prelude::*;
use nvse::commands::{double_words, Read};
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (GET_TEXTURE_WIDTH, get_texture_width, None),
    (GET_TEXTURE_HEIGHT, get_texture_height, None),
    (GET_TEXTURE_FORMAT, get_texture_format, None),
    (GET_TEXTURE_MIP_MAP_COUNT, get_texture_mip_map_count, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const GET_TEXTURE_WIDTH: u32 = 0x3194;
pub(crate) const GET_TEXTURE_HEIGHT: u32 = 0x3195;
pub(crate) const GET_TEXTURE_FORMAT: u32 = 0x3196;
pub(crate) const GET_TEXTURE_MIP_MAP_COUNT: u32 = 0x3197;

/// `FileFinder::GetFile` (`00AFDF20`, cdecl: the name, the open mode, the size, the archive
/// types), as JohnnyGuitar calls it: read only (0), size -1, every archive type (`0xFFFFFFFF`).
const FILE_FINDER_GET_FILE: u32 = 0x00af_df20;
const READ_ONLY: u32 = 0;
const ANY_SIZE: u32 = u32::MAX;
const ANY_ARCHIVE: u32 = u32::MAX;
/// The `BSFile` virtual slots JohnnyGuitar calls: the destructor (+0, `true`: freed), `Seek`
/// (+0x14: the offset, the origin; 1 is `SEEK_CUR`) and `DoRead` (+0x44: the buffer, the count).
const FILE_DESTRUCTOR: u32 = 0x00;
const FILE_SEEK: u32 = 0x14;
const FILE_DO_READ: u32 = 0x44;
const SEEK_CUR: u32 = 1;
/// Where `DDS_HEADER` (after the four bytes `DDS `) keeps the height (+0xC), the width (+0x10),
/// the mipmap count (+0x1C), and the last byte of the pixel format's four-character code
/// (+0x57: `1` of `DXT1`).
const HEIGHT_AT: u32 = 0x0c;
const WIDTH_AT: u32 = 0x10;
const MIP_MAP_COUNT_AT: u32 = 0x1c;
const FORMAT_AT: u32 = 0x57;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_file.cpp: resolveTexturePath.
/// The path the textures are looked for at: a leading `data\` (any case) taken off, then
/// `textures\` put before one that does not begin with it (any case). The prefixed result must
/// fit the `MAX_PATH` buffer: 5.28's `sprintf_s` of a longer one stops the game (its
/// invalid-parameter handler), and the port stops there too.
fn resolve_texture_path(path: &[u8], command: &str) -> Vec<u8> {
    let begins = |text: &[u8], with: &[u8]| {
        text.len() >= with.len() && text[..with.len()].eq_ignore_ascii_case(with)
    };
    let mut path = path;
    if begins(path, b"data\\") {
        path = &path[5..];
    }
    if begins(path, b"textures\\") {
        return path.to_vec();
    }
    let resolved = [&b"textures\\"[..], path].concat();
    assert!(
        resolved.len() < MAX_PATH,
        "{command}: the path textures\\{} runs past JohnnyGuitar's {MAX_PATH}-byte buffer: the \
         port stops here",
        String::from_utf8_lossy(path)
    );
    resolved
}

/// The `size` bytes at `offset` in the file the game's file finder opens for `path` (handed on
/// in a buffer of its own size; a little-endian word, its unread bytes 0), the file then
/// destroyed; `None` when the finder gives no file.
fn read_at(e: &mut Engine, path: &[u8], offset: u32, size: u32) -> Option<u32> {
    let room = (path.len() as u32 + 1).next_multiple_of(4);
    e.with_stack(room + 4, |e, buffer| {
        let name = buffer.addr();
        e.mem.set_cstr(name, path);
        let file = e
            .call(
                FILE_FINDER_GET_FILE,
                &args![name, READ_ONLY, ANY_SIZE, ANY_ARCHIVE],
            )
            .u32();
        if file == 0 {
            return None;
        }
        let out = name + room;
        e.mem.set_u32(out, 0);
        e.vcall(file, FILE_SEEK, &args![offset, SEEK_CUR]);
        e.vcall(file, FILE_DO_READ, &args![out, size]);
        let value = e.mem.u32(out);
        e.vcall(file, FILE_DESTRUCTOR, &args![1u32]);
        Some(value)
    })
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_file.cpp:
// Cmd_GetTextureWidth_Execute, Cmd_GetTextureHeight_Execute, Cmd_GetTextureFormat_Execute and
// Cmd_GetTextureMipMapCount_Execute.
/// A texture's path (a `MAX_PATH` buffer, which a longer one runs past; read whole
/// (`NV_NVSE_LIST_GUARD`), one that begins with `textures\` is handed on whole; `GetTextureWidth`
/// also reads an integer it does not use). The result 0; with the read and a path that passes the port's check after
/// [`resolve_texture_path`], and a file the finder opens: the `size` bytes at `offset` as the
/// result (`answer` of the word read), echoed `<command> >> %.f` in console mode. A refused path
/// answers as a file that is not there.
fn texture_value(
    e: &mut Engine,
    w: &[u32],
    command: &str,
    offset: u32,
    size: u32,
    answer: fn(u32) -> f64,
) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let path = nvse::commands::arg_in_buffer(e, &read, 0, MAX_PATH, command);
    if !read.ok || path.is_empty() {
        return handled(true);
    }
    let path = resolve_texture_path(&path, command);
    if !confined(&path) {
        return handled(true);
    }
    if let Some(word) = read_at(e, &path, offset, size) {
        let result = answer(word);
        a.set_result(e, result);
        console_echo(e, &format!("{command} >> %.f"), &double_words(result));
    }
    handled(true)
}

/// `GetTextureWidth`: the word at +0x10.
fn get_texture_width(e: &mut Engine, w: &[u32]) -> Ret {
    texture_value(e, w, "GetTextureWidth", WIDTH_AT, 4, f64::from)
}

/// `GetTextureHeight`: the word at +0xC.
fn get_texture_height(e: &mut Engine, w: &[u32]) -> Ret {
    texture_value(e, w, "GetTextureHeight", HEIGHT_AT, 4, f64::from)
}

/// `GetTextureMipMapCount`: the word at +0x1C.
fn get_texture_mip_map_count(e: &mut Engine, w: &[u32]) -> Ret {
    texture_value(
        e,
        w,
        "GetTextureMipMapCount",
        MIP_MAP_COUNT_AT,
        4,
        f64::from,
    )
}

/// `GetTextureFormat`: the byte at +0x57 (a `char`, signed) less `'0'`: 1 for `DXT1`, 5 for
/// `DXT5`, -48 for an uncompressed texture's 0.
fn get_texture_format(e: &mut Engine, w: &[u32]) -> Ret {
    texture_value(e, w, "GetTextureFormat", FORMAT_AT, 1, |word| {
        f64::from(i32::from(word as u8 as i8) - i32::from(b'0'))
    })
}

#[cfg(test)]
#[path = "textures_tests.rs"]
mod tests;
