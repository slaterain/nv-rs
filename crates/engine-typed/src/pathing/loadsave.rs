//! The unnamed load/save helpers of the `run_006b4850` unit of `fallout shared/pathfinding`: the
//! scalar deleting destructor (`006b4850`), the navmesh info's fixed-part load from the record
//! (`006b4b50`), its byte count (`006b4880`) and its save to the record (`006b48f0`), and the
//! three connection arrays' byte count (`006b4e10`) and save (`006b4e80`).

use super::{navmesh_records, FAMILY};
use crate::extra_data::{self, arrays};
use crate::forms::{self, tesform};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The destructor body `0069bda0` the deleting destructor runs on `this` (`thiscall`).
const DTOR_BODY: u32 = 0x0069_bda0;
/// `MemoryManager`'s allocation (`00401000`, cdecl, the size).
const ALLOCATE: u32 = 0x0040_1000;
/// `MemoryManager`'s deallocation (`00401030`, cdecl, the block).
const DEALLOCATE: u32 = 0x0040_1030;
/// `00401680`: the file's byte at +0x299, read while loading.
const FILE_FLAG: u32 = 0x0040_1680;
/// `00401080` (cdecl, the address of a word and a byte): the word fix-up, run on each word read
/// while the file's byte is set and on each word written while the save flag is set.
const FIX_UP: u32 = 0x0040_1080;
/// `0069bcf0`: the constructor of the 0x38-byte object kept at `+0x58`.
const EXTRA_CTOR: u32 = 0x0069_bcf0;
/// `0069c8f0` (`thiscall`, `RET 0xC`: data, file, version): reads the object at `+0x58` from the record.
const EXTRA_LOAD: u32 = 0x0069_c8f0;
/// `0069c460`: the byte count the object at `+0x58` read or wrote.
const EXTRA_SIZE: u32 = 0x0069_c460;
/// `00401500` (no arguments): the byte at `011c54ba`; when set, each word written goes through the
/// fix-up first.
const SAVE_FLAG: u32 = 0x0040_1500;
/// `0069c4c0` (`thiscall`, `RET 4`: data): writes the object at `+0x58` into the record.
const EXTRA_SAVE: u32 = 0x0069_c4c0;

/// Copies `size` bytes from `data` to `this + offset`, then, when the file's byte is set, runs
/// the word fix-up on each of `words` offsets.
fn read_field(
    e: &mut Engine,
    this: Ptr,
    offset: u32,
    data: u32,
    size: u32,
    file: Ptr,
    words: &[u32],
) {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(e, Ptr::new(this.addr() + offset), Ptr::new(data), size)
    );
    if e.call(FILE_FLAG, &args![file]).u8() != 0 {
        for word in words {
            e.call(FIX_UP, &args![this.addr() + word, 0u32]);
        }
    }
}

/// The word at `local` through the fix-up (with the byte 0) when `00401500` says so.
fn fix_up_if_set(e: &mut Engine, local: u32) {
    if e.call(SAVE_FLAG, &[]).u8() != 0 {
        e.call(FIX_UP, &args![local, 0u32]);
    }
}

/// The word in the local `value` through the fix-up when set, then stored at `out`.
fn put_word(e: &mut Engine, value: u32, out: u32) {
    fix_up_if_set(e, value);
    let word = e.mem.u32(value);
    e.mem.set_u32(out, word);
}

// Typed from 006b4850
/// Scalar deleting destructor (`thiscall(this, flags)`, `RET 4`): runs the destructor body
/// `0069bda0` on `this`, then frees `this` with `00401030` when bit 0 of `flags` is set.
/// Returns `this`.
pub fn scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(DTOR_BODY, &args![this]);
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![this]);
    }
    this
}

