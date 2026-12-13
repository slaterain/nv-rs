//! `ContainerItemExtra` (Xbox PDB): the 0xc-byte extra a container entry or a leveled list entry
//! holds beside its form - an owner form (or a global, or a rank, the same word), and a health
//! multiplier. Its constructor, the loader and save of its `COED` chunk, the fix-up of the ids it
//! holds after a load (`InitItem`), the owner's global, and a container entry's `CNTO` save that
//! writes it.
//!
//! **Native.** The exe's order of work. The form's file, compile index and lookup, the C runtime's
//! dynamic cast and the chunk write are typed calls into their families; the form type, the
//! big-endian byte and the one-word leaves are read in place. What has no native body stays by
//! address: the file's chunk reads and its own byte order, the `COED` and `CNTO` swaps, the
//! default test and the warning printer.
//!
//! **Which thread.** Main (the file loads and saves run there). Floats: the health multiplier is
//! only moved, through the x87's load and store (a signalling NaN comes out quiet); no arithmetic.

use super::{tesform, FAMILY};
use crate::crt;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The `COED` and `CNTO` chunk signatures, as the words the exe compares and pushes.
const SIG_COED: u32 = 0x4445_4f43;
const SIG_CNTO: u32 = 0x4f54_4e43;
/// `__RTDynamicCast` and the RTTI type descriptors `.?AVTESForm@@` and `.?AVTESGlobal@@`.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_GLOBAL: u32 = 0x0118_3ad4;
/// The warning printer and its two messages.
const WARNING: u32 = 0x005b_5e40;
const MISSING_OWNER_MESSAGE: u32 = 0x0101_4168;
const MISSING_GLOBAL_MESSAGE: u32 = 0x0101_4100;
/// The target's byte order (`00401500` reads the byte at `011c54ba`).
const BIG_ENDIAN: u32 = 0x011c_54ba;
/// The file's current chunk, a chunk read (the byte order is the byte at +0x299, which
/// `00401680` reads), the `COED` and `CNTO` swaps and the default test.
const GET_TES_CHUNK: u32 = 0x0047_26b0;
const READ_BYTES: u32 = 0x0047_2890;
const FILE_BIG_ENDIAN: u32 = 0x299;
const SWAP_COED: u32 = 0x005a_6b10;
const SWAP_CNTO: u32 = 0x0046_2230;
const IS_DEFAULT: u32 = 0x0040_e9c0;
/// The extra's fields and size, the form type's byte and the global type.
const OWNER: u32 = 0;
const UNION: u32 = 4;
const HEALTH: u32 = 8;
const SIZE: u32 = 0xc;
const FORM_TYPE: u32 = 4;
const GLOBAL_TYPE: u32 = 0x2a;
/// The form's name, the virtual slot it answers with.
const SLOT_NAME: u32 = 0x130;

/// The form's type, the byte at +4 (`00401170`).
fn form_type(e: &Engine, form: u32) -> u32 {
    u32::from(e.mem.u8(form.wrapping_add(FORM_TYPE)))
}

/// An id's form: the id in `id_at` given `form`'s file's compile index, then looked up.
fn resolve(e: &mut Engine, form: u32, id_at: u32) -> u32 {
    let file = typed_call!(FAMILY, 0x0048_4e60, tesform::get_file(e, form, -1));
    typed_call!(
        FAMILY,
        0x0048_5d50,
        tesform::add_compile_index(e, id_at, file)
    );
    let id = e.mem.u32(id_at);
    typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, id))
}

/// Reports an id that did not resolve: the message, the id, `form`'s name (its slot 0x130) and
/// its form id.
fn report(e: &mut Engine, form: u32, message: u32, id: u32) {
    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
    let name = e.vcall(form, SLOT_NAME, &args![]).u32();
    e.call(WARNING, &args![message, id, name, form_id]);
}

// Typed from 0040e690
/// `ContainerItemExtra::ContainerItemExtra` (`thiscall`): no owner, no global or rank, a health
/// multiplier of 1.0. Answers `this`.
pub fn construct(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(this.wrapping_add(OWNER), 0);
    e.mem.set_u32(this.wrapping_add(UNION), 0);
    e.mem.set_u32(this.wrapping_add(HEALTH), 1.0f32.to_bits());
    this
}

// Typed from 0040e780
/// Loads the extra from `file` (`RET 4`): with a file whose next chunk (`TESFile::GetTESChunk`)
/// is `COED`, 0xc bytes are read into a stack copy, swapped (`005a6b10`) when the file says so
/// (`00401680`), and copied in (the multiplier through the x87's load and store, a signalling
/// NaN coming out quiet); true then, false otherwise.
pub fn load(e: &mut Engine, this: u32, file: u32) -> bool {
    if file == 0 || e.call(GET_TES_CHUNK, &args![file]).u32() != SIG_COED {
        return false;
    }
    e.with_stack(SIZE, |e, copy| {
        let copy = copy.addr();
        e.call(READ_BYTES, &args![file, copy, SIZE]);
        if e.mem.u8(file.wrapping_add(FILE_BIG_ENDIAN)) != 0 {
            e.call(SWAP_COED, &args![copy]);
        }
        for field in [OWNER, UNION] {
            let value = e.mem.u32(copy.wrapping_add(field));
            e.mem.set_u32(this.wrapping_add(field), value);
        }
        let health = x87_quiet_bits(e.mem.u32(copy.wrapping_add(HEALTH)));
        e.mem.set_u32(this.wrapping_add(HEALTH), health);
    });
    true
}

