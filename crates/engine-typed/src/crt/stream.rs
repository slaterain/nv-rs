//! The `FILE` stream buffers and stream opening: `_flsbuf`, `_stbuf` and `_ftbuf`, `_getbuf` and
//! `_freebuf`, `_fileno`, `_openfile` and `_getstream`. A stream is LIBCMT's 0x38-byte `FILE`:
//! `_ptr` +0, `_cnt` +4, `_base` +8, `_flag` +0xc, `_file` +0x10, `_charbuf` +0x14, `_bufsiz` +0x18,
//! `_tmpfname` +0x1c, and from `_getstream`'s streams on, a critical section at +0x20. Every call the
//! exe makes is made, by address unless the callee is in this family, except `_getstream`'s SEH
//! frame and the `__finally` call around `_unlock(1)` (see there).

use super::{low_byte, signed, unsigned, FAMILY};
use engine_core::{args, typed_call, Engine, Ptr};

/// `_cflush` (`0126fdf0`), `_commode` (`012708d8`) and `_stdbuf` (`012704a8`: `stdout`'s shared
/// buffer, then `stderr`'s).
const CFLUSH: u32 = 0x0126_fdf0;
const COMMODE: u32 = 0x0127_08d8;
const STDBUF: u32 = 0x0127_04a8;
/// `__piob` (`01270a70`, the streams' pointer array) and `_nstream` (`01271a80`).
const PIOB: u32 = 0x0127_0a70;
const NSTREAM: u32 = 0x0127_1a80;
/// `__pioinfo` (`01270960`, blocks of 32 0x40-byte `ioinfo` entries, `osfile` at +4) and
/// `__badioinfo` (`011c26f0`).
const PIOINFO: u32 = 0x0127_0960;
const BAD_IOINFO: u32 = 0x011c_26f0;

/// `_malloc_crt` (`00ed0cdf`) and `free` (`00ecd291`), which a heap replacer may override.
const MALLOC_CRT: u32 = 0x00ed_0cdf;
const FREE: u32 = 0x00ec_d291;
/// `__iob_func` (`00ecdf44`) and `_flush` (`00ecd8e6`).
const IOB_FUNC: u32 = 0x00ec_df44;
const FLUSH: u32 = 0x00ec_d8e6;
/// The invalid-parameter report (`00ec7c30`, five words).
const INVALID_PARAMETER: u32 = 0x00ec_7c30;
/// `_mbsnbcmp` (`00ecb849`), `_mbsnbicmp` (`00ecba8e`) and the mode strings `"ccs"`, `"UTF-8"`,
/// `"UTF-16LE"` and `"UNICODE"` (`010f4c10` .. `010f4c28`).
const MBSNBCMP: u32 = 0x00ec_b849;
const MBSNBICMP: u32 = 0x00ec_ba8e;
const CCS: u32 = 0x010f_4c10;
const UTF8: u32 = 0x010f_4c14;
const UTF16LE: u32 = 0x010f_4c1c;
const UNICODE: u32 = 0x010f_4c28;
/// `EnterCriticalSection` (import slot `00fdf05c`), `_lock_file2` (`00ece05c`) and
/// `_unlock_file2` (`00ece0ca`).
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LOCK_FILE2: u32 = 0x00ec_e05c;
const UNLOCK_FILE2: u32 = 0x00ec_e0ca;

/// `EBADF`, `EINVAL` and `ERANGE`.
const EBADF: u32 = 9;
const EINVAL: u32 = 0x16;
const ERANGE: u32 = 0x22;

