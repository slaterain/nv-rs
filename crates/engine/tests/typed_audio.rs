//! The differential test of the typed functions of the audio family (`engine_typed::audio`)
//! against their translations: the critical section, the channel statics' clear/pause/query
//! setters, the channel word readers and the thread array's release.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::audio;

/// The statics page the channels and the lock live in.
const STATICS: u32 = 0x011d_d000;
/// `FalloutAudioMedia::CriticalSection`.
const CRITICAL_SECTION: u32 = 0x011d_d3d8;
/// The threads array and its count word.
const THREADS: u32 = 0x011d_d1f4;
/// The channel statics the tests write.
const A_ID: u32 = 0x011d_d334;
const A_KIND: u32 = 0x011d_d314;
const A_FLAGS: u32 = 0x011d_d310;
const A_DURATION: u32 = 0x011d_d320;
const B_ID: u32 = 0x011d_d368;
const B_KIND: u32 = 0x011d_d348;
const B_FLAGS: u32 = 0x011d_d311;
const NEXT_CHANNEL: u32 = 0x011d_d36c;
/// The vtable slot address of the threads' stand-in.
const VT_FN: u32 = 0x00ff_2000;
/// Next media ID.
const NEXT_MEDIA_ID: u32 = 0x011a_163c;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn log(e: &mut Engine, tag: u32, word: u32) {
    let n = e.mem.u32(0x0300_0000 + 4);
    let at = 0x0300_0000 + 8 + n * 8;
    e.mem.set_u32(at, tag);
    e.mem.set_u32(at + 4, word);
    e.mem.set_u32(0x0300_0000 + 4, n + 1);
}

/// The statics page, the lock's stand-ins and the string copy.
fn world(e: &mut Engine) {
    e.map(STATICS, 0x1000);
    e.map(0x0300_0000, 0x1000);
    e.map(0x0101_a000, 0x1000);
    e.mem.set_cstr(0x0101_a6c0, b"NONE");
    e.register(0x0045_38a0, |e, a| {
        assert_eq!(a, &[CRITICAL_SECTION, 0]);
        log(e, 0x38a0, a[0]);
        Ret::default()
    });
    e.register(0x0045_38c0, |e, a| {
        assert_eq!(a, &[CRITICAL_SECTION]);
        log(e, 0x38c0, a[0]);
        Ret::default()
    });
    e.register(0x0040_6d30, |e, a| {
        let s = e.mem.cstr(a[2]);
        e.mem.set_cstr(a[0], &s);
        ret(a[0])
    });
}