// Typed from 0040e7f0
/// `ContainerItemExtra::InitItem` (`thiscall(this, form)`, `RET 4`), `form` the form holding it:
/// an owner id gets the compile index of `form`'s file (`TESForm::GetFile(-1)`) and is looked up;
/// missing, it is reported (with the id, `form`'s name and form id). Without an owner the union
/// word is cleared; with an owner of form type 0x2a a global id in it that is not zero is
/// resolved the same way and cast to `TESGlobal`, a missing one reported.
pub fn init_item(e: &mut Engine, this: u32, form: u32) {
    e.with_stack(8, |e, locals| {
        let owner_at = locals.addr();
        let global_at = owner_at.wrapping_add(4);
        let owner = e.mem.u32(this.wrapping_add(OWNER));
        if owner != 0 {
            e.mem.set_u32(owner_at, owner);
            let found = resolve(e, form, owner_at);
            e.mem.set_u32(this.wrapping_add(OWNER), found);
            if e.mem.u32(this.wrapping_add(OWNER)) == 0 {
                let id = e.mem.u32(owner_at);
                report(e, form, MISSING_OWNER_MESSAGE, id);
            }
        }
        let owner = e.mem.u32(this.wrapping_add(OWNER));
        if owner == 0 {
            e.mem.set_u32(this.wrapping_add(UNION), 0);
        } else if form_type(e, owner) == GLOBAL_TYPE && e.mem.u32(this.wrapping_add(UNION)) != 0 {
            let global = e.mem.u32(this.wrapping_add(UNION));
            e.mem.set_u32(global_at, global);
            let found = resolve(e, form, global_at);
            let cast = typed_call!(
                crt::FAMILY,
                0x00ec_43fb,
                crt::rtti::rt_dyn_cast(e, found, 0, TYPE_TES_FORM, TYPE_TES_GLOBAL, 0)
            );
            e.mem.set_u32(this.wrapping_add(UNION), cast);
            if e.mem.u32(this.wrapping_add(UNION)) == 0 {
                let id = e.mem.u32(global_at);
                report(e, form, MISSING_GLOBAL_MESSAGE, id);
            }
        }
    });
}

// Typed from 0040e9f0
/// The owner's global: the union word when there is an owner of form type 0x2a, else 0.
pub fn global_of_owner(e: &mut Engine, this: u32) -> u32 {
    let owner = e.mem.u32(this.wrapping_add(OWNER));
    if owner != 0 && form_type(e, owner) == GLOBAL_TYPE {
        return e.mem.u32(this.wrapping_add(UNION));
    }
    0
}

// Typed from 0040e6c0
/// Saves the extra as a `COED` chunk unless it holds only its defaults (`0040e9c0`): a stack
/// record of the owner's form id (0 without an owner), the global's form id when there is one
/// ([`global_of_owner`]), else the union word as it is (0 without an owner), and the health
/// multiplier (through the x87's load and store, a signalling NaN coming out quiet). The record is
/// swapped (`005a6b10`) before and after `TESForm::__AddChunkData` when the target's byte order
/// needs it.
pub fn save(e: &mut Engine, this: u32) {
    if e.call(IS_DEFAULT, &args![this]).bool() {
        return;
    }
    e.with_stack(SIZE, |e, record| {
        let record = record.addr();
        let owner = e.mem.u32(this.wrapping_add(OWNER));
        let (owner_id, union) = if owner == 0 {
            (0, 0)
        } else {
            let owner_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, owner));
            let global = typed_call!(FAMILY, 0x0040_e9f0, global_of_owner(e, this));
            let union = if global == 0 {
                e.mem.u32(this.wrapping_add(UNION))
            } else {
                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, global))
            };
            (owner_id, union)
        };
        e.mem.set_u32(record, owner_id);
        e.mem.set_u32(record.wrapping_add(4), union);
        let health = x87_quiet_bits(e.mem.u32(this.wrapping_add(HEALTH)));
        e.mem.set_u32(record.wrapping_add(8), health);
        if e.mem.u8(BIG_ENDIAN) != 0 {
            e.call(SWAP_COED, &args![record]);
        }
        typed_call!(
            FAMILY,
            0x0048_5990,
            tesform::add_chunk_data(e, SIG_COED, record, SIZE)
        );
        if e.mem.u8(BIG_ENDIAN) != 0 {
            e.call(SWAP_COED, &args![record]);
        }
    });
}

// Typed from 00481310
/// Saves a container entry (the engine map names it `ContainerItemExtra::Save`, but `this` is the
/// entry: the count at +0, the form at +4, the `ContainerItemExtra*` at +8): a `CNTO` chunk of the
/// form's id and the count (swapped by `00462230` before and after `TESForm::__AddChunkData` when
/// the target's byte order needs it), then the extra's `COED` chunk ([`save`]) when there is one.
pub fn save_entry(e: &mut Engine, this: u32) {
    let count = e.mem.u32(this);
    let form = e.mem.u32(this.wrapping_add(4));
    e.with_stack(8, |e, record| {
        let record = record.addr();
        e.mem.set_u32(record.wrapping_add(4), count);
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
        e.mem.set_u32(record, form_id);
        if e.mem.u8(BIG_ENDIAN) != 0 {
            e.call(SWAP_CNTO, &args![record]);
        }
        typed_call!(
            FAMILY,
            0x0048_5990,
            tesform::add_chunk_data(e, SIG_CNTO, record, 8)
        );
        if e.mem.u8(BIG_ENDIAN) != 0 {
            e.call(SWAP_CNTO, &args![record]);
        }
    });
    let extra = e.mem.u32(this.wrapping_add(8));
    if extra != 0 {
        typed_call!(FAMILY, 0x0040_e6c0, save(e, extra));
    }
}
