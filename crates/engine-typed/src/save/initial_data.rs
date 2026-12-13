//! `BGSSaveLoadInitialData` (`fallout_misc/bgssaveloadinitialdata.rs`): the initial data of a
//! changed form - its kind (from the form's type and change flags), its size, the record
//! conversions for cells and references, the save and load of each kind, applying a loaded record
//! and creating the reference a created record describes.
//!
//! Each function keeps the translation's body and call structure: a callee this family already
//! holds goes through `typed_call!`, the rest by address with `e.call`. Integer and pointer work
//! only: the one float (a cell coordinate) goes through the x87 quiet and truncation, as the
//! translation does.

use super::FAMILY;
use engine_core::layout;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// `BGSSaveLoadInitialData::InitialDataTypeData` (Xbox PDB): three bytes per kind, `cSize` at
/// +0, `bRefType` at +1, `bCellType` at +2.
const INITIAL_DATA_TYPE_DATA: u32 = 0x011a_2230;
/// The save/load game object pointer.
const SAVE_LOAD_GAME_POINTER: u32 = 0x011d_df38;
/// The data handler pointer.
const DATA_HANDLER_POINTER: u32 = 0x011c_3f2c;
/// The player character pointer.
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
/// `TES` pointer.
const TES_POINTER: u32 = 0x011d_ea10;

/// The form id of a world-space index (or the index itself when accepted).
const FORM_ID_OF_INDEX: u32 = 0x0084_6d20;
/// The world-space index of a form id.
const INDEX_OF_FORM_ID: u32 = 0x0084_6c90;
/// Numeric id getter and setter on a compact id.
const GET_NUMERIC_ID: u32 = 0x0085_3500;
const SET_NUMERIC_ID: u32 = 0x0085_3570;
/// Form lookup by id (cdecl).
const LOOKUP_FORM: u32 = 0x0048_39c0;
/// `GetLocationCellOrWorld(form, &cell, &world)`.
const GET_LOCATION_CELL_OR_WORLD: u32 = 0x0084_6190;
/// `TESWorldSpace::GetCellFromCellCoord(this, x, y)`.
const WORLD_GET_CELL_FROM_CELL_COORD: u32 = 0x0058_75a0;
/// Truncates a `float` argument to an integer.
const FLOAT_TO_INT: u32 = 0x0040_6d90;
/// The form's type byte (+4).
const FORM_TYPE: u32 = 0x0040_1170;
/// True for the reference form types.
const IS_REFERENCE_TYPE: u32 = 0x0056_4900;
/// The data handler's report for a form id.
const DATA_HANDLER_ID_TEST: u32 = 0x0046_9860;
/// True when any bit of a mask is set in a flags word.
const FLAGS_TEST: u32 = 0x0042_80f0;
/// `BGSSaveLoadFile::Read(this, destination, size)`.
const FILE_READ: u32 = 0x0084_6300;
/// Reads bytes from a load game buffer.
const BUFFER_READ: u32 = 0x0086_4980;
/// `memcpy(destination, source, size)`.
const MEMCPY: u32 = 0x0040_1460;

/// Cell getters and the detach-time setter.
const CELL_GET_WORLD_SPACE: u32 = 0x0054_ddd0;
const CELL_GET_DATA_X: u32 = 0x0054_4c30;
const CELL_GET_DATA_Y: u32 = 0x0054_4c60;
const CELL_GET_DETACH_TIME: u32 = 0x0054_6af0;
const CELL_SET_DETACH_TIME: u32 = 0x0054_6b10;
/// Writes bytes to the save buffer.
const BUFFER_WRITE: u32 = 0x0086_5e50;
/// Reference world space and parent cell.
const REFERENCE_GET_WORLD_SPACE: u32 = 0x0057_5d70;
const REFERENCE_PARENT_CELL: u32 = 0x008d_6f30;
/// Pointers to a reference's location and angle.
const REFERENCE_LOCATION: u32 = 0x0043_6aa0;
const REFERENCE_ANGLE: u32 = 0x0043_0830;
/// A reference's extra data list.
const REFERENCE_EXTRA_LIST: u32 = 0x005d_43c0;
/// Extra data getters.
const EXTRA_GET_LEV_CREA_ORIGINAL_BASE: u32 = 0x0042_16f0;
const EXTRA_GET_SAVED_HAVOK_DATA: u32 = 0x0042_2b90;
/// `TESObjectREFR::GetRefPersists`.
const REFERENCE_GET_PERSISTS: u32 = 0x0056_53d0;
/// A bool asked when slot 0xfc answers true.
const REFERENCE_FLAG_TEST: u32 = 0x0057_4900;
/// `SaveGameWarning(format, ...)`.
const SAVE_GAME_WARNING: u32 = 0x0084_5cc0;
/// Builds a change-flags word from a value.
const CHANGE_FLAGS_CONSTRUCT: u32 = 0x008c_71b0;
/// `BGSLoadGameSubBuffer::SaveGame(this, buffer)`.
const SUB_BUFFER_SAVE_GAME: u32 = 0x0086_5510;
/// Start and finish a variable-sized value in the save buffer.
const BUFFER_START_VARIABLE_SIZED_VALUE: u32 = 0x0086_5f20;
const BUFFER_SAVE_VARIABLE_SIZED_VALUE: u32 = 0x0086_5ff0;
/// `TESObjectREFR::SaveHavokData(this, buffer)`.
const REFERENCE_SAVE_HAVOK_DATA: u32 = 0x0056_2de0;

/// `__RTDynamicCast` and the two type descriptors.
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const CAST_SOURCE_TYPE: u32 = 0x0118_3028;
const CAST_TARGET_TYPE: u32 = 0x0118_3108;
/// The `ReferenceInitialData` constructor.
const REFERENCE_DATA_CONSTRUCT: u32 = 0x0084_9280;
/// Sets a reference's location and angle.
const REFERENCE_SET_LOCATION: u32 = 0x0057_5830;
const REFERENCE_SET_ANGLE: u32 = 0x0057_5700;
/// A folded one-word getter on a world space.
const FOLDED_GETTER: u32 = 0x005f_36f0;
/// `ExtraDataList::SetPersistentCell(this, cell)`.
const EXTRA_SET_PERSISTENT_CELL: u32 = 0x0041_d390;
/// Places a created reference.
const DATA_HANDLER_PLACE_REFERENCE: u32 = 0x0046_98a0;
/// A bound object's name.
const BOUND_OBJECT_NAME: u32 = 0x0044_0e30;
/// `"UNKNOWN"`.
const UNKNOWN_TEXT: u32 = 0x0101_5890;
/// Sets a form's deleted flag.
const FORM_SET_DELETED: u32 = 0x0046_a010;
/// `BGSSaveLoadGame::DeleteForm(this, form)`.
const GAME_DELETE_FORM: u32 = 0x0084_a9f0;
/// A folded step on the load buffer.
const BUFFER_FOLDED_STEP: u32 = 0x0070_37c0;
/// `TESObjectREFR::Update3DPosition`.
const REFERENCE_UPDATE_3D_POSITION: u32 = 0x0056_2020;
/// `BGSSaveLoadGame::CancelInitPackageLocations(this, reference)`.
const GAME_CANCEL_INIT_PACKAGE_LOCATIONS: u32 = 0x0084_a580;
/// True skips placing the player.
const GAME_PLAYER_TEST: u32 = 0x0063_ef00;
/// Bit 0 of a cell's flags byte.
const CELL_FLAG_ZERO_TEST: u32 = 0x0042_5fd0;
/// `TESObjectREFR::MoveRefToNewSpace(reference, cell, world)`.
const REFERENCE_MOVE_TO_NEW_SPACE: u32 = 0x0057_3800;
/// `TES::IsCellLoaded(this, cell, 0)`.
const TES_IS_CELL_LOADED: u32 = 0x0045_11e0;
/// `BGSSaveLoadGame::QueueSubBuffer(this, 2, buffer, 0)`.
const GAME_QUEUE_SUB_BUFFER: u32 = 0x0084_a810;
/// `BGSSaveLoadGame::ClearForm(this, form)`.
const GAME_CLEAR_FORM: u32 = 0x0084_a880;
/// Creates a reference and sets its object and persistence.
const REFERENCE_CREATE: u32 = 0x0056_4480;
const REFERENCE_SET_OBJECT: u32 = 0x0057_5690;
const REFERENCE_SET_PERSISTS: u32 = 0x0056_5480;
/// The reference type to create for a bound object of form type 0x33.
const BOUND_OBJECT_REFERENCE_TYPE: u32 = 0x004f_e1d0;
/// The allocator and `Explosion::Explosion`.
const ALLOCATE: u32 = 0x0040_1000;
const EXPLOSION_CONSTRUCT: u32 = 0x009a_bf30;

