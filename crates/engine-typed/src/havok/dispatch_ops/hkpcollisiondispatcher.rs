use super::layouts::HkpCollisionDispatcher;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const AGENT2_FUNC: u32 = 0x9a0;
const AGENT2_TYPES: u32 = 0x1a0;
const AGENT2_TYPES_PRED: u32 = 0x5a0;
const AGENT3_FUNC: u32 = 0x16b0;
const AGENT3_TYPES: u32 = 0xeb0;
const AGENT3_TYPES_PRED: u32 = 0x12b0;
const DEFAULT_AGENT2_FUNCS: [u32; 4] = [0x00d1_0790, 0x00d1_0770, 0x00d1_0760, 0x00d1_0780];
const DEFAULT_AGENT3_FIRST: u32 = 0x00cf_b050;
const DEFAULT_AGENT3_SECOND: u32 = 0x00cf_b060;
const DEFAULT_AGENT3_THIRD: u32 = 0x00cf_b070;
const TYPE_COUNT: u32 = 32;
const UNSET_PRIORITY: u8 = 100;
fn dispatcher_address(this: Ptr<HkpCollisionDispatcher>, offset: u32) -> u32 {
    this.addr().wrapping_add(offset)
}
const ANY_TYPE: i32 = -1;
fn format_override_warning(e: &mut Engine, entry: u32, type_a: i32, type_b: i32) {
    let registered_a = e.mem.i8(entry) as i32;
    let registered_b = e.mem.i8(entry + 1) as i32;
    let name_registered_a = typed_call!(
        FAMILY,
        0x00d4_64f0,
        crate::havok::scalar::hk_get_shape_type_name(e, registered_a as u32)
    );
    let name_registered_b = typed_call!(
        FAMILY,
        0x00d4_64f0,
        crate::havok::scalar::hk_get_shape_type_name(e, registered_b as u32)
    );
    let name_a = typed_call!(
        FAMILY,
        0x00d4_64f0,
        crate::havok::scalar::hk_get_shape_type_name(e, type_a as u32)
    );
    let name_b = typed_call!(
        FAMILY,
        0x00d4_64f0,
        crate::havok::scalar::hk_get_shape_type_name(e, type_b as u32)
    );
    e.with_stack(0x400, |e, buffer| {
        e.call(
            STRING_SNPRINTF,
            &args![
                buffer,
                1000u32,
                OVERRIDE_WARNING_FORMAT,
                name_a,
                name_b,
                name_registered_a,
                name_registered_b
            ],
        );
    });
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
const OVERRIDE_WARNING_FORMAT: u32 = 0x010c_c698;
const STRING_SNPRINTF: u32 = 0x00cb_0f60;
const HAS_ALTERNATE_TYPE: u32 = 0x110;
// Typed from 00cfb080
pub fn init_tables_resets_the_agent_tables(e: &mut Engine, this: Ptr<HkpCollisionDispatcher>) {
    e.set(this, HkpCollisionDispatcher::m_numAgent2Types, 1);
    e.set(this, HkpCollisionDispatcher::m_numAgent3Types, 1);
    for index in 0..TYPE_COUNT * TYPE_COUNT {
        if e.get(this, HkpCollisionDispatcher::m_debugAgent2Table) != 0 {
            for table in [
                HkpCollisionDispatcher::m_debugAgent2Table,
                HkpCollisionDispatcher::m_debugAgent2TablePred,
                HkpCollisionDispatcher::m_debugAgent3Table,
                HkpCollisionDispatcher::m_debugAgent3TablePred,
            ] {
                let base = e.get(this, table);
                e.mem
                    .set_u8(base.wrapping_add(3 * index + 2), UNSET_PRIORITY);
            }
        }
        for table in [
            AGENT2_TYPES,
            AGENT3_TYPES,
            AGENT2_TYPES_PRED,
            AGENT3_TYPES_PRED,
        ] {
            e.mem.set_u8(dispatcher_address(this, table + index), 0);
        }
    }
    for (slot, function) in DEFAULT_AGENT2_FUNCS.into_iter().enumerate() {
        e.mem.set_u32(
            dispatcher_address(
                this,
                AGENT2_FUNC + 4 * u32::try_from(slot).expect("index fits in a game word"),
            ),
            function,
        );
    }
    // `m_isFlipped` and `m_isPredictive` of the default agent.
    e.mem
        .set_u8(dispatcher_address(this, AGENT2_FUNC + 0x10), 0);
    e.mem
        .set_u8(dispatcher_address(this, AGENT2_FUNC + 0x11), 1);
    e.mem
        .set_u32(dispatcher_address(this, AGENT3_FUNC), DEFAULT_AGENT3_FIRST);
    e.mem.set_u32(
        dispatcher_address(this, AGENT3_FUNC + 4),
        DEFAULT_AGENT3_SECOND,
    );
    for offset in [0x8, 0xc, 0x10, 0x14, 0x18, 0x1c, 0x28, 0x20, 0x24] {
        e.mem
            .set_u32(dispatcher_address(this, AGENT3_FUNC + offset), 0);
    }
    e.mem.set_u32(
        dispatcher_address(this, AGENT3_FUNC + 0x2c),
        DEFAULT_AGENT3_THIRD,
    );
    e.mem
        .set_u32(dispatcher_address(this, AGENT3_FUNC + 0x40), 0);
    typed_call!(FAMILY,0x00d9_23b0, crate::havok::sdk::support_96_calls_slot_1c_of_the_held_object::default_registration_builds_the_function_table_and_registers_it_for_all_types(e, this.addr()));
    e.set(
        this,
        HkpCollisionDispatcher::m_collisionAgentRegistered,
        false,
    );
    if e.get(this, HkpCollisionDispatcher::m_debugAgent3Table) != 0 {
        for index in 0..TYPE_COUNT * TYPE_COUNT {
            for table in [
                HkpCollisionDispatcher::m_debugAgent3Table,
                HkpCollisionDispatcher::m_debugAgent3TablePred,
            ] {
                let base = e.get(this, table);
                e.mem
                    .set_u8(base.wrapping_add(3 * index + 2), UNSET_PRIORITY);
            }
        }
    }
}

// Typed from 00cfb2a0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_collision_dispatcher_internal_register_collision_agent(
    e: &mut Engine,
    this: Ptr<HkpCollisionDispatcher>,
    table: u32,
    value: u32,
    type_a: i32,
    type_b: i32,
    original_a: u32,
    original_b: u32,
    debug_table: u32,
    depth: i32,
) {
    visit_hkp_collision_dispatcher_internal_register_collision_agent(
        e,
        this,
        table,
        value,
        type_a,
        type_b,
        original_a,
        original_b,
        debug_table,
        depth,
    )
}

