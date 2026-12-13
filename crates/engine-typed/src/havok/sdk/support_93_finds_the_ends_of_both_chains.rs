use engine_core::prelude::*;
fn last_in_chain(e: &Engine, start: u32) -> u32 {
    let mut node = start;
    loop {
        let next = e.mem.u32(node + 0xc);
        if next == 0 {
            return node;
        }
        node = next;
    }
}
// Typed from 00d42790
pub fn finds_the_ends_of_both_chains(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
) -> Ptr {
    let me = this.addr();
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me + 8, third);
    e.mem.set_u32(me, 0x010c_f238);
    let first_last = last_in_chain(e, first);
    e.mem.set_u32(me + 0xc, first_last);
    let second_last = last_in_chain(e, second);
    e.mem.set_u32(me + 0x10, second_last);
    let first_head = e.mem.u32(first);
    let word = e.mem.u32(first_head + 0xc);
    e.mem.set_u32(me + 0x1c, word);
    let second_head = e.mem.u32(second);
    let word = e.mem.u32(second_head + 0xc);
    e.mem.set_u32(me + 0x20, word);
    this
}

// Typed from 00d42960
pub fn registers_the_record_twice(e: &mut Engine, queue: Ptr) {
    e.with_stack(0x14, |e, record| {
        let r = record.addr();
        e.mem.set_u8(r + 0x10, 0);
        e.mem.set_u32(r, 0x00d4_2800);
        e.mem.set_u32(r + 4, 0x00d4_2730);
        e.mem.set_u32(r + 8, 0x00d4_2760);
        e.mem.set_u32(r + 0xc, 0x00d4_2780);
        e.mem.set_u8(r + 0x11, 1);
        e.call(0x00cf_bbe0, &args![queue, record, 0x1du32, 0xffff_ffffu32]);
        e.call(0x00cf_bbe0, &args![queue, record, 0xffff_ffffu32, 0x1du32]);
    });
}
