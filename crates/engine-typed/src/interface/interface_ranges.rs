//! The unnamed ranges of the interface unit (`fallout/interface/run_*` in engine-fallout-interface)
//! native: the small helpers, getters, constructors and destructors the compiler emitted between
//! the named interface functions. The exe's work in its order; calls to functions no family types
//! stay calls by address, this family's functions are called through `typed_call!`, and the plain
//! reads and stores the exe makes are done here with no call ([`in_place`]).
//!
//! **Floats.** The menus run on the main thread ([`Threads::Main`]): plain `f32` where a value is
//! only copied or compared, and the x87 helpers where the exe's `FLD`/`FSTP` steps matter (a
//! signalling NaN quieted by a load/store pair).

use crate::crt;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::Ptr;

/// The addresses this module does in place (their calls are left out of the differential tests).
pub const IN_PLACE: &[u32] = &[
    0x0040_37b0, // BSString's constructor
    0x0040_3d30, // memset
    0x0040_8da0, // a string's text
    0x0041_8900, // a sound handle's copy
    0x0041_a250, // a sound handle's default constructor
    0x0043_c4b0, // the default texture setting
    0x0044_ddc0, // the word at +8
    0x0048_3710, // an empty destructor
    0x004b_7210, // the manager singleton
    0x0055_9450, // the word at +0
    0x005a_e380, // a list's count
    0x0063_3c90, // a smart pointer's constructor
    0x0068_15c0, // a word's own address
    0x0072_6070, // the word at +4
    0x007a_f430, // the word at +0x20
    0x0093_73f0, // the manager's ready byte
    0x0096_11e0, // the word at +0x18
    0x0096_a2d0, // an 8-byte list's constructor
    0x00a1_c4a0, // the Menu base constructor
];

/// The plain reads and stores the exe makes that the interface family does in place: the
/// differential tests leave their calls out of the translation's.
pub mod in_place {
    use super::*;
    use crate::interface::interface_cpp::in_place as cpp;
    use crate::interface::menu_manager;

    pub use crate::interface::interface_cpp::in_place::{manager, menu_by_class, setting_text};

    /// `00408da0`: the exe's empty string (`01011584`).
    pub const EMPTY_TEXT: u32 = 0x0101_1584;
    /// `0043c4b0`: the default texture setting.
    pub const DEFAULT_TEXTURE_SETTING: u32 = 0x011f_4748;
    /// `00453a70`: the `BSAudio` instance.
    pub const AUDIO_INSTANCE: u32 = 0x011f_6d98;

    /// `00408da0`: the text of the string at `at + 4`, [`EMPTY_TEXT`] when it has none.
    #[inline]
    pub fn string_text(e: &Engine, at: u32) -> u32 {
        let text = e.mem.u32(at.wrapping_add(4));
        if text == 0 {
            EMPTY_TEXT
        } else {
            text
        }
    }

    /// `00418900`: a `BSSoundHandle` copied (the id at +0, the assume byte at +4, the state at +8).
    #[inline]
    pub fn sound_handle_copy(e: &mut Engine, to: u32, from: u32) {
        let id = e.mem.u32(from);
        e.mem.set_u32(to, id);
        let assume = e.mem.u8(from.wrapping_add(4));
        e.mem.set_u8(to.wrapping_add(4), assume);
        let state = e.mem.u32(from.wrapping_add(8));
        e.mem.set_u32(to.wrapping_add(8), state);
    }

    /// `0041a250`: a `BSSoundHandle`'s default constructor (id -1, no assume, state 0).
    #[inline]
    pub fn sound_handle_default(e: &mut Engine, at: u32) {
        e.mem.set_u32(at, 0xffff_ffff);
        e.mem.set_u8(at.wrapping_add(4), 0);
        e.mem.set_u32(at.wrapping_add(8), 0);
    }

    /// `00483710`: an empty destructor.
    #[inline]
    pub fn empty(_e: &mut Engine, _at: u32) {}

    /// `005ae380`: the number of the list's nodes whose item is not null.
    #[inline]
    pub fn list_count(e: &Engine, list: u32) -> i32 {
        let mut count = 0;
        let mut node = list;
        while node != 0 {
            if e.mem.u32(node.wrapping_add(8)) != 0 {
                count += 1;
            }
            node = e.mem.u32(node.wrapping_add(4));
        }
        count
    }

    /// `00633c90`: a smart pointer made from `pointer`: stored, and a reference added to the object
    /// when it is not null (`0040f6e0`'s interlocked increment of the count at +4, done here as the
    /// one thread's plain increment).
    #[inline]
    pub fn pointer_init(e: &mut Engine, at: u32, pointer: u32) {
        e.mem.set_u32(at, pointer);
        if pointer != 0 {
            let count = e.mem.u32(pointer.wrapping_add(4));
            e.mem
                .set_u32(pointer.wrapping_add(4), count.wrapping_add(1));
        }
    }

    /// `0096a2d0`: an 8-byte list's constructor (two zero words).
    #[inline]
    pub fn empty_list(e: &mut Engine, at: u32) {
        menu_manager::empty_list(e, at);
    }

    /// `00a1c4a0`: the `Menu` base constructor.
    #[inline]
    pub fn menu_base(e: &mut Engine, at: u32) {
        menu_manager::menu_base(e, at);
    }

    /// `00401170`: a form's type byte at +4, zero-extended.
    #[inline]
    pub fn form_type(e: &Engine, form: u32) -> u32 {
        u32::from(e.mem.u8(form.wrapping_add(4)))
    }

    /// `00403e20`: an object's +4 field address, or a zeroed global float for null.
    pub const ZERO_FLOAT: u32 = 0x0120_2800;
    #[inline]
    pub fn setting_value_address(e: &mut Engine, setting: u32) -> u32 {
        if setting == 0 {
            e.set_global(ZERO_FLOAT, 0.0f32);
            ZERO_FLOAT
        } else {
            setting.wrapping_add(4)
        }
    }

    /// `004be180`: an armor's damage threshold float at +0x17c, as `ST0` holds it.
    #[inline]
    pub fn armor_damage_threshold(e: &Engine, form: u32) -> f64 {
        f64::from(e.mem.f32(form.wrapping_add(0x17c)))
    }

    /// `006317a0`: the address of a list node's item (the node plus 8, nothing read).
    #[inline]
    pub fn node_item_slot(_e: &Engine, node: u32) -> u32 {
        node.wrapping_add(8)
    }

    /// `00586150`: the menus root tile on the manager.
    #[inline]
    pub fn menus_root(e: &Engine, manager: u32) -> u32 {
        cpp::menus_root(e, manager)
    }

    /// `009373f0`: the manager's ready byte is set.
    #[inline]
    pub fn manager_ready(e: &Engine, manager: u32) -> bool {
        e.mem.u8(manager) != 0
    }

    /// `00403d30`: `memset` of `size` bytes.
    #[inline]
    pub fn memset(e: &mut Engine, at: u32, value: u8, size: u32) {
        for offset in 0..size {
            e.mem.set_u8(at.wrapping_add(offset), value);
        }
    }
}

/// `InterfaceManager::GetSingleton` (`004b7210`) and its ready byte (`009373f0`): done in place by
/// [`super::interface_cpp::in_place`]. They are listed there, so the tests leave them out.

/// The `Menu` constructor (`00a1c4a0`, `thiscall`), used by the menu constructors below.
/// `MemoryManager` free (`00401030`, cdecl) and `operator delete` (the same function).
const FREE: u32 = 0x0040_1030;
/// `` `eh vector constructor iterator' `` (`00ec782f`, stdcall: the array, the element size, the
/// count, the constructor and the destructor).
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
/// The trait id lookup by name (`00a00940`, cdecl: the name and -1).
const TRAIT_BY_NAME: u32 = 0x00a0_0940;
/// `__RTDynamicCast` (`00ec43fb`, cdecl: object, offset, source type, target type, by reference).
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// The player (`PlayerCharacter *`, `011dea3c`).
const PLAYER: u32 = 0x011d_ea3c;
/// `NiPointer`'s destructor (`0045cec0`, `thiscall`), its assignment (`0066b0d0`, `RET 4`) and its
/// constructor (`00633c90`, `RET 4`).
const NI_POINTER_DESTRUCT: u32 = 0x0045_cec0;
const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;
/// `BSSimpleArray`'s clear (`008454f0`, `thiscall`, one word).
const ARRAY_RELEASE: u32 = 0x0084_54f0;
/// `BSSoundHandle`'s constructor (`0041a250`).
/// `NiColorA`'s constructor (`00414430`, four floats).
const COLOR_A_CONSTRUCT: u32 = 0x0041_4430;
/// `BSStringT<char>`'s constructor (`004037b0`).
/// Member constructors of the menus: `007642f0` and `0096a2d0`.
const MEMBER_CONSTRUCT_007642F0: u32 = 0x0076_42f0;
/// The placement step (`006e6da0`, cdecl: the size and the address) and a 4-byte object's
/// constructor (`007613f0`).
const CONSTRUCT_007613F0: u32 = 0x0076_13f0;

