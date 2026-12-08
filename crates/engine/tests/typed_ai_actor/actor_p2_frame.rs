//! `engine_typed::ai::actor_p2_frame` against its translations: the process level change, the
//! reset-AI byte, `Actor::ResetLoadedAnimations`, the ragdoll and face step with its controller's
//! and face data's getters and setters, the pick count override, the process forwarders,
//! `Actor::UpdateActor3DPosition` and the process after the light read.
//!
//! One world: an actor (its own vtable of stand-in slots, each answering the word the case puts
//! for it, as a word and as a float in `ST0`), its process (the same), its base form, the player
//! and the globals. Each case is one word whose bits pick the branch; every callee that is not a
//! member is a stand-in answering the word the case puts for its tag.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input, MAIN_THREAD};
use engine_typed::ai::{actor_p2_frame, AI};

const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The stand-ins' answers, one word a tag.
const ANSWERS: u32 = 0x0300_0000;
const PLAYER: u32 = 0x011d_ea3c;

fn ret_of(word: u32) -> Ret {
    Ret {
        eax: word,
        st0: f64::from(f32::from_bits(word)),
        ..Ret::default()
    }
}

/// A callee's stand-in: the word the case put for `TAG`.
fn answers<const TAG: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    ret_of(e.mem.u32(ANSWERS + 4 * TAG))
}

/// A slot's stand-in: the word the case put for the slot in the object's vtable.
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = e.mem.u32(a[0]);
    ret_of(e.mem.u32(vt + VT_SLOTS + SLOT))
}

fn set(e: &mut Engine, tag: u32, word: u32) {
    e.mem.set_u32(ANSWERS + 4 * tag, word);
}

/// An object of `size` bytes with its own vtable of stand-in slots answering 0.
fn object(e: &mut Engine, size: u32) -> u32 {
    let vt = e.mem.alloc(2 * VT_SLOTS);
    for at in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + at, VT_FN + at);
    }
    let o = e.mem.alloc(size);
    e.mem.set_u32(o, vt);
    o
}

fn answer(e: &mut Engine, object: u32, slot: u32, word: u32) {
    let vt = e.mem.u32(object);
    e.mem.set_u32(vt + VT_SLOTS + slot, word);
}

macro_rules! stand_ins {
    ($e:expr; $($a:literal => $t:literal),* $(,)?) => { $( $e.register($a, answers::<$t>); )* };
}

struct World {
    actor: u32,
    process: u32,
    player: u32,
    base: u32,
}

/// The actor (its process, base form and parent cell), the player and the globals' pages.
fn world(e: &mut Engine) -> World {
    e.map(ANSWERS, 0x1000);
    for page in [
        0x0118_a000,
        0x011c_3000,
        0x011d_d000,
        0x011d_e000,
        0x011d_f000,
        0x011e_0000,
        0x0126_7000,
    ] {
        e.map(page, 0x1000);
    }
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0xc 0x10 0x128 0x130 0x144 0x148 0x1d0 0x22c 0x240 0x244 0x248 0x24c 0x27c 0x28c
        0x2bc 0x2e8 0x2f0 0x2f4 0x2f8 0x424 0x44c 0x610);
    let actor = object(e, 0x200);
    let process = object(e, 0x40);
    e.mem.set_u32(actor + 0x68, process);
    let base = object(e, 0x100);
    e.mem.set_u32(base + 0xc, 0x0001_2345);
    e.mem.set_u32(actor + 0x20, base);
    let cell = e.mem.alloc(0x10);
    e.mem.set_u32(actor + 0x40, cell);
    let player = object(e, 0x700);
    e.mem.set_u32(PLAYER, player);
    World {
        actor,
        process,
        player,
        base,
    }
}

trait Frame {
    /// The AI family and the leaves on, the other families' typed callees by address.
    fn ai(self, by_address: &[u32]) -> Diff;
}

impl Frame for Diff {
    fn ai(self, by_address: &[u32]) -> Diff {
        self.family(&AI)
            .family(&leaf::LEAVES)
            .goes_by_address(by_address)
    }
}

