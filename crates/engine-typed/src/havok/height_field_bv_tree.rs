//! `bhkTriSampledHeightFieldBvTreeShape`: the destructor, member/cinfo copies, stream functions,
//! clone and cinfo creation/free, the init of its three Havok objects, the viewer strings, and
//! `hkBSHeightFieldShape::collideSpheres`, the height field's sphere collision.
//! A `bhkTriSampledHeightFieldBvTreeShape` is a `bhkBvTreeShape` and a `bhkShape` (0x14
//! bytes): its Havok shape at `+8`, its construction info at `+0xC`.
//! Runs on the main and AI threads. `collideSpheres` is SSE lane maths, plus x87 steps for the
//! grid fractions, the plane height and the distance, each rounded to a float at its store.

use super::bshavok::{add_viewer_string, enter_scope, havok_allocate, leave_scope};
use engine_core::ptr::Ptr;
use engine_core::x87::{
    rsqrt_estimate, x87_add, x87_load32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, Engine};

/// The base class's methods (`00ca4xxx`, the `bhkBvTreeShape` family): destructor body
/// (`ECX`), `CopyCinfo` `(cinfo)`, `CopyMembers` `(source, process)`, `LoadBinary`
/// `(stream)`, `SaveBinary` `(stream)` and `GetViewerStrings` `(list)`.
const BASE_DESTRUCT: u32 = 0x00ca_4da0;
const BASE_COPY_CINFO: u32 = 0x00ca_4e10;
const BASE_COPY_MEMBERS: u32 = 0x00ca_4e50;
const BASE_LOAD_BINARY: u32 = 0x00ca_4ec0;
const BASE_SAVE_BINARY: u32 = 0x00ca_4f80;
const BASE_GET_VIEWER_STRINGS: u32 = 0x00ca_5190;
/// `bhkSerializable` methods: `Kill`, the clone lock and unlock.
const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
const CLONE_LOCK: u32 = 0x00c8_76f0;
const CLONE_UNLOCK: u32 = 0x00c8_7700;
/// `00d26450` (`ECX` = the Havok shape's child at `+0x18`): answers the child's description,
/// which `CopyCinfo` reads its values from.
const CHILD_SOURCE: u32 = 0x00d2_6450;
/// The construction info constructor (`00622490`, `ECX` = the block).
const CINFO_CONSTRUCT: u32 = 0x0062_2490;
/// `hkReferencedObject::removeReference` (`00c905b0`).
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
/// `hkMemoryRouter` lookup (`00c85750`): its `+0x10` is the allocator.
const MEMORY_ROUTER: u32 = 0x00c8_5750;
/// `operator new` (`00aa13e0`, cdecl, size).
const OPERATOR_NEW: u32 = 0x00aa_13e0;
/// The base constructor the object constructor starts with (`00c87c30`).
const BASE_CONSTRUCT: u32 = 0x00c8_7c30;
/// The Havok constructors `Init` uses, all with `ECX` = the block: the height field
/// `(source, 2)` (`00d248a0`), the sampled collection `(height field, float)` (`00d26700`)
/// and the bounding-volume tree shape `(collection, flag)` (`00d26b50`).
const HK_HEIGHT_FIELD_CONSTRUCT: u32 = 0x00d2_48a0;
const HK_COLLECTION_CONSTRUCT: u32 = 0x00d2_6700;
const HK_TREE_CONSTRUCT: u32 = 0x00d2_6b50;
/// `00ec62c0`: the truncating float to integer helper, the value passed in `ST0`.
const FLOAT_TO_INT: u32 = 0x00ec_62c0;
/// `NiGetViewerString` (`00a7d330`, cdecl).
const VIEWER_STRING: u32 = 0x00a7_d330;
/// The vtables of the classes the constructor passes through (RTTI-confirmed) and their
/// live-object counts.
const VTABLE_SHAPE: u32 = 0x0103_0bf4;
const VTABLE_BV_TREE_SHAPE: u32 = 0x0104_dbac;
const VTABLE_TRI_SAMPLED_HEIGHT_FIELD: u32 = 0x0104_dac4;
const COUNT_SHAPE: u32 = 0x0126_80f8;
const COUNT_BV_TREE_SHAPE: u32 = 0x0126_82cc;
const COUNT_TRI_SAMPLED_HEIGHT_FIELD: u32 = 0x0126_834c;
/// The `hkBSHeightFieldShape` vtable.
const VTABLE_HK_HEIGHT_FIELD: u32 = 0x010c_853c;
/// The global holding the text `GetViewerStrings` starts with (read as a word).
const CLASS_TEXT: u32 = 0x0126_8350;
/// Constants of `Init` and `collideSpheres`: the float the collection is built with, the
/// double `1.0`, the zero, one and large floats of the default result, the float magic bias
/// (a vector of four) the sample coordinates are packed with, and the `3.0` and `0.5` of the
/// reciprocal square root refinement.
const COLLECTION_FLOAT: u32 = 0x0101_6248;
const ONE_DOUBLE: u32 = 0x0101_2070;
const ZERO: u32 = 0x0101_1d78;
const ONE: u32 = 0x0101_2068;
const LARGE: u32 = 0x0104_da48;
const BIAS: u32 = 0x011b_1bd0;
const THREE: u32 = 0x0101_7718;
const HALF: u32 = 0x0101_6248;