// ---------------------------------------------------------------------------------------------------
// run_007001f0: `BGSMenuPacker` and a string helper.
// ---------------------------------------------------------------------------------------------------

/// `BSStringT<char>::StrCmp` (`00408a80`, `thiscall`, `RET 8`: the other text and a case flag).
const STRING_COMPARE: u32 = 0x0040_8a80;

// Typed from 007001f0
/// Unnamed (`thiscall`): of the two objects at +8 and +0xc, the word at +4 of the first when both
/// are there with equal words, or only the first is there; of the second when only it is there;
/// else 0.
pub fn fn_007001f0(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let first = e.mem.u32(base.wrapping_add(8));
    let second = e.mem.u32(base.wrapping_add(0xc));
    if first != 0
        && second != 0
        && e.mem.u32(first.wrapping_add(4)) == e.mem.u32(second.wrapping_add(4))
    {
        return e.mem.u32(first.wrapping_add(4));
    }
    if first != 0 && second == 0 {
        return e.mem.u32(first.wrapping_add(4));
    }
    if first == 0 && second != 0 {
        return e.mem.u32(second.wrapping_add(4));
    }
    0
}

// Typed from 00700270
/// Unnamed (`thiscall`, `RET 4`): the negation of `007002a0` on `this` with `argument`: 1 when its
/// answer is 0, else 0.
pub fn fn_00700270(e: &mut Engine, this: Ptr, argument: u32) -> bool {
    e.call(0x0070_02a0, &args![this, argument]).u8() == 0
}

// Typed from 007002a0
/// Unnamed (`thiscall`, `RET 4`): whether the string `this` equals `other` ignoring case
/// (`StrCmp(other, 1)` is 0).
pub fn fn_007002a0(e: &mut Engine, this: Ptr, other: u32) -> bool {
    e.call(STRING_COMPARE, &args![this, other, 1u32]).u32() == 0
}

// Typed from 007002d0
/// The `BGSMenuPacker` constructor (no PDB name; the Xbox PDB's `BGSMenuPacker` has `PackedMenus`
/// at +0 and `bPackFailed` at +0x21): constructs the packed-menu array (`00700480` with 0 and 1)
/// and clears `bPackFailed`. Returns `this`.
pub fn fn_007002d0(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(0x0070_0480, &args![this, 0u32, 1u32]);
    e.mem.set_u8(this.addr().wrapping_add(0x21), 0);
    this
}

// Typed from 00700300
/// The word at `this + 0x20` (through `00559450`; for a `BGSMenuPacker`, `dump_info_flag` and the
/// bytes after it).
pub fn fn_00700300(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.byte_add(0x20).addr())
}

// ---------------------------------------------------------------------------------------------------
// run_00700480: the `BGSMenuPacker`'s packed-menu array (`NiTPrimitiveArray`) and three records.
// ---------------------------------------------------------------------------------------------------

/// The virtual tables of `NiTPrimitiveArray<BGSMenuPacker::PackedMenu *>` and of its base
/// `NiTArray<BGSMenuPacker::PackedMenu *, ...>` (RTTI).
const PRIMITIVE_ARRAY_VTABLE: u32 = 0x0106_e8d4;
const ARRAY_VTABLE: u32 = 0x0106_e8dc;
/// `004ede70` (cdecl, one word): frees an array's block; `0096afc0` (cdecl, one word: the element
/// count): allocates one.
const FREE_BLOCK: u32 = 0x004e_de70;
const ALLOCATE_BLOCK: u32 = 0x0096_afc0;
/// Three 0x1c-byte records from `011d8830` (a byte at +0, words at +8 and +0xc, an object at
/// +0x10 reset by `0066b0d0`, `thiscall` with one word).
const RECORDS: u32 = 0x011d_8830;
const RECORD_RESET: u32 = 0x0066_b0d0;

// Typed from 00700480
/// Unnamed in the engine map: the `NiTPrimitiveArray<BGSMenuPacker::PackedMenu *>` constructor
/// (`thiscall`, two words: the size and the growth): the array constructor `00700560`, then its
/// own virtual table. Answers `this`.
pub fn fn_00700480(e: &mut Engine, this: Ptr, size: u32, growth: u32) -> Ptr {
    fn_00700560(e, this, crt::low_half(size), crt::low_half(growth));
    e.mem.set_u32(this.addr(), PRIMITIVE_ARRAY_VTABLE);
    this
}

