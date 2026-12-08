//! `PathingRequestCoveredMove` (the `pathingrequestcoveredmove` unit of `fallout shared/pathfinding`): the
//! constructors, the destructor and its helpers, `CopyTo`, the location setters and getters, save
//! and load, and `BSSimpleArray<unsigned int,1024>::CopyTo<1024>`.

use super::layout::{PathingRequestCoveredMove, SimpleArray};
use super::FAMILY;
use crate::scene;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The `PathingRequestCoveredMove` vtable (`0106d2d4`).
const VTABLE: u32 = 0x0106_d2d4;
/// The default point (`011f426c`): three words copied to both locations.
const DEFAULT_POINT: u32 = 0x011f_426c;

/// Callees of the request.
const REQUEST_CONSTRUCT: u32 = 0x006e_2420;
const REQUEST_COPY_CONSTRUCT: u32 = 0x006e_26a0;
const REQUEST_TEARDOWN: u32 = 0x006e_2620;
const REQUEST_COPY_TO: u32 = 0x006e_2750;
const REQUEST_SAVE_GAME: u32 = 0x006e_3230;
const REQUEST_LOAD_GAME: u32 = 0x006e_34f0;
/// The `UnreachableCoverLocations` and `TargetLocations` arrays' constructors and destructors.
const UNREACHABLE_ARRAY_CONSTRUCTOR: u32 = 0x0043_8660;
const UNREACHABLE_ARRAY_DESTRUCTOR: u32 = 0x0043_8690;
/// The deleting destructor of `pCombatCoverLocation` (`006d3370`) and the member teardown of
/// `pCombatCoverSearchInfo` (`006dae90`).
const COVER_LOCATION_DELETE: u32 = 0x006d_3370;
const COVER_SEARCH_INFO_TEARDOWN: u32 = 0x006d_ae90;
/// `operator delete` with the size (`00aa1460(block, size)`, cdecl) and plain (`00401030`).
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// The setters `CopyTo` calls, unnamed in the engine map.
const SET_ATTACKER_RADIUS: u32 = 0x0050_7610;
const SET_ATTACKER_HEALTH: u32 = 0x0050_76c0;
const SET_COVER_LOCATION: u32 = 0x006d_30b0;
const SET_FINISHED: u32 = 0x0061_3fb0;
/// The arrays' sized set (`006f2290` for words, `0069cea0` for points) and the points' copy
/// (`0069cfe0`).
const WORD_ARRAY_SET_SIZE: u32 = 0x006f_2290;
const POINT_ARRAY_SET_SIZE: u32 = 0x0069_cea0;
const POINT_ARRAY_COPY_TO: u32 = 0x0069_cfe0;
/// The save and load callees.
const SAVE_DATA: u32 = 0x0086_5e50;
const SAVE_VARIABLE: u32 = 0x0086_5f60;
const LOAD_DATA: u32 = 0x0086_4980;
const LOAD_VARIABLE: u32 = 0x0086_4a60;

/// The member constructors both constructors run after the base: the vtable, the two points
/// (`006815c0`) and the two arrays.
fn construct_members(e: &mut Engine, t: u32) {
    e.mem.set_u32(t, VTABLE);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, t + 0xc8));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, t + 0xd4));
    e.call(UNREACHABLE_ARRAY_CONSTRUCTOR, &args![t + 0xe4]);
    typed_call!(
        scene::FAMILY,
        0x0049_f1c0,
        scene::containers::point_array_new(e, Ptr::new(t + 0xf4))
    );
}

/// Copies the three words of [`DEFAULT_POINT`] to `dest`.
fn copy_default_point(e: &mut Engine, dest: u32) {
    for word in 0..3 {
        let value: u32 = e.global(DEFAULT_POINT + 4 * word);
        e.mem.set_u32(dest + 4 * word, value);
    }
}

/// The element getter of the arrays in save and load: words (`006a7ad0`) or points (`006a7af0`).
fn array_element(e: &mut Engine, array: u32, element: u32, index: u32) -> u32 {
    if element == 0x006a_7ad0 {
        typed_call!(
            FAMILY,
            0x006a_7ad0,
            super::search::element(e, Ptr::new(array), index)
        )
    } else {
        typed_call!(
            FAMILY,
            0x006a_7af0,
            super::navmesh::entry_12_of(e, Ptr::<SimpleArray>::new(array), index)
        )
    }
}