#[allow(clippy::too_many_arguments)] // Registered argument list.
fn visit_hkp_collision_dispatcher_internal_register_collision_agent(
    e: &mut Engine,
    this: Ptr<HkpCollisionDispatcher>,
    table: u32,
    value: u32,
    type_a: i32,
    type_b: i32,
    original_a: u32,
    original_b: u32,
    debug_table: u32,
    depth: i32,
) {
    e.set(
        this,
        HkpCollisionDispatcher::m_collisionAgentRegistered,
        true,
    );
    let mut index = 0;
    while index < e.get(this, HkpCollisionDispatcher::m_shapeInheritanceSize) {
        let (primary, alternate) = shape_inheritance_entry(e, this, index);
        if alternate == type_a as u32 {
            visit_hkp_collision_dispatcher_internal_register_collision_agent(
                e,
                this,
                table,
                value,
                primary as i32,
                type_b,
                original_a,
                original_b,
                debug_table,
                depth + 1,
            );
        }
        if alternate == type_b as u32 {
            visit_hkp_collision_dispatcher_internal_register_collision_agent(
                e,
                this,
                table,
                value,
                type_a,
                primary as i32,
                original_a,
                original_b,
                debug_table,
                depth + 1,
            );
        }
        index += 1;
    }

    let (mut first_a, mut end_a) = (type_a, type_a.wrapping_add(1));
    let (mut first_b, mut end_b) = (type_b, type_b.wrapping_add(1));
    let mut total_depth = depth;
    if type_a == ANY_TYPE {
        total_depth += 1;
        first_a = 1;
        end_a = TYPE_COUNT as i32;
    }
    if type_b == ANY_TYPE {
        total_depth += 1;
        first_b = 1;
        end_b = TYPE_COUNT as i32;
    }
    for a in first_a..end_a {
        for b in first_b..end_b {
            let pair = (a as u32).wrapping_mul(TYPE_COUNT).wrapping_add(b as u32);
            e.mem
                .set_u8(table.wrapping_add(pair), value.to_le_bytes()[0]);
            if debug_table == 0 {
                continue;
            }
            let entry = debug_table.wrapping_add(pair.wrapping_mul(3));
            let existing = e.mem.i8(entry + 2) as i32;
            if e.get(this, HkpCollisionDispatcher::m_checkEnabled) && total_depth > existing {
                format_override_warning(e, entry, type_a, type_b);
            }
            e.mem.set_u8(entry, original_a.to_le_bytes()[0]);
            e.mem.set_u8(entry + 1, original_b.to_le_bytes()[0]);
            e.mem.set_u8(entry + 2, total_depth.to_le_bytes()[0]);
        }
    }
}

