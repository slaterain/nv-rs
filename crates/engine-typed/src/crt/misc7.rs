//! The runtime pieces of the translation's `units/crt/misc7.rs` (batch core-012): the small-block
//! heap's `__sbh_find_block` and `__sbh_alloc_new_group`, `_ValidateRead`, the wide stream opener
//! `_wopenfile`, and the locale readers `__get_lc_time` and `__init_monetary` (LIBCMT of MSVC
//! 2008). The wide opens of the same file (`_wsopen_s`, `_wsopen_helper` and its `__finally` block)
//! are [`super::lowio`]'s, beside the narrow ones they share their code with.
//!
//! The heap's `_malloc_crt`, `_calloc_crt` and `free` (overridable) and the imports are called by
//! address; `__getlocaleinfo` and `__free_lconv_mon` are this family's.
//!
//! No floats.

use super::{signed, unsigned, FAMILY};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `EINVAL`.
const EINVAL: u32 = 0x16;
/// `__sbh_cntHeaderList` (`01270930`) and `__sbh_pHeaderList` (`01270934`): the small-block heap's
/// region headers, 0x14 bytes each (+0xc the region's base, +0x10 its group data).
const SBH_HEADER_COUNT: u32 = 0x0127_0930;
const SBH_HEADER_LIST: u32 = 0x0127_0934;
/// The `VirtualAlloc` import slot (`00fdf114`, stdcall: address, size, type, protection).
const VIRTUAL_ALLOC: u32 = 0x00fd_f114;
/// `_commode` (`012708d8`) and `_cflush` (`0126fdf0`); the wide texts `_wopenfile` compares the
/// `ccs=` part with: `L"ccs"` (`010fe050`), `L"UTF-8"` (`010fe058`), `L"UTF-16LE"` (`010fe064`)
/// and `L"UNICODE"` (`010fe078`).
const COMMODE: u32 = 0x0127_08d8;
const CFLUSH: u32 = 0x0126_fdf0;
const CCS_TEXT: u32 = 0x010f_e050;
const UTF8_TEXT: u32 = 0x010f_e058;
const UTF16LE_TEXT: u32 = 0x010f_e064;
const UNICODE_TEXT: u32 = 0x010f_e078;
/// `__lconv_c` (`011c19d4`, the C locale's `lconv`, 0x30 bytes); `_calloc_crt` (`00ed0d24`:
/// count, size), `_malloc_crt` (`00ed0cdf`) and `free` (`00ecd291`), all three overridable, cdecl;
/// the `InterlockedDecrement` import slot (`00fdf1c4`).
const LCONV_C: u32 = 0x011c_19d4;
const CALLOC_CRT: u32 = 0x00ed_0d24;
const MALLOC_CRT: u32 = 0x00ed_0cdf;
const FREE: u32 = 0x00ec_d291;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

// Typed from 00ede233
/// `__sbh_find_block`, cdecl: the block. The first region header whose base (+0xc) lies within 1 MB
/// below the block (`block - base < 0x100000`, unsigned), or 0.
pub fn sbh_find_block(e: &mut Engine, block: u32) -> u32 {
    let list = e.mem.u32(SBH_HEADER_LIST);
    let end = e
        .mem
        .u32(SBH_HEADER_COUNT)
        .wrapping_mul(0x14)
        .wrapping_add(list);
    let mut header = list;
    while header < end {
        if block.wrapping_sub(e.mem.u32(header.wrapping_add(0xc))) < 0x10_0000 {
            return header;
        }
        header = header.wrapping_add(0x14);
    }
    0
}

