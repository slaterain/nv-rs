//! `fallout shared/havok/cameracaster`: `CameraCaster` (two `NiPointer`s to
//! `bhkSimpleShapePhantom`s, 8 bytes) and the `hkpCdPointCollector` / `hkpAllCdPointCollector`
//! code its `Pick` uses (the collector is 0x3A0 bytes, with an in-place array of 8
//! `hkpRootCdPoint`s at +0x10), plus the few helpers the linker placed in the unit.
//!
//! `Pick` casts the player's phantom along a line, sorts the hits and takes the first that
//! counts: its collision layer is 0x11, or it has an `NiAVObject` that fails `00456610`. Layers
//! 0x13, 0x14, 0x19, 0x1E and 0x20 (and 5, 8 and 0x1D in VATS) are skipped when the hit's
//! reference is the VATS target or its slot 0xFC is true and its character controller passes
//! `00621240`.
//!
//! **Threads.** The camera and the collectors run on the main thread, and the world's linear
//! cast under the world lock too: `Threads::Main`. **Floats.** Main-thread code: plain `f32`,
//! with the x87 quieting the translation does at each load (`x87_quiet`), since a `FLD`/`FSTP`
//! pair only quiets a signalling NaN here.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_quiet, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

use super::{bodies, FAMILY};
use crate::dispatch;

/// `CameraCaster::spPlayerShapePhantom` and `spHorseShapePhantom` (Xbox PDB).
const PLAYER_PHANTOM: u32 = 0x00;
const HORSE_PHANTOM: u32 = 0x04;
/// `hkpCdPointCollector`'s vtable (RTTI `.?AVhkpCdPointCollector@@`).
const CD_POINT_COLLECTOR_VTABLE: u32 = 0x0104_da3c;
/// `hkpAllCdPointCollector`'s vtable (RTTI `.?AVhkpAllCdPointCollector@@`).
const ALL_CD_POINT_COLLECTOR_VTABLE: u32 = 0x0104_da28;
/// The early-out distance a reset collector gets (`float`, `0x7F7FFFEE`).
const EARLY_OUT: u32 = 0x0104_da48;
/// `FLT_EPSILON` (`float`): the two tolerances of a linear cast input.
const CAST_TOLERANCE: u32 = 0x0104_da4c;
/// The VATS singleton (`ECX` of `VATS::GetCurrentAction`).
const VATS: u32 = 0x011f_2250;
/// A global reference `Pick` falls back on in VATS without an action.
const VATS_FALLBACK_TARGET: u32 = 0x011f_21cc;
/// The player character pointer.
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
/// The critical section `00c9eba0` holds (`EnterCriticalSection` / `LeaveCriticalSection`
/// import slots).
const WORLD_LOCK: u32 = 0x0126_820c;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

/// `NiPointer` constructor from a raw pointer (`00633c90`).
const NI_POINTER_CONSTRUCT: u32 = 0x0063_3c90;
/// `NiPointer` destructor (`0045cec0`).
const NI_POINTER_DESTRUCT: u32 = 0x0045_cec0;
/// `NiPointer` assignment (`0066b0d0`).
const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;
/// The game heap allocation (`00aa13e0`, cdecl `(size)`).
const ALLOCATE: u32 = 0x00aa_13e0;
/// The memory router (`00c85750`) and its allocator getter (`0044edb0`).
const MEMORY_ROUTER: u32 = 0x00c8_5750;
const ROUTER_ALLOCATOR: u32 = 0x0044_edb0;

fn copy_words(e: &mut Engine, from: u32, to: u32, words: u32) {
    for i in 0..words {
        let word = e.mem.u32(from.wrapping_add(4 * i));
        e.mem.set_u32(to.wrapping_add(4 * i), word);
    }
}