// Typed from 007004b0
/// The `NiTPrimitiveArray<BGSMenuPacker::PackedMenu *>` scalar deleting destructor (`thiscall`,
/// `RET 4`): the destructor (`007004e0`), then the block freed (`00401030`) when bit 0 of `flags`
/// is set. Answers `this`.
pub fn fn_007004b0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x0070_04e0, fn_007004e0(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 007004e0
/// A forwarder: hands `this` to `00700500` (which stores the vtable `0106e8dc` at +0 and frees the
/// block held at +4).
pub fn fn_007004e0(e: &mut Engine, this: Ptr) {
    e.call(0x0070_0500, &args![this]);
}

// Typed from 00700500
/// Unnamed in the engine map: the `NiTArray<BGSMenuPacker::PackedMenu *, ...>` destructor body
/// (`thiscall`, no stack words): its virtual table, then the block at +4 freed (`004ede70`).
pub fn fn_00700500(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    let block = e.mem.u32(this.addr().wrapping_add(4));
    e.call(FREE_BLOCK, &args![block]);
}

// Typed from 00700530
/// The `NiTArray<BGSMenuPacker::PackedMenu *, ...>` scalar deleting destructor (`thiscall`,
/// `RET 4`): the destructor body (`00700500`), then the block freed when bit 0 of `flags` is set.
/// Answers `this`.
pub fn fn_00700530(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x0070_0500, fn_00700500(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 00700560
/// Unnamed in the engine map: the `NiTArray<BGSMenuPacker::PackedMenu *, ...>` constructor
/// (`thiscall`, two words, of which the low 16 bits count): its virtual table, the size at +8 and
/// the growth at +0xe, +0xa and +0xc cleared, and a block for `size` elements (`0096afc0`) at +4,
/// or 0 for size 0. Answers `this`.
pub fn fn_00700560(e: &mut Engine, this: Ptr, size: u16, growth: u16) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, ARRAY_VTABLE);
    e.mem.set_u16(base.wrapping_add(8), size);
    e.mem.set_u16(base.wrapping_add(0xe), growth);
    e.mem.set_u16(base.wrapping_add(0xa), 0);
    e.mem.set_u16(base.wrapping_add(0xc), 0);
    if size > 0 {
        let block = e.call(ALLOCATE_BLOCK, &args![u32::from(size)]).u32();
        e.mem.set_u32(base.wrapping_add(4), block);
    } else {
        e.mem.set_u32(base.wrapping_add(4), 0);
    }
    this
}

/// Clears the three records from `011d8830`: the byte at +0, the word at +8, the `float` at +0xc
/// (`FLDZ`/`FSTP`), and resets the object at +0x10 with 0.
fn clear_records(e: &mut Engine) {
    for index in 0..3u32 {
        let record = RECORDS.wrapping_add(index.wrapping_mul(0x1c));
        e.mem.set_u8(record, 0);
        e.mem.set_u32(record.wrapping_add(8), 0);
        e.mem.set_u32(record.wrapping_add(0xc), 0.0f32.to_bits());
        e.call(RECORD_RESET, &args![record.wrapping_add(0x10), 0u32]);
    }
}

// Typed from 007005d0
/// Unnamed in the engine map: clears `this` (+0 and +4) and the three records from `011d8830`
/// (`thiscall`, no stack words). Answers `this`.
pub fn fn_007005d0(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(this.addr().wrapping_add(4), 0);
    clear_records(e);
    this
}

// Typed from 00700650
/// Unnamed in the engine map: clears the three records from `011d8830` (`thiscall`, no stack
/// words; `this` is kept but never read).
pub fn fn_00700650(e: &mut Engine, _unused_this: Ptr) {
    clear_records(e);
}

// ---------------------------------------------------------------------------------------------------
// run_00701500: the inventory's hot-key models.
// ---------------------------------------------------------------------------------------------------

/// The function `00701500` calls on the member (`0045cec0`).
const CALLEE_0045CEC0: u32 = 0x0045_cec0;
/// The object at `011dea3c` whose inventory `00701520` walks.
const OWNER_011DEA3C: u32 = 0x011d_ea3c;
/// `InventoryChanges::GetInventoryChanges` (`004bf220`, cdecl, one word).
const GET_INVENTORY_CHANGES: u32 = 0x004b_f220;
/// `004bf4b0` (`thiscall` on the inventory: the hot key): a new copy of the item change with
/// that hot key, or 0.
const ITEM_WITH_HOT_KEY: u32 = 0x004b_f4b0;
/// `TESBipedModelForm::GetBipedTESModel` (`00481090`, cdecl: form, owner).
const GET_BIPED_MODEL: u32 = 0x0048_1090;
/// `__RTDynamicCast`'s type descriptors `.?AVTESBoundObject@@` (`01183108`) and
/// `.?AVTESModelTextureSwap@@` (`011831c4`).
const TYPE_TES_BOUND_OBJECT: u32 = 0x0118_3108;
const TYPE_TES_MODEL_TEXTURE_SWAP: u32 = 0x0118_31c4;
/// The model loader at `011c3b3c` and its release by name (`0045a5e0`, `thiscall`: the name).
const MODEL_LOADER_011C3B3C: u32 = 0x011c_3b3c;
const RELEASE_MODEL: u32 = 0x0045_a5e0;
/// The item change's scalar deleting destructor (`004459e0`, `thiscall`: flags).
const ITEM_DELETE: u32 = 0x0044_59e0;

// Typed from 00701500
/// Thin wrapper: calls `0045cec0` with `ECX` = `this + 0x18` and passes on nothing (the callee
/// returns no value).
pub fn fn_00701500(e: &mut Engine, this: Ptr) {
    e.call(CALLEE_0045CEC0, &args![this.byte_add(0x18)]);
}

// Typed from 00701520
/// Unnamed in the engine map (`thiscall`, no stack words; `this` is not read): for each hot key 0
/// to 7 of the inventory of the object at `011dea3c`, takes the item change with that hot key
/// (`004bf4b0`); when it has a form, finds its model (`GetBipedTESModel(form, owner)`, else the form
/// cast from `TESBoundObject` to `TESModelTextureSwap`) and, when there is one, releases the model
/// named by its vtable slot +0x14 from the model loader at `011c3b3c`. Every item change found is
/// deleted (`004459e0` with 1).
pub fn fn_00701520(e: &mut Engine, _unused_this: Ptr) {
    let owner = e.mem.u32(OWNER_011DEA3C);
    let inventory = e.call(GET_INVENTORY_CHANGES, &args![owner]).u32();
    for hot_key in 0..8u32 {
        let item = e.call(ITEM_WITH_HOT_KEY, &args![inventory, hot_key]).u32();
        if item != 0 && e.mem.u32(item.wrapping_add(8)) != 0 {
            let owner = e.mem.u32(OWNER_011DEA3C);
            let form = e.mem.u32(item.wrapping_add(8));
            let mut model = e.call(GET_BIPED_MODEL, &args![form, owner]).u32();
            if model == 0 {
                let form = e.mem.u32(item.wrapping_add(8));
                model = e
                    .call(
                        DYNAMIC_CAST,
                        &args![
                            form,
                            0u32,
                            TYPE_TES_BOUND_OBJECT,
                            TYPE_TES_MODEL_TEXTURE_SWAP,
                            0u32
                        ],
                    )
                    .u32();
            }
            if model != 0 {
                let name = e.vcall(model, 0x14, &args![]).u32();
                let loader = e.mem.u32(MODEL_LOADER_011C3B3C);
                e.call(RELEASE_MODEL, &args![loader, name]);
            }
        }
        if item != 0 {
            e.call(ITEM_DELETE, &args![item, 1u32]);
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// run_007021b0: a vector deleting destructor of 8-byte holders.
// ---------------------------------------------------------------------------------------------------

/// `` `eh vector destructor iterator' `` (`00ec5fce`, stdcall: the array, the element size, the
/// count and the destructor).
const VECTOR_DESTRUCTOR_ITERATOR: u32 = 0x00ec_5fce;

// Typed from 007021b0
/// The `` `vector deleting destructor' `` of the 8-byte holders `00702220` destroys (`thiscall`,
/// `RET 4`). With bit 1 of `flags`: destroys the array's elements (their count is the word before
/// it) and frees the block from that count word when bit 0 is set, answering that address;
/// otherwise `00702220` on the one object, freed with bit 0, answering `this`.
pub fn fn_007021b0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let base = this.addr();
    if flags & 2 != 0 {
        let count = e.mem.u32(base.wrapping_sub(4));
        e.call(
            VECTOR_DESTRUCTOR_ITERATOR,
            &args![base, 8u32, count, 0x0070_2220u32],
        );
        if flags & 1 != 0 {
            e.call(FREE, &args![base.wrapping_sub(4)]);
        }
        return Ptr::new(base.wrapping_sub(4));
    }
    typed_call!(super::FAMILY, 0x0070_2220, fn_00702220(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![base]);
    }
    this
}

// Typed from 00702220
/// Frees the block the word at `+0` points to (`ECX`, no stack words): `operator delete`
/// (`00401030`) on it, the pointer itself left as it is.
pub fn fn_00702220(e: &mut Engine, this: Ptr) {
    let block = e.mem.u32(this.addr());
    e.call(FREE, &args![block]);
}

// ---------------------------------------------------------------------------------------------------
// run_00704370 and run_007043c0: a Pip-Boy getter and the map menu's flag.
// ---------------------------------------------------------------------------------------------------

// Typed from 00704370
/// A getter: the word at +0x174 of `this` (`ECX`). Which class and field it reads is not confirmed
/// (the unit is an unnamed range of the interface code).
pub fn fn_00704370(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x174))
}

/// The map menu singleton (`011da368`).
const MAP_MENU: u32 = 0x011d_a368;
/// `0079b430` (cdecl, one word; `mapmenu.cpp`).
const MAP_MENU_0079B430: u32 = 0x0079_b430;

// Typed from 007043c0
/// Unnamed in the engine map (`cdecl`, no words): answers false (`AL` = 0; the rest of `EAX` is not
/// set). Its callers pass words it does not read.
pub fn fn_007043c0(_e: &mut Engine) -> bool {
    false
}

/// Whether there is an interface manager and its ready byte is set.
fn manager_ready(e: &mut Engine) -> bool {
    if in_place::manager(e) == 0 {
        return false;
    }
    let manager = in_place::manager(e);
    in_place::manager_ready(e, manager)
}

// Typed from 007043d0
/// Unnamed (no words): with the interface manager ready (`009373f0`), `00704400`; otherwise false.
pub fn fn_007043d0(e: &mut Engine) -> u8 {
    if manager_ready(e) {
        fn_00704400(e)
    } else {
        0
    }
}

// Typed from 00704400
/// Unnamed (no words): the map menu's byte at +0x12c, or true without a map menu.
pub fn fn_00704400(e: &mut Engine) -> u8 {
    let menu = e.mem.u32(MAP_MENU);
    if menu != 0 {
        e.mem.u8(menu.wrapping_add(0x12c))
    } else {
        1
    }
}

// Typed from 00704420
/// Unnamed (cdecl, a `bool`): with the interface manager ready, `00704450(value)`.
pub fn fn_00704420(e: &mut Engine, value: u8) {
    if manager_ready(e) {
        fn_00704450(e, value);
    }
}

// Typed from 00704450
/// Unnamed (cdecl, a `bool`): stores it in the map menu's byte at +0x12c, when there is a map
/// menu.
pub fn fn_00704450(e: &mut Engine, value: u8) {
    let menu = e.mem.u32(MAP_MENU);
    if menu != 0 {
        e.mem.set_u8(menu.wrapping_add(0x12c), value);
    }
}

// Typed from 00704470
/// Unnamed (cdecl, one word): `0079b430(object)` for a non-zero object.
pub fn fn_00704470(e: &mut Engine, object: u32) {
    if object != 0 {
        e.call(MAP_MENU_0079B430, &args![object]);
    }
}

// ---------------------------------------------------------------------------------------------------
// run_00705fc0 and run_00706060: rendered menus.
// ---------------------------------------------------------------------------------------------------

/// The callee the member at +0x14 is handed to (`this` + one word, `RET 4`).
const MEMBER_CALLEE: u32 = 0x0066_b0d0;
/// The terminal geometry holder (`011db63c`, an `NiPointer`) and its fade (`006d2c40`).
const TERMINAL_GEOMETRY_011DB63C: u32 = 0x011d_b63c;
const GEOMETRY_FADE_006D2C40: u32 = 0x006d_2c40;
/// `FORenderedMenu`'s destructor body (`007fad10`).
const RENDERED_MENU_DESTRUCT: u32 = 0x007f_ad10;

// Typed from 00705fc0
/// A forwarder: calls `0066b0d0` on the member at `this + 0x14` with the one stack word and
/// returns its `EAX`. The classes involved are not confirmed.
pub fn fn_00705fc0(e: &mut Engine, this: Ptr, value: u32) -> u32 {
    e.call(MEMBER_CALLEE, &args![this.byte_add(0x14), value])
        .u32()
}

// Typed from 00706060
/// Unnamed (`thiscall`, `this` not read; `ST0`): the terminal geometry's fade (`006d2c40`) when
/// there is terminal geometry, else 1.0; through a `float` local.
pub fn fn_00706060(e: &mut Engine, _this: Ptr) -> f32 {
    let geometry = e.mem.u32(TERMINAL_GEOMETRY_011DB63C);
    if geometry != 0 {
        let fade = e.call(GEOMETRY_FADE_006D2C40, &args![geometry]).f64();
        f32::from_bits(x87_quiet_bits(x87_store32(fade)))
    } else {
        1.0
    }
}

// Typed from 007060a0
/// `FORenderedTerminal`'s scalar deleting destructor (its vtable `0106ebe4`, slot 0; `thiscall`,
/// `RET 4`): the destructor (`007060d0`), then the block freed when bit 0 of `flags` is set.
/// Answers `this`.
pub fn fn_007060a0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x0070_60d0, fn_007060d0(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 007060d0
/// The `FORenderedTerminal` destructor body (`thiscall`): destroys the exit button's `NiPointer`
/// (`spExitButton`, +0xe4), then the `FORenderedMenu` destructor (`007fad10`). The exception frame
/// is not translated.
pub fn fn_007060d0(e: &mut Engine, this: Ptr) {
    e.call(NI_POINTER_DESTRUCT, &args![this.addr().wrapping_add(0xe4)]);
    e.call(RENDERED_MENU_DESTRUCT, &args![this]);
}

// ---------------------------------------------------------------------------------------------------
// run_00709f00: a boolean setting and a six-word record.
// ---------------------------------------------------------------------------------------------------

/// The byte `Setting` base constructor (`0045cfb0`), the vtable of the interface settings and their
/// collection (`004de490`).
const SETTING_CONSTRUCT_BYTE: u32 = 0x0045_cfb0;
const SETTING_VTABLE: u32 = 0x0102_2738;
const COLLECTION: u32 = 0x004d_e490;
/// Slot of a settings collection's vtable that adds a setting.
const COLLECTION_ADD_SLOT: u32 = 0x4;

// Typed from 00709f00
/// The constructor of a boolean setting of the `004de490` collection (`thiscall`, `RET 8`; the
/// value a byte, `MOVZX`): the byte base constructor (`0045cfb0`), the vtable `01022738`, then adds
/// itself to the collection (vtable slot +4). Returns `this`. The exception-unwinding frame is not
/// translated.
pub fn fn_00709f00(e: &mut Engine, this: Ptr, name: u32, value: u8) -> Ptr {
    e.call(SETTING_CONSTRUCT_BYTE, &args![this, name, value]);
    e.mem.set_u32(this.addr(), SETTING_VTABLE);
    let collection = e.call(COLLECTION, &args![]).u32();
    e.vcall(collection, COLLECTION_ADD_SLOT, &args![this]);
    this
}

// Typed from 00709f80
/// A six-word record's constructor (`thiscall`): five words cleared and the sixth set to 1.
/// Returns `this`.
pub fn fn_00709f80(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    for i in 0..5 {
        e.mem.set_u32(t.wrapping_add(4 * i), 0);
    }
    e.mem.set_u32(t.wrapping_add(0x14), 1);
    this
}

// ---------------------------------------------------------------------------------------------------
// run_0072ce90: a `BSSimpleArray<TESRecipeCategory *>` destructor.
// ---------------------------------------------------------------------------------------------------

/// The vtable of the `BSSimpleArray` instance with RTTI name
/// `.?AV?$BSSimpleArray@PAVTESRecipeCategory@@$0EAA@@`.
const ARRAY_VTABLE_01070660: u32 = 0x0107_0660;

// Typed from 0072ce90
/// Destructor of the `BSSimpleArray` instance with RTTI name
/// `.?AV?$BSSimpleArray@PAVTESRecipeCategory@@$0EAA@@` (`thiscall`): stores the instance's vtable
/// at `this`, then calls `008454f0(this, 1)`.
pub fn fn_0072ce90(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), ARRAY_VTABLE_01070660);
    e.call(ARRAY_RELEASE, &args![this, 1u32]);
}

