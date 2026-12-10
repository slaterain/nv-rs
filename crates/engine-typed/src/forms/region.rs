use super::actor_base_data::{node_item, node_next as next_node};
use super::FAMILY;
use crate::native::{self, Real};
use crate::{ai, crt, draw_f, extra_data, magic, pathing, scene};
use engine_core::typed::leaf;
use engine_core::x87::{x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine, Ptr};

const SECOND_WORD: u32 = 4;
const POINT_VALUE: u32 = 8;
const SET_X: u32 = 0x0052_ce20;
const TOLERANCE: u32 = 0x0101_7d00;
const NEAR_EQUAL: u32 = 0x0040_eb10;
const OVERRIDE: u32 = 4;
const IGNORE: u32 = 5;
const PRIORITY: u32 = 6;
const DEFAULT_PRIORITY: u8 = 50;
const MAX_PRIORITY: u8 = 100;
const DATA_VTABLE: u32 = 0x0102_3ac4;
const GRASS_VTABLE: u32 = 0x0102_3b24;
const IMPOSTER_VTABLE: u32 = 0x0102_3bc8;
const WEATHER_VTABLE: u32 = 0x0102_3e18;
const MANAGER_VTABLE: u32 = 0x0102_3ce4;
const GRASS_LIST_VTABLE: u32 = 0x0102_4094;
const LAST_LOADED_REGION: u32 = 4;
const DATA_TYPE_SLOT: u32 = 0x10;
const ITEM_TEST_SLOT: u32 = 0x20;
const DATA_LIST: u32 = 8;
const LIST_HEAD: u32 = 4;
const OWNS_ITEMS: u32 = 0xc;
const LIST_VALUE: u32 = 0x10;
const GRASS_LIST_SIZE: u32 = 0x14;
const LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const WEATHER_LIST_CONSTRUCT: u32 = 0x0058_22c0;
const SET_OVERRIDE: u32 = 0x004f_15a0;
const DELETE_FLAG: u32 = 1;
const MAP_VTABLE: u32 = 0x0102_3d28;
const LANDSCAPE_VTABLE: u32 = 0x0102_3c8c;
const DEFAULT_REGION_NAME: u32 = 0x0102_3d10;
const CANOPY_SHADOW_PATH: u32 = 0x0102_3c70;
const MAP_NAME: u32 = 8;
const MAP_SIZE: u32 = 0x10;
const GET_MAP_NAME_SLOT: u32 = 0x2c;
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
const STRING_DESTRUCT: u32 = 0x0040_37d0;
const STRING_SET: u32 = 0x0040_37f0;
const IGNORE_CASE: bool = true;
const TEXTURE: u32 = 8;
const TEXTURE_SIZE: u32 = 0xc;
const LANDSCAPE_SIZE: u32 = 0xc;
const TEXTURE_CONSTRUCT: u32 = 0x0048_e270;
const TEXTURE_DESTRUCT: u32 = 0x0048_e2e0;
const TEXTURE_NAME: u32 = 0x0040_8da0;
const SET_TEXTURE_NAME: u32 = 0x0048_9100;
const WEATHER_LIST_DESTRUCT: u32 = 0x0058_2320;
const WEATHER_LIST_MERGE: u32 = 0x0058_25a0;
const WEATHER_SIZE: u32 = 0x10;
const SOUND_LIST: u32 = 4;
const INCIDENTAL_SOUND_LIST: u32 = 0x10;
const DATA_LIST_OWNS: u32 = 8;
const DATA_LIST_SIZE: u32 = 0xc;
const LIST_COUNT: u32 = 0x005a_e380;
const LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
const DATA_LIST_ADD: u32 = 0x005a_e3d0;
const GRASS_LIST_ADD: u32 = 0x0090_5820;
const LIST_CONTAINS: u32 = 0x005f_65d0;
const COPY_SLOT: u32 = 0x14;
const GRASS_DELETE_SLOT: u32 = 8;
const GRASS_OBJECT_VTABLE: u32 = 0x0102_3ec4;
const OBJECT_BASE_VTABLE: u32 = 0x0102_3ee4;
const GRASS_OBJECT_SIZE: u32 = 0xc;
const OBJECT: u32 = 4;
const PARENT: u32 = 8;
const GET_OBJECT_SLOT: u32 = 4;
const GET_PARENT_SLOT: u32 = 0xc;
const SOUND_VTABLE: u32 = 0x0102_3da4;
const SOUND_MEMBERS: u32 = 8;
const SOUND_MUSIC: u32 = 8;
const SOUND_MEDIA: u32 = 0x14;
const SOUND_INCIDENTALS: u32 = 0x18;
const STRING_LENGTH: u32 = 0x0040_48e0;
const FULL_MASK: u32 = 0x011c_7f0c;
const OTHER_MASK: u32 = 0x011c_7ef8;
const FIELD_WORD: u32 = 4;
const WORD_MASK: u32 = 0xffff;
const SHIFT_MASK: u32 = 0x1f;
const GET_CHUNK: u32 = 0x0047_26b0;
const CHUNK_SIZE: u32 = 0x0040_1660;
const READ_CHUNK: u32 = 0x0047_2890;
const ICON: u32 = 0x4e4f_4349;
const MAP_CHUNK: u32 = 0x504d_4452;
const LOAD_TEXTURE: u32 = 0x0048_e3d0;
const TEXTURE_HAS_NAME: u32 = 0x0048_cee0;
const COMPARE_NO_CASE: u32 = 0x0040_4dc0;
const EMPTY_STRING: u32 = 0x0101_1584;
const PIXEL_REVISION: u32 = 0x68;
const TEXTURE_MAPS: u32 = 0x1c;
const MAP_OBJECT_SIZE: u32 = 0x10;
const CONSTRUCT_TEXTURE_MAP: u32 = 0x00a6_9dd0;
const CLAMP_MASK: u32 = 0x3000;
const CLAMP_SHIFT: u32 = 12;
const GET_MUSIC_SLOT: u32 = 0x28;
const SOUND_DATA_SIZE: u32 = 0x20;
const SOUND_FLAGS: u32 = 4;
const SOUND_CHANCE: u32 = 8;
const DEFAULT_SOUND_FLAGS: u32 = 0xf;
const IMPOSTER_ID: u32 = 8;
const IMPOSTER_SIZE: u32 = 0x10;
const BLEND_SLOT: u32 = 0x1c;
const BLEND_WEATHER: u32 = 2;
const REGION_LIST_VTABLE: u32 = 0x0102_40a0;
const REGION_PAIRS: u32 = 0x011c_7f80;
const REGION_PAIR_COUNT: u32 = 9;
const REGION_PAIR_SIZE: u32 = 8;
const OWNING_REGION_LISTS: u32 = 0x011c_7fc8;
const REGION_DELETE_SLOT: u32 = 0x10;
const CAST_FORM: u32 = 0x0118_3028;
const CAST_LIST_FORM: u32 = 0x0118_6350;
const SWAP_WORD: u32 = 0x0050_3210;
const HEADER_PRIORITY: u32 = 0x005b_b4d0;
const SAVE_TEXTURE: u32 = 0x0048_e370;
const SAVE_WEATHER: u32 = 0x0058_2380;
const HEADER_SIZE: u32 = 8;
const HEADER_PRIORITY_BYTE: u32 = 5;
const DATA_CHUNK: u32 = 0x5441_4452;
const WEATHER_CHUNK: u32 = 0x5457_4452;
const PLAYER_REGION_LIST: u32 = 0x764;
const WORLD_SPACE: u32 = 0x20;
const TES: u32 = 0x011c_3f2c;
const REGION_TEST: u32 = 0x0054_9580;
const TES_TEST: u32 = 0x0048_2f20;
const WORLD_SPACE_SET: u32 = 0x0058_6280;
const WARNING_COUNT: u32 = 0x0046_e8a0;
const DISABLE_WARNINGS: u32 = 0x0043_b2b0;
const LOAD_WEATHER: u32 = 0x0058_2940;
const FORM_TEXT_SLOT: u32 = 0x130;
const WARNING: u32 = 0x005b_5e40;
const WEATHER_WARNING: u32 = 0x0102_3e40;
const MINUS_ONE: u32 = 0x0101_2054;
const POINT_SIZE: u32 = 8;
const POINT_LIST_CLEAR: u32 = 0x004f_7dd0;
const POINT_LIST_ARRAY: u32 = 8;
const POINT_LIST_MIN: u32 = 0x10;
const POINT_LIST_MAX: u32 = 0x18;
const POINT_LIST_RANGE: u32 = 0x20;
const POINT_LIST_COUNT: u32 = 0x24;
const BOUND_MIN: u32 = 0x0101_6970;
const BOUND_MAX: u32 = 0x0101_5f5c;
const UNITIZE_GET_LENGTH: u32 = 0x0045_7910;
const VECTOR_SIZE: u32 = 12;
const GRASS_DATA_SIZE: u32 = 12;
const IS_IMPOSTER: u32 = 0x0056_4f00;
const SET_IMPOSTER: u32 = 0x0056_4f40;
const IMPOSTER_WARNING: u32 = 0x0102_3bf0;
const WARNING_CATEGORY: u32 = 0xe;
const ROOT_SLOT: u32 = 0x1d0;
const ROOT_NODE_SLOT: u32 = 0x10;
const HIDDEN_MASK: u32 = 0x1000_0000;
const REGION_DATA: u32 = 0x18;
const REGION_POINTS: u32 = 0x1c;
const CURRENT_WEATHER: u32 = 0x24;
const DELETE_POINT_LIST: u32 = 0x004f_0a10;
const CAST_DATA: u32 = 0x0118_99cc;
const CAST_WEATHER: u32 = 0x0118_99e8;
const RANDOM_WEATHER: u32 = 0x004f_10b0;
const IMPOSTER_CHUNK: u32 = 0x4449_4452;
const FILE_FIXES_IDS: u32 = 0x0040_1680;
const FIX_ID: u32 = 0x0040_1080;
const NODE_SET_ITEM: u32 = 0x0072_6c60;
const CAST_REFERENCE: u32 = 0x0118_41cc;
const MANAGER_DATA: u32 = 0x011c_7f10;
const MANAGER_CONSTRUCT_SLOT: u32 = 4;
const DATA_LOAD_SLOT: u32 = 0x24;
const DATA_INIT_SLOT: u32 = 8;
const GRASS_CHUNK: u32 = 0x5347_4452;
const SOUND_MUSIC_CHUNK: u32 = 0x444d_4452;
const SOUND_BATTLE_CHUNK: u32 = 0x4253_4452;
const SOUND_CHUNK: u32 = 0x4453_4452;
const SOUND_INCIDENTAL_CHUNK: u32 = 0x4953_4452;
const LANDSCAPE_CHUNK: u32 = 0x4e4c_4452;
const AS_WEATHER_SLOT: u32 = 0xc;
const AS_MAP_SLOT: u32 = 0x10;
const AS_LANDSCAPE_SLOT: u32 = 0x14;
const AS_GRASS_SLOT: u32 = 0x18;
const AS_SOUND_SLOT: u32 = 0x1c;
const AS_IMPOSTER_SLOT: u32 = 0x20;
const POINTS_CHUNK: u32 = 0x444c_5052;
const INVALID_POINTS: u32 = 0x0102_4180;
const FORM_SKIPS_INIT: u32 = 0x0040_13e0;
const CAST_WORLD: u32 = 0x0118_3fd0;
const INIT_ITEM_SLOT: u32 = 0xc;
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const SAVE_WRITE: u32 = 0x0085_79b0;
const SAVE_NUMERIC_ID: u32 = 0x0085_7a10;
const REGION_VALUE: u32 = 0x0052_6ae0;
const SAVE_COUNT_SIZE: u32 = 2;
const OBJECT_LIST_SLOT: u32 = 0x28;
const SWAP_GRASS_RECORD: u32 = 0x0046_2230;

