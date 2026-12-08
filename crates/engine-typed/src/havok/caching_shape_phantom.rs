//! `bhkCachingShapePhantom`: its destructor, constructor, heap constructor, clone, init, the
//! caching shape phantom's ray cast and its viewer strings.
//!
//! **Threads.** Phantoms are built and streamed on the thread that owns the world and the ray
//! cast runs on the Havok threads too: `Threads::Both` as the family. **Floats.** The ray
//! transform maths is the exe's SSE single-precision code, lane by lane in its operand order;
//! the hit fraction is moved through x87 loads and stores ([`x87_quiet_bits`]).

use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, layout, typed_call, Engine};

use super::FAMILY;

/// `bhkSerializable::Kill` (`00c876a0`).
const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
/// `~bhkShapePhantom` (`00c9eb30`) and its `GetViewerStrings` (`00c9ed30`).
const SHAPE_PHANTOM_DESTRUCT: u32 = 0x00c9_eb30;
const SHAPE_PHANTOM_GET_VIEWER_STRINGS: u32 = 0x00c9_ed30;
/// `bhkWorldObject::CopyMembers` (`00c85900`).
const WORLD_OBJECT_COPY_MEMBERS: u32 = 0x00c8_5900;
/// The base constructor of the 0x10-byte serializable part (`00c87c30`).
const OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
/// `bhkSerializable::CloneCritLock` / `CloneCritUnlock`.
const CLONE_LOCK: u32 = 0x00c8_76f0;
const CLONE_UNLOCK: u32 = 0x00c8_7700;
/// `operator new` (`00aa13e0`, cdecl size).
const OPERATOR_NEW: u32 = 0x00aa_13e0;
/// The memory router (`00c85750`): its field `+0x10` is the allocator (virtual slot 4
/// allocates).
const MEMORY_ROUTER: u32 = 0x00c8_5750;
/// `bhkCollisionFilter::IsCollisionEnabled` (`00c84740`, cdecl: the two filter infos).
const IS_COLLISION_ENABLED: u32 = 0x00c8_4740;
/// Constructor of the Havok phantom (`00d4ce10`): `(new block, cinfo's +4, transform copy,
/// cinfo's first word)`.
const HAVOK_PHANTOM_CONSTRUCT: u32 = 0x00d4_ce10;
/// Reference count decrement of a Havok object (`00c905b0`).
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
/// `hkVector4::setRotatedDir` (`00c7f700`).
const SET_ROTATED_DIR: u32 = 0x00c7_f700;
/// `NiGetViewerString` and the string array's resize and store.
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;
/// `kernel32` `TlsGetValue` import slot, and the global with the TLS index of the profiling
/// record stream.
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const PROFILE_SLOT: u32 = 0x0126_835c;
/// The labels of the two profiling records of the ray cast.
const RAY_BEGIN_LABEL: u32 = 0x010c_9544;
const RAY_END_LABEL: u32 = 0x010c_41f8;
/// Vtables of the chain of base classes the constructor steps through, ending in
/// `bhkCachingShapePhantom`'s, and the object counters it raises.
const WORLD_OBJECT_VTABLE_A: u32 = 0x0103_0394;
const WORLD_OBJECT_VTABLE_B: u32 = 0x0103_078c;
const WORLD_OBJECT_VTABLE_C: u32 = 0x0103_06b4;
const CACHING_SHAPE_PHANTOM_VTABLE: u32 = 0x010c_4694;
const COUNT_A: u32 = 0x0126_810c;
const COUNT_B: u32 = 0x0126_8238;
const COUNT_C: u32 = 0x0126_8208;
const CACHING_SHAPE_PHANTOM_COUNT: u32 = 0x0126_85a0;
/// `bhkCachingShapePhantom::ms_RTTI` (its first word is the class name).
const CACHING_SHAPE_PHANTOM_RTTI: u32 = 0x0126_85a4;
/// Per-thread word the Havok-allocating functions set to 0x10 (`TLS + 0x2b4`).
const SCOPE_WORD: u32 = 0x2b4;