/// Warning formats.
const WARNING_NO_EDITOR_LOCATION: u32 = 0x0107_f818;
const WARNING_UNKNOWN_TYPE: u32 = 0x0107_f86c;
const WARNING_NO_WORLD_OR_CELL: u32 = 0x0107_f894;
const WARNING_UNLOADED_CELL: u32 = 0x0107_f8d0;
const WARNING_NON_EXISTENT_CELL: u32 = 0x0107_f938;
const WARNING_INVALID_CREATED_TYPE: u32 = 0x0107_f9b8;
const WARNING_NO_BOUND_OBJECT: u32 = 0x0107_fa20;

/// Byte offsets of the two `NiPoint3` members of `ReferenceInitialData` and of
/// `ReferenceLocationInitialData`.
const REFERENCE_DATA_LOCATION: u32 = 0x14;
const REFERENCE_DATA_ANGLE: u32 = 0x20;
const LOCATION_DATA_LOCATION: u32 = 0x03;
const LOCATION_DATA_ANGLE: u32 = 0x0f;

layout! {
    /// `CellInitialData` (Xbox PDB), 0x10 bytes.
    pub struct CellInitialData: 0x10 {
        0x00 iWorldSpaceID: u32,
        0x04 iCellX: i32,
        0x08 iCellY: i32,
        0x0C iDetachTime: u32,
    }

    /// `ReferenceInitialData` (Xbox PDB), 0x2d bytes.
    pub struct ReferenceInitialData: 0x2d {
        0x00 iLocationID: u32,
        0x04 iBoundID: u32,
        0x08 iOriginalLocationID: u32,
        0x0C iOriginalCellX: i32,
        0x10 iOriginalCellY: i32,
        0x2C cCreatedReferenceFlags: u8,
    }
}

/// Copies three words (an `NiPoint3`).
fn copy_point(e: &mut Engine, from: u32, to: u32) {
    for offset in [0, 4, 8] {
        let word = e.mem.u32(from.wrapping_add(offset));
        e.mem.set_u32(to.wrapping_add(offset), word);
    }
}

/// The cell grid coordinate: the float at `address` through the x87 truncation, shifted right
/// by 12.
fn cell_coordinate(e: &mut Engine, address: u32) -> i32 {
    let bits = x87_quiet_bits(e.mem.u32(address));
    e.call(FLOAT_TO_INT, &args![bits]).i32() >> 12
}

fn word_at_0c(e: &mut Engine, object: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, object))
}

fn flags_test(e: &mut Engine, flags: u32, mask: u32) -> bool {
    e.call(FLAGS_TEST, &args![flags, mask]).bool()
}

/// The world-space id of the save/load game's index `index`.
fn form_id_of_index(e: &mut Engine, index: u32) -> u32 {
    let game: u32 = e.global(SAVE_LOAD_GAME_POINTER);
    let ids = word_at_0c(e, game);
    e.call(FORM_ID_OF_INDEX, &args![ids, index]).u32()
}

// Typed from 0084e340
/// Fills a `CellInitialData` from an `ExteriorCellInitialDataChar`: the signed byte grid, the
/// detach time and the world-space id of the index.
pub fn fn_0084e340(e: &mut Engine, this: Ptr<CellInitialData>, source: Ptr) {
    let source = source.addr();
    let cell_x = i32::from(e.mem.i8(source + 2));
    e.set(this, CellInitialData::iCellX, cell_x);
    let cell_y = i32::from(e.mem.i8(source + 3));
    e.set(this, CellInitialData::iCellY, cell_y);
    let detach_time = e.mem.u32(source + 4);
    e.set(this, CellInitialData::iDetachTime, detach_time);
    let index = u32::from(e.mem.u16(source));
    let world_space = form_id_of_index(e, index);
    e.set(this, CellInitialData::iWorldSpaceID, world_space);
}

// Typed from 0084e3c0
/// Fills a `CellInitialData` from an `ExteriorCellInitialDataShort`: the `short` grid, the
/// detach time and the world-space id of the index.
pub fn fn_0084e3c0(e: &mut Engine, this: Ptr<CellInitialData>, source: Ptr) {
    let source = source.addr();
    let cell_x = i32::from(e.mem.i16(source + 2));
    e.set(this, CellInitialData::iCellX, cell_x);
    let cell_y = i32::from(e.mem.i16(source + 4));
    e.set(this, CellInitialData::iCellY, cell_y);
    let detach_time = e.mem.u32(source + 6);
    e.set(this, CellInitialData::iDetachTime, detach_time);
    let index = u32::from(e.mem.u16(source));
    let world_space = form_id_of_index(e, index);
    e.set(this, CellInitialData::iWorldSpaceID, world_space);
}

// Typed from 0084e420
/// Fills a `CellInitialData` from an `InteriorCellInitialData`: grid 0, the detach time,
/// world 0.
pub fn fn_0084e420(e: &mut Engine, this: Ptr<CellInitialData>, source: Ptr) {
    e.set(this, CellInitialData::iCellX, 0);
    e.set(this, CellInitialData::iCellY, 0);
    let detach_time = e.mem.u32(source.addr());
    e.set(this, CellInitialData::iDetachTime, detach_time);
    e.set(this, CellInitialData::iWorldSpaceID, 0);
}

/// Copies `Location` and `Angle` of a `ReferenceLocationInitialData` into a
/// `ReferenceInitialData`.
fn copy_location_and_angle(e: &mut Engine, this: u32, source: u32) {
    copy_point(
        e,
        source + LOCATION_DATA_LOCATION,
        this + REFERENCE_DATA_LOCATION,
    );
    copy_point(e, source + LOCATION_DATA_ANGLE, this + REFERENCE_DATA_ANGLE);
}

