//! `NiMemStream` (`engine_typed::crt::ni_mem_stream`) against its translation.
//!
//! The stream is a `0x6b`-filled object in a mapped area, its buffer, the source and the
//! destination beside it, each filled with distinct bytes. What stands in, each logging its words:
//! the base class's constructor and destructor, the heap's allocate (it answers a block that moves
//! with the seed) and free, and the memory manager's deallocate. `memcpy` and
//! the component byte swap (over 2- and 4-byte components) run as the family's.

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::crt::ni_mem_stream::{self, NiMemStream};
use engine_typed::crt::CRT;

const AREA: u32 = 0x0510_0000;
const STREAM: u32 = AREA;
const BUFFER: u32 = AREA + 0x100;
const SOURCE: u32 = AREA + 0x200;
const DESTINATION: u32 = AREA + 0x300;
const GROWN: u32 = AREA + 0x400;
/// The allocate stand-in's next block, past [`GROWN`]; it starts where the seed says.
const LOG: u32 = AREA + 0x800;
/// The component sizes the swapping read and write hand on: 2 and 4 bytes.
const SIZES: u32 = AREA + 0x7a0;
const SEED: u32 = AREA + 0x7f0;

const BASE_CONSTRUCTOR: u32 = 0x00aa_1d10;
const BASE_DESTRUCTOR: u32 = 0x00aa_1d30;
const ALLOCATE: u32 = 0x00aa_1070;
const FREE: u32 = 0x00aa_10f0;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

/// The stream's fields.
const POS: u32 = 0x14;
const END: u32 = 0x18;
const ALLOC: u32 = 0x1c;
const USER_MEMORY: u32 = 0x20;
const FREEZE: u32 = 0x21;

fn log(e: &mut Engine, words: &[u32]) {
    let n = e.mem.u32(LOG);
    for (i, w) in words.iter().enumerate() {
        e.mem.set_u32(LOG + 4 + 4 * (n + i as u32), *w);
    }
    e.mem.set_u32(LOG, n + words.len() as u32);
}

/// The area, the stream filled with `0x6b`, the buffers with distinct bytes, and the stand-ins.
fn world(e: &mut Engine, seed: u32) {
    e.map(AREA, 0x1000);
    for i in 0..0x24 {
        e.mem.set_u8(STREAM + i, 0x6b);
    }
    for i in 0..0x100 {
        e.mem.set_u8(GROWN + 0x100 + i, 0x6d);
        e.mem.set_u8(BUFFER + i, i as u8 ^ 0x5a);
        e.mem.set_u8(SOURCE + i, i as u8 ^ 0xa5);
        e.mem.set_u8(DESTINATION + i, 0x6b);
        e.mem.set_u8(GROWN + i, 0x6c);
    }
    e.mem.set_u32(STREAM + 0x10, BUFFER);
    e.mem.set_u32(SIZES, 2);
    e.mem.set_u32(SIZES + 4, 4);
    e.mem.set_u32(SEED, 0x10 * seed);
    for (at, tag) in [
        (BASE_CONSTRUCTOR, 1u32),
        (BASE_DESTRUCTOR, 2),
        (FREE, 3),
        (MEMORY_DEALLOCATE, 5),
    ] {
        e.register_double(at, move |e, a| {
            log(e, &[tag]);
            log(e, a);
            Ret::default()
        });
    }
    e.register(ALLOCATE, |e, a| {
        log(e, &[6]);
        log(e, a);
        let block = e.mem.u32(SEED);
        e.mem.set_u32(SEED, block + 0x40);
        (GROWN + block).into_ret()
    });
}

/// The stream's position, end, allocation and flags from the case's first five words.
fn stream(e: &mut Engine, case: &Case) {
    world(e, case.word(0) & 3);
    e.mem.set_u32(STREAM + POS, case.word(0));
    e.mem.set_u32(STREAM + END, case.word(1));
    e.mem.set_u32(STREAM + ALLOC, case.word(2));
    e.mem.set_u8(STREAM + USER_MEMORY, case.word(3) as u8);
    e.mem.set_u8(STREAM + FREEZE, case.word(4) as u8);
}

#[test]
fn construct() {
    Diff::new(entry!(
        0x00aa_2fb0,
        ni_mem_stream::construct(Ptr<NiMemStream>, u32, u32) -> Ptr<NiMemStream>
    ))
    .family(&CRT)
    .inputs(&[Input::Of(&[0x1234, 0x0bad_0000]), Input::Of(&[0, 0x40])])
    .setup(|e, case| {
        world(e, 0);
        vec![STREAM, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

/// User memory, freeze and the deleting flags (bit 0 and the bit above it).
#[test]
fn destructors() {
    let inputs = [Input::Flag, Input::Flag, Input::Of(&[0, 1, 2, 3])];
    let setup = |e: &mut Engine, case: &Case| {
        world(e, 0);
        e.mem.set_u8(STREAM + USER_MEMORY, case.word(0) as u8);
        e.mem.set_u8(STREAM + FREEZE, case.word(1) as u8);
        vec![STREAM, case.word(2)]
    };
    Diff::new(entry!(
        0x00aa_2d90,
        ni_mem_stream::scalar_deleting_destructor(Ptr<NiMemStream>, u8) -> Ptr<NiMemStream>
    ))
    .family(&CRT)
    .inputs(&inputs)
    .setup(setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00aa_2d30,
        ni_mem_stream::destructor(Ptr<NiMemStream>)
    ))
    .family(&CRT)
    .inputs(&inputs)
    .setup(setup)
    .run()
    .assert_same();
}

#[test]
fn take_buffer() {
    Diff::new(entry!(
        0x00aa_2d60,
        ni_mem_stream::take_buffer(Ptr<NiMemStream>) -> u32
    ))
    .family(&CRT)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e, 0);
        e.mem.set_u8(STREAM + FREEZE, case.word(0) as u8);
        vec![STREAM]
    })
    .run()
    .assert_same();
}

