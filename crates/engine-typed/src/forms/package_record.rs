//! `TESPackage`'s record (`PACK`): its save (`006738b0`, `TESForm` slot +0x2c) and its reader
//! (`00673a40`), in the unit `fallout shared/package` beside [`super::package`]'s functions.
//!
//! The record holds `PKDT` (the 12 bytes from the flags at +0x1c), the location (`PLDT`), second
//! location (`PLD2`), schedule (`PSDT`), target (`PTDT`, and `PTD2` for the use weapon type's
//! data), the conditions (`CTDA`), the idle collection (`IDLA` to `IDLT`), the combat style's id
//! (`CNAM`), the data object's own chunks (`PKDD`, `PKFD`, `PKE2`, `PKW2`, `PKW3`, `PKPT` when
//! read) and the three event actions (`POBA`, `POEA`, `POCA`, each read from the chunk after its
//! marker).
//!
//! **Native.** The one-line bodies the exe calls are done in place, each the body it holds
//! (checked in the exe): the package's location (`0055b980`, +0x2c), target (`00671d10`, +0x30),
//! schedule's address (`0041d8a0`, +0x38), conditions' address (`0087eaa0`, +0x40), idle
//! collection (`005f36f0`, +0x34) and combat style (`006733e0`, `00673400`, +0x48), the form's id
//! (`0084e3a0`, +0xc), the records' byte order (`00401500`, the byte at `011c54ba`), a file's
//! chunk size (`00401660`, +0x25c) and byte order (`00401680`, the byte at +0x299), and the
//! schedule chunk's swap (`0060ce80`: the word at +4). The empty body the exe calls as the patrol
//! chunk's swap and as the stack target's and schedule's destructor (`00483710`) is left out.
//! `TESForm`'s record writer and `LoadForm`, `memset`, the schedule's, target's and package
//! data's functions and this unit's setters are typed calls. What stays a call by address: the
//! file's form type, chunk type, next chunk and chunk reads, the allocator, the package flags'
//! swap (`00670760`), the one-word chunks' swap (`00503210`), the location's constructor from its
//! data and destructor and its save, the target's deleting destructor, the data classes'
//! constructors that are not native, the conditions' load and save, the idle collection's
//! constructor, load and save, and the event actions' load and save; the form's `EDID` and `OBND`
//! loads and the data object's delete and save go through their slots.
//!
//! The reader's `CNAM` word is zeroed before the read, as the exe does it (the translation did not
//! zero it until this conversion).
//!
//! No floats.

use super::package::{allocate_and_construct, pack_type};
use super::{package, package_data, package_target, schedule, tesform, FAMILY};
use crate::crt;
use engine_core::{args, typed_call, Engine};

/// The package's fields.
const PACK_FLAGS: u32 = 0x1c;
const DATA: u32 = 0x28;
const LOCATION: u32 = 0x2c;
const TARGET: u32 = 0x30;
const IDLE_COLLECTION: u32 = 0x34;
const SCHEDULE: u32 = 0x38;
const CONDITIONS: u32 = 0x40;
const COMBAT_STYLE: u32 = 0x48;
const EVENT_ACTIONS: [u32; 3] = [0x4c, 0x5c, 0x6c];
/// The size of `PKDT` (the flags' 12 bytes) and the form's id (+0xc).
const PACK_DATA_SIZE: u32 = 0xc;
const FORM_ID: u32 = 0xc;
/// The records' byte order flag, a file's chunk size and byte order flag.
const BIG_ENDIAN: u32 = 0x011c_54ba;
const FILE_CHUNK_SIZE: u32 = 0x25c;
const FILE_SWAPPED: u32 = 0x299;
/// The package form type the reader takes.
const PACKAGE_FORM_TYPE: u8 = 0x49;

