//! `BGSEncounterZone`'s functions (the Xbox PDB's `bgsencounterzone` source unit), each as the
//! exe does it.
//!
//! The zone is 0x30 bytes: the form, the 8-byte `Data` at +0x18 (owner, rank, minimum level,
//! flags) and the 0x10-byte `GameData` at +0x20 (detach, attach and reset times, zone level).
//! `TESForm`'s functions and the C runtime's memory calls are typed calls; the file readers,
//! the cast, the settings' getters, the player's level and the data handler are calls by
//! address, and every virtual call stays through its slot.
//!
//! The one float is the zone level's: the exe multiplies and adds in x87 and truncates with
//! `FISTP`, so the product is worked out in `f64` (the translation's precision) and becomes an
//! integer through [`fistp_chop`].

use super::{tesform, FAMILY};
use crate::crt;
use crate::draw_f;
use engine_core::typed::leaf;
use engine_core::x87::fistp_chop;
use engine_core::{args, typed_call, Engine, Ptr};

/// The zone's layout.
const OWNER: u32 = 0x18;

const MIN_LEVEL: u32 = 0x1d;
const FLAGS: u32 = 0x1e;
const DETACH_TIME: u32 = 0x20;
const ATTACH_TIME: u32 = 0x24;
const RESET_TIME: u32 = 0x28;
const ZONE_LEVEL: u32 = 0x2c;

/// Size of the `DATA` chunk and of the game data block.
const DATA_SIZE: u32 = 8;
const GAME_DATA_SIZE: u32 = 0x10;

const CHUNK_DATA: u32 = 0x4154_4144;
const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_OBND: u32 = 0x444e_424f;

/// The form type byte of an encounter zone record.
const FORM_TYPE_ENCOUNTER_ZONE: u32 = 0x61;
/// `BGSEncounterZone`'s vtable.
const VTABLE: u32 = 0x0102_cbbc;
/// The form id the "no zone" zone gets.
const NO_ZONE_FORM_ID: u32 = 0x1e;

/// `BGSEncounterZone::pNoZone`.
const NO_ZONE: u32 = 0x011c_9520;
/// The player character pointer.
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
/// The data handler.
const DATA_HANDLER: u32 = 0x011c_3f2c;
/// The setting whose `u32` value is the reset time (`0043d4d0`).
const SETTING_RESET_TIME: u32 = 0x011c_a160;
/// The setting whose float value scales the level (`00403e20`).
const SETTING_LEVEL_SCALE: u32 = 0x011c_9550;
/// The object `00867e30` reads the game time from.
const GAME_TIME_OBJECT: u32 = 0x011d_e7b8;

/// Stores the form type byte at +4 (JIP LN may replace it).
const SET_FORM_TYPE: u32 = 0x004f_15a0;
/// The file's form type, chunk, next chunk, chunk bytes, chunk size and byte-swap test.
const FILE_GET_FORM_TYPE: u32 = 0x0047_2660;
const FILE_GET_CHUNK: u32 = 0x0047_26b0;
const FILE_NEXT_CHUNK: u32 = 0x0047_26f0;
const FILE_GET_CHUNK_BYTES: u32 = 0x0047_2890;
const FILE_CHUNK_SIZE: u32 = 0x0040_1660;
const FILE_SWAPS: u32 = 0x0040_1680;
/// The form flag 8's test.
const FORM_FLAG_8_TEST: u32 = 0x0040_13e0;
/// The save-side byte-swap switch and the word swapper.
const SWAP_ON_SAVE: u32 = 0x0040_1500;
const SWAP_WORD: u32 = 0x0050_3210;
/// `__RTDynamicCast`.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// Type descriptors of `TESForm` and `BGSEncounterZone`.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_BGS_ENCOUNTER_ZONE: u32 = 0x0118_40dc;
/// The setting getters: the float value's pointer and the `u32` value's pointer.
const SETTING_FLOAT_POINTER: u32 = 0x0040_3e20;
const SETTING_VALUE_POINTER: u32 = 0x0043_d4d0;
/// The player's level.
const PLAYER_LEVEL: u32 = 0x0087_f9f0;
/// `TESObjectCELL::GetDetachTime`.
const CELL_GET_DETACH_TIME: u32 = 0x0054_6af0;
/// The game time in whole units.
const GET_GAME_TIME: u32 = 0x0086_7e30;
/// `TESDataHandler::AddFormToDataHandler`.
const ADD_FORM_TO_DATA_HANDLER: u32 = 0x0046_03b0;
/// The logging function.
const LOG_MESSAGE: u32 = 0x005b_5e40;
/// `"Unable to find owner form (%08X) on encounter zone '%s' (%08X)."`
const OWNER_NOT_FOUND_MESSAGE: u32 = 0x0102_ccf8;
/// `"NoZoneZone"`.
const NO_ZONE_EDITOR_ID: u32 = 0x0102_cd38;

