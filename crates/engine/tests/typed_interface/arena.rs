//! The interface family's shared world for its differential tests: one setup for every function,
//! built from the case's seed the same way on both engines.
//!
//! - **The arena**: [`OBJECTS`] objects of [`OBJECT`] bytes. An object's first word is one of the
//!   [`VTABLES`] vtables, whose every slot is the address of a logging stand-in ([`CODE`]), so a
//!   virtual call on any object reaches one. Its other words are, by a seeded generator, zero, a small
//!   number, a float, a vtable, a stand-in's address, or a pointer to a LATER object: a chain of
//!   pointers always ends (at most [`OBJECTS`] steps), so a walk of a list never loops.
//! - **The exe's data**: the `.rdata` and `.data` pages the menus' code reads ([`DATA`]), filled by the
//!   same generator (their pointers reach any object), with the words the native code reads in
//!   place set per seed (`known_words`: the manager, its enter stack and mode, the menus by class,
//!   the controls object, the renderer's and the camera's values).
//! - **The callees**: every function the tested code calls by address is a logging stand-in: it
//!   writes its address and words to the log page ([`LOG`]), so the memory compare sees them as well
//!   as the harness's call log, and answers a word, a float in ST0 and a word in EDX from a sequence
//!   (by the call's number and the seed), the same on both sides. The functions the native code does
//!   in place (`in_place::ADDRESSES`) are no stand-ins: their translations run on the translation's
//!   side, reading the same words, and their calls are left out of its log.
//!
//! What it can't see: behaviour that needs real objects (a callee's real effect, a vtable slot
//! holding a typed function), which the files' own tests in `engine-fallout-interface` keep.

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};

/// The arena's first object.
pub const ARENA: u32 = 0x0500_0000;
/// Objects and their size.
pub const OBJECTS: u32 = 256;
pub const OBJECT: u32 = 0x200;
/// The zero bytes mapped after the last object.
pub const ARENA_PAD: u32 = 0x1_0000;
/// The vtables: [`VTABLE_COUNT`] of 0x400 bytes, each slot a stand-in.
pub const VTABLES: u32 = 0x0504_0000;
pub const VTABLE_COUNT: u32 = 8;
/// The stand-ins' own code addresses (no exe function lives there).
pub const CODE: u32 = 0x7d00_0000;
pub const CODE_COUNT: u32 = 0x100;
/// The log page: its first word counts the words written after it.
pub const LOG: u32 = 0x0510_0000;
const LOG_SIZE: u32 = 0x4_0000;
/// The exe's data the tested code reads: `.rdata`, and the part of `.data`/`.bss` the menus' globals
/// live in.
pub const DATA: [(u32, u32); 2] = [(0x0100_0000, 0x10_0000), (0x0118_0000, 0x10_0000)];

/// The import table's page: every KERNEL32 slot the real functions reach through the C runtime.
const IMPORTS: u32 = 0x00fd_f000;
const IMPORTS_SIZE: u32 = 0x1000;

/// The world's seeds: each case builds the world from one.
pub const SEEDS: &[u32] = &[1, 2, 3, 4];

/// The `k`th object (wrapping).
pub fn object(k: u32) -> u32 {
    ARENA + OBJECT * (k % OBJECTS)
}

fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

/// The floats a word may hold.
const FLOATS: [f32; 6] = [1.0, 0.5, 2.0, -1.0, 100.0, 0.25];

/// The generator's word for `at` (an object's word: pointers only to objects after `first_later`).
fn word(seed: u32, at: u32, first_later: u32) -> u32 {
    let h = mix(u64::from(seed) << 32 | u64::from(at));
    let pick = (h >> 40) as u32;
    match h % 100 {
        0..=34 => 0,
        35..=54 => 1 + pick % 4,
        55..=74 => {
            if first_later >= OBJECTS {
                0
            } else {
                object(first_later + pick % (OBJECTS - first_later))
            }
        }
        75..=84 => FLOATS[(pick % 6) as usize].to_bits(),
        85..=94 => VTABLES + 0x400 * (pick % VTABLE_COUNT),
        _ => CODE + 4 * (pick % CODE_COUNT),
    }
}

/// What the log holds for a word that points into the stack for locals: the harness compares those
/// words itself (by their offset in their frame, or as the local they are), and a local the native
/// code places differently has another address.
const STACK_WORD: u32 = 0x5ac0_0000;

/// Appends `words` to the log under `tag` (a stack address as [`STACK_WORD`]).
fn log(e: &mut Engine, tag: u32, words: &[u32]) {
    let stack = e.guest_stack_region();
    let n = e.mem.u32(LOG);
    if 4 * (n + 2 + words.len() as u32) >= LOG_SIZE - 16 {
        return;
    }
    e.mem.set_u32(LOG + 4 + 4 * n, tag);
    e.mem.set_u32(LOG + 8 + 4 * n, words.len() as u32);
    for (i, &w) in (2u32..).zip(words) {
        let w = match stack {
            Some((low, end)) if (low..end).contains(&w) => STACK_WORD,
            _ => w,
        };
        e.mem.set_u32(LOG + 4 + 4 * (n + i), w);
    }
    e.mem.set_u32(LOG, n + 2 + words.len() as u32);
}

/// The log page's last words: the number of stand-in calls so far, and the world's seed.
const CALLS: u32 = LOG + LOG_SIZE - 4;
const SEED: u32 = LOG + LOG_SIZE - 8;