// Typed from 00ede629
/// `__sbh_alloc_new_group`, cdecl: the region header. The group is the first free one in the
/// header's group mask (+8, the highest set bit; the exe's search never ends for an empty mask, as
/// here). Its 63 list heads (0x204 bytes a group from the region data's +0x144) are made empty, its
/// eight pages (32 KB at base + group * 0x8000) committed (`VirtualAlloc`, `MEM_COMMIT`,
/// `PAGE_READWRITE`; -1 when that fails) and each made one free block of 0xff0 bytes with end
/// markers, all of them linked on the group's last list (+0x1f8). The group's words in the region
/// (+0x44 cleared, +0xc4 1) are set, its count of used groups (+0x43) goes up (setting bit 0 of the
/// header's first mask, +4, when it was 0) and its bit leaves the header's group mask. Answers the
/// group's index.
pub fn sbh_alloc_new_group(e: &mut Engine, header: u32) -> i32 {
    let mut mask = e.mem.u32(header.wrapping_add(8));
    let region = e.mem.u32(header.wrapping_add(0x10));
    let mut index = 0u32;
    while mask & 0x8000_0000 == 0 {
        mask = mask.wrapping_add(mask);
        index = index.wrapping_add(1);
    }
    let group = index
        .wrapping_mul(0x204)
        .wrapping_add(region)
        .wrapping_add(0x144);
    let mut head = group;
    for _ in 0..0x3f {
        e.mem.set_u32(head.wrapping_add(8), head);
        e.mem.set_u32(head.wrapping_add(4), head);
        head = head.wrapping_add(8);
    }
    let first = (index << 15).wrapping_add(e.mem.u32(header.wrapping_add(0xc)));
    if e.call(VIRTUAL_ALLOC, &args![first, 0x8000u32, 0x1000u32, 4u32])
        .u32()
        == 0
    {
        return -1;
    }
    let last = first.wrapping_add(0x7000);
    if first <= last {
        let mut pages = (last.wrapping_sub(first) >> 12).wrapping_add(1);
        let mut at = first.wrapping_add(0x10);
        while pages != 0 {
            e.mem.set_u32(at.wrapping_sub(8), u32::MAX);
            e.mem.set_u32(at.wrapping_add(0xfec), u32::MAX);
            e.mem.set_u32(at, at.wrapping_add(0xffc));
            e.mem.set_u32(at.wrapping_sub(4), 0xff0);
            e.mem.set_u32(at.wrapping_add(4), at.wrapping_sub(0x1004));
            e.mem.set_u32(at.wrapping_add(0xfe8), 0xff0);
            at = at.wrapping_add(0x1000);
            pages -= 1;
        }
    }
    let list = group.wrapping_add(0x1f8);
    let first_block = first.wrapping_add(0xc);
    e.mem.set_u32(list.wrapping_add(4), first_block);
    e.mem.set_u32(first_block.wrapping_add(8), list);
    let last_block = last.wrapping_add(0xc);
    e.mem.set_u32(list.wrapping_add(8), last_block);
    e.mem.set_u32(last_block.wrapping_add(4), list);
    let slot = region.wrapping_add(index.wrapping_mul(4));
    e.mem.set_u32(slot.wrapping_add(0x44), 0);
    e.mem.set_u32(slot.wrapping_add(0xc4), 1);
    let used = e.mem.u8(region.wrapping_add(0x43));
    e.mem
        .set_u8(region.wrapping_add(0x43), used.wrapping_add(1));
    if used == 0 {
        let word = e.mem.u32(header.wrapping_add(4)) | 1;
        e.mem.set_u32(header.wrapping_add(4), word);
    }
    let bit = 0x8000_0000u32 >> (index & 0x1f);
    let groups = e.mem.u32(header.wrapping_add(8)) & !bit;
    e.mem.set_u32(header.wrapping_add(8), groups);
    signed(index)
}

// Typed from 00edfbe8
/// `_ValidateRead`, cdecl: address, size. 1 for a nonzero address, else 0; the size is not read.
pub fn validate_read(_e: &mut Engine, address: u32, _size: u32) -> u32 {
    u32::from(address != 0)
}

/// `_wopenfile`'s refusal: `errno` `EINVAL`, the invalid-parameter report, a null stream.
fn refuse(e: &mut Engine) -> u32 {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, super::math::errno(e));
    e.mem.set_u32(slot.addr(), EINVAL);
    typed_call!(
        FAMILY,
        0x00ec_7c30,
        super::runtime::fn_00ec7c30(e, 0u32, 0u32, 0u32, 0u32, 0u32)
    );
    0
}

/// Past the wide blanks (0x20) from `at`.
fn skip_spaces(e: &Engine, mut at: u32) -> u32 {
    while e.mem.u16(at) == 0x20 {
        at = at.wrapping_add(2);
    }
    at
}

/// `_wcsnicmp` of the text at `at` with one of the `ccs=` names.
fn names(e: &mut Engine, at: u32, name: u32, count: u32) -> bool {
    let differ: i32 = typed_call!(
        FAMILY,
        0x00ee_59e5,
        super::misc6::wcsnicmp(e, at, name, count)
    );
    differ == 0
}

