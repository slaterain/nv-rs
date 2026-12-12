use super::layouts::BhkPositionConstraintMotor;
use super::push_viewer_string;
use engine_core::prelude::*;
const CLASS_RTTI: u32 = 0x0126_8730;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
fn enter_context(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + THREAD_CONTEXT;
    let previous = e.mem.u32(word);
    e.mem.set_u32(word, THREAD_CONTEXT_VALUE);
    (word, previous)
}
const THREAD_CONTEXT: u32 = 0x2b4;
const THREAD_CONTEXT_VALUE: u32 = 0x10;

// Typed from 00cf4300
pub fn bhk_position_constraint_motor_get_viewer_strings(
    e: &mut Engine,
    _this: Ptr<BhkPositionConstraintMotor>,
    strings: Ptr,
) {
    let (word, saved) = enter_context(e);
    let class_name = e.mem.u32(CLASS_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings.addr(), text);
    e.mem.set_u32(word, saved);
}
