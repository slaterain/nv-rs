//! The reference's lifecycle members (`00563d80` to `00565050`): the save, load and restart of the
//! sequences of a reference's controller manager, `CreateReference` and the kind of reference a
//! base form asks for, `SetDelete`, the form flag accessors (0x200 persistent, 0x100, 0x100000,
//! `0x40000` targeted, with their base form type tests), the base form's slots 0xa8 and 0xb0, the
//! class of a 3D object's reference and the flag word of the extra data 0x92.
//!
//! **Native.** The exe's order of reads, stores and calls stays, the base form asked for again
//! where the exe asks twice. Done in place: a form's type (`00401170`, the byte at +4). Called with
//! `typed_call!`: the leaves (the base form, the form flags and id, a word at +0), the form flags'
//! store (`00403550`, this family's), the reference's 3D (the dispatch family's), the manager's
//! sequences, their count, its switch and finish, the sequence's generic location and end, a
//! sequence's name holder, the update data and the 3D's update (the animation, game update, extra
//! data, AI and scene families'), the scope guard, `operator new`, `strcmp`, the 3D's reference,
//! the shadow scene node and its light setter and the tests `SetDelete` makes, each its family's.
//! Called by address: `TESForm::SetDelete`, whose byte argument the exe hands on whole, and the
//! functions with no native body yet (the save buffer's, the sequence's time getters, setter, save
//! and load, the reference constructors, the name's text, the exe's string compare, `ResetSim`, the
//! actor 3D test, the extra data lookup). Virtual calls stay virtual.
//!
//! **Which thread.** Main for the scripts' and the save's work, the loaders' threads for a
//! reference's load. Integers, but for the sequences' times: compares with a callee's `ST0` and the
//! exe's doubles (`-1.0` `0101a6b0`, `0.0` `01012060`, `0.0166666` `0102fc68`) as the exe's
//! `fcomp` does, NaN in no order, and the load's run of velocity records over [`Real`]: `f32` on
//! main, `f64` rounded at each of the exe's float stores elsewhere.

use super::refr_animation::set_active;
use super::{base_form, FAMILY};
use crate::native::{float_precision, to_float, Real};
use crate::{
    ai, animation, crt, dispatch, extra_data, game_update, multibound, save, scene, scene_node,
};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0056_3d80, restart_sequence(u32, u32, u32, f32) -> bool),
        entry!(0x0056_3f30, save_controller_manager(u32, u32, f32)),
        entry!(0x0056_4010, load_controller_manager(u32, u32, f32)),
        entry!(0x0056_4360, class_of_3d(u32) -> u32),
        entry!(0x0056_4480, create_reference(u8, u8) -> u32),
        entry!(0x0056_4820, reference_kind(u32) -> u32),
        entry!(0x0056_4900, is_reference_kind(i32) -> bool),
        entry!(0x0056_4930, set_delete(u32, u8)),
        entry!(0x0056_49b0, persistent_1e(u32) -> bool),
        entry!(0x0056_4a00, set_persistent_1e(u32, u8)),
        entry!(0x0056_4ab0, persistent_22(u32) -> bool),
        entry!(0x0056_4b00, set_persistent_22(u32, u8)),
        entry!(0x0056_4b70, base_slot_a8(u32) -> bool),
        entry!(0x0056_4bc0, base_slot_b0(u32) -> bool),
        entry!(0x0056_4c10, form_flag_100(u32) -> bool),
        entry!(0x0056_4c60, set_form_flag_100(u32, u8)),
        entry!(0x0056_4cd0, form_flag_100000(u32) -> bool),
        entry!(0x0056_4d20, set_form_flag_100000(u32, u8)),
        entry!(0x0056_4d80, targeted(u32) -> bool),
        entry!(0x0056_4db0, set_targeted(u32, u8)),
        entry!(0x0056_5050, extra_92_flag_4(u32) -> bool),
    ]
}

