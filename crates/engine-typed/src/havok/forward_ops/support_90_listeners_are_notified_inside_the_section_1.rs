use engine_core::prelude::*;
fn notify_listeners(e: &mut Engine, this: Ptr, slot: u32, words: [u32; 5]) {
    let base = this.addr();
    let section = e.mem.u32(base + 0x14);
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    let mut index = 0;
    if e.mem.i32(base + 0xc) > 0 {
        loop {
            let listener = e.mem.u32(e.mem.u32(base + 8).wrapping_add(index * 4));
            e.vcall(listener, slot, &words);
            index += 1;
            if index as i32 >= e.mem.i32(base + 0xc) {
                break;
            }
        }
    }
    let section = e.mem.u32(base + 0x14);
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
}
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
// Typed from 00c983e0
pub fn listeners_are_notified_inside_the_section_1(
    e: &mut Engine,
    this: Ptr,
    arg_0: u32,
    arg_1: u32,
    arg_2: u32,
    arg_3: u32,
    arg_4: u32,
) {
    notify_listeners(e, this, 4, [arg_0, arg_1, arg_2, arg_3, arg_4]);
}

// Typed from 00c98440
pub fn listeners_are_notified_inside_the_section_2(
    e: &mut Engine,
    this: Ptr,
    arg_0: u32,
    arg_1: u32,
    arg_2: u32,
    arg_3: u32,
    arg_4: u32,
) {
    notify_listeners(e, this, 8, [arg_0, arg_1, arg_2, arg_3, arg_4]);
}
