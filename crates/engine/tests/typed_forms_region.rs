use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input, MAIN_THREAD, OTHER_THREADS};
use engine_typed::forms::{region, FORMS};
use engine_typed::{ai, crt, dispatch, draw_f, extra_data, magic, pathing, scene};

#[allow(dead_code)]
#[path = "speedtree/crt_fixture.rs"]
mod crt_fixture;
#[path = "rtti/records.rs"]
mod rtti_records;
#[path = "speedtree/trig_fixture.rs"]
mod trig_fixture;

const ROUNDING_BY_THREAD: [u16; 2] = [MAIN_THREAD, OTHER_THREADS];
const SET_X: u32 = 0x0052_ce20;
const POINT_SIZE: u32 = 8;
const Y: u32 = 4;
const DATA_SIZE: u32 = 8;
const DATA_OVERRIDE: u32 = 4;
const DATA_IGNORE: u32 = 5;
const DATA_PRIORITY: u32 = 6;
const LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const WEATHER_LIST_CONSTRUCT: u32 = 0x0058_22c0;
const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
const SET_OVERRIDE: u32 = 0x004f_15a0;
const TEST_VTABLE: u32 = 0x0300_0000;
const TYPE_FN: u32 = 0x0300_1000;
const ITEM_TEST: u32 = 0x0300_1010;
const ITEM_NODE: u32 = 4;
const ITEM_COUNT: u32 = 8;
const ITEM_MODE: u32 = 0xc;
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
const STRING_DESTRUCT: u32 = 0x0040_37d0;
const STRING_SET: u32 = 0x0040_37f0;
const COMPARE_NO_CASE: u32 = 0x0040_4dc0;
const TEXTURE_CONSTRUCT: u32 = 0x0048_e270;
const TEXTURE_DESTRUCT: u32 = 0x0048_e2e0;
const TEXTURE_NAME: u32 = 0x0040_8da0;
const SET_TEXTURE_NAME: u32 = 0x0048_9100;
const WEATHER_LIST_DESTRUCT: u32 = 0x0058_2320;
const WEATHER_LIST_MERGE: u32 = 0x0058_25a0;
const VIRTUAL_DELETE: u32 = 0x0300_1020;
const VIRTUAL_NAME: u32 = 0x0300_1030;
const RECORD_SIZE: u32 = 0x20;
const MEMBER: u32 = 8;
const WORD_SIZE: u32 = 4;
const NODE_SIZE: u32 = 8;
const STRING_SIZE: u32 = 8;
const FLAGS: &[u32] = &[0, 1, 2, u32::MAX];
const RELEASED: u32 = 0xdead_b10c;
const DESTRUCT_IMPOSTER: u32 = 0x004f_2040;
const DESTRUCT_SOUND_MEMBERS: u32 = 0x004f_4420;
const BATTLE_LIST: u32 = 0x10;
const NODE_COUNTS: &[u32] = &[0, 1, 3];
const DATA_LIST_ADD: u32 = 0x005a_e3d0;
const GRASS_LIST_ADD: u32 = 0x0090_5820;
const LIST_COUNT: u32 = 0x005a_e380;
const LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
const LIST_CONTAINS: u32 = 0x005f_65d0;
const VIRTUAL_COPY: u32 = 0x0300_1040;
const OBJECT_GETTER: u32 = 0x0300_1050;
const PARENT_GETTER: u32 = 0x0300_1060;
const STRING_LENGTH: u32 = 0x0040_48e0;
const LIST_VALUE: u32 = 0x10;
const LIST_OWNS: u32 = 0xc;
const COPY_VALUE: u32 = 0xc;
const FULL_MASK: u32 = 0x011c_7f0c;
const OTHER_MASK: u32 = 0x011c_7ef8;
const GET_CHUNK: u32 = 0x0047_26b0;
const CHUNK_SIZE: u32 = 0x0040_1660;
const READ_CHUNK: u32 = 0x0047_2890;
const ICON: u32 = 0x4e4f_4349;
const MAP_CHUNK: u32 = 0x504d_4452;
const LOAD_TEXTURE: u32 = 0x0048_e3d0;
const TEXTURE_HAS_NAME: u32 = 0x0048_cee0;
const FORM_MAP: u32 = 0x011c_54c0;
const FORM_MAP_VTABLE: u32 = 0x0300_2000;
const MAP_HASH_FN: u32 = 0x0300_1080;
const MAP_EQUAL_FN: u32 = 0x0300_1090;
const CONSTRUCT_TEXTURE_MAP: u32 = 0x00a6_9dd0;
const PIXEL_REVISION: u32 = 0x68;
const TEXTURE_MAPS: u32 = 0x1c;
const SOUND_MEDIA: u32 = 0x14;
const SOUND_HEAD: u32 = 0xc;
const SOUND_BATTLE: u32 = 0x18;
const SOUND_VTABLE: u32 = 0x0102_3da4;
const BLEND_FN: u32 = 0x0300_1070;
const REGION_PAIRS: u32 = 0x011c_7f80;
const OWNING_REGION_LISTS: u32 = 0x011c_7fc8;
const REGION_PAIR_COUNT: u32 = 9;
const REGION_PAIR_SIZE: u32 = 8;
const SWAP_WORD: u32 = 0x0050_3210;
const HEADER_PRIORITY: u32 = 0x005b_b4d0;
const SAVE_TEXTURE: u32 = 0x0048_e370;
const SAVE_WEATHER: u32 = 0x0058_2380;
const CAST_FORM: u32 = 0x0118_3028;
const CAST_LIST_FORM: u32 = 0x0118_6350;
const SAVE_BUFFER: u32 = 0x011c_54cc;
const SAVE_BUFFER_SIZE: u32 = 0x011c_54d0;
const BIG_ENDIAN: u32 = 0x011c_54ba;
const MANAGER_REALLOC: u32 = 0x00aa_4150;
const MEMORY_MANAGER: u32 = 0x0040_1020;
const SAVE_SWAPS: u32 = 0x0040_1500;
const SWAP_CHUNK_HEADER: u32 = 0x0041_41e0;
const IMPOSTER_CHUNK: u32 = 0x4449_4452;
const MANAGER_DATA: u32 = 0x011c_7f10;
const DATA_CHUNK: u32 = 0x5441_4452;
const REGION_DATA: u32 = 0x18;
const REGION_POINTS: u32 = 0x1c;
const IS_IMPOSTER: u32 = 0x0056_4f00;
const SET_IMPOSTER: u32 = 0x0056_4f40;
const ROOT_FN: u32 = 0x0300_1100;
const ROOT_NODE_FN: u32 = 0x0300_1110;
const ROOT_SLOT: u32 = 0x1d0;
const FORM_TEXT_SLOT: u32 = 0x130;
const SCENE_FLAGS: u32 = 0x30;
const SOUND_RECORD_SIZE: u32 = WORD_SIZE * 3;
const SOUND_TYPE_CHUNK: u32 = 0x4f4d_4452;
const SOUND_INCIDENTAL_CHUNK: u32 = 0x4953_4452;
const SOUND_BATTLE_CHUNK: u32 = 0x4253_4452;
const SOUND_CHUNK: u32 = 0x4453_4452;
const SOUND_MUSIC_CHUNK: u32 = 0x444d_4452;
const READ_WORD: u32 = 0x0047_27f0;
const SWAP_SOUND: u32 = 0x005a_6b10;

#[test]
fn region_loading_dispatches_all_chunks_and_restarts_cleanup_after_removal() {
    const TAGS: &[u32] = &[
        0x4449_4445,
        0x444e_424f,
        0x4d41_4e57,
        0x444c_5052,
        0x494c_5052,
        0x444c_5052,
        DATA_CHUNK,
        0x424f_4452,
        SOUND_BATTLE_CHUNK,
        IMPOSTER_CHUNK,
        SOUND_CHUNK,
        SOUND_MUSIC_CHUNK,
        SOUND_INCIDENTAL_CHUNK,
        0x4e4c_4452,
        0x4a4f_4452,
        ICON,
        MAP_CHUNK,
        0x544f_4452,
        0x5347_4452,
        0x5457_4452,
        0x1234_5678,
    ];
    const LOAD_DATA_FN: u32 = 0x0300_1250;
    Diff::new(entry!(0x004f_0b10, region::load_region(Ptr, Ptr) -> bool))
        .record()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(NODE_COUNTS)])
        .setup(|e, case| {
            install_region_lists(e, 0);
            let mode = case.word(0);
            let this = dirty_region(e, 0x28);
            e.mem.set_u32(this, TEST_VTABLE);
            e.mem.set_u32(this + REGION_POINTS, 0);
            let lists = e.mem.alloc(NODE_SIZE);
            region_list(e, lists, 0);
            e.mem.set_u32(this + REGION_POINTS, lists);
            for index in 0..case.word(1) {
                let list = dirty_region(e, 0x28);
                e.mem.set_u32(list + MEMBER, index);
                insert_list_item(e, lists, list);
            }
            let file = dirty_region(e, 0x410);
            e.mem.set_u32(file + MEMBER, 0);
            e.register_double(0x0047_2660, move |_, _| {
                (if mode == 1 { 0x36u32 } else { 0x37 }).into_ret()
            });
            e.register_double(GET_CHUNK, move |e, a| {
                let index = e.mem.u32(a[0] + MEMBER) as usize;
                (if mode == 2 {
                    0
                } else {
                    TAGS.get(index).copied().unwrap_or(0)
                })
                .into_ret()
            });
            e.register_double(0x0047_26f0, move |e, a| {
                let index = e.mem.u32(a[0] + MEMBER) + 1;
                e.mem.set_u32(a[0] + MEMBER, index);
                (mode != 3 && index < TAGS.len() as u32).into_ret()
            });
            e.register_double(CHUNK_SIZE, |e, a| {
                (if e.mem.u32(a[0] + MEMBER) == 0 {
                    32u32
                } else {
                    0
                })
                .into_ret()
            });
            e.register(READ_CHUNK, |e, a| {
                if a[2] != 0 {
                    e.mem.write(a[1], b"DryRegion\0");
                }
                Ret::default()
            });
            e.register(READ_WORD, |e, a| {
                e.mem.set_u32(a[1], 0x123);
                Ret::default()
            });
            for address in [0x0047_2f60, 0x0054_9580, 0x0048_2f20, 0x0058_6280] {
                e.register(address, |_, _| Ret::default());
            }
            e.register_double(0x004f_81e0, move |e, a| {
                (mode != 4 || e.mem.u32(a[0] + MEMBER) != 1).into_ret()
            });
            e.register(0x004f_0a10, |e, a| {
                e.mem.set_u32(a[0], RELEASED);
                a[0].into_ret()
            });
            e.register(0x0090_5330, |e, a| {
                remove_list_item(e, a[0], e.mem.u32(a[1]));
                Ret::default()
            });
            e.mem.set_u32(TEST_VTABLE + 0x134, VIRTUAL_NAME);
            e.mem.set_u32(TEST_VTABLE + 0xe0, ROOT_FN);
            e.register(VIRTUAL_NAME, |e, a| {
                e.mem.set_u32(a[0] + COPY_VALUE, e.mem.u32(a[1]));
                Ret::default()
            });
            e.register(ROOT_FN, |e, a| {
                e.mem.set_u32(a[0] + COPY_VALUE, a[1]);
                Ret::default()
            });
            e.map(0x011c_3f2c, WORD_SIZE);
            let manager = list_item(e, 0, 0);
            e.mem.set_u32(TEST_VTABLE + 0x24, LOAD_DATA_FN);
            e.register_double(0x0074_0940, move |_, _| manager.into_ret());
            e.register(LOAD_DATA_FN, |e, a| {
                e.mem
                    .set_u32(a[0] + COPY_VALUE, e.mem.u32(a[0] + COPY_VALUE) + 1);
                Ret::default()
            });
            for (address, value) in [(0x0101_6970, f32::MAX), (0x0101_5f5c, -f32::MAX)] {
                e.map(address, WORD_SIZE);
                e.mem.set_f32(address, value);
            }
            vec![this, file]
        })
        .run()
        .assert_same();
}

#[test]
fn grass_chance_checks_every_water_mode_parent_slope_and_scaled_thread_rounding() {
    const GRASS_TABLE: u32 = 0x0300_3000;
    const SLOT_ANSWER: u32 = 0x0300_4000;
    const HUNDRED: u32 = 0x0101_7a40;
    const GET_CELL: u32 = 0x0046_1bc0;
    const GET_LAND: u32 = 0x0054_6fb0;
    const WATER: u32 = 0x0054_71e0;
    const HEIGHT: u32 = 0x0053_f180;
    const VECTORS: u32 = 0x0053_d2e0;
    let setup = |e: &mut Engine, case: &engine_core::typed::diff::Case| {
        install_region_lists(e, 0);
        install_x_setter(e);
        trig_fixture::install_trig(e);
        const CRT_THREAD_SIZE: u32 = 0x214;
        const MATHERR_SKIP: u32 = 0x011c_2b60;
        let thread = e.mem.alloc(CRT_THREAD_SIZE);
        crt_fixture::thread_data(e, thread);
        e.map(MATHERR_SKIP, WORD_SIZE);
        e.mem.set_u32(MATHERR_SKIP, 1);
        e.map(0x011c_3f2c, WORD_SIZE);
        e.map(HUNDRED, WORD_SIZE * 2);
        e.set_global(HUNDRED, 100.0f64);
        for (address, bytes) in [
            (0x0101_2060, 0.0f64.to_le_bytes()),
            (0x0101_2070, 1.0f64.to_le_bytes()),
        ] {
            e.map(address, WORD_SIZE * 2);
            e.mem.write(address, &bytes);
        }
        e.map(0x0101_6970, WORD_SIZE);
        e.mem.set_f32(0x0101_6970, f32::MAX);
        let mode = case.word(0);
        let scenario = case.word(1);
        let heights = [
            8.0,
            10.0,
            12.0,
            7.999_999_5,
            12.000_001,
            f32::NAN,
            -8_388_607.0,
        ];
        let height = if scenario == 14 {
            2.1f32
        } else {
            heights[case.word(2) as usize]
        };
        let mut slots = [0; 0x1ac / WORD_SIZE as usize];
        for slot in [0x180, 0x198, 0x19c, 0x1a0, 0x1a8] {
            slots[slot as usize / WORD_SIZE as usize] = SLOT_ANSWER + slot;
        }
        e.put_vtable(GRASS_TABLE, &slots);
        e.register_double(SLOT_ANSWER + 0x180, |_, _| 73u32.into_ret());
        e.register_double(SLOT_ANSWER + 0x1a0, |_, _| 2u32.into_ret());
        e.register_double(SLOT_ANSWER + 0x1a8, move |_, _| mode.into_ret());
        e.register_double(SLOT_ANSWER + 0x198, move |_, _| {
            (if scenario == 10 { 2.0f64 } else { -0.1 }).into_ret()
        });
        e.register_double(SLOT_ANSWER + 0x19c, move |_, _| {
            (if scenario == 9 { -0.1f64 } else { 2.0 }).into_ret()
        });
        let grass = dirty_region(e, RECORD_SIZE);
        e.mem.set_u32(grass, GRASS_TABLE);
        let this = list_item(e, 0, 0);
        e.mem
            .set_u32(this + WORD_SIZE, if scenario == 1 { 0 } else { grass });
        let parent = dirty_region(e, RECORD_SIZE);
        e.mem.set_u32(parent + COPY_VALUE, 0xabc);
        let texture = dirty_region(e, RECORD_SIZE);
        e.mem.set_u32(
            texture + COPY_VALUE,
            if scenario == 5 { 0xdef } else { 0xabc },
        );
        e.mem.set_u32(
            this + MEMBER,
            if (4..=6).contains(&scenario) {
                parent
            } else {
                0
            },
        );
        let cell = dirty_region(e, 0x30);
        e.mem.set_u8(cell + 0x24, u8::from(scenario == 3));
        e.register_double(GET_CELL, move |_, _| {
            (if scenario == 2 { 0 } else { cell }).into_ret()
        });
        e.register_double(GET_LAND, move |_, _| cell.into_ret());
        e.register_double(WATER, move |_, _| {
            (if scenario == 14 {
                f64::from(0.1f32)
            } else {
                10.000_000_000_1
            })
            .into_ret()
        });
        e.register_double(HEIGHT, move |e, a| {
            e.mem.set_f32(a[2], height);
            Ret::default()
        });
        e.register_double(0x0053_a5e0, move |_, _| {
            (if scenario == 4 { 0 } else { texture }).into_ret()
        });
        e.register_double(VECTORS, move |e, a| {
            for (index, value) in [0.2f32, -0.3, 0.5].into_iter().enumerate() {
                e.mem.set_f32(a[2] + index as u32 * WORD_SIZE, value);
                e.mem.set_f32(a[3] + index as u32 * WORD_SIZE, -value);
            }
            ((7..=13).contains(&scenario)).into_ret()
        });
        e.register_double(0x0045_7910, |_, _| 0.616_441_4f64.into_ret());
        let regions = dirty_region(e, RECORD_SIZE);
        region_list(e, regions + WORD_SIZE, 0);
        let region = dirty_region(e, 0x28);
        e.mem.set_u32(region + MEMBER, 0);
        insert_list_item(e, regions + WORD_SIZE, region);
        let data_list = e.mem.alloc(NODE_SIZE);
        let data = list_item(e, 6, 0);
        e.mem.set_u32(data_list, data);
        e.mem.set_u32(region + REGION_DATA, data_list);
        e.mem.set_u32(TEST_VTABLE, ROOT_FN);
        e.register(ROOT_FN, |_, _| 0u32.into_ret());
        e.mem.set_u32(TEST_VTABLE + 0x20, ITEM_TEST);
        e.register(ITEM_TEST, |_, _| true.into_ret());
        e.register(HEADER_PRIORITY, |e, a| {
            e.mem.u8(a[0] + DATA_PRIORITY).into_ret()
        });
        let areas = e.mem.alloc(NODE_SIZE);
        let area = dirty_region(e, 0x28);
        e.mem.set_u32(areas, area);
        e.mem.set_u32(region + REGION_POINTS, areas);
        e.register_double(0x0054_7110, move |_, _| {
            (if scenario == 11 { 0 } else { regions }).into_ret()
        });
        e.register_double(0x004f_8560, move |_, _| {
            (if scenario == 13 { 1.5f64 } else { 0.314_159_27 }).into_ret()
        });
        let point = dirty_point(e);
        vec![this, point, 7, u32::from((11..=13).contains(&scenario))]
    };
    Diff::new(entry!(0x004f_59f0, region::grass_generate_chance(Ptr, Ptr, u32, u8) -> f64))
        .record()
        .family(&engine_typed::game_update::GAME_UPDATE)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .translation_calls_plainly(&[0x00ec_a228, 0x00ed_9b1e])
        .control_words(&ROUNDING_BY_THREAD)
        .max_cases(4000)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
        ])
        .setup(setup)
        .run()
        .assert_same();
    let case =
        engine_core::typed::diff::cases(&[Input::Of(&[0]), Input::Of(&[14]), Input::Of(&[0])], 1)
            .remove(0);
    let saved = engine_core::x87::control_word();
    for (word, expected) in [(MAIN_THREAD, f64::from(0.73f32)), (OTHER_THREADS, 0.0)] {
        let mut e = Engine::new();
        let args = setup(&mut e, &case);
        engine_core::x87::set_control_word(word);
        let chance =
            region::grass_generate_chance(&mut e, Ptr::new(args[0]), Ptr::new(args[1]), args[2], 0);
        engine_core::x87::set_control_word(saved);
        assert_eq!(chance, expected);
    }
}

