//! The NiMain image readers of this batch (`NiTGAReader` and `NiBMPReader`, Xbox PDB): their
//! constructors and deleting destructors, the row unpackers the TGA header chooses, the
//! extension tests, the header reads and the file reads, and the run-length row reader and
//! colour-map reader the TGA file read uses.
//!
//! The readers' fields are the PC offsets the translations use (the TGA header fields from
//! +0x100, the pixel format at +0x11c, the row buffer and palette, the unpacker; the BMP width,
//! height, bit count, colours, data offset, bottom-up flag and pixel format at +0x108). Each
//! function keeps the translation's order of reads and stores; the calls from one of these
//! functions to another go through `typed_call!`, and everything else (the critical section
//! imports, the memory manager, the stream's dynamic read and write functions) by address.

use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// The virtual tables the constructors store (RTTI `NiImageReader`, `NiTGAReader`,
/// `NiBMPReader`).
const NI_IMAGE_READER_VTABLE: u32 = 0x0109_f3d0;
const NI_TGA_READER_VTABLE: u32 = 0x0109_f4b0;
const NI_BMP_READER_VTABLE: u32 = 0x0109_f4c4;
/// `InitializeCriticalSection` and `DeleteCriticalSection` import slots.
const IMPORT_INITIALIZE_CRITICAL_SECTION: u32 = 0x00fd_f054;
const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
/// `EnterCriticalSection`, `LeaveCriticalSection`, `InterlockedIncrement` and
/// `InterlockedDecrement` import slots.
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// `NiPixelFormat::NiPixelFormat` (`00a7cca0`), its `operator==` (`00a76540`), the static
/// format both readers copy over their own (`011aa2e8`, 0x11 words) and the others the TGA
/// header chooses.
const NI_PIXEL_FORMAT_CONSTRUCT: u32 = 0x00a7_cca0;
const PIXEL_FORMAT_EQUALS: u32 = 0x00a7_6540;
const TRUE_COLOUR_FORMAT: u32 = 0x011a_a2e8;
const PIXEL_FORMAT_WORDS: u32 = 0x11;
const MAPPED_16BIT_FORMAT: u32 = 0x011a_a180;
const MAPPED_16BIT_32BIT_FORMAT: u32 = 0x011a_a1c8;
const MAPPED_8BIT_FORMAT: u32 = 0x011a_a210;
const MAPPED_32BIT_FORMAT: u32 = 0x011a_a258;
const TRUE_COLOUR_32BIT_FORMAT: u32 = 0x011a_a2a0;
/// The TGA and BMP pixel format offsets.
const TGA_PIXEL_FORMAT: u32 = 0x11c;
const BMP_PIXEL_FORMAT: u32 = 0x108;
/// The memory manager (`011f6238`), its allocate and deallocate, `NiFree`, `NiNew`'s
/// allocator and the byte allocator.
const MEMORY_MANAGER: u32 = 0x011f_6238;
const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_NEW: u32 = 0x00aa_13e0;
const ALLOCATE_BYTES: u32 = 0x00aa_1070;
/// `NiStricmp`, `_memcpy`, the palette constructor `00a8b110`, the pixel data's palette set
/// `00a76a60`, the pixel data constructor `00a7c190` and the stream seek origin word.
const NI_STRICMP: u32 = 0x00aa_1360;
const MEMCPY: u32 = 0x00ec_44d0;
const PALETTE_CONSTRUCT: u32 = 0x00a8_b110;
const PIXEL_DATA_SET_PALETTE: u32 = 0x00a7_6a60;
const NI_PIXEL_DATA_CONSTRUCT: u32 = 0x00a7_c190;
const SEEK_ORIGIN: u32 = 0x010a_2484;
/// The reader extensions.
const EXTENSION_TGA: u32 = 0x0109_f4a4;
const EXTENSION_TARGA: u32 = 0x0109_f49c;
const EXTENSION_BMP: u32 = 0x0107_f794;

/// The start both readers share: the `NiImageReader` virtual table, its critical section at
/// +0x80, the reader's own virtual table, and its pixel format constructed. Answers the pixel
/// format's address.
fn reader_start(e: &mut Engine, base: u32, vtable: u32, pixel_format: u32) -> u32 {
    e.mem.set_u32(base, NI_IMAGE_READER_VTABLE);
    e.call(
        IMPORT_INITIALIZE_CRITICAL_SECTION,
        &args![base.wrapping_add(0x80)],
    );
    e.mem.set_u32(base, vtable);
    let format = base.wrapping_add(pixel_format);
    e.call(NI_PIXEL_FORMAT_CONSTRUCT, &args![format]);
    format
}

/// The `REP MOVSD` of the 0x11 words at `011aa2e8` over the pixel format.
fn copy_pixel_format(e: &mut Engine, format: u32) {
    for word in 0..PIXEL_FORMAT_WORDS {
        let value = e.mem.u32(TRUE_COLOUR_FORMAT + 4 * word);
        e.mem.set_u32(format.wrapping_add(4 * word), value);
    }
}

/// Copies the 0x11 words at `source` to `destination`.
fn copy_words(e: &mut Engine, destination: u32, source: u32) {
    for word in 0..PIXEL_FORMAT_WORDS {
        let value = e.mem.u32(source.wrapping_add(4 * word));
        e.mem.set_u32(destination.wrapping_add(4 * word), value);
    }
}

/// The TGA reader's fields as the PC code uses them.
const TGA_ID_LENGTH: u32 = 0x100;
const TGA_COLOUR_MAP_TYPE: u32 = 0x101;
const TGA_IMAGE_TYPE: u32 = 0x102;
const TGA_FIRST_ENTRY: u32 = 0x104;
const TGA_MAP_LENGTH: u32 = 0x106;
const TGA_ENTRY_BITS: u32 = 0x108;
const TGA_WIDTH: u32 = 0x10e;
const TGA_HEIGHT: u32 = 0x110;
const TGA_PIXEL_DEPTH: u32 = 0x112;
const TGA_DESCRIPTOR: u32 = 0x113;
const TGA_BYTES_PER_PIXEL: u32 = 0x114;
const TGA_THIRTY_TWO_BIT: u32 = 0x115;
const TGA_MAPPED: u32 = 0x116;
const TGA_BOTTOM_UP: u32 = 0x117;
const TGA_RUN_LENGTH: u32 = 0x118;
const TGA_ROW_CAPACITY: u32 = 0x160;
const TGA_ROW_BUFFER: u32 = 0x164;
const TGA_PALETTE_CAPACITY: u32 = 0x168;
const TGA_PALETTE: u32 = 0x16c;
const TGA_UNPACK: u32 = 0x170;
const TGA_RUN_LEFT: u32 = 0x174;
const TGA_RUN_REPEATS: u32 = 0x178;
const TGA_RUN_PIXEL: u32 = 0x179;
/// The BMP reader's fields as the PC code uses them.
const BMP_WIDTH: u32 = 0x100;
const BMP_HEIGHT: u32 = 0x104;
const BMP_BIT_COUNT: u32 = 0x14c;
const BMP_COLOURS: u32 = 0x150;
const BMP_DATA_OFFSET: u32 = 0x154;
const BMP_BOTTOM_UP: u32 = 0x158;

