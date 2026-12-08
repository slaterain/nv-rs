//! The differential tests of `NiFlipController`'s typed functions (`engine_typed::animation::
//! flip_controller`) against their translations. The world: controllers with their texture arrays,
//! interpolators and texturing-property targets (each object with a stand-in vtable), streams whose
//! binary input and output transfer through stand-ins, and the exe's constants.
//!
//! What stands in: the allocators, the base classes' functions, the stream and array calls, the
//! interpolator slots, the map assignment and the shader-map getter. Everything else runs as
//! translated, in both engines. Byte-for-byte under both x87 control words: the family runs on
//! main and on the AI threads.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::animation::{self, flip_controller};

const VT_FN: u32 = 0x00ff_2000;
const VT_SLOTS: u32 = 0x100;
const LOG: u32 = 0x0300_0000;
const FLOAT_SWEEP: usize = 32;

const ONE: u32 = 0x3f80_0000;
const HALF: u32 = 0x3f00_0000;
const LOWEST: u32 = 0xff7f_ffff;
const NAN: u32 = 0x7fc0_0000;

// The controller's fields, as the translation reads them.
const FLAGS: u32 = 0x08;
const SCALED_TIME: u32 = 0x28;
const TARGET: u32 = 0x2c;
const INTERPOLATOR: u32 = 0x34;
const TEXTURES_BASE: u32 = 0x3c;
const TEXTURES_MAX_SIZE: u32 = 0x40;
const TEXTURES_SIZE: u32 = 0x42;
const TEXTURES_GROW_BY: u32 = 0x46;
const INDEX: u32 = 0x48;
const AFFECTED_MAP: u32 = 0x4c;
const CTRL_ID: u32 = 0x50;
const SIZE: u32 = 0x54;

// The exe's data.
const NI_TEXTURING_PROPERTY_RTTI: u32 = 0x011f_49a4;
const TWO_POW_32: u32 = 0x0109_9378;
const INDEX_ROUNDING: u32 = 0x0101_6408;
const SCALED_TIME_RESET: u32 = 0x0109_6324;
const FORMAT_DECIMAL: u32 = 0x0102_0764;
const FLOAT_VALUE_INVALID: u32 = 0x0109_a918;

// The callees.
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const NI_MALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_SPRINTF: u32 = 0x00a3_05b0;
const POINTER_ARRAY_ALLOCATE: u32 = 0x005e_0ba0;
const POINTER_ARRAY_DELETE: u32 = 0x004b_0220;
const TEXTURE_ARRAY_SET_SIZE: u32 = 0x0060_bef0;
const TEXTURE_ARRAY_SET_AT: u32 = 0x0060_c120;
const BASE_CONSTRUCT: u32 = 0x00a5_7640;
const BASE_COPY_MEMBERS: u32 = 0x00a5_7620;
const BASE_REGISTER_STREAMABLES: u32 = 0x00a5_7780;
const BASE_LINK_OBJECT: u32 = 0x00a5_7630;
const BASE_DESTRUCT: u32 = 0x00a6_d290;
const SIZED_DELETE: u32 = 0x00aa_1460;
const MAP_SET_TEXTURE: u32 = 0x004d_c540;
const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const STREAM_GET_NUMBER_OF_LINK_IDS: u32 = 0x00a6_3460;
const STREAM_READ_MULTIPLE_LINK_IDS: u32 = 0x00a6_4670;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const NI_OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const FLOAT_INTERPOLATOR_CONSTRUCT_WITH_DATA: u32 = 0x00a3_c340;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
// The base functions the family members forward to.
const INTERP_CONTROLLER_IS_EQUAL: u32 = 0x00c2_83f0;
const INTERP_CONTROLLER_SAVE_BINARY: u32 = 0x00c2_7120;
const INTERP_CONTROLLER_LOAD_BINARY: u32 = 0x00a2_f910;
const STREAM_RESOLVE_LINK_ID: u32 = 0x00a6_4620;
// Stand-ins for the binary stream's transfer functions.
const TRANSFER_READ: u32 = 0x00f0_0100;
const TRANSFER_WRITE: u32 = 0x00f0_0104;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// The bits of the case's float `i`.
fn bits(case: &Case, i: usize) -> u32 {
    case.f32(i).to_bits()
}