type Vec4 = [u32; 4];

fn increment_count(e: &mut Engine, counter: u32) {
    let value: u32 = e.global(counter);
    e.set_global(counter, value.wrapping_add(1));
}

/// The construction info of `this`: virtual slot `0xB4` fills a flag byte and answers it.
fn cinfo_of(e: &mut Engine, this: Ptr) -> u32 {
    e.with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]))
        .u32()
}

/// Byte-swaps the eight words at `cinfo + 0x10` in place and clears `cinfo + 0x40`.
fn swap_words(e: &mut Engine, cinfo: u32) {
    for offset in (0x10..0x30).step_by(4) {
        let word = e.mem.u32(cinfo + offset);
        e.mem.set_u32(cinfo + offset, word.swap_bytes());
    }
    e.mem.set_u32(cinfo + 0x40, 0);
}

/// The constructor `00cb05d0` has inline: the base constructor, `+0xC` and `+0x10` cleared,
/// then the `bhkShape`, `bhkBvTreeShape` and `bhkTriSampledHeightFieldBvTreeShape` vtables,
/// each with its live-object count raised.
fn construct(e: &mut Engine, block: u32) {
    e.call(BASE_CONSTRUCT, &args![block]);
    e.mem.set_u32(block, VTABLE_SHAPE);
    e.mem.set_u32(block + 0xc, 0);
    e.mem.set_u32(block + 0x10, 0);
    increment_count(e, COUNT_SHAPE);
    e.mem.set_u32(block, VTABLE_BV_TREE_SHAPE);
    increment_count(e, COUNT_BV_TREE_SHAPE);
    e.mem.set_u32(block, VTABLE_TRI_SAMPLED_HEIGHT_FIELD);
    increment_count(e, COUNT_TRI_SAMPLED_HEIGHT_FIELD);
}

/// A value stored to a float slot and loaded back.
fn x87_round32(value: f64) -> f64 {
    x87_load32(x87_store32(value))
}

/// One lane of an SSE arithmetic instruction: a NaN in the destination operand wins
/// (quieted), then a NaN in the source operand, otherwise `op`.
fn sse(dest: u32, source: u32, op: impl Fn(f32, f32) -> f32) -> u32 {
    let quiet = 0x0040_0000;
    if f32::from_bits(dest).is_nan() {
        dest | quiet
    } else if f32::from_bits(source).is_nan() {
        source | quiet
    } else {
        op(f32::from_bits(dest), f32::from_bits(source)).to_bits()
    }
}

fn sse_add(dest: u32, source: u32) -> u32 {
    sse(dest, source, |a, b| a + b)
}

fn sse_sub(dest: u32, source: u32) -> u32 {
    sse(dest, source, |a, b| a - b)
}

fn sse_mul(dest: u32, source: u32) -> u32 {
    sse(dest, source, |a, b| a * b)
}

