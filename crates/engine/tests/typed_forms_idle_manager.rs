//! The differential test of `TESIdleManager`'s unit (`engine_typed::forms::idle_manager`) against
//! its translations.
//!
//! Every function runs on a world from a seed: a manager whose root map (a real `NiTMap` of one,
//! two or 0x25 buckets, its slots the exe's) holds none to three idle animation roots under their
//! keys (now and then a null root), each root with none to three forms in each of its two arrays
//! (now and then a null one) and its twelve file lists null, empty or holding names; the loaded
//! idles (none to four, now and then null, their flags choosing the idle forms' tests); paths with
//! and without an `IdleAnims` part or a backslash, or empty; an actor with a model and a
//! process or none. The file names go through the real name parse, so weapon type 4 meets the
//! left-hand names in any case, and other types, movement and power armour prefixes, and names
//! with no backslash come up.
//!
//! The map, list, array, allocator and `_stricmp` callees are the natives (or, where none exists,
//! the translations). What stands in: the memory manager's allocate and free, the string copy,
//! append, `strrchr` (both), the substring search; the `ModelLoader`'s list copy and file list (a
//! fresh list of the seed's names, or none); the idle forms' tests and pick; the models' and the
//! actor's paths; and the calls whose work the test sees only by their words (the form arrays',
//! strings' and idle arrays' constructors and destructors, the frees, the virtual calls).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::forms::{idle_manager, FORMS};
use engine_typed::{ai, animation, crt, dispatch, draw_f, facegen, pathing, process, save, scene};

/// Where the stand-ins keep their state: the file lists' choice and seed.
const CONTROL: u32 = 0x0350_0000;
const C_NO_LIST: u32 = CONTROL + 8;
const C_SEED: u32 = CONTROL + 0xc;
/// Where the stand-in slots are registered, and a vtable holding them.
const VT_FN: u32 = 0x00ff_e000;
const SLOT_DELETE: u32 = 0x10;
const SLOT_INIT: u32 = 0x88;
const SLOT_PROCESS: u32 = 0x1e4;

/// The exe's globals the unit reads.
const BUILDING_ROOT_FLAG: u32 = 0x011c_b71c;
const USED_ITEM: u32 = 0x011c_b6a4;
const USED_ITEM_LEVEL: u32 = 0x0119_9c8c;
const MODEL_LOADER: u32 = 0x011c_3b3c;
const IDLE_ANIMS_TEXT: u32 = 0x0101_70ec;
const LEFT_HAND_NAMES: [(u32, &[u8]); 4] = [
    (0x0104_a030, b"1HPLeft.kf"),
    (0x0104_a020, b"1HPFastLeft.kf"),
    (0x0104_a014, b"1HMLeft.kf"),
    (0x0104_a004, b"1HMFastLeft.kf"),
];
/// The C runtime's changed-locale flag (0: the C locale).
const LOCALE_CHANGED: u32 = 0x0126_fdf4;
/// The name parse's movement and weapon names and its power armour prefix.
const MOVE_NAMES: u32 = 0x0119_7794;
const WEAPON_NAMES: u32 = 0x0119_77a4;
const PA_PREFIX: u32 = 0x0104_85c4;
const MOVES: [&[u8]; 4] = [b"", b"mt", b"sneak", b"run"];
const WEAPONS: [&[u8]; 12] = [
    b"", b"h2h", b"1hm", b"2hm", b"1hp", b"2hr", b"2ha", b"2hh", b"2hl", b"1gt", b"1md", b"1lm",
];
/// The root map's vtable, and the vtables its destructors store, with the exe's slots.
const ROOT_MAP_VTABLE: u32 = 0x0104_a040;
const MAP_VTABLES: [(u32, [u32; 7]); 4] = [
    (
        ROOT_MAP_VTABLE,
        [
            0x0060_0d40,
            0x0060_0b20,
            0x0048_6b50,
            0x0048_6ae0,
            0x0065_8b80,
            0x0084_4a70,
            0x0085_3240,
        ],
    ),
    (
        0x0104_a070,
        [
            0x0060_0f40,
            0x0048_6df0,
            0x00ec_1c90,
            0x0048_6ae0,
            0x0065_8b80,
            0x0084_4a70,
            0x0085_3240,
        ],
    ),
    (
        0x0104_a090,
        [
            0x0060_0f10,
            0x006c_6a60,
            0x006b_81d0,
            0x0086_3840,
            0x0045_34f0,
            0x0084_4a70,
            0x0085_3240,
        ],
    ),
    (
        0x0104_a0b0,
        [
            0x0060_0ee0,
            0x006c_6a60,
            0x006b_81d0,
            0x0086_3840,
            0x0045_34f0,
            0x00ec_60fa,
            0x00ec_60fa,
        ],
    ),
];
/// `MemoryManager`'s allocate and free (under `operator new` and `operator delete`), and the
/// string maps' key allocate and free.
const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
const KEY_ALLOCATE: u32 = 0x00aa_1070;
const KEY_FREE: u32 = 0x00aa_10f0;

