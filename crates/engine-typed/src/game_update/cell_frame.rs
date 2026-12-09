//! The cells' per-frame update of their 3D and the references' animation step: see the family's
//! documentation ([`super`]) for what is done in place and what stays by address.
//!
//! - The cell's per-frame update of its 3D (`00551890`), which the grid's managed-node step runs
//!   for every loaded cell every frame: the interior's water, its node (child 4 of the cell's 3D),
//!   the fade in of its distant references (`005495a0`, `00557d10`, `00557aa0`), the terrain's high
//!   detail (`00586170`, `00586390`, `00929260`), then the animated
//!   references' nodes and the emittance colours of its loaded data (`005725f0`, `00569580`,
//!   `004bc2e0`, `004bc2c0`, the sky's instance `0046dd00`), each node updated and queued
//!   (`0087aad0`, `0087abb0`, `005524f0`); the cell's Havok world (`004543c0`).
//! - The references' animation step (`00567050`), which `TES::RunAnimations`' cell pass runs for
//!   every reference in the loaded cells every frame: a light's step, the finished sequences of
//!   its 3D's controller manager (`00495d20`, `005672c0`, `0047b220`, `00578a30`, `0047aa40`,
//!   `0047aa60`), or the animation's update.
//!
//! **Floats.** The exe hands the time to the update data through the x87 (`FLD` / `FSTP`), so a
//! signalling NaN arrives quiet; the fade limit is an x87 product and the fade step an x87 sum at
//! the thread's precision, each stored as a float; a colour channel is the byte times the factor
//! (`FILD` / `FMUL`), times the light's channel for the light map (a second `FMUL`), each step
//! rounded at the thread's precision and stored as a float; the sky's value is its float times the
//! setting's (an x87 product); the animation's time is the frame's seconds, or the VATS target
//! multiplier times them (an x87 product stored as a float).

use super::{
    form_type, frame, node_is_end, node_item, node_next, readers, ref_3d, CELL_LOADED_DATA,
    CELL_STATE, FAMILY, REFERENCE_EXTRA_LIST,
};
use crate::{
    ai, animation, cell_refs, dispatch, draw, extra_data, forms, multibound, pathing, scene,
};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul, x87_quiet, x87_quiet_bits, x87_store32,
};
use engine_core::{args, typed_call, Engine};

