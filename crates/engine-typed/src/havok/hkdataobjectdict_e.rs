//! The Havok data object dictionary's arrays and accessors: the constructors of the int, real, vector and
//! cstring array implementations, the pointer array's `setObject`, the tuple view's type and
//! clear, the object dictionary's member value, destructor, float assign, `asString` and
//! `asObject`, and the struct array's object `asString`/`asArray` and `swizzleObjectMember`.
//!
//! **Threads.** These are the family's ([`super::HAVOK`], [`Threads::Both`]): the dictionary and
//! its arrays are reached from the main thread and from the Havok step.
//!
//! **Floats.** Only `assign_ov4` moves a float: one `FLD`/`FSTP` pair with no arithmetic, so it
//! quiets a NaN as the x87 does (`engine_core::x87::x87_quiet`) and stores its bits. Everything
//! else is integer and pointer work.

use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet;
use engine_core::{args, Engine};

/// The memory router (`0x00c8_5750`): its field `+0x10` is the allocator freed through.
const MEMORY_ROUTER: u32 = 0x00c8_5750;

/// The allocator of the memory router (`router + 0x10`).
fn router_allocator(e: &mut Engine) -> u32 {
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    e.mem.u32(router.wrapping_add(0x10))
}

/// The inline `hkArray` destructor, as the translation has it: size 0, the buffer returned through
/// the router's allocator (slot `0x10`) unless bit 31 of the capacity word says the array does not
/// own it, then data 0 and capacity word `0x8000_0000`.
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

/// Drops one reference of the counted object at `object` (field `+8`) and runs its deleting
/// destructor (slot `0`, argument `1`) when the count reaches zero.
fn release_object(e: &mut Engine, object: u32) {
    let count = e.mem.u32(object.wrapping_add(8)).wrapping_sub(1);
    e.mem.set_u32(object.wrapping_add(8), count);
    if count == 0 {
        e.vcall(object, 0, &args![1u32]);
    }
}

/// [`release_object`] for a pointer that may be null.
fn release_object_if_set(e: &mut Engine, object: u32) {
    if object != 0 {
        release_object(e, object);
    }
}

/// `INC [object+8]`.
fn add_object_reference(e: &mut Engine, object: u32) {
    let count = e.mem.u32(object.wrapping_add(8)).wrapping_add(1);
    e.mem.set_u32(object.wrapping_add(8), count);
}

/// The value slot (`record + 8`) of the record `{info, index}` at `access` names:
/// `index * 0x10 + records + 8`.
fn object_dict_value_slot(e: &Engine, this: u32, access: u32) -> u32 {
    let index = e.mem.u32(access.wrapping_add(4));
    let records = e.mem.u32(this.wrapping_add(0x10));
    (index << 4).wrapping_add(records) + 8
}

/// The array implementation behind a tuple view (`view.tuples.elements`).
fn view_elements(e: &Engine, this: u32) -> u32 {
    let tuples = e.mem.u32(this.wrapping_add(0xc));
    e.mem.u32(tuples.wrapping_add(0x20))
}

/// The array implementation of the record named `name` in a struct array object, and the
/// object's index: what the object's accessors forward to.
fn struct_object_target(e: &mut Engine, this: u32, name: u32) -> (u32, u32) {
    let array = e.mem.u32(this.wrapping_add(0xc));
    let found = e.call(0x00dc_b2b0, &args![array, name]).i32();
    let array = e.mem.u32(this.wrapping_add(0xc));
    let records = e.mem.u32(array.wrapping_add(0xc));
    let implementation = e
        .mem
        .u32(records.wrapping_add((found as u32).wrapping_mul(8)) + 4);
    let object_index = e.mem.u32(this.wrapping_add(0x10));
    (implementation, object_index)
}

// Typed from 00dc6fc0
/// `ArrayOfTuplesImplementation::View::getType`: the type of the owning array of tuples (slot `4`
/// of the object at `this + 0xc`) with the array bit `0x20` toggled.
pub fn array_of_tuples_view_get_type(e: &mut Engine, this: Ptr) -> u32 {
    let tuples = e.mem.u32(this.addr().wrapping_add(0xc));
    e.vcall(tuples, 4, &args![]).u32() ^ 0x20
}

