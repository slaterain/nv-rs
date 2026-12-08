//! The `NiTArray` and window array functions of `run_00869600.rs` (misc-016): the array
//! constructors and destructors, `SetAtGrow`, `SetSize`, the pointer-set bookkeeping, the
//! shut-down callback and the main window procedure.
//!
//! Each function keeps the translation's body; its calls of a function of this family go through
//! `typed_call!`, the rest by address with `e.call`.

use super::FAMILY;
use crate::image;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::types::NiTArray;
use engine_core::{args, entry, typed_call, Engine};

/// `GarbageCollector::CritSec` (Xbox PDB), a `BSSpinLock`.
const CRIT_SEC: u32 = 0x011d_e8e0;
/// Bit set of the kinds currently being added (`1` references, `2` 3D
/// objects, `4` biped animations, `8` animations, `0x10` temp effects,
/// `0x20` navmeshes); see [`fn_008681c0`].
const ACTIVE_KINDS: u32 = 0x011d_e804;
/// Set while [`garbage_collector_clear_all`] runs.
const CLEARING_ALL: u32 = 0x011d_e958;
/// Pointer to the `ModelLoader` (the `this` of `ModelLoader::CancelReference`,
/// `00445570`, in [`garbage_collector_add`]).
const MODEL_LOADER: u32 = 0x011c_3b3c;
/// A pointer to an object whose flag word at +0x244 bit 1 `0042ce10` tests
/// (what that object is, is not known).
const FLAGGED_OBJECT: u32 = 0x011d_df38;
/// Offset of the thread flag in the TLS block.
const TLS_THREAD_FLAG: u32 = 0x298;
const OBJECT_GARBAGE_FLAG_SET: u32 = 0x011d_e874;
const OBJECT_GARBAGE_FLAG_CLEAR: u32 = 0x011d_e8bc;
const ACTOR_3D_GARBAGE_FLAG_SET: u32 = 0x011d_e888;
const ACTOR_3D_GARBAGE_FLAG_CLEAR: u32 = 0x011d_e848;
const BIPED_GARBAGE_FLAG_SET: u32 = 0x011d_e910;
const BIPED_GARBAGE_FLAG_CLEAR: u32 = 0x011d_e838;
/// `AnimGarbageA` (Xbox PDB): the only animation array.
const ANIM_GARBAGE: u32 = 0x011d_e808;
const EFFECT_GARBAGE_FLAG_SET: u32 = 0x011d_e828;
const EFFECT_GARBAGE_FLAG_CLEAR: u32 = 0x011d_e858;
const NAVMESH_GARBAGE_FLAG_SET: u32 = 0x011d_e924;
const NAVMESH_GARBAGE_FLAG_CLEAR: u32 = 0x011d_e898;
const KIND_OBJECT: u32 = 1;
const KIND_ACTOR_3D: u32 = 2;
const KIND_BIPED: u32 = 4;
const KIND_ANIM: u32 = 8;
const KIND_EFFECT: u32 = 0x10;
const KIND_NAVMESH: u32 = 0x20;
const NAME_ADD_OBJECT: u32 = 0x0108_267c;
const NAME_REMOVE_OBJECT: u32 = 0x0108_26a4;
const NAME_ADD_ANIM: u32 = 0x0108_26cc;
const NAME_ADD_EFFECT: u32 = 0x0108_26f0;
const NAME_ADD_BIPED: u32 = 0x0108_2714;
const NAME_ADD_ACTOR_3D: u32 = 0x0108_2738;
const NAME_ADD_NAVMESH: u32 = 0x0108_275c;
const NAME_UPDATE: u32 = 0x0108_2780;
const NAME_CLEAR_TEMP_EFFECTS: u32 = 0x0108_279c;
const NAME_CLEAR_ALL: u32 = 0x0108_27c4;
/// `m_usSize` of an `NiTArray`.
const ARRAY_SIZE: u32 = 0x0065_8930;
const ARRAY_ELEMENT: u32 = 0x0087_7a30;
const SIMPLE_ARRAY_SIZE: u32 = 0x0044_ddc0;
/// Address of element `index` of a `BSSimpleArray` (calls `ARRAY_ELEMENT`).
const SIMPLE_ARRAY_ELEMENT: u32 = 0x006a_7ad0;
/// Appends a pointer (passed by address) to an `NiTArray` of raw pointers.
const ARRAY_ADD_POINTER: u32 = 0x0086_93c0;
/// Appends an `NiPointer<BSTempEffect>` (passed by address).
const ARRAY_ADD_EFFECT: u32 = 0x0086_93f0;
/// Appends an `NiPointer<NiAVObject>` (passed by address).
const ARRAY_ADD_ACTOR_3D: u32 = 0x004a_fc50;
/// Appends a navmesh pointer (passed by address) to a `BSSimpleArray`.
const SIMPLE_ARRAY_ADD: u32 = 0x007c_b2e0;
/// Empties an `NiTArray` of raw pointers (sets its sizes to zero).
const ARRAY_CLEAR: u32 = 0x005e_03d0;
/// Removes element `index` of an `NiTArray` of raw pointers by moving the
/// last one into its place (`fn_008691d0` is the PC copy for references).
const ARRAY_REMOVE_AT: u32 = 0x009e_98d0;
/// Empties a `BSSimpleArray` (`this`, `bFreeMemory`).
const SIMPLE_ARRAY_CLEAR: u32 = 0x0084_54f0;
/// `BSSimpleArray<...>::Remove(index, count)`.
const SIMPLE_ARRAY_REMOVE: u32 = 0x006b_f8f0;
const NI_POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const NI_POINTER_DESTRUCT: u32 = 0x0045_cec0;
const NI_POINTER_COPY_CONSTRUCT: u32 = 0x0055_9a40;
const NI_POINTER_ASSIGN: u32 = 0x006e_5cc0;
const NI_POINTER_GET: u32 = 0x0055_9450;
/// `NiPointer::operator!=` (compares the two pointers).
const NI_POINTER_NOT_EQUAL: u32 = 0x0063_1820;
/// `InterlockedExchange` (kernel32 import; the exe calls it through the
/// import table slot at this address).
const INTERLOCKED_EXCHANGE: u32 = 0x00fd_f0e4;

