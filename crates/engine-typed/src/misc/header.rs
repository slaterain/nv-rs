//! The save file's header: the magic string, a header size, a 0x40-byte name block, the
//! screenshot's width and height, the player's name and title, the level, the location name, the
//! play time and the screenshot's pixels; and the readers of it.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// The global pointer to the magic string every save file starts with.
const HEADER_MAGIC: u32 = 0x011a_2224;
/// The global pointer to the save/load manager object (`011de134`).
const SAVE_LOAD_MANAGER: u32 = 0x011d_e134;
/// The global pointer to the player character.
const PLAYER_POINTER: u32 = 0x011d_ea3c;
/// `00408b20`: compares two strings (cdecl: both strings; 0 when equal).
const STRCMP: u32 = 0x0040_8b20;
/// `00403d30` and `00ec61c0`: fill a buffer with a byte (cdecl: buffer, byte, count).
const MEMSET_SMALL: u32 = 0x0040_3d30;
/// `00406d30`: copies a string into a sized buffer (destination, size, source).
/// `00406d50`: appends (same arguments).
const STRING_COPY: u32 = 0x0040_6d30;
const STRING_APPEND: u32 = 0x0040_6d50;
/// `BGSSaveGameBuffer::BGSSaveGameBuffer` (0x18 bytes) and its destructor.
const WRITER_CONSTRUCT: u32 = 0x0086_5bd0;
const WRITER_DESTRUCT: u32 = 0x0086_5c10;
/// `BGSSaveGameBuffer::Save`: `(writer, file)`.
const WRITER_SAVE: u32 = 0x0086_5c40;
/// The writer's data and string savers: `(writer, pointer, size, flag)` and `(writer, text, flag)`.
const WRITER_SAVE_DATA: u32 = 0x0086_5e50;
const WRITER_SAVE_STRING: u32 = 0x0086_5e70;
/// `BGSSaveLoadFile::Write`/`Read`/`GetFilePosition`/`SeekSet`/`SeekCurrent`.
const FILE_WRITE: u32 = 0x0084_6330;
const FILE_READ: u32 = 0x0084_6300;
const FILE_POSITION: u32 = 0x0084_6400;
const FILE_SEEK_SET: u32 = 0x0084_6440;
const FILE_SEEK_CURRENT: u32 = 0x0084_6490;
/// `BGSLoadGameBuffer`'s constructor, `Load` (attach a file), the raw reader, `LoadString` and
/// the destructor.
const READER_CONSTRUCT: u32 = 0x0086_46b0;
const READER_ATTACH: u32 = 0x0086_4740;
const READER_LOAD_RAW: u32 = 0x0086_4980;
const READER_LOAD_STRING: u32 = 0x0086_49a0;
const READER_DESTRUCT: u32 = 0x0086_46f0;
/// The header size the readers treat specially.
const FULL_HEADER_SIZE: u32 = 0x30;
/// `00424940` (byte at `+0xc` of the manager): set when no real screenshot is taken.
const NO_SCREENSHOT_FLAG: u32 = 0x0042_4940;
/// `004dc200` / `004dc1f0`: two integers whose ratio decides the size of the screenshot.
const SCREEN_NUMERATOR: u32 = 0x004d_c200;
const SCREEN_DENOMINATOR: u32 = 0x004d_c1f0;
/// The `double` the ratio is compared with (`0101de30`).
const RATIO_LIMIT: u32 = 0x0101_de30;
/// `BGSSaveLoadManager::GetPlayerLocationName` and `GetPlayTimeString`.
const GET_LOCATION_NAME: u32 = 0x0085_1b40;
const GET_PLAY_TIME: u32 = 0x0085_1bf0;
/// The player's name, the player's karmic title and a 16-bit value of the actor.
const PLAYER_NAME: u32 = 0x0055_d520;
const PLAYER_LEVEL: u32 = 0x0087_f9f0;
/// The settings whose strings start the 0x40-byte block and the path of the screenshot, and the
/// setting object tested for a path.
const GAME_NAME_SETTING: u32 = 0x011c_3cb4;
const SCREENSHOT_DIRECTORY_SETTING: u32 = 0x011c_3f74;
const SCREENSHOT_ENABLED_SETTING: u32 = 0x011d_e2fc;
/// The string appended after the file name in the screenshot path.
const SCREENSHOT_EXTENSION: u32 = 0x0107_f794;
/// `TakeSaveGameScreenShot`: `(width pointer, height pointer, path)`; returns the pixel data.
const TAKE_SCREENSHOT: u32 = 0x0087_8f60;
/// A string constant (`01018348`) the entry gets in place of the 0x40-byte block when the text
/// at the reader's position starts with a bar.
const DEFAULT_NAME: u32 = 0x0101_8348;

