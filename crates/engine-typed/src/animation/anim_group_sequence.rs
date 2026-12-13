//! `BSAnimGroupSequence` (Xbox PDB): the animation sequence's own functions - its destructor,
//! clone, viewer strings, scaled time, the rebind of its interpolators to its owner's target (by
//! tag and by name), its priority, its save and load (both formats), its deactivate, and the small
//! helpers the linker placed around it.
//!
//! Fields as the code reads them (Xbox PDB, the same offsets on PC): the interpolator array's
//! size (+0xc), the array (+0x14, 0x10 bytes an item: the controller +4, the blend interpolator
//! +8, the blend index +0xc, the priority +0xd), the ID tag array (+0x18, 0x14 bytes each), the
//! last time, weighted last time and owner (+0x34, +0x38, +0x40), the state and offset (+0x44,
//! +0x48), the two fields after the offset (+0x4c, +0x50), the destination frame (+0x54), the
//! accumulation root's name and root (+0x5c, +0x60) and the animation group (+0x74).
//!
//! **Native.** The exe's order of work and calls. Callees that are native are typed calls into
//! their families (the controller sequence's, the sequence's scaled time, the fixed-string word,
//! the animation group's kind, the bip transform controller's target update, the scene's pointer
//! assignment and flag set, the extra data record's center, the AI's movement and actor frame
//! words); the rest stay by address. Every virtual call stays virtual. Floats go through the x87
//! helpers, which round as the running thread's control word does.

use super::{anim_group, controller_sequence, sequence, FAMILY};
use crate::crt;
use crate::{ai, dispatch, extra_data, scene};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_quiet, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// The class's vtable, the global word one helper returns, and the invalid blend index byte.
const BS_ANIM_GROUP_SEQUENCE_VTABLE: u32 = 0x0101_de3c;
const FALLBACK_NODE_GLOBAL: u32 = 0x011c_61c8;
const INVALID_BLEND_INDEX: u32 = 0x0109_6968;
/// The sequence's fields.
const SEQUENCE_ARRAY_SIZE: u32 = 0xc;
const SEQUENCE_INTERP_ARRAY: u32 = 0x14;
const SEQUENCE_ID_TAG_ARRAY: u32 = 0x18;
const SEQUENCE_LAST_TIME: u32 = 0x34;
const SEQUENCE_WEIGHTED_LAST_TIME: u32 = 0x38;
const SEQUENCE_OWNER: u32 = 0x40;
const SEQUENCE_STATE: u32 = 0x44;
const SEQUENCE_OFFSET: u32 = 0x48;
const SEQUENCE_AFTER_OFFSET_1: u32 = 0x4c;
const SEQUENCE_AFTER_OFFSET_2: u32 = 0x50;
const SEQUENCE_DEST_FRAME: u32 = 0x54;
const SEQUENCE_ACCUM_ROOT_NAME: u32 = 0x5c;
const SEQUENCE_ACCUM_ROOT: u32 = 0x60;
const SEQUENCE_ANIM_GROUP: u32 = 0x74;
/// An IDTag's size.
const ID_TAG_SIZE: u32 = 0x14;
/// The save/load object and its methods: a version byte, a write and a read of bytes.
const SAVE_LOAD_OBJECT: u32 = 0x011d_e45c;
const SAVE_LOAD_VERSION: u32 = 0x008d_f040;
const SAVE_LOAD_WRITE: u32 = 0x0085_79b0;
const SAVE_LOAD_READ: u32 = 0x0085_79e0;
/// A load buffer's read (`00864980`, `RET 8`: address, size).
const LOAD_BUFFER_READ: u32 = 0x0086_4980;
/// The owner's target (`00537bd0`), the accumulation root's name lookup (`00413f40`), the base
/// ID-tag tread test (`00a31910`), the fixed string's characters (`0043b1b0`), the string
/// comparison (`00404dc0`), the warning printer (`005b5e40`) and its message (`010238b0`).
const OWNER_TARGET: u32 = 0x0053_7bd0;
const NAME_OF: u32 = 0x0041_3f40;
const FIXED_STRING_CHARS: u32 = 0x0043_b1b0;
const STRING_COMPARE: u32 = 0x0040_4dc0;
const WARNING: u32 = 0x005b_5e40;
const NO_NAME_MESSAGE: u32 = 0x0102_38b0;
/// The base bodies and helpers the wrappers forward to: the clone (`00a344f0`), the viewer
/// strings (`00a34540`), the destructor (`00a35640`), the sequence's scaled time (`00a30970`),
/// deactivate (`00a35030`), and the temporary sequence's builder (`00a35700`).
const SEQUENCE_DESTRUCTOR: u32 = 0x00a3_5640;
const DEACTIVATE_BASE: u32 = 0x00a3_5030;
const BUILD_TEMPORARY: u32 = 0x00a3_5700;
/// The temporary pointer's init (`00633c90`), the game heap (`00aa13e0`) and the sequence's
/// constructor (`004ee9f0`).
const POINTER_INIT: u32 = 0x0063_3c90;
const GAME_HEAP: u32 = 0x00aa_13e0;
const SEQUENCE_CONSTRUCT: u32 = 0x004e_e9f0;
/// The `NiObjectNET` controller lookup (`00a5c570`) with the RTTI records it is asked for
/// (`NiTimeController`'s and the multi-target transform controller's), and the object the
/// accumulation root's 3D comes from (`009611e0`).
const RTTI_TIME_CONTROLLER: u32 = 0x0120_31b8;
const RTTI_MULTI_TARGET_TRANSFORM: u32 = 0x011f_36bc;
/// `BSTransCon::UpdateAllButTarget` (`004f0380`): overridable (kNVSE hooks it), so by address.
const UPDATE_ALL_BUT_TARGET: u32 = 0x004f_0380;
/// `FLT_MAX` (`01023850`), loaded and negated.
const FLOAT_MAX: u32 = 0x0102_3850;