// Typed from 0084e460
/// Fills a `ReferenceInitialData` from a `ReferenceLocationInitialData`.
pub fn fn_0084e460(e: &mut Engine, this: Ptr<ReferenceInitialData>, source: Ptr) {
    let location = e.call(GET_NUMERIC_ID, &args![source]).u32();
    e.set(this, ReferenceInitialData::iLocationID, location);
    e.set(this, ReferenceInitialData::iBoundID, 0);
    e.set(this, ReferenceInitialData::iOriginalLocationID, 0);
    e.set(this, ReferenceInitialData::iOriginalCellX, 0);
    e.set(this, ReferenceInitialData::iOriginalCellY, 0);
    copy_location_and_angle(e, this.addr(), source.addr());
    e.set(this, ReferenceInitialData::cCreatedReferenceFlags, 0);
}

// Typed from 0084e4f0
/// Fills a `ReferenceInitialData` from a `CreatedReferenceInitialData`.
pub fn fn_0084e4f0(e: &mut Engine, this: Ptr<ReferenceInitialData>, source: Ptr) {
    let location = e.call(GET_NUMERIC_ID, &args![source]).u32();
    e.set(this, ReferenceInitialData::iLocationID, location);
    let bound = e.call(GET_NUMERIC_ID, &args![source.byte_add(0x1c)]).u32();
    e.set(this, ReferenceInitialData::iBoundID, bound);
    e.set(this, ReferenceInitialData::iOriginalLocationID, 0);
    e.set(this, ReferenceInitialData::iOriginalCellX, 0);
    e.set(this, ReferenceInitialData::iOriginalCellY, 0);
    copy_location_and_angle(e, this.addr(), source.addr());
    let flags = e.mem.u8(source.addr() + 0x1b);
    e.set(this, ReferenceInitialData::cCreatedReferenceFlags, flags);
}

// Typed from 0084e580
/// Fills a `ReferenceInitialData` from a `MovedReferenceInitialData`.
pub fn fn_0084e580(e: &mut Engine, this: Ptr<ReferenceInitialData>, source: Ptr) {
    let location = e.call(GET_NUMERIC_ID, &args![source]).u32();
    e.set(this, ReferenceInitialData::iLocationID, location);
    e.set(this, ReferenceInitialData::iBoundID, 0);
    let original = e.call(GET_NUMERIC_ID, &args![source.byte_add(0x1b)]).u32();
    e.set(this, ReferenceInitialData::iOriginalLocationID, original);
    let cell_x = i32::from(e.mem.i16(source.addr() + 0x1e));
    e.set(this, ReferenceInitialData::iOriginalCellX, cell_x);
    let cell_y = i32::from(e.mem.i16(source.addr() + 0x20));
    e.set(this, ReferenceInitialData::iOriginalCellY, cell_y);
    copy_location_and_angle(e, this.addr(), source.addr());
    e.set(this, ReferenceInitialData::cCreatedReferenceFlags, 0);
}

// Typed from 0084e610
/// `ReferenceInitialData::GetLocationCellAndWorld` (Xbox PDB): looks up the location form and
/// lets `GetLocationCellOrWorld` fill `cell` and `world`; a world replaces `cell` with its cell
/// at the truncated grid of `Location`. Answers what `GetLocationCellOrWorld` returned.
pub fn reference_initial_data_get_location_cell_and_world(
    e: &mut Engine,
    this: Ptr<ReferenceInitialData>,
    cell: Ptr,
    world: Ptr,
) -> bool {
    let location_id = e.get(this, ReferenceInitialData::iLocationID);
    let location = e.call(LOOKUP_FORM, &args![location_id]).u32();
    let found = e
        .call(GET_LOCATION_CELL_OR_WORLD, &args![location, cell, world])
        .bool();
    if e.mem.u32(world.addr()) != 0 {
        let x = cell_coordinate(e, this.addr() + REFERENCE_DATA_LOCATION);
        let y = cell_coordinate(e, this.addr() + REFERENCE_DATA_LOCATION + 4);
        let world_space = e.mem.u32(world.addr());
        let grid_cell = e
            .call(WORLD_GET_CELL_FROM_CELL_COORD, &args![world_space, x, y])
            .u32();
        e.mem.set_u32(cell.addr(), grid_cell);
    }
    found
}

// Typed from 0084e6a0
/// `ReferenceInitialData::GetOriginalLocationCellAndWorld` (Xbox PDB): like the location one
/// for the original location, at `iOriginalCellX`/`iOriginalCellY`.
pub fn reference_initial_data_get_original_location_cell_and_world(
    e: &mut Engine,
    this: Ptr<ReferenceInitialData>,
    cell: Ptr,
    world: Ptr,
) -> bool {
    let location_id = e.get(this, ReferenceInitialData::iOriginalLocationID);
    let location = e.call(LOOKUP_FORM, &args![location_id]).u32();
    let found = e
        .call(GET_LOCATION_CELL_OR_WORLD, &args![location, cell, world])
        .bool();
    if e.mem.u32(world.addr()) != 0 {
        let y = e.get(this, ReferenceInitialData::iOriginalCellY);
        let x = e.get(this, ReferenceInitialData::iOriginalCellX);
        let world_space = e.mem.u32(world.addr());
        let grid_cell = e
            .call(WORLD_GET_CELL_FROM_CELL_COORD, &args![world_space, x, y])
            .u32();
        e.mem.set_u32(cell.addr(), grid_cell);
    }
    found
}

// Typed from 0084e700
/// `BGSSaveLoadInitialData::GetInitialDataType` (Xbox PDB): the kind of `form`'s initial data.
pub fn bgs_save_load_initial_data_get_initial_data_type(
    e: &mut Engine,
    form: Ptr,
    change_flags: u32,
) -> u32 {
    let form_type = e.call(FORM_TYPE, &args![form]).u32();
    let form_id = word_at_0c(e, form.addr());
    typed_call!(
        FAMILY,
        0x0084_e730,
        fn_0084e730(e, form_id, form_type, change_flags)
    )
}

// Typed from 0084e730
/// The kind of initial data from the id, the form type and the change flags.
pub fn fn_0084e730(e: &mut Engine, form_id: u32, form_type: u32, change_flags: u32) -> u32 {
    e.with_stack(4, |e, flags| {
        let flags = flags.addr();
        e.mem.set_u32(flags, change_flags);
        if e.call(IS_REFERENCE_TYPE, &args![form_type]).bool() {
            let data_handler: u32 = e.global(DATA_HANDLER_POINTER);
            if e.call(DATA_HANDLER_ID_TEST, &args![data_handler, form_id])
                .bool()
            {
                return 5;
            }
            if flags_test(e, flags, 8) {
                return 6;
            }
            if flags_test(e, flags, 6) {
                return 4;
            }
            0
        } else if form_type == 0x39 && flags_test(e, flags, 0x4000_0000) {
            if flags_test(e, flags, 0x2000_0000) {
                1
            } else if flags_test(e, flags, 0x1000_0000) {
                2
            } else {
                3
            }
        } else {
            0
        }
    })
}

// Typed from 0084e800
/// `BGSSaveLoadInitialData::GetInitialDataTypeDataSize` (Xbox PDB): the kind's record size
/// plus one.
pub fn bgs_save_load_initial_data_get_initial_data_type_data_size(
    e: &mut Engine,
    data_type: u32,
) -> u32 {
    typed_call!(FAMILY, 0x0084_e830, fn_0084e830(e, data_type)).wrapping_add(1)
}