fn sound_io_fixture(e: &mut Engine, count: u32, swaps: bool, fail_on: u32) -> u32 {
    install_sound_records(e, fail_on, 7);
    install_save_buffer(e, 0x400, swaps);
    e.map(0x011d_e45c, WORD_SIZE);
    e.map(0x011c_3f2c, WORD_SIZE);
    e.register(HEADER_PRIORITY, |e, a| {
        e.mem.u8(a[0] + DATA_PRIORITY).into_ret()
    });
    e.register(SWAP_WORD, |e, a| {
        e.mem.set_u32(a[0], e.mem.u32(a[0]).swap_bytes());
        Ret::default()
    });
    e.register(SWAP_SOUND, |e, a| {
        for offset in (0..SOUND_RECORD_SIZE).step_by(WORD_SIZE as usize) {
            e.mem
                .set_u32(a[0] + offset, e.mem.u32(a[0] + offset).swap_bytes());
        }
        Ret::default()
    });
    let this = list_item(e, 7, 0);
    e.mem.set_u8(this + DATA_OVERRIDE, 0x81);
    e.mem.set_u8(this + DATA_PRIORITY, 73);
    e.mem.set_u32(this + MEMBER, 0);
    e.mem.set_u32(this + SOUND_MEDIA, 0);
    region_list(e, this + SOUND_HEAD, 0);
    region_list(e, this + SOUND_BATTLE, 0);
    for index in 0..count {
        let sound = dirty_region(e, SOUND_RECORD_SIZE);
        for word in 0..3 {
            e.mem.set_u32(
                sound + word * WORD_SIZE,
                0x1234_abcd + index * 19 + word * 5,
            );
        }
        insert_list_item(e, this + SOUND_HEAD, sound);
        insert_list_item(e, this + SOUND_BATTLE, 0x45aa_1234 + index);
    }
    e.register(VIRTUAL_NAME, |e, a| e.mem.u32(a[0] + MEMBER).into_ret());
    this
}

#[test]
fn sound_save_writes_optional_music_and_incidentals_and_each_battle_and_sound_record() {
    Diff::new(entry!(0x004f_4590, region::save_sound_data(Ptr)))
        .record()
        .ignore_calls(&[MEMORY_MANAGER, SAVE_SWAPS, SWAP_CHUNK_HEADER, 0x0040_1080])
        .inputs(&[
            Input::Of(NODE_COUNTS),
            Input::Of(&[0, 1, 2, 3]),
            Input::Flag,
            Input::Of(&[0, 1]),
        ])
        .expect_stops(|case| case.word(0) != 0 && case.word(3) == 1)
        .setup(|e, case| {
            let this = sound_io_fixture(e, case.word(0), case.word(2) != 0, case.word(3));
            let music = dirty_region(e, RECORD_SIZE);
            e.mem.set_u32(music + COPY_VALUE, 0x4500_1234);
            e.mem
                .set_u32(this + MEMBER, if case.word(1) & 1 == 0 { 0 } else { music });
            e.mem.set_u32(
                this + SOUND_MEDIA,
                if case.word(1) & 2 == 0 {
                    0
                } else {
                    0x4500_abcd
                },
            );
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn sound_load_handles_every_tag_swaps_resolves_ids_and_discards_missing_sounds() {
    use engine_core::extend::{Owner, SiteSlot};

    const CAST_MUSIC: u32 = 0x0118_40fc;
    const SET_MUSIC_FN: u32 = 0x0300_1230;
    const INCIDENTAL_ID: u32 = 0x45bb_5678;
    const BATTLE_ID: u32 = 0x45cc_abcd;
    let setup = |e: &mut Engine, case: &engine_core::typed::diff::Case| {
        let mode = case.word(1);
        let this = sound_io_fixture(e, 0, case.word(2) != 0, case.word(3));
        let file = dirty_region(e, 0x410);
        e.mem.set_u8(file + 0x40c, 0x45);
        let chunk = case.word(0);
        e.mem.set_u32(file, file);
        e.mem
            .set_u32(file + WORD_SIZE, if mode == 0 { 0 } else { 0x45aa_1234 });
        e.mem.set_u32(file + MEMBER, chunk);
        e.mem.set_u32(file + COPY_VALUE, 0);
        e.set_jip_patches(if case.word(4) == 0 {
            0
        } else {
            engine_core::extend::jip_patches::FIXES
        });
        e.on_site(SiteSlot::new(Owner::Jip, 0x004f_49ab), |e, a| {
            assert_eq!(a[0], e.mem.u32(a[0]));
            assert_eq!(e.mem.u32(a[0] + MEMBER), SOUND_INCIDENTAL_CHUNK);
            assert_eq!(e.mem.u32(a[1]), e.mem.u32(a[0] + WORD_SIZE));
            e.mem.set_u32(a[0] + COPY_VALUE, 1);
            e.mem.set_u32(a[1], INCIDENTAL_ID);
            None
        });
        e.on_site(SiteSlot::new(Owner::Jip, 0x004f_49d2), |e, a| {
            assert_eq!(a[0], e.mem.u32(a[0]));
            assert_eq!(e.mem.u32(a[0] + MEMBER), SOUND_BATTLE_CHUNK);
            assert_eq!(e.mem.u32(a[1]), e.mem.u32(a[0] + WORD_SIZE));
            e.mem.set_u32(a[0] + COPY_VALUE, 1);
            e.mem.set_u32(a[1], BATTLE_ID);
            None
        });
        let swaps = case.word(2);
        e.register_double(GET_CHUNK, move |_, _| chunk.into_ret());
        e.register_double(0x0040_1680, move |_, _| swaps.into_ret());
        e.register(0x0047_1a10, |_, _| 0u32.into_ret());
        let size = match mode {
            0 => 0,
            1 => WORD_SIZE,
            2 => SOUND_RECORD_SIZE,
            _ => SOUND_RECORD_SIZE * 3 + 1,
        };
        e.register_double(CHUNK_SIZE, move |_, _| size.into_ret());
        e.register_double(READ_WORD, move |e, a| {
            e.mem.set_u32(a[1], if mode == 0 { 0 } else { 0x45aa_1234 });
            Ret::default()
        });
        e.register_double(READ_CHUNK, move |e, a| {
            for index in 0..a[2] / WORD_SIZE {
                e.mem.set_u32(
                    a[1] + index * WORD_SIZE,
                    if mode == 4 { 0 } else { 0x45aa_1234 + index },
                );
            }
            Ret::default()
        });
        e.register_double(0x0046_15d0, move |_, a| {
            (if mode == 5 {
                0
            } else {
                a[1].wrapping_add(0x123)
            })
            .into_ret()
        });
        let music = dirty_region(e, RECORD_SIZE);
        let table = e.mem.alloc(WORD_SIZE * 2) + WORD_SIZE;
        e.mem.set_u32(music, table);
        give_region_rtti(e, music, CAST_FORM, CAST_MUSIC, mode != 6);
        let node = e.mem.u32(e.mem.u32(e.mem.u32(FORM_MAP) + MEMBER));
        e.mem.set_u32(node + MEMBER, music);
        e.mem.set_u32(TEST_VTABLE + 0x2c, SET_MUSIC_FN);
        e.register(SET_MUSIC_FN, |e, a| {
            e.mem.set_u32(a[0] + MEMBER, a[1]);
            Ret::default()
        });
        e.register(0x005b_5e40, |_, _| Ret::default());
        vec![this, file]
    };
    Diff::new(entry!(0x004f_4860, region::load_sound_data(Ptr, Ptr) -> bool))
        .record()
        .ignore_calls(&[0x0047_c850, 0x0047_3250])
        .inputs(&[
            Input::Of(&[
                SOUND_TYPE_CHUNK,
                SOUND_INCIDENTAL_CHUNK,
                SOUND_BATTLE_CHUNK,
                SOUND_CHUNK,
                SOUND_MUSIC_CHUNK,
                0,
            ]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
            Input::Flag,
            Input::Of(&[0, 1, 2]),
            Input::Flag,
        ])
        .expect_stops(|case| case.word(0) == SOUND_CHUNK && case.word(1) >= 2 && case.word(3) != 0)
        .setup(setup)
        .run()
        .assert_same();
    for case in engine_core::typed::diff::cases(
        &[
            Input::Of(&[SOUND_INCIDENTAL_CHUNK, SOUND_BATTLE_CHUNK]),
            Input::Of(&[0, 1]),
            Input::Of(&[0]),
            Input::Of(&[0]),
            Input::Flag,
        ],
        8,
    ) {
        let mut e = Engine::new();
        let args = setup(&mut e, &case);
        assert!(region::load_sound_data(
            &mut e,
            Ptr::new(args[0]),
            Ptr::new(args[1])
        ));
        let incidental = case.word(0) == SOUND_INCIDENTAL_CHUNK;
        let expected = if case.word(4) != 0 {
            if incidental {
                INCIDENTAL_ID
            } else {
                BATTLE_ID
            }
        } else if case.word(1) == 0 {
            0
        } else {
            0x45aa_1234
        };
        assert_eq!(
            e.mem.u32(
                args[0]
                    + if incidental {
                        SOUND_MEDIA
                    } else {
                        SOUND_BATTLE
                    }
            ),
            expected
        );
        assert_eq!(e.mem.u32(args[1] + COPY_VALUE), case.word(4));
    }
}

#[test]
fn battle_media_picker_keeps_vanilla_selection_and_honors_the_entry_seam() {
    Diff::new(entry!(0x004f_4f90, region::pick_battle_media(Ptr) -> Ptr))
        .record()
        .inputs(&[
            Input::Of(NODE_COUNTS),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| {
            let this = sound_io_fixture(e, case.word(0), false, 0);
            let mode = case.word(1);
            let mut draw = 0;
            e.register_double(0x0094_4460, move |_, a| {
                assert_eq!(a, &[0, 3]);
                draw += 1;
                (if mode == 0 || (mode == 2 && draw == 2) {
                    0u32
                } else {
                    1
                })
                .into_ret()
            });
            e.register(0x0090_5330, |e, a| {
                remove_list_item(e, a[0], e.mem.u32(a[1]));
                Ret::default()
            });
            let fixed = case.word(2);
            e.set_jip_patches(if fixed == 0 {
                0
            } else {
                engine_core::extend::jip_patches::FIXES
            });
            if fixed != 0 {
                e.on_site(
                    engine_core::extend::SiteSlot::new(
                        engine_core::extend::Owner::Jip,
                        0x004f_4f90,
                    ),
                    if fixed == 1 {
                        |_, _| Some(0x1234_abcd)
                    } else {
                        |_, _| None
                    },
                );
            }
            vec![this]
        })
        .run()
        .assert_same();
}

fn remove_list_item(e: &mut Engine, head: u32, item: u32) {
    let mut node = head;
    while node != 0 {
        if e.mem.u32(node) == item {
            let next = e.mem.u32(node + WORD_SIZE);
            e.mem
                .set_u32(node, if next == 0 { 0 } else { e.mem.u32(next) });
            e.mem.set_u32(
                node + WORD_SIZE,
                if next == 0 {
                    0
                } else {
                    e.mem.u32(next + WORD_SIZE)
                },
            );
            break;
        }
        node = e.mem.u32(node + WORD_SIZE);
    }
}

#[test]
fn segment_intersections_cover_bounds_direction_degeneracy_and_both_thread_roundings() {
    const COORDINATES: &[[f32; 8]] = &[
        [0.0, 0.0, 8.0, 5.0, 0.0, 5.0, 8.0, 0.0],
        [0.0, 0.0, 2.0, 1.0, 3.0, 0.0, 4.0, 3.0],
        [0.0, 3.0, 2.0, 4.0, 0.0, -2.0, 2.0, -1.0],
        [0.0, 0.0, 8.0, 5.0, 8.0, 5.0, 12.0, 0.0],
        [0.0, 0.0, 8.0, 4.0, 2.0, 1.0, 4.0, 2.0],
        [2.0, 1.0, 2.0, 1.0, 0.0, 0.0, 8.0, 4.0],
        [0.0, 0.0, 8.0, 7.0, 0.0, 1.0, 3.0, 5.0],
        [0.0, 0.0, 8.0, 7.0, 0.0, 1.0, 8.0, 8.0],
        [f32::NAN, 0.0, 8.0, 5.0, 0.0, 5.0, 8.0, 0.0],
        [
            0.0,
            0.0,
            16_777_216.0,
            16_777_214.0,
            1.0,
            1.0,
            16_777_214.0,
            16_777_212.0,
        ],
        [
            -8_388_607.0,
            1.000_000_1,
            8_388_609.0,
            7.654_321,
            1.234_567,
            -2.345_678,
            7.654_321,
            9.876_543,
        ],
    ];
    Diff::new(entry!(0x004f_7310, region::segments_intersect(Ptr, Ptr, Ptr, Ptr) -> bool))
        .record()
        .control_words(&ROUNDING_BY_THREAD)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 2, 3, 4]),
        ])
        .setup(|e, case| {
            e.map(0x0101_2060, WORD_SIZE * 2);
            e.set_global(0x0101_2060, 0.0f64);
            let coordinates = COORDINATES[case.word(0) as usize];
            let mut points = (0..4)
                .map(|index| {
                    let point = e.mem.alloc(POINT_SIZE);
                    e.mem.set_f32(point, coordinates[index * 2]);
                    e.mem.set_f32(point + WORD_SIZE, coordinates[index * 2 + 1]);
                    point
                })
                .collect::<Vec<_>>();
            if case.word(1) & 1 != 0 {
                points.swap(0, 1);
            }
            if case.word(1) & 2 != 0 {
                points.swap(2, 3);
            }
            if case.word(2) != 0 {
                points[case.word(2) as usize - 1] = 0;
            }
            points
        })
        .run()
        .assert_same();
}

fn derived_data_fixture(e: &mut Engine, mode: u32, count: u32, kind: u32, point: bool) -> Vec<u32> {
    const REGION_LIST_VTABLE: u32 = 0x0102_40a0;
    const DATA_KIND: u32 = 0x1c;
    install_region_lists(e, u32::from(mode == 16));
    install_x_setter(e);
    e.map(REGION_PAIRS, REGION_PAIR_COUNT * REGION_PAIR_SIZE);
    e.put_vtable(REGION_LIST_VTABLE, &[0x004f_6480]);
    let mut slots = [0; 8];
    slots[0] = VIRTUAL_DELETE;
    slots[4] = TYPE_FN;
    slots[5] = VIRTUAL_COPY;
    slots[7] = BLEND_FN;
    e.put_vtable(TEST_VTABLE, &slots);
    e.register(TYPE_FN, |e, a| e.mem.u32(a[0] + DATA_KIND).into_ret());
    e.register(BLEND_FN, |e, a| {
        e.mem.set_u32(
            a[0] + MEMBER,
            e.mem
                .u32(a[0] + MEMBER)
                .wrapping_add(e.mem.u32(a[1] + MEMBER)),
        );
        e.mem.set_u32(a[0] + DATA_KIND, a[2]);
        Ret::default()
    });
    e.register(0x004f_8360, |e, a| e.mem.u32(a[0]).into_ret());
    let this = dirty_region(e, RECORD_SIZE);
    region_list(e, this + WORD_SIZE, 0);
    let cached_list = dirty_region(e, RECORD_SIZE);
    e.mem.set_u32(cached_list, TEST_VTABLE);
    region_list(e, cached_list + WORD_SIZE, 0);
    for index in 0..count {
        let region = dirty_region(e, 0x28);
        e.mem
            .set_u32(region + MEMBER, if mode == 5 { 0x20 } else { 0 });
        e.mem.set_u32(region + 0x20, if mode == 4 { 9 } else { 7 });
        let copy = if mode == 8 { 0 } else { list_item(e, 0, 0) };
        let data = list_item(e, 0, copy);
        e.mem
            .set_u32(data + DATA_KIND, if mode == 2 { kind + 1 } else { kind });
        e.mem.set_u8(
            data + DATA_OVERRIDE,
            u8::from(mode == 10 || mode == 14 || (mode == 12 && index == 1)),
        );
        e.mem.set_u8(data + DATA_IGNORE, u8::from(mode == 3));
        e.mem.set_u8(
            data + DATA_PRIORITY,
            if mode == 14 {
                0
            } else if index == 0 {
                70
            } else {
                20
            },
        );
        let data_list = e.mem.alloc(NODE_SIZE);
        e.mem.set_u32(data_list, data);
        e.mem.set_u32(region + REGION_DATA, data_list);
        let area_list = e.mem.alloc(NODE_SIZE);
        region_list(e, area_list, 0);
        for area_index in 0..3 {
            let area = e.mem.alloc(WORD_SIZE);
            e.mem.set_u32(area, u32::from(mode != 6 && area_index == 0));
            insert_list_item(e, area_list, area);
        }
        e.mem.set_u32(
            region + REGION_POINTS,
            if mode == 7 { 0 } else { area_list },
        );
        insert_list_item(e, this + WORD_SIZE, region);
    }
    let mut node = this + WORD_SIZE;
    while node != 0 && e.mem.u32(node) != 0 {
        insert_list_item(e, cached_list + WORD_SIZE, e.mem.u32(node));
        node = e.mem.u32(node + WORD_SIZE);
    }
    let slot = REGION_PAIRS + kind * REGION_PAIR_SIZE;
    if mode == 11 {
        let cached = list_item(e, 0, 0);
        e.mem.set_u32(slot, cached);
        e.mem.set_u32(slot + WORD_SIZE, cached_list);
    } else if mode == 13 {
        let cached = list_item(e, 0, 0);
        let old_list = list_item(e, 0, 0);
        e.mem.set_u32(slot, cached);
        e.mem.set_u32(slot + WORD_SIZE, old_list);
    }
    let target = dirty_point(e);
    vec![
        if mode == 1 { 0 } else { this },
        kind,
        if point { target } else { 0 },
        if mode == 15 { 0 } else { 7 },
    ]
}

#[test]
fn derived_data_filters_regions_merges_or_overrides_and_reuses_only_matching_cached_lists() {
    let check = |diff: Diff, address: u32| {
        diff.record()
            .control_words(&ROUNDING_BY_THREAD)
            .max_cases(600)
            .inputs(&[
                Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 13, 14, 15, 16]),
                Input::Of(&[0, 1, 3]),
                Input::Of(&[3, 6]),
                Input::Of(&[0, 1]),
            ])
            .expect_stops(move |case| {
                (case.word(0) == 14 && case.word(1) != 0)
                    || (case.word(0) == 16 && case.word(1) != 0)
            })
            .setup(move |e, case| {
                derived_data_fixture(
                    e,
                    case.word(0),
                    case.word(1),
                    case.word(2),
                    case.word(3) != 0 || address == 0x004f_6800,
                )
            })
    };
    Diff::new(entry!(0x004f_6850, region::derived_data(Ptr, u32, u32, u32) -> u32))
        .with(|diff| check(diff, 0x004f_6850))
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_6800, region::derived_data_at_point(Ptr, u32, Ptr, u32) -> u32))
        .with(|diff| check(diff, 0x004f_6800))
        .run()
        .assert_same();
}

