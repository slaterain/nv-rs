//! The NiMain maths of `gamebryo-039` against the translations: the texture transform's matrix
//! update, constructor, load, save and comparison; the point rotation and transform callbacks
//! with the CPU probe and the installer that chooses them; the callback setters.

use super::*;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::{entry, Engine};
use engine_typed::geometry::nimain_transform;

const TWO_PI_ADDR: u32 = 0x011a_b590;
const ENTRIES_PER_TURN: u32 = 0x0102_8338;
const TABLE_A: u32 = 0x011f_52e0;
const TABLE_B: u32 = 0x011f_4ae0;
const FTOL: u32 = 0x00ec_62c0;
const POINT_LOAD: u32 = 0x00a6_8c80;
const POINT_SAVE: u32 = 0x00a6_8ce0;
const POINT_DIFFERS: u32 = 0x0051_c330;
const READ: u32 = 0x0300_0000;
const WRITE: u32 = 0x0300_0010;
/// The cell the doubles read to vary with the case, and its page.
const CELL: u32 = 0x0400_0000;
const CELL_PAGE: u32 = 0x0400_0000;
/// The stream file's queue of answers and its cursor.
const QUEUE: u32 = 0x0400_1000;
const CURSOR: u32 = 0x0400_1100;

/// The texture transform's constants and tables and the `_ftol2` double answering `index`.
fn transform_globals(e: &mut Engine, index: u32) {
    e.map(0x0102_8000, 0x1000);
    e.map(0x011a_b000, 0x1000);
    e.map(0x011f_4000, 0x2000);
    e.map(CELL_PAGE, 0x1000);
    e.mem.set_u32(TWO_PI_ADDR, 0x40c9_0fdb);
    e.mem.set_u64(ENTRIES_PER_TURN, 512f64.to_bits());
    for i in 0..512u32 {
        e.mem.set_u32(TABLE_A + 4 * i, (i as f32 * 0.5).to_bits());
        e.mem
            .set_u32(TABLE_B + 4 * i, ((i as f32 + 1.0) * 0.25).to_bits());
    }
    e.mem.set_u32(CELL, index);
    e.register(FTOL, |e, _| e.mem.u32(CELL).into_ret());
}

/// A transform block: the fields from `words` (seven), the method, the dirty byte set and the
/// matrix 0xaa.
fn transform(e: &mut Engine, words: &[u32; 7], method: u32) -> u32 {
    let this = e.mem.alloc(0x48);
    e.mem.write(this, &[0xaa; 0x48]);
    for (i, value) in words.iter().enumerate() {
        e.mem.set_u32(this + 4 * i as u32, *value);
    }
    e.mem.set_u32(this + 0x44, method);
    e.mem.set_u8(this + 0x1c, 1);
    this
}