/// The process level change's cases: the current level (bits 16-19), the desired level (bits
/// 12-15), the level state (bits 0-1: 0, 5, 6 or 7), a package (bit 2) of another type (bit 3),
/// targeting the player (bit 4), the mover's test (bit 5), the reference persisting (bit 6), being
/// deleted (bit 7), no parent cell (bit 8) and no process (bit 20).
const PROCESS_LEVEL_CASES: [u32; 15] = [
    0x1_1000, 0x0_1001, 0x0_1002, 0x0_1003, 0x0_2014, 0x0_3074, 0x1_208c, 0x1_3100, 0x1_0000,
    0x1_0014, 0x0_4000, 0x0_4004, 0x2_0000, 0x0_2054, 0x10_0000,
];

#[test]
fn actor_p2_frame_process_level() {
    // `GetDesiredProcessLevel`, `StopMoving`, the mover's test and the unload's magic are the
    // AI members of other files: stood in, so the AI family is not named and its typed
    // callees go by address.
    Diff::new(entry!(
        0x0088_60d0,
        actor_p2_frame::change_process_level(Ptr<_>) -> bool
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[
        0x0096_11e0,
        0x008d_0370,
        0x008d_6f30,
        0x0082_4970,
        0x008b_3ab0,
        0x008c_26e0,
        0x008c_2b60,
        0x009d_ccf0,
    ])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&PROCESS_LEVEL_CASES)])
    .setup(|e, case| {
        let s = case.word(0);
        let w = world(e);
        stand_ins!(e;
            0x0093_34b0 => 1, 0x0057_4400 => 2, 0x009d_ccf0 => 3, 0x008b_3ab0 => 4,
            0x0056_53d0 => 5, 0x008c_51f0 => 6, 0x008c_2b60 => 7, 0x0082_4970 => 8,
            0x008c_26e0 => 9, 0x0084_9730 => 10,
        );
        if s & 0x10_0000 != 0 {
            e.mem.set_u32(w.actor + 0x68, 0);
        }
        e.mem.set_u32(w.process + 0x28, (s >> 16) & 0xf);
        set(e, 1, (s >> 12) & 0xf);
        answer(e, w.process, 0x610, [0, 5, 6, 7][(s & 3) as usize]);
        if s & 4 != 0 {
            let package = e.mem.alloc(0x20);
            e.mem
                .set_u32(package + 0x18, if s & 8 != 0 { 3 } else { 8 });
            answer(e, w.process, 0x27c, package);
        }
        let target = if s & 0x10 != 0 { w.player } else { w.base };
        answer(e, w.process, 0x128, target);
        set(e, 3, (s >> 5) & 1);
        set(e, 5, (s >> 6) & 1);
        set(e, 6, (s >> 7) & 1);
        if s & 0x100 != 0 {
            e.mem.set_u32(w.actor + 0x40, 0);
        }
        let mover = e.mem.alloc(0x10);
        e.mem.set_u32(w.actor + 0x190, mover);
        let manager = e.mem.alloc(0x10);
        e.mem.set_u32(0x011d_e45c, manager);
        let save_load = e.mem.alloc(0x10);
        e.mem.set_u32(0x011d_df38, save_load);
        vec![w.actor]
    })
    .run()
    .assert_same();
}

/// `ResetLoadedAnimations`' cases: the player (bit 0), no 3D (bit 1), the queued reset (bit 2), no
/// process (bit 3), the process's level (bits 4-5: 0, 1, 2 or -1), an item (bit 6), the animation
/// group test (bit 7), no memory for the animation (bit 8), the init failing (bit 9), life state 2
/// (bit 10), KF files (bit 11) and a `\` in the model's path (bit 12).
const ANIMATION_CASES: [u32; 15] = [
    0x0001, 0x0002, 0x0004, 0x0008, 0x0000, 0x0040, 0x0050, 0x0060, 0x0070, 0x0080, 0x0090, 0x0300,
    0x0800, 0x1840, 0x1c00,
];

/// The thread test's typed callees in other families, and the animation's: by address.
const ANIMATION_BY_ADDRESS: &[u32] = &[
    0x0040_1000,
    0x0041_81e0,
    0x0043_d4d0,
    0x0040_fc90,
    0x0044_edb0,
];