#[test]
fn audio_00830470() {
    Diff::new(entry!(0x00830470, audio::media::fn_00830470()))
        .family(&audio::AUDIO)
        .setup(|e, _| {
            world(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn audio_00830490() {
    Diff::new(entry!(0x00830490, audio::media::fn_00830490()))
        .family(&audio::AUDIO)
        .setup(|e, _| {
            world(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn audio_0082fa30() {
    Diff::new(entry!(
        0x0082fa30,
        audio::media::fallout_audio_media_media_clear()
    ))
    .family(&audio::AUDIO)
    .setup(|e, _| {
        world(e);
        e.mem.set_u32(0x011d_d0f0, 0x4141_4141);
        e.mem.set_u32(A_FLAGS, 0xffff_ffff);
        e.mem.set_u32(A_ID, 0x1234);
        e.mem.set_u32(B_FLAGS, 0xffff_ffff);
        e.mem.set_u32(NEXT_CHANNEL, 3);
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn audio_008304a0() {
    Diff::new(entry!(
        0x008304a0,
        audio::media::fallout_audio_media_media_close()
    ))
    .family(&audio::AUDIO)
    .setup(|e, _| {
        world(e);
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn audio_008304c0() {
    Diff::new(entry!(0x008304c0, audio::media::fn_008304c0()))
        .family(&audio::AUDIO)
        .setup(|e, _| {
            world(e);
            e.mem.set_u32(A_FLAGS, 0xffff_ffff);
            e.mem.set_u32(B_FLAGS, 0xffff_ffff);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn audio_008305e0() {
    Diff::new(entry!(
        0x008305e0,
        audio::media::fallout_audio_media_media_pause()
    ))
    .family(&audio::AUDIO)
    .setup(|e, _| {
        world(e);
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn audio_00830610() {
    Diff::new(entry!(
        0x00830610,
        audio::media::fallout_audio_media_media_un_pause()
    ))
    .family(&audio::AUDIO)
    .setup(|e, _| {
        world(e);
        e.mem.set_u32(A_FLAGS, 0xffff_ffff);
        e.mem.set_u32(B_FLAGS, 0xffff_ffff);
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn audio_00830640() {
    Diff::new(entry!(0x00830640, audio::media::fn_00830640()))
        .family(&audio::AUDIO)
        .setup(|e, _| {
            world(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn audio_00830660() {
    Diff::new(entry!(0x00830660, audio::media::fn_00830660()))
        .family(&audio::AUDIO)
        .setup(|e, _| {
            world(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn audio_00830750() {
    Diff::new(entry!(
        0x00830750,
        audio::media::fallout_audio_media_media_is_playing(i32, bool) -> bool
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Of(&[0, 2, 6, 7]), Input::Flag])
    .setup(|e, c| {
        world(e);
        let kind = c.word(0);
        e.mem.set_u32(A_ID, c.word(1));
        e.mem.set_u32(A_KIND, kind);
        e.mem
            .set_u32(A_FLAGS, if c.word(1) & 1 != 0 { 8 } else { 0 });
        e.mem.set_u32(B_ID, if c.word(1) & 1 != 0 { 0 } else { 5 });
        e.mem.set_u32(B_KIND, kind);
        e.mem.set_u32(B_FLAGS, 2);
        vec![kind, c.word(1) & 1]
    })
    .run()
    .assert_same();
}

#[test]
fn audio_008308c0() {
    Diff::new(entry!(0x008308c0, audio::media::fn_008308c0(i32) -> u32))
        .family(&audio::AUDIO)
        .inputs(&[Input::Of(&[0, 3])])
        .setup(|e, c| {
            world(e);
            let kind = c.word(0);
            e.mem.set_u32(A_ID, 7);
            e.mem.set_u32(A_KIND, kind);
            e.mem.set_u32(A_DURATION, 0x1234);
            e.mem.set_u32(B_ID, 9);
            e.mem.set_u32(B_KIND, kind);
            e.mem.set_u32(NEXT_CHANNEL, 1);
            vec![kind]
        })
        .run()
        .assert_same();
}

#[test]
fn audio_00830970() {
    Diff::new(entry!(0x00830970, audio::media::fn_00830970(i32) -> u32))
        .family(&audio::AUDIO)
        .inputs(&[Input::Of(&[0, 3])])
        .setup(|e, c| {
            world(e);
            let kind = c.word(0);
            e.mem.set_u32(A_ID, 7);
            e.mem.set_u32(A_KIND, kind);
            e.mem.set_u32(B_ID, 9);
            e.mem.set_u32(B_KIND, kind);
            e.mem.set_u32(0x011d_d358, 0x5678);
            e.mem.set_u32(NEXT_CHANNEL, 0);
            vec![kind]
        })
        .run()
        .assert_same();
}

#[test]
fn audio_00830a20() {
    Diff::new(entry!(0x00830a20, audio::media::fn_00830a20(i32) -> u32))
        .family(&audio::AUDIO)
        .inputs(&[Input::Of(&[0, 3])])
        .setup(|e, c| {
            world(e);
            let kind = c.word(0);
            e.mem.set_u32(A_ID, 7);
            e.mem.set_u32(A_KIND, kind);
            e.mem.set_u32(0x011d_d31c, 0x9abc);
            e.mem.set_u32(0x011d_d350, 0xdef0);
            e.mem.set_u32(NEXT_CHANNEL, 1);
            vec![kind]
        })
        .run()
        .assert_same();
}

#[test]
fn audio_00830ad0() {
    Diff::new(entry!(0x00830ad0, audio::media::fn_00830ad0() -> bool))
        .family(&audio::AUDIO)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            world(e);
            let n = c.word(0);
            e.mem.set_u32(A_ID, if n & 1 != 0 { 1 } else { 0 });
            e.mem.set_u32(A_KIND, 7);
            e.mem.set_u32(B_ID, if n & 2 != 0 { 1 } else { 0 });
            e.mem.set_u32(B_KIND, if n & 2 != 0 { 7 } else { 2 });
            e.mem.set_u8(0x011d_d313, u8::from(n == 3));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn audio_0082f790() {
    Diff::new(entry!(0x0082f790, audio::media::fam_thread_wait(Ptr) -> u32))
        .family(&audio::AUDIO)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            world(e);
            e.register(0x00fd_f1c8, |e, a| {
                log(e, 0xf1c8, a[0]);
                log(e, 0xf1c9, a[1]);
                ret(0x102)
            });
            let thread = e.mem.alloc(0x4c);
            e.mem.set_u32(thread + 0x30, 0x55);
            vec![thread]
        })
        .run()
        .assert_same();
}

#[test]
fn audio_0082f9c0() {
    Diff::new(entry!(0x0082f9c0, audio::media::fn_0082f9c0()))
        .family(&audio::AUDIO)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            e.register(0x0040_1030, |e, a| {
                log(e, 0x1030, a[0]);
                Ret::default()
            });
            let threads = e.mem.alloc(0x100);
            e.mem.set_u32(threads - 4, c.word(0));
            let vt = e.mem.alloc(0x20);
            e.mem.set_u32(vt, VT_FN);
            e.register(VT_FN, |e, a| {
                log(e, 0xff, a[0]);
                Ret::default()
            });
            e.mem.set_u32(threads, vt);
            e.mem.set_u32(THREADS, threads);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn audio_00830050() {
    Diff::new(entry!(0x00830050, audio::media::fn_00830050(Ptr) -> bool))
        .family(&audio::AUDIO)
        .inputs(&[Input::F32])
        .setup(|e, c| {
            world(e);
            e.map(0x0101_2000, 0x1000);
            e.mem.set_f64(0x0101_2060, 0.0);
            let this = e.mem.alloc(0x30);
            e.mem.set_f32(this + 0x24, c.f32(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn audio_00830080() {
    Diff::new(entry!(0x00830080, audio::media::fn_00830080(Ptr) -> f32))
        .family(&audio::AUDIO)
        .inputs(&[Input::F32])
        .setup(|e, c| {
            world(e);
            e.map(0x0101_2000, 0x1000);
            e.mem.set_f64(0x0101_2060, 0.0);
            let this = e.mem.alloc(0x30);
            e.mem.set_f32(this + 0x24, c.f32(0));
            vec![this]
        })
        .run()
        .assert_same();
}

/// The thread's own stand-ins: start clears the Running bit, the rest log.
fn thread_world(e: &mut Engine) {
    e.register(0x0082_f760, |e, a| {
        log(e, 0xf760, a[0]);
        e.mem.set_u32(a[0] + 0x3c, 0);
        Ret::default()
    });
    for (address, tag) in [
        (0x00fd_f07cu32, 0xf07c),
        (0x00aa_63c0, 0x63c0),
        (0x0040_fca0, 0xfca0),
        (0x00ec_5fce, 0x5fce),
        (0x0040_1030, 0x1030),
    ] {
        e.register_double(address, move |e, a| {
            log(e, tag, a.first().copied().unwrap_or(0));
            Ret::default()
        });
    }
}

#[test]
fn audio_0082f6c0() {
    Diff::new(entry!(0x0082f6c0, audio::media::fn_0082f6c0(Ptr)))
        .family(&audio::AUDIO)
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, c| {
            world(e);
            thread_world(e);
            let thread = e.mem.alloc(0x4c);
            e.mem.set_u32(thread + 0x30, 0x55);
            e.mem.set_u32(thread + 0x3c, c.word(0));
            vec![thread]
        })
        .run()
        .assert_same();
}

#[test]
fn audio_0082f950() {
    Diff::new(entry!(
        0x0082f950,
        audio::media::fam_thread_vector_deleting_destructor(Ptr, u32) -> u32
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        thread_world(e);
        let block = e.mem.alloc(0x100);
        let thread = block + 4;
        e.mem.set_u32(block, 2);
        e.mem.set_u32(thread + 0x30, 0x55);
        e.mem.set_u32(thread + 0x3c, 0);
        vec![thread, c.word(0)]
    })
    .run()
    .assert_same();
}

/// The CRT double stand-in: the argument as a double, transformed.
fn crt_double(_e: &mut Engine, a: &[u32]) -> Ret {
    let x = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
    Ret {
        st0: x * 1.5 + 1.0,
        ..Ret::default()
    }
}

#[test]
fn audio_0082ffd0() {
    Diff::new(entry!(0x0082ffd0, audio::media::fn_0082ffd0(f32) -> f32))
        .family(&audio::AUDIO)
        .inputs(&[Input::F32])
        .setup(|e, c| {
            world(e);
            e.register(0x00ec_bc80, crt_double);
            vec![c.f32(0).to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn audio_0082fff0() {
    Diff::new(entry!(0x0082fff0, audio::media::fn_0082fff0(f32) -> f32))
        .family(&audio::AUDIO)
        .inputs(&[Input::F32])
        .setup(|e, c| {
            world(e);
            e.register(0x00ec_bc80, crt_double);
            vec![c.f32(0).to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn audio_00830010() {
    Diff::new(entry!(0x00830010, audio::media::fn_00830010(Ptr)))
        .family(&audio::AUDIO)
        .inputs(&[Input::F32, Input::Flag])
        .setup(|e, c| {
            world(e);
            e.map(0x0101_2000, 0x1000);
            e.mem.set_f64(0x0101_2060, 0.0);
            e.register(0x0059_1a40, |e, a| {
                log(e, 0x1a40, a[0]);
                ret(0x1234)
            });
            // The open is native now: let it stop right after the lock (type 6, open blocked).
            e.map(0x011d_c000, 0x1000);
            e.mem.set_u8(0x011d_cfa5, 1);
            let object = if c.word(1) != 0 {
                0
            } else {
                let o = e.mem.alloc(0x30);
                e.mem.set_f32(o + 0x24, c.f32(0));
                o
            };
            vec![object]
        })
        .run()
        .assert_same();
}

#[test]
fn audio_0082f830() {
    Diff::new(entry!(
        0x0082f830,
        audio::media::fallout_audio_media_startup()
    ))
    .family(&audio::AUDIO)
    .setup(|e, _| {
        world(e);
        e.register(0x0040_1000, |e, a| ret(e.mem.alloc(a[0].min(0x1000))));
        for (address, tag) in [
            (0x00ec_782fu32, 0x782f),
            (0x00aa_6430, 0x6430),
            (0x00aa_6560, 0x6560),
            (0x00aa_6550, 0x6550),
        ] {
            e.register_double(address, move |e, a| {
                for (i, w) in a.iter().enumerate() {
                    log(e, tag + i as u32, *w);
                }
                Ret::default()
            });
        }
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn audio_00830680() {
    Diff::new(entry!(0x00830680, audio::media::fn_00830680(u32, i32)))
        .family(&audio::AUDIO)
        .inputs(&[Input::Of(&[0, 2, 3]), Input::Word])
        .setup(|e, c| {
            world(e);
            e.register(0x0045_3a70, |_, _| ret(0x9000));
            e.register(0x0063_d040, |_, _| ret(0x1234));
            let kind = c.word(0);
            e.mem.set_u32(A_KIND, kind);
            e.mem.set_u32(B_KIND, if kind == 3 { 3 } else { 2 });
            e.mem
                .set_u32(A_FLAGS, if c.word(1) & 1 != 0 { 8 } else { 0 });
            e.mem.set_u32(B_FLAGS, 0);
            e.mem.set_u32(0x011d_d300, 0x3f80_0000);
            e.mem.set_u32(0x011d_d338, 0x4000_0000);
            vec![c.word(1), kind]
        })
        .run()
        .assert_same();
}

#[test]
fn audio_0082f7b0() {
    Diff::new(entry!(
        0x0082f7b0,
        audio::media::fam_thread_thread_proc(Ptr) -> u32
    ))
    .family(&audio::AUDIO)
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, c| {
        world(e);
        for (address, tag) in [
            (0x00fd_f1c8u32, 0xf1c8),
            (0x00c8_0130, 0x130),
            (0x00c8_0240, 0x240),
        ] {
            e.register_double(address, move |e, a| {
                log(e, tag, a.first().copied().unwrap_or(0));
                Ret::default()
            });
        }
        let thread = e.mem.alloc(0x4c);
        e.mem.set_u32(thread + 0x3c, c.word(0));
        vec![thread]
    })
    .run()
    .assert_same();
}

/// The stand-in for a callee that answers nothing.
fn slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0xee, a.first().copied().unwrap_or(0));
    Ret::default()
}

/// An object with a vtable whose `slots` are the stand-in.
fn object(e: &mut Engine, size: u32, slots: &[u32]) -> u32 {
    let vt = e.mem.alloc(0x20);
    for s in slots {
        e.mem.set_u32(vt + *s, VT_FN + *s);
        e.register(VT_FN + *s, slot);
    }
    let o = e.mem.alloc(size);
    e.mem.set_u32(o, vt);
    o
}

/// A C string block.
fn text(e: &mut Engine, s: &str) -> u32 {
    let p = e.mem.alloc(s.len() as u32 + 1);
    e.mem.set_cstr(p, s.as_bytes());
    p
}

#[test]
fn audio_0082f010() {
    Diff::new(entry!(0x0082f010, audio::media::fn_0082f010(Ptr, Ptr) -> Ptr))
        .family(&audio::AUDIO)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            world(e);
            for address in [0x0082_f240u32, 0x0044_fae0] {
                e.register(address, slot);
            }
            let file = object(e, 0x10, &[0]);
            let has_file = c.word(0);
            let usable = c.word(1);
            e.register_double(0x00af_df20, move |_, _| {
                if has_file != 0 { file } else { 0 }.into_ret()
            });
            e.register_double(0x0089_05f0, move |_, _| usable.into_ret());
            let name = text(e, "sound\\music.mp3");
            vec![e.mem.alloc(0x140), name]
        })
        .run()
        .assert_same();
}

fn st0(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

fn word_f64(a: &[u32], i: usize) -> f64 {
    f64::from_bits(u64::from(a[i]) | u64::from(a[i + 1]) << 32)
}

/// The float constants and the callees `0082fec0` reads.
fn volume_world(e: &mut Engine, base: f64, master: f64) {
    for (addr, v) in [
        (0x0101_2060, 0.0),
        (0x0107_3490, 2000.0),
        (0x0101_7a40, 100.0),
        (0x0102_d268, -10000.0),
        (0x0101_7b70, 1000.0),
        (0x0101_2070, 1.0),
        (0x0103_c7c8, 0.05f32 as f64),
        (0x0101_6408, 0.01f32 as f64),
        (0x0103_2980, 0.0001f32 as f64),
    ] {
        e.map(addr, 8);
        e.set_global(addr, v);
    }
    for (addr, v) in [
        (0x0107_cc20, -10000.0f32),
        (0x0101_7b78, 10.0f32),
        (0x0101_41cc, 0.0001f32),
        (0x0101_6410, 100.0f32),
    ] {
        e.map(addr, 4);
        e.set_global(addr, v);
    }
    e.map(0x011d_d084, 4);
    e.register(0x0045_3a70, |_, _| ret(0x9000));
    let level = e.mem.alloc(4);
    e.mem.set_f32(level, base as f32);
    e.register_double(0x0040_3e20, move |_, _| ret(level));
    e.register(0x00ec_bc80, |_, a| st0(word_f64(a, 0).log10()));
    e.register(0x004d_d130, |_, a| {
        let root = f32::from_bits(a[0]) as f64;
        let exponent = f32::from_bits(a[1]) as f64;
        st0(root.powf(exponent))
    });
    e.register_double(0x00ad_7ab0, move |_, _| st0(base));
    e.register_double(0x00ad_7ae0, move |_, _| st0(base));
    e.register_double(0x00ad_79f0, move |_, _| st0(master));
}

#[test]
fn audio_0082fec0() {
    Diff::new(entry!(0x0082fec0, audio::media::fn_0082fec0(i32, f32) -> f32))
        .family_with_doubles(&audio::AUDIO)
        .inputs(&[Input::Of(&[0, 7, 8]), Input::F32])
        .setup(|e, c| {
            world(e);
            volume_world(e, 0.5, 0.8);
            vec![c.word(0), c.f32(1).to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn audio_008304f0() {
    Diff::new(entry!(0x008304f0, audio::media::fn_008304f0()))
        .family_with_doubles(&audio::AUDIO)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            world(e);
            volume_world(e, 0.5, 0.8);
            e.mem.set_u32(NEXT_CHANNEL, c.word(0));
            e.mem.set_u32(A_KIND, 3);
            e.mem.set_u32(B_KIND, 7);
            e.mem.set_u32(A_FLAGS, 0x10);
            e.mem.set_f32(0x011d_d30c, 0.25);
            e.mem.set_f32(0x011d_d344, -0.5);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn audio_00831de0() {
    Diff::new(entry!(0x00831de0, audio::media::fn_00831de0(Ptr) -> bool))
        .family(&audio::AUDIO)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            let answer = c.word(0);
            e.register_double(0x0083_1e00, move |e, a| {
                log(e, 0x1e00, a[0]);
                ret(answer)
            });
            vec![e.mem.alloc(0x30)]
        })
        .run()
        .assert_same();
}

#[test]
fn audio_00831e20() {
    Diff::new(entry!(
        0x00831e20,
        audio::media::fn_00831e20(Ptr, Ptr, Ptr, Ptr) -> Ptr
    ))
    .family(&audio::AUDIO)
    .setup(|e, _| {
        world(e);
        for address in [0x009f_ddf0u32, 0x009f_9d30] {
            e.register_double(address, |e, a| {
                for (i, w) in a.iter().enumerate() {
                    log(e, 0x9d00 + i as u32, *w);
                }
                Ret::default()
            });
        }
        let this = e.mem.alloc(0x1e8);
        let stream = e.mem.alloc(0x138);
        let media_type = e.mem.alloc(0x20);
        let result = e.mem.alloc(4);
        vec![this, stream, media_type, result]
    })
    .run()
    .assert_same();
}

#[test]
fn audio_0082fb70() {
    Diff::new(entry!(0x0082fb70, audio::media::fn_0082fb70()))
        .family_with_doubles(&audio::AUDIO)
        .inputs(&[Input::Of(&[
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23,
            24, 25, 26, 27, 28, 29, 30, 31,
        ])])
        .setup(|e, c| {
            world(e);
            volume_world(e, 0.5, 0.8);
            let n = c.word(0);
            e.map(0x011d_ea3c, 4);
            e.map(0x011f_1958, 4);
            e.map(0x011d_cfb4, 4);
            e.register(0x00fd_f0d0, |e, a| {
                log(e, 0xf0d0, a[0]);
                Ret::default()
            });
            e.register(0x0063_d040, |_, _| ret(0x1234));
            // The player and the region objects, with the slots `0082fb70` calls.
            let player = e.mem.alloc(0x240);
            let player_vt = e.mem.alloc(0x240);
            e.mem.set_u32(player, player_vt);
            e.mem.set_u32(player_vt + 0x22c, VT_FN + 0x22c);
            let resume = n & 1024 != 0;
            e.register_double(VT_FN + 0x22c, move |_, _| ret(u32::from(resume)));
            let region = e.mem.alloc(0x40);
            let region_vt = e.mem.alloc(0x40);
            e.mem.set_u32(region, region_vt);
            for (slot, answer) in [(0x30u32, 0x7000u32), (0x34, 0x7100)] {
                e.mem.set_u32(region_vt + slot, VT_FN + slot);
                e.register_double(VT_FN + slot, move |_, _| ret(answer));
            }
            e.mem
                .set_u32(0x011d_ea3c, if n & 1 != 0 { 0 } else { player });
            e.mem
                .set_u32(0x011f_1958, if n & 2 != 0 { 0x5000 } else { 0 });
            e.mem
                .set_u32(0x011d_cfb4, if n & 4 != 0 { 0x6000 } else { 0 });
            e.mem
                .set_u32(0x011d_d380, if n & 8 != 0 { region } else { 0 });
            e.mem.set_u8(0x011d_d313, u8::from(n & 16 != 0));
            e.mem.set_u32(0x011d_d334, if n & 32 != 0 { 1 } else { 0 });
            e.mem.set_u32(0x011d_d314, if n & 32 != 0 { 6 } else { 2 });
            e.mem.set_u32(0x011d_d374, 1);
            e.register(0x0099_2d90, |_, _| ret(1));
            e.register_double(0x0070_27b0, move |_, _| ret(u32::from(n & 64 != 0)));
            e.register_double(0x0096_98a0, move |_, _| {
                ret(if n & 128 != 0 { 0x1234 } else { 0 })
            });
            e.register_double(0x0059_5600, move |_, _| ret(u32::from(n & 256 != 0)));
            e.register(0x0067_33e0, |_, _| ret(0x2345));
            e.register(0x0096_11e0, |_, _| ret(0x3456));
            e.register_double(0x004f_35b0, move |_, _| ret(region));
            e.register(0x0059_5cb0, slot);
            e.register_double(0x0059_7990, move |_, _| ret(u32::from(n & 512 != 0)));
            e.mem
                .set_u32(0x011d_d378, if n & 2048 != 0 { 0x8000 } else { 0 });
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn audio_008300c0() {
    Diff::new(entry!(
        0x008300c0,
        audio::media::fn_008300c0(i32, Ptr, u32, u8, u8, f32, u32)
    ))
    .family_with_doubles(&audio::AUDIO)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27, 28, 29, 30, 31,
    ])])
    .setup(|e, c| {
        world(e);
        volume_world(e, 0.5, 0.8);
        let n = c.word(0);
        let kind = [0i32, 8, 9, 4][(n & 3) as usize];
        let file_name = if n & 4 != 0 {
            text(e, "sound\\song.mp3")
        } else {
            0
        };
        let looping = u8::from(n & 8 != 0);
        let force = u8::from(n & 16 != 0);
        e.map(0x011d_cfa5, 4);
        e.map(NEXT_MEDIA_ID, 4);
        e.mem.set_u8(0x011d_cfa5, u8::from(n & 32 != 0));
        e.mem.set_u32(NEXT_CHANNEL, u32::from(n & 64 != 0));
        e.mem.set_u32(A_KIND, 5);
        e.mem.set_u32(B_KIND, 5);
        let threads = e.mem.alloc(0x100);
        e.mem.set_u32(THREADS, threads);
        e.register_double(0x00b0_0260, |e, a| {
            log(e, 0x260, a[0]);
            Ret::default()
        });
        e.register_double(0x00af_fc60, move |_, _| ret(u32::from(n & 128 != 0)));
        e.register_double(0x00af_f240, |e, a| {
            log(e, 0xf240, a[0]);
            Ret::default()
        });
        e.register_double(0x0082_f760, |e, a| {
            log(e, 0xf760, a[0]);
            log(e, 0xf761, a[1]);
            Ret::default()
        });
        vec![
            kind as u32,
            file_name,
            100,
            looping as u32,
            force as u32,
            0.5f32.to_bits(),
            7,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn audio_00830b30() {
    Diff::new(entry!(
        0x00830b30,
        audio::media::fallout_audio_media_thread_proc(Ptr) -> u32
    ))
    .family_with_doubles(&audio::AUDIO)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        world(e);
        volume_world(e, 0.5, 0.8);
        let n = c.word(0);
        e.map(0x011d_c000, 0x1000);
        e.map(0x0107_c000, 0x1000);
        e.register(0x0063_d040, |_, _| ret(0x1234));
        e.register(0x00fd_f1c8, |_, _| ret(0));
        e.register(0x005b_5e40, |e, a| {
            log(e, 0x5e40, a[0]);
            Ret::default()
        });
        e.register(0x0083_1e00, |_, _| ret(0));

        let id = 0x1234;
        let info = e.mem.alloc(8);
        e.mem.set_u32(info, id);
        e.mem.set_u32(info + 4, 0);
        e.mem.set_u32(A_ID, id);
        e.mem.set_u32(A_KIND, 2);
        e.mem.set_u8(A_FLAGS, if n == 0 { 1 } else { 0 });
        e.mem.set_f32(0x011d_d30c, 0.25);
        e.mem.set_u32(0x011d_d370, 5);

        let setting = e.mem.alloc(4);
        e.mem.set_u32(setting, 0x100);
        e.register_double(0x0043_d4d0, move |_, _| ret(setting));
        e.register(0x0064_7b70, |_, _| ret(1000));

        let stream = e.mem.alloc(0x138);
        let reader = e.mem.alloc(0x1e8);
        e.register_double(0x0040_1000, move |_, a| {
            ret(match a[0] {
                0x138 => stream,
                0x1e8 => reader,
                _ => 0,
            })
        });
        e.register_double(0x0040_4d30, move |_, _| ret(u32::from(n >= 2)));
        e.register(0x0082_f240, |_, _| Ret::default());
        e.register(0x0044_fae0, |_, _| Ret::default());
        e.register(0x00af_df20, |_, _| ret(0));
        e.register(0x009f_9c70, |_, _| Ret::default());
        e.register(0x009f_9c60, |_, _| Ret::default());
        e.register_double(0x0048_12f0, move |_, _| ret(u32::from(n >= 2)));
        e.register(0x009f_ddf0, |_, _| Ret::default());
        e.register(0x009f_9d30, |_, _| Ret::default());
        e.register(0x00fd_f458, |_, _| Ret::default());

        // The reader's vtables (written by its constructor) and the stream's.
        let vtable_slot = |e: &mut Engine, vt: u32, slot: u32, tag: u32| {
            e.mem.set_u32(vt + slot, VT_FN + tag);
            e.register_double(VT_FN + tag, move |e, a| {
                log(e, tag, a.first().copied().unwrap_or(0));
                Ret::default()
            });
        };
        vtable_slot(e, 0x0107_cd6c, 4, 0x104);
        vtable_slot(e, 0x0107_cd6c, 8, 0x108);
        vtable_slot(e, 0x0107_cdac, 0x1c, 0x11c);
        vtable_slot(e, 0x0107_cb4c, 0, 0x100);

        let graph = e.mem.alloc(0x20);
        let graph_vt = e.mem.alloc(0x20);
        e.mem.set_u32(graph, graph_vt);
        e.mem.set_u32(graph_vt + 8, VT_FN + 0x128);
        e.mem.set_u32(graph_vt + 0xc, VT_FN + 0x12c);
        e.register(VT_FN + 0x128, |_, _| Ret::default());
        e.register(VT_FN + 0x12c, |_, _| ret(0));
        let builder = e.mem.alloc(0x40);
        let builder_vt = e.mem.alloc(0x40);
        e.mem.set_u32(builder, builder_vt);
        e.mem.set_u32(builder_vt + 0x30, VT_FN + 0x130);
        e.register(VT_FN + 0x130, |_, _| ret(0));
        e.mem.set_u32(builder_vt + 8, VT_FN + 0x138);
        e.register(VT_FN + 0x138, |_, _| Ret::default());
        e.register_double(VT_FN + 0x140, |e, a| {
            if a.len() > 2 {
                e.mem.set_u32(a[2], 0);
            }
            Ret::default()
        });
        e.mem.set_u32(builder_vt, VT_FN + 0x140);
        e.mem.set_u32(graph_vt, VT_FN + 0x120);
        e.register_double(VT_FN + 0x120, move |e, a| {
            if a[1] == 0x0109_3b5c {
                e.mem.set_u32(a[2], builder);
            }
            Ret::default()
        });
        e.register_double(0x00fd_f46c, move |e, a| {
            e.mem.set_u32(a[4], graph);
            Ret::default()
        });
        vec![info]
    })
    .run()
    .assert_same();
}
