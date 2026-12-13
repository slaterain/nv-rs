use super::layouts::{HkgpConvexHull, HkgpConvexHullImpl};
use super::{add_lanes, load_vec, mul, splat, store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
const BUILD_CONFIG_DEFAULT_FLOAT: u32 = 0x0106_ea1c;
fn copy_through_x87(e: &mut Engine, to: u32, from: u32) {
    let bits = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}
const SECOND_CONFIG_DEFAULT_FLOAT: u32 = 0x0104_da4c;
fn grid_position(e: &Engine, implementation: u32, vertex: u32) -> Vec4 {
    let coordinates = [
        e.mem.i32(vertex + 0x20) as f32,
        e.mem.i32(vertex + 0x24) as f32,
        e.mem.i32(vertex + 0x28) as f32,
        e.mem.f32(ZERO_F32),
    ];
    let scale = load_vec(e, implementation + 0x110);
    let offset = load_vec(e, implementation + 0xf0);
    add_lanes(mul(coordinates, scale), offset)
}

const ZERO_F32: u32 = 0x0101_1d78;

fn guard_indices(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
    break_address: u32,
) -> Ptr<HkgpConvexHullImpl> {
    let implementation = e.get(this, HkgpConvexHull::implementation);
    assert_indices(e, implementation, break_address);
    e.get(this, HkgpConvexHull::implementation)
}
fn assert_indices(e: &mut Engine, implementation: Ptr<HkgpConvexHullImpl>, break_address: u32) {
    if !e.get(implementation, HkgpConvexHullImpl::indices_valid) {
        report_with_number(
            e,
            MESSAGE_NO_INDEX,
            implementation.addr() + 0x1b0,
            0x79f9_d886,
            0x148,
            break_address,
        );
    }
}
const MESSAGE_NO_INDEX: u32 = 0x010d_3574;
fn report_with_number(
    e: &mut Engine,
    message: u32,
    number_address: u32,
    id: u32,
    line: u32,
    break_address: u32,
) {
    e.with_stack(0x20, |e, builder| {
        e.with_stack(0x200, |e, buffer| {
            let (builder, buffer) = (builder.addr(), buffer.addr());
            typed_call!(FAMILY,0x00cb_1600, crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(e, Ptr::new(builder), buffer, 0x200u32));
            let number = e.mem.u32(number_address);
            let text = e.call(REPORT_BUILDER_TEXT, &args![builder, message]).u32();
            let text = e.call(REPORT_BUILDER_NUMBER, &args![text, number]).u32();
            e.call(REPORT_BUILDER_TEXT, &args![text, REPORT_CLOSE]);
            let sink = e.global::<u32>(REPORT_SINK);
            let answer = e
                .vcall(sink, 0xc, &args![3u32, id, buffer, REPORT_FILE, line])
                .u32();
            if answer != 0 {
                panic!("INT3 at {break_address:08x} (assertion break)");
            }
            typed_call!(FAMILY,0x00cc_00e0, crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(e, Ptr::new(builder)));
        });
    });
}
const REPORT_BUILDER_NUMBER: u32 = 0x00cc_02d0;
const REPORT_BUILDER_TEXT: u32 = 0x00cc_01c0;
const REPORT_CLOSE: u32 = 0x0103_d078;
const REPORT_FILE: u32 = 0x010d_3540;
const REPORT_SINK: u32 = 0x0126_8360;
fn guard_mass_properties(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
    break_address: u32,
) -> Ptr<HkgpConvexHullImpl> {
    let implementation = e.get(this, HkgpConvexHull::implementation);
    if !e.get(implementation, HkgpConvexHullImpl::mass_properties_valid) {
        report_with_number(
            e,
            MESSAGE_NO_MASS_PROPERTIES,
            implementation.addr() + 0x1b0,
            0x79f9_d887,
            0x14e,
            break_address,
        );
    }
    e.get(this, HkgpConvexHull::implementation)
}
const MESSAGE_NO_MASS_PROPERTIES: u32 = 0x010d_358c;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn array_append(e: &mut Engine, array: u32, count: i32, element_size: u32) -> i32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let size = e.mem.i32(array + 4);
    let needed = count.wrapping_add(size);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < needed {
        let doubled = capacity.wrapping_add(capacity);
        let target = if needed >= doubled { needed } else { doubled };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                target,
                element_size as i32
            )
        );
    }
    let size_now = e.mem.i32(array + 4);
    e.mem.set_i32(array + 4, size_now.wrapping_add(count));
    size
}
const SUPPORT_QUERY: u32 = 0x00de_a810;
fn build_support_if_missing(e: &mut Engine, implementation: u32) {
    if e.mem.u32(implementation + 0x64) != 0 {
        return;
    }
    let count = e.mem.i32(implementation + 0x28);
    e.with_stack(0x10, |e, array| {
        let array = array.addr();
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        let old_size = array_append(e, array, count, 0x10);
        let data = e.mem.u32(array);
        let mut destination = (old_size as u32).wrapping_shl(4).wrapping_add(data);
        let mut node = e.mem.u32(implementation + 0x24);
        while node != 0 {
            copy_vec(e, node + 0x10, destination);
            destination = destination.wrapping_add(0x10);
            node = e.mem.u32(node);
        }
        e.call(SUPPORT_BUILD, &args![array, implementation + 0x60]);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(array);
            e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) << 4]);
        }
    });
}
const SUPPORT_BUILD: u32 = 0x00de_dcf0;
const FLOAT_MAX_DOUBLE: u32 = 0x0104_e138;
const ZERO_VECTOR_GLOBAL: u32 = 0x0126_7e30;
fn fld(value: f32) -> f64 {
    f64::from(x87_quiet(value))
}

