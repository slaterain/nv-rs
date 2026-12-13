//! The precipitation shader's constructor, creator, destructor and deleting destructor, its
//! release slot, and two small slots of another shader: the two global float stores and the pass
//! start from +0x384.
//!
//! The shader object is the `BSShader` base plus its own fields; no float maths beyond the
//! x87 copies and the two sums, which round as the running thread's x87 does.

use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// `BSShader::BSShader` (`00be2200`), the shader's vtable (`010b8e80`) and the three words
/// copied to +0xa0 (`011a9b7c`, `011a9b80`, `011a9b84`).
const BS_SHADER_CONSTRUCT: u32 = 0x00be_2200;
const SHADER_VTABLE: u32 = 0x010b_8e80;
const SHADER_DEFAULT_WORDS: u32 = 0x011a_9b7c;
/// `BSShader::~BSShader` (`00be0f10`), `00be0870` and the Ni free (`00aa1460`).
const BS_SHADER_DESTRUCT: u32 = 0x00be_0f10;
const SHADER_RELEASE: u32 = 0x00be_0870;
const NI_FREE: u32 = 0x00aa_1460;
/// The precipitation shader's global vertex shaders (`012005d0`, four pointers), pixel shaders
/// (`012005c8`, two) and pass (`012005e0`).
const VERTEX_SHADERS: u32 = 0x0120_05d0;
const PIXEL_SHADERS: u32 = 0x0120_05c8;
const PASS: u32 = 0x0120_05e0;
/// The pass delete (`00e80190`).
const PASS_DELETE: u32 = 0x00e8_0190;
/// The interlocked imports.
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
/// `NiXenonShaderDeclaration::Create` (`00e76700`), the Ni allocation (`00aa13e0`) and the
/// renderer (`011f9508`).
const DECLARATION_CREATE: u32 = 0x00e7_6700;
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const RENDERER: u32 = 0x011f_9508;
/// The four globals `set_global_floats` writes.
const FLOAT_STORE_FIRST: u32 = 0x0120_0658;
const FLOAT_STORE_SECOND: u32 = 0x0120_0668;
const FLOAT_SUM_FIRST: u32 = 0x0120_0608;
const FLOAT_SUM_SECOND: u32 = 0x0120_060c;

/// A reference-counted object released: `InterlockedDecrement` on its count at +4, and deleted
/// through its vtable slot +4 when that answers 0.
fn release_reference(e: &mut Engine, object: u32) {
    let left = e
        .call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32();
    if left == 0 {
        e.vcall(object, 4, &args![]);
    }
}

/// An `NiPointer` cleared: when the slot holds an object, it is released and the slot cleared.
fn clear_pointer(e: &mut Engine, slot: u32) {
    let old = e.mem.u32(slot);
    if old != 0 {
        release_reference(e, old);
        e.mem.set_u32(slot, 0);
    }
}

/// A pass pointer cleared: its count at +0x64 lowered, the pass deleted at 0, the slot cleared.
fn clear_pass(e: &mut Engine, slot: u32) {
    let pass = e.mem.u32(slot);
    if pass != 0 {
        let left = e.mem.u32(pass + 0x64).wrapping_sub(1);
        e.mem.set_u32(pass + 0x64, left);
        if left == 0 {
            e.call(PASS_DELETE, &args![pass]);
        }
        e.mem.set_u32(slot, 0);
    }
}

/// The precipitation shader's globals cleared (releasing what they hold).
fn clear_globals(e: &mut Engine) {
    for index in 0..4u32 {
        clear_pointer(e, VERTEX_SHADERS + 4 * index);
    }
    for index in 0..2u32 {
        clear_pointer(e, PIXEL_SHADERS + 4 * index);
    }
    clear_pass(e, PASS);
}

// Typed from 00bb04b0
/// The constructor of shader 0x1e: the base constructor, the vtable, +0x9c cleared, 0.0 at
/// +0xa0, +0xa4, +0xa8, +0x68 set to 0x12, 0.0 at +0x90, +0x94, +0x98, the three words at
/// `011a9b7c` copied to +0xa0.. and the byte +0x24 set to 1. Answers `this`.
pub fn shader_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(BS_SHADER_CONSTRUCT, &args![base]);
    e.mem.set_u32(base, SHADER_VTABLE);
    e.mem.set_u32(base + 0x9c, 0);
    for offset in [0xa0u32, 0xa4, 0xa8] {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_u32(base + 0x68, 0x12);
    for offset in [0x90u32, 0x94, 0x98] {
        e.mem.set_u32(base + offset, 0);
    }
    for index in 0..3u32 {
        let word = e.mem.u32(SHADER_DEFAULT_WORDS + 4 * index);
        e.mem.set_u32(base + 0xa0 + 4 * index, word);
    }
    e.mem.set_u8(base + 0x24, 1);
    this
}

