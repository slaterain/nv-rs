//! The archive manager's path helpers: the length of a path's drive, `\`, `data\` and
//! `textures\` prefix (`00af4170`), and the three copies that write a path in the form the
//! archives look it up by (`00af4200`, `00af4250`, `00af4310`).

use super::opening::{strcat_s, strcpy_s, strlen};
use super::FAMILY;
use engine_core::{typed_call, Engine, Ptr};

use crate::crt;

/// `"data\\"`, `"textures\\"`, `"spt"`, `"Trees"`, `"meshes\\"` (compared) and `"meshes\\"`
/// (copied), `"data\\"` (for `00af4310`), from the exe's `.rdata`.
const TEXT_DATA: u32 = 0x010a_4334;
const TEXT_TEXTURES: u32 = 0x010a_433c;
const TEXT_SPT: u32 = 0x010a_4348;
const TEXT_TREES: u32 = 0x010a_434c;
const TEXT_MESHES: u32 = 0x010a_4354;
const TEXT_MESHES_PREFIX: u32 = 0x010a_435c;
const TEXT_DATA_PREFIX: u32 = 0x010a_4364;
/// The lengths compared of `"data\\"`, `"textures\\"` and `"meshes\\"`, and of `"spt"`.
const DATA_LENGTH: u32 = 5;
const TEXTURES_LENGTH: u32 = 9;
const MESHES_LENGTH: u32 = 7;
const EXTENSION_LENGTH: u32 = 3;
/// A drive (`C:` and the separator after it): its colon's index and its length.
const DRIVE_COLON: u32 = 1;
const DRIVE_LENGTH: u32 = 3;

fn strnicmp(e: &mut Engine, a: u32, b: u32, count: u32) -> i32 {
    typed_call!(
        crt::FAMILY,
        0x00ec_7ec0,
        crt::string::strnicmp(e, a, b, count)
    )
}

// Typed from 00af4170
/// `FindTexturePathOffset` (engine map; cdecl: path, textures): how many leading characters of
/// `path` are its drive, `\`, `data\` and, with `textures`, `textures\`.
pub fn texture_path_offset(e: &mut Engine, path: Ptr, textures: bool) -> u32 {
    let start = path.addr();
    let mut at = start;
    if e.mem.u8(at.wrapping_add(DRIVE_COLON)) == b':' {
        at = at.wrapping_add(DRIVE_LENGTH);
    }
    if e.mem.u8(at) == b'\\' {
        at = at.wrapping_add(1);
    }
    if strnicmp(e, at, TEXT_DATA, DATA_LENGTH) == 0 {
        at = at.wrapping_add(DATA_LENGTH);
    }
    if textures && strnicmp(e, at, TEXT_TEXTURES, TEXTURES_LENGTH) == 0 {
        at = at.wrapping_add(TEXTURES_LENGTH);
    }
    at.wrapping_sub(start)
}

// Typed from 00af4200
/// cdecl(path, out, size): `path` past its drive, `\` and `data\` written lower-case into `out`;
/// answers true.
pub fn data_relative_path(e: &mut Engine, path: Ptr, out: Ptr, size: u32) -> bool {
    e.mem.set_u8(out.addr(), 0);
    let offset = typed_call!(FAMILY, 0x00af_4170, texture_path_offset(e, path, false));
    strcat_s(e, out.addr(), size, path.addr().wrapping_add(offset));
    typed_call!(crt::FAMILY, 0x00ec_8feb, crt::stat::strlwr_s(e, out, size));
    true
}

// Typed from 00af4250
/// cdecl(name, out, size): the model path of `name` in `out`: `Trees\` before a SpeedTree
/// (`.spt`) name, `meshes\` before a name without it.
pub fn model_path(e: &mut Engine, name: Ptr, out: Ptr, size: u32) {
    let (name, out) = (name.addr(), out.addr());
    let length = strlen(e, name);
    if length > EXTENSION_LENGTH {
        let extension = name.wrapping_add(length).wrapping_sub(EXTENSION_LENGTH);
        if typed_call!(
            crt::FAMILY,
            0x00ec_68e4,
            crt::string::stricmp(e, extension, TEXT_SPT)
        ) == 0
        {
            strcpy_s(e, out, size, TEXT_TREES);
            strcat_s(e, out, size, name);
            return;
        }
    }
    if strnicmp(e, name, TEXT_MESHES, MESHES_LENGTH) != 0 {
        strcpy_s(e, out, size, TEXT_MESHES_PREFIX);
        strcat_s(e, out, size, name);
    } else {
        strcpy_s(e, out, size, name);
    }
}

// Typed from 00af4310
/// cdecl(path, out, size): `path` copied into `out` without its drive (only in a path longer than
/// 3) and its `data\`.
pub fn without_data(e: &mut Engine, path: Ptr, out: Ptr, size: u32) {
    let mut at = path.addr();
    let length = strlen(e, at);
    if length > DRIVE_LENGTH && e.mem.u8(at.wrapping_add(DRIVE_COLON)) == b':' {
        at = at.wrapping_add(DRIVE_LENGTH);
    }
    if strnicmp(e, at, TEXT_DATA_PREFIX, DATA_LENGTH) == 0 {
        at = at.wrapping_add(DATA_LENGTH);
    }
    strcpy_s(e, out.addr(), size, at);
}