// Typed from 006e4a50
/// `PathingRequestCoveredMove::PathingRequestCoveredMove` (Xbox PDB): the `PathingRequest` base,
/// the vtable and the member constructors, then the attacker speed and health 1.0, the radius,
/// height and sneak height 0.0, the location index 0, both locations the default point, both
/// flags clear and both pointers null (`thiscall(this) -> this`).
pub fn covered_move_new(
    e: &mut Engine,
    this: Ptr<PathingRequestCoveredMove>,
) -> Ptr<PathingRequestCoveredMove> {
    let t = this.addr();
    e.call(REQUEST_CONSTRUCT, &args![this]);
    construct_members(e, t);
    e.set(this, PathingRequestCoveredMove::attacker_speed, 1.0f32);
    e.set(this, PathingRequestCoveredMove::attacker_radius, 0.0f32);
    e.set(this, PathingRequestCoveredMove::attacker_height, 0.0f32);
    e.set(
        this,
        PathingRequestCoveredMove::attacker_sneak_height,
        0.0f32,
    );
    e.set(this, PathingRequestCoveredMove::attacker_health, 1.0f32);
    e.set(this, PathingRequestCoveredMove::location_index, 0);
    copy_default_point(e, t + 0xc8);
    copy_default_point(e, t + 0xd4);
    e.mem.set_u8(t + 0xe0, 0);
    e.mem.set_u8(t + 0xe1, 0);
    e.set(
        this,
        PathingRequestCoveredMove::combat_cover_location,
        Ptr::NULL,
    );
    e.set(
        this,
        PathingRequestCoveredMove::combat_cover_search_info,
        Ptr::NULL,
    );
    this
}

// Typed from 006e4ba0
/// The `GetType` vtable slot: 8 (`thiscall(this) -> u32`; `this` not read).
pub fn get_type_4ba0(_e: &mut Engine, _this: Ptr<PathingRequestCoveredMove>) -> u32 {
    8
}

// Typed from 006e4bb0
/// `PathingRequestCoveredMove::__vecDelDtor` (Xbox PDB): the destructor, then the sized
/// `operator delete` of the 0x10C bytes when bit 0 of `flags` is set
/// (`thiscall(this, flags) -> this`).
pub fn covered_move_delete(
    e: &mut Engine,
    this: Ptr<PathingRequestCoveredMove>,
    flags: u32,
) -> Ptr<PathingRequestCoveredMove> {
    typed_call!(FAMILY, 0x006e_4bf0, covered_move_dtor(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), 0x10cu32)
        );
    }
    this
}

// Typed from 006e4bf0
/// `PathingRequestCoveredMove::~PathingRequestCoveredMove` (Xbox PDB): the vtable,
/// `pCombatCoverLocation` deleted (`006d3370(p, 1)`) and `pCombatCoverSearchInfo` through
/// `006e4cd0(p, 1)` when set, both arrays destroyed, then the base teardown `006e2620`
/// (`thiscall(this)`).
pub fn covered_move_dtor(e: &mut Engine, this: Ptr<PathingRequestCoveredMove>) {
    let t = this.addr();
    e.mem.set_u32(t, VTABLE);
    let cover_location = e.get(this, PathingRequestCoveredMove::combat_cover_location);
    if !cover_location.is_null() {
        e.call(COVER_LOCATION_DELETE, &args![cover_location, 1u32]);
    }
    let search_info = e.get(this, PathingRequestCoveredMove::combat_cover_search_info);
    if !search_info.is_null() {
        typed_call!(FAMILY, 0x006e_4cd0, search_info_delete(e, search_info, 1));
    }
    typed_call!(
        scene::FAMILY,
        0x0049_f1f0,
        scene::containers::point_array_destruct(e, Ptr::new(t + 0xf4))
    );
    e.call(UNREACHABLE_ARRAY_DESTRUCTOR, &args![t + 0xe4]);
    e.call(REQUEST_TEARDOWN, &args![this]);
}

// Typed from 006e4cd0
/// The scalar deleting destructor run on `pCombatCoverSearchInfo`: `006e4d00`, then
/// `operator delete` when bit 0 of `flags` is set (`thiscall(this, flags) -> this`).
pub fn search_info_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006e_4d00, search_info_dtor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006e4d00
/// Runs `006dae90` on `this + 0x20` (`thiscall(this)`).
pub fn search_info_dtor(e: &mut Engine, this: Ptr) {
    e.call(
        COVER_SEARCH_INFO_TEARDOWN,
        &args![this.addr().wrapping_add(0x20)],
    );
}

// Typed from 006e4d20
/// `PathingRequestCoveredMove::PathingRequestCoveredMove_ov2` (Xbox PDB): the copy constructor:
/// the `PathingRequest` copy constructor, the vtable and member constructors, then the source's
/// `CopyTo` into `this` (`thiscall(this, source) -> this`).
pub fn covered_move_copy_new(
    e: &mut Engine,
    this: Ptr<PathingRequestCoveredMove>,
    source: Ptr<PathingRequestCoveredMove>,
) -> Ptr<PathingRequestCoveredMove> {
    e.call(REQUEST_COPY_CONSTRUCT, &args![this, source]);
    construct_members(e, this.addr());
    typed_call!(FAMILY, 0x006e_4dd0, covered_move_copy_to(e, source, this));
    this
}