// ---------------------------------------------------------------------------------------------------
// run_007315e0: the blackjack menu.
// ---------------------------------------------------------------------------------------------------

/// `BlackJackMenu`'s vtable (`010708fc`), the cards' constructor and destructor, the trait ids the
/// menu looks up, the casino, the player and the item count.
const BLACKJACK_MENU_VTABLE: u32 = 0x0107_08fc;
const CARD_CONSTRUCTOR: u32 = 0x0073_1710;
const CARD_DESTRUCTOR: u32 = 0x0091_4ae0;
const LABEL_TRAIT_NAME: u32 = 0x0106_ed18;
const VALUE_TRAIT_NAME: u32 = 0x0106_ec90;
const LABEL_TRAIT_011D9044: u32 = 0x011d_9044;
const VALUE_TRAIT_011D9048: u32 = 0x011d_9048;
const CASINO_011D9058: u32 = 0x011d_9058;
const GET_ITEM_COUNT: u32 = 0x0057_5610;
const FORM_004839C0: u32 = 0x0048_39c0;

// Typed from 007315e0
/// The `BlackJackMenu` constructor (unnamed in the engine map; `thiscall`): the `Menu`
/// constructor, the vtable, the 0xd0 cards at +0x90 (0x10 bytes each), the two trait ids looked up
/// by name into their statics, state (+0x28) 10, no last tick (+0x7c), the chips held (+0x74, the
/// player's count of the casino's chip, `007316d0`) when the casino has a chip, and the flags
/// cleared (`007316f0`). Answers `this`. The exception frame is not translated.
pub fn fn_007315e0(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    in_place::menu_base(e, base);
    e.mem.set_u32(base, BLACKJACK_MENU_VTABLE);
    e.call(
        VECTOR_CONSTRUCTOR_ITERATOR,
        &args![
            base.wrapping_add(0x90),
            0x10u32,
            0xd0u32,
            CARD_CONSTRUCTOR,
            CARD_DESTRUCTOR
        ],
    );
    let label = e
        .call(TRAIT_BY_NAME, &args![LABEL_TRAIT_NAME, 0xffff_ffffu32])
        .u32();
    e.set_global(LABEL_TRAIT_011D9044, label);
    let value = e
        .call(TRAIT_BY_NAME, &args![VALUE_TRAIT_NAME, 0xffff_ffffu32])
        .u32();
    e.set_global(VALUE_TRAIT_011D9048, value);
    e.mem.set_u32(base.wrapping_add(0x28), 0xa);
    e.mem.set_u32(base.wrapping_add(0x7c), 0);
    let casino = e.mem.u32(CASINO_011D9058);
    if typed_call!(super::FAMILY, 0x0073_16d0, fn_007316d0(e, Ptr::new(casino))) != 0 {
        let casino = e.mem.u32(CASINO_011D9058);
        let chip = typed_call!(super::FAMILY, 0x0073_16d0, fn_007316d0(e, Ptr::new(casino)));
        let player = e.mem.u32(PLAYER);
        let chips = e.call(GET_ITEM_COUNT, &args![player, chip]).u32();
        e.mem.set_u32(base.wrapping_add(0x74), chips);
    }
    typed_call!(super::FAMILY, 0x0073_16f0, fn_007316f0(e, this));
    this
}

// Typed from 007316d0
/// Unnamed (`thiscall`, on a casino; its chip): `004839c0` of the word at +0x214.
pub fn fn_007316d0(e: &mut Engine, this: Ptr) -> u32 {
    let word = e.mem.u32(this.addr().wrapping_add(0x214));
    e.call(FORM_004839C0, &args![word]).u32()
}

// Typed from 007316f0
/// Unnamed (`thiscall`, on the blackjack menu): clears the flags word (+0xdb0).
pub fn fn_007316f0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr().wrapping_add(0xdb0), 0);
}

// ---------------------------------------------------------------------------------------------------
// run_0073ac90: the book menu and an address helper.
// ---------------------------------------------------------------------------------------------------

/// `BookMenu`'s vtable (`01070ecc`, RTTI `.?AVBookMenu@@`).
const BOOK_MENU_VTABLE: u32 = 0x0107_0ecc;

// Typed from 0073ac90
/// Unnamed in the engine map (`thiscall`, plain `RET`): the word at `this` plus 8 (the address 8
/// bytes into the object `this` points to; nothing is read there).
pub fn fn_0073ac90(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr()).wrapping_add(8)
}

// Typed from 0073acb0
/// The `BookMenu` constructor (unnamed in the engine map; `thiscall`): the `Menu` constructor,
/// the vtable, the words at +0x28 and +0x2c cleared. Answers `this`.
pub fn fn_0073acb0(e: &mut Engine, this: Ptr) -> Ptr {
    in_place::menu_base(e, this.addr());
    e.mem.set_u32(this.addr(), BOOK_MENU_VTABLE);
    e.mem.set_u32(this.addr().wrapping_add(0x28), 0);
    e.mem.set_u32(this.addr().wrapping_add(0x2c), 0);
    this
}

// ---------------------------------------------------------------------------------------------------
// run_0073b6e0: a sort comparison.
// ---------------------------------------------------------------------------------------------------

/// `009611e0` (`thiscall`, a word of the object; `playercharacter.cpp`).

