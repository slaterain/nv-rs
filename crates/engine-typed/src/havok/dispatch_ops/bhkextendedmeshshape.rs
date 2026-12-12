use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const DATA_BASE_CONSTRUCT: u32 = 0x00a5_d3a0;
const DATA_VTABLE: u32 = 0x010c_a6b4;
const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
const COUNT_SHAPE: u32 = 0x0126_8678;
const SHAPE_VTABLE: u32 = 0x010c_a744;
fn release_ni_object(e: &mut Engine, object: u32) {
    let count = e
        .call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .i32();
    if count == 0 {
        e.vcall(object, 4, &args![]);
    }
}
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const DATA_BASE_DESTRUCT: u32 = 0x00a5_d3d0;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;
const SUBPART_DESTRUCTOR: u32 = 0x00cc_bb50;
const VECTOR_DESTRUCTOR_ITERATOR: u32 = 0x00ec_5fce;
const MEMORY_MANAGER: u32 = 0x011f_6238;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
// Typed from 00ccb9a0
pub fn data_factory_builds_a_data_object_or_nothing(e: &mut Engine) -> u32 {
    let block = e.call(HEAP_ALLOCATE, &args![0x10u32]).u32();
    if block == 0 {
        return 0;
    }
    e.call(DATA_BASE_CONSTRUCT, &args![block]);
    e.mem.set_u32(block, DATA_VTABLE);
    e.mem.set_u32(block + 8, 0);
    e.mem.set_u32(block + 0xc, 0);
    block
}

// Typed from 00ccbc00
pub fn bhk_extended_mesh_shape_destruct(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    e.mem.set_u32(me, SHAPE_VTABLE);
    let shape = e.mem.u32(me + 8);
    let entries = e.mem.i32(shape + 0xb8);
    if entries > 0 {
        let mut offset = 0u32;
        let mut remaining = entries;
        loop {
            let array = e.mem.u32(shape + 0xb4);
            e.mem
                .set_u32(array.wrapping_add(offset).wrapping_add(0x14), 0);
            offset = offset.wrapping_add(0x60);
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
    typed_call!(
        FAMILY,
        0x00c8_76a0,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_kill(e, this.cast())
    );
    let count = e.mem.u32(COUNT_SHAPE);
    e.mem.set_u32(COUNT_SHAPE, count.wrapping_sub(1));
    let held = e.mem.u32(me + 0x14);
    if held != 0 {
        release_ni_object(e, held);
        e.mem.set_u32(me + 0x14, 0);
    }
    let held = e.mem.u32(me + 0x14);
    if held != 0 {
        release_ni_object(e, held);
    }
    typed_call!(
        FAMILY,
        0x00cd_2de0,
        crate::havok::dispatch_ops::bhkshapecollection::bhk_shape_collection_destructor(e, this)
    );
}

// Typed from 00ccc720
pub fn data_destructor_destroys_the_sub_part_array(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    e.mem.set_u32(me, DATA_VTABLE);
    let (word, saved) = enter_scope(e);
    let array = e.mem.u32(me + 0xc);
    if array != 0 {
        let count = e.mem.u32(array - 4);
        e.call(
            VECTOR_DESTRUCTOR_ITERATOR,
            &args![array, 0x14u32, count, SUBPART_DESTRUCTOR],
        );
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, array - 4]);
    }
    e.mem.set_u32(word, saved);
    e.call(DATA_BASE_DESTRUCT, &args![this]);
}