/// `_flag` bits: `_IOREAD`, `_IOWRT`, `_IONBF`, `_IOMYBUF`, `_IOEOF`, `_IOERR`, `_IOSTRG`, `_IORW`,
/// `_IOYOURBUF`, `_IOSETVBUF`, the temporary buffer `_stbuf` gives, and `_IOLOCKED`.
const IOREAD: u32 = 1;
const IOWRT: u32 = 2;
const IONBF: u32 = 4;
const IOMYBUF: u32 = 8;
const IOEOF: u32 = 0x10;
const IOERR: u32 = 0x20;
const IOSTRG: u32 = 0x40;
const IORW: u32 = 0x80;
const IOYOURBUF: u32 = 0x100;
const IOSETVBUF: u32 = 0x400;
const IOFLRTN: u32 = 0x1000;
const IOLOCKED: u32 = 0x8000;
/// A stream in use, and a stream with a buffer.
const IN_USE: u32 = IOREAD | IOWRT | IORW;
const BUFFERED: u32 = IONBF | IOMYBUF | IOYOURBUF;
/// The buffer `_getbuf` and `_stbuf` allocate.
const BUFSIZ: u32 = 0x1000;

/// `*_errno() = code`.
fn set_errno(e: &mut Engine, code: u32) {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, super::math::errno(e));
    e.mem.set_u32(slot.addr(), code);
}

/// `*_errno() = EINVAL`, then the invalid-parameter report with five zeros.
fn report_einval(e: &mut Engine) {
    set_errno(e, EINVAL);
    e.call(INVALID_PARAMETER, &args![0u32, 0u32, 0u32, 0u32, 0u32]);
}

/// `_cflush` counted up.
fn count_flush(e: &Engine) {
    let flushes = e.mem.u32(CFLUSH).wrapping_add(1);
    e.mem.set_u32(CFLUSH, flushes);
}

/// The stream's `_flag` with `bits` set.
fn set_flags(e: &Engine, stream: u32, bits: u32) {
    let flags = e.mem.u32(stream + 0xc) | bits;
    e.mem.set_u32(stream + 0xc, flags);
}

/// Whether the stream is `stdout` or `stderr` (`__iob_func() + 0x20`, then `+ 0x40`, each a call).
/// `Some(0)` for `stdout`, `Some(1)` for `stderr`.
fn standard_index(e: &mut Engine, stream: u32) -> Option<u32> {
    if stream == e.call(IOB_FUNC, &args![]).u32().wrapping_add(0x20) {
        return Some(0);
    }
    if stream == e.call(IOB_FUNC, &args![]).u32().wrapping_add(0x40) {
        return Some(1);
    }
    None
}