/// The image width (`NiTGAReader` +0x10e).
fn tga_width(e: &Engine, this: u32) -> u32 {
    u32::from(e.mem.u16(this + TGA_WIDTH))
}

/// One read through the binary stream's read function (`stream` +8): the word at `count` set
/// to `component` first and the answer added to the stream's position (+4).
fn stream_read(e: &mut Engine, stream: u32, buffer: u32, size: u32, count: u32, component: u32) {
    let function = e.mem.u32(stream + 8);
    e.mem.set_u32(count, component);
    let done = e
        .call(function, &args![stream, buffer, size, count, 1u32])
        .u32();
    let position = e.mem.u32(stream + 4).wrapping_add(done);
    e.mem.set_u32(stream + 4, position);
}

/// The three bytes of a 2-byte (`lo`, `hi`) colour, each source byte read where the exe reads
/// it.
fn unpack_two_bytes(e: &mut Engine, pixel: u32, out: u32) {
    let high = e.mem.u8(pixel.wrapping_add(1)) & 0xfc;
    e.mem.set_u8(out, high.wrapping_add(high));
    let low = e.mem.u8(pixel);
    let high = e.mem.u8(pixel.wrapping_add(1));
    e.mem.set_u8(
        out.wrapping_add(1),
        ((low >> 2) & 0x38).wrapping_add(high << 6),
    );
    let low = e.mem.u8(pixel);
    e.mem.set_u8(out.wrapping_add(2), low << 3);
}

/// Copies the bytes `from` of `source` to the bytes `to` of `out`, one by one in order.
fn copy_bytes(e: &mut Engine, source: u32, out: u32, pairs: &[(u32, u32)]) {
    for (to, from) in pairs {
        let value = e.mem.u8(source.wrapping_add(*from));
        e.mem.set_u8(out.wrapping_add(*to), value);
    }
}

/// The palette entry of the 2-byte index at `pixel`.
fn palette_entry(e: &Engine, this: u32, pixel: u32) -> u32 {
    let index = (u32::from(e.mem.u8(pixel.wrapping_add(1))) << 8)
        .wrapping_sub(u32::from(e.mem.u16(this + TGA_FIRST_ENTRY)))
        .wrapping_add(u32::from(e.mem.u8(pixel)));
    e.mem
        .u32(this + TGA_PALETTE)
        .wrapping_add(index.wrapping_mul(4))
}

/// The first level's first row of a pixel data: the word its +0x5c points at plus its pixels
/// (+0x50).
fn first_row(e: &Engine, data: u32) -> u32 {
    e.mem
        .u32(e.mem.u32(data + 0x5c))
        .wrapping_add(e.mem.u32(data + 0x50))
}

/// The pixel data the readers fill: reused when given and its first level's width, height and
/// pixel format match the reader's; otherwise a new one.
fn pixel_data_for(e: &mut Engine, reuse: Ptr, width: u32, height: u32, format: u32) -> u32 {
    let reused = !reuse.is_null() && {
        let data = reuse.addr();
        e.mem.u32(e.mem.u32(data + 0x54)) == width
            && e.mem.u32(e.mem.u32(data + 0x58)) == height
            && e.call(PIXEL_FORMAT_EQUALS, &args![data + 8, format]).u8() != 0
    };
    if reused {
        return reuse.addr();
    }
    let block = e.call(NI_NEW, &args![0x74u32]).u32();
    if block == 0 {
        return 0;
    }
    e.call(
        NI_PIXEL_DATA_CONSTRUCT,
        &args![block, width, height, format, 1u32, 1u32],
    )
    .u32()
}

// Typed from 00a8d750
/// The `NiTGAReader` constructor (`thiscall`): the shared reader start (pixel format at
/// +0x11c), the 16-bit fields +0x104, +0x10a, +0x10e, +0x106, +0x10c and +0x110 and the bytes
/// +0x100 to +0x102, +0x108 and +0x112 to +0x118 cleared, the pixel format at `011aa2e8`
/// copied over its own, then the words +0x160 to +0x174 and the bytes +0x178 to +0x17c
/// cleared. Answers `this`.
pub fn tga_reader_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    let format = reader_start(e, base, NI_TGA_READER_VTABLE, TGA_PIXEL_FORMAT);
    for offset in [0x104u32, 0x10a, 0x10e] {
        e.mem.set_u16(base.wrapping_add(offset), 0);
    }
    for offset in [
        0x100u32, 0x101, 0x102, 0x108, 0x112, 0x113, 0x114, 0x115, 0x116, 0x117, 0x118,
    ] {
        e.mem.set_u8(base.wrapping_add(offset), 0);
    }
    for offset in [0x106u32, 0x10c, 0x110] {
        e.mem.set_u16(base.wrapping_add(offset), 0);
    }
    copy_pixel_format(e, format);
    for offset in (0x160u32..=0x174).step_by(4) {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    for offset in 0x178u32..=0x17c {
        e.mem.set_u8(base.wrapping_add(offset), 0);
    }
    this
}

// Typed from 00a8e410
/// The `NiBMPReader` constructor (`thiscall`): the shared reader start (pixel format at
/// +0x108), +0x100 and +0x104 cleared, the pixel format at `011aa2e8` copied over its own,
/// then +0x150 and +0x154, the bytes +0x158 and +0x159 and the 16-bit +0x14c cleared.
/// Answers `this`.
pub fn bmp_reader_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    let format = reader_start(e, base, NI_BMP_READER_VTABLE, BMP_PIXEL_FORMAT);
    e.mem.set_u32(base.wrapping_add(0x100), 0);
    e.mem.set_u32(base.wrapping_add(0x104), 0);
    copy_pixel_format(e, format);
    e.mem.set_u32(base.wrapping_add(0x150), 0);
    e.mem.set_u32(base.wrapping_add(0x154), 0);
    e.mem.set_u8(base.wrapping_add(0x158), 0);
    e.mem.set_u8(base.wrapping_add(0x159), 0);
    e.mem.set_u16(base.wrapping_add(0x14c), 0);
    this
}

// Typed from 00a8e480
/// A scalar deleting destructor of an image reader with nothing of its own to free
/// (`thiscall`, `RET 4`: the flags): stores `NiImageReader`'s vtable, deletes the critical
/// section at `+0x80` and, with bit 0 of the flags, gives the object back to the memory
/// manager. Answers `this`.
pub fn image_reader_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, NI_IMAGE_READER_VTABLE);
    e.call(DELETE_CRITICAL_SECTION, &args![t + 0x80]);
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, t]);
    }
    this
}

