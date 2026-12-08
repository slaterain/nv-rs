//! `BGSLoadGameSubBuffer` and the queued sub-buffer maps (`fallout_misc/bgsloadgamesubbuffer.rs`):
//! the three queued maps' construction, load and teardown, the sub-buffer's save and load, the
//! load-form buffer creation and the three loaders that hand their data to references.
//!
//! Each function keeps the translation's body; its calls of a function of this family go through
//! `typed_call!`, the rest by address with `e.call`. Integer and pointer work only: every function
//! is exact.

use super::FAMILY;
use super::{defines, load_form_buffer, load_game_buffer, misc_small, refs, save_form_buffer};
use crate::dispatch;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// `00aa1070` (cdecl, byte count): the allocator the map tables come from.
const ALLOCATE_TABLE: u32 = 0x00aa_1070;
/// `00403d30` (`memset`, cdecl: destination, value, byte count).
const MEMSET: u32 = 0x0040_3d30;
/// `00438af0(this)`: the base teardown.
const BASE_TEARDOWN: u32 = 0x0043_8af0;
/// `00aa10f0(pointer)`: releases a block (cdecl, one argument).
const FREE_BLOCK: u32 = 0x00aa_10f0;
/// `__ehvec_ctor` (`00ec782f`, CRT): constructs an array of elements.
const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;
/// `004b9ba0` (thiscall): the map's first occupied bucket entry, or 0.
const MAP_FIRST_ITEM: u32 = 0x004b_9ba0;
/// `0044dee0` (thiscall): clears the sub-buffer's data pointer (its constructor).
const SUB_BUFFER_CONSTRUCT: u32 = 0x0044_dee0;
/// `00435b20` (thiscall): releases the sub-buffer's data and clears it.
const SUB_BUFFER_FREE: u32 = 0x0043_5b20;
/// `0043fcd0` (thiscall): non-zero when the reference's 3D is loaded.
const REFERENCE_LOADED_3D: u32 = 0x0043_fcd0;
/// `005d43c0` (thiscall): `this + 0x44` (the reference's extra data list).
const REFERENCE_EXTRA_LIST: u32 = 0x005d_43c0;
/// `00422940` `ExtraDataList::SetSavedAnimation` (thiscall, data).
const SET_SAVED_ANIMATION: u32 = 0x0042_2940;
/// `00422ac0` `ExtraDataList::SetSavedHavokData` (thiscall, data).
const SET_SAVED_HAVOK_DATA: u32 = 0x0042_2ac0;
/// `00401000` (cdecl, byte count): allocates a block.
const ALLOCATE_BLOCK: u32 = 0x0040_1000;
/// `00401030` (cdecl): the game's `operator delete`.
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `00401460` (cdecl: destination, source, byte count): copies bytes.
const COPY_BYTES: u32 = 0x0040_1460;
/// `0084da90` (thiscall, `RET 4`): the buffer's current read address.
const BUFFER_CURRENT: u32 = 0x0084_da90;
/// `0049bb50` (thiscall, `RET 4`): moves the buffer's position on.
const BUFFER_SKIP: u32 = 0x0049_bb50;
/// `00537e90` `BGSUnloadedFormBuffer::BGSUnloadedFormBuffer` (thiscall, `RET 4`: the data).
const UNLOADED_FORM_BUFFER_CONSTRUCT: u32 = 0x0053_7e90;

