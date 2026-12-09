//! `fallout/ai/run_009ab9c0`: a beam projectile's impact and the geometry scaling and fitting of
//! a node tree: the impact (`009ab9c0`), the two forwarders (`009abef0`, `009abf10`), the
//! geometry scale (`009aba90`), the fit over a length (`009abd00`) and the changed mark
//! (`009abe40`).
//!
//! **Native.** The recursive calls and the scale the fit asks are this family's typed calls;
//! the engine's node, geometry, particle and matrix helpers are other addresses' calls, and the
//! nodes' slots are called through the slot, as the exe calls them. The leaf getters are the
//! leaf family's typed calls.
//!
//! **Threads and floats.** The scales and ratios are the exe's x87 steps at the running
//! thread's precision (a product, a quotient and a compare), done with `engine_core::x87`.
//! Main and the AI threads run it alike.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// `009c5870` (unnamed in the engine map): the base body the wrapper forwards to;
/// `thiscall`, `this` plus one stack word (`RET 4`).
const FORWARD_TARGET_009C5870: u32 = 0x009c_5870;
/// `009c58e0` (unnamed in the engine map): the base body the wrapper forwards to;
/// `thiscall`, `this` plus one stack word (`RET 4`).
const FORWARD_TARGET_009C58E0: u32 = 0x009c_58e0;
/// `004181e0` (unnamed, `extradatalist` per the engine map): `thiscall`, a word.
const SHOOTER_OF_004181E0: u32 = 0x0041_81e0;
/// `009c2c80` (unnamed, `projectile`): `cdecl`, four words; a `bool`.
const IMPACT_ALLOWED: u32 = 0x009c_2c80;
/// `00444d00` (unnamed, `modelloader`): `thiscall`, one word (`RET 4`); a `bool` (a
/// flag test, given 0x20).
const HAS_FLAG: u32 = 0x0044_4d00;
/// `Projectile::AddImpact` (`009bf5a0`, Xbox PDB): `thiscall`, six words (`RET 0x18`).
const ADD_IMPACT: u32 = 0x009b_f5a0;
/// `00470470` (unnamed): `thiscall`, no stack words; called on `+0x88` when the byte at
/// `+0x90` is set.
const RELEASE_0X88: u32 = 0x0047_0470;
/// `00439ef0` (unnamed, `multiboundmarkerdata`): `thiscall`, two words (`RET 8`): an
/// out point and a word; returns the point.
const POINT_FROM: u32 = 0x0043_9ef0;
/// `00457990` (unnamed, `tes`): `thiscall` on a point; a float in `ST0`.
const POINT_LENGTH: u32 = 0x0045_7990;
/// `009795c0` (unnamed): `thiscall`, one float (`RET 4`).
const SET_LENGTH: u32 = 0x0097_95c0;