// Typed from 00a8d850
/// `NiTGAReader`'s scalar deleting destructor (`thiscall`, the flags): stores its vtable,
/// frees the block at `+0x164` (`00aa10f0`) and gives the one at `+0x16c` back to the memory
/// manager, stores `NiImageReader`'s vtable, deletes the critical section at `+0x80` and,
/// with bit 0 of the flags, gives the object back. Answers `this`.
pub fn tga_reader_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let t = this.addr();
    let block = e.mem.u32(t + 0x164);
    e.mem.set_u32(t, NI_TGA_READER_VTABLE);
    e.call(NI_FREE, &args![block]);
    let other = e.mem.u32(t + 0x16c);
    e.call(DEALLOCATE, &args![MEMORY_MANAGER, other]);
    e.mem.set_u32(t, NI_IMAGE_READER_VTABLE);
    e.call(DELETE_CRITICAL_SECTION, &args![t + 0x80]);
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, t]);
    }
    this
}

// Typed from 00a8d460
/// The unpacker for 4-bit colour-mapped images (`thiscall`, source and destination rows;
/// `RET 8`): when the width has bits above bit 0, `width / 2` bytes, each the source byte
/// minus the first colour-map entry's low byte (+0x104).
pub fn unpack_4bit_mapped(e: &mut Engine, this: Ptr, source: Ptr, destination: Ptr) {
    let this = this.addr();
    if tga_width(e, this) & 0xffff_fffe == 0 {
        return;
    }
    let mut i = 0u32;
    loop {
        let value = e
            .mem
            .u8(source.addr().wrapping_add(i))
            .wrapping_sub(e.mem.u8(this + TGA_FIRST_ENTRY));
        e.mem.set_u8(destination.addr().wrapping_add(i), value);
        i += 1;
        if i >= tga_width(e, this) >> 1 {
            break;
        }
    }
}

// Typed from 00a8d4a0
/// The unpacker for 8-bit colour-mapped images (`thiscall`, source and destination rows;
/// `RET 8`): `width` bytes, each the source byte minus the first colour-map entry's low
/// byte (+0x104).
pub fn unpack_8bit_mapped(e: &mut Engine, this: Ptr, source: Ptr, destination: Ptr) {
    let this = this.addr();
    let mut i = 0u32;
    while i < tga_width(e, this) {
        let value = e
            .mem
            .u8(source.addr().wrapping_add(i))
            .wrapping_sub(e.mem.u8(this + TGA_FIRST_ENTRY));
        e.mem.set_u8(destination.addr().wrapping_add(i), value);
        i += 1;
    }
}

// Typed from 00a8d4e0
/// The unpacker for 8-bit grey images (`thiscall`, source and destination rows; `RET 8`):
/// each source byte becomes three equal destination bytes (written third, second, first).
pub fn unpack_8bit_grey(e: &mut Engine, this: Ptr, source: Ptr, destination: Ptr) {
    let this = this.addr();
    let mut i = 0u32;
    while i < tga_width(e, this) {
        let value = e.mem.u8(source.addr().wrapping_add(i));
        let out = destination.addr().wrapping_add(3 * i);
        for offset in [2u32, 1, 0] {
            e.mem.set_u8(out.wrapping_add(offset), value);
        }
        i += 1;
    }
}

// Typed from 00a8d520
/// The unpacker for 16-bit true-colour images (`thiscall`, source and destination rows;
/// `RET 8`): each 2-byte source pixel becomes three bytes ([`unpack_two_bytes`]).
pub fn unpack_16bit_true(e: &mut Engine, this: Ptr, source: Ptr, destination: Ptr) {
    let this = this.addr();
    let mut i = 0u32;
    while i < tga_width(e, this) {
        let pixel = source.addr().wrapping_add(2 * i);
        let out = destination.addr().wrapping_add(3 * i);
        unpack_two_bytes(e, pixel, out);
        i += 1;
    }
}

// Typed from 00a8d590
/// The unpacker for 16-bit colour-mapped images without 32-bit colour (`thiscall`, source
/// and destination rows; `RET 8`): each 2-byte index becomes the first three bytes of its
/// palette entry.
pub fn unpack_16bit_mapped(e: &mut Engine, this: Ptr, source: Ptr, destination: Ptr) {
    let this = this.addr();
    let mut i = 0u32;
    while i < tga_width(e, this) {
        let entry = palette_entry(e, this, source.addr().wrapping_add(2 * i));
        let out = destination.addr().wrapping_add(3 * i);
        copy_bytes(e, entry, out, &[(0, 0), (1, 1), (2, 2)]);
        i += 1;
    }
}

// Typed from 00a8d600
/// The unpacker for 16-bit colour-mapped images with 32-bit colour (`thiscall`, source and
/// destination rows; `RET 8`): each 2-byte index becomes the four bytes of its palette
/// entry.
pub fn unpack_16bit_mapped_32(e: &mut Engine, this: Ptr, source: Ptr, destination: Ptr) {
    let this = this.addr();
    let mut i = 0u32;
    while i < tga_width(e, this) {
        let entry = palette_entry(e, this, source.addr().wrapping_add(2 * i));
        let out = destination.addr().wrapping_add(4 * i);
        copy_bytes(e, entry, out, &[(0, 0), (1, 1), (2, 2), (3, 3)]);
        i += 1;
    }
}

// Typed from 00a8d670
/// The unpacker for 24-bit true-colour images (`thiscall`, source and destination rows;
/// `RET 8`): each 3-byte pixel is copied with its first and third bytes swapped.
pub fn unpack_24bit_true(e: &mut Engine, this: Ptr, source: Ptr, destination: Ptr) {
    let this = this.addr();
    let mut i = 0u32;
    while i < tga_width(e, this) {
        let pixel = source.addr().wrapping_add(3 * i);
        let out = destination.addr().wrapping_add(3 * i);
        copy_bytes(e, pixel, out, &[(0, 2), (1, 1), (2, 0)]);
        i += 1;
    }
}

// Typed from 00a8d6c0
/// The unpacker for 32-bit true-colour images (`thiscall`, source and destination rows;
/// `RET 8`): each 4-byte pixel is copied with its first and third bytes swapped.
pub fn unpack_32bit_true(e: &mut Engine, this: Ptr, source: Ptr, destination: Ptr) {
    let this = this.addr();
    let mut i = 0u32;
    while i < tga_width(e, this) {
        let pixel = source.addr().wrapping_add(4 * i);
        let out = destination.addr().wrapping_add(4 * i);
        copy_bytes(e, pixel, out, &[(0, 2), (1, 1), (2, 0), (3, 3)]);
        i += 1;
    }
}

// Typed from 00a8d710
/// The TGA reader's extension test (`thiscall`, an extension; `RET 4`): `NiStricmp`
/// against `".tga"`, then `".targa"`. The low byte of the answer is 1 on a match, 0
/// otherwise; the upper bytes are those of the last `NiStricmp` answer.
pub fn tga_extension(e: &mut Engine, _this: Ptr, extension: Ptr) -> u32 {
    let first = e.call(NI_STRICMP, &args![extension, EXTENSION_TGA]).u32();
    if first == 0 {
        return 1;
    }
    let second = e.call(NI_STRICMP, &args![extension, EXTENSION_TARGA]).u32();
    if second == 0 {
        return 1;
    }
    second & 0xffff_ff00
}

