//! The differential test of `BSFaceGenModel` (`engine_typed::facegen::model`, `00659560`..`0065cf90`)
//! against its translations: the EGM and EGT data, the mesh and texture data, the model's
//! constructor and destructors, `LoadModelMesh` with the model and tri parts, the texture data's
//! loads, `CreateNewMesh` and the head part made from it, the extra data, the tri file data with its
//! vectors and `numModelVtx`, and the small pieces the head's morphs use.
//!
//! The functions call by address into the rest of the game (strings, `NiPointer`s, allocations,
//! the model loader, the scene graph, the FaceGen SDK's readers and vectors, the morph data); every
//! one of those is a stand-in over the case's objects here, writing what it was given where the
//! next step reads it, so every call (its words and the memory at its start), every byte of memory
//! and the heap compare. The model's own functions are turned on alone ([`MODEL`]: this module's
//! rows under the face family's id), not the whole face family: the callees the other face units
//! make native stay stand-ins, which a family named in full would not allow. The head's morphs
//! (`0065a970`, which `0065a910` reaches) are a stand-in for the same reason; their own test is
//! `typed_facegen_head.rs`.
//!
//! The shapes take every branch: the objects present or not, each allocation failing, each mesh
//! kind with the children that it takes or skips, the tri file read or not and fitting the model
//! or not, a head's additional vertices (with a signalling NaN among their words), the flags'
//! other bits, a strided store and an iterator step over their own source.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::{Family, Threads};
use engine_typed::facegen::{self, model};

/// Natives of other families this file's typed code reaches with `typed_call!`; their own
/// differential tests run them.
const BATCH_NATIVES: &[u32] = &[
    0x0040_6ce0,
    0x0040_6d30,
    0x0040_6d50,
    0x0044_10f0,
    0x0044_d670,
    0x0044_d6c0,
];

/// This module's functions, under the face family's id.
static MODEL: Family = Family {
    name: "facegen",
    id: facegen::FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs: model::funcs,
};

/// The case's words the stand-ins read.
const TEST: u32 = 0x0300_0000;
const ENABLED: u32 = TEST;
const NEW_FAILS: u32 = TEST + 4;
const NI_FAILS: u32 = TEST + 8;
const LOADED_ROOT: u32 = TEST + 0xc;
const COPY_ROOT: u32 = TEST + 0x10;
const CHILDREN: u32 = TEST + 0x14;
const CHILD_LIST: u32 = TEST + 0x18;
const SKIN: u32 = TEST + 0x1c;
const SKIN_DATA: u32 = TEST + 0x20;
const READ_OK: u32 = TEST + 0x24;
const VERTICES: u32 = TEST + 0x28;
const TRI_VERTICES: u32 = TEST + 0x2c;
const TRI_MORPH_COUNT: u32 = TEST + 0x30;
const TRI_MORPH_ARRAY: u32 = TEST + 0x34;
const TRI_VERTEX_ARRAY: u32 = TEST + 0x38;
const MESH_NAME: u32 = TEST + 0x3c;
const APPLIED: u32 = TEST + 0x40;
const CLONE: u32 = TEST + 0x44;
const MORPH_EXTRA_FAILS: u32 = TEST + 0x48;
const COUNT: u32 = TEST + 0x4c;
const STRIDED_CHECKED: u32 = TEST + 0x50;
/// The names the children carry and the kinds ask for.
const NAME_KIND_0: u32 = TEST + 0x100;
const NAME_KIND_1: u32 = TEST + 0x110;
const NAME_OTHER: u32 = TEST + 0x120;
/// The children's and the clone's vtables, and the stand-ins their slots hold.
const CHILD_VTABLE: u32 = TEST + 0x900;
const CLONE_VTABLE: u32 = TEST + 0xa00;
const AS_GEOMETRY: u32 = TEST + 0xf00;
const SET_DATA: u32 = TEST + 0xf10;
/// The geometry names by mesh kind, the model loader's and `TES`'s globals.
const MESH_NAMES: u32 = 0x0119_b734;
const MODEL_LOADER: u32 = 0x011c_3b3c;
const TES: u32 = 0x011d_ea10;
/// The `".egt"` the mesh's name takes in `0065a840` (`.rdata`).
const EGT_EXTENSION: u32 = 0x0106_5b90;
/// The geometry's vertex count each case's model has.
const V: u32 = 5;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// A store a stand-in makes into its object, skipped for a null one (the exe would fault there
/// too; these cases keep going on both sides alike).
fn put(e: &mut Engine, at: u32, value: u32) {
    if at >= 0x10000 {
        e.mem.set_u32(at, value);
    }
}

fn get(e: &Engine, at: u32) -> u32 {
    if at >= 0x10000 {
        e.mem.u32(at)
    } else {
        0
    }
}

fn counted(e: &mut Engine) {
    let n = e.mem.u32(COUNT);
    e.mem.set_u32(COUNT, n + 1);
}

/// An allocation that fails for the size the case names (or a size no case can give).
fn allocate(e: &mut Engine, size: u32, fails: u32) -> u32 {
    if size == e.mem.u32(fails) || size > 0x10_0000 {
        0
    } else {
        e.mem.alloc(size.max(1))
    }
}

