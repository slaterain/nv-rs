//! Small save/load helpers of `fallout_misc`: the flag word of a form's save record
//! (`00840f70`, `00841120`), the save file's position reset (`00847db0`) and flag bit
//! (`00847d00`), a byte at an index (`00846de0`), the map item's constructor (`00865980`,
//! `008659a0`), an element read (`0084e320`), the save/load manager hand-off (`008467b0`),
//! the checked move (`008661e0`), the save buffer's growth (`008660b0`), the memory manager
//! start-up (`00866690`), the form id map's registry construction and destructor
//! (`00846b60`, `00846be0`), and the global-data blocks' save loop (`0084bb50`).
//!
//! Each function keeps the translation's body and call structure: a callee this family
//! already holds goes through `typed_call!`, the rest by address with `e.call`. Integer and
//! pointer work only: every function is exact.

use super::FAMILY;
use super::{global_data, refs, savegame_buffer};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

// Typed from 00846de0
/// The byte at `this + 0x44 + index` (the index's low byte only).
pub fn fn_00846de0(e: &mut Engine, this: Ptr, index: u8) -> u8 {
    e.mem.u8(this
        .addr()
        .wrapping_add(0x44)
        .wrapping_add(u32::from(index)))
}

/// The flag word `00847d00` changes (+0x244 of `this`).
const FLAGS: u32 = 0x244;
/// The bit it sets or clears.
const FLAG_BIT: u32 = 4;

// Typed from 00847d00
/// Sets (when `on` is non-zero) or clears bit 2 of the word at +0x244.
pub fn fn_00847d00(e: &mut Engine, this: Ptr, on: u8) {
    let address = this.addr().wrapping_add(FLAGS);
    let flags = e.mem.u32(address);
    if on != 0 {
        e.mem.set_u32(address, flags | FLAG_BIT);
    } else {
        e.mem.set_u32(address, flags & !FLAG_BIT);
    }
}

/// The two words `00847db0` clears (+0x0c and +0x10; a `BGSSaveGameBuffer`'s position and
/// debug overhead).
const POSITION: u32 = 0x0c;
const OVERHEAD: u32 = 0x10;

// Typed from 00847db0
/// Clears the words at +0x0c and +0x10.
pub fn fn_00847db0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr().wrapping_add(POSITION), 0);
    e.mem.set_u32(this.addr().wrapping_add(OVERHEAD), 0);
}

// Typed from 00841120
/// Clears the mask's bits, the upper half and (with `flag` and type 0x3B..=0x3C) bit 0x400
/// from the flag word in its own argument slot, then stores the word at `result`.
pub fn fn_00841120(
    e: &mut Engine,
    result: Ptr,
    flags: u32,
    mask: u32,
    form_type: i32,
    flag: u8,
) -> Ptr {
    /// `00562210` (`thiscall` on a flag word, one word: clears those bits).
    const CLEAR_BITS: u32 = 0x0056_2210;
    e.with_stack(8, |e, slots| {
        let flags_slot = slots.addr();
        let mask_slot = flags_slot + 4;
        e.mem.set_u32(flags_slot, flags);
        e.mem.set_u32(mask_slot, mask);
        let bits = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, mask_slot));
        e.call(CLEAR_BITS, &args![flags_slot, bits]);
        e.call(CLEAR_BITS, &args![flags_slot, 0xffff_0000u32]);
        if flag != 0 && (0x3b..=0x3c).contains(&form_type) {
            e.call(CLEAR_BITS, &args![flags_slot, 0x400u32]);
        }
        let value = e.mem.u32(flags_slot);
        e.mem.set_u32(result.addr(), value);
    });
    result
}

// Typed from 00865980
/// The map item's constructor: builds the value at +8 and answers `this`.
pub fn fn_00865980(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0086_59a0, fn_008659a0(e, this));
    this
}

// Typed from 008659a0
/// Constructs the sub-buffer value at +8 (`0044dee0`) and answers `this`.
pub fn fn_008659a0(e: &mut Engine, this: Ptr) -> Ptr {
    /// `0044dee0` (`thiscall`): clears the word at `this`.
    const SUB_BUFFER_CONSTRUCT: u32 = 0x0044_dee0;
    e.call(SUB_BUFFER_CONSTRUCT, &args![this.addr().wrapping_add(8)]);
    this
}