// Typed from 008691d0
pub fn fn_008691d0(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let array = this.cast::<NiTArray>();
    if index >= e.get(array, NiTArray::m_usSize) as u32 {
        return 0;
    }
    let new_size = e.get(array, NiTArray::m_usSize).wrapping_sub(1);
    e.set(array, NiTArray::m_usSize, new_size);
    let base = e.get(array, NiTArray::m_pBase);
    let removed = e.mem.u32(base.wrapping_add(index * 4));
    let last = e.mem.u32(base.wrapping_add(new_size as u32 * 4));
    e.mem.set_u32(base.wrapping_add(index * 4), last);
    e.mem.set_u32(base.wrapping_add(new_size as u32 * 4), 0);
    if removed != 0 {
        let count = e.get(array, NiTArray::m_usESize).wrapping_sub(1);
        e.set(array, NiTArray::m_usESize, count);
    }
    removed
}

// Typed from 00868210
pub fn fn_00868210(e: &mut Engine, this: Ptr<GarbageCollectorGuard>) {
    if !e.get(this, GarbageCollectorGuard::bWasSet) {
        let mask = e.get(this, GarbageCollectorGuard::mask);
        let active: u32 = e.global(ACTIVE_KINDS);
        e.set_global(ACTIVE_KINDS, !mask & active);
    }
    typed_call!(FAMILY, 0x00867f80, fn_00867f80(e));
}

// Typed from 00868250
pub fn fn_00868250(e: &mut Engine, this: Ptr) -> bool {
    let inner = e.mem.u32(this.addr());
    typed_call!(FAMILY, 0x0086_91b0, fn_008691b0(e, Ptr::new(inner)))
}

// Typed from 00869420
pub fn fn_00869420(e: &mut Engine, source: u32, destination: u32) {
    let mut index = 0;
    while index < array_size(e, source) {
        let slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, source, index)
        );
        let copy = e.mem.alloc(4);
        e.call(NI_POINTER_COPY_CONSTRUCT, &args![copy, slot]);
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, copy)) != 0 {
            e.call(ARRAY_ADD_ACTOR_3D, &args![destination, copy]);
        }
        e.call(NI_POINTER_DESTRUCT, &args![copy]);
        e.mem.free(copy);
        index += 1;
    }
}

// Typed from 008691b0
pub fn fn_008691b0(e: &mut Engine, this: Ptr) -> bool {
    e.call(0x0078_d200, &args![this.addr() + 0x20]).bool()
}

// Typed from 00867f50
pub fn fn_00867f50(e: &mut Engine, name: u32) {
    e.call(0x0040_fbf0, &args![CRIT_SEC, name]);
}

// Typed from 008681c0
pub fn fn_008681c0(
    e: &mut Engine,
    this: Ptr<GarbageCollectorGuard>,
    mask: u32,
    name: u32,
) -> Ptr<GarbageCollectorGuard> {
    e.set(this, GarbageCollectorGuard::mask, mask);
    typed_call!(FAMILY, 0x0086_7f50, fn_00867f50(e, name));
    let active: u32 = e.global(ACTIVE_KINDS);
    e.set(this, GarbageCollectorGuard::bWasSet, active & mask != 0);
    let active: u32 = e.global(ACTIVE_KINDS);
    e.set_global(ACTIVE_KINDS, active | mask);
    this
}

