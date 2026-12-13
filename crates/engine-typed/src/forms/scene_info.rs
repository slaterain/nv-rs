//! `BGSSceneInfo`'s unit (`004a7ca0` to `004aa310`): the memory-budget report's scene totals (the
//! destructors, the counter getter, the cell count, the collectors over the addon nodes, a node and
//! a scene graph, the geometry data's getters, the actor data's fatigue, the two budgets and the
//! budget text, a model's size score), the scene-data array's constructor, destructors, insert,
//! append, in-place construction and move, and the constructors and destructors of the `NiTMap`
//! instances the unit emits. `BSRenderedTexture::GetTexture` (`004bc320`), the unit's last
//! function, is the scene family's.
//!
//! **Native.** The exe's order of reads, stores and calls stays, and so do its stack buffers.
//! Natives are called with `typed_call!`, the bodies the unit borrows from other classes too: the
//! array helpers (`00438b90`, `009a3910`, `006a8500`, `006b3fd0`, `006b30e0`, `006e6da0`,
//! `008454f0`), the list walk (`007b52d0`, `006317a0`), the settings (`0043d4d0`), the folded
//! `NiTMapBase` destructor bodies (`004a9850`, `004a98b0`, `004a99d0`) and the reference map's
//! constructor and destructor body (`0042f4e0`, `0042fe80`), the scene graph's getters and casts,
//! the lights' walk, the light map's lookup and set, `memset`, `memmove`, `_strnicmp`, `operator
//! delete` and the leaves. A list node's item word (`006815c0` answers the node itself) is read in
//! place. Called by address: what has no native body (the maps' `RemoveAll`, `GetAt` and `SetAt`,
//! the bucket allocator, the string copy, append and format, the model loader, the scene-data
//! clear `004a7c80`). Virtual calls stay virtual.
//!
//! **Floats.** `BuildMNumberString` is the exe's x87 arithmetic under the running thread's control
//! word: the budget through `FILD` and stored as a `float`, the share's multiply and divide and the
//! unit divides, each stored as the `f32` the exe stores.

use super::{actor_base_data, FAMILY};
use crate::{
    ai, ai_queries, cell_refs, crt, dispatch, distant_terrain, draw, draw_f, extra_data,
    game_update, multibound, pathing, render, save, scene, scene_node,
};
use engine_core::typed::leaf;
use engine_core::x87::{x87_div, x87_load32, x87_m32, x87_mul, x87_store32};
use engine_core::{args, typed_call, Engine, Ptr};

// ---- `BGSSceneInfo` ----
/// `BGSSceneInfo`'s vtable; its scene data (+4: sixteen counters, 0x40 bytes).
const SCENE_INFO_VTABLE: u32 = 0x0101_ec68;
const SCENE_DATA: u32 = 4;
const SCENE_DATA_SIZE: u32 = 0x40;
/// The counters (offsets in a scene data): references, marker forms, time controllers, new
/// animated forms, the actor data's sum and count, geometry, vertices, the cell's references, the
/// geometry's memory, the property visitor's word, the cell's objects' memory, lit geometry, lights
/// past the setting, decals, the model score.
const COUNT_REFERENCES: u32 = 0;
const COUNT_MARKERS: u32 = 4;
const COUNT_CONTROLLED: u32 = 8;
const COUNT_ANIMATED: u32 = 0xc;
const COUNT_FATIGUE: u32 = 0x10;
const COUNT_ACTORS: u32 = 0x14;
const COUNT_GEOMETRY: u32 = 0x18;
const COUNT_VERTICES: u32 = 0x1c;
const COUNT_CELL_REFERENCES: u32 = 0x20;
const COUNT_MEMORY: u32 = 0x24;
const VISITOR_WORD: u32 = 0x28;
const COUNT_CELL_MEMORY: u32 = 0x2c;
const COUNT_LIT: u32 = 0x30;
const COUNT_EXCESS_LIGHTS: u32 = 0x34;
const COUNT_DECALS: u32 = 0x38;
const COUNT_SCORE: u32 = 0x3c;

/// The singletons: `TES`, the data handler, the model loader.
const TES: u32 = 0x011d_ea10;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const MODEL_LOADER: u32 = 0x011c_3b3c;
/// The static bytes: whether the texture tracker is cleared after a collection, `bIncludeAddons`.
const CLEAR_TEXTURE_TRACKER: u32 = 0x0118_868c;
const INCLUDE_ADDONS: u32 = 0x0118_868d;
/// The statics: the addon nodes' scene-data array, the actor map, the light map, the texture
/// tracker and the animated forms' list.
const ADDON_NODES: u32 = 0x011c_5ab4;
const ACTOR_MAP: u32 = 0x011c_5be8;
const LIGHT_MAP: u32 = 0x011c_5ad0;
const TEXTURE_TRACKER: u32 = 0x011c_5c40;
const ANIMATED_FORMS: u32 = 0x011c_5b30;
/// The settings: `uLightExcessGeometry`, `uLoadedAreaNonActorMemoryBudgetCap`,
/// `uWastelandLODBudgetAdjustment`, `uCityLODBudgetAdjustment`, `uActorMemoryBudgetCap`.
const LIGHT_EXCESS_GEOMETRY: u32 = 0x011c_5a90;
const AREA_BUDGET: u32 = 0x011c_5b20;
const WASTELAND_ADJUSTMENT: u32 = 0x011c_5ae0;
const CITY_ADJUSTMENT: u32 = 0x011c_5c04;
const ACTOR_BUDGET: u32 = 0x011c_59e0;
/// The wasteland's form id.
const WASTELAND_ID: u32 = 0x3c;
/// The doubles `100.0`, `1048576.0`, `1024.0`.
const HUNDRED: u32 = 0x0101_7a40;
const MEGABYTE: u32 = 0x0101_ece0;
const KILOBYTE: u32 = 0x0101_ecb8;
/// The texts: `"%.2f%% (%.2f MB / %.2f MB)"`, `"%.2f%% (%.2f KB / %.2f MB)"`,
/// `"%.2f%% (%.0f bytes / %.2f MB)"`, `"FurnitureMarker"`, `"Meshes\\"`.
const FORMAT_MEGABYTES: u32 = 0x0101_ecc0;
const FORMAT_KILOBYTES: u32 = 0x0101_ec9c;
const FORMAT_BYTES: u32 = 0x0101_ec7c;
const FURNITURE_MARKER: u32 = 0x0101_ec6c;
const FURNITURE_MARKER_LENGTH: u32 = 15;
const MESHES: u32 = 0x0101_6fac;
/// The path buffer's size.
const PATH_SIZE: u32 = 0x104;
/// The RTTI type descriptors: a node with an addon index, an addon model's root, a light, the
/// actor object, the decal parent.
const TYPE_ADDON_NODE: u32 = 0x0120_2de8;
const TYPE_ADDON_ROOT: u32 = 0x011f_4428;
const TYPE_LIGHT: u32 = 0x011f_4a28;
const TYPE_ACTOR: u32 = 0x0120_24e0;
const TYPE_DECAL_PARENT: u32 = 0x011c_7d34;
/// The property visitor `004a8b40`.
const PROPERTY_VISITOR: u32 = 0x004a_8b40;
/// The form types of the marker forms (a walk stops below them).
const MARKER_TYPES: core::ops::RangeInclusive<i32> = 0x2a..=0x2d;
/// The property kind the geometry is asked for, its word that says -1 for none, the lit range
/// and the decal flags.
const PROPERTY_KIND: i32 = 3;
const LIT_FIRST: i32 = 8;
const LIT_LAST: i32 = 0xc;
const DECAL_FLAG: u32 = 0x1a;
const DECAL_FLAG_2: u32 = 0x1b;
/// The cell count's stack frame (the exe's from `ebp-0x48`): the found flag, the cell map and the
/// reference map (0x25 buckets each).
const COUNT_FRAME: u32 = 0x38;
const FRAME_FLAG: u32 = 3;
const FRAME_CELL_MAP: u32 = 0x10;
const FRAME_REFERENCE_MAP: u32 = 0x28;
const TEMPORARY_MAP_BUCKETS: u32 = 0x25;
/// The addon walk's stack frame (the exe's from `ebp-0x160`): the path, then the entry.
const ADDON_FRAME: u32 = 0x158;
const FRAME_ENTRY: u32 = 0x118;
/// The model score's child buffer.
const CHILD_BUFFER: u32 = 0x200;
/// A cell's list of objects (+0x24 of an entry's object).
const CELL_REFERENCES: u32 = 0x24;
/// An addon node's name holder (+0x30).
const ADDON_NAME: u32 = 0x30;
/// Geometry's data pointer (+0xb8).
const GEOMETRY_DATA: u32 = 0xb8;

