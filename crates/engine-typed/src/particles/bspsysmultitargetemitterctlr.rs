//! `BSMain/bspsysmultitargetemitterctlr.obj` (Xbox PDB source unit), subsystem `BSMain`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

/// `00c1c0e0` (named `NiPSysEmitterCtlr::LinkObject` in the engine map): the base body the
/// wrapper forwards to; `thiscall`, `this` plus one stack word (`RET 4`).
const LINK_OBJECT_BASE: u32 = 0x00c1_c0e0;

// Typed from 00c5cc90
/// `BSPSysMultiTargetEmitterCtlr::LinkObject` (engine map vtable name, vtable word 010c2da4):
/// forwards `this` and the stream to `00c1c0e0` (`NiPSysEmitterCtlr::LinkObject`). Returns
/// nothing: Xbox PDB `?LinkObject@NiObject@@UAAXAAVNiStream@@@Z` is void; `stream` is the
/// `NiStream` reference as an address. Parameter count from the `RET 4` of both bodies.
pub fn bs_psys_multi_target_emitter_ctlr_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(LINK_OBJECT_BASE, &args![this, stream]);
}

// Typed from 00c5cea0
/// Answers the constant address 01203340 without reading the receiver. The map names this body `BSPSysMultiTargetEmitterCtlr::GetRTTI`; it takes only `this` (plain `RET`).
pub fn fn_00c5cea0(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_3340
}

crate::image! {
    /// `BSPSysMultiTargetEmitterCtlr` (Xbox PDB; 0x64 bytes, the size its
    /// `CreateObject` allocates): the fields its functions use. The
    /// `NiTimeController` / `NiPSysEmitterCtlr` fields sit at the Xbox PDB's
    /// offsets on PC.
    pub struct BSPSysMultiTargetEmitterCtlr / BSPSysMultiTargetEmitterCtlrImage: 0x64 {
0x0 reserved_0: [u8; 8],
0x08 m_uFlags: u16,
0xa reserved_a: [u8; 2],
0x0C m_fFrequency: u32,
0x10 m_fPhase: u32,
0x14 reserved_14: [u8; 4],
0x18 m_fHiKeyTime: u32,
0x1C m_fStartTime: u32,
0x20 m_fLastTime: u32,
0x24 m_fWeightedLastTime: u32,
0x28 m_fScaledTime: u32,
0x2C m_pkTarget: u32,
0x30 reserved_30: [u8; 12],
0x3C m_pkModifier: u32,
0x40 reserved_40: [u8; 8],
0x48 m_fLastScaledTime: u32,
0x4c reserved_4c: [u8; 4],
0x50 m_kParticleAges: u32,
0x54 reserved_54: [u8; 4],
0x58 m_kParticleAgesUsed: u32,
0x5C pMasterParticleSystem: u32,
0x60 usMaxFullEmitters: u16,
0x62 reserved_62: [u8; 2],
}
}

/// The vtable of `BSPSysMultiTargetEmitterCtlr` (RTTI
/// `.?AVBSPSysMultiTargetEmitterCtlr@@`).
const VTABLE: u32 = 0x010c_2d54;
/// The base constructor `00c1c390` and destructor `00c1c300` (`thiscall`;
/// no Xbox PDB names).
const BASE_CONSTRUCTOR: u32 = 0x00c1_c390;
const BASE_DESTRUCTOR: u32 = 0x00c1_c300;
/// `NiNew` allocation (`00aa13e0`, `cdecl`, the size).
const NI_NEW: u32 = 0x00aa_13e0;
/// `NiDelete` of a sized block (`00aa1460`, `cdecl`: block, size).
const NI_DELETE: u32 = 0x00aa_1460;
/// A block allocation (`00aa1070`, `cdecl`, the size; no Xbox PDB name).
const NI_ALLOC: u32 = 0x00aa_1070;
/// A block free (`00aa10f0`, `cdecl`, one word; no Xbox PDB name).
const NI_FREE: u32 = 0x00aa_10f0;
/// `NiPSysEmitterCtlr::LoadBinary` (`00c1bdf0`, engine map; `thiscall`,
/// one word).
const EMITTER_CTLR_LOAD_BINARY: u32 = 0x00c1_bdf0;
/// `00a30370` (`cdecl`: stream, address): loads a 16-bit value.
const STREAM_LOAD_SHORT: u32 = 0x00a3_0370;
/// `NiStream::ResolveLinkID` (`00a64620`, engine map; `thiscall`).
const STREAM_RESOLVE_LINK_ID: u32 = 0x00a6_4620;
/// The `float` `FLT_MAX` (`7f7fffff`) at `010c2d4c`; its negation marks an
/// unset time.
const FLOAT_MAX: u32 = 0x010c_2d4c;
/// `0.0` (`double`).
const DOUBLE_ZERO: u32 = 0x0101_2060;
/// `00ec9130` (two `double`s, result in ST0): a CRT math routine (a jump
/// into `00ed60eb`; unnamed in the engine map) that wraps the scaled time by
/// the key span here.
const TIME_MATH: u32 = 0x00ec_9130;
/// `NiPSysEmitterCtlr::GetBirthRateInterpolator` (`00639b60`, engine map;
/// `thiscall`).
const GET_BIRTH_RATE_INTERPOLATOR: u32 = 0x0063_9b60;
/// `00c1c240` (`thiscall` on the age set, one word: the address of a
/// `float`): appends the `float`, growing the set (doubling, at least 1)
/// through [`fn_00c1beb0`] when full.
const AGES_ADD: u32 = 0x00c1_c240;
/// The 16-bit cap on particles emitted per target (`011afa9c`).
const MAX_PER_TARGET: u32 = 0x011a_fa9c;