// Typed from 00620850
/// `CameraCaster::CameraCaster` (Xbox PDB): two null `NiPointer`s, then the phantoms
/// (`00620930` with `radius` and `filter`). Returns `this`. The FS:[0] exception frame is not
/// modelled.
pub fn camera_caster_construct(e: &mut Engine, this: Ptr, radius: f32, filter: u32) -> Ptr {
    e.call(NI_POINTER_CONSTRUCT, &args![this, 0u32]);
    e.call(
        NI_POINTER_CONSTRUCT,
        &args![
            Ptr::<()>::new(this.addr().wrapping_add(HORSE_PHANTOM)),
            0u32
        ],
    );
    typed_call!(
        FAMILY,
        0x0062_0930,
        make_camera_phantoms(e, this, x87_quiet(radius), filter)
    );
    this
}

// Typed from 006208d0
/// `CameraCaster::~CameraCaster` (Xbox PDB): releases the horse phantom, then the player's. The
/// FS:[0] exception frame is not modelled.
pub fn camera_caster_release(e: &mut Engine, this: Ptr) {
    e.call(
        NI_POINTER_DESTRUCT,
        &args![Ptr::<()>::new(this.addr().wrapping_add(HORSE_PHANTOM))],
    );
    e.call(NI_POINTER_DESTRUCT, &args![this]);
}

/// One phantom of `00620930`: fills the construction info at `info` (0x60 bytes: shape
/// `info + 0`, the sphere's `004ae750` at `info + 4`, `0056e120` on `info + 0x20`), allocates
/// 0x18 bytes, builds the phantom (null when the allocation failed) and assigns it to the
/// `NiPointer` at `slot`.
fn make_phantom(e: &mut Engine, filter_info: u32, sphere: u32, info: u32, slot: u32) {
    let shape_filter = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, filter_info));
    e.mem.set_u32(info, shape_filter);
    // `bhkCharacterProxy::operatorP` (Xbox PDB name of `004ae750`).
    let shape = e.call(0x004a_e750, &args![sphere]).u32();
    e.mem.set_u32(info.wrapping_add(4), shape);
    e.call(0x0056_e120, &args![info.wrapping_add(0x20)]);
    let block = e.call(ALLOCATE, &args![0x18u32]).u32();
    let phantom = if block == 0 {
        0
    } else {
        e.call(0x0056_e2d0, &args![block, info]).u32()
    };
    e.call(NI_POINTER_ASSIGN, &args![slot, phantom]);
}

// Typed from 00620930
/// Makes the caster's phantoms: a sphere shape of `radius` (0x14 bytes,
/// `bhkSphereShape::bhkSphereShape(radius, 1)`), and two `bhkSimpleShapePhantom`s on it: the
/// player's with collision filter layer 0x23 and `filter`, the horse's with layer 0x23 and
/// `005dbe10()`. The two construction infos are built with `0056e090` and destroyed with
/// `0056ea90`; the filter words with `008c71b0(0)`, `004a39f0(0x23)` and `0059ce80`. The FS:[0]
/// exception frame is not modelled.
pub fn make_camera_phantoms(e: &mut Engine, this: Ptr, radius: f32, filter: u32) {
    let block = e.call(ALLOCATE, &args![0x14u32]).u32();
    let sphere = if block == 0 {
        0
    } else {
        // `bhkSphereShape::bhkSphereShape` (Xbox PDB).
        e.call(
            0x0056_e950,
            &args![block, x87_quiet_bits(radius.to_bits()), 1u32],
        )
        .u32()
    };
    e.with_stack(0xc8, |e, frame| {
        let player_info = frame.addr();
        let horse_info = frame.addr().wrapping_add(0x60);
        let player_filter = frame.addr().wrapping_add(0xc0);
        let horse_filter = frame.addr().wrapping_add(0xc4);
        e.call(0x0056_e090, &args![player_info]);
        e.call(0x0056_e090, &args![horse_info]);
        e.call(0x008c_71b0, &args![player_filter, 0u32]);
        e.call(0x008c_71b0, &args![horse_filter, 0u32]);
        e.call(0x004a_39f0, &args![player_filter, 0x23u32]);
        e.call(0x0059_ce80, &args![player_filter, filter]);
        e.call(0x004a_39f0, &args![horse_filter, 0x23u32]);
        let horse = e.call(0x005d_be10, &[]).u32();
        e.call(0x0059_ce80, &args![horse_filter, horse]);
        make_phantom(
            e,
            player_filter,
            sphere,
            player_info,
            this.addr().wrapping_add(PLAYER_PHANTOM),
        );
        make_phantom(
            e,
            horse_filter,
            sphere,
            horse_info,
            this.addr().wrapping_add(HORSE_PHANTOM),
        );
        e.call(0x0056_ea90, &args![horse_info]);
        e.call(0x0056_ea90, &args![player_info]);
    });
}