/// Virtual slots of a form: `AddChange`, `LoadObjectBound`, the name and the editor id setter.
const FORM_ADD_CHANGE_SLOT: u32 = 0x48;
const CHANGE_FLAG_GAME_DATA: u32 = 0x8000_0000;
const FORM_LOAD_OBJECT_BOUND_SLOT: u32 = 0xe0;
const FORM_SET_FORM_ID_SLOT: u32 = 0x128;
const FORM_GET_OBJECT_TYPE_NAME_SLOT: u32 = 0x130;
const FORM_SET_EDITOR_ID_SLOT: u32 = 0x134;

/// Reports the game data change after a setter.
fn add_change(e: &mut Engine, this: Ptr) {
    e.vcall(
        this.addr(),
        FORM_ADD_CHANGE_SLOT,
        &args![CHANGE_FLAG_GAME_DATA],
    );
}

// Typed from 00525c40
/// `BGSEncounterZone::BGSEncounterZone`: constructs the `TESForm` base, installs the zone
/// vtable, sets the form type to 0x61 and clears the zone's data. Answers `this`.
///
/// The exe's exception-unwinding frame is not part of the body.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0048_3370, tesform::construct(e, this.addr()));
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(SET_FORM_TYPE, &args![this, FORM_TYPE_ENCOUNTER_ZONE]);
    typed_call!(FAMILY, 0x0052_5d00, initialize_data(e, this));
    this
}

// Typed from 00525cb0
/// Scalar deleting destructor (slot 0x10): the destructor body and, when bit 0 of `flags` is
/// set, the object freed. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0052_5ce0, destructor_body(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

// Typed from 00525ce0
/// The destructor body: puts the zone vtable back and runs the `TESForm` destructor.
pub fn destructor_body(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE);
    typed_call!(FAMILY, 0x0048_3630, tesform::destructor(e, this.addr()));
}

// Typed from 00525d00
/// Slot 0x14 (`InitializeData`): zeroes the 8-byte `Data` block and the 0x10-byte `GameData`
/// block.
pub fn initialize_data(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crt::mem::memset_wrapper(e, Ptr::new(this.addr() + OWNER), 0, DATA_SIZE)
    );
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crt::mem::memset_wrapper(e, Ptr::new(this.addr() + DETACH_TIME), 0, GAME_DATA_SIZE)
    );
}

