//! `BGSDefaultObjectManager`'s functions (the Xbox PDB's `bgsdefaultobjectmanager` source unit),
//! each as the exe does it.
//!
//! The manager is a form: its 0x22 default object pointers from +0x18. The one-line bodies the
//! exe calls are done in place (the form type `00401170`, the byte swap `00401080`, the
//! big-endian test `00401680`); `TESForm`'s functions, `memset`/the allocator and the form
//! leaves are typed calls, and the file reader, the logger, the form type setter (which JIP LN
//! may replace), `00401290` and the loaded-flag test are calls by address.
//!
//! No floats.

use super::{tesform, FAMILY};
use crate::crt;
use crate::draw_f;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine, Ptr};

/// The singleton (`011ca80c`).
const INSTANCE: u32 = 0x011c_a80c;
/// The vtable `01032dc4`.
const VTABLE: u32 = 0x0103_2dc4;
/// The manager's default objects (`TESForm*`, 0x22 of them) from +0x18.
const OBJECTS_OFFSET: u32 = 0x18;
const OBJECT_COUNT: u32 = 0x22;
/// The default object table (`0118c360`): per object a name pointer and, at +4, the form type
/// byte it must have.
const OBJECT_TABLE: u32 = 0x0118_c360;
/// `004f15a0` (`ECX`, one stack word: the form type); JIP LN may replace it.
const SET_FORM_TYPE: u32 = 0x004f_15a0;
/// `00401290` (`ECX`, one stack word): a shared `return true` body some vtables use as their editor
/// id setter, and JohnnyGuitar NVSE's seam at the call `0x58D7BC`.
const SHARED_RETURN_TRUE: u32 = 0x0040_1290;
const EDITOR_ID: u32 = 0x0103_2da4;
const JG_SEAM: u32 = 0x0058_d7bc;
/// `004013e0`: whether bit 3 of the word at +8 is set.
const IS_LOADED: u32 = 0x0040_13e0;
/// `TESFile`'s form type (`00472660`), chunk (`004726b0`), sized data (`00472890`) and next
/// chunk (`004726f0`).
const GET_TES_FORM: u32 = 0x0047_2660;
const GET_TES_CHUNK: u32 = 0x0047_26b0;
const GET_CHUNK_DATA_SIZED: u32 = 0x0047_2890;
const NEXT_CHUNK: u32 = 0x0047_26f0;
/// `00401680` (`ECX` = file): whether the file's data needs its byte order swapped.
const NEEDS_SWAP: u32 = 0x0040_1680;
/// The `DATA` chunk code.
const CHUNK_DATA: u32 = 0x4154_4144;
/// The release build's logging stub (`005b5e40`) and its message.
const LOG: u32 = 0x005b_5e40;
const MESSAGE_NO_DEFAULT_OBJECT: u32 = 0x0103_2efc;

// Typed from 0058d680
/// `BGSDefaultObjectManager::Instance`: the singleton, made on first use (0xa0 bytes and its
/// constructor; null when the allocation fails).
pub fn instance(e: &mut Engine) -> u32 {
    if e.global::<u32>(INSTANCE) == 0 {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crt::crt_a::operator_new(e, 0xa0)
        )
        .addr();
        let manager = if block != 0 {
            typed_call!(FAMILY, 0x0058_d760, constructor(e, Ptr::new(block))).addr()
        } else {
            0
        };
        e.set_global(INSTANCE, manager);
    }
    e.global::<u32>(INSTANCE)
}

// Typed from 0058d710
/// When there is a singleton, deletes it (its vtable slot +0x10 with 1) and clears it.
pub fn dispose(e: &mut Engine) {
    if e.global::<u32>(INSTANCE) == 0 {
        return;
    }
    let manager = e.global::<u32>(INSTANCE);
    if manager != 0 {
        e.vcall(manager, 0x10, &args![1u32]);
    }
    e.set_global(INSTANCE, 0u32);
}

// Typed from 0058d760
/// `BGSDefaultObjectManager::BGSDefaultObjectManager`: the form base, the vtable, form type
/// 0x64, form id 0x31, the editor id `"DefaultObjectManager"` (through JohnnyGuitar NVSE's seam)
/// and the cleared data. Answers `this`.
pub fn constructor(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0048_3370, tesform::construct(e, this.addr()));
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(SET_FORM_TYPE, &args![this, 0x64u32]);
    typed_call!(
        FAMILY,
        0x0048_5c10,
        tesform::set_form_id(e, this.addr(), 0x31, true)
    );
    if e.site(JG_SEAM, &[this.addr(), EDITOR_ID]).is_none() {
        e.call(SHARED_RETURN_TRUE, &args![this, EDITOR_ID]);
    }
    typed_call!(FAMILY, 0x0058_d840, clear(e, this));
    this
}

// Typed from 0058d7f0
/// The scalar deleting destructor: the destructor body, then the object freed when bit 0 of
/// `flags` is set. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0058_d820, destructor_body(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

// Typed from 0058d820
/// The destructor body: the vtable put back, then the `TESForm` destructor.
pub fn destructor_body(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE);
    typed_call!(FAMILY, 0x0048_3630, tesform::destructor(e, this.addr()));
}