/// Registers a stand-in that stores `value` at `offset` of its first word and answers it.
macro_rules! mark {
    ($e:expr, $addr:expr, $offset:expr, $value:expr) => {
        $e.register($addr, |e, a| {
            put(e, a[0].wrapping_add($offset), $value);
            ret(a[0])
        })
    };
}

/// The pages the functions read and every callee outside this module, over the case's words.
fn world(e: &mut Engine) {
    e.map(TEST, 0x1000);
    e.map(0x0119_b000, 0x1000);
    e.map(0x011c_3000, 0x1000);
    e.map(0x011d_e000, 0x1000);
    e.map(0x0106_5000, 0x1000);
    e.mem.write(EGT_EXTENSION, b".egt\0");
    e.mem.set_u32(MESH_NAMES, NAME_KIND_0);
    e.mem.set_u32(MESH_NAMES + 4, NAME_KIND_1);
    e.mem.set_u32(MODEL_LOADER, 0x0300_0200);
    e.mem.set_u32(TES, 0x0300_0300);
    e.mem.set_u32(CHILD_VTABLE + 0x1c, AS_GEOMETRY);
    e.mem.set_u32(CLONE_VTABLE + 0xe4, SET_DATA);
    // Strings: made empty, set to the text and length, destroyed.
    e.register(0x0040_37b0, |e, a| {
        put(e, a[0], 0);
        put(e, a[0].wrapping_add(4), 0);
        ret(a[0])
    });
    mark!(e, 0x0040_37d0, 4, 0xdead_0001);
    e.register(0x0040_37f0, |e, a| {
        put(e, a[0], a[1]);
        put(e, a[0].wrapping_add(4), a[2]);
        ret(a[0])
    });
    // `NiPointer`: from a raw pointer and assigned (stores), destroyed (marked).
    for addr in [0x0063_3c90, 0x0066_b0d0] {
        e.register(addr, |e, a| {
            put(e, a[0], a[1]);
            ret(a[0])
        });
    }
    e.register(0x0045_cec0, |e, a| {
        put(e, a[0], 0xdead_0002);
        ret(0)
    });
    // Allocations (failing as the case says) and frees (counted).
    e.register(0x0040_1000, |e, a| ret(allocate(e, a[0], NEW_FAILS)));
    e.register(0x00aa_13e0, |e, a| ret(allocate(e, a[0], NI_FAILS)));
    for addr in [0x0040_1030, 0x00aa_1460, 0x005b_5e40, 0x0065_c2c0] {
        e.register(addr, |e, _| {
            counted(e);
            ret(0)
        });
    }
    // `NiRefObject`'s constructor and destructor bodies; the scope timer.
    e.register(0x0049_68b0, |e, a| {
        put(e, a[0], 0x0101_0101);
        put(e, a[0].wrapping_add(4), 0);
        ret(a[0])
    });
    mark!(e, 0x0049_6910, 0, 0x0202_0202);
    e.register(0x0040_4eb0, |e, a| {
        put(e, a[0], a[1]);
        put(e, a[0].wrapping_add(4), a[4]);
        ret(a[0])
    });
    mark!(e, 0x0040_4ee0, 0, 0);
    e.register(0x0043_faf0, |e, _| ret(e.mem.u32(ENABLED)));
    // The EGM and EGT data: the element iterators (each element marked with the function given),
    // the file name's string, the readers (the name's word kept in the object), the clean-ups.
    for addr in [0x00ec_782f, 0x00ec_5fce] {
        e.register(addr, |e, a| {
            for i in 0..a[2] {
                put(e, a[0].wrapping_add(i * a[1]), a[3]);
            }
            ret(a[0])
        });
    }
    e.register(0x0044_a4c0, |e, a| {
        put(e, a[0], a[1]);
        ret(a[0])
    });
    mark!(e, 0x0044_a540, 0, 0);
    e.register(0x00aa_fc80, |e, a| {
        let name = get(e, a[0]);
        put(e, a[1].wrapping_add(0x30), name);
        put(e, a[3], a[2]);
        ret(1)
    });
    e.register(0x00ab_2640, |e, a| {
        let name = get(e, a[0]);
        put(e, a[1].wrapping_add(0x30), !name);
        put(e, a[3], a[2]);
        ret(1)
    });
    mark!(e, 0x0065_cd70, 0xc, 0);
    mark!(e, 0x0065_cef0, 0x10, 0);
    // The model loader, the deep copy, the cloning process.
    e.register(0x0044_7080, |e, _| ret(e.mem.u32(LOADED_ROOT)));
    e.register(0x0045_7ba0, |e, _| ret(e.mem.u32(COPY_ROOT)));
    e.register(0x004a_d050, |e, a| {
        put(e, a[0], a[1]);
        ret(a[0])
    });
    mark!(e, 0x004a_d270, 0, 0);
    // The children: their count, each one, its name and text, the text comparison, its geometry.
    e.register(0x0043_b480, |e, _| ret(e.mem.u32(CHILDREN)));
    e.register(0x0043_b4a0, |e, a| {
        let list = e.mem.u32(CHILD_LIST);
        ret(e.mem.u32(list + 4 * a[1]))
    });
    e.register(0x0041_3f40, |_, a| ret(a[0].wrapping_add(8)));
    e.register(0x0043_b1b0, |e, a| ret(get(e, a[0])));
    e.register(0x0040_4dc0, |_, a| ret(u32::from(a[0] != a[1])));
    e.register(AS_GEOMETRY, |e, a| ret(get(e, a[0].wrapping_add(0x20))));
    // The geometry made ready: each step marks it.
    e.register(0x004a_f340, |_, _| ret(5));
    e.register(0x00a5_b230, |e, a| {
        put(e, a[0].wrapping_add(0x40), a[1]);
        ret(0)
    });
    mark!(e, 0x00a5_c050, 0x44, 1);
    mark!(e, 0x00a5_bfa0, 0x48, 1);
    e.register(0x0043_fad0, |e, _| ret(e.mem.u32(SKIN)));
    e.register(0x0043_7730, |e, a| {
        put(e, a[0].wrapping_add(0x10), a[1]);
        ret(0)
    });
    e.register(0x0049_02f0, |e, a| {
        let flags = get(e, a[0].wrapping_add(0x4c));
        put(e, a[0].wrapping_add(0x4c), flags | a[1]);
        ret(0)
    });
    mark!(e, 0x00a5_a040, 0x50, 1);
    e.register(0x0043_d410, |e, a| {
        for k in 0..3 {
            put(e, a[0].wrapping_add(4 * k), a[1 + k as usize]);
        }
        ret(a[0])
    });
    e.register(0x00a5_9c60, |e, a| {
        let first = get(e, a[1]);
        put(e, a[0].wrapping_add(0x54), first ^ 0x55);
        ret(0)
    });
    // The tri file: its read, the geometry's vertex count (garbage above the `u16`) and data, the
    // morph data's constructors, the array constructor, the consistency.
    e.register(0x00ab_5ec0, |e, _| ret(e.mem.u32(READ_OK) | 0x1200));
    e.register(0x0045_6650, |e, _| ret(e.mem.u32(VERTICES) | 0xabcd_0000));
    e.register(0x0054_95f0, |e, a| ret(get(e, a[0].wrapping_add(0xb8))));
    for addr in [0x0066_21d0, 0x0066_0ba0] {
        e.register(addr, |e, a| {
            put(e, a[0], a[1]);
            ret(a[0])
        });
    }
    e.register(0x0040_1050, |e, a| {
        for i in 0..a[2] {
            put(e, a[0].wrapping_add(i * a[1]), a[3]);
        }
        ret(0)
    });
    e.register(0x00a6_7050, |e, a| {
        put(e, a[0].wrapping_add(0x30), a[1]);
        ret(0)
    });
    // The tri data's vectors: its vertices and morphs from the case, the other members' pieces.
    e.register(0x0065_c700, |e, _| ret(e.mem.u32(TRI_VERTICES)));
    e.register(0x0065_c720, |e, a| {
        ret(e.mem.u32(TRI_VERTEX_ARRAY).wrapping_add(12 * a[1]))
    });
    e.register(0x0065_cc30, |e, _| ret(e.mem.u32(TRI_MORPH_COUNT)));
    e.register(0x0066_2890, |e, a| {
        ret(e.mem.u32(TRI_MORPH_ARRAY).wrapping_add(0x38 * a[1]))
    });
    mark!(e, 0x0065_c630, 0, 0x0c63_0000);
    mark!(e, 0x0065_c750, 0, 0x0c75_0000);
    mark!(e, 0x0065_c6a0, 0, 0);
    mark!(e, 0x0065_c7c0, 0, 1);
    e.register(0x0065_d3a0, |e, a| {
        put(e, a[0].wrapping_add(4), a[1]);
        ret(a[0])
    });
    mark!(e, 0x0065_cfb0, 4, 0);
    mark!(e, 0x0065_d1c0, 8, 0x0065_d1c0);
    mark!(e, 0x0065_d2b0, 8, 0x0065_d2b0);
    mark!(e, 0x0065_d3e0, 8, 0x0065_d3e0);
    mark!(e, 0x0065_d4e0, 8, 0x0065_d4e0);
    mark!(e, 0x0065_d5e0, 8, 0x0065_d5e0);
    mark!(e, 0x0065_d240, 0xc, 0x0065_d240);
    mark!(e, 0x0065_d330, 0xc, 0x0065_d330);
    mark!(e, 0x0065_d460, 0xc, 0x0065_d460);
    mark!(e, 0x0065_d560, 0xc, 0x0065_d560);
    mark!(e, 0x0065_d660, 0xc, 0x0065_d660);
    // `0065a840`'s name and the C runtime's string copies.
    e.register(0x0065_05d0, |e, _| ret(e.mem.u32(MESH_NAME)));
    e.register(0x0040_6d30, |e, a| {
        let mut k = 0;
        while k + 1 < a[1] {
            let c = e.mem.u8(a[2] + k);
            e.mem.set_u8(a[0] + k, c);
            if c == 0 {
                break;
            }
            k += 1;
        }
        ret(0)
    });
    e.register(0x0040_ab30, |e, a| {
        let (mut k, mut last) = (0, 0);
        loop {
            let c = e.mem.u8(a[0] + k);
            if u32::from(c) == a[1] & 0xff {
                last = a[0] + k;
            }
            if c == 0 {
                break;
            }
            k += 1;
        }
        ret(last)
    });
    e.register(0x0040_6d50, |e, a| {
        let mut end = a[0];
        while e.mem.u8(end) != 0 {
            end += 1;
        }
        let mut k = 0;
        loop {
            let c = e.mem.u8(a[2] + k);
            e.mem.set_u8(end + k, c);
            if c == 0 {
                break;
            }
            k += 1;
        }
        ret(0)
    });
    // `CreateNewMesh`: the clone, the deep copies, the clone's data, the skin, the extra data.
    e.register(0x00a5_d680, |e, _| ret(e.mem.u32(CLONE)));
    e.register(0x00a5_d510, |e, a| {
        put(e, a[1], a[0] ^ 0x40);
        ret(a[1])
    });
    e.register(SET_DATA, |e, a| {
        put(e, a[0].wrapping_add(0xb8), a[1]);
        ret(0)
    });
    e.register(0x0043_b230, |e, _| ret(e.mem.u32(SKIN_DATA)));
    e.register(0x004a_ddc0, |e, a| {
        put(e, a[0].wrapping_add(0xc), a[1]);
        ret(0)
    });
    e.register(0x0066_24c0, |e, a| {
        for k in 0..3 {
            put(e, a[0].wrapping_add(4 * k), a[1 + k as usize]);
        }
        ret(if e.mem.u32(MORPH_EXTRA_FAILS) == 0 {
            a[0]
        } else {
            0
        })
    });
    e.register(0x00a5_bca0, |e, a| {
        counted(e);
        let n = e.mem.u32(COUNT);
        put(e, a[0].wrapping_add(0x58 + 4 * (n % 4)), a[1]);
        ret(1)
    });
    e.register(0x00a7_b440, |e, a| {
        put(e, a[0], 0x0a7b_0000);
        put(e, a[0].wrapping_add(4), a[1]);
        ret(a[0])
    });
    e.register(0x0060_7340, |_, _| ret(0x0300_0a00));
    // The strided array's check, the iterator steps, the head's morphs.
    e.register(0x0045_34f0, |e, a| {
        e.mem.set_u32(STRIDED_CHECKED, a[1]);
        ret(0)
    });
    e.register(0x0065_dae0, |e, a| {
        let at = get(e, a[0]);
        put(e, a[0], at.wrapping_add(6));
        ret(a[0])
    });
    e.register(0x0065_db40, |e, a| {
        let at = get(e, a[0]);
        put(e, a[0], at.wrapping_add(0x18));
        ret(a[0])
    });
    e.register(0x0065_a970, |e, a| {
        put(e, a[2].wrapping_add(0x60), a[1]);
        ret(e.mem.u32(APPLIED))
    });
}