/// The save-load manager singleton pointer.
const SAVE_LOAD_MANAGER: u32 = 0x011d_e134;
/// `00851110` (thiscall): returns 0x1b.
const MANAGER_VERSION: u32 = 0x0085_1110;
/// `00401170` (thiscall): the byte at +4 (a form's type).
const BYTE_AT_4: u32 = 0x0040_1170;
/// `0050f9c0` (thiscall, form).
const SAVE_FORM_BUFFER_SET_FORM: u32 = 0x0050_f9c0;
/// `00563650` `TESObjectREFR::SaveAnimation` (thiscall, buffer).
const REFERENCE_SAVE_ANIMATION: u32 = 0x0056_3650;
/// `00562de0` `TESObjectREFR::SaveHavokData` (thiscall, buffer).
const REFERENCE_SAVE_HAVOK_DATA: u32 = 0x0056_2de0;
/// `00847dd0` (thiscall): the save-form buffer's teardown.
const SAVE_FORM_BUFFER_DESTRUCT: u32 = 0x0084_7dd0;
/// `"SAVELOAD: Form '%s' %08X passed to BGSLoadGameSubBuffer::SaveAnimation() is not a
/// reference"` (both savers pass it).
const NOT_A_REFERENCE_FORMAT: u32 = 0x0108_2228;
/// The eh vector destructor iterator (`00ec5fce`, stdcall: array, element size, count, destructor).
const VECTOR_DESTRUCT: u32 = 0x00ec_5fce;
/// The player pointer (`011dea3c`).
const PLAYER: u32 = 0x011d_ea3c;
/// `PlayerCharacter::GetAnimation` (`00950a60`, thiscall, `RET 4`: a byte).
const PLAYER_GET_ANIMATION: u32 = 0x0095_0a60;
/// `0049b050` (thiscall, `RET 4`): loads an animation from the load-form buffer.
const ANIMATION_LOAD: u32 = 0x0049_b050;
/// `005636e0` (thiscall, `RET 4`): a reference's animation load from the buffer.
const REFERENCE_LOAD_ANIMATION: u32 = 0x0056_36e0;
/// `0081db60` (thiscall, `RET 4`): the load-form buffer's scalar deleting destructor.
const LOAD_FORM_BUFFER_DELETE: u32 = 0x0081_db60;
/// `009306d0` (`MobileObject::GetCharController`).
const GET_CHAR_CONTROLLER: u32 = 0x0093_06d0;
/// `00928a50` (`MiddleHighProcess::LoadCharController`, `RET 4`).
const PROCESS_LOAD_CHAR_CONTROLLER: u32 = 0x0092_8a50;
/// `00562ed0` `TESObjectREFR::LoadHavokData` (thiscall, `RET 4`).
const REFERENCE_LOAD_HAVOK_DATA: u32 = 0x0056_2ed0;
/// The load warnings (format, name, id).
const WARNING_NOT_A_REFERENCE: u32 = 0x0108_2098;
const WARNING_NO_ANIMATION: u32 = 0x0108_20e0;
const WARNING_NOT_A_REFERENCE_FOR_CONTROLLER: u32 = 0x0108_2130;
const WARNING_NOT_AN_ACTOR: u32 = 0x0108_2178;
const WARNING_NO_CHAR_CONTROLLER: u32 = 0x0108_21d0;
/// `007037c0` (thiscall, `RET 4`): the load-form buffer's form setter.
const LOAD_FORM_BUFFER_SET_FORM: u32 = 0x0070_37c0;
/// `008a8150` (thiscall, `RET 4`): the load-form buffer's version setter.
const LOAD_FORM_BUFFER_SET_VERSION: u32 = 0x008a_8150;
/// `006b8310` (thiscall, `RET 4`): returns a map item to the allocator at +0xc.
const MAP_FREE_ITEM: u32 = 0x006b_8310;

// Typed from 00865570
/// Folded append wrapper: reads position at +0xc and forwards the low byte of the last stack
/// argument to the positioned save-buffer writer.
pub fn append_bytes(e: &mut Engine, this: Ptr, source: Ptr, size: u32, no_separator: u8) {
    let position = e.mem.u32(this.addr().wrapping_add(0xc));
    typed_call!(
        FAMILY,
        0x0086_5ce0,
        super::savegame_buffer::write_at(e, this, source, size, position, no_separator)
    );
}

// Typed from 008656c0
/// Stores the vtable `010822a8`, the bucket count at +4 and 0 at +0xc, allocates `4 * count`
/// bytes for the table (+8) and zeroes it. Returns `this`.
pub fn fn_008656c0(e: &mut Engine, this: Ptr, bucket_count: u32) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, 0x0108_22a8);
    e.mem.set_u32(t.wrapping_add(4), bucket_count);
    e.mem.set_u32(t.wrapping_add(0xc), 0);
    let bytes = e.mem.u32(t.wrapping_add(4)) << 2;
    let table = e.call(ALLOCATE_TABLE, &args![bytes]).u32();
    e.mem.set_u32(t.wrapping_add(8), table);
    let bytes = e.mem.u32(t.wrapping_add(4)) << 2;
    let table = e.mem.u32(t.wrapping_add(8));
    e.call(MEMSET, &args![table, 0u32, bytes]);
    this
}

// Typed from 00865660
/// `008656c0(this, word)`, then the vtable `01082288`. Returns `this`.
pub fn fn_00865660(e: &mut Engine, this: Ptr, word: u32) -> Ptr {
    typed_call!(FAMILY, 0x0086_56c0, fn_008656c0(e, this, word));
    e.mem.set_u32(this.addr(), 0x0108_2288);
    this
}