// Typed from 00edfbfa
/// `_wopenfile`, cdecl: name, mode text, share flags, stream. After blanks the mode starts with `r`
/// (open flags 0, `_IOREAD`), `w` (0x301: `_O_WRONLY | _O_CREAT | _O_TRUNC`) or `a` (0x109:
/// `_O_WRONLY | _O_CREAT | _O_APPEND`), both `_IOWRT`; the stream flags start from `_commode`. The
/// modifiers follow until the text ends, or one repeats or conflicts (the walk then stops past it):
/// `+` read and write (`_O_RDWR`, `_IORW`), `t`/`b` text or binary, `c`/`n` commit or not, `S`/`R`
/// sequential or random, `T` short-lived, `D` temporary, `N` not inherited, a blank nothing, and `,`
/// (which stops too) asking for `ccs=UTF-8`, `ccs=UTF-16LE` or `ccs=UNICODE` (`wcsncmp` for `ccs`,
/// `_wcsnicmp` for the names; blanks around `=`). Anything else, or text left but blanks, is refused
/// (`EINVAL`, the report, 0). `_wsopen_s(handle, name, flags, share, _S_IREAD | _S_IWRITE)` opens
/// it into the mode argument's own stack word, which holds the mode's address until then (0 when
/// that fails); `_cflush` counts up and the stream is set up (flags, count, pointer, base, the
/// temporary name cleared, the handle). Answers the stream.
pub fn wopenfile(e: &mut Engine, name: u32, mode: u32, share: u32, stream: u32) -> u32 {
    let mut stream_flags = e.mem.u32(COMMODE);
    let mut commit_seen = false;
    let mut order_seen = false;
    let mut ccs = false;
    let mut p = skip_spaces(e, mode);
    let mut flags = match e.mem.u16(p) {
        0x61 => {
            stream_flags |= 2;
            0x109u32
        }
        0x72 => {
            stream_flags |= 1;
            0
        }
        0x77 => {
            stream_flags |= 2;
            0x301
        }
        _ => return refuse(e),
    };
    p = p.wrapping_add(2);
    let mut c = e.mem.u16(p);
    if c != 0 {
        let mut going = true;
        while going {
            match c {
                0x20 => {}
                0x2b => {
                    if flags & 2 != 0 {
                        going = false;
                    } else {
                        flags = (flags & 0xffff_fffe) | 2;
                        stream_flags = (stream_flags & 0xffff_fffc) | 0x80;
                    }
                }
                0x2c => {
                    ccs = true;
                    going = false;
                }
                0x44 => {
                    if flags & 0x40 != 0 {
                        going = false;
                    } else {
                        flags |= 0x40;
                    }
                }
                0x4e => flags |= 0x80,
                0x52 | 0x53 => {
                    if order_seen {
                        going = false;
                    } else {
                        order_seen = true;
                        flags |= if c == 0x52 { 0x10 } else { 0x20 };
                    }
                }
                0x54 => {
                    if flags & 0x1000 != 0 {
                        going = false;
                    } else {
                        flags |= 0x1000;
                    }
                }
                0x62 | 0x74 => {
                    if flags & 0xc000 != 0 {
                        going = false;
                    } else {
                        flags |= if c == 0x62 { 0x8000 } else { 0x4000 };
                    }
                }
                0x63 | 0x6e => {
                    if commit_seen {
                        going = false;
                    } else {
                        if c == 0x63 {
                            stream_flags |= 0x4000;
                        } else {
                            stream_flags &= 0xffff_bfff;
                        }
                        commit_seen = true;
                    }
                }
                _ => return refuse(e),
            }
            p = p.wrapping_add(2);
            c = e.mem.u16(p);
            if c == 0 {
                break;
            }
        }
        if ccs {
            p = skip_spaces(e, p);
            let differ: i32 = typed_call!(
                FAMILY,
                0x00ee_5a8b,
                super::misc6::wcsncmp(e, CCS_TEXT, p, 3u32)
            );
            if differ != 0 {
                return refuse(e);
            }
            p = skip_spaces(e, p.wrapping_add(6));
            if e.mem.u16(p) != 0x3d {
                return refuse(e);
            }
            p = skip_spaces(e, p.wrapping_add(2));
            if names(e, p, UTF8_TEXT, 5) {
                p = p.wrapping_add(0xa);
                flags |= 0x4_0000;
            } else if names(e, p, UTF16LE_TEXT, 8) {
                p = p.wrapping_add(0x10);
                flags |= 0x2_0000;
            } else if names(e, p, UNICODE_TEXT, 7) {
                p = p.wrapping_add(0xe);
                flags |= 0x1_0000;
            } else {
                return refuse(e);
            }
        }
    }
    p = skip_spaces(e, p);
    if e.mem.u16(p) != 0 {
        return refuse(e);
    }
    e.with_stack(4, |e, handle| {
        let handle = handle.addr();
        e.mem.set_u32(handle, mode);
        let failed: u32 = typed_call!(
            FAMILY,
            0x00ee_58db,
            super::lowio::wsopen_s(e, Ptr::new(handle), Ptr::new(name), flags, share, 0x180u32)
        );
        if failed != 0 {
            return 0;
        }
        e.mem.set_u32(CFLUSH, e.mem.u32(CFLUSH).wrapping_add(1));
        e.mem.set_u32(stream.wrapping_add(0xc), stream_flags);
        let fh = e.mem.u32(handle);
        e.mem.set_u32(stream.wrapping_add(4), 0);
        e.mem.set_u32(stream, 0);
        e.mem.set_u32(stream.wrapping_add(8), 0);
        e.mem.set_u32(stream.wrapping_add(0x1c), 0);
        e.mem.set_u32(stream.wrapping_add(0x10), fh);
        stream
    })
}

