//! `NiParticleMeshes`'s natives against their translations: the thunks to the lines class, the
//! downward passes, creation, clone, world data, selective update flags, properties, visibility,
//! purge, viewer strings and RTTI.
//!
//! The world: a meshes object whose model data (+0xb8) holds an object at +0x70 with a vtable
//! whose slots hold registered test functions; every callee the functions reach is a double.

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{particle_meshes, NIMAIN};

const LINES_SAVE: u32 = 0x00a9_b1a0;
const LINES_REGISTER: u32 = 0x00a9_b190;
const LINES_IS_EQUAL: u32 = 0x00a8_9770;
const LINES_LOAD: u32 = 0x00a9_b180;
const LINES_LINK: u32 = 0x00a7_4780;
const LINES_COPY: u32 = 0x00a8_0400;
const NI_NEW: u32 = 0x00aa_13e0;
const SIZED_DELETE: u32 = 0x00aa_1460;
const BASE_CONSTRUCT: u32 = 0x00a9_b120;
const AV_UPDATE_DOWNWARD: u32 = 0x00a5_9f90;
const AV_00A59FD0: u32 = 0x00a5_9fd0;
const AV_UPDATE_WORLD: u32 = 0x00a6_8c60;
const AV_UPDATE_PROPERTIES: u32 = 0x00a5_a040;
const FN_00A29680: u32 = 0x00a2_9680;
const GEOMETRY_DESTRUCT: u32 = 0x00a8_0580;
const GEOMETRY_SET_SELECTIVE: u32 = 0x00a8_08f0;
const GEOMETRY_UPDATE_PROPERTIES_DOWNWARD: u32 = 0x00a8_0820;
const GEOMETRY_PURGE: u32 = 0x00a8_09b0;
const MODEL_DATA_00A98C90: u32 = 0x00a9_8c90;
const VIEWER_NAME: u32 = 0x00a7_d330;
const ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const RTTI: u32 = 0x011f_5f14;
const MESH_RTTI: u32 = 0x011f_5f64;
const TARGETS: u32 = 0x0330_0000;

/// A meshes object with model data and the object at +0x70, whose vtable's slots hold
/// registered test functions.
fn world(e: &mut Engine) -> (u32, u32, u32) {
    let vtable = e.mem.alloc(0x100);
    for slot in 0..0x40 {
        let target = TARGETS + 4 * slot;
        e.mem.set_u32(vtable + 4 * slot, target);
        e.register(target, |_, _| Ret::default());
    }
    let meshes = e.mem.alloc(0xcc);
    let model = e.mem.alloc(0x80);
    let target = e.mem.alloc(0x70);
    e.mem.set_u32(target, vtable);
    e.mem.set_u32(model + 0x70, target);
    e.mem.set_u32(meshes + 0xb8, model);
    (meshes, model, target)
}

