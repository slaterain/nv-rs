//! Differential tests for the sky family under the main thread's x87 control word.

use engine as _;

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::animation::ANIMATION;
use engine_typed::crt::CRT;
use engine_typed::dispatch::DISPATCH;
use engine_typed::draw_f::DRAW_F;
use engine_typed::scene::SCENE;
use engine_typed::sky::{run_006368f0, run_0063fb70, runs, skyobject, skytexturemanager, SKY};

const NODE_DESTRUCT: u32 = 0x0047_02f0;
const EXTRADATA_CONSTRUCT: u32 = 0x0041_68a0;

#[test]
fn scales_a_point_component_by_component() {
    Diff::new(entry!(0x0063_3b40, runs::scale_point(Ptr, Ptr, f32) -> Ptr))
        .family(&SKY)
        .inputs(&[Input::F32])
        .setup(|e, case| {
            let point = e.mem.alloc(12);
            for (i, value) in [1.5f32, -2.0, 0.25].into_iter().enumerate() {
                e.mem.set_f32(point + 4 * i as u32, value);
            }
            let result = e.mem.alloc(12);
            let mut words = vec![point, result];
            words.extend(case.words());
            words
        })
        .allow_nan_payloads()
        .run()
        .assert_same();
}

#[test]
fn sets_and_clears_flag_bits() {
    Diff::new(entry!(0x0063_3ba0, runs::set_flag_bits(Ptr, bool, u16)))
        .family(&SKY)
        .inputs(&[Input::Flag, Input::Of(&[0x2000, 0x2001, 0xffff])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x20);
            e.mem.set_u16(this + 0x18, 0x0001);
            vec![this, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn tests_flag_bit_0x20() {
    Diff::new(entry!(0x0063_66b0, runs::test_flag_0x20(Ptr) -> u32))
        .family(&SKY)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0x20, 0x10, 0x0, 0xffff_ffff])])
        .setup(|e, case| {
            let object = e.mem.alloc(0x40);
            e.mem.set_u32(object + 0x30, case.word(0));
            vec![object]
        })
        .run()
        .assert_same();
}

#[test]
fn stores_the_float_quieted() {
    Diff::new(entry!(0x0063_f790, runs::store_float_at_0c(Ptr, f32)))
        .family(&SKY)
        .inputs(&[Input::F32])
        .setup(|e, case| {
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0xc, 0x1111_2222);
            let mut words = vec![this];
            words.extend(case.words());
            words
        })
        .run()
        .assert_same();
}

#[test]
fn pops_the_first_node_of_the_chain() {
    Diff::new(entry!(0x0063_f7b0, runs::pop_first_node(Ptr)))
        .family(&SKY)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let container = e.mem.alloc(8);
            e.mem.set_u32(container, 9);
            e.register(NODE_DESTRUCT, |e, a| {
                e.mem.set_u32(a[0] + 4, 0);
                a[0].into_ret()
            });
            if case.word(0) != 0 {
                let first = e.mem.alloc(8);
                let second = e.mem.alloc(8);
                e.mem.set_u32(first, 2);
                e.mem.set_u32(first + 4, second);
                e.mem.set_u32(second, 3);
                e.mem.set_u32(container, 1);
                e.mem.set_u32(container + 4, first);
            }
            vec![container]
        })
        .run()
        .assert_same();
}

#[test]
fn passes_four_floats_to_the_member() {
    Diff::new(entry!(
        0x0064_04b0,
        runs::extra_data_floats(Ptr, u32, u32, u32, u32)
    ))
    .family(&SKY)
    .inputs(&[
        Input::Of(&[0x3f80_0000, 0x7f80_0001, 0x8000_0000]),
        Input::Of(&[0xbfc0_0000, 0x0000_0001]),
        Input::Of(&[0x7fc0_1234, 0x3f00_0000]),
        Input::Of(&[0xff80_0000, 0x0000_0000]),
    ])
    .setup(|e, case| {
        e.register(EXTRADATA_CONSTRUCT, |_, _| Ret::default());
        let this = e.mem.alloc(0x40);
        vec![this, case.word(0), case.word(1), case.word(2), case.word(3)]
    })
    .run()
    .assert_same();
}

const CALENDAR_GET_DAYS: u32 = 0x0086_7de0;
const LAST_MOON_PHASE: u32 = 0x011c_ca80;
const GET_PROPERTY: u32 = 0x00a5_9d30;
const DYNAMIC_CAST: u32 = 0x0065_3270;
const SET_BASE_MAP: u32 = 0x0063_48e0;
const SET_FILE_NAME: u32 = 0x0063_4900;

