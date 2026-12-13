use super::layouts::HkpCollisionDispatcher;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn dispatcher_address(this: Ptr<HkpCollisionDispatcher>, offset: u32) -> u32 {
    this.addr().wrapping_add(offset)
}
fn shape_inheritance_entry(
    e: &Engine,
    this: Ptr<HkpCollisionDispatcher>,
    index: i32,
) -> (u32, u32) {
    let data = e.get(this, HkpCollisionDispatcher::m_shapeInheritanceData);
    let entry = data.wrapping_add((index as u32).wrapping_mul(8));
    (e.mem.u32(entry), e.mem.u32(entry + 4))
}
const ADD_REFERENCE: u32 = 0x00c9_0510;
const AGENT2_FUNC: u32 = 0x9a0;
const AGENT2_FUNCS_SIZE: u32 = 0x14;
const AGENT3_FUNC: u32 = 0x16b0;
const AGENT3_FUNCS_SIZE: u32 = 0x50;
const CONTACT_MGR_FACTORY_COUNT: u32 = 64;
const DISPATCHER_VTABLE: u32 = 0x010c_c7c0;
const HAS_ALTERNATE_TYPE: u32 = 0x110;
const TYPE_COUNT: u32 = 32;
const REFERENCED_OBJECT_VTABLE: u32 = 0x0102_e388;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00cfbf60
pub fn register_alternate_shape_type_appends_and_grows(
    e: &mut Engine,
    this: Ptr<HkpCollisionDispatcher>,
    primary: u32,
    alternate: u32,
) {
    let mut index = 0;
    while index < e.get(this, HkpCollisionDispatcher::m_shapeInheritanceSize) {
        let (entry_primary, entry_alternate) = shape_inheritance_entry(e, this, index);
        if entry_primary == primary && entry_alternate == alternate {
            let size = e.get(this, HkpCollisionDispatcher::m_shapeInheritanceSize) - 1;
            e.set(this, HkpCollisionDispatcher::m_shapeInheritanceSize, size);
            let data = e.get(this, HkpCollisionDispatcher::m_shapeInheritanceData);
            for entry in index..size {
                let from = data.wrapping_add((entry as u32 + 1).wrapping_mul(8));
                let to = data.wrapping_add((entry as u32).wrapping_mul(8));
                let (first, second) = (e.mem.u32(from), e.mem.u32(from + 4));
                e.mem.set_u32(to, first);
                e.mem.set_u32(to + 4, second);
            }
        } else {
            index += 1;
        }
    }
    typed_call!(
        FAMILY,
        0x00cf_b510,
        crate::havok::dispatch_ops::hkpcollisiondispatcher::merge_alternate_type_flags(
            e,
            this.cast(),
            primary,
            alternate,
            0
        )
    );
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity_and_flags = e.get(
        this,
        HkpCollisionDispatcher::m_shapeInheritanceCapacityAndFlags,
    );
    if e.get(this, HkpCollisionDispatcher::m_shapeInheritanceSize)
        == (capacity_and_flags & 0x3fff_ffff) as i32
    {
        let allocator = e.mem.u32(router + 0x10);
        let array = dispatcher_address(this, 0x1e24);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 8u32 as i32)
        );
    }
    let size = e.get(this, HkpCollisionDispatcher::m_shapeInheritanceSize);
    let data = e.get(this, HkpCollisionDispatcher::m_shapeInheritanceData);
    let entry = data.wrapping_add((size as u32).wrapping_mul(8));
    e.mem.set_u32(entry, primary);
    e.mem.set_u32(entry + 4, alternate);
    e.set(
        this,
        HkpCollisionDispatcher::m_shapeInheritanceSize,
        size.wrapping_add(1),
    );
}

