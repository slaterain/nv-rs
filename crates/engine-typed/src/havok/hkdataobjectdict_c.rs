//! `hkDataObjectDict` and the array implementations' accessors: the object dict's member validity,
//! member name and handle, the array a member names, an int array's element store and 64-bit read,
//! the signed-byte bulk set, a real array's element store, the byte and int arrays' deleting
//! destructors and a struct array object's member name. `hkDataObjectDict` is read through
//! [`HkDataObjectDict`]; the array implementations are read at their raw offsets as the
//! translation does.
//!
//! **Threads.** These run on the main thread and on the Havok threads ([`super::HAVOK`] is
//! [`engine_core::typed::Threads::Both`]). **Floats.** The only float is a real array's element,
//! which the exe moves through the x87 with no arithmetic (`FLD`/`FSTP`): [`x87_quiet_bits`] gives
//! the bits it leaves, the same at either thread's precision.

use crate::image;
use engine_core::args;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::Engine;

image! {
    /// `hkDataObjectDict` (Xbox PDB name), 0x1c bytes; the fields read here.
    pub struct HkDataObjectDict / HkDataObjectDictImage: 0x1c {
        0x0 head: [u32; 4],
        /// `hkArray` of 0x10-byte value records: `{name, _, value low, value high}`.
        0x10 members: Ptr,
        0x14 member_count: i32,
        0x18 capacity_and_flags: u32,
    }
}

/// The memory router's allocator (`router + 0x10`), as the translation's `router_allocator`.
fn router_allocator(e: &mut Engine) -> u32 {
    let router = e.call(0x00c8_5750, &args![]).u32();
    e.mem.u32(router.wrapping_add(0x10))
}

/// `hkArray::reserve` growth as the exe inlines it: when the capacity (without its flag bits) is
/// below `wanted`, `hkArrayUtil::_reserve` gets the larger of `wanted` and twice the capacity.
fn array_reserve(e: &mut Engine, array: u32, wanted: i32, element_size: u32) {
    let allocator = router_allocator(e);
    let capacity = (e.mem.u32(array.wrapping_add(8)) & 0x3fff_ffff) as i32;
    if capacity < wanted {
        let new_capacity = capacity.wrapping_add(capacity).max(wanted);
        e.call(
            0x00c9_08c0,
            &args![allocator, array, new_capacity, element_size],
        );
    }
}

/// The inline `hkArray` destructor: size 0, the buffer returned through the router's allocator
/// (slot `0x10`) unless bit 31 of the capacity word says the array does not own it, then data 0
/// and capacity word `0x8000_0000`.
fn array_free(e: &mut Engine, array: u32, element_size: u32) {
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(array.wrapping_add(8));
    e.mem.set_u32(array.wrapping_add(4), 0);
    if capacity & 0x8000_0000 == 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(element_size);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array.wrapping_add(8), 0x8000_0000);
}

/// The tail the deleting destructors of the array implementations share: the element array is
/// freed, the base vtable is put in and, when bit 0 of `flags` is set, the block goes back to the
/// router's allocator (slot `8`) with the 16-bit size kept at `+4`.
fn deleting_tail(e: &mut Engine, this: u32, flags: u8, element_size: u32) {
    array_free(e, this.wrapping_add(0xc), element_size);
    e.mem.set_u32(this, 0x010d_62f4);
    if flags & 1 != 0 {
        let allocator = router_allocator(e);
        let size = u32::from(e.mem.u16(this.wrapping_add(4)));
        e.vcall(allocator, 8, &args![this, size]);
    }
}

// Typed from 00dc9530
/// `hkDataObjectDict::isValid` (Xbox PDB): whether `index` (signed) is below the member count.
pub fn hk_data_object_dict_is_valid(
    e: &mut Engine,
    this: Ptr<HkDataObjectDict>,
    index: i32,
) -> bool {
    index < e.get(this, HkDataObjectDict::member_count)
}

// Typed from 00dc9540
/// `hkDataObjectDict::getMemberName` (Xbox PDB): the name word of the value record `index`
/// (16 bytes each).
pub fn hk_data_object_dict_get_member_name(
    e: &mut Engine,
    this: Ptr<HkDataObjectDict>,
    index: i32,
) -> u32 {
    let records = e.get(this, HkDataObjectDict::members).addr();
    e.mem.u32(records.wrapping_add((index as u32) << 4))
}

// Typed from 00dca290
/// `IntArrayImplementation::setInt` (Xbox PDB): stores `value` as a sign-extended 64-bit value in
/// the element `index`.
pub fn int_array_implementation_set_int(e: &mut Engine, this: u32, index: i32, value: i32) {
    let data = e.mem.u32(this.wrapping_add(0xc));
    let element = data.wrapping_add((index as u32).wrapping_mul(8));
    e.mem.set_i32(element, value);
    e.mem.set_i32(element.wrapping_add(4), value >> 31);
}

