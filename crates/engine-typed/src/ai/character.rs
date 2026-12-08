//! `Character` (its Xbox PDB source unit): the constructors, the destructor and its deleting
//! form, the fields `Character` adds to `Actor` (`pBiped` +0x1b4, `fArmorRating` +0x1b8,
//! `fArmorThreshold` +0x1bc, `bTrespassing` +0x1c0, `bGuard` +0x1c1, `fequippedweight` +0x1c4)
//! and their getters and setters, the worn armour's rating and threshold, the clothing value, the
//! hand-to-hand damage, the spectator, requested and target packages, the save, load and reset of
//! the two flag bytes, the forwarders to `Actor`'s bodies, the per-frame update that hands the
//! animation's named values to the two face objects, the controller array helpers it walks, and
//! `Character::Reset3D`.
//!
//! **Native.** Every call the translation makes is made, in its order and with its words: the
//! callees other families type are typed calls (the leaves' one-load getters, the AI queries'
//! package, fleeing and byte tests, the forms family's package, location and target bodies, the
//! extra data list's container changes and package extra, the setting's value, the float minimum,
//! the dynamic casts and the controller lookup, the 3D, the Pipboy, `_ftol2`); the slots stay
//! calls through the slot. The stack locals the callees get (the hand-to-hand damage's two
//! floats, the load's discarded bytes and words, the name string temporary) are the
//! translation's, local for local.
//!
//! **Threads and floats.** These run on main and on the AI threads. The armour sums and the
//! clothing value are the translation's double arithmetic, rounded to a float where the exe stores
//! one (`crate::native::to_float`); every other float is moved, compared or quieted.

use super::{
    actor_alert, actor_ammo, actor_core, actor_core_packages, actor_frame, actor_p2_update,
    actor_save_buffer, actor_save_load, actor_update, mobile_object, word_as, FAMILY,
};
use crate::native::to_float;
use crate::{
    ai_queries, animation, cell_refs, crt, dispatch, draw_f, extra_data, forms, game_update,
    interface, multibound, scene,
};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The `Actor` destructor body.
const ACTOR_DESTRUCT: u32 = 0x0087_dcb0;
/// `TESForm::cFormType`'s setter (overridable) and the armour cache's reset (overridable).
const SET_FORM_TYPE: u32 = 0x004f_15a0;
const RESET_ARMOUR: u32 = 0x008d_4e80;
/// `TESObjectREFR::Set3D` (overridable).
const SET_3D: u32 = 0x0057_02e0;
/// The float -1.0 and the double 0.0 the code reads.
const MINUS_ONE: u32 = 0x0101_2054;
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// The player character (the global word) and the save/load game (the global word).
const PLAYER: u32 = 0x011d_ea3c;
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
/// `operator new` and `operator delete`.
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `__RTDynamicCast` from `TESBoundObject` to `TESObjectARMO` or `TESObjectCLOT`.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_BOUND_OBJECT: u32 = 0x0118_3108;
const TYPE_ARMOUR: u32 = 0x0118_3a34;
const TYPE_CLOTHING: u32 = 0x0118_6fcc;
/// The reference's extra data list (`this + 0x44`), the worn item of a slot and its release.
const EXTRA_DATA_LIST: u32 = 0x005d_43c0;
const GET_WORN_ITEM: u32 = 0x004c_8c10;
const RELEASE_WORN_ITEM: u32 = 0x0044_59e0;
/// A worn item's threshold, rating and value (in ST0).
const WORN_ITEM_THRESHOLD: u32 = 0x004b_e0b0;
const WORN_ITEM_RATING: u32 = 0x004b_df90;
const ITEM_VALUE: u32 = 0x004b_d400;
/// The setting capping the armour rating, the clothing value's settings (scale, base for armour
/// and for clothing), its cap (a double) and the float it becomes, and `008d3290`'s setting.
const SETTING_ARMOUR_CAP: u32 = 0x011d_1020;
const SETTINGS_ARMOUR_VALUE: [u32; 2] = [0x011d_0ca8, 0x011d_1104];
const SETTINGS_CLOTHING_VALUE: [u32; 2] = [0x011d_0d14, 0x011d_043c];
const CLOTHING_CAP_COMPARE: u32 = 0x0101_7a40;
const CLOTHING_CAP_VALUE: u32 = 0x0101_6410;
const SETTING_OF_8D3290: u32 = 0x011c_d0fc;
/// `CombatFormulas::CalcHandToHandDamage`.
const CALC_HAND_TO_HAND_DAMAGE: u32 = 0x0064_6310;
/// `Actor::ShouldSkipFallOutBehavior`, `Actor::IsAlarmed`, `Actor::EndInterruptPackage` and the
/// predicate at `00579670`.
const ACTOR_PREDICATE_579670: u32 = 0x0057_9670;
/// `SpectatorPackage::SpectatorPackage`.
const SPECTATOR_PACKAGE_CONSTRUCT: u32 = 0x009f_72f0;
/// The name string's text, copy and destructor.
const NAME_TEXT: u32 = 0x0043_b1b0;
const NAME_COPY: u32 = 0x0048_af40;
const NAME_DESTRUCT: u32 = 0x0043_81b0;
/// The save buffer's writer and the load buffer's reader.
const BUFFER_WRITE: u32 = 0x0086_5e50;
const BUFFER_READ: u32 = 0x0086_4980;
/// The three animation globals the update makes its objects from.
const ANIMATION_WORDS: [u32; 3] = [0x011c_6240, 0x011c_6244, 0x011c_6248];

/// `pBiped`, `fArmorRating`, `fArmorThreshold`, `bTrespassing`, `bGuard`, `fequippedweight`.
const BIPED: u32 = 0x1b4;
const ARMOR_RATING: u32 = 0x1b8;
const ARMOR_THRESHOLD: u32 = 0x1bc;
const TRESPASSING: u32 = 0x1c0;
const GUARD: u32 = 0x1c1;
const EQUIPPED_WEIGHT: u32 = 0x1c4;
/// The process (`Actor::pCurrentProcess`) and the actor value owner.
const PROCESS: u32 = 0x68;
const VALUE_OWNER: u32 = 0xa4;
/// `Actor`'s crime fields the constructors clear.
const ATTACK_ON_NEXT_THEFT: u32 = 0x134;
const THIEF_CRIME_STAMP: u32 = 0x138;
const MINOR_CRIMES: u32 = 0x13c;
const MAJOR_CRIMES: u32 = 0x140;
const IGNORE_CRIME: u32 = 0x144;

