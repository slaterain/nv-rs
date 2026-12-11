//! The load screen type and the recipe classes (`run_005a7110`, `run_005a7400`):
//! `TESLoadScreenType`, `TESRecipeCategory` and `TESRecipe`.
//!
//! **Native.** The constructors run the base and member constructors by address, store the
//! vtables and set the fields; the destructors put the vtables back and destroy the members; the
//! deleting destructors free on bit 0. The record readers and writers call `TESForm`'s chunk
//! functions (this family's typed calls) and keep the vtable slots; the copy and compare use
//! `__RTDynamicCast` by address and `TESForm`'s component copy and compare (this family's). The
//! load screen type's 0x58-byte data is swapped word by word in the exe's order.
//!
//! **Which thread.** Main and the loaders' threads. Floats: none (the words are moved).

use super::{conditions, tesform, FAMILY};
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet;
use engine_core::{args, typed_call, Engine, Ptr};

/// `TESLoadScreenType`'s vtable (stored by its constructor and destructor).
const LOAD_SCREEN_VTABLE: u32 = 0x0103_6854;
/// `TESRecipeCategory`'s and `TESRecipe`'s vtables.
const CATEGORY_VTABLE: u32 = 0x0103_69dc;
const CATEGORY_COMPONENT_VTABLE: u32 = 0x0103_69c8;
const RECIPE_VTABLE: u32 = 0x0103_6b2c;
const RECIPE_COMPONENT_VTABLE: u32 = 0x0103_6b18;
/// `__RTDynamicCast` (cdecl), the `TESForm` source type descriptor, the load screen type's and
/// the recipe category's targets.
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const CAST_SOURCE: u32 = 0x0118_3028;
const LOAD_SCREEN_TYPE: u32 = 0x0118_6110;
const CATEGORY_TYPE: u32 = 0x0118_6490;
/// The file's actual chunk size (+0x25C), its byte-swapped byte (+0x299) and the runtime's
/// byte-order flag (`011c54ba`): the one-line bodies `00401660`, `00401680` and `00401500`, done
/// here in place.
const FILE_CHUNK_SIZE: u32 = 0x25c;
const FILE_SWAPPED: u32 = 0x299;
const BIG_ENDIAN: u32 = 0x011c_54ba;
/// The copy and compare helpers (`00401460`, `_memcmp` `00ec4835`).
const COPY_BYTES: u32 = 0x0040_1460;
const COMPARE_BYTES: u32 = 0x00ec_4835;
/// The load screen type's data size at +0x18 and the words `005a7400` swaps, in order.
const LOAD_SCREEN_SIZE: u32 = 0x58;
const SWAPPED_WORDS: [u32; 22] = [
    0x28, 0x10, 4, 8, 0x14, 0xc, 0x1c, 0x20, 0x24, 0x38, 0x2c, 0x30, 0x3c, 0x34, 0x44, 0x48, 0x4c,
    0x50, 0, 0x18, 0x40, 0x54,
];

// Typed from 005a7110
/// Whether the list at +0x2C is empty (`008256d0`; its `EAX` passed on).
pub fn list_empty(e: &mut Engine, this: Ptr) -> u32 {
    u32::from(typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, this.addr() + 0x2c)
    ))
}

// Typed from 005a7130
/// The word at +0x18 of the object at +0x34, or 0 when there is none.
pub fn object_word(e: &mut Engine, this: Ptr) -> u32 {
    let object = e.mem.u32(this.addr() + 0x34);
    if object == 0 {
        0
    } else {
        e.mem.u32(object.wrapping_add(0x18))
    }
}

// Typed from 005a7160
/// `TESLoadScreenType`'s constructor: `TESForm`'s constructor, the vtable, the data at +0x18
/// constructed and the form type 0x6e. Answers `this`.
pub fn load_screen_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(FAMILY, 0x0048_3370, tesform::construct(e, base));
    e.mem.set_u32(base, LOAD_SCREEN_VTABLE);
    typed_call!(
        FAMILY,
        0x005a_71d0,
        data_construct(e, Ptr::new(base + 0x18))
    );
    e.call(0x004f_15a0, &args![this, 0x6eu32]);
    this
}

// Typed from 005a72a0
/// The scalar deleting destructor shape of `TESLoadScreenType`: the destructor `005a72d0`, then
/// the block freed on bit 0 of `flags`. Answers `this`.
pub fn load_screen_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x005a_72d0, load_screen_destruct(e, this));
    if flags & 1 != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 005a72d0
/// `TESLoadScreenType`'s destructor body: the vtable back, then `TESForm`'s destructor.
pub fn load_screen_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), LOAD_SCREEN_VTABLE);
    typed_call!(FAMILY, 0x0048_3630, tesform::destructor(e, this.addr()));
}

