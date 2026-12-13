//! `TESObjectREFR::InitHavokForPlaceableWater` (`0056c8f0`) runs on a placeable water reference from
//! a seed: its parent cell (none, or an exterior cell with a grid from a table), the exterior Havok
//! world (none or one), its base form (none, a cell water type or another), its 3D root with a
//! rotation (found through `TESObjectREFR::Get3D`'s slot or a stand-in slot), its position, and the
//! root's collision object, shape and shape kind. The water height comes from a table that holds a
//! value whose difference from 500 rounds differently at 24 and 53 bits.
//!
//! What stands in: the game's allocator and the slot 4 of the Havok allocator the thread's memory
//! router (`TlsGetValue`) holds (a fresh block filled with a pattern, or none, by size and seed),
//! the Havok constructors but the family's own, what the family's body, collision object and
//! creation info setters call (the base classes' constructors, the body's member constructor and
//! `Init`, the vector copy and the byte store), the creation info's constructor and destructor, the
//! quaternion helpers but the identity, the cell's water height, the root's collision object, the
//! extra data lookup and add, the log, the body's slots 0x9c and 0xe4 in `bhkRigidBody`'s vtable
//! and the reference's slots 0x1d8, 0x1dc, 0x1f4 (and 0x1d0 when it is not `Get3D`). They record
//! what they are handed in the control page, so the values the function builds show in memory.
//!
//! `0056d230` runs on a node whose local rotation (+0x34) is from a table, the quaternion
//! (`00a6df40`) native as the collision family's.

use super::{ret, Draw, CONTROL, VT_FN};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input, MAIN_THREAD, OTHER_THREADS};
use engine_core::typed::leaf;
use engine_core::units::crt::set_x87_control_word;
use engine_typed::cell_refs::{placeable_water, CELL_REFS};
use engine_typed::{ai_queries, collision, dispatch, distant_terrain, facegen, havok};

/// The function under test.
const INIT_HAVOK: u32 = 0x0056_c8f0;

/// The exe's constants and globals the function and its typed callees read.
const HALF_WIDTH: u32 = 0x0101_8bfc;
const HALF_HEIGHT: u32 = 0x0101_3d84;
const BOX_RADIUS: u32 = 0x011b_153c;
const WATER_DEPTH: u32 = 0x0103_01a8;
const HAVOK_SCALE: u32 = 0x011c_582c;
const EXTERIOR_WORLD: u32 = 0x011c_a0d8;
/// The Havok members' globals: the instance counters, the identity quaternion, the memory router's
/// TLS index and `bhkRigidBody`'s vtable.
const WORLD_OBJECT_COUNT: u32 = 0x0126_810c;
const RIGID_BODY_COUNT: u32 = 0x0126_81bc;
const ENTITY_COUNT: u32 = 0x0126_81fc;
const IDENTITY_QUATERNION: u32 = 0x010c_71b0;
const ROUTER_INDEX_GLOBAL: u32 = 0x0126_8108;
/// The Havok reference-count lock record (`hkReferencedObject`'s, `012681d4`).
const REF_LOCK_RECORD: u32 = 0x0126_81d4;
const RIGID_BODY_VTABLE: u32 = 0x0103_01b4;
const GLOBAL_PAGES: [u32; 8] = [
    0x0101_8000,
    0x0101_3000,
    0x011b_1000,
    0x0103_0000,
    0x011c_5000,
    0x011c_a000,
    0x0126_8000,
    0x010c_7000,
];

