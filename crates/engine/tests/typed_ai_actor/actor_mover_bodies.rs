//! The differential tests of `ActorMover` (batch ai-014, `engine_typed::ai::actor_mover`) against
//! their translations (`engine_fallout_ai::units/fallout_ai/actormover.rs`), under both x87 control
//! words.
//!
//! The world of a seed: the mover (its record, the exe's vtable with `ClearForcedMoveMode` in slot
//! 4), its actor with the actor's process, base form and cells, the player, a path handler, the
//! held and a queued request (their origin and destination locations), a path and its node, the
//! message queue, a save buffer, and the exe's constants and globals the bodies read. Each object's
//! vtable slots are doubles answering the seed's word (0 for a slot the world doesn't name); every
//! callee outside the AI family and the leaves is a double (the other families' typed callees by
//! address); the AI family's own callees run, in run 3 direct, the `Actor` ones among them on what
//! the actor carries: its visibility flags (+0x11c), its cached-values owner (+0xa8, the radius in
//! slot 0 and the width in slot 4), its walk speed (slot 0x458), its process's current package and
//! target (slots 0x27c and 0x128). Two picks stay narrow so a deep member isn't reached: the nav
//! mesh info is always there, so `SetPathingFailed` never places the actor (`008ad1c0`), and an
//! actor on furniture has no animation, so `GetOutofFurnitureQuick` never asks for its animation
//! group (`00897910`). A pointer the exe uses without a test is always there: a path comes with a
//! request and a handler, a wait for a path with a request, and the bodies that need one get the
//! full world (request, path, handler and process).

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input, MAIN_THREAD};
use engine_typed::ai::{actor_mover, AI};

/// Sixteen worlds for the bodies with many branches, the first eight for the others.
const SEEDS: [u32; 16] = seeds();
const FEW: &[u32] = SEEDS.split_at(8).0;
const ALL: &[u32] = &SEEDS;

const fn seeds() -> [u32; 16] {
    let mut s = [0u32; 16];
    let mut i = 0;
    while i < 16 {
        s[i] = i as u32 + 1;
        i += 1;
    }
    s
}

/// The world's own page: the thread gate's word, the load stream's cursor and its bytes.
const WORLD: u32 = 0x0300_0000;
const GATE_WORD: u32 = WORLD;
const CURSOR: u32 = WORLD + 4;
const STREAM: u32 = WORLD + 0x100;
const STREAM_LEN: u32 = 0x200;
/// Where the vtable slots' doubles go.
const FIRST_SLOT_FN: u32 = 0x00ff_0000;
/// The double in every slot the world doesn't name: answers 0.
const ZERO_SLOT_FN: u32 = FIRST_SLOT_FN - 4;

const MOVER_VTABLE: u32 = 0x0109_223c;
const UNSET_POINT: u32 = 0x011f_426c;
const PLAYER: u32 = 0x011d_ea3c;
const TES: u32 = 0x011d_ea10;
const GLOBAL_FLAGS: u32 = 0x011d_df38;
const TIMER: u32 = 0x011f_6394;
const CURRENT_OBJECT: u32 = 0x011d_f1a8;
const TASKS_ENABLED: u32 = 0x011d_fa19;
const TASKS_SECOND_FLAG: u32 = 0x011d_fa18;
/// The C runtime's `__sse2_available` (`_ftol2`'s SSE2 path).
const SSE2_AVAILABLE: u32 = 0x0127_0a6c;

const PAGES: [u32; 14] = [
    0x0101_1000,
    0x0101_2000,
    0x0101_6000,
    0x0101_7000,
    0x0101_e000,
    0x0102_9000,
    0x0103_2000,
    0x0109_2000,
    0x011d_d000,
    0x011d_e000,
    0x011d_f000,
    0x011f_4000,
    0x011f_6000,
    WORLD,
];

/// Coordinates: in grid cell 0, below it, far from it.
const COORDS: [u32; 5] = [0, 0x4120_0000, 0xc248_0000, 0x42c8_0000, 0x459c_4000];
/// Float answers: ordinary, zero, far below, a quiet NaN.
const FLOATS: [u32; 5] = [0x3f80_0000, 0, 0xc47a_0000, 0x4248_0000, 0x7fc0_0000];
/// Path handler result codes.
const RESULTS: [u32; 6] = [0, 1, 4, 5, 6, 7];
/// The pathfinder's verdicts.
const VERDICTS: [u32; 6] = [u32::MAX, 0, 1, 1, 2, 3];
/// A frame time, and a signalling NaN.
const DELTA_TIMES: [u32; 2] = [0x3d88_8889, 0x7f80_0001];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        st0: f64::from(f32::from_bits(eax)),
        ..Ret::default()
    }
}

fn ret_f(value: f32) -> Ret {
    ret(value.to_bits())
}

/// A callee with nothing to do: answers its first word.
fn this(_: &mut Engine, a: &[u32]) -> Ret {
    ret(a.first().copied().unwrap_or(0))
}

/// `*a[0] = a[1]`.
fn store(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[0], a[1]);
    ret(a[0])
}

/// `*a[0] = *a[1]`.
fn copy_word(e: &mut Engine, a: &[u32]) -> Ret {
    let w = e.mem.u32(a[1]);
    e.mem.set_u32(a[0], w);
    ret(a[0])
}

/// A request's copy constructor: the 0xb0 bytes (its vtable among them) copied.
fn copy_request(e: &mut Engine, a: &[u32]) -> Ret {
    for at in (0..0xb0).step_by(4) {
        let w = e.mem.u32(a[1] + at);
        e.mem.set_u32(a[0] + at, w);
    }
    ret(a[0])
}

fn xyz(e: &Engine, point: u32) -> [f32; 3] {
    [e.mem.f32(point), e.mem.f32(point + 4), e.mem.f32(point + 8)]
}

fn set_xyz(e: &mut Engine, point: u32, value: [f32; 3]) {
    for (at, v) in (0u32..).step_by(4).zip(value) {
        e.mem.set_f32(point + at, v);
    }
}

/// The seed's word stream.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as u32
    }
}

/// The world's picks and the vtable slots' doubles.
struct Builder {
    rng: Rng,
    next_fn: u32,
}

