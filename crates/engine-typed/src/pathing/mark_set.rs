//! The marked-index byte-map object (the `run_006df200` unit of `fallout shared/pathfinding`):
//! the initializer, writing the object's bytes into another's byte map, reading them back,
//! the marked check and the mark setter, and the 16-bit index getter.

use super::layout::NavMeshInfo;
use super::{navmesh, search, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// `006e1610` (`thiscall`): a byte map of the object, 0 when there is none.
const BYTE_MAP: u32 = 0x006e_1610;
/// `006911f0` (`thiscall` on the local's object, `RET 4`: the word at `+0x18`): an object with
/// an array of 16-bit indices, 0 when there is none.
const INDEX_ARRAY: u32 = 0x0069_11f0;
/// `0076b610` (`thiscall` on the array at `+4`): a byte.
const ARRAY_CHECK: u32 = 0x0076_b610;
/// `006a62f0` (`thiscall` on the array at `+4`, `RET 4`: index): the address of byte `index`.
const BYTE_ELEMENT: u32 = 0x006a_62f0;
/// `006e10c0` (`thiscall` on the array at `+4`, `RET 8`: count, 1): sizes the array.
const ARRAY_SIZE: u32 = 0x006e_10c0;

/// The body of the four map operations.
enum MapOp {
    Write(u32),
    Read(u32),
    Marked(Ptr),
    Mark(Ptr, u8),
}

/// The local the four operations keep on the stack: constructed, filled by `0069ad00` from the
/// word at `+0x14`; `None` (after destroying it) when that fails, else the index array
/// `006911f0` gives for the word at `+0x18`. The `op` runs with it and its answer is returned
/// after the local is destroyed. With `check`, a null index array answers false.
fn with_index_array(e: &mut Engine, this: u32, check: bool, op: &MapOp) -> bool {
    e.with_stack(4, |e, local| {
        let addr = local.addr();
        typed_call!(
            crate::extra_data::FAMILY,
            // `0042fb00`: constructs the 4-byte local.
            0x0042_fb00,
            crate::extra_data::arrays::navmesh_ptr_null(e, addr)
        );
        let source = e.mem.u32(this + 0x14);
        let filled = typed_call!(
            FAMILY,
            // `0069ad00` (`navmesh::resolve`): fills the local from the word at `+0x14`.
            0x0069_ad00,
            navmesh::resolve(e, Ptr::<NavMeshInfo>::new(source), local)
        );
        if !filled {
            typed_call!(
                crate::extra_data::FAMILY,
                // `0042fa40`: destroys the local.
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, addr)
            );
            return false;
        }
        let key = e.mem.u32(this + 0x18);
        let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, local));
        let indices = e.call(INDEX_ARRAY, &args![object, key]).u32();
        if check && indices == 0 {
            typed_call!(
                crate::extra_data::FAMILY,
                // `0042fa40`: destroys the local.
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, addr)
            );
            return false;
        }
        let answer = match op {
            MapOp::Write(map) => write_map(e, this, indices, *map),
            MapOp::Read(map) => read_map(e, this, indices, *map),
            MapOp::Marked(other) => is_marked(e, this, indices, *other),
            MapOp::Mark(other, on) => mark(e, this, indices, *other, *on),
        };
        typed_call!(
            crate::extra_data::FAMILY,
            // `0042fa40`: destroys the local.
            0x0042_fa40,
            crate::extra_data::arrays::navmesh_ptr_drop(e, addr)
        );
        answer
    })
}

/// The byte map `006e1610` gives for `other`'s first word with the first word of the object at
/// `+0x14`.
fn byte_map(e: &mut Engine, this: u32, other: Ptr) -> u32 {
    let source = e.mem.u32(this + 0x14);
    let key = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, source));
    let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, other));
    e.call(BYTE_MAP, &args![object, key]).u32()
}

