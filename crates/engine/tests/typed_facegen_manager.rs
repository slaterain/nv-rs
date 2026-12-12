//! The differential test of the face family's manager unit (`engine_typed::facegen::manager`):
//! `BSFaceGenManager`'s core, the face model map, the face generation lock and the string map,
//! each against its translation.
//!
//! The world: the globals' page (the manager `011d59e8`, the lock's depth `011d59dc`), a page of
//! the test's own for the doubles' answers and their notes, and doubles for every callee outside
//! this unit: the lock's own take, try and release (counted, so a missing or extra one shows in
//! memory as well as in the call log), the `NiPointer` helpers as plain word stores, the map's
//! look-up (a hit pattern from the case, the found entry stored in its `NiPointer`), its first
//! position and `GetNext` (a list of nodes from the case), the allocations, the C string helpers
//! as themselves, and the rest as notes of their first two words. The string maps are real:
//! their virtual table holds this unit's `KeyToHashIndex`, `IsKeysEqual` and `SetValue`, so
//! `SetAt` runs them.
//!
//! The tests whose functions reach another face-gen unit's functions (the statistics vectors, the
//! byte vector, the control file reader, the pixel data's pixels, the vectors' length error and
//! deallocation) do not name the face family: those callees stand in, and this unit's
//! `typed_call!`s go by address there. Every other test names the face family and the leaves.
//!
//! The lock's paths: the set, the look-up, the touches by name and the model map's walk each take
//! the lock and release it once on every path, in the exe's order around the stack `NiPointer`
//! (the touches not at all when they answer early); the depth word and the double's count show it.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::facegen::{self, manager};

/// The doubles' answers and notes.
const CONTROL: u32 = 0x0300_0000;
/// The map look-up's hit pattern (bit `n` answers the `n`th look-up) and the look-ups so far.
const FOUND: u32 = CONTROL;
const LOOKUPS: u32 = CONTROL + 4;
/// The entry a hit stores in the look-up's `NiPointer`.
const ENTRY: u32 = CONTROL + 8;
/// What the lock's try answers.
const TRY: u32 = CONTROL + 0xc;
/// The lock's count: up at a take, down at a release.
const HELD: u32 = CONTROL + 0x10;
/// Whether the game's allocations fail (answer 0).
const FAIL_ALLOC: u32 = CONTROL + 0x14;
/// The map's first position (a node: next, key, entry).
const FIRST_NODE: u32 = CONTROL + 0x18;
/// The control file reads' answers (bit `n` for the `n`th) and the reads so far.
const CTL_READS: u32 = CONTROL + 0x1c;
const READS: u32 = CONTROL + 0x20;
/// The text the string format leaves in its string.
const TEXT: u32 = CONTROL + 0x40;
/// The notes: their count, then two words a note.
const NOTES: u32 = CONTROL + 0x100;
/// The test's virtual tables: the string map's (slots 4, 8, 0xc: this unit's hash, compare and
/// `SetValue`), an output's (slot 0x38) and a model map's (slot 0, its deleting destructor).
const MAP_VTABLE: u32 = CONTROL + 0x800;
const OUTPUT_VTABLE: u32 = CONTROL + 0x900;
const MODEL_MAP_VTABLE: u32 = CONTROL + 0xa00;
/// Where the output's and the model map's virtual functions are registered.
const OUTPUT_LINE: u32 = 0x00ff_5000;
const MODEL_MAP_DELETE: u32 = 0x00ff_5004;

/// The manager singleton and the lock's depth.
const MANAGER: u32 = 0x011d_59e8;
const LOCK_DEPTH: u32 = 0x011d_59dc;

/// This unit's addresses its `typed_call!`s name: in the tests that do not name the face family
/// they go by address.
const UNIT: &[u32] = &[
    0x0065_2140,
    0x0065_2190,
    0x0065_9210,
    0x0064_fe10,
    0x0065_8bb0,
    0x0065_0100,
    0x0065_8950,
    0x0065_01a0,
    0x0065_0480,
    0x0065_0630,
    0x0065_1e70,
    0x0065_16c0,
    0x0065_16e0,
    0x0065_17e0,
    0x0065_1450,
    0x0065_7a80,
    0x0065_7af0,
    0x0065_1e30,
    0x0065_1830,
    0x0065_1810,
    0x0065_1760,
    0x0065_0ea0,
    0x0065_1b00,
    0x0065_18e0,
    0x0065_19f0,
    0x0065_7dd0,
    0x0065_7e60,
    0x0065_8040,
    0x0065_8090,
    0x0065_8060,
    0x0065_8130,
    0x0065_8c60,
    0x0065_8ca0,
    0x0065_9290,
    0x0065_9310,
    0x0065_9370,
    0x0065_93b0,
    0x0065_9440,
    0x0065_8d30,
    0x0065_8d50,
    0x0065_8e10,
    0x0065_8e70,
    0x0065_9330,
    0x0065_9460,
    0x0065_9490,
    0x0065_8ad0,
    0x0065_8b80,
    0x0065_8d00,
    0x0065_8ea0,
    0x0065_8ed0,
    0x0065_8f00,
    0x0065_9230,
    0x0065_92c0,
    0x0065_0170,
    0x0064_fde0,
    0x0064_fd80,
    0x0065_0200,
    0x0064_ffd0,
    0x0065_08e0,
    0x0065_1520,
    0x0065_15b0,
    0x0065_1630,
    0x0065_1650,
    0x0065_1670,
    0x0065_16a0,
    0x0065_1b30,
];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// A note of a call: its first two words, in order.
fn noted(e: &mut Engine, a: &[u32]) -> Ret {
    let n = e.mem.u32(NOTES);
    e.mem.set_u32(NOTES, n + 1);
    let at = NOTES + 4 + 8 * (n % 0xf0);
    e.mem.set_u32(at, a.first().copied().unwrap_or(0));
    e.mem.set_u32(at + 4, a.get(1).copied().unwrap_or(0));
    ret(0)
}

