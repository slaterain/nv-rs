//! Differential tests for `engine_typed::ai::combat_threat_map` (36 functions: `00405430` and
//! `009a44e0`..`009a5e80`) against `engine_fallout_ai::units::fallout_ai::combatthreatmap`.

use engine as _;
use engine_core::entry;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_core::x87::{x87_add, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub};
use engine_typed::ai::{combat_threat_map, AI};
use engine_typed::{dispatch, pathing, save};

/// Page holding the call log and stand-in answers for each case.
const LOG: u32 = 0x0300_0000;
const SEED_SLOT: u32 = 0x0300_3f00;
const MUTATE_TABLE_SLOT: u32 = 0x0300_3f04;
const CALL_SEQ_SLOT: u32 = 0x0300_3f08;
const AGE_SLOT: u32 = 0x0300_3f18;
const FORM_ID_SLOT: u32 = 0x0300_3f20;

/// Global constants and settings read by the executable.
const ZERO_DOUBLE: u32 = 0x0101_2060;
const ONE_DOUBLE: u32 = 0x0101_2070;
const TWO_DOUBLE: u32 = 0x0101_1590;
const FLOAT_MAX_DOUBLE: u32 = 0x0102_31b0;
const AGE_LIMIT: u32 = 0x0102_6998;
const HALF: u32 = 0x0101_6248;
const FLOAT_MAX: u32 = 0x0108_e2b0;
const FLOAT_1024: u32 = 0x0102_36e0;
const ZERO_VECTOR: u32 = 0x011f_426c;

const SETTING_BOOL_DEBUG: u32 = 0x011f_1ba0;
const SETTING_SPEED_SCALE: u32 = 0x011c_f48c;
const SETTING_COST_SCALE: u32 = 0x011c_ef98;
const SETTING_FALLOFF_SCALE: u32 = 0x011c_e990;
const SETTING_MIN_DAMAGE: u32 = 0x011c_f3f0;
const SETTING_MIN_RADIUS: u32 = 0x011c_ea74;
const SETTING_WINDOW_CAP: u32 = 0x011c_eabc;
const SETTING_DEFAULT_END: u32 = 0x011c_f764;
const SETTING_SCORE_FLOOR: u32 = 0x011c_fbcc;

/// Vtable addresses written by the constructors and destructors.
const VTABLE_COMBAT_THREAT_MAP: u32 = 0x0108_e2e8;
const VTABLE_NI_TMAP_BASE: u32 = 0x0108_e328;

/// Fake vtable callback addresses for test maps and references.
const VT_HASH: u32 = 0xf010_0000;
const VT_EQUAL: u32 = 0xf010_0004;
const VT_SET_VALUE: u32 = 0xf010_0008;
const VT_CLEAR: u32 = 0xf010_000c;
const VT_NEW_ITEM: u32 = 0xf010_0010;
const VT_DELETE_ITEM: u32 = 0xf010_0014;
const VT_REF_POSITION: u32 = 0xf010_0020;
const VT_REF_3D: u32 = 0xf010_0024;
const VT_REF_FLAG: u32 = 0xf010_0028;
const VT_DETACH: u32 = 0xf010_002c;
const VT_PROCESS_CTRL: u32 = 0xf010_0030;

/// Control words covering 24-bit main-thread modes and 53-bit AI-thread mode.
const ROUNDING_BY_THREAD: [u16; 5] = [0x007f, 0x047f, 0x087f, 0x0c7f, 0x027f];

/// Other-family `typed_call!` targets reached by `combat_threat_map`; tested here through stand-ins
/// except in `remove_at_word_map_dispatch`, which runs `PATHING`, `DISPATCH`, and `SAVE` live.
const NATIVES_BY_ADDRESS: &[u32] = &[
    0x0040_1000,
    0x0040_1030,
    0x0040_3d30,
    0x0040_3e20,
    0x0040_4010,
    0x0040_8d60,
    0x0041_81e0,
    0x0043_9e90,
    0x0043_9ef0,
    0x0045_34f0,
    0x0045_bb20,
    0x0045_cec0,
    0x0048_39c0,
    0x004a_3760,
    0x004a_7290,
    0x004b_9ba0,
    0x0056_4db0,
    0x0063_3c90,
    0x0063_c8a0,
    0x0065_3270,
    0x0066_ca00,
    0x0069_15d0,
    0x006a_7f50,
    0x006b_7f20,
    0x006e_3850,
    0x006f_a820,
    0x0084_4700,
    0x0085_3130,
    0x0086_5db0,
    0x00aa_13e0,
    0x00ec_43fb,
];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ret_f(value: f32) -> Ret {
    Ret {
        st0: f64::from(value),
        ..Ret::default()
    }
}

fn log(e: &mut Engine, tag: u32, word: u32) {
    let n = e.mem.u32(LOG);
    if n >= 0x7c0 {
        return;
    }
    e.mem.set_u32(LOG + 4 + 8 * n, tag);
    e.mem.set_u32(LOG + 8 + 8 * n, word);
    e.mem.set_u32(LOG, n + 1);
}

fn dirty(e: &mut Engine, size: u32) -> u32 {
    let addr = e.mem.alloc(size);
    for off in (0..size).step_by(4) {
        if off + 4 <= size {
            e.mem.set_u32(addr + off, 0x6b6b_6b6b);
        }
    }
    for off in (size & !3)..size {
        e.mem.set_u8(addr + off, 0x6b);
    }
    addr
}

fn put_vec3(e: &mut Engine, at: u32, v: [f32; 3]) {
    for (i, val) in (0u32..).zip(v) {
        e.mem.set_f32(at + 4 * i, val);
    }
}

fn vec3(e: &Engine, at: u32) -> [u32; 3] {
    [e.mem.u32(at), e.mem.u32(at + 4), e.mem.u32(at + 8)]
}

fn setting_slot(e: &mut Engine, addr: u32, value: f32) {
    e.mem.set_f32(addr + 4, value);
}