struct Draw(u32);

impl Draw {
    fn next(&mut self, n: u32) -> u32 {
        self.0 = self.0.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (self.0 >> 16) % n
    }
}

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// `n` bytes of `0x6b`.
fn block(e: &mut Engine, n: u32) -> u32 {
    let b = e.mem.alloc(n);
    for i in 0..n {
        e.mem.set_u8(b + i, 0x6b);
    }
    b
}

fn text(e: &mut Engine, s: &[u8]) -> u32 {
    let at = e.mem.alloc(s.len() as u32 + 1);
    e.mem.set_cstr(at, s);
    at
}

/// The bucket `KeyToHashIndex` gives `key` with `buckets` buckets.
fn bucket_of(key: &[u8], buckets: u32) -> u32 {
    let mut hash = 0u32;
    for &c in key {
        hash = (hash << 5)
            .wrapping_add(hash)
            .wrapping_add(c.to_ascii_lowercase() as i8 as i32 as u32);
    }
    hash % buckets
}

fn rposition(e: &Engine, at: u32, c: u32) -> u32 {
    if at == 0 {
        return 0;
    }
    let bytes = e.mem.cstr(at);
    match bytes.iter().rposition(|b| u32::from(*b) == c) {
        Some(i) => at + i as u32,
        None => 0,
    }
}

/// A two-word list node holding `names` (empty when none).
fn list_of(e: &mut Engine, names: &[u32]) -> u32 {
    let head = e.mem.alloc(8);
    e.mem.set_u32(head, 0);
    e.mem.set_u32(head + 4, 0);
    for &name in names {
        list_add(e, head, name);
    }
    head
}

fn list_add(e: &mut Engine, list: u32, item: u32) {
    if e.mem.u32(list) == 0 && e.mem.u32(list + 4) == 0 {
        e.mem.set_u32(list, item);
        return;
    }
    let mut node = list;
    while e.mem.u32(node + 4) != 0 {
        node = e.mem.u32(node + 4);
    }
    let fresh = e.mem.alloc(8);
    e.mem.set_u32(fresh, item);
    e.mem.set_u32(fresh + 4, 0);
    e.mem.set_u32(node + 4, fresh);
}

/// File names for the real parse: weapon type 4 (`1hp`) with the left-hand names in any case,
/// behind a movement or power armour prefix, other types, no type, no backslash.
const FILE_NAMES: &[&[u8]] = &[
    b"x\\1HPLeft.kf",
    b"x\\1hpfastleft.KF",
    b"x\\y\\mt1HPFastLeft.kf",
    b"x\\pa1hpLeft.kf",
    b"x\\1HMLeft.kf",
    b"x\\sneak2hr.kf",
    b"1HPLeft.kf",
    b"x\\idle.kf",
    b"x\\run1lmidle.kf",
];

