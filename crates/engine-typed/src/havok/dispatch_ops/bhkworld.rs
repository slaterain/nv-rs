use super::layouts::BhkWorld;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HAVOK_WORLD_VTABLE: u32 = 0x010c_3bc4;
const HAVOK_RELEASE: u32 = 0x00c9_05b0;
fn clear_pointers(e: &mut Engine, array: u32, count: u32) {
    e.call(MEMSET, &args![array, 0u32, count.wrapping_mul(4)]);
}
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let tls = e.tls();
    let saved = e.mem.u32(tls + SCOPE_WORD);
    e.mem.set_u32(tls + SCOPE_WORD, 0x10);
    (tls, saved)
}
fn hk_world(e: &mut Engine, this: Ptr) -> u32 {
    e.vcall(this.addr(), SLOT_GET_HK_WORLD, &[]).u32()
}
fn leave_scope(e: &mut Engine, scope: (u32, u32)) {
    e.mem.set_u32(scope.0 + SCOPE_WORD, scope.1);
}
const MEMSET: u32 = 0x00ec_61c0;
const SCOPE_WORD: u32 = 0x2b4;
const SLOT_GET_HK_WORLD: u32 = 0x94;
const HEAP_ALLOC: u32 = 0x00aa_3e40;
const HEAP_SINGLETON: u32 = 0x011f_6238;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
// Typed from 00c66570
pub fn bhk_on_startup_callback_invoke(e: &mut Engine) {
    let tls = e.tls();
    let previous = e.mem.u32(tls + 0x2b4);
    e.mem.set_u32(tls + 0x2b4, 0x10);
    let callback = e.global::<Ptr>(0x0126_8450);
    if !callback.is_null() {
        e.vcall(callback.addr(), 8, &args![1u32]);
    }
    e.mem.set_u32(tls + 0x2b4, previous);
}

