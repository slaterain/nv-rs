//! The array entries and destructors of `pathfind`: the 0xC-byte triangle-fan entry
//! assignment, the scalar deleting destructors of the triangle-fan, float and crossed-triangle
//! arrays, the path-point comparison `qsort` uses, `Pathing::Init`, the `ParentSpaceNode` array
//! add and the request origin assignment.
//!
//! `006d0870` reads and multiplies floats: it runs on the main thread and the AI threads (the
//! family's `Threads::Both`), so its one product is the x87's, rounded by the running thread's
//! control word from the exact value ([`x87_mul`]), then stored as a float ([`x87_store32`]).

use super::layout::SimpleArray;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_mul, x87_store32};
use engine_core::{args, Engine};

/// Addresses this module calls or reads.
const ARRAY_ADD_SLOT: u32 = 0x0097_8bc0;
const ARRAY_CONSTRUCT_ELEMENTS: u32 = 0x0049_f8f0;
const SETTING_FLOAT_ADDRESS: u32 = 0x0040_3e20;
const ANGLE_FUNCTION: u32 = 0x005b_9e80;
const LOCATION_ASSIGN: u32 = 0x006d_cce0;
const TRIANGLE_REFERENCE_ASSIGN: u32 = 0x0069_a690;
const FLOAT_SIMPLE_ARRAY_DESTRUCT: u32 = 0x006d_b720;
const KEY_ARRAY_DESTRUCT: u32 = 0x006d_b740;
const CROSSED_TRIANGLE_SCRAP_ARRAY_BASE_DESTRUCT: u32 = 0x006d_b930;
const TRI_FAN_ARRAY_DESTRUCT: u32 = 0x006d_b4d0;
const CROSSED_TRIANGLE_SCRAP_ARRAY_DESTRUCT: u32 = 0x006d_b950;
const MEMORY_FREE: u32 = 0x0040_1030;

/// The degrees-to-radians factor at `01023128`.
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
/// The three angle settings and the globals their converted values go to.
const SETTING_ANGLES: [(u32, u32); 3] = [
    (0x011f_2ba8, 0x011a_5cf4),
    (0x011f_2af8, 0x011a_5cf8),
    (0x011f_2b04, 0x011a_5cfc),
];
/// The open height band's bounds, -64.0 and 180.0.
const HEIGHT_BAND_MINIMUM: u32 = 0x0106_b9f0;
const HEIGHT_BAND_MAXIMUM: u32 = 0x0104_ed58;

// Typed from 0049f210
/// `BSSimpleArray<ParentSpaceNode,1024>::Add` (Xbox PDB): reserves a new slot (`00978bc0` bumps
/// the size and returns the old size), constructs the 12-byte element in it (`0049f8f0`), copies
/// `item` over it and returns the index. The buffer is read again after the construction because
/// it can have been reallocated.
pub fn parent_space_node_add(e: &mut Engine, this: Ptr<SimpleArray>, item: Ptr) -> i32 {
    let index = e.call(ARRAY_ADD_SLOT, &args![this]).u32();
    let buffer = e.get(this, SimpleArray::data);
    let slot = index.wrapping_mul(12).wrapping_add(buffer);
    e.call(ARRAY_CONSTRUCT_ELEMENTS, &args![this, slot, 1u32]);
    let buffer = e.get(this, SimpleArray::data);
    let destination = buffer.wrapping_add(index.wrapping_mul(12));
    for i in 0..3 {
        let word = e.mem.u32(item.addr() + 4 * i);
        e.mem.set_u32(destination + 4 * i, word);
    }
    index as i32
}

// Typed from 006d0870
/// `Pathing::Init` (Xbox PDB): converts three angle settings from degrees to radians, applies the
/// angle function (`005b9e80`) to each and stores the results in three globals. Always returns
/// true.
pub fn pathing_init(e: &mut Engine) -> bool {
    let degrees_to_radians = e.global::<f64>(DEGREES_TO_RADIANS);
    for (setting, destination) in SETTING_ANGLES {
        let value_address = e.call(SETTING_FLOAT_ADDRESS, &args![setting]).u32();
        let degrees = e.mem.u32(value_address);
        let radians = x87_store32(x87_mul(x87_load32(degrees), degrees_to_radians));
        let result = e.call(ANGLE_FUNCTION, &args![radians]).f32();
        e.set_global(destination, result);
    }
    true
}