// Typed from 0084e830
/// `cSize` of the kind's table entry, zero-extended.
pub fn fn_0084e830(e: &mut Engine, data_type: u32) -> u32 {
    let entry = INITIAL_DATA_TYPE_DATA.wrapping_add(data_type.wrapping_mul(3));
    u32::from(e.mem.u8(entry))
}

// Typed from 0084e850
/// `BGSSaveLoadInitialData::LoadInitialDataStruct` (Xbox PDB): reads the kind's size plus one
// bytes from the save file and converts them into `out`; 0 for kind 0.
pub fn bgs_save_load_initial_data_load_initial_data_struct(
    e: &mut Engine,
    file: Ptr,
    data_type: u32,
    out: Ptr,
) -> u32 {
    if data_type == 0 {
        return 0;
    }
    let size = typed_call!(
        FAMILY,
        0x0084_e800,
        bgs_save_load_initial_data_get_initial_data_type_data_size(e, data_type)
    );
    e.with_stack(0x80, |e, record| {
        e.call(FILE_READ, &args![file, record, size]);
        typed_call!(
            FAMILY,
            0x0084_e930,
            bgs_save_load_initial_data_load_initial_data_struct_ov3(e, record, data_type, out)
        )
    })
}

// Typed from 0084e8c0
/// `BGSSaveLoadInitialData::LoadInitialDataStruct_ov2` (Xbox PDB): like the first from a load
/// game buffer, reading the kind's size (no kind byte).
pub fn bgs_save_load_initial_data_load_initial_data_struct_ov2(
    e: &mut Engine,
    buffer: Ptr,
    data_type: u32,
    out: Ptr,
) -> u32 {
    if data_type == 0 {
        return 0;
    }
    let size = typed_call!(FAMILY, 0x0084_e830, fn_0084e830(e, data_type));
    e.with_stack(0x80, |e, record| {
        e.call(BUFFER_READ, &args![buffer, record, size]);
        typed_call!(
            FAMILY,
            0x0084_e930,
            bgs_save_load_initial_data_load_initial_data_struct_ov3(e, record, data_type, out)
        )
    })
}

// Typed from 0084e930
/// `BGSSaveLoadInitialData::LoadInitialDataStruct_ov3` (Xbox PDB): copies the kind's bytes into
/// a local record (constructed first for kinds 4 to 6) and converts it into `out`.
pub fn bgs_save_load_initial_data_load_initial_data_struct_ov3(
    e: &mut Engine,
    source: Ptr,
    data_type: u32,
    out: Ptr,
) -> u32 {
    let size = typed_call!(FAMILY, 0x0084_e830, fn_0084e830(e, data_type));
    // The size of the kind's local record in the game's frame.
    let frame_size = match data_type {
        1 => 8,
        2 => 0xc,
        3 => 4,
        4 => 0x1c,
        5 => 0x20,
        6 => 0x24,
        _ => 0,
    };
    if frame_size != 0 {
        e.with_stack(frame_size, |e, record| {
            match data_type {
                4 => {
                    typed_call!(FAMILY, 0x0084_eac0, fn_0084eac0(e, record));
                }
                5 => {
                    typed_call!(FAMILY, 0x0084_eb20, fn_0084eb20(e, record));
                }
                6 => {
                    typed_call!(FAMILY, 0x0084_eb50, fn_0084eb50(e, record));
                }
                _ => {}
            }
            e.call(MEMCPY, &args![record, source, size]);
            match data_type {
                1 => typed_call!(FAMILY, 0x0084_e340, fn_0084e340(e, out.cast(), record)),
                2 => typed_call!(FAMILY, 0x0084_e3c0, fn_0084e3c0(e, out.cast(), record)),
                3 => typed_call!(FAMILY, 0x0084_e420, fn_0084e420(e, out.cast(), record)),
                4 => typed_call!(FAMILY, 0x0084_e460, fn_0084e460(e, out.cast(), record)),
                5 => typed_call!(FAMILY, 0x0084_e4f0, fn_0084e4f0(e, out.cast(), record)),
                _ => typed_call!(FAMILY, 0x0084_e580, fn_0084e580(e, out.cast(), record)),
            }
        });
    }
    typed_call!(
        FAMILY,
        0x0084_e800,
        bgs_save_load_initial_data_get_initial_data_type_data_size(e, data_type)
    )
}

// Typed from 0084eac0
/// Constructs a `ReferenceLocationInitialData`: its compact id and two `NiPoint3`s.
pub fn fn_0084eac0(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(0x0084_eaf0, &args![this]);
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.byte_add(LOCATION_DATA_LOCATION))
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.byte_add(LOCATION_DATA_ANGLE))
    );
    this
}

// Typed from 0084eb20
/// Constructs a `CreatedReferenceInitialData`: its location record and the bound object's
/// compact id at +0x1c.
pub fn fn_0084eb20(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0084_eac0, fn_0084eac0(e, this));
    e.call(0x0084_eaf0, &args![this.byte_add(0x1c)]);
    this
}

// Typed from 0084eb50
/// Constructs a `MovedReferenceInitialData`: its location record and the original location's
/// compact id at +0x1b.
pub fn fn_0084eb50(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0084_eac0, fn_0084eac0(e, this));
    e.call(0x0084_eaf0, &args![this.byte_add(0x1b)]);
    this
}

/// The world space (or parent cell) of `reference`.
fn reference_world_or_cell(e: &mut Engine, reference: u32) -> u32 {
    let world = e.call(REFERENCE_GET_WORLD_SPACE, &args![reference]).u32();
    if world != 0 {
        world
    } else {
        e.call(REFERENCE_PARENT_CELL, &args![reference]).u32()
    }
}

/// The save's location of a reference for kinds 4 and 6.
fn save_reference_location(e: &mut Engine, reference: u32, world: u32, location: u32, angle: u32) {
    let world_space = reference_world_or_cell(e, reference);
    e.mem.set_u32(world, world_space);
    let source = e.call(REFERENCE_LOCATION, &args![reference]).u32();
    copy_point(e, source, location);
    let source = e.call(REFERENCE_ANGLE, &args![reference]).u32();
    copy_point(e, source, angle);
    if e.mem.u32(world) == 0
        && !e
            .vcall(reference, 0x138, &args![location, angle, world, 0u32])
            .bool()
    {
        let player: u32 = e.global(PLAYER_CHARACTER);
        let world_space = reference_world_or_cell(e, player);
        e.mem.set_u32(world, world_space);
        let source = e.call(REFERENCE_LOCATION, &args![reference]).u32();
        copy_point(e, source, location);
        let source = e.call(REFERENCE_ANGLE, &args![reference]).u32();
        copy_point(e, source, angle);
    }
}

/// Fills the `ReferenceLocationInitialData` at `record`: the world's id as its compact id, then
/// the location and angle.
fn save_location_record(e: &mut Engine, record: u32, world: u32, location: u32, angle: u32) {
    let world_space = e.mem.u32(world);
    let world_id = word_at_0c(e, world_space);
    e.call(SET_NUMERIC_ID, &args![record, world_id]);
    copy_point(e, location, record + LOCATION_DATA_LOCATION);
    copy_point(e, angle, record + LOCATION_DATA_ANGLE);
}