// Typed from 00c66a00
pub fn bhk_world_scale_solver_info(e: &mut Engine, this: Ptr) {
    const MODE: u32 = 0x0126_77b8;
    const STEP_SIZE: u32 = 0x0126_77ac;
    const FREQUENCY: u32 = 0x0126_7b38;
    const MINIMUM: u32 = 0x0126_7b14;
    const MAXIMUM: u32 = 0x0126_7b20;
    const ORIGINAL_TAU: u32 = 0x011a_fe60;
    const TAU: u32 = 0x0126_7b50;
    let world = if this.is_null() {
        0
    } else {
        e.vcall(this.addr(), 0x94, &[]).u32()
    };
    if e.global::<u32>(MODE) != 2 {
        // 00c66a28..00c66a38: `FLD step; FDIV frequency; FSTP [ratio]`, then `FLD [ratio]` stays
        // on the x87 stack to the end of the branch (`ftol` pops only its own argument): it is
        // the `t` of the tau blend below. The decompiler shows it as the value left in ST0 by
        // the `ftol` call, which is the step over the frequency, not the clamped step count's
        // float.
        let ratio_bits = store_float(round_result(
            x87_load32(e.global::<u32>(STEP_SIZE)) / x87_m32(e.global::<u32>(FREQUENCY)),
        ));
        let ratio = x87_load32(ratio_bits);
        // 00c66a3c..00c66a5b: `FLD 4.0; FMUL ST1` (D8), the product stored and reloaded, kept
        // unless it is below the double 2.0 (`FCOM`, `TEST AH,5; JP`), which the float 2.0 at
        // `010162c0` then replaces.
        let fourfold = x87_load32(store_float(round_result(
            ratio * e.global::<f64>(0x0101_db80),
        )));
        let wanted = if fourfold < e.global::<f64>(0x0101_1590) {
            x87_load32(e.global::<u32>(0x0101_62c0))
        } else {
            fourfold
        };
        let wanted = x87_load32(store_float(wanted));
        let step_count = e.call(0x00ec_62c0, &args![wanted]).i32();
        e.mem.set_i32(world + 0x2f4, step_count);
        e.mem.set_u32(
            world + 0x300,
            store_float(round_result(1.0 / f64::from(step_count))),
        );
        let original_tau = store_float(x87_load32(e.global::<u32>(ORIGINAL_TAU)));
        e.set_global(TAU, original_tau);
        // 00c66a97..00c66aaf: `FLD [tau]; FLD ST0; FSUBP` leaves `1 - g`; `FLD 0.6; FMUL ST2` is
        // `DC CA`: `(1 - g) * 0.6` goes to ST2 and 0.6 stays on top; `FMULP ST3` makes `t * g` and
        // `FMULP ST2` multiplies it by 0.6; `FADDP` sums: `(1 - g) * 0.6 + (t * g) * 0.6`.
        let g = x87_load32(e.global::<u32>(TAU));
        let k = e.global::<f64>(0x0102_90b8);
        let blended = round_result(
            round_result(round_result(1.0 - g) * k) + round_result(round_result(ratio * g) * k),
        );
        let tau_bits = store_float(blended);
        e.mem.set_u32(world + 0x1e4, tau_bits);
        // `FLD [tau]` and `FDIV ST0,ST1` with the damping: `damping / tau`; then
        // `FDIV float [damping]`: `tau / damping`.
        let tau = x87_load32(tau_bits);
        let damping_bits = e.mem.u32(world + 0x1e8);
        e.mem.set_u32(
            world + 0x230,
            store_float(round_result(x87_load32(damping_bits) / tau)),
        );
        e.mem.set_u32(
            world + 0x234,
            store_float(round_result(tau / x87_m32(damping_bits))),
        );
        return;
    }

    // Mode 2 (`iUpdateType:HAVOK` = 2; the setting's default is 0).
    const FRAME: u32 = 0x011a_fe68;
    let frame_bits = e.global::<u32>(FRAME);
    // 00c66ade..00c66b12: `round(frame / minimum)`, stored and reloaded; `t` starts at the minimum.
    let ratio_bits = store_float(round_result(
        x87_load32(frame_bits) / x87_m32(e.global::<u32>(MINIMUM)),
    ));
    let rounded = e.call(0x00ec_9e10, &args![x87_load32(ratio_bits)]).f64();
    let mut scale_bits = store_float(rounded);
    let mut t_bits = store_float(x87_load32(e.global::<u32>(MINIMUM)));
    // 00c66b16..00c66b3f: a maximum above the rounded count (`FCOM`, `TEST AH,0x41; JNZ`, so a
    // NaN keeps the count) becomes the scale and `t` the frame over it.
    let maximum = x87_load32(e.global::<u32>(MAXIMUM));
    if maximum > x87_load32(scale_bits) {
        scale_bits = store_float(maximum);
        t_bits = store_float(round_result(x87_m32(frame_bits) / maximum));
    }
    // The scale stays on the x87 stack to c66bac: it is the argument of 00cbfef0.
    let scale = x87_load32(scale_bits);
    // 00c66b41..00c66b6e, with `tau` the old field: adds `tau + (frame / (t * scale) - 1)`.
    let tau_bits = store_float(x87_load32(e.mem.u32(world + 0x1e4)));
    e.mem.set_u32(this.addr() + 0x88, tau_bits);
    let product = round_result(x87_load32(t_bits) * scale);
    let ratio = round_result(x87_load32(frame_bits) / product);
    let tau_new = round_result(x87_load32(tau_bits) + round_result(ratio - 1.0));
    let tau_new_bits = store_float(tau_new);
    // 00c66b72..00c66b94: the same quotient, not stored between: adds
    // `(frame / (t * scale) - 1) + damping`.
    let damping_bits = store_float(x87_load32(e.mem.u32(world + 0x1e8)));
    e.mem.set_u32(this.addr() + 0x8c, damping_bits);
    let ratio = round_result(x87_load32(frame_bits) / product);
    let damping_new = round_result(round_result(ratio - 1.0) + x87_load32(damping_bits));
    let damping_new_bits = store_float(damping_new);
    e.mem.set_u32(world + 0x1e4, x87_quiet_bits(tau_new_bits));
    e.mem
        .set_u32(world + 0x1e8, x87_quiet_bits(damping_new_bits));
    let step_count = e.call(0x00cb_fef0, &args![store_float(scale)]).i32();
    e.mem.set_i32(world + 0x2f4, step_count);
    e.mem.set_u32(
        world + 0x300,
        store_float(round_result(1.0 / f64::from(step_count))),
    );
}