// Typed from 00865200
/// `00865660(this, 0x25)`; `EAX` is whatever that returns (it returns `this`).
pub fn fn_00865200(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(FAMILY, 0x0086_5660, fn_00865660(e, this, 0x25)).addr()
}

// Typed from 00865840
/// Stores the vtable `010822a8`, runs `00438af0(this)` and releases the block at +8. `EAX` is
/// the release call's result, returned here.
pub fn fn_00865840(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.set_u32(this.addr(), 0x0108_22a8);
    e.call(BASE_TEARDOWN, &args![this]);
    let block = e.mem.u32(this.addr().wrapping_add(8));
    e.call(FREE_BLOCK, &args![block]).u32()
}

// Typed from 008657e0
/// Stores the vtable `01082288`, runs `00438af0(this)` and then `00865840`; `EAX` is the
/// latter's result.
pub fn fn_008657e0(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.set_u32(this.addr(), 0x0108_2288);
    e.call(BASE_TEARDOWN, &args![this]);
    typed_call!(FAMILY, 0x0086_5840, fn_00865840(e, this))
}

// Typed from 008651d0
/// Constructs the array of three 0x10-byte elements at `this` with `__ehvec_ctor` (element
/// constructor `00865200`, element destructor `008657e0`). Returns `this`.
pub fn fn_008651d0(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(
        VECTOR_CONSTRUCT,
        &args![this, 0x10u32, 3u32, 0x0086_5200u32, 0x0086_57e0u32],
    );
    this
}

// Typed from 00865870
/// `NiTMap<TESForm*,BGSLoadGameSubBuffer>::NewItem` (Xbox PDB name in the engine map): calls
/// `00865900` with `ECX` = `this + 0xc` and passes on its pointer result.
pub fn fn_00865870(e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(typed_call!(
        FAMILY,
        0x0086_5900,
        fn_00865900(e, this.byte_add(0xc))
    ))
}

// Typed from 00865390
/// `BGSSaveLoadQueuedSubBufferMap::LoadQueuedSubBuffers` (Xbox PDB name in the engine map):
/// walks the map of kind `kind` (`this + 0x10 * kind`; 0 animation, 1 character controller, 2
/// Havok data). For each queued form whose 3D is loaded, or that is not a reference, the kind's
/// loader loads the sub-buffer; otherwise kind 0 frees it when the reference's vtable +0x100
/// says so or else hands it to the reference's extra data as its saved animation, kind 1 frees
/// it, and kind 2 hands it over as saved Havok data. Ends with the map's teardown.
pub fn load_queued_sub_buffers(e: &mut Engine, this: Ptr, kind: i32) {
    let map = this.addr().wrapping_add((kind as u32) << 4);
    // Locals: position at +0, form at +4, the sub-buffer at +8.
    e.with_stack(0xc, |e, locals| {
        let position = locals.addr();
        let form_slot = position + 4;
        let sub_buffer = position + 8;
        let first = e.call(MAP_FIRST_ITEM, &args![map]).u32();
        e.mem.set_u32(position, first);
        while e.mem.u32(position) != 0 {
            e.mem.set_u32(form_slot, 0);
            e.call(SUB_BUFFER_CONSTRUCT, &args![sub_buffer]);
            typed_call!(
                FAMILY,
                0x0086_5730,
                fn_00865730(
                    e,
                    Ptr::new(map),
                    Ptr::new(position),
                    Ptr::new(form_slot),
                    Ptr::new(sub_buffer)
                )
            );
            let mut load = true;
            let mut reference = 0u32;
            let mut frees = 0u32;
            let form = e.mem.u32(form_slot);
            if e.vcall(form, 0xf0, &[]).bool() {
                reference = e.mem.u32(form_slot);
                load = e.call(REFERENCE_LOADED_3D, &args![reference]).u32() != 0;
                if e.vcall(reference, 0x100, &[]).bool() {
                    frees = reference;
                }
            }
            if load {
                let form = e.mem.u32(form_slot);
                match kind {
                    0 => {
                        typed_call!(
                            FAMILY,
                            0x0086_4b00,
                            bgs_load_game_sub_buffer_load_animation(e, Ptr::new(sub_buffer), form)
                        );
                    }
                    1 => {
                        typed_call!(
                            FAMILY,
                            0x0086_4c50,
                            bgs_load_game_sub_buffer_load_char_controller(
                                e,
                                Ptr::new(sub_buffer),
                                form
                            )
                        );
                    }
                    2 => {
                        typed_call!(
                            FAMILY,
                            0x0086_4d80,
                            bgs_load_game_sub_buffer_load_havok_data(e, Ptr::new(sub_buffer), form)
                        );
                    }
                    _ => {}
                }
            } else {
                match kind {
                    0 => {
                        if frees != 0 {
                            e.call(SUB_BUFFER_FREE, &args![sub_buffer]);
                        } else if reference != 0 {
                            let data = typed_call!(
                                leaf::FAMILY,
                                0x0055_9450,
                                leaf::word_at_0(e, sub_buffer)
                            );
                            let list = e.call(REFERENCE_EXTRA_LIST, &args![reference]).u32();
                            e.call(SET_SAVED_ANIMATION, &args![list, data]);
                        }
                    }
                    1 => {
                        e.call(SUB_BUFFER_FREE, &args![sub_buffer]);
                    }
                    2 => {
                        if reference != 0 {
                            let data = typed_call!(
                                leaf::FAMILY,
                                0x0055_9450,
                                leaf::word_at_0(e, sub_buffer)
                            );
                            let list = e.call(REFERENCE_EXTRA_LIST, &args![reference]).u32();
                            e.call(SET_SAVED_HAVOK_DATA, &args![list, data]);
                        }
                    }
                    _ => {}
                }
            }
        }
    });
    e.call(BASE_TEARDOWN, &args![map]);
}

