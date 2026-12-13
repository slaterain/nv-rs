//! Mods' own files, as the built-in script extenders reach them (JIP LN's INI and file
//! commands): the seam between those crates, which do not depend on
//! the platform layer, and the platform layer's `mod_files`, which keeps a mod's writes in a
//! folder of the port's own beside the saves (the maintainer, 2026-11-16) and reads them back
//! before the game's own Data.
//!
//! The platform installs its calls ([`install`]) with the layer; without it (an extender crate's
//! own tests, a program without the platform) a read finds nothing and a write writes nothing
//! ([`ERROR_NOT_SUPPORTED`]). The profile text rules are here too, as plain functions every side
//! can use: [`ini_value`] (`GetPrivateProfileStringA`'s reading) and [`written_profile`]
//! (`WritePrivateProfileStringA`'s writing), both measured on scratch files.
//!
//! A name is given as the game passes it to Windows: relative to the game's folder
//! (`Data\Config\<mod>.ini`), or a full path inside it. The game's own profile imports
//! (`GetPrivateProfileStringA` and the others the exe calls) do not come here: only the
//! extenders' commands look in the port's folder first.
//!
//! Locking: the calls reach the platform layer's state (`Kernel::platform`), which with real
//! threads other threads change under the kernel lock; each wrapper here holds it
//! ([`crate::real_threads::kernel_guard`]) for the call. The profile writes ([`write_profile_string`],
//! `remove_profile_key`, `remove_profile_section`, `write_profile_section`) hold it once over their
//! read, change and write together (the calls' own guards re-enter), so no other thread's write of
//! the file falls between them and is lost. The calls make no game call.
//!
//! The lock is held across the call's disk work too (the folder made and checked, the `.part`
//! written and renamed, a kept file read), on purpose (REVIEW-629b, 2026-11-16, weighed): a
//! write's disk copy and its copy in the run's memory (`written`) must change together, so two
//! writes of one file can never leave the disk with one and this session with the other, and a
//! read never sees a file between its rename and its memory copy. Narrowing the lock to the state
//! alone would need an order per file to keep that true, which is not simple. The cost is one
//! small file write per mod command that writes (an INI setting changed), on the thread that runs
//! the script, while other threads' platform calls wait for it.

use crate::Engine;

/// Windows' error codes the calls answer (winerror.h).
pub const ERROR_FILE_NOT_FOUND: u32 = 2;
pub const ERROR_PATH_NOT_FOUND: u32 = 3;
pub const ERROR_ACCESS_DENIED: u32 = 5;
pub const ERROR_NOT_SUPPORTED: u32 = 50;
pub const ERROR_ALREADY_EXISTS: u32 = 183;

/// Whether one part of a name is a DOS device's name: the text before its first `.`, without
/// trailing spaces and dots, compared without case (the superscript digits as the ANSI code
/// page has them, `0xB9`, `0xB2`, `0xB3`, and in UTF-8, `C2 B9`, `C2 B2`, `C2 B3`).
pub fn is_device(part: &[u8]) -> bool {
    let base = part.split(|&b| b == b'.').next().unwrap_or(part);
    let end = base
        .iter()
        .rposition(|&b| b != b' ' && b != b'.')
        .map_or(0, |i| i + 1);
    let base = base[..end].to_ascii_uppercase();
    match base.as_slice() {
        b"CON" | b"PRN" | b"AUX" | b"NUL" | b"CONIN$" | b"CONOUT$" => true,
        [b'C', b'O', b'M', d] | [b'L', b'P', b'T', d] => {
            d.is_ascii_digit() || matches!(d, 0xb9 | 0xb2 | 0xb3)
        }
        // The same superscripts spelt in UTF-8 (`C2 B9`...), which the file layer reads as UTF-8
        // when the part is valid UTF-8 (the platform's `files::real_path`): the same device
        // (REVIEW-642b).
        [b'C', b'O', b'M', 0xc2, d] | [b'L', b'P', b'T', 0xc2, d] => {
            matches!(d, 0xb9 | 0xb2 | 0xb3)
        }
        _ => false,
    }
}

