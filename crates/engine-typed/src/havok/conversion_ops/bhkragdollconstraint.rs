use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CONSTRAINT_DESTRUCT: u32 = 0x00c8_9640;
const COUNT_RAGDOLL_CONSTRAINT: u32 = 0x0126_860c;
const VTABLE_RAGDOLL_CONSTRAINT: u32 = 0x010c_8bec;
const CINFO_CLONE_DATA: u32 = 0x00c8_a1b0;
const DATA_GET_TWIST_MOTOR: u32 = 0x00cd_ea20;
const DATA_SET_MAX_FRICTION_TORQUE: u32 = 0x00cd_e9f0;
const DATA_SET_MOTOR_0: u32 = 0x00cd_ea70;
const DATA_SET_MOTOR_1: u32 = 0x00cd_eab0;
const DATA_SET_MOTOR_2: u32 = 0x00cd_ea90;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn new_constraint_data(e: &mut Engine) -> u32 {
    let block = havok_allocate(e, DATA_SIZE);
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([DATA_SIZE.to_le_bytes()[0], DATA_SIZE.to_le_bytes()[1]]),
    );
    e.call(DATA_CONSTRUCT, &args![block]).u32()
}
const DATA_CONSTRUCT: u32 = 0x00cd_f2f0;
const DATA_SIZE: u32 = 0x140;
fn havok_allocate(e: &mut Engine, bytes: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.vcall(allocator, 4, &args![bytes]).u32()
}
const CONSTRAINT_CLONE: u32 = 0x00c8_9730;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
fn new_constraint(e: &mut Engine) -> u32 {
    let object = e.call(HEAP_ALLOCATE, &args![0x10u32]).u32();
    if object == 0 {
        return 0;
    }
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, Ptr::new(object)));
    e.mem.set_u32(object, VTABLE_CONSTRAINT);
    e.mem.set_u32(object + 0xc, 0);
    increment_count(e, COUNT_CONSTRAINT);
    e.mem.set_u32(object, VTABLE_RAGDOLL_CONSTRAINT);
    increment_count(e, COUNT_RAGDOLL_CONSTRAINT);
    object
}
const COUNT_CONSTRAINT: u32 = 0x0126_8188;
const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
const SCOPE_WORD: u32 = 0x2b4;
const VTABLE_CONSTRAINT: u32 = 0x0108_febc;
fn increment_count(e: &mut Engine, counter: u32) {
    let value: u32 = e.global(counter);
    e.set_global(counter, value.wrapping_add(1));
}
const CINFO_SAVE_BINARY: u32 = 0x00c8_a280;
const CINFO_SAVE_MOTOR: u32 = 0x00c8_a4b0;
fn stream_transfer(e: &mut Engine, owner: u32, field: u32, slot: u32, buffer: u32, size: u32) {
    let stream = e.mem.u32(owner + field);
    let callback = e.mem.u32(stream + slot);
    e.with_stack(4, |e, count| {
        e.mem.set_u32(count.addr(), size);
        let done = e
            .call(callback, &args![stream, buffer, size, count, 1u32])
            .u32();
        let position = e.mem.u32(stream + 4);
        e.mem.set_u32(stream + 4, position.wrapping_add(done));
    });
}
const ANGLE_NAMES: [(u32, u32); 5] = [
    (0x11c, 0x010c_9c40),
    (0x12c, 0x010c_9c30),
    (0x130, 0x010c_9c20),
    (0x104, 0x010c_9c10),
    (0x108, 0x010c_9c00),
];
const CINFO_GET_VIEWER_STRINGS: u32 = 0x00c8_a560;
const COPY_POINT: u32 = 0x004a_3970;
const DEGREES_PER_RADIAN: u32 = 0x0102_f248;
const FRICTION_TORQUE_NAME: u32 = 0x010c_8340;
const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
const NI_POINT3_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
const VECTOR_NAMES: [(u32, u32); 6] = [
    (0x50, 0x010c_839c),
    (0x30, 0x010c_9c74),
    (0x20, 0x010c_9c68),
    (0x90, 0x010c_8390),
    (0x70, 0x010c_9c5c),
    (0x60, 0x010c_9c50),
];
fn push_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings + 0xa));
    if size >= u32::from(e.mem.u16(strings + 8)) {
        let step = u32::from(e.mem.u16(strings + 0xe));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
// Typed from 00cc66b0
pub fn bhk_ragdoll_constraint_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_RAGDOLL_CONSTRAINT);
    typed_call!(
        FAMILY,
        0x00c8_76a0,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_kill(e, this.cast())
    );
    let count: u32 = e.global(COUNT_RAGDOLL_CONSTRAINT);
    e.set_global(COUNT_RAGDOLL_CONSTRAINT, count.wrapping_sub(1));
    e.call(CONSTRAINT_DESTRUCT, &args![this]);
}