/// The seed's names: none to three.
fn names(e: &mut Engine, d: &mut Draw) -> Vec<u32> {
    let n = d.next(4);
    (0..n)
        .map(|_| {
            let s = FILE_NAMES[d.next(FILE_NAMES.len() as u32) as usize];
            text(e, s)
        })
        .collect()
}

/// A form array: data at +4, count at +0xc; forms now and then null.
fn form_array(e: &mut Engine, at: u32, d: &mut Draw, vt: u32) {
    let n = d.next(4);
    let data = block(e, 4 * n + 4);
    for i in 0..n {
        let form = if d.next(4) == 0 { 0 } else { form(e, d, vt) };
        e.mem.set_u32(data + 4 * i, form);
    }
    e.mem.set_u32(at + 4, data);
    e.mem.set_u32(at + 0xc, n);
}

/// A form with the shared vtable; +8 its test flags, +0xc the pick's answer (none, or another
/// form block).
fn form(e: &mut Engine, d: &mut Draw, vt: u32) -> u32 {
    let f = block(e, 0x20);
    e.mem.set_u32(f, vt);
    e.mem.set_u32(f + 8, d.next(16));
    let pick = if d.next(3) == 0 {
        0
    } else {
        let picked = block(e, 0x20);
        e.mem.set_u32(picked, vt);
        picked
    };
    e.mem.set_u32(f + 0xc, pick);
    f
}

/// A root: its two arrays, its directory string word and its twelve file lists.
fn root(e: &mut Engine, d: &mut Draw, vt: u32) -> u32 {
    let r = block(e, 0x68);
    form_array(e, r, d, vt);
    form_array(e, r + 0x18, d, vt);
    for i in 0..12 {
        let slot = r + 0x38 + 4 * i;
        let list = match d.next(3) {
            0 => 0,
            1 => list_of(e, &[]),
            _ => {
                let n = names(e, d);
                list_of(e, &n)
            }
        };
        e.mem.set_u32(slot, list);
    }
    r
}

const KEYS: &[&[u8]] = &[
    b"meshes\\characters\\IdleAnims",
    b"meshes\\creatures\\dog\\IdleAnims",
    b"meshes\\null\\IdleAnims",
];

/// Paths the lookups get: registered keys in another case, paths with an `IdleAnims` part, without
/// one, without a backslash, unregistered, empty.
const PATHS: &[&[u8]] = &[
    b"MESHES\\CHARACTERS\\IdleAnims",
    b"meshes\\characters\\IdleAnims\\sub\\idle.kf",
    b"meshes\\characters\\idle.kf",
    b"meshes\\creatures\\dog\\run.kf",
    b"meshes\\null\\x.kf",
    b"noslash.kf",
    b"meshes\\other\\z.kf",
    b"",
];

struct World {
    manager: u32,
    path: u32,
    /// The path, or the first one where it has no backslash: the exe's key builders (`00600700`,
    /// the `IdleAnims` key of `00600170`) append after `strrchr`'s answer unchecked, so a path
    /// without one stops both sides at a write to 1.
    slashed: u32,
    model: u32,
    actor: u32,
    list: u32,
    root: u32,
    vt: u32,
    /// A map its derived destructors emptied, under `NiTMapBase`'s vtable, for that class's own
    /// destructor (its item slots are `_purecall`).
    empty_map: u32,
}