// Typed from 005a71d0
/// `TESLoadScreenType`'s data constructor: the two blocks at +4 and +0x2C (`005a7220`), then 0
/// at +0, 4 at +0x50 and 3 at +0x54. Answers `this`.
pub fn data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(FAMILY, 0x005a_7220, block_defaults(e, Ptr::new(base + 4)));
    typed_call!(
        FAMILY,
        0x005a_7220,
        block_defaults(e, Ptr::new(base + 0x2c))
    );
    e.mem.set_u32(base, 0);
    e.mem.set_u32(base + 0x50, 4);
    e.mem.set_u32(base + 0x54, 3);
    this
}

// Typed from 005a7220
/// Default values of a 0x28-byte block: four zero words, 0.0 at +0x10, 6 at +0x14, the float at
/// `01023cd8` at +0x18, +0x1C and +0x20 and 1 at +0x24. Answers `this`.
pub fn block_defaults(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    for offset in [0u32, 4, 8, 0xc] {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_f32(base + 0x10, 0.0);
    e.mem.set_u32(base + 0x14, 6);
    for offset in [0x18u32, 0x1c, 0x20] {
        let value = e.global::<f32>(0x0102_3cd8);
        e.mem.set_f32(base + offset, x87_quiet(value));
    }
    e.mem.set_u32(base + 0x24, 1);
    this
}

// Typed from 005a7400
/// Swaps the 22 words of `TESLoadScreenType`'s 0x58-byte data at `this` (`00401080(word, 0)` on
/// each, in the exe's order).
pub fn swap_load_screen_data(e: &mut Engine, this: Ptr) {
    for offset in SWAPPED_WORDS {
        let at = this.addr() + offset;
        let word = e.mem.u32(at);
        e.mem.set_u32(at, word.swap_bytes());
    }
}

// Typed from 005a7630
/// `TESLoadScreenType`'s record writer: `StartForm`, the 0x58 bytes at +0x18 as `__SaveData`,
/// swapped before and after when `00401500` answers true, then `CloseForm`.
pub fn load_screen_save(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    typed_call!(FAMILY, 0x0048_55a0, tesform::start_form(e, base));
    if e.mem.u8(BIG_ENDIAN) != 0 {
        typed_call!(
            FAMILY,
            0x005a_7400,
            swap_load_screen_data(e, Ptr::new(base + 0x18))
        );
    }
    typed_call!(
        FAMILY,
        0x0048_5e20,
        tesform::save_data_chunk(e, base, base + 0x18, LOAD_SCREEN_SIZE)
    );
    if e.mem.u8(BIG_ENDIAN) != 0 {
        typed_call!(
            FAMILY,
            0x005a_7400,
            swap_load_screen_data(e, Ptr::new(base + 0x18))
        );
    }
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, base));
}

// Typed from 005a7690
/// `TESLoadScreenType`'s copy (`RET 4`: the source form): nothing without the cast, otherwise
/// the 0x58 bytes at +0x18 copied and `TESForm::CopyAllComponents` given the uncast source.
pub fn load_screen_copy(e: &mut Engine, this: Ptr, source: u32) {
    let base = this.addr();
    let other = e
        .call(
            DYNAMIC_CAST,
            &args![source, 0u32, CAST_SOURCE, LOAD_SCREEN_TYPE, 0u32],
        )
        .u32();
    if other == 0 {
        return;
    }
    e.call(
        COPY_BYTES,
        &args![base + 0x18, other + 0x18, LOAD_SCREEN_SIZE],
    );
    typed_call!(
        FAMILY,
        0x0048_51b0,
        tesform::copy_all_components(e, base, source)
    );
}

// Typed from 005a76f0
/// `TESLoadScreenType`'s compare (`RET 4`: the other form; true when they differ): true when the
/// cast fails or `_memcmp` of the 0x58 bytes at +0x18 (the other's through `00500940`) is not 0,
/// otherwise `TESForm::CompareAllComponents`.
pub fn load_screen_compare(e: &mut Engine, this: Ptr, form: u32) -> bool {
    let base = this.addr();
    let other = e
        .call(
            DYNAMIC_CAST,
            &args![form, 0u32, CAST_SOURCE, LOAD_SCREEN_TYPE, 0u32],
        )
        .u32();
    if other == 0 {
        return true;
    }
    let data = e.call(0x0050_0940, &args![other]).u32();
    if e.call(COMPARE_BYTES, &args![base + 0x18, data, LOAD_SCREEN_SIZE])
        .u32()
        != 0
    {
        return true;
    }
    typed_call!(
        FAMILY,
        0x0048_5270,
        tesform::compare_all_components(e, base, other)
    ) != 0
}

