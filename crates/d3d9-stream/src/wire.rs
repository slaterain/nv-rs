//! The stream as bytes: a file of commands (`NV_D3D9_RECORD`), read back and replayed into any
//! [`Backend`] (a run's first frames recorded on the real device, replayed into another backend in
//! its tests), and the hashes of `NV_D3D9_STREAM_CHECK`.
//!
//! A file is [`MAGIC`], the [`LIST_HASH`] of the command list it was written with (a little-endian
//! `u64`), then one record per command: its length (a little-endian `u32`, the bytes after it),
//! its number (the command's place in the list in `cmd.rs`) and its fields in order: `u32`, `i32`
//! and `isize` (as `i64`) little-endian, `bool` and `u8` one byte, arrays element by element; a
//! payload as its length (`u32`) and its bytes, an optional payload as one byte (0 none, 1 some)
//! and the payload. The numbers and layouts follow the list, so a file written with another list
//! (a command added, moved or changed) is refused, never read with other meanings. Each command
//! read is checked ([`Cmd::check`]): its payloads have the sizes the call gives them.

use crate::cmd::{Backend, Cmd, Data, LIST};

/// The first bytes of a file of commands.
pub const MAGIC: &[u8; 8] = b"NVD3D9S1";

/// The hash of the command list this build encodes with (its text: names, fields, kinds).
pub const LIST_HASH: u64 = hash_const(LIST.as_bytes());

/// The [`LIST_HASH`] of the list before the kept draw records' commands (`RecordNext`, `DrawItem`,
/// `ForgetRecords`) were added at its end: every command of such a file has the number and layout it
/// has now, so it is read as ever (the recordings made before them).
pub const OLDER_LIST_HASH: u64 = 0x2220_7750_95dd_ca44;

/// The [`LIST_HASH`] of the list with the kept draw records' first three commands, before the patched
/// items' (`KeepStates`, `DrawPatched`) were added at its end: such a file (a stage-1 run's) is read
/// as ever too. (The `LIST_HASH` of #1145's build: its tools hold it beside [`OLDER_LIST_HASH`].)
pub const ITEMS_LIST_HASH: u64 = 0xb4a5_77bb_8c31_dff2;

/// The [`LIST_HASH`] of the list with the patched items, before the native packets (`Packets`) were
/// added at its end: such a file (main's before the Direct3D 9 removal's stage 1) is read as ever.
pub const PATCHED_LIST_HASH: u64 = 0x28b3_1b98_8153_1e39;

/// Whether a file written with the command list of hash `file` is read: this build's,
/// [`ITEMS_LIST_HASH`] or [`OLDER_LIST_HASH`].
fn reads_list(file: u64) -> bool {
    file == LIST_HASH
        || file == PATCHED_LIST_HASH
        || file == ITEMS_LIST_HASH
        || file == OLDER_LIST_HASH
}

/// [`hash`] at compile time.
const fn hash_const(bytes: &[u8]) -> u64 {
    let mut h = HASH_START;
    let mut i = 0;
    while i < bytes.len() {
        h ^= bytes[i] as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
        i += 1;
    }
    h
}

/// Why bytes could not be read as commands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WireError {
    /// The bytes do not start with [`MAGIC`].
    NotAStream,
    /// The file was written with another command list (its [`LIST_HASH`]).
    OtherList { file: u64, this: u64 },
    /// The bytes end inside a record that starts at `at`.
    Truncated { at: usize },
    /// No command has this number.
    UnknownCommand { at: usize, tag: u8 },
    /// The record at `at` is not as long as it says.
    Length { at: usize },
    /// The command at `at` carries a payload of another size than its call gives it.
    Payload { at: usize, why: String },
}

impl std::fmt::Display for WireError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WireError::NotAStream => write!(f, "not a Direct3D 9 command stream (no {MAGIC:?})"),
            WireError::OtherList { file, this } => write!(
                f,
                "written with another command list ({file:016x}; this build's is {this:016x})"
            ),
            WireError::Truncated { at } => write!(f, "the stream ends inside the record at {at}"),
            WireError::UnknownCommand { at, tag } => {
                write!(f, "unknown command number {tag} at {at}")
            }
            WireError::Length { at } => write!(f, "the record at {at} has another length"),
            WireError::Payload { at, why } => write!(f, "the record at {at}: {why}"),
        }
    }
}

impl std::error::Error for WireError {}