layout! {
    /// `bhkCachingShapePhantom` (Xbox PDB, 0x18 bytes).
    pub struct BhkCachingShapePhantom: 0x18 {
        /// `phkObject` (Xbox PDB): the `hkpCachingShapePhantom`.
        0x08 phkObject: Ptr,
        /// `pInfo` (Xbox PDB).
        0x0C pInfo: Ptr,
        /// `iFlags` (Xbox PDB, `bhkWorldObject`).
        0x10 iFlags: u32,
        /// `cFlags` (Xbox PDB, `bhkPhantom`).
        0x14 cFlags: u8,
    }

    /// `hkpCachingShapePhantom` (Xbox PDB, 0x170 bytes) as far as the ray cast uses it.
    pub struct HkpCachingShapePhantom: 0x170 {
        /// `m_world` (Xbox PDB).
        0x008 m_world: Ptr,
        /// `m_collisionDetails.m_data` (Xbox PDB): `hkpCollisionDetail` entries of 8 bytes
        /// (`m_agent`, `m_collidable`).
        0x160 collisionDetailsData: Ptr,
        /// `m_collisionDetails.m_size` (Xbox PDB).
        0x164 collisionDetailsSize: i32,
    }

    /// `hkpWorld` (Xbox PDB) as far as the ray cast uses it.
    pub struct HkpWorld: 0x350 {
        /// `m_collisionFilter` (Xbox PDB).
        0x07C m_collisionFilter: Ptr,
    }

    /// `hkpCollidable` (Xbox PDB) as far as the ray cast uses it.
    pub struct HkpCollidable: 0x50 {
        /// `m_shape` (Xbox PDB).
        0x00 m_shape: Ptr,
        /// `m_motion` (Xbox PDB): here the transform (three rotation rows and the
        /// translation, 16 bytes each).
        0x08 m_motion: Ptr,
        /// `m_collisionFilterInfo` (Xbox PDB, in the broad-phase handle).
        0x1C m_collisionFilterInfo: u32,
    }

    /// `hkpWorldRayCastInput` (Xbox PDB, 0x30 bytes): the two vectors `m_from` (`+0`) and
    /// `m_to` (`+0x10`) are read directly.
    pub struct HkpWorldRayCastInput: 0x30 {
        /// `m_enableShapeCollectionFilter` (Xbox PDB).
        0x20 m_enableShapeCollectionFilter: u8,
        /// `m_filterInfo` (Xbox PDB).
        0x24 m_filterInfo: u32,
    }

    /// `hkpWorldRayCastOutput` (Xbox PDB, 0x60 bytes): the normal vector is at `+0`.
    pub struct HkpWorldRayCastOutput: 0x60 {
        /// `m_hitFraction` (Xbox PDB).
        0x10 m_hitFraction: f32,
        /// `m_rootCollidable` (Xbox PDB).
        0x50 m_rootCollidable: Ptr,
    }
}

/// Sets the per-thread word `TLS + 0x2b4` to 0x10, answering the thread block and the old
/// value.
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let thread = e.tls();
    let saved = e.mem.u32(thread + SCOPE_WORD);
    e.mem.set_u32(thread + SCOPE_WORD, 0x10);
    (thread, saved)
}

fn leave_scope(e: &mut Engine, scope: (u32, u32)) {
    e.mem.set_u32(scope.0 + SCOPE_WORD, scope.1);
}

/// Low word of the time-stamp counter (`RDTSC`); the engine has no model of it and the host
/// clock stands in (only the profiling records take it).
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos() as u32)
        .unwrap_or(0)
}

/// Appends a profiling record (`label`, time stamp) to the thread's record stream
/// (`TlsGetValue` of the index at `0126835c`) while its cursor (`+4`) is below its limit
/// (`+0xC`); a record is 12 bytes.
fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}

