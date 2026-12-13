//! `BGSChangeFlags::GetFlagName` (`fallout_misc/bgschangeflags.rs`): the readable or constant
//! name of a change flag, per form type.
//!
//! Pure selection between string literals: no memory, no calls. Integer and pointer work only:
//! exact.

/// `"Bad Flag Name"` (`0107de00`), the answer for a flag the form type does not name.
const BAD_FLAG_NAME: u32 = 0x0107_de00;

/// The readable name when `pretty` is set, otherwise the `CHANGE_..` one.
fn pick(pretty: u8, readable: u32, raw: u32) -> Option<u32> {
    Some(if pretty != 0 { readable } else { raw })
}

// Typed from 0083fef0
/// `BGSChangeFlags::GetFlagName` (Xbox PDB; cdecl: flag, form type, byte): the name of a change
/// flag as a string literal's address, readable with the byte set and the constant's name
/// without. Flag 1 is the form flags for every type; the other flags are named per form type
/// (the compiler's jump table on `type - 7`, 0 to 0x62, translated as the match arms; other
/// types take the default arm). An unnamed flag answers `"Bad Flag Name"`.
#[allow(clippy::match_same_arms)]
pub fn bgs_change_flags_get_flag_name(
    _e: &mut engine_core::Engine,
    flag: u32,
    form_type: u32,
    pretty: u8,
) -> u32 {
    if flag == 1 {
        return pick(pretty, 0x0104_4aec, 0x0107_e8d0).unwrap_or(BAD_FLAG_NAME);
    }
    let name = match form_type {
        7 => match flag {
            2 => pick(pretty, 0x0107_dfb0, 0x0107_df98),
            _ => None,
        },
        8 => match flag {
            0x8000_0000 => pick(pretty, 0x0107_e174, 0x0107_e158),
            2 => pick(pretty, 0x0107_e1d4, 0x0107_e1bc),
            4 => pick(pretty, 0x0107_e1a8, 0x0107_e18c),
            _ => None,
        },
        0x2a | 0x2b => match flag {
            2 => pick(pretty, 0x0107_e0f8, 0x0107_e0e0),
            4 => pick(pretty, 0x0102_0e5c, 0x0107_e0c0),
            8 => pick(pretty, 0x0107_e0b8, 0x0107_e09c),
            0x10 => pick(pretty, 0x0107_e090, 0x0107_e074),
            0x20 => pick(pretty, 0x0107_e068, 0x0107_e04c),
            _ if form_type == 0x2a => match flag {
                0x800 => pick(pretty, 0x0105_c2c8, 0x0107_e008),
                0x200 => pick(pretty, 0x0107_e040, 0x0107_e02c),
                0x400 => pick(pretty, 0x0101_feec, 0x0107_e018),
                0x0100_0000 => pick(pretty, 0x0105_c30c, 0x0107_dfe4),
                0x0200_0000 => pick(pretty, 0x0101_fef4, 0x0107_dff8),
                _ => None,
            },
            0x200 if form_type == 0x2b => pick(pretty, 0x0107_dfd4, 0x0107_dfbc),
            _ => None,
        },
        0x2c | 0x2d | 0x34 => match flag {
            0x8000_0000 => pick(pretty, 0x0107_df0c, 0x0107_dee8),
            _ => None,
        },
        0x31 => match flag {
            0x8000_0000 => pick(pretty, 0x0107_e2f4, 0x0107_e2e0),
            _ => None,
        },
        0x39 => match flag {
            8 => pick(pretty, 0x0107_e1fc, 0x0107_e1e4),
            0x8000_0000 => pick(pretty, 0x0107_e2d4, 0x0107_e2bc),
            2 => pick(pretty, 0x0104_4aec, 0x0107_e22c),
            4 => pick(pretty, 0x0107_e220, 0x0107_e208),
            0x1000_0000 => pick(pretty, 0x0107_e25c, 0x0107_e240),
            0x2000_0000 => pick(pretty, 0x0107_e288, 0x0107_e26c),
            0x4000_0000 => pick(pretty, 0x0107_e2b0, 0x0107_e298),
            _ => None,
        },
        0x3a..=0x40 | 0x69 => {
            let reference = match flag {
                0x40 => pick(pretty, 0x0107_e71c, 0x0107_e700),
                8 => pick(pretty, 0x0107_e880, 0x0107_e864),
                0x8000_0000 => pick(pretty, 0x0107_e7b0, 0x0107_e794),
                2 => pick(pretty, 0x0107_e8c8, 0x0107_e8b4),
                4 => pick(pretty, 0x0107_e8a8, 0x0107_e890),
                0x10 => pick(pretty, 0x0107_e85c, 0x0107_e848),
                0x20 => pick(pretty, 0x0105_ac24, 0x0107_e830),
                0x1000_0000 => pick(pretty, 0x0107_e6f4, 0x0107_e6dc),
                0x0400_0000 => pick(pretty, 0x0107_e7e8, 0x0107_e7c0),
                0x0800_0000 => pick(pretty, 0x0107_e81c, 0x0107_e7fc),
                0x2000_0000 => pick(pretty, 0x0107_e750, 0x0107_e72c),
                0x4000_0000 => pick(pretty, 0x0107_e780, 0x0107_e760),
                _ => None,
            };
            if reference.is_some() {
                reference
            } else if !(0x3b..=0x3c).contains(&form_type) {
                let object = match flag {
                    0x1000 => pick(pretty, 0x0107_e490, 0x0107_e474),
                    0x400 => pick(pretty, 0x0107_e4e4, 0x0107_e4c4),
                    0x800 => pick(pretty, 0x0107_e4b8, 0x0107_e49c),
                    0x0040_0000 => pick(pretty, 0x0107_e438, 0x0107_e414),
                    0x0080_0000 => pick(pretty, 0x0107_e468, 0x0107_e44c),
                    _ => None,
                };
                // The exe then tests for a door (type 0x1c) with flag 0x20000, which no type
                // of this arm is: the branch is kept but can never answer.
                if object.is_none() && form_type == 0x1c && flag == 0x0002_0000 {
                    pick(pretty, 0x0107_e404, 0x0107_e3e8)
                } else {
                    object
                }
            } else {
                match flag {
                    0x0008_0000 => pick(pretty, 0x0107_e56c, 0x0107_e548),
                    0x1000 => pick(pretty, 0x0107_e670, 0x0107_e648),
                    0x400 => pick(pretty, 0x0107_e6d0, 0x0107_e6b8),
                    0x800 => pick(pretty, 0x0107_e6a4, 0x0107_e684),
                    0x0002_0000 => pick(pretty, 0x0102_0aac, 0x0107_e4f4),
                    0x0004_0000 => pick(pretty, 0x0107_e538, 0x0107_e51c),
                    0x0040_0000 => pick(pretty, 0x0107_e5fc, 0x0107_e5dc),
                    0x0010_0000 => pick(pretty, 0x0107_e598, 0x0107_e57c),
                    0x0020_0000 => pick(pretty, 0x0107_e5c8, 0x0107_e5a8),
                    0x0080_0000 => pick(pretty, 0x0107_e634, 0x0107_e610),
                    _ => None,
                }
            }
        }
        0x46 => match flag {
            0x8000_0000 => pick(pretty, 0x0107_e318, 0x0107_e300),
            _ => None,
        },
        0x47 => match flag {
            4 => pick(pretty, 0x0107_e3b4, 0x0107_e398),
            0x8000_0000 => pick(pretty, 0x0107_e388, 0x0107_e374),
            2 => pick(pretty, 0x0107_e3dc, 0x0107_e3c8),
            0x2000_0000 => pick(pretty, 0x0107_e33c, 0x0107_e324),
            0x4000_0000 => pick(pretty, 0x0107_e364, 0x0107_e350),
            _ => None,
        },
        0x49 => match flag {
            0x8000_0000 => pick(pretty, 0x0107_e148, 0x0107_e12c),
            0x4000_0000 => pick(pretty, 0x0107_e11c, 0x0107_e104),
            _ => None,
        },
        0x4e => match flag {
            0x8000_0000 => pick(pretty, 0x0107_dedc, 0x0107_dec4),
            _ => None,
        },
        0x55 => match flag {
            0x8000_0000 => pick(pretty, 0x0107_df38, 0x0107_df1c),
            _ => None,
        },
        0x61 => match flag {
            0x8000_0000 => pick(pretty, 0x0107_df64, 0x0107_df44),
            2 => pick(pretty, 0x0107_df8c, 0x0107_df70),
            _ => None,
        },
        _ => match (flag, form_type) {
            (2, _) => pick(pretty, 0x0107_deb4, 0x0107_de98),
            (4, _) => pick(pretty, 0x0107_de84, 0x0107_de68),
            (0x0080_0000, 0x16) => pick(pretty, 0x0107_de34, 0x0107_de10),
            (0x20, 0x19) => pick(pretty, 0x0107_de58, 0x0107_de3c),
            _ => None,
        },
    };
    name.unwrap_or(BAD_FLAG_NAME)
}

/// This module's functions, by exe address.
pub fn funcs() -> Vec<(u32, engine_core::abi::AbiFn)> {
    use engine_core::entry;
    vec![entry!(
        0x0083_fef0,
        bgs_change_flags_get_flag_name(u32, u32, u8) -> u32
    )]
}
