use super::layouts::HkpCollisionDispatcher;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const AGENT2_TYPES: u32 = 0x1a0;
const AGENT2_TYPES_PRED: u32 = 0x5a0;
const AGENT3_TYPES: u32 = 0xeb0;
const AGENT3_TYPES_PRED: u32 = 0x12b0;
fn dispatcher_address(this: Ptr<HkpCollisionDispatcher>, offset: u32) -> u32 {
    this.addr().wrapping_add(offset)
}
fn store_agent2_funcs(e: &mut Engine, this: Ptr<HkpCollisionDispatcher>, funcs: Ptr) {
    let index = e.get(this, HkpCollisionDispatcher::m_numAgent2Types) as u32;
    let entry = dispatcher_address(
        this,
        AGENT2_FUNC.wrapping_add(index.wrapping_mul(AGENT2_FUNCS_SIZE)),
    );
    for word in 0..5 {
        let value = e.mem.u32(funcs.addr() + 4 * word);
        e.mem.set_u32(entry + 4 * word, value);
    }
}
const AGENT2_FUNC: u32 = 0x9a0;
const AGENT2_FUNCS_SIZE: u32 = 0x14;
fn store_agent3_funcs(
    e: &mut Engine,
    this: Ptr<HkpCollisionDispatcher>,
    index: u32,
    words: &[u32; 16],
    symmetric: u32,
) {
    let entry = dispatcher_address(
        this,
        AGENT3_FUNC.wrapping_add(index.wrapping_mul(AGENT3_FUNCS_SIZE)),
    );
    for (word, value) in words.iter().enumerate() {
        e.mem.set_u32(
            entry + 4 * u32::try_from(word).expect("sixteen function words"),
            *value,
        );
    }
    e.mem.set_u32(entry + 0x40, symmetric);
}
const AGENT3_FUNC: u32 = 0x16b0;
const AGENT3_FUNCS_SIZE: u32 = 0x50;
// Typed from 00cfbbe0
pub fn register_pair_tables(
    e: &mut Engine,
    this: Ptr<HkpCollisionDispatcher>,
    funcs: Ptr,
    type_a: i32,
    type_b: i32,
) {
    store_agent2_funcs(e, this, funcs);

    let debug = e.get(this, HkpCollisionDispatcher::m_debugAgent3Table);
    typed_call!(FAMILY,0x00cf_b2a0, crate::havok::dispatch_ops::hkpcollisiondispatcher::hkp_collision_dispatcher_internal_register_collision_agent(e, this.cast(), dispatcher_address(this, AGENT3_TYPES), 1, type_a, type_b, type_a as u32, type_b as u32, debug, 0i32));
    let index = e.get(this, HkpCollisionDispatcher::m_numAgent2Types) as u32;
    let debug = e.get(this, HkpCollisionDispatcher::m_debugAgent2Table);
    typed_call!(FAMILY,0x00cf_b2a0, crate::havok::dispatch_ops::hkpcollisiondispatcher::hkp_collision_dispatcher_internal_register_collision_agent(e, this.cast(), dispatcher_address(this, AGENT2_TYPES), index, type_a, type_b, type_a as u32, type_b as u32, debug, 0i32));
    if e.mem.u8(funcs.addr() + 0x11) != 0 {
        let debug = e.get(this, HkpCollisionDispatcher::m_debugAgent3TablePred);
        typed_call!(FAMILY,0x00cf_b2a0, crate::havok::dispatch_ops::hkpcollisiondispatcher::hkp_collision_dispatcher_internal_register_collision_agent(e, this.cast(), dispatcher_address(this, AGENT3_TYPES_PRED), 1, type_a, type_b, type_a as u32, type_b as u32, debug, 0i32));
        let index = e.get(this, HkpCollisionDispatcher::m_numAgent2Types) as u32;
        let debug = e.get(this, HkpCollisionDispatcher::m_debugAgent2TablePred);
        typed_call!(FAMILY,0x00cf_b2a0, crate::havok::dispatch_ops::hkpcollisiondispatcher::hkp_collision_dispatcher_internal_register_collision_agent(e, this.cast(), dispatcher_address(this, AGENT2_TYPES_PRED), index, type_a, type_b, type_a as u32, type_b as u32, debug, 0i32));
    }
    let count = e.get(this, HkpCollisionDispatcher::m_numAgent2Types);
    e.set(
        this,
        HkpCollisionDispatcher::m_numAgent2Types,
        count.wrapping_add(1),
    );
}