/// The slots: a scene object as a node (+0xc), a node with a reference (+0x10), as geometry
/// (+0x18), a geometry's data (+0x1c), a property's visit (+0xbc), the geometry data's vertex
/// count (+0x90), a cell object's owner (+0x1d0), a name holder's text (+0x14), an array's
/// allocate (+4); a model container's first (+8), next (+0xc), child (+0x14) and container (+0x10).
const SLOT_AS_NODE: u32 = 0xc;
const SLOT_REFERENCE_NODE: u32 = 0x10;
const SLOT_AS_GEOMETRY: u32 = 0x18;
const SLOT_GEOMETRY_DATA: u32 = 0x1c;
const SLOT_VISIT: u32 = 0xbc;
const SLOT_VERTEX_COUNT: u32 = 0x90;
const SLOT_OWNER: u32 = 0x1d0;
const SLOT_NAME_TEXT: u32 = 0x14;
const SLOT_ALLOCATE: u32 = 4;
const SLOT_CONTAINER: u32 = 0x10;
const SLOT_FIRST: u32 = 8;
const SLOT_NEXT: u32 = 0xc;
const SLOT_CHILD: u32 = 0x14;
/// The model kinds: a leaf (score 1) and the four containers; every other kind scores 10.
const KIND_LEAF: u32 = 3;
const KIND_CONTAINERS: [u32; 4] = [9, 0xa, 0x16, 0x17];
const LEAF_SCORE: u32 = 1;
const OTHER_SCORE: u32 = 0xa;
/// The end of a model container's positions.
const NO_POSITION: u32 = 0xffff_ffff;

/// The calls with no native body: the maps' `RemoveAll` (`ECX`), `GetAt` (`ECX`: the key, the out
/// byte) and `SetAt` (`ECX`: the key, the value); the addon nodes' count and getter (`ECX` = the
/// data handler), a name holder's test, the model loader's load and release (`ECX` = the loader),
/// the loaded model's check (cdecl); the string copy, append and format (cdecl); the clear of a
/// scene data (`ECX`); a cell's first object (`ECX`), the geometry data's three tests (`ECX`);
/// a name's text (`ECX`), a node's addon index (`ECX`), a reference's deleted test (`ECX`), the
/// list's contains and append (`ECX`: a pointer to the item), a reference's extra data (`ECX`),
/// the form type (`ECX`), a node's owner (cdecl), the vertex count (`ECX`), the additional
/// geometry data (`ECX`), its stream count and size (`ECX`), the `TES` update at the end (`ECX`).
const MAP_REMOVE_ALL: u32 = 0x0043_8af0;
const MAP_GET_AT: u32 = 0x0057_c850;
const MAP_SET_AT: u32 = 0x0084_d310;
const ADDON_COUNT: u32 = 0x0045_a120;
const ADDON_AT: u32 = 0x0046_17e0;
const HAS_NAME: u32 = 0x0048_cee0;
const LOAD_MODEL: u32 = 0x0044_7080;
const RELEASE_MODEL: u32 = 0x0045_a5e0;
const MODEL_REJECTED: u32 = 0x00c5_11f0;
const STRING_COPY: u32 = 0x0040_6d30;
const STRING_APPEND: u32 = 0x0040_6d50;
const STRING_FORMAT: u32 = 0x0040_6f60;
const SCENE_DATA_CLEAR: u32 = 0x004a_7c80;
const FIRST_OBJECT: u32 = 0x0054_5710;
const HAS_UVS: u32 = 0x0049_ec60;
const NORMALS: u32 = 0x0059_bb30;
const NAME_TEXT: u32 = 0x0043_b1b0;
const ADDON_INDEX: u32 = 0x009e_e040;
const IS_DELETED: u32 = 0x0044_4ed0;
const LIST_CONTAINS: u32 = 0x005f_65d0;
const LIST_ADD_TAIL: u32 = 0x0090_5820;
const EXTRA_DATA: u32 = 0x005d_43c0;
const FORM_TYPE: u32 = 0x0040_1170;
const NODE_OWNER: u32 = 0x004a_8b00;
const VERTICES: u32 = 0x004a_1ff0;
const ADDITIONAL_DATA: u32 = 0x0054_95f0;
const STREAM_COUNT: u32 = 0x00a7_27b0;
const STREAM_SIZE: u32 = 0x00a7_2550;
const TES_UPDATE: u32 = 0x0045_a1c0;
/// The bucket array's allocate and free (cdecl).
const ALLOCATE: u32 = 0x00aa_1070;
const DEALLOCATE: u32 = 0x00aa_10f0;

// ---- the scene-data array and the maps ----
/// The array's vtable; its buffer (+4), size (+8) and capacity (+0xc).
const ARRAY_VTABLE: u32 = 0x0101_edac;
const BUFFER: u32 = 4;
const SIZE: u32 = 8;
const CAPACITY: u32 = 0xc;
/// A map's bucket count (+4), bucket array (+8) and item count (+0xc).
const BUCKETS: u32 = 4;
const TABLE: u32 = 8;
const COUNT: u32 = 0xc;
/// The maps' vtables, the map's then its base's: `NiTexture *` to `TEX_USER_DATA *`,
/// `TESObjectCELL *` to `bool`, `NiTexture *` to `bool`, `TESActorBase *` to `bool`, `int` to
/// `int`, `ShadowSceneLight *` to `int`.
const TEXTURE_DATA_MAP_VTABLE: u32 = 0x0101_ecec;
const TEXTURE_DATA_MAP_BASE_VTABLE: u32 = 0x0101_ed2c;
const CELL_MAP_VTABLE: u32 = 0x0101_ed0c;
const CELL_MAP_BASE_VTABLE: u32 = 0x0101_ed4c;
const TEXTURE_FLAG_MAP_VTABLE: u32 = 0x0101_ed6c;
const TEXTURE_FLAG_MAP_BASE_VTABLE: u32 = 0x0101_ed8c;
const ACTOR_MAP_VTABLE: u32 = 0x0101_edc0;
const ACTOR_MAP_BASE_VTABLE: u32 = 0x0101_ede0;
const INT_MAP_VTABLE: u32 = 0x0101_ee00;
const INT_MAP_BASE_VTABLE: u32 = 0x0101_ee20;
const LIGHT_MAP_VTABLE: u32 = 0x0101_ee40;
const LIGHT_MAP_BASE_VTABLE: u32 = 0x0101_ee60;

/// The pointer stored at `slot` (`00559450`).
fn word_at_0(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

/// A list node's next node (`00726070`: +4).
fn next_node(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

/// A form's id (`0084e3a0`: +0xc).
fn form_id(e: &mut Engine, form: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
}

/// A reference's base form (`007af430`: +0x20).
fn base_form(e: &mut Engine, reference: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference))
}

/// A reference's parent cell (`008d6f30`: +0x40).
fn parent_cell(e: &mut Engine, reference: u32) -> u32 {
    typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, reference)
    )
}

/// The value of a setting (`0043d4d0` gives its address).
fn setting(e: &mut Engine, setting: u32) -> u32 {
    let at = typed_call!(
        multibound::FAMILY,
        0x0043_d4d0,
        multibound::getters::setting_value(e, Ptr::new(setting))
    );
    e.mem.u32(at)
}

/// `__RTDynamicCast` of `object` to `target` when it is one (`00653270`).
fn cast(e: &mut Engine, target: u32, object: u32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x0065_3270,
        dispatch::scene::cast_if(e, target, object)
    )
}

/// The addon nodes' entry `index` (`004a95b0`).
fn addon_entry(e: &mut Engine, index: u32) -> u32 {
    typed_call!(FAMILY, 0x004a_95b0, entry_at(e, ADDON_NODES, index))
}

/// The addon nodes' entry count (`0044ddc0`: +8).
fn addon_entry_count(e: &mut Engine) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, ADDON_NODES))
}

/// Adds `by` to the counter at `field` of the scene data at `data`.
fn add(e: &mut Engine, data: u32, field: u32, by: u32) {
    let at = data.wrapping_add(field);
    let value = e.mem.u32(at).wrapping_add(by);
    e.mem.set_u32(at, value);
}

/// `memset(block, 0, size)`.
fn clear(e: &mut Engine, block: u32, size: u32) {
    typed_call!(
        crt::FAMILY,
        0x0040_3d30,
        crt::mem::memset_wrapper(e, Ptr::new(block), 0, size)
    );
}

/// `operator delete` when bit 0 of `flags` is set (a scalar deleting destructor's tail).
fn delete_if(e: &mut Engine, this: u32, flags: u32) {
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, Ptr::new(this))
        );
    }
}

/// The memory estimate of geometry data `data` both collectors add: with the vertex count's low
/// 16 bits `n`, `12 * n` when `0049ec60` says so, `16 * n` for [`geometry_colors`], `12 * n` for
/// [`geometry_normals`] and `8 * n` for [`geometry_word_2c`].
fn memory_estimate(e: &mut Engine, data: u32) -> u32 {
    let count = typed_call!(FAMILY, 0x004a_8090, vertex_count(e, data)) & 0xffff;
    let mut total = 0u32;
    if e.call(HAS_UVS, &args![data]).u32() != 0 {
        total = total.wrapping_add(count.wrapping_mul(12));
    }
    if typed_call!(FAMILY, 0x004a_8050, geometry_colors(e, data)) != 0 {
        total = total.wrapping_add(count << 4);
    }
    if typed_call!(FAMILY, 0x004a_8030, geometry_normals(e, data)) != 0 {
        total = total.wrapping_add(count.wrapping_mul(12));
    }
    if typed_call!(FAMILY, 0x004a_8070, geometry_word_2c(e, data)) != 0 {
        total = total.wrapping_add(count.wrapping_mul(8));
    }
    total
}