/// The six vtables `Character` installs, at their offsets.
const VTABLES: [(u32, u32); 6] = [
    (0x00, 0x0108_6a6c),
    (0x18, 0x0108_6a60),
    (0x88, 0x0108_6a0c),
    (0x94, 0x0108_69d4),
    (0xa4, 0x0108_69a4),
    (0xa8, 0x0108_695c),
];

#[inline]
fn field(this: Ptr, offset: u32) -> u32 {
    this.addr().wrapping_add(offset)
}

/// The process word (+0x68), read in place as the exe reads it.
#[inline]
fn process_of(e: &Engine, this: Ptr) -> u32 {
    e.mem.u32(field(this, PROCESS))
}

/// The process through `008d8520` (the leaves' getter of +0x68), as the exe asks it.
#[inline]
fn acquire_process(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this))
}

/// The float -1.0 as `FLD`/`FSTP` move it into `offset`.
#[inline]
fn store_minus_one(e: &mut Engine, this: Ptr, offset: u32) {
    let bits = x87_quiet_bits(e.mem.u32(MINUS_ONE));
    e.mem.set_u32(field(this, offset), bits);
}

/// The actor value owner (`this + 0xa4`), or 0 for a null `this`.
#[inline]
fn value_owner(this: Ptr) -> u32 {
    if this.is_null() {
        0
    } else {
        field(this, VALUE_OWNER)
    }
}

/// The body both constructors share after `Actor::Actor`.
fn construct_rest(e: &mut Engine, this: Ptr) {
    for (offset, vtable) in VTABLES {
        e.mem.set_u32(field(this, offset), vtable);
    }
    e.call(SET_FORM_TYPE, &args![this, 0x3bu32]);
    e.mem.set_u32(field(this, BIPED), 0);
    e.call(RESET_ARMOUR, &args![this]);
    e.mem.set_u8(field(this, GUARD), 0);
    store_minus_one(e, this, EQUIPPED_WEIGHT);
    e.mem.set_u8(field(this, TRESPASSING), 0);
    e.mem.set_u8(field(this, ATTACK_ON_NEXT_THEFT), 0);
    e.mem.set_u32(field(this, THIEF_CRIME_STAMP), 0);
    e.mem.set_u32(field(this, MINOR_CRIMES), 0);
    e.mem.set_u32(field(this, MAJOR_CRIMES), 0);
    e.mem.set_u8(field(this, IGNORE_CRIME), 0);
}

// Typed from 008d1d30
/// `Character::Character` (Xbox PDB): `Actor::Actor(1)`, the six vtables, the form type 0x3b,
/// no biped, the armour cache reset (`008d4e80`), the guard flag, the equipped weight -1.0, the
/// trespassing flag and the actor's crime fields cleared; answers `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0087_d4a0, actor_core::construct(e, this, 1u8));
    construct_rest(e, this);
    this
}

// Typed from 008d1e50
/// The word at +4 of the structure at +0x10c of the form at +0x20 (`007af430`, `00726070`).
pub fn form_data_word(e: &mut Engine, this: Ptr) -> u32 {
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
    typed_call!(
        leaf::FAMILY,
        0x0072_6070,
        leaf::word_at_4(e, form.wrapping_add(0x10c))
    )
}

// Typed from 008d1e70
/// `bTrespassing` (`AL`).
pub fn trespassing(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(field(this, TRESPASSING))
}

// Typed from 008d1e90
/// `fequippedweight` stored (`FLD`/`FSTP`: a signalling NaN quieted).
pub fn set_equipped_weight(e: &mut Engine, this: Ptr, value: f32) {
    e.mem.set_u32(
        field(this, EQUIPPED_WEIGHT),
        x87_quiet_bits(value.to_bits()),
    );
}

// Typed from 008d1eb0
/// `fequippedweight` (in ST0).
pub fn equipped_weight(e: &mut Engine, this: Ptr) -> f32 {
    e.mem.f32(field(this, EQUIPPED_WEIGHT))
}

// Typed from 008d1ed0
/// `bGuard` (`AL`).
pub fn guard(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(field(this, GUARD))
}

// Typed from 008d1ef0
/// `bGuard` stored from the argument's low byte.
pub fn set_guard(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(field(this, GUARD), value);
}

// Typed from 008d1f10
/// The scalar deleting destructor: the destructor body (`008d2060`), then the object freed
/// through `00401030` when bit 0 of `flags` is set; answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x008d_2060, destructor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 008d1f40
/// `Character::Character` (Xbox PDB, its second overload): as `008d1d30`, with the byte
/// `add_to_process_lists` passed on to `Actor::Actor`.
pub fn construct_2(e: &mut Engine, this: Ptr, add_to_process_lists: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x0087_d4a0,
        actor_core::construct(e, this, add_to_process_lists)
    );
    construct_rest(e, this);
    this
}

// Typed from 008d2060
/// The destructor body: the six vtables restored, the 3D released (`TESObjectREFR::Set3D(0, 0)`)
/// unless the form is temporary (`004077c0`), then `Actor`'s destructor body (`0087dcb0`).
pub fn destructor(e: &mut Engine, this: Ptr) {
    for (offset, vtable) in VTABLES {
        e.mem.set_u32(field(this, offset), vtable);
    }
    if !typed_call!(
        game_update::FAMILY,
        0x0040_77c0,
        game_update::changes::form_temporary(e, this.addr())
    ) {
        e.call(SET_3D, &args![this, 0u32, 0u32]);
    }
    e.call(ACTOR_DESTRUCT, &args![this]);
}

/// The worn items' walk of `008d2110` and `008d22b0`: the float at `total` cleared, then each of
/// the 20 worn-item slots' item that casts to armour, and was not cast to the same armour before,
/// adds `per_item(item, owner)` (a double in ST0) to it, the sum rounded to a float; every item
/// found is released.
fn add_worn_armour(e: &mut Engine, this: Ptr, total: u32, per_item: u32) {
    let mut seen: Vec<u32> = Vec::new();
    e.mem.set_u32(field(this, total), 0);
    let list = e.call(EXTRA_DATA_LIST, &args![this]).u32();
    let changes = typed_call!(
        extra_data::FAMILY,
        0x0041_8520,
        extra_data::access::container_changes(e, list)
    );
    if changes == 0 {
        return;
    }
    for slot in 0..0x14u32 {
        let item = e.call(GET_WORN_ITEM, &args![changes, slot, 0u32]).u32();
        if item == 0 {
            continue;
        }
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
        let armour = e
            .call(
                RT_DYNAMIC_CAST,
                &args![form, 0u32, TYPE_BOUND_OBJECT, TYPE_ARMOUR, 0u32],
            )
            .u32();
        if armour != 0 && !seen.contains(&armour) {
            let value = e.call(per_item, &args![item, value_owner(this)]).f64();
            let sum = value + f64::from(e.mem.f32(field(this, total)));
            e.mem.set_u32(field(this, total), to_float(sum).to_bits());
            seen.push(armour);
        }
        e.call(RELEASE_WORN_ITEM, &args![item, 1u32]);
    }
}