fn grass_record_fixture(e: &mut Engine, loading: u32, object_kind: u32, parent_kind: u32) -> u32 {
    const TES: u32 = 0x011c_3f2c;
    const LOADING_HOLDER: u32 = 0x0074_0940;
    const LOADING_REGION: u32 = 0x0300_1210;
    const HAS_NAME: u32 = 0x0047_4cb0;
    const FILE_INDEX: u32 = 0x40c;
    install_sound_records(e, 0, 6);
    e.map(TES, WORD_SIZE);
    e.map(0x011d_e45c, WORD_SIZE);
    e.set_global(TES, u32::from(loading != 0));
    let holder = e.mem.alloc(WORD_SIZE);
    let table = e.mem.alloc(WORD_SIZE);
    e.mem.set_u32(holder, table);
    e.mem.set_u32(table, LOADING_REGION);
    let region = dirty_region(e, RECORD_SIZE);
    let table = e.mem.alloc(FORM_TEXT_SLOT + WORD_SIZE);
    e.mem.set_u32(region, table);
    e.mem.set_u32(table + FORM_TEXT_SLOT, VIRTUAL_NAME);
    e.mem.set_u32(region + MEMBER, 0x1234_abcd);
    e.mem.set_u32(region + COPY_VALUE, 0x9876_5432);
    let file = e.mem.alloc(FILE_INDEX + WORD_SIZE);
    e.mem.set_u8(file + FILE_INDEX, 0x45);
    e.mem.set_u32(region + 0x10, file);
    e.mem.set_u32(region + 0x14, 0);
    e.register_double(LOADING_HOLDER, move |_, _| holder.into_ret());
    e.register_double(LOADING_REGION, move |_, _| {
        (if loading < 2 { 0 } else { region }).into_ret()
    });
    e.register_double(HAS_NAME, move |_, _| (loading == 3).into_ret());
    e.register(0x0047_1a10, |_, _| 0u32.into_ret());
    e.register(0x0040_1170, |e, a| {
        u32::from(e.mem.u8(a[0] + WORD_SIZE)).into_ret()
    });
    e.register(0x005b_5e40, |_, _| Ret::default());
    let map = e.mem.u32(FORM_MAP);
    let buckets = e.mem.u32(map + MEMBER);
    e.mem.set_u32(buckets, 0);
    for (id, kind) in [(0x45aa_1234, object_kind), (0x45bb_1234, parent_kind)] {
        if kind != 0 {
            let object = dirty_region(e, RECORD_SIZE);
            e.mem.set_u8(object + WORD_SIZE, kind as u8);
            let node = e.mem.alloc(RECORD_SIZE);
            e.mem.set_u32(node, e.mem.u32(buckets));
            e.mem.set_u32(node + WORD_SIZE, id);
            e.mem.set_u32(node + MEMBER, object);
            e.mem.set_u32(buckets, node);
        }
    }
    let record = e.mem.alloc(POINT_SIZE);
    e.mem.set_u32(record, 0x45aa_1234);
    e.mem.set_u32(record + WORD_SIZE, 0x45bb_1234);
    record
}

#[test]
fn grass_record_load_resolves_both_ids_and_reports_missing_or_wrong_form_types() {
    Diff::new(entry!(0x004f_5620, region::load_grass_object(Ptr, Ptr) -> Ptr))
        .record()
        .ignore_calls(&[0x0046_0140, 0x0047_c850, 0x0047_3250])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 0x24, 0x25]),
            Input::Of(&[0, 0x12, 0x13]),
        ])
        .setup(|e, case| {
            let record = grass_record_fixture(e, case.word(0), case.word(1), case.word(2));
            vec![dirty_region(e, RECORD_SIZE), record]
        })
        .run()
        .assert_same();
}

#[test]
fn grass_data_loading_checks_tag_size_and_allocation_and_keeps_only_valid_objects() {
    const GRASS_VTABLE: u32 = 0x0102_3ec4;
    const GRASS_LIST_GETTER: u32 = 0x0300_1220;
    const GRASS_CHUNK: u32 = 0x5347_4452;
    Diff::new(entry!(0x004f_1980, region::load_grass_data(Ptr, Ptr) -> bool))
        .record()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            let record = grass_record_fixture(e, 0, if case.word(1) == 0 { 0 } else { 0x24 }, 0x12);
            let this = dirty_region(e, RECORD_SIZE);
            let list = dirty_region(e, RECORD_SIZE);
            region_list(e, list + WORD_SIZE, 0);
            e.mem.set_u32(list + LIST_VALUE, 0);
            let table = e.mem.alloc(0x2c);
            e.mem.set_u32(this, table);
            e.mem.set_u32(this + MEMBER, list);
            e.mem.set_u32(table + 0x28, GRASS_LIST_GETTER);
            e.register(GRASS_LIST_GETTER, |e, a| {
                e.mem.u32(a[0] + MEMBER).into_ret()
            });
            e.put_vtable(
                GRASS_VTABLE,
                &[VIRTUAL_DELETE, OBJECT_GETTER, VIRTUAL_DELETE, PARENT_GETTER],
            );
            let tag = if case.word(0) == 1 {
                MAP_CHUNK
            } else {
                GRASS_CHUNK
            };
            e.register_double(GET_CHUNK, move |_, _| tag.into_ret());
            let size = match case.word(0) {
                2 => 7,
                3 => 0,
                4 => POINT_SIZE,
                _ => 3 * POINT_SIZE,
            };
            e.register_double(CHUNK_SIZE, move |_, _| size.into_ret());
            e.register_double(READ_CHUNK, move |e, a| {
                for index in 0..a[2] / POINT_SIZE {
                    e.mem.set_u32(a[1] + index * POINT_SIZE, e.mem.u32(record));
                    e.mem.set_u32(
                        a[1] + index * POINT_SIZE + WORD_SIZE,
                        e.mem.u32(record + WORD_SIZE),
                    );
                }
                Ret::default()
            });
            let swaps = case.word(2) & 1;
            e.register_double(0x0040_1680, move |_, _| swaps.into_ret());
            e.register(0x0046_2230, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[0]).swap_bytes());
                e.mem
                    .set_u32(a[0] + WORD_SIZE, e.mem.u32(a[0] + WORD_SIZE).swap_bytes());
                Ret::default()
            });
            let fail = case.word(2) == 2;
            e.register_double(ALLOCATE, move |e, a| {
                if fail && a[1] == 0xc {
                    0u32.into_ret()
                } else {
                    dirty_region(e, a[1]).into_ret()
                }
            });
            let file = dirty_region(e, 0x28);
            e.mem.set_u32(file + 0x20, 0x1234_5678);
            vec![this, if case.word(0) == 0 { 0 } else { file }]
        })
        .run()
        .assert_same();
}