impl Builder {
    fn pick(&mut self, from: &[u32]) -> u32 {
        from[(self.rng.next() as usize) % from.len()]
    }

    fn func(&mut self, e: &mut Engine, f: impl FnMut(&mut Engine, &[u32]) -> Ret + 'static) -> u32 {
        let at = self.next_fn;
        self.next_fn += 4;
        e.register_double(at, f);
        at
    }

    /// A vtable whose `slots` answer their words (in `EAX` and as a float in `ST0`), its other
    /// slots 0.
    fn vtable(&mut self, e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x700);
        for at in (0..0x700).step_by(4) {
            e.mem.set_u32(vtable + at, ZERO_SLOT_FN);
        }
        for &(slot, word) in slots {
            let f = self.func(e, move |_, _| ret(word));
            e.mem.set_u32(vtable + slot, f);
        }
        vtable
    }

    fn object(&mut self, e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let vtable = self.vtable(e, slots);
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, vtable);
        object
    }

    fn point(&mut self, e: &mut Engine, at: u32) {
        for offset in [0, 4, 8] {
            let w = self.pick(&COORDS);
            e.mem.set_u32(at + offset, w);
        }
    }

    /// A `PathingLocation` at `at`: its position (+4), word +0x18, world space (+0x1c), the cell the
    /// `GetCell` double answers (+0x20) and flag 2 (+0x26).
    fn location(&mut self, e: &mut Engine, at: u32, cells: [u32; 2]) {
        self.point(e, at + 4);
        let w = self.pick(&[0, 7]);
        e.mem.set_u32(at + 0x18, w);
        let w = self.pick(&[1, 1, 2]);
        e.mem.set_u32(at + 0x1c, w);
        let w = self.pick(&[0, cells[0], cells[1]]);
        e.mem.set_u32(at + 0x20, w);
        let w = self.pick(&[0, 0, 2]);
        e.mem.set_u8(at + 0x26, w as u8);
    }

    /// A `PathingRequest` of a type with a copy constructor: its slots, origin and destination,
    /// goal Z delta, target radius, goal angle, the face-target, allow-incomplete bytes and holder.
    fn request(&mut self, e: &mut Engine, cells: [u32; 2]) -> u32 {
        let kind = self.pick(&[0, 3, 4, 5, 6, 7, 8]);
        let request = self.object(
            e,
            0x110,
            &[(0x0c, 0), (0x10, kind), (0x18, 0), (0x1c, 0), (0x20, 0)],
        );
        self.location(e, request + 0x0c, cells);
        self.location(e, request + 0x34, cells);
        let w = self.pick(&[0, 0x4120_0000, 0x447a_0000]);
        e.mem.set_u32(request + 0x70, w);
        let w = self.pick(&[0, 0x4248_0000, 0x461c_4000]);
        e.mem.set_u32(request + 0x74, w);
        let w = self.pick(&[0x3f80_0000, 0x7f80_0001]);
        e.mem.set_u32(request + 0x8c, w);
        let w = self.pick(&[0, 1]);
        e.mem.set_u8(request + 0x99, w as u8);
        let w = self.pick(&[0, 1]);
        e.mem.set_u8(request + 0x9b, w as u8);
        let w = self.pick(&[0, 0x0bad_00b0]);
        e.mem.set_u32(request + 0xb0, w);
        request
    }

    /// A path's node count, loaded indexes, second count and byte +0x40.
    fn path_fields(&mut self) -> [u32; 5] {
        [
            self.pick(&[0, 1, 2, 3]),
            self.pick(&[u32::MAX, 0, 1]),
            self.pick(&[u32::MAX, 0, 2]),
            self.pick(&[0, 2]),
            self.pick(&[0, 1]),
        ]
    }
}

fn set_path_fields(e: &mut Engine, path: u32, fields: [u32; 5]) {
    e.mem.set_u32(path + 0x10, fields[0]);
    e.mem.set_u32(path + 0x18, fields[1]);
    e.mem.set_u32(path + 0x1c, fields[2]);
    e.mem.set_u32(path + 0x28, fields[3]);
    e.mem.set_u8(path + 0x40, fields[4] as u8);
}

/// The objects of a seed's world.
#[derive(Clone, Copy)]
struct World {
    mover: u32,
    actor: u32,
    process: u32,
    player: u32,
    handler: u32,
    request: u32,
    given: u32,
    path: u32,
    cell: u32,
    position: u32,
    buffer: u32,
}