/// xNVSE's `OnCellRefsLoaded` replaces the cell update's first call (`0x005518A5`): its seam.
const SITE_CELL_REFS_LOADED: u32 = 0x0055_18a5;
/// The cell's fields: its distant references' counts (+0xa8, +0xaa, signed shorts), the fade's
/// percent (+0xc8) and bytes (fading to high detail +0xce, to low detail +0xcf, high detail shown
/// +0xd0, terrain to update +0xd2), its interior data (+0x28).
const CELL_DISTANT_REFS: u32 = 0xa8;
const CELL_DISTANT_LOADED: u32 = 0xaa;
const CELL_FADE_PERCENT: u32 = 0xc8;
const CELL_FADING_HIGH: u32 = 0xce;
const CELL_FADING_LOW: u32 = 0xcf;
const CELL_HIGH_DETAIL: u32 = 0xd0;
const CELL_UPDATE_TERRAIN: u32 = 0xd2;
const CELL_INTERIOR_DATA: u32 = 0x28;
/// The cell's node, child 4 of its 3D (`005497a0`): by address.
const CELL_CHILD_4: u32 = 0x0054_97a0;
/// The exterior world's pointer (`TESObjectCELL::spExteriorWorld`, read through `00559450` by
/// `00451010`).
const EXTERIOR_WORLD: u32 = 0x011c_a0d8;
/// The slots the update calls: the water's 0xc4, a node's `Update(data, 0)` 0xa8, a form's
/// emittance colour 0xc0.
const SLOT_WATER: u32 = 0xc4;
const SLOT_NODE_UPDATE: u32 = 0xa8;
const SLOT_EMITTANCE_COLOR: u32 = 0xc0;
/// The pass count setting the queueing tests (`011c3ea4`: its value at +4, `0043d4d0` in place).
const PASS_COUNT_SETTING: u32 = 0x011c_3ea4;
/// The fade's two factors (their product is the limit) and the frame timer (its seconds at +0xc,
/// `0084d030` in place).
const FADE_FACTOR: u32 = 0x0118_b698;
const FADE_START: u32 = 0x0118_b694;
const FRAME_TIMER: u32 = 0x011f_6394;
const FRAME_SECONDS: u32 = 0xc;
/// The update data (12 bytes; its bytes +6, +7 and +8 ask for the follow-ups) in a 16-byte frame,
/// as the translation keeps it.
const UPDATE_FRAME: u32 = 0x10;
const DATA_QUEUE_PENDING: u32 = 6;
const DATA_QUEUE_SECOND: u32 = 7;
const DATA_LIGHTING: u32 = 8;
/// The loaded data's three maps: the animated references (+0xc), the emittance sources (+0x1c),
/// the emittance lights (+0x2c); its list of large animated references (+4).
const ANIMATED_MAP: u32 = 0xc;
const SOURCE_MAP: u32 = 0x1c;
const LIGHT_MAP: u32 = 0x2c;
const LARGE_LIST: u32 = 4;
/// The map's step (`NiTMap::GetNext`, `thiscall(map, &position, &key, &value)`, by address).
const MAP_NEXT: u32 = 0x006b_7f20;
/// The base form type whose node the frustum test (`004b5fc0`) may leave out (0x25), with the word
/// at `011d5c44` (`00552380`, in place).
const FORM_TYPE_TESTED: u32 = 0x25;
const FRUSTUM_WORD: u32 = 0x011d_5c44;
/// The emittance kinds: a light (0x1e, its packed colour at +0xa4, `005e3fc0` in place) and a
/// region or weather (0x37, its texture at +0x24, `0059bb30` in place).
const KIND_LIGHT: u32 = 0x1e;
const KIND_SKY_LIT: u32 = 0x37;
const PACKED_COLOR: u32 = 0xa4;
const SKY_TEXTURE: u32 = 0x24;
/// A colour byte's factor (`1/255`) and the light's default colour (three words).
const COLOR_BYTE_FACTOR: u32 = 0x0102_f0e4;
const DEFAULT_LIGHT_COLOR: u32 = 0x011a_9b7c;
/// The player (its emittance source at +0x760, `005454d0` in place).
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_EMITTANCE: u32 = 0x760;
/// The form looked up when a sky-lit form has no texture, and the cast the exe gives it
/// (`__RTDynamicCast(form, 0, TESForm, the texture's class, 0)`).
const DEFAULT_TEXTURE_FORM: u32 = 0x15e;
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const RTTI_TES_FORM: u32 = 0x0118_3028;
const RTTI_TEXTURE: u32 = 0x0118_629c;
/// The sky's light calls (`thiscall`, by address): the block `(sky, block, texture, 1.0, &a, &b)`,
/// the second `(sky, block, texture, 0, 4, &a, &b)`, the colour `(sky, destination, block, value)`;
/// the sky's float (+0x100, `00644950` in place) and the scale setting (`011ccccc`).
const SKY_BLOCK: u32 = 0x0063_b630;
const SKY_SECOND: u32 = 0x0063_bab0;
const SKY_COLOR: u32 = 0x0063_c690;
const SKY_FLOAT: u32 = 0x100;
const SKY_SCALE_SETTING: u32 = 0x011c_cccc;
/// The sky's singleton, its make (`operator new(0x138)` and `00639d40`) under a memory scope
/// (`00404eb0` / `00404ee0`, the header's name and line).
const SKY_SINGLETON: u32 = 0x011c_cb78;
const SKY_SIZE: u32 = 0x138;
const SKY_CONSTRUCT: u32 = 0x0063_9d40;
const OPERATOR_NEW: u32 = 0x0040_1000;
const SCOPE_ENTER: u32 = 0x0040_4eb0;
const SCOPE_LEAVE: u32 = 0x0040_4ee0;
const SKY_HEADER_FILE: u32 = 0x0101_95e8;
const SKY_HEADER_LINE: u32 = 0x118;
/// A world space's parent (+0x70), its terrain manager (+0x3c), the parent's use test
/// (`00586340`, by address) and the terrain manager's flag (+0x28).
const WORLD_PARENT: u32 = 0x70;
const WORLD_TERRAIN_MANAGER: u32 = 0x3c;
const WORLD_USES_PARENT: u32 = 0x0058_6340;
const TERRAIN_FLAG: u32 = 0x28;
/// The pending list `005524f0` appends to under its lock, and its add (by address).
const PENDING_LOCK: u32 = 0x011c_a1a0;
const PENDING_LIST: u32 = 0x011c_a174;
const PENDING_LIST_ADD: u32 = 0x0063_1540;
/// The task queue's enable byte (`readers::setting_byte` of `011df1b8`) and its queue
/// (`011df1c4`); the queueing of a task (`0087d160`, by address) and the second task's tag.
const QUEUE_ENABLED: u32 = 0x011d_f1b8;
const QUEUE: u32 = 0x011d_f1c4;
const QUEUE_IF_ACTIVE: u32 = 0x0087_d160;
const TASK_FRAME: u32 = 0x20;
const TASK_SECOND: u32 = 6;
/// A light's colour (+0xd4, three floats) and its revision (+0xa8).
const LIGHT_COLOR: u32 = 0xd4;
const LIGHT_REVISION: u32 = 0xa8;

/// The cell's loaded data (+0xc4), read each time the exe reads it.
#[inline]
fn loaded_data(e: &Engine, cell: u32) -> u32 {
    e.mem.u32(cell.wrapping_add(CELL_LOADED_DATA))
}

/// A cell's interior test (`00425fd0`, the family's).
#[inline]
fn is_interior(e: &mut Engine, cell: u32) -> bool {
    typed_call!(FAMILY, 0x0042_5fd0, frame::cell_is_interior(e, cell))
}

/// The cell's world space (`TESObjectCELL::GetWorldSpace`, `0054ddd0`, by address).
#[inline]
fn world_space_of(e: &mut Engine, cell: u32) -> u32 {
    typed_call!(
        cell_refs::FAMILY,
        0x0054_ddd0,
        cell_refs::cell_members::world_space(e, cell)
    )
}

/// The terrain manager's flag set (`00929260(manager, 1)`) of the cell's world space, asked again
/// as the exe asks it.
fn flag_terrain(e: &mut Engine, cell: u32) {
    let world = world_space_of(e, cell);
    let manager = typed_call!(FAMILY, 0x0058_6170, world_terrain_manager(e, world));
    typed_call!(FAMILY, 0x0092_9260, terrain_set_flag(e, manager, 1));
}

/// Shows the cell's high detail: the three bytes the exe writes, in its order.
fn show_high_detail(e: &mut Engine, cell: u32) {
    e.mem.set_u8(cell.wrapping_add(CELL_HIGH_DETAIL), 1);
    e.mem.set_u8(cell.wrapping_add(CELL_FADING_HIGH), 0);
    e.mem.set_u8(cell.wrapping_add(CELL_FADING_LOW), 0);
}