fn at(this: u32, offset: u32) -> u32 {
    this.wrapping_add(offset)
}

/// The address of IDTag `index` (0x14 bytes each) of the sequence.
fn id_tag(e: &Engine, this: u32, index: u32) -> u32 {
    e.mem
        .u32(at(this, SEQUENCE_ID_TAG_ARRAY))
        .wrapping_add(index.wrapping_mul(ID_TAG_SIZE))
}

/// Drops interpolator `index`: its controller pointer set to null (through `0066b0d0`), its blend
/// interpolator cleared and its blend index set to the invalid byte.
fn drop_interpolator(e: &mut Engine, this: u32, index: u32) {
    let items = e.mem.u32(at(this, SEQUENCE_INTERP_ARRAY));
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(
            e,
            Ptr::new(items.wrapping_add(index << 4).wrapping_add(4)),
            Ptr::new(0)
        )
    );
    let items = e.mem.u32(at(this, SEQUENCE_INTERP_ARRAY));
    e.mem
        .set_u32(items.wrapping_add(index << 4).wrapping_add(8), 0);
    let items = e.mem.u32(at(this, SEQUENCE_INTERP_ARRAY));
    let invalid = e.mem.u8(INVALID_BLEND_INDEX);
    e.mem
        .set_u8(items.wrapping_add(index << 4).wrapping_add(0xc), invalid);
}

/// The version byte of the save/load object.
fn save_load_version(e: &mut Engine) -> u8 {
    let object = e.mem.u32(SAVE_LOAD_OBJECT);
    e.call(SAVE_LOAD_VERSION, &args![object]).u8()
}

/// Writes or reads `size` bytes at `at` through the save/load object.
fn save_load_bytes(e: &mut Engine, function: u32, at: u32, size: u32) {
    let object = e.mem.u32(SAVE_LOAD_OBJECT);
    e.call(function, &args![object, at, size]);
}