// Typed from 00c5c400
/// The `BSPSysMultiTargetEmitterCtlr` constructor (`thiscall`; no Xbox PDB
/// name): the base constructor `00c1c390`, the vtable, no master system and
/// no maximum. Returns `this`.
pub fn fn_00c5c400(
    e: &mut Engine,
    this: Ptr<BSPSysMultiTargetEmitterCtlr>,
) -> Ptr<BSPSysMultiTargetEmitterCtlr> {
    e.call(BASE_CONSTRUCTOR, &args![this]);
    e.mem.set_u32(this.addr(), VTABLE);
    e.set(this, BSPSysMultiTargetEmitterCtlr::pMasterParticleSystem, 0);
    e.set(this, BSPSysMultiTargetEmitterCtlr::usMaxFullEmitters, 0);
    this
}

// Typed from 00c5c440
/// The `BSPSysMultiTargetEmitterCtlr` destructor (`thiscall`; no Xbox PDB
/// name): stores the vtable, clears the master system pointer and runs the
/// base destructor `00c1c300`.
pub fn fn_00c5c440(e: &mut Engine, this: Ptr<BSPSysMultiTargetEmitterCtlr>) {
    e.mem.set_u32(this.addr(), VTABLE);
    e.set(this, BSPSysMultiTargetEmitterCtlr::pMasterParticleSystem, 0);
    e.call(BASE_DESTRUCTOR, &args![this]);
}

/// `FLD dword` of a field.
fn load(e: &Engine, address: u32) -> f64 {
    x87_load32(e.mem.u32(address))
}

/// The negated `FLT_MAX` (`FLD`, `FCHS`).
fn unset_time(e: &Engine) -> f64 {
    -load(e, FLOAT_MAX)
}

