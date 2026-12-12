use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const RECORD_SIZE: u32 = 0x70;
fn largest_record(e: &Engine, base: u32, end: u32) -> u32 {
    let mut best = base;
    let mut at = base.wrapping_add(RECORD_SIZE);
    while at < end {
        if e.mem.f32(best + 0x1c) < e.mem.f32(at + 0x1c) {
            best = at;
        }
        at = at.wrapping_add(RECORD_SIZE);
    }
    best
}
// Typed from 00cbd7a0
pub fn nothing_happens_without_a_limit(e: &mut Engine, item: u32, holder: u32) {
    let limit = e.mem.i32(holder + 0x10);
    if limit == 0 {
        return;
    }
    let count = e.mem.i32(holder + 0x14);
    if count < limit {
        let slot = e.mem.u32(holder + 0xc);
        typed_call!(FAMILY,0x00cb_d700, crate::havok::dispatch_ops::support_21_a_record_copy_follows_the_chains::a_record_copy_follows_the_chains(e, item, slot));
        let counted = e.mem.u32(holder + 0x14).wrapping_add(1);
        e.mem.set_u32(holder + 0x14, counted);
        let next = e.mem.u32(holder + 0xc).wrapping_add(RECORD_SIZE);
        e.mem.set_u32(holder + 0xc, next);
        return;
    }
    let base = e.mem.u32(holder + 8);
    let end = base.wrapping_add((count as u32).wrapping_mul(RECORD_SIZE));
    let mut best = largest_record(e, base, end);
    if e.mem.f32(best + 0x1c) > e.mem.f32(item + 0x1c) {
        typed_call!(FAMILY,0x00cb_d700, crate::havok::dispatch_ops::support_21_a_record_copy_follows_the_chains::a_record_copy_follows_the_chains(e, item, best));
        let base = e.mem.u32(holder + 8);
        best = largest_record(e, base, end);
    }
    let bits = x87_quiet_bits(e.mem.u32(best + 0x1c));
    e.mem.set_u32(holder + 4, bits);
}