/// The size of a screen-size screenshot is 0x200 by 0x200 when the ratio is below the limit,
/// else 0x1b0 by 0x1b0.
const LARGE_SIZE: u32 = 0x200;
const SMALL_SIZE: u32 = 0x1b0;

// Offsets in the frame `SaveHeader` keeps its locals in.
const FRAME_WRITER: u32 = 0x000;
const FRAME_VERSION_WORD: u32 = 0x020;
const FRAME_WIDTH: u32 = 0x024;
const FRAME_HEIGHT: u32 = 0x028;
const FRAME_MANAGER_WORD: u32 = 0x02c;
const FRAME_LEVEL_WORD: u32 = 0x030;
const FRAME_NAME_BLOCK: u32 = 0x040;
const FRAME_PATH: u32 = 0x080;
const FRAME_LOCATION: u32 = 0x200;
const FRAME_PLAY_TIME: u32 = 0x320;
const FRAME_SIZE: u32 = 0x440;

/// The text capacity of the path, location and play-time buffers.
const TEXT_SIZE: u32 = 0x104;

// Typed from 0084d4b0
/// `BGSSaveLoadHeader::SaveHeader` (Xbox PDB): writes the header of the save file `file`.
///
/// It writes the magic string, then through a `BGSSaveGameBuffer` the header size (0x30), the
/// 0x40-byte name block, the screenshot's width and height (0x200 square when the screen
/// ratio is below the limit at `0101de30`, else 0x1b0), the manager's word, the player's name
/// and title, the player's 16-bit value, the location name and the play time; the buffer is
/// then saved to the file, followed by the screenshot's pixels (`width * height * 3` bytes; a
/// null buffer when the manager's byte `00424940` is set, in which case no screenshot is taken
/// and the height is scaled by the ratio).
pub fn bgssaveloadheader_save_header(e: &mut Engine, file: Ptr) {
    let magic = e.global::<u32>(HEADER_MAGIC);
    let length = typed_call!(
        crate::crt::FAMILY,
        0x00ec_6130,
        crate::crt::string::strlen(e, magic)
    );
    e.call(FILE_WRITE, &args![file, magic, length]);
    e.with_stack(FRAME_SIZE, |e, frame| {
        let base = frame.addr();
        let writer = base + FRAME_WRITER;
        e.call(WRITER_CONSTRUCT, &args![writer]);
        let manager = e.global::<u32>(SAVE_LOAD_MANAGER);
        let save_data = |e: &mut Engine, address: u32, size: u32| {
            e.call(WRITER_SAVE_DATA, &args![writer, address, size, 0u32]);
        };

        let version = typed_call!(
            crate::scene::FAMILY,
            0x0066_d730,
            crate::scene::tree_collision::capsule_info_size(e, Ptr::new(manager))
        );
        e.mem.set_u32(base + FRAME_VERSION_WORD, version);
        save_data(e, base + FRAME_VERSION_WORD, 4);

        let name_block = base + FRAME_NAME_BLOCK;
        e.call(MEMSET_SMALL, &args![name_block, 0u32, 0x40u32]);
        let game_name = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, GAME_NAME_SETTING)
        );
        e.call(STRING_APPEND, &args![name_block, 0x40u32, game_name]);
        save_data(e, name_block, 0x40);

        let numerator = e.call(SCREEN_NUMERATOR, &[]).i32();
        let denominator = e.call(SCREEN_DENOMINATOR, &[]).i32();
        let ratio = f64::from(numerator) / f64::from(denominator);
        let limit: f64 = e.global(RATIO_LIMIT);
        let size = if ratio < limit {
            LARGE_SIZE
        } else {
            SMALL_SIZE
        };
        e.mem.set_u32(base + FRAME_WIDTH, size);
        e.mem.set_u32(base + FRAME_HEIGHT, size);

        let path = base + FRAME_PATH;
        e.mem.set_u8(path, 0);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(e, path + 1, 0, 0x103)
        );
        let enabled = typed_call!(
            crate::game_update::FAMILY,
            0x0040_8d60,
            crate::game_update::readers::setting_byte(e, SCREENSHOT_ENABLED_SETTING)
        );
        if e.mem.u8(enabled) != 0 {
            let directory = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, SCREENSHOT_DIRECTORY_SETTING)
            );
            e.call(STRING_COPY, &args![path, TEXT_SIZE, directory]);
            let name = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, file));
            e.call(STRING_APPEND, &args![path, TEXT_SIZE, name]);
            e.call(STRING_APPEND, &args![path, TEXT_SIZE, SCREENSHOT_EXTENSION]);
        }

        let mut pixel_data = 0u32;
        if e.call(NO_SCREENSHOT_FLAG, &args![manager]).u8() == 0 {
            pixel_data = e
                .call(
                    TAKE_SCREENSHOT,
                    &args![base + FRAME_WIDTH, base + FRAME_HEIGHT, path],
                )
                .u32();
        } else {
            let numerator = e.call(SCREEN_NUMERATOR, &[]).i32();
            let denominator = e.call(SCREEN_DENOMINATOR, &[]).i32();
            let ratio = crate::native::to_float(f64::from(numerator) / f64::from(denominator));
            let height = e.mem.i32(base + FRAME_HEIGHT);
            let scaled = typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, f64::from(height) * f64::from(ratio))
            );
            e.mem
                .set_u32(base + FRAME_HEIGHT, crate::crt::low_word(scaled));
        }
        save_data(e, base + FRAME_WIDTH, 4);
        save_data(e, base + FRAME_HEIGHT, 4);

        let manager_word = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, manager));
        e.mem.set_u32(base + FRAME_MANAGER_WORD, manager_word);
        save_data(e, base + FRAME_MANAGER_WORD, 4);

        let player = e.global::<u32>(PLAYER_POINTER);
        let player_name = e.call(PLAYER_NAME, &args![player]).u32();
        e.call(WRITER_SAVE_STRING, &args![writer, player_name, 0u32]);
        let title = typed_call!(
            crate::forms::FAMILY,
            0x0047_e0e0,
            crate::forms::actor_base_data::karmic_title(e, player)
        );
        e.call(WRITER_SAVE_STRING, &args![writer, title, 0u32]);
        let level = e.call(PLAYER_LEVEL, &args![player]).u16();
        e.mem.set_u32(base + FRAME_LEVEL_WORD, u32::from(level));
        save_data(e, base + FRAME_LEVEL_WORD, 4);

        let location = base + FRAME_LOCATION;
        e.call(GET_LOCATION_NAME, &args![manager, location]);
        e.call(WRITER_SAVE_STRING, &args![writer, location, 0u32]);
        let play_time = base + FRAME_PLAY_TIME;
        e.call(GET_PLAY_TIME, &args![manager, play_time, 1u32]);
        e.call(WRITER_SAVE_STRING, &args![writer, play_time, 0u32]);

        e.call(WRITER_SAVE, &args![writer, file]);

        let width = e.mem.u32(base + FRAME_WIDTH);
        let height = e.mem.u32(base + FRAME_HEIGHT);
        let byte_count = width.wrapping_mul(height).wrapping_mul(3);
        if e.call(NO_SCREENSHOT_FLAG, &args![manager]).u8() == 0 {
            let pixels = typed_call!(
                crate::facegen::FAMILY,
                0x0064_dac0,
                crate::facegen::image::pixel_bytes(e, pixel_data, 0, 0)
            );
            e.call(FILE_WRITE, &args![file, pixels, byte_count]);
        } else {
            e.call(FILE_WRITE, &args![file, 0u32, byte_count]);
        }
        if pixel_data != 0 {
            // The pixel data object's deleting destructor (vtable slot 0).
            e.vcall(pixel_data, 0, &args![1u32]);
        }
        e.call(WRITER_DESTRUCT, &args![writer]);
    });
}

