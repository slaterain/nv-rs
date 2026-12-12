//! `actor.cpp` part 2's sight (`engine_typed::ai::actor_p2_sight`) against its translations:
//! `RestoreActorValue`, the procedure name, the weapon reach, `Has360LineOfSight`,
//! `IsPointInViewCone`, `LineOfSight` and the sight of a point.
//!
//! The world: an actor, its target, their processes and base forms and the objects they answer,
//! each with a vtable of stand-in slots answering the word kept beside the vtable (as a word and
//! as a float); the cell's world and its counted object; the exe's constants and globals. Each
//! callee by address that no family the test names holds is a stand-in answering a word kept for
//! it (the picks and their blocked bytes one per ray, by the ray counter), or doing what the exe's
//! does where the caller reads it back (a position, a form, a copy, a lane). `LineOfSight` and the
//! sight of a point stand in the eye level of a sibling file, so they name no family and every
//! typed call goes by address; the AI family's members they reach (the view cone, the height, the
//! character controller's word) run as their translations on both sides.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::ai::{actor_p2_sight, AI};
use engine_typed::ai_queries::AI_QUERIES;
use engine_typed::dispatch::DISPATCH;
use engine_typed::game_update::GAME_UPDATE;
use engine_typed::pathing::PATHING;

/// The stand-in slots' addresses (`VT_FN + slot`) and how far past its vtable an object keeps
/// their answers.
const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The stand-ins' answers, one word a tag.
const ANSWERS: u32 = 0x0300_0000;

/// The globals.
const PLAYER: u32 = 0x011d_ea3c;
const TES: u32 = 0x011d_ea10;
const RAY_COUNTER: u32 = 0x011d_ea34;
const OVERRIDE: u32 = 0x011d_f678;
const BOX_MARGIN: u32 = 0x011d_f6bc;
const SCALE_NUMERATOR: u32 = 0x011a_32dc;
const VIEW_CONE_SETTING: u32 = 0x011c_d668;
const WEAPON_REACH_SETTING: u32 = 0x011c_f1e0;
const TYPE_NAMES: u32 = 0x0119_bcb0;
/// The exe's doubles (0.0, 0.5, 2.0, 0.75, 25.0, degrees to radians) and the rays' shares.
const ZERO_DOUBLE: u32 = 0x0101_2060;
const HALF_DOUBLE: u32 = 0x0101_1588;
const CLOSE_DISTANCE: u32 = 0x0101_1590;
const EYE_SHARE: u32 = 0x0101_de30;
const NEAR_SQUARED: u32 = 0x0104_f2f0;
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
const RAY_SHARES: [u32; 3] = [0x0101_6264, 0x0101_6248, 0x0101_622c];

/// The pages of the globals and constants.
const PAGES: [u32; 12] = [
    0x0101_1000,
    0x0101_2000,
    0x0101_6000,
    0x0101_d000,
    0x0102_3000,
    0x0104_f000,
    0x0119_b000,
    0x011a_3000,
    0x011c_d000,
    0x011c_f000,
    0x011d_e000,
    0x011d_f000,
];

/// The stand-ins' tags.
const NOTHING: u32 = 0;
const HAS_FLAGS: u32 = 1;
const REACH: u32 = 2;
const COMBAT_BYTE: u32 = 3;
const CELL: u32 = 5;
const WALKING: u32 = 6;
const EYE: u32 = 7;
const LOADED: u32 = 8;
const WORLD: u32 = 10;
const COUNTED: u32 = 11;
const ENTRIES: u32 = 12;
const LENGTH: u32 = 13;
const REFERENCE: u32 = 14;
const GROUP: u32 = 15;
const SQUARED: u32 = 16;
const Z_ANGLE: u32 = 17;
const DIFFERENCE: u32 = 18;
/// The distance (`005723b0`) and the scale (`00567400`): an `ST0` each, which the exe compares or
/// keeps as a double (two words).
const DISTANCE: u32 = 0x40;
const SCALE: u32 = 0x42;
/// The picks' hits and blocked bytes: the point's at +0, the rays' at +1 to +3.
const HITS: u32 = 0x20;
const BLOCKED: u32 = 0x28;

