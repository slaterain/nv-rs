use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn walk(e: &mut Engine, plane: PlaneCommands, error_line: u32, this: u32, state: u32, code: u32) {
    e.with_stack(FRAME_SIZE + 4, |e, frame| {
        let frame = frame.addr();
        let record = frame + FRAME_RECORD;
        e.mem.set_u32(frame + FRAME_THIS, this);
        let mut s = state;
        let mut c = code;
        loop {
            let op = byte(e, c);
            match op {
                0 => return,
                1..=4 => c = c.wrapping_add(4),
                5 => c = c.wrapping_add(byte(e, c + 1) + 2),
                6 => c = c.wrapping_add(big_endian(e, c + 1, 2) + 3),
                7 => c = c.wrapping_add(big_endian(e, c + 1, 3) + 4),
                9..=11 => {
                    let (value, length) = match op {
                        9 => (byte(e, c + 1), 2),
                        10 => (big_endian(e, c + 1, 2), 3),
                        _ => (big_endian(e, c + 1, 4), 5),
                    };
                    if s != record {
                        copy_state(e, s, record);
                        s = record;
                    }
                    let first = if op == 11 {
                        value
                    } else {
                        e.mem.u32(record).wrapping_add(value)
                    };
                    e.mem.set_u32(record, first);
                    c = c.wrapping_add(length);
                }
                0x10..=0x1c => match plane {
                    PlaneCommands::Both => {
                        let skip = byte(e, c + 3);
                        let this = e.mem.u32(frame + FRAME_THIS);
                        walk(e, plane, error_line, this, s, c + 4);
                        c = c.wrapping_add(4).wrapping_add(skip);
                    }
                    PlaneCommands::Far => c = c.wrapping_add(byte(e, c + 3) + 4),
                    PlaneCommands::Near => c = c.wrapping_add(4),
                },
                0x20..=0x22 => match plane {
                    PlaneCommands::Both => {
                        let skip = byte(e, c + 2);
                        let this = e.mem.u32(frame + FRAME_THIS);
                        walk(e, plane, error_line, this, s, c + 3);
                        c = c.wrapping_add(3).wrapping_add(skip);
                    }
                    PlaneCommands::Far => c = c.wrapping_add(byte(e, c + 2) + 3),
                    PlaneCommands::Near => c = c.wrapping_add(3),
                },
                0x23..=0x25 => match plane {
                    PlaneCommands::Both => {
                        let near = big_endian(e, c + 3, 2);
                        let far = big_endian(e, c + 5, 2);
                        let this = e.mem.u32(frame + FRAME_THIS);
                        walk(e, plane, error_line, this, s, c.wrapping_add(7).wrapping_add(near));
                        c = c.wrapping_add(7).wrapping_add(far);
                    }
                    PlaneCommands::Far => {
                        c = c.wrapping_add(big_endian(e, c + 5, 2)).wrapping_add(7);
                    }
                    PlaneCommands::Near => {
                        c = c.wrapping_add(big_endian(e, c + 3, 2)).wrapping_add(7);
                    }
                },
                0x26..=0x28 => c = c.wrapping_add(3),
                0x29..=0x2b => c = c.wrapping_add(7),
                0x30..=0x53 => {
                    let id = match op {
                        0x30..=0x4f => op - 0x30,
                        0x50 => byte(e, c + 1),
                        0x51 => big_endian(e, c + 1, 2),
                        0x52 => big_endian(e, c + 1, 3),
                        _ => {

                            (byte(e, c + 1) << 8)
                                .wrapping_add(byte(e, c + 2))
                                .wrapping_shl(16)
                                .wrapping_add(byte(e, c + 4))
                                .wrapping_add(byte(e, c + 3) << 8)
                        }
                    };
                    let this = e.mem.u32(frame + FRAME_THIS);
                    let id = id.wrapping_add(e.mem.u32(s));
                    let array = e.mem.u32(this);
                    append_hit(e, array, id);
                    return;
                }
                0x60..=0x6b => {
                    let (value, length) = match op {
                        0x60..=0x63 => (byte(e, c + 1), 2),
                        0x64..=0x67 => (big_endian(e, c + 1, 2), 3),
                        _ => (big_endian(e, c + 1, 4), 5),
                    };
                    e.mem.set_u32(frame + 8 + 4 * (op & 3), value);
                    c = c.wrapping_add(length);
                    let kept = e.mem.u32(frame + 8);
                    if s != record {
                        copy_state(e, s, record);
                        s = record;
                    }
                    e.mem.set_u32(frame + 8, kept);
                }
                _ => {
                    let stream = frame + FRAME_STREAM;
                    let buffer = frame + FRAME_BUFFER;
                    typed_call!(FAMILY,0x00cb_1600, crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(e, Ptr::new(stream), buffer, 0x200u32));
                    typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(stream), Ptr::new(CORRUPTED_TEXT)));
                    let reporter: u32 = e.global(ERROR_REPORTER);
                    let wanted_break = e
                        .vcall(
                            reporter,
                            0xc,
                            &args![3u32, CORRUPTED_ID, buffer, ERROR_FILE, error_line],
                        )
                        .u32();
                    if wanted_break != 0 {
                        panic!(
                            "the exe's INT3 trap (the error reporter asked for a break), command {op:#x}"
                        );
                    }
                    typed_call!(FAMILY,0x00cc_00e0, crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(e, Ptr::new(stream)));
                }
            }
        }
    });
}
const CORRUPTED_ID: u32 = 0x1298_fedd;
const CORRUPTED_TEXT: u32 = 0x010d_5100;
const ERROR_FILE: u32 = 0x010e_d074;
const ERROR_REPORTER: u32 = 0x0126_8360;
const FRAME_BUFFER: u32 = 0x1c;
const FRAME_RECORD: u32 = 4;
const FRAME_SIZE: u32 = 0x21c;
const FRAME_STREAM: u32 = 0x10;
const FRAME_THIS: u32 = 0xc;
pub(crate) fn append_hit(e: &mut Engine, array: u32, id: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    e.mem.set_u32(data.wrapping_add(size.wrapping_mul(4)), id);
}
pub(crate) fn big_endian(e: &Engine, at: u32, count: u32) -> u32 {
    (0..count).fold(0u32, |acc, i| (acc << 8).wrapping_add(byte(e, at + i)))
}
pub(crate) fn byte(e: &Engine, at: u32) -> u32 {
    u32::from(e.mem.u8(at))
}
pub(crate) fn copy_state(e: &mut Engine, from: u32, to: u32) {
    let first = e.mem.u32(from);
    let second = e.mem.u32(from + 4);
    e.mem.set_u32(to, first);
    e.mem.set_u32(to + 4, second);
}
// Typed from 00e65ee0
pub fn a_property_makes_the_local_record_current(e: &mut Engine, this: Ptr, state: Ptr, code: Ptr) {
    walk(
        e,
        PlaneCommands::Both,
        0x71,
        this.addr(),
        state.addr(),
        code.addr(),
    );
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum PlaneCommands {
    Both,
    Far,
    Near,
}
// Typed from 00e66290
pub fn walk_far_subtree(e: &mut Engine, this: Ptr, state: Ptr, code: Ptr) {
    walk(
        e,
        PlaneCommands::Far,
        0xd3,
        this.addr(),
        state.addr(),
        code.addr(),
    );
}
// Typed from 00e66600
pub fn walk_near_subtree(e: &mut Engine, this: Ptr, state: Ptr, code: Ptr) {
    walk(
        e,
        PlaneCommands::Near,
        0x131,
        this.addr(),
        state.addr(),
        code.addr(),
    );
}