// Typed from 008d2110
/// The worn armour's damage threshold: `fArmorThreshold`, recomputed first when below 0.0 (the
/// double at `01012060`) as the sum of `004be0b0` over the distinct armour pieces worn.
pub fn armor_threshold(e: &mut Engine, this: Ptr) -> f32 {
    let zero = e.mem.f64(ZERO_DOUBLE);
    if f64::from(e.mem.f32(field(this, ARMOR_THRESHOLD))) < zero {
        add_worn_armour(e, this, ARMOR_THRESHOLD, WORN_ITEM_THRESHOLD);
    }
    e.mem.f32(field(this, ARMOR_THRESHOLD))
}

/// The address of a setting's float value (`00403e20`, the game update family's).
#[inline]
fn setting_value(e: &mut Engine, setting: u32) -> u32 {
    typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, setting)
    )
}

// Typed from 008d22b0
/// The worn armour's rating: `fArmorRating`, recomputed first when below 0.0 as the sum of
/// `004bdf90` over the distinct armour pieces worn; the lesser of it and the cap setting
/// (`011d1020`, `0040ebd0`) when the cap is above 0.0.
pub fn armor_rating(e: &mut Engine, this: Ptr) -> f32 {
    let zero = e.mem.f64(ZERO_DOUBLE);
    if f64::from(e.mem.f32(field(this, ARMOR_RATING))) < zero {
        add_worn_armour(e, this, ARMOR_RATING, WORN_ITEM_RATING);
    }
    let cap_at = setting_value(e, SETTING_ARMOUR_CAP);
    if f64::from(e.mem.f32(cap_at)) > zero {
        let cap_at = setting_value(e, SETTING_ARMOUR_CAP);
        let cap = e.mem.f32(cap_at);
        let rating = e.mem.f32(field(this, ARMOR_RATING));
        typed_call!(
            draw_f::FAMILY,
            0x0040_ebd0,
            draw_f::helpers::float_min(e, rating, cap)
        )
    } else {
        e.mem.f32(field(this, ARMOR_RATING))
    }
}

// Typed from 008d24a0
/// The hand-to-hand damage: `CombatFormulas::CalcHandToHandDamage` with the actor value owner and
/// the two stack floats it writes, the first truncated (`_ftol2`).
pub fn hand_to_hand_damage(e: &mut Engine, this: Ptr) -> i32 {
    let first = e.with_stack(8, |e, block| {
        e.call(
            CALC_HAND_TO_HAND_DAMAGE,
            &args![
                value_owner(this),
                0u32,
                block.addr().wrapping_add(4),
                block.addr()
            ],
        );
        e.mem.f32(block.addr().wrapping_add(4))
    });
    let whole = typed_call!(
        crt::FAMILY,
        0x00ec_62c0,
        crt::math::ftol2_sse(e, f64::from(first))
    );
    crt::low_word(whole) as i32
}

/// An actor's current package (`009344a0`, the AI queries').
#[inline]
fn current_package(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        ai_queries::FAMILY,
        0x0093_44a0,
        ai_queries::queries::current_package(e, this.addr())
    )
}

/// `00493bb0` (the byte at +0x104).
#[inline]
fn byte_at_104(e: &mut Engine, this: Ptr) -> bool {
    typed_call!(
        ai_queries::FAMILY,
        0x0049_3bb0,
        ai_queries::queries::byte_at_104(e, this.addr())
    ) != 0
}

/// `TESPackage::IsInterruptPackage`.
#[inline]
fn is_interrupt_package(e: &mut Engine, package: u32) -> bool {
    typed_call!(
        forms::FAMILY,
        0x0067_8610,
        forms::package::is_interrupt_package(e, package)
    )
}

/// The actor's state (slot 0x214) is 0, 4 or 9, asked anew for each test.
fn state_allows_package(e: &mut Engine, this: Ptr) -> bool {
    e.vcall(this.addr(), 0x214, &[]).u32() == 0
        || e.vcall(this.addr(), 0x214, &[]).u32() == 4
        || e.vcall(this.addr(), 0x214, &[]).u32() == 9
}

/// An object's word at +0x18 (`009611e0`): its type, to the callers here.
#[inline]
fn object_type(e: &mut Engine, object: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x0096_11e0,
        actor_frame::word_at_18(e, Ptr::new(object))
    )
}

/// The object's type is 0xf, 0x13 or 0x20, asked anew for each test.
fn is_excluded_type(e: &mut Engine, object: u32) -> bool {
    object_type(e, object) == 0xf
        || object_type(e, object) == 0x13
        || object_type(e, object) == 0x20
}