// Typed from 00867f80
pub fn fn_00867f80(e: &mut Engine) {
    e.call(0x0040_fba0, &args![CRIT_SEC]);
}

// Typed from 004dffa0
pub fn ni_t_array_ni_pointer_bs_temp_effect_remove_all(e: &mut Engine, this: Ptr<NiTArray>) {
    let null_pointer = e.mem.alloc(4);
    let mut index: u16 = 0;
    while (index as u32) < e.get(this, NiTArray::m_usSize) as u32 {
        e.call(NI_POINTER_CONSTRUCT, &args![null_pointer, 0u32]);
        let base = e.get(this, NiTArray::m_pBase);
        e.call(
            NI_POINTER_ASSIGN,
            &args![base.wrapping_add(index as u32 * 4), null_pointer],
        );
        e.call(NI_POINTER_DESTRUCT, &args![null_pointer]);
        index = index.wrapping_add(1);
    }
    e.mem.free(null_pointer);
    e.set(this, NiTArray::m_usSize, 0);
    e.set(this, NiTArray::m_usESize, 0);
}

// Typed from 00868ce0
pub fn fn_00868ce0(e: &mut Engine, this: Ptr) {
    let flags = e.mem.u32(this.addr() + 4);
    typed_call!(
        FAMILY,
        0x0086_8770,
        fn_00868770(e, this.addr() + 4, flags & 0xbfff_ffff)
    );
}

// Typed from 00418e00
pub fn fn_00418e00(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x004a_ae50, &args![this]);
    if flags & 1 != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 004b0220
pub fn fn_004b0220(e: &mut Engine, pointer: Ptr) -> u32 {
    if pointer.is_null() {
        return 0;
    }
    e.call(0x0066_7120, &args![pointer, 3u32]).u32()
}

// Typed from 00869190
pub fn fn_00869190(e: &mut Engine, value: u8) {
    let address = thread_flag_address(e);
    e.mem.set_u8(address, value);
}

// Typed from 00869180
pub fn fn_00869180(e: &mut Engine, mask: u32) -> bool {
    e.global::<u32>(ACTIVE_KINDS) & mask != 0
}

// Typed from 00868270
pub fn garbage_collector_remove(e: &mut Engine, object: u32) {
    typed_call!(FAMILY, 0x0086_7f50, fn_00867f50(e, NAME_REMOVE_OBJECT));
    for array in [OBJECT_GARBAGE_FLAG_SET, OBJECT_GARBAGE_FLAG_CLEAR] {
        let count = array_size(e, array);
        for index in 0..count {
            if array_pointer_at(e, array, index) == object {
                typed_call!(FAMILY, 0x0086_91d0, fn_008691d0(e, Ptr::new(array), index));
                break;
            }
        }
    }
    typed_call!(FAMILY, 0x00867f80, fn_00867f80(e));
}

// Typed from 00869260
pub fn ni_t_array_ni_pointer_ni_av_object_remove_at(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    index: u32,
) -> Ptr {
    let array = this.cast::<NiTArray>();
    if index >= e.get(array, NiTArray::m_usSize) as u32 {
        e.call(NI_POINTER_CONSTRUCT, &args![result, 0u32]);
        return result;
    }
    let base = e.get(array, NiTArray::m_pBase);
    let slot = base.wrapping_add(index * 4);
    let taken = e.mem.alloc(4);
    let null_pointer = e.mem.alloc(4);
    e.call(NI_POINTER_COPY_CONSTRUCT, &args![taken, slot]);
    e.call(NI_POINTER_CONSTRUCT, &args![null_pointer, 0u32]);
    e.call(NI_POINTER_ASSIGN, &args![slot, null_pointer]);
    e.call(NI_POINTER_DESTRUCT, &args![null_pointer]);
    e.call(NI_POINTER_CONSTRUCT, &args![null_pointer, 0u32]);
    let was_set = e
        .call(NI_POINTER_NOT_EQUAL, &args![taken, null_pointer])
        .bool();
    e.call(NI_POINTER_DESTRUCT, &args![null_pointer]);
    if was_set {
        let count = e.get(array, NiTArray::m_usESize).wrapping_sub(1);
        e.set(array, NiTArray::m_usESize, count);
    }
    let size = e.get(array, NiTArray::m_usSize);
    if index == (size as u32).wrapping_sub(1) & 0xffff {
        e.set(array, NiTArray::m_usSize, size.wrapping_sub(1));
    }
    e.call(NI_POINTER_COPY_CONSTRUCT, &args![result, taken]);
    e.call(NI_POINTER_DESTRUCT, &args![taken]);
    e.mem.free(null_pointer);
    e.mem.free(taken);
    result
}