// Typed from 0084d8c0
/// `BGSSaveLoadHeader::LoadHeader` (Xbox PDB): reads the header of the save file `file`.
/// Returns 0 when the file gives no bytes for the magic string, -1 when the magic string
/// differs, else the header size read (then `file` has been moved past the screenshot's
/// pixels).
///
/// A header of size 0x30 has its 0x40-byte block read only when the text right after the
/// reader's current position (+4) is not `'|'`; any other size always reads the block. The
/// width and height are read, the pixels skipped (`width * height * 3` bytes, `SeekCurrent`).
pub fn bgssaveloadheader_load_header(e: &mut Engine, file: Ptr) -> u32 {
    let magic = e.global::<u32>(HEADER_MAGIC);
    e.with_stack(0x110, |e, buffer| {
        e.mem.set_u8(buffer.addr(), 0);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(e, buffer.addr() + 1, 0, 0x103)
        );
        let length = typed_call!(
            crate::crt::FAMILY,
            0x00ec_6130,
            crate::crt::string::strlen(e, magic)
        );
        let read = e.call(FILE_READ, &args![file, buffer, length]).u32();
        if read == 0 {
            return 0;
        }
        if e.call(STRCMP, &args![buffer, magic]).u32() != 0 {
            return u32::MAX;
        }
        e.with_stack(0x10, |e, reader| {
            e.call(READER_CONSTRUCT, &args![reader]);
            e.call(READER_ATTACH, &args![reader, file]);
            e.with_stack(0x80, |e, scratch| {
                let header_size = scratch.addr();
                let name_block = scratch.addr() + 0x10;
                let width = scratch.addr() + 0x8;
                let height = scratch.addr() + 0xc;
                e.call(READER_LOAD_RAW, &args![reader, header_size, 4u32]);
                if e.mem.u32(header_size) == FULL_HEADER_SIZE {
                    let current = typed_call!(FAMILY, 0x0084_da90, fn_0084da90(e, reader.cast()));
                    if e.mem.i8(current.wrapping_add(4)) != 0x7c {
                        e.call(READER_LOAD_RAW, &args![reader, name_block, 0x40u32]);
                    }
                } else {
                    e.call(READER_LOAD_RAW, &args![reader, name_block, 0x40u32]);
                }
                e.call(READER_LOAD_RAW, &args![reader, width, 4u32]);
                e.call(READER_LOAD_RAW, &args![reader, height, 4u32]);
                let pixel_bytes = e
                    .mem
                    .u32(width)
                    .wrapping_mul(e.mem.u32(height))
                    .wrapping_mul(3);
                e.call(FILE_SEEK_CURRENT, &args![file, pixel_bytes]);
                let size = e.mem.u32(header_size);
                e.call(READER_DESTRUCT, &args![reader]);
                size
            })
        })
    })
}