// Typed from 008d24f0
/// Puts the actor on a new `SpectatorPackage` unless its current package is of type 0x16, its
/// byte at +0x104 is set, it is in dialogue with the player as its target (slot 0x2c8), its
/// state (slot 0x214) is not 0, 4 or 9, `Actor::ShouldSkipFallOutBehavior(2)`, it has no process,
/// or the process's two objects (slots 0x20c, 0x22c) have the type 0xf, 0x13 or 0x20. Then the
/// process is reset (slots 0x214, 0x644(1)), slot 0x418 runs for the process state 4 or the
/// `00579670` test, the package is made (0xb4 bytes) and takes the current package's flags, an
/// interrupt package queued (slot 0x27c) is ended, the process is told (slot 0x710) and the
/// package installed (slot 0x2f4).
pub fn start_spectator_package(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    if current_package(e, this) != 0 {
        let package = current_package(e, this);
        if typed_call!(
            ai_queries::FAMILY,
            0x0041_ca90,
            ai_queries::queries::package_type(e, package)
        ) == 0x16
        {
            return;
        }
    }
    if byte_at_104(e, this) {
        return;
    }
    if typed_call!(FAMILY, 0x0093_36c0, mobile_object::is_in_dialogue(e, this))
        && e.vcall(t, 0x2c8, &[]).u32() == e.mem.u32(PLAYER)
    {
        return;
    }
    if !state_allows_package(e, this) {
        return;
    }
    if typed_call!(
        FAMILY,
        0x008a_78f0,
        actor_ammo::should_skip_fall_out_behavior(e, this, 2u32)
    ) {
        return;
    }
    let acquired = acquire_process(e, this);
    if acquired == 0 {
        return;
    }
    let first = e.vcall(acquired, 0x20c, &[]).u32();
    if first != 0 && is_excluded_type(e, first) {
        return;
    }
    let second = e.vcall(acquired, 0x22c, &[]).u32();
    if second != 0 && is_excluded_type(e, second) {
        return;
    }
    let process = process_of(e, this);
    e.vcall(process, 0x214, &[]);
    let acquired = acquire_process(e, this);
    e.vcall(acquired, 0x644, &args![1u32]);
    let process = process_of(e, this);
    if e.vcall(process, 0x4bc, &[]).u32() == 4
        || e.call(ACTOR_PREDICATE_579670, &args![this]).bool()
    {
        e.vcall(t, 0x418, &[]);
    }
    let block = e.call(OPERATOR_NEW, &args![0xb4u32]).u32();
    let package = if block != 0 {
        e.call(SPECTATOR_PACKAGE_CONSTRUCT, &args![block]).u32()
    } else {
        0
    };
    let acquired = acquire_process(e, this);
    e.vcall(acquired, 0x28, &[]);
    if current_package(e, this) != 0 {
        let current = current_package(e, this);
        typed_call!(
            forms::FAMILY,
            0x0067_a1b0,
            forms::package_flags::copy_flags_from(e, package, current)
        );
    }
    if acquire_process(e, this) != 0 {
        let acquired = acquire_process(e, this);
        if e.vcall(acquired, 0x27c, &[]).u32() != 0 {
            let acquired = acquire_process(e, this);
            let queued = e.vcall(acquired, 0x27c, &[]).u32();
            if is_interrupt_package(e, queued) {
                typed_call!(
                    FAMILY,
                    0x0088_1680,
                    actor_core_packages::end_interrupt_package(e, this, false)
                );
            }
        }
    }
    let acquired = acquire_process(e, this);
    e.vcall(acquired, 0x710, &args![this]);
    e.vcall(t, 0x2f4, &args![package, 0u32, 1u32]);
}

// Typed from 008d2800
/// Puts the actor on `package` when it may: not with its byte at +0x104 set, its slot 0x22c(0),
/// alarmed, fleeing, its slot 0x448, a package `00810fd0` counts above 1, a state (slot 0x214)
/// other than 0, 4 or 9, or no package. Then the process is reset (slots 0x214, 0x644(1)), a
/// current interrupt package ended, the process told (slots 0x28, 0x710), the package installed
/// (slot 0x2f4(package, 0, 0)), `00881830(package, 1)` and the process's slot 0x284(0); true.
pub fn request_package(e: &mut Engine, this: Ptr, package: Ptr) -> bool {
    let t = this.addr();
    if byte_at_104(e, this) {
        return false;
    }
    if e.vcall(t, 0x22c, &args![0u32]).bool() {
        return false;
    }
    if typed_call!(FAMILY, 0x008a_61b0, actor_alert::is_alarmed(e, this)) {
        return false;
    }
    if typed_call!(
        ai_queries::FAMILY,
        0x008a_6650,
        ai_queries::queries::is_fleeing(e, t, 0)
    ) {
        return false;
    }
    if e.vcall(t, 0x448, &[]).bool() {
        return false;
    }
    if !package.is_null() && e.call(0x0081_0fd0, &args![package]).i32() > 1 {
        return false;
    }
    if !state_allows_package(e, this) {
        return false;
    }
    if package.is_null() {
        return false;
    }
    let process = process_of(e, this);
    e.vcall(process, 0x214, &[]);
    let acquired = acquire_process(e, this);
    e.vcall(acquired, 0x644, &args![1u32]);
    if current_package(e, this) != 0 {
        let current = current_package(e, this);
        if is_interrupt_package(e, current) {
            typed_call!(
                FAMILY,
                0x0088_1680,
                actor_core_packages::end_interrupt_package(e, this, false)
            );
        }
    }
    let acquired = acquire_process(e, this);
    e.vcall(acquired, 0x28, &[]);
    let acquired = acquire_process(e, this);
    e.vcall(acquired, 0x710, &args![this]);
    e.vcall(t, 0x2f4, &args![package, 0u32, 0u32]);
    typed_call!(
        FAMILY,
        0x0088_1830,
        actor_core_packages::add_to_count(e, package, 1i32)
    );
    let process = process_of(e, this);
    e.vcall(process, 0x284, &args![0u32]);
    true
}

// Typed from 008d29b0
/// `pBiped` replaced: the old one (unless it is `biped`, which ends it at once) released through
/// its deleting destructor (`00418e00(old, 1)`) for the player, or `GarbageCollector::Add_ov4`
/// (`00868560`) for any other actor.
pub fn set_biped(e: &mut Engine, this: Ptr, biped: Ptr) {
    let old = e.mem.u32(field(this, BIPED));
    if old != 0 {
        if old == biped.addr() {
            return;
        }
        if this.addr() == e.mem.u32(PLAYER) {
            e.call(0x0041_8e00, &args![old, 1u32]);
        } else {
            e.call(0x0086_8560, &args![old]);
        }
    }
    e.mem.set_u32(field(this, BIPED), biped.addr());
}

// Typed from 008d2a40
/// `bTrespassing` from `00546da0(cell, this)` for the parent cell (`008d6f30`), false without one.
pub fn update_trespassing(e: &mut Engine, this: Ptr) {
    let cell = typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, this.addr())
    );
    let inside = if cell == 0 {
        0
    } else {
        e.call(0x0054_6da0, &args![cell, this]).u8()
    };
    e.mem.set_u8(field(this, TRESPASSING), inside);
}