/// The stand-ins' answers and records in the control page.
const IS_CELL_WATER: u32 = CONTROL;
const NO_HAVOK_BLOCK: u32 = CONTROL + 4;
const NO_BLOCK: u32 = CONTROL + 8;
const COLLISION_ANSWER: u32 = CONTROL + 0xc;
const FLAGS_ANSWER: u32 = CONTROL + 0x10;
const NAME_ANSWER: u32 = CONTROL + 0x14;
const HEIGHT_ANSWER: u32 = CONTROL + 0x18;
/// The memory router `TlsGetValue` answers for the index at [`ROUTER_INDEX_GLOBAL`], and the byte
/// the body's slot 0x9c answers.
const ROUTER_ANSWER: u32 = CONTROL + 0x20;
const ADD_ANSWER: u32 = CONTROL + 0x24;
/// Whether the game's allocator refuses the body's block.
const NO_BODY: u32 = CONTROL + 0x28;
/// The last position and rotation the creation info was given, and the counts of the steps whose
/// reach the tests check.
const POSITION_SET: u32 = CONTROL + 0x40;
const ROTATION_SET: u32 = CONTROL + 0x50;
const COUNTS: u32 = CONTROL + 0x80;
const ADDED: u32 = 0;
const NO_COLLISION_LOGGED: u32 = 1;
const NO_SHAPE_LOGGED: u32 = 2;
const FLAGS_ADDED: u32 = 3;
const BODY_FLAGGED: u32 = 4;
const DROPPED: u32 = 5;
const NULL_BODY_LINKED: u32 = 6;
const STEPS: usize = 7;

/// Which allocation sizes get no block: bits of [`NO_HAVOK_BLOCK`] (Havok's: the box shape, the
/// material, the shape wrapper) and of [`NO_BLOCK`] (the game's: the collision object and the
/// `BSXFlags`). The game's block for the body is refused by [`NO_BODY`].
const HAVOK_SIZES: [u32; 3] = [0x30, 0x10, 0x1c];
const SIZES: [u32; 2] = [0x14, 0x10];
const BODY_SIZE: u32 = 0x1c;
/// The creation info's setters copy their vectors with `MOVAPS` (`004a3f29`, `004a3f2c`), which
/// faults on an address that isn't 16-byte aligned.
const MOVAPS_ALIGN: u32 = 0x10;

/// The reference's words: its form id, base form, parent cell, loaded data, position, the 3D root
/// its stand-in slot answers.
const REF_FORM_ID: u32 = 0xc;
const REF_BASE: u32 = 0x20;
const REF_POSITION: u32 = 0x30;
const REF_CELL: u32 = 0x40;
const REF_LOADED: u32 = 0x64;
const REF_3D: u32 = 0x108;
const REF_SIZE: u32 = 0x120;

/// The slots the function calls on the reference and the body.
const SLOT_GET_3D: u32 = 0x1d0;
const SLOT_BOUNDS_MIN: u32 = 0x1d8;
const SLOT_BOUNDS_MAX: u32 = 0x1dc;
const SLOT_POSITION: u32 = 0x1f4;
const SLOT_BODY_FLAG: u32 = 0xe4;
const SLOT_ADD_TO_WORLD: u32 = 0x9c;
const SLOT_ALLOCATE: u32 = 4;
const GET_3D: u32 = 0x0043_fcd0;

/// The callees by address.
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const ALLOCATE: u32 = 0x00aa_13e0;
const BASE_IS_CELL_WATER: u32 = 0x0045_2440;
const BOX_SHAPE_NEW: u32 = 0x00c9_ddb0;
const MATERIAL_NEW: u32 = 0x0056_d5f0;
const CINFO_NEW: u32 = 0x00c8_f510;
const CINFO_DROP: u32 = 0x0056_d730;
const COPY_VECTOR4: u32 = 0x004a_3f10;
const STORE_BYTE: u32 = 0x0054_07b0;
const QUATERNION_NEW: u32 = 0x0062_40d0;
const QUATERNION_FROM_NODE: u32 = 0x0056_1500;
const QUATERNION_FROM_ROTATION: u32 = 0x00a6_df40;
const CELL_WATER_HEIGHT: u32 = 0x0054_71e0;
const WORLD_OBJECT_BASE_NEW: u32 = 0x004b_5120;
const RIGID_BODY_MEMBER_NEW: u32 = 0x004e_e810;
const RIGID_BODY_INIT: u32 = 0x00c8_d650;
const COLLISION_OBJECT_BASE_NEW: u32 = 0x00c6_b950;
const BSX_FLAGS_NAME: u32 = 0x0044_8a80;
const NODE_GET_EXTRA_DATA: u32 = 0x00a5_bdd0;
const BSX_FLAGS_NEW: u32 = 0x00c4_2f70;
const NODE_ADD_EXTRA_DATA: u32 = 0x00a5_bca0;
const BSX_FLAGS_SET: u32 = 0x0051_9230;
const COLLISION_SET_BODY: u32 = 0x00c6_b980;
const BODY_SET_NODE: u32 = 0x00c8_5c10;
const NODE_COLLISION: u32 = 0x004a_8b00;
const LOG: u32 = 0x005b_5e40;
const NO_COLLISION: u32 = 0x0103_016c;