/// The tail both loads share: the two fields after the offset set to `-FLT_MAX`, then the
/// scaled time for `time` (its result dropped).
fn reset_after_load(e: &mut Engine, this: u32, time: f32) {
    for field in [SEQUENCE_AFTER_OFFSET_1, SEQUENCE_AFTER_OFFSET_2] {
        let max = e.mem.u32(FLOAT_MAX);
        e.mem
            .set_u32(at(this, field), x87_quiet_bits(max) ^ 0x8000_0000);
    }
    // kNVSE overrides it (overridable.tsv): by address, as the translation now calls it.
    e.call(0x004e_ec60, &args![this, x87_quiet(time)]);
}

// Typed from 004eeb00
/// `BSAnimGroupSequence::~BSAnimGroupSequence` (`thiscall`): the class's vtable stored, the
/// animation group released (`0045cec0`) and the `NiControllerSequence` destructor (`00a35640`).
pub fn destructor(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, BS_ANIM_GROUP_SEQUENCE_VTABLE);
    typed_call!(
        dispatch::FAMILY,
        0x0045_cec0,
        dispatch::refs::release_held(e, Ptr::new(at(this, SEQUENCE_ANIM_GROUP)))
    );
    e.call(SEQUENCE_DESTRUCTOR, &args![this]);
}

// Typed from 004eeb60
/// Unnamed in the engine map (`cdecl`, three words): makes a `BSAnimGroupSequence` from `first`
/// and `second`. A temporary pointer (built by `00633c90(temp, 0)`) is filled by
/// `00a35700(first, second, &temp)`; 0x78 bytes are taken from the game heap and, when that
/// succeeded, constructed by `004ee9f0(block, 0, the pointer's object)`; the result (0 for a
/// failed allocation) is assigned to the pointer at `result` (`0066b0d0`) and the temporary is
/// released (`0045cec0`).
pub fn make_sequence(e: &mut Engine, first: u32, second: u32, result: Ptr) {
    e.with_stack(4, |e, temp| {
        e.call(POINTER_INIT, &args![temp, 0u32]);
        e.call(BUILD_TEMPORARY, &args![first, second, temp]);
        let block = e.call(GAME_HEAP, &args![0x78u32]).u32();
        let sequence = if block != 0 {
            let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, temp));
            e.call(SEQUENCE_CONSTRUCT, &args![block, 0u32, object])
                .u32()
        } else {
            0
        };
        typed_call!(
            scene::FAMILY,
            0x0066_b0d0,
            scene::helpers::pointer_assign(e, result, Ptr::new(sequence))
        );
        typed_call!(
            dispatch::FAMILY,
            0x0045_cec0,
            dispatch::refs::release_held(e, temp)
        );
    });
}

// Typed from 004eec20
/// `BSAnimGroupSequence::CreateClone` (`thiscall(this, process)`, `RET 4`): forwards to the base
/// body `00a344f0` and returns its clone.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning_process: Ptr) -> Ptr {
    let clone = typed_call!(
        FAMILY,
        0x00a3_44f0,
        controller_sequence::ni_controller_sequence_create_clone(e, this.cast(), cloning_process)
    );
    clone.cast()
}

// Typed from 004eec40
/// `BSAnimGroupSequence::GetViewerStrings` (`thiscall(this, strings)`, `RET 4`): forwards to the
/// base body `00a34540`.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00a3_4540,
        controller_sequence::ni_controller_sequence_get_viewer_strings(e, this.cast(), strings)
    );
}

// Typed from 004eec60
/// `BSAnimGroupSequence::GetScaledTime` (`thiscall(this, time)`), an address kNVSE overrides: 0.0
/// unless the state (+0x44, signed) is 1 to 3; otherwise the offset plus `time` (through the x87,
/// stored as a float) goes through the sequence's scaled time.
pub fn get_scaled_time(e: &mut Engine, this: u32, time: f32) -> f32 {
    let state = e.mem.u32(at(this, SEQUENCE_STATE)) as i32;
    if state <= 0 || state > 3 {
        return 0.0;
    }
    let offset = e.mem.u32(at(this, SEQUENCE_OFFSET));
    let sum = x87_store32(x87_add(x87_load32(time.to_bits()), x87_m32(offset)));
    typed_call!(
        FAMILY,
        0x00a3_0970,
        sequence::compute_scaled_time(e, Ptr::new(this), f32::from_bits(sum), true)
    )
}