/// A form's type byte (`00401170`).
const FORM_TYPE: u32 = 4;
/// `NiControllerManager`'s `DeactivateAll(time)`, `ActivateSequence` and the save buffer's
/// variable sized value (start, end), its string save, and the load buffer's count and string.
const MANAGER_DEACTIVATE_ALL: u32 = 0x0048_fef0;
const MANAGER_ACTIVATE: u32 = 0x0047_aab0;
const SAVE_START_SIZED: u32 = 0x0086_5f20;
const SAVE_END_SIZED: u32 = 0x0086_5ff0;
const SAVE_STRING: u32 = 0x0086_5e70;
const LOAD_START_SIZED: u32 = 0x0086_4a60;
const LOAD_STRING: u32 = 0x0086_49a0;
/// A sequence's name's text (`0043b1b0` of its name holder), its offset time and the other limit
/// (`ST0`), its duration (`ST0`), its offset setter and its save and load through a buffer.
const NAME_TEXT: u32 = 0x0043_b1b0;
const SEQUENCE_OFFSET_TIME: u32 = 0x0075_9450;
const SEQUENCE_LIMIT_TIME: u32 = 0x0050_8100;
const SEQUENCE_DURATION: u32 = 0x0063_9aa0;
const SEQUENCE_SET_OFFSET: u32 = 0x0098_adb0;
const SEQUENCE_SAVE: u32 = 0x004e_fc90;
const SEQUENCE_LOAD: u32 = 0x004e_fd10;
/// A `BSAnimGroupSequence` on the stack that takes an entry without a sequence: constructor,
/// destructor and size.
const SEQUENCE_DESTRUCT: u32 = 0x004e_eb00;
const SEQUENCE_SIZE: u32 = 0x84;
/// The load's buffer of a name (`0x104` bytes).
const NAME_SIZE: u32 = 0x104;
/// The exe's string compare (cdecl, 0 when equal), `bhkNiCollisionObject::ResetSim(node, 1)`, the
/// actor 3D test (cdecl) and the 3D's add of an update record.
const STRING_COMPARE: u32 = 0x0040_8b20;
const RESET_SIM: u32 = 0x00c6_bd00;
const IS_ACTOR_3D: u32 = 0x004b_5c80;
const ADD_3D_UPDATE: u32 = 0x00a5_9c90;
/// The update data record (`0043d410`'s 12 bytes).
const UPDATE_DATA_SIZE: u32 = 0xc;
/// The load buffer's slot 8: the reference it loads.
const SLOT_BUFFER_OWNER: u32 = 8;
/// The exe's constants: `-FLT_MAX`'s float, the blend that stands for the default (`-1.0`, a
/// double) and the default (a float), the zero, the steps' divisor (`20.0`) and their least (a
/// double and its float).
const FLOAT_MAX: u32 = 0x0102_f510;
const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
const DEFAULT_BLEND_TIME: u32 = 0x011c_3c08;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const STEP_DIVISOR: u32 = 0x0102_fc70;
const MIN_STEP_DOUBLE: u32 = 0x0102_fc68;
const MIN_STEP_FLOAT: u32 = 0x0102_fc64;
/// `CreateReference`'s scope guard: its tag, mode, source file and line.
const SCOPE_GUARD_SIZE: u32 = 4;
const SCOPE_TAG: u32 = 0x31;
const SCOPE_MODE: u8 = 1;
const SOURCE_FILE: u32 = 0x0102_fc20;
const SOURCE_LINE: u32 = 0x1493;
/// The reference kinds (`TESObjectREFR` and the derived classes) and the form types and the
/// `004fd4f0` values that pick them.
const KIND_PLAIN: u32 = 0x3a;
const KIND_NPC: u32 = 0x3b;
const KIND_CREATURE: u32 = 0x3c;
/// [`is_reference_kind`]'s signed bounds: the plain kind to 0x40, and 0x69.
const KIND_FIRST: i32 = 0x3a;
const KIND_LAST_RANGE: i32 = 0x40;
const KIND_69: i32 = 0x69;
const FORM_TYPE_NPC: u8 = 0x2a;
const FORM_TYPE_CREATURE: u8 = 0x2b;
const FORM_TYPE_PROJECTILE: u8 = 0x33;
const PROJECTILE_KIND: u32 = 0x004f_d4f0;
/// `SetDelete`'s globals and callees: the data handler, the game loader, the loader's note of the
/// reference.
const DATA_HANDLER_POINTER: u32 = 0x011c_3f2c;
const GAME_LOADER_POINTER: u32 = 0x011d_df38;
const LOADER_NOTE: u32 = 0x0084_a7c0;
/// The form flags: persistent (0x200), 0x100, 0x100000 and targeted (`0x40000`), and the base form
/// types each accessor admits or refuses.
const FLAG_PERSISTENT: u32 = 0x200;
const FLAG_100: u32 = 0x100;
const FLAG_100000: u32 = 0x10_0000;
const FLAG_TARGETED: u32 = 0x4_0000;
const FORM_TYPE_1E: u8 = 0x1e;
const FORM_TYPE_22: u8 = 0x22;
const FORM_TYPE_1C: u8 = 0x1c;
/// The persistent setter's light: its clear before a flag goes, and the shadow scene node index.
const LIGHT_CLEAR: u32 = 0x00b4_f9a0;
const SHADOW_SCENE_NODE_INDEX: u32 = 0;
/// The base form's slots 0xa8 and 0xb0, and the reference's 0x100 (whether it is an actor).
const SLOT_BASE_A8: u32 = 0xa8;
const SLOT_BASE_B0: u32 = 0xb0;
const SLOT_IS_ACTOR: u32 = 0x100;
/// The extra data list's lookup by type (`00527080`, the type a byte) and the type 0x92, whose
/// word at +0xc has the flag 4.
const EXTRA_BY_TYPE: u32 = 0x0052_7080;
const EXTRA_TYPE_92: u32 = 0x92;
const EXTRA_92_FLAG: u32 = 4;