// Typed from 004a7ca0
/// `BGSSceneInfo`'s scalar deleting destructor (`thiscall`, `RET 4`): the destructor body, then
/// `operator delete` when bit 0 of `flags` is set. Answers `this`.
pub fn delete(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x004a_7cd0, destruct(e, this));
    delete_if(e, this, flags);
    this
}

// Typed from 004a7cd0
/// `BGSSceneInfo`'s destructor body (`thiscall`): its vtable.
pub fn destruct(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, SCENE_INFO_VTABLE);
}

// Typed from 004a7cf0
/// Counter `index` of the scene data (`thiscall`, `RET 4`): the word at `this + 4 + 4 * index` for
/// a signed `index` from 0 to 15, else 0.
pub fn counter(e: &mut Engine, this: u32, index: u32) -> u32 {
    let signed = crt::signed(index);
    if (0..16).contains(&signed) {
        e.mem
            .u32(this.wrapping_add(SCENE_DATA).wrapping_add(index << 2))
    } else {
        0
    }
}

// Typed from 004a7d20
/// The cell counts (`thiscall`, `RET 4`: the cell). Walks the world's list of cell entries (the
/// list at +0x3c of the object at +0x64 of `TES`); for each entry's object, its list at +0x24 of
/// references: each reference's parent cell looked up in the cell map, the reference in the
/// reference map, and a reference not yet seen whose parent cell is `cell` counted in the cell's
/// references (+0x24) and set in the reference map; its parent cell set in the cell map. After an
/// entry with an object, `cell` is looked up in the cell map; after every entry the cell map is
/// emptied. Then for each object of `cell` (from `00545710`, until an empty node) whose owner
/// (slot +0x1d0) is a node with a reference (slot +0x10), the memory estimate of its first child's
/// geometry data is added to the cell's memory (+0x30). The two maps (0x25 buckets each) and the
/// found flag are stack locals, emptied and destroyed at the end.
pub fn count_cell(e: &mut Engine, this: u32, cell: u32) {
    let tes = e.mem.u32(TES);
    let holder = typed_call!(
        multibound::FAMILY,
        0x0070_ec90,
        multibound::getters::word_at_64(e, Ptr::new(tes))
    );
    let entries = typed_call!(
        multibound::FAMILY,
        0x005a_8080,
        multibound::getters::address_3c(e, Ptr::new(holder))
    );
    e.with_stack(COUNT_FRAME, |e, frame| {
        let flag = frame.addr() + FRAME_FLAG;
        let cell_map = frame.addr() + FRAME_CELL_MAP;
        typed_call!(
            FAMILY,
            0x004a_9600,
            cell_map_construct(e, cell_map, TEMPORARY_MAP_BUCKETS)
        );
        let reference_map = frame.addr() + FRAME_REFERENCE_MAP;
        typed_call!(
            extra_data::FAMILY,
            0x0042_f4e0,
            extra_data::arrays::refr_map_new(e, reference_map, TEMPORARY_MAP_BUCKETS)
        );

        let mut node = word_at_0(e, entries);
        while node != 0 {
            let next = typed_call!(
                multibound::FAMILY,
                0x007b_52d0,
                multibound::getters::next_position(e, Ptr::new(entries), Ptr::new(node))
            );
            let slot = typed_call!(
                multibound::FAMILY,
                0x0063_17a0,
                multibound::getters::item_address(e, Ptr::new(entries), Ptr::new(node))
            );
            let owner = e.mem.u32(slot);
            if owner != 0 {
                let references = owner.wrapping_add(CELL_REFERENCES);
                let mut inner = word_at_0(e, references);
                while inner != 0 {
                    let inner_next = typed_call!(
                        multibound::FAMILY,
                        0x007b_52d0,
                        multibound::getters::next_position(
                            e,
                            Ptr::new(references),
                            Ptr::new(inner)
                        )
                    );
                    let slot = typed_call!(
                        multibound::FAMILY,
                        0x0063_17a0,
                        multibound::getters::item_address(e, Ptr::new(references), Ptr::new(inner))
                    );
                    let reference = e.mem.u32(slot);
                    let parent = parent_cell(e, reference);
                    e.call(MAP_GET_AT, &args![cell_map, parent, flag]);
                    let seen = e
                        .call(MAP_GET_AT, &args![reference_map, reference, flag])
                        .bool();
                    if !seen && parent_cell(e, reference) == cell {
                        add(e, this, SCENE_DATA + COUNT_CELL_REFERENCES, 1);
                        e.call(MAP_SET_AT, &args![reference_map, reference, 1u32]);
                    }
                    let parent = parent_cell(e, reference);
                    e.call(MAP_SET_AT, &args![cell_map, parent, 1u32]);
                    inner = inner_next;
                }
                e.call(MAP_GET_AT, &args![cell_map, cell, flag]);
            }
            e.call(MAP_REMOVE_ALL, &args![cell_map]);
            node = next;
        }

        let mut node = e.call(FIRST_OBJECT, &args![cell]).u32();
        while node != 0 && e.mem.u32(node) != 0 {
            let form = e.mem.u32(node);
            let owner = e.vcall(form, SLOT_OWNER, &[]).u32();
            if owner != 0 && e.vcall(owner, SLOT_REFERENCE_NODE, &[]).u32() != 0 {
                let model = typed_call!(
                    dispatch::FAMILY,
                    0x0043_b4a0,
                    dispatch::scene::child(e, Ptr::new(owner), 0)
                )
                .addr();
                let data = e.vcall(model, SLOT_GEOMETRY_DATA, &[]).u32();
                if data != 0 {
                    let estimate = memory_estimate(e, data);
                    add(e, this, SCENE_DATA + COUNT_CELL_MEMORY, estimate);
                }
            }
            node = next_node(e, node);
        }

        e.call(MAP_REMOVE_ALL, &args![reference_map]);
        typed_call!(
            extra_data::FAMILY,
            0x0042_fe80,
            extra_data::arrays::refr_map_drop(e, reference_map)
        );
        typed_call!(FAMILY, 0x004a_9970, cell_map_destruct(e, cell_map));
    });
}

// Typed from 004a8030
/// `0059bb30` (the word at +0x24) of the geometry data at `this + 0xb8` (`thiscall`).
pub fn geometry_normals(e: &mut Engine, this: u32) -> u32 {
    let data = word_at_0(e, this.wrapping_add(GEOMETRY_DATA));
    e.call(NORMALS, &args![data]).u32()
}

// Typed from 004a8050
/// `0045cd60` (the word at +0x28) of the geometry data at `this + 0xb8` (`thiscall`).
pub fn geometry_colors(e: &mut Engine, this: u32) -> u32 {
    let data = word_at_0(e, this.wrapping_add(GEOMETRY_DATA));
    typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, data))
}

// Typed from 004a8070
/// `0055b980` (the word at +0x2c) of the geometry data at `this + 0xb8` (`thiscall`).
pub fn geometry_word_2c(e: &mut Engine, this: u32) -> u32 {
    let data = word_at_0(e, this.wrapping_add(GEOMETRY_DATA));
    typed_call!(
        ai_queries::FAMILY,
        0x0055_b980,
        ai_queries::queries::word_at_2c(e, data)
    )
}

// Typed from 004a8090
/// The vertex count (slot +0x90) of the geometry data at `this + 0xb8` (`thiscall`).
pub fn vertex_count(e: &mut Engine, this: u32) -> u32 {
    let data = word_at_0(e, this.wrapping_add(GEOMETRY_DATA));
    e.vcall(data, SLOT_VERTEX_COUNT, &[]).u32()
}

// Typed from 004a80c0
/// `CollectSceneDataFromAddonNodes` (Xbox PDB, `thiscall`): for each addon node of the data
/// handler, a cleared stack entry inserted at its index of the addon nodes' array; then, for an
/// addon whose name holder (+0x30) has a name, its model (`"Meshes\\"` and the name, in a
/// 0x104-byte stack buffer) loaded; a loaded model that `00c511f0` doesn't reject has its root's
/// scene data collected into the array's entry, and is released.
pub fn collect_addon_nodes(e: &mut Engine, this: u32) {
    let handler = e.mem.u32(DATA_HANDLER);
    let count = e.call(ADDON_COUNT, &args![handler]).u32();
    e.with_stack(ADDON_FRAME, |e, frame| {
        let path = frame.addr();
        let entry = frame.addr() + FRAME_ENTRY;
        for index in 0..count {
            e.call(SCENE_DATA_CLEAR, &args![entry]);
            typed_call!(
                FAMILY,
                0x004a_9690,
                insert_entry(e, ADDON_NODES, index, entry)
            );
            let handler = e.mem.u32(DATA_HANDLER);
            let addon = e.call(ADDON_AT, &args![handler, index]).u32();
            if addon == 0 {
                continue;
            }
            let name = addon.wrapping_add(ADDON_NAME);
            if e.call(HAS_NAME, &args![name]).u32() == 0 {
                continue;
            }
            e.call(STRING_COPY, &args![path, PATH_SIZE, MESHES]);
            let text = e.vcall(name, SLOT_NAME_TEXT, &[]).u32();
            e.call(STRING_APPEND, &args![path, PATH_SIZE, text]);
            let loader = e.mem.u32(MODEL_LOADER);
            let model = e
                .call(
                    LOAD_MODEL,
                    &args![loader, path, 0u32, 1u32, 0u32, 0u32, 0u32],
                )
                .u32();
            if model != 0 {
                if !e.call(MODEL_REJECTED, &args![model]).bool() {
                    let data = addon_entry(e, index);
                    let root = cast(e, TYPE_ADDON_ROOT, model);
                    typed_call!(
                        FAMILY,
                        0x004a_82d0,
                        collect_recursive(e, this, root, data, 0, 0)
                    );
                }
                let loader = e.mem.u32(MODEL_LOADER);
                e.call(RELEASE_MODEL, &args![loader, path]);
            }
        }
    });
}