// Typed from 00a8e3f0
/// The BMP reader's extension test (`thiscall`, an extension; `RET 4`): `NiStricmp`
/// against `".bmp"`; the low byte of the answer is 1 when it matches (`SETZ`), the upper
/// bytes are `NiStricmp`'s.
pub fn bmp_extension(e: &mut Engine, _this: Ptr, extension: Ptr) -> u32 {
    let answer = e.call(NI_STRICMP, &args![extension, EXTENSION_BMP]).u32();
    (answer & 0xffff_ff00) | u32::from(answer == 0)
}

// Typed from 00a8d8b0
/// Reads `size` bytes into the buffer through the stream's read function with a component
/// size of 1 (a local word), adding the answer to the stream's position (+4).
pub fn stream_read_plain(e: &mut Engine, stream: Ptr, buffer: Ptr, size: u32) {
    e.with_stack(4, |e, count| {
        stream_read(e, stream.addr(), buffer.addr(), size, count.addr(), 1);
    });
}

// Typed from 00a8d8e0
/// Reads one run-length encoded row of `width` pixels of `bytes per pixel` (+0x114) bytes
/// (see the translation's doc): the run header, then `min(run left, pixels left)` pixels
/// copied from +0x179 (`_memcpy`, one pixel at a time) or read straight into the row.
pub fn run_length_row(e: &mut Engine, this: Ptr, stream: Ptr, row: Ptr, _unused_3: u32) {
    let this = this.addr();
    let stream = stream.addr();
    let mut out = row.addr();
    if tga_width(e, this) == 0 {
        return;
    }
    e.with_stack(8, |e, frame| {
        let stream_word = frame.addr();
        let row_word = frame.addr() + 4;
        e.mem.set_u32(stream_word, stream);
        e.mem.set_u32(row_word, row.addr());
        let mut done = 0u32;
        loop {
            if e.mem.u32(this + TGA_RUN_LEFT) == 0 {
                e.mem.set_u8(stream_word, 0);
                stream_read(e, stream, stream_word, 1, row_word, 1);
                let header = e.mem.u8(stream_word);
                e.mem.set_u8(this + TGA_RUN_REPEATS, header >> 7);
                if header & 0x80 != 0 {
                    let size = u32::from(e.mem.u8(this + TGA_BYTES_PER_PIXEL));
                    e.mem
                        .set_u32(this + TGA_RUN_LEFT, u32::from(header).wrapping_sub(0x7f));
                    e.mem.set_u8(this + TGA_RUN_REPEATS, 1);
                    stream_read(e, stream, this + TGA_RUN_PIXEL, size, row_word, 1);
                } else {
                    e.mem.set_u8(this + TGA_RUN_REPEATS, 0);
                    e.mem.set_u32(this + TGA_RUN_LEFT, u32::from(header) + 1);
                }
            }
            let left_in_row = tga_width(e, this).wrapping_sub(done);
            let run_left = e.mem.u32(this + TGA_RUN_LEFT);
            let count = if run_left < left_in_row {
                run_left
            } else {
                left_in_row
            };
            if e.mem.u8(this + TGA_RUN_REPEATS) != 0 {
                if count != 0 {
                    e.mem.set_u32(stream_word, count);
                    loop {
                        let size = u32::from(e.mem.u8(this + TGA_BYTES_PER_PIXEL));
                        e.call(MEMCPY, &args![out, this + TGA_RUN_PIXEL, size]);
                        let size = u32::from(e.mem.u8(this + TGA_BYTES_PER_PIXEL));
                        out = out.wrapping_add(size);
                        let left = e.mem.u32(stream_word).wrapping_sub(1);
                        e.mem.set_u32(stream_word, left);
                        if left == 0 {
                            break;
                        }
                    }
                }
            } else {
                let size = u32::from(e.mem.u8(this + TGA_BYTES_PER_PIXEL)).wrapping_mul(count);
                stream_read(e, stream, out, size, stream_word, 1);
                let size = u32::from(e.mem.u8(this + TGA_BYTES_PER_PIXEL)).wrapping_mul(count);
                out = out.wrapping_add(size);
            }
            let run_left = e.mem.u32(this + TGA_RUN_LEFT).wrapping_sub(count);
            e.mem.set_u32(this + TGA_RUN_LEFT, run_left);
            done = done.wrapping_add(count);
            if done >= tga_width(e, this) {
                break;
            }
        }
    });
}

// Typed from 00a8da50
/// Reads the colour map into the palette (+0x16c, 4 bytes per entry), growing the palette to
/// the map length when its capacity is smaller (the old block given back to the memory
/// manager, `length * 4` bytes allocated, 0xffffffff when that overflows) and the row buffer
/// to `length * 4` bytes when its size is smaller. Then, by the entry size, the entries are
/// read whole into the row buffer ([`stream_read_plain`]) and unpacked: 8 bits grey with
/// alpha 0xff, 15 and 16 bits as [`unpack_16bit_true`] with alpha 0xff, 24 bits with the
/// first and third bytes swapped and alpha 0xff, 32 bits the same swap; other sizes read
/// nothing.
pub fn colour_map(e: &mut Engine, this: Ptr, stream: Ptr) {
    let this = this.addr();
    let length = u32::from(e.mem.u16(this + TGA_MAP_LENGTH));
    if e.mem.u32(this + TGA_PALETTE_CAPACITY) < length {
        e.mem.set_u32(this + TGA_PALETTE_CAPACITY, length);
        let old = e.mem.u32(this + TGA_PALETTE);
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, old]);
        let capacity = e.mem.u32(this + TGA_PALETTE_CAPACITY);
        let size = capacity.saturating_mul(4);
        let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
        e.mem.set_u32(this + TGA_PALETTE, block);
    }
    let bytes = u32::from(e.mem.u16(this + TGA_MAP_LENGTH)).wrapping_mul(4);
    if e.mem.u32(this + TGA_ROW_CAPACITY) < bytes {
        e.mem.set_u32(this + TGA_ROW_CAPACITY, bytes);
        let old = e.mem.u32(this + TGA_ROW_BUFFER);
        e.call(NI_FREE, &args![old]);
        let size = e.mem.u32(this + TGA_ROW_CAPACITY);
        let block = e.call(ALLOCATE_BYTES, &args![size]).u32();
        e.mem.set_u32(this + TGA_ROW_BUFFER, block);
    }
    let mut out = e.mem.u32(this + TGA_PALETTE);
    let entry_size = match e.mem.u8(this + TGA_ENTRY_BITS) {
        8 => 1u32,
        0xf | 0x10 => 2,
        0x18 => 3,
        0x20 => 4,
        _ => return,
    };
    let length = u32::from(e.mem.u16(this + TGA_MAP_LENGTH));
    let mut source = e.mem.u32(this + TGA_ROW_BUFFER);
    typed_call!(
        FAMILY,
        0x00a8_d8b0,
        stream_read_plain(e, stream, Ptr::new(source), length.wrapping_mul(entry_size))
    );
    let mut i = 0u32;
    while i < u32::from(e.mem.u16(this + TGA_MAP_LENGTH)) {
        match entry_size {
            1 => {
                let value = e.mem.u8(source);
                for offset in [2u32, 1, 0] {
                    e.mem.set_u8(out.wrapping_add(offset), value);
                }
                e.mem.set_u8(out.wrapping_add(3), 0xff);
            }
            2 => {
                unpack_two_bytes(e, source, out);
                e.mem.set_u8(out.wrapping_add(3), 0xff);
            }
            3 => {
                copy_bytes(e, source, out, &[(2, 0), (1, 1), (0, 2)]);
                e.mem.set_u8(out.wrapping_add(3), 0xff);
            }
            _ => copy_bytes(e, source, out, &[(2, 0), (1, 1), (0, 2), (3, 3)]),
        }
        i += 1;
        out = out.wrapping_add(4);
        source = source.wrapping_add(entry_size);
    }
}