/// The base form's type, `None` without one: the exe asks for the base form twice.
fn base_type(e: &mut Engine, this: u32) -> Option<u8> {
    if base_form(e, this) == 0 {
        return None;
    }
    let base = base_form(e, this);
    Some(e.mem.u8(base.wrapping_add(FORM_TYPE)))
}

/// The form flags (`0044ddc0`).
fn form_flags(e: &mut Engine, this: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this))
}

/// `flags` with `mask` set or cleared by the byte `set`.
fn with_flag(flags: u32, mask: u32, set: u8) -> u32 {
    if set != 0 {
        flags | mask
    } else {
        flags & !mask
    }
}

/// The form flags read, changed and stored (`00403550`).
fn update_flag(e: &mut Engine, this: u32, mask: u32, set: u8) {
    let flags = with_flag(form_flags(e, this), mask, set);
    typed_call!(
        FAMILY,
        0x0040_3550,
        super::extra_list::set_next(e, this, flags)
    );
}

/// The text of a sequence's name (`0043b1b0` of its name holder `00413f40`).
fn sequence_name(e: &mut Engine, sequence: u32) -> u32 {
    let holder = typed_call!(
        extra_data::FAMILY,
        0x0041_3f40,
        extra_data::records::plane_center(e, sequence)
    );
    e.call(NAME_TEXT, &args![holder]).u32()
}

fn sequence_count(e: &mut Engine, manager: u32) -> u32 {
    typed_call!(
        animation::FAMILY,
        0x0049_5d00,
        animation::controllers::sequence_count(e, Ptr::new(manager))
    )
}

fn sequence_at(e: &mut Engine, manager: u32, index: u32) -> u32 {
    typed_call!(
        game_update::FAMILY,
        0x0049_5d20,
        game_update::cell_frame::manager_sequence_at(e, manager, index)
    )
}

fn is_generic(e: &mut Engine, sequence: u32) -> bool {
    typed_call!(
        ai::FAMILY,
        0x0080_41a0,
        ai::actor_frame::generic_location(e, Ptr::new(sequence))
    ) != 0
}

/// `ActivateSequence(sequence, 0, 0, 1.0, 0.0, 0)` of a sequence that is not a generic location's.
fn activate_unless_generic(e: &mut Engine, manager: u32, sequence: u32) {
    if !is_generic(e, sequence) {
        e.call(
            MANAGER_ACTIVATE,
            &args![manager, sequence, 0u32, 0u32, 1.0f32, 0.0f32, 0u32],
        );
    }
}

/// The 3D's update data record of `time` with the two flags, set on the 3D (`00a59c60`).
fn update_3d(e: &mut Engine, node: u32, time: f32) {
    e.with_stack(UPDATE_DATA_SIZE, |e, record| {
        let record = record.addr();
        typed_call!(
            game_update::FAMILY,
            0x0043_d410,
            game_update::frame::update_data_new(e, record, time, 1, 0)
        );
        typed_call!(
            scene::FAMILY,
            0x00a5_9c60,
            scene::walk::update(e, Ptr::new(node), record)
        );
    });
}