// Typed from 00865360
/// Loads the queued sub-buffers of all three kinds (`00865390` with 0, 1, 2).
pub fn fn_00865360(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x0086_5390, load_queued_sub_buffers(e, this, 0));
    typed_call!(FAMILY, 0x0086_5390, load_queued_sub_buffers(e, this, 1));
    typed_call!(FAMILY, 0x0086_5390, load_queued_sub_buffers(e, this, 2));
}

// Typed from 00865120
/// Copies the save-form buffer `buffer` into a new block stored at `this + 0`: one version byte,
/// the buffer's size in the variable-sized encoding, then the buffer's bytes. Nothing happens
/// for an empty buffer.
pub fn fn_00865120(e: &mut Engine, this: Ptr, buffer: Ptr) {
    let size = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, buffer));
    if size == 0 {
        return;
    }
    let size_length = typed_call!(FAMILY, 0x0084_5f70, defines::fn_00845f70(e, size));
    let total = size.wrapping_add(size_length).wrapping_add(1);
    let block = e.call(ALLOCATE_BLOCK, &args![total]).u32();
    e.mem.set_u32(this.addr(), block);
    let mut cursor = e.mem.u32(this.addr());
    let version_at = cursor;
    let version = typed_call!(
        FAMILY,
        0x008a_81c0,
        load_form_buffer::get_version(e, buffer)
    );
    e.mem.set_u8(version_at, version);
    cursor = cursor.wrapping_add(1);
    typed_call!(
        FAMILY,
        0x0084_5fc0,
        defines::save_variable_sized_value_to_buffer(e, cursor, size)
    );
    cursor = cursor.wrapping_add(size_length);
    let source = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, buffer));
    e.call(COPY_BYTES, &args![cursor, source, size]);
}

// Typed from 00865510
/// `BGSLoadGameSubBuffer::SaveGame` (Xbox PDB name in the engine map): reads the size stored
/// after the version byte of the data at `this + 0`, writes it to the save buffer and appends
/// the bytes that follow it (without separator).
pub fn bgs_load_game_sub_buffer_save_game(e: &mut Engine, this: Ptr, save_buffer: Ptr) {
    let mut cursor = e.mem.u32(this.addr()).wrapping_add(1);
    let size = e.with_stack(4, |e, value| {
        let read = typed_call!(
            FAMILY,
            0x0084_6080,
            defines::load_variable_sized_value_from_buffer(e, cursor, value)
        );
        cursor = read.wrapping_add(cursor);
        e.mem.u32(value.addr())
    });
    typed_call!(
        FAMILY,
        0x0086_5f60,
        super::savegame_buffer::save_variable_sized_value(e, save_buffer, size)
    );
    typed_call!(
        FAMILY,
        0x0086_5570,
        append_bytes(e, save_buffer, Ptr::new(cursor), size, 1)
    );
}