/// Floats, as their bits.
const QUIET_NAN: u32 = 0x7fc0_0000;
const SIGNALLING_NAN: u32 = 0x7f80_0001;
const MINUS_TWO: u32 = 0xc000_0000;
const MINUS_ONE: u32 = 0xbf80_0000;
const MINUS_THREE_QUARTERS: u32 = 0xbf40_0000;
const QUARTER: u32 = 0x3e80_0000;
const HALF: u32 = 0x3f00_0000;
const ONE: u32 = 0x3f80_0000;
const TWO: u32 = 0x4000_0000;
const TWELVE_AND_A_HALF: u32 = 0x4148_0000;
const TWENTY_FOUR: u32 = 0x41c0_0000;
const TWENTY_FIVE: u32 = 0x41c8_0000;
const HUNDRED: u32 = 0x42c8_0000;

fn word_and_float(word: u32) -> Ret {
    Ret {
        eax: word,
        st0: f64::from(f32::from_bits(word)),
        ..Ret::default()
    }
}

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn set_answer(e: &mut Engine, tag: u32, word: u32) {
    e.mem.set_u32(ANSWERS + 4 * tag, word);
}

/// A callee's stand-in: the word kept for `TAG`.
fn answer<const TAG: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    word_and_float(e.mem.u32(ANSWERS + 4 * TAG))
}

/// A callee's stand-in answering the double kept for `TAG` in `ST0`.
fn double<const TAG: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    Ret {
        st0: f64::from_bits(e.mem.u64(ANSWERS + 4 * TAG)),
        ..Ret::default()
    }
}

/// A pick's stand-in: the word kept for `TAG` and the ray the counter is at.
fn per_ray<const TAG: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    let ray = e.mem.u32(RAY_COUNTER) & 3;
    word_and_float(e.mem.u32(ANSWERS + 4 * (TAG + ray)))
}

/// A slot's stand-in: the object's word for it.
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = e.mem.u32(a[0]);
    word_and_float(e.mem.u32(vt + VT_SLOTS + SLOT))
}

/// An object of 0x200 bytes with a vtable of its own, every slot a stand-in answering 0.
fn object(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(2 * VT_SLOTS);
    for at in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + at, VT_FN + at);
    }
    let o = e.mem.alloc(0x200);
    e.mem.set_u32(o, vt);
    o
}

/// `object`'s slot answers `word`.
fn answer_slot(e: &mut Engine, object: u32, slot: u32, word: u32) {
    let vt = e.mem.u32(object);
    e.mem.set_u32(vt + VT_SLOTS + slot, word);
}

/// Three floats at `at`.
fn vector(e: &mut Engine, at: u32, xyz: [f32; 3]) {
    for (i, value) in (0u32..).zip(xyz) {
        e.mem.set_f32(at + 4 * i, value);
    }
}

/// The pages, the exe's constants and the slots' stand-ins.
fn base(e: &mut Engine) {
    e.map(ANSWERS, 0x1000);
    for page in PAGES {
        e.map(page, 0x1000);
    }
    e.mem.set_u64(ZERO_DOUBLE, 0);
    e.mem.set_u64(HALF_DOUBLE, 0.5f64.to_bits());
    e.mem.set_u64(CLOSE_DISTANCE, 2.0f64.to_bits());
    e.mem.set_u64(EYE_SHARE, 0.75f64.to_bits());
    e.mem.set_u64(NEAR_SQUARED, 25.0f64.to_bits());
    e.mem
        .set_u64(DEGREES_TO_RADIANS, (std::f64::consts::PI / 180.0).to_bits());
    for (at, share) in RAY_SHARES.into_iter().zip([0.75f32, 0.5, 0.25]) {
        e.mem.set_f32(at, share);
    }
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x14 0x3ac 0x22c 0x504 0x1d0 0x100 0xfc 0x1dc 0x1d8 0x360 0x2bc 0x428 0x4b4 0x180 0x2cc
        0x6d4 0x6d8 0x28c 0x94 0x60 0x68);
}

/// The C runtime's thread data for `fabs`'s error of a NaN: `__getptd_noexit` (`00ed1165`) finds
/// none in the FLS slot (`TlsGetValue` hands back a getter answering 0), `GetLastError` and
/// `SetLastError` keep no error, and `__calloc_crt` (`00ed0d24`) has no memory for a new block.
fn thread_without_data(e: &mut Engine) {
    const FLS_GETTER: u32 = 0x0e7f_0000;
    if !e.mem.is_mapped(0x011c_1000) {
        e.map(0x011c_1000, 0x1000);
    }
    e.register(0x00fd_f094, |_, _| Ret::default());
    e.register(0x00fd_f1dc, |_, _| Ret::default());
    e.register(0x00fd_f044, |_, _| Ret {
        eax: FLS_GETTER,
        ..Ret::default()
    });
    e.register_double(FLS_GETTER, |_, _| Ret::default());
    e.register(0x00ed_0d24, |_, _| Ret::default());
}

