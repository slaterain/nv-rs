//! A face geometry's morphs over its locked vertex array: the base offsets copied in, then each
//! morph added with its weight. The locked array is a strided cursor `{base, stride, packed}` (the
//! geometry data's lock, `00a67410`, fills it); a vertex is three floats at `base + index * stride`.
//!
//! Native floats: every result here is one operation on two floats, stored as a float (the point's
//! scale `0045bb20`, add `0063c8a0` and difference `00439ef0`), so it is plain `f32` on every thread
//! (the same float the exe stores at either precision; see [`super`]).
//!
//! Beside them (fgJ) the classes that hold the morphs: `BSFaceGenMorph` and its two kinds
//! (`BSFaceGenMorphDifferential`: offsets +4, count +8; `BSFaceGenMorphStatistical`: indices +4,
//! count +8, first basis row +0xc), their constructors and destructors; `BSFaceGenMorphData` and
//! its head (four morph tables by name, +8..+0x14) and hair (one morph, +8) kinds, which sort a
//! FaceGen model's morph collections into those tables when a head is made; the morph extra data
//! (`BSFaceGenBaseMorphExtraData`: the base offsets +0xc, their count +0x10, the vertex count
//! +0x14) that the base copy reads; the collections' entry and size getters; and the `"FOD"` name
//! the extra data is found by. These copy words and pointers only: the coordinates go through
//! `FLD`/`FSTP` pairs (a signalling NaN quieted) as the exe passes them.

use super::{model_files, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// The object's geometry data (`005495f0`), called once a morph, whose vertex count the morph reads
/// in place (`004a8ae0`, `AX`: the data's 16-bit word at +8, [`DATA_VERTEX_COUNT`]). The locked
/// array's start into a cursor (`00a67410`: data; cursor).
const OBJECT_GEOMETRY: u32 = 0x0054_95f0;
const GEOMETRY_BEGIN: u32 = 0x00a6_7410;
/// The morph extra data (`NiObjectNET::GetExtraData`, `00a5bdd0`, by address as `00653430` calls
/// it) with the extra data's name (`00653460`, the word at `011d5b8c`), the data's test
/// (`0049ec60`) and `MarkAsChanged` (`00a67090`).
const GET_EXTRA_DATA: u32 = 0x00a5_bdd0;
const EXTRA_DATA_NAME: u32 = 0x011d_5b8c;
const HAS_DATA: u32 = 0x0049_ec60;
const MARK_AS_CHANGED: u32 = 0x00a6_7090;
/// The geometry's data pointer (+0xb8) and the data's 16-bit vertex count (+8): what the face's
/// vertex count (`00456650`) reads, which the base copy asks before every vertex.
const GEOMETRY_DATA: u32 = 0xb8;
const DATA_VERTEX_COUNT: u32 = 0x8;

/// `BSFaceGenMorph::ApplyMorph`'s weight test: above 0.0 and not above 1.0, as the exe compares the
/// float with its doubles (`01012060`, `01012070`; a NaN passes, as there).
#[inline(always)]
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the exe.
fn weight_in_range(weight: f32) -> bool {
    !(weight <= 0.0) && !(weight > 1.0)
}

/// The point at `at`.
#[inline(always)]
fn point_at(e: &Engine, at: u32) -> [f32; 3] {
    [
        e.mem.f32(at),
        e.mem.f32(at.wrapping_add(4)),
        e.mem.f32(at.wrapping_add(8)),
    ]
}

/// `point += offset * weight`, each axis: the product stored as a float (`0045bb20`), then the
/// sum (`0063c8a0`), written back at `at`.
#[inline(always)]
fn add_scaled(e: &mut Engine, at: u32, offset: [f32; 3], weight: f32) {
    let point = point_at(e, at);
    for ((p, o), k) in point.iter().zip(offset).zip(0u32..) {
        let sum = p + weight * o;
        e.mem.set_f32(at.wrapping_add(4 * k), sum);
    }
}

/// The locked vertex array of a geometry data: its start and stride (`00a67410` into a zeroed
/// cursor on the guest stack, as the exe's cursor constructor `00534550` leaves it; the lock
/// writes nothing while the buffers are not locked).
fn locked_array(e: &mut Engine, geometry: u32) -> (u32, u32) {
    e.with_stack(0xc, |e, cursor| {
        let c = cursor.addr();
        for k in 0..3u32 {
            e.mem.set_u32(c + 4 * k, 0);
        }
        e.call(GEOMETRY_BEGIN, &args![geometry, c]);
        (e.mem.u32(c), e.mem.u32(c + 4))
    })
}

// Typed from 00660860
/// `BSFaceGenMorphDifferential::ApplyMorph` (`thiscall(morph, object, unused, weight)`, `RET 0xc`):
/// with an object and a weight in range, each of the first `min(vertex count, morph count)`
/// vertices of the object's locked array gets `weight` times its offset (the morph's array at +4,
/// 12 bytes each; its count at +8) added.
pub fn differential_apply(e: &mut Engine, this: Ptr, object: u32, _unused: u32, weight: f32) {
    if object == 0 || !weight_in_range(weight) {
        return;
    }
    let geometry = e.call(OBJECT_GEOMETRY, &args![object]).u32();
    let (mut at, stride) = locked_array(e, geometry);
    let count = e.mem.u32(this.addr().wrapping_add(8));
    let vertices = u32::from(e.mem.u16(geometry.wrapping_add(DATA_VERTEX_COUNT)));
    let n = vertices.min(count);
    let mut offset = e.mem.u32(this.addr().wrapping_add(4));
    for _ in 0..n {
        let delta = point_at(e, offset);
        add_scaled(e, at, delta, weight);
        at = at.wrapping_add(stride);
        offset = offset.wrapping_add(0xc);
    }
}

// Typed from 00660a90
/// `BSFaceGenMorphStatistical::ApplyMorph` (`thiscall(morph, object, base, weight)`, `RET 0xc`):
/// with an object, a weight in range and a basis (the base's word +0xc), each indexed vertex (the
/// morph's index array at +4, its count at +8, read again each step) moves by `weight` times the
/// difference between basis row `first + i` (the morph's +0xc) and the vertex's own row.
pub fn statistical_apply(e: &mut Engine, this: Ptr, object: u32, base: u32, weight: f32) {
    if object == 0 || !weight_in_range(weight) {
        return;
    }
    if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, base)) == 0 {
        return;
    }
    let basis = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, base));
    let geometry = e.call(OBJECT_GEOMETRY, &args![object]).u32();
    let (start, stride) = locked_array(e, geometry);
    // The data's vertex count (+8, 16 bits), read in place: an index past it is a vertex the base
    // copy does not reset, so a head with one is never left out by the exact skip.
    let vertices = u32::from(e.mem.u16(geometry.wrapping_add(8)));
    let t = this.addr();
    let mut i = 0u32;
    while i < e.mem.u32(t.wrapping_add(8)) {
        let indices = e.mem.u32(t.wrapping_add(4));
        let index = e.mem.u32(indices.wrapping_add(i.wrapping_mul(4)));
        // A vertex past the count, which the base copy does not reset: this head is never left out.
        if index >= vertices {
            super::apply::skip::note_past_count();
        }
        let at = start.wrapping_add(index.wrapping_mul(stride));
        let row = e
            .mem
            .u32(t.wrapping_add(0xc))
            .wrapping_add(i)
            .wrapping_mul(0xc)
            .wrapping_add(basis);
        let own = index.wrapping_mul(0xc).wrapping_add(basis);
        // The difference (`00439ef0`), each axis stored as a float.
        let (r, o) = (point_at(e, row), point_at(e, own));
        let difference = [r[0] - o[0], r[1] - o[1], r[2] - o[2]];
        add_scaled(e, at, difference, weight);
        i += 1;
    }
}