// Typed from 00525d40
/// Slot 0x20 (`Load`): reads an encounter zone record (form type 0x61) from `file` and answers
/// whether it did. The form header, the initialized bit cleared, then every chunk: `DATA` into
/// the data block (its owner word swapped when the file is), `EDID` to the editor id slot,
/// `OBND` to the bound loader.
///
/// The exe's stack cookie is not part of the body; the `alloca` buffer of `EDID` is a heap
/// block here.
pub fn load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    if e.call(FILE_GET_FORM_TYPE, &args![file]).u8() as u32 != FORM_TYPE_ENCOUNTER_ZONE {
        return false;
    }
    typed_call!(
        FAMILY,
        0x0048_5110,
        tesform::load_form(e, this.addr(), file.addr())
    );
    typed_call!(
        FAMILY,
        0x0048_4ab0,
        tesform::set_flag_8(e, this.addr(), false)
    );
    loop {
        let chunk = e.call(FILE_GET_CHUNK, &args![file]).u32();
        if chunk == 0 {
            break;
        }
        match chunk {
            CHUNK_DATA => {
                e.call(
                    FILE_GET_CHUNK_BYTES,
                    &args![file, this.addr() + OWNER, DATA_SIZE],
                );
                if e.call(FILE_SWAPS, &args![file]).bool() {
                    e.call(SWAP_WORD, &args![this.addr() + OWNER]);
                }
            }
            CHUNK_EDID => {
                // The game takes a stack buffer as large as the chunk and reads at most 0x200
                // bytes into it.
                let size = e.call(FILE_CHUNK_SIZE, &args![file]).u32();
                let buffer = e.mem.alloc(size.max(1));
                e.call(FILE_GET_CHUNK_BYTES, &args![file, buffer, 0x200u32]);
                e.vcall(this.addr(), FORM_SET_EDITOR_ID_SLOT, &args![buffer]);
                e.mem.free(buffer);
            }
            CHUNK_OBND => {
                e.vcall(this.addr(), FORM_LOAD_OBJECT_BOUND_SLOT, &args![file]);
            }
            _ => {}
        }
        if !e.call(FILE_NEXT_CHUNK, &args![file]).bool() {
            break;
        }
    }
    true
}

// Typed from 00525e70
/// Slot 0x2C (`Save`): writes the record. The owner pointer is replaced by its form id while
/// the 8-byte `DATA` chunk is written (byte-swapped around the write when the save swaps), then
/// restored.
pub fn save(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x0048_55a0, tesform::start_form(e, this.addr()));
    let owner = e.mem.u32(this.addr() + OWNER);
    if owner != 0 {
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, owner));
        e.mem.set_u32(this.addr() + OWNER, form_id);
    }
    if e.call(SWAP_ON_SAVE, &args![]).bool() {
        e.call(SWAP_WORD, &args![this.addr() + OWNER]);
    }
    typed_call!(
        FAMILY,
        0x0048_5990,
        tesform::add_chunk_data(e, CHUNK_DATA, this.addr() + OWNER, DATA_SIZE)
    );
    if e.call(SWAP_ON_SAVE, &args![]).bool() {
        e.call(SWAP_WORD, &args![this.addr() + OWNER]);
    }
    e.mem.set_u32(this.addr() + OWNER, owner);
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, this.addr()));
}

// Typed from 00525f00
/// `BGSEncounterZone::InitItem`, slot 0x88: unless bit 3 of the form flags is set, turns the
/// owner's form id into the form (moved to the running load order with the zone's file); an
/// owner that does not resolve is logged and left as null. Then marks the form initialized.
pub fn init_item(e: &mut Engine, this: Ptr) {
    if e.call(FORM_FLAG_8_TEST, &args![this]).bool() {
        return;
    }
    let owner = e.mem.u32(this.addr() + OWNER);
    if owner != 0 {
        let file = typed_call!(FAMILY, 0x0048_4e60, tesform::get_file(e, this.addr(), -1));
        let id = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), owner);
            typed_call!(
                FAMILY,
                0x0048_5d50,
                tesform::add_compile_index(e, slot.addr(), file)
            );
            e.mem.u32(slot.addr())
        });
        let form = typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, id));
        if form == 0 {
            let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this.addr()));
            let name = e
                .vcall(this.addr(), FORM_GET_OBJECT_TYPE_NAME_SLOT, &args![])
                .u32();
            e.call(
                LOG_MESSAGE,
                &args![OWNER_NOT_FOUND_MESSAGE, id, name, form_id],
            );
        }
        e.mem.set_u32(this.addr() + OWNER, form);
    }
    typed_call!(
        FAMILY,
        0x0048_4ab0,
        tesform::set_flag_8(e, this.addr(), true)
    );
}

/// `__RTDynamicCast` of `other` to `BGSEncounterZone`.
fn cast_to_zone(e: &mut Engine, other: u32) -> u32 {
    e.call(
        RT_DYNAMIC_CAST,
        &args![other, 0u32, TYPE_TES_FORM, TYPE_BGS_ENCOUNTER_ZONE, 0u32],
    )
    .u32()
}

