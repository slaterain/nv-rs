//! Compare every handle operation with the translation, including empty handles,
//! failed releases, assumed playback state, and synchronous callbacks.
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::bs_audio::{handle, BS_AUDIO};
use handle::Handle;

const CALLBACK: u32 = 0x00ff_2000;
const INPUTS: &[Input] = &[
    Input::Of(&[u32::MAX, 0, 77]),
    Input::Flag,
    Input::Of(&[1, 2]),
    Input::Flag,
];
fn fixture(method: u32, tail: &'static [u32]) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, c| {
        let h: Ptr<Handle> = e.new_object();
        e.set(h, Handle::id, c.word(0));
        e.set(h, Handle::assume_success, c.word(1) != 0);
        e.set(h, Handle::state, c.word(2));
        let result = c.word(3);
        e.mem.map(0x011f_6000, 4096);
        e.mem.set_u32(0x011f_6d98, 0x011f_6100);
        e.mem.set_u8(0x011f_6104, u8::from(result != 0));
        e.mem
            .set_u32(0x011f_6e08, if result == 0 { CALLBACK } else { 0 });
        e.register(CALLBACK, |_, _| Ret::default());
        e.register(0x00ad_9060, |_, _| Ret {
            eax: 0x0300_1234,
            ..Ret::default()
        });
        e.register_double(method, move |_, _| Ret {
            eax: result,
            st0: 0.625,
            ..Ret::default()
        });
        let mut words = args![h].to_vec();
        words.extend_from_slice(tail);
        words
    }
}

#[test]
fn play() {
    Diff::new(entry!(0x00ad_8830, handle::play(Ptr<Handle>, u8) -> bool))
        .family(&BS_AUDIO)
        .inputs(INPUTS)
        .setup(fixture(0x00ad_b3e0, &[0x3f80_00a1]))
        .run()
        .assert_same();
}

#[test]
fn play_after() {
    Diff::new(entry!(
        0x00ad_8870,
        handle::play_after(Ptr<Handle>, u32, u32) -> bool
    ))
    .family(&BS_AUDIO)
    .inputs(INPUTS)
    .setup(fixture(0x00ad_b4e0, &[0x3f80_00a1, 0xc000_00b2]))
    .run()
    .assert_same();
}

#[test]
fn pause() {
    Diff::new(entry!(0x00ad_88b0, handle::pause(Ptr<Handle>) -> bool))
        .family(&BS_AUDIO)
        .inputs(INPUTS)
        .setup(fixture(0x00ad_b590, &[]))
        .run()
        .assert_same();
}

#[test]
fn stop() {
    Diff::new(entry!(0x00ad_88f0, handle::stop(Ptr<Handle>) -> bool))
        .family(&BS_AUDIO)
        .inputs(INPUTS)
        .setup(fixture(0x00ad_b610, &[]))
        .run()
        .assert_same();
}

#[test]
fn is_playing() {
    Diff::new(entry!(0x00ad_8930, handle::is_playing(Ptr<Handle>) -> bool))
        .family(&BS_AUDIO)
        .inputs(INPUTS)
        .setup(fixture(0x00ad_c910, &[]))
        .run()
        .assert_same();
}

#[test]
fn fn_00ad8980() {
    Diff::new(entry!(0x00ad_8980, handle::fn_00ad8980(Ptr<Handle>) -> u32))
        .family(&BS_AUDIO)
        .inputs(INPUTS)
        .setup(fixture(0x00ad_c9a0, &[]))
        .run()
        .assert_same();
}

#[test]
fn set_static_attenuation() {
    Diff::new(entry!(
        0x00ad_89b0,
        handle::set_static_attenuation(Ptr<Handle>, u16) -> bool
    ))
    .family(&BS_AUDIO)
    .inputs(INPUTS)
    .setup(fixture(0x00ad_b720, &[0x3f80_00a1]))
    .run()
    .assert_same();
}