// Typed from 00653340
/// The base copy (cdecl(geometry, cursor)): with the geometry's morph extra data and a cursor whose
/// first word is set, the extra data's offsets (its word +0xc, 12 bytes each) are copied into the
/// cursor's vertices, one a stride, for the geometry's vertex count (`00456650`: the data's 16-bit
/// count, read in place); a geometry with data (`0049ec60`) then has it marked changed
/// (`MarkAsChanged` with 1).
pub fn copy_base(e: &mut Engine, geometry: u32, cursor: u32) {
    if geometry == 0 {
        return;
    }
    let name = typed_call!(FAMILY, 0x0065_3460, model_files::extra_data_name(e));
    let extra = e.call(GET_EXTRA_DATA, &args![geometry, name]).u32();
    if extra == 0 {
        return;
    }
    let mut at = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, cursor));
    if at == 0 {
        return;
    }
    let stride = e.mem.u32(cursor.wrapping_add(4));
    let mut offset = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, extra));
    let data = e.mem.u32(geometry.wrapping_add(GEOMETRY_DATA));
    let count = u32::from(e.mem.u16(data.wrapping_add(DATA_VERTEX_COUNT)));
    for _ in 0..count {
        for k in 0..3u32 {
            let w = e.mem.u32(offset.wrapping_add(4 * k));
            e.mem.set_u32(at.wrapping_add(4 * k), w);
        }
        at = at.wrapping_add(stride);
        offset = offset.wrapping_add(0xc);
    }
    if e.call(HAS_DATA, &args![geometry]).u32() != 0 {
        let data = e.call(OBJECT_GEOMETRY, &args![geometry]).u32();
        e.call(MARK_AS_CHANGED, &args![data, 1u32]);
    }
}

