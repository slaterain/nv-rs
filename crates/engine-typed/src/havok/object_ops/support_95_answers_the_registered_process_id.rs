use engine_core::prelude::*;
const SHAPE_VIEWER_PROCESS_ID: u32 = 0x0126_8fe0;
const PHANTOM_REGISTERED_TAG: u32 = 0x0126_8ff0;
// Typed from 00d661d0
pub fn answers_the_registered_process_id(e: &mut Engine) -> u32 {
    e.global(SHAPE_VIEWER_PROCESS_ID)
}

// Typed from 00d66390
pub fn swaps_the_last_phantom_in_and_tells_the_display_handler(
    e: &mut Engine,
    this: Ptr,
    phantom: u32,
) {
    let at = this.addr();
    let size = e.mem.i32(at.wrapping_add(0xc));
    if size <= 0 {
        return;
    }
    let data = e.mem.u32(at.wrapping_add(8));
    let mut index = 0i32;
    loop {
        if e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4))) == phantom {
            break;
        }
        index = index.wrapping_add(1);
        if index >= size {
            return;
        }
    }
    // The search cannot end on a negative index; the exe tests it all the same.
    if index < 0 {
        return;
    }
    let last = e.mem.u32(at.wrapping_add(0xc)).wrapping_sub(1);
    e.mem.set_u32(at.wrapping_add(0xc), last);
    if last as i32 != index {
        let data = e.mem.u32(at.wrapping_add(8));
        let moved = e.mem.u32(data.wrapping_add(last.wrapping_mul(4)));
        e.mem
            .set_u32(data.wrapping_add((index as u32).wrapping_mul(4)), moved);
    }
    let value = e.mem.u32(phantom.wrapping_add(0x10));
    let handler = e.mem.u32(at.wrapping_sub(0x10));
    let tag = e.mem.u32(PHANTOM_REGISTERED_TAG);
    e.vcall(
        handler,
        0x14,
        &args![phantom.wrapping_add(0x10), tag, value],
    );
}