/// The body `00864f20` and `00865020` share: when `form` is a reference (vtable +0xF0), builds a
/// save-form buffer on the stack for it, lets the reference write into it through `save` and
/// copies it into this sub-buffer; otherwise logs the "not a reference" warning.
#[allow(clippy::cast_possible_truncation)] // The version is one byte, as the exe's AL.
fn save_reference_data(e: &mut Engine, this: Ptr, form: Ptr, save: u32) {
    if e.vcall(form.addr(), 0xf0, &[]).bool() {
        let reference = form;
        e.with_stack(0x24, |e, buffer| {
            typed_call!(FAMILY, 0x0086_59c0, save_form_buffer::construct(e, buffer));
            let manager = e.global::<u32>(SAVE_LOAD_MANAGER);
            let version = e.call(MANAGER_VERSION, &args![manager]).u32() as u8;
            let form_type = e.call(BYTE_AT_4, &args![form]).u32();
            // The change flags are an object passed by value: built in its argument slot.
            let flags = e.with_stack(4, |e, slot| {
                typed_call!(
                    dispatch::FAMILY,
                    0x008c_71b0,
                    dispatch::refs::store_word(e, slot, 4u32)
                );
                e.mem.u32(slot.addr())
            });
            let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
            typed_call!(
                FAMILY,
                0x0086_5ad0,
                save_form_buffer::fn_00865ad0(e, buffer, form_id, flags, form_type, version)
            );
            e.call(SAVE_FORM_BUFFER_SET_FORM, &args![buffer, form]);
            e.call(save, &args![reference, buffer]);
            typed_call!(FAMILY, 0x0086_5120, fn_00865120(e, this, buffer));
            e.call(SAVE_FORM_BUFFER_DESTRUCT, &args![buffer]);
        });
    } else {
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
        let name = e.vcall(form.addr(), 0x130, &[]).u32();
        e.call(0x0084_5cc0, &args![NOT_A_REFERENCE_FORMAT, name, form_id]);
    }
}

// Typed from 00864f20
/// Saves a reference's animation into this sub-buffer (`TESObjectREFR::SaveAnimation`, through a
/// save-form buffer); a form that is not a reference only logs a warning.
pub fn fn_00864f20(e: &mut Engine, this: Ptr, form: Ptr) {
    save_reference_data(e, this, form, REFERENCE_SAVE_ANIMATION);
}

// Typed from 00865020
/// Saves a reference's Havok data into this sub-buffer (`TESObjectREFR::SaveHavokData`, through
/// a save-form buffer); a form that is not a reference only logs the same warning.
pub fn fn_00865020(e: &mut Engine, this: Ptr, form: Ptr) {
    save_reference_data(e, this, form, REFERENCE_SAVE_HAVOK_DATA);
}

// Typed from 00865220
/// The destructor of the three queued sub-buffer maps at `this` (0x10 bytes each): frees every
/// queued sub-buffer, tears each map down, then runs the eh vector destructor iterator over the
/// array with `008657e0`.
pub fn fn_00865220(e: &mut Engine, this: Ptr) {
    for index in 0u32..3 {
        let map = this.addr().wrapping_add(index << 4);
        e.with_stack(0xc, |e, locals| {
            let position = locals.addr();
            let form_slot = position + 4;
            let sub_buffer = position + 8;
            let first = e.call(MAP_FIRST_ITEM, &args![map]).u32();
            e.mem.set_u32(position, first);
            while e.mem.u32(position) != 0 {
                e.mem.set_u32(form_slot, 0);
                e.call(SUB_BUFFER_CONSTRUCT, &args![sub_buffer]);
                typed_call!(
                    FAMILY,
                    0x0086_5730,
                    fn_00865730(
                        e,
                        Ptr::new(map),
                        Ptr::new(position),
                        Ptr::new(form_slot),
                        Ptr::new(sub_buffer)
                    )
                );
                e.call(SUB_BUFFER_FREE, &args![sub_buffer]);
            }
        });
        e.call(BASE_TEARDOWN, &args![map]);
    }
    e.call(VECTOR_DESTRUCT, &args![this, 0x10u32, 3u32, 0x0086_57e0u32]);
}

/// `SaveGameWarning` with the form's name (vtable `+0x130`) and id.
fn warn_with_form(e: &mut Engine, format: u32, form: u32) {
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
    let name = e.vcall(form, 0x130, &args![]).u32();
    e.call(0x0084_5cc0, &args![format, name, id]);
}

/// The load-form buffer's deleting destructor when there is one (`0081db60` with 1).
fn delete_load_form_buffer(e: &mut Engine, buffer: u32) {
    if buffer != 0 {
        e.call(LOAD_FORM_BUFFER_DELETE, &args![buffer, 1u32]);
    }
}

