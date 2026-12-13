//! `BSMain/bsfurnituremarker.obj` (Xbox PDB source unit), subsystem `BSMain`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! x87 note: `FurnitureMark::SetHeading` computes in extended precision and
//! stores `float` results. The translation computes in `f64` and rounds to
//! `f32` at each store; the product it truncates (a `float` times 1000) is
//! exact in `f64`.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

/// `00a7b3b0` (named `NiExtraData::LinkObject` in the engine map): the base body the
/// wrapper forwards to; `thiscall`, `this` plus one stack word (`RET 4`).
const LINK_OBJECT_BASE: u32 = 0x00a7_b3b0;

// Typed from 00c54130
/// Unnamed in the engine map: the `BSFurnitureMarker` vtable word 010c2ae4, right after
/// `BSFurnitureMarker::LoadBinary` (010c2ae0). Forwards `this` and the stream to `00a7b3b0`
/// (`NiExtraData::LinkObject`). Returns nothing: Xbox PDB
/// `?LinkObject@NiObject@@UAAXAAVNiStream@@@Z` is void; `stream` is the `NiStream` reference
/// as an address. Parameter count from the `RET 4` of both bodies.
pub fn fn_00c54130(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(LINK_OBJECT_BASE, &args![this, stream]);
}

/// `00a7b290` (named `NiExtraData::RegisterStreamables` in the engine map): the base body
/// the wrapper forwards to; `thiscall`, `this` plus one stack word (`RET 4`).
const REGISTER_STREAMABLES_BASE: u32 = 0x00a7_b290;

// Typed from 00c54150
/// `BSFurnitureMarker::RegisterStreamables` (engine map vtable name, vtable word 010c2ae8):
/// forwards `this` and the stream to `00a7b290` (`NiExtraData::RegisterStreamables`). Returns
/// the `bool` in `AL`: Xbox PDB `?RegisterStreamables@NiObject@@UAA_NAAVNiStream@@@Z` returns
/// `_N`; `stream` is the `NiStream` reference as an address. Parameter count from the `RET 4`
/// of both bodies.
pub fn bs_furniture_marker_register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> u8 {
    e.call(REGISTER_STREAMABLES_BASE, &args![this, stream]).u8()
}

/// The full circle in radians (`float`, `012031cc`): the range the heading
/// is wrapped into.
const FULL_CIRCLE: u32 = 0x0120_31cc;
/// `0.0` (`double`).
const ZERO: u32 = 0x0101_2060;
/// `1000.0` (`double`): the scale of the stored heading.
const HEADING_SCALE: u32 = 0x0101_7b70;

crate::image! {
    /// `FurnitureMark` (Xbox PDB), 0x10 bytes.
    pub struct FurnitureMark / FurnitureMarkImage: 0x10 {
0x0 reserved_0: [u8; 12],
0x0c sHeading: u16,
0x0e cNumber: u8,
0xf reserved_f: [u8; 1],
}
}

#[allow(clippy::cast_possible_truncation)]
fn low_word(value: u32) -> u16 {
    value as u16
}
fn low_signed(value: i32) -> u16 {
    let [a, b, _, _] = value.to_le_bytes();
    u16::from_le_bytes([a, b])
}

// Typed from 00c54550
/// `FurnitureMark::SetHeading` (Xbox PDB): wraps `heading` into the range
/// from 0 up to the full circle (adds the circle while the heading is below
/// `0.0`, subtracts it while the circle is not above the heading; a NaN stays
/// as it is), and stores the heading times 1000, truncated, as the low 16
/// bits at `+0xc`.
pub fn furniture_mark_set_heading(e: &mut Engine, this: Ptr<FurnitureMark>, heading: f32) {
    let circle: f32 = e.global(FULL_CIRCLE);
    let zero: f64 = e.global(ZERO);
    let mut heading = heading;
    while (heading as f64) < zero {
        heading += circle;
    }
    while (circle as f64) <= heading as f64 {
        heading -= circle;
    }
    let scale: f64 = e.global(HEADING_SCALE);
    let scaled = engine_core::x87::fistp_chop(heading as f64 * scale);
    e.set(this, FurnitureMark::sHeading, low_signed(scaled));
}

// Typed from 00c54d60
/// Answers the constant address 012031c4 without reading the receiver. The map names this body `BSFurnitureMarker::GetRTTI`; it takes only `this` (plain `RET`).
pub fn fn_00c54d60(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_31c4
}