#[test]
fn set_volume() {
    Diff::new(entry!(
        0x00ad_89e0,
        handle::set_volume(Ptr<Handle>, f32) -> bool
    ))
    .family(&BS_AUDIO)
    .inputs(INPUTS)
    .setup(fixture(0x00ad_c0d0, &[0x3f80_00a1]))
    .run()
    .assert_same();
}

#[test]
fn get_volume() {
    Diff::new(entry!(0x00ad_8a20, handle::get_volume(Ptr<Handle>) -> f32))
        .family(&BS_AUDIO)
        .inputs(INPUTS)
        .setup(fixture(0x00ad_c8b0, &[]))
        .run()
        .assert_same();
}

#[test]
fn fn_00ad8a50() {
    Diff::new(entry!(
        0x00ad_8a50,
        handle::fn_00ad8a50(Ptr<Handle>, f32) -> bool
    ))
    .family(&BS_AUDIO)
    .inputs(INPUTS)
    .setup(fixture(0x00ad_b7c0, &[0x3f80_00a1]))
    .run()
    .assert_same();
}

#[test]
fn set_mod_frequency() {
    Diff::new(entry!(
        0x00ad_8a90,
        handle::set_mod_frequency(Ptr<Handle>, f32) -> bool
    ))
    .family(&BS_AUDIO)
    .inputs(INPUTS)
    .setup(fixture(0x00ad_b850, &[0x3f80_00a1]))
    .run()
    .assert_same();
}

#[test]
fn fn_00ad8ad0() {
    Diff::new(entry!(
        0x00ad_8ad0,
        handle::fn_00ad8ad0(Ptr<Handle>, u8) -> bool
    ))
    .family(&BS_AUDIO)
    .inputs(INPUTS)
    .setup(fixture(0x00ad_b8e0, &[0x3f80_00a1]))
    .run()
    .assert_same();
}

#[test]
fn fn_00ad8b00() {
    Diff::new(entry!(
        0x00ad_8b00,
        handle::fn_00ad8b00(Ptr<Handle>, u32) -> bool
    ))
    .family(&BS_AUDIO)
    .inputs(INPUTS)
    .setup(fixture(0x00ad_b960, &[0x3f80_00a1]))
    .run()
    .assert_same();
}

#[test]
fn get_duration() {
    Diff::new(entry!(
        0x00ad_8b30,
        handle::get_duration(Ptr<Handle>) -> u32
    ))
    .family(&BS_AUDIO)
    .inputs(INPUTS)
    .setup(fixture(0x00ad_c830, &[]))
    .run()
    .assert_same();
}

#[test]
fn set_position() {
    Diff::new(entry!(
        0x00ad_8b60,
        handle::set_position(Ptr<Handle>, f32, f32, f32) -> bool
    ))
    .family(&BS_AUDIO)
    .inputs(INPUTS)
    .setup(fixture(
        0x00ad_b970,
        &[0x3f80_00a1, 0xc000_00b2, 0x4050_00c3],
    ))
    .run()
    .assert_same();
}

#[test]
fn fn_00ad8ba0() {
    Diff::new(entry!(
        0x00ad_8ba0,
        handle::fn_00ad8ba0(Ptr<Handle>, f32, f32, f32) -> bool
    ))
    .family(&BS_AUDIO)
    .inputs(INPUTS)
    .setup(fixture(
        0x00ad_b9f0,
        &[0x3f80_00a1, 0xc000_00b2, 0x4050_00c3],
    ))
    .run()
    .assert_same();
}

#[test]
fn set_min_max() {
    Diff::new(entry!(
        0x00ad_8be0,
        handle::set_min_max(Ptr<Handle>, f32, f32)
    ))
    .family(&BS_AUDIO)
    .inputs(INPUTS)
    .setup(fixture(0x00ad_ba70, &[0x3f80_00a1, 0xc000_00b2]))
    .run()
    .assert_same();
}