/// Stores the string pointer `text` in the string array: grows the array by its grow-by
/// (`0096ad30`) when the size (`+0xa`) has reached the capacity (`+8`), then stores through
/// `0096ae90` (array, index = the old size, address of the pointer).
fn store_text(e: &mut Engine, array: u32, text: u32) {
    let size = u32::from(e.mem.u16(array + 0xa));
    if size >= u32::from(e.mem.u16(array + 8)) {
        let grow_by = u32::from(e.mem.u16(array + 0xe));
        e.call(STRING_ARRAY_SET_SIZE, &args![array, grow_by + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRING_ARRAY_SET_AT, &args![array, size, slot]);
    });
}

fn load_f32(e: &Engine, address: u32) -> f32 {
    f32::from_bits(e.mem.u32(address))
}

/// The ray point `point` (a 16-byte vector in memory) taken into the space of `transform` as
/// the inlined SSE code does: `v = point - translation` (the vector at `transform + 0x30`),
/// then per lane `(vy * column1 + vx * column0) + vz * column2` where the columns are read
/// from the three rows of the transform (`a`, `b`, `c` at `+0`, `+0x10`, `+0x20`) as
/// `(a1, b1, c1, c3)`, `(a0, b0, c0, c1)` and `(a2, b2, c2, c3)`.
fn into_local_space(e: &Engine, point: u32, transform: u32) -> [f32; 4] {
    let vx = load_f32(e, point) - load_f32(e, transform + 0x30);
    let vy = load_f32(e, point + 4) - load_f32(e, transform + 0x34);
    let vz = load_f32(e, point + 8) - load_f32(e, transform + 0x38);
    let row =
        |base: u32| -> [f32; 4] { std::array::from_fn(|lane| load_f32(e, base + 4 * lane as u32)) };
    let (a, b, c) = (row(transform), row(transform + 0x10), row(transform + 0x20));
    let y_columns = [a[1], b[1], c[1], c[3]];
    let x_columns = [a[0], b[0], c[0], c[1]];
    let z_columns = [a[2], b[2], c[2], c[3]];
    std::array::from_fn(|lane| (vy * y_columns[lane] + vx * x_columns[lane]) + vz * z_columns[lane])
}

fn store_vector(e: &mut Engine, address: u32, lanes: [f32; 4]) {
    for (lane, value) in lanes.into_iter().enumerate() {
        e.mem.set_f32(address + 4 * lane as u32, value);
    }
}

// Typed from 00cc2350
/// `bhkCachingShapePhantom::~bhkCachingShapePhantom` (Xbox PDB): sets the vtable, runs
/// `Kill` (`00c876a0`), lowers the object counter (`012685a0`) and runs `~bhkShapePhantom`
/// (`00c9eb30`).
pub fn bhk_caching_shape_phantom_destructor(e: &mut Engine, this: Ptr<BhkCachingShapePhantom>) {
    e.mem.set_u32(this.addr(), CACHING_SHAPE_PHANTOM_VTABLE);
    e.call(SERIALIZABLE_KILL, &args![this]);
    let count = e.mem.u32(CACHING_SHAPE_PHANTOM_COUNT);
    e.mem
        .set_u32(CACHING_SHAPE_PHANTOM_COUNT, count.wrapping_sub(1));
    e.call(SHAPE_PHANTOM_DESTRUCT, &args![this]);
}