// Typed from 004f0f80
pub fn init_region(e: &mut Engine, this: Ptr) {
    if e.call(FORM_SKIPS_INIT, &args![this]).bool() {
        return;
    }
    let world = e.with_stack(SECOND_WORD, |e, id| {
        let value = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        e.mem.set_u32(id.addr(), value);
        let file = typed_call!(
            FAMILY,
            0x0048_4e60,
            super::tesform::get_file(e, this.addr(), -1)
        );
        typed_call!(
            FAMILY,
            0x0048_5d50,
            super::tesform::add_compile_index(e, id.addr(), file)
        );
        let form_id = e.mem.u32(id.addr());
        let form = typed_call!(FAMILY, 0x0048_39c0, super::tesform::form_by_id(e, form_id));
        typed_call!(
            crt::FAMILY,
            0x00ec_43fb,
            crt::rtti::rt_dyn_cast(e, form, 0, CAST_FORM, CAST_WORLD, 0)
        )
    });
    if world != 0 {
        typed_call!(FAMILY, 0x004f_1260, set_world_space(e, this, world));
    }
    typed_call!(
        FAMILY,
        0x0048_4ab0,
        super::tesform::set_flag_8(e, this.addr(), true)
    );
    let mut node = typed_call!(
        ai::FAMILY,
        0x0096_11e0,
        ai::actor_frame::word_at_18(e, this)
    );
    while node != 0 {
        if node_item(e, node) == 0 {
            break;
        }
        let data = node_item(e, node);
        e.vcall(data, INIT_ITEM_SLOT, &args![this]);
        node = next_node(e, node);
    }
}

// Typed from 004f1300
pub fn save_region_game(e: &mut Engine) {
    e.with_stack(SECOND_WORD * 4, |e, frame| {
        let id = frame.byte_add(SECOND_WORD);
        let value = id.byte_add(SECOND_WORD);
        e.mem.set_u16(frame.addr(), 0);
        let save = e.global::<u32>(SAVE_LOAD_GAME);
        let position = typed_call!(
            scene::FAMILY,
            0x0082_5c00,
            scene::frame::word_at_14(e, Ptr::new(save))
        );
        let save = e.global::<u32>(SAVE_LOAD_GAME);
        e.call(SAVE_WRITE, &args![save, frame, SAVE_COUNT_SIZE]);
        let tes = e.global::<u32>(TES);
        let owner = typed_call!(
            extra_data::FAMILY,
            0x0041_69d0,
            extra_data::records::word_1d8(e, tes)
        );
        let mut node = if owner == 0 {
            0
        } else {
            owner.wrapping_add(LIST_HEAD)
        };
        while node != 0 {
            if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
                break;
            }
            let region = node_item(e, node);
            e.mem.set_u32(id.addr(), 0);
            e.mem.set_u32(value.addr(), 0);
            if region != 0 {
                let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, region));
                e.mem.set_u32(id.addr(), form_id);
                let weight = e.call(REGION_VALUE, &args![region]).f64();
                e.mem.set_u32(value.addr(), x87_store32(weight));
            }
            let save = e.global::<u32>(SAVE_LOAD_GAME);
            e.call(SAVE_NUMERIC_ID, &args![save, id, SECOND_WORD]);
            let save = e.global::<u32>(SAVE_LOAD_GAME);
            e.call(SAVE_WRITE, &args![save, value, SECOND_WORD]);
            e.mem
                .set_u16(frame.addr(), e.mem.u16(frame.addr()).wrapping_add(1));
            node = next_node(e, node);
        }
        e.mem.set_u16(position, e.mem.u16(frame.addr()));
    });
}

// Typed from 004f20b0
pub fn save_imposter_data(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x004f_14c0, save_data(e, this));
    let count = e.call(LIST_COUNT, &args![this.byte_add(DATA_LIST)]).u32();
    if count == 0 {
        return;
    }
    let ids = allocate(e, count.saturating_mul(SECOND_WORD));
    let mut node = this.addr().wrapping_add(DATA_LIST);
    let mut index = 0;
    while node != 0 && index < count {
        let item = node_item(e, node);
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item));
        e.mem
            .set_u32(ids.addr().wrapping_add(index * SECOND_WORD), id);
        node = next_node(e, node);
        index += 1;
    }
    typed_call!(
        FAMILY,
        0x0048_5710,
        super::tesform::add_chunk_array_words(e, IMPOSTER_CHUNK, ids.addr(), count)
    );
    finish_delete(e, ids, DELETE_FLAG);
}

// Typed from 004f17c0
pub fn save_grass_data(e: &mut Engine, this: Ptr) {
    let list = e.vcall(this.addr(), OBJECT_LIST_SLOT, &args![]).ptr();
    let count = typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, list)
    );
    typed_call!(FAMILY, 0x004f_14c0, save_data(e, this));
    if count == 0 {
        return;
    }
    let list = e.vcall(this.addr(), OBJECT_LIST_SLOT, &args![]).u32();
    let mut node = if list == 0 {
        0
    } else {
        list.wrapping_add(LIST_HEAD)
    };
    let records = allocate(e, count.saturating_mul(POINT_SIZE));
    let mut index = 0;
    while node != 0 {
        let item = node_item(e, node);
        if item != 0 {
            let object = e.vcall(item, GET_OBJECT_SLOT, &args![]).u32();
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, object));
            let at = records.addr().wrapping_add(index * POINT_SIZE);
            e.mem.set_u32(at, id);
            let parent = if e.vcall(item, GET_PARENT_SLOT, &args![]).u32() != 0 {
                let parent = e.vcall(item, GET_PARENT_SLOT, &args![]).u32();
                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, parent))
            } else {
                0
            };
            e.mem.set_u32(at.wrapping_add(SECOND_WORD), parent);
            index += 1;
        }
        node = next_node(e, node);
    }
    if super::tesform::is_big_endian(e) {
        for index in 0..count {
            e.call(
                SWAP_GRASS_RECORD,
                &args![records.byte_add(index * POINT_SIZE)],
            );
        }
    }
    typed_call!(
        FAMILY,
        0x0048_5990,
        super::tesform::add_chunk_data(
            e,
            GRASS_CHUNK,
            records.addr(),
            count.wrapping_mul(POINT_SIZE)
        )
    );
    if super::tesform::is_big_endian(e) {
        for index in 0..count {
            e.call(
                SWAP_GRASS_RECORD,
                &args![records.byte_add(index * POINT_SIZE)],
            );
        }
    }
    finish_delete(e, records, DELETE_FLAG);
}

// Typed from 004f79f0
pub fn load_points(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    if file.is_null() || e.call(GET_CHUNK, &args![file]).u32() != POINTS_CHUNK {
        return false;
    }
    let size = e.call(CHUNK_SIZE, &args![file]).u32();
    let count = size / POINT_SIZE;
    if size % POINT_SIZE != 0 {
        let name = typed_call!(
            scene::FAMILY,
            0x0089_1170,
            scene::frame::member_at_20(e, file)
        );
        e.call(WARNING, &args![INVALID_POINTS, name]);
        return false;
    }
    if count == 0 {
        return false;
    }
    let points = allocate(e, count * POINT_SIZE);
    if !points.is_null() {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1050,
            crate::dispatch::math::construct_array(
                e,
                points.addr(),
                POINT_SIZE,
                count as i32,
                0x0068_15c0
            )
        );
    }
    e.call(READ_CHUNK, &args![file, points, size]);
    e.mem.set_u32(this.addr().wrapping_add(POINT_LIST_COUNT), 0);
    for index in 0..count {
        let at = points.byte_add(index * POINT_SIZE);
        if e.call(FILE_FIXES_IDS, &args![file]).bool() {
            e.call(FIX_ID, &args![at, 0u32]);
            e.call(FIX_ID, &args![at.byte_add(SECOND_WORD), 0u32]);
        }
        let point = allocate(e, POINT_SIZE);
        let point = if point.is_null() {
            point
        } else {
            typed_call!(FAMILY, 0x004f_7000, copy_construct_point(e, point, at))
        };
        for (offset, second, minimum) in [
            (POINT_LIST_MIN, false, true),
            (POINT_LIST_MIN + SECOND_WORD, true, true),
            (POINT_LIST_MAX, false, false),
            (POINT_LIST_MAX + SECOND_WORD, true, false),
        ] {
            let value = f32::from_bits(point_coordinate(e, point, second));
            let bound = e.mem.f32(this.addr().wrapping_add(offset));
            if if minimum {
                bound > value
            } else {
                bound < value
            } {
                let value = point_coordinate(e, point, second);
                e.mem.set_u32(this.addr().wrapping_add(offset), value);
            }
        }
        e.with_stack(SECOND_WORD, |e, slot| {
            e.mem.set_u32(slot.addr(), point.addr());
            e.call(DATA_LIST_ADD, &args![this, slot]);
        });
        let at = this.addr().wrapping_add(POINT_LIST_COUNT);
        e.mem.set_u32(at, e.mem.u32(at).wrapping_add(1));
    }
    finish_delete(e, points, DELETE_FLAG);
    true
}

// Typed from 004f2620
pub fn set_imposter_node_flag(e: &mut Engine, this: Ptr, flag: u8) {
    typed_call!(
        scene::FAMILY,
        0x0043_b370,
        scene::trees::set_flag(e, this, flag, HIDDEN_MASK)
    );
}