fn reset_sim(e: &mut Engine, node: u32) {
    e.call(RESET_SIM, &args![node, 1u32]);
}

/// `blend` unless it is the exe's `-1.0`, which stands for the default.
fn resolve_blend(e: &mut Engine, blend: f32) -> f32 {
    if f64::from(blend) == e.global::<f64>(MINUS_ONE_DOUBLE) {
        e.global(DEFAULT_BLEND_TIME)
    } else {
        blend
    }
}

// Typed from 00563d80
/// `thiscall(reference, manager, name, time)`, `ret 0xc`: the sequence of `manager` named `name`
/// started over at `time` held between its offset time and its other limit, the 3D's simulation
/// reset and given an update record of that time, the sequence ended; false without a 3D, a
/// manager or a sequence of that name.
pub fn restart_sequence(e: &mut Engine, this: u32, manager: u32, name: u32, time: f32) -> bool {
    let node = typed_call!(
        dispatch::FAMILY,
        0x0043_fcd0,
        dispatch::scene::reference_3d(e, Ptr::new(this))
    )
    .addr();
    if manager == 0 || node == 0 {
        return false;
    }
    let count = sequence_count(e, manager);
    let mut index = 0u32;
    while index < count {
        let sequence = sequence_at(e, manager, index);
        index = index.wrapping_add(1);
        if sequence == 0 {
            continue;
        }
        let text = sequence_name(e, sequence);
        if typed_call!(crt::FAMILY, 0x00ec_6da0, crt::string::strcmp(e, text, name)) != 0 {
            continue;
        }
        e.call(MANAGER_DEACTIVATE_ALL, &args![manager, 0.0f32]);
        set_active(e, manager, 1);
        activate_unless_generic(e, manager, sequence);
        // `FLD dword`/`FSTP dword` copies (00563e4f-00563e58): a signalling NaN arrives quiet.
        let mut record_time = x87_quiet(time);
        let mut offset = x87_quiet(time);
        if f64::from(time) < e.call(SEQUENCE_OFFSET_TIME, &args![sequence]).f64() {
            record_time = to_float(e.call(SEQUENCE_OFFSET_TIME, &args![sequence]).f64());
            offset = -e.global::<f32>(FLOAT_MAX);
        } else if f64::from(time) > e.call(SEQUENCE_LIMIT_TIME, &args![sequence]).f64() {
            record_time = to_float(e.call(SEQUENCE_LIMIT_TIME, &args![sequence]).f64());
            offset = to_float(e.call(SEQUENCE_LIMIT_TIME, &args![sequence]).f64());
        }
        e.call(SEQUENCE_SET_OFFSET, &args![sequence, offset]);
        reset_sim(e, node);
        update_3d(e, node, record_time);
        typed_call!(
            game_update::FAMILY,
            0x0056_72c0,
            game_update::cell_frame::reference_end_sequence(e, this, sequence)
        );
        typed_call!(
            game_update::FAMILY,
            0x0047_b220,
            game_update::cell_frame::manager_finish_sequence(e, manager, sequence, 0.0)
        );
        set_active(e, manager, 0);
        return true;
    }
    false
}

// Typed from 00563f30
/// `TESObjectREFR::SaveControllerManager` (Xbox PDB), `cdecl(manager, buffer, blend)`: the count,
/// then the name and data of each sequence of `manager` at a generic location, as one variable
/// sized value of the save buffer.
pub fn save_controller_manager(e: &mut Engine, manager: u32, buffer: u32, blend: f32) {
    // Every use of `blend` is an `FLD dword`/`FSTP dword` copy or x87 arithmetic: a
    // signalling NaN arrives quiet.
    let blend = x87_quiet(resolve_blend(e, blend));
    let mut saved = 0u32;
    let start = e.call(SAVE_START_SIZED, &args![buffer]).u32();
    if manager != 0
        && typed_call!(
            animation::FAMILY,
            0x004f_05a0,
            animation::bip::controller_active(e, Ptr::new(manager))
        ) & 0xff
            != 0
    {
        let mut index = 0u32;
        while index < sequence_count(e, manager) {
            let sequence = sequence_at(e, manager, index);
            if sequence != 0 && is_generic(e, sequence) {
                let name = sequence_name(e, sequence);
                e.call(SAVE_STRING, &args![buffer, name, 0u32]);
                e.call(SEQUENCE_SAVE, &args![sequence, buffer, blend]);
                saved = saved.wrapping_add(1);
            }
            index = index.wrapping_add(1);
        }
    }
    e.call(SAVE_END_SIZED, &args![buffer, saved, start]);
}