// Typed from 00864b00
/// `BGSLoadGameSubBuffer::LoadAnimation` (Xbox PDB; `thiscall`, `RET 4`): a form equal to the
/// player's `007af430` word becomes the player (and marks it). The data goes into a load-form
/// buffer. For a reference: an actor loads it into its animation, warning when it has none;
/// another reference loads it itself. Not a reference: a warning. The buffer is deleted.
pub fn bgs_load_game_sub_buffer_load_animation(e: &mut Engine, this: Ptr, form: u32) {
    let mut form = form;
    let mut is_player = 0u32;
    let player = e.global::<u32>(PLAYER);
    if form == typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, player)) {
        is_player = 1;
        form = e.global::<u32>(PLAYER);
    }
    let buffer = typed_call!(
        FAMILY,
        0x0086_4e20,
        bgs_load_game_sub_buffer_create_load_form_buffer(e, this, form)
    );
    if e.vcall(form, 0xf0, &args![]).bool() {
        if e.vcall(form, 0x100, &args![]).bool() {
            let animation = if form == e.global::<u32>(PLAYER) {
                let player = e.global::<u32>(PLAYER);
                e.call(PLAYER_GET_ANIMATION, &args![player, is_player])
                    .u32()
            } else {
                e.vcall(form, 0x1e4, &args![]).u32()
            };
            if animation != 0 {
                e.call(ANIMATION_LOAD, &args![animation, buffer]);
            } else {
                warn_with_form(e, WARNING_NO_ANIMATION, form);
            }
        } else {
            e.call(REFERENCE_LOAD_ANIMATION, &args![form, buffer]);
        }
    } else {
        warn_with_form(e, WARNING_NOT_A_REFERENCE, form);
    }
    delete_load_form_buffer(e, buffer);
}

// Typed from 00864c50
/// `BGSLoadGameSubBuffer::LoadCharController` (Xbox PDB; `thiscall`, `RET 4`): the data in a
/// load-form buffer is loaded by the process of an actor that has a character controller; a
/// warning for an actor without one, a reference that is no actor, or a form that is no
/// reference. The buffer is deleted.
pub fn bgs_load_game_sub_buffer_load_char_controller(e: &mut Engine, this: Ptr, form: u32) {
    let buffer = typed_call!(
        FAMILY,
        0x0086_4e20,
        bgs_load_game_sub_buffer_create_load_form_buffer(e, this, form)
    );
    if e.vcall(form, 0xf0, &args![]).bool() {
        if e.vcall(form, 0xfc, &args![]).bool() {
            if e.call(GET_CHAR_CONTROLLER, &args![form]).u32() != 0 {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, form));
                e.call(PROCESS_LOAD_CHAR_CONTROLLER, &args![process, buffer]);
            } else {
                warn_with_form(e, WARNING_NO_CHAR_CONTROLLER, form);
            }
        } else {
            warn_with_form(e, WARNING_NOT_AN_ACTOR, form);
        }
    } else {
        warn_with_form(e, WARNING_NOT_A_REFERENCE_FOR_CONTROLLER, form);
    }
    delete_load_form_buffer(e, buffer);
}

// Typed from 00864d80
/// `BGSLoadGameSubBuffer::LoadHavokData` (Xbox PDB; `thiscall`, `RET 4`): a reference loads the
/// data from a load-form buffer; otherwise a warning. The buffer is deleted.
pub fn bgs_load_game_sub_buffer_load_havok_data(e: &mut Engine, this: Ptr, form: u32) {
    let buffer = typed_call!(
        FAMILY,
        0x0086_4e20,
        bgs_load_game_sub_buffer_create_load_form_buffer(e, this, form)
    );
    if e.vcall(form, 0xf0, &args![]).bool() {
        e.call(REFERENCE_LOAD_HAVOK_DATA, &args![form, buffer]);
    } else {
        warn_with_form(e, WARNING_NOT_A_REFERENCE, form);
    }
    delete_load_form_buffer(e, buffer);
}

// Typed from 00864e20
/// `BGSLoadGameSubBuffer::CreateLoadFormBuffer` (Xbox PDB; `thiscall`, `RET 4`): a new load-form
/// buffer (0x30 bytes) for `form` with the data's version byte, over the data at `this + 0`. The
/// sub-buffer gives the data up. Answers the buffer.
pub fn bgs_load_game_sub_buffer_create_load_form_buffer(
    e: &mut Engine,
    this: Ptr,
    form: u32,
) -> u32 {
    let block = e.call(ALLOCATE_BLOCK, &args![0x30u32]).u32();
    let buffer = if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x0086_43b0,
            load_form_buffer::construct(e, Ptr::new(block))
        )
        .addr()
    };
    let data = e.mem.u32(this.addr());
    e.call(LOAD_FORM_BUFFER_SET_FORM, &args![buffer, form]);
    let version = u32::from(e.mem.u8(data));
    e.call(LOAD_FORM_BUFFER_SET_VERSION, &args![buffer, version]);
    e.with_stack(4, |e, size| {
        let data = e.mem.u32(this.addr());
        let read = typed_call!(
            FAMILY,
            0x0084_6080,
            defines::load_variable_sized_value_from_buffer(e, data.wrapping_add(1), size)
        );
        let start = read.wrapping_add(1);
        let total = e.mem.u32(size.addr()).wrapping_add(start);
        let data = e.mem.u32(this.addr());
        typed_call!(
            FAMILY,
            0x0086_47f0,
            load_game_buffer::set_buffer(e, Ptr::new(buffer), Ptr::new(data), total, start)
        );
    });
    e.mem.set_u32(this.addr(), 0);
    buffer
}