// Typed from 004f24e0
pub fn set_imposter_visible(e: &mut Engine, reference: Ptr, visible: u8, force: u8) {
    if reference.is_null() {
        return;
    }
    let r = reference.addr();
    if !e.call(IS_IMPOSTER, &args![reference]).bool() {
        e.call(SET_IMPOSTER, &args![reference, 1u32]);
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, r));
        let name = e.vcall(r, FORM_TEXT_SLOT, &args![]).u32();
        e.call(
            WARNING,
            &args![WARNING_CATEGORY, IMPOSTER_WARNING, name, id],
        );
    }
    let mut node = 0;
    if e.vcall(r, ROOT_SLOT, &args![]).u32() != 0 {
        let root = e.vcall(r, ROOT_SLOT, &args![]).u32();
        node = e.vcall(root, ROOT_NODE_SLOT, &args![]).u32();
    }
    if node == 0 || force != 0 {
        if e.vcall(r, ROOT_SLOT, &args![]).u32() != 0 {
            let root = e.vcall(r, ROOT_SLOT, &args![]).u32();
            typed_call!(
                scene::FAMILY,
                0x0045_0f90,
                scene::trees::set_app_culled(e, Ptr::new(root), u8::from(visible == 0))
            );
            let root = e.vcall(r, ROOT_SLOT, &args![]).ptr();
            typed_call!(
                FAMILY,
                0x004f_2620,
                set_imposter_node_flag(e, root, visible)
            );
        }
    } else if visible != 0 {
        let root = e.vcall(r, ROOT_SLOT, &args![]).u32();
        typed_call!(
            scene::FAMILY,
            0x0045_0f90,
            scene::trees::set_app_culled(e, Ptr::new(root), 0)
        );
        typed_call!(
            FAMILY,
            0x004f_2620,
            set_imposter_node_flag(e, Ptr::new(node), 1)
        );
    } else {
        typed_call!(
            FAMILY,
            0x004f_2620,
            set_imposter_node_flag(e, Ptr::new(node), 0)
        );
    }
}

// Typed from 004f2480
pub fn set_imposters_visible(e: &mut Engine, this: Ptr, visible: u8, force: u8) {
    let mut node = typed_call!(
        extra_data::FAMILY,
        0x0041_3f40,
        extra_data::records::plane_center(e, this.addr())
    );
    while node != 0 {
        if node_item(e, node) != 0 {
            let item = Ptr::new(node_item(e, node));
            typed_call!(
                FAMILY,
                0x004f_24e0,
                set_imposter_visible(e, item, visible, force)
            );
        }
        node = next_node(e, node);
    }
}

// Typed from 004f2390
pub fn add_imposter(e: &mut Engine, this: Ptr, reference: u32) -> bool {
    e.with_stack(SECOND_WORD, |e, slot| {
        e.mem.set_u32(slot.addr(), reference);
        let list = typed_call!(
            extra_data::FAMILY,
            0x0041_3f40,
            extra_data::records::plane_center(e, this.addr())
        );
        if e.call(LIST_CONTAINS, &args![list, slot]).u8() != 0 {
            return false;
        }
        e.call(GRASS_LIST_ADD, &args![this.byte_add(DATA_LIST), slot]);
        true
    })
}

// Typed from 004f2190
pub fn load_imposter_data(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    if file.is_null() || e.call(GET_CHUNK, &args![file]).u32() != IMPOSTER_CHUNK {
        return false;
    }
    let size = e.call(CHUNK_SIZE, &args![file]).u32();
    let count = size / SECOND_WORD;
    let ids = allocate(e, count * SECOND_WORD);
    e.call(READ_CHUNK, &args![file, ids, size]);
    e.with_stack(SECOND_WORD, |e, slot| {
        for index in 0..count {
            e.mem.set_u32(
                slot.addr(),
                e.mem.u32(ids.addr().wrapping_add(index * SECOND_WORD)),
            );
            if e.call(FILE_FIXES_IDS, &args![file]).u8() != 0 {
                e.call(FIX_ID, &args![slot, 0u32]);
            }
            let id = e.mem.u32(slot.addr());
            typed_call!(FAMILY, 0x004f_2390, add_imposter(e, this, id));
        }
    });
    finish_delete(e, ids, DELETE_FLAG);
    true
}

// Typed from 004f2290
pub fn init_imposter_data(e: &mut Engine, this: Ptr, file: Ptr) {
    e.with_stack(SECOND_WORD * 2, |e, locals| {
        let cast_slot = locals;
        let id_slot = locals.byte_add(SECOND_WORD);
        e.mem.set_u32(cast_slot.addr(), 0);
        let mut node = typed_call!(
            extra_data::FAMILY,
            0x0041_3f40,
            extra_data::records::plane_center(e, this.addr())
        );
        while node != 0 {
            if node_item(e, node) != 0 {
                let id = node_item(e, node);
                e.mem.set_u32(id_slot.addr(), id);
                let owner = if file.is_null() {
                    0
                } else {
                    typed_call!(
                        FAMILY,
                        0x0048_4e60,
                        super::tesform::get_file(e, file.addr(), -1)
                    )
                };
                typed_call!(
                    FAMILY,
                    0x0048_5d50,
                    super::tesform::add_compile_index(e, id_slot.addr(), owner)
                );
                let id = e.mem.u32(id_slot.addr());
                let form = typed_call!(FAMILY, 0x0048_39c0, super::tesform::form_by_id(e, id));
                let cast = typed_call!(
                    crt::FAMILY,
                    0x00ec_43fb,
                    crt::rtti::rt_dyn_cast(e, form, 0, CAST_FORM, CAST_REFERENCE, 0)
                );
                e.mem.set_u32(cast_slot.addr(), cast);
                e.call(NODE_SET_ITEM, &args![node, cast_slot]);
            }
            if e.mem.u32(cast_slot.addr()) == 0 {
                e.call(LIST_REMOVE_HEAD, &args![node]);
                if node_item(e, node) == 0 {
                    return;
                }
            } else {
                node = next_node(e, node);
            }
        }
    });
}

// Typed from 004f0ef0
pub fn clear_region(e: &mut Engine, this: Ptr) {
    let data = Ptr::new(e.mem.u32(this.addr().wrapping_add(REGION_DATA)));
    if !data.is_null() {
        typed_call!(FAMILY, 0x004f_3400, clear_data_list(e, data));
    }
    let lists = e.mem.u32(this.addr().wrapping_add(REGION_POINTS));
    if lists == 0 {
        return;
    }
    let mut item = node_item(e, lists);
    while item != 0 {
        let lists = e.mem.u32(this.addr().wrapping_add(REGION_POINTS));
        e.call(LIST_REMOVE_HEAD, &args![lists]);
        e.call(DELETE_POINT_LIST, &args![item, DELETE_FLAG]);
        let lists = e.mem.u32(this.addr().wrapping_add(REGION_POINTS));
        item = node_item(e, lists);
    }
}

// Typed from 004f1050
pub fn update_weather(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr().wrapping_add(CURRENT_WEATHER), 0);
    let list = Ptr::new(e.mem.u32(this.addr().wrapping_add(REGION_DATA)));
    if list.is_null() {
        return;
    }
    let found = typed_call!(FAMILY, 0x004f_35b0, find_data(e, list, 3));
    let weather = typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, found, 0, CAST_DATA, CAST_WEATHER, 0)
    );
    if weather != 0 {
        let current = e.call(RANDOM_WEATHER, &args![weather]).u32();
        e.mem
            .set_u32(this.addr().wrapping_add(CURRENT_WEATHER), current);
    }
}

// Typed from 004f3690
pub fn construct_region_data(e: &mut Engine, _this: Ptr, kind: u32) -> Ptr {
    let size = match kind {
        3 | 4 | 8 => IMPOSTER_SIZE,
        5 | 6 => GRASS_DATA_SIZE,
        7 => SOUND_DATA_SIZE,
        _ => return Ptr::NULL,
    };
    let block = allocate(e, size);
    if block.is_null() {
        return block;
    }
    match kind {
        3 => typed_call!(FAMILY, 0x004f_5040, construct_weather_data(e, block)),
        4 => typed_call!(FAMILY, 0x004f_3ca0, construct_map_data(e, block)),
        5 => typed_call!(FAMILY, 0x004f_2790, construct_landscape_data(e, block)),
        6 => typed_call!(FAMILY, 0x004f_15f0, construct_grass_data(e, block)),
        7 => typed_call!(FAMILY, 0x004f_42a0, construct_sound_data(e, block)),
        8 => typed_call!(FAMILY, 0x004f_1ed0, construct_imposter_data(e, block)),
        _ => unreachable!(),
    }
}

// Typed from 004f3a00
pub fn load_region_data(e: &mut Engine, this: Ptr, file: Ptr, region: Ptr) -> bool {
    if file.is_null() || region.is_null() {
        return false;
    }
    e.mem
        .set_u32(this.addr().wrapping_add(LAST_LOADED_REGION), region.addr());
    let tag = e.call(GET_CHUNK, &args![file]).u32();
    let cast_slot = match tag {
        DATA_CHUNK => {
            e.with_stack(HEADER_SIZE, |e, header| {
                typed_call!(
                    crt::FAMILY,
                    0x0040_3d30,
                    crt::mem::memset_wrapper(e, header, 0, HEADER_SIZE)
                );
                e.call(READ_CHUNK, &args![file, header, HEADER_SIZE]);
                if e.call(FILE_FIXES_IDS, &args![file]).bool() {
                    e.call(SWAP_WORD, &args![header]);
                }
                let kind = e.mem.u32(header.addr());
                let data = e
                    .vcall(this.addr(), MANAGER_CONSTRUCT_SLOT, &args![kind])
                    .u32();
                e.set_global(MANAGER_DATA, data);
                if e.global::<u32>(MANAGER_DATA) != 0 {
                    let current = e.global::<u32>(MANAGER_DATA);
                    e.vcall(current, DATA_INIT_SLOT, &args![header]);
                    let list = typed_call!(
                        ai::FAMILY,
                        0x0096_11e0,
                        ai::actor_frame::word_at_18(e, region)
                    );
                    e.call(DATA_LIST_ADD, &args![list, MANAGER_DATA]);
                }
            });
            return true;
        }
        WEATHER_CHUNK => {
            let current = e.global::<u32>(MANAGER_DATA);
            let weather = e.vcall(this.addr(), AS_WEATHER_SLOT, &args![current]).u32();
            if weather != 0 {
                e.vcall(weather, DATA_LOAD_SLOT, &args![file, region]);
            }
            return true;
        }
        MAP_CHUNK => AS_MAP_SLOT,
        GRASS_CHUNK => AS_GRASS_SLOT,
        SOUND_MUSIC_CHUNK | SOUND_BATTLE_CHUNK | SOUND_CHUNK | SOUND_INCIDENTAL_CHUNK => {
            AS_SOUND_SLOT
        }
        LANDSCAPE_CHUNK | ICON => AS_LANDSCAPE_SLOT,
        IMPOSTER_CHUNK => AS_IMPOSTER_SLOT,
        _ => return true,
    };
    let current = e.global::<u32>(MANAGER_DATA);
    let data = e.vcall(this.addr(), cast_slot, &args![current]).u32();
    if data != 0 {
        e.vcall(data, DATA_LOAD_SLOT, &args![file]);
    }
    true
}

// Typed from 004f2770
pub fn player_region_list(_e: &mut Engine, this: Ptr) -> u32 {
    this.addr().wrapping_add(PLAYER_REGION_LIST)
}

// Typed from 004f1260
pub fn set_world_space(e: &mut Engine, this: Ptr, world: u32) {
    e.mem.set_u32(this.addr().wrapping_add(WORLD_SPACE), world);
    if e.mem.u32(this.addr().wrapping_add(WORLD_SPACE)) == 0
        || !e.call(REGION_TEST, &args![this]).bool()
    {
        return;
    }
    let tes = e.global::<u32>(TES);
    if !e.call(TES_TEST, &args![tes]).bool() {
        let world = e.mem.u32(this.addr().wrapping_add(WORLD_SPACE));
        e.call(WORLD_SPACE_SET, &args![world, 1u32]);
    }
}