// Typed from 00dc6fd0
/// `ArrayOfTuplesImplementation::View::clear`: tail-calls slot `8` of the element array.
pub fn array_of_tuples_view_clear(e: &mut Engine, this: Ptr) {
    let elements = view_elements(e, this.addr());
    e.vcall(elements, 8, &args![]);
}

// Typed from 00dc9550
/// `hkDataObjectDict::getMemberValue`: stores `this` and the name word of the value record
/// `index` at `out` and `out + 4`. `EAX` still holds `out` on return.
pub fn hk_data_object_dict_get_member_value(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    index: i32,
) -> u32 {
    e.mem.set_u32(out, this.addr());
    let records = e.mem.u32(this.addr().wrapping_add(0x10));
    let name = e.mem.u32(records.wrapping_add((index as u32) << 4));
    e.mem.set_u32(out + 4, name);
    out
}

// Typed from 00dc96a0
/// `hkDataObjectDict::~hkDataObjectDict`: sets the vtable to `0x010d_6ee4`, runs `selfDestruct`,
/// frees the value-record array (16 bytes per element, unless the array does not own its buffer),
/// and drops one reference of the class (its deleting destructor runs at zero). The class pointer
/// is cleared and the vtable becomes `0x010d_62f4`.
pub fn hk_data_object_dict_destruct(e: &mut Engine, this: Ptr) {
    let address = this.addr();
    e.mem.set_u32(address, 0x010d_6ee4);
    e.call(0x00dc_90a0, &args![this]);
    array_free(e, address.wrapping_add(0x10), 0x10);
    let class = e.mem.u32(address.wrapping_add(0xc));
    release_object_if_set(e, class);
    e.mem.set_u32(address.wrapping_add(0xc), 0);
    e.mem.set_u32(address, 0x010d_62f4);
}

// Typed from 00dc98d0
/// `hkDataObjectDict::assign_ov4`: stores the float `value` (through an `FLD`/`FSTP` pair) as the
/// value of the member `name`.
pub fn hk_data_object_dict_assign_ov4(e: &mut Engine, this: Ptr, name: u32, value: f32) {
    e.with_stack(8, |e, access| {
        e.call(0x00dc_9710, &args![this, access.addr(), name, 3u32]);
        let slot = object_dict_value_slot(e, this.addr(), access.addr());
        e.mem.set_u32(slot, x87_quiet(value).to_bits());
    });
}

// Typed from 00dc9a50
/// Constructor of `VecArrayImplementation`: `+6` 0, reference count `+8` 0, vtable
/// `0x010d_6f4c`, an empty element array (`+0xc` data 0, `+0x10` size 0, `+0x14` capacity word
/// `0x8000_0000`) and the stride `stride` at `+0x18`. Returns `this`.
pub fn vec_array_implementation_construct(e: &mut Engine, this: u32, stride: i32) -> u32 {
    e.mem.set_u16(this + 6, 0);
    e.mem.set_u32(this + 8, 0);
    e.mem.set_u32(this, 0x010d_6f4c);
    e.mem.set_u32(this + 0xc, 0);
    e.mem.set_u32(this + 0x10, 0);
    e.mem.set_u32(this + 0x14, 0x8000_0000);
    e.mem.set_i32(this + 0x18, stride);
    this
}

// Typed from 00dca090
/// `PointerArrayImplementation::setObject`: the new object gains a reference (when not null), the
/// old element loses one (its deleting destructor runs at zero) and the element `index` becomes
/// the new object.
pub fn pointer_array_implementation_set_object(e: &mut Engine, this: u32, index: i32, object: u32) {
    if object != 0 {
        add_object_reference(e, object);
    }
    let data = e.mem.u32(this.wrapping_add(0xc));
    let old = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
    release_object_if_set(e, old);
    let data = e.mem.u32(this.wrapping_add(0xc));
    e.mem
        .set_u32(data.wrapping_add((index as u32).wrapping_mul(4)), object);
}