// Typed from 00ed2d64
/// `_flsbuf`, cdecl: a character and the stream; writes the character through the stream's
/// buffer. The handle comes from `_fileno` first. A stream not open for writing (no
/// `_IOWRT|_IORW`) sets `EBADF`, a string stream (`_IOSTRG`) `ERANGE`, both with `_IOERR` and -1. A
/// read stream (`_IOREAD`) loses its count; not at its end (`_IOEOF` clear) it gets `_IOERR` and
/// -1, at its end its pointer goes back to the base and it loses `_IOREAD`. The stream becomes
/// `_IOWRT` without `_IOEOF`, count 0. Without a buffer it gets one (`_getbuf`) unless it is
/// `stdout` or `stderr` on a device (`_isatty`). With a buffer, the pointer moves to the base plus
/// one and the count to the size less one; the pending bytes (signed, from base to the old pointer)
/// are written (`_write`) when there are any, else a handle opened to append (`FAPPEND`, 0x20 of
/// its `osfile`, `__badioinfo` for -1 and -2) is moved to its end (`_lseeki64`, -1 is `_IOERR`
/// and -1); the character goes to the base. Without one the character is written alone. A
/// written count other than the bytes asked (the pending count, or 1) is `_IOERR` and -1; else
/// the character's low byte.
pub fn flsbuf(e: &mut Engine, character: u32, stream: Ptr) -> i32 {
    let stream = stream.addr();
    let handle: u32 = typed_call!(FAMILY, 0x00ed_806c, fileno(e, Ptr::new(stream)));
    let flags = e.mem.u32(stream + 0xc);
    if flags & (IOWRT | IORW) == 0 {
        set_errno(e, EBADF);
        set_flags(e, stream, IOERR);
        return -1;
    }
    if flags & IOSTRG != 0 {
        set_errno(e, ERANGE);
        set_flags(e, stream, IOERR);
        return -1;
    }
    if flags & IOREAD != 0 {
        e.mem.set_u32(stream + 4, 0);
        if flags & IOEOF == 0 {
            e.mem.set_u32(stream + 0xc, flags | IOERR);
            return -1;
        }
        let base = e.mem.u32(stream + 8);
        e.mem.set_u32(stream, base);
        e.mem.set_u32(stream + 0xc, flags & !IOREAD);
    }
    let flags = (e.mem.u32(stream + 0xc) & !IOEOF) | IOWRT;
    e.mem.set_u32(stream + 0xc, flags);
    e.mem.set_u32(stream + 4, 0);
    if flags & BUFFERED == 0 {
        let device = standard_index(e, stream).is_some()
            && typed_call!(FAMILY, 0x00ee_2145, super::lowio::isatty(e, handle)) != 0;
        if !device {
            typed_call!(FAMILY, 0x00ed_ecf7, getbuf(e, Ptr::new(stream)));
        }
    }
    let (written, asked) = if e.mem.u32(stream + 0xc) & (IOMYBUF | IOYOURBUF) != 0 {
        let base = e.mem.u32(stream + 8);
        let pending = signed(e.mem.u32(stream).wrapping_sub(base));
        e.mem.set_u32(stream, base.wrapping_add(1));
        let room = e.mem.u32(stream + 0x18).wrapping_sub(1);
        e.mem.set_u32(stream + 4, room);
        let mut written = 0i32;
        if pending > 0 {
            written = typed_call!(
                FAMILY,
                0x00ed_c743,
                super::lowio::write(e, handle, Ptr::new(base), unsigned(pending))
            );
        } else {
            let entry = if handle == u32::MAX || handle == 0xffff_fffe {
                BAD_IOINFO
            } else {
                let block = unsigned(signed(handle) >> 5).wrapping_mul(4);
                e.mem
                    .u32(PIOINFO.wrapping_add(block))
                    .wrapping_add((handle & 0x1f) << 6)
            };
            if e.mem.u8(entry.wrapping_add(4)) & 0x20 != 0 {
                let position: u64 = typed_call!(
                    FAMILY,
                    0x00ee_202c,
                    super::lowio::lseeki64(e, handle, 0u32, 0u32, 2u32)
                );
                if position == u64::MAX {
                    set_flags(e, stream, IOERR);
                    return -1;
                }
            }
        }
        let base = e.mem.u32(stream + 8);
        e.mem.set_u8(base, low_byte(character));
        (written, pending)
    } else {
        let written = e.with_stack(4, |e, byte| {
            e.mem.set_u8(byte.addr(), low_byte(character));
            typed_call!(
                FAMILY,
                0x00ed_c743,
                super::lowio::write(e, handle, byte, 1u32)
            )
        });
        (written, 1)
    };
    if written != asked {
        set_flags(e, stream, IOERR);
        return -1;
    }
    signed(character & 0xff)
}