/// The world of `seed` (see the file's comment); `full` puts the request, the path, the handler
/// and the actor's process there.
fn world(e: &mut Engine, seed: u32, full: bool) -> World {
    for page in PAGES {
        e.map(page, 0x1000);
    }
    let mut b = Builder {
        rng: Rng(0x2545_f491_4f6c_dd1d ^ ((u64::from(seed) << 32) | u64::from(seed))),
        next_fn: FIRST_SLOT_FN,
    };
    e.register_double(ZERO_SLOT_FN, |_, _| ret(0));
    constants(e, &mut b);

    let mut cells = [0; 2];
    for cell in &mut cells {
        *cell = e.mem.alloc(0x30);
        let w = b.pick(&[0, 1]);
        e.mem.set_u8(*cell + 0x24, w as u8);
        let w = b.pick(&[6, 6, 2]);
        e.mem.set_u8(*cell + 0x26, w as u8);
    }
    let node = e.mem.alloc(0x30);
    let w = b.pick(&[0, 1, 3]);
    e.mem.set_u32(node, w);
    b.point(e, node + 8);
    let path = e.mem.alloc(0x50);
    let fields = b.path_fields();
    set_path_fields(e, path, fields);

    let handler_slots = [
        (0x00, 0),
        (0x04, b.pick(&RESULTS)),
        (0x08, b.pick(&[0, 1])),
        (0x0c, b.pick(&RESULTS)),
        (0x10, b.pick(&[0, 5])),
        (0x18, b.pick(&FLOATS)),
        (0x1c, b.pick(&[0, 0x3f00_0000, 0x3f80_0000])),
        (0x20, 0),
        (0x24, b.pick(&[0, 1])),
        (0x28, b.pick(&FLOATS)),
        (0x2c, 0),
        (0x30, b.pick(&[0, 1, 2])),
        (0x34, b.pick(&[0, 1])),
        (0x38, 0),
        (0x3c, b.pick(&[0, 1])),
        (0x40, b.pick(&[0, 1])),
        (0x44, b.pick(&[0, 1])),
        (0x48, b.pick(&[0, 0x201, 0x40f, 0x600])),
        (0x4c, b.pick(&[0, 1])),
        (0x58, 0),
        (0x5c, 0),
        (0x70, 0),
        (0x74, b.pick(&[0, 1])),
        (0x78, 0),
        (0x7c, 0),
        (0x80, 0),
    ];
    let handler = b.object(e, 0x100, &handler_slots);
    e.mem.set_u32(handler + 0x0c, path);
    let request = b.request(e, cells);
    let given = b.request(e, cells);

    let player_position = e.mem.alloc(0xc);
    b.point(e, player_position);
    let player = b.object(e, 0x700, &[(0x1f4, player_position)]);
    let w = b.pick(&[0, 0, 1]);
    e.mem.set_u32(player + 0x654, w);
    let w = b.pick(&cells);
    e.mem.set_u32(player + 0x40, w);
    let w = b.pick(&[1, 2]);
    e.mem.set_u32(player + 0x50, w);
    let w = b.pick(&FLOATS);
    e.mem.set_u32(player + 0x2c, w);
    let owner = b.vtable(e, &[(0x00, 0x4120_0000)]);
    e.mem.set_u32(player + 0xa8, owner);

    let follow = e.mem.alloc(0x30);
    e.mem.set_u8(follow + 0x20, 1);
    let level = b.pick(&[0, 0, 1, 4, 9]);
    let process_slots = [
        (0x610, b.pick(&[0, 1, 4])),
        (0x4bc, level),
        (0x40c, b.pick(&[0, 0, 1])),
        (0x6fc, b.pick(&[0, 0, 1])),
        (0x3e4, b.pick(&[u32::MAX, 0, 3, 12, 13])),
        (0x27c, follow),
        (0x128, b.pick(&[0, player])),
    ];
    let process = b.object(e, 0x100, &process_slots);
    let w = b.pick(&[0, 0, 1, 3]);
    e.mem.set_u32(process + 0x28, w);
    e.mem.set_u32(process + 0x0c, 0x0001_0bad);
    let w = b.pick(&[0, 1]);
    e.mem.set_u32(process + 0x18, w);

    let base = e.mem.alloc(0x40);
    let door_slots = [(0x28, b.pick(&[0, 1]))];
    let doors = b.vtable(e, &door_slots);
    e.mem.set_u32(base + 0x30, doors);
    let animation = e.mem.alloc(0x10);
    let position = e.mem.alloc(0xc);
    b.point(e, position);
    let actor_slots = [
        (0x1f4, position),
        (0x22c, b.pick(&[0, 0, 1])),
        (0x230, b.pick(&[0, 0, 1])),
        (
            0x1e4,
            if level == 1 {
                0
            } else {
                b.pick(&[0, animation])
            },
        ),
        (0x214, b.pick(&[0, 0, 1])),
        (0x2c4, 0),
        (0x21c, b.pick(&[0, 1])),
        (0x2a8, 0),
        (0x130, 0x0bad_0130),
        (0x428, b.pick(&[0, 0x0bad_0428])),
        (0x458, 0x42c8_0000),
    ];
    let actor = b.object(e, 0x200, &actor_slots);
    let owner_slots = [
        (0x00, 0x4120_0000),
        (0x04, b.pick(&[0x4120_0000, 0x43c8_0000])),
    ];
    let owner = b.vtable(e, &owner_slots);
    e.mem.set_u32(actor + 0xa8, owner);
    let w = b.pick(&[0, 7]);
    e.mem.set_u32(actor + 0x11c, w);
    let w = b.pick(&[0, 0x10]);
    e.mem.set_u32(actor + 8, w);
    e.mem.set_u32(actor + 0x0c, 0x0002_0bad);
    e.mem.set_u32(actor + 0x20, base);
    let w = b.pick(&[0, cells[0], cells[1]]);
    e.mem.set_u32(actor + 0x40, w);
    let w = b.pick(&[0, 1, 2]);
    e.mem.set_u32(actor + 0x50, w);
    let w = if full {
        process
    } else {
        b.pick(&[0, process, process, process])
    };
    e.mem.set_u32(actor + 0x68, w);

    let kind = b.pick(&[0, 1, 2]);
    let received = b.pick(&[0, 1, 1]);
    let receive = b.func(e, move |e, a| {
        e.mem.set_u32(a[1], kind);
        e.mem.set_u32(a[1] + 4, path);
        ret(received)
    });
    let queue_vtable = e.mem.alloc(0x20);
    e.mem.set_u32(queue_vtable + 0x10, receive);
    let queue = e.mem.alloc(0x1c);
    e.mem.set_u32(queue, queue_vtable);
    let location_vtable = b.vtable(e, &[(0x00, 0), (0x04, 0)]);

    let mover = e.mem.alloc(0x88);
    e.mem.set_u32(mover, MOVER_VTABLE);
    b.point(e, mover + 0x04);
    b.point(e, mover + 0x10);
    let has_request = full || b.pick(&[0, 1, 1]) == 1;
    let has_path = has_request && (full || b.pick(&[0, 1, 1]) == 1);
    let has_handler = has_path || b.pick(&[0, 1]) == 1;
    e.mem
        .set_u32(mover + 0x1c, if has_request { request } else { 0 });
    e.mem.set_u32(mover + 0x20, if has_path { path } else { 0 });
    e.mem
        .set_u32(mover + 0x24, if has_handler { handler } else { 0 });
    e.mem.set_u32(mover + 0x28, actor);
    let w = b.pick(&[0, 0x0003_0bad]);
    e.mem.set_u32(mover + 0x2c, w);
    e.mem.set_u32(mover + 0x30, queue);
    let w = b.pick(&[0x101, 0x302, 0x400]);
    e.mem.set_u32(mover + 0x34, w);
    let w = b.pick(&[0, 0x201, 0x600]);
    e.mem.set_u32(mover + 0x38, w);
    let w = b.pick(&[0, 0x400]);
    e.mem.set_u32(mover + 0x3c, w);
    let w = b.pick(&[0, 1, 2]);
    e.mem.set_u16(mover + 0x40, w as u16);
    let w = b.pick(&[0, 1, 2, 0xffff]);
    e.mem.set_u16(mover + 0x42, w as u16);
    e.mem.set_u32(mover + 0x44, location_vtable);
    let w = b.pick(&[0, 2]);
    e.mem.set_u8(mover + 0x44 + 0x26, w as u8);
    let w = b.pick(&[0, 1, 3, 4, 6, 7, 8]);
    e.mem.set_u32(mover + 0x6c, w);
    for at in 0x70..=0x78 {
        let w = if at == 0x74 && !has_request {
            0
        } else {
            b.pick(&[0, 0, 1])
        };
        e.mem.set_u8(mover + at, w as u8);
    }
    for at in [0x7c, 0x80] {
        let w = b.pick(&[0, 900, 99_000, 200_000]);
        e.mem.set_u32(mover + at, w);
    }
    let w = b.pick(&[0, 1, 2, 3]);
    e.mem.set_u32(mover + 0x84, w);

    e.mem.set_u32(PLAYER, player);
    e.mem.set_u32(TES, 0x0bad_7e50);
    let flags = e.mem.alloc(0x250);
    let w = b.pick(&[0, 2]);
    e.mem.set_u32(flags + 0x244, w);
    e.mem.set_u32(GLOBAL_FLAGS, flags);
    let w = b.pick(&[1000, 100_000]);
    e.mem.set_u32(TIMER + 0x14, w);
    let w = b.pick(&FLOATS);
    e.mem.set_u32(TIMER + 0x0c, w);
    let w = b.pick(&[0, 0, 2]);
    e.mem.set_u32(GATE_WORD, w);
    e.mem.set_u8(TASKS_ENABLED, 1);
    e.mem.set_u8(TASKS_SECOND_FLAG, 1);
    let object = e.mem.alloc(0x10);
    e.mem.set_u32(CURRENT_OBJECT, object);
    e.mem.set_u32(CURSOR, 0);
    for at in (0..STREAM_LEN).step_by(4) {
        let w = b.rng.next();
        e.mem.set_u32(STREAM + at, w);
    }
    let buffer_slots = [(0x00, b.pick(&[0, 7, 0x0e, 0x0f]))];
    let buffer = b.object(e, 0x10, &buffer_slots);

    let w = World {
        mover,
        actor,
        process,
        player,
        handler,
        request,
        given,
        path,
        cell: cells[0],
        position,
        buffer,
    };
    doubles(e, &mut b, w, cells, node);
    w
}