// Typed from 005a7770
/// A 16-bit sum starting at 0 with one term, `00484bf0(word)` (`RET 4`): that call's 16-bit
/// result.
pub fn one_term_sum(e: &mut Engine, this: Ptr, word: u32) -> u16 {
    let sum = 0u16;
    let term = e.call(0x0048_4bf0, &args![this, word]).u16();
    sum.wrapping_add(term)
}

// Typed from 005a77b0
/// `TESRecipeCategory`'s constructor: `TESForm`'s constructor, the vtables, the form type 0x6b
/// and the flag byte's bit 0 cleared (`005a7840(1)`). Answers `this`.
pub fn category_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(FAMILY, 0x0048_3370, tesform::construct(e, base));
    e.call(0x0040_2d00, &args![base + 0x18]);
    e.mem.set_u32(base, CATEGORY_VTABLE);
    e.mem.set_u32(base + 0x18, CATEGORY_COMPONENT_VTABLE);
    e.call(0x004f_15a0, &args![this, 0x6bu32]);
    typed_call!(FAMILY, 0x005a_7840, clear_flag_bits(e, this, 0x1));
    this
}

// Typed from 005a7c50
/// `TESRecipe`'s constructor: `TESForm`'s constructor, the vtables, the condition list at +0x34
/// and the three lists at +0x3C..+0x4C constructed, the form type 0x6a. Answers `this`.
pub fn recipe_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(FAMILY, 0x0048_3370, tesform::construct(e, base));
    e.call(0x0040_2d00, &args![base + 0x18]);
    e.mem.set_u32(base, RECIPE_VTABLE);
    e.mem.set_u32(base + 0x18, RECIPE_COMPONENT_VTABLE);
    typed_call!(FAMILY, 0x0068_0890, conditions::construct(e, base + 0x34));
    for offset in [0x3cu32, 0x44, 0x4c] {
        // The empty list's two words, `0096a2d0` done in place.
        e.mem.set_u32(base + offset, 0);
        e.mem.set_u32(base + offset + 4, 0);
    }
    e.call(0x004f_15a0, &args![this, 0x6au32]);
    this
}

// Typed from 005a7840
/// Clears the bits of `flags` (a byte) in the recipe category's flag byte at +0x24.
pub fn clear_flag_bits(e: &mut Engine, this: Ptr, flags: u8) {
    let value = e.mem.u8(this.addr() + 0x24);
    e.mem.set_u8(this.addr() + 0x24, value & !flags);
}

// Typed from 005a7870
/// The scalar deleting destructor shape of `TESRecipeCategory`: the destructor `005a78a0`, then
/// the block freed on bit 0. Answers `this`.
pub fn category_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x005a_78a0, category_destruct(e, this));
    if flags & 1 != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 005a7d10
/// `TESRecipe`'s scalar deleting destructor: the destructor body `005a7d40`, then the block
/// freed through `00401030` when bit 0 of `flags` is set. Answers `this`.
pub fn recipe_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x005a_7d40, recipe_destruct(e, this));
    if flags & 1 != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 005a7d40
/// `TESRecipe`'s destructor body: the vtables back, the recipe cleared (`005a80a0`), the lists
/// at +0x4C, +0x44 and +0x3C destroyed, the conditions at +0x34, the full name at +0x18 and the
/// `TESForm` base.
pub fn recipe_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, RECIPE_VTABLE);
    e.mem.set_u32(base + 0x18, RECIPE_COMPONENT_VTABLE);
    e.call(0x005a_80a0, &args![this]);
    for list in [0x4cu32, 0x44, 0x3c] {
        e.call(0x0046_ffb0, &args![base + list]);
    }
    e.call(0x0068_08b0, &args![base + 0x34]);
    e.call(0x0059_1300, &args![base + 0x18]);
    typed_call!(FAMILY, 0x0048_3630, tesform::destructor(e, base));
}

// Typed from 005a78a0
/// `TESRecipeCategory`'s destructor body: the vtables back, the full name at +0x18 destroyed and
/// the `TESForm` base.
pub fn category_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, CATEGORY_VTABLE);
    e.mem.set_u32(base + 0x18, CATEGORY_COMPONENT_VTABLE);
    e.call(0x0059_1300, &args![base + 0x18]);
    typed_call!(FAMILY, 0x0048_3630, tesform::destructor(e, base));
}