// Typed from 00620ba0
/// Hands `value` to `00c85ce0` on the object the `NiPointer` at `this` holds.
pub fn world_object_value(e: &mut Engine, this: u32, value: u32) {
    let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, this));
    e.call(0x00c8_5ce0, &args![object, value]);
}

// Typed from 00620bc0
/// `CameraCaster::Pick` (Xbox PDB): casts the player phantom from `from` to `to` (`00c9eba0`
/// with an `hkpAllCdPointCollector`) and takes the first hit (after `sortHits`) that counts;
/// returns whether there was one. On success the hit is copied to `hit` and its position
/// written back to `to` (`00458620`). The FS:[0] exception frame and the /GS cookie check are
/// not modelled.
pub fn camera_caster_pick(e: &mut Engine, this: Ptr, from: u32, to: u32, hit: u32) -> bool {
    let mut result = false;
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, this)) == 0 {
        return result;
    }
    e.with_stack(0x400, |e, frame| {
        let collector = frame.addr();
        let input = frame.addr().wrapping_add(0x3a0);
        let start = frame.addr().wrapping_add(0x3c0);
        let has_hit = frame.addr().wrapping_add(0x3d0);
        let filter = frame.addr().wrapping_add(0x3d4);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, start));
        typed_call!(
            FAMILY,
            0x0062_0ff0,
            all_cd_point_collector_construct(e, collector)
        );
        typed_call!(FAMILY, 0x0062_1290, linear_cast_input_init(e, input));
        e.call(0x004a_3e00, &args![start, from]);
        e.call(0x004a_3e00, &args![input, to]);
        let phantom = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, this));
        typed_call!(
            FAMILY,
            0x00c9_eba0,
            world_linear_cast(e, phantom, start, input, collector, 0)
        );
        let flag = typed_call!(FAMILY, 0x0062_1210, has_hits(e, collector, has_hit));
        result = e.call(0x0056_09f0, &args![flag]).bool();
        if result {
            // `hkpAllCdPointCollector::sortHits` (Xbox PDB).
            e.call(0x00ca_bad0, &args![collector]);
            let mut index = 0i32;
            let mut found = false;
            let in_vats = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS)) == 4;
            let mut target = 0;
            if in_vats {
                // `VATS::GetCurrentAction` (Xbox PDB).
                let action = e.call(0x009c_71c0, &args![VATS]).u32();
                target = if action != 0 {
                    e.mem.u32(action.wrapping_add(0xc))
                } else {
                    e.global::<u32>(VATS_FALLBACK_TARGET)
                };
                if target == 0 {
                    target = e.global::<u32>(PLAYER_CHARACTER);
                }
            }
            while !found {
                let hits = e.call(0x0046_0140, &args![collector]).u32();
                let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, hits)) as i32;
                if index >= count {
                    break;
                }
                let hits = e.call(0x0046_0140, &args![collector]).u32();
                let point = e.call(0x0080_7770, &args![hits, index]).u32();
                let collidable = e.mem.u32(point.wrapping_add(0x48));
                let info = e.call(0x0043_b540, &args![collidable]).u32();
                e.call(0x008c_71b0, &args![filter, info]);
                let layer = e.call(0x0043_b4d0, &args![filter]).u32();
                // `bhkUtilFunctions::GetNiAVObject` (Xbox PDB), cdecl.
                let object = e.call(0x00c7_fa90, &args![collidable]).u32();
                let counts =
                    layer == 0x11 || (object != 0 && !e.call(0x0045_6610, &args![object]).bool());
                if !counts {
                    index += 1;
                    continue;
                }
                found = true;
                // The jump table at `00620fc8` with its index bytes at `00620fd4`.
                let check = match layer {
                    5 | 8 | 0x1d => in_vats,
                    0x13 | 0x14 | 0x19 | 0x1e | 0x20 => true,
                    _ => false,
                };
                if check && object != 0 {
                    // `TESObjectREFR::FindReferenceFor3D` (Xbox PDB), cdecl.
                    let reference = e.call(0x0056_f930, &args![object]).u32();
                    if reference != 0 {
                        if in_vats && reference == target {
                            found = false;
                        } else if e.vcall(reference, 0xfc, &[]).bool() {
                            // `MobileObject::GetCharController` (Xbox PDB).
                            let controller = e.call(0x0093_06d0, &args![reference]).u32();
                            if controller != 0
                                && typed_call!(FAMILY, 0x0062_1240, controller_flag(e, controller))
                            {
                                found = false;
                            }
                        }
                    }
                }
                if !found {
                    index += 1;
                } else if in_vats {
                    // The code reads the hit's root collidable B into a local it does not use.
                    let hits = e.call(0x0046_0140, &args![collector]).u32();
                    e.call(0x0080_7770, &args![hits, index]);
                }
            }
            if found {
                let hits = e.call(0x0046_0140, &args![collector]).u32();
                let point = e.call(0x0080_7770, &args![hits, index]).u32();
                typed_call!(FAMILY, 0x0062_12c0, root_cd_point_assign(e, hit, point));
                let position = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, hit));
                e.call(0x0045_8620, &args![to, position]);
            } else {
                result = false;
            }
        }
        typed_call!(
            FAMILY,
            0x0062_11b0,
            all_cd_point_collector_destructor(e, collector)
        );
    });
    result
}