const CHUNK_PKDD: u32 = 0x4444_4b50;
const CHUNK_POCA: u32 = 0x4143_4f50;
const CHUNK_PKW2: u32 = 0x3257_4b50;
const CHUNK_PLD2: u32 = 0x3244_4c50;
const CHUNK_PTD2: u32 = 0x3244_5450;
const CHUNK_PKE2: u32 = 0x3245_4b50;
const CHUNK_PKW3: u32 = 0x3357_4b50;
const CHUNK_POBA: u32 = 0x4142_4f50;
const CHUNK_POEA: u32 = 0x4145_4f50;
const CHUNK_CTDA: u32 = 0x4144_5443;
const CHUNK_IDLA: u32 = 0x414c_4449;
const CHUNK_IDLB: u32 = 0x424c_4449;
const CHUNK_IDLC: u32 = 0x434c_4449;
const CHUNK_IDLF: u32 = 0x464c_4449;
const CHUNK_IDLN: u32 = 0x4e4c_4449;
const CHUNK_IDLT: u32 = 0x544c_4449;
const CHUNK_PKDT: u32 = 0x5444_4b50;
const CHUNK_PKFD: u32 = 0x4446_4b50;
const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_CNAM: u32 = 0x4d41_4e43;
const CHUNK_PTDT: u32 = 0x5444_5450;
const CHUNK_PLDT: u32 = 0x5444_4c50;
const CHUNK_PSDT: u32 = 0x5444_5350;
const CHUNK_PKPT: u32 = 0x5450_4b50;

/// The file's form type, chunk type, step to the next chunk (false when none is left), one-word
/// read and read of `size` bytes (each `ECX` = the file).
const FILE_FORM_TYPE: u32 = 0x0047_2660;
const FILE_CHUNK_TYPE: u32 = 0x0047_26b0;
const FILE_NEXT_CHUNK: u32 = 0x0047_26f0;
const FILE_READ_WORD: u32 = 0x0047_27f0;
const FILE_READ: u32 = 0x0047_2890;
/// The most the `EDID` read takes.
const EDITOR_ID_ROOM: u32 = 0x200;
/// The form's `EDID` and `OBND` slots; the data object's deleting destructor and save slots.
const SLOT_SET_EDITOR_ID: u32 = 0x134;
const SLOT_LOAD_BOUNDS: u32 = 0xe0;
const SLOT_DATA_DELETE: u32 = 0;
const SLOT_DATA_SAVE: u32 = 0xc;
/// The swaps by address: the package flags' (`ECX` = the 12 bytes) and the one-word chunks'.
const PACK_DATA_SWAP: u32 = 0x0067_0760;
const WORD_SWAP: u32 = 0x0050_3210;
/// `PackageLocation`: its size, constructor from its chunk's data (data), destructor and save
/// (chunk).
const LOCATION_SIZE: u32 = 0xc;
const LOCATION_FROM_DATA: u32 = 0x0067_f060;
const LOCATION_DESTRUCT: u32 = 0x0067_f110;
const LOCATION_SAVE: u32 = 0x0067_f6c0;
/// `PackageTarget`: its size and deleting destructor (flags).
const TARGET_SIZE: u32 = 0x10;
const TARGET_DELETE: u32 = 0x007b_3fa0;
/// The schedule's chunk size.
const SCHEDULE_SIZE: u32 = 8;
/// The conditions' load (file) and save, the idle collection's size, constructor, load (file) and
/// save, the event actions' load (file) and save (chunk).
const CONDITIONS_LOAD: u32 = 0x0068_0960;
const CONDITIONS_SAVE: u32 = 0x0068_0910;
const IDLE_COLLECTION_SIZE: u32 = 0x10;
const IDLE_COLLECTION_CONSTRUCT: u32 = 0x0047_9790;
const IDLE_COLLECTION_LOAD: u32 = 0x0047_9c40;
const IDLE_COLLECTION_SAVE: u32 = 0x0047_99f0;
const EVENT_ACTION_LOAD: u32 = 0x0067_dd20;
const EVENT_ACTION_SAVE: u32 = 0x0067_dc80;
/// The data objects the reader builds by address: the dialogue data (0x20 bytes, its 0x18 bytes by
/// value), the follow data (0xc, the word), the escort data (0xc, the chunk's address), the use
/// weapon data (0x24, five words or six).
const DIALOGUE_DATA_SIZE: u32 = 0x20;
const DIALOGUE_DATA_FROM: u32 = 0x0067_b210;
const FOLLOW_DATA_SIZE: u32 = 0xc;
const FOLLOW_DATA_FROM: u32 = 0x0067_c040;
const ESCORT_DATA_SIZE: u32 = 0xc;
const ESCORT_DATA_FROM: u32 = 0x0067_bc60;
const USE_WEAPON_DATA_SIZE: u32 = 0x24;
const USE_WEAPON_DATA_FROM_FIVE: u32 = 0x0067_cc20;
const USE_WEAPON_DATA_FROM_SIX: u32 = 0x0067_cb70;
const PATROL_DATA_SIZE: u32 = 8;
/// `operator new`.
const OPERATOR_NEW: u32 = 0x0040_1000;
/// The package types whose data holds the second location `PLD2` makes (the dialogue types at
/// +0xc, the use weapon type at +8), and the one whose data holds `PTD2`'s target (+4).
const TYPE_DIALOGUE: i32 = 0xf;
const TYPE_DIALOGUE_SECOND: i32 = 0x1c;
const TYPE_USE_WEAPON: i32 = 0x10;
const DIALOGUE_SECOND_LOCATION: u32 = 0xc;
const USE_WEAPON_SECOND_LOCATION: u32 = 8;
const USE_WEAPON_TARGET: u32 = 4;