/// Positions and offsets on both sides of 0 and of the allocation, and a sum that turns negative.
#[test]
fn seek() {
    Diff::new(entry!(
        0x00aa_2d70,
        ni_mem_stream::seek(Ptr<NiMemStream>, i32)
    ))
    .family(&CRT)
    .inputs(&[
        Input::Of(&[5, 0x7fff_fff0]),
        Input::Of(&[6, 0x10, 0xffff_ffff]),
        Input::Of(&[0, 1, 0xffff_fffb, 0xffff_fffa, 0x10]),
    ])
    .setup(|e, case| {
        world(e, 0);
        e.mem.set_u32(STREAM + POS, case.word(0));
        e.mem.set_u32(STREAM + ALLOC, case.word(1));
        vec![STREAM, case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn set_endian_swap() {
    Diff::new(entry!(
        0x00aa_2f80,
        ni_mem_stream::set_endian_swap(Ptr<NiMemStream>, bool)
    ))
    .family(&CRT)
    .inputs(&[Input::Of(&[0, 1, 0x100])])
    .setup(|e, case| {
        world(e, 0);
        vec![STREAM, case.word(0)]
    })
    .run()
    .assert_same();
}

/// Room left exactly, one more (twice the allocation), the allocation plus the room (still twice)
/// and one more (the position plus the count); a full stream; user memory.
#[test]
fn write_body() {
    Diff::new(entry!(
        0x00aa_2dd0,
        ni_mem_stream::write_body(Ptr<NiMemStream>, u32, u32) -> u32
    ))
    .family(&CRT)
    .inputs(&[
        Input::Of(&[2, 8]),
        Input::Of(&[3, 9]),
        Input::Of(&[8]),
        Input::Flag,
        Input::Of(&[0]),
        Input::Of(&[0, 6, 7, 8, 9, 14, 15]),
    ])
    .setup(|e, case| {
        stream(e, case);
        vec![STREAM, SOURCE + 0x11, case.word(5)]
    })
    .run()
    .assert_same();
}

/// A count below, at and above what is left, and 0.
fn read_inputs() -> [Input; 4] {
    [
        Input::Of(&[2, 7]),
        Input::Of(&[9, 0x0c]),
        Input::Of(&[0, 3, 5, 7, 0x20]),
        Input::Of(&[1, 2]),
    ]
}

fn read_setup(e: &mut Engine, case: &Case) -> Vec<u32> {
    world(e, case.word(0) & 3);
    e.mem.set_u32(STREAM + POS, case.word(0));
    e.mem.set_u32(STREAM + END, case.word(1));
    e.mem.set_u32(STREAM + ALLOC, 0x40);
    e.mem.set_u8(STREAM + USER_MEMORY, 0);
    vec![STREAM, DESTINATION + 3, case.word(2), SIZES, case.word(3)]
}

#[test]
fn reads() {
    Diff::new(entry!(
        0x00aa_2e60,
        ni_mem_stream::read(Ptr<NiMemStream>, u32, u32, u32, u32) -> u32
    ))
    .family(&CRT)
    .inputs(&read_inputs())
    .setup(read_setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00aa_2ec0,
        ni_mem_stream::swap_read(Ptr<NiMemStream>, u32, u32, u32, u32) -> u32
    ))
    .family(&CRT)
    .inputs(&read_inputs())
    .setup(read_setup)
    .run()
    .assert_same();
}

/// The swapped copy's write grows the stream or not; user memory writes nothing; 0 bytes.
#[test]
fn swap_write() {
    Diff::new(entry!(
        0x00aa_2f20,
        ni_mem_stream::swap_write(Ptr<NiMemStream>, u32, u32, u32, u32) -> u32
    ))
    .family(&CRT)
    .inputs(&[
        Input::Of(&[2, 3]),
        Input::Of(&[3]),
        Input::Of(&[8]),
        Input::Flag,
        Input::Of(&[0]),
        Input::Of(&[0, 4, 6, 7]),
    ])
    .setup(|e, case| {
        stream(e, case);
        vec![STREAM, SOURCE + 5, case.word(5), SIZES, 2]
    })
    .run()
    .assert_same();
}