// Typed from 004f16c0
pub fn copy_construct_grass_data(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x004f_1460, copy_construct_data(e, this, source));
    e.mem.set_u32(this.addr(), GRASS_VTABLE);
    let source_list = Ptr::new(e.mem.u32(source.addr().wrapping_add(DATA_LIST)));
    let copy = typed_call!(
        FAMILY,
        0x004f_6060,
        copy_grass_list(e, source_list, Ptr::NULL)
    );
    e.mem
        .set_u32(this.addr().wrapping_add(DATA_LIST), copy.addr());
    this
}

// Typed from 004f1b60
pub fn copy_grass_data(e: &mut Engine, this: Ptr) -> Ptr {
    let block = allocate(e, GRASS_DATA_SIZE);
    if block.is_null() {
        return block;
    }
    typed_call!(
        FAMILY,
        0x004f_16c0,
        copy_construct_grass_data(e, block, this)
    )
}

// Typed from 004f51f0
pub fn load_weather_data(e: &mut Engine, this: Ptr, file: Ptr, form: Ptr) {
    let before = e.call(WARNING_COUNT, &args![]).i32();
    e.call(DISABLE_WARNINGS, &args![1u32]);
    e.call(LOAD_WEATHER, &args![this.byte_add(DATA_LIST), file, form]);
    e.call(DISABLE_WARNINGS, &args![0u32]);
    let after = e.call(WARNING_COUNT, &args![]).i32();
    if after > before && !form.is_null() {
        let text = e.vcall(form.addr(), FORM_TEXT_SLOT, &args![]).u32();
        e.call(WARNING, &args![WEATHER_WARNING, text]);
    }
}

// Typed from 004f6e60
pub fn contains_form(e: &mut Engine, this: Ptr, form: u32, all: u8, typed: u8) -> bool {
    if form == 0 {
        return false;
    }
    let held = e.with_stack(SECOND_WORD, |e, slot| {
        e.mem.set_u32(slot.addr(), form);
        e.call(LIST_CONTAINS, &args![this.byte_add(LIST_HEAD), slot])
            .bool()
    });
    if held {
        return true;
    }
    if all == 0 && typed == 0 {
        return false;
    }
    let mut node = if this.is_null() {
        0
    } else {
        this.addr().wrapping_add(LIST_HEAD)
    };
    while node != 0 && node_item(e, node) != 0 {
        let search = all != 0
            || (typed != 0 && {
                let item = node_item(e, node);
                e.vcall(item, GET_OBJECT_SLOT, &args![]).u32() != 0 && {
                    let item = Ptr::new(node_item(e, node));
                    typed_call!(FAMILY, 0x004f_6f70, grass_has_list_form(e, item))
                }
            });
        if search {
            let item = Ptr::new(node_item(e, node));
            let nested = typed_call!(ai::FAMILY, 0x005f_36f0, ai::movement::word_at_34(e, item));
            if typed_call!(
                FAMILY,
                0x004f_6e60,
                contains_form(e, Ptr::new(nested), form, all, typed)
            ) {
                return true;
            }
        }
        node = next_node(e, node);
    }
    false
}

// Typed from 004f61d0
pub fn blend_grass_list(e: &mut Engine, this: Ptr, weight: f32, source: Ptr, other_weight: f32) {
    let normalize = |value: f32| {
        if value > 1.0 {
            let divided = if native::float_precision() {
                f64::from(value / 100.0)
            } else {
                f64::from(value) / 100.0
            };
            native::to_float(divided)
        } else {
            value
        }
    };
    let weight = normalize(weight);
    let other_weight = normalize(other_weight);
    if source.is_null() || weight < 0.0 || weight > 1.0 || other_weight < 0.0 || other_weight > 1.0
    {
        return;
    }
    let mut node = source.addr().wrapping_add(LIST_HEAD);
    while node != 0 && node_item(e, node) != 0 {
        let item = node_item(e, node);
        if e.vcall(item, GET_OBJECT_SLOT, &args![]).u32() != 0 {
            let item = node_item(e, node);
            let copy = e.vcall(item, COPY_SLOT, &args![0u32]).u32();
            typed_call!(FAMILY, 0x004f_5e80, add_grass(e, this, copy));
        }
        node = next_node(e, node);
    }
}

// Typed from 004f7130
pub fn copy_point(e: &mut Engine, this: Ptr, target: Ptr) -> Ptr {
    let target = if target.is_null() {
        let block = allocate(e, POINT_SIZE);
        if block.is_null() {
            block
        } else {
            typed_call!(FAMILY, 0x004f_6fc0, construct_point(e, block))
        }
    } else {
        target
    };
    let x = point_coordinate(e, this, false);
    e.call(SET_X, &args![target, x]);
    let y = f32::from_bits(point_coordinate(e, this, true));
    typed_call!(FAMILY, 0x004f_5d90, set_second_float(e, target, y));
    target
}

fn squared_distance<R: Real>(e: &mut Engine, this: Ptr, other: Ptr) -> f32 {
    if other.is_null() {
        return f32::from_bits(x87_quiet_bits(e.global::<u32>(MINUS_ONE)));
    }
    let dx = R::load(point_coordinate(e, this, false)) - R::load(point_coordinate(e, other, false));
    let dx = R::load(dx.store());
    let dy = R::load(point_coordinate(e, this, true)) - R::load(point_coordinate(e, other, true));
    let dy = R::load(dy.store());
    f32::from_bits((dx * dx + dy * dy).store())
}

// Typed from 004f7230
pub fn point_distance_squared(e: &mut Engine, this: Ptr, other: Ptr) -> f32 {
    if native::float_precision() {
        squared_distance::<f32>(e, this, other)
    } else {
        squared_distance::<f64>(e, this, other)
    }
}

// Typed from 004f71f0
pub fn point_distance(e: &mut Engine, this: Ptr, other: Ptr) -> f64 {
    if other.is_null() {
        return f64::from(f32::from_bits(x87_quiet_bits(e.global::<u32>(MINUS_ONE))));
    }
    let squared = typed_call!(FAMILY, 0x004f_7230, point_distance_squared(e, this, other));
    f64::from(typed_call!(
        pathing::FAMILY,
        0x0040_19d0,
        pathing::point::root_rounded(e, squared)
    ))
}

fn line_x<R: Real>(e: &mut Engine, first: Ptr, second: Ptr, y: f32) -> f32 {
    if first.is_null() || second.is_null() {
        return 0.0;
    }
    let x1 = R::load(point_coordinate(e, second, false));
    let y1 = R::load(point_coordinate(e, second, true));
    let drop = y1 - R::load(y.to_bits());
    let dx = R::load(point_coordinate(e, first, false)) - x1;
    let dy = R::load(point_coordinate(e, first, true)) - y1;
    f32::from_bits((x1 - (dx / dy) * drop).store())
}

// Typed from 004f72a0
pub fn line_x_at_y(e: &mut Engine, first: Ptr, second: Ptr, y: f32) -> f32 {
    if native::float_precision() {
        line_x::<f32>(e, first, second, y)
    } else {
        line_x::<f64>(e, first, second, y)
    }
}

// Typed from 004f7680
pub fn construct_point_list(e: &mut Engine, this: Ptr, kind: u8) -> Ptr {
    e.call(LIST_CONSTRUCT, &args![this]);
    for offset in [POINT_LIST_MIN, POINT_LIST_MAX] {
        typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, this.byte_add(offset))
        );
    }
    e.mem.set_u8(this.addr().wrapping_add(OWNS_ITEMS), kind);
    e.mem
        .set_u32(this.addr().wrapping_add(POINT_LIST_RANGE), 0x400);
    e.mem.set_u32(this.addr().wrapping_add(POINT_LIST_COUNT), 0);
    for (offset, constant) in [
        (POINT_LIST_MIN + SECOND_WORD, BOUND_MIN),
        (POINT_LIST_MIN, BOUND_MIN),
        (POINT_LIST_MAX + SECOND_WORD, BOUND_MAX),
        (POINT_LIST_MAX, BOUND_MAX),
    ] {
        let value = x87_quiet_bits(e.global::<u32>(constant));
        e.mem.set_u32(this.addr().wrapping_add(offset), value);
    }
    e.mem.set_u32(this.addr().wrapping_add(POINT_LIST_ARRAY), 0);
    this
}

// Typed from 004f7740
pub fn destruct_point_list(e: &mut Engine, this: Ptr) {
    e.call(POINT_LIST_CLEAR, &args![this]);
    let array = e.mem.u32(this.addr().wrapping_add(POINT_LIST_ARRAY));
    if array != 0 {
        finish_delete(e, Ptr::new(array), DELETE_FLAG);
    }
    typed_call!(
        scene::FAMILY,
        0x0046_ffb0,
        scene::containers::list_destruct(e, this)
    );
}

// Typed from 004f6e40
pub fn float_acos(e: &mut Engine, value: f32) -> f32 {
    let value = f64::from(f32::from_bits(x87_quiet_bits(value.to_bits())));
    let result = typed_call!(crt::FAMILY, 0x00ec_a190, crt::math_a::acos(e, value));
    native::to_float(result)
}

// Typed from 004f6e00
pub fn vector_angle(e: &mut Engine, x: f32, y: f32, z: f32) -> f32 {
    e.with_stack(VECTOR_SIZE, |e, point| {
        for (offset, value) in [(0, x), (SECOND_WORD, y), (POINT_SIZE, z)] {
            e.mem
                .set_u32(point.addr().wrapping_add(offset), value.to_bits());
        }
        let length = native::to_float(e.call(UNITIZE_GET_LENGTH, &args![point]).f64());
        let unit_z = f32::from_bits(e.mem.u32(point.addr().wrapping_add(POINT_SIZE)));
        let ratio = if native::float_precision() {
            unit_z / length
        } else {
            native::to_float(f64::from(unit_z) / f64::from(length))
        };
        typed_call!(FAMILY, 0x004f_6e40, float_acos(e, ratio))
    })
}

fn discard_region_pairs(e: &mut Engine) {
    for pair in 0..REGION_PAIR_COUNT {
        for offset in [0, SECOND_WORD] {
            let slot = REGION_PAIRS + pair * REGION_PAIR_SIZE + offset;
            let object = e.mem.u32(slot);
            if object != 0 {
                e.mem.set_u32(slot, 0);
                e.vcall(object, 0, &args![DELETE_FLAG]);
            }
        }
    }
}

// Typed from 004f6320
pub fn construct_region_list(e: &mut Engine, this: Ptr, owns: u8) -> Ptr {
    e.call(LIST_CONSTRUCT, &args![this.byte_add(LIST_HEAD)]);
    e.mem.set_u32(this.addr(), REGION_LIST_VTABLE);
    e.mem.set_u8(this.addr().wrapping_add(OWNS_ITEMS), owns);
    if owns != 0 {
        if e.global::<u32>(OWNING_REGION_LISTS) == 0 {
            discard_region_pairs(e);
        }
        let count = e.global::<u32>(OWNING_REGION_LISTS).wrapping_add(1);
        e.set_global(OWNING_REGION_LISTS, count);
    }
    this
}