/// The morphs' vtables: `BSFaceGenMorph`, `BSFaceGenMorphDifferential`, `BSFaceGenMorphStatistical`.
const MORPH_VTABLE: u32 = 0x0106_5cb8;
const DIFFERENTIAL_VTABLE: u32 = 0x0106_5cc4;
const STATISTICAL_VTABLE: u32 = 0x0106_5cd0;
/// The morph data's vtables: `BSFaceGenMorphData`, its head and hair kinds, and
/// `BSFaceGenBaseMorphExtraData`'s.
const MORPH_DATA_VTABLE: u32 = 0x0106_5f04;
const MORPH_DATA_HEAD_VTABLE: u32 = 0x0106_5eb4;
const MORPH_DATA_HAIR_VTABLE: u32 = 0x0106_5f5c;
const BASE_MORPH_EXTRA_DATA_VTABLE: u32 = 0x0106_5fac;
/// The RTTI records the four `GetRTTI` bodies answer: the morph data's, the head's, the hair's and
/// the extra data's.
const MORPH_DATA_RTTI: u32 = 0x011d_5b94;
const MORPH_DATA_HEAD_RTTI: u32 = 0x011d_5bb8;
const MORPH_DATA_HAIR_RTTI: u32 = 0x011d_5ba8;
const BASE_MORPH_EXTRA_DATA_RTTI: u32 = 0x011d_5ba0;
/// `operator new` and `operator delete` (`00401000`, `00401030`), the Gamebryo sized delete
/// (`00aa1460`), the `memset` and `memcpy` wrappers (`00403d30`, `00401460`), the
/// `_vector constructor iterator` (`00401050`) with `NiPoint3`'s constructor it is given
/// (`006815c0`), and the CRT's invalid-index report (`00ec7c56`).
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const MEMSET: u32 = 0x0040_3d30;
const MEMCPY: u32 = 0x0040_1460;
const VECTOR_CONSTRUCT: u32 = 0x0040_1050;
const POINT_CONSTRUCT: u32 = 0x0068_15c0;
const INVALID_INDEX: u32 = 0x00ec_7c56;
/// The morph data's base constructor and destructor bodies (`004968b0`, `00496910`) and the extra
/// data's (`00a7b440` with its name, from `00653460`, and `00a7b300`).
const MORPH_DATA_BASE_CONSTRUCT: u32 = 0x0049_68b0;
const MORPH_DATA_BASE_DESTRUCT: u32 = 0x0049_6910;
const EXTRA_DATA_BASE_CONSTRUCT: u32 = 0x00a7_b440;
const EXTRA_DATA_BASE_DESTRUCT: u32 = 0x00a7_b300;
/// The custom morph names (`char *[]`, `0119b49c`).
const CUSTOM_MORPH_NAMES: u32 = 0x0119_b49c;
/// The statistical collection's size (`0065cc30`), an entry's name (`0044a560`), a differential
/// entry's vertex list (+0x1c: its count `0065c700` and vertex `0065c720`), a statistical entry's
/// index list (+0x20: its count `00662820` and index `006578b0`) and basis (+0x1c).
const STATISTICAL_COUNT: u32 = 0x0065_cc30;
const ENTRY_NAME: u32 = 0x0044_a560;
const VERTEX_COUNT: u32 = 0x0065_c700;
const VERTEX_AT: u32 = 0x0065_c720;
const INDEX_COUNT: u32 = 0x0066_2820;
const INDEX_AT: u32 = 0x0065_78b0;
/// The names: expressions, modifiers and phonemes (`005dd830`, `005dd840`, `005dd850`), the
/// compare (`00404dc0`, 0 when equal), `"HairMorph"`, a name's text (`00464f30`) and the log print
/// (`005b5e40`).
const EXPRESSION_NAME: u32 = 0x005d_d830;
const MODIFIER_NAME: u32 = 0x005d_d840;
const PHONEME_NAME: u32 = 0x005d_d850;
const NAME_COMPARE: u32 = 0x0040_4dc0;
const HAIR_MORPH_NAME: u32 = 0x0106_5f4c;
const NAME_TEXT: u32 = 0x0046_4f30;
const PRINT: u32 = 0x005b_5e40;
/// The head's four tables (offset, slots, bytes, the `"MODELS: Statistical and Differential FaceGen
/// morphs found for ..."` message): expressions, modifiers, phonemes and the custom morph.
const CATEGORIES: [(u32, u32, u32, u32); 4] = [
    (0x8, 15, 0x3c, 0x0106_5e40),
    (0xc, 17, 0x44, 0x0106_5dd0),
    (0x10, 16, 0x40, 0x0106_5d60),
    (0x14, 1, 0x4, 0x0106_5ce8),
];
/// A morph's deleting destructor (slot 0) and `ApplyMorph` (slot +4).
const SLOT_DELETE: u32 = 0x0;
const SLOT_APPLY_MORPH: u32 = 0x4;
/// The extra data's geometry callees: the lock test (`00a67360` with 1), the unlock (`00a673d0`),
/// the cursor's constructor (`00534550`), read (`00656fd0`) and step (`00657be0`), and the object's
/// vertex count (`00456650`).
const GEOMETRY_LOCK: u32 = 0x00a6_7360;
const GEOMETRY_UNLOCK: u32 = 0x00a6_73d0;
const CURSOR_CONSTRUCT: u32 = 0x0053_4550;
const CURSOR_READ: u32 = 0x0065_6fd0;
const CURSOR_NEXT: u32 = 0x0065_7be0;
const OBJECT_VERTEX_COUNT: u32 = 0x0045_6650;
/// `"FOD"` (`0105f3c0`), the name object's constructor (`00438170`) and deleting destructor
/// (`004b9900`).
const FOD_TEXT: u32 = 0x0105_f3c0;
const NAME_CONSTRUCT: u32 = 0x0043_8170;
const NAME_DELETING_DESTRUCTOR: u32 = 0x004b_9900;

// Typed from 00660690
/// `BSFaceGenMorph`'s constructor body (`thiscall`): its vtable. Answers `this`.
pub fn morph_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), MORPH_VTABLE);
    this
}

// Typed from 006606e0
/// `BSFaceGenMorph`'s destructor body (`thiscall`): its vtable.
pub fn morph_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), MORPH_VTABLE);
}

