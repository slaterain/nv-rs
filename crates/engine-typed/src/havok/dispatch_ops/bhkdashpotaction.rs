use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BINARY_ACTION_DESTRUCT: u32 = 0x00c8_a720;
const COUNT_DASHPOT_ACTION: u32 = 0x0126_85c4;
const VTABLE_DASHPOT_ACTION: u32 = 0x010c_970c;
const DEFAULT_VECTOR_FLOAT: u32 = 0x0101_1d78;
const VECTOR_ASSIGN: u32 = 0x004b_4db0;
fn action_of(e: &Engine, this: Ptr) -> u32 {
    if this.is_null() {
        0
    } else {
        e.mem.u32(this.addr() + 8)
    }
}
fn copy_bytes(e: &mut Engine, to: u32, from: u32, len: u32) {
    let data = e.mem.bytes(from, len);
    e.mem.write(to, &data);
}
const OPERATOR_NEW: u32 = 0x00aa_13e0;
fn construct(e: &mut Engine, block: u32) {
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, Ptr::new(block)));
    e.mem.set_u32(block, VTABLE_ACTION);
    e.mem.set_u32(block + 0xc, 0);
    increment_count(e, COUNT_ACTION);
    e.mem.set_u32(block, VTABLE_BINARY_ACTION);
    increment_count(e, COUNT_BINARY_ACTION);
    e.mem.set_u32(block, VTABLE_DASHPOT_ACTION);
    increment_count(e, COUNT_DASHPOT_ACTION);
}
const COUNT_ACTION: u32 = 0x0126_8154;
const COUNT_BINARY_ACTION: u32 = 0x0126_8194;
const VTABLE_ACTION: u32 = 0x0102_016c;
const VTABLE_BINARY_ACTION: u32 = 0x010c_5ef4;
fn increment_count(e: &mut Engine, counter: u32) {
    let value: u32 = e.global(counter);
    e.set_global(counter, value.wrapping_add(1));
}
// Typed from 00cc39b0
pub fn bhk_dashpot_action_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_DASHPOT_ACTION);
    typed_call!(
        FAMILY,
        0x00c8_76a0,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_kill(e, this.cast())
    );
    let count = e.global::<u32>(COUNT_DASHPOT_ACTION);
    e.set_global(COUNT_DASHPOT_ACTION, count.wrapping_sub(1));
    e.call(BINARY_ACTION_DESTRUCT, &args![this]);
}

// Typed from 00cc3a50
pub fn bhk_dashpot_action_copy_cinfo(e: &mut Engine, this: Ptr, cinfo: u32) {
    typed_call!(FAMILY,0x00c8_a800, crate::havok::object_ops::support_21_copies_the_two_words_of_the_inner_object::copies_the_two_words_of_the_inner_object(e, this.addr(), cinfo));
    let default = e.mem.u32(DEFAULT_VECTOR_FLOAT);
    e.with_stack(0x20, |e, local| {
        let first = local.addr();
        let second = first + 0x10;
        for lane in [0, 4, 8, 12] {
            e.mem.set_u32(first + lane, default);
            e.mem.set_u32(second + lane, default);
        }
        let action = action_of(e, this);
        if action != 0 {
            copy_bytes(e, first, action + 0x20, 16);
            copy_bytes(e, second, action + 0x30, 16);
        }
        e.call(VECTOR_ASSIGN, &args![cinfo + 0x10, first]);
        e.call(VECTOR_ASSIGN, &args![cinfo + 0x10, second]);
    });
    let action = action_of(e, this);
    let first = if action != 0 {
        x87_quiet_bits(e.mem.u32(action + 0x40))
    } else {
        0
    };
    e.mem.set_u32(cinfo + 0x30, first);
    let action = action_of(e, this);
    let second = if action != 0 {
        x87_quiet_bits(e.mem.u32(action + 0x44))
    } else {
        0
    };
    e.mem.set_u32(cinfo + 0x34, second);
}

// Typed from 00cc3b30
pub fn allocate_and_construct_makes_a_0x10_byte_action(e: &mut Engine) -> Ptr {
    let block = e.call(OPERATOR_NEW, &args![0x10u32]).u32();
    if block == 0 {
        return Ptr::NULL;
    }
    construct(e, block);
    Ptr::new(block)
}