fn globals(e: &mut Engine) {
    for page in [
        CONTROL,
        0x011c_b000,
        0x011c_3000,
        0x0119_9000,
        0x0119_7000,
        0x0101_7000,
        0x0104_8000,
        0x0104_a000,
        0x0126_f000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_cstr(IDLE_ANIMS_TEXT, b"IdleAnims");
    for (at, name) in LEFT_HAND_NAMES {
        e.mem.set_cstr(at, name);
    }
    e.mem.set_u32(MODEL_LOADER, 0x0042_0000);
    e.mem.set_u32(LOCALE_CHANGED, 0);
    for (i, name) in (0u32..).zip(MOVES) {
        let t = text(e, name);
        e.mem.set_u32(MOVE_NAMES + 4 * i, t);
    }
    for (i, name) in (0u32..).zip(WEAPONS) {
        let t = text(e, name);
        e.mem.set_u32(WEAPON_NAMES + 4 * i, t);
    }
    e.mem.set_cstr(PA_PREFIX, b"pa");
    for (table, slots) in MAP_VTABLES {
        for (i, slot) in (0u32..).zip(slots) {
            e.mem.set_u32(table + 4 * i, slot);
        }
    }
}

fn stand_ins(e: &mut Engine) {
    // Strings.
    e.register(0x0040_6d30, |e, a| {
        let mut source = e.mem.cstr(a[2]);
        source.truncate((a[1] as usize).saturating_sub(1));
        e.mem.set_cstr(a[0], &source);
        Ret::default()
    });
    e.register(0x0040_6d50, |e, a| {
        let mut s = e.mem.cstr(a[0]);
        s.extend(e.mem.cstr(a[2]));
        s.truncate((a[1] as usize).saturating_sub(1));
        e.mem.set_cstr(a[0], &s);
        Ret::default()
    });
    e.register(0x0040_ab30, |e, a| ret(rposition(e, a[0], a[1])));
    e.register(0x00ec_6e30, |e, a| ret(rposition(e, a[0], a[1])));
    e.register(0x0048_12f0, |e, a| {
        let hay = e.mem.cstr(a[0]);
        let needle = e.mem.cstr(a[1]);
        ret(hay
            .windows(needle.len().max(1))
            .position(|w| w == needle.as_slice())
            .map_or(0, |i| a[0] + i as u32))
    });
    // The memory manager (`thiscall(size)`), and the string maps' key allocate and free.
    e.register(ALLOCATE, |e, a| ret(block(e, a[1])));
    e.register(DEALLOCATE, |_, _| Ret::default());
    e.register(KEY_ALLOCATE, |e, a| ret(block(e, a[0])));
    e.register(KEY_FREE, |_, _| Ret::default());
    // The `ModelLoader`'s lists: the copy answers the list it got; the file list a fresh one.
    e.register(0x0044_7850, |e, a| {
        ret(if e.mem.u32(C_NO_LIST) != 0 { 0 } else { a[1] })
    });
    e.register(0x0044_7330, |e, _| {
        if e.mem.u32(C_NO_LIST) != 0 {
            return ret(0);
        }
        let seed = e.mem.u32(C_SEED);
        e.mem.set_u32(C_SEED, seed.wrapping_add(7));
        let mut d = Draw(seed);
        let n = names(e, &mut d);
        ret(list_of(e, &n))
    });
    // The idle forms' tests and pick: bits of the form's word at +8, its answer at +0xc.
    e.register(0x0040_13e0, |e, a| ret(e.mem.u32(a[0] + 8) & 1));
    e.register(0x005f_edb0, |e, a| ret((e.mem.u32(a[0] + 8) >> 1) & 1));
    e.register(0x005f_f1d0, |e, a| ret((e.mem.u32(a[0] + 8) >> 2) & 1));
    e.register(0x005f_f280, |e, a| ret((e.mem.u32(a[0] + 8) >> 3) & 1));
    e.register(0x005f_f2e0, |e, a| {
        ret(if a[2] & 1 == 0 {
            e.mem.u32(a[0] + 0xc)
        } else {
            0
        })
    });
    // Paths: a model's at +0, the actor's at +0x40, its process at +0x44.
    e.register(0x0048_95b0, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x0057_15d0, |e, a| ret(e.mem.u32(a[0] + 0x40)));
    e.register(VT_FN + SLOT_PROCESS, |e, a| ret(e.mem.u32(a[0] + 0x44)));
    e.register(VT_FN + SLOT_DELETE, |_, a| ret(a[0]));
    e.register(VT_FN + SLOT_INIT, |_, _| Ret::default());
    // Seen by their words only.
    for addr in [
        0x0060_0b90,
        0x0060_0bc0,
        0x005e_03d0,
        0x0096_a610,
        0x0086_3db0,
        0x0058_b3f0,
        0x0058_b450,
        0x0040_37b0,
        0x0040_37f0,
        0x0040_37d0,
        0x0086_4280,
        0x0060_0ab0,
        0x0060_0fd0,
        0x0060_1000,
    ] {
        e.register(addr, |_, a| ret(a.first().copied().unwrap_or(0)));
    }
}

fn world(e: &mut Engine, seed: u32) -> World {
    globals(e);
    stand_ins(e);
    let mut d = Draw(seed);
    e.mem.set_u32(C_SEED, seed.wrapping_mul(31));
    let vt = block(e, 0x200);
    for slot in [SLOT_DELETE, SLOT_INIT, SLOT_PROCESS] {
        e.mem.set_u32(vt + slot, VT_FN + slot);
    }
    // The manager: map words, the initialised byte, the loaded idles (data +4, size +0xa).
    let manager = block(e, 0x40);
    let n_idles = d.next(5);
    let data = block(e, 4 * n_idles + 4);
    for i in 0..n_idles {
        let idle = if d.next(4) == 0 {
            0
        } else {
            form(e, &mut d, vt)
        };
        e.mem.set_u32(data + 4 * i, idle);
    }
    e.mem.set_u32(manager + 0x18 + 4, data);
    e.mem.set_u16(manager + 0x18 + 0xa, n_idles as u16);
    // The root map at the manager: the exe's vtable, its buckets (+4), its table of chains (+8; an
    // item's next at +0, key at +4, root at +8), its count (+0xc) and key-copy byte (+0x10).
    let buckets = [1, 2, 0x25][d.next(3) as usize];
    let table = e.mem.alloc(4 * buckets);
    for b in 0..buckets {
        e.mem.set_u32(table + 4 * b, 0);
    }
    e.mem.set_u32(manager, ROOT_MAP_VTABLE);
    e.mem.set_u32(manager + 4, buckets);
    e.mem.set_u32(manager + 8, table);
    e.mem
        .set_u8(manager + 0x10, [0, 1, 0x80][d.next(3) as usize]);
    let n_roots = d.next(4);
    let mut first = 0;
    for i in 0..n_roots {
        let name = KEYS[i as usize];
        let key = text(e, name);
        let r = if i == 2 && d.next(2) == 0 {
            0
        } else {
            root(e, &mut d, vt)
        };
        if i == 0 {
            first = r;
        }
        let item = block(e, 0xc);
        let slot = table + 4 * bucket_of(name, buckets);
        let head = e.mem.u32(slot);
        e.mem.set_u32(item, head);
        e.mem.set_u32(item + 4, key);
        e.mem.set_u32(item + 8, r);
        e.mem.set_u32(slot, item);
    }
    e.mem.set_u32(manager + 0xc, n_roots);
    e.mem.set_u32(C_NO_LIST, u32::from(d.next(4) == 0));
    e.mem.set_u8(BUILDING_ROOT_FLAG, d.next(3) as u8 & 1);
    let pick = PATHS[d.next(PATHS.len() as u32) as usize];
    let path = text(e, pick);
    let slashed = if pick.is_empty() || pick.contains(&b'\\') {
        path
    } else {
        text(e, PATHS[0])
    };
    let model = if d.next(4) == 0 {
        0
    } else {
        let m = block(e, 8);
        e.mem.set_u32(m, path);
        m
    };
    let actor = if d.next(4) == 0 {
        0
    } else {
        let a = block(e, 0x50);
        e.mem.set_u32(a, vt);
        e.mem.set_u32(a + 0x40, path);
        let process = if d.next(2) == 0 { 0 } else { block(e, 0x200) };
        e.mem.set_u32(a + 0x44, process);
        a
    };
    let list = if d.next(3) == 0 {
        0
    } else {
        let n = names(e, &mut d);
        list_of(e, &n)
    };
    let empty_map = block(e, 0x14);
    let empty_table = e.mem.alloc(4);
    e.mem.set_u32(empty_table, 0);
    e.mem.set_u32(empty_map, 0x0104_a0b0);
    e.mem.set_u32(empty_map + 4, 1);
    e.mem.set_u32(empty_map + 8, empty_table);
    e.mem.set_u32(empty_map + 0xc, 0);
    e.mem.set_u8(empty_map + 0x10, 0);
    let root = if first != 0 {
        first
    } else {
        root(e, &mut d, vt)
    };
    World {
        manager,
        path,
        slashed,
        model,
        actor,
        list,
        root,
        vt,
        empty_map,
    }
}

const SEEDS: &[u32] = &[
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26,
    27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50,
    51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74,
    75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96,
];

/// The settings every test shares: the seeded world, and the call's words from it.
trait InWorld {
    fn in_world(self, args: fn(&World, &Case) -> Vec<u32>) -> Diff;
}

impl InWorld for Diff {
    fn in_world(self, args: fn(&World, &Case) -> Vec<u32>) -> Diff {
        self.family(&FORMS)
            .family(&leaf::LEAVES)
            .family(&crt::CRT)
            .family(&draw_f::DRAW_F)
            .family(&dispatch::DISPATCH)
            .family(&facegen::FACEGEN)
            .family(&scene::SCENE)
            .family(&save::SAVE)
            .family(&pathing::PATHING)
            .family(&ai::AI)
            .family(&animation::ANIMATION)
            .family(&process::PROCESS)
            .inputs(&[Input::Of(SEEDS), Input::Of(&[0, 1, 2, 11, 0x8000_0001])])
            .setup(move |e, case| {
                let w = world(e, case.word(0));
                args(&w, case)
            })
    }
}

fn manager(w: &World, _: &Case) -> Vec<u32> {
    vec![w.manager]
}

fn manager_path(w: &World, _: &Case) -> Vec<u32> {
    vec![w.manager, w.path]
}

fn manager_model(w: &World, _: &Case) -> Vec<u32> {
    vec![w.manager, w.model]
}

fn root_flags(w: &World, case: &Case) -> Vec<u32> {
    vec![w.root, case.word(1)]
}

fn empty_map(w: &World, _: &Case) -> Vec<u32> {
    vec![w.empty_map]
}

fn map_flags(w: &World, case: &Case) -> Vec<u32> {
    vec![w.empty_map, case.word(1)]
}

#[test]
fn root_construct() {
    Diff::new(entry!(0x005f_f890, idle_manager::root_construct(u32, u32) -> u32))
        .in_world(|w, _| vec![w.root, w.path])
        .run()
        .assert_same();
}

#[test]
fn add_root_filename_list() {
    Diff::new(entry!(
        0x005f_f950,
        idle_manager::add_root_filename_list(u32, u32)
    ))
    .in_world(|w, _| vec![w.root, w.list])
    .run()
    .assert_same();
}

#[test]
fn manager_construct() {
    Diff::new(entry!(0x005f_faf0, idle_manager::manager_construct(u32) -> u32))
        .in_world(manager)
        .run()
        .assert_same();
}

#[test]
fn manager_destruct() {
    Diff::new(entry!(0x005f_fb60, idle_manager::manager_destruct(u32)))
        .in_world(manager)
        .run()
        .assert_same();
}

#[test]
fn loaded_idles_destruct() {
    Diff::new(entry!(
        0x005f_fbd0,
        idle_manager::loaded_idles_destruct(u32)
    ))
    .in_world(|w, _| vec![w.manager + 0x18])
    .run()
    .assert_same();
}

#[test]
fn add_loaded_idle() {
    Diff::new(entry!(0x005f_fbf0, idle_manager::add_loaded_idle(u32, u32)))
        .in_world(|w, case| vec![w.manager, if case.word(1) & 1 == 0 { 0 } else { w.vt }])
        .run()
        .assert_same();
}

#[test]
fn init_loaded_idles() {
    Diff::new(entry!(0x005f_fc20, idle_manager::init_loaded_idles(u32)))
        .in_world(manager)
        .run()
        .assert_same();
}

#[test]
fn release_all() {
    Diff::new(entry!(0x005f_fd20, idle_manager::release_all(u32)))
        .in_world(manager)
        .run()
        .assert_same();
}

#[test]
fn root_delete() {
    Diff::new(entry!(0x005f_ff90, idle_manager::root_delete(u32, u32) -> u32))
        .in_world(root_flags)
        .run()
        .assert_same();
}

#[test]
fn root_destruct() {
    Diff::new(entry!(0x005f_ffc0, idle_manager::root_destruct(u32)))
        .in_world(|w, _| vec![w.root])
        .run()
        .assert_same();
}

#[test]
fn clear_root_forms() {
    Diff::new(entry!(0x0060_0030, idle_manager::clear_root_forms(u32)))
        .in_world(manager)
        .run()
        .assert_same();
}

#[test]
fn add_root_idle_array() {
    Diff::new(entry!(
        0x0060_0170,
        idle_manager::add_root_idle_array(u32, u32, u32, u8) -> u32
    ))
    .in_world(|w, case| vec![w.manager, w.slashed, w.list, case.word(1) & 0x101])
    .run()
    .assert_same();
}

#[test]
fn rebuild_root_filename_lists() {
    Diff::new(entry!(
        0x0060_03c0,
        idle_manager::rebuild_root_filename_lists(u32)
    ))
    .in_world(manager)
    .run()
    .assert_same();
}

#[test]
fn add_root_idle_array_of_model() {
    Diff::new(entry!(
        0x0060_04f0,
        idle_manager::add_root_idle_array_of_model(u32, u32) -> u32
    ))
    .in_world(manager_model)
    .run()
    .assert_same();
}

#[test]
fn root_idle_array() {
    Diff::new(entry!(0x0060_0560, idle_manager::root_idle_array(u32, u32) -> u32))
        .in_world(manager_path)
        .run()
        .assert_same();
}

#[test]
fn root_idle_array_of_model() {
    Diff::new(entry!(
        0x0060_05c0,
        idle_manager::root_idle_array_of_model(u32, u32) -> u32
    ))
    .in_world(manager_model)
    .run()
    .assert_same();
}

#[test]
fn loose_idle_array() {
    Diff::new(entry!(0x0060_0630, idle_manager::loose_idle_array(u32, u32) -> u32))
        .in_world(manager_path)
        .run()
        .assert_same();
}

#[test]
fn loose_idle_array_of_model() {
    Diff::new(entry!(
        0x0060_0690,
        idle_manager::loose_idle_array_of_model(u32, u32) -> u32
    ))
    .in_world(manager_model)
    .run()
    .assert_same();
}

#[test]
fn root_filename_list() {
    Diff::new(entry!(
        0x0060_0700,
        idle_manager::root_filename_list(u32, u32, u32) -> u32
    ))
    .in_world(|w, case| vec![w.manager, w.slashed, case.word(1) % 12])
    .run()
    .assert_same();
}

#[test]
fn idle_dir_name() {
    Diff::new(entry!(0x0060_07f0, idle_manager::idle_dir_name(u32, u32)))
        .in_world(|w, _| vec![w.path, w.manager])
        .run()
        .assert_same();
}

#[test]
fn used_item_statics() {
    Diff::new(entry!(0x0060_08f0, idle_manager::used_item() -> u32))
        .in_world(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_0900, idle_manager::set_used_item(u32)))
        .in_world(|_, case| vec![case.word(1)])
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_0910, idle_manager::used_item_level() -> u32))
        .in_world(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_0920, idle_manager::set_used_item_level(u32)))
        .in_world(|_, case| vec![case.word(1)])
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_0930, idle_manager::used_item_activate() -> u8))
        .in_world(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0060_0940,
        idle_manager::set_used_item_activate(u8)
    ))
    .in_world(|_, case| vec![case.word(1) | 0x6b00])
    .run()
    .assert_same();
}