// Typed from 00d74d40
pub fn hkgp_convex_hull_build_config_build_config(e: &mut Engine, this: Ptr) -> Ptr {
    let at = this.addr();
    copy_through_x87(e, at + 4, BUILD_CONFIG_DEFAULT_FLOAT);
    e.mem.set_u8(at, 0);
    e.mem.set_u8(at + 8, 0);
    e.mem.set_u8(at + 9, 1);
    e.mem.set_u8(at + 0xa, 0);
    e.mem.set_u8(at + 0xb, 1);
    e.mem.set_u8(at + 0xc, 0);
    e.mem.set_u8(at + 0xd, 0);
    this
}

// Typed from 00d74d90
pub fn sets_a_flag_and_a_float(e: &mut Engine, this: Ptr) -> Ptr {
    let at = this.addr();
    copy_through_x87(e, at + 4, SECOND_CONFIG_DEFAULT_FLOAT);
    e.mem.set_u32(at, 1);
    this
}

// Typed from 00d74dd0
pub fn deletes_the_owned_object_when_there_is_one(e: &mut Engine, this: Ptr<HkgpConvexHull>) {
    let owned = e.get(this, HkgpConvexHull::owned_object);
    if !owned.is_null() {
        e.vcall(owned.addr(), 0, &args![1u32]);
    }
    e.set(this, HkgpConvexHull::owned_object, Ptr::NULL);
}

// Typed from 00d74e00
pub fn simple_hull_getters_read_their_implementation_fields(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
) -> Ptr<HkgpConvexHullImpl> {
    e.get(this, HkgpConvexHull::implementation)
}

// Typed from 00d74e10
pub fn hkgp_convex_hull_get_dimensions(e: &mut Engine, this: Ptr<HkgpConvexHull>) -> i32 {
    let implementation = e.get(this, HkgpConvexHull::implementation);
    e.get(implementation, HkgpConvexHullImpl::dimensions)
}

// Typed from 00d74e50
pub fn copies_four_words(e: &mut Engine, this: Ptr<HkgpConvexHull>, out: Ptr) -> Ptr {
    let implementation = e.get(this, HkgpConvexHull::implementation).addr();
    for word in 0..4 {
        let value = e.mem.u32(implementation + 0xe0 + 4 * word);
        e.mem.set_u32(out.addr() + 4 * word, value);
    }
    out
}

// Typed from 00d74e80
pub fn maps_grid_coordinates_to_a_position(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
    out: Ptr,
    vertex: Ptr,
) -> Ptr {
    let implementation = e.get(this, HkgpConvexHull::implementation).addr();
    let position = grid_position(e, implementation, vertex.addr());
    store_vec(e, out.addr(), position);
    out
}

// Typed from 00d74ed0
pub fn is_the_position_inside_a_node(_e: &mut Engine, vertex: Ptr) -> Ptr {
    Ptr::new(vertex.addr().wrapping_add(0x10))
}

// Typed from 00d74f10
pub fn plane_accessors_report_missing_indices(e: &mut Engine, this: Ptr<HkgpConvexHull>) -> i32 {
    let implementation = guard_indices(e, this, 0x00d7_4f88);
    e.get(implementation, HkgpConvexHullImpl::plane_count)
}

// Typed from 00d74fb0
pub fn plane_accessors_report_missing_indices_ov2(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
    index: i32,
) -> u32 {
    let implementation = guard_indices(e, this, 0x00d7_5028);
    let planes = e.get(implementation, HkgpConvexHullImpl::planes).addr();
    (index as u32).wrapping_mul(0x10).wrapping_add(planes)
}

// Typed from 00d75050
pub fn simple_hull_getters_read_their_implementation_fields_ov2(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
) -> i32 {
    let implementation = e.get(this, HkgpConvexHull::implementation);
    e.get(implementation, HkgpConvexHullImpl::vertex_count)
}