#[test]
fn full_mask_reuses_cache_or_fills_every_pixel_channel_before_creating_the_property() {
    const NI_ALLOCATE: u32 = 0x0300_1230;
    const ALLOCATOR_REFERENCE: u32 = 0x011f_6080;
    const PIXEL_CONSTRUCT: u32 = 0x00a7_c190;
    const PROPERTY_CONSTRUCT: u32 = 0x00a6_abb0;
    const RANDOM_FLOAT: u32 = 0x0047_6b70;
    const RANDOM_MAX: u32 = 0x0102_3cd8;
    const PIXEL_BYTES: u32 = 64 * 64 * 4;
    Diff::new(entry!(0x004f_2ee0, region::default_full_mask() -> Ptr))
        .record()
        .control_words(&ROUNDING_BY_THREAD)
        .max_calls(100_000)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .expect_stops(|case| case.word(0) >= 2)
        .setup(|e, case| {
            install_record_resources(e, 0);
            e.map(FULL_MASK, WORD_SIZE);
            e.map(RANDOM_MAX, WORD_SIZE);
            e.set_global(RANDOM_MAX, 255.0f32);
            let cached = dirty_region(e, RECORD_SIZE);
            e.set_global(FULL_MASK, if case.word(0) == 0 { cached } else { 0 });
            let mode = case.word(0);
            let mut allocated = 0;
            e.map(ALLOCATOR_REFERENCE, WORD_SIZE);
            let reference = e.mem.alloc(WORD_SIZE);
            let allocator = e.mem.alloc(WORD_SIZE);
            let table = e.mem.alloc(WORD_SIZE * 2);
            e.set_global(ALLOCATOR_REFERENCE, reference);
            e.mem.set_u32(reference, allocator);
            e.mem.set_u32(allocator, table);
            e.mem.set_u32(table + WORD_SIZE, NI_ALLOCATE);
            e.register_double(NI_ALLOCATE, move |e, a| {
                allocated += 1;
                if mode == allocated + 1 {
                    0u32.into_ret()
                } else {
                    dirty_region(e, e.mem.u32(a[1])).into_ret()
                }
            });
            e.register(PIXEL_CONSTRUCT, |e, a| {
                assert_eq!(&a[1..], &[64, 64, 0x011a_a2a0, 1, 1]);
                let bytes = dirty_region(e, PIXEL_BYTES);
                let table = e.mem.alloc(WORD_SIZE * 2);
                e.mem.set_u32(table, 0);
                e.mem.set_u32(table + WORD_SIZE, PIXEL_BYTES);
                e.mem.set_u32(a[0] + 0x50, bytes);
                e.mem.set_u32(a[0] + 0x5c, table);
                e.mem.set_u32(a[0] + 0x60, 1);
                a[0].into_ret()
            });
            let mut draws = 0;
            e.register_double(RANDOM_FLOAT, move |_, a| {
                assert_eq!(a, &[0, 255.0f32.to_bits()]);
                draws += 1;
                (f64::from((draws * 17) % 256) + 0.75).into_ret()
            });
            e.register(0x0043_8170, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                a[0].into_ret()
            });
            e.register(0x0043_81b0, |e, a| {
                e.mem.set_u32(a[0], 0);
                Ret::default()
            });
            e.register(PROPERTY_CONSTRUCT, |e, a| {
                assert_eq!(e.mem.u32(a[2]), 0x0102_3cbc);
                assert_eq!(
                    (0..3)
                        .map(|i| e.mem.u32(a[3] + i * WORD_SIZE))
                        .collect::<Vec<_>>(),
                    [6, 3, 2]
                );
                let base = e.mem.alloc(WORD_SIZE);
                let map = dirty_region(e, RECORD_SIZE);
                e.mem.set_u32(base, map);
                e.mem.set_u32(a[0] + TEXTURE_MAPS + WORD_SIZE, base);
                e.mem.set_u32(a[0] + WORD_SIZE, 1);
                a[0].into_ret()
            });
            e.register(engine_core::sync_direct::INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                value.into_ret()
            });
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn imposter_membership_uses_player_regions_then_cell_fallback_and_scans_empty_items() {
    const PLAYER: u32 = 0x011d_ea3c;
    const GET_WORLD_LOCATION: u32 = 0x0057_5650;
    const LOCATION_CELL: u32 = 0x0052_7900;
    const CELL_REGION_LIST: u32 = 0x0054_7110;
    Diff::new(entry!(0x004f_2640, region::player_has_imposter(u32) -> bool))
        .record()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 0x1234, 0x5678, 0x9876]),
        ])
        .setup(|e, case| {
            install_region_lists(e, 0);
            e.map(PLAYER, WORD_SIZE);
            let player = e.mem.alloc(0x770);
            e.set_global(PLAYER, player);
            let fallback = e.mem.alloc(RECORD_SIZE);
            let regions = if case.word(0) == 0 {
                player + 0x764
            } else {
                fallback
            };
            region_list(e, regions + WORD_SIZE, 3);
            let mut node = regions + WORD_SIZE;
            let mut index = 0;
            while node != 0 {
                let region = e.mem.u32(node);
                let data_list = e.mem.alloc(NODE_SIZE);
                let data = list_item(e, if index == 0 { 7 } else { 8 }, 0);
                e.mem.set_u32(data_list, data);
                e.mem.set_u32(region + REGION_DATA, data_list);
                e.mem.set_u32(data + MEMBER, 0);
                e.mem.set_u32(data + MEMBER + WORD_SIZE, 0);
                for item in [0x5678, 0, 0x1234] {
                    insert_list_item(e, data + MEMBER, item);
                }
                node = e.mem.u32(node + WORD_SIZE);
                index += 1;
            }
            e.register(GET_WORLD_LOCATION, |e, a| {
                e.mem.set_u32(a[1], a[0]);
                a[1].into_ret()
            });
            e.register(LOCATION_CELL, |e, a| e.mem.u32(a[0]).into_ret());
            let present = case.word(0) != 3;
            e.register_double(CELL_REGION_LIST, move |_, a| {
                assert_eq!(a[1], 1);
                (if present { fallback } else { 0 }).into_ret()
            });
            if case.word(0) == 2 {
                e.mem.set_u32(player + 0x768, 0);
            }
            vec![case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn point_saving_preserves_float_bits_and_grows_at_capacity_boundaries() {
    const CAPACITY: u32 = 0x400;
    Diff::new(entry!(0x004f_77c0, region::save_points(Ptr)))
        .record()
        .ignore_calls(&[MEMORY_MANAGER, SAVE_SWAPS, SWAP_CHUNK_HEADER, 0x0040_1080])
        .max_calls(300_000)
        .inputs(&[
            Input::Of(&[
                0,
                1,
                3,
                CAPACITY - 1,
                CAPACITY,
                CAPACITY + 1,
                2 * CAPACITY + 1,
            ]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            install_region_lists(e, 0);
            install_save_buffer(e, 0x10000, case.word(1) != 0);
            let this = dirty_region(e, 0x28);
            e.mem.set_u32(this, 0);
            e.mem.set_u32(this + WORD_SIZE, 0);
            e.mem.set_u32(this + 0x20, 0x7788_aa55);
            for index in 0..case.word(0) {
                let point = e.mem.alloc(POINT_SIZE);
                e.mem.set_u32(point, 0x8000_0000 | index);
                e.mem.set_u32(point + WORD_SIZE, 0x7fa1_0000 | index);
                insert_list_item(e, this, point);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn data_blends_preserve_override_precedence_payloads_and_thread_rounding() {
    const BLEND_SCALE: u32 = 0x0102_3b88;
    const ROUND_DOWN: u32 = 0x0040_6cc0;
    const SET_PAYLOAD: u32 = 0x0300_1200;
    const KIND: u32 = 0x1c;
    const OBJECT_VTABLE: u32 = TEST_VTABLE + 0x100;

    let check = |diff: Diff, kind: u32| {
        diff.record()
            .control_words(&ROUNDING_BY_THREAD)
            .max_cases(1200)
            .inputs(&[
                Input::Of(&[0, 1, 2, 3]),
                Input::Of(&[0, 1, 2, 3, 4, 5, 8, 15]),
                Input::Of(&[0, 1, 31, 50, 100, 101, 255]),
                Input::Of(&[0, 31, 99, 100, 255]),
            ])
            .setup(move |e, case| {
                install_region_lists(e, 0);
                e.map(0x0101_2060, 16);
                e.mem.set_u64(0x0101_2060, 0.0f64.to_bits());
                e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
                e.map(0x0101_7a40, 8);
                e.mem.set_u64(0x0101_7a40, 100.0f64.to_bits());
                e.map(BLEND_SCALE, 8);
                e.set_global(BLEND_SCALE, f64::from(0.005f32));
                e.register_double(ROUND_DOWN, |_, a| {
                    f64::from(f32::from_bits(a[0])).floor().into_ret()
                });
                e.register_double(WEATHER_LIST_MERGE, |e, a| {
                    let old = if a[2] == 0 { 0 } else { e.mem.u32(a[0]) };
                    e.mem.set_u32(a[0], old.wrapping_add(e.mem.u32(a[1])));
                    e.mem.set_u32(a[0] + WORD_SIZE, a[2]);
                    Ret::default()
                });
                e.put_vtable(
                    OBJECT_VTABLE,
                    &[
                        VIRTUAL_DELETE,
                        OBJECT_GETTER,
                        VIRTUAL_DELETE,
                        PARENT_GETTER,
                        TYPE_FN,
                        VIRTUAL_COPY,
                    ],
                );
                let mut slots = [0; 13];
                slots[4] = TYPE_FN;
                let getter = if kind == 4 { 11 } else { 10 };
                slots[getter] = VIRTUAL_NAME;
                slots[getter + 1] = SET_PAYLOAD;
                e.put_vtable(TEST_VTABLE, &slots);
                e.register_double(TYPE_FN, |e, a| e.mem.u32(a[0] + KIND).into_ret());
                e.register_double(VIRTUAL_NAME, move |e, a| {
                    let value = e.mem.u32(a[0] + MEMBER);
                    if kind == 5 {
                        e.mem.set_u32(a[1], value);
                    }
                    value.into_ret()
                });
                e.register_double(SET_PAYLOAD, move |e, a| {
                    let value = if kind == 5 { e.mem.u32(a[1]) } else { a[1] };
                    e.mem.set_u32(a[0] + MEMBER, value);
                    true.into_ret()
                });
                let this = dirty_region(e, RECORD_SIZE);
                let source = dirty_region(e, RECORD_SIZE);
                for (object, flags, weight, payload) in [
                    (this, case.word(1), case.word(2), 0x1234),
                    (source, case.word(1) >> 2, case.word(3), 0x5678),
                ] {
                    e.mem.set_u32(object, TEST_VTABLE);
                    e.mem.set_u8(object + DATA_OVERRIDE, (flags & 1) as u8);
                    e.mem.set_u8(object + DATA_IGNORE, ((flags >> 1) & 1) as u8);
                    e.mem.set_u8(object + DATA_PRIORITY, weight as u8);
                    e.mem.set_u32(object + KIND, kind);
                    e.mem.set_u32(object + MEMBER, payload);
                    if kind == 6 {
                        let list = dirty_region(e, 0x14);
                        e.mem.set_u32(list + WORD_SIZE, 0);
                        e.mem.set_u32(list + MEMBER, 0);
                        e.mem.set_u8(list + 0xc, 0);
                        e.mem.set_u32(list + 0x10, 0);
                        for index in 0..2 {
                            let copy = list_item(e, index + 1, 0);
                            let item = list_item(e, index + 1, copy);
                            e.mem.set_u32(copy, OBJECT_VTABLE);
                            e.mem.set_u32(item, OBJECT_VTABLE);
                            insert_list_item(e, list + WORD_SIZE, item);
                        }
                        e.mem.set_u32(object + MEMBER, list);
                    }
                }
                if case.word(0) == 2 {
                    e.mem.set_u32(source + KIND, 9);
                }
                vec![
                    this,
                    if case.word(0) == 0 { 0 } else { source },
                    u32::from(case.word(0) != 3),
                ]
            })
    };
    Diff::new(entry!(0x004f_1be0, region::blend_grass_data(Ptr, Ptr, u32)))
        .with(|diff| check(diff, 6))
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004f_5320,
        region::blend_weather_data(Ptr, Ptr, u32)
    ))
    .with(|diff| check(diff, 3))
    .run()
    .assert_same();
    Diff::new(entry!(0x004f_4000, region::blend_map_data(Ptr, Ptr, u32)))
        .with(|diff| check(diff, 4))
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_4cf0, region::blend_sound_data(Ptr, Ptr, u32)))
        .with(|diff| check(diff, 7))
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004f_2b90,
        region::blend_landscape_data(Ptr, Ptr, u32)
    ))
    .with(|diff| check(diff, 5))
    .run()
    .assert_same();
}

fn give_region_rtti(e: &mut Engine, object: u32, source: u32, target: u32, succeeds: bool) {
    let vtable = e.mem.u32(object);
    let records = e.mem.alloc(0x100);
    rtti_records::Rtti::name_types(e, &[source, target]);
    let finds = if succeeds {
        vec![(target, 0)]
    } else {
        Vec::new()
    };
    let locator = rtti_records::Rtti::new(e, records, 0x100).class(e, &finds, &[source]);
    rtti_records::Rtti::give(e, vtable, locator);
}

#[test]
fn region_initialization_resolves_world_and_visits_data_until_empty() {
    const CAST_WORLD: u32 = 0x0118_3fd0;
    Diff::new(entry!(0x004f_0f80, region::init_region(Ptr)))
        .record()
        .ignore_calls(&[0x0047_c850, 0x0046_0140])
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(NODE_COUNTS)])
        .setup(|e, case| {
            install_sound_records(e, 0, 7);
            e.map(0x011d_e45c, WORD_SIZE);
            e.map(0x011c_3f2c, WORD_SIZE);
            e.set_global(0x011c_3f2c, 0x1234_5678u32);
            let this = dirty_region(e, 0x28);
            e.mem.set_u32(this + 0x10, 0);
            e.mem.set_u32(this + 0x14, 0);
            e.mem
                .set_u32(this + 0x20, if case.word(0) == 1 { 0 } else { 0x45aa_1234 });
            let list = e.mem.alloc(NODE_SIZE);
            region_list(e, list, case.word(1));
            e.mem.set_u32(this + REGION_DATA, list);
            let mut node = list;
            let mut index = 0;
            while node != 0 && e.mem.u32(node) != 0 {
                let item = e.mem.u32(node);
                e.mem.set_u32(item + MEMBER, 0);
                if case.word(0) == 3 && index == 1 {
                    e.mem.set_u32(node, 0);
                }
                node = e.mem.u32(node + WORD_SIZE);
                index += 1;
            }
            e.mem.set_u32(TEST_VTABLE + 0xc, PARENT_GETTER);
            e.register(PARENT_GETTER, |e, a| {
                e.mem.set_u32(a[0] + MEMBER, a[1]);
                Ret::default()
            });
            let object = dirty_region(e, RECORD_SIZE);
            let table = e.mem.alloc(WORD_SIZE * 2) + WORD_SIZE;
            e.mem.set_u32(object, table);
            give_region_rtti(e, object, CAST_FORM, CAST_WORLD, case.word(0) != 2);
            let map = e.mem.u32(FORM_MAP);
            let bucket = e.mem.u32(map + MEMBER);
            e.mem.set_u32(e.mem.u32(bucket) + MEMBER, object);
            let skip = u32::from(case.word(0) == 0);
            e.register_double(0x0040_13e0, move |_, _| skip.into_ret());
            e.register_double(0x0054_9580, |_, _| true.into_ret());
            e.register_double(0x0048_2f20, |_, _| false.into_ret());
            e.register(0x0058_6280, |_, _| Ret::default());
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn region_game_save_counts_empty_and_nonempty_nodes_and_rounds_values() {
    const SAVE: u32 = 0x011d_e45c;
    Diff::new(entry!(0x004f_1300, region::save_region_game()))
        .record()
        .control_words(&ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            install_region_lists(e, 0);
            e.map(SAVE, WORD_SIZE);
            e.map(0x011c_3f2c, WORD_SIZE);
            let tes = e.mem.alloc(0x1dc);
            let save = dirty_region(e, 0x100);
            e.mem.set_u32(save, 0);
            e.mem.set_u32(save + 0x14, save + 0x20);
            e.set_global(SAVE, save);
            e.set_global(0x011c_3f2c, tes);
            let owner = e.mem.alloc(RECORD_SIZE);
            region_list(e, owner + WORD_SIZE, case.word(0));
            if case.word(0) == 2 {
                e.mem.set_u32(owner + WORD_SIZE, 0);
            }
            e.mem
                .set_u32(tes + 0x1d8, if case.word(0) == 3 { 0 } else { owner });
            for at in [0x0085_79b0, 0x0085_7a10] {
                e.register(at, |e, a| {
                    let offset = e.mem.u32(a[0]);
                    let mut bytes = vec![0; a[2] as usize];
                    e.mem.read(a[1], &mut bytes);
                    e.mem.write(a[0] + 0x20 + offset, &bytes);
                    e.mem.set_u32(a[0], offset + a[2]);
                    Ret::default()
                });
            }
            e.register(0x0052_6ae0, |_, _| {
                (1.0 + 2f64.powi(-24) + 2f64.powi(-48)).into_ret()
            });
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn point_loader_checks_size_and_updates_all_four_bounds() {
    Diff::new(entry!(0x004f_79f0, region::load_points(Ptr, Ptr) -> bool))
        .record()
        .control_words(&ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 8, 24]), Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            install_region_lists(e, 0);
            let this = dirty_region(e, 0x28);
            e.mem.set_u32(this, 0);
            e.mem.set_u32(this + WORD_SIZE, 0);
            for offset in [0x10, 0x14] {
                e.mem.set_f32(this + offset, 2.5);
            }
            for offset in [0x18, 0x1c] {
                e.mem.set_f32(this + offset, -1.25);
            }
            let file = dirty_region(e, RECORD_SIZE);
            let size = case.word(0);
            let tag = if case.word(1) == 2 { 0 } else { 0x444c_5052u32 };
            e.register_double(GET_CHUNK, move |_, _| tag.into_ret());
            e.register_double(CHUNK_SIZE, move |_, _| size.into_ret());
            let mode = case.word(1);
            e.register_double(READ_CHUNK, move |e, a| {
                for (index, (x, y)) in [(-7.0f32, 9.0f32), (2.5, -1.25), (11.0, -13.0)]
                    .into_iter()
                    .enumerate()
                    .take((a[2] / POINT_SIZE) as usize)
                {
                    let at = a[1] + index as u32 * POINT_SIZE;
                    let x = if mode == 3 { f32::NAN } else { x }.to_bits();
                    e.mem
                        .set_u32(at, if mode == 4 { x.swap_bytes() } else { x });
                    e.mem.set_u32(
                        at + Y,
                        if mode == 4 {
                            y.to_bits().swap_bytes()
                        } else {
                            y.to_bits()
                        },
                    );
                }
                Ret::default()
            });
            let swaps = u32::from(mode & 1 != 0 || mode == 4);
            e.register_double(0x0040_1680, move |_, _| swaps.into_ret());
            e.register(0x0040_1080, |e, a| {
                assert_eq!(a[1], 0);
                e.mem.set_u32(a[0], e.mem.u32(a[0]).swap_bytes());
                Ret::default()
            });
            e.register(0x005b_5e40, |_, _| Ret::default());
            vec![this, if mode == 1 { 0 } else { file }]
        })
        .run()
        .assert_same();
}

#[test]
fn region_cleanup_empties_both_lists_before_deleting_point_lists() {
    Diff::new(entry!(0x004f_0ef0, region::clear_region(Ptr)))
        .record()
        .inputs(&[Input::Of(NODE_COUNTS), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            install_region_lists(e, 0);
            let this = dirty_region(e, 0x28);
            let data = dirty_region(e, RECORD_SIZE);
            region_list(e, data, case.word(0));
            e.mem.set_u8(data + MEMBER, 0);
            let points = e.mem.alloc(NODE_SIZE);
            region_list(e, points, case.word(0));
            e.mem
                .set_u32(this + REGION_DATA, if case.word(1) == 1 { 0 } else { data });
            e.mem.set_u32(
                this + REGION_POINTS,
                if case.word(1) == 2 { 0 } else { points },
            );
            e.register(0x004f_0a10, |e, a| {
                assert_eq!(a[1], 1);
                e.mem.set_u32(a[0], RELEASED);
                Ret::default()
            });
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn weather_update_clears_stale_weather_before_lookup_and_cast() {
    const CAST_DATA: u32 = 0x0118_99cc;
    const CAST_WEATHER: u32 = 0x0118_99e8;
    Diff::new(entry!(0x004f_1050, region::update_weather(Ptr)))
        .record()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            install_region_lists(e, 0);
            let this = dirty_region(e, 0x28);
            let list = dirty_region(e, RECORD_SIZE);
            let table = e.mem.alloc(0x18) + WORD_SIZE;
            e.mem.set_u32(table + 0x10, TYPE_FN);
            let data = dirty_region(e, RECORD_SIZE);
            e.mem.set_u32(data, table);
            e.mem.set_u32(data + WORD_SIZE, 3);
            give_region_rtti(e, data, CAST_DATA, CAST_WEATHER, case.word(0) == 3);
            e.mem
                .set_u32(list, if case.word(0) == 1 { 0 } else { data });
            e.mem.set_u32(list + WORD_SIZE, 0);
            e.mem
                .set_u32(this + REGION_DATA, if case.word(0) == 0 { 0 } else { list });
            e.register(0x004f_10b0, |_, _| 0x1234_5678u32.into_ret());
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn imposter_initialization_retries_removed_nodes_and_retains_the_last_cast() {
    const CAST_REFERENCE: u32 = 0x0118_41cc;
    Diff::new(entry!(0x004f_2290, region::init_imposter_data(Ptr, Ptr)))
        .record()
        .ignore_calls(&[0x0047_c850, 0x0046_0140])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            install_sound_records(e, 0, 8);
            e.map(0x011d_e45c, WORD_SIZE);
            let this = dirty_region(e, RECORD_SIZE);
            e.mem.set_u32(this + MEMBER, 0);
            e.mem.set_u32(this + MEMBER + WORD_SIZE, 0);
            let object = dirty_region(e, RECORD_SIZE);
            let table = e.mem.alloc(WORD_SIZE * 2) + WORD_SIZE;
            e.mem.set_u32(object, table);
            give_region_rtti(e, object, CAST_FORM, CAST_REFERENCE, case.word(0) != 2);
            let map = e.mem.u32(FORM_MAP);
            let bucket = e.mem.u32(map + MEMBER);
            let entry = e.mem.u32(bucket);
            e.mem.set_u32(entry + MEMBER, object);
            let file = e.mem.alloc(RECORD_SIZE);
            if case.word(0) != 0 {
                insert_list_item(e, this + MEMBER, 0x45aa_1234);
                if case.word(0) >= 3 {
                    insert_list_item(e, this + MEMBER, 0);
                    insert_list_item(e, this + MEMBER, 0x45aa_1234);
                    insert_list_item(e, this + MEMBER, 0xdead_abcd);
                }
            }
            if case.word(0) == 4 {
                e.mem.set_u32(this + MEMBER, 0);
            }
            vec![this, if case.word(1) == 0 { 0 } else { file }]
        })
        .run()
        .assert_same();
}

fn imposter_reference(e: &mut Engine, mode: u32) -> u32 {
    let reference = dirty_region(e, 0x40);
    let root = dirty_region(e, 0x40);
    let node = dirty_region(e, 0x40);
    let table = e.mem.alloc(ROOT_SLOT + WORD_SIZE);
    let root_table = e.mem.alloc(0x14);
    e.mem.set_u32(reference, table);
    e.mem.set_u32(table + ROOT_SLOT, ROOT_FN);
    e.mem.set_u32(table + FORM_TEXT_SLOT, VIRTUAL_NAME);
    e.mem
        .set_u32(reference + MEMBER, if mode == 0 { 0 } else { root });
    e.mem.set_u32(root, root_table);
    e.mem.set_u32(root_table + 0x10, ROOT_NODE_FN);
    e.mem
        .set_u32(root + MEMBER, if mode == 1 { 0 } else { node });
    e.mem.set_u32(root + SCENE_FLAGS, 0x91ab_cdef);
    e.mem.set_u32(node + SCENE_FLAGS, 0x8abc_def1);
    for at in [ROOT_FN, ROOT_NODE_FN] {
        e.register(at, |e, a| e.mem.u32(a[0] + MEMBER).into_ret());
    }
    e.register(VIRTUAL_NAME, |_, _| 0x1234_5678u32.into_ret());
    e.register_double(IS_IMPOSTER, |e, a| {
        (e.mem.u8(a[0] + DATA_OVERRIDE) != 0).into_ret()
    });
    e.register(SET_IMPOSTER, |e, a| {
        e.mem.set_u8(a[0] + DATA_OVERRIDE, a[1] as u8);
        Ret::default()
    });
    e.register(0x005b_5e40, |_, _| Ret::default());
    reference
}

#[test]
fn imposter_visibility_preserves_root_and_child_paths() {
    let check = |diff: Diff, address: u32| {
        diff.record()
            .inputs(&[
                Input::Of(&[0, 1, 2, 3]),
                Input::Of(FLAGS),
                Input::Of(&[0, 1]),
            ])
            .setup(move |e, case| {
                let reference = imposter_reference(e, case.word(0));
                e.mem
                    .set_u8(reference + DATA_OVERRIDE, (case.word(0) & 1) as u8);
                let this = if address == 0x004f_2480 {
                    let list = dirty_region(e, RECORD_SIZE);
                    let head = list + MEMBER;
                    let tail = e.mem.alloc(NODE_SIZE);
                    e.mem.set_u32(head, 0);
                    e.mem.set_u32(head + WORD_SIZE, tail);
                    e.mem.set_u32(tail, reference);
                    if case.word(0) == 3 {
                        e.mem.set_u32(list + MEMBER, 0);
                        e.mem.set_u32(list + MEMBER + WORD_SIZE, 0);
                    }
                    list
                } else if address == 0x004f_24e0 && case.word(0) == 3 {
                    0
                } else {
                    reference
                };
                vec![this, case.word(1), case.word(2)]
            })
    };
    Diff::new(entry!(0x004f_2620, region::set_imposter_node_flag(Ptr, u8)))
        .with(|diff| check(diff, 0x004f_2620))
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004f_24e0,
        region::set_imposter_visible(Ptr, u8, u8)
    ))
    .with(|diff| check(diff, 0x004f_24e0))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004f_2480,
        region::set_imposters_visible(Ptr, u8, u8)
    ))
    .with(|diff| check(diff, 0x004f_2480))
    .run()
    .assert_same();
}

#[test]
fn imposter_insert_and_load_walk_ids_and_preserve_duplicates() {
    let check = |diff: Diff, address: u32| {
        diff.record()
            .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 1, 2, 3])])
            .setup(move |e, case| {
                install_region_lists(e, 0);
                let this = dirty_region(e, RECORD_SIZE);
                e.mem.set_u32(this + MEMBER, 0);
                e.mem.set_u32(this + MEMBER + WORD_SIZE, 0);
                if address == 0x004f_2390 {
                    if case.word(1) != 0 {
                        insert_list_item(e, this + MEMBER, 0x1234_abcd);
                    }
                    return vec![this, 0x1234_abcd];
                }
                let file = dirty_region(e, RECORD_SIZE);
                let size = case.word(0) * WORD_SIZE;
                let tag = if case.word(1) == 1 {
                    MAP_CHUNK
                } else {
                    IMPOSTER_CHUNK
                };
                e.register_double(GET_CHUNK, move |_, _| tag.into_ret());
                e.register_double(CHUNK_SIZE, move |_, _| size.into_ret());
                e.register(READ_CHUNK, |e, a| {
                    for index in 0..a[2] / WORD_SIZE {
                        e.mem
                            .set_u32(a[1] + index * WORD_SIZE, 0x1234_0000 + index % 2);
                    }
                    Ret::default()
                });
                let fixes = case.word(1) & 1;
                e.register_double(0x0040_1680, move |_, _| fixes.into_ret());
                e.register(0x0040_1080, |e, a| {
                    assert_eq!(a[1], 0);
                    e.mem.set_u32(a[0], e.mem.u32(a[0]) ^ 0x0200_0000);
                    Ret::default()
                });
                vec![this, if case.word(1) == 2 { 0 } else { file }]
            })
    };
    Diff::new(entry!(0x004f_2390, region::add_imposter(Ptr, u32) -> bool))
        .with(|diff| check(diff, 0x004f_2390))
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_2190, region::load_imposter_data(Ptr, Ptr) -> bool))
        .with(|diff| check(diff, 0x004f_2190))
        .run()
        .assert_same();
}