/// Runs a node's `Update` (slot 0xa8) with fresh update data `(time, 0, update_flag)`; for the
/// map's and list's nodes (`with_lighting`) asks the shadow scene node to update the node's
/// lighting when the data's byte +8 says so. Then, when the pass count setting is above 1, queues
/// the node (`0087aad0`) and, as the data's bytes +6 and +7 (and the update flag) ask, hands it to
/// the pending list (`005524f0`) and queues the second task (`0087abb0`).
fn update_and_queue(e: &mut Engine, node: u32, time: f32, update_flag: u8, with_lighting: bool) {
    e.with_stack(UPDATE_FRAME, |e, data| {
        let data = data.addr();
        typed_call!(
            FAMILY,
            0x0043_d410,
            frame::update_data_new(e, data, x87_quiet(time), 0, update_flag)
        );
        e.vcall(node, SLOT_NODE_UPDATE, &args![data, 0u32]);
        if with_lighting && e.mem.u8(data + DATA_LIGHTING) != 0 {
            let shadow = typed_call!(
                multibound::FAMILY,
                0x0045_0b80,
                multibound::getters::shadow_scene_node(e, 0)
            );
            typed_call!(
                cell_refs::FAMILY,
                0x00b5_d9f0,
                cell_refs::lighting::update_object_lighting(e, shadow, node, 1)
            );
        }
        if e.mem.i32(PASS_COUNT_SETTING + 4) > 1 {
            let queue = typed_call!(ai::FAMILY, 0x0045_37b0, ai::actor_update::current_object(e));
            typed_call!(FAMILY, 0x0087_aad0, queue_update(e, queue, node));
            if update_flag != 0 && e.mem.u8(data + DATA_QUEUE_PENDING) != 0 {
                typed_call!(FAMILY, 0x0055_24f0, queue_pending(e, node));
            }
            if update_flag != 0 && e.mem.u8(data + DATA_QUEUE_SECOND) != 0 {
                let queue =
                    typed_call!(ai::FAMILY, 0x0045_37b0, ai::actor_update::current_object(e));
                typed_call!(FAMILY, 0x0087_abb0, queue_second(e, queue, node));
            }
        }
    });
}

/// A colour byte times the factor (the factor copied through the x87 first), rounded at the
/// thread's precision: the exe's `FILD` / `FMUL`.
#[inline]
fn channel(byte: u32, factor: u32) -> f64 {
    x87_mul(f64::from(byte), x87_m32(x87_quiet_bits(factor)))
}

/// The three bytes of a packed colour (red, green, blue).
#[inline]
fn color_bytes(packed: u32) -> [u32; 3] {
    [packed & 0xff, (packed >> 8) & 0xff, (packed >> 16) & 0xff]
}

/// A light form's packed colour as three floats written at `destination`.
fn write_packed_color(e: &mut Engine, form: u32, destination: u32) {
    let packed = e.mem.u32(form.wrapping_add(PACKED_COLOR));
    let factor = e.mem.u32(COLOR_BYTE_FACTOR);
    for (i, byte) in (0u32..).zip(color_bytes(packed)) {
        let value = x87_store32(channel(byte, factor));
        e.mem.set_u32(destination.wrapping_add(4 * i), value);
    }
}

/// The colour of a sky-lit form (type 0x37): the sky lights the form's texture (its own, or the
/// form 0x15e cast to the texture's class) into a scratch block, and `0063c690` writes the colour
/// to `destination`, scaled by the sky's float times the scale setting's.
fn write_sky_color(e: &mut Engine, form: u32, destination: u32) {
    let mut texture = e.mem.u32(form.wrapping_add(SKY_TEXTURE));
    if texture == 0 {
        let found = typed_call!(
            forms::FAMILY,
            0x0048_39c0,
            forms::tesform::form_by_id(e, DEFAULT_TEXTURE_FORM)
        );
        texture = e
            .call(
                RT_DYNAMIC_CAST,
                &args![found, 0u32, RTTI_TES_FORM, RTTI_TEXTURE, 0u32],
            )
            .u32();
    }
    if texture == 0 {
        return;
    }
    let sky = typed_call!(FAMILY, 0x0046_dd00, sky_instance(e));
    e.with_stack(0x30, |e, frame| {
        let block = frame.addr();
        let first = block + 0x20;
        let second = block + 0x24;
        e.call(
            SKY_BLOCK,
            &args![sky, block, texture, 1.0f32, first, second],
        );
        e.call(
            SKY_SECOND,
            &args![sky, block, texture, 0u32, 4u32, first, second],
        );
        let weather = x87_m32(e.mem.u32(sky.wrapping_add(SKY_FLOAT)));
        let setting = typed_call!(
            FAMILY,
            0x0040_3e20,
            readers::setting_float(e, SKY_SCALE_SETTING)
        );
        let value = x87_store32(x87_mul(x87_m32(e.mem.u32(setting)), weather));
        e.call(SKY_COLOR, &args![sky, destination, block, value]);
    });
}

/// Every entry of one of the loaded data's maps (at `offset`), in the map's order: the exe reads
/// the cell's loaded data again for the first position and before each step.
fn for_each_entry(
    e: &mut Engine,
    cell: u32,
    offset: u32,
    frame_size: u32,
    mut visit: impl FnMut(&mut Engine, u32, u32, u32),
) {
    e.with_stack(frame_size, |e, frame| {
        let position = frame.addr();
        let key = position + 4;
        let value = position + 8;
        let map = loaded_data(e, cell).wrapping_add(offset);
        let first = typed_call!(
            scene::FAMILY,
            0x004b_9ba0,
            scene::maths::map_first(e, Ptr::new(map))
        );
        e.mem.set_u32(position, first);
        while e.mem.u32(position) != 0 {
            e.mem.set_u32(key, 0);
            e.mem.set_u32(value, 0);
            let map = loaded_data(e, cell).wrapping_add(offset);
            e.call(MAP_NEXT, &args![map, position, key, value]);
            let (k, v) = (e.mem.u32(key), e.mem.u32(value));
            visit(e, k, v, position);
        }
    });
}