// Typed from 00c66c00
pub fn bhk_world_shift_broad_phase(e: &mut Engine, this: Ptr<BhkWorld>, requested: Ptr) {
    let target = e.mem.bytes(requested.addr(), 16);
    let origin = e.mem.bytes(this.addr() + 0x60, 16);
    let mut delta = [0.0f32; 4];
    for i in 0..4 {
        let a = f32::from_le_bytes(target[i * 4..i * 4 + 4].try_into().unwrap());
        let b = f32::from_le_bytes(origin[i * 4..i * 4 + 4].try_into().unwrap());
        delta[i] = a - b;
    }
    e.with_stack(32, |e, vectors| {
        let delta_bytes: Vec<u8> = delta.into_iter().flat_map(f32::to_le_bytes).collect();
        e.mem.write(vectors.addr(), &delta_bytes);
        let output = vectors.addr() + 16;
        let world = e.vcall(this.addr(), 0x94, &[]).u32();
        e.vcall(this.addr(), 0x94, &[]);
        typed_call!(
            FAMILY,
            0x00c9_6a20,
            crate::havok::hkpworld_l::shift_broad_phase(
                e,
                Ptr::new(world),
                vectors.addr(),
                output,
                0u32
            )
        );
        let shifted = e.mem.bytes(output, 16);
        e.vcall(this.addr(), 0x94, &[]);
        let origin = e.mem.bytes(this.addr() + 0x60, 16);
        let mut new_origin = [0u8; 16];
        for i in 0..4 {
            let prior = f32::from_le_bytes(origin[i * 4..i * 4 + 4].try_into().unwrap());
            let moved = f32::from_le_bytes(shifted[i * 4..i * 4 + 4].try_into().unwrap());
            new_origin[i * 4..i * 4 + 4].copy_from_slice(&(prior + moved).to_le_bytes());
        }
        e.mem.write(this.addr() + 0x60, &new_origin);
    });
}

// Typed from 00c66c90
pub fn bhk_world_init(e: &mut Engine, this: Ptr<BhkWorld>, cinfo: Ptr) {
    let tls = e.tls();
    let saved_tls = e.mem.u32(tls + 0x2b4);
    e.mem.set_u32(tls + 0x2b4, 0x10);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let havok_world = e.vcall(allocator, 4, &args![0x360u32]).u32();
    e.mem.set_u16(havok_world + 4, 0x360);
    let cinfo_base: Ptr = if cinfo.is_null() {
        Ptr::NULL
    } else {
        Ptr::new(cinfo.addr() - 0xf0)
    };
    e.call(0x00c9_5a80, &args![havok_world, cinfo_base, 0x111d4u32]);
    e.mem.set_u32(havok_world, HAVOK_WORLD_VTABLE);
    e.mem.set_u32(havok_world + 0x350, 0);
    let filter = e.global::<u32>(0x0126_77a8);
    if filter != 0 {
        typed_call!(
            FAMILY,
            0x00c9_77c0,
            crate::havok::hkpworld_h::set_collision_filter(
                e,
                Ptr::new(havok_world),
                filter,
                1u8,
                0u32,
                1u32
            )
        );
    }
    e.vcall(this.addr(), 0x8c, &args![havok_world]);
    e.call(0x00c9_05b0, &args![havok_world]);
    e.vcall(this.addr(), 0xbc, &args![cinfo]);
    let world = e.vcall(this.addr(), 0x94, &[]).u32();
    if world != 0 {
        e.call(0x00cb_fd20, &args![e.mem.u32(world + 0x80)]);
    }
    e.mem.set_u32(tls + 0x2b4, saved_tls);
}

