//! The archive type of a file name, from its extension: `ArchiveManager::GetArchiveTypeFromFileExtension`
//! (`00af7d80`) and the table search under it (`00af7db0`).

use super::file_queries::STRLEN;
use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

/// The extension table (`011ace08`): 8-byte rows, a `char[4]` extension then its type.
const TYPE_TABLE: u32 = 0x011a_ce08;
const ROW_SIZE: u32 = 8;
const ROW_TYPE: u32 = 4;
/// The search's first upper bound, one past the table's last row it can reach.
const SEARCH_HIGH: u32 = 0x1a;
/// The type of an extension not in the table.
const UNKNOWN_TYPE: u32 = 0x100;
/// How many characters an extension has.
const EXTENSION_LENGTH: u32 = 3;

// Typed from 00af7d80
/// `cdecl(name)`: `ArchiveManager::GetArchiveTypeFromFileExtension` (Xbox PDB), the type of the
/// name's last three characters.
pub fn type_of_name(e: &mut Engine, name: Ptr) -> u32 {
    let length = e.call(STRLEN, &args![name]).u32();
    let extension = name
        .addr()
        .wrapping_add(length)
        .wrapping_sub(EXTENSION_LENGTH);
    typed_call!(
        FAMILY,
        0x00af_7db0,
        type_of_extension(e, Ptr::new(extension))
    )
}

// Typed from 00af7db0
/// `cdecl(extension)`: the type of an extension (a leading `.`, or a `.` second, skipped) from
/// the extension table, searched by halving with `_stricmp` until the step is 0 or the names
/// match; 0x100 when none does.
pub fn type_of_extension(e: &mut Engine, extension: Ptr) -> u32 {
    let mut name = extension.addr();
    if e.mem.u8(name) == b'.' {
        name = name.wrapping_add(1);
    } else if e.mem.u8(name.wrapping_add(1)) == b'.' {
        name = name.wrapping_add(2);
    }
    let mut low = 0u32;
    let mut high = SEARCH_HIGH;
    loop {
        let step = high.wrapping_sub(low) >> 1;
        let middle = low.wrapping_add(step);
        let row = TYPE_TABLE.wrapping_add(middle.wrapping_mul(ROW_SIZE));
        let compared = typed_call!(
            crate::crt::FAMILY,
            0x00ec_68e4,
            crate::crt::string::stricmp(e, name, row)
        );
        if compared == 0 {
            return e.mem.u32(row.wrapping_add(ROW_TYPE));
        }
        if compared > 0 {
            low = middle;
        } else {
            high = middle;
        }
        if step == 0 {
            return UNKNOWN_TYPE;
        }
    }
}
