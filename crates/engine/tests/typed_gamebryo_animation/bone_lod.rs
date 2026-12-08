//! The differential tests of the bone LOD controller's typed functions
//! (`engine_typed::animation::bone_lod`) against their translations: the controller's sets,
//! arrays and skin infos, the stream's save and load machinery, the clone map and the viewer
//! strings, each built here from scratch.
//!
//! What stands in: the allocators, the reference counts, the arrays' and sets' helpers, the
//! stream's object and link-id functions, the map's lookup, the time controller's methods, the
//! viewer-string functions and one object vtable (its `IsEqual`, `ProcessClone`, clone and
//! register slots). Everything else runs translated on one side and typed on the other.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{bone_lod, ANIMATION};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// The object vtable's slots: delete (+4), RTTI (+8), clone (+0x48), register (+0x54), compare
/// (+0x5c) and process (+0x68).
const OBJECT_VTABLE: u32 = 0x0002_0000;
const DELETE_SLOT: u32 = 0x0001_0500;
const CHILD: u32 = 0x0001_0510;
const CLONE_SLOT: u32 = 0x0001_0520;
const PROCESS_SLOT: u32 = 0x0001_0530;
const RTTI_SLOT: u32 = 0x0001_0540;
/// The clone map's vtable slots: hash (+4) and key compare (+8).
const MAP_HASH: u32 = 0x0001_0550;
const MAP_EQUAL: u32 = 0x0001_0560;
/// The stream doubles: the save write (+0xc of the output at +0x250), the save link (the
/// stream's vtable +0x30), the load read (+8 of the input at +0x24c).
const WRITE: u32 = 0x0001_0570;
const LINK: u32 = 0x0001_0580;
const READ: u32 = 0x0001_0590;
/// The controller's offsets (Xbox PDB, the same on PC).
const LOD: u32 = 0x34;
const NUM_LODS: u32 = 0x38;
const BONE_ARRAY: u32 = 0x3c;
const SKIN_ARRAY: u32 = 0x4c;
const SKIN_SET: u32 = 0x5c;
const AV_FLAGS: u32 = 0x30;
const TARGET: u32 = 0x2c;
/// The exe's data: `NiNode::ms_RTTI`, the global LOD, the class's RTTI and the names.
const NI_NODE_RTTI: u32 = 0x011f_4428;
const GLOBAL_LOD: u32 = 0x011a_90c4;
const CLASS_RTTI: u32 = 0x011f_405c;
/// The callees.
const TIME_CONTROLLER_REGISTER_STREAMABLES: u32 = 0x00a6_d0f0;
const TIME_CONTROLLER_LINK_OBJECT: u32 = 0x00a6_d500;
const TIME_CONTROLLER_IS_EQUAL: u32 = 0x00a6_cc80;
const TIME_CONTROLLER_PROCESS_CLONE: u32 = 0x00a6_d0c0;
const TIME_CONTROLLER_SAVE_BINARY: u32 = 0x00a6_d730;
const TIME_CONTROLLER_LOAD_BINARY: u32 = 0x00a6_d5e0;
const TIME_CONTROLLER_CONSTRUCT: u32 = 0x00a6_d220;
const TIME_CONTROLLER_DESTRUCT: u32 = 0x00a6_d290;
const TIME_CONTROLLER_COPY_MEMBERS: u32 = 0x00a6_cfe0;
const BASE_POST_LINK_OBJECT: u32 = 0x00a8_9af0;
const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const STREAM_READ_LINK_ID: u32 = 0x00a6_45b0;
const MAP_GET_AT: u32 = 0x00a5_3c30;
const ARRAY_SET_SIZE: u32 = 0x00a9_0180;
const ARRAY_SET_AT: u32 = 0x00ba_3aa0;
const SET_REALLOC: u32 = 0x00a3_11e0;
const ALLOCATE: u32 = 0x00aa_1070;
const FREE: u32 = 0x00aa_10f0;
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const SIZED_DELETE: u32 = 0x00aa_1460;
const SMALL_ALLOCATE: u32 = 0x00aa_3e40;
const SMALL_FREE: u32 = 0x00aa_4060;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_SIGNED: u32 = 0x00a7_d4d0;
const NI_GET_VIEWER_STRING_UNSIGNED: u32 = 0x00a7_d510;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// The constructor, the LOD switch and the destructor's first step, which the translations
/// reach with a plain Rust call.
const CONSTRUCT: u32 = 0x00a5_50b0;
const SET_BONE_LOD: u32 = 0x00a5_41f0;
const FREE_SETS: u32 = 0x00a5_5190;