// Typed from 004a8230
/// `CollectSceneDataFromNode` (Xbox PDB, `thiscall`, `RET 0xc`: the node, then two bytes): the
/// actor map and the light map emptied; the addon nodes collected first when `with_addons` and
/// `bIncludeAddons` are set and the addon array is empty; the scene data cleared and the scene
/// graph below `node` collected into it (`descend` passed on); the texture tracker emptied when
/// [`clears_texture_tracker`] says so.
pub fn collect_from_node(e: &mut Engine, this: u32, node: u32, with_addons: u32, descend: u32) {
    e.call(MAP_REMOVE_ALL, &args![ACTOR_MAP]);
    e.call(MAP_REMOVE_ALL, &args![LIGHT_MAP]);
    if crt::low_byte(with_addons) != 0 && e.mem.u8(INCLUDE_ADDONS) != 0 && addon_entry_count(e) == 0
    {
        typed_call!(FAMILY, 0x004a_80c0, collect_addon_nodes(e, this));
    }
    let data = this.wrapping_add(SCENE_DATA);
    clear(e, data, SCENE_DATA_SIZE);
    let descend = u32::from(crt::low_byte(descend));
    typed_call!(
        FAMILY,
        0x004a_82d0,
        collect_recursive(e, this, node, data, descend, 0)
    );
    if typed_call!(FAMILY, 0x004a_82c0, clears_texture_tracker(e)) {
        e.call(MAP_REMOVE_ALL, &args![TEXTURE_TRACKER]);
    }
}

// Typed from 004a82c0
/// Whether a collection ends by emptying the texture tracker: the static byte `0118868c`.
pub fn clears_texture_tracker(e: &mut Engine) -> bool {
    e.mem.u8(CLEAR_TEXTURE_TRACKER) != 0
}

// Typed from 004a82d0
/// `CollectSceneDataRecursive` (Xbox PDB, `thiscall`, `RET 0x10`: the object, the scene data, the
/// descend byte, the parent): adds the object's counts to `data_param` (the info's own scene data
/// when null). A node (slot +0xc) named `"FurnitureMarker"` (15 characters, any case) ends the walk
/// at once. A node of the addon type whose index is below both the data handler's addon count and
/// the addon array's size adds that entry's counters 4 to 15. A node with a reference (slot +0x10)
/// whose reference (`009ad610`) exists and isn't deleted counts it: the time controllers and a new
/// animated form id, the decal list's items, a marker form type (which stops the walk below unless
/// `descend`), and the score of the model of the owner of the node. Then its children, with
/// `data_param` and the node as the parent. Other objects: geometry (slot +0x18), see
/// [`collect_geometry`]; else a light that `ShadowSceneNode::GetLight` finds; then an actor object
/// counts and adds its data's fatigue. Every path but the two early ends ends with `0045a1c0(TES)`.
pub fn collect_recursive(
    e: &mut Engine,
    this: u32,
    node: u32,
    data_param: u32,
    descend: u32,
    parent: u32,
) {
    let data = if data_param != 0 {
        data_param
    } else {
        this.wrapping_add(SCENE_DATA)
    };
    if node != 0 {
        let as_node = e.vcall(node, SLOT_AS_NODE, &[]).u32();
        if as_node != 0 {
            if collect_node(e, this, node, as_node, data, data_param, descend) {
                return;
            }
        } else {
            let geometry = e.vcall(node, SLOT_AS_GEOMETRY, &[]).u32();
            if geometry != 0 {
                collect_geometry(e, data, geometry, parent);
            } else {
                let light = cast(e, TYPE_LIGHT, node);
                if light != 0 {
                    let scene_node = typed_call!(
                        multibound::FAMILY,
                        0x0045_0b80,
                        multibound::getters::shadow_scene_node(e, 0)
                    );
                    if scene_node != 0
                        && typed_call!(
                            scene_node::FAMILY,
                            0x00b5_b4a0,
                            scene_node::lists::get_light(e, Ptr::new(scene_node), light)
                        ) != 0
                    {
                        add(e, data, COUNT_LIT, 1);
                    }
                }
            }
            let actor = cast(e, TYPE_ACTOR, node);
            if actor != 0 {
                add(e, data, COUNT_ACTORS, 1);
                let fatigue = typed_call!(FAMILY, 0x004a_8ab0, data_fatigue(e, actor));
                add(e, data, COUNT_FATIGUE, u32::from(fatigue));
            }
        }
    }
    let tes = e.mem.u32(TES);
    e.call(TES_UPDATE, &args![tes]);
}

/// [`collect_recursive`] for a node: true when the walk ends here, without the `TES` call.
fn collect_node(
    e: &mut Engine,
    this: u32,
    node: u32,
    as_node: u32,
    data: u32,
    data_param: u32,
    descend: u32,
) -> bool {
    let name_slot = typed_call!(
        extra_data::FAMILY,
        0x0041_3f40,
        extra_data::records::plane_center(e, as_node)
    );
    if e.call(NAME_TEXT, &args![name_slot]).u32() != 0 {
        let name_slot = typed_call!(
            extra_data::FAMILY,
            0x0041_3f40,
            extra_data::records::plane_center(e, as_node)
        );
        let name = e.call(NAME_TEXT, &args![name_slot]).u32();
        let differs = typed_call!(
            crt::FAMILY,
            0x00ec_7ec0,
            crt::string::strnicmp(e, name, FURNITURE_MARKER, FURNITURE_MARKER_LENGTH)
        );
        if differs == 0 {
            return true;
        }
    }
    if typed_call!(
        draw_f::FAMILY,
        0x0043_b300,
        draw_f::helpers::is_kind_of(e, TYPE_ADDON_NODE, Ptr::new(as_node))
    ) {
        let addon_node = cast(e, TYPE_ADDON_NODE, as_node);
        let index = crt::signed(e.call(ADDON_INDEX, &args![addon_node]).u32());
        if index >= 0 {
            let handler = e.mem.u32(DATA_HANDLER);
            if index < crt::signed(e.call(ADDON_COUNT, &args![handler]).u32())
                && index < crt::signed(addon_entry_count(e))
            {
                for slot in 4..16u32 {
                    let entry = addon_entry(e, crt::unsigned(index));
                    let at = data.wrapping_add(slot << 2);
                    let sum = e
                        .mem
                        .u32(at)
                        .wrapping_add(e.mem.u32(entry.wrapping_add(slot << 2)));
                    e.mem.set_u32(at, sum);
                }
            }
        }
    }

    let mut stop_below = false;
    let reference_node = if e.vcall(as_node, SLOT_REFERENCE_NODE, &[]).u32() != 0 {
        as_node
    } else {
        0
    };
    if reference_node != 0 {
        let reference = typed_call!(
            dispatch::FAMILY,
            0x009a_d610,
            dispatch::refs::word_cc(e, Ptr::new(reference_node))
        )
        .addr();
        if reference != 0 && !e.call(IS_DELETED, &args![reference]).bool() {
            add(e, data, COUNT_REFERENCES, 1);
            if typed_call!(
                cell_refs::FAMILY,
                0x0056_5580,
                cell_refs::refr_animation::has_time_controllers(e, node)
            ) {
                add(e, data, COUNT_CONTROLLED, 1);
                let form = base_form(e, reference);
                let id = form_id(e, form);
                let known = e.with_stack(4, |e, key| {
                    e.mem.set_u32(key.addr(), id);
                    e.call(LIST_CONTAINS, &args![ANIMATED_FORMS, key]).bool()
                });
                if !known {
                    add(e, data, COUNT_ANIMATED, 1);
                    let form = base_form(e, reference);
                    let id = form_id(e, form);
                    e.with_stack(4, |e, key| {
                        e.mem.set_u32(key.addr(), id);
                        e.call(LIST_ADD_TAIL, &args![ANIMATED_FORMS, key]);
                    });
                }
            }
            let extra = e.call(EXTRA_DATA, &args![reference]).u32();
            let mut decal = typed_call!(
                extra_data::FAMILY,
                0x0041_f050,
                extra_data::links::decal_refs(e, extra)
            );
            while decal != 0 && e.mem.u32(decal) != 0 {
                add(e, data, COUNT_DECALS, 1);
                decal = next_node(e, decal);
            }
            let form = base_form(e, reference);
            let form_type = crt::signed(e.call(FORM_TYPE, &args![form]).u32());
            if MARKER_TYPES.contains(&form_type) {
                add(e, data, COUNT_MARKERS, 1);
                stop_below = true;
            }
            let owner = e.call(NODE_OWNER, &args![node]).u32();
            if owner != 0 {
                let holder = typed_call!(
                    distant_terrain::FAMILY,
                    0x006f_a820,
                    distant_terrain::runs::held_at_10(e, Ptr::new(owner))
                );
                let model_slot = if holder != 0 {
                    typed_call!(
                        dispatch::FAMILY,
                        0x0043_b560,
                        dispatch::scene::loaded_handle(e, Ptr::new(holder))
                    )
                } else {
                    0
                };
                let model = if model_slot != 0 {
                    word_at_0(e, model_slot)
                } else {
                    0
                };
                if model != 0 {
                    let score = typed_call!(FAMILY, 0x004a_9240, model_score(e, model));
                    add(e, data, COUNT_SCORE, score);
                }
            }
        }
    }
    if stop_below && crt::low_byte(descend) == 0 {
        return true;
    }
    let children = u32::from(typed_call!(
        dispatch::FAMILY,
        0x0043_b480,
        dispatch::scene::child_count(e, Ptr::new(as_node))
    ));
    for index in 0..children {
        let child = typed_call!(
            dispatch::FAMILY,
            0x0043_b4a0,
            dispatch::scene::child(e, Ptr::new(as_node), index)
        )
        .addr();
        typed_call!(
            FAMILY,
            0x004a_82d0,
            collect_recursive(e, this, child, data_param, 0, as_node)
        );
    }
    false
}

