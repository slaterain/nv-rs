//! The differential test of `BGSSceneInfo`'s unit (`engine_typed::forms::scene_info`) against its
//! translation (`bgssceneinfo.rs`).
//!
//! The natives the unit calls run as themselves: the leaves, the list walk, the settings, the
//! scene graph's getters and casts (over `NiRTTI` chains the world builds), the property lookup,
//! the lights' walk, the shadow scene node's light lookup, the extra data lookup, the light map's
//! lookup and set, the reference map's constructor and destructor body, the array helpers, the
//! folded `NiTMapBase` destructor bodies, `memset`, `memmove`, `_strnicmp` and `operator delete`.
//! The objects are blocks with the fields each test sets; a generic class answers each virtual
//! slot with the word the object holds for it, and the array, the container and the light map
//! carry their own vtables.
//!
//! What stands in: the memory manager and the bucket allocator, the interlocked imports, the maps'
//! `RemoveAll`, `GetAt` and `SetAt` (a table of pairs keyed by the map's vtable), the data
//! handler's addons, the name holder's test, the model loader (models from a list per case), its
//! rejection test and release, the string copy, append and format, the scene-data clear, the
//! cell's first object, the geometry data's getters, the node's name, the addon index, the deleted
//! test, the animated forms list's contains and add, the reference's extra list, the form type,
//! the node's owner, the additional geometry data and its streams, the `TES` update, the
//! worldspace's parent test, the array's element destructor.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf::LEAVES;
use engine_typed::ai::AI;
use engine_typed::ai_queries::AI_QUERIES;
use engine_typed::cell_refs::CELL_REFS;
use engine_typed::crt::CRT;
use engine_typed::dispatch::DISPATCH;
use engine_typed::distant_terrain::DISTANT_TERRAIN;
use engine_typed::draw::DRAW;
use engine_typed::draw_f::DRAW_F;
use engine_typed::extra_data::EXTRA_DATA;
use engine_typed::forms::{scene_info, FORMS};
use engine_typed::game_update::GAME_UPDATE;
use engine_typed::multibound::MULTIBOUND;
use engine_typed::pathing::PATHING;
use engine_typed::render::RENDER;
use engine_typed::save::SAVE;
use engine_typed::scene::SCENE;
use engine_typed::scene_node::SCENE_NODE;

/// Where the stand-ins find their answers and keep what they were handed.
const CONTROL: u32 = 0x0350_0000;
/// Answer words, by index.
const A_ADDON_COUNT: u32 = 0;
const A_LOADS: u32 = 1;
const A_UPDATES: u32 = 2;
const A_PAIRS: u32 = 3;
const A_DESTROYED: u32 = 4;
/// The data handler's addons, by index.
const ADDONS: u32 = CONTROL + 0x100;
/// The models the loader answers, by load.
const MODELS: u32 = CONTROL + 0x200;
/// The maps' pairs: the map's vtable, the key and the value.
const PAIRS: u32 = CONTROL + 0x400;
/// The vtables: the generic class, the container, the light map; the scene-data array's is the
/// exe's (its destructor stores it).
const VTABLES: u32 = 0x0353_0000;
const GENERIC: u32 = VTABLES;
const ARRAY: u32 = 0x0101_edac;
const CONTAINER: u32 = VTABLES + 0x500;
const LIGHT_MAP_VT: u32 = VTABLES + 0x600;
/// The tags the other global maps carry as their vtables.
const ACTOR_MAP_VT: u32 = VTABLES + 0x700;
const TEXTURE_TRACKER_VT: u32 = VTABLES + 0x704;
/// Stand-in function addresses: the generic slot `s` holds `VT_FN + s`, the others theirs.
const VT_FN: u32 = 0x00fe_0000;
const ARRAY_FN: u32 = 0x00fe_1000;
const CONTAINER_FN: u32 = 0x00fe_1100;
const LIGHT_MAP_FN: u32 = 0x00fe_1200;
/// A generic object's size and where its slots' answers start.
const OBJECT_SIZE: u32 = 0x600;
const ANSWERS: u32 = 0x300;

// The exe's globals.
const TES: u32 = 0x011d_ea10;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const MODEL_LOADER: u32 = 0x011c_3b3c;
const CLEAR_TEXTURE_TRACKER: u32 = 0x0118_868c;
const INCLUDE_ADDONS: u32 = 0x0118_868d;
const ADDON_NODES: u32 = 0x011c_5ab4;
const ACTOR_MAP: u32 = 0x011c_5be8;
const LIGHT_MAP: u32 = 0x011c_5ad0;
const TEXTURE_TRACKER: u32 = 0x011c_5c40;
const ANIMATED_FORMS: u32 = 0x011c_5b30;
const SHADOW_SCENE_NODES: u32 = 0x011f_91c8;
const EXTRA_DIRTY: u32 = 0x011c_38e4;
// The settings.
const LIGHT_EXCESS_GEOMETRY: u32 = 0x011c_5a90;
const AREA_BUDGET: u32 = 0x011c_5b20;
const WASTELAND_ADJUSTMENT: u32 = 0x011c_5ae0;
const CITY_ADJUSTMENT: u32 = 0x011c_5c04;
const ACTOR_BUDGET: u32 = 0x011c_59e0;
// The constants and texts.
const HUNDRED: u32 = 0x0101_7a40;
const KILOBYTE: u32 = 0x0101_ecb8;
const MEGABYTE: u32 = 0x0101_ece0;
const FURNITURE_MARKER: u32 = 0x0101_ec6c;
const MESHES: u32 = 0x0101_6fac;
// The `NiRTTI`s the casts name.
const TYPE_ADDON_NODE: u32 = 0x0120_2de8;
const TYPE_ADDON_ROOT: u32 = 0x011f_4428;
const TYPE_LIGHT: u32 = 0x011f_4a28;
const TYPE_ACTOR: u32 = 0x0120_24e0;
const TYPE_DECAL_PARENT: u32 = 0x011c_7d34;

// The virtual slots the unit calls.
const SLOT_RTTI: u32 = 8;
const SLOT_AS_NODE: u32 = 0xc;
const SLOT_REFERENCE_NODE: u32 = 0x10;
const SLOT_NAME_TEXT: u32 = 0x14;
const SLOT_AS_GEOMETRY: u32 = 0x18;
const SLOT_GEOMETRY_DATA: u32 = 0x1c;
const SLOT_PROPERTY_KIND: u32 = 0x8c;
const SLOT_VERTEX_COUNT: u32 = 0x90;
const SLOT_OWNER: u32 = 0x1d0;

// The fields the stand-ins and natives read.
const SCENE_DATA_SIZE: u32 = 0x40;
const INNER_DATA: u32 = 0xb8;
const NODE_CHILDREN: u32 = 0x9c;
const REFERENCE: u32 = 0xcc;
const NODE_OWNER_AT: u32 = 0xe0;
const ADDITIONAL_AT: u32 = 0xe8;
const ADDON_INDEX_AT: u32 = 0xf0;
const NAME_AT: u32 = 8;
const EXTRA_LIST: u32 = 0x44;

struct Draw(u32);