/// A note that answers its first word.
fn noted_this(e: &mut Engine, a: &[u32]) -> Ret {
    noted(e, a);
    ret(a[0])
}

/// The forms family's word vector made, cleared and destroyed (`00449fd0`, `0044a0a0`, `0044a040`):
/// the face family's matrix constructor and destructor (`00449610`, `00449680`, since #1485) reach
/// them by address, so the notes sit there, one level down.
const MATRIX_VECTOR: &[u32] = &[0x0044_9fd0, 0x0044_a0a0, 0x0044_a040];

/// A note of [`MATRIX_VECTOR`]'s calls: the vector's address alone (the word after it is the
/// caller's stack, not an argument), answering it.
fn noted_vector(e: &mut Engine, a: &[u32]) -> Ret {
    noted(e, &a[..1]);
    ret(a[0])
}

/// The bytes of the C string at `at`.
fn c_string(e: &Engine, at: u32) -> Vec<u8> {
    let mut out = Vec::new();
    let mut p = at;
    loop {
        let c = e.mem.u8(p);
        if c == 0 {
            return out;
        }
        out.push(c);
        p += 1;
    }
}

/// A new C string.
fn text(e: &mut Engine, s: &[u8]) -> u32 {
    let at = e.mem.alloc(s.len() as u32 + 1);
    e.mem.write(at, s);
    e.mem.set_u8(at + s.len() as u32, 0);
    at
}

/// A game allocation, or none when the case says they fail; a size too big for a test none
/// either.
fn allocate(e: &mut Engine, a: &[u32]) -> Ret {
    if e.mem.u32(FAIL_ALLOC) != 0 || a[0] > 0x1_0000 {
        return ret(0);
    }
    ret(e.mem.alloc(a[0].max(1)))
}

/// The callees outside the face-gen units, standing in.
fn world(e: &mut Engine) {
    e.map(CONTROL, 0x2000);
    e.map(0x011d_5000, 0x1000);
    e.mem.write(TEXT, b"line\0");
    // The lock's take, try and release.
    e.register(0x0045_38e0, |e, a| {
        let n = e.mem.u32(HELD);
        e.mem.set_u32(HELD, n.wrapping_add(1));
        noted(e, a)
    });
    e.register(0x0044_b130, |e, _| ret(e.mem.u32(TRY)));
    e.register(0x0082_f1f0, |e, a| {
        let n = e.mem.u32(HELD);
        e.mem.set_u32(HELD, n.wrapping_sub(1));
        noted(e, a)
    });
    // `__stricmp`'s wrapper and `tolower` (ASCII, as the C locale), `strlen` twice, `strcpy_s`.
    e.register(0x0040_4dc0, |e, a| {
        let x = c_string(e, a[0]).to_ascii_lowercase();
        let y = c_string(e, a[1]).to_ascii_lowercase();
        ret(u32::from(x != y))
    });
    e.register(0x00ec_67aa, |_, a| {
        let c = a[0];
        ret(if (0x41..=0x5a).contains(&c) {
            c + 0x20
        } else {
            c
        })
    });
    e.register(0x0044_a670, |e, a| ret(c_string(e, a[0]).len() as u32));
    e.register(0x00ec_6130, |e, a| ret(c_string(e, a[0]).len() as u32));
    e.register(0x0040_4d80, |e, a| {
        let s = c_string(e, a[2]);
        e.mem.write(a[0], &s);
        e.mem.set_u8(a[0] + s.len() as u32, 0);
        ret(0)
    });
    // `NiPointer`: from a raw pointer, destroyed (cleared), assigned, copied, assigned from another.
    e.register(0x0063_3c90, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(0x0045_cec0, |e, a| {
        e.mem.set_u32(a[0], 0);
        ret(0)
    });
    e.register(0x0066_b0d0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    for at in [0x0055_9a40u32, 0x006e_5cc0] {
        e.register(at, |e, a| {
            let v = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], v);
            ret(a[0])
        });
    }
    // The model map's map: constructor, clean-up, removal, look-up, first position, `GetNext`.
    e.register(0x0065_8aa0, |e, a| {
        e.mem.set_u32(a[0] + 4, a[1]);
        e.mem.set_u8(a[0] + 0x10, a[2] as u8);
        ret(a[0])
    });
    e.register(0x006c_62d0, |e, a| {
        let n = e.mem.u32(LOOKUPS);
        e.mem.set_u32(LOOKUPS, n + 1);
        let hit = (e.mem.u32(FOUND) >> (n & 31)) & 1;
        if hit != 0 {
            let entry = e.mem.u32(ENTRY);
            e.mem.set_u32(a[2], entry);
        }
        noted(e, a);
        ret(hit)
    });
    e.register(0x004b_9ba0, |e, _| ret(e.mem.u32(FIRST_NODE)));
    e.register(0x0055_9120, |e, a| {
        let node = e.mem.u32(a[1]);
        let (next, key, entry) = (e.mem.u32(node), e.mem.u32(node + 4), e.mem.u32(node + 8));
        e.mem.set_u32(a[2], key);
        e.mem.set_u32(a[3], entry);
        e.mem.set_u32(a[1], next);
        ret(0)
    });
    e.register(0x0045_7fe0, |_, _| ret(0x1234));
    // The name source's names.
    e.register(0x0065_05d0, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x0065_0600, |e, a| ret(e.mem.u32(a[0] + 4)));
    // The allocations.
    e.register(0x00aa_13e0, allocate);
    e.register(0x0040_1000, allocate);
    e.register(0x00aa_1070, |e, a| ret(e.mem.alloc(a[0].max(1))));
    e.register(0x006c_63e0, |e, _| {
        let item = e.mem.alloc(0xc);
        e.mem.write(item, &[0; 0xc]);
        ret(item)
    });
    // An entry's base, the memory-context scope, the strings, the objects that answer themselves.
    e.register(0x0049_68b0, |e, a| {
        e.mem.set_u32(a[0] + 4, 0);
        ret(a[0])
    });
    for at in [0x0040_4eb0u32, 0x0044_a4c0, 0x0043_91c0, 0x00a7_c190] {
        e.register(at, noted_this);
    }
    for at in MATRIX_VECTOR {
        e.register(*at, noted_vector);
    }
    e.register(0x0043_8170, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(0x0043_b1b0, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x00a5_ff10, |_, a| ret(a[0] ^ 0x40));
    e.register(0x0043_93c0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(0)
    });
    e.register(0x0043_93e0, |e, a| {
        e.mem.set_u32(a[0] + 4, a[1]);
        ret(0)
    });
    e.register(0x0094_db80, |e, a| {
        e.mem.set_u32(a[0] + 8, a[1]);
        ret(0)
    });
    e.register(0x0096_11e0, |e, a| ret(e.mem.u32(a[0] + 0x18)));
    e.register(0x0044_1110, |e, a| ret(e.mem.u32(a[0] + 0x1c)));
    e.register(0x0060_b340, |e, a| {
        e.mem.set_u32(a[0] + 0x18, a[1]);
        e.mem.set_u32(a[0] + 0x1c, a[2]);
        ret(0)
    });
    e.register(0x0040_3d30, |e, a| {
        let fill = vec![a[1] as u8; a[2] as usize];
        e.mem.write(a[0], &fill);
        ret(a[0])
    });
    e.register(0x0040_37b0, |e, a| {
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, 0);
        ret(a[0])
    });
    e.register(0x0040_6f60, |e, a| {
        e.mem.set_u32(a[0], TEXT);
        noted(e, &a[2..])
    });
    // The iterator tag: the top byte of the `ECX` its caller leaves.
    e.register(0x0065_e750, |_, a| ret(a[0] >> 24));
    // The semaphore's imports.
    e.register(0x00fd_f0b4, |_, a| {
        ret(0x770u32.wrapping_add(a[1]).wrapping_add(a[2] << 8))
    });
    e.register(0x00fd_f07c, |_, a| ret(a[0] ^ 1));
    // The rest: notes.
    for at in [
        0x0043_8af0u32, // the map's clean-up
        0x0040_5430,    // its RemoveAt
        0x0065_0ba0,    // the model map's touch
        0x0065_bf80,    // a model's attachments and walk step
        0x0065_c2c0,
        0x0065_c3a0,
        0x00aa_1460, // the sized free
        0x0040_1030, // operator delete
        0x00aa_10f0, // the map's free
        0x0049_6910, // an entry's base destructor
        0x00ec_782f, // the vector constructor iterator
        0x00ec_5fce, // the vector destructor iterator
        0x0040_4ee0, // the scope's close
        0x0044_a540, // the string's destructor
        0x005b_5e40, // the message printer
        0x004f_31b0, // the pixel data's step
        0x0043_81b0, // the fixed string's destructor
        0x0065_f060, // the byte vector's destructor
        0x0065_cfb0, // the vector of parts' base destructor
        0x0065_d3a0, // the vector's allocator
        0x0044_d6c0, // std::bad_alloc
        0x00ec_7894, // _CxxThrowException
        0x0065_0a30, // the model map's teardown
        0x0065_03b0, // its debug update
        0x0040_37d0, // the dump's string destructor
        OUTPUT_LINE,
        MODEL_MAP_DELETE,
    ] {
        e.register(at, noted);
    }
    e.put_vtable(MAP_VTABLE, &[0, 0x0060_0b20, 0x0048_6b50, 0x0065_8ad0]);
    let mut slots = [0u32; 15];
    slots[14] = OUTPUT_LINE;
    e.put_vtable(OUTPUT_VTABLE, &slots);
    e.put_vtable(MODEL_MAP_VTABLE, &[MODEL_MAP_DELETE]);
}

