use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LIMITS_COUNT: u32 = 0x0126_8630;
const LIMITS_VTABLE: u32 = 0x010c_9f74;
const CONSTRAINT_DESTRUCT: u32 = 0x00c8_9640;
const LIMITS_CLASSES: &[(u32, u32)] = &[(LIMITS_VTABLE, LIMITS_COUNT)];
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
const DATA_SIZE: u32 = 0xa0;
const LIMITS_DATA_CONSTRUCT: u32 = 0x00d5_2fc0;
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
const LIMITS_CINFO_BLOCK_VTABLE: u32 = 0x010c_a050;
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
const CINFO_LOAD_BINARY: u32 = 0x00c8_a230;
fn stream_transfer(
    e: &mut Engine,
    object: u32,
    function_offset: u32,
    buffer: u32,
    size: u32,
    length: Option<u32>,
    flag: u32,
) {
    let function = e.mem.u32(object + function_offset);
    let moved = match length {
        Some(initial) => e.with_stack(4, |e, cell| {
            e.mem.set_u32(cell.addr(), initial);
            e.call(function, &args![object, buffer, size, cell, flag])
                .u32()
        }),
        None => e
            .call(function, &args![object, buffer, size, 0u32, flag])
            .u32(),
    };
    let position = e.mem.u32(object + 4);
    e.mem.set_u32(object + 4, position.wrapping_add(moved));
}
const CINFO_SAVE_BINARY: u32 = 0x00c8_a280;
const NAME_AXLE_IN_B: u32 = 0x010c_8388;
const NAME_FIRST_LIMIT: u32 = 0x010c_835c;
const NAME_PERP_2_AXLE_IN_A_1: u32 = 0x010c_8378;
const NAME_PERP_2_AXLE_IN_A_2: u32 = 0x010c_8368;
const NAME_SECOND_LIMIT: u32 = 0x010c_8350;
const CINFO_GET_VIEWER_STRINGS: u32 = 0x00c8_a560;
const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
const NI_POINT3_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
const VECTOR_TO_POINT: u32 = 0x004a_3970;

fn push_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings + 0xa));
    if size >= u32::from(e.mem.u16(strings + 8)) {
        let step = u32::from(e.mem.u16(strings + 0xe));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
// Typed from 00cc8480
pub fn bhk_hinge_limits_constraint_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), LIMITS_VTABLE);
    typed_call!(
        FAMILY,
        0x00c8_76a0,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_kill(e, this.cast())
    );
    let count = e.mem.u32(LIMITS_COUNT);
    e.mem.set_u32(LIMITS_COUNT, count.wrapping_sub(1));
    e.call(CONSTRAINT_DESTRUCT, &args![this]);
}

// Typed from 00cc8520
pub fn factory_builds_a_constraint_or_nothing(e: &mut Engine) -> u32 {
    let block = e.call(HEAP_ALLOCATE, &args![0x10u32]).u32();
    construct_constraint(e, block, LIMITS_CLASSES)
}

// Typed from 00cc85b0
pub fn hk_hinge_limits_constraint_cinfo_clone_data(
    e: &mut Engine,
    this: Ptr,
    data: u32,
    context: u32,
) -> u32 {
    let (word, saved) = enter_scope(e);
    let source = e.mem.u32(this.addr() + 4);
    let data = if data == 0 {
        let block = havok_allocate(e, DATA_SIZE);
        typed_call!(
            FAMILY,
            0x00d5_2fc0,
            crate::havok::sdk::hkphingelimitsdata::hkp_hinge_limits_data_construct(
                e,
                Ptr::new(block)
            )
        )
        .addr()
    } else {
        data
    };
    for offset in (0x20..0x80).step_by(4) {
        let value = e.mem.u32(source + offset);
        e.mem.set_u32(data + offset, value);
    }
    for offset in [0x84, 0x88] {
        let value = x87_quiet_bits(e.mem.u32(source + offset));
        e.mem.set_u32(data + offset, value);
    }
    let result = e.call(CINFO_CLONE_DATA, &args![this, data, context]).u32();
    e.mem.set_u32(word, saved);
    result
}

// Typed from 00cc86c0
pub fn hk_hinge_limits_constraint_cinfo_create_data(e: &mut Engine, this: Ptr) -> u32 {
    create_data_block(e, this, DATA_SIZE, LIMITS_DATA_CONSTRUCT);
    DATA_SIZE
}

// Typed from 00cc8770
pub fn bhk_hinge_limits_constraint_create_clone(e: &mut Engine, this: Ptr, context: u32) -> u32 {
    clone_constraint(e, this, context, LIMITS_CLASSES)
}

// Typed from 00cc8850
pub fn bhk_hinge_limits_constraint_create_cinfo(e: &mut Engine, this: Ptr, created: u32) -> u32 {
    create_cinfo_block(e, this, created, 0x14, LIMITS_CINFO_BLOCK_VTABLE)
}

// Typed from 00cc8950
pub fn hk_hinge_limits_constraint_cinfo_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(CINFO_LOAD_BINARY, &args![this, stream]);
    let data = e.mem.u32(this.addr() + 4);
    for (offset, size) in [(0x20, 0x30), (0x50, 0x30), (0x84, 4), (0x88, 4)] {
        let reader = e.mem.u32(stream + 0x24c);
        stream_transfer(e, reader, 8, data + offset, size, Some(size), 1);
    }
}

// Typed from 00cc8a10
pub fn hk_hinge_limits_constraint_cinfo_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let data = e.mem.u32(this.addr() + 4);
    for (offset, size) in [(0x20, 0x30), (0x50, 0x30), (0x84, 4), (0x88, 4)] {
        let writer = e.mem.u32(stream + 0x250);
        stream_transfer(e, writer, 0xc, data + offset, size, Some(size), 1);
    }
    e.call(CINFO_SAVE_BINARY, &args![this, stream]);
}

// Typed from 00cc8ad0
pub fn hk_hinge_limits_constraint_cinfo_get_viewer_strings(
    e: &mut Engine,
    this: Ptr,
    strings: u32,
) {
    let (word, saved) = enter_scope(e);
    e.call(CINFO_GET_VIEWER_STRINGS, &args![this, strings]);
    let data = e.mem.u32(this.addr() + 4);
    if data != 0 {
        e.with_stack(12, |e, point| {
            let names = [
                (0x50, NAME_AXLE_IN_B),
                (0x30, NAME_PERP_2_AXLE_IN_A_1),
                (0x40, NAME_PERP_2_AXLE_IN_A_2),
            ];
            for (offset, name) in names {
                e.call(VECTOR_TO_POINT, &args![point, data + offset]);
                let text = e
                    .call(NI_POINT3_GET_VIEWER_STRING, &args![point, name])
                    .u32();
                push_viewer_string(e, strings, text);
            }
        });
        for (offset, name) in [(0x84, NAME_FIRST_LIMIT), (0x88, NAME_SECOND_LIMIT)] {
            let limit = x87_quiet_bits(e.mem.u32(data + offset));
            let text = e
                .call(NI_GET_VIEWER_STRING_FLOAT, &args![name, limit])
                .u32();
            push_viewer_string(e, strings, text);
        }
    }
    e.mem.set_u32(word, saved);
}