/// `00537b10` (unnamed, `tesland`): `thiscall`; the node's local transform (its scale
/// float at `+0xc`).
const LOCAL_TRANSFORM: u32 = 0x0053_7b10;
/// `00439180` (unnamed, `multiboundmarkerdata`): `thiscall`, one float (`RET 4`).
const SCALE_BY: u32 = 0x0043_9180;
/// `005495f0` (unnamed, `tesobjectcell`): `thiscall`; the geometry's data.
const GEOMETRY_DATA: u32 = 0x0054_95f0;
/// `0043b300` (unnamed, `modelloader`): `cdecl` (an `NiRTTI`, an object); whether the
/// object is of that class.
const IS_KIND_OF: u32 = 0x0043_b300;
/// The `NiRTTI` objects of `NiPSysData` (`0x01202558`), `NiParticleSystem`
/// (`0x012024e0`), `NiPSysCylinderEmitter` (`0x01202508`) and `NiGeometry` (`0x011f4acc`),
/// by the names their static initializers give them.
const RTTI_NI_PSYS_DATA: u32 = 0x0120_2558;
const RTTI_NI_PARTICLE_SYSTEM: u32 = 0x0120_24e0;
const RTTI_NI_PSYS_CYLINDER_EMITTER: u32 = 0x0120_2508;
const RTTI_NI_GEOMETRY: u32 = 0x011f_4acc;
/// `004d7d50` / `004d7d70` (unnamed): `thiscall`; the particle system's modifier count, and
/// modifier `index` (`RET 4`).
const MODIFIER_COUNT: u32 = 0x004d_7d50;
const MODIFIER_AT: u32 = 0x004d_7d70;
/// `00639b20` (unnamed, `precipitation`): `thiscall`; the emitter's float in `ST0`.
const EMITTER_RADIUS: u32 = 0x0063_9b20;
/// `004ee4b0` (unnamed, `bgsdecalnode`): `thiscall`, one float (`RET 4`).
const SET_EMITTER_RADIUS: u32 = 0x004e_e4b0;
/// `004a8a90` (unnamed): `thiscall`; an object of the data with a slot `+0x8c` test.
const DATA_OWNER: u32 = 0x004a_8a90;
/// `00534550` (unnamed, `tesland`): constructs the 0x14-byte stack local (`ECX` only).
const LOCK_CONSTRUCT: u32 = 0x0053_4550;
/// `00a67360` / `00a67410` / `00a673d0` (unnamed, `nigeometrydata`): `thiscall`; a
/// lock test (one word, `RET 4`), fills the local (one word, `RET 4`), and unlocks.
const DATA_LOCK: u32 = 0x00a6_7360;
const DATA_FILL: u32 = 0x00a6_7410;
const DATA_UNLOCK: u32 = 0x00a6_73d0;
/// `0047d370` (unnamed, `tesactorbasedata`): `thiscall`; a 16-bit count.
const VERTEX_COUNT: u32 = 0x0047_d370;
/// The three words copied into the point before each vertex is read (`0x011f426c`).
const ZERO_POINT: u32 = 0x011f_426c;
/// `00534570` / `0065b390` (unnamed): `thiscall`, two words (`RET 8`): read and write
/// point `index` of the local.
const READ_POINT: u32 = 0x0053_4570;
const WRITE_POINT: u32 = 0x0065_b390;
/// `0055b980` (unnamed; a folded getter): `thiscall`; an array of the data (8-byte
/// elements).
const SECOND_ARRAY: u32 = 0x0055_b980;
/// `004a8ae0` (named `TESActorBaseData::GetFatigue`; a folded getter): `thiscall`; a
/// 16-bit count.
const ARRAY_LENGTH: u32 = 0x004a_8ae0;
/// `0043c4b0` (unnamed, `modelloader`): no words; a word for the node's slot `+0xd8`.
const UPDATE_ARGUMENT: u32 = 0x0043_c4b0;

/// `0043c490` (unnamed, `modelloader`): `thiscall`, returns `this + 0x58` (the local
/// translation); `00440460` sets it from a point (`RET 4`).
const LOCAL_TRANSLATE: u32 = 0x0043_c490;
const SET_LOCAL_TRANSLATE: u32 = 0x0044_0460;
/// `0.0` (`double`, `0x01012060`).
const ZERO: u32 = 0x0101_2060;
/// `00979840` (unnamed): `thiscall`, one word (`RET 4`); a float in `ST0`.
const GEOMETRY_SIZE: u32 = 0x0097_9840;
/// `0043b480` / `0043b4a0` (unnamed, `modelloader`): `thiscall`; the node's child count
/// and child `index` (`RET 4`).
const CHILD_COUNT: u32 = 0x0043_b480;
const CHILD_AT: u32 = 0x0043_b4a0;
/// `NiGeometryData::SetConsistency` (`00a67050`, Xbox PDB): `thiscall`, one word (`RET 4`).
const SET_CONSISTENCY: u32 = 0x00a6_7050;