/// A block of `size` bytes filled with a byte that shows what was left alone.
fn block(e: &mut Engine, size: u32) -> u32 {
    let at = e.mem.alloc(size);
    e.mem.write(at, &vec![0x5a; size as usize]);
    at
}

/// A geometry (0x100 bytes) whose data (+0xb8) is a block of its own, or none.
fn geometry(e: &mut Engine, with_data: bool) -> u32 {
    let geometry = block(e, 0x100);
    let data = if with_data { block(e, 0x40) } else { 0 };
    e.mem.set_u32(geometry + 0xb8, data);
    geometry
}

/// A child node: its vtable, its name's text, its geometry (+0x20).
fn child(e: &mut Engine, name: u32, geometry: u32) -> u32 {
    let node = block(e, 0x40);
    e.mem.set_u32(node, CHILD_VTABLE);
    e.mem.set_u32(node + 8, name);
    e.mem.set_u32(node + 0x20, geometry);
    node
}

/// Mesh data (0x24 bytes) over `geometry` (`spModel`) with EGM data, a root, morph data and, with
/// `vertices`, two additional vertices.
fn mesh_data(e: &mut Engine, geometry: u32, egm: bool, vertices: bool) -> u32 {
    let mesh = block(e, 0x24);
    let egm = if egm { block(e, 0x34) } else { 0 };
    e.mem.set_u32(mesh + 8, egm);
    let coordinates = block(e, 0x40);
    e.mem.set_u32(mesh + 0xc, coordinates);
    e.mem.set_u32(mesh + 0x10, geometry);
    let additional = if vertices { block(e, 0x18) } else { 0 };
    e.mem.set_u32(mesh + 0x14, additional);
    e.mem.set_u32(mesh + 0x18, if vertices { 2 } else { 0 });
    let texture = block(e, 0x20);
    e.mem.set_u32(mesh + 0x1c, texture);
    mesh
}

