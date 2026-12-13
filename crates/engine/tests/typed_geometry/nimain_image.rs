//! The NiMain image readers of `gamebryo-039` against their translations: the TGA and BMP
//! reader constructors and deleting destructors, the row unpackers, the extension tests, the
//! stream read, the run-length row reader, the colour map, the two header reads and the two
//! file reads.
//!
//! The world: a binary stream object whose read function copies from a byte block and whose
//! virtual seek and skip move its position; reader objects in guest memory with their fields
//! set per case; the imports and allocators doubled.

use super::*;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::{entry, Engine};
use engine_typed::geometry::nimain_image as image;

const READ: u32 = 0x0300_0000;
const SEEK: u32 = 0x0300_0010;
const SKIP: u32 = 0x0300_0014;
const STREAM_VTABLE: u32 = 0x0300_1000;
const HEADER_READ: u32 = 0x0300_2000;
/// The cell the doubles read to vary with the case.
const CELL: u32 = 0x0400_0000;

const INITIALIZE_CRITICAL_SECTION: u32 = 0x00fd_f054;
const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const PIXEL_FORMAT_CONSTRUCT: u32 = 0x00a7_cca0;
const PIXEL_FORMAT_EQUALS: u32 = 0x00a7_6540;
const PIXEL_FORMAT_SOURCE: u32 = 0x011a_a2e8;
const PIXEL_FORMAT_011AA210: u32 = 0x011a_a210;
const PALETTE_CONSTRUCT: u32 = 0x00a8_b110;
const PIXEL_DATA_SET_PALETTE: u32 = 0x00a7_6a60;
const PIXEL_DATA_CONSTRUCT: u32 = 0x00a7_c190;
const NI_NEW: u32 = 0x00aa_13e0;
const ALLOCATE_BYTES: u32 = 0x00aa_1070;
const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
const NI_FREE: u32 = 0x00aa_10f0;
const MEMCPY: u32 = 0x00ec_44d0;
const NI_STRICMP: u32 = 0x00aa_1360;
const SEEK_ORIGIN: u32 = 0x010a_2484;
const EXTENSION_TARGA: u32 = 0x0109_f49c;

/// A binary stream over `bytes`: the position at +4, the read function at +8 (copies from the
/// data at +0xc and answers the size), its vtable's `+0x10` seeks to the word given and
/// `+0x14` skips the count given.
fn stream(e: &mut Engine, bytes: &[u8]) -> u32 {
    let data = e.mem.alloc(bytes.len().max(1) as u32);
    e.mem.write(data, bytes);
    let stream = e.mem.alloc(0x10);
    e.mem.set_u32(stream, STREAM_VTABLE);
    e.mem.set_u32(stream + 8, READ);
    e.mem.set_u32(stream + 0xc, data);
    e.put_vtable(STREAM_VTABLE, &[0, 0, 0, 0, SEEK, SKIP]);
    e.register(READ, |e, a| {
        let at = e.mem.u32(a[0] + 0xc) + e.mem.u32(a[0] + 4);
        let bytes = e.mem.bytes(at, a[2]);
        e.mem.write(a[1], &bytes);
        a[2].into_ret()
    });
    e.register(SEEK, |e, a| {
        e.mem.set_u32(a[0] + 4, a[1]);
        Ret::default()
    });
    e.register(SKIP, |e, a| {
        let position = e.mem.u32(a[0] + 4) + a[1];
        e.mem.set_u32(a[0] + 4, position);
        Ret::default()
    });
    stream
}

/// The static pixel formats, the imports and allocators doubled.
fn globals(e: &mut Engine) {
    e.map(0x011a_a000, 0x1000);
    e.map(CELL & !0xfff, 0x1000);
    e.map(SEEK_ORIGIN, 4);
    e.mem.set_u32(SEEK_ORIGIN, 1);
    for preset in [
        PIXEL_FORMAT_011AA210,
        PIXEL_FORMAT_SOURCE,
        0x011a_a180,
        0x011a_a1c8,
        0x011a_a258,
        0x011a_a2a0,
    ] {
        for word in 0..0x11u32 {
            e.mem
                .set_u32(preset + 4 * word, preset.rotate_left(5) ^ word);
        }
    }
    for f in [
        INITIALIZE_CRITICAL_SECTION,
        DELETE_CRITICAL_SECTION,
        ENTER_CRITICAL_SECTION,
        LEAVE_CRITICAL_SECTION,
        PIXEL_FORMAT_CONSTRUCT,
    ] {
        e.register(f, |_, _| Ret::default());
    }
    e.register(ALLOCATE_BYTES, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register(NI_FREE, |_, _| Ret::default());
    e.register(MEMCPY, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        a[0].into_ret()
    });
    e.call_log = Some(vec![]);
}