// Typed from 004f6480
pub fn delete_region_list(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x004f_64b0, destruct_region_list(e, this));
    finish_delete(e, this, flags)
}

// Typed from 004f64b0
pub fn destruct_region_list(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), REGION_LIST_VTABLE);
    typed_call!(FAMILY, 0x004f_6640, clear_region_list(e, this));
    if e.mem.u8(this.addr().wrapping_add(OWNS_ITEMS)) != 0 {
        let count = e.global::<u32>(OWNING_REGION_LISTS).wrapping_sub(1);
        e.set_global(OWNING_REGION_LISTS, count);
        if count == 0 {
            discard_region_pairs(e);
        }
    }
    typed_call!(
        scene::FAMILY,
        0x0046_ffb0,
        scene::containers::list_destruct(e, this.byte_add(LIST_HEAD))
    );
}

// Typed from 004f6600
pub fn add_region(e: &mut Engine, this: Ptr, region: u32) -> bool {
    if region == 0 {
        return false;
    }
    e.with_stack(SECOND_WORD, |e, slot| {
        e.mem.set_u32(slot.addr(), region);
        let list = this.byte_add(LIST_HEAD);
        if !e.call(LIST_CONTAINS, &args![list, slot]).bool() {
            e.call(DATA_LIST_ADD, &args![list, slot]);
        }
    });
    true
}

// Typed from 004f6640
pub fn clear_region_list(e: &mut Engine, this: Ptr) {
    let head = this.addr().wrapping_add(LIST_HEAD);
    let mut region = node_item(e, head);
    while region != 0 {
        e.call(LIST_REMOVE_HEAD, &args![head]);
        if e.mem.u8(this.addr().wrapping_add(OWNS_ITEMS)) != 0 {
            e.vcall(region, REGION_DELETE_SLOT, &args![DELETE_FLAG]);
        }
        region = node_item(e, head);
    }
}

// Typed from 004f66c0
pub fn find_region(e: &mut Engine, this: Ptr, id: u32) -> u32 {
    let mut node = if this.is_null() {
        0
    } else {
        this.addr().wrapping_add(LIST_HEAD)
    };
    while node != 0 {
        if node_item(e, node) != 0 {
            let region = node_item(e, node);
            if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, region)) == id {
                return node_item(e, node);
            }
        }
        node = next_node(e, node);
    }
    0
}

// Typed from 004f6730
pub fn region_lists_match(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if this.is_null() || other.is_null() {
        return false;
    }
    let mut mine = this.addr().wrapping_add(LIST_HEAD);
    let mut theirs = other.addr().wrapping_add(LIST_HEAD);
    loop {
        if node_item(e, mine) != node_item(e, theirs) {
            return false;
        }
        mine = next_node(e, mine);
        theirs = next_node(e, theirs);
        if mine == 0 || theirs == 0 {
            return mine == theirs;
        }
    }
}

// Typed from 004f5f80
pub fn find_grass(e: &mut Engine, this: Ptr, first: u32, second: i32) -> u32 {
    let mut node = if this.is_null() {
        0
    } else {
        this.addr().wrapping_add(LIST_HEAD)
    };
    while node != 0 && node_item(e, node) != 0 {
        let item = node_item(e, node);
        let form = e.vcall(item, GET_OBJECT_SLOT, &args![]).u32();
        if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form)) == first {
            if second >= 0 && e.vcall(item, GET_PARENT_SLOT, &args![]).u32() != 0 {
                let parent = e.vcall(item, GET_PARENT_SLOT, &args![]).u32();
                let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, parent));
                if id == u32::from_ne_bytes(second.to_ne_bytes()) {
                    return item;
                }
            }
            if second < 0 && e.vcall(item, GET_PARENT_SLOT, &args![]).u32() == 0 {
                return item;
            }
        }
        node = next_node(e, node);
    }
    0
}

// Typed from 004f6060
pub fn copy_grass_list(e: &mut Engine, this: Ptr, target: Ptr) -> Ptr {
    let mut node = if this.is_null() {
        0
    } else {
        this.addr().wrapping_add(LIST_HEAD)
    };
    let target = if !target.is_null() {
        target
    } else {
        let block = allocate(e, GRASS_LIST_SIZE);
        if block.is_null() {
            block
        } else {
            let owns = e.mem.u8(this.addr().wrapping_add(OWNS_ITEMS));
            typed_call!(FAMILY, 0x004f_5db0, construct_grass_list(e, block, owns))
        }
    };
    while node != 0 && node_item(e, node) != 0 {
        if e.mem.u8(target.addr().wrapping_add(OWNS_ITEMS)) != 0 {
            let item = node_item(e, node);
            let copy = e.vcall(item, COPY_SLOT, &args![0u32]).u32();
            if !typed_call!(FAMILY, 0x004f_5e80, add_grass(e, target, copy)) && copy != 0 {
                e.vcall(copy, GRASS_DELETE_SLOT, &args![DELETE_FLAG]);
            }
        } else {
            let item = node_item(e, node);
            typed_call!(FAMILY, 0x004f_5e80, add_grass(e, target, item));
        }
        node = next_node(e, node);
    }
    target
}

// Typed from 004f6de0
pub fn data_ignored(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(IGNORE))
}

// Typed from 004f6f70
pub fn grass_has_list_form(e: &mut Engine, this: Ptr) -> bool {
    if e.mem.u32(this.addr().wrapping_add(OBJECT)) == 0 {
        return false;
    }
    let object = e.mem.u32(this.addr().wrapping_add(OBJECT));
    typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, object, 0, CAST_FORM, CAST_LIST_FORM, 0)
    ) != 0
}

// Typed from 004f14c0
pub fn save_data(e: &mut Engine, this: Ptr) {
    e.with_stack(HEADER_SIZE, |e, header| {
        typed_call!(
            crt::FAMILY,
            0x0040_3d30,
            crt::mem::memset_wrapper(e, header, 0, HEADER_SIZE)
        );
        let kind = e.vcall(this.addr(), DATA_TYPE_SLOT, &args![]).u32();
        e.mem.set_u32(header.addr(), kind);
        let over = typed_call!(
            crate::dispatch::FAMILY,
            0x004f_1540,
            crate::dispatch::refs::extra_kind(e, this)
        );
        e.mem.set_u8(header.addr().wrapping_add(OVERRIDE), over);
        let priority = e.call(HEADER_PRIORITY, &args![this]).u8();
        e.mem
            .set_u8(header.addr().wrapping_add(HEADER_PRIORITY_BYTE), priority);
        if super::tesform::is_big_endian(e) {
            e.call(SWAP_WORD, &args![header]);
        }
        typed_call!(
            FAMILY,
            0x0048_5990,
            super::tesform::add_chunk_data(e, DATA_CHUNK, header.addr(), HEADER_SIZE)
        );
        if super::tesform::is_big_endian(e) {
            e.call(SWAP_WORD, &args![header]);
        }
    });
}

// Typed from 004f29f0
pub fn save_landscape_data(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x004f_14c0, save_data(e, this));
    let texture = e.mem.u32(this.addr().wrapping_add(TEXTURE));
    e.call(SAVE_TEXTURE, &args![texture, ICON]);
}

// Typed from 004f3e40
pub fn save_map_data(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x004f_14c0, save_data(e, this));
    let name = this.byte_add(MAP_NAME);
    if e.call(STRING_LENGTH, &args![name]).u32() != 0 {
        let size = typed_call!(FAMILY, 0x004f_4280, string_size_with_nul(e, name));
        let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, name));
        typed_call!(
            FAMILY,
            0x0048_56f0,
            super::tesform::add_chunk_array(e, MAP_CHUNK, text, size)
        );
    }
}

// Typed from 004f51c0
pub fn save_weather_data(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x004f_14c0, save_data(e, this));
    e.call(
        SAVE_WEATHER,
        &args![this.byte_add(DATA_LIST), WEATHER_CHUNK],
    );
}

// Typed from 004f2a20
pub fn load_landscape_data(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    if file.is_null() {
        return false;
    }
    if e.call(GET_CHUNK, &args![file]).u32() == ICON {
        let texture = e.mem.u32(this.addr().wrapping_add(TEXTURE));
        e.call(LOAD_TEXTURE, &args![texture, file]);
    }
    true
}

// Typed from 004f2a70
pub fn get_canopy_texture(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    let texture = e.mem.u32(this.addr().wrapping_add(TEXTURE));
    let name = if texture == 0 {
        EMPTY_STRING
    } else {
        e.call(TEXTURE_NAME, &args![texture]).u32()
    };
    e.call(STRING_SET, &args![out, name, 0u32]).u32()
}

// Typed from 004f2ab0
pub fn set_canopy_texture(e: &mut Engine, this: Ptr, name: Ptr) -> bool {
    let texture = e.mem.u32(this.addr().wrapping_add(TEXTURE));
    if texture == 0 {
        return false;
    }
    if e.call(TEXTURE_HAS_NAME, &args![texture]).u32() != 0 {
        let new_text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, name));
        let texture = e.mem.u32(this.addr().wrapping_add(TEXTURE));
        let old_text = e.call(TEXTURE_NAME, &args![texture]).u32();
        if e.call(COMPARE_NO_CASE, &args![old_text, new_text]).u32() == 0 {
            return false;
        }
    }
    let new_text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, name));
    let texture = e.mem.u32(this.addr().wrapping_add(TEXTURE));
    e.call(SET_TEXTURE_NAME, &args![texture, new_text]);
    true
}

// Typed from 004f2eb0
pub fn validate_landscape_data(e: &mut Engine, this: Ptr) -> bool {
    let texture = e.mem.u32(this.addr().wrapping_add(TEXTURE));
    texture != 0 && e.call(TEXTURE_HAS_NAME, &args![texture]).u32() != 0
}

// Typed from 004f31b0
pub fn bump_pixel_revision(e: &mut Engine, this: Ptr) {
    let at = this.addr().wrapping_add(PIXEL_REVISION);
    e.mem.set_u32(at, e.mem.u32(at).wrapping_add(1));
}

// Typed from 004f31d0
pub fn construct_format_prefs(e: &mut Engine, this: Ptr) -> Ptr {
    for (offset, value) in [(0, 6), (SECOND_WORD, 3), (POINT_VALUE, 2)] {
        e.mem.set_u32(this.addr().wrapping_add(offset), value);
    }
    this
}

// Typed from 004f3200
pub fn set_base_clamp_mode(e: &mut Engine, this: Ptr, mode: u32) {
    let maps = this.addr().wrapping_add(TEXTURE_MAPS);
    e.with_stack(SECOND_WORD, |e, slot| {
        let entry = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, maps, 0u32)
        );
        let mut map = e.mem.u32(entry);
        e.mem.set_u32(slot.addr(), map);
        if map == 0 {
            let block = allocate(e, MAP_OBJECT_SIZE);
            map = if block.is_null() {
                0
            } else {
                e.call(CONSTRUCT_TEXTURE_MAP, &args![block]).u32()
            };
            e.mem.set_u32(slot.addr(), map);
            typed_call!(
                crate::process::FAMILY,
                0x0096_ae90,
                crate::process::array::set_element(e, Ptr::new(maps), 0, slot)
            );
        }
        let map = e.mem.u32(slot.addr());
        typed_call!(FAMILY, 0x004f_32b0, set_clamp_mode(e, Ptr::new(map), mode));
    });
}