// Typed from 004eecb0
/// Unnamed in the engine map: rebinds the sequence to its owner's target. Without an owner
/// nothing happens. The target is `00537bd0(owner)`; an accumulation root is looked up again by
/// its own name (`00413f40`) through the target's slot 0x8c. Then for each IDTag: the object of
/// the target's slot 0x98 is asked through its slot 0x9c about the tag's name (`006815c0`); when
/// it answers 0, the target's slot 0x90 is called with the name and 0 and the interpolator is
/// dropped.
pub fn rebind_by_tags(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(at(base, SEQUENCE_OWNER)) == 0 {
        return;
    }
    let owner = e.mem.u32(at(base, SEQUENCE_OWNER));
    let target = e.call(OWNER_TARGET, &args![owner]).u32();
    let accum_root = e.mem.u32(at(base, SEQUENCE_ACCUM_ROOT));
    if accum_root != 0 {
        let name = typed_call!(
            extra_data::FAMILY,
            0x0041_3f40,
            extra_data::records::plane_center(e, accum_root)
        );
        let found = e.vcall(target, 0x8c, &args![name]).u32();
        e.mem.set_u32(at(base, SEQUENCE_ACCUM_ROOT), found);
    }
    let mut index = 0u32;
    while index < e.mem.u32(at(base, SEQUENCE_ARRAY_SIZE)) {
        let tag = id_tag(e, base, index);
        let holder = e.vcall(target, 0x98, &args![]).u32();
        let name = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, tag));
        if e.vcall(holder, 0x9c, &args![name]).u32() == 0 {
            let name = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, tag));
            e.vcall(target, 0x90, &args![name, 0u32]);
            drop_interpolator(e, base, index);
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 004eedd0
/// Unnamed in the engine map (`RET 8`): `00a31910(this, first, target, second)`, the target being
/// `00537bd0` on the owner. The exe pushes `second` before calling `00537bd0`, so it is
/// `00a31910`'s third word; its `EAX` is passed back.
pub fn id_tag_tread_test(e: &mut Engine, this: Ptr, first: u32, second: u32) -> u32 {
    let owner = e.mem.u32(at(this.addr(), SEQUENCE_OWNER));
    let target = e.call(OWNER_TARGET, &args![owner]).u32();
    u32::from(typed_call!(
        FAMILY,
        0x00a3_1910,
        controller_sequence::fn_00a31910(e, this.cast(), Ptr::new(first), Ptr::new(target), second)
    ))
}

