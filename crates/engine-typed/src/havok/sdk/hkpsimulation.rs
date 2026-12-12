use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const TRY_TO_RECOVER_FROM_MEMORY_ERRORS: u32 = 0x00d0_1df0;
// Typed from 00cf8730
pub fn hkp_simulation_step_delta_time(e: &mut Engine, this: Ptr, delta_time: f32) -> u32 {
    let base = this.addr();
    let stage = e.mem.u32(base + 0x28);
    if stage == 0 || stage == 1 {
        e.vcall(base, 0x10, &args![x87_quiet(delta_time)]);
    }
    let stage = e.mem.u32(base + 0x28);
    if stage == 0 || stage == 2 {
        e.vcall(base, 0x14, &args![]);
    }
    let stage = e.mem.u32(base + 0x28);
    if stage == 0 || stage == 3 {
        e.vcall(base, 0x18, &args![]);
    }
    if e.mem.u32(base + 0x28) != 0 {
        let world = e.mem.u32(base + 0xc);
        if typed_call!(
            FAMILY,
            0x00c9_3570,
            crate::havok::hkpworld_a::memory_watch_dog(e, Ptr::new(world))
        )
        .addr()
            != 0
        {
            let world = e.mem.u32(base + 0xc);
            e.call(TRY_TO_RECOVER_FROM_MEMORY_ERRORS, &args![world]);
        }
    }
    e.mem.u32(base + 0x28)
}

// Typed from 00cfa430
pub fn hkp_simulation_reset_collision_information_for_entities(
    e: &mut Engine,
    this: Ptr,
    entities: u32,
    count: i32,
    world: u32,
    flags: u8,
) {
    if flags & 2 != 0 {
        let collision_input = e.mem.u32(world + 0x78);
        e.call(
            0x00cf_9480,
            // 00cfa44b..00cfa455: five pushes, ECX untouched (00cf9480 saves it at 00cf9495).
            &args![this, entities, count, collision_input, 0x00cf_87a0u32, 0u32],
        );
    }
    if flags & 4 != 0 {
        typed_call!(FAMILY,0x00d1_a300, crate::havok::sdk::support_92_resets_two_words_of_each_item::resets_two_words_of_each_item(e, Ptr::new(entities), count));
    }
}