// Typed from 004f32b0
pub fn set_clamp_mode(e: &mut Engine, this: Ptr, mode: u32) {
    typed_call!(
        FAMILY,
        0x004f_32e0,
        set_word_field(e, this, mode & WORD_MASK, CLAMP_MASK, CLAMP_SHIFT)
    );
}

// Typed from 004f3e90
pub fn load_map_data(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    if file.is_null() || e.call(GET_CHUNK, &args![file]).u32() != MAP_CHUNK {
        return false;
    }
    let size = e.call(CHUNK_SIZE, &args![file]).u32();
    e.with_stack(size, |e, buffer| {
        e.call(READ_CHUNK, &args![file, buffer, 0u32]);
        e.call(
            STRING_SET,
            &args![this.addr().wrapping_add(MAP_NAME), buffer, 0u32],
        );
    });
    true
}

// Typed from 004f4330
pub fn get_incidental_media(e: &mut Engine, this: Ptr) -> Ptr {
    let id = e.mem.u32(this.addr().wrapping_add(SOUND_MEDIA));
    Ptr::new(typed_call!(
        FAMILY,
        0x0048_39c0,
        super::tesform::form_by_id(e, id)
    ))
}

// Typed from 004f4350
pub fn set_incidental_media(e: &mut Engine, this: Ptr, media: Ptr) {
    let id = if media.is_null() {
        0
    } else {
        typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, media))
    };
    e.mem.set_u32(this.addr().wrapping_add(SOUND_MEDIA), id);
}

// Typed from 004f4390
pub fn delete_sound_data(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x004f_4520, destruct_sound_data(e, this));
    finish_delete(e, this, flags)
}

// Typed from 004f4480
pub fn copy_construct_sound_data(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x004f_1460, copy_construct_data(e, this, source));
    e.mem.set_u32(this.addr(), SOUND_VTABLE);
    typed_call!(
        FAMILY,
        0x004f_43c0,
        construct_sound_members(e, Ptr::new(this.addr().wrapping_add(SOUND_MEMBERS)))
    );
    let music = e.vcall(source.addr(), GET_MUSIC_SLOT, &args![]).ptr();
    typed_call!(FAMILY, 0x004f_4c40, set_music_type(e, this, music));
    let incidentals = e.mem.u32(source.addr().wrapping_add(SOUND_MEDIA));
    e.mem
        .set_u32(this.addr().wrapping_add(SOUND_MEDIA), incidentals);
    typed_call!(
        scene::FAMILY,
        0x0047_0470,
        scene::containers::list_clear(e, Ptr::new(this.addr().wrapping_add(SOUND_INCIDENTALS)))
    );
    this
}

// Typed from 004f4520
pub fn destruct_sound_data(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), SOUND_VTABLE);
    typed_call!(FAMILY, 0x004f_4bd0, clear_sounds(e, this));
    typed_call!(
        FAMILY,
        0x004f_4420,
        destruct_sound_members(e, Ptr::new(this.addr().wrapping_add(SOUND_MEMBERS)))
    );
    typed_call!(FAMILY, 0x004f_14a0, destruct_data(e, this));
}

// Typed from 004f4830
pub fn construct_sound(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), 0);
    e.mem
        .set_u32(this.addr().wrapping_add(SOUND_FLAGS), DEFAULT_SOUND_FLAGS);
    e.mem.set_u32(this.addr().wrapping_add(SOUND_CHANCE), 0);
    this
}

// Typed from 004f4bd0
pub fn clear_sounds(e: &mut Engine, this: Ptr) {
    let list = this
        .addr()
        .wrapping_add(SOUND_MEMBERS)
        .wrapping_add(SOUND_LIST);
    while list != 0 && node_item(e, list) != 0 {
        let sound = node_item(e, list);
        e.call(LIST_REMOVE_HEAD, &args![list]);
        finish_delete(e, Ptr::new(sound), DELETE_FLAG);
    }
    typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list));
}

// Typed from 004f4c40
pub fn set_music_type(e: &mut Engine, this: Ptr, music: Ptr) -> bool {
    let at = this.addr().wrapping_add(SOUND_MUSIC);
    if music.is_null() || e.mem.u32(at) == music.addr() {
        return false;
    }
    e.mem.set_u32(at, music.addr());
    true
}

// Typed from 004f4c70
pub fn copy_sound_data(e: &mut Engine, this: Ptr) -> Ptr {
    let block = allocate(e, SOUND_DATA_SIZE);
    if block.is_null() {
        Ptr::NULL
    } else {
        typed_call!(
            FAMILY,
            0x004f_4480,
            copy_construct_sound_data(e, block, this)
        )
    }
}

// Typed from 004f4f70
pub fn validate_sound_data(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr().wrapping_add(SOUND_MUSIC)) == 0
}

// Typed from 004f5570
pub fn validate_weather_data(e: &mut Engine, this: Ptr) -> u32 {
    let empty = typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, this.addr().wrapping_add(DATA_LIST))
    );
    u32::from(!empty)
}

// Typed from 004f52e0
pub fn blend_weather_copy(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let copy = e.vcall(this.addr(), COPY_SLOT, &args![]).u32();
    e.vcall(copy, BLEND_SLOT, &args![other, BLEND_WEATHER]);
    Ptr::new(copy)
}

// Typed from 004f1f70
pub fn copy_construct_imposter_data(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x004f_1460, copy_construct_data(e, this, source));
    e.mem.set_u32(this.addr(), IMPOSTER_VTABLE);
    let list = this.addr().wrapping_add(DATA_LIST);
    e.call(LIST_CONSTRUCT, &args![list]);
    let list = typed_call!(
        extra_data::FAMILY,
        0x0041_3f40,
        extra_data::records::plane_center(e, this.addr())
    );
    typed_call!(
        scene::FAMILY,
        0x0047_0470,
        scene::containers::list_clear(e, Ptr::new(list))
    );
    if e.vcall(source.addr(), DATA_TYPE_SLOT, &args![]).u32() == IMPOSTER_ID {
        let mut node = typed_call!(
            extra_data::FAMILY,
            0x0041_3f40,
            extra_data::records::plane_center(e, source.addr())
        );
        while node != 0 {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            e.call(
                GRASS_LIST_ADD,
                &args![this.addr().wrapping_add(DATA_LIST), item],
            );
            node = next_node(e, node);
        }
    }
    this
}

// Typed from 004f23d0
pub fn copy_imposter_data(e: &mut Engine, this: Ptr) -> Ptr {
    let block = allocate(e, IMPOSTER_SIZE);
    if block.is_null() {
        Ptr::NULL
    } else {
        typed_call!(
            FAMILY,
            0x004f_1f70,
            copy_construct_imposter_data(e, block, this)
        )
    }
}

// Typed from 004f2450
pub fn blend_imposter_data(e: &mut Engine, _this: Ptr, source: Ptr, _enabled: u32) {
    if !source.is_null() {
        e.vcall(source.addr(), DATA_TYPE_SLOT, &args![]);
    }
}

// Typed from 004f32e0
pub fn set_word_field(e: &mut Engine, this: Ptr, value: u32, mask: u32, shift: u32) {
    let at = this.addr().wrapping_add(FIELD_WORD);
    let kept = u32::from(e.mem.u16(at)) & !(mask & WORD_MASK);
    let field = (value & WORD_MASK) << (shift & SHIFT_MASK);
    let [low, high, ..] = (kept | field).to_le_bytes();
    e.mem.set_u16(at, u16::from_le_bytes([low, high]));
}

// Typed from 004f3310
pub fn clear_masks(e: &mut Engine) {
    for address in [FULL_MASK, OTHER_MASK] {
        typed_call!(
            scene::FAMILY,
            0x0066_b0d0,
            scene::helpers::pointer_assign(e, Ptr::new(address), Ptr::NULL)
        );
    }
}

// Typed from 004f3330
pub fn construct_data_list(e: &mut Engine, this: Ptr, owns: u32) -> Ptr {
    e.call(LIST_CONSTRUCT, &args![this]);
    e.mem.set_u8(
        this.addr().wrapping_add(DATA_LIST_OWNS),
        owns.to_le_bytes()[0],
    );
    this
}

// Typed from 004f3360
pub fn destruct_data_list(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x004f_3400, clear_data_list(e, this));
    typed_call!(
        scene::FAMILY,
        0x0046_ffb0,
        scene::containers::list_destruct(e, this)
    );
}

// Typed from 004f33c0
pub fn add_data(e: &mut Engine, this: Ptr, data: u32) -> bool {
    if data == 0 {
        return false;
    }
    let kind = e.vcall(data, DATA_TYPE_SLOT, &args![]).u32();
    if typed_call!(FAMILY, 0x004f_35b0, find_data(e, this, kind)) != 0 {
        return false;
    }
    e.with_stack(SECOND_WORD, |e, slot| {
        e.mem.set_u32(slot.addr(), data);
        e.call(DATA_LIST_ADD, &args![this, slot]);
    });
    true
}

// Typed from 004f3400
pub fn clear_data_list(e: &mut Engine, this: Ptr) {
    while e.call(LIST_COUNT, &args![this]).u32() != 0 {
        let item = node_item(e, this.addr());
        e.call(LIST_REMOVE_HEAD, &args![this]);
        if e.mem.u8(this.addr().wrapping_add(DATA_LIST_OWNS)) != 0 && item != 0 {
            e.vcall(item, 0, &args![DELETE_FLAG]);
        }
    }
}

// Typed from 004f3470
pub fn copy_data_list(e: &mut Engine, this: Ptr, target: u32) -> u32 {
    let target = if target != 0 {
        target
    } else {
        let block = allocate(e, DATA_LIST_SIZE);
        if block.is_null() {
            0
        } else {
            let owns = u32::from(e.mem.u8(this.addr().wrapping_add(DATA_LIST_OWNS)));
            typed_call!(FAMILY, 0x004f_3330, construct_data_list(e, block, owns)).addr()
        }
    };
    let mut node = this.addr();
    while node != 0 {
        if e.mem.u8(target.wrapping_add(DATA_LIST_OWNS)) != 0 {
            let item = node_item(e, node);
            let copy = e.vcall(item, COPY_SLOT, &args![]).u32();
            if !typed_call!(FAMILY, 0x004f_33c0, add_data(e, Ptr::new(target), copy)) && copy != 0 {
                e.vcall(copy, 0, &args![DELETE_FLAG]);
            }
        } else {
            let item = node_item(e, node);
            typed_call!(FAMILY, 0x004f_33c0, add_data(e, Ptr::new(target), item));
        }
        node = next_node(e, node);
    }
    target
}