fn word(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

/// The allocators, the reference counts, the arrays' and sets' helpers, the object vtable and
/// the time controller's no-op methods.
fn engine(e: &mut Engine) {
    e.register(SMALL_ALLOCATE, |e, a| {
        let block = e.mem.alloc(a[1]);
        e.mem.write(block, &vec![0xcd; a[1] as usize]);
        word(block)
    });
    e.register(SMALL_FREE, |_, _| Ret::default());
    e.register(ALLOCATE, |e, a| word(e.mem.alloc(a[0].max(4))));
    e.register(FREE, |_, _| Ret::default());
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], value);
        word(value)
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], value);
        word(value)
    });
    e.register(ARRAY_SET_SIZE, |e, a| {
        let array = a[0];
        let block = e.mem.alloc(4 * a[1]);
        let old = e.mem.u32(array + 4);
        for i in 0..u32::from(e.mem.u16(array + 8)) {
            let item = e.mem.u32(old + 4 * i);
            e.mem.set_u32(block + 4 * i, item);
        }
        e.mem.set_u32(array + 4, block);
        e.mem.set_u16(array + 8, a[1] as u16);
        Ret::default()
    });
    e.register(ARRAY_SET_AT, |e, a| {
        let value = e.mem.u32(a[2]);
        let base = e.mem.u32(a[0] + 4);
        e.mem.set_u32(base + 4 * a[1], value);
        if a[1] >= u32::from(e.mem.u16(a[0] + 0xa)) {
            e.mem.set_u16(a[0] + 0xa, a[1] as u16 + 1);
        }
        Ret::default()
    });
    e.register(SET_REALLOC, |e, a| {
        let block = e.mem.alloc(4 * a[1]);
        for i in 0..e.mem.u32(a[0] + 8) {
            let item = e.mem.u32(e.mem.u32(a[0]) + 4 * i);
            e.mem.set_u32(block + 4 * i, item);
        }
        e.mem.set_u32(a[0], block);
        e.mem.set_u32(a[0] + 4, a[1]);
        Ret::default()
    });
    e.register(DELETE_SLOT, |_, _| Ret::default());
    e.register(CHILD, |e, a| word(u32::from(e.mem.u32(a[0] + 0xc) == a[1])));
    e.register(CLONE_SLOT, |e, a| word(e.mem.u32(a[0] + 0x14)));
    e.register(PROCESS_SLOT, |_, _| Ret::default());
    e.register(RTTI_SLOT, |e, a| word(e.mem.u32(a[0] + 0x10)));
    let mut slots = vec![0u32; 0x1b];
    slots[1] = DELETE_SLOT;
    slots[2] = RTTI_SLOT;
    slots[0x48 / 4] = CLONE_SLOT;
    slots[0x54 / 4] = CHILD;
    slots[0x5c / 4] = CHILD;
    slots[0x68 / 4] = PROCESS_SLOT;
    e.put_vtable(OBJECT_VTABLE, &slots);
}

/// A counted object (the vtable above, one reference) as large as a geometry, so its flags
/// (+0x30) and skin instance (+0xBC) exist.
fn object(e: &mut Engine) -> u32 {
    let object = e.mem.alloc(0xc0);
    e.mem.set_u32(object, OBJECT_VTABLE);
    e.mem.set_u32(object + 4, 1);
    object
}

fn set(e: &mut Engine, items: &[u32]) -> u32 {
    let set = e.mem.alloc(0xc);
    let block = e.mem.alloc(4 * items.len() as u32 + 4);
    for (i, item) in items.iter().enumerate() {
        e.mem.set_u32(block + 4 * i as u32, *item);
    }
    e.mem.set_u32(set, block);
    e.mem.set_u32(set + 4, items.len() as u32);
    e.mem.set_u32(set + 8, items.len() as u32);
    set
}

fn fill_array(e: &mut Engine, array: u32, items: &[u32]) {
    let block = e.mem.alloc(4 * items.len() as u32 + 4);
    for (i, item) in items.iter().enumerate() {
        e.mem.set_u32(block + 4 * i as u32, *item);
    }
    e.mem.set_u32(array + 4, block);
    e.mem.set_u16(array + 8, items.len() as u16);
    e.mem.set_u16(array + 0xa, items.len() as u16);
    e.mem.set_u16(array + 0xe, 1);
}