/// The platform layer's calls ([`install`]). Errors are Windows' codes for what the same call
/// would answer there.
pub struct ModFileCalls {
    /// The file's bytes: written in this run, else the port's folder's copy, else the game's.
    /// `ERROR_FILE_NOT_FOUND` (or `_PATH_NOT_FOUND`) when there is none; any other error when a
    /// copy is there but cannot be read (a later place is not looked at then);
    /// `ERROR_ACCESS_DENIED` for a name outside the game's folder or a device, which is never
    /// read.
    pub read: fn(&Engine, &[u8]) -> Result<Vec<u8>, u32>,
    /// Whether the file exists in one of [`ModFileCalls::read`]'s places (not a folder), from
    /// the file system's attributes: its bytes are not read. False for a name `read` refuses.
    pub exists: fn(&Engine, &[u8]) -> bool,
    /// Whether the folder exists (made in this run, in the port's folder, or the game's); one
    /// trailing separator is allowed, as Windows allows it. False for a name `read` refuses.
    pub directory_exists: fn(&Engine, &[u8]) -> bool,
    /// `CreateDirectoryA` for a mod's folder (one trailing separator allowed):
    /// `ERROR_ALREADY_EXISTS` when it exists, `ERROR_PATH_NOT_FOUND` when its parent exists
    /// nowhere, `ERROR_ACCESS_DENIED` for a name outside the game's folder.
    pub create_directory: fn(&mut Engine, &[u8]) -> Result<(), u32>,
    /// The file written whole (the port's folder and the run): `ERROR_PATH_NOT_FOUND` when its
    /// folder exists nowhere, `ERROR_ACCESS_DENIED` for a folder, a name outside the game's
    /// folder or a port folder that refused the write.
    pub write: WriteCall,
    /// `fopen(name, "ab")` and a write of the bytes: added at the end of the file (only the new
    /// bytes are written, so N appends cost N small writes, not N whole files); a file that is
    /// not there is made with them. The same names and failures as [`ModFileCalls::write`]; a
    /// file that is there but cannot be opened (held, unreadable) fails and is left as it is.
    pub append: WriteCall,
    /// The first `max` bytes of the file, from [`ModFileCalls::read`]'s places with its
    /// answers: only those bytes are read (`FileToBuffer`'s `fread` of at most `maxLen`).
    pub read_head: ReadHeadCall,
    /// The entries of a folder (one trailing separator allowed) as [`ModFileCalls::read`] finds
    /// files: made or written in this run, then the port's folder's copy of the folder, then the
    /// game's own (less the files the run deleted), one entry per name compared without ASCII
    /// case, the first place's spelling kept. Only names that can be read back through `read`
    /// are listed (no `.` or `..`, no device names, no character the code page could not hold),
    /// in the order NTFS lists a folder on every system. A folder that exists nowhere, or a name
    /// `read` refuses, lists nothing. Nothing is ever written or made.
    pub list: ListCall,
    /// The key a name is compared by, as Windows compares file names (the name in the code page
    /// turned to UTF-16, in NTFS's upper case): the order [`ModFileCalls::list`] lists in and
    /// what a folder search's pattern matches without case.
    pub name_key: fn(&[u8]) -> Vec<u16>,
}

/// One entry of a folder listing ([`ModFileCalls::list`]): its name alone, in the game's code
/// page bytes, and whether it is a folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub name: Vec<u8>,
    pub is_folder: bool,
}

/// [`ModFileCalls::list`]'s type: the engine, the folder's name.
pub type ListCall = fn(&Engine, &[u8]) -> Vec<Listed>;

/// [`ModFileCalls::write`]'s type: the engine, the name, the bytes; Windows' error code.
pub type WriteCall = fn(&mut Engine, &[u8], &[u8]) -> Result<(), u32>;

/// [`ModFileCalls::read_head`]'s type: the engine, the name, at most this many bytes.
pub type ReadHeadCall = fn(&Engine, &[u8], usize) -> Result<Vec<u8>, u32>;

static CALLS: std::sync::OnceLock<&'static ModFileCalls> = std::sync::OnceLock::new();

/// Installs the platform layer's calls (the first call wins: one layer a program).
pub fn install(calls: &'static ModFileCalls) {
    let _ = CALLS.set(calls);
}

/// The installed calls, `None` without the platform layer.
fn calls() -> Option<&'static ModFileCalls> {
    CALLS.get().copied()
}

/// [`ModFileCalls::read`] under the kernel lock; `ERROR_NOT_SUPPORTED` without the platform.
pub fn read_or_error(e: &Engine, name: &[u8]) -> Result<Vec<u8>, u32> {
    let _kernel = crate::real_threads::kernel_guard(e);
    calls().map_or(Err(ERROR_NOT_SUPPORTED), |c| (c.read)(e, name))
}

