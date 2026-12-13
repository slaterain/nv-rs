use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d4bab0
pub fn copies_the_object_and_its_records(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let me = this.addr();
    let src = source.addr();
    let word = e.mem.u32(src + 0x30);
    let float_bits = x87_quiet_bits(e.mem.u32(src + 0x50));
    typed_call!(FAMILY,0x00dc_d310, crate::havok::sdk::support_98_mode_six_frees_the_welding_array::the_constructor_runs_the_collection_constructor_and_sets_the_members(e, this.addr(), f32::from_bits(float_bits), word));
    e.mem.set_u32(me, 0x010d_055c);
    e.mem.set_u32(me + 0x10, 0x010d_053c);
    e.mem.set_u32(me + 0x68, 0x8000_0000);
    e.mem.set_u32(me + 0x60, 0);
    e.mem.set_u32(me + 0x64, 0);
    for lane in 0..4 {
        let bits = e.mem.u32(src + 0x20 + lane * 4);
        e.mem.set_u32(me + 0x20 + lane * 4, bits);
    }
    let value = e.mem.u32(src + 8);
    e.mem.set_u32(me + 8, value);
    let flag = e.mem.u8(src + 0x14);
    e.mem.set_u8(me + 0x14, flag);
    if e.mem.i32(src + 0x38) > 0 {
        let mut offset = 0u32;
        let mut index = 0i32;
        loop {
            let record = e.mem.u32(src + 0x34).wrapping_add(offset);
            e.call(0x00d4_b480, &args![this, record]);
            offset = offset.wrapping_add(0x38);
            index += 1;
            if index >= e.mem.i32(src + 0x38) {
                break;
            }
        }
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity_word = e.mem.u32(me + 0x48);
    let capacity = (capacity_word & 0x3fff_ffff) as i32;
    if capacity < e.mem.i32(src + 0x44) {
        if (capacity_word as i32) >= 0 {
            let old = e.mem.u32(me + 0x40);
            e.vcall(
                allocator,
                0x10,
                &args![old, (capacity as u32).wrapping_add(capacity as u32)],
            );
        }
        let bytes = e.mem.u32(src + 0x44).wrapping_add(e.mem.u32(src + 0x44));
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), bytes);
            let block = e.vcall(allocator, 0xc, &args![slot]).u32();
            e.mem.set_u32(me + 0x40, block);
            let granted = e.mem.i32(slot.addr());
            e.mem
                .set_i32(me + 0x48, granted.wrapping_sub(granted >> 31) >> 1);
        });
    }
    let count = e.mem.u32(src + 0x44);
    e.mem.set_u32(me + 0x44, count);
    let destination = e.mem.u32(me + 0x40);
    let from = e.mem.u32(src + 0x40);
    if (count as i32) > 0 {
        for index in 0..count {
            let value = e.mem.u16(from.wrapping_add(index * 2));
            e.mem.set_u16(destination.wrapping_add(index * 2), value);
        }
    }
    let last = e.mem.u8(src + 0x4c);
    e.mem.set_u8(me + 0x4c, last);
    this
}

// Typed from 00d4bbb0
pub fn makes_six_empty_arrays(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me, 0x010d_052c);
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me + 0x10, 0x8000_0000);
    e.mem.set_u32(me + 8, 0);
    e.mem.set_u32(me + 0xc, 0);
    for base in [0x14u32, 0x20, 0x2c, 0x38, 0x44] {
        e.mem.set_u32(me + base, 0);
        e.mem.set_u32(me + base + 4, 0);
        e.mem.set_u32(me + base + 8, 0x8000_0000);
    }
    this
}
