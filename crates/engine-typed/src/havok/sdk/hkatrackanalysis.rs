use engine_core::prelude::*;
const LOGGER: u32 = 0x0126_8360;
const LOG_CATEGORY_ID: u32 = 0x4324_34a4;
const REPORT_BUFFER_AT: u32 = 0xc;
const REPORT_BUFFER_SIZE: u32 = 0x200;
const REPORT_FRAME_SIZE: u32 = 0x20c;
const STREAM_DROP: u32 = 0x00cc_00e0;
const STREAM_FLOAT: u32 = 0x00cc_0320;
const STREAM_INIT: u32 = 0x00cb_1600;
const STREAM_TEXT: u32 = 0x00cc_01c0;
const STREAM_UNSIGNED: u32 = 0x00cc_02d0;
const TEXT_CATEGORY: u32 = 0x010e_c758;
const TEXT_CLEAR_POSITION: u32 = 0x010e_c6b4;
const TEXT_CLEAR_ROTATION: u32 = 0x010e_c69c;
const TEXT_CLEAR_SCALE: u32 = 0x010e_c688;
const TEXT_DYNAMIC_FLOAT: u32 = 0x010e_c630;
const TEXT_DYNAMIC_POSITION: u32 = 0x010e_c670;
const TEXT_DYNAMIC_ROTATION: u32 = 0x010e_c658;
const TEXT_DYNAMIC_SCALE: u32 = 0x010e_c644;
const TEXT_REDUNDANCY: u32 = 0x010e_c624;
const TEXT_STATIC_FLOAT: u32 = 0x010e_c6cc;
const TEXT_STATIC_POSITION: u32 = 0x010e_c70c;
const TEXT_STATIC_ROTATION: u32 = 0x010e_c6f4;
const TEXT_STATIC_SCALE: u32 = 0x010e_c6e0;
const TEXT_TOTAL: u32 = 0x010e_c74c;
fn report_line(e: &mut Engine, buffer: u32, line: u32) {
    let logger = e.mem.u32(LOGGER);
    e.vcall(
        logger,
        0xc,
        &args![0u32, 0xffff_ffffu32, buffer, TEXT_SOURCE_PATH, line],
    );
}
const TEXT_SOURCE_PATH: u32 = 0x010e_c724;
fn copy_row(
    e: &mut Engine,
    source: u32,
    row: u32,
    (first, stride): (u32, u32),
    (frames, row_length): (u32, u32),
) {
    for frame in 0..frames {
        let index = first.wrapping_add(frame.wrapping_mul(stride));
        let bits = e.mem.u32(source.wrapping_add(index.wrapping_mul(4)));
        e.mem.set_u32(
            row.wrapping_add(frame.wrapping_mul(4)),
            x87_quiet_bits(bits),
        );
    }
    let last = first.wrapping_add(frames.wrapping_sub(1).wrapping_mul(stride));
    let mut frame = frames;
    while frame < row_length {
        let bits = e.mem.u32(source.wrapping_add(last.wrapping_mul(4)));
        e.mem.set_u32(
            row.wrapping_add(frame.wrapping_mul(4)),
            x87_quiet_bits(bits),
        );
        frame += 1;
    }
}
// Typed from 00e4e660
pub fn analysis_stats_display_report(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    e.with_stack(REPORT_FRAME_SIZE, |e, frame| {
        let stream = frame.addr();
        let buffer = stream + REPORT_BUFFER_AT;
        let logger = e.mem.u32(LOGGER);
        e.vcall(logger, 0x1c, &args![LOG_CATEGORY_ID, TEXT_CATEGORY]);

        let total = e.mem.u32(this + 0x30).wrapping_add(e.mem.u32(this + 0x2c));
        let mut lines: Vec<(u32, u32, u32)> = vec![(TEXT_TOTAL, total, 0x2f)];
        for (text, at, line) in [
            (TEXT_STATIC_POSITION, 0x0, 0x30),
            (TEXT_STATIC_ROTATION, 0x4, 0x31),
            (TEXT_STATIC_SCALE, 0x8, 0x32),
            (TEXT_STATIC_FLOAT, 0xc, 0x33),
            (TEXT_CLEAR_POSITION, 0x10, 0x34),
            (TEXT_CLEAR_ROTATION, 0x14, 0x35),
            (TEXT_CLEAR_SCALE, 0x18, 0x36),
            (TEXT_DYNAMIC_POSITION, 0x1c, 0x37),
            (TEXT_DYNAMIC_ROTATION, 0x20, 0x38),
            (TEXT_DYNAMIC_SCALE, 0x24, 0x39),
            (TEXT_DYNAMIC_FLOAT, 0x28, 0x3a),
        ] {
            lines.push((text, e.mem.u32(this + at), line));
        }
        for (text, value, line) in lines {
            e.call(STREAM_INIT, &args![stream, buffer, REPORT_BUFFER_SIZE]);
            let label = e.call(STREAM_TEXT, &args![stream, text]).u32();
            e.call(STREAM_UNSIGNED, &args![label, value]);
            report_line(e, buffer, line);
            e.call(STREAM_DROP, &args![stream]);
        }

        e.call(STREAM_INIT, &args![stream, buffer, REPORT_BUFFER_SIZE]);
        let redundancy = x87_quiet(e.mem.f32(this + 0x34));
        let label = e.call(STREAM_TEXT, &args![stream, TEXT_REDUNDANCY]).u32();
        e.call(STREAM_FLOAT, &args![label, redundancy]);
        report_line(e, buffer, 0x3b);
        e.call(STREAM_DROP, &args![stream]);

        let logger = e.mem.u32(LOGGER);
        e.vcall(logger, 0x20, &args![]);
    });
}