// Typed from 00564010
/// `cdecl(manager, buffer, blend)`: what [`save_controller_manager`] saved. Each entry's sequence
/// of that name is activated unless it is a generic location's and loaded, and an actor's 3D of
/// the buffer's reference (slot 8) gets a run of update records over the sequence; an entry
/// without a sequence is read into one on the stack. When any was found the 3D's simulation is
/// reset and it gets one record of `blend`.
pub fn load_controller_manager(e: &mut Engine, manager: u32, buffer: u32, blend: f32) {
    // Every use of `blend` is an `FLD dword`/`FSTP dword` copy or x87 arithmetic: a
    // signalling NaN arrives quiet.
    let blend = x87_quiet(resolve_blend(e, blend));
    let count = e.call(LOAD_START_SIZED, &args![buffer]).u32();
    if manager != 0 {
        e.call(MANAGER_DEACTIVATE_ALL, &args![manager, 0.0f32]);
        if count != 0 {
            set_active(e, manager, 1);
        }
    }
    let mut any = false;
    let owner = e.vcall(buffer, SLOT_BUFFER_OWNER, &args![]).u32();
    let node = if owner != 0 {
        typed_call!(
            dispatch::FAMILY,
            0x0043_fcd0,
            dispatch::scene::reference_3d(e, Ptr::new(owner))
        )
        .addr()
    } else {
        0
    };
    e.with_stack(NAME_SIZE, |e, text| {
        let text = text.addr();
        let mut entry = 0u32;
        while entry < count {
            e.call(LOAD_STRING, &args![buffer, text]);
            let mut found = false;
            if manager != 0 {
                let sequences = sequence_count(e, manager);
                let mut index = 0u32;
                while index < sequences {
                    let sequence = sequence_at(e, manager, index);
                    index = index.wrapping_add(1);
                    if sequence == 0 {
                        continue;
                    }
                    let name = sequence_name(e, sequence);
                    if e.call(STRING_COMPARE, &args![name, text]).u32() != 0 {
                        continue;
                    }
                    activate_unless_generic(e, manager, sequence);
                    e.call(SEQUENCE_LOAD, &args![sequence, buffer, blend]);
                    if node != 0 && e.call(IS_ACTOR_3D, &args![node]).bool() {
                        if float_precision() {
                            update_run::<f32>(e, node, sequence, blend);
                        } else {
                            update_run::<f64>(e, node, sequence, blend);
                        }
                    }
                    found = true;
                    any = true;
                    break;
                }
            }
            if !found {
                e.with_stack(SEQUENCE_SIZE, |e, temporary| {
                    let temporary = temporary.addr();
                    typed_call!(
                        crate::animation::FAMILY,
                        0x0049_baa0,
                        animation::bs_group::fn_0049baa0(e, Ptr::new(temporary))
                    );
                    e.call(SEQUENCE_LOAD, &args![temporary, buffer, blend]);
                    e.call(SEQUENCE_DESTRUCT, &args![temporary]);
                });
            }
            entry = entry.wrapping_add(1);
        }
    });
    if any && node != 0 {
        reset_sim(e, node);
        update_3d(e, node, blend);
    }
}

/// The load's update records of an actor's 3D: from `blend - total` (0 below zero) while under
/// `blend`, by `total / 20` (at least `0.0166666`), `total` the sequence's duration plus `blend`.
fn update_run<R: Real>(e: &mut Engine, node: u32, sequence: u32, blend: f32) {
    let blend_bits = blend.to_bits();
    let duration = R::narrow(e.call(SEQUENCE_DURATION, &args![sequence]).f64());
    let total = (duration + R::load(blend_bits)).store();
    let mut start = (R::load(blend_bits) - R::load(total)).store();
    if R::load(start).wide() < e.global::<f64>(ZERO_DOUBLE) {
        start = 0.0f32.to_bits();
    }
    let divisor = R::narrow(e.global::<f64>(STEP_DIVISOR));
    let mut step = (R::load(total) / divisor).store();
    if R::load(step).wide() < e.global::<f64>(MIN_STEP_DOUBLE) {
        step = e.global::<u32>(MIN_STEP_FLOAT);
    }
    e.with_stack(UPDATE_DATA_SIZE, |e, record| {
        let record = record.addr();
        let mut time = start;
        while blend > f32::from_bits(time) {
            typed_call!(
                game_update::FAMILY,
                0x0043_d410,
                game_update::frame::update_data_new(e, record, f32::from_bits(time), 0, 0)
            );
            e.call(ADD_3D_UPDATE, &args![node, record]);
            time = (R::load(time) + R::load(step)).store();
        }
    });
}

