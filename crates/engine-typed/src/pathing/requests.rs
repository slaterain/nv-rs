//! The pathing requests and the small unnamed pathing object of `run_006e2210` (flags, a pathing
//! location, a point, a reference): constructors, deleting destructors, copy constructors, `CopyTo`,
//! save and load.

use super::layout::{
    PathingLocation, PathingRequestClosePoint, PathingRequestFlee, PathingRequestHide,
    PathingRequestOptimalLocation,
};
use super::FAMILY;
use crate::forms;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_load32, x87_mul, x87_quiet, x87_quiet_bits, x87_store32};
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
        super::location::copy(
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
        super::location::new(e, this.byte_add(4).cast())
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
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), 0xb8u32)
        );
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
        super::pathfind_accessors::min_distance(e, other.cast())
    );
    e.set(
        this,
        PathingRequestClosePoint::fMinDistance,
        f32::from_bits(x87_quiet_bits(minimum.to_bits())),
    );
    let maximum = typed_call!(
        FAMILY,
        0x006d_2c40,
        super::pathfind_accessors::max_distance(e, other.cast())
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
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), 0xb4u32)
        );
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
        super::pathfind_accessors::min_distance(e, other.cast())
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
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), 0xdcu32)
        );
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
        super::location::new(e, this.byte_add(THREAT_LOCATION).cast())
    );
    let distance = x87_quiet_bits(e.mem.u32(DEFAULT_MIN_DISTANCE));
    e.mem.set_u32(base + HIDE_DISTANCE, distance);
    typed_call!(
        FAMILY,
        0x006d_2c00,
        super::pathfind_accessors::location_set_flag_2(e, Ptr::new(base + 0x34))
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
        super::location::new(e, this.byte_add(THREAT_LOCATION).cast())
    );
    let location_ = e.call(GET_THREAT_LOCATION, &args![other]).u32();
    typed_call!(
        FAMILY,
        0x006d_cce0,
        super::location::assign(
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
        super::pathfind_accessors::location_set_flag_2(e, Ptr::new(this.addr() + 0x34))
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
        super::location::assign(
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
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), 0xc0u32)
        );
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
                super::pathfind_accessors::min_distance(e, other)
            ))
        } else if getter == GET_MAX_DISTANCE {
            f64::from(typed_call!(
                FAMILY,
                0x006d_2c40,
                super::pathfind_accessors::max_distance(e, other)
            ))
        } else if getter == GET_B8 {
            f64::from(typed_call!(
                forms::FAMILY,
                0x0048_ee50,
                forms::component_parts::float_at_b8(e, other.addr())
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
        super::cover_request::set_max_cover_distance(e, other.cast(), f32::from_bits(value))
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

// ---- The `PathingRequest` base (the pathingrequest unit) and the avoid-node array ----
//
// `PathingRequest` (Xbox PDB, 0xB0 bytes) offsets, as the PC code uses them: `Origin` +0xC and
// `Destination` +0x34 (`PathingLocation`s), `LockData` +0x5C, `fActorRadius` +0x68,
// `fActorHeight` +0x6C, `fGoalZDelta` +0x70, `fTargetRadius` +0x74, `fCenterRadius` +0x78, `Center`
// +0x7C, `fSmoothingRandomness` +0x88, `fGoalAngle` +0x8C, `fInitialPathHeading` +0x90,
// `spAvoidNodeArray` +0x94, the flags +0x98 to +0xA4, `iRetryCount` +0xA8 and
// `bFailIfGoalOccupied` +0xAC.

/// The `PathingRequest` vtable (`0106d030`).
const REQUEST_VTABLE: u32 = 0x0106_d030;
/// The default actor radius (a `float`, `0104ef40`), the default goal z delta (`0106b158`) and the
/// default target radius (`0119e4bc`) the constructor stores.
const DEFAULT_ACTOR_RADIUS: u32 = 0x0104_ef40;
const DEFAULT_GOAL_Z_DELTA: u32 = 0x0106_b158;
const DEFAULT_TARGET_RADIUS: u32 = 0x0119_e4bc;
/// The zero point (`NiPoint3`, `011f426c`) the center is copied from.
const ZERO_POINT: u32 = 0x011f_426c;
/// `0.6` (a `double`, `010290b8`): the factor on the actor's height.
const RADIUS_FACTOR: u32 = 0x0102_90b8;
/// The avoid-node array's vtables: the class's two (`0106d204`, `0106d1f8`), the derived class's
/// two (`0106d1e4`, `0106d1d8`) and the `BSSimpleArray` instance's (`0106d218`).
const AVOID_ARRAY_VTABLE: u32 = 0x0106_d204;
const AVOID_ARRAY_SECOND_VTABLE: u32 = 0x0106_d1f8;
const AVOID_ARRAY_DERIVED_VTABLE: u32 = 0x0106_d1e4;
const AVOID_ARRAY_DERIVED_SECOND_VTABLE: u32 = 0x0106_d1d8;
const AVOID_NODE_ARRAY_VTABLE: u32 = 0x0106_d218;
/// `NiRefObject`'s constructor (`004968b0`) and destructor body (`00496910`).
const REF_OBJECT_CONSTRUCT: u32 = 0x0049_68b0;
const REF_OBJECT_DESTRUCT: u32 = 0x0049_6910;
/// `PathingLocation::PathingLocation` from an actor (`006dcd70`).
const LOCATION_CONSTRUCT_FROM_ACTOR: u32 = 0x006d_cd70;
/// `ActorLockData`'s constructor (`00540720`), the one from an actor (`00502670`) and the copy
/// (`00502630`).
const LOCK_DATA_CONSTRUCT: u32 = 0x0054_0720;
const LOCK_DATA_CONSTRUCT_FROM_ACTOR: u32 = 0x0050_2670;
const LOCK_DATA_ASSIGN: u32 = 0x0050_2630;
/// The `BSSimpleArray` release (`008454f0(this, word)`).
const ARRAY_RELEASE: u32 = 0x0084_54f0;
/// `BGSSaveGameBuffer::SaveVariableSizedValue` (`00865f60`) and `BGSLoadGameBuffer`'s
/// `LoadVariableSizedValue` (`00864a60`).
const SAVE_VARIABLE_SIZED_VALUE: u32 = 0x0086_5f60;
const LOAD_VARIABLE_SIZED_VALUE: u32 = 0x0086_4a60;
/// An avoid node's save (`006dc890`) and load (`006dc910`).
const AVOID_NODE_SAVE: u32 = 0x006d_c890;
const AVOID_NODE_LOAD: u32 = 0x006d_c910;
/// `MemoryManager` allocation (`00401000`) and the game's `operator delete` (`00401030`).
const ALLOCATE: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// The avoid nodes' construct loop (`006e3c90`), reallocation (`006e3d30`), destroy (`0072ba80`)
/// and the block reallocation (`0042f5d0`).
const AVOID_NODES_CONSTRUCT: u32 = 0x006e_3c90;
const AVOID_NODES_REALLOCATE: u32 = 0x006e_3d30;
const AVOID_NODES_DESTROY: u32 = 0x0072_ba80;
const REALLOCATE: u32 = 0x0042_f5d0;
/// `NiAllocate` (`00aa13e0`) for the requests, and the avoid-node pointer's assignment (`006dadb0`).
const AVOID_POINTER_ASSIGN: u32 = 0x006d_adb0;
/// The request's parts `CopyTo` moves through their getters and setters: the actor (`0048d150` /
/// `006d3ac0`), the actor radius (`009a7c40` / `0051b840`), the actor height (`0069ef80` /
/// `006d3ae0`), the lock data (`006c9900`), the target radius (`009b0bd0` / `006d3b00`), the center
/// and its radius (`006a7910`, `006a78f0`), the goal z delta (`0051b860`), the destination
/// (`0069e390` / `006d61e0`) and the smoothing randomness (`0051b8e0`).
const GET_ACTOR: u32 = 0x0048_d150;
const SET_ACTOR: u32 = 0x006d_3ac0;
const GET_ACTOR_RADIUS: u32 = 0x009a_7c40;
const SET_ACTOR_RADIUS: u32 = 0x0051_b840;
const SET_ACTOR_HEIGHT: u32 = 0x006d_3ae0;
const GET_LOCK_DATA: u32 = 0x006c_9900;
const GET_TARGET_RADIUS: u32 = 0x009b_0bd0;
const SET_TARGET_RADIUS: u32 = 0x006d_3b00;
const GET_CENTER: u32 = 0x006a_7910;
const GET_CENTER_RADIUS: u32 = 0x006a_78f0;
const GET_GOAL_Z_DELTA: u32 = 0x0051_b860;
const GET_DESTINATION: u32 = 0x0069_e390;
const SET_DESTINATION: u32 = 0x006d_61e0;
const GET_SMOOTHING: u32 = 0x0051_b8e0;
/// The actor fill's callees: its size (`008be280`), `CanSwim` (`0087f350`), `CanFly` (`0087f390`)
/// and its process (`004181e0`, +0x30).
const ACTOR_SIZE: u32 = 0x008b_e280;
const CAN_SWIM: u32 = 0x0087_f350;
const CAN_FLY: u32 = 0x0087_f390;
const GET_PROCESS: u32 = 0x0041_81e0;
/// The load buffer's version (vtable slot 0, a byte) and its actor (slot +0xC).
const BUFFER_VERSION_SLOT: u32 = 0x0;
const BUFFER_ACTOR_SLOT: u32 = 0xc;
/// `MobileObject::GetCurrentPackage` (`009344a0`), a package's type (`009611e0`) and its target
/// (`006780e0`); the player global `011dea3c` the target is compared with.
const GET_CURRENT_PACKAGE: u32 = 0x0093_44a0;
const PACKAGE_TYPE: u32 = 0x0096_11e0;
const PACKAGE_TARGET: u32 = 0x0067_80e0;
const PLAYER_GLOBAL: u32 = 0x011d_ea3c;
/// `PathingRequestCover`'s constructor (`006e4080`), the error print (`005b5e40`, overridable) and
/// its format (`0106d1a4`).
const COVER_CONSTRUCT: u32 = 0x006e_4080;
const PRINT_ERROR: u32 = 0x005b_5e40;
const FORMAT_UNKNOWN_TYPE: u32 = 0x0106_d1a4;
/// `PathingLocation::PrintDebugText` (`006de790`), the printer's line slot (+0x14) and the debug
/// text's formats.
const LOCATION_PRINT_DEBUG_TEXT: u32 = 0x006d_e790;
const PRINT_SLOT: u32 = 0x14;
const FORMAT_ORIGIN: u32 = 0x0106_d198;
const FORMAT_DESTINATION: u32 = 0x0106_d188;
const FORMAT_ACTOR_RADIUS: u32 = 0x0106_d174;
const FORMAT_GOAL_Z_DELTA: u32 = 0x0106_d160;
const FORMAT_TARGET_RADIUS: u32 = 0x0106_d14c;
const FORMAT_ALLOW_INCOMPLETE_PATH: u32 = 0x0106_d130;
const FORMAT_CENTER: u32 = 0x0106_d10c;
const FORMAT_FACE_TARGET_AT_GOAL: u32 = 0x0106_d0f4;
const FORMAT_GOAL_ANGLE: u32 = 0x0106_d0e4;
const FORMAT_INITIAL_HEADING: u32 = 0x0106_d0c8;
const FORMAT_GO_DIRECT_IF_PATHING_FAILS: u32 = 0x0106_d0a0;
const FORMAT_TRY_CURVED_PATH: u32 = 0x0106_d088;
const FORMAT_IGNORE_LOCKS: u32 = 0x0106_d074;
const FORMAT_RETRY_COUNT: u32 = 0x0106_d054;
/// `"true"` (`0102fd2c`) and `"false"` (`0102fd24`); the `0.0` double the center radius is compared
/// against (`01012060`).
const TEXT_TRUE: u32 = 0x0102_fd2c;
const TEXT_FALSE: u32 = 0x0102_fd24;
const NO_CENTER_RADIUS: u32 = 0x0101_2060;

/// `FSTP dword` of a value the callee left in `ST0`, as the float word.
#[inline(always)]
fn st0_float(value: f64) -> f32 {
    f32::from_bits(x87_store32(value))
}

/// The text of a flag byte: `"true"` or `"false"`.
#[inline(always)]
fn flag_text(e: &Engine, address: u32) -> u32 {
    if e.mem.u8(address) != 0 {
        TEXT_TRUE
    } else {
        TEXT_FALSE
    }
}

/// `FLD float [address]; FSTP double`: a `float` pushed as a `double`.
#[inline(always)]
fn float_as_double(e: &Engine, address: u32) -> f64 {
    x87_load32(e.mem.u32(address))
}

/// Copies `count` words from `from` to `to` (`MOV`, never through the x87 stack).
#[inline(always)]
fn copy_words(e: &mut Engine, to: u32, from: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}

/// The member constructors both `PathingRequest` constructors run after the vtable: the two
/// locations, the lock data, the center point and the avoid-node pointer (null).
fn construct_members(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x006d_cbb0,
        super::location::new(e, this.byte_add(0xc).cast())
    );
    typed_call!(
        FAMILY,
        0x006d_cbb0,
        super::location::new(e, this.byte_add(0x34).cast())
    );
    e.call(LOCK_DATA_CONSTRUCT, &args![base + 0x5c]);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base + 0x7c));
    typed_call!(
        FAMILY,
        0x006b_37b0,
        super::smoother_pov::holder_new(e, Ptr::new(base + 0x94), 0u32)
    );
}