// Typed from 004f35b0
pub fn find_data(e: &mut Engine, this: Ptr, kind: u32) -> u32 {
    let mut node = this.addr();
    while node != 0 {
        let item = node_item(e, node);
        if item != 0 && e.vcall(item, DATA_TYPE_SLOT, &args![]).u32() == kind {
            return item;
        }
        node = next_node(e, node);
    }
    0
}

// Typed from 004f5e80
pub fn add_grass(e: &mut Engine, this: Ptr, item: u32) -> bool {
    if item == 0 {
        return false;
    }
    let held = e.with_stack(SECOND_WORD, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        e.call(
            LIST_CONTAINS,
            &args![this.addr().wrapping_add(LIST_HEAD), slot],
        )
        .bool()
    });
    if held {
        return false;
    }
    typed_call!(FAMILY, 0x004f_5ec0, append_grass(e, this, item));
    true
}

// Typed from 004f5ec0
pub fn append_grass(e: &mut Engine, this: Ptr, item: u32) {
    e.with_stack(SECOND_WORD, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        e.call(
            GRASS_LIST_ADD,
            &args![this.addr().wrapping_add(LIST_HEAD), slot],
        );
    });
    let at = this.addr().wrapping_add(LIST_VALUE);
    e.mem.set_u32(at, e.mem.u32(at).wrapping_add(1));
}

// Typed from 004f5ef0
pub fn clear_grass_list(e: &mut Engine, this: Ptr) {
    let list = this.addr().wrapping_add(LIST_HEAD);
    let mut item = node_item(e, list);
    while item != 0 {
        e.call(LIST_REMOVE_HEAD, &args![list]);
        if e.mem.u8(this.addr().wrapping_add(OWNS_ITEMS)) != 0 {
            e.vcall(item, GRASS_DELETE_SLOT, &args![DELETE_FLAG]);
        }
        item = node_item(e, list);
    }
    e.mem.set_u32(this.addr().wrapping_add(LIST_VALUE), 0);
}

// Typed from 004f5e20
pub fn destruct_grass_list(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), GRASS_LIST_VTABLE);
    typed_call!(FAMILY, 0x004f_5ef0, clear_grass_list(e, this));
    typed_call!(
        scene::FAMILY,
        0x0046_ffb0,
        scene::containers::list_destruct(e, Ptr::new(this.addr().wrapping_add(LIST_HEAD)))
    );
}

// Typed from 004f5df0
pub fn delete_grass_list(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x004f_5e20, destruct_grass_list(e, this));
    finish_delete(e, this, flags)
}

// Typed from 004f5600
pub fn construct_object_base(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), OBJECT_BASE_VTABLE);
    this
}

// Typed from 004f5590
pub fn construct_grass_object(e: &mut Engine, this: Ptr, object: u32, parent: u32) -> Ptr {
    typed_call!(FAMILY, 0x004f_5600, construct_object_base(e, this));
    e.mem.set_u32(this.addr(), GRASS_OBJECT_VTABLE);
    e.mem.set_u32(this.addr().wrapping_add(OBJECT), object);
    e.mem.set_u32(this.addr().wrapping_add(PARENT), parent);
    this
}

// Typed from 004f5920
pub fn destruct_grass_object(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), GRASS_OBJECT_VTABLE);
}

// Typed from 004f55d0
pub fn delete_grass_object(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x004f_5920, destruct_grass_object(e, this));
    finish_delete(e, this, flags)
}

// Typed from 004f5940
pub fn copy_grass_object(e: &mut Engine, this: Ptr, target: Ptr) -> Ptr {
    if !target.is_null() {
        return target;
    }
    let block = allocate(e, GRASS_OBJECT_SIZE);
    if block.is_null() {
        return Ptr::NULL;
    }
    let parent = e.vcall(this.addr(), GET_PARENT_SLOT, &args![]).u32();
    let object = e.vcall(this.addr(), GET_OBJECT_SLOT, &args![]).u32();
    typed_call!(
        FAMILY,
        0x004f_5590,
        construct_grass_object(e, block, object, parent)
    )
}

// Typed from 004f42a0
pub fn construct_sound_data(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x004f_1400, construct_data(e, this));
    e.mem.set_u32(this.addr(), SOUND_VTABLE);
    typed_call!(
        FAMILY,
        0x004f_43c0,
        construct_sound_members(e, Ptr::new(this.addr().wrapping_add(SOUND_MEMBERS)))
    );
    e.mem.set_u32(this.addr().wrapping_add(SOUND_MUSIC), 0);
    e.mem.set_u32(this.addr().wrapping_add(SOUND_MEDIA), 0);
    typed_call!(
        scene::FAMILY,
        0x0047_0470,
        scene::containers::list_clear(e, Ptr::new(this.addr().wrapping_add(SOUND_INCIDENTALS)))
    );
    this
}

// Typed from 004f4280
pub fn string_size_with_nul(e: &mut Engine, this: Ptr) -> u32 {
    e.call(STRING_LENGTH, &args![this]).u32().wrapping_add(1)
}

fn finish_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    if flags & DELETE_FLAG != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

fn allocate(e: &mut Engine, size: u32) -> Ptr {
    typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, size))
}

fn new_texture(e: &mut Engine) -> u32 {
    let block = allocate(e, TEXTURE_SIZE);
    if block.is_null() {
        0
    } else {
        e.call(TEXTURE_CONSTRUCT, &args![block]).u32()
    }
}

// Typed from 004f1400
pub fn construct_data(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), DATA_VTABLE);
    e.mem.set_u8(this.addr().wrapping_add(OVERRIDE), 0);
    e.mem
        .set_u8(this.addr().wrapping_add(PRIORITY), DEFAULT_PRIORITY);
    e.mem.set_u8(this.addr().wrapping_add(IGNORE), 0);
    this
}

// Typed from 004f1460
pub fn copy_construct_data(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), DATA_VTABLE);
    for offset in [OVERRIDE, PRIORITY, IGNORE] {
        let byte = e.mem.u8(source.addr().wrapping_add(offset));
        e.mem.set_u8(this.addr().wrapping_add(offset), byte);
    }
    this
}

// Typed from 004f14a0
pub fn destruct_data(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), DATA_VTABLE);
}

// Typed from 004f1430
pub fn delete_data(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x004f_14a0, destruct_data(e, this));
    finish_delete(e, this, flags)
}

// Typed from 004f15c0
pub fn set_priority(e: &mut Engine, this: Ptr, value: u8) -> bool {
    if value > MAX_PRIORITY {
        return false;
    }
    e.mem.set_u8(this.addr().wrapping_add(PRIORITY), value);
    true
}

// Typed from 004f1560
/// The header's +5 byte feeds the priority setter, as in the executable.
pub fn load_data(e: &mut Engine, this: Ptr, source: Ptr) -> bool {
    if source.is_null() {
        return false;
    }
    let over = e.mem.u8(source.addr().wrapping_add(OVERRIDE));
    e.call(SET_OVERRIDE, &args![this, u32::from(over)]);
    let priority = e.mem.u8(source.addr().wrapping_add(IGNORE));
    typed_call!(FAMILY, 0x004f_15c0, set_priority(e, this, priority));
    true
}

// Typed from 004f5db0
pub fn construct_grass_list(e: &mut Engine, this: Ptr, owns_items: u8) -> Ptr {
    e.call(LIST_CONSTRUCT, &args![this.addr().wrapping_add(LIST_HEAD)]);
    e.mem.set_u32(this.addr(), GRASS_LIST_VTABLE);
    e.mem
        .set_u8(this.addr().wrapping_add(OWNS_ITEMS), owns_items);
    e.mem.set_u32(this.addr().wrapping_add(LIST_VALUE), 0);
    this
}

// Typed from 004f15f0
pub fn construct_grass_data(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x004f_1400, construct_data(e, this));
    e.mem.set_u32(this.addr(), GRASS_VTABLE);
    let block = allocate(e, GRASS_LIST_SIZE);
    let block = block.addr();
    let list = if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x004f_5db0,
            construct_grass_list(e, Ptr::new(block), 1)
        )
        .addr()
    };
    e.mem.set_u32(this.addr().wrapping_add(DATA_LIST), list);
    this
}

// Typed from 004f1ed0
pub fn construct_imposter_data(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x004f_1400, construct_data(e, this));
    e.mem.set_u32(this.addr(), IMPOSTER_VTABLE);
    e.call(LIST_CONSTRUCT, &args![this.addr().wrapping_add(DATA_LIST)]);
    this
}

// Typed from 004f5040
pub fn construct_weather_data(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x004f_1400, construct_data(e, this));
    e.mem.set_u32(this.addr(), WEATHER_VTABLE);
    e.call(
        WEATHER_LIST_CONSTRUCT,
        &args![this.addr().wrapping_add(DATA_LIST)],
    );
    this
}

// Typed from 004f1690
pub fn delete_grass_data(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x004f_1730, destruct_grass_data(e, this));
    finish_delete(e, this, flags)
}

// Typed from 004f1730
pub fn destruct_grass_data(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), GRASS_VTABLE);
    let list = e.mem.u32(this.addr().wrapping_add(DATA_LIST));
    if list != 0 {
        e.vcall(list, 0, &args![DELETE_FLAG]);
    }
    typed_call!(FAMILY, 0x004f_14a0, destruct_data(e, this));
}

// Typed from 004f1f40
pub fn delete_imposter_data(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x004f_2040, destruct_imposter_data(e, this));
    finish_delete(e, this, flags)
}

// Typed from 004f2040
pub fn destruct_imposter_data(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), IMPOSTER_VTABLE);
    typed_call!(FAMILY, 0x004f_2370, clear_imposters(e, this));
    typed_call!(
        scene::FAMILY,
        0x0046_ffb0,
        scene::containers::list_destruct(e, Ptr::new(this.addr().wrapping_add(DATA_LIST)))
    );
    typed_call!(FAMILY, 0x004f_14a0, destruct_data(e, this));
}

// Typed from 004f2370
pub fn clear_imposters(e: &mut Engine, this: Ptr) -> bool {
    let list = typed_call!(
        extra_data::FAMILY,
        0x0041_3f40,
        extra_data::records::plane_center(e, this.addr())
    );
    typed_call!(
        scene::FAMILY,
        0x0047_0470,
        scene::containers::list_clear(e, Ptr::new(list))
    );
    true
}

// Typed from 004f2790
pub fn construct_landscape_data(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x004f_1400, construct_data(e, this));
    e.mem.set_u32(this.addr(), LANDSCAPE_VTABLE);
    let texture = new_texture(e);
    e.mem.set_u32(this.addr().wrapping_add(TEXTURE), texture);
    e.call(SET_TEXTURE_NAME, &args![texture, CANOPY_SHADOW_PATH]);
    this
}

// Typed from 004f2840
pub fn delete_landscape_data(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x004f_2930, destruct_landscape_data(e, this));
    finish_delete(e, this, flags)
}