// Typed from 0073b6e0
/// Unnamed (cdecl, two pointers to objects; a sort's comparison, highest first): 1, -1 or 0 as
/// `009611e0` of the first object is below, above or equal to the second's.
pub fn fn_0073b6e0(e: &mut Engine, first: u32, second: u32) -> i32 {
    let object = e.mem.u32(first);
    let a = e.mem.i32(object.wrapping_add(0x18));
    let object = e.mem.u32(second);
    let b = e.mem.i32(object.wrapping_add(0x18));
    if a < b {
        1
    } else if a > b {
        -1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------------------------------
// run_00753230: the character generation menu.
// ---------------------------------------------------------------------------------------------------

/// `CharGenMenu`'s vtable (RTTI `.?AVCharGenMenu@@`).
const CHAR_GEN_MENU_VTABLE: u32 = 0x0107_1bb4;
/// The float copied to `fPrevHighlightIndex` (`01012054`).
const INITIAL_HIGHLIGHT: u32 = 0x0101_2054;
/// The user traits the constructor registers: the name's address and the
/// `CharGenMenu::iUT_*` static (Xbox PDB) that keeps the id, in the exe's order.
const USER_TRAITS: [(u32, u32); 6] = [
    // "_BaseValue" → iUT_BaseValue
    (0x0107_1ba0, 0x011d_9210),
    // "_ExtraValue" → iUT_ExtraValue
    (0x0107_1b94, 0x011d_9214),
    // "_AddedValue" → iUT_AddedValue
    (0x0107_1b88, 0x011d_9224),
    // "_CurrPoints" → iUT_CurrPoints
    (0x0107_1b7c, 0x011d_9218),
    // "_MaxPoints" → iUT_MaxPoints
    (0x0107_1b70, 0x011d_921c),
    // "_selected" → iUT_Selected
    (0x0107_1b64, 0x011d_9220),
];

// Typed from 00753230
/// `CharGenMenu::CharGenMenu` (the vtable it sets is `CharGenMenu`'s by its RTTI; unnamed in the
/// engine map), thiscall without stack words: constructs the `Menu` base, sets the vtable,
/// constructs the list box `lbItemList` (+0x58), registers the six user traits into the class's
/// statics, clears `iCurrPoints` (+0x48), copies the float at `01012054` to
/// `fPrevHighlightIndex` (+0x50; `FLD`/`FSTP`: a signalling NaN comes out quiet) and clears
/// `bShowTaggedSkills` (+0x55) and `bOnlyAddValues` (+0x54). Answers `this`. The exception frame
/// is not translated.
pub fn fn_00753230(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    in_place::menu_base(e, base);
    e.mem.set_u32(base, CHAR_GEN_MENU_VTABLE);
    typed_call!(
        super::FAMILY,
        0x0072_1060,
        super::menu_manager_p2::fn_00721060(e, Ptr::new(base.wrapping_add(0x58)))
    );
    for (name, slot) in USER_TRAITS {
        let id = e.call(TRAIT_BY_NAME, &args![name, 0xffff_ffffu32]).u32();
        e.set_global(slot, id);
    }
    e.mem.set_u32(base.wrapping_add(0x48), 0);
    let highlight = x87_quiet_bits(e.mem.u32(INITIAL_HIGHLIGHT));
    e.mem.set_u32(base.wrapping_add(0x50), highlight);
    e.mem.set_u8(base.wrapping_add(0x55), 0);
    e.mem.set_u8(base.wrapping_add(0x54), 0);
    this
}

// ---------------------------------------------------------------------------------------------------
// run_00754b40: the companion wheel menu.
// ---------------------------------------------------------------------------------------------------

/// `CompanionWheelMenu`'s vtable (`01071d0c`), a local's constructor (`0057bd10`, `RET 4`), the
/// assignment to +0x7c (`00418900`, `RET 4`) and the local's destructor (`00483710`).
const COMPANION_WHEEL_MENU_VTABLE: u32 = 0x0107_1d0c;
const LOCAL_CONSTRUCT_0057BD10: u32 = 0x0057_bd10;

// Typed from 00754b40
/// The `CompanionWheelMenu` constructor (unnamed in the engine map; `thiscall`): the `Menu`
/// constructor, the vtable, the object at +0x7c constructed (`0041a250`), the byte at +0x74
/// cleared and +0x70 set to -1; a 12-byte local made with 0 (`0057bd10`) is assigned to +0x7c
/// (`00418900`) and destroyed. Answers `this`. The exception frame is not translated.
pub fn fn_00754b40(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    in_place::menu_base(e, base);
    e.mem.set_u32(base, COMPANION_WHEEL_MENU_VTABLE);
    in_place::sound_handle_default(e, base.wrapping_add(0x7c));
    e.mem.set_u8(base.wrapping_add(0x74), 0);
    e.mem.set_u32(base.wrapping_add(0x70), 0xffff_ffff);
    e.with_stack(0xc, |e, local| {
        e.call(LOCAL_CONSTRUCT_0057BD10, &args![local, 0u32]);
        in_place::sound_handle_copy(e, base.wrapping_add(0x7c), local.addr());
        // `00483710`, the local's destructor, does nothing.
    });
    this
}

// ---------------------------------------------------------------------------------------------------
// run_00759eb0: the animating text's constructor.
// ---------------------------------------------------------------------------------------------------

/// `006ffe10` (`thiscall`) and `AnimatingText::ResetBuffer` (`00759f20`, `RET 4`).
const INIT_006FFE10: u32 = 0x006f_fe10;
const ANIMATING_TEXT_RESET_BUFFER: u32 = 0x0075_9f20;

// Typed from 00759eb0
/// Unnamed (`thiscall`, `RET 4`; an `AnimatingText` constructor by its last call): the `BSString`
/// at +0 constructed, `006ffe10`, then `AnimatingText::ResetBuffer(value)`. Answers `this`. The
/// exception frame is not translated.
pub fn fn_00759eb0(e: &mut Engine, this: Ptr, value: u32) -> Ptr {
    crate::interface::interface_cpp::in_place::empty_string(e, this.addr());
    e.call(INIT_006FFE10, &args![this]);
    e.call(ANIMATING_TEXT_RESET_BUFFER, &args![this, value]);
    this
}

// ---------------------------------------------------------------------------------------------------
// run_0075f070: the credits menu.
// ---------------------------------------------------------------------------------------------------

/// `CreditsMenu`'s vtable (`0107235c`), the constructor of the object at +0x60 (`00761470`), the
/// color constant `011a9be0` (four words) and the static `011d9474`.
const CREDITS_MENU_VTABLE: u32 = 0x0107_235c;
const FIELD_CONSTRUCT_00761470: u32 = 0x0076_1470;
const COLOR_011A9BE0: u32 = 0x011a_9be0;
const STATIC_011D9474: u32 = 0x011d_9474;

// Typed from 0075f070
/// The `CreditsMenu` constructor (unnamed in the engine map; `thiscall`): the `Menu` constructor,
/// the vtable, an empty `NiPointer` at +0x30, four zero floats at +0x50, the object at +0x60
/// constructed (`00761470`); +0x28, +0x34, +0x38, +0x3c cleared, the pointer at +0x30 cleared
/// again, +0x40 and +0x44 set to 1, +0x48 and +0x4c cleared, the four words at +0x50 copied from
/// `011a9be0`, +0x2c and +0x70 cleared, the float at +0x78 0.0, +0x7c cleared and the static
/// `011d9474` cleared. Answers `this`. The exception frame is not translated.
pub fn fn_0075f070(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    in_place::menu_base(e, base);
    e.mem.set_u32(base, CREDITS_MENU_VTABLE);
    in_place::pointer_init(e, base.wrapping_add(0x30), 0);
    let zero = 0.0f32.to_bits();
    e.call(
        COLOR_A_CONSTRUCT,
        &args![base.wrapping_add(0x50), zero, zero, zero, zero],
    );
    e.call(FIELD_CONSTRUCT_00761470, &args![base.wrapping_add(0x60)]);
    for offset in [0x28u32, 0x34, 0x38, 0x3c] {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    e.call(NI_POINTER_ASSIGN, &args![base.wrapping_add(0x30), 0u32]);
    e.mem.set_u32(base.wrapping_add(0x40), 1);
    e.mem.set_u32(base.wrapping_add(0x44), 1);
    e.mem.set_u32(base.wrapping_add(0x48), 0);
    e.mem.set_u32(base.wrapping_add(0x4c), 0);
    for i in 0..4u32 {
        let word = e.mem.u32(COLOR_011A9BE0.wrapping_add(4 * i));
        e.mem
            .set_u32(base.wrapping_add(0x50).wrapping_add(4 * i), word);
    }
    e.mem.set_u32(base.wrapping_add(0x2c), 0);
    e.mem.set_u32(base.wrapping_add(0x70), 0);
    e.mem.set_u32(base.wrapping_add(0x78), zero);
    e.mem.set_u32(base.wrapping_add(0x7c), 0);
    e.set_global(STATIC_011D9474, 0u32);
    this
}

// ---------------------------------------------------------------------------------------------------
// run_00761630: the array element constructor loop.
// ---------------------------------------------------------------------------------------------------

// Typed from 00761630
/// Unnamed (`thiscall`, `RET 8`: an array and a count; `this` is not read): constructs each of the
/// `count` 4-byte elements in place (`006e6da0(4, element)`, then `007613f0` on what it answers
/// when non-zero). The exception frame around each construction is not translated.
pub fn fn_00761630(e: &mut Engine, _this: Ptr, array: u32, count: u32) {
    let mut i = 0u32;
    while i < count {
        // `006e6da0(4, element)` answers the element itself: done in place.
        let place = array.wrapping_add(i.wrapping_mul(4));
        if place != 0 {
            e.call(CONSTRUCT_007613F0, &args![place]);
        }
        i += 1;
    }
}

// ---------------------------------------------------------------------------------------------------
// run_007617a0: the dialog menu.
// ---------------------------------------------------------------------------------------------------

/// `DialogMenu`'s vtable (`0107257c`), a global byte the constructor sets (`011d9514`), the
/// `MenuTopicManager` singleton getter (`0083e590`), and `100.0` (`float`, `01016410`) with the
/// global float it is copied to (`011a008c`).
const DIALOG_MENU_VTABLE: u32 = 0x0107_257c;
const FLAG_011D9514: u32 = 0x011d_9514;
const MENU_TOPIC_MANAGER: u32 = 0x0083_e590;
const HUNDRED: u32 = 0x0101_6410;
const HUNDRED_COPY_011A008C: u32 = 0x011a_008c;

// Typed from 007617a0
/// The `DialogMenu` constructor (unnamed in the engine map; `thiscall`): constructs the `Menu`
/// base, stores the vtable, constructs the members at +0x40 and +0x74 (and runs `006815c0` on
/// +0x110, +0x118, +0x120), clears its words +0x28, +0x2c, +0x80, +0x10c, +0x12c, its bytes +0x84,
/// +0x104, +0x130, +0x131, +0x138, +0x139, +0x13a and the float +0x108, keeps the
/// `MenuTopicManager` singleton at +0x70, sets the byte at `011d9514` and copies 100.0
/// (`01016410`) to the float at `011a008c`. Returns `this`. The exception frame is not
/// translated.
pub fn fn_007617a0(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    in_place::menu_base(e, base);
    e.mem.set_u32(base, DIALOG_MENU_VTABLE);
    e.call(MEMBER_CONSTRUCT_007642F0, &args![base.wrapping_add(0x40)]);
    in_place::sound_handle_default(e, base.wrapping_add(0x74));
    // The three `006815c0` calls on +0x110, +0x118 and +0x120 are a word's own address, which
    // leaves each word as it is: done in place.
    e.mem.set_u32(base.wrapping_add(0x80), 0);
    e.mem.set_u8(FLAG_011D9514, 1);
    e.mem.set_u8(base.wrapping_add(0x130), 0);
    e.mem.set_u8(base.wrapping_add(0x131), 0);
    e.mem.set_u8(base.wrapping_add(0x138), 0);
    e.mem.set_u32(base.wrapping_add(0x108), 0);
    e.mem.set_u32(base.wrapping_add(0x28), 0);
    e.mem.set_u32(base.wrapping_add(0x2c), 0);
    let manager = e.call(MENU_TOPIC_MANAGER, &args![]).u32();
    e.mem.set_u32(base.wrapping_add(0x70), manager);
    e.mem.set_u8(base.wrapping_add(0x84), 0);
    e.mem.set_u8(base.wrapping_add(0x104), 0);
    e.mem.set_u32(base.wrapping_add(0x12c), 0);
    let hundred = x87_quiet_bits(e.mem.u32(HUNDRED));
    e.mem.set_u32(HUNDRED_COPY_011A008C, hundred);
    e.mem.set_u8(base.wrapping_add(0x139), 0);
    e.mem.set_u8(base.wrapping_add(0x13a), 0);
    e.mem.set_u32(base.wrapping_add(0x10c), 0);
    this
}

// ---------------------------------------------------------------------------------------------------
// run_007653f0: the shell sort.
// ---------------------------------------------------------------------------------------------------

// Typed from 007653f0
/// No Xbox PDB name: a Shell sort of `count` words at `array` with the cdecl compare function
/// `compare(a, b)` (negative: `a` sorts first). `__thiscall`, but `this` is never read (`RET 0xc`).
/// The gap starts at 1 and grows as `3h + 1` while it is at most `(count - 1) / 9`, then shrinks by
/// thirds; each pass is an insertion sort over the elements one gap apart.
pub fn fn_007653f0(e: &mut Engine, _this: Ptr, array: Ptr, compare: u32, count: i32) {
    let low: i32 = 0;
    let high = count.wrapping_sub(1);
    let base = array.addr();
    let slot = |i: i32| base.wrapping_add((i as u32).wrapping_mul(4));
    let mut gap: i32 = 1;
    while gap <= high.wrapping_sub(low) / 9 {
        gap = gap.wrapping_mul(3).wrapping_add(1);
    }
    while gap > 0 {
        let mut i = low.wrapping_add(gap);
        while i <= high {
            let mut j = i;
            let value = e.mem.u32(slot(i));
            while j >= low.wrapping_add(gap) {
                let other = e.mem.u32(slot(j.wrapping_sub(gap)));
                if e.call(compare, &args![value, other]).i32() >= 0 {
                    break;
                }
                e.mem.set_u32(slot(j), other);
                j = j.wrapping_sub(gap);
            }
            e.mem.set_u32(slot(j), value);
            i = i.wrapping_add(1);
        }
        gap /= 3;
    }
}

// ---------------------------------------------------------------------------------------------------
// run_007832a0: the inventory menu's worn-item callback.
// ---------------------------------------------------------------------------------------------------

/// `ItemChange::GetWorn` (`004bddd0`, `RET 4`), the inventory menu (`011d9ea4`) whose list at
/// +0x11c the form is added to (`005ae3d0`, `RET 4`, the address of the word).
const ITEM_GET_WORN: u32 = 0x004b_ddd0;
const INVENTORY_MENU: u32 = 0x011d_9ea4;
const LIST_ADD_005AE3D0: u32 = 0x005a_e3d0;

// Typed from 007832a0
/// Unnamed (cdecl, two words: one not read and an item; a callback): when the item is worn
/// (`GetWorn(0)`), adds its form to the inventory menu's list at +0x11c through a local holding it.
pub fn fn_007832a0(e: &mut Engine, _unused_1: u32, item: u32) {
    if item == 0 || !e.call(ITEM_GET_WORN, &args![item, 0u32]).bool() {
        return;
    }
    let form = e.mem.u32(item.wrapping_add(8));
    // The local at `EBP - 4`.
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), form);
        let menu = e.mem.u32(INVENTORY_MENU);
        e.call(LIST_ADD_005AE3D0, &args![menu.wrapping_add(0x11c), local]);
    });
}