#[test]
fn manager_constructs_each_supported_data_type_and_handles_allocation_failure() {
    Diff::new(entry!(0x004f_3690, region::construct_region_data(Ptr, u32) -> Ptr))
        .record()
        .inputs(&[
            Input::Of(&[0, 2, 3, 4, 5, 6, 7, 8, 9, u32::MAX]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            install_region_lists(e, case.word(1));
            e.map(0x0102_3000, 0x1000);
            e.mem.write(0x0102_3d10, b"Default\0");
            vec![dirty_region(e, RECORD_SIZE), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn manager_load_dispatches_each_chunk_and_keeps_current_data() {
    const CONSTRUCT: u32 = 0x0300_1120;
    const INIT: u32 = 0x0300_1130;
    const LOAD: u32 = 0x0300_1140;
    const CAST_BASE: u32 = 0x0300_1200;
    for tag in [
        DATA_CHUNK,
        0x5457_4452,
        MAP_CHUNK,
        0x5347_4452,
        0x444d_4452,
        0x4253_4452,
        0x4453_4452,
        0x4953_4452,
        0x4e4c_4452,
        ICON,
        IMPOSTER_CHUNK,
        0,
    ] {
        Diff::new(entry!(0x004f_3a00, region::load_region_data(Ptr, Ptr, Ptr) -> bool))
            .record()
            .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1])])
            .setup(move |e, case| {
                install_region_lists(e, 0);
                e.map(MANAGER_DATA, WORD_SIZE);
                let this = dirty_region(e, RECORD_SIZE);
                let table = e.mem.alloc(0x24);
                e.mem.set_u32(this, table);
                e.mem.set_u32(table + WORD_SIZE, CONSTRUCT);
                let data = dirty_region(e, RECORD_SIZE);
                let data_table = e.mem.alloc(0x28);
                e.mem.set_u32(data, data_table);
                e.mem.set_u32(data_table + MEMBER, INIT);
                e.mem.set_u32(data_table + 0x24, LOAD);
                let present = case.word(0) != 3;
                e.register_double(CONSTRUCT, move |_, a| {
                    assert_eq!(a[1], 7);
                    (if present { data } else { 0 }).into_ret()
                });
                for slot in (0xc..=0x20).step_by(WORD_SIZE as usize) {
                    let address = CAST_BASE + slot;
                    e.mem.set_u32(table + slot, address);
                    e.register_double(address, move |e, a| {
                        e.mem.set_u32(a[0] + COPY_VALUE, slot);
                        (if present { a[1] } else { 0 }).into_ret()
                    });
                }
                e.register(INIT, |e, a| {
                    e.mem.set_u32(a[0] + WORD_SIZE, e.mem.u32(a[1]));
                    Ret::default()
                });
                e.register(LOAD, |e, a| {
                    e.mem.set_u32(a[0] + MEMBER, a[1]);
                    Ret::default()
                });
                e.register_double(GET_CHUNK, move |_, _| tag.into_ret());
                let swaps = case.word(1);
                e.register_double(READ_CHUNK, move |e, a| {
                    e.mem
                        .set_u32(a[1], if swaps != 0 { 7u32.swap_bytes() } else { 7 });
                    e.mem.set_u32(a[1] + WORD_SIZE, 0x1122_3344);
                    Ret::default()
                });
                e.register_double(0x0040_1680, move |_, _| swaps.into_ret());
                e.register(SWAP_WORD, |e, a| {
                    e.mem.set_u32(a[0], e.mem.u32(a[0]).swap_bytes());
                    Ret::default()
                });
                e.set_global(MANAGER_DATA, data);
                let file = dirty_region(e, RECORD_SIZE);
                let region = dirty_region(e, 0x28);
                let list = e.mem.alloc(NODE_SIZE);
                e.mem.set_u32(region + REGION_DATA, list);
                vec![
                    this,
                    if case.word(0) == 1 { 0 } else { file },
                    if case.word(0) == 2 { 0 } else { region },
                ]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn player_region_list_is_embedded_and_world_change_notifies_only_active_worlds() {
    Diff::new(entry!(0x004f_2770, region::player_region_list(Ptr) -> u32))
        .record()
        .inputs(&[Input::Of(&[0, 0x1234_5678, u32::MAX])])
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_1260, region::set_world_space(Ptr, u32)))
        .record()
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            const TES: u32 = 0x011c_3f2c;
            e.map(TES, WORD_SIZE);
            e.set_global(TES, 0x1234_5678u32);
            let active = case.word(1);
            let testing = case.word(2);
            e.register_double(0x0054_9580, move |_, _| active.into_ret());
            e.register_double(0x0048_2f20, move |_, _| testing.into_ret());
            e.register(0x0058_6280, |_, _| Ret::default());
            vec![dirty_region(e, 0x24), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn grass_data_copy_preserves_header_and_deep_copies_owned_lists() {
    let check = |diff: Diff, address: u32| {
        diff.record()
            .inputs(&[Input::Of(NODE_COUNTS), Input::Of(&[0, 1, 2])])
            .setup(move |e, case| {
                install_region_lists(e, if case.word(1) == 2 { 1 } else { 0 });
                let source = dirty_region(e, RECORD_SIZE);
                let list = dirty_region(e, RECORD_SIZE);
                region_list(e, list + WORD_SIZE, case.word(0));
                e.mem.set_u8(list + LIST_OWNS, u8::from(case.word(1) != 0));
                e.mem.set_u32(source + DATA_OVERRIDE, 0xa735_91fe);
                e.mem.set_u32(source + MEMBER, list);
                if address == 0x004f_16c0 {
                    vec![dirty_region(e, RECORD_SIZE), source]
                } else {
                    vec![source]
                }
            })
            .expect_stops(move |case| {
                address == 0x004f_16c0 && case.word(0) != 0 && case.word(1) == 2
            })
    };
    Diff::new(entry!(0x004f_16c0, region::copy_construct_grass_data(Ptr, Ptr) -> Ptr))
        .with(|diff| check(diff, 0x004f_16c0))
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_1b60, region::copy_grass_data(Ptr) -> Ptr))
        .with(|diff| check(diff, 0x004f_1b60))
        .run()
        .assert_same();
}

#[test]
fn weather_load_restores_warnings_and_reports_only_signed_count_growth_with_a_form() {
    Diff::new(entry!(
        0x004f_51f0,
        region::load_weather_data(Ptr, Ptr, Ptr)
    ))
    .record()
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let (before, after) = match case.word(1) {
            0 => (7i32, 7i32),
            1 => (7, 8),
            2 => (7, 6),
            _ => (i32::MAX, i32::MIN),
        };
        let mut first = true;
        e.register_double(0x0046_e8a0, move |_, _| {
            let count = if first { before } else { after };
            first = false;
            count.into_ret()
        });
        for at in [0x0043_b2b0, 0x0058_2940, 0x005b_5e40] {
            e.register(at, |_, _| Ret::default());
        }
        e.put_vtable(TEST_VTABLE, &[VIRTUAL_NAME]);
        e.mem.set_u32(TEST_VTABLE + 0x130, VIRTUAL_NAME);
        e.register(VIRTUAL_NAME, |_, _| 0x1234_5678u32.into_ret());
        let form = dirty_region(e, RECORD_SIZE);
        e.mem.set_u32(form, TEST_VTABLE);
        vec![
            dirty_region(e, RECORD_SIZE),
            0x2345_6789,
            if case.word(0) == 0 { 0 } else { form },
        ]
    })
    .run()
    .assert_same();
}

fn nested_grass_fixture(e: &mut Engine, mode: u32) -> Vec<u32> {
    install_region_lists(e, 0);
    let this = dirty_region(e, RECORD_SIZE);
    region_list(e, this + WORD_SIZE, 0);
    if mode != 1 {
        for _ in 0..3 {
            let item = dirty_region(e, 0x38);
            e.mem.set_u32(item, TEST_VTABLE);
            insert_list_item(e, this + WORD_SIZE, item);
        }
    }
    let nested = dirty_region(e, RECORD_SIZE);
    region_list(e, nested + WORD_SIZE, 0);
    let wanted = if mode == 0 { 0 } else { 0x1234_5678 };
    if mode != 4 {
        insert_list_item(e, nested + WORD_SIZE, wanted);
    }
    let mut node = this + WORD_SIZE;
    let mut index = 0;
    while node != 0 && e.mem.u32(node) != 0 {
        let item = e.mem.u32(node);
        let empty = dirty_region(e, RECORD_SIZE);
        region_list(e, empty + WORD_SIZE, 0);
        e.mem
            .set_u32(item + 0x34, if index == 2 { nested } else { empty });
        let object = dirty_region(e, RECORD_SIZE);
        let vtable = e.mem.alloc(WORD_SIZE * 2) + WORD_SIZE;
        let records = e.mem.alloc(0x100);
        rtti_records::Rtti::name_types(e, &[CAST_FORM, CAST_LIST_FORM]);
        let finds = if mode == 6 {
            Vec::new()
        } else {
            vec![(CAST_LIST_FORM, 0)]
        };
        let locator = rtti_records::Rtti::new(e, records, 0x100).class(e, &finds, &[CAST_FORM]);
        rtti_records::Rtti::give(e, vtable, locator);
        e.mem.set_u32(object, vtable);
        e.mem
            .set_u32(item + WORD_SIZE, if mode == 5 { 0 } else { object });
        node = e.mem.u32(node + WORD_SIZE);
        index += 1;
    }
    if mode == 2 {
        insert_list_item(e, this + WORD_SIZE, wanted);
    }
    vec![this, wanted]
}

#[test]
fn recursive_contains_checks_direct_nested_and_rtti_filtered_lists() {
    Diff::new(entry!(0x004f_6e60, region::contains_form(Ptr, u32, u8, u8) -> bool))
        .record()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            let mut args = nested_grass_fixture(e, case.word(0));
            args.extend([case.word(1), case.word(2)]);
            args
        })
        .run()
        .assert_same();
    let mut e = Engine::new();
    let args = nested_grass_fixture(&mut e, 3);
    e.call_log = Some(Vec::new());
    assert!(region::contains_form(
        &mut e,
        Ptr::new(args[0]),
        args[1],
        1,
        0
    ));
    assert_eq!(
        e.call_log
            .as_ref()
            .unwrap()
            .iter()
            .filter(|(at, _)| *at == LIST_CONTAINS)
            .count(),
        4
    );
}

fn grass_blend_fixture(e: &mut Engine, count: u32) -> (u32, u32) {
    install_region_lists(e, 0);
    e.map(0x0101_2000, 0x1000);
    e.mem.set_u64(0x0101_2060, 0.0f64.to_bits());
    e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
    e.map(0x0101_7a40, WORD_SIZE * 2);
    e.mem.set_u64(0x0101_7a40, 100.0f64.to_bits());
    let this = dirty_region(e, RECORD_SIZE);
    region_list(e, this + WORD_SIZE, 0);
    e.mem.set_u32(this + LIST_VALUE, 0);
    let source = dirty_region(e, RECORD_SIZE);
    region_list(e, source + WORD_SIZE, count);
    if count > 1 {
        let item = e.mem.u32(source + WORD_SIZE);
        e.mem.set_u32(item + WORD_SIZE, 0);
    }
    (this, source)
}

#[test]
fn grass_blend_accepts_zero_and_nan_but_rejects_out_of_range_weights() {
    const WEIGHTS: &[u32] = &[
        0,
        0x8000_0000,
        0x3f00_0000,
        0x3f80_0000,
        0x3f80_0001,
        0x42c8_0000,
        0x42c8_0001,
        0xbf00_0000,
        0x7fc0_1234,
    ];
    Diff::new(entry!(
        0x004f_61d0,
        region::blend_grass_list(Ptr, f32, Ptr, f32)
    ))
    .record()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(WEIGHTS),
        Input::Of(WEIGHTS),
        Input::Of(&[0, 1, 3, 4]),
    ])
    .max_cases(WEIGHTS.len() * WEIGHTS.len() * 4)
    .setup(|e, case| {
        let (this, source) = grass_blend_fixture(e, case.word(2).min(3));
        vec![
            this,
            case.word(0),
            if case.word(2) == 4 { 0 } else { source },
            case.word(1),
        ]
    })
    .run()
    .assert_same();
    let mut e = Engine::new();
    let (this, source) = grass_blend_fixture(&mut e, 3);
    e.call_log = Some(Vec::new());
    region::blend_grass_list(&mut e, Ptr::new(this), 0.5, Ptr::new(source), 0.25);
    assert_eq!(
        e.call_log
            .as_ref()
            .unwrap()
            .iter()
            .filter(|(at, _)| *at == VIRTUAL_COPY)
            .count(),
        2
    );
    assert_eq!(e.mem.u32(this + LIST_VALUE), 2);
}

#[test]
fn point_copy_handles_existing_and_allocated_targets_and_allocation_failure() {
    Diff::new(entry!(0x004f_7130, region::copy_region_point(Ptr, Ptr) -> Ptr))
        .record()
        .control_words(&ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            install_record_resources(e, u32::from(case.word(0) == 2));
            install_x_setter(e);
            let source = dirty_point(e);
            e.mem.set_u32(source, 0xff80_0001);
            e.mem.set_f32(source + Y, -19.25);
            vec![source, if case.word(0) == 0 { dirty_point(e) } else { 0 }]
        })
        .expect_stops(|case| case.word(0) == 2)
        .run()
        .assert_same();
}

fn geometry_points(e: &mut Engine, seed: u32) -> (u32, u32) {
    e.map(0x0101_2054, WORD_SIZE);
    e.set_global(0x0101_2054, -1.0f32);
    let first = dirty_point(e);
    let second = dirty_point(e);
    let coords = match seed {
        0 => [1.234_567f32, -2.345_678, 7.654_321, 9.876_543],
        1 => [16_777_216.0, 1.000_000_1, 1.0, -7.000_001],
        2 => [-3.25, 5.5, 4.75, 5.5],
        _ => [f32::NAN, 1.0, -2.0, 3.0],
    };
    for (at, value) in [first, first + Y, second, second + Y]
        .into_iter()
        .zip(coords)
    {
        e.mem.set_f32(at, value);
    }
    (first, second)
}

#[test]
fn point_geometry_keeps_subtraction_order_and_thread_rounding() {
    let check = |diff: Diff, address: u32| {
        diff.record()
            .control_words(&ROUNDING_BY_THREAD)
            .allow_nan_payloads()
            .ignore_calls(&[0x00ec_6054])
            .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2])])
            .setup(move |e, case| {
                let seed = if address == 0x004f_71f0 && case.word(0) == 3 {
                    0
                } else {
                    case.word(0)
                };
                let (first, second) = geometry_points(e, seed);
                vec![
                    if address == 0x004f_72a0 && case.word(1) == 2 {
                        0
                    } else {
                        first
                    },
                    if case.word(1) == 1 { 0 } else { second },
                    1.123_456_7f32.to_bits(),
                ]
            })
    };
    Diff::new(entry!(0x004f_7230, region::point_distance_squared(Ptr, Ptr) -> f32))
        .with(|diff| check(diff, 0x004f_7230))
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_71f0, region::point_distance(Ptr, Ptr) -> f64))
        .with(|diff| check(diff, 0x004f_71f0))
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_72a0, region::line_x_at_y(Ptr, Ptr, f32) -> f32))
        .with(|diff| check(diff, 0x004f_72a0))
        .run()
        .assert_same();
}

#[test]
fn point_list_lifecycle_initializes_bounds_and_releases_optional_array() {
    let check = |diff: Diff| {
        diff.record()
            .control_words(&ROUNDING_BY_THREAD)
            .inputs(&[Input::Of(&[0, 1, 0x80])])
            .setup(move |e, case| {
                install_record_resources(e, 0);
                e.map(0x0101_6970, WORD_SIZE);
                e.set_global(0x0101_6970, f32::MAX);
                e.map(0x0101_5f5c, WORD_SIZE);
                e.set_global(0x0101_5f5c, -f32::MAX);
                e.register(0x004f_7dd0, |_, _| Ret::default());
                let this = dirty_region(e, 0x28);
                region_list(e, this, 0);
                let array = if case.word(0) == 0 { 0 } else { dirty_point(e) };
                e.mem.set_u32(this + MEMBER, array);
                vec![this, case.word(0)]
            })
    };
    Diff::new(entry!(0x004f_7680, region::construct_point_list(Ptr, u8) -> Ptr))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_7740, region::destruct_point_list(Ptr)))
        .with(check)
        .run()
        .assert_same();
}

fn region_cache(e: &mut Engine, count: u32) -> usize {
    e.map(
        REGION_PAIRS,
        REGION_PAIR_COUNT * REGION_PAIR_SIZE + WORD_SIZE,
    );
    e.set_global(OWNING_REGION_LISTS, count);
    let mut objects = 0;
    for index in 0..REGION_PAIR_COUNT * 2 {
        let object = if index % 3 == 1 {
            0
        } else {
            objects += 1;
            list_item(e, index, 0)
        };
        e.mem.set_u32(REGION_PAIRS + index * WORD_SIZE, object);
    }
    objects
}

fn region_lifecycle_fixture(e: &mut Engine, count: u32, owns: u32, cached: u32) -> Vec<u32> {
    install_region_lists(e, 0);
    e.mem.set_u32(TEST_VTABLE + MEMBER * 2, VIRTUAL_DELETE);
    region_cache(e, cached);
    let this = dirty_region(e, RECORD_SIZE);
    region_list(e, this + WORD_SIZE, count);
    e.mem.set_u8(this + LIST_OWNS, owns as u8);
    vec![this]
}

#[test]
fn region_list_lifecycle_discards_all_cache_pairs_only_at_ownership_boundaries() {
    let check = |diff: Diff, address: u32| {
        diff.record()
            .inputs(&[
                Input::Of(NODE_COUNTS),
                Input::Of(&[0, 1, 0x80]),
                Input::Of(&[0, 1, 2, u32::MAX]),
            ])
            .setup(move |e, case| {
                let mut args =
                    region_lifecycle_fixture(e, case.word(0), case.word(1), case.word(2));
                args.push(if address == 0x004f_6320 {
                    case.word(1)
                } else {
                    case.word(2)
                });
                args
            })
    };
    Diff::new(entry!(0x004f_6320, region::construct_region_list(Ptr, u8) -> Ptr))
        .with(|diff| check(diff, 0x004f_6320))
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_64b0, region::destruct_region_list(Ptr)))
        .with(|diff| check(diff, 0x004f_64b0))
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_6480, region::delete_region_list(Ptr, u32) -> Ptr))
        .with(|diff| check(diff, 0x004f_6480))
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_6640, region::clear_region_list(Ptr)))
        .with(|diff| check(diff, 0x004f_6640))
        .run()
        .assert_same();
    for function in [
        entry!(0x004f_6320, region::construct_region_list(Ptr, u8) -> Ptr),
        entry!(0x004f_64b0, region::destruct_region_list(Ptr)),
        entry!(0x004f_6480, region::delete_region_list(Ptr, u32) -> Ptr),
        entry!(0x004f_6640, region::clear_region_list(Ptr)),
    ] {
        for &count in NODE_COUNTS {
            let mut e = Engine::new();
            let mut args = region_lifecycle_fixture(&mut e, count, 1, 1);
            args.push(1);
            e.call_log = Some(Vec::new());
            function.1(&mut e, &args);
            let removed = e
                .call_log
                .as_ref()
                .unwrap()
                .iter()
                .filter(|(a, _)| *a == LIST_REMOVE_HEAD)
                .count();
            assert_eq!(
                removed,
                if function.0 == 0x004f_6320 {
                    0
                } else {
                    count as usize
                }
            );
            if function.0 == 0x004f_64b0 {
                for index in 0..REGION_PAIR_COUNT * 2 {
                    assert_eq!(e.mem.u32(REGION_PAIRS + index * WORD_SIZE), 0);
                }
            }
        }
    }
}

#[test]
fn region_find_skips_empty_nodes_and_add_refuses_only_null() {
    let check = |diff: Diff, address: u32| {
        diff.record()
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
            .setup(move |e, case| {
                install_region_lists(e, 0);
                let this = dirty_region(e, RECORD_SIZE);
                region_list(e, this + WORD_SIZE, 3);
                let first = e.mem.u32(this + WORD_SIZE);
                e.mem.set_u32(first + COPY_VALUE, 0x1234);
                let arg = if address == 0x004f_6600 {
                    match case.word(0) {
                        0 => 0,
                        1 => first,
                        _ => list_item(e, 9, 0),
                    }
                } else {
                    if case.word(0) == 2 {
                        e.mem.set_u32(this + WORD_SIZE, 0);
                    }
                    match case.word(0) {
                        0 => 0x1234,
                        1 => 0,
                        _ => 0x4321,
                    }
                };
                vec![
                    if case.word(0) == 4 && address == 0x004f_66c0 {
                        0
                    } else {
                        this
                    },
                    arg,
                ]
            })
    };
    Diff::new(entry!(0x004f_66c0, region::find_region(Ptr, u32) -> u32))
        .with(|diff| check(diff, 0x004f_66c0))
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_6600, region::add_region(Ptr, u32) -> bool))
        .with(|diff| check(diff, 0x004f_6600))
        .run()
        .assert_same();
}