// Typed from 00551890
/// The cell's per-frame update of its 3D (`thiscall(cell, time, large_only)`): the interior's water
/// (slot 0xc4 of the cell's Havok world, when the cell is loaded), the cell's node (child 4) unless
/// `large_only`, the fade in of its distant references, the terrain's high detail (shown at once
/// when asked, or when the fade reaches its limit), then with loaded data: the large animated
/// references' 3D (`large_only`), or the animated references' nodes (not those under child 4, and
/// a form of type 0x25's only when the frustum test passes), the emittance sources' colours and
/// the emittance lights' colours (the source's colour times the light's own) handed to each light.
/// xNVSE's seam after the first call, at the same point.
pub fn cell_update_3d(e: &mut Engine, cell: u32, time: f32, large_only: u8) {
    let interior = is_interior(e, cell);
    e.site(SITE_CELL_REFS_LOADED, &[cell]);
    if interior && typed_call!(FAMILY, 0x0045_0ff0, super::cells::cell_is_loaded(e, cell)) {
        let world = typed_call!(FAMILY, 0x0045_43c0, cell_havok_world(e, cell));
        if world != 0 {
            e.vcall(world, SLOT_WATER, &args![]);
        }
    }
    let update_flag = u8::from(typed_call!(
        ai::FAMILY,
        0x008c_7aa0,
        ai::actor_update::thread_is_special(e)
    ));
    let child = e.call(CELL_CHILD_4, &args![cell]).u32();
    if child != 0 && large_only == 0 {
        update_and_queue(e, child, time, update_flag, false);
    }
    if e.mem.i16(cell.wrapping_add(CELL_DISTANT_LOADED)) > 0
        && typed_call!(FAMILY, 0x0054_95a0, cell_distant_loaded(e, cell))
        && typed_call!(FAMILY, 0x0055_7d10, cell_state_set(e, cell))
    {
        typed_call!(FAMILY, 0x0055_7aa0, cell_start_fade_in(e, cell));
    }
    if e.mem.u8(cell.wrapping_add(CELL_UPDATE_TERRAIN)) != 0
        && world_space_of(e, cell) != 0
        && e.mem.u8(cell.wrapping_add(CELL_STATE)) == 6
    {
        show_high_detail(e, cell);
        if world_space_of(e, cell) != 0 {
            flag_terrain(e, cell);
        }
        e.mem.set_u8(cell.wrapping_add(CELL_UPDATE_TERRAIN), 0);
    }
    if e.mem.u8(cell.wrapping_add(CELL_FADING_HIGH)) != 0 {
        let limit = x87_mul(
            x87_m32(e.mem.u32(FADE_FACTOR)),
            x87_m32(e.mem.u32(FADE_START)),
        );
        let percent = x87_m32(e.mem.u32(cell.wrapping_add(CELL_FADE_PERCENT)));
        // `FCOMPP` / `TEST AH, 1`: on unless the percent is below the limit or unordered.
        if percent >= limit {
            if world_space_of(e, cell) != 0 && e.mem.u8(cell.wrapping_add(CELL_HIGH_DETAIL)) == 0 {
                flag_terrain(e, cell);
            }
            show_high_detail(e, cell);
        }
        // `0084d030` in place: `FLD` the frame's seconds (a signalling NaN quieted).
        let step = x87_load32(e.mem.u32(FRAME_TIMER + FRAME_SECONDS));
        let percent = x87_m32(e.mem.u32(cell.wrapping_add(CELL_FADE_PERCENT)));
        let sum = x87_store32(x87_add(step, percent));
        e.mem.set_u32(cell.wrapping_add(CELL_FADE_PERCENT), sum);
    }
    let loaded = loaded_data(e, cell);
    if loaded == 0 {
        return;
    }
    if large_only != 0 {
        let mut node = loaded.wrapping_add(LARGE_LIST);
        while node != 0 && !node_is_end(e, node) {
            let reference = node_item(e, node);
            let object = ref_3d(e, reference);
            node = node_next(e, node);
            if object != 0 {
                update_and_queue(e, object, time, update_flag, true);
            }
        }
        return;
    }
    for_each_entry(e, cell, ANIMATED_MAP, 0xc, |e, reference, node, _| {
        if node == 0 {
            return;
        }
        if typed_call!(
            ai::FAMILY,
            0x0096_11e0,
            ai::actor_frame::word_at_18(e, Ptr::new(node))
        ) == child
        {
            return;
        }
        let base = e.mem.u32(reference.wrapping_add(REFERENCE_BASE));
        if form_type(e, base) == FORM_TYPE_TESTED {
            let word = e.mem.u32(FRUSTUM_WORD);
            if !typed_call!(
                dispatch::FAMILY,
                0x004b_5fc0,
                dispatch::scene::bound_in_frustum(e, Ptr::new(node), Ptr::new(word))
            ) {
                return;
            }
        }
        update_and_queue(e, node, time, update_flag, true);
    });
    for_each_entry(e, cell, SOURCE_MAP, 0xc, |e, form, _, _| {
        if form == 0 {
            return;
        }
        let color = e.vcall(form, SLOT_EMITTANCE_COLOR, &args![]).u32();
        match form_type(e, form) {
            KIND_LIGHT => write_packed_color(e, form, color),
            KIND_SKY_LIT => write_sky_color(e, form, color),
            _ => {}
        }
    });
    for_each_entry(
        e,
        cell,
        LIGHT_MAP,
        0x1c,
        |e, reference, light_node, position| {
            if light_node == 0 {
                return;
            }
            let color = position + 0x10;
            for i in 0..3 {
                let word = e.mem.u32(DEFAULT_LIGHT_COLOR + 4 * i);
                e.mem.set_u32(color + 4 * i, word);
            }
            let mut source = typed_call!(
                FAMILY,
                0x0056_9580,
                reference_emittance_source(e, reference)
            );
            if source == 0 {
                let player = e.mem.u32(PLAYER);
                source = e.mem.u32(player.wrapping_add(PLAYER_EMITTANCE));
            }
            if source != 0 {
                match form_type(e, source) {
                    KIND_LIGHT => write_packed_color(e, source, color),
                    KIND_SKY_LIT => write_sky_color(e, source, color),
                    _ => {}
                }
            }
            let base = e.mem.u32(reference.wrapping_add(REFERENCE_BASE));
            if form_type(e, base) != KIND_LIGHT {
                return;
            }
            let base = e.mem.u32(reference.wrapping_add(REFERENCE_BASE));
            let packed = e.mem.u32(base.wrapping_add(PACKED_COLOR));
            let factor = e.mem.u32(COLOR_BYTE_FACTOR);
            for (i, byte) in (0u32..).zip(color_bytes(packed)) {
                let at = color + 4 * i;
                let value = x87_mul(channel(byte, factor), x87_m32(e.mem.u32(at)));
                e.mem.set_u32(at, x87_store32(value));
            }
            let light = typed_call!(FAMILY, 0x0057_25f0, reference_light(e, reference));
            if light != 0 && e.mem.u32(light) != 0 {
                let object = e.mem.u32(light);
                typed_call!(FAMILY, 0x004b_c2e0, light_set_color(e, object, color));
            }
        },
    );
}