// Typed from 00ed7d48
/// `_stbuf`, cdecl, the stream: gives `stdout` or `stderr` a temporary buffer while it writes to
/// a device. 0 when the stream's handle (`_fileno`) is not a device (`_isatty`), when it is
/// neither `stdout` nor `stderr`, or (after `_cflush` counts up) when it has a buffer already.
/// Otherwise its shared buffer (`_stdbuf` slot 0 or 1, allocated with 0x1000 bytes by
/// `_malloc_crt` when the slot is empty, the answer stored either way) becomes its base and
/// pointer with size and count 0x1000; when the allocation fails its own `_charbuf` is used with
/// size and count 2. The stream gets `_IOWRT|_IOYOURBUF|0x1000` and 1 is answered.
pub fn stbuf(e: &mut Engine, stream: Ptr) -> u32 {
    let stream = stream.addr();
    let handle: u32 = typed_call!(FAMILY, 0x00ed_806c, fileno(e, Ptr::new(stream)));
    if typed_call!(FAMILY, 0x00ee_2145, super::lowio::isatty(e, handle)) == 0 {
        return 0;
    }
    let Some(index) = standard_index(e, stream) else {
        return 0;
    };
    count_flush(e);
    if e.mem.u32(stream + 0xc) & BUFFERED != 0 {
        return 0;
    }
    let slot = STDBUF + 4 * index;
    let (buffer, size) = if e.mem.u32(slot) == 0 {
        let block = e.call(MALLOC_CRT, &args![BUFSIZ]).u32();
        e.mem.set_u32(slot, block);
        if block == 0 {
            (stream + 0x14, 2)
        } else {
            (block, BUFSIZ)
        }
    } else {
        (e.mem.u32(slot), BUFSIZ)
    };
    e.mem.set_u32(stream + 8, buffer);
    e.mem.set_u32(stream, buffer);
    e.mem.set_u32(stream + 0x18, size);
    e.mem.set_u32(stream + 4, size);
    set_flags(e, stream, IOFLRTN | IOYOURBUF | IOWRT);
    1
}

// Typed from 00ed7de4
/// `_ftbuf`, cdecl: the flag `_stbuf` answered and the stream. With the flag and the stream's
/// temporary buffer (`_flag` 0x1000) the stream is flushed (`_flush`), loses 0x1000 and
/// `_IOYOURBUF`, and its size, pointer and base are cleared.
pub fn ftbuf(e: &mut Engine, flag: u32, stream: Ptr) {
    if flag == 0 {
        return;
    }
    let stream = stream.addr();
    if e.mem.u32(stream + 0xc) & IOFLRTN == 0 {
        return;
    }
    e.call(FLUSH, &args![stream]);
    let flags = e.mem.u32(stream + 0xc) & !(IOFLRTN | IOYOURBUF);
    e.mem.set_u32(stream + 0xc, flags);
    e.mem.set_u32(stream + 0x18, 0);
    e.mem.set_u32(stream, 0);
    e.mem.set_u32(stream + 8, 0);
}

// Typed from 00ed806c
/// `_fileno`, cdecl: the stream's handle (+0x10); a null stream sets `EINVAL` with the
/// invalid-parameter report and answers -1.
pub fn fileno(e: &mut Engine, stream: Ptr) -> u32 {
    if stream.addr() == 0 {
        report_einval(e);
        return u32::MAX;
    }
    e.mem.u32(stream.addr() + 0x10)
}

// Typed from 00ed8207
/// `_freebuf`, cdecl: a stream in use (`_IOREAD|_IOWRT|_IORW`) with its own buffer (`_IOMYBUF`)
/// has the buffer freed (`free`), loses `_IOMYBUF` and `_IOSETVBUF`, and its pointer, base and
/// count are cleared.
pub fn freebuf(e: &mut Engine, stream: Ptr) {
    let stream = stream.addr();
    let flags = e.mem.u32(stream + 0xc);
    if flags & IN_USE == 0 || flags & IOMYBUF == 0 {
        return;
    }
    let buffer = e.mem.u32(stream + 8);
    e.call(FREE, &args![buffer]);
    let flags = e.mem.u32(stream + 0xc) & !(IOMYBUF | IOSETVBUF);
    e.mem.set_u32(stream + 0xc, flags);
    e.mem.set_u32(stream, 0);
    e.mem.set_u32(stream + 8, 0);
    e.mem.set_u32(stream + 4, 0);
}

/// The address after the spaces at `at`.
fn skip_spaces(e: &Engine, mut at: u32) -> u32 {
    while e.mem.u8(at) == b' ' {
        at = at.wrapping_add(1);
    }
    at
}

/// `_openfile`'s mode letters after the first: the open flags and stream flags they leave, where
/// they stopped, and whether they ended on a `,` (an encoding follows) or on a letter that isn't
/// one (`None`).
struct Letters {
    open: u32,
    stream: u32,
    at: u32,
    ccs: bool,
}