/// An actor with a process (when `process`) whose word +0x28 is set (its height is not cached).
fn actor(e: &mut Engine, process: bool) -> u32 {
    let a = object(e);
    if process {
        let p = object(e);
        e.mem.set_u32(p + 0x28, 1);
        e.mem.set_u32(a + 0x68, p);
    }
    a
}

#[test]
fn actor_p2_sight_restore_and_lookups() {
    // `RestoreActorValue`: amounts above, below and at 0 and a NaN against the owner's current
    // values below and above 0 and a NaN, with the value's flag and without.
    Diff::new(entry!(
        0x0088_b740,
        actor_p2_sight::restore_actor_value(Ptr<_>, u32, f32)
    ))
    .family(&AI)
    .inputs(&[
        Input::Of(&[TWO, MINUS_TWO, 0, QUIET_NAN]),
        Input::Of(&[MINUS_ONE, ONE, QUIET_NAN]),
        Input::Flag,
    ])
    .setup(|e, case| {
        base(e);
        e.register(0x0040_6d70, answer::<HAS_FLAGS>);
        set_answer(e, HAS_FLAGS, case.word(2));
        let a = actor(e, true);
        let owner = object(e);
        answer_slot(e, owner, 0x14, case.word(1));
        let owner_vt = e.mem.u32(owner);
        e.mem.set_u32(a + 0xa4, owner_vt);
        vec![a, 0x10, case.word(0)]
    })
    .run()
    .assert_same();

    // The procedure name: no process, no package, and packages of two types.
    Diff::new(entry!(
        0x0088_b7f0,
        actor_p2_sight::procedure_name(Ptr<_>) -> u32
    ))
    .family(&AI)
    .family(&AI_QUERIES)
    .inputs(&[Input::Of(&[0, 1, 2, 0x1d])])
    .setup(|e, case| {
        base(e);
        for kind in 0..0x30 {
            e.mem.set_u32(TYPE_NAMES + 4 * kind, 0x0500_0000 + kind);
        }
        let a = actor(e, case.word(0) != 0);
        if case.word(0) > 1 {
            let package = e.mem.alloc(0x40);
            e.mem.set_u32(package + 0x20, case.word(0));
            let process = e.mem.u32(a + 0x68);
            answer_slot(e, process, 0x22c, package);
        }
        vec![a]
    })
    .run()
    .assert_same();

    // The weapon reach: a setting, a signalling NaN pushed quieted and a quiet NaN.
    Diff::new(entry!(
        0x0088_b850,
        actor_p2_sight::weapon_reach(Ptr<_>) -> f32
    ))
    .family(&AI)
    .family(&GAME_UPDATE)
    .inputs(&[Input::Of(&[TWELVE_AND_A_HALF, SIGNALLING_NAN, QUIET_NAN])])
    .setup(|e, case| {
        base(e);
        e.register(0x0064_63e0, answer::<REACH>);
        set_answer(e, REACH, 0x4040_0000);
        e.mem.set_u32(WEAPON_REACH_SETTING + 4, case.word(0));
        vec![0]
    })
    .run()
    .assert_same();

    // `Has360LineOfSight`: no process, no entry, an entry's byte.
    Diff::new(entry!(
        0x0088_c600,
        actor_p2_sight::has_360_line_of_sight(Ptr<_>, u32) -> u8
    ))
    .family(&AI)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        base(e);
        let a = actor(e, case.word(0) != 0);
        if case.word(0) == 2 {
            let entry = e.mem.alloc(0x20);
            e.mem.set_u8(entry + 0x1c, 0x5a);
            let process = e.mem.u32(a + 0x68);
            answer_slot(e, process, 0x504, entry);
        }
        vec![a, 7]
    })
    .run()
    .assert_same();
}