/// The other face-gen units' callees, standing in (the tests that do not name the face family):
/// the statistics vector's count and first entry (its words +0 and +4), the byte vector's
/// constructor, the control file reader (its answers from the case), the pixel data's pixels (a
/// block of their own), the vector's length error and deallocation.
fn other_units(e: &mut Engine) {
    e.register(0x0065_7a30, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x0065_7a50, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register(0x00aa_a7d0, |e, a| {
        let n = e.mem.u32(READS);
        e.mem.set_u32(READS, n + 1);
        noted(e, &a[1..]);
        ret((e.mem.u32(CTL_READS) >> n) & 1)
    });
    e.register(0x0064_dac0, |e, _| ret(e.mem.alloc(0x1000)));
    for at in [0x0065_7b50u32, 0x0065_f640, 0x0064_df10] {
        e.register(at, noted);
    }
}

/// A block of `size` bytes filled with 0xcd.
fn junk(e: &mut Engine, size: u32) -> u32 {
    let at = e.mem.alloc(size);
    e.mem.write(at, &vec![0xcd; size as usize]);
    at
}

/// The hash `KeyToHashIndex` gives `key` with `buckets` buckets.
fn bucket_of(key: &[u8], buckets: u32) -> u32 {
    let mut hash = 0u32;
    for &c in key {
        let lowered = c.to_ascii_lowercase();
        hash = (hash << 5)
            .wrapping_add(hash)
            .wrapping_add(lowered as i8 as i32 as u32);
    }
    hash % buckets
}

/// A string map at `map` (the test's virtual table) with `buckets` buckets, copying keys or not,
/// holding the keys `keys` (each item's value a word of its own).
fn string_map_at(e: &mut Engine, map: u32, buckets: u32, copy_keys: u32, keys: &[&[u8]]) {
    let table = e.mem.alloc(4 * buckets);
    e.mem.write(table, &vec![0; 4 * buckets as usize]);
    e.mem.set_u32(map, MAP_VTABLE);
    e.mem.set_u32(map + 4, buckets);
    e.mem.set_u32(map + 8, table);
    e.mem.set_u32(map + 0xc, keys.len() as u32);
    e.mem.set_u8(map + 0x10, copy_keys as u8);
    for (i, key) in keys.iter().enumerate() {
        let item = e.mem.alloc(0xc);
        let slot = table + 4 * bucket_of(key, buckets);
        let head = e.mem.u32(slot);
        e.mem.set_u32(item, head);
        let key = text(e, key);
        e.mem.set_u32(item + 4, key);
        e.mem.set_u32(item + 8, 0x5000 + i as u32);
        e.mem.set_u32(slot, item);
    }
}

/// A new string map.
fn string_map(e: &mut Engine, buckets: u32, copy_keys: u32, keys: &[&[u8]]) -> u32 {
    let map = junk(e, 0x14);
    string_map_at(e, map, buckets, copy_keys, keys);
    map
}

/// An entry (0x10 bytes) whose model (+8) is a zeroed block of its own, or none.
fn entry(e: &mut Engine, with_model: bool) -> u32 {
    let entry = junk(e, 0x10);
    let model = if with_model {
        let model = e.mem.alloc(0x20);
        e.mem.write(model, &[0; 0x20]);
        model
    } else {
        0
    };
    e.mem.set_u32(entry + 8, model);
    entry
}

/// The map's walk: `count` nodes (next, key, entry), the entries by `kinds` (bit `2i`: no entry,
/// bit `2i + 1`: an entry without a model), from the first position.
fn nodes(e: &mut Engine, count: u32, kinds: u32) {
    let mut next = 0;
    for i in (0..count).rev() {
        let node = e.mem.alloc(0xc);
        let entry = if kinds >> (2 * i) & 1 != 0 {
            0
        } else {
            let with_model = kinds >> (2 * i + 1) & 1 == 0;
            entry(e, with_model)
        };
        let key = text(e, format!("key{i}").as_bytes());
        e.mem.set_u32(node, next);
        e.mem.set_u32(node + 4, key);
        e.mem.set_u32(node + 8, entry);
        next = node;
    }
    e.mem.set_u32(FIRST_NODE, next);
}

/// A model map (0x24 bytes) whose map holds `keys`.
fn model_map(e: &mut Engine, buckets: u32, copy_keys: u32, keys: &[&[u8]]) -> u32 {
    let map = junk(e, 0x24);
    e.mem.set_u32(map, MODEL_MAP_VTABLE);
    string_map_at(e, map + 4, buckets, copy_keys, keys);
    map
}

/// The manager (`011d59e8`): none (0), one without a model map (1), or with one (2).
fn manager_of(e: &mut Engine, kind: u32) -> u32 {
    if kind == 0 {
        e.mem.set_u32(MANAGER, 0);
        return 0;
    }
    let manager = junk(e, 0x11a4);
    // The vector of parts (+0x88) empty.
    for offset in [0x94u32, 0x98, 0x9c] {
        e.mem.set_u32(manager + offset, 0);
    }
    let map = if kind == 2 {
        model_map(e, 3, 1, &[b"Head"])
    } else {
        0
    };
    e.mem.set_u32(manager + 0x1194, map);
    e.mem.set_u32(MANAGER, manager);
    manager
}

#[test]
fn manager_lock() {
    Diff::new(entry!(0x0065_2130, manager::lock_depth() -> u32))
        .family(&facegen::FACEGEN)
        .goes_by_address(MATRIX_VECTOR)
        .inputs(&[Input::Of(&[0, 1, 0xffff_ffff])])
        .setup(|e, case: &Case| {
            world(e);
            e.mem.set_u32(LOCK_DEPTH, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_2140, manager::lock()))
        .family(&facegen::FACEGEN)
        .goes_by_address(MATRIX_VECTOR)
        .inputs(&[Input::Of(&[0, 1, 0xffff_ffff])])
        .setup(|e, case: &Case| {
            world(e);
            e.mem.set_u32(LOCK_DEPTH, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_2160, manager::try_lock() -> u8))
        .family(&facegen::FACEGEN)
        .goes_by_address(MATRIX_VECTOR)
        .inputs(&[
            Input::Of(&[0, 1, 0xffff_ffff]),
            // Taken, not taken, a byte above 1, a word whose low byte is 1.
            Input::Of(&[1, 0, 2, 0x101, 0x100]),
        ])
        .setup(|e, case: &Case| {
            world(e);
            e.mem.set_u32(LOCK_DEPTH, case.word(0));
            e.mem.set_u32(TRY, case.word(1));
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_2190, manager::unlock()))
        .family(&facegen::FACEGEN)
        .goes_by_address(MATRIX_VECTOR)
        .inputs(&[Input::Of(&[1, 0, 0xffff_ffff])])
        .setup(|e, case: &Case| {
            world(e);
            e.mem.set_u32(LOCK_DEPTH, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

/// The keys the hash and compare tests use: plain, upper case, a byte above 0x7f, empty.
const KEYS: [&[u8]; 5] = [b"head", b"HeAd", b"hat", b"\xe9Ab", b""];

#[test]
fn manager_hash_and_compare() {
    // Folded bodies other maps reach: `this` is any word, the keys any strings.
    Diff::new(entry!(
        0x0048_6b50,
        manager::is_keys_equal(Ptr<_>, u32, u32) -> bool
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case: &Case| {
        world(e);
        let a = text(e, KEYS[case.word(0) as usize]);
        let b = text(e, KEYS[case.word(1) as usize]);
        vec![0x1234, a, b]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0060_0b20,
        manager::key_to_hash_index(Ptr<_>, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[1, 0x25, 7, 0x8000_0001]),
    ])
    .setup(|e, case: &Case| {
        world(e);
        let map = junk(e, 0x14);
        e.mem.set_u32(map + 4, case.word(1));
        let key = text(e, KEYS[case.word(0) as usize]);
        vec![map, key]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_9210,
        manager::hash_step(Ptr<_>, u8, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .run()
    .assert_same();
}

#[test]
fn manager_lock_paths_of_the_model_map() {
    // The set: no model (removed) or one; the key already in the map (by case) or new, in a map
    // of one or three buckets, copying keys or not; the lock's depth.
    Diff::new(entry!(0x0064_ffd0, manager::set_model(Ptr<_>, u32, u32)))
        .family(&facegen::FACEGEN)
        .goes_by_address(MATRIX_VECTOR)
        .goes_by_address(&[0x0040_5430])
        .family(&leaf::LEAVES)
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[1, 3]),
            Input::Flag,
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case: &Case| {
            world(e);
            let map = model_map(e, case.word(2), case.word(3), &[b"Head", b"Hat"]);
            let key = text(e, [b"hEAD".as_slice(), b"Hair"][case.word(1) as usize]);
            let model = match case.word(0) {
                0 => 0,
                _ => junk(e, 0x20),
            };
            e.mem.set_u32(LOCK_DEPTH, case.word(4));
            vec![map, key, model]
        })
        .run()
        .assert_same();
    // The look-up: found or not, the entry's model present or not.
    Diff::new(entry!(
        0x0065_0200,
        manager::find_model(Ptr<_>, u32, u32) -> bool
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[1, 0]), Input::Flag])
    .setup(|e, case: &Case| {
        world(e);
        let map = model_map(e, 1, 0, &[]);
        e.mem.set_u32(FOUND, case.word(0));
        let entry = entry(e, case.word(1) == 1);
        e.mem.set_u32(ENTRY, entry);
        let key = text(e, b"Head");
        let slot = junk(e, 4);
        e.mem.set_u32(slot, 0x4440);
        vec![map, key, slot]
    })
    .run()
    .assert_same();
    // The touches by name: no source, no first name, an empty one, a first name, the names the
    // other way round; a second name or none; the look-ups' hits by case (none, the first, the
    // second, both).
    let touch_setup = |e: &mut Engine, case: &Case| {
        world(e);
        let map = model_map(e, 1, 0, &[]);
        e.mem.set_u32(FOUND, case.word(2));
        let entry = entry(e, true);
        e.mem.set_u32(ENTRY, entry);
        let source = match case.word(0) {
            0 => 0,
            kind => {
                let source = junk(e, 8);
                let first = match kind {
                    1 => 0,
                    2 => text(e, b""),
                    _ => text(e, b"Head"),
                };
                let second = if case.word(1) == 1 {
                    text(e, b"Hat")
                } else {
                    0
                };
                let (first, second) = if kind == 4 {
                    (second, first)
                } else {
                    (first, second)
                };
                e.mem.set_u32(source, first);
                e.mem.set_u32(source + 4, second);
                source
            }
        };
        vec![map, source]
    };
    let touch_inputs = [
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Flag,
        Input::Of(&[0, 1, 2, 3]),
    ];
    Diff::new(entry!(
        0x0065_0480,
        manager::touch_by_first_name(Ptr<_>, u32) -> bool
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .family(&leaf::LEAVES)
    .inputs(&touch_inputs)
    .setup(touch_setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_0630,
        manager::touch_by_second_name(Ptr<_>, u32) -> bool
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .family(&leaf::LEAVES)
    .inputs(&touch_inputs)
    .setup(touch_setup)
    .run()
    .assert_same();
    // The walk of the models: none to three nodes, entries missing or without a model.
    Diff::new(entry!(0x0065_1e70, manager::walk_model_map(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .goes_by_address(MATRIX_VECTOR)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 0b00_1001, 0b10_0100])])
        .setup(|e, case: &Case| {
            world(e);
            let map = model_map(e, 1, 0, &[]);
            nodes(e, case.word(0), case.word(1));
            vec![map]
        })
        .run()
        .assert_same();
}

#[test]
fn manager_model_map() {
    Diff::new(entry!(
        0x0064_fd80,
        manager::model_map_construct(Ptr<_>) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .setup(|e, _| {
        world(e);
        vec![junk(e, 0x24)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0064_fde0,
        manager::model_map_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, case: &Case| {
        world(e);
        let map = model_map(e, 3, case.word(1), &[b"Head", b"Hat", b"Eyes"]);
        vec![map, case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0064_fe10, manager::model_map_destruct(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .goes_by_address(MATRIX_VECTOR)
        .inputs(&[Input::Flag])
        .setup(|e, case: &Case| {
            world(e);
            vec![model_map(e, 2, case.word(0), &[b"Head", b"Hat"])]
        })
        .run()
        .assert_same();
    // The dump: none to three nodes, some without an entry (an entry always has a model: the exe
    // reads its sizes unchecked), with or without an output.
    Diff::new(entry!(
        0x0064_fe80,
        manager::output_model_map_contents(Ptr<_>, u32)
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Of(&[0, 1, 3]),
        Input::Of(&[0, 0b01_0001, 0b00_0100]),
        Input::Flag,
    ])
    .setup(|e, case: &Case| {
        world(e);
        let map = model_map(e, 1, 0, &[]);
        nodes(e, case.word(0), case.word(1));
        let output = if case.word(2) == 1 {
            let output = junk(e, 4);
            e.mem.set_u32(output, OUTPUT_VTABLE);
            output
        } else {
            0
        };
        vec![map, output]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_0100,
        manager::entry_construct(Ptr<_>) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .setup(|e, _| {
        world(e);
        vec![junk(e, 0x10)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_0170,
        manager::entry_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case: &Case| {
        world(e);
        vec![entry(e, true), case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0065_01a0, manager::entry_destruct(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .goes_by_address(MATRIX_VECTOR)
        .setup(|e, _| {
            world(e);
            vec![entry(e, true)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_08e0, manager::set_limit(Ptr<_>, u32, u32)))
        .family(&facegen::FACEGEN)
        .goes_by_address(MATRIX_VECTOR)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Word])
        .setup(|e, case: &Case| {
            world(e);
            vec![model_map(e, 1, 0, &[]), case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

/// The manager's arrays and parts, whose element constructors and destructors stand in.
#[test]
fn manager_parts() {
    Diff::new(entry!(
        0x0065_1450,
        manager::arrays_construct(Ptr<_>) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .setup(|e, _| {
        world(e);
        vec![junk(e, 0x1080)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0065_1830, manager::arrays_destruct(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .goes_by_address(MATRIX_VECTOR)
        .setup(|e, _| {
            world(e);
            vec![junk(e, 0x1080)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0065_1520,
        manager::element_a0_construct(Ptr<_>) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .setup(|e, _| {
        world(e);
        vec![junk(e, 0xa0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0065_15b0, manager::element_a0_destruct(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .goes_by_address(MATRIX_VECTOR)
        .setup(|e, _| {
            world(e);
            vec![junk(e, 0xa0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0065_1630,
        manager::element_28_construct(Ptr<_>) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .setup(|e, _| {
        world(e);
        vec![junk(e, 0x28)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0065_1650, manager::element_28_destruct(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .goes_by_address(MATRIX_VECTOR)
        .setup(|e, _| {
            world(e);
            vec![junk(e, 0x28)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0065_1670,
        manager::element_48_construct(Ptr<_>) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .setup(|e, _| {
        world(e);
        vec![junk(e, 0x48)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0065_16a0, manager::element_48_destruct(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .goes_by_address(MATRIX_VECTOR)
        .setup(|e, _| {
            world(e);
            vec![junk(e, 0x48)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_16c0, manager::set_byte_70(Ptr<_>, u8)))
        .family(&facegen::FACEGEN)
        .goes_by_address(MATRIX_VECTOR)
        .inputs(&[Input::Word])
        .setup(|e, case: &Case| {
            world(e);
            vec![junk(e, 0x74), case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0065_17e0,
        manager::statistics_construct(Ptr<_>) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .setup(|e, _| {
        world(e);
        vec![junk(e, 0x60)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0065_1810, manager::statistics_destruct(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .goes_by_address(MATRIX_VECTOR)
        .setup(|e, _| {
            world(e);
            vec![junk(e, 0x60)]
        })
        .run()
        .assert_same();
    // The first part's destructor with its vector of parts empty (its storage's release is the
    // vector tests' below).
    Diff::new(entry!(0x0065_1760, manager::first_part_destruct(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .goes_by_address(MATRIX_VECTOR)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            let part = junk(e, 0xb8);
            for offset in [0x94u32, 0x98, 0x9c] {
                e.mem.set_u32(part + offset, 0);
            }
            vec![part]
        })
        .run()
        .assert_same();
}

/// The manager as a whole: its destruction, the singleton's getters and the model map's users.
#[test]
fn manager_singleton() {
    Diff::new(entry!(0x0065_18e0, manager::manager_destruct(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .goes_by_address(MATRIX_VECTOR)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[1, 2]), Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            world(e);
            // The manager being destroyed, and the singleton (none, or one with or without a map).
            let this = manager_of(e, case.word(0));
            nodes(e, 2, 0);
            manager_of(e, case.word(1));
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0065_1b00,
        manager::manager_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[1, 2])])
    .setup(|e, case: &Case| {
        world(e);
        let this = manager_of(e, case.word(1));
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0065_1ab0, manager::shutdown_system()))
        .family(&facegen::FACEGEN)
        .goes_by_address(MATRIX_VECTOR)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            world(e);
            manager_of(e, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_2110, manager::get_model_cache() -> u32))
        .family(&facegen::FACEGEN)
        .goes_by_address(MATRIX_VECTOR)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            world(e);
            manager_of(e, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_1e30, manager::update_model_map()))
        .family(&facegen::FACEGEN)
        .goes_by_address(MATRIX_VECTOR)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            world(e);
            manager_of(e, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_1f40, manager::walk_models()))
        .family(&facegen::FACEGEN)
        .goes_by_address(MATRIX_VECTOR)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            world(e);
            manager_of(e, case.word(0));
            nodes(e, 2, 0);
            vec![]
        })
        .run()
        .assert_same();
    // The "already loaded" tests: no manager, no map, or a map whose look-ups hit by case.
    Diff::new(entry!(0x0065_1f70, manager::mesh_loaded(u32) -> bool))
        .family(&facegen::FACEGEN)
        .goes_by_address(MATRIX_VECTOR)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2]), Input::Flag])
        .setup(|e, case: &Case| {
            world(e);
            manager_of(e, case.word(0));
            e.mem.set_u32(FOUND, case.word(1));
            let entry = entry(e, true);
            e.mem.set_u32(ENTRY, entry);
            let source = junk(e, 8);
            let (first, second) = (text(e, b"Head"), text(e, b"Hat"));
            e.mem.set_u32(source, first);
            e.mem.set_u32(source + 4, second);
            vec![if case.word(2) == 1 { source } else { 0 }]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_2040, manager::texture_loaded(u32) -> bool))
        .family(&facegen::FACEGEN)
        .goes_by_address(MATRIX_VECTOR)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2]), Input::Flag])
        .setup(|e, case: &Case| {
            world(e);
            manager_of(e, case.word(0));
            e.mem.set_u32(FOUND, case.word(1));
            let entry = entry(e, true);
            e.mem.set_u32(ENTRY, entry);
            let source = junk(e, 8);
            let (first, second) = (text(e, b"Head"), text(e, b"Hat"));
            e.mem.set_u32(source, first);
            e.mem.set_u32(source + 4, second);
            vec![if case.word(2) == 1 { source } else { 0 }]
        })
        .run()
        .assert_same();
}

/// The manager's construction, which reaches the other face-gen units' statistics, byte vector,
/// control file reader and pixels: those stand in, so the face family is not named.
#[test]
fn manager_construction() {
    // The control file read: the first works, the second, or neither; the statistics vectors:
    // empty, with a null first entry, or with an entry of its own dimensions.
    Diff::new(entry!(
        0x0065_0ea0,
        manager::manager_construct(Ptr<_>) -> Ptr<_>
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(UNIT)
    .inputs(&[Input::Of(&[1, 2, 0]), Input::Of(&[0, 1, 2])])
    .setup(|e, case: &Case| {
        world(e);
        other_units(e);
        e.mem.set_u32(CTL_READS, case.word(0));
        let this = junk(e, 0x11a4);
        for k in 0..4u32 {
            let vector = this + 0xb8 + (k / 2) * 0x30 + (k % 2) * 0x18;
            let (count, entry) = match case.word(1) {
                0 => (0, 0),
                1 => (1, 0),
                _ => {
                    let entry = junk(e, 0x3c);
                    e.mem.set_u32(entry + 0x18, 50 - k);
                    e.mem.set_u32(entry + 0x1c, 1 + k);
                    (k + 1, entry)
                }
            };
            e.mem.set_u32(vector, count);
            e.mem.set_u32(vector + 4, entry);
        }
        vec![this]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_16e0,
        manager::first_part_construct(Ptr<_>) -> Ptr<_>
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(UNIT)
    .setup(|e, _| {
        world(e);
        other_units(e);
        vec![junk(e, 0xb8)]
    })
    .run()
    .assert_same();
    // The singleton made: none yet (constructed, or its block failing), or one already.
    Diff::new(entry!(0x0065_19f0, manager::initialize_system()))
        .family(&leaf::LEAVES)
        .goes_by_address(UNIT)
        .inputs(&[Input::Of(&[0, 1]), Input::Flag])
        .setup(|e, case: &Case| {
            world(e);
            other_units(e);
            manager_of(e, case.word(0));
            e.mem.set_u32(FAIL_ALLOC, case.word(1));
            e.mem.set_u32(CTL_READS, 1);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_1b30, manager::get_instance() -> u32))
        .family(&leaf::LEAVES)
        .goes_by_address(UNIT)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
        .setup(|e, case: &Case| {
            world(e);
            other_units(e);
            manager_of(e, case.word(0));
            e.mem.set_u32(FAIL_ALLOC, case.word(1));
            e.mem.set_u32(CTL_READS, 1);
            vec![]
        })
        .run()
        .assert_same();
}

/// A vector of parts at a new block: `count` parts in storage for `capacity` (none at all for a
/// capacity of 0).
fn part_vector(e: &mut Engine, count: u32, capacity: u32) -> u32 {
    let vector = junk(e, 0x18);
    let first = if capacity == 0 {
        0
    } else {
        junk(e, 0x88 * capacity)
    };
    e.mem.set_u32(vector + 0xc, first);
    e.mem.set_u32(vector + 0x10, first + 0x88 * count);
    e.mem.set_u32(vector + 0x14, first + 0x88 * capacity);
    vector
}

/// The vector of parts: its construction, reserve, release and the destroy chain of its parts.
#[test]
fn manager_part_vector() {
    Diff::new(entry!(
        0x0065_7a80,
        manager::part_vector_construct(Ptr<_>) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        world(e);
        vec![junk(e, 0x18)]
    })
    .run()
    .assert_same();
    // The reserve and the release reach the length error and the deallocation (other units').
    Diff::new(entry!(
        0x0065_7dd0,
        manager::part_vector_reserve(Ptr<_>, u32) -> u8
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(UNIT)
    .inputs(&[Input::Of(&[0, 1, 3, 0x01e1_e1e1, 0x01e1_e1e2, 0xffff_ffff])])
    .setup(|e, case: &Case| {
        world(e);
        other_units(e);
        vec![junk(e, 0x18), case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0065_7e60, manager::part_vector_release(Ptr<_>)))
        .family(&leaf::LEAVES)
        .goes_by_address(UNIT)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 3, 4])])
        .setup(|e, case: &Case| {
            world(e);
            other_units(e);
            let capacity = case.word(1);
            vec![part_vector(e, case.word(0).min(capacity), capacity)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_7af0, manager::part_vector_destruct(Ptr<_>)))
        .family(&leaf::LEAVES)
        .goes_by_address(UNIT)
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, case: &Case| {
            world(e);
            other_units(e);
            vec![part_vector(e, case.word(0), case.word(0))]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0065_8040,
        manager::part_vector_max_size(Ptr<_>) -> u32
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .setup(|e, _| {
        world(e);
        vec![junk(e, 0x18)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_8130,
        manager::part_allocator_max_size(Ptr<_>) -> u32
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .inputs(&[Input::Word])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_8090,
        manager::part_vector_allocate(Ptr<_>, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .inputs(&[Input::Of(&[0, 1, 3, 0x01e1_e1e1, 0x01e1_e1e2, 0xffff_ffff])])
    .setup(|e, case: &Case| {
        world(e);
        vec![junk(e, 4), case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0065_8ca0, manager::part_allocate(u32) -> u32))
        .family(&facegen::FACEGEN)
        .goes_by_address(MATRIX_VECTOR)
        .inputs(&[Input::Of(&[0, 1, 3, 0x01e1_e1e1, 0x01e1_e1e2, 0xffff_ffff])])
        .setup(|e, case: &Case| {
            world(e);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0065_8060,
        manager::part_vector_destroy_range(Ptr<_>, u32, u32)
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, case: &Case| {
        world(e);
        let vector = part_vector(e, case.word(0), 3);
        let (first, last) = (e.mem.u32(vector + 0xc), e.mem.u32(vector + 0x10));
        vec![vector, first, last]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_8c60,
        manager::part_destroy_range(u32, u32, u32)
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, case: &Case| {
        world(e);
        let first = junk(e, 0x88 * 3);
        vec![first, first + 0x88 * case.word(0), 0x7700]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_9290,
        manager::part_destroy_each(u32, u32, u32, u32)
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Word])
    .setup(|e, case: &Case| {
        world(e);
        let first = junk(e, 0x88 * 3);
        vec![first, first + 0x88 * case.word(0), 0x7700, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_9310,
        manager::part_allocator_destroy(Ptr<_>, Ptr<_>)
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .setup(|e, _| {
        world(e);
        vec![0x7700, junk(e, 0x88)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0065_9370, manager::part_destroy(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .goes_by_address(MATRIX_VECTOR)
        .setup(|e, _| {
            world(e);
            vec![junk(e, 0x88)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0065_93b0,
        manager::part_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case: &Case| {
        world(e);
        vec![junk(e, 0x88), case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0065_9440, manager::part_destruct(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .goes_by_address(MATRIX_VECTOR)
        .setup(|e, _| {
            world(e);
            vec![junk(e, 0x88)]
        })
        .run()
        .assert_same();
}

/// The string map: `SetAt` and `SetValue` through the map's own virtual table, the key free, the
/// destructor chain and the constructor chain.
#[test]
fn manager_string_map() {
    // `SetAt`: a key already in the map (by case) or new, one or three buckets, copying keys or
    // not.
    Diff::new(entry!(
        0x0065_8950,
        manager::string_map_set_at(Ptr<_>, u32, u32)
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[1, 3]), Input::Flag])
    .setup(|e, case: &Case| {
        world(e);
        let map = string_map(e, case.word(1), case.word(2), &[b"Head", b"Hat"]);
        let key = text(
            e,
            [b"hEAD".as_slice(), b"Hat", b"Eyes"][case.word(0) as usize],
        );
        vec![map, key, 0x4440]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_8ad0,
        manager::string_map_set_value(Ptr<_>, u32, u32, u32)
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .inputs(&[Input::Flag, Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        world(e);
        let map = string_map(e, 1, case.word(0), &[]);
        let item = junk(e, 0xc);
        let key = text(e, [b"Head".as_slice(), b""][case.word(1) as usize]);
        vec![map, item, key, 0x4440]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_8b80,
        manager::string_map_free_key(Ptr<_>, u32)
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .inputs(&[Input::Of(&[1, 0, 0x100])])
    .setup(|e, case: &Case| {
        world(e);
        let map = string_map(e, 1, 0, &[]);
        e.mem.set_u8(map + 0x10, case.word(0) as u8);
        e.mem.set_u8(map + 0x11, (case.word(0) >> 8) as u8);
        let item = junk(e, 0xc);
        vec![map, item]
    })
    .run()
    .assert_same();
    // The destructors, on maps of three buckets holding three keys, copying keys or not.
    let map_setup = |e: &mut Engine, case: &Case| {
        world(e);
        vec![string_map(e, 3, case.word(0), &[b"Head", b"Hat", b"Eyes"])]
    };
    Diff::new(entry!(
        0x0065_8bb0,
        manager::case_insensitive_map_destruct(Ptr<_>)
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .inputs(&[Input::Flag])
    .setup(map_setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_8d30,
        manager::string_template_map_destruct_forward(Ptr<_>)
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .inputs(&[Input::Flag])
    .setup(map_setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_8d50,
        manager::string_template_map_destruct(Ptr<_>)
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .inputs(&[Input::Flag])
    .setup(map_setup)
    .run()
    .assert_same();
    Diff::new(entry!(0x0065_8e10, manager::ni_t_map_destruct(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .goes_by_address(MATRIX_VECTOR)
        .inputs(&[Input::Flag])
        .setup(map_setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_8e70, manager::map_base_destruct(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .goes_by_address(MATRIX_VECTOR)
        .inputs(&[Input::Flag])
        .setup(map_setup)
        .run()
        .assert_same();
    let deleting_setup = |e: &mut Engine, case: &Case| {
        world(e);
        let map = string_map(e, 3, case.word(1), &[b"Head", b"Hat", b"Eyes"]);
        vec![map, case.word(0)]
    };
    let flags = [Input::Of(&[0, 1, 2, 3]), Input::Flag];
    Diff::new(entry!(
        0x0065_8d00,
        manager::case_insensitive_map_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .inputs(&flags)
    .setup(deleting_setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_8ea0,
        manager::map_base_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .inputs(&flags)
    .setup(deleting_setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_8ed0,
        manager::ni_t_map_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .inputs(&flags)
    .setup(deleting_setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_8f00,
        manager::string_template_map_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .inputs(&flags)
    .setup(deleting_setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_92c0,
        manager::string_map_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .inputs(&flags)
    .setup(deleting_setup)
    .run()
    .assert_same();
    // The constructors: hash sizes 0, 1 and the model map's 0x25; the copy-keys byte from a word.
    let construct_setup = |e: &mut Engine, case: &Case| {
        world(e);
        vec![junk(e, 0x14), case.word(0), case.word(1)]
    };
    let sizes = [Input::Of(&[0x25, 0, 1]), Input::Of(&[1, 0, 0x102])];
    Diff::new(entry!(
        0x0065_9230,
        manager::string_map_construct(Ptr<_>, u32, u8) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .inputs(&sizes)
    .setup(construct_setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_9330,
        manager::string_template_map_construct(Ptr<_>, u32, u8) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .inputs(&sizes)
    .setup(construct_setup)
    .run()
    .assert_same();
    let base_setup = |e: &mut Engine, case: &Case| {
        world(e);
        vec![junk(e, 0x14), case.word(0)]
    };
    Diff::new(entry!(
        0x0065_9460,
        manager::ni_t_map_construct(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .inputs(&sizes[..1])
    .setup(base_setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_9490,
        manager::map_base_construct(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .inputs(&sizes[..1])
    .setup(base_setup)
    .run()
    .assert_same();
}

#[test]
fn manager_semaphore() {
    Diff::new(entry!(
        0x0065_9500,
        manager::semaphore_construct(Ptr<_>, u32, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .goes_by_address(MATRIX_VECTOR)
    .inputs(&[Input::Of(&[1, 0, 5]), Input::Of(&[1, 0x7fff_ffff])])
    .setup(|e, case: &Case| {
        world(e);
        vec![junk(e, 0xc), case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0065_9540, manager::semaphore_close(Ptr<_>) -> u32))
        .family(&facegen::FACEGEN)
        .goes_by_address(MATRIX_VECTOR)
        .inputs(&[Input::Of(&[0x7f4, 0])])
        .setup(|e, case: &Case| {
            world(e);
            let this = junk(e, 0xc);
            e.mem.set_u32(this + 8, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}