// Typed from 00dca2b0
/// `IntArrayImplementation::asInt64` (Xbox PDB): the 8-byte element `index` (`EDX:EAX`).
pub fn int_array_implementation_as_int64(e: &mut Engine, this: u32, index: i32) -> u64 {
    let data = e.mem.u32(this.wrapping_add(0xc));
    let element = data.wrapping_add((index as u32).wrapping_mul(8));
    let low = e.mem.u32(element);
    let high = e.mem.u32(element.wrapping_add(4));
    u64::from(low) | (u64::from(high) << 32)
}

// Typed from 00dca360
/// `IntArrayImplementation::setAll_ov2` (Xbox PDB): sets the array to the `count` bytes at
/// `source` read as signed, sign-extended to 64-bit values.
pub fn int_array_implementation_set_all_ov2(e: &mut Engine, this: u32, source: u32, count: i32) {
    let array = this.wrapping_add(0xc);
    array_reserve(e, array, count, 8);
    e.mem.set_i32(array.wrapping_add(4), count);
    let mut index = 0i32;
    while index < count {
        let byte = e.mem.u8(source.wrapping_add(index as u32));
        let value = i32::from(byte as i8);
        let data = e.mem.u32(array);
        let element = data.wrapping_add((index as u32).wrapping_mul(8));
        e.mem.set_u32(element, value as u32);
        e.mem.set_u32(element.wrapping_add(4), (value >> 31) as u32);
        index += 1;
    }
}

// Typed from 00dca5d0
/// `RealArrayImplementation::setReal` (Xbox PDB): stores the float `value`, through an
/// `FLD`/`FSTP` pair, at `index`.
pub fn real_array_implementation_set_real(e: &mut Engine, this: u32, index: i32, value: f32) {
    let data = e.mem.u32(this.wrapping_add(0xc));
    e.mem.set_u32(
        data.wrapping_add((index as u32).wrapping_mul(4)),
        x87_quiet_bits(value.to_bits()),
    );
}

// Typed from 00dca750
/// `ByteArrayImplementation::_scalar_deleting_destructor_` (Xbox PDB): frees the byte array (one
/// byte per element), puts the base vtable `0x010d_62f4` in and, when bit 0 of `flags` is set,
/// returns the block to the router's allocator (slot `8`) with the 16-bit size kept at `+4`.
/// Returns `this`.
pub fn byte_array_implementation_deleting_destructor(e: &mut Engine, this: u32, flags: u8) -> u32 {
    deleting_tail(e, this, flags, 1);
    this
}

// Typed from 00dca7b0
/// `IntArrayImplementation::_scalar_deleting_destructor_` (Xbox PDB): frees the element array
/// (eight bytes per element), puts the base vtable `0x010d_62f4` in and, when bit 0 of `flags` is
/// set, returns the block to the router's allocator (slot `8`) with the 16-bit size kept at `+4`.
/// Returns `this`.
pub fn int_array_implementation_deleting_destructor(e: &mut Engine, this: u32, flags: u8) -> u32 {
    deleting_tail(e, this, flags, 8);
    this
}

// Typed from 00dcb0d0
/// `hkDataObjectDict::getHandle` (Xbox PDB; the vtable of `StructArrayImplementation::Object`
/// has the same body in slot 4): stores `this` and 0 at `out` and returns `out`.
pub fn hk_data_object_dict_get_handle(e: &mut Engine, this: u32, out: u32) -> u32 {
    e.mem.set_u32(out, this);
    e.mem.set_u32(out.wrapping_add(4), 0);
    out
}

// Typed from 00dcb190
/// `StructArrayImplementation::Object::getMemberName` (Xbox PDB): the name word of the array's
/// record `index`.
pub fn struct_array_object_get_member_name(e: &mut Engine, this: u32, index: i32) -> u32 {
    let array = e.mem.u32(this.wrapping_add(0xc));
    let records = e.mem.u32(array.wrapping_add(0xc));
    e.mem
        .u32(records.wrapping_add((index as u32).wrapping_mul(8)))
}

/// The value slot (`record + 8`) of the record `{info, index}` at `access` names, as the exe
/// computes it after `_writeAccess`: `index * 0x10 + records + 8`.
fn object_dict_value_slot(e: &Engine, this: Ptr<HkDataObjectDict>, access: u32) -> u32 {
    let index = e.mem.u32(access.wrapping_add(4));
    let records = e.get(this, HkDataObjectDict::members).addr();
    (index << 4).wrapping_add(records) + 8
}

// Typed from 00dcbbf0
/// `hkDataObjectDict::asArray` (Xbox PDB): `_readAccess(name)` for an array member (third word
/// `0x10`), then the word at the value slot of the record it names.
pub fn hk_data_object_dict_as_array(e: &mut Engine, this: Ptr<HkDataObjectDict>, name: u32) -> u32 {
    e.with_stack(8, |e, access| {
        e.call(0x00dc_ba40, &args![this, access.addr(), name, 0x10u32]);
        let slot = object_dict_value_slot(e, this, access.addr());
        e.mem.u32(slot)
    })
}