/// `*address *= factor` as `FLD dword; FMUL dword; FSTP dword`.
fn scale_float(e: &mut Engine, address: u32, factor: f32) {
    let value = x87_load32(e.mem.u32(address));
    let scaled = x87_mul(value, x87_m32(factor.to_bits()));
    e.mem.set_u32(address, x87_store32(scaled));
}

// Typed from 009ab9c0
/// Unnamed in the engine map (`thiscall`, `RET 0x18`; a beam projectile's impact): when
/// `009c2c80` allows it (`first`, `fourth`, `this`, `004181e0`'s word), the flag 0x20 is
/// clear (`00444d00`) and `Projectile::AddImpact` takes the six words, it releases `+0x88`
/// (`00470470`) when the byte at `+0x90` is set, clears that byte and sets the length
/// (`009795c0`) to the length (`00457990`) of the point `00439ef0` makes from `second` and
/// slot `+0x1f4`'s word; true then, false otherwise.
#[allow(clippy::too_many_arguments)]
pub fn beam_impact(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
    fifth: u32,
    sixth: u32,
) -> bool {
    let p = this.addr();
    let word = e.call(SHOOTER_OF_004181E0, &args![this]).u32();
    if e.call(IMPACT_ALLOWED, &args![first, fourth, this, word])
        .u8()
        == 0
    {
        return false;
    }
    if e.call(HAS_FLAG, &args![this, 0x20u32]).u8() != 0 {
        return false;
    }
    if e.call(
        ADD_IMPACT,
        &args![this, first, second, third, fourth, fifth, sixth],
    )
    .u8()
        == 0
    {
        return false;
    }
    if e.mem.u8(p.wrapping_add(0x90)) != 0 {
        e.call(RELEASE_0X88, &args![p.wrapping_add(0x88)]);
    }
    e.mem.set_u8(p.wrapping_add(0x90), 0);
    let target = e.vcall(p, 0x1f4, &[]).u32();
    e.with_stack(0xc, |e, point| {
        let made = e.call(POINT_FROM, &args![second, point, target]).u32();
        let length = e.call(POINT_LENGTH, &args![made]).f64();
        e.call(SET_LENGTH, &args![this, x87_store32(length)]);
    });
    true
}

// Typed from 009abef0
/// Unnamed in the engine map (vtable words 0108c448, 0108eae8, 0108f378 and 0108f6f8):
/// forwards `this` and one pointer to `009c5870` (`projectile` per the engine map), which
/// calls `00932d60` and a virtual call on the word, then walks the list at `this+0x88`.
pub fn forward_009abef0(e: &mut Engine, this: Ptr, argument: Ptr) {
    e.call(FORWARD_TARGET_009C5870, &args![this, argument]);
}

// Typed from 009abf10
/// Unnamed in the engine map (vtable words 0108c434 and 0108ead4): forwards `this` and one
/// pointer to `009c58e0` (`projectile` per the engine map), which calls `00932f60` and
/// fills fields from the list at `this+0x88`.
pub fn forward_009abf10(e: &mut Engine, this: Ptr, argument: Ptr) {
    e.call(FORWARD_TARGET_009C58E0, &args![this, argument]);
}