#[test]
fn fn_00ad8c20() {
    Diff::new(entry!(
        0x00ad_8c20,
        handle::fn_00ad8c20(Ptr<Handle>, u16, u16, u16, u16, u16)
    ))
    .family(&BS_AUDIO)
    .inputs(INPUTS)
    .setup(fixture(
        0x00ad_bb30,
        &[0x3f80_00a1, 0xc000_00b2, 0x4050_00c3, 0x1234, 0xfedc],
    ))
    .run()
    .assert_same();
}

#[test]
fn fn_00ad8c70() {
    Diff::new(entry!(0x00ad_8c70, handle::fn_00ad8c70(Ptr<Handle>, u16)))
        .family(&BS_AUDIO)
        .inputs(INPUTS)
        .setup(fixture(0x00ad_bec0, &[0x3f80_00a1]))
        .run()
        .assert_same();
}

#[test]
fn fn_00ad8ca0() {
    Diff::new(entry!(
        0x00ad_8ca0,
        handle::fn_00ad8ca0(Ptr<Handle>, f32, f32, f32) -> bool
    ))
    .family(&BS_AUDIO)
    .inputs(INPUTS)
    .setup(fixture(
        0x00ad_bf40,
        &[0x3f80_00a1, 0xc000_00b2, 0x4050_00c3],
    ))
    .run()
    .assert_same();
}

#[test]
fn is_valid() {
    Diff::new(entry!(0x00ad_8ce0, handle::is_valid(Ptr<Handle>) -> bool))
        .family(&BS_AUDIO)
        .inputs(INPUTS)
        .setup(fixture(0x00ad_c7d0, &[]))
        .run()
        .assert_same();
}

#[test]
fn release() {
    Diff::new(entry!(0x00ad_8d10, handle::release(Ptr<Handle>) -> bool))
        .family(&BS_AUDIO)
        .inputs(INPUTS)
        .setup(fixture(0x00ad_bf50, &[]))
        .run()
        .assert_same();
}

#[test]
fn fn_00ad8d60() {
    Diff::new(entry!(
        0x00ad_8d60,
        handle::fn_00ad8d60(Ptr<Handle>, u32) -> bool
    ))
    .family(&BS_AUDIO)
    .inputs(INPUTS)
    .setup(fixture(0x00ad_c670, &[0x3f80_00a1]))
    .run()
    .assert_same();
}

#[test]
fn fade_out_and_release() {
    Diff::new(entry!(
        0x00ad_8da0,
        handle::fade_out_and_release(Ptr<Handle>, u32) -> bool
    ))
    .family(&BS_AUDIO)
    .inputs(INPUTS)
    .setup(fixture(0x00ad_c560, &[0x3f80_00a1]))
    .run()
    .assert_same();
}

#[test]
fn fade_out() {
    Diff::new(entry!(
        0x00ad_8de0,
        handle::fade_out(Ptr<Handle>, u32) -> bool
    ))
    .family(&BS_AUDIO)
    .inputs(INPUTS)
    .setup(fixture(0x00ad_c560, &[0x3f80_00a1]))
    .run()
    .assert_same();
}

#[test]
fn fn_00ad8e20() {
    Diff::new(entry!(
        0x00ad_8e20,
        handle::fn_00ad8e20(Ptr<Handle>, u8, u8)
    ))
    .family(&BS_AUDIO)
    .inputs(INPUTS)
    .setup(fixture(0x00ad_c4e0, &[0x3f80_00a1, 0xc000_00b2]))
    .run()
    .assert_same();
}

#[test]
fn set_completion_callback() {
    Diff::new(entry!(
        0x00ad_8e60,
        handle::set_completion_callback(Ptr<Handle>, u32, u32)
    ))
    .family(&BS_AUDIO)
    .inputs(INPUTS)
    .setup(fixture(0x00ad_bfd0, &[CALLBACK, 0xc000_00b2]))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ad_8e60,
        handle::set_completion_callback(Ptr<Handle>, u32, u32)
    ))
    .family(&BS_AUDIO)
    .inputs(INPUTS)
    .setup(fixture(0x00ad_bfd0, &[0, 0xc000_00b2]))
    .run()
    .assert_same();
}