/// `BSFurnitureMarker` vtable (RTTI).
const VTABLE_FURNITURE_MARKER: u32 = 0x010c_2a94;
/// `NiTObjectArray<FurnitureMark>` vtable (RTTI), the marker's array at +0xc.
const VTABLE_OBJECT_ARRAY: u32 = 0x010c_2a8c;
/// `NiTArray<FurnitureMark, NiTNewInterface<FurnitureMark>>` vtable (RTTI).
const VTABLE_TARRAY: u32 = 0x010c_2b2c;
/// The `NiExtraData` default constructor (`00a7b2e0`, thiscall).
const EXTRA_DATA_DEFAULT_CONSTRUCTOR: u32 = 0x00a7_b2e0;
/// The `NiExtraData` destructor body (`00a7b300`, thiscall).
const EXTRA_DATA_DESTRUCTOR: u32 = 0x00a7_b300;
/// `NiExtraData::LoadBinary` (`00a7b4a0`, engine map; thiscall, `RET 4`: the stream).
const EXTRA_DATA_LOAD_BINARY: u32 = 0x00a7_b4a0;
/// `00a59be0` (named `NiColor::LoadBinary` in the engine map; thiscall on three floats,
/// `RET 4`: the stream).
const THREE_FLOATS_LOAD_BINARY: u32 = 0x00a5_9be0;
/// `00a26df0` (cdecl: the stream, the address of a 32-bit count to read).
const LOAD_COUNT: u32 = 0x00a2_6df0;
/// `00a30370` (cdecl: the stream, the address of a 16-bit value to read).
const LOAD_SHORT: u32 = 0x00a3_0370;
/// `NiStreamLoadBinary<unsigned char>` (`00a643b0`, engine map; cdecl: the stream, the
/// address of the byte).
const LOAD_BYTE: u32 = 0x00a6_43b0;
/// The name setter `00a5b950` (unit `NiMain/niobjectnet`; thiscall, `RET 4`).
const SET_NAME: u32 = 0x00a5_b950;
/// The word whose address the factory passes to `00a5b950`.
const CREATED_NAME: u32 = 0x011f_49e0;
/// `NiNew` allocation (`00aa13e0`, cdecl: size).
const NI_NEW: u32 = 0x00aa_13e0;
/// `NiDelete` of a sized block (`00aa1460`, cdecl: the block, its size).
const NI_DELETE: u32 = 0x00aa_1460;
/// `NiObjectNET::GetExtraData` (`00a5bdd0`, engine map; thiscall, `RET 4`: the name).
const GET_EXTRA_DATA: u32 = 0x00a5_bdd0;
/// `BSFurnitureMarker::ms_RTTI` (the address `00c54d60` returns).
const FURNITURE_MARKER_RTTI: u32 = 0x0120_31c4;
/// The global holding `BSFurnitureMarker`'s extra-data name (an allocated `NiFixedString`).
const FURNITURE_MARKER_NAME: u32 = 0x0120_31c0;
/// `"FRN"`.
const FURNITURE_MARKER_NAME_TEXT: u32 = 0x010c_2b5c;
/// `NiTArray<FurnitureMark>::SetAt`'s function-local `static FurnitureMark` (the empty
/// element) and its initialization guard (bit 0).
const EMPTY_MARK: u32 = 0x0120_31d0;
const EMPTY_MARK_GUARD: u32 = 0x0120_31e0;
/// The `MemoryManager` singleton.
const MEMORY_MANAGER: u32 = 0x011f_6238;
/// `MemoryManager` allocation (`00aa3e40`, thiscall on the singleton: size).
const ALLOCATE: u32 = 0x00aa_3e40;
/// `MemoryManager` deallocation (`00aa4060`, thiscall on the singleton: the block).
const DEALLOCATE: u32 = 0x00aa_4060;
/// The `NiFixedString` maker (`00a5b690`, cdecl: the text; returns the handle).
const FIXED_STRING_CREATE: u32 = 0x00a5_b690;
/// The empty `NiFixedString` handle.
const FIXED_STRING_EMPTY: u32 = 0x0109_b220;
/// `InterlockedDecrement` import slot (`kernel32`, stdcall: address of the count).
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

/// Copies the 16 bytes of a `FurnitureMark` as four words.
fn copy_mark(e: &mut Engine, to: u32, from: u32) {
    for i in 0..4u32 {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}

/// A `FurnitureMark` temporary on the stack as its default constructor leaves it: heading
/// and number 0, the offset (and the padding byte) whatever the stack slot holds.
fn default_mark(e: &mut Engine, mark: u32) {
    e.mem.set_u16(mark + 0xc, 0);
    e.mem.set_u8(mark + 0xe, 0);
}

// Typed from 00c54cc0
/// `FurnitureMark::operator==` (engine map): the three offset floats compare equal
/// (`FUCOMPP`, parity tested: an unordered pair is not equal), then the numbers (+0xe) and
/// headings (+0xc) are the same.
pub fn furniture_mark_operator_eq(e: &mut Engine, this: Ptr<FurnitureMark>, other: Ptr) -> bool {
    let (a, b) = (this.addr(), other.addr());
    for i in 0..3u32 {
        let left = f32::from_bits(e.mem.u32(a + 4 * i));
        let right = f32::from_bits(e.mem.u32(b + 4 * i));
        if left != right {
            return false;
        }
    }
    e.mem.u8(a + 0xe) == e.mem.u8(b + 0xe) && e.mem.u16(a + 0xc) == e.mem.u16(b + 0xc)
}

// Typed from 00c54bc0
/// The `NiTNewInterface<FurnitureMark>` allocation of `count` marks: `count * 16` bytes
/// (`0xffffffff` when that overflows) from the memory manager, each mark's heading set to 0
/// and number to 0xff (the loop counts down while the count stays non-negative as a signed
/// number). Returns the block, or 0.
pub fn fn_00c54bc0(e: &mut Engine, count: u32) -> u32 {
    let bytes = count.saturating_mul(0x10);
    let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, bytes]).u32();
    if block == 0 {
        return 0;
    }
    let mut left = count as i32;
    let mut mark = block;
    loop {
        left = left.wrapping_sub(1);
        if left < 0 {
            break;
        }
        e.mem.set_u16(mark + 0xc, 0);
        e.mem.set_u8(mark + 0xe, 0xff);
        mark = mark.wrapping_add(0x10);
    }
    block
}