// Typed from 006b4b50
/// Reads the navmesh info's fixed part from the record bytes at `data` (`thiscall(this, data,
/// file, version)`, `RET 0xC`), each field copied with `00401460` and, when the file's byte
/// (`00401680`) is set, fixed up word by word with `00401080`: the word at +8 (from `data`), the
/// word at +0 (from `data + 4`, then given its compile index from `file`), the word at +4 (from
/// `data + 8`, compile index too), the word at +0xC (from `data + 0xC`), and 0xC bytes at +0x10
/// (from `data + 0x10`, three words). The data then continues at `data + 0x1C`. When bit 0x20
/// of +8 is set, the 0x38-byte object at +0x58 is made first if missing (allocated, then
/// constructed by `0069bcf0`, null when the allocation fails), reads itself
/// (`0069c8f0(data, file, version)`) and the data moves on by the size `0069c460` reports. With
/// `version` 10 or more (signed), one more word goes to +0x20.
pub fn load_fixed_part(e: &mut Engine, this: Ptr, data: u32, file: Ptr, version: i32) {
    let base = this.addr();
    let mut data = data;
    read_field(e, this, 8, data, 4, file, &[8]);
    data = data.wrapping_add(4);
    read_field(e, this, 0, data, 4, file, &[0]);
    data = data.wrapping_add(4);
    typed_call!(
        forms::FAMILY,
        // `00485d50` (`TESForm::AddCompileIndex`, cdecl: the form id's address, the file).
        0x0048_5d50,
        tesform::add_compile_index(e, base, file.addr())
    );
    read_field(e, this, 4, data, 4, file, &[4]);
    data = data.wrapping_add(4);
    typed_call!(
        forms::FAMILY,
        // `00485d50` again, on the word at +4.
        0x0048_5d50,
        tesform::add_compile_index(e, base + 4, file.addr())
    );
    read_field(e, this, 0xc, data, 4, file, &[0xc]);
    data = data.wrapping_add(4);
    read_field(e, this, 0x10, data, 0xc, file, &[0x10, 0x14, 0x18]);
    data = data.wrapping_add(0xc);
    if e.mem.u32(base + 8) & 0x20 != 0 {
        if e.mem.u32(base + 0x58) == 0 {
            let block = e.call(ALLOCATE, &args![0x38u32]).u32();
            let extra = if block != 0 {
                e.call(EXTRA_CTOR, &args![block]).u32()
            } else {
                0
            };
            e.mem.set_u32(base + 0x58, extra);
        }
        let extra = e.mem.u32(base + 0x58);
        e.call(EXTRA_LOAD, &args![extra, data, file, version]);
        let extra = e.mem.u32(base + 0x58);
        let read = e.call(EXTRA_SIZE, &args![extra]).u32();
        data = read.wrapping_add(data);
    }
    if version >= 10 {
        read_field(e, this, 0x20, data, 4, file, &[0x20]);
    }
}

// Typed from 006b4880
/// The byte count `006b48f0` writes (`thiscall(this)`, plain `RET`): 0x1c for the fixed fields,
/// plus the size `0069c460` reports for the object at `+0x58` when there is one, plus 4.
pub fn fixed_part_size(e: &mut Engine, this: Ptr) -> u32 {
    let mut size = 0x1cu32;
    if e.mem.u32(this.addr() + 0x58) != 0 {
        let extra = e.mem.u32(this.addr() + 0x58);
        size = e.call(EXTRA_SIZE, &args![extra]).u32().wrapping_add(size);
    }
    size.wrapping_add(4)
}

// Typed from 006b48f0
/// Writes the navmesh info's fixed part to the record bytes at `data` (`thiscall(this, data)`,
/// `RET 4`), the counterpart of [`load_fixed_part`]: each field is put in a local on the stack,
/// fixed up there with `00401080` when `00401500` is set, and copied out with `00401460`: the
/// word at +8, the word at +0 (first replaced by `0084e3a0` of the object at `+0x54` when there
/// is one and its answer differs; that call is made a second time for the value stored), the
/// word at +4 (first set to `0084e3a0` of the object at `+0x1c`), the word at `+0xc`, the three
/// words at `+0x10` (12 bytes). The data then continues at `data + 0x1c`: the object at `+0x58`,
/// when there is one, writes itself (`0069c4c0`) and the data moves on by the size `0069c460`
/// reports. Last comes the `float` at `+0x20`, copied into the local by `FLD`/`FSTP`.
pub fn save_fixed_part(e: &mut Engine, this: Ptr, data: u32) {
    let base = this.addr();
    // The locals: `[EBP-0x14]` at +0, `[EBP-0x10]` at +4 and the three words `[EBP-0xc]` to
    // `[EBP-4]` at +8.
    e.with_stack(0x14, |e, frame| {
        let word = frame.addr();
        let last = frame.addr() + 4;
        let point = frame.addr() + 8;
        let mut data = data;

        let value = e.mem.u32(base + 8);
        e.mem.set_u32(word, value);
        fix_up_if_set(e, word);
        typed_call!(
            crate::crt::FAMILY,
            0x0040_1460,
            crate::crt::mem::memcpy_wrapper(e, Ptr::new(data), Ptr::new(word), 4u32)
        );
        data = data.wrapping_add(4);

        if e.mem.u32(base + 0x54) != 0 {
            let owner = e.mem.u32(base + 0x54);
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, owner));
            if id != e.mem.u32(base) {
                let owner = e.mem.u32(base + 0x54);
                let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, owner));
                e.mem.set_u32(base, id);
            }
        }
        let value = e.mem.u32(base);
        e.mem.set_u32(word, value);
        fix_up_if_set(e, word);
        typed_call!(
            crate::crt::FAMILY,
            0x0040_1460,
            crate::crt::mem::memcpy_wrapper(e, Ptr::new(data), Ptr::new(word), 4u32)
        );
        data = data.wrapping_add(4);

        let object = e.mem.u32(base + 0x1c);
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, object));
        e.mem.set_u32(base + 4, id);
        let value = e.mem.u32(base + 4);
        e.mem.set_u32(word, value);
        fix_up_if_set(e, word);
        typed_call!(
            crate::crt::FAMILY,
            0x0040_1460,
            crate::crt::mem::memcpy_wrapper(e, Ptr::new(data), Ptr::new(word), 4u32)
        );
        data = data.wrapping_add(4);

        let value = e.mem.u32(base + 0xc);
        e.mem.set_u32(word, value);
        fix_up_if_set(e, word);
        typed_call!(
            crate::crt::FAMILY,
            0x0040_1460,
            crate::crt::mem::memcpy_wrapper(e, Ptr::new(data), Ptr::new(word), 4u32)
        );
        data = data.wrapping_add(4);

        for i in 0..3 {
            let value = e.mem.u32(base + 0x10 + 4 * i);
            e.mem.set_u32(point + 4 * i, value);
        }
        if e.call(SAVE_FLAG, &[]).u8() != 0 {
            for i in 0..3 {
                e.call(FIX_UP, &args![point + 4 * i, 0u32]);
            }
        }
        typed_call!(
            crate::crt::FAMILY,
            0x0040_1460,
            crate::crt::mem::memcpy_wrapper(e, Ptr::new(data), Ptr::new(point), 0xcu32)
        );
        data = data.wrapping_add(0xc);

        if e.mem.u32(base + 0x58) != 0 {
            let extra = e.mem.u32(base + 0x58);
            e.call(EXTRA_SAVE, &args![extra, data]);
            let extra = e.mem.u32(base + 0x58);
            data = e.call(EXTRA_SIZE, &args![extra]).u32().wrapping_add(data);
        }

        let value = x87_quiet_bits(e.mem.u32(base + 0x20));
        e.mem.set_u32(last, value);
        fix_up_if_set(e, last);
        typed_call!(
            crate::crt::FAMILY,
            0x0040_1460,
            crate::crt::mem::memcpy_wrapper(e, Ptr::new(data), Ptr::new(last), 4u32)
        );
    });
}