// Typed from 00564360
/// `cdecl(node)`: the class of the base form of the reference that owns the 3D object `node`
/// (`0056f930`): 0 without one, else 1 to 5 by the base form's type (the exe's table at
/// `00564420`), 6 for any other.
pub fn class_of_3d(e: &mut Engine, node: u32) -> u32 {
    if node == 0 {
        return 0;
    }
    let reference = typed_call!(
        scene::FAMILY,
        0x0056_f930,
        scene::helpers::reference_for_3d(e, node)
    );
    if reference == 0 {
        return 0;
    }
    match base_type(e, reference) {
        None => 0,
        Some(0x15 | 0x1c | 0x20 | 0x21) => 1,
        Some(0x1b | 0x27) => 2,
        Some(0x2a | 0x2b) => 3,
        Some(0x18 | 0x1a | 0x28 | 0x29) => 4,
        Some(0x1d | 0x1f | 0x2e | 0x32 | 0x67 | 0x6c | 0x73 | 0x74) => 5,
        Some(_) => 6,
    }
}

// Typed from 00564480
/// `TESObjectREFR::CreateReference` (Xbox PDB), `cdecl(kind, flag)`: a new reference of the kind
/// [`reference_kind`] gives (the exe's table at `005647c8`), inside an allocation scope; the
/// derived classes' constructors take `flag`. Null for any other kind or a failed allocation.
pub fn create_reference(e: &mut Engine, kind: u8, flag: u8) -> u32 {
    e.with_stack(SCOPE_GUARD_SIZE, |e, guard| {
        typed_call!(
            scene::FAMILY,
            0x0040_4eb0,
            scene::helpers::scope_enter(e, guard, SCOPE_TAG, SCOPE_MODE, SOURCE_FILE, SOURCE_LINE)
        );
        // (size, constructor, whether the constructor takes `flag`)
        let class = match kind {
            0x16 => Some((0x88, 0x0092_eb50, false)),
            0x3a => Some((0x68, 0x0055_a2f0, false)),
            0x3b => Some((0x1c8, 0x008d_1f40, true)),
            0x3c => Some((0x1c0, 0x008d_4500, true)),
            0x3d => Some((0x160, 0x009b_7a50, true)),
            0x3e => Some((0x154, 0x009b_3fa0, true)),
            0x3f => Some((0x154, 0x0097_8fd0, true)),
            0x40 => Some((0x158, 0x009b_3160, true)),
            0x69 => Some((0x158, 0x009a_aff0, true)),
            _ => None,
        };
        let mut created = 0;
        if let Some((size, constructor, takes_flag)) = class {
            let block =
                typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, size)).addr();
            if block != 0 {
                created = if takes_flag {
                    e.call(constructor, &args![block, u32::from(flag)]).u32()
                } else {
                    e.call(constructor, &args![block]).u32()
                };
            }
        }
        typed_call!(
            scene::FAMILY,
            0x0040_4ee0,
            scene::helpers::scope_leave(e, guard)
        );
        created
    })
}

// Typed from 00564820
/// `thiscall(reference)`: the kind of reference its base form asks for: an NPC's (0x3b), a
/// creature's (0x3c), for a type 0x33 by its `004fd4f0` value (0x10000 to 0x100000: 0x3d to 0x40,
/// then 0x69), else the plain one (0x3a).
pub fn reference_kind(e: &mut Engine, this: u32) -> u32 {
    match base_type(e, this) {
        Some(FORM_TYPE_NPC) => KIND_NPC,
        Some(FORM_TYPE_CREATURE) => KIND_CREATURE,
        Some(FORM_TYPE_PROJECTILE) => {
            let base = base_form(e, this);
            match e.call(PROJECTILE_KIND, &args![base]).i32() {
                0x1_0000 => 0x3d,
                0x2_0000 => 0x3e,
                0x4_0000 => 0x3f,
                0x8_0000 => 0x40,
                0x10_0000 => 0x69,
                _ => KIND_PLAIN,
            }
        }
        _ => KIND_PLAIN,
    }
}