/// The package builder `008d2a80` and `008d2db0` share: nothing for an actor with its byte at
/// +0x104 set. Otherwise the process is reset (slot 0x210(0, this), 0x644(0), 0x22c), a current
/// interrupt package ended (slot 0x288), and a package of `package_type` made: flagged
/// (`00826b40`, `00826b90`), located at this actor (a `PackageLocation` of type 0, freed after),
/// a new `PackageTarget` (freed after) of the type word `target_flag` set to `target`, the
/// process told (slot 0x28) and its package extra data copied into the extra data list when it
/// runs a package (slot 0x22c); `extra` goes to the process's slot 0x540; the package installed
/// (slot 0x2f4(package, 0, 1)) and `008a8060(target)`.
fn start_target_package(
    e: &mut Engine,
    this: Ptr,
    package_type: i32,
    target_flag: u32,
    target: Ptr,
    extra: Option<(u32, u8, u32)>,
) {
    let t = this.addr();
    if byte_at_104(e, this) {
        return;
    }
    let process = process_of(e, this);
    e.vcall(process, 0x210, &args![0u32, this]);
    let acquired = acquire_process(e, this);
    e.vcall(acquired, 0x644, &args![0u32]);
    let acquired = acquire_process(e, this);
    e.vcall(acquired, 0x22c, &[]);
    if current_package(e, this) != 0 {
        let current = current_package(e, this);
        if is_interrupt_package(e, current) {
            e.vcall(t, 0x288, &[]);
        }
    }
    let package = typed_call!(
        forms::FAMILY,
        0x0067_0b90,
        forms::package::create_package(e, package_type)
    );
    e.call(0x0082_6b40, &args![package, 1u32]);
    e.call(0x0082_6b90, &args![package, 1u32]);
    let block = e.call(OPERATOR_NEW, &args![0xcu32]).u32();
    let location = if block != 0 {
        e.call(0x0067_f030, &args![block]).u32()
    } else {
        0
    };
    e.call(0x0067_f140, &args![location, 0u32]);
    e.call(0x0067_f3c0, &args![location, this]);
    typed_call!(
        forms::FAMILY,
        0x0067_1d30,
        forms::package::set_location(e, package, location)
    );
    if location != 0 {
        e.call(0x0067_0b30, &args![location, 1u32]);
    }
    let block = e.call(OPERATOR_NEW, &args![0x10u32]).u32();
    let package_target = if block != 0 {
        typed_call!(
            forms::FAMILY,
            0x0067_ff70,
            forms::package_target::construct(e, block)
        )
    } else {
        0
    };
    typed_call!(
        forms::FAMILY,
        0x0067_2fc0,
        forms::package::set_target(e, package, package_target)
    );
    if package_target != 0 {
        e.call(0x007b_3fa0, &args![package_target, 1u32]);
    }
    e.call(0x0098_4f60, &args![package, target_flag]);
    let package_target = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
    typed_call!(
        forms::FAMILY,
        0x0068_00b0,
        forms::package_target::set_targ_type(e, package_target, 0)
    );
    let package_target = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
    typed_call!(
        forms::FAMILY,
        0x0068_0110,
        forms::package_target::set_targ_reference(e, package_target, target.addr())
    );
    let package_target = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
    typed_call!(
        cell_refs::FAMILY,
        0x0040_3550,
        cell_refs::extra_list::set_next(e, package_target, 0)
    );
    let acquired = acquire_process(e, this);
    e.vcall(acquired, 0x28, &[]);
    let process = process_of(e, this);
    if e.vcall(process, 0x22c, &[]).u32() != 0 {
        let process = process_of(e, this);
        let done_once = e.vcall(process, 0x5a4, &[]).u8();
        let activated = e.vcall(process, 0x4e8, &[]).u8();
        let action_complete = e.vcall(process, 0x11c, &[]).u8();
        let package_target = e.vcall(process, 0x128, &[]).u32();
        let index = e.vcall(process, 0x23c, &[]).i32();
        let running = e.vcall(process, 0x22c, &[]).u32();
        let list = e.call(EXTRA_DATA_LIST, &args![this]).u32();
        typed_call!(
            extra_data::FAMILY,
            0x0041_c930,
            extra_data::packages::set_package(
                e,
                list,
                running,
                index,
                package_target,
                action_complete,
                activated,
                done_once
            )
        );
    }
    if let Some((first, flag, second)) = extra {
        let process = process_of(e, this);
        e.vcall(process, 0x540, &args![first, flag, second]);
    }
    e.vcall(t, 0x2f4, &args![package, 0u32, 1u32]);
    typed_call!(FAMILY, 0x008a_8060, actor_ammo::start_package_1b(e, target));
}

// Typed from 008d2a80
/// Puts the actor on a new package of type 0x26 aimed at `target` (the target type word 0x2f).
pub fn start_package_0x26(e: &mut Engine, this: Ptr, target: Ptr) {
    start_target_package(e, this, 0x26, 0x2f, target, None);
}

// Typed from 008d2db0
/// Puts the actor on a new package of type 0x25 aimed at `target` (the target type word 0x1d),
/// with the process's slot 0x540(`second`, `flag`, `third`) before it is installed.
pub fn start_package_0x25(
    e: &mut Engine,
    this: Ptr,
    target: Ptr,
    second: u32,
    third: u32,
    flag: u8,
) {
    start_target_package(e, this, 0x25, 0x1d, target, Some((second, flag, third)));
}

/// A worn item's form cast (`__RTDynamicCast`) from `TESBoundObject` to `to`.
fn cast_item(e: &mut Engine, item: u32, to: u32) -> u32 {
    let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
    e.call(
        RT_DYNAMIC_CAST,
        &args![form, 0u32, TYPE_BOUND_OBJECT, to, 0u32],
    )
    .u32()
}