// Typed from 00c54c50
/// `NiTArray<FurnitureMark, NiTNewInterface<..>>` constructor (class by the vtable's RTTI):
/// `m_usMaxSize` = `max_size`, `m_usGrowBy` = `grow_by`, the size and count 0, and
/// `m_pBase` from `00c54bc0` (null when `max_size` is 0). Returns `this`.
pub fn ni_t_array_furniture_mark_constructor(
    e: &mut Engine,
    this: Ptr,
    max_size: u16,
    grow_by: u16,
) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_TARRAY);
    e.mem.set_u16(base + 8, max_size);
    e.mem.set_u16(base + 0xe, grow_by);
    e.mem.set_u16(base + 0xa, 0);
    e.mem.set_u16(base + 0xc, 0);
    let count = u32::from(e.mem.u16(base + 8));
    if count == 0 {
        e.mem.set_u32(base + 4, 0);
    } else {
        let block = typed_call!(FAMILY, 0x00c5_4bc0, fn_00c54bc0(e, count));
        e.mem.set_u32(base + 4, block);
    }
    this
}

// Typed from 00c54850
/// `NiTArray<FurnitureMark, ..>::SetSize` (engine map): nothing when `new_size` is the
/// capacity. Shrinking below `m_usSize` resets each dropped slot that is not empty (not equal
/// to a default mark, `00c54cc0`) to a default mark and counts one element less; the size
/// becomes `new_size`. The capacity becomes `new_size`, the elements move into a new block
/// (`00c54bc0`; none for 0) with the slots after the size filled with default marks, and the
/// old block goes back to the memory manager. The default marks are stack temporaries:
/// heading and number 0, the rest whatever the stack slot holds.
pub fn ni_t_array_furniture_mark_set_size(e: &mut Engine, this: Ptr, new_size: u32) {
    let base = this.addr();
    if new_size == u32::from(e.mem.u16(base + 8)) {
        return;
    }
    // The 0x5c-byte frame: the temporaries at EBP-0x18, -0x28 and -0x38.
    e.with_stack(0x5c, |e, frame| {
        let compared = frame.addr() + 0x44;
        let shrunk = frame.addr() + 0x34;
        let filled = frame.addr() + 0x24;
        if new_size < u32::from(e.mem.u16(base + 0xa)) {
            let mut index = low_word(new_size);
            while u32::from(index) < u32::from(e.mem.u16(base + 0xa)) {
                default_mark(e, compared);
                let slot = (u32::from(index) << 4).wrapping_add(e.mem.u32(base + 4));
                if !typed_call!(
                    FAMILY,
                    0x00c5_4cc0,
                    furniture_mark_operator_eq(e, Ptr::new(slot), Ptr::new(compared))
                ) {
                    default_mark(e, shrunk);
                    let slot = e.mem.u32(base + 4).wrapping_add(u32::from(index) << 4);
                    copy_mark(e, slot, shrunk);
                    let count = e.mem.u16(base + 0xc);
                    e.mem.set_u16(base + 0xc, count.wrapping_sub(1));
                }
                index = index.wrapping_add(1);
            }
            e.mem.set_u16(base + 0xa, low_word(new_size));
        }
        let old = e.mem.u32(base + 4);
        e.mem.set_u16(base + 8, low_word(new_size));
        if new_size != 0 {
            let capacity = u32::from(e.mem.u16(base + 8));
            let block = typed_call!(FAMILY, 0x00c5_4bc0, fn_00c54bc0(e, capacity));
            e.mem.set_u32(base + 4, block);
            let mut index = 0u16;
            while u32::from(index) < u32::from(e.mem.u16(base + 0xa)) {
                let from = (u32::from(index) << 4).wrapping_add(old);
                let to = e.mem.u32(base + 4).wrapping_add(u32::from(index) << 4);
                copy_mark(e, to, from);
                index = index.wrapping_add(1);
            }
            let mut index = e.mem.u16(base + 0xa);
            while u32::from(index) < u32::from(e.mem.u16(base + 8)) {
                default_mark(e, filled);
                let to = e.mem.u32(base + 4).wrapping_add(u32::from(index) << 4);
                copy_mark(e, to, filled);
                index = index.wrapping_add(1);
            }
        } else {
            e.mem.set_u32(base + 4, 0);
        }
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, old]);
    });
}

