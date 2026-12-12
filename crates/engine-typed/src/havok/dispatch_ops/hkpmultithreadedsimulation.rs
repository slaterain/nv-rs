use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn handle_owner(e: &Engine, handle: u32) -> u32 {
    handle.wrapping_add(signed_byte(e, handle + 5))
}
fn signed_byte(e: &Engine, addr: u32) -> u32 {
    i32::from(e.mem.i8(addr)) as u32
}
const CONTINUOUS_CONSTRUCT: u32 = 0x00d0_d020;
const DONT_DEALLOCATE_FLAG: u32 = 0x8000_0000;
const LISTENER_VTABLES: [u32; 3] = [0x010c_cb84, 0x010c_cb94, 0x010c_cba4];
const MAX_PAIRS: u32 = 10000;
const SIMULATION_VTABLE: u32 = 0x010c_cbc4;
const SIM_ADD_PAIRS: u32 = 0x6c;
const SIM_CONFIG: u32 = 0xb4;
const SIM_IN_STEP: u32 = 0x68;
const SIM_LISTENER_BORDER: u32 = 0x58;
const SIM_LISTENER_ENTITY: u32 = 0x50;
const SIM_LISTENER_PHANTOM: u32 = 0x60;
const SIM_REMOVE_PAIRS: u32 = 0x90;
const SIM_WORLD: u32 = 0x0c;
const SPIN_COUNT: u32 = 4000;
const CONTINUOUS_DESTRUCT: u32 = 0x00d0_d0d0;
const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
const LISTENER_BASE_VTABLE: u32 = 0x010c_63bc;
fn release_pairs(e: &mut Engine, array: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity & DONT_DEALLOCATE_FLAG == 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & CAPACITY_MASK) << 3],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, DONT_DEALLOCATE_FLAG);
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
// Typed from 00d02250
pub fn sort_pair_list(e: &mut Engine, list: u32) {
    let data = e.mem.u32(list);
    let size = e.mem.u32(list + 4);
    let end = data.wrapping_add(size.wrapping_mul(8));
    let mut pair = data;
    while pair < end {
        let (first, second) = (e.mem.u32(pair), e.mem.u32(pair + 4));
        let first_number = e.mem.i32(handle_owner(e, first) + 0x14);
        let second_number = e.mem.i32(handle_owner(e, second) + 0x14);
        if first_number > second_number {
            e.mem.set_u32(pair, second);
            e.mem.set_u32(pair + 4, first);
        }
        pair = pair.wrapping_add(8);
    }
    let count = e.mem.i32(list + 4);
    if count > 1 {
        let data = e.mem.u32(list);
        e.call(
            0x00d0_4200,
            &args![data, 0i32, count.wrapping_sub(1), 0x00d0_2160u32],
        );
    }
}

// Typed from 00d02c80
pub fn hkp_multi_threaded_simulation_construct(e: &mut Engine, this: Ptr, world: u32) -> Ptr {
    let me = this.addr();
    e.call(CONTINUOUS_CONSTRUCT, &args![me, world]);
    e.mem.set_u32(me, SIMULATION_VTABLE);
    for (offset, vtable) in [
        SIM_LISTENER_ENTITY,
        SIM_LISTENER_BORDER,
        SIM_LISTENER_PHANTOM,
    ]
    .into_iter()
    .zip(LISTENER_VTABLES)
    {
        e.mem.set_u32(me + offset, vtable);
        e.mem.set_u32(me + offset + 4, 0);
    }
    let border = me + SIM_LISTENER_BORDER;
    let phantom = me + SIM_LISTENER_PHANTOM;
    e.mem.set_u32(me + SIM_ADD_PAIRS, 0);
    e.mem.set_u32(me + SIM_ADD_PAIRS + 4, 0);
    e.mem.set_u32(me + SIM_ADD_PAIRS + 8, DONT_DEALLOCATE_FLAG);
    typed_call!(
        FAMILY,
        0x00cf_6da0,
        crate::havok::dispatch_ops::hkwin32criticalsection::hk_critical_section_hk_critical_section(
            e,
            Ptr::new(me + 0x78),
            SPIN_COUNT
        )
    );
    e.mem.set_u32(me + SIM_REMOVE_PAIRS, 0);
    e.mem.set_u32(me + SIM_REMOVE_PAIRS + 4, 0);
    e.mem
        .set_u32(me + SIM_REMOVE_PAIRS + 8, DONT_DEALLOCATE_FLAG);
    typed_call!(
        FAMILY,
        0x00cf_6da0,
        crate::havok::dispatch_ops::hkwin32criticalsection::hk_critical_section_hk_critical_section(
            e,
            Ptr::new(me + 0x9c),
            SPIN_COUNT
        )
    );
    typed_call!(
        FAMILY,
        0x00c9_0f30,
        crate::havok::hkpworld_b::multithread_config_new(e, Ptr::new(me + SIM_CONFIG))
    );
    typed_call!(
        FAMILY,
        0x00cf_6da0,
        crate::havok::dispatch_ops::hkwin32criticalsection::hk_critical_section_hk_critical_section(
            e,
            Ptr::new(me + 0x100),
            SPIN_COUNT
        )
    );
    typed_call!(
        FAMILY,
        0x00cf_6da0,
        crate::havok::dispatch_ops::hkwin32criticalsection::hk_critical_section_hk_critical_section(
            e,
            Ptr::new(me + 0x140),
            SPIN_COUNT
        )
    );
    e.mem.set_u32(me + 0xc0, 0);
    e.mem.set_u8(me + SIM_IN_STEP, 0);
    let own_world = e.mem.u32(me + SIM_WORLD);
    let broad_phase = e.mem.u32(own_world + 0x58);
    typed_call!(
        FAMILY,
        0x00d9_7070,
        crate::havok::object_ops::hkpbroadphase::hkp_broad_phase_enable_multi_threading(
            e,
            Ptr::new(broad_phase),
            MAX_PAIRS
        )
    );
    e.mem.set_u32(me + 0x54, me);
    e.mem.set_u32(me + 0x5c, me + 0x140);
    let table = e.mem.u32(world + 0x64);
    e.mem.set_u32(table + 0x24, me + SIM_LISTENER_ENTITY);
    for offset in [0x44, 0x28, 0x48] {
        e.mem.set_u32(table + offset, border);
    }
    e.mem.set_u32(me + 0x64, me + 0x140);
    for offset in [0x2c, 0x64, 0x4c, 0x68, 0x6c] {
        e.mem.set_u32(table + offset, phantom);
    }
    this
}

// Typed from 00d02da0
pub fn hkp_multi_threaded_simulation_destruct(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    e.mem.set_u32(me, SIMULATION_VTABLE);
    e.call(DELETE_CRITICAL_SECTION, &args![me + 0x140]);
    e.call(DELETE_CRITICAL_SECTION, &args![me + 0x100]);
    e.call(DELETE_CRITICAL_SECTION, &args![me + 0x9c]);
    release_pairs(e, me + SIM_REMOVE_PAIRS);
    e.call(DELETE_CRITICAL_SECTION, &args![me + 0x78]);
    release_pairs(e, me + SIM_ADD_PAIRS);
    for offset in [
        SIM_LISTENER_PHANTOM,
        SIM_LISTENER_BORDER,
        SIM_LISTENER_ENTITY,
    ] {
        e.mem.set_u32(me + offset, LISTENER_BASE_VTABLE);
    }
    e.call(CONTINUOUS_DESTRUCT, &args![me]);
}