// Typed from 008d3110
/// `Character::GetClothingValue` (Xbox PDB): over the 20 worn-item slots, each armour piece adds
/// `base + scale * ItemChange::GetItemValue(item)` of the armour settings, and each clothing piece
/// that is not armour of the clothing settings; a total above the double at `01017a40` becomes
/// the float at `01016410`. Every item found is released.
pub fn clothing_value(e: &mut Engine, this: Ptr) -> f32 {
    let mut total = 0.0f32;
    let list = e.call(EXTRA_DATA_LIST, &args![this]).u32();
    let changes = typed_call!(
        extra_data::FAMILY,
        0x0041_8520,
        extra_data::access::container_changes(e, list)
    );
    if changes != 0 {
        for slot in 0..0x14u32 {
            let item = e.call(GET_WORN_ITEM, &args![changes, slot, 0u32]).u32();
            if item == 0 {
                continue;
            }
            let armour = cast_item(e, item, TYPE_ARMOUR);
            let clothing = cast_item(e, item, TYPE_CLOTHING);
            let settings = if armour != 0 {
                Some(SETTINGS_ARMOUR_VALUE)
            } else if clothing != 0 {
                Some(SETTINGS_CLOTHING_VALUE)
            } else {
                None
            };
            if let Some([scale, base]) = settings {
                let value = e.call(ITEM_VALUE, &args![item]).f64();
                let scale_at = setting_value(e, scale);
                let product = f64::from(e.mem.f32(scale_at)) * value;
                let base_at = setting_value(e, base);
                let sum = f64::from(e.mem.f32(base_at)) + product;
                total = to_float(sum + f64::from(total));
            }
            e.call(RELEASE_WORN_ITEM, &args![item, 1u32]);
        }
    }
    if f64::from(total) > e.mem.f64(CLOTHING_CAP_COMPARE) {
        total = e.mem.f32(CLOTHING_CAP_VALUE);
    }
    total
}

// Typed from 008d3290
/// The float value of the setting `fCharacterDefaultTurningSpeed` (`011cd0fc`).
pub fn default_turning_speed(e: &mut Engine, _this: Ptr) -> f32 {
    let at = setting_value(e, SETTING_OF_8D3290);
    e.mem.f32(at)
}

// Typed from 008d32b0
/// `008a9020(argument)`'s 16-bit answer.
pub fn forward_8a9020(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    typed_call!(
        FAMILY,
        0x008a_9020,
        actor_save_load::save_size_old(e, this, argument)
    )
}

// Typed from 008d32f0
/// `008a9380(argument)`.
pub fn forward_8a9380(e: &mut Engine, this: Ptr, argument: u32) {
    typed_call!(
        FAMILY,
        0x008a_9380,
        actor_save_load::save_game_old(e, this, argument)
    );
}

// Typed from 008d3310
/// `008a9940(first, second)`.
pub fn forward_8a9940(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    typed_call!(
        FAMILY,
        0x008a_9940,
        actor_save_load::load_game_old(e, this, first, second)
    );
}

// Typed from 008d3330
/// `008aa210(argument)`, then the armour cache reset to -1.0 when the save/load game's
/// `0055f5b0` says so.
pub fn forward_8aa210(e: &mut Engine, this: Ptr, argument: u32) {
    typed_call!(
        FAMILY,
        0x008a_a210,
        actor_save_load::revert_game(e, this, argument)
    );
    let object = e.mem.u32(SAVE_LOAD_GAME);
    if e.call(0x0055_f5b0, &args![object]).bool() {
        store_minus_one(e, this, ARMOR_RATING);
        store_minus_one(e, this, ARMOR_THRESHOLD);
    }
}

// Typed from 008d3380
/// `008aa4c0(first, second)`.
pub fn forward_8aa4c0(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    typed_call!(
        FAMILY,
        0x008a_a4c0,
        actor_save_load::init_load_game(e, this, first, second)
    );
}

// Typed from 008d33a0
/// The save: `Actor`'s (`008aaf40`), then `bTrespassing` and `bGuard`, a byte each.
pub fn save_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    typed_call!(
        FAMILY,
        0x008a_af40,
        actor_save_buffer::save_game(e, this, word_as(buffer))
    );
    e.call(
        BUFFER_WRITE,
        &args![buffer, field(this, TRESPASSING), 1u32, 0u32],
    );
    e.call(BUFFER_WRITE, &args![buffer, field(this, GUARD), 1u32, 0u32]);
}

/// A read of `size` bytes into a stack local that is then dropped.
fn read_discarded(e: &mut Engine, buffer: Ptr, size: u32) {
    e.with_stack(size, |e, local| {
        e.call(BUFFER_READ, &args![buffer, local, size]);
    });
}

/// The load buffer's version byte (its slot 0) is below 9.
fn old_version(e: &mut Engine, buffer: Ptr) -> bool {
    e.vcall(buffer.addr(), 0, &[]).u8() < 9
}

// Typed from 008d33f0
/// The load: `Actor`'s (`008ab3a0`), then for a version below 9 a byte and a word read and
/// dropped, `bTrespassing` and `bGuard`, and for a version below 9 a byte and two words dropped.
pub fn load_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    e.call(0x008a_b3a0, &args![this, buffer]);
    if old_version(e, buffer) {
        read_discarded(e, buffer, 1);
        read_discarded(e, buffer, 4);
    }
    e.call(BUFFER_READ, &args![buffer, field(this, TRESPASSING), 1u32]);
    e.call(BUFFER_READ, &args![buffer, field(this, GUARD), 1u32]);
    if old_version(e, buffer) {
        read_discarded(e, buffer, 1);
        read_discarded(e, buffer, 4);
        read_discarded(e, buffer, 4);
    }
}

// Typed from 008d34b0
/// `008abc40(argument)`.
pub fn forward_8abc40(e: &mut Engine, this: Ptr, argument: u32) {
    typed_call!(
        FAMILY,
        0x008a_bc40,
        actor_save_buffer::finish_init_load(e, this, argument)
    );
}

// Typed from 008d34d0
/// `008abfe0(argument)`.
pub fn forward_8abfe0(e: &mut Engine, this: Ptr, argument: u32) {
    typed_call!(
        FAMILY,
        0x008a_bfe0,
        actor_save_buffer::finish_load_game(e, this, argument)
    );
}

// Typed from 008d34f0
/// `008ac1e0(argument)`, then the armour rating, threshold and equipped weight -1.0 and the
/// trespassing and guard flags cleared.
pub fn reset(e: &mut Engine, this: Ptr, argument: u32) {
    typed_call!(
        FAMILY,
        0x008a_c1e0,
        actor_save_buffer::revert(e, this, argument)
    );
    store_minus_one(e, this, ARMOR_RATING);
    store_minus_one(e, this, ARMOR_THRESHOLD);
    store_minus_one(e, this, EQUIPPED_WEIGHT);
    e.mem.set_u8(field(this, TRESPASSING), 0);
    e.mem.set_u8(field(this, GUARD), 0);
}

/// The name's byte `index` (its text asked anew through `0043b1b0` for each read), signed.
fn name_char(e: &mut Engine, name: u32, index: u32) -> i8 {
    let text = e.call(NAME_TEXT, &args![name]).u32();
    e.mem.i8(text.wrapping_add(index))
}