// Typed from 006b4e10
/// The byte count `006b4e80` writes (`thiscall(this)`, plain `RET`): a count word and 4 bytes
/// per element for each of the arrays at `+0x24`, `+0x34` and `+0x44` (`0044ddc0`).
pub fn connections_size(e: &mut Engine, this: Ptr) -> u32 {
    let mut size = 0u32;
    for array in [0x24, 0x34, 0x44] {
        size = size.wrapping_add(4);
        let count = typed_call!(
            leaf::FAMILY,
            0x0044_ddc0,
            leaf::word_at_8(e, this.addr() + array)
        );
        size = size.wrapping_add(count.wrapping_mul(4));
    }
    size
}

// Typed from 006b4e80
/// Writes the three arrays at `+0x24`, `+0x34` and `+0x44` to the record words at `out`
/// (`thiscall(this, out)`, `RET 4`), each word put in the local `[EBP-0x1c]` and fixed up there
/// (`00401080`) when `00401500` is set. For each array its count (`0044ddc0`) comes first. The
/// first two write one word per element: a local is constructed (`0042fb00`), filled by the
/// element's `00690860`, and when that answers true the word is `0084e3a0` of the local's object
/// (`00559450`); otherwise the slot is left as it is (the output still moves on); then the local
/// is destroyed (`0042fa40`). The third writes, per element, 0 for a null element and `0084e3a0`
/// of the element otherwise.
pub fn save_connections(e: &mut Engine, this: Ptr, out: u32) {
    let base = this.addr();
    // The locals: `[EBP-0x2c]` at +0, `[EBP-0x24]` at +8, `[EBP-0x1c]` at +0x10.
    e.with_stack(0x14, |e, frame| {
        let value = frame.addr() + 0x10;
        let mut out = out;
        for (array, local) in [(0x24, frame.addr() + 8), (0x34, frame.addr())] {
            let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, base + array));
            e.mem.set_u32(value, count);
            put_word(e, value, out);
            out = out.wrapping_add(4);
            let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, base + array));
            let mut index = 0u32;
            while index < count {
                let slot = typed_call!(
                    leaf::FAMILY,
                    0x0087_7a30,
                    leaf::array_element(e, base + array, index)
                );
                let element = e.mem.u32(slot);
                typed_call!(
                    extra_data::FAMILY,
                    // `0042fb00`: constructs the 4-byte local.
                    0x0042_fb00,
                    arrays::navmesh_ptr_null(e, local)
                );
                if typed_call!(
                    FAMILY,
                    0x0069_0860,
                    navmesh_records::info_get_mesh(e, Ptr::new(element), Ptr::new(local))
                ) {
                    let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, local));
                    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, object));
                    e.mem.set_u32(value, id);
                    put_word(e, value, out);
                }
                out = out.wrapping_add(4);
                typed_call!(
                    extra_data::FAMILY,
                    // `0042fa40`: destroys the local.
                    0x0042_fa40,
                    arrays::navmesh_ptr_drop(e, local)
                );
                index += 1;
            }
        }
        let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, base + 0x44));
        e.mem.set_u32(value, count);
        put_word(e, value, out);
        out = out.wrapping_add(4);
        let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, base + 0x44));
        let mut index = 0u32;
        while index < count {
            let slot = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, base + 0x44, index)
            );
            let element = e.mem.u32(slot);
            if element == 0 {
                e.mem.set_u32(out, 0);
            } else {
                let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, element));
                e.mem.set_u32(value, id);
                put_word(e, value, out);
            }
            out = out.wrapping_add(4);
            index += 1;
        }
    });
}
