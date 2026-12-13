use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LABEL_ST_APP_GRAV: u32 = 0x010d_3e98;
fn solver_state(e: &Engine, owner: Ptr) -> u32 {
    e.mem.u32(owner.addr())
}
fn profile_start_record(e: &mut Engine, first: u32, second: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, first);
        e.mem.set_u32(cursor + 0xc, second);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0x10);
    }
}
const LABEL_JOB_END: u32 = 0x0107_6f38;
const LABEL_LT_INTEGRATE: u32 = 0x010c_c5c4;
fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
const LABEL_ST_SOLVE: u32 = 0x010d_3ea4;
const SOLVE_CONSTRAINTS_BY_THE_STEPS: u32 = 0x00d8_fb70;
fn zero_blocks(e: &mut Engine, at: u32, blocks: u32) {
    for block in 0..blocks {
        for word in 0..4 {
            e.mem.set_u32(at.wrapping_add(16 * block + 4 * word), 0);
        }
    }
}
const LABEL_ST_INT_VEL: u32 = 0x010d_3eac;
const LABEL_ST_SOLVER_EXPORT: u32 = 0x010d_3eb8;
// Typed from 00d944d0
pub fn hk_cpu_solve_apply_gravity_job(e: &mut Engine, owner: Ptr, second: u32, job: Ptr) -> u32 {
    profile_start_record(e, LABEL_LT_INTEGRATE, LABEL_ST_APP_GRAV);
    let job = job.addr();
    let state = solver_state(e, owner);
    let first = e.mem.u32(job + 0x20);
    let second_word = e.mem.u32(job + 0x24);
    typed_call!(
        FAMILY,
        0x00d8_9ed0,
        crate::havok::vector_ops::hkpsolver::solver_elements_are_cleared_by_type(
            e,
            state.wrapping_add(0x1e0),
            first,
            second_word
        )
    );
    profile_record(e, LABEL_JOB_END);
    typed_call!(FAMILY,0x00d0_4e80, crate::havok::link_ops::hkjobqueue::get_next_job_with_a_finished_job_feeds_it_and_finds_the_next(e, Ptr::new(second), job, Ptr::new(job), 0u32))
}

// Typed from 00d94570
pub fn zeroes_the_block_only_without_a_selector(
    e: &mut Engine,
    owner: Ptr,
    second: u32,
    job: Ptr,
) -> u32 {
    profile_start_record(e, LABEL_LT_INTEGRATE, LABEL_ST_SOLVE);
    let job = job.addr();
    let block = e.mem.u32(job + 0x2c);
    let word_c = e.mem.u32(block + 0xc);
    let word_8 = e.mem.u32(block + 8);
    let data = e.mem.u32(block + 0x10);
    let state = solver_state(e, owner);
    let word_2f8 = e.mem.u32(state + 0x2f8);
    e.mem.set_u32(job + 0x24, word_2f8);
    if e.mem.u32(job + 0x20) == 0 {
        let blocks = e.mem.u32(block + 0x18).wrapping_add(0xf) >> 4;
        zero_blocks(e, data, blocks);
    }
    let flag = e.mem.u32(job + 0x28);
    let selector = e.mem.u32(job + 0x20);
    e.call(
        SOLVE_CONSTRAINTS_BY_THE_STEPS,
        &args![
            state.wrapping_add(0x1e0),
            selector,
            flag,
            word_c,
            word_8,
            data
        ],
    );
    profile_record(e, LABEL_JOB_END);
    typed_call!(FAMILY,0x00d0_4e80, crate::havok::link_ops::hkjobqueue::get_next_job_with_a_finished_job_feeds_it_and_finds_the_next(e, Ptr::new(second), job, Ptr::new(job), 0u32))
}

// Typed from 00d94670
pub fn hk_cpu_solve_integrate_velocities_job(
    e: &mut Engine,
    owner: Ptr,
    second: u32,
    job: Ptr,
) -> u32 {
    profile_start_record(e, LABEL_LT_INTEGRATE, LABEL_ST_INT_VEL);
    let job = job.addr();
    let state = solver_state(e, owner);
    let flag = e.with_stack(4, |e, cell| {
        let words = [
            state.wrapping_add(0x1e0),
            e.mem.u32(job + 0x28),
            e.mem.u32(job + 0x20),
            e.mem.u32(job + 0x24),
        ];
        typed_call!(FAMILY,0x00d8_9f80, crate::havok::link_ops::hkpsolver::solver_integration_limits_and_advances_each_element_type(e, words[0], words[1] as i32, words[2], words[3], cell.addr()));
        e.mem.u8(cell.addr())
    });
    e.mem.set_u8(job + 0x2c, flag);
    profile_record(e, LABEL_JOB_END);
    typed_call!(FAMILY,0x00d0_4e80, crate::havok::link_ops::hkjobqueue::get_next_job_with_a_finished_job_feeds_it_and_finds_the_next(e, Ptr::new(second), job, Ptr::new(job), 0u32))
}