// Typed from 0084e320
/// The word at the address `006a7ad0` answers for `index`.
pub fn fn_0084e320(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    /// `006a7ad0` (`thiscall`, one word): the address of an element.
    const ELEMENT_ADDRESS: u32 = 0x006a_7ad0;
    let address = e.call(ELEMENT_ADDRESS, &args![this, index]).u32();
    e.mem.u32(address)
}

// Typed from 008467b0
/// Hands this object's words at +0 and +0x34 to `00850760` on the save/load manager, with
/// two zero words, and answers its result.
pub fn fn_008467b0(e: &mut Engine, this: Ptr) -> u32 {
    /// The save/load manager pointer.
    const SAVE_LOAD_MANAGER: u32 = 0x011d_e134;
    /// `00850760` (`thiscall`, `RET 0x10`).
    const MANAGER_CALL: u32 = 0x0085_0760;
    let first = e.mem.u32(this.addr());
    let second = e.mem.u32(this.addr().wrapping_add(0x34));
    let manager = e.global::<u32>(SAVE_LOAD_MANAGER);
    e.call(MANAGER_CALL, &args![manager, first, second, 0u32, 0u32])
        .u32()
}

// Typed from 008661e0
/// Forwards all four words to the executable's checked move routine.
pub fn checked_move_bytes(e: &mut Engine, destination: Ptr, capacity: u32, source: Ptr, size: u32) {
    e.call(0x00ec_7ce3, &args![destination, capacity, source, size]);
}

// Typed from 008660b0
/// Grows a save buffer by 0x10000 bytes; the mode callback's low byte suppresses the
/// allocation and the copy.
pub fn grow_save_buffer(e: &mut Engine, this: Ptr) {
    /// The manager's mode query (`thiscall`, a bool in AL).
    const SIMULATED: u32 = 0x0042_4940;
    /// The game's `operator new` and `operator delete`.
    const OPERATOR_NEW: u32 = 0x0040_1000;
    const OPERATOR_DELETE: u32 = 0x0040_1030;
    /// `memcpy` (destination, source, count).
    const MEMCPY: u32 = 0x0040_1460;
    let base = this.addr();
    let old_buffer = e.mem.u32(base.wrapping_add(4));
    let old_size = e.mem.u32(base.wrapping_add(8));
    e.mem
        .set_u32(base.wrapping_add(8), old_size.wrapping_add(0x10000));
    let state = e.mem.u32(0x011d_e134);
    if e.call(SIMULATED, &args![state]).u8() == 0 {
        let size = e.mem.u32(base.wrapping_add(8));
        let buffer = e.call(OPERATOR_NEW, &args![size]).u32();
        e.mem.set_u32(base.wrapping_add(4), buffer);
        if old_buffer != 0 {
            let destination = e.mem.u32(base.wrapping_add(4));
            e.call(MEMCPY, &args![destination, old_buffer, old_size]);
        }
        e.call(OPERATOR_DELETE, &args![old_buffer]);
    }
}

// Typed from 00866690
/// The allocator start-up: an 8-byte holder around a new 4-byte object, stored at
/// `011f6118`, then `00aa2020` and vtable slot +4 of `BSSystemUtility::QInstance()` with
/// three zero words.
pub fn fn_00866690(e: &mut Engine, _unused_this: Ptr) {
    /// `operator new(size)`.
    const OPERATOR_NEW: u32 = 0x0040_1000;
    /// The 4-byte object's constructor.
    const INNER_CONSTRUCT: u32 = 0x00aa_2230;
    /// The 8-byte holder's constructor.
    const HOLDER_CONSTRUCT: u32 = 0x00aa_21d0;
    /// The global the holder is stored in.
    const HOLDER_GLOBAL: u32 = 0x011f_6118;
    /// The next start-up step.
    const NEXT_STEP: u32 = 0x00aa_2020;
    /// `BSSystemUtility::QInstance`.
    const SYSTEM_UTILITY_INSTANCE: u32 = 0x00af_2640;
    let block = e.call(OPERATOR_NEW, &args![8u32]).u32();
    let holder = if block == 0 {
        0
    } else {
        let inner_block = e.call(OPERATOR_NEW, &args![4u32]).u32();
        let inner = if inner_block == 0 {
            0
        } else {
            e.call(INNER_CONSTRUCT, &args![inner_block]).u32()
        };
        e.call(HOLDER_CONSTRUCT, &args![block, inner]).u32()
    };
    e.set_global(HOLDER_GLOBAL, holder);
    e.call(NEXT_STEP, &[]);
    let utility = e.call(SYSTEM_UTILITY_INSTANCE, &[]).u32();
    e.vcall(utility, 4, &args![0u32, 0u32, 0u32]);
}