// Typed from 00620ff0
/// The `hkpAllCdPointCollector` constructor (its vtable `0104da28`, RTTI): the base collector,
/// the in-place hit array (`00621bc0` with 0), then `reset`. Returns `this`. The FS:[0]
/// exception frame is not modelled.
pub fn all_cd_point_collector_construct(e: &mut Engine, this: u32) -> u32 {
    typed_call!(FAMILY, 0x0062_1060, cd_point_collector_construct(e, this));
    e.mem.set_u32(this, ALL_CD_POINT_COLLECTOR_VTABLE);
    typed_call!(
        FAMILY,
        0x0062_1bc0,
        hit_array_construct(e, this.wrapping_add(0x10), 0)
    );
    typed_call!(FAMILY, 0x0062_1120, all_cd_point_collector_reset(e, this));
    this
}

// Typed from 00621060
/// The `hkpCdPointCollector` constructor (vtable `0104da3c`, RTTI), then `reset`. Returns
/// `this`.
pub fn cd_point_collector_construct(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(this, CD_POINT_COLLECTOR_VTABLE);
    typed_call!(FAMILY, 0x0062_1080, cd_point_collector_reset(e, this));
    this
}

// Typed from 00621080
/// `hkpCdPointCollector::reset` (Xbox PDB): `m_earlyOutDistance` (+0x04) back to `0104da48`.
pub fn cd_point_collector_reset(e: &mut Engine, this: u32) {
    let distance = x87_quiet(e.global::<f32>(EARLY_OUT));
    e.mem.set_f32(this.wrapping_add(4), distance);
}

// Typed from 006210a0
/// `hkpCdPointCollector`'s scalar deleting destructor: the destructor, then, with bit 0 of
/// `flags`, `006210d0`. Returns `this`.
pub fn cd_point_collector_scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0062_1100, cd_point_collector_destructor(e, this));
    if flags & 1 != 0 {
        typed_call!(FAMILY, 0x0062_10d0, cd_point_collector_free(e, this));
    }
    this
}

