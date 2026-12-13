//! The projectile classes (the Xbox PDB unit `fallout/magic`, translated in
//! `crates/engine-fallout-magic/src/units/fallout_magic/run_0080f660.rs`,
//! `run_008117d0.rs`, `run_00819250.rs`, `run_0081db60.rs` and `run_0081f000.rs`), native:
//! the `MagicProjectile` base constructor and the `MagicBallProjectile`,
//! `MagicBoltProjectile` and `MagicFogProjectile` constructors and deleting destructors, the
//! impulse and collision helpers, a point copy and three small accessors.
//!
//! **Threads.** Projectiles are made and updated on the main thread: [`super::MAGIC`] is
//! `Threads::Both`. **Floats.** Values the executable loads with `FLD` are read with
//! `x87_load32`/`x87_quiet_bits` (quieting a signalling NaN), memory operands with `x87_m32`, and
//! each x87 result is stored where the exe stores one (`x87_store32`).

use engine_core::prelude::*;
use engine_core::typed::leaf;

/// The allocator `00401000` and the free `00401030` (`cdecl`, one word).
const ALLOCATE: u32 = 0x0040_1000;
const FREE: u32 = 0x0040_1030;
/// `0041a250` (`thiscall`): constructs a sound handle member.
const SOUND_HANDLE_CONSTRUCT: u32 = 0x0041_a250;

/// Three words at `011f426c` (a point).
const GLOBAL_POINT: u32 = 0x011f_426c;

/// The record pointer inside an object (`00430830`: `this + 0x24`).
const OBJECT_RECORD_POINTER: u32 = 0x0043_0830;

// Typed from 0080f790
/// No Xbox PDB name (a fastcall with one unread stack word): the `float` at +8 of the record
/// `00430830` gives for `this`, loaded into `ST0` (a signalling NaN comes back quiet).
pub fn record_float_at_8(e: &mut Engine, this: Ptr, _unused_1: u32) -> f32 {
    let record = e.call(OBJECT_RECORD_POINTER, &args![this]).u32();
    x87_quiet(e.mem.f32(record + 8))
}

// Typed from 0080f7b0
/// No Xbox PDB name: stores the byte argument at `this + 0x87` (`RET 4`).
pub fn store_byte_at_87(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr() + 0x87, value);
}

// Typed from 0080f7d0
/// No Xbox PDB name: a thiscall with two unread stack words (`RET 8`); returns `true`
/// (`MOV AL,1`).
pub fn answers_true(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) -> bool {
    true
}

// Typed from 0080f760
/// Unnamed (`thiscall`, `RET 4`; `this` is not read): copies the three words at `011f426c` to
/// `out` and returns `out`.
pub fn copy_global_point(e: &mut Engine, _this: Ptr, out: u32) -> u32 {
    for i in 0..3 {
        let word = e.global::<u32>(GLOBAL_POINT + 4 * i);
        e.mem.set_u32(out + 4 * i, word);
    }
    out
}

// The `MagicProjectile` base constructor `0081dbb0` (`thiscall`, no stack words) is a family
// member, so callers reach it with `typed_call!`.

// Typed from 0080f6e0
/// The `MagicBallProjectile` constructor (`thiscall`, plain `RET`): the `MagicProjectile`
/// constructor `0081dbb0`, the two vtables (`0107a554` at +0, `0107a548` at +0x18), the sound
/// handle at +0xB4 (`0041a250`) and the word at +0xC0 cleared. Returns `this`.
pub fn magic_ball_projectile_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x0081_dbb0,
        magic_projectile_construct(e, this)
    );
    e.mem.set_u32(base, 0x0107_a554);
    e.mem.set_u32(base + 0x18, 0x0107_a548);
    e.call(SOUND_HANDLE_CONSTRUCT, &args![base + 0xb4]);
    e.mem.set_u32(base + 0xc0, 0);
    this
}

// Typed from 0080f7e0
/// A scalar deleting destructor (`thiscall`, `RET 4`): the destructor body `0080fb30`, then
/// `00401030` when bit 0 of `flags` is set. Returns `this`.
pub fn magic_ball_projectile_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0080_fb30, &args![this]);
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

