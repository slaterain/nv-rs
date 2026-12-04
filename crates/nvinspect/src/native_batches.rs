//! `native-batches` (the program `src/bin/native-batches.rs`): every translated function that has
//! no native version yet, split into numbered batches that contributors claim. The batches live in
//! `NATIVE-BATCHES.md` at the top of the repository; this module finds the functions, groups them,
//! and reads and writes that file.
//!
//! - A translated function is a `// Translated from <address>` comment in `crates/*/src` (not this
//!   crate, not inside a `tests` folder). Its file is the file that holds the comment, its name the
//!   next `fn` after it. An address marked in more than one place counts once, in the first file of
//!   an `engine-` crate (`frame-model` repeats some), and is listed as a duplicate.
//! - A native function is an address that typed code registers: a `// Typed from <address>`
//!   comment in any of those files (the typed families live in `crates/engine-typed/src`,
//!   `crates/engine-core/src/typed` and two in `crates/engine-fallout-forms/src`), or an
//!   `entry!(0x..` in `crates/engine-typed/src`. Only that folder's `entry!`s count: the harness's
//!   own tests in `crates/engine-core/src/typed` register made-up addresses with it.
//! - A batch is 30 to 100 functions of one crate: one file, a slice of a file with more than 100
//!   (its first and last address, inclusive), or several smaller files of a folder together
//!   (running on into the next folders when a folder ends with fewer than 30). A part that names a
//!   file without a range covers every function marked in that file.
//! - Once written, a batch's ID and files never change: claims point at them. `write` keeps every
//!   batch in the file, refreshes the counts (a batch with none left is marked done, never removed),
//!   keeps the hand-written "Start here" list and "Earlier claim" column, and puts the functions left
//!   that no batch covers into new batches at the end of their crate's table.
//! - Translations are never removed, so a batch never loses functions: it covers at least as many
//!   as it had left when it was made, and each of its files (or slices) holds some. If not, a file
//!   was renamed, split or moved: `write` then writes nothing and names the batch, so its row can be
//!   pointed at the new file by hand before the moved functions could land in a new batch under a
//!   new ID.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

/// The batch file, at the top of the repository.
pub const DOC: &str = "NATIVE-BATCHES.md";
/// The fewest functions a batch is made with (a folder's or a crate's last few can be fewer).
pub const MIN: usize = 30;
/// The most functions a batch is made with.
pub const MAX: usize = 100;

/// The lines around the hand-written "Start here" list, which `write` keeps as it is.
const START_HERE: &str = "<!-- start-here -->";
const START_HERE_END: &str = "<!-- /start-here -->";
/// The list before anyone has written one.
const NO_START_HERE: &str = "Not chosen yet.";

const USAGE: &str =
    "usage: native-batches [--root DIR] write | show <batch ID> | summary | find <address>..";

/// A translated function: its address, the file its marker is in (from the repository's top, with
/// `/`), that file's crate, and the name of the `fn` under the marker (`?` when none was found).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Func {
    pub address: u32,
    pub file: String,
    pub crate_name: String,
    pub name: String,
}

/// What the source tree says: the translated functions, which addresses are native, the
/// addresses marked more than once, and the addresses a fix or extender may override.
#[derive(Debug, Default)]
pub struct Tree {
    /// One per address, in address order.
    pub funcs: Vec<Func>,
    pub native: BTreeSet<u32>,
    /// Addresses marked in more than one place, with each place's file (path order).
    pub duplicates: Vec<(u32, Vec<String>)>,
    /// `crates/engine-core/data/overridable.tsv`'s addresses.
    pub overridable: BTreeSet<u32>,
}

/// The first and last address (inclusive) of the functions a part covers; `None` for the whole file.
pub type Range = Option<(u32, u32)>;

/// One file, or the functions of a file from `first` to `last` (inclusive).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Part {
    pub file: String,
    pub range: Range,
}

/// A batch as written in the file: its ID, crate, parts, how many functions were left in it when it
/// was made, and the text of its "Earlier claim" cell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Batch {
    pub id: String,
    pub crate_name: String,
    pub parts: Vec<Part>,
    pub at_creation: usize,
    pub claim: String,
}

/// What the batch file holds that `write` keeps: the batches in file order and the "Start here"
/// list (`None` when the file has none).
#[derive(Debug, Default)]
pub struct Doc {
    pub batches: Vec<Batch>,
    pub start_here: Option<String>,
}

/// The address at the start of `s`: six to eight hex digits, with or without `0x` and `_`, ending
/// at a character that can't go on a word (`00a6db50`, `0x00a6_db50`, `00cc5f10(decompiled`).
pub fn leading_address(s: &str) -> Option<u32> {
    let s = s
        .strip_prefix("0x")
        .or_else(|| s.strip_prefix("0X"))
        .unwrap_or(s);
    if !s.starts_with(|c: char| c.is_ascii_hexdigit()) {
        return None;
    }
    let end = s
        .find(|c: char| !(c.is_ascii_hexdigit() || c == '_'))
        .unwrap_or(s.len());
    if s[end..].starts_with(char::is_alphanumeric) {
        return None;
    }
    let digits: String = s[..end].chars().filter(|&c| c != '_').collect();
    if !(6..=8).contains(&digits.len()) {
        return None;
    }
    u32::from_str_radix(&digits, 16).ok()
}

/// What follows `what` on a `//` or `///` comment line (after its indentation).
fn comment_after<'a>(line: &'a str, what: &str) -> Option<&'a str> {
    let rest = line.trim_start().strip_prefix("//")?;
    let rest = rest.strip_prefix('/').unwrap_or(rest);
    rest.trim_start().strip_prefix(what)
}

/// The name of the first `fn` in `lines` outside comments (within 60 lines), or `?`.
fn fn_name_after(lines: &[&str]) -> String {
    for line in lines.iter().take(60) {
        let code = line.trim_start();
        if code.starts_with("//") {
            continue;
        }
        let code = code.split("//").next().unwrap_or("");
        let mut from = 0;
        while let Some(k) = code[from..].find("fn ") {
            let at = from + k;
            from = at + 3;
            if code[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_') {
                continue;
            }
            let name: String = code[from..]
                .trim_start()
                .chars()
                .take_while(|&c| c.is_alphanumeric() || c == '_')
                .collect();
            if !name.is_empty() {
                return name;
            }
        }
    }
    "?".to_string()
}

/// Each `// Translated from <address>` in `text`: the address and the name of the `fn` under it.
pub fn translated_markers(text: &str) -> Vec<(u32, String)> {
    let lines: Vec<&str> = text.lines().collect();
    lines
        .iter()
        .enumerate()
        .filter_map(|(i, line)| {
            let address = leading_address(comment_after(line, "Translated from ")?)?;
            Some((address, fn_name_after(&lines[i + 1..])))
        })
        .collect()
}

/// Each `// Typed from <address>` in `text`.
pub fn typed_markers(text: &str) -> Vec<u32> {
    text.lines()
        .filter_map(|line| leading_address(comment_after(line, "Typed from ")?))
        .collect()
}

/// The address of each `entry!(0x..` in `text` outside comments, on the same line or a later one
/// (rustfmt puts a long one's address on the next line).
pub fn entry_addresses(text: &str) -> Vec<u32> {
    const MACRO: &str = "entry!(";
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(k) = text[from..].find(MACRO) {
        let at = from + k;
        from = at + MACRO.len();
        if text[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_') {
            continue;
        }
        let line_start = text[..at].rfind('\n').map_or(0, |n| n + 1);
        if text[line_start..at].contains("//") {
            continue;
        }
        let rest = text[from..].trim_start();
        if rest.starts_with("0x") {
            found.extend(leading_address(rest));
        }
    }
    found
}