/// A logging stand-in at `at`: its answer by the number of calls so far and the world's seed (words on
/// the log page), so the same call answers differently in each seed's world: a function that leaves
/// early on its first callee's answer goes on in another seed.
fn stand_in(e: &mut Engine, at: u32) {
    e.register_double(at, move |e, words| {
        let calls = e.mem.u32(CALLS);
        e.mem.set_u32(CALLS, calls + 1);
        log(e, at, words);
        let n = calls
            .wrapping_mul(7)
            .wrapping_add(at >> 2)
            .wrapping_add(e.mem.u32(SEED));
        let eax = match n % 5 {
            0 => 0,
            1 => 1,
            2 => object(n / 5),
            3 => 2 + n % 3,
            _ => object(n / 5 + 17),
        };
        Ret {
            eax,
            edx: n % 3,
            st0: f64::from(FLOATS[(n % 6) as usize]),
        }
    });
}

/// Builds the world of `seed`, with stand-ins at every address of `callees`.
pub fn world(e: &mut Engine, seed: u32, callees: &[u32], without: &[u32]) {
    // The first 64 KB and the pages a float word or a stand-in's address points at, as zeros: a null or
    // small pointer, or a float read as one, reads zeros on both sides instead of stopping both.
    for base in [0u32, CODE]
        .into_iter()
        .chain(FLOATS.iter().map(|f| f.to_bits() & 0xffff_0000))
    {
        e.map(base, 0x1_0000);
    }
    // The rest of the first megabyte: a word just past a small pointer (0x10000, 0x20000) reads zero
    // instead of stopping both sides.
    e.map(0x1_0000, 0xf_0000);
    e.map(ARENA, OBJECTS * OBJECT);
    // Past the last object, zeros: a field read at a large offset of a late object (the controls'
    // byte table at +0x1b94) reads zero instead of stopping both sides.
    e.map(ARENA + OBJECTS * OBJECT, ARENA_PAD);
    // The import table: each slot's word holds its own address, as the loader leaves it, so code
    // that reads a slot as data (or calls through the word) goes on instead of stopping.
    e.map(IMPORTS, IMPORTS_SIZE);
    for slot in (IMPORTS..IMPORTS + IMPORTS_SIZE).step_by(4) {
        e.mem.set_u32(slot, slot);
    }
    e.map(VTABLES, 0x400 * VTABLE_COUNT);
    e.map(LOG, LOG_SIZE);
    e.mem.set_u32(SEED, seed);
    // The generated words depend on the seed alone: made once a seed per process, then copied in.
    let [objects, vtables, data_0, data_1] = &*seeded_bytes(seed);
    e.mem.write(ARENA, objects);
    e.mem.write(VTABLES, vtables);
    for ((base, size), bytes) in DATA.into_iter().zip([data_0, data_1]) {
        e.map(base, size);
        e.mem.write(base, bytes);
    }
    for k in 0..CODE_COUNT {
        stand_in(e, CODE + 4 * k);
    }
    // The guest allocator the menus and the C runtime call: real blocks of the arena's heap, and a
    // free only of a block it made, so a random word is never walked as a heap block.
    let made = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashSet::new()));
    // The FLS getter [`FLS_GET_VALUE_POINTER`] names: the thread data block, always the same one.
    e.register_double(FLS_GET_VALUE, |_, _| Ret {
        eax: PTD,
        ..Ret::default()
    });
    // A virtual call on a word that is no object (a small number, a float, a stand-in's address) reads
    // its slot from a zero page and calls address 0: a stand-in there too, so both sides go on. It
    // answers zero: a null object's slot holds nothing, and an object address answered here (a hash,
    // times four) reads in the moved area's token range, which is never mapped.
    e.register_double(0, |e, words| {
        log(e, 0, words);
        Ret::default()
    });
    known_words(e, seed);
    // Any address the native code reaches through an indirect word (a function pointer from the
    // arena's data) answers zero: the call is logged like a stand-in's, so both sides still compare
    // it, and the run goes on instead of stopping at an address nobody translated.
    e.on_open = Some(std::rc::Rc::new(std::cell::RefCell::new(
        |e: &mut Engine, addr: u32, words: &[u32]| {
            if let Some(hook) = e.call_hook() {
                hook(e, addr, false);
            }
            log(e, addr, words);
            Some(Ret::default())
        },
    )));
    // The interface family's members run for real: a stand-in over one would run on one side only.
    let members: std::collections::HashSet<u32> = (engine_typed::interface::INTERFACE.funcs)()
        .into_iter()
        .map(|(addr, _)| addr)
        .collect();
    for &at in callees {
        // A family member is no stand-in: the family's native code runs there (a double over it
        // would run on one side only in a Diff of the family).
        if without.contains(&at) || is_family_member(at) {
            continue;
        }
        match at {
            CONTROLS_POLL => controls_poll(e),
            LIST_REMOVE_FIRST => list_remove_first(e),
            ALLOCATE => {
                let made = made.clone();
                e.register_double(ALLOCATE, move |e, words| {
                    log(e, ALLOCATE, words);
                    let block = e.mem.alloc(words[0]);
                    made.borrow_mut().insert(block);
                    Ret {
                        eax: block,
                        ..Ret::default()
                    }
                });
            }
            FREE => {
                let made = made.clone();
                e.register_double(FREE, move |e, words| {
                    log(e, FREE, words);
                    if made.borrow_mut().remove(&words[0]) {
                        e.mem.free(words[0]);
                    }
                    Ret::default()
                });
            }
            GET_LAST_ERROR => import_slot(e, at, |_, _| Ret::default()),
            GET_CURRENT_THREAD_ID => import_slot(e, at, |_, _| Ret {
                eax: 1,
                ..Ret::default()
            }),
            ENTER_CRITICAL_SECTION => import_slot(e, at, |_, _| Ret::default()),
            GET_SYSTEM_TIME_AS_FILE_TIME => import_slot(e, at, |e, words| {
                if e.mem.is_mapped(words[0]) {
                    e.mem.set_u64(words[0], 0);
                }
                Ret::default()
            }),
            INTERLOCKED_INCREMENT => import_slot(e, at, |e, words| {
                let value = e.mem.u32(words[0]).wrapping_add(1);
                e.mem.set_u32(words[0], value);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            }),
            INTERLOCKED_DECREMENT => import_slot(e, at, |e, words| {
                let value = e.mem.u32(words[0]).wrapping_sub(1);
                e.mem.set_u32(words[0], value);
                Ret {
                    eax: value,
                    ..Ret::default()
                }
            }),
            LIST_COUNT => list_count_small(e),
            _ => stand_in(e, at),
        }
    }
}