/// The letters from `at` on: each one is taken while the last was valid; a repeated or conflicting
/// letter and a `,` make the next one end them (a `,` also asks for an encoding); a letter that
/// isn't one ends them as an error (the exe compares the sign-extended byte, so bytes from 0x80
/// are not letters either).
fn mode_letters(e: &Engine, mut at: u32, mut open: u32, mut stream: u32) -> Option<Letters> {
    let mut commit_set = false;
    let mut scan_set = false;
    let mut ccs = false;
    let mut valid = true;
    let mut letter = e.mem.u8(at);
    while letter != 0 && valid {
        match letter {
            b' ' => {}
            b'+' => {
                if open & 2 != 0 {
                    valid = false;
                } else {
                    open = (open & !1) | 2;
                    stream = (stream & !(IOREAD | IOWRT)) | IORW;
                }
            }
            b',' => {
                ccs = true;
                valid = false;
            }
            b'D' => {
                if open & 0x40 != 0 {
                    valid = false;
                } else {
                    open |= 0x40;
                }
            }
            b'N' => open |= 0x80,
            b'R' | b'S' => {
                if scan_set {
                    valid = false;
                } else {
                    open |= if letter == b'R' { 0x10 } else { 0x20 };
                    scan_set = true;
                }
            }
            b'T' => {
                if open & 0x1000 != 0 {
                    valid = false;
                } else {
                    open |= 0x1000;
                }
            }
            b'b' | b't' => {
                if open & 0xc000 != 0 {
                    valid = false;
                } else {
                    open |= if letter == b'b' { 0x8000 } else { 0x4000 };
                }
            }
            b'c' | b'n' => {
                if commit_set {
                    valid = false;
                } else {
                    if letter == b'c' {
                        stream |= 0x4000;
                    } else {
                        stream &= !0x4000;
                    }
                    commit_set = true;
                }
            }
            _ => return None,
        }
        at = at.wrapping_add(1);
        letter = e.mem.u8(at);
    }
    Some(Letters {
        open,
        stream,
        at,
        ccs,
    })
}

/// `ccs=` and an encoding at `at` (spaces before each part): the address after it and its open
/// flag, or `None` when it isn't one. Each compare is a call.
fn encoding(e: &mut Engine, at: u32) -> Option<(u32, u32)> {
    let at = skip_spaces(e, at);
    if e.call(MBSNBCMP, &args![CCS, at, 3u32]).u32() != 0 {
        return None;
    }
    let at = skip_spaces(e, at.wrapping_add(3));
    if e.mem.u8(at) != b'=' {
        return None;
    }
    let at = skip_spaces(e, at.wrapping_add(1));
    for (name, length, flag) in [
        (UTF8, 5u32, 0x4_0000u32),
        (UTF16LE, 8, 0x2_0000),
        (UNICODE, 7, 0x1_0000),
    ] {
        if e.call(MBSNBICMP, &args![at, name, length]).u32() == 0 {
            return Some((at.wrapping_add(length), flag));
        }
    }
    None
}