// Typed from 006e2420
/// `PathingRequest::PathingRequest` (Xbox PDB): the `NiRefObject` base, the vtable, the member
/// constructors, then the defaults: the actor radius from `0104ef40`, the height 1.0, the goal z
/// delta from `0106b158`, the target radius from [`default_target_radius`], the center radius 0,
/// the zero center, the goal angle and the initial heading 0, the flags (`bAllowIncompletePath`,
/// `bSoftGoalRadius` and `bCanSwim` set, the others clear), the retry count 3, the smoothing
/// randomness 0 (`thiscall(this) -> this`).
pub fn request_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(REF_OBJECT_CONSTRUCT, &args![this]);
    e.mem.set_u32(base, REQUEST_VTABLE);
    construct_members(e, this);
    let radius = x87_quiet_bits(e.global::<u32>(DEFAULT_ACTOR_RADIUS));
    e.mem.set_u32(base + 0x68, radius);
    e.mem.set_f32(base + 0x6c, 1.0);
    let goal_z = x87_quiet_bits(e.global::<u32>(DEFAULT_GOAL_Z_DELTA));
    e.mem.set_u32(base + 0x70, goal_z);
    let target_radius = typed_call!(FAMILY, 0x006e_25d0, default_target_radius(e));
    e.mem
        .set_u32(base + 0x74, x87_store32(f64::from(target_radius)));
    e.mem.set_f32(base + 0x78, 0.0);
    for i in 0..3u32 {
        let word = e.global::<u32>(ZERO_POINT + 4 * i);
        e.mem.set_u32(base + 0x7c + 4 * i, word);
    }
    e.mem.set_f32(base + 0x8c, 0.0);
    e.mem.set_f32(base + 0x90, 0.0);
    for (offset, value) in [
        (0x98u32, 0u8),
        (0x99, 0),
        (0x9a, 0),
        (0x9b, 1),
        (0x9c, 1),
        (0x9d, 1),
        (0x9e, 0),
        (0x9f, 0),
        (0xa0, 0),
        (0xa1, 0),
        (0xa2, 0),
        (0xa3, 0),
        (0xa4, 0),
    ] {
        e.mem.set_u8(base + offset, value);
    }
    e.mem.set_u32(base + 0xa8, 3);
    e.mem.set_u8(base + 0xac, 0);
    e.mem.set_f32(base + 0x88, 0.0);
    this
}

