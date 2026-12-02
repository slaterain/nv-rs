//! The pathing requests and the small unnamed pathing object of `run_006e2210` (flags, a pathing
//! location, a point, a reference): constructors, deleting destructors, copy constructors, `CopyTo`,
//! save and load.

use super::layout::{
    PathingLocation, PathingRequestClosePoint, PathingRequestFlee, PathingRequestHide,
    PathingRequestOptimalLocation,
};
use super::{cover_request, location, pathfind_accessors, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// Callees of the unnamed object of `run_006e2210`.
const MEMBER_DESTRUCT: u32 = 0x004f_f7e0;
const SAVE_BYTES: u32 = 0x0086_5e50;
const REFR_ACTIVATE: u32 = 0x0057_3170;
const LOAD_BYTES: u32 = 0x0086_4980;
const LOAD_FORM_ID: u32 = 0x0086_48a0;
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// The RTTI type descriptors of `TESForm` (`01183028`) and `TESObjectREFR` (`011841cc`).
const TES_FORM_TYPE: u32 = 0x0118_3028;
const TES_OBJECT_REFR_TYPE: u32 = 0x0118_41cc;

/// Callees of the requests.
const REQUEST_CONSTRUCT: u32 = 0x006e_2420;
const REQUEST_COPY_CONSTRUCT: u32 = 0x006e_26a0;
const REQUEST_COPY_TO: u32 = 0x006e_2750;
const REQUEST_DESTROY: u32 = 0x006d_ad70;
const REQUEST_SAVE_GAME: u32 = 0x006e_3230;
const REQUEST_LOAD_GAME: u32 = 0x006e_34f0;
const GET_MIN_DISTANCE: u32 = 0x006d_2c20;
const GET_MAX_DISTANCE: u32 = 0x006d_2c40;
const SET_MIN_DISTANCE: u32 = 0x0050_7610;
/// `operator delete` with the size (`00aa1460(block, size)`, cdecl).
const SIZED_DELETE: u32 = 0x00aa_1460;
/// The default minimum distance (`128.0f`, `0101e704`) and maximum distance (`2048.0f`,
/// `01018bfc`).
const DEFAULT_MIN_DISTANCE: u32 = 0x0101_e704;
const DEFAULT_MAX_DISTANCE: u32 = 0x0101_8bfc;
/// The `PathingRequestClosePoint` vtable (`0106d230`) and the `PathingRequestFlee` one (`0106d300`).
const CLOSE_POINT_VTABLE: u32 = 0x0106_d230;
const FLEE_VTABLE: u32 = 0x0106_d300;

// Typed from 006e22d0
/// Thin wrapper: calls `004ff7e0` with `this + 0x4` (`thiscall`, plain `RET`).
pub fn destruct_22d0(e: &mut Engine, this: Ptr) {
    e.call(MEMBER_DESTRUCT, &args![this.addr().wrapping_add(4)]);
}

// Typed from 006e2280
/// The unnamed object's constructor: the flags word at `+0` cleared, the pathing location at `+4`
/// from `location` (`006dcc40`), the point at `+0x2c` copied from `point`, the reference at `+0x38`
/// cleared (`thiscall(this, location, point) -> this`).
pub fn construct_2280(e: &mut Engine, this: Ptr, location_: u32, point: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, 0);
    typed_call!(
        FAMILY,
        0x006d_cc40,
        location::copy(
            e,
            this.byte_add(4).cast(),
            Ptr::<PathingLocation>::new(location_),
        )
    );
    for i in 0..3 {
        let word = e.mem.u32(point.addr() + 4 * i);
        e.mem.set_u32(base + 0x2c + 4 * i, word);
    }
    e.mem.set_u32(base + 0x38, 0);
    this
}