// Typed from 00bb0660
/// The creator `GetShader` calls for shader 0x1e: makes a declaration of three entries and two
/// streams, sets its entries through slot +0x8c, calls +0x94 and +0xb4, allocates 0xac bytes
/// and runs the constructor on them (a null allocation is used as it is), calls the shader's
/// slots +0x4c, +0x13c, +0x148, +0x11c and +0xc0 with the declaration, and answers the shader.
pub fn make_shader_1e(e: &mut Engine) -> Ptr {
    let renderer = e.mem.u32(RENDERER);
    let declaration = e
        .call(DECLARATION_CREATE, &args![renderer, 3u32, 2u32])
        .u32();
    for entry in [[0u32, 0, 0, 2, 0], [1, 7, 5, 1, 0]] {
        e.vcall(declaration, 0x8c, &entry);
    }
    e.vcall(
        declaration,
        0x94,
        &args![1u32, 0u32, 6u32, 0x8000_0000u32, 2u32, 5u32, 1u32, 0u32],
    );
    e.vcall(declaration, 0xb4, &args![]);
    let block = e.call(NI_ALLOCATE, &args![0xacu32]).u32();
    let shader = if block != 0 {
        typed_call!(FAMILY, 0x00bb_04b0, shader_construct(e, Ptr::new(block))).addr()
    } else {
        0
    };
    for slot in [0x4cu32, 0x13c, 0x148, 0x11c] {
        e.vcall(shader, slot, &args![]);
    }
    e.vcall(shader, 0xc0, &args![declaration]);
    Ptr::new(shader)
}

// Typed from 00bb0550
/// The precipitation shader's destructor: the vtable, the globals cleared, the object at +0x9c
/// released (the pointer left), the base destructor.
pub fn shader_destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, SHADER_VTABLE);
    clear_globals(e);
    let held = e.mem.u32(base + 0x9c);
    if held != 0 {
        release_reference(e, held);
    }
    e.call(BS_SHADER_DESTRUCT, &args![base]);
}

// Typed from 00bb09b0
/// A vtable slot (+0x4c), no stack words: runs `00be0870`, clears the global shaders and the
/// global pass, and answers what `00be0870` answered.
pub fn shader_release(e: &mut Engine, this: Ptr) -> bool {
    let result = e.call(SHADER_RELEASE, &args![this]).bool();
    clear_globals(e);
    result
}

// Typed from 00bb0a50
/// The precipitation shader's scalar deleting destructor (slot +0), `RET 4`: the destructor and,
/// when bit 0 of the flags is set, the 0xac bytes freed. Answers `this`.
pub fn shader_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00bb_0550, shader_destroy(e, this));
    if flags & 1 != 0 {
        e.call(NI_FREE, &args![this, 0xacu32]);
    }
    this
}

// Typed from 00bb1390
/// `cdecl(four floats)`: the first two stored (through the x87) at `01200658` and `01200668`,
/// the last two added to the floats at `01200608` and `0120060c`.
pub fn set_global_floats(e: &mut Engine, first: f32, second: f32, third: f32, fourth: f32) {
    e.mem.set_u32(
        FLOAT_STORE_FIRST,
        engine_core::x87::x87_quiet_bits(first.to_bits()),
    );
    e.mem.set_u32(
        FLOAT_STORE_SECOND,
        engine_core::x87::x87_quiet_bits(second.to_bits()),
    );
    let sum = engine_core::x87::x87_add(
        engine_core::x87::x87_load32(e.mem.u32(FLOAT_SUM_FIRST)),
        engine_core::x87::x87_m32(third.to_bits()),
    );
    e.mem
        .set_u32(FLOAT_SUM_FIRST, engine_core::x87::x87_store32(sum));
    let sum = engine_core::x87::x87_add(
        engine_core::x87::x87_load32(e.mem.u32(FLOAT_SUM_SECOND)),
        engine_core::x87::x87_m32(fourth.to_bits()),
    );
    e.mem
        .set_u32(FLOAT_SUM_SECOND, engine_core::x87::x87_store32(sum));
}

// Typed from 00bb1a70
/// A vtable entry at `010b92b4`, no stack words: calls the shader's own vtable +0x128 with its
/// word +0x384.
pub fn start_pass_384(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let pass = e.mem.u32(base + 0x384);
    e.vcall(base, 0x128, &args![pass]);
}

