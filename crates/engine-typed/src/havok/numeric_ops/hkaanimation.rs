use engine_core::prelude::*;
fn annotation_in_span(time: f32, start: f32, end: f32, wrapped: f32) -> bool {
    let time = f64::from(time);
    if f64::from(start) <= time && time < f64::from(end) {
        return true;
    }
    time < f64::from(wrapped)
}
const STRING_ASSIGN: u32 = 0x00cb_0c30;
// Typed from 00e2f280
pub fn hka_animation_get_num_annotations(e: &mut Engine, this: Ptr, time: f32, delta: f32) -> i32 {
    let me = this.addr();
    let end = crate::native::to_float(f64::from(time) + f64::from(delta));
    let duration = e.mem.f32(me + 0xc);
    let wrapped = wrapped_end(e, duration, end);
    let track_count = e.mem.i32(me + 0x20);
    let mut count = 0i32;
    if track_count <= 0 {
        return 0;
    }
    let mut track = e.mem.u32(me + 0x1c);
    for _ in 0..track_count {
        let annotations = e.mem.i32(track + 8);
        let data = e.mem.u32(track + 4);
        for index in 0..annotations.max(0) as u32 {
            let annotation_time = e.mem.f32(data.wrapping_add(8 * index));
            if annotation_in_span(annotation_time, time, end, wrapped) {
                count += 1;
            }
        }
        track = track.wrapping_add(0x10);
    }
    count
}

// Typed from 00e2f3e0
pub fn hka_animation_get_annotations(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    delta: f32,
    out: Ptr,
    max_count: u32,
) -> u32 {
    if max_count == 0 {
        return 0;
    }
    let me = this.addr();
    let end = crate::native::to_float(f64::from(time) + f64::from(delta));
    let duration = e.mem.f32(me + 0xc);
    let wrapped = wrapped_end(e, duration, end);
    let track_count = e.mem.i32(me + 0x20);
    let mut written = 0u32;
    if track_count <= 0 {
        return 0;
    }
    let mut track_index = 0u16;
    loop {
        let track = e
            .mem
            .u32(me + 0x1c)
            .wrapping_add(u32::from(track_index) << 4);
        let annotations = e.mem.i32(track + 8);
        for index in 0..annotations.max(0) as u32 {
            let data = e.mem.u32(track + 4);
            let annotation = data.wrapping_add(8 * index);
            let annotation_time = e.mem.f32(annotation);
            if !annotation_in_span(annotation_time, time, end, wrapped) {
                continue;
            }
            let record = out.addr().wrapping_add(12u32.wrapping_mul(written));
            e.mem.set_u16(record, track_index);
            let data = e.mem.u32(track + 4);
            let annotation = data.wrapping_add(8 * index);
            let copied = x87_quiet(e.mem.f32(annotation));
            e.mem.set_f32(record + 4, copied);
            e.call(STRING_ASSIGN, &args![record + 8, annotation + 4]);
            written += 1;
            if written == max_count {
                return written;
            }
        }
        track_index = track_index.wrapping_add(1);
        if i32::from(track_index) >= track_count {
            break;
        }
    }
    written
}

const NO_WRAP: u32 = 0x0104_e140;
fn wrapped_end(e: &Engine, duration: f32, end: f32) -> f32 {
    if f64::from(duration) < f64::from(end) {
        crate::native::to_float(f64::from(end) - f64::from(duration))
    } else {
        crate::native::to_float(e.mem.f64(NO_WRAP))
    }
}