// Typed from 005495a0
/// Whether every distant reference of the cell is loaded: its count (+0xa8) at most the loaded
/// count (+0xaa), both signed shorts.
pub fn cell_distant_loaded(e: &mut Engine, cell: u32) -> bool {
    e.mem.i16(cell.wrapping_add(CELL_DISTANT_REFS))
        <= e.mem.i16(cell.wrapping_add(CELL_DISTANT_LOADED))
}

// Typed from 00557aa0
/// Starts the cell's fade to high detail unless it is fading already: the fading byte set, the
/// fading-out byte and the percent cleared.
pub fn cell_start_fade_in(e: &mut Engine, cell: u32) {
    if e.mem.u8(cell.wrapping_add(CELL_FADING_HIGH)) == 0 {
        e.mem.set_u8(cell.wrapping_add(CELL_FADING_HIGH), 1);
        e.mem.set_u8(cell.wrapping_add(CELL_FADING_LOW), 0);
        e.mem.set_u32(cell.wrapping_add(CELL_FADE_PERCENT), 0);
    }
}

// Typed from 00557d10
/// Whether the cell's load state (+0x26, `00450fd0` in place) is not 0.
pub fn cell_state_set(e: &mut Engine, cell: u32) -> bool {
    e.mem.u8(cell.wrapping_add(CELL_STATE)) != 0
}

// Typed from 00586170
/// `TESWorldSpace::GetTerrainManager`: the parent's (asked again, as the exe asks it) when the
/// world space takes it from its parent, else its own (+0x3c).
pub fn world_terrain_manager(e: &mut Engine, world: u32) -> u32 {
    if typed_call!(FAMILY, 0x0058_6390, world_parent_for(e, world, 1)) != 0 {
        let parent = typed_call!(FAMILY, 0x0058_6390, world_parent_for(e, world, 1));
        typed_call!(FAMILY, 0x0058_6170, world_terrain_manager(e, parent))
    } else {
        e.mem.u32(world.wrapping_add(WORLD_TERRAIN_MANAGER))
    }
}

// Typed from 00586390
/// The world space's parent (+0x70) for value `which`: 0 when it has a parent that it does not
/// take `which` from (`00586340`), else the parent (read again).
pub fn world_parent_for(e: &mut Engine, world: u32, which: i32) -> u32 {
    if e.mem.u32(world.wrapping_add(WORLD_PARENT)) != 0
        && !e.call(WORLD_USES_PARENT, &args![world, which]).bool()
    {
        return 0;
    }
    e.mem.u32(world.wrapping_add(WORLD_PARENT))
}

// Typed from 00929260
/// The terrain manager's flag (+0x28) set to `value`.
pub fn terrain_set_flag(e: &mut Engine, manager: u32, value: u8) {
    e.mem.set_u8(manager.wrapping_add(TERRAIN_FLAG), value);
}

// Typed from 004543c0
/// The cell's Havok world: an interior's (`0041b9a0(cell + 0x28)`), else the exterior world's
/// (`00451010`: the first word of `spExteriorWorld`, in place).
pub fn cell_havok_world(e: &mut Engine, cell: u32) -> u32 {
    if is_interior(e, cell) {
        typed_call!(
            extra_data::FAMILY,
            0x0041_b9a0,
            extra_data::cell_data::havok_world(e, cell.wrapping_add(CELL_INTERIOR_DATA))
        )
    } else {
        e.mem.u32(EXTERIOR_WORLD)
    }
}

// Typed from 005524f0
/// Hands a node to the pending list (`cdecl(node)`): under the list's lock, the node in a smart
/// pointer is appended, and the pointer released.
pub fn queue_pending(e: &mut Engine, node: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x0040_fbf0,
        dispatch::refs::lock(e, Ptr::new(PENDING_LOCK), 0)
    );
    e.with_stack(4, |e, slot| {
        typed_call!(
            animation::FAMILY,
            0x0063_3c90,
            animation::queued::pointer_init(e, slot, Ptr::new(node))
        );
        e.call(PENDING_LIST_ADD, &args![PENDING_LIST, slot]);
        typed_call!(
            dispatch::FAMILY,
            0x0045_cec0,
            dispatch::refs::release_held(e, slot)
        );
    });
    typed_call!(
        dispatch::FAMILY,
        0x0040_fba0,
        dispatch::refs::unlock(e, Ptr::new(PENDING_LOCK))
    );
}

