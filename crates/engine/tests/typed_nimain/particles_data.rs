//! `NiParticlesData`'s natives against their translations: creation, RTTI, deleting destructor,
//! equality, binary load and save, viewer strings.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{particles_data, NIMAIN};

const RTTI: u32 = 0x011f_5ef0;
const ALLOCATE: u32 = 0x00aa_13e0;
const GEOMETRY_DATA_CONSTRUCTOR: u32 = 0x00a6_7c00;
const SET_CONSISTENCY: u32 = 0x00a6_7050;
const GEOMETRY_DATA_IS_EQUAL: u32 = 0x00a6_7840;
const GEOMETRY_DATA_SAVE: u32 = 0x00a6_8520;
const GEOMETRY_DATA_VIEWER: u32 = 0x00a6_88b0;
const COLOR_A_SAVE: u32 = 0x00a6_98a0;
const COLOR_A_LOAD: u32 = 0x00a6_9800;
const COLOR_LOAD: u32 = 0x00a5_9be0;
const DESTRUCTOR_BODY: u32 = 0x00a9_6800;
const SIZED_DELETE: u32 = 0x00aa_1460;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const NI_ALLOC: u32 = 0x00aa_1070;
const GEOMETRY_DATA_LOAD: u32 = 0x00a6_7ea0;
const READ_FLOATS: u32 = 0x00a4_1770;
const MEMSET: u32 = 0x00ec_61c0;
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const GET_VIEWER_STRING_POINTER: u32 = 0x00a7_d5a0;
const GET_VIEWER_STRING_USHORT: u32 = 0x00a7_d490;
const GET_VIEWER_STRING_UCHAR: u32 = 0x00a7_d410;
const ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const GET_RTTI_TARGET: u32 = 0x0330_0300;

/// Writes a float array of `values` at `field` of `object`.
fn array(e: &mut Engine, object: u32, field: u32, values: &[u32]) {
    let block = e.mem.alloc(4 * values.len() as u32 + 4);
    for (i, value) in values.iter().enumerate() {
        e.mem.set_u32(block + 4 * i as u32, *value);
    }
    e.mem.set_u32(object + field, block);
}