// Typed from 006e22f0
/// When [`flags_2330`] holds, activates the reference at `+0x38` for `activator`
/// (`TESObjectREFR::Activate(reference, activator, 0, 0, 1)`) and returns its result; false
/// otherwise (`thiscall(this, activator) -> bool`).
pub fn activate_22f0(e: &mut Engine, this: Ptr, activator: u32) -> bool {
    if !typed_call!(FAMILY, 0x006e_2330, flags_2330(e, this)) {
        return false;
    }
    let reference = e.mem.u32(this.addr() + 0x38);
    e.call(
        REFR_ACTIVATE,
        &args![reference, activator, 0u32, 0u32, 1u32],
    )
    .bool()
}

// Typed from 006e2330
/// Whether the low two bits of the flags word at `+0` are both set (`thiscall(this) -> bool`).
pub fn flags_2330(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr()) & 3 == 3
}

// Typed from 006e2350
/// Saves the object into `buffer`: the flags word (4 bytes), the point at `+0x2c` (12 bytes), the
/// reference at `+0x38`'s form id, then the pathing location at `+4` through its vtable slot 0
/// (`thiscall(this, buffer)`).
pub fn save_2350(e: &mut Engine, this: Ptr, buffer: u32) {
    let base = this.addr();
    e.call(SAVE_BYTES, &args![buffer, base, 4u32, 0u32]);
    e.call(SAVE_BYTES, &args![buffer, base + 0x2c, 0xcu32, 0u32]);
    let reference = e.mem.u32(base + 0x38);
    typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, Ptr::new(buffer), Ptr::new(reference), 0u32)
    );
    e.vcall(base + 4, 0, &args![buffer]);
}

// Typed from 006e2210
/// The unnamed object's default constructor: the pathing location at `+4` (`006dcbb0`), the point
/// at `+0x2c` (`006815c0`), then the flags word at `+0` and the reference at `+0x38` cleared
/// (`thiscall(this) -> this`).
pub fn default_new_2210(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x006d_cbb0,
        location::new(e, this.byte_add(4).cast())
    );
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base + 0x2c));
    e.mem.set_u32(base, 0);
    e.mem.set_u32(base + 0x38, 0);
    this
}

// Typed from 006e23b0
/// Loads the object from `buffer`, the counterpart of [`save_2350`]: the flags word (4 bytes), the
/// point at `+0x2c` (12 bytes), a form id whose form is cast to `TESObjectREFR` into `+0x38`, then
/// the pathing location at `+4` loads itself through its vtable slot 4 (`thiscall(this, buffer)`).
pub fn load_23b0(e: &mut Engine, this: Ptr, buffer: u32) {
    let base = this.addr();
    e.call(LOAD_BYTES, &args![buffer, base, 4u32]);
    e.call(LOAD_BYTES, &args![buffer, base + 0x2c, 0xcu32]);
    let id = e.call(LOAD_FORM_ID, &args![buffer]).u32();
    let form = typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, id)
    );
    let reference = e
        .call(
            RT_DYNAMIC_CAST,
            &args![form, 0u32, TES_FORM_TYPE, TES_OBJECT_REFR_TYPE, 0u32],
        )
        .u32();
    e.mem.set_u32(base + 0x38, reference);
    e.vcall(base + 4, 4, &args![buffer]);
}

// Typed from 006e3f30
/// `PathingRequestClosePoint::PathingRequestClosePoint`: the `PathingRequest` constructor, the
/// vtable, and the minimum and maximum distance from the two float constants (quieted, as the exe
/// moves them through the x87 stack) (`thiscall(this) -> this`).
pub fn close_point_new(
    e: &mut Engine,
    this: Ptr<PathingRequestClosePoint>,
) -> Ptr<PathingRequestClosePoint> {
    e.call(REQUEST_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), CLOSE_POINT_VTABLE);
    let minimum = e.mem.u32(DEFAULT_MIN_DISTANCE);
    e.mem.set_u32(this.addr() + 0xb0, x87_quiet_bits(minimum));
    let maximum = e.mem.u32(DEFAULT_MAX_DISTANCE);
    e.mem.set_u32(this.addr() + 0xb4, x87_quiet_bits(maximum));
    this
}