/// The `LC_TIME` fields `__get_lc_time` fills, in its order: the field's offset in the
/// `__lc_time_data`, the `LCTYPE` asked, and whether the `LCID` is the information's word at +0x44
/// rather than the one at +0x42. All are asked as text (kind 1).
const LC_TIME_FIELDS: [(u32, u32, bool); 43] = [
    (0x04, 0x31, false),
    (0x08, 0x32, false),
    (0x0c, 0x33, false),
    (0x10, 0x34, false),
    (0x14, 0x35, false),
    (0x18, 0x36, false),
    (0x00, 0x37, false),
    (0x20, 0x2a, false),
    (0x24, 0x2b, false),
    (0x28, 0x2c, false),
    (0x2c, 0x2d, false),
    (0x30, 0x2e, false),
    (0x34, 0x2f, false),
    (0x1c, 0x30, false),
    (0x38, 0x44, false),
    (0x3c, 0x45, false),
    (0x40, 0x46, false),
    (0x44, 0x47, false),
    (0x48, 0x48, false),
    (0x4c, 0x49, false),
    (0x50, 0x4a, false),
    (0x54, 0x4b, false),
    (0x58, 0x4c, false),
    (0x5c, 0x4d, false),
    (0x60, 0x4e, false),
    (0x64, 0x4f, false),
    (0x68, 0x38, false),
    (0x6c, 0x39, false),
    (0x70, 0x3a, false),
    (0x74, 0x3b, false),
    (0x78, 0x3c, false),
    (0x7c, 0x3d, false),
    (0x80, 0x3e, false),
    (0x84, 0x3f, false),
    (0x88, 0x40, false),
    (0x8c, 0x41, false),
    (0x90, 0x42, false),
    (0x94, 0x43, false),
    (0x98, 0x28, false),
    (0x9c, 0x29, false),
    (0xa0, 0x1f, true),
    (0xa4, 0x20, true),
    (0xa8, 0x1003, true),
];