// Typed from 0087aad0
/// Queues a node's update task (`thiscall(queue, node)`, the queue itself unread): when the task
/// queue is on, the node in a smart pointer is pushed onto the queue, and the pointer released.
pub fn queue_update(e: &mut Engine, _queue: u32, node: u32) {
    let enabled = typed_call!(FAMILY, 0x0040_8d60, readers::setting_byte(e, QUEUE_ENABLED));
    if e.mem.u8(enabled) != 0 {
        e.with_stack(4, |e, slot| {
            typed_call!(
                animation::FAMILY,
                0x0063_3c90,
                animation::queued::pointer_init(e, slot, Ptr::new(node))
            );
            typed_call!(
                pathing::FAMILY,
                0x006c_61b0,
                pathing::ni_pointer_map::array_add(e, Ptr::new(QUEUE), slot.addr())
            );
            typed_call!(
                dispatch::FAMILY,
                0x0045_cec0,
                dispatch::refs::release_held(e, slot)
            );
        });
    }
}

// Typed from 0087abb0
/// Queues the second task of a node (`thiscall(queue, node)`): the task (tag 6, the node, which
/// gets a reference) handed to the queue's `QueueIfActive`.
pub fn queue_second(e: &mut Engine, queue: u32, node: u32) {
    e.with_stack(TASK_FRAME, |e, task| {
        e.mem.set_u32(task.addr(), TASK_SECOND);
        e.mem.set_u32(task.addr() + 4, node);
        typed_call!(
            dispatch::FAMILY,
            0x0040_f6e0,
            dispatch::refs::add_reference(e, Ptr::new(node))
        );
        e.call(QUEUE_IF_ACTIVE, &args![queue, task]);
    });
}

// Typed from 005725f0
/// A reference's light (`ExtraDataList`'s, of its extra data list at +0x44).
pub fn reference_light(e: &mut Engine, reference: u32) -> u32 {
    let list = reference.wrapping_add(REFERENCE_EXTRA_LIST);
    typed_call!(
        extra_data::FAMILY,
        0x0041_8250,
        extra_data::access::light(e, list)
    )
}

// Typed from 00569580
/// A reference's emittance source (`ExtraDataList`'s, of its extra data list at +0x44).
pub fn reference_emittance_source(e: &mut Engine, reference: u32) -> u32 {
    let list = reference.wrapping_add(REFERENCE_EXTRA_LIST);
    typed_call!(
        extra_data::FAMILY,
        0x0042_1d20,
        extra_data::followers::emittance_source(e, list)
    )
}

// Typed from 004bc2e0
/// A light's colour set (`thiscall(light, &colour)`): the three words copied to +0xd4, then its
/// revision bumped.
pub fn light_set_color(e: &mut Engine, light: u32, color: u32) {
    for i in 0..3 {
        let word = e.mem.u32(color.wrapping_add(4 * i));
        e.mem.set_u32(light.wrapping_add(LIGHT_COLOR + 4 * i), word);
    }
    typed_call!(FAMILY, 0x004b_c2c0, light_bump_revision(e, light));
}

// Typed from 004bc2c0
/// A light's revision (+0xa8) counts one up.
pub fn light_bump_revision(e: &mut Engine, light: u32) {
    let at = light.wrapping_add(LIGHT_REVISION);
    let revision = e.mem.u32(at).wrapping_add(1);
    e.mem.set_u32(at, revision);
}

// Typed from 0046dd00
/// `Sky::GetInstance`: the sky, made on the first ask (`operator new(0x138)` and its constructor,
/// under a memory scope; 0 when the allocation fails).
pub fn sky_instance(e: &mut Engine) -> u32 {
    if e.mem.u32(SKY_SINGLETON) == 0 {
        e.with_stack(4, |e, scope| {
            e.call(
                SCOPE_ENTER,
                &args![scope, 0x21u32, 1u32, SKY_HEADER_FILE, SKY_HEADER_LINE],
            );
            let memory = e.call(OPERATOR_NEW, &args![SKY_SIZE]).u32();
            let sky = if memory == 0 {
                0
            } else {
                e.call(SKY_CONSTRUCT, &args![memory]).u32()
            };
            e.mem.set_u32(SKY_SINGLETON, sky);
            e.call(SCOPE_LEAVE, &args![scope]);
        });
    }
    e.mem.u32(SKY_SINGLETON)
}

// ---- The references' animation step.

/// A reference's base form (+0x20), its parent cell (+0x40); its slots: the light's step (0x178),
/// the change mark (0x48), the 3D (0x1d0), the animation (0x1e4).
/// A form's flags (+8, read in place as `00440d80` and `00440da0` do): deleted (0x20) and
/// disabled (0x800).
const FORM_FLAGS: u32 = 8;
const FORM_DELETED: u32 = 0x20;
const FORM_DISABLED: u32 = 0x800;
const REFERENCE_BASE: u32 = 0x20;
const REFERENCE_PARENT_CELL: u32 = 0x40;
const SLOT_LIGHT_STEP: u32 = 0x178;
const SLOT_MARK_CHANGED: u32 = 0x48;
const SLOT_ANIMATION: u32 = 0x1e4;
/// A controller's manager slot (0x88), a sequence's finish slot (0x8c); the manager's sequence
/// array (+0x34) and its flags (+8, a short; 8 is "active").
const SLOT_MANAGER: u32 = 0x88;
const SLOT_SEQUENCE_FINISH: u32 = 0x8c;
const MANAGER_SEQUENCES: u32 = 0x34;
const MANAGER_FLAGS: u32 = 8;
const MANAGER_ACTIVE: u16 = 8;
/// The base form types that animate (0x2a, 0x2b), and those that end an "Unequip" sequence (0x15,
/// 0x1c).
const KIND_ANIMATED_FIRST: u32 = 0x2a;
const KIND_ANIMATED_LAST: u32 = 0x2b;
const KIND_WEAPON: u32 = 0x15;
const KIND_DOOR: u32 = 0x1c;
/// The sequence's callees by address: the sounds (`004eef00(sequence, reference)`, the animation
/// family's to come), the door's open and close (`0047ac70(reference, sequence)`), the name read
/// (`0043b1b0`), the name compare (`00404dc0`), the animation's start (`005659f0`) and update
/// (`00491180(animation, reference, time, -1)`), the VATS multiplier (`009c8d60`), the 3D's Havok
/// steps (`00c6a270`, `00c6a350`) and the queued motion change (`0087b1e0`).
const SEQUENCE_SOUNDS: u32 = 0x004e_ef00;
const DOOR_OPEN_CLOSE: u32 = 0x0047_ac70;
const NAME_READ: u32 = 0x0043_b1b0;
const NAME_COMPARE: u32 = 0x0040_4dc0;
const ANIMATION_UPDATE: u32 = 0x0049_1180;
const TARGET_UPDATE_MULT: u32 = 0x009c_8d60;
const HAVOK_ACTIVATE: u32 = 0x00c6_a270;
const HAVOK_SET_MOTION: u32 = 0x00c6_a350;
const QUEUE_MOTION_CHANGE: u32 = 0x0087_b1e0;
/// The name "Unequip" (the pointer at `01197b5c`), the VATS object (its mode at +8, `0044ddc0`) and
/// the reference VATS targets (`011f21cc`), the update's -1.0 (`01012054`).
const NAME_UNEQUIP: u32 = 0x0119_7b5c;
const VATS: u32 = 0x011f_2250;
const VATS_MODE: u32 = 8;
const VATS_TARGET: u32 = 0x011f_21cc;
const VATS_PLAYBACK: u32 = 4;
const MINUS_ONE: u32 = 0x0101_2054;
/// The save and load object `00578a30` asks (`011de45c`).
const SAVE_LOAD: u32 = 0x011d_e45c;

