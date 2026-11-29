//! A proof tool: `replay_digests FILE [FROM TO]`.
//! An `NV_D3D9_RECORD` file replayed twice into the offscreen wgpu backend in one process: first with
//! `NV_WGPU_DRAW_RECORDS` off (every draw resolved from the state afresh), then on (the last draw's
//! record used again while nothing it came from changed). Each draw's digest of what it gave wgpu
//! (`Device::record_draw_digests`: pipeline key, both stages' bind group keys, the register blocks'
//! places, vertex and index buffers, viewport, scissor, stencil reference, blend factor, sun switch,
//! the draw's arguments) is compared draw by draw. With FROM and TO only the draws of Presents
//! [FROM, TO) are compared (all are replayed). Prints the draws compared and either "alike" or the
//! first draw that differs, with its Present. Exit status 1 when they differ.
//! Across two builds (a change that has no switch): `NV_DIGESTS_SAVE=FILE` writes the digests to
//! FILE, and `NV_DIGESTS_REF=FILE` compares both replays' digests with FILE's (one build's saved
//! list against another's), each line printed as above. The saved list is read before anything is
//! written, and one file named for both is refused.
//! `NV_DIGESTS_STORAGE=1` adds a third replay, records on and the registers read from storage
//! (`Device::set_storage_regs`), compared with the first.
//! `NV_DIGESTS_MERGE=1` (or `sort`, or `pass`: also across blended draws) adds a replay with the
//! held draws merged (and sorted): its digests as the game gave the draws equal the first
//! replay's, and as given to the pass the same within each Present (merged in place, `1`: in the
//! same order). Each draw's holding (given, held, held after) in the game's order is saved beside
//! the digests (`NV_DIGESTS_SAVE=FILE` writes FILE.holds) and compared with a saved one
//! (`NV_DIGESTS_REF=FILE` reads FILE.holds when it is there): the two-build compare of the holding
//! rules, which the order given to the pass cannot be (a sort orders wgpu's objects, which differ
//! from run to run).
//! `NV_DIGESTS_ITEMS=1`: a check run's recording (`NV_DRAW_ITEMS=check`) replayed as its old form
//! and as its items (`d3d9_stream::Kept`, records on): the old form's digests equal the first
//! replay's, and the items' equal the old form's (every item gave wgpu what its draw gave it).
//! `NV_DIGESTS_NATIVE=1` (or `pass`: with the held draws merged and sorted across blended draws, as
//! `NV_DIGESTS_MERGE=pass`) adds two replays with records on and the digests naming the registers'
//! bytes, not their places in the ring: as the commands came, and with every run of the commands a
//! native section takes turned into its packets (`d3d9_stream::native::Transcoder`, the Direct3D 9
//! removal's stage 1): the two alike draw for draw (and, merged, each draw's holding alike).
//! `NV_WGPU_CACHE=DIR` as the game's host.
fn replay(bytes: &[u8], records: bool, storage: bool, from: u64, to: u64) -> Vec<(u64, u64)> {
    let cache = std::env::var_os("NV_WGPU_CACHE").map(Into::into);
    d3d9_wgpu::replay_draw_digests_with(bytes, records, storage, from, to, cache)
        .expect("a command file")
        .expect("a GPU adapter (that can read the registers from storage, when asked)")
}

/// Prints the first draw where `a` and `b` part (`what` names the pair), or that they are alike;
/// true when they are.
fn compare(what: &str, a: &[(u64, u64)], b: &[(u64, u64)]) -> bool {
    match a.iter().zip(b).position(|(x, y)| x != y) {
        Some(i) => {
            println!(
                "{what}: DIFFER at draw {i} (Present {} and {})",
                a[i].1, b[i].1
            );
            false
        }
        None if a.len() != b.len() => {
            println!(
                "{what}: DIFFER: the draw counts differ ({}, {})",
                a.len(),
                b.len()
            );
            false
        }
        None => {
            println!("{what}: alike: {} draws, the same at each", a.len());
            true
        }
    }
}

/// A saved list: pairs of little-endian words.
fn read_pairs(path: &std::path::Path) -> Vec<(u64, u64)> {
    std::fs::read(path)
        .expect("read the saved digests")
        .chunks_exact(16)
        .map(|c| {
            let w = |k: usize| u64::from_le_bytes(c[k..k + 8].try_into().expect("8 bytes"));
            (w(0), w(8))
        })
        .collect()
}