/// The exe's constants the bodies read, the mover vtable's slot 4 and the unset point.
fn constants(e: &mut Engine, b: &mut Builder) {
    e.mem.set_u64(0x0101_e2c0, 50.0f64.to_bits());
    e.mem.set_u64(0x0101_2060, 0);
    e.mem.set_u64(0x0101_1588, 0.5f64.to_bits());
    e.mem.set_u64(0x0101_7a40, 100.0f64.to_bits());
    e.mem.set_u64(0x0101_6978, 0.001f64.to_bits());
    e.mem.set_u64(0x0102_90b8, 0.6f64.to_bits());
    e.mem.set_f32(0x0109_222c, 2.0);
    e.mem.set_f32(0x0109_2230, 5.0);
    let w = b.pick(&[0x4120_0000, 0x3f00_0000]);
    e.mem.set_u32(0x0109_2234, w);
    e.mem.set_f32(0x0101_7b78, 64.0);
    e.mem.set_f32(0x0101_e704, 128.0);
    e.mem.set_f32(0x0103_2adc, 256.0);
    e.mem.set_u32(MOVER_VTABLE + 0x10, 0x009d_e080);
    for at in [0, 4, 8] {
        e.mem.set_u32(UNSET_POINT + at, 0x7f7f_ffff);
    }
    e.mem.set_u32(SSE2_AVAILABLE, 1);
}

/// The callees answering their word, picked once a world.
const ANSWERS: &[(u32, &[u32])] = &[
    (0x006e_b9d0, &[0, 1, 1]),
    (0x006d_d540, &[0, 1, 1]),
    (0x0045_af00, &[0x0bad_af00]),
    (0x0093_34b0, &[0, 0, 1]),
    (0x0049_5be0, &[0, 1]),
    (0x004f_b070, &[0, 0x0bad_b070]),
    (0x009d_9f20, &[0x0bad_9f20]),
    (0x006d_0900, &[0, 1]),
    (0x006d_53b0, &VERDICTS),
    (0x006d_5420, &VERDICTS),
    (0x006d_d6a0, &[0, 1, 1]),
    (0x006e_22f0, &[0, 1]),
    (0x005f_0b50, &[0, 1]),
    (0x005f_0c40, &[0, 1]),
    (0x0047_d0b0, &[0x0bad_d0b0]),
    (0x0087_a730, &[0, 1]),
    (0x0040_fc90, &[5]),
    (0x0044_edb0, &[7]),
    (0x0043_d4d0, &[GATE_WORD]),
    (0x0045_cbc0, &FLOATS),
    (0x0057_b0a0, &[0xc47a_0000, 0, 0x42c8_0000]),
    (0x004b_13c0, &FLOATS),
    (0x006e_25d0, &[0x4248_0000]),
    (0x006e_78d0, &[0x4300_0000, 0x4396_0000]),
    (0x006b_7850, &[1]),
    (0x006d_6f80, &[0]),
    (0x005f_0bf0, &[0, 1]),
    (0x0043_7bf0, &[0]),
    (0x0043_7bd0, &[0]),
    (0x008e_ea60, &[0, 1]),
];

/// The callees with nothing to do.
const NOTHING: &[u32] = &[
    0x0040_1030,
    0x006d_dbe0,
    0x006d_d6f0,
    0x009e_71b0,
    0x0087_b650,
    0x0087_b190,
    0x0057_3800,
    0x0057_5830,
    0x0086_5e50,
    0x005b_5e40,
    0x0080_0190,
    0x009d_9ec0,
    0x006c_93a0,
    0x006d_1bc0,
    0x006d_3ac0,
    0x006d_61e0,
    0x006d_cce0,
    0x006d_cee0,
    0x006d_cd70,
    0x006e_2620,
    0x006e_29f0,
    0x006e_2b20,
    0x006e_7720,
    0x006e_8b10,
    0x006e_8d50,
    0x006e_bf90,
    0x0045_cec0,
    0x0040_1970,
    0x0040_f6e0,
    0x0086_5db0,
    0x0067_77b0,
    0x0082_6b90,
];