// Typed from 006e4dd0
/// `PathingRequestCoveredMove::CopyTo` (Xbox PDB): the base (`PathingRequest::CopyTo`), then
/// every field into `dest` through its setters (the five attacker floats quieted, as the exe
/// moves them through the x87 stack), the location index, the cover location, the target location
/// or its reset by `bHasTargetLocation`, `bFinished`, and both arrays (`thiscall(this, dest)`).
pub fn covered_move_copy_to(
    e: &mut Engine,
    this: Ptr<PathingRequestCoveredMove>,
    dest: Ptr<PathingRequestCoveredMove>,
) {
    let t = this.addr();
    e.call(REQUEST_COPY_TO, &args![this, dest]);
    let radius = x87_quiet_bits(e.mem.u32(t + 0xb0));
    e.call(SET_ATTACKER_RADIUS, &args![dest, radius]);
    let speed = f32::from_bits(x87_quiet_bits(e.mem.u32(t + 0xb4)));
    typed_call!(
        FAMILY,
        0x006e_5ee0,
        super::requests::opt_set_max(e, dest.cast(), speed)
    );
    let height = x87_quiet_bits(e.mem.u32(t + 0xb8));
    typed_call!(
        FAMILY,
        0x006e_4ef0,
        set_height_4ef0(e, dest, f32::from_bits(height))
    );
    let sneak_height = x87_quiet_bits(e.mem.u32(t + 0xbc));
    typed_call!(
        FAMILY,
        0x006e_4320,
        super::cover_request::set_max_cover_distance(e, dest.cast(), f32::from_bits(sneak_height))
    );
    let health = x87_quiet_bits(e.mem.u32(t + 0xc0));
    e.call(SET_ATTACKER_HEALTH, &args![dest, health]);
    let index = e.get(this, PathingRequestCoveredMove::location_index);
    typed_call!(
        crate::interface::FAMILY,
        0x0070_5b10,
        crate::interface::interface_cpp_p2::fn_00705b10(e, dest.addr(), index)
    );
    e.call(SET_COVER_LOCATION, &args![dest, t + 0xc8]);
    if e.mem.u8(t + 0xe0) != 0 {
        typed_call!(
            FAMILY,
            0x006e_4f10,
            set_target_4f10(e, dest, Ptr::new(t + 0xd4))
        );
    } else {
        typed_call!(FAMILY, 0x006e_4f50, reset_target_4f50(e, dest));
    }
    let finished = e.mem.u8(t + 0xe1) as u32;
    e.call(SET_FINISHED, &args![dest, finished]);
    let unreachable = typed_call!(FAMILY, 0x006e_4f90, unreachable_array_4f90(e, dest));
    typed_call!(
        FAMILY,
        0x006e_5330,
        uint_array_copy_to(e, Ptr::<SimpleArray>::new(t + 0xe4), unreachable)
    );
    let targets = typed_call!(FAMILY, 0x006e_4fb0, target_array_4fb0(e, dest));
    e.call(POINT_ARRAY_COPY_TO, &args![t + 0xf4, targets]);
}

// Typed from 006e4ef0
/// Stores `value` in `fAttackerHeight` through the x87 stack, so a signalling NaN is stored
/// quiet (`thiscall(this, value)`).
pub fn set_height_4ef0(e: &mut Engine, this: Ptr<PathingRequestCoveredMove>, value: f32) {
    e.mem.set_u32(
        this.addr().wrapping_add(0xb8),
        x87_quiet_bits(value.to_bits()),
    );
}

// Typed from 006e4f10
/// Copies the three words at `point` into `TargetLocation` and sets `bHasTargetLocation`
/// (`thiscall(this, point)`).
pub fn set_target_4f10(e: &mut Engine, this: Ptr<PathingRequestCoveredMove>, point: Ptr) {
    let t = this.addr();
    for word in 0..3 {
        let value = e.mem.u32(point.addr() + 4 * word);
        e.mem.set_u32(t + 0xd4 + 4 * word, value);
    }
    e.mem.set_u8(t + 0xe0, 1);
}

// Typed from 006e4f50
/// Copies the default point into `TargetLocation` and clears `bHasTargetLocation`
/// (`thiscall(this)`).
pub fn reset_target_4f50(e: &mut Engine, this: Ptr<PathingRequestCoveredMove>) {
    copy_default_point(e, this.addr() + 0xd4);
    e.mem.set_u8(this.addr() + 0xe0, 0);
}