#[test]
fn moon_phase_changes_are_reported_once() {
    Diff::new(entry!(
        0x0063_68f0,
        run_006368f0::moon_phase_applies(u32) -> bool
    ))
    .family(&SKY)
    .family(&leaf::LEAVES)
    .translation_calls_plainly(&[0x0063_6980])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        let sky = e.mem.alloc(0x138);
        let climate = e.mem.alloc(0x60);
        e.map(LAST_MOON_PHASE, 4);
        let length = match case.word(0) {
            0 => None,
            1 => Some((climate, 0u8)),
            2 => Some((climate, 3)),
            3 => Some((climate, 0xc3)),
            _ => Some((climate, 0x3f)),
        };
        if let Some((climate, length)) = length {
            e.mem.set_u32(sky + 0xc, climate);
            e.mem.set_u8(climate + 0x55, length);
        }
        e.set_global(LAST_MOON_PHASE, if case.word(0) == 3 { 6 } else { 0 });
        e.register_double(CALENDAR_GET_DAYS, |_, _| 20u32.into_ret());
        vec![sky]
    })
    .run()
    .assert_same();
}

#[test]
fn phase_length_keeps_the_low_six_bits() {
    Diff::new(entry!(0x0063_6980, run_006368f0::phase_length(u32) -> u32))
        .family(&SKY)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let climate = e.mem.alloc(0x60);
            e.mem.set_u8(climate + 0x55, case.word(0) as u8);
            e.mem.set_u8(climate + 0x56, 0xff);
            vec![climate]
        })
        .run()
        .assert_same();
}