#[test]
fn actor_p2_frame_loaded_animations() {
    Diff::new(entry!(
        0x0088_7d00,
        actor_p2_frame::reset_loaded_animations(Ptr<_>)
    ))
    .ai(ANIMATION_BY_ADDRESS)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&ANIMATION_CASES)])
    .setup(|e, case| {
        let s = case.word(0);
        let w = world(e);
        stand_ins!(e;
            0x0087_a730 => 20, 0x0087_b850 => 21, 0x0057_2e50 => 22, 0x0044_6390 => 23,
            0x0040_1000 => 24, 0x0048_f810 => 25, 0x0056_6970 => 26, 0x0048_ffd0 => 27,
            0x005b_5e40 => 28, 0x0047_fd90 => 29, 0x0057_15d0 => 30, 0x0049_0330 => 33,
        );
        // `GetCurrentThreadId`.
        e.register(0x00fd_f1d0, |_, _| ret_of(0x1234));
        // The string copy fills the whole buffer: the path, then zeros.
        e.register(0x0040_6d30, |e, a| {
            let mut ended = false;
            for i in 0..a[1] {
                let byte = if ended { 0 } else { e.mem.u8(a[2] + i) };
                ended |= byte == 0;
                e.mem.set_u8(a[0] + i, byte);
            }
            ret_of(0)
        });
        // The last `\`: two bytes in when the case says there is one.
        e.register(0x0040_ab30, |e, a| {
            ret_of(if e.mem.u32(ANSWERS + 4 * 32) != 0 {
                a[0] + 2
            } else {
                0
            })
        });
        if s & 1 != 0 {
            e.mem.set_u32(PLAYER, w.actor);
        }
        if s & 2 == 0 {
            let model = object(e, 0x20);
            answer(e, model, 0xc, 0x0000_4444);
            answer(e, w.actor, 0x1d0, model);
        }
        if s & 4 != 0 {
            e.mem.set_u32(0x011c_3ea8, 2);
            e.mem.set_u8(0x011d_fa19, 1);
            set(e, 20, 1);
            let queue = e.mem.alloc(0x20);
            e.mem.set_u32(0x011d_f1a8, queue);
            let owner = e.mem.alloc(0x20);
            e.mem.set_u32(0x011d_ea0c, owner);
        }
        if s & 8 != 0 {
            e.mem.set_u32(w.actor + 0x68, 0);
        }
        let level = [0, 1, 2, u32::MAX][((s >> 4) & 3) as usize];
        e.mem.set_u32(w.process + 0x28, level);
        if s & 0x40 != 0 {
            let item = e.mem.alloc(0x10);
            e.mem.set_u32(item + 8, 0x0000_0777);
            answer(e, w.process, 0x148, item);
            set(e, 23, 3);
            e.mem.set_u32(0x0118_a838 + 12, 0x0000_0055);
        }
        answer(e, w.process, 0x44c, (s >> 7) & 1);
        if s & 0x100 == 0 {
            let raw = e.mem.alloc(0x13c);
            set(e, 24, raw);
            set(e, 25, raw);
        }
        let animation = e.mem.alloc(0x20);
        set(e, 22, animation);
        set(e, 26, 0x0000_6666);
        set(e, 27, u32::from(s & 0x200 == 0));
        answer(e, w.base, 0x130, 0x0000_7777);
        if s & 0x400 != 0 {
            e.mem.set_u32(w.actor + 0x108, 2);
        }
        set(e, 29, (s >> 11) & 1);
        let path = e.mem.alloc(0x10);
        for (i, byte) in (0u32..).zip(b"ab\\c.nif\0") {
            e.mem.set_u8(path + i, *byte);
        }
        set(e, 30, path);
        set(e, 32, (s >> 12) & 1);
        vec![w.actor]
    })
    .run()
    .assert_same();
}

/// The floats the controller and the face data get: an ordinary one, a signalling NaN, -0.0.
const FLOATS: [u32; 3] = [0x3fc0_0000, 0x7f80_0001, 0x8000_0000];