/// The addresses in the first column of `overridable.tsv`.
pub fn overridable_addresses(tsv: &str) -> BTreeSet<u32> {
    tsv.lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| leading_address(line.split('\t').next()?.trim()))
        .collect()
}

/// The crate whose translated functions `rel` (a path from the repository's top, with `/`) may
/// hold: `crates/<crate>/src/**.rs`, not this crate and not inside a `tests` folder.
fn translated_crate(rel: &str) -> Option<&str> {
    let (crate_name, rest) = rel.strip_prefix("crates/")?.split_once('/')?;
    let rest = rest.strip_prefix("src/")?;
    if crate_name == "nvinspect" || !rest.ends_with(".rs") || rest.split('/').any(|c| c == "tests")
    {
        return None;
    }
    Some(crate_name)
}

/// Builds a [`Tree`] one source file at a time.
#[derive(Default)]
pub struct TreeBuilder {
    /// Each place an address is marked: (file, crate, fn name).
    marked: BTreeMap<u32, Vec<(String, String, String)>>,
    native: BTreeSet<u32>,
}

impl TreeBuilder {
    /// Reads one file: `rel` is its path from the repository's top, with `/`.
    pub fn add(&mut self, rel: &str, text: &str) {
        let Some(crate_name) = translated_crate(rel) else {
            return;
        };
        for (address, name) in translated_markers(text) {
            self.marked.entry(address).or_default().push((
                rel.to_string(),
                crate_name.to_string(),
                name,
            ));
        }
        self.native.extend(typed_markers(text));
        if rel.starts_with("crates/engine-typed/src/") {
            self.native.extend(entry_addresses(text));
        }
    }

    /// The tree, with `overridable` the text of `overridable.tsv`.
    pub fn finish(self, overridable: &str) -> Tree {
        let mut funcs = Vec::with_capacity(self.marked.len());
        let mut duplicates = Vec::new();
        for (address, mut places) in self.marked {
            places.sort();
            if places.len() > 1 {
                duplicates.push((address, places.iter().map(|p| p.0.clone()).collect()));
            }
            let home = places
                .iter()
                .position(|p| p.1.starts_with("engine-"))
                .unwrap_or(0);
            let (file, crate_name, name) = places.swap_remove(home);
            funcs.push(Func {
                address,
                file,
                crate_name,
                name,
            });
        }
        Tree {
            funcs,
            native: self.native,
            duplicates,
            overridable: overridable_addresses(overridable),
        }
    }
}

/// Reads the source tree under `root` (the repository's top).
pub fn scan(root: &Path) -> Result<Tree, String> {
    let mut builder = TreeBuilder::default();
    for (name, path) in sorted_dir(&root.join("crates"))? {
        let src = path.join("src");
        if name != "nvinspect" && src.is_dir() {
            walk(&src, &format!("crates/{name}/src"), &mut builder)?;
        }
    }
    let overridable = root.join("crates/engine-core/data/overridable.tsv");
    let overridable =
        fs::read_to_string(&overridable).map_err(|e| format!("{}: {e}", overridable.display()))?;
    Ok(builder.finish(&overridable))
}

/// The entries of `dir` by name.
fn sorted_dir(dir: &Path) -> Result<Vec<(String, std::path::PathBuf)>, String> {
    let read = fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut entries = Vec::new();
    for entry in read {
        let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
        entries.push((
            entry.file_name().to_string_lossy().into_owned(),
            entry.path(),
        ));
    }
    entries.sort();
    Ok(entries)
}

/// Reads every `.rs` file under `dir` (whose path from the repository's top is `rel`) into
/// `builder`, skipping `tests` folders.
fn walk(dir: &Path, rel: &str, builder: &mut TreeBuilder) -> Result<(), String> {
    for (name, path) in sorted_dir(dir)? {
        let rel = format!("{rel}/{name}");
        if path.is_dir() {
            if name != "tests" {
                walk(&path, &rel, builder)?;
            }
        } else if name.ends_with(".rs") {
            let text = fs::read_to_string(path).map_err(|e| format!("{rel}: {e}"))?;
            builder.add(&rel, &text);
        }
    }
    Ok(())
}

/// A crate's short name in batch IDs: without `engine-fallout-` or `engine-`.
pub fn short_name(crate_name: &str) -> &str {
    crate_name
        .strip_prefix("engine-fallout-")
        .or_else(|| crate_name.strip_prefix("engine-"))
        .unwrap_or(crate_name)
}

/// Whether `id` is a batch ID: a lowercase name, `-` and a number of at least three digits.
fn is_batch_id(id: &str) -> bool {
    id.rsplit_once('-').is_some_and(|(name, number)| {
        number.len() >= 3
            && number.bytes().all(|c| c.is_ascii_digit())
            && name.starts_with(|c: char| c.is_ascii_lowercase())
            && name
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
    })
}

/// The number of `id` when it is one of `short`'s batches.
fn number_of(id: &str, short: &str) -> Option<usize> {
    id.strip_prefix(short)?.strip_prefix('-')?.parse().ok()
}

/// A group of parts and the number of functions they hold.
type Group = (Vec<Part>, usize);

/// Puts `pending` (small files under 30 together) into the last group of `made` that stays at most
/// 100 with it, if there is one.
fn place_small(made: &mut [Group], pending: &mut Group) {
    if let Some(group) = made.iter_mut().rev().find(|g| g.1 + pending.1 <= MAX) {
        group.0.append(&mut pending.0);
        group.1 += pending.1;
        pending.1 = 0;
    }
}

/// New batches for `funcs` (functions of `crate_name` that no batch covers), numbered from `first`.
/// Folders in path order, and in each folder its files in path order: a file with 30 to 100 is one
/// batch; a file with more is cut into near-equal slices of at most 100 by address; files with fewer
/// than 30 are put together, in order, while the group stays at most 100. A folder's last group under
/// 30 goes into the folder's last batch that stays at most 100, or else on into the next folder; the
/// crate's last one goes into its last batch that stays at most 100, or else is a batch of its own.
/// A file in `named` (one that earlier batches already name) goes in as the range of its functions
/// here, never as the whole file.
pub fn group(
    crate_name: &str,
    first: usize,
    funcs: &[&Func],
    named: &BTreeSet<&str>,
) -> Vec<Batch> {
    let mut folders: BTreeMap<&str, BTreeMap<&str, Vec<u32>>> = BTreeMap::new();
    for f in funcs {
        let folder = f.file.rsplit_once('/').map_or("", |(dir, _)| dir);
        folders
            .entry(folder)
            .or_default()
            .entry(f.file.as_str())
            .or_default()
            .push(f.address);
    }
    let whole = |file: &str, addresses: &[u32]| Part {
        file: file.to_string(),
        range: if named.contains(file) {
            Some((addresses[0], addresses[addresses.len() - 1]))
        } else {
            None
        },
    };
    let mut made: Vec<Group> = Vec::new();
    let mut pending: Group = (Vec::new(), 0);
    for files in folders.values() {
        let folder_start = made.len();
        for (&file, addresses) in files {
            let mut addresses = addresses.clone();
            addresses.sort_unstable();
            addresses.dedup();
            let n = addresses.len();
            if n > MAX {
                let slices = n.div_ceil(MAX);
                let mut start = 0;
                for i in 0..slices {
                    let len = n / slices + usize::from(i < n % slices);
                    let slice = &addresses[start..start + len];
                    let part = Part {
                        file: file.to_string(),
                        range: Some((slice[0], slice[len - 1])),
                    };
                    made.push((vec![part], len));
                    start += len;
                }
            } else if n >= MIN {
                made.push((vec![whole(file, &addresses)], n));
            } else {
                if pending.1 + n > MAX {
                    made.push(std::mem::take(&mut pending));
                }
                pending.0.push(whole(file, &addresses));
                pending.1 += n;
            }
        }
        if pending.1 >= MIN {
            made.push(std::mem::take(&mut pending));
        } else if pending.1 > 0 {
            place_small(&mut made[folder_start..], &mut pending);
        }
    }
    if pending.1 > 0 {
        place_small(&mut made, &mut pending);
        if pending.1 > 0 {
            made.push(pending);
        }
    }
    let short = short_name(crate_name);
    made.into_iter()
        .enumerate()
        .map(|(i, (mut parts, n))| {
            parts.sort();
            Batch {
                id: format!("{short}-{:03}", first + i),
                crate_name: crate_name.to_string(),
                parts,
                at_creation: n,
                claim: String::new(),
            }
        })
        .collect()
}