// Typed from 006606b0
/// `BSFaceGenMorph::_scalar_deleting_destructor_` (Xbox PDB; one word: flags): the destructor body,
/// then `operator delete` when bit 0 of `flags` is set. Answers `this`.
pub fn morph_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0066_06e0, morph_destruct(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

/// A new array of `count` `NiPoint3`s (`operator new` of 12 each, then the vector constructor), or
/// null when the allocation fails.
fn new_points(e: &mut Engine, count: u32) -> u32 {
    let size = count.saturating_mul(0xc);
    let block = e.call(OPERATOR_NEW, &args![size]).u32();
    if block != 0 {
        e.call(
            VECTOR_CONSTRUCT,
            &args![block, 0xcu32, count, POINT_CONSTRUCT],
        );
    }
    block
}

// Typed from 00660700
/// `BSFaceGenMorphDifferential`'s constructor (`thiscall`, one word: the count): the base, the
/// vtable, the count (+8) and, for a count, an array of that many `NiPoint3`s (+4; null when the
/// allocation fails or for no count). Answers `this`.
pub fn differential_construct(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    let t = this.addr();
    typed_call!(FAMILY, 0x0066_0690, morph_construct(e, this));
    e.mem.set_u32(t, DIFFERENTIAL_VTABLE);
    e.mem.set_u32(t.wrapping_add(8), count);
    let array = if count == 0 { 0 } else { new_points(e, count) };
    e.mem.set_u32(t.wrapping_add(4), array);
    this
}

// Typed from 00660820
/// `BSFaceGenMorphDifferential`'s destructor body (`thiscall`): the vtable, the offset array freed
/// when set, then the `BSFaceGenMorph` part.
pub fn differential_destruct(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t, DIFFERENTIAL_VTABLE);
    let array = e.mem.u32(t.wrapping_add(4));
    if array != 0 {
        e.call(OPERATOR_DELETE, &args![array]);
    }
    typed_call!(FAMILY, 0x0066_06e0, morph_destruct(e, this));
}

// Typed from 006607f0
/// `BSFaceGenMorphDifferential::_scalar_deleting_destructor_` (Xbox PDB; one word: flags). Answers
/// `this`.
pub fn differential_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0066_0820, differential_destruct(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00660940
/// The smaller of a 16-bit `a` (zero-extended) and `b` (cdecl, unsigned).
pub fn min_count(_e: &mut Engine, a: u16, b: u32) -> u32 {
    u32::from(a).min(b)
}

// Typed from 00660970
/// `BSFaceGenMorphStatistical`'s constructor (`thiscall`, two words: the count and the basis): the
/// base, the vtable, the count (+8), the basis (+0xc) and, for a count, an index array of that many
/// words (+4, `operator new`; null for no count). Answers `this`.
pub fn statistical_construct(e: &mut Engine, this: Ptr, count: u32, basis: u32) -> Ptr {
    let t = this.addr();
    typed_call!(FAMILY, 0x0066_0690, morph_construct(e, this));
    e.mem.set_u32(t, STATISTICAL_VTABLE);
    e.mem.set_u32(t.wrapping_add(8), count);
    e.mem.set_u32(t.wrapping_add(0xc), basis);
    let array = if count == 0 {
        0
    } else {
        let size = count.saturating_mul(4);
        e.call(OPERATOR_NEW, &args![size]).u32()
    };
    e.mem.set_u32(t.wrapping_add(4), array);
    this
}

// Typed from 00660a50
/// `BSFaceGenMorphStatistical`'s destructor body (`thiscall`): the vtable, the index array freed
/// when set, then the `BSFaceGenMorph` part.
pub fn statistical_destruct(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t, STATISTICAL_VTABLE);
    let array = e.mem.u32(t.wrapping_add(4));
    if array != 0 {
        e.call(OPERATOR_DELETE, &args![array]);
    }
    typed_call!(FAMILY, 0x0066_06e0, morph_destruct(e, this));
}

// Typed from 00660a20
/// `BSFaceGenMorphStatistical::_scalar_deleting_destructor_` (Xbox PDB; one word: flags). Answers
/// `this`.
pub fn statistical_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0066_0a50, statistical_destruct(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00661d10
/// `BSFaceGenMorphData`'s constructor body (`thiscall`): the base constructor (`004968b0`) and the
/// vtable. Answers `this`.
pub fn data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(MORPH_DATA_BASE_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), MORPH_DATA_VTABLE);
    this
}

// Typed from 00661d40
/// `BSFaceGenMorphData`'s destructor body (`thiscall`): the vtable, then the base destructor body
/// (`00496910`).
pub fn data_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), MORPH_DATA_VTABLE);
    e.call(MORPH_DATA_BASE_DESTRUCT, &args![this]);
}

// Typed from 00661d60
/// `BSFaceGenMorphData`'s scalar deleting destructor (one word: flags): the destructor body, then
/// the sized delete of 8 bytes when bit 0 of `flags` is set. Answers `this`.
pub fn data_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0066_1d40, data_destruct(e, this));
    if flags & 1 != 0 {
        e.call(NI_SIZED_DELETE, &args![this, 0x8u32]);
    }
    this
}

// Typed from 00661d30
/// `BSFaceGenMorphData::GetRTTI` (`thiscall`, no words): `011d5b94`.
pub fn data_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    MORPH_DATA_RTTI
}

// Typed from 00661d90
/// `BSFaceGenMorphDataHead::GetRTTI` (`thiscall`, no words): `011d5bb8`.
pub fn head_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    MORPH_DATA_HEAD_RTTI
}

// Typed from 00662390
/// `BSFaceGenMorphDataHair::GetRTTI` (`thiscall`, no words): `011d5ba8`.
pub fn hair_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    MORPH_DATA_HAIR_RTTI
}

// Typed from 006626e0
/// `BSFaceGenBaseMorphExtraData::GetRTTI` (`thiscall`, no words): `011d5ba0`.
pub fn extra_data_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    BASE_MORPH_EXTRA_DATA_RTTI
}