/// Frees `block` of `size` bytes through the router's allocator (slot 8).
fn free_sized(e: &mut Engine, block: u32, size: u32) {
    if block == 0 {
        return;
    }
    let router = e.call(MEMORY_ROUTER, &[]).u32();
    let allocator = e.call(ROUTER_ALLOCATOR, &args![router]).u32();
    e.vcall(allocator, 8, &args![block, size]);
}

// Typed from 006210d0
/// Frees an 8-byte `hkpCdPointCollector` (cdecl): the memory router's allocator (`0044edb0`),
/// slot 8 `(block, 8)`; nothing for null.
pub fn cd_point_collector_free(e: &mut Engine, block: u32) {
    free_sized(e, block, 8);
}

// Typed from 00621100
/// The `hkpCdPointCollector` destructor: puts back its vtable.
pub fn cd_point_collector_destructor(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, CD_POINT_COLLECTOR_VTABLE);
}

// Typed from 00621120
/// `hkpAllCdPointCollector::reset` (Xbox PDB): empties the hits (`00626870` on +0x10) and
/// resets the base.
pub fn all_cd_point_collector_reset(e: &mut Engine, this: u32) {
    e.call(0x0062_6870, &args![this.wrapping_add(0x10)]);
    typed_call!(FAMILY, 0x0062_1080, cd_point_collector_reset(e, this));
}

// Typed from 00621140
/// `hkpAllCdPointCollector::_scalar_deleting_destructor_` (Xbox PDB): the destructor, then,
/// with bit 0 of `flags`, `00621170`. Returns `this`.
pub fn all_cd_point_collector_scalar_deleting_destructor(
    e: &mut Engine,
    this: u32,
    flags: u32,
) -> u32 {
    typed_call!(
        FAMILY,
        0x0062_11b0,
        all_cd_point_collector_destructor(e, this)
    );
    if flags & 1 != 0 {
        typed_call!(FAMILY, 0x0062_1170, all_cd_point_collector_free(e, this));
    }
    this
}

// Typed from 00621170
/// Frees a 0x3A0-byte `hkpAllCdPointCollector` (cdecl), like `006210d0`.
pub fn all_cd_point_collector_free(e: &mut Engine, block: u32) {
    free_sized(e, block, 0x3a0);
}

// Typed from 006211b0
/// `hkpAllCdPointCollector::~hkpAllCdPointCollector` (Xbox PDB): its vtable, the hit array's
/// destructor (`00621b40`), the base destructor. The FS:[0] exception frame is not modelled.
pub fn all_cd_point_collector_destructor(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, ALL_CD_POINT_COLLECTOR_VTABLE);
    typed_call!(
        FAMILY,
        0x0062_1b40,
        hit_array_destructor(e, this.wrapping_add(0x10))
    );
    typed_call!(FAMILY, 0x0062_1100, cd_point_collector_destructor(e, this));
}

// Typed from 00621210
/// Writes into the `hkBool` at `result` whether the collector has hits (`00726070` on +0x10
/// greater than 0, through `00622570`); returns `result`.
pub fn has_hits(e: &mut Engine, this: u32, result: u32) -> u32 {
    let count = typed_call!(
        leaf::FAMILY,
        0x0072_6070,
        leaf::word_at_4(e, this.wrapping_add(0x10))
    ) as i32;
    e.call(0x0062_2570, &args![result, (count > 0) as u32]);
    result
}

// Typed from 00621240
/// Whether bit 0x800 is set in the flags of the controller part at +0x410 (`00621270`).
pub fn controller_flag(e: &mut Engine, this: u32) -> bool {
    typed_call!(
        FAMILY,
        0x0062_1270,
        bodies::flags_masked(e, this.wrapping_add(0x410), 0x800)
    ) != 0
}