// Typed from 006e25d0
/// The float at `0119e4bc` (`FLD`): the default target radius the constructor stores.
pub fn default_target_radius(e: &mut Engine) -> f32 {
    x87_quiet(e.global::<f32>(DEFAULT_TARGET_RADIUS))
}

// Typed from 006e25e0
/// The `PathingRequest` scalar deleting destructor (Xbox PDB): the destructor body
/// (`006e2620`), then the sized `operator delete` of the 0xB0-byte object when bit 0 of `flags` is
/// set (`thiscall(this, flags) -> this`).
pub fn request_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006e_2620, request_dtor(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), 0xb0u32)
        );
    }
    this
}

// Typed from 006e2620
/// The `PathingRequest` destructor body: the vtable, then the avoid-node pointer (`006b37e0`), the
/// destination and the origin (`004ff7e0`) and the `NiRefObject` base (`00496910`)
/// (`thiscall(this)`).
pub fn request_dtor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, REQUEST_VTABLE);
    typed_call!(
        FAMILY,
        0x006b_37e0,
        super::smoother_pov::holder_drop(e, Ptr::new(base + 0x94))
    );
    e.call(MEMBER_DESTRUCT, &args![base + 0x34]);
    e.call(MEMBER_DESTRUCT, &args![base + 0xc]);
    e.call(REF_OBJECT_DESTRUCT, &args![this]);
}

// Typed from 006e26a0
/// `PathingRequest::PathingRequest_ov2` (Xbox PDB), the copy constructor: the base, the vtable and
/// the members as in the default constructor, then the other's `CopyTo` (`006e2750`) into `this`
/// (`thiscall(this, other) -> this`).
pub fn request_copy_construct(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    e.call(REF_OBJECT_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), REQUEST_VTABLE);
    construct_members(e, this);
    typed_call!(FAMILY, 0x006e_2750, request_copy_to(e, other, this));
    this
}