/// The cell's grid coordinates the seeds pick from: zero, small of both signs, and ones whose cell
/// centre (`x << 12 + 0x800`) has more than a float's 24 bits or wraps.
const GRID: [u32; 8] = [
    0,
    1,
    0xffff_fffd,
    0x0007_ffff,
    0x00ab_cdef,
    0xfedc_ba98,
    0x7fff_ffff,
    0x8000_0000,
];

/// The water heights (as `ST0`'s double): `1 + 2^-16 + 2^-52`, whose difference from 500 rounded
/// once to 24 bits is `-(499 - 2^-15)` but rounded to 53 bits is the tie `-(499 - 2^-16)` that the
/// float store then rounds to even, -499; an ordinary double; a large negative one; 500 (zero).
const HEIGHTS: [u64; 4] = [
    0x3ff0_0010_0000_0001,
    0x4093_4a45_8793_dd98,
    0xc1e6_5a0b_c013_3333,
    0x407f_4000_0000_0000,
];
const TIE_HEIGHT: u32 = 0;

/// What a seed draws.
#[derive(Clone, Copy)]
struct Water {
    cell: bool,
    world: bool,
    base: bool,
    cell_water: bool,
    grid: [u32; 2],
    own_get_3d: bool,
    collision: bool,
    shape: bool,
    kind: u32,
    no_havok_block: u32,
    no_block: u32,
    flags: bool,
    scale: u32,
    no_body: bool,
}

impl Water {
    fn draw(seed: u32) -> Water {
        let mut d = Draw(seed.wrapping_mul(0x9e37_79b9) ^ 0x0c8f);
        let no_block = |d: &mut Draw, count: usize| {
            (0..count).fold(0, |mask, bit| mask | (u32::from(d.next(4) == 0) << bit))
        };
        let mut w = Water {
            cell: d.next(10) != 0,
            world: d.next(10) != 0,
            base: d.next(10) != 0,
            cell_water: d.next(2) != 0,
            grid: [GRID[d.next(8) as usize], GRID[d.next(8) as usize]],
            own_get_3d: d.next(2) != 0,
            collision: d.next(6) != 0,
            shape: d.next(6) != 0,
            kind: [0x1b, 0x1a, 0x1c, 0x1b, 0x0d][d.next(5) as usize],
            no_havok_block: no_block(&mut d, HAVOK_SIZES.len()),
            no_block: no_block(&mut d, SIZES.len()),
            flags: d.next(2) != 0,
            // 0.5, and the 1/7 the game sets (Havok's units are 7 game units).
            scale: [0x3f00_0000, 0x3e12_4925][d.next(2) as usize],
            no_body: false,
        };
        // Only for the reference's own shape: the box flags the null body through its vtable
        // (`0056cdb8`), which the exe can't survive either.
        w.no_body = !w.cell_water && d.next(3) == 0;
        w
    }
}

const SEEDS: &[u32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49,
    50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63,
];

/// A block of `size` bytes filled with the `0x6b` pattern.
fn junk(e: &mut Engine, size: u32) -> u32 {
    let block = e.mem.alloc(size);
    for at in (0..size).step_by(4) {
        e.mem.set_u32(block + at, 0x6b6b_6b6b);
    }
    block
}

fn words(e: &mut Engine, at: u32, values: &[u32]) {
    for (i, v) in values.iter().enumerate() {
        e.mem.set_u32(at + 4 * i as u32, *v);
    }
}

fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    for i in 0..4 {
        let v = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, v);
    }
}

fn count<const K: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    let n = e.mem.u32(COUNTS + 4 * K);
    e.mem.set_u32(COUNTS + 4 * K, n + 1);
    Ret::default()
}

/// A fresh junk block of `size`, or none when `size` is the `mask`ed one of `sizes`.
fn block_unless(e: &mut Engine, size: u32, mask: u32, sizes: &[u32]) -> Ret {
    let refused = sizes
        .iter()
        .position(|s| *s == size)
        .is_some_and(|bit| mask & (1 << bit) != 0);
    ret(if refused { 0 } else { junk(e, size) })
}