/// A sequence's name: the string its fixed string holds (`00413f40`, then `0043b1b0` by address).
fn sequence_name(e: &mut Engine, sequence: u32) -> u32 {
    let name = typed_call!(
        extra_data::FAMILY,
        0x0041_3f40,
        extra_data::records::plane_center(e, sequence)
    );
    e.call(NAME_READ, &args![name]).u32()
}

// Typed from 00567050
/// A reference's animation step (`thiscall(reference)`): nothing for a deleted or disabled one. A
/// light (base form type 0x1e) takes its step (slot 0x178) first. Unless the base form animates
/// (0x2a, 0x2b), each sequence of the 3D's controller manager that `008041a0` accepts plays its
/// sounds; a finished one is ended, finished in the manager, recorded as the last finished
/// sequence and handed to the door's open and close; with none left unfinished the manager is
/// switched off. An animating one's animation (slot 0x1e4) is started when it has none yet but a
/// 3D, else updated by the frame's seconds (times the VATS target multiplier while VATS plays this
/// reference back) when the 3D's owner is set.
pub fn reference_animation_step(e: &mut Engine, reference: u32) {
    let me = Ptr::new(reference);
    let flags = e.mem.u32(reference.wrapping_add(FORM_FLAGS));
    if flags & FORM_DELETED != 0 || flags & FORM_DISABLED != 0 {
        return;
    }
    let base = e.mem.u32(reference.wrapping_add(REFERENCE_BASE));
    let kind = form_type(e, base);
    let animates = (KIND_ANIMATED_FIRST..=KIND_ANIMATED_LAST).contains(&kind);
    if kind == KIND_LIGHT {
        e.vcall(reference, SLOT_LIGHT_STEP, &args![]);
    }
    if !animates {
        let node = typed_call!(
            dispatch::FAMILY,
            0x0043_fcd0,
            dispatch::scene::reference_3d(e, me)
        );
        if !node.is_null() {
            let controller = typed_call!(
                dispatch::FAMILY,
                0x0043_b230,
                dispatch::scene::first_controller(e, Ptr::new(node.addr()))
            );
            if !controller.is_null() {
                finish_sequences(e, reference, controller.addr());
            }
        }
        return;
    }
    let animation = e.vcall(reference, SLOT_ANIMATION, &args![]).u32();
    let node = typed_call!(
        dispatch::FAMILY,
        0x0043_fcd0,
        dispatch::scene::reference_3d(e, me)
    );
    if animation == 0 {
        if !node.is_null() {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_59f0,
                crate::cell_refs::refr_animation::init_animation(e, reference)
            );
        }
        return;
    }
    if node.is_null()
        || typed_call!(
            ai::FAMILY,
            0x0096_11e0,
            ai::actor_frame::word_at_18(e, node)
        ) == 0
    {
        return;
    }
    let minus_one = x87_quiet_bits(e.mem.u32(MINUS_ONE));
    // `0084d030` in place: `FLD` the frame's seconds (a signalling NaN quieted).
    let seconds = x87_load32(e.mem.u32(FRAME_TIMER + FRAME_SECONDS));
    let time =
        if e.mem.u32(VATS + VATS_MODE) == VATS_PLAYBACK && reference == e.mem.u32(VATS_TARGET) {
            let scale = e.call(TARGET_UPDATE_MULT, &args![VATS]).f64();
            x87_store32(x87_mul(scale, seconds))
        } else {
            x87_store32(seconds)
        };
    e.call(
        ANIMATION_UPDATE,
        &args![animation, reference, time, minus_one],
    );
}

