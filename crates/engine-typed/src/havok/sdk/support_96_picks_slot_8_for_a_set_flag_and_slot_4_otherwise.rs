use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const FIND_AGENT: u32 = 0x00cf_dd70;
const REMOVE_AGENT: u32 = 0x00cc_1160;
fn finish_with_world(e: &mut Engine, world: u32) {
    let count = e.mem.u32(world + 0x94).wrapping_sub(1);
    e.mem.set_u32(world + 0x94, count);
    if count != 0 {
        return;
    }
    if e.mem.u8(world + 0x9c) != 0 {
        return;
    }
    if e.mem.u32(world + 0x8c) != 0 {
        typed_call!(
            FAMILY,
            0x00c9_1120,
            crate::havok::hkpworld_c::flush_pending_operations(e, Ptr::new(world))
        );
    }
    if e.mem.u32(world + 0xa4) == 1 && e.mem.u32(world + 0x90) != 0 {
        typed_call!(
            FAMILY,
            0x00c9_1140,
            crate::havok::hkpworld_c::flush_body_operations(e, Ptr::new(world))
        );
    }
}
fn queue_or_notify(e: &mut Engine, this: u32, request: u32, flag: u8) {
    let world = e.mem.u32(request);
    let word = e.mem.u32(request + 4);
    if e.mem.u32(world + 0x94) != 0 {
        queue_operation(e, world, this.wrapping_sub(0x40), word, flag);
    } else {
        typed_call!(FAMILY,0x00d8_7c20, crate::havok::sdk::support_96_picks_slot_8_for_a_set_flag_and_slot_4_otherwise::picks_slot_8_for_a_set_flag_and_slot_4_otherwise(e, Ptr::new(this.wrapping_sub(0x40)), word, flag); words this.wrapping_sub(0x40),word,flag);
    }
}
fn queue_operation(e: &mut Engine, world: u32, viewer: u32, second_word: u32, flag: u8) {
    e.with_stack(0x10, |e, record| {
        let record = record.addr();
        e.mem.set_u8(record, 0x23);
        e.mem.set_u32(record + 4, viewer);
        e.mem.set_u32(record + 8, second_word);
        e.mem.set_u8(record + 0xc, flag);
        typed_call!(
            FAMILY,
            0x00c9_1160,
            crate::havok::hkpworld_c::enqueue_operation(e, Ptr::new(world), Ptr::new(record))
        );
    });
}
// Typed from 00d87c20
pub fn picks_slot_8_for_a_set_flag_and_slot_4_otherwise(
    e: &mut Engine,
    this: Ptr,
    argument: u32,
    flag: u8,
) -> u32 {
    let object = this.addr() + 0x40;
    let slot = if flag != 0 { 8 } else { 4 };
    e.vcall(object, slot, &args![argument]).u32()
}

// Typed from 00d87d70
pub fn disable_path_removes_the_agent_and_runs_the_world_tail(
    e: &mut Engine,
    this: Ptr,
    request: u32,
) {
    if request == 0 {
        return;
    }
    let object = e.mem.u32(request + 0xc);
    if e.vcall(object, 0x20, &args![]).u32() == 0xb {
        return;
    }
    let first = e.mem.u32(request + 0x14);
    if e.mem.u32(first + 0x10) == 0 {
        return;
    }
    let second = e.mem.u32(request + 0x18);
    if e.mem.u32(second + 0x10) == 0 {
        return;
    }
    let answer = typed_call!(FAMILY,0x00de_f2b0, crate::havok::sdk::hkppaircollisionfilter::counting_a_pair_up_and_down_uses_the_symmetric_key(e, Ptr::new(this.addr().wrapping_sub(0x40)), first, second));
    if answer != 1 {
        return;
    }
    let second_words = e.mem.u32(request + 0x18).wrapping_add(0x10);
    let first_words = e.mem.u32(request + 0x14).wrapping_add(0x10);
    let agent = e.call(FIND_AGENT, &args![first_words, second_words]).u32();
    if agent == 0 {
        return;
    }
    let world = e.mem.u32(first + 8);
    if world == 0 {
        return;
    }
    let count = e.mem.u32(world + 0x94).wrapping_add(1);
    e.mem.set_u32(world + 0x94, count);
    e.call(REMOVE_AGENT, &args![agent]);
    finish_with_world(e, world);
}

// Typed from 00d87e30
pub fn enable_path_without_a_filter_holder_reenables_the_pair(
    e: &mut Engine,
    this: Ptr,
    request: u32,
) {
    let this = this.addr();
    if request == 0 {
        return;
    }
    let object = e.mem.u32(request + 0xc);
    if e.vcall(object, 0x20, &args![]).u32() == 0xb {
        return;
    }
    let first = e.mem.u32(request + 0x14);
    if e.mem.u32(first + 0x10) == 0 {
        return;
    }
    let second = e.mem.u32(request + 0x18);
    if e.mem.u32(second + 0x10) == 0 {
        return;
    }
    let answer = typed_call!(
        FAMILY,
        0x00de_f1e0,
        crate::havok::sdk::hkppaircollisionfilter::counters_keep_their_high_half(
            e,
            Ptr::new(this.wrapping_sub(0x40)),
            first,
            second
        )
    ) as i32;
    if answer > 0 {
        return;
    }
    let holder = e.mem.u32(this.wrapping_sub(4));
    if holder != 0 {
        let holder = e.mem.u32(this.wrapping_sub(4));
        let filter = e.mem.u32(holder + 8);
        let function = e.mem.u32(filter + 4);
        // The result buffer is the exe's own argument slot of the caller.
        let enabled = e.with_stack(8, |e, buffer| {
            let flag = e
                .call(
                    function,
                    &args![
                        holder.wrapping_add(8),
                        buffer.addr(),
                        first.wrapping_add(0x10),
                        second.wrapping_add(0x10)
                    ],
                )
                .u32();
            e.mem.u8(flag) != 0
        });
        if !enabled {
            return;
        }
    }
    let world = e.mem.u32(first + 8);
    if world == 0 {
        return;
    }
    let count = e.mem.u32(world + 0x94).wrapping_add(1);
    e.mem.set_u32(world + 0x94, count);
    typed_call!(
        FAMILY,
        0x00c9_13b0,
        crate::havok::hkpworld_f::reenable_collision_between_entity_pair(
            e,
            Ptr::new(world),
            Ptr::new(first),
            Ptr::new(second)
        )
    );
    finish_with_world(e, world);
}

// Typed from 00d87f00
pub fn queued_operation_or_direct_notification_depends_on_the_worlds_word(
    e: &mut Engine,
    this: Ptr,
    request: u32,
) {
    queue_or_notify(e, this.addr(), request, 1);
}