/// A packed instruction on every lane.
fn lanes(dest: Vec4, source: Vec4, op: fn(u32, u32) -> u32) -> Vec4 {
    [
        op(dest[0], source[0]),
        op(dest[1], source[1]),
        op(dest[2], source[2]),
        op(dest[3], source[3]),
    ]
}

fn read_vec4(e: &Engine, address: u32) -> Vec4 {
    [
        e.mem.u32(address),
        e.mem.u32(address + 4),
        e.mem.u32(address + 8),
        e.mem.u32(address + 12),
    ]
}

fn write_vec4(e: &mut Engine, address: u32, value: Vec4) {
    for (index, lane) in value.into_iter().enumerate() {
        e.mem.set_u32(address + 4 * index as u32, lane);
    }
}

/// The height at the grid point `(x, z)`: virtual slot `0x34`, answering in `ST0`, stored
/// as a float by the caller. Answered as the stored bits.
fn corner(e: &mut Engine, shape: u32, x: i32, z: i32) -> u32 {
    x87_store32(e.vcall(shape, 0x34, &args![x as u32, z as u32]).f64())
}

/// The memory router's allocator (`00c85750`, `+0x10`).
fn allocator(e: &mut Engine) -> u32 {
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    e.mem.u32(router + 0x10)
}

// Typed from 00caff80
/// `bhkTriSampledHeightFieldBvTreeShape::~bhkTriSampledHeightFieldBvTreeShape` (Xbox PDB):
/// sets the class vtable, runs `bhkSerializable::Kill`, decrements the live-object count at
/// `0126834c` and runs the base destructor body (`00ca4da0`).
pub fn destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_TRI_SAMPLED_HEIGHT_FIELD);
    e.call(SERIALIZABLE_KILL, &args![this]);
    let count = e.global::<u32>(COUNT_TRI_SAMPLED_HEIGHT_FIELD);
    e.set_global(COUNT_TRI_SAMPLED_HEIGHT_FIELD, count.wrapping_sub(1));
    e.call(BASE_DESTRUCT, &args![this]);
}

// Typed from 00cafff0
/// `bhkTriSampledHeightFieldBvTreeShape::CopyMembers` (Xbox PDB), `(this, source, process)`:
/// asks for the cinfo (virtual slot `0xB4`, which makes one when there is none; the answer is
/// not used), then runs the base `CopyMembers` (`00ca4e50`) with `(source, process)`.
pub fn copy_members(e: &mut Engine, this: Ptr, source: u32, process: u32) {
    cinfo_of(e, this);
    e.call(BASE_COPY_MEMBERS, &args![this, source, process]);
}

// Typed from 00cb0030
/// `bhkTriSampledHeightFieldBvTreeShape::CopyCinfo` (Xbox PDB): the base `CopyCinfo`
/// (`00ca4e10`), then, when the shape has a Havok shape whose child (`+0x18`) gives a
/// description (`00d26450`): the cinfo's `+0x2C` is that description's `+0x58` plus its
/// `+0x18` and the cinfo's `+0x28` its `+0x18` minus its `+0x58` (through the x87 stack),
/// the 16 bytes at `+0x20` go to the cinfo's `+0x10`, the words at `+0x10` and `+0x14` to the
/// cinfo's `+0x20` and `+0x24`, and the word at `+0x60` to the cinfo's `+0x40`.
pub fn copy_cinfo(e: &mut Engine, this: Ptr, cinfo: u32) {
    e.call(BASE_COPY_CINFO, &args![this, cinfo]);
    let shape = e.mem.u32(this.addr() + 8);
    if shape == 0 {
        return;
    }
    let child = e.mem.u32(shape + 0x18);
    if child == 0 {
        return;
    }
    let source = e.call(CHILD_SOURCE, &args![child]).u32();
    if source == 0 {
        return;
    }
    let upper = x87_load32(e.mem.u32(source + 0x58));
    let lower = x87_load32(e.mem.u32(source + 0x18));
    e.mem
        .set_u32(cinfo + 0x2c, x87_store32(x87_add(upper, lower)));
    let lower = x87_load32(e.mem.u32(source + 0x18));
    let upper = x87_load32(e.mem.u32(source + 0x58));
    e.mem
        .set_u32(cinfo + 0x28, x87_store32(x87_sub(lower, upper)));
    let row = e.mem.bytes(source + 0x20, 16);
    e.mem.write(cinfo + 0x10, &row);
    let word = e.mem.u32(source + 0x10);
    e.mem.set_u32(cinfo + 0x20, word);
    let word = e.mem.u32(source + 0x14);
    e.mem.set_u32(cinfo + 0x24, word);
    let word = e.mem.u32(source + 0x60);
    e.mem.set_u32(cinfo + 0x40, word);
}