fn skin_info(e: &mut Engine, geometry: u32, instance: u32) -> u32 {
    let info = e.mem.alloc(8);
    e.mem.set_u32(info, geometry);
    e.mem.set_u32(info + 4, instance);
    info
}

/// A controller with bone sets `bones`, skin sets `skins` and skinned geometry `geometries`,
/// `lods` LODs at LOD `lod`.
fn controller(
    e: &mut Engine,
    lods: u32,
    lod: u32,
    bones: &[u32],
    skins: &[u32],
    geometries: &[u32],
) -> u32 {
    let this = e.mem.alloc(0x68);
    e.mem.set_u32(this, OBJECT_VTABLE);
    e.mem.set_u32(this + NUM_LODS, lods);
    e.mem.set_u32(this + LOD, lod);
    fill_array(e, this + BONE_ARRAY, bones);
    fill_array(e, this + SKIN_ARRAY, skins);
    let geometry_set = set(e, geometries);
    for offset in [0u32, 4, 8] {
        let value = e.mem.u32(geometry_set + offset);
        e.mem.set_u32(this + SKIN_SET + offset, value);
    }
    this
}

/// The stream's save side: an output at +0x250 whose write (+0xC) answers 4, and a vtable whose
/// link slot (+0x30) does nothing.
fn save_stream(e: &mut Engine) -> u32 {
    e.register(WRITE, |_, _| word(4));
    e.register(LINK, |_, _| Ret::default());
    let output = e.mem.alloc(0x10);
    e.mem.set_u32(output + 0xc, WRITE);
    let stream = e.mem.alloc(0x254);
    e.mem.set_u32(stream + 0x250, output);
    let mut slots = vec![0u32; 0xd];
    slots[0x30 / 4] = LINK;
    e.put_vtable(0x0002_2000, &slots);
    e.mem.set_u32(stream, 0x0002_2000);
    stream
}

#[test]
fn bone_lod_register_streamables() {
    Diff::new(entry!(
        0x00a5_3d00,
        bone_lod::register_streamables(Ptr<_>, Ptr) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        engine(e);
        let instance = object(e);
        let info = skin_info(e, 0x6000, instance);
        let empty = skin_info(e, 0x6000, 0);
        let skins = set(e, &[info, empty]);
        let this = controller(e, 1, 0, &[], &[skins, 0], &[]);
        let answer = case.word(0);
        e.register_double(TIME_CONTROLLER_REGISTER_STREAMABLES, move |_, _| {
            word(answer)
        });
        vec![this, 0x700]
    })
    .run()
    .assert_same();
}

#[test]
fn bone_lod_link_object() {
    Diff::new(entry!(0x00a5_3d70, bone_lod::link_object(Ptr<_>, Ptr)))
        .family(&ANIMATION)
        .setup(|e, _| {
            engine(e);
            e.register(TIME_CONTROLLER_LINK_OBJECT, |_, _| Ret::default());
            let next = Rc::new(Cell::new(0x0900_0000u32));
            let counter = next.clone();
            e.register_double(STREAM_GET_OBJECT_FROM_LINK_ID, move |_, _| {
                counter.set(counter.get() + 0x10);
                word(counter.get())
            });
            let old_instance = object(e);
            let bones = set(e, &[1, 2]);
            let info = skin_info(e, 0, old_instance);
            let skins = set(e, &[info]);
            let this = controller(e, 1, 0, &[bones, 0], &[skins], &[3]);
            let instance = 0x0900_0040u32;
            e.map(0x0900_0000, 0x100);
            e.mem.set_u32(instance, OBJECT_VTABLE);
            e.mem.set_u32(instance + 4, 1);
            vec![this, 0x700]
        })
        .run()
        .assert_same();
}