/// `BGSLoadGameBuffer`'s buffer pointer (+4) and position (+0xc).
const READER_BUFFER: u32 = 4;
const READER_POSITION: u32 = 0xc;

// Typed from 0084da90
/// The reader's current position as an address: the buffer pointer (`+4`) plus the position
/// (`+0xc`).
pub fn fn_0084da90(e: &mut Engine, this: Ptr) -> u32 {
    let buffer = e.mem.u32(this.addr().wrapping_add(READER_BUFFER));
    let position = e.mem.u32(this.addr().wrapping_add(READER_POSITION));
    buffer.wrapping_add(position)
}

// Typed from 0084dab0
/// Fills the list entry `entry` from the header of the save file `file` (cdecl): the same
/// reads as `LoadHeader` (the file starts at its beginning, the magic string is checked and
/// nothing happens if it differs), each field handed to one of the entry's setters. The names
/// of those setters are not known.
pub fn fn_0084dab0(e: &mut Engine, file: Ptr, entry: Ptr) {
    e.call(FILE_SEEK_SET, &args![file, 0u32]);
    let magic = e.global::<u32>(HEADER_MAGIC);
    e.with_stack(0x110, |e, buffer| {
        e.mem.set_u8(buffer.addr(), 0);
        let length = typed_call!(
            crate::crt::FAMILY,
            0x00ec_6130,
            crate::crt::string::strlen(e, magic)
        );
        e.call(FILE_READ, &args![file, buffer, length]);
        if e.call(STRCMP, &args![buffer, magic]).u32() != 0 {
            return;
        }
        e.with_stack(0x10, |e, reader| {
            e.call(READER_CONSTRUCT, &args![reader]);
            e.call(READER_ATTACH, &args![reader, file]);
            e.with_stack(0x80, |e, scratch| {
                let header_size = scratch.addr();
                let width = scratch.addr() + 0x4;
                let height = scratch.addr() + 0x8;
                let third_word = scratch.addr() + 0xc;
                let fourth_word = scratch.addr() + 0x10;
                let name_block = scratch.addr() + 0x20;
                e.call(READER_LOAD_RAW, &args![reader, header_size, 4u32]);
                let size = e.mem.u32(header_size);
                e.call(0x0040_e500, &args![entry, size]);
                if size == FULL_HEADER_SIZE {
                    let current = typed_call!(FAMILY, 0x0084_da90, fn_0084da90(e, reader.cast()));
                    if e.mem.i8(current.wrapping_add(4)) == 0x7c {
                        typed_call!(
                            FAMILY,
                            0x0084_dd70,
                            entry_set_name_block(e, entry, DEFAULT_NAME)
                        );
                    } else {
                        e.call(READER_LOAD_RAW, &args![reader, name_block, 0x40u32]);
                        typed_call!(
                            FAMILY,
                            0x0084_dd70,
                            entry_set_name_block(e, entry, name_block)
                        );
                    }
                } else {
                    e.call(READER_LOAD_RAW, &args![reader, name_block, 0x40u32]);
                    typed_call!(
                        FAMILY,
                        0x0084_dd70,
                        entry_set_name_block(e, entry, name_block)
                    );
                }
                e.call(READER_LOAD_RAW, &args![reader, width, 4u32]);
                e.call(READER_LOAD_RAW, &args![reader, height, 4u32]);
                e.mem.set_u32(third_word, 0);
                e.call(READER_LOAD_RAW, &args![reader, third_word, 4u32]);
                let third = e.mem.u32(third_word);
                e.call(0x0040_3550, &args![entry, third]);
                let text = e.call(READER_LOAD_STRING, &args![reader, 0u32]).u32();
                e.call(0x0041_fd00, &args![entry, text]);
                let text = e.call(READER_LOAD_STRING, &args![reader, 0u32]).u32();
                e.call(0x0043_7730, &args![entry, text]);
                // 0084dca8: CMP [size],0x2f / JLE, a signed test of the word as it is in memory.
                if e.mem.i32(header_size) > 0x2f {
                    e.mem.set_u32(fourth_word, 0);
                    e.call(READER_LOAD_RAW, &args![reader, fourth_word, 4u32]);
                    let fourth = e.mem.u32(fourth_word);
                    e.call(0x0050_f9a0, &args![entry, fourth]);
                }
                let text = e.call(READER_LOAD_STRING, &args![reader, 0u32]).u32();
                e.call(0x0060_0ab0, &args![entry, text]);
                let text = e.call(READER_LOAD_STRING, &args![reader, 0u32]).u32();
                e.call(0x0098_4f60, &args![entry, text]);
                let width_value = e.mem.u32(width);
                e.call(0x0050_f9c0, &args![entry, width_value]);
                let height_value = e.mem.u32(height);
                e.call(0x0070_37c0, &args![entry, height_value]);
                let position = e.call(FILE_POSITION, &args![file]).u32();
                e.call(0x0061_cc40, &args![entry, position]);
                e.call(READER_DESTRUCT, &args![reader]);
            });
        });
    });
}