/// `00633c90` (`thiscall`, one word): constructs a reference-counted pointer from the word.
const POINTER_CONSTRUCT: u32 = 0x0063_3c90;
/// `0066b0d0` (`thiscall`, one word): assigns the word to a reference-counted pointer.
const POINTER_ASSIGN: u32 = 0x0066_b0d0;
/// `008133d0` (`thiscall`, one word): stores the word at +0xAC (`eState`).
const SET_STATE: u32 = 0x0081_33d0;
/// The float `fSpeed` starts at (`01017a3c`).
const INITIAL_SPEED: u32 = 0x0101_7a3c;
/// The five reference-counted pointers the constructor builds, in its order, and the four it
/// assigns null again.
const POINTER_MEMBERS: [u32; 5] = [0xa8, 0xb4, 0xb8, 0xbc, 0xc0];
const POINTER_ASSIGNED: [u32; 4] = [0xa8, 0xb4, 0xb8, 0xbc];

// Typed from 008117d0
/// The `MagicBoltProjectile` constructor (`thiscall`, plain `RET`): the `MagicProjectile`
/// constructor `0081dbb0`, the two vtables (`0107a8f4` at +0, `0107a8e8` at +0x18), null
/// pointers at +0xA8, +0xB4, +0xB8, +0xBC and +0xC0 (`00633c90`), the sound handle at +0xC8
/// (`0041a250`), `eState` 0 (`008133d0`), `fSpeed` (+0x88) from the float at `01017a3c`
/// (`FLD`/`FSTP`), +0xB0 and +0xC4 cleared, the pointers at +0xA8, +0xB4, +0xB8 and +0xBC
/// assigned null again (`0066b0d0`) and `fCollideTime` (+0xD4) 0.0. Returns `this`.
pub fn magic_bolt_projectile_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x0081_dbb0,
        magic_projectile_construct(e, this)
    );
    e.mem.set_u32(base, 0x0107_a8f4);
    e.mem.set_u32(base + 0x18, 0x0107_a8e8);
    for offset in POINTER_MEMBERS {
        e.call(POINTER_CONSTRUCT, &args![base + offset, 0u32]);
    }
    e.call(SOUND_HANDLE_CONSTRUCT, &args![base + 0xc8]);
    e.call(SET_STATE, &args![this, 0u32]);
    let speed = x87_quiet_bits(e.global::<u32>(INITIAL_SPEED));
    e.mem.set_u32(base + 0x88, speed);
    e.mem.set_u32(base + 0xb0, 0);
    e.mem.set_u32(base + 0xc4, 0);
    for offset in POINTER_ASSIGNED {
        e.call(POINTER_ASSIGN, &args![base + offset, 0u32]);
    }
    e.mem.set_f32(base + 0xd4, 0.0);
    this
}

// Typed from 00811930
/// Unnamed (`thiscall`): true (`EAX` = 1) when bit 0x20 of the form flags (`00440d80`) is
/// clear, false (0) when it is set (`NEG`/`SBB`/`ADD`).
pub fn form_flag_20_is_clear(e: &mut Engine, this: Ptr) -> bool {
    !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, this))
}

// Typed from 00811950
/// The `MagicBoltProjectile` scalar deleting destructor (`thiscall`, `RET 4`): the destructor
/// body `00811e10`, then `00401030` when bit 0 of `flags` is set. Returns `this`.
pub fn magic_bolt_projectile_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0081_1e10, &args![this]);
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

/// `0043b4f0` (`thiscall`, one word: an out word): stores a value found for `this` and returns
/// its address; `004a3a20` (`thiscall`): the high 16 bits of the word at `this`.
const LOOKUP_WORD: u32 = 0x0043_b4f0;
const HIGH_HALF: u32 = 0x004a_3a20;

// Typed from 00819250
/// Unnamed (`thiscall`, plain `RET`): when the first word of the member at `this + 0x594`
/// (`00559450`) is not null, it is looked up through `0043b4f0` into a stack word and the
/// result is that word's high 16 bits (`004a3a20`); otherwise 0.
pub fn member_high_half(e: &mut Engine, this: Ptr) -> u32 {
    let member = this.addr() + 0x594;
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, member)) == 0 {
        return 0;
    }
    e.with_stack(4, |e, out| {
        let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, member));
        let found = e.call(LOOKUP_WORD, &args![first, out]).u32();
        e.call(HIGH_HALF, &args![found]).u32()
    })
}