#[test]
fn particle_meshes_get_rtti() {
    Diff::new(entry!(0x00a9_8ec0, particle_meshes::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();
}

/// The setup shared by the thunk Diffs: every lines target a double, and a meshes object.
fn thunk_setup(e: &mut Engine, c: &Case) -> Vec<u32> {
    for target in [
        LINES_SAVE,
        LINES_REGISTER,
        LINES_IS_EQUAL,
        LINES_LOAD,
        LINES_LINK,
        LINES_COPY,
    ] {
        e.register(target, |_, a| (a[0] ^ 0x1234).into_ret());
    }
    let this = e.mem.alloc(0xcc);
    vec![this, c.word(0)]
}

#[test]
fn particle_meshes_save_binary() {
    Diff::new(entry!(
        0x00a7_1d10,
        particle_meshes::save_binary(Ptr<particle_meshes::NiParticleMeshes>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Word])
    .setup(thunk_setup)
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_register_streamables() {
    Diff::new(entry!(
        0x00a7_4500,
        particle_meshes::register_streamables(Ptr<particle_meshes::NiParticleMeshes>, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Word])
    .setup(thunk_setup)
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_is_equal() {
    Diff::new(entry!(
        0x00a7_4510,
        particle_meshes::is_equal(Ptr<particle_meshes::NiParticleMeshes>, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Word])
    .setup(thunk_setup)
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_load_binary() {
    Diff::new(entry!(
        0x00a9_8ea0,
        particle_meshes::load_binary(Ptr<particle_meshes::NiParticleMeshes>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Word])
    .setup(thunk_setup)
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_link_object() {
    Diff::new(entry!(
        0x00a9_8eb0,
        particle_meshes::link_object(Ptr<particle_meshes::NiParticleMeshes>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Word])
    .setup(thunk_setup)
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_copy_members() {
    Diff::new(entry!(
        0x00a9_b140,
        particle_meshes::copy_members(Ptr<particle_meshes::NiParticleMeshes>, Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Word])
    .setup(|e, c| {
        e.register(LINES_COPY, |_, a| (a[0] ^ 0x1234).into_ret());
        let this = e.mem.alloc(0xcc);
        vec![this, c.word(0), 0x7000]
    })
    .run()
    .assert_same();
}

/// The setup shared by the downward-pass Diffs.
fn downward_setup(e: &mut Engine, c: &Case) -> Vec<u32> {
    e.register(AV_UPDATE_DOWNWARD, |_, _| Ret::default());
    e.register(AV_00A59FD0, |_, _| Ret::default());
    let this = e.mem.alloc(0xcc);
    let data = e.mem.alloc(0xc);
    e.mem.set_u32(data, c.f32(0).to_bits());
    e.mem.set_u8(data + 4, c.word(1).to_le_bytes()[0]);
    vec![this, data, 7]
}

#[test]
fn particle_meshes_update_downward_pass() {
    Diff::new(entry!(
        0x00a9_8e30,
        particle_meshes::update_downward_pass(Ptr<particle_meshes::NiParticleMeshes>, Ptr, u32)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::F32, Input::Word])
    .setup(downward_setup)
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_fn_00a98e50() {
    Diff::new(entry!(
        0x00a9_8e50,
        particle_meshes::fn_00a98e50(Ptr<particle_meshes::NiParticleMeshes>, Ptr, u32)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::F32, Input::Word])
    .setup(downward_setup)
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_create() {
    Diff::new(entry!(
        0x00a9_8e70,
        particle_meshes::create() -> Ptr<particle_meshes::NiParticleMeshes>
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        if c.word(0) == 1 {
            e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
        } else {
            e.register(NI_NEW, |_, _| 0u32.into_ret());
        }
        e.register(BASE_CONSTRUCT, |_, _| Ret::default());
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00a9_8ed0,
        particle_meshes::scalar_deleting_destructor(
            Ptr<particle_meshes::NiParticleMeshes>,
            u32,
        )
            -> Ptr<particle_meshes::NiParticleMeshes>
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        e.register(GEOMETRY_DESTRUCT, |_, _| Ret::default());
        e.register(SIZED_DELETE, |_, _| Ret::default());
        let this = e.mem.alloc(0xcc);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_create_clone() {
    Diff::new(entry!(
        0x00a9_8f00,
        particle_meshes::create_clone(
            Ptr<particle_meshes::NiParticleMeshes>,
            Ptr,
        ) -> Ptr<particle_meshes::NiParticleMeshes>
    ))
    .family(&NIMAIN)
    .translation_calls_plainly(&[0x00a9_b140])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        if c.word(0) == 1 {
            e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
        } else {
            e.register(NI_NEW, |_, _| 0u32.into_ret());
        }
        e.register(BASE_CONSTRUCT, |_, _| Ret::default());
        e.register(LINES_COPY, |_, _| Ret::default());
        vec![0x7000, 0x55]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_update_world_data() {
    Diff::new(entry!(
        0x00a9_8f60,
        particle_meshes::update_world_data(Ptr<particle_meshes::NiParticleMeshes>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::F32, Input::Flag])
    .setup(|e, c| {
        e.register(AV_UPDATE_WORLD, |_, _| Ret::default());
        e.register(MODEL_DATA_00A98C90, |_, _| Ret::default());
        e.register(AV_UPDATE_PROPERTIES, |_, _| Ret::default());
        e.register(FN_00A29680, |_, _| Ret::default());
        let (meshes, model, _) = world(e);
        for word in 0..9 {
            e.mem.set_u32(meshes + 0x68 + 4 * word, 0x100 + word);
        }
        for (i, offset) in [0x8cu32, 0x90, 0x94].iter().enumerate() {
            e.mem.set_u32(meshes + offset, 0x200 + i as u32);
        }
        e.mem.set_u32(meshes + 0x98, c.f32(0).to_bits());
        e.mem.set_u8(model + 0x74, c.word(1).to_le_bytes()[0] & 1);
        vec![meshes, 0x77]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_selective_update_flags() {
    Diff::new(entry!(
        0x00a9_9000,
        particle_meshes::set_selective_update_flags(
            Ptr<particle_meshes::NiParticleMeshes>,
            u32,
            u32,
            Ptr,
        )
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag, Input::Word])
    .setup(|e, c| {
        e.register(GEOMETRY_SET_SELECTIVE, |_, _| Ret::default());
        let (meshes, _, target) = world(e);
        e.mem.set_u32(target + 0x30, 0xff);
        let rigid = e.mem.alloc(4);
        e.mem.set_u32(rigid, 0x0101_0101);
        vec![meshes, c.word(0), c.word(1), rigid]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_update_properties_downward() {
    Diff::new(entry!(
        0x00a9_9040,
        particle_meshes::update_properties_downward(Ptr<particle_meshes::NiParticleMeshes>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Word])
    .setup(|e, c| {
        e.register(GEOMETRY_UPDATE_PROPERTIES_DOWNWARD, |_, _| Ret::default());
        let (meshes, _, _) = world(e);
        e.mem.set_u32(meshes + 0x9c, 0x1234);
        vec![meshes, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_on_visible() {
    Diff::new(entry!(
        0x00a9_9070,
        particle_meshes::on_visible(Ptr<particle_meshes::NiParticleMeshes>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Word])
    .setup(|e, c| {
        let (meshes, _, _) = world(e);
        vec![meshes, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_purge_renderer_data() {
    Diff::new(entry!(
        0x00a9_9090,
        particle_meshes::purge_renderer_data(Ptr<particle_meshes::NiParticleMeshes>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        e.register(GEOMETRY_PURGE, |_, _| Ret::default());
        let (meshes, model, _) = world(e);
        match c.word(0) {
            1 => e.mem.set_u32(model + 0x70, 0),
            2 => e.mem.set_u32(meshes + 0xb8, 0),
            _ => (),
        }
        vec![meshes, 0x22]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_meshes_get_viewer_strings() {
    Diff::new(entry!(
        0x00a9_90c0,
        particle_meshes::get_viewer_strings(Ptr<particle_meshes::NiParticleMeshes>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        e.map(0x011f_5000, 0x2000);
        e.mem.set_u32(MESH_RTTI, 0x0abc_0000);
        e.register(0x00a8_0e70, |_, _| Ret::default());
        e.register(VIEWER_NAME, |_, _| 0x61u32.into_ret());
        e.register(ARRAY_SET_SIZE, |_, _| Ret::default());
        e.register(ARRAY_SET_AT, |_, _| Ret::default());
        let this = e.mem.alloc(0xcc);
        let strings = e.mem.alloc(0x10);
        let (capacity, size) = if c.word(0) == 0 { (3u16, 3u16) } else { (4, 1) };
        e.mem.set_u16(strings + 8, capacity);
        e.mem.set_u16(strings + 0xa, size);
        e.mem.set_u16(strings + 0xe, 2);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