// Typed from 00dca260
/// Constructor of `IntArrayImplementation`: `+6` 0, reference count `+8` 0, an empty element
/// array (`+0xc` data 0, `+0x10` size 0, `+0x14` capacity word `0x8000_0000`) and the vtable
/// `0x010d_7114`. Returns `this`.
pub fn int_array_implementation_construct(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u16(this + 6, 0);
    e.mem.set_u32(this + 8, 0);
    e.mem.set_u32(this + 0xc, 0);
    e.mem.set_u32(this + 0x10, 0);
    e.mem.set_u32(this + 0x14, 0x8000_0000);
    e.mem.set_u32(this, 0x010d_7114);
    this
}

// Typed from 00dca5a0
/// Constructor of `RealArrayImplementation`: `+6` 0, reference count `+8` 0, an empty element
/// array (`+0xc` data 0, `+0x10` size 0, `+0x14` capacity word `0x8000_0000`) and the vtable
/// `0x010d_71ac`. Returns `this`.
pub fn real_array_implementation_construct(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u16(this + 6, 0);
    e.mem.set_u32(this + 8, 0);
    e.mem.set_u32(this + 0xc, 0);
    e.mem.set_u32(this + 0x10, 0);
    e.mem.set_u32(this + 0x14, 0x8000_0000);
    e.mem.set_u32(this, 0x010d_71ac);
    this
}

// Typed from 00dca650
/// Constructor of `CstringArrayImplementation`: `+6` 0, reference count `+8` 0, an empty element
/// array (`+0xc` data 0, `+0x10` size 0, `+0x14` capacity word `0x8000_0000`) and the vtable
/// `0x010d_7244`. Returns `this`.
pub fn cstring_array_implementation_construct(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u16(this + 6, 0);
    e.mem.set_u32(this + 8, 0);
    e.mem.set_u32(this + 0xc, 0);
    e.mem.set_u32(this + 0x10, 0);
    e.mem.set_u32(this + 0x14, 0x8000_0000);
    e.mem.set_u32(this, 0x010d_7244);
    this
}

// Typed from 00dcb370
/// `StructArrayImplementation::Object::asString`: tail-calls slot `0x28` (`asString`) of the
/// array of the record named `name` with the object's index.
pub fn struct_array_object_as_string(e: &mut Engine, this: u32, name: u32) -> u32 {
    let (implementation, object_index) = struct_object_target(e, this, name);
    e.vcall(implementation, 0x28, &args![object_index]).u32()
}

// Typed from 00dcb3a0
/// `StructArrayImplementation::Object::asArray`: tail-calls slot `0x58` (`asArray`) of the array
/// of the record named `name` with the object's index.
pub fn struct_array_object_as_array(e: &mut Engine, this: u32, name: u32) -> u32 {
    let (implementation, object_index) = struct_object_target(e, this, name);
    e.vcall(implementation, 0x58, &args![object_index]).u32()
}

// Typed from 00dcb490
/// `StructArrayImplementation::swizzleObjectMember`: the word at `+4` of the 8-byte record
/// `index` that `_find(name)` gives, read from `this + 0xc` (the record array's data pointer) the
/// way the exe indexes it.
pub fn struct_array_implementation_swizzle_object_member(
    e: &mut Engine,
    this: u32,
    name: u32,
) -> u32 {
    let found = e.call(0x00dc_b2b0, &args![this, name]).i32();
    let records = e.mem.u32(this.wrapping_add(0xc));
    e.mem
        .u32(records.wrapping_add((found as u32).wrapping_mul(8)) + 4)
}

// Typed from 00dcbc20
/// `hkDataObjectDict::asString`: `_readAccess(name)` for a string member (third word `0xa`),
/// then the word at the value slot of the record it names.
pub fn hk_data_object_dict_as_string(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    e.with_stack(8, |e, access| {
        e.call(0x00dc_ba40, &args![this, access.addr(), name, 0xau32]);
        let slot = object_dict_value_slot(e, this.addr(), access.addr());
        e.mem.u32(slot)
    })
}

// Typed from 00dcbca0
/// `hkDataObjectDict::asObject`: `_readAccess(name)` for an object member (third word 8), then
/// the word at the value slot of the record it names.
pub fn hk_data_object_dict_as_object(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    e.with_stack(8, |e, access| {
        e.call(0x00dc_ba40, &args![this, access.addr(), name, 8u32]);
        let slot = object_dict_value_slot(e, this.addr(), access.addr());
        e.mem.u32(slot)
    })
}