#[test]
fn bone_lod_is_equal() {
    Diff::new(entry!(
        0x00a5_3ea0,
        bone_lod::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        engine(e);
        let base = case.word(0);
        e.register_double(TIME_CONTROLLER_IS_EQUAL, move |_, _| word(base));
        let bone = object(e);
        let other_bone = object(e);
        e.mem.set_u32(bone + 0xc, other_bone);
        let geometry = object(e);
        let instance = object(e);
        let other_geometry = object(e);
        let other_instance = object(e);
        e.mem.set_u32(geometry + 0xc, other_geometry);
        e.mem.set_u32(instance + 0xc, other_instance);
        let ours_bones = set(e, &[bone]);
        let theirs_bones = set(e, &[other_bone]);
        let ours_info = skin_info(e, geometry, instance);
        let theirs_info = skin_info(e, other_geometry, other_instance);
        let ours_skins = set(e, &[ours_info]);
        let theirs_skins = set(e, &[theirs_info]);
        let this = controller(e, 2, 0, &[ours_bones, 0], &[ours_skins], &[geometry]);
        let other = controller(
            e,
            2,
            0,
            &[theirs_bones, 0],
            &[theirs_skins],
            &[other_geometry],
        );
        match case.word(1) {
            0 => {}
            1 => e.mem.set_u32(other + LOD, 1),
            2 => {
                let base = e.mem.u32(other + BONE_ARRAY + 4);
                e.mem.set_u32(base + 4, ours_bones);
            }
            3 => e.mem.set_u32(other + SKIN_SET + 8, 0),
            4 => e.mem.set_u32(instance + 0xc, 0),
            _ => e.mem.set_u32(other + NUM_LODS, 3),
        }
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn bone_lod_set_bone_lod() {
    Diff::new(entry!(
        0x00a5_41f0,
        bone_lod::set_bone_lod(Ptr<_>, i32) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[u32::MAX, 0, 1, 2, 3]), Input::Of(&[3, 0])])
    .setup(|e, case| {
        engine(e);
        let bones: Vec<u32> = (0..3).map(|_| object(e)).collect();
        let sets: Vec<u32> = bones.iter().map(|b| set(e, &[*b])).collect();
        let skinned = object(e);
        let instance = object(e);
        let info = skin_info(e, skinned, instance);
        let skins = set(e, &[info]);
        let this = controller(e, case.word(1), 0, &sets, &[0, skins, 0], &[skinned]);
        for bone in &bones {
            e.mem.set_u32(bone + AV_FLAGS, 0x12);
        }
        e.mem.set_u32(skinned + AV_FLAGS, 0x10);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn bone_lod_post_link_object() {
    Diff::new(entry!(0x00a5_4340, bone_lod::post_link_object(Ptr<_>, Ptr)))
        .family(&ANIMATION)
        .translation_calls_plainly(&[SET_BONE_LOD])
        .inputs(&[Input::Of(&[0, 1, u32::MAX])])
        .setup(|e, case| {
            engine(e);
            e.register(BASE_POST_LINK_OBJECT, |_, _| Ret::default());
            let bone = object(e);
            let bones = set(e, &[bone]);
            let this = controller(e, 2, case.word(0), &[0, bones], &[], &[]);
            vec![this, 0x700]
        })
        .run()
        .assert_same();
}

#[test]
fn bone_lod_process_clone() {
    Diff::new(entry!(0x00a5_4440, bone_lod::process_clone(Ptr<_>, Ptr)))
        .family(&ANIMATION)
        .translation_calls_plainly(&[SET_BONE_LOD])
        .setup(|e, _| {
            engine(e);
            e.register(TIME_CONTROLLER_PROCESS_CLONE, |_, _| Ret::default());
            e.register(MAP_HASH, |_, _| word(0));
            e.register(MAP_EQUAL, |_, a| word(u32::from(a[1] == a[2])));
            let bone = object(e);
            let bone_clone = object(e);
            let unmapped_bone = object(e);
            let geometry = object(e);
            let geometry_clone = object(e);
            let instance = object(e);
            let instance_clone = object(e);
            e.mem.set_u32(instance + 0x14, instance_clone);
            let bones = set(e, &[bone, unmapped_bone]);
            let info = skin_info(e, geometry, instance);
            let skins = set(e, &[info]);
            let this = controller(e, 2, 1, &[bones, 0], &[0, skins], &[geometry]);
            e.register(TIME_CONTROLLER_CONSTRUCT, |_, _| Ret::default());
            let block = e.mem.alloc(0x68);
            let clone = e.call(CONSTRUCT, &args![block]).u32();
            e.mem.set_u32(clone + LOD, 1);
            e.mem.set_u32(clone + NUM_LODS, 2);
            // The clone's skin array already holds one element, so the null LOD's inline SetAt
            // overwrites it and lowers the count.
            let held = e.mem.alloc(0x10);
            e.mem.set_u32(held, 0x1234);
            e.mem.set_u32(clone + SKIN_ARRAY + 4, held);
            e.mem.set_u16(clone + SKIN_ARRAY + 8, 1);
            e.mem.set_u16(clone + SKIN_ARRAY + 0xa, 1);
            e.mem.set_u16(clone + SKIN_ARRAY + 0xc, 1);
            e.mem.set_u16(clone + SKIN_ARRAY + 0xe, 1);
            // The map: one bucket holding this -> clone, bone -> bone_clone, geometry ->
            // geometry_clone.
            let map = e.mem.alloc(0x10);
            e.put_vtable(0x0002_1000, &[0, MAP_HASH, MAP_EQUAL]);
            e.mem.set_u32(map, 0x0002_1000);
            let mut head = 0u32;
            for (key, value) in [
                (this, clone),
                (bone, bone_clone),
                (geometry, geometry_clone),
            ] {
                let item = e.mem.alloc(0xc);
                e.mem.set_u32(item, head);
                e.mem.set_u32(item + 4, key);
                e.mem.set_u32(item + 8, value);
                head = item;
            }
            let buckets = e.mem.alloc(4);
            e.mem.set_u32(buckets, head);
            e.mem.set_u32(map + 8, buckets);
            let cloning = e.mem.alloc(4);
            e.mem.set_u32(cloning, map);
            e.register_double(MAP_GET_AT, move |e, a| {
                e.mem.set_u32(a[2], clone);
                word(1)
            });
            vec![this, cloning]
        })
        .run()
        .assert_same();
}

#[test]
fn bone_lod_save_binary() {
    Diff::new(entry!(0x00a5_49d0, bone_lod::save_binary(Ptr<_>, Ptr)))
        .family(&ANIMATION)
        .setup(|e, _| {
            engine(e);
            e.register(TIME_CONTROLLER_SAVE_BINARY, |_, _| Ret::default());
            let stream = save_stream(e);
            let bones = set(e, &[0xb1, 0xb2]);
            let info = skin_info(e, 0x61, 0x62);
            let skins = set(e, &[info]);
            let this = controller(e, 3, 1, &[bones, 0], &[0, skins], &[0x71]);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn bone_lod_load_binary() {
    Diff::new(entry!(0x00a5_4c40, bone_lod::load_binary(Ptr<_>, Ptr)))
        .family(&ANIMATION)
        .setup(|e, _| {
            engine(e);
            e.register(TIME_CONTROLLER_LOAD_BINARY, |_, _| Ret::default());
            e.register(TIME_CONTROLLER_CONSTRUCT, |_, _| Ret::default());
            e.register(STREAM_READ_LINK_ID, |_, _| Ret::default());
            // LOD, LOD count, 2 bone sets (3 bones, 0 bones), 1 skin set (2 infos), 1 geometry.
            let words: Rc<RefCell<std::vec::IntoIter<u32>>> =
                Rc::new(RefCell::new(vec![1u32, 2, 2, 3, 0, 1, 2, 1].into_iter()));
            let next = words.clone();
            e.register_double(READ, move |e, a| {
                assert_eq!(e.mem.u32(a[3]), 4);
                e.mem.set_u32(a[1], next.borrow_mut().next().unwrap());
                word(4)
            });
            let input = e.mem.alloc(0x10);
            e.mem.set_u32(input + 8, READ);
            let stream = e.mem.alloc(0x254);
            e.mem.set_u32(stream + 0x24c, input);
            let block = e.mem.alloc(0x68);
            let this = e.call(CONSTRUCT, &args![block]).u32();
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn bone_lod_construct() {
    Diff::new(entry!(0x00a5_50b0, bone_lod::construct(Ptr<_>) -> Ptr<_>))
        .family(&ANIMATION)
        .setup(|e, _| {
            engine(e);
            e.register(TIME_CONTROLLER_CONSTRUCT, |_, _| Ret::default());
            let block = e.mem.alloc(0x68);
            e.mem.write(block, &[0xcd; 0x68]);
            vec![block]
        })
        .run()
        .assert_same();
}

#[test]
fn bone_lod_target_is_required_type() {
    Diff::new(entry!(
        0x00a5_5130,
        bone_lod::target_is_required_type(Ptr<_>) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        engine(e);
        let this = controller(e, 1, 0, &[], &[], &[]);
        e.map(NI_NODE_RTTI, 8);
        e.mem.set_u32(NI_NODE_RTTI + 4, 0);
        let target = object(e);
        e.mem.set_u32(this + TARGET, target);
        let base = e.mem.alloc(8);
        let derived = e.mem.alloc(8);
        e.mem.set_u32(derived + 4, base);
        e.mem.set_u32(target + 0x10, derived);
        match case.word(0) {
            0 => e.mem.set_u32(this + TARGET, 0),
            1 => e.mem.set_u32(base + 4, NI_NODE_RTTI),
            2 => e.mem.set_u32(base + 4, 0),
            _ => e.mem.set_u32(target + 0x10, 0),
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn bone_lod_update() {
    Diff::new(entry!(0x00a5_5160, bone_lod::update(Ptr<_>, f32)))
        .family(&ANIMATION)
        .translation_calls_plainly(&[SET_BONE_LOD])
        .inputs(&[Input::Of(&[u32::MAX, 0, 1, 2, 3]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            engine(e);
            e.map(GLOBAL_LOD, 4);
            e.set_global(GLOBAL_LOD, case.word(0) as i32);
            let bone = object(e);
            let bones = set(e, &[bone]);
            let this = controller(e, 2, case.word(1), &[bones, 0], &[], &[]);
            vec![this, 1.0f32.to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn bone_lod_free_sets() {
    Diff::new(entry!(0x00a5_5190, bone_lod::free_sets(Ptr<_>)))
        .family(&ANIMATION)
        .setup(|e, _| {
            engine(e);
            let instance = object(e);
            let bones = set(e, &[1]);
            let info = skin_info(e, 2, instance);
            let skins = set(e, &[info, 0]);
            let this = controller(e, 1, 0, &[bones, 0], &[skins], &[3]);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn bone_lod_create_clone() {
    Diff::new(entry!(
        0x00a5_52c0,
        bone_lod::create_clone(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&ANIMATION)
    .translation_calls_plainly(&[CONSTRUCT])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        engine(e);
        e.register(TIME_CONTROLLER_CONSTRUCT, |_, _| Ret::default());
        e.register(TIME_CONTROLLER_COPY_MEMBERS, |_, _| Ret::default());
        let allocates = case.word(0);
        e.register_double(OPERATOR_NEW, move |e, a| {
            if allocates != 0 {
                word(e.mem.alloc(a[0]))
            } else {
                word(0)
            }
        });
        e.map(0, 0x40);
        let this = controller(e, 1, 2, &[], &[], &[]);
        e.mem.set_u32(this + NUM_LODS, 4);
        vec![this, 0x900]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn bone_lod_create() {
    Diff::new(entry!(0x00a5_5300, bone_lod::create() -> Ptr<_>))
        .family(&ANIMATION)
        .translation_calls_plainly(&[CONSTRUCT])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            engine(e);
            e.register(TIME_CONTROLLER_CONSTRUCT, |_, _| Ret::default());
            let allocates = case.word(0);
            e.register_double(OPERATOR_NEW, move |e, a| {
                if allocates != 0 {
                    word(e.mem.alloc(a[0]))
                } else {
                    word(0)
                }
            });
            vec![]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn bone_lod_get_viewer_strings() {
    Diff::new(entry!(
        0x00a5_5320,
        bone_lod::get_viewer_strings(Ptr<_>, Ptr)
    ))
    .family(&ANIMATION)
    .setup(|e, _| {
        engine(e);
        e.map(CLASS_RTTI, 4);
        e.set_global(CLASS_RTTI, 0x0109_f0f0u32);
        e.register(NI_GET_VIEWER_STRING, |_, _| word(0x91));
        e.register(NI_GET_VIEWER_STRING_SIGNED, |_, _| word(0x92));
        e.register(NI_GET_VIEWER_STRING_UNSIGNED, |_, _| word(0x93));
        e.register(STRINGS_GROW, |_, _| Ret::default());
        e.register(STRINGS_SET_AT, |e, a| {
            let size = e.mem.u16(a[0] + 0xa);
            e.mem.set_u16(a[0] + 0xa, size + 1);
            Ret::default()
        });
        let this = controller(e, 3, u32::MAX, &[], &[], &[]);
        let strings = e.mem.alloc(0x10);
        e.mem.set_u16(strings + 8, 2);
        e.mem.set_u16(strings + 0xe, 1);
        vec![this, strings]
    })
    .run()
    .assert_same();
}

#[test]
fn bone_lod_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00a5_53f0,
        bone_lod::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&ANIMATION)
    .translation_calls_plainly(&[FREE_SETS])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        engine(e);
        e.register(TIME_CONTROLLER_DESTRUCT, |_, _| Ret::default());
        e.register(SIZED_DELETE, |_, _| Ret::default());
        let instance = object(e);
        let bones = set(e, &[1]);
        let info = skin_info(e, 2, instance);
        let skins = set(e, &[info, 0]);
        let this = controller(e, 1, 0, &[bones, 0], &[skins], &[3]);
        vec![this, case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}