/// The precipitation pass's callees: the new pass (`00e804d0`), the stage's creation
/// (`00e7edf0`), default set-up (`00be0cf0`), filter mode (`00e7def0`) and set on the pass
/// (`00e802b0`); the pass's render-state block maker (`00e7f5d0`) and setter (`00e7f430`).
const NEW_PASS: u32 = 0x00e8_04d0;
const CREATE_NEW_STAGE: u32 = 0x00e7_edf0;
const SETUP_DEFAULT_STAGE: u32 = 0x00be_0cf0;
const SET_FILTER_MODE: u32 = 0x00e7_def0;
const PASS_SET_STAGE: u32 = 0x00e8_02b0;
const NEW_RENDER_STATES: u32 = 0x00e7_f5d0;
const SET_RENDER_STATE: u32 = 0x00e7_f430;
/// The precipitation pass's render states, in order.
const PRECIP_RENDER_STATES: [(u32, u32); 6] =
    [(7, 1), (0xe, 0), (0x17, 4), (0x1b, 1), (0x13, 5), (0x14, 6)];
/// The stage delete (`00e7ecd0`).
const STAGE_DELETE: u32 = 0x00e7_ecd0;

/// An `NiPointer` assignment: nothing when the slot already holds the object; else the old one
/// released, the slot set and the new object's count incremented.
fn assign_pointer(e: &mut Engine, slot: u32, object: u32) {
    let old = e.mem.u32(slot);
    if old == object {
        return;
    }
    if old != 0 {
        release_reference(e, old);
    }
    e.mem.set_u32(slot, object);
    if object != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![object.wrapping_add(4)]);
    }
}

/// A stage reference dropped: its count at +0x60 lowered, the stage deleted at 0.
fn stage_release(e: &mut Engine, stage: u32) {
    if stage != 0 {
        let left = e.mem.u32(stage + 0x60).wrapping_sub(1);
        e.mem.set_u32(stage + 0x60, left);
        if left == 0 {
            e.call(STAGE_DELETE, &args![stage]);
        }
    }
}

/// A render state set on a pass: its block at +0x30 made first when null, then set with the
/// state, the value and 1.
fn pass_render_state(e: &mut Engine, pass: u32, state: u32, value: u32) {
    if e.mem.u32(pass + 0x30) == 0 {
        let block = e.call(NEW_RENDER_STATES, &args![]).u32();
        e.mem.set_u32(pass + 0x30, block);
    }
    let block = e.mem.u32(pass + 0x30);
    e.call(SET_RENDER_STATE, &args![block, state, value, 1u32]);
}

// Typed from 00bb0770
/// A vtable slot (+0x148), no stack words: the precipitation pass. Gives the global pass a new
/// pass, makes a texture stage (into a cleared stack pointer), sets it up (default stage,
/// filter 1) and puts it on the pass; the pass's vertex (+0x5c) and pixel (+0x44) pointers take
/// the first global vertex and pixel shaders; the render states (7, 1), (0xe, 0), (0x17, 4),
/// (0x1b, 1), (0x13, 5), (0x14, 6), (0xf, 0), (0xa8, 7); then the stage is released. Answers
/// true.
pub fn precipitation_pass(e: &mut Engine, _this: Ptr) -> bool {
    e.with_stack(4, |e, local| {
        let local = local.addr();
        e.mem.set_u32(local, 0);
        e.call(NEW_PASS, &args![PASS]);
        e.call(CREATE_NEW_STAGE, &args![local]);
        let stage = e.mem.u32(local);
        e.call(SETUP_DEFAULT_STAGE, &args![stage, 0u32, 3u32, 2u32, 1u32]);
        let stage = e.mem.u32(local);
        e.call(SET_FILTER_MODE, &args![stage, 1u32]);
        let stage = e.mem.u32(local);
        let pass = e.mem.u32(PASS);
        let position = e.mem.u32(pass + 0x14);
        e.call(PASS_SET_STAGE, &args![pass, position, stage]);
        let pass = e.mem.u32(PASS);
        let vertex = e.mem.u32(VERTEX_SHADERS);
        assign_pointer(e, pass + 0x5c, vertex);
        let pass = e.mem.u32(PASS);
        let pixel = e.mem.u32(PIXEL_SHADERS);
        assign_pointer(e, pass + 0x44, pixel);
        // The sixth state reuses the pass read for the fifth.
        let mut pass = 0;
        for (index, (state, value)) in PRECIP_RENDER_STATES.iter().enumerate() {
            if index != 5 {
                pass = e.mem.u32(PASS);
            }
            pass_render_state(e, pass, *state, *value);
        }
        for (state, value) in [(0xfu32, 0u32), (0xa8, 7)] {
            let pass = e.mem.u32(PASS);
            pass_render_state(e, pass, state, value);
        }
        let stage = e.mem.u32(local);
        stage_release(e, stage);
    });
    true
}
