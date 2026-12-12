use super::layouts::BhkSpringDamperConstraintMotor;
use engine_core::prelude::*;
const CLASS_RTTI: u32 = 0x0126_8740;
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const SCOPE_WORD: u32 = 0x2b4;
const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;
const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
// Typed from 00cf45f0
pub fn bhk_spring_damper_constraint_motor_get_rtti(
    _e: &mut Engine,
    _this: Ptr<BhkSpringDamperConstraintMotor>,
) -> u32 {
    CLASS_RTTI
}

// Typed from 00cf46e0
pub fn bhk_spring_damper_constraint_motor_get_viewer_strings(
    e: &mut Engine,
    _this: Ptr<BhkSpringDamperConstraintMotor>,
    strings: Ptr,
) {
    let thread = e.tls();
    let saved = e.mem.u32(thread + SCOPE_WORD);
    e.mem.set_u32(thread + SCOPE_WORD, 0x10);
    let name = e.mem.u32(CLASS_RTTI);
    let text = e.call(GET_VIEWER_STRING, &args![name]).u32();
    let array = strings.addr();
    let size = u32::from(e.mem.u16(array + 0xa));
    if size >= u32::from(e.mem.u16(array + 8)) {
        let grow_by = u32::from(e.mem.u16(array + 0xe));
        e.call(STRING_ARRAY_SET_SIZE, &args![array, grow_by + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRING_ARRAY_SET_AT, &args![array, size, slot]);
    });
    e.mem.set_u32(thread + SCOPE_WORD, saved);
}