/// Every callee's double (see the file's comment).
fn doubles(e: &mut Engine, b: &mut Builder, w: World, cells: [u32; 2], node: u32) {
    let handler_vtable = e.mem.u32(w.handler);
    let request_vtable = e.mem.u32(w.request);
    let queue_vtable = e.mem.u32(e.mem.u32(w.mover + 0x30));
    let location_vtable = e.mem.u32(w.mover + 0x44);

    for &(at, from) in ANSWERS {
        let word = b.pick(from);
        e.register_double(at, move |_, _| ret(word));
    }
    for &at in NOTHING {
        e.register_double(at, this);
    }

    for at in [0x0040_1000, 0x00aa_13e0] {
        e.register_double(at, |e, a| ret(e.mem.alloc(a[0])));
    }
    e.register_double(0x0067_0b90, |e, _| ret(e.mem.alloc(0x80)));
    for at in [0x0090_57d0, 0x0066_b0d0, 0x0063_3c90, 0x006e_bf60] {
        e.register_double(at, store);
    }
    for at in [0x0055_9a40, 0x006e_bf30] {
        e.register_double(at, copy_word);
    }
    for at in [
        0x006e_5400,
        0x006e_5640,
        0x006e_5db0,
        0x006e_4d20,
        0x006e_26a0,
        0x006e_5940,
        0x006e_6010,
    ] {
        e.register_double(at, copy_request);
    }
    e.register_double(0x008d_f900, move |e, a| {
        e.mem.set_u32(a[0], queue_vtable);
        ret(a[0])
    });
    e.register_double(0x009d_ff40, move |e, a| {
        e.mem.set_u32(a[0], handler_vtable);
        e.mem.set_u32(a[0] + 0x0c, 0);
        ret(a[0])
    });
    for at in [0x009e_0190, 0x009e_a770] {
        e.register_double(at, move |e, a| {
            e.mem.set_u32(a[0], handler_vtable);
            let path = e.mem.u32(a[3]);
            e.mem.set_u32(a[0] + 0x0c, path);
            ret(a[0])
        });
    }
    e.register_double(0x0058_7410, |_, a| ret(a[0] | (a[1] << 16)));
    e.register_double(0x0057_5d70, |e, a| ret(e.mem.u32(a[0] + 0x50)));
    let cell_at = b.pick(&cells);
    e.register_double(0x0058_7550, move |_, _| ret(cell_at));
    e.register_double(0x0049_4390, |e, a| {
        set_xyz(e, a[1], [1.0, 2.0, 0.0]);
        ret(a[0])
    });
    let mut elements = [0; 3];
    for element in &mut elements {
        *element = match b.pick(&[0, 1, 2]) {
            0 => 0,
            n => {
                let at = e.mem.alloc(0x48);
                e.mem.set_u32(at + 0x44, n - 1);
                at
            }
        };
    }
    e.register_double(0x0049_1040, move |_, a| {
        ret(match a[1] {
            0 => elements[0],
            1 => elements[1],
            _ => elements[2],
        })
    });
    e.register_double(0x004e_4450, |_, a| Ret {
        st0: f64::from(f32::from_bits(a[0])).round(),
        ..Ret::default()
    });
    e.register_double(0x0086_4980, |e, a| {
        for i in 0..a[2] {
            let cursor = e.mem.u32(CURSOR);
            let byte = e.mem.u8(STREAM + cursor % STREAM_LEN);
            e.mem.set_u8(a[1] + i, byte);
            e.mem.set_u32(CURSOR, cursor + 1);
        }
        ret(a[0])
    });
    let form_id = b.pick(&[0, 0x0004_0bad]);
    e.register_double(0x0086_48e0, move |e, a| {
        e.mem.set_u32(a[1], form_id);
        ret(a[0])
    });
    e.register_double(0x006e_9bd0, |e, a| {
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, 0);
        ret(a[0])
    });

    // The pathing family's (by address).
    e.register_double(0x0043_9ef0, |e, a| {
        let (p, q) = (xyz(e, a[0]), xyz(e, a[2]));
        set_xyz(e, a[1], [p[0] - q[0], p[1] - q[1], p[2] - q[2]]);
        ret(a[1])
    });
    e.register_double(0x0059_5c80, |e, a| {
        let p = xyz(e, a[0]);
        ret_f(p[0] * p[0] + p[1] * p[1])
    });
    e.register_double(0x0045_7990, |e, a| {
        let p = xyz(e, a[0]);
        ret_f((p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt())
    });
    e.register_double(0x0058_9850, |e, a| {
        let p = xyz(e, a[0]);
        ret_f((p[0] * p[0] + p[1] * p[1]).sqrt())
    });
    e.register_double(0x0040_8840, |_, a| ret_f(f32::from_bits(a[0]).abs()));
    for at in [0x006b_05a0, 0x006e_78b0, 0x006e_8f40] {
        e.register_double(at, move |_, _| ret(node));
    }
    e.register_double(0x006d_cbb0, move |e, a| {
        e.mem.set_u32(a[0], location_vtable);
        ret(a[0])
    });
    e.register_double(0x006d_d4f0, |e, a| ret(e.mem.u32(a[0] + 0x20)));
    e.register_double(0x006e_2420, move |e, a| {
        for at in (0..0xb0).step_by(4) {
            e.mem.set_u32(a[0] + at, 0);
        }
        e.mem.set_u32(a[0], request_vtable);
        ret(a[0])
    });
    e.register_double(0x006e_2f80, move |e, _| {
        let made = e.mem.alloc(0xb0);
        e.mem.set_u32(made, request_vtable);
        ret(made)
    });
    let fresh = b.path_fields();
    e.register_double(0x006e_7650, move |e, a| {
        set_path_fields(e, a[0], fresh);
        ret(a[0])
    });
    e.register_double(0x006e_8790, |e, a| {
        set_xyz(e, a[1], [3.0, 4.0, 5.0]);
        ret(a[1])
    });
}

