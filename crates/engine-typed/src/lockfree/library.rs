//! The helpers the linker placed among the family's code (`0044ccd0` to `0044f440`) that aren't the
//! maps' or the queues' own: Visual Studio 2008's checked character and element copies, the array
//! allocation that throws `bad_alloc` and that exception's members, a counter of 64-bit keyed items,
//! a stream's write, and the float INI setting's constructor. The maps' and queues' code and
//! many others call them by address.

use super::FAMILY;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine, Ptr};

/// `_Char_traits_cat` / `_Iter_cat` (`cdecl`): the secure-traits tag, a byte of its own frame that
/// nothing sets.
const TRAITS_CATEGORY: u32 = 0x0065_e750;

// Typed from 0044ccd0
/// `_Traits_helper::copy_s<char_traits<char>>(dest, destsize, src, count)` (`cdecl`): the traits tag
/// (`0065e750`, nothing pushed) handed with the four words to the tagged copy (`0044e420`).
pub fn traits_copy_s(
    e: &mut Engine,
    destination: u32,
    destination_size: u32,
    source: u32,
    count: u32,
) -> u32 {
    // Nothing is pushed: 0065e750 reads this frame's leftover words, given as zeros, as the
    // translation gives them.
    let tag = e.call(TRAITS_CATEGORY, &[0, 0, 0]).u8();
    typed_call!(
        FAMILY,
        0x0044_e420,
        copy_s_tagged(
            e,
            destination,
            destination_size,
            source,
            count,
            u32::from(tag)
        )
    )
}

// Typed from 0044d580
/// `_Traits_helper::move_s<char_traits<char>>(dest, destsize, src, count)` (`cdecl`): as
/// [`traits_copy_s`], forwarding to the tagged move (`0044e460`). `ecx` is the register the
/// function was entered with: `0065e750` answers the top byte of the word this frame pushes from it.
pub fn traits_move_s(
    e: &mut Engine,
    ecx: u32,
    destination: u32,
    destination_size: u32,
    source: u32,
    count: u32,
) -> u32 {
    let tag = e.call(TRAITS_CATEGORY, &args![ecx, ecx, 0u32]).u8();
    typed_call!(
        FAMILY,
        0x0044_e460,
        move_s_tagged(
            e,
            destination,
            destination_size,
            source,
            count,
            u32::from(tag)
        )
    )
}

/// `_Ptr_cat` (`cdecl(&tag, &first, &dest)`, answers the tag's address) and `_Unchecked`
/// (`cdecl(&iterator)`, answers the iterator).
const POINTER_CATEGORY: u32 = 0x0065_fd70;
/// The frame of [`copy_range`]: its local word at `EBP-4`, then the three argument slots.
const COPY_FRAME: u32 = 0x10;
const ARGUMENTS: u32 = 4;
/// The bytes of the local word: the zero tag at `EBP-1`, the iterator category at `EBP-2`, the
/// pointer category's tag at `EBP-3`.
const ZERO_TAG: u32 = 3;
const CATEGORY_BYTE: u32 = 2;
const POINTER_TAG: u32 = 1;