// Typed from 00edfeae
/// `__get_lc_time`: the locale information (`EAX` in the exe) and the `__lc_time_data` (`ESI`); -1
/// for a null `__lc_time_data`. Otherwise, through a local locale object (the information, a null
/// multibyte pointer), the day and month names, `AM`/`PM` and the date and time formats are read as
/// text (`__getlocaleinfo` kind 1, the `LCID`s at +0x42 and +0x44 of the information; see
/// [`LC_TIME_FIELDS`]), then `LOCALE_ICALENDARTYPE` (0x1009) as a number into +0xb0, and the time
/// `LCID` stored at +0xac. Answers the results ORed together.
pub fn get_lc_time(e: &mut Engine, info: u32, time: u32) -> i32 {
    let ctype_lcid = u32::from(e.mem.u16(info.wrapping_add(0x42)));
    let time_lcid = u32::from(e.mem.u16(info.wrapping_add(0x44)));
    if time == 0 {
        return -1;
    }
    e.with_stack(8, |e, local| {
        let local = local.addr();
        e.mem.set_u32(local + 4, 0);
        e.mem.set_u32(local, info);
        let mut result = 0u32;
        for (offset, lctype, time_side) in LC_TIME_FIELDS {
            let lcid = if time_side { time_lcid } else { ctype_lcid };
            let failed: i32 = typed_call!(
                FAMILY,
                0x00ed_2af0,
                super::locale3::getlocaleinfo(
                    e,
                    local,
                    1u32,
                    lcid,
                    lctype,
                    time.wrapping_add(offset)
                )
            );
            result |= unsigned(failed);
        }
        let failed: i32 = typed_call!(
            FAMILY,
            0x00ed_2af0,
            super::locale3::getlocaleinfo(
                e,
                local,
                0u32,
                time_lcid,
                0x1009u32,
                time.wrapping_add(0xb0)
            )
        );
        result |= unsigned(failed);
        e.mem.set_u32(time.wrapping_add(0xac), time_lcid);
        signed(result)
    })
}

/// The monetary fields `__init_monetary` reads: the offset in the new `lconv`, the `LCTYPE` and the
/// `__getlocaleinfo` kind (1 text, 0 a number into one byte).
const MONETARY_FIELDS: [(u32, u32, u32); 15] = [
    (0x0c, 0x15, 1),
    (0x10, 0x14, 1),
    (0x14, 0x16, 1),
    (0x18, 0x17, 1),
    (0x1c, 0x18, 1),
    (0x20, 0x50, 1),
    (0x24, 0x51, 1),
    (0x28, 0x1a, 0),
    (0x29, 0x19, 0),
    (0x2a, 0x54, 0),
    (0x2b, 0x55, 0),
    (0x2c, 0x56, 0),
    (0x2d, 0x57, 0),
    (0x2e, 0x52, 0),
    (0x2f, 0x53, 0),
];

/// The monetary grouping text made numbers: each digit becomes its value and each `;` is taken out
/// (the rest of the text moved down over it).
fn grouping_digits(e: &Engine, mut p: u32) {
    while e.mem.u8(p) != 0 {
        let c = e.mem.u8(p);
        if c.is_ascii_digit() {
            e.mem.set_u8(p, c - 0x30);
            p = p.wrapping_add(1);
        } else if c == 0x3b {
            let mut at = p;
            loop {
                let next = e.mem.u8(at.wrapping_add(1));
                e.mem.set_u8(at, next);
                at = at.wrapping_add(1);
                if e.mem.u8(at) == 0 {
                    break;
                }
            }
        } else {
            p = p.wrapping_add(1);
        }
    }
}