// Typed from 00a8dce0
/// The TGA reader's header read (`thiscall`, `RET 0x18`: the stream, then where to put the
/// width, the height, the pixel format (0x44 bytes), a byte and a word): seeks the stream to
/// 0, enters the critical section, stores 1 in the last output, reads the header field by
/// field (+0x100 to +0x113), skips the image ID, sets bottom-up from the descriptor, and by
/// the image type sets colour-mapped and run-length or fails; chooses the pixel format and
/// the row unpacker by the entry size and depth; on success clears the run state, writes the
/// width, height and pixel format out, clears the byte output and answers true; it leaves
/// the critical section either way.
#[allow(clippy::too_many_arguments)]
pub fn tga_read_header(
    e: &mut Engine,
    this: Ptr,
    stream: Ptr,
    width_out: Ptr,
    height_out: Ptr,
    format_out: Ptr,
    flag_out: Ptr,
    last_out: Ptr,
) -> bool {
    let this = this.addr();
    let stream = stream.addr();
    e.vcall(stream, 0x10, &args![0u32]);
    let section = this + 0x80;
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    e.with_stack(4, |e, count| {
        let count = count.addr();
        e.mem.set_u32(count, last_out.addr());
        e.mem.set_u32(last_out.addr(), 1);
        for (field, size) in [
            (TGA_ID_LENGTH, 1u32),
            (TGA_COLOUR_MAP_TYPE, 1),
            (TGA_IMAGE_TYPE, 1),
            (TGA_FIRST_ENTRY, 2),
            (TGA_MAP_LENGTH, 2),
            (TGA_ENTRY_BITS, 1),
            (0x10a, 2),
            (0x10c, 2),
            (TGA_WIDTH, 2),
            (TGA_HEIGHT, 2),
            (TGA_PIXEL_DEPTH, 1),
            (TGA_DESCRIPTOR, 1),
        ] {
            stream_read(e, stream, this + field, size, count, size);
        }
    });
    let id_length = e.mem.u8(this + TGA_ID_LENGTH);
    if id_length != 0 {
        let origin = e.mem.u32(SEEK_ORIGIN);
        e.vcall(stream, 0x14, &args![u32::from(id_length), origin]);
    }
    let descriptor = e.mem.u8(this + TGA_DESCRIPTOR);
    e.mem.set_u8(this + TGA_BOTTOM_UP, !(descriptor >> 5) & 1);
    let (mapped, run_length) = match e.mem.u8(this + TGA_IMAGE_TYPE) {
        1 => (1u8, 0u8),
        2 | 3 => (0, 0),
        9 => (1, 1),
        10 | 11 => (0, 1),
        _ => {
            e.call(LEAVE_CRITICAL_SECTION, &args![section]);
            return false;
        }
    };
    e.mem.set_u8(this + TGA_MAPPED, mapped);
    e.mem.set_u8(this + TGA_RUN_LENGTH, run_length);
    let mapped = e.mem.u8(this + TGA_MAPPED) != 0;
    let bits = if mapped {
        e.mem.u8(this + TGA_ENTRY_BITS)
    } else {
        e.mem.u8(this + TGA_PIXEL_DEPTH)
    };
    let thirty_two = bits == 0x20;
    e.mem
        .set_u8(this + TGA_THIRTY_TWO_BIT, u8::from(thirty_two));
    let preset = match (mapped, thirty_two) {
        (false, true) => TRUE_COLOUR_32BIT_FORMAT,
        (false, false) => TRUE_COLOUR_FORMAT,
        (true, _) if e.mem.u16(this + TGA_MAP_LENGTH) == 0x10 => {
            if thirty_two {
                MAPPED_16BIT_32BIT_FORMAT
            } else {
                MAPPED_16BIT_FORMAT
            }
        }
        (true, true) => MAPPED_32BIT_FORMAT,
        (true, false) => MAPPED_8BIT_FORMAT,
    };
    copy_words(e, this + TGA_PIXEL_FORMAT, preset);
    let unpack = match e.mem.u8(this + TGA_PIXEL_DEPTH) {
        4 => {
            e.mem.set_u8(this + TGA_BYTES_PER_PIXEL, 0);
            if !mapped {
                e.call(LEAVE_CRITICAL_SECTION, &args![section]);
                return false;
            }
            Some(0x00a8_d460u32)
        }
        8 => {
            e.mem.set_u8(this + TGA_BYTES_PER_PIXEL, 1);
            Some(if mapped { 0x00a8_d4a0 } else { 0x00a8_d4e0 })
        }
        0xf | 0x10 => {
            e.mem.set_u8(this + TGA_BYTES_PER_PIXEL, 2);
            Some(match (mapped, thirty_two) {
                (false, _) => 0x00a8_d520,
                (true, true) => 0x00a8_d600,
                (true, false) => 0x00a8_d590,
            })
        }
        0x18 => {
            e.mem.set_u8(this + TGA_BYTES_PER_PIXEL, 3);
            Some(0x00a8_d670)
        }
        0x20 => {
            e.mem.set_u8(this + TGA_BYTES_PER_PIXEL, 4);
            Some(0x00a8_d6c0)
        }
        _ => None,
    };
    if let Some(unpack) = unpack {
        e.mem.set_u32(this + TGA_UNPACK, unpack);
    }
    let width = u32::from(e.mem.u16(this + TGA_WIDTH));
    e.mem.set_u8(this + TGA_RUN_REPEATS, 0);
    e.mem.set_u32(this + TGA_RUN_LEFT, 0);
    e.mem.set_u32(width_out.addr(), width);
    let height = u32::from(e.mem.u16(this + TGA_HEIGHT));
    e.mem.set_u32(height_out.addr(), height);
    copy_words(e, format_out.addr(), this + TGA_PIXEL_FORMAT);
    e.mem.set_u8(flag_out.addr(), 0);
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
    true
}