/// [`read_or_error`]'s bytes; `None` for any error.
pub fn read(e: &Engine, name: &[u8]) -> Option<Vec<u8>> {
    read_or_error(e, name).ok()
}

/// [`ModFileCalls::exists`] under the kernel lock; false without the platform layer.
pub fn exists(e: &Engine, name: &[u8]) -> bool {
    let _kernel = crate::real_threads::kernel_guard(e);
    calls().is_some_and(|c| (c.exists)(e, name))
}

/// [`ModFileCalls::directory_exists`] under the kernel lock; false without the platform layer.
pub fn directory_exists(e: &Engine, name: &[u8]) -> bool {
    let _kernel = crate::real_threads::kernel_guard(e);
    calls().is_some_and(|c| (c.directory_exists)(e, name))
}

/// [`ModFileCalls::create_directory`] under the kernel lock.
pub fn create_directory_or_error(e: &mut Engine, name: &[u8]) -> Result<(), u32> {
    let _kernel = crate::real_threads::kernel_guard(e);
    calls().map_or(Err(ERROR_NOT_SUPPORTED), |c| (c.create_directory)(e, name))
}

/// [`create_directory_or_error`] as `CreateDirectoryA`'s answer (true: made).
pub fn create_directory(e: &mut Engine, name: &[u8]) -> bool {
    create_directory_or_error(e, name).is_ok()
}

/// [`ModFileCalls::write`] under the kernel lock.
pub fn write_or_error(e: &mut Engine, name: &[u8], bytes: &[u8]) -> Result<(), u32> {
    let _kernel = crate::real_threads::kernel_guard(e);
    calls().map_or(Err(ERROR_NOT_SUPPORTED), |c| (c.write)(e, name, bytes))
}

/// [`write_or_error`]: true when written.
pub fn write(e: &mut Engine, name: &[u8], bytes: &[u8]) -> bool {
    write_or_error(e, name, bytes).is_ok()
}

/// [`ModFileCalls::append`] under the kernel lock.
pub fn append_or_error(e: &mut Engine, name: &[u8], bytes: &[u8]) -> Result<(), u32> {
    let _kernel = crate::real_threads::kernel_guard(e);
    calls().map_or(Err(ERROR_NOT_SUPPORTED), |c| (c.append)(e, name, bytes))
}

/// [`append_or_error`]: true when written.
pub fn append(e: &mut Engine, name: &[u8], bytes: &[u8]) -> bool {
    append_or_error(e, name, bytes).is_ok()
}

/// [`ModFileCalls::read_head`] under the kernel lock; `ERROR_NOT_SUPPORTED` without the
/// platform.
pub fn read_head_or_error(e: &Engine, name: &[u8], max: usize) -> Result<Vec<u8>, u32> {
    let _kernel = crate::real_threads::kernel_guard(e);
    calls().map_or(Err(ERROR_NOT_SUPPORTED), |c| (c.read_head)(e, name, max))
}

/// [`read_head_or_error`]'s bytes; `None` for any error.
pub fn read_head(e: &Engine, name: &[u8], max: usize) -> Option<Vec<u8>> {
    read_head_or_error(e, name, max).ok()
}

/// [`ModFileCalls::list`] under the kernel lock; `ERROR_NOT_SUPPORTED` without the platform.
pub fn list_or_error(e: &Engine, folder: &[u8]) -> Result<Vec<Listed>, u32> {
    let _kernel = crate::real_threads::kernel_guard(e);
    calls().map_or(Err(ERROR_NOT_SUPPORTED), |c| Ok((c.list)(e, folder)))
}

/// [`list_or_error`]'s entries; empty without the platform.
pub fn list(e: &Engine, folder: &[u8]) -> Vec<Listed> {
    list_or_error(e, folder).unwrap_or_default()
}

/// [`ModFileCalls::name_key`] of `name`; without the platform, each byte in ASCII upper case.
pub fn name_key(name: &[u8]) -> Vec<u16> {
    calls().map_or_else(
        || {
            name.iter()
                .map(|b| u16::from(b.to_ascii_uppercase()))
                .collect()
        },
        |c| (c.name_key)(name),
    )
}