// Typed from 00846b60
/// Constructs both form id maps, clears the current index and reserves the null form id's
/// index. Answers `this`.
pub fn construct_form_id_registry(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    /// The map's constructor (`thiscall`: map, buckets).
    const MAP_CONSTRUCT: u32 = 0x006e_2080;
    e.call(MAP_CONSTRUCT, &args![this, buckets]);
    e.call(
        MAP_CONSTRUCT,
        &args![this.addr().wrapping_add(0x10), buckets],
    );
    e.mem.set_u32(this.addr().wrapping_add(0x20), 0);
    typed_call!(FAMILY, 0x0084_6c90, refs::get_or_add_index(e, this, 0));
    this
}

// Typed from 00846be0
/// The destructor of the two-map registry: empties both maps, then destroys the one at +0x10
/// and the one at +0.
pub fn fn_00846be0(e: &mut Engine, this: Ptr) {
    /// `00438af0` (`thiscall`): empties a map.
    const EMPTY_MAP: u32 = 0x0043_8af0;
    /// `006e2150` (`thiscall`): a map's destructor.
    const MAP_DESTRUCTOR: u32 = 0x006e_2150;
    e.call(EMPTY_MAP, &args![this]);
    e.call(EMPTY_MAP, &args![this.addr().wrapping_add(0x10)]);
    e.call(MAP_DESTRUCTOR, &args![this.addr().wrapping_add(0x10)]);
    e.call(MAP_DESTRUCTOR, &args![this]);
}

// Typed from 0084bb50
/// Saves the global data blocks `first..end` to `file`: for each index whose save fills the
/// buffer, the index and the buffer go to the file and the buffer's position is reset.
/// Answers how many blocks were saved.
pub fn fn_0084bb50(e: &mut Engine, file: Ptr, first: u32, end: u32) -> u32 {
    /// `SaveGameDataToFileFunction` (file, source, size).
    const SAVE_DATA_TO_FILE: u32 = 0x0084_5d00;
    /// Size of a `BGSSaveGameBuffer`.
    const SAVE_GAME_BUFFER_SIZE: u32 = 0x14;
    e.with_stack(8 + SAVE_GAME_BUFFER_SIZE, |e, frame| {
        let index = frame.addr();
        let buffer = frame.addr() + 8;
        let mut saved = 0u32;
        typed_call!(
            FAMILY,
            0x0086_5bd0,
            savegame_buffer::construct(e, Ptr::new(buffer))
        );
        e.mem.set_u32(index, first);
        while e.mem.u32(index) < end {
            let current = e.mem.u32(index);
            let saved_block = typed_call!(
                FAMILY,
                0x0084_bcd0,
                global_data::bgs_save_load_global_data_save_global_data(e, current, buffer)
            );
            if saved_block {
                e.call(SAVE_DATA_TO_FILE, &args![file, index, 4u32]);
                typed_call!(
                    FAMILY,
                    0x0086_5c40,
                    savegame_buffer::save(e, Ptr::new(buffer), file)
                );
                typed_call!(FAMILY, 0x0084_7db0, fn_00847db0(e, Ptr::new(buffer)));
                saved = saved.wrapping_add(1);
            }
            let next = e.mem.u32(index).wrapping_add(1);
            e.mem.set_u32(index, next);
        }
        typed_call!(
            FAMILY,
            0x0086_5c10,
            savegame_buffer::destruct(e, Ptr::new(buffer))
        );
        saved
    })
}