// Typed from 0084dd70
/// Copies the text `source` into the entry's 0x40-byte block at `+0x3c` (`00406d30`:
/// destination, size, source).
pub fn entry_set_name_block(e: &mut Engine, this: Ptr, source: u32) {
    e.call(
        STRING_COPY,
        &args![this.addr().wrapping_add(0x3c), 0x40u32, source],
    );
}

/// The 0x44 bytes `LoadHeaderScreenshot` copies for the image format description
/// (`011aa2e8`).
const IMAGE_FORMAT: u32 = 0x011a_a2e8;
/// The size of that description in bytes.
const IMAGE_FORMAT_SIZE: u32 = 0x44;
/// The size of the image object `LoadHeaderScreenshot` allocates.
const IMAGE_OBJECT_SIZE: u32 = 0x74;
/// `00a7c190`: constructs the image object in place (five stack words: width, height, the
/// format description, 1, 1).
const IMAGE_CONSTRUCT: u32 = 0x00a7_c190;
/// `004f31d0`: constructs a three-word record (thiscall).
const RECORD_CONSTRUCT: u32 = 0x004f_31d0;
/// `00438170`: constructs a fixed string from a text (one stack word); `0043b1b0`: its text;
/// `004381b0`: its destructor.
const FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;
const FIXED_STRING_TEXT: u32 = 0x0043_b1b0;
const FIXED_STRING_DESTRUCT: u32 = 0x0043_81b0;
/// The text handed to the fixed string (`0107f79c`).
const IMAGE_NAME: u32 = 0x0107_f79c;
/// `00a5ff10`: cdecl `(image object, name text, record)`.
const IMAGE_FINISH: u32 = 0x00a5_ff10;

