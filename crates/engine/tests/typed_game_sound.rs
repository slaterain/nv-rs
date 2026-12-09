//! The differential test of the typed functions of the game sound family
//! (`engine_typed::game_sound`) against their translations: `BSWin32GameSound`'s device check,
//! inaudible flag, emitter position, buffer fill, pause and stop.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input, Value};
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
        game_sound::sound::fill_sound_buffer(Ptr, u32, u32, u32, u32) -> u8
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

/// The `double`s and the `float` the volume reads, with the exe's values.
fn volume_constants(e: &mut Engine) {
    e.map(0x0101_2000, 0x0001_0000);
    e.map(0x0102_d000, 0x1000);
    e.map(0x0107_1000, 0x3000);
    for (at, v) in [
        (0x0101_2060u32, 0.0f64),
        (0x0101_2070, 1.0),
        (0x0101_7a40, 100.0),
        (0x0101_dae8, f64::from(1.0e-5f32)),
        (0x0107_3490, 2000.0),
        (0x0102_d268, -10000.0),
    ] {
        e.mem.set_u64(at, v.to_bits());
    }
    e.mem.set_u32(0x0107_18c0, 1.0e-5f32.to_bits());
}

/// The manager's scale (`00adac30`) answers the volume times the word at `ANSWERS + 0x70` as a
/// float; `log10` and `_ftol2` are the CRT's.
fn volume_callees(e: &mut Engine) {
    e.register(0x00ad_9060, |_, _| ret(MANAGER));
    e.register(0x00ad_ac30, |e, a| {
        let v =
            f64::from(f32::from_bits(a[1])) * f64::from(f32::from_bits(e.mem.u32(ANSWERS + 0x70)));
        Ret {
            st0: v,
            ..Ret::default()
        }
    });
    e.register(0x00ec_bc80, |_, a| {
        let x = f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32));
        Ret {
            st0: x.log10(),
            ..Ret::default()
        }
    });
    e.register(0x00ec_62c0, |_, a| {
        let x = f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32));
        ret(engine_core::x87::fistp_chop(x) as u32)
    });
    e.register(0x00ae_9cf0, |e, _| ret(e.mem.u32(ANSWERS + 0x60)));
    e.register(0x00ae_9d10, |_, _| ret(0));
    e.register(STUBS + 0x3c, |e, _| ret(e.mem.u32(ANSWERS)));
}