// Typed from 00ed8238
/// `_openfile`, cdecl: path, mode string, share flag, stream. The stream flags start from
/// `_commode`. The mode, after spaces, starts with `r` (`_IOREAD`, open flags 0), `w` (`_IOWRT`,
/// `_O_WRONLY|_O_CREAT|_O_TRUNC`) or `a` (`_IOWRT`, `_O_WRONLY|_O_CREAT|_O_APPEND`); then come `+`
/// (`_O_RDWR` and `_IORW`), `b` or `t` (binary or text, one of them once), `c` or `n` (commit or
/// not, once), `S` or `R` (sequential or random, once), `T` (short-lived, once), `D` (temporary,
/// once), `N` (not inherited) and spaces. A `,` asks for `ccs=UTF-8`, `UTF-16LE` or `UNICODE`
/// (spaces allowed around each part). Anything left but spaces, a letter that isn't one, or a
/// first letter that isn't `r`, `w` or `a` sets `EINVAL` with the invalid-parameter report and
/// answers null. The file is opened by `_sopen_s` (permission 0x180) into a handle word that
/// starts at 0 (the exe's holds its encoding flag there; `_sopen_s` sets it to -1 before anything
/// reads it); a failure answers null. Then `_cflush` counts up and the stream gets its flags, a
/// cleared count, pointer, base and temporary name, and the handle; it is answered.
pub fn openfile(e: &mut Engine, path: Ptr, mode: Ptr, share: u32, stream: Ptr) -> Ptr {
    let commode = e.mem.u32(COMMODE);
    let at = skip_spaces(e, mode.addr());
    let (open, flags) = match e.mem.u8(at) {
        b'a' => (0x109, commode | IOWRT),
        b'r' => (0, commode | IOREAD),
        b'w' => (0x301, commode | IOWRT),
        _ => {
            report_einval(e);
            return Ptr::new(0);
        }
    };
    let Some(letters) = mode_letters(e, at.wrapping_add(1), open, flags) else {
        report_einval(e);
        return Ptr::new(0);
    };
    let Letters {
        mut open,
        stream: flags,
        mut at,
        ccs,
    } = letters;
    if ccs {
        let Some((after, flag)) = encoding(e, at) else {
            report_einval(e);
            return Ptr::new(0);
        };
        at = after;
        open |= flag;
    }
    if e.mem.u8(skip_spaces(e, at)) != 0 {
        report_einval(e);
        return Ptr::new(0);
    }
    let (failed, handle) = e.with_stack(4, |e, handle| {
        e.mem.set_u32(handle.addr(), 0);
        let failed: u32 = typed_call!(
            FAMILY,
            0x00ee_3908,
            super::lowio::sopen_s(e, handle, path, open, share, 0x180u32)
        );
        (failed, e.mem.u32(handle.addr()))
    });
    if failed != 0 {
        return Ptr::new(0);
    }
    count_flush(e);
    let stream = stream.addr();
    e.mem.set_u32(stream + 0xc, flags);
    e.mem.set_u32(stream + 4, 0);
    e.mem.set_u32(stream, 0);
    e.mem.set_u32(stream + 8, 0);
    e.mem.set_u32(stream + 0x1c, 0);
    e.mem.set_u32(stream + 0x10, handle);
    Ptr::new(stream)
}

/// The address of `__piob`'s slot at the byte offset (each read of `__piob` fresh).
fn piob_slot(e: &Engine, offset: u32) -> u32 {
    e.mem.u32(PIOB).wrapping_add(offset)
}

/// The stream in `__piob`'s slot at the byte offset.
fn piob_stream(e: &Engine, offset: u32) -> u32 {
    let slot = piob_slot(e, offset);
    e.mem.u32(slot)
}

