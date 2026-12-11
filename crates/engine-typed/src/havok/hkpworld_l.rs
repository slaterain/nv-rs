//! World construction, batch updates and broad phase movement.
const PROFILE_END: u32 = 0x010c_41f8;
use super::hkpworld_d::free_if_flagged;
use super::hkpworld_f::{
    array_entry, begin_critical_section, end_critical_section, operations_locked,
    phantom_operations_locked, profile_record_pair, queue_operation,
};
use super::hkpworld_h::{copy_byte, copy_float, copy_vector, copy_word, remove_phantom_from_list};
use super::hkpworld_k::{filter_base, profile_record, reserve_if_needed};
use super::world::{array_push_word, array_release, bump_array, bump_array_release, router_alloc};
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_load64, x87_m32, x87_quiet, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const MEMORY_ROUTER: u32 = 0x00c8_5750;
const SET_CACHED_SHAPE_DATA: u32 = 0x00c9_c040;
const SET_TIME_INFORMATION: u32 = 0x00cf_1480;
const FIRE_WORLD_ENTITY_ADDED: u32 = 0x00d0_0500;
const FIRE_ENTITY_ADDED: u32 = 0x00cf_fa00;
const ADD_PAIRS: u32 = 0x00cf_7080;
const HALF: u32 = 0x0101_1588;
const DYNAMICS_FLOAT_240: u32 = 0x240;
const DYNAMICS_WORD_2F4: u32 = 0x2f4;
const DYNAMICS_WORD_2F8: u32 = 0x2f8;
const DYNAMICS_BYTE_304: u32 = 0x304;
const DYNAMICS_BYTES_305: u32 = 0x305;
const DYNAMICS_FLOAT_308: u32 = 0x308;
const ENTITY_MOTION: u32 = 0xe0;
const ENTITY_SWEPT_TRANSFORM: u32 = 0xf0;
const ARRAY_RESERVE: u32 = 0x00c9_08c0;
const FIRE_PHANTOM_REMOVED: u32 = 0x00d0_0820;
const PHANTOM_BEFORE_REMOVE: u32 = 0x00d0_7b50;
const ISLAND_CONSTRUCT: u32 = 0x00d0_7830;
const ISLAND_ADD_ENTITY: u32 = 0x00d0_7420;
const REMOVE_PAIRS: u32 = 0x00cf_70f0;
const PROFILE_SECTION_END: u32 = 0x0107_6f38;
const PROFILE_INIT: u32 = 0x010c_6794;
const PROFILE_ADD_ENTITIES: u32 = 0x010c_67e0;
const PROFILE_ADD_BROADPHASE: u32 = 0x010c_67d0;
const PROFILE_CREATE_AGENTS: u32 = 0x010c_67c0;
const PROFILE_ADDED_CALLBACKS: u32 = 0x010c_67b4;
const CTOR_WORLD_VTABLE: u32 = 0x010c_6714;
const CTOR_HAVOK_VERSION: u32 = 0x111d4;
const CTOR_CREATE_BROAD_PHASE: u32 = 0x011b_37a0;
const CTOR_FORCE_MULTITHREADED: u32 = 0x0126_81dc;
const CTOR_ERROR_REPORTER: u32 = 0x0126_8360;
const CTOR_VERSION_TEXT_FIRST: u32 = 0x010c_687c;
const CTOR_VERSION_TEXT_SECOND: u32 = 0x010c_68a0;
const CTOR_VERSION_TEXT_LAST: u32 = 0x010c_68c0;
const CTOR_SOURCE_FILE: u32 = 0x010c_6864;
const CTOR_VERSION_MESSAGE_ID: u32 = 0x53c9_4b42;
const CTOR_VERSION_MESSAGE_LINE: u32 = 0xbb5;
const CTOR_ERROR_STREAM_CONSTRUCT: u32 = 0x00cb_1600;
const CTOR_STREAM_APPEND_TEXT: u32 = 0x00cc_01c0;
const CTOR_STREAM_APPEND_FIRST_INT: u32 = 0x00cc_0280;
const CTOR_STREAM_APPEND_SECOND_INT: u32 = 0x00cc_02d0;
const CTOR_ERROR_STREAM_DESTRUCT: u32 = 0x00cc_00e0;
const CTOR_OPERATION_QUEUE: u32 = 0x00cf_75c0;
const CTOR_SOLVER_TABLES: u32 = 0x00d1_0890;
const CTOR_BROAD_PHASE_DISPATCHER: u32 = 0x00cf_6f90;
const CTOR_ENTITY_ENTITY_LISTENER: u32 = 0x00d1_07d0;
const CTOR_CONTACT_MGR_FACTORY: u32 = 0x00cf_d450;
const CTOR_COLLISION_DISPATCHER: u32 = 0x00cf_c030;
const CTOR_DEFAULT_AGENT_FUNCTION: u32 = 0x00d1_0790;
const CTOR_DEFAULT_COLLISION_FILTER: u32 = 0x00cb_fba0;
const CTOR_SIMULATION: u32 = 0x00cf_87c0;
const CTOR_CONTINUOUS_SIMULATION: u32 = 0x00d0_d020;
const CTOR_MULTI_THREADED_SIMULATION: u32 = 0x00d0_2c80;
const CTOR_CRITICAL_SECTION: u32 = 0x00cf_6da0;
const CTOR_COLLISION_QUALITY: u32 = 0x00cf_b570;
const CTOR_SIMULATION_ISLAND: u32 = 0x00d0_7830;
const CTOR_ARRAY_GROW: u32 = 0x00c9_0940;
const CTOR_RIGID_BODY_CINFO: u32 = 0x00cf_5ea0;
const CTOR_RIGID_BODY: u32 = 0x00ca_8c90;
const CTOR_BROAD_PHASE_BORDER: u32 = 0x00d0_b710;
const CTOR_MAINTENANCE_MGR: u32 = 0x00d0_b250;
const CTOR_COLLISION_CALLBACKS: u32 = 0x00d0_b040;
const CTOR_KD_TREE_MANAGER: u32 = 0x00d0_a2d0;
const CTOR_AABB_TREE_MANAGER: u32 = 0x00d0_8cf0;
const CTOR_MULTI_THREAD_CHECK_DISABLE: u32 = 0x00cf_6d20;
const CTOR_PHANTOM_LISTENER_VTABLE: u32 = 0x010c_63f0;
const CTOR_PHANTOM_LISTENER_TABLE: u32 = 0x010c_63e0;
const CTOR_BORDER_LISTENER_VTABLE: u32 = 0x010c_6410;
const CTOR_BORDER_LISTENER_TABLE: u32 = 0x010c_6400;
const CTOR_FILTER_TABLES: [u32; 5] = [
    0x010c_646c,
    0x010c_6460,
    0x010c_644c,
    0x010c_6440,
    0x010c_6434,
];
const CTOR_CONVEX_LIST_FILTER_VTABLE: u32 = 0x010c_63cc;
const CTOR_DEFAULT_GRAVITY: u32 = 0x010c_6860;
const CTOR_HUNDREDTH: u32 = 0x0101_3ea4;
const CTOR_NO_THRESHOLD: u32 = 0x010c_6848;
const CTOR_STEP_TIME: u32 = 0x010c_42e8;
const CTOR_LANE_FILLER: u32 = 0x0101_1d78;
const CTOR_EXTENT_SCALE: u32 = 0x010c_6844;
const CTOR_EXTENT_INVERSE_SCALE: u32 = 0x010c_6840;
const CTOR_SIGN_MASK: u32 = 0x010c_44d0;
const CTOR_TENTH: u32 = 0x0101_ffa0;
const CTOR_FRAME_FACTOR: u32 = 0x010c_6858;
const CTOR_FOUR: u32 = 0x0101_db80;
const CTOR_EIGHT: u32 = 0x0102_40b0;
const CTOR_STEP_DOUBLE: u32 = 0x010c_6838;
const CTOR_LEVEL_LOW_FACTOR: u32 = 0x0104_da4c;
const CTOR_LEVEL_FACTORS: [(u32, u32); 4] = [
    (0x0101_3ea4, 0x010c_6850),
    (0x010c_684c, 0x0101_df44),
    (0x0102_d934, 0x0101_7870),
    (0x0103_13d4, 0x0102_31a8),
];
const ENTITY_BATCH_RECALC_AABB: u32 = 0x00d1_a330;
const PROFILE_SHIFT_BROAD_PHASE: u32 = 0x010c_68c8;
fn load_vec(e: &Engine, at: u32) -> [f32; 4] {
    [0, 4, 8, 12].map(|i| e.mem.f32(at + i))
}
fn store_vec(e: &mut Engine, at: u32, v: [f32; 4]) {
    for (i, val) in [0, 4, 8, 12].into_iter().zip(v) {
        e.mem.set_f32(at + i, val);
    }
}
fn addps(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    std::array::from_fn(|i| a[i] + b[i])
}
// Typed from 00c94bd0
pub fn add_entity_batch(e: &mut Engine, this: Ptr, entities: u32, count: i32, mode: i32) {
    if count == 0 {
        return;
    }
    if operations_locked(e, this) {
        queue_operation(e, this, 6, |e, operation| {
            e.mem.set_u32(operation + 4, entities);
            e.mem.set_u16(
                operation + 8,
                u16::from_le_bytes([count.to_le_bytes()[0], count.to_le_bytes()[1]]),
            );
            e.mem.set_u8(operation + 0xa, mode.to_le_bytes()[0]);
        });
        return;
    }
    let world = this.addr();
    profile_record_pair(e, PROFILE_ADD_ENTITIES, PROFILE_INIT);
    begin_critical_section(e, this);
    e.with_stack(0x40, |e, frame| {
        let handles = frame.addr();
        let bounds = frame.addr() + 0x10;
        let broad_phase_results = frame.addr() + 0x20;
        for array in [handles, bounds] {
            e.mem.set_u32(array, 0);
            e.mem.set_u32(array + 4, 0);
            e.mem.set_u32(array + 8, 0x8000_0000);
        }
        reserve_if_needed(e, handles, count as u32, 4);
        reserve_if_needed(e, bounds, count as u32, 0x20);
        let mut used_new_island = false;
        let island = if e.mem.u8(this.addr() + 0xc8) != 0 {
            construct_island(e, this, mode)
        } else {
            first_active_island_with_room(e, this, count)
        };
        let input = e.mem.u32(world + 0x78);
        let half: f64 = e.global(HALF);
        let half_time = crate::native::to_float(f64::from(x87_quiet(e.mem.f32(input + 8))) * half);
        let mut index = 0i32;
        while index < count {
            let entity = e
                .mem
                .u32(entities.wrapping_add((index as u32).wrapping_mul(4)));
            let uid = e.mem.u32(world + 0x104).wrapping_add(1);
            e.mem.set_u32(world + 0x104, uid);
            e.mem.set_u32(entity + 0xd4, uid);
            e.call(ADD_REFERENCE, &args![entity]);
            if e.mem.u32(entity + 0x18) == 0 {
                let motion = e.vcall(entity, 0x10, &args![]).u32();
                e.mem.set_u32(entity + 0x18, motion);
            }
            e.call(
                SET_TIME_INFORMATION,
                &args![0.0f32, 0.0f32, entity + ENTITY_SWEPT_TRANSFORM],
            );
            e.mem.set_u16(entity + 0xec, 0);
            e.mem.set_u16(entity + 0xea, 0);
            e.mem.set_u32(entity + 8, world);
            let first = e.mem.u8(world + DYNAMICS_BYTES_305) as u32;
            let second = e.mem.u8(world + DYNAMICS_BYTES_305 + 1) as u32;
            let third = e.mem.u8(world + DYNAMICS_BYTES_305 + 2) as i32;
            e.call(
                0x00c9_0ed0,
                &args![Ptr::<()>::new(entity + ENTITY_MOTION), first, second, third],
            );
            if e.mem.u8(entity + 0xe8) == 5 {
                let fixed = e.mem.u32(world + 0x20);
                e.call(ISLAND_ADD_ENTITY, &args![fixed, entity]);
            } else {
                used_new_island = true;
                e.call(ISLAND_ADD_ENTITY, &args![island, entity]);
            }
            let shape = e.mem.u32(entity + 0x10);
            e.mem.set_u32(entity + 0x30, 1);
            e.mem.set_u32(entity + 0x40, 0);
            if shape != 0 {
                let slot = e
                    .mem
                    .u32(bounds)
                    .wrapping_add(e.mem.u32(bounds + 4).wrapping_mul(0x20));
                let used = e.mem.u32(bounds + 4);
                e.mem.set_u32(bounds + 4, used.wrapping_add(1));
                let motion = e.mem.u32(entity + 0x18);
                e.vcall(shape, 0x1c, &args![motion, half_time, slot]);
                let size = e.mem.u32(handles + 4);
                let data = e.mem.u32(handles);
                e.mem
                    .set_u32(data.wrapping_add(size.wrapping_mul(4)), entity + 0x24);
                e.mem.set_u32(handles + 4, size.wrapping_add(1));
                e.call(SET_CACHED_SHAPE_DATA, &args![entity, this, shape]);
            }
            index += 1;
        }
        if e.mem.u8(this.addr() + 0xc8) != 0 {
            if used_new_island {
                let first_body = e.mem.u32(e.mem.u32(island + 0x48));
                let group = e.mem.u8(first_body + 0xd4);
                e.mem.set_u8(island + 0x24, group);
                let list = if mode == 1 {
                    world + 0x28
                } else {
                    world + 0x34
                };
                array_push_word(e, list, island);
            } else {
                e.vcall(island, 0, &args![1u32]);
            }
        }
        let capacity = e.mem.u32(world + 0x338);
        let saved = bump_array(e, broad_phase_results, capacity, 8);
        profile_record(e, PROFILE_ADD_BROADPHASE);
        let broad_phase = e.mem.u32(world + 0x58);
        e.vcall(
            broad_phase,
            0x18,
            &args![handles, bounds, broad_phase_results],
        );
        profile_record(e, PROFILE_CREATE_AGENTS);
        let dispatcher = e.mem.u32(world + 0x64);
        let data = e.mem.u32(broad_phase_results);
        let size = e.mem.u32(broad_phase_results + 4);
        let base = filter_base(e, world);
        e.call(ADD_PAIRS, &args![dispatcher, data, size, base]);
        profile_record(e, PROFILE_ADDED_CALLBACKS);
        let mut index = 0i32;
        while index < count {
            let entity = e
                .mem
                .u32(entities.wrapping_add((index as u32).wrapping_mul(4)));
            e.call(FIRE_WORLD_ENTITY_ADDED, &args![this, entity]);
            e.call(FIRE_ENTITY_ADDED, &args![entity]);
            index += 1;
        }
        end_critical_section(e, this);
        profile_record(e, PROFILE_SECTION_END);
        bump_array_release(e, broad_phase_results, saved, 8);
        array_release(e, bounds, 0x20, 0xc);
        array_release(e, handles, 4, 0xc);
    });
}
// Typed from 00c95800
pub fn remove_phantom_batch(e: &mut Engine, this: Ptr, phantoms: u32, count: i32) {
    if phantom_operations_locked(e, this) {
        queue_operation(e, this, 0x10, |e, operation| {
            e.mem.set_u32(operation + 4, phantoms);
            e.mem.set_u16(
                operation + 8,
                u16::from_le_bytes([count.to_le_bytes()[0], count.to_le_bytes()[1]]),
            );
        });
        return;
    }
    let world = this.addr();
    begin_critical_section(e, this);
    e.with_stack(0x20, |e, frame| {
        let handles = frame.addr();
        let found = frame.addr() + 0x10;
        let saved_handles = bump_array(e, handles, count as u32, 4);
        let mut index = 0i32;
        while index < count {
            let phantom = e
                .mem
                .u32(phantoms.wrapping_add((index as u32).wrapping_mul(4)));
            let size = e.mem.u32(handles + 4);
            let data = e.mem.u32(handles);
            e.mem
                .set_u32(data.wrapping_add(size.wrapping_mul(4)), phantom + 0x24);
            e.mem.set_u32(handles + 4, size.wrapping_add(1));
            e.call(FIRE_PHANTOM_REMOVED, &args![this, phantom]);
            e.call(PHANTOM_BEFORE_REMOVE, &args![phantom]);
            index += 1;
        }
        if e.mem.u32(handles + 4) != 0 {
            let capacity = e.mem.u32(world + 0x338);
            let saved = bump_array(e, found, capacity, 8);
            let broad_phase = e.mem.u32(world + 0x58);
            e.vcall(broad_phase, 0x20, &args![handles, found]);
            let dispatcher = e.mem.u32(world + 0x64);
            let data = e.mem.u32(found);
            let size = e.mem.u32(found + 4);
            e.call(REMOVE_PAIRS, &args![dispatcher, data, size]);
            bump_array_release(e, found, saved, 8);
        }
        let mut index = 0i32;
        while index < count {
            let phantom = e
                .mem
                .u32(phantoms.wrapping_add((index as u32).wrapping_mul(4)));
            remove_phantom_from_list(e, this.addr(), phantom);
            if e.mem.u16(phantom + 4) == 0 {
                e.vcall(phantom, 0x34, &args![]);
            }
            e.call(REMOVE_REFERENCE, &args![phantom]);
            index += 1;
        }
        end_critical_section(e, this);
        bump_array_release(e, handles, saved_handles, 4);
    });
}
// Typed from 00c95a80
pub fn construct(e: &mut Engine, this: Ptr, cinfo: Ptr, version: u32) -> Ptr {
    let w = this.addr();
    let c = cinfo.addr();
    // The function's stack frame (0x320 bytes after the aligned base): the error stream at
    // +0x20 and its buffer at +0x120, the collision-quality input at +0x34 and the rigid
    // body cinfo at +0x60.
    e.with_stack(0x320, |e, frame| {
        let frame = frame.addr();
        e.mem.set_u32(w, CTOR_WORLD_VTABLE);
        // m_referenceCount.
        e.mem.set_u16(w + 6, 1);
        // m_activeSimulationIslands, m_inactiveSimulationIslands and
        // m_dirtySimulationIslands: empty, capacity word 0x80000000 (not owned).
        e.mem.set_u32(w + 0x30, 0x8000_0000);
        e.mem.set_u32(w + 0x28, 0);
        e.mem.set_u32(w + 0x2c, 0);
        e.mem.set_u32(w + 0x3c, 0x8000_0000);
        e.mem.set_u32(w + 0x34, 0);
        e.mem.set_u32(w + 0x38, 0);
        e.mem.set_u32(w + 0x48, 0x8000_0000);
        e.mem.set_u32(w + 0x40, 0);
        e.mem.set_u32(w + 0x44, 0);
        // m_memoryWatchDog.
        e.mem.set_u32(w + 0x50, 0);
        // m_multiThreadCheck (+0xa8, +0xac).
        e.mem.set_u32(w + 0xa8, 0xffff_fff1);
        e.mem.set_u16(w + 0xac, 0x8000);
        // m_phantoms and the thirteen listener arrays (+0x110..+0x1ac).
        let mut array = 0x110;
        while array <= 0x1ac {
            e.mem.set_u32(w + array + 8, 0x8000_0000);
            e.mem.set_u32(w + array, 0);
            e.mem.set_u32(w + array + 4, 0);
            array += 0xc;
        }
        // m_lastEntityUid, m_lastConstraintUid, m_isLocked,
        // m_assertOnRunningOutOfSolverMemory.
        e.mem.set_u32(w + 0x104, 0xffff_ffff);
        e.mem.set_u32(w + 0x10c, 0xffff_ffff);
        e.mem.set_u32(w + 0xbc, 0);
        e.mem.set_u8(w + 0x54, 1);
        // m_violatedConstraintArray.
        let violated = router_alloc(e, 0x204);
        if violated != 0 {
            e.mem.set_u32(violated, 0);
        }
        e.mem.set_u32(w + 0x1b8, violated);
        // m_pendingOperations.
        let block = router_alloc(e, 0x28);
        let queue = if block != 0 {
            e.call(CTOR_OPERATION_QUEUE, &args![block, w]).u32()
        } else {
            0
        };
        e.mem.set_u32(w + 0x88, queue);
        // m_pendingOperationQueues, the pending counts, m_blockExecutingPendingOperations,
        // m_criticalOperationsAllowed, the three critical section pointers,
        // m_pendingOperationQueueCount, m_destructionWorld.
        e.mem.set_u32(w + 0xa0, 0);
        e.mem.set_u32(w + 0x8c, 0);
        e.mem.set_u32(w + 0x90, 0);
        e.mem.set_u32(w + 0x94, 0);
        e.mem.set_u32(w + 0x98, 0);
        e.mem.set_u8(w + 0x9c, 0);
        e.mem.set_u8(w + 0x9d, 1);
        e.mem.set_u32(w + 0xb8, 0);
        e.mem.set_u32(w + 0xc4, 0);
        e.mem.set_u32(w + 0xc0, 0);
        e.mem.set_u32(w + 0xa4, 1);
        e.mem.set_u32(w + 0x1c4, 0);
        // m_broadPhaseExtents[0..2] from m_broadPhaseWorldAabb, m_broadPhaseNumMarkers.
        copy_vector(e, c + 0x30, w + 0x310);
        copy_vector(e, c + 0x40, w + 0x320);
        copy_word(e, c + 0x70, w + 0x330);
        let markers = e.mem.u32(c + 0x70);
        let create_broad_phase: u32 = e.global(CTOR_CREATE_BROAD_PHASE);
        let broad_phase = e
            .call(create_broad_phase, &args![w + 0x310, w + 0x320, markers])
            .u32();
        e.mem.set_u32(w + 0x58, broad_phase);
        // m_broadPhaseQuerySize, m_broadPhaseUpdateSize (half of it, rounded toward zero),
        // m_sizeOfToiEventQueue.
        let query_size = e.mem.u32(c + 0x20) as i32;
        e.mem.set_u32(w + 0x338, query_size as u32);
        e.mem.set_u32(w + 0x33c, (query_size / 2) as u32);
        copy_word(e, c + 0x64, w + 0x334);
        if version != CTOR_HAVOK_VERSION {
            ctor_report_version_mismatch(e, frame, version);
        }
        // 00c95d72: m_gravity.
        copy_vector(e, c + 0x10, w + 0x10);
        // The two snap thresholds as floats through the stack (cdecl).
        let convex_snap = x87_quiet_bits(e.mem.u32(c + 0x90));
        let concave_snap = x87_quiet_bits(e.mem.u32(c + 0x94));
        e.call(CTOR_SOLVER_TABLES, &args![convex_snap, concave_snap]);
        copy_float(e, c + 0x90, w + 0xcc);
        copy_float(e, c + 0x90, w + 0xd0);
        copy_byte(e, c + 0x98, w + 0xd4);
        copy_byte(e, c + 0xa7, w + 0xd6);
        copy_float(e, c + 0xac, w + 0xdc);
        copy_word(e, c + 0xb0, w + 0xe0);
        copy_byte(e, c + 0xb4, w + 0xe4);
        copy_word(e, c + 0xb8, w + 0xe8);
        copy_word(e, c + 0xbc, w + 0xec);
        copy_float(e, c + 0xa8, w + 0xd8);
        // m_dynamicsStepInfo.m_solverInfo (+0x1e0): m_one, then tau and damping.
        e.mem.set_u32(w + 0x1e0, store_float(1.0));
        let tau = f32::from_bits(x87_quiet_bits(e.mem.u32(c + 0x78)));
        let damping = f32::from_bits(x87_quiet_bits(e.mem.u32(c + 0x7c)));
        e.call(0x00c9_0e60, &args![Ptr::<()>::new(w + 0x1e0), tau, damping]);
        // m_contactRestingVelocity, m_numSteps and m_invNumSteps (FILD, FDIVRP).
        copy_float(e, c + 0x24, w + DYNAMICS_FLOAT_240);
        copy_word(e, c + 0x80, w + DYNAMICS_WORD_2F4);
        let iterations = f64::from(e.mem.u32(c + 0x80) as i32);
        e.mem
            .set_u32(w + 0x300, store_float(rounded(1.0 / iterations)));
        // m_numMicroSteps, m_maxConstraintViolationSqrd, m_invNumMicroSteps (FDIVR).
        copy_word(e, c + 0x84, w + DYNAMICS_WORD_2F8);
        let violation = x87_load32(e.mem.u32(c + 0x88));
        e.mem.set_u32(
            w + DYNAMICS_FLOAT_308,
            store_float(rounded(violation * violation)),
        );
        let micro_steps = f64::from(e.mem.u32(c + 0x84) as i32);
        e.mem
            .set_u32(w + 0x2fc, store_float(rounded(1.0 / micro_steps)));
        // m_forceCoherentConstraintOrderingInSolver, the two inactive-frame flags and the
        // integrate counter; m_deltaTime and m_invDeltaTime are 0.
        copy_byte(e, c + 0x8c, w + DYNAMICS_BYTE_304);
        copy_byte(e, c + 0xa4, w + DYNAMICS_BYTES_305);
        copy_byte(e, c + 0xa5, w + DYNAMICS_BYTES_305 + 1);
        e.mem.set_u32(w + 0x2ec, store_float(0.0));
        e.mem.set_u32(w + 0x2f0, store_float(0.0));
        copy_byte(e, c + 0xa6, w + DYNAMICS_BYTES_305 + 2);
        // The gravity length of the cinfo (SSE), 9.81 when it is 0.0 (FUCOMPP; JP skips
        // the default for "not equal" and unordered).
        let length = x87_load32(ctor_vector_length(e, c + 0x10).to_bits());
        let mut gravity_bits = store_float(length);
        if length == 0.0 {
            gravity_bits = store_float(x87_load32(e.global::<u32>(CTOR_DEFAULT_GRAVITY)));
        }
        ctor_deactivation_levels(e, w, c, x87_load32(gravity_bits));
        // 00c96057: m_memoryWatchDog takes the cinfo's, with its reference.
        let watchdog = e.mem.u32(c + 0x6c);
        if watchdog != 0 {
            e.call(ADD_REFERENCE, &args![watchdog]);
        }
        let previous = e.mem.u32(w + 0x50);
        if previous != 0 {
            e.call(REMOVE_REFERENCE, &args![previous]);
        }
        copy_word(e, c + 0x6c, w + 0x50);
        // m_wantSimulationIslands and m_wantDeactivation (off without islands).
        let islands = e.mem.u8(c + 0xd2);
        e.mem.set_u8(w + 0xc8, islands);
        let deactivation = e.mem.u8(c + 0xd0);
        e.mem.set_u8(w + 0xd5, deactivation);
        if islands == 0 && deactivation != 0 {
            e.mem.set_u8(w + 0xd5, islands);
        }
        copy_byte(e, c + 0xd8, w + 0xb0);
        e.mem.set_u8(w + 0xb1, 0);
        // m_broadPhaseDispatcher.
        let block = router_alloc(e, 0x10c);
        let dispatcher = if block != 0 {
            e.call(CTOR_BROAD_PHASE_DISPATCHER, &args![block]).u32()
        } else {
            0
        };
        e.mem.set_u32(w + 0x64, dispatcher);
        // m_phantomBroadPhaseListener (no null check).
        let listener = router_alloc(e, 0xc);
        e.mem.set_u16(listener + 4, 0xc);
        e.mem.set_u16(listener + 6, 1);
        e.mem.set_u32(listener, CTOR_PHANTOM_LISTENER_VTABLE);
        e.mem.set_u32(listener + 8, CTOR_PHANTOM_LISTENER_TABLE);
        e.mem.set_u32(w + 0x68, listener);
        // m_entityEntityBroadPhaseListener.
        let block = router_alloc(e, 0x10);
        e.mem.set_u16(block + 4, 0x10);
        let listener = e.call(CTOR_ENTITY_ENTITY_LISTENER, &args![block, w]).u32();
        e.mem.set_u32(w + 0x6c, listener);
        // m_broadPhaseBorderListener.
        let listener = router_alloc(e, 0xc);
        e.mem.set_u16(listener + 4, 0xc);
        e.mem.set_u16(listener + 6, 1);
        e.mem.set_u32(listener, CTOR_BORDER_LISTENER_VTABLE);
        e.mem.set_u32(listener + 8, CTOR_BORDER_LISTENER_TABLE);
        e.mem.set_u32(w + 0x70, listener);
        // The dispatcher's listener slots: each listener's interface at +8 (0 for none),
        // both pointers read again for every slot.
        for (source, slot) in [
            (0x68, 0x28),
            (0x68, 0x44),
            (0x68, 0x48),
            (0x6c, 0x24),
            (0x70, 0x2c),
            (0x70, 0x64),
            (0x70, 0x4c),
            (0x70, 0x68),
            (0x70, 0x6c),
        ] {
            let listener = e.mem.u32(w + source);
            let interface = if listener != 0 { listener + 8 } else { 0 };
            let dispatcher = e.mem.u32(w + 0x64);
            e.mem.set_u32(dispatcher + slot, interface);
        }
        // m_collisionDispatcher, built with a contact manager factory whose creation
        // reference is dropped afterwards.
        let block = router_alloc(e, 0xc);
        e.mem.set_u16(block + 4, 0xc);
        let factory = e.call(CTOR_CONTACT_MGR_FACTORY, &args![block, w]).u32();
        let block = router_alloc(e, 0x1e50);
        e.mem.set_u16(block + 4, 0x1e50);
        let collision_dispatcher = e
            .call(
                CTOR_COLLISION_DISPATCHER,
                &args![block, CTOR_DEFAULT_AGENT_FUNCTION, factory],
            )
            .u32();
        e.mem.set_u32(w + 0x80, collision_dispatcher);
        e.call(REMOVE_REFERENCE, &args![factory]);
        // m_collisionFilter.
        let filter = e.mem.u32(c + 0x58);
        if filter == 0 {
            let filter = router_alloc(e, 0x30);
            e.mem.set_u16(filter + 4, 0x30);
            e.call(CTOR_DEFAULT_COLLISION_FILTER, &args![filter]);
            e.mem.set_u32(filter, CTOR_FILTER_TABLES[0]);
            e.mem.set_u32(filter + 8, CTOR_FILTER_TABLES[1]);
            e.mem.set_u32(filter + 0xc, CTOR_FILTER_TABLES[2]);
            e.mem.set_u32(filter + 0x10, CTOR_FILTER_TABLES[3]);
            e.mem.set_u32(filter + 0x14, CTOR_FILTER_TABLES[4]);
            e.mem.set_u32(filter + 0x20, 1);
            e.mem.set_u32(w + 0x7c, filter);
        } else {
            e.mem.set_u32(w + 0x7c, filter);
            e.call(ADD_REFERENCE, &args![filter]);
        }
        // m_convexListFilter.
        let convex_filter = e.mem.u32(c + 0x5c);
        if convex_filter == 0 {
            let convex_filter = router_alloc(e, 8);
            e.mem.set_u16(convex_filter + 4, 8);
            e.mem.set_u16(convex_filter + 6, 1);
            e.mem.set_u32(convex_filter, CTOR_CONVEX_LIST_FILTER_VTABLE);
            e.mem.set_u32(w + 0x84, convex_filter);
        } else {
            e.mem.set_u32(w + 0x84, convex_filter);
            e.call(ADD_REFERENCE, &args![convex_filter]);
        }
        // m_collisionInput (`hkpProcessCollisionInput`, 0x80 bytes; used without a null
        // check after the allocation's).
        let block = router_alloc(e, 0x80);
        let input = if block != 0 {
            e.mem.set_u32(block + 0x64, 0);
            e.mem.set_u32(block + 4, 0);
            block
        } else {
            0
        };
        e.mem.set_u32(w + 0x78, input);
        e.mem.set_u32(input + 4, 0);
        copy_word(e, w + 0x80, input);
        copy_float(e, c + 0x54, input + 8);
        copy_word(e, w + 0x7c, input + 0xc);
        copy_word(e, w + 0x84, input + 0x10);
        copy_byte(e, c + 0x74, w + 0x340);
        copy_byte(e, c + 0x75, input + 0x6d);
        // m_config (`hkpCollisionAgentConfig`): starts at 0.01 and 0x14, then takes the
        // cinfo's iterative linear cast settings (no null check).
        let block = router_alloc(e, 0x10);
        let config = if block != 0 {
            e.mem.set_u32(block + 4, 0x14);
            let hundredth = store_float(x87_load32(e.global::<u32>(CTOR_HUNDREDTH)));
            e.mem.set_u32(block, hundredth);
            block
        } else {
            0
        };
        e.mem.set_u32(input + 0x70, config);
        copy_float(e, c + 0x9c, config);
        let iterations = e.mem.u32(c + 0xa0);
        let config = e.mem.u32(input + 0x70);
        e.mem.set_u32(config + 4, iterations);
        copy_byte(e, c + 0x99, input + 0x6c);
        let quality = e.mem.u32(input).wrapping_add(0x1c60);
        e.mem.set_u32(input + 0x14, 0);
        e.mem.set_u32(input + 0x60, quality);
        ctor_collision_input_extents(e, input, c);
        // The broad phase's slot +0x70 with (+0x20, +0x30, +0x40) of the input.
        let broad_phase = e.mem.u32(w + 0x58);
        e.vcall(
            broad_phase,
            0x70,
            &args![input + 0x20, input + 0x30, input + 0x40],
        );
        let collision_dispatcher = e.mem.u32(w + 0x80);
        typed_call!(
            FAMILY,
            0x00c9_12e0,
            super::hkpworld_e::register_collision_helpers(
                e,
                Ptr::new(w),
                Ptr::new(collision_dispatcher)
            )
        );
        if e.global::<u8>(CTOR_FORCE_MULTITHREADED) != 0 {
            e.mem.set_u8(c + 0xd1, 3);
        }
        // m_minDesiredIslandSize, m_simulationType and the simulation.
        e.mem.set_u32(w + 0xb4, 0);
        let simulation_type = e.mem.u8(c + 0xd1) as i8 as i32;
        e.mem.set_u32(w + 0xf0, simulation_type as u32);
        match simulation_type {
            1 => {
                let block = router_alloc(e, 0x2c);
                e.mem.set_u16(block + 4, 0x2c);
                let simulation = e.call(CTOR_SIMULATION, &args![block, w]).u32();
                e.mem.set_u32(w + 8, simulation);
            }
            2 => {
                let block = router_alloc(e, 0x50);
                e.mem.set_u16(block + 4, 0x50);
                let simulation = e.call(CTOR_CONTINUOUS_SIMULATION, &args![block, w]).u32();
                e.mem.set_u32(w + 8, simulation);
            }
            3 => {
                for slot in [0xb8, 0xc4] {
                    let block = router_alloc(e, 0x18);
                    let section = if block != 0 {
                        e.call(CTOR_CRITICAL_SECTION, &args![block, 0xfa0u32]).u32()
                    } else {
                        0
                    };
                    e.mem.set_u32(w + slot, section);
                }
                let block = router_alloc(e, 0x180);
                e.mem.set_u16(block + 4, 0x180);
                let simulation = e
                    .call(CTOR_MULTI_THREADED_SIMULATION, &args![block, w])
                    .u32();
                e.mem.set_u32(w + 8, simulation);
                copy_word(e, c + 0xd4, w + 0xb4);
            }
            _ => {}
        }
        // 00c96600: m_islandDirtyListCriticalSection.
        let block = router_alloc(e, 0x18);
        let section = if block != 0 {
            e.call(CTOR_CRITICAL_SECTION, &args![block, 0xfa0u32]).u32()
        } else {
            0
        };
        let simulation = e.mem.u32(w + 8);
        e.mem.set_u32(w + 0xc0, section);
        // The simulation's +0x24 (m_frameMarkerPsiSnap).
        copy_float(e, c + 0xdc, simulation + 0x24);
        // The world's gravity length (SSE), 9.81 when 0.0.
        let length = x87_load32(ctor_vector_length(e, w + 0x10).to_bits());
        let mut gravity_bits = store_float(length);
        if length == 0.0 {
            gravity_bits = store_float(x87_load32(e.global::<u32>(CTOR_DEFAULT_GRAVITY)));
        }
        // The four penetration counts.
        copy_float(e, c + 0xc0, w + 0xf4);
        copy_float(e, c + 0xc4, w + 0xf8);
        copy_float(e, c + 0xc8, w + 0xfc);
        copy_float(e, c + 0xcc, w + 0x100);
        // The collision-quality input (`frame + 0x34`, see `00cfb570`).
        let info = frame + 0x34;
        let wants_continuous = e.mem.u8(c + 0xd1) as i8 >= 2;
        let input = e.mem.u32(w + 0x78);
        e.mem.set_u32(info, store_float(x87_load32(gravity_bits)));
        copy_float(e, input + 8, info + 4);
        let generation = e.mem.u8(c + 0x74) as i8;
        e.mem.set_u8(info + 0x28, u8::from(wants_continuous));
        copy_float(e, c + 0x68, info + 8);
        copy_float(e, c + 0x60, info + 0xc);
        e.mem.set_u8(info + 0x29, u8::from(generation == 2));
        copy_float(e, c + 0xc0, info + 0x10);
        e.mem.set_u8(info + 0x2a, u8::from(generation >= 1));
        copy_float(e, c + 0xc4, info + 0x14);
        copy_float(e, c + 0xc8, info + 0x18);
        e.mem.set_u16(info + 0x22, 3);
        copy_float(e, c + 0xcc, info + 0x1c);
        e.mem.set_u16(info + 0x24, 4);
        e.mem.set_u16(info + 0x20, 1);
        copy_byte(e, c + 0x98, info + 0x2b);
        e.mem.set_u16(info + 0x26, 5);
        let collision_dispatcher = e.mem.u32(w + 0x80);
        e.call(CTOR_COLLISION_QUALITY, &args![collision_dispatcher, info]);
        let quality = e.mem.u32(w + 0x80).wrapping_add(0x1c60);
        let input = e.mem.u32(w + 0x78);
        e.mem.set_u32(input + 0x60, quality);
        // m_fixedIsland: storage index 0xffff, two flag pairs of byte +0x26 cleared.
        let block = router_alloc(e, 0x6c);
        e.mem.set_u16(block + 4, 0x6c);
        let island = e.call(CTOR_SIMULATION_ISLAND, &args![block, w]).u32();
        e.mem.set_u32(w + 0x20, island);
        e.mem.set_u16(island + 0x20, 0xffff);
        let island = e.mem.u32(w + 0x20);
        let flags = e.mem.u8(island + 0x26);
        e.mem.set_u8(island + 0x26, flags & 0xf3);
        let island = e.mem.u32(w + 0x20);
        let flags = e.mem.u8(island + 0x26);
        e.mem.set_u8(island + 0x26, flags & 0xfc);
        if e.mem.u8(w + 0xc8) == 0 {
            // Without simulation islands: one active island, storage index 0.
            let block = router_alloc(e, 0x6c);
            e.mem.set_u16(block + 4, 0x6c);
            let island = e.call(CTOR_SIMULATION_ISLAND, &args![block, w]).u32();
            let router = e.call(MEMORY_ROUTER, &args![]).u32();
            let capacity = e.mem.u32(w + 0x30) & 0x3fff_ffff;
            if e.mem.u32(w + 0x2c) == capacity {
                let allocator = e.mem.u32(router + 0x10);
                e.call(CTOR_ARRAY_GROW, &args![allocator, w + 0x28, 4u32]);
            }
            let size = e.mem.u32(w + 0x2c);
            let data = e.mem.u32(w + 0x28);
            e.mem
                .set_u32(data.wrapping_add(size.wrapping_mul(4)), island);
            e.mem.set_u32(w + 0x2c, size.wrapping_add(1));
            e.mem.set_u16(island + 0x20, 0);
        }
        // m_fixedRigidBody: a rigid body cinfo with mass 0 and motion type 5.
        let body_cinfo = frame + 0x60;
        e.call(CTOR_RIGID_BODY_CINFO, &args![body_cinfo]);
        e.mem.set_u32(body_cinfo + 0x90, store_float(0.0));
        e.mem.set_u8(body_cinfo + 0xb4, 5);
        let block = router_alloc(e, 0x220);
        e.mem.set_u16(block + 4, 0x220);
        let body = e.call(CTOR_RIGID_BODY, &args![block, body_cinfo]).u32();
        e.mem.set_u32(w + 0x24, body);
        e.call(0x00c9_14d0, &args![this, body, 1u32]);
        let body = e.mem.u32(w + 0x24);
        e.call(REMOVE_REFERENCE, &args![body]);
        // m_dynamicsStepInfo.m_stepInfo (+0x1d0): start 0, end 1/60 (float), delta =
        // 1/60 (double) - 0 through a float, and its inverse (0.0 for a zero delta: FUCOM,
        // JP takes "not equal" and unordered to the division).
        e.mem.set_u32(w + 0x1d0, store_float(0.0));
        let step_end = store_float(x87_load32(e.global::<u32>(CTOR_STEP_TIME)));
        e.mem.set_u32(w + 0x1d4, step_end);
        let step = x87_load64(e.global::<u64>(CTOR_STEP_DOUBLE));
        let delta = x87_load32(store_float(rounded(step - 0.0)));
        e.mem.set_u32(w + 0x1d8, store_float(delta));
        if delta == 0.0 {
            e.mem.set_u32(w + 0x1dc, store_float(0.0));
        } else {
            e.mem.set_u32(w + 0x1dc, store_float(rounded(1.0 / delta)));
        }
        let input = e.mem.u32(w + 0x78);
        e.mem.set_u32(input + 0x68, w + 0x1d0);
        // m_broadPhaseBorder, unless m_broadPhaseBorderBehaviour is 3.
        if e.mem.u8(c + 0x28) == 3 {
            e.mem.set_u32(w + 0x1bc, 0);
        } else {
            let block = router_alloc(e, 0x44);
            e.mem.set_u16(block + 4, 0x44);
            let behaviour = e.mem.u8(c + 0x28) as i8 as i32 as u32;
            let postpone = u32::from(e.mem.u8(c + 0x29));
            let border = e
                .call(
                    CTOR_BROAD_PHASE_BORDER,
                    &args![block, w, behaviour, postpone],
                )
                .u32();
            e.mem.set_u32(w + 0x1bc, border);
        }
        // m_maintenanceMgr, initialized through its slot +0xc with the world.
        let block = router_alloc(e, 0x10);
        e.mem.set_u16(block + 4, 0x10);
        let manager = e.call(CTOR_MAINTENANCE_MGR, &args![block]).u32();
        e.mem.set_u32(w + 0x4c, manager);
        e.vcall(manager, 0xc, &args![w]);
        // m_collisionCallbackUtil.
        e.mem.set_u32(w + 0x1c0, 0);
        if e.mem.u8(c + 0xe0) != 0 {
            e.call(CTOR_COLLISION_CALLBACKS, &args![w]);
        }
        // m_kdTreeManager and m_autoUpdateTree.
        if e.mem.u8(c + 0x50) != 0 {
            let block = router_alloc(e, 0x24);
            e.mem.set_u16(block + 4, 0x24);
            let manager = e.call(CTOR_KD_TREE_MANAGER, &args![block, w, 0u32]).u32();
            e.mem.set_u32(w + 0x5c, manager);
            copy_byte(e, c + 0x53, w + 0x60);
        } else if e.mem.u8(c + 0x51) != 0 {
            let block = router_alloc(e, 0x70);
            e.mem.set_u16(block + 4, 0x70);
            let update_type = e.mem.u8(c + 0x52) as i8 as i32 as u32;
            let manager = e
                .call(
                    CTOR_AABB_TREE_MANAGER,
                    &args![block, w, update_type, store_float(0.0)],
                )
                .u32();
            e.mem.set_u32(w + 0x5c, manager);
            copy_byte(e, c + 0x53, w + 0x60);
        } else {
            e.mem.set_u32(w + 0x5c, 0);
        }
        if e.mem.u8(c + 0xd1) != 3 {
            e.call(CTOR_MULTI_THREAD_CHECK_DISABLE, &args![w + 0xa8]);
        }
        // m_multithreadedSimulationJobData.
        let block = router_alloc(e, 0x120);
        if block != 0 {
            e.mem.set_u32(block + 0xf4, 0);
            e.mem.set_u32(block + 0x94, 0);
            e.mem.set_u32(w + 0x74, block);
        } else {
            e.mem.set_u32(w + 0x74, 0);
        }
    });
    this
}
// Typed from 00c96a20
pub fn shift_broad_phase(e: &mut Engine, this: Ptr, region: u32, offset: u32, skip_update: u32) {
    let t = this.addr();
    profile_record(e, PROFILE_SHIFT_BROAD_PHASE);
    e.with_stack(0x40, |e, frame| {
        let f = frame.addr();
        let new_pairs = f + 0x28;
        e.mem.set_u32(new_pairs, 0);
        e.mem.set_u32(new_pairs + 4, 0);
        e.mem.set_u32(new_pairs + 8, 0x8000_0000);
        let broad_phase = e.mem.u32(this.addr() + 0x58);
        e.vcall(broad_phase, 0x54, &args![region, offset, new_pairs]);
        let input = e.mem.u32(this.addr() + 0x78);
        let broad_phase = e.mem.u32(this.addr() + 0x58);
        e.vcall(broad_phase, 0x58, &args![input + 0x20, input + 0x30]);
        for field in [t + 0x310, t + 0x320] {
            let moved = addps(load_vec(e, field), load_vec(e, offset));
            store_vec(e, field, moved);
        }
        let base = filter_base(e, t);
        begin_critical_section(e, this);
        let data = e.mem.u32(new_pairs);
        let size = e.mem.u32(new_pairs + 4);
        let dispatcher = Ptr::<()>::new(e.mem.u32(this.addr() + 0x64));
        e.call(ADD_PAIRS, &args![dispatcher, data, size, base]);
        let border = e.mem.u32(this.addr() + 0x1bc);
        if border != 0 {
            for slot in 0..6 {
                let object = e.mem.u32(border + 0x18 + 4 * slot);
                let kind = e.vcall(object, 0x14, &args![]).u32();
                if kind == 0 {
                    let first = addps(load_vec(e, object + 0xb0), load_vec(e, offset));
                    store_vec(e, object + 0xb0, first);
                    let second = addps(load_vec(e, offset), load_vec(e, object + 0xc0));
                    store_vec(e, object + 0xc0, second);
                } else if kind.wrapping_sub(1) <= 1 {
                    let moved = addps(load_vec(e, object + 0xe0), load_vec(e, offset));
                    store_vec(e, object + 0xe0, moved);
                }
            }
        }
        if skip_update == 0 {
            recalculate_bounding_volumes(e, this, f);
        }
        end_critical_section(e, this);
        profile_record(e, PROFILE_END);
        array_release(e, new_pairs, 8, 0x10);
    });
}
// Typed from 00c983b0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00c9_3e50, super::hkpworld_k::destructor(e, this));
    free_if_flagged(e, this, flags);
    this
}
fn first_active_island_with_room(e: &mut Engine, this: Ptr, count: i32) -> u32 {
    let first = e.mem.u32(this.addr() + 0x28);
    let island = e.mem.u32(first);
    let bodies = island + 0x48;
    let need = e.mem.i32(island + 0x4c).wrapping_add(count);
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let allocator = e.mem.u32(router + 0x10);
    let capacity = (e.mem.u32(bodies + 8) & 0x3fff_ffff) as i32;
    if capacity < need {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if need < doubled { doubled } else { need };
        e.call(ARRAY_RESERVE, &args![allocator, bodies, wanted, 4u32]);
    }
    island
}
fn construct_island(e: &mut Engine, this: Ptr, mode: i32) -> u32 {
    let world = this.addr();
    let block = router_alloc(e, 0x6c);
    e.mem.set_u16(block + 4, 0x6c);
    let island = e.call(ISLAND_CONSTRUCT, &args![block, this]).u32();
    let marks = e.mem.u8(island + 0x25);
    e.mem.set_u8(island + 0x25, (marks & 0xfd) | 1);
    let flags = e.mem.u8(island + 0x26);
    if mode == 1 {
        let id = e.mem.u16(world + 0x2c);
        e.mem.set_u16(island + 0x20, id);
        e.mem.set_u8(island + 0x26, (flags & 0xf5) | 5);
    } else {
        e.mem.set_u8(island + 0x26, flags & 0xf0);
        let id = e.mem.u16(world + 0x38);
        e.mem.set_u16(island + 0x20, id);
    }
    island
}
fn recalculate_bounding_volumes(e: &mut Engine, this: Ptr, frame: u32) {
    let t = this.addr();
    let fixed = e.mem.u32(this.addr() + 0x20);
    let total = e
        .mem
        .i32(t + 0x38)
        .wrapping_add(e.mem.i32(t + 0x2c))
        .wrapping_add(1);
    let bodies = frame + 0x1c;
    e.mem.set_u32(bodies, 0);
    e.mem.set_u32(bodies + 4, 0);
    e.mem.set_u32(bodies + 8, 0x8000_0000);
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let allocator = e.mem.u32(router + 0x10);
    let (buffer, count, capacity) = if total == 0 {
        (0u32, total, 0x8000_0000u32)
    } else {
        let size_word = frame + 0xc;
        e.mem.set_u32(size_word, (total as u32).wrapping_mul(4));
        let buffer = e.vcall(allocator, 0xc, &args![size_word]).u32();
        let granted = e.mem.i32(size_word);
        let count = granted.wrapping_add((granted >> 31) & 3) >> 2;
        let capacity = if count == 0 {
            0x8000_0000
        } else {
            count as u32
        };
        (buffer, count, capacity)
    };
    let has_fixed = u32::from(fixed != 0);
    if has_fixed != 0 {
        e.mem.set_u32(buffer, fixed);
    }
    let mut cursor = buffer.wrapping_add(has_fixed * 4);
    let source = e.mem.u32(t + 0x28);
    for index in 0..e.mem.i32(t + 0x2c).max(0) as u32 {
        let island = e.mem.u32(source + 4 * index);
        e.mem.set_u32(cursor, island);
        cursor = cursor.wrapping_add(4);
    }
    let active = e.mem.u32(t + 0x2c);
    cursor = buffer.wrapping_add(active.wrapping_add(has_fixed).wrapping_mul(4));
    let source = e.mem.u32(t + 0x34);
    for index in 0..e.mem.i32(t + 0x38).max(0) as u32 {
        let island = e.mem.u32(source + 4 * index);
        e.mem.set_u32(cursor, island);
        cursor = cursor.wrapping_add(4);
    }
    let mut island_index = 0i32;
    while island_index < count {
        let island = array_entry(e, buffer, island_index);
        let mut body_index = 0i32;
        while body_index < e.mem.i32(island + 0x4c) {
            let entity = array_entry(e, e.mem.u32(island + 0x48), body_index);
            if e.mem.u32(entity + 0x10) != 0 {
                array_push_word(e, bodies, entity);
            }
            body_index += 1;
        }
        island_index += 1;
    }
    let input = Ptr::<()>::new(e.mem.u32(this.addr() + 0x78));
    let data = e.mem.u32(bodies);
    let size = e.mem.u32(bodies + 4);
    e.call(ENTITY_BATCH_RECALC_AABB, &args![input, data, size]);
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let allocator = e.mem.u32(router + 0x10);
    if (capacity as i32) >= 0 {
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
        e.vcall(allocator, 0x10, &args![buffer, bytes]);
    }
    array_release(e, bodies, 4, 0x10);
}
fn ctor_collision_input_extents(e: &mut Engine, input: u32, cinfo: u32) {
    let zero = 0.0f64;
    let one = 1.0f64;
    e.mem.set_u32(input + 0x50, store_float(zero));
    e.mem.set_u32(input + 0x54, store_float(zero));
    let delta = zero;
    e.mem.set_u32(input + 0x58, store_float(delta));
    // FUCOM against the stack's 0.0; JP takes "not equal or unordered" to the division.
    // The delta is 0 - 0, so the equal path always runs.
    if delta == zero {
        e.mem.set_u32(input + 0x5c, store_float(zero));
    } else {
        e.mem
            .set_u32(input + 0x5c, store_float(rounded(one / delta)));
    }
    let lane_filler = e.global::<f32>(CTOR_LANE_FILLER);
    let mut min = [0f32; 4];
    let mut span = [0f32; 4];
    for lane in 0..4u32 {
        let low = e.mem.f32(cinfo + 0x30 + 4 * lane);
        let high = e.mem.f32(cinfo + 0x40 + 4 * lane);
        min[lane as usize] = low;
        span[lane as usize] = high - low;
    }
    // FLD dword (x and y) and FDIVR; FDIV dword (z), all with the stack's 1.0.
    let inverse_x = f32::from_bits(store_float(rounded(one / x87_load32(span[0].to_bits()))));
    let inverse_y = f32::from_bits(store_float(rounded(one / x87_load32(span[1].to_bits()))));
    let inverse_z = f32::from_bits(store_float(rounded(one / x87_m32(span[2].to_bits()))));
    let scale = e.global::<f32>(CTOR_EXTENT_SCALE);
    let scaled = [
        inverse_x * scale,
        inverse_y * scale,
        inverse_z * scale,
        lane_filler * scale,
    ];
    let inverse_scale = e.global::<f32>(CTOR_EXTENT_INVERSE_SCALE);
    for lane in 0..4u32 {
        let index = lane as usize;
        e.mem.set_f32(input + 0x40 + 4 * lane, scaled[index]);
    }
    for lane in 0..4u32 {
        let index = lane as usize;
        let mask = e.global::<u32>(CTOR_SIGN_MASK + 4 * lane);
        let negated = min[index].to_bits() ^ mask;
        e.mem.set_u32(input + 0x20 + 4 * lane, negated);
        let high = inverse_scale * span[index] + f32::from_bits(negated);
        e.mem.set_f32(input + 0x30 + 4 * lane, high);
    }
    for vector in [0x40, 0x20, 0x30] {
        e.mem.set_u32(input + vector + 0xc, 0);
    }
}
fn ctor_deactivation_levels(e: &mut Engine, world: u32, cinfo: u32, gravity: f64) {
    let one = 1.0f64;
    let zero = 0.0f64;
    // FLD double 0.1; FMUL ST0,ST1 (D8 C9); FSTP: the angular scale.
    let tenth = x87_load64(e.global::<u64>(CTOR_TENTH));
    let angular_scale = store_float(rounded(tenth * gravity));
    let frame_factor = x87_load64(e.global::<u64>(CTOR_FRAME_FACTOR));
    for level in 0..6u32 {
        // The switch on the level (jump table `00c96a0c` for 0..4, default above 4).
        let (linear_bits, angular_bits) = match level {
            0 | 1 => {
                let linear = store_float(x87_load32(e.global::<u32>(CTOR_LEVEL_LOW_FACTOR)));
                // FXCH ST2; FST: the 0.0 of the stack.
                (linear, store_float(zero))
            }
            _ => {
                let index = match level {
                    2 => 0,
                    3 => 1,
                    4 => 2,
                    _ => 3,
                };
                let (linear_at, angular_at) = CTOR_LEVEL_FACTORS[index];
                let linear = store_float(x87_load32(e.global::<u32>(linear_at)));
                let angular = store_float(x87_load32(e.global::<u32>(angular_at)));
                (linear, angular)
            }
        };
        let row = world + 0x244 + 0x1c * level;
        // 00c95f8a: the linear factor times the gravity (FMUL ST0,ST2).
        let linear = store_float(rounded(x87_load32(linear_bits) * gravity));
        let angular = x87_load32(angular_bits);
        let angular_gravity = rounded(angular * gravity);
        let linear = x87_load32(linear);
        // FDIVP ST2,ST0: the angular product over the linear one, through a float.
        let ratio = x87_load32(store_float(rounded(angular_gravity / linear)));
        // m_invNumSteps (+0x300) times the frame factor (FMUL ST0,ST6), times the ratio.
        let inverse_steps = x87_load32(e.mem.u32(world + 0x300));
        let product = rounded(ratio * rounded(inverse_steps * frame_factor));
        // +8 (m_slowObjectVelocityMultiplier): FSUBR ST0,ST6.
        e.mem.set_u32(row + 8, store_float(rounded(one - product)));
        // +0 (m_linearVelocityThresholdInv): FDIVR ST0,ST6.
        e.mem.set_u32(row, store_float(rounded(one / linear)));
        // +4 (m_angularVelocityThresholdInv): FMUL dword (the angular scale), FDIVR ST0,ST5.
        let scaled = rounded(linear * x87_m32(angular_scale));
        e.mem.set_u32(row + 4, store_float(rounded(one / scaled)));
        // +0xc (m_relativeSleepVelocityThreshold): FCOM with 0.0; the jump (C0 or C3) takes
        // a negative, zero or unordered factor to the large constant.
        let threshold = if angular > zero {
            let inverse_steps = x87_load32(e.mem.u32(world + 0x300));
            store_float(rounded(rounded(inverse_steps * frame_factor) / angular))
        } else {
            store_float(x87_load32(e.global::<u32>(CTOR_NO_THRESHOLD)))
        };
        e.mem.set_u32(row + 0xc, threshold);
        // m_deactivationReferenceDistance (cinfo +0xa8) through a float slot.
        let distance = x87_load32(x87_quiet_bits(e.mem.u32(cinfo + 0xa8)));
        // +0x10 / +0x14 (m_maxDistSqrd): d * d and (4 d)^2.
        e.mem
            .set_u32(row + 0x10, store_float(rounded(distance * distance)));
        let four = rounded(x87_load64(e.global::<u64>(CTOR_FOUR)) * distance);
        e.mem.set_u32(row + 0x14, store_float(rounded(four * four)));
        // +0x18 / +0x1a (m_maxRotSqrd, hkHalf): the top 16 bits of (2 d)^2 and (8 d)^2.
        let twice = rounded(distance + distance);
        let twice_bits = store_float(rounded(twice * twice));
        e.mem
            .set_u16(row + 0x18, u16::try_from(twice_bits >> 16).unwrap());
        let eight = rounded(distance * f64::from_bits(e.global::<u64>(CTOR_EIGHT)));
        let eight_bits = store_float(rounded(eight * eight));
        e.mem
            .set_u16(row + 0x1a, u16::try_from(eight_bits >> 16).unwrap());
    }
}
fn ctor_report_version_mismatch(e: &mut Engine, frame: u32, version: u32) {
    let stream = frame + 0x20;
    let buffer = frame + 0x120;
    e.call(
        CTOR_ERROR_STREAM_CONSTRUCT,
        &args![stream, buffer, 0x200u32],
    );
    let out = e
        .call(
            CTOR_STREAM_APPEND_TEXT,
            &args![stream, CTOR_VERSION_TEXT_FIRST],
        )
        .u32();
    let out = e
        .call(
            CTOR_STREAM_APPEND_FIRST_INT,
            &args![out, CTOR_HAVOK_VERSION],
        )
        .u32();
    let out = e
        .call(
            CTOR_STREAM_APPEND_TEXT,
            &args![out, CTOR_VERSION_TEXT_SECOND],
        )
        .u32();
    let out = e
        .call(CTOR_STREAM_APPEND_SECOND_INT, &args![out, version])
        .u32();
    e.call(CTOR_STREAM_APPEND_TEXT, &args![out, CTOR_VERSION_TEXT_LAST]);
    let reporter: u32 = e.global(CTOR_ERROR_REPORTER);
    let answer = e
        .vcall(
            reporter,
            0xc,
            &args![
                3u32,
                CTOR_VERSION_MESSAGE_ID,
                buffer,
                CTOR_SOURCE_FILE,
                CTOR_VERSION_MESSAGE_LINE
            ],
        )
        .u32();
    if answer != 0 {
        panic!("INT3 at 00c95d68: the error reporter asked for a break");
    }
    e.call(CTOR_ERROR_STREAM_DESTRUCT, &args![stream]);
}
fn ctor_vector_length(e: &Engine, at: u32) -> f32 {
    let x = e.mem.f32(at);
    let y = e.mem.f32(at + 4);
    let z = e.mem.f32(at + 8);
    let (xx, yy, zz) = (x * x, y * y, z * z);
    (zz + (yy + xx)).sqrt()
}
/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
