use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HEAP_FREE: u32 = 0x00aa_4060;
const HEAP_SINGLETON: u32 = 0x011f_6238;
// Typed from 00c66670
pub fn bhk_world_shutdown(e: &mut Engine) {
    let tls = e.tls();
    let saved_tls = e.mem.u32(tls + 0x2b4);
    e.mem.set_u32(tls + 0x2b4, 0x10);
    typed_call!(
        FAMILY,
        0x00c6_6570,
        crate::havok::dispatch_ops::bhkworld::bhk_on_startup_callback_invoke(e)
    );
    e.call(0x00c6_d340, &[]);
    e.call(0x00c6_d3c0, &[]);
    let collision_filter = e.global::<Ptr>(0x0126_77a8);
    if !collision_filter.is_null() {
        e.call(0x00c9_05b0, &args![collision_filter]);
        e.set_global(0x0126_77a8, 0u32);
    }
    let data = e.global::<Ptr>(0x0126_77d0);
    if !data.is_null() {
        typed_call!(FAMILY,0x00cb_f430, crate::havok::service_ops::bhkmultithreadedsystem::destructor_releases_then_runs_the_base_destructor(e, data.cast()));
        e.call(HEAP_FREE, &args![HEAP_SINGLETON, data]);
    }
    e.call(0x00cb_bcb0, &[]);
    let callback = e.global::<Ptr>(0x0126_77d4);
    e.vcall(callback.addr(), 8, &args![3u32]);
    e.vcall(callback.addr(), 0, &args![0u32]);
    e.set_global(0x0126_77d4, 0u32);
    typed_call!(
        FAMILY,
        0x00cb_bfb0,
        crate::havok::sdk::hkmemorysystem::the_instance_setter_stores_its_argument_in_the_global(
            e, 0u32
        )
    );
    e.mem.set_u32(tls + 0x2b4, saved_tls);
}

// Typed from 00c66ff0
pub fn bhk_collision_agent_update(e: &mut Engine, agent: Ptr, filter: Ptr) {
    let collidable = e.mem.u32(agent.addr() + 0x10);
    if collidable != 0 {
        let property = e.vcall(agent.addr(), 0x3c, &[]).u32();
        if property != 0 {
            // 00c67016: CMP dword ptr [EDI+0x14],0 (the whole word).
            let flags = e.mem.u32(filter.addr() + 0x14);
            let current = e.mem.u16(property + 0xc);
            e.mem.set_u16(
                property + 0xc,
                if flags == 0 {
                    current | 0x100
                } else {
                    current & 0xfeff
                },
            );
        }
        let flags = e.mem.u16(agent.addr() + 0xc);
        if e.mem.u8(filter.addr() + 0xc) & 1 != 0 {
            e.mem.set_u16(agent.addr() + 0xc, flags | 0x0c);
        } else {
            e.mem.set_u16(agent.addr() + 0xc, flags & 0xfffb);
        }
        if e.global::<u8>(0x011a_fe58) != 0 {
            typed_call!(
                FAMILY,
                0x00c6_6f10,
                crate::havok::dispatch_ops::bhkworld::bhk_world_assign_collision_group(
                    e,
                    Ptr::new(collidable),
                    filter
                )
            );
        }
        let filter_world = e.vcall(e.mem.u32(filter.addr()), 0x94, &[]).u32();
        let object_world = e.vcall(collidable, 0x94, &[]).u32();
        if object_world != filter_world {
            let current = e.mem.u16(agent.addr() + 0xc);
            if e.mem.u32(filter.addr() + 0x18) == 0 {
                e.mem.set_u16(agent.addr() + 0xc, current & 0xffbf);
            } else {
                e.mem.set_u16(agent.addr() + 0xc, current | 0x40);
            }
            e.vcall(collidable, 0x9c, &args![e.mem.u32(filter.addr())]);
        }
        e.with_stack(12, |e, contacts| {
            e.mem.set_f32(contacts.addr(), 0.0);
            e.mem.write(contacts.addr() + 4, &[0; 5]);
            let data_owner = e.mem.u32(agent.addr() + 8);
            e.vcall(data_owner, 0xb8, &args![contacts.addr()]);
        });
        let filter_object = e.mem.u32(filter.addr());
        if e.mem.u8(filter_object + 0x16) != 0 {
            e.vcall(agent.addr(), 0xc0, &args![1u32]);
        }
    }
    let filter_flags = e.mem.u32(filter.addr() + 0xc);
    e.mem.set_u32(filter.addr() + 0xc, filter_flags & !1);
    let count = e.mem.u32(filter.addr() + 0x14);
    e.mem.set_u32(filter.addr() + 0x14, count.wrapping_add(1));
}