/// The statics the getters read hold distinct words.
#[test]
fn used_item_getters_read_their_statics() {
    let mut e = Engine::new();
    globals(&mut e);
    e.mem.set_u32(USED_ITEM, 0x1234_5678);
    e.mem.set_u32(USED_ITEM_LEVEL, 0x0bad_cafe);
    e.mem.set_u8(USED_ITEM + 4, 0x5a);
    assert_eq!(idle_manager::used_item(&mut e), 0x1234_5678);
    assert_eq!(idle_manager::used_item_level(&mut e), 0x0bad_cafe);
    assert_eq!(idle_manager::used_item_activate(&mut e), 0x5a);
}

#[test]
fn idle_to_play() {
    Diff::new(entry!(0x0060_0950, idle_manager::idle_to_play(u32, u32, u32) -> u32))
        .in_world(|w, case| vec![w.manager, w.actor, case.word(1)])
        .run()
        .assert_same();
}

#[test]
fn root_map_construct() {
    Diff::new(entry!(
        0x0060_0ad0,
        idle_manager::root_map_construct(u32, u32, u8) -> u32
    ))
    .in_world(|w, case| vec![w.manager, 0x25, case.word(1) | 0x6b00])
    .run()
    .assert_same();
}

#[test]
fn root_map_destruct() {
    Diff::new(entry!(0x0060_0b00, idle_manager::root_map_destruct(u32)))
        .in_world(string_map)
        .run()
        .assert_same();
}