// Typed from 0044d600
/// `stdext::unchecked_copy` of 4-byte elements (`cdecl(first, last, dest)`): the iterator category
/// (`0065e750` with the addresses of `first` and `dest`), the pointer category (`0065fd70`), both
/// iterators unchecked (`0065fe40`, `last` first), then the copy (`0044e4a0`) with the two category
/// bytes and a zero one. The callees take the addresses of the argument slots, which live in this
/// frame.
pub fn copy_range(e: &mut Engine, first: u32, last: u32, destination: u32) -> u32 {
    e.with_stack(COPY_FRAME, |e, frame| {
        let locals = frame.addr();
        let slots = locals + ARGUMENTS;
        let (first_slot, last_slot, destination_slot) = (slots, slots + 4, slots + 8);
        e.mem.set_u32(first_slot, first);
        e.mem.set_u32(last_slot, last);
        e.mem.set_u32(destination_slot, destination);
        e.mem.set_u8(locals + ZERO_TAG, 0);
        let category = e
            .call(TRAITS_CATEGORY, &args![first_slot, destination_slot])
            .u8();
        e.mem.set_u8(locals + CATEGORY_BYTE, category);
        let zero = u32::from(e.mem.u8(locals + ZERO_TAG));
        let category = u32::from(e.mem.u8(locals + CATEGORY_BYTE));
        let tag = e
            .call(
                POINTER_CATEGORY,
                &args![locals + POINTER_TAG, first_slot, destination_slot],
            )
            .u32();
        let pointer_category = u32::from(e.mem.u8(tag));
        let destination = e.mem.u32(destination_slot);
        let last = typed_call!(
            crate::facegen::FAMILY,
            0x0065_fe40,
            crate::facegen::vectors::unwrap(e, last_slot)
        );
        let first = typed_call!(
            crate::facegen::FAMILY,
            0x0065_fe40,
            crate::facegen::vectors::unwrap(e, first_slot)
        );
        typed_call!(
            FAMILY,
            0x0044_e4a0,
            move_elements(
                e,
                first,
                last,
                destination,
                pointer_category,
                category,
                zero
            )
        )
    })
}

/// The size of the elements [`allocate_words`] allocates.
const WORD_SIZE: u32 = 4;
/// `operator new` (`cdecl(size)`).
const OPERATOR_NEW: u32 = super::OPERATOR_NEW;
/// `bad_alloc`'s size, its throw information and `__CxxThrowException@8` (`stdcall(object, info)`).
const BAD_ALLOC_SIZE: u32 = 0xc;
const BAD_ALLOC_THROW_INFO: u32 = 0x0114_0ef8;
const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;

// Typed from 0044d670
/// `allocator<T>::allocate` for a 4-byte `T` (`cdecl(count)`): 0 bytes for none; a `bad_alloc`
/// thrown (`0044d6c0` with no message, `00ec7894`) when `count` words don't fit in 32 bits; otherwise
/// `operator new(count * 4)`.
pub fn allocate_words(e: &mut Engine, count: u32) -> u32 {
    if count != 0 && u32::MAX / count < WORD_SIZE {
        e.with_stack(BAD_ALLOC_SIZE, |e, exception| {
            let _: Ptr = typed_call!(FAMILY, 0x0044_d6c0, bad_alloc_construct(e, exception, 0));
            e.call(CXX_THROW_EXCEPTION, &args![exception, BAD_ALLOC_THROW_INFO]);
        });
    }
    e.call(OPERATOR_NEW, &args![count.wrapping_mul(WORD_SIZE)])
        .u32()
}

/// `bad_alloc`'s vtable (by the throw information `0044d670` throws it with).
const BAD_ALLOC_VTABLE: u32 = 0x0101_76f8;

// Typed from 0044d6c0
/// `bad_alloc::bad_alloc(const char *)` (`thiscall(message)`, answers `this`): the exception made
/// from the address of the `message` argument's slot, then the vtable.
pub fn bad_alloc_construct(e: &mut Engine, this: Ptr, message: u32) -> Ptr {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), message);
        let _: u32 = typed_call!(
            crate::crt::FAMILY,
            0x00ec_78f1,
            crate::crt::misc4::exception_from_text(e, this.addr(), slot.addr())
        );
    });
    e.mem.set_u32(this.addr(), BAD_ALLOC_VTABLE);
    this
}

// Typed from 0044d6f0
/// `bad_alloc::~bad_alloc` (`thiscall`): the vtable, then the exception's destructor.
pub fn bad_alloc_destroy(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), BAD_ALLOC_VTABLE);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_79a1,
        crate::crt::misc2::exception_destructor(e, this.addr())
    );
}

// Typed from 0044d710
/// `bad_alloc`'s deleting destructor (`thiscall(flags)`, answers `this`): [`bad_alloc_destroy`],
/// then the object freed when bit 0 of `flags` is set.
pub fn bad_alloc_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0044_d6f0, bad_alloc_destroy(e, this));
    if flags & 1 != 0 {
        e.call(super::OPERATOR_DELETE, &args![this]);
    }
    this
}