// Typed from 006e2750
/// `PathingRequest::CopyTo` (Xbox PDB): copies the request into `other` through the getters and
/// setters of each part, then the flags, the goal angle, the initial heading, the retry count and
/// `bFailIfGoalOccupied` directly (`bDrawDebugGeometry` at +0x9A is not copied)
/// (`thiscall(this, other)`).
pub fn request_copy_to(e: &mut Engine, this: Ptr, other: Ptr) {
    let actor = e.call(GET_ACTOR, &args![this]).u32();
    e.call(SET_ACTOR, &args![other, actor]);
    let origin = typed_call!(FAMILY, 0x006a_9540, super::search::at_34(e, this));
    typed_call!(
        FAMILY,
        0x006d_1bc0,
        super::pathfind_accessors::set_embedded_location(e, other, Ptr::new(origin))
    );
    let radius = st0_float(e.call(GET_ACTOR_RADIUS, &args![this]).f64());
    e.call(SET_ACTOR_RADIUS, &args![other, radius]);
    let height = st0_float(typed_call!(
        FAMILY,
        0x0069_ef80,
        super::search::request_radius(e, this)
    ));
    e.call(SET_ACTOR_HEIGHT, &args![other, height]);
    let lock_data = e.call(GET_LOCK_DATA, &args![this]).u32();
    typed_call!(FAMILY, 0x006e_29b0, set_lock_data(e, other, lock_data));
    let target_radius = st0_float(e.call(GET_TARGET_RADIUS, &args![this]).f64());
    e.call(SET_TARGET_RADIUS, &args![other, target_radius]);
    e.with_stack(0xc, |e, center| {
        e.call(GET_CENTER, &args![this, center]);
        let center_radius = st0_float(e.call(GET_CENTER_RADIUS, &args![this]).f64());
        typed_call!(
            FAMILY,
            0x006e_2980,
            set_center(e, other, center.addr(), center_radius)
        );
    });
    let goal_z = st0_float(e.call(GET_GOAL_Z_DELTA, &args![this]).f64());
    typed_call!(FAMILY, 0x006e_2960, set_goal_z_delta(e, other, goal_z));
    let destination = e.call(GET_DESTINATION, &args![this]).u32();
    e.call(SET_DESTINATION, &args![other, destination]);
    let goal_z = st0_float(e.call(GET_GOAL_Z_DELTA, &args![this]).f64());
    typed_call!(FAMILY, 0x006e_2960, set_goal_z_delta(e, other, goal_z));
    let randomness = st0_float(e.call(GET_SMOOTHING, &args![this]).f64());
    typed_call!(
        FAMILY,
        0x006e_29d0,
        set_smoothing_randomness(e, other, randomness)
    );

    let from = this.addr();
    let to = other.addr();
    let byte = e.mem.u8(from + 0x98);
    e.mem.set_u8(to + 0x98, byte);
    let angle = x87_quiet_bits(e.mem.u32(from + 0x8c));
    e.mem.set_u32(to + 0x8c, angle);
    let heading = x87_quiet_bits(e.mem.u32(from + 0x90));
    e.mem.set_u32(to + 0x90, heading);
    for offset in [
        0x99u32, 0x9b, 0x9c, 0x9d, 0x9e, 0x9f, 0xa0, 0xa1, 0xa2, 0xa3, 0xa4,
    ] {
        let byte = e.mem.u8(from + offset);
        e.mem.set_u8(to + offset, byte);
    }
    let retries = e.mem.u32(from + 0xa8);
    e.mem.set_u32(to + 0xa8, retries);
    let byte = e.mem.u8(from + 0xac);
    e.mem.set_u8(to + 0xac, byte);
}

// Typed from 006e2960
/// Sets `fGoalZDelta` (+0x70), quieted (the exe moves the value through the x87 stack)
/// (`thiscall(this, value)`).
pub fn set_goal_z_delta(e: &mut Engine, this: Ptr, value: f32) {
    e.mem
        .set_u32(this.addr() + 0x70, x87_quiet_bits(value.to_bits()));
}

// Typed from 006e2980
/// Sets `Center` (+0x7C, three words from `center`) and `fCenterRadius` (+0x78), the radius quieted
/// (`thiscall(this, center, radius)`).
pub fn set_center(e: &mut Engine, this: Ptr, center: u32, radius: f32) {
    copy_words(e, this.addr() + 0x7c, center, 3);
    e.mem
        .set_u32(this.addr() + 0x78, x87_quiet_bits(radius.to_bits()));
}

// Typed from 006e29b0
/// Copies `lock_data` into `LockData` (+0x5C) with `00502630` (`thiscall(this, lock_data)`).
pub fn set_lock_data(e: &mut Engine, this: Ptr, lock_data: u32) {
    e.call(LOCK_DATA_ASSIGN, &args![this.addr() + 0x5c, lock_data]);
}

// Typed from 006e29d0
/// Sets `fSmoothingRandomness` (+0x88), quieted (`thiscall(this, value)`).
pub fn set_smoothing_randomness(e: &mut Engine, this: Ptr, value: f32) {
    e.mem
        .set_u32(this.addr() + 0x88, x87_quiet_bits(value.to_bits()));
}

// Typed from 006e29f0
/// Fills the request from `actor` (no name in the engine map): the origin becomes the actor's
/// location (a `PathingLocation` built on the stack by `006dcd70`, assigned with `006dcce0`,
/// destroyed with `004ff7e0`), the actor height 0.6 times `008be280`, the lock data from the actor
/// (`006e2b20`), `bCanSwim` and `bCanFly` from `0087f350` and `0087f390`, `bCantOpenDoors` from the
/// actor's process (`004181e0` +0x30, slot +0x28) when the actor's slot +0x21C says so, and the
/// initial heading from the actor's slot +0x2BC (with 0) (`thiscall(this, actor)`).
pub fn fill_from_actor(e: &mut Engine, this: Ptr, actor: u32) {
    e.with_stack(0x28, |e, local| {
        let location = e
            .call(LOCATION_CONSTRUCT_FROM_ACTOR, &args![local, actor])
            .u32();
        typed_call!(
            FAMILY,
            0x006d_cce0,
            super::location::assign(
                e,
                Ptr::<PathingLocation>::new(this.addr() + 0xc),
                Ptr::<PathingLocation>::new(location)
            )
        );
        e.call(MEMBER_DESTRUCT, &args![local]);
    });
    let size = e.call(ACTOR_SIZE, &args![actor]).f64();
    let factor = e.global::<f64>(RADIUS_FACTOR);
    let height = x87_store32(x87_mul(size, factor));
    e.call(SET_ACTOR_HEIGHT, &args![this, x87_quiet_bits(height)]);
    typed_call!(
        FAMILY,
        0x006e_2b20,
        set_lock_data_from_actor(e, this, actor)
    );
    let can_swim = e.call(CAN_SWIM, &args![actor]).u8();
    typed_call!(FAMILY, 0x006e_2b70, set_can_swim(e, this, can_swim));
    let can_fly = e.call(CAN_FLY, &args![actor]).u8();
    typed_call!(FAMILY, 0x006e_2b90, set_can_fly(e, this, can_fly));
    if e.vcall(actor, 0x21c, &[]).bool() {
        let process = e.call(GET_PROCESS, &args![actor]).u32().wrapping_add(0x30);
        let cant_open = e.vcall(process, 0x28, &[]).u8();
        typed_call!(FAMILY, 0x006e_2b50, set_cant_open_doors(e, this, cant_open));
    }
    let heading = st0_float(e.vcall(actor, 0x2bc, &args![0u32]).f64());
    typed_call!(FAMILY, 0x006e_2bb0, set_initial_heading(e, this, heading));
}