/// `005ae380` (a list's item count): a small count, so a loop that walks the list a count of
/// times ends after a few rounds instead of counting down a stand-in's arbitrary word.
const LIST_COUNT: u32 = 0x005a_e380;

fn list_count_small(e: &mut Engine) {
    e.register_double(LIST_COUNT, |e, words| {
        log(e, LIST_COUNT, words);
        3u32.into_ret()
    });
}

/// Whether `addr` is a member of the interface family (the one these tests run).
fn is_family_member(addr: u32) -> bool {
    use std::collections::HashSet;
    use std::sync::OnceLock;
    static MEMBERS: OnceLock<HashSet<u32>> = OnceLock::new();
    MEMBERS
        .get_or_init(|| {
            (engine_typed::interface::INTERFACE.funcs)()
                .into_iter()
                .map(|(addr, _)| addr)
                .collect()
        })
        .contains(&addr)
}

/// [`seeded_bytes`]'s four blocks.
type SeededBytes = std::sync::Arc<[Vec<u8>; 4]>;

/// The bytes [`world`] writes for `seed`: the objects, the vtables and the two data blocks, each
/// from its first address. Made once a seed per process.
fn seeded_bytes(seed: u32) -> SeededBytes {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex, OnceLock};
    static MADE: OnceLock<Mutex<HashMap<u32, SeededBytes>>> = OnceLock::new();
    let made = MADE.get_or_init(Default::default);
    if let Some(bytes) = made.lock().unwrap().get(&seed) {
        return bytes.clone();
    }
    let words = |from: u32, size: u32, word_at: &dyn Fn(u32) -> u32| -> Vec<u8> {
        (from..from + size)
            .step_by(4)
            .flat_map(|at| word_at(at).to_le_bytes())
            .collect()
    };
    let objects = words(ARENA, OBJECTS * OBJECT, &|at| {
        let k = (at - ARENA) / OBJECT;
        if at == object(k) {
            VTABLES + 0x400 * (k % VTABLE_COUNT)
        } else {
            word(seed, at, k + 1)
        }
    });
    let vtables = words(VTABLES, 0x400 * VTABLE_COUNT, &|at| {
        CODE + 4 * ((at - VTABLES) / 4 % CODE_COUNT)
    });
    let [data_0, data_1] = DATA.map(|(base, size)| words(base, size, &|at| word(seed, at, 0)));
    let bytes = Arc::new([objects, vtables, data_0, data_1]);
    made.lock().unwrap().insert(seed, bytes.clone());
    bytes
}

/// [`world`]'s copied bytes are the words its loops wrote one by one before they were made once a
/// seed.
#[test]
fn seeded_bytes_are_the_words_written_one_by_one() {
    for &seed in SEEDS {
        let mut written = Engine::new();
        written.map(ARENA, OBJECTS * OBJECT);
        written.map(VTABLES, 0x400 * VTABLE_COUNT);
        for k in 0..OBJECTS {
            let base = object(k);
            written
                .mem
                .set_u32(base, VTABLES + 0x400 * (k % VTABLE_COUNT));
            for at in (base + 4..base + OBJECT).step_by(4) {
                written.mem.set_u32(at, word(seed, at, k + 1));
            }
        }
        for at in (VTABLES..VTABLES + 0x400 * VTABLE_COUNT).step_by(4) {
            written
                .mem
                .set_u32(at, CODE + 4 * ((at - VTABLES) / 4 % CODE_COUNT));
        }
        for (base, size) in DATA {
            written.map(base, size);
            for at in (base..base + size).step_by(4) {
                written.mem.set_u32(at, word(seed, at, 0));
            }
        }
        let copied = seeded_bytes(seed);
        let regions = [
            (ARENA, OBJECTS * OBJECT),
            (VTABLES, 0x400 * VTABLE_COUNT),
            DATA[0],
            DATA[1],
        ];
        for ((base, size), bytes) in regions.into_iter().zip(copied.iter()) {
            assert!(
                written.mem.bytes(base, size) == *bytes,
                "seed {seed} at {base:08x}"
            );
        }
    }
}

/// `00a23010` (`Controls::Poll`), the call each round of a message box's wait loop (`00704010`)
/// makes: from its third call in a run on, the message box's answer byte (`0119f349`) holds 1, as
/// the message's callback (`00704130`) stores it once the player answers, so the loop runs a few
/// rounds and ends.
const CONTROLS_POLL: u32 = 0x00a2_3010;
const MESSAGE_RESULT: u32 = 0x0119_f349;
const POLLS: u32 = LOG + LOG_SIZE - 12;

fn controls_poll(e: &mut Engine) {
    e.register_double(CONTROLS_POLL, |e, words| {
        log(e, CONTROLS_POLL, words);
        let polls = e.mem.u32(POLLS) + 1;
        e.mem.set_u32(POLLS, polls);
        if polls >= 3 {
            e.mem.set_u8(MESSAGE_RESULT, 1);
        }
        Ret::default()
    });
}

/// `0063f7b0` (thiscall on an embedded list: its first node removed), the call each round of the
/// stats menu's list clean-ups (`007e07f0`, `007e0850`) makes until the list is empty: logged as a
/// stand-in's, then the second node's item and next move into the list's own node, or with no second
/// node the item is cleared, so the loop ends.
const LIST_REMOVE_FIRST: u32 = 0x0063_f7b0;