/// The family a value's name picks from its first characters (the exe's switch tables at
/// `008d3d9c` on): `(first, second, third)`, -1 where unset; `first` goes to slot 0xdc, `second`
/// to 0xe0, `third` to 0xe4.
fn classify_name(e: &mut Engine, name: u32) -> (i32, i32, i32) {
    let mut first = -1;
    let mut second = -1;
    let mut third = -1;
    let is = |c: i8, b: u8| c == b as i8;
    let c0 = name_char(e, name, 0);
    if (i32::from(c0) - 0x41) as u32 > 0x16 {
        return (first, second, third);
    }
    match c0 as u8 {
        b'A' => {
            if is(name_char(e, name, 1), b'n') {
                first = 0;
            } else {
                third = 0;
            }
        }
        b'B' => match name_char(e, name, 1) as u8 {
            b'M' => third = 2,
            b'i' => third = 1,
            b'l' => second = i32::from(!is(name_char(e, name, 5), b'L')),
            b'r' => match name_char(e, name, 4) as u8 {
                b'D' => {
                    second = if is(name_char(e, name, 8), b'L') {
                        2
                    } else {
                        3
                    }
                }
                b'I' => {
                    second = if is(name_char(e, name, 6), b'L') {
                        4
                    } else {
                        5
                    }
                }
                b'U' => {
                    second = if is(name_char(e, name, 6), b'L') {
                        6
                    } else {
                        7
                    }
                }
                _ => {}
            },
            _ => {}
        },
        b'C' => {
            if is(name_char(e, name, 1), b'o') {
                first = 0xe;
            } else {
                third = 3;
            }
        }
        b'D' => third = 4,
        b'E' => {
            third = if is(name_char(e, name, 1), b'e') {
                5
            } else {
                6
            }
        }
        b'F' => {
            if is(name_char(e, name, 1), b'e') {
                first = 1;
            } else {
                third = 7;
            }
        }
        b'H' => match name_char(e, name, 4) as u8 {
            b'P' => second = 0xe,
            b'R' => second = 0xf,
            b'Y' => second = 0x10,
            b'y' => first = 2,
            _ => {}
        },
        b'I' => third = 8,
        b'K' => third = 9,
        b'L' => match name_char(e, name, 4) as u8 {
            b'D' => second = 8,
            b'L' => second = 9,
            b'R' => second = 10,
            b'U' => second = 11,
            _ => {}
        },
        b'M' => match name_char(e, name, 5) as u8 {
            b'a' => first = 0xc,
            b'e' => first = 5,
            b'f' => first = 6,
            b'l' => first = 10,
            b'n' => {
                first = if is(name_char(e, name, 6), b'n') {
                    7
                } else {
                    0xb
                }
            }
            b'o' => first = 8,
            b'r' => first = 9,
            _ => {}
        },
        b'N' => third = 10,
        b'O' => {
            third = if is(name_char(e, name, 1), b'h') {
                0xb
            } else {
                0xc
            }
        }
        b'P' => first = 0xd,
        b'R' => third = 0xd,
        b'S' => match name_char(e, name, 1) as u8 {
            b'a' => first = 3,
            b'q' => {
                second = if is(name_char(e, name, 6), b'L') {
                    0xc
                } else {
                    0xd
                }
            }
            b'u' => first = 4,
            _ => {}
        },
        b'T' => third = 0xe,
        b'W' => third = 0xf,
        _ => {}
    }
    (first, second, third)
}

/// The process's animation object `which` (0 to 2) as `found`, or, when missing, made from its
/// animation global (`004ade00(base form, word)`; the first two cast through `00653270` to the
/// class at `011d5bf8`) and stored through the process's slot 0x794, 0x79c or 0x7a4.
fn animation_object(e: &mut Engine, this: Ptr, found: u32, base_form: u32, which: usize) -> u32 {
    if found != 0 {
        return found;
    }
    let word = match which {
        0 => typed_call!(FAMILY, 0x008d_3f70, animation_word_a(e)),
        1 => typed_call!(FAMILY, 0x008d_3f80, animation_word_b(e)),
        _ => typed_call!(FAMILY, 0x008d_3f90, animation_word_c(e)),
    };
    let made = e.call(0x004a_de00, &args![base_form, word]).u32();
    let object = if which < 2 {
        typed_call!(
            dispatch::FAMILY,
            0x0065_3270,
            dispatch::scene::cast_if(e, 0x011d_5bf8, made)
        )
    } else {
        made
    };
    let process = process_of(e, this);
    e.vcall(process, [0x794, 0x79c, 0x7a4][which], &args![object]);
    object
}