fn log(e: &mut Engine, tag: u32, word: u32) {
    let n = e.mem.u32(LOG);
    if n >= 0x7f0 {
        return;
    }
    e.mem.set_u32(LOG + 4 + 8 * n, tag);
    e.mem.set_u32(LOG + 8 + 8 * n, word);
    e.mem.set_u32(LOG, n + 1);
}

/// The exe's data the controller's code reads.
fn world(e: &mut Engine) {
    e.map(LOG, 0x4000);
    for page in [
        0x0101_5000,
        0x0101_6000,
        0x0102_0000,
        0x0102_d000,
        0x0103_d000,
        0x0109_6000,
        0x0109_9000,
        0x0109_a000,
        0x011f_3000,
        0x011f_4000,
        0x011f_6000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(TWO_POW_32, 0x4f80_0000); // 2^32
    e.mem.set_u32(0x0101_5f5c, 0x7f80_0001); // a signalling NaN
    e.mem.set_u64(INDEX_ROUNDING, 0.01f64.to_bits());
    e.mem.set_u32(SCALED_TIME_RESET, HALF);
    e.mem.set_u32(FORMAT_DECIMAL, 0);
    e.mem.set_u32(FLOAT_VALUE_INVALID, LOWEST);
}

fn block(e: &mut Engine, size: u32, words: &[u32]) -> u32 {
    let at = e.mem.alloc(size.max(4 * words.len() as u32));
    for (i, w) in (0u32..).zip(words) {
        e.mem.set_u32(at + 4 * i, *w);
    }
    at
}

/// Any vtable slot: logs `this` and its words.
fn any_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0xffff, a.first().copied().unwrap_or(0));
    for w in a.iter().skip(1) {
        log(e, 0xfffe, *w);
    }
    Ret::default()
}

/// A vtable with every slot on [`any_slot`].
fn vtable(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(VT_SLOTS);
    for slot in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + slot, VT_FN);
    }
    e.register(VT_FN, any_slot);
    vt
}

/// Puts `f` in `slot` of `vt`.
fn slot(e: &mut Engine, vt: u32, at: u32, f: impl FnMut(&mut Engine, &[u32]) -> Ret + 'static) {
    let addr = VT_FN + 0x1000 + at;
    e.register_double(addr, f);
    e.mem.set_u32(vt + at, addr);
}

/// An object of `size` bytes with its own [`vtable`].
fn object(e: &mut Engine, size: u32) -> u32 {
    let vt = vtable(e);
    let o = e.mem.alloc(size);
    e.mem.set_u32(o, vt);
    o
}