/// [`collect_recursive`] for geometry: counted; its property of kind 3 (`00a59d30`), when its word
/// (`00441110`) isn't -1, visited with `004a8b40` and a stack word holding the scene data's +0x28,
/// and a decal (a parent of the decal type, or the property's flag 0x1a or 0x1b) counted; when the
/// word is 8 to 12 (read twice, as the exe does), each active light counted in the light map and in
/// the excess lights when its count reaches `uLightExcessGeometry`; the geometry data's vertices
/// (`004a1ff0`, 16 bits) and memory estimate added; the additional geometry data's stream sizes
/// added to the memory.
fn collect_geometry(e: &mut Engine, data: u32, geometry: u32, parent: u32) {
    add(e, data, COUNT_GEOMETRY, 1);
    let property = typed_call!(
        cell_refs::FAMILY,
        0x00a5_9d30,
        cell_refs::scenegraph::get_property(e, geometry, PROPERTY_KIND)
    );
    let visited = if property != 0 && property_word(e, property) != -1 {
        property
    } else {
        0
    };
    if visited != 0 {
        e.with_stack(4, |e, context| {
            e.mem
                .set_u32(context.addr(), data.wrapping_add(VISITOR_WORD));
            e.vcall(visited, SLOT_VISIT, &args![PROPERTY_VISITOR, context]);
        });
        let decal = (parent != 0
            && typed_call!(
                draw_f::FAMILY,
                0x0043_b300,
                draw_f::helpers::is_kind_of(e, TYPE_DECAL_PARENT, Ptr::new(parent))
            ))
            || property_flag(e, visited, DECAL_FLAG)
            || property_flag(e, visited, DECAL_FLAG_2);
        if decal {
            add(e, data, COUNT_DECALS, 1);
        }
    }

    let lit = property != 0
        && property_word(e, property) >= LIT_FIRST
        && property_word(e, property) <= LIT_LAST;
    if lit {
        typed_call!(
            draw::FAMILY,
            0x00b7_0790,
            draw::lights::active_light_count(e, Ptr::new(property))
        );
        e.with_stack(8, |e, scratch| {
            let iterator = scratch.addr();
            let uses = iterator.wrapping_add(4);
            let mut light = typed_call!(
                draw::FAMILY,
                0x00b7_0590,
                draw::lights::first_active_light(e, Ptr::new(property), Ptr::new(iterator))
            );
            while light != 0 {
                e.mem.set_u32(uses, 0);
                typed_call!(
                    dispatch::FAMILY,
                    0x0085_3130,
                    dispatch::refs::map_lookup(e, Ptr::new(LIGHT_MAP), light, Ptr::new(uses))
                );
                let count = e.mem.u32(uses).wrapping_add(1);
                e.mem.set_u32(uses, count);
                typed_call!(
                    save::FAMILY,
                    0x0084_4700,
                    save::refs::set_at(e, Ptr::new(LIGHT_MAP), light, count)
                );
                if count == setting(e, LIGHT_EXCESS_GEOMETRY) {
                    add(e, data, COUNT_EXCESS_LIGHTS, 1);
                }
                light = typed_call!(
                    draw::FAMILY,
                    0x00b7_0680,
                    draw::lights::next_active_light(e, Ptr::new(property), Ptr::new(iterator))
                );
            }
        });
    }

    let geometry_data = e.vcall(geometry, SLOT_GEOMETRY_DATA, &[]).u32();
    if geometry_data != 0 {
        let vertices = e.call(VERTICES, &args![geometry_data]).u32() & 0xffff;
        add(e, data, COUNT_VERTICES, vertices);
        let estimate = memory_estimate(e, geometry_data);
        add(e, data, COUNT_MEMORY, estimate);
    }

    if e.call(ADDITIONAL_DATA, &args![geometry]).u32() != 0 {
        let additional = e.call(ADDITIONAL_DATA, &args![geometry]).u32();
        let streams = typed_call!(
            dispatch::FAMILY,
            0x004a_8a90,
            dispatch::scene::next_controller(e, Ptr::new(additional))
        );
        let mut index = 0u32;
        while streams != 0 && index < e.call(STREAM_COUNT, &args![streams]).u32() {
            let size = e.with_stack(4, |e, size| {
                e.mem.set_u32(size.addr(), 0);
                e.call(STREAM_SIZE, &args![streams, index, size]);
                e.mem.u32(size.addr())
            });
            add(e, data, COUNT_MEMORY, size);
            index += 1;
        }
    }
}

/// A property's word that [`collect_geometry`] tests (`00441110`: +0x1c).
fn property_word(e: &mut Engine, property: u32) -> i32 {
    crt::signed(typed_call!(
        pathing::FAMILY,
        0x0044_1110,
        pathing::location::world_space(e, Ptr::new(property))
    ))
}

/// A property's flag `bit` (`004a2020`).
fn property_flag(e: &mut Engine, property: u32, bit: u32) -> bool {
    typed_call!(
        render::FAMILY,
        0x004a_2020,
        render::passes::has_flag(e, property, bit)
    )
}

// Typed from 004a8ab0
/// The fatigue (`004a8ae0`: the 16 bits at +8) of the actor data at `this + 0xb8` (`thiscall`).
pub fn data_fatigue(e: &mut Engine, this: u32) -> u16 {
    let data = word_at_0(e, this.wrapping_add(GEOMETRY_DATA));
    typed_call!(FAMILY, 0x004a_8ae0, actor_base_data::fatigue(e, data))
}

// Typed from 004a9050
/// The loaded area's memory budget (cdecl): `uLoadedAreaNonActorMemoryBudgetCap`, less (when `TES`
/// has no interior cell, `005f36f0`, and its worldspace followed up the `00586390(world, 1)`
/// parents exists) the wasteland LOD adjustment for the worldspace with form id 0x3c, else the
/// city LOD adjustment.
pub fn area_budget(e: &mut Engine) -> u32 {
    let mut budget = setting(e, AREA_BUDGET);
    let tes = e.mem.u32(TES);
    let interior = typed_call!(
        ai::FAMILY,
        0x005f_36f0,
        ai::movement::word_at_34(e, Ptr::new(tes))
    );
    if interior == 0 {
        let mut world = typed_call!(
            multibound::FAMILY,
            0x004f_d3e0,
            multibound::getters::world_space(e, Ptr::new(tes))
        );
        while world != 0
            && typed_call!(
                game_update::FAMILY,
                0x0058_6390,
                game_update::cell_frame::world_parent_for(e, world, 1)
            ) != 0
        {
            world = typed_call!(
                game_update::FAMILY,
                0x0058_6390,
                game_update::cell_frame::world_parent_for(e, world, 1)
            );
        }
        if world != 0 {
            let adjustment = if form_id(e, world) == WASTELAND_ID {
                setting(e, WASTELAND_ADJUSTMENT)
            } else {
                setting(e, CITY_ADJUSTMENT)
            };
            budget = budget.wrapping_sub(adjustment);
        }
    }
    budget
}

// Typed from 004a9100
/// The actor memory budget (cdecl): `uActorMemoryBudgetCap`.
pub fn actor_budget(e: &mut Engine) -> u32 {
    setting(e, ACTOR_BUDGET)
}