// Typed from 00c66e20
pub fn bhk_world_set_solver_value(e: &mut Engine, this: Ptr<BhkWorld>, value: f32) {
    if e.mem.u32(this.addr() + 8) == 0 || value == 0.0 {
        return;
    }
    let mut i = 0;
    while i < e.get(this, BhkWorld::entityListenerCount) {
        let items = e.get(this, BhkWorld::entityListeners).addr();
        let listener = e.mem.u32(items + i as u32 * 4);
        if listener != 0 {
            e.vcall(listener, 0x18, &args![x87_quiet(value)]);
        }
        i += 1;
    }
}

// Typed from 00c66f10
pub fn bhk_world_assign_collision_group(e: &mut Engine, collidable: Ptr, filter: Ptr) -> bool {
    let world = e.mem.u32(collidable.addr() + 8);
    let filter_info = if world == 0 || world == 0xffff_fff0 {
        0
    } else {
        e.mem.u32(world + 0x2c)
    };
    let encoded_group = filter_info >> 16;
    let existing = e.mem.u32(filter.addr() + 0x10);
    // 00c66f82 / 00c66f72: `00c85ce0` (RET 4) is a thiscall on the collidable (ECX is
    // the first argument, loaded at 00c66f10 and not changed).
    if existing != 0 {
        e.call(0x00c8_5ce0, &args![collidable, existing]);
        return true;
    }
    let group = if encoded_group != 0 {
        encoded_group
    } else {
        let index = filter_info & 0x7f;
        let configured = e.mem.u32(0x0126_7e70 + index * 4);
        if configured != 0 {
            configured
        } else {
            let next = e.global::<u32>(0x011b_0808).wrapping_add(1) & 0xffff;
            let next = if next == 0 { 10 } else { next };
            e.set_global(0x011b_0808, next);
            next
        }
    };
    e.mem.set_u32(filter.addr() + 0x10, group);
    if encoded_group == 0 {
        e.call(0x00c8_5ce0, &args![collidable, group]);
    }
    // 00c66f78: AL is BL, set only on the paths that call 00c85ce0.
    encoded_group == 0
}

// Typed from 00c676e0
pub fn add_phantom_batch_clamps_the_count_even_without_a_world(
    e: &mut Engine,
    this: Ptr<BhkWorld>,
) {
    let scope = enter_scope(e);
    let count = e.get(this, BhkWorld::iPhantomBatchCount);
    if count != 0 {
        if count >= 200 {
            e.set(this, BhkWorld::iPhantomBatchCount, 200);
        }
        let world = hk_world(e, this.cast());
        if world != 0 {
            let array = e.get(this, BhkWorld::pPhantomBatch).addr();
            let count = e.get(this, BhkWorld::iPhantomBatchCount);
            typed_call!(
                FAMILY,
                0x00c9_54e0,
                crate::havok::hkpworld_j::add_phantom_batch(
                    e,
                    Ptr::new(world),
                    array,
                    count as i32
                )
            );
            let mut index = 0;
            while index < e.get(this, BhkWorld::iPhantomBatchCount) {
                let array = e.get(this, BhkWorld::pPhantomBatch).addr();
                let phantom = e.mem.u32(array + index * 4);
                let body = if phantom != 0 {
                    e.mem.u32(phantom + 0xc)
                } else {
                    0
                };
                if body != 0 {
                    let flags = e.mem.u8(body + 0x14);
                    e.mem.set_u8(body + 0x14, flags & 0xef);
                } else {
                    typed_call!(
                        FAMILY,
                        0x00c9_2c70,
                        crate::havok::hkpworld_h::remove_phantom(e, Ptr::new(world), phantom)
                    );
                }
                let array = e.get(this, BhkWorld::pPhantomBatch).addr();
                let phantom = e.mem.u32(array + index * 4);
                let property = e.with_stack(8, |e, slot| {
                    let found = typed_call!(
                        FAMILY,
                        0x00c8_5ef0,
                        crate::havok::bodies::world_object_property(
                            e,
                            slot,
                            phantom,
                            0x0126_7b70u32
                        )
                    );
                    e.mem.u32(found.addr())
                });
                if property != 0 {
                    e.with_stack(12, |e, request| {
                        e.mem.write(request.addr(), &[0; 12]);
                        e.vcall(property, 0x90, &args![request]);
                    });
                }
                let array = e.get(this, BhkWorld::pPhantomBatch).addr();
                let phantom = e.mem.u32(array + index * 4);
                e.call(HAVOK_RELEASE, &args![phantom]);
                index += 1;
            }
            let array = e.get(this, BhkWorld::pPhantomBatch).addr();
            let count = e.get(this, BhkWorld::iPhantomBatchCount);
            clear_pointers(e, array, count);
            e.set(this, BhkWorld::iPhantomBatchCount, 0);
        }
    }
    leave_scope(e, scope);
}