fn filled(e: &mut Engine, size: u32) -> u32 {
    let block = e.mem.alloc(size);
    for at in (0..size).step_by(4) {
        e.mem.set_u32(block + at, 0xffff_ffff);
    }
    block
}

#[test]
fn reader_constructors() {
    Diff::new(entry!(
        0x00a8_d750,
        image::tga_reader_construct(Ptr) -> Ptr
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        globals(e);
        vec![filled(e, 0x180)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a8_e410,
        image::bmp_reader_construct(Ptr) -> Ptr
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        globals(e);
        vec![filled(e, 0x180)]
    })
    .run()
    .assert_same();
}

#[test]
fn reader_destructors() {
    Diff::new(entry!(
        0x00a8_e480,
        image::image_reader_destruct(Ptr, u32) -> Ptr
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        globals(e);
        e.register(DEALLOCATE, |_, _| Ret::default());
        e.register(DELETE_CRITICAL_SECTION, |_, _| Ret::default());
        let this = e.mem.alloc(0x180);
        e.mem.set_u32(this, 0x1111);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a8_d850,
        image::tga_reader_destruct(Ptr, u32) -> Ptr
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        globals(e);
        e.register(DEALLOCATE, |_, _| Ret::default());
        e.register(DELETE_CRITICAL_SECTION, |_, _| Ret::default());
        let this = e.mem.alloc(0x180);
        e.mem.set_u32(this, 0x1111);
        e.mem.set_u32(this + 0x164, 0x700);
        e.mem.set_u32(this + 0x16c, 0x800);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

fn unpacker_world(e: &mut Engine, c: &Case) -> Vec<u32> {
    let this = e.mem.alloc(0x180);
    e.mem.set_u16(this + 0x10e, c.word(0) as u16);
    e.mem.set_u16(this + 0x104, (c.word(1) & 0xff) as u16);
    let palette = e.mem.alloc(0x40_400);
    for i in 0..0x40u32 {
        e.mem.set_u8(palette + i, (c.word(1).wrapping_add(i)) as u8);
    }
    e.mem.set_u32(this + 0x16c, palette);
    let source = e.mem.alloc(0x40);
    for w in 0..0x10u32 {
        e.mem.set_u32(source + 4 * w, c.word(1).rotate_left(w) ^ w);
    }
    let destination = e.mem.alloc(0x80);
    e.mem.write(destination, &[0xa5; 0x80]);
    vec![this, source, destination]
}

#[test]
fn row_unpackers() {
    Diff::new(entry!(
        0x00a8_d460,
        image::unpack_4bit_mapped(Ptr, Ptr, Ptr)
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 5]), Input::Word])
    .setup(unpacker_world)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a8_d4a0,
        image::unpack_8bit_mapped(Ptr, Ptr, Ptr)
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 5]), Input::Word])
    .setup(unpacker_world)
    .run()
    .assert_same();
    Diff::new(entry!(0x00a8_d4e0, image::unpack_8bit_grey(Ptr, Ptr, Ptr)))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 5]), Input::Word])
        .setup(unpacker_world)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a8_d520, image::unpack_16bit_true(Ptr, Ptr, Ptr)))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 5]), Input::Word])
        .setup(unpacker_world)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00a8_d590,
        image::unpack_16bit_mapped(Ptr, Ptr, Ptr)
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 5]), Input::Word])
    .setup(unpacker_world)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a8_d600,
        image::unpack_16bit_mapped_32(Ptr, Ptr, Ptr)
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 5]), Input::Word])
    .setup(unpacker_world)
    .run()
    .assert_same();
    Diff::new(entry!(0x00a8_d670, image::unpack_24bit_true(Ptr, Ptr, Ptr)))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 5]), Input::Word])
        .setup(unpacker_world)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a8_d6c0, image::unpack_32bit_true(Ptr, Ptr, Ptr)))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 5]), Input::Word])
        .setup(unpacker_world)
        .run()
        .assert_same();
}