// Typed from 008192a0
/// The `MagicFogProjectile` constructor (`thiscall`, plain `RET`): the `MagicProjectile`
/// constructor `0081dbb0`, the two vtables (`0107ad84` at +0, `0107ad78` at +0x18), the sound
/// handle at +0xBC (`0041a250`), then +0xCC (`pLight`) and +0xC8 (`pTargetList`) cleared.
/// Returns `this`.
pub fn magic_fog_projectile_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x0081_dbb0,
        magic_projectile_construct(e, this)
    );
    e.mem.set_u32(base, 0x0107_ad84);
    e.mem.set_u32(base + 0x18, 0x0107_ad78);
    e.call(SOUND_HANDLE_CONSTRUCT, &args![base + 0xbc]);
    e.mem.set_u32(base + 0xcc, 0);
    e.mem.set_u32(base + 0xc8, 0);
    this
}

// Typed from 00819330
/// A scalar deleting destructor (`thiscall`, `RET 4`): the destructor body `008196e0`, then
/// `00401030` when bit 0 of `flags` is set. Returns `this`.
pub fn magic_fog_projectile_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0081_96e0, &args![this]);
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

/// The `BGSLoadGameBuffer` destructor body `008646f0` (`thiscall`, no stack words).
const LOAD_GAME_BUFFER_DESTRUCT: u32 = 0x0086_46f0;
/// `MobileObject::MobileObject` (`0092eb50`), `0046a010`, `HighProcess::HighProcess`
/// (`008d7510`) and `TESObjectREFR::SetObjectReference` (`00575690`, one word).
const MOBILE_OBJECT_CONSTRUCT: u32 = 0x0092_eb50;
const REFERENCE_INIT: u32 = 0x0046_a010;
const HIGH_PROCESS_CONSTRUCT: u32 = 0x008d_7510;
const SET_OBJECT_REFERENCE: u32 = 0x0057_5690;

/// The `BGSLoadGameBuffer` destructor body on `this`.
fn load_game_buffer_destruct(e: &mut Engine, this: Ptr) {
    e.call(LOAD_GAME_BUFFER_DESTRUCT, &args![this]);
}

// Typed from 0081db90
/// Unnamed (`thiscall`, no stack words): runs the `BGSLoadGameBuffer` destructor body
/// (`008646f0`) on `this`.
pub fn load_game_buffer_destruct_entry(e: &mut Engine, this: Ptr) {
    load_game_buffer_destruct(e, this);
}

// Typed from 0081db60
/// Unnamed (`RET 4`): a scalar deleting destructor around `0081db90` (the destructor body),
/// freeing the memory (`00401030`) when bit 0 of `flags` is set. Returns `this`.
pub fn load_game_buffer_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x0081_db90,
        load_game_buffer_destruct_entry(e, this)
    );
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 0081dbb0
/// Unnamed (`thiscall`): a constructor on the `MobileObject` base (`0092eb50`) storing the
/// vtables `0107b394` (+0) and `0107b388` (+0x18), running `0046a010(1)`, clearing the floats
/// at +0x88, +0x8C and +0x90 and the words +0x94 to +0xA0, giving the object a new
/// `HighProcess` (`00401000(0x46c)`, `008d7510`; 0 when the allocation fails) at +0x68, and
/// setting its object reference to its own form (`00575690` with `007af430`). Returns `this`.
pub fn magic_projectile_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(MOBILE_OBJECT_CONSTRUCT, &args![this]);
    e.mem.set_u32(base, 0x0107_b394);
    e.mem.set_u32(base + 0x18, 0x0107_b388);
    e.call(REFERENCE_INIT, &args![this, 1u32]);
    e.mem.set_u32(base + 0x90, 0.0f32.to_bits());
    for offset in [0x94u32, 0x98, 0x9c, 0xa0] {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_u32(base + 0x88, 0.0f32.to_bits());
    e.mem.set_u32(base + 0x8c, 0.0f32.to_bits());
    let memory = e.call(ALLOCATE, &args![0x46cu32]).u32();
    let process = if memory != 0 {
        e.call(HIGH_PROCESS_CONSTRUCT, &args![memory]).u32()
    } else {
        0
    };
    e.mem.set_u32(base + 0x68, process);
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
    e.call(SET_OBJECT_REFERENCE, &args![this, form]);
    this
}

// Typed from 0081dcd0
/// Unnamed (`RET 4`): a scalar deleting destructor around `MagicProjectile::~MagicProjectile`
/// (`0081de70`), freeing the memory (`00401030`) when bit 0 of `flags` is set. Returns `this`.
pub fn magic_projectile_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0081_de70, &args![this]);
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

/// `00c9c1d0` (`hkpEntity::activate`; `thiscall`, no stack words) and `009d9f40`
/// (`thiscall`): the address of the member at +0xe0.
const ACTIVATE_ENTITY: u32 = 0x00c9_c1d0;
const MEMBER_00E0: u32 = 0x009d_9f40;