/// Writes `pairs` as [`read_pairs`] reads them.
fn write_pairs(path: &std::path::Path, pairs: &[(u64, u64)]) {
    let out: Vec<u8> = pairs
        .iter()
        .flat_map(|&(d, p)| d.to_le_bytes().into_iter().chain(p.to_le_bytes()))
        .collect();
    std::fs::write(path, out).expect("write the digests");
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let bytes = std::fs::read(&a[0]).expect("read the command file");
    let from: u64 = a.get(1).map_or(0, |s| s.parse().expect("FROM"));
    let to: u64 = a.get(2).map_or(u64::MAX, |s| s.parse().expect("TO"));
    let save = std::env::var_os("NV_DIGESTS_SAVE");
    let reference = std::env::var_os("NV_DIGESTS_REF");
    // The saved list is read before anything is written: one file named for both would compare
    // this build with itself and always say alike, so that is refused.
    if save.is_some() && save == reference {
        eprintln!("NV_DIGESTS_SAVE and NV_DIGESTS_REF name the same file: give two");
        std::process::exit(2);
    }
    let reference_holds = reference.as_ref().map(|path| {
        let mut p = path.clone();
        p.push(".holds");
        std::path::PathBuf::from(p)
    });
    let saved: Option<Vec<(u64, u64)>> =
        reference.map(|path| read_pairs(std::path::Path::new(&path)));
    let off = replay(&bytes, false, false, from, to);
    let on = replay(&bytes, true, false, from, to);
    let presents = off.last().map_or(0, |&(_, p)| p + 1);
    println!(
        "records off: {} draws, on: {} draws (Presents {from}..{}), the last in Present {}",
        off.len(),
        on.len(),
        to.min(presents),
        presents.saturating_sub(1)
    );
    let mut ok = compare("records off and on", &off, &on);
    if std::env::var_os("NV_DIGESTS_STORAGE").is_some() {
        let stored = replay(&bytes, true, true, from, to);
        ok &= compare("records off and registers from storage", &off, &stored);
    }
    if let Some(how) = std::env::var_os("NV_DIGESTS_MERGE") {
        let across = how == "pass";
        let sort = how == "sort" || across;
        let cache = std::env::var_os("NV_WGPU_CACHE").map(Into::into);
        let (drawn, mut given, holds) =
            d3d9_wgpu::replay_merged_digests(&bytes, sort, across, from, to, cache)
                .expect("a command file")
                .expect("a GPU adapter that can read the registers from storage");
        ok &= compare(
            "records off and draws merged (as the game gave them)",
            &off,
            &drawn,
        );
        // Given to the pass: each Present's draws, every one once, in another order; merged in
        // place, in the game's own order.
        let moved = drawn.iter().zip(&given).filter(|(a, b)| a != b).count();
        if !sort {
            ok &= compare(
                "records off and draws merged in place (as given to the pass)",
                &off,
                &given,
            );
        }
        let mut want = off.clone();
        want.sort_unstable_by_key(|&(d, p)| (p, d));
        given.sort_unstable_by_key(|&(d, p)| (p, d));
        ok &= compare(
            "records off and draws merged (as given to the pass, sorted within each Present)",
            &want,
            &given,
        );
        println!("merged (sort {sort}, across blended draws {across}): {moved} draws given at another place");
        // Each draw's holding in the game's order, across builds: FILE.holds beside the saved digests.
        let held = holds.iter().filter(|&&(h, _)| h != 0).count();
        println!("merged: {held} draws held (of {})", holds.len());
        if let Some(path) = reference_holds.as_ref().filter(|p| p.exists()) {
            let saved = read_pairs(path);
            ok &= compare("saved and merged (each draw's holding)", &saved, &holds);
        }
        if let Some(path) = save.as_ref() {
            let mut p = path.clone();
            p.push(".holds");
            write_pairs(std::path::Path::new(&p), &holds);
        }
    }
    if std::env::var_os("NV_DIGESTS_ITEMS").is_some() {
        let cache = || std::env::var_os("NV_WGPU_CACHE").map(Into::into);
        let form = |form| {
            d3d9_wgpu::replay_item_digests(&bytes, form, from, to, cache())
                .expect("a command file")
                .expect("a GPU adapter")
        };
        let old = form(d3d9_stream::kept::Form::Old);
        let items = form(d3d9_stream::kept::Form::Items);
        ok &= compare("records off and the check run's old form", &off, &old);
        ok &= compare("the check run's old form and its items", &old, &items);
    }
    if let Some(how) = std::env::var_os("NV_DIGESTS_NATIVE") {
        let merge = (how == "pass").then_some((true, true));
        let cache = || std::env::var_os("NV_WGPU_CACHE").map(Into::into);
        let replay = |native| {
            d3d9_wgpu::replay_native_digests(&bytes, native, merge, from, to, cache())
                .expect("a command file")
                .expect("a GPU adapter")
        };
        let (plain, plain_given, plain_holds) = replay(false);
        let (native, native_given, native_holds) = replay(true);
        ok &= compare(
            "commands and native packets (by the registers' bytes)",
            &plain,
            &native,
        );
        if merge.is_some() {
            ok &= compare(
                "commands and native packets (each draw's holding)",
                &plain_holds,
                &native_holds,
            );
            let (mut a, mut b) = (plain_given, native_given);
            a.sort_unstable_by_key(|&(d, p)| (p, d));
            b.sort_unstable_by_key(|&(d, p)| (p, d));
            ok &= compare(
                "commands and native packets (as given to the pass, sorted within each Present)",
                &a,
                &b,
            );
        }
    }
    if let Some(saved) = saved {
        ok &= compare("saved and records off", &saved, &off);
        ok &= compare("saved and records on", &saved, &on);
    }
    if let Some(path) = save {
        write_pairs(std::path::Path::new(&path), &off);
        println!("saved {} digests", off.len());
    }
    if !ok {
        std::process::exit(1);
    }
}