// Typed from 00c5c470
/// `BSPSysMultiTargetEmitterCtlr::Update` (Xbox PDB, matched by the engine
/// map; `thiscall`, one word: the address of the time). Without active
/// emitters in the master system only `m_fLastTime` follows the time.
/// Otherwise, with a target and an emitter, active (flag 0x8) and either a
/// new time or flag 0x80: the start and last times are set up (the negated
/// `FLT_MAX` marks them unset), `m_fWeightedLastTime` advances by the
/// elapsed time times the frequency, `m_fScaledTime` is it plus the phase,
/// wrapped by `m_fHiKeyTime` (`00ec9130`, made non-negative; 0 without a
/// span). A first update only records the scaled time (or 0). Then, when the
/// birth rate interpolator gives a rate (vtable +0x9C), the particles since
/// the last scaled time (across the wrap when the time went round) are
/// emitted ([`bs_psys_multi_target_emitter_ctlr_emit_particles`]), and the
/// last scaled time becomes the scaled time.
pub fn bs_psys_multi_target_emitter_ctlr_update(
    e: &mut Engine,
    this: Ptr<BSPSysMultiTargetEmitterCtlr>,
    time: Ptr,
) {
    type C = BSPSysMultiTargetEmitterCtlr;
    let base = this.addr();
    let time = time.addr();
    let master = e.get(this, C::pMasterParticleSystem);
    // BSMasterParticleSystem::usActiveEmitterObjCount (+0xB8).
    if e.mem.u16(master + 0xb8) == 0 {
        let now = x87_quiet_bits(e.mem.u32(time));
        e.set(this, C::m_fLastTime, now);
        return;
    }
    // FCOMPP of the time against m_fLastTime, TEST AH,5 / JP.
    if load(e, time) < load(e, base + 0x20) {
        let unset = store_float(unset_time(e));
        e.set(this, C::m_fLastScaledTime, unset);
    }
    if e.get(this, C::m_pkTarget) == 0 || e.get(this, C::m_pkModifier) == 0 {
        return;
    }
    if e.get(this, C::m_uFlags) & 8 == 0 {
        return;
    }
    // FUCOMPP, TEST AH,0x44 / JP: an equal time needs flag 0x80.
    if load(e, time) == load(e, base + 0x20) && e.get(this, C::m_uFlags) & 0x80 == 0 {
        return;
    }
    if load(e, base + 0x1c) == unset_time(e) {
        let now = x87_quiet_bits(e.mem.u32(time));
        e.set(this, C::m_fStartTime, now);
    }
    let elapsed = if load(e, base + 0x20) == unset_time(e) {
        store_float(0.0)
    } else {
        store_float(rounded(load(e, time) - x87_m32(e.mem.u32(base + 0x20))))
    };
    let weighted = rounded(x87_load32(elapsed) * x87_m32(e.mem.u32(base + 0xc)));
    let weighted = rounded(weighted + x87_m32(e.mem.u32(base + 0x24)));
    e.set(this, C::m_fWeightedLastTime, store_float(weighted));
    let scaled = rounded(load(e, base + 0x24) + x87_m32(e.mem.u32(base + 0x10)));
    e.set(this, C::m_fScaledTime, store_float(scaled));
    let now = x87_quiet_bits(e.mem.u32(time));
    e.set(this, C::m_fLastTime, now);
    let span = x87_quiet_bits(e.get(this, C::m_fHiKeyTime));
    let zero: f64 = e.global(DOUBLE_ZERO);
    if x87_load32(span) == zero {
        e.set(this, C::m_fScaledTime, store_float(0.0));
    } else {
        let scaled = x87_quiet_bits(e.get(this, C::m_fScaledTime));
        let wrapped = e
            .call(TIME_MATH, &args![x87_load32(scaled), x87_load32(span)])
            .f64();
        let wrapped = x87_quiet_bits(store_float(wrapped));
        e.set(this, C::m_fScaledTime, wrapped);
        // FCOMP with 0.0, TEST AH,5 / JP: only a negative value moves up.
        if load(e, base + 0x28) < zero {
            let up = rounded(load(e, base + 0x28) + x87_m32(span));
            e.set(this, C::m_fScaledTime, store_float(up));
        }
    }
    if load(e, base + 0x48) == unset_time(e) {
        // FCOMP with 0.0, TEST AH,0x41 / JNZ.
        if load(e, base + 0x28) > zero {
            e.set(this, C::m_fLastScaledTime, store_float(0.0));
        } else {
            let scaled = x87_quiet_bits(e.get(this, C::m_fScaledTime));
            e.set(this, C::m_fLastScaledTime, scaled);
            return;
        }
    }
    let interpolator = e.call(GET_BIRTH_RATE_INTERPOLATOR, &args![this]).u32();
    let target = e.get(this, C::m_pkTarget);
    let age = x87_quiet_bits(e.mem.u32(target + 0xd4));
    let mut wrapped = false;
    // FCOMPP of m_fLastScaledTime against m_fScaledTime.
    let delta = if load(e, base + 0x48) < load(e, base + 0x28) {
        store_float(rounded(
            load(e, base + 0x28) - x87_m32(e.mem.u32(base + 0x48)),
        ))
    } else {
        let back = rounded(load(e, base + 0x18) - x87_m32(e.mem.u32(base + 0x48)));
        let sum = store_float(rounded(back + x87_m32(e.mem.u32(base + 0x28))));
        wrapped = true;
        sum
    };
    if interpolator != 0 {
        e.with_stack(4, |e, rate| {
            let target = e.get(this, C::m_pkTarget);
            let found = e
                .vcall(interpolator, 0x9c, &args![store_float(0.0), target, rate])
                .bool();
            if found {
                let end = if wrapped {
                    x87_quiet_bits(e.get(this, C::m_fHiKeyTime))
                } else {
                    x87_quiet_bits(e.get(this, C::m_fScaledTime))
                };
                let now = store_float(rounded(x87_load32(age) + x87_m32(delta)));
                let last = x87_quiet_bits(e.get(this, C::m_fLastScaledTime));
                let span = x87_quiet_bits(e.get(this, C::m_fHiKeyTime));
                let rate = x87_quiet_bits(e.mem.u32(rate.addr()));
                typed_call!(
                    FAMILY,
                    0x00c5_c790,
                    bs_psys_multi_target_emitter_ctlr_emit_particles(
                        e,
                        this,
                        f32::from_bits(x87_quiet_bits(now)),
                        f32::from_bits(end),
                        f32::from_bits(last),
                        0.0,
                        f32::from_bits(span),
                        f32::from_bits(rate)
                    )
                );
            }
        });
    }
    let scaled = x87_quiet_bits(e.get(this, C::m_fScaledTime));
    e.set(this, C::m_fLastScaledTime, scaled);
}