// ---------------------------------------------------------------------------------------------------
// run_00784a40: the level-up menu.
// ---------------------------------------------------------------------------------------------------

/// `LevelUpMenu`'s vtable (`01073cdc`), the constructors of its members at +0x94 (`00786bb0`)
/// and +0xc4 (`0096a2d0`).
const LEVEL_UP_MENU_VTABLE: u32 = 0x0107_3cdc;
const MEMBER_CONSTRUCT_00786BB0: u32 = 0x0078_6bb0;
/// The trait names looked up (`"_BaseValue"`, `"_ExtraValue"`, `"_AddedValue"`,
/// `"_CurrentPage"`, `"_CurrPoints"`, `"_MaxPoints"`, `"_Rank"`, `"_selected"`, `"_TextAlpha"`)
/// and the statics their ids are kept in, in the code's order.
const LEVEL_UP_TRAITS: [(u32, u32); 9] = [
    (0x0107_1ba0, 0x011d_9fe4),
    (0x0107_1b94, 0x011d_9fec),
    (0x0107_1b88, 0x011d_9ff0),
    (0x0107_3cc8, 0x011d_9fe8),
    (0x0107_1b7c, 0x011d_9fd8),
    (0x0107_1b70, 0x011d_9fd4),
    (0x0107_3cc0, 0x011d_9ff8),
    (0x0107_1b64, 0x011d_9fe0),
    (0x0107_3cb4, 0x011d_9ff4),
];

// Typed from 00784a40
/// The `LevelUpMenu` constructor (unnamed in the engine map; `thiscall`): the `Menu` constructor,
/// the vtable, the members at +0x64, +0x94 and +0xc4 constructed, and the nine trait ids looked up
/// by name into their statics. Answers `this`. The exception frame is not translated.
pub fn fn_00784a40(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    in_place::menu_base(e, base);
    e.mem.set_u32(base, LEVEL_UP_MENU_VTABLE);
    typed_call!(
        super::FAMILY,
        0x0072_1060,
        super::menu_manager_p2::fn_00721060(e, Ptr::new(base.wrapping_add(0x64)))
    );
    e.call(MEMBER_CONSTRUCT_00786BB0, &args![base.wrapping_add(0x94)]);
    in_place::empty_list(e, base.wrapping_add(0xc4));
    for (name, holder) in LEVEL_UP_TRAITS {
        let id = e.call(TRAIT_BY_NAME, &args![name, 0xffff_ffffu32]).u32();
        e.set_global(holder, id);
    }
    this
}

// ---------------------------------------------------------------------------------------------------
// run_00788390 and run_00788440: another array destructor and the loading menu.
// ---------------------------------------------------------------------------------------------------