// Typed from 006e2b20
/// Sets `LockData` (+0x5C) from `actor`: the actor's lock data built on the stack (`00502670`),
/// copied with `00502630` (`thiscall(this, actor)`).
pub fn set_lock_data_from_actor(e: &mut Engine, this: Ptr, actor: u32) {
    e.with_stack(0xc, |e, local| {
        let lock_data = e
            .call(LOCK_DATA_CONSTRUCT_FROM_ACTOR, &args![local, actor])
            .u32();
        e.call(LOCK_DATA_ASSIGN, &args![this.addr() + 0x5c, lock_data]);
    });
}

// Typed from 006e2b50
/// Sets `bCantOpenDoors` (+0x98) (`thiscall(this, value)`).
pub fn set_cant_open_doors(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0x98), value);
}

// Typed from 006e2b70
/// Sets `bCanSwim` (+0x9D) (`thiscall(this, value)`).
pub fn set_can_swim(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr() + 0x9d, value);
}

// Typed from 006e2b90
/// Sets `bCanFly` (+0x9E) (`thiscall(this, value)`).
pub fn set_can_fly(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr() + 0x9e, value);
}

// Typed from 006e2bb0
/// Sets `fInitialPathHeading` (+0x90, quieted) and `bFirstTangentUsesHeading` (+0xA0, 1)
/// (`thiscall(this, heading)`).
pub fn set_initial_heading(e: &mut Engine, this: Ptr, heading: f32) {
    e.mem
        .set_u32(this.addr() + 0x90, x87_quiet_bits(heading.to_bits()));
    e.mem.set_u8(this.addr() + 0xa0, 1);
}

// Typed from 006e2be0
/// `PathingRequest::PrintDebugText` (Xbox PDB): prints the request through the printer's slot
/// +0x14 (`printer, 0, 1, format, ...`): the origin's and destination's own text
/// (`PathingLocation::PrintDebugText` into a 0x100-byte buffer), the actor radius, the goal z
/// delta and the target radius (as `double`s), `bAllowIncompletePath` (+0x9B), the center and its
/// radius when the radius is not the constant at `01012060` (NaN included), `bFaceTargetAtGoal`
/// (+0x99) and the goal angle when it is set, the initial heading when `bFirstTangentUsesHeading`
/// (+0xA0) is set, `bGoDirectIfPathingFails`, `bTryToUseCurvedPath`, `bIgnoreLocks` and the retry
/// count (`thiscall(this, printer)`).
pub fn print_debug_text(e: &mut Engine, this: Ptr, printer: u32) {
    let base = this.addr();
    let print = |e: &mut Engine, words: &[u32]| {
        let mut all = vec![0u32, 1];
        all.extend_from_slice(words);
        e.vcall(printer, PRINT_SLOT, &all);
    };
    e.with_stack(0x100, |e, text| {
        e.call(
            LOCATION_PRINT_DEBUG_TEXT,
            &args![base + 0xc, text, 0x100u32],
        );
        print(e, &args![FORMAT_ORIGIN, text]);
        e.call(
            LOCATION_PRINT_DEBUG_TEXT,
            &args![base + 0x34, text, 0x100u32],
        );
        print(e, &args![FORMAT_DESTINATION, text]);
    });
    let radius = float_as_double(e, base + 0x68);
    print(e, &args![FORMAT_ACTOR_RADIUS, radius]);
    let goal_z = float_as_double(e, base + 0x70);
    print(e, &args![FORMAT_GOAL_Z_DELTA, goal_z]);
    let target_radius = float_as_double(e, base + 0x74);
    print(e, &args![FORMAT_TARGET_RADIUS, target_radius]);
    let text = flag_text(e, base + 0x9b);
    print(e, &args![FORMAT_ALLOW_INCOMPLETE_PATH, text]);
    // FCOMP double; TEST AH,0x44; JNP: skipped only when equal (a NaN is not equal, so it prints).
    let no_radius: f64 = e.global(NO_CENTER_RADIUS);
    if x87_load32(e.mem.u32(base + 0x78)) != no_radius {
        let center_radius = float_as_double(e, base + 0x78);
        let z = float_as_double(e, base + 0x84);
        let y = float_as_double(e, base + 0x80);
        let x = float_as_double(e, base + 0x7c);
        print(e, &args![FORMAT_CENTER, x, y, z, center_radius]);
    }
    let text = flag_text(e, base + 0x99);
    print(e, &args![FORMAT_FACE_TARGET_AT_GOAL, text]);
    if e.mem.u8(base + 0x99) != 0 {
        let angle = float_as_double(e, base + 0x8c);
        print(e, &args![FORMAT_GOAL_ANGLE, angle]);
    }
    if e.mem.u8(base + 0xa0) != 0 {
        let heading = float_as_double(e, base + 0x90);
        print(e, &args![FORMAT_INITIAL_HEADING, heading]);
    }
    let text = flag_text(e, base + 0xa1);
    print(e, &args![FORMAT_GO_DIRECT_IF_PATHING_FAILS, text]);
    let text = flag_text(e, base + 0xa2);
    print(e, &args![FORMAT_TRY_CURVED_PATH, text]);
    let text = flag_text(e, base + 0xa4);
    print(e, &args![FORMAT_IGNORE_LOCKS, text]);
    let retries = e.mem.u32(base + 0xa8);
    print(e, &args![FORMAT_RETRY_COUNT, retries]);
}