#[test]
fn fn_00ad8ec0() {
    Diff::new(entry!(
        0x00ad_8ec0,
        handle::fn_00ad8ec0(Ptr<Handle>, u32, u32)
    ))
    .family(&BS_AUDIO)
    .inputs(INPUTS)
    .setup(fixture(0x00ad_c050, &[CALLBACK, 0xc000_00b2]))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ad_8ec0,
        handle::fn_00ad8ec0(Ptr<Handle>, u32, u32)
    ))
    .family(&BS_AUDIO)
    .inputs(INPUTS)
    .setup(fixture(0x00ad_c050, &[0, 0xc000_00b2]))
    .run()
    .assert_same();
}

#[test]
fn set_object_to_follow() {
    Diff::new(entry!(
        0x00ad_8f20,
        handle::set_object_to_follow(Ptr<Handle>, u32)
    ))
    .family(&BS_AUDIO)
    .inputs(INPUTS)
    .setup(fixture(0x00ad_c1e0, &[CALLBACK]))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ad_8f20,
        handle::set_object_to_follow(Ptr<Handle>, u32)
    ))
    .family(&BS_AUDIO)
    .inputs(INPUTS)
    .setup(fixture(0x00ad_c1e0, &[0]))
    .run()
    .assert_same();
}

#[test]
fn fn_00ad8f70() {
    Diff::new(entry!(0x00ad_8f70, handle::fn_00ad8f70(Ptr<Handle>, u32)))
        .family(&BS_AUDIO)
        .inputs(INPUTS)
        .setup(fixture(0x00ad_c260, &[0x3f80_00a1]))
        .run()
        .assert_same();
}

#[test]
fn fn_00ad8fa0() {
    Diff::new(entry!(0x00ad_8fa0, handle::fn_00ad8fa0(Ptr<Handle>, u8)))
        .family(&BS_AUDIO)
        .inputs(INPUTS)
        .setup(fixture(0x00ad_c2e0, &[0x3f80_00a1]))
        .run()
        .assert_same();
}

#[test]
fn set_synch_start_time() {
    Diff::new(entry!(
        0x00ad_8fd0,
        handle::set_synch_start_time(Ptr<Handle>, u32)
    ))
    .family(&BS_AUDIO)
    .inputs(INPUTS)
    .setup(fixture(0x00ad_c360, &[0x3f80_00a1]))
    .run()
    .assert_same();
}

#[test]
fn fn_00ad9000() {
    Diff::new(entry!(0x00ad_9000, handle::fn_00ad9000(Ptr<Handle>)))
        .family(&BS_AUDIO)
        .inputs(INPUTS)
        .setup(fixture(0x00ad_c3e0, &[]))
        .run()
        .assert_same();
}

#[test]
fn set_priority() {
    Diff::new(entry!(0x00ad_9030, handle::set_priority(Ptr<Handle>, u32)))
        .family(&BS_AUDIO)
        .inputs(INPUTS)
        .setup(fixture(0x00ad_c460, &[0x3f80_00a1]))
        .run()
        .assert_same();
}

#[test]
fn plugin_overrides_receive_volume_and_position() {
    let mut e = Engine::new();
    for (addr, args) in [
        (0x00ad_89e0, vec![0x0300_1234, 0.75f32.to_bits()]),
        (0x00ad_8b60, vec![0x0300_1234, 1, 2, 3]),
    ] {
        let expected = args.clone();
        e.register_double(addr, move |_, actual| {
            assert_eq!(actual, expected);
            Ret {
                eax: 0x7777,
                ..Ret::default()
            }
        });
        assert_eq!(e.call(addr, &args).eax, 0x7777);
    }
}