// Typed from 00cfb510
pub fn merge_alternate_type_flags(
    e: &mut Engine,
    this: Ptr<HkpCollisionDispatcher>,
    target: u32,
    source: u32,
    depth: u32,
) {
    visit_merge_alternate_type_flags(e, this, target, source, depth)
}

#[allow(clippy::only_used_in_recursion)] // Forward the complete argument list to child calls.
fn visit_merge_alternate_type_flags(
    e: &mut Engine,
    this: Ptr<HkpCollisionDispatcher>,
    target: u32,
    source: u32,
    depth: u32,
) {
    let source_flags = e
        .mem
        .u32(dispatcher_address(this, HAS_ALTERNATE_TYPE + 4 * source));
    let target_word = dispatcher_address(this, HAS_ALTERNATE_TYPE + 4 * target);
    let merged = e.mem.u32(target_word) | source_flags;
    e.mem.set_u32(target_word, merged);
    let mut index = 0;
    while index < e.get(this, HkpCollisionDispatcher::m_shapeInheritanceSize) {
        let (primary, alternate) = shape_inheritance_entry(e, this, index);
        if alternate == target {
            visit_merge_alternate_type_flags(e, this, primary, alternate, depth + 1);
        }
        index += 1;
    }
}

// Typed from 00cfbb40
pub fn free_debug_tables(e: &mut Engine, this: Ptr<HkpCollisionDispatcher>) {
    if e.get(this, HkpCollisionDispatcher::m_debugAgent2Table) == 0 {
        return;
    }
    for table in [
        HkpCollisionDispatcher::m_debugAgent2Table,
        HkpCollisionDispatcher::m_debugAgent2TablePred,
        HkpCollisionDispatcher::m_debugAgent3Table,
        HkpCollisionDispatcher::m_debugAgent3TablePred,
    ] {
        let block = e.get(this, table);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x14);
        e.vcall(allocator, 8, &args![block, 0xc00u32]);
    }
    for table in [
        HkpCollisionDispatcher::m_debugAgent2Table,
        HkpCollisionDispatcher::m_debugAgent2TablePred,
        HkpCollisionDispatcher::m_debugAgent3Table,
        HkpCollisionDispatcher::m_debugAgent3TablePred,
    ] {
        e.set(this, table, 0);
    }
}
