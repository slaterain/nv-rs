use super::enter_scope;
use super::push_viewer_string;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;
const RAW_FREE: u32 = 0x00aa_10f0;
const PROCESS_CLONE_TARGET: u32 = 0x00a5_d430;
const BASE_LOAD_BINARY: u32 = 0x00a7_b4a0;
const STREAM_AFTER_LOAD: u32 = 0x00a6_4670;
const BASE_REGISTER_STREAMABLES: u32 = 0x00a7_b290;
const RAW_ALLOCATE: u32 = 0x00aa_1070;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
fn release_ni_object(e: &mut Engine, object: u32) {
    let count = e
        .call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .i32();
    if count == 0 {
        e.vcall(object, 4, &args![]);
    }
}
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const CONSTRUCT: u32 = 0x00cc_1d80;
const FACTORY_NAME: u32 = 0x011f_49e0;
const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
const OBJECT_SIZE: u32 = 0x24;
const SET_NAME: u32 = 0x00a5_b950;
const BASE_GET_VIEWER_STRINGS: u32 = 0x00a7_b580;
const EXTRA_DATA_RTTI: u32 = 0x0126_8598;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;

const ARRAY_SET_AT: u32 = 0x00cc_1a10;
const BASE_COPY_MEMBERS: u32 = 0x00a7_b330;
const BASE_LINK_OBJECT: u32 = 0x00a7_b3b0;
const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const STREAM_LINK_ID_COUNT: u32 = 0x00a6_3460;
// Typed from 00c9ae80
pub fn array_deleting_destructor_frees_the_data_and_the_object_on_bit_0(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    let data = e.mem.u32(this.addr() + 4);
    e.mem.set_u32(this.addr(), 0x010c_6b04);
    e.call(RAW_FREE, &args![data]);
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00cc1960
pub fn bhk_extra_data_process_clone(e: &mut Engine, this: Ptr, clone: u32) -> u32 {
    e.call(PROCESS_CLONE_TARGET, &args![this, clone]).u32()
}

// Typed from 00cc1970
pub fn bhk_extra_data_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(BASE_LOAD_BINARY, &args![this, stream]);
    e.call(STREAM_AFTER_LOAD, &args![stream]);
}

// Typed from 00cc1990
pub fn bhk_extra_data_register_streamables(e: &mut Engine, this: Ptr, stream: u32) -> u8 {
    let registered = e.call(BASE_REGISTER_STREAMABLES, &args![this, stream]).u8();
    let count = e.mem.u32(this.addr() + 0x1c);
    let mut index = 0;
    while index < count {
        let data = e.mem.u32(this.addr() + 0x10);
        let object = e.mem.u32(data.wrapping_add(index * 4));
        if object != 0 {
            e.vcall(object, 0x54, &args![stream]);
        }
        index += 1;
    }
    registered
}

// Typed from 00cc1b40
pub fn set_size_grows_by_copying_entries_and_adding_references(
    e: &mut Engine,
    this: Ptr,
    new_size: u32,
) {
    let array = this.addr();
    if new_size == e.mem.u32(array + 8) {
        return;
    }
    if new_size < e.mem.u32(array + 0xc) {
        let mut index = new_size;
        loop {
            let slot = e.mem.u32(array + 4).wrapping_add(index.wrapping_mul(4));
            let object = e.mem.u32(slot);
            if object != 0 {
                release_ni_object(e, object);
                e.mem.set_u32(slot, 0);
                let count = e.mem.u32(array + 0x10);
                e.mem.set_u32(array + 0x10, count.wrapping_add(0xffff_ffff));
            }
            index += 1;
            if index >= e.mem.u32(array + 0xc) {
                break;
            }
        }
        e.mem.set_u32(array + 0xc, new_size);
    }
    let old_block = e.mem.u32(array + 4);
    e.mem.set_u32(array + 8, new_size);
    if new_size > 0 {
        let block = e.call(RAW_ALLOCATE, &args![new_size.wrapping_mul(4)]).u32();
        e.mem.set_u32(array + 4, block);
        if e.mem.u32(array + 0xc) > 0 {
            let mut index = 0u32;
            loop {
                let new_block = e.mem.u32(array + 4);
                let offset = index.wrapping_mul(4);
                let existing = e.mem.u32(new_block.wrapping_add(offset));
                let wanted = e.mem.u32(old_block.wrapping_add(offset));
                if existing != wanted {
                    if existing != 0 {
                        release_ni_object(e, existing);
                    }
                    e.mem.set_u32(new_block.wrapping_add(offset), wanted);
                    if wanted != 0 {
                        e.call(INTERLOCKED_INCREMENT, &args![wanted.wrapping_add(4)]);
                    }
                }
                index += 1;
                if index >= e.mem.u32(array + 0xc) {
                    break;
                }
            }
        }
        let mut index = e.mem.u32(array + 0xc);
        if index < e.mem.u32(array + 8) {
            loop {
                let slot = e.mem.u32(array + 4).wrapping_add(index.wrapping_mul(4));
                let object = e.mem.u32(slot);
                if object != 0 {
                    release_ni_object(e, object);
                    e.mem.set_u32(slot, 0);
                }
                index += 1;
                if index >= e.mem.u32(array + 8) {
                    break;
                }
            }
        }
    } else {
        e.mem.set_u32(array + 4, 0);
    }
    e.call(RAW_FREE, &args![old_block]);
}