// Typed from 00cb00a0
/// `bhkTriSampledHeightFieldBvTreeShape::LoadBinary` (Xbox PDB): the base `LoadBinary`
/// (`00ca4ec0`), then, when the stream's byte at `+0x1E5` is not 1, takes the cinfo,
/// byte-swaps its eight words at `+0x10` to `+0x2F` and clears its `+0x40`.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(BASE_LOAD_BINARY, &args![this, stream]);
    if e.mem.u8(stream + 0x1e5) != 1 {
        let cinfo = cinfo_of(e, this);
        swap_words(e, cinfo);
    }
}

// Typed from 00cb0120
/// `bhkTriSampledHeightFieldBvTreeShape::SaveBinary` (Xbox PDB): takes the cinfo, swaps its
/// eight words at `+0x10` and clears its `+0x40` when the stream's byte at `+0x1E4` is not
/// 1, runs the base `SaveBinary` (`00ca4f80`) and swaps and clears again under the same
/// condition.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let cinfo = cinfo_of(e, this);
    if e.mem.u8(stream + 0x1e4) != 1 {
        swap_words(e, cinfo);
    }
    e.call(BASE_SAVE_BINARY, &args![this, stream]);
    if e.mem.u8(stream + 0x1e4) != 1 {
        swap_words(e, cinfo);
    }
}