// Typed from 00c54a30
/// `NiTArray<FurnitureMark, ..>::SetAt` (engine map): with the function's static empty mark
/// (`012031d0`; heading and number cleared on first use, guard bit 0 of `012031e0`): an
/// index at or past `m_usSize` raises it to index + 1 and counts the element when the new
/// one is not empty; below it, a non-empty item over an empty slot counts one more, an empty
/// item over a non-empty slot one less. Then the item's 16 bytes are copied into the slot.
pub fn ni_t_array_furniture_mark_set_at(e: &mut Engine, this: Ptr, index: u32, item: Ptr) {
    let base = this.addr();
    let guard = e.global::<u32>(EMPTY_MARK_GUARD);
    if guard & 1 == 0 {
        e.set_global::<u32>(EMPTY_MARK_GUARD, guard | 1);
        e.set_global::<u16>(EMPTY_MARK + 0xc, 0);
        e.set_global::<u8>(EMPTY_MARK + 0xe, 0);
    }
    let empty = Ptr::new(EMPTY_MARK);
    let count_by = |e: &mut Engine, delta: i16| {
        let count = e.mem.u16(base + 0xc);
        e.mem.set_u16(base + 0xc, count.wrapping_add(delta as u16));
    };
    if index >= u32::from(e.mem.u16(base + 0xa)) {
        e.mem.set_u16(base + 0xa, low_word(index.wrapping_add(1)));
        if !typed_call!(
            FAMILY,
            0x00c5_4cc0,
            furniture_mark_operator_eq(e, Ptr::new(item.addr()), empty)
        ) {
            count_by(e, 1);
        }
    } else {
        let slot = (index << 4).wrapping_add(e.mem.u32(base + 4));
        if !typed_call!(
            FAMILY,
            0x00c5_4cc0,
            furniture_mark_operator_eq(e, Ptr::new(item.addr()), empty)
        ) {
            if typed_call!(
                FAMILY,
                0x00c5_4cc0,
                furniture_mark_operator_eq(e, Ptr::new(slot), empty)
            ) {
                count_by(e, 1);
            }
        } else if !typed_call!(
            FAMILY,
            0x00c5_4cc0,
            furniture_mark_operator_eq(e, Ptr::new(slot), empty)
        ) {
            count_by(e, -1);
        }
    }
    let slot = e.mem.u32(base + 4).wrapping_add(index << 4);
    copy_mark(e, slot, item.addr());
}

// Typed from 00c54b70
/// `NiTArray<FurnitureMark, ..>::Add` (engine map): at the size index; when that reaches the
/// capacity, first grows it by `m_usGrowBy` (`SetSize`). Returns the index.
pub fn ni_t_array_furniture_mark_add(e: &mut Engine, this: Ptr, item: Ptr) -> u32 {
    let base = this.addr();
    let index = u32::from(e.mem.u16(base + 0xa));
    if index >= u32::from(e.mem.u16(base + 8)) {
        let grown = u32::from(e.mem.u16(base + 0xe)).wrapping_add(index);
        typed_call!(
            FAMILY,
            0x00c5_4850,
            ni_t_array_furniture_mark_set_size(e, this, grown)
        );
    }
    typed_call!(
        FAMILY,
        0x00c5_4a30,
        ni_t_array_furniture_mark_set_at(e, this, index, item)
    );
    index
}

// Typed from 00c545d0
/// `FurnitureMark::LoadBinary` (engine map): the offset (three floats, `00a59be0`), the
/// heading as a 16-bit value (`00a30370`), the number byte and one more byte into a local
/// that is dropped (`00a643b0` twice). A negative stored heading is read as thousandths of a
/// radian (`FILD`, `FDIV` by the `double` 1000.0 at `01017b70`, stored as a float) and set
/// through `SetHeading` (`00c54550`).
pub fn furniture_mark_load_binary(e: &mut Engine, this: Ptr<FurnitureMark>, stream: Ptr) {
    let base = this.addr();
    e.call(THREE_FLOATS_LOAD_BINARY, &args![base, stream]);
    e.call(LOAD_SHORT, &args![stream, base + 0xc]);
    e.call(LOAD_BYTE, &args![stream, base + 0xe]);
    e.with_stack(4, |e, dropped| {
        e.call(LOAD_BYTE, &args![stream, dropped]);
    });
    let heading = e.mem.u16(base + 0xc) as i16;
    if heading < 0 {
        let radians = rounded(f64::from(heading) / e.global::<f64>(HEADING_SCALE));
        let stored = x87_quiet_bits(store_float(radians));
        typed_call!(
            FAMILY,
            0x00c5_4550,
            furniture_mark_set_heading(e, this, f32::from_bits(stored))
        );
    }
}

// Typed from 00c543e0
/// Names the marker with `BSFurnitureMarker`'s extra-data name (`00a5b950` with the global
/// at `012031c0`).
pub fn fn_00c543e0(e: &mut Engine, this: Ptr) {
    let name = e.global::<u32>(FURNITURE_MARKER_NAME);
    e.call(SET_NAME, &args![this, name]);
}