fn base_world(e: &mut Engine, seed: u32) {
    e.map(LOG, 0x4000);
    e.mem.set_u32(SEED_SLOT, seed);
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_6000,
        0x0102_3000,
        0x0102_6000,
        0x0108_e000,
        0x011c_e000,
        0x011c_f000,
        0x011f_1000,
        0x011f_4000,
    ] {
        e.map(page, 0x1000);
    }
    e.set_global(ZERO_DOUBLE, 0.0f64);
    e.set_global(ONE_DOUBLE, 1.0f64);
    e.set_global(TWO_DOUBLE, 2.0f64);
    e.set_global(FLOAT_MAX_DOUBLE, f32::MAX as f64);
    // Exact 01026998 constant in FalloutNV.exe (`0.33f32 as f64`).
    e.set_global(AGE_LIMIT, f64::from(0.33f32));
    e.set_global(HALF, 0.5f32);
    e.set_global(FLOAT_MAX, f32::MAX);
    e.set_global(FLOAT_1024, 1024.0f32);
    put_vec3(e, ZERO_VECTOR, [0.0, 0.0, 0.0]);

    setting_slot(e, SETTING_SPEED_SCALE, 2.0);
    setting_slot(e, SETTING_COST_SCALE, 4.0);
    setting_slot(e, SETTING_FALLOFF_SCALE, 3.0);
    setting_slot(e, SETTING_MIN_DAMAGE, 2.0);
    setting_slot(e, SETTING_MIN_RADIUS, 1.0);
    setting_slot(e, SETTING_WINDOW_CAP, 10.0);
    setting_slot(e, SETTING_DEFAULT_END, 50.0);
    setting_slot(e, SETTING_SCORE_FLOOR, 0.5);

    e.register(0x0040_3e20, |_, a| ret(a[0] + 4));
    e.register(0x0040_8d60, |_, a| ret(a[0] + 4));
    e.register(0x0040_1000, |e, a| ret(dirty(e, a[0].max(4))));
    e.register(0x0040_1030, |e, a| {
        log(e, 0x0040_1030, a[0]);
        Ret::default()
    });
    e.register(0x00aa_1070, |e, a| ret(dirty(e, a[0].max(4))));
    e.register(0x00aa_10f0, |e, a| {
        log(e, 0x00aa_10f0, a[0]);
        Ret::default()
    });
    e.register(0x0040_3d30, |e, a| {
        for off in 0..a[2] {
            e.mem.set_u8(a[0].wrapping_add(off), a[1] as u8);
        }
        ret(a[0])
    });
    e.register(0x0043_00a0, |e, a| {
        e.mem.set_u32(a[0], 0);
        ret(a[0])
    });
    e.register(0x0043_5dd0, |_, _| ret_f(100.0));
    e.register(0x0043_5de0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(0x0043_5e00, |e, a| {
        let now = 100.0f32;
        ret_f(now - f32::from_bits(e.mem.u32(a[0])))
    });
    e.register(0x0063_3c90, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(0x0045_cec0, |e, a| {
        log(e, 0x0045_cec0, a[0]);
        e.mem.set_u32(a[0], 0);
        Ret::default()
    });
    e.register(0x0056_4db0, |e, a| {
        log(e, 0x0056_4db0, a[0]);
        log(e, 0x0056_4db1, a[1]);
        Ret::default()
    });
    e.register(0x0045_34f0, |e, a| {
        log(e, 0x0045_34f0, a[0]);
        log(e, 0x0045_34f1, a[1]);
        Ret::default()
    });
    e.register(0x006a_7f50, |e, a| ret_f(e.mem.f32(a[0])));
    e.register(0x009a_4690, |e, a| {
        let t = a[0];
        if t >= 0x1_0000 {
            e.mem.set_u32(t, a[1]);
            e.mem.set_u32(t + 4, a[2]);
            if a[6] == 0 {
                e.mem.set_u32(t + 8, a[3]);
            }
            e.mem.set_u32(t + 0xc, a[4]);
            e.mem.set_u32(t + 0x10, a[5]);
        }
        Ret::default()
    });
}

fn install_vector_math(e: &mut Engine) {
    e.register(0x0045_7910, |e, a| {
        let v = [e.mem.f32(a[0]), e.mem.f32(a[0] + 4), e.mem.f32(a[0] + 8)];
        let len = (f64::from(v[0]).powi(2) + f64::from(v[1]).powi(2) + f64::from(v[2]).powi(2))
            .sqrt() as f32;
        if len as f64 > 1e-6 {
            put_vec3(e, a[0], [v[0] / len, v[1] / len, v[2] / len]);
            ret_f(len)
        } else {
            put_vec3(e, a[0], [0.0, 0.0, 0.0]);
            ret_f(0.0)
        }
    });
    e.register(0x0045_bb20, |e, a| {
        let s = f32::from_bits(a[2]);
        for i in 0..3 {
            let v = x87_store32(x87_mul(
                x87_m32(e.mem.u32(a[0] + 4 * i)),
                x87_m32(s.to_bits()),
            ));
            e.mem.set_u32(a[1] + 4 * i, v);
        }
        ret(a[1])
    });
    e.register(0x004a_3760, |e, a| {
        let s = f32::from_bits(a[1]);
        for i in 0..3 {
            let v = x87_store32(x87_mul(
                x87_m32(e.mem.u32(a[2] + 4 * i)),
                x87_m32(s.to_bits()),
            ));
            e.mem.set_u32(a[0] + 4 * i, v);
        }
        ret(a[0])
    });
    e.register(0x0043_9e90, |e, a| {
        for i in 0..3 {
            let v = x87_store32(x87_add(
                x87_m32(e.mem.u32(a[0] + 4 * i)),
                x87_m32(e.mem.u32(a[2] + 4 * i)),
            ));
            e.mem.set_u32(a[1] + 4 * i, v);
        }
        ret(a[1])
    });
    e.register(0x0043_9ef0, |e, a| {
        for i in 0..3 {
            let v = x87_store32(x87_sub(
                x87_m32(e.mem.u32(a[0] + 4 * i)),
                x87_m32(e.mem.u32(a[2] + 4 * i)),
            ));
            e.mem.set_u32(a[1] + 4 * i, v);
        }
        ret(a[1])
    });
    e.register(0x0063_c8a0, |e, a| {
        for i in 0..3 {
            let v = x87_store32(x87_add(
                x87_m32(e.mem.u32(a[0] + 4 * i)),
                x87_m32(e.mem.u32(a[1] + 4 * i)),
            ));
            e.mem.set_u32(a[0] + 4 * i, v);
        }
        ret(a[0])
    });
    e.register(0x004a_7290, |e, a| {
        let mut sum = 0.0f64;
        for i in 0..3 {
            let c = e.mem.u32(a[0] + 4 * i);
            sum = x87_add(sum, x87_mul(x87_m32(c), x87_m32(c)));
        }
        ret_f(f32::from_bits(x87_store32(sum)))
    });
    e.register(0x0040_4010, |_, a| {
        let (x, y) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
        ret_f(if y < x { x } else { y })
    });
    e.register(0x0069_15d0, |e, a| {
        for i in 0..3 {
            e.mem.set_u32(a[0] + 4 * i, e.mem.u32(a[1] + 4 * i));
        }
        e.mem.set_u32(a[0] + 0x18, x87_quiet_bits(a[2]));
        e.mem.set_u32(a[0] + 0x1c, x87_quiet_bits(a[3]));
        e.mem.set_u32(a[0] + 0x20, 0);
        // Distinct from `this` so `009a4c70` proves it returns its `result` parameter (`009a4e25`).
        ret(a[0].wrapping_add(0x24))
    });
}

fn install_custom_map(e: &mut Engine, mutate_table_on_eq: bool) {
    e.mem
        .set_u32(MUTATE_TABLE_SLOT, u32::from(mutate_table_on_eq));
    e.register(VT_HASH, |e, a| {
        let count = e.mem.u32(a[0] + 4).max(1);
        ret(a[1] % count)
    });
    e.register(VT_EQUAL, |e, a| {
        log(e, VT_EQUAL, a[1]);
        log(e, VT_EQUAL + 1, a[2]);
        if e.mem.u32(MUTATE_TABLE_SLOT) != 0 && a[1] == 1 {
            let count = e.mem.u32(a[0] + 4);
            let old_table = e.mem.u32(a[0] + 8);
            let new_table = dirty(e, count * 4);
            for i in 0..count {
                e.mem
                    .set_u32(new_table + 4 * i, e.mem.u32(old_table + 4 * i));
                e.mem.set_u32(old_table + 4 * i, 0);
            }
            e.mem.set_u32(a[0] + 8, new_table);
        }
        ret(u32::from(a[1] == a[2]))
    });
    e.register(VT_SET_VALUE, |e, a| {
        e.mem.set_u32(a[1] + 4, a[2]);
        e.mem.set_u32(a[1] + 8, a[3]);
        Ret::default()
    });
    e.register(VT_CLEAR, |e, a| {
        log(e, VT_CLEAR, a[1]);
        e.mem.set_u32(a[1] + 8, 0);
        Ret::default()
    });
    e.register(VT_NEW_ITEM, |e, _| ret(dirty(e, 12)));
    e.register(VT_DELETE_ITEM, |e, a| {
        log(e, VT_DELETE_ITEM, a[1]);
        Ret::default()
    });
    e.register(0x0085_3130, |e, a| {
        let count = e.mem.u32(a[0] + 4).max(1);
        let table = e.mem.u32(a[0] + 8);
        let mut node = e.mem.u32(table + 4 * (a[1] % count));
        while node != 0 {
            if e.mem.u32(node + 4) == a[1] {
                e.mem.set_u32(a[2], e.mem.u32(node + 8));
                return ret(1);
            }
            node = e.mem.u32(node);
        }
        ret(0)
    });
    e.register(0x0084_4700, |e, a| {
        let count = e.mem.u32(a[0] + 4).max(1);
        let bucket = a[1] % count;
        let table = e.mem.u32(a[0] + 8);
        let mut node = e.mem.u32(table + 4 * bucket);
        while node != 0 {
            if e.mem.u32(node + 4) == a[1] {
                e.mem.set_u32(node + 8, a[2]);
                return Ret::default();
            }
            node = e.mem.u32(node);
        }
        let item = dirty(e, 12);
        e.mem.set_u32(item + 4, a[1]);
        e.mem.set_u32(item + 8, a[2]);
        e.mem.set_u32(item, e.mem.u32(table + 4 * bucket));
        e.mem.set_u32(table + 4 * bucket, item);
        e.mem.set_u32(a[0] + 0xc, e.mem.u32(a[0] + 0xc) + 1);
        Ret::default()
    });
    e.register(0x004b_9ba0, |e, a| {
        let count = e.mem.u32(a[0] + 4);
        let table = e.mem.u32(a[0] + 8);
        for i in 0..count {
            let item = e.mem.u32(table + 4 * i);
            if item != 0 {
                return ret(item);
            }
        }
        ret(0)
    });
    e.register(0x006b_7f20, |e, a| {
        let item = e.mem.u32(a[1]);
        if item == 0 {
            return Ret::default();
        }
        let key = e.mem.u32(item + 4);
        e.mem.set_u32(a[2], key);
        e.mem.set_u32(a[3], e.mem.u32(item + 8));
        let mut next = e.mem.u32(item);
        if next == 0 {
            let count = e.mem.u32(a[0] + 4);
            let table = e.mem.u32(a[0] + 8);
            for b in (key % count + 1)..count {
                let candidate = e.mem.u32(table + 4 * b);
                if candidate != 0 {
                    next = candidate;
                    break;
                }
            }
        }
        e.mem.set_u32(a[1], next);
        Ret::default()
    });
    e.register(0x0043_8af0, |e, a| {
        log(e, 0x0043_8af0, a[0]);
        let count = e.mem.u32(a[0] + 4);
        let table = e.mem.u32(a[0] + 8);
        if table >= 0x1_0000 {
            for b in 0..count {
                e.mem.set_u32(table + 4 * b, 0);
            }
        }
        e.mem.set_u32(a[0] + 0xc, 0);
        Ret::default()
    });
}

fn new_custom_map(e: &mut Engine, buckets: u32, entries: &[(u32, u32)]) -> u32 {
    let map = dirty(e, 0x18);
    let table = e.mem.alloc(buckets * 4);
    let vtable = e.mem.alloc(0x20);
    e.mem.set_u32(vtable + 4, VT_HASH);
    e.mem.set_u32(vtable + 8, VT_EQUAL);
    e.mem.set_u32(vtable + 0xc, VT_SET_VALUE);
    e.mem.set_u32(vtable + 0x10, VT_CLEAR);
    e.mem.set_u32(vtable + 0x14, VT_NEW_ITEM);
    e.mem.set_u32(vtable + 0x18, VT_DELETE_ITEM);
    e.mem.set_u32(map, vtable);
    e.mem.set_u32(map + 4, buckets);
    e.mem.set_u32(map + 8, table);
    e.mem.set_u32(map + 0xc, entries.len() as u32);
    for b in 0..buckets {
        let bucket_nodes: Vec<_> = entries.iter().filter(|(k, _)| k % buckets == b).collect();
        let mut head = 0u32;
        for (k, v) in bucket_nodes.into_iter().rev() {
            let node = dirty(e, 12);
            e.mem.set_u32(node, head);
            e.mem.set_u32(node + 4, *k);
            e.mem.set_u32(node + 8, *v);
            head = node;
        }
        e.mem.set_u32(table + 4 * b, head);
    }
    map
}

fn log_lock<const ADDR: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, ADDR, a[0]);
    Ret::default()
}