/// For each of `funcs`, the index in `batches` of the first batch that covers it.
fn assign(batches: &[Batch], funcs: &[Func]) -> Vec<Option<usize>> {
    let mut by_file: BTreeMap<&str, Vec<(usize, Range)>> = BTreeMap::new();
    for (i, batch) in batches.iter().enumerate() {
        for part in &batch.parts {
            by_file
                .entry(part.file.as_str())
                .or_default()
                .push((i, part.range));
        }
    }
    funcs
        .iter()
        .map(|f| {
            by_file
                .get(f.file.as_str())?
                .iter()
                .find(|(_, range)| match range {
                    None => true,
                    Some((first, last)) => *first <= f.address && f.address <= *last,
                })
                .map(|(i, _)| *i)
        })
        .collect()
}

/// `kept` (the batches already written, in file order) and, after them, new batches for the
/// functions left that none of them covers.
pub fn plan(tree: &Tree, kept: Vec<Batch>) -> Vec<Batch> {
    let owner = assign(&kept, &tree.funcs);
    let mut loose: BTreeMap<&str, Vec<&Func>> = BTreeMap::new();
    for (f, owner) in tree.funcs.iter().zip(&owner) {
        if owner.is_none() && !tree.native.contains(&f.address) {
            loose.entry(f.crate_name.as_str()).or_default().push(f);
        }
    }
    let named: BTreeSet<&str> = kept
        .iter()
        .flat_map(|b| b.parts.iter().map(|p| p.file.as_str()))
        .collect();
    let mut added = Vec::new();
    for (crate_name, funcs) in loose {
        let short = short_name(crate_name);
        let next = kept
            .iter()
            .filter_map(|b| number_of(&b.id, short))
            .max()
            .unwrap_or(0)
            + 1;
        added.extend(group(crate_name, next, &funcs, &named));
    }
    let mut batches = kept;
    batches.extend(added);
    batches
}

/// What a batch holds now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Count {
    /// Functions it covers.
    pub covered: usize,
    /// Of those, the ones still without a native version.
    pub left: usize,
    /// Of those left, the ones in `overridable.tsv`.
    pub overridable: usize,
}

/// Each batch's [`Count`], and each function's batch.
fn counts(tree: &Tree, batches: &[Batch]) -> (Vec<Count>, Vec<Option<usize>>) {
    let owner = assign(batches, &tree.funcs);
    let mut counts = vec![Count::default(); batches.len()];
    for (f, owner) in tree.funcs.iter().zip(&owner) {
        let Some(i) = *owner else { continue };
        counts[i].covered += 1;
        if !tree.native.contains(&f.address) {
            counts[i].left += 1;
            if tree.overridable.contains(&f.address) {
                counts[i].overridable += 1;
            }
        }
    }
    (counts, owner)
}

/// `n` with a comma every three digits.
fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// A batch's parts as its table cell writes them: each file in backticks, from its crate's `src`
/// folder, then its range if it has one; a file in the same folder as the one before it by its name
/// only (a file at the top of `src` after one in a folder as `./name`).
fn parts_text(crate_name: &str, parts: &[Part]) -> String {
    let prefix = format!("crates/{crate_name}/src/");
    let mut folder: Option<&str> = None;
    let mut items = Vec::with_capacity(parts.len());
    for part in parts {
        let rel = part.file.strip_prefix(&prefix).unwrap_or(&part.file);
        let (dir, name) = rel.rsplit_once('/').unwrap_or(("", rel));
        let shown = if folder == Some(dir) {
            name.to_string()
        } else if dir.is_empty() && folder.is_some() {
            format!("./{name}")
        } else {
            rel.to_string()
        };
        folder = Some(dir);
        items.push(match part.range {
            None => format!("`{shown}`"),
            Some((first, last)) => format!("`{shown}` {first:08x}-{last:08x}"),
        });
    }
    items.join(", ")
}

/// Per crate: (translated, native) functions.
fn per_crate(tree: &Tree) -> BTreeMap<&str, (usize, usize)> {
    let mut crates: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for f in &tree.funcs {
        let entry = crates.entry(f.crate_name.as_str()).or_default();
        entry.0 += 1;
        if tree.native.contains(&f.address) {
            entry.1 += 1;
        }
    }
    crates
}

/// The batch file for `tree`, `batches` (from [`plan`]) and the "Start here" list.
pub fn render(tree: &Tree, batches: &[Batch], start_here: &str) -> String {
    let (counts, _) = counts(tree, batches);
    let crates = per_crate(tree);
    let mut by_crate: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, batch) in batches.iter().enumerate() {
        by_crate
            .entry(batch.crate_name.as_str())
            .or_default()
            .push(i);
    }
    let (translated, native) = crates
        .values()
        .fold((0, 0), |(t, n), (ct, cn)| (t + ct, n + cn));
    let done = counts.iter().filter(|c| c.left == 0).count();

    let mut out = String::new();
    out.push_str("# Native batches\n\n");
    out.push_str(
        "<!-- Written by `cargo run -p nvinspect --bin native-batches -- write` \
         (crates/nvinspect/src/native_batches.rs). A rerun keeps every batch's ID and files, the \
         \"Start here\" list and the \"Earlier claim\" column, refreshes the counts and adds new \
         batches at the end of a crate's table. Edit only the list and that column by hand (and a \
         batch's files when `write` asks for it). -->\n\n",
    );
    out.push_str(INTRO);
    let _ = writeln!(
        out,
        "\nAt the last refresh: {} translated functions, {} of them native, {} left, in {} batches \
         ({} done).\n",
        thousands(translated),
        thousands(native),
        thousands(translated - native),
        thousands(batches.len()),
        thousands(done),
    );
    out.push_str("| Crate | Translated | Native | Left | Batches | Done |\n");
    out.push_str("| --- | ---: | ---: | ---: | ---: | ---: |\n");
    let mut names: BTreeSet<&str> = crates.keys().copied().collect();
    names.extend(by_crate.keys().copied());
    for name in &names {
        let (t, n) = crates.get(name).copied().unwrap_or_default();
        let ids = by_crate.get(name).map_or(&[][..], Vec::as_slice);
        let crate_done = ids.iter().filter(|&&i| counts[i].left == 0).count();
        let _ = writeln!(
            out,
            "| [`{name}`](#{name}) | {} | {} | {} | {} | {} |",
            thousands(t),
            thousands(n),
            thousands(t - n),
            thousands(ids.len()),
            thousands(crate_done),
        );
    }
    let _ = writeln!(
        out,
        "| All | {} | {} | {} | {} | {} |\n",
        thousands(translated),
        thousands(native),
        thousands(translated - native),
        thousands(batches.len()),
        thousands(done),
    );
    out.push_str("## Start here\n\n");
    out.push_str(START_HERE);
    out.push('\n');
    out.push_str(start_here.trim_matches('\n'));
    out.push('\n');
    out.push_str(START_HERE_END);
    out.push('\n');
    for (name, ids) in &by_crate {
        let _ = writeln!(out, "\n## {name}\n");
        let _ = writeln!(out, "Files are under `crates/{name}/src/`.\n");
        out.push_str("| Batch | Files | Left / at creation | Overridable | Earlier claim |\n");
        out.push_str("| --- | --- | --- | ---: | --- |\n");
        for &i in ids {
            let batch = &batches[i];
            let count = counts[i];
            let files = parts_text(&batch.crate_name, &batch.parts);
            let left = if count.left == 0 {
                format!("done (0 / {})", batch.at_creation)
            } else {
                format!("{} / {}", count.left, batch.at_creation)
            };
            let _ = writeln!(
                out,
                "| {} | {files} | {left} | {} | {} |",
                batch.id, count.overridable, batch.claim
            );
        }
    }
    out
}