// Typed from 00621290
/// Initializes a linear cast input: the vector (`006815c0`) and both tolerances at +0x10 and
/// +0x14 to `FLT_EPSILON` (`0104da4c`). Returns `this`.
pub fn linear_cast_input_init(e: &mut Engine, this: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, this));
    let tolerance = x87_quiet(e.global::<f32>(CAST_TOLERANCE));
    e.mem.set_f32(this.wrapping_add(0x10), tolerance);
    e.mem.set_f32(this.wrapping_add(0x14), tolerance);
    this
}

// Typed from 006212c0
/// `hkpRootCdPoint::operator=` (Xbox PDB): the contact (`006281a0`), then the root collidables,
/// shape keys and key paths word by word. Returns `this`.
pub fn root_cd_point_assign(e: &mut Engine, this: u32, other: u32) -> u32 {
    e.call(0x0062_81a0, &args![this, other]);
    copy_words(e, other.wrapping_add(0x20), this.wrapping_add(0x20), 2);
    copy_words(e, other.wrapping_add(0x28), this.wrapping_add(0x28), 8);
    copy_words(e, other.wrapping_add(0x48), this.wrapping_add(0x48), 2);
    copy_words(e, other.wrapping_add(0x50), this.wrapping_add(0x50), 8);
    this
}

// Typed from 00621a40
/// `bhkCharacterProxy::GethkPosition` (Xbox PDB): the Havok proxy's position
/// (`hkpCharacterProxy::getPosition`) between two calls of the proxy's slot 0x94
/// (`00c89720`), or `00458b20()` when there is no Havok proxy (`00620b80`).
pub fn character_proxy_hk_position(e: &mut Engine, this: u32) -> u32 {
    let proxy = typed_call!(
        dispatch::FAMILY,
        0x0062_0b80,
        dispatch::scene::word_8(e, this)
    );
    let mut position = e.call(0x0045_8b20, &[]).u32();
    if proxy != 0 {
        e.call(0x00c8_9720, &args![this]);
        position = e.call(0x00ca_c910, &args![proxy]).u32();
        e.call(0x00c8_9720, &args![this]);
    }
    position
}

// Typed from 00621b40
/// The hit array's destructor: `00621b60`.
pub fn hit_array_destructor(e: &mut Engine, this: u32) {
    e.call(0x0062_1b60, &args![this]);
}

// Typed from 00621bc0
/// The in-place hit array's constructor: the array over its own storage at +0x10 for 8
/// elements (`0062e230(this + 0x10, value, 8)`), then the eight 0x70-byte points constructed
/// with `00621c40` (`00401050`, the vector constructor iterator). Returns `this`. The FS:[0]
/// exception frame is not modelled.
pub fn hit_array_construct(e: &mut Engine, this: u32, value: u32) -> u32 {
    e.call(
        0x0062_e230,
        &args![this, this.wrapping_add(0x10), value, 8u32],
    );
    e.call(
        0x0040_1050,
        &args![this.wrapping_add(0x10), 0x70u32, 8u32, 0x0062_1c40u32],
    );
    this
}

// Typed from 00c9eba0
/// Runs the world object's linear cast: with `this` non-null and its world (+0x08) set, holds
/// the world lock (`0126820c`), calls `00a29680` on `this`, the world's slot 0x38 with the four
/// arguments, `00a29680` again, and releases the lock.
pub fn world_linear_cast(
    e: &mut Engine,
    this: u32,
    start: u32,
    input: u32,
    collector: u32,
    extra: u32,
) {
    if this == 0 {
        return;
    }
    let world = e.mem.u32(this.wrapping_add(8));
    if world == 0 {
        return;
    }
    e.call(ENTER_CRITICAL_SECTION, &args![WORLD_LOCK]);
    e.call(0x00a2_9680, &args![this]);
    e.vcall(world, 0x38, &args![start, input, collector, extra]);
    e.call(0x00a2_9680, &args![this]);
    e.call(LEAVE_CRITICAL_SECTION, &args![WORLD_LOCK]);
}