/// The KERNEL32 import slots the real interface functions reach through the C runtime: each runs
/// with the import's own effect, so a lock, a refcount, a thread or a time goes on instead of
/// stopping both sides at the import.
const GET_LAST_ERROR: u32 = 0x00fd_f094;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f054;
const GET_SYSTEM_TIME_AS_FILE_TIME: u32 = 0x00fd_f184;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;

/// The guest allocator and deallocator (`00401000`, `00401030`).
const ALLOCATE: u32 = 0x0040_1000;
const FREE: u32 = 0x0040_1030;

/// A stand-in that logs its call like [`stand_in`] and then does `effect`.
fn import_slot(e: &mut Engine, at: u32, effect: impl Fn(&mut Engine, &[u32]) -> Ret + 'static) {
    e.register_double(at, move |e, words| {
        log(e, at, words);
        effect(e, words)
    });
}

fn list_remove_first(e: &mut Engine) {
    e.register_double(LIST_REMOVE_FIRST, |e, words| {
        log(e, LIST_REMOVE_FIRST, words);
        let list = words[0];
        let next = e.mem.u32(list.wrapping_add(4));
        // A word that is no mapped node (a list built from the arena's words) ends the list.
        if next == 0 || !e.mem.is_mapped(next) || !e.mem.is_mapped(next.wrapping_add(4)) {
            e.mem.set_u32(list, 0);
        } else {
            let (item, after) = (e.mem.u32(next), e.mem.u32(next.wrapping_add(4)));
            e.mem.set_u32(list, item);
            e.mem.set_u32(list.wrapping_add(4), after);
        }
        Ret::default()
    });
}

/// `_getptd`'s FLS getter slot and index, and the thread data block it answers: zeroed words in the
/// pad page, so a locale update reads a block instead of making and initializing a new one each call.
const FLS_GET_VALUE_POINTER: u32 = 0x0126_fe04;
const FLS_INDEX: u32 = 0x011c_1cbc;
const PTD: u32 = ARENA + OBJECTS * OBJECT + 0x8000;
const FLS_GET_VALUE: u32 = CODE + 0x4000;
/// The critical sections of the CRT's lock table (one for every entry).
const LOCKS_SECTION: u32 = PTD + 0x800;
const LOCK_TABLE: u32 = 0x011c_28a8;

/// The exe's words the native code reads in place (the manager singleton, the menus by class, the
/// controls object, the renderer and camera values) set per seed, so each branch is reached: the
/// manager ready with the enter stack's placeholder (1) on top and the mode 3 (the five candidate
/// menus tried) in seed 1, ready with a full enter stack and the mode 2 in seed 2, there but not
/// ready in seed 3, none in seed 4. The translation reads the same words through its callees.
fn known_words(e: &mut Engine, seed: u32) {
    let manager = if seed == 4 { 0 } else { object(7 + 31 * seed) };
    e.mem.set_u32(SINGLETON, manager);
    if manager != 0 {
        e.mem.set_u8(manager, u8::from(seed != 3));
        let stack: &[u32] = match seed {
            1 => &[0x3ea, 1],
            2 => &[
                0x3ea, 0x3eb, 0x40b, 0x425, 0x3ff, 0x3f1, 0x3f4, 0x420, 0x41d, 0x435,
            ],
            _ => &[0x3eb],
        };
        for i in 0..10 {
            let entry = stack.get(i).copied().unwrap_or(0);
            e.mem.set_u32(manager + 0x114 + 4 * i as u32, entry);
        }
        e.mem
            .set_u32(manager + 0x4bc, if seed == 1 { 3 } else { seed });
        e.mem.set_u32(manager + 0x0c, if seed == 1 { 2 } else { 1 });
        e.mem.set_u8(manager + 0x7c, u8::from(seed == 1));
        e.mem.set_u8(manager + 0xdd, u8::from(seed == 1));
        // The menus root (+0x9c) with a list to walk (its +4: the head node; each node's first word
        // the next, its +8 the item).
        if seed != 3 {
            e.mem.set_u32(manager + 0x9c, object(60));
            e.mem.set_u32(object(60) + 4, object(61));
        }
    }
    // The menus by class: one object's words, every id but in seed 2 (only the first 0x16: the
    // map's, 0x3ff, is the first past the count); the placeholder's five candidates exist in seed 1.
    e.mem.set_u32(MENU_TABLE, object(200));
    e.mem.set_u32(object(200) + 4 * 0x16, object(130));
    e.mem
        .set_u16(MENU_COUNT, if seed == 2 { 0x16 } else { 0x54 });
    if seed == 1 {
        for (k, id) in [0x3eb_u32, 0x3ea, 0x40b, 0x425, 0x3ff]
            .into_iter()
            .enumerate()
        {
            e.mem
                .set_u32(object(200) + 4 * (id - 0x3e9), object(120 + k as u32));
        }
    }
    e.mem.set_u32(CONTROLS, object(20));
    // What 007031e0's unused line number reads through (in the translation only).
    e.mem.set_u32(0x011f_33cc, 2);
    e.mem.set_u32(0x011f_33f8, object(150));
    // The renderer and the camera (00709d50): the flag but in seed 3; the screen; the exe's
    // constants (the scale 0.75, pi/180 and 1.1 as floats widened, the limit 88.2 degrees, the far
    // plane 5000); the field of view setting by seed.
    e.mem.set_u8(0x011c_70ed, u8::from(seed != 3));
    let (width, height, fov) = match seed {
        1 => (1280.0f32, 720.0f32, 75.0f32),
        2 => (1920.0, 1080.0, 90.0),
        3 => (1024.0, 768.0, 60.0),
        _ => (800.0, 600.0, -0.0),
    };
    e.mem.set_f32(0x0118_948c, width);
    e.mem.set_f32(0x0118_9490, height);
    e.mem.set_f32(0x0120_3154, fov);
    e.mem.set_u32(0x0101_6264, 0x3f40_0000);
    for (at, bits) in [
        (0x0102_3128, 0x3c8e_fa35_u32),
        (0x0102_90f8, 0x3f8c_cccd),
        (0x0106_ede0, 0x3fc5_0a6b),
    ] {
        e.mem.set_u64(at, f64::from(f32::from_bits(bits)).to_bits());
    }
    // Seed 4: the limit +0.0 against the product -0.0 (the field of view -0.0): equal, so the
    // limit is taken, and the angle's sign tells a `<=` from the exe's `<`.
    if seed == 4 {
        e.mem.set_u64(0x0106_ede0, 0.0f64.to_bits());
    }
    e.mem.set_u32(0x0103_0020, 0x459c_4000);
    // The menu manager's instance (none in seeds 1 and 3, so `Instance` makes one) and the stats
    // menu's body part controller (none in seed 2). (`GetFrontmostMenu`'s start and the kind it
    // passes over are its own world's, `put_menu_list`.)
    e.mem.set_u32(
        0x011d_8d54,
        if seed == 1 || seed == 3 {
            0
        } else {
            object(90)
        },
    );
    e.mem
        .set_u32(0x011d_ace4, if seed == 2 { 0 } else { object(91) });
    // The fade object's current group (its first word): a group number, so a fade over it walks a
    // group's list.
    e.mem.set_u32(object(91), seed);
    // The doubles 0.0 the list boxes' `SetTotalListHeight` compares the heights with and 1.0 the
    // item list box's node removal takes from the filtered count (`.rdata`).
    e.mem.set_u64(0x0101_2060, 0.0f64.to_bits());
    e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
    // The float -1.0 the notes' list box saves for no highlight and no scroll bar (`.rdata`).
    e.mem.set_f32(0x0101_2054, -1.0);
    // The object the save/load code gets its reference map from: none, so a lookup's map is null
    // and its walks read the zero page instead of a random object's words.
    e.mem.set_u32(0x011d_df38, 0);
    // The CRT's thread data: its FLS index and getter answer the zeroed block at [`PTD`], so a
    // locale update (`_LocaleUpdate`) reads it instead of making one and setting it up again.
    e.mem.set_u32(FLS_INDEX, 0);
    e.mem.set_u32(FLS_GET_VALUE_POINTER, FLS_GET_VALUE);
    // The CRT's lock table: every entry has its section, so a lock (the heap's 0xA in a malloc)
    // enters it instead of allocating one under that same lock (which would recurse forever).
    for entry in 0..0x24 {
        e.mem.set_u32(LOCK_TABLE + 8 * entry, LOCKS_SECTION);
        e.mem.set_u32(LOCK_TABLE + 8 * entry + 4, 1);
    }
}