// Typed from 00c53f10
// Translation incomplete: 00c53f10 - the C++ exception-unwinding frame (FS:[0] chain, handler at 00f2f553, state variable) is not translated
/// `BSFurnitureMarker` constructor (vtables by RTTI): the `NiExtraData` default constructor
/// (`00a7b2e0`), the marker's vtable, the mark array at +0xc constructed empty with growth 1
/// (`00c54c50`) and given the `NiTObjectArray<FurnitureMark>` vtable, and the marker's name
/// (`00c543e0`). Returns `this`.
pub fn bs_furniture_marker_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(EXTRA_DATA_DEFAULT_CONSTRUCTOR, &args![this]);
    e.mem.set_u32(base, VTABLE_FURNITURE_MARKER);
    typed_call!(
        FAMILY,
        0x00c5_4c50,
        ni_t_array_furniture_mark_constructor(e, Ptr::new(base + 0xc), 0, 1)
    );
    e.mem.set_u32(base + 0xc, VTABLE_OBJECT_ARRAY);
    typed_call!(FAMILY, 0x00c5_43e0, fn_00c543e0(e, this));
    this
}

// Typed from 00c53fa0
// Translation incomplete: 00c53fa0 - the C++ exception-unwinding frame (FS:[0] chain, handler at 00f2f576, state variable) is not translated
/// `BSFurnitureMarker` destructor: the marker's vtable, the array's `NiTArray` vtable, the
/// array's block (+0x10) back to the memory manager, then the `NiExtraData` destructor
/// (`00a7b300`).
pub fn bs_furniture_marker_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_FURNITURE_MARKER);
    e.mem.set_u32(base + 0xc, VTABLE_TARRAY);
    let block = e.mem.u32(base + 0x10);
    e.call(DEALLOCATE, &args![MEMORY_MANAGER, block]);
    e.call(EXTRA_DATA_DESTRUCTOR, &args![this]);
}

// Typed from 00c547e0
/// `BSFurnitureMarker`'s scalar deleting destructor (engine map): the destructor
/// (`00c53fa0`), then, for bit 0 of `flags`, `00aa1460(this, 0x1c)`. Returns `this`.
pub fn bs_furniture_marker_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(FAMILY, 0x00c5_3fa0, bs_furniture_marker_destructor(e, this));
    if flags & 1 != 0 {
        e.call(NI_DELETE, &args![this, 0x1cu32]);
    }
    this
}

// Typed from 00c540a0
/// `BSFurnitureMarker::LoadBinary` (engine map): the `NiExtraData` part (`00a7b4a0`), a
/// 32-bit count (`00a26df0`); for a non-zero count the array is sized to it (`SetSize`) and
/// that many marks are read into one stack mark (heading 0 and number 0xff set once before
/// the loop, `FurnitureMark::LoadBinary`) and added (`Add`).
pub fn bs_furniture_marker_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    e.call(EXTRA_DATA_LOAD_BINARY, &args![this, stream]);
    // The 0xcc-byte frame: the count at EBP-4, the mark at EBP-0x14.
    e.with_stack(0xcc, |e, frame| {
        let count = frame.addr() + 0xc8;
        let mark = frame.addr() + 0xb8;
        e.call(LOAD_COUNT, &args![stream, count]);
        if e.mem.u32(count) == 0 {
            return;
        }
        let total = e.mem.u32(count);
        typed_call!(
            FAMILY,
            0x00c5_4850,
            ni_t_array_furniture_mark_set_size(e, Ptr::new(base + 0xc), total)
        );
        e.mem.set_u16(mark + 0xc, 0);
        e.mem.set_u8(mark + 0xe, 0xff);
        let mut index = 0u32;
        while index < e.mem.u32(count) {
            typed_call!(
                FAMILY,
                0x00c5_45d0,
                furniture_mark_load_binary(e, Ptr::new(mark), stream)
            );
            typed_call!(
                FAMILY,
                0x00c5_4b70,
                ni_t_array_furniture_mark_add(e, Ptr::new(base + 0xc), Ptr::new(mark))
            );
            index += 1;
        }
    });
}

// Typed from 00c54210
// Translation incomplete: 00c54210 - the C++ exception-unwinding frame (FS:[0] chain, handler at 00f2f5a0, state variable) is not translated
/// The `BSFurnitureMarker` factory (no arguments): a 0x1c-byte `NiNew` block constructed
/// (`00c53f10`), or null when the allocation fails; then `00a5b950` runs on the result (also
/// when it is null) with `011f49e0`. Returns the result.
pub fn fn_00c54210(e: &mut Engine) -> u32 {
    let block = e.call(NI_NEW, &args![0x1cu32]).u32();
    let object = if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x00c5_3f10,
            bs_furniture_marker_constructor(e, Ptr::new(block))
        )
        .addr()
    };
    e.call(SET_NAME, &args![object, CREATED_NAME]);
    object
}

// Typed from 00c54400
/// `BSFurnitureMarker::Find` (engine map): null for a null object; otherwise the extra data
/// named by the marker name global (`NiObjectNET::GetExtraData`), kept only when its RTTI
/// chain (the virtual at +8, then each record's parent at +4) reaches the marker's
/// (`012031c4`).
pub fn bs_furniture_marker_find(e: &mut Engine, object: Ptr) -> u32 {
    if object.addr() == 0 {
        return 0;
    }
    let name = e.global::<u32>(FURNITURE_MARKER_NAME);
    let data = e.call(GET_EXTRA_DATA, &args![object, name]).u32();
    if data == 0 {
        return 0;
    }
    let mut rtti = e.vcall(data, 8, &args![]).u32();
    while rtti != 0 {
        if rtti == FURNITURE_MARKER_RTTI {
            return data;
        }
        rtti = e.mem.u32(rtti + 4);
    }
    0
}