// Typed from 00a8e120
/// The TGA reader's file read (`thiscall`: the stream and a pixel data to reuse; `RET 8`):
/// constructs a local pixel format, enters the critical section, reads the header (virtual
/// `+0xc` with frame locals; a false answer gives null). The row size is `bytes per pixel *
/// width`, or `width / 2` for 4-bit images (any other zero-byte depth fails); colour-mapped
/// images fail past 0x3fff entries and read their map ([`colour_map`]); a mapped flag
/// without a map fails. The pixel data is reused or made; colour-mapped images get a new
/// palette through the pixel data's setter. The row buffer grows to the row size. Then every
/// row is read (run-length rows through [`run_length_row`], others in one read) and
/// unpacked by the function at +0x170 into the first level, from the top or, bottom-up,
/// from the last row up. Leaves the critical section and answers the pixel data.
pub fn tga_read_file(e: &mut Engine, this: Ptr, stream: Ptr, reuse: Ptr) -> Ptr {
    let this = this.addr();
    let stream_word = stream.addr();
    // Frame: +0xf the header's byte output, +0x10 the row size, +0x14 the component-size
    // word, +0x18 the critical section, +0x1c the header's last output, +0x20 the height,
    // +0x24 the width, +0x28 the pixel format.
    e.with_stack(0x6c, |e, frame| {
        let frame = frame.addr();
        let format = frame + 0x28;
        e.call(NI_PIXEL_FORMAT_CONSTRUCT, &args![format]);
        let section = this + 0x80;
        e.mem.set_u32(frame + 0x18, section);
        e.call(ENTER_CRITICAL_SECTION, &args![section]);
        let read = e
            .vcall(
                this,
                0xc,
                &args![
                    stream_word,
                    frame + 0x24,
                    frame + 0x20,
                    format,
                    frame + 0xf,
                    frame + 0x1c
                ],
            )
            .u8();
        let fail = |e: &mut Engine| {
            e.call(LEAVE_CRITICAL_SECTION, &args![section]);
            Ptr::new(0)
        };
        if read == 0 {
            return fail(e);
        }
        let bytes_per_pixel = e.mem.u8(this + TGA_BYTES_PER_PIXEL);
        let width = u32::from(e.mem.u16(this + TGA_WIDTH));
        let mut row_size = u32::from(bytes_per_pixel).wrapping_mul(width);
        e.mem.set_u32(frame + 0x10, row_size);
        if bytes_per_pixel == 0 {
            if e.mem.u8(this + TGA_PIXEL_DEPTH) != 4 {
                return fail(e);
            }
            row_size = width >> 1;
            e.mem.set_u32(frame + 0x10, row_size);
        }
        if e.mem.u8(this + TGA_COLOUR_MAP_TYPE) != 0 {
            let entries = u32::from(e.mem.u16(this + TGA_MAP_LENGTH))
                + u32::from(e.mem.u16(this + TGA_FIRST_ENTRY))
                + 1;
            if entries >= 0x4000 {
                return fail(e);
            }
            typed_call!(FAMILY, 0x00a8_da50, colour_map(e, Ptr::new(this), stream));
        } else if e.mem.u8(this + TGA_MAPPED) != 0 {
            return fail(e);
        }
        let width = u32::from(e.mem.u16(this + TGA_WIDTH));
        let height = u32::from(e.mem.u16(this + TGA_HEIGHT));
        let data = pixel_data_for(e, reuse, width, height, this + TGA_PIXEL_FORMAT);
        if e.mem.u8(this + TGA_MAPPED) != 0 {
            let block = e.call(NI_NEW, &args![0x24u32]).u32();
            let palette = if block == 0 {
                0
            } else {
                let entries = e.mem.u32(this + TGA_PALETTE);
                let length = u32::from(e.mem.u16(this + TGA_MAP_LENGTH));
                let alpha = u32::from(e.mem.u8(this + TGA_THIRTY_TWO_BIT));
                e.call(PALETTE_CONSTRUCT, &args![block, alpha, length, entries])
                    .u32()
            };
            e.call(PIXEL_DATA_SET_PALETTE, &args![data, palette]);
        }
        if e.mem.u32(this + TGA_ROW_CAPACITY) < row_size {
            let old = e.mem.u32(this + TGA_ROW_BUFFER);
            e.mem.set_u32(this + TGA_ROW_CAPACITY, row_size);
            e.call(NI_FREE, &args![old]);
            let size = e.mem.u32(this + TGA_ROW_CAPACITY);
            let block = e.call(ALLOCATE_BYTES, &args![size]).u32();
            e.mem.set_u32(this + TGA_ROW_BUFFER, block);
        }
        let mut row = first_row(e, data);
        let level_width = e.mem.u32(e.mem.u32(data + 0x54));
        let mut stride = e.mem.u32(data + 0x64).wrapping_mul(level_width);
        if stride == 0 {
            stride = level_width >> 1;
        }
        if e.mem.u8(this + TGA_BOTTOM_UP) != 0 {
            let last = u32::from(e.mem.u16(this + TGA_HEIGHT)).wrapping_sub(1);
            row = row.wrapping_add(last.wrapping_mul(stride));
            stride = stride.wrapping_neg();
        }
        let run_length = e.mem.u8(this + TGA_RUN_LENGTH) != 0;
        let mut i = 0u32;
        while i < u32::from(e.mem.u16(this + TGA_HEIGHT)) {
            if run_length {
                let buffer = e.mem.u32(this + TGA_ROW_BUFFER);
                let capacity = e.mem.u32(this + TGA_ROW_CAPACITY);
                typed_call!(
                    FAMILY,
                    0x00a8_d8e0,
                    run_length_row(e, Ptr::new(this), stream, Ptr::new(buffer), capacity)
                );
            } else {
                let size = e.mem.u32(frame + 0x10);
                let buffer = e.mem.u32(this + TGA_ROW_BUFFER);
                stream_read(e, stream_word, buffer, size, frame + 0x14, 1);
            }
            let buffer = e.mem.u32(this + TGA_ROW_BUFFER);
            let unpack = e.mem.u32(this + TGA_UNPACK);
            e.call(unpack, &args![this, buffer, row]);
            i += 1;
            row = row.wrapping_add(stride);
        }
        e.call(LEAVE_CRITICAL_SECTION, &args![section]);
        Ptr::new(data)
    })
}