/// A request of one kind: allocated (`00aa13e0`) and constructed, null when the allocation fails.
fn new_request(e: &mut Engine, size: u32, make: impl FnOnce(&mut Engine, Ptr) -> Ptr) -> Ptr {
    let block = Ptr::<()>::new(typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, size)
    ));
    if block.is_null() {
        Ptr::NULL
    } else {
        make(e, block)
    }
}

// Typed from 006e2f80
/// `PathingRequest::CreatePathingRequest` (Xbox PDB, `cdecl`): a new request of `kind`: 0
/// `PathingRequest`, 1 cover, 2 close point, 3 flee, 4 hide, 5 LOS, 7 optimal location, 8 covered
/// move. Kind 6 and kinds above 8 print "PATHFINDING: Unknown pathing request type %i"
/// (`005b5e40`, overridable) and return null; so does a failed allocation.
pub fn create_pathing_request(e: &mut Engine, kind: u32) -> Ptr {
    match kind {
        0 => new_request(e, 0xb0, |e, b| {
            typed_call!(FAMILY, 0x006e_2420, request_construct(e, b))
        }),
        1 => new_request(e, 0xec, |e, b| e.call(COVER_CONSTRUCT, &args![b]).ptr()),
        2 => new_request(e, 0xb8, |e, b| {
            typed_call!(FAMILY, 0x006e_3f30, close_point_new(e, b.cast())).cast()
        }),
        3 => new_request(e, 0xb4, |e, b| {
            typed_call!(FAMILY, 0x006e_5390, flee_new(e, b.cast())).cast()
        }),
        4 => new_request(e, 0xdc, |e, b| {
            typed_call!(FAMILY, 0x006e_5510, hide_new(e, b.cast())).cast()
        }),
        5 => new_request(e, 0xd8, |e, b| {
            typed_call!(FAMILY, 0x006e_57e0, super::los_request::new(e, b.cast())).cast()
        }),
        7 => new_request(e, 0xc0, |e, b| {
            typed_call!(FAMILY, 0x006e_5d10, opt_new(e, b.cast())).cast()
        }),
        8 => new_request(e, 0x10c, |e, b| {
            typed_call!(
                FAMILY,
                0x006e_4a50,
                super::covered_move::covered_move_new(e, b.cast())
            )
            .cast()
        }),
        // 6 shares the table's default entry.
        _ => {
            e.call(PRINT_ERROR, &args![FORMAT_UNKNOWN_TYPE, kind]);
            Ptr::NULL
        }
    }
}

// Typed from 006e3230
/// `PathingRequest::SaveGame` (Xbox PDB): saves the origin and the destination (their virtual
/// slot 0 with the buffer), the radii, the height, the goal data, the flags, the center and the
/// retry count in the exe's order (`00865e50`), then the number of avoid nodes (`00865f60`; 0
/// without an array) and each avoid node (`006dc890`) (`thiscall(this, buffer)`).
pub fn request_save_game(e: &mut Engine, this: Ptr, buffer: u32) {
    let base = this.addr();
    e.vcall(base + 0xc, 0, &args![buffer]);
    e.vcall(base + 0x34, 0, &args![buffer]);
    for (offset, size) in [
        (0x68u32, 4u32),
        (0x6c, 4),
        (0x70, 4),
        (0x74, 4),
        (0x78, 4),
        (0x88, 4),
        (0x8c, 4),
        (0x99, 1),
        (0x98, 1),
        (0x9a, 1),
        (0x9b, 1),
        (0x9c, 1),
        (0x9d, 1),
        (0x9f, 1),
        (0x90, 4),
        (0xa0, 1),
        (0xa1, 1),
        (0x7c, 0xc),
        (0xa2, 1),
        (0xa3, 1),
        (0xa4, 1),
        (0xa8, 4),
        (0x9e, 1),
        (0xac, 1),
    ] {
        e.call(SAVE_BYTES, &args![buffer, base + offset, size, 0u32]);
    }
    let count = if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x94)) != 0 {
        let array = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x94));
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
    } else {
        0
    };
    e.call(SAVE_VARIABLE_SIZED_VALUE, &args![buffer, count]);
    let mut index = 0u32;
    while index < count {
        let array = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x94));
        let node = typed_call!(
            FAMILY,
            0x006a_1400,
            super::pov_search::element_24_forward(e, Ptr::new(array), index)
        );
        e.call(AVOID_NODE_SAVE, &args![node, buffer]);
        index = index.wrapping_add(1);
    }
}