// Typed from 00c5c790
/// `BSPSysMultiTargetEmitterCtlr::EmitParticles` (Xbox PDB, matched by the
/// engine map; `thiscall`, six `float` words: the current age, the end,
/// last and low times, the span and the birth rate). With a master system,
/// a positive rate and `low < end`, `last < span`, `low < span`: the number
/// to emit is `rate * (min(end, span) - low)` less `rate * (last - low)`
/// (when `low <= last`), both truncated (`FISTP` toward zero) to 16 bits;
/// it is spread over the master system's active emitters (`min(count *
/// usMaxFullEmitters, count * active)` divided by the active count, capped
/// by the word at `011afa9c`; at least 1, then over all of them). Each
/// particle's age (`end - n / rate`) goes into `m_kParticleAges`
/// (`00c1c240`), then each emitter system from the master system's iterator
/// ([`fn_00c5ce40`]) that lacks bit 0 of +0x30 gets the emitter (vtable
/// +0xAC: set the system; +0x50 takes the system's `float` at +0x64) and
/// emits (vtable +0xA4 with the age, the per-emitter count and the ages);
/// the emitter's system and +0x50 value are put back at the end.
#[allow(clippy::too_many_arguments)]
pub fn bs_psys_multi_target_emitter_ctlr_emit_particles(
    e: &mut Engine,
    this: Ptr<BSPSysMultiTargetEmitterCtlr>,
    age: f32,
    end: f32,
    last: f32,
    low: f32,
    span: f32,
    rate: f32,
) {
    type C = BSPSysMultiTargetEmitterCtlr;
    let master = e.get(this, C::pMasterParticleSystem);
    if master == 0 {
        return;
    }
    let zero: f64 = e.global(DOUBLE_ZERO);
    let (end_v, last_v, low_v, span_v, rate_v) = (
        x87_load32(end.to_bits()),
        x87_load32(last.to_bits()),
        x87_load32(low.to_bits()),
        x87_load32(span.to_bits()),
        x87_load32(rate.to_bits()),
    );
    // Each FCOMP/FCOMPP with TEST AH,0x41 / JNZ (or TEST AH,5 / JP) leaves
    // only the strict ordered comparison going on.
    if !(rate_v > zero) || !(span_v > low_v) || !(low_v < end_v) || !(span_v > last_v) {
        return;
    }
    // TEST AH,1 / JNZ: `span < end` (or unordered) takes the span.
    let range = if span_v >= end_v {
        store_float(rounded(end_v - x87_m32(low.to_bits())))
    } else {
        store_float(rounded(span_v - x87_m32(low.to_bits())))
    };
    let mut done = store_float(0.0);
    // TEST AH,0x41 / JP: `low < last` or equal.
    if low_v <= last_v {
        done = store_float(rounded(last_v - x87_m32(low.to_bits())));
    }
    // BSMasterParticleSystem::usActiveEmitterObjCount (+0xB8).
    if e.mem.u16(master + 0xb8) == 0 {
        return;
    }
    let total = low_word(engine_core::x87::fistp_chop(rounded(
        rate_v * x87_m32(range),
    )));
    let mut emitted = low_word(engine_core::x87::fistp_chop(rounded(
        rate_v * x87_m32(done),
    )));
    let count = total.wrapping_sub(emitted);
    if count == 0 {
        return;
    }
    let master = e.get(this, C::pMasterParticleSystem);
    let mut emitters = e.mem.u16(master + 0xb8);
    let full = e.get(this, C::usMaxFullEmitters).wrapping_mul(count);
    let all = i32::from(count).wrapping_mul(i32::from(emitters));
    let limit = low_word(i32::from(full).min(all));
    let mut per_emitter = limit / emitters;
    let cap: u16 = e.global(MAX_PER_TARGET);
    if i32::from(per_emitter) > i32::from(cap) {
        per_emitter = cap;
    }
    if per_emitter == 0 {
        emitters = limit;
        per_emitter = 1;
    }
    // FLD1; FDIVRP (DE F1): ST(1) = ST(0) / ST(1), so 1 / rate.
    let step = store_float(rounded(1.0 / rate_v));
    e.set(this, C::m_kParticleAgesUsed, 0);
    e.with_stack(4, |e, particle_age| {
        let mut i: u16 = 0;
        while i < per_emitter {
            emitted = emitted.wrapping_add(1);
            let back = rounded(f64::from(emitted) * x87_m32(step));
            let value = rounded(x87_m32(range) - back);
            e.mem.set_u32(particle_age.addr(), store_float(value));
            e.call(AGES_ADD, &args![this.addr() + 0x50, particle_age]);
            i = i.wrapping_add(1);
        }
    });
    let emitter = e.get(this, C::m_pkModifier);
    let saved_system = e.mem.u32(emitter + 0x54);
    let saved_value = x87_quiet_bits(e.mem.u32(emitter + 0x50));
    while emitters > 0 {
        let master = e.get(this, C::pMasterParticleSystem);
        let system = typed_call!(FAMILY, 0x00c5_ce40, fn_00c5ce40(e, Ptr::new(master)));
        if system != 0 && e.mem.u32(system + 0x30) & 1 == 0 {
            e.vcall(emitter, 0xac, &args![system]);
            let value = x87_quiet_bits(e.mem.u32(system + 0x64));
            e.mem.set_u32(emitter + 0x50, value);
            let ages = e.get(this, C::m_kParticleAges);
            e.vcall(
                emitter,
                0xa4,
                &args![x87_quiet_bits(age.to_bits()), u32::from(per_emitter), ages],
            );
            emitters = emitters.wrapping_sub(1);
        }
    }
    e.vcall(emitter, 0xac, &args![saved_system]);
    e.mem.set_u32(emitter + 0x50, saved_value);
}