// Typed from 00cb01f0
/// `hkBSHeightFieldShape::collideSpheres` (Xbox PDB), `this` = the height field,
/// `(input, output)`: `input` holds a pointer to the spheres (4 floats each) and their count,
/// `output` receives 4 floats per sphere: the contact normal and the signed distance.
///
/// Each result starts as `(0, 1, 0, 3.4e38)`. A sphere's position times the field's scale
/// (`this + 0x30`), plus the field's offset (`+0x40`) times the scale, plus a magic bias,
/// packs the grid cell (`x` from lane 0, `z` from lane 2, bits 6 to 21 of the float); a
/// sphere outside the grid (index not below the width `+0x10` or depth `+0x14` minus one)
/// keeps the default. Otherwise the cell fractions `fx`, `fz` come from the scaled position,
/// virtual slot `0x38` fills a flag byte, and the corner heights come from virtual slot
/// `0x34` `(x, z)` (answered in `ST0`) on the triangle half the flag and fractions select;
/// the two slopes make the plane's normal `(-slope_x, 1, -slope_z)`, scaled by the field's
/// `+0x30` and normalized with the `RSQRTSS` estimate refined once (zero for a zero length),
/// and the fourth lane is the distance: with the byte at `this + 0x1C` zero
/// `(scaled y - height) * this[0x24] - sphere[3]`, otherwise the dot product of the scaled
/// position minus the corner `(x, corner height, z)` with `this[+0x20..]` and the normal,
/// minus `sphere[3]`.
pub fn collide_spheres(e: &mut Engine, this: Ptr, input: u32, output: u32) {
    let shape = this.addr();
    let zero = e.mem.u32(ZERO);
    let default = [zero, e.mem.u32(ONE), zero, e.mem.u32(LARGE)];
    let mut sphere = e.mem.u32(input);
    let mut remaining = (e.mem.u32(input + 4) as i32).wrapping_sub(1);
    let mut result = output;
    while remaining >= 0 {
        write_vec4(e, result, default);
        let scale = read_vec4(e, shape + 0x30);
        let position = read_vec4(e, sphere);
        let scaled = lanes(position, scale, sse_mul);
        let offset = read_vec4(e, shape + 0x40);
        let shifted = lanes(lanes(position, offset, sse_add), scale, sse_mul);
        let bias = read_vec4(e, BIAS);
        let packed = lanes(shifted, bias, sse_add);
        let x_index = ((packed[0] >> 6) & 0xffff) as i32;
        let z_index = ((packed[2] >> 6) & 0xffff) as i32;
        let width = (e.mem.u32(shape + 0x10) as i32).wrapping_sub(1);
        let depth = (e.mem.u32(shape + 0x14) as i32).wrapping_sub(1);
        if x_index < width && z_index < depth {
            let fraction_x = x87_store32(x87_sub(x87_load32(scaled[0]), f64::from(x_index)));
            let fraction_z = x87_store32(x87_sub(x87_load32(scaled[2]), f64::from(z_index)));
            let flag = e.with_stack(4, |e, byte| {
                e.vcall(shape, 0x38, &args![byte]);
                e.mem.u8(byte.addr())
            });
            let fx = x87_load32(fraction_x);
            let fz = x87_load32(fraction_z);
            // The slopes along x and z, the plane height, the grid x the plane is taken
            // from and the height word it is taken at.
            let (slope_x, slope_z, height, plane_x, plane_y) = if flag != 0 {
                let h00 = corner(e, shape, x_index, z_index);
                let h11 = corner(e, shape, x_index + 1, z_index + 1);
                let (low, high) = (x87_load32(h00), x87_load32(h11));
                if fz < fx {
                    let h10 = x87_load32(corner(e, shape, x_index + 1, z_index));
                    let slope_x = x87_round32(x87_sub(h10, low));
                    let slope_z = x87_round32(x87_sub(high, h10));
                    let base = x87_add(low, x87_mul(slope_z, fz));
                    (
                        slope_x,
                        slope_z,
                        x87_add(base, x87_mul(slope_x, fx)),
                        x_index,
                        h00,
                    )
                } else {
                    let h01 = x87_load32(corner(e, shape, x_index, z_index + 1));
                    let slope_x = x87_round32(x87_sub(high, h01));
                    let slope_z = x87_round32(x87_sub(h01, low));
                    let base = x87_add(low, x87_mul(slope_z, fz));
                    (
                        slope_x,
                        slope_z,
                        x87_add(base, x87_mul(slope_x, fx)),
                        x_index,
                        h00,
                    )
                }
            } else {
                let h10_bits = corner(e, shape, x_index + 1, z_index);
                let h10 = x87_load32(h10_bits);
                let h01 = x87_load32(corner(e, shape, x_index, z_index + 1));
                let one = e.global::<f64>(ONE_DOUBLE);
                if x87_add(fz, fx) > one {
                    let h11 = x87_load32(corner(e, shape, x_index + 1, z_index + 1));
                    let slope_x = x87_round32(x87_sub(h11, h01));
                    let slope_z = x87_round32(x87_sub(h11, h10));
                    let base = x87_add(h10, x87_mul(slope_z, fz));
                    let along = x87_mul(x87_sub(fx, one), slope_x);
                    (
                        slope_x,
                        slope_z,
                        x87_add(along, base),
                        x_index + 1,
                        h10_bits,
                    )
                } else {
                    let h00 = x87_load32(corner(e, shape, x_index, z_index));
                    let slope_x = x87_round32(x87_sub(h10, h00));
                    let slope_z = x87_round32(x87_sub(h01, h00));
                    let base = x87_add(h00, x87_mul(slope_z, fz));
                    (
                        slope_x,
                        slope_z,
                        x87_add(base, x87_mul(slope_x, fx)),
                        x_index + 1,
                        h10_bits,
                    )
                }
            };
            let height_bits = x87_store32(height);
            e.mem
                .set_u32(result, crate::native::to_float(-slope_x).to_bits());
            e.mem
                .set_u32(result + 8, crate::native::to_float(-slope_z).to_bits());
            let slope = read_vec4(e, result);
            let weighted = lanes(scale, slope, sse_mul);
            let squares = lanes(weighted, weighted, sse_mul);
            let length = sse_add(squares[2], sse_add(squares[1], squares[0]));
            let estimate = rsqrt_estimate(f32::from_bits(length)).to_bits();
            let refined = sse_sub(
                e.mem.u32(THREE),
                sse_mul(sse_mul(length, estimate), estimate),
            );
            let inverse = sse_mul(sse_mul(e.mem.u32(HALF), estimate), refined);
            let factor = if f32::from_bits(length) == f32::from_bits(zero) {
                0
            } else {
                inverse
            };
            let normal = lanes([factor; 4], weighted, sse_mul);
            write_vec4(e, result, normal);
            let distance = if e.mem.u8(shape + 0x1c) == 0 {
                let above = x87_sub(x87_load32(scaled[1]), x87_load32(height_bits));
                let along = x87_mul(above, x87_load32(e.mem.u32(shape + 0x24)));
                x87_sub(along, x87_load32(e.mem.u32(sphere + 0xc)))
            } else {
                let point = [
                    (plane_x as f32).to_bits(),
                    plane_y,
                    (z_index as f32).to_bits(),
                    zero,
                ];
                let relative = lanes(scaled, point, sse_sub);
                let weights = read_vec4(e, shape + 0x20);
                let along = lanes(lanes(relative, weights, sse_mul), normal, sse_mul);
                let sum = sse_add(along[2], sse_add(along[1], along[0]));
                x87_sub(x87_load32(sum), x87_load32(e.mem.u32(sphere + 0xc)))
            };
            e.mem.set_u32(result + 0xc, x87_store32(distance));
        }
        sphere = sphere.wrapping_add(0x10);
        result = result.wrapping_add(0x10);
        remaining = remaining.wrapping_sub(1);
    }
}