/// The counter's virtual index of a key (`thiscall(key low, key high)`) and whether it counts it
/// (`thiscall(key low, key high)`, a byte).
const INDEX_SLOT: u32 = 0x24;
const COUNTS_SLOT: u32 = 0x14;
/// The counter's per-index counts and its total.
const COUNTS: u32 = 0x54;
const TOTAL: u32 = 0x58;
/// An item's 64-bit key.
const ITEM_KEY: u32 = 0x10;

/// The low and high words of a 64-bit key, as the exe pushes it.
fn key_words(key: u64) -> [u32; 2] {
    let bytes = key.to_le_bytes();
    [
        u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
        u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]),
    ]
}

// Typed from 0044e050
/// Takes an item off a counter (`thiscall(item)`, a byte): the item's key (`0044e0d0`) gives an
/// index (slot +0x24); when the counter counts the key (slot +0x14), the index's count (+0x54) and
/// the total (+0x58) are decremented (`004019a0`) and the answer is true.
pub fn uncount_item(e: &mut Engine, this: Ptr, item: Ptr) -> bool {
    let [low, high] = key_words(typed_call!(FAMILY, 0x0044_e0d0, item_key(e, item)));
    let index = e.vcall(this.addr(), INDEX_SLOT, &args![low, high]).u32();
    let [low, high] = key_words(typed_call!(FAMILY, 0x0044_e0d0, item_key(e, item)));
    if !e.vcall(this.addr(), COUNTS_SLOT, &args![low, high]).bool() {
        return false;
    }
    let counts = e.mem.u32(this.addr() + COUNTS);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_19a0,
        crate::dispatch::refs::decrement(e, Ptr::new(counts.wrapping_add(index.wrapping_mul(4))))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_19a0,
        crate::dispatch::refs::decrement(e, Ptr::new(this.addr() + TOTAL))
    );
    true
}

// Typed from 0044e0d0
/// An item's 64-bit key at +0x10 (`thiscall`, answered in `EDX:EAX`).
pub fn item_key(e: &mut Engine, this: Ptr) -> u64 {
    let low = u64::from(e.mem.u32(this.addr() + ITEM_KEY));
    let high = u64::from(e.mem.u32(this.addr() + ITEM_KEY + 4));
    low | high << 32
}

/// The element size [`write_words`] hands the stream, and the element count it says.
const ITEM_SIZE: u32 = 4;
const ITEM_COUNT: u32 = 1;

// Typed from 0044e0f0
/// Writes `count` 4-byte items (`cdecl(stream, data, count)`) through the stream (`0044e120`) as one
/// item of `4 * count` bytes, the item size handed by the address of a local.
pub fn write_words(e: &mut Engine, stream: Ptr, data: u32, count: u32) -> u32 {
    e.with_stack(4, |e, item_size| {
        e.mem.set_u32(item_size.addr(), ITEM_SIZE);
        let bytes = e.mem.u32(item_size.addr()).wrapping_mul(count);
        typed_call!(
            FAMILY,
            0x0044_e120,
            stream_write(e, stream, data, bytes, item_size.addr(), ITEM_COUNT)
        )
    })
}

/// The stream's write function and its position.
const STREAM_WRITE: u32 = 0xc;
const STREAM_POSITION: u32 = 4;

// Typed from 0044e120
/// A stream's write (`thiscall`, four words): its write function at +0xc (`cdecl`, the stream and
/// the four words), whose answer is added to the position at +4 and answered.
pub fn stream_write(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) -> u32 {
    let write = e.mem.u32(this.addr() + STREAM_WRITE);
    let done = e
        .call(write, &args![this, first, second, third, fourth])
        .u32();
    let position = e.mem.u32(this.addr() + STREAM_POSITION).wrapping_add(done);
    e.mem.set_u32(this.addr() + STREAM_POSITION, position);
    done
}

