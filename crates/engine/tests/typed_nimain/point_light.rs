//! `NiPointLight`'s natives against their translations: equality, RTTI, the clone (with the
//! H03 seam's size), binary load and save, and the viewer strings.

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{point_light, NIMAIN};

const LIGHT_IS_EQUAL: u32 = 0x00a7_2160;
const ALLOCATE: u32 = 0x00aa_13e0;
const LIGHT_CONSTRUCTOR: u32 = 0x00a7_1f60;
const LIGHT_COPY_MEMBERS: u32 = 0x00a7_1ec0;
const LIGHT_LOAD: u32 = 0x00a7_2080;
const LIGHT_SAVE: u32 = 0x00a7_20f0;
const LIGHT_VIEWER: u32 = 0x00a7_21e0;
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
const ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const RTTI: u32 = 0x011f_4a98;

fn light(e: &mut Engine, attenuations: [u32; 3]) -> u32 {
    let light = e.mem.alloc(0xfc);
    for (i, value) in attenuations.iter().enumerate() {
        e.mem.set_u32(light + 0xf0 + 4 * i as u32, *value);
    }
    light
}

#[test]
fn point_light_is_equal() {
    Diff::new(entry!(
        0x00a7_d730,
        point_light::is_equal(
            Ptr<point_light::NiPointLight>,
            Ptr<point_light::NiPointLight>,
        ) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        if c.word(0) == 1 {
            e.register(LIGHT_IS_EQUAL, |_, _| true.into_ret());
        } else {
            e.register(LIGHT_IS_EQUAL, |_, _| false.into_ret());
        }
        let nan = 0x7fc0_0001;
        let base = [0x3f80_0000, 0x4000_0000, 0x4040_0000];
        let this = light(e, base);
        let other = match c.word(1) {
            0 => light(e, base),
            1 => light(e, [0x3f80_0000, 0x4000_0000, 0x4040_0001]),
            2 => light(e, [nan, 0x4000_0000, 0x4040_0000]),
            3 => light(e, [0x8000_0000, 0x4000_0000, 0x4040_0000]),
            _ => light(e, [0x0000_0000, 0x4000_0000, 0x4040_0000]),
        };
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn point_light_get_rtti() {
    Diff::new(entry!(0x00a7_d790, point_light::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();
}

/// H03's answer: the size JIP's light data asks for.
fn h03(_: &mut Engine, _: &[u32]) -> Option<u32> {
    Some(0x110)
}

#[test]
fn point_light_create_clone() {
    Diff::new(entry!(
        0x00a7_d7c0,
        point_light::create_clone(
            Ptr<point_light::NiPointLight>,
            Ptr,
        ) -> Ptr<point_light::NiPointLight>
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .expect_stops(|c| c.word(0) & 1 == 0)
    .setup(|e, c| {
        if c.word(0) & 1 == 0 {
            e.register(ALLOCATE, |_, _| 0u32.into_ret());
        } else {
            e.register(ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
        }
        e.register(LIGHT_CONSTRUCTOR, |_, _| Ret::default());
        e.register(LIGHT_COPY_MEMBERS, |_, _| Ret::default());
        if c.word(0) & 2 != 0 {
            e.set_jip_patches(engine_core::extend::jip_patches::INSTALLED);
            e.on_site_for_test(0x00a7_d7c3, h03);
        }
        let this = light(e, [0x3f00_0000, 0x3e80_0000, 0x3e00_0000]);
        e.mem.set_u32(this + 0xf8, 0x7f80_0001);
        vec![this, 0x4444]
    })
    .run()
    .assert_same();
}

/// The stream world of the load and save Diffs.
fn stream_setup(e: &mut Engine, _: &Case) -> Vec<u32> {
    e.register(LIGHT_LOAD, |_, _| Ret::default());
    e.register(LIGHT_SAVE, |_, _| Ret::default());
    let stream = e.mem.alloc(0x260);
    let io = e.mem.alloc(0x10);
    e.mem.set_u32(stream + 0x24c, io);
    e.mem.set_u32(stream + 0x250, io);
    e.mem.set_u32(io + 8, 0x00ff_2500);
    e.mem.set_u32(io + 0xc, 0x00ff_2600);
    e.register(0x00ff_2500, |e, a| {
        e.mem.write(a[1], &[0x11, 0x22, 0x33, 0x44]);
        a[2].into_ret()
    });
    e.register(0x00ff_2600, |_, a| a[2].into_ret());
    let this = light(e, [0x1111_1111, 0x2222_2222, 0x3333_3333]);
    vec![this, stream]
}

#[test]
fn point_light_load_binary() {
    Diff::new(entry!(
        0x00a7_d840,
        point_light::load_binary(Ptr<point_light::NiPointLight>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .setup(stream_setup)
    .run()
    .assert_same();
}

#[test]
fn point_light_save_binary() {
    Diff::new(entry!(
        0x00a7_d8d0,
        point_light::save_binary(Ptr<point_light::NiPointLight>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .setup(stream_setup)
    .run()
    .assert_same();
}

#[test]
fn point_light_get_viewer_strings() {
    Diff::new(entry!(
        0x00a7_d960,
        point_light::get_viewer_strings(Ptr<point_light::NiPointLight>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        e.map(0x011f_4000, 0x1000);
        e.mem.set_u32(RTTI, 0x0109_d000);
        e.register(LIGHT_VIEWER, |_, _| Ret::default());
        e.register(GET_VIEWER_STRING, |_, _| 0x5000u32.into_ret());
        e.register(GET_VIEWER_STRING_FLOAT, |_, a| (a[1] ^ 0x6000).into_ret());
        e.register(ARRAY_SET_SIZE, |e, a| {
            e.mem.set_u16(a[0] + 8, a[1] as u16);
            Ret::default()
        });
        e.register(ARRAY_SET_AT, |e, a| {
            let base = e.mem.u32(a[0] + 4);
            let value = e.mem.u32(a[2]);
            e.mem.set_u32(base + 4 * a[1], value);
            e.mem.set_u16(a[0] + 0xa, a[1] as u16 + 1);
            Ret::default()
        });
        let strings = e.mem.alloc(0x10);
        let base = e.mem.alloc(0x40);
        e.mem.set_u32(strings + 4, base);
        let (capacity, size) = match c.word(0) {
            0 => (2u16, 0u16),
            1 => (2, 2),
            _ => (0, 0),
        };
        e.mem.set_u16(strings + 8, capacity);
        e.mem.set_u16(strings + 0xa, size);
        e.mem.set_u16(strings + 0xe, 2);
        let this = light(e, [0x3f80_0000, 0x3f00_0000, 0x3e80_0000]);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
