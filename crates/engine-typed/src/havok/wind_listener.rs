//! `bhkWindListener`: its constructor, its deleting destructor and its per-frame update, which
//! turns the wind strength and phase into a rotated direction for every body of its list.
//! Runs on the main thread. The x87 steps are written at the running thread's precision, as the
//! translation does.

use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, Engine};

/// Runs `f` on an exe-shaped frame: a function that aligns `ESP` (`AND ESP,0xfffffff0`) and
/// then reserves `below` bytes (its `SUB ESP` and pushes) has its frame `below` bytes under a
/// 16-byte boundary; `f` gets the frame's lowest address.
fn with_aligned_frame<R>(e: &mut Engine, below: u32, f: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(below + 0x10, |e, raw| {
        let boundary = (raw.addr() + below + 0xf) & !0xf;
        f(e, boundary - below)
    })
}

/// Vtable of `bhkWindListener`.
const VTABLE_WIND_LISTENER: u32 = 0x010c_4b2c;
/// The destructor body (`005545f0`, thiscall on `this`).
const DESTRUCTOR_BODY: u32 = 0x0055_45f0;
/// `MemoryManager::Deallocate` (`00aa4060`, thiscall `(block)`) on the manager `011f6238`.
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const MEMORY_MANAGER: u32 = 0x011f_6238;

/// The wind listener globals: two floats (`01267c14` the strength, `01267c18` the phase), the
/// floats `011b02dc` (the strength limit) and `011b02e0` (the period the angle wraps at), the
/// float `01064f60` (the second noise sample position), the `double` `010c4b20` the time step is
/// divided by and the `double` `010290b0` (0.25).
const WIND_STRENGTH: u32 = 0x0126_7c14;
const WIND_PHASE: u32 = 0x0126_7c18;
const WIND_STRENGTH_LIMIT: u32 = 0x011b_02dc;
const WIND_ANGLE_PERIOD: u32 = 0x011b_02e0;
const WIND_SECOND_SAMPLE: u32 = 0x0106_4f60;
const WIND_TIME_DIVISOR: u32 = 0x010c_4b20;
const WIND_QUARTER: u32 = 0x0102_90b0;
/// `_ftol2` (`00ec62c0`, the value in `ST0`, a leading `f64`), `hkRotation::setAxisAngle`
/// (`00cb2e30`, `this` = the 0x30-byte rotation, `(axis, angle)`), `hkVector4::setRotatedDir`
/// (`00c7f700`, `this` = the result, `(rotation, vector)`) and `hkpEntity::activate`
/// (`00c9c1d0`).
const FTOL: u32 = 0x00ec_62c0;
const ROTATION_SET_AXIS_ANGLE: u32 = 0x00cb_2e30;
const VECTOR_SET_ROTATED_DIR: u32 = 0x00c7_f700;
const ENTITY_ACTIVATE: u32 = 0x00c9_c1d0;

/// `Update`'s frame under the 16-byte boundary: `SUB ESP,0x84` and three pushes.
const UPDATE_FRAME_BELOW: u32 = 0x90;

// Typed from 00c74760
/// `bhkWindListener` constructor (RTTI of vtable `010c4b2c`): clears `+0xc` and `+0x10`, sets
/// the word at `+4` and the byte at `+8` to 1, stores the vtable. Answers `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me + 0xc, 0);
    e.mem.set_u32(me + 0x10, 0);
    e.mem.set_u32(me + 4, 1);
    e.mem.set_u8(me + 8, 1);
    e.mem.set_u32(me, VTABLE_WIND_LISTENER);
    this
}