// Typed from 00cc1cf0
pub fn remove_all_releases_and_clears_every_entry(e: &mut Engine, this: Ptr) {
    let array = this.addr();
    let mut index = 0u32;
    if e.mem.u32(array + 0xc) > 0 {
        loop {
            let slot = e.mem.u32(array + 4).wrapping_add(index.wrapping_mul(4));
            let object = e.mem.u32(slot);
            if object != 0 {
                release_ni_object(e, object);
                e.mem.set_u32(slot, 0);
            }
            index += 1;
            if index >= e.mem.u32(array + 0xc) {
                break;
            }
        }
    }
    e.mem.set_u32(array + 0x10, 0);
    e.mem.set_u32(array + 0xc, 0);
}

// Typed from 00cc1ef0
pub fn factory_names_the_object_even_when_the_allocation_failed(e: &mut Engine) -> u32 {
    let block = e.call(HEAP_ALLOCATE, &args![OBJECT_SIZE]).u32();
    let object = if block != 0 {
        e.call(CONSTRUCT, &args![block]).u32()
    } else {
        0
    };
    e.call(SET_NAME, &args![object, FACTORY_NAME]);
    object
}

// Typed from 00cc1f80
pub fn bhk_extra_data_get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let (word, saved) = enter_scope(e);
    e.call(BASE_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.global::<u32>(EXTRA_DATA_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings, text);
    let count = e.mem.u32(this.addr() + 0x1c);
    let mut index = 0;
    while index < count {
        let data = e.mem.u32(this.addr() + 0x10);
        let object = e.mem.u32(data.wrapping_add(index * 4));
        if object != 0 {
            e.vcall(object, 0x60, &args![strings]);
        }
        index += 1;
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00cc2080
pub fn add_object_deletes_an_object_nobody_else_holds(e: &mut Engine, this: Ptr, object: u32) {
    if object == 0 {
        return;
    }
    e.call(INTERLOCKED_INCREMENT, &args![object + 4]);
    let array = this.addr() + 0xc;
    let used = e.mem.u32(array + 0xc);
    if used >= e.mem.u32(array + 8) {
        let growth = e.mem.u32(array + 0x14);
        typed_call!(FAMILY,0x00cc_1b40, crate::havok::object_ops::bhkextradata::set_size_grows_by_copying_entries_and_adding_references(e, Ptr::new(array), growth.wrapping_add(used)));
    }
    e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), object);
        e.call(ARRAY_SET_AT, &args![array, used, cell]);
    });
    release_ni_object(e, object);
}

// Typed from 00cc2120
pub fn copy_into_clone_adds_each_entry_clone_and_restores_the_scope(
    e: &mut Engine,
    this: Ptr,
    clone: u32,
    context: u32,
) {
    let (word, saved) = enter_scope(e);
    e.call(BASE_COPY_MEMBERS, &args![this, clone, context]);
    let count = e.mem.u32(this.addr() + 0x1c);
    typed_call!(FAMILY,0x00cc_1b40, crate::havok::object_ops::bhkextradata::set_size_grows_by_copying_entries_and_adding_references(e, Ptr::new(clone + 0xc), count));
    let mut index = 0;
    while index < count {
        let data = e.mem.u32(this.addr() + 0x10);
        let object = e.mem.u32(data.wrapping_add(index * 4));
        let copy = if object != 0 {
            e.vcall(object, 0x48, &args![context]).u32()
        } else {
            0
        };
        typed_call!(
            FAMILY,
            0x00cc_2080,
            crate::havok::object_ops::bhkextradata::add_object_deletes_an_object_nobody_else_holds(
                e,
                Ptr::new(clone),
                copy
            )
        );
        index += 1;
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00cc21f0
pub fn bhk_extra_data_link_object(e: &mut Engine, this: Ptr, stream: u32) {
    let (word, saved) = enter_scope(e);
    e.call(BASE_LINK_OBJECT, &args![this, stream]);
    let mut remaining = e.call(STREAM_LINK_ID_COUNT, &args![stream]).u32();
    if remaining > 0 {
        loop {
            let object = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
            if object != 0 {
                typed_call!(FAMILY,0x00cc_2080, crate::havok::object_ops::bhkextradata::add_object_deletes_an_object_nobody_else_holds(e, this, object));
            }
            remaining = remaining.wrapping_sub(1);
            if remaining == 0 {
                break;
            }
        }
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00cc22a0
pub fn bhk_extra_data_create_clone(e: &mut Engine, this: Ptr, context: u32) -> u32 {
    let (word, saved) = enter_scope(e);
    let block = e.call(HEAP_ALLOCATE, &args![OBJECT_SIZE]).u32();
    let clone = if block != 0 {
        e.call(CONSTRUCT, &args![block]).u32()
    } else {
        0
    };
    typed_call!(FAMILY,0x00cc_2120, crate::havok::object_ops::bhkextradata::copy_into_clone_adds_each_entry_clone_and_restores_the_scope(e, this, clone, context));
    e.mem.set_u32(word, saved);
    clone
}