// Typed from 00c5cbb0
// Translation incomplete: 00c5cbb0 - the C++ exception unwinding frame (FS:[0], handler 00f2fd09) is not translated
/// The class's `CreateObject` (`cdecl`, no words; no Xbox PDB name): a
/// 0x64-byte block (`00aa13e0`) constructed by [`fn_00c5c400`], or null
/// when the allocation fails. The exception-unwinding frame is not
/// translated.
pub fn fn_00c5cbb0(e: &mut Engine) -> Ptr<BSPSysMultiTargetEmitterCtlr> {
    let block = e.call(NI_NEW, &args![0x64u32]).u32();
    if block != 0 {
        typed_call!(FAMILY, 0x00c5_c400, fn_00c5c400(e, Ptr::new(block)))
    } else {
        Ptr::new(0)
    }
}

// Typed from 00c5cc30
/// `BSPSysMultiTargetEmitterCtlr::LoadBinary` (Xbox PDB, matched by the
/// engine map; `thiscall`, one word: the stream):
/// `NiPSysEmitterCtlr::LoadBinary`, `usMaxFullEmitters` (at least 1) and the
/// master system's link id (`NiStream::ResolveLinkID`).
pub fn bs_psys_multi_target_emitter_ctlr_load_binary(
    e: &mut Engine,
    this: Ptr<BSPSysMultiTargetEmitterCtlr>,
    stream: Ptr,
) {
    e.call(EMITTER_CTLR_LOAD_BINARY, &args![this, stream]);
    e.call(STREAM_LOAD_SHORT, &args![stream, this.addr() + 0x60]);
    if e.get(this, BSPSysMultiTargetEmitterCtlr::usMaxFullEmitters) < 1 {
        e.set(this, BSPSysMultiTargetEmitterCtlr::usMaxFullEmitters, 1);
    }
    let link = e.call(STREAM_RESOLVE_LINK_ID, &args![stream]).u32();
    e.set(
        this,
        BSPSysMultiTargetEmitterCtlr::pMasterParticleSystem,
        link,
    );
}

// Typed from 00c5ce10
/// `BSPSysMultiTargetEmitterCtlr::_scalar_deleting_destructor_` (Xbox PDB,
/// matched by the engine map; `thiscall`, one word: flags): the destructor
/// ([`fn_00c5c440`]), then with flag bit 0 the 0x64-byte block is freed
/// (`00aa1460`). Returns `this`.
pub fn bs_psys_multi_target_emitter_ctlr_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<BSPSysMultiTargetEmitterCtlr>,
    flags: u32,
) -> Ptr<BSPSysMultiTargetEmitterCtlr> {
    typed_call!(FAMILY, 0x00c5_c440, fn_00c5c440(e, this));
    if flags & 1 != 0 {
        e.call(NI_DELETE, &args![this, 0x64u32]);
    }
    this
}

// Typed from 00c5ce40
/// The master particle system's next emitter object (`thiscall` on the
/// `BSMasterParticleSystem`; no Xbox PDB name): the item (+8) of the node at
/// `FirstEmitterObjIter` (+0xC0), which moves to the next node, back to the
/// list's head (+0xAC) at the end.
pub fn fn_00c5ce40(e: &mut Engine, master: Ptr) -> u32 {
    let iterator = master.addr() + 0xc0;
    let node = e.mem.u32(iterator);
    let item = node.wrapping_add(8);
    let next = e.mem.u32(node);
    e.mem.set_u32(iterator, next);
    let object = e.mem.u32(item);
    if e.mem.u32(iterator) == 0 {
        let head = e.mem.u32(master.addr() + 0xac);
        e.mem.set_u32(iterator, head);
    }
    object
}

// Typed from 00c1beb0
/// Resizes an `NiTSet<float, NiTMallocInterface<float>>` (`thiscall`, one
/// word: the new allocated count; the engine map's name for this body,
/// `NiTSet<..>::Add`, does not match it): unless the count is unchanged,
/// allocates `count` `float`s (none for 0; `00aa1070`), copies the used
/// ones (through the x87 stack), frees the old block (`00aa10f0`) and stores
/// the block (+0) and the count (+4).
pub fn fn_00c1beb0(e: &mut Engine, this: Ptr, count: u32) {
    let set = this.addr();
    if count == e.mem.u32(set + 4) {
        return;
    }
    let block = if count != 0 {
        let block = e.call(NI_ALLOC, &args![count.wrapping_mul(4)]).u32();
        let mut index = 0u32;
        if e.mem.u32(set + 8) > index {
            loop {
                let old = e.mem.u32(set);
                let value = x87_quiet_bits(e.mem.u32(old.wrapping_add(index.wrapping_mul(4))));
                index = index.wrapping_add(1);
                e.mem.set_u32(
                    block.wrapping_add(index.wrapping_mul(4)).wrapping_sub(4),
                    value,
                );
                if index >= e.mem.u32(set + 8) {
                    break;
                }
            }
        }
        block
    } else {
        0
    };
    let old = e.mem.u32(set);
    e.call(NI_FREE, &args![old]);
    e.mem.set_u32(set, block);
    e.mem.set_u32(set + 4, count);
}