// Typed from 00cfc030
pub fn constructor_initialises_the_dispatcher(
    e: &mut Engine,
    this: Ptr<HkpCollisionDispatcher>,
    default_agent: u32,
    contact_mgr_factory: u32,
) -> Ptr<HkpCollisionDispatcher> {
    e.set(
        this,
        HkpCollisionDispatcher::m_defaultCollisionAgent,
        default_agent,
    );
    e.set(this, HkpCollisionDispatcher::m_referenceCount, 1);
    e.set(this, HkpCollisionDispatcher::vtable, DISPATCHER_VTABLE);
    for index in 0..64 {
        let entry = dispatcher_address(this, AGENT2_FUNC + 0x10 + index * AGENT2_FUNCS_SIZE);
        e.mem.set_u8(entry, 0);
        e.mem.set_u8(entry + 1, 0);
    }
    for index in 0..16 {
        let entry = dispatcher_address(this, AGENT3_FUNC + index * AGENT3_FUNCS_SIZE);
        e.mem.set_u8(entry + 0x30, 0);
        e.mem.set_u8(entry + 0x31, 0);
        e.mem.set_u8(entry + 0x32, 0);
        for offset in [0x18, 0x1c, 0x20, 0x24, 0x28] {
            e.mem.set_u32(entry + offset, 0);
        }
    }
    e.set(this, HkpCollisionDispatcher::m_shapeInheritanceData, 0);
    e.set(this, HkpCollisionDispatcher::m_shapeInheritanceSize, 0);
    e.set(
        this,
        HkpCollisionDispatcher::m_shapeInheritanceCapacityAndFlags,
        0x8000_0000,
    );
    e.set(this, HkpCollisionDispatcher::m_debugAgent2Table, 0);
    e.set(this, HkpCollisionDispatcher::m_debugAgent2TablePred, 0);
    e.set(this, HkpCollisionDispatcher::m_debugAgent3Table, 0);
    e.set(this, HkpCollisionDispatcher::m_debugAgent3TablePred, 0);
    e.set(
        this,
        HkpCollisionDispatcher::m_collisionAgentRegistered,
        false,
    );
    e.set(this, HkpCollisionDispatcher::m_checkEnabled, true);
    e.set(this, HkpCollisionDispatcher::m_numAgent3Types, 0);
    e.set(
        this,
        HkpCollisionDispatcher::m_midphaseAgent3Registered,
        false,
    );
    for index in 0..CONTACT_MGR_FACTORY_COUNT {
        e.mem.set_u32(
            dispatcher_address(this, 0xc + 4 * index),
            contact_mgr_factory,
        );
        if contact_mgr_factory != 0 {
            e.call(ADD_REFERENCE, &args![contact_mgr_factory]);
        }
    }
    for index in 0..TYPE_COUNT {
        e.mem.set_u32(
            dispatcher_address(this, HAS_ALTERNATE_TYPE + 4 * index),
            1 << index,
        );
    }
    typed_call!(
        FAMILY,
        0x00cf_b080,
        crate::havok::dispatch_ops::hkpcollisiondispatcher::init_tables_resets_the_agent_tables(
            e,
            this.cast()
        )
    );
    e.set(this, HkpCollisionDispatcher::m_agent3Registered, false);
    this
}

// Typed from 00cfc140
pub fn destructor_releases_factories_and_the_array(
    e: &mut Engine,
    this: Ptr<HkpCollisionDispatcher>,
) {
    e.set(this, HkpCollisionDispatcher::vtable, DISPATCHER_VTABLE);
    typed_call!(
        FAMILY,
        0x00cf_bb40,
        crate::havok::dispatch_ops::hkpcollisiondispatcher::free_debug_tables(e, this.cast())
    );
    for index in 0..CONTACT_MGR_FACTORY_COUNT {
        let factory = e.mem.u32(dispatcher_address(this, 0xc + 4 * index));
        if factory != 0 {
            e.call(REMOVE_REFERENCE, &args![factory]);
        }
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.set(this, HkpCollisionDispatcher::m_shapeInheritanceSize, 0);
    let capacity_and_flags = e.get(
        this,
        HkpCollisionDispatcher::m_shapeInheritanceCapacityAndFlags,
    );
    if (capacity_and_flags as i32) >= 0 {
        let data = e.get(this, HkpCollisionDispatcher::m_shapeInheritanceData);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity_and_flags & 0x3fff_ffff).wrapping_mul(8)],
        );
    }
    e.set(this, HkpCollisionDispatcher::m_shapeInheritanceData, 0);
    e.set(
        this,
        HkpCollisionDispatcher::m_shapeInheritanceCapacityAndFlags,
        0x8000_0000,
    );
    e.set(
        this,
        HkpCollisionDispatcher::vtable,
        REFERENCED_OBJECT_VTABLE,
    );
}