/// The vtable of the `BSSimpleArray` instance with RTTI name
/// `.?AV?$BSSimpleArray@UEffectItemData@@$0EAA@@`.
const ARRAY_VTABLE_01073E50: u32 = 0x0107_3e50;
/// `LoadingMenu`'s vtable (`01073ebc`) and the members' constructors: `0048f200`,
/// `006694e0` (an array element pointer, with destructor `0045cec0`).
const LOADING_MENU_VTABLE: u32 = 0x0107_3ebc;
const MEMBER_CONSTRUCTOR_0048F200: u32 = 0x0048_f200;
const NI_POINTER_ELEMENT_CONSTRUCT: u32 = 0x0066_94e0;
/// The fill of +0x28 (`00403d30`, cdecl: destination, value, size; a `memset` wrapper).
/// The object whose slot `+0xB4` receives the colour (`0043c4b0`, no words).
const COLOR_OWNER_SLOT: u32 = 0xb4;
/// The menu flag setter (`00458080`, thiscall: flag, value) and the byte at `011a0294` whose
/// clear state sets flag 0.
const SET_MENU_FLAG: u32 = 0x0045_8080;
const FLAG_ZERO_SOURCE: u32 = 0x011a_0294;
/// `005f36f0` and `LoadingMenu::CalcLoadScreenTypeTextWindowFaces` (`0078b9b0`, one word).
const FOLDED_005F36F0: u32 = 0x005f_36f0;
const CALC_LOAD_SCREEN_TYPE_TEXT_WINDOW_FACES: u32 = 0x0078_b9b0;

// Typed from 00788390
/// Destructor of the `BSSimpleArray` instance with RTTI name
/// `.?AV?$BSSimpleArray@UEffectItemData@@$0EAA@@` (`thiscall`): stores the instance's vtable at
/// `this`, then calls `008454f0(this, 1)`.
pub fn fn_00788390(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), ARRAY_VTABLE_01073E50);
    e.call(ARRAY_RELEASE, &args![this, 1u32]);
}

// Typed from 00788440
/// The `LoadingMenu` constructor (no PDB name; vtable `01073ebc`): the `Menu` constructor and
/// the members' constructors, +0x28 filled with 0x98 zero bytes, the counters and pointers
/// cleared (+0x1E0, +0x1E4, +0x21C, +0x220, +0x222, +0x5B8, +0x5BC, +0x1E8, +0x1EC, +0x1F0,
/// +0x5B4), the four pointers at +0x20C dropped, the 43 words at +0x10C set to `0x2B`, the
/// colour (+0x1C0) handed to the object `0043c4b0` answers (slot `+0xB4`), +0x1D8 pointed at
/// +0x1D0, menu flag 0 set to whether the byte at `011a0294` is clear and flag 4 set; then, when
/// the word at +0x1D0 (+0x1DC) is not null and `005f36f0` answers an object for it, the
/// load-screen text window faces are computed for that object's +0x18. Returns `this`. The
/// compiler's exception frame is not translated.
pub fn fn_00788440(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    in_place::menu_base(e, t);
    e.mem.set_u32(t, LOADING_MENU_VTABLE);
    for offset in [0xd0u32, 0xdc, 0xe8, 0xf4, 0x100] {
        e.call(MEMBER_CONSTRUCTOR_0048F200, &args![t.wrapping_add(offset)]);
    }
    crate::interface::interface_cpp::in_place::empty_string(e, t.wrapping_add(0x1b8));
    e.call(
        COLOR_A_CONSTRUCT,
        &args![t.wrapping_add(0x1c0), 0.0f32, 0.0f32, 0.0f32, 0.0f32],
    );
    in_place::empty_list(e, t.wrapping_add(0x1d0));
    in_place::sound_handle_default(e, t.wrapping_add(0x1f4));
    in_place::sound_handle_default(e, t.wrapping_add(0x200));
    e.call(
        VECTOR_CONSTRUCTOR_ITERATOR,
        &args![
            t.wrapping_add(0x20c),
            4u32,
            4u32,
            NI_POINTER_ELEMENT_CONSTRUCT,
            NI_POINTER_DESTRUCT
        ],
    );
    in_place::memset(e, t.wrapping_add(0x28), 0, 0x98);
    e.mem.set_u32(t.wrapping_add(0x1e4), 0);
    e.mem.set_u32(t.wrapping_add(0x1e0), 0);
    e.mem.set_u16(t.wrapping_add(0x222), 0);
    e.mem.set_u16(t.wrapping_add(0x220), 0);
    e.mem.set_u32(t.wrapping_add(0x5b8), 0);
    e.mem.set_u32(t.wrapping_add(0x21c), 0);
    for i in 0..4u32 {
        e.call(
            NI_POINTER_ASSIGN,
            &args![t.wrapping_add(0x20c).wrapping_add(4 * i), 0u32],
        );
    }
    e.mem.set_u32(t.wrapping_add(0x5bc), 0);
    e.mem.set_u32(t.wrapping_add(0x1e8), 0);
    for i in 0..0x2bu32 {
        e.mem
            .set_u32(t.wrapping_add(0x10c).wrapping_add(4 * i), 0x2b);
    }
    let owner = e.mem.u32(in_place::DEFAULT_TEXTURE_SETTING);
    e.vcall(owner, COLOR_OWNER_SLOT, &args![t.wrapping_add(0x1c0)]);
    e.mem.set_u32(t.wrapping_add(0x1f0), 0);
    e.mem.set_u32(t.wrapping_add(0x1ec), 0);
    e.mem.set_u32(t.wrapping_add(0x1d8), t.wrapping_add(0x1d0));
    e.mem.set_u32(t.wrapping_add(0x5b4), 0);
    let clear = u32::from(e.mem.u8(FLAG_ZERO_SOURCE) == 0);
    e.call(SET_MENU_FLAG, &args![this, 0u32, clear]);
    e.call(SET_MENU_FLAG, &args![this, 4u32, 1u32]);
    let source = e.mem.u32(t.wrapping_add(0x1d8));
    let source = source;
    let word = e.mem.u32(source);
    e.mem.set_u32(t.wrapping_add(0x1dc), word);
    if e.mem.u32(t.wrapping_add(0x1dc)) != 0 {
        let word = e.mem.u32(t.wrapping_add(0x1dc));
        let object = e.call(FOLDED_005F36F0, &args![word]).u32();
        if object != 0 {
            e.call(
                CALC_LOAD_SCREEN_TYPE_TEXT_WINDOW_FACES,
                &args![this, object.wrapping_add(0x18)],
            );
        }
    }
    this
}

// ---------------------------------------------------------------------------------------------------
// run_0078d900: a three-word record's constructor.
// ---------------------------------------------------------------------------------------------------

// Typed from 0078d900
/// Unnamed in the engine map: a constructor that clears a 0xc-byte record: word `+0`, the float
/// `0.0` at `+4` and word `+8`. Returns `this`.
pub fn fn_0078d900(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, 0);
    e.mem.set_f32(base.wrapping_add(4), 0.0);
    e.mem.set_u32(base.wrapping_add(8), 0);
    this
}

// ---------------------------------------------------------------------------------------------------
// run_007a8790: the list's bubble pass.
// ---------------------------------------------------------------------------------------------------

/// A list's item count (`005ae380`) and the item store (`00726c60`, `RET 4`).
const NODE_STORE: u32 = 0x0072_6c60;

// Typed from 007a8790
/// Unnamed (`thiscall` on a list's first node, `RET 4`: a cdecl comparison of two items): one
/// bubble pass over the list: for each node after the first, when `compare(previous item, item)`
/// is above 0 the two items are swapped (`00726c60` on each node). The outer loop runs while the
/// count (`005ae380`) lasts and a swap was made, but the node is not reset, so later rounds walk
/// nothing, as the code does.
pub fn fn_007a8790(e: &mut Engine, this: Ptr, compare: u32) {
    let mut node = this.addr();
    let mut previous = 0u32;
    if node == 0 {
        return;
    }
    let mut count = in_place::list_count(e, node) as u32;
    let mut swapped = true;
    // The two item locals at `EBP - 0x14` and `EBP - 0x18`.
    e.with_stack(8, |e, items| {
        let (item, before) = (items.addr().wrapping_add(4), items.addr());
        while count != 0 && swapped {
            swapped = false;
            while node != 0 {
                if previous != 0 {
                    let slot = node;
                    let value = e.mem.u32(slot);
                    e.mem.set_u32(item, value);
                    let slot = previous;
                    let value = e.mem.u32(slot);
                    e.mem.set_u32(before, value);
                    let (a, b) = (e.mem.u32(before), e.mem.u32(item));
                    if e.call(compare, &args![a, b]).i32() > 0 {
                        e.call(NODE_STORE, &args![node, before]);
                        e.call(NODE_STORE, &args![previous, item]);
                        swapped = true;
                    }
                }
                previous = node;
                node = e.mem.u32(node.wrapping_add(4));
            }
            count = count.wrapping_sub(1);
        }
    });
}

// ---------------------------------------------------------------------------------------------------
// run_007a8a10: the message menu.
// ---------------------------------------------------------------------------------------------------

/// `MessageMenu`'s vtable (RTTI `.?AVMessageMenu@@`), its member constructor at +0x70
/// (`0076bda0`) and the function `004b7210` whose result's byte at +0xE4 the constructor sets.
const MESSAGE_MENU_VTABLE: u32 = 0x0107_566c;
const MEMBER_AT_70_CONSTRUCT: u32 = 0x0076_bda0;