/// The manager singleton (`004b7210`'s word), the menus by class (`00a09030`'s data pointer and
/// count) and the controls object (`007fdf30`'s word).
const SINGLETON: u32 = 0x011d_8a80;
const MENU_TABLE: u32 = 0x011f_350c;
const MENU_COUNT: u32 = 0x011f_3512;
const CONTROLS: u32 = 0x011f_35cc;

/// What a parameter of the tested function takes.
#[derive(Clone, Copy, Debug)]
pub enum Arg {
    /// An object, another one, or null.
    Ptr,
    /// An object, null, 1, a menu id, 0x7fff.
    Word,
    /// 0, 1, 2, menu ids (the first, one inside, the last), the ids just outside the menus' range
    /// (1,000 below, 0x43d above).
    Int,
    /// 0, 1, 0xff.
    Byte,
    /// 1, -0.5, 0, a NaN, 1e30.
    F32,
    /// Menu classes: each the menu manager's factory and reload tell apart, a gap in the table, the
    /// first past the range, 0.
    Class,
    /// Tile ids at the edges of each menu's `AttachTileByID` range: -1, 0 to 3, 7, 8, 18, 19, 31, 32,
    /// 59, 60.
    TileId,
    /// A list box's moves (`GetHighlightTarget`): down, up, a page up, a page down, none, another.
    Direction,
    /// Tiles of the list box world's items (the first, the third, the last), one of no item, null.
    ListTile,
    /// Nodes of the list box world: the first (the list's own, at object 3's `+4`), the second, the
    /// third, the last of six, null.
    ListNode,
    /// Code addresses (a filter, a callback): a stand-in, none, another stand-in.
    Code,
    /// One live object alone (object 3, the list box world's first list box): every case runs on
    /// it, never on null (a constructor's store at null would make the zero page's words a vtable).
    Object,
    /// Small numbers (a group, an index, a page, a healing option, a key): 0 to 5, 10 and -1.
    Small,
    /// The roulette menu's click ids: place, remove, spin, raise, lower, close, and two outside.
    BetClick,
    /// Roulette bet amounts, one in each of the raise and lower steps' ranges.
    Bet,
    /// A small element count: 0 to 5 (a loop over it runs a few times).
    Count,
    /// The repair services menu's click, enter and leave ids: the repair button (0x11), repair
    /// all (0xe) and close (0xf).
    RepairServicesId,
    /// The fade object's six groups.
    Group,
    /// Two active effects of the status effect world (objects 50 and 51).
    Effect,
    /// The stats menu's status sub page buttons (0x1c, 0x1d, 0x1e, 0x35, 0x37, 0x39), the ids next to
    /// them and 0.
    StatsId,
    /// The stats menu's actor values, one of each `UpdateActorValue` case: health, action points,
    /// experience, radiation, 0x14, karma, the first and the last body part, the first value past
    /// them, a SPECIAL value, a skill.
    ActorValue,
    /// The stats menu's click and enter ids: 6 (no page: `pTiles[6]`, a healing option's tile in the
    /// stats world), a page, a status page, 9, 5, 0x31, the last and the first past `pTiles`, -1, 7.
    ClickId,
    /// The tiles a click or an enter is given: none (`pTiles[id]`), the healing option's, another.
    StatsTile,
    /// The stats menu's gamepad keys: the limb picks and page steps (1 to 4), the map and inventory
    /// (0xd, 0xe), 9, 0xb, 0xc and one no case takes.
    Key,
    /// The stats menu's page steps: back (4) and on (3).
    PageKey,
    /// The quantity menu's gamepad button codes: down and up by the quarter step (13, 14), by
    /// the tenth step (15, 16), the accept (10) and one no case takes (0).
    GamepadCode,
    /// The map menu world's menu (object 255, `MapMenu::pMe` there).
    MapMenu,
    /// The map menu's enter and leave ids: -1, 14, 15, 0x17, 0x18, 0x19, 0 and 0x16.
    MapId,
    /// The lock pick menu's click ids: the sweet-spot widths up and down (3, 5, 6, 8), the force
    /// (9), close (10), and ids no case takes (0, 1).
    LockClickId,
    /// The repair menu's click ids: the repair (0xe), play sound (0xc), 0, 1 and a menu id.
    RepairId,
}