// Typed from 006e34f0
/// `PathingRequest::LoadGame` (Xbox PDB): the origin and the destination (their vtable slot +4),
/// then the fields [`request_save_game`] saves, those added later only from the buffer version
/// (its vtable slot 0, a byte) on: `0xD` +0x9F; `0xF` the initial heading, +0xA0, +0xA1; `0x12`
/// the center, +0xA2 to +0xA4 and the retry count; `0x14` +0x9E; `0x15` +0xAC. A non-zero avoid-node
/// count makes a new array (0x18 bytes, `006e3850`, null when the allocation fails) for the
/// pointer (`006dadb0`), sizes it (`006e3ad0`, shrinking) and loads each node (`006dc910`)
/// (`thiscall(this, buffer)`).
pub fn request_load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    let base = this.addr();
    e.vcall(base + 0xc, 4, &args![buffer]);
    e.vcall(base + 0x34, 4, &args![buffer]);
    let load = |e: &mut Engine, offset: u32, size: u32| {
        e.call(LOAD_BYTES, &args![buffer, base + offset, size]);
    };
    for (offset, size) in [
        (0x68u32, 4u32),
        (0x6c, 4),
        (0x70, 4),
        (0x74, 4),
        (0x78, 4),
        (0x88, 4),
        (0x8c, 4),
        (0x99, 1),
        (0x98, 1),
        (0x9a, 1),
        (0x9b, 1),
        (0x9c, 1),
        (0x9d, 1),
    ] {
        load(e, offset, size);
    }
    let version = |e: &mut Engine| e.vcall(buffer, BUFFER_VERSION_SLOT, &[]).u8();
    if version(e) >= 0xd {
        load(e, 0x9f, 1);
    }
    if version(e) >= 0xf {
        load(e, 0x90, 4);
        load(e, 0xa0, 1);
        load(e, 0xa1, 1);
    }
    if version(e) >= 0x12 {
        load(e, 0x7c, 0xc);
        load(e, 0xa2, 1);
        load(e, 0xa3, 1);
        load(e, 0xa4, 1);
        load(e, 0xa8, 4);
    }
    if version(e) >= 0x14 {
        load(e, 0x9e, 1);
    }
    if version(e) >= 0x15 {
        load(e, 0xac, 1);
    }
    let count = e.call(LOAD_VARIABLE_SIZED_VALUE, &args![buffer]).u32();
    if count != 0 {
        let block = Ptr::<()>::new(typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x18u32)
        ));
        let array = if !block.is_null() {
            typed_call!(FAMILY, 0x006e_3850, avoid_array_derived_new(e, block))
        } else {
            Ptr::NULL
        };
        e.call(AVOID_POINTER_ASSIGN, &args![base + 0x94, array]);
        let array = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x94));
        typed_call!(
            FAMILY,
            0x006e_3ad0,
            avoid_array_set_size(e, Ptr::new(array), count, 1)
        );
        let mut index = 0u32;
        while index < count {
            let array = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x94));
            let node = typed_call!(
                FAMILY,
                0x006a_1400,
                super::pov_search::element_24_forward(e, Ptr::new(array), index)
            );
            e.call(AVOID_NODE_LOAD, &args![node, buffer]);
            index = index.wrapping_add(1);
        }
    }
}

// Typed from 006e38d0
/// `PathingRequest::InitLoadGame` (Xbox PDB): for a save older than version `0xE` (the buffer's
/// vtable slot 0), `bWaitIfPlayerWaits` (+0x9F) is cleared, then set when the buffer's actor (slot
/// +0xC) has a current package (`MobileObject::GetCurrentPackage`) of type 8 (`009611e0`) whose
/// target for the actor (`006780e0` with 0) is the word at `011dea3c` (`thiscall(this, buffer)`).
pub fn init_load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    if e.vcall(buffer, BUFFER_VERSION_SLOT, &[]).u8() >= 0xe {
        return;
    }
    e.mem.set_u8(this.addr() + 0x9f, 0);
    let actor = e.vcall(buffer, BUFFER_ACTOR_SLOT, &[]).u32();
    if actor == 0 {
        return;
    }
    let package = e.call(GET_CURRENT_PACKAGE, &args![actor]).u32();
    if package == 0 {
        return;
    }
    if e.call(PACKAGE_TYPE, &args![package]).u32() != 8 {
        return;
    }
    let target = e.call(PACKAGE_TARGET, &args![package, actor, 0u32]).u32();
    if target == e.global::<u32>(PLAYER_GLOBAL) {
        e.mem.set_u8(this.addr() + 0x9f, 1);
    }
}

// Typed from 006e3850
/// Constructor of the class derived from the avoid-node array (no name in the engine map): the
/// base constructor (`006e3960`), then the derived class's two vtables (+0 and +0x10)
/// (`thiscall(this) -> this`).
pub fn avoid_array_derived_new(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x006e_3960, avoid_array_new(e, this));
    e.mem.set_u32(this.addr(), AVOID_ARRAY_DERIVED_VTABLE);
    e.mem
        .set_u32(this.addr() + 0x10, AVOID_ARRAY_DERIVED_SECOND_VTABLE);
    this
}

// Typed from 006e3880
/// Scalar deleting destructor of the derived avoid-node array: the destructor (`006e38b0`), then
/// the 0x18-byte free (`00aa1460`) when `flags & 1` (`thiscall(this, flags) -> this`).
pub fn avoid_array_derived_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006e_38b0, avoid_array_derived_dtor(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), 0x18u32)
        );
    }
    this
}

// Typed from 006e38b0
/// The derived avoid-node array's destructor: the base destructor body (`006e39d0`)
/// (`thiscall(this)`).
pub fn avoid_array_derived_dtor(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x006e_39d0, avoid_array_dtor(e, this));
}

// Typed from 006e3960
/// The avoid-node array constructor (no name in the engine map): the
/// `BSSimpleArray<PathingAvoidNode,1024>` part (`006e3a80`), the `NiRefObject` part at +0x10
/// (`004968b0`) and the class's two vtables (`thiscall(this) -> this`).
pub fn avoid_array_new(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x006e_3a80, avoid_array_base_new(e, this));
    e.call(REF_OBJECT_CONSTRUCT, &args![this.addr() + 0x10]);
    e.mem.set_u32(this.addr(), AVOID_ARRAY_VTABLE);
    e.mem.set_u32(this.addr() + 0x10, AVOID_ARRAY_SECOND_VTABLE);
    this
}

// Typed from 006e39d0
/// The avoid-node array destructor body: the class's vtables, the array's release (`008454f0`
/// with 1), the `NiRefObject` part at +0x10 (`00496910`) and the `BSSimpleArray` destructor
/// (`006e3ab0`) (`thiscall(this)`).
pub fn avoid_array_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), AVOID_ARRAY_VTABLE);
    e.mem.set_u32(this.addr() + 0x10, AVOID_ARRAY_SECOND_VTABLE);
    e.call(ARRAY_RELEASE, &args![this, 1u32]);
    e.call(REF_OBJECT_DESTRUCT, &args![this.addr() + 0x10]);
    typed_call!(FAMILY, 0x006e_3ab0, avoid_array_base_dtor(e, this));
}