// Typed from 008652f0
/// `BGSSaveLoadQueuedSubBufferMap::QueueSubBuffer` (Xbox PDB; `thiscall`, `RET 0xc`: kind, load
/// buffer, form): loads a sub-buffer from the load buffer; when it holds data it is set into
/// the kind's map under `form`, or without one under the load buffer's form.
pub fn bgs_save_load_queued_sub_buffer_map_queue_sub_buffer(
    e: &mut Engine,
    this: Ptr,
    kind: u32,
    buffer: u32,
    form: u32,
) {
    e.with_stack(4, |e, sub_buffer| {
        e.call(SUB_BUFFER_CONSTRUCT, &args![sub_buffer]);
        typed_call!(
            FAMILY,
            0x0086_55a0,
            bgs_load_game_sub_buffer_load_game(e, sub_buffer, buffer)
        );
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, sub_buffer)) == 0 {
            return;
        }
        let key = if form != 0 {
            form
        } else {
            e.vcall(buffer, 4, &args![]).u32()
        };
        let data = e.mem.u32(sub_buffer.addr());
        let map = (kind << 4).wrapping_add(this.addr());
        typed_call!(
            FAMILY,
            0x0084_4700,
            refs::set_at(e, Ptr::new(map), key, data)
        );
    });
}

// Typed from 008655a0
/// `BGSLoadGameSubBuffer::LoadGame` (Xbox PDB; `thiscall`, `RET 4`): reads a size from the load
/// buffer; for a non-zero size a block of version byte, size encoding and data is made and kept
/// with `00537e90`: the version from the buffer's vtable slot 0, the data copied from the
/// buffer's current address; the buffer then moves past it.
pub fn bgs_load_game_sub_buffer_load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    let size = typed_call!(
        FAMILY,
        0x0086_4a60,
        load_game_buffer::load_variable(e, Ptr::new(buffer))
    );
    if size == 0 {
        return;
    }
    let length = typed_call!(FAMILY, 0x0084_5f70, defines::fn_00845f70(e, size));
    let total = size.wrapping_add(length).wrapping_add(1);
    let block = e.call(ALLOCATE_BLOCK, &args![total]).u32();
    e.call(UNLOADED_FORM_BUFFER_CONSTRUCT, &args![this, block]);
    let version = e.vcall(buffer, 0, &args![]).u8();
    e.mem.set_u8(block, version);
    let mut cursor = block.wrapping_add(1);
    typed_call!(
        FAMILY,
        0x0084_5fc0,
        defines::save_variable_sized_value_to_buffer(e, cursor, size)
    );
    cursor = cursor.wrapping_add(length);
    let source = e.call(BUFFER_CURRENT, &args![buffer, size]).u32();
    e.call(COPY_BYTES, &args![cursor, source, size]);
    e.call(BUFFER_SKIP, &args![buffer, size]);
}