/// `GetPrivateProfileStringA(section, key, ..., name)` over [`read`]: the value as Windows reads
/// it ([`ini_value`]; a UTF-16 LE file as text, [`text`]), `None` when the file, the section or
/// the key is not there (or the file cannot be read, when Windows also answers the default).
///
/// A name without a folder part (`MCM.ini`) is taken from the game's folder, where Windows' own
/// profile calls take it from the Windows folder (`ini.rs`'s `profile_path`, measured): a mod's
/// file never belongs in the Windows folder, and the port keeps every mod file under the game's
/// name rules so a write lands in the port's folder; no extender command passes a bare name today
/// (JIP LN adds `Data\Config\`).
pub fn profile_string(e: &Engine, name: &[u8], section: &[u8], key: &[u8]) -> Option<Vec<u8>> {
    let file = text::Decoded::of(&read(e, name)?);
    let value = ini_value(&file.text, &file.arg(section), &file.arg(key))?;
    Some(file.answer(&value))
}

/// Between a profile write's read and its write: the kernel lock is still held (the write took
/// it for the whole change; a debug check, so a write that lost its outer hold fails its tests).
pub(crate) fn held_across(e: &Engine) {
    debug_assert!(
        crate::real_threads::kernel_lock_held(e),
        "a profile write's read and write must sit under one kernel lock hold"
    );
}

/// A file the profile writes leave alone because its encoding was not measured (see
/// [`text`]): one line in the log, and `ERROR_NOT_SUPPORTED`.
fn unmodelled(name: &[u8]) -> u32 {
    println!(
        "mod files: {} is not a text file Windows' profile calls were measured on (a 0 byte, not \
         UTF-16 LE with its mark); not written, so it stays as it is",
        String::from_utf8_lossy(name)
    );
    ERROR_NOT_SUPPORTED
}

/// `WritePrivateProfileStringA(section, key, value, name)` over [`read_or_error`] and
/// [`write_or_error`]: the file as Windows rewrites it ([`written_profile`]); a missing file
/// starts empty. A file that is there but cannot be read is not written (so a kept file is never
/// replaced by one made from nothing), with one line in the log; the error comes back, as it
/// does when the folder exists nowhere or the write fails. A UTF-16 LE file is changed as text
/// and written back as UTF-16 LE; a file with a 0 byte that is not one is not written,
/// `ERROR_NOT_SUPPORTED` ([`text`]). A name without a folder part: as [`profile_string`] says.
pub fn write_profile_string(
    e: &mut Engine,
    name: &[u8],
    section: &[u8],
    key: &[u8],
    value: &[u8],
) -> Result<(), u32> {
    // One hold over the read, the change and the write, so another thread's write of the file
    // cannot fall between them and be lost (REVIEW-642b; the calls' own guards re-enter).
    let _kernel = crate::real_threads::kernel_guard(e);
    let old = match read_or_error(e, name) {
        Ok(bytes) => bytes,
        Err(ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND) => Vec::new(),
        Err(code) => {
            println!(
                "mod files: {} could not be read (Windows error {code}); not written, so it stays as it is",
                String::from_utf8_lossy(name)
            );
            return Err(code);
        }
    };
    held_across(e);
    let file = text::Decoded::of(&old);
    if !file.writable {
        return Err(unmodelled(name));
    }
    let mut new = written_profile(
        &file.text,
        &file.arg(section),
        &file.arg(key),
        &file.arg(value),
    );
    // A UTF-16 file that is only its mark gets a line end first (ini7 `bom only`).
    if file.mark_only() {
        new.splice(0..0, CRLF.iter().copied());
    }
    write_or_error(e, name, &file.encode(&new))
}

/// ASCII white space taken off both ends.
pub fn trim_spaces(s: &[u8]) -> &[u8] {
    let start = s
        .iter()
        .position(|b| !b.is_ascii_whitespace())
        .unwrap_or(s.len());
    let end = s
        .iter()
        .rposition(|b| !b.is_ascii_whitespace())
        .map_or(start, |i| i + 1);
    &s[start..end.max(start)]
}