// Typed from 0081f1e0
/// Unnamed (`thiscall`, two stack words, `RET 8`): runs `00c9c1d0` on `this`, then calls the
/// vtable slot +0x50 of the object `009d9f40` answers (the member at +0xe0) with `first` and
/// `second`.
pub fn activate_and_slot(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    activate_slot_body(e, this, first, second);
}

/// Activates `this` and calls the member's slot; shared with the impulse.
fn activate_slot_body(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    e.call(ACTIVATE_ENTITY, &args![this]);
    let member = e.call(MEMBER_00E0, &args![this]).u32();
    e.vcall(member, 0x50, &args![first, second]);
}

/// The reference's vtable slot +0x98: its scene object.
const SLOT_98: u32 = 0x98;
/// The float the impulse scale starts at (`010546cc`).
const INITIAL_SCALE: u32 = 0x0105_46cc;
/// `0043b4f0` (`thiscall`, one word: an out word): writes the reference's collision filter;
/// `0043b4d0` (`thiscall` on that word): its low 7 bits (the layer).
const COLLISION_FILTER: u32 = 0x0043_b4f0;
const FILTER_LAYER: u32 = 0x0043_b4d0;
/// `00403e20` (`thiscall`): the address of a setting's value (+4).
const SETTING_VALUE: u32 = 0x0040_3e20;
/// The settings the scale is multiplied by, by layer, and the two used after it.
const LAYER_SETTING_2_10: u32 = 0x011c_f9d4;
const LAYER_SETTING_8_29: u32 = 0x011c_ecac;
const LAYER_SETTING_14: u32 = 0x011c_e3e4;
const LAYER_SETTING_OTHER: u32 = 0x011c_e798;
const REFERENCE_FLOAT_LIMIT: u32 = 0x011c_f114;
const IMPULSE_SCALE_SETTING: u32 = 0x011c_e224;
/// `004b5400` (`thiscall`): a float of the reference in `ST0`.
const REFERENCE_FLOAT: u32 = 0x004b_5400;
/// `004a3e00` (`cdecl`, two words: out vector, source point), `0062aea0` (`thiscall` on a
/// vector), `005dbf20` (`thiscall`, one float) and `00627920` (`thiscall` on a vector, one
/// word: another vector's address).
const VECTOR_FROM_POINT: u32 = 0x004a_3e00;
const NORMALIZE_VECTOR: u32 = 0x0062_aea0;
const VECTOR_FROM_FLOAT: u32 = 0x005d_bf20;
const SCALE_VECTOR: u32 = 0x0062_7920;
/// `00483710` (`thiscall`): an empty body; `004ae750` (`thiscall`): the reference's rigid body
/// object (or null).
const EMPTY_BODY: u32 = 0x0048_3710;
const REFERENCE_BODY: u32 = 0x004a_e750;

/// The setting the impulse scale is multiplied by for a collision layer (the exe's jump table
/// on `layer - 2`).
fn layer_setting(layer: u32) -> u32 {
    match layer.wrapping_sub(2) {
        0 | 8 => LAYER_SETTING_2_10,
        6 | 0x1b => LAYER_SETTING_8_29,
        0xc => LAYER_SETTING_14,
        _ => LAYER_SETTING_OTHER,
    }
}