// Typed from 00e4ecb0
pub fn dynamic_channels_become_padded_rows(e: &mut Engine, analysis: Ptr, out: u32) {
    let analysis = analysis.addr();
    let samples = e.mem.u32(analysis);
    let tracks = e.mem.u32(analysis + 4);
    let float_samples = e.mem.u32(analysis + 8);
    let float_tracks = e.mem.u32(analysis + 0xc);
    let frames = e.mem.u32(analysis + 0x10);
    let second_count = e.mem.u32(analysis + 0x14);
    let masks = e.mem.u32(analysis + 0x18);
    let row_length = if frames <= second_count {
        second_count
    } else {
        frames
    };

    let mut row = 0u32;
    for track in 0..tracks {
        let word = u32::from(e.mem.u16(masks.wrapping_add(track.wrapping_mul(2))));
        let flags = word >> 6;
        // (mask, first float of the group, flag bit of its first channel, channel count)
        for (mask, group, first_bit, channels) in
            [(0x3u32, 0u32, 2u32, 3u32), (0xc, 4, 6, 4), (0x30, 8, 9, 3)]
        {
            if word & mask != 0 {
                continue;
            }
            for channel in 0..channels {
                if flags & (1 << (first_bit - channel)) == 0 {
                    continue;
                }
                let first = group
                    .wrapping_add(channel)
                    .wrapping_add(track.wrapping_mul(12));
                let row_at = out.wrapping_add(row.wrapping_mul(row_length).wrapping_mul(4));
                copy_row(
                    e,
                    samples,
                    row_at,
                    (first, tracks.wrapping_mul(12)),
                    (frames, row_length),
                );
                row = row.wrapping_add(1);
            }
        }
    }
    for track in 0..float_tracks {
        let at = tracks.wrapping_add(track).wrapping_mul(2);
        if e.mem.u16(masks.wrapping_add(at)) == 0 {
            let row_at = out.wrapping_add(row.wrapping_mul(row_length).wrapping_mul(4));
            copy_row(
                e,
                float_samples,
                row_at,
                (track, float_tracks),
                (frames, row_length),
            );
            row = row.wrapping_add(1);
        }
    }
}