// Typed from 004a9120
/// `BuildMNumberString` (Xbox PDB, cdecl: the value, the text, the actor byte): the share of
/// `value` bytes in a budget (the actor budget when `actor_budget`, else the area budget, an
/// unsigned word through `FILD` stored as a `float`) written into `text` with `sprintf`: the
/// percentage (`value * 100.0 / budget`), the value in MB above 1048576, in KB above 1024, else in
/// bytes, and the budget in MB, each a `float` widened to a `double`.
pub fn build_m_number_string(e: &mut Engine, value: f32, text: u32, actor_budget: u32) {
    let budget = if crt::low_byte(actor_budget) != 0 {
        typed_call!(FAMILY, 0x004a_9100, self::actor_budget(e))
    } else {
        typed_call!(FAMILY, 0x004a_9050, area_budget(e))
    };
    let hundred = e.mem.f64(HUNDRED);
    let megabyte = e.mem.f64(MEGABYTE);
    let kilobyte = e.mem.f64(KILOBYTE);
    let value = value.to_bits();
    let budget = x87_store32(f64::from(budget));
    let percent = x87_store32(x87_div(
        x87_mul(x87_load32(value), hundred),
        x87_m32(budget),
    ));
    let budget = x87_store32(x87_div(x87_load32(budget), megabyte));
    let loaded = x87_load32(value);
    let (format, shown) = if loaded > megabyte {
        (
            FORMAT_MEGABYTES,
            x87_store32(x87_div(x87_load32(value), megabyte)),
        )
    } else if loaded > kilobyte {
        (
            FORMAT_KILOBYTES,
            x87_store32(x87_div(x87_load32(value), kilobyte)),
        )
    } else {
        (FORMAT_BYTES, value)
    };
    e.call(
        STRING_FORMAT,
        &args![
            text,
            format,
            x87_load32(percent),
            x87_load32(shown),
            x87_load32(budget)
        ],
    );
}

// Typed from 004a9240
/// A model's size score (cdecl): 0 for null; by its kind (`0043b230`): 1 for kind 3, for kinds 9,
/// 10, 0x16 and 0x17 the sum of the scores of the container's (slot +0x10) children (from the first
/// position, slot +8, through the next, slot +0xc, until -1 or a null child from slot +0x14 with a
/// 0x200-byte stack buffer), 10 for any other kind.
pub fn model_score(e: &mut Engine, object: u32) -> u32 {
    if object == 0 {
        return 0;
    }
    let kind = typed_call!(
        dispatch::FAMILY,
        0x0043_b230,
        dispatch::scene::first_controller(e, Ptr::new(object))
    )
    .addr();
    if kind == KIND_LEAF {
        return LEAF_SCORE;
    }
    if !KIND_CONTAINERS.contains(&kind) {
        return OTHER_SCORE;
    }
    let container = e.vcall(object, SLOT_CONTAINER, &[]).u32();
    e.with_stack(CHILD_BUFFER, |e, buffer| {
        let mut total = 0u32;
        let mut position = e.vcall(container, SLOT_FIRST, &[]).u32();
        while position != NO_POSITION {
            let child = e
                .vcall(container, SLOT_CHILD, &args![position, buffer])
                .u32();
            if child == 0 {
                break;
            }
            total = total.wrapping_add(typed_call!(FAMILY, 0x004a_9240, model_score(e, child)));
            position = e.vcall(container, SLOT_NEXT, &args![position]).u32();
        }
        total
    })
}

// ---- the scene-data array ----

/// Copies the 0x40-byte entry at `from` to `to`, a word at a time from the first (`REP MOVSD`).
fn copy_entry(e: &mut Engine, to: u32, from: u32) {
    for at in (0..SCENE_DATA_SIZE).step_by(4) {
        let word = e.mem.u32(from.wrapping_add(at));
        e.mem.set_u32(to.wrapping_add(at), word);
    }
}

/// The address of entry `index` of a buffer of 0x40-byte entries.
fn entry_address(buffer: u32, index: u32) -> u32 {
    buffer.wrapping_add(index << 6)
}

// Typed from 004a95b0
/// The address of the array's entry `index` (`thiscall`, `RET 4`; `006b30e0`).
pub fn entry_at(e: &mut Engine, this: u32, index: u32) -> u32 {
    typed_call!(
        pathing::FAMILY,
        0x006b_30e0,
        pathing::smoother_pov::link_at(e, Ptr::new(this), index)
    )
    .addr()
}

// Typed from 004a9690
/// Inserts the entry at `entry` at `index` of the array (`thiscall`, `RET 8`): at the size, an
/// append; in a full array, a buffer of the next capacity (slot +4) gets the entries before
/// `index`, an empty entry at it and the rest after, and replaces the old one (`006a8500`); else
/// the entries from `index` move up one and an empty entry is made at it. Then the size grows by
/// one and the entry is copied in.
pub fn insert_entry(e: &mut Engine, this: u32, index: u32, entry: u32) {
    if index == e.mem.u32(this.wrapping_add(SIZE)) {
        typed_call!(FAMILY, 0x004a_9a60, append_entry(e, this, entry));
        return;
    }
    if typed_call!(
        scene::FAMILY,
        0x0043_8b90,
        scene::helpers::array_is_full(e, Ptr::new(this))
    ) {
        let capacity = typed_call!(
            scene::FAMILY,
            0x009a_3910,
            scene::helpers::array_next_capacity(e, Ptr::new(this))
        );
        let buffer = e.vcall(this, SLOT_ALLOCATE, &args![capacity]).u32();
        let old = e.mem.u32(this.wrapping_add(BUFFER));
        typed_call!(
            FAMILY,
            0x004a_9b50,
            move_entries(e, this, buffer, old, index)
        );
        typed_call!(
            FAMILY,
            0x004a_9ab0,
            construct_entries(e, this, entry_address(buffer, index), 1)
        );
        let rest = e.mem.u32(this.wrapping_add(SIZE)).wrapping_sub(index);
        let old = e.mem.u32(this.wrapping_add(BUFFER));
        typed_call!(
            FAMILY,
            0x004a_9b50,
            move_entries(
                e,
                this,
                entry_address(buffer, index).wrapping_add(SCENE_DATA_SIZE),
                entry_address(old, index),
                rest
            )
        );
        typed_call!(
            pathing::FAMILY,
            0x006a_8500,
            pathing::search::free_data(e, Ptr::new(this))
        );
        e.mem.set_u32(this.wrapping_add(BUFFER), buffer);
        e.mem.set_u32(this.wrapping_add(CAPACITY), capacity);
    } else {
        let rest = e.mem.u32(this.wrapping_add(SIZE)).wrapping_sub(index);
        let buffer = e.mem.u32(this.wrapping_add(BUFFER));
        typed_call!(
            FAMILY,
            0x004a_9b50,
            move_entries(
                e,
                this,
                entry_address(buffer, index).wrapping_add(SCENE_DATA_SIZE),
                entry_address(buffer, index),
                rest
            )
        );
        let buffer = e.mem.u32(this.wrapping_add(BUFFER));
        typed_call!(
            FAMILY,
            0x004a_9ab0,
            construct_entries(e, this, entry_address(buffer, index), 1)
        );
    }
    let size = e.mem.u32(this.wrapping_add(SIZE)).wrapping_add(1);
    e.mem.set_u32(this.wrapping_add(SIZE), size);
    let buffer = e.mem.u32(this.wrapping_add(BUFFER));
    copy_entry(e, entry_address(buffer, index), entry);
}

// Typed from 004a9a60
/// Appends the entry at `entry` (`thiscall`, `RET 4`): the new index from `006b3fd0` (which grows
/// the array and its size), an empty entry made there and the entry copied over it. Answers the
/// index.
pub fn append_entry(e: &mut Engine, this: u32, entry: u32) -> u32 {
    let index = typed_call!(
        pathing::FAMILY,
        0x006b_3fd0,
        pathing::smoother_pov::link_index_of_new(e, Ptr::new(this))
    );
    let buffer = e.mem.u32(this.wrapping_add(BUFFER));
    typed_call!(
        FAMILY,
        0x004a_9ab0,
        construct_entries(e, this, entry_address(buffer, index), 1)
    );
    let buffer = e.mem.u32(this.wrapping_add(BUFFER));
    copy_entry(e, entry_address(buffer, index), entry);
    index
}

// Typed from 004a9ab0
/// Makes `count` empty entries from `first` (`thiscall`, `RET 8`, `this` unread): for each the
/// placement `new` (`006e6da0`) and, at a non-null address, the clear `004a7c80`.
pub fn construct_entries(e: &mut Engine, _this: u32, first: u32, count: u32) {
    for index in 0..count {
        let at = typed_call!(
            pathing::FAMILY,
            0x006e_6da0,
            pathing::placement_new::placement_new(e, SCENE_DATA_SIZE, entry_address(first, index))
        );
        if at != 0 {
            e.call(SCENE_DATA_CLEAR, &args![at]);
        }
    }
}