// Typed from 0081f000
/// Unnamed (`thiscall`, `RET 0x1c`: two points of three floats and a reference; `this` is not
/// read; the frame is 16-byte aligned). With a reference whose slot +0x98 answers an object, it
/// starts from the float at `010546cc`, multiplies it by a setting chosen by the reference's
/// collision layer (`0043b4f0`, `0043b4d0`), then, when the setting `011cf114` is greater than
/// the reference's float (`004b5400`), by that float divided by the setting, then by the
/// setting `011ce224` (x87, rounded to `float` at each store). It builds a vector from
/// `second`, another from `first`, runs `0062aea0` on the first, scales it by the result
/// (`005dbf20`, `00627920`) and hands both to the reference's body (`004ae750`, via
/// [`activate_and_slot`]), between two calls of `00483710` on the object.
#[allow(clippy::too_many_arguments)]
pub fn apply_impulse(
    e: &mut Engine,
    _this: Ptr,
    first_x: f32,
    first_y: f32,
    first_z: f32,
    second_x: f32,
    second_y: f32,
    second_z: f32,
    reference: u32,
) {
    if reference == 0 {
        return;
    }
    let object = e.vcall(reference, SLOT_98, &args![]).u32();
    if object == 0 {
        return;
    }
    e.with_stack(0xa0, |e, frame| {
        // The exe aligns its frame to 16 bytes (`AND ESP,0xfffffff0`).
        let aligned = (frame.addr() + 0xf) & !0xf;
        let filter = aligned;
        let vector = aligned + 0x10;
        let other = aligned + 0x20;
        let scaled = aligned + 0x30;
        let first = aligned + 0x40;
        let second = aligned + 0x4c;
        for (i, value) in (0u32..).zip([first_x, first_y, first_z, second_x, second_y, second_z]) {
            e.mem.set_u32(first + 4 * i, value.to_bits());
        }
        let mut scale = x87_quiet_bits(e.global::<u32>(INITIAL_SCALE));
        e.call(COLLISION_FILTER, &args![reference, filter]);
        let layer = e.call(FILTER_LAYER, &args![filter]).u32();
        let value = e.call(SETTING_VALUE, &args![layer_setting(layer)]).u32();
        scale = x87_store32(x87_mul(x87_load32(scale), x87_m32(e.mem.u32(value))));
        let float = x87_store32(e.call(REFERENCE_FLOAT, &args![reference]).f64());
        let value = e.call(SETTING_VALUE, &args![REFERENCE_FLOAT_LIMIT]).u32();
        if x87_load32(e.mem.u32(value)) > x87_load32(float) {
            let value = e.call(SETTING_VALUE, &args![REFERENCE_FLOAT_LIMIT]).u32();
            let ratio = x87_div(x87_load32(float), x87_m32(e.mem.u32(value)));
            scale = x87_store32(x87_mul(ratio, x87_m32(scale)));
        }
        let value = e.call(SETTING_VALUE, &args![IMPULSE_SCALE_SETTING]).u32();
        scale = x87_store32(x87_mul(x87_load32(scale), x87_m32(e.mem.u32(value))));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, vector));
        e.call(VECTOR_FROM_POINT, &args![vector, second]);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, other));
        e.call(VECTOR_FROM_POINT, &args![other, first]);
        e.call(NORMALIZE_VECTOR, &args![vector]);
        e.call(VECTOR_FROM_FLOAT, &args![scaled, scale]);
        e.call(SCALE_VECTOR, &args![vector, scaled]);
        e.call(EMPTY_BODY, &args![object]);
        let body = e.call(REFERENCE_BODY, &args![reference]).u32();
        typed_call!(
            super::FAMILY,
            0x0081_f1e0,
            activate_and_slot(e, Ptr::new(body), vector, other)
        );
        e.call(EMPTY_BODY, &args![object]);
    });
}

/// The unit's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_f790, record_float_at_8(Ptr, u32) -> f32),
        entry!(0x0080_f7b0, store_byte_at_87(Ptr, u8)),
        entry!(0x0080_f7d0, answers_true(Ptr, u32, u32) -> bool),
        entry!(0x0080_f760, copy_global_point(Ptr, u32) -> u32),
        entry!(0x0080_f6e0, magic_ball_projectile_construct(Ptr) -> Ptr),
        entry!(0x0080_f7e0, magic_ball_projectile_delete(Ptr, u32) -> Ptr),
        entry!(0x0081_17d0, magic_bolt_projectile_construct(Ptr) -> Ptr),
        entry!(0x0081_1930, form_flag_20_is_clear(Ptr) -> bool),
        entry!(0x0081_1950, magic_bolt_projectile_delete(Ptr, u32) -> Ptr),
        entry!(0x0081_9250, member_high_half(Ptr) -> u32),
        entry!(0x0081_92a0, magic_fog_projectile_construct(Ptr) -> Ptr),
        entry!(0x0081_9330, magic_fog_projectile_delete(Ptr, u32) -> Ptr),
        entry!(0x0081_db90, load_game_buffer_destruct_entry(Ptr)),
        entry!(0x0081_db60, load_game_buffer_delete(Ptr, u32) -> Ptr),
        entry!(0x0081_dbb0, magic_projectile_construct(Ptr) -> Ptr),
        entry!(0x0081_dcd0, magic_projectile_delete(Ptr, u32) -> Ptr),
        entry!(0x0081_f1e0, activate_and_slot(Ptr, u32, u32)),
        entry!(
            0x0081_f000,
            apply_impulse(Ptr, f32, f32, f32, f32, f32, f32, u32)
        ),
    ]
}