/// Counting `Interlocked` doubles.
fn counts(e: &mut Engine) {
    e.register_double(INTERLOCKED_INCREMENT, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register_double(INTERLOCKED_DECREMENT, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
}

/// A texture array controller: `textures` at `m_pBase`, the 16-bit size and capacity, the grow-by
/// step.
fn controller(e: &mut Engine, textures: &[u32], capacity: u16, grow_by: u16) -> u32 {
    let this = block(e, SIZE, &[0; SIZE as usize / 4]);
    let base = e.mem.alloc((4 * textures.len() as u32).max(4));
    for (i, t) in textures.iter().enumerate() {
        e.mem.set_u32(base + 4 * i as u32, *t);
    }
    e.mem.set_u32(this + TEXTURES_BASE, base);
    e.mem.set_u16(this + TEXTURES_SIZE, textures.len() as u16);
    e.mem.set_u16(this + TEXTURES_MAX_SIZE, capacity);
    e.mem.set_u16(this + TEXTURES_GROW_BY, grow_by);
    this
}

#[test]
fn animation_flip_get_target_float_value() {
    // The index: small, the sign bit, the ends of the word.
    Diff::new(entry!(
        0x00a4_f270,
        flip_controller::get_target_float_value(Ptr<_>, Ptr<_>)
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[
        0,
        1,
        0x7fff_ffff,
        0x8000_0000,
        0xffff_ffff,
        0x3f80_0000,
        0x4f00_0000,
        0x5f00_0000,
    ])])
    .setup(|e, case| {
        world(e);
        let this = block(e, SIZE, &[0; SIZE as usize / 4]);
        e.mem.set_u32(this + INDEX, case.word(0));
        let out = e.mem.alloc(4);
        vec![this, out]
    })
    .run()
    .assert_same();
}

#[test]
fn animation_flip_is_equal() {
    // The base's answer; the two affected maps; the interpolators (none, both, only this).
    Diff::new(entry!(
        0x00a4_f290,
        flip_controller::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&animation::ANIMATION)
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 0xffff_ffff]),
        Input::Of(&[0, 1, 0xffff_ffff]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        world(e);
        let answer = case.word(0);
        e.register_double(INTERP_CONTROLLER_IS_EQUAL, move |_, _| ret(answer));
        let this = block(e, SIZE, &[0; SIZE as usize / 4]);
        let other = block(e, SIZE, &[0; SIZE as usize / 4]);
        e.mem.set_u32(this + AFFECTED_MAP, case.word(1));
        e.mem.set_u32(other + AFFECTED_MAP, case.word(2));
        match case.word(3) {
            0 => {}
            1 => {
                let first = object(e, 0x10);
                e.mem.set_u32(this + INTERPOLATOR, first);
                let second = object(e, 0x10);
                e.mem.set_u32(other + INTERPOLATOR, second);
            }
            _ => {
                let first = object(e, 0x10);
                e.mem.set_u32(this + INTERPOLATOR, first);
            }
        }
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn animation_flip_create_blend_interpolator() {
    // The interpolator's byte +0xC before; the flag, the threshold (NaNs among it) and the array
    // size; whether the allocation succeeds.
    Diff::new(entry!(
        0x00a4_f2c0,
        flip_controller::create_blend_interpolator(Ptr<_>, u32, u32, u32, u32, u32) -> Ptr<_>
    ))
    .family(&animation::ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1, 0x41, 0xff]),
        Input::Of(&[0, 1, 0x7f80_0001, 0x7fc0_0000]),
        Input::Of(&[0, 1, 3]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        let block = e.mem.alloc(0x34);
        e.mem.set_u8(block + 0xc, case.word(0) as u8);
        let allocated = case.word(3) != 0;
        e.register_double(NI_ALLOCATE, move |_, _| {
            ret(if allocated { block } else { 0 })
        });
        e.register(NI_OBJECT_CONSTRUCT, |_, _| Ret::default());
        e.register(MEMORY_ALLOCATE, |_, _| Ret::default());
        if !allocated {
            e.map(0, 0x10);
        }
        vec![0x5000, 1, case.word(1), 2, case.word(2), 3]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn animation_flip_texture_at_index() {
    // The index against the array's 16-bit size.
    Diff::new(entry!(
        0x00a4_f300,
        flip_controller::texture_at_index(Ptr<_>, u32) -> u32
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = controller(e, &[0x6000, 0x6100, 0x6200], 3, 1);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn animation_flip_get_ctlr_id() {
    // The stored ID (none: it formats) and the affected map.
    Diff::new(entry!(
        0x00a4_f320,
        flip_controller::get_ctlr_id(Ptr<_>) -> u32
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 0x1234]), Input::Of(&[0, 1, 0xffff_ffff])])
    .setup(|e, case| {
        world(e);
        let buffer = e.mem.alloc(0x10);
        e.register_double(NI_MALLOC, move |_, _| ret(buffer));
        e.register(NI_SPRINTF, |_, _| Ret::default());
        let this = block(e, SIZE, &[0; SIZE as usize / 4]);
        e.mem.set_u32(this + CTRL_ID, case.word(0));
        e.mem.set_u32(this + AFFECTED_MAP, case.word(1));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn animation_flip_register_streamables() {
    // The base's answer; the texture count (null textures among them).
    Diff::new(entry!(
        0x00a4_f350,
        flip_controller::register_streamables(Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        world(e);
        let answer = case.word(0);
        e.register_double(BASE_REGISTER_STREAMABLES, move |_, _| ret(answer));
        let count = case.word(1);
        let mut textures = Vec::new();
        for i in 0..count {
            textures.push(if i % 2 == 0 { object(e, 0x10) } else { 0 });
        }
        let this = controller(e, &textures, count as u16, 1);
        vec![this, 0x8000]
    })
    .run()
    .assert_same();
}

#[test]
fn animation_flip_update() {
    // The flags (inactive, active, disabled 0x20, forced 0x80); the interpolator (none, its update
    // succeeding or not); its always-update answer; the float it writes (a NaN, the invalid
    // marker); the affected map; the target (none, a set map, an unset map, shader maps); the
    // texture count.
    Diff::new(entry!(0x00a4_f3a0, flip_controller::update(Ptr<_>, Ptr<_>)))
        .family(&animation::ANIMATION)
        .allow_nan_payloads()
        .float_sweep(FLOAT_SWEEP)
        .inputs(&[
            Input::Of(&[0x00, 0x08, 0x20, 0x28, 0x88]),
            Input::Of(&[0, 1, 2]),
            Input::Flag,
            Input::Of(&[ONE, 0x3f7f_be77, 0x40c0_0000, NAN, LOWEST]),
            Input::Of(&[0, 1, 2, 3, 0x400, 0x401, 0x402]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[1, 2, 3]),
        ])
        .max_cases(2048)
        .setup(|e, case| {
            world(e);
            let this = block(e, SIZE, &[0; SIZE as usize / 4]);
            e.mem.set_u8(this + FLAGS, case.word(0) as u8);
            e.mem.set_u32(this + SCALED_TIME, 1.5f32.to_bits());
            let count = case.word(6);
            let textures = [0x6000, 0x6100, 0x6200];
            let this_textures: Vec<u32> = textures[..count as usize].to_vec();
            let base = e.mem.alloc(4 * count);
            for (i, t) in this_textures.iter().enumerate() {
                e.mem.set_u32(base + 4 * i as u32, *t);
            }
            e.mem.set_u32(this + TEXTURES_BASE, base);
            e.mem.set_u16(this + TEXTURES_SIZE, count as u16);
            let interpolator = object(e, 0x10);
            let vt = e.mem.u32(interpolator);
            let value = case.word(3);
            let updated = case.word(1) == 1;
            slot(e, vt, 0x9c, move |e, a| {
                e.mem.set_u32(a[3], value);
                ret(u32::from(updated))
            });
            let always = case.word(2) != 0;
            slot(e, vt, 0xd4, move |_, _| ret(u32::from(always)));
            if case.word(1) != 0 {
                e.mem.set_u32(this + INTERPOLATOR, interpolator);
            }
            let target = match case.word(5) {
                0 => 0,
                kind => {
                    let target = e.mem.alloc(0x40);
                    let maps = e.mem.alloc(0x20);
                    e.mem.set_u32(target + 0x20, maps);
                    if kind == 1 {
                        e.mem.set_u16(target + 0x26, 4);
                        e.mem.set_u32(maps + 4 * 2, 0x7700);
                    } else {
                        e.mem.set_u16(target + 0x26, 2);
                    }
                    let shaders = e.mem.alloc(0x10);
                    if kind >= 2 {
                        let entries = e.mem.alloc(0x10);
                        if kind == 2 {
                            e.mem.set_u32(entries + 4, 0x7800);
                        }
                        e.mem.set_u32(shaders + 4, entries);
                        e.mem.set_u16(shaders + 0xa, 4);
                    }
                    e.mem.set_u32(target + 0x2c, shaders);
                    target
                }
            };
            e.mem.set_u32(this + TARGET, target);
            e.mem.set_u32(this + AFFECTED_MAP, case.word(4));
            e.register(MAP_SET_TEXTURE, |_, _| Ret::default());
            let update = e.mem.alloc(4);
            e.mem.set_f32(update, 3.0);
            vec![this, update]
        })
        .run()
        .assert_same();
}

#[test]
fn animation_flip_save_binary() {
    // The affected map; the texture count; whether there is an interpolator.
    Diff::new(entry!(
        0x00a4_f4e0,
        flip_controller::save_binary(Ptr<_>, Ptr<_>)
    ))
    .family(&animation::ANIMATION)
    .inputs(&[
        Input::Of(&[0, 3, 0xffff_ffff]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        e.register(INTERP_CONTROLLER_SAVE_BINARY, |_, _| Ret::default());
        let count = case.word(1);
        let textures: Vec<u32> = (0..count).map(|i| 0x6000 + i).collect();
        let this = controller(e, &textures, count as u16, 1);
        e.mem.set_u32(this + AFFECTED_MAP, case.word(0));
        let interpolator = if case.word(2) != 0 {
            object(e, 0x10)
        } else {
            0
        };
        e.mem.set_u32(this + INTERPOLATOR, interpolator);
        let stream = object(e, 0x260);
        let binary = e.mem.alloc(0x10);
        e.register_double(TRANSFER_WRITE, |e, a| {
            log(e, 0x7001, e.mem.u32(a[1]));
            ret(4)
        });
        e.mem.set_u32(binary + 0xc, TRANSFER_WRITE);
        e.mem.set_u32(stream + 0x250, binary);
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn animation_flip_destructor() {
    // The controller ID; the interpolator (none, one released to zero); the array base.
    Diff::new(entry!(0x00a4_f570, flip_controller::destructor(Ptr<_>)))
        .family(&animation::ANIMATION)
        .inputs(&[Input::Of(&[0, 1, 0x1234]), Input::Of(&[0, 1]), Input::Flag])
        .setup(|e, case| {
            world(e);
            counts(e);
            for addr in [NI_FREE, POINTER_ARRAY_DELETE, BASE_DESTRUCT] {
                e.register(addr, |_, _| Ret::default());
            }
            let this = block(e, SIZE, &[0; SIZE as usize / 4]);
            e.mem.set_u32(this + CTRL_ID, case.word(0));
            let base = if case.word(2) != 0 { e.mem.alloc(4) } else { 0 };
            e.mem.set_u32(this + TEXTURES_BASE, base);
            let interpolator = if case.word(1) != 0 {
                object(e, 0x10)
            } else {
                0
            };
            if interpolator != 0 {
                e.mem.set_u32(interpolator + 4, 1);
            }
            e.mem.set_u32(this + INTERPOLATOR, interpolator);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn animation_flip_interp_target_is_correct_type() {
    // The RTTI chain: none, the texturing property's record, another class, a null target.
    Diff::new(entry!(
        0x00a4_f5e0,
        flip_controller::interp_target_is_correct_type(Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        world(e);
        let target = object(e, 0x10);
        let vt = e.mem.u32(target);
        let chain = match case.word(0) {
            0 => 0,
            1 => block(e, 8, &[0x1111, NI_TEXTURING_PROPERTY_RTTI]),
            2 => block(e, 8, &[0x2222, 0]),
            _ => 0,
        };
        e.register_double(0x00f0_0008, move |_, _| ret(chain));
        e.mem.set_u32(vt + 8, 0x00f0_0008);
        let target = if case.word(0) == 3 { 0 } else { target };
        vec![0, target]
    })
    .run()
    .assert_same();
}

#[test]
fn animation_flip_load_binary() {
    // The file version (old: the timing is read; new: links only); the texture count; the start
    // time and step; whether the data, the key array and the interpolator allocate; whether an
    // old interpolator is replaced.
    Diff::new(entry!(
        0x00a4_f610,
        flip_controller::load_binary(Ptr<_>, Ptr<_>)
    ))
    .allow_nan_payloads()
    .float_sweep(FLOAT_SWEEP)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
        Input::F32,
        Input::F32Swept(HALF),
        Input::Flag,
        Input::Flag,
    ])
    .max_cases(1024)
    .goes_by_address(&[0x00a5_7c70])
    .setup(|e, case| {
        world(e);
        e.map(0, 0x100);
        e.register(INTERP_CONTROLLER_LOAD_BINARY, |_, _| Ret::default());
        e.register(STREAM_RESOLVE_LINK_ID, |_, _| Ret::default());
        let this = block(e, SIZE, &[0; SIZE as usize / 4]);
        let old = if case.word(5) != 0 {
            object(e, 0x10)
        } else {
            0
        };
        if old != 0 {
            e.mem.set_u32(old + 4, 1);
        }
        e.mem.set_u32(this + INTERPOLATOR, old);
        let stream = object(e, 0x260);
        e.mem.set_u32(
            stream + 0xd8,
            if case.word(0) == 1 {
                0x0a01_0068
            } else {
                0x0a01_0067
            },
        );
        let binary = e.mem.alloc(0x10);
        let words = [0x55, bits(case, 2), bits(case, 3)];
        let mut next = words.into_iter();
        e.register_double(TRANSFER_READ, move |e, a| {
            if let Some(w) = next.next() {
                e.mem.set_u32(a[1], w);
            }
            ret(4)
        });
        e.mem.set_u32(binary + 0x8, TRANSFER_READ);
        e.mem.set_u32(stream + 0x24c, binary);
        let count = case.word(1);
        e.register_double(STREAM_READ_MULTIPLE_LINK_IDS, move |_, _| ret(count));
        let data = e.mem.alloc(0x18);
        let interp = e.mem.alloc(0x18);
        let vt = vtable(e);
        e.mem.set_u32(interp, vt);
        let mut blocks = vec![if case.word(4) != 0 { data } else { 0 }, interp];
        e.register_double(NI_ALLOCATE, move |_, _| ret(blocks.remove(0)));
        e.register(NI_OBJECT_CONSTRUCT, |_, _| Ret::default());
        let keys = e.mem.alloc(0x20);
        e.register_double(MEMORY_ALLOCATE, move |_, _| ret(keys));
        e.register_double(FLOAT_INTERPOLATOR_CONSTRUCT_WITH_DATA, move |_, _| {
            ret(interp)
        });
        counts(e);
        vec![this, stream]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn animation_flip_construct() {
    // Whether the pointer array allocation succeeds.
    Diff::new(entry!(
        0x00a4_f820,
        flip_controller::construct(Ptr<_>) -> Ptr<_>
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        e.register(BASE_CONSTRUCT, |_, _| Ret::default());
        let base = if case.word(0) != 0 { e.mem.alloc(4) } else { 0 };
        e.register_double(POINTER_ARRAY_ALLOCATE, move |_, _| ret(base));
        let this = e.mem.alloc(SIZE);
        e.mem.write(this, &[0xaa; SIZE as usize]);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn animation_flip_scalar_deleting_destructor() {
    // The flags (bit 0: the sized delete); the controller's ID and interpolator.
    Diff::new(entry!(
        0x00a4_f880,
        flip_controller::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&animation::ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1, 2, 0xffff_ffff]),
        Input::Of(&[0, 0x1234]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        counts(e);
        for addr in [NI_FREE, POINTER_ARRAY_DELETE, BASE_DESTRUCT, SIZED_DELETE] {
            e.register(addr, |_, _| Ret::default());
        }
        let this = block(e, SIZE, &[0; SIZE as usize / 4]);
        e.mem.set_u32(this + CTRL_ID, case.word(1));
        let base = e.mem.alloc(4);
        e.mem.set_u32(this + TEXTURES_BASE, base);
        let interpolator = if case.word(2) != 0 {
            object(e, 0x10)
        } else {
            0
        };
        if interpolator != 0 {
            e.mem.set_u32(interpolator + 4, 1);
        }
        e.mem.set_u32(this + INTERPOLATOR, interpolator);
        vec![this, case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn animation_flip_set_texture_at() {
    // The index; the array's size, capacity and grow-by; whether the texture is null.
    Diff::new(entry!(
        0x00a4_f8a0,
        flip_controller::set_texture_at(Ptr<_>, Ptr<_>, u32)
    ))
    .family(&animation::ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1, 2, 5]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 4]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        counts(e);
        e.register(TEXTURE_ARRAY_SET_SIZE, |_, _| Ret::default());
        e.register(TEXTURE_ARRAY_SET_AT, |_, _| Ret::default());
        let this = block(e, SIZE, &[0; SIZE as usize / 4]);
        e.mem.set_u16(this + TEXTURES_SIZE, case.word(1) as u16);
        e.mem.set_u16(this + TEXTURES_MAX_SIZE, case.word(2) as u16);
        e.mem.set_u16(this + TEXTURES_GROW_BY, 3);
        let texture = if case.word(3) != 0 {
            let texture = object(e, 0x10);
            e.mem.set_u32(texture + 4, 0);
            texture
        } else {
            0
        };
        vec![this, texture, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn animation_flip_copy_members() {
    // The source's texture count; the destination's capacity.
    Diff::new(entry!(
        0x00a4_f920,
        flip_controller::copy_members(Ptr<_>, Ptr<_>, u32)
    ))
    .family(&animation::ANIMATION)
    .translation_calls_plainly(&[0x00a4_f8a0])
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 4])])
    .setup(|e, case| {
        world(e);
        counts(e);
        e.register(BASE_COPY_MEMBERS, |_, _| Ret::default());
        e.register(TEXTURE_ARRAY_SET_SIZE, |_, _| Ret::default());
        e.register(TEXTURE_ARRAY_SET_AT, |_, _| Ret::default());
        let textures: Vec<u32> = (0..case.word(0)).map(|_| object(e, 0x10)).collect();
        let this = controller(e, &textures, case.word(0) as u16, 1);
        e.mem.set_u32(this + AFFECTED_MAP, 9);
        let destination = controller(e, &[0; 2], case.word(1) as u16, 1);
        vec![this, destination, 0x4000]
    })
    .run()
    .assert_same();
}

#[test]
fn animation_flip_create_object() {
    // Whether the allocation succeeds and what the pointer array allocation answers.
    Diff::new(entry!(0x00a4_f970, flip_controller::create_object() -> Ptr<_>))
        .family(&animation::ANIMATION)
        .translation_calls_plainly(&[0x00a4_f820])
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            world(e);
            let block = e.mem.alloc(SIZE);
            let allocated = case.word(0) != 0;
            e.register_double(NI_ALLOCATE, move |_, _| {
                ret(if allocated { block } else { 0 })
            });
            e.register(BASE_CONSTRUCT, |_, _| Ret::default());
            let base = if case.word(1) != 0 { e.mem.alloc(4) } else { 0 };
            e.register_double(POINTER_ARRAY_ALLOCATE, move |_, _| ret(base));
            vec![]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn animation_flip_link_object() {
    // Whether there is a target; the link count; the links (textures and nulls).
    Diff::new(entry!(
        0x00a4_f990,
        flip_controller::link_object(Ptr<_>, Ptr<_>)
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        counts(e);
        e.register(BASE_LINK_OBJECT, |_, _| Ret::default());
        e.register(TEXTURE_ARRAY_SET_SIZE, |_, _| Ret::default());
        e.register(TEXTURE_ARRAY_SET_AT, |_, _| Ret::default());
        let this = block(e, SIZE, &[0; SIZE as usize / 4]);
        e.mem
            .set_u32(this + TARGET, if case.word(0) != 0 { 0x7000 } else { 0 });
        let stream = object(e, 0x10);
        let count = case.word(1);
        e.register_double(STREAM_GET_NUMBER_OF_LINK_IDS, move |_, _| ret(count));
        let textures: Vec<u32> = (0..3).map(|_| object(e, 0x10)).collect();
        let mut links: Vec<u32> = (0..count)
            .map(|i| match case.word(2) {
                0 => 0,
                1 => textures[i as usize],
                _ => {
                    if i % 2 == 0 {
                        textures[i as usize]
                    } else {
                        0
                    }
                }
            })
            .collect();
        e.register_double(STREAM_GET_OBJECT_FROM_LINK_ID, move |_, _| {
            ret(links.remove(0))
        });
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn animation_flip_create_clone() {
    // Whether the allocation succeeds; the source's texture count; the destination's capacity.
    Diff::new(entry!(
        0x00a4_fa20,
        flip_controller::create_clone(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&animation::ANIMATION)
    .translation_calls_plainly(&[0x00a4_f820, 0x00a4_f920, 0x00a4_f8a0])
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 4])])
    .setup(|e, case| {
        world(e);
        e.map(0, 0x100);
        counts(e);
        e.register(BASE_CONSTRUCT, |_, _| Ret::default());
        e.register(BASE_COPY_MEMBERS, |_, _| Ret::default());
        e.register(TEXTURE_ARRAY_SET_SIZE, |_, _| Ret::default());
        e.register(TEXTURE_ARRAY_SET_AT, |_, _| Ret::default());
        e.register(POINTER_ARRAY_ALLOCATE, |_, _| Ret::default());
        let block = e.mem.alloc(SIZE);
        let allocated = case.word(0) != 0;
        e.register_double(NI_ALLOCATE, move |_, _| {
            ret(if allocated { block } else { 0 })
        });
        let textures: Vec<u32> = (0..case.word(1)).map(|_| object(e, 0x10)).collect();
        let this = controller(e, &textures, case.word(1) as u16, 1);
        e.mem.set_u32(this + AFFECTED_MAP, 2);
        // The destination's array starts empty with room for the capacity.
        let _destination_capacity = case.word(2);
        vec![this, 0x4000]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}