/// A new `lconv` for a locale with a monetary or numeric handle: the `lconv` and its numeric and
/// monetary counts (no monetary count without a monetary handle), or `None` once a failure has
/// freed what was made.
fn new_lconv(e: &mut Engine, info: u32) -> Option<(u32, u32, u32)> {
    let lconv = e.call(CALLOC_CRT, &args![1u32, 0x30u32]).u32();
    if lconv == 0 {
        return None;
    }
    let numeric_count = e.call(MALLOC_CRT, &args![4u32]).u32();
    if numeric_count == 0 {
        e.call(FREE, &args![lconv]);
        return None;
    }
    e.mem.set_u32(numeric_count, 0);
    let mut monetary_count = 0u32;
    if e.mem.u32(info.wrapping_add(0x18)) == 0 {
        for i in 0..12u32 {
            let word = e.mem.u32(LCONV_C + i * 4);
            e.mem.set_u32(lconv.wrapping_add(i * 4), word);
        }
    } else {
        monetary_count = e.call(MALLOC_CRT, &args![4u32]).u32();
        if monetary_count == 0 {
            e.call(FREE, &args![lconv]);
            e.call(FREE, &args![numeric_count]);
            return None;
        }
        e.mem.set_u32(monetary_count, 0);
        let lcid = u32::from(e.mem.u16(info.wrapping_add(0x38)));
        let failed = e.with_stack(8, |e, local| {
            let local = local.addr();
            e.mem.set_u32(local, info);
            e.mem.set_u32(local + 4, 0);
            let mut result = 0u32;
            for (offset, lctype, kind) in MONETARY_FIELDS {
                let failed: i32 = typed_call!(
                    FAMILY,
                    0x00ed_2af0,
                    super::locale3::getlocaleinfo(
                        e,
                        local,
                        kind,
                        lcid,
                        lctype,
                        lconv.wrapping_add(offset)
                    )
                );
                result |= unsigned(failed);
            }
            result
        });
        if failed != 0 {
            typed_call!(
                FAMILY,
                0x00ee_06e6,
                super::locale3::free_lconv_mon(e, lconv)
            );
            e.call(FREE, &args![lconv]);
            e.call(FREE, &args![numeric_count]);
            e.call(FREE, &args![monetary_count]);
            return None;
        }
        grouping_digits(e, e.mem.u32(lconv.wrapping_add(0x1c)));
    }
    let current = e.mem.u32(info.wrapping_add(0xbc));
    for i in 0..3u32 {
        let word = e.mem.u32(current.wrapping_add(i * 4));
        e.mem.set_u32(lconv.wrapping_add(i * 4), word);
    }
    e.mem.set_u32(numeric_count, 1);
    if monetary_count != 0 {
        e.mem.set_u32(monetary_count, 1);
    }
    Some((lconv, numeric_count, monetary_count))
}

// Typed from 00ee0774
/// `__init_monetary`, cdecl: the locale information. For the C locale (no `LC_MONETARY` or
/// `LC_NUMERIC` handle, +0x18 and +0x1c) the `lconv` is `__lconv_c` with no counts. Otherwise a new
/// `lconv` (`_calloc_crt(1, 0x30)`) and a numeric count word are made (a failure frees what was
/// made and answers 1); without a monetary handle the `lconv` is a copy of `__lconv_c`, else a
/// monetary count word is made too and the 15 monetary fields read with the information's `LCID` at
/// +0x38 (any failure frees all, through `__free_lconv_mon` first, and answers 1), the grouping
/// text's digits made numbers and its `;` taken out. The decimal point, thousands separator and
/// grouping come from the current `lconv` (+0xbc) and both counts are set to 1. Then the old counts
/// (+0xb8 monetary, +0xb0 numeric) are released (`InterlockedDecrement`; a numeric count reaching 0
/// frees the old `lconv` and the count), the new ones and the `lconv` stored, and 0 answered.
pub fn init_monetary(e: &mut Engine, info: u32) -> u32 {
    let made = if e.mem.u32(info.wrapping_add(0x18)) == 0 && e.mem.u32(info.wrapping_add(0x1c)) == 0
    {
        (LCONV_C, 0, 0)
    } else {
        match new_lconv(e, info) {
            Some(made) => made,
            None => return 1,
        }
    };
    let (lconv, numeric_count, monetary_count) = made;
    let old = e.mem.u32(info.wrapping_add(0xb8));
    if old != 0 {
        e.call(INTERLOCKED_DECREMENT, &args![old]);
    }
    let old = e.mem.u32(info.wrapping_add(0xb0));
    if old != 0 && e.call(INTERLOCKED_DECREMENT, &args![old]).u32() == 0 {
        let old_lconv = e.mem.u32(info.wrapping_add(0xbc));
        e.call(FREE, &args![old_lconv]);
        let old = e.mem.u32(info.wrapping_add(0xb0));
        e.call(FREE, &args![old]);
    }
    e.mem.set_u32(info.wrapping_add(0xb8), monetary_count);
    e.mem.set_u32(info.wrapping_add(0xb0), numeric_count);
    e.mem.set_u32(info.wrapping_add(0xbc), lconv);
    0
}

/// The file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ed_e233, sbh_find_block(u32) -> u32),
        entry!(0x00ed_e629, sbh_alloc_new_group(u32) -> i32),
        entry!(0x00ed_fbe8, validate_read(u32, u32) -> u32),
        entry!(0x00ed_fbfa, wopenfile(u32, u32, u32, u32) -> u32),
        entry!(0x00ed_feae, get_lc_time(u32, u32) -> i32),
        entry!(0x00ee_0774, init_monetary(u32) -> u32),
    ]
}