// Typed from 006e3f70
/// `PathingRequestClosePoint`'s scalar deleting destructor: the `PathingRequest` destructor body,
/// then the sized `operator delete` of the 0xB8-byte object when bit 0 of `flags` is set
/// (`thiscall(this, flags) -> this`).
pub fn close_point_delete(
    e: &mut Engine,
    this: Ptr<PathingRequestClosePoint>,
    flags: u32,
) -> Ptr<PathingRequestClosePoint> {
    e.call(REQUEST_DESTROY, &args![this]);
    if flags & 1 != 0 {
        e.call(SIZED_DELETE, &args![this, 0xb8u32]);
    }
    this
}

// Typed from 006e3fb0
/// `PathingRequestClosePoint`'s copy constructor: the `PathingRequest` copy constructor on
/// `other`, the vtable, then the two distances from `other` through their getters (quieted, as
/// the exe moves them through the x87 stack) (`thiscall(this, other) -> this`).
pub fn close_point_copy_new(
    e: &mut Engine,
    this: Ptr<PathingRequestClosePoint>,
    other: Ptr<PathingRequestClosePoint>,
) -> Ptr<PathingRequestClosePoint> {
    e.call(REQUEST_COPY_CONSTRUCT, &args![this, other]);
    e.mem.set_u32(this.addr(), CLOSE_POINT_VTABLE);
    let minimum = typed_call!(
        FAMILY,
        0x006d_2c20,
        pathfind_accessors::min_distance(e, other.cast())
    );
    e.set(
        this,
        PathingRequestClosePoint::fMinDistance,
        f32::from_bits(x87_quiet_bits(minimum.to_bits())),
    );
    let maximum = typed_call!(
        FAMILY,
        0x006d_2c40,
        pathfind_accessors::max_distance(e, other.cast())
    );
    e.set(
        this,
        PathingRequestClosePoint::fMaxDistance,
        f32::from_bits(x87_quiet_bits(maximum.to_bits())),
    );
    this
}

// Typed from 006e4030
/// `PathingRequestClosePoint::CopyTo`: `PathingRequest::CopyTo` into `destination`, then this
/// request's minimum and maximum distance into it through its setters, quieted (`thiscall(this,
/// destination)`).
pub fn close_point_copy_to(
    e: &mut Engine,
    this: Ptr<PathingRequestClosePoint>,
    destination: Ptr<PathingRequestClosePoint>,
) {
    e.call(REQUEST_COPY_TO, &args![this, destination]);
    let minimum = e.get(this, PathingRequestClosePoint::fMinDistance);
    e.call(
        SET_MIN_DISTANCE,
        &args![
            destination,
            f32::from_bits(x87_quiet_bits(minimum.to_bits()))
        ],
    );
    let maximum = e.get(this, PathingRequestClosePoint::fMaxDistance);
    typed_call!(
        FAMILY,
        0x006e_5ee0,
        opt_set_max(
            e,
            destination.cast(),
            f32::from_bits(x87_quiet_bits(maximum.to_bits()))
        )
    );
}

// Typed from 006e53c0
/// `PathingRequestFlee`'s scalar deleting destructor: the `PathingRequest` destructor body, then
/// the sized `operator delete` of the 0xB4-byte object when bit 0 of `flags` is set
/// (`thiscall(this, flags) -> this`).
pub fn flee_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(REQUEST_DESTROY, &args![this]);
    if flags & 1 != 0 {
        e.call(SIZED_DELETE, &args![this, 0xb4u32]);
    }
    this
}

// Typed from 006e5390
/// `PathingRequestFlee::PathingRequestFlee`: the `PathingRequest` base, the vtable and the default
/// flee distance `0101e704` (quieted, as the exe moves it through the x87 stack)
/// (`thiscall(this) -> this`).
pub fn flee_new(e: &mut Engine, this: Ptr<PathingRequestFlee>) -> Ptr<PathingRequestFlee> {
    e.call(REQUEST_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), FLEE_VTABLE);
    let distance = x87_quiet_bits(e.mem.u32(DEFAULT_MIN_DISTANCE));
    e.mem.set_u32(this.addr() + 0xb0, distance);
    this
}