// Typed from 00cc6830
pub fn hk_ragdoll_constraint_cinfo_clone_data(
    e: &mut Engine,
    this: Ptr,
    target: u32,
    options: u32,
) {
    let source = e.mem.u32(this.addr() + 4);
    let target = if target == 0 {
        new_constraint_data(e)
    } else {
        target
    };
    for offset in (0x20..0xa0).step_by(4) {
        let word = e.mem.u32(source + offset);
        e.mem.set_u32(target + offset, word);
    }
    for offset in [0x11c, 0x12c, 0x130, 0x104, 0x108] {
        let word = x87_quiet_bits(e.mem.u32(source + offset));
        e.mem.set_u32(target + offset, word);
    }
    let friction = x87_quiet_bits(e.mem.u32(source + 0xf8));
    e.call(DATA_SET_MAX_FRICTION_TORQUE, &args![target, friction]);
    let scale = x87_quiet(f32::from_bits(e.mem.u32(options + 0x10)));
    if scale != 1.0 {
        typed_call!(
            FAMILY,
            0x00cb_d9e0,
            crate::havok::dispatch_ops::bhkragdollconstraint::hk_hinge_constraint_cinfo_apply_scale(
                e,
                scale,
                Ptr::new(target)
            )
        );
    }
    let motor = e.call(DATA_GET_TWIST_MOTOR, &args![source]).u32();
    if motor != 0 {
        let copy = e.vcall(motor, 0xc, &args![]).u32();
        e.call(DATA_SET_MOTOR_0, &args![target, copy]);
        e.call(DATA_SET_MOTOR_1, &args![target, copy]);
        e.call(DATA_SET_MOTOR_2, &args![target, copy]);
        e.call(REMOVE_REFERENCE, &args![copy]);
        let flag = e.mem.u8(source + 0xa2);
        e.mem.set_u8(target + 0xa2, flag);
    }
    e.call(CINFO_CLONE_DATA, &args![this, target, options]);
}

// Typed from 00cc69d0
pub fn bhk_ragdoll_constraint_create_clone(e: &mut Engine, this: Ptr, options: u32) -> Ptr {
    let (word, saved) = enter_scope(e);
    typed_call!(
        FAMILY,
        0x00c8_76f0,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_clone_crit_lock(e)
    );
    let clone = new_constraint(e);
    e.call(CONSTRAINT_CLONE, &args![this, clone, options]);
    typed_call!(
        FAMILY,
        0x00c8_7700,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_clone_crit_unlock(e)
    );
    e.mem.set_u32(word, saved);
    Ptr::new(clone)
}

// Typed from 00cc6ef0
pub fn hk_ragdoll_constraint_cinfo_save_binary(e: &mut Engine, this: Ptr, writer: Ptr) {
    e.call(CINFO_SAVE_BINARY, &args![this, writer]);
    let data = e.mem.u32(this.addr() + 4);
    for (offset, size) in [
        (0x20, 0x40),
        (0x60, 0x40),
        (0x11c, 4),
        (0x12c, 4),
        (0x130, 4),
        (0x104, 4),
        (0x108, 4),
        (0xf8, 4),
    ] {
        stream_transfer(e, writer.addr(), 0x250, 0xc, data + offset, size);
    }
    let motor = e.mem.u32(data + 0xe0);
    // `00c8a4b0` is stdcall (RET 8, `(motor, stream)`) and does not read the ECX (this)
    // the caller sets.
    e.call(CINFO_SAVE_MOTOR, &args![motor, writer]);
    if e.mem.u32(data + 0xe0) != 0 {
        stream_transfer(e, writer.addr(), 0x250, 0xc, data + 0xa2, 1);
    }
}

// Typed from 00cc7090
pub fn hk_ragdoll_constraint_cinfo_get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    e.call(CINFO_GET_VIEWER_STRINGS, &args![this, strings]);
    let data = e.mem.u32(this.addr() + 4);
    if data == 0 {
        return;
    }
    e.with_stack(12, |e, point| {
        for (offset, name) in VECTOR_NAMES {
            e.call(COPY_POINT, &args![point, data + offset]);
            let text = e
                .call(NI_POINT3_GET_VIEWER_STRING, &args![point, name])
                .u32();
            push_viewer_string(e, strings, text);
        }
    });
    let degrees: f64 = e.global(DEGREES_PER_RADIAN);
    for (offset, name) in ANGLE_NAMES {
        let radians = f64::from(e.mem.f32(data + offset));
        let shown = x87_quiet(crate::native::to_float(radians * degrees));
        let text = e
            .call(NI_GET_VIEWER_STRING_FLOAT, &args![name, shown.to_bits()])
            .u32();
        push_viewer_string(e, strings, text);
    }
    let torque = x87_quiet_bits(e.mem.u32(data + 0xf8));
    let text = e
        .call(
            NI_GET_VIEWER_STRING_FLOAT,
            &args![FRICTION_TORQUE_NAME, torque],
        )
        .u32();
    push_viewer_string(e, strings, text);
}