/// A constructor's stand-in: its words past `this` kept in the object, `this` answered.
fn construct(e: &mut Engine, a: &[u32]) -> Ret {
    for (i, w) in a[1..].iter().enumerate() {
        e.mem.set_u32(a[0] + 4 * i as u32, *w);
    }
    ret(a[0])
}

fn stand_ins(e: &mut Engine) {
    e.map(CONTROL, 0x1000);
    for page in GLOBAL_PAGES {
        e.map(page, 0x1000);
    }
    e.register(TLS_GET_VALUE, |e, a| {
        ret(if a[0] == e.mem.u32(ROUTER_INDEX_GLOBAL) {
            e.mem.u32(ROUTER_ANSWER)
        } else {
            0
        })
    });
    e.register(VT_FN + SLOT_ALLOCATE, |e, a| {
        let mask = e.mem.u32(NO_HAVOK_BLOCK);
        block_unless(e, a[1], mask, &HAVOK_SIZES)
    });
    e.register(ALLOCATE, |e, a| {
        if a[0] == BODY_SIZE && e.mem.u32(NO_BODY) != 0 {
            return ret(0);
        }
        let mask = e.mem.u32(NO_BLOCK);
        block_unless(e, a[0], mask, &SIZES)
    });
    e.register(BASE_IS_CELL_WATER, |e, _| ret(e.mem.u32(IS_CELL_WATER)));
    for addr in [
        BOX_SHAPE_NEW,
        MATERIAL_NEW,
        QUATERNION_NEW,
        COLLISION_OBJECT_BASE_NEW,
        BSX_FLAGS_NEW,
    ] {
        e.register(addr, construct);
    }
    // The base class's constructor and the body's member: each its mark over its first word.
    e.register(WORLD_OBJECT_BASE_NEW, |e, a| {
        e.mem.set_u32(a[0], WORLD_OBJECT_BASE_NEW);
        ret(a[0])
    });
    e.register(RIGID_BODY_MEMBER_NEW, |e, a| {
        e.mem.set_u32(a[0], RIGID_BODY_MEMBER_NEW);
        ret(a[0])
    });
    // `bhkRigidBody::Init`: the creation info kept, and the position and rotation it was given.
    e.register(RIGID_BODY_INIT, |e, a| {
        e.mem.set_u32(a[0] + 4, a[1]);
        copy_vector(e, a[1] + 0x30, POSITION_SET);
        copy_vector(e, a[1] + 0x40, ROTATION_SET);
        Ret::default()
    });
    e.register(COPY_VECTOR4, |e, a| {
        assert!(
            a[0] % MOVAPS_ALIGN == 0 && a[1] % MOVAPS_ALIGN == 0,
            "MOVAPS of an unaligned vector: {:08x} from {:08x}",
            a[0],
            a[1]
        );
        copy_vector(e, a[1], a[0]);
        ret(a[0])
    });
    e.register(STORE_BYTE, |e, a| {
        e.mem.set_u8(a[0], a[1].to_le_bytes()[0]);
        Ret::default()
    });
    // The creation info's constructor leaves its own pattern, so the shape and filter stores show.
    e.register(CINFO_NEW, |e, a| {
        for at in (0..0xe0).step_by(4) {
            e.mem.set_u32(a[0] + at, 0x5a5a_0000 + at);
        }
        ret(a[0])
    });
    e.register(CINFO_DROP, count::<DROPPED>);
    // The rotation from the node's quaternion: its lanes in reverse.
    e.register(QUATERNION_FROM_NODE, |e, a| {
        for i in 0..4 {
            let v = e.mem.u32(a[1] + 4 * i);
            e.mem.set_u32(a[0] + 12 - 4 * i, v);
        }
        Ret::default()
    });
    // The quaternion of a rotation: the matrix's first four words.
    e.register(QUATERNION_FROM_ROTATION, |e, a| {
        copy_vector(e, a[1], a[0]);
        Ret::default()
    });
    e.register(CELL_WATER_HEIGHT, |e, _| Ret {
        st0: f64::from_bits(e.mem.u64(HEIGHT_ANSWER)),
        ..Ret::default()
    });
    e.register(BSX_FLAGS_NAME, |e, _| ret(e.mem.u32(NAME_ANSWER)));
    e.register(NODE_GET_EXTRA_DATA, |e, _| ret(e.mem.u32(FLAGS_ANSWER)));
    e.register(NODE_ADD_EXTRA_DATA, count::<FLAGS_ADDED>);
    e.register(BSX_FLAGS_SET, |e, a| {
        if a[0] != 0 {
            e.mem.set_u32(a[0] + 0xc, a[1] | a[2] << 8);
        }
        Ret::default()
    });
    e.register(COLLISION_SET_BODY, |e, a| {
        if a[0] != 0 {
            e.mem.set_u32(a[0] + 0x10, a[1]);
        }
        Ret::default()
    });
    e.register(BODY_SET_NODE, |e, a| {
        if a[0] == 0 {
            return count::<NULL_BODY_LINKED>(e, a);
        }
        e.mem.set_u32(a[0] + 8, a[1]);
        Ret::default()
    });
    e.register(VT_FN + SLOT_ADD_TO_WORLD, |e, a| {
        count::<ADDED>(e, a);
        ret(e.mem.u32(ADD_ANSWER))
    });
    e.register(NODE_COLLISION, |e, _| ret(e.mem.u32(COLLISION_ANSWER)));
    e.register(LOG, |e, a| {
        if a[0] == NO_COLLISION {
            count::<NO_COLLISION_LOGGED>(e, a)
        } else {
            count::<NO_SHAPE_LOGGED>(e, a)
        }
    });
    e.register(VT_FN + SLOT_GET_3D, |e, a| ret(e.mem.u32(a[0] + REF_3D)));
    e.register(VT_FN + SLOT_BOUNDS_MIN, |e, a| {
        words(e, a[1], &[0xc4e0_0001, 0xc4e0_0003, 0xc2c8_0005]);
        Ret::default()
    });
    e.register(VT_FN + SLOT_BOUNDS_MAX, |e, a| {
        words(e, a[1], &[0x44e0_0007, 0x44e0_0009, 0x42c8_000b]);
        Ret::default()
    });
    e.register(VT_FN + SLOT_POSITION, |_, a| ret(a[0] + REF_POSITION));
    e.register(VT_FN + SLOT_BODY_FLAG, count::<BODY_FLAGGED>);
}

