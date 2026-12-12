use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const DATA_SIZE: u32 = 0x140;
fn new_constraint_data(e: &mut Engine) -> u32 {
    let block = havok_allocate(e, DATA_SIZE);
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([DATA_SIZE.to_le_bytes()[0], DATA_SIZE.to_le_bytes()[1]]),
    );
    e.call(DATA_CONSTRUCT, &args![block]).u32()
}
const DATA_CONSTRUCT: u32 = 0x00cd_f2f0;
fn havok_allocate(e: &mut Engine, bytes: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.vcall(allocator, 4, &args![bytes]).u32()
}
fn new_constraint(e: &mut Engine) -> u32 {
    let object = e.call(HEAP_ALLOCATE, &args![0x10u32]).u32();
    if object == 0 {
        return 0;
    }
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, Ptr::new(object)));
    e.mem.set_u32(object, VTABLE_CONSTRAINT);
    e.mem.set_u32(object + 0xc, 0);
    increment_count(e, COUNT_CONSTRAINT);
    e.mem.set_u32(object, VTABLE_RAGDOLL_CONSTRAINT);
    increment_count(e, COUNT_RAGDOLL_CONSTRAINT);
    object
}
const COUNT_CONSTRAINT: u32 = 0x0126_8188;
const COUNT_RAGDOLL_CONSTRAINT: u32 = 0x0126_860c;
const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
const VTABLE_CONSTRAINT: u32 = 0x0108_febc;
const VTABLE_RAGDOLL_CONSTRAINT: u32 = 0x010c_8bec;
fn increment_count(e: &mut Engine, counter: u32) {
    let value: u32 = e.global(counter);
    e.set_global(counter, value.wrapping_add(1));
}
// Typed from 00cc5ee0
pub fn bhk_ragdoll_constraint_kill_cinfo(e: &mut Engine, this: Ptr, flag: u8) {
    if flag == 0 {
        return;
    }
    let cinfo = e.mem.u32(this.addr() + 0xc);
    if cinfo != 0 {
        let object = cinfo.wrapping_sub(4);
        if object != 0 {
            e.vcall(object, 0, &args![1u32]);
        }
    }
    e.mem.set_u32(this.addr() + 0xc, 0);
}

// Typed from 00cc6720
pub fn hk_ragdoll_constraint_cinfo_create_data(e: &mut Engine, this: Ptr) -> u32 {
    if e.mem.u32(this.addr() + 4) == 0 {
        let data = new_constraint_data(e);
        e.mem.set_u32(this.addr() + 4, data);
    }
    DATA_SIZE
}

// Typed from 00cc67a0
pub fn factory_builds_the_object_or_answers_null(e: &mut Engine) -> Ptr {
    Ptr::new(new_constraint(e))
}
