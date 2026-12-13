use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const FIXED_COUNT: u32 = 0x0126_8624;
const FIXED_VTABLE: u32 = 0x010c_9d7c;
const CONSTRAINT_ATTACH_CINFO: u32 = 0x00c8_9dd0;
const GENERIC_CLASSES: &[(u32, u32)] = &[(GENERIC_VTABLE, GENERIC_COUNT)];
const GENERIC_COUNT: u32 = 0x0126_8f74;
const GENERIC_VTABLE: u32 = 0x010c_9e5c;
fn bump(e: &mut Engine, counter: u32) {
    let value = e.mem.u32(counter);
    e.mem.set_u32(counter, value.wrapping_add(1));
}
fn construct_constraint(e: &mut Engine, block: u32, classes: &[(u32, u32)]) -> u32 {
    if block == 0 {
        return 0;
    }
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, Ptr::new(block)));
    e.mem.set_u32(block, CONSTRAINT_BASE_VTABLE);
    e.mem.set_u32(block + 0xc, 0);
    bump(e, CONSTRAINT_COUNT);
    for &(vtable, counter) in classes {
        e.mem.set_u32(block, vtable);
        bump(e, counter);
    }
    block
}
const CONSTRAINT_BASE_VTABLE: u32 = 0x0108_febc;
const CONSTRAINT_COUNT: u32 = 0x0126_8188;

const FIXED_CLASSES: &[(u32, u32)] =
    &[(GENERIC_VTABLE, GENERIC_COUNT), (FIXED_VTABLE, FIXED_COUNT)];
fn new_constraint(e: &mut Engine, classes: &[(u32, u32)]) -> u32 {
    let block = e.call(HEAP_ALLOCATE, &args![0x10u32]).u32();
    construct_constraint(e, block, classes)
}
const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
fn clone_constraint(e: &mut Engine, this: Ptr, context: u32, classes: &[(u32, u32)]) -> u32 {
    let (word, saved) = enter_scope(e);
    typed_call!(
        FAMILY,
        0x00c8_76f0,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_clone_crit_lock(e)
    );
    let clone = new_constraint(e, classes);
    e.call(CONSTRAINT_COPY_MEMBERS, &args![this, clone, context]);
    typed_call!(
        FAMILY,
        0x00c8_7700,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_clone_crit_unlock(e)
    );
    e.mem.set_u32(word, saved);
    clone
}
const CONSTRAINT_COPY_MEMBERS: u32 = 0x00c8_9730;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
const FIXED_CINFO_BLOCK_VTABLE: u32 = 0x010c_9f54;
fn create_cinfo_block(e: &mut Engine, this: Ptr, created: u32, size: u32, vtable: u32) -> u32 {
    let (word, saved) = enter_scope(e);
    let object = this.addr();
    let missing = e.mem.u32(object + 0xc) == 0;
    e.mem.set_u8(created, u8::from(missing));
    if missing {
        let block = e
            .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, size])
            .u32();
        let cinfo = if block != 0 {
            e.mem.set_u32(block + 8, 1);
            e.mem.set_u32(block + 0xc, 0);
            e.mem.set_u32(block + 0x10, 0);
            e.mem.set_u32(block, vtable);
            e.mem.set_u32(block + 4, 0);
            block + 4
        } else {
            0
        };
        e.mem.set_u32(object + 0xc, cinfo);
        if e.mem.u32(object + 8) != 0 {
            let start = if cinfo == 0 { 0 } else { cinfo - 4 };
            e.call(CONSTRAINT_ADOPT_CINFO, &args![this, start]);
        }
    }
    let result = e.mem.u32(object + 0xc);
    e.mem.set_u32(word, saved);
    result
}
const CONSTRAINT_ADOPT_CINFO: u32 = 0x00c8_9c80;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
// Typed from 00cc7d00
pub fn bhk_fixed_constraint_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), FIXED_VTABLE);
    typed_call!(
        FAMILY,
        0x00c8_76a0,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_kill(e, this.cast())
    );
    let count = e.mem.u32(FIXED_COUNT);
    e.mem.set_u32(FIXED_COUNT, count.wrapping_sub(1));
    typed_call!(
        FAMILY,
        0x00d5_0020,
        crate::havok::link_ops::bhkgenericconstraint::bhk_generic_constraint_destruct(e, this)
    );
}

// Typed from 00cc7dc0
pub fn constructor_builds_the_generic_part_then_attaches_the_holder(
    e: &mut Engine,
    this: Ptr,
    holder: u32,
) -> Ptr {
    construct_constraint(e, this.addr(), GENERIC_CLASSES);
    e.mem.set_u32(this.addr(), FIXED_VTABLE);
    let adjusted = if holder == 0 { 0 } else { holder + 4 };
    e.call(CONSTRAINT_ATTACH_CINFO, &args![this, adjusted]);
    bump(e, FIXED_COUNT);
    this
}

// Typed from 00cc7e70
pub fn factory_builds_a_fixed_constraint_or_nothing(e: &mut Engine) -> u32 {
    new_constraint(e, FIXED_CLASSES)
}

// Typed from 00cc80d0
pub fn bhk_fixed_constraint_create_clone(e: &mut Engine, this: Ptr, context: u32) -> u32 {
    clone_constraint(e, this, context, FIXED_CLASSES)
}

// Typed from 00cc83b0
pub fn bhk_fixed_constraint_create_cinfo(e: &mut Engine, this: Ptr, created: u32) -> u32 {
    create_cinfo_block(e, this, created, 0x1c, FIXED_CINFO_BLOCK_VTABLE)
}