// Typed from 00a8e4b0
/// The BMP reader's header read (`thiscall`, `RET 0x18`: the stream, then the width, height,
/// pixel format, byte and word outputs): seeks the stream to 0, stores 1 in the last
/// output and reads the 2-byte signature (anything but `BM` answers false at once).
/// Otherwise enters the critical section and reads the file and info headers field by
/// field. It fails when the info header's size word is 4, when the bit count is not 4, 8,
/// 24 or 32 or when the compression is 1 or 2 (after the pixel format is copied over
/// +0x108). On success: the width, the bottom-up flag, the height's magnitude, a zero
/// colour count becomes `1 << bits` for depths other than 24 and 32; the width, height and
/// pixel format are written out, the byte output set to 1, and it answers true. It leaves
/// the critical section either way.
#[allow(clippy::too_many_arguments)]
pub fn bmp_read_header(
    e: &mut Engine,
    this: Ptr,
    stream: Ptr,
    width_out: Ptr,
    height_out: Ptr,
    format_out: Ptr,
    flag_out: Ptr,
    last_out: Ptr,
) -> bool {
    let this = this.addr();
    let stream_address = stream.addr();
    e.vcall(stream_address, 0x10, &args![0u32]);
    // Frame: W0..W6 at +0..+0x18, the return address word +0x1c, the stream argument word
    // +0x20, the last argument word +0x34.
    e.with_stack(0x38, |e, frame| {
        let frame = frame.addr();
        let w = |i: u32| frame + 4 * i;
        let stream_word = frame + 0x20;
        let last_word = frame + 0x34;
        e.mem.set_u32(stream_word, stream_address);
        e.mem.set_u32(last_word, last_out.addr());
        e.mem.set_u32(last_out.addr(), 1);
        stream_read(e, stream_address, stream_word, 2, last_word, 2);
        if e.mem.u16(stream_word) != 0x4d42 {
            return false;
        }
        let section = this + 0x80;
        e.mem.set_u32(last_word, section);
        e.call(ENTER_CRITICAL_SECTION, &args![section]);
        let count = w(1);
        for (buffer, size) in [
            (w(0), 4u32),
            (stream_word, 2),
            (stream_word, 2),
            (this + BMP_DATA_OFFSET, 4),
            (w(3), 4),
            (w(5), 4),
            (w(6), 4),
            (stream_word, 2),
            (this + BMP_BIT_COUNT, 2),
            (w(4), 4),
            (w(0), 4),
            (w(2), 4),
            (w(2), 4),
            (this + BMP_COLOURS, 4),
            (w(0), 4),
        ] {
            stream_read(e, stream_address, buffer, size, count, size);
        }
        let fail = |e: &mut Engine| {
            let section = e.mem.u32(last_word);
            e.call(LEAVE_CRITICAL_SECTION, &args![section]);
            false
        };
        if e.mem.u32(w(3)) == 4 {
            return fail(e);
        }
        let bits = e.mem.u16(this + BMP_BIT_COUNT);
        e.mem.set_u32(w(1), u32::from(bits));
        let preset = match bits {
            4 | 8 => MAPPED_8BIT_FORMAT,
            0x18 => TRUE_COLOUR_FORMAT,
            0x20 => TRUE_COLOUR_32BIT_FORMAT,
            _ => return fail(e),
        };
        copy_words(e, this + BMP_PIXEL_FORMAT, preset);
        let compression = e.mem.u32(w(4));
        if compression == 2 || compression == 1 {
            return fail(e);
        }
        let height = e.mem.u32(w(6)) as i32;
        let width = e.mem.u32(w(5));
        e.mem.set_u32(this + BMP_WIDTH, width);
        e.mem.set_u8(this + BMP_BOTTOM_UP, u8::from(height >= 0));
        let magnitude = if height > 0 {
            height
        } else {
            height.wrapping_neg()
        };
        e.mem.set_u32(this + BMP_HEIGHT, magnitude as u32);
        if e.mem.u32(this + BMP_COLOURS) == 0 && bits != 0x18 && bits != 0x20 {
            let shift = e.mem.u32(w(1)) & 0x1f;
            e.mem.set_u32(this + BMP_COLOURS, 1u32 << shift);
        }
        e.mem.set_u32(width_out.addr(), width);
        let height = e.mem.u32(this + BMP_HEIGHT);
        e.mem.set_u32(height_out.addr(), height);
        copy_words(e, format_out.addr(), this + BMP_PIXEL_FORMAT);
        e.mem.set_u8(flag_out.addr(), 1);
        let section = e.mem.u32(last_word);
        e.call(LEAVE_CRITICAL_SECTION, &args![section]);
        true
    })
}

