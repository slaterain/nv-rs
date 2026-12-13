use super::enter_scope;
use super::increment_count;
use super::push_viewer_string;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BRIDGE_ATOM_INIT: u32 = 0x00d2_1ce0;
const CINFO_CLONE_DATA: u32 = 0x00c8_a1b0;
const DATA_SET_CHILD: u32 = 0x00ca_9b40;
const DATA_SIZE: u32 = 0x20;
const MANAGER_CLONE: u32 = 0x00cf_4a30;
const VTABLE_DATA_ADAPTER: u32 = 0x010c_82ec;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn allocate_sized(e: &mut Engine, size: u32) -> u32 {
    let heap = allocator(e);
    let block = e.vcall(heap, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

const CLONE_CRIT_LOCK: u32 = 0x00c8_76f0;
const CLONE_CRIT_UNLOCK: u32 = 0x00c8_7700;
const CONSTRAINT_COPY_MEMBERS: u32 = 0x00c8_9730;
fn construct(e: &mut Engine, object: u32) {
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, Ptr::new(object)));
    e.mem.set_u32(object, VTABLE_CONSTRAINT);
    e.mem.set_u32(object + 0xc, 0);
    increment_count(e, COUNT_CONSTRAINT);
    e.mem.set_u32(object, VTABLE_MALLEABLE);
    increment_count(e, COUNT_MALLEABLE);
}
const COUNT_CONSTRAINT: u32 = 0x0126_8188;
const COUNT_MALLEABLE: u32 = 0x0126_830c;
const VTABLE_CONSTRAINT: u32 = 0x0108_febc;
const VTABLE_MALLEABLE: u32 = 0x010c_81ac;
const ALLOCATE: u32 = 0x00aa_13e0;

const CINFO_SIZE: u32 = 0x14;
const CONSTRAINT_COPY_CINFO: u32 = 0x00c8_9c80;
const VTABLE_CINFO: u32 = 0x010c_8288;
const POOL_ALLOCATE: u32 = 0x00aa_3e40;
const POOL_OBJECT: u32 = 0x011f_6238;
const CINFO_GET_VIEWER_STRINGS: u32 = 0x00c8_a560;
const CINFO_SET_DATA: u32 = 0x00c8_9ac0;
const MANAGER_GET_INFO: u32 = 0x00cf_4840;
const NAME_STRENGTH: u32 = 0x0106_78ac;
const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;

// Typed from 00ca9bd0
pub fn hk_malleable_constraint_cinfo_clone_data(e: &mut Engine, this: Ptr, target: u32, info: u32) {
    let (word, saved) = enter_scope(e);
    let source = e.mem.u32(this.addr() + 4);
    let mut target = target;
    if target == 0 {
        target = allocate_sized(e, DATA_SIZE);
        typed_call!(FAMILY,0x00ca_9aa0, crate::havok::shape_actions::bhkmalleableconstraint::ahkp_malleable_constraint_data_construct(e, Ptr::new(target)));
        e.mem.set_u32(target, VTABLE_DATA_ADAPTER);
    }
    let wrapped = e.mem.u32(source + 0xc);
    if wrapped != 0 {
        let clone = e.call(MANAGER_CLONE, &args![wrapped, info]).u32();
        if clone != 0 {
            e.call(DATA_SET_CHILD, &args![target, clone]);
            e.call(REMOVE_REFERENCE, &args![clone]);
        }
    }
    let strength = x87_quiet_bits(e.mem.u32(source + 0x1c));
    e.mem.set_u32(target + 0x1c, strength);
    e.call(BRIDGE_ATOM_INIT, &args![target + 0x10, target]);
    e.call(CINFO_CLONE_DATA, &args![this, target, info]);
    e.mem.set_u32(word, saved);
}

// Typed from 00ca9da0
pub fn hk_malleable_constraint_cinfo_create_data(e: &mut Engine, this: Ptr) -> u32 {
    let (word, saved) = enter_scope(e);
    if e.mem.u32(this.addr() + 4) == 0 {
        let block = allocate_sized(e, DATA_SIZE);
        typed_call!(FAMILY,0x00ca_9aa0, crate::havok::shape_actions::bhkmalleableconstraint::ahkp_malleable_constraint_data_construct(e, Ptr::new(block)));
        e.mem.set_u32(block, VTABLE_DATA_ADAPTER);
        e.mem.set_u32(this.addr() + 4, block);
    }
    e.mem.set_u32(word, saved);
    DATA_SIZE
}

// Typed from 00ca9e60
pub fn bhk_malleable_constraint_create_clone(e: &mut Engine, this: Ptr, process_info: u32) -> u32 {
    let (word, saved) = enter_scope(e);
    e.call(CLONE_CRIT_LOCK, &args![]);
    let block = e.call(ALLOCATE, &args![0x10u32]).u32();
    let clone = if block == 0 {
        0
    } else {
        construct(e, block);
        block
    };
    e.call(CONSTRAINT_COPY_MEMBERS, &args![this, clone, process_info]);
    e.call(CLONE_CRIT_UNLOCK, &args![]);
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00ca9f40
pub fn bhk_malleable_constraint_create_cinfo(e: &mut Engine, this: Ptr, created: u32) -> u32 {
    let (word, saved) = enter_scope(e);
    let me = this.addr();
    let was_empty = e.mem.u32(me + 0xc) == 0;
    e.mem.set_u8(created, u8::from(was_empty));
    if was_empty {
        let block = e.call(POOL_ALLOCATE, &args![POOL_OBJECT, CINFO_SIZE]).u32();
        let info = if block != 0 {
            e.mem.set_u32(block + 8, 1);
            e.mem.set_u32(block + 0xc, 0);
            e.mem.set_u32(block + 0x10, 0);
            e.mem.set_u32(block, VTABLE_CINFO);
            e.mem.set_u32(block + 4, 0);
            block + 4
        } else {
            0
        };
        e.mem.set_u32(me + 0xc, info);
        if e.mem.u32(me + 8) != 0 {
            let cinfo = if info != 0 { info - 4 } else { 0 };
            e.call(CONSTRAINT_COPY_CINFO, &args![this, cinfo]);
        }
    }
    e.mem.set_u32(word, saved);
    e.mem.u32(me + 0xc)
}

// Typed from 00caa010
pub fn hk_malleable_constraint_cinfo_get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let (word, saved) = enter_scope(e);
    e.call(CINFO_GET_VIEWER_STRINGS, &args![this, strings]);
    let data = e.mem.u32(this.addr() + 4);
    let strength = if data != 0 {
        x87_quiet_bits(e.mem.u32(data + 0x1c))
    } else {
        0
    };
    let text = e
        .call(
            VIEWER_STRING_FLOAT,
            &args![NAME_STRENGTH, x87_quiet_bits(strength)],
        )
        .u32();
    push_viewer_string(e, strings, text);
    let data = e.mem.u32(this.addr() + 4);
    let wrapped = if data != 0 { e.mem.u32(data + 0xc) } else { 0 };
    if wrapped != 0 {
        let kind = e.vcall(wrapped, 0x20, &args![]).u32();
        let cinfo = e.call(MANAGER_GET_INFO, &args![kind]).u32();
        if cinfo != 0 {
            e.call(CINFO_SET_DATA, &args![cinfo, wrapped]);
            e.vcall(cinfo, 0x14, &args![strings]);
            e.vcall(cinfo, 0, &args![1u32]);
        }
    }
    e.mem.set_u32(word, saved);
}
