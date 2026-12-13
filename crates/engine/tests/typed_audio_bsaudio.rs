//! The differential tests of the `BSAudio` functions of the audio family
//! (`engine_typed::audio::bsaudio`) against their translations from
//! `crates/engine-bs/src/units/bsaudio/bsaudio.rs`. Each test builds the manager page, the
//! statics and the objects it needs in the engine's memory and stubs the game functions
//! outside the family.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::audio;
use engine_typed::audio::bsaudio::BSAudio;

/// `BSAudioManager::QInstance` and `BSAudioManager::VolumeChanged`, the two manager entries the
/// file reaches.
const MANAGER_INSTANCE: u32 = 0x00ad_9060;
const MANAGER_VOLUME_CHANGED: u32 = 0x00ad_c160;

/// The manager object the singleton getter answers.
const MANAGER: u32 = 0x0020_0000;

/// The pages of the statics the file reads: the default listener point, the enable and
/// multi-thread settings (`011f426c`, `011f6da0`, `011f6e00`).
const STATIC_PAGES: &[u32] = &[0x011f_4000, 0x011f_6000];

/// The audio instance's TLS context word, and the value the SEH-framed methods put there.
const AUDIO_TLS_CONTEXT: u32 = 0x2b4;
const AUDIO_CONTEXT_VALUE: u32 = 0xb;

/// The `bAudioEnabled` setting and the multi-thread setting.
const AUDIO_ENABLED_SETTING: u32 = 0x011f_6da0;
const MULTITHREAD_SETTING: u32 = 0x011f_6e00;
/// The default listener point.
const DEFAULT_LISTENER_POSITION: u32 = 0x011f_426c;

/// A stand-in for a virtual slot.
const VIRTUAL_RETURN: u32 = 0x00ff_2000;

/// Every external callee the file calls, each with a no-op by default.
const PLAIN: &[u32] = &[
    0x00ad_c160, // volume changed
    0x00ae_a150, // synchronization timer init
    0x00ad_9f30, // start audio thread
    0x00ad_a0f0, // suspend audio thread
    0x00ad_9870, // manager shutdown
    0x00ad_a020, // resume audio thread
    0x00ae_5870, // sound handle by numeric id
    0x00ae_5a50, // sound handle by filename
    0x00ae_5680, // sound handle by name
    0x00ad_8b60, // sound set position
    0x00ad_8830, // sound play
    0x00ad_a1d0, // manager update
    0x00ad_a300, // manager hour and weather
    0x00ad_ef80, // listener position
    0x00ad_eff0, // listener underwater
    0x00ae5ff0,  // debug string
    0x00add570,  // precache name
    0x00add630,  // precache numeric
    0x00add6f0,  // precache filename
    0x00ae6bf0,  // cache size setter
    0x00ae6c60,  // cache size getter
    0x00ae6ca0,  // manager byte setter
    0x00ae6cf0,  // manager byte getter
    0x00adca20,  // mute type
    0x00adcaa0,  // manager type action
    0x00adcd00,  // kill all of type
    0x00adcb20,  // pause type
    0x00adcc10,  // unpause type
    0x00adb690,  // stop moving sounds
    0x00ad_b1a0, // dialogue command
];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// The audio family's members this file's typed code reaches through `typed_call!`: the manager
/// functions are doubled here, so no family is named and they go by address; their direct branch
/// runs in the family's own tests.
const BY_ADDRESS: &[u32] = &[0x00ad_8540, 0x00ad_87d0];

/// The comparison's common part: the manager functions stay doubles, and the two `typed_call!`s
/// into the audio family go by address.
trait Doubled {
    fn doubled(self) -> Diff;
}

impl Doubled for Diff {
    fn doubled(self) -> Diff {
        self.goes_by_address(BY_ADDRESS)
    }
}

/// The manager page and the statics' pages, and the external callees as no-ops; the singleton
/// getter answers [`MANAGER`].
fn world(e: &mut Engine) {
    e.map(MANAGER, 0x200);
    for &page in STATIC_PAGES {
        e.map(page, 0x1000);
    }
    for &address in PLAIN {
        e.register(address, |_, _| Ret::default());
    }
    e.register(MANAGER_INSTANCE, |_, _| MANAGER.into_ret());
}