// Typed from 004a9b50
/// Moves `count` entries from `source` to `destination` (`thiscall`, `RET 0xc`, `this` unread), a
/// `memmove` of 0x40 bytes each: from the first when the destination is below, from the last when
/// it is above (the index counting down while it is a non-negative signed word), none when they are
/// the same.
pub fn move_entries(e: &mut Engine, _this: u32, destination: u32, source: u32, count: u32) {
    if count == 0 {
        return;
    }
    if destination < source {
        for index in 0..count {
            move_entry(e, destination, source, index);
        }
    } else if destination > source {
        let mut index = crt::signed(count.wrapping_sub(1));
        while index >= 0 {
            move_entry(e, destination, source, crt::unsigned(index));
            index -= 1;
        }
    }
}

/// [`move_entries`]' `memmove` of entry `index`.
fn move_entry(e: &mut Engine, destination: u32, source: u32, index: u32) {
    typed_call!(
        crt::FAMILY,
        0x00ec_7230,
        crt::mem::memmove(
            e,
            entry_address(destination, index),
            entry_address(source, index),
            SCENE_DATA_SIZE
        )
    );
}

// Typed from 004a9d80
/// The array's constructor (`thiscall`): its vtable, then [`array_init`] with nothing reserved.
/// Answers `this`.
pub fn array_construct(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(this, ARRAY_VTABLE);
    typed_call!(FAMILY, 0x004a_9e00, array_init(e, this, 0, 0));
    this
}

// Typed from 004a9db0
/// The array's scalar deleting destructor (`thiscall`, `RET 4`): [`array_destruct`], then
/// `operator delete` when bit 0 of `flags` is set. Answers `this`.
pub fn array_delete(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x004a_9de0, array_destruct(e, this));
    delete_if(e, this, flags);
    this
}

// Typed from 004a9de0
/// The array's destructor body (`thiscall`): its vtable, then `008454f0(this, 1)` (the entries and
/// the buffer freed).
pub fn array_destruct(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, ARRAY_VTABLE);
    typed_call!(
        dispatch::FAMILY,
        0x0084_54f0,
        dispatch::refs::array_clear(e, Ptr::new(this), 1)
    );
}

// Typed from 004a9e00
/// The array's set-up (`thiscall`, `RET 8`: the reserve, the size): empty; `max(reserve, size)`
/// entries allocated (slot +4) when not 0; with a size, that many empty entries made and the size
/// set.
pub fn array_init(e: &mut Engine, this: u32, reserve: u32, size: u32) {
    e.mem.set_u32(this.wrapping_add(BUFFER), 0);
    e.mem.set_u32(this.wrapping_add(SIZE), 0);
    e.mem.set_u32(this.wrapping_add(CAPACITY), 0);
    let reserve = reserve.max(size);
    if reserve != 0 {
        let buffer = e.vcall(this, SLOT_ALLOCATE, &args![reserve]).u32();
        e.mem.set_u32(this.wrapping_add(BUFFER), buffer);
        e.mem.set_u32(this.wrapping_add(CAPACITY), reserve);
    }
    if size != 0 {
        let buffer = e.mem.u32(this.wrapping_add(BUFFER));
        typed_call!(
            FAMILY,
            0x004a_9ab0,
            construct_entries(e, this, buffer, size)
        );
        e.mem.set_u32(this.wrapping_add(SIZE), size);
    }
}

// ---- the maps ----

/// The `NiTMapBase` constructors' body: the vtable, the bucket count (+4), the item count 0
/// (+0xc), a bucket array of `4 * buckets` bytes (`00aa1070`, +8) cleared. Answers `this`.
fn map_base_construct(e: &mut Engine, this: u32, vtable: u32, buckets: u32) -> u32 {
    e.mem.set_u32(this, vtable);
    e.mem.set_u32(this.wrapping_add(BUCKETS), buckets);
    e.mem.set_u32(this.wrapping_add(COUNT), 0);
    let size = e.mem.u32(this.wrapping_add(BUCKETS)) << 2;
    let table = e.call(ALLOCATE, &args![size]).u32();
    e.mem.set_u32(this.wrapping_add(TABLE), table);
    let table = e.mem.u32(this.wrapping_add(TABLE));
    let size = e.mem.u32(this.wrapping_add(BUCKETS)) << 2;
    clear(e, table, size);
    this
}

/// The `NiTMapBase` destructor bodies' body: the vtable, the map emptied (`00438af0`), the bucket
/// array freed (`00aa10f0`).
fn map_base_destruct(e: &mut Engine, this: u32, vtable: u32) {
    e.mem.set_u32(this, vtable);
    e.call(MAP_REMOVE_ALL, &args![this]);
    let table = e.mem.u32(this.wrapping_add(TABLE));
    e.call(DEALLOCATE, &args![table]);
}

/// The `NiTMap` destructor bodies' start: the vtable, the map emptied (`00438af0`).
fn map_destruct_start(e: &mut Engine, this: u32, vtable: u32) {
    e.mem.set_u32(this, vtable);
    e.call(MAP_REMOVE_ALL, &args![this]);
}

// Typed from 004a95d0
/// `NiTMap<NiTexture *, TEX_USER_DATA *>`'s constructor (`thiscall`, `RET 4`: the bucket count):
/// the base's, then its vtable. Answers `this`.
pub fn texture_data_map_construct(e: &mut Engine, this: u32, buckets: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x004a_97e0,
        texture_data_map_base_construct(e, this, buckets)
    );
    e.mem.set_u32(this, TEXTURE_DATA_MAP_VTABLE);
    this
}

// Typed from 004a9600
/// `NiTMap<TESObjectCELL *, bool>`'s constructor (`thiscall`, `RET 4`: the bucket count): the
/// base's, then its vtable. Answers `this`.
pub fn cell_map_construct(e: &mut Engine, this: u32, buckets: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x004a_98e0,
        cell_map_base_construct(e, this, buckets)
    );
    e.mem.set_u32(this, CELL_MAP_VTABLE);
    this
}

// Typed from 004a9630
/// `NiTMap<NiTexture *, TEX_USER_DATA *>`'s scalar deleting destructor (`thiscall`, `RET 4`): its
/// destructor body (`004a9850`), then `operator delete` when bit 0 of `flags` is set. Answers
/// `this`.
pub fn texture_data_map_delete(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(
        scene::FAMILY,
        0x004a_9850,
        scene::string_maps::texture_map_destruct(e, Ptr::new(this))
    );
    delete_if(e, this, flags);
    this
}

// Typed from 004a9660
/// `NiTMap<TESObjectCELL *, bool>`'s scalar deleting destructor (`thiscall`, `RET 4`): its
/// destructor body, then `operator delete` when bit 0 of `flags` is set. Answers `this`.
pub fn cell_map_delete(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x004a_9970, cell_map_destruct(e, this));
    delete_if(e, this, flags);
    this
}

// Typed from 004a97e0
/// `NiTMapBase<..., NiTexture *, TEX_USER_DATA *>`'s constructor (`thiscall`, `RET 4`: the bucket
/// count). Answers `this`.
pub fn texture_data_map_base_construct(e: &mut Engine, this: u32, buckets: u32) -> u32 {
    map_base_construct(e, this, TEXTURE_DATA_MAP_BASE_VTABLE, buckets)
}

// Typed from 004a98e0
/// `NiTMapBase<..., TESObjectCELL *, bool>`'s constructor (`thiscall`, `RET 4`: the bucket count).
/// Answers `this`.
pub fn cell_map_base_construct(e: &mut Engine, this: u32, buckets: u32) -> u32 {
    map_base_construct(e, this, CELL_MAP_BASE_VTABLE, buckets)
}

// Typed from 004a9970
/// `NiTMap<TESObjectCELL *, bool>`'s destructor body (`thiscall`): its vtable, the map emptied,
/// then the base's destructor body (`004a99d0`).
pub fn cell_map_destruct(e: &mut Engine, this: u32) {
    map_destruct_start(e, this, CELL_MAP_VTABLE);
    typed_call!(
        scene::FAMILY,
        0x004a_99d0,
        scene::string_maps::cell_map_base_destruct(e, Ptr::new(this))
    );
}

// Typed from 004a9a00
/// `NiTMapBase<..., NiTexture *, TEX_USER_DATA *>`'s scalar deleting destructor (`thiscall`,
/// `RET 4`): its destructor body (`004a98b0`), then `operator delete` when bit 0 of `flags` is set.
/// Answers `this`.
pub fn texture_data_map_base_delete(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(
        scene::FAMILY,
        0x004a_98b0,
        scene::string_maps::texture_map_base_destruct(e, Ptr::new(this))
    );
    delete_if(e, this, flags);
    this
}

// Typed from 004a9a30
/// `NiTMapBase<..., TESObjectCELL *, bool>`'s scalar deleting destructor (`thiscall`, `RET 4`): its
/// destructor body (`004a99d0`), then `operator delete` when bit 0 of `flags` is set. Answers
/// `this`.
pub fn cell_map_base_delete(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(
        scene::FAMILY,
        0x004a_99d0,
        scene::string_maps::cell_map_base_destruct(e, Ptr::new(this))
    );
    delete_if(e, this, flags);
    this
}