// Typed from 00661da0
/// The custom morph name `index` (cdecl): entry `index` of the name table at `0119b49c`, read
/// without a bounds check as the exe reads it.
pub fn custom_morph_name(e: &mut Engine, index: u32) -> u32 {
    e.mem
        .u32(CUSTOM_MORPH_NAMES.wrapping_add(index.wrapping_mul(4)))
}

// Typed from 00662840
/// A differential morph collection's size (`thiscall`): the 0x34-byte elements between the begin
/// (+0xc) and end (+0x10) pointers, a signed division truncating toward zero (`IDIV`).
pub fn differential_count(e: &mut Engine, this: Ptr) -> i32 {
    let begin = e.mem.u32(this.addr().wrapping_add(0xc));
    let end = e.mem.u32(this.addr().wrapping_add(0x10));
    end.wrapping_sub(begin) as i32 / 0x34
}

// Typed from 00662860
/// Entry `index` of a differential morph collection (0x34 bytes each, the array at +0xc): an index
/// at or past the count (`00662840`, compared unsigned) is reported to the CRT (`00ec7c56`) and the
/// address answered anyway.
pub fn differential_entry(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let count = typed_call!(FAMILY, 0x0066_2840, differential_count(e, this)) as u32;
    if index >= count {
        e.call(INVALID_INDEX, &[]);
    }
    index
        .wrapping_mul(0x34)
        .wrapping_add(e.mem.u32(this.addr().wrapping_add(0xc)))
}

// Typed from 00662890
/// Entry `index` of a statistical morph collection (0x38 bytes each, the array at +0xc): an index
/// at or past the count (`0065cc30`) is reported to the CRT (`00ec7c56`) and the address answered
/// anyway.
pub fn statistical_entry(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let count = e.call(STATISTICAL_COUNT, &args![this]).u32();
    if index >= count {
        e.call(INVALID_INDEX, &[]);
    }
    index
        .wrapping_mul(0x38)
        .wrapping_add(e.mem.u32(this.addr().wrapping_add(0xc)))
}

/// Name `slot` of the head's table `category` (0 expressions, 1 modifiers, 2 phonemes, 3 the custom
/// morph).
fn category_name(e: &mut Engine, category: usize, slot: u32) -> u32 {
    match category {
        0 => e.call(EXPRESSION_NAME, &args![slot]).u32(),
        1 => e.call(MODIFIER_NAME, &args![slot]).u32(),
        2 => e.call(PHONEME_NAME, &args![slot]).u32(),
        _ => typed_call!(FAMILY, 0x0066_1da0, custom_morph_name(e, slot)),
    }
}

/// The table at `this + offset`, made (`operator new`, then zeroed with the `memset` wrapper) on
/// first use.
fn ensure_table(e: &mut Engine, this: u32, offset: u32, size: u32) {
    let slot = this.wrapping_add(offset);
    if e.mem.u32(slot) == 0 {
        let table = e.call(OPERATOR_NEW, &args![size]).u32();
        e.mem.set_u32(slot, table);
        e.call(MEMSET, &args![table, 0u32, size]);
    }
}

/// Entry `index` of the differential collection at `collection` (`00662860`).
#[inline(always)]
fn differential_at(e: &mut Engine, collection: u32, index: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x0066_2860,
        differential_entry(e, Ptr::new(collection), index)
    )
}

/// A new `BSFaceGenMorphDifferential` (0xc bytes; null when the allocation fails) of the vertex
/// count of entry `index` of `collection`, stored at `slot`, its offsets copied from the entry's
/// vertices (each through an `NiPoint3` made on the stack, z, y and x read in that order).
fn make_differential(e: &mut Engine, collection: u32, index: u32, slot: u32) {
    let entry = differential_at(e, collection, index);
    let count = e.call(VERTEX_COUNT, &args![entry.wrapping_add(0x1c)]).u32();
    let block = e.call(OPERATOR_NEW, &args![0xcu32]).u32();
    let morph = if block != 0 {
        typed_call!(
            FAMILY,
            0x0066_0700,
            differential_construct(e, Ptr::new(block), count)
        )
        .addr()
    } else {
        0
    };
    e.mem.set_u32(slot, morph);
    let data = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, morph));
    for vertex in 0..count {
        let coordinate = |e: &mut Engine, offset: u32| {
            let entry = differential_at(e, collection, index);
            let point = e
                .call(VERTEX_AT, &args![entry.wrapping_add(0x1c), vertex])
                .u32();
            x87_quiet_bits(e.mem.u32(point.wrapping_add(offset)))
        };
        let z = coordinate(e, 8);
        let y = coordinate(e, 4);
        let x = coordinate(e, 0);
        e.with_stack(0xc, |e, local| {
            let point = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, local, x, y, z)
            );
            let target = data.wrapping_add(vertex.wrapping_mul(0xc));
            for k in 0..3u32 {
                let word = e.mem.u32(point.wrapping_add(4 * k));
                e.mem.set_u32(target.wrapping_add(4 * k), word);
            }
        });
    }
}

