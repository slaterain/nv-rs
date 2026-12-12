use engine_core::prelude::*;
const FIRST_LIMIT: u32 = 0x010d_bb3c;
const PROBE: u32 = 0x00e6_3af0;
const SECOND_LIMIT: u32 = 0x0104_da48;
const SOLVE: u32 = 0x00e2_d0d0;
// Typed from 00dfb040
pub fn probe_other_than_one_returns_two_without_solving(
    e: &mut Engine,
    this: Ptr,
    object: Ptr,
    arg: u32,
    out_a: Ptr,
    out_b: Ptr,
) -> u32 {
    e.mem.set_u32(out_b.addr(), 0);
    e.mem.set_u32(out_a.addr(), 0);
    let first = x87_quiet_bits(e.global::<u32>(FIRST_LIMIT));
    e.mem.set_u32(this.addr(), first);
    let second = x87_quiet_bits(e.global::<u32>(SECOND_LIMIT));
    e.mem.set_u32(this.addr() + 4, second);
    let answer = e
        .call(PROBE, &args![object, arg, this, this.addr() + 4])
        .u32();
    e.mem.set_u32(object.addr() + 0x44, answer);
    if answer == 1 {
        e.call(SOLVE, &args![this, object, arg, out_a, out_b]).u32()
    } else {
        2
    }
}

// Typed from 00dfb0b0
pub fn minimum_entry_is_the_first_strictly_smaller(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr() + 0xf70;
    let count = e.mem.i32(this.addr() + 0x10);
    let mut best = base;
    let mut smallest = x87_quiet(e.mem.f32(this.addr() + 0xfb0));
    for index in 1..count.max(1) {
        let entry = base.wrapping_add(0x50 * index as u32);
        let value = x87_quiet(e.mem.f32(entry + 0x40));
        if value < smallest {
            smallest = value;
            best = entry;
        }
    }
    Ptr::new(best)
}