const PTRS: [u32; 3] = [ARENA + 3 * OBJECT, ARENA + 40 * OBJECT, 0];
const WORDS: [u32; 5] = [ARENA + 5 * OBJECT, 0, 1, 0x3eb, 0x7fff];
const INTS: [u32; 8] = [0, 1, 2, 0x3e9, 0x3ef, 0x43c, 0x43d, 1000];
const BYTES: [u32; 3] = [0, 1, 0xff];
const F32S: [u32; 5] = [0x3f80_0000, 0xbf00_0000, 0, 0x7fc0_0000, 0x7149_f2ca];
const CLASSES: [u32; 22] = [
    0x3ff, 0x40b, 0x425, 0x3ea, 0x3eb, 0x3ec, 0x3f5, 0x3ef, 0x403, 0x3f0, 0x402, 0x3f8, 0x423,
    0x41b, 0x41e, 0x420, 0x424, 0x432, 0x3e9, 0x3f2, 0x43d, 0,
];
const DIRECTIONS: [u32; 6] = [2, 1, 0xf, 0x10, 0, 3];
/// The list box world's item tiles (`put_list_box` in the tests): objects 180 on.
const LIST_TILES: [u32; 5] = [
    ARENA + 180 * OBJECT,
    ARENA + 182 * OBJECT,
    ARENA + 185 * OBJECT,
    ARENA + 198 * OBJECT,
    0,
];
/// The list box world's nodes (`put_list_box` in the tests: the first node is the list's own).
const LIST_NODES: [u32; 5] = [
    ARENA + 3 * OBJECT + 4,
    ARENA + 161 * OBJECT,
    ARENA + 162 * OBJECT,
    ARENA + 165 * OBJECT,
    0,
];
const CODES: [u32; 3] = [CODE + 0x40, 0, CODE + 0x84];
const OBJECTS_ONE: [u32; 1] = [ARENA + 3 * OBJECT];
const SMALL: [u32; 8] = [0, 1, 2, 3, 4, 5, 0xa, 0xffff_ffff];
const BET_CLICKS: [u32; 8] = [3, 4, 5, 6, 7, 8, 9, 2];
const BETS: [u32; 7] = [1, 9, 0x14, 0x30, 0x64, 0x190, 0x300];
const COUNTS: [u32; 6] = [0, 1, 2, 3, 4, 5];
/// The repair services menu's ids its click, enter and leave act on.
const REPAIR_SERVICES_IDS: [u32; 3] = [0x11, 0xe, 0xf];
const GROUPS: [u32; 6] = [0, 1, 2, 3, 4, 5];
const EFFECTS: [u32; 2] = [ARENA + 50 * OBJECT, ARENA + 51 * OBJECT];
const STATS_IDS: [u32; 9] = [0x1c, 0x1d, 0x1e, 0x35, 0x37, 0x39, 0x1b, 0x36, 0];
const CLICK_IDS: [u32; 10] = [6, 2, 0x1d, 9, 5, 0x31, 0x3b, 0x3c, 0xffff_ffff, 7];
const STATS_TILES: [u32; 3] = [0, ARENA + 116 * OBJECT, ARENA + 107 * OBJECT];
const KEYS: [u32; 10] = [1, 0xd, 4, 3, 0xb, 2, 9, 0xc, 0xe, 0x20];
const PAGE_KEYS: [u32; 2] = [4, 3];
const GAMEPAD_CODES: [u32; 6] = [13, 14, 15, 16, 10, 0];
const MAP_MENUS: [u32; 1] = [ARENA + 255 * OBJECT];
const MAP_IDS: [u32; 8] = [0xffff_ffff, 14, 15, 0x17, 0x18, 0x19, 0, 0x16];
const LOCK_CLICK_IDS: [u32; 8] = [3, 5, 6, 8, 9, 10, 0, 1];
const REPAIR_IDS: [u32; 5] = [0xe, 0, 1, 0x3eb, 0x43d];
const ACTOR_VALUES: [u32; 11] = [0x10, 0xc, 0x18, 0x36, 0x14, 0x17, 0x19, 0x1e, 0x1f, 5, 0x20];
const TILE_IDS: [u32; 13] = [
    0xffff_ffff,
    0,
    1,
    2,
    3,
    7,
    8,
    0x12,
    0x13,
    0x1f,
    0x20,
    0x3b,
    0x3c,
];