// Typed from 00cc23c0
/// Constructs a `bhkCachingShapePhantom` in place (unconfirmed name): the base constructor
/// (`00c87c30`), then each base class's step: its vtable stored and its object counter
/// raised (`0126810c`, `01268238`, `01268208`, `012685a0`), `+0xc` and `+0x10` cleared and
/// the byte at `+0x14` cleared. Answers `this`.
pub fn fn_00cc23c0(e: &mut Engine, this: Ptr<BhkCachingShapePhantom>) -> Ptr {
    e.call(OBJECT_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), WORLD_OBJECT_VTABLE_A);
    e.set(this, BhkCachingShapePhantom::pInfo, Ptr::new(0));
    e.set(this, BhkCachingShapePhantom::iFlags, 0);
    let count = e.mem.u32(COUNT_A);
    e.mem.set_u32(COUNT_A, count.wrapping_add(1));
    e.mem.set_u32(this.addr(), WORLD_OBJECT_VTABLE_B);
    let count = e.mem.u32(COUNT_B);
    e.mem.set_u32(COUNT_B, count.wrapping_add(1));
    e.mem.set_u32(this.addr(), WORLD_OBJECT_VTABLE_C);
    let count = e.mem.u32(COUNT_C);
    e.mem.set_u32(COUNT_C, count.wrapping_add(1));
    e.set(this, BhkCachingShapePhantom::cFlags, 0);
    e.mem.set_u32(this.addr(), CACHING_SHAPE_PHANTOM_VTABLE);
    let count = e.mem.u32(CACHING_SHAPE_PHANTOM_COUNT);
    e.mem
        .set_u32(CACHING_SHAPE_PHANTOM_COUNT, count.wrapping_add(1));
    e.set(this, BhkCachingShapePhantom::cFlags, 0);
    this.cast()
}

// Typed from 00cc2410
/// Allocates (0x18 bytes, `operator new`) and constructs a `bhkCachingShapePhantom`
/// (unconfirmed name). Answers the object, or 0 when the allocation failed.
pub fn fn_00cc2410(e: &mut Engine) -> Ptr {
    let block = e.call(OPERATOR_NEW, &args![0x18u32]).u32();
    if block == 0 {
        return Ptr::new(0);
    }
    typed_call!(FAMILY, 0x00cc_23c0, fn_00cc23c0(e, Ptr::new(block)))
}

// Typed from 00cc2480
/// `bhkCachingShapePhantom::CreateClone` (Xbox PDB), `(process)`: inside the
/// `TLS + 0x2b4 = 0x10` scope and the clone lock (`00c876f0`, `00c87700`), constructs a new
/// phantom as `00cc2410` does (0 when the allocation fails) and runs
/// `bhkWorldObject::CopyMembers` (`00c85900`, `(this, clone, process)`) on it. Answers the
/// clone.
pub fn bhk_caching_shape_phantom_create_clone(
    e: &mut Engine,
    this: Ptr<BhkCachingShapePhantom>,
    process: Ptr,
) -> Ptr {
    let scope = enter_scope(e);
    e.call(CLONE_LOCK, &args![]);
    let block = e.call(OPERATOR_NEW, &args![0x18u32]).u32();
    let clone = if block != 0 {
        typed_call!(FAMILY, 0x00cc_23c0, fn_00cc23c0(e, Ptr::new(block)))
    } else {
        Ptr::new(0)
    };
    e.call(WORLD_OBJECT_COPY_MEMBERS, &args![this, clone, process]);
    e.call(CLONE_UNLOCK, &args![]);
    leave_scope(e, scope);
    clone
}

// Typed from 00cc2530
/// `bhkCachingShapePhantom::Init` (Xbox PDB), `(cinfo)`: inside the `TLS + 0x2b4 = 0x10`
/// scope, allocates the 0x170-byte Havok phantom from the memory router's allocator
/// (virtual slot 4) with its 16-bit size stored at `+4`, copies the 64 bytes at
/// `cinfo + 0x20` (the transform; the exe moves them through SSE registers without
/// arithmetic) to a local block and constructs the phantom with `00d4ce10` on
/// `(cinfo + 4, block, cinfo's first word)`. Hands the result to `SethkObject` (virtual
/// `+0x8c`), drops the construction's reference (`00c905b0`) and runs `PostInit` (virtual
/// `+0xbc`) with the Cinfo.
pub fn bhk_caching_shape_phantom_init(
    e: &mut Engine,
    this: Ptr<BhkCachingShapePhantom>,
    cinfo: Ptr,
) {
    let scope = enter_scope(e);
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x170u32]).u32();
    e.mem.set_u16(block + 4, 0x170);
    let created = e.with_stack(0x40, |e, matrix| {
        for offset in (0..0x40).step_by(4) {
            let word = e.mem.u32(cinfo.addr() + 0x20 + offset);
            e.mem.set_u32(matrix.addr() + offset, word);
        }
        let first = e.mem.u32(cinfo.addr());
        let second = e.mem.u32(cinfo.addr() + 4);
        e.call(
            HAVOK_PHANTOM_CONSTRUCT,
            &args![block, second, matrix, first],
        )
        .u32()
    });
    e.vcall(this.addr(), 0x8c, &args![created]);
    e.call(REMOVE_REFERENCE, &args![created]);
    e.vcall(this.addr(), 0xbc, &args![cinfo]);
    leave_scope(e, scope);
}