#[test]
fn actor_p2_frame_ragdoll_and_face() {
    // The step's cases: face data (bit 0), the controller's byte +0xb3 (bit 1), its test (bit 2).
    Diff::new(entry!(
        0x0088_8970,
        actor_p2_frame::ragdoll_face_step(Ptr<_>, u32)
    ))
    .ai(&[])
    .inputs(&[Input::Of(&[0, 1, 3, 4, 7, 2]), Input::Of(&FLOATS)])
    .setup(|e, case| {
        let s = case.word(0);
        let w = world(e);
        stand_ins!(e; 0x00c7_d630 => 40, 0x0049_55a0 => 41);
        let controller = e.mem.alloc(0x240);
        e.mem.set_u32(w.actor + 0xac, controller);
        e.mem.set_u8(controller + 0xb3, ((s >> 1) & 1) as u8);
        e.mem.set_u32(controller + 0x19c, case.word(1));
        e.mem.set_u32(controller + 0x1a0, 0x4120_0000);
        e.mem.set_u32(controller + 0x23c, 0x4000_0000);
        if s & 1 != 0 {
            let face = e.mem.alloc(0x160);
            answer(e, w.process, 0x144, face);
        }
        set(e, 41, (s >> 2) & 1);
        vec![w.actor, 0x77]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_8a20,
        actor_p2_frame::set_face_floats(Ptr<_>, f32, f32)
    ))
    .ai(&[])
    .inputs(&[Input::Of(&FLOATS), Input::Of(&FLOATS)])
    .setup(|e, case| vec![e.mem.alloc(0x160), case.word(0), case.word(1)])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_8a50,
        actor_p2_frame::ragdoll_byte_b3(Ptr<_>) -> u8
    ))
    .ai(&[])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 0xff])])
    .setup(|e, case| {
        let controller = e.mem.alloc(0x240);
        e.mem.set_u8(controller + 0xb3, case.word(0) as u8);
        vec![controller]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_8a70,
        actor_p2_frame::ragdoll_floats(Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .ai(&[])
    .inputs(&[Input::Of(&FLOATS), Input::Of(&FLOATS)])
    .setup(|e, case| {
        let controller = e.mem.alloc(0x240);
        e.mem.set_u32(controller + 0x19c, case.word(0));
        e.mem.set_u32(controller + 0x1a0, case.word(1));
        let out = e.mem.alloc(8);
        vec![controller, out, out + 4]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_8aa0,
        actor_p2_frame::clear_ragdoll_float(Ptr<_>)
    ))
    .ai(&[])
    .inputs(&[Input::Of(&FLOATS)])
    .setup(|e, case| {
        let controller = e.mem.alloc(0x240);
        e.mem.set_u32(controller + 0x23c, case.word(0));
        vec![controller]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_8960,
        actor_p2_frame::pick_count_override() -> u8
    ))
    .ai(&[])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 7])])
    .setup(|e, case| {
        world(e);
        e.mem.set_u8(0x0126_77a3, case.word(0) as u8);
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn actor_p2_frame_process_forwarders() {
    Diff::new(entry!(
        0x0088_8ac0,
        actor_p2_frame::process_slot_2f0(Ptr<_>, f32)
    ))
    .ai(&[])
    .inputs(&[Input::Of(&FLOATS)])
    .setup(|e, case| vec![world(e).actor, case.word(0)])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_8af0,
        actor_p2_frame::detection_timer(Ptr<_>) -> f64
    ))
    .ai(&[])
    .inputs(&[Input::Of(&FLOATS)])
    .setup(|e, case| {
        let w = world(e);
        answer(e, w.process, 0x2f4, case.word(0));
        vec![w.actor]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_8b20,
        actor_p2_frame::process_slot_2f8(Ptr<_>)
    ))
    .ai(&[])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| vec![world(e).actor])
    .run()
    .assert_same();
    // With a process or none.
    Diff::new(entry!(
        0x0088_b4e0,
        actor_p2_frame::process_after_light(Ptr<_>) -> u32
    ))
    .ai(&[0x0041_8250])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[1, 0])])
    .setup(|e, case| {
        let w = world(e);
        stand_ins!(e; 0x005d_43c0 => 50, 0x0041_8250 => 51);
        set(e, 50, 0x0000_5050);
        set(e, 51, 0x0000_5151);
        if case.word(0) == 0 {
            e.mem.set_u32(w.actor + 0x68, 0);
        }
        vec![w.actor]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0088_6b10, actor_p2_frame::reset_ai(Ptr<_>) -> u8))
        .ai(&[])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let w = world(e);
            e.mem.set_u8(w.actor + 0x146, case.word(0) as u8);
            vec![w.actor]
        })
        .run()
        .assert_same();
}

/// `UpdateActor3DPosition`'s cases: the player (bit 0), no 3D (bit 1), a character controller
/// (bit 2) with a pitch (bit 3) and a NaN roll (bit 4), the position's set skipped (bit 5), the
/// player sleeping (bit 6), moving (bit 7), the slots 0x22c (bit 8) and 0x2e8 (bit 9), a collision
/// object (bit 10) with a rigid body (bit 11) that is active (bit 12), the lighting byte set
/// (bit 13), dismembered (bit 14) and the 3D gone once placed (bit 15).
const POSITION_CASES: [u32; 14] = [
    0x0000, 0x0002, 0x000d, 0x0034, 0x001c, 0x0040, 0x8000, 0x4080, 0x1d00, 0x0e00, 0x0500, 0x0100,
    0x2000, 0x3d00,
];