// Typed from 004eee00
/// Unnamed in the engine map: rebinds the sequence to its owner's target by name. The target is
/// `00537bd0(m_pkOwner)` (the owner is not checked); an accumulation root is looked up again
/// through the target's slot 0x8c with the root's name (+0x5c). Then each interpolator whose
/// IDTag name has no characters (`0043b1b0` of `006815c0(tag)` is null) or is not found through
/// the target's slot 0x8c is dropped.
pub fn rebind_by_names(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let owner = e.mem.u32(at(base, SEQUENCE_OWNER));
    let target = e.call(OWNER_TARGET, &args![owner]).u32();
    if e.mem.u32(at(base, SEQUENCE_ACCUM_ROOT)) != 0 {
        let found = e
            .vcall(target, 0x8c, &args![at(base, SEQUENCE_ACCUM_ROOT_NAME)])
            .u32();
        e.mem.set_u32(at(base, SEQUENCE_ACCUM_ROOT), found);
    }
    let mut index = 0u32;
    while index < e.mem.u32(at(base, SEQUENCE_ARRAY_SIZE)) {
        let tag = id_tag(e, base, index);
        let name = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, tag));
        let chars = e.call(FIXED_STRING_CHARS, &args![name]).u32();
        let keep = chars != 0 && {
            let name = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, tag));
            e.vcall(target, 0x8c, &args![name]).u32() != 0
        };
        if !keep {
            drop_interpolator(e, base, index);
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 004ef970
/// Unnamed in the engine map (`RET 4`): `0043b370(this, low byte of flag, 0x20000)`.
pub fn set_flag_20000(e: &mut Engine, this: Ptr, flag: u32) {
    typed_call!(
        scene::FAMILY,
        0x0043_b370,
        scene::trees::set_flag(e, this, crt::low_byte(flag), 0x20000)
    );
}

// Typed from 004ef990
/// Unnamed in the engine map: the word at `011c61c8` (no arguments are read).
pub fn global_word(e: &mut Engine) -> u32 {
    e.mem.u32(FALLBACK_NODE_GLOBAL)
}

// Typed from 004ef9a0
/// `BSAnimGroupSequence::GetPriority` (`thiscall(this, name, index_out)`, `RET 8`): finds the
/// interpolator whose IDTag name (`0043b1b0(006815c0(tag))`) compares equal to `name`
/// (`00404dc0(chars, name)`, 0 = equal). A tag without characters is reported through
/// `005b5e40(010238b0, chars of the sequence's name)` and skipped. On a match the index is stored
/// at `index_out` when that is not null and the item's priority byte (+0xd) returned; without
/// one, 0.
pub fn get_priority(e: &mut Engine, this: Ptr, name: u32, index_out: Ptr) -> u8 {
    let base = this.addr();
    let mut index = 0u32;
    while index < e.mem.u32(at(base, SEQUENCE_ARRAY_SIZE)) {
        let tag = id_tag(e, base, index);
        let tag_name = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, tag));
        let chars = e.call(FIXED_STRING_CHARS, &args![tag_name]).u32();
        if chars == 0 {
            let own_name = e.call(NAME_OF, &args![base]).u32();
            let own_chars = e.call(FIXED_STRING_CHARS, &args![own_name]).u32();
            e.call(WARNING, &args![NO_NAME_MESSAGE, own_chars]);
        }
        if chars != 0 && e.call(STRING_COMPARE, &args![chars, name]).u32() == 0 {
            if !index_out.is_null() {
                e.mem.set_u32(index_out.addr(), index);
            }
            let items = e.mem.u32(at(base, SEQUENCE_INTERP_ARRAY));
            return e.mem.u8(items.wrapping_add(index << 4).wrapping_add(0xd));
        }
        index = index.wrapping_add(1);
    }
    0
}

// Typed from 004efc90
/// `BSAnimGroupSequence::SaveGame` (`thiscall(this, buffer, time)`, `RET 8`): through
/// `00865e50(buffer, data, size, 0)` the float offset plus `time`, the low byte of the state,
/// the last time, the weighted last time and the destination frame.
pub fn save_game(e: &mut Engine, this: Ptr, buffer: Ptr, time: f32) {
    let base = this.addr();
    let offset = e.mem.u32(at(base, SEQUENCE_OFFSET));
    let sum = x87_store32(x87_add(x87_load32(offset), x87_m32(time.to_bits())));
    e.with_stack(8, |e, locals| {
        let time_slot = locals.addr();
        let state_slot = time_slot + 4;
        e.mem.set_u32(time_slot, sum);
        e.call(0x0086_5e50, &args![buffer, time_slot, 4u32, 0u32]);
        let state = e.mem.u8(at(base, SEQUENCE_STATE));
        e.mem.set_u8(state_slot, state);
        e.call(0x0086_5e50, &args![buffer, state_slot, 1u32, 0u32]);
    });
    for field in [
        SEQUENCE_LAST_TIME,
        SEQUENCE_WEIGHTED_LAST_TIME,
        SEQUENCE_DEST_FRAME,
    ] {
        e.call(0x0086_5e50, &args![buffer, at(base, field), 4u32, 0u32]);
    }
}