fn creating(e: &mut Engine, success: bool) {
    if success {
        e.register(ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
    } else {
        e.register(ALLOCATE, |_, _| 0u32.into_ret());
    }
    e.register(GEOMETRY_DATA_CONSTRUCTOR, |_, _| Ret::default());
    e.register(SET_CONSISTENCY, |_, _| Ret::default());
}

#[test]
fn particles_data_create() {
    Diff::new(entry!(
        0x00a9_6600,
        particles_data::create() -> Ptr<particles_data::NiParticlesData>
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        creating(e, c.word(0) == 1);
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn particles_data_create_rotating() {
    Diff::new(entry!(
        0x00a9_6660,
        particles_data::create_rotating() -> Ptr<particles_data::NiParticlesData>
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .expect_stops(|c| c.word(0) == 0)
    .setup(|e, c| {
        creating(e, c.word(0) == 1);
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn particles_data_get_rtti() {
    Diff::new(entry!(0x00a9_67d0, particles_data::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();
}

#[test]
fn particles_data_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00a9_6a10,
        particles_data::scalar_deleting_destructor(
            Ptr<particles_data::NiParticlesData>,
            u32,
        ) -> Ptr<particles_data::NiParticlesData>
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        e.register(DESTRUCTOR_BODY, |_, _| Ret::default());
        e.register(SIZED_DELETE, |_, _| Ret::default());
        let this = e.mem.alloc(0x70);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn particles_data_is_equal() {
    Diff::new(entry!(
        0x00a9_6a30,
        particles_data::is_equal(
            Ptr<particles_data::NiParticlesData>,
            Ptr<particles_data::NiParticlesData>,
        ) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::F32,
        Input::F32,
    ])
    .setup(|e, c| {
        let base = c.word(0);
        e.register_double(GEOMETRY_DATA_IS_EQUAL, move |_, _| base.into_ret());
        let build = |e: &mut Engine, which: u32| {
            let object = e.mem.alloc(0x70);
            e.mem.set_u16(object + 0x08, 2);
            e.mem.set_u16(object + 0x50, 2);
            match which {
                0 => {
                    array(e, object, 0x4c, &[0x3f80_0000, 0x4000_0000]);
                    array(e, object, 0x54, &[0x3f80_0000, 0x4000_0000]);
                    array(e, object, 0x58, &[1, 2, 3, 4, 5, 6, 7, 8]);
                }
                1 => {
                    // Radii differing in the second particle.
                    array(e, object, 0x4c, &[0x3f80_0000, 0x4000_0001]);
                }
                2 => {
                    // A NaN radius.
                    array(e, object, 0x4c, &[0x3f80_0000, 0x7fc0_0001]);
                }
                _ => {
                    array(e, object, 0x4c, &[c.f32(2).to_bits(), c.f32(3).to_bits()]);
                    array(e, object, 0x54, &[c.f32(2).to_bits(), c.f32(3).to_bits()]);
                    array(e, object, 0x58, &[1, 2, 3, 4, 5, 6, 7, 8]);
                    array(e, object, 0x5c, &[1, 2]);
                    array(e, object, 0x60, &[1, 2, 3, 4, 5, 6]);
                    let indices = e.mem.alloc(4);
                    e.mem.set_u8(indices, 1);
                    e.mem.set_u8(indices + 1, 2);
                    e.mem.set_u32(object + 0x64, indices);
                    array(e, object, 0x68, &[1, 2, 3, 4]);
                    e.mem.set_u8(object + 0x6c, 1);
                }
            }
            object
        };
        let mine = build(e, c.word(1));
        let theirs = build(e, 0);
        vec![mine, theirs]
    })
    .run()
    .assert_same();
}

/// The stream world of the load and save Diffs.
fn stream_world(e: &mut Engine) -> u32 {
    let stream = e.mem.alloc(0x260);
    let input = e.mem.alloc(0x10);
    let output = e.mem.alloc(0x10);
    e.mem.set_u32(stream + 0x24c, input);
    e.mem.set_u32(stream + 0x250, output);
    e.mem.set_u32(input + 8, 0x00ff_2800);
    e.mem.set_u32(output + 0xc, 0x00ff_2900);
    e.register(0x00ff_2800, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[1] + i, (i + 0x11) as u8);
        }
        a[2].into_ret()
    });
    e.register(0x00ff_2900, |_, a| a[2].into_ret());
    stream
}

#[test]
fn particles_data_save_binary() {
    Diff::new(entry!(
        0x00a9_7290,
        particles_data::save_binary(Ptr<particles_data::NiParticlesData>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        e.register(GEOMETRY_DATA_SAVE, |_, _| Ret::default());
        e.register(COLOR_A_SAVE, |_, _| Ret::default());
        let stream = stream_world(e);
        let this = e.mem.alloc(0x70);
        for field in [0x4cu32, 0x54, 0x58, 0x5c, 0x60, 0x64] {
            if c.word(0) == 1 {
                let block = e.mem.alloc(0x10);
                e.mem.set_u32(this + field, block);
            }
        }
        if c.word(1) == 1 {
            let offsets = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x68, offsets);
            e.mem.set_u8(this + 0x6c, 2);
        }
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn particles_data_load_binary() {
    Diff::new(entry!(
        0x00a9_6cf0,
        particles_data::load_binary(Ptr<particles_data::NiParticlesData>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[
        Input::Of(&[
            0x0401_0006,
            0x0401_0007,
            0x0500_0008,
            0x0a03_0005,
            0x0a00_0101,
        ]),
        Input::Of(&[0x12, 0x13, 0x11]),
        Input::Flag,
    ])
    .allow_nan_payloads()
    .setup(|e, c| {
        e.register(GEOMETRY_DATA_LOAD, |_, _| Ret::default());
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
        e.register(READ_FLOATS, |e, a| {
            for i in 0..a[2] {
                e.mem.set_u32(a[1] + 4 * i, 0x3f80_0000);
            }
            Ret::default()
        });
        e.register(COLOR_A_LOAD, |_, _| Ret::default());
        e.register(COLOR_LOAD, |_, _| Ret::default());
        e.register(MEMSET, |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[0] + i, 0);
            }
            Ret::default()
        });
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        let stream = stream_world(e);
        e.mem.set_u32(stream + 0xd8, c.word(0));
        e.mem.set_u32(stream + 4, c.word(1));
        let this = e.mem.alloc(0x70);
        e.mem.set_u16(this + 0x08, 3);
        e.mem.set_u8(this + 0x40, c.word(2).to_le_bytes()[0] & 1);
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(this, vtable);
        e.mem.set_u32(vtable + 8, GET_RTTI_TARGET);
        e.register(GET_RTTI_TARGET, |_, _| 0x011f_5f0cu32.into_ret());
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn particles_data_get_viewer_strings() {
    Diff::new(entry!(
        0x00a9_7420,
        particles_data::get_viewer_strings(Ptr<particles_data::NiParticlesData>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        e.map(0x011f_5000, 0x1000);
        e.mem.set_u32(RTTI, 0x0109_d000);
        e.register(GEOMETRY_DATA_VIEWER, |_, _| Ret::default());
        e.register(GET_VIEWER_STRING, |_, _| 0x5000u32.into_ret());
        for helper in [
            GET_VIEWER_STRING_POINTER,
            GET_VIEWER_STRING_USHORT,
            GET_VIEWER_STRING_UCHAR,
        ] {
            e.register(helper, |_, a| (a[1] ^ 0x5000).into_ret());
        }
        e.register(ARRAY_SET_SIZE, |_, _| Ret::default());
        e.register(ARRAY_SET_AT, |_, _| Ret::default());
        let this = e.mem.alloc(0x70);
        e.mem.set_u16(this + 0x08, 2);
        let strings = e.mem.alloc(0x10);
        let (capacity, size) = match c.word(0) {
            0 => (16u16, 0u16),
            1 => (16, 16),
            _ => (0, 0),
        };
        e.mem.set_u16(strings + 8, capacity);
        e.mem.set_u16(strings + 0xa, size);
        e.mem.set_u16(strings + 0xe, 4);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