// Typed from 00564900
/// `cdecl(kind)`: whether `kind` (signed) is one of [`reference_kind`]'s.
pub fn is_reference_kind(_e: &mut Engine, kind: i32) -> bool {
    kind >= KIND_FIRST && (kind <= KIND_LAST_RANGE || kind == KIND_69)
}

// Typed from 00564930
/// `TESObjectREFR::SetDelete` (Xbox PDB), `thiscall(reference, deleted)`, `ret 4`: a reference
/// deleted while the data handler is not clearing, whose id is a created one, that is not
/// temporary and while the game loader's flag 2 is clear is noted by the loader (`0084a7c0`); then
/// `TESForm::SetDelete`.
pub fn set_delete(e: &mut Engine, this: u32, deleted: u8) {
    if deleted != 0 && !clearing(e) {
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
        let handler = Ptr::new(e.global::<u32>(DATA_HANDLER_POINTER));
        if typed_call!(
            save::FAMILY,
            0x0046_9860,
            save::refs::is_created_id(e, handler, id)
        ) && !typed_call!(
            game_update::FAMILY,
            0x0040_77c0,
            game_update::changes::form_temporary(e, this)
        ) && !loader_flag_2(e)
        {
            let loader = e.global::<u32>(GAME_LOADER_POINTER);
            e.call(LOADER_NOTE, &args![loader, this]);
        }
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4530,
        crate::forms::tesform::set_delete(e, this, deleted)
    );
}

/// Whether the data handler is clearing its data (`004226e0`, a byte).
fn clearing(e: &mut Engine) -> bool {
    let handler = e.global::<u32>(DATA_HANDLER_POINTER);
    typed_call!(
        extra_data::FAMILY,
        0x0042_26e0,
        extra_data::followers::clearing_data(e, handler)
    ) != 0
}

/// The game loader's flag 2 (`0042ce10`).
fn loader_flag_2(e: &mut Engine) -> bool {
    let loader = e.global::<u32>(GAME_LOADER_POINTER);
    typed_call!(
        extra_data::FAMILY,
        0x0042_ce10,
        extra_data::classes::flag_2_of_244(e, loader)
    )
}

/// Whether a base form, if there is one, has the type `kind`.
fn base_absent_or(e: &mut Engine, this: u32, kind: u8) -> bool {
    base_type(e, this).map_or(true, |t| t == kind)
}

// Typed from 005649b0
/// `thiscall(reference)`: whether it is persistent (form flag 0x200), false when it has a base form
/// of a type other than 0x1e.
pub fn persistent_1e(e: &mut Engine, this: u32) -> bool {
    base_absent_or(e, this, FORM_TYPE_1E) && form_flags(e, this) & FLAG_PERSISTENT != 0
}

// Typed from 00564a00
/// `thiscall(reference, persist)`, `ret 4`: form flag 0x200 set to `persist` unless it has a base
/// form of a type other than 0x1e. Its light (`005725f0`), when it has one, is told first
/// (`00b5c450` of the shadow scene node), after `00b4f9a0` when the flag goes.
pub fn set_persistent_1e(e: &mut Engine, this: u32, persist: u8) {
    if !base_absent_or(e, this, FORM_TYPE_1E) {
        return;
    }
    let flags = with_flag(form_flags(e, this), FLAG_PERSISTENT, persist);
    let light = typed_call!(
        game_update::FAMILY,
        0x0057_25f0,
        game_update::cell_frame::reference_light(e, this)
    );
    if light != 0 {
        if persist == 0 {
            e.call(LIGHT_CLEAR, &args![]);
        }
        let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, light));
        let node = typed_call!(
            multibound::FAMILY,
            0x0045_0b80,
            multibound::getters::shadow_scene_node(e, SHADOW_SCENE_NODE_INDEX)
        );
        typed_call!(
            scene_node::FAMILY,
            0x00b5_c450,
            scene_node::lists::set_light_cast_shadow(e, Ptr::new(node), held, u32::from(persist))
        );
    }
    typed_call!(
        FAMILY,
        0x0040_3550,
        super::extra_list::set_next(e, this, flags)
    );
}

