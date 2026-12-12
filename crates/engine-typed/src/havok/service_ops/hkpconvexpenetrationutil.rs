use super::layouts::PenetrationState;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const EXACT_DEPTH: u32 = 0x00e2_db70;
const LABEL_END: u32 = 0x010c_41f8;
const LABEL_PENETRATION: u32 = 0x010d_bb48;
fn profile_record(e: &mut Engine, label: u32) {
    let index: u32 = e.global(MONITOR_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![index]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const MONITOR_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes(elapsed.as_nanos().to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
// Typed from 00dfaac0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hk_calculate_penetration_depth(
    e: &mut Engine,
    arg1: u32,
    arg2: u32,
    transform: Ptr,
    radius: f32,
    arg5: u32,
    arg6: u32,
    arg7: u32,
    arg8: u32,
    arg9: u32,
) -> i32 {
    profile_record(e, LABEL_PENETRATION);
    let outcome = e.with_stack(0x70, |e, state| {
        let state = state.cast::<PenetrationState>();
        typed_call!(FAMILY,0x00df_b1e0, crate::havok::dispatch_ops::hkpconvexpenetrationutil::state_is_built_from_the_arguments(e, state, arg1, arg2, transform, x87_quiet(radius), arg5, arg6, arg7, arg8));
        let mut outcome = typed_call!(FAMILY,0x00df_a940, crate::havok::dispatch_ops::hkpconvexpenetrationutil::a_decided_step_other_than_three_is_the_answer(e, state, arg9));
        if outcome == 3 {
            e.call(EXACT_DEPTH, &args![arg1, arg2, transform, arg5, arg6, arg9]);
            outcome = 1;
        }
        outcome
    });
    profile_record(e, LABEL_END);
    outcome
}
