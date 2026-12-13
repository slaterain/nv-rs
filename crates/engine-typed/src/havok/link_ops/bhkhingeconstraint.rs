use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CONSTRAINT_DESTRUCT: u32 = 0x00c8_9640;
const HINGE_COUNT: u32 = 0x0126_8434;
const HINGE_VTABLE: u32 = 0x0108_fddc;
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
const HINGE_CLASSES: &[(u32, u32)] = &[(HINGE_VTABLE, HINGE_COUNT)];
fn new_constraint(e: &mut Engine, classes: &[(u32, u32)]) -> u32 {
    let block = e.call(HEAP_ALLOCATE, &args![0x10u32]).u32();
    construct_constraint(e, block, classes)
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
fn bump(e: &mut Engine, counter: u32) {
    let value = e.mem.u32(counter);
    e.mem.set_u32(counter, value.wrapping_add(1));
}
const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
const DATA_SIZE: u32 = 0xb0;
const HINGE_DATA_CONSTRUCT: u32 = 0x00cb_e7b0;
fn create_data_block(e: &mut Engine, this: Ptr, size: u32, construct: u32) {
    let (word, saved) = enter_scope(e);
    if e.mem.u32(this.addr() + 4) == 0 {
        let block = havok_allocate(e, size);
        let data = e.call(construct, &args![block]).u32();
        e.mem.set_u32(this.addr() + 4, data);
    }
    e.mem.set_u32(word, saved);
}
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
const HINGE_CINFO_BLOCK_VTABLE: u32 = 0x0108_ff98;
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
const CINFO_SAVE_BINARY: u32 = 0x00c8_a280;
const CINFO_GET_VIEWER_STRINGS: u32 = 0x00c8_a560;
const NAME_AXLE_IN_B: u32 = 0x010c_8388;
const NAME_PERP_2_AXLE_IN_A_1: u32 = 0x010c_8378;
const NAME_PERP_2_AXLE_IN_A_2: u32 = 0x010c_8368;
const NAME_PIVOT_IN_A: u32 = 0x010c_839c;
const NAME_PIVOT_IN_B: u32 = 0x010c_8390;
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
// Typed from 00cbd970
pub fn bhk_hinge_constraint_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), HINGE_VTABLE);
    typed_call!(
        FAMILY,
        0x00c8_76a0,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_kill(e, this.cast())
    );
    let count = e.mem.u32(HINGE_COUNT);
    e.mem.set_u32(HINGE_COUNT, count.wrapping_sub(1));
    e.call(CONSTRAINT_DESTRUCT, &args![this]);
}

// Typed from 00cbda30
pub fn hk_hinge_constraint_cinfo_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(CINFO_LOAD_BINARY, &args![this, stream]);
    let data = e.mem.u32(this.addr() + 4);
    for frame in [data + 0x20, data + 0x60] {
        let reader = e.mem.u32(stream + 0x24c);
        stream_transfer(e, reader, 8, frame, 0x40, None, 0);
    }
    if e.mem.u8(stream + 0x1e5) != 1 {
        for frame in [data + 0x20, data + 0x60] {
            for offset in [0x30, 0x34, 0x38, 0x3c] {
                let word = e.mem.u32(frame + offset);
                e.mem.set_u32(frame + offset, word.swap_bytes());
            }
            typed_call!(FAMILY,0x00c8_cdb0, crate::havok::dispatch_ops::bhkrigidbody::swapping_the_inertia_tensor_swaps_twelve_words(e, Ptr::new(frame)));
        }
    }
}

// Typed from 00cbdae0
pub fn factory_builds_a_hinge_constraint_or_nothing(e: &mut Engine) -> u32 {
    new_constraint(e, HINGE_CLASSES)
}

// Typed from 00cbdcb0
pub fn hk_hinge_constraint_cinfo_create_data(e: &mut Engine, this: Ptr) -> u32 {
    create_data_block(e, this, DATA_SIZE, HINGE_DATA_CONSTRUCT);
    DATA_SIZE
}

// Typed from 00cbdd60
pub fn bhk_hinge_constraint_create_clone(e: &mut Engine, this: Ptr, context: u32) -> u32 {
    clone_constraint(e, this, context, HINGE_CLASSES)
}

// Typed from 00cbde40
pub fn bhk_hinge_constraint_create_cinfo(e: &mut Engine, this: Ptr, created: u32) -> u32 {
    create_cinfo_block(e, this, created, 0x14, HINGE_CINFO_BLOCK_VTABLE)
}

// Typed from 00cbdf10
pub fn hk_hinge_constraint_cinfo_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(CINFO_SAVE_BINARY, &args![this, stream]);
    let data = e.mem.u32(this.addr() + 4);
    for frame in [data + 0x20, data + 0x60] {
        let writer = e.mem.u32(stream + 0x250);
        stream_transfer(e, writer, 0xc, frame, 0x40, Some(0x40), 1);
    }
}

// Typed from 00cbdf80
pub fn hk_hinge_constraint_cinfo_get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let (word, saved) = enter_scope(e);
    e.call(CINFO_GET_VIEWER_STRINGS, &args![this, strings]);
    let data = e.mem.u32(this.addr() + 4);
    if data != 0 {
        e.with_stack(12, |e, point| {
            let names = [
                (0x50, NAME_PIVOT_IN_A),
                (0x90, NAME_PIVOT_IN_B),
                (0x60, NAME_AXLE_IN_B),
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
    }
    e.mem.set_u32(word, saved);
}