/// A plain field's encoding.
pub(crate) trait Wire: Sized {
    fn put(&self, out: &mut Vec<u8>);
    fn get(r: &mut Reader<'_>) -> Result<Self, WireError>;
}

impl Wire for u32 {
    fn put(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.to_le_bytes());
    }
    fn get(r: &mut Reader<'_>) -> Result<Self, WireError> {
        Ok(u32::from_le_bytes(r.take(4)?.try_into().expect("4 bytes")))
    }
}

impl Wire for i32 {
    fn put(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.to_le_bytes());
    }
    fn get(r: &mut Reader<'_>) -> Result<Self, WireError> {
        Ok(i32::from_le_bytes(r.take(4)?.try_into().expect("4 bytes")))
    }
}

impl Wire for isize {
    fn put(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&(*self as i64).to_le_bytes());
    }
    fn get(r: &mut Reader<'_>) -> Result<Self, WireError> {
        Ok(i64::from_le_bytes(r.take(8)?.try_into().expect("8 bytes")) as isize)
    }
}

impl Wire for u8 {
    fn put(&self, out: &mut Vec<u8>) {
        out.push(*self);
    }
    fn get(r: &mut Reader<'_>) -> Result<Self, WireError> {
        Ok(r.take(1)?[0])
    }
}

impl Wire for bool {
    fn put(&self, out: &mut Vec<u8>) {
        out.push(u8::from(*self));
    }
    fn get(r: &mut Reader<'_>) -> Result<Self, WireError> {
        Ok(r.take(1)?[0] != 0)
    }
}

impl<T: Wire + Copy + Default, const N: usize> Wire for [T; N] {
    fn put(&self, out: &mut Vec<u8>) {
        for x in self {
            x.put(out);
        }
    }
    fn get(r: &mut Reader<'_>) -> Result<Self, WireError> {
        let mut a = [T::default(); N];
        for x in &mut a {
            *x = T::get(r)?;
        }
        Ok(a)
    }
}

/// A payload: its length and its bytes.
pub(crate) fn put_data(d: &Data<'_>, out: &mut Vec<u8>) {
    let len = d.len();
    len.put(out);
    let at = out.len();
    out.resize(at + len as usize, 0);
    d.copy_to(0, &mut out[at..]);
}

/// An optional payload: 0, or 1 and the payload.
pub(crate) fn put_optional(d: &Option<Data<'_>>, out: &mut Vec<u8>) {
    match d {
        None => out.push(0),
        Some(d) => {
            out.push(1);
            put_data(d, out);
        }
    }
}

/// Reads fields from bytes.
pub(crate) struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    /// Where it reads next.
    pub(crate) fn at(&self) -> usize {
        self.at
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], WireError> {
        let end = self.at.checked_add(n).filter(|&e| e <= self.bytes.len());
        let Some(end) = end else {
            return Err(WireError::Truncated { at: self.at });
        };
        let b = &self.bytes[self.at..end];
        self.at = end;
        Ok(b)
    }

    pub(crate) fn data(&mut self) -> Result<Data<'a>, WireError> {
        let len = u32::get(self)?;
        Ok(Data::Bytes(self.take(len as usize)?))
    }

    pub(crate) fn optional(&mut self) -> Result<Option<Data<'a>>, WireError> {
        match u8::get(self)? {
            0 => Ok(None),
            _ => Ok(Some(self.data()?)),
        }
    }
}

/// Appends `cmd`'s record (its length, then the command) to `out`.
pub fn encode(cmd: &Cmd<Data<'_>>, out: &mut Vec<u8>) {
    let at = out.len();
    out.extend_from_slice(&[0; 4]);
    cmd.put(out);
    let len = (out.len() - at - 4) as u32;
    out[at..at + 4].copy_from_slice(&len.to_le_bytes());
}

/// A file's first bytes: [`MAGIC`] and this build's [`LIST_HASH`].
pub fn header() -> [u8; 16] {
    let mut h = [0; 16];
    h[..8].copy_from_slice(MAGIC);
    h[8..].copy_from_slice(&LIST_HASH.to_le_bytes());
    h
}

/// The commands of a file of commands (after its [`header`]), in order; each borrows its payloads
/// from `bytes`. A file written with another command list is refused.
pub fn commands(bytes: &[u8]) -> Result<Commands<'_>, WireError> {
    if bytes.len() < 16 || &bytes[..MAGIC.len()] != MAGIC {
        return Err(WireError::NotAStream);
    }
    let file = u64::from_le_bytes(bytes[8..16].try_into().expect("8 bytes"));
    if !reads_list(file) {
        return Err(WireError::OtherList {
            file,
            this: LIST_HASH,
        });
    }
    Ok(Commands {
        r: Reader { bytes, at: 16 },
        failed: false,
    })
}