// Typed from 00d94730
pub fn exports_the_three_block_words(e: &mut Engine, owner: Ptr, second: u32, job: Ptr) -> u32 {
    profile_start_record(e, LABEL_LT_INTEGRATE, LABEL_ST_SOLVER_EXPORT);
    let job = job.addr();
    let block = e.mem.u32(job + 0x20);
    let state = solver_state(e, owner);
    let words = [
        e.mem.u32(block + 0x10),
        e.mem.u32(block + 0xc),
        e.mem.u32(block + 8),
    ];
    typed_call!(
        FAMILY,
        0x00df_0680,
        crate::havok::sdk::hkpsolverexport::hk_export_impulses_and_rhs(
            e,
            state.wrapping_add(0x1e0),
            words[0],
            words[1],
            words[2]
        )
    );
    profile_record(e, LABEL_JOB_END);
    typed_call!(FAMILY,0x00d0_4e80, crate::havok::link_ops::hkjobqueue::get_next_job_with_a_finished_job_feeds_it_and_finds_the_next(e, Ptr::new(second), job, Ptr::new(job), 0u32))
}

// Typed from 00d947e0
pub fn hk_cpu_solve_constraints_job(e: &mut Engine, owner: Ptr, second: u32, job: Ptr) -> u32 {
    profile_start_record(e, LABEL_LT_INTEGRATE, LABEL_ST_SOLVE);
    let job = job.addr();
    let base = e.mem.u32(job + 0x20);
    let by_the_steps = e.mem.u32(job + 0x28).wrapping_add(base);
    let constraints = e.mem.u32(job + 0x2c).wrapping_add(base);
    let zeroed = e.mem.u32(job + 0x30).wrapping_add(base);
    let blocks = e.mem.u32(job + 0x38).wrapping_mul(4).wrapping_add(0xf) >> 4;
    zero_blocks(e, zeroed, blocks);
    let state = solver_state(e, owner);
    typed_call!(
        FAMILY,
        0x00d8_d030,
        crate::havok::solver::solve_constraints(
            e,
            state.wrapping_add(0x1e0),
            constraints,
            by_the_steps,
            zeroed
        )
    );
    let set = e.mem.u32(job + 0x18);
    e.with_stack(0x44, |e, follow_up| {
        let at = follow_up.addr();
        let job_word = e.mem.u16(job + 0x10);
        e.mem.set_u16(at + 4, 0x40);
        e.mem.set_u16(at + 0x10, job_word);
        let word = e.mem.u32(job + 0x14);
        e.mem.set_u32(at + 0x14, word);
        let word = e.mem.u32(set + 0x78);
        e.mem.set_u32(at + 0x20, word);
        e.mem.set_u16(at + 6, 0xffff);
        let word = e.mem.u32(job + 0x1c);
        e.mem.set_u32(at + 0x1c, word);
        let word = e.mem.u32(set + 0x14);
        e.mem.set_u32(at + 0x30, word);
        e.mem.set_u16(at + 0x36, 0);
        e.mem.set_u8(at + 0x3c, 0);
        let word = e.mem.u16(set + 0x54);
        e.mem.set_u8(at, 0xb);
        e.mem.set_u8(at + 1, 0);
        e.mem.set_u8(at + 2, 2);
        e.mem.set_u32(at + 0x18, set);
        e.mem.set_u16(at + 0x34, word);
        typed_call!(
            FAMILY,
            0x00d0_4b50,
            crate::havok::link_ops::hkjobqueue::hk_job_queue_add_job(
                e,
                Ptr::new(second),
                Ptr::new(at),
                0u32
            )
        );
    });
    profile_record(e, LABEL_ST_SOLVER_EXPORT);
    let words = [
        e.mem.u32(set + 0x30),
        e.mem.u32(set + 0x3c),
        e.mem.u32(set + 0x40),
    ];
    typed_call!(
        FAMILY,
        0x00df_0680,
        crate::havok::sdk::hkpsolverexport::hk_export_impulses_and_rhs(
            e,
            state.wrapping_add(0x1e0),
            words[2],
            words[1],
            words[0]
        )
    );
    profile_record(e, LABEL_JOB_END);
    typed_call!(FAMILY,0x00d0_4e80, crate::havok::link_ops::hkjobqueue::get_next_job_with_a_finished_job_feeds_it_and_finds_the_next(e, Ptr::new(second), job, Ptr::new(job), 0u32))
}