// Typed from 009aba90
/// Unnamed in the engine map (`thiscall`, `RET 8`; `this` unread): scales the geometry
/// `node` by `factor`: its local scale (`00537b10` `+0xc`) and `00439180` on the local
/// transform; then, with geometry data (`005495f0`): for `NiPSysData` (`0043b300`), when
/// the node is an `NiParticleSystem`, the float of each `NiPSysCylinderEmitter` modifier
/// (`00639b20`, `004ee4b0`); otherwise, when the data's owner (`004a8a90`) passes its slot
/// `+0x8c` test and the data locks (`00a67360` with 1), the second float of every point
/// (`00534570`, `0065b390`, starting from the words at `0x011f426c`; then `00a673d0`);
/// otherwise, with the data's first array (`007af430`), the float at `+4` of each of its
/// 12-byte and 8-byte elements (`0055b980`), then the node's slot `+0xd8` with
/// `0043c4b0`'s word.
pub fn scale_geometry(e: &mut Engine, _this: Ptr, node: u32, factor: f32) {
    if node == 0 {
        return;
    }
    let transform = e.call(LOCAL_TRANSFORM, &args![node]).u32();
    scale_float(e, transform.wrapping_add(0xc), factor);
    let transform = e.call(LOCAL_TRANSFORM, &args![node]).u32();
    e.call(
        SCALE_BY,
        &args![transform, x87_quiet_bits(factor.to_bits())],
    );
    let data = e.call(GEOMETRY_DATA, &args![node]).u32();
    if data == 0 {
        return;
    }
    if e.call(IS_KIND_OF, &args![RTTI_NI_PSYS_DATA, data]).u8() != 0 {
        if e.call(IS_KIND_OF, &args![RTTI_NI_PARTICLE_SYSTEM, node])
            .u8()
            != 0
        {
            let mut index = 0u32;
            while index < e.call(MODIFIER_COUNT, &args![node]).u32() {
                let modifier = e.call(MODIFIER_AT, &args![node, index]).u32();
                if e.call(IS_KIND_OF, &args![RTTI_NI_PSYS_CYLINDER_EMITTER, modifier])
                    .u8()
                    != 0
                {
                    let radius = e.call(EMITTER_RADIUS, &args![modifier]).f64();
                    let scaled = x87_store32(x87_mul(radius, x87_m32(factor.to_bits())));
                    e.call(SET_EMITTER_RADIUS, &args![modifier, x87_quiet_bits(scaled)]);
                }
                index = index.wrapping_add(1);
            }
        }
        return;
    }
    let owner_passes = if e.call(DATA_OWNER, &args![data]).u32() != 0 {
        let owner = e.call(DATA_OWNER, &args![data]).u32();
        e.vcall(owner, 0x8c, &[]).u8() != 0
    } else {
        false
    };
    if owner_passes {
        e.with_stack(0x20, |e, frame| {
            let lock = frame.addr();
            let point = frame.addr().wrapping_add(0x14);
            e.call(LOCK_CONSTRUCT, &args![lock]);
            let owner = e.call(DATA_OWNER, &args![data]).u32();
            if e.call(DATA_LOCK, &args![data, 1u32]).u8() != 0 {
                e.call(DATA_FILL, &args![data, lock]);
                let mut index = 0i32;
                while index < i32::from(e.call(VERTEX_COUNT, &args![owner]).u16()) {
                    for word in 0..3 {
                        let value = e.mem.u32(ZERO_POINT.wrapping_add(4 * word));
                        e.mem.set_u32(point.wrapping_add(4 * word), value);
                    }
                    e.call(READ_POINT, &args![lock, index as u32, point]);
                    scale_float(e, point.wrapping_add(4), factor);
                    e.call(WRITE_POINT, &args![lock, index as u32, point]);
                    index = index.wrapping_add(1);
                }
                e.call(DATA_UNLOCK, &args![data]);
            }
        });
        return;
    }
    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, data)) == 0 {
        return;
    }
    let mut index = 0i32;
    while index < i32::from(e.call(ARRAY_LENGTH, &args![data]).u16()) {
        let first = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, data));
        let element = first
            .wrapping_add((index as u32).wrapping_mul(0xc))
            .wrapping_add(0x4);
        scale_float(e, element, factor);
        let second = e.call(SECOND_ARRAY, &args![data]).u32();
        let element = second
            .wrapping_add((index as u32).wrapping_mul(8))
            .wrapping_add(0x4);
        scale_float(e, element, factor);
        index = index.wrapping_add(1);
    }
    let argument = e.call(UPDATE_ARGUMENT, &[]).u32();
    e.vcall(node, 0xd8, &args![argument]);
}

