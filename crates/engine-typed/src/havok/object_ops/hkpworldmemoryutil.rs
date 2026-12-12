use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SPLIT_SIMULATION_ISLAND: u32 = 0x00cb_6e70;
fn memory_available(e: &mut Engine, usage: u32) -> bool {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let checker = e.mem.u32(router + 0x18);
    let bytes = e.mem.u32(usage);
    e.vcall(checker, 0x20, &args![bytes]).bool()
}
// Typed from 00d01bc0
pub fn hkp_world_memory_util_check_memory_for_integration(e: &mut Engine, world: Ptr) {
    let w = world.addr();
    typed_call!(
        FAMILY,
        0x00c9_1180,
        crate::havok::hkpworld_c::lock_world(e, Ptr::new(w))
    );
    let saved = e.mem.u32(w + 0xb4);
    e.with_stack(0xc, |e, usage| {
        let usage = usage.addr();
        typed_call!(FAMILY,0x00c9_2b50, crate::havok::hkpworld_e::mem_usage_for_integration(e, Ptr::new(w), usage));
        if !memory_available(e, usage) {
            loop {
                let mut island = e.mem.u32(usage + 8);
                let mut bits = (e.mem.u8(island + 0x25) >> 2) & 3;
                while bits != 0 {
                    let largest = e.mem.u32(usage);
                    let start = island;
                    if bits != 0 {
                        loop {
                            e.call(SPLIT_SIMULATION_ISLAND, &args![w, start]);
                            typed_call!(FAMILY,0x00c9_2b50, crate::havok::hkpworld_e::mem_usage_for_integration(e, Ptr::new(w), usage));
                            island = e.mem.u32(usage + 8);
                            if island != start || e.mem.u32(usage) != largest {
                                break;
                            }
                            let halved = e.mem.u32(w + 0xb4) >> 1;
                            e.mem.set_u32(w + 0xb4, halved);
                            if e.mem.u8(island + 0x25) & 0xc == 0 {
                                break;
                            }
                        }
                    }
                    bits = (e.mem.u8(island + 0x25) >> 2) & 3;
                }
                if !memory_available(e, usage) {
                    let island = e.mem.u32(usage + 8);
                    if typed_call!(FAMILY,0x00d0_77d0, crate::havok::record_ops::hkpsimulationisland::a_temporary_entity_array_is_made_on_the_stack_allocator(e, Ptr::new(island))) == 0 {
                        let flags = (e.mem.u8(island + 0x25) & 0xf7) | 4;
                        e.mem.set_u8(island + 0x25, flags);
                    } else {
                        let watch_dog = typed_call!(FAMILY,0x00c9_3570, crate::havok::hkpworld_a::memory_watch_dog(e, Ptr::new(w))).addr();
                        e.vcall(watch_dog, 0x14, &args![island, 0u32]);
                        typed_call!(FAMILY,0x00c9_2b50, crate::havok::hkpworld_e::mem_usage_for_integration(e, Ptr::new(w), usage));
                    }
                }
                if memory_available(e, usage) {
                    break;
                }
            }
        }
    });
    e.mem.set_u32(w + 0xb4, saved);
    typed_call!(
        FAMILY,
        0x00c9_1190,
        crate::havok::hkpworld_c::unlock_world(e, Ptr::new(w))
    );
}

// Typed from 00d01ce0
pub fn runs_the_simulation_steps_the_mode_asks_for(e: &mut Engine, world: Ptr) -> u32 {
    let w = world.addr();
    let simulation = e.mem.u32(w + 8);
    let mode = e.mem.u32(simulation + 0x28);
    if mode == 0 || mode == 2 {
        let simulation = e.mem.u32(w + 8);
        e.vcall(simulation, 0x14, &args![]);
    }
    let simulation = e.mem.u32(w + 8);
    let mode = e.mem.u32(simulation + 0x28);
    if mode == 0 || mode == 3 {
        e.vcall(simulation, 0x18, &args![]).u32()
    } else {
        mode
    }
}

// Typed from 00d01df0
pub fn hkp_world_memory_util_try_to_recover_from_memory_errors(e: &mut Engine, world: Ptr) {
    let w = world.addr();
    if typed_call!(
        FAMILY,
        0x00c9_3570,
        crate::havok::hkpworld_a::memory_watch_dog(e, Ptr::new(w))
    )
    .addr()
        == 0
    {
        return;
    }
    let simulation = e.mem.u32(w + 8);
    if e.mem.u32(simulation + 0x28) == 0 {
        return;
    }
    let mut remaining = 10i32;
    loop {
        let before = remaining;
        remaining -= 1;
        if before <= 0 {
            break;
        }
        let watch_dog = typed_call!(
            FAMILY,
            0x00c9_3570,
            crate::havok::hkpworld_a::memory_watch_dog(e, Ptr::new(w))
        )
        .addr();
        e.vcall(watch_dog, 0x10, &args![w]);
        typed_call!(
            FAMILY,
            0x00d8_8040,
            crate::havok::sdk::hkmemoryexceptiontestingutil::hk_set_out_of_memory_state(e, 0u32)
        );
        typed_call!(FAMILY,0x00d0_1ce0, crate::havok::object_ops::hkpworldmemoryutil::runs_the_simulation_steps_the_mode_asks_for(e, Ptr::new(w)));
        let simulation = e.mem.u32(w + 8);
        if e.mem.u32(simulation + 0x28) == 0 {
            break;
        }
    }
}