#[test]
fn texture_transform_matrix_update() {
    Diff::new(entry!(0x00a8_8cd0, nimain_transform::matrix_update(Ptr)))
        .family(&geometry::GEOMETRY)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::F32,
            Input::Of(&[0, 0x123, 0x1ff, 0x200, 0x3ff]),
        ])
        .max_cases(200)
        .float_sweep(32)
        .setup(|e, c| {
            transform_globals(e, c.word(2));
            let words = [
                c.f32(1).to_bits(),
                2.0f32.to_bits(),
                c.f32(1).to_bits(),
                1.5f32.to_bits(),
                0.5f32.to_bits(),
                (-1.0f32).to_bits(),
                2.5f32.to_bits(),
            ];
            vec![transform(e, &words, c.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn texture_transform_construct() {
    Diff::new(entry!(
        0x00a8_8eb0,
        nimain_transform::transform_construct(Ptr, Ptr, f32, Ptr, Ptr, u32) -> Ptr
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::F32])
    .max_cases(64)
    .float_sweep(16)
    .setup(|e, c| {
        transform_globals(e, c.word(0) + 0x123);
        let this = e.mem.alloc(0x48);
        e.mem.write(this, &[0xaa; 0x48]);
        let translate = e.mem.alloc(8);
        let scale = e.mem.alloc(8);
        let center = e.mem.alloc(8);
        for (block, seed) in [(translate, 1u32), (scale, 2), (center, 3)] {
            for w in 0..2u32 {
                e.mem
                    .set_u32(block + 4 * w, c.word(0).wrapping_mul(seed) ^ (0x1000 + w));
            }
        }
        vec![
            this,
            translate,
            c.f32(1).to_bits(),
            scale,
            center,
            c.word(0),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn texture_transform_load_and_save() {
    Diff::new(entry!(
        0x00a8_8f00,
        nimain_transform::transform_load(Ptr, Ptr)
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Of(&[0x1111, 0x2222, 0xffff_ffff])])
    .setup(|e, c| {
        e.map(CELL_PAGE, 0x2000);
        e.register(POINT_LOAD, |e, a| {
            let value = e.mem.u32(a[0]).rotate_left(5) ^ a[1];
            e.mem.set_u32(a[0], value);
            Ret::default()
        });
        let stream = e.mem.alloc(0x260);
        let file = e.mem.alloc(0x10);
        e.mem.set_u32(stream + 0x24c, file);
        e.mem.set_u32(file + 4, 100);
        e.mem.set_u32(file + 8, READ);
        for (i, value) in [c.word(0), c.word(0) ^ 0xdead, c.word(0).rotate_left(3)]
            .into_iter()
            .enumerate()
        {
            e.mem.set_u32(QUEUE + 4 * i as u32, value);
        }
        e.mem.set_u32(CURSOR, 0);
        e.register_double(READ, |e, a| {
            let cursor = e.mem.u32(CURSOR);
            let value = e.mem.u32(QUEUE + 4 * cursor);
            e.mem.set_u32(CURSOR, cursor + 1);
            let bytes = value.to_le_bytes();
            e.mem.write(a[1], &bytes[..a[2] as usize]);
            a[2].into_ret()
        });
        let this = e.mem.alloc(0x48);
        e.mem.write(this, &[0xaa; 0x48]);
        vec![this, stream]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a8_8f80,
        nimain_transform::transform_save(Ptr, Ptr)
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        e.register(POINT_SAVE, |_, _| Ret::default());
        let stream = e.mem.alloc(0x260);
        let output = e.mem.alloc(0x10);
        e.mem.set_u32(stream + 0x250, output);
        e.mem.set_u32(output + 0xc, WRITE);
        e.register(WRITE, |_, a| a[2].into_ret());
        let this = e.mem.alloc(0x48);
        for w in 0..0x12u32 {
            e.mem.set_u32(this + 4 * w, c.word(0) ^ w);
        }
        vec![this, stream]
    })
    .run()
    .assert_same();
}

/// The comparison's selectors: 0 all equal, 1 rotate, 2 translate x, 3 translate y, 4 scale,
/// 5 method, 6 center, 7 a point word whose low byte is 0.
#[test]
fn texture_transform_differs() {
    Diff::new(entry!(
        0x00a8_8c60,
        nimain_transform::transform_differs(Ptr, Ptr) -> u32
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, c| {
        e.register_double(POINT_DIFFERS, |e, a| (e.mem.u32(a[0]) & 0x101).into_ret());
        let a = transform(e, &[1, 2, 3, 4, 5, 6, 7], 1);
        let b = transform(e, &[1, 2, 3, 4, 5, 6, 7], 1);
        let selector = c.word(0);
        match selector {
            1 => e.mem.set_u32(b + 8, 9),
            2 => e.mem.set_u32(b, 9),
            3 => e.mem.set_u32(b + 4, 9),
            4 => e.mem.set_u32(a + 0xc, 0x100),
            5 => e.mem.set_u32(b + 0x44, 2),
            6 => e.mem.set_u32(a + 0x14, 1),
            7 => e.mem.set_u32(a + 0xc, 0x100),
            _ => {}
        }
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn callback_setters() {
    Diff::new(entry!(
        0x00a7_4d90,
        nimain_transform::set_first_callback(u32)
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        e.map(0x011a_a000, 0x1000);
        vec![c.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_4d80,
        nimain_transform::set_second_callback(u32)
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        e.map(0x011a_a000, 0x1000);
        vec![c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn cpu_probe_and_installer() {
    Diff::new(entry!(0x00a7_4a10, nimain_transform::probe_processor()))
        .family(&geometry::GEOMETRY)
        .inputs(&[])
        .setup(|e, _| {
            e.map(0x011f_4000, 0x1000);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00a7_4da0,
        nimain_transform::install_transform_callbacks()
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 6, 7])])
    .setup(|e, c| {
        e.map(0x011f_4000, 0x1000);
        e.map(0x011a_a000, 0x1000);
        e.mem.set_u8(0x011f_4a54, c.word(0) as u8);
        e.mem.set_u32(0x011f_4a50, c.word(1));
        vec![]
    })
    .run()
    .assert_same();
}

/// A block of `words` words from the case's pattern with [`FLOATS`] mixed in.
fn float_block(e: &mut Engine, words: u32, seed: u32) -> u32 {
    let block = e.mem.alloc(4 * words);
    for w in 0..words {
        let value = seed.wrapping_mul(w + 1) ^ FLOATS[(w as usize) % FLOATS.len()].to_bits();
        e.mem.set_u32(block + 4 * w, value);
    }
    block
}

#[test]
fn point_rotations() {
    Diff::new(entry!(
        0x00a7_4cb0,
        nimain_transform::rotate_points(u16, Ptr, Ptr, Ptr)
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Of(&[0, 1, 2, 0x1_0001]), Input::Word, Input::Flag])
    .setup(|e, c| {
        let source = float_block(e, 16, c.word(1));
        let destination = if c.word(2) != 0 {
            source
        } else {
            float_block(e, 16, 0xaaaa)
        };
        let matrix = float_block(e, 9, c.word(1).rotate_left(7));
        vec![c.word(0), source, destination, matrix]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_4880,
        nimain_transform::rotate_points_interleaved(u16, Ptr, Ptr, Ptr)
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Of(&[0, 1, 2, 0x1_0001]), Input::Word, Input::Flag])
    .setup(|e, c| {
        let source = float_block(e, 16, c.word(1));
        let destination = if c.word(2) != 0 {
            source
        } else {
            float_block(e, 16, 0xaaaa)
        };
        let matrix = float_block(e, 9, c.word(1).rotate_left(7));
        vec![c.word(0), source, destination, matrix]
    })
    .run()
    .assert_same();
}

#[test]
fn point_transforms() {
    Diff::new(entry!(
        0x00a7_4bc0,
        nimain_transform::transform_points(u16, Ptr, Ptr, Ptr)
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Of(&[0, 1, 2, 0x1_0001]), Input::Word, Input::Flag])
    .setup(|e, c| {
        let source = float_block(e, 16, c.word(1));
        let destination = if c.word(2) != 0 {
            source
        } else {
            float_block(e, 16, 0xaaaa)
        };
        let transform = float_block(e, 0xd, c.word(1).rotate_left(7));
        vec![c.word(0), source, destination, transform]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a7_4900,
        nimain_transform::transform_points_scaled(u16, Ptr, Ptr, Ptr)
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Of(&[0, 1, 2, 0x1_0001]), Input::Word, Input::Flag])
    .setup(|e, c| {
        let source = float_block(e, 16, c.word(1));
        let destination = if c.word(2) != 0 {
            source
        } else {
            float_block(e, 16, 0xaaaa)
        };
        let transform = float_block(e, 0xd, c.word(1).rotate_left(7));
        vec![c.word(0), source, destination, transform]
    })
    .run()
    .assert_same();
}