/// The value of `key` in section `section` of the INI text `text` (names compared without case,
/// spaces around names and values trimmed, one pair of the same surrounding quotes, single or
/// double, taken off), as
/// `GetPrivateProfileStringA` finds it: only in the first section of that name, as Windows reads
/// a file with a repeated section name (measured on scratch files, 2026-11-09; the platform's
/// `ini.rs` tests hold the answers). A comment after a value is part of it (`350\t;note` reads
/// `350\t;note`, measured 2026-11-16). A line ends at LF or at CR, alone or together
/// (`[A]\rx=1\ry=2\r` reads y as 2: `jip-cmds/files-measure/ini4-2026-11-16.txt`, `STRING cr
/// only`; `ini5-...`, `SECTION cr cr lf` and `lf cr`).
pub fn ini_value(text: &[u8], section: &[u8], key: &[u8]) -> Option<Vec<u8>> {
    // The arguments' own spaces go too (` A `/` x ` find `[A]` and `x`:
    // `jip-cmds/files-measure/ini6-2026-11-16.txt`, `STRING spaced ...`).
    let (section, key) = (trim_spaces(section), trim_spaces(key));
    let mut inside = false;
    for line in text.split(|&b| b == b'\n' || b == b'\r') {
        let line = trim_spaces(line);
        if let Some(rest) = line.strip_prefix(b"[") {
            // The first section of the name ends here: Windows reads no later one.
            if inside {
                return None;
            }
            let name = rest.split(|&b| b == b']').next().unwrap_or(rest);
            inside = trim_spaces(name).eq_ignore_ascii_case(section);
            continue;
        }
        if !inside {
            continue;
        }
        let Some(at) = line.iter().position(|&b| b == b'=') else {
            continue;
        };
        if trim_spaces(&line[..at]).eq_ignore_ascii_case(key) {
            let value = trim_spaces(&line[at + 1..]);
            // One pair of the same quote, single or double, taken off (measured 2026-11-16,
            // `ini3-2026-11-16.txt`): `"1"` and `'1'` read 1, `""` reads nothing, a lone `"` or
            // `"1'` stays, `"a"b"` reads `a"b`, `"1" ;c` stays whole.
            let value = match value {
                [q @ (b'"' | b'\x27'), middle @ .., last] if q == last => middle,
                _ => value,
            };
            return Some(value.to_vec());
        }
    }
    None
}

/// What Windows ends every line it writes with, and a last line that had none (not blank).
const CRLF: &[u8] = b"\r\n";

/// A byte a write trims off the end of the file before it splits it into lines (measured: a
/// space, a tab, a backspace; a CR is kept). So a last line with no end loses its trailing
/// blanks, and is dropped when nothing else is left.
fn blank(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | 0x08)
}

/// `text` as Windows' profile writer splits it into lines: each line's bytes and the bytes that
/// ended it. An LF ends a line (a CR right before it stays in the line, so a CR LF file is
/// written back as it was); a CR followed by any other byte ends a line too; a CR at the very
/// end does not (`ini-measure/ini-cr-2026-11-16.txt`: `[A]\rx=1\ry=2\r` with x=5 is
/// `[A]\rx=5\ry=2\r\r\n`; `jip-cmds/files-measure/ini4-2026-11-16.txt` and `ini5-...`, the same
/// lines through Windows' other profile writes; `x=1\r\r\ny=2` and `\n\ry=2` keep the extra line).
fn profile_lines(text: &[u8]) -> Vec<(&[u8], &[u8])> {
    let mut lines = Vec::new();
    let mut start = 0;
    for (i, &b) in text.iter().enumerate() {
        let ends = match b {
            b'\n' => true,
            b'\r' => text.get(i + 1).is_some_and(|&next| next != b'\n'),
            _ => false,
        };
        if ends {
            lines.push((&text[start..i], &text[i..=i]));
            start = i + 1;
        }
    }
    if start < text.len() {
        lines.push((&text[start..], &[][..]));
    }
    lines
}