/// The world of `w` with the water height `height`: the reference.
fn water_world(e: &mut Engine, w: Water, height: u64) -> u32 {
    stand_ins(e);
    // The reference-count lock record, with locking off: the shape wrapper's constructor takes a
    // reference on what it wraps.
    let lock = junk(e, 0x20);
    e.mem.set_u32(lock + 8, 0);
    e.mem.set_u32(REF_LOCK_RECORD, lock);
    e.mem.set_u32(HALF_WIDTH, 2048f32.to_bits());
    e.mem.set_u32(HALF_HEIGHT, 500f32.to_bits());
    e.mem.set_u32(BOX_RADIUS, 0x3d4c_cccd);
    e.mem.set_u64(WATER_DEPTH, 500f64.to_bits());
    e.mem.set_u32(HAVOK_SCALE, w.scale);
    e.mem
        .set_u32(EXTERIOR_WORLD, if w.world { 0x0712_3450 } else { 0 });
    e.mem.set_u32(IS_CELL_WATER, u32::from(w.cell_water));
    e.mem.set_u32(NO_HAVOK_BLOCK, w.no_havok_block);
    e.mem.set_u32(NO_BLOCK, w.no_block);
    e.mem.set_u32(NO_BODY, u32::from(w.no_body));
    e.mem.set_u64(HEIGHT_ANSWER, height);
    e.mem.set_u32(NAME_ANSWER, 0x0713_5790);
    let flags = if w.flags { junk(e, 0x10) } else { 0 };
    e.mem.set_u32(FLAGS_ANSWER, flags);
    for slot in [SLOT_BODY_FLAG, SLOT_ADD_TO_WORLD] {
        e.mem.set_u32(RIGID_BODY_VTABLE + slot, VT_FN + slot);
    }
    e.mem.set_u32(ADD_ANSWER, 0x0100 | u32::from(w.flags));
    // The Havok members' counters and the identity quaternion as the exe's data holds it.
    for (counter, count) in [
        (WORLD_OBJECT_COUNT, 0x11),
        (ENTITY_COUNT, 0x22),
        (RIGID_BODY_COUNT, 0x33),
    ] {
        e.mem.set_u32(counter, count);
    }
    words(e, IDENTITY_QUATERNION, &[0, 0, 0, 0x3f80_0000]);
    // The thread's memory router and its allocator (+0x10), whose slot 4 hands out the blocks.
    let index = 5 + w.no_havok_block;
    e.mem.set_u32(ROUTER_INDEX_GLOBAL, index);
    let allocator_vtable = junk(e, 0x10);
    e.mem
        .set_u32(allocator_vtable + SLOT_ALLOCATE, VT_FN + SLOT_ALLOCATE);
    let allocator = junk(e, 0x10);
    e.mem.set_u32(allocator, allocator_vtable);
    let router = junk(e, 0x20);
    e.mem.set_u32(router + 0x10, allocator);
    e.mem.set_u32(ROUTER_ANSWER, router);
    // `0056d280` stores the size at the block's +4 before its caller tests the block (`0056d2b0`),
    // so a null block is written at address 4: the page is there for the null branches to run.
    if w.no_havok_block != 0 {
        e.map(0, 0x10);
    }

    let vtable = e.mem.alloc(0x200);
    for slot in [SLOT_GET_3D, SLOT_BOUNDS_MIN, SLOT_BOUNDS_MAX, SLOT_POSITION] {
        e.mem.set_u32(vtable + slot, VT_FN + slot);
    }
    if w.own_get_3d {
        e.mem.set_u32(vtable + SLOT_GET_3D, GET_3D);
    }
    let r = junk(e, REF_SIZE);
    e.mem.set_u32(r, vtable);
    e.mem.set_u32(r + REF_FORM_ID, 0x0012_3abc);
    let base = if w.base { junk(e, 0x50) } else { 0 };
    e.mem.set_u32(r + REF_BASE, base);
    words(
        e,
        r + REF_POSITION,
        &[0x4567_89ab, 0xc612_3457, 0x43fe_dcbb],
    );
    let cell = if w.cell {
        let cell = junk(e, 0x60);
        e.mem.set_u8(cell + 0x24, 0x6a);
        let data = junk(e, 0x10);
        words(e, data, &w.grid);
        e.mem.set_u32(cell + 0x48, data);
        cell
    } else {
        0
    };
    e.mem.set_u32(r + REF_CELL, cell);
    // The 3D root with its local rotation, as `Get3D` finds it (the loaded data's +0x14) and as the
    // stand-in slot answers it.
    let node = junk(e, 0x60);
    words(
        e,
        node + 0x34,
        &[
            0x3f6a_0001,
            0x3e8b_0003,
            0xbea1_0005,
            0x3d10_0007,
            0x3f71_0009,
            0x3e33_000b,
            0x3e9c_000d,
            0xbe0f_000f,
            0x3f55_0011,
        ],
    );
    let loaded = junk(e, 0x20);
    e.mem.set_u32(loaded + 0x14, node);
    e.mem.set_u32(r + REF_LOADED, loaded);
    e.mem.set_u32(r + REF_3D, node);
    // The collision object: its body at +0x10, whose loaded holder (+8) keeps the shape's pointer at
    // its +0x10; the shape's kind at +0xc.
    let collision = if w.collision {
        let shape = junk(e, 0x20);
        e.mem.set_u32(shape + 0xc, w.kind);
        let held = junk(e, 0x80);
        e.mem.set_u32(held + 0x10, if w.shape { shape } else { 0 });
        let rigid = junk(e, 0x20);
        e.mem.set_u32(rigid + 8, held);
        let collision = junk(e, 0x20);
        e.mem.set_u32(collision + 0x10, rigid);
        collision
    } else {
        0
    };
    e.mem.set_u32(COLLISION_ANSWER, collision);
    r
}