fn at(this: u32, offset: u32) -> u32 {
    this.wrapping_add(offset)
}

/// The package flags' 12 bytes swapped (`00670760`) when the records are big-endian.
fn swap_pack_data(e: &mut Engine, this: u32) {
    if e.mem.u8(BIG_ENDIAN) != 0 {
        e.call(PACK_DATA_SWAP, &args![at(this, PACK_FLAGS)]);
    }
}

// Typed from 006738b0
/// `TESPackage::Save` (its `TESForm` slot +0x2c): the form started, `PKDT` written (the flags' 12
/// bytes, swapped around the write when the records are big-endian), then each part it has: the
/// location (`PLDT`), second location (`PLD2`), schedule, target (`PTDT`), conditions, idle
/// collection and the combat style's id (`CNAM`); the data object's save (its slot +0xc) when
/// there is one, the event actions (`POBA`, `POEA`, `POCA`) and the form closed.
pub fn save(e: &mut Engine, this: u32) {
    typed_call!(FAMILY, 0x0048_55a0, tesform::start_form(e, this));
    swap_pack_data(e, this);
    typed_call!(
        FAMILY,
        0x0048_5990,
        tesform::add_chunk_data(e, CHUNK_PKDT, at(this, PACK_FLAGS), PACK_DATA_SIZE)
    );
    swap_pack_data(e, this);
    let location = e.mem.u32(at(this, LOCATION));
    if location != 0 {
        e.call(LOCATION_SAVE, &args![location, CHUNK_PLDT]);
    }
    if typed_call!(FAMILY, 0x0067_2dd0, package::second_location(e, this)) != 0 {
        let second = typed_call!(FAMILY, 0x0067_2dd0, package::second_location(e, this));
        e.call(LOCATION_SAVE, &args![second, CHUNK_PLD2]);
    }
    let held = at(this, SCHEDULE);
    if held != 0 {
        typed_call!(FAMILY, 0x0067_fec0, schedule::save(e, held));
    }
    let target = e.mem.u32(at(this, TARGET));
    if target != 0 {
        typed_call!(
            FAMILY,
            0x0068_02f0,
            package_target::save(e, target, CHUNK_PTDT)
        );
    }
    let conditions = at(this, CONDITIONS);
    if conditions != 0 {
        e.call(CONDITIONS_SAVE, &args![conditions]);
    }
    let idles = e.mem.u32(at(this, IDLE_COLLECTION));
    if idles != 0 {
        e.call(IDLE_COLLECTION_SAVE, &args![idles]);
    }
    let style = e.mem.u32(at(this, COMBAT_STYLE));
    if style != 0 {
        let id = e.mem.u32(at(style, FORM_ID));
        typed_call!(
            FAMILY,
            0x0048_5910,
            tesform::add_chunk_word(e, CHUNK_CNAM, id)
        );
    }
    let data = e.mem.u32(at(this, DATA));
    if data != 0 {
        e.vcall(data, SLOT_DATA_SAVE, &[]);
    }
    for (offset, chunk) in EVENT_ACTIONS
        .into_iter()
        .zip([CHUNK_POBA, CHUNK_POEA, CHUNK_POCA])
    {
        e.call(EVENT_ACTION_SAVE, &args![at(this, offset), chunk]);
    }
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, this));
}