#[test]
fn unload_clears_the_shader_properties_of_both_meshes() {
    Diff::new(entry!(0x0063_69a0, run_006368f0::unload_moon_textures(u32)))
        .family(&SKY)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let moon = e.mem.alloc(0x18);
            let sky_property = e.mem.alloc(0x90);
            e.mem.set_u32(sky_property + 0x1c, 0xd);
            let other = e.mem.alloc(0x90);
            e.register(GET_PROPERTY, |e, a| {
                if a[0] == 0 {
                    0u32.into_ret()
                } else {
                    e.mem.u32(a[0] + 0xa8).into_ret()
                }
            });
            e.register(DYNAMIC_CAST, |e, a| {
                if a[1] != 0 && e.mem.u32(a[1] + 0x1c) == 0xd {
                    a[1].into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            e.register(SET_BASE_MAP, |_, _| Ret::default());
            e.register(SET_FILE_NAME, |_, _| Ret::default());
            for (slot, property) in match case.word(0) {
                0 => [(0x10u32, sky_property), (0x14, other)],
                1 => [(0x10u32, other), (0x14, sky_property)],
                _ => [(0x10u32, 0), (0x14, 0)],
            } {
                let mesh = e.mem.alloc(0xc0);
                e.mem.set_u32(mesh + 0xa8, property);
                e.mem.set_u32(moon + slot, mesh);
            }
            vec![moon]
        })
        .run()
        .assert_same();
}

#[test]
fn precipitation_constructor_clears_everything() {
    Diff::new(entry!(
        0x0063_6a40,
        run_006368f0::precipitation_construct(Ptr) -> Ptr
    ))
    .family(&SKY)
    .family(&ANIMATION)
    .family(&SCENE)
    .setup(|e, _| {
        let this = e.mem.alloc(0x18);
        for offset in (0..0x18).step_by(4) {
            e.mem.set_u32(this + offset, 0xdead_beef);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

const NODE_SET_FLAG_004902F0: u32 = 0x0049_02f0;
const NODE_SET_FLAG_00635FE0: u32 = 0x0063_5fe0;
const ATTACH_CHILD: u32 = 0x0000_7770;
const REQUEST_CONSTRUCT: u32 = 0x0063_fa10;
const QUEUE_01202D98: u32 = 0x0120_2d98;
const QUEUE_SLOT: u32 = 0x0000_7b48;
const SHADER_MANAGER_GET_TEXTURE: u32 = 0x00b5_5840;
const QUEUED_FILE_ENTRY_GET_DESCRIPTION: u32 = 0x00c3_d0e0;

fn object_with(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x200);
    for &(slot, target) in slots {
        e.mem.set_u32(vtable + slot, target);
    }
    let object = e.mem.alloc(size.max(4));
    e.mem.set_u32(object, vtable);
    object
}

#[test]
fn sky_object_constructor() {
    Diff::new(entry!(
        0x0063_f830,
        skyobject::sky_object_construct(Ptr) -> Ptr
    ))
    .family(&SKY)
    .family(&ANIMATION)
    .family(&SCENE)
    .setup(|e, _| {
        let this = e.mem.alloc(8);
        e.mem.set_u32(this + 4, 0x1234);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn sky_object_destructor() {
    Diff::new(entry!(0x0063_f8d0, skyobject::sky_object_destructor(Ptr)))
        .family(&SKY)
        .family(&SCENE)
        .family(&DISPATCH)
        .setup(|e, _| {
            e.register(0x00fd_f1c0, |_, _| Ret::default());
            e.register(0x00fd_f1c4, |_, _| Ret::default());
            let this = e.mem.alloc(8);
            e.mem.set_u32(this, 0xdead);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn sky_object_initialize_makes_the_root_and_attaches_it() {
    Diff::new(entry!(
        0x0063_f940,
        skyobject::sky_object_initialize(Ptr, u32)
    ))
    .family(&SKY)
    .goes_by_address(&[0x00aa_13e0, 0x00a5_ecb0, 0x0066_b0d0, 0x0055_9450])
    .setup(|e, _| {
        e.register(0x00aa_13e0, |_, _| 0x0060_0000u32.into_ret());
        e.register(0x00a5_ecb0, |_, a| a[0].into_ret());
        e.register(0x00fd_f1c0, |_, _| Ret::default());
        e.register(0x00fd_f1c4, |_, _| Ret::default());
        e.register(NODE_SET_FLAG_004902F0, |_, _| Ret::default());
        e.register(NODE_SET_FLAG_00635FE0, |_, _| Ret::default());
        e.register(ATTACH_CHILD, |_, _| Ret::default());
        let parent = object_with(e, 4, &[(0xdc, ATTACH_CHILD)]);
        let this = e.mem.alloc(8);
        vec![this, parent]
    })
    .run()
    .assert_same();
}

#[test]
fn sky_object_scalar_deleting_destructor_frees_on_bit_0() {
    Diff::new(entry!(
        0x0063_f8a0,
        skyobject::sky_object_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SKY)
    .family(&SCENE)
    .family(&DISPATCH)
    .family(&DRAW_F)
    .translation_calls_plainly(&[0x0063_f8d0])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.register(0x00fd_f1c4, |_, _| Ret::default());
        let this = e.mem.alloc(8);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn texture_request_is_queued() {
    Diff::new(entry!(0x0063_fb70, run_0063fb70::texture_request(u32, u32)))
        .family(&SKY)
        .family(&CRT)
        .goes_by_address(&[0x00af_4200])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.register(0x00af_4200, |_, _| Ret::default());
            e.register(REQUEST_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(QUEUE_SLOT, |_, _| Ret::default());
            let queue = object_with(e, 4, &[(0x48, QUEUE_SLOT)]);
            e.map(QUEUE_01202D98, 4);
            e.set_global(QUEUE_01202D98, queue);
            let path = if case.word(0) == 0 {
                0
            } else {
                let path = e.mem.alloc(0x40);
                e.mem.set_cstr(path, b"Meshes\\Sky\\Clouds.nif");
                path
            };
            vec![0x1110, path]
        })
        .run()
        .assert_same();
}

#[test]
fn stars_constructor() {
    Diff::new(entry!(
        0x0063_fc70,
        run_0063fb70::stars_construct(Ptr) -> Ptr
    ))
    .family(&SKY)
    .family(&ANIMATION)
    .family(&SCENE)
    .setup(|e, _| {
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this + 8, 0x1234);
        e.mem.set_f32(this + 0xc, 3.0);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn sky_task_run_requests_the_texture() {
    Diff::new(entry!(0x0063_fac0, skytexturemanager::sky_task_run(Ptr)))
        .family(&SKY)
        .family(&SCENE)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            e.register(SHADER_MANAGER_GET_TEXTURE, |_, _| Ret::default());
            let this = e.mem.alloc(0x34);
            e.mem.set_u32(this + 0x28, 0x4444);
            e.mem.set_u32(this + 0x30, 0x3030);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn sky_task_description_names_the_task() {
    Diff::new(entry!(
        0x0063_fb40,
        skytexturemanager::sky_task_get_description(Ptr, u32, u32) -> u32
    ))
    .family(&SKY)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        e.register(QUEUED_FILE_ENTRY_GET_DESCRIPTION, |_, a| a[1].into_ret());
        vec![0x100, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}