// Typed from 009abd00
/// Unnamed in the engine map (`thiscall`, `RET 0xc`): fits `node` and its children to
/// `length` over `size`. With a `size` above 0.0 the node's local translation
/// (`0043c490`) is scaled (`00439180`) by `length / size` and stored back (`00440460`).
/// An `NiGeometry` (`0043b300`) is then scaled ([`scale_geometry`]) by `length` over `size`
/// (or, when `size` is not above 0.0, over `00979840`'s size of it) unless that is 0.0;
/// any other node passes `length` and `size` on to each child of its slot `+0xc` node
/// (`0043b480`, `0043b4a0`).
pub fn fit_tree(e: &mut Engine, this: Ptr, node: u32, length: f32, size: f32) {
    if node == 0 {
        return;
    }
    let zero = f64::from_bits(e.mem.u64(ZERO));
    let size_value = x87_load32(size.to_bits());
    if size_value > zero {
        let ratio = x87_store32(x87_div(
            x87_load32(length.to_bits()),
            x87_m32(size.to_bits()),
        ));
        let translate = e.call(LOCAL_TRANSLATE, &args![node]).u32();
        let words = e.mem.bytes(translate, 0xc);
        e.with_stack(0xc, |e, point| {
            e.mem.write(point.addr(), &words);
            e.call(SCALE_BY, &args![point, x87_quiet_bits(ratio)]);
            e.call(SET_LOCAL_TRANSLATE, &args![node, point]);
        });
    }
    if e.call(IS_KIND_OF, &args![RTTI_NI_GEOMETRY, node]).u8() != 0 {
        let divisor = if x87_load32(size.to_bits()) > zero {
            x87_quiet_bits(size.to_bits())
        } else {
            let value = e.call(GEOMETRY_SIZE, &args![this, node]).f64();
            x87_store32(value)
        };
        let divisor = x87_quiet_bits(divisor);
        // `TEST AH,0x44; JNP`: skipped only when C3 alone is set (equal to 0.0); an
        // unordered compare sets C2 and C3 and goes on.
        if x87_load32(divisor) != zero {
            let factor = x87_store32(x87_div(x87_load32(length.to_bits()), x87_m32(divisor)));
            typed_call!(
                FAMILY,
                0x009a_ba90,
                scale_geometry(e, this, node, f32::from_bits(x87_quiet_bits(factor)))
            );
        }
        return;
    }
    let children = e.vcall(node, 0xc, &[]).u32();
    if children == 0 {
        return;
    }
    let mut index = 0u32;
    while index < e.call(CHILD_COUNT, &args![children]).u32() {
        let child = e.call(CHILD_AT, &args![children, index]).u32();
        typed_call!(
            FAMILY,
            0x009a_bd00,
            fit_tree(
                e,
                this,
                child,
                f32::from_bits(x87_quiet_bits(length.to_bits())),
                f32::from_bits(x87_quiet_bits(size.to_bits())),
            )
        );
        index = index.wrapping_add(1);
    }
}

// Typed from 009abe40
/// Unnamed in the engine map (`thiscall`, `RET 4`): marks the geometry data of `node` and
/// of every geometry below it changed: for an `NiGeometry` (`0043b300`) its data
/// (`005495f0`) gets `NiGeometryData::SetConsistency(0)`; any other node passes each child
/// of its slot `+0xc` node on (`0043b480`, `0043b4a0`).
pub fn mark_changed(e: &mut Engine, this: Ptr, node: u32) {
    if node == 0 {
        return;
    }
    if e.call(IS_KIND_OF, &args![RTTI_NI_GEOMETRY, node]).u8() != 0 {
        let data = e.call(GEOMETRY_DATA, &args![node]).u32();
        if data != 0 {
            e.call(SET_CONSISTENCY, &args![data, 0u32]);
        }
        return;
    }
    let children = e.vcall(node, 0xc, &[]).u32();
    if children == 0 {
        return;
    }
    let mut index = 0u32;
    while index < e.call(CHILD_COUNT, &args![children]).u32() {
        let child = e.call(CHILD_AT, &args![children, index]).u32();
        typed_call!(FAMILY, 0x009a_be40, mark_changed(e, this, child));
        index = index.wrapping_add(1);
    }
}