impl Draw {
    fn next(&mut self, n: u32) -> u32 {
        self.0 = self.0.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (self.0 >> 16) % n
    }
}

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn none(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn answer(e: &Engine, k: u32) -> u32 {
    e.mem.u32(CONTROL + 4 * k)
}

fn set_answer(e: &mut Engine, k: u32, value: u32) {
    e.mem.set_u32(CONTROL + 4 * k, value);
}

/// `n` bytes of `0x6b`.
fn block(e: &mut Engine, n: u32) -> u32 {
    let b = e.mem.alloc(n);
    for i in 0..n {
        e.mem.set_u8(b + i, 0x6b);
    }
    b
}

/// A zeroed block.
fn zeroed(e: &mut Engine, n: u32) -> u32 {
    let b = e.mem.alloc(n);
    e.mem.zero(b, n);
    b
}

/// A heap block with its size in the word before it.
fn heap_block(e: &mut Engine, size: u32) -> u32 {
    let b = e.mem.alloc(size.max(1) + 4);
    e.mem.set_u32(b, size);
    b + 4
}

/// A generic object: zeroed, every slot answering 0 until [`set_slot`].
fn object(e: &mut Engine) -> u32 {
    let o = zeroed(e, OBJECT_SIZE);
    e.mem.set_u32(o, GENERIC);
    o
}

/// What `object`'s slot `slot` answers.
fn set_slot(e: &mut Engine, object: u32, slot: u32, value: u32) {
    e.mem.set_u32(object + ANSWERS + slot, value);
}

/// A list of `items`: nodes of the item (+0) and the next node (+4), the last item followed by an
/// empty node.
fn item_list(e: &mut Engine, items: &[u32]) -> u32 {
    let mut next = zeroed(e, 8);
    for &item in items.iter().rev() {
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, item);
        e.mem.set_u32(node + 4, next);
        next = node;
    }
    next
}

/// A list the cell count walks: a word holding the first node, each node its next (+0) and its
/// item (+8).
fn position_list(e: &mut Engine, holder: u32, items: &[u32]) {
    let mut next = 0;
    for &item in items.iter().rev() {
        let node = block(e, 0xc);
        e.mem.set_u32(node, next);
        e.mem.set_u32(node + 8, item);
        next = node;
    }
    e.mem.set_u32(holder, next);
}

/// A node's children (`NiTObjectArray` at +0x9c: the buffer at +4, the count's 16 bits at +0xa).
fn children(e: &mut Engine, node: u32, items: &[u32]) {
    let buffer = e.mem.alloc(4 * items.len().max(1) as u32);
    for (i, &item) in (0u32..).zip(items) {
        e.mem.set_u32(buffer + 4 * i, item);
    }
    e.mem.set_u32(node + NODE_CHILDREN + 4, buffer);
    e.mem
        .set_u16(node + NODE_CHILDREN + 0xa, items.len() as u16);
}

/// The scene info: its vtable and sixteen counters drawn.
fn scene_info(e: &mut Engine, d: &mut Draw) -> u32 {
    let info = block(e, 4 + SCENE_DATA_SIZE);
    e.mem.set_u32(info, 0x0101_ec68);
    for i in 0..16 {
        let value = d.next(0x100);
        e.mem.set_u32(info + 4 + 4 * i, value);
    }
    info
}

/// The scene-data array at `at`: its vtable, `size` entries of drawn counters in a buffer of
/// `capacity`.
fn scene_array(e: &mut Engine, at: u32, size: u32, capacity: u32, d: &mut Draw) {
    e.mem.set_u32(at, ARRAY);
    let buffer = if capacity == 0 {
        0
    } else {
        heap_block(e, capacity * SCENE_DATA_SIZE)
    };
    for i in 0..capacity * 16 {
        let value = if i < size * 16 { d.next(0x40) } else { 0x6b6b };
        e.mem.set_u32(buffer + 4 * i, value);
    }
    e.mem.set_u32(at + 4, buffer);
    e.mem.set_u32(at + 8, size);
    e.mem.set_u32(at + 0xc, capacity);
}

/// The index of the pair of `tag` and `key`, if any.
fn pair_index(e: &Engine, tag: u32, key: u32) -> Option<u32> {
    (0..answer(e, A_PAIRS))
        .find(|i| e.mem.u32(PAIRS + 12 * i) == tag && e.mem.u32(PAIRS + 12 * i + 4) == key)
}