// Typed from 0058d840
/// Clears the 0x22 default objects (0x88 bytes at +0x18).
pub fn clear(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crt::mem::memset_wrapper(e, Ptr::new(this.addr() + OBJECTS_OFFSET), 0, 0x88)
    );
}

// Typed from 0058d870
/// Saves the manager: starts the form record, gathers the form ids of its default objects in a
/// stack array and saves them as a `DATA` array chunk, then closes the record.
pub fn save(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x0048_55a0, tesform::start_form(e, this.addr()));
    e.with_stack(OBJECT_COUNT * 4, |e, ids| {
        let mut index: i32 = 0;
        while index < OBJECT_COUNT as i32 {
            let offset = index as u32 * 4;
            let object = e.mem.u32(this.addr() + OBJECTS_OFFSET + offset);
            let id = if object != 0 {
                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, object))
            } else {
                0
            };
            e.mem.set_u32(ids.addr() + offset, id);
            index += 1;
        }
        typed_call!(
            FAMILY,
            0x0048_5710,
            tesform::add_chunk_array_words(e, CHUNK_DATA, ids.addr(), OBJECT_COUNT)
        );
    });
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, this.addr()));
}

// Typed from 0058d920
/// The manager's `Load` (`RET 4`: the file): false unless the record's form type is 0x64;
/// otherwise the form loaded, flag 8 cleared, the `DATA` chunk reading the 0x22 default object ids
/// (each word byte-swapped when the file needs it), flag 8 cleared again and true.
pub fn load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    if e.call(GET_TES_FORM, &args![file]).u32() & 0xff != 0x64 {
        return false;
    }
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x0048_5110,
        tesform::load_form(e, this.addr(), file.addr())
    );
    typed_call!(
        FAMILY,
        0x0048_4ab0,
        tesform::set_flag_8(e, this.addr(), false)
    );
    loop {
        let chunk = e.call(GET_TES_CHUNK, &args![file]).u32();
        if chunk == 0 {
            break;
        }
        if chunk == CHUNK_DATA {
            e.call(
                GET_CHUNK_DATA_SIZED,
                &args![file, base + OBJECTS_OFFSET, 0x88u32],
            );
            if e.call(NEEDS_SWAP, &args![file]).bool() {
                for index in 0..OBJECT_COUNT {
                    let at = base + OBJECTS_OFFSET + index * 4;
                    let word = e.mem.u32(at);
                    e.mem.set_u32(at, word.swap_bytes());
                }
            }
        }
        if !e.call(NEXT_CHUNK, &args![file]).bool() {
            break;
        }
    }
    typed_call!(
        FAMILY,
        0x0048_4ab0,
        tesform::set_flag_8(e, this.addr(), false)
    );
    true
}

// Typed from 0058da10
/// The manager's `InitItem`: unless flag 8 is set, each nonzero default object id gets the
/// manager's file's compile index and becomes its form; a form whose type is not the table's is
/// dropped, and a missing or dropped one is reported with the row's name and the id. Then flag 8
/// is set.
pub fn init_item(e: &mut Engine, this: Ptr) {
    if e.call(IS_LOADED, &args![this]).bool() {
        return;
    }
    e.with_stack(4, |e, id_at| {
        for index in 0..OBJECT_COUNT {
            let slot = this.addr() + OBJECTS_OFFSET + index * 4;
            let id = e.mem.u32(slot);
            e.mem.set_u32(id_at.addr(), id);
            if id == 0 {
                continue;
            }
            let file = typed_call!(FAMILY, 0x0048_4e60, tesform::get_file(e, this.addr(), -1));
            typed_call!(
                FAMILY,
                0x0048_5d50,
                tesform::add_compile_index(e, id_at.addr(), file)
            );
            let id = e.mem.u32(id_at.addr());
            let form = typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, id));
            e.mem.set_u32(slot, form);
            if e.mem.u32(slot) != 0 {
                let form = e.mem.u32(slot);
                let form_type = u32::from(e.mem.u8(form + 4));
                let expected = u32::from(e.mem.u8(OBJECT_TABLE + index * 8 + 4));
                if form_type != expected {
                    e.mem.set_u32(slot, 0);
                }
            }
            if e.mem.u32(slot) == 0 {
                let name = e.mem.u32(OBJECT_TABLE + index * 8);
                let id = e.mem.u32(id_at.addr());
                e.call(LOG, &args![MESSAGE_NO_DEFAULT_OBJECT, name, id]);
            }
        }
    });
    typed_call!(
        FAMILY,
        0x0048_4ab0,
        tesform::set_flag_8(e, this.addr(), true)
    );
}

// Typed from 0058db10
/// `BGSDefaultObjectManager::GetDefaultObject` (the index): 0 when the loaded-flag test on the
/// singleton is false; otherwise the word at `instance + 0x18 + index * 4` (the singleton fetched
/// a second time, as in the exe).
pub fn get_default_object(e: &mut Engine, index: u32) -> u32 {
    let manager = typed_call!(FAMILY, 0x0058_d680, instance(e));
    if !e.call(IS_LOADED, &args![manager]).bool() {
        return 0;
    }
    let manager = typed_call!(FAMILY, 0x0058_d680, instance(e));
    e.mem.u32(
        manager
            .wrapping_add(index.wrapping_mul(4))
            .wrapping_add(OBJECTS_OFFSET),
    )
}
