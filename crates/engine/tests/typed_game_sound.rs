//! The differential test of the typed functions of the game sound family
//! (`engine_typed::game_sound`) against their translations: `BSWin32GameSound`'s device check,
//! inaudible flag, emitter position, buffer fill, pause and stop.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::game_sound;

/// The page the sound and its COM objects live in.
const PAGE: u32 = 0x0300_0000;
/// The sound (`BSWin32GameSound`, 0x300 bytes are enough for every field read).
const SOUND: u32 = PAGE;
/// The buffer, the second buffer and a stand-in device, each with the shared vtable.
const BUFFER: u32 = PAGE + 0x1000;
const SECOND_BUFFER: u32 = PAGE + 0x1100;
const DEVICE: u32 = PAGE + 0x1200;
/// The shared COM vtable: slot `n` holds `STUBS + n`.
const VTABLE: u32 = PAGE + 0x2000;
/// What the COM slots answer (`Lock`'s at `+0x2c`, the others' at `+0`).
const ANSWERS: u32 = PAGE + 0x3000;
/// The region `Lock` hands out and the source data.
const REGION: u32 = PAGE + 0x4000;
const DATA: u32 = PAGE + 0x5000;
/// The audio manager pointer's word and the manager.
const AUDIO_MANAGER: u32 = 0x011f_6d98;
const MANAGER: u32 = PAGE + 0x6000;
/// The COM stubs' addresses.
const STUBS: u32 = 0x00ff_3000;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// The sound's page, the COM objects and their stubs. A `Lock` stub hands out [`REGION`] and the
/// length asked; the other slots answer the word [`ANSWERS`] holds for them.
fn world(e: &mut Engine) {
    e.map(PAGE, 0x8000);
    e.map(0x011f_6000, 0x1000);
    e.mem.set_u32(AUDIO_MANAGER, MANAGER);
    for object in [BUFFER, SECOND_BUFFER, DEVICE] {
        e.mem.set_u32(object, VTABLE);
    }
    for slot in (0..0x80).step_by(4) {
        e.mem.set_u32(VTABLE + slot, STUBS + slot);
    }
    e.register(STUBS + 0x2c, |e, a| {
        e.mem.set_u32(a[3], REGION);
        e.mem.set_u32(a[4], a[2]);
        ret(e.mem.u32(ANSWERS + 0x2c))
    });
    for slot in [0x34u32, 0x48, 0x4c, 0x50] {
        e.register(STUBS + slot, |e, _| ret(e.mem.u32(ANSWERS)));
    }
    e.register(0x00ec_44d0, |e, a| {
        for i in 0..a[2].min(0x100) {
            let b = e.mem.u8(a[1] + i);
            e.mem.set_u8(a[0] + i, b);
        }
        ret(a[0])
    });
    e.register(0x00ec_61c0, |e, a| {
        for i in 0..a[2].min(0x100) {
            e.mem.set_u8(a[0] + i, a[1] as u8);
        }
        ret(a[0])
    });
    for i in 0..0x40 {
        e.mem.set_u8(DATA + i, i as u8 ^ 0x5a);
    }
}

/// The COM answers: every slot `result`, `Lock` `lock`.
fn answers(e: &mut Engine, result: u32, lock: u32) {
    e.mem.set_u32(ANSWERS, result);
    e.mem.set_u32(ANSWERS + 0x2c, lock);
}

#[test]
fn game_sound_00af1ba0() {
    Diff::new(entry!(
        0x00af1ba0,
        game_sound::sound::ensure_device(Ptr) -> u8
    ))
    .family(&game_sound::GAME_SOUND)
    .inputs(&[Input::Of(&[0, DEVICE]), Input::Of(&[0, DEVICE])])
    .setup(|e, case| {
        world(e);
        e.mem.set_u32(SOUND + 0x198, case.word(0));
        e.mem.set_u32(MANAGER + 0x38, case.word(1));
        vec![SOUND]
    })
    .run()
    .assert_same();
}