/// The callees the translations call and the typed bodies do in place (see the `//!` header of
/// `engine_typed::ai::actor_mover`).
const IN_PLACE: &[u32] = &[
    0x0055_9450,
    0x008d_8520,
    0x0045_cd60,
    0x0084_e3a0,
    0x0068_15c0,
    0x0048_d150,
    0x006a_9540,
    0x006a_9560,
    0x0050_5c00,
    0x0050_7e10,
    0x0051_b860,
    0x009b_0bd0,
    0x0044_1110,
    0x0096_11e0,
    0x005a_4320,
    0x008b_6800,
    0x0076_b610,
    0x006b_05d0,
    0x006e_2330,
    0x0071_7e50,
    0x008d_6f30,
    0x0043_0830,
    0x005c_3420,
    0x0098_4230,
    0x0084_d030,
    0x0082_5c00,
    0x0042_ce10,
    0x0042_5fd0,
    0x0045_0ff0,
    0x0050_d4a0,
    0x006d_2c00,
    0x0048_3710,
    0x0041_81e0,
    0x006e_2b50,
    0x006e_2b70,
    0x006e_2b90,
    0x008d_f1c0,
    0x008e_7c20,
    0x006d_3b00,
    0x006d_3ae0,
    0x006c_a830,
    0x006a_9520,
];

/// The other families' typed callees, by address in these tests.
const BY_ADDRESS: &[u32] = &[
    // Pathing.
    0x0043_9ef0,
    0x0059_5c80,
    0x0045_7990,
    0x0040_8840,
    0x0058_9850,
    0x006b_05a0,
    0x006b_7850,
    0x006c_93a0,
    0x006d_0900,
    0x006d_1bc0,
    0x006d_3ac0,
    0x006d_53b0,
    0x006d_5420,
    0x006d_61e0,
    0x006d_cbb0,
    0x006d_cce0,
    0x006d_cee0,
    0x006d_d4f0,
    0x006d_d6a0,
    0x006e_22f0,
    0x006e_2420,
    0x006e_25d0,
    0x006e_2620,
    0x006e_26a0,
    0x006e_29f0,
    0x006e_2b20,
    0x006e_2f80,
    0x006e_5940,
    0x006e_6010,
    0x006e_7650,
    0x006e_7720,
    0x006e_78b0,
    0x006e_78d0,
    0x006e_8790,
    0x006e_8b10,
    0x006e_8d50,
    0x006e_8f40,
    0x006e_bf30,
    0x006e_bf60,
    0x006e_bf90,
    0x006d_6f80,
    0x004a_7290,
    // Scene, animation, dispatch, forms, the C runtime, save, the thread test's.
    0x0066_b0d0,
    0x0055_9a40,
    0x0063_3c90,
    0x0045_cec0,
    0x0040_1970,
    0x0040_f6e0,
    0x0040_fc90,
    0x005f_0b50,
    0x005f_0c40,
    0x0047_d0b0,
    0x00ec_62c0,
    0x0086_5db0,
    0x0043_d4d0,
    0x0044_edb0,
    // What the `Actor` members ask: their queries, forms, extra data, draw and game update.
    0x0049_3bb0,
    0x0093_44a0,
    0x0041_ca90,
    0x008d_6f30,
    0x005f_0bf0,
    0x0067_0b90,
    0x0067_77b0,
    0x0041_81e0,
    0x0047_c850,
    0x004e_af60,
];

/// The common part of every Diff here, and the worlds it runs over: the seed first, then the other
/// inputs.
trait Mover {
    /// `words` gives the call's words from the seed's world (`full`: see [`world`]).
    fn on_world(self, inputs: &[Input], full: bool, words: Words) -> Diff;
    /// The seeds' mover alone.
    fn on_mover(self, seeds: &'static [u32], full: bool) -> Diff;
    /// The seeds' mover and each of `words`.
    fn on_mover_and(self, seeds: &'static [u32], full: bool, words: &'static [u32]) -> Diff;
    /// The seeds' mover and a 0x30-byte block to write to.
    fn on_mover_and_out(self, seeds: &'static [u32]) -> Diff;
    /// A body with no float on its path: one control word is enough.
    fn integer_only(self) -> Diff;
}

type Words = fn(&mut Engine, &World, &Case) -> Vec<u32>;

impl Mover for Diff {
    fn on_world(self, inputs: &[Input], full: bool, words: Words) -> Diff {
        self.family(&AI)
            .family(&leaf::LEAVES)
            .goes_by_address(BY_ADDRESS)
            .ignore_calls(IN_PLACE)
            .max_calls(4000)
            .inputs(inputs)
            .setup(move |e, case| {
                let w = world(e, case.word(0), full);
                words(e, &w, case)
            })
    }
    fn on_mover(self, seeds: &'static [u32], full: bool) -> Diff {
        self.on_world(&[Input::Of(seeds)], full, |_, w, _| vec![w.mover])
    }
    fn on_mover_and(self, seeds: &'static [u32], full: bool, words: &'static [u32]) -> Diff {
        self.on_world(&[Input::Of(seeds), Input::Of(words)], full, |_, w, case| {
            vec![w.mover, case.word(1)]
        })
    }
    fn on_mover_and_out(self, seeds: &'static [u32]) -> Diff {
        self.on_world(&[Input::Of(seeds)], false, |e, w, _| {
            vec![w.mover, e.mem.alloc(0x30)]
        })
    }
    fn integer_only(self) -> Diff {
        self.control_words(&[MAIN_THREAD])
    }
}

const FLAG: &[u32] = &[0, 1];
/// A float word, and a signalling NaN.
const FLOAT_WORDS: &[u32] = &[0x3f80_0000, 0x7f80_0001];

#[test]
fn actor_mover_construction_and_clearing() {
    Diff::new(entry!(0x009d_ad00, actor_mover::new(Ptr, Ptr) -> Ptr))
        .on_world(&[Input::Of(FEW)], false, |e, w, _| {
            vec![e.mem.alloc(0x88), w.actor]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_aec0, actor_mover::delete(Ptr, u32) -> Ptr))
        .on_mover_and(FEW, false, FLAG)
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_aef0, actor_mover::destroy(Ptr)))
        .on_mover(FEW, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_af80, actor_mover::clear_current_data(Ptr)))
        .on_mover(FEW, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_d0a0, actor_mover::stop_moving(Ptr)))
        .on_mover(FEW, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_d0c0, actor_mover::force_stop_moving(Ptr)))
        .on_mover(FEW, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_d150, actor_mover::do_stop_moving(Ptr)))
        .on_mover(FEW, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009d_b950,
        actor_mover::clear_data_for_new_pathing_request(Ptr, bool)
    ))
    .on_mover_and(FEW, false, FLAG)
    .run()
    .assert_same();
    Diff::new(entry!(0x009d_d1c0, actor_mover::finish_moving(Ptr, bool)))
        .on_mover_and(FEW, false, FLAG)
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_fb80, actor_mover::revert(Ptr, u32)))
        .on_mover_and(FEW, false, FLAG)
        .run()
        .assert_same();
}