// Typed from 007a8a10
/// `MessageMenu`'s constructor: the base constructor, the vtable (`0107566c`), the members at
/// +0x40 and +0x70; then the byte at +0xE4 of the object `004b7210` returns becomes 0xFF and the
/// word at +0x90 of the menu 0. Returns `this`. The SEH exception frame is not translated.
pub fn fn_007a8a10(e: &mut Engine, this: Ptr) -> Ptr {
    in_place::menu_base(e, this.addr());
    e.mem.set_u32(this.addr(), MESSAGE_MENU_VTABLE);
    e.call(
        MEMBER_CONSTRUCT_007642F0,
        &args![this.addr().wrapping_add(0x40)],
    );
    e.call(
        MEMBER_AT_70_CONSTRUCT,
        &args![this.addr().wrapping_add(0x70)],
    );
    let object = e.mem.u32(super::interface_cpp::in_place::SINGLETON);
    e.mem.set_u8(object.wrapping_add(0xe4), 0xff);
    e.mem.set_u32(this.addr().wrapping_add(0x90), 0);
    this
}

// ---------------------------------------------------------------------------------------------------
// run_007ab670: the perk array's destructor and the player name entry menu.
// ---------------------------------------------------------------------------------------------------

/// The vtable `010757a8` (RTTI `.?AV?$BSSimpleArray@PAUPerkActivation@MessageMenu@@$0EAA@@@`),
/// `PlayerNameEntryMenu`'s vtable (`010757fc`), the `__RTDynamicCast` types, the text entry and
/// the name helpers.
const PERK_ACTIVATION_ARRAY_VTABLE: u32 = 0x0107_57a8;
const PLAYER_NAME_ENTRY_MENU_VTABLE: u32 = 0x0107_57fc;
const CAST_SOURCE_01183108: u32 = 0x0118_3108;
const CAST_TARGET_01183A1C: u32 = 0x0118_3a1c;
const CLEAR_NAME_007AB7C0: u32 = 0x007a_b7c0;
const OBJECT_004C69F0: u32 = 0x004c_69f0;
const OBJECT_011D3B38: u32 = 0x011d_3b38;
const OPEN_TEXT_ENTRY_007E6320: u32 = 0x007e_6320;
const NAME_CHECK_007AB820: u32 = 0x007a_b820;
const TAKE_NAME_007AB9A0: u32 = 0x007a_b9a0;

// Typed from 007ab670
/// The destructor of a `BSSimpleArray` of `MessageMenu::PerkActivation` pointers (RTTI of the
/// vtable it stores, `010757a8`; unnamed in the engine map; `thiscall`): stores the vtable and
/// clears the array (`008454f0` with 1).
pub fn fn_007ab670(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), PERK_ACTIVATION_ARRAY_VTABLE);
    e.call(ARRAY_RELEASE, &args![this, 1u32]);
}

// Typed from 007ab690
/// The `PlayerNameEntryMenu` constructor (unnamed in the engine map; `thiscall`): constructs the
/// `Menu` base, stores the vtable and keeps at +0x28 the player's form (`007af430`) cast from
/// `01183108` to `01183a1c` (null without a player). With it the entered name is cleared
/// (`007ab7c0`) and the text entry opened (`007e6320` with the object of `004c69f0` on
/// `011d3b38`, the name of the form's +0xd0 string, and the check `007ab820`); without it the
/// menu takes no name (`007ab9a0` with null). Returns `this`. The exception frame is not
/// translated.
pub fn fn_007ab690(e: &mut Engine, this: Ptr) -> Ptr {
    in_place::menu_base(e, this.addr());
    e.mem.set_u32(this.addr(), PLAYER_NAME_ENTRY_MENU_VTABLE);
    let player = e.mem.u32(PLAYER);
    let form = if player != 0 {
        let base = e.mem.u32(player.wrapping_add(0x20));
        e.call(
            DYNAMIC_CAST,
            &args![base, 0u32, CAST_SOURCE_01183108, CAST_TARGET_01183A1C, 0u32],
        )
        .u32()
    } else {
        0
    };
    e.mem.set_u32(this.addr().wrapping_add(0x28), form);
    if e.mem.u32(this.addr().wrapping_add(0x28)) != 0 {
        e.call(CLEAR_NAME_007AB7C0, &args![]);
        let form = e.mem.u32(this.addr().wrapping_add(0x28));
        let name = in_place::string_text(e, form.wrapping_add(0xd0));
        let object = e.call(OBJECT_004C69F0, &args![OBJECT_011D3B38]).u32();
        e.call(
            OPEN_TEXT_ENTRY_007E6320,
            &args![object, name, NAME_CHECK_007AB820],
        );
    } else {
        e.call(TAKE_NAME_007AB9A0, &args![this, 0u32]);
    }
    this
}

/// This module's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0070_01f0, fn_007001f0(Ptr) -> u32),
        entry!(0x0070_0270, fn_00700270(Ptr, u32) -> bool),
        entry!(0x0070_02a0, fn_007002a0(Ptr, u32) -> bool),
        entry!(0x0070_02d0, fn_007002d0(Ptr) -> Ptr),
        entry!(0x0070_0300, fn_00700300(Ptr) -> u32),
        entry!(0x0070_0480, fn_00700480(Ptr, u32, u32) -> Ptr),
        entry!(0x0070_04b0, fn_007004b0(Ptr, u32) -> Ptr),
        entry!(0x0070_04e0, fn_007004e0(Ptr)),
        entry!(0x0070_0500, fn_00700500(Ptr)),
        entry!(0x0070_0530, fn_00700530(Ptr, u32) -> Ptr),
        entry!(0x0070_0560, fn_00700560(Ptr, u16, u16) -> Ptr),
        entry!(0x0070_05d0, fn_007005d0(Ptr) -> Ptr),
        entry!(0x0070_0650, fn_00700650(Ptr)),
        entry!(0x0070_1500, fn_00701500(Ptr)),
        entry!(0x0070_1520, fn_00701520(Ptr)),
        entry!(0x0070_21b0, fn_007021b0(Ptr, u32) -> Ptr),
        entry!(0x0070_2220, fn_00702220(Ptr)),
        entry!(0x0070_4370, fn_00704370(Ptr) -> u32),
        entry!(0x0070_43c0, fn_007043c0() -> bool),
        entry!(0x0070_43d0, fn_007043d0() -> u8),
        entry!(0x0070_4400, fn_00704400() -> u8),
        entry!(0x0070_4420, fn_00704420(u8)),
        entry!(0x0070_4450, fn_00704450(u8)),
        entry!(0x0070_4470, fn_00704470(u32)),
        entry!(0x0070_5fc0, fn_00705fc0(Ptr, u32) -> u32),
        entry!(0x0070_6060, fn_00706060(Ptr) -> f32),
        entry!(0x0070_60a0, fn_007060a0(Ptr, u32) -> Ptr),
        entry!(0x0070_60d0, fn_007060d0(Ptr)),
        entry!(0x0070_9f00, fn_00709f00(Ptr, u32, u8) -> Ptr),
        entry!(0x0070_9f80, fn_00709f80(Ptr) -> Ptr),
        entry!(0x0072_ce90, fn_0072ce90(Ptr)),
        entry!(0x0073_15e0, fn_007315e0(Ptr) -> Ptr),
        entry!(0x0073_16d0, fn_007316d0(Ptr) -> u32),
        entry!(0x0073_16f0, fn_007316f0(Ptr)),
        entry!(0x0073_ac90, fn_0073ac90(Ptr) -> u32),
        entry!(0x0073_acb0, fn_0073acb0(Ptr) -> Ptr),
        entry!(0x0073_b6e0, fn_0073b6e0(u32, u32) -> i32),
        entry!(0x0075_3230, fn_00753230(Ptr) -> Ptr),
        entry!(0x0075_4b40, fn_00754b40(Ptr) -> Ptr),
        entry!(0x0075_9eb0, fn_00759eb0(Ptr, u32) -> Ptr),
        entry!(0x0075_f070, fn_0075f070(Ptr) -> Ptr),
        entry!(0x0076_1630, fn_00761630(Ptr, u32, u32)),
        entry!(0x0076_17a0, fn_007617a0(Ptr) -> Ptr),
        entry!(0x0076_53f0, fn_007653f0(Ptr, Ptr, u32, i32)),
        entry!(0x0078_32a0, fn_007832a0(u32, u32)),
        entry!(0x0078_4a40, fn_00784a40(Ptr) -> Ptr),
        entry!(0x0078_8390, fn_00788390(Ptr)),
        entry!(0x0078_8440, fn_00788440(Ptr) -> Ptr),
        entry!(0x0078_d900, fn_0078d900(Ptr) -> Ptr),
        entry!(0x007a_8790, fn_007a8790(Ptr, u32)),
        entry!(0x007a_8a10, fn_007a8a10(Ptr) -> Ptr),
        entry!(0x007a_b670, fn_007ab670(Ptr)),
        entry!(0x007a_b690, fn_007ab690(Ptr) -> Ptr),
    ]
}