// Typed from 0084eb80
/// `BGSSaveLoadInitialData::SaveInitialData` (Xbox PDB): writes `form`'s initial data of its
/// kind to `buffer` and returns the kind.
pub fn bgs_save_load_initial_data_save_initial_data(
    e: &mut Engine,
    buffer: Ptr,
    form: Ptr,
    change_flags: u32,
) -> u32 {
    let buffer = buffer.addr();
    let form = form.addr();
    let data_type = typed_call!(
        FAMILY,
        0x0084_e700,
        bgs_save_load_initial_data_get_initial_data_type(e, Ptr::new(form), change_flags)
    );
    // The change-flags argument's stack slot, tested through its address.
    e.with_stack(4, |e, flags| {
        let flags = flags.addr();
        e.mem.set_u32(flags, change_flags);
        match data_type {
            1 | 2 => e.with_stack(0xc, |e, record| {
                let record = record.addr();
                let world_space = e.call(CELL_GET_WORLD_SPACE, &args![form]).u32();
                let world_id = word_at_0c(e, world_space);
                let game: u32 = e.global(SAVE_LOAD_GAME_POINTER);
                let ids = word_at_0c(e, game);
                let index = e.call(INDEX_OF_FORM_ID, &args![ids, world_id]).u16();
                e.mem.set_u16(record, index);
                let x = e.call(CELL_GET_DATA_X, &args![form]).u32();
                let y = e.call(CELL_GET_DATA_Y, &args![form]).u32();
                let detach_time = e.call(CELL_GET_DETACH_TIME, &args![form]).u32();
                let size = if data_type == 1 {
                    #[allow(clippy::cast_possible_truncation)] // The coordinate's low byte.
                    e.mem.set_u8(record + 2, x as u8);
                    #[allow(clippy::cast_possible_truncation)]
                    e.mem.set_u8(record + 3, y as u8);
                    e.mem.set_u32(record + 4, detach_time);
                    8u32
                } else {
                    #[allow(clippy::cast_possible_truncation)] // The coordinate's low word.
                    e.mem.set_u16(record + 2, x as u16);
                    #[allow(clippy::cast_possible_truncation)]
                    e.mem.set_u16(record + 4, y as u16);
                    e.mem.set_u32(record + 6, detach_time);
                    10
                };
                e.call(BUFFER_WRITE, &args![buffer, record, size, 0u32]);
            }),
            3 => e.with_stack(4, |e, record| {
                let detach_time = e.call(CELL_GET_DETACH_TIME, &args![form]).u32();
                e.mem.set_u32(record.addr(), detach_time);
                e.call(BUFFER_WRITE, &args![buffer, record, 4u32, 0u32]);
            }),
            4 => e.with_stack(0x40, |e, frame| {
                let frame = frame.addr();
                let (world, angle, location, record) =
                    (frame, frame + 4, frame + 0x10, frame + 0x1c);
                save_reference_location(e, form, world, location, angle);
                typed_call!(FAMILY, 0x0084_eac0, fn_0084eac0(e, Ptr::new(record)));
                save_location_record(e, record, world, location, angle);
                e.call(BUFFER_WRITE, &args![buffer, record, 0x1bu32, 0u32]);
            }),
            5 => e.with_stack(0x20, |e, record| {
                save_created_reference(e, buffer, form, flags, record.addr());
            }),
            6 => e.with_stack(0x5c, |e, frame| {
                save_moved_reference(e, buffer, form, frame.addr());
            }),
            _ => {}
        }

        if e.vcall(form, 0xf0, &args![]).bool() && flags_test(e, flags, 4) {
            let list = e.call(REFERENCE_EXTRA_LIST, &args![form]).u32();
            let havok_data = e.call(EXTRA_GET_SAVED_HAVOK_DATA, &args![list]).u32();
            e.with_stack(4, |e, havok_flags| {
                e.call(CHANGE_FLAGS_CONSTRUCT, &args![havok_flags, havok_data]);
                if e.vcall(form, 0x1d0, &args![]).u32() == 0
                    && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, havok_flags)) != 0
                {
                    e.call(SUB_BUFFER_SAVE_GAME, &args![havok_flags, buffer]);
                } else {
                    let start = e
                        .call(BUFFER_START_VARIABLE_SIZED_VALUE, &args![buffer])
                        .u32();
                    let before = word_at_0c(e, buffer);
                    e.call(REFERENCE_SAVE_HAVOK_DATA, &args![form, buffer]);
                    let after = word_at_0c(e, buffer);
                    e.call(
                        BUFFER_SAVE_VARIABLE_SIZED_VALUE,
                        &args![buffer, after.wrapping_sub(before), start],
                    );
                }
            });
        }
    });
    data_type
}

/// Kind 5 of `SaveInitialData`.
fn save_created_reference(e: &mut Engine, buffer: u32, reference: u32, flags: u32, record: u32) {
    let world_space = reference_world_or_cell(e, reference);
    typed_call!(FAMILY, 0x0084_eb20, fn_0084eb20(e, Ptr::new(record)));
    let world_id = word_at_0c(e, world_space);
    e.call(SET_NUMERIC_ID, &args![record, world_id]);
    let location = e.vcall(reference, 0x1f4, &args![]).u32();
    copy_point(e, location, record + LOCATION_DATA_LOCATION);
    let angle = e.call(REFERENCE_ANGLE, &args![reference]).u32();
    copy_point(e, angle, record + LOCATION_DATA_ANGLE);
    let mut base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    if e.vcall(reference, 0x100, &args![]).bool() && flags_test(e, flags, 0x40000) {
        let list = e.call(REFERENCE_EXTRA_LIST, &args![reference]).u32();
        let original = e.call(EXTRA_GET_LEV_CREA_ORIGINAL_BASE, &args![list]).u32();
        if original != 0 {
            base = original;
        }
    }
    let base_id = word_at_0c(e, base);
    e.call(SET_NUMERIC_ID, &args![record + 0x1c, base_id]);
    let flags_byte = record + 0x1b;
    e.mem.set_u8(flags_byte, 1);
    if e.call(REFERENCE_GET_PERSISTS, &args![reference]).bool() {
        let value = e.mem.u8(flags_byte);
        e.mem.set_u8(flags_byte, value | 2);
    }
    if e.vcall(reference, 0xfc, &args![]).bool()
        && e.call(REFERENCE_FLAG_TEST, &args![reference]).bool()
    {
        let value = e.mem.u8(flags_byte);
        e.mem.set_u8(flags_byte, value | 4);
    }
    e.call(BUFFER_WRITE, &args![buffer, record, 0x1fu32, 0u32]);
}