/// Texture data (0xc bytes) with EGT data or none.
fn texture_data(e: &mut Engine, egt: bool) -> u32 {
    let texture = block(e, 0xc);
    let egt = if egt { block(e, 0x34) } else { 0 };
    e.mem.set_u32(texture + 8, egt);
    texture
}

/// A model (0x10 bytes) with the mesh and texture data given.
fn model_of(e: &mut Engine, mesh: u32, texture: u32) -> u32 {
    let model = block(e, 0x10);
    e.mem.set_u32(model + 8, mesh);
    e.mem.set_u32(model + 0xc, texture);
    model
}

/// The tri data's vertices (`TRI_VERTICES` of them, awkward float words among them: a signalling
/// NaN, a negative zero, a subnormal) and morphs with these vertex counts.
fn tri_world(e: &mut Engine, tri_vertices: u32, morphs: &[u32]) {
    e.mem.set_u32(TRI_VERTICES, tri_vertices);
    let vertices = block(e, 12 * tri_vertices.max(1));
    for i in 0..tri_vertices * 3 {
        let word = match i % 5 {
            0 => 0x7f80_0001,
            1 => 0x8000_0000,
            2 => 0x0000_0001,
            _ => (i as f32 * 1.5 - 4.0).to_bits(),
        };
        e.mem.set_u32(vertices + 4 * i, word);
    }
    e.mem.set_u32(TRI_VERTEX_ARRAY, vertices);
    let array = block(e, 0x38 * (morphs.len() as u32).max(1));
    for (i, &count) in (0u32..).zip(morphs) {
        e.mem.set_u32(array + 0x38 * i + 0x1c, count);
    }
    e.mem.set_u32(TRI_MORPH_COUNT, morphs.len() as u32);
    e.mem.set_u32(TRI_MORPH_ARRAY, array);
}