/// A new `BSFaceGenMorphStatistical` (0x10 bytes) of entry `index` of the statistical collection,
/// stored at `slot` (replacing, with `message` logged, a morph already there), its indices copied
/// from the entry's.
fn make_statistical(e: &mut Engine, collection: u32, index: u32, slot: u32, message: u32) {
    if e.mem.u32(slot) != 0 {
        let entry = typed_call!(
            FAMILY,
            0x0066_2890,
            statistical_entry(e, Ptr::new(collection), index)
        );
        let name = e.call(ENTRY_NAME, &args![entry]).u32();
        let text = e.call(NAME_TEXT, &args![name, 0u32]).u32();
        e.call(PRINT, &args![message, text]);
        let old = e.mem.u32(slot);
        if old != 0 {
            e.vcall(old, SLOT_DELETE, &args![1u32]);
        }
    }
    let entry = typed_call!(
        FAMILY,
        0x0066_2890,
        statistical_entry(e, Ptr::new(collection), index)
    );
    let count = e.call(INDEX_COUNT, &args![entry.wrapping_add(0x20)]).u32();
    let block = e.call(OPERATOR_NEW, &args![0x10u32]).u32();
    let morph = if block != 0 {
        let basis = e.mem.u32(entry.wrapping_add(0x1c));
        typed_call!(
            FAMILY,
            0x0066_0970,
            statistical_construct(e, Ptr::new(block), count, basis)
        )
        .addr()
    } else {
        0
    };
    e.mem.set_u32(slot, morph);
    let data = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, morph));
    for i in 0..count {
        let at = e.call(INDEX_AT, &args![entry.wrapping_add(0x20), i]).u32();
        let value = e.mem.u32(at);
        e.mem.set_u32(data.wrapping_add(4 * i), value);
    }
}

// Typed from 00660ba0
/// `BSFaceGenMorphDataHead::BSFaceGenMorphDataHead` (Xbox PDB; `thiscall`, one word: the FaceGen
/// model): the `BSFaceGenMorphData` part, the vtable, the four tables null; with a model, each
/// differential morph (`model + 0xc0`) and then each statistical morph (`model + 0xd8`) is sorted by
/// name into the first matching slot of the expression (15), modifier (17), phoneme (16) or custom
/// (1) table (each made and zeroed on first use); a statistical morph replaces one already there,
/// with a log message. Names that match no slot are left out. Answers `this`.
pub fn head_construct(e: &mut Engine, this: Ptr, model: u32) -> Ptr {
    let t = this.addr();
    typed_call!(FAMILY, 0x0066_1d10, data_construct(e, this));
    e.mem.set_u32(t, MORPH_DATA_HEAD_VTABLE);
    for &(offset, ..) in &CATEGORIES {
        e.mem.set_u32(t.wrapping_add(offset), 0);
    }
    if model == 0 {
        return this;
    }
    let differential = model.wrapping_add(0xc0);
    let mut index = 0u32;
    while index
        < typed_call!(
            FAMILY,
            0x0066_2840,
            differential_count(e, Ptr::new(differential))
        ) as u32
    {
        'sorted: for (category, &(offset, slots, size, _)) in CATEGORIES.iter().enumerate() {
            for slot in 0..slots {
                let entry = differential_at(e, differential, index);
                let name = e.call(ENTRY_NAME, &args![entry]).u32();
                let wanted = category_name(e, category, slot);
                if e.call(NAME_COMPARE, &args![wanted, name]).u32() == 0 {
                    ensure_table(e, t, offset, size);
                    let table = e.mem.u32(t.wrapping_add(offset));
                    make_differential(e, differential, index, table.wrapping_add(4 * slot));
                    break 'sorted;
                }
            }
        }
        index += 1;
    }
    let statistical = model.wrapping_add(0xd8);
    let mut index = 0u32;
    while index < e.call(STATISTICAL_COUNT, &args![statistical]).u32() {
        'sorted: for (category, &(offset, slots, size, message)) in CATEGORIES.iter().enumerate() {
            for slot in 0..slots {
                let entry = typed_call!(
                    FAMILY,
                    0x0066_2890,
                    statistical_entry(e, Ptr::new(statistical), index)
                );
                let name = e.call(ENTRY_NAME, &args![entry]).u32();
                let wanted = category_name(e, category, slot);
                if e.call(NAME_COMPARE, &args![wanted, name]).u32() == 0 {
                    ensure_table(e, t, offset, size);
                    let table = e.mem.u32(t.wrapping_add(offset));
                    make_statistical(e, statistical, index, table.wrapping_add(4 * slot), message);
                    break 'sorted;
                }
            }
        }
        index += 1;
    }
    this
}

// Typed from 00661de0
/// `BSFaceGenMorphDataHead`'s destructor body (`thiscall`): the vtable, then for each of the four
/// tables that is set every morph deleted (its slot 0 with 1) and the table freed; then the
/// `BSFaceGenMorphData` part.
pub fn head_destruct(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t, MORPH_DATA_HEAD_VTABLE);
    for &(offset, slots, ..) in &CATEGORIES {
        let field = t.wrapping_add(offset);
        if e.mem.u32(field) == 0 {
            continue;
        }
        for i in 0..slots {
            let table = e.mem.u32(field);
            let morph = e.mem.u32(table.wrapping_add(4 * i));
            if morph != 0 {
                e.vcall(morph, SLOT_DELETE, &args![1u32]);
            }
        }
        let table = e.mem.u32(field);
        e.call(OPERATOR_DELETE, &args![table]);
    }
    typed_call!(FAMILY, 0x0066_1d40, data_destruct(e, this));
}