/// The commands of a file, one record at a time ([`commands`]).
pub struct Commands<'a> {
    r: Reader<'a>,
    failed: bool,
}

impl<'a> Iterator for Commands<'a> {
    type Item = Result<Cmd<Data<'a>>, WireError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.failed || self.r.at == self.r.bytes.len() {
            return None;
        }
        let item = (|| {
            let start = self.r.at;
            let len = u32::get(&mut self.r)? as usize;
            let end = self
                .r
                .at
                .checked_add(len)
                .filter(|&end| end <= self.r.bytes.len())
                .ok_or(WireError::Truncated { at: start })?;
            let tag = u8::get(&mut self.r)?;
            let cmd = Cmd::get(tag, &mut self.r)?;
            if self.r.at != end {
                return Err(WireError::Length { at: start });
            }
            cmd.check()
                .map_err(|why| WireError::Payload { at: start, why })?;
            Ok(cmd)
        })();
        self.failed = item.is_err();
        Some(item)
    }
}

/// Every command of a file of commands carried out by `backend`, in order (the sync ones' replies
/// dropped); how many there were.
pub fn replay(bytes: &[u8], backend: &mut dyn Backend) -> Result<u64, WireError> {
    let mut n = 0;
    for cmd in commands(bytes)? {
        backend.execute(cmd?);
        n += 1;
    }
    Ok(n)
}

/// Object handles renamed by order of first use (1, 2, ..; 0 stays 0), a destroyed object's name
/// forgotten so an address used again is a new object: what two records are compared by when the
/// game's heap differs between them (a typed family moved out of it, ADR-0014 stage 2) and every
/// modelled object therefore lies at another address.
#[derive(Default)]
pub struct Names {
    names: std::collections::HashMap<u32, u32>,
    next: u32,
}

impl Names {
    /// `h`'s name.
    pub fn name(&mut self, h: u32) -> u32 {
        if h == 0 {
            return 0;
        }
        let next = &mut self.next;
        *self.names.entry(h).or_insert_with(|| {
            *next += 1;
            *next
        })
    }

    pub(crate) fn forget(&mut self, h: u32) {
        self.names.remove(&h);
    }

    /// A native section's packets ([`crate::native`]) with the handles they name renamed.
    pub(crate) fn put_packets(&mut self, d: &Data<'_>, out: &mut Vec<u8>) {
        let renamed = crate::native::map_handles(&d.bytes(), |h| self.name(h));
        crate::wire::put_data(&Data::Bytes(&renamed), out);
    }

    /// A payload of handles (whole words), each renamed.
    pub(crate) fn put_handles(&mut self, d: &Data<'_>, out: &mut Vec<u8>) {
        d.len().put(out);
        for w in d.to_words().iter() {
            self.name(*w).put(out);
        }
    }
}

/// The first command where two records differ ([`compare_renamed`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Difference {
    /// The command's place (0 the first).
    pub index: u64,
    /// The two commands as they read, `None` past a file's end.
    pub a: Option<String>,
    pub b: Option<String>,
}

/// One record after another from a file of commands, its header checked first.
struct Records<R> {
    from: R,
    record: Vec<u8>,
}

impl<R: std::io::Read> Records<R> {
    fn new(mut from: R) -> Result<Self, String> {
        let mut head = [0u8; 16];
        from.read_exact(&mut head)
            .map_err(|e| format!("no header: {e}"))?;
        if &head[..MAGIC.len()] != MAGIC {
            return Err(WireError::NotAStream.to_string());
        }
        let file = u64::from_le_bytes(head[8..].try_into().expect("8 bytes"));
        if !reads_list(file) {
            return Err(WireError::OtherList {
                file,
                this: LIST_HASH,
            }
            .to_string());
        }
        Ok(Records {
            from,
            record: Vec::new(),
        })
    }

    /// The next record's bytes (its command number first), `None` at the end of the file.
    fn next(&mut self) -> Result<Option<&[u8]>, String> {
        let mut len = [0u8; 4];
        match self.from.read_exact(&mut len) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(None),
            Err(e) => return Err(e.to_string()),
        }
        self.record.resize(u32::from_le_bytes(len) as usize, 0);
        self.from
            .read_exact(&mut self.record)
            .map_err(|e| format!("a record cut short: {e}"))?;
        Ok(Some(&self.record))
    }
}