// Typed from 004a9bf0
/// `NiTMap<NiTexture *, bool>`'s constructor (`thiscall`, `RET 4`: the bucket count): the base's,
/// then its vtable. Answers `this`.
pub fn texture_flag_map_construct(e: &mut Engine, this: u32, buckets: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x004a_9c50,
        texture_flag_map_base_construct(e, this, buckets)
    );
    e.mem.set_u32(this, TEXTURE_FLAG_MAP_VTABLE);
    this
}

// Typed from 004a9c20
/// `NiTMap<NiTexture *, bool>`'s scalar deleting destructor (`thiscall`, `RET 4`): its destructor
/// body, then `operator delete` when bit 0 of `flags` is set. Answers `this`.
pub fn texture_flag_map_delete(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x004a_9cc0, texture_flag_map_destruct(e, this));
    delete_if(e, this, flags);
    this
}

// Typed from 004a9c50
/// `NiTMapBase<..., NiTexture *, bool>`'s constructor (`thiscall`, `RET 4`: the bucket count).
/// Answers `this`.
pub fn texture_flag_map_base_construct(e: &mut Engine, this: u32, buckets: u32) -> u32 {
    map_base_construct(e, this, TEXTURE_FLAG_MAP_BASE_VTABLE, buckets)
}

// Typed from 004a9cc0
/// `NiTMap<NiTexture *, bool>`'s destructor body (`thiscall`): its vtable, the map emptied, then
/// the base's destructor body.
pub fn texture_flag_map_destruct(e: &mut Engine, this: u32) {
    map_destruct_start(e, this, TEXTURE_FLAG_MAP_VTABLE);
    typed_call!(FAMILY, 0x004a_9d20, texture_flag_map_base_destruct(e, this));
}

// Typed from 004a9d20
/// `NiTMapBase<..., NiTexture *, bool>`'s destructor body (`thiscall`).
pub fn texture_flag_map_base_destruct(e: &mut Engine, this: u32) {
    map_base_destruct(e, this, TEXTURE_FLAG_MAP_BASE_VTABLE);
}

// Typed from 004a9d50
/// `NiTMapBase<..., NiTexture *, bool>`'s scalar deleting destructor (`thiscall`, `RET 4`): its
/// destructor body, then `operator delete` when bit 0 of `flags` is set. Answers `this`.
pub fn texture_flag_map_base_delete(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x004a_9d20, texture_flag_map_base_destruct(e, this));
    delete_if(e, this, flags);
    this
}

// Typed from 004a9e90
/// `NiTMap<TESActorBase *, bool>`'s constructor (`thiscall`, `RET 4`: the bucket count): the
/// base's, then its vtable. Answers `this`.
pub fn actor_map_construct(e: &mut Engine, this: u32, buckets: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x004a_9ef0,
        actor_map_base_construct(e, this, buckets)
    );
    e.mem.set_u32(this, ACTOR_MAP_VTABLE);
    this
}

// Typed from 004a9ec0
/// `NiTMap<TESActorBase *, bool>`'s scalar deleting destructor (`thiscall`, `RET 4`): its
/// destructor body, then `operator delete` when bit 0 of `flags` is set. Answers `this`.
pub fn actor_map_delete(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x004a_9f60, actor_map_destruct(e, this));
    delete_if(e, this, flags);
    this
}

// Typed from 004a9ef0
/// `NiTMapBase<..., TESActorBase *, bool>`'s constructor (`thiscall`, `RET 4`: the bucket count).
/// Answers `this`.
pub fn actor_map_base_construct(e: &mut Engine, this: u32, buckets: u32) -> u32 {
    map_base_construct(e, this, ACTOR_MAP_BASE_VTABLE, buckets)
}

// Typed from 004a9f60
/// `NiTMap<TESActorBase *, bool>`'s destructor body (`thiscall`): its vtable, the map emptied, then
/// the base's destructor body.
pub fn actor_map_destruct(e: &mut Engine, this: u32) {
    map_destruct_start(e, this, ACTOR_MAP_VTABLE);
    typed_call!(FAMILY, 0x004a_9fc0, actor_map_base_destruct(e, this));
}

// Typed from 004a9fc0
/// `NiTMapBase<..., TESActorBase *, bool>`'s destructor body (`thiscall`).
pub fn actor_map_base_destruct(e: &mut Engine, this: u32) {
    map_base_destruct(e, this, ACTOR_MAP_BASE_VTABLE);
}

// Typed from 004a9ff0
/// `NiTMapBase<..., TESActorBase *, bool>`'s scalar deleting destructor (`thiscall`, `RET 4`): its
/// destructor body, then `operator delete` when bit 0 of `flags` is set. Answers `this`.
pub fn actor_map_base_delete(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x004a_9fc0, actor_map_base_destruct(e, this));
    delete_if(e, this, flags);
    this
}

// Typed from 004aa020
/// `NiTMap<int, int>`'s constructor (`thiscall`, `RET 4`: the bucket count): the base's, then its
/// vtable. Answers `this`.
pub fn int_map_construct(e: &mut Engine, this: u32, buckets: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x004a_a080,
        int_map_base_construct(e, this, buckets)
    );
    e.mem.set_u32(this, INT_MAP_VTABLE);
    this
}

// Typed from 004aa050
/// `NiTMap<int, int>`'s scalar deleting destructor (`thiscall`, `RET 4`): its destructor body, then
/// `operator delete` when bit 0 of `flags` is set. Answers `this`.
pub fn int_map_delete(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x004a_a0f0, int_map_destruct(e, this));
    delete_if(e, this, flags);
    this
}

// Typed from 004aa080
/// `NiTMapBase<..., int, int>`'s constructor (`thiscall`, `RET 4`: the bucket count). Answers
/// `this`.
pub fn int_map_base_construct(e: &mut Engine, this: u32, buckets: u32) -> u32 {
    map_base_construct(e, this, INT_MAP_BASE_VTABLE, buckets)
}

// Typed from 004aa0f0
/// `NiTMap<int, int>`'s destructor body (`thiscall`): its vtable, the map emptied, then the base's
/// destructor body.
pub fn int_map_destruct(e: &mut Engine, this: u32) {
    map_destruct_start(e, this, INT_MAP_VTABLE);
    typed_call!(FAMILY, 0x004a_a150, int_map_base_destruct(e, this));
}

// Typed from 004aa150
/// `NiTMapBase<..., int, int>`'s destructor body (`thiscall`).
pub fn int_map_base_destruct(e: &mut Engine, this: u32) {
    map_base_destruct(e, this, INT_MAP_BASE_VTABLE);
}

// Typed from 004aa180
/// `NiTMapBase<..., int, int>`'s scalar deleting destructor (`thiscall`, `RET 4`): its destructor
/// body, then `operator delete` when bit 0 of `flags` is set. Answers `this`.
pub fn int_map_base_delete(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x004a_a150, int_map_base_destruct(e, this));
    delete_if(e, this, flags);
    this
}

// Typed from 004aa1b0
/// `NiTMap<ShadowSceneLight *, int>`'s constructor (`thiscall`, `RET 4`: the bucket count): the
/// base's, then its vtable. Answers `this`.
pub fn light_map_construct(e: &mut Engine, this: u32, buckets: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x004a_a210,
        light_map_base_construct(e, this, buckets)
    );
    e.mem.set_u32(this, LIGHT_MAP_VTABLE);
    this
}

// Typed from 004aa1e0
/// `NiTMap<ShadowSceneLight *, int>`'s scalar deleting destructor (`thiscall`, `RET 4`): its
/// destructor body, then `operator delete` when bit 0 of `flags` is set. Answers `this`.
pub fn light_map_delete(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x004a_a280, light_map_destruct(e, this));
    delete_if(e, this, flags);
    this
}

// Typed from 004aa210
/// `NiTMapBase<..., ShadowSceneLight *, int>`'s constructor (`thiscall`, `RET 4`: the bucket
/// count). Answers `this`.
pub fn light_map_base_construct(e: &mut Engine, this: u32, buckets: u32) -> u32 {
    map_base_construct(e, this, LIGHT_MAP_BASE_VTABLE, buckets)
}

// Typed from 004aa280
/// `NiTMap<ShadowSceneLight *, int>`'s destructor body (`thiscall`): its vtable, the map emptied,
/// then the base's destructor body.
pub fn light_map_destruct(e: &mut Engine, this: u32) {
    map_destruct_start(e, this, LIGHT_MAP_VTABLE);
    typed_call!(FAMILY, 0x004a_a2e0, light_map_base_destruct(e, this));
}

// Typed from 004aa2e0
/// `NiTMapBase<..., ShadowSceneLight *, int>`'s destructor body (`thiscall`).
pub fn light_map_base_destruct(e: &mut Engine, this: u32) {
    map_base_destruct(e, this, LIGHT_MAP_BASE_VTABLE);
}

// Typed from 004aa310
/// `NiTMapBase<..., ShadowSceneLight *, int>`'s scalar deleting destructor (`thiscall`, `RET 4`):
/// its destructor body, then `operator delete` when bit 0 of `flags` is set. Answers `this`.
pub fn light_map_base_delete(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x004a_a2e0, light_map_base_destruct(e, this));
    delete_if(e, this, flags);
    this
}