#[test]
fn region_list_equality_checks_order_and_both_length_mismatches() {
    Diff::new(entry!(0x004f_6730, region::region_lists_match(Ptr, Ptr) -> bool))
        .record()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, case| {
            install_region_lists(e, 0);
            let mine = dirty_region(e, RECORD_SIZE);
            let theirs = dirty_region(e, RECORD_SIZE);
            region_list(e, mine + WORD_SIZE, 3);
            e.mem.set_u32(theirs + WORD_SIZE, 0);
            e.mem.set_u32(theirs + MEMBER, 0);
            let mut node = mine + WORD_SIZE;
            let mut items = Vec::new();
            while node != 0 {
                items.push(e.mem.u32(node));
                node = e.mem.u32(node + WORD_SIZE);
            }
            for &item in items.iter().rev() {
                insert_list_item(e, theirs + WORD_SIZE, item);
            }
            match case.word(0) {
                1 => e.mem.set_u32(theirs + WORD_SIZE, 0),
                2 => e.mem.set_u32(theirs + MEMBER, 0),
                3 => e.mem.set_u32(mine + MEMBER, 0),
                6 => {
                    e.mem.set_u32(mine + WORD_SIZE, 0);
                    e.mem.set_u32(mine + MEMBER, 0);
                    e.mem.set_u32(theirs + WORD_SIZE, 0);
                    e.mem.set_u32(theirs + MEMBER, 0);
                }
                _ => (),
            }
            vec![
                if case.word(0) == 4 { 0 } else { mine },
                if case.word(0) == 5 { 0 } else { theirs },
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn grass_search_checks_form_and_optional_parent_and_stops_at_empty_items() {
    Diff::new(entry!(0x004f_5f80, region::find_grass(Ptr, u32, i32) -> u32))
        .record()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, case| {
            install_region_lists(e, 0);
            let this = dirty_region(e, RECORD_SIZE);
            region_list(e, this + WORD_SIZE, 3);
            let mut node = this + WORD_SIZE;
            let mut index = 0;
            while node != 0 {
                let item = e.mem.u32(node);
                let form = list_item(e, 0, 0x1234 + index);
                let parent = list_item(e, 0, 0x5678 + index);
                e.mem.set_u32(item + WORD_SIZE, form);
                e.mem
                    .set_u32(item + MEMBER, if case.word(0) == 3 { 0 } else { parent });
                node = e.mem.u32(node + WORD_SIZE);
                index += 1;
            }
            if case.word(0) == 4 {
                e.mem.set_u32(this + WORD_SIZE, 0);
            }
            vec![
                if case.word(0) == 5 { 0 } else { this },
                if case.word(0) == 6 { 0x9999 } else { 0x1236 },
                match case.word(0) {
                    1 => 0,
                    2 | 3 => u32::MAX,
                    _ => 0x567a,
                },
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn grass_list_copy_respects_ownership_null_copies_and_allocation_failure() {
    Diff::new(entry!(0x004f_6060, region::copy_grass_list(Ptr, Ptr) -> Ptr))
        .record()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, case| {
            let mode = case.word(0);
            install_region_lists(e, u32::from(mode == 7));
            let source = dirty_region(e, RECORD_SIZE);
            region_list(
                e,
                source + WORD_SIZE,
                if mode == 6 || mode == 7 { 0 } else { 3 },
            );
            e.mem.set_u8(source + LIST_OWNS, u8::from(mode == 3));
            let target = dirty_region(e, RECORD_SIZE);
            region_list(e, target + WORD_SIZE, 0);
            e.mem.set_u8(target + LIST_OWNS, u8::from(mode != 0));
            if mode == 2 {
                let item = e.mem.u32(source + WORD_SIZE);
                insert_list_item(e, target + WORD_SIZE, e.mem.u32(item + COPY_VALUE));
            }
            if mode == 4 {
                let item = e.mem.u32(source + WORD_SIZE);
                e.mem.set_u32(item + COPY_VALUE, 0);
            }
            vec![
                if mode == 5 { 0 } else { source },
                if mode == 3 || mode == 7 { 0 } else { target },
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn region_ignored_byte_preserves_all_bits_and_form_cast_runs_real_rtti() {
    Diff::new(entry!(0x004f_6de0, region::data_ignored(Ptr) -> u8))
        .record()
        .inputs(&[Input::Of(&[0, 1, 0x80, 0xff])])
        .setup(|e, case| {
            let this = dirty_region(e, RECORD_SIZE);
            e.mem.set_u8(this + DATA_IGNORE, case.word(0) as u8);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_6f70, region::grass_has_list_form(Ptr) -> bool))
        .record()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let this = dirty_region(e, RECORD_SIZE);
            let object = dirty_region(e, RECORD_SIZE);
            let vtable = e.mem.alloc(WORD_SIZE * 2) + WORD_SIZE;
            let records = e.mem.alloc(0x100);
            rtti_records::Rtti::name_types(e, &[CAST_FORM, CAST_LIST_FORM]);
            let finds = if case.word(0) == 2 {
                vec![(CAST_LIST_FORM, 0)]
            } else {
                Vec::new()
            };
            let locator = rtti_records::Rtti::new(e, records, 0x100).class(e, &finds, &[CAST_FORM]);
            rtti_records::Rtti::give(e, vtable, locator);
            e.mem.set_u32(object, vtable);
            e.mem
                .set_u32(this + WORD_SIZE, if case.word(0) == 0 { 0 } else { object });
            vec![this]
        })
        .run()
        .assert_same();
}

fn install_save_buffer(e: &mut Engine, capacity: u32, swaps: bool) {
    e.map(BIG_ENDIAN, SAVE_BUFFER_SIZE + WORD_SIZE - BIG_ENDIAN);
    e.mem.set_u8(BIG_ENDIAN, u8::from(swaps));
    let buffer = dirty_region(e, capacity);
    e.mem.set_u32(SAVE_BUFFER, buffer);
    e.mem.set_u32(SAVE_BUFFER_SIZE, 0);
    e.register_double(MANAGER_REALLOC, move |_, a| {
        assert!(a[2] <= capacity);
        a[1].into_ret()
    });
}

#[test]
fn region_savers_keep_header_bytes_swap_order_and_optional_map_name() {
    let check = |diff: Diff, address: u32| {
        diff.record()
            .ignore_calls(&[MEMORY_MANAGER, SAVE_SWAPS, SWAP_CHUNK_HEADER, 0x0040_1080])
            .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2, 3])])
            .setup(move |e, case| {
                install_region_lists(e, 0);
                let this = list_item(e, 0x1234_5678, 0);
                e.mem.set_u8(this + DATA_OVERRIDE, 0x81);
                e.mem.set_u8(this + DATA_PRIORITY, 73);
                e.register(HEADER_PRIORITY, |e, a| {
                    e.mem.u8(a[0] + DATA_PRIORITY).into_ret()
                });
                install_save_buffer(e, 0x100, case.word(1) & 1 != 0);
                e.register(SWAP_WORD, |e, a| {
                    e.mem.set_u32(a[0], e.mem.u32(a[0]).swap_bytes());
                    Ret::default()
                });
                e.register(STRING_LENGTH, |e, a| e.mem.u16(a[0] + WORD_SIZE).into_ret());
                let name = dirty_region(e, STRING_SIZE);
                e.mem.write(name, b"Arid\0");
                e.mem.set_u32(this + MEMBER, name);
                e.mem.set_u16(
                    this + MEMBER + WORD_SIZE,
                    if case.word(0) == 0 { 0 } else { 4 },
                );
                for address in [SAVE_TEXTURE, SAVE_WEATHER] {
                    e.register(address, |_, _| Ret::default());
                }
                if address == 0x004f_20b0 {
                    region_list(e, this + MEMBER, case.word(1));
                } else if address == 0x004f_17c0 {
                    let list = dirty_region(e, RECORD_SIZE);
                    region_list(e, list + WORD_SIZE, case.word(1));
                    e.mem.set_u32(list + LIST_VALUE, case.word(1));
                    e.mem.set_u32(this + MEMBER, list);
                    let mut node = list + WORD_SIZE;
                    let mut index = 0;
                    while node != 0 && e.mem.u32(node) != 0 {
                        let item = e.mem.u32(node);
                        let form = dirty_region(e, RECORD_SIZE);
                        let parent = dirty_region(e, RECORD_SIZE);
                        e.mem.set_u32(form + COPY_VALUE, 0x0100_1234 + index);
                        e.mem.set_u32(parent + COPY_VALUE, 0x0200_abcd + index);
                        e.mem.set_u32(item + WORD_SIZE, form);
                        e.mem
                            .set_u32(item + MEMBER, if index == 1 { 0 } else { parent });
                        node = e.mem.u32(node + WORD_SIZE);
                        index += 1;
                    }
                    let mut slots = [0; 11];
                    slots[1] = OBJECT_GETTER;
                    slots[3] = PARENT_GETTER;
                    slots[4] = TYPE_FN;
                    slots[10] = ROOT_FN;
                    e.put_vtable(TEST_VTABLE, &slots);
                    e.register(ROOT_FN, |e, a| e.mem.u32(a[0] + MEMBER).into_ret());
                    e.register(0x0046_2230, |e, a| {
                        for offset in [0, WORD_SIZE] {
                            e.mem
                                .set_u32(a[0] + offset, e.mem.u32(a[0] + offset).swap_bytes());
                        }
                        Ret::default()
                    });
                }
                vec![this]
            })
    };
    Diff::new(entry!(0x004f_14c0, region::save_data(Ptr)))
        .with(|diff| check(diff, 0x004f_14c0))
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_29f0, region::save_landscape_data(Ptr)))
        .with(|diff| check(diff, 0x004f_29f0))
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_3e40, region::save_map_data(Ptr)))
        .with(|diff| check(diff, 0x004f_3e40))
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_51c0, region::save_weather_data(Ptr)))
        .with(|diff| check(diff, 0x004f_51c0))
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_17c0, region::save_grass_data(Ptr)))
        .with(|diff| check(diff, 0x004f_17c0))
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_20b0, region::save_imposter_data(Ptr)))
        .with(|diff| check(diff, 0x004f_20b0))
        .run()
        .assert_same();
}

#[test]
fn landscape_accessors_cover_missing_empty_equal_and_different_names() {
    let check = |diff: Diff| {
        diff.record()
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(|e, case| {
                install_record_resources(e, 0);
                e.register(TEXTURE_HAS_NAME, |e, a| e.mem.u32(a[0]).into_ret());
                let this = record_source(e);
                let texture = e.mem.u32(this + MEMBER);
                let name = dirty_region(e, STRING_SIZE);
                e.mem.set_u32(
                    name,
                    if case.word(0) == 2 {
                        0x1234_5678
                    } else {
                        0x8765_4321
                    },
                );
                if case.word(0) == 0 {
                    e.mem.set_u32(this + MEMBER, 0);
                }
                if case.word(0) == 1 {
                    e.mem.set_u32(texture, 0);
                }
                vec![this, name]
            })
    };
    Diff::new(entry!(0x004f_2a70, region::get_canopy_texture(Ptr, Ptr) -> u32))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_2ab0, region::set_canopy_texture(Ptr, Ptr) -> bool))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_2eb0, region::validate_landscape_data(Ptr) -> bool))
        .with(check)
        .run()
        .assert_same();
}

#[test]
fn map_and_landscape_loaders_keep_their_different_unknown_chunk_results() {
    let check = |diff: Diff| {
        diff.record()
            .inputs(&[Input::Of(&[0, ICON, MAP_CHUNK]), Input::Of(&[0, 1, 13])])
            .setup(|e, case| {
                install_record_resources(e, 0);
                e.register(GET_CHUNK, |e, a| e.mem.u32(a[0]).into_ret());
                e.register(CHUNK_SIZE, |e, a| e.mem.u32(a[0] + WORD_SIZE).into_ret());
                e.register(READ_CHUNK, |e, a| {
                    assert_eq!(a[2], 0);
                    let size = e.mem.u32(a[0] + WORD_SIZE);
                    for index in 0..size {
                        e.mem.set_u8(a[1] + index, 0x41 + index as u8);
                    }
                    Ret::default()
                });
                e.register(LOAD_TEXTURE, |e, a| {
                    e.mem.set_u32(a[0], e.mem.u32(a[1]));
                    Ret::default()
                });
                let this = record_source(e);
                let file = dirty_region(e, RECORD_SIZE);
                e.mem.set_u32(file, case.word(0));
                e.mem.set_u32(file + WORD_SIZE, case.word(1));
                vec![
                    this,
                    if case.word(0) == 0 && case.word(1) == 0 {
                        0
                    } else {
                        file
                    },
                ]
            })
    };
    Diff::new(entry!(0x004f_2a20, region::load_landscape_data(Ptr, Ptr) -> bool))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_3e90, region::load_map_data(Ptr, Ptr) -> bool))
        .with(check)
        .run()
        .assert_same();
}

#[test]
fn texture_revision_prefs_and_clamp_keep_wrap_and_word_truncation() {
    Diff::new(entry!(0x004f_31b0, region::bump_pixel_revision(Ptr)))
        .record()
        .inputs(&[Input::Of(&[0, 23, u32::MAX])])
        .setup(|e, case| {
            let this = dirty_region(e, PIXEL_REVISION + WORD_SIZE);
            e.mem.set_u32(this + PIXEL_REVISION, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
    let check = |diff: Diff| {
        diff.record()
            .inputs(&[Input::Of(&[0, 1, 3, 4, 0x1234_ffff])])
            .setup(|e, case| vec![dirty_region(e, RECORD_SIZE), case.word(0)])
    };
    Diff::new(entry!(0x004f_31d0, region::construct_format_prefs(Ptr) -> Ptr))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_32b0, region::set_clamp_mode(Ptr, u32)))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_3200, region::set_base_clamp_mode(Ptr, u32)))
        .record()
        .family(&engine_typed::process::PROCESS)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 3, 0x1234_ffff])])
        .expect_stops(|case| case.word(0) == 2)
        .setup(|e, case| {
            install_record_resources(e, if case.word(0) == 2 { 1 } else { 0 });
            e.register(CONSTRUCT_TEXTURE_MAP, |e, a| {
                e.mem.set_u32(a[0], 0x9632_1478);
                a[0].into_ret()
            });
            let this = dirty_region(e, TEXTURE_MAPS + RECORD_SIZE);
            let base = dirty_region(e, WORD_SIZE);
            let map = dirty_region(e, RECORD_SIZE);
            e.mem.set_u32(this + TEXTURE_MAPS + WORD_SIZE, base);
            e.mem.set_u16(this + TEXTURE_MAPS + 0xa, 1);
            e.mem
                .set_u16(this + TEXTURE_MAPS + 0xc, u16::from(case.word(0) == 0));
            e.mem.set_u32(base, if case.word(0) == 0 { map } else { 0 });
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

fn install_sound_records(e: &mut Engine, fail_on: u32, kind: u32) {
    install_region_lists(e, fail_on);
    e.map(FORM_MAP, WORD_SIZE);
    let mut slots = [0; 12];
    slots[4] = TYPE_FN;
    slots[5] = VIRTUAL_COPY;
    slots[7] = BLEND_FN;
    slots[10] = VIRTUAL_NAME;
    e.put_vtable(TEST_VTABLE, &slots);
    e.put_vtable(SOUND_VTABLE, &slots);
    e.register_double(TYPE_FN, move |_, _| kind.into_ret());
    e.put_vtable(FORM_MAP_VTABLE, &[0, MAP_HASH_FN, MAP_EQUAL_FN]);
    e.register(MAP_HASH_FN, |_, _| 0u32.into_ret());
    e.register(MAP_EQUAL_FN, |_, a| (a[1] == a[2]).into_ret());
    let map = e.mem.alloc(RECORD_SIZE);
    let table = e.mem.alloc(WORD_SIZE);
    let node = e.mem.alloc(RECORD_SIZE);
    e.mem.set_u32(map, FORM_MAP_VTABLE);
    e.mem.set_u32(map + WORD_SIZE, 1);
    e.mem.set_u32(map + MEMBER, table);
    e.mem.set_u32(table, node);
    e.mem.set_u32(node, 0);
    e.mem.set_u32(node + WORD_SIZE, 0x45aa_1234);
    e.mem.set_u32(node + MEMBER, 0x1234_abcd);
    e.set_global(FORM_MAP, map);
    e.register(BLEND_FN, |e, a| {
        assert_eq!(a[2], 2);
        e.mem.set_u32(a[0] + MEMBER, a[1]);
        Ret::default()
    });
}

#[test]
fn sound_fields_keep_music_null_equality_and_incidental_ids() {
    let check = |diff: Diff| {
        diff.record()
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(|e, case| {
                install_sound_records(e, 0, 7);
                let this = dirty_region(e, RECORD_SIZE);
                let media = dirty_region(e, RECORD_SIZE);
                e.mem.set_u32(media + COPY_VALUE, 0x1234_9876);
                e.mem
                    .set_u32(this + MEMBER, if case.word(0) == 0 { 0 } else { media });
                e.mem
                    .set_u32(this + SOUND_MEDIA, 0x45aa_1234 * case.word(0));
                vec![
                    this,
                    match case.word(0) {
                        0 => 0,
                        1 => media,
                        _ => media + WORD_SIZE,
                    },
                ]
            })
    };
    Diff::new(entry!(0x004f_4330, region::get_incidental_media(Ptr) -> Ptr))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_4350, region::set_incidental_media(Ptr, Ptr)))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_4c40, region::set_music_type(Ptr, Ptr) -> bool))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_4f70, region::validate_sound_data(Ptr) -> bool))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_4830, region::construct_sound(Ptr) -> Ptr))
        .record()
        .setup(|e, _| vec![dirty_region(e, RECORD_SIZE)])
        .run()
        .assert_same();
}

#[test]
fn sound_cleanup_removes_all_owned_sounds_before_member_destruction() {
    let check = |diff: Diff| {
        diff.record()
            .inputs(&[Input::Of(NODE_COUNTS), Input::Of(FLAGS), Input::Of(&[0, 1])])
            .setup(|e, case| {
                install_sound_records(e, 0, 7);
                let this = dirty_region(e, RECORD_SIZE);
                region_list(e, this + SOUND_HEAD, case.word(0));
                if case.word(2) == 1 {
                    e.mem.set_u32(this + SOUND_HEAD, 0);
                }
                linked_nodes(e, this + SOUND_BATTLE, case.word(0));
                vec![this, case.word(1)]
            })
    };
    Diff::new(entry!(0x004f_4390, region::delete_sound_data(Ptr, u32) -> Ptr))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_4520, region::destruct_sound_data(Ptr)))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_4bd0, region::clear_sounds(Ptr)))
        .with(check)
        .run()
        .assert_same();
}

#[test]
fn sound_copies_preserve_dirty_music_when_source_music_is_null() {
    let check = |diff: Diff, address: u32| {
        diff.record()
            .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1]), Input::Of(&[0, 1])])
            .setup(move |e, case| {
                install_sound_records(e, case.word(0), 7);
                let source = record_source(e);
                e.mem.set_u32(
                    source + MEMBER,
                    if case.word(1) == 0 { 0 } else { 0x1234_abcd },
                );
                e.mem.set_u32(source + SOUND_MEDIA, 0x8765_4321);
                let this = if case.word(2) == 0 {
                    dirty_region(e, RECORD_SIZE)
                } else {
                    source
                };
                if address == 0x004f_4c70 {
                    vec![source]
                } else {
                    vec![this, source]
                }
            })
    };
    Diff::new(entry!(0x004f_4480, region::copy_construct_sound_data(Ptr, Ptr) -> Ptr))
        .with(|diff| check(diff, 0x004f_4480))
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_4c70, region::copy_sound_data(Ptr) -> Ptr))
        .with(|diff| check(diff, 0x004f_4c70))
        .run()
        .assert_same();
}

fn imposter_copy_fixture(
    e: &mut Engine,
    function: u32,
    count: u32,
    kind: u32,
    fail: u32,
) -> Vec<u32> {
    install_sound_records(e, fail, kind);
    let source = record_source(e);
    region_list(e, source + MEMBER, count);
    let this = dirty_region(e, RECORD_SIZE);
    if function == 0x004f_23d0 {
        vec![source]
    } else {
        vec![this, source]
    }
}

#[test]
fn imposter_copies_reach_empty_and_multinode_lists_and_wrong_types() {
    let check = |diff: Diff, address: u32| {
        diff.record()
            .inputs(&[
                Input::Of(NODE_COUNTS),
                Input::Of(&[7, 8]),
                Input::Of(&[0, 1]),
            ])
            .setup(move |e, case| {
                imposter_copy_fixture(e, address, case.word(0), case.word(1), case.word(2))
            })
    };
    Diff::new(entry!(0x004f_1f70, region::copy_construct_imposter_data(Ptr, Ptr) -> Ptr))
        .with(|diff| check(diff, 0x004f_1f70))
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_23d0, region::copy_imposter_data(Ptr) -> Ptr))
        .with(|diff| check(diff, 0x004f_23d0))
        .run()
        .assert_same();
    for function in [
        entry!(0x004f_1f70, region::copy_construct_imposter_data(Ptr, Ptr) -> Ptr),
        entry!(0x004f_23d0, region::copy_imposter_data(Ptr) -> Ptr),
    ] {
        for &count in NODE_COUNTS {
            let mut e = Engine::new();
            let a = imposter_copy_fixture(&mut e, function.0, count, 8, 0);
            e.call_log = Some(Vec::new());
            function.1(&mut e, &a);
            let copies = e
                .call_log
                .as_ref()
                .unwrap()
                .iter()
                .filter(|(a, _)| *a == GRASS_LIST_ADD)
                .count();
            assert_eq!(copies, count.max(1) as usize);
        }
    }
}