#[test]
fn game_sound_00af13f0() {
    Diff::new(entry!(
        0x00af13f0,
        game_sound::sound::set_inaudible(Ptr, u32)
    ))
    .family(&game_sound::GAME_SOUND)
    .inputs(&[
        Input::Of(&[0, 1, 0x100, 0xffff_ff00, 0x8000_0001]),
        Input::Of(&[0, 0x0002_0000, 0xffff_ffff]),
    ])
    .setup(|e, case| {
        world(e);
        e.mem.set_u32(SOUND + 0x10, case.word(1));
        vec![SOUND, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn game_sound_00aefcf0() {
    Diff::new(entry!(
        0x00aefcf0,
        game_sound::sound::set_emitter_position(Ptr, f32, f32, f32)
    ))
    .family(&game_sound::GAME_SOUND)
    .inputs(&[Input::F32, Input::F32, Input::F32])
    .setup(|e, case| {
        world(e);
        e.mem.set_u32(SOUND, VTABLE);
        answers(e, 0, 0);
        vec![
            SOUND,
            case.f32(0).to_bits(),
            case.f32(1).to_bits(),
            case.f32(2).to_bits(),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn game_sound_00aefd20() {
    Diff::new(entry!(
        0x00aefd20,
        game_sound::sound::emitter_position(Ptr, Ptr) -> Ptr
    ))
    .family(&game_sound::GAME_SOUND)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        let first = case.word(0);
        let second = case.word(1);
        e.mem.set_u32(ANSWERS + 0x60, first);
        e.mem.set_u32(ANSWERS + 0x64, second);
        e.register(0x00ae_9cf0, |e, _| ret(e.mem.u32(ANSWERS + 0x60)));
        e.register(0x00ae_9d10, |e, _| ret(e.mem.u32(ANSWERS + 0x64)));
        for (i, v) in [1.5f32, -2.25, 1.0e9].iter().enumerate() {
            e.mem.set_u32(SOUND + 0x218 + 4 * i as u32, v.to_bits());
        }
        for i in 0..3 {
            e.mem.set_u32(REGION + 4 * i, 0xdead_beef);
        }
        vec![SOUND, REGION]
    })
    .run()
    .assert_same();
}

#[test]
fn game_sound_00af1c00() {
    Diff::new(entry!(
        0x00af1c00,
        game_sound::sound::fill_buffer(Ptr, u32, u32, u32, u32) -> u8
    ))
    .family(&game_sound::GAME_SOUND)
    .inputs(&[
        Input::Of(&[0, 0x8000_0000, 0x8878_000a]),
        Input::Of(&[0, 8]),
        Input::Of(&[0, 0x10, 0x30]),
    ])
    .setup(|e, case| {
        world(e);
        e.mem.set_u32(SOUND + 0x19c, BUFFER);
        answers(e, 0, case.word(0));
        vec![SOUND, DATA, case.word(1), case.word(2), case.word(1)]
    })
    .run()
    .assert_same();
}

/// The pause and stop setup: buffer, second buffer and device present or not, the flags, the
/// stream and the COM answer.
fn buffers(e: &mut Engine, case: &Case) {
    world(e);
    let present = case.word(0);
    if present & 1 != 0 {
        e.mem.set_u32(SOUND + 0x19c, BUFFER);
    }
    if present & 2 != 0 {
        e.mem.set_u32(SOUND + 0x198, DEVICE);
    }
    if present & 4 != 0 {
        e.mem.set_u32(SOUND + 0x1a0, SECOND_BUFFER);
    }
    e.mem.set_u32(SOUND + 0x10, case.word(1));
    answers(e, case.word(2), 0);
}

#[test]
fn game_sound_00aed420() {
    Diff::new(entry!(0x00aed420, game_sound::sound::pause(Ptr) -> u32))
        .family(&game_sound::GAME_SOUND)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 7]),
            Input::Of(&[0, 0x20, 0x60, 0xffff_ffff]),
            Input::Of(&[0, 1, 0x8000_4005]),
        ])
        .setup(|e, case| {
            buffers(e, case);
            vec![SOUND]
        })
        .run()
        .assert_same();
}

#[test]
fn game_sound_00aed4c0() {
    Diff::new(entry!(0x00aed4c0, game_sound::sound::stop(Ptr) -> u32))
        .family(&game_sound::GAME_SOUND)
        .inputs(&[
            Input::Of(&[0, 3, 7]),
            Input::Of(&[0, 0x20, 0x60, 0xffff_ffff]),
            Input::Of(&[0, 0x8000_4005]),
            Input::Of(&[0, 0x0400_0000, 0x0200_0000]),
            Input::Of(&[0, 1, 4, 5, 6]),
        ])
        .setup(|e, case| {
            buffers(e, case);
            e.mem.set_u32(SOUND + 0x08, case.word(3));
            if case.word(4) != 0 {
                e.mem.set_u32(SOUND + 0x228, REGION + 0x100);
                e.mem.set_u32(REGION + 0x100, case.word(4));
            }
            vec![SOUND]
        })
        .run()
        .assert_same();
}