// Typed from 00525fa0
/// Slot 0x108 (`Copy`): when `other` is an encounter zone, copies its components and its
/// 8-byte `Data` block.
pub fn copy(e: &mut Engine, this: Ptr, other: u32) {
    let zone = cast_to_zone(e, other);
    if zone == 0 {
        return;
    }
    typed_call!(
        FAMILY,
        0x0048_51b0,
        tesform::copy_all_components(e, this.addr(), zone)
    );
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crt::mem::memcpy_wrapper(
            e,
            Ptr::new(this.addr() + OWNER),
            Ptr::new(zone + OWNER),
            DATA_SIZE
        )
    );
}

// Typed from 00526000
/// Slot 0x10C (`Compare`): true when `other` is not an encounter zone, or its components or
/// its 8-byte `Data` block differ.
pub fn compare(e: &mut Engine, this: Ptr, other: u32) -> bool {
    let zone = cast_to_zone(e, other);
    if zone == 0 {
        return true;
    }
    if typed_call!(
        FAMILY,
        0x0048_5270,
        tesform::compare_all_components(e, this.addr(), zone)
    ) != 0
    {
        return true;
    }
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_4835,
        crt::mem::memcmp(e, this.addr() + OWNER, zone + OWNER, DATA_SIZE)
    ) != 0
}

// Typed from 00526070
/// Sets `GameData.iDetachTime` and reports the change.
pub fn set_detach_time(e: &mut Engine, this: Ptr, time: u32) {
    e.mem.set_u32(this.addr() + DETACH_TIME, time);
    add_change(e, this);
}

// Typed from 005260a0
/// Sets `GameData.iAttachTime`. When the zone has a detach time and the attach time is later
/// than it by more than the reset-time setting, `iResetTime` takes the attach time. Reports the
/// change.
pub fn set_attach_time(e: &mut Engine, this: Ptr, time: u32) {
    e.mem.set_u32(this.addr() + ATTACH_TIME, time);
    let detach = e.mem.u32(this.addr() + DETACH_TIME);
    if detach != 0 {
        let attach = e.mem.u32(this.addr() + ATTACH_TIME);
        let elapsed = attach.wrapping_sub(detach);
        if elapsed > typed_call!(FAMILY, 0x0052_6100, reset_time_setting(e)) {
            e.mem.set_u32(this.addr() + RESET_TIME, time);
        }
    }
    add_change(e, this);
}

// Typed from 00526100
/// The `u32` value of the game setting at `011ca160` (the time the zone needs to reset).
pub fn reset_time_setting(e: &mut Engine) -> u32 {
    let value = e
        .call(SETTING_VALUE_POINTER, &args![SETTING_RESET_TIME])
        .u32();
    e.mem.u32(value)
}

// Typed from 00526120
/// True when the zone has a reset time and `cell`'s detach time is earlier than it.
pub fn reset_due(e: &mut Engine, this: Ptr, cell: u32) -> bool {
    let reset = e.mem.u32(this.addr() + RESET_TIME);
    if reset == 0 {
        return false;
    }
    let detach = e.call(CELL_GET_DETACH_TIME, &args![cell]).u32();
    detach < reset
}

// Typed from 00526160
/// Sets `GameData.sZoneLevel` and reports the change.
pub fn set_zone_level(e: &mut Engine, this: Ptr, level: u16) {
    e.mem.set_u16(this.addr() + ZONE_LEVEL, level);
    add_change(e, this);
}

// Typed from 00526190
/// The level the zone gives its creatures: the player's level, raised to the zone's minimum
/// level when the player is below it, unless bit 1 of the flags is set (then the player's level
/// is kept). A player at or above the minimum gets
/// `minimum + (level - minimum) * setting(011c9550)`, truncated to 16 bits.
pub fn zone_level(e: &mut Engine, this: Ptr) -> u16 {
    let player = e.global::<u32>(PLAYER_CHARACTER);
    let mut level = e.call(PLAYER_LEVEL, &args![player]).u16();
    let minimum = e.mem.u8(this.addr() + MIN_LEVEL);
    if (level as i32) < i32::from(minimum) {
        if !typed_call!(FAMILY, 0x0052_6250, flag_bit_1(e, this)) {
            level = u16::from(minimum);
        }
    } else {
        let difference = level as i32 - i32::from(minimum);
        let scale_address = e
            .call(SETTING_FLOAT_POINTER, &args![SETTING_LEVEL_SCALE])
            .u32();
        let scale = e.mem.f32(scale_address);
        // The exe's x87 product and sum, truncated by `FISTP`.
        let scaled = f64::from(scale) * f64::from(difference) + f64::from(minimum);
        level = chopped_half(scaled);
    }
    level
}