/// What every Diff of `0056c8f0` names and leaves to stand-ins.
trait InitHavokCase {
    fn init_havok_case(self) -> Diff;
}

impl InitHavokCase for Diff {
    fn init_havok_case(self) -> Diff {
        self.family_with_doubles(&CELL_REFS)
            .family(&leaf::LEAVES)
            .family_with_doubles(&ai_queries::AI_QUERIES)
            .family_with_doubles(&dispatch::DISPATCH)
            .family_with_doubles(&distant_terrain::DISTANT_TERRAIN)
            .family_with_doubles(&havok::HAVOK)
            .family_with_doubles(&facegen::FACEGEN)
            // The extra data lookup (the scene family's) and the quaternion (the collision family's,
            // tested with its node below) stand in.
            .goes_by_address(&[NODE_GET_EXTRA_DATA, QUATERNION_FROM_ROTATION])
            // The cell's Havok world and grid (the game update family's) as their translations: the
            // typed world reads the exterior world in place where the translation reads it through
            // `00559450`, which this function also calls itself, so the read can't be ignored here.
            .goes_by_address(&[0x0045_43c0, 0x0054_4c30, 0x0054_4c60])
            // What the dispatch family's translations call plainly: the Havok scale (`004a3e00`'s) and the
            // holder's lock, unlock and lock address (`0043b560`'s).
            .translation_calls_plainly(&[0x004a_3e90, 0x0043_b5b0, 0x0043_b5f0, 0x0043_b5d0])
    }
}

