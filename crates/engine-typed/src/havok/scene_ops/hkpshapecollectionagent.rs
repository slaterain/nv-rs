use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CHILD_SHAPE_BUFFER: u32 = 0x200;
const DISPATCH_ENTRY: u32 = 0x14;
const INDEX_TABLE_WITHOUT_FLAG: u32 = 0x1a0;
const INDEX_TABLE_WITH_FLAG: u32 = 0x5a0;
const NO_KEY: u32 = 0xffff_ffff;
const UPDATE_DISPATCH_TABLE: u32 = 0x9a0;
// Typed from 00d436f0
pub fn hkp_shape_collection_agent_cleanup(e: &mut Engine, this: Ptr, constraint_owner: u32) {
    let this = this.addr();
    let mut index: u32 = 0;
    if e.mem.i32(this + 0x10) > 0 {
        loop {
            let pairs = e.mem.u32(this + 0xc);
            let agent = e
                .mem
                .u32(pairs.wrapping_add(index.wrapping_mul(8)).wrapping_add(4));
            e.vcall(agent, 0x1c, &args![constraint_owner]);
            index += 1;
            if index as i32 >= e.mem.i32(this + 0x10) {
                break;
            }
        }
    }
    e.vcall(this, 0, &args![1u32]);
}

// Typed from 00d43730
pub fn hkp_shape_collection_agent_invalidate_tim(e: &mut Engine, this: Ptr, input: u32) {
    let this = this.addr();
    let mut index: u32 = 0;
    if e.mem.i32(this + 0x10) > 0 {
        loop {
            let pairs = e.mem.u32(this + 0xc);
            let agent = e
                .mem
                .u32(pairs.wrapping_add(index.wrapping_mul(8)).wrapping_add(4));
            e.vcall(agent, 0x24, &args![input]);
            index += 1;
            if index as i32 >= e.mem.i32(this + 0x10) {
                break;
            }
        }
    }
}

// Typed from 00d43760
pub fn hkp_shape_collection_agent_warp_time(
    e: &mut Engine,
    this: Ptr,
    old_time: f32,
    new_time: f32,
    input: u32,
) {
    let this = this.addr();
    let mut index: u32 = 0;
    if e.mem.i32(this + 0x10) > 0 {
        loop {
            let pairs = e.mem.u32(this + 0xc);
            let agent = e
                .mem
                .u32(pairs.wrapping_add(index.wrapping_mul(8)).wrapping_add(4));
            e.vcall(
                agent,
                0x28,
                &args![
                    x87_quiet_bits(old_time.to_bits()),
                    x87_quiet_bits(new_time.to_bits()),
                    input
                ],
            );
            index += 1;
            if index as i32 >= e.mem.i32(this + 0x10) {
                break;
            }
        }
    }
}

// Typed from 00d43f10
pub fn hkp_shape_collection_agent_update_shape_collection_filter(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    constraint_owner: u32,
) {
    let this = this.addr();
    let (body_a, body_b, input) = (body_a.addr(), body_b.addr(), input.addr());
    let owner = e.mem.u32(body_a);
    let collection = e.vcall(owner, 0x10, &args![]).u32();
    let entry_word = e.mem.u32(body_a + 8);
    let mut key = e.vcall(collection, 8, &args![]).u32();
    e.with_stack(0x20 + 0x10 + CHILD_SHAPE_BUFFER, |e, frame| {
        let answer = frame.addr();
        let record = frame.addr() + 0x10;
        let buffer = frame.addr() + 0x20;
        e.mem.set_u32(record + 8, entry_word);
        e.mem.set_u32(record + 12, body_a);
        while key != NO_KEY {
            // The slot of the key in the pair array, or -1.
            let count = e.mem.i32(this + 0x10);
            let mut slot: i32 = -1;
            if count > 0 {
                let mut pair = e.mem.u32(this + 0xc);
                let mut index: i32 = 0;
                loop {
                    if e.mem.u32(pair) == key {
                        slot = index;
                        break;
                    }
                    index += 1;
                    pair = pair.wrapping_add(8);
                    if index >= count {
                        break;
                    }
                }
            }
            let filter = e.mem.u32(input + 0xc) + 0xc;
            let returned = e
                .vcall(
                    filter,
                    4,
                    &args![answer, input, body_b, body_a, collection, key],
                )
                .u32();
            if e.mem.u8(returned) == 0 {
                if slot != -1 {
                    let pairs = e.mem.u32(this + 0xc);
                    let agent = e.mem.u32(
                        pairs
                            .wrapping_add((slot as u32).wrapping_mul(8))
                            .wrapping_add(4),
                    );
                    e.vcall(agent, 0x1c, &args![constraint_owner]);
                    let remaining = e.mem.i32(this + 0x10).wrapping_sub(1);
                    e.mem.set_u32(this + 0x10, remaining as u32);
                    if remaining != slot {
                        let pairs = e.mem.u32(this + 0xc);
                        let destination = pairs.wrapping_add((slot as u32).wrapping_mul(8));
                        let source = pairs.wrapping_add((remaining as u32).wrapping_mul(8));
                        for word in 0..2 {
                            let value = e.mem.u32(source + 4 * word);
                            e.mem.set_u32(destination + 4 * word, value);
                        }
                    }
                }
            } else {
                let child = e.vcall(collection, 0x14, &args![key, buffer]).u32();
                e.mem.set_u32(record, child);
                e.mem.set_u32(record + 4, key);
                if slot == -1 {
                    let array = this + 0xc;
                    let router =
                        typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
                    if e.mem.u32(array + 4) == e.mem.u32(array + 8) & 0x3fff_ffff {
                        let allocator = e.mem.u32(router + 0x10);
                        typed_call!(
                            FAMILY,
                            0x00c9_0940,
                            crate::havok::world::reserve_more(
                                e,
                                Ptr::new(allocator),
                                Ptr::new(array),
                                8u32 as i32
                            )
                        );
                    }
                    let size = e.mem.u32(array + 4);
                    let new_pair = e.mem.u32(array).wrapping_add(size.wrapping_mul(8));
                    e.mem.set_u32(array + 4, size.wrapping_add(1));
                    e.mem.set_u32(new_pair, key);
                    let selector = e.mem.u32(e.mem.u32(body_b) + 0xc);
                    let table = e.mem.u32(input);
                    let base = if e.mem.u32(input + 0x14) == 0 {
                        table + INDEX_TABLE_WITHOUT_FLAG
                    } else {
                        table + INDEX_TABLE_WITH_FLAG
                    };
                    let type_word = e.mem.u32(child.wrapping_add(0xc));
                    let index_address = type_word
                        .wrapping_shl(5)
                        .wrapping_add(base)
                        .wrapping_add(selector);
                    let index = u32::from(e.mem.u8(index_address));
                    let function = e
                        .mem
                        .u32(table + UPDATE_DISPATCH_TABLE + index.wrapping_mul(DISPATCH_ENTRY));
                    let manager = e.mem.u32(this + 8);
                    let agent = e
                        .call(function, &args![record, body_b, input, manager])
                        .u32();
                    e.mem.set_u32(new_pair + 4, agent);
                } else {
                    let pairs = e.mem.u32(this + 0xc);
                    let agent = e.mem.u32(
                        pairs
                            .wrapping_add((slot as u32).wrapping_mul(8))
                            .wrapping_add(4),
                    );
                    e.vcall(agent, 0x20, &args![record, body_b, input, constraint_owner]);
                }
            }
            key = e.vcall(collection, 0xc, &args![key]).u32();
        }
    });
}