#[test]
fn actor_p2_sight_view_cone() {
    // Cones of 1 and 0.5 and a NaN against angle differences inside, outside, on the edge and a
    // NaN; the position and the direction are the real ones.
    Diff::new(entry!(
        0x0088_c570,
        actor_p2_sight::is_point_in_view_cone(Ptr<_>, Ptr<_>, f32) -> bool
    ))
    .family(&AI)
    .family(&DISPATCH)
    .family(&PATHING)
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Of(&[ONE, HALF, QUIET_NAN]),
        Input::Of(&[QUARTER, MINUS_THREE_QUARTERS, HALF, QUIET_NAN]),
    ])
    .setup(|e, case| {
        base(e);
        thread_without_data(e);
        e.register(0x004b_13c0, answer::<Z_ANGLE>);
        e.register(0x004b_15e0, answer::<DIFFERENCE>);
        set_answer(e, Z_ANGLE, HALF);
        set_answer(e, DIFFERENCE, case.word(1));
        let a = actor(e, false);
        vector(e, a + 0x30, [1.0, 2.0, 3.0]);
        answer_slot(e, a, 0x2bc, QUARTER);
        let point = e.mem.alloc(16);
        vector(e, point, [4.0, 6.0, 3.0]);
        vec![a, point, case.word(0)]
    })
    .run()
    .assert_same();
}

/// One world of `LineOfSight` or the sight of a point.
#[derive(Clone, Copy)]
struct Look {
    /// A target at all, its 3D (slot 0x1d0), its slot 0x22c and whether it is an actor (0x100).
    target: bool,
    three_d: u32,
    held: u32,
    target_is_actor: u32,
    /// The actor's slot 0x360, whether it has a process and the process's own test (0x2cc).
    sees_all: u32,
    process: bool,
    process_sees: u32,
    /// The words: cast a ray, the eye level, ignore the view cone, a result code at all.
    cast_ray: u32,
    eye_level: u32,
    ignore_cone: u32,
    result_code: bool,
    /// The distance (`005723b0`, a double's bits) and the angle difference the view cone gets
    /// (`004b15e0`).
    distance: u64,
    difference: u32,
    /// The override byte, the parent cell and whether it is loaded.
    override_flag: u8,
    cell: u32,
    loaded: u32,
    /// The origin from the process's object (the base form's slot 0x180), the target's process's
    /// objects as aims, three rays (1: the actor is the player; 2: the target is the actor's
    /// +0x128).
    origin_object: bool,
    aims: bool,
    three_rays: u32,
    /// The counted object's count (slot 0x60), the entries' block, the distance scale (0x4b4).
    count: u32,
    entries: u32,
    scaled: u32,
    /// Each ray's hit and blocked byte, whether the hit is the target, the point's squared
    /// distance.
    hits: [u32; 3],
    blocked: [u32; 3],
    hit_is_target: bool,
    squared: u32,
    /// The z of the target's upper and lower bounds.
    bounds_z: [f32; 2],
}

/// One ray, nothing hit.
const SEEN: Look = Look {
    target: true,
    three_d: 0x5555,
    held: 0,
    target_is_actor: 0,
    sees_all: 0,
    process: true,
    process_sees: 0,
    cast_ray: 1,
    eye_level: 1,
    ignore_cone: 1,
    result_code: true,
    distance: 0x4059_0000_0000_0000,
    difference: QUARTER,
    override_flag: 0,
    cell: 0xc000,
    loaded: 1,
    origin_object: false,
    aims: false,
    three_rays: 0,
    count: 0,
    entries: 0,
    scaled: 0,
    hits: [0; 3],
    blocked: [0; 3],
    hit_is_target: false,
    squared: 0,
    bounds_z: [20.0, 5.0],
};