/// Kind 6 of `SaveInitialData`, in a 0x5c-byte frame.
fn save_moved_reference(e: &mut Engine, buffer: u32, reference: u32, frame: u32) {
    let (world, angle, location) = (frame, frame + 4, frame + 0x10);
    let editor_world = frame + 0x1c;
    let record = frame + 0x20;
    let editor_location = frame + 0x44;
    let editor_angle = frame + 0x50;
    save_reference_location(e, reference, world, location, angle);
    typed_call!(FAMILY, 0x0084_eb50, fn_0084eb50(e, Ptr::new(record)));
    save_location_record(e, record, world, location, angle);
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, editor_location)
    );
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, editor_angle));
    e.mem.set_u32(editor_world, 0);
    if e.vcall(
        reference,
        0x138,
        &args![editor_location, editor_angle, editor_world, 0u32],
    )
    .bool()
    {
        let world_space = e.mem.u32(editor_world);
        let world_id = word_at_0c(e, world_space);
        e.call(SET_NUMERIC_ID, &args![record + 0x1b, world_id]);
        let x = cell_coordinate(e, editor_location);
        #[allow(clippy::cast_possible_truncation)] // The grid's low word, as the exe stores it.
        e.mem.set_u16(record + 0x1e, x as u16);
        let y = cell_coordinate(e, editor_location + 4);
        #[allow(clippy::cast_possible_truncation)]
        e.mem.set_u16(record + 0x20, y as u16);
    } else {
        e.mem.set_u16(record + 0x1e, 0);
        e.mem.set_u16(record + 0x20, 0);
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        let base_again = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        let base_id = word_at_0c(e, base_again);
        let base_name = e.vcall(base, 0x130, &args![]).u32();
        let reference_id = word_at_0c(e, reference);
        let reference_name = e.vcall(reference, 0x130, &args![]).u32();
        e.call(
            SAVE_GAME_WARNING,
            &args![
                WARNING_NO_EDITOR_LOCATION,
                reference_name,
                reference_id,
                base_name,
                base_id
            ],
        );
    }
    e.call(BUFFER_WRITE, &args![buffer, record, 0x22u32, 0u32]);
}

// Typed from 0084f330
/// `BGSSaveLoadInitialData::LoadInitialData` (Xbox PDB): reads `form`'s initial data of its kind
/// from `buffer` and applies it; returns the kind.
pub fn bgs_save_load_initial_data_load_initial_data(
    e: &mut Engine,
    buffer: Ptr,
    form: Ptr,
    change_flags: u32,
) -> u32 {
    let data_type = typed_call!(
        FAMILY,
        0x0084_e700,
        bgs_save_load_initial_data_get_initial_data_type(e, form, change_flags)
    );
    if typed_call!(FAMILY, 0x0084_f860, fn_0084f860(e, data_type)) as u8 != 0 {
        e.with_stack(0x10, |e, cell_data| {
            typed_call!(
                FAMILY,
                0x0084_e8c0,
                bgs_save_load_initial_data_load_initial_data_struct_ov2(
                    e, buffer, data_type, cell_data,
                )
            );
            let detach_time = e.mem.u32(cell_data.addr() + 0xc);
            e.call(CELL_SET_DETACH_TIME, &args![form, detach_time, 1u32]);
        });
        return data_type;
    }
    if typed_call!(FAMILY, 0x0084_f840, fn_0084f840(e, data_type)) as u8 == 0 {
        if data_type != 0 {
            e.call(SAVE_GAME_WARNING, &args![WARNING_UNKNOWN_TYPE, data_type]);
        }
        return data_type;
    }
    // Frame: the reference data (+0, 0x2d bytes), cell (+0x30), world (+0x34), change flags
    // (+0x38).
    e.with_stack(0x3c, |e, frame| {
        let data: Ptr<ReferenceInitialData> = frame.cast();
        let (cell, world, flags) = (
            frame.addr() + 0x30,
            frame.addr() + 0x34,
            frame.addr() + 0x38,
        );
        e.mem.set_u32(flags, change_flags);
        e.call(REFERENCE_DATA_CONSTRUCT, &args![data]);
        typed_call!(
            FAMILY,
            0x0084_e8c0,
            bgs_save_load_initial_data_load_initial_data_struct_ov2(
                e,
                buffer,
                data_type,
                data.cast()
            )
        );
        e.mem.set_u32(world, 0);
        e.mem.set_u32(cell, 0);
        typed_call!(
            FAMILY,
            0x0084_e610,
            reference_initial_data_get_location_cell_and_world(
                e,
                data,
                Ptr::new(cell),
                Ptr::new(world)
            )
        );
        let reference = form.addr();
        let applied = match data_type {
            4 | 6 => {
                load_moved_reference(e, buffer.addr(), reference, data, data_type, cell, world);
                true
            }
            5 => load_created_reference(e, buffer.addr(), reference, data, cell, world),
            _ => true,
        };
        if applied && flags_test(e, flags, 4) {
            let game: u32 = e.global(SAVE_LOAD_GAME_POINTER);
            e.call(GAME_QUEUE_SUB_BUFFER, &args![game, 2u32, buffer, 0u32]);
        }
    });
    data_type
}

/// The location (`&location`) and angle (by value) of the reference data.
fn set_angle_then_location(e: &mut Engine, reference: u32, data: u32) {
    let angle = data + REFERENCE_DATA_ANGLE;
    let (x, y, z) = (e.mem.u32(angle), e.mem.u32(angle + 4), e.mem.u32(angle + 8));
    e.call(REFERENCE_SET_ANGLE, &args![reference, x, y, z]);
    e.call(
        REFERENCE_SET_LOCATION,
        &args![reference, data + REFERENCE_DATA_LOCATION],
    );
}

/// Kind 5 of `LoadInitialData`; false when the reference was dropped.
fn load_created_reference(
    e: &mut Engine,
    buffer: u32,
    reference: u32,
    data: Ptr<ReferenceInitialData>,
    cell: u32,
    world: u32,
) -> bool {
    let bound_id = e.get(data, ReferenceInitialData::iBoundID);
    let bound_form = e.call(LOOKUP_FORM, &args![bound_id]).u32();
    let bound = e
        .call(
            DYNAMIC_CAST,
            &args![bound_form, 0u32, CAST_SOURCE_TYPE, CAST_TARGET_TYPE, 0u32],
        )
        .u32();
    if e.get(data, ReferenceInitialData::cCreatedReferenceFlags) & 4 != 0 {
        e.call(
            REFERENCE_SET_LOCATION,
            &args![reference, data.addr() + REFERENCE_DATA_LOCATION],
        );
        let angle = data.addr() + REFERENCE_DATA_ANGLE;
        let (x, y, z) = (e.mem.u32(angle), e.mem.u32(angle + 4), e.mem.u32(angle + 8));
        e.call(REFERENCE_SET_ANGLE, &args![reference, x, y, z]);
        let cell_form = e.mem.u32(cell);
        if cell_form != 0 {
            e.vcall(reference, 0x228, &args![cell_form]);
        } else {
            let world_space = e.mem.u32(world);
            if world_space != 0 {
                let persistent_cell = e.call(FOLDED_GETTER, &args![world_space]).u32();
                let list = e.call(REFERENCE_EXTRA_LIST, &args![reference]).u32();
                e.call(EXTRA_SET_PERSISTENT_CELL, &args![list, persistent_cell]);
            }
        }
    } else {
        let data_handler: u32 = e.global(DATA_HANDLER_POINTER);
        let (cell_form, world_space) = (e.mem.u32(cell), e.mem.u32(world));
        e.call(
            DATA_HANDLER_PLACE_REFERENCE,
            &args![
                data_handler,
                bound,
                data.addr() + REFERENCE_DATA_LOCATION,
                data.addr() + REFERENCE_DATA_ANGLE,
                cell_form,
                world_space,
                reference,
                0u32,
                0u32
            ],
        );
    }
    if e.mem.u32(cell) == 0 && e.mem.u32(world) == 0 {
        let name = if bound != 0 {
            e.call(BOUND_OBJECT_NAME, &args![bound]).u32()
        } else {
            UNKNOWN_TEXT
        };
        let reference_id = word_at_0c(e, reference);
        e.call(
            SAVE_GAME_WARNING,
            &args![WARNING_NON_EXISTENT_CELL, reference_id, bound_id, name],
        );
        e.call(FORM_SET_DELETED, &args![reference, 0u32]);
        let game: u32 = e.global(SAVE_LOAD_GAME_POINTER);
        e.call(GAME_DELETE_FORM, &args![game, reference]);
        e.call(BUFFER_FOLDED_STEP, &args![buffer, 0u32]);
        return false;
    }
    e.call(REFERENCE_UPDATE_3D_POSITION, &args![reference]);
    if e.vcall(reference, 0x100, &args![]).bool() {
        let game: u32 = e.global(SAVE_LOAD_GAME_POINTER);
        e.call(GAME_CANCEL_INIT_PACKAGE_LOCATIONS, &args![game, reference]);
    }
    true
}