// Typed from 00c546c0
// Translation incomplete: 00c546c0 - the C++ exception-unwinding frame (FS:[0] chain, handler at 00f2f5c6, state variable) is not translated
/// The start-up initializer of the marker name: a 4-byte `NiFixedString` from the memory
/// manager set to `"FRN"` (`00a5b690`); the compiler kept a test of the constant text's
/// address (`MOV EAX,imm; TEST; JNZ`), so the branch that stores the empty string
/// (`0109b220`) never runs (translated anyway). The string (or null when the allocation
/// failed) goes to `012031c0`.
pub fn fn_00c546c0(e: &mut Engine) {
    let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, 4u32]).u32();
    let stored = if block == 0 {
        0
    } else {
        let text = std::hint::black_box(FURNITURE_MARKER_NAME_TEXT);
        let handle = if text != 0 {
            e.call(FIXED_STRING_CREATE, &args![FURNITURE_MARKER_NAME_TEXT])
                .u32()
        } else {
            e.global::<u32>(FIXED_STRING_EMPTY)
        };
        e.mem.set_u32(block, handle);
        block
    };
    e.set_global::<u32>(FURNITURE_MARKER_NAME, stored);
}

// Typed from 00c54760
/// Its `atexit` destructor: when the name exists, releases its handle (unless it is the
/// empty string `0109b220`: `InterlockedDecrement` of the count 8 bytes before the text),
/// frees the 4 bytes through the memory manager (behind a folded `1 & 1` test, always true),
/// and clears the global.
pub fn fn_00c54760(e: &mut Engine) {
    let string = e.global::<u32>(FURNITURE_MARKER_NAME);
    if string != 0 {
        let handle = e.mem.u32(string);
        if handle != e.global::<u32>(FIXED_STRING_EMPTY) {
            e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
        }
        if std::hint::black_box(1u32) & 1 != 0 {
            e.call(DEALLOCATE, &args![MEMORY_MANAGER, string]);
        }
    }
    e.set_global::<u32>(FURNITURE_MARKER_NAME, 0);
}

/// `NiExtraData::SaveBinary` (`00a7b2c0`), `IsEqual` (`00a7b3d0`) and
/// `GetViewerStrings` (`00a7b580`): `thiscall`, one word each.
const EXTRA_DATA_SAVE_BINARY: u32 = 0x00a7_b2c0;
const EXTRA_DATA_IS_EQUAL: u32 = 0x00a7_b3d0;
const EXTRA_DATA_GET_VIEWER_STRINGS: u32 = 0x00a7_b580;
/// `0044adf0` (unnamed, `cdecl`, `(stream, &value)`): writes a 32-bit
/// count; `NiStreamSaveBinary<unsigned char>` (`00a29550`, `cdecl`,
/// `(stream, &value)`); `NiColor::SaveBinary` (`00a69780`, `thiscall` on
/// three floats, the stream).
const SAVE_COUNT: u32 = 0x0044_adf0;
const SAVE_BYTE: u32 = 0x00a2_9550;
const THREE_FLOATS_SAVE_BINARY: u32 = 0x00a6_9780;
/// `NiGetViewerString` (`00a7d330`, the class name) and its integer
/// (`00a7d510`) and `float` (`00a7d550`) overloads (`cdecl`, `(name,
/// value)`), `NiPoint3::GetViewerString` (`00a59af0`, `thiscall` on the
/// point, the name) and the viewer-string array's `Add` (`0096a610`,
/// `thiscall` on the array, the string's address).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_INT: u32 = 0x00a7_d510;
const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
const POINT_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
const STRINGS_ADD: u32 = 0x0096_a610;
/// The viewer-string names: "iMarks" (`010c2b54`), "Mark" (`010c2b4c`), "
/// Number" (`010c2b44`), " Pos" (`010c2b3c`) and " Heading" (`010c2b30`).
const NAME_MARKS: u32 = 0x010c_2b54;
const NAME_MARK: u32 = 0x010c_2b4c;
const NAME_NUMBER: u32 = 0x010c_2b44;
const NAME_POSITION: u32 = 0x010c_2b3c;
const NAME_HEADING: u32 = 0x010c_2b30;
/// `BSFurnitureMarker`'s mark array (`NiTObjectArray<FurnitureMark>` at
/// +0xC): its elements (+0x10, 16 bytes each) and its 16-bit element count
/// (+0x18).
const MARKS: u32 = 0x0c;
const MARK_DATA: u32 = 0x10;
const MARK_COUNT: u32 = 0x18;
/// `NiStream`'s output stream (+0x250); its write function is at +0xC
/// (`cdecl (stream, source, size, &count, 1)`), its position at +4.
const STREAM_OUTPUT: u32 = 0x250;