/// A record's command read back (the whole record, or an error).
fn read_cmd(record: &[u8]) -> Result<Cmd<Data<'_>>, String> {
    let mut r = Reader {
        bytes: record,
        at: 0,
    };
    let tag = u8::get(&mut r).map_err(|e| e.to_string())?;
    let cmd = Cmd::get(tag, &mut r).map_err(|e| e.to_string())?;
    if r.at != record.len() {
        return Err(WireError::Length { at: 0 }.to_string());
    }
    Ok(cmd)
}

/// A record's command with its object handles renamed by first use ([`Names`]), read back from that encoding (kept
/// in `out`): what the per-draw digests see, so a buffer the heap put at another address draws the same.
fn rename<'a>(
    record: &[u8],
    names: &mut Names,
    out: &'a mut Vec<u8>,
) -> Result<Cmd<Data<'a>>, String> {
    let cmd = read_cmd(record)?;
    out.clear();
    cmd.put_renamed(out, names);
    read_cmd(out)
}

/// A record's command read back, with its encoding with handles renamed, and as it prints.
fn renamed(record: &[u8], names: &mut Names, out: &mut Vec<u8>) -> Result<String, String> {
    let cmd = read_cmd(record)?;
    out.clear();
    cmd.put_renamed(out, names);
    Ok(format!("{cmd:?}"))
}

/// How many of each command a file of commands holds and their bytes (each record's length word included), in the
/// command list's order, commands the file never uses left out: what tells two runs' streams apart by size.
pub fn command_counts(from: impl std::io::Read) -> Result<Vec<(&'static str, u64, u64)>, String> {
    let mut records = Records::new(from)?;
    let mut counts = vec![(0u64, 0u64); crate::cmd::NAMES.len()];
    while let Some(record) = records.next()? {
        let tag = *record.first().ok_or("an empty record")? as usize;
        let at = counts
            .get_mut(tag)
            .ok_or_else(|| format!("command number {tag} is not in the list"))?;
        at.0 += 1;
        at.1 += record.len() as u64 + 4;
    }
    Ok(crate::cmd::NAMES
        .iter()
        .zip(counts)
        .filter(|(_, (n, _))| *n > 0)
        .map(|(name, (n, bytes))| (*name, n, bytes))
        .collect())
}

/// How many draws each frame of a file of commands holds: one entry per `Present`, the draws since the one before
/// (`DrawPrimitive`, `DrawIndexedPrimitive`, `DrawPrimitiveUp`; a kept record's item is its draw, through
/// [`crate::Kept`] as [`draw_digests`] counts), then the draws after the last present. Two runs of the same route
/// compare frame by frame where per-draw digests stop at the first difference.
pub fn frame_draws(from: impl std::io::Read) -> Result<Vec<u32>, String> {
    let mut records = Records::new(from)?;
    let (mut names, mut buf) = (Names::default(), Vec::new());
    let mut count = crate::Kept::new(FrameDraws::default());
    while let Some(record) = records.next()? {
        count.execute(rename(record, &mut names, &mut buf)?);
    }
    let FrameDraws { mut frames, now } = count.into_inner();
    frames.push(now);
    Ok(frames)
}

/// [`frame_draws`]' count: the draws of each frame so far, and of this one.
#[derive(Default)]
struct FrameDraws {
    frames: Vec<u32>,
    now: u32,
}

impl Backend for FrameDraws {
    fn execute(&mut self, cmd: Cmd<Data<'_>>) -> crate::cmd::Reply {
        match cmd {
            Cmd::Present { .. } => self.frames.push(std::mem::take(&mut self.now)),
            Cmd::DrawPrimitive { .. }
            | Cmd::DrawIndexedPrimitive { .. }
            | Cmd::DrawPrimitiveUp { .. } => self.now += 1,
            _ => {}
        }
        crate::cmd::Reply::None
    }
}

/// Each draw's device-state digest ([`crate::StateDigest`]) of a file of commands, read one record at
/// a time: two runs whose streams differ only in states set again to the value they had (the device
/// layer leaving those out) give the same list, and any difference a draw could see gives another.
pub fn draw_digests(from: impl std::io::Read) -> Result<Vec<u64>, String> {
    draw_digests_as(from, crate::kept::Form::Old)
}