// Typed from 00cb05d0
/// `bhkTriSampledHeightFieldBvTreeShape::CreateClone` (Xbox PDB): in the Havok allocation
/// scope and between the clone lock and unlock (`00c876f0`, `00c87700`), makes a new
/// 0x14-byte shape (`operator new` and the inline constructor; null stays null) and calls
/// this shape's virtual slot `0xC4` with `(clone, process)`. Answers the clone.
pub fn create_clone(e: &mut Engine, this: Ptr, process: u32) -> Ptr {
    let saved = enter_scope(e);
    e.call(CLONE_LOCK, &args![]);
    let block = e.call(OPERATOR_NEW, &args![0x14u32]).u32();
    if block != 0 {
        construct(e, block);
    }
    e.vcall(this.addr(), 0xc4, &args![block, process]);
    e.call(CLONE_UNLOCK, &args![]);
    leave_scope(e, saved);
    Ptr::new(block)
}

// Typed from 00cb06c0
/// `bhkTriSampledHeightFieldBvTreeShape::CreateCinfo` (Xbox PDB), `(this, created)`: in the
/// Havok allocation scope stores into the byte at `created` whether the shape had no cinfo
/// (`+0xC` null). In that case it takes 0x50 bytes from the memory router's allocator
/// (virtual slot 4; no size word), constructs the cinfo in it (`00622490`; a failed
/// allocation leaves null), stores it at `+0xC` and, when the shape has a Havok shape,
/// fills it with `CopyCinfo` (`00cb0030`). Answers the cinfo at `+0xC`.
pub fn create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> u32 {
    let saved = enter_scope(e);
    let missing = e.mem.u32(this.addr() + 0xc) == 0;
    e.mem.set_u8(created.addr(), missing as u8);
    if missing {
        let heap = allocator(e);
        let block = e.vcall(heap, 4, &args![0x50u32]).u32();
        let cinfo = if block != 0 {
            e.call(CINFO_CONSTRUCT, &args![block]).u32()
        } else {
            0
        };
        let has_shape = e.mem.u32(this.addr() + 8) != 0;
        e.mem.set_u32(this.addr() + 0xc, cinfo);
        if has_shape {
            copy_cinfo(e, this, cinfo);
        }
    }
    let cinfo = e.mem.u32(this.addr() + 0xc);
    leave_scope(e, saved);
    cinfo
}