// Typed from 00868740
pub fn fn_00868740(e: &mut Engine, this: Ptr) {
    let flags = e.mem.u32(this.addr() + 4);
    typed_call!(
        FAMILY,
        0x0086_8770,
        fn_00868770(e, this.addr() + 4, flags | 0x4000_0000)
    );
}

// Typed from 00867f70
pub fn fn_00867f70(e: &mut Engine) -> bool {
    e.call(0x0078_d200, &args![CRIT_SEC]).bool()
}

// Typed from 008694c0
pub fn fn_008694c0(e: &mut Engine, source: u32, destination: u32) {
    let mut index = 0;
    while index < array_size(e, source) {
        let value = array_pointer_at(e, source, index);
        if value != 0 {
            add_pointer(e, destination, ARRAY_ADD_POINTER, value);
        }
        index += 1;
    }
}

// Typed from 00868770
pub fn fn_00868770(e: &mut Engine, target: u32, value: u32) {
    e.call(INTERLOCKED_EXCHANGE, &args![target, value]);
}

image! {
    /// The 8-byte scope guard the `Add` overloads keep on their stack (no
    /// Xbox PDB type; the name is made up here): [`fn_008681c0`] builds it,
    /// [`fn_00868210`] undoes it.
    pub struct GarbageCollectorGuard / GarbageCollectorGuardImage: 8 {
        /// The kind bit this scope adds to [`ACTIVE_KINDS`].
        0x00 mask: u32,
        /// Whether that bit was already set when the scope began.
        0x04 bWasSet: bool,
    }

}

fn thread_flag_address(e: &mut Engine) -> u32 {
    e.tls() + TLS_THREAD_FLAG
}

fn thread_flag(e: &mut Engine) -> bool {
    let address = thread_flag_address(e);
    e.mem.u8(address) != 0
}

fn may_destroy_in_place(e: &mut Engine) -> bool {
    if !thread_flag(e) {
        return true;
    }
    let owner: u32 = e.global(FLAGGED_OBJECT);
    owner != 0 && e.call(0x0042_ce10, &args![owner]).bool()
}

fn array_size(e: &mut Engine, array: u32) -> u32 {
    e.call(ARRAY_SIZE, &args![array]).u32()
}

fn simple_array_size(e: &mut Engine, array: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
}

fn array_pointer_at(e: &mut Engine, array: u32, index: u32) -> u32 {
    let slot = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, array, index)
    );
    e.mem.u32(slot)
}

fn add_pointer(e: &mut Engine, array: u32, add: u32, value: u32) {
    let variable = e.mem.alloc(4);
    e.mem.set_u32(variable, value);
    e.call(add, &args![array, variable]);
    e.mem.free(variable);
}

fn add_ni_pointer(e: &mut Engine, array: u32, add: u32, object: u32) {
    let pointer = e.mem.alloc(4);
    e.call(NI_POINTER_CONSTRUCT, &args![pointer, object]);
    e.call(add, &args![array, pointer]);
    e.call(NI_POINTER_DESTRUCT, &args![pointer]);
    e.mem.free(pointer);
}

fn loader(e: &Engine) -> u32 {
    e.global(MODEL_LOADER)
}

/// The family's functions in this file, by exe address.
pub fn funcs() -> Vec<(u32, engine_core::AbiFn)> {
    vec![
        entry!(0x00418e00, fn_00418e00(Ptr, u32) -> Ptr),
        entry!(0x004b0220, fn_004b0220(Ptr) -> u32),
        entry!(
            0x004dffa0,
            ni_t_array_ni_pointer_bs_temp_effect_remove_all(Ptr<NiTArray>)
        ),
        entry!(0x00867f50, fn_00867f50(u32)),
        entry!(0x00867f70, fn_00867f70() -> bool),
        entry!(0x00867f80, fn_00867f80()),
        entry!(
            0x008681c0,
            fn_008681c0(Ptr<GarbageCollectorGuard>, u32, u32) -> Ptr<GarbageCollectorGuard>
        ),
        entry!(0x00868210, fn_00868210(Ptr<GarbageCollectorGuard>)),
        entry!(0x00868250, fn_00868250(Ptr) -> bool),
        entry!(0x00868270, garbage_collector_remove(u32)),
        entry!(0x00868740, fn_00868740(Ptr)),
        entry!(0x00868770, fn_00868770(u32, u32)),
        entry!(0x00868ce0, fn_00868ce0(Ptr)),
        entry!(0x00869180, fn_00869180(u32) -> bool),
        entry!(0x00869190, fn_00869190(u8)),
        entry!(0x008691b0, fn_008691b0(Ptr) -> bool),
        entry!(0x008691d0, fn_008691d0(Ptr, u32) -> u32),
        entry!(0x00869260, ni_t_array_ni_pointer_ni_av_object_remove_at(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00869420, fn_00869420(u32, u32)),
        entry!(0x008694c0, fn_008694c0(u32, u32)),
    ]
}