fn install_lock_hooks(e: &mut Engine) {
    e.register(0x00aa_5fc0, log_lock::<0x00aa_5fc0>);
    e.register(0x00aa_5ff0, log_lock::<0x00aa_5ff0>);
    e.register(0x00aa_6060, log_lock::<0x00aa_6060>);
    e.register(0x00aa_62c0, log_lock::<0x00aa_62c0>);
    e.register(0x00aa_62e0, log_lock::<0x00aa_62e0>);
}

fn new_ref(
    e: &mut Engine,
    key: u32,
    pos: [f32; 3],
    obj3d: u32,
    flag224: u32,
    proc_ptr: u32,
) -> u32 {
    let reference = dirty(e, 0x100);
    let vt = e.mem.alloc(0x240);
    let pos_at = e.mem.alloc(12);
    put_vec3(e, pos_at, pos);
    e.mem.set_u32(reference, vt);
    e.mem.set_u32(reference + 4, pos_at);
    e.mem.set_u32(reference + 8, obj3d);
    e.mem.set_u32(reference + 0xc, key);
    e.mem.set_u32(reference + 0x10, flag224);
    e.mem.set_u32(reference + 0x68, proc_ptr);
    e.mem.set_u32(vt + 0x1d0, VT_REF_3D);
    e.mem.set_u32(vt + 0x1f4, VT_REF_POSITION);
    e.mem.set_u32(vt + 0x224, VT_REF_FLAG);
    e.register(VT_REF_3D, |e, a| ret(e.mem.u32(a[0] + 8)));
    e.register(VT_REF_POSITION, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register(VT_REF_FLAG, |e, a| ret(e.mem.u32(a[0] + 0x10)));
    reference
}

#[allow(clippy::too_many_arguments)]
fn new_threat(
    e: &mut Engine,
    reference: u32,
    radius: f32,
    start: f32,
    end: f32,
    damage: f32,
    vel: [f32; 3],
    vel_stamp: f32,
) -> u32 {
    let t = dirty(e, 0x30);
    e.mem.set_u32(t, reference);
    e.mem.set_f32(t + 4, radius);
    e.mem.set_f32(t + 8, start);
    e.mem.set_f32(t + 0xc, end);
    e.mem.set_f32(t + 0x10, damage);
    e.mem.set_u32(t + 0x14, 0);
    e.mem.set_u32(t + 0x18, 0);
    e.mem.set_u32(t + 0x1c, 0);
    put_vec3(e, t + 0x20, vel);
    e.mem.set_f32(t + 0x2c, vel_stamp);
    t
}

trait CtmDiff {
    fn ctm(self) -> Diff;
}

impl CtmDiff for Diff {
    fn ctm(self) -> Diff {
        self.family(&AI)
            .family(&leaf::LEAVES)
            .goes_by_address(NATIVES_BY_ADDRESS)
    }
}

#[test]
fn remove_at_custom_vtable_and_real_word_map_dispatch() {
    Diff::new(entry!(0x0040_5430, combat_threat_map::remove_at(Ptr, u32) -> bool))
        .ctm()
        .inputs(&[Input::Of(&[1, 3, 5, 7, 9, 0xffff_fffe]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            base_world(e, c.word(0));
            install_custom_map(e, c.word(1) != 0);
            let map = new_custom_map(e, 2, &[(1, 100), (3, 300), (5, 500)]);
            vec![map, c.word(0)]
        })
        .run()
        .assert_same();

    // Exercise the `WORD_MAP_HASH`, `WORD_MAP_EQUAL`, `NOTHING_2`, and `DELETE_MAP_ITEM` direct
    // fast paths inside `remove_at` against the real `0108e2e8` CombatThreatMap vtable.
    Diff::new(entry!(0x0040_5430, combat_threat_map::remove_at(Ptr, u32) -> bool))
        .family(&AI)
        .family(&leaf::LEAVES)
        .family(&pathing::PATHING)
        .family(&dispatch::DISPATCH)
        .family(&save::SAVE)
        .inputs(&[Input::Of(&[1, 3, 5, 9])])
        .setup(|e, c| {
            e.map(LOG, 0x4000);
            e.register(0x0040_1030, |e, a| {
                log(e, 0x0040_1030, a[0]);
                Ret::default()
            });
            let map = dirty(e, 0x18);
            let table = e.mem.alloc(8);
            e.mem.set_u32(table, 0);
            e.mem.set_u32(table + 4, 0);
            let vt = e.mem.alloc(0x20);
            e.mem.set_u32(vt + 4, 0x006c_6a60);
            e.mem.set_u32(vt + 8, 0x006b_81d0);
            e.mem.set_u32(vt + 0xc, 0x0086_3840);
            e.mem.set_u32(vt + 0x10, 0x0045_34f0);
            e.mem.set_u32(vt + 0x14, 0x0084_4a70);
            e.mem.set_u32(vt + 0x18, 0x0085_3240);
            e.mem.set_u32(map, vt);
            e.mem.set_u32(map + 4, 2);
            e.mem.set_u32(map + 8, table);
            e.mem.set_u32(map + 0xc, 3);
            let n5 = dirty(e, 12);
            e.mem.set_u32(n5, 0);
            e.mem.set_u32(n5 + 4, 5);
            e.mem.set_u32(n5 + 8, 500);
            let n3 = dirty(e, 12);
            e.mem.set_u32(n3, n5);
            e.mem.set_u32(n3 + 4, 3);
            e.mem.set_u32(n3 + 8, 300);
            let n1 = dirty(e, 12);
            e.mem.set_u32(n1, n3);
            e.mem.set_u32(n1 + 4, 1);
            e.mem.set_u32(n1 + 8, 100);
            e.mem.set_u32(table + 4, n1);
            vec![map, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn threat_constructors_and_destructors() {
    Diff::new(entry!(
        0x009a_44e0,
        combat_threat_map::threat_construct(
            Ptr<combat_threat_map::CombatThreat>,
            Ptr,
            f32,
            f32,
            f32,
            f32,
        ) -> Ptr<combat_threat_map::CombatThreat>
    ))
    .ctm()
    .inputs(&[
        Input::Of(&[0, 0x1234]),
        Input::Of(&[0x3f80_0000, 0x7f80_0001, 0x8000_0000]),
        Input::Of(&[0x4000_0000, 0x7fc0_0002]),
        Input::Of(&[0x4040_0000, 0x7f80_0003]),
        Input::Of(&[0x4080_0000, 0xbf80_0000]),
        Input::Of(&[0x7f7f_ffff, 0x7f80_0001]),
    ])
    .setup(|e, c| {
        base_world(e, c.word(0));
        e.mem.set_u32(FLOAT_MAX, c.word(5));
        put_vec3(e, ZERO_VECTOR, [1.25, -2.5, 3.75]);
        let t = dirty(e, 0x30);
        vec![t, c.word(0), c.word(1), c.word(2), c.word(3), c.word(4)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009a_5b90,
        combat_threat_map::threat_default_construct(
            Ptr<combat_threat_map::CombatThreat>,
        )
            -> Ptr<combat_threat_map::CombatThreat>
    ))
    .ctm()
    .inputs(&[Input::Word])
    .setup(|e, c| {
        base_world(e, c.word(0));
        vec![dirty(e, 0x30)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009a_51b0,
        combat_threat_map::threat_scalar_destruct(
            Ptr<combat_threat_map::CombatThreat>,
            u32,
        ) -> Ptr<combat_threat_map::CombatThreat>
    ))
    .ctm()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        base_world(e, c.word(0));
        e.register(VT_DETACH, |e, a| {
            log(e, VT_DETACH, a[0]);
            log(e, VT_DETACH + 1, a[1]);
            Ret::default()
        });
        let parent = dirty(e, 0x100);
        let pvt = e.mem.alloc(0xf0);
        e.mem.set_u32(pvt + 0xe8, VT_DETACH);
        e.mem.set_u32(parent, pvt);
        let geom = dirty(e, 0x20);
        e.mem
            .set_u32(geom + 0x18, if c.word(0) == 2 { parent } else { 0 });
        let t = dirty(e, 0x30);
        e.mem
            .set_u32(t + 0x14, if c.word(0) == 0 { 0 } else { geom });
        vec![t, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn threat_score_branches_and_rounding() {
    Diff::new(entry!(
        0x009a_4710,
        combat_threat_map::threat_score(
            Ptr<combat_threat_map::CombatThreat>,
            Ptr,
            Ptr,
            f32,
            f32,
            f32,
        ) -> f32
    ))
    .ctm()
    .control_words(&ROUNDING_BY_THREAD)
    .float_sweep(32)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
        Input::Of(&[
            0x42c8_0000, // 100.0 (in window — first so every mode hits scoring)
            0xbf80_0000, // -1.0 (negative time skips window)
            0x8000_0000, // -0.0
            0x0000_0000, // 0.0 (boundary)
            0x447a_0000, // 1000.0 (out of window)
            0x7fc0_0000, // QNaN
            0x7f80_0001, // SNaN
        ]),
        Input::F32Swept(0x3f80_0001),
        Input::Of(&[0x3f80_0000, 0x7f80_0002]),
    ])
    .setup(|e, c| {
        base_world(e, c.word(0));
        install_vector_math(e);
        e.register(0x009a_4960, |e, a| {
            log(e, 0x009a_4960, a[1]);
            ret(u32::from(f32::from_bits(a[1]) <= 200.0))
        });
        e.register(0x009a_49b0, |e, a| {
            log(e, 0x009a_49b0, a[2]);
            let bonus = (e.mem.u32(SEED_SLOT) + 1) as f32;
            ret_f(e.mem.f32(a[0] + 0x10) * bonus)
        });
        setting_slot(e, SETTING_SPEED_SCALE, 2.0);
        setting_slot(e, SETTING_FALLOFF_SCALE, 3.0);
        let swept = c.f32(2);
        let (pt, vel, rad, extra) = match c.word(0) {
            0 => ([0.0, 0.0, 0.0], [0.0, 0.0, 0.0], 2.0, 1.0), // inside predicted
            1 => ([2.0, 0.0, 0.0], [0.0, 0.0, 0.0], 2.0, 0.0), // dist == reach^2
            2 => ([10.0, 1.0, 0.0], [10.0, 0.0, 0.0], 2.0, 0.0), // segment interior
            3 => ([3.0, 0.0, 0.0], [10.0, 0.0, 0.0], 2.0, 0.0), // dot == 0 boundary
            4 => ([2.0, 0.0, 0.0], [10.0, 0.0, 0.0], 2.0, 0.0), // dot < 0 (behind)
            5 => ([37.0, 0.0, 0.0], [10.0, 0.0, 0.0], 2.0, 0.0), // dot == seg_len_sq boundary
            6 => ([50.0, 0.0, 0.0], [10.0, 0.0, 0.0], 2.0, 0.0), // dot > seg_len_sq (beyond)
            7 => ([1.0, 1.0 / 2048.0, 0.0], [0.0, 0.0, 0.0], 1.0, f32::EPSILON), // 24b vs 53b
            8 => ([0.0, 0.0, 0.0], [4.0, 0.0, 0.0], 2.0, 0.0), // limit == length (4.0) takes segment path
            _ => ([1.0, 2.0, 3.0], [4.0, 0.0, 0.0], 2.0, swept), // swept extra reach
        };
        let reference = new_ref(e, 7, [0.0, 0.0, 0.0], 0x900, 0, 0);
        let threat = new_threat(e, reference, rad, 10.0, 200.0, 2.5, vel, 100.0);
        let p = e.mem.alloc(12);
        put_vec3(e, p, pt);
        vec![threat, p, 0x55, c.word(1), extra.to_bits(), c.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn threat_linear_velocity_all_paths() {
    Diff::new(entry!(
        0x009a_4a10,
        combat_threat_map::threat_linear_velocity(Ptr<combat_threat_map::CombatThreat>, Ptr) -> Ptr
    ))
    .ctm()
    // `actor_frame::process_char_controller` (`008d8480`) reads `+0x138` in place on the typed side.
    .ignore_calls(&[0x0055_9450])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]),
        Input::Of(&[0, 1]), // process uses char_controller fast-path 0x008d8480 vs vcall
    ])
    .setup(|e, c| {
        base_world(e, c.word(0));
        e.register(0x0043_5e00, |e, _| Ret {
            st0: e.mem.f64(AGE_SLOT),
            ..Ret::default()
        });
        e.register(0x0044_4d00, |e, a| {
            ret(u32::from(e.mem.u32(a[0] + 0x18) != 0 && a[1] == 8))
        });
        e.register(0x0066_ca00, |e, a| {
            let s = e.mem.u32(a[0]);
            put_vec3(e, a[1], [s as f32, 2.0, 3.0]);
            Ret::default()
        });
        e.register(0x004b_5260, |e, a| {
            ret(if a[0] >= 0x1_0000 { e.mem.u32(a[0]) } else { 0 })
        });
        e.register(0x006f_a820, |e, a| ret(e.mem.u32(a[0])));
        e.register(0x0065_3270, |e, a| {
            log(e, 0x0065_3270, a[0]);
            log(e, 0x0065_3271, a[1]);
            ret(e.mem.u32(a[1] + 4))
        });
        e.register(0x0056_0d50, |e, a| {
            put_vec3(e, a[1], [9.0, 8.0, e.mem.u32(a[0]) as f32]);
            Ret::default()
        });
        e.register(VT_PROCESS_CTRL, |e, a| ret(e.mem.u32(a[0] + 0x138)));

        let mode = c.word(0);
        let age_limit = f64::from(0.33f32);
        let age = match mode {
            0 => 0.2,                                     // cache hit (< limit)
            1 => f64::from_bits(age_limit.to_bits() - 1), // 1 ULP below 01026998 (hit)
            2 => age_limit,                               // exact 01026998 (miss)
            3 => f64::from_bits(age_limit.to_bits() + 1), // 1 ULP above 01026998 (miss)
            4 => f64::NAN,                                // NaN age (miss)
            _ => 90.0,                                    // stale cache
        };
        e.mem.set_f64(AGE_SLOT, age);
        let proc_ptr = if mode == 6 || mode == 7 {
            let p = dirty(e, 0x140);
            let pvt = e.mem.alloc(0x290);
            e.mem.set_u32(
                pvt + 0x28c,
                if c.word(1) != 0 {
                    0x008d_8480
                } else {
                    VT_PROCESS_CTRL
                },
            );
            e.mem.set_u32(p, pvt);
            let ctrl = if mode == 6 {
                let ct = dirty(e, 8);
                e.mem.set_u32(ct, 11);
                ct
            } else {
                0
            };
            e.mem.set_u32(p + 0x138, ctrl);
            p
        } else {
            0
        };
        let node = dirty(e, 8);
        let col = dirty(e, 8);
        let body = dirty(e, 8);
        e.mem.set_u32(body, 42);
        // mode 8: cast yields `body`; mode 11: non-null collision whose cast returns null.
        e.mem.set_u32(col + 4, if mode == 8 { body } else { 0 });
        // mode 10: null collision keeps pre-cached body; modes 8/11 pass non-null collision.
        e.mem.set_u32(node, if mode == 10 { 0 } else { col });
        let obj3d = if mode == 5 {
            0
        } else {
            let o = dirty(e, 4);
            e.mem
                .set_u32(o, if matches!(mode, 8..=11) { node } else { 0 });
            o
        };
        let reference = new_ref(
            e,
            1,
            [0.0; 3],
            obj3d,
            u32::from(mode == 6 || mode == 7),
            proc_ptr,
        );
        e.mem.set_u32(reference + 0x18, u32::from(mode == 7));
        let threat = new_threat(e, reference, 2.0, 0.0, 0.0, 1.0, [4.0, 5.0, 6.0], 10.0);
        if mode == 9 {
            e.mem.set_u32(threat + 0x18, obj3d); // unchanged 3D object skips lookup
            e.mem.set_u32(threat + 0x1c, body);
        } else if matches!(mode, 10 | 11) {
            e.mem.set_u32(threat + 0x1c, body); // pre-cached body under changed 3D object
        }
        let out = dirty(e, 12);
        vec![threat, out]
    })
    .run()
    .assert_same();
}

#[test]
fn avoid_node_builders_and_serialization() {
    Diff::new(entry!(
        0x009a_4c70,
        combat_threat_map::threat_avoid_node(
            Ptr<combat_threat_map::CombatThreat>,
            Ptr<engine_typed::pathing::layout::StaticAvoidNode>,
            Ptr,
        )
            -> Ptr<engine_typed::pathing::layout::StaticAvoidNode>
    ))
    .ctm()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        base_world(e, c.word(0));
        install_vector_math(e);
        e.register(0x009a_49b0, |e, a| ret_f(e.mem.f32(a[0] + 0x10) * 1.5));
        let (vel, rad) = match c.word(0) {
            0 => ([1.0, 0.0, 0.0], 2.0),      // reach = 4.0 > length = 1.0 -> point
            1 => ([4.0, 0.0, 0.0], 2.0),      // reach == length -> segment
            2 => ([10.0, 0.0, 0.0], 1.5),     // segment
            _ => ([1.0, 2.0, 0.0], f32::NAN), // NaN falls into segment
        };
        let reference = new_ref(e, 2, [5.0, 6.0, 7.0], 0x900, 0, 0);
        let threat = new_threat(e, reference, rad, 0.0, 0.0, 3.5, vel, 100.0);
        vec![threat, dirty(e, 0x24), 0x88]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009a_4e30,
        combat_threat_map::avoid_node_segment_new(Ptr, Ptr, Ptr, f32, f32) -> Ptr
    ))
    .ctm()
    .inputs(&[
        Input::Of(&[0x3f80_0000, 0x7f80_0001]),
        Input::Of(&[0x4000_0000, 0x7f80_0002]),
    ])
    .setup(|e, c| {
        base_world(e, c.word(0));
        let p1 = e.mem.alloc(12);
        let p2 = e.mem.alloc(12);
        put_vec3(e, p1, [1.0, 2.0, 3.0]);
        put_vec3(e, p2, [4.0, 5.0, 6.0]);
        vec![dirty(e, 0x24), p1, p2, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009a_4e90,
        combat_threat_map::threat_save(Ptr<combat_threat_map::CombatThreat>, Ptr)
    ))
    .ctm()
    .inputs(&[Input::Of(&[1, 2])])
    .setup(|e, c| {
        base_world(e, c.word(0));
        e.register(0x0086_5e50, |e, a| {
            log(e, 0x0086_5e50, a[1]);
            log(e, 0x0086_5e51, e.mem.u32(a[1]));
            Ret::default()
        });
        e.register(0x009a_5f90, |e, a| {
            log(e, 0x009a_5f90, e.mem.u32(a[0]));
            Ret::default()
        });
        let t = new_threat(e, 0, 2.5, 11.0, 22.0, 9.0, [0.0; 3], 0.0);
        vec![t, 0x7777]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009a_4ef0,
        combat_threat_map::threat_load(Ptr<combat_threat_map::CombatThreat>, Ptr)
    ))
    .ctm()
    .inputs(&[Input::Of(&[1, 2])])
    .setup(|e, c| {
        base_world(e, c.word(0));
        e.register(0x0086_4980, |e, a| {
            e.mem.set_f32(a[1], (a[1] & 0xff) as f32);
            Ret::default()
        });
        e.register(0x009a_5ff0, |e, a| {
            e.mem.set_f32(a[0], 77.0);
            Ret::default()
        });
        vec![dirty(e, 0x30), 0x7777]
    })
    .run()
    .assert_same();
}

#[test]
fn resolve_map_lifecycle_and_expiry() {
    Diff::new(entry!(
        0x009a_4f40,
        combat_threat_map::threat_resolve_form(Ptr<combat_threat_map::CombatThreat>, u32)
    ))
    .ctm()
    .inputs(&[Input::Of(&[0, 0x100, 0x200]), Input::Word])
    .setup(|e, c| {
        base_world(e, c.word(0));
        e.register(0x0048_39c0, |_, a| ret(a[0] + 1));
        e.register(0x00ec_43fb, |_, a| {
            ret(if a[0] == 0x101 { 0x4000 } else { 0 })
        });
        let t = dirty(e, 0x30);
        e.mem.set_u32(t, c.word(0));
        vec![t, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009a_4fb0,
        combat_threat_map::map_construct(
            Ptr<combat_threat_map::CombatThreatMap>,
        ) -> Ptr<combat_threat_map::CombatThreatMap>
    ))
    .ctm()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        base_world(e, c.word(0));
        install_lock_hooks(e);
        vec![dirty(e, 0x18)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009a_5020,
        combat_threat_map::map_scalar_destruct(
            Ptr<combat_threat_map::CombatThreatMap>,
            u32,
        ) -> Ptr<combat_threat_map::CombatThreatMap>
    ))
    .ctm()
    .inputs(&[Input::Of(&[0, 2]), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        base_world(e, c.word(0));
        install_custom_map(e, false);
        let t1 = new_threat(e, 0, 1.0, 0.0, 0.0, 0.0, [0.0; 3], 0.0);
        let map = if c.word(0) == 0 {
            new_custom_map(e, 2, &[])
        } else {
            new_custom_map(e, 2, &[(1, t1), (2, 0)])
        };
        vec![map, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009a_5d50,
        combat_threat_map::ni_tmap_scalar_destruct(
            Ptr<combat_threat_map::NiTMap>,
            u32,
        ) -> Ptr<combat_threat_map::NiTMap>
    ))
    .ctm()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        base_world(e, c.word(0));
        install_custom_map(e, false);
        vec![new_custom_map(e, 2, &[]), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009a_5e80,
        combat_threat_map::ni_tmap_base_scalar_destruct(
            Ptr<combat_threat_map::NiTMap>,
            u32,
        ) -> Ptr<combat_threat_map::NiTMap>
    ))
    .ctm()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        base_world(e, c.word(0));
        install_custom_map(e, false);
        vec![new_custom_map(e, 2, &[]), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009a_50b0,
        combat_threat_map::remove_expired(Ptr<combat_threat_map::CombatThreatMap>)
    ))
    .ctm()
    .inputs(&[Input::Of(&[0, 3])])
    .setup(|e, c| {
        base_world(e, c.word(0));
        install_custom_map(e, false);
        install_lock_hooks(e);
        let t1 = new_threat(e, 0, 1.0, 0.0, 99.0, 0.0, [0.0; 3], 0.0);
        let t2 = new_threat(e, 0, 1.0, 0.0, 100.0, 0.0, [0.0; 3], 0.0);
        let t3 = new_threat(e, 0, 1.0, 0.0, f32::NAN, 0.0, [0.0; 3], 0.0);
        let map = if c.word(0) == 0 {
            new_custom_map(e, 2, &[])
        } else {
            new_custom_map(e, 2, &[(1, t1), (2, t2), (3, t3), (4, 0)])
        };
        vec![map]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009a_5170,
        combat_threat_map::threat_is_expired(Ptr<combat_threat_map::CombatThreat>, f32) -> bool
    ))
    .ctm()
    .inputs(&[
        Input::Of(&[0x42c8_0000, 0x7fc0_0000]),
        Input::Of(&[
            0x42c6_0000,
            0x42c8_0000,
            0x42ca_0000,
            0x7fc0_0000,
            0x7f80_0001,
        ]),
    ])
    .setup(|e, c| {
        base_world(e, c.word(0));
        let t = dirty(e, 0x30);
        e.mem.set_u32(t + 0xc, c.word(0));
        vec![t, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009a_51e0,
        combat_threat_map::remove_threat(Ptr<combat_threat_map::CombatThreatMap>, Ptr)
    ))
    .ctm()
    .inputs(&[Input::Of(&[1, 2, 9])])
    .setup(|e, c| {
        base_world(e, c.word(0));
        install_custom_map(e, false);
        install_lock_hooks(e);
        let t = new_threat(e, 0, 1.0, 0.0, 0.0, 0.0, [0.0; 3], 0.0);
        let map = new_custom_map(e, 2, &[(1, t), (2, 0)]);
        let reference = new_ref(e, c.word(0), [0.0; 3], 0, 0, 0);
        vec![map, reference]
    })
    .run()
    .assert_same();
}

#[test]
fn filtering_and_adding_threats() {
    Diff::new(entry!(
        0x009a_52f0,
        combat_threat_map::add_threat_from_ref(Ptr<combat_threat_map::CombatThreatMap>, Ptr)
    ))
    .ctm()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, c| {
        base_world(e, c.word(0));
        install_custom_map(e, false);
        install_lock_hooks(e);
        let flag = e.mem.alloc(4);
        e.mem.set_u8(flag, c.word(1) as u8);
        e.mem.set_u32(SETTING_BOOL_DEBUG, flag - 4);
        let mode = c.word(0);
        if mode == 8 {
            e.mem.set_u32(FLOAT_MAX, 0x7f80_0001);
        }
        e.register(0x0044_4d00, |e, _| {
            ret(u32::from(e.mem.u32(SEED_SLOT) == 1))
        });
        e.register(0x0041_81e0, |_, a| ret(a[0] + 0x10));
        e.register(0x004f_d3c0, |e, a| {
            ret(if e.mem.u32(SEED_SLOT) == 2 {
                0
            } else {
                a[0] + 0x20
            })
        });
        e.register(0x004f_d360, |e, _| {
            ret(u32::from(e.mem.u32(SEED_SLOT) != 3))
        });
        e.register(0x0047_7900, |_, _| ret_f(3.0));
        e.register(0x006a_78f0, |e, _| {
            ret_f(match e.mem.u32(SEED_SLOT) {
                4 => 1.5, // < min_damage 2.0
                5 => 2.0, // == min_damage boundary
                _ => 4.0,
            })
        });
        e.register(0x0064_79a0, |e, a| {
            ret_f(match e.mem.u32(SEED_SLOT) {
                6 => 0.5, // < min_radius 1.0
                7 => 1.0, // == min_radius boundary
                _ => f32::from_bits(a[0]) + 1.0,
            })
        });
        e.register(0x0097_5300, |e, _| {
            ret(u32::from(e.mem.u32(SEED_SLOT) >= 7))
        });
        let dur = match mode {
            7 => f32::MAX,
            8 => 20.0, // end = 21 > cap 10
            9 => -1.0, // end = 0.0 -> rejected
            _ => 5.0,
        };
        let reference = new_ref(e, 11, [0.0; 3], 0, 0, 0);
        e.mem.set_f32(reference + 0xe4, dur);
        vec![new_custom_map(e, 2, &[]), reference]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009a_54a0,
        combat_threat_map::add_threat_from_object(
            Ptr<combat_threat_map::CombatThreatMap>,
            Ptr,
            Ptr,
            f32,
        )
    ))
    .ctm()
    .inputs(&[
        Input::Of(&[1, 2, 5]),
        Input::Of(&[0x40a0_0000, 0x7f80_0001]),
    ])
    .setup(|e, c| {
        base_world(e, c.word(0));
        install_custom_map(e, false);
        install_lock_hooks(e);
        e.mem.set_u8(SETTING_BOOL_DEBUG + 4, 1);
        e.register(0x006a_78f0, |e, _| ret_f(e.mem.u32(SEED_SLOT) as f32));
        e.register(0x0047_7900, |_, _| ret_f(3.0));
        e.register(0x0064_79a0, |_, a| ret_f(f32::from_bits(a[0]) * 2.0));
        let reference = new_ref(e, 11, [0.0; 3], 0, 0, 0);
        let existing = new_threat(e, reference, 1.0, 0.0, 0.0, 1.0, [0.0; 3], 0.0);
        let map = if c.word(0) == 5 {
            new_custom_map(e, 2, &[(11, existing)])
        } else {
            new_custom_map(e, 2, &[])
        };
        vec![map, reference, 0x4444, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn map_queries_and_save_load() {
    Diff::new(entry!(
        0x009a_5670,
        combat_threat_map::total_threat_at(
            Ptr<combat_threat_map::CombatThreatMap>,
            f32,
            f32,
            f32,
            Ptr,
            f32,
            f32,
            f32,
            f32,
        ) -> f32
    ))
    .ctm()
    .control_words(&ROUNDING_BY_THREAD)
    .float_sweep(16)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0xbf80_0000, 0x40a0_0000, 0x7fc0_0000]),
        Input::Of(&[0x4120_0000, 0x4248_0000, 0x7fc0_0000]),
        Input::F32Swept(0x3f80_0000),
    ])
    .setup(|e, c| {
        base_world(e, c.word(0));
        install_custom_map(e, false);
        install_lock_hooks(e);
        install_vector_math(e);
        e.register(0x009a_4960, |_, _| ret(1));
        e.register(0x009a_49b0, |e, a| ret_f(e.mem.f32(a[0] + 0x10)));
        setting_slot(e, SETTING_SPEED_SCALE, 10.0);
        let map = if c.word(0) == 0 {
            new_custom_map(e, 2, &[])
        } else {
            let r1 = new_ref(e, 1, [0.0, 0.0, 0.0], 0, 0, 0);
            let r2 = new_ref(e, 2, [0.0, 0.0, 0.0], 0, 0, 0);
            let r3 = new_ref(e, 3, [0.0, 0.0, 0.0], 0, 0, 0);
            let dmg = if c.word(0) == 1 { 0.4 } else { 0.8 };
            let t1 = new_threat(e, r1, 5.0, 20.0, 200.0, dmg, [0.0; 3], 100.0);
            let t2 = new_threat(e, r2, 5.0, 50.0, 200.0, dmg, [0.0; 3], 100.0);
            let t3 = new_threat(e, r3, 5.0, f32::NAN, 200.0, 0.3, [0.0; 3], 100.0);
            new_custom_map(e, 2, &[(1, t1), (2, t2), (3, t3)])
        };
        vec![
            map,
            1.0f32.to_bits(),
            0.0f32.to_bits(),
            0.0f32.to_bits(),
            0x55,
            c.word(1),
            c.f32(3).to_bits(),
            c.word(2),
            0.0f32.to_bits(),
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009a_57a0,
        combat_threat_map::avoid_nodes(
            Ptr<combat_threat_map::CombatThreatMap>,
            Ptr,
            Ptr,
            f32,
        ) -> Ptr
    ))
    .ctm()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Of(&[0xbf80_0000, 0x4000_0000]),
    ])
    .setup(|e, c| {
        base_world(e, c.word(0));
        install_custom_map(e, false);
        install_lock_hooks(e);
        install_vector_math(e);
        e.register(0x009a_4960, |_, _| ret(1));
        e.register(0x009a_49b0, |e, a| ret_f(e.mem.f32(a[0] + 0x10)));
        e.register(0x008a_7f80, |_, a| ret(a[0] + 4));
        let mode = c.word(0);
        e.register(0x0099_89d0, |e, _| {
            ret(u32::from(e.mem.u32(SEED_SLOT) == 1))
        });
        e.register(0x00aa_13e0, |e, a| {
            log(e, 0x00aa_13e0, a[0]);
            ret(if matches!(e.mem.u32(SEED_SLOT), 4 | 5) {
                0
            } else {
                dirty(e, a[0].max(4))
            })
        });
        e.register(0x006e_3850, |e, a| {
            e.mem.set_u32(a[0] + 4, 0);
            e.mem.set_u32(a[0] + 8, 0);
            ret(a[0])
        });
        e.register(0x0090_5450, |e, a| {
            log(e, 0x0090_5450, a[0]);
            if a[0] != 0 {
                let slot = dirty(e, 0x24);
                for off in (0..0x24u32).step_by(4) {
                    e.mem.set_u32(slot + off, e.mem.u32(a[1] + off));
                }
                e.mem.set_u32(a[0] + 4, slot);
                e.mem.set_u32(a[0] + 8, e.mem.u32(a[0] + 8) + 1);
            }
            Ret::default()
        });
        let map = match mode {
            0 | 1 => new_custom_map(e, 2, &[]),
            2 | 5 => {
                // Both below min 0.5 -> fallback picks stronger `t2` (mode 5 fails alloc).
                let r1 = new_ref(e, 1, [0.0; 3], 0, 0, 0);
                let r2 = new_ref(e, 2, [0.0; 3], 0, 0, 0);
                let t1 = new_threat(e, r1, 2.0, 0.0, 200.0, 0.2, [0.0; 3], 100.0);
                let t2 = new_threat(e, r2, 2.0, 0.0, 200.0, 0.4, [0.0; 3], 100.0);
                new_custom_map(e, 2, &[(1, t1), (2, t2)])
            }
            _ => {
                // Two distinct threats strictly above floor 0.5 reuse one array (mode 4 fails alloc).
                let r1 = new_ref(e, 1, [0.0; 3], 0, 0, 0);
                let r2 = new_ref(e, 2, [0.0; 3], 0, 0, 0);
                let t1 = new_threat(e, r1, 2.0, 0.0, 200.0, 0.7, [0.0; 3], 100.0);
                let t2 = new_threat(e, r2, 2.0, 0.0, 200.0, 0.9, [0.0; 3], 100.0);
                new_custom_map(e, 2, &[(1, t1), (2, t2)])
            }
        };
        let p = e.mem.alloc(12);
        put_vec3(e, p, [1.0, 0.0, 0.0]);
        vec![map, p, 0x55, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009a_59e0,
        combat_threat_map::save_game(Ptr<combat_threat_map::CombatThreatMap>, Ptr)
    ))
    .ctm()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        base_world(e, c.word(0));
        install_custom_map(e, false);
        e.register(0x0086_5f20, |_, _| ret(0x77));
        e.register(0x0086_5db0, |e, a| {
            log(e, 0x0086_5db0, a[1]);
            Ret::default()
        });
        e.register(0x0086_5ff0, |e, a| {
            log(e, 0x0086_5ff0, a[1]);
            log(e, 0x0086_5ff1, a[2]);
            Ret::default()
        });
        e.register(0x0086_5e50, |e, a| {
            log(e, 0x0086_5e50, e.mem.u32(a[1]));
            Ret::default()
        });
        e.register(0x009a_5f90, |e, a| {
            log(e, 0x009a_5f90, e.mem.u32(a[0]));
            Ret::default()
        });
        let map = if c.word(0) == 0 {
            new_custom_map(e, 2, &[])
        } else {
            let t1 = new_threat(e, 0, 1.0, 2.0, 3.0, 4.0, [0.0; 3], 0.0);
            let t3 = new_threat(e, 0, 5.0, 6.0, 7.0, 8.0, [0.0; 3], 0.0);
            new_custom_map(e, 2, &[(10, t1), (20, 0), (30, t3)])
        };
        vec![map, 0x7777]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009a_5a70,
        combat_threat_map::load_game(Ptr<combat_threat_map::CombatThreatMap>, Ptr)
    ))
    .ctm()
    .inputs(&[Input::Of(&[0, 2, 3])])
    .setup(|e, c| {
        base_world(e, c.word(0));
        install_custom_map(e, false);
        e.mem.set_u32(CALL_SEQ_SLOT, 0);
        e.register(0x0086_4a60, |e, _| {
            ret(if e.mem.u32(SEED_SLOT) == 0 { 0 } else { 2 })
        });
        e.register(0x0086_48e0, |e, a| {
            let seq = e.mem.u32(CALL_SEQ_SLOT);
            e.mem.set_u32(CALL_SEQ_SLOT, seq + 1);
            e.mem.set_u32(FORM_ID_SLOT, a[1]);
            let id = if e.mem.u32(SEED_SLOT) == 3 {
                if seq == 0 {
                    0x100
                } else {
                    0x200
                }
            } else if seq == 0 {
                0x100
            } else {
                0
            };
            e.mem.set_u32(a[1], id);
            Ret::default()
        });
        e.register(0x0053_7e90, |e, a| {
            if a[0] >= 0x1_0000 {
                e.mem.set_u32(a[0], a[1]);
            }
            Ret::default()
        });
        e.register(0x0086_4980, |e, a| {
            e.mem.set_f32(a[1], 3.0);
            Ret::default()
        });
        e.register(0x009a_5ff0, |e, a| {
            e.mem.set_f32(a[0], 4.0);
            // Mode 3 mutates `&form_id` during `threat_load` to verify `id` is reloaded (`009a5b2a`).
            if e.mem.u32(SEED_SLOT) == 3 {
                let slot = e.mem.u32(FORM_ID_SLOT);
                let new_id = if e.mem.u32(CALL_SEQ_SLOT) == 1 {
                    0x101
                } else {
                    0
                };
                e.mem.set_u32(slot, new_id);
            }
            Ret::default()
        });
        vec![new_custom_map(e, 2, &[]), 0x7777]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009a_5c40,
        combat_threat_map::init_load_game(Ptr<combat_threat_map::CombatThreatMap>, u32)
    ))
    .ctm()
    .inputs(&[Input::Word])
    .setup(|e, c| {
        base_world(e, c.word(0));
        install_custom_map(e, false);
        e.register(0x0048_39c0, |_, a| ret(a[0]));
        e.register(0x00ec_43fb, |_, a| {
            ret(if a[0] == 0x100 { 0x4000 } else { 0 })
        });
        let t1 = new_threat(e, 0x100, 1.0, 0.0, 0.0, 0.0, [0.0; 3], 0.0);
        let t2 = new_threat(e, 0x200, 1.0, 0.0, 0.0, 0.0, [0.0; 3], 0.0);
        let map = new_custom_map(e, 2, &[(1, t1), (2, 0), (3, t2)]);
        vec![map, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009a_5cd0,
        combat_threat_map::set_all_debug(Ptr<combat_threat_map::CombatThreatMap>, u32)
    ))
    .ctm()
    .inputs(&[Input::Of(&[0, 1, 7])])
    .setup(|e, c| {
        base_world(e, c.word(0));
        install_custom_map(e, false);
        let t1 = new_threat(e, 0, 1.0, 0.0, 0.0, 0.0, [0.0; 3], 0.0);
        let t3 = new_threat(e, 0, 2.0, 0.0, 0.0, 0.0, [0.0; 3], 0.0);
        vec![new_custom_map(e, 2, &[(1, t1), (2, 0), (3, t3)]), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn non_empty_loop_counts_and_direct_entrypoints() {
    // Also exercise direct entrypoints for map ctor/dtor layers, threat_destruct,
    // reference_duration, threat_start_time, add_threat, and map clear.
    Diff::new(entry!(
        0x009a_5050,
        combat_threat_map::map_destruct(Ptr<combat_threat_map::CombatThreatMap>)
    ))
    .ctm()
    .setup(|e, _| {
        base_world(e, 1);
        install_custom_map(e, false);
        let t = new_threat(e, 0, 1.0, 0.0, 0.0, 0.0, [0.0; 3], 0.0);
        vec![new_custom_map(e, 2, &[(1, t), (2, 0)])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009a_5270,
        combat_threat_map::clear_threats(Ptr<combat_threat_map::CombatThreatMap>)
    ))
    .ctm()
    .setup(|e, _| {
        base_world(e, 1);
        install_custom_map(e, false);
        let t1 = new_threat(e, 0, 1.0, 0.0, 0.0, 0.0, [0.0; 3], 0.0);
        let t2 = new_threat(e, 0, 2.0, 0.0, 0.0, 0.0, [0.0; 3], 0.0);
        vec![new_custom_map(e, 2, &[(1, t1), (2, t2)])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009a_45e0,
        combat_threat_map::threat_destruct(Ptr<combat_threat_map::CombatThreat>)
    ))
    .ctm()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        base_world(e, c.word(0));
        let t = new_threat(e, 0, 1.0, 0.0, 0.0, 0.0, [0.0; 3], 0.0);
        let geom = dirty(e, 0x20);
        e.mem.set_u32(geom + 0x18, 0);
        e.mem
            .set_u32(t + 0x14, if c.word(0) == 0 { 0 } else { geom });
        vec![t]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009a_5530,
        combat_threat_map::add_threat(
            Ptr<combat_threat_map::CombatThreatMap>,
            Ptr,
            f32,
            f32,
            f32,
            f32,
        )
    ))
    .ctm()
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        base_world(e, c.word(0));
        install_custom_map(e, false);
        install_lock_hooks(e);
        e.mem.set_u8(SETTING_BOOL_DEBUG + 4, 1);
        let reference = new_ref(e, 9, [0.0; 3], 0, 0, 0);
        let map = new_custom_map(e, 2, &[]);
        vec![
            map,
            reference,
            2.5f32.to_bits(),
            0.0f32.to_bits(),
            10.0f32.to_bits(),
            4.0f32.to_bits(),
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x009a_5480, combat_threat_map::reference_duration(Ptr) -> f32))
        .ctm()
        .inputs(&[Input::Of(&[0x3f80_0000, 0x7f80_0001, 0x8000_0000])])
        .setup(|e, c| {
            let p = dirty(e, 0xf0);
            e.mem.set_u32(p + 0xe4, c.word(0));
            vec![p]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x009a_5780,
        combat_threat_map::threat_start_time(Ptr<combat_threat_map::CombatThreat>, Ptr) -> Ptr
    ))
    .ctm()
    .inputs(&[Input::Of(&[0x1234_5678, 0x7f80_0001])])
    .setup(|e, c| {
        let t = dirty(e, 0x30);
        e.mem.set_u32(t + 8, c.word(0));
        vec![t, dirty(e, 4)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009a_5d20,
        combat_threat_map::ni_tmap_construct(
            Ptr<combat_threat_map::NiTMap>,
            u32,
        ) -> Ptr<combat_threat_map::NiTMap>
    ))
    .ctm()
    .inputs(&[Input::Of(&[0, 1, 0x25])])
    .setup(|e, c| {
        base_world(e, c.word(0));
        vec![dirty(e, 0x10), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009a_5d80,
        combat_threat_map::ni_tmap_base_construct(
            Ptr<combat_threat_map::NiTMap>,
            u32,
        ) -> Ptr<combat_threat_map::NiTMap>
    ))
    .ctm()
    .inputs(&[Input::Of(&[0, 1, 5])])
    .setup(|e, c| {
        base_world(e, c.word(0));
        vec![dirty(e, 0x10), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009a_5df0,
        combat_threat_map::ni_tmap_destruct(Ptr<combat_threat_map::NiTMap>)
    ))
    .ctm()
    .setup(|e, _| {
        base_world(e, 1);
        install_custom_map(e, false);
        vec![new_custom_map(e, 2, &[])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x009a_5e50,
        combat_threat_map::ni_tmap_base_destruct(Ptr<combat_threat_map::NiTMap>)
    ))
    .ctm()
    .setup(|e, _| {
        base_world(e, 1);
        install_custom_map(e, false);
        vec![new_custom_map(e, 2, &[])]
    })
    .run()
    .assert_same();

    // Verify early break on `total > 1.0` skips remaining entries and `map_construct` sets the
    // expected vtables.
    let mut e = Engine::new();
    base_world(&mut e, 1);
    install_custom_map(&mut e, false);
    install_lock_hooks(&mut e);
    install_vector_math(&mut e);
    e.register(0x009a_4960, |_, _| ret(1));
    e.register(0x009a_49b0, |e, a| ret_f(e.mem.f32(a[0] + 0x10)));
    setting_slot(&mut e, SETTING_SPEED_SCALE, 10.0);
    let r1 = new_ref(&mut e, 1, [0.0; 3], 0, 0, 0);
    let r2 = new_ref(&mut e, 2, [0.0; 3], 0, 0, 0);
    let r3 = new_ref(&mut e, 3, [0.0; 3], 0, 0, 0);
    let t1 = new_threat(&mut e, r1, 5.0, 20.0, 200.0, 0.7, [0.0; 3], 100.0);
    let t2 = new_threat(&mut e, r2, 5.0, 30.0, 200.0, 0.7, [0.0; 3], 100.0);
    let t3 = new_threat(&mut e, r3, 5.0, 40.0, 200.0, 0.7, [0.0; 3], 100.0);
    let map = new_custom_map(&mut e, 2, &[(1, t1), (2, t2), (3, t3)]);
    let pt = e.mem.alloc(12);
    put_vec3(&mut e, pt, [1.0, 0.0, 0.0]);
    let mut logs = Vec::new();
    e.call_log = Some(vec![]);
    let total = e
        .call(
            0x009a_5670,
            &args![map, 1.0f32, 0.0f32, 0.0f32, 0x55u32, 1.0f32, 1.0f32, 0.0f32, 0.0f32],
        )
        .f32();
    assert_eq!(total, 1.0);
    logs.extend(e.call_log.take().unwrap());
    assert_eq!(logs.iter().filter(|(a, _)| *a == 0x009a_49b0).count(), 2);

    let constructed = dirty(&mut e, 0x18);
    e.call(0x009a_4fb0, &args![constructed]);
    assert_eq!(e.mem.u32(constructed), VTABLE_COMBAT_THREAT_MAP);
    e.call(0x009a_5050, &args![constructed]);
    assert_eq!(e.mem.u32(constructed), VTABLE_NI_TMAP_BASE);
    assert_eq!(vec3(&e, ZERO_VECTOR), [0, 0, 0]);
}