/// The current chunk read into a zeroed stack buffer of `size` bytes, swapped by `swap` (`ECX` =
/// the buffer) when the file's chunks are byte-swapped, and handed to `then`.
fn read_chunk<R>(
    e: &mut Engine,
    file: u32,
    size: u32,
    swap: impl FnOnce(&mut Engine, u32),
    then: impl FnOnce(&mut Engine, u32) -> R,
) -> R {
    e.with_stack(size, |e, buffer| {
        typed_call!(
            crt::FAMILY,
            0x0040_3d30,
            crt::mem::memset_wrapper(e, buffer, 0, size)
        );
        let buffer = buffer.addr();
        e.call(FILE_READ, &args![file, buffer, size]);
        if e.mem.u8(at(file, FILE_SWAPPED)) != 0 {
            swap(e, buffer);
        }
        then(e, buffer)
    })
}

fn swap_by_address(swap: u32) -> impl FnOnce(&mut Engine, u32) {
    move |e, buffer| {
        e.call(swap, &args![buffer]);
    }
}

/// The data object deleted through its slot 0 (with 1) when there is one.
fn delete_data(e: &mut Engine, this: u32) {
    let data = e.mem.u32(at(this, DATA));
    if data != 0 {
        e.vcall(data, SLOT_DATA_DELETE, &args![1u32]);
    }
}

/// `count` words from `buffer`.
fn words(e: &Engine, buffer: u32, count: u32) -> Vec<u32> {
    (0..count).map(|k| e.mem.u32(at(buffer, 4 * k))).collect()
}

/// A package data chunk: the old data object deleted (and the field cleared first when `clears`),
/// a new one of `size` bytes built by `constructor` with `words` stored.
fn replace_data(
    e: &mut Engine,
    this: u32,
    clears: bool,
    size: u32,
    constructor: u32,
    words: &[u32],
) {
    delete_data(e, this);
    if clears {
        e.mem.set_u32(at(this, DATA), 0);
    }
    let made = allocate_and_construct(e, size, constructor, words);
    e.mem.set_u32(at(this, DATA), made);
}

// Typed from 00673a40
/// The package record's reader (`file` one stack word): false for a record that is not a package
/// (form type 0x49); else `TESForm::LoadForm`, then every chunk until none is left, true: `EDID`
/// and `OBND` through the form's slots +0x134 and +0xe0, `PKDT` (the type set through
/// `SetPackType` from its signed byte +4, then the flags' 12 bytes stored), `PLDT`, `PTDT` and
/// `PSDT` through a stack location, target or schedule given to their setters, `PLD2` (for the
/// dialogue and use weapon types a new location stored in their data, else the second location's
/// setter), `PTD2` (for the use weapon type its data's target replaced), the data chunks (the old
/// data deleted; `PKDD`, `PKFD` and `PKE2` clear the field first), `CTDA`, `CNAM`, the idle chunks
/// (the idle collection made when missing) and the event actions (`POBA`, `POEA`, `POCA`: the next
/// chunk read into +0x4c, +0x5c or +0x6c).
pub fn load(e: &mut Engine, this: u32, file: u32) -> bool {
    if e.call(FILE_FORM_TYPE, &args![file]).u8() != PACKAGE_FORM_TYPE {
        return false;
    }
    typed_call!(FAMILY, 0x0048_5110, tesform::load_form(e, this, file));
    loop {
        let chunk = e.call(FILE_CHUNK_TYPE, &args![file]).u32();
        load_chunk(e, this, file, chunk);
        if !e.call(FILE_NEXT_CHUNK, &args![file]).bool() {
            return true;
        }
    }
}