// Typed from 00865690
/// Scalar deleting destructor (engine map: `NiTMap<TESForm*, BGSLoadGameSubBuffer>`; `RET 4`):
/// `008657e0`, then `operator delete` on flag bit 0. Answers `this`.
pub fn fn_00865690(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0086_57e0, fn_008657e0(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00865730
/// The map entry at `*position` (next, key at +4, value at +8) gives its key and value; the
/// position moves to the next entry of the bucket, or of the following buckets, or to 0.
pub fn fn_00865730(e: &mut Engine, this: Ptr, position: Ptr, key: Ptr, value: Ptr) {
    let item = e.mem.u32(position.addr());
    e.mem.set_u32(key.addr(), e.mem.u32(item.wrapping_add(4)));
    e.mem.set_u32(value.addr(), e.mem.u32(item.wrapping_add(8)));
    let next = e.mem.u32(item);
    if next != 0 {
        e.mem.set_u32(position.addr(), next);
        return;
    }
    let item_key = e.mem.u32(item.wrapping_add(4));
    let mut bucket = e
        .vcall(this.addr(), 4, &args![item_key])
        .u32()
        .wrapping_add(1);
    while bucket < e.mem.u32(this.addr().wrapping_add(4)) {
        let table = e.mem.u32(this.addr().wrapping_add(8));
        let entry = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
        if entry != 0 {
            e.mem.set_u32(position.addr(), entry);
            return;
        }
        bucket = bucket.wrapping_add(1);
    }
    e.mem.set_u32(position.addr(), 0);
}

// Typed from 00865890
/// Stores a fresh change-flags word (`008c71b0` with 0 on a local) as the item's value (+8) and
/// returns the item to the allocator at +0xc.
pub fn fn_00865890(e: &mut Engine, this: Ptr, item: u32) {
    let flags = e.with_stack(4, |e, local| {
        typed_call!(
            dispatch::FAMILY,
            0x008c_71b0,
            dispatch::refs::store_word(e, local, 0u32)
        );
        e.mem.u32(local.addr())
    });
    e.mem.set_u32(item.wrapping_add(8), flags);
    e.call(MAP_FREE_ITEM, &args![this.addr().wrapping_add(0xc), item]);
}

// Typed from 008658d0
/// Scalar deleting destructor of the `NiTMapBase` under `00865690` (engine map name; `RET 4`):
/// `00865840`, then `operator delete` on flag bit 0. Answers `this`.
pub fn fn_008658d0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0086_5840, fn_00865840(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00865900
/// A new 0xc-byte map item (`00401000`, constructed by `00865980`), null when the allocation
/// fails.
pub fn fn_00865900(e: &mut Engine, _this: Ptr) -> u32 {
    let block = e.call(ALLOCATE_BLOCK, &args![0xcu32]).u32();
    if block == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x0086_5980,
        misc_small::fn_00865980(e, Ptr::new(block))
    )
    .addr()
}

/// This module's functions, by exe address.
pub fn funcs() -> Vec<(u32, engine_core::abi::AbiFn)> {
    use engine_core::entry;
    vec![
        entry!(0x0086_5570, append_bytes(Ptr, Ptr, u32, u8)),
        entry!(0x0086_56c0, fn_008656c0(Ptr, u32) -> Ptr),
        entry!(0x0086_5660, fn_00865660(Ptr, u32) -> Ptr),
        entry!(0x0086_5200, fn_00865200(Ptr) -> u32),
        entry!(0x0086_5840, fn_00865840(Ptr) -> u32),
        entry!(0x0086_57e0, fn_008657e0(Ptr) -> u32),
        entry!(0x0086_51d0, fn_008651d0(Ptr) -> Ptr),
        entry!(0x0086_5870, fn_00865870(Ptr) -> Ptr),
        entry!(0x0086_5390, load_queued_sub_buffers(Ptr, i32)),
        entry!(0x0086_5360, fn_00865360(Ptr)),
        entry!(0x0086_5120, fn_00865120(Ptr, Ptr)),
        entry!(0x0086_5510, bgs_load_game_sub_buffer_save_game(Ptr, Ptr)),
        entry!(0x0086_4f20, fn_00864f20(Ptr, Ptr)),
        entry!(0x0086_5020, fn_00865020(Ptr, Ptr)),
        entry!(0x0086_5220, fn_00865220(Ptr)),
        entry!(
            0x0086_4b00,
            bgs_load_game_sub_buffer_load_animation(Ptr, u32)
        ),
        entry!(
            0x0086_4c50,
            bgs_load_game_sub_buffer_load_char_controller(Ptr, u32)
        ),
        entry!(
            0x0086_4d80,
            bgs_load_game_sub_buffer_load_havok_data(Ptr, u32)
        ),
        entry!(
            0x0086_4e20,
            bgs_load_game_sub_buffer_create_load_form_buffer(Ptr, u32) -> u32
        ),
        entry!(
            0x0086_52f0,
            bgs_save_load_queued_sub_buffer_map_queue_sub_buffer(Ptr, u32, u32, u32)
        ),
        entry!(0x0086_55a0, bgs_load_game_sub_buffer_load_game(Ptr, u32)),
        entry!(0x0086_5690, fn_00865690(Ptr, u32) -> Ptr),
        entry!(0x0086_5730, fn_00865730(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x0086_5890, fn_00865890(Ptr, u32)),
        entry!(0x0086_58d0, fn_008658d0(Ptr, u32) -> Ptr),
        entry!(0x0086_5900, fn_00865900(Ptr) -> u32),
    ]
}