// Typed from 006e5400
/// `PathingRequestFlee`'s copy constructor: the `PathingRequest` copy constructor, the vtable, then
/// the other's flee distance (`006d2c20`, stored as a float through the x87 stack)
/// (`thiscall(this, other) -> this`).
pub fn flee_copy_new(
    e: &mut Engine,
    this: Ptr<PathingRequestFlee>,
    other: Ptr,
) -> Ptr<PathingRequestFlee> {
    e.call(REQUEST_COPY_CONSTRUCT, &args![this, other]);
    e.mem.set_u32(this.addr(), FLEE_VTABLE);
    let distance = f64::from(typed_call!(
        FAMILY,
        0x006d_2c20,
        pathfind_accessors::min_distance(e, other.cast())
    ));
    e.mem.set_u32(this.addr() + 0xb0, x87_store32(distance));
    this
}

// Typed from 006e5470
/// `PathingRequestFlee::CopyTo`: the `PathingRequest` part, then the flee distance (quieted, as the
/// exe moves it through the x87 stack) (`thiscall(this, other)`).
pub fn flee_copy_to(e: &mut Engine, this: Ptr<PathingRequestFlee>, other: Ptr) {
    e.call(REQUEST_COPY_TO, &args![this, other]);
    let distance = x87_quiet_bits(e.mem.u32(this.addr() + 0xb0));
    e.mem.set_u32(other.addr() + 0xb0, distance);
}

// Typed from 006e54b0
/// `PathingRequestFlee::SaveGame`: the `PathingRequest` part, then the flee distance (4 bytes)
/// (`thiscall(this, buffer)`).
pub fn flee_save(e: &mut Engine, this: Ptr<PathingRequestFlee>, buffer: u32) {
    e.call(REQUEST_SAVE_GAME, &args![this, buffer]);
    e.call(SAVE_BYTES, &args![buffer, this.addr() + 0xb0, 4u32, 0u32]);
}

// Typed from 006e54e0
/// `PathingRequestFlee::LoadGame`: the `PathingRequest` part, then the flee distance (4 bytes)
/// (`thiscall(this, buffer)`).
pub fn flee_load(e: &mut Engine, this: Ptr<PathingRequestFlee>, buffer: u32) {
    e.call(REQUEST_LOAD_GAME, &args![this, buffer]);
    e.call(LOAD_BYTES, &args![buffer, this.addr() + 0xb0, 4u32]);
}

/// The `PathingRequestHide` vtable (`0106d32c`) and the `PathingRequestOptimalLocation` one
/// (`0106d3b8`).
const HIDE_VTABLE: u32 = 0x0106_d32c;
const OPTIMAL_LOCATION_VTABLE: u32 = 0x0106_d3b8;
/// The threat location's offset in a `PathingRequestHide` (`+0xB0`) and the hide distance's
/// (`+0xD8`).
const THREAT_LOCATION: u32 = 0xb0;
const HIDE_DISTANCE: u32 = 0xd8;
/// `00984230` (`thiscall`): the other request's threat location (`this + 0xB0`); `00885bd0`: its
/// hide distance (+0xD8) in ST0.
const GET_THREAT_LOCATION: u32 = 0x0098_4230;
const GET_HIDE_DISTANCE: u32 = 0x0088_5bd0;
/// `004ff7e0` (`thiscall`): the pathing location's destructor body.
const LOCATION_DESTRUCT: u32 = 0x004f_f7e0;
/// The request destructor body of the hide request (`006e2620`).
const REQUEST_DESTRUCT_HIDE: u32 = 0x006e_2620;
/// The getters and setters of the optimal-location request's four distances.
const GET_B8: u32 = 0x0048_ee50;
const GET_BC: u32 = 0x0099_e040;