fn values(arg: Arg) -> &'static [u32] {
    match arg {
        Arg::Ptr => &PTRS,
        Arg::Word => &WORDS,
        Arg::Int => &INTS,
        Arg::Byte => &BYTES,
        Arg::F32 => &F32S,
        Arg::Class => &CLASSES,
        Arg::TileId => &TILE_IDS,
        Arg::Direction => &DIRECTIONS,
        Arg::ListTile => &LIST_TILES,
        Arg::ListNode => &LIST_NODES,
        Arg::Code => &CODES,
        Arg::Object => &OBJECTS_ONE,
        Arg::Small => &SMALL,
        Arg::BetClick => &BET_CLICKS,
        Arg::Bet => &BETS,
        Arg::Count => &COUNTS,
        Arg::RepairServicesId => &REPAIR_SERVICES_IDS,
        Arg::ActorValue => &ACTOR_VALUES,
        Arg::StatsId => &STATS_IDS,
        Arg::ClickId => &CLICK_IDS,
        Arg::StatsTile => &STATS_TILES,
        Arg::Key => &KEYS,
        Arg::PageKey => &PAGE_KEYS,
        Arg::GamepadCode => &GAMEPAD_CODES,
        Arg::MapMenu => &MAP_MENUS,
        Arg::MapId => &MAP_IDS,
        Arg::LockClickId => &LOCK_CLICK_IDS,
        Arg::RepairId => &REPAIR_IDS,
        Arg::Group => &GROUPS,
        Arg::Effect => &EFFECTS,
    }
}

/// The indices of an argument's values (the first `n` of these).
static INDEX: [u32; 24] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23,
];

/// The other families' typed functions the family calls through `typed_call!`: by address in these
/// tests (their stand-ins answer), each family's own tests run them.
const OTHER_FAMILIES: &[u32] = &[
    0x0040_fbe0,
    0x0043_d450,
    0x0040_4eb0,
    0x0040_4ee0,
    0x0041_6870,
    0x0068_15c0,
    0x0072_6070,
    0x007a_f430,
    0x0055_9450,
    0x0070_0320,
    0x00ec_62c0,
    0x006b_3eb0,
    0x0084_54f0,
    0x00a0_12d0,
    0x00a0_1350,
    0x0040_fbf0,
    0x0040_fba0,
    0x0066_29f0,
    0x0043_b230,
    0x00a0_11b0,
    0x00a0_8b20,
    0x00a0_3da0,
    0x004c_8f30,
    0x0045_cec0,
    0x00a0_1230,
    0x00a0_0f30,
    0x00a0_0e90,
    0x00a0_9200,
    0x00a0_11f0,
    0x0047_e040,
    0x0047_e0e0,
    0x0040_4010,
    0x0040_ebd0,
    0x00a0_1290,
    0x0040_1460,
    0x0044_1110,
    0x006a_8500,
    0x0045_bc00,
    0x00a5_9d30,
    0x0043_b480,
    0x0043_b4a0,
    0x006f_3170,
    0x0077_a450,
    0x0040_1050,
    0x0041_4430,
    0x0044_a670,
    0x0045_79e0,
    0x0048_39c0,
    0x004f_d3e0,
    0x0054_dcf0,
    0x0054_e640,
    0x0054_e750,
    0x0055_5bc0,
    0x0055_8dd0,
    0x0058_9850,
    0x0063_c8a0,
    0x0065_3270,
    0x0069_50d0,
    0x006a_1440,
    0x006d_cbb0,
    0x006d_cce0,
    0x0077_a400,
    0x00a0_13d0,
    0x00a0_1440,
    0x00a5_9c60,
    0x0072_6070,
    0x0045_cd60,
    0x0043_d450,
    0x0055_9450,
    0x0068_15c0,
    0x0082_56d0,
    0x00ec_68e4,
    0x0044_0d80,
    0x0044_ddc0,
    0x0045_c670,
    0x0045_0b80,
    0x004a_0fd0,
    0x0055_9450,
    0x0063_3c90,
    0x0066_b0d0,
    0x0068_15c0,
    0x0072_6070,
    0x007a_f430,
    0x0082_56d0,
    0x0084_e3a0,
    0x0087_7a30,
    0x00ed_5abb,
    0x0040_8820,
];

/// The world's settings for a Diff of the family.
pub trait InArena {
    /// The family named, the seeds and `args`'s values as the cases, the world built with stand-ins
    /// at `callees`; `plain`: the family's functions the translation reaches with a plain Rust call.
    /// What the family does in place is left out of the translation's calls.
    fn in_arena(self, args: &'static [Arg], callees: &'static [u32], plain: &[u32]) -> Diff;
    /// The same with no stand-in at `without`'s addresses (their real functions run) and their
    /// calls left out of the translation's too: for a typed function that leaves out work whose
    /// result the exe never uses.
    fn in_arena_without(
        self,
        args: &'static [Arg],
        callees: &'static [u32],
        plain: &[u32],
        without: &'static [u32],
    ) -> Diff;
    /// [`InArena::in_arena`] with the family left off: its functions run as their translations
    /// on both sides, for a test whose call tree reaches a native whose translation logs a call
    /// the native makes differently (the direct run's calls of family members).
    fn in_arena_of_translations(
        self,
        args: &'static [Arg],
        callees: &'static [u32],
        plain: &[u32],
    ) -> Diff;
    /// [`InArena::in_arena`] with one more input that is no argument: each of `extra`'s values in
    /// turn, which `put` writes into the world once it is built (a queue's words, say), so a
    /// function with few arguments still reaches each of its branches.
    fn in_arena_and(
        self,
        args: &'static [Arg],
        callees: &'static [u32],
        plain: &[u32],
        extra: &'static [u32],
        put: fn(&mut Engine, u32),
    ) -> Diff;
    /// [`InArena::in_arena_without`] with [`InArena::in_arena_and`]'s one more input.
    fn in_arena_without_and(
        self,
        args: &'static [Arg],
        callees: &'static [u32],
        plain: &[u32],
        without: &'static [u32],
        extra: &'static [u32],
        put: fn(&mut Engine, u32),
    ) -> Diff;
    /// [`InArena::in_arena`] without the in-place call lists: for a native whose own address is
    /// one of them (the top-level call would be dropped from the translation's side only).
    fn in_arena_unignored(
        self,
        args: &'static [Arg],
        callees: &'static [u32],
        plain: &[u32],
    ) -> Diff;
    /// [`InArena::in_arena`] with `after` run on the built world, given the case's argument
    /// words: to put sane values in the fields of the object a case passes.
    fn in_arena_after(
        self,
        args: &'static [Arg],
        callees: &'static [u32],
        plain: &[u32],
        after: fn(&mut Engine, &[u32]),
    ) -> Diff;
    /// [`InArena::in_arena_after`] with no stand-in at `without`'s addresses, as
    /// [`InArena::in_arena_without`].
    fn in_arena_after_without(
        self,
        args: &'static [Arg],
        callees: &'static [u32],
        plain: &[u32],
        without: &'static [u32],
        after: fn(&mut Engine, &[u32]),
    ) -> Diff;
}