// Typed from 00cfbcc0
pub fn register_legacy_pair(
    e: &mut Engine,
    this: Ptr<HkpCollisionDispatcher>,
    funcs: Ptr,
    type_a: i32,
    type_b: i32,
) {
    store_agent2_funcs(e, this, funcs);

    let index = e.get(this, HkpCollisionDispatcher::m_numAgent2Types) as u32;
    let debug = e.get(this, HkpCollisionDispatcher::m_debugAgent2Table);
    typed_call!(FAMILY,0x00cf_b2a0, crate::havok::dispatch_ops::hkpcollisiondispatcher::hkp_collision_dispatcher_internal_register_collision_agent(e, this.cast(), dispatcher_address(this, AGENT2_TYPES), index, type_a, type_b, type_a as u32, type_b as u32, debug, 0i32));
    if e.mem.u8(funcs.addr() + 0x11) != 0 {
        let index = e.get(this, HkpCollisionDispatcher::m_numAgent2Types) as u32;
        let debug = e.get(this, HkpCollisionDispatcher::m_debugAgent2TablePred);
        typed_call!(FAMILY,0x00cf_b2a0, crate::havok::dispatch_ops::hkpcollisiondispatcher::hkp_collision_dispatcher_internal_register_collision_agent(e, this.cast(), dispatcher_address(this, AGENT2_TYPES_PRED), index, type_a, type_b, type_a as u32, type_b as u32, debug, 0i32));
    }
    let count = e.get(this, HkpCollisionDispatcher::m_numAgent2Types);
    e.set(
        this,
        HkpCollisionDispatcher::m_numAgent2Types,
        count.wrapping_add(1),
    );
}

// Typed from 00cfbd60
pub fn register_symmetric_pair(
    e: &mut Engine,
    this: Ptr<HkpCollisionDispatcher>,
    funcs: Ptr,
    type_a: i32,
    type_b: i32,
) -> u32 {
    e.set(this, HkpCollisionDispatcher::m_agent3Registered, true);
    let words: [u32; 16] = std::array::from_fn(|word| {
        e.mem
            .u32(funcs.addr() + 4 * u32::try_from(word).expect("sixteen function words"))
    });
    let predictive = words[0xc] & 0xff != 0;
    let ignore_symmetric = words[0xc] & 0xff00 != 0;
    let reuse_previous = words[0xc] & 0xff0000 != 0;

    let mut symmetric = 0u32;
    if type_a != type_b && !ignore_symmetric {
        symmetric = 2;
        let index = e.get(this, HkpCollisionDispatcher::m_numAgent3Types) as u32;
        store_agent3_funcs(e, this, index, &words, symmetric);
        let debug = e.get(this, HkpCollisionDispatcher::m_debugAgent3Table);
        typed_call!(FAMILY,0x00cf_b2a0, crate::havok::dispatch_ops::hkpcollisiondispatcher::hkp_collision_dispatcher_internal_register_collision_agent(e, this.cast(), dispatcher_address(this, AGENT3_TYPES), index, type_b, type_a, type_b as u32, type_a as u32, debug, 0i32));
        if predictive {
            let index = e.get(this, HkpCollisionDispatcher::m_numAgent3Types) as u32;
            let debug = e.get(this, HkpCollisionDispatcher::m_debugAgent3TablePred);
            typed_call!(FAMILY,0x00cf_b2a0, crate::havok::dispatch_ops::hkpcollisiondispatcher::hkp_collision_dispatcher_internal_register_collision_agent(e, this.cast(), dispatcher_address(this, AGENT3_TYPES_PRED), index, type_b, type_a, type_b as u32, type_a as u32, debug, 0i32));
        }
        let count = e.get(this, HkpCollisionDispatcher::m_numAgent3Types);
        e.set(
            this,
            HkpCollisionDispatcher::m_numAgent3Types,
            count.wrapping_add(1),
        );
        symmetric = 1;
    }
    let mut index = e.get(this, HkpCollisionDispatcher::m_numAgent3Types) as u32;
    if !reuse_previous {
        e.set(
            this,
            HkpCollisionDispatcher::m_numAgent3Types,
            (index as i32).wrapping_add(1),
        );
        store_agent3_funcs(e, this, index, &words, symmetric);
    } else {
        index = index.wrapping_sub(1);
    }
    let debug = e.get(this, HkpCollisionDispatcher::m_debugAgent3Table);
    typed_call!(FAMILY,0x00cf_b2a0, crate::havok::dispatch_ops::hkpcollisiondispatcher::hkp_collision_dispatcher_internal_register_collision_agent(e, this.cast(), dispatcher_address(this, AGENT3_TYPES), index, type_a, type_b, type_a as u32, type_b as u32, debug, 0i32));
    if predictive {
        let debug = e.get(this, HkpCollisionDispatcher::m_debugAgent3TablePred);
        typed_call!(FAMILY,0x00cf_b2a0, crate::havok::dispatch_ops::hkpcollisiondispatcher::hkp_collision_dispatcher_internal_register_collision_agent(e, this.cast(), dispatcher_address(this, AGENT3_TYPES_PRED), index, type_a, type_b, type_a as u32, type_b as u32, debug, 0i32));
    }
    index
}