// Typed from 00a8e810
/// The BMP reader's file read (`thiscall`: the stream and a pixel data to reuse; `RET 8`):
/// constructs a local pixel format, enters the critical section, reads the header (virtual
/// `+0xc`; a false answer gives null). The pixel data is reused or made. For the 8-bit
/// palette format the palette bytes are read into a frame buffer, each entry's first and
/// third bytes swapped and its fourth set to 0xff, and a new palette replaces the pixel
/// data's (the old one released through its slot +4 when its count reaches 0); otherwise the
/// palette bytes are skipped. The gap to the data offset is skipped too. Then the rows:
/// 4-bit images read each padded row into a buffer and split each byte into two pixels;
/// other depths read each row straight into the pixel data, followed by its padding, or,
/// top-down with no padding, the whole image in one read; bottom-up images fill from the
/// last row up. Finally 24- and 32-bit formats have the first and third bytes of every
/// pixel swapped. Leaves the critical section and answers the pixel data.
pub fn bmp_read_file(e: &mut Engine, this: Ptr, stream: Ptr, reuse: Ptr) -> Ptr {
    let this = this.addr();
    let stream_address = stream.addr();
    // Frame: +4 a component-size word, +0xc the old palette and another component-size
    // word, +0x10 the padding size, +0x17 the header's byte output, +0x18 a component-size
    // word and the padding bytes, +0x20 the critical section, +0x24 the header's last
    // output, +0x28 the width, +0x2c the height, +0x30 the pixel format, +0x74 the palette
    // buffer (0x400 bytes).
    e.with_stack(0x474, |e, frame| {
        let frame = frame.addr();
        let format = frame + 0x30;
        let palette_buffer = frame + 0x74;
        e.call(NI_PIXEL_FORMAT_CONSTRUCT, &args![format]);
        let section = this + 0x80;
        e.mem.set_u32(frame + 0x20, section);
        e.call(ENTER_CRITICAL_SECTION, &args![section]);
        let read = e
            .vcall(
                this,
                0xc,
                &args![
                    stream_address,
                    frame + 0x28,
                    frame + 0x2c,
                    format,
                    frame + 0x17,
                    frame + 0x24
                ],
            )
            .u8();
        if read == 0 {
            e.call(LEAVE_CRITICAL_SECTION, &args![section]);
            return Ptr::new(0);
        }
        let width = e.mem.u32(this + BMP_WIDTH);
        let height = e.mem.u32(this + BMP_HEIGHT);
        let data = pixel_data_for(e, reuse, width, height, this + BMP_PIXEL_FORMAT);
        let palettized = e
            .call(
                PIXEL_FORMAT_EQUALS,
                &args![this + BMP_PIXEL_FORMAT, MAPPED_8BIT_FORMAT],
            )
            .u8()
            != 0;
        if palettized {
            let size = e.mem.u32(this + BMP_COLOURS).wrapping_mul(4);
            stream_read(e, stream_address, palette_buffer, size, frame + 0xc, 1);
            let colours = e.mem.u32(this + BMP_COLOURS);
            let mut entry = palette_buffer;
            for _ in 0..colours {
                let first = e.mem.u8(entry);
                let third = e.mem.u8(entry.wrapping_add(2));
                e.mem.set_u8(entry, third);
                e.mem.set_u8(entry.wrapping_add(2), first);
                e.mem.set_u8(entry.wrapping_add(3), 0xff);
                entry = entry.wrapping_add(4);
            }
            let block = e.call(NI_NEW, &args![0x24u32]).u32();
            let palette = if block == 0 {
                0
            } else {
                e.call(
                    PALETTE_CONSTRUCT,
                    &args![block, 0u32, 0x100u32, palette_buffer],
                )
                .u32()
            };
            let old = e.mem.u32(data + 0x4c);
            e.mem.set_u32(frame + 0xc, old);
            if old != palette {
                if old != 0
                    && e.call(INTERLOCKED_DECREMENT, &args![old.wrapping_add(4)])
                        .u32()
                        == 0
                {
                    let old = e.mem.u32(frame + 0xc);
                    e.vcall(old, 4, &args![]);
                }
                e.mem.set_u32(data + 0x4c, palette);
                if palette != 0 {
                    e.call(INTERLOCKED_INCREMENT, &args![palette.wrapping_add(4)]);
                }
            }
        } else {
            let size = e.mem.u32(this + BMP_COLOURS).wrapping_mul(4);
            let origin = e.mem.u32(SEEK_ORIGIN);
            e.vcall(stream_address, 0x14, &args![size, origin]);
        }
        let gap = e
            .mem
            .u32(this + BMP_DATA_OFFSET)
            .wrapping_sub(e.mem.u32(this + BMP_COLOURS).wrapping_mul(4))
            .wrapping_sub(0x36) as i32;
        if gap > 0 {
            let origin = e.mem.u32(SEEK_ORIGIN);
            e.vcall(stream_address, 0x14, &args![gap as u32, origin]);
        }
        let bits = e.mem.u16(this + BMP_BIT_COUNT);
        let height = e.mem.u32(this + BMP_HEIGHT);
        let mut row_bytes = e
            .mem
            .u32(e.mem.u32(data + 0x54))
            .wrapping_mul(e.mem.u32(data + 0x64));
        let total = ((u32::from(bits)
            .wrapping_mul(e.mem.u32(this + BMP_WIDTH))
            .wrapping_add(0x1f)
            >> 3)
            & 0x1fff_fffc)
            .wrapping_mul(height);
        let bottom_up = e.mem.u8(this + BMP_BOTTOM_UP) != 0;
        if bits == 4 {
            let width = e.mem.u32(this + BMP_WIDTH);
            let half = (width >> 1).wrapping_add(width & 1);
            let pad = if half & 3 == 0 { 0 } else { 4 - (half & 3) };
            let size = half.wrapping_add(pad);
            let buffer = e.call(ALLOCATE_BYTES, &args![size]).u32();
            let row = if bottom_up {
                let level_height = e.mem.u32(e.mem.u32(data + 0x58));
                let row = level_height
                    .wrapping_sub(1)
                    .wrapping_mul(row_bytes)
                    .wrapping_add(first_row(e, data));
                row_bytes = row_bytes.wrapping_neg();
                row
            } else {
                first_row(e, data)
            };
            let mut row = row;
            let mut i = 0u32;
            while i < e.mem.u32(this + BMP_HEIGHT) {
                stream_read(e, stream_address, buffer, size, frame + 0x18, 1);
                let mut out = row;
                for k in 0..half {
                    let byte = e.mem.u8(buffer.wrapping_add(k));
                    e.mem.set_u8(out, byte >> 4);
                    let byte = e.mem.u8(buffer.wrapping_add(k));
                    e.mem.set_u8(out.wrapping_add(1), byte & 0xf);
                    out = out.wrapping_add(2);
                }
                row = row.wrapping_add(row_bytes);
                i += 1;
            }
            e.call(NI_FREE, &args![buffer]);
        } else if bottom_up {
            let mut row = height
                .wrapping_sub(1)
                .wrapping_mul(row_bytes)
                .wrapping_add(first_row(e, data));
            let pad = row_bytes & 3;
            if pad != 0 {
                e.mem.set_u32(frame + 0x10, 4 - pad);
            }
            let mut i = 0u32;
            while i < e.mem.u32(this + BMP_HEIGHT) {
                stream_read(e, stream_address, row, row_bytes, frame + 4, 1);
                if pad != 0 {
                    let pad = e.mem.u32(frame + 0x10);
                    stream_read(e, stream_address, frame + 0x18, pad, frame + 4, 1);
                }
                i += 1;
                row = row.wrapping_sub(row_bytes);
            }
        } else if row_bytes & 3 != 0 {
            e.mem.set_u32(frame + 0x10, 4 - (row_bytes & 3));
            let mut row = first_row(e, data);
            let mut i = 0u32;
            while i < e.mem.u32(this + BMP_HEIGHT) {
                stream_read(e, stream_address, row, row_bytes, frame + 4, 1);
                let pad = e.mem.u32(frame + 0x10);
                stream_read(e, stream_address, frame + 0x18, pad, frame + 4, 1);
                i += 1;
                row = row.wrapping_add(row_bytes);
            }
        } else {
            let start = first_row(e, data);
            stream_read(e, stream_address, start, total, frame + 4, 1);
        }
        let swap = e
            .call(
                PIXEL_FORMAT_EQUALS,
                &args![this + BMP_PIXEL_FORMAT, TRUE_COLOUR_FORMAT],
            )
            .u8()
            != 0
            || e.call(
                PIXEL_FORMAT_EQUALS,
                &args![this + BMP_PIXEL_FORMAT, TRUE_COLOUR_32BIT_FORMAT],
            )
            .u8()
                != 0;
        if swap {
            let pixels = e
                .mem
                .u32(this + BMP_HEIGHT)
                .wrapping_mul(e.mem.u32(this + BMP_WIDTH));
            let mut pixel = first_row(e, data);
            let stride = e.mem.u32(data + 0x64);
            for _ in 0..pixels {
                let first = e.mem.u8(pixel);
                let third = e.mem.u8(pixel.wrapping_add(2));
                e.mem.set_u8(pixel, third);
                e.mem.set_u8(pixel.wrapping_add(2), first);
                pixel = pixel.wrapping_add(stride);
            }
        }
        let section = e.mem.u32(frame + 0x20);
        e.call(LEAVE_CRITICAL_SECTION, &args![section]);
        Ptr::new(data)
    })
}