// Typed from 00661db0
/// `BSFaceGenMorphDataHead::_scalar_deleting_destructor_` (one word: flags): the destructor body,
/// then the sized delete of 0x18 bytes when bit 0 of `flags` is set. Answers `this`.
pub fn head_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0066_1de0, head_destruct(e, this));
    if flags & 1 != 0 {
        e.call(NI_SIZED_DELETE, &args![this, 0x18u32]);
    }
    this
}

// Typed from 006621d0
/// `BSFaceGenMorphDataHair::BSFaceGenMorphDataHair` (Xbox PDB; `thiscall`, one word: the FaceGen
/// model): the `BSFaceGenMorphData` part, the vtable, no morph (+8); with a model whose first
/// differential morph (`model + 0xc0`, entry 0) is named `"HairMorph"`, a new
/// `BSFaceGenMorphDifferential` of that entry's vertices at +8. Answers `this`.
pub fn hair_construct(e: &mut Engine, this: Ptr, model: u32) -> Ptr {
    let t = this.addr();
    typed_call!(FAMILY, 0x0066_1d10, data_construct(e, this));
    e.mem.set_u32(t, MORPH_DATA_HAIR_VTABLE);
    e.mem.set_u32(t.wrapping_add(8), 0);
    if model == 0 {
        return this;
    }
    let collection = model.wrapping_add(0xc0);
    let entry = differential_at(e, collection, 0);
    let name = e.call(ENTRY_NAME, &args![entry]).u32();
    if e.call(NAME_COMPARE, &args![HAIR_MORPH_NAME, name]).u32() != 0 {
        return this;
    }
    make_differential(e, collection, 0, t.wrapping_add(8));
    this
}

// Typed from 006623d0
/// `BSFaceGenMorphDataHair`'s destructor body (`thiscall`): the vtable, the morph (+8) deleted
/// (slot 0 with 1) when set, then the `BSFaceGenMorphData` part.
pub fn hair_destruct(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t, MORPH_DATA_HAIR_VTABLE);
    let morph = e.mem.u32(t.wrapping_add(8));
    if morph != 0 {
        e.vcall(morph, SLOT_DELETE, &args![1u32]);
    }
    typed_call!(FAMILY, 0x0066_1d40, data_destruct(e, this));
}

// Typed from 006623a0
/// `BSFaceGenMorphDataHair::_scalar_deleting_destructor_` (one word: flags): the destructor body,
/// then the sized delete of 0xc bytes when bit 0 of `flags` is set. Answers `this`.
pub fn hair_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0066_23d0, hair_destruct(e, this));
    if flags & 1 != 0 {
        e.call(NI_SIZED_DELETE, &args![this, 0xcu32]);
    }
    this
}

// Typed from 00662460
/// The hair's morph applied (`thiscall`, three words: the target, the base and the weight): with a
/// morph (+8) and a target and a weight not below 0 (a NaN applies), its `ApplyMorph` (slot +4),
/// the differential's own direct.
pub fn hair_apply(e: &mut Engine, this: Ptr, target: u32, base: u32, weight: f32) {
    let morph = e.mem.u32(this.addr().wrapping_add(8));
    if morph == 0 || target == 0 || weight < 0.0 {
        return;
    }
    let weight = x87_quiet_bits(weight.to_bits());
    if crate::slot_target(e, morph, SLOT_APPLY_MORPH) == 0x0066_0860 {
        typed_call!(
            FAMILY,
            0x0066_0860,
            differential_apply(e, Ptr::new(morph), target, base, f32::from_bits(weight))
        );
    } else {
        e.vcall(morph, SLOT_APPLY_MORPH, &args![target, base, weight]);
    }
}

// Typed from 006624c0
/// `BSFaceGenBaseMorphExtraData`'s constructor (`thiscall`, three words: the object, extra points
/// and their count): the extra-data base with its name, the vtable; when the object's geometry can
/// be locked, its vertices (the object's vertex count, +0x14) copied into a new point array (+0xc)
/// made for them and `count` more (+0x10), which the extra points fill when given, and the geometry
/// unlocked; otherwise the array and counts are 0. Answers `this`.
pub fn extra_data_construct(
    e: &mut Engine,
    this: Ptr,
    object: u32,
    extra_points: u32,
    extra_count: u32,
) -> Ptr {
    let t = this.addr();
    let field = |offset: u32| t.wrapping_add(offset);
    let name = typed_call!(FAMILY, 0x0065_3460, model_files::extra_data_name(e));
    e.call(EXTRA_DATA_BASE_CONSTRUCT, &args![this, name]);
    e.mem.set_u32(t, BASE_MORPH_EXTRA_DATA_VTABLE);
    e.with_stack(0xc, |e, cursor| {
        e.call(CURSOR_CONSTRUCT, &args![cursor]);
        if object != 0 && e.call(OBJECT_GEOMETRY, &args![object]).u32() != 0 {
            let geometry = e.call(OBJECT_GEOMETRY, &args![object]).u32();
            if e.call(GEOMETRY_LOCK, &args![geometry, 1u32]).bool() {
                let geometry = e.call(OBJECT_GEOMETRY, &args![object]).u32();
                e.call(GEOMETRY_BEGIN, &args![geometry, cursor]);
            }
        }
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, cursor)) == 0 {
            e.mem.set_u32(field(0xc), 0);
            e.mem.set_u32(field(0x14), 0);
            e.mem.set_u32(field(0x10), 0);
            return;
        }
        let vertices = e.call(OBJECT_VERTEX_COUNT, &args![object]).u32() & 0xffff;
        e.mem.set_u32(field(0x14), vertices);
        let mut total = vertices;
        if extra_points != 0 && extra_count != 0 {
            total = total.wrapping_add(extra_count);
        }
        e.mem.set_u32(field(0x10), total);
        let array = new_points(e, total);
        e.mem.set_u32(field(0xc), array);
        let mut target = array;
        for _ in 0..vertices {
            e.with_stack(0xc, |e, point| {
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
                e.call(CURSOR_READ, &args![cursor, point]);
                for k in 0..3u32 {
                    let word = e.mem.u32(point.addr().wrapping_add(4 * k));
                    e.mem.set_u32(target.wrapping_add(4 * k), word);
                }
            });
            target = target.wrapping_add(0xc);
            e.call(CURSOR_NEXT, &args![cursor]);
        }
        if extra_points != 0 && extra_count != 0 {
            let at = vertices.wrapping_mul(0xc).wrapping_add(array);
            e.call(
                MEMCPY,
                &args![at, extra_points, extra_count.wrapping_mul(0xc)],
            );
        }
        let geometry = e.call(OBJECT_GEOMETRY, &args![object]).u32();
        e.call(GEOMETRY_UNLOCK, &args![geometry]);
    });
    this
}