/// [`draw_digests`] with a check run's draws in `form` ([`crate::Kept`]): one check recording gives
/// the digests of its old form and of its items, which agree draw by draw when every item gave the
/// device what its draw gave it.
pub fn draw_digests_as(
    from: impl std::io::Read,
    form: crate::kept::Form,
) -> Result<Vec<u64>, String> {
    let mut records = Records::new(from)?;
    let (mut names, mut buf) = (Names::default(), Vec::new());
    let (digest, list) = crate::StateDigest::new();
    let mut digest = crate::Kept::with_form(digest, form);
    while let Some(record) = records.next()? {
        // Objects by their first use, not their handles: a run whose heap gave a buffer another address draws the same.
        digest.execute(rename(record, &mut names, &mut buf)?);
    }
    drop(digest);
    let list = list
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    Ok(list.clone())
}

/// Draw `n` (counted from 0) of a file of commands described in the open ([`crate::DrawSnapshot`]): what
/// [`draw_digests`] hashes for it, for saying which state two files' draws differ in. `None` when the file has fewer
/// draws. Reading stops at that draw. A kept record's item counts as its draw, as [`draw_digests`] counts it (through
/// [`crate::Kept`]: a stage-1 run's file counted without it would name another draw).
pub fn draw_snapshot(
    from: impl std::io::Read,
    n: usize,
) -> Result<Option<crate::DrawSnapshot>, String> {
    draw_snapshot_as(from, n, crate::kept::Form::Old)
}

/// [`draw_snapshot`] with a check run's draws in `form` (as [`draw_digests_as`]).
pub fn draw_snapshot_as(
    from: impl std::io::Read,
    n: usize,
    form: crate::kept::Form,
) -> Result<Option<crate::DrawSnapshot>, String> {
    let mut records = Records::new(from)?;
    let (mut names, mut buf) = (Names::default(), Vec::new());
    let (digest, _list) = crate::StateDigest::stopping_at(n);
    let mut digest = crate::Kept::with_form(digest, form);
    while let Some(record) = records.next()? {
        digest.execute(rename(record, &mut names, &mut buf)?);
        if let Some(s) = digest.inner().snapshot() {
            return Ok(Some(s.clone()));
        }
    }
    Ok(None)
}

/// Two files of commands (`NV_D3D9_RECORD`) compared command by command, each with its object
/// handles renamed in its own order of first use ([`Names`]): the same calls, states, payloads and
/// objects, with the objects at whatever addresses each run's heap gave them. Answers how many
/// commands compared alike and the first difference, if any (a file ending first is one).
pub fn compare_renamed(
    a: impl std::io::Read,
    b: impl std::io::Read,
) -> Result<(u64, Option<Difference>), String> {
    let (mut a, mut b) = (Records::new(a)?, Records::new(b)?);
    let (mut na, mut nb) = (Names::default(), Names::default());
    let (mut ea, mut eb) = (Vec::new(), Vec::new());
    let mut index = 0u64;
    loop {
        let ra = a
            .next()?
            .map(|r| renamed(r, &mut na, &mut ea))
            .transpose()?;
        let rb = b
            .next()?
            .map(|r| renamed(r, &mut nb, &mut eb))
            .transpose()?;
        match (ra, rb) {
            (None, None) => return Ok((index, None)),
            (Some(_), Some(_)) if ea == eb => index += 1,
            (a, b) => return Ok((index, Some(Difference { index, a, b }))),
        }
    }
}

/// What [`compare_renamed_ends_deferred`] found besides the first difference: how many objects ended
/// later in B than in A.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Deferred {
    pub later: u64,
}

/// One side of [`compare_renamed_ends_deferred`]: its records, names, the record's place, the
/// commands other than `Destroy` read so far, and each ended object's name with that count when it
/// ended (objects never named before their end counted apart).
struct Side<R> {
    records: Records<R>,
    names: Names,
    index: u64,
    drawn: u64,
    ended: std::collections::HashMap<u32, u64>,
    unnamed_ends: u64,
}

impl<R: std::io::Read> Side<R> {
    fn new(from: R) -> Result<Self, String> {
        Ok(Side {
            records: Records::new(from)?,
            names: Names::default(),
            index: 0,
            drawn: 0,
            ended: std::collections::HashMap::new(),
            unnamed_ends: 0,
        })
    }