/// The controller manager's finished sequences (the step's middle part).
fn finish_sequences(e: &mut Engine, reference: u32, controller: u32) {
    let manager = e.vcall(controller, SLOT_MANAGER, &args![]).u32();
    if manager == 0
        || typed_call!(
            animation::FAMILY,
            0x004f_05a0,
            animation::bip::controller_active(e, Ptr::new(manager))
        ) == 0
    {
        return;
    }
    let mut unfinished = 0u32;
    let mut index = 0u32;
    while index
        < typed_call!(
            animation::FAMILY,
            0x0049_5d00,
            animation::controllers::sequence_count(e, Ptr::new(manager))
        )
    {
        let sequence = typed_call!(FAMILY, 0x0049_5d20, manager_sequence_at(e, manager, index));
        if sequence != 0
            && typed_call!(
                ai::FAMILY,
                0x0080_41a0,
                ai::actor_frame::generic_location(e, Ptr::new(sequence))
            ) != 0
        {
            if e.call(SEQUENCE_SOUNDS, &args![sequence, reference]).bool() {
                typed_call!(
                    FAMILY,
                    0x0056_72c0,
                    reference_end_sequence(e, reference, sequence)
                );
                typed_call!(
                    FAMILY,
                    0x0047_b220,
                    manager_finish_sequence(e, manager, sequence, 0.0)
                );
                let name = sequence_name(e, sequence);
                typed_call!(
                    FAMILY,
                    0x0057_8a30,
                    reference_set_last_finished_sequence(e, reference, name)
                );
                e.call(DOOR_OPEN_CLOSE, &args![reference, sequence]);
            } else {
                unfinished = unfinished.wrapping_add(1);
            }
        }
        index = index.wrapping_add(1);
    }
    if unfinished == 0 {
        typed_call!(FAMILY, 0x0047_aa40, manager_set_active(e, manager, 0));
    }
}

// Typed from 005672c0
/// `TESObjectREFR::EndSequence` (`thiscall(reference, sequence)`): for a weapon or a door (0x15,
/// 0x1c) and the sequence named "Unequip", when the reference's parent cell has a Havok world: the
/// 3D's Havok bodies are activated, then the motion change is queued (on a special thread) or the
/// 3D's motion set, and the reference is marked changed (slot 0x48, with 4).
pub fn reference_end_sequence(e: &mut Engine, reference: u32, sequence: u32) {
    let base = e.mem.u32(reference.wrapping_add(REFERENCE_BASE));
    let kind = form_type(e, base);
    if kind != KIND_WEAPON && kind != KIND_DOOR {
        return;
    }
    let unequip = e.mem.u32(NAME_UNEQUIP);
    let name = sequence_name(e, sequence);
    if e.call(NAME_COMPARE, &args![name, unequip]).u32() != 0 {
        return;
    }
    let cell = e.mem.u32(reference.wrapping_add(REFERENCE_PARENT_CELL));
    if cell == 0 || typed_call!(FAMILY, 0x0045_43c0, cell_havok_world(e, cell)) == 0 {
        return;
    }
    let node = ref_3d(e, reference);
    e.call(HAVOK_ACTIVATE, &args![node, 1u32, 1u32, 1u32]);
    if typed_call!(
        ai::FAMILY,
        0x008c_7aa0,
        ai::actor_update::thread_is_special(e)
    ) {
        let node = ref_3d(e, reference);
        let manager = typed_call!(ai::FAMILY, 0x0045_37b0, ai::actor_update::current_object(e));
        e.call(QUEUE_MOTION_CHANGE, &args![manager, node, 1u32]);
    } else {
        typed_call!(FAMILY, 0x0045_43c0, cell_havok_world(e, cell));
        let node = ref_3d(e, reference);
        e.call(HAVOK_SET_MOTION, &args![node, 1u32, 1u32, 0u32, 1u32]);
    }
    e.vcall(reference, SLOT_MARK_CHANGED, &args![4u32]);
}

// Typed from 0047b220
/// The manager finishes a sequence (`thiscall(manager, sequence, value)`, the manager unread): the
/// sequence's slot 0x8c with the value (copied through the x87) and 0.
pub fn manager_finish_sequence(e: &mut Engine, _manager: u32, sequence: u32, value: f32) {
    e.vcall(
        sequence,
        SLOT_SEQUENCE_FINISH,
        &args![x87_quiet_bits(value.to_bits()), 0u32],
    );
}

// Typed from 0047aa40
/// The manager's "active" flag (8 of its flags) set or cleared.
pub fn manager_set_active(e: &mut Engine, manager: u32, set: u8) {
    typed_call!(
        FAMILY,
        0x0047_aa60,
        flags_set(e, manager, set, MANAGER_ACTIVE)
    );
}

// Typed from 0047aa60
/// The bits `mask` of the short at +8 set (`set` not 0) or cleared.
pub fn flags_set(e: &mut Engine, object: u32, set: u8, mask: u16) {
    let at = object.wrapping_add(MANAGER_FLAGS);
    let flags = e.mem.u16(at);
    let flags = if set != 0 {
        flags | mask
    } else {
        flags & !mask
    };
    e.mem.set_u16(at, flags);
}

// Typed from 00495d20
/// `NiControllerManager::GetSequenceAt`: the sequence array's (+0x34) element `index`, read
/// through (`00877a30` the element's address, then `00559450` the word there).
pub fn manager_sequence_at(e: &mut Engine, manager: u32, index: u32) -> u32 {
    let array = manager.wrapping_add(MANAGER_SEQUENCES);
    let element = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, array, index)
    );
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, element))
}

// Typed from 00578a30
/// `TESObjectREFR::SetLastFinishedSequence` (`thiscall(reference, name)`): kept as it is while the
/// save and load object answers true and the reference has one already; else set in its extra data
/// list.
pub fn reference_set_last_finished_sequence(e: &mut Engine, reference: u32, name: u32) {
    let list = reference.wrapping_add(REFERENCE_EXTRA_LIST);
    let save_load = e.mem.u32(SAVE_LOAD);
    if typed_call!(
        draw::FAMILY,
        0x0047_c850,
        draw::shapes::answers_false(e, save_load)
    ) && typed_call!(
        extra_data::FAMILY,
        0x0042_28f0,
        extra_data::followers::last_finished_sequence(e, list)
    ) != 0
    {
        return;
    }
    typed_call!(
        extra_data::FAMILY,
        0x0042_2850,
        extra_data::followers::set_last_finished_sequence(e, list, name)
    );
}