// Typed from 006e55a0
/// `PathingRequestHide`'s scalar deleting destructor: the destructor body `006e55e0`, then the
/// sized `operator delete` of the 0xDC-byte object when bit 0 of `flags` is set
/// (`thiscall(this, flags) -> this`).
pub fn hide_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006e_55e0, hide_dtor(e, this.cast()));
    if flags & 1 != 0 {
        e.call(SIZED_DELETE, &args![this, 0xdcu32]);
    }
    this
}

// Typed from 006e5510
/// `PathingRequestHide::PathingRequestHide`: the `PathingRequest` base, the vtable, the threat
/// location (`006dcbb0`), the default hide distance `0101e704` (quieted, as the exe moves it
/// through the x87 stack) and flag `2` on the destination +0x34 (`006d2c00`)
/// (`thiscall(this) -> this`).
pub fn hide_new(e: &mut Engine, this: Ptr<PathingRequestHide>) -> Ptr<PathingRequestHide> {
    let base = this.addr();
    e.call(REQUEST_CONSTRUCT, &args![this]);
    e.mem.set_u32(base, HIDE_VTABLE);
    typed_call!(
        FAMILY,
        0x006d_cbb0,
        location::new(e, this.byte_add(THREAT_LOCATION).cast())
    );
    let distance = x87_quiet_bits(e.mem.u32(DEFAULT_MIN_DISTANCE));
    e.mem.set_u32(base + HIDE_DISTANCE, distance);
    typed_call!(
        FAMILY,
        0x006d_2c00,
        pathfind_accessors::location_set_flag_2(e, Ptr::new(base + 0x34))
    );
    this
}

// Typed from 006e55e0
/// The `PathingRequestHide` destructor body: the threat location (`004ff7e0`), then the
/// `PathingRequest` destructor body (`006e2620`) (`thiscall(this)`).
pub fn hide_dtor(e: &mut Engine, this: Ptr<PathingRequestHide>) {
    e.call(LOCATION_DESTRUCT, &args![this.addr() + THREAT_LOCATION]);
    e.call(REQUEST_DESTRUCT_HIDE, &args![this]);
}

// Typed from 006e5640
/// `PathingRequestHide`'s copy constructor: the `PathingRequest` copy constructor, the vtable, the
/// threat location built then assigned from the other's (`00984230`, `006dcce0`), the other's hide
/// distance (`00885bd0`, stored as a float) and flag `2` on the destination
/// (`thiscall(this, other) -> this`).
pub fn hide_copy_new(
    e: &mut Engine,
    this: Ptr<PathingRequestHide>,
    other: Ptr,
) -> Ptr<PathingRequestHide> {
    let threat = this.addr() + THREAT_LOCATION;
    e.call(REQUEST_COPY_CONSTRUCT, &args![this, other]);
    e.mem.set_u32(this.addr(), HIDE_VTABLE);
    typed_call!(
        FAMILY,
        0x006d_cbb0,
        location::new(e, this.byte_add(THREAT_LOCATION).cast())
    );
    let location_ = e.call(GET_THREAT_LOCATION, &args![other]).u32();
    typed_call!(
        FAMILY,
        0x006d_cce0,
        location::assign(
            e,
            Ptr::<PathingLocation>::new(threat),
            Ptr::<PathingLocation>::new(location_)
        )
    );
    let distance = e.call(GET_HIDE_DISTANCE, &args![other]).f64();
    e.mem
        .set_u32(this.addr() + HIDE_DISTANCE, x87_store32(distance));
    typed_call!(
        FAMILY,
        0x006d_2c00,
        pathfind_accessors::location_set_flag_2(e, Ptr::new(this.addr() + 0x34))
    );
    this
}