// Typed from 00840f70
/// Builds a flag word for a form on the stack: for note and actor form types, whether the id is
/// above `0xFEFFFFFF` and (when its cell is loaded) the location bits kept from `this`; for type
/// 0x47 bit 0x40000000. Stores it over `*this` and answers whether it is not 0 or the id was
/// high.
pub fn fn_00840f70(e: &mut Engine, this: Ptr, form: Ptr) -> bool {
    /// The form's type byte.
    const FORM_TYPE: u32 = 0x0040_1170;
    /// Clears a word, ORs bits into it.
    const WORD_CLEAR: u32 = 0x0044_dee0;
    const WORD_SET_BITS: u32 = 0x0084_1100;
    /// Whether any of the bits is set.
    const ANY_BITS: u32 = 0x0042_80f0;
    /// The data handler and its form id test.
    const DATA_HANDLER: u32 = 0x011c_3f2c;
    const IS_HIGH_FORM_ID: u32 = 0x0046_9860;
    /// Whether the form's cell is loaded.
    const REFERENCE_CELL_LOADED: u32 = 0x0057_b790;
    let form_type = e.call(FORM_TYPE, &args![form]).u32();
    e.with_stack(4, |e, word| {
        e.call(WORD_CLEAR, &args![word]);
        let mut high_id = false;
        let copy_bits = |e: &mut Engine, bits: u32| {
            if e.call(ANY_BITS, &args![this, bits]).bool() {
                e.call(WORD_SET_BITS, &args![word, bits]);
            }
        };
        match form_type.wrapping_sub(0x3a) {
            0..=6 | 0x2f => {
                let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
                let handler: u32 = e.global(DATA_HANDLER);
                if e.call(IS_HIGH_FORM_ID, &args![handler, id]).bool() {
                    high_id = true;
                }
                if e.call(REFERENCE_CELL_LOADED, &args![form]).bool() {
                    copy_bits(e, 0x1000_0000);
                    copy_bits(e, 0x0800_0000);
                }
                if (0x3b..=0x3c).contains(&(form_type as i32)) {
                    copy_bits(e, 0x0004_0000);
                }
            }
            0xd => copy_bits(e, 0x4000_0000),
            _ => {}
        }
        let value = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, word));
        e.mem.set_u32(this.addr(), value);
        e.mem.u32(this.addr()) != 0 || high_id
    })
}

/// This module's functions, by exe address.
pub fn funcs() -> Vec<(u32, engine_core::abi::AbiFn)> {
    use engine_core::entry;
    vec![
        entry!(0x0084_0f70, fn_00840f70(Ptr, Ptr) -> bool),
        entry!(0x0084_6de0, fn_00846de0(Ptr, u8) -> u8),
        entry!(0x0084_7d00, fn_00847d00(Ptr, u8)),
        entry!(0x0084_7db0, fn_00847db0(Ptr)),
        entry!(0x0084_1120, fn_00841120(Ptr, u32, u32, i32, u8) -> Ptr),
        entry!(0x0086_5980, fn_00865980(Ptr) -> Ptr),
        entry!(0x0086_59a0, fn_008659a0(Ptr) -> Ptr),
        entry!(0x0084_e320, fn_0084e320(Ptr, u32) -> u32),
        entry!(0x0084_67b0, fn_008467b0(Ptr) -> u32),
        entry!(0x0086_61e0, checked_move_bytes(Ptr, u32, Ptr, u32)),
        entry!(0x0086_60b0, grow_save_buffer(Ptr)),
        entry!(0x0086_6690, fn_00866690(Ptr)),
        entry!(0x0084_6b60, construct_form_id_registry(Ptr, u32) -> Ptr),
        entry!(0x0084_6be0, fn_00846be0(Ptr)),
        entry!(0x0084_bb50, fn_0084bb50(Ptr, u32, u32) -> u32),
    ]
}