#[test]
fn extension_tests() {
    Diff::new(entry!(0x00a8_d710, image::tga_extension(Ptr, Ptr) -> u32))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            globals(e);
            e.mem.set_u32(CELL, c.word(0));
            e.register_double(NI_STRICMP, |e, a| {
                let answer = match e.mem.u32(CELL) {
                    0 => 0u32,
                    1 => 0x1234_5601,
                    _ => {
                        if a[1] == EXTENSION_TARGA {
                            0
                        } else {
                            0x1234_5601
                        }
                    }
                };
                answer.into_ret()
            });
            vec![0x55, 0x66]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a8_e3f0, image::bmp_extension(Ptr, Ptr) -> u32))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            globals(e);
            e.mem.set_u32(CELL, c.word(0));
            e.register_double(NI_STRICMP, |e, _| e.mem.u32(CELL).into_ret());
            vec![0x55, 0x66]
        })
        .run()
        .assert_same();
}

#[test]
fn plain_stream_read() {
    Diff::new(entry!(0x00a8_d8b0, image::stream_read_plain(Ptr, Ptr, u32)))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Of(&[0, 1, 4, 7])])
        .setup(|e, c| {
            globals(e);
            let stream = stream(e, &[1, 2, 3, 4, 5, 6, 7, 8]);
            e.mem.set_u32(stream + 4, 2);
            let buffer = e.mem.alloc(8);
            e.mem.write(buffer, &[0xaa; 8]);
            vec![stream, buffer, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn run_length_rows() {
    Diff::new(entry!(
        0x00a8_d8e0,
        image::run_length_row(Ptr, Ptr, Ptr, u32)
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[
        Input::Of(&[3, 1, 0]),
        Input::Of(&[1, 2]),
        Input::Of(&[0x83, 0x01, 0x80]),
        Input::Word,
    ])
    .setup(|e, c| {
        globals(e);
        let this = e.mem.alloc(0x180);
        e.mem.set_u16(this + 0x10e, c.word(0) as u16);
        e.mem.set_u8(this + 0x114, c.word(1) as u8);
        e.mem.set_u32(this + 0x174, c.word(3) & 3);
        e.mem.set_u8(this + 0x178, (c.word(3) >> 2) as u8 & 1);
        let header = c.word(2);
        let bytes = vec![
            header as u8,
            9,
            8,
            7,
            6,
            5,
            4,
            3,
            2,
            1,
            0xaa,
            0xbb,
            0xcc,
            0xdd,
            0xee,
            0xff,
        ];
        let stream = stream(e, &bytes);
        let row = e.mem.alloc(0x20);
        e.mem.write(row, &[0xa5; 0x20]);
        vec![this, stream, row, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn colour_map_reads_and_unpacks() {
    Diff::new(entry!(0x00a8_da50, image::colour_map(Ptr, Ptr)))
        .family(&geometry::GEOMETRY)
        .inputs(&[
            Input::Of(&[0, 1, 2, 0xf, 0x10, 0x18, 0x20, 9]),
            Input::Of(&[0, 2, 3]),
            Input::Word,
        ])
        .setup(|e, c| {
            globals(e);
            e.register(ALLOCATE, |e, a| e.mem.alloc(a[1].max(4)).into_ret());
            e.register(DEALLOCATE, |_, _| Ret::default());
            let this = e.mem.alloc(0x180);
            e.mem.set_u16(this + 0x106, c.word(1) as u16);
            e.mem.set_u8(this + 0x108, c.word(0) as u8);
            if c.word(2) & 1 != 0 {
                e.mem.set_u32(this + 0x168, 1);
                e.mem.set_u32(this + 0x160, 1);
            }
            let bytes: Vec<u8> = (0..64u32).map(|i| (c.word(2) ^ i) as u8).collect();
            let stream = stream(e, &bytes);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

/// An 18-byte TGA header: ID length, map type, image type, map length, entry bits, width,
/// height, depth and descriptor.
fn tga_header(fields: (u8, u8, u8, u16, u8, u16, u16, u8, u8)) -> Vec<u8> {
    let (id_length, map_type, image_type, map_length, entry_bits, width, height, depth, descriptor) =
        fields;
    let mut bytes = vec![id_length, map_type, image_type, 0, 0];
    bytes.extend(map_length.to_le_bytes());
    bytes.push(entry_bits);
    bytes.extend([0, 0, 0, 0]);
    bytes.extend(width.to_le_bytes());
    bytes.extend(height.to_le_bytes());
    bytes.push(depth);
    bytes.push(descriptor);
    bytes
}

#[test]
fn tga_header_reads_every_field() {
    Diff::new(entry!(
        0x00a8_dce0,
        image::tga_read_header(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[
        Input::Of(&[1, 2, 3, 9, 10, 11, 5]),
        Input::Of(&[0, 0x10, 0x100]),
        Input::Of(&[0, 8, 0x18, 0x20]),
        Input::Of(&[0, 4, 8, 16, 24, 32]),
        Input::Of(&[0, 0x20]),
        Input::Of(&[0, 3]),
    ])
    .max_cases(5000)
    .setup(|e, c| {
        globals(e);
        let this = e.mem.alloc(0x180);
        let header = tga_header((
            c.word(5) as u8,
            u8::from(c.word(1) != 0),
            c.word(0) as u8,
            c.word(1) as u16,
            c.word(2) as u8,
            5,
            6,
            c.word(3) as u8,
            c.word(4) as u8,
        ));
        let stream = stream(e, &header);
        let outs = e.mem.alloc(0x60);
        e.mem.write(outs, &[0xa5; 0x60]);
        vec![
            this,
            stream,
            outs,
            outs + 4,
            outs + 8,
            outs + 0x4c,
            outs + 0x50,
        ]
    })
    .run()
    .assert_same();
}

/// A pixel data with one level of `width` by `height` pixels of `stride` bytes.
fn pixel_data(e: &mut Engine, width: u32, height: u32, stride: u32) -> u32 {
    let data = e.mem.alloc(0x74);
    let widths = e.mem.alloc(4);
    let heights = e.mem.alloc(4);
    let offsets = e.mem.alloc(4);
    e.mem.set_u32(widths, width);
    e.mem.set_u32(heights, height);
    let pixels = e.mem.alloc((width * height * stride).max(1) + 8);
    e.mem.set_u32(data + 0x50, pixels);
    e.mem.set_u32(data + 0x54, widths);
    e.mem.set_u32(data + 0x58, heights);
    e.mem.set_u32(data + 0x5c, offsets);
    e.mem.set_u32(data + 0x64, stride);
    data
}

#[test]
fn tga_file_reads_rows() {
    Diff::new(entry!(0x00a8_e120, image::tga_read_file(Ptr, Ptr, Ptr) -> Ptr))
        .family(&geometry::GEOMETRY)
        .inputs(&[
            // The mode: a failing header read, an ordinary file, a colour map with a mapped
            // palette, a mapped flag without a map, and run-length rows.
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0, 1, 3]),
            Input::Of(&[1, 0]),
            Input::Flag,
        ])
        .setup(|e, c| {
            globals(e);
            e.mem.set_u32(CELL, c.word(0));
            e.register(ALLOCATE, |e, a| e.mem.alloc(a[1].max(4)).into_ret());
            e.register(DEALLOCATE, |_, _| Ret::default());
            e.register(ALLOCATE_BYTES, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
            e.register(NI_FREE, |_, _| Ret::default());
            e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register(PALETTE_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(PIXEL_DATA_SET_PALETTE, |_, _| Ret::default());
            e.register(PIXEL_FORMAT_EQUALS, |_, a| (a[0] == a[1]).into_ret());
            e.register(INTERLOCKED_DECREMENT, |_, _| 1u32.into_ret());
            let this = e.mem.alloc(0x180);
            let vtable = e.mem.alloc(0x10);
            e.mem.set_u32(vtable + 0xc, HEADER_READ);
            e.mem.set_u32(this, vtable);
            e.mem.set_u16(this + 0x10e, c.word(2) as u16);
            e.mem.set_u16(this + 0x110, 2);
            e.mem.set_u8(this + 0x114, c.word(1) as u8);
            e.mem.set_u8(this + 0x117, c.word(3) as u8);
            e.mem.set_u8(this + 0x118, u8::from(c.word(0) == 4));
            e.mem.set_u8(this + 0x101, u8::from(c.word(0) == 2));
            e.mem
                .set_u8(this + 0x116, u8::from(c.word(0) == 2 || c.word(0) == 3));
            e.mem.set_u16(this + 0x106, 2);
            e.mem.set_u8(this + 0x108, 0x18);
            e.mem.set_u32(this + 0x170, 0x00a8_d670);
            e.mem.set_u32(this + 0x11c, 0);
            let data = pixel_data(e, c.word(2), 2, 3);
            e.register_double(PIXEL_DATA_CONSTRUCT, move |_, _| data.into_ret());
            e.register_double(HEADER_READ, |e, _| {
                u32::from(e.mem.u32(CELL) != 0).into_ret()
            });
            let stream = stream(e, &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
            vec![this, stream, 0]
        })
        .run()
        .assert_same();
}

/// A 54-byte BMP file and info header.
fn bmp_header(fields: (u32, i32, i32, u16, u32, u32, u32)) -> Vec<u8> {
    let (header_size, width, height, bits, compression, colours, offset) = fields;
    let mut bytes = b"BM".to_vec();
    bytes.extend(0u32.to_le_bytes());
    bytes.extend([0, 0, 0, 0]);
    bytes.extend(offset.to_le_bytes());
    bytes.extend(header_size.to_le_bytes());
    bytes.extend(width.to_le_bytes());
    bytes.extend(height.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(bits.to_le_bytes());
    bytes.extend(compression.to_le_bytes());
    bytes.extend([0; 12]);
    bytes.extend(colours.to_le_bytes());
    bytes.extend(0u32.to_le_bytes());
    bytes
}

#[test]
fn bmp_header_reads_every_field() {
    Diff::new(entry!(
        0x00a8_e4b0,
        image::bmp_read_header(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .family(&geometry::GEOMETRY)
    .inputs(&[
        Input::Of(&[40, 4]),
        Input::Of(&[1, 3, 0xffff_ffff]),
        Input::Of(&[1, 2, 0x8000_0000]),
        Input::Of(&[4, 8, 24, 32, 16]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 0x100]),
        Input::Of(&[54, 0x436]),
    ])
    .max_cases(500)
    .setup(|e, c| {
        globals(e);
        let this = e.mem.alloc(0x180);
        let header = bmp_header((
            c.word(0),
            c.word(1) as i32,
            c.word(2) as i32,
            c.word(3) as u16,
            c.word(4),
            c.word(5),
            c.word(6),
        ));
        let stream = stream(e, &header);
        let outs = e.mem.alloc(0x60);
        e.mem.write(outs, &[0xa5; 0x60]);
        vec![
            this,
            stream,
            outs,
            outs + 4,
            outs + 8,
            outs + 0x4c,
            outs + 0x50,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn bmp_file_reads_rows() {
    Diff::new(entry!(0x00a8_e810, image::bmp_read_file(Ptr, Ptr, Ptr) -> Ptr))
        .family(&geometry::GEOMETRY)
        .inputs(&[Input::Of(&[4, 8, 24]), Input::Flag, Input::Of(&[1, 3, 4])])
        .max_cases(200)
        .setup(|e, c| {
            globals(e);
            e.register(ALLOCATE_BYTES, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
            e.register(NI_FREE, |_, _| Ret::default());
            e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register(PALETTE_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(PIXEL_FORMAT_EQUALS, |_, a| (a[0] == a[1]).into_ret());
            e.register(INTERLOCKED_DECREMENT, |_, _| 1u32.into_ret());
            e.register(INTERLOCKED_INCREMENT, |_, _| 1u32.into_ret());
            let this = e.mem.alloc(0x180);
            let vtable = e.mem.alloc(0x10);
            e.mem.set_u32(vtable + 0xc, HEADER_READ);
            e.mem.set_u32(this, vtable);
            e.register_double(HEADER_READ, |_, _| 1u32.into_ret());
            e.mem.set_u32(this + 0x100, c.word(2));
            e.mem.set_u32(this + 0x104, 2);
            e.mem.set_u16(this + 0x14c, c.word(0) as u16);
            e.mem.set_u32(this + 0x150, 2);
            e.mem.set_u32(this + 0x154, 0x36 + 8);
            e.mem.set_u8(this + 0x158, c.word(1) as u8);
            // 24 bits is the true-colour format whose pixels the reader swaps; the others are
            // the mapped 8-bit format the palette branch handles. The reader's format is a copy
            // of the preset, and the equality compares the format words as the real one does.
            let preset = if c.word(0) == 24 {
                PIXEL_FORMAT_SOURCE
            } else {
                PIXEL_FORMAT_011AA210
            };
            for word in 0..0x11u32 {
                let value = e.mem.u32(preset + 4 * word);
                e.mem.set_u32(this + 0x108 + 4 * word, value);
            }
            e.register(PIXEL_FORMAT_EQUALS, |e, a| {
                let mut same = true;
                for word in 0..0x11u32 {
                    same &= e.mem.u32(a[0] + 4 * word) == e.mem.u32(a[1] + 4 * word);
                }
                u32::from(same).into_ret()
            });
            // A pixel data that matches the reader's width, height and format: the reader
            // reuses it instead of making one.
            let reuse = pixel_data(e, c.word(2), 2, c.word(0) / 8);
            for word in 0..0x11u32 {
                let value = e.mem.u32(this + 0x108 + 4 * word);
                e.mem.set_u32(reuse + 8 + 4 * word, value);
            }
            e.register_double(PIXEL_DATA_CONSTRUCT, move |_, _| reuse.into_ret());
            let bytes: Vec<u8> = (1..=64u8).collect();
            let stream = stream(e, &bytes);
            vec![this, stream, reuse]
        })
        .run()
        .assert_same();
}