// Typed from 00d75060
pub fn simple_hull_getters_read_their_implementation_fields_ov3(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
) -> Ptr {
    let implementation = e.get(this, HkgpConvexHull::implementation);
    e.get(implementation, HkgpConvexHullImpl::vertex_list)
}

// Typed from 00d75120
pub fn node_accessors_read_their_words(e: &mut Engine, node: Ptr) -> u32 {
    e.mem.u32(node.addr())
}

// Typed from 00d75130
pub fn simple_hull_getters_read_their_implementation_fields_ov4(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
) -> u32 {
    let implementation = e.get(this, HkgpConvexHull::implementation);
    e.mem.u32(implementation.addr() + 0x40)
}

// Typed from 00d75140
pub fn simple_hull_getters_read_their_implementation_fields_ov5(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
) -> u32 {
    let implementation = e.get(this, HkgpConvexHull::implementation);
    e.mem.u32(implementation.addr() + 0x3c)
}

// Typed from 00d75200
pub fn node_accessors_read_their_words_ov2(e: &mut Engine, node: Ptr) -> u32 {
    e.mem.u32(node.addr())
}

// Typed from 00d752c0
pub fn node_accessors_read_their_words_ov3(e: &mut Engine, node: Ptr, index: u32) -> u32 {
    e.mem.u32(
        node.addr()
            .wrapping_add(8)
            .wrapping_add(index.wrapping_mul(4)),
    )
}

// Typed from 00d752e0
pub fn hkgp_convex_hull_get_volume(e: &mut Engine, this: Ptr<HkgpConvexHull>) -> f32 {
    let implementation = guard_mass_properties(e, this, 0x00d7_5358);
    x87_quiet(e.mem.f32(implementation.addr() + 0x1a0))
}

// Typed from 00d75390
pub fn hkgp_convex_hull_get_surface_area(e: &mut Engine, this: Ptr<HkgpConvexHull>) -> f32 {
    let implementation = guard_mass_properties(e, this, 0x00d7_5408);
    x87_quiet(e.mem.f32(implementation.addr() + 0x1a4))
}

// Typed from 00d75490
pub fn copies_the_mass_property_block(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
    matrix: Ptr,
    vector: Ptr,
) {
    guard_mass_properties(e, this, 0x00d7_550e);
    let implementation = e.get(this, HkgpConvexHull::implementation).addr();
    for row in 0..4 {
        copy_vec(
            e,
            implementation + 0x120 + 0x10 * row,
            matrix.addr() + 0x10 * row,
        );
    }
    let implementation = e.get(this, HkgpConvexHull::implementation).addr();
    copy_vec(e, implementation + 0x160, vector.addr());
}

// Typed from 00d76120
pub fn hkgp_convex_hull_fetch_positions(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
    mode: u32,
    array: Ptr,
) {
    let implementation = e.get(this, HkgpConvexHull::implementation).addr();
    let count = e.mem.i32(implementation + 0x28);
    let old_size = array_append(e, array.addr(), count, 0x10);
    let data = e.mem.u32(array.addr());
    let mut destination = (old_size as u32).wrapping_shl(4).wrapping_add(data);
    let mut node = e.mem.u32(implementation + 0x24);
    while node != 0 {
        if mode == 0 {
            copy_vec(e, node + 0x10, destination);
        } else {
            let position = grid_position(e, implementation, node);
            store_vec(e, destination, position);
        }
        destination = destination.wrapping_add(0x10);
        node = e.mem.u32(node);
    }
}

// Typed from 00d76320
pub fn builds_the_support_structure_once(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
    input: Ptr,
    out: Ptr,
) {
    let implementation = e.get(this, HkgpConvexHull::implementation).addr();
    build_support_if_missing(e, implementation);
    e.call(SUPPORT_QUERY, &args![implementation + 0x60, input, out]);
}

// Typed from 00d7a180
pub fn averages_the_vertex_positions_once(e: &mut Engine, this: Ptr<HkgpConvexHullImpl>) -> Ptr {
    let at = this.addr();
    let centre = at + 0x70;
    let marker: f64 = e.global(FLOAT_MAX_DOUBLE);
    if fld(e.mem.f32(at + 0x7c)) == marker {
        copy_vec(e, ZERO_VECTOR_GLOBAL, centre);
        let mut node = e.mem.u32(at + 0x24);
        while node != 0 {
            let sum = add_lanes(load_vec(e, node + 0x10), load_vec(e, centre));
            store_vec(e, centre, sum);
            node = e.mem.u32(node);
        }
        let count = e.mem.i32(at + 0x28);
        if count != 0 {
            let inverse = crate::native::to_float(1.0 / f64::from(count));
            let scaled = mul(splat(inverse), load_vec(e, centre));
            store_vec(e, centre, scaled);
        }
        e.mem.set_u32(centre + 0xc, 0);
    }
    Ptr::new(centre)
}
