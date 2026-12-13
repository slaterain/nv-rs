use engine_core::prelude::*;

// Typed from 00e3ca10
pub fn position_inside_a_run_gives_the_parity_or_the_run_end(
    e: &mut Engine,
    this: Ptr,
    index: i32,
    out: u32,
) -> u32 {
    let this = this.addr();
    e.mem.set_u32(out, 0);
    if index < 0 {
        let any = e.mem.u32(this.wrapping_add(0x20)) != 0;
        return u32::from(any).wrapping_sub(1);
    }
    let count = e.mem.i32(this.wrapping_add(0x2c));
    let mut position = index.wrapping_add(1);
    let mut run = 0i32;
    let mut end = 0i32;
    let mut previous_end = 0i32;
    if count != 0 {
        let mut cursor = e.mem.u32(this.wrapping_add(0x28));
        end = i32::from(e.mem.u16(cursor));
        while position >= end {
            run += 1;
            cursor = cursor.wrapping_add(2);
            if run >= count {
                break;
            }
            let length = i32::from(e.mem.u16(cursor));
            previous_end = end;
            end = end.wrapping_add(length);
        }
    }
    if run >= count {
        let mut distance = position.wrapping_sub(end);
        if distance % 3 != 0 {
            loop {
                distance = distance.wrapping_add(1);
                position = position.wrapping_add(1);
                if distance % 3 == 0 {
                    break;
                }
            }
        }
    } else if position >= end.wrapping_sub(2) {
        position = end;
    } else {
        let parity = position.wrapping_sub(previous_end) & 1;
        e.mem.set_u32(out, parity as u32);
    }
    if position < e.mem.i32(this.wrapping_add(0x20)) {
        position as u32
    } else {
        u32::MAX
    }
}