// Typed from 00564ab0
/// `thiscall(reference)`: form flag 0x200, false when it has a base form of a type other than 0x22.
pub fn persistent_22(e: &mut Engine, this: u32) -> bool {
    base_absent_or(e, this, FORM_TYPE_22) && form_flags(e, this) & FLAG_PERSISTENT != 0
}

// Typed from 00564b00
/// `thiscall(reference, set)`, `ret 4`: form flag 0x200 set to `set` unless it has a base form of a
/// type other than 0x22.
pub fn set_persistent_22(e: &mut Engine, this: u32, set: u8) {
    if base_absent_or(e, this, FORM_TYPE_22) {
        update_flag(e, this, FLAG_PERSISTENT, set);
    }
}

/// The base form's `slot` (a `bool`), false without a base form.
fn base_slot(e: &mut Engine, this: u32, slot: u32) -> bool {
    if base_form(e, this) == 0 {
        return false;
    }
    let base = base_form(e, this);
    e.vcall(base, slot, &args![]).bool()
}

// Typed from 00564b70
/// `thiscall(reference)`: its base form's slot 0xa8, false without a base form.
pub fn base_slot_a8(e: &mut Engine, this: u32) -> bool {
    base_slot(e, this, SLOT_BASE_A8)
}

// Typed from 00564bc0
/// `thiscall(reference)`: its base form's slot 0xb0, false without a base form.
pub fn base_slot_b0(e: &mut Engine, this: u32) -> bool {
    base_slot(e, this, SLOT_BASE_B0)
}

// Typed from 00564c10
/// `thiscall(reference)`: form flag 0x100, false without a base form or for one of type 0x1c.
pub fn form_flag_100(e: &mut Engine, this: u32) -> bool {
    match base_type(e, this) {
        None | Some(FORM_TYPE_1C) => false,
        Some(_) => form_flags(e, this) & FLAG_100 != 0,
    }
}

// Typed from 00564c60
/// `thiscall(reference, set)`, `ret 4`: form flag 0x100 set to `set` when it has a base form of a
/// type other than 0x1c.
pub fn set_form_flag_100(e: &mut Engine, this: u32, set: u8) {
    if base_type(e, this).is_some_and(|t| t != FORM_TYPE_1C) {
        update_flag(e, this, FLAG_100, set);
    }
}

// Typed from 00564cd0
/// `thiscall(reference)`: form flag 0x100000, false for an actor (slot 0x100).
pub fn form_flag_100000(e: &mut Engine, this: u32) -> bool {
    if e.vcall(this, SLOT_IS_ACTOR, &args![]).bool() {
        return false;
    }
    form_flags(e, this) & FLAG_100000 != 0
}

// Typed from 00564d20
/// `thiscall(reference, set)`, `ret 4`: form flag 0x100000 set to `set` unless it is an actor.
pub fn set_form_flag_100000(e: &mut Engine, this: u32, set: u8) {
    if !e.vcall(this, SLOT_IS_ACTOR, &args![]).bool() {
        update_flag(e, this, FLAG_100000, set);
    }
}

// Typed from 00564d80
/// `thiscall(reference)`: whether it is targeted (form flag `0x40000`).
pub fn targeted(e: &mut Engine, this: u32) -> bool {
    form_flags(e, this) & FLAG_TARGETED != 0
}

// Typed from 00564db0
/// `TESObjectREFR::SetTargeted` (Xbox PDB), `thiscall(reference, targeted)`, `ret 4`: form flag
/// `0x40000` set to `targeted`.
pub fn set_targeted(e: &mut Engine, this: u32, targeted: u8) {
    update_flag(e, this, FLAG_TARGETED, targeted);
}

// Typed from 00565050
/// `thiscall(reference)`: whether its extra data of type 0x92 (`00527080`) has flag 4 in its word
/// at +0xc; false without one.
pub fn extra_92_flag_4(e: &mut Engine, this: u32) -> bool {
    let extra = e.call(EXTRA_BY_TYPE, &args![this, EXTRA_TYPE_92]).u32();
    extra != 0
        && typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, extra)) & EXTRA_92_FLAG != 0
}