// Typed from 00c681c0
pub fn world_cinfo_constructor_sets_defaults_from_the_executable_constants(
    e: &mut Engine,
    this: Ptr,
) -> Ptr {
    let base = this.addr();
    typed_call!(FAMILY,0x00c9_0b80, crate::havok::sdk::support_90_constructor_writes_every_default_and_nothing_else::constructor_writes_every_default_and_nothing_else(e, this));
    let unit = e.mem.u32(0x0101_1d78);
    let second = e.mem.u32(0x011a_fed4);
    e.mem.set_u32(base, 0x010c_3c44);
    e.mem.set_u8(base + 0x29, 0);
    let scalar = e.mem.u32(0x0101_e2bc);
    e.mem.set_u32(base + 0x54, scalar);
    let scalar = e.mem.u32(0x0104_da48);
    e.mem.set_u32(base + 0x24, scalar);
    for (lane, word) in [unit, second, unit, unit].into_iter().enumerate() {
        e.mem.set_u32(
            base + 0x10 + u32::try_from(lane).expect("index fits in a game word") * 4,
            word,
        );
    }
    let flag = e.mem.u8(0x011a_fe5c);
    e.mem.set_u8(base + 0xd1, flag);
    e.mem.set_u8(base + 0xa7, 0);
    e.mem.set_u8(base + 0x28, 3);
    let scalar = e.mem.u32(0x0126_7b38);
    e.mem.set_u32(base + 0x68, scalar);
    this
}

// Typed from 00c68b50
pub fn list_add_head_pushes_the_old_head_into_a_new_second_node(
    e: &mut Engine,
    this: Ptr,
    item: Ptr,
) {
    if e.mem.u32(item.addr()) == 0 {
        return;
    }
    if e.mem.u32(this.addr()) == 0 {
        typed_call!(
            FAMILY,
            0x00c6_63d0,
            crate::havok::bodies::ref_assign(e, this, item)
        );
        return;
    }
    let node = e.call(HEAP_ALLOC, &args![HEAP_SINGLETON, 8u32]).u32();
    if node != 0 {
        let head = e.mem.u32(this.addr());
        e.mem.set_u32(node, head);
        if head != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![head + 4]);
        }
        e.mem.set_u32(node + 4, 0);
    }
    let second = e.mem.u32(this.addr() + 4);
    e.mem.set_u32(node + 4, second);
    e.mem.set_u32(this.addr() + 4, node);
    typed_call!(
        FAMILY,
        0x00c6_63d0,
        crate::havok::bodies::ref_assign(e, this, item)
    );
}

/// Round each arithmetic result to the precision selected by the current thread.
fn round_result(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
