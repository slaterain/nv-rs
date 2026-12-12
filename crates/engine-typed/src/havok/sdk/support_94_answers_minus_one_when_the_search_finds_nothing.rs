use engine_core::prelude::*;

// Typed from 00d61480
pub fn answers_minus_one_when_the_search_finds_nothing(
    e: &mut Engine,
    this: Ptr,
    needle: u32,
    offset: u32,
    _unused_2: u32,
) -> i32 {
    let text = e.mem.u32(this.addr());
    let found = e
        .call(0x00cb_1130, &args![text.wrapping_add(offset), needle])
        .u32();
    if found == 0 {
        return -1;
    }
    found.wrapping_sub(e.mem.u32(this.addr())) as i32
}

// Typed from 00d61560
pub fn tells_whether_the_other_string_starts_the_text(
    e: &mut Engine,
    this: Ptr,
    other: u32,
) -> u32 {
    let text = e.mem.u32(this.addr());
    let mut index = 0u32;
    if e.mem.u8(text) != 0 {
        loop {
            let wanted = e.mem.u8(other.wrapping_add(index));
            if wanted == 0 {
                break;
            }
            if e.mem.u8(text.wrapping_add(index)) != wanted {
                return 0;
            }
            index += 1;
            if e.mem.u8(text.wrapping_add(index)) == 0 {
                break;
            }
        }
    }
    u32::from(e.mem.u8(other.wrapping_add(index)) == 0)
}

// Typed from 00d617d0
pub fn removes_bytes_from_the_front(e: &mut Engine, this: Ptr, count: i32) {
    if count <= 0 {
        return;
    }
    let length = e.mem.i32(this.addr().wrapping_add(4)).wrapping_sub(count);
    e.mem.set_i32(this.addr().wrapping_add(4), length);
    let text = e.mem.u32(this.addr());
    if length <= 0 {
        return;
    }
    let mut destination = text;
    for _ in 0..length {
        let byte = e.mem.u8(destination.wrapping_add(count as u32));
        e.mem.set_u8(destination, byte);
        destination = destination.wrapping_add(1);
    }
}
