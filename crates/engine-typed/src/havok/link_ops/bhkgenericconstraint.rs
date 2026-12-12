use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CINFO_LOAD_BINARY: u32 = 0x00c8_a230;
const CINFO_SAVE_BINARY: u32 = 0x00c8_a280;
const GENERIC_COUNT: u32 = 0x0126_8f74;
const GENERIC_VTABLE: u32 = 0x010c_9e5c;
const CONSTRAINT_DESTRUCT: u32 = 0x00c8_9640;
fn clone_generic_data(
    e: &mut Engine,
    this: Ptr,
    data: u32,
    context: u32,
    complete_clone: impl FnOnce(&mut Engine, Ptr, u32, u32) -> u32,
) -> u32 {
    let (word, saved) = enter_scope(e);
    let data = if data == 0 {
        let block = havok_allocate(e, GENERIC_DATA_SIZE);
        typed_call!(
            FAMILY,
            0x00d5_0c90,
            crate::havok::state_ops::hkpgenericconstraintdata::hkp_generic_constraint_data(
                e,
                Ptr::new(block)
            )
        )
        .addr()
    } else {
        data
    };
    let result = complete_clone(e, this, data, context);
    e.mem.set_u32(word, saved);
    result
}
const GENERIC_DATA_CONSTRUCT: u32 = 0x00d5_0c90;
const GENERIC_DATA_SIZE: u32 = 0x58;
const CINFO_CLONE_DATA: u32 = 0x00c8_a1b0;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
fn havok_allocate(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
fn create_data_block(e: &mut Engine, this: Ptr, size: u32, construct: u32) {
    let (word, saved) = enter_scope(e);
    if e.mem.u32(this.addr() + 4) == 0 {
        let block = havok_allocate(e, size);
        let data = e.call(construct, &args![block]).u32();
        e.mem.set_u32(this.addr() + 4, data);
    }
    e.mem.set_u32(word, saved);
}
const GENERIC_CLASSES: &[(u32, u32)] = &[(GENERIC_VTABLE, GENERIC_COUNT)];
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
fn new_constraint(e: &mut Engine, classes: &[(u32, u32)]) -> u32 {
    let block = e.call(HEAP_ALLOCATE, &args![0x10u32]).u32();
    construct_constraint(e, block, classes)
}
const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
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

fn bump(e: &mut Engine, counter: u32) {
    let value = e.mem.u32(counter);
    e.mem.set_u32(counter, value.wrapping_add(1));
}
const GENERIC_CINFO_BLOCK_VTABLE: u32 = 0x010c_9f38;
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
// Typed from 00d50000
pub fn hk_generic_constraint_cinfo_load_binary(e: &mut Engine, this: Ptr, stream: u32) -> u32 {
    e.call(CINFO_LOAD_BINARY, &args![this, stream]).u32()
}

// Typed from 00d50010
pub fn hk_generic_constraint_cinfo_save_binary(e: &mut Engine, this: Ptr, stream: u32) -> u32 {
    e.call(CINFO_SAVE_BINARY, &args![this, stream]).u32()
}

// Typed from 00d50020
pub fn bhk_generic_constraint_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), GENERIC_VTABLE);
    typed_call!(
        FAMILY,
        0x00c8_76a0,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_kill(e, this.cast())
    );
    let count = e.mem.u32(GENERIC_COUNT);
    e.mem.set_u32(GENERIC_COUNT, count.wrapping_sub(1));
    e.call(CONSTRAINT_DESTRUCT, &args![this]);
}

// Typed from 00d50090
pub fn hk_generic_constraint_cinfo_clone_data(
    e: &mut Engine,
    this: Ptr,
    data: u32,
    context: u32,
) -> u32 {
    clone_generic_data(e, this, data, context, |e, obj, block, ctx| {
        e.call(CINFO_CLONE_DATA, &args![obj, block, ctx]).u32()
    })
}

// Typed from 00d50140
pub fn create_data_builds_the_block_once(e: &mut Engine, this: Ptr) -> u32 {
    create_data_block(e, this, GENERIC_DATA_SIZE, GENERIC_DATA_CONSTRUCT);
    GENERIC_DATA_SIZE
}

// Typed from 00d501f0
pub fn bhk_generic_constraint_create_clone(e: &mut Engine, this: Ptr, context: u32) -> u32 {
    clone_constraint(e, this, context, GENERIC_CLASSES)
}

// Typed from 00d502d0
pub fn bhk_generic_constraint_create_cinfo(e: &mut Engine, this: Ptr, created: u32) -> u32 {
    create_cinfo_block(e, this, created, 0x14, GENERIC_CINFO_BLOCK_VTABLE)
}

// Typed from 00cc7f30
pub fn clone_fixed_data(e: &mut Engine, this: Ptr, data: u32, context: u32) -> u32 {
    clone_generic_data(e, this, data, context, |e, obj, block, ctx| {
        typed_call!(
            FAMILY,
            0x00d5_0090,
            hk_generic_constraint_cinfo_clone_data(e, obj, block, ctx)
        )
    })
}