#[test]
fn weather_copy_blend_and_imposter_blend_keep_virtual_calls() {
    Diff::new(entry!(0x004f_52e0, region::blend_weather_copy(Ptr, Ptr) -> Ptr))
        .record()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            install_sound_records(e, 0, 3);
            let this = record_source(e);
            let copy = record_source(e);
            e.mem.set_u32(this + COPY_VALUE, copy);
            vec![this, if case.word(0) == 0 { 0 } else { this }]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004f_2450,
        region::blend_imposter_data(Ptr, Ptr, u32)
    ))
    .record()
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        install_sound_records(e, 0, 8);
        let this = record_source(e);
        vec![this, if case.word(0) == 0 { 0 } else { this }, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x004f_5570, region::validate_weather_data(Ptr) -> u32))
        .record()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let this = dirty_region(e, RECORD_SIZE);
            e.mem.set_u32(this + MEMBER, case.word(0) & 1);
            e.mem.set_u32(this + MEMBER + WORD_SIZE, case.word(0) & 2);
            vec![this]
        })
        .run()
        .assert_same();
}

fn insert_list_item(e: &mut Engine, head: u32, item: u32) {
    if e.mem.u32(head) != 0 || e.mem.u32(head + WORD_SIZE) != 0 {
        let node = e.mem.alloc(NODE_SIZE);
        e.mem.set_u32(node, e.mem.u32(head));
        e.mem.set_u32(node + WORD_SIZE, e.mem.u32(head + WORD_SIZE));
        e.mem.set_u32(head + WORD_SIZE, node);
    }
    e.mem.set_u32(head, item);
}

fn install_region_lists(e: &mut Engine, fail_on: u32) {
    install_record_resources(e, fail_on);
    e.register(DATA_LIST_ADD, |e, a| {
        let item = e.mem.u32(a[1]);
        if item != 0 {
            if e.mem.u32(a[0]) == 0 {
                e.mem.set_u32(a[0], item);
            } else {
                insert_list_item(e, a[0], item);
            }
        }
        Ret::default()
    });
    e.register(GRASS_LIST_ADD, |e, a| {
        let item = e.mem.u32(a[1]);
        if item != 0 {
            let mut node = a[0];
            while e.mem.u32(node + WORD_SIZE) != 0 {
                node = e.mem.u32(node + WORD_SIZE);
            }
            if e.mem.u32(node) != 0 {
                let tail = e.mem.alloc(NODE_SIZE);
                e.mem.set_u32(node + WORD_SIZE, tail);
                node = tail;
            }
            e.mem.set_u32(node, item);
        }
        Ret::default()
    });
    e.register(LIST_COUNT, |e, a| {
        let mut node = a[0];
        let mut count = 0u32;
        while node != 0 {
            if e.mem.u32(node) != 0 {
                count += 1;
            }
            node = e.mem.u32(node + WORD_SIZE);
        }
        count.into_ret()
    });
    e.register(LIST_REMOVE_HEAD, |e, a| {
        let next = e.mem.u32(a[0] + WORD_SIZE);
        let (item, tail) = if next == 0 {
            (0, 0)
        } else {
            (e.mem.u32(next), e.mem.u32(next + WORD_SIZE))
        };
        e.mem.set_u32(a[0], item);
        e.mem.set_u32(a[0] + WORD_SIZE, tail);
        Ret::default()
    });
    e.register(LIST_CONTAINS, |e, a| {
        let wanted = e.mem.u32(a[1]);
        let mut node = a[0];
        while node != 0 {
            if e.mem.u32(node) == wanted {
                return true.into_ret();
            }
            node = e.mem.u32(node + WORD_SIZE);
        }
        false.into_ret()
    });
    e.put_vtable(
        TEST_VTABLE,
        &[
            VIRTUAL_DELETE,
            OBJECT_GETTER,
            VIRTUAL_DELETE,
            PARENT_GETTER,
            TYPE_FN,
            VIRTUAL_COPY,
        ],
    );
    e.register(TYPE_FN, |e, a| e.mem.u32(a[0] + WORD_SIZE).into_ret());
    e.register(OBJECT_GETTER, |e, a| e.mem.u32(a[0] + WORD_SIZE).into_ret());
    e.register(PARENT_GETTER, |e, a| e.mem.u32(a[0] + MEMBER).into_ret());
    e.register(VIRTUAL_COPY, |e, a| e.mem.u32(a[0] + COPY_VALUE).into_ret());
}

fn list_item(e: &mut Engine, kind: u32, copy: u32) -> u32 {
    let item = dirty_region(e, RECORD_SIZE);
    e.mem.set_u32(item, TEST_VTABLE);
    e.mem.set_u32(item + WORD_SIZE, kind);
    e.mem.set_u32(item + MEMBER, 0x9876_5432);
    e.mem.set_u32(item + COPY_VALUE, copy);
    item
}

fn region_list(e: &mut Engine, head: u32, count: u32) {
    e.mem.set_u32(head, 0);
    e.mem.set_u32(head + WORD_SIZE, 0);
    for index in 0..count {
        let copy = list_item(e, 7 + index % 2, 0);
        let item = list_item(e, 7 + index % 2, copy);
        insert_list_item(e, head, item);
    }
}

#[test]
fn data_list_find_and_add_reach_null_missing_and_duplicate_types() {
    let check = |diff: Diff, address: u32| {
        diff.record()
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
            .setup(move |e, case| {
                install_region_lists(e, 0);
                let this = dirty_region(e, RECORD_SIZE);
                region_list(e, this, 3);
                let kind = if case.word(0) == 2 { 9 } else { 7 };
                let item = list_item(e, kind, 0);
                let is_find = address == 0x004f_35b0;
                if case.word(0) == 3 {
                    e.mem.set_u32(this, 0);
                }
                vec![
                    if is_find && case.word(0) == 4 {
                        0
                    } else {
                        this
                    },
                    if is_find {
                        kind
                    } else if case.word(0) == 0 {
                        0
                    } else {
                        item
                    },
                ]
            })
    };
    Diff::new(entry!(0x004f_35b0, region::find_data(Ptr, u32) -> u32))
        .with(|diff| check(diff, 0x004f_35b0))
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_33c0, region::add_data(Ptr, u32) -> bool))
        .with(|diff| check(diff, 0x004f_33c0))
        .run()
        .assert_same();
}

fn clearing_list_fixture(
    e: &mut Engine,
    address: u32,
    count: u32,
    owns: u32,
    null_head: bool,
) -> Vec<u32> {
    install_region_lists(e, 0);
    let this = dirty_region(e, RECORD_SIZE);
    let data_list = matches!(address, 0x004f_3400 | 0x004f_3360);
    let head = if data_list { this } else { this + WORD_SIZE };
    region_list(e, head, count);
    if null_head {
        e.mem.set_u32(head, 0);
    }
    e.mem.set_u8(
        this + if data_list { MEMBER } else { LIST_OWNS },
        owns as u8,
    );
    e.mem.set_u32(this + LIST_VALUE, 0x1234_5678);
    vec![this]
}

#[test]
fn owning_list_cleanup_removes_every_node_and_preserves_non_owned_items() {
    let check = |diff: Diff, address: u32| {
        diff.record()
            .inputs(&[
                Input::Of(NODE_COUNTS),
                Input::Of(&[0, 1, 0x80]),
                Input::Of(&[0, 1]),
            ])
            .setup(move |e, case| {
                clearing_list_fixture(e, address, case.word(0), case.word(1), case.word(2) != 0)
            })
    };
    Diff::new(entry!(0x004f_3400, region::clear_data_list(Ptr)))
        .with(|diff| check(diff, 0x004f_3400))
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_3360, region::destruct_data_list(Ptr)))
        .with(|diff| check(diff, 0x004f_3360))
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_5ef0, region::clear_grass_list(Ptr)))
        .with(|diff| check(diff, 0x004f_5ef0))
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_5e20, region::destruct_grass_list(Ptr)))
        .with(|diff| check(diff, 0x004f_5e20))
        .run()
        .assert_same();
    for function in [
        entry!(0x004f_3400, region::clear_data_list(Ptr)),
        entry!(0x004f_3360, region::destruct_data_list(Ptr)),
        entry!(0x004f_5ef0, region::clear_grass_list(Ptr)),
        entry!(0x004f_5e20, region::destruct_grass_list(Ptr)),
    ] {
        for &count in NODE_COUNTS {
            let mut e = Engine::new();
            let args = clearing_list_fixture(&mut e, function.0, count, 1, false);
            e.call_log = Some(Vec::new());
            function.1(&mut e, &args);
            let log = e.call_log.as_ref().unwrap();
            assert_eq!(
                log.iter().filter(|(a, _)| *a == LIST_REMOVE_HEAD).count(),
                count as usize
            );
            assert_eq!(
                log.iter().filter(|(a, _)| *a == VIRTUAL_DELETE).count(),
                count as usize
            );
        }
    }
}

#[test]
fn data_list_copy_keeps_target_ownership_and_deletes_refused_duplicates() {
    Diff::new(entry!(0x004f_3470, region::copy_data_list(Ptr, u32) -> u32))
        .record()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, case| {
            let mode = case.word(0);
            install_region_lists(e, u32::from(mode == 6));
            let source = dirty_region(e, RECORD_SIZE);
            region_list(e, source, 3);
            e.mem.set_u8(source + MEMBER, u8::from(mode == 3));
            let target = dirty_region(e, RECORD_SIZE);
            region_list(e, target, u32::from(mode == 2));
            e.mem.set_u8(target + MEMBER, u8::from(mode != 0));
            if mode == 4 {
                let first = e.mem.u32(source);
                e.mem.set_u32(first + COPY_VALUE, 0);
            }
            vec![
                if mode >= 5 { 0 } else { source },
                if matches!(mode, 3 | 6) { 0 } else { target },
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn grass_add_rejects_null_and_held_items_and_wraps_count() {
    let check = |diff: Diff| {
        diff.record()
            .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[13, u32::MAX])])
            .setup(|e, case| {
                install_region_lists(e, 0);
                let this = dirty_region(e, RECORD_SIZE);
                region_list(e, this + WORD_SIZE, 1);
                e.mem.set_u32(this + LIST_VALUE, case.word(1));
                let item = match case.word(0) {
                    0 => 0,
                    1 => e.mem.u32(this + WORD_SIZE),
                    _ => list_item(e, 11, 0),
                };
                vec![this, item]
            })
    };
    Diff::new(entry!(0x004f_5e80, region::add_grass(Ptr, u32) -> bool))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_5ec0, region::append_grass(Ptr, u32)))
        .with(check)
        .run()
        .assert_same();
}

#[test]
fn region_object_and_list_lifecycle_keep_padding_and_allocation_failure() {
    let check = |diff: Diff, address: u32| {
        diff.record()
            .inputs(&[Input::Of(FLAGS), Input::Of(NODE_COUNTS)])
            .setup(move |e, case| {
                let args = clearing_list_fixture(e, address, case.word(1), 1, false);
                vec![args[0], case.word(0)]
            })
    };
    Diff::new(entry!(0x004f_3330, region::construct_data_list(Ptr, u32) -> Ptr))
        .with(|diff| check(diff, 0x004f_3330))
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_55d0, region::delete_grass_object(Ptr, u32) -> Ptr))
        .with(|diff| check(diff, 0x004f_55d0))
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_5df0, region::delete_grass_list(Ptr, u32) -> Ptr))
        .with(|diff| check(diff, 0x004f_5df0))
        .run()
        .assert_same();
    let check = |diff: Diff| {
        diff.record()
            .setup(|e, _| vec![dirty_region(e, RECORD_SIZE)])
    };
    Diff::new(entry!(0x004f_5600, region::construct_object_base(Ptr) -> Ptr))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_5920, region::destruct_grass_object(Ptr)))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_5590, region::construct_grass_object(Ptr, u32, u32) -> Ptr))
        .record()
        .inputs(&[Input::Of(&[0, 0x1234]), Input::Of(&[0, 0xabcd])])
        .setup(|e, case| vec![dirty_region(e, RECORD_SIZE), case.word(0), case.word(1)])
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_5940, region::copy_grass_object(Ptr, Ptr) -> Ptr))
        .record()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            install_region_lists(e, u32::from(case.word(0) == 2));
            let source = list_item(e, 0x1234, 0);
            let target = if case.word(0) == 1 {
                dirty_region(e, RECORD_SIZE)
            } else {
                0
            };
            vec![source, target]
        })
        .run()
        .assert_same();
}

#[test]
fn region_word_field_masks_words_and_x86_shift_counts() {
    Diff::new(entry!(
        0x004f_32e0,
        region::set_word_field(Ptr, u32, u32, u32)
    ))
    .record()
    .inputs(&[
        Input::Of(&[0, 0x1234_ffff, 0x10001]),
        Input::Of(&[0, 0xf0, u32::MAX]),
        Input::Of(&[0, 4, 31, 32, 0x10004]),
    ])
    .setup(|e, case| {
        vec![
            dirty_region(e, RECORD_SIZE),
            case.word(0),
            case.word(1),
            case.word(2),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn region_mask_cleanup_releases_both_distinct_pointers() {
    Diff::new(entry!(0x004f_3310, region::clear_masks()))
        .record()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.register(engine_core::sync_direct::INTERLOCKED_DECREMENT, |e, a| {
                let count = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], count);
                count.into_ret()
            });
            e.map(FULL_MASK & !0xfff, 0x1000);
            for (index, address) in [FULL_MASK, OTHER_MASK].into_iter().enumerate() {
                let object = dirty_region(e, RECORD_SIZE);
                e.mem.set_u32(object + WORD_SIZE, 7 + index as u32);
                e.set_global::<u32>(
                    address,
                    if case.word(0) > index as u32 {
                        object
                    } else {
                        0
                    },
                );
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn region_sound_construction_and_string_size_keep_member_offsets_and_overflow() {
    Diff::new(entry!(0x004f_42a0, region::construct_sound_data(Ptr) -> Ptr))
        .record()
        .setup(|e, _| {
            install_region_lists(e, 0);
            vec![dirty_region(e, RECORD_SIZE)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_4280, region::string_size_with_nul(Ptr) -> u32))
        .record()
        .inputs(&[Input::Of(&[0, 7, u32::MAX])])
        .setup(|e, case| {
            e.register(STRING_LENGTH, |e, a| e.mem.u32(a[0]).into_ret());
            let this = dirty_region(e, RECORD_SIZE);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

trait RegionDiff {
    fn record(self) -> Diff;
    fn with(self, configure: impl FnOnce(Diff) -> Diff) -> Diff;
}

impl RegionDiff for Diff {
    fn record(self) -> Diff {
        self.family(&FORMS)
            .family(&engine_typed::facegen::FACEGEN)
            .family(&dispatch::DISPATCH)
            .family(&pathing::PATHING)
            .family(&leaf::LEAVES)
            .family(&crt::CRT)
            .family(&draw_f::DRAW_F)
            .family(&scene::SCENE)
            .family(&extra_data::EXTRA_DATA)
            .family(&magic::MAGIC)
            .family(&ai::AI)
            .family(&engine_typed::interface::INTERFACE)
    }

    fn with(self, configure: impl FnOnce(Diff) -> Diff) -> Diff {
        configure(self)
    }
}

fn install_record_resources(e: &mut Engine, fail_on: u32) {
    install_lists(e);
    let mut allocations = 0;
    e.register_double(ALLOCATE, move |e, a| {
        allocations += 1;
        if allocations == fail_on {
            0u32.into_ret()
        } else {
            dirty_region(e, a[1]).into_ret()
        }
    });
    e.register(DEALLOCATE, |e, a| {
        if a[1] != 0 {
            e.mem.set_u32(a[1], RELEASED);
        }
        Ret::default()
    });
    for address in [STRING_CONSTRUCT, STRING_DESTRUCT] {
        e.register(address, |e, a| {
            for offset in (0..STRING_SIZE).step_by(WORD_SIZE as usize) {
                e.mem.set_u32(a[0] + offset, 0);
            }
            a[0].into_ret()
        });
    }
    e.register(STRING_SET, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u16(a[0] + WORD_SIZE, 7);
        0xa8u32.into_ret()
    });
    e.register(COMPARE_NO_CASE, |_, a| {
        (if a[0] == a[1] { 0 } else { -1i32 }).into_ret()
    });
    e.register(TEXTURE_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], 0x0042_1234);
        a[0].into_ret()
    });
    e.register(TEXTURE_NAME, |e, a| {
        if a[0] == 0 { 0 } else { e.mem.u32(a[0]) }.into_ret()
    });
    e.register(SET_TEXTURE_NAME, |e, a| {
        if a[0] != 0 {
            e.mem.set_u32(a[0], a[1]);
        }
        true.into_ret()
    });
    e.register(TEXTURE_DESTRUCT, |e, a| {
        e.mem.set_u32(a[0], 0);
        Ret::default()
    });
    e.register(WEATHER_LIST_DESTRUCT, |e, a| {
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + WORD_SIZE, 0);
        Ret::default()
    });
    e.register(WEATHER_LIST_MERGE, |e, a| {
        assert_eq!(a[2], 0);
        for offset in [0, WORD_SIZE] {
            e.mem.set_u32(a[0] + offset, e.mem.u32(a[1] + offset));
        }
        Ret::default()
    });
    e.register(VIRTUAL_DELETE, |e, a| {
        assert_eq!(a[1], 1);
        e.mem.set_u32(a[0], RELEASED);
        a[0].into_ret()
    });
    e.register(VIRTUAL_NAME, |e, a| e.mem.u32(a[0] + MEMBER).into_ret());
    let mut slots = [0; 12];
    slots[0] = VIRTUAL_DELETE;
    slots[11] = VIRTUAL_NAME;
    e.put_vtable(TEST_VTABLE, &slots);
}

fn record_source(e: &mut Engine) -> u32 {
    let source = dirty_region(e, RECORD_SIZE);
    e.mem.set_u32(source, TEST_VTABLE);
    e.mem.set_u32(source + DATA_OVERRIDE, 0xa735_91fe);
    let texture = dirty_region(e, RECORD_SIZE);
    e.mem.set_u32(texture, 0x1234_5678);
    e.mem.set_u32(source + MEMBER, texture);
    source
}

fn linked_nodes(e: &mut Engine, head: u32, count: u32) {
    e.mem.set_u32(head, 0x1234_9876);
    e.mem.set_u32(head + WORD_SIZE, 0);
    for index in 0..count {
        let node = dirty_region(e, NODE_SIZE);
        e.mem.set_u32(node, 0x1000 + index);
        e.mem.set_u32(node + WORD_SIZE, e.mem.u32(head + WORD_SIZE));
        e.mem.set_u32(head + WORD_SIZE, node);
    }
}

#[test]
fn record_constructors_initialize_only_their_own_members() {
    let check = |diff: Diff| {
        diff.record()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, case| {
                install_record_resources(e, case.word(0));
                vec![dirty_region(e, RECORD_SIZE)]
            })
    };
    Diff::new(entry!(0x004f_2790, region::construct_landscape_data(Ptr) -> Ptr))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_3ca0, region::construct_map_data(Ptr) -> Ptr))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_43c0, region::construct_sound_members(Ptr) -> Ptr))
        .with(check)
        .run()
        .assert_same();
}

