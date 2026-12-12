use super::layouts::BhkPrismaticConstraint;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_DESTRUCTOR_BODY: u32 = 0x00c8_9640;
const OBJECT_COUNT: u32 = 0x0126_8618;
const VTABLE: u32 = 0x010c_9c84;
const OPERATOR_NEW: u32 = 0x00aa_13e0;
fn construct(e: &mut Engine, this: u32) {
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, Ptr::new(this)));
    e.mem.set_u32(this, BASE_VTABLE);
    e.mem.set_u32(this + 0xc, 0);
    let count = e.mem.u32(BASE_COUNT);
    e.mem.set_u32(BASE_COUNT, count.wrapping_add(1));
    e.mem.set_u32(this, VTABLE);
    let count = e.mem.u32(OBJECT_COUNT);
    e.mem.set_u32(OBJECT_COUNT, count.wrapping_add(1));
}
const BASE_COUNT: u32 = 0x0126_8188;
const BASE_VTABLE: u32 = 0x0108_febc;
// Typed from 00cc7450
pub fn bhk_prismatic_constraint_destructor(e: &mut Engine, this: Ptr<BhkPrismaticConstraint>) {
    e.mem.set_u32(this.addr(), VTABLE);
    typed_call!(
        FAMILY,
        0x00c8_76a0,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_kill(e, this.cast())
    );
    let count = e.mem.u32(OBJECT_COUNT);
    e.mem.set_u32(OBJECT_COUNT, count.wrapping_sub(1));
    e.call(BASE_DESTRUCTOR_BODY, &args![this]);
}

// Typed from 00cc7500
pub fn constructs_the_object_or_answers_null(e: &mut Engine) -> Ptr<BhkPrismaticConstraint> {
    let block = e.call(OPERATOR_NEW, &args![0x10u32]).u32();
    if block == 0 {
        return Ptr::NULL;
    }
    construct(e, block);
    Ptr::new(block)
}