/// `fistp_chop`'s integer's low half: the `u16` the exe stores.
#[allow(clippy::cast_possible_truncation)]
fn low_half(word: u32) -> u16 {
    word as u16
}

fn chopped_half(value: f64) -> u16 {
    let whole = fistp_chop(value);
    low_half(u32::from_ne_bytes(whole.to_ne_bytes()))
}

// Typed from 00526250
/// Bit 1 of the zone's flags.
pub fn flag_bit_1(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr() + FLAGS) & 2 != 0
}

// Typed from 00526270
/// When the zone has no level yet, sets it to the level [`zone_level`] works out.
pub fn set_level_once(e: &mut Engine, this: Ptr) {
    if e.mem.u16(this.addr() + ZONE_LEVEL) == 0 {
        let level = typed_call!(FAMILY, 0x0052_6190, zone_level(e, this));
        typed_call!(FAMILY, 0x0052_6160, set_zone_level(e, this, level));
    }
}

// Typed from 005262a0
/// Whether the zone is ready to be used again: true for the "no zone" zone and for a zone
/// without a level; false when flag bit 0 is set, or the zone was never detached, or the game
/// time has not passed the detach time by more than the reset-time setting.
pub fn is_ready(e: &mut Engine, this: Ptr) -> bool {
    let mut ready = true;
    if this.addr() != e.global::<u32>(NO_ZONE) && e.mem.u16(this.addr() + ZONE_LEVEL) != 0 {
        if typed_call!(FAMILY, 0x0052_6320, flag_bit_0(e, this)) {
            ready = false;
        } else {
            let detach = e.mem.u32(this.addr() + DETACH_TIME);
            if detach != 0 {
                let now = e.call(GET_GAME_TIME, &args![GAME_TIME_OBJECT]).u32();
                if now.wrapping_sub(detach)
                    <= typed_call!(FAMILY, 0x0052_6100, reset_time_setting(e))
                {
                    ready = false;
                }
            } else {
                ready = false;
            }
        }
    }
    ready
}

// Typed from 00526320
/// Bit 0 of the zone's flags.
pub fn flag_bit_0(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr() + FLAGS) & 1 != 0
}

// Typed from 00526340
/// `BGSEncounterZone::CreateNoZone`: once, makes the "no zone" zone: a zone of 0x30 bytes in
/// `pNoZone`, with form id 0x1e (slot 0x128 with 1) and editor id `"NoZoneZone"` (slot 0x134),
/// added to the data handler.
///
/// The exe's exception-unwinding frame is not part of the body.
pub fn create_no_zone(e: &mut Engine) {
    if e.global::<u32>(NO_ZONE) != 0 {
        return;
    }
    let memory = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, 0x30)
    );
    let zone = if memory.is_null() {
        memory
    } else {
        typed_call!(FAMILY, 0x0052_5c40, construct(e, memory))
    };
    e.set_global(NO_ZONE, zone.addr());
    let zone = e.global::<u32>(NO_ZONE);
    e.vcall(zone, FORM_SET_FORM_ID_SLOT, &args![NO_ZONE_FORM_ID, 1u32]);
    let zone = e.global::<u32>(NO_ZONE);
    e.vcall(zone, FORM_SET_EDITOR_ID_SLOT, &args![NO_ZONE_EDITOR_ID]);
    let zone = e.global::<u32>(NO_ZONE);
    let handler = e.global::<u32>(DATA_HANDLER);
    e.call(ADD_FORM_TO_DATA_HANDLER, &args![handler, zone]);
}