/// True when `TES` reports `cell` loaded.
fn is_cell_loaded(e: &mut Engine, cell: u32) -> bool {
    let tes: u32 = e.global(TES_POINTER);
    e.call(TES_IS_CELL_LOADED, &args![tes, cell, 0u32]).bool()
}

/// Kinds 4 and 6 of `LoadInitialData`.
fn load_moved_reference(
    e: &mut Engine,
    buffer: u32,
    reference: u32,
    data: Ptr<ReferenceInitialData>,
    data_type: u32,
    cell: u32,
    world: u32,
) {
    let player: u32 = e.global(PLAYER_CHARACTER);
    if reference == player {
        let game: u32 = e.global(SAVE_LOAD_GAME_POINTER);
        if !e.call(GAME_PLAYER_TEST, &args![game]).bool() {
            set_angle_then_location(e, reference, data.addr());
        }
    } else {
        set_angle_then_location(e, reference, data.addr());
    }
    e.call(REFERENCE_UPDATE_3D_POSITION, &args![reference]);

    let player: u32 = e.global(PLAYER_CHARACTER);
    if reference != player {
        let cell_form = e.mem.u32(cell);
        if cell_form != 0 && e.call(CELL_FLAG_ZERO_TEST, &args![cell_form]).bool() {
            let parent = e.call(REFERENCE_PARENT_CELL, &args![reference]).u32();
            if cell_form != parent {
                e.call(
                    REFERENCE_MOVE_TO_NEW_SPACE,
                    &args![reference, cell_form, 0u32],
                );
            }
        } else if e.mem.u32(world) != 0 {
            let keep = if cell_form == 0 {
                false
            } else {
                let parent = e.call(REFERENCE_PARENT_CELL, &args![reference]).u32();
                cell_form == parent || is_cell_loaded(e, cell_form)
            };
            if keep || e.call(REFERENCE_GET_PERSISTS, &args![reference]).bool() {
                let move_it = if cell_form == 0 {
                    true
                } else {
                    let parent = e.call(REFERENCE_PARENT_CELL, &args![reference]).u32();
                    cell_form != parent
                };
                if move_it {
                    let world_space = e.mem.u32(world);
                    e.call(
                        REFERENCE_MOVE_TO_NEW_SPACE,
                        &args![reference, 0u32, world_space],
                    );
                }
            } else {
                let world_space = e.mem.u32(world);
                let world_id = word_at_0c(e, world_space);
                let world_name = e.vcall(world_space, 0x130, &args![]).u32();
                let reference_id = word_at_0c(e, reference);
                let reference_name = e.vcall(reference, 0x130, &args![]).u32();
                e.call(
                    SAVE_GAME_WARNING,
                    &args![
                        WARNING_UNLOADED_CELL,
                        reference_name,
                        reference_id,
                        world_name,
                        world_id
                    ],
                );
                typed_call!(FAMILY, 0x0084_f880, fn_0084f880(e, Ptr::new(buffer), true));
            }
        } else {
            let reference_id = word_at_0c(e, reference);
            let reference_name = e.vcall(reference, 0x130, &args![]).u32();
            let location_id = e.get(data, ReferenceInitialData::iLocationID);
            e.call(
                SAVE_GAME_WARNING,
                &args![
                    WARNING_NO_WORLD_OR_CELL,
                    location_id,
                    reference_name,
                    reference_id
                ],
            );
        }

        let cell_form = e.mem.u32(cell);
        if e.vcall(reference, 0x1d0, &args![]).u32() != 0
            && (cell_form == 0 || !is_cell_loaded(e, cell_form))
        {
            e.vcall(reference, 0x1cc, &args![0u32, 0u32]);
        } else if e.vcall(reference, 0x1d0, &args![]).u32() != 0
            && e.vcall(reference, 0x100, &args![]).bool()
        {
            e.vcall(reference, 0x1c4, &args![]);
        }
    }

    if e.vcall(reference, 0x100, &args![]).bool() {
        let game: u32 = e.global(SAVE_LOAD_GAME_POINTER);
        e.call(GAME_CANCEL_INIT_PACKAGE_LOCATIONS, &args![game, reference]);
        if data_type == 6 && !e.vcall(reference, 0x290, &args![]).bool() {
            let original_id = e.get(data, ReferenceInitialData::iOriginalLocationID);
            let original = e.call(LOOKUP_FORM, &args![original_id]).u32();
            typed_call!(
                FAMILY,
                0x0084_f8c0,
                fn_0084f8c0(e, Ptr::new(reference), original)
            );
        }
    }
}

// Typed from 0084f840
/// `bRefType` of the kind's table entry in AL; the upper bytes of EAX keep those of
/// `kind * 3`.
pub fn fn_0084f840(e: &mut Engine, data_type: u32) -> u32 {
    let offset = data_type.wrapping_mul(3);
    let value = e
        .mem
        .u8(INITIAL_DATA_TYPE_DATA.wrapping_add(1).wrapping_add(offset));
    (offset & 0xffff_ff00) | u32::from(value)
}

// Typed from 0084f860
/// `bCellType` of the kind's table entry in AL; the upper bytes of EAX keep those of
/// `kind * 3`.
pub fn fn_0084f860(e: &mut Engine, data_type: u32) -> u32 {
    let offset = data_type.wrapping_mul(3);
    let value = e
        .mem
        .u8(INITIAL_DATA_TYPE_DATA.wrapping_add(2).wrapping_add(offset));
    (offset & 0xffff_ff00) | u32::from(value)
}

// Typed from 0084f880
/// Sets (`flag` true) or clears bit 0x10 of the word at +0x28.
pub fn fn_0084f880(e: &mut Engine, this: Ptr, flag: bool) {
    let address = this.addr().wrapping_add(0x28);
    let value = e.mem.u32(address);
    let value = if flag { value | 0x10 } else { value & !0x10 };
    e.mem.set_u32(address, value);
}

// Typed from 0084f8c0
/// Stores `value` in the word at +0x170.
pub fn fn_0084f8c0(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr().wrapping_add(0x170), value);
}

