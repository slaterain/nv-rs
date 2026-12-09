use engine_core::prelude::*;

/// `__lookuptable`: each character's class (`010f3080 + character`, low nibble) and each (class,
/// state)'s next state (`010f30a0 + class * 8 + state`, high nibble).
const LOOKUP_CLASSES: u32 = 0x010f_3080;
const LOOKUP_STATES: u32 = 0x010f_30a0;
/// `__lookuptable_s`, which the secure core under `vsprintf_s` reads: its classes (`010f3190`) and
/// states (`010f31b0`, nine to a class; state 8 is an invalid format).
const LOOKUP_CLASSES_S: u32 = 0x010f_3190;
const LOOKUP_STATES_S: u32 = 0x010f_31b0;
/// `__ptlocinfo` and `__ptmbcinfo`, the global locale and multibyte infos.
const GLOBAL_LOCALE_INFO: u32 = 0x011c_23f8;
const GLOBAL_MBC_INFO: u32 = 0x011c_2218;
/// The thread data's multibyte info (+0x68) and locale info (+0x6c), and the locale info's ctype
/// table (+0xc8).
const PTD_MBC_INFO: u32 = 0x68;
const PTD_LOCALE_INFO: u32 = 0x6c;
const INFO_CTYPE: u32 = 0xc8;

/// What the C runtime's `vsprintf` and `vsprintf_s` read besides its buffer, format and arguments, so that it runs
/// as it is on both sides of a comparison that names the crt family (a double over a member would
/// run on one side only): `__lookuptable` and `__lookuptable_s` as LIBCMT defines them (the format's state machines), and
/// the C locale `_LocaleUpdate` finds in the thread's data block `ptd`: its locale info the global
/// one, whose ctype table has no lead bytes (`_output_l` asks of each plain character), and its
/// multibyte info the global one (none).
pub fn install_printf(e: &mut Engine, ptd: u32) {
    e.map(0x010f_3000, 0x1000);
    e.map(0x011c_2000, 0x1000);
    let classes: [(&[u8], u8); 8] = [
        (b" #+-", 6),
        (b"%", 1),
        (b"*", 3),
        (b".", 2),
        (b"0", 4),
        (b"123456789", 5),
        (b"FILNhlw", 7),
        (b"ACEGSXZacdefginopsux", 8),
    ];
    // Rows: classes 0 (other) to 8 (conversion); columns: states 0 (normal) to 7 (conversion).
    let next: [[u8; 8]; 9] = [
        [0, 0, 0, 0, 0, 0, 0, 0],
        [1, 0, 0, 0, 0, 0, 0, 1],
        [0, 4, 4, 4, 0, 0, 0, 0],
        [0, 3, 3, 0, 5, 0, 0, 0],
        [0, 2, 2, 3, 5, 5, 0, 0],
        [0, 3, 3, 3, 5, 5, 0, 0],
        [0, 2, 2, 0, 0, 0, 0, 0],
        [0, 6, 6, 6, 6, 6, 6, 0],
        [0, 7, 7, 7, 7, 7, 7, 0],
    ];
    for (characters, class) in classes {
        for c in characters {
            for base in [LOOKUP_CLASSES, LOOKUP_CLASSES_S] {
                let at = base + u32::from(*c);
                e.mem.set_u8(at, e.mem.u8(at) | class);
            }
        }
    }
    for (class, row) in (0u32..).zip(next) {
        for (state, value) in (0u32..).zip(row) {
            let at = LOOKUP_STATES + class * 8 + state;
            e.mem.set_u8(at, e.mem.u8(at) | (value << 4));
        }
    }
    let next_s: [[u8; 9]; 9] = [
        [0, 8, 8, 8, 8, 8, 0, 0, 8],
        [1, 0, 8, 8, 8, 8, 8, 1, 8],
        [0, 4, 4, 4, 8, 8, 8, 0, 8],
        [0, 3, 3, 8, 8, 8, 8, 0, 8],
        [0, 2, 2, 3, 5, 5, 8, 0, 8],
        [0, 3, 3, 3, 5, 5, 8, 0, 8],
        [0, 2, 2, 8, 8, 8, 8, 0, 8],
        [0, 6, 6, 6, 6, 6, 8, 0, 8],
        [0, 7, 7, 7, 7, 7, 7, 0, 8],
    ];
    for (class, row) in (0u32..).zip(next_s) {
        for (state, value) in (0u32..).zip(row) {
            let at = LOOKUP_STATES_S + class * 9 + state;
            e.mem.set_u8(at, e.mem.u8(at) | (value << 4));
        }
    }
    let ctype = e.mem.alloc(0x200);
    let info = e.mem.alloc(0x100);
    e.mem.set_u32(info + INFO_CTYPE, ctype);
    e.mem.set_u32(GLOBAL_LOCALE_INFO, info);
    e.mem.set_u32(GLOBAL_MBC_INFO, 0);
    e.mem.set_u32(ptd + PTD_LOCALE_INFO, info);
    e.mem.set_u32(ptd + PTD_MBC_INFO, 0);
}