// Typed from 006e4f90
/// The address of `UnreachableCoverLocations` (`thiscall(this) -> ...`).
pub fn unreachable_array_4f90(
    _e: &mut Engine,
    this: Ptr<PathingRequestCoveredMove>,
) -> Ptr<SimpleArray> {
    Ptr::<SimpleArray>::new(this.addr().wrapping_add(0xe4))
}

// Typed from 006e4fb0
/// The address of `TargetLocations` (`thiscall(this) -> ...`).
pub fn target_array_4fb0(
    _e: &mut Engine,
    this: Ptr<PathingRequestCoveredMove>,
) -> Ptr<SimpleArray> {
    Ptr::<SimpleArray>::new(this.addr().wrapping_add(0xf4))
}

// Typed from 006e4fd0
/// `PathingRequestCoveredMove::SaveGame` (Xbox PDB): the base, then the attacker fields, the
/// location index, both locations (12 bytes each) and `bHasTargetLocation` (1 byte), then each
/// array as its size followed by its elements (4 and 12 bytes); `bFinished` is not saved
/// (`thiscall(this, buffer)`).
pub fn save_game_4fd0(e: &mut Engine, this: Ptr<PathingRequestCoveredMove>, buffer: Ptr) {
    let t = this.addr();
    e.call(REQUEST_SAVE_GAME, &args![this, buffer]);
    for (offset, size) in [
        (0xb0u32, 4u32),
        (0xb4, 4),
        (0xb8, 4),
        (0xbc, 4),
        (0xc0, 4),
        (0xc4, 4),
        (0xc8, 0xc),
        (0xd4, 0xc),
        (0xe0, 1),
    ] {
        e.call(
            SAVE_DATA,
            &args![buffer, t.wrapping_add(offset), size, 0u32],
        );
    }
    for (offset, element, size) in [(0xe4u32, 0x006a_7ad0, 4u32), (0xf4, 0x006a_7af0, 0xc)] {
        let array = t.wrapping_add(offset);
        let count = if array == 0 {
            0
        } else {
            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
        };
        e.call(SAVE_VARIABLE, &args![buffer, count]);
        let mut index = 0u32;
        while index < count {
            let item = array_element(e, array, element, index);
            e.call(SAVE_DATA, &args![buffer, item, size, 0u32]);
            index += 1;
        }
    }
}

// Typed from 006e51a0
/// `PathingRequestCoveredMove::LoadGame` (Xbox PDB): what [`save_game_4fd0`] saves: the base,
/// the fields, then each array's size, sized with `006f2290` / `0069cea0`, and its elements
/// (`thiscall(this, buffer)`).
pub fn load_game_51a0(e: &mut Engine, this: Ptr<PathingRequestCoveredMove>, buffer: Ptr) {
    let t = this.addr();
    e.call(REQUEST_LOAD_GAME, &args![this, buffer]);
    for (offset, size) in [
        (0xb0u32, 4u32),
        (0xb4, 4),
        (0xb8, 4),
        (0xbc, 4),
        (0xc0, 4),
        (0xc4, 4),
        (0xc8, 0xc),
        (0xd4, 0xc),
        (0xe0, 1),
    ] {
        e.call(LOAD_DATA, &args![buffer, t.wrapping_add(offset), size]);
    }
    for (offset, set_size, element, size) in [
        (0xe4u32, WORD_ARRAY_SET_SIZE, 0x006a_7ad0, 4u32),
        (0xf4, POINT_ARRAY_SET_SIZE, 0x006a_7af0, 0xc),
    ] {
        let array = t.wrapping_add(offset);
        let count = e.call(LOAD_VARIABLE, &args![buffer]).u32();
        e.call(set_size, &args![array, count, 1u32]);
        let mut index = 0u32;
        while index < count {
            let item = array_element(e, array, element, index);
            e.call(LOAD_DATA, &args![buffer, item, size]);
            index += 1;
        }
    }
}

// Typed from 006e5330
/// `BSSimpleArray<unsigned int,1024>::CopyTo<1024>` (Xbox PDB): sizes `dest` to this array's
/// size (`006f2290(dest, size, 1)`) and copies each word into `dest`'s element
/// (`thiscall(this, dest)`).
pub fn uint_array_copy_to(e: &mut Engine, this: Ptr<SimpleArray>, dest: Ptr<SimpleArray>) {
    let size = e.get(this, SimpleArray::size);
    e.call(WORD_ARRAY_SET_SIZE, &args![dest, size, 1u32]);
    let mut index = 0u32;
    while index < e.get(this, SimpleArray::size) {
        let buffer = e.get(this, SimpleArray::data);
        let slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, dest, index)
        );
        let value = e.mem.u32(buffer.wrapping_add(index.wrapping_mul(4)));
        e.mem.set_u32(slot, value);
        index += 1;
    }
}