/// `BSPSysMultiTargetEmitterCtlr` is 0x64 bytes.
const CONTROLLER_SIZE: u32 = 0x64;
/// `NiPSysEmitterCtlr`'s member copy (`00c1bd30`, `thiscall`, `(destination, cloning)`),
/// `ProcessClone` (`00c1bdc0`), `RegisterStreamables` (`00c1be10`), `SaveBinary`
/// (`00c1be40`), `IsEqual` (`00c1be60`) and `GetViewerStrings` (`00c1ce70`), the last five
/// `thiscall` with one word.
const EMITTER_CTLR_COPY_MEMBERS: u32 = 0x00c1_bd30;
const EMITTER_CTLR_PROCESS_CLONE: u32 = 0x00c1_bdc0;
const EMITTER_CTLR_REGISTER_STREAMABLES: u32 = 0x00c1_be10;
const EMITTER_CTLR_SAVE_BINARY: u32 = 0x00c1_be40;
const EMITTER_CTLR_IS_EQUAL: u32 = 0x00c1_be60;
const EMITTER_CTLR_GET_VIEWER_STRINGS: u32 = 0x00c1_ce70;
/// The cloning process's object map lookup (`00a53c30`, `thiscall` on the map, `(key,
/// &value)`); the map is the first word of the cloning process.
const CLONE_MAP_LOOKUP: u32 = 0x00a5_3c30;
/// `NiStreamSaveBinary<unsigned short>` (`00a303a0`, `cdecl`, `(stream, &value)`).
const STREAM_SAVE_SHORT: u32 = 0x00a3_03a0;
/// `NiGetViewerString` (`00a7d330`, `(name)`), its `(label, pointer)` form `00a7d5a0` and
/// its `(label, unsigned short)` form `00a7d490` (all `cdecl`), and the viewer-string
/// array's add (`0096a610`, `thiscall`, `(&string)`).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_POINTER: u32 = 0x00a7_d5a0;
const NI_GET_VIEWER_STRING_SHORT: u32 = 0x00a7_d490;
const VIEWER_STRINGS_ADD: u32 = 0x0096_a610;
/// The class's `ms_RTTI` (its first word is the class name), and the labels `"Master
/// Particle System"` and `"Max Full Emitters"`.
const RTTI: u32 = 0x0120_3340;
const MASTER_LABEL: u32 = 0x010c_2e5c;
const MAX_FULL_EMITTERS_LABEL: u32 = 0x010c_2e48;

// Typed from 00c5ca90
// Translation incomplete: 00c5ca90 - the C++ exception-unwinding frame (FS:[0] chain, handler at 00f2fcdf, state variable) is not translated
/// `BSPSysMultiTargetEmitterCtlr::CreateClone` (Xbox PDB, engine map): allocates 0x64
/// bytes, constructs a controller in it when that succeeds (`00c5c400`), copies the
/// members into it (`00c5cb20`; into address 0 when the allocation failed) and returns it.
pub fn bs_psys_multi_target_emitter_ctlr_create_clone(
    e: &mut Engine,
    this: Ptr<BSPSysMultiTargetEmitterCtlr>,
    cloning: u32,
) -> Ptr<BSPSysMultiTargetEmitterCtlr> {
    let block = e.call(NI_NEW, &args![CONTROLLER_SIZE]).u32();
    let clone = if block == 0 {
        Ptr::new(0)
    } else {
        typed_call!(FAMILY, 0x00c5_c400, fn_00c5c400(e, Ptr::new(block)))
    };
    typed_call!(FAMILY, 0x00c5_cb20, fn_00c5cb20(e, this, clone, cloning));
    clone
}

// Typed from 00c5cb20
/// Unnamed in the engine map (`thiscall`, `(destination, cloning)`, the member copy
/// `CreateClone` uses): `NiPSysEmitterCtlr`'s member copy (`00c1bd30`), then
/// `usMaxFullEmitters` copied (the master system is not).
pub fn fn_00c5cb20(
    e: &mut Engine,
    this: Ptr<BSPSysMultiTargetEmitterCtlr>,
    destination: Ptr<BSPSysMultiTargetEmitterCtlr>,
    cloning: u32,
) {
    e.call(
        EMITTER_CTLR_COPY_MEMBERS,
        &args![this, destination, cloning],
    );
    let most = e.get(this, BSPSysMultiTargetEmitterCtlr::usMaxFullEmitters);
    e.set(
        destination,
        BSPSysMultiTargetEmitterCtlr::usMaxFullEmitters,
        most,
    );
}