// Typed from 0084dda0
/// `BGSSaveLoadHeader::LoadHeaderScreenshot` (Xbox PDB), cdecl with four stack words: moves
/// `file` to `position`, builds an image object of `width` by `height` (`00a7c190`), reads
/// `width * height * 3` bytes of pixels into it and finishes it (`00a5ff10`) with a record
/// `{2, 0, 0}` and the fixed string made from the text at `0107f79c`; returns what that
/// returns.
pub fn load_header_screenshot(
    e: &mut Engine,
    file: Ptr,
    position: u32,
    width: u32,
    height: u32,
) -> u32 {
    e.call(FILE_SEEK_SET, &args![file, position]);
    e.with_stack(0x80, |e, frame| {
        let format = frame.addr();
        let record = frame.addr() + 0x50;
        let name = frame.addr() + 0x60;
        let description = e.mem.bytes(IMAGE_FORMAT, IMAGE_FORMAT_SIZE);
        e.mem.write(format, &description);
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, IMAGE_OBJECT_SIZE)
        );
        let image = if block != 0 {
            e.call(
                IMAGE_CONSTRUCT,
                &args![block, width, height, format, 1u32, 1u32],
            )
            .u32()
        } else {
            0
        };
        let pixels = typed_call!(
            crate::facegen::FAMILY,
            0x0064_dac0,
            crate::facegen::image::pixel_bytes(e, image, 0, 0)
        );
        let byte_count = width.wrapping_mul(height).wrapping_mul(3);
        e.call(FILE_READ, &args![file, pixels, byte_count]);
        e.call(RECORD_CONSTRUCT, &args![record]);
        e.mem.set_u32(record, 2);
        e.mem.set_u32(record + 4, 0);
        e.mem.set_u32(record + 8, 0);
        e.call(FIXED_STRING_CONSTRUCT, &args![name, IMAGE_NAME]);
        let text = e.call(FIXED_STRING_TEXT, &args![name]).u32();
        let result = e.call(IMAGE_FINISH, &args![image, text, record]).u32();
        e.call(FIXED_STRING_DESTRUCT, &args![name]);
        result
    })
}

/// This module's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0084_d4b0, bgssaveloadheader_save_header(Ptr)),
        entry!(0x0084_d8c0, bgssaveloadheader_load_header(Ptr) -> u32),
        entry!(0x0084_da90, fn_0084da90(Ptr) -> u32),
        entry!(0x0084_dab0, fn_0084dab0(Ptr, Ptr)),
        entry!(0x0084_dd70, entry_set_name_block(Ptr, u32)),
        entry!(
            0x0084_dda0,
            load_header_screenshot(Ptr, u32, u32, u32) -> u32
        ),
    ]
}