    /// The next command other than `Destroy` (its place, its renamed encoding into `out`, how it
    /// prints); each `Destroy` before it noted and its name forgotten. `None` at the end.
    fn next(&mut self, out: &mut Vec<u8>) -> Result<Option<(u64, String)>, String> {
        loop {
            let Some(record) = self.records.next()? else {
                return Ok(None);
            };
            let at = self.index;
            self.index += 1;
            let mut r = Reader {
                bytes: record,
                at: 0,
            };
            let tag = u8::get(&mut r).map_err(|e| e.to_string())?;
            let cmd = Cmd::get(tag, &mut r).map_err(|e| e.to_string())?;
            if let Cmd::Destroy { object } = cmd {
                match self.names.names.get(&object).copied() {
                    Some(name) => {
                        self.ended.insert(name, self.drawn);
                    }
                    None => self.unnamed_ends += 1,
                }
                self.names.forget(object);
                continue;
            }
            let text = renamed(record, &mut self.names, out)?;
            self.drawn += 1;
            return Ok(Some((at, text)));
        }
    }
}

/// [`compare_renamed`] for a record made with the world's draw on the drawing thread (A the serial
/// run, B the posted one): there an object whose last reference the drawing side lets go of ends
/// only at the join (`engine_platform::d3d9draw`, "a release there that would end an object leaves
/// it to the join"), so its `Destroy` comes later in B, and an address the serial run hands out
/// again at once goes to a new object at another address in B. Neither changes a picture: the object
/// is dead to the game from its release on, and names are given by first use, so the new object has
/// the same name either way. So `Destroy` commands are left out of the command-by-command
/// comparison but checked apart: every object (by name) ended in one record is ended in the other,
/// never earlier in B (counted in commands other than `Destroy`), and a use of an object after its
/// `Destroy` still shows as a difference (the address is a new name on that side only). Answers the
/// commands other than `Destroy` that compared alike, the first difference (its place in A's
/// record, B's place in its text), and how many ends B deferred.
pub fn compare_renamed_ends_deferred(
    a: impl std::io::Read,
    b: impl std::io::Read,
) -> Result<(u64, Option<Difference>, Deferred), String> {
    let (mut a, mut b) = (Side::new(a)?, Side::new(b)?);
    let (mut ea, mut eb) = (Vec::new(), Vec::new());
    let mut alike = 0u64;
    loop {
        let ra = a.next(&mut ea)?;
        let rb = b.next(&mut eb)?;
        match (ra, rb) {
            (None, None) => break,
            (Some(_), Some(_)) if ea == eb => alike += 1,
            (ra, rb) => {
                let index = ra.as_ref().map_or(a.index, |r| r.0);
                return Ok((
                    alike,
                    Some(Difference {
                        index,
                        a: ra.map(|r| r.1),
                        b: rb.map(|r| format!("(B's command {}) {}", r.0, r.1)),
                    }),
                    Deferred::default(),
                ));
            }
        }
    }
    let ends = |what: String| {
        Ok((
            alike,
            Some(Difference {
                index: a.index,
                a: Some(what),
                b: None,
            }),
            Deferred::default(),
        ))
    };
    if a.unnamed_ends != b.unnamed_ends {
        return ends(format!(
            "objects never used before their end: {} in A, {} in B",
            a.unnamed_ends, b.unnamed_ends
        ));
    }
    let mut names: Vec<u32> = a.ended.keys().chain(b.ended.keys()).copied().collect();
    names.sort_unstable();
    names.dedup();
    let mut later = 0;
    for name in names {
        match (a.ended.get(&name), b.ended.get(&name)) {
            (Some(&at_a), Some(&at_b)) if at_b >= at_a => later += u64::from(at_b > at_a),
            (Some(&at_a), Some(&at_b)) => {
                return ends(format!(
                    "object {name} ended earlier in B (after {at_b} commands) than in A ({at_a})"
                ))
            }
            (at_a, at_b) => {
                return ends(format!(
                    "object {name} ended in one record only (A: {at_a:?}, B: {at_b:?})"
                ))
            }
        }
    }
    Ok((alike, None, Deferred { later }))
}

/// The 64-bit FNV-1a hash of `bytes` continued from `hash` (start with [`HASH_START`]).
pub(crate) fn hash(mut hash: u64, bytes: &[u8]) -> u64 {
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

pub(crate) const HASH_START: u64 = 0xcbf2_9ce4_8422_2325;

#[cfg(test)]
mod list_tests {
    use super::*;

    /// The list before `Packets` was added at its end is [`PATCHED_LIST_HASH`]'s, so its files read.
    #[test]
    fn the_list_before_the_packets_is_the_patched_list() {
        let old = &LIST[..LIST
            .rfind(", Packets")
            .expect("Packets is the last command")];
        assert_eq!(
            hash_const(old.as_bytes()),
            PATCHED_LIST_HASH,
            "{:#018x}",
            hash_const(old.as_bytes())
        );
    }
}