// Typed from 00c5cb50
/// `BSPSysMultiTargetEmitterCtlr::ProcessClone` (Xbox PDB, engine map):
/// `NiPSysEmitterCtlr::ProcessClone`, then through the cloning process's object map
/// (`00a53c30`, one local starting at 0) the clone of this controller and, into the same
/// local, the clone of the master system, which the controller's clone takes as its
/// master. A master without a clone leaves the local holding the controller's clone.
pub fn bs_psys_multi_target_emitter_ctlr_process_clone(
    e: &mut Engine,
    this: Ptr<BSPSysMultiTargetEmitterCtlr>,
    cloning: u32,
) {
    e.call(EMITTER_CTLR_PROCESS_CLONE, &args![this, cloning]);
    e.with_stack(4, |e, found| {
        e.mem.set_u32(found.addr(), 0);
        let map = e.mem.u32(cloning);
        e.call(CLONE_MAP_LOOKUP, &args![map, this, found]);
        let clone = e.mem.u32(found.addr());
        let master = e.get(this, BSPSysMultiTargetEmitterCtlr::pMasterParticleSystem);
        let map = e.mem.u32(cloning);
        e.call(CLONE_MAP_LOOKUP, &args![map, master, found]);
        let master_clone = e.mem.u32(found.addr());
        e.set(
            Ptr::<BSPSysMultiTargetEmitterCtlr>::new(clone),
            BSPSysMultiTargetEmitterCtlr::pMasterParticleSystem,
            master_clone,
        );
    });
}

// Typed from 00c5ccb0
/// `BSPSysMultiTargetEmitterCtlr::RegisterStreamables` (Xbox PDB, engine map): whether
/// `NiPSysEmitterCtlr::RegisterStreamables` succeeded.
pub fn bs_psys_multi_target_emitter_ctlr_register_streamables(
    e: &mut Engine,
    this: Ptr<BSPSysMultiTargetEmitterCtlr>,
    stream: Ptr,
) -> bool {
    e.call(EMITTER_CTLR_REGISTER_STREAMABLES, &args![this, stream])
        .u8()
        != 0
}

// Typed from 00c5cce0
/// `BSPSysMultiTargetEmitterCtlr::SaveBinary` (Xbox PDB, engine map):
/// `NiPSysEmitterCtlr::SaveBinary`, `usMaxFullEmitters` (`00a303a0`), then the master
/// system's link (the stream's vtable slot 0x30).
pub fn bs_psys_multi_target_emitter_ctlr_save_binary(
    e: &mut Engine,
    this: Ptr<BSPSysMultiTargetEmitterCtlr>,
    stream: Ptr,
) {
    e.call(EMITTER_CTLR_SAVE_BINARY, &args![this, stream]);
    e.call(
        STREAM_SAVE_SHORT,
        &args![stream, this.addr().wrapping_add(0x60)],
    );
    let master = e.get(this, BSPSysMultiTargetEmitterCtlr::pMasterParticleSystem);
    e.vcall(stream.addr(), 0x30, &args![master]);
}

// Typed from 00c5cd20
/// `BSPSysMultiTargetEmitterCtlr::IsEqual` (Xbox PDB, engine map):
/// `NiPSysEmitterCtlr::IsEqual`, and when that holds, whether the master systems and
/// `usMaxFullEmitters` are equal.
pub fn bs_psys_multi_target_emitter_ctlr_is_equal(
    e: &mut Engine,
    this: Ptr<BSPSysMultiTargetEmitterCtlr>,
    other: Ptr<BSPSysMultiTargetEmitterCtlr>,
) -> bool {
    if e.call(EMITTER_CTLR_IS_EQUAL, &args![this, other]).u8() == 0 {
        return false;
    }
    e.get(this, BSPSysMultiTargetEmitterCtlr::pMasterParticleSystem)
        == e.get(other, BSPSysMultiTargetEmitterCtlr::pMasterParticleSystem)
        && e.get(this, BSPSysMultiTargetEmitterCtlr::usMaxFullEmitters)
            == e.get(other, BSPSysMultiTargetEmitterCtlr::usMaxFullEmitters)
}