// Typed from 006e56f0
/// `PathingRequestHide::CopyTo`: the `PathingRequest` part, the threat location
/// (`PathingLocation::operator=`) and the hide distance (quieted, as the exe moves it through the
/// x87 stack) (`thiscall(this, other)`).
pub fn hide_copy_to(e: &mut Engine, this: Ptr<PathingRequestHide>, other: Ptr) {
    e.call(REQUEST_COPY_TO, &args![this, other]);
    typed_call!(
        FAMILY,
        0x006d_cce0,
        location::assign(
            e,
            Ptr::<PathingLocation>::new(other.addr() + THREAT_LOCATION),
            Ptr::<PathingLocation>::new(this.addr() + THREAT_LOCATION)
        )
    );
    let distance = x87_quiet_bits(e.mem.u32(this.addr() + HIDE_DISTANCE));
    e.mem.set_u32(other.addr() + HIDE_DISTANCE, distance);
}

// Typed from 006e5740
/// `PathingRequestHide::SaveGame`: the `PathingRequest` part, the threat location (its vtable slot
/// 0) and the hide distance (`thiscall(this, buffer)`).
pub fn hide_save(e: &mut Engine, this: Ptr<PathingRequestHide>, buffer: u32) {
    e.call(REQUEST_SAVE_GAME, &args![this, buffer]);
    e.vcall(this.addr() + THREAT_LOCATION, 0, &args![buffer]);
    e.call(
        SAVE_BYTES,
        &args![buffer, this.addr() + HIDE_DISTANCE, 4u32, 0u32],
    );
}

// Typed from 006e5790
/// `PathingRequestHide::LoadGame`: the `PathingRequest` part, the threat location (its vtable slot
/// +4) and the hide distance (`thiscall(this, buffer)`).
pub fn hide_load(e: &mut Engine, this: Ptr<PathingRequestHide>, buffer: u32) {
    e.call(REQUEST_LOAD_GAME, &args![this, buffer]);
    e.vcall(this.addr() + THREAT_LOCATION, 4, &args![buffer]);
    e.call(
        LOAD_BYTES,
        &args![buffer, this.addr() + HIDE_DISTANCE, 4u32],
    );
}

// Typed from 006e5d70
/// `PathingRequestOptimalLocation`'s scalar deleting destructor: the `PathingRequest` destructor
/// body (`006dad70`), then the sized `operator delete` of the 0xC0-byte object when bit 0 of
/// `flags` is set (`thiscall(this, flags) -> this`).
pub fn opt_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(REQUEST_DESTROY, &args![this]);
    if flags & 1 != 0 {
        e.call(SIZED_DELETE, &args![this, 0xc0u32]);
    }
    this
}

// Typed from 006e5ee0
/// A float setter (unnamed in the map; `thiscall(this, value)`): `value` stored at `this + 0xB4`
/// through the x87 stack, so a signalling NaN is stored quiet.
pub fn opt_set_max(e: &mut Engine, this: Ptr, value: f32) {
    e.mem.set_u32(
        this.addr().wrapping_add(0xb4),
        x87_quiet_bits(value.to_bits()),
    );
}

// Typed from 006e5d10
/// `PathingRequestOptimalLocation::PathingRequestOptimalLocation`: the `PathingRequest` base, the
/// vtable, and the default distances (minimum, maximum, absolute minimum, absolute maximum;
/// quieted, as the exe moves them through the x87 stack) (`thiscall(this) -> this`).
pub fn opt_new(
    e: &mut Engine,
    this: Ptr<PathingRequestOptimalLocation>,
) -> Ptr<PathingRequestOptimalLocation> {
    let base = this.addr();
    e.call(REQUEST_CONSTRUCT, &args![this]);
    e.mem.set_u32(base, OPTIMAL_LOCATION_VTABLE);
    for (offset, constant) in [
        (0xb0u32, DEFAULT_MIN_DISTANCE),
        (0xb4, DEFAULT_MAX_DISTANCE),
        (0xb8, DEFAULT_MIN_DISTANCE),
        (0xbc, DEFAULT_MAX_DISTANCE),
    ] {
        let value = x87_quiet_bits(e.mem.u32(constant));
        e.mem.set_u32(base + offset, value);
    }
    this
}

