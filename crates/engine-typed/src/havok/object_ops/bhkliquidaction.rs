use super::enter_scope;
use super::layouts::BhkLiquidAction;
use super::push_viewer_string;
use engine_core::prelude::*;
const ACTION_RTTI: u32 = 0x0126_8420;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const UNARY_GET_VIEWER_STRINGS: u32 = 0x00c8_6b80;

// Typed from 00cbd650
pub fn bhk_liquid_action_get_viewer_strings(
    e: &mut Engine,
    this: Ptr<BhkLiquidAction>,
    strings: u32,
) {
    let (word, saved) = enter_scope(e);
    e.call(UNARY_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.global::<u32>(ACTION_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings, text);
    e.mem.set_u32(word, saved);
}