/// `memmove_s` (`cdecl(dest, destsize, src, count)`).
const MEMMOVE_S: u32 = 0x00ec_7ce3;

// Typed from 0044e420
/// `_Traits_helper::copy_s` with the secure tag (`cdecl`, five words, the tag unread):
/// `char_traits::_Copy_s` (`0044e440`).
pub fn copy_s_tagged(
    e: &mut Engine,
    destination: u32,
    destination_size: u32,
    source: u32,
    count: u32,
    _tag: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x0044_e440,
        copy_s(e, destination, destination_size, source, count)
    )
}

// Typed from 0044e440
/// `char_traits::_Copy_s` (`cdecl`): `memcpy_s`, answering `dest`.
pub fn copy_s(
    e: &mut Engine,
    destination: u32,
    destination_size: u32,
    source: u32,
    count: u32,
) -> u32 {
    let _: u32 = typed_call!(
        crate::crt::FAMILY,
        0x00ec_7c66,
        crate::crt::mem::memcpy_s(
            e,
            Ptr::new(destination),
            destination_size,
            Ptr::new(source),
            count
        )
    );
    destination
}

// Typed from 0044e460
/// `_Traits_helper::move_s` with the secure tag (`cdecl`, five words, the tag unread):
/// `char_traits::_Move_s` (`0044e480`).
pub fn move_s_tagged(
    e: &mut Engine,
    destination: u32,
    destination_size: u32,
    source: u32,
    count: u32,
    _tag: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x0044_e480,
        move_s(e, destination, destination_size, source, count)
    )
}

// Typed from 0044e480
/// `char_traits::_Move_s` (`cdecl`): `memmove_s`, answering `dest`.
pub fn move_s(
    e: &mut Engine,
    destination: u32,
    destination_size: u32,
    source: u32,
    count: u32,
) -> u32 {
    e.call(
        MEMMOVE_S,
        &args![destination, destination_size, source, count],
    );
    destination
}

// Typed from 0044e4a0
/// The scalar-pointer copy of 4-byte elements (`cdecl(first, last, dest, three tag bytes)`, the tags
/// unread): `memmove_s` of `last - first` bytes, rounded down to whole elements by an arithmetic
/// shift, when that is more than none; answers the end of the copy either way.
pub fn move_elements(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _pointer_category: u32,
    _category: u32,
    _zero: u32,
) -> u32 {
    let count = i32::from_ne_bytes(last.wrapping_sub(first).to_ne_bytes()) >> 2;
    let bytes = u32::from_ne_bytes(count.to_ne_bytes()) << 2;
    let end = destination.wrapping_add(bytes);
    if count > 0 {
        e.call(MEMMOVE_S, &args![destination, bytes, first, bytes]);
    }
    end
}

/// The `Setting` base constructor for a float (`thiscall(name, value)`), the INI setting vtable,
/// the INI settings' collection (made on first use) and its virtual add (`thiscall(setting)`).
const SETTING_CONSTRUCT_FLOAT: u32 = 0x0040_e130;
const INI_SETTING_VTABLE: u32 = 0x0101_7720;
const INI_SETTINGS: u32 = 0x0044_f560;
const COLLECTION_ADD_SLOT: u32 = 4;

// Typed from 0044f440
/// A float INI setting's constructor (`thiscall(name, value)`, answers `this`): the base constructor
/// with the name and the value, the INI setting vtable, then the setting added to the INI settings'
/// collection (`0044f560`, its slot +4).
pub fn construct_float_ini_setting(e: &mut Engine, this: Ptr, name: u32, value: u32) -> Ptr {
    // The value goes on through `FLD dword` / `FSTP dword`: the same float at any precision, a
    // signalling NaN quieted.
    e.call(
        SETTING_CONSTRUCT_FLOAT,
        &args![this, name, x87_quiet_bits(value)],
    );
    e.mem.set_u32(this.addr(), INI_SETTING_VTABLE);
    let collection = e.call(INI_SETTINGS, &[]).u32();
    e.vcall(collection, COLLECTION_ADD_SLOT, &args![this]);
    this
}