// Typed from 006d3ac0
/// Assigns `location` to the request's `Origin` (+0x0C).
pub fn set_origin(e: &mut Engine, this: Ptr, location: Ptr) {
    e.call(LOCATION_ASSIGN, &args![this.addr() + 0xc, location]);
}

// Typed from 006d4020
/// Comparison function `006d4120` gives `qsort` for its 0x20-byte candidates (cdecl, two element
/// pointers). A candidate is in the height band when its float at +0x1c is above -64.0 and below
/// 180.0 (exclusive; NaN is outside). Candidates in the band come first (-1 when only `first` is in
/// it, 1 when only `second` is); otherwise the smaller float at +0x18 comes first.
pub fn compare_path_points(e: &mut Engine, first: Ptr, second: Ptr) -> i32 {
    let minimum = e.global::<f64>(HEIGHT_BAND_MINIMUM);
    let maximum = e.global::<f64>(HEIGHT_BAND_MAXIMUM);
    let first_height = f64::from(e.mem.f32(first.addr() + 0x1c));
    let second_height = f64::from(e.mem.f32(second.addr() + 0x1c));
    let first_in_band = first_height > minimum && first_height < maximum;
    let second_in_band = second_height > minimum && second_height < maximum;
    if first_in_band && !second_in_band {
        return -1;
    }
    if !first_in_band && second_in_band {
        return 1;
    }
    let first_distance = e.mem.f32(first.addr() + 0x18);
    let second_distance = e.mem.f32(second.addr() + 0x18);
    if second_distance > first_distance {
        -1
    } else if second_distance < first_distance {
        1
    } else {
        0
    }
}

// Typed from 006dbbb0
/// Assignment of the 0xC-byte triangle fan entry: the navmesh and triangle copy (`0069a690`, a
/// triangle reference) and the three bytes at +8. Returns `this`.
pub fn assign_tri_fan(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    e.call(TRIANGLE_REFERENCE_ASSIGN, &args![this, other]);
    for i in 0..3 {
        let byte = e.mem.u8(other.addr() + 8 + i);
        e.mem.set_u8(this.addr() + 8 + i, byte);
    }
    this
}

// Typed from 006dbb80
/// `BSSimpleArray<NavmeshTriFan_1024>::_scalar_deleting_destructor_` (Xbox PDB): runs the
/// destructor `006db4d0` and, when bit 0 of `flags` is set, frees the object. Returns `this`.
pub fn tri_fan_array_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(TRI_FAN_ARRAY_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![this]);
    }
    this
}

// Typed from 006dbc00
/// `BSSimpleArray<float_1024>::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor
/// `006db720` and, when bit 0 of `flags` is set, frees the object. Returns `this`.
pub fn float_simple_array_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(FLOAT_SIMPLE_ARRAY_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![this]);
    }
    this
}

// Typed from 006dbc30
/// `BSScrapArray<float_1024>::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor
/// `006db740` and, when bit 0 of `flags` is set, frees the object. Returns `this`.
pub fn float_scrap_array_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(KEY_ARRAY_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![this]);
    }
    this
}

// Typed from 006dbc60
/// `BSSimpleArray<CrossedTriangle_1024>::_scalar_deleting_destructor_` (Xbox PDB): runs the
/// destructor `006db930` and, when bit 0 of `flags` is set, frees the object. Returns `this`.
pub fn crossed_triangle_array_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(CROSSED_TRIANGLE_SCRAP_ARRAY_BASE_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![this]);
    }
    this
}

// Typed from 006dbc90
/// `BSScrapArray<CrossedTriangle_1024>::_scalar_deleting_destructor_` (Xbox PDB): runs the
/// destructor `006db950` and, when bit 0 of `flags` is set, frees the object. Returns `this`.
pub fn crossed_triangle_scrap_array_scalar_deleting_dtor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.call(CROSSED_TRIANGLE_SCRAP_ARRAY_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![this]);
    }
    this
}