// Typed from 00cb0780
/// `bhkTriSampledHeightFieldBvTreeShape::KillCinfo` (Xbox PDB), `(this, flag)` with only the
/// low byte of `flag` used: in the Havok allocation scope, when that byte is not 0 gives the
/// cinfo at `+0xC` (when there is one) back to the memory router's allocator (virtual slot
/// 8, `(pointer, 0x30)`: the code frees 0x30 bytes of the 0x50 it allocated) and clears
/// `+0xC`.
pub fn kill_cinfo(e: &mut Engine, this: Ptr, flag: u32) {
    let saved = enter_scope(e);
    if flag as u8 != 0 {
        let cinfo = e.mem.u32(this.addr() + 0xc);
        if cinfo != 0 {
            let heap = allocator(e);
            e.vcall(heap, 8, &args![cinfo, 0x30u32]);
        }
        e.mem.set_u32(this.addr() + 0xc, 0);
    }
    leave_scope(e, saved);
}

// Typed from 00cb0820
/// `bhkTriSampledHeightFieldBvTreeShape::Init` (Xbox PDB): in the Havok allocation scope
/// builds the `hkBSHeightFieldShape` in a 0x70-byte block (`00d248a0` with the cinfo's
/// `+0x10` address, 0 for no cinfo, and 2), puts its vtable in, copies the cinfo's word at
/// `+0x40` to `+0x60`, stores the truncation (`00ec62c0`) of its `+0x14` minus 1.0 at `+0x64`
/// and the cinfo's float at `+0x44` at `+0x68`; then builds the sampled collection in a
/// 0x40-byte block (`00d26700` with the height field and the float at `01016248`) and the
/// tree shape in a 0x30-byte block (`00d26b50` with the collection and 0). Hands the tree
/// shape to virtual slot `0x8C`, releases all three (`00c905b0`: tree shape, collection,
/// height field) and calls virtual slot `0xBC` with the cinfo.
pub fn init(e: &mut Engine, this: Ptr, cinfo: u32) {
    let saved = enter_scope(e);
    let field = havok_allocate(e, 0x70);
    let source = if cinfo != 0 { cinfo + 0x10 } else { 0 };
    e.call(HK_HEIGHT_FIELD_CONSTRUCT, &args![field, source, 2u32]);
    let rows = f64::from(e.mem.i32(field + 0x14));
    e.mem.set_u32(field, VTABLE_HK_HEIGHT_FIELD);
    let word = e.mem.u32(source + 0x30);
    let rows_less_one = rows - e.global::<f64>(ONE_DOUBLE);
    e.mem.set_u32(field + 0x60, word);
    let truncated = e.call(FLOAT_TO_INT, &args![rows_less_one]).u32();
    e.mem.set_u32(field + 0x64, truncated);
    let extent = x87_quiet_bits(e.mem.u32(source + 0x34));
    e.mem.set_u32(field + 0x68, extent);
    let collection_block = havok_allocate(e, 0x40);
    let collection_float = x87_quiet_bits(e.mem.u32(COLLECTION_FLOAT));
    let collection = e
        .call(
            HK_COLLECTION_CONSTRUCT,
            &args![collection_block, field, collection_float],
        )
        .u32();
    let tree_block = havok_allocate(e, 0x30);
    let tree = e
        .call(HK_TREE_CONSTRUCT, &args![tree_block, collection, 0u32])
        .u32();
    e.vcall(this.addr(), 0x8c, &args![tree]);
    e.call(REMOVE_REFERENCE, &args![tree]);
    e.call(REMOVE_REFERENCE, &args![collection]);
    e.call(REMOVE_REFERENCE, &args![field]);
    e.vcall(this.addr(), 0xbc, &args![cinfo]);
    leave_scope(e, saved);
}

// Typed from 00cb09b0
/// `bhkTriSampledHeightFieldBvTreeShape::GetViewerStrings` (Xbox PDB): in the Havok
/// allocation scope runs the base `GetViewerStrings` (`00ca5190`) and appends the viewer
/// string of the text in the global at `01268350`.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, list: u32) {
    let saved = enter_scope(e);
    e.call(BASE_GET_VIEWER_STRINGS, &args![this, list]);
    let class_text = e.global::<u32>(CLASS_TEXT);
    let text = e.call(VIEWER_STRING, &args![class_text]).u32();
    add_viewer_string(e, list, text);
    leave_scope(e, saved);
}