/// The 16-bit index at element `index` of the index array.
fn index_at(e: &mut Engine, indices: u32, index: u32) -> u32 {
    let slot = typed_call!(
        FAMILY,
        // `0069dec0` (`search::list_element`): the slot of 16-bit element `index`.
        0x0069_dec0,
        search::list_element(e, Ptr::new(indices), index)
    );
    u32::from(e.mem.u16(slot))
}

/// The address of byte `index` of the array at `+4`.
fn byte_at(e: &mut Engine, this: u32, index: u32) -> u32 {
    e.call(BYTE_ELEMENT, &args![this + 4, index]).u32()
}

/// The other object's 16-bit index (`006df760`).
fn other_index(e: &mut Engine, other: Ptr) -> u32 {
    u32::from(typed_call!(
        FAMILY,
        0x006d_f760,
        index_getter_f760(e, other)
    ))
}

/// Releases the array at `array` (`008454f0` with `free`).
fn release_array(e: &mut Engine, array: u32, free: u8) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, Ptr::new(array), free)
    );
}

/// The `write_map` body: when `0076b610` of the array at `+4` is clear, for the smaller of the
/// two counts the map byte at each index gets the array's byte; when it is set and the byte at
/// `+0` is set, the map byte at every index is 3; when it is set and the byte at `+0` is clear,
/// the map bytes at the indices that hold 0x7F are cleared.
fn write_map(e: &mut Engine, base: u32, indices: u32, map: u32) -> bool {
    if !e.call(ARRAY_CHECK, &args![base + 4]).bool() {
        let theirs = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, indices));
        let ours = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, base + 4));
        let count = typed_call!(
            crate::extra_data::FAMILY,
            // `0042f5a0`: the smaller of two words.
            0x0042_f5a0,
            crate::extra_data::arrays::min_word(e, ours, theirs)
        );
        let mut index = 0u32;
        while index < count {
            let source = byte_at(e, base, index);
            let at = index_at(e, indices, index);
            let value = e.mem.u8(source);
            e.mem.set_u8(map.wrapping_add(at), value);
            index += 1;
        }
    } else if e.mem.u8(base) != 0 {
        let mut index = 0u32;
        while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, indices)) {
            let at = index_at(e, indices, index);
            e.mem.set_u8(map.wrapping_add(at), 3);
            index += 1;
        }
    } else {
        let mut index = 0u32;
        while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, indices)) {
            let at = index_at(e, indices, index);
            if e.mem.i8(map.wrapping_add(at)) == 0x7f {
                let at = index_at(e, indices, index);
                e.mem.set_u8(map.wrapping_add(at), 0);
            }
            index += 1;
        }
    }
    true
}

/// The `read_map` body: the array at `+4` is reset (`008454f0` with 0) and sized to the index
/// count (`006e10c0` with 1), the byte at `+0` is set, and each array byte gets the map byte at
/// its index; the byte at `+0` is cleared when any of them is 0 or below (signed) or 0x7F.
/// When it stays set, `008454f0` runs with 1.
fn read_map(e: &mut Engine, base: u32, indices: u32, map: u32) -> bool {
    release_array(e, base + 4, 0);
    let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, indices));
    e.call(ARRAY_SIZE, &args![base + 4, count, 1u32]);
    e.mem.set_u8(base, 1);
    let mut index = 0u32;
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, indices)) {
        let at = index_at(e, indices, index);
        let target = byte_at(e, base, index);
        let value = e.mem.u8(map.wrapping_add(at));
        e.mem.set_u8(target, value);
        let value = byte_at(e, base, index);
        if e.mem.i8(value) <= 0 {
            e.mem.set_u8(base, 0);
        } else {
            let value = byte_at(e, base, index);
            if e.mem.i8(value) == 0x7f {
                e.mem.set_u8(base, 0);
            }
        }
        index += 1;
    }
    if e.mem.u8(base) != 0 {
        release_array(e, base + 4, 1);
    }
    true
}