// Typed from 006e5db0
/// `PathingRequestOptimalLocation`'s copy constructor: the `PathingRequest` copy constructor, the
/// vtable, then the other's four distances through its getters, each stored as a float
/// (`thiscall(this, other) -> this`).
pub fn opt_copy_new(
    e: &mut Engine,
    this: Ptr<PathingRequestOptimalLocation>,
    other: Ptr,
) -> Ptr<PathingRequestOptimalLocation> {
    let base = this.addr();
    e.call(REQUEST_COPY_CONSTRUCT, &args![this, other]);
    e.mem.set_u32(base, OPTIMAL_LOCATION_VTABLE);
    for (offset, getter) in [
        (0xb0u32, GET_MIN_DISTANCE),
        (0xb4, GET_MAX_DISTANCE),
        (0xb8, GET_B8),
        (0xbc, GET_BC),
    ] {
        let value = if getter == GET_MIN_DISTANCE {
            f64::from(typed_call!(
                FAMILY,
                0x006d_2c20,
                pathfind_accessors::min_distance(e, other)
            ))
        } else if getter == GET_MAX_DISTANCE {
            f64::from(typed_call!(
                FAMILY,
                0x006d_2c40,
                pathfind_accessors::max_distance(e, other)
            ))
        } else {
            e.call(getter, &args![other]).f64()
        };
        e.mem.set_u32(base + offset, x87_store32(value));
    }
    this
}

// Typed from 006e5e60
/// `PathingRequestOptimalLocation::CopyTo`: the `PathingRequest` part, then the four distances
/// through the other's setters (`00507610`, `006e5ee0`, `006e4ef0`, `006e4320`; quieted, as the exe
/// moves them through the x87 stack) (`thiscall(this, other)`).
pub fn opt_copy_to(e: &mut Engine, this: Ptr<PathingRequestOptimalLocation>, other: Ptr) {
    let base = this.addr();
    e.call(REQUEST_COPY_TO, &args![this, other]);
    let value = x87_quiet_bits(e.mem.u32(base + 0xb0));
    e.call(SET_MIN_DISTANCE, &args![other, value]);
    let value = f32::from_bits(x87_quiet_bits(e.mem.u32(base + 0xb4)));
    typed_call!(FAMILY, 0x006e_5ee0, opt_set_max(e, other, value));
    let value = x87_quiet_bits(e.mem.u32(base + 0xb8));
    typed_call!(
        FAMILY,
        0x006e_4ef0,
        super::covered_move::set_height_4ef0(e, other.cast(), f32::from_bits(value))
    );
    let value = x87_quiet_bits(e.mem.u32(base + 0xbc));
    typed_call!(
        FAMILY,
        0x006e_4320,
        cover_request::set_max_cover_distance(e, other.cast(), f32::from_bits(value))
    );
}

// Typed from 006e5f00
/// `PathingRequestOptimalLocation::SaveGame`: the `PathingRequest` part, then `fMinDistance` and
/// `fMaxDistance` (the absolute distances are not saved) (`thiscall(this, buffer)`).
pub fn opt_save(e: &mut Engine, this: Ptr<PathingRequestOptimalLocation>, buffer: u32) {
    let base = this.addr();
    e.call(REQUEST_SAVE_GAME, &args![this, buffer]);
    e.call(SAVE_BYTES, &args![buffer, base + 0xb0, 4u32, 0u32]);
    e.call(SAVE_BYTES, &args![buffer, base + 0xb4, 4u32, 0u32]);
}

// Typed from 006e5f50
/// `PathingRequestOptimalLocation::LoadGame`: the `PathingRequest` part, then `fMinDistance` and
/// `fMaxDistance` (`thiscall(this, buffer)`).
pub fn opt_load(e: &mut Engine, this: Ptr<PathingRequestOptimalLocation>, buffer: u32) {
    let base = this.addr();
    e.call(REQUEST_LOAD_GAME, &args![this, buffer]);
    e.call(LOAD_BYTES, &args![buffer, base + 0xb0, 4u32]);
    e.call(LOAD_BYTES, &args![buffer, base + 0xb4, 4u32]);
}
