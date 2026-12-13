use engine_core::prelude::*;

// Typed from 00e46820
pub fn remove_answers_its_out_pointer(e: &mut Engine, this: Ptr, out: u32, item: u32) -> u32 {
    let this = this.addr();
    if item == 0 {
        e.mem.set_u8(out, 0);
        return out;
    }
    let count = e.mem.i32(this.wrapping_add(0x38));
    let array = e.mem.u32(this.wrapping_add(0x34));
    for index in 0..count.max(0) as u32 {
        let entry = e.mem.u32(array.wrapping_add(index.wrapping_mul(4)));
        if entry != item {
            continue;
        }
        let last = e.mem.u32(this.wrapping_add(0x38)).wrapping_sub(1);
        e.mem.set_u32(this.wrapping_add(0x38), last);
        if last != index {
            let data = e.mem.u32(this.wrapping_add(0x34));
            let moved = e.mem.u32(data.wrapping_add(last.wrapping_mul(4)));
            e.mem
                .set_u32(data.wrapping_add(index.wrapping_mul(4)), moved);
        }
        e.mem.set_u8(out, 1);
        return out;
    }
    e.mem.set_u8(out, 0);
    out
}