/// The globals, the vtables, the `NiRTTI` chains and the stand-ins.
fn world(e: &mut Engine) {
    e.map(CONTROL, 0x1000);
    e.map(VTABLES, 0x1000);
    for page in [
        0x0101_5000,
        0x0101_6000,
        0x0101_7000,
        0x0101_e000,
        0x0118_8000,
        0x011c_3000,
        0x011c_5000,
        0x011c_7000,
        0x011d_e000,
        0x011f_4000,
        0x011f_6000,
        0x011f_9000,
        0x0120_2000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f64(HUNDRED, 100.0);
    e.mem.set_f64(KILOBYTE, 1024.0);
    e.mem.set_f64(MEGABYTE, 1_048_576.0);
    e.mem.set_cstr(FURNITURE_MARKER, b"FurnitureMarker");
    e.mem.set_cstr(MESHES, b"Meshes\\");
    e.mem.set_u32(ACTOR_MAP, ACTOR_MAP_VT);
    e.mem.set_u32(TEXTURE_TRACKER, TEXTURE_TRACKER_VT);
    e.mem.set_u32(EXTRA_DIRTY, 1);

    // The generic class: each slot answers the object's word for it.
    for slot in (0..0x200).step_by(4) {
        e.mem.set_u32(GENERIC + slot, VT_FN + slot);
        e.register_double(VT_FN + slot, move |e, a| {
            ret(e.mem.u32(a[0] + ANSWERS + slot))
        });
    }
    // The array: its allocate (a buffer of that many entries), free and reallocate (a buffer of
    // the capacity with the old entries).
    for slot in [4, 8, 0xc] {
        e.mem.set_u32(ARRAY + slot, ARRAY_FN + slot);
    }
    e.register(ARRAY_FN + 4, |e, a| {
        ret(heap_block(e, a[1] * SCENE_DATA_SIZE))
    });
    e.register(ARRAY_FN + 8, none);
    e.register(ARRAY_FN + 0xc, |e, a| {
        let grown = heap_block(e, a[2] * SCENE_DATA_SIZE);
        let old = e.mem.u32(a[1] - 4).min(a[2] * SCENE_DATA_SIZE);
        for i in 0..old {
            let b = e.mem.u8(a[1] + i);
            e.mem.set_u8(grown + i, b);
        }
        ret(grown)
    });
    // The container: the first position (0, or -1 when empty), the next (-1 past the count at
    // +0x3c) and the child at a position (the words from +0x40), the position put in the buffer.
    e.mem.set_u32(CONTAINER + 8, CONTAINER_FN + 8);
    e.mem.set_u32(CONTAINER + 0xc, CONTAINER_FN + 0xc);
    e.mem.set_u32(CONTAINER + 0x14, CONTAINER_FN + 0x14);
    e.register(CONTAINER_FN + 8, |e, a| {
        ret(if e.mem.u32(a[0] + 0x3c) == 0 {
            u32::MAX
        } else {
            0
        })
    });
    e.register(CONTAINER_FN + 0xc, |e, a| {
        let next = a[1] + 1;
        ret(if next < e.mem.u32(a[0] + 0x3c) {
            next
        } else {
            u32::MAX
        })
    });
    e.register(CONTAINER_FN + 0x14, |e, a| {
        e.mem.set_u32(a[2], a[1]);
        ret(e.mem.u32(a[0] + 0x40 + 4 * a[1]))
    });
    // The light map: 8 buckets by the key's low bits, the key test, the value set, a new item.
    e.mem.set_u32(LIGHT_MAP, LIGHT_MAP_VT);
    e.mem.set_u32(LIGHT_MAP + 4, 8);
    let table = zeroed(e, 0x20);
    e.mem.set_u32(LIGHT_MAP + 8, table);
    e.mem.set_u32(LIGHT_MAP + 0xc, 0);
    for slot in [4, 8, 0xc, 0x14] {
        e.mem.set_u32(LIGHT_MAP_VT + slot, LIGHT_MAP_FN + slot);
    }
    e.register(LIGHT_MAP_FN + 4, |_, a| ret(a[1] & 7));
    e.register(LIGHT_MAP_FN + 8, |_, a| ret(u32::from(a[1] == a[2])));
    e.register(LIGHT_MAP_FN + 0xc, |e, a| {
        e.mem.set_u32(a[1] + 4, a[2]);
        e.mem.set_u32(a[1] + 8, a[3]);
        ret(0)
    });
    e.register(LIGHT_MAP_FN + 0x14, |e, _| ret(zeroed(e, 0xc)));

    // The memory manager and the bucket allocator.
    e.register(0x00aa_3e40, |e, a| ret(heap_block(e, a[1])));
    e.register(0x00aa_4060, none);
    e.register(0x00aa_1070, |e, a| ret(heap_block(e, a[0])));
    e.register(0x00aa_10f0, none);
    // The interlocked imports and the thread id.
    e.register(0x00fd_f1c0, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(0x00fd_f1c4, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(0x00fd_f1bc, |e, a| {
        let old = e.mem.u32(a[0]);
        if old == a[2] {
            e.mem.set_u32(a[0], a[1]);
        }
        ret(old)
    });
    e.register(0x00fd_f1d0, |_, _| ret(0x1234));

    // The maps' `RemoveAll`, `GetAt` (the value's byte into the out word) and `SetAt`.
    e.register(0x0043_8af0, |e, a| {
        let tag = e.mem.u32(a[0]);
        let mut kept = 0;
        for i in 0..answer(e, A_PAIRS) {
            if e.mem.u32(PAIRS + 12 * i) != tag {
                for k in 0..3 {
                    let word = e.mem.u32(PAIRS + 12 * i + 4 * k);
                    e.mem.set_u32(PAIRS + 12 * kept + 4 * k, word);
                }
                kept += 1;
            }
        }
        set_answer(e, A_PAIRS, kept);
        ret(0)
    });
    e.register(0x0057_c850, |e, a| {
        let tag = e.mem.u32(a[0]);
        match pair_index(e, tag, a[1]) {
            Some(i) => {
                let value = e.mem.u32(PAIRS + 12 * i + 8);
                e.mem.set_u8(a[2], value as u8);
                ret(1)
            }
            None => ret(0),
        }
    });
    e.register(0x0084_d310, |e, a| {
        let tag = e.mem.u32(a[0]);
        let i = pair_index(e, tag, a[1]).unwrap_or_else(|| {
            let n = answer(e, A_PAIRS);
            set_answer(e, A_PAIRS, n + 1);
            n
        });
        e.mem.set_u32(PAIRS + 12 * i, tag);
        e.mem.set_u32(PAIRS + 12 * i + 4, a[1]);
        e.mem.set_u32(PAIRS + 12 * i + 8, a[2]);
        ret(0)
    });

    // The data handler's addon count and addons; the name holder's test (its word +4).
    e.register(0x0045_a120, |e, _| ret(answer(e, A_ADDON_COUNT)));
    e.register(0x0046_17e0, |e, a| ret(e.mem.u32(ADDONS + 4 * a[1])));
    e.register(0x0048_cee0, |e, a| ret(u32::from(e.mem.u32(a[0] + 4) != 0)));
    // The model loader: the next model of the list; its rejection (bit 0 of +0x10); the release.
    e.register(0x0044_7080, |e, _| {
        let n = answer(e, A_LOADS);
        set_answer(e, A_LOADS, n + 1);
        ret(e.mem.u32(MODELS + 4 * n))
    });
    e.register(0x00c5_11f0, |e, a| ret(e.mem.u32(a[0] + 0x10) & 1));
    e.register(0x0045_a5e0, none);
    // The string copy and append (the buffer, its size, the text) and the format (its words into
    // the text).
    e.register(0x0040_6d30, |e, a| {
        let text = e.mem.cstr(a[2]);
        e.mem.set_cstr(a[0], &text);
        ret(a[0])
    });
    e.register(0x0040_6d50, |e, a| {
        let mut text = e.mem.cstr(a[0]);
        text.extend_from_slice(&e.mem.cstr(a[2]));
        e.mem.set_cstr(a[0], &text);
        ret(a[0])
    });
    e.register(0x0040_6f60, |e, a| {
        for (i, &word) in (0u32..).zip(&a[1..8]) {
            e.mem.set_u32(a[0] + 4 * i, word);
        }
        ret(0)
    });
    // The scene-data clear.
    e.register(0x004a_7c80, |e, a| {
        e.mem.zero(a[0], SCENE_DATA_SIZE);
        ret(a[0])
    });
    // The cell's first object (+0x5c); the geometry data's UV test (+0x30), normals (+0x24) and
    // vertices (+0x34).
    e.register(0x0054_5710, |e, a| ret(e.mem.u32(a[0] + 0x5c)));
    e.register(0x0049_ec60, |e, a| ret(e.mem.u32(a[0] + 0x30)));
    e.register(0x0059_bb30, |e, a| ret(e.mem.u32(a[0] + 0x24)));
    e.register(0x004a_1ff0, |e, a| ret(e.mem.u32(a[0] + 0x34)));
    // The node's name (the slot's word), its addon index, its owner.
    e.register(0x0043_b1b0, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x009e_e040, |e, a| ret(e.mem.u32(a[0] + ADDON_INDEX_AT)));
    e.register(0x004a_8b00, |e, a| ret(e.mem.u32(a[0] + NODE_OWNER_AT)));
    // The deleted test (bit 0x20 of +8), the extra list (+0x44), the form type (+4).
    e.register(0x0044_4ed0, |e, a| {
        ret(u32::from(e.mem.u8(a[0] + 8) & 0x20 != 0))
    });
    e.register(0x005d_43c0, |_, a| ret(a[0] + EXTRA_LIST));
    e.register(0x0040_1170, |e, a| ret(u32::from(e.mem.u8(a[0] + 4))));
    // The animated forms list: contains the key's word; add it at the end.
    e.register(0x005f_65d0, |e, a| {
        let key = e.mem.u32(a[1]);
        let mut node = a[0];
        while node != 0 {
            if e.mem.u32(node) == key {
                return ret(1);
            }
            node = e.mem.u32(node + 4);
        }
        ret(0)
    });
    e.register(0x0090_5820, |e, a| {
        let key = e.mem.u32(a[1]);
        let mut node = a[0];
        while e.mem.u32(node + 4) != 0 {
            node = e.mem.u32(node + 4);
        }
        let added = e.mem.alloc(8);
        e.mem.set_u32(added, key);
        e.mem.set_u32(added + 4, 0);
        e.mem.set_u32(node + 4, added);
        ret(0)
    });
    // The additional geometry data (+0xe8), its streams' count (+4) and sizes.
    e.register(0x0054_95f0, |e, a| ret(e.mem.u32(a[0] + ADDITIONAL_AT)));
    e.register(0x00a7_27b0, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register(0x00a7_2550, |e, a| {
        e.mem.set_u32(a[2], 0x100 + a[1]);
        ret(0)
    });
    // The `TES` update, counted.
    e.register(0x0045_a1c0, |e, _| {
        let n = answer(e, A_UPDATES);
        set_answer(e, A_UPDATES, n + 1);
        ret(0)
    });
    // The worldspace's parent test (+0x74).
    e.register(0x0058_6340, |e, a| ret(e.mem.u32(a[0] + 0x74)));
    // The array's element destructor, counted.
    e.register(0x0072_ba80, |e, a| {
        let n = answer(e, A_DESTROYED);
        set_answer(e, A_DESTROYED, n + a[2]);
        ret(0)
    });
}

/// The bodies the natives do in place, which the translations call.
const IN_PLACE: &[u32] = &[
    0x0068_15c0, // a list node's item word
];

/// What the translations of the callees call with no `e.call`.
const PLAIN: &[u32] = &[
    0x0065_3290, // the cast `00653270` makes
    0x0043_b5b0, // the lock and unlock `0043b560` makes, and the lock's object they take
    0x0043_b5f0,
    0x0043_b5d0,
];

/// What every Diff here shares: the families the unit's calls reach.
trait Unit {
    fn unit(self) -> Diff;
}

impl Unit for Diff {
    fn unit(self) -> Diff {
        self.family(&FORMS)
            .family(&LEAVES)
            .family(&CRT)
            .family(&DRAW_F)
            .family(&DRAW)
            .family(&SCENE)
            .family(&SCENE_NODE)
            .family(&DISPATCH)
            .family(&EXTRA_DATA)
            .family(&CELL_REFS)
            .family(&AI)
            .family(&AI_QUERIES)
            .family(&MULTIBOUND)
            .family(&GAME_UPDATE)
            .family(&PATHING)
            .family(&RENDER)
            .family(&SAVE)
            .family(&DISTANT_TERRAIN)
            .ignore_calls(IN_PLACE)
            .translation_calls_plainly(PLAIN)
    }
}

/// The set-ups the getters and the maps' constructors and destructors share.
trait Fixture {
    fn geometry_getter(self) -> Diff;
    fn map_constructor(self) -> Diff;
    fn map_body(self) -> Diff;
    fn map_deleting(self) -> Diff;
}

impl Fixture for Diff {
    /// A geometry data getter on data with each set of bits and a vertex count.
    fn geometry_getter(self) -> Diff {
        self.unit()
            .inputs(&[Input::Of(&[0, 7, 0xf])])
            .setup(|e, case| {
                world(e);
                vec![geometry_data(e, case.word(0), 0x1_2345)]
            })
    }
    /// A map constructor on a fresh block with each bucket count.
    fn map_constructor(self) -> Diff {
        self.unit()
            .inputs(&[Input::Of(&[1, 0x25, 0x83])])
            .setup(|e, case| {
                world(e);
                vec![map(e, 0, false), case.word(0)]
            })
    }
    /// A map destructor body on a built map.
    fn map_body(self) -> Diff {
        self.unit().setup(|e, _| {
            world(e);
            vec![map(e, 5, true)]
        })
    }
    /// A map's deleting destructor on a built map with each pair of flag bits.
    fn map_deleting(self) -> Diff {
        self.unit()
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(|e, case| {
                world(e);
                vec![map(e, 5, true), case.word(0)]
            })
    }
}

// ---- `BGSSceneInfo` ----

#[test]
fn delete() {
    Diff::new(entry!(0x004a_7ca0, scene_info::delete(u32, u32) -> u32))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            world(e);
            let info = scene_info(e, &mut Draw(1));
            vec![info, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn destruct() {
    Diff::new(entry!(0x004a_7cd0, scene_info::destruct(u32)))
        .unit()
        .setup(|e, _| {
            world(e);
            vec![scene_info(e, &mut Draw(2))]
        })
        .run()
        .assert_same();
}

#[test]
fn counter() {
    Diff::new(entry!(0x004a_7cf0, scene_info::counter(u32, u32) -> u32))
        .unit()
        .inputs(&[Input::Of(&[0, 5, 15, 16, 0xffff_ffff, 0x8000_0000])])
        .setup(|e, case| {
            world(e);
            let info = scene_info(e, &mut Draw(3));
            vec![info, case.word(0)]
        })
        .run()
        .assert_same();
}

/// Geometry data with the getters' words: its inner data (+0xb8) with the vertex count (slot
/// +0x90), the colors (+0x28), the word +0x2c and the normals (+0x24); its own UV test (+0x30)
/// and vertices (+0x34). `bits` picks which are set.
fn geometry_data(e: &mut Engine, bits: u32, vertices: u32) -> u32 {
    let inner = object(e);
    set_slot(e, inner, SLOT_VERTEX_COUNT, vertices);
    e.mem.set_u32(inner + 0x28, bits & 1);
    e.mem.set_u32(inner + 0x2c, bits >> 1 & 1);
    e.mem.set_u32(inner + 0x24, bits >> 2 & 1);
    let data = object(e);
    e.mem.set_u32(data + INNER_DATA, inner);
    e.mem.set_u32(data + 0x30, bits >> 3 & 1);
    e.mem.set_u32(data + 0x34, vertices.wrapping_add(0x1_0000));
    data
}

#[test]
fn geometry_normals() {
    Diff::new(entry!(0x004a_8030, scene_info::geometry_normals(u32) -> u32))
        .geometry_getter()
        .run()
        .assert_same();
}

#[test]
fn geometry_colors() {
    Diff::new(entry!(0x004a_8050, scene_info::geometry_colors(u32) -> u32))
        .geometry_getter()
        .run()
        .assert_same();
}

#[test]
fn geometry_word_2c() {
    Diff::new(entry!(0x004a_8070, scene_info::geometry_word_2c(u32) -> u32))
        .geometry_getter()
        .run()
        .assert_same();
}

#[test]
fn vertex_count() {
    Diff::new(entry!(0x004a_8090, scene_info::vertex_count(u32) -> u32))
        .geometry_getter()
        .run()
        .assert_same();
}

// ---- the cell count ----

/// A cell object whose owner (slot +0x1d0) holds a reference (slot +0x10) and a first child whose
/// geometry data (slot +0x1c) is drawn; `kind` 1 drops the owner, 2 the reference, 3 the data.
fn cell_object(e: &mut Engine, kind: u32, d: &mut Draw) -> u32 {
    let form = object(e);
    if kind == 1 {
        return form;
    }
    let owner = object(e);
    set_slot(e, form, SLOT_OWNER, owner);
    if kind == 2 {
        return form;
    }
    set_slot(e, owner, SLOT_REFERENCE_NODE, 1);
    let model = object(e);
    children(e, owner, &[model]);
    if kind != 3 {
        let data = geometry_data(e, d.next(0x10), d.next(0x20) + 1);
        set_slot(e, model, SLOT_GEOMETRY_DATA, data);
    }
    form
}

#[test]
fn count_cell() {
    // Which cell is counted: the one most references are in, the other, one with none.
    Diff::new(entry!(0x004a_7d20, scene_info::count_cell(u32, u32)))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            world(e);
            let mut d = Draw(4);
            let info = scene_info(e, &mut d);
            let cells = [zeroed(e, 0x80), zeroed(e, 0x80), zeroed(e, 0x80)];
            // References: three in the first cell (one listed twice), one in the second.
            let mut references = vec![];
            for parent in [0, 0, 1, 0] {
                let r = block(e, 0x50);
                e.mem.set_u32(r + 0x40, cells[parent]);
                references.push(r);
            }
            let first = zeroed(e, 0x40);
            position_list(
                e,
                first + 0x24,
                &[references[0], references[1], references[0], references[2]],
            );
            let second = zeroed(e, 0x40);
            position_list(e, second + 0x24, &[references[3], references[1]]);
            let tes = zeroed(e, 0x100);
            let holder = zeroed(e, 0x80);
            e.mem.set_u32(tes + 0x64, holder);
            position_list(e, holder + 0x3c, &[first, 0, second]);
            e.mem.set_u32(TES, tes);
            // The counted cell's objects.
            let cell = cells[case.word(0) as usize];
            let objects: Vec<u32> = [0, 1, 2, 3, 0]
                .iter()
                .map(|&k| cell_object(e, k, &mut d))
                .collect();
            let list = item_list(e, &objects);
            e.mem.set_u32(cell + 0x5c, list);
            vec![info, cell]
        })
        .run()
        .assert_same();
}

// ---- the collectors ----

/// A plain node: a node (slot +0xc) with no name, reference or children.
fn plain_node(e: &mut Engine) -> u32 {
    let node = object(e);
    set_slot(e, node, SLOT_AS_NODE, node);
    children(e, node, &[]);
    node
}

/// The data handler's addons and the loader's models, by scenario: none; a null addon, one
/// without a name, one whose model doesn't load, one whose model is rejected, two that load.
fn addons(e: &mut Engine, count: u32) {
    let handler = zeroed(e, 0x40);
    e.mem.set_u32(DATA_HANDLER, handler);
    let loader = zeroed(e, 0x40);
    e.mem.set_u32(MODEL_LOADER, loader);
    set_answer(e, A_ADDON_COUNT, count);
    let mut models = vec![];
    for index in 0..count {
        let addon = if index == 0 { 0 } else { object(e) };
        e.mem.set_u32(ADDONS + 4 * index, addon);
        if addon == 0 {
            continue;
        }
        let name = addon + 0x30;
        e.mem.set_u32(name, GENERIC);
        if index == 1 {
            continue;
        }
        e.mem.set_u32(name + 4, 1);
        let text = e.mem.alloc(0x20);
        e.mem.set_cstr(text, format!("addon{index}.nif").as_bytes());
        set_slot(e, name, SLOT_NAME_TEXT, text);
        let model = match index {
            2 => 0,
            _ => {
                let m = plain_node(e);
                set_slot(e, m, SLOT_RTTI, TYPE_ADDON_ROOT);
                e.mem.set_u32(m + 0x10, u32::from(index == 3));
                m
            }
        };
        models.push(model);
    }
    for (i, &model) in (0u32..).zip(&models) {
        e.mem.set_u32(MODELS + 4 * i, model);
    }
}

#[test]
fn collect_addon_nodes() {
    // The addon count; the addon array's entries before (none, or as many as the addons).
    Diff::new(entry!(0x004a_80c0, scene_info::collect_addon_nodes(u32)))
        .unit()
        .inputs(&[Input::Of(&[0, 3, 6]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            world(e);
            let mut d = Draw(5);
            let info = scene_info(e, &mut d);
            addons(e, case.word(0));
            let size = case.word(0) * case.word(1);
            scene_array(e, ADDON_NODES, size, size + 1, &mut d);
            vec![info]
        })
        .run()
        .assert_same();
}

#[test]
fn collect_from_node() {
    // Bits: with addons, `bIncludeAddons`, addon entries already there, the tracker cleared;
    // then the descend word.
    Diff::new(entry!(
        0x004a_8230,
        scene_info::collect_from_node(u32, u32, u32, u32)
    ))
    .unit()
    .inputs(&[Input::Of(&[0, 3, 5, 7, 8, 0xf]), Input::Of(&[0, 1, 0x100])])
    .setup(|e, case| {
        world(e);
        let mut d = Draw(6);
        let info = scene_info(e, &mut d);
        let bits = case.word(0);
        addons(e, 4);
        e.mem.set_u8(INCLUDE_ADDONS, (bits >> 1 & 1) as u8);
        let size = if bits & 4 != 0 { 4 } else { 0 };
        scene_array(e, ADDON_NODES, size, 8, &mut d);
        e.mem.set_u8(CLEAR_TEXTURE_TRACKER, (bits >> 3 & 1) as u8);
        let node = plain_node(e);
        let with_addons = if bits & 1 != 0 { 0x101 } else { 0x100 };
        vec![info, node, with_addons, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn clears_texture_tracker() {
    Diff::new(entry!(0x004a_82c0, scene_info::clears_texture_tracker() -> bool))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 0x80])])
        .setup(|e, case| {
            world(e);
            e.mem.set_u8(CLEAR_TEXTURE_TRACKER, case.word(0) as u8);
            vec![]
        })
        .run()
        .assert_same();
}

/// A geometry object (slot +0x18) with a property of kind 3 whose word (+0x1c) is `word`, flags
/// (+0x20) `flags` and one active and one inactive light (+0x60); geometry data drawn and
/// additional data with `streams` streams.
fn geometry(e: &mut Engine, word: u32, flags: u32, streams: u32, d: &mut Draw) -> u32 {
    let g = object(e);
    set_slot(e, g, SLOT_AS_GEOMETRY, g);
    let property = object(e);
    set_slot(e, property, SLOT_PROPERTY_KIND, 3);
    e.mem.set_u32(property + 0x1c, word);
    e.mem.set_u32(property + 0x20, flags);
    let mut next = 0;
    for active in [false, true, true] {
        let light = zeroed(e, 0x120);
        let data = zeroed(e, 0x40);
        e.mem.set_u8(data + 0x30, u8::from(!active));
        e.mem.set_u32(light + 0xf8, data);
        let node = zeroed(e, 0xc);
        e.mem.set_u32(node, next);
        e.mem.set_u32(node + 8, light);
        next = node;
    }
    e.mem.set_u32(property + 0x60, next);
    let other = object(e);
    set_slot(e, other, SLOT_PROPERTY_KIND, 1);
    let tail = zeroed(e, 0xc);
    e.mem.set_u32(tail + 8, property);
    let head = zeroed(e, 0xc);
    e.mem.set_u32(head, tail);
    e.mem.set_u32(head + 8, other);
    e.mem.set_u32(g + 0x24, head);
    let data = geometry_data(e, d.next(0x10), d.next(0x40) + 1);
    set_slot(e, g, SLOT_GEOMETRY_DATA, data);
    if streams != 0 {
        let additional = zeroed(e, 0x40);
        let stream_list = zeroed(e, 0x10);
        e.mem.set_u32(stream_list + 4, streams);
        e.mem.set_u32(additional + 0x30, stream_list);
        e.mem.set_u32(g + ADDITIONAL_AT, additional);
    }
    g
}

/// A reference node: a node (slot +0xc) with a reference (slot +0x10, the reference at +0xcc)
/// of base form type `form_type`, animated (+0xc) or not, with decals in its extra list or not,
/// and an owner whose loaded model scores.
fn reference_node(e: &mut Engine, form_type: u8, animated: bool, decals: bool, owner: bool) -> u32 {
    let node = plain_node(e);
    set_slot(e, node, SLOT_REFERENCE_NODE, 1);
    e.mem.set_u32(node + 0xc, u32::from(animated));
    let reference = zeroed(e, 0x80);
    let form = zeroed(e, 0x20);
    e.mem.set_u8(form + 4, form_type);
    e.mem
        .set_u32(form + 0xc, 0x0001_0000 | u32::from(form_type));
    e.mem.set_u32(reference + 0x20, form);
    if decals {
        let extra = zeroed(e, 0x20);
        e.mem.set_u8(extra + 4, 0x57);
        let tail = item_list(e, &[1, 2, 3]);
        e.mem.set_u32(extra + 0xc, e.mem.u32(tail));
        e.mem.set_u32(extra + 0x10, e.mem.u32(tail + 4));
        let list = reference + EXTRA_LIST;
        e.mem.set_u32(list + 4, extra);
        e.mem.set_u8(list + 8 + 10, 0x80);
    }
    e.mem.set_u32(node + REFERENCE, reference);
    if owner {
        let terrain = zeroed(e, 0x20);
        let holder = zeroed(e, 0x80);
        e.mem.set_u32(terrain + 0x10, holder);
        let held = zeroed(e, 0x80);
        e.mem.set_u32(holder + 8, held);
        let model = zeroed(e, 0x20);
        e.mem.set_u32(model + 0xc, 3);
        e.mem.set_u32(held + 0x10, model);
        e.mem.set_u32(node + NODE_OWNER_AT, terrain);
    }
    node
}

/// The objects a collection starts from, by scenario.
fn collect_scene(e: &mut Engine, scenario: u32, d: &mut Draw) -> u32 {
    match scenario {
        // Null.
        0 => 0,
        // A furniture marker, by name (any case).
        1 => {
            let node = plain_node(e);
            let name = e.mem.alloc(0x20);
            e.mem.set_cstr(name, b"furnituremarker01");
            e.mem.set_u32(node + NAME_AT, name);
            node
        }
        // An addon node: its index in range, then past the array, then negative.
        2..=4 => {
            let node = plain_node(e);
            let name = e.mem.alloc(0x20);
            e.mem.set_cstr(name, b"Furniture");
            e.mem.set_u32(node + NAME_AT, name);
            set_slot(e, node, SLOT_RTTI, TYPE_ADDON_NODE);
            let index = [1, 3, 0xffff_ffff][scenario as usize - 2];
            e.mem.set_u32(node + ADDON_INDEX_AT, index);
            node
        }
        // A reference node: animated and new, with decals and a scoring owner, a marker type.
        5 => reference_node(e, 0x2b, true, true, true),
        // A reference node: animated and already known, an ordinary type, deleted.
        6 => {
            let node = reference_node(e, 0x20, true, false, false);
            let form = e.mem.u32(e.mem.u32(node + REFERENCE) + 0x20);
            let id = e.mem.u32(form + 0xc);
            let tail = item_list(e, &[id]);
            e.mem.set_u32(ANIMATED_FORMS + 4, tail);
            node
        }
        7 => {
            let node = reference_node(e, 0x2d, false, false, false);
            e.mem.set_u8(e.mem.u32(node + REFERENCE) + 8, 0x20);
            node
        }
        // A node of geometry (each property word), a light, an actor and a node below.
        _ => {
            let root = plain_node(e);
            let decal_parent = plain_node(e);
            set_slot(e, decal_parent, SLOT_RTTI, TYPE_DECAL_PARENT);
            let word = [0xffff_ffff, 2, 8, 0xc][(scenario - 8) as usize % 4];
            let flags = if scenario >= 12 { 1 << 0x1a } else { 0 };
            let g1 = geometry(e, word, flags, 2, d);
            let g2 = geometry(e, 9, 1 << 0x1b, 0, d);
            children(e, decal_parent, &[g2]);
            let light = object(e);
            set_slot(e, light, SLOT_RTTI, TYPE_LIGHT);
            let unknown = object(e);
            set_slot(e, unknown, SLOT_RTTI, TYPE_LIGHT);
            let shadow = zeroed(e, 0x100);
            let shadow_light = zeroed(e, 0x100);
            e.mem.set_u32(shadow_light + 0xf8, light);
            let item = zeroed(e, 0xc);
            e.mem.set_u32(item + 8, shadow_light);
            e.mem.set_u32(shadow + 0xb4, item);
            e.mem.set_u32(SHADOW_SCENE_NODES, shadow);
            let actor = object(e);
            set_slot(e, actor, SLOT_RTTI, TYPE_ACTOR);
            let actor_data = zeroed(e, 0x20);
            e.mem.set_u16(actor_data + 8, 0x1234);
            e.mem.set_u32(actor + INNER_DATA, actor_data);
            let below = reference_node(e, 0x2a, false, false, false);
            children(
                e,
                root,
                &[g1, decal_parent, light, unknown, actor, 0, below],
            );
            root
        }
    }
}

#[test]
fn collect_recursive() {
    // The scenario ([`collect_scene`]); the data (null: the info's own); the descend byte.
    Diff::new(entry!(
        0x004a_82d0,
        scene_info::collect_recursive(u32, u32, u32, u32, u32)
    ))
    .unit()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 0x101]),
    ])
    .setup(|e, case| {
        world(e);
        let mut d = Draw(7);
        let info = scene_info(e, &mut d);
        addons(e, 3);
        scene_array(e, ADDON_NODES, 2, 2, &mut d);
        e.mem.set_u32(LIGHT_EXCESS_GEOMETRY + 4, 1);
        e.mem.set_u32(ANIMATED_FORMS + 4, 0);
        let node = collect_scene(e, case.word(0), &mut d);
        let data = if case.word(1) == 0 {
            0
        } else {
            let data = block(e, SCENE_DATA_SIZE);
            for i in 0..16 {
                let value = d.next(0x100);
                e.mem.set_u32(data + 4 * i, value);
            }
            data
        };
        vec![info, node, data, case.word(2), 0]
    })
    .run()
    .assert_same();
}

#[test]
fn data_fatigue() {
    Diff::new(entry!(0x004a_8ab0, scene_info::data_fatigue(u32) -> u16))
        .unit()
        .inputs(&[Input::Of(&[0, 0x1234, 0xffff])])
        .setup(|e, case| {
            world(e);
            let data = block(e, 0x20);
            e.mem.set_u16(data + 8, case.word(0) as u16);
            let actor = block(e, 0x100);
            e.mem.set_u32(actor + INNER_DATA, data);
            vec![actor]
        })
        .run()
        .assert_same();
}

// ---- the budgets ----

/// `TES` and its worldspaces, by scenario: an interior cell; no worldspace; the wasteland; a
/// worldspace that uses its parent (another); one whose parent it doesn't use.
fn budget_world(e: &mut Engine, scenario: u32) {
    e.mem.set_u32(AREA_BUDGET + 4, 0x0300_0000);
    e.mem.set_u32(WASTELAND_ADJUSTMENT + 4, 0x10_0000);
    e.mem.set_u32(CITY_ADJUSTMENT + 4, 0x4_0000);
    e.mem.set_u32(ACTOR_BUDGET + 4, 0x0200_0000);
    let tes = zeroed(e, 0x100);
    e.mem.set_u32(TES, tes);
    if scenario == 0 {
        let interior = zeroed(e, 0x10);
        e.mem.set_u32(tes + 0x34, interior);
    }
    if scenario < 2 {
        return;
    }
    let world = zeroed(e, 0x80);
    e.mem.set_u32(tes + 0x88, world);
    e.mem
        .set_u32(world + 0xc, if scenario == 2 { 0x3c } else { 0x1234 });
    if scenario >= 3 {
        let parent = zeroed(e, 0x80);
        e.mem.set_u32(parent + 0xc, 0x3c);
        e.mem.set_u32(world + 0x70, parent);
        e.mem.set_u32(world + 0x74, u32::from(scenario == 3));
    }
}

#[test]
fn area_budget() {
    Diff::new(entry!(0x004a_9050, scene_info::area_budget() -> u32))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            world(e);
            budget_world(e, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn actor_budget() {
    Diff::new(entry!(0x004a_9100, scene_info::actor_budget() -> u32))
        .unit()
        .setup(|e, _| {
            world(e);
            budget_world(e, 1);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn build_m_number_string() {
    // The value (672.69 bytes: its share of a budget of 3 rounds apart at 24 and 53 bits; 2 KB;
    // 3 MB); the actor byte; the actor budget (3, or 3 MB).
    Diff::new(entry!(
        0x004a_9120,
        scene_info::build_m_number_string(f32, u32, u32)
    ))
    .unit()
    .inputs(&[
        Input::Of(&[0x4428_2bf5, 0x4500_0000, 0x4a40_0000]),
        Input::Of(&[0x100, 0x101]),
        Input::Of(&[3, 0x30_0000]),
    ])
    .setup(|e, case| {
        world(e);
        budget_world(e, 2);
        e.mem.set_u32(ACTOR_BUDGET + 4, case.word(2));
        let text = block(e, 0x40);
        vec![case.word(0), text, case.word(1)]
    })
    .run()
    .assert_same();
}

/// A model of `kind` (+0xc); a container kind's container (slot +0x10) holds `children`.
fn model(e: &mut Engine, kind: u32, children: &[u32]) -> u32 {
    let m = object(e);
    e.mem.set_u32(m + 0xc, kind);
    let container = zeroed(e, 0x80);
    e.mem.set_u32(container, CONTAINER);
    e.mem.set_u32(container + 0x3c, children.len() as u32);
    for (i, &child) in (0u32..).zip(children) {
        e.mem.set_u32(container + 0x40 + 4 * i, child);
    }
    set_slot(e, m, 0x10, container);
    m
}

#[test]
fn model_score() {
    // Null; a leaf; another kind; each container kind (a leaf, another kind and a container below,
    // then a null child that stops the walk); an empty container.
    Diff::new(entry!(0x004a_9240, scene_info::model_score(u32) -> u32))
        .unit()
        .inputs(&[Input::Of(&[0, 3, 5, 9, 0xa, 0x16, 0x17, 0x18])])
        .setup(|e, case| {
            world(e);
            let kind = case.word(0);
            let m = match kind {
                0 => 0,
                0x18 => model(e, 9, &[]),
                _ => {
                    let leaf = model(e, 3, &[]);
                    let other = model(e, 4, &[]);
                    let inner_leaf = model(e, 3, &[]);
                    let inner = model(e, 0x16, &[inner_leaf, inner_leaf]);
                    let after = model(e, 3, &[]);
                    model(e, kind, &[leaf, other, inner, 0, after])
                }
            };
            vec![m]
        })
        .run()
        .assert_same();
}

// ---- the scene-data array ----

#[test]
fn entry_at() {
    Diff::new(entry!(0x004a_95b0, scene_info::entry_at(u32, u32) -> u32))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 3, 0x0400_0001])])
        .setup(|e, case| {
            world(e);
            let array = block(e, 0x10);
            scene_array(e, array, 3, 4, &mut Draw(8));
            vec![array, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn insert_entry() {
    // The size and capacity (at the size: an append, into room or a full array; inside: a full
    // array, one with room); the index.
    Diff::new(entry!(0x004a_9690, scene_info::insert_entry(u32, u32, u32)))
        .unit()
        .inputs(&[
            Input::Of(&[0x0003_0004, 0x0004_0004, 0x0000_0000]),
            Input::Of(&[0, 1, 3, 4]),
        ])
        .setup(|e, case| {
            world(e);
            let mut d = Draw(9);
            let array = block(e, 0x10);
            let (size, capacity) = (case.word(0) >> 16, case.word(0) & 0xffff);
            scene_array(e, array, size, capacity, &mut d);
            let entry = block(e, SCENE_DATA_SIZE);
            for i in 0..16 {
                let value = d.next(0x1000);
                e.mem.set_u32(entry + 4 * i, value);
            }
            vec![array, case.word(1).min(size), entry]
        })
        .run()
        .assert_same();
}

#[test]
fn append_entry() {
    // The size and capacity: no buffer, room, full.
    Diff::new(entry!(0x004a_9a60, scene_info::append_entry(u32, u32) -> u32))
        .unit()
        .inputs(&[Input::Of(&[0, 0x0002_0004, 0x0004_0004])])
        .setup(|e, case| {
            world(e);
            let mut d = Draw(10);
            let array = block(e, 0x10);
            scene_array(e, array, case.word(0) >> 16, case.word(0) & 0xffff, &mut d);
            let entry = block(e, SCENE_DATA_SIZE);
            for i in 0..16 {
                let value = d.next(0x1000);
                e.mem.set_u32(entry + 4 * i, value);
            }
            vec![array, entry]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_entries() {
    Diff::new(entry!(
        0x004a_9ab0,
        scene_info::construct_entries(u32, u32, u32)
    ))
    .unit()
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        world(e);
        let array = block(e, 0x10);
        let entries = block(e, 3 * SCENE_DATA_SIZE);
        vec![array, entries, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn move_entries() {
    // The destination's entry and the source's in one buffer (below, the same, above); the count.
    Diff::new(entry!(
        0x004a_9b50,
        scene_info::move_entries(u32, u32, u32, u32)
    ))
    .unit()
    .inputs(&[
        Input::Of(&[0x0000_0001, 0x0001_0001, 0x0002_0000]),
        Input::Of(&[0, 1, 3]),
    ])
    .setup(|e, case| {
        world(e);
        let mut d = Draw(11);
        let array = block(e, 0x10);
        scene_array(e, array, 5, 5, &mut d);
        let buffer = e.mem.u32(array + 4);
        let at = |i: u32| buffer + i * SCENE_DATA_SIZE;
        vec![
            array,
            at(case.word(0) >> 16),
            at(case.word(0) & 0xffff),
            case.word(1),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn array_construct() {
    Diff::new(entry!(0x004a_9d80, scene_info::array_construct(u32) -> u32))
        .unit()
        .setup(|e, _| {
            world(e);
            vec![block(e, 0x10)]
        })
        .run()
        .assert_same();
}

#[test]
fn array_destructors() {
    // The flags; the size (an empty array has no buffer).
    Diff::new(entry!(0x004a_9db0, scene_info::array_delete(u32, u32) -> u32))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 2])])
        .setup(|e, case| {
            world(e);
            let array = block(e, 0x10);
            scene_array(e, array, case.word(1), case.word(1), &mut Draw(12));
            vec![array, case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_9de0, scene_info::array_destruct(u32)))
        .unit()
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, case| {
            world(e);
            let array = block(e, 0x10);
            scene_array(e, array, case.word(0), 4, &mut Draw(13));
            vec![array]
        })
        .run()
        .assert_same();
}

#[test]
fn array_init() {
    // The reserve; the size.
    Diff::new(entry!(0x004a_9e00, scene_info::array_init(u32, u32, u32)))
        .unit()
        .inputs(&[Input::Of(&[0, 2, 5]), Input::Of(&[0, 3])])
        .setup(|e, case| {
            world(e);
            let array = block(e, 0x10);
            e.mem.set_u32(array, ARRAY);
            vec![array, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

// ---- the maps ----

/// A map at a fresh block: the 0x6b fill, or (`built`) a cell map's vtable and a bucket table of
/// `buckets` from the heap.
fn map(e: &mut Engine, buckets: u32, built: bool) -> u32 {
    let m = block(e, 0x10);
    if built {
        e.mem.set_u32(m, 0x0101_ed0c);
        e.mem.set_u32(m + 4, buckets);
        let table = heap_block(e, 4 * buckets);
        e.mem.set_u32(m + 8, table);
        e.mem.set_u32(m + 0xc, 0);
    }
    m
}

#[test]
fn texture_data_map_construct() {
    Diff::new(entry!(0x004a_95d0, scene_info::texture_data_map_construct(u32, u32) -> u32))
        .map_constructor()
        .run()
        .assert_same();
}

#[test]
fn cell_map_construct() {
    Diff::new(entry!(0x004a_9600, scene_info::cell_map_construct(u32, u32) -> u32))
        .map_constructor()
        .run()
        .assert_same();
}

#[test]
fn texture_data_map_base_construct() {
    Diff::new(entry!(0x004a_97e0, scene_info::texture_data_map_base_construct(u32, u32) -> u32))
        .map_constructor()
        .run()
        .assert_same();
}

#[test]
fn cell_map_base_construct() {
    Diff::new(entry!(0x004a_98e0, scene_info::cell_map_base_construct(u32, u32) -> u32))
        .map_constructor()
        .run()
        .assert_same();
}

#[test]
fn texture_flag_map_construct() {
    Diff::new(entry!(0x004a_9bf0, scene_info::texture_flag_map_construct(u32, u32) -> u32))
        .map_constructor()
        .run()
        .assert_same();
}

#[test]
fn texture_flag_map_base_construct() {
    Diff::new(entry!(0x004a_9c50, scene_info::texture_flag_map_base_construct(u32, u32) -> u32))
        .map_constructor()
        .run()
        .assert_same();
}

#[test]
fn actor_map_construct() {
    Diff::new(entry!(0x004a_9e90, scene_info::actor_map_construct(u32, u32) -> u32))
        .map_constructor()
        .run()
        .assert_same();
}

#[test]
fn actor_map_base_construct() {
    Diff::new(entry!(0x004a_9ef0, scene_info::actor_map_base_construct(u32, u32) -> u32))
        .map_constructor()
        .run()
        .assert_same();
}

#[test]
fn int_map_construct() {
    Diff::new(entry!(0x004a_a020, scene_info::int_map_construct(u32, u32) -> u32))
        .map_constructor()
        .run()
        .assert_same();
}

#[test]
fn int_map_base_construct() {
    Diff::new(entry!(0x004a_a080, scene_info::int_map_base_construct(u32, u32) -> u32))
        .map_constructor()
        .run()
        .assert_same();
}

#[test]
fn light_map_construct() {
    Diff::new(entry!(0x004a_a1b0, scene_info::light_map_construct(u32, u32) -> u32))
        .map_constructor()
        .run()
        .assert_same();
}

#[test]
fn light_map_base_construct() {
    Diff::new(entry!(0x004a_a210, scene_info::light_map_base_construct(u32, u32) -> u32))
        .map_constructor()
        .run()
        .assert_same();
}

#[test]
fn cell_map_destruct() {
    Diff::new(entry!(0x004a_9970, scene_info::cell_map_destruct(u32)))
        .map_body()
        .run()
        .assert_same();
}

#[test]
fn texture_flag_map_destruct() {
    Diff::new(entry!(
        0x004a_9cc0,
        scene_info::texture_flag_map_destruct(u32)
    ))
    .map_body()
    .run()
    .assert_same();
}

#[test]
fn texture_flag_map_base_destruct() {
    Diff::new(entry!(
        0x004a_9d20,
        scene_info::texture_flag_map_base_destruct(u32)
    ))
    .map_body()
    .run()
    .assert_same();
}

#[test]
fn actor_map_destruct() {
    Diff::new(entry!(0x004a_9f60, scene_info::actor_map_destruct(u32)))
        .map_body()
        .run()
        .assert_same();
}

#[test]
fn actor_map_base_destruct() {
    Diff::new(entry!(
        0x004a_9fc0,
        scene_info::actor_map_base_destruct(u32)
    ))
    .map_body()
    .run()
    .assert_same();
}

#[test]
fn int_map_destruct() {
    Diff::new(entry!(0x004a_a0f0, scene_info::int_map_destruct(u32)))
        .map_body()
        .run()
        .assert_same();
}

#[test]
fn int_map_base_destruct() {
    Diff::new(entry!(0x004a_a150, scene_info::int_map_base_destruct(u32)))
        .map_body()
        .run()
        .assert_same();
}

#[test]
fn light_map_destruct() {
    Diff::new(entry!(0x004a_a280, scene_info::light_map_destruct(u32)))
        .map_body()
        .run()
        .assert_same();
}

#[test]
fn light_map_base_destruct() {
    Diff::new(entry!(
        0x004a_a2e0,
        scene_info::light_map_base_destruct(u32)
    ))
    .map_body()
    .run()
    .assert_same();
}

#[test]
fn texture_data_map_delete() {
    Diff::new(entry!(0x004a_9630, scene_info::texture_data_map_delete(u32, u32) -> u32))
        .map_deleting()
        .run()
        .assert_same();
}

#[test]
fn cell_map_delete() {
    Diff::new(entry!(0x004a_9660, scene_info::cell_map_delete(u32, u32) -> u32))
        .map_deleting()
        .run()
        .assert_same();
}

#[test]
fn texture_data_map_base_delete() {
    Diff::new(entry!(0x004a_9a00, scene_info::texture_data_map_base_delete(u32, u32) -> u32))
        .map_deleting()
        .run()
        .assert_same();
}

#[test]
fn cell_map_base_delete() {
    Diff::new(entry!(0x004a_9a30, scene_info::cell_map_base_delete(u32, u32) -> u32))
        .map_deleting()
        .run()
        .assert_same();
}

#[test]
fn texture_flag_map_delete() {
    Diff::new(entry!(0x004a_9c20, scene_info::texture_flag_map_delete(u32, u32) -> u32))
        .map_deleting()
        .run()
        .assert_same();
}

#[test]
fn texture_flag_map_base_delete() {
    Diff::new(entry!(0x004a_9d50, scene_info::texture_flag_map_base_delete(u32, u32) -> u32))
        .map_deleting()
        .run()
        .assert_same();
}

#[test]
fn actor_map_delete() {
    Diff::new(entry!(0x004a_9ec0, scene_info::actor_map_delete(u32, u32) -> u32))
        .map_deleting()
        .run()
        .assert_same();
}

#[test]
fn actor_map_base_delete() {
    Diff::new(entry!(0x004a_9ff0, scene_info::actor_map_base_delete(u32, u32) -> u32))
        .map_deleting()
        .run()
        .assert_same();
}

#[test]
fn int_map_delete() {
    Diff::new(entry!(0x004a_a050, scene_info::int_map_delete(u32, u32) -> u32))
        .map_deleting()
        .run()
        .assert_same();
}

#[test]
fn int_map_base_delete() {
    Diff::new(entry!(0x004a_a180, scene_info::int_map_base_delete(u32, u32) -> u32))
        .map_deleting()
        .run()
        .assert_same();
}

#[test]
fn light_map_delete() {
    Diff::new(entry!(0x004a_a1e0, scene_info::light_map_delete(u32, u32) -> u32))
        .map_deleting()
        .run()
        .assert_same();
}

#[test]
fn light_map_base_delete() {
    Diff::new(entry!(0x004a_a310, scene_info::light_map_base_delete(u32, u32) -> u32))
        .map_deleting()
        .run()
        .assert_same();
}