/// A bit of a case word as the byte a flag field takes.
fn bit(word: u32, index: u32) -> u8 {
    u8::from(word & (1 << index) != 0)
}

/// The audio TLS context word, set as the SEH-framed methods set it.
fn set_context(e: &mut Engine, value: u32) {
    let at = e.tls() + AUDIO_TLS_CONTEXT;
    e.mem.set_u32(at, value);
}

#[test]
fn bsaudio_0070bbc0() {
    Diff::new(entry!(
        0x0070bbc0,
        audio::bsaudio::bs_audio_un_pause_all_of_type(Ptr<BSAudio>)
    ))
    .doubled()
    .setup(|e, _| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        vec![audio.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7020() {
    Diff::new(entry!(
        0x00ad7020,
        audio::bsaudio::bs_audio_init(Ptr<BSAudio>, u32)
    ))
    .doubled()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        let n = c.word(0);
        e.set_global(AUDIO_ENABLED_SETTING, bit(n, 0));
        e.set(audio, BSAudio::bMultiThread, bit(n, 1));
        e.set(audio, BSAudio::bAudioEnabled, 1);
        e.set(audio, BSAudio::bInitialized, 1);
        set_context(e, 0x1234_5678);
        // The timer init runs inside the TLS context, not before it.
        e.register_double(0x00ae_a150, |e, _| {
            let at = e.tls() + AUDIO_TLS_CONTEXT;
            assert_eq!(e.mem.u32(at), AUDIO_CONTEXT_VALUE);
            Ret::default()
        });
        vec![audio.addr(), 0xdead_beef]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7150() {
    Diff::new(entry!(
        0x00ad7150,
        audio::bsaudio::bs_audio_shutdown(Ptr<BSAudio>)
    ))
    .doubled()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        let n = c.word(0);
        e.set(audio, BSAudio::bAudioEnabled, bit(n, 0));
        e.set(audio, BSAudio::bMultiThread, bit(n, 1));
        e.set(audio, BSAudio::bInitialized, 1);
        set_context(e, 0x1234_5678);
        // The suspend call can touch the field; the translation clears it after it.
        let at = audio.addr();
        e.register_double(0x00ad_a0f0, move |e, _| {
            e.mem.set_u8(at + 0x05, 2);
            Ret::default()
        });
        vec![audio.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7230() {
    Diff::new(entry!(
        0x00ad7230,
        audio::bsaudio::bs_audio_set_multi_threaded(Ptr<BSAudio>, u8)
    ))
    .doubled()
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
    ])])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        let n = c.word(0);
        e.set(audio, BSAudio::bAudioEnabled, bit(n, 0));
        e.set_global(MULTITHREAD_SETTING, bit(n, 1));
        e.set(audio, BSAudio::bMultiThread, bit(n, 3));
        set_context(e, 0x1234_5678);
        // Both thread transitions can touch the field; the translation stores `enabled` after.
        let at = audio.addr();
        for address in [0x00ad_9f30u32, 0x00ad_a020] {
            e.register_double(address, move |e, _| {
                e.mem.set_u8(at + 0x06, 0x7f);
                Ret::default()
            });
        }
        vec![audio.addr(), u32::from(bit(n, 2))]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad73b0() {
    Diff::new(entry!(
        0x00ad73b0,
        audio::bsaudio::bs_audio_get_sound_handle_by_numeric_id(Ptr<BSAudio>, Ptr, u32, u32) -> Ptr
    ))
    .doubled()
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        let result = e.mem.alloc(12);
        e.register_double(0x00ae_5870, |e, a| {
            e.mem.set_u32(a[1], 0x11);
            e.mem.set_u8(a[1] + 4, 0x22);
            e.mem.set_u32(a[1] + 8, 0x33);
            Ret::default()
        });
        set_context(e, 0x1234_5678);
        vec![audio.addr(), result, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7480() {
    Diff::new(entry!(
        0x00ad7480,
        audio::bsaudio::bs_audio_get_sound_handle_by_filename(
            Ptr<BSAudio>,
            Ptr,
            Ptr,
            u32,
            u32,
        ) -> Ptr
    ))
    .doubled()
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        let result = e.mem.alloc(12);
        let filename = e.mem.alloc(0x20);
        e.register_double(0x00ae_5a50, |e, a| {
            e.mem.set_u8(a[1] + 4, 0x44);
            Ret::default()
        });
        set_context(e, 0x1234_5678);
        vec![audio.addr(), result, filename, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7550() {
    Diff::new(entry!(
        0x00ad7550,
        audio::bsaudio::bs_audio_get_sound_handle_by_name(Ptr<BSAudio>, Ptr, Ptr, u32) -> Ptr
    ))
    .doubled()
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        let result = e.mem.alloc(12);
        let name = e.mem.alloc(0x20);
        e.register_double(0x00ae_5680, |e, a| {
            e.mem.set_u8(a[1] + 4, 0x66);
            Ret::default()
        });
        set_context(e, 0x1234_5678);
        vec![audio.addr(), result, name, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7620() {
    Diff::new(entry!(
        0x00ad7620,
        audio::bsaudio::bs_audio_spawn_sound_reference(
            Ptr<BSAudio>,
            Ptr,
            u32,
            u32,
            f32,
            f32,
            f32,
            u32,
        ) -> Ptr
    ))
    .doubled()
    .inputs(&[Input::F32, Input::F32, Input::F32])
    .local_at(0x00ae_5870, 1, 12)
    .local_at(0x00ad_8b60, 0, 12)
    .local_at(0x00ad_8830, 0, 12)
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        let output = e.mem.alloc(12);
        for offset in 0..12 {
            e.mem.set_u8(output + offset, 0xa0 + offset as u8);
        }
        e.register_double(0x00ae_5870, |e, a| {
            e.mem.set_u32(a[1], 0x11);
            e.mem.set_u8(a[1] + 4, 0x22);
            e.mem.set_u8(a[1] + 5, 0x99);
            e.mem.set_u32(a[1] + 8, 0x33);
            Ret::default()
        });
        e.register_double(0x00ad_8b60, |e, a| {
            e.mem.set_u8(a[0] + 4, 0x44);
            Ret::default()
        });
        e.register_double(0x00ad_8830, |e, a| {
            e.mem.set_u32(a[0] + 8, 0x55);
            Ret::default()
        });
        set_context(e, 0x1234_5678);
        vec![
            audio.addr(),
            output,
            9,
            10,
            c.f32(0).to_bits(),
            c.f32(1).to_bits(),
            c.f32(2).to_bits(),
            99,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7740() {
    Diff::new(entry!(
        0x00ad7740,
        audio::bsaudio::fn_00ad7740(Ptr<BSAudio>, u8)
    ))
    .doubled()
    .inputs(&[Input::Of(&[0, 0x92, 0xff])])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        set_context(e, 0x1234_5678);
        vec![audio.addr(), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad77f0() {
    Diff::new(entry!(
        0x00ad77f0,
        audio::bsaudio::fn_00ad77f0(Ptr<BSAudio>, f32, u32)
    ))
    .doubled()
    .inputs(&[Input::F32, Input::Word])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        set_context(e, 0x1234_5678);
        vec![audio.addr(), c.f32(0).to_bits(), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad78b0() {
    Diff::new(entry!(
        0x00ad78b0,
        audio::bsaudio::bs_audio_position_listener(Ptr<BSAudio>, f32, f32, f32)
    ))
    .doubled()
    .inputs(&[Input::F32, Input::F32, Input::F32])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        vec![
            audio.addr(),
            c.f32(0).to_bits(),
            c.f32(1).to_bits(),
            c.f32(2).to_bits(),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad78e0() {
    Diff::new(entry!(
        0x00ad78e0,
        audio::bsaudio::fn_00ad78e0(Ptr<BSAudio>, Ptr) -> Ptr
    ))
    .doubled()
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        let result = e.mem.alloc(12);
        e.map(DEFAULT_LISTENER_POSITION, 12);
        for i in 0..3 {
            e.mem.set_u32(DEFAULT_LISTENER_POSITION + i * 4, i + 10);
        }
        if c.word(0) != 0 {
            let listener = e.mem.alloc(4);
            let vtable = e.mem.alloc(0x10);
            let point = e.mem.alloc(12);
            for i in 0..3 {
                e.mem.set_u32(point + i * 4, i + 20);
            }
            e.mem.set_u32(vtable + 0x0c, VIRTUAL_RETURN);
            e.mem.set_u32(listener, vtable);
            e.register_double(VIRTUAL_RETURN, move |_, _| ret(point));
            e.set(audio, BSAudio::pListener, listener);
        }
        vec![audio.addr(), result]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7940() {
    Diff::new(entry!(
        0x00ad7940,
        audio::bsaudio::bs_audio_orient_listener(Ptr<BSAudio>, f32, f32, f32, f32, f32, f32)
    ))
    .doubled()
    .inputs(&[
        Input::Flag,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
    ])
    .local_at(VIRTUAL_RETURN, 1, 24)
    .local_at(VIRTUAL_RETURN, 2, 12)
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        if c.word(0) != 0 {
            let listener = e.mem.alloc(4);
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0x14, VIRTUAL_RETURN);
            e.mem.set_u32(listener, vtable);
            e.register(VIRTUAL_RETURN, |_, _| Ret::default());
            e.set(audio, BSAudio::pListener, listener);
        }
        vec![
            audio.addr(),
            c.f32(1).to_bits(),
            c.f32(2).to_bits(),
            c.f32(3).to_bits(),
            c.f32(4).to_bits(),
            c.f32(5).to_bits(),
            c.f32(6).to_bits(),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7990() {
    Diff::new(entry!(
        0x00ad7990,
        audio::bsaudio::bs_audio_set_listener_underwater(Ptr<BSAudio>, u8)
    ))
    .doubled()
    .inputs(&[Input::Of(&[0, 0x80, 0xff])])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        vec![audio.addr(), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad79b0() {
    Diff::new(entry!(
        0x00ad79b0,
        audio::bsaudio::bs_audio_set_environment(Ptr<BSAudio>, u32)
    ))
    .doubled()
    .inputs(&[Input::Flag, Input::Word])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        if c.word(0) != 0 {
            let listener = e.mem.alloc(4);
            let vtable = e.mem.alloc(0x30);
            e.mem.set_u32(vtable + 0x28, VIRTUAL_RETURN);
            e.mem.set_u32(listener, vtable);
            e.register(VIRTUAL_RETURN, |_, _| Ret::default());
            e.set(audio, BSAudio::pListener, listener);
        }
        vec![audio.addr(), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad79f0() {
    Diff::new(entry!(
        0x00ad79f0,
        audio::bsaudio::fn_00ad79f0(Ptr<BSAudio>) -> f32
    ))
    .doubled()
    .setup(|e, _| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        e.mem.set_f32(MANAGER + 0x140, -1.25);
        vec![audio.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7a20() {
    Diff::new(entry!(
        0x00ad7a20,
        audio::bsaudio::fn_00ad7a20(Ptr<BSAudio>) -> f32
    ))
    .doubled()
    .setup(|e, _| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        e.mem.set_f32(MANAGER + 0x144, -1.25);
        vec![audio.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7a50() {
    Diff::new(entry!(
        0x00ad7a50,
        audio::bsaudio::fn_00ad7a50(Ptr<BSAudio>) -> f32
    ))
    .doubled()
    .setup(|e, _| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        e.mem.set_f32(MANAGER + 0x148, -1.25);
        vec![audio.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7a80() {
    Diff::new(entry!(
        0x00ad7a80,
        audio::bsaudio::fn_00ad7a80(Ptr<BSAudio>) -> f32
    ))
    .doubled()
    .setup(|e, _| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        e.mem.set_f32(MANAGER + 0x14c, -1.25);
        vec![audio.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7ab0() {
    Diff::new(entry!(
        0x00ad7ab0,
        audio::bsaudio::fn_00ad7ab0(Ptr<BSAudio>) -> f32
    ))
    .doubled()
    .setup(|e, _| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        e.mem.set_f32(MANAGER + 0x150, -1.25);
        vec![audio.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7ae0() {
    Diff::new(entry!(
        0x00ad7ae0,
        audio::bsaudio::bs_audio_get_radio_volume(Ptr<BSAudio>) -> f32
    ))
    .doubled()
    .setup(|e, _| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        e.mem.set_f32(MANAGER + 0x154, -1.25);
        vec![audio.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7b10() {
    Diff::new(entry!(
        0x00ad7b10,
        audio::bsaudio::fn_00ad7b10(Ptr<BSAudio>, f32)
    ))
    .doubled()
    .inputs(&[Input::F32])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        e.mem.set_f32(MANAGER + 0x140, 0.5);
        vec![audio.addr(), c.f32(0).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7b40() {
    Diff::new(entry!(
        0x00ad7b40,
        audio::bsaudio::fn_00ad7b40(Ptr<BSAudio>, f32)
    ))
    .doubled()
    .inputs(&[Input::F32])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        e.mem.set_f32(MANAGER + 0x144, 0.5);
        vec![audio.addr(), c.f32(0).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7b70() {
    Diff::new(entry!(
        0x00ad7b70,
        audio::bsaudio::fn_00ad7b70(Ptr<BSAudio>, f32)
    ))
    .doubled()
    .inputs(&[Input::F32])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        e.mem.set_f32(MANAGER + 0x148, 0.5);
        vec![audio.addr(), c.f32(0).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7ba0() {
    Diff::new(entry!(
        0x00ad7ba0,
        audio::bsaudio::fn_00ad7ba0(Ptr<BSAudio>, f32)
    ))
    .doubled()
    .inputs(&[Input::F32])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        e.mem.set_f32(MANAGER + 0x14c, 0.5);
        vec![audio.addr(), c.f32(0).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7bd0() {
    Diff::new(entry!(
        0x00ad7bd0,
        audio::bsaudio::fn_00ad7bd0(Ptr<BSAudio>, f32)
    ))
    .doubled()
    .inputs(&[Input::F32])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        e.mem.set_f32(MANAGER + 0x150, 0.5);
        vec![audio.addr(), c.f32(0).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7c00() {
    Diff::new(entry!(
        0x00ad7c00,
        audio::bsaudio::bs_audio_set_radio_volume(Ptr<BSAudio>, f32)
    ))
    .doubled()
    .inputs(&[Input::F32])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        e.mem.set_f32(MANAGER + 0x154, 0.5);
        vec![audio.addr(), c.f32(0).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7c30() {
    Diff::new(entry!(
        0x00ad7c30,
        audio::bsaudio::fn_00ad7c30(Ptr<BSAudio>)
    ))
    .doubled()
    .setup(|e, _| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        vec![audio.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7c50() {
    Diff::new(entry!(
        0x00ad7c50,
        audio::bsaudio::fn_00ad7c50(Ptr<BSAudio>) -> u8
    ))
    .doubled()
    .setup(|e, _| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        e.mem.set_u8(MANAGER + 0x175, 0x80);
        vec![audio.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7c80() {
    Diff::new(entry!(
        0x00ad7c80,
        audio::bsaudio::fn_00ad7c80(Ptr<BSAudio>) -> f32
    ))
    .doubled()
    .setup(|e, _| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        e.mem.set_f32(MANAGER + 0x158, -1.25);
        vec![audio.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7cb0() {
    Diff::new(entry!(
        0x00ad7cb0,
        audio::bsaudio::fn_00ad7cb0(Ptr<BSAudio>) -> f32
    ))
    .doubled()
    .setup(|e, _| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        e.mem.set_f32(MANAGER + 0x15c, -1.25);
        vec![audio.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7ce0() {
    Diff::new(entry!(
        0x00ad7ce0,
        audio::bsaudio::fn_00ad7ce0(Ptr<BSAudio>) -> f32
    ))
    .doubled()
    .setup(|e, _| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        e.mem.set_f32(MANAGER + 0x160, -1.25);
        vec![audio.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7d10() {
    Diff::new(entry!(
        0x00ad7d10,
        audio::bsaudio::fn_00ad7d10(Ptr<BSAudio>) -> f32
    ))
    .doubled()
    .setup(|e, _| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        e.mem.set_f32(MANAGER + 0x164, -1.25);
        vec![audio.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7d40() {
    Diff::new(entry!(
        0x00ad7d40,
        audio::bsaudio::fn_00ad7d40(Ptr<BSAudio>) -> f32
    ))
    .doubled()
    .setup(|e, _| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        e.mem.set_f32(MANAGER + 0x168, -1.25);
        vec![audio.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7d70() {
    Diff::new(entry!(
        0x00ad7d70,
        audio::bsaudio::fn_00ad7d70(Ptr<BSAudio>) -> f32
    ))
    .doubled()
    .setup(|e, _| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        e.mem.set_f32(MANAGER + 0x16c, -1.25);
        vec![audio.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7da0() {
    Diff::new(entry!(
        0x00ad7da0,
        audio::bsaudio::bs_audio_set_master_secondary_volume(Ptr<BSAudio>, f32)
    ))
    .doubled()
    .inputs(&[Input::F32])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        e.mem.set_f32(MANAGER + 0x158, 0.5);
        vec![audio.addr(), c.f32(0).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7dd0() {
    Diff::new(entry!(
        0x00ad7dd0,
        audio::bsaudio::fn_00ad7dd0(Ptr<BSAudio>, f32)
    ))
    .doubled()
    .inputs(&[Input::F32])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        e.mem.set_f32(MANAGER + 0x15c, 0.5);
        vec![audio.addr(), c.f32(0).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7e00() {
    Diff::new(entry!(
        0x00ad7e00,
        audio::bsaudio::fn_00ad7e00(Ptr<BSAudio>, f32)
    ))
    .doubled()
    .inputs(&[Input::F32])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        e.mem.set_f32(MANAGER + 0x160, 0.5);
        vec![audio.addr(), c.f32(0).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7e30() {
    Diff::new(entry!(
        0x00ad7e30,
        audio::bsaudio::fn_00ad7e30(Ptr<BSAudio>, f32)
    ))
    .doubled()
    .inputs(&[Input::F32])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        e.mem.set_f32(MANAGER + 0x164, 0.5);
        vec![audio.addr(), c.f32(0).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7e60() {
    Diff::new(entry!(
        0x00ad7e60,
        audio::bsaudio::fn_00ad7e60(Ptr<BSAudio>, f32)
    ))
    .doubled()
    .inputs(&[Input::F32])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        e.mem.set_f32(MANAGER + 0x168, 0.5);
        vec![audio.addr(), c.f32(0).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7e90() {
    Diff::new(entry!(
        0x00ad7e90,
        audio::bsaudio::fn_00ad7e90(Ptr<BSAudio>, f32)
    ))
    .doubled()
    .inputs(&[Input::F32])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        e.mem.set_f32(MANAGER + 0x16c, 0.5);
        vec![audio.addr(), c.f32(0).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7ec0() {
    Diff::new(entry!(
        0x00ad7ec0,
        audio::bsaudio::fn_00ad7ec0(Ptr<BSAudio>)
    ))
    .doubled()
    .setup(|e, _| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        for offset in (0x140..=0x174).step_by(4) {
            e.mem.set_u32(MANAGER + offset, 0xaabb_ccdd);
        }
        vec![audio.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7ee0() {
    Diff::new(entry!(
        0x00ad7ee0,
        audio::bsaudio::bs_audio_get_debug_string(Ptr<BSAudio>, u32) -> Ptr
    ))
    .doubled()
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        e.register_double(0x00ae5ff0, move |_, a| ret(a[1].wrapping_add(0x1000)));
        set_context(e, 0x1234_5678);
        vec![audio.addr(), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad7fa0() {
    Diff::new(entry!(
        0x00ad7fa0,
        audio::bsaudio::bs_audio_precache(Ptr<BSAudio>, Ptr, u32)
    ))
    .doubled()
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        let name = e.mem.alloc(0x20);
        set_context(e, 0x1234_5678);
        vec![audio.addr(), name, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad8050() {
    Diff::new(entry!(
        0x00ad8050,
        audio::bsaudio::bs_audio_precache_ov2(Ptr<BSAudio>, u32, u32)
    ))
    .doubled()
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        set_context(e, 0x1234_5678);
        vec![audio.addr(), c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad8100() {
    Diff::new(entry!(
        0x00ad8100,
        audio::bsaudio::bs_audio_precache_ov3(Ptr<BSAudio>, Ptr, u32, u32)
    ))
    .doubled()
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        let filename = e.mem.alloc(0x20);
        set_context(e, 0x1234_5678);
        vec![audio.addr(), filename, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad81c0() {
    Diff::new(entry!(
        0x00ad81c0,
        audio::bsaudio::bs_audio_set_audio_cache_size_in_k(Ptr<BSAudio>, u32)
    ))
    .doubled()
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        set_context(e, 0x1234_5678);
        vec![audio.addr(), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad8270() {
    Diff::new(entry!(
        0x00ad8270,
        audio::bsaudio::fn_00ad8270(Ptr<BSAudio>) -> u32
    ))
    .doubled()
    .setup(|e, _| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        e.register(0x00ae6c60, |_, _| ret(0xfeed_be80));
        set_context(e, 0x1234_5678);
        vec![audio.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad8320() {
    Diff::new(entry!(
        0x00ad8320,
        audio::bsaudio::fn_00ad8320(Ptr<BSAudio>, u8)
    ))
    .doubled()
    .inputs(&[Input::Of(&[0, 0x80, 0xff])])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        set_context(e, 0x1234_5678);
        vec![audio.addr(), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad83d0() {
    Diff::new(entry!(
        0x00ad83d0,
        audio::bsaudio::fn_00ad83d0(Ptr<BSAudio>) -> u8
    ))
    .doubled()
    .setup(|e, _| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        e.register(0x00ae6cf0, |_, _| ret(0x1234_5680));
        set_context(e, 0x1234_5678);
        vec![audio.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad8480() {
    Diff::new(entry!(
        0x00ad8480,
        audio::bsaudio::bs_audio_mute_type(Ptr<BSAudio>, u32, u32, u32)
    ))
    .doubled()
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        vec![audio.addr(), c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad84b0() {
    Diff::new(entry!(
        0x00ad84b0,
        audio::bsaudio::fn_00ad84b0(Ptr<BSAudio>, u32, u32)
    ))
    .doubled()
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        vec![audio.addr(), c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad84e0() {
    Diff::new(entry!(
        0x00ad84e0,
        audio::bsaudio::bs_audio_kill_all_of_type(Ptr<BSAudio>, u32, u32)
    ))
    .doubled()
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        vec![audio.addr(), c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad8510() {
    Diff::new(entry!(
        0x00ad8510,
        audio::bsaudio::fn_00ad8510(Ptr<BSAudio>, u32, u8)
    ))
    .doubled()
    .inputs(&[Input::Word, Input::Of(&[0, 0x80, 0xff])])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        vec![audio.addr(), c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad8540() {
    Diff::new(entry!(
        0x00ad8540,
        audio::bsaudio::fn_00ad8540(Ptr<BSAudio>, u32, u8)
    ))
    .doubled()
    .inputs(&[Input::Word, Input::Of(&[0, 0x80, 0xff])])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        vec![audio.addr(), c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad8570() {
    Diff::new(entry!(
        0x00ad8570,
        audio::bsaudio::bs_audio_stop_moving_sounds(Ptr<BSAudio>, u32, f32, u32)
    ))
    .doubled()
    .inputs(&[Input::Word, Input::F32, Input::Word])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        vec![audio.addr(), c.word(0), c.f32(1).to_bits(), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad85a0() {
    Diff::new(entry!(
        0x00ad85a0,
        audio::bsaudio::bs_audio_enter_dialogue(Ptr<BSAudio>)
    ))
    .doubled()
    .setup(|e, _| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        for (offset, bits) in [(0, 0x8000_0000u32), (4, 0x7fc1_2345), (8, 0x4321_1234)] {
            e.set_global(DEFAULT_LISTENER_POSITION + offset, bits);
        }
        // The point is captured before the manager is asked, so the manager changes it.
        e.register_double(MANAGER_INSTANCE, |e, _| {
            e.set_global(DEFAULT_LISTENER_POSITION, 0x1111_2222u32);
            e.set_global(DEFAULT_LISTENER_POSITION + 4, 0x3333_4444u32);
            e.set_global(DEFAULT_LISTENER_POSITION + 8, 0x5555_6666u32);
            MANAGER.into_ret()
        });
        set_context(e, 0x37);
        vec![audio.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad8650() {
    Diff::new(entry!(
        0x00ad8650,
        audio::bsaudio::bs_audio_exit_dialogue(Ptr<BSAudio>)
    ))
    .doubled()
    .setup(|e, _| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        for (offset, bits) in [(0, 0x8000_0000u32), (4, 0x7fc1_2345), (8, 0x4321_1234)] {
            e.set_global(DEFAULT_LISTENER_POSITION + offset, bits);
        }
        e.register_double(MANAGER_INSTANCE, |e, _| {
            e.set_global(DEFAULT_LISTENER_POSITION, 0x1111_2222u32);
            e.set_global(DEFAULT_LISTENER_POSITION + 4, 0x3333_4444u32);
            e.set_global(DEFAULT_LISTENER_POSITION + 8, 0x5555_6666u32);
            MANAGER.into_ret()
        });
        set_context(e, 0x37);
        vec![audio.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad8700() {
    Diff::new(entry!(
        0x00ad8700,
        audio::bsaudio::fn_00ad8700(Ptr<BSAudio>)
    ))
    .doubled()
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        e.set(audio, BSAudio::synchTimerFlags, 0x8765_4321);
        if c.word(0) != 0 {
            let at = audio.addr();
            e.mem.set_u32(at + 0x30, VIRTUAL_RETURN);
            e.register_double(VIRTUAL_RETURN, move |e, _| {
                e.mem.set_u32(at + 0x1c, 0x1111_2222);
                Ret::default()
            });
        }
        vec![audio.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad8740() {
    Diff::new(entry!(
        0x00ad8740,
        audio::bsaudio::fn_00ad8740(Ptr<BSAudio>)
    ))
    .doubled()
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world(e);
        let audio = e.new_object::<BSAudio>();
        e.set(audio, BSAudio::synchTimerFlags, 0x8765_4321);
        if c.word(0) != 0 {
            let at = audio.addr();
            e.mem.set_u32(at + 0x34, VIRTUAL_RETURN);
            e.register_double(VIRTUAL_RETURN, move |e, _| {
                e.mem.set_u32(at + 0x1c, 0x1111_2222);
                Ret::default()
            });
        }
        vec![audio.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad8780() {
    Diff::new(entry!(
        0x00ad8780,
        audio::bsaudio::bs_audio_end_all_sounds_of_type(Ptr<BSAudio>, u32)
    ))
    .doubled()
    .inputs(&[Input::Word])
    .setup(|e, c| {
        let audio = e.new_object::<BSAudio>();
        vec![audio.addr(), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn bsaudio_00ad87d0() {
    Diff::new(entry!(0x00ad87d0, audio::bsaudio::fn_00ad87d0(Ptr)))
        .doubled()
        .setup(|e, _| {
            world(e);
            e.register_double(MANAGER_VOLUME_CHANGED, |_, a| {
                assert_eq!(a, &[MANAGER]);
                Ret::default()
            });
            for offset in (0x140..=0x174).step_by(4) {
                e.mem.set_u32(MANAGER + offset, 0xaabb_ccdd);
            }
            vec![MANAGER]
        })
        .run()
        .assert_same();
}