/// A C string in a block of its own.
fn text(e: &mut Engine, s: &[u8]) -> u32 {
    let at = e.mem.alloc(s.len() as u32 + 1);
    e.mem.write(at, s);
    e.mem.set_u8(at + s.len() as u32, 0);
    at
}

#[test]
fn facegen_model_egm_and_egt_data() {
    Diff::new(entry!(
        0x0065_9560,
        model::egm_data_new(Ptr<_>, u32) -> Ptr<_>
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&MODEL)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        world(e);
        let name = if case.word(0) == 1 {
            text(e, b"a.egm")
        } else {
            0
        };
        vec![block(e, 0x34), name]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_9670,
        model::egt_data_new(Ptr<_>, u32) -> Ptr<_>
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&MODEL)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        world(e);
        let name = if case.word(0) == 1 {
            text(e, b"a.egt")
        } else {
            0
        };
        vec![block(e, 0x34), name]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0065_9600, model::egm_data_drop(Ptr<_>)))
        .goes_by_address(BATCH_NATIVES)
        .family(&MODEL)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            vec![block(e, 0x34)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_9710, model::egt_data_drop(Ptr<_>)))
        .goes_by_address(BATCH_NATIVES)
        .family(&MODEL)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            vec![block(e, 0x34)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_9780, model::egt_data_load(u32) -> Ptr<_>))
        .goes_by_address(BATCH_NATIVES)
        .family(&MODEL)
        .family(&leaf::LEAVES)
        // The allocation: made, failing.
        .inputs(&[Input::Of(&[0, 0x34])])
        .setup(|e, case: &Case| {
            world(e);
            e.mem.set_u32(NEW_FAILS, case.word(0));
            vec![text(e, b"head.egt")]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0065_99d0,
        model::egm_data_delete(Ptr<_>, u32) -> Ptr<_>
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&MODEL)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_fffe])])
    .setup(|e, case: &Case| {
        world(e);
        vec![block(e, 0x34), case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_9ab0,
        model::egt_data_delete(Ptr<_>, u32) -> Ptr<_>
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&MODEL)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_fffe])])
    .setup(|e, case: &Case| {
        world(e);
        vec![block(e, 0x34), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_model_mesh_and_texture_data() {
    Diff::new(entry!(0x0065_9800, model::mesh_data_new(Ptr<_>) -> Ptr<_>))
        .goes_by_address(BATCH_NATIVES)
        .family(&MODEL)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            vec![block(e, 0x24)]
        })
        .run()
        .assert_same();
    // Additional vertices, EGM data: each present or not.
    let shapes = [Input::Flag, Input::Flag];
    Diff::new(entry!(0x0065_98d0, model::mesh_data_drop(Ptr<_>)))
        .goes_by_address(BATCH_NATIVES)
        .family(&MODEL)
        .family(&leaf::LEAVES)
        .inputs(&shapes)
        .setup(|e, case: &Case| {
            world(e);
            let geometry = geometry(e, true);
            vec![mesh_data(e, geometry, case.word(1) == 1, case.word(0) == 1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0065_9c10,
        model::mesh_data_delete(Ptr<_>, u32) -> Ptr<_>
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&MODEL)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case: &Case| {
        world(e);
        let geometry = geometry(e, true);
        let mesh = mesh_data(e, geometry, case.word(0) == 1, case.word(0) == 1);
        vec![mesh, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_9a00,
        model::texture_data_new(Ptr<_>) -> Ptr<_>
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&MODEL)
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        world(e);
        vec![block(e, 0xc)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0065_9a20, model::texture_data_drop(Ptr<_>)))
        .goes_by_address(BATCH_NATIVES)
        .family(&MODEL)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, case: &Case| {
            world(e);
            vec![texture_data(e, case.word(0) == 1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0065_9c40,
        model::texture_data_delete(Ptr<_>, u32) -> Ptr<_>
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&MODEL)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case: &Case| {
        world(e);
        vec![texture_data(e, case.word(0) == 1), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_model_construct_and_destroy() {
    Diff::new(entry!(0x0065_9ae0, model::model_new(Ptr<_>) -> Ptr<_>))
        .goes_by_address(BATCH_NATIVES)
        .family(&MODEL)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            vec![block(e, 0x10)]
        })
        .run()
        .assert_same();
    // The mesh data, the texture data: each present or not.
    Diff::new(entry!(0x0065_9b50, model::model_drop(Ptr<_>)))
        .goes_by_address(BATCH_NATIVES)
        .family(&MODEL)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case: &Case| {
            world(e);
            let geometry = geometry(e, true);
            let mesh = if case.word(0) == 1 {
                mesh_data(e, geometry, true, true)
            } else {
                0
            };
            let texture = if case.word(1) == 1 {
                texture_data(e, true)
            } else {
                0
            };
            vec![model_of(e, mesh, texture)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0065_9b20,
        model::model_delete(Ptr<_>, u32) -> Ptr<_>
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&MODEL)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case: &Case| {
        world(e);
        let geometry = geometry(e, false);
        let mesh = if case.word(0) == 1 {
            mesh_data(e, geometry, false, false)
        } else {
            0
        };
        let texture = texture_data(e, false);
        vec![model_of(e, mesh, texture), case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_be60,
        model::extra_data_new(Ptr<_>, u32) -> Ptr<_>
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&MODEL)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, case: &Case| {
        world(e);
        let model = if case.word(0) == 1 {
            model_of(e, 0, 0)
        } else {
            0
        };
        vec![block(e, 0x10), model]
    })
    .run()
    .assert_same();
}

/// The model of `load`'s and `load_model_mesh`'s cases: mesh data already there or not, texture
/// data already there or not.
fn loading_model(e: &mut Engine, mesh: bool, texture: bool) -> u32 {
    let mesh = if mesh {
        let geometry = geometry(e, true);
        mesh_data(e, geometry, true, false)
    } else {
        0
    };
    let texture = if texture { texture_data(e, true) } else { 0 };
    model_of(e, mesh, texture)
}

#[test]
fn facegen_model_load() {
    Diff::new(entry!(
        0x0065_9c70,
        model::load(Ptr<_>, u32, u32, u32, u32, i32, u8) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&MODEL)
    .family(&leaf::LEAVES)
    .inputs(&[
        // Face generation on, off (other bits above the byte).
        Input::Of(&[1, 0, 0x100]),
        // Mesh data there, an EGM name, texture data there, an EGT name.
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case: &Case| {
        world(e);
        e.mem.set_u32(ENABLED, case.word(0));
        let this = loading_model(e, case.word(1) == 1, case.word(3) == 1);
        let egm = if case.word(2) == 1 {
            text(e, b"head.egm")
        } else {
            0
        };
        let egt = if case.word(4) == 1 {
            text(e, b"head.egt")
        } else {
            0
        };
        vec![this, egm, 0, 0, egt, 0, 0]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_a760,
        model::load_texture_data(Ptr<_>, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&MODEL)
    .family(&leaf::LEAVES)
    // Texture data there, an EGT name, its allocation failing.
    .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 0xc])])
    .setup(|e, case: &Case| {
        world(e);
        e.mem.set_u32(NEW_FAILS, case.word(2));
        let this = loading_model(e, false, case.word(0) == 1);
        let egt = if case.word(1) == 1 {
            text(e, b"head.egt")
        } else {
            0
        };
        vec![this, egt]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0065_a840, model::texture_from_mesh_name(Ptr<_>)))
        .goes_by_address(BATCH_NATIVES)
        .family(&MODEL)
        .family(&leaf::LEAVES)
        .inputs(&[
            // Texture data there; the mesh's name: none, with an extension, none, several dots,
            // only the extension.
            Input::Flag,
            Input::Of(&[0, 1, 2, 3, 4]),
        ])
        .setup(|e, case: &Case| {
            world(e);
            let this = loading_model(e, true, case.word(0) == 1);
            let name: &[u8] = match case.word(1) {
                1 => b"meshes\\head.nif",
                2 => b"noext",
                3 => b"a.b.c",
                4 => b".egm",
                _ => b"",
            };
            let name = if name.is_empty() { 0 } else { text(e, name) };
            e.mem.set_u32(MESH_NAME, name);
            vec![this]
        })
        .run()
        .assert_same();
}

/// `LoadModelMesh`'s case: what the stand-ins answer and the objects they hand out. Words: the
/// way (0 load; 1 mesh data there; 2 no EGM name; 3 its mesh data not allocated, no paths), the
/// model path (0 none; 1 loaded; 2 not loaded), the kind (0, 1, 2, -1), the children (0 one,
/// named for kind 0; 1 none, one named otherwise, one named for kind 1; 2 two named otherwise; 3
/// the deep copy fails), the keep-properties byte, a skin instance, the tri path (0 none; 1 read
/// and fitting; 2 not read; 3 read, not fitting; 4 the tri data not allocated; 5 the morph data
/// not allocated), additional tri vertices.
fn load_model_mesh_case(e: &mut Engine, case: &Case) -> Vec<u32> {
    world(e);
    let way = case.word(0);
    let (model_path, tri_path) = if way == 3 {
        (0, 0)
    } else {
        (case.word(1), case.word(6))
    };
    let kind = case.word(2);
    let first = geometry(e, true);
    let second = geometry(e, true);
    let children = match case.word(3) {
        0 => vec![child(e, NAME_KIND_0, first)],
        1 => vec![
            0,
            child(e, NAME_OTHER, first),
            child(e, NAME_KIND_1, second),
        ],
        _ => vec![child(e, NAME_OTHER, first), child(e, NAME_OTHER, second)],
    };
    let list = e.mem.alloc(4 * children.len() as u32);
    for (i, &c) in (0u32..).zip(&children) {
        e.mem.set_u32(list + 4 * i, c);
    }
    e.mem.set_u32(CHILD_LIST, list);
    e.mem.set_u32(CHILDREN, children.len() as u32);
    let copy_root = if case.word(3) == 3 { 0 } else { block(e, 0x40) };
    e.mem.set_u32(COPY_ROOT, copy_root);
    let root = block(e, 0x60);
    e.mem
        .set_u32(LOADED_ROOT, if model_path == 1 { root } else { 0 });
    let skin = if case.word(5) == 1 { block(e, 0x20) } else { 0 };
    e.mem.set_u32(SKIN, skin);
    e.mem.set_u32(VERTICES, V);
    e.mem.set_u32(READ_OK, u32::from(tri_path != 2));
    let extra = 2 * case.word(7);
    let morphs: &[u32] = if tri_path == 3 {
        &[V + 7, V - 2]
    } else {
        &[V + 7, V]
    };
    tri_world(e, V + extra, morphs);
    match (way, tri_path) {
        (3, _) => e.mem.set_u32(NEW_FAILS, 0x24),
        (_, 4) => e.mem.set_u32(NEW_FAILS, 0xf0),
        (_, 5) => e
            .mem
            .set_u32(NI_FAILS, if kind == u32::MAX { 0x18 } else { 0xc }),
        _ => {}
    }
    let this = loading_model(e, way == 1, false);
    let egm = if way == 2 { 0 } else { text(e, b"head.egm") };
    let model = if model_path == 0 {
        0
    } else {
        text(e, b"meshes\\head.nif")
    };
    let tri = if tri_path == 0 {
        0
    } else {
        text(e, b"head.tri")
    };
    vec![this, egm, model, tri, kind, case.word(4)]
}

#[test]
fn facegen_model_load_model_mesh() {
    Diff::new(entry!(
        0x0065_9ce0,
        model::load_model_mesh(Ptr<_>, u32, u32, u32, i32, u8) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&MODEL)
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[1, 0, 2]),
        Input::Of(&[0, 1, 2, 0xffff_ffff]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 0x100]),
        Input::Flag,
        Input::Of(&[1, 0, 2, 3, 4, 5]),
        Input::Of(&[1, 0]),
    ])
    .setup(load_model_mesh_case)
    .max_cases(200)
    .run()
    .assert_same();
}

#[test]
fn facegen_model_tri_data() {
    Diff::new(entry!(0x0065_a4c0, model::tri_data_new(Ptr<_>) -> Ptr<_>))
        .goes_by_address(BATCH_NATIVES)
        .family(&MODEL)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            vec![block(e, 0xf0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_a680, model::tri_data_drop(Ptr<_>)))
        .goes_by_address(BATCH_NATIVES)
        .family(&MODEL)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            vec![block(e, 0xf0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0065_a650,
        model::tri_data_delete(Ptr<_>, u32) -> Ptr<_>
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&MODEL)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case: &Case| {
        world(e);
        vec![block(e, 0xf0), case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0065_a5a0, model::num_model_vtx(Ptr<_>) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&MODEL)
        .family(&leaf::LEAVES)
        // The vertex count; the morphs' counts: none, lower and higher ones, all higher, equal ones.
        .inputs(&[Input::Of(&[5, 0, 100]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case: &Case| {
            world(e);
            let morphs: &[u32] = match case.word(1) {
                1 => &[7, 3, 9, 2],
                2 => &[200],
                3 => &[5, 5, 0x8000_0000],
                _ => &[],
            };
            tri_world(e, case.word(0), morphs);
            vec![block(e, 0xf0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_c820, model::vector_48_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&MODEL)
        .family(&leaf::LEAVES)
        .setup(vector)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_c890, model::vector_48_drop(u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&MODEL)
        .family(&leaf::LEAVES)
        .setup(vector)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_c8f0, model::vector_90_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&MODEL)
        .family(&leaf::LEAVES)
        .setup(vector)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_c960, model::vector_90_drop(u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&MODEL)
        .family(&leaf::LEAVES)
        .setup(vector)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_c9c0, model::vector_a8_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&MODEL)
        .family(&leaf::LEAVES)
        .setup(vector)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_ca30, model::vector_a8_drop(u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&MODEL)
        .family(&leaf::LEAVES)
        .setup(vector)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_ca90, model::vector_c0_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&MODEL)
        .family(&leaf::LEAVES)
        .setup(vector)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_cb00, model::vector_c0_drop(u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&MODEL)
        .family(&leaf::LEAVES)
        .setup(vector)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_cb60, model::morphs_new(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&MODEL)
        .family(&leaf::LEAVES)
        .setup(vector)
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_cbd0, model::morphs_drop(u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&MODEL)
        .family(&leaf::LEAVES)
        .setup(vector)
        .run()
        .assert_same();
}

/// A member vector's 0x18 bytes.
fn vector(e: &mut Engine, _: &Case) -> Vec<u32> {
    world(e);
    vec![block(e, 0x18)]
}

/// `CreateNewMesh`'s case. Words: the model (0 whole; 1 no mesh data; 2 no `spModel`; 3 no
/// geometry data), a skin instance (0 none; 1 with skin data; 2 without), the allocation that
/// fails (none, the morph extra data's, the model extra data's), the morph extra data's constructor
/// answering 0.
fn create_new_mesh_case(e: &mut Engine, case: &Case) -> (u32, u32) {
    world(e);
    let geometry = geometry(e, case.word(0) != 3);
    let mesh = match case.word(0) {
        1 => 0,
        2 => mesh_data(e, 0, true, true),
        _ => mesh_data(e, geometry, true, true),
    };
    let this = model_of(e, mesh, 0);
    let (skin, skin_data) = match case.word(1) {
        1 => (block(e, 0x20), block(e, 0x20)),
        2 => (block(e, 0x20), 0),
        _ => (0, 0),
    };
    e.mem.set_u32(SKIN, skin);
    e.mem.set_u32(SKIN_DATA, skin_data);
    e.mem.set_u32(NI_FAILS, case.word(2));
    e.mem.set_u32(MORPH_EXTRA_FAILS, case.word(3));
    let clone = block(e, 0x100);
    e.mem.set_u32(clone, CLONE_VTABLE);
    e.mem.set_u32(CLONE, clone);
    let target = block(e, 4);
    (this, target)
}

#[test]
fn facegen_model_create_new_mesh() {
    Diff::new(entry!(
        0x0065_bbc0,
        model::create_new_mesh(Ptr<_>, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&MODEL)
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 0x18, 0x10]),
        Input::Flag,
    ])
    .setup(|e, case: &Case| {
        let (this, target) = create_new_mesh_case(e, case);
        vec![this, target]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0065_a910,
        model::make_mesh(Ptr<_>, u32, u32) -> bool
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&MODEL)
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0065_a970])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1]),
        Input::Of(&[0]),
        Input::Flag,
        // Coordinates, the morphs applied.
        Input::Flag,
        Input::Of(&[1, 0, 0x100]),
    ])
    .setup(|e, case: &Case| {
        let (this, target) = create_new_mesh_case(e, case);
        e.mem.set_u32(APPLIED, case.word(5));
        let coordinates = if case.word(4) == 1 { block(e, 0x40) } else { 0 };
        vec![this, coordinates, target]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_model_strided_and_iterators() {
    Diff::new(entry!(0x0065_a620, model::set_consistency(u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&MODEL)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 0x80, 0xffff_ffff])])
        .setup(|e, case: &Case| {
            world(e);
            vec![geometry(e, case.word(0) == 1), case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_b390, model::strided_set(u32, u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&MODEL)
        .family(&leaf::LEAVES)
        // The index, the stride, the point (its own block, or the array's own words at +4).
        .inputs(&[
            Input::Of(&[0, 1, 3]),
            Input::Of(&[12, 16, 0, 4]),
            Input::Flag,
        ])
        .setup(|e, case: &Case| {
            world(e);
            let array = block(e, 0x100);
            for k in 0..0x40 {
                e.mem.set_u32(array + 4 * k, 0x1000 + k);
            }
            let this = block(e, 8);
            e.mem.set_u32(this, array);
            e.mem.set_u32(this + 4, case.word(1));
            let point = if case.word(2) == 1 {
                array + 4
            } else {
                let point = block(e, 12);
                for k in 0..3 {
                    e.mem.set_u32(point + 4 * k, 0x7f80_0001 + k);
                }
                point
            };
            vec![this, case.word(0), point]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0065_b3e0, model::extra_data_count(u32, bool) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&MODEL)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 0x100, 0xff])])
        .setup(|e, case: &Case| {
            world(e);
            let this = block(e, 0x18);
            e.mem.set_u32(this + 0x10, 7);
            e.mem.set_u32(this + 0x14, 11);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0065_cf50,
        model::iterator_post_step(u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&MODEL)
    .family(&leaf::LEAVES)
    // The result: a block of its own, or the iterator itself; the unread word.
    .inputs(&[Input::Flag, Input::Of(&[0, 7])])
    .setup(|e, case: &Case| {
        world(e);
        let this = block(e, 8);
        e.mem.set_u32(this, 0x0300_0400);
        e.mem.set_u32(this + 4, 0x55);
        let result = if case.word(0) == 1 { this } else { block(e, 8) };
        vec![this, result, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0065_cf90, model::iterator_pre_step(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&MODEL)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            let this = block(e, 8);
            e.mem.set_u32(this, 0x0300_0400);
            vec![this]
        })
        .run()
        .assert_same();
}