#[test]
fn loaded_idles_construct() {
    Diff::new(entry!(
        0x0060_0d10,
        idle_manager::loaded_idles_construct(u32, u32, u32) -> u32
    ))
    .in_world(|w, case| vec![w.manager + 0x18, case.word(1), !case.word(1)])
    .run()
    .assert_same();
}

#[test]
fn root_map_delete() {
    Diff::new(entry!(0x0060_0d40, idle_manager::root_map_delete(u32, u32) -> u32))
        .in_world(string_map_flags)
        .run()
        .assert_same();
}

#[test]
fn string_map_destruct() {
    Diff::new(entry!(0x0060_0d70, idle_manager::string_map_destruct(u32)))
        .in_world(string_map)
        .run()
        .assert_same();
}

#[test]
fn string_template_map_destruct() {
    Diff::new(entry!(
        0x0060_0d90,
        idle_manager::string_template_map_destruct(u32)
    ))
    .in_world(string_map)
    .run()
    .assert_same();
}

#[test]
fn map_destruct() {
    Diff::new(entry!(0x0060_0e50, idle_manager::map_destruct(u32)))
        .in_world(string_map)
        .run()
        .assert_same();
}

#[test]
fn map_base_destruct() {
    Diff::new(entry!(0x0060_0eb0, idle_manager::map_base_destruct(u32)))
        .in_world(empty_map)
        .run()
        .assert_same();
}

#[test]
fn map_base_delete() {
    Diff::new(entry!(0x0060_0ee0, idle_manager::map_base_delete(u32, u32) -> u32))
        .in_world(map_flags)
        .run()
        .assert_same();
}

#[test]
fn map_delete() {
    Diff::new(entry!(0x0060_0f10, idle_manager::map_delete(u32, u32) -> u32))
        .in_world(string_map_flags)
        .run()
        .assert_same();
}

#[test]
fn string_template_map_delete() {
    Diff::new(entry!(
        0x0060_0f40,
        idle_manager::string_template_map_delete(u32, u32) -> u32
    ))
    .in_world(string_map_flags)
    .run()
    .assert_same();
}

fn string_map(w: &World, _: &Case) -> Vec<u32> {
    vec![w.manager]
}

fn string_map_flags(w: &World, case: &Case) -> Vec<u32> {
    vec![w.manager, case.word(1)]
}