// Typed from 006e3a50
/// Scalar deleting destructor (no Xbox name in the engine map): the destructor body at `006e39d0`,
/// then the sized `operator delete` of the 0x18-byte object when `flags & 1`
/// (`thiscall(this, flags) -> this`).
pub fn scalar_delete_3a50(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006e_39d0, avoid_array_dtor(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), 0x18u32)
        );
    }
    this
}

// Typed from 006e3a80
/// The `BSSimpleArray<PathingAvoidNode,1024>` constructor: its vtable, then the empty
/// initialisation (`006e3de0(0, 0)`) (`thiscall(this) -> this`).
pub fn avoid_array_base_new(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), AVOID_NODE_ARRAY_VTABLE);
    typed_call!(FAMILY, 0x006e_3de0, avoid_array_init(e, this, 0, 0));
    this
}

// Typed from 006e3ab0
/// Destructor of the `BSSimpleArray` instance with RTTI name
/// `.?AV?$BSSimpleArray@VPathingAvoidNode@@$0EAA@@` (`thiscall`): stores the instance's vtable at
/// `this`, then calls `008454f0(this, 1)`.
pub fn avoid_array_base_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), AVOID_NODE_ARRAY_VTABLE);
    e.call(ARRAY_RELEASE, &args![this, 1u32]);
}

// Typed from 006e3ad0
/// `BSSimpleArray<PathingAvoidNode,1024>::SetSize` (by its body; 0x24-byte elements): size 0
/// releases the buffer (`008454f0` with `shrink`). Growing past the reserved size allocates
/// (vtable slot +4) when nothing is reserved, else reallocates (`006e3d30` keeping the old size),
/// then constructs the new elements (`006e3c90`). Shrinking destroys the elements past `size`
/// (`0072ba80`) and, with `shrink` and `size` at most a quarter of the reserved size, reallocates
/// to `size`. Growing within the reservation constructs the new elements
/// (`thiscall(this, size, shrink)`).
pub fn avoid_array_set_size(e: &mut Engine, this: Ptr, size: u32, shrink: u8) {
    let base = this.addr();
    if size == 0 {
        e.call(ARRAY_RELEASE, &args![this, u32::from(shrink)]);
        return;
    }
    let element =
        |e: &Engine, index: u32| index.wrapping_mul(0x24).wrapping_add(e.mem.u32(base + 4));
    if size > e.mem.u32(base + 0xc) {
        if e.mem.u32(base + 0xc) == 0 {
            let buffer = e.vcall(base, 4, &args![size]).u32();
            e.mem.set_u32(base + 4, buffer);
            e.mem.set_u32(base + 0xc, size);
        } else {
            let used = e.mem.u32(base + 8);
            e.call(AVOID_NODES_REALLOCATE, &args![this, size, used]);
            e.mem.set_u32(base + 0xc, size);
        }
        let used = e.mem.u32(base + 8);
        let at = element(e, used);
        e.call(
            AVOID_NODES_CONSTRUCT,
            &args![this, at, size.wrapping_sub(used)],
        );
        e.mem.set_u32(base + 8, size);
    } else if size < e.mem.u32(base + 8) {
        let used = e.mem.u32(base + 8);
        let at = element(e, size);
        e.call(
            AVOID_NODES_DESTROY,
            &args![this, at, used.wrapping_sub(size)],
        );
        e.mem.set_u32(base + 8, size);
        if shrink != 0 && size <= e.mem.u32(base + 0xc) >> 2 {
            e.call(AVOID_NODES_REALLOCATE, &args![this, size, size]);
            e.mem.set_u32(base + 0xc, size);
        }
    } else {
        let used = e.mem.u32(base + 8);
        let at = element(e, used);
        e.call(
            AVOID_NODES_CONSTRUCT,
            &args![this, at, size.wrapping_sub(used)],
        );
        e.mem.set_u32(base + 8, size);
    }
}

// Typed from 006e3c10
/// `BSSimpleArray<PathingAvoidNode,1024>::_Allocate` (Xbox PDB): a block of `count` 0x24-byte
/// nodes (`00401000`). `this` is not read (`thiscall(this, count) -> block`).
pub fn avoid_array_allocate(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    e.call(ALLOCATE, &args![count.wrapping_mul(0x24)]).u32()
}

// Typed from 006e3c40
/// `BSSimpleArray<PathingAvoidNode,1024>::_Reallocate` (Xbox PDB): the block reallocated
/// (`0042f5d0`) to `count` 0x24-byte nodes; returns that call's result. `this` is not read
/// (`thiscall(this, block, count) -> block`).
pub fn avoid_array_reallocate(e: &mut Engine, _this: Ptr, block: u32, count: u32) -> u32 {
    e.call(REALLOCATE, &args![block, count.wrapping_mul(0x24)])
        .u32()
}

// Typed from 006e3c60
/// `BSSimpleArray<PathingAvoidNode,1024>::_scalar_deleting_destructor_` (Xbox PDB): the
/// destructor (`006e3ab0`), then `operator delete` (`00401030`) when bit 0 of `flags` is set
/// (`thiscall(this, flags) -> this`).
pub fn avoid_array_base_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006e_3ab0, avoid_array_base_dtor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006e3de0
/// The array's initialisation (no name in the engine map; `RET 8`): clears the buffer, the size
/// and the reserved size; `size` is raised to `used` (unsigned); with a non-zero size the buffer
/// is the array's slot +4 (allocate) and the reserved size is `size`; with a non-zero `used` that
/// many nodes are constructed (`006e3c90`) and the size is `used`
/// (`thiscall(this, size, used)`).
pub fn avoid_array_init(e: &mut Engine, this: Ptr, size: u32, used: u32) {
    let base = this.addr();
    e.mem.set_u32(base + 4, 0);
    e.mem.set_u32(base + 8, 0);
    e.mem.set_u32(base + 0xc, 0);
    let size = size.max(used);
    if size != 0 {
        let buffer = e.vcall(base, 4, &args![size]).u32();
        e.mem.set_u32(base + 4, buffer);
        e.mem.set_u32(base + 0xc, size);
    }
    if used != 0 {
        let buffer = e.mem.u32(base + 4);
        e.call(AVOID_NODES_CONSTRUCT, &args![this, buffer, used]);
        e.mem.set_u32(base + 8, used);
    }
}