// Typed from 00cc26c0
/// `hkpCachingShapePhantomRay::castRay` (Xbox PDB), `(input, output)` on the Havok phantom:
/// writes a profiling record, then walks the collision details from the last to the first.
/// For each whose collidable has a shape and for which `IsCollisionEnabled(input filter
/// info, collidable filter info)` answers true, the ray's two points are taken into the
/// collidable's transform space (the SSE code of [`into_local_space`]) and cast at the shape
/// (virtual `+0x20`, with a result byte, the shape ray cast input and its output; the
/// input's filter info and shape-collection filter, `world->m_collisionFilter + 0x10` when
/// the input enables it and the filter exists, stay the same for every shape, while the
/// output's hit fraction, extra info, first shape key and shape key index are reset to 1,
/// -1, -1 and 0 before each cast). A hit replaces the output's normal, hit fraction and root
/// collidable when it is the first hit or its fraction is below the output's (the exe's
/// `FCOMP` skips ties and NaN). The root collidable's transform finally rotates the output
/// normal (`00c7f700`), and a second profiling record is written.
pub fn hkp_caching_shape_phantom_ray_cast_ray(
    e: &mut Engine,
    this: Ptr<HkpCachingShapePhantom>,
    input: Ptr<HkpWorldRayCastInput>,
    output: Ptr<HkpWorldRayCastOutput>,
) {
    profile_record(e, RAY_BEGIN_LABEL);
    // The stack frame of the exe from the result byte (`+7`) to the end of the shape ray cast
    // output: the shape ray cast input at `+0x10` and its output at `+0x40` (normal, hit
    // fraction at `+0x50`, extra info at `+0x54`, first shape key at `+0x60`, shape key index
    // at `+0x80`).
    const RESULT: u32 = 7;
    const SHAPE_INPUT: u32 = 0x10;
    const SHAPE_OUTPUT: u32 = 0x40;
    const HIT_FRACTION: u32 = 0x50;
    // The exe's frame is 0xb0 bytes from a 16-byte boundary; `frame` here is its +0x10.
    e.with_stack(0xb0 + 0x10, |e, raw| {
        let frame = ((raw.addr() + 0xf) & !0xf) + 0x10;
        e.mem.set_u32(frame + HIT_FRACTION, 1.0f32.to_bits());
        e.mem.set_u32(frame + 0x54, 0xffff_ffff);
        e.mem.set_u32(frame + 0x60, 0xffff_ffff);
        e.mem.set_u32(frame + 0x80, 0);
        e.mem.set_u32(frame + 0x34, 0);
        let filter_info = e.get(input, HkpWorldRayCastInput::m_filterInfo);
        e.mem.set_u32(frame + 0x30, filter_info);
        if e.get(input, HkpWorldRayCastInput::m_enableShapeCollectionFilter) != 0 {
            let world = e.get(this, HkpCachingShapePhantom::m_world);
            let filter = e
                .get(world.cast::<HkpWorld>(), HkpWorld::m_collisionFilter)
                .addr();
            let collection_filter = if filter != 0 { filter + 0x10 } else { 0 };
            e.mem.set_u32(frame + 0x34, collection_filter);
        } else {
            e.mem.set_u32(frame + 0x34, 0);
        }
        let mut index = e
            .get(this, HkpCachingShapePhantom::collisionDetailsSize)
            .wrapping_sub(1);
        let mut have_hit = false;
        while index >= 0 {
            let details = e
                .get(this, HkpCachingShapePhantom::collisionDetailsData)
                .addr();
            let collidable = e.mem.u32(
                details
                    .wrapping_add((index as u32).wrapping_mul(8))
                    .wrapping_add(4),
            );
            let shape = e.mem.u32(collidable);
            let collidable = Ptr::<HkpCollidable>::new(collidable);
            let ray_filter = e.mem.u32(input.addr() + 0x24);
            let collidable_filter = e.get(collidable, HkpCollidable::m_collisionFilterInfo);
            if shape != 0
                && e.call(IS_COLLISION_ENABLED, &args![ray_filter, collidable_filter])
                    .bool()
            {
                let transform = e.get(collidable, HkpCollidable::m_motion).addr();
                let from = into_local_space(e, input.addr(), transform);
                store_vector(e, frame + SHAPE_INPUT, from);
                let to = into_local_space(e, input.addr() + 0x10, transform);
                store_vector(e, frame + SHAPE_INPUT + 0x10, to);
                e.mem.set_u32(frame + HIT_FRACTION, 1.0f32.to_bits());
                // After the two pushes ESP is 8 bytes lower: the extra info, shape key index
                // and first shape key read there are the ones the reset writes.
                e.mem.set_u32(frame + 0x54, 0xffff_ffff);
                e.mem.set_u32(frame + 0x80, 0);
                e.mem.set_u32(frame + 0x60, 0xffff_ffff);
                e.vcall(
                    shape,
                    0x20,
                    &args![frame + RESULT, frame + SHAPE_INPUT, frame + SHAPE_OUTPUT],
                );
                if e.mem.u8(frame + RESULT) != 0 {
                    let new_fraction = load_f32(e, frame + HIT_FRACTION);
                    let best = load_f32(e, output.addr() + 0x10);
                    let better = best > new_fraction;
                    if !have_hit || better {
                        let normal: Vec<u32> = (0..4)
                            .map(|lane| e.mem.u32(frame + SHAPE_OUTPUT + 4 * lane))
                            .collect();
                        e.mem
                            .set_u32(output.addr() + 0x10, x87_quiet_bits(new_fraction.to_bits()));
                        have_hit = true;
                        for (lane, word) in normal.into_iter().enumerate() {
                            e.mem.set_u32(output.addr() + 4 * lane as u32, word);
                        }
                        e.set(
                            output,
                            HkpWorldRayCastOutput::m_rootCollidable,
                            collidable.cast(),
                        );
                    }
                }
            }
            index = index.wrapping_sub(1);
        }
    });
    let root = e.get(output, HkpWorldRayCastOutput::m_rootCollidable);
    if root.addr() != 0 {
        let transform = e.get(root.cast::<HkpCollidable>(), HkpCollidable::m_motion);
        e.call(SET_ROTATED_DIR, &args![output, transform, output]);
    }
    profile_record(e, RAY_END_LABEL);
}

// Typed from 00cc2950
/// `bhkCachingShapePhantom::GetViewerStrings` (Xbox PDB): inside the `TLS + 0x2b4 = 0x10`
/// scope, the base strings (`00c9ed30`) and the class name (`NiGetViewerString` of the first
/// word of the RTTI at `012685a4`) stored in the string array.
pub fn bhk_caching_shape_phantom_get_viewer_strings(
    e: &mut Engine,
    this: Ptr<BhkCachingShapePhantom>,
    strings: Ptr,
) {
    let scope = enter_scope(e);
    e.call(SHAPE_PHANTOM_GET_VIEWER_STRINGS, &args![this, strings]);
    let name = e.mem.u32(CACHING_SHAPE_PHANTOM_RTTI);
    let text = e.call(GET_VIEWER_STRING, &args![name]).u32();
    store_text(e, strings.addr(), text);
    leave_scope(e, scope);
}