// Typed from 0084f8e0
/// `BGSSaveLoadInitialData::CreateReference` (Xbox PDB): the reference `form_id` of a created
/// reference, made from its initial data.
pub fn bgs_save_load_initial_data_create_reference(
    e: &mut Engine,
    form_id: u32,
    data: Ptr<ReferenceInitialData>,
    existing: Ptr,
) -> Ptr {
    let mut reference = existing.addr();
    if reference == 0 {
        reference = e.call(LOOKUP_FORM, &args![form_id]).u32();
    }
    let data_handler: u32 = e.global(DATA_HANDLER_POINTER);
    let bound_id = e.get(data, ReferenceInitialData::iBoundID);
    if e.call(DATA_HANDLER_ID_TEST, &args![data_handler, bound_id])
        .bool()
    {
        e.set(data, ReferenceInitialData::iBoundID, 0);
    }
    let bound_id = e.get(data, ReferenceInitialData::iBoundID);
    let bound_form = e.call(LOOKUP_FORM, &args![bound_id]).u32();
    let bound = e
        .call(
            DYNAMIC_CAST,
            &args![bound_form, 0u32, CAST_SOURCE_TYPE, CAST_TARGET_TYPE, 0u32],
        )
        .u32();
    if bound == 0 {
        let bound_id = e.get(data, ReferenceInitialData::iBoundID);
        e.call(
            SAVE_GAME_WARNING,
            &args![WARNING_NO_BOUND_OBJECT, bound_id, form_id],
        );
        return Ptr::NULL;
    }

    if reference != 0 {
        let clear = if !e.vcall(reference, 0xf0, &args![]).bool() {
            true
        } else {
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
            if base == bound {
                false
            } else if e.vcall(reference, 0x100, &args![]).bool() {
                let list = e.call(REFERENCE_EXTRA_LIST, &args![reference]).u32();
                let original = e.call(EXTRA_GET_LEV_CREA_ORIGINAL_BASE, &args![list]).u32();
                original != bound
            } else {
                true
            }
        };
        if clear {
            let game: u32 = e.global(SAVE_LOAD_GAME_POINTER);
            e.call(GAME_CLEAR_FORM, &args![game, reference]);
            reference = 0;
        }
    }

    let flags = e.get(data, ReferenceInitialData::cCreatedReferenceFlags);
    if reference == 0 {
        let mut created = 0u32;
        let mut reference_type = 0x3au32;
        match e.call(FORM_TYPE, &args![bound]).u32() {
            0x2a => reference_type = 0x3b,
            0x2b => reference_type = 0x3c,
            0x33 => {
                reference_type = e.call(BOUND_OBJECT_REFERENCE_TYPE, &args![bound]).u32();
            }
            0x51 => {
                let memory = e.call(ALLOCATE, &args![0x104u32]).u32();
                created = if memory != 0 {
                    e.call(EXPLOSION_CONSTRUCT, &args![memory]).u32()
                } else {
                    0
                };
            }
            _ => {}
        }
        if flags & 4 != 0 {
            reference_type = 0x16;
        }
        if flags & 3 != 0 {
            if created == 0 {
                #[allow(clippy::cast_possible_truncation)] // The type byte the exe passes.
                let type_byte = reference_type as u8;
                created = e
                    .call(REFERENCE_CREATE, &args![u32::from(type_byte), 1u32])
                    .u32();
            }
            e.call(REFERENCE_SET_OBJECT, &args![created, bound]);
            e.vcall(created, 0x128, &args![form_id, 1u32]);
            reference = created;
        } else {
            let bound_id = e.get(data, ReferenceInitialData::iBoundID);
            let location_id = e.get(data, ReferenceInitialData::iLocationID);
            e.call(
                SAVE_GAME_WARNING,
                &args![
                    WARNING_INVALID_CREATED_TYPE,
                    u32::from(flags),
                    form_id,
                    bound_id,
                    location_id
                ],
            );
        }
    }
    if reference != 0 && flags & 2 != 0 {
        e.call(REFERENCE_SET_PERSISTS, &args![reference, 1u32]);
    }
    if reference != 0 {
        e.call(FORM_SET_DELETED, &args![reference, 1u32]);
    }
    Ptr::new(reference)
}

/// This module's functions, by exe address.
pub fn funcs() -> Vec<(u32, engine_core::abi::AbiFn)> {
    use engine_core::entry;
    vec![
        entry!(0x0084_e340, fn_0084e340(Ptr<CellInitialData>, Ptr)),
        entry!(0x0084_e3c0, fn_0084e3c0(Ptr<CellInitialData>, Ptr)),
        entry!(0x0084_e420, fn_0084e420(Ptr<CellInitialData>, Ptr)),
        entry!(0x0084_e460, fn_0084e460(Ptr<ReferenceInitialData>, Ptr)),
        entry!(0x0084_e4f0, fn_0084e4f0(Ptr<ReferenceInitialData>, Ptr)),
        entry!(0x0084_e580, fn_0084e580(Ptr<ReferenceInitialData>, Ptr)),
        entry!(
            0x0084_e610,
            reference_initial_data_get_location_cell_and_world(
                Ptr<ReferenceInitialData>,
                Ptr,
                Ptr,
            ) -> bool
        ),
        entry!(
            0x0084_e6a0,
            reference_initial_data_get_original_location_cell_and_world(
                Ptr<ReferenceInitialData>,
                Ptr,
                Ptr,
            ) -> bool
        ),
        entry!(0x0084_e700, bgs_save_load_initial_data_get_initial_data_type(Ptr, u32) -> u32),
        entry!(0x0084_e730, fn_0084e730(u32, u32, u32) -> u32),
        entry!(0x0084_e800, bgs_save_load_initial_data_get_initial_data_type_data_size(u32) -> u32),
        entry!(0x0084_e830, fn_0084e830(u32) -> u32),
        entry!(0x0084_e850, bgs_save_load_initial_data_load_initial_data_struct(Ptr, u32, Ptr) -> u32),
        entry!(0x0084_e8c0, bgs_save_load_initial_data_load_initial_data_struct_ov2(Ptr, u32, Ptr) -> u32),
        entry!(0x0084_e930, bgs_save_load_initial_data_load_initial_data_struct_ov3(Ptr, u32, Ptr) -> u32),
        entry!(0x0084_eac0, fn_0084eac0(Ptr) -> Ptr),
        entry!(0x0084_eb20, fn_0084eb20(Ptr) -> Ptr),
        entry!(0x0084_eb50, fn_0084eb50(Ptr) -> Ptr),
        entry!(0x0084_eb80, bgs_save_load_initial_data_save_initial_data(Ptr, Ptr, u32) -> u32),
        entry!(0x0084_f330, bgs_save_load_initial_data_load_initial_data(Ptr, Ptr, u32) -> u32),
        entry!(0x0084_f840, fn_0084f840(u32) -> u32),
        entry!(0x0084_f860, fn_0084f860(u32) -> u32),
        entry!(0x0084_f880, fn_0084f880(Ptr, bool)),
        entry!(0x0084_f8c0, fn_0084f8c0(Ptr, u32)),
        entry!(
            0x0084_f8e0,
            bgs_save_load_initial_data_create_reference(u32, Ptr<ReferenceInitialData>, Ptr) -> Ptr
        ),
    ]
}