/// The text under the title.
const INTRO: &str = "\
Every function of `FalloutNV.exe` is translated into Rust, and each is being rewritten as native
Rust ([Turning the game native](CONTRIBUTING.md#turning-the-game-native)). This file splits every
function that has no native version yet into numbered batches. A batch is what you claim and what
one pull request converts: 30 to 100 functions of one crate, as one file, a slice of a big file (its
first and last address), or several small files of one folder (running on into the next folders
when a folder ends with fewer than 30; a crate's last few can be fewer than 30).

- **Pick a batch.** [Start here](#start-here) lists the batches with the hottest functions still
  without a native version; the tables below hold every batch, crate by crate.
- **See its functions.** From the repository's top folder,
  `cargo run -p nvinspect --bin native-batches -- show <batch ID>` lists the functions of the batch
  still without a native version (address, file, function). The counts here are from the last
  refresh, so run it first: if it lists nothing, the batch was finished since. `summary` gives the
  counts per crate; `find <address>` names the batch that holds a function.
- **Claim it.** Search the issues for its ID. If no open issue claims it, open one titled
  `Native: <batch ID>` with `Claiming this` and your branch name. One open claim per person; the
  rules are in [Batches for native code](CONTRIBUTING.md#batches-for-native-code).
- **The columns.** *Files*: from the crate's `src` folder; a name alone is in the folder of the file
  before it, and a range is a slice's first and last address. *Left / at creation*: functions still
  without a native version, and how many the batch had when it was made (*done* when none is left).
  *Overridable*: functions left in it that a fix or a built-in extender may replace
  (`crates/engine-core/data/overridable.tsv`): call those with `e.call` and keep their extender
  checks ([How to convert a file](CONTRIBUTING.md#how-to-convert-a-file), step 3). *Earlier claim*:
  an open issue from before batches that claims one of its files; that claim still holds, so ask
  there first.
- **Refreshing.** `cargo run -p nvinspect --bin native-batches -- write` refreshes the counts; do it
  in a pull request of its own, not in a batch's (they would conflict). Batch IDs and files never
  change, and functions that no batch covers go into new batches at the end of their crate's table.
  If a batch has lost functions (a file renamed, split or moved), `write` writes nothing and names
  the batch and the file: change that batch's files here to where its functions are now, then run
  it again.
";

/// One table cell of parts back into parts, for a batch of `crate_name` ([`parts_text`]'s form).
fn parse_parts(cell: &str, crate_name: &str) -> Result<Vec<Part>, String> {
    let mut parts = Vec::new();
    let mut folder = String::new();
    for item in cell.split(',') {
        let item = item.trim();
        let Some((shown, after)) = item.strip_prefix('`').and_then(|rest| rest.split_once('`'))
        else {
            return Err(format!("`{item}` is not a file in backticks"));
        };
        let rel = if let Some(name) = shown.strip_prefix("./") {
            folder.clear();
            name.to_string()
        } else if let Some((dir, _)) = shown.rsplit_once('/') {
            folder = dir.to_string();
            shown.to_string()
        } else if folder.is_empty() {
            shown.to_string()
        } else {
            format!("{folder}/{shown}")
        };
        let after = after.trim();
        let range = if after.is_empty() {
            None
        } else {
            let hex = |s: &str| u32::from_str_radix(s.trim(), 16).ok();
            let range = after
                .split_once('-')
                .and_then(|(first, last)| Some((hex(first)?, hex(last)?)));
            match range {
                Some((first, last)) if first <= last => Some((first, last)),
                _ => return Err(format!("`{after}` is not an address range")),
            }
        };
        parts.push(Part {
            file: format!("crates/{crate_name}/src/{rel}"),
            range,
        });
    }
    Ok(parts)
}

/// A table row back into a batch; `None` when the line is not a batch's row.
fn parse_row(line: &str, section: Option<&str>) -> Result<Option<Batch>, String> {
    let Some(inner) = line.trim().strip_prefix('|') else {
        return Ok(None);
    };
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    let cells: Vec<&str> = inner.split('|').collect();
    let id = cells[0].trim();
    if !is_batch_id(id) {
        return Ok(None);
    }
    let Some(crate_name) = section else {
        return Err(format!("batch {id} is under no crate's heading"));
    };
    if cells.len() < 5 {
        return Err(format!("batch {id}'s row has {} cells, not 5", cells.len()));
    }
    let parts = parse_parts(cells[1], crate_name).map_err(|e| format!("batch {id}: {e}"))?;
    let at_creation = cells[2]
        .trim()
        .trim_end_matches(')')
        .rsplit('/')
        .next()
        .and_then(|n| n.trim().parse().ok())
        .ok_or_else(|| format!("batch {id}: `{}` has no count at creation", cells[2].trim()))?;
    Ok(Some(Batch {
        id: id.to_string(),
        crate_name: crate_name.to_string(),
        parts,
        at_creation,
        claim: cells[4..].join("|").trim().to_string(),
    }))
}

/// Reads a batch file back: its batches in order and its "Start here" list.
pub fn parse(text: &str) -> Result<Doc, String> {
    let mut doc = Doc::default();
    let mut ids = BTreeSet::new();
    let mut section: Option<String> = None;
    let mut start_here: Option<Vec<&str>> = None;
    for (i, line) in text.lines().enumerate() {
        if let Some(lines) = start_here.as_mut() {
            if line.trim() == START_HERE_END {
                doc.start_here = Some(lines.join("\n"));
                start_here = None;
            } else {
                lines.push(line);
            }
            continue;
        }
        if line.trim() == START_HERE {
            start_here = Some(Vec::new());
            continue;
        }
        if let Some(heading) = line.strip_prefix("## ") {
            section = Some(heading.trim().trim_matches('`').to_string());
            continue;
        }
        let batch =
            parse_row(line, section.as_deref()).map_err(|e| format!("{DOC}:{}: {e}", i + 1))?;
        if let Some(batch) = batch {
            if !ids.insert(batch.id.clone()) {
                return Err(format!(
                    "{DOC}:{}: batch {} is listed twice",
                    i + 1,
                    batch.id
                ));
            }
            doc.batches.push(batch);
        }
    }
    if start_here.is_some() {
        return Err(format!("{DOC}: `{START_HERE}` has no `{START_HERE_END}`"));
    }
    Ok(doc)
}

/// The new batch file for `tree` and the old one's `doc`, and a line saying what changed.
/// Refused, writing nothing, when a batch covers fewer functions than when it was made (see
/// [`shrunk`]).
pub fn write_text(tree: &Tree, doc: Doc) -> Result<(String, String), String> {
    let lost = shrunk(tree, &doc.batches);
    if !lost.is_empty() {
        return Err(format!(
            "nothing written: batches below have lost functions. Translations are never removed, \
             so their files were renamed, split or moved: point each batch's files in {DOC} at \
             where its functions are now, then run write again (the functions would otherwise go \
             into new batches under new IDs).\n{}",
            lost.join("\n")
        ));
    }
    let kept = doc.batches.len();
    let batches = plan(tree, doc.batches);
    let text = render(
        tree,
        &batches,
        doc.start_here.as_deref().unwrap_or(NO_START_HERE),
    );
    let (counts, _) = counts(tree, &batches);
    let left: usize = counts.iter().map(|c| c.left).sum();
    let done = counts.iter().filter(|c| c.left == 0).count();
    let report = format!(
        "{DOC}: {} batches ({} new, {} done), {} functions left in them\n",
        batches.len(),
        batches.len() - kept,
        done,
        left
    );
    Ok((text, report))
}

/// One line for each batch that has lost functions: one that covers fewer functions (native or not)
/// than it had left when it was made, or one of whose files (or slices) holds none.
pub fn shrunk(tree: &Tree, batches: &[Batch]) -> Vec<String> {
    let (counts, _) = counts(tree, batches);
    let mut by_file: BTreeMap<&str, Vec<u32>> = BTreeMap::new();
    for f in &tree.funcs {
        by_file.entry(f.file.as_str()).or_default().push(f.address);
    }
    let mut lines = Vec::new();
    for (batch, count) in batches.iter().zip(&counts) {
        let empty: Vec<&str> = batch
            .parts
            .iter()
            .filter(|p| {
                !by_file.get(p.file.as_str()).is_some_and(|addresses| {
                    addresses.iter().any(|&a| match p.range {
                        None => true,
                        Some((first, last)) => first <= a && a <= last,
                    })
                })
            })
            .map(|p| p.file.as_str())
            .collect();
        if empty.is_empty() && count.covered >= batch.at_creation {
            continue;
        }
        let empty = if empty.is_empty() {
            String::new()
        } else {
            format!("; none of them in {}", empty.join(", "))
        };
        lines.push(format!(
            "  {} covers {} functions, {} when it was made{empty}",
            batch.id, count.covered, batch.at_creation
        ));
    }
    lines
}

/// The functions of batch `id` still without a native version.
pub fn show(tree: &Tree, batches: &[Batch], id: &str) -> Result<String, String> {
    let Some(index) = batches.iter().position(|b| b.id == id) else {
        return Err(format!("no batch `{id}` in {DOC}"));
    };
    let (counts, owner) = counts(tree, batches);
    let batch = &batches[index];
    let count = counts[index];
    let mut left: Vec<&Func> = tree
        .funcs
        .iter()
        .zip(&owner)
        .filter(|(f, owner)| **owner == Some(index) && !tree.native.contains(&f.address))
        .map(|(f, _)| f)
        .collect();
    left.sort_by(|a, b| (&a.file, a.address).cmp(&(&b.file, b.address)));
    let mut out = String::new();
    let _ = writeln!(
        out,
        "{} ({}): {} left of {} at creation; {} of the {} functions it covers are native",
        batch.id,
        batch.crate_name,
        count.left,
        batch.at_creation,
        count.covered - count.left,
        count.covered
    );
    for part in &batch.parts {
        match part.range {
            None => {
                let _ = writeln!(out, "  {}", part.file);
            }
            Some((first, last)) => {
                let _ = writeln!(out, "  {} {first:08x}-{last:08x}", part.file);
            }
        }
    }
    if !batch.claim.is_empty() {
        let _ = writeln!(out, "  earlier claim: {}", batch.claim);
    }
    for f in left {
        let note = if tree.overridable.contains(&f.address) {
            "  (overridable: call it with e.call, keep its extender checks)"
        } else {
            ""
        };
        let _ = writeln!(out, "{:08x}  {}  {}{note}", f.address, f.file, f.name);
    }
    Ok(out)
}

/// Where each of `addresses` is: its file and function, whether it is native, and its batch.
pub fn find(tree: &Tree, batches: &[Batch], addresses: &[u32]) -> String {
    let (_, owner) = counts(tree, batches);
    let mut out = String::new();
    for &address in addresses {
        let native = tree.native.contains(&address);
        let Ok(k) = tree.funcs.binary_search_by_key(&address, |f| f.address) else {
            let what = if native {
                "native, but no translated function is marked there"
            } else {
                "no translated function is marked there"
            };
            let _ = writeln!(out, "{address:08x}  {what}");
            continue;
        };
        let f = &tree.funcs[k];
        let state = if native { "native" } else { "not native" };
        let batch = match owner[k] {
            Some(i) => batches[i].id.as_str(),
            None if native => "in no batch (none needed)",
            None => "in no batch yet (`write` adds one)",
        };
        let overridable = if tree.overridable.contains(&address) {
            ", overridable"
        } else {
            ""
        };
        let _ = writeln!(
            out,
            "{address:08x}  {}  {}  {state}{overridable}  {batch}",
            f.file, f.name
        );
    }
    out
}

/// Per crate: translated, native and left; the totals; the batches if there is a batch file; and
/// the addresses marked more than once.
pub fn summary(tree: &Tree, batches: Option<&[Batch]>) -> String {
    let crates = per_crate(tree);
    let mut out = String::new();
    let _ = writeln!(
        out,
        "{:<32} {:>10} {:>10} {:>10}",
        "crate", "translated", "native", "left"
    );
    let (mut translated, mut native) = (0, 0);
    for (name, (t, n)) in &crates {
        let _ = writeln!(out, "{name:<32} {t:>10} {n:>10} {:>10}", t - n);
        translated += t;
        native += n;
    }
    let _ = writeln!(
        out,
        "{:<32} {translated:>10} {native:>10} {:>10}",
        "total",
        translated - native
    );
    let known: BTreeSet<u32> = tree.funcs.iter().map(|f| f.address).collect();
    let stray: Vec<String> = tree
        .native
        .difference(&known)
        .map(|a| format!("{a:08x}"))
        .collect();
    let _ = writeln!(
        out,
        "native addresses with no translated function: {}{}",
        stray.len(),
        if stray.is_empty() {
            String::new()
        } else {
            format!(" ({})", stray.join(" "))
        }
    );
    if let Some(batches) = batches {
        let (counts, owner) = counts(tree, batches);
        let loose = tree
            .funcs
            .iter()
            .zip(&owner)
            .filter(|(f, owner)| owner.is_none() && !tree.native.contains(&f.address))
            .count();
        let _ = writeln!(
            out,
            "{DOC}: {} batches, {} done; {loose} functions left that no batch covers (`write` puts \
             them in new batches)",
            batches.len(),
            counts.iter().filter(|c| c.left == 0).count()
        );
        let lost = shrunk(tree, batches);
        if !lost.is_empty() {
            let _ = writeln!(
                out,
                "batches that have lost functions (renamed, split or moved files; `write` refuses \
                 until their files are fixed):\n{}",
                lost.join("\n")
            );
        }
    }
    if !tree.duplicates.is_empty() {
        let _ = writeln!(
            out,
            "marked in more than one place ({}; counted once, in the first file of an engine- crate):",
            tree.duplicates.len()
        );
        for (address, files) in &tree.duplicates {
            let _ = writeln!(out, "  {address:08x}  {}", files.join("  "));
        }
    }
    out
}

/// The batch file's batches and list, or nothing when there is no file yet.
fn read_doc(path: &Path) -> Result<Doc, String> {
    match fs::read_to_string(path) {
        Ok(text) => parse(&text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Doc::default()),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// Runs one command (`args` without the program's name) on the repository at `root`; what it prints.
pub fn run(root: &Path, args: &[String]) -> Result<String, String> {
    let path = root.join(DOC);
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["write"] => {
            let tree = scan(root)?;
            let (text, report) = write_text(&tree, read_doc(&path)?)?;
            fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
            Ok(report)
        }
        ["show", id] => show(&scan(root)?, &read_doc(&path)?.batches, id),
        ["summary"] => {
            let tree = scan(root)?;
            let batches = path.exists().then(|| read_doc(&path)).transpose()?;
            Ok(summary(
                &tree,
                batches.as_ref().map(|d| d.batches.as_slice()),
            ))
        }
        ["find", addresses @ ..] if !addresses.is_empty() => {
            let mut parsed = Vec::new();
            for a in addresses {
                parsed.push(leading_address(a).ok_or_else(|| format!("`{a}` is not an address"))?);
            }
            Ok(find(&scan(root)?, &read_doc(&path)?.batches, &parsed))
        }
        _ => Err(USAGE.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A translated source file: `n` marked functions from `first`, 16 bytes apart.
    fn source(first: u32, n: u32) -> String {
        (0..n)
            .map(|i| {
                let a = first + 16 * i;
                format!(
                    "// Translated from {a:08x} (decompiled, FalloutNV.exe 1.4.0.525)\n\
                     pub fn fn_{a:08x}(e: &mut Engine) {{}}\n\n"
                )
            })
            .collect()
    }

    /// A tree from (path, text) pairs, with no overridable addresses.
    fn tree(files: &[(&str, String)]) -> Tree {
        tree_with(files, "")
    }

    fn tree_with(files: &[(&str, String)], overridable: &str) -> Tree {
        let mut builder = TreeBuilder::default();
        for (rel, text) in files {
            builder.add(rel, text);
        }
        builder.finish(overridable)
    }

    /// A native family file registering `addresses`.
    fn typed(addresses: &[u32]) -> String {
        let mut text = String::from("pub fn funcs() -> Vec<(u32, AbiFn)> {\n    vec![\n");
        for a in addresses {
            text.push_str(&format!("        entry!(0x{a:08x}, f(Ptr) -> u32),\n"));
        }
        text.push_str("    ]\n}\n");
        text
    }

    fn sizes(batches: &[Batch]) -> Vec<usize> {
        batches.iter().map(|b| b.at_creation).collect()
    }

    #[test]
    fn addresses_are_read_in_every_written_form() {
        assert_eq!(leading_address("00a6db50 (decompiled)"), Some(0x00a6_db50));
        assert_eq!(leading_address("0x00a6_db50,"), Some(0x00a6_db50));
        assert_eq!(leading_address("a6db50"), Some(0x00a6_db50));
        assert_eq!(leading_address("00cc5f10(decompiled"), Some(0x00cc_5f10));
        assert_eq!(leading_address("00cd9d10`'s"), Some(0x00cd_9d10));
        for not in [
            "JIP",
            "xNVSE",
            "Algohol",
            "the",
            "<addr>",
            "dead",
            "12345",
            "123456789",
            "",
        ] {
            assert_eq!(leading_address(not), None, "{not}");
        }
    }

    #[test]
    fn translated_markers_name_the_next_fn() {
        let text = "\
//! Module notes. Translated from 00400000 is not a marker here.
// Translated from 00a6db50 (decompiled, FalloutNV.exe 1.4.0.525)
/// What it does.
#[allow(clippy::too_many_arguments)]
pub(crate) fn walk_list(e: &mut Engine) -> u32 {
    0
}
// Translated from JIP's own code: not an address.
fn not_marked() {}
    // Translated from 0x00a6_dc00 (disassembled, FalloutNV.exe 1.4.0.525)
    // Translated from 00a6dc10 (decompiled, FalloutNV.exe 1.4.0.525)
    unsafe fn shared_body() {}
/// Translated from 00a6dd00 (decompiled, FalloutNV.exe 1.4.0.525)
fn in_a_doc_comment() {}
";
        assert_eq!(
            translated_markers(text),
            vec![
                (0x00a6_db50, "walk_list".to_string()),
                (0x00a6_dc00, "shared_body".to_string()),
                (0x00a6_dc10, "shared_body".to_string()),
                (0x00a6_dd00, "in_a_doc_comment".to_string()),
            ]
        );
        assert_eq!(
            translated_markers("// Translated from 00a6db50\n"),
            vec![(0x00a6_db50, "?".to_string())]
        );
    }

    #[test]
    fn entries_are_read_on_one_line_or_two() {
        let text = "\
vec![
    entry!(0x0040_1000, a::f(Ptr) -> u32),
    entry!(
        0x0040_1010,
        a::long_name(Ptr, u32, u32, u32, u32) -> u32
    ),
    crate::entry!(0x0040_1020, g()),
    // entry!(0x0040_1030, commented_out()),
    /// `entry!(0x0040_1040, in_a_doc())`
    my_entry!(0x0040_1050, another_macro()),
]";
        assert_eq!(
            entry_addresses(text),
            vec![0x0040_1000, 0x0040_1010, 0x0040_1020]
        );
        assert_eq!(
            typed_markers("// Typed from 00a6db50\n//   Typed from 00a6db60, read against fnv_decomp\n// Typed from here\n"),
            vec![0x00a6_db50, 0x00a6_db60]
        );
    }

    #[test]
    fn the_tree_counts_each_address_once_in_its_engine_crate() {
        let t = tree(&[
            ("crates/engine-havok/src/units/a.rs", source(0x00c0_0000, 3)),
            // A model's copy of an engine function: a duplicate, counted in the engine crate.
            (
                "crates/frame-model/src/stage.rs",
                "// Translated from 00c00010 (decompiled, FalloutNV.exe 1.4.0.525)\nfn copy() {}\n"
                    .to_string(),
            ),
            // Not game code: this crate's fixtures, test folders, other files.
            ("crates/nvinspect/src/fixture.rs", source(0x00d0_0000, 2)),
            ("crates/engine-havok/src/tests/b.rs", source(0x00d1_0000, 2)),
            ("crates/engine-havok/tests/c.rs", source(0x00d2_0000, 2)),
            ("crates/engine-havok/src/notes.md", source(0x00d3_0000, 2)),
            // Native: entries and markers in engine-typed, only markers in engine-core's typed folder.
            (
                "crates/engine-typed/src/havok/mod.rs",
                typed(&[0x00c0_0000]),
            ),
            (
                "crates/engine-typed/src/havok/vector.rs",
                "// Typed from 00c00020\npub fn sum(e: &mut Engine) -> u32 { 0 }\n".to_string(),
            ),
            (
                "crates/engine-core/src/typed/diff.rs",
                typed(&[0x00c0_0040]) + "// Typed from 00e00000\n",
            ),
            // A typed family in a translated crate (the forms crate has two): its markers count,
            // its entries don't (only engine-typed's do).
            (
                "crates/engine-fallout-forms/src/topic_order.rs",
                "// Typed from 00c00010\npub fn order(e: &mut Engine) -> u32 { 0 }\n".to_string()
                    + &typed(&[0x00d4_0000]),
            ),
        ]);
        let found: Vec<(u32, &str, &str)> = t
            .funcs
            .iter()
            .map(|f| (f.address, f.file.as_str(), f.name.as_str()))
            .collect();
        assert_eq!(
            found,
            vec![
                (
                    0x00c0_0000,
                    "crates/engine-havok/src/units/a.rs",
                    "fn_00c00000"
                ),
                (
                    0x00c0_0010,
                    "crates/engine-havok/src/units/a.rs",
                    "fn_00c00010"
                ),
                (
                    0x00c0_0020,
                    "crates/engine-havok/src/units/a.rs",
                    "fn_00c00020"
                ),
            ]
        );
        assert_eq!(
            t.native,
            BTreeSet::from([0x00c0_0000, 0x00c0_0010, 0x00c0_0020, 0x00e0_0000])
        );
        assert_eq!(
            t.duplicates,
            vec![(
                0x00c0_0010,
                vec![
                    "crates/engine-havok/src/units/a.rs".to_string(),
                    "crates/frame-model/src/stage.rs".to_string()
                ]
            )]
        );
        let text = summary(&t, None);
        assert!(text.contains("engine-havok"), "{text}");
        assert!(text.contains("native addresses with no translated function: 1 (00e00000)"));
        assert!(text.contains("marked in more than one place (1;"), "{text}");
    }

    #[test]
    fn overridable_addresses_skip_comments() {
        let tsv = "# Addresses a fix may override.\n00418b10\t0\tJIP\n\n0041af70\t1\tYUP\n";
        assert_eq!(
            overridable_addresses(tsv),
            BTreeSet::from([0x0041_8b10, 0x0041_af70])
        );
    }

    #[test]
    fn short_names_and_ids() {
        assert_eq!(short_name("engine-fallout-unplaced-a"), "unplaced-a");
        assert_eq!(short_name("engine-havok"), "havok");
        assert_eq!(short_name("frame-model"), "frame-model");
        assert!(is_batch_id("unplaced-a-007"));
        assert!(is_batch_id("havok-1234"));
        for not in ["havok-07", "Havok-001", "engine-bs", "Batch", "---", "-001"] {
            assert!(!is_batch_id(not), "{not}");
        }
        assert_eq!(number_of("unplaced-a-007", "unplaced-a"), Some(7));
        assert_eq!(number_of("unplaced-a-007", "unplaced"), None);
    }

    /// The functions of `t` as references, for [`group`].
    fn all(t: &Tree) -> Vec<&Func> {
        t.funcs.iter().collect()
    }

    #[test]
    fn a_middle_sized_file_is_one_batch_and_a_big_one_is_sliced() {
        let t = tree(&[
            (
                "crates/engine-havok/src/units/a.rs",
                source(0x00c0_0000, 45),
            ),
            (
                "crates/engine-havok/src/units/b.rs",
                source(0x00c1_0000, 250),
            ),
        ]);
        let batches = group("engine-havok", 1, &all(&t), &BTreeSet::new());
        assert_eq!(sizes(&batches), vec![45, 84, 83, 83]);
        let ids: Vec<&str> = batches.iter().map(|b| b.id.as_str()).collect();
        assert_eq!(
            ids,
            vec!["havok-001", "havok-002", "havok-003", "havok-004"]
        );
        let b = "crates/engine-havok/src/units/b.rs".to_string();
        assert_eq!(
            batches[0].parts,
            vec![Part {
                file: "crates/engine-havok/src/units/a.rs".to_string(),
                range: None
            }]
        );
        assert_eq!(
            batches[1].parts,
            vec![Part {
                file: b.clone(),
                range: Some((0x00c1_0000, 0x00c1_0000 + 16 * 83))
            }]
        );
        assert_eq!(
            batches[3].parts,
            vec![Part {
                file: b,
                range: Some((0x00c1_0000 + 16 * 167, 0x00c1_0000 + 16 * 249))
            }]
        );
        // 101 is two slices; 100 is one batch.
        let t = tree(&[
            ("crates/engine-bs/src/a.rs", source(0x0040_0000, 101)),
            ("crates/engine-bs/src/b.rs", source(0x0050_0000, 100)),
        ]);
        assert_eq!(
            sizes(&group("engine-bs", 1, &all(&t), &BTreeSet::new())),
            vec![51, 50, 100]
        );
    }

    #[test]
    fn small_files_fill_a_batch_up_to_a_hundred() {
        let files: Vec<(String, String)> = (0..12)
            .map(|i| {
                (
                    format!("crates/engine-fallout-ai/src/units/ai/f{i:02}.rs"),
                    source(0x0080_0000 + 0x1000 * i, 10),
                )
            })
            .collect();
        let refs: Vec<(&str, String)> =
            files.iter().map(|(p, s)| (p.as_str(), s.clone())).collect();
        let t = tree(&refs);
        let batches = group("engine-fallout-ai", 1, &all(&t), &BTreeSet::new());
        // Ten files make 100; the last two (20) fit nowhere and stand alone at the crate's end.
        assert_eq!(sizes(&batches), vec![100, 20]);
        assert_eq!(batches[0].parts.len(), 10);
        assert_eq!(batches[1].id, "ai-002");
    }

    #[test]
    fn a_small_tail_joins_its_folder_or_the_next_folder() {
        let t = tree(&[
            // Folder a: a middle-sized file, then a small one, which joins it (60).
            (
                "crates/engine-fallout-cell/src/a/big.rs",
                source(0x0050_0000, 50),
            ),
            (
                "crates/engine-fallout-cell/src/a/small.rs",
                source(0x0051_0000, 10),
            ),
            // Folder b holds only 5: they go on into folder c, with its small files.
            (
                "crates/engine-fallout-cell/src/b/one.rs",
                source(0x0052_0000, 5),
            ),
            (
                "crates/engine-fallout-cell/src/c/two.rs",
                source(0x0053_0000, 20),
            ),
            (
                "crates/engine-fallout-cell/src/c/three.rs",
                source(0x0054_0000, 20),
            ),
        ]);
        let batches = group("engine-fallout-cell", 1, &all(&t), &BTreeSet::new());
        assert_eq!(sizes(&batches), vec![60, 45]);
        let files = |b: &Batch| -> Vec<String> {
            b.parts
                .iter()
                .map(|p| p.file.rsplit('/').next().unwrap().to_string())
                .collect()
        };
        assert_eq!(files(&batches[0]), vec!["big.rs", "small.rs"]);
        assert_eq!(files(&batches[1]), vec!["one.rs", "three.rs", "two.rs"]);
        assert_eq!(batches[1].id, "cell-002");
    }

    /// A tree of two crates with a sliced file, a middle file and small files, some native.
    fn sample() -> Vec<(&'static str, String)> {
        vec![
            (
                "crates/engine-havok/src/units/big.rs",
                source(0x00c0_0000, 150),
            ),
            (
                "crates/engine-havok/src/units/mid.rs",
                source(0x00c1_0000, 40),
            ),
            (
                "crates/engine-speedtree/src/units/s1.rs",
                source(0x00b0_0000, 20),
            ),
            (
                "crates/engine-speedtree/src/units/s2.rs",
                source(0x00b1_0000, 15),
            ),
            (
                "crates/engine-typed/src/havok/mod.rs",
                typed(&[0x00c1_0000, 0x00c1_0010]),
            ),
        ]
    }

    #[test]
    fn write_twice_keeps_ids_and_the_hand_written_parts() {
        let t = tree_with(&sample(), "00c10020\t0\tJIP\n");
        let (first, report) = write_text(&t, Doc::default()).unwrap();
        assert!(report.contains("4 batches (4 new, 0 done)"), "{report}");
        assert!(
            first.contains("| havok-001 | `units/big.rs` 00c00000-00c004a0 | 75 / 75 | 0 |  |"),
            "{first}"
        );
        assert!(
            first.contains("| havok-003 | `units/mid.rs` | 38 / 38 | 1 |  |"),
            "{first}"
        );
        assert!(
            first.contains("| speedtree-001 | `units/s1.rs`, `s2.rs` | 35 / 35 | 0 |  |"),
            "{first}"
        );
        assert!(first.contains(NO_START_HERE));

        // By hand: the list and a claim.
        let edited = first
            .replace(NO_START_HERE, "- havok-003: the hottest.\n- speedtree-001.")
            .replace("| 35 / 35 | 0 |  |", "| 35 / 35 | 0 | #1328 |");
        let doc = parse(&edited).unwrap();
        assert_eq!(doc.batches.len(), 4);
        let (second, report) = write_text(&t, doc).unwrap();
        assert!(report.contains("4 batches (0 new, 0 done)"), "{report}");
        assert_eq!(second, edited, "a rerun on the same tree changes nothing");

        // More go native: the counts change, the IDs and files don't; a batch with none left is done.
        let mut files = sample();
        let mid: Vec<u32> = (0..40).map(|i| 0x00c1_0000 + 16 * i).collect();
        files.push(("crates/engine-typed/src/havok/more.rs", typed(&mid)));
        let t = tree_with(&files, "00c10020\t0\tJIP\n");
        let (third, _) = write_text(&t, parse(&second).unwrap()).unwrap();
        assert!(
            third.contains("| havok-003 | `units/mid.rs` | done (0 / 38) | 0 |  |"),
            "{third}"
        );
        assert!(third.contains("| speedtree-001 | `units/s1.rs`, `s2.rs` | 35 / 35 | 0 | #1328 |"));
        assert!(third.contains("- havok-003: the hottest.\n- speedtree-001.\n<!-- /start-here -->"));
        let ids = |text: &str| -> Vec<(String, Vec<Part>)> {
            parse(text)
                .unwrap()
                .batches
                .into_iter()
                .map(|b| (b.id, b.parts))
                .collect()
        };
        assert_eq!(ids(&third), ids(&first));
        let done = parse(&third).unwrap();
        assert_eq!(done.batches[2].at_creation, 38);
    }

    #[test]
    fn a_new_function_lands_in_a_new_batch() {
        let t = tree(&sample());
        let (first, _) = write_text(&t, Doc::default()).unwrap();
        // A function past the slices of the big file (sample()'s first file), and a new file.
        let mut files = sample();
        files[0].1 += &source(0x00c0_5000, 1);
        files.push((
            "crates/engine-havok/src/units/new.rs",
            source(0x00c2_0000, 35),
        ));
        let t = tree(&files);
        let (second, report) = write_text(&t, parse(&first).unwrap()).unwrap();
        assert!(report.contains("5 batches (1 new, 0 done)"), "{report}");
        let old = parse(&first).unwrap().batches;
        let new = parse(&second).unwrap().batches;
        // The old batches are untouched; the new one has havok's next number, at the end of
        // havok's table, and names the big file by the range of its new function only.
        assert_eq!(&new[..3], &old[..3]);
        assert_eq!(new[4], old[3]);
        assert_eq!(new[3].id, "havok-004");
        assert_eq!(new[3].at_creation, 36);
        let havok = second.split("## engine-speedtree").next().unwrap();
        assert!(
            havok.trim_end().ends_with(
                "| havok-004 | `units/big.rs` 00c05000-00c05000, `new.rs` | 36 / 36 | 0 |  |"
            ),
            "{second}"
        );
        // The old slices still hold 75 each: the new function is in the new batch only.
        assert!(
            second.contains("| havok-001 | `units/big.rs` 00c00000-00c004a0 | 75 / 75 | 0 |  |")
        );
        // Written again, nothing moves.
        let (third, _) = write_text(&t, parse(&second).unwrap()).unwrap();
        assert_eq!(third, second);
    }

    #[test]
    fn a_batch_that_lost_its_functions_stops_write() {
        let t = tree(&sample());
        let (first, _) = write_text(&t, Doc::default()).unwrap();
        let written = parse(&first).unwrap().batches;
        // mid.rs renamed: havok-003 covers nothing; its functions must not slip into a new batch.
        let mut files = sample();
        files[1].0 = "crates/engine-havok/src/units/middle.rs";
        // And s2.rs split off half of s1.rs's functions: speedtree-001 holds fewer than it had.
        files[2].1 = source(0x00b0_0000, 10);
        files.push((
            "crates/engine-speedtree/src/units/s3.rs",
            source(0x00b0_00a0, 10),
        ));
        let t = tree(&files);
        let err = write_text(&t, parse(&first).unwrap()).unwrap_err();
        assert!(
            err.starts_with("nothing written: batches below have lost functions"),
            "{err}"
        );
        assert!(
            err.contains(
                "\n  havok-003 covers 0 functions, 38 when it was made; none of them in \
                 crates/engine-havok/src/units/mid.rs"
            ),
            "{err}"
        );
        assert!(
            err.contains("\n  speedtree-001 covers 25 functions, 35 when it was made"),
            "{err}"
        );
        assert!(summary(&t, Some(&written)).contains("havok-003 covers 0 functions"));
        // Pointed at the new files by hand, it writes again, with the same IDs.
        let fixed = first
            .replace("`units/mid.rs`", "`units/middle.rs`")
            .replace("`units/s1.rs`, `s2.rs`", "`units/s1.rs`, `s2.rs`, `s3.rs`");
        let (again, report) = write_text(&t, parse(&fixed).unwrap()).unwrap();
        assert!(report.contains("4 batches (0 new, 0 done)"), "{report}");
        assert_eq!(again, fixed);
    }

    #[test]
    fn show_and_find_list_what_is_left() {
        let t = tree_with(&sample(), "00c10020\t0\tJIP\n");
        let (text, _) = write_text(&t, Doc::default()).unwrap();
        let batches = parse(&text).unwrap().batches;
        let shown = show(&t, &batches, "havok-003").unwrap();
        assert!(shown.starts_with("havok-003 (engine-havok): 38 left of 38 at creation; 2 of the 40 functions it covers are native\n"), "{shown}");
        assert!(shown
            .contains("00c10020  crates/engine-havok/src/units/mid.rs  fn_00c10020  (overridable"));
        assert!(
            !shown.contains("00c10010  "),
            "native functions are not listed"
        );
        assert_eq!(shown.lines().count(), 2 + 38);
        assert!(show(&t, &batches, "havok-999").is_err());
        let found = find(&t, &batches, &[0x00c1_0010, 0x00b1_0000, 0x0040_0000]);
        assert_eq!(
            found,
            "00c10010  crates/engine-havok/src/units/mid.rs  fn_00c10010  native  havok-003\n\
             00b10000  crates/engine-speedtree/src/units/s2.rs  fn_00b10000  not native  speedtree-001\n\
             00400000  no translated function is marked there\n"
        );
    }

    #[test]
    fn a_broken_file_is_refused_not_rewritten() {
        let row = "| havok-001 | `units/a.rs` | 3 / 3 | 0 |  |";
        assert!(parse(row).unwrap_err().contains("under no crate's heading"));
        let twice = format!("## engine-havok\n\n{row}\n{row}\n");
        assert!(parse(&twice).unwrap_err().contains("listed twice"));
        let bad = "## engine-havok\n\n| havok-001 | units/a.rs | 3 / 3 | 0 |  |\n";
        assert!(parse(bad).unwrap_err().contains("not a file in backticks"));
        let open = format!("{START_HERE}\n- a\n");
        assert!(parse(&open).is_err());
        let ok = parse(&format!("## engine-havok\n\n{row}\n")).unwrap();
        assert_eq!(
            ok.batches[0].parts[0].file,
            "crates/engine-havok/src/units/a.rs"
        );
    }

    #[test]
    fn a_files_cell_names_a_folder_once() {
        let part = |rel: &str, range: Range| Part {
            file: format!("crates/engine-core/src/{rel}"),
            range,
        };
        let parts = vec![
            part("lib.rs", None),
            part("units/crt/a.rs", None),
            part("units/crt/b.rs", Some((0x00ec_0000, 0x00ec_0100))),
            part("units/math.rs", None),
            part("units/x/c.rs", None),
            part("z.rs", None),
        ];
        let cell = parts_text("engine-core", &parts);
        assert_eq!(
            cell,
            "`lib.rs`, `units/crt/a.rs`, `b.rs` 00ec0000-00ec0100, `units/math.rs`, \
             `units/x/c.rs`, `./z.rs`"
        );
        assert_eq!(parse_parts(&cell, "engine-core").unwrap(), parts);
        assert!(parse_parts("`a.rs` 00ec0100-00ec0000", "engine-core").is_err());
    }

    #[test]
    fn thousands_are_separated() {
        assert_eq!(thousands(0), "0");
        assert_eq!(thousands(999), "999");
        assert_eq!(thousands(42_810), "42,810");
        assert_eq!(thousands(1_234_567), "1,234,567");
    }
}