// Typed from 004efdc0
/// `BSAnimGroupSequence::Deactivate` (`thiscall(this, ease_out, transition)`, `RET 8`). With an
/// accumulation root and an animation group whose kind is 0x17 to 0x19 (signed): the root's
/// controller of RTTI `012031b8`, when there is one and `005f36f0` on it is non-zero, leads to
/// the controller of RTTI `011f36bc` of `009611e0(root)`; when that exists,
/// `004f0380(controller, last time, 1)` runs (by address: kNVSE hooks it). Then the base
/// deactivate (`00a35030`, the low byte of `transition` zero-extended), whose answer is returned.
pub fn deactivate(e: &mut Engine, this: Ptr, ease_out: f32, transition: u32) -> u8 {
    let base = this.addr();
    if e.mem.u32(at(base, SEQUENCE_ACCUM_ROOT)) != 0 {
        let group = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, at(base, SEQUENCE_ANIM_GROUP))
        );
        let kind = typed_call!(FAMILY, 0x005f_2420, anim_group::kind(e, Ptr::new(group))) as i32;
        if (0x17..=0x19).contains(&kind) {
            let root = e.mem.u32(at(base, SEQUENCE_ACCUM_ROOT));
            let first = typed_call!(
                scene::FAMILY,
                0x00a5_c570,
                scene::passes::get_controller(e, Ptr::new(root), Ptr::new(RTTI_TIME_CONTROLLER))
            );
            if !first.is_null()
                && typed_call!(ai::FAMILY, 0x005f_36f0, ai::movement::word_at_34(e, first)) != 0
            {
                let root = e.mem.u32(at(base, SEQUENCE_ACCUM_ROOT));
                let object = typed_call!(
                    ai::FAMILY,
                    0x0096_11e0,
                    ai::actor_frame::word_at_18(e, Ptr::new(root))
                );
                let controller = typed_call!(
                    scene::FAMILY,
                    0x00a5_c570,
                    scene::passes::get_controller(
                        e,
                        Ptr::new(object),
                        Ptr::new(RTTI_MULTI_TARGET_TRANSFORM)
                    )
                );
                if !controller.is_null() {
                    let last_time = x87_quiet_bits(e.mem.u32(at(base, SEQUENCE_LAST_TIME)));
                    e.call(UPDATE_ALL_BUT_TARGET, &args![controller, last_time, 1u32]);
                }
            }
        }
    }
    let ease_out = x87_quiet_bits(ease_out.to_bits());
    e.call(
        DEACTIVATE_BASE,
        &args![this, ease_out, u32::from(crt::low_byte(transition))],
    )
    .u8()
}

// Typed from 004efa50
/// Clears the word at +8 of each interpolator item for the item count `0084e3a0(this)` answers
/// (the word at +0xc), asked again before each item.
pub fn clear_interpolators(e: &mut Engine, this: u32) {
    let mut index = 0u32;
    while index < typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this)) {
        let items = e.mem.u32(at(this, SEQUENCE_INTERP_ARRAY));
        e.mem
            .set_u32(items.wrapping_add(index << 4).wrapping_add(8), 0);
        index = index.wrapping_add(1);
    }
}

// Typed from 004efaa0
/// The size of a sequence's save data: 20 bytes, 24 when the version byte is below 0x71.
pub fn save_size(e: &mut Engine) -> u16 {
    let mut size: u16 = 8;
    if save_load_version(e) < 0x71 {
        size += 4;
    }
    size + 12
}

// Typed from 004efb10
/// Forwards to [`save_size`] (`this` unread) and passes its `AX` on.
pub fn save_size_this(e: &mut Engine, _this: u32) -> u16 {
    typed_call!(FAMILY, 0x004e_faa0, save_size(e))
}