/// The move modes: none, the two plain ones, the two the exe stores apart, all bits.
const MODES: &[u32] = &[0, 1, 0x300, 0x302, u32::MAX];

#[test]
fn actor_mover_move_modes_and_look_at() {
    Diff::new(entry!(0x009d_d130, actor_mover::preferred_high_mode(Ptr) -> u32))
        .on_mover(FEW, false)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_db50, actor_mover::is_rotating(Ptr) -> bool))
        .on_mover(FEW, false)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009d_e080,
        actor_mover::clear_forced_move_mode(Ptr)
    ))
    .on_mover(FEW, false)
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(0x009d_e230, actor_mover::clear_look_at_target(Ptr)))
        .on_mover(FEW, false)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009d_df60,
        actor_mover::set_move_mode_preference(Ptr, u32)
    ))
    .on_mover_and(FEW, false, MODES)
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009d_e040,
        actor_mover::clear_move_mode_preference(Ptr, u32)
    ))
    .on_mover_and(FEW, false, MODES)
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(0x009d_e060, actor_mover::force_move_mode(Ptr, u32)))
        .on_mover_and(FEW, false, MODES)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_dbb0, actor_mover::move_delta(Ptr, Ptr) -> bool))
        .on_mover_and_out(FEW)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_e270, actor_mover::look_at_target(Ptr, Ptr) -> bool))
        .on_mover_and_out(FEW)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009d_e160,
        actor_mover::set_look_at_target(Ptr, f32, f32, f32)
    ))
    .on_world(
        &[Input::Of(FEW), Input::Of(FLOAT_WORDS)],
        false,
        |_, w, case| vec![w.mover, case.word(1), 0x4000_0000, 0xc040_0000],
    )
    .run()
    .assert_same();
}

#[test]
fn actor_mover_path_and_handler_queries() {
    Diff::new(entry!(0x009d_c530, actor_mover::path_is_usable(u32) -> bool))
        .on_world(&[Input::Of(FEW)], false, |_, w, _| vec![w.path])
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_db30, actor_mover::last_node(u32) -> u32))
        .on_world(&[Input::Of(FEW)], false, |_, w, _| vec![w.path])
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_fd50, actor_mover::last_element(u32) -> u32))
        .on_world(&[Input::Of(FEW)], false, |_, w, _| vec![w.path + 8])
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_b930, actor_mover::set_retry_count(u32, u32)))
        .on_world(
            &[Input::Of(&SEEDS[..4]), Input::Of(&[0, 1, 0x105])],
            false,
            |_, w, case| vec![w.request, case.word(1)],
        )
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009d_eff0,
        actor_mover::set_ignore_smoothing(Ptr, u32)
    ))
    .on_world(
        &[Input::Of(&SEEDS[..4]), Input::Of(&[0, 1, 0x105])],
        false,
        |_, w, case| vec![w.request, case.word(1)],
    )
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(0x009d_cab0, actor_mover::current_node(Ptr) -> u32))
        .on_mover(FEW, false)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_cae0, actor_mover::is_actor_in_loaded_area(Ptr) -> bool))
        .on_mover(FEW, false)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_cb30, actor_mover::handler_slot_3c(Ptr) -> bool))
        .on_mover(FEW, false)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_cb90, actor_mover::handler_slot_40(Ptr) -> bool))
        .on_mover(FEW, false)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_ccf0, actor_mover::handler_slot_44(Ptr) -> bool))
        .on_mover(FEW, false)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_cbf0, actor_mover::current_percent(Ptr) -> f32))
        .on_mover(FEW, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_cc20, actor_mover::distance_traveled(Ptr) -> f32))
        .on_mover(FEW, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_cc50, actor_mover::distance_remaining(Ptr) -> f32))
        .on_mover(FEW, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_e3e0, actor_mover::is_path_valid(Ptr) -> bool))
        .on_mover(FEW, false)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_e420, actor_mover::path_byte_40(Ptr) -> bool))
        .on_mover(FEW, false)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_e460, actor_mover::failed_path_destination(Ptr) -> u32))
        .on_mover(FEW, false)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_e0a0, actor_mover::next_node_location(Ptr, Ptr) -> Ptr))
        .on_mover_and_out(FEW)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_e2b0, actor_mover::path_end_position(Ptr, Ptr) -> bool))
        .on_mover_and_out(FEW)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_e330, actor_mover::path_end_location(Ptr, Ptr) -> bool))
        .on_mover_and_out(FEW)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_cc80, actor_mover::approximate_location(Ptr, Ptr, f32) -> Ptr))
        .on_world(
            &[Input::Of(FEW), Input::Of(FLOAT_WORDS)],
            false,
            |e, w, case| vec![w.mover, e.mem.alloc(0xc), case.word(1)],
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_e110, actor_mover::node_location(Ptr, u32, u32) -> bool))
        .on_world(&[Input::Of(FEW)], false, |_, w, _| vec![w.mover, 1, 2])
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009d_c950,
        actor_mover::handle_deleted_reference(Ptr, Ptr)
    ))
    .on_mover_and(FEW, false, &[0x0bad_0de1])
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009d_e3a0,
        actor_mover::set_detection_door(Ptr, Ptr)
    ))
    .on_world(
        &[Input::Of(&SEEDS[..4]), Input::Of(FLAG)],
        false,
        |_, w, case| vec![w.mover, if case.word(1) == 1 { w.process } else { 0 }],
    )
    .integer_only()
    .run()
    .assert_same();
}