// Typed from 005a7910
/// `TESRecipeCategory`'s record reader (`RET 4`: the `TESFile`): false unless the form type byte
/// is 0x6B; otherwise `LoadForm`, `00484ab0(0)` and each chunk: `EDID`, `OBND`, `FULL` and `DATA`
/// (one byte at +0x24, then `00483710` on it when the file asks for swapped words). True.
pub fn category_load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    let form_type = e.call(0x0047_2660, &args![file]).u8();
    if form_type != 0x6b {
        return false;
    }
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x0048_5110,
        tesform::load_form(e, base, file.addr())
    );
    typed_call!(FAMILY, 0x0048_4ab0, tesform::set_flag_8(e, base, false));
    loop {
        let chunk = e.call(0x0047_26b0, &args![file]).u32();
        if chunk == 0 {
            break;
        }
        match chunk {
            // OBND
            0x444e_424f => {
                e.vcall(base, 0xe0, &args![file]);
            }
            // DATA
            0x4154_4144 => {
                typed_call!(
                    FAMILY,
                    0x0048_61f0,
                    tesform::load_data(e, base, file.addr(), base + 0x24, 1)
                );
                if e.mem.u8(file.addr() + FILE_SWAPPED) != 0 {
                    e.call(0x0048_3710, &args![base + 0x24]);
                }
            }
            // EDID
            0x4449_4445 => {
                let size = e.mem.u32(file.addr() + FILE_CHUNK_SIZE);
                e.with_stack((size.wrapping_add(15) & !15).max(16), |e, text| {
                    e.call(0x0047_2890, &args![file, text, 0x200u32]);
                    e.vcall(base, 0x134, &args![text]);
                });
            }
            // FULL
            0x4c4c_5546 => {
                let full = if this.is_null() { 0 } else { base + 0x18 };
                e.call(0x0048_7050, &args![full, file]);
            }
            _ => {}
        }
        if !e.call(0x0047_26f0, &args![file]).bool() {
            break;
        }
    }
    true
}

// Typed from 005a7a90
/// `TESRecipeCategory`'s record writer: `StartForm`, the full name at +0x18 saved, the flag
/// byte at +0x24 as one `__SaveData` byte (swapped by `00483710` before and after when
/// `00401500` answers true), then `CloseForm`.
pub fn category_save(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    typed_call!(FAMILY, 0x0048_55a0, tesform::start_form(e, base));
    e.call(0x0048_7010, &args![base + 0x18]);
    if e.mem.u8(BIG_ENDIAN) != 0 {
        e.call(0x0048_3710, &args![base + 0x24]);
    }
    typed_call!(
        FAMILY,
        0x0048_5e20,
        tesform::save_data_chunk(e, base, base + 0x24, 1u32)
    );
    if e.mem.u8(BIG_ENDIAN) != 0 {
        e.call(0x0048_3710, &args![base + 0x24]);
    }
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, base));
}

// Typed from 005a7be0
/// Constructor of a recipe's 8-byte entry: `00537e90(0)` on it. Answers `this`.
pub fn recipe_entry_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(0x0053_7e90, &args![this, 0u32]);
    this
}

// Typed from 005a7b00
/// `TESRecipeCategory`'s copy (`RET 4`: the source form): nothing without the cast, otherwise
/// the byte at +0x24 copied and `TESForm::CopyAllComponents` given the uncast source.
pub fn category_copy(e: &mut Engine, this: Ptr, source: u32) {
    let base = this.addr();
    let other = e
        .call(
            DYNAMIC_CAST,
            &args![source, 0u32, CAST_SOURCE, CATEGORY_TYPE, 0u32],
        )
        .u32();
    if other == 0 {
        return;
    }
    e.call(COPY_BYTES, &args![base + 0x24, other + 0x24, 1u32]);
    typed_call!(
        FAMILY,
        0x0048_51b0,
        tesform::copy_all_components(e, base, source)
    );
}

// Typed from 005a7b60
/// `TESRecipeCategory`'s compare (`RET 4`: the other form; true when they differ): true when the
/// cast fails or `_memcmp` of the byte at +0x24 (the other's through `00430830`) is not 0,
/// otherwise `TESForm::CompareAllComponents`.
pub fn category_compare(e: &mut Engine, this: Ptr, form: u32) -> bool {
    let base = this.addr();
    let other = e
        .call(
            DYNAMIC_CAST,
            &args![form, 0u32, CAST_SOURCE, CATEGORY_TYPE, 0u32],
        )
        .u32();
    if other == 0 {
        return true;
    }
    let data = e.call(0x0043_0830, &args![other]).u32();
    if e.call(COMPARE_BYTES, &args![base + 0x24, data, 1u32]).u32() != 0 {
        return true;
    }
    typed_call!(
        FAMILY,
        0x0048_5270,
        tesform::compare_all_components(e, base, other)
    ) != 0
}

// Typed from 005a7c00
/// Whether two objects differ (`RET 4`: the other): true when `00559450` or `00726070` (both
/// thiscall, no stack words) answers differently for them.
pub fn words_differ(e: &mut Engine, this: Ptr, other: u32) -> bool {
    let mine = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, this));
    if mine != typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, other)) {
        return true;
    }
    let mine = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
    mine != typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, other))
}