/// `LineOfSight`'s worlds: each early answer (one at the close distance, and a distance just past
/// it whose float would be at it), the cone failing and passing to the override, no cell or not
/// loaded, one clear ray, three rays (the player; aims, the height, entries, the distance scale,
/// the third clear), three rays (the +0x128 target; the origin's object, a block counted without
/// entries, none clear), no result code, and a NaN distance. The scale is a double with bits
/// below a float, and the target 15 high, so the height's product is one float off when the scale
/// is rounded first; that product's three low bits are clear, so the shares' products need no
/// rounding at either precision. Two more rays go to targets whose bounds' z subtract inexactly:
/// from 10 to 0.2 the height is one float off when the difference is not rounded at the thread's
/// precision, from 20 to 0.1 when the share's product is not.
const LOOKS: [Look; 18] = [
    Look {
        target: false,
        ..SEEN
    },
    Look { three_d: 0, ..SEEN },
    Look {
        held: 1,
        cast_ray: 0,
        ..SEEN
    },
    Look {
        distance: 0x4000_0000_0000_0000,
        ..SEEN
    },
    Look {
        distance: 0x4000_0000_0020_0000,
        ..SEEN
    },
    Look {
        cast_ray: 0,
        process: false,
        ..SEEN
    },
    Look {
        cast_ray: 0,
        process_sees: 1,
        target_is_actor: 1,
        ..SEEN
    },
    Look {
        ignore_cone: 0,
        difference: ONE,
        ..SEEN
    },
    Look {
        ignore_cone: 0,
        override_flag: 1,
        ..SEEN
    },
    Look { cell: 0, ..SEEN },
    Look { loaded: 0, ..SEEN },
    SEEN,
    Look {
        three_rays: 1,
        eye_level: 0,
        target_is_actor: 1,
        aims: true,
        count: 2,
        entries: 0x0600_0000,
        scaled: 1,
        hits: [0x7777; 3],
        blocked: [1, 1, 0],
        hit_is_target: true,
        ..SEEN
    },
    Look {
        three_rays: 2,
        target_is_actor: 1,
        origin_object: true,
        count: 3,
        hits: [0x7777; 3],
        ..SEEN
    },
    Look {
        result_code: false,
        hits: [0x7777; 3],
        hit_is_target: true,
        ..SEEN
    },
    Look {
        cast_ray: 0,
        distance: 0x7ff8_0000_0000_0000,
        ..SEEN
    },
    Look {
        bounds_z: [10.0, 0.2],
        ..SEEN
    },
    Look {
        bounds_z: [20.0, 0.1],
        ..SEEN
    },
];

/// The sight of a point's worlds: the cone failing, no cell, not loaded, nothing hit, a hit
/// closer than 5 (with the height), at 5 (with the origin's object) and at a NaN, the cone passing.
const POINTS: [Look; 8] = [
    Look {
        ignore_cone: 0,
        difference: ONE,
        ..SEEN
    },
    Look { cell: 0, ..SEEN },
    Look { loaded: 0, ..SEEN },
    SEEN,
    Look {
        hits: [0x7777; 3],
        squared: TWENTY_FOUR,
        eye_level: 0,
        ..SEEN
    },
    Look {
        hits: [0x7777; 3],
        squared: TWENTY_FIVE,
        origin_object: true,
        ..SEEN
    },
    Look {
        hits: [0x7777; 3],
        squared: QUIET_NAN,
        ..SEEN
    },
    Look {
        ignore_cone: 0,
        ..SEEN
    },
];

/// The `typed_call!`s the sight reaches, by address: no family is named.
const SIGHT_BY_ADDRESS: &[u32] = &[
    0x0040_3e20,
    0x0041_81e0,
    0x0043_6aa0,
    0x0043_9ef0,
    0x0045_11e0,
    0x0045_43c0,
    0x0045_7990,
    0x0045_bb80,
    0x0045_cd60,
    0x0049_3bb0,
    0x0049_97b0,
    0x004a_7290,
    0x0056_0d30,
    0x0056_f930,
    0x0062_7920,
    0x0062_85e0,
    0x0062_8640,
    0x0068_15c0,
    0x006d_3b00,
    0x006e_7620,
    0x0088_53a0,
    0x0088_c570,
    0x008b_e940,
    0x008c_71b0,
    0x008d_6f30,
    0x008d_8520,
    0x0093_1ed0,
];