// Typed from 00c5cd80
/// `BSPSysMultiTargetEmitterCtlr::GetViewerStrings` (Xbox PDB, engine map):
/// `NiPSysEmitterCtlr::GetViewerStrings`, then the class name, `"Master Particle System"`
/// with the master system and `"Max Full Emitters"` with `usMaxFullEmitters`, each added to
/// the list.
pub fn bs_psys_multi_target_emitter_ctlr_get_viewer_strings(
    e: &mut Engine,
    this: Ptr<BSPSysMultiTargetEmitterCtlr>,
    strings: Ptr,
) {
    e.call(EMITTER_CTLR_GET_VIEWER_STRINGS, &args![this, strings]);
    e.with_stack(0xc, |e, slots| {
        let name = e.global::<u32>(RTTI);
        let text = e.call(NI_GET_VIEWER_STRING, &args![name]).u32();
        let slot = slots.addr().wrapping_add(8);
        e.mem.set_u32(slot, text);
        e.call(VIEWER_STRINGS_ADD, &args![strings, slot]);
        let master = e.get(this, BSPSysMultiTargetEmitterCtlr::pMasterParticleSystem);
        let text = e
            .call(NI_GET_VIEWER_STRING_POINTER, &args![MASTER_LABEL, master])
            .u32();
        let slot = slots.addr().wrapping_add(4);
        e.mem.set_u32(slot, text);
        e.call(VIEWER_STRINGS_ADD, &args![strings, slot]);
        let most = u32::from(e.get(this, BSPSysMultiTargetEmitterCtlr::usMaxFullEmitters));
        let text = e
            .call(
                NI_GET_VIEWER_STRING_SHORT,
                &args![MAX_FULL_EMITTERS_LABEL, most],
            )
            .u32();
        e.mem.set_u32(slots.addr(), text);
        e.call(VIEWER_STRINGS_ADD, &args![strings, slots]);
    });
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}

#[allow(clippy::cast_possible_truncation)]
fn low_word(v: i32) -> u16 {
    v as u16
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00c5_ca90,
            bs_psys_multi_target_emitter_ctlr_create_clone(
                Ptr<BSPSysMultiTargetEmitterCtlr>,
                u32,
            )
                -> Ptr<BSPSysMultiTargetEmitterCtlr>
        ),
        entry!(
            0x00c5_cb20,
            fn_00c5cb20(Ptr<BSPSysMultiTargetEmitterCtlr>, Ptr<BSPSysMultiTargetEmitterCtlr>, u32)
        ),
        entry!(
            0x00c5_cb50,
            bs_psys_multi_target_emitter_ctlr_process_clone(Ptr<BSPSysMultiTargetEmitterCtlr>, u32)
        ),
        entry!(
            0x00c5_ccb0,
            bs_psys_multi_target_emitter_ctlr_register_streamables(
                Ptr<BSPSysMultiTargetEmitterCtlr>,
                Ptr,
            ) -> bool
        ),
        entry!(
            0x00c5_cce0,
            bs_psys_multi_target_emitter_ctlr_save_binary(Ptr<BSPSysMultiTargetEmitterCtlr>, Ptr)
        ),
        entry!(
            0x00c5_cd20,
            bs_psys_multi_target_emitter_ctlr_is_equal(
                Ptr<BSPSysMultiTargetEmitterCtlr>,
                Ptr<BSPSysMultiTargetEmitterCtlr>,
            ) -> bool
        ),
        entry!(
            0x00c5_cd80,
            bs_psys_multi_target_emitter_ctlr_get_viewer_strings(
                Ptr<BSPSysMultiTargetEmitterCtlr>,
                Ptr,
            )
        ),
        entry!(0x00c5_cea0, fn_00c5cea0(Ptr)-> u32),
        entry!(
            0x00c5_cc90,
            bs_psys_multi_target_emitter_ctlr_link_object(Ptr, Ptr)
        ),
        entry!(
            0x00c5_c400,
            fn_00c5c400(Ptr<BSPSysMultiTargetEmitterCtlr>) -> Ptr<BSPSysMultiTargetEmitterCtlr>
        ),
        entry!(0x00c5_c440, fn_00c5c440(Ptr<BSPSysMultiTargetEmitterCtlr>)),
        entry!(
            0x00c5_c470,
            bs_psys_multi_target_emitter_ctlr_update(Ptr<BSPSysMultiTargetEmitterCtlr>, Ptr)
        ),
        entry!(
            0x00c5_c790,
            bs_psys_multi_target_emitter_ctlr_emit_particles(
                Ptr<BSPSysMultiTargetEmitterCtlr>,
                f32,
                f32,
                f32,
                f32,
                f32,
                f32,
            )
        ),
        entry!(0x00c5_cbb0, fn_00c5cbb0()-> Ptr<BSPSysMultiTargetEmitterCtlr>),
        entry!(
            0x00c5_cc30,
            bs_psys_multi_target_emitter_ctlr_load_binary(Ptr<BSPSysMultiTargetEmitterCtlr>, Ptr)
        ),
        entry!(
            0x00c5_ce10,
            bs_psys_multi_target_emitter_ctlr_scalar_deleting_destructor(
                Ptr<BSPSysMultiTargetEmitterCtlr>,
                u32,
            ) -> Ptr<
                BSPSysMultiTargetEmitterCtlr,
            >
        ),
        entry!(0x00c5_ce40, fn_00c5ce40(Ptr)-> u32),
        entry!(0x00c1_beb0, fn_00c1beb0(Ptr, u32)),
    ]
}