// Typed from 00662720
/// `BSFaceGenBaseMorphExtraData`'s destructor body (`thiscall`): the vtable, the point array (+0xc)
/// freed when set, then the extra-data base (`00a7b300`).
pub fn extra_data_destruct(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t, BASE_MORPH_EXTRA_DATA_VTABLE);
    let array = e.mem.u32(t.wrapping_add(0xc));
    if array != 0 {
        e.call(OPERATOR_DELETE, &args![array]);
    }
    e.call(EXTRA_DATA_BASE_DESTRUCT, &args![this]);
}

// Typed from 006626f0
/// `BSFaceGenBaseMorphExtraData::_scalar_deleting_destructor_` (one word: flags): the destructor
/// body, then the sized delete of 0x18 bytes when bit 0 of `flags` is set. Answers `this`.
pub fn extra_data_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0066_2720, extra_data_destruct(e, this));
    if flags & 1 != 0 {
        e.call(NI_SIZED_DELETE, &args![this, 0x18u32]);
    }
    this
}

// Typed from 00662760
/// The static initializer of the morph extra data's name (no arguments): a new 4-byte name
/// (`operator new`) made from `"FOD"` (`00438170`, whose answer is kept), or 0 when the allocation
/// fails, stored at `011d5b8c`.
pub fn make_extra_data_name(e: &mut Engine) {
    let block = e.call(OPERATOR_NEW, &args![4u32]).u32();
    let name = if block != 0 {
        e.call(NAME_CONSTRUCT, &args![block, FOD_TEXT]).u32()
    } else {
        0
    };
    e.mem.set_u32(EXTRA_DATA_NAME, name);
}

// Typed from 006627e0
/// The name's `atexit` destructor (no arguments): the name at `011d5b8c` deleted (`004b9900` with 1)
/// when there is one, and the word cleared.
pub fn destroy_extra_data_name(e: &mut Engine) {
    let name = e.mem.u32(EXTRA_DATA_NAME);
    if name != 0 {
        e.call(NAME_DELETING_DESTRUCTOR, &args![name, 1u32]);
    }
    e.mem.set_u32(EXTRA_DATA_NAME, 0);
}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0066_0690, morph_construct(Ptr) -> Ptr),
        entry!(0x0066_06e0, morph_destruct(Ptr)),
        entry!(0x0066_06b0, morph_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0066_0700, differential_construct(Ptr, u32) -> Ptr),
        entry!(0x0066_0820, differential_destruct(Ptr)),
        entry!(0x0066_07f0, differential_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0066_0940, min_count(u16, u32) -> u32),
        entry!(0x0066_0970, statistical_construct(Ptr, u32, u32) -> Ptr),
        entry!(0x0066_0a50, statistical_destruct(Ptr)),
        entry!(0x0066_0a20, statistical_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0066_1d10, data_construct(Ptr) -> Ptr),
        entry!(0x0066_1d40, data_destruct(Ptr)),
        entry!(0x0066_1d60, data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0066_1d30, data_rtti(Ptr) -> u32),
        entry!(0x0066_1d90, head_rtti(Ptr) -> u32),
        entry!(0x0066_2390, hair_rtti(Ptr) -> u32),
        entry!(0x0066_26e0, extra_data_rtti(Ptr) -> u32),
        entry!(0x0066_1da0, custom_morph_name(u32) -> u32),
        entry!(0x0066_2840, differential_count(Ptr) -> i32),
        entry!(0x0066_2860, differential_entry(Ptr, u32) -> u32),
        entry!(0x0066_2890, statistical_entry(Ptr, u32) -> u32),
        entry!(0x0066_0ba0, head_construct(Ptr, u32) -> Ptr),
        entry!(0x0066_1de0, head_destruct(Ptr)),
        entry!(0x0066_1db0, head_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0066_21d0, hair_construct(Ptr, u32) -> Ptr),
        entry!(0x0066_23d0, hair_destruct(Ptr)),
        entry!(0x0066_23a0, hair_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0066_2460, hair_apply(Ptr, u32, u32, f32)),
        entry!(0x0066_24c0, extra_data_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0066_2720, extra_data_destruct(Ptr)),
        entry!(0x0066_26f0, extra_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0066_2760, make_extra_data_name()),
        entry!(0x0066_27e0, destroy_extra_data_name()),
    ]
}