// Typed from 004efb20
/// Saves the sequence through the object at `011de45c` (`RET 4`): the float offset plus `time`,
/// the state word, the offset sum again when the version byte is below 0x71, the last time, the
/// weighted last time and the destination frame, four bytes each.
pub fn save(e: &mut Engine, this: u32, time: f32) {
    let base = this;
    let offset = e.mem.u32(at(base, SEQUENCE_OFFSET));
    let sum = x87_store32(x87_add(x87_load32(offset), x87_m32(time.to_bits())));
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), sum);
        save_load_bytes(e, SAVE_LOAD_WRITE, local.addr(), 4);
        save_load_bytes(e, SAVE_LOAD_WRITE, at(base, SEQUENCE_STATE), 4);
        if save_load_version(e) < 0x71 {
            save_load_bytes(e, SAVE_LOAD_WRITE, local.addr(), 4);
        }
    });
    for field in [
        SEQUENCE_LAST_TIME,
        SEQUENCE_WEIGHTED_LAST_TIME,
        SEQUENCE_DEST_FRAME,
    ] {
        save_load_bytes(e, SAVE_LOAD_WRITE, at(base, field), 4);
    }
}

// Typed from 004efbc0
/// Loads the sequence through the object at `011de45c` (`RET 4`), the reverse of [`save`]: the
/// saved offset sum into a stack float, the state, the sum again when the version byte is below
/// 0x71; the offset becomes the sum minus `time`; then the last time, the weighted last time and
/// the destination frame, the two fields after the offset reset and the scaled time run.
pub fn load(e: &mut Engine, this: u32, time: f32) {
    let base = this;
    let sum = e.with_stack(4, |e, local| {
        save_load_bytes(e, SAVE_LOAD_READ, local.addr(), 4);
        save_load_bytes(e, SAVE_LOAD_READ, at(base, SEQUENCE_STATE), 4);
        if save_load_version(e) < 0x71 {
            save_load_bytes(e, SAVE_LOAD_READ, local.addr(), 4);
        }
        e.mem.u32(local.addr())
    });
    let offset = x87_store32(x87_sub(x87_load32(sum), x87_m32(time.to_bits())));
    e.mem.set_u32(at(base, SEQUENCE_OFFSET), offset);
    for field in [
        SEQUENCE_LAST_TIME,
        SEQUENCE_WEIGHTED_LAST_TIME,
        SEQUENCE_DEST_FRAME,
    ] {
        save_load_bytes(e, SAVE_LOAD_READ, at(base, field), 4);
    }
    reset_after_load(e, base, time);
}

// Typed from 004efd10
/// Loads the sequence from `buffer` (`RET 8`; `00864980` reads), the reverse of `SaveGame`: a
/// float (0.0 before the read) less `time` becomes the offset, a byte zero-extended the state,
/// then the last time, the weighted last time and the destination frame; the two fields after
/// the offset reset and the scaled time run.
pub fn load_from_buffer(e: &mut Engine, this: u32, buffer: Ptr, time: f32) {
    let base = this;
    e.with_stack(8, |e, locals| {
        let value = locals.addr();
        let state = value + 7;
        e.mem.set_u32(value, 0.0f32.to_bits());
        e.call(LOAD_BUFFER_READ, &args![buffer, value, 4u32]);
        let read = e.mem.u32(value);
        let offset = x87_store32(x87_sub(x87_load32(read), x87_m32(time.to_bits())));
        e.mem.set_u32(at(base, SEQUENCE_OFFSET), offset);
        e.mem.set_u8(state, 0);
        e.call(LOAD_BUFFER_READ, &args![buffer, state, 1u32]);
        let byte = e.mem.u8(state);
        e.mem.set_u32(at(base, SEQUENCE_STATE), u32::from(byte));
    });
    for field in [
        SEQUENCE_LAST_TIME,
        SEQUENCE_WEIGHTED_LAST_TIME,
        SEQUENCE_DEST_FRAME,
    ] {
        e.call(LOAD_BUFFER_READ, &args![buffer, at(base, field), 4u32]);
    }
    reset_after_load(e, base, time);
}