// Typed from 00a303a0
/// `NiStreamSaveBinary<unsigned short>` (engine map; `cdecl`, `(stream,
/// &value)`): two bytes from `value` through the stream's output (the write
/// function at +0xC, the count word in the stream argument's slot set to
/// 2), the result added to the output's position.
pub fn ni_stream_save_binary_unsigned_short(e: &mut Engine, stream: Ptr, value: Ptr) {
    let output = e.mem.u32(stream.addr() + STREAM_OUTPUT);
    let write = e.mem.u32(output + 0xc);
    e.with_stack(4, |e, count| {
        e.mem.set_u32(count.addr(), 2);
        let put = e
            .call(write, &args![output, value, 2u32, count, 1u32])
            .u32();
        let position = e.mem.u32(output + 4);
        e.mem.set_u32(output + 4, position.wrapping_add(put));
    });
}

// Typed from 00c54170
/// `BSFurnitureMarker::SaveBinary` (Xbox PDB): `NiExtraData`'s
/// (`00a7b2c0`), the mark count (the array's 16-bit count widened, through
/// `0044adf0` from a local), then each mark's `SaveBinary` (`00c54660`).
pub fn bs_furniture_marker_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(EXTRA_DATA_SAVE_BINARY, &args![this, stream]);
    let count = u32::from(e.mem.u16(this.addr() + MARK_COUNT));
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), count);
        e.call(SAVE_COUNT, &args![stream, local]);
    });
    for index in 0..count {
        let mark = (index << 4).wrapping_add(e.mem.u32(this.addr() + MARK_DATA));
        typed_call!(
            FAMILY,
            0x00c5_4660,
            furniture_mark_save_binary(e, Ptr::new(mark), stream)
        );
    }
}

// Typed from 00c541e0
/// `BSFurnitureMarker::IsEqual` (Xbox PDB): answers `NiExtraData::IsEqual`
/// (`00a7b3d0`): its AL as it is.
pub fn bs_furniture_marker_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> u8 {
    e.call(EXTRA_DATA_IS_EQUAL, &args![this, other]).u8()
}

// Typed from 00c542a0
/// `BSFurnitureMarker::GetViewerStrings` (Xbox PDB): `NiExtraData`'s
/// (`00a7b580`), the class name, "iMarks" with the count, then for each
/// mark "Mark" with its index, " Number" with its number byte, " Pos" with
/// its offset (`NiPoint3::GetViewerString`) and " Heading" with the heading
/// (`FILD` of the 16-bit value, `FDIV` by the `double` 1000.0, stored as a
/// float). Each string is added through `0096a610` with its local's address.
pub fn bs_furniture_marker_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(EXTRA_DATA_GET_VIEWER_STRINGS, &args![this, strings]);
    let add = |e: &mut Engine, text: u32| {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), text);
            e.call(STRINGS_ADD, &args![strings, slot]);
        });
    };
    let class_name = e.global::<u32>(FURNITURE_MARKER_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    add(e, text);
    let count = u32::from(e.mem.u16(this.addr() + MARK_COUNT));
    let text = e
        .call(NI_GET_VIEWER_STRING_INT, &args![NAME_MARKS, count])
        .u32();
    add(e, text);
    for index in 0..count {
        let text = e
            .call(NI_GET_VIEWER_STRING_INT, &args![NAME_MARK, index])
            .u32();
        add(e, text);
        let mark = (index << 4).wrapping_add(e.mem.u32(this.addr() + MARK_DATA));
        let number = u32::from(e.mem.u8(mark + 0xe));
        let text = e
            .call(NI_GET_VIEWER_STRING_INT, &args![NAME_NUMBER, number])
            .u32();
        add(e, text);
        let text = e
            .call(POINT_GET_VIEWER_STRING, &args![mark, NAME_POSITION])
            .u32();
        add(e, text);
        let scale: f64 = e.global(HEADING_SCALE);
        let heading = f64::from(i32::from(e.mem.u16(mark + 0xc)));
        let heading = store_float(rounded(heading / scale));
        let text = e
            .call(NI_GET_VIEWER_STRING_FLOAT, &args![NAME_HEADING, heading])
            .u32();
        add(e, text);
    }
}

// Typed from 00c54490
/// Unnamed in the engine map (`thiscall` on the marker, one word: a mark):
/// inserts `mark` into the mark array (+0xC) keeping the number bytes in
/// order: the position is the first mark whose number is above the new
/// one's; the mark is appended (`Add`, `00c54b70`), and when the position is
/// inside the old count every mark from it on moves up one (`SetAt`,
/// `00c54a30`, from the last) and the new one is set at the position.
pub fn fn_00c54490(e: &mut Engine, this: Ptr, mark: Ptr) {
    let t = this.addr();
    let mut count = u32::from(e.mem.u16(t + MARK_COUNT));
    let number = e.mem.u8(mark.addr() + 0xe);
    let mut position = 0u32;
    while position < count {
        let existing = (position << 4).wrapping_add(e.mem.u32(t + MARK_DATA));
        if number < e.mem.u8(existing + 0xe) {
            break;
        }
        position += 1;
    }
    let array = Ptr::new(t + MARKS);
    typed_call!(
        FAMILY,
        0x00c5_4b70,
        ni_t_array_furniture_mark_add(e, array, mark)
    );
    if position < count {
        while count > position {
            let previous = ((count - 1) << 4).wrapping_add(e.mem.u32(t + MARK_DATA));
            typed_call!(
                FAMILY,
                0x00c5_4a30,
                ni_t_array_furniture_mark_set_at(e, array, count, Ptr::new(previous))
            );
            count -= 1;
        }
        typed_call!(
            FAMILY,
            0x00c5_4a30,
            ni_t_array_furniture_mark_set_at(e, array, position, mark)
        );
    }
}