#[test]
fn record_copy_constructors_keep_source_aliasing_and_allocation_failures() {
    let check = |diff: Diff| {
        diff.record()
            .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
            .setup(|e, case| {
                install_record_resources(e, case.word(0));
                let source = record_source(e);
                let this = if case.word(1) == 0 {
                    dirty_region(e, RECORD_SIZE)
                } else {
                    source
                };
                // The map copy's virtual getter still needs a vtable after its own vtable store.
                e.put_vtable(
                    0x0102_3d28,
                    &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, VIRTUAL_NAME],
                );
                vec![this, source]
            })
    };
    Diff::new(entry!(0x004f_2870, region::copy_construct_landscape_data(Ptr, Ptr) -> Ptr))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_3d50, region::copy_construct_map_data(Ptr, Ptr) -> Ptr))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_5140, region::copy_construct_weather_data(Ptr, Ptr) -> Ptr))
        .with(check)
        .run()
        .assert_same();
}

#[test]
fn record_copies_handle_outer_and_inner_allocation_failures() {
    let check = |diff: Diff| {
        diff.record()
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(|e, case| {
                install_record_resources(e, case.word(0));
                vec![record_source(e)]
            })
    };
    Diff::new(entry!(0x004f_2b10, region::copy_landscape_data(Ptr) -> Ptr))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_3f80, region::copy_map_data(Ptr) -> Ptr))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_5260, region::copy_weather_data(Ptr) -> Ptr))
        .with(check)
        .run()
        .assert_same();
}

#[test]
fn grass_and_landscape_destructors_keep_virtual_cleanup_and_null_members() {
    let check = |diff: Diff| {
        diff.record()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, case| {
                install_record_resources(e, 0);
                let this = dirty_region(e, RECORD_SIZE);
                let list = dirty_region(e, RECORD_SIZE);
                e.mem.set_u32(list, TEST_VTABLE);
                e.mem
                    .set_u32(this + MEMBER, if case.word(0) == 0 { 0 } else { list });
                vec![this]
            })
    };
    Diff::new(entry!(0x004f_1730, region::destruct_grass_data(Ptr)))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_2930, region::destruct_landscape_data(Ptr)))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_3de0, region::destruct_map_data(Ptr)))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_50e0, region::destruct_weather_data(Ptr)))
        .with(check)
        .run()
        .assert_same();
}

#[test]
fn record_deleting_destructors_test_only_the_low_flag() {
    let check = |diff: Diff, address: u32| {
        diff.record()
            .inputs(&[Input::Of(FLAGS), Input::Of(&[0, 1])])
            .setup(move |e, case| {
                install_record_resources(e, 0);
                let this = dirty_region(e, RECORD_SIZE);
                let member = dirty_region(e, RECORD_SIZE);
                e.mem.set_u32(member, TEST_VTABLE);
                e.mem
                    .set_u32(this + MEMBER, if case.word(1) == 0 { 0 } else { member });
                if address == 0x004f_1f40 {
                    linked_nodes(e, this + MEMBER, case.word(1));
                }
                vec![this, case.word(0)]
            })
    };
    Diff::new(entry!(0x004f_1690, region::delete_grass_data(Ptr, u32) -> Ptr))
        .with(|diff| check(diff, 0x004f_1690))
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_1f40, region::delete_imposter_data(Ptr, u32) -> Ptr))
        .with(|diff| check(diff, 0x004f_1f40))
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_2840, region::delete_landscape_data(Ptr, u32) -> Ptr))
        .with(|diff| check(diff, 0x004f_2840))
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_29c0, region::delete_texture(Ptr, u32) -> Ptr))
        .with(|diff| check(diff, 0x004f_29c0))
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_3d20, region::delete_map_data(Ptr, u32) -> Ptr))
        .with(|diff| check(diff, 0x004f_3d20))
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_50b0, region::delete_weather_data(Ptr, u32) -> Ptr))
        .with(|diff| check(diff, 0x004f_50b0))
        .run()
        .assert_same();
}

fn embedded_list_fixture(e: &mut Engine, address: u32, count: u32) -> Vec<u32> {
    install_record_resources(e, 0);
    let this = dirty_region(e, RECORD_SIZE);
    if address == DESTRUCT_SOUND_MEMBERS {
        linked_nodes(e, this + WORD_SIZE, count);
        linked_nodes(e, this + BATTLE_LIST, count + 1);
    } else {
        linked_nodes(e, this + MEMBER, count);
    }
    vec![this]
}

#[test]
fn embedded_list_cleanup_reaches_every_node_in_both_lists() {
    let check = |diff: Diff, address: u32| {
        diff.record()
            .inputs(&[Input::Of(NODE_COUNTS)])
            .setup(move |e, case| embedded_list_fixture(e, address, case.word(0)))
    };
    Diff::new(entry!(0x004f_2040, region::destruct_imposter_data(Ptr)))
        .with(|diff| check(diff, 0x004f_2040))
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_2370, region::clear_imposters(Ptr) -> bool))
        .with(|diff| check(diff, 0x004f_2370))
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_4420, region::destruct_sound_members(Ptr)))
        .with(|diff| check(diff, 0x004f_4420))
        .run()
        .assert_same();
    for function in [
        entry!(0x004f_2040, region::destruct_imposter_data(Ptr)),
        entry!(0x004f_2370, region::clear_imposters(Ptr) -> bool),
        entry!(0x004f_4420, region::destruct_sound_members(Ptr)),
    ] {
        for &count in NODE_COUNTS {
            let mut e = Engine::new();
            let args = embedded_list_fixture(&mut e, function.0, count);
            e.call_log = Some(Vec::new());
            function.1(&mut e, &args);
            let frees = e
                .call_log
                .as_ref()
                .unwrap()
                .iter()
                .filter(|(address, _)| *address == DEALLOCATE)
                .count();
            let expected = if function.0 == DESTRUCT_SOUND_MEMBERS {
                2 * count + 1
            } else {
                count
            };
            assert_eq!(frees, expected as usize);
            let this = args[0];
            if function.0 == DESTRUCT_SOUND_MEMBERS {
                for offset in [WORD_SIZE, BATTLE_LIST] {
                    assert_eq!(e.mem.u32(this + offset), 0);
                    assert_eq!(e.mem.u32(this + offset + WORD_SIZE), 0);
                }
            } else {
                assert_eq!(e.mem.u32(this + MEMBER), 0);
                assert_eq!(e.mem.u32(this + MEMBER + WORD_SIZE), 0);
                if function.0 == DESTRUCT_IMPOSTER {
                    assert_ne!(e.mem.u32(this), RELEASED);
                }
            }
        }
    }
}

#[test]
fn map_name_getter_writes_the_result_and_setter_preserves_equal_names() {
    Diff::new(entry!(0x004f_3f10, region::get_map_name(Ptr, Ptr)))
        .record()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            install_record_resources(e, 0);
            let this = record_source(e);
            let out = if case.word(0) == 0 {
                dirty_region(e, STRING_SIZE)
            } else {
                this + MEMBER
            };
            vec![this, out]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_3f40, region::set_map_name(Ptr, u32) -> bool))
        .record()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            install_record_resources(e, 0);
            let this = record_source(e);
            let text = e.mem.u32(this + MEMBER);
            let name = match case.word(0) {
                0 => 0,
                1 => text,
                _ => text + WORD_SIZE,
            };
            if case.word(0) == 3 {
                e.mem.set_u32(this + MEMBER, 0);
            }
            vec![this, name]
        })
        .run()
        .assert_same();
}

fn dirty_region(e: &mut Engine, size: u32) -> u32 {
    let object = e.mem.alloc(size);
    for offset in 0..size {
        e.mem.set_u8(object + offset, 0x6b);
    }
    object
}

fn install_lists(e: &mut Engine) {
    for address in [LIST_CONSTRUCT, WEATHER_LIST_CONSTRUCT] {
        e.register(address, |e, a| {
            e.mem.set_u32(a[0], 0);
            e.mem.set_u32(a[0] + Y, 0);
            a[0].into_ret()
        });
    }
}

#[test]
fn data_constructors_and_destructor_preserve_padding() {
    let check = |diff: Diff| {
        diff.family(&FORMS).setup(|e, _| {
            install_lists(e);
            vec![dirty_region(e, 0x20)]
        })
    };
    Diff::new(entry!(0x004f_1400, region::construct_data(Ptr) -> Ptr))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_14a0, region::destruct_data(Ptr)))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_3660, region::construct_manager(Ptr) -> Ptr))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_1ed0, region::construct_imposter_data(Ptr) -> Ptr))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_5040, region::construct_weather_data(Ptr) -> Ptr))
        .with(check)
        .run()
        .assert_same();
}

#[test]
fn copy_construct_data_copies_independent_bytes_and_allows_aliasing() {
    Diff::new(entry!(0x004f_1460, region::copy_construct_data(Ptr, Ptr) -> Ptr))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let this = dirty_region(e, DATA_SIZE);
            let source = if case.word(0) == 0 {
                dirty_region(e, DATA_SIZE)
            } else {
                this
            };
            e.mem.set_u32(source + DATA_OVERRIDE, 0xa735_91fe);
            vec![this, source]
        })
        .run()
        .assert_same();
}

#[test]
fn delete_data_frees_only_when_low_flag_is_set() {
    Diff::new(entry!(0x004f_1430, region::delete_data(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .family(&draw_f::DRAW_F)
        .inputs(&[Input::Of(&[0, 1, 2, u32::MAX])])
        .setup(|e, case| {
            e.register(DEALLOCATE, |_, _| Ret::default());
            vec![dirty_region(e, DATA_SIZE), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn set_priority_includes_100_but_rejects_101_and_truncates_argument() {
    Diff::new(entry!(0x004f_15c0, region::set_priority(Ptr, u8) -> bool))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0, 99, 100, 101, 255, 0x100, 0xffff_ff64])])
        .setup(|e, case| vec![dirty_region(e, DATA_SIZE), case.word(0)])
        .run()
        .assert_same();
}

#[test]
fn load_data_handles_null_header_and_override_side_effects() {
    Diff::new(entry!(0x004f_1560, region::load_data(Ptr, Ptr) -> bool))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.register(SET_OVERRIDE, |e, a| {
                e.mem.set_u8(a[0] + DATA_OVERRIDE, a[1] as u8);
                // This call may be replaced by JIP and change the source before its next read.
                let source = e.mem.u32(a[0]);
                e.mem
                    .set_u8(source + DATA_IGNORE, e.mem.u8(source + DATA_IGNORE) ^ 1);
                Ret::default()
            });
            let this = dirty_region(e, DATA_SIZE);
            let source = dirty_region(e, DATA_SIZE);
            e.mem.set_u32(this, source);
            e.mem.set_u8(source + DATA_OVERRIDE, 0xe7);
            e.mem.set_u8(
                source + DATA_IGNORE,
                if case.word(0) == 2 { 100 } else { 99 },
            );
            e.mem.set_u8(source + DATA_PRIORITY, 31);
            vec![
                this,
                if case.word(0) == 0 {
                    0
                } else if case.word(0) == 3 {
                    this
                } else {
                    source
                },
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_grass_list_stores_only_the_ownership_byte() {
    Diff::new(entry!(0x004f_5db0, region::construct_grass_list(Ptr, u8) -> Ptr))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0, 1, 0x1ff])])
        .setup(|e, case| {
            install_lists(e);
            vec![dirty_region(e, 0x14), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_grass_data_handles_allocation_failure_and_dirty_list() {
    Diff::new(entry!(0x004f_15f0, region::construct_grass_data(Ptr) -> Ptr))
        .family(&FORMS)
        .family(&crt::CRT)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            install_lists(e);
            if case.word(0) == 0 {
                e.register(ALLOCATE, |_, _| 0u32.into_ret());
            } else {
                e.register(ALLOCATE, |e, a| {
                    assert_eq!(a[1], 0x14);
                    dirty_region(e, a[1]).into_ret()
                });
            }
            vec![dirty_region(e, 0xc)]
        })
        .run()
        .assert_same();
}

#[test]
fn manager_casts_test_the_virtual_type_and_null_data() {
    let check = |diff: Diff| {
        diff.family(&FORMS)
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, u32::MAX])])
            .setup(|e, case| {
                e.put_vtable(TEST_VTABLE, &[0, 0, 0, 0, TYPE_FN]);
                e.register(TYPE_FN, |e, a| e.mem.u32(a[0] + DATA_OVERRIDE).into_ret());
                let data = dirty_region(e, DATA_SIZE);
                e.mem.set_u32(data, TEST_VTABLE);
                e.mem.set_u32(data + DATA_OVERRIDE, case.word(0));
                vec![
                    dirty_region(e, DATA_SIZE),
                    if case.word(0) == 0 { 0 } else { data },
                ]
            })
    };
    Diff::new(entry!(0x004f_38b0, region::as_objects(Ptr, Ptr) -> u32))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_38e0, region::as_weather(Ptr, Ptr) -> u32))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_3910, region::as_map(Ptr, Ptr) -> u32))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_3940, region::as_landscape(Ptr, Ptr) -> u32))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_3970, region::as_grass(Ptr, Ptr) -> u32))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_39a0, region::as_sound(Ptr, Ptr) -> u32))
        .with(check)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_39d0, region::as_imposter(Ptr, Ptr) -> u32))
        .with(check)
        .run()
        .assert_same();
}

fn node_fixture(e: &mut Engine, mode: u32) -> Vec<u32> {
    let mut slots = [0; 9];
    slots[8] = ITEM_TEST;
    e.put_vtable(TEST_VTABLE, &slots);
    e.register(ITEM_TEST, |e, a| {
        let item = a[0];
        let count = e.mem.u32(item + ITEM_COUNT) + 1;
        e.mem.set_u32(item + ITEM_COUNT, count);
        let mode = e.mem.u32(item + ITEM_MODE);
        if mode == 4 && count == 2 {
            let node = e.mem.u32(item + ITEM_NODE);
            e.mem.set_u32(node, 0);
        }
        (mode >= 3 && !(mode == 3 && count == 2)).into_ret()
    });
    let node = e.mem.alloc(POINT_SIZE);
    let item = e.mem.alloc(0x10);
    e.mem.set_u32(item, TEST_VTABLE);
    e.mem.set_u32(item + ITEM_NODE, node);
    e.mem.set_u32(item + ITEM_MODE, mode);
    e.mem.set_u32(node, if mode == 1 { 0 } else { item });
    // A different next node distinguishes rechecking this node from advancing it.
    let next = e.mem.alloc(POINT_SIZE);
    e.mem.set_u32(node + Y, next);
    vec![if mode == 0 { 0 } else { node }]
}

#[test]
fn test_node_rechecks_item_until_it_disappears_or_refuses() {
    Diff::new(entry!(0x004f_3610, region::test_node(u32) -> bool))
        .family(&FORMS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(24)
        .setup(|e, case| node_fixture(e, case.word(0)))
        .run()
        .assert_same();
    for (mode, count, expected) in [
        (0, 0, true),
        (1, 0, true),
        (2, 1, false),
        (3, 2, false),
        (4, 2, true),
    ] {
        let mut e = Engine::new();
        let args = node_fixture(&mut e, mode);
        e.call_log = Some(vec![]);
        assert_eq!(e.call(0x004f_3610, &args).bool(), expected);
        assert_eq!(
            e.call_log
                .as_ref()
                .unwrap()
                .iter()
                .filter(|(address, _)| *address == ITEM_TEST)
                .count(),
            count
        );
    }
}

fn dirty_point(e: &mut Engine) -> u32 {
    let point = e.mem.alloc(POINT_SIZE);
    e.mem.set_u32(point, 0x6b6b_6b6b);
    e.mem.set_u32(point + Y, 0x6b6b_6b6b);
    point
}

fn install_x_setter(e: &mut Engine) {
    e.register(SET_X, |e, args| {
        e.mem.set_u32(args[0], args[1]);
        Ret::default()
    });
}

#[test]
fn set_second_float_preserves_first_word_and_quiets_nan() {
    Diff::new(entry!(0x004f_5d90, region::set_second_float(Ptr, f32)))
        .family(&FORMS)
        .control_words(&ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0x4020_0000, 0x8000_0000, 1, 0xff80_0001])])
        .setup(|e, case| vec![dirty_point(e), case.word(0)])
        .run()
        .assert_same();
}

#[test]
fn construct_point_initializes_both_coordinates() {
    Diff::new(entry!(0x004f_6fc0, region::construct_point(Ptr) -> Ptr))
        .family(&FORMS)
        .family(&leaf::LEAVES)
        .control_words(&ROUNDING_BY_THREAD)
        .setup(|e, _| {
            install_x_setter(e);
            vec![dirty_point(e)]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_point_from_floats_quiets_both_coordinates() {
    Diff::new(entry!(0x004f_7030, region::construct_point_from_floats(Ptr, Ptr) -> Ptr))
        .family(&FORMS)
        .family(&leaf::LEAVES)
        .control_words(&ROUNDING_BY_THREAD)
        .setup(|e, _| {
            install_x_setter(e);
            let source = dirty_point(e);
            e.mem.set_u32(source, 0xff80_0001);
            e.mem.set_u32(source + Y, 0x7f80_0100);
            vec![dirty_point(e), source]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_point_at_preserves_coordinate_order() {
    Diff::new(entry!(0x004f_7070, region::construct_point_at(Ptr, f32, f32) -> Ptr))
        .family(&FORMS)
        .family(&leaf::LEAVES)
        .control_words(&ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0x4020_0000, 0xff80_0001])])
        .setup(|e, case| {
            install_x_setter(e);
            vec![dirty_point(e), case.word(0), 0x8000_0000]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_construct_point_copies_words_without_float_conversion() {
    Diff::new(entry!(0x004f_7000, region::copy_construct_point(Ptr, Ptr) -> Ptr))
        .family(&FORMS)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            let source = dirty_point(e);
            e.mem.set_u32(source, 0xff80_0001);
            e.mem.set_u32(source + Y, 0x8000_0000);
            vec![dirty_point(e), source]
        })
        .run()
        .assert_same();
}

fn comparison_points(e: &mut Engine, case: u32) -> (u32, u32) {
    const TOLERANCE: u32 = 0x0101_7d00;
    const NEAR_EQUAL: u32 = 0x0040_eb10;
    e.map(TOLERANCE & !0xfff, 0x1000);
    e.set_global::<f32>(TOLERANCE, 0.125);
    e.register(NEAR_EQUAL, |_, a| {
        let [a, b, t] = [a[0], a[1], a[2]].map(f32::from_bits);
        ((a - b).abs() <= t).into_ret()
    });
    let this = e.mem.alloc(POINT_SIZE + 4);
    e.mem.set_f32(this, 2.0);
    e.mem.set_f32(this + Y, -5.0);
    e.mem.set_f32(this + POINT_SIZE, 7.0);
    let other = dirty_point(e);
    e.mem.set_f32(other, if case == 1 { 3.0 } else { 2.125 });
    e.mem
        .set_f32(other + Y, if case == 2 { -7.0 } else { -4.875 });
    (this, other)
}

#[test]
fn points_match_checks_x_before_y() {
    Diff::new(entry!(0x004f_70b0, region::points_match(Ptr, Ptr) -> bool))
        .family(&FORMS)
        .family(&pathing::PATHING)
        .control_words(&ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let (this, other) = comparison_points(e, case.word(0));
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn point_and_value_match_rejects_null_or_mismatched_inputs() {
    Diff::new(entry!(0x004f_7620, region::point_and_value_match(Ptr, Ptr, f32) -> bool))
        .family(&FORMS)
        .family(&pathing::PATHING)
        .control_words(&ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            let case = case.word(0);
            let (this, other) = comparison_points(e, case);
            let other = if case == 3 { 0 } else { other };
            let value = if case == 4 { 7.25f32 } else { 7.125 };
            vec![this, other, value.to_bits()]
        })
        .run()
        .assert_same();
}