// Typed from 00ed8501
/// `_getstream`, cdecl, no arguments: a free stream, locked, or null. Under `_lock(1)` the
/// `__piob` slots below `_nstream` (signed) are searched in order. An empty slot gets 0x38 bytes
/// from `_malloc_crt`; when that gives one, its critical section at +0x20 is set up
/// (`__crtInitCritSecAndSpinCount`, 4000: a failure frees the stream and empties the slot) and
/// entered, its flags cleared and the stream taken; either way the search ends there. A stream
/// not in use (no `_IOREAD|_IOWRT|_IORW`) and not `_IOLOCKED` gets its lock set up first for
/// slots 3 to 19 (`__mtinitlocknum` of 0x10 + slot; a failure ends the search with none), is
/// locked (`_lock_file2`) and taken when it is still not in use, else unlocked
/// (`_unlock_file2`). The stream taken keeps only `_IOLOCKED`, and gets a cleared count, base,
/// pointer and temporary name and the handle -1. `_unlock(1)` (the `__finally` block at
/// `00ed8630`) ends it. The exe's SEH frame (`__SEH_prolog4`, `__SEH_epilog4`) only runs that
/// block, so it isn't made here.
pub fn getstream(e: &mut Engine) -> Ptr {
    let mut found = 0u32;
    typed_call!(FAMILY, 0x00ed_df39, super::threads::lock(e, 1u32));
    let mut index = 0i32;
    while index < signed(e.mem.u32(NSTREAM)) {
        let slot = unsigned(index).wrapping_mul(4);
        let stream = piob_stream(e, slot);
        if stream == 0 {
            let block = e.call(MALLOC_CRT, &args![0x38u32]).u32();
            let at = piob_slot(e, slot);
            e.mem.set_u32(at, block);
            let stream = piob_stream(e, slot);
            if stream == 0 {
                break;
            }
            let ready: u32 = typed_call!(
                FAMILY,
                0x00ed_e19c,
                super::threads::crt_init_crit_sec_and_spin_count(
                    e,
                    stream.wrapping_add(0x20),
                    0xfa0u32
                )
            );
            if ready == 0 {
                let stream = piob_stream(e, slot);
                e.call(FREE, &args![stream]);
                let at = piob_slot(e, slot);
                e.mem.set_u32(at, 0);
                break;
            }
            let stream = piob_stream(e, slot);
            e.call(ENTER_CRITICAL_SECTION, &args![stream.wrapping_add(0x20)]);
            found = piob_stream(e, slot);
            e.mem.set_u32(found + 0xc, 0);
            break;
        }
        let flags = e.mem.u32(stream + 0xc);
        if flags & IN_USE == 0 && flags & IOLOCKED == 0 {
            if unsigned(index).wrapping_sub(3) <= 0x10
                && typed_call!(
                    FAMILY,
                    0x00ed_de76,
                    super::threads::mtinitlocknum(e, unsigned(index).wrapping_add(0x10))
                ) == 0
            {
                break;
            }
            let stream = piob_stream(e, slot);
            e.call(LOCK_FILE2, &args![index, stream]);
            let stream = piob_stream(e, slot);
            if e.mem.u8(stream + 0xc) & low_byte(IN_USE) == 0 {
                found = stream;
                break;
            }
            e.call(UNLOCK_FILE2, &args![index, stream]);
        }
        index += 1;
    }
    if found != 0 {
        let flags = e.mem.u32(found + 0xc) & IOLOCKED;
        e.mem.set_u32(found + 0xc, flags);
        e.mem.set_u32(found + 4, 0);
        e.mem.set_u32(found + 8, 0);
        e.mem.set_u32(found, 0);
        e.mem.set_u32(found + 0x1c, 0);
        e.mem.set_u32(found + 0x10, u32::MAX);
    }
    typed_call!(FAMILY, 0x00ed_de5f, super::threads::unlock(e, 1u32));
    Ptr::new(found)
}

// Typed from 00edecf7
/// `_getbuf`, cdecl, the stream: `_cflush` counts up and the stream gets 0x1000 bytes from
/// `_malloc_crt` as its base (`_IOMYBUF`, size 0x1000), or when that fails its own `_charbuf`
/// (`_IONBF`, size 2). The pointer takes the base and the count 0.
pub fn getbuf(e: &mut Engine, stream: Ptr) {
    let stream = stream.addr();
    count_flush(e);
    let buffer = e.call(MALLOC_CRT, &args![BUFSIZ]).u32();
    e.mem.set_u32(stream + 8, buffer);
    if buffer != 0 {
        set_flags(e, stream, IOMYBUF);
        e.mem.set_u32(stream + 0x18, BUFSIZ);
    } else {
        set_flags(e, stream, IONBF);
        e.mem.set_u32(stream + 8, stream + 0x14);
        e.mem.set_u32(stream + 0x18, 2);
    }
    let base = e.mem.u32(stream + 8);
    e.mem.set_u32(stream + 4, 0);
    e.mem.set_u32(stream, base);
}