/// The radii the goals ask: none (the default), 50, negative.
const RADII: &[u32] = &[0, 0x4248_0000, 0xbf80_0000];

#[test]
fn actor_mover_pathing_requests() {
    Diff::new(entry!(0x009d_b090, actor_mover::start_pathing(Ptr, Ptr) -> bool))
        .on_world(&[Input::Of(ALL)], false, |_, w, _| vec![w.mover, w.given])
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_ba30, actor_mover::request_path(Ptr, Ptr) -> bool))
        .on_world(&[Input::Of(FEW)], false, |_, w, _| vec![w.mover, w.given])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009d_ba50,
        actor_mover::set_goal(Ptr, Ptr, Ptr, Ptr, f32, Ptr) -> bool
    ))
    .on_world(&[Input::Of(FEW), Input::Of(RADII)], false, |_, w, case| {
        vec![w.mover, w.position, w.cell, 1, case.word(1), 0x0bad_a001]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009d_bb60,
        actor_mover::set_goal_with_float(Ptr, Ptr, Ptr, Ptr, f32, f32, Ptr) -> bool
    ))
    .on_world(
        &[Input::Of(FEW), Input::Of(&[0x3fc0_0000, 0x7f80_0001])],
        false,
        |_, w, case| {
            vec![
                w.mover,
                w.position,
                w.cell,
                1,
                case.word(1),
                0x4248_0000,
                0x0bad_a001,
            ]
        },
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009d_bb10,
        actor_mover::set_goal_at_reference(Ptr, Ptr, f32, Ptr) -> bool
    ))
    .on_world(&[Input::Of(FEW), Input::Of(RADII)], false, |_, w, case| {
        vec![w.mover, w.player, case.word(1), 0x0bad_a001]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009d_bc30,
        actor_mover::set_goal_at_reference_with_float(Ptr, Ptr, f32, Ptr) -> bool
    ))
    .on_world(&[Input::Of(FEW), Input::Of(RADII)], false, |_, w, case| {
        vec![w.mover, w.player, case.word(1), 0x0bad_a001]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009d_bc90,
        actor_mover::fill_request(Ptr, Ptr, Ptr, Ptr, Ptr, f32, Ptr)
    ))
    .on_world(&[Input::Of(FEW), Input::Of(RADII)], false, |_, w, case| {
        vec![
            w.actor,
            w.request,
            w.position,
            w.cell,
            1,
            case.word(1),
            0x0bad_a001,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn actor_mover_update_and_path_results() {
    Diff::new(entry!(0x009d_c120, actor_mover::update(Ptr, f32)))
        .on_mover_and(ALL, false, &DELTA_TIMES)
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_bdc0, actor_mover::take_path(Ptr, f32)))
        .on_mover_and(ALL, true, &DELTA_TIMES)
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_c590, actor_mover::update_handler(Ptr, f32)))
        .on_mover_and(FEW, true, &DELTA_TIMES)
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_c5e0, actor_mover::handle_result(Ptr, u32)))
        .on_mover_and(FEW, true, &RESULTS)
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_c980, actor_mover::advance_node(Ptr) -> u32))
        .on_mover(ALL, true)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009d_c7f0,
        actor_mover::react_to_process_level(Ptr)
    ))
    .on_mover(ALL, true)
    .run()
    .assert_same();
    Diff::new(entry!(0x009d_dc00, actor_mover::compute_move_delta(Ptr)))
        .on_mover(ALL, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_c780, actor_mover::sync_level_changed(Ptr)))
        .on_mover(FEW, false)
        .run()
        .assert_same();
}

#[test]
fn actor_mover_rotation_and_rebuilt_handler() {
    Diff::new(entry!(
        0x009d_ce20,
        actor_mover::request_rotate_to_point(Ptr, f32, f32, f32, u8) -> bool
    ))
    .on_world(&[Input::Of(FEW), Input::Of(FLAG)], false, |_, w, case| {
        vec![w.mover, 0x4120_0000, 0xc248_0000, 0x3f80_0000, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x009d_ce80, actor_mover::request_rotate(Ptr, f32, u8) -> bool))
        .on_world(
            &[Input::Of(ALL), Input::Of(FLOAT_WORDS), Input::Of(FLAG)],
            false,
            |_, w, case| vec![w.mover, case.word(1), case.word(2)],
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_d2d0, actor_mover::rebuild_handler(Ptr)))
        .on_mover(ALL, false)
        .run()
        .assert_same();
}

#[test]
fn actor_mover_pathing_failures() {
    Diff::new(entry!(
        0x009d_e490,
        actor_mover::set_pathing_failed(Ptr, bool)
    ))
    .on_mover_and(ALL, false, FLAG)
    .run()
    .assert_same();
    Diff::new(entry!(0x009d_e8b0, actor_mover::unstick(Ptr)))
        .on_mover(ALL, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_f010, actor_mover::move_actor_to_location(Ptr, Ptr) -> bool))
        .on_world(&[Input::Of(FEW)], false, |_, w, _| {
            vec![w.mover, w.position]
        })
        .run()
        .assert_same();
}

#[test]
fn actor_mover_save_and_load() {
    Diff::new(entry!(0x009d_f100, actor_mover::save_game(Ptr, Ptr)))
        .on_world(&[Input::Of(ALL)], false, |_, w, _| vec![w.mover, w.buffer])
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_f3d0, actor_mover::load_game(Ptr, Ptr)))
        .on_world(&[Input::Of(ALL)], false, |_, w, _| vec![w.mover, w.buffer])
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_f8c0, actor_mover::init_load_game(Ptr, Ptr)))
        .on_world(&[Input::Of(FEW)], false, |_, w, _| vec![w.mover, w.buffer])
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_fa00, actor_mover::finish_load_game(Ptr, u32)))
        .on_mover_and(FEW, false, &[0])
        .integer_only()
        .run()
        .assert_same();
}