#[test]
fn game_sound_00aed660() {
    Diff::new(entry!(
        0x00aed660,
        game_sound::sound::set_volume(Ptr, f32) -> u8
    ))
    .family(&game_sound::GAME_SOUND)
    .inputs(&[
        Input::F32,
        Input::Of(&[0, 1, 5, 7]),
        Input::Of(&[0, 0x0001_0000, 0x0001_0200, 0x400]),
        Input::Of(&[0, 0x1000]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 250, 2500]),
    ])
    .setup(|e, case| {
        world(e);
        volume_constants(e);
        volume_callees(e);
        let present = case.word(1);
        if present & 1 != 0 {
            e.mem.set_u32(SOUND + 0x19c, BUFFER);
        }
        if present & 4 != 0 {
            e.mem.set_u32(SOUND + 0x1a0, SECOND_BUFFER);
        }
        e.mem.set_u32(SOUND + 0x10, case.word(2));
        e.mem.set_u32(SOUND + 0x08, case.word(3));
        e.mem.set_u32(ANSWERS + 0x60, case.word(4));
        e.mem.set_u32(ANSWERS + 0x70, 0.75f32.to_bits());
        let a = case.word(5) as u16;
        for (off, v) in [
            (0x18u32, a),
            (0x1a, a / 2),
            (0x1c, 3),
            (0x1e, a / 5),
            (0x20, 7),
        ] {
            e.mem.set_u16(SOUND + off, v);
        }
        answers(e, 0, 0);
        vec![SOUND, case.f32(0).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn game_sound_00aed080() {
    Diff::new(entry!(0x00aed080, game_sound::sound::play(Ptr, u32) -> u32))
        .family(&game_sound::GAME_SOUND)
        .inputs(&[
            Input::Of(&[0, 3, 7]),
            Input::Of(&[0, 0x100, 1]),
            Input::Of(&[0, 0x10, 0x0400_0000]),
            Input::Of(&[0, 1, 2, 5]),
            Input::Of(&[0x100, 0x20]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            buffers(
                e,
                &Case(vec![
                    Value::Word(case.word(0)),
                    Value::Word(0x40),
                    Value::Word(0),
                ]),
            );
            e.mem.set_u32(SOUND, VTABLE);
            e.mem.set_u32(SOUND + 0x08, case.word(2));
            e.mem.set_u32(SOUND + 0x14c, 0x1000);
            e.mem.set_u32(SOUND + 0x1dc, 0x40);
            e.mem.set_u32(SOUND + 0x24, 0.5f32.to_bits());
            e.mem.set_u32(ANSWERS + 0x0c, case.word(5));
            e.register(STUBS + 0x0c, |e, _| ret(e.mem.u32(ANSWERS + 0x0c)));
            e.register(STUBS + 0x30, |e, _| ret(e.mem.u32(ANSWERS)));
            e.register(STUBS + 0x3c, |_, _| ret(1));
            e.register(0x00ec_adb8, |_, _| ret(0x1234_5678));
            e.register(0x00ae_9af0, |_, _| ret(0));
            e.register(STUBS + 0x2c, |e, a| {
                e.mem.set_u32(a[3], REGION);
                e.mem.set_u32(a[4], a[2]);
                ret(0)
            });
            if case.word(3) != 0 {
                let stream = REGION + 0x200;
                e.mem.set_u32(SOUND + 0x228, stream);
                e.mem.set_u32(stream, case.word(3));
                e.mem.set_u32(stream + 8, case.word(4));
                e.mem.set_u32(stream + 0x18, DATA);
                e.mem.set_u32(stream + 0x1c, DATA + 0x20);
            }
            vec![SOUND, case.word(1)]
        })
        .run()
        .assert_same();
}

/// The sound-class constants page: the curve's `double`s and the default distances.
fn sound_constants(e: &mut Engine) {
    volume_constants(e);
    e.map(0x010a_3000, 0x1000);
    e.mem.set_u64(0x010a_3e68, (-2000.0f64).to_bits());
    e.mem.set_u64(0x010a_3e60, 5000.0f64.to_bits());
    e.mem.set_u32(0x010a_3dcc, 1.0e9f32.to_bits());
    e.mem.set_u32(0x010a_3e58, 69.99f32.to_bits());
    e.mem.set_u64(0x0101_7b70, 1000.0f64.to_bits());
}

#[test]
fn game_sound_00aefda0() {
    Diff::new(entry!(
        0x00aefda0,
        game_sound::sound::set_min_max(Ptr, f32, f32)
    ))
    .family(&game_sound::GAME_SOUND)
    .inputs(&[
        Input::F32,
        Input::F32,
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 3, 7]),
    ])
    .setup(|e, case| {
        world(e);
        sound_constants(e);
        e.mem.set_u32(SOUND, VTABLE);
        e.mem.set_u32(SOUND + 0x13c, 1000.0f32.to_bits());
        e.mem.set_u32(SOUND + 0x140, 0.0f32.to_bits());
        e.mem.set_u8(SOUND + 0x224, case.word(2) as u8);
        e.mem.set_u32(SOUND + 0x218, 3.0f32.to_bits());
        let present = case.word(3);
        e.mem.set_u32(ANSWERS + 0x60, present & 1);
        e.register(0x00ae_9cf0, |e, _| ret(e.mem.u32(ANSWERS + 0x60)));
        if present & 2 != 0 {
            e.mem.set_u32(SOUND + 0x1d4, BUFFER);
        }
        if present & 4 != 0 {
            e.mem.set_u32(SOUND + 0x198, DEVICE);
        }
        e.register(STUBS + 0x40, |e, _| ret(e.mem.u32(ANSWERS)));
        e.register(STUBS + 0x44, |e, _| ret(e.mem.u32(ANSWERS)));
        vec![SOUND, case.f32(0).to_bits(), case.f32(1).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn game_sound_00aeff60() {
    Diff::new(entry!(
        0x00aeff60,
        game_sound::sound::set_attenuation_curve(Ptr, u32, u32, u32, u32, u32)
    ))
    .family(&game_sound::GAME_SOUND)
    .inputs(&[
        Input::Of(&[0, 1, 50, 100, 0x0001_0064, 65535]),
        Input::Of(&[0, 7, 99]),
        Input::Of(&[100, 3]),
        Input::Of(&[0, 1000]),
        Input::Of(&[33, 0xffff_0000]),
    ])
    .setup(|e, case| {
        world(e);
        sound_constants(e);
        volume_callees(e);
        let mut words = vec![SOUND];
        words.extend((0..5).map(|i| case.word(i)));
        words
    })
    .run()
    .assert_same();
}

#[test]
fn game_sound_00af0320() {
    Diff::new(entry!(0x00af0320, game_sound::sound::seek(Ptr, u32)))
        .family(&game_sound::GAME_SOUND)
        .inputs(&[
            Input::Of(&[0, 1, 3]),
            Input::Of(&[0, 1500, 4999, 5000, 0x8000_0000]),
            Input::Of(&[5000, 0xffff_fff0]),
            Input::Of(&[0, 176_400, 1_234_567]),
        ])
        .setup(|e, case| {
            buffers(
                e,
                &Case(vec![
                    Value::Word(case.word(0)),
                    Value::Word(0),
                    Value::Word(0),
                ]),
            );
            sound_constants(e);
            volume_callees(e);
            e.mem.set_u32(SOUND + 0x14, case.word(2));
            e.mem.set_u32(ANSWERS + 0x14, case.word(3));
            e.register(STUBS + 0x14, |e, a| {
                let average = e.mem.u32(ANSWERS + 0x14);
                e.mem.set_u32(a[1] + 8, average);
                ret(0)
            });
            e.register(0x005b_5e40, |_, _| ret(0));
            vec![SOUND, case.word(1)]
        })
        .run()
        .assert_same();
}

/// The COM release (slot 8): counts the object's word at `+4` down and answers what is left.
fn release(e: &mut Engine, a: &[u32]) -> Ret {
    let left = e.mem.u32(a[0] + 4).saturating_sub(1);
    e.mem.set_u32(a[0] + 4, left);
    ret(left)
}

/// The destructors' callees: the release, the memory manager's free, `BSGameSound`'s destructor,
/// `ov_clear` and a file's delete (slot 0 of the shared vtable).
fn teardown(e: &mut Engine) {
    world(e);
    e.map(0x011f_7000, 0x1000);
    e.mem.set_u32(0x011f_7128, 5);
    e.register(STUBS + 0x08, release);
    e.register(STUBS, |_, _| ret(0));
    e.register(0x00aa_4060, |_, _| ret(0));
    e.register(0x00ae_93f0, |_, _| ret(0));
    e.register(0x00ee_81e6, |_, _| ret(0));
}

/// A sound with what `present` asks for: bit 0 the buffer, 1 the 3D buffer, 2 the second buffer,
/// 3 `+0x1d8`, 4 the format and sample blocks, 5 the stream, 6 the Ogg reader (open, with a file).
fn full_sound(e: &mut Engine, present: u32) {
    for (bit, offset, object) in [
        (1u32, 0x19cu32, BUFFER),
        (2, 0x1d4, DEVICE),
        (4, 0x1a0, SECOND_BUFFER),
        (8, 0x1d8, PAGE + 0x1300),
    ] {
        if present & bit != 0 {
            e.mem.set_u32(SOUND + offset, object);
            e.mem.set_u32(object, VTABLE);
            e.mem.set_u32(object + 4, 1 + bit % 3);
        }
    }
    if present & 0x10 != 0 {
        e.mem.set_u32(SOUND + 0x1b4, PAGE + 0x7000);
        e.mem.set_u32(SOUND + 0x1c8, PAGE + 0x7100);
    }
    if present & 0x20 != 0 {
        let stream = PAGE + 0x7200;
        e.mem.set_u32(SOUND + 0x228, stream);
        e.mem.set_u32(stream + 0x18, PAGE + 0x7300);
        e.mem.set_u32(stream + 0x1c, 0);
        e.mem.set_u32(stream + 0x20, PAGE + 0x7400);
    }
    if present & 0x40 != 0 {
        let reader = PAGE + 0x4000;
        e.mem.set_u32(SOUND + 0x22c, reader);
        e.mem.set_u8(reader + 0x2dc, 1);
        e.mem.set_u32(reader + 0x2d0, PAGE + 0x1400);
        e.mem.set_u32(PAGE + 0x1400, VTABLE);
    }
}

#[test]
fn game_sound_00aeafb0() {
    Diff::new(entry!(0x00aeafb0, game_sound::sound::destroy(Ptr)))
        .family(&game_sound::GAME_SOUND)
        .inputs(&[Input::Of(&[0, 0x7f, 0x15, 0x6a, 0x40, 0x20])])
        .setup(|e, case| {
            teardown(e);
            full_sound(e, case.word(0));
            vec![SOUND]
        })
        .run()
        .assert_same();
}

#[test]
fn game_sound_00af1cc0() {
    Diff::new(entry!(
        0x00af1cc0,
        game_sound::sound::delete(Ptr, u32) -> Ptr
    ))
    .family(&game_sound::GAME_SOUND)
    .inputs(&[Input::Of(&[0, 0x7f]), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        teardown(e);
        full_sound(e, case.word(0));
        vec![SOUND, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn game_sound_00af1af0() {
    Diff::new(entry!(
        0x00af1af0,
        game_sound::sound::release_second_buffers(Ptr)
    ))
    .family(&game_sound::GAME_SOUND)
    .inputs(&[Input::Of(&[0, 4, 8, 0xc, 0x7f])])
    .setup(|e, case| {
        teardown(e);
        full_sound(e, case.word(0));
        vec![SOUND]
    })
    .run()
    .assert_same();
}

#[test]
fn game_sound_00aefd90() {
    Diff::new(entry!(
        0x00aefd90,
        game_sound::sound::ignore_three(Ptr, u32, u32, u32)
    ))
    .family(&game_sound::GAME_SOUND)
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, case| {
        world(e);
        vec![SOUND, case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

/// `fseek`: answers the origin plus the offset.
fn fseek(e: &mut Engine) {
    e.register(0x00ec_b65a, |_, a| ret(a[1].wrapping_add(a[2])));
}

#[test]
fn game_sound_00aeabf0() {
    Diff::new(entry!(
        0x00aeabf0,
        game_sound::sound::seek_callback(u32, u32, u32, u32) -> i32
    ))
    .family(&game_sound::GAME_SOUND)
    .inputs(&[
        Input::Of(&[0, PAGE + 0x1500]),
        Input::Word,
        Input::Word,
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        world(e);
        fseek(e);
        (0..4).map(|i| case.word(i)).collect()
    })
    .run()
    .assert_same();
}

#[test]
fn game_sound_00af1cf0() {
    Diff::new(entry!(
        0x00af1cf0,
        game_sound::sound::seek_callback_2(u32, u32, u32, u32) -> i32
    ))
    .family(&game_sound::GAME_SOUND)
    .inputs(&[
        Input::Of(&[0, PAGE + 0x1500]),
        Input::Word,
        Input::Word,
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        world(e);
        fseek(e);
        (0..4).map(|i| case.word(i)).collect()
    })
    .run()
    .assert_same();
}

#[test]
fn game_sound_00af1d20() {
    Diff::new(entry!(
        0x00af1d20,
        game_sound::sound::construct_reader(Ptr) -> Ptr
    ))
    .family(&game_sound::GAME_SOUND)
    .setup(|e, _| {
        world(e);
        for i in 0..0x2e0 / 4 {
            e.mem.set_u32(PAGE + 0x4000 + 4 * i, 0xa5a5_0000 | i);
        }
        e.register(0x00ec_61c0, |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[0] + i, a[1] as u8);
            }
            ret(a[0])
        });
        vec![PAGE + 0x4000]
    })
    .run()
    .assert_same();
}

#[test]
fn game_sound_00af1d80() {
    Diff::new(entry!(0x00af1d80, game_sound::sound::destroy_reader(Ptr)))
        .family(&game_sound::GAME_SOUND)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            teardown(e);
            let reader = PAGE + 0x4000;
            e.mem.set_u8(reader + 0x2dc, case.word(0) as u8);
            if case.word(1) != 0 {
                e.mem.set_u32(reader + 0x2d0, PAGE + 0x1400);
                e.mem.set_u32(PAGE + 0x1400, VTABLE);
            }
            vec![reader]
        })
        .run()
        .assert_same();
}

#[test]
fn game_sound_00af2100() {
    Diff::new(entry!(
        0x00af2100,
        game_sound::sound::decode(Ptr, u32, u32) -> u32
    ))
    .family(&game_sound::GAME_SOUND)
    .inputs(&[
        Input::Of(&[1, 0x10, 0x40, 0x41]),
        Input::Of(&[0x10, 0x30, 0x7]),
    ])
    .setup(|e, case| {
        world(e);
        // `ov_read` gives up to the word at `ANSWERS + 0x40` bytes a call, then 0 once it has
        // given 0x80 in all.
        e.mem.set_u32(ANSWERS + 0x40, case.word(1));
        e.register(0x00ee_8204, |e, a| {
            let given = e.mem.u32(ANSWERS + 0x44);
            let n = e.mem.u32(ANSWERS + 0x40).min(a[2]).min(0x80 - given);
            for i in 0..n {
                e.mem.set_u8(a[1] + i, (given + i) as u8);
            }
            e.mem.set_u32(ANSWERS + 0x44, given + n);
            ret(n)
        });
        vec![PAGE + 0x4000, REGION, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn game_sound_00af2180() {
    Diff::new(entry!(
        0x00af2180,
        game_sound::sound::read_callback(u32, u32, u32, u32) -> u32
    ))
    .family(&game_sound::GAME_SOUND)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 3, 0x10]),
        Input::Of(&[0, PAGE + 0x1500]),
    ])
    .setup(|e, case| {
        world(e);
        let file = PAGE + 0x1500;
        e.mem.set_u32(file + 4, 0x100);
        e.mem.set_u32(file + 8, STUBS + 0x200);
        e.register(STUBS + 0x200, |e, a| ret(a[2] / 2 + e.mem.u32(a[3])));
        vec![REGION, case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn game_sound_00af2200() {
    Diff::new(entry!(
        0x00af2200,
        game_sound::sound::seek_reader_file(u32, u32, u32, u32) -> u32
    ))
    .family(&game_sound::GAME_SOUND)
    .inputs(&[
        Input::Of(&[0, PAGE + 0x1500]),
        Input::Word,
        Input::Word,
        Input::Of(&[0, 2]),
    ])
    .setup(|e, case| {
        world(e);
        e.mem.set_u32(PAGE + 0x1500, VTABLE);
        e.register(STUBS + 0x14, |_, _| ret(7));
        (0..4).map(|i| case.word(i)).collect()
    })
    .run()
    .assert_same();
}

#[test]
fn game_sound_00af2290() {
    Diff::new(entry!(
        0x00af2290,
        game_sound::sound::tell_callback(u32) -> u32
    ))
    .family(&game_sound::GAME_SOUND)
    .inputs(&[
        Input::Of(&[0, PAGE + 0x1500]),
        Input::Of(&[0, 0x1234, 0xffff_ffff]),
    ])
    .setup(|e, case| {
        world(e);
        e.mem.set_u32(PAGE + 0x1500 + 0x38, case.word(1));
        e.mem.set_u32(PAGE + 0x1500 + 0x150, 0x4321);
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

/// The constructors' callees: `BSGameSound`'s constructor, the allocation, `strlen`, `strcpy_s`
/// and `memset`, and the start point.
fn construction(e: &mut Engine) {
    world(e);
    e.map(0x011f_4000, 0x1000);
    for (i, v) in [10.0f32, -20.0, 30.5].iter().enumerate() {
        e.mem.set_u32(0x011f_426c + 4 * i as u32, v.to_bits());
    }
    for i in 0..0x300 / 4 {
        e.mem.set_u32(SOUND + 4 * i, 0x5a5a_0000 | i);
    }
    e.mem.set_cstr(DATA + 0x100, b"Data\\Sound\\fx\\test.wav");
    e.register(0x00ae_9360, |e, a| {
        e.mem.set_u32(a[0] + 4, 0x1111_1111);
        ret(a[0])
    });
    e.register(0x00aa_3e40, |_, _| ret(PAGE + 0x7000));
    e.register(0x00ec_6130, |e, a| ret(e.mem.cstr(a[0]).len() as u32));
    e.register(0x00ec_65a6, |e, a| {
        let s = e.mem.cstr(a[2]);
        e.mem.set_cstr(a[0], &s);
        ret(0)
    });
    e.register(0x00ec_61c0, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1] as u8);
        }
        ret(a[0])
    });
}

#[test]
fn game_sound_00aeac20() {
    Diff::new(entry!(
        0x00aeac20,
        game_sound::sound::construct_named(Ptr, u32) -> Ptr
    ))
    .family(&game_sound::GAME_SOUND)
    .inputs(&[Input::Of(&[0, DATA + 0x100])])
    .setup(|e, case| {
        construction(e);
        vec![SOUND, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn game_sound_00aeae10() {
    Diff::new(entry!(
        0x00aeae10,
        game_sound::sound::construct(Ptr) -> Ptr
    ))
    .family(&game_sound::GAME_SOUND)
    .setup(|e, _| {
        construction(e);
        vec![SOUND]
    })
    .run()
    .assert_same();
}

#[test]
fn game_sound_00af0400() {
    Diff::new(entry!(
        0x00af0400,
        game_sound::sound::io_procedure(u32, u32, u32, u32) -> u32
    ))
    .family(&game_sound::GAME_SOUND)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 0x10, 0xffff_ffff]),
    ])
    .setup(|e, case| {
        world(e);
        e.map(0x010a_2000, 0x2000);
        for (i, mode) in [7u32, 8, 9].iter().enumerate() {
            e.mem.set_u32(0x010a_2480 + 4 * i as u32, *mode);
        }
        let info = PAGE + 0x1600;
        let file = PAGE + 0x1700;
        e.mem.set_u32(file, VTABLE);
        e.mem.set_u32(file + 4, 0x40);
        e.mem.set_u32(file + 8, STUBS + 0x200);
        e.mem.set_u8(file + 0x2c, (case.word(2) & 1) as u8);
        e.mem.set_u32(file + 0x38, case.word(3));
        e.mem.set_u32(file + 0x150, 0x777);
        e.mem.set_u32(info + 0x2c, 0x10);
        if case.word(2) != 0 {
            e.mem.set_u32(info + 0x30, file);
        }
        e.mem
            .set_u32(ANSWERS + 0x48, if case.word(2) != 0 { file } else { 0 });
        e.register(0x00af_df20, |e, _| ret(e.mem.u32(ANSWERS + 0x48)));
        e.register(STUBS + 0x200, |_, a| ret(a[2] / 2));
        e.register(STUBS, |_, _| ret(0));
        e.register(STUBS + 0x14, |e, a| {
            e.mem.set_u32(a[0] + 0x38, a[1]);
            ret(0)
        });
        e.register(0x005b_5e40, |_, _| ret(0));
        vec![info, case.word(0), DATA + 0x100, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn game_sound_00af1e00() {
    Diff::new(entry!(
        0x00af1e00,
        game_sound::sound::open_reader(Ptr, u32) -> u8
    ))
    .family(&game_sound::GAME_SOUND)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 0x8000_0000]),
        Input::Flag,
    ])
    .setup(|e, case| {
        construction(e);
        e.map(0x0103_3000, 0x1000);
        e.map(0x0107_c000, 0x1000);
        e.map(0x010a_3000, 0x1000);
        e.mem.set_cstr(0x010a_3dbc, b".ogg");
        e.mem.set_cstr(0x0103_3ad8, b".mp3");
        e.mem.set_cstr(0x0107_ce2c, b".wav");
        let names: [&[u8]; 4] = [
            b"Data\\Sound\\Voice\\A.OGG",
            b"Data\\Sound\\fx\\b.Mp3",
            b"Data\\Sound\\fx\\c.wav",
            b"Data\\Sound\\fx\\d.xwm",
        ];
        e.mem.set_cstr(DATA + 0x100, names[case.word(0) as usize]);
        let file = PAGE + 0x1700;
        e.mem.set_u32(file, VTABLE);
        e.mem.set_u8(file + 0x2c, u8::from(case.word(1) == 2));
        e.mem
            .set_u32(ANSWERS + 0x48, if case.word(1) != 0 { file } else { 0 });
        e.mem.set_u32(ANSWERS + 0x4c, case.word(2));
        e.mem.set_u32(ANSWERS + 0x50, case.word(3));
        e.register(0x00ec_6370, |e, a| {
            let s = e.mem.cstr(a[1]);
            e.mem.set_cstr(a[0], &s);
            ret(a[0])
        });
        e.register(0x00ec_67aa, |_, a| {
            ret(u32::from((a[0] as u8).to_ascii_lowercase()))
        });
        e.register(0x00ec_7750, |e, a| {
            let hay = e.mem.cstr(a[0]);
            let needle = e.mem.cstr(a[1]);
            let at = hay.windows(needle.len()).position(|w| w == &needle[..]);
            ret(at.map_or(0, |i| a[0] + i as u32))
        });
        e.register(0x00af_df20, |e, _| ret(e.mem.u32(ANSWERS + 0x48)));
        e.register(0x00ee_81fe, |e, _| ret(e.mem.u32(ANSWERS + 0x4c)));
        e.register(0x00ee_81f8, |_, _| ret(PAGE + 0x7800));
        e.register(0x00ee_81f2, |e, _| ret(e.mem.u32(ANSWERS + 0x50)));
        e.register(0x00ee_81ec, |_, _| ret(123_456));
        e.register(0x00af_fd10, |_, _| ret(0));
        e.register(STUBS, |_, _| ret(0));
        vec![PAGE + 0x4000, DATA + 0x100]
    })
    .run()
    .assert_same();
}

/// Three `float`s at `at`.
fn point_at(e: &Engine, at: u32) -> [f32; 3] {
    [0, 4, 8].map(|word| f32::from_bits(e.mem.u32(at + word)))
}

fn set_point(e: &mut Engine, at: u32, point: [f32; 3]) {
    for (word, value) in [0, 4, 8].into_iter().zip(point) {
        e.mem.set_u32(at + word, value.to_bits());
    }
}

fn st0(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

/// The listener (its slot `0xc` hands out its point) and the point helpers, `fabs`, the 3D
/// tests and the constants of the 3D placement. `mode`: bit 0 a 3D sound, 1 a listener, 2 type
/// bit 0x40000, 3 a beam, 4 the buffer at `+0x1d8`, 5 a device; `listener` picks its point and
/// `range` the distances `[fMaxDist, fMinDist]`.
fn placement(e: &mut Engine, mode: u32, listener: u32, range: u32) {
    world(e);
    sound_constants(e);
    e.map(0x0101_1000, 0x1000);
    e.map(0x0102_9000, 0x1000);
    e.map(0x011f_4000, 0x1000);
    for (at, value) in [
        (0x0102_90f8u32, f64::from(1.1f32)),
        (0x0102_0758, 10.0),
        (0x0102_90b0, 0.25),
        (0x0101_1588, 0.5),
        (0x0101_de30, 0.75),
        (0x010a_3be8, 0.014_287_755_824_625_492),
    ] {
        e.mem.set_u64(at, value.to_bits());
    }
    set_point(e, 0x011f_426c, [-1.0, -2.0, -3.0]);
    let listener_object = PAGE + 0x1300;
    let heard = PAGE + 0x1340;
    e.mem.set_u32(listener_object, VTABLE);
    if mode & 2 != 0 {
        e.mem.set_u32(MANAGER + 0x10, listener_object);
    }
    let points = [[0.0, 0.0, 0.0], [500.0, 100.0, -20.0], [1200.0, 0.0, 0.0]];
    set_point(e, heard, points[listener as usize]);
    e.mem.set_u32(ANSWERS + 0x64, heard);
    e.register(STUBS + 0xc, |e, _| ret(e.mem.u32(ANSWERS + 0x64)));
    e.mem.set_u32(SOUND, VTABLE);
    e.mem.set_u32(ANSWERS + 0x60, mode & 1);
    e.register(0x00ae_9cf0, |e, _| ret(e.mem.u32(ANSWERS + 0x60)));
    e.register(0x00ae_9d10, |_, _| ret(0));
    e.register(STUBS + 0x3c, |_, _| ret(0));
    let mut kind = 0;
    if mode & 4 != 0 {
        kind |= 0x4_0000;
    }
    if mode & 8 != 0 {
        kind |= 0x1000_0000;
        e.mem.set_u32(SOUND + 0x10, 0x8000);
    }
    e.mem.set_u32(SOUND + 8, kind);
    e.mem.set_u32(SOUND + 0x1d4, BUFFER);
    if mode & 0x10 != 0 {
        e.mem.set_u32(SOUND + 0x1d8, SECOND_BUFFER);
    }
    if mode & 0x20 != 0 {
        e.mem.set_u32(SOUND + 0x198, DEVICE);
    }
    let ranges = [(1000.0f32, 0.0f32), (1000.0, 995.0), (f32::NAN, 0.0)];
    let (max, min) = ranges[range as usize];
    e.mem.set_u32(SOUND + 0x13c, max.to_bits());
    e.mem.set_u32(SOUND + 0x140, min.to_bits());
    for (i, level) in [0u16, 600, 1400, 2600, 5000].into_iter().enumerate() {
        e.mem.set_u16(SOUND + 0x20c + 2 * i as u32, level);
    }
    set_point(e, SOUND + 0x218, [1.0, 2.0, 3.0]);
    set_point(e, SOUND + 0x17c, [2000.0, 0.0, 0.0]);
    e.mem.set_u32(SOUND + 0x150, 77.0f32.to_bits());
    e.mem.set_u32(SOUND + 0x24, 0.5f32.to_bits());
    e.register(0x0043_9ef0, |e, a| {
        let (p, q) = (point_at(e, a[0]), point_at(e, a[2]));
        set_point(e, a[1], [p[0] - q[0], p[1] - q[1], p[2] - q[2]]);
        ret(a[1])
    });
    e.register(0x0045_7990, |e, a| {
        let p = point_at(e, a[0]).map(f64::from);
        st0((p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt())
    });
    e.register(0x004a_3760, |e, a| {
        let s = f32::from_bits(a[1]);
        let v = point_at(e, a[2]);
        set_point(e, a[0], v.map(|x| x * s));
        ret(a[0])
    });
    e.register(0x0043_9e90, |e, a| {
        let (p, q) = (point_at(e, a[0]), point_at(e, a[2]));
        set_point(e, a[1], [p[0] + q[0], p[1] + q[1], p[2] + q[2]]);
        ret(a[1])
    });
    e.register(0x00ec_6cde, |_, a| {
        st0(f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).abs())
    });
}

/// The modes worth a run (see [`placement`]).
const MODES: &[u32] = &[
    0, 0x20, 0x21, 0x22, 0x23, 0x03, 0x27, 0x2b, 0x3b, 0x33, 0x3f,
];
const AXIS: &[u32] = &[
    0,
    0x4396_0000, // 300
    0x4448_0000, // 800
    0x44bb_8000, // 1500
    0x7fc0_0000, // NaN
];

#[test]
fn game_sound_00aef090() {
    Diff::new(entry!(
        0x00aef090,
        game_sound::sound::place(Ptr, f32, f32, f32)
    ))
    .family(&game_sound::GAME_SOUND)
    .family(&engine_core::typed::leaf::LEAVES)
    .inputs(&[
        Input::Of(MODES),
        Input::Of(AXIS),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        placement(e, case.word(0), case.word(2), case.word(3));
        vec![SOUND, case.word(1), 0x4120_0000, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn game_sound_00aed990() {
    Diff::new(entry!(0x00aed990, game_sound::sound::update_position(Ptr)))
        .family(&game_sound::GAME_SOUND)
        .family(&engine_core::typed::leaf::LEAVES)
        .inputs(&[
            Input::Of(MODES),
            Input::Of(AXIS),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| {
            placement(e, case.word(0), case.word(2), case.word(3));
            e.mem.set_u32(SOUND + 0x218, case.word(1));
            vec![SOUND]
        })
        .run()
        .assert_same();
}

/// The Ogg reader's callees for a name and a found, open file: `strcpy`, `tolower`, `strstr`,
/// the file finder, `ov_open_callbacks` (answering `failed`), `ov_info` (answering `info`),
/// `ov_seekable` (1), `ov_pcm_total` (`total`) and `BSFile::Close`.
fn reader_callees(e: &mut Engine, failed: u32, info: u32, total: u32) {
    e.map(0x0103_3000, 0x1000);
    e.map(0x0107_c000, 0x1000);
    e.map(0x010a_3000, 0x1000);
    e.mem.set_cstr(0x010a_3dbc, b".ogg");
    e.mem.set_cstr(0x0103_3ad8, b".mp3");
    e.mem.set_cstr(0x0107_ce2c, b".wav");
    let file = PAGE + 0x1700;
    e.mem.set_u32(file, VTABLE);
    e.mem.set_u8(file + 0x2c, 1);
    e.mem.set_u32(ANSWERS + 0x48, file);
    e.mem.set_u32(ANSWERS + 0x4c, failed);
    e.mem.set_u32(ANSWERS + 0x54, info);
    e.mem.set_u32(ANSWERS + 0x58, total);
    e.register(0x00ec_6370, |e, a| {
        let s = e.mem.cstr(a[1]);
        e.mem.set_cstr(a[0], &s);
        ret(a[0])
    });
    e.register(0x00ec_67aa, |_, a| {
        ret(u32::from((a[0] as u8).to_ascii_lowercase()))
    });
    e.register(0x00ec_7750, |e, a| {
        let hay = e.mem.cstr(a[0]);
        let needle = e.mem.cstr(a[1]);
        let at = hay.windows(needle.len()).position(|w| w == &needle[..]);
        ret(at.map_or(0, |i| a[0] + i as u32))
    });
    e.register(0x00af_df20, |e, _| ret(e.mem.u32(ANSWERS + 0x48)));
    e.register(0x00ee_81fe, |e, _| ret(e.mem.u32(ANSWERS + 0x4c)));
    e.register(0x00ee_81f8, |e, _| ret(e.mem.u32(ANSWERS + 0x54)));
    e.register(0x00ee_81f2, |_, _| ret(1));
    e.register(0x00ee_81ec, |e, _| ret(e.mem.u32(ANSWERS + 0x58)));
    e.register(0x00af_fd10, |_, _| ret(0));
    e.register(0x00ee_81e6, |_, _| ret(0));
    e.register(STUBS, |_, _| ret(0));
}

#[test]
fn game_sound_00aebff0() {
    Diff::new(entry!(
        0x00aebff0,
        game_sound::sound::open_ogg(Ptr) -> u32
    ))
    .family(&game_sound::GAME_SOUND)
    .inputs(&[
        Input::Of(&[0, 1, 0x0400_3000, 0x0240_1000, 0x0010_0002, 0x0600_0001]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0x40, 0x1001]),
        Input::Flag,
    ])
    // Without the stream's info the rate is 0 and the duration divides by 0, as in the exe.
    .expect_stops(|case| case.word(1) == 0 && case.word(3) == 0)
    .setup(|e, case| {
        construction(e);
        let info = PAGE + 0x7800;
        let (channels, rate) = [(0, 0), (1, 22050), (2, 44100)][case.word(1) as usize];
        e.mem.set_u32(info + 4, channels);
        e.mem.set_u32(info + 8, rate);
        let info = if case.word(1) == 0 { 0 } else { info };
        reader_callees(e, case.word(3), info, case.word(2));
        e.mem.set_cstr(SOUND + 0x36, b"Data\\Music\\Song.MP3");
        e.mem.set_u32(SOUND + 8, case.word(0));
        e.mem.set_u32(SOUND + 0x1b4, PAGE + 0x7a00);
        // The allocations: the reader, then the sample data.
        e.map(0x0400_0000, 0x0002_0000);
        e.mem.set_u32(ANSWERS + 0x5c, 0);
        e.register(0x00aa_3e40, |e, _| {
            let n = e.mem.u32(ANSWERS + 0x5c);
            e.mem.set_u32(ANSWERS + 0x5c, n + 1);
            ret(if n == 0 { PAGE + 0x4000 } else { 0x0400_0000 })
        });
        e.register(0x00ee_8204, |e, a| {
            let given = e.mem.u32(ANSWERS + 0x44);
            let n = 0x30.min(a[2]).min(0x80 - given);
            for i in 0..n {
                e.mem.set_u8(a[1] + i, (given + i) as u8);
            }
            e.mem.set_u32(ANSWERS + 0x44, given + n);
            ret(n)
        });
        e.register(0x00ae_9c50, |_, a| ret(a[1] + 0x10));
        e.register(0x00aa_4060, |_, _| ret(0));
        vec![SOUND]
    })
    .run()
    .assert_same();
}

#[test]
fn game_sound_00af2230() {
    Diff::new(entry!(
        0x00af2230,
        game_sound::sound::close_callback(u32) -> i32
    ))
    .family(&game_sound::GAME_SOUND)
    .inputs(&[Input::Of(&[0, PAGE + 0x1700])])
    .setup(|e, case| {
        world(e);
        e.mem.set_u32(PAGE + 0x1700, VTABLE);
        e.register(0x00af_fd10, |_, _| ret(0));
        e.register(STUBS, |_, a| ret(a[0]));
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn game_sound_00af1430() {
    Diff::new(entry!(
        0x00af1430,
        game_sound::sound::add_second_buffer(Ptr) -> u8
    ))
    .family(&game_sound::GAME_SOUND)
    .inputs(&[
        Input::Of(&[0, 1, 0x20, 0x0400_0000]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 0x8000_4005]),
        Input::Flag,
        Input::Of(&[0, 0x8000_4005]),
        Input::Of(&[0, 0x8000_4005]),
        Input::Of(&[0x40, 0x0100_0003]),
    ])
    .setup(|e, case| {
        world(e);
        teardown(e);
        e.map(0x0102_9000, 0x1000);
        e.mem.set_u64(0x0102_90b0, 0.25f64.to_bits());
        e.map(0x0109_3000, 0x1000);
        e.map(0x0110_0000, 0x2000);
        for i in 0..4 {
            e.mem.set_u32(0x0109_3f04 + 4 * i, 0x1111_0000 + i);
            e.mem.set_u32(0x0110_1004 + 4 * i, 0x2222_0000 + i);
        }
        // Gate: 0 not allowed, 1 no environment, 2 an environment answering 0, 3 one answering 3.
        let gate = case.word(1);
        e.mem.set_u8(0x011f_7134, u8::from(gate != 0));
        e.mem.set_u32(0x011f_7140, 8);
        let environment = PAGE + 0x1400;
        e.mem.set_u32(environment, VTABLE);
        if gate >= 2 {
            e.mem.set_u32(MANAGER + 0x10, environment);
        }
        e.mem.set_u32(ANSWERS + 0x84, if gate == 3 { 3 } else { 0 });
        e.register(STUBS + 0x2c, |e, a| {
            if a[0] == PAGE + 0x1400 {
                return ret(e.mem.u32(ANSWERS + 0x84));
            }
            e.mem.set_u32(a[3], REGION);
            e.mem.set_u32(a[4], 0x80);
            ret(e.mem.u32(ANSWERS + 0x2c))
        });
        e.mem.set_u32(SOUND, VTABLE);
        e.mem.set_u32(SOUND + 8, case.word(0));
        e.mem.set_u32(SOUND + 0x198, DEVICE);
        e.mem.set_u32(SOUND + 0x19c, BUFFER);
        e.mem.set_u32(SOUND + 0x154, 5);
        e.mem.set_u32(SOUND + 0x1dc, case.word(6));
        e.mem.set_u32(SOUND + 0x1ac, 0x40);
        e.mem.set_u32(ANSWERS + 0x88, case.word(2));
        e.mem.set_u32(
            ANSWERS + 0x8c,
            if case.word(3) != 0 { SECOND_BUFFER } else { 0 },
        );
        e.mem.set_u32(ANSWERS + 0x90, case.word(4));
        e.mem.set_u32(ANSWERS + 0x2c, case.word(5));
        e.mem.set_u32(PAGE + 0x1300, VTABLE);
        // CreateSoundBuffer (slot 0xc) hands out `PAGE + 0x1300`; QueryInterface (slot 0) the
        // second buffer or nothing; GetObjectInPath (slot 0x5c) the effect.
        e.register(STUBS + 0xc, |e, a| {
            e.mem.set_u32(a[2], PAGE + 0x1300);
            ret(e.mem.u32(ANSWERS + 0x88))
        });
        e.register(STUBS, |e, a| {
            let object = e.mem.u32(ANSWERS + 0x8c);
            e.mem.set_u32(a[2], object);
            ret(0)
        });
        e.register(STUBS + 0x14, |_, _| ret(0));
        e.register(STUBS + 0x54, |_, _| ret(0));
        e.register(STUBS + 0x5c, |e, a| {
            e.mem.set_u32(a[4], PAGE + 0x1300);
            ret(e.mem.u32(ANSWERS + 0x90))
        });
        vec![SOUND]
    })
    .run()
    .assert_same();
}

/// A WinMM file handle.
const WAVE_FILE: u32 = 0x77;

/// A WinMM stand-in. `ANSWERS + 0xa0` says how many opens fail before one succeeds; `+0xa8` which
/// step fails (1 no `RIFF`, 2 no `fmt `, 3 a short `fmt `, 4 not PCM, 5 no `smpl`, 6 the
/// advance); `+0xac` the channels; `+0xb0` the data size. The buffer hands out 16 bytes of
/// [`DATA`] at a time.
fn winmm(e: &mut Engine) {
    e.register(0x00fd_f318, |e, _| {
        let left = e.mem.u32(ANSWERS + 0xa0);
        if left == 0 {
            return ret(WAVE_FILE);
        }
        e.mem.set_u32(ANSWERS + 0xa0, left - 1);
        ret(0)
    });
    e.register(0x00fd_f31c, |e, a| {
        let fail = e.mem.u32(ANSWERS + 0xa8);
        let id = e.mem.u32(a[1]);
        let missing = match (a[2], id) {
            (0, _) => fail == 1,
            (_, 0x2074_6d66) => fail == 2,
            (_, 0x6c70_6d73) => fail == 5,
            _ => false,
        };
        if missing {
            return ret(0x109);
        }
        let size = match id {
            0x2074_6d66 if fail == 3 => 0xe,
            0x2074_6d66 => 0x10,
            0x6174_6164 => e.mem.u32(ANSWERS + 0xb0),
            _ => 0x3c,
        };
        e.mem.set_u32(a[1] + 4, size);
        ret(0)
    });
    e.register(0x00fd_f320, |_, _| ret(0x1234_5601));
    e.register(0x00fd_f324, |e, a| {
        if a[2] == 0x10 {
            let channels = e.mem.u32(ANSWERS + 0xac);
            let tag = if e.mem.u32(ANSWERS + 0xa8) == 4 { 2 } else { 1 };
            e.mem.set_u16(a[1], tag);
            e.mem.set_u16(a[1] + 2, channels as u16);
            e.mem.set_u32(a[1] + 4, 22050);
            e.mem.set_u32(a[1] + 8, 22050 * 2 * channels);
            e.mem.set_u16(a[1] + 0xc, 2 * channels as u16);
            e.mem.set_u16(a[1] + 0xe, 16);
        } else {
            for i in 0..a[2] {
                e.mem.set_u8(a[1] + i, 0x40 + i as u8);
            }
        }
        ret(a[2])
    });
    e.register(0x00fd_f328, |_, _| ret(0));
    e.register(0x00fd_f32c, |e, a| {
        e.mem.set_u32(a[1] + 0x1c, DATA);
        e.mem.set_u32(a[1] + 0x20, DATA);
        ret(0)
    });
    e.register(0x00fd_f330, |e, a| {
        if e.mem.u32(ANSWERS + 0xa8) == 6 {
            return ret(0x10c);
        }
        e.mem.set_u32(a[1] + 0x1c, DATA);
        e.mem.set_u32(a[1] + 0x20, DATA + 0x10);
        ret(0)
    });
}

#[test]
fn game_sound_00aeb270() {
    Diff::new(entry!(0x00aeb270, game_sound::sound::open(Ptr) -> u32))
        .family(&game_sound::GAME_SOUND)
        .inputs(&[
            Input::Of(&[
                0,
                1,
                4,
                0x10,
                0x0200_0000,
                0x0800_0000,
                0x0010_0000,
                0x0400_1002,
            ]),
            Input::Of(&[0, 1, 99]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
            Input::Of(&[1, 2]),
            Input::Flag,
            Input::Of(&[0x30, 0x2000]),
        ])
        .setup(|e, case| {
            construction(e);
            volume_constants(e);
            e.mem.set_u64(0x0101_8a90, f64::from(0.2f32).to_bits());
            reader_callees(e, 1, 0, 0);
            winmm(e);
            e.map(0x0109_3000, 0x1000);
            e.map(0x0110_0000, 0x2000);
            for i in 0..4 {
                e.mem.set_u32(0x0109_3f04 + 4 * i, 0x1111_0000 + i);
                e.mem.set_u32(0x0110_0fe4 + 4 * i, 0x3333_0000 + i);
            }
            for (at, text) in [
                (0x010a_3d20u32, &b"Data\\Sound\\silent.wav"[..]),
                (0x010a_3d3c, b"Data\\Sound\\voice.wav"),
                (0x010a_3d68, b"Data\\Sound\\radio.wav"),
            ] {
                e.mem.set_cstr(at, text);
            }
            e.mem.set_u32(ANSWERS + 0xa0, case.word(1));
            e.mem.set_u32(ANSWERS + 0xa8, case.word(2));
            e.mem.set_u32(ANSWERS + 0xac, case.word(3));
            e.mem.set_u32(ANSWERS + 0xb0, case.word(5));
            e.mem.set_u32(MANAGER + 0x60, case.word(4));
            e.mem.set_u32(SOUND, VTABLE);
            e.mem.set_u32(SOUND + 8, case.word(0));
            e.mem.set_u32(SOUND + 0x198, DEVICE);
            e.mem.set_u32(SOUND + 0x1b4, PAGE + 0x7a00);
            e.mem.set_cstr(SOUND + 0x36, b"Data\\Sound\\fx\\a.mp3");
            e.map(0x0400_0000, 0x0002_0000);
            e.mem.set_u32(ANSWERS + 0x5c, 0);
            e.register(0x00aa_3e40, |e, _| {
                let n = e.mem.u32(ANSWERS + 0x5c);
                e.mem.set_u32(ANSWERS + 0x5c, n + 1);
                ret(if n == 0 && e.mem.u32(SOUND + 8) & 0x0050_3804 != 0 {
                    PAGE + 0x4000
                } else {
                    0x0400_0000
                })
            });
            e.register(0x00aa_4060, |_, _| ret(0));
            e.register(0x00ae_9c50, |_, a| ret(a[1] + 0x10));
            e.register(0x00ae_9d50, |_, _| ret(0));
            e.register(0x005b_5e40, |_, _| ret(0));
            vec![SOUND]
        })
        .run()
        .assert_same();
}

#[test]
fn game_sound_00aec530() {
    Diff::new(entry!(0x00aec530, game_sound::sound::prepare(Ptr) -> bool))
        .family(&game_sound::GAME_SOUND)
        .inputs(&[
            Input::Of(&[
                0,
                2,
                0x10,
                0x0200_0000,
                0x0200_0002,
                0x0008_0000,
                0x0008_0012,
            ]),
            Input::Flag,
            Input::Flag,
            Input::Of(&[0, 0x8878_00b4, 0x8000_4005]),
            Input::Of(&[1, 2]),
            Input::Flag,
            Input::Flag,
            Input::Of(&[0x20, 0x200]),
            Input::Of(&[0x10, 0x20]),
            Input::Of(&[0, 0x8000_4005]),
        ])
        // A made buffer whose `IDirectSoundBuffer8` comes back null is locked anyway: the exe
        // reads the vtable at 0.
        .expect_stops(|case| {
            case.word(1) != 0 && case.word(2) != 0 && case.word(3) == 0 && case.word(5) != 0
        })
        .setup(|e, case| {
            world(e);
            teardown(e);
            sound_constants(e);
            e.map(0x0103_0000, 0x1000);
            e.map(0x0110_0000, 0x2000);
            e.mem.set_u32(0x010a_3dc8, 2.5f32.to_bits());
            e.mem.set_u32(0x0101_6970, f32::MAX.to_bits());
            e.mem.set_u32(0x011f_7158, 0.75f32.to_bits());
            e.mem.set_u32(0x0103_0020, 0.25f32.to_bits());
            e.mem.set_u32(0x010a_3dc4, (-3.0f32).to_bits());
            for i in 0..4 {
                e.mem.set_u32(0x0110_0ff4 + 4 * i, 0x4444_0000 + i);
            }
            e.mem.set_u32(SOUND, VTABLE);
            e.mem.set_u32(SOUND + 8, case.word(0));
            if case.word(1) != 0 {
                e.mem.set_u32(SOUND + 0x198, DEVICE);
            }
            if case.word(2) != 0 {
                e.mem.set_u32(SOUND + 0x1c8, DATA);
            }
            // A buffer from before (a sound without data keeps it; a new one replaces it).
            e.mem.set_u32(SOUND + 0x19c, BUFFER);
            let format = PAGE + 0x7a00;
            e.mem.set_u32(SOUND + 0x1b4, format);
            e.mem.set_u16(format + 2, case.word(4) as u16);
            e.mem.set_u32(format + 8, 0x60);
            e.mem.set_u16(format + 0xe, 16);
            e.mem.set_u32(SOUND + 0x14, case.word(7));
            e.mem.set_u32(SOUND + 0x1dc, 0x100);
            e.mem.set_u32(SOUND + 0x1a8, 0x2b0);
            e.mem.set_u32(SOUND + 0x174, case.word(8));
            e.mem.set_u32(SOUND + 0x178, 0x60);
            e.mem.set_u32(SOUND + 0x24, 0.5f32.to_bits());
            e.mem.set_u32(ANSWERS + 0x60, case.word(0) & 2);
            e.mem.set_u32(ANSWERS + 0x88, case.word(3));
            e.mem
                .set_u32(ANSWERS + 0x8c, if case.word(5) != 0 { 0 } else { BUFFER });
            e.mem.set_u32(
                ANSWERS + 0x2c,
                if case.word(6) != 0 { 0x8000_4005 } else { 0 },
            );
            e.mem.set_u32(ANSWERS + 0x90, case.word(9));
            e.register(0x00ae_9cf0, |e, _| ret(e.mem.u32(ANSWERS + 0x60)));
            e.register(0x00ae_9d10, |_, _| ret(0));
            e.register(STUBS + 0xc, |e, a| {
                if a[0] != DEVICE {
                    return ret(0);
                }
                e.mem.set_u32(a[2], PAGE + 0x1300);
                ret(e.mem.u32(ANSWERS + 0x88))
            });
            e.mem.set_u32(PAGE + 0x1300, VTABLE);
            e.register(STUBS, |e, a| {
                let object = if a[1] == 0x0110_0f94 {
                    e.mem.u32(ANSWERS + 0x8c)
                } else {
                    SECOND_BUFFER
                };
                e.mem.set_u32(a[2], object);
                ret(0)
            });
            for slot in [0x3cu32, 0x44, 0x54] {
                e.register(STUBS + slot, |_, _| ret(0));
            }
            e.register(STUBS + 0x5c, |e, a| {
                e.mem.set_u32(a[4], PAGE + 0x1300);
                ret(e.mem.u32(ANSWERS + 0x90))
            });
            e.mem.set_u32(ANSWERS + 0x5c, 0);
            e.map(0x0400_0000, 0x0001_0000);
            e.register(0x00aa_3e40, |e, _| {
                let n = e.mem.u32(ANSWERS + 0x5c);
                e.mem.set_u32(ANSWERS + 0x5c, n + 1);
                ret(0x0400_0000 + 0x1000 * n)
            });
            e.register(0x00ae_9c50, |_, a| ret(a[1]));
            e.register(0x00ae_9de0, |_, _| ret(1));
            e.register(0x005b_5e40, |_, _| ret(0));
            vec![SOUND]
        })
        .run()
        .assert_same();
}

#[test]
fn game_sound_00aee580() {
    Diff::new(entry!(
        0x00aee580,
        game_sound::sound::update(Ptr, u32) -> u8
    ))
    .family(&game_sound::GAME_SOUND)
    .inputs(&[
        Input::Of(&[0x0200_0000, 0x0400_0000, 0x0100_0000, 0]),
        Input::Flag,
        Input::Of(&[1, 2, 4, 5, 6]),
        Input::Of(&[0x10, 0x30, 0x08]),
        Input::Flag,
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 56, 1000, 2100, 5000]),
    ])
    .setup(|e, case| {
        world(e);
        sound_constants(e);
        volume_callees(e);
        e.map(0x0102_9000, 0x1000);
        e.mem.set_u64(0x0102_90f8, f64::from(1.1f32).to_bits());
        e.mem.set_u32(SOUND, VTABLE);
        e.mem.set_u32(SOUND + 8, case.word(0));
        e.mem.set_u32(
            SOUND + 0x10,
            if case.word(5) & 2 != 0 { 0x10_0000 } else { 0 },
        );
        e.mem.set_u32(SOUND + 0x19c, BUFFER);
        e.mem.set_u32(SOUND + 0x198, DEVICE);
        e.mem.set_u32(SOUND + 0x1dc, 0x80);
        e.mem.set_u32(SOUND + 0x14, 2000);
        e.mem.set_u32(SOUND + 0x15c, 0);
        let stream = PAGE + 0x7200;
        e.mem.set_u32(SOUND + 0x228, stream);
        let (intro, middle, tail) = if case.word(4) != 0 {
            (0x100, 0x18, 0x400)
        } else {
            (0x20, 0x40, 0x30)
        };
        for (word, value) in [
            (0, case.word(2)),
            (4, 0x8),
            (8, intro),
            (0xc, middle),
            (0x10, tail),
            (0x14, 0x10),
            (0x18, DATA),
            (0x1c, DATA + 0x10),
            (0x20, DATA + 0x20),
        ] {
            e.mem.set_u32(stream + word, value);
        }
        e.mem.set_u32(MANAGER + 0x1c, case.word(5) & 1);
        e.mem.set_u32(MANAGER + 0x14, case.word(6));
        e.mem.set_u32(ANSWERS + 0xc0, case.word(1));
        e.mem.set_u32(ANSWERS + 0xc4, case.word(1));
        e.mem.set_u32(ANSWERS + 0xc8, case.word(3));
        e.mem.set_u32(ANSWERS + 0xcc, 44100);
        answers(e, 0, 0);
        e.register(STUBS + 4, |e, _| ret(e.mem.u32(ANSWERS + 0xc0)));
        e.register(STUBS + 0x24, |e, a| {
            let status = e.mem.u32(ANSWERS + 0xc4);
            e.mem.set_u32(a[1], status);
            ret(0)
        });
        e.register(STUBS + 0x10, |e, a| {
            let cursor = e.mem.u32(ANSWERS + 0xc8);
            e.mem.set_u32(a[1], cursor);
            if a[2] != 0 {
                e.mem.set_u32(a[2], cursor + 0x20);
            }
            ret(0)
        });
        e.register(STUBS + 0x14, |e, a| {
            let average = e.mem.u32(ANSWERS + 0xcc);
            e.mem.set_u32(a[1] + 8, average);
            ret(0)
        });
        for slot in [0x30u32, 0x38, 0x40] {
            e.register(STUBS + slot, |_, _| ret(0));
        }
        vec![SOUND, 0]
    })
    .run()
    .assert_same();
}

/// The sound `Copy` copies from.
const ORIGINAL: u32 = 0x0500_0000;

#[test]
fn game_sound_00af0630() {
    Diff::new(entry!(0x00af0630, game_sound::sound::copy(Ptr, Ptr, u32)))
        .family(&game_sound::GAME_SOUND)
        .inputs(&[
            Input::Of(&[0, 1, 2, 4, 0x12, 0x0200_0002]),
            Input::Flag,
            Input::Flag,
            Input::Of(&[1, 2]),
            Input::Of(&[0, 0x8878_00b4, 0x8000_4005]),
            Input::Of(&[0, 1, 2]),
            Input::Flag,
            Input::Flag,
            Input::Of(&[22050, 11025, 30000]),
            Input::Of(&[100, 400]),
            Input::Of(&[0, 0x100, 1]),
        ])
        .setup(|e, case| {
            world(e);
            sound_constants(e);
            e.map(0x010a_4000, 0x1000);
            e.map(0x0109_3000, 0x1000);
            e.map(0x0110_0000, 0x2000);
            for i in 0..4 {
                e.mem.set_u32(0x0109_3f04 + 4 * i, 0x1111_0000 + i);
                e.mem.set_u32(0x0110_0fe4 + 4 * i, 0x3333_0000 + i);
            }
            e.mem.set_cstr(0x010a_40f0, b"too small");
            e.map(ORIGINAL, 0x1000);
            e.mem.set_u32(ORIGINAL, VTABLE);
            e.mem.set_u32(
                ORIGINAL + 8,
                if case.word(7) != 0 { 0x0200_0000 } else { 0 },
            );
            if case.word(1) != 0 {
                e.mem.set_u32(ORIGINAL + 0x1c8, DATA);
            }
            if case.word(2) != 0 {
                e.mem.set_u32(ORIGINAL + 0x19c, BUFFER);
            }
            e.mem.set_u32(ORIGINAL + 0x198, DEVICE);
            e.mem.set_u32(ORIGINAL + 0x148, 0x123);
            e.mem.set_u32(ORIGINAL + 0x1dc, 0x80);
            e.mem.set_u32(ORIGINAL + 0x1ac, 0x60);
            e.mem.set_u16(ORIGINAL + 0x34, 22050);
            e.mem.set_u16(ORIGINAL + 0x15a, case.word(8) as u16);
            let stream = ORIGINAL + 0x800;
            e.mem.set_u32(ORIGINAL + 0x228, stream);
            for (word, value) in [
                (8, 0x20),
                (0xc, 0x30),
                (0x10, 0x10),
                (0x18, DATA),
                (0x1c, DATA + 0x20),
                (0x20, DATA + 0x30),
            ] {
                e.mem.set_u32(stream + word, value);
            }
            e.mem.set_u32(SOUND, VTABLE);
            e.mem.set_u32(SOUND + 8, case.word(0));
            e.mem.set_u32(SOUND + 0x14, case.word(9));
            e.mem.set_u32(SOUND + 0x10, 0x77);
            e.mem.set_u32(SOUND + 0x1b4, PAGE + 0x7a00);
            e.mem.set_u32(MANAGER + 0x60, 1);
            e.mem.set_u32(ANSWERS + 0x88, case.word(4));
            e.mem.set_u32(
                ANSWERS + 0x8c,
                if case.word(6) != 0 { 0 } else { SECOND_BUFFER },
            );
            e.mem.set_u32(ANSWERS + 0xac, case.word(3));
            e.mem.set_u32(
                ANSWERS + 0xd0,
                if case.word(5) == 1 { 0x8000_4005 } else { 0 },
            );
            e.mem.set_u32(
                ANSWERS + 0xd4,
                if case.word(5) == 2 { 0x8000_4005 } else { 0 },
            );
            e.mem.set_u32(PAGE + 0x1300, VTABLE);
            e.register(STUBS + 0x14, |e, a| {
                let channels = e.mem.u32(ANSWERS + 0xac);
                e.mem.set_u16(a[1], 1);
                e.mem.set_u16(a[1] + 2, channels as u16);
                e.mem.set_u32(a[1] + 4, 44100);
                e.mem.set_u32(a[1] + 8, 44100 * 2 * channels);
                e.mem.set_u16(a[1] + 0xe, 16);
                ret(0)
            });
            e.register(STUBS + 0xc, |e, a| {
                e.mem.set_u32(a[2], PAGE + 0x1300);
                ret(e.mem.u32(ANSWERS + 0x88))
            });
            e.register(STUBS + 0x2c, |e, a| {
                e.mem.set_u32(a[3], REGION);
                e.mem.set_u32(a[4], 0x60);
                let answer = if a[0] == PAGE + 0x1300 { 0xd0 } else { 0xd4 };
                ret(e.mem.u32(ANSWERS + answer))
            });
            e.register(STUBS, |e, a| {
                let object = if a[1] == 0x0110_0f94 {
                    e.mem.u32(ANSWERS + 0x8c)
                } else {
                    DEVICE
                };
                e.mem.set_u32(a[2], object);
                ret(0)
            });
            for slot in [0x28u32, 0x44] {
                e.register(STUBS + slot, |_, _| ret(0));
            }
            e.register(0x00ec_65a6, |e, a| {
                let s = e.mem.cstr(a[2]);
                e.mem.set_cstr(a[0], &s);
                ret(0)
            });
            e.mem.set_u32(ANSWERS + 0x5c, 0);
            e.map(0x0400_0000, 0x0001_0000);
            e.register(0x00aa_3e40, |e, _| {
                let n = e.mem.u32(ANSWERS + 0x5c);
                e.mem.set_u32(ANSWERS + 0x5c, n + 1);
                ret(0x0400_0000 + 0x1000 * n)
            });
            e.register(0x00ae_97a0, |_, _| ret(0));
            e.register(0x00ae_9c50, |_, a| ret(a[1]));
            e.register(0x005b_5e40, |_, _| ret(0));
            vec![SOUND, ORIGINAL, case.word(10)]
        })
        .run()
        .assert_same();
}