/// The stand-ins of the sight's callees by address (the AI family's members run, but the eye
/// level `008be940`).
fn sight_stand_ins(e: &mut Engine) {
    macro_rules! answers {
        ($($a:literal => $t:expr),* $(,)?) => { $( e.register($a, answer::<{ $t }>); )* };
    }
    answers!(
        0x0049_3bb0 => COMBAT_BYTE, 0x008d_6f30 => CELL,
        0x0049_97b0 => WALKING, 0x008b_e940 => EYE, 0x0045_11e0 => LOADED,
        0x0045_43c0 => WORLD, 0x0062_86d0 => COUNTED, 0x006e_7620 => ENTRIES,
        0x0045_7990 => LENGTH, 0x0056_f930 => REFERENCE, 0x004a_3a20 => GROUP,
        0x004a_7290 => SQUARED, 0x004b_13c0 => Z_ANGLE, 0x004b_15e0 => DIFFERENCE,
        0x004a_3c20 => NOTHING, 0x0062_a190 => NOTHING, 0x0059_ceb0 => NOTHING,
        0x004a_3da0 => NOTHING, 0x004a_3eb0 => NOTHING, 0x004a_3f70 => NOTHING,
        0x0050_0a20 => NOTHING, 0x004a_39f0 => NOTHING, 0x0059_ce80 => NOTHING,
        0x0062_8950 => NOTHING, 0x0062_85e0 => NOTHING, 0x0062_8640 => NOTHING,
        0x005d_bf20 => NOTHING, 0x0062_7920 => NOTHING, 0x0062_19c0 => NOTHING,
        0x005e_0b60 => NOTHING, 0x0059_cee0 => NOTHING, 0x005d_be60 => NOTHING,
        0x006d_3b00 => NOTHING,
    );
    e.register(0x0057_23b0, double::<DISTANCE>);
    e.register(0x0056_7400, double::<SCALE>);
    e.register(0x0045_8420, per_ray::<HITS>);
    e.register(0x0063_2ce0, per_ray::<BLOCKED>);
    // What the callers read back: the setting's value, the reference's and an object's position,
    // the base form, the process word +0x28 and +0x68, the vector's constructor, the word store,
    // the vector copy, a lane, the difference's point and the magnitude.
    e.register(0x0040_3e20, |_, a| ret(a[0] + 4));
    e.register(0x0043_6aa0, |_, a| ret(a[0] + 0x30));
    e.register(0x0045_bb80, |_, a| ret(a[0] + 0x8c));
    e.register(0x0041_81e0, |e, a| ret(e.mem.u32(a[0] + 0x20)));
    e.register(0x0045_cd60, |e, a| ret(e.mem.u32(a[0] + 0x28)));
    e.register(0x008d_8520, |e, a| ret(e.mem.u32(a[0] + 0x68)));
    e.register(0x0068_15c0, |_, a| ret(a[0]));
    e.register(0x008c_71b0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(0x0055_3fc0, |e, a| {
        for at in [0, 4, 8] {
            let word = e.mem.u32(a[1] + at);
            e.mem.set_u32(a[0] + at, word);
        }
        ret(a[0])
    });
    e.register(0x0056_0d30, |_, a| ret(a[0] + 4 * a[1]));
    e.register(0x0043_9ef0, |_, a| ret(a[1]));
    e.register(0x0040_8840, |_, a| word_and_float(a[0] & 0x7fff_ffff));
}

/// The world of `look`: the actor (at (10, 20, 30), bounds' z from 10 to 100 for its height), its
/// target (at (40, 50, 60), the look's bounds' z, scale 2) and the answers. Returns the actor,
/// the target (or 0) and the result code's word (or 0).
fn sight_world(e: &mut Engine, look: &Look) -> (u32, u32, u32) {
    base(e);
    sight_stand_ins(e);
    let a = actor(e, look.process);
    let target = object(e);
    let other = object(e);
    vector(e, a + 0x30, [10.0, 20.0, 30.0]);
    vector(e, target + 0x30, [40.0, 50.0, 60.0]);
    let upper = e.mem.alloc(16);
    let lower = e.mem.alloc(16);
    vector(e, upper, [6.0, 10.0, 100.0]);
    vector(e, lower, [2.0, 4.0, 10.0]);
    answer_slot(e, a, 0x1dc, upper);
    answer_slot(e, a, 0x1d8, lower);
    let upper = e.mem.alloc(16);
    let lower = e.mem.alloc(16);
    vector(e, upper, [6.0, 10.0, look.bounds_z[0]]);
    vector(e, lower, [2.0, 4.0, look.bounds_z[1]]);
    answer_slot(e, target, 0x1dc, upper);
    answer_slot(e, target, 0x1d8, lower);
    answer_slot(e, a, 0x360, look.sees_all);
    answer_slot(e, a, 0x2bc, QUARTER);
    answer_slot(e, a, 0x4b4, look.scaled);
    answer_slot(e, target, 0x1d0, look.three_d);
    answer_slot(e, target, 0x22c, look.held);
    answer_slot(e, target, 0x100, look.target_is_actor);
    answer_slot(e, target, 0xfc, 1);
    // The base forms, and the objects whose positions (+0x8c) the origin and the first ray take.
    let actor_base = object(e);
    answer_slot(e, actor_base, 0x180, u32::from(look.origin_object));
    e.mem.set_u32(a + 0x20, actor_base);
    let target_base = object(e);
    answer_slot(e, target_base, 0x180, u32::from(look.aims));
    e.mem.set_u32(target + 0x20, target_base);
    let process = e.mem.u32(a + 0x68);
    if process != 0 {
        answer_slot(e, process, 0x2cc, look.process_sees);
        let origin = e.mem.alloc(0x100);
        vector(e, origin + 0x8c, [5.0, 6.0, 7.0]);
        answer_slot(e, process, 0x6d4, origin);
    }
    let target_process = object(e);
    let aim = e.mem.alloc(0x100);
    vector(e, aim + 0x8c, [41.0, 51.0, 70.0]);
    answer_slot(e, target_process, 0x6d4, aim);
    e.mem.set_u32(target + 0x68, target_process);
    // Three rays for the player as the actor, or the target as the actor's +0x128.
    e.mem
        .set_u32(PLAYER, if look.three_rays == 1 { a } else { other });
    e.mem.set_u32(
        a + 0x128,
        if look.three_rays == 2 { target } else { 0x1234 },
    );
    // The cell's world and its counted object.
    let world = object(e);
    let counted = object(e);
    answer_slot(e, counted, 0x60, look.count);
    set_answer(e, WORLD, world);
    set_answer(e, COUNTED, counted);
    set_answer(e, ENTRIES, look.entries);
    e.mem.set_u64(ANSWERS + 4 * DISTANCE, look.distance);
    set_answer(e, CELL, look.cell);
    set_answer(e, EYE, 0x4280_0000);
    set_answer(e, LOADED, look.loaded);
    e.mem.set_u64(ANSWERS + 4 * SCALE, 0x4000_0000_90bf_2795);
    set_answer(e, LENGTH, 0x4100_0000);
    set_answer(
        e,
        REFERENCE,
        if look.hit_is_target { target } else { other },
    );
    set_answer(e, GROUP, 0x0007_0000);
    set_answer(e, SQUARED, look.squared);
    set_answer(e, Z_ANGLE, HALF);
    set_answer(e, DIFFERENCE, look.difference);
    set_answer(e, HITS, look.hits[0]);
    for ray in 0..3 {
        set_answer(e, HITS + 1 + ray, look.hits[ray as usize]);
        set_answer(e, BLOCKED + 1 + ray, look.blocked[ray as usize]);
    }
    e.mem.set_u8(OVERRIDE, look.override_flag);
    e.mem.set_u32(RAY_COUNTER, 0);
    e.mem.set_u32(TES, 0x7000);
    e.mem.set_u32(BOX_MARGIN, 0x3fc0_0000);
    e.mem.set_u32(SCALE_NUMERATOR, HUNDRED);
    e.mem.set_u32(VIEW_CONE_SETTING + 4, 0x42b4_0000);
    let result = if look.result_code {
        let at = e.mem.alloc(4);
        e.mem.set_u32(at, 0x55);
        at
    } else {
        0
    };
    (a, if look.target { target } else { 0 }, result)
}

#[test]
fn actor_p2_sight_line_of_sight_and_point() {
    Diff::new(entry!(
        0x0088_b880,
        actor_p2_sight::line_of_sight(Ptr<_>, bool, Ptr<_>, u8, Ptr<_>, u8) -> bool
    ))
    .goes_by_address(SIGHT_BY_ADDRESS)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17,
    ])])
    .max_cases(LOOKS.len())
    .setup(|e, case| {
        let look = LOOKS[case.word(0) as usize];
        let (a, target, result) = sight_world(e, &look);
        vec![
            a,
            look.cast_ray,
            target,
            look.eye_level,
            result,
            look.ignore_cone,
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0088_c240,
        actor_p2_sight::point_in_sight(Ptr<_>, Ptr<_>, u8, bool) -> bool
    ))
    .goes_by_address(SIGHT_BY_ADDRESS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_cases(POINTS.len())
    .setup(|e, case| {
        let look = POINTS[case.word(0) as usize];
        let (a, _, _) = sight_world(e, &look);
        let point = e.mem.alloc(16);
        vector(e, point, [40.0, 50.0, 60.0]);
        vec![a, point, look.eye_level, look.ignore_cone]
    })
    .run()
    .assert_same();
}