// Typed from 004f2870
pub fn copy_construct_landscape_data(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x004f_1460, copy_construct_data(e, this, source));
    e.mem.set_u32(this.addr(), LANDSCAPE_VTABLE);
    let texture = new_texture(e);
    e.mem.set_u32(this.addr().wrapping_add(TEXTURE), texture);
    let source_texture = e.mem.u32(source.addr().wrapping_add(TEXTURE));
    let name = e.call(TEXTURE_NAME, &args![source_texture]).u32();
    let texture = e.mem.u32(this.addr().wrapping_add(TEXTURE));
    e.call(SET_TEXTURE_NAME, &args![texture, name]);
    this
}

// Typed from 004f2930
pub fn destruct_landscape_data(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), LANDSCAPE_VTABLE);
    let texture = e.mem.u32(this.addr().wrapping_add(TEXTURE));
    if texture != 0 {
        typed_call!(
            FAMILY,
            0x004f_29c0,
            delete_texture(e, Ptr::new(texture), DELETE_FLAG)
        );
    }
    typed_call!(FAMILY, 0x004f_14a0, destruct_data(e, this));
}

// Typed from 004f29c0
pub fn delete_texture(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(TEXTURE_DESTRUCT, &args![this]);
    finish_delete(e, this, flags)
}

// Typed from 004f2b10
pub fn copy_landscape_data(e: &mut Engine, this: Ptr) -> Ptr {
    let block = allocate(e, LANDSCAPE_SIZE);
    if block.is_null() {
        Ptr::NULL
    } else {
        typed_call!(
            FAMILY,
            0x004f_2870,
            copy_construct_landscape_data(e, block, this)
        )
    }
}

// Typed from 004f3ca0
pub fn construct_map_data(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x004f_1400, construct_data(e, this));
    e.mem.set_u32(this.addr(), MAP_VTABLE);
    e.call(STRING_CONSTRUCT, &args![this.addr().wrapping_add(MAP_NAME)]);
    e.call(
        STRING_SET,
        &args![
            this.addr().wrapping_add(MAP_NAME),
            DEFAULT_REGION_NAME,
            0u32
        ],
    );
    this
}

// Typed from 004f3d20
pub fn delete_map_data(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x004f_3de0, destruct_map_data(e, this));
    finish_delete(e, this, flags)
}

// Typed from 004f3d50
pub fn copy_construct_map_data(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x004f_1460, copy_construct_data(e, this, source));
    e.mem.set_u32(this.addr(), MAP_VTABLE);
    e.call(STRING_CONSTRUCT, &args![this.addr().wrapping_add(MAP_NAME)]);
    let name = e.vcall(source.addr(), GET_MAP_NAME_SLOT, &args![]).u32();
    typed_call!(FAMILY, 0x004f_3f40, set_map_name(e, this, name));
    this
}

// Typed from 004f3de0
pub fn destruct_map_data(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), MAP_VTABLE);
    e.call(STRING_DESTRUCT, &args![this.addr().wrapping_add(MAP_NAME)]);
    typed_call!(FAMILY, 0x004f_14a0, destruct_data(e, this));
}

// Typed from 004f3f10
pub fn get_map_name(e: &mut Engine, this: Ptr, out: Ptr) {
    let chars = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr().wrapping_add(MAP_NAME))
    );
    e.call(STRING_SET, &args![out, chars, 0u32]);
}

// Typed from 004f3f40
pub fn set_map_name(e: &mut Engine, this: Ptr, name: u32) -> bool {
    let map_name = this.addr().wrapping_add(MAP_NAME);
    if typed_call!(
        magic::FAMILY,
        0x0040_8a80,
        magic::effect_setting::str_cmp(e, Ptr::new(map_name), Ptr::new(name), IGNORE_CASE)
    ) == 0
    {
        return false;
    }
    e.call(STRING_SET, &args![map_name, name, 0u32]);
    true
}

// Typed from 004f3f80
pub fn copy_map_data(e: &mut Engine, this: Ptr) -> Ptr {
    let block = allocate(e, MAP_SIZE);
    if block.is_null() {
        Ptr::NULL
    } else {
        typed_call!(FAMILY, 0x004f_3d50, copy_construct_map_data(e, block, this))
    }
}

// Typed from 004f43c0
pub fn construct_sound_members(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(LIST_CONSTRUCT, &args![this.addr().wrapping_add(SOUND_LIST)]);
    e.call(
        LIST_CONSTRUCT,
        &args![this.addr().wrapping_add(INCIDENTAL_SOUND_LIST)],
    );
    this
}

// Typed from 004f4420
pub fn destruct_sound_members(e: &mut Engine, this: Ptr) {
    for offset in [INCIDENTAL_SOUND_LIST, SOUND_LIST] {
        typed_call!(
            scene::FAMILY,
            0x0046_ffb0,
            scene::containers::list_destruct(e, Ptr::new(this.addr().wrapping_add(offset)))
        );
    }
}

// Typed from 004f50b0
pub fn delete_weather_data(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x004f_50e0, destruct_weather_data(e, this));
    finish_delete(e, this, flags)
}

// Typed from 004f50e0
pub fn destruct_weather_data(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), WEATHER_VTABLE);
    e.call(
        WEATHER_LIST_DESTRUCT,
        &args![this.addr().wrapping_add(DATA_LIST)],
    );
    typed_call!(FAMILY, 0x004f_14a0, destruct_data(e, this));
}

// Typed from 004f5140
pub fn copy_construct_weather_data(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x004f_1460, copy_construct_data(e, this, source));
    e.mem.set_u32(this.addr(), WEATHER_VTABLE);
    let list = this.addr().wrapping_add(DATA_LIST);
    e.call(WEATHER_LIST_CONSTRUCT, &args![list]);
    e.call(
        WEATHER_LIST_MERGE,
        &args![list, source.addr().wrapping_add(DATA_LIST), 0u32],
    );
    this
}

// Typed from 004f5260
pub fn copy_weather_data(e: &mut Engine, this: Ptr) -> Ptr {
    let block = allocate(e, WEATHER_SIZE);
    if block.is_null() {
        Ptr::NULL
    } else {
        typed_call!(
            FAMILY,
            0x004f_5140,
            copy_construct_weather_data(e, block, this)
        )
    }
}

// Typed from 004f3660
pub fn construct_manager(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), MANAGER_VTABLE);
    e.mem
        .set_u32(this.addr().wrapping_add(LAST_LOADED_REGION), 0);
    this
}

// Typed from 004f3610
/// The executable rechecks the same node; the item may change during its virtual call.
pub fn test_node(e: &mut Engine, node: u32) -> bool {
    loop {
        if node == 0 {
            return true;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 {
            return true;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        if !e.vcall(item, ITEM_TEST_SLOT, &args![]).bool() {
            return false;
        }
    }
}

fn data_of_type(e: &mut Engine, data: Ptr, kind: u32) -> u32 {
    if !data.is_null() && e.vcall(data.addr(), DATA_TYPE_SLOT, &args![]).u32() == kind {
        data.addr()
    } else {
        0
    }
}

// Typed from 004f38b0
pub fn as_objects(e: &mut Engine, _this: Ptr, data: Ptr) -> u32 {
    data_of_type(e, data, 2)
}

// Typed from 004f38e0
pub fn as_weather(e: &mut Engine, _this: Ptr, data: Ptr) -> u32 {
    data_of_type(e, data, 3)
}

// Typed from 004f3910
pub fn as_map(e: &mut Engine, _this: Ptr, data: Ptr) -> u32 {
    data_of_type(e, data, 4)
}

// Typed from 004f3940
pub fn as_landscape(e: &mut Engine, _this: Ptr, data: Ptr) -> u32 {
    data_of_type(e, data, 5)
}

// Typed from 004f3970
pub fn as_grass(e: &mut Engine, _this: Ptr, data: Ptr) -> u32 {
    data_of_type(e, data, 6)
}

// Typed from 004f39a0
pub fn as_sound(e: &mut Engine, _this: Ptr, data: Ptr) -> u32 {
    data_of_type(e, data, 7)
}

// Typed from 004f39d0
pub fn as_imposter(e: &mut Engine, _this: Ptr, data: Ptr) -> u32 {
    data_of_type(e, data, 8)
}

// Typed from 004f5d90
/// Shared setter for a region point's y and the weight form component's weight.
pub fn set_second_float(e: &mut Engine, this: Ptr, value: f32) {
    e.mem.set_u32(
        this.addr().wrapping_add(SECOND_WORD),
        x87_quiet_bits(value.to_bits()),
    );
}

// Typed from 004f6fc0
pub fn construct_point(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, this));
    e.call(SET_X, &args![this, 0u32]);
    typed_call!(FAMILY, 0x004f_5d90, set_second_float(e, this, 0.0));
    this
}

// Typed from 004f7000
pub fn copy_construct_point(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, this));
    let x = e.mem.u32(source.addr());
    let y = e.mem.u32(source.addr().wrapping_add(SECOND_WORD));
    e.mem.set_u32(this.addr(), x);
    e.mem.set_u32(this.addr().wrapping_add(SECOND_WORD), y);
    this
}

// Typed from 004f7030
/// Unlike the raw copy constructor, this goes through the float setters.
pub fn construct_point_from_floats(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, this));
    let x = x87_quiet_bits(e.mem.u32(source.addr()));
    e.call(SET_X, &args![this, x]);
    let y = x87_quiet_bits(e.mem.u32(source.addr().wrapping_add(SECOND_WORD)));
    typed_call!(
        FAMILY,
        0x004f_5d90,
        set_second_float(e, this, f32::from_bits(y))
    );
    this
}

// Typed from 004f7070
pub fn construct_point_at(e: &mut Engine, this: Ptr, x: f32, y: f32) -> Ptr {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, this));
    e.call(SET_X, &args![this, x87_quiet_bits(x.to_bits())]);
    let y = f32::from_bits(x87_quiet_bits(y.to_bits()));
    typed_call!(FAMILY, 0x004f_5d90, set_second_float(e, this, y));
    this
}

fn point_coordinate(e: &mut Engine, point: Ptr, second: bool) -> u32 {
    let value = if second {
        typed_call!(
            pathing::FAMILY,
            0x006b_9130,
            pathing::search::second_float(e, point.cast())
        )
    } else {
        typed_call!(
            pathing::FAMILY,
            0x006a_7f50,
            pathing::search::first_float(e, point.cast())
        )
    };
    x87_store32(value)
}

// Typed from 004f70b0
pub fn points_match(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    for second in [false, true] {
        let tolerance = x87_quiet_bits(e.global::<u32>(TOLERANCE));
        let theirs = point_coordinate(e, other, second);
        let mine = point_coordinate(e, this, second);
        if !e.call(NEAR_EQUAL, &args![mine, theirs, tolerance]).bool() {
            return false;
        }
    }
    true
}

// Typed from 004f7620
pub fn point_and_value_match(e: &mut Engine, this: Ptr, other: Ptr, value: f32) -> bool {
    if other.is_null() {
        return false;
    }
    let tolerance = x87_quiet_bits(e.global::<u32>(TOLERANCE));
    let own = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(POINT_VALUE)));
    let value = x87_quiet_bits(value.to_bits());
    e.call(NEAR_EQUAL, &args![value, own, tolerance]).bool()
        && typed_call!(FAMILY, 0x004f_70b0, points_match(e, other, this))
}