/// The other families' typed callees: the position, the bone's translate, the matrix product,
/// the dismemberment, the parent cell, the moving test, the rigid body, the shadow scene node and
/// its lighting update.
const POSITION_BY_ADDRESS: &[u32] = &[
    0x0043_6aa0,
    0x0044_0460,
    0x0043_f8d0,
    0x0042_e8c0,
    0x008d_6f30,
    0x0049_38e0,
    0x006f_a820,
    0x0045_0b80,
    0x00b5_d9f0,
];

#[test]
fn actor_p2_frame_3d_position() {
    Diff::new(entry!(
        0x0088_b150,
        actor_p2_frame::update_3d_position(Ptr<_>)
    ))
    .ai(POSITION_BY_ADDRESS)
    .ignore_calls(&[0x0043_0830])
    .inputs(&[Input::Of(&POSITION_CASES)])
    .setup(|e, case| {
        let s = case.word(0);
        let w = world(e);
        stand_ins!(e;
            0x0044_0460 => 60, 0x0042_e8c0 => 62, 0x0049_38e0 => 63, 0x006f_a820 => 64,
            0x0045_0b80 => 65, 0x00b5_d9f0 => 66, 0x004a_0c90 => 67, 0x0056_7730 => 68,
            0x0056_7750 => 69, 0x0052_4ac0 => 70, 0x0043_f850 => 71, 0x0056_fac0 => 72,
            0x005d_43c0 => 74, 0x0054_a070 => 75, 0x00c8_02d0 => 76, 0x0056_09b0 => 77,
        );
        // The product, written where its second word points and answered.
        e.register(0x0043_f8d0, |e, a| {
            for i in 0..9 {
                e.mem.set_u32(a[1] + 4 * i, 0x3f80_0000 + i);
            }
            ret_of(a[1])
        });
        // The world rotation's set: the 3D gone afterwards when the case says so.
        e.register(0x0043_fa80, |e, _| {
            if e.mem.u32(ANSWERS + 4 * 73) != 0 {
                let actor = e.mem.u32(ANSWERS + 4 * 79);
                answer(e, actor, 0x1d0, 0);
            }
            ret_of(0)
        });
        set(e, 79, w.actor);
        if s & 1 != 0 {
            e.mem.set_u32(PLAYER, w.actor);
        }
        if s & 2 == 0 {
            let node = e.mem.alloc(0x40);
            answer(e, w.actor, 0x1d0, node);
        }
        for (i, word) in (0u32..).zip([0x4120_0000, 0xc2c8_0000, 0x3f80_0000]) {
            e.mem.set_u32(w.actor + 0x30 + 4 * i, word);
        }
        e.mem.set_u32(w.actor + 0x2c, 0x3fa0_0000);
        answer(e, w.actor, 0x2bc, 0x3f40_0000);
        if s & 4 != 0 {
            let controller = e.mem.alloc(0x600);
            answer(e, w.process, 0x28c, controller);
        }
        set(e, 68, if s & 8 != 0 { 0x3f00_0000 } else { 0 });
        set(e, 69, if s & 0x10 != 0 { 0x7fc0_0000 } else { 0 });
        e.mem.set_u8(0x011e_0550, ((s >> 5) & 1) as u8);
        e.mem.set_u32(w.player + 0x654, (s >> 6) & 1);
        set(e, 63, (s >> 7) & 1);
        answer(e, w.actor, 0x22c, (s >> 8) & 1);
        answer(e, w.actor, 0x2e8, (s >> 9) & 1);
        if s & 0x400 != 0 {
            let collision = e.mem.alloc(0x20);
            set(e, 76, collision);
        }
        if s & 0x800 != 0 {
            let rigid_body = e.mem.alloc(0x20);
            set(e, 64, rigid_body);
        }
        set(e, 77, (s >> 12) & 1);
        e.mem.set_u8(w.actor + 0x18e, ((s >> 13) & 1) as u8);
        set(e, 62, (s >> 14) & 1);
        set(e, 73, (s >> 15) & 1);
        set(e, 65, 0x0000_6565);
        set(e, 74, 0x0000_7474);
        set(e, 72, 0x0000_7272);
        vec![w.actor]
    })
    .run()
    .assert_same();
}