// Typed from 00c54660
/// `FurnitureMark::SaveBinary` (engine map): the offset (`NiColor::SaveBinary`,
/// three floats), the heading (`00a303a0`), then the number byte twice
/// (`00a29550` both times with +0xE, as the exe has it).
pub fn furniture_mark_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(THREE_FLOATS_SAVE_BINARY, &args![this, stream]);
    typed_call!(
        FAMILY,
        0x00a3_03a0,
        ni_stream_save_binary_unsigned_short(e, stream, Ptr::new(this.addr() + 0xc))
    );
    e.call(SAVE_BYTE, &args![stream, this.addr() + 0xe]);
    e.call(SAVE_BYTE, &args![stream, this.addr() + 0xe]);
}

// Typed from 00c54810
/// Unnamed in the engine map (`thiscall`, no words): the
/// `NiTArray<FurnitureMark>` destructor body: its vtable (`010c2b2c`), then
/// the element block (+4) freed through the memory manager (`00aa4060`).
pub fn fn_00c54810(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_TARRAY);
    let block = e.mem.u32(this.addr() + 4);
    e.call(DEALLOCATE, &args![MEMORY_MANAGER, block]);
}

// Typed from 00c54d70
/// `NiTObjectArray<FurnitureMark>::_scalar_deleting_destructor_` (Xbox PDB):
/// the `NiTArray` vtable, the element block freed through the memory
/// manager, and with bit 0 of `flags` the array itself freed the same way.
/// Answers `this`.
pub fn ni_t_object_array_furniture_mark_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE_TARRAY);
    let block = e.mem.u32(this.addr() + 4);
    e.call(DEALLOCATE, &args![MEMORY_MANAGER, block]);
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a3_03a0, ni_stream_save_binary_unsigned_short(Ptr, Ptr)),
        entry!(0x00c5_4170, bs_furniture_marker_save_binary(Ptr, Ptr)),
        entry!(0x00c5_41e0, bs_furniture_marker_is_equal(Ptr, Ptr)-> u8),
        entry!(
            0x00c5_42a0,
            bs_furniture_marker_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00c5_4490, fn_00c54490(Ptr, Ptr)),
        entry!(0x00c5_4660, furniture_mark_save_binary(Ptr, Ptr)),
        entry!(0x00c5_4810, fn_00c54810(Ptr)),
        entry!(0x00c5_4d70, ni_t_object_array_furniture_mark_scalar_deleting_destructor(Ptr, u32)-> Ptr),
        entry!(0x00c5_4d60, fn_00c54d60(Ptr)-> u32),
        entry!(0x00c5_4130, fn_00c54130(Ptr, Ptr)),
        entry!(0x00c5_4150, bs_furniture_marker_register_streamables(Ptr, Ptr)-> u8),
        entry!(
            0x00c5_4550,
            furniture_mark_set_heading(Ptr<FurnitureMark>, f32)
        ),
        entry!(
            0x00c5_4cc0,
            furniture_mark_operator_eq(Ptr<FurnitureMark>, Ptr) -> bool
        ),
        entry!(0x00c5_4bc0, fn_00c54bc0(u32)-> u32),
        entry!(0x00c5_4c50, ni_t_array_furniture_mark_constructor(Ptr, u16, u16)-> Ptr),
        entry!(0x00c5_4850, ni_t_array_furniture_mark_set_size(Ptr, u32)),
        entry!(0x00c5_4a30, ni_t_array_furniture_mark_set_at(Ptr, u32, Ptr)),
        entry!(0x00c5_4b70, ni_t_array_furniture_mark_add(Ptr, Ptr)-> u32),
        entry!(
            0x00c5_45d0,
            furniture_mark_load_binary(Ptr<FurnitureMark>, Ptr)
        ),
        entry!(0x00c5_43e0, fn_00c543e0(Ptr)),
        entry!(0x00c5_3f10, bs_furniture_marker_constructor(Ptr)-> Ptr),
        entry!(0x00c5_3fa0, bs_furniture_marker_destructor(Ptr)),
        entry!(0x00c5_47e0, bs_furniture_marker_scalar_deleting_destructor(Ptr, u32)-> Ptr),
        entry!(0x00c5_40a0, bs_furniture_marker_load_binary(Ptr, Ptr)),
        entry!(0x00c5_4210, fn_00c54210()-> u32),
        entry!(0x00c5_4400, bs_furniture_marker_find(Ptr)-> u32),
        entry!(0x00c5_46c0, fn_00c546c0()),
        entry!(0x00c5_4760, fn_00c54760()),
    ]
}
