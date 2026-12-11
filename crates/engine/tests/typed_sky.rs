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
use engine_typed::sky::layout::Precipitation;
use engine_typed::sky::{
    atmosphere, clouds, moon, precipitation as sky_precipitation, run_006368f0, run_00639ce0,
    run_0063fb70, runs, skyobject, skytexturemanager, stars, sun as sky_sun, SKY,
};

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
        .goes_by_address(&[0x0066_b0d0])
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
            e.register(0x0066_b0d0, |_, _| Ret::default());
            e.register(0x0043_b1b0, |_, _| 0x0b10u32.into_ret());
            e.register(0x0043_8390, |_, _| Ret::default());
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
    .goes_by_address(&[
        0x00aa_13e0,
        0x00a5_ecb0,
        0x0066_b0d0,
        0x0055_9450,
        0x0043_b370,
    ])
    .setup(|e, _| {
        e.register(0x00aa_13e0, |_, _| 0x0060_0000u32.into_ret());
        e.register(0x00a5_ecb0, |_, a| a[0].into_ret());
        e.register(0x00fd_f1c0, |_, _| Ret::default());
        e.register(0x00fd_f1c4, |_, _| Ret::default());
        e.register(NODE_SET_FLAG_004902F0, |_, _| Ret::default());
        // 00635fe0 is a member of the sky family now; its own callee is doubled instead.
        e.register(0x0043_b370, |_, _| Ret::default());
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

// Clouds (0063_3cc0 to 0063_49e0).

const EH_VECTOR_CONSTRUCT: u32 = 0x00ec_782f;
const EH_VECTOR_DESTRUCT: u32 = 0x00ec_5fce;
const NI_POINTER_CONSTRUCT: u32 = 0x0066_94e0;
const NI_POINTER_DESTRUCT: u32 = 0x0045_cec0;
const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;
const NI_POINTER_GET: u32 = 0x0055_9450;
const NI_POINTER_FROM_RAW: u32 = 0x0063_3c90;
const VECTOR_CONSTRUCT: u32 = 0x0040_1050;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const CLOUDS_GET_PROPERTY: u32 = 0x00a5_9d30;
const CLOUDS_DYNAMIC_CAST: u32 = 0x0065_3270;
const SET_BLEND_TEXTURE: u32 = 0x00ba_e930;
const SET_BLEND_VALUE: u32 = 0x0051_b8c0;
const ONE_OVER_255: u32 = 0x0102_31e8;
const LAYER_OFFSETS: u32 = 0x011f_f8b4;

fn quiet_all(e: &mut Engine, addrs: &[u32]) {
    for &a in addrs {
        e.register(a, |_, _| Ret::default());
    }
}

#[test]
fn clouds_constructor_builds_the_arrays_and_clears() {
    Diff::new(entry!(0x0063_3cc0, clouds::clouds_construct(Ptr) -> Ptr))
        .family(&SKY)
        .translation_calls_plainly(&[0x0063_3d90, 0x0063_4930, 0x0063_4830])
        .goes_by_address(&[VECTOR_CONSTRUCT, NI_POINTER_FROM_RAW, NI_POINTER_ASSIGN])
        .setup(|e, _| {
            quiet_all(
                e,
                &[
                    EH_VECTOR_CONSTRUCT,
                    NI_POINTER_CONSTRUCT,
                    NI_POINTER_DESTRUCT,
                    VECTOR_CONSTRUCT,
                    NI_POINTER_FROM_RAW,
                    NI_POINTER_ASSIGN,
                ],
            );
            let this = e.mem.alloc(0x5c);
            e.mem.set_u16(this + 0x58, 0x0101);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn clouds_zero_geo_clears_the_four_geometries() {
    Diff::new(entry!(0x0063_3d90, clouds::clouds_zero_geo(Ptr)))
        .family(&SKY)
        .goes_by_address(&[NI_POINTER_ASSIGN])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.register(NI_POINTER_ASSIGN, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            let this = e.mem.alloc(0x20);
            if case.word(0) != 0 {
                for layer in 0..4u32 {
                    e.mem.set_u32(this + 8 + 4 * layer, 0x1000 + layer);
                }
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn clouds_scalar_deleting_destructor_frees_on_bit_0() {
    Diff::new(entry!(
        0x0063_3dd0,
        clouds::clouds_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .translation_calls_plainly(&[0x0063_3e30, 0x0063_3d90, 0x0063_4930, 0x0063_4830])
    .goes_by_address(&[
        NI_POINTER_ASSIGN,
        NI_POINTER_DESTRUCT,
        OPERATOR_DELETE,
        0x0063_3e30,
        NI_POINTER_GET,
    ])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        quiet_all(
            e,
            &[
                EH_VECTOR_DESTRUCT,
                NI_POINTER_ASSIGN,
                NI_POINTER_DESTRUCT,
                OPERATOR_DELETE,
            ],
        );
        let this = e.mem.alloc(0x5c);
        e.mem.set_u16(this + 0x58, 1);
        e.mem.set_u32(this + 0x18, 0x123);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn clouds_color_element_constructor_zeroes_it() {
    Diff::new(entry!(0x0063_3e00, clouds::color_element_construct(Ptr) -> u32))
        .family(&SKY)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            let color = e.mem.alloc(12);
            e.mem.set_u32(color, 0xffff_ffff);
            vec![color]
        })
        .run()
        .assert_same();
}

#[test]
fn clouds_destructor_releases_the_arrays() {
    Diff::new(entry!(0x0063_3e30, clouds::clouds_destructor(Ptr)))
        .translation_calls_plainly(&[0x0063_3d90, 0x0063_4930, 0x0063_4830])
        .goes_by_address(&[
            NI_POINTER_ASSIGN,
            NI_POINTER_DESTRUCT,
            0x0063_3d90,
            0x0063_4930,
            NI_POINTER_GET,
            0x0063_f8d0,
        ])
        .setup(|e, _| {
            quiet_all(
                e,
                &[EH_VECTOR_DESTRUCT, NI_POINTER_ASSIGN, NI_POINTER_DESTRUCT],
            );
            let this = e.mem.alloc(0x5c);
            e.mem.set_u16(this + 0x58, 1);
            e.mem.set_u32(this + 0x18, 0x123);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn clouds_initialize_takes_the_geometry_children_as_layers() {
    Diff::new(entry!(0x0063_3ed0, clouds::clouds_initialize(Ptr, u32)))
        .translation_calls_plainly(&[0x0063_40e0])
        .goes_by_address(&[
            0x00aa_13e0,
            0x00a5_ecb0,
            NI_POINTER_ASSIGN,
            NI_POINTER_GET,
            0x0045_3470,
            0x0043_b4a0,
            0x0063_f940,
            0x0063_40e0,
        ])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let loaded = case.word(0) != 0;
            quiet_all(
                e,
                &[
                    0x00aa_13e0,
                    0x00a5_ecb0,
                    NI_POINTER_ASSIGN,
                    NI_POINTER_GET,
                    0x0049_02f0,
                    0x0063_5fe0,
                    0x0000_7770,
                    0x0043_cfd0,
                    0x0043_d090,
                    0x0043_aaf0,
                    0x0043_ab70,
                    0x0045_3470,
                ],
            );
            e.register(NI_POINTER_GET, |e, a| e.mem.u32(a[0]).into_ret());
            e.register(0x00aa_13e0, |_, _| 0x0060_0000u32.into_ret());
            e.register(0x00a5_ecb0, |_, a| a[0].into_ret());
            e.register(0x0043_b230, |_, _| 0x0000_0b00u32.into_ret());
            if loaded {
                e.register(0x00c3_a8a0, |_, _| 1u32.into_ret());
            } else {
                e.register(0x00c3_a8a0, |_, _| Ret::default());
            }
            let mut children = vec![];
            for index in 0..6u32 {
                let is_geometry = if index == 1 { 0x0000_7790 } else { 0x0000_7798 };
                children.push(object_with(e, 8, &[(0x18, is_geometry)]));
            }
            e.register(0x0000_7790, |_, _| 0u32.into_ret());
            e.register(0x0000_7798, |_, _| 1u32.into_ret());
            let list = children.clone();
            e.register_double(0x0043_b4a0, move |_, a| list[a[1] as usize].into_ret());
            e.register(0x0045_3470, |_, _| 6u32.into_ret());
            let parent = object_with(e, 4, &[(0xdc, 0x0000_7770)]);
            let root = object_with(e, 4, &[(0xdc, 0x0000_7770)]);
            let this = e.mem.alloc(0x80);
            e.mem.set_u32(this + 4, root);
            vec![this, parent]
        })
        .run()
        .assert_same();
}

#[test]
fn clouds_layer_count_caps_at_four() {
    Diff::new(entry!(0x0063_40e0, clouds::set_layer_count(Ptr, i32)))
        .family(&SKY)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let this = e.mem.alloc(0x5c);
            e.mem.set_u16(this + 0x58, 0x0101);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn clouds_get_num_layers_reads_the_word() {
    Diff::new(entry!(0x0063_4830, clouds::clouds_get_num_layers(Ptr) -> u32))
        .family(&SKY)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let this = e.mem.alloc(0x5c);
            e.mem.set_u16(this + 0x58, case.word(0) as u16);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn clouds_get_color_addresses_a_layer() {
    Diff::new(entry!(0x0063_4850, clouds::clouds_get_color(Ptr, i32) -> u32))
        .family(&SKY)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let this = e.mem.alloc(0x5c);
            let mut words = vec![this];
            words.extend(case.words());
            words
        })
        .run()
        .assert_same();
}

#[test]
fn clouds_sky_flags_test_the_low_bits() {
    Diff::new(entry!(0x0063_4870, clouds::sky_flags_set(u32) -> u32))
        .family(&SKY)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 7, 0xffff_ffff])])
        .setup(|e, case| {
            let sky = e.mem.alloc(0x138);
            e.mem.set_u32(sky + 0x118, case.word(0));
            vec![sky]
        })
        .run()
        .assert_same();
}

#[test]
fn clouds_sky_texture_field_addresses_plus_114() {
    Diff::new(entry!(0x0063_4890, clouds::sky_texture_field(u32) -> u32))
        .family(&SKY)
        .inputs(&[Input::Word])
        .run()
        .assert_same();
}

#[test]
fn clouds_weather_speed_scales_the_range() {
    Diff::new(entry!(
        0x0063_47c0,
        clouds::weather_speed(Ptr, i32, f32, f32) -> f32
    ))
    .family(&SKY)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 7]), Input::F32, Input::F32])
    .setup(|e, case| {
        e.map(ONE_OVER_255, 8);
        e.set_global(ONE_OVER_255, 1.0f64 / 255.0);
        let weather = e.mem.alloc(0x370);
        let count = if case.word(0) == 0 { 0 } else { 3 };
        e.mem.set_i32(weather + 0x368, count);
        for i in 0..4u32 {
            e.mem.set_u8(
                weather + 0x64 + i,
                (i as u8).wrapping_mul(60).wrapping_add(15),
            );
        }
        let mut words = vec![weather];
        words.extend(case.words());
        words
    })
    .run()
    .assert_same();
}

#[test]
fn clouds_cloud_texture_addresses_a_layer() {
    Diff::new(entry!(0x0063_47a0, clouds::cloud_texture(u32, i32) -> u32))
        .family(&SKY)
        .inputs(&[Input::Word, Input::Word])
        .run()
        .assert_same();
}

#[test]
fn clouds_layer_offset_adds_below_four() {
    Diff::new(entry!(0x0063_48b0, clouds::add_layer_offset(u16, f32)))
        .family(&SKY)
        .inputs(&[Input::Word, Input::F32])
        .setup(|e, case| {
            e.map(LAYER_OFFSETS, 16);
            for i in 0..4u32 {
                e.mem.set_f32(LAYER_OFFSETS + 4 * i, i as f32 * 1.5);
            }
            case.words()
        })
        .run()
        .assert_same();
}

#[test]
fn clouds_base_map_assign_writes_the_pointer() {
    Diff::new(entry!(0x0063_48e0, clouds::base_map_assign(Ptr, u32)))
        .family(&SKY)
        .goes_by_address(&[NI_POINTER_ASSIGN])
        .inputs(&[Input::Word])
        .setup(|e, case| {
            e.register(NI_POINTER_ASSIGN, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            let this = e.mem.alloc(0x90);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn clouds_file_name_assign_sets_the_string() {
    Diff::new(entry!(0x0063_4900, clouds::file_name_assign(Ptr, u32)))
        .family(&SKY)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            e.register(0x0043_b1b0, |e, a| e.mem.u32(a[0]).into_ret());
            e.register(0x0043_8390, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            let this = e.mem.alloc(0x90);
            let name = e.mem.alloc(4);
            e.mem.set_u32(name, case.word(0));
            vec![this, name]
        })
        .run()
        .assert_same();
}

#[test]
fn clouds_clear_trans_textures_touches_sky_properties() {
    Diff::new(entry!(
        0x0063_4930,
        clouds::clouds_clear_trans_textures(Ptr)
    ))
    .family(&SKY)
    .translation_calls_plainly(&[0x0063_4830])
    .goes_by_address(&[NI_POINTER_ASSIGN, NI_POINTER_GET, CLOUDS_DYNAMIC_CAST])
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        quiet_all(
            e,
            &[
                NI_POINTER_ASSIGN,
                CLOUDS_GET_PROPERTY,
                CLOUDS_DYNAMIC_CAST,
                SET_BLEND_TEXTURE,
                SET_BLEND_VALUE,
            ],
        );
        e.register(CLOUDS_GET_PROPERTY, |e, a| {
            e.mem.u32(a[0] + 0xa8).into_ret()
        });
        e.register(CLOUDS_DYNAMIC_CAST, |e, a| {
            if a[1] != 0 && e.mem.u32(a[1] + 0x1c) == 0xd {
                a[1].into_ret()
            } else {
                0u32.into_ret()
            }
        });
        let this = e.mem.alloc(0x5c);
        e.mem.set_u16(this + 0x58, case.word(0) as u16);
        let sky_property = e.mem.alloc(0x90);
        e.mem.set_u32(sky_property + 0x1c, 0xd);
        let other = e.mem.alloc(0x90);
        for layer in 0..3u32 {
            let property = match layer {
                0 => sky_property,
                1 => other,
                _ => 0,
            };
            let geometry = e.mem.alloc(0xc0);
            e.mem.set_u32(geometry + 0xa8, property);
            e.mem.set_u32(this + 8 + 4 * layer, geometry);
            e.mem.set_u32(this + 0x18 + 4 * layer, 0x100 + layer);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn clouds_remove_textures_touches_sky_properties() {
    Diff::new(entry!(0x0063_49e0, clouds::clouds_remove_textures(Ptr)))
        .family(&SKY)
        .translation_calls_plainly(&[0x0063_4830, 0x0063_48e0, 0x0063_4900])
        .goes_by_address(&[NI_POINTER_ASSIGN, NI_POINTER_GET, CLOUDS_DYNAMIC_CAST])
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, case| {
            quiet_all(
                e,
                &[
                    NI_POINTER_ASSIGN,
                    CLOUDS_GET_PROPERTY,
                    CLOUDS_DYNAMIC_CAST,
                    0x0043_b1b0,
                    0x0043_8390,
                ],
            );
            e.register(CLOUDS_GET_PROPERTY, |e, a| {
                e.mem.u32(a[0] + 0xa8).into_ret()
            });
            e.register(CLOUDS_DYNAMIC_CAST, |e, a| {
                if a[1] != 0 && e.mem.u32(a[1] + 0x1c) == 0xd {
                    a[1].into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            e.register(0x0043_b1b0, |_, _| 0x6666u32.into_ret());
            let this = e.mem.alloc(0x5c);
            e.mem.set_u16(this + 0x58, case.word(0) as u16);
            let sky_property = e.mem.alloc(0x90);
            e.mem.set_u32(sky_property + 0x1c, 0xd);
            let other = e.mem.alloc(0x90);
            for layer in 0..3u32 {
                let property = match layer {
                    0 => sky_property,
                    1 => other,
                    _ => 0,
                };
                let geometry = e.mem.alloc(0xc0);
                e.mem.set_u32(geometry + 0xa8, property);
                e.mem.set_u32(this + 8 + 4 * layer, geometry);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

/// The world `Clouds::Update` reads, by scenario:
/// 0 mode 3 without a last weather, 1 mode 2 with one and a forced update, 2 no current
/// weather, 3 no geometry, 4 mode 3 forced without a last weather (base map), 5 mode 1 with no
/// shade property, 6 mode 3 with a last weather, forced, and an unnamed texture.
fn clouds_update_rig(e: &mut Engine, scenario: u32) -> Vec<u32> {
    quiet_all(
        e,
        &[
            0x008d_0600,
            CLOUDS_GET_PROPERTY,
            CLOUDS_DYNAMIC_CAST,
            SET_BLEND_TEXTURE,
            SET_BLEND_VALUE,
            0x0064_47d0,
            0x0045_36e0,
            0x009c_8680,
            0x0041_4430,
            0x0040_37b0,
            0x0040_37d0,
            0x0043_8390,
            0x0040_4820,
            0x0048_cee0,
            0x0040_8da0,
            0x00b5_5840,
            0x0043_8170,
            0x0043_81b0,
            0x0043_b1b0,
            NI_POINTER_ASSIGN,
            NI_POINTER_GET,
            NI_POINTER_FROM_RAW,
            NI_POINTER_DESTRUCT,
            0x0047_6c90,
            0x0082_5c00,
            0x0044_edb0,
            0x0050_d100,
            0x0043_b230,
            0x0044_1110,
            0x0040_3e20,
            0x0045_0f90,
            0x00af_4200,
            0x0040_1000,
            0x0063_fa10,
            0x0000_7b48,
        ],
    );
    e.register(0x0044_edb0, |e, a| e.mem.u32(a[0] + 0x10).into_ret());
    e.register(0x0082_5c00, |e, a| e.mem.u32(a[0] + 0x14).into_ret());
    e.register(0x0047_6c90, |e, a| e.mem.u32(a[0] + 0xf8).into_ret());
    e.register(0x0064_47d0, |e, a| Ret {
        st0: f64::from(e.mem.f32(a[0] + 0xf4)),
        ..Ret::default()
    });
    e.register(0x0045_36e0, |e, a| Ret {
        st0: f64::from(e.mem.f32(a[0] + 0xcc)),
        ..Ret::default()
    });
    e.register(0x0050_d100, |_, a| (a[0] + 0x9c).into_ret());
    e.register(0x0043_b230, |e, a| e.mem.u32(a[0] + 0xc).into_ret());
    e.register(0x0044_1110, |e, a| e.mem.u32(a[0] + 0x1c).into_ret());
    e.register(0x0040_3e20, |_, _| 0x0000_5004u32.into_ret());
    e.register(0x009c_8680, |e, a| e.mem.u32(a[0] + 0x70).into_ret());
    e.register(0x0041_4430, |e, a| {
        for word in 0..4u32 {
            e.mem.set_u32(a[0] + 4 * word, a[1 + word as usize]);
        }
        a[0].into_ret()
    });
    e.register(CLOUDS_GET_PROPERTY, |e, a| {
        e.mem.u32(a[0] + 0xa8).into_ret()
    });
    e.register(CLOUDS_DYNAMIC_CAST, |e, a| {
        if a[1] != 0 && e.mem.u32(a[1] + 0x1c) == 0xd {
            a[1].into_ret()
        } else {
            0u32.into_ret()
        }
    });
    let named = matches!(scenario, 1 | 4);
    if named {
        e.register(0x0048_cee0, |_, _| 1u32.into_ret());
    } else {
        e.register(0x0048_cee0, |_, _| Ret::default());
    }
    e.register(0x0040_8da0, |_, _| 0x0000_0a10u32.into_ret());
    e.register(0x00b5_5840, |e, a| {
        e.mem.set_u32(a[2], 0x0000_0f00);
        Ret::default()
    });
    e.register(0x0043_8170, |_, a| a[0].into_ret());
    e.register(0x0043_b1b0, |_, _| 0x0000_0b10u32.into_ret());
    e.register(NI_POINTER_GET, |e, a| e.mem.u32(a[0]).into_ret());
    e.register(NI_POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register(NI_POINTER_FROM_RAW, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    e.register(0x0040_1000, |_, _| 0x0000_5000u32.into_ret());
    e.register(0x0063_fa10, |_, a| a[0].into_ret());
    let queue = object_with(e, 4, &[(0x48, 0x0000_7b48)]);
    e.map(0x0120_2d98, 4);
    e.set_global(0x0120_2d98, queue);
    e.map(ONE_OVER_255, 8);
    e.set_global(ONE_OVER_255, 1.0f64 / 255.0);
    e.map(LAYER_OFFSETS, 16);
    e.map(0x0000_5000, 8);
    e.mem.set_f32(0x0000_5004, 10.0);

    let sky = e.mem.alloc(0x138);
    let this = e.mem.alloc(0x5c);
    e.mem.set_u16(this + 0x58, 1);
    e.mem.set_f32(sky + 0xf4, 0.25);
    e.mem.set_f32(sky + 0xcc, 2.0);
    e.mem.set_u32(
        sky + 0xf8,
        match scenario {
            1 => 2,
            5 => 1,
            _ => 3,
        },
    );
    let current = e.mem.alloc(0x370);
    let previous = e.mem.alloc(0x370);
    if scenario != 2 {
        e.mem.set_u32(sky + 0x10, current);
    }
    if matches!(scenario, 1 | 6) {
        e.mem.set_u32(sky + 0x14, previous);
    }
    if scenario == 4 {
        e.mem.set_u32(sky + 0x118, 1);
    }
    if matches!(scenario, 1 | 6) {
        e.mem.set_u8(this + 0x5a, 1);
    }
    e.mem.set_i32(current + 0x368, 1);
    e.mem.set_u8(current + 0x64, 255);
    e.mem.set_i32(previous + 0x368, 1);
    e.mem.set_u8(previous + 0x64, 51);
    let property = if scenario == 5 {
        0
    } else {
        let property = e.mem.alloc(0x90);
        e.mem.set_u32(property + 0x1c, 0xd);
        if scenario == 1 {
            e.mem.set_u32(property + 0x70, 1);
        }
        property
    };
    let geometry = e.mem.alloc(0xc0);
    e.mem.set_u32(geometry + 0xa8, property);
    if scenario != 3 {
        e.mem.set_u32(this + 8, geometry);
    }
    if scenario == 1 {
        e.mem.set_u32(this + 0x18, 0x0000_0e00);
    }
    let texture_vtable = e.mem.alloc(0x20);
    e.mem.set_u32(texture_vtable + 0x18, 0x0000_7a18);
    e.mem.set_u32(current + 0x34, texture_vtable);
    e.register(0x0000_7a18, |_, _| 0x0000_0a00u32.into_ret());
    e.mem.set_f32(this + 0x28, 0.5);
    e.mem.set_f32(this + 0x2c, 0.25);
    e.mem.set_f32(this + 0x30, 0.125);
    vec![this, sky, 0.5f32.to_bits()]
}

#[test]
fn clouds_update_moves_blends_and_hides_the_layers() {
    Diff::new(entry!(0x0063_4110, clouds::clouds_update(Ptr, u32, f32)))
        .family(&SKY)
        .translation_calls_plainly(&[
            0x0063_4830,
            0x0063_4870,
            0x0063_4890,
            0x0063_47a0,
            0x0063_47c0,
            0x0063_48b0,
            0x0063_4850,
            0x0063_48e0,
            0x0063_4900,
        ])
        .goes_by_address(&[
            NI_POINTER_ASSIGN,
            NI_POINTER_GET,
            NI_POINTER_FROM_RAW,
            0x0047_6c90,
            0x0082_5c00,
            0x0044_edb0,
            0x0050_d100,
            0x0043_b230,
            0x0044_1110,
            0x0040_3e20,
            0x0045_0f90,
            0x0065_3270,
            0x00af_4200,
            0x0040_1000,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, case| clouds_update_rig(e, case.word(0)))
        .run()
        .assert_same();
}

// Moon (0063_4a70 to 0063_67e0).

const HALF_TURN: u32 = 0x0104_ed58;

fn fade_setup(e: &mut Engine) {
    e.map(HALF_TURN, 8);
    e.set_global(HALF_TURN, 180.0f64);
}

#[test]
fn moon_fade_between_the_angles() {
    Diff::new(entry!(0x0063_66d0, moon::moon_fade(Ptr) -> f32))
        .family(&SKY)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            fade_setup(e);
            let this = e.mem.alloc(0x7c);
            e.mem.set_u32(this + 0x74, case.word(0));
            e.mem.set_u32(this + 0x58, 160.0f32.to_bits());
            e.mem.set_u32(this + 0x5c, 20.0f32.to_bits());
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn shadow_fade_between_the_angles() {
    Diff::new(entry!(0x0063_67e0, moon::shadow_fade(Ptr) -> f32))
        .family(&SKY)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            fade_setup(e);
            let this = e.mem.alloc(0x7c);
            e.mem.set_u32(this + 0x74, case.word(0));
            e.mem.set_u32(this + 0x5c, 100.0f32.to_bits());
            e.mem.set_u32(this + 0x60, 25.0f32.to_bits());
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn moon_low_bits_of_word_18() {
    Diff::new(entry!(0x0063_9ce0, run_00639ce0::low_bits_18(Ptr) -> u32))
        .family(&SKY)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let this = e.mem.alloc(0x1c);
            e.mem.set_u32(this + 0x18, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn moon_set_low_bits_keeps_the_top() {
    Diff::new(entry!(0x0063_9d00, run_00639ce0::set_low_bits_18(Ptr, u32)))
        .family(&SKY)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            let this = e.mem.alloc(0x1c);
            e.mem.set_u32(this + 0x18, case.word(0));
            let mut words = vec![this];
            words.extend(case.words());
            words
        })
        .run()
        .assert_same();
}

#[test]
fn moon_flag_0x20_setter() {
    Diff::new(entry!(
        0x0063_a030,
        run_00639ce0::sky_set_flag_0x20(u32, bool)
    ))
    .family(&SKY)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let sky = e.mem.alloc(0x138);
        e.mem.set_u32(sky + 0x118, 3);
        vec![sky, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn moon_constructor_sets_the_defaults() {
    Diff::new(entry!(
        0x0063_4a70,
        moon::moon_constructor(Ptr, Ptr, f32, f32, f32, f32, f32, u32) -> Ptr
    ))
    .family(&SKY)
    .goes_by_address(&[0x0063_3c90, 0x0066_b0d0])
    .inputs(&[Input::Word])
    .setup(|e, case| {
        quiet_all(
            e,
            &[
                0x00ec_782f,
                0x0040_6f60,
                0x0040_4eb0,
                0x0040_4ee0,
                0x0063_3c90,
                0x0066_b0d0,
            ],
        );
        e.map(0x0101_6970, 4);
        e.mem.set_f32(0x0101_6970, f32::MAX);
        let this = e.mem.alloc(0x7c);
        for offset in (0..0x7c).step_by(4) {
            e.mem.set_u32(this + offset, 0xdead_beef);
        }
        let prefix = e.mem.alloc(0x10);
        e.mem.set_cstr(prefix, b"full");
        vec![
            this,
            prefix,
            case.word(0),
            0x4000_0000,
            0x4040_0000,
            0x3f80_0000,
            0x3f00_0000,
            7,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn moon_destructor_detaches_and_drops() {
    Diff::new(entry!(0x0063_4ce0, moon::moon_destructor(Ptr)))
        .family(&SKY)
        .goes_by_address(&[0x0066_b0d0, 0x0055_9450, 0x0045_cec0, 0x0096_11e0])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            quiet_all(
                e,
                &[
                    0x0066_b0d0,
                    0x0055_9450,
                    0x0045_cec0,
                    0x0096_11e0,
                    0x00ec_5fce,
                ],
            );
            let parent = object_with(e, 4, &[(0xe8, 0x0000_6000)]);
            e.register(0x0000_6000, |_, _| Ret::default());
            let has_parent = case.word(0) != 0;
            e.register_double(0x0096_11e0, move |_, _| {
                if has_parent {
                    parent.into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            let this = e.mem.alloc(0x7c);
            for offset in [4u32, 8, 0xc, 0x10, 0x14] {
                e.mem.set_u32(this + offset, 0x1000 + offset);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn moon_scalar_deleting_destructor_frees_on_bit_0() {
    Diff::new(entry!(
        0x0063_4cb0,
        moon::moon_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SKY)
    .translation_calls_plainly(&[0x0063_4ce0])
    .goes_by_address(&[
        0x0066_b0d0,
        0x0055_9450,
        0x0045_cec0,
        0x0096_11e0,
        0x0040_1030,
    ])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        quiet_all(
            e,
            &[
                0x0066_b0d0,
                0x0055_9450,
                0x0045_cec0,
                0x0096_11e0,
                0x00ec_5fce,
                0x0040_1030,
            ],
        );
        let this = e.mem.alloc(0x7c);
        for offset in [4u32, 8, 0xc] {
            e.mem.set_u32(this + offset, 0x1000 + offset);
        }
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

// Stars (0063_fd90 to 0064_0020).

const STARS_LAST_POSITION: u32 = 0x011c_ce3c;
const STARS_LAST_POSITION_GUARD: u32 = 0x011c_ce48;
const STARS_FADE_FRACTION: u32 = 0x0101_1588;
const STARS_VISIBLE_ALPHA: u32 = 0x0101_2060;
const STARS_HOURS_PER_DAY: u32 = 0x0103_56d8;
const STARS_ROTATION_FACTOR: u32 = 0x0101_ff48;

#[test]
fn stars_initialize_forwards_to_the_base() {
    Diff::new(entry!(0x0063_fd90, stars::stars_initialize(Ptr, Ptr)))
        .family(&SKY)
        .goes_by_address(&[
            0x00aa_13e0,
            0x00a5_ecb0,
            0x0066_b0d0,
            0x0055_9450,
            0x0043_b370,
        ])
        .inputs(&[Input::Word])
        .setup(|e, _| {
            e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register(0x00a5_ecb0, |e, a| {
                e.mem.set_u32(a[0], 0x0000_6000);
                a[0].into_ret()
            });
            e.register(0x0049_02f0, |_, _| Ret::default());
            e.register(0x0043_b370, |_, _| Ret::default());
            e.register(0x0066_b0d0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            let parent_vtable = e.mem.alloc(0x100);
            e.mem.set_u32(parent_vtable + 0xdc, 0x0000_6004);
            e.register(0x0000_6004, |_, _| Ret::default());
            let parent = e.mem.alloc(8);
            e.mem.set_u32(parent, parent_vtable);
            let this = e.mem.alloc(0x10);
            vec![this, parent]
        })
        .run()
        .assert_same();
}

#[test]
fn stars_destructor_releases_the_stars_node() {
    Diff::new(entry!(0x0063_fd20, stars::stars_destructor(Ptr)))
        .family(&SKY)
        .family(&DISPATCH)
        .goes_by_address(&[0x0066_b0d0])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.register(0x0066_b0d0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            let this = e.mem.alloc(0x10);
            match case.word(0) {
                0 => {}
                1 => {
                    let node = e.mem.alloc(8);
                    e.mem.set_u32(node + 4, 2);
                    e.mem.set_u32(this + 8, node);
                }
                _ => {
                    let node = e.mem.alloc(8);
                    e.mem.set_u32(node + 4, 0);
                    let vtable = e.mem.alloc(8);
                    e.mem.set_u32(vtable + 4, 0x0000_6000);
                    e.register(0x0000_6000, |_, _| Ret::default());
                    e.mem.set_u32(node, vtable);
                    e.mem.set_u32(this + 8, node);
                }
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn stars_scalar_deleting_destructor_frees_on_bit_0() {
    Diff::new(entry!(
        0x0063_fcf0,
        stars::stars_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SKY)
    .family(&DISPATCH)
    .family(&DRAW_F)
    .translation_calls_plainly(&[0x0063_fd20])
    .goes_by_address(&[0x0066_b0d0])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.register(0x0066_b0d0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        let this = e.mem.alloc(0x10);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn stars_load_geometry_loads_one_node() {
    Diff::new(entry!(0x0063_fdb0, stars::stars_load_geometry(Ptr, u32)))
        .family(&DISPATCH)
        .family(&leaf::LEAVES)
        .goes_by_address(&[
            0x0043_b300,
            0x0066_b0d0,
            0x0040_37b0,
            0x0040_37d0,
            0x0040_6f60,
            0x0043_cfd0,
            0x0043_d090,
            0x00c3_a8a0,
            0x0043_b1e0,
            0x0043_b200,
            0x005b_5e40,
            0x0043_aaf0,
            0x0043_ab70,
            0x0049_02f0,
            0x00a5_a040,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            quiet_all(
                e,
                &[
                    0x0066_b0d0,
                    0x0040_37b0,
                    0x0040_37d0,
                    0x0040_6f60,
                    0x0043_cfd0,
                    0x0043_d090,
                    0x0043_ab70,
                    0x0049_02f0,
                    0x00a5_a040,
                    0x005b_5e40,
                    0x0043_b370,
                    0x0000_7000,
                    0x0000_7004,
                    0x0000_7008,
                ],
            );
            let scenario = case.word(0);
            // The model's root comes from the constructor's write of +0xc.
            e.register(0x0043_aaf0, |e, a| {
                e.mem.set_u32(a[0] + 0xc, 0x0000_0e00);
                Ret::default()
            });
            e.register_double(0x00c3_a8a0, move |_, _| {
                u32::from(scenario != 1 && scenario != 3).into_ret()
            });
            e.register_double(0x0043_b1e0, move |_, _| {
                if scenario == 2 {
                    2u32.into_ret()
                } else {
                    1u32.into_ret()
                }
            });
            e.register(0x0043_b200, |_, _| 0x0000_0d00u32.into_ret());
            e.register_double(0x0043_b300, move |_, _| u32::from(scenario == 4).into_ret());
            let this = e.mem.alloc(0x10);
            let root_vtable = e.mem.alloc(0x100);
            e.mem.set_u32(root_vtable + 0xe8, 0x0000_7000);
            e.mem.set_u32(root_vtable + 0xdc, 0x0000_7004);
            let root = e.mem.alloc(4);
            e.mem.set_u32(root, root_vtable);
            e.mem.set_u32(this + 4, root);
            e.mem.set_u32(this + 8, 0x0000_0b00);
            // The stream's object: its vtable slot +0xc answers 0.
            let object_vtable = e.mem.alloc(0x10);
            e.mem.set_u32(object_vtable + 0xc, 0x0000_7008);
            e.map(0x0000_0d00, 4);
            e.mem.set_u32(0x0000_0d00, object_vtable);
            let name = match scenario {
                0 => 0,
                3 => e.mem.alloc(0x10),
                _ => {
                    let name = e.mem.alloc(0x10);
                    e.mem.set_cstr(name, b"stars.nif");
                    name
                }
            };
            vec![this, name]
        })
        .run()
        .assert_same();
}

#[test]
fn stars_update_fades_and_turns_the_field() {
    Diff::new(entry!(0x0064_0020, stars::stars_update(Ptr, u32, u32)))
        .goes_by_address(&[0x0041_6870, 0x0055_9450, 0x0045_0f90, 0x0044_1110])
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Word])
        .setup(|e, case| {
            let scenario = case.word(0);
            quiet_all(
                e,
                &[
                    0x0044_edb0,
                    0x008d_0600,
                    0x0047_6c90,
                    0x0096_6a20,
                    0x0059_5fc0,
                    0x0063_ba30,
                    0x0059_5f50,
                    0x0063_b9b0,
                    0x0063_66b0,
                    0x0045_0f90,
                    0x0057_eef0,
                    0x0045_3470,
                    0x0043_b4a0,
                    0x0045_bb80,
                    0x0086_7de0,
                    0x0040_3e20,
                    0x004b_1520,
                    0x004a_0c10,
                    0x0064_04b0,
                ],
            );
            for (address, size) in [
                (STARS_LAST_POSITION, 12u32),
                (STARS_LAST_POSITION_GUARD, 4),
                (STARS_FADE_FRACTION, 8),
                (STARS_VISIBLE_ALPHA, 8),
                (STARS_HOURS_PER_DAY, 8),
                (STARS_ROTATION_FACTOR, 8),
            ] {
                e.map(address, size);
            }
            e.set_global(STARS_FADE_FRACTION, 0.5f64);
            e.set_global(STARS_VISIBLE_ALPHA, 0.0f64);
            e.set_global(STARS_HOURS_PER_DAY, 24.0f64);
            e.set_global(STARS_ROTATION_FACTOR, 0.25f64);
            e.set_global(
                STARS_LAST_POSITION_GUARD,
                if scenario == 3 { 1u32 } else { 0 },
            );
            let sky = e.mem.alloc(0x138);
            e.mem.set_u32(sky + 0xec, 10.0f32.to_bits());
            e.mem.set_u32(sky + 0xf8, if scenario == 1 { 1 } else { 3 });
            e.mem.set_u32(sky + 0x40, 0x0000_5000);
            e.map(0x0000_5000, 16);
            for word in 0..3u32 {
                e.mem.set_f32(0x0000_5000 + 4 * word, word as f32 + 1.0);
            }
            e.register_double(0x0044_edb0, move |_, _| u32::from(scenario != 0).into_ret());
            e.register(0x0047_6c90, |e, a| e.mem.u32(a[0] + 0xf8).into_ret());
            e.register(0x0096_6a20, |e, a| Ret {
                st0: f64::from(e.mem.f32(a[0] + 0xec)),
                ..Ret::default()
            });
            for (address, value) in [
                (0x0059_5fc0, 6.0f32),
                (0x0063_ba30, 20.0f32),
                (0x0059_5f50, 18.0f32),
                (0x0063_b9b0, 4.0f32),
            ] {
                e.register_double(address, move |_, _| Ret {
                    st0: f64::from(value),
                    ..Ret::default()
                });
            }
            e.register_double(0x0063_66b0, move |_, _| u32::from(scenario != 2).into_ret());
            e.register(0x0057_eef0, |_, _| 0x0000_5000u32.into_ret());
            // The children loop: one child, whose geometry has a type-3 property of kind 0xd.
            let geometry = e.mem.alloc(8);
            let property = e.mem.alloc(0x100);
            let child_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(child_vtable + 0x18, 0x0000_6100);
            let child = e.mem.alloc(8);
            e.mem.set_u32(child, child_vtable);
            e.register_double(0x0000_6100, move |_, _| geometry.into_ret());
            e.register(0x0045_3470, |_, _| 1u32.into_ret());
            e.register_double(0x0043_b4a0, move |_, a| {
                if a[1] == 0 {
                    child.into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            e.register_double(0x00a5_9d30, move |_, _| property.into_ret());
            e.register(0x0044_1110, |_, _| 0xdu32.into_ret());
            e.register(0x0086_7de0, |_, _| 5u32.into_ret());
            e.register(0x0040_3e20, |_, _| 0x0000_5100u32.into_ret());
            e.mem.set_f32(0x0000_5100, 360.0);
            e.mem.set_f32(0x0000_5104, 0.0);
            e.mem.set_f32(0x0000_5108, 0.0);
            e.mem.set_f32(0x0000_510c, 1.0);
            e.register(0x004b_1520, |_, _| Ret {
                st0: 0.5,
                ..Ret::default()
            });
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this + 4, 0x0000_0a00);
            e.mem
                .set_u32(this + 8, if scenario == 2 { 0 } else { 0x0000_0b00 });
            let mut words = vec![this, sky];
            words.extend(case.words().into_iter().skip(1));
            words
        })
        .run()
        .assert_same();
}

const MOON_ATTACH: u32 = 0x0000_10dc;
const MOON_DETACH: u32 = 0x0000_10e8;
const MOON_OBJECT_VTABLE: u32 = 0x0003_0000;

/// The doubles the Moon tests share: pointer access on memory, constructors that
/// answer their block, a node vtable and the scope/string calls silenced.
fn moon_world(e: &mut Engine) {
    e.register(0x0055_9450, |e, a| e.mem.u32(a[0]).into_ret());
    for address in [0x0066_b0d0, 0x0063_3c90] {
        e.register(address, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
    }
    for address in [0x00aa_13e0, 0x0040_1000, 0x00aa_1070] {
        e.register(address, |e, a| e.mem.alloc(a[0]).into_ret());
    }
    for address in [0x00a7_4410, 0x00a5_ecb0, 0x0043_91c0] {
        e.register(address, |e, a| {
            e.mem.set_u32(a[0], MOON_OBJECT_VTABLE);
            a[0].into_ret()
        });
    }
    for address in [0x0041_6870, 0x0045_2dc0, 0x0041_4430] {
        e.register(address, |e, a| {
            for (i, word) in a[1..].iter().enumerate() {
                e.mem.set_u32(a[0] + 4 * i as u32, *word);
            }
            a[0].into_ret()
        });
    }
    let mut slots = vec![0u32; 0x40];
    slots[(0xdc / 4) as usize] = MOON_ATTACH;
    slots[(0xe8 / 4) as usize] = MOON_DETACH;
    e.put_vtable(MOON_OBJECT_VTABLE, &slots);
    quiet_all(
        e,
        &[
            MOON_ATTACH,
            MOON_DETACH,
            0x0040_4eb0,
            0x0040_4ee0,
            0x0045_cec0,
            0x00ec_5fce,
            0x007f_0f60,
            0x0049_02f0,
            0x0049_ed90,
            0x0043_9340,
            0x0043_9390,
            0x0043_9410,
            0x00ba_f3c0,
            0x0043_b370,
            0x0052_4ac0,
            0x004b_c1f0,
            0x0043_fa80,
            0x00b5_7e30,
            0x004a_0c90,
        ],
    );
    e.register(0x0040_1050, |_, _| Ret::default());
    e.register(0x0068_15c0, |_, a| a[0].into_ret());
    e.register(0x005b_5e40, |_, _| Ret::default());
    e.map(0x0101_a6b0, 8);
    e.set_global(0x0101_a6b0, -1.0f64);
    e.map(0x0101_6b78, 4);
    e.mem.set_f32(0x0101_6b78, -std::f32::consts::FRAC_PI_2);
    e.map(0x0102_31a0, 4);
    e.mem.set_f32(0x0102_31a0, 512.0);
}

#[test]
fn moon_initialize_builds_the_quads_and_nodes() {
    Diff::new(entry!(0x0063_4e20, moon::moon_initialize(Ptr, Ptr, u32)))
        .family(&SKY)
        .goes_by_address(&[
            0x0043_b370,
            0x0055_9450,
            0x0066_b0d0,
            0x0063_3c90,
            0x0047_6c90,
            0x0046_dd00,
            0x00aa_13e0,
            0x00a5_ecb0,
            0x0045_cec0,
            0x0068_15c0,
        ])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let mode = match case.word(0) {
                0 => 3,
                1 => 1,
                _ => 2,
            };
            moon_world(e);
            e.register(0x0046_dd00, |_, _| 0x0000_7700u32.into_ret());
            e.register_double(0x0047_6c90, move |_, _| mode.into_ret());
            e.register(0x00a5_9d30, |_, a| (a[0] + 0x80).into_ret());
            e.register(0x00b5_5840, |e, a| {
                e.mem.set_u32(a[2], 0x0000_7e00);
                Ret::default()
            });
            e.register(0x00bb_0180, |_, _| Ret::default());
            let this = e.mem.alloc(0x7c);
            e.mem.set_u32(this + 0x6c, 64);
            let root = e.mem.alloc(0xd0);
            e.mem.set_u32(root, MOON_OBJECT_VTABLE);
            e.mem.set_u32(this + 4, root);
            vec![this, root, 9]
        })
        .run()
        .assert_same();
}

#[test]
fn moon_flag_setters_set_their_bits() {
    Diff::new(entry!(0x0063_5fe0, moon::moon_set_object_flag(Ptr, u8)))
        .family(&SKY)
        .goes_by_address(&[0x0043_b370])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.register(0x0043_b370, |_, _| Ret::default());
            let object = e.mem.alloc(0x40);
            vec![object, case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0063_6000, moon::moon_set_property_flag(Ptr, u8)))
        .family(&SKY)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let object = e.mem.alloc(0x40);
            e.mem.set_u16(object + 0x18, 0x0101);
            vec![object, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn moon_update_moves_and_shows_the_parts() {
    Diff::new(entry!(0x0063_6020, moon::moon_update(Ptr, Ptr, f32)))
        .family(&SKY)
        .translation_calls_plainly(&[0x0063_66d0, 0x0063_67e0])
        .goes_by_address(&[
            0x0043_b370,
            0x0055_9450,
            0x0045_0f90,
            0x0044_1110,
            0x005a_8080,
            0x0047_c850,
            0x0040_ebd0,
            0x0047_6c90,
            0x0045_6630,
            0x0068_15c0,
            0x0043_f8d0,
            0x0063_3c90,
            0x0066_b0d0,
            0x0045_cec0,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::F32])
        .setup(|e, case| {
            let scenario = case.word(0);
            moon_world(e);
            for (address, value) in [
                (0x0102_31b0, f64::from(f32::MAX)),
                (0x0103_56d8, 24.0),
                (0x0101_2638, 60.0),
                (0x0103_c348, 360.0),
                (0x0102_3128, std::f64::consts::PI / 180.0),
                (0x0101_2060, 0.0),
                (0x0104_ed58, 180.0),
            ] {
                e.map(address, 8);
                e.set_global(address, value);
            }
            e.map(0x0102_49d8, 4);
            e.set_global(0x0102_49d8, 90.0f32);
            e.map(0x011d_e45c, 4);
            e.map(0x011c_ca80, 4);
            e.set_global(0x011c_ca80, 2u32);
            e.register(0x0047_c850, |_, _| Ret::default());
            e.register(0x0096_6a20, |_, _| Ret {
                st0: 6.0,
                ..Ret::default()
            });
            e.register(0x0059_bb30, |_, _| Ret::default());
            e.register(0x0084_d030, |_, _| Ret {
                st0: 1.0,
                ..Ret::default()
            });
            e.register(0x0040_ebd0, |_, a| Ret {
                st0: f64::from(f32::from_bits(a[0])),
                ..Ret::default()
            });
            e.register_double(0x0047_6c90, move |_, _| {
                if scenario == 3 {
                    1u32.into_ret()
                } else {
                    3u32.into_ret()
                }
            });
            e.register_double(0x005a_8080, move |_, _| {
                if scenario == 2 {
                    0x0000_6000u32.into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            e.register(0x0045_0f90, |_, _| Ret::default());

            e.register(0x0052_4ac0, |_, _| Ret::default());
            e.register(0x004a_0c90, |_, _| Ret::default());
            e.register(0x0043_f8d0, |_, a| a[1].into_ret());
            let properties = e.mem.alloc(0x100);
            e.mem.set_u32(properties + 0x1c, 0xd);
            e.register_double(0x00a5_9d30, move |_, _| properties.into_ret());
            e.register(0x00b5_5840, |e, a| {
                e.mem.set_u32(a[2], 0x0000_7e00);
                Ret::default()
            });
            let this = e.mem.alloc(0x7c);
            let root = e.mem.alloc(0x40);
            e.mem.set_u32(root, MOON_OBJECT_VTABLE);
            if scenario == 2 {
                e.mem.set_u32(root + 0x30, 0);
            } else {
                e.mem.set_u32(root + 0x30, 0x20);
            }
            for (slot, value) in [
                (4u32, root),
                (8, 0x81),
                (0xc, 0x82),
                (0x10, 0x83),
                (0x14, 0x84),
            ] {
                e.mem.set_u32(this + slot, value);
            }
            e.mem.set_u32(this + 0x58, 20.0f32.to_bits());
            e.mem.set_u32(this + 0x5c, 10.0f32.to_bits());
            e.mem.set_u32(this + 0x60, 5.0f32.to_bits());
            e.mem.set_u32(this + 0x64, 0.5f32.to_bits());
            e.mem.set_u32(this + 0x68, 15.0f32.to_bits());
            // Scenario 3 starts at a full turn, so the second wrap loop runs; the others
            // start below zero, so the first one does.
            e.mem.set_u32(
                this + 0x74,
                if scenario == 3 {
                    360.0f32.to_bits()
                } else {
                    (-280.0f32).to_bits()
                },
            );
            e.mem.set_u32(this + 0x78, 1.0f32.to_bits());
            if scenario == 2 {
                e.mem.set_u32(this + 0x70, 2);
                e.mem.set_u32(this + 0x18 + 2 * 8, 0x0000_7100);
            }
            let sky = e.mem.alloc(0x138);
            let mut words = vec![this, sky];
            words.extend(case.words().into_iter().skip(1));
            words
        })
        .run()
        .assert_same();
}

// Atmosphere (0063_3160 to 0063_3c60).

const SKY_QUAD_FLAG: u32 = 0x011f_941e;
const FOG_COLOR_A: u32 = 0x011f_f8e0;
const FOG_COLOR_B: u32 = 0x011f_f8f0;
const FOG_COLOR_C: u32 = 0x011f_f900;
const COLOR_SCALE_NUMERATOR: u32 = 0x011f_9190;
const COLOR_SCALE_DENOMINATOR: u32 = 0x0104_ebc0;
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;

#[test]
fn atmosphere_fog_setters_store_their_words() {
    Diff::new(entry!(0x0063_3bf0, atmosphere::fog_set_color(Ptr, u32)))
        .family(&SKY)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let fog = e.mem.alloc(0x64);
            let color = e.mem.alloc(12);
            for word in 0..3u32 {
                e.mem
                    .set_u32(color + 4 * word, case.word(0).wrapping_add(word));
            }
            vec![fog, color]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0063_3c20,
        atmosphere::fog_set_water_distances(Ptr, f32, f32)
    ))
    .family(&SKY)
    .inputs(&[Input::F32, Input::F32])
    .setup(|e, case| {
        let fog = e.mem.alloc(0x64);
        let mut words = vec![fog];
        words.extend(case.words());
        words
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0063_3c40, atmosphere::fog_set_height(Ptr, f32)))
        .family(&SKY)
        .inputs(&[Input::F32])
        .setup(|e, case| {
            let fog = e.mem.alloc(0x64);
            let mut words = vec![fog];
            words.extend(case.words());
            words
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0063_3c60,
        atmosphere::fog_set_water_color(Ptr, u32)
    ))
    .family(&SKY)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        let fog = e.mem.alloc(0x64);
        let color = e.mem.alloc(12);
        for word in 0..3u32 {
            e.mem
                .set_u32(color + 4 * word, case.word(0).wrapping_add(word));
        }
        vec![fog, color]
    })
    .run()
    .assert_same();
}

#[test]
fn atmosphere_destructor_drops_every_member() {
    Diff::new(entry!(0x0063_3190, atmosphere::atmosphere_destructor(Ptr)))
        .family(&SKY)
        .goes_by_address(&[0x0066_b0d0, 0x0045_cec0])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.register(0x0066_b0d0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            quiet_all(e, &[0x0045_cec0]);
            let this = e.mem.alloc(0x1c);
            if case.word(0) != 0 {
                for offset in [8u32, 0xc, 0x10, 0x14] {
                    e.mem.set_u32(this + offset, 0x1000 + offset);
                }
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn atmosphere_scalar_deleting_destructor_frees_on_bit_0() {
    Diff::new(entry!(
        0x0063_3160,
        atmosphere::atmosphere_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SKY)
    .translation_calls_plainly(&[0x0063_3190])
    .goes_by_address(&[0x0066_b0d0, 0x0045_cec0, 0x0040_1030])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.register(0x0066_b0d0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        quiet_all(e, &[0x0045_cec0, 0x0040_1030]);
        let this = e.mem.alloc(0x1c);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn atmosphere_initialize_makes_the_quad_and_sets_the_fog() {
    Diff::new(entry!(
        0x0063_3260,
        atmosphere::atmosphere_initialize(Ptr, u32, u32)
    ))
    .goes_by_address(&[
        0x0063_f940,
        0x0044_0460,
        0x00aa_13e0,
        0x00a5_ecb0,
        0x0045_bc00,
        0x0043_b300,
        0x0045_c670,
        0x0055_8310,
        0x0055_9450,
        0x0066_b0d0,
    ])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let scenario = case.word(0);
        quiet_all(
            e,
            &[
                0x00b8_99a0,
                0x0045_c670,
                0x0055_8310,
                0x0055_9450,
                0x0066_b0d0,
                0x0063_f940,
                0x0049_02f0,
                0x0043_c490,
                0x0044_0460,
                0x00aa_13e0,
                0x00a5_ecb0,
                0x0043_cfd0,
                0x0043_d090,
                0x0043_aaf0,
                0x0043_ab70,
                0x005b_5e40,
                0x00b5_5540,
                0x0045_bc00,
                0x0043_b300,
                0x0000_7000,
                0x0000_7004,
                0x0000_7008,
            ],
        );
        e.register(0x0063_f940, |_, a| a[0].into_ret());
        e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(0x0055_9450, |e, a| e.mem.u32(a[0]).into_ret());
        e.register(0x0066_b0d0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        let node_vtable = e.mem.alloc(0x100);
        e.mem.set_u32(node_vtable + 0xdc, 0x0000_7004);
        e.register_double(0x00a5_ecb0, move |e, a| {
            e.mem.set_u32(a[0], node_vtable);
            a[0].into_ret()
        });
        e.register_double(0x00c3_a8a0, move |_, _| u32::from(scenario != 0).into_ret());
        e.register(0x0043_b230, |_, _| 0x0000_7204u32.into_ret());
        e.register(0x0045_bc00, |_, _| 0x0000_0d04u32.into_ret());
        e.register_double(0x0043_b300, move |_, _| u32::from(scenario == 2).into_ret());
        e.map(SKY_QUAD_FLAG, 1);
        e.set_global(SKY_QUAD_FLAG, u8::from(scenario != 0));
        let this = e.mem.alloc(0x1c);
        let root = object_with(e, 4, &[(0xdc, 0x0000_7008)]);
        e.mem.set_u32(this + 4, root);
        e.map(0x0000_7200, 0x1000);
        e.mem.set_u32(0x0000_7200 + 0xc, 0x0000_7000);
        e.mem.set_u32(0x0000_7204, 0x0000_7200);
        e.register_double(0x0000_7000, move |_, _| {
            if scenario == 1 {
                1u32.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.map(0x0000_0b00, 4);
        e.mem.set_u32(0x0000_0b00, 0x0000_7204);

        vec![this, root, 0x5555]
    })
    .run()
    .assert_same();
}

#[test]
fn atmosphere_update_sets_the_fog_and_the_camera() {
    Diff::new(entry!(
        0x0063_35d0,
        atmosphere::atmosphere_update(Ptr, u32, f32)
    ))
    .translation_calls_plainly(&[0x0063_3bf0, 0x0063_3c40, 0x0063_3c20, 0x0063_3c60])
    .goes_by_address(&[
        0x00b5_5520,
        0x0047_6c90,
        0x0092_3000,
        0x006a_b360,
        0x0041_4430,
        0x0063_3b40,
        0x0063_3bf0,
        0x0063_3c40,
        0x0063_3c20,
        0x0063_3c60,
        0x00a6_faf0,
        0x0045_c670,
        0x0055_8310,
        0x0045_bb80,
        0x008d_6f30,
        0x0045_bbe0,
        0x005a_8080,
        0x0055_9450,
        0x0066_29f0,
    ])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6]), Input::F32])
    .setup(|e, case| {
        let scenario = case.word(0);
        quiet_all(
            e,
            &[
                0x00b5_5520,
                0x00b5_5540,
                0x008d_0600,
                0x0047_6c90,
                0x0092_3000,
                0x006a_b360,
                0x0041_4430,
                0x0063_3b40,
                0x0049_ed90,
                0x005b_f9a0,
                0x005b_fbd0,
                0x00a6_faf0,
                0x0045_c670,
                0x0055_8310,
                0x0045_bb80,
                0x008d_6f30,
                0x0045_bbe0,
                0x005a_8080,
                0x0062_4700,
                0x0050_d100,
                0x009c_1a50,
                0x005a_8080,
                0x004e_45e0,
                0x009a_5480,
                0x0057_b0a0,
                0x0050_7700,
            ],
        );
        e.register(0x0045_bbe0, |_, a| (a[0] + 0xdc).into_ret());
        for (address, size) in [
            (SKY_QUAD_FLAG, 1u32),
            (FOG_COLOR_A, 16),
            (FOG_COLOR_B, 16),
            (FOG_COLOR_C, 16),
            (COLOR_SCALE_NUMERATOR, 4),
            (COLOR_SCALE_DENOMINATOR, 8),
            (PLAYER_CHARACTER, 4),
        ] {
            e.map(address, size);
        }
        e.set_global(SKY_QUAD_FLAG, if scenario == 4 { 1u8 } else { 0 });
        e.set_global(COLOR_SCALE_NUMERATOR, 3.0f32);
        e.set_global(COLOR_SCALE_DENOMINATOR, 2.0f64);
        e.register(0x0041_4430, |e, a| {
            for word in 0..4u32 {
                e.mem.set_u32(a[0] + 4 * word, a[1 + word as usize]);
            }
            a[0].into_ret()
        });
        e.register(0x0063_3b40, |e, a| {
            let factor = f32::from_bits(a[2]);
            for word in 0..3u32 {
                let value = e.mem.f32(a[0] + 4 * word) * factor;
                e.mem.set_f32(a[1] + 4 * word, value);
            }
            a[1].into_ret()
        });
        let player = if scenario == 4 { 0x0000_9000 } else { 0 };
        e.set_global(PLAYER_CHARACTER, player);
        e.register_double(0x008d_6f30, move |_, _| {
            if player != 0 {
                0x0000_9100u32.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register(0x0045_c670, |_, _| 0x0000_9200u32.into_ret());
        e.register(0x0055_8310, |_, _| 0x0000_9300u32.into_ret());
        e.map(0x0000_9304, 4);
        e.mem.set_f32(0x0000_9304, 1000.0);
        e.register(0x0045_bb80, |_, _| 0x0000_9304u32.into_ret());
        e.register_double(0x0057_b0a0, move |_, _| Ret {
            st0: if scenario == 4 { 2000.0 } else { 0.0 },
            ..Ret::default()
        });
        let sky = e.mem.alloc(0x138);
        e.mem.set_u32(
            sky + 0xf8,
            match scenario {
                2 | 3 => 1,
                _ => 3,
            },
        );
        for (i, offset) in [0x3cu32, 0x48, 0x90, 0x9c].into_iter().enumerate() {
            for word in 0..3u32 {
                e.mem
                    .set_f32(sky + offset + 4 * word, (i * 10) as f32 + word as f32);
            }
        }
        for (i, value) in [100.0f32, 200.0, 300.0, 400.0].into_iter().enumerate() {
            e.mem.set_f32(sky + 0xd4 + 4 * i as u32, value);
        }
        // The near distance equal to the far one: the flag test's boundary.
        if scenario == 5 {
            e.mem.set_f32(sky + 0xd4, 200.0);
        }
        e.mem.set_f32(sky + 0xe4, 7.5);
        e.mem.set_f32(sky + 0xe8, 2.0);
        e.mem.set_u32(sky + 0xb4, 0x3f80_0000);
        e.register(0x0047_6c90, |e, a| e.mem.u32(a[0] + 0xf8).into_ret());
        for (address, offset) in [
            (0x0062_4700, 0x48u32),
            (0x0050_d100, 0x9c),
            (0x009c_1a50, 0x90),
            (0x005a_8080, 0x3c),
            (0x0092_3000, 0xd4),
            (0x006a_b360, 0xb4),
        ] {
            e.register_double(address, move |_, a| (a[0] + offset).into_ret());
        }
        e.register(0x004e_45e0, |e, a| Ret {
            st0: f64::from(e.mem.f32(a[0] + 0xe8)),
            ..Ret::default()
        });
        e.register(0x009a_5480, |e, a| Ret {
            st0: f64::from(e.mem.f32(a[0] + 0xe4)),
            ..Ret::default()
        });
        // The camera holder: its slot +0x100 answers the far plane, its +0xac the camera,
        // whose frustum at +0xdc has seven words.
        let holder_vtable = e.mem.alloc(0x108);
        e.mem.set_u32(holder_vtable + 0x100, 0x0000_7b00);
        e.register(0x0000_7b00, |_, _| Ret {
            st0: 8000.0,
            ..Ret::default()
        });
        let camera = e.mem.alloc(0x100);
        e.map(0x0000_9200, 4);
        e.mem.set_u32(0x0000_9200, holder_vtable);
        let holder = 0x0000_9200;
        e.mem.set_u32(holder + 0xac, camera);
        let _ = holder;
        for word in 0..7u32 {
            e.mem
                .set_f32(camera + 0xdc + 4 * word, word as f32 * 1000.0);
        }
        if scenario == 6 {
            // The frustum's far plane equal to the holder's: the early return.
            e.mem.set_f32(camera + 0xdc + 0x14, 8000.0);
            e.register_double(0x0066_29f0, move |_, _| camera.into_ret());
        }
        let this = e.mem.alloc(0x1c);
        let fog = e.mem.alloc(0x64);
        e.mem
            .set_u32(this + 8, if scenario == 3 { 0 } else { 0x0000_9400 });
        e.mem
            .set_u32(this + 0xc, if scenario == 1 { 0 } else { fog });
        e.mem
            .set_u8(this + 0x18, u8::from(matches!(scenario, 2 | 4 | 6)));
        let mut words = vec![this, sky];
        words.extend(case.words().into_iter().skip(1));
        words
    })
    .run()
    .assert_same();
}

#[test]
fn sky_constructor_sets_the_defaults() {
    Diff::new(entry!(0x0063_9d40, run_00639ce0::sky_construct(Ptr) -> Ptr))
        .family(&SKY)
        .translation_calls_plainly(&[0x0063_a030])
        .goes_by_address(&[
            0x0068_15c0,
            0x0041_6870,
            0x0040_1050,
            0x0063_3c90,
            0x0066_b0d0,
            0x0040_1000,
            0x0040_3e20,
        ])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let failed = case.word(0) != 0;
            quiet_all(
                e,
                &[
                    0x0063_3c90,
                    0x0066_b0d0,
                    0x0040_1050,
                    0x0040_1000,
                    0x0096_a2d0,
                    0x0040_3e20,
                ],
            );
            e.register(0x0063_3c90, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                a[0].into_ret()
            });
            e.register(0x0066_b0d0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            e.register(0x0068_15c0, |_, a| a[0].into_ret());
            e.register_double(0x0040_1000, move |_, _| {
                if failed {
                    Ret::default()
                } else {
                    0x0000_0800u32.into_ret()
                }
            });
            for (address, value) in [
                (0x0101_7b78, 10.0f32),
                (0x0101_8f7c, 13.0),
                (0x0104_ede4, 0.5),
            ] {
                e.map(address, 4);
                e.mem.set_f32(address, value);
            }
            e.map(0x011a_9b7c, 12);
            for word in 0..3u32 {
                e.mem.set_u32(0x011a_9b7c + 4 * word, 0x10 + word);
            }
            let setting = e.mem.alloc(8);
            e.mem.set_f32(setting + 4, 7.0);
            e.register_double(0x0040_3e20, move |_, _| (setting + 4).into_ret());
            let this = e.mem.alloc(0x138);
            vec![this]
        })
        .run()
        .assert_same();
}

const POINTER_ASSIGN: u32 = 0x0066_b0d0;
const POINTER_DESTRUCT: u32 = 0x0045_cec0;
const PARENT_DETACH: u32 = 0x0000_9000;
const ACCUMULATOR_011AE5D0: u32 = 0x011a_e5d0;
const RANDOM_DIVISOR_01029790: u32 = 0x0102_9790;
const RANDOM_FACTOR_01011590: u32 = 0x0101_1590;
const RANDOM_ADDEND_0101A6B0: u32 = 0x0101_a6b0;
const RAND: u32 = 0x00ec_adb8;
const TABLE_DIVISOR_011CCB34: u32 = 0x011c_cb34;
const TABLE_NUMERATOR_01028338: u32 = 0x0102_8338;
const TABLE_011F52E0: u32 = 0x011f_52e0;
const TABLE_011F4AE0: u32 = 0x011f_4ae0;
const FTOL: u32 = 0x00ec_62c0;
const ARRAY_COUNT_00658930: u32 = 0x0065_8930;
const ESIZE_009938B0: u32 = 0x0099_38b0;
const NI_OBJECT_CONSTRUCTOR: u32 = 0x00a5_d3a0;
const MEMBER_INIT_00540830: u32 = 0x0054_0830;
const MEMBER_INIT_005E03D0: u32 = 0x005e_03d0;
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x0040_1050;
const ALLOCATE_00401000: u32 = 0x0040_1000;

/// A world for the precipitation plumbing: pointer helpers as plain memory moves, a parent
/// whose detach slot is a double.
fn precipitation_world(e: &mut Engine) -> u32 {
    e.register(POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register(POINTER_DESTRUCT, |_, _| Ret::default());
    e.register(OPERATOR_DELETE, |_, _| Ret::default());
    e.register(PARENT_DETACH, |_, _| Ret::default());
    let vtable = e.mem.alloc(0x100);
    e.mem.set_u32(vtable + 0xe8, PARENT_DETACH);
    e.mem.set_u32(vtable + 0xdc, PARENT_DETACH);
    let parent = e.mem.alloc(0x10);
    e.mem.set_u32(parent, vtable);
    parent
}

#[test]
fn precipitation_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x0063_6af0,
        sky_precipitation::precipitation_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SKY)
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0066_b0d0, 0x0045_cec0, 0x0040_1030])
    .translation_calls_plainly(&[0x0063_6b20])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        precipitation_world(e);
        let this = e.mem.alloc(0x18);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn precipitation_destructor_clears_both_roots() {
    Diff::new(entry!(
        0x0063_6b20,
        sky_precipitation::precipitation_destructor(Ptr)
    ))
    .family(&SKY)
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0066_b0d0, 0x0045_cec0])
    .setup(|e, _| {
        precipitation_world(e);
        let this = e.mem.alloc(0x18);
        e.mem.set_u32(this + 4, 0x11);
        e.mem.set_u32(this + 8, 0x22);
        e.mem.set_u32(this + 0x14, 0x33);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn precipitation_parent_comes_from_the_global_pointer() {
    Diff::new(entry!(
        0x0063_6bb0,
        sky_precipitation::set_parent_from_global(Ptr)
    ))
    .family(&SKY)
    .goes_by_address(&[0x0054_f4f0])
    .setup(|e, _| {
        e.register(0x0054_f4f0, |_, _| 0x4444u32.into_ret());
        let this = e.mem.alloc(0x18);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn precipitation_adds_to_the_accumulator() {
    Diff::new(entry!(
        0x0063_77c0,
        sky_precipitation::add_to_accumulator(f32)
    ))
    .family(&SKY)
    .inputs(&[Input::F32])
    .setup(|e, case| {
        e.map(ACCUMULATOR_011AE5D0, 4);
        e.mem.set_f32(ACCUMULATOR_011AE5D0, 1.5);
        let mut words = vec![];
        words.extend(case.words());
        words
    })
    .run()
    .assert_same();
}

#[test]
fn precipitation_member_at_c8() {
    Diff::new(entry!(0x0063_77e0, sky_precipitation::member_at_c8(Ptr) -> Ptr))
        .family(&SKY)
        .inputs(&[Input::Word])
        .setup(|_, case| vec![case.word(0)])
        .run()
        .assert_same();
}

#[test]
fn precipitation_flush_all_detaches_both_roots() {
    Diff::new(entry!(
        0x0063_7800,
        sky_precipitation::precipitation_flush_all(Ptr<Precipitation>)
    ))
    .family(&SKY)
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0066_b0d0])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let parent = precipitation_world(e);
        let this = e.mem.alloc(0x18);
        e.mem.set_u32(this + 0xc, parent);
        if case.word(0) >= 1 {
            e.mem.set_u32(this + 4, 0x44);
        }
        if case.word(0) == 2 {
            e.mem.set_u32(this + 8, 0x88);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn precipitation_angle_tables_read_the_masked_index() {
    Diff::new(entry!(
        0x0063_9730,
        sky_precipitation::angle_tables(f32, Ptr, Ptr)
    ))
    .family(&SKY)
    .goes_by_address(&[FTOL])
    .inputs(&[Input::F32])
    .setup(|e, case| {
        for page in [0x011c_c000, 0x0102_8000, 0x011f_4000, 0x011f_5000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(TABLE_DIVISOR_011CCB34, 2.0);
        e.mem.set_f64(TABLE_NUMERATOR_01028338, 512.0);
        for index in [0u32, 0x10, 0x1ff] {
            e.mem.set_u32(TABLE_011F52E0 + 4 * index, index | 0x1000);
            e.mem.set_u32(TABLE_011F4AE0 + 4 * index, index | 0x2000);
        }
        e.register(FTOL, |_, a| {
            (f64::take(a, &mut 0).trunc() as i32 as u32).into_ret()
        });
        let first = e.mem.alloc(4);
        let second = e.mem.alloc(4);
        let mut words = case.words();
        words.extend([first, second]);
        words
    })
    .run()
    .assert_same();
}

#[test]
fn precipitation_random_helpers() {
    Diff::new(entry!(0x0063_97b0, sky_precipitation::random() -> u32))
        .family(&SKY)
        .goes_by_address(&[RAND])
        .setup(|e, _| {
            e.register(RAND, |_, _| 0x8000_0001u32.into_ret());
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0063_9780, sky_precipitation::random_fraction() -> f32))
        .family(&SKY)
        .goes_by_address(&[RAND])
        .translation_calls_plainly(&[0x0063_97b0])
        .setup(|e, _| {
            random_doubles(e);
            e.register(RAND, |_, _| 16384u32.into_ret());
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0063_97c0, sky_precipitation::random_scaled() -> f32))
        .family(&SKY)
        .goes_by_address(&[RAND])
        .translation_calls_plainly(&[0x0063_97b0])
        .setup(|e, _| {
            random_doubles(e);
            e.register(RAND, |_, _| 16384u32.into_ret());
            vec![]
        })
        .run()
        .assert_same();
}

fn random_doubles(e: &mut Engine) {
    for (addr, value) in [
        (RANDOM_DIVISOR_01029790, 32767.0f64),
        (RANDOM_FACTOR_01011590, 2.0),
        (RANDOM_ADDEND_0101A6B0, -1.0),
    ] {
        e.map(addr, 8);
        e.mem.set_u64(addr, value.to_bits());
    }
}

#[test]
fn precipitation_stores_the_made_point() {
    Diff::new(entry!(
        0x0063_97f0,
        sky_precipitation::store_point(Ptr, f32, f32, f32)
    ))
    .family(&SKY)
    .family(&leaf::LEAVES)
    .inputs(&[Input::F32, Input::F32, Input::F32])
    .setup(|e, case| {
        let this = e.mem.alloc(12);
        let mut words = vec![this];
        words.extend(case.words());
        words
    })
    .allow_nan_payloads()
    .run()
    .assert_same();
}

#[test]
fn precipitation_additional_geometry_data() {
    Diff::new(entry!(
        0x0063_9830,
        sky_precipitation::additional_geometry_data_construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .family(&SKY)
    .goes_by_address(&[
        NI_OBJECT_CONSTRUCTOR,
        MEMBER_INIT_00540830,
        MEMBER_INIT_005E03D0,
        VECTOR_CONSTRUCTOR_ITERATOR,
        ALLOCATE_00401000,
    ])
    .inputs(&[Input::Word, Input::Of(&[0, 4, 0x1000_0000]), Input::Word])
    .setup(|e, case| {
        e.register(NI_OBJECT_CONSTRUCTOR, |_, _| Ret::default());
        e.register(MEMBER_INIT_00540830, |_, _| Ret::default());
        e.register(MEMBER_INIT_005E03D0, |_, _| Ret::default());
        e.register(VECTOR_CONSTRUCTOR_ITERATOR, |_, _| Ret::default());
        e.register(ALLOCATE_00401000, |_, _| 0x5000u32.into_ret());
        let this = e.mem.alloc(0x40);
        vec![this, case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn precipitation_mode_bits() {
    Diff::new(entry!(0x0063_99e0, sky_precipitation::mode_bits(Ptr, u32) -> u8))
        .family(&SKY)
        .inputs(&[Input::Word, Input::Of(&[0, 1, 0x4000, 0xffff_ffff])])
        .setup(|_, case| vec![case.word(0), case.word(1)])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0063_99a0,
        sky_precipitation::set_mode_bits(Ptr, u32)
    ))
    .family(&SKY)
    .translation_calls_plainly(&[0x0063_99e0])
    .inputs(&[Input::Of(&[0, 1, 0x4000])])
    .setup(|e, case| {
        let this = e.mem.alloc(4);
        e.mem.set_u8(this, 0xf5);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0063_9940, sky_precipitation::clear_and_set_mode(Ptr) -> Ptr))
        .family(&SKY)
        .translation_calls_plainly(&[0x0063_99a0, 0x0063_99e0])
        .inputs(&[Input::Word])
        .setup(|e, _case| {
            let this = e.mem.alloc(0x20);
            for offset in (0..0x1c).step_by(4) {
                e.mem.set_u32(this + offset, 0xdead_beef);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn precipitation_masked_bits() {
    Diff::new(entry!(0x0063_9a10, sky_precipitation::low_three_bits(Ptr) -> u32))
        .family(&SKY)
        .translation_calls_plainly(&[0x0063_9a30])
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let this = e.mem.alloc(0xb0);
            e.mem.set_u16(this + 0xac, case.word(0) as u16);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0063_9a30, sky_precipitation::masked_bits(
        Ptr, u32, u32
    ) -> i32))
    .family(&SKY)
    .inputs(&[
        Input::Word,
        Input::Of(&[0xffff_ff00, 0xffff, 7]),
        Input::Of(&[0, 4, 0x1_0024]),
    ])
    .setup(|e, case| {
        let this = e.mem.alloc(0xb0);
        e.mem.set_u16(this + 0xac, case.word(0) as u16);
        vec![this, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn precipitation_indexed_pointers_check_the_count() {
    Diff::new(entry!(0x0063_9a60, sky_precipitation::element_at_18(Ptr, u32) -> u32))
        .family(&SKY)
        .family(&leaf::LEAVES)
        .goes_by_address(&[ARRAY_COUNT_00658930])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.register(ARRAY_COUNT_00658930, |_, _| 2u32.into_ret());
            let this = e.mem.alloc(0x40);
            let elements = e.mem.alloc(16);
            for index in 0..3u32 {
                e.mem.set_u32(this + 0x18 + 4 * index, elements + 4 * index);
                e.mem.set_u32(elements + 4 * index, 0x8000_0000 + index);
            }
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0063_9ac0, sky_precipitation::element_at_54(Ptr, u32) -> u32))
        .family(&SKY)
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&[0x0063_9b00])
        .goes_by_address(&[ESIZE_009938B0])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.register(ESIZE_009938B0, |_, _| 2u16.into_ret());
            let this = e.mem.alloc(0x60);
            let elements = e.mem.alloc(16);
            for index in 0..3u32 {
                e.mem.set_u32(this + 0x54 + 4 * index, elements + 4 * index);
                e.mem.set_u32(elements + 4 * index, 0x9000_0000 + index);
            }
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn precipitation_count_at_54_goes_to_the_callee() {
    Diff::new(entry!(0x0063_9b00, sky_precipitation::count_at_54(Ptr) -> u16))
        .family(&SKY)
        .goes_by_address(&[ESIZE_009938B0])
        .inputs(&[Input::Word])
        .setup(|e, case| {
            e.register(ESIZE_009938B0, |_, a| (a[0] | 0x50000u32).into_ret());
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn precipitation_float_and_word_getters() {
    Diff::new(entry!(0x0063_9aa0, sky_precipitation::float_at_48(Ptr) -> f32))
        .family(&SKY)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let this = e.mem.alloc(0x60);
            e.mem.set_u32(this + 0x48, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0063_9b20, sky_precipitation::float_at_5c(Ptr) -> f32))
        .family(&SKY)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let this = e.mem.alloc(0x60);
            e.mem.set_u32(this + 0x5c, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0063_9b40, sky_precipitation::word_at_3c(Ptr) -> u32))
        .family(&SKY)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x3c, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

const ACCUMULATOR_CONSTRUCT: u32 = 0x00b6_60d0;
const PICK_DESTRUCT: u32 = 0x00e9_8fa0;
const ACCUMULATOR_FLOAT: u32 = 0x0050_8050;

#[test]
fn sun_constructor() {
    Diff::new(entry!(0x0064_04f0, sky_sun::sun_construct(Ptr) -> Ptr))
        .family(&SKY)
        .goes_by_address(&[0x00aa_13e0, 0x0063_3c90, 0x0066_b0d0])
        .setup(|e, _| {
            quiet_all(e, &[0x0063_3c90, 0x0066_b0d0]);
            e.register(0x00aa_13e0, |_, _| 0x0060_0000u32.into_ret());
            e.register(ACCUMULATOR_CONSTRUCT, |_, _| 0x0060_1000u32.into_ret());
            let this = e.mem.alloc(0x2c);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn sun_destructor_and_scalar_deleting_destructor() {
    Diff::new(entry!(0x0064_06a0, sky_sun::sun_destructor(Ptr)))
        .family(&SKY)
        .family(&SCENE)
        .family(&DISPATCH)
        .family(&DRAW_F)
        .translation_calls_plainly(&[0x0064_07e0])
        .setup(|e, _| {
            e.register(PICK_DESTRUCT, |_, _| Ret::default());
            let this = e.mem.alloc(0x2c);
            let pick = e.mem.alloc(0x34);
            e.mem.set_u32(this + 0x18, pick);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0064_0670,
        sky_sun::sun_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SKY)
    .family(&SCENE)
    .family(&DISPATCH)
    .family(&DRAW_F)
    .translation_calls_plainly(&[0x0064_06a0, 0x0064_07e0])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = e.mem.alloc(0x2c);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn pick_deleting_destructor_frees_on_bit_0() {
    Diff::new(entry!(
        0x0064_07e0,
        sky_sun::pick_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SKY)
    .family(&DRAW_F)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.register(PICK_DESTRUCT, |_, _| Ret::default());
        let this = e.mem.alloc(0x34);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn sun_sky_flag_4() {
    Diff::new(entry!(0x0064_2680, sky_sun::sky_flag_4(u32) -> u32))
        .family(&SKY)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let sky = e.mem.alloc(0x138);
            e.mem.set_u32(sky + 0x118, case.word(0));
            vec![sky]
        })
        .run()
        .assert_same();
}

#[test]
fn sun_accumulator_float() {
    Diff::new(entry!(0x0064_27c0, sky_sun::accumulator_float(Ptr) -> f32))
        .family(&SKY)
        .goes_by_address(&[0x0055_9450, 0x0040_4eb0, 0x0040_4ee0])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            quiet_all(e, &[0x0040_4eb0, 0x0040_4ee0]);
            e.register(0x0055_9450, |e, a| e.mem.u32(a[0]).into_ret());
            e.register(ACCUMULATOR_FLOAT, |_, _| Ret {
                st0: 1.25,
                ..Ret::default()
            });
            let this = e.mem.alloc(0x2c);
            if case.word(0) != 0 {
                e.mem.set_u32(this + 0x28, 0x7000);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

// Precipitation's loads (0063_6bd0 and 0063_6c40).

const PRECIPITATION_MODEL_LOADER: u32 = 0x011c_3b3c;

#[test]
fn precipitation_load_queues_an_accepted_model() {
    Diff::new(entry!(
        0x0063_6bd0,
        sky_precipitation::precipitation_load(Ptr<Precipitation>, Ptr)
    ))
    .family(&SKY)
    .translation_calls_plainly(&[0x0063_6c40])
    .goes_by_address(&[0x0055_9450])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let scenario = case.word(0);
        quiet_all(
            e,
            &[
                0x0048_cee0,
                0x0044_4040,
                0x0044_7080,
                0x0045_cec0,
                0x0066_b0d0,
                0x006e_5cc0,
            ],
        );
        e.register(0x0055_9450, |e, a| e.mem.u32(a[0]).into_ret());
        e.map(PRECIPITATION_MODEL_LOADER, 4);
        e.set_global(PRECIPITATION_MODEL_LOADER, 0x7777u32);
        e.register_double(0x0048_cee0, move |_, _| u32::from(scenario == 0).into_ret());
        let path = e.mem.alloc(4);
        e.register_double(0x0000_5150, move |_, _| path.into_ret());
        let model = e.mem.alloc(0x20);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x14, 0x0000_5150);
        e.mem.set_u32(model, vtable);
        let this = e.mem.alloc(0x18);
        if scenario == 2 {
            e.mem.set_u32(this + 8, 0x99);
        }
        vec![this, model]
    })
    .run()
    .assert_same();
}

#[test]
fn precipitation_load_ov2_rotates_the_roots_and_builds_children() {
    Diff::new(entry!(
        0x0063_6c40,
        sky_precipitation::precipitation_load_ov2(Ptr<Precipitation>, Ptr)
    ))
    .family(&SKY)
    .goes_by_address(&[0x0055_9450, 0x0066_b0d0, 0x00a5_ecb0, 0x00aa_13e0])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let scenario = case.word(0);
        quiet_all(
            e,
            &[
                0x0066_b0d0,
                0x006e_5cc0,
                0x0043_d410,
                0x0040_c110,
                0x00a5_a040,
                0x0040_4dc0,
                0x0045_3470,
                0x0043_b4a0,
                0x0045_bc00,
                0x0065_3270,
                0x0046_1130,
                0x0043_b230,
            ],
        );
        e.register(0x0055_9450, |e, a| e.mem.u32(a[0]).into_ret());
        e.register(0x0066_b0d0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
        e.map(PRECIPITATION_MODEL_LOADER, 4);
        e.set_global(PRECIPITATION_MODEL_LOADER, 0x7777u32);
        let parent_vtable = e.mem.alloc(0x100);
        e.mem.set_u32(parent_vtable + 0xdc, 0x0000_7000);
        e.mem.set_u32(parent_vtable + 0xe8, 0x0000_7004);
        e.register(0x0000_7000, |_, _| Ret::default());
        e.register(0x0000_7004, |_, _| Ret::default());
        let parent = e.mem.alloc(8);
        e.mem.set_u32(parent, parent_vtable);
        let this = e.mem.alloc(0x18);
        e.mem.set_u32(this + 0xc, parent);
        let path = e.mem.alloc(0x10);
        if scenario != 1 {
            e.mem.set_cstr(path, b"Sky\\Rain.NIF");
        }
        if scenario == 2 {
            e.mem.set_u32(this + 4, 0xaaaa);
        }
        let loaded_vtable = e.mem.alloc(0x100);
        e.mem.set_u32(loaded_vtable + 0xa4, 0x0000_7200);
        e.register(0x0000_7200, |_, _| Ret::default());
        let loaded = e.mem.alloc(8);
        e.mem.set_u32(loaded, loaded_vtable);
        let child_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(child_vtable + 0xc, 0x0000_7204);
        e.register(0x0000_7204, |e, a| e.mem.u32(a[0] + 4).into_ret());
        let first = e.mem.alloc(8);
        e.mem.set_u32(first, child_vtable);
        e.mem.set_u32(first + 4, 0x6000);
        let second = e.mem.alloc(8);
        e.mem.set_u32(second, child_vtable);
        e.register_double(0x0044_7080, move |_, _| {
            if scenario == 0 {
                loaded.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register(0x0040_4dc0, |_, _| 1u32.into_ret());
        e.register_double(0x00a5_ecb0, move |e, a| {
            e.mem.set_u32(a[0], parent_vtable);
            a[0].into_ret()
        });
        e.register(0x0045_3470, |_, _| 2u32.into_ret());
        e.register_double(0x0043_b4a0, move |_, a| {
            [first, second][a[1] as usize].into_ret()
        });
        e.register(0x0045_bc00, |_, a| (a[0] + 1).into_ret());
        e.register(0x0065_3270, |_, a| a[1].into_ret());
        e.register(0x0046_1130, |_, _| 0x8888u32.into_ret());
        e.register(0x0043_b230, |_, _| 0u32.into_ret());
        e.mem.set_u32(this + 0x10, 5.0f32.to_bits());
        vec![this, path]
    })
    .run()
    .assert_same();
}

#[test]
fn precipitation_update_reloads_and_scales() {
    Diff::new(entry!(
        0x0063_6ed0,
        sky_precipitation::precipitation_update(Ptr<Precipitation>, f32)
    ))
    .family(&SKY)
    .translation_calls_plainly(&[0x0063_77e0, 0x0063_6c40, 0x0063_6bd0])
    .goes_by_address(&[
        0x0046_dd00,
        0x0047_6c90,
        0x0044_edb0,
        0x0082_5c00,
        0x0047_c850,
        0x0045_0f90,
        0x0066_b0d0,
        0x0055_9450,
        0x0044_1110,
        0x0063_3c90,
    ])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        let scenario = case.word(0);
        quiet_all(
            e,
            &[
                0x0046_dd00,
                0x0047_6c90,
                0x0044_edb0,
                0x0082_5c00,
                0x0064_47d0,
                0x004e_d230,
                0x0047_c850,
                0x0045_0f90,
                0x0066_b0d0,
                0x0055_9450,
                0x006e_5cc0,
                0x0048_cee0,
                0x0040_4dc0,
                0x0043_d410,
                0x0040_c110,
                0x0044_72a0,
                0x0045_a5e0,
                0x0045_3470,
                0x0043_b4a0,
                0x0045_bc00,
                0x0065_3270,
                0x0046_1130,
                0x0043_b230,
                0x00a5_9d30,
                0x0045_67e0,
                0x005f_5f80,
                0x004a_8ae0,
                0x0054_95f0,
                0x0000_7000,
                0x0000_7004,
                0x0000_7100,
            ],
        );
        for (address, size) in [
            (0x0101_2070, 8u32),
            (0x0102_31e0, 4),
            (0x0101_7d00, 4),
            (0x011d_e45c, 4),
            (0x011d_ea3c, 4),
            (0x011a_e5d0, 4),
            (0x011c_3b3c, 4),
        ] {
            e.map(address, size);
        }
        e.set_global(0x0101_2070, 1.0f64);
        e.mem.set_f32(0x0102_31e0, 0.25);
        e.mem.set_f32(0x0101_7d00, 0.001);
        e.set_global(0x011c_3b3c, 0x7777u32);
        let sky = e.mem.alloc(0x138);
        e.register_double(0x0046_dd00, move |_, _| sky.into_ret());
        e.register_double(0x0047_6c90, move |_, _| {
            if scenario == 1 { 1u32 } else { 2 }.into_ret()
        });
        e.register_double(0x0064_47d0, move |_, _| Ret {
            st0: if scenario == 1 { 0.75 } else { 0.5 },
            ..Ret::default()
        });
        e.register_double(0x004e_d230, |_, a| Ret {
            st0: if a[1] == 6 { 0.5 } else { 2.0 },
            ..Ret::default()
        });
        e.register_double(0x0047_c850, move |_, _| u32::from(scenario == 0).into_ret());
        e.register(0x0045_0f90, |_, _| Ret::default());
        e.register(0x0066_b0d0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        e.register(0x0055_9450, |e, a| e.mem.u32(a[0]).into_ret());
        e.register(0x0043_b230, |_, _| 0u32.into_ret());

        // The weather's model, at weather + 0xc8: its path is empty, and a second path
        // for the queued model that doesn't match it.
        let weather = e.mem.alloc(0x100);
        let model_vtable = e.mem.alloc(0x20);
        let empty_path = e.mem.alloc(4);
        let other_path = e.mem.alloc(4);
        e.register_double(0x0000_7000, move |_, _| empty_path.into_ret());
        e.register_double(0x0000_7004, move |_, _| other_path.into_ret());
        e.mem.set_u32(model_vtable + 0x14, 0x0000_7000);
        e.mem.set_u32(weather + 0xc8, model_vtable);
        e.register_double(0x0044_edb0, move |_, _| {
            if scenario == 0 {
                0u32.into_ret()
            } else {
                weather.into_ret()
            }
        });

        // The parent node: detach (+0xe8) and attach (+0xdc).
        let parent_vtable = e.mem.alloc(0x100);
        e.mem.set_u32(parent_vtable + 0xe8, 0x0000_7100);
        e.mem.set_u32(parent_vtable + 0xdc, 0x0000_7104);
        e.register(0x0000_7104, |_, _| Ret::default());
        let parent = e.mem.alloc(8);
        e.mem.set_u32(parent, parent_vtable);
        let this = e.mem.alloc(0x18);
        e.mem.set_u32(this + 0xc, parent);
        if scenario >= 2 {
            // pQueuedModel (+0x14) set: its path matches the weather model's, except in
            // scenario 4 where the model test tells them apart.
            let queued_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(queued_vtable + 0x14, 0x0000_7000);
            let queued = e.mem.alloc(8);
            e.mem.set_u32(queued, queued_vtable);
            e.mem.set_u32(this + 0x14, queued);
            // Scenario 2 finds the model (the reload inside the find); 3 and 4 don't
            // match, so the queued model is replaced.
            e.register_double(0x0044_72a0, move |_, _| u32::from(scenario == 2).into_ret());
            if scenario == 3 {
                e.register(0x0040_4dc0, |_, _| 1u32.into_ret());
            }
            if scenario == 4 {
                e.register_double(0x0048_cee0, move |_, a| {
                    u32::from(a[0] == queued).into_ret()
                });
            }
        }
        if scenario == 0 {
            e.mem.set_u32(this + 8, 0xbbbb);
        } else {
            e.mem.set_u32(this + 4, 0xc000);
            // The root's children: one with a kind-0x12 property, then none.
            e.register_double(0x0043_b4a0, |_, a| {
                if a[1] == 0 {
                    0xd000u32.into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            e.register(0x00a5_9d30, |_, _| 0xe000u32.into_ret());
            e.register(0x0044_1110, |_, _| 0x12u32.into_ret());
            let data_vtable = e.mem.alloc(0x100);
            e.mem.set_u32(data_vtable + 0x8c, 0x0000_7200);
            e.mem.set_u32(data_vtable + 0xa4, 0x0000_7204);
            e.mem.set_u32(data_vtable + 0xa8, 0x0000_7208);
            e.register(0x0000_7200, |_, _| Ret::default());
            e.register(0x0000_7204, |_, _| Ret::default());
            e.register(0x0000_7208, |_, _| 7u32.into_ret());
            let data = e.mem.alloc(8);
            e.mem.set_u32(data, data_vtable);
            e.register_double(0x0054_95f0, move |_, _| data.into_ret());
            e.register(0x0045_67e0, |_, _| 100u32.into_ret());
            e.register(0x005f_5f80, |_, _| 10u32.into_ret());
            e.register(0x004a_8ae0, |_, _| 0x1_0042u32.into_ret());
        }
        vec![this, 0.1f32.to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn sun_initialize_builds_the_quads_the_light_and_the_pick() {
    Diff::new(entry!(0x0064_0810, sky_sun::sun_initialize(Ptr, u32)))
        .family(&SKY)
        .goes_by_address(&[
            0x0068_15c0,
            0x0040_1050,
            0x0045_2dc0,
            0x0041_6870,
            0x0041_4430,
            0x0040_3e20,
            0x00aa_13e0,
            0x0055_9450,
            0x0066_b0d0,
            0x0063_3c90,
            0x0043_b370,
            0x00a5_ecb0,
            0x0040_1000,
        ])
        .setup(|e, _| {
            quiet_all(
                e,
                &[
                    0x0040_1050,
                    0x0049_02f0,
                    0x0051_d000,
                    0x0044_0490,
                    0x0050_dd20,
                    0x004b_c280,
                    0x004b_c2e0,
                    0x0053_7e90,
                    0x0040_3550,
                    0x0063_2d20,
                    0x0045_8b30,
                    0x00ba_f3c0,
                    0x00bb_0180,
                    0x0000_7770,
                    0x0066_b0d0,
                    0x0063_3c90,
                    0x0043_b370,
                    0x00a5_ecb0,
                ],
            );
            e.register(0x00a5_ecb0, |_, a| a[0].into_ret());
            e.register(0x0055_9450, |e, a| e.mem.u32(a[0]).into_ret());
            e.register(0x0066_b0d0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            e.register(0x0063_3c90, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                a[0].into_ret()
            });
            e.map(0x0101_a6b0, 8);
            e.set_global(0x0101_a6b0, -1.0f64);
            e.map(0x011f_426c, 12);
            e.mem.set_f32(0x011f_426c + 8, 1.0);
            e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register(0x0040_3e20, |_, a| {
                let slot = match a[0] {
                    0x011c_ce7c => 0x0000_5100,
                    _ => 0x0000_5104,
                };
                slot.into_ret()
            });
            e.map(0x0000_5100, 8);
            e.mem.set_f32(0x0000_5100, 2.0);
            e.mem.set_f32(0x0000_5104, 3.0);
            e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register(0x0041_6870, |e, a| {
                for (word, value) in a[1..].iter().enumerate() {
                    e.mem.set_u32(a[0] + 4 * word as u32, *value);
                }
                a[0].into_ret()
            });
            e.register(0x0045_2dc0, |e, a| {
                for (word, value) in a[1..].iter().enumerate() {
                    e.mem.set_u32(a[0] + 4 * word as u32, *value);
                }
                a[0].into_ret()
            });
            e.register(0x0041_4430, |e, a| {
                for (word, value) in a[1..].iter().enumerate() {
                    e.mem.set_u32(a[0] + 4 * word as u32, *value);
                }
                a[0].into_ret()
            });
            e.register(0x00aa_13e0, |e, a| {
                let block = e.mem.alloc(a[0]);
                let vtable = e.mem.alloc(0xe0);
                e.mem.set_u32(vtable + 0xdc, 0x0000_7770);
                e.mem.set_u32(block, vtable);
                block.into_ret()
            });
            for constructor in [0x00a7_4410, 0x0051_cf00, 0x00a7_5c20, 0x00e9_8f20] {
                e.register(constructor, |_, a| a[0].into_ret());
            }
            e.register(0x00fd_f1c0, |_, _| Ret::default());
            let root = object_with(e, 4, &[(0xdc, 0x0000_7770), (4, 0x00fd_f1c0)]);
            let parent = object_with(e, 4, &[(0xdc, 0x0000_7770)]);
            let this = e.mem.alloc(0x2c);
            e.mem.set_u32(this + 4, root);
            e.mem.set_f32(this + 0x20, 0.75);
            vec![this, parent]
        })
        .run()
        .assert_same();
}

// 00637890: the precipitation child builder.

const BUILD_IS_KIND_OF: u32 = 0x0043_b300;
const BUILD_KIND_OF_CAST: u32 = 0x0065_3270;
const BUILD_FIRST_CONTROLLER: u32 = 0x0043_b230;
const BUILD_NEXT_CONTROLLER: u32 = 0x004a_8a90;
const BUILD_POINTER_GET: u32 = 0x0055_9450;
const BUILD_CHILD_AT: u32 = 0x004d_7d70;
const BUILD_GETTER_4A7BD0: u32 = 0x004a_7bd0;
const BUILD_GETTER_5081B0: u32 = 0x0050_81b0;
const BUILD_GETTER_792760: u32 = 0x0079_2760;
const BUILD_GETTER_495460: u32 = 0x0049_5460;
const BUILD_GETTER_7DF1F0: u32 = 0x007d_f1f0;
const BUILD_GETTER_526AC0: u32 = 0x0052_6ac0;
const BUILD_GETTER_526AE0: u32 = 0x0052_6ae0;
const BUILD_GETTER_759450: u32 = 0x0075_9450;
const BUILD_MIN: u32 = 0x0048_65f0;
const BUILD_ALLOCATE_AA1070: u32 = 0x00aa_1070;
const BUILD_NEW_OBJECT: u32 = 0x00aa_13e0;
const BUILD_TRI_SHAPE_DYNAMIC_DATA: u32 = 0x00a8_16a0;
const BUILD_TRI_SHAPE: u32 = 0x00a7_4480;
const BUILD_POINT_SCALED: u32 = 0x004a_3760;
const BUILD_TEXTURE_POINT: u32 = 0x0045_2dc0;
const BUILD_POINT_TIMES: u32 = 0x0045_bb20;
const BUILD_POINT_PLUS: u32 = 0x0043_9e90;
const BUILD_TRANSFORM_POINT: u32 = 0x0052_4c40;
const BUILD_TRANSFORM_ROTATE: u32 = 0x004b_4500;
const BUILD_SINE_COSINE: u32 = 0x0041_69a0;
const BUILD_POINT_SET: u32 = 0x0041_6870;
const BUILD_TRANSFORM_CONSTRUCT: u32 = 0x0047_6a80;
const BUILD_TRANSFORM_INVERT: u32 = 0x004b_4880;
const BUILD_TRANSFORM_PRODUCT: u32 = 0x0062_c250;
const BUILD_WORLD_TRANSFORM: u32 = 0x0046_1130;
const BUILD_EMITTER_OBJECT: u32 = 0x006a_1b60;
const BUILD_EMITTER_OBJECT_2: u32 = 0x0044_edb0;
const BUILD_BOUND: u32 = 0x0053_7b10;
const BUILD_BOUND_RADIUS: u32 = 0x0084_d030;
const BUILD_CLAMP_LOW: u32 = 0x0040_ebd0;
const BUILD_CLAMP_HIGH: u32 = 0x0040_4010;
const BUILD_PROPERTY: u32 = 0x00bb_0d40;
const BUILD_GET_PROPERTY: u32 = 0x00a5_9d30;
const BUILD_ATTACH_PROPERTY: u32 = 0x0043_9410;
const BUILD_REMOVE_PROPERTY: u32 = 0x00a5_b230;
const BUILD_PROPERTY_SET: u32 = 0x005a_8060;
const BUILD_PREPARE_OBJECT: u32 = 0x00b5_7e30;
const BUILD_FREE: u32 = 0x0040_1030;
const BUILD_SET_DATA_BLOCK_COUNT: u32 = 0x00a7_2ca0;
const BUILD_SET_DATA_BLOCK: u32 = 0x00a7_2bb0;
const BUILD_SET_DATA_STREAM: u32 = 0x00a7_26a0;
const BUILD_SHAPE_SET_DATA: u32 = 0x0053_9ef0;
const BUILD_SHAPE_SET_BOUND: u32 = 0x004a_5200;
const BUILD_ROOT_OBJECT: u32 = 0x0096_11e0;
const BUILD_IS_KIND_OF_ROOT: u32 = 0x0045_bad0;
/// The interpolator's birth-rate slot, the mesh particle slot and the shape's
/// deleting slot, as `0x7700_0000 + offset`.
const BUILD_INTERPOLATOR_SLOT: u32 = 0x7700_009c;
const BUILD_MESH_SLOT: u32 = 0x7700_00a8;
const BUILD_HOLDER_SLOT: u32 = 0x7700_000c;
const BUILD_DELETING_SLOT: u32 = 0x7700_0000;

const BUILD_EMITTER_CONTROLLER_RTTI: u32 = 0x0120_24e8;
const BUILD_MODEL_NODE_RTTI: u32 = 0x0120_2538;
const BUILD_CHILD_RTTI_01202530: u32 = 0x0120_2530;
const BUILD_CHILD_RTTI_01202528: u32 = 0x0120_2528;
const BUILD_BOX_RTTI: u32 = 0x0120_2518;
const BUILD_SPHERE_RTTI: u32 = 0x0120_2510;
const BUILD_CYLINDER_RTTI: u32 = 0x0120_2508;
const BUILD_MESH_RTTI: u32 = 0x0120_2500;
const BUILD_EMITTER_RTTI: u32 = 0x0120_2540;
const BUILD_RTTI_011F4ACC: u32 = 0x011f_4acc;
const BUILD_RTTI_011F4A88: u32 = 0x011f_4a88;

const BUILD_HALF: u32 = 0x0101_1588;
const BUILD_TWO: u32 = 0x0101_1590;
const BUILD_CORNER: u32 = 0x0101_2054;

const BUILD_MODEL_GEOMETRY: u32 = 0x0054_95f0;
const BUILD_VERTEX_COUNT: u32 = 0x004a_8ae0;
const BUILD_TRIANGLE_COUNT: u32 = 0x0080_41a0;
const BUILD_VERTICES: u32 = 0x007a_f430;
const BUILD_TEXTURE_COORDINATES: u32 = 0x0055_b980;
const BUILD_TRIANGLES: u32 = 0x00a7_b850;
const BUILD_CHILD_OBJECT: u32 = 0x0045_bc00;
const ARRAY_AT_00877A30: u32 = 0x0087_7a30;

/// The calls `00637890`'s translation makes as plain Rust functions (the native
/// version calls them with `typed_call!`): the child builder's own unit's functions,
/// and the ones they reach plainly.
const BUILD_PLAIN_CALLS: &[u32] = &[
    0x0063_9730,
    0x0063_9780,
    0x0063_97b0,
    0x0063_97c0,
    0x0063_97f0,
    0x0063_9830,
    0x0063_9a10,
    0x0063_9a30,
    0x0063_9a60,
    0x0063_9aa0,
    0x0063_9ac0,
    0x0063_9b00,
    0x0063_9b20,
    0x0063_9b40,
];

/// The `typed_call!`s this test's setup doubles or leaves to the translation: no family it
/// names holds them, so the direct branch goes by address, as another test runs them.
const BUILD_GOES_BY_ADDRESS: &[u32] = &[
    ARRAY_AT_00877A30,
    BUILD_POINTER_GET,
    ESIZE_009938B0,
    0x0041_6870,
    0x0040_1000,
    0x0040_1050,
    0x0065_8930,
    0x00ec_62c0,
    0x00ec_adb8,
];

fn build_st0(value: f32) -> Ret {
    Ret {
        st0: f64::from(value),
        ..Ret::default()
    }
}

fn build_floats(e: &mut Engine, at: u32, values: &[f32]) {
    for (i, v) in (0u32..).zip(values) {
        e.mem.set_f32(at + i * 4, *v);
    }
}

/// An object with a kind (`+4`, what the kind-of doubles test) and a vtable whose
/// slots at `offsets` go to `0x7700_0000 + offset`.
fn build_object(e: &mut Engine, kind: u32, offsets: &[u32]) -> u32 {
    let object = e.mem.alloc(0x100);
    let vtable = e.mem.alloc(0x200);
    e.mem.set_u32(object, vtable);
    e.mem.set_u32(object + 4, kind);
    for &offset in offsets {
        e.mem.set_u32(vtable + offset, 0x7700_0000 + offset);
    }
    object
}

struct BuildScene {
    root: u32,
    emitter: u32,
}

/// The doubles of every callee, the globals, and a root with an emitter controller
/// (birth rate 2 times the emitter's 1: two particles) whose emitter has the kind
/// `kind`.
fn build_scene(e: &mut Engine, root_kind: u32, kind: u32) -> BuildScene {
    for page in [
        0x0101_1000u32,
        0x0101_2000,
        0x0102_8000,
        0x011c_c000,
        0x011f_4000,
        0x011f_5000,
        0x0102_9000,
        0x0101_a000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u64(BUILD_HALF, 0.5f64.to_bits());
    e.mem.set_u64(BUILD_TWO, 2.0f64.to_bits());
    e.mem.set_f32(BUILD_CORNER, -1.0);
    e.mem.set_u64(RANDOM_DIVISOR_01029790, 32767.0f64.to_bits());
    e.mem.set_u64(RANDOM_ADDEND_0101A6B0, (-1.0f64).to_bits());
    e.mem.set_f32(TABLE_DIVISOR_011CCB34, 1.0);
    e.mem.set_u64(TABLE_NUMERATOR_01028338, 1.0f64.to_bits());
    e.mem.set_f32(TABLE_011F52E0, 0.0);
    e.mem.set_f32(TABLE_011F4AE0, 1.0);
    e.register(RAND, |_, _| 0u32.into_ret());
    e.register(FTOL, |_, a| {
        (f64::take(a, &mut 0).trunc() as i32 as u32).into_ret()
    });
    e.register(BUILD_IS_KIND_OF, |e, a| {
        u32::from(a[1] != 0 && e.mem.u32(a[1] + 4) == a[0]).into_ret()
    });
    e.register(BUILD_KIND_OF_CAST, |e, a| {
        let pass = [
            BUILD_EMITTER_RTTI,
            BUILD_RTTI_011F4ACC,
            BUILD_RTTI_011F4A88,
            0x011f_3738,
        ];
        let hit = a[1] != 0 && (pass.contains(&a[0]) || e.mem.u32(a[1] + 4) == a[0]);
        (if hit { a[1] } else { 0 }).into_ret()
    });
    e.register(BUILD_POINTER_GET, |e, a| e.mem.u32(a[0]).into_ret());
    e.register(BUILD_CHILD_AT, |e, a| {
        e.mem.u32(a[0] + 0x80 + a[1] * 4).into_ret()
    });
    e.register(BUILD_NEXT_CONTROLLER, |_, _| 0u32.into_ret());
    e.register(BUILD_GETTER_4A7BD0, |e, a| {
        build_st0(e.mem.f32(a[0] + 0x50))
    });
    e.register(BUILD_GETTER_5081B0, |e, a| {
        build_st0(e.mem.f32(a[0] + 0x58))
    });
    for addr in [
        BUILD_GETTER_495460,
        BUILD_GETTER_7DF1F0,
        BUILD_GETTER_526AC0,
        BUILD_GETTER_526AE0,
        BUILD_GETTER_759450,
    ] {
        e.register(addr, |_, _| build_st0(0.0));
    }
    e.register(BUILD_GETTER_792760, |_, _| build_st0(3.0));
    e.register(BUILD_MIN, |_, a| a[0].min(a[1]).into_ret());
    e.register(0x0040_1000, |e, a| e.mem.alloc(a[0].min(0x1000)).into_ret());
    e.register(BUILD_ALLOCATE_AA1070, |e, a| {
        e.mem.alloc(a[0].min(0x1000)).into_ret()
    });
    e.register(BUILD_NEW_OBJECT, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(BUILD_TRI_SHAPE_DYNAMIC_DATA, |_, a| a[0].into_ret());
    e.register(BUILD_TRI_SHAPE, |_, a| a[0].into_ret());
    e.register(BUILD_POINT_SET, |e, a| {
        for i in 0..3 {
            e.mem.set_u32(a[0] + i * 4, a[1 + i as usize]);
        }
        a[0].into_ret()
    });
    e.register(BUILD_POINT_SCALED, |e, a| {
        let s = f32::from_bits(a[1]);
        for i in 0..3 {
            let v = e.mem.f32(a[2] + i * 4) * s;
            e.mem.set_f32(a[0] + i * 4, v);
        }
        a[0].into_ret()
    });
    e.register(BUILD_TEXTURE_POINT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u32(a[0] + 4, a[2]);
        a[0].into_ret()
    });
    e.register(BUILD_POINT_TIMES, |e, a| {
        let s = f32::from_bits(a[2]);
        for i in 0..3 {
            let v = e.mem.f32(a[0] + i * 4) * s;
            e.mem.set_f32(a[1] + i * 4, v);
        }
        a[1].into_ret()
    });
    e.register(BUILD_POINT_PLUS, |e, a| {
        for i in 0..3 {
            let v = e.mem.f32(a[0] + i * 4) + e.mem.f32(a[2] + i * 4);
            e.mem.set_f32(a[1] + i * 4, v);
        }
        a[1].into_ret()
    });
    // The transform of a point: plus its translation (+0x24).
    e.register(BUILD_TRANSFORM_POINT, |e, a| {
        for i in 0..3 {
            let v = e.mem.f32(a[2] + i * 4) + e.mem.f32(a[0] + 0x24 + i * 4);
            e.mem.set_f32(a[1] + i * 4, v);
        }
        a[1].into_ret()
    });
    e.register(BUILD_TRANSFORM_ROTATE, |e, a| {
        for i in 0..3 {
            let v = e.mem.u32(a[2] + i * 4);
            e.mem.set_u32(a[1] + i * 4, v);
        }
        a[1].into_ret()
    });
    e.register(BUILD_SINE_COSINE, |e, a| {
        e.mem.set_f32(a[1], 0.5);
        e.mem.set_f32(a[2], 0.25);
        Ret::default()
    });
    e.register(BUILD_WORLD_TRANSFORM, |_, a| a[0].into_ret());
    e.register(BUILD_TRANSFORM_PRODUCT, |e, a| {
        for i in 0..13 {
            let v = e.mem.u32(a[2] + i * 4);
            e.mem.set_u32(a[1] + i * 4, v);
        }
        a[1].into_ret()
    });
    e.register(0x0068_15c0, |_, a| a[0].into_ret());
    e.register(BUILD_CLAMP_LOW, |_, a| {
        build_st0(f32::from_bits(a[0]).min(f32::from_bits(a[1])))
    });
    e.register(BUILD_CLAMP_HIGH, |_, a| {
        build_st0(f32::from_bits(a[0]).max(f32::from_bits(a[1])))
    });
    e.register(BUILD_BOUND, |_, a| (a[0] + 0x60).into_ret());
    e.register(BUILD_BOUND_RADIUS, |e, a| build_st0(e.mem.f32(a[0] + 0xc)));
    e.register(BUILD_ROOT_OBJECT, |_, a| a[0].into_ret());
    e.register(BUILD_IS_KIND_OF_ROOT, |_, _| 0u32.into_ret());
    e.register(BUILD_GET_PROPERTY, |_, _| 0u32.into_ret());
    e.register(BUILD_PROPERTY, |_, a| a[0].into_ret());
    quiet_all(
        e,
        &[
            BUILD_TRANSFORM_CONSTRUCT,
            BUILD_TRANSFORM_INVERT,
            VECTOR_CONSTRUCTOR_ITERATOR,
            BUILD_SET_DATA_BLOCK_COUNT,
            BUILD_SET_DATA_BLOCK,
            BUILD_SET_DATA_STREAM,
            BUILD_FREE,
            BUILD_SHAPE_SET_DATA,
            BUILD_SHAPE_SET_BOUND,
            BUILD_ATTACH_PROPERTY,
            BUILD_REMOVE_PROPERTY,
            BUILD_PROPERTY_SET,
            BUILD_PREPARE_OBJECT,
            NI_OBJECT_CONSTRUCTOR,
            MEMBER_INIT_00540830,
            MEMBER_INIT_005E03D0,
        ],
    );
    e.register(ARRAY_AT_00877A30, |_, a| (a[0] + 8).into_ret());
    let root = build_object(e, root_kind, &[]);
    let interpolator = build_object(e, 0, &[0x9c]);
    e.register(BUILD_INTERPOLATOR_SLOT, |e, a| {
        e.mem.set_f32(a[3], 2.0);
        Ret::default()
    });
    let emitter = build_object(e, kind, &[0xa8]);
    build_floats(e, emitter + 0x48, &[1.0]);
    build_floats(e, emitter + 0x50, &[5.0, 0.0, 6.0, 4.0]);
    let controller = build_object(e, BUILD_EMITTER_CONTROLLER_RTTI, &[]);
    e.mem.set_u32(controller + 0x34, interpolator);
    e.mem.set_u32(controller + 0x3c, emitter);
    e.register_double(BUILD_FIRST_CONTROLLER, move |_, _| controller.into_ret());
    let emitter_object = e.mem.alloc(0x40);
    build_floats(e, emitter_object + 0x24, &[10.0, 20.0, 30.0]);
    e.register_double(BUILD_EMITTER_OBJECT, move |_, _| emitter_object.into_ret());
    let other = e.mem.alloc(0x40);
    e.register_double(BUILD_EMITTER_OBJECT_2, move |_, _| other.into_ret());
    BuildScene { root, emitter }
}

fn build_child(_e: &mut Engine, scene: &BuildScene, snow: u32) -> Vec<u32> {
    vec![0x1234, scene.root, 0x9999, snow]
}

#[test]
fn precipitation_child_builder_quads_with_a_box_emitter() {
    Diff::new(entry!(
        0x0063_7890,
        sky_precipitation::build_precipitation_child(Ptr<Precipitation>, u32, u32, u32) -> u32
    ))
    .family(&SKY)
    .goes_by_address(BUILD_GOES_BY_ADDRESS)
    .translation_calls_plainly(BUILD_PLAIN_CALLS)
    .inputs(&[Input::Of(&[1])])
    .setup(|e, case| {
        let scene = build_scene(e, 0, BUILD_BOX_RTTI);
        build_child(e, &scene, case.word(0))
    })
    .run()
    .assert_same();
}

#[test]
fn precipitation_child_builder_model_with_a_sphere_emitter() {
    Diff::new(entry!(
        0x0063_7890,
        sky_precipitation::build_precipitation_child(Ptr<Precipitation>, u32, u32, u32) -> u32
    ))
    .family(&SKY)
    .goes_by_address(BUILD_GOES_BY_ADDRESS)
    .translation_calls_plainly(BUILD_PLAIN_CALLS)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, case| {
        let scene = build_scene(e, BUILD_MODEL_NODE_RTTI, BUILD_SPHERE_RTTI);
        // The root's children: the first is a child kind, the second a model child.
        let first = build_object(e, BUILD_CHILD_RTTI_01202530, &[]);
        let second = build_object(e, BUILD_CHILD_RTTI_01202528, &[]);
        build_floats(e, second + 0x50, &[7.5]);
        e.mem.set_u32(scene.root + 0x80, first);
        e.mem.set_u32(scene.root + 0x84, second);
        // The first child's array: one element, at +0x20, holding the object.
        e.register(ARRAY_COUNT_00658930, |_, _| 1u32.into_ret());
        let holder = build_object(e, 0, &[0xc]);
        e.mem.set_u32(first + 0x20, holder);
        e.register(BUILD_HOLDER_SLOT, |_, _| 0x4545u32.into_ret());
        let model = build_object(e, 0, &[]);
        e.register_double(BUILD_CHILD_OBJECT, move |_, _| model.into_ret());
        e.register(BUILD_MODEL_GEOMETRY, |_, a| a[0].into_ret());
        e.register(BUILD_VERTEX_COUNT, |_, _| 3u32.into_ret());
        e.register(BUILD_TRIANGLE_COUNT, |_, _| 3u32.into_ret());
        let source = e.mem.alloc(0x40);
        build_floats(e, source, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0]);
        e.register_double(BUILD_VERTICES, move |_, _| source.into_ret());
        let uv = e.mem.alloc(0x40);
        e.register_double(BUILD_TEXTURE_COORDINATES, move |_, _| uv.into_ret());
        let triangles = e.mem.alloc(8);
        for (i, v) in (0u32..).zip([2u16, 0, 1]) {
            e.mem.set_u16(triangles + i * 2, v);
        }
        e.register_double(BUILD_TRIANGLES, move |_, _| triangles.into_ret());
        build_child(e, &scene, case.word(0))
    })
    .run()
    .assert_same();
}

#[test]
fn precipitation_child_builder_cylinder_and_mesh_emitters() {
    Diff::new(entry!(
        0x0063_7890,
        sky_precipitation::build_precipitation_child(Ptr<Precipitation>, u32, u32, u32) -> u32
    ))
    .family(&SKY)
    .goes_by_address(BUILD_GOES_BY_ADDRESS)
    .translation_calls_plainly(BUILD_PLAIN_CALLS)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, case| {
        let scene = build_scene(e, 0, BUILD_CYLINDER_RTTI);
        build_child(e, &scene, case.word(0))
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0063_7890,
        sky_precipitation::build_precipitation_child(Ptr<Precipitation>, u32, u32, u32) -> u32
    ))
    .family(&SKY)
    .goes_by_address(BUILD_GOES_BY_ADDRESS)
    .translation_calls_plainly(BUILD_PLAIN_CALLS)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, case| {
        let scene = build_scene(e, 0, BUILD_MESH_RTTI);
        e.register(ESIZE_009938B0, |_, _| 1u32.into_ret());
        let holder = e.mem.alloc(0x100);
        build_floats(e, holder + 0x24, &[10.0, 20.0, 30.0]);
        build_floats(e, holder + 0x60, &[1.0, 2.0, 3.0, 0.5]);
        e.mem.set_u32(scene.emitter + 0x54 + 8, holder);
        e.register(BUILD_MESH_SLOT, |e, a| {
            for (i, v) in (0u32..).zip([1.0f32, 2.0, 3.0]) {
                e.mem.set_f32(a[1] + i * 4, v);
            }
            Ret::default()
        });
        build_child(e, &scene, case.word(0))
    })
    .run()
    .assert_same();
}

#[test]
fn precipitation_child_builder_without_an_emitter_or_shape() {
    // No emitter controller: nothing is built.
    Diff::new(entry!(
        0x0063_7890,
        sky_precipitation::build_precipitation_child(Ptr<Precipitation>, u32, u32, u32) -> u32
    ))
    .family(&SKY)
    .goes_by_address(BUILD_GOES_BY_ADDRESS)
    .translation_calls_plainly(BUILD_PLAIN_CALLS)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, case| {
        let scene = build_scene(e, 0, BUILD_BOX_RTTI);
        e.register(BUILD_FIRST_CONTROLLER, |_, _| 0u32.into_ret());
        build_child(e, &scene, case.word(0))
    })
    .run()
    .assert_same();
    // An emitter kind nothing handles: the shape is deleted and null answered.
    Diff::new(entry!(
        0x0063_7890,
        sky_precipitation::build_precipitation_child(Ptr<Precipitation>, u32, u32, u32) -> u32
    ))
    .family(&SKY)
    .goes_by_address(BUILD_GOES_BY_ADDRESS)
    .translation_calls_plainly(BUILD_PLAIN_CALLS)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, case| {
        let scene = build_scene(e, 0, 0x0bad_0000);
        e.register(BUILD_TRI_SHAPE, |e, a| {
            let vtable = e.mem.alloc(8);
            e.mem.set_u32(vtable, BUILD_DELETING_SLOT);
            e.mem.set_u32(a[0], vtable);
            a[0].into_ret()
        });
        e.register(BUILD_DELETING_SLOT, |_, _| Ret::default());
        build_child(e, &scene, case.word(0))
    })
    .run()
    .assert_same();
}