impl InArena for Diff {
    fn in_arena(self, args: &'static [Arg], callees: &'static [u32], plain: &[u32]) -> Diff {
        self.in_arena_without(args, callees, plain, &[])
    }

    fn in_arena_of_translations(
        self,
        args: &'static [Arg],
        callees: &'static [u32],
        plain: &[u32],
    ) -> Diff {
        arena_diff(self, args, callees, plain, &[], None, true, None, false)
    }

    fn in_arena_without(
        self,
        args: &'static [Arg],
        callees: &'static [u32],
        plain: &[u32],
        without: &'static [u32],
    ) -> Diff {
        arena_diff(self, args, callees, plain, without, None, true, None, true)
    }

    fn in_arena_and(
        self,
        args: &'static [Arg],
        callees: &'static [u32],
        plain: &[u32],
        extra: &'static [u32],
        put: fn(&mut Engine, u32),
    ) -> Diff {
        arena_diff(
            self,
            args,
            callees,
            plain,
            &[],
            Some((extra, put)),
            true,
            None,
            true,
        )
    }

    fn in_arena_without_and(
        self,
        args: &'static [Arg],
        callees: &'static [u32],
        plain: &[u32],
        without: &'static [u32],
        extra: &'static [u32],
        put: fn(&mut Engine, u32),
    ) -> Diff {
        arena_diff(
            self,
            args,
            callees,
            plain,
            without,
            Some((extra, put)),
            true,
            None,
            true,
        )
    }

    fn in_arena_unignored(
        self,
        args: &'static [Arg],
        callees: &'static [u32],
        plain: &[u32],
    ) -> Diff {
        arena_diff(self, args, callees, plain, &[], None, false, None, true)
    }

    fn in_arena_after(
        self,
        args: &'static [Arg],
        callees: &'static [u32],
        plain: &[u32],
        after: fn(&mut Engine, &[u32]),
    ) -> Diff {
        arena_diff(
            self,
            args,
            callees,
            plain,
            &[],
            None,
            true,
            Some(after),
            true,
        )
    }

    fn in_arena_after_without(
        self,
        args: &'static [Arg],
        callees: &'static [u32],
        plain: &[u32],
        without: &'static [u32],
        after: fn(&mut Engine, &[u32]),
    ) -> Diff {
        arena_diff(
            self,
            args,
            callees,
            plain,
            without,
            None,
            true,
            Some(after),
            true,
        )
    }
}

/// A world input that is no argument: its values, and the function that writes each into the world.
type Extra = (&'static [u32], fn(&mut Engine, u32));

/// The Diff of [`InArena`]'s methods.
fn arena_diff(
    diff: Diff,
    args: &'static [Arg],
    callees: &'static [u32],
    plain: &[u32],
    without: &'static [u32],
    extra: Option<Extra>,
    ignoring: bool,
    after: Option<fn(&mut Engine, &[u32])>,
    family: bool,
) -> Diff {
    let mut inputs = vec![Input::Of(SEEDS)];
    inputs.extend(args.iter().map(|a| Input::Of(&INDEX[..values(*a).len()])));
    if let Some((list, _)) = extra {
        inputs.push(Input::Of(list));
    }
    let diff = if family {
        diff.family(&engine_typed::interface::INTERFACE)
    } else {
        diff
    };
    let diff = diff.translation_calls_plainly(plain);
    let diff = if ignoring {
        diff.ignore_calls(engine_typed::interface::interface_cpp::in_place::ADDRESSES)
            .ignore_calls(engine_typed::interface::interface_cpp_p2::IN_PLACE)
            .ignore_calls(engine_typed::interface::menu_manager::IN_PLACE)
            .ignore_calls(engine_typed::interface::menu_manager_p2::IN_PLACE)
            .ignore_calls(engine_typed::interface::item_list_box::IN_PLACE)
            .ignore_calls(engine_typed::interface::small_units::IN_PLACE)
            .ignore_calls(engine_typed::interface::stats_menu::IN_PLACE)
            .ignore_calls(engine_typed::interface::map_menu_p2::IN_PLACE)
            .ignore_calls(engine_typed::interface::map_menu_p3::IN_PLACE)
            .ignore_calls(engine_typed::interface::interface_ranges::IN_PLACE)
            .ignore_calls(engine_typed::interface::roulette_menu::IN_PLACE)
    } else {
        diff
    };
    diff.ignore_calls(without)
        .goes_by_address(OTHER_FAMILIES)
        .inputs(&inputs)
        .max_cases(24)
        .max_calls(400)
        .setup(move |e, case: &Case| {
            world(e, case.word(0), callees, without);
            if let Some((_, put)) = extra {
                put(e, case.word(1 + args.len()));
            }
            let words: Vec<u32> = args
                .iter()
                .enumerate()
                .map(|(i, a)| values(*a)[case.word(i + 1) as usize])
                .collect();
            if let Some(after) = after {
                after(e, &words);
            }
            words
        })
}