// Typed from 008d3550
/// The per-frame update: `Actor`'s (`00888b50(delta)`); then, unless this is the player out of
/// third person (`004eaf60`) or it has no base form (slot 0x1d0) or process, the process's three
/// animation objects (slots 0x790, 0x798, 0x7a0, made from the three animation globals and stored
/// through 0x794, 0x79c, 0x7a4 when missing). With the first's flag 2 (`004f0140`), the second not
/// frozen (`00456610`) and all three there, the third's type's frozen test goes to both face
/// targets (slot 0x100, `0064cc90`); unfrozen, each of the third's float controllers
/// (`00a5c570`, `0045bad0`) with a value (`00508100`) not below 0.0 and a name not empty hands
/// the value, by the family its name picks, to both targets' slot 0xdc, 0xe0 or 0xe4.
pub fn update(e: &mut Engine, this: Ptr, delta: f32) {
    let t = this.addr();
    let delta = f32::from_bits(x87_quiet_bits(delta.to_bits()));
    typed_call!(FAMILY, 0x0088_8b50, actor_p2_update::update(e, this, delta));
    let player = e.mem.u32(PLAYER);
    if t == player
        && typed_call!(
            game_update::FAMILY,
            0x004e_af60,
            game_update::readers::third_person(e, player)
        ) == 0
    {
        return;
    }
    let base_form = e.vcall(t, 0x1d0, &[]).u32();
    if base_form == 0 || process_of(e, this) == 0 {
        return;
    }
    let process = process_of(e, this);
    let a = e.vcall(process, 0x790, &[]).u32();
    let process = process_of(e, this);
    let b = e.vcall(process, 0x798, &[]).u32();
    let process = process_of(e, this);
    let c = e.vcall(process, 0x7a0, &[]).u32();
    let a = animation_object(e, this, a, base_form, 0);
    let b = animation_object(e, this, b, base_form, 1);
    let c = animation_object(e, this, c, base_form, 2);
    if a != 0
        && !typed_call!(
            animation::FAMILY,
            0x004f_0140,
            animation::bip::flag_2(e, Ptr::new(a))
        )
    {
        return;
    }
    if b != 0 && e.call(0x0045_6610, &args![b]).bool() {
        return;
    }
    if c == 0 || a == 0 || b == 0 {
        return;
    }
    let kind = object_type(e, c);
    let frozen = e.call(0x0045_6610, &args![kind]).u8();
    for object in [a, b] {
        let target = e.vcall(object, 0x100, &[]).u32();
        e.call(0x0064_cc90, &args![target, u32::from(frozen)]);
    }
    if frozen != 0 {
        return;
    }
    let controllers = typed_call!(
        scene::FAMILY,
        0x00a5_c570,
        scene::passes::get_controller(e, Ptr::new(c), Ptr::new(0x011f_3728))
    );
    let count = typed_call!(FAMILY, 0x008d_3ed0, controller_count(e, controllers));
    let zero = e.mem.f64(ZERO_DOUBLE);
    for index in 0..count {
        let entry = typed_call!(FAMILY, 0x008d_3f10, controller_entry(e, controllers, index));
        let element = e
            .vcall(controllers.addr(), 0xc4, &args![index & 0xffff])
            .u32();
        if !typed_call!(
            multibound::FAMILY,
            0x0045_bad0,
            multibound::getters::is_exactly(e, 0x011f_3e58, Ptr::new(element))
        ) || element == 0
        {
            continue;
        }
        let value = e.call(0x0050_8100, &args![element]).f32();
        let name_source = e.call(0x00a4_1590, &args![entry]).u32();
        e.with_stack(4, |e, name| {
            let name = name.addr();
            e.call(NAME_COPY, &args![name, name_source]);
            if f64::from(value) >= zero && name_char(e, name, 0) != 0 {
                let (first, second, third) = classify_name(e, name);
                let pick = if first != -1 {
                    Some((0xdcu32, first))
                } else if second != -1 {
                    Some((0xe0, second))
                } else if third != -1 {
                    Some((0xe4, third))
                } else {
                    None
                };
                if let Some((slot, which)) = pick {
                    for object in [a, b] {
                        let target = e.vcall(object, 0x100, &[]).u32();
                        e.vcall(target, slot, &args![which, value]);
                    }
                }
            }
            e.call(NAME_DESTRUCT, &args![name]);
        });
    }
}

// Typed from 008d3ed0
/// The count of the array at `this + 0x38`: its head's (`00559450`) word at +8 (`0044ddc0`), or 0
/// without a head.
pub fn controller_count(e: &mut Engine, this: Ptr) -> u32 {
    let at = field(this, 0x38);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, at)) == 0 {
        return 0;
    }
    let head = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, at));
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, head))
}

// Typed from 008d3f10
/// Element `index` of the array at `this + 0x38` (its head through `00559450`, then `008d3f40`).
pub fn controller_entry(e: &mut Engine, this: Ptr, index: u32) -> Ptr {
    let head = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, field(this, 0x38))
    );
    typed_call!(FAMILY, 0x008d_3f40, array_element(e, Ptr::new(head), index))
}

// Typed from 008d3f40
/// The address of element `index` (16 bytes each, from the word at +0x10) when `index` is below
/// the count at +8, else null.
pub fn array_element(e: &mut Engine, this: Ptr, index: u32) -> Ptr {
    if index < e.mem.u32(field(this, 8)) {
        Ptr::new(
            index
                .wrapping_mul(0x10)
                .wrapping_add(e.mem.u32(field(this, 0x10))),
        )
    } else {
        Ptr::NULL
    }
}

// Typed from 008d3f70
/// The first animation global (`011c6240`).
pub fn animation_word_a(e: &mut Engine) -> u32 {
    e.mem.u32(ANIMATION_WORDS[0])
}

// Typed from 008d3f80
/// The second animation global (`011c6244`).
pub fn animation_word_b(e: &mut Engine) -> u32 {
    e.mem.u32(ANIMATION_WORDS[1])
}

// Typed from 008d3f90
/// The third animation global (`011c6248`).
pub fn animation_word_c(e: &mut Engine) -> u32 {
    e.mem.u32(ANIMATION_WORDS[2])
}

/// `Interface::GetPipboy` (`00705990`, the interface family's).
#[inline]
fn pipboy(e: &mut Engine) -> u32 {
    typed_call!(
        interface::FAMILY,
        0x0070_5990,
        interface::interface_cpp::interface_get_pipboy(e)
    )
}

// Typed from 008d3fa0
/// `Character::Reset3D` (Xbox PDB): nothing without a 3D (`0043fcd0`). On a thread that has to
/// queue it (`008c7aa0`) the reset goes to the task queue (`0087b5c0` on `004537b0`'s object).
/// Otherwise the process's slot 0x468 runs with 1, 2, 4 and 0x10 and its slot 0x464 with the
/// actor, between the Pipboy's (`00705990`) slots 0x28 and 0x24 for the player; a process whose
/// word at +0x28 is 0 gets its cached height 0.0 (`008854b0`).
pub fn reset_3d(e: &mut Engine, this: Ptr) {
    if typed_call!(
        dispatch::FAMILY,
        0x0043_fcd0,
        dispatch::scene::reference_3d(e, this)
    )
    .is_null()
    {
        return;
    }
    if typed_call!(FAMILY, 0x008c_7aa0, actor_update::thread_is_special(e)) {
        let queue = typed_call!(FAMILY, 0x0045_37b0, actor_update::current_object(e));
        e.call(0x0087_b5c0, &args![queue, this]);
        return;
    }
    if this.addr() == e.mem.u32(PLAYER) {
        let pipboy = pipboy(e);
        e.vcall(pipboy, 0x28, &[]);
    }
    for mask in [1u32, 2, 4, 0x10] {
        let acquired = acquire_process(e, this);
        e.vcall(acquired, 0x468, &args![mask]);
    }
    let acquired = acquire_process(e, this);
    e.vcall(acquired, 0x464, &args![this]);
    if this.addr() == e.mem.u32(PLAYER) {
        let pipboy = pipboy(e);
        e.vcall(pipboy, 0x24, &[]);
    }
    let process = process_of(e, this);
    if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 0 {
        typed_call!(
            FAMILY,
            0x0088_54b0,
            actor_update::set_cached_height(e, Ptr::new(process), 0.0)
        );
    }
}