/// The function against its translation over the seeds' worlds and every water height, under both
/// threads' control words.
#[test]
fn init_havok_for_placeable_water() {
    let indices: &'static [u32] = &[0, 1, 2, 3];
    Diff::new(entry!(
        0x0056_c8f0,
        placeable_water::init_havok_for_placeable_water(u32)
    ))
    .init_havok_case()
    .inputs(&[Input::Of(SEEDS), Input::Of(indices)])
    .setup(|e, case| {
        let w = Water::draw(case.word(0));
        vec![water_world(e, w, HEIGHTS[case.word(1) as usize])]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

/// The steps each seed's world reaches, on the translation.
fn reached(seed: u32) -> [u32; STEPS] {
    let mut e = Engine::new_untyped_for_test();
    let r = water_world(&mut e, Water::draw(seed), HEIGHTS[1]);
    e.call(INIT_HAVOK, &args![r]);
    std::array::from_fn(|k| e.mem.u32(COUNTS + 4 * k as u32))
}

/// The seeds reach every exit and branch: no cell, no world, no base form, the cell's box (with and
/// without its blocks), the reference's own shape (with and without the game's block for its body),
/// a missing collision object and shape (each logged), the skipped shape kind, and a root with and
/// without its `BSXFlags`.
#[test]
fn init_havok_seeds_reach_every_branch() {
    let mut steps = [0u32; STEPS];
    let (mut early, mut boxes, mut own, mut skipped) = (0, 0, 0, 0);
    let (mut no_havok_block, mut no_block, mut own_get_3d) = ([0; 3], [0; 2], 0);
    for &seed in SEEDS {
        let w = Water::draw(seed);
        let counts = reached(seed);
        for (sum, n) in steps.iter_mut().zip(counts) {
            *sum += n;
        }
        let ready = w.cell && w.world && w.base;
        early += u32::from(!ready);
        if !ready {
            assert_eq!(counts, [0; STEPS], "seed {seed} went past the first exit");
            continue;
        }
        if counts[NULL_BODY_LINKED as usize] != 0 {
            assert!(
                w.no_body,
                "seed {seed} linked a null body it was given a block for"
            );
            assert_eq!(counts[ADDED as usize], 0, "seed {seed} added a null body");
        }
        if counts[ADDED as usize] != 0 {
            boxes += u32::from(w.cell_water);
            own += u32::from(!w.cell_water);
            own_get_3d += u32::from(w.own_get_3d);
            for (bit, n) in no_havok_block.iter_mut().enumerate() {
                *n += u32::from(w.no_havok_block & (1 << bit) != 0);
            }
            for (bit, n) in no_block.iter_mut().enumerate() {
                *n += u32::from(w.no_block & (1 << bit) != 0);
            }
        }
        skipped += u32::from(
            !w.cell_water
                && w.collision
                && w.shape
                && w.kind == 0x1b
                && counts[ADDED as usize] == 0,
        );
    }
    assert!(early >= 3, "too few seeds stop at the first exit: {early}");
    for (k, n) in steps.iter().enumerate() {
        assert!(*n > 0, "no seed reaches step {k}: {steps:?}");
    }
    assert!(boxes > 0 && own > 0, "boxes {boxes}, own shapes {own}");
    assert!(skipped > 0, "no seed skips the shape kind 0x1b");
    assert!(own_get_3d > 0, "no body made through Get3D's slot");
    assert!(
        no_havok_block.iter().chain(&no_block).all(|n| *n > 0),
        "a missing block is never reached: {no_havok_block:?} {no_block:?}"
    );
    // Every case without the exits has the box flagged once per box.
    assert_eq!(steps[BODY_FLAGGED as usize], boxes);
    assert_eq!(
        steps[DROPPED as usize],
        boxes + own + steps[NULL_BODY_LINKED as usize]
    );
}

/// The box's depth (the water height less 500, `FSUB qword` then `FSTP dword`) at the tie height:
/// the main thread's 24 bits and the other threads' 53 bits store different floats, and the native
/// side matches each.
#[test]
fn init_havok_box_depth_rounds_by_thread() {
    let w = Water {
        cell: true,
        world: true,
        base: true,
        cell_water: true,
        no_havok_block: 0,
        no_block: 0,
        scale: 0x3f00_0000,
        no_body: false,
        ..Water::draw(0)
    };
    let tie: &'static [u32] = &[TIE_HEIGHT];
    for control in [MAIN_THREAD, OTHER_THREADS] {
        Diff::new(entry!(
            0x0056_c8f0,
            placeable_water::init_havok_for_placeable_water(u32)
        ))
        .init_havok_case()
        .control_words(&[control])
        .inputs(&[Input::Of(tie)])
        .setup(move |e, case| vec![water_world(e, w, HEIGHTS[case.word(0) as usize])])
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
    }
    let [main, other] = [MAIN_THREAD, OTHER_THREADS].map(|control| {
        let mut e = Engine::new_untyped_for_test();
        let r = water_world(&mut e, w, HEIGHTS[TIE_HEIGHT as usize]);
        set_x87_control_word(&mut e, control);
        e.call(INIT_HAVOK, &args![r]);
        // Half the depth, in Havok's units at the scale 0.5.
        e.mem.f32(POSITION_SET + 8)
    });
    assert_eq!(main, -(499.0 - 2f32.powi(-15)) / 2.0);
    assert_eq!(other, -499.0 / 2.0);
}

/// `0056d230` against its translation: the node's rotation (+0x34) of every sign of trace, the
/// quaternion native as the collision family's.
#[test]
fn local_rotation_quaternion() {
    let rotations: &'static [u32] = &[0, 1, 2];
    Diff::new(entry!(
        0x0056_d230,
        placeable_water::local_rotation_quaternion(u32, u32)
    ))
    .family(&CELL_REFS)
    .family(&collision::COLLISION)
    // The native quaternion takes its square roots with `FSQRT`, not the CRT's `_CIsqrt`.
    .goes_by_address(&[0x00ec_6040])
    .ignore_calls(&[0x00ec_6040])
    .inputs(&[Input::Of(rotations)])
    .setup(|e, case| {
        for page in [0x0101_1000, 0x0101_2000, 0x011a_9000] {
            e.map(page, 0x1000);
        }
        e.mem.set_u64(0x0101_1588, 0.5f64.to_bits());
        e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
        words(e, 0x011a_9e98, &[1, 2, 0]);
        let diagonal = [
            [0x3f1f_4b68, 0x3f3e_2695, 0x3f76_f2d6],
            [0xbf80_0000, 0x3f40_0001, 0xbf00_0003],
            [0xbf20_0005, 0xbf10_0007, 0x3f30_0009],
        ][case.word(0) as usize];
        let node = junk(e, 0x60);
        words(
            e,
            node + 0x34,
            &[
                diagonal[0],
                0x3e11_0001,
                0xbe22_0003,
                0x3d33_0005,
                diagonal[1],
                0x3e44_0007,
                0xbd55_0009,
                0x3e66_000b,
                diagonal[2],
            ],
        );
        let out = junk(e, 0x10);
        vec![node, out]
    })
    .run()
    .assert_same();
}
