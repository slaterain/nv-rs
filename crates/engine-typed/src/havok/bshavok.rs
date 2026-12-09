//! Helpers shared by the typed `BSHavok` classes: the allocation scope the Havok-allocating
//! functions raise, the stream transfer the serializers use, the viewer-string list append, and
//! byte copies. They do what the translations' `bhkconstraint` helpers do, with the same calls.

use engine_core::{args, Engine};

/// Per-thread word the Havok-allocating functions set to 0x10 (`TLS + 0x2b4`).
const SCOPE_WORD: u32 = 0x2b4;
/// The `NiTArray` growth (`0096ad30`, one stack word) and store (`0096ae90`,
/// `(index, &value)`) the viewer-string list uses.
const ARRAY_GROW: u32 = 0x0096_ad30;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
/// `hkMemoryRouter` lookup (`00c85750`): its `+0x10` is the allocator whose slot `+4`
/// allocates `(size)`.
pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;

/// Copies `len` bytes.
pub(crate) fn copy_bytes(e: &mut Engine, to: u32, from: u32, len: u32) {
    let data = e.mem.bytes(from, len);
    e.mem.write(to, &data);
}

/// Raises the per-thread allocation word to 0x10 and answers the old value.
pub(crate) fn enter_scope(e: &mut Engine) -> u32 {
    let word = e.tls() + SCOPE_WORD;
    let old = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    old
}

/// Puts the per-thread allocation word back.
pub(crate) fn leave_scope(e: &mut Engine, old: u32) {
    let word = e.tls() + SCOPE_WORD;
    e.mem.set_u32(word, old);
}

/// A transfer through a stream's reader or writer object: the cdecl function pointer in the
/// object's `slot` (`+8` reads, `+0xC` writes) is called as `(object, buffer, size, length, flag)`
/// where `length` is a stack cell holding `initial` (or the null pointer) and `flag` the last
/// word; its result is added to the object's byte count at `+4`.
pub(crate) fn stream_transfer(
    e: &mut Engine,
    object: u32,
    slot: u32,
    buffer: u32,
    size: u32,
    initial: Option<u32>,
    flag: u32,
) {
    let function = e.mem.u32(object + slot);
    let done = match initial {
        Some(initial) => e.with_stack(4, |e, cell| {
            e.mem.set_u32(cell.addr(), initial);
            e.call(function, &args![object, buffer, size, cell, flag])
                .u32()
        }),
        None => e
            .call(function, &args![object, buffer, size, 0u32, flag])
            .u32(),
    };
    let count = e.mem.u32(object + 4);
    e.mem.set_u32(object + 4, count.wrapping_add(done));
}

/// Allocates `size` bytes from the current Havok allocator (router `+0x10`, slot `+4`) and
/// stores the size in the 16-bit word at block `+4`.
pub(crate) fn havok_allocate(e: &mut Engine, size: u32) -> u32 {
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(block + 4, low_u16(size));
    block
}

/// The low 16 bits of a word (the size word a Havok block keeps at `+4`).
#[allow(clippy::cast_possible_truncation)]
fn low_u16(value: u32) -> u16 {
    value as u16
}

/// Appends `text` to the viewer-string list: grows the list first when it is full.
pub(crate) fn add_viewer_string(e: &mut Engine, list: u32, text: u32) {
    let index = e.mem.u16(list + 0xa) as u32;
    let capacity = e.mem.u16(list + 8) as u32;
    if index >= capacity {
        let grow_by = e.mem.u16(list + 0xe) as u32;
        e.call(ARRAY_GROW, &args![list, grow_by + index]);
    }
    e.with_stack(4, |e, value| {
        e.mem.set_u32(value.addr(), text);
        e.call(ARRAY_SET_AT, &args![list, index, value]);
    });
}