// Typed from 00c74780
/// `bhkWindListener` scalar deleting destructor (slot 0 of vtable `010c4b2c`, shared with
/// `bhkWaterListener`): runs the destructor body `005545f0` and, when bit 0 of `flags` is set,
/// hands the block to `MemoryManager::Deallocate`. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(DESTRUCTOR_BODY, &args![this]);
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00c74570
/// `bhkWindListener::Update` (Xbox PDB), thiscall with one float stack word, the time step.
/// Does nothing when the byte at `+8` is 0 or the strength `01267c14` is 0. Otherwise, with
/// `k = 1 - trunc(dt / 0x010c4b20)` as a float, for each node of the list starting at `+0xc`
/// (the list ends at a node whose first word is 0; the second word links to the next): `body` is
/// the word at +8 of the object the node's first word points to; the strength plus the noise of
/// virtual slot 0x28 (called with the strength) times 0.25 is limited to `[0, 011b02dc]` and
/// multiplied by `k`; the phase `01267c18` plus the noise of slot 0x28 (called with the float at
/// `01064f60`) is wrapped into `[0, 011b02e0]` by one subtraction or addition of that period.
/// Then the rotation of that angle about (0, 0, 1) (`setAxisAngle`) turns the direction (0, the
/// limited strength, 0, 0) (`setRotatedDir`) and, when `body` is not null, the body is activated
/// and its motion (`body + 0xe0`) gets virtual slot 0x5c called with the time step and the
/// rotated direction.
pub fn update(e: &mut Engine, this: Ptr, dt: f32) {
    let this = this.addr();
    if e.mem.u8(this + 8) == 0 {
        return;
    }
    let strength = e.mem.u32(WIND_STRENGTH);
    // `FLDZ` / `FCOMP`: equal (and not a NaN) ends the update.
    if x87_m32(strength) == 0.0 {
        return;
    }
    let divisor: f64 = e.global(WIND_TIME_DIVISOR);
    let quotient = x87_div(x87_load32(dt.to_bits()), divisor);
    let truncated = e.call(FTOL, &args![quotient]).i32();
    let scale = x87_store32(f64::from(1i32.wrapping_sub(truncated)));
    let quarter: f64 = e.global(WIND_QUARTER);
    // The exe's frame (aligned: `SUB ESP,0x84` and three pushes under the boundary) holds the
    // axis at +0x20, the rotated direction at +0x30, the direction at +0x40 and the rotation at
    // +0x50.
    with_aligned_frame(e, UPDATE_FRAME_BELOW, |e, frame| {
        let (axis, rotated, vector, rotation) =
            (frame + 0x20, frame + 0x30, frame + 0x40, frame + 0x50);
        let mut node = this + 0xc;
        while node != 0 && e.mem.u32(node) != 0 {
            let entry = e.mem.u32(node);
            let body = e.mem.u32(entry + 8);
            let noise = e.vcall(this, 0x28, &args![x87_quiet_bits(strength)]).f64();
            // `strength * 0.25 + noise` (`FADDP`), stored as a float.
            let mut limited = x87_store32(x87_add(noise, x87_mul(x87_load32(strength), quarter)));
            // `FLDZ` / `FCOM`: only an ordered "below zero" clamps.
            if 0.0 > x87_m32(limited) {
                limited = 0.0f32.to_bits();
            }
            let upper = x87_load32(e.mem.u32(WIND_STRENGTH_LIMIT));
            if upper < x87_load32(limited) {
                limited = x87_store32(upper);
            }
            let limited = x87_store32(x87_mul(x87_load32(limited), x87_m32(scale)));
            let sample = x87_quiet_bits(e.mem.u32(WIND_SECOND_SAMPLE));
            let noise = e.vcall(this, 0x28, &args![sample]).f64();
            let noise = x87_store32(noise);
            let mut angle = x87_store32(x87_add(x87_load32(e.mem.u32(WIND_PHASE)), x87_m32(noise)));
            let period = x87_load32(e.mem.u32(WIND_ANGLE_PERIOD));
            let current = x87_load32(angle);
            if period < current {
                angle = x87_store32(x87_sub(current, period));
            } else if 0.0 > current {
                angle = x87_store32(x87_add(current, period));
            }
            let angle = x87_store32(x87_load32(angle));
            for (lane, value) in [0.0f32, f32::from_bits(limited), 0.0, 0.0]
                .into_iter()
                .enumerate()
            {
                e.mem.set_f32(vector + 4 * lane as u32, value);
            }
            for (lane, value) in [0.0f32, 0.0, 1.0, 0.0].into_iter().enumerate() {
                e.mem.set_f32(axis + 4 * lane as u32, value);
            }
            e.call(ROTATION_SET_AXIS_ANGLE, &args![rotation, axis, angle]);
            e.call(VECTOR_SET_ROTATED_DIR, &args![rotated, rotation, vector]);
            if body != 0 {
                e.call(ENTITY_ACTIVATE, &args![body]);
                e.vcall(
                    body + 0xe0,
                    0x5c,
                    &args![x87_quiet_bits(dt.to_bits()), rotated],
                );
            }
            node = e.mem.u32(node + 4);
        }
    });
}