/// The `is_marked` body: false when the index array's count differs from the array at `+4`'s;
/// else whether the array byte at the first position holding the other's index is above 0
/// (signed), false when no position does.
fn is_marked(e: &mut Engine, base: u32, indices: u32, other: Ptr) -> bool {
    let theirs = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, indices));
    let ours = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, base + 4));
    if theirs != ours {
        return false;
    }
    let mut index = 0u32;
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, indices)) {
        let at = index_at(e, indices, index);
        if at == other_index(e, other) {
            let value = byte_at(e, base, index);
            return e.mem.i8(value) > 0;
        }
        index += 1;
    }
    false
}

/// The `mark` body.
fn mark(e: &mut Engine, base: u32, indices: u32, other: Ptr, on: u8) -> bool {
    if e.mem.u8(base) != 0 {
        if on != 0 {
            return true;
        }
        e.mem.set_u8(base, 0);
        let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, indices));
        e.call(ARRAY_SIZE, &args![base + 4, count, 1u32]);
        let mut index = 0u32;
        while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, indices)) {
            let at = index_at(e, indices, index);
            let value = if at == other_index(e, other) { 0xff } else { 1 };
            let target = byte_at(e, base, index);
            e.mem.set_u8(target, value);
            index += 1;
        }
        return true;
    }
    let theirs = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, indices));
    let ours = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, base + 4));
    if theirs != ours {
        return false;
    }
    let mut index = 0u32;
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, indices)) {
        let at = index_at(e, indices, index);
        if at == other_index(e, other) {
            // `NEG; SBB; AND 2; ADD -1`: 1 when set, 0xFF when clear.
            let value = if on != 0 { 1 } else { 0xff };
            let target = byte_at(e, base, index);
            e.mem.set_u8(target, value);
            return true;
        }
        index += 1;
    }
    false
}

// Typed from 006df200
/// Initialises the object (`thiscall(this, first, second)`, `RET 8`): the byte at `+0` is 0,
/// the words go to `+0x14` and `+0x18`.
pub fn mark_set_init(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    let base = this.addr();
    e.mem.set_u8(base, 0);
    e.mem.set_u32(base + 0x14, first);
    e.mem.set_u32(base + 0x18, second);
}

// Typed from 006df230
/// Writes this object's bytes into `other`'s byte map (`thiscall(this, other)`, `RET 4`).
/// False without a byte map, when the local cannot be filled or there is no index array; else
/// true after the writes.
pub fn mark_set_write(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let base = this.addr();
    let map = byte_map(e, base, other);
    if map == 0 {
        return false;
    }
    with_index_array(e, base, true, &MapOp::Write(map))
}

// Typed from 006df440
/// Reads this object's bytes from `other`'s byte map (`thiscall(this, other)`, `RET 4`), the
/// counterpart of [`mark_set_write`].
pub fn mark_set_read(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let base = this.addr();
    let map = byte_map(e, base, other);
    if map == 0 {
        return false;
    }
    with_index_array(e, base, true, &MapOp::Read(map))
}

// Typed from 006df5f0
/// Whether `other` (its 16-bit index `006df760`) is marked (`thiscall(this, other)`, `RET 4`).
pub fn mark_set_is_marked(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let base = this.addr();
    if e.mem.u8(base) != 0 {
        return true;
    }
    with_index_array(e, base, false, &MapOp::Marked(other))
}

// Typed from 006df760
/// The 16-bit word at `+0x24` (`thiscall(this)`, plain `RET`).
pub fn index_getter_f760(e: &mut Engine, this: Ptr) -> u16 {
    e.mem.u16(this.addr() + 0x24)
}

// Typed from 006df780
/// Marks `other` (its 16-bit index `006df760`) as `on` (`thiscall(this, other, on)`, `RET 8`).
pub fn mark_set_mark(e: &mut Engine, this: Ptr, other: Ptr, on: u8) -> bool {
    let base = this.addr();
    with_index_array(e, base, false, &MapOp::Mark(other, on))
}