/// The text of an INI file after `WritePrivateProfileStringA(section, key, value)`, as Windows
/// writes it (measured on scratch files, 2026-11-16, `build43-scratch/measure/mcm/ini-measure`,
/// `ini-2026-11-16.txt` and `ini2-2026-11-16.txt`):
/// - lines end at LF, or at a CR not followed by LF ([`profile_lines`]); each line the file had
///   keeps its bytes and its end (an LF-only or CR-only file stays so); spaces, tabs and
///   backspaces at the very end of the file are dropped first, and a last line with no end then
///   gets CR LF (a new file MCM made as one backspace byte becomes the section alone; `x=1  `
///   becomes `x=1` CR LF; `x=1\r ` becomes `x=1\r` CR LF: `ini-measure/ini-cr-2026-11-16.txt`,
///   and `jip-cmds/files-measure/ini5-2026-11-16.txt`, the `trailing spaces no eol` cases);
/// - the section is the first heading (`[name]`, the text up to the first `]`) whose name matches
///   without case or surrounding spaces; only that one is looked in;
/// - in it, the first line `key=...` whose key matches the same way (lines starting with `;` are
///   not keys) keeps everything up to `=`, then the new value, then the white space (spaces, tabs,
///   CR) that ended the old value; the old value's leading blanks and a comment after it go;
/// - a new key goes right after the section's last key line (after its heading when it has none),
///   before comments, other lines and blank lines, as `key=value` CR LF; but in the file's last
///   section, when the file's last line (after the trim above) is blank, at the very end, after
///   the blank lines (measured 2026-11-22 with the call, `build43-scratch/measure/player-bugs/
///   ini-write`; the removals' `sections::section_end` has the same rule);
/// - a new section goes at the end, `[section]` CR LF `key=value` CR LF, with no blank line;
/// - names are written without the spaces around them, the value as given.
pub fn written_profile(old: &[u8], section: &[u8], key: &[u8], value: &[u8]) -> Vec<u8> {
    // Blanks at the very end go before the text is split (`x=1\r ` is `x=1\r`, whose CR then
    // ends no line).
    let kept = old.iter().rposition(|&b| !blank(b)).map_or(0, |p| p + 1);
    let lines = profile_lines(&old[..kept]);
    let (section_name, key_name) = (trim_spaces(section), trim_spaces(key));
    let mut heading: Option<usize> = None;
    let mut last_key: Option<usize> = None;
    let mut replace: Option<(usize, usize)> = None;
    // The section ends at a later heading (else at the end of the file).
    let mut ended = false;
    for (i, &(line, _)) in lines.iter().enumerate() {
        let t = trim_spaces(line);
        if let Some(name) = t.strip_prefix(b"[") {
            if heading.is_some() {
                ended = true;
                break;
            }
            let name = name.split(|&b| b == b']').next().unwrap_or(name);
            if trim_spaces(name).eq_ignore_ascii_case(section_name) {
                heading = Some(i);
            }
            continue;
        }
        if heading.is_none() || t.first() == Some(&b';') {
            continue;
        }
        if let Some(eq) = line.iter().position(|&b| b == b'=') {
            if trim_spaces(&line[..eq]).eq_ignore_ascii_case(key_name) {
                replace = Some((i, eq));
                break;
            }
            last_key = Some(i);
        }
    }
    // The file's last section, the file's last line blank: a new key at the very end.
    let at_end = heading.is_some()
        && !ended
        && lines
            .last()
            .is_some_and(|&(line, _)| trim_spaces(line).is_empty());
    // A new key and a new heading are written without spaces around their names (` w `=v writes
    // `w=v`, ` C ` writes `[C]`: `jip-cmds/files-measure/ini6-2026-11-16.txt`, `spaced ... new`).
    let new_line: Vec<u8> = [key_name, b"=", value].concat();
    let mut out = Vec::with_capacity(old.len() + new_line.len() + section.len() + 8);
    let push = |out: &mut Vec<u8>, line: &[u8], ended: &[u8]| {
        out.extend_from_slice(line);
        out.extend_from_slice(if ended.is_empty() { CRLF } else { ended });
    };
    for (i, &(line, ended)) in lines.iter().enumerate() {
        match replace {
            Some((at, eq)) if at == i => {
                let old_value = &line[eq + 1..];
                let end = old_value
                    .iter()
                    .rposition(|&b| !matches!(b, b' ' | b'\t' | b'\r'))
                    .map_or(0, |p| p + 1);
                let mut changed = line[..eq + 1].to_vec();
                changed.extend_from_slice(value);
                changed.extend_from_slice(&old_value[end..]);
                push(&mut out, &changed, ended);
            }
            _ => push(&mut out, line, ended),
        }
        if replace.is_none() && !at_end && heading.is_some() && last_key.or(heading) == Some(i) {
            out.extend_from_slice(&new_line);
            out.extend_from_slice(CRLF);
        }
    }
    if replace.is_none() && at_end {
        out.extend_from_slice(&new_line);
        out.extend_from_slice(CRLF);
    }
    if heading.is_none() {
        out.push(b'[');
        out.extend_from_slice(section_name);
        out.push(b']');
        out.extend_from_slice(CRLF);
        out.extend_from_slice(&new_line);
        out.extend_from_slice(CRLF);
    }
    out
}

#[path = "mod_files_text.rs"]
pub mod text;

#[path = "mod_files_sections.rs"]
mod sections;
pub use sections::{
    profile_list, profile_section, profile_section_names, remove_profile_key,
    remove_profile_section, removed_key, removed_section, section_lines, section_names,
    write_profile_section, written_section,
};

#[cfg(test)]
#[path = "mod_files_tests.rs"]
mod tests;