/// One chunk of [`load`].
fn load_chunk(e: &mut Engine, this: u32, file: u32, chunk: u32) {
    match chunk {
        CHUNK_EDID => {
            let size = e.mem.u32(at(file, FILE_CHUNK_SIZE));
            e.with_stack(size.wrapping_add(15) & !15, |e, buffer| {
                let buffer = buffer.addr();
                e.call(FILE_READ, &args![file, buffer, EDITOR_ID_ROOM]);
                e.vcall(this, SLOT_SET_EDITOR_ID, &args![buffer]);
            });
        }
        CHUNK_OBND => {
            e.vcall(this, SLOT_LOAD_BOUNDS, &args![file]);
        }
        CHUNK_PKDT => read_chunk(
            e,
            file,
            PACK_DATA_SIZE,
            swap_by_address(PACK_DATA_SWAP),
            |e, buffer| {
                let kind = i32::from(e.mem.i8(at(buffer, 4)));
                typed_call!(FAMILY, 0x0067_0fc0, package::set_pack_type(e, this, kind));
                for k in 0..3 {
                    let word = e.mem.u32(at(buffer, 4 * k));
                    e.mem.set_u32(at(this, PACK_FLAGS + 4 * k), word);
                }
            },
        ),
        CHUNK_PLDT => read_chunk(e, file, LOCATION_SIZE, location_swap, |e, buffer| {
            e.with_stack(LOCATION_SIZE, |e, location| {
                let location = location.addr();
                e.call(LOCATION_FROM_DATA, &args![location, buffer]);
                typed_call!(
                    FAMILY,
                    0x0067_1d30,
                    package::set_location(e, this, location)
                );
                e.call(LOCATION_DESTRUCT, &args![location]);
            });
        }),
        CHUNK_PKDD => read_chunk(
            e,
            file,
            0x18,
            |e, buffer| {
                typed_call!(
                    FAMILY,
                    0x0067_b100,
                    package_data::dialogue_swap_endian(e, buffer)
                )
            },
            |e, buffer| {
                let words = words(e, buffer, 6);
                replace_data(
                    e,
                    this,
                    true,
                    DIALOGUE_DATA_SIZE,
                    DIALOGUE_DATA_FROM,
                    &words,
                );
            },
        ),
        CHUNK_PKFD => read_chunk(e, file, 4, swap_by_address(WORD_SWAP), |e, buffer| {
            let target = e.mem.u32(buffer);
            replace_data(e, this, true, FOLLOW_DATA_SIZE, FOLLOW_DATA_FROM, &[target]);
        }),
        CHUNK_PKE2 => read_chunk(e, file, 4, swap_by_address(WORD_SWAP), |e, buffer| {
            replace_data(e, this, true, ESCORT_DATA_SIZE, ESCORT_DATA_FROM, &[buffer]);
        }),
        CHUNK_PKW2 => read_chunk(e, file, 0x14, use_weapon_swap, |e, buffer| {
            let words = words(e, buffer, 5);
            replace_data(
                e,
                this,
                false,
                USE_WEAPON_DATA_SIZE,
                USE_WEAPON_DATA_FROM_FIVE,
                &words,
            );
        }),
        CHUNK_PKW3 => read_chunk(e, file, 0x18, use_weapon_swap, |e, buffer| {
            let words = words(e, buffer, 6);
            replace_data(
                e,
                this,
                false,
                USE_WEAPON_DATA_SIZE,
                USE_WEAPON_DATA_FROM_SIX,
                &words,
            );
        }),
        CHUNK_PKPT => read_chunk(
            e,
            file,
            2,
            |_, _| {},
            |e, buffer| {
                delete_data(e, this);
                let value = u32::from(e.mem.u16(buffer));
                let block = e.call(OPERATOR_NEW, &args![PATROL_DATA_SIZE]).u32();
                let made = if block == 0 {
                    0
                } else {
                    typed_call!(
                        FAMILY,
                        0x0067_c450,
                        package_data::patrol_construct_from(e, block, value)
                    )
                };
                e.mem.set_u32(at(this, DATA), made);
            },
        ),
        CHUNK_PLD2 => read_chunk(e, file, LOCATION_SIZE, location_swap, |e, buffer| {
            let offset = match pack_type(e, this) {
                TYPE_DIALOGUE | TYPE_DIALOGUE_SECOND => DIALOGUE_SECOND_LOCATION,
                TYPE_USE_WEAPON => USE_WEAPON_SECOND_LOCATION,
                _ => {
                    e.with_stack(LOCATION_SIZE, |e, location| {
                        let location = location.addr();
                        e.call(LOCATION_FROM_DATA, &args![location, buffer]);
                        typed_call!(
                            FAMILY,
                            0x0067_1e10,
                            package::set_second_location(e, this, location)
                        );
                        e.call(LOCATION_DESTRUCT, &args![location]);
                    });
                    return;
                }
            };
            let data = e.mem.u32(at(this, DATA));
            let made = allocate_and_construct(e, LOCATION_SIZE, LOCATION_FROM_DATA, &[buffer]);
            e.mem.set_u32(at(data, offset), made);
        }),
        CHUNK_PTD2 => read_chunk(e, file, TARGET_SIZE, three_word_swap, |e, buffer| {
            if pack_type(e, this) != TYPE_USE_WEAPON {
                return;
            }
            let data = e.mem.u32(at(this, DATA));
            let old = e.mem.u32(at(data, USE_WEAPON_TARGET));
            if old != 0 {
                e.call(TARGET_DELETE, &args![old, 1u32]);
            }
            let block = e.call(OPERATOR_NEW, &args![TARGET_SIZE]).u32();
            let made = if block == 0 {
                0
            } else {
                typed_call!(
                    FAMILY,
                    0x0067_ffa0,
                    package_target::assign(e, block, buffer)
                )
            };
            e.mem.set_u32(at(data, USE_WEAPON_TARGET), made);
        }),
        CHUNK_PTDT => read_chunk(e, file, TARGET_SIZE, three_word_swap, |e, buffer| {
            e.with_stack(TARGET_SIZE, |e, target| {
                let target = target.addr();
                typed_call!(
                    FAMILY,
                    0x0067_ffa0,
                    package_target::assign(e, target, buffer)
                );
                typed_call!(FAMILY, 0x0067_2fc0, package::set_target(e, this, target));
            });
        }),
        CHUNK_PSDT => read_chunk(
            e,
            file,
            SCHEDULE_SIZE,
            |e, buffer| {
                let duration = at(buffer, 4);
                let word = e.mem.u32(duration);
                e.mem.set_u32(duration, word.swap_bytes());
            },
            |e, buffer| {
                e.with_stack(SCHEDULE_SIZE, |e, value| {
                    let value = value.addr();
                    typed_call!(FAMILY, 0x0067_fcf0, schedule::assign(e, value, buffer));
                    typed_call!(FAMILY, 0x0067_3180, package::set_schedule(e, this, value));
                });
            },
        ),
        CHUNK_CNAM => {
            let value = e.with_stack(4, |e, local| {
                let local = local.addr();
                e.mem.set_u32(local, 0);
                e.call(FILE_READ_WORD, &args![file, local]);
                e.mem.u32(local)
            });
            e.mem.set_u32(at(this, COMBAT_STYLE), value);
        }
        CHUNK_CTDA => {
            e.call(CONDITIONS_LOAD, &args![at(this, CONDITIONS), file]);
        }
        CHUNK_IDLA | CHUNK_IDLB | CHUNK_IDLC | CHUNK_IDLF | CHUNK_IDLN | CHUNK_IDLT => {
            if e.mem.u32(at(this, IDLE_COLLECTION)) == 0 {
                let made =
                    allocate_and_construct(e, IDLE_COLLECTION_SIZE, IDLE_COLLECTION_CONSTRUCT, &[]);
                e.mem.set_u32(at(this, IDLE_COLLECTION), made);
            }
            let idles = e.mem.u32(at(this, IDLE_COLLECTION));
            e.call(IDLE_COLLECTION_LOAD, &args![idles, file]);
        }
        CHUNK_POBA | CHUNK_POEA | CHUNK_POCA => {
            e.call(FILE_NEXT_CHUNK, &args![file]);
            let offset = match chunk {
                CHUNK_POBA => EVENT_ACTIONS[0],
                CHUNK_POEA => EVENT_ACTIONS[1],
                _ => EVENT_ACTIONS[2],
            };
            e.call(EVENT_ACTION_LOAD, &args![at(this, offset), file]);
        }
        _ => {}
    }
}

fn location_swap(e: &mut Engine, buffer: u32) {
    typed_call!(
        FAMILY,
        0x0067_eff0,
        package_data::location_swap_endian(e, buffer)
    );
}

fn use_weapon_swap(e: &mut Engine, buffer: u32) {
    typed_call!(
        FAMILY,
        0x0067_ca10,
        package_data::use_weapon_swap_endian(e, buffer)
    );
}

fn three_word_swap(e: &mut Engine, buffer: u32) {
    typed_call!(FAMILY, 0x0067_ff10, schedule::swap_three_words(e, buffer));
}
