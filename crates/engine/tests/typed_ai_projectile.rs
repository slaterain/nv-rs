//! The differential test of the AI family's `Projectile` unit (`engine_typed::ai::projectile`)
//! against its translation in `engine-fallout-ai`: every function registered for `ai-058`, from
//! `009bb970` to `009c6440`.
//!
//! The world: a projectile (with a vtable whose slots are stand-ins), an actor, and stand-ins for
//! every callee the translation names, logging their words. Stubs answer 0 (or the memory they read)
//! unless a test gives them another answer; loops that walk a list end on their empty list, and the
//! ones that pop are only reached with an empty one.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::ai::projectile::{self, ImpactData, Projectile};

/// Fake addresses every vtable slot of a test object points at (`SLOT_BASE + slot`), each a
/// double returning 0.
const SLOT_BASE: u32 = 0x7F00_0000;
/// A double returning 1 (`IsActor` and other `bool` slots).
const RETURNS_TRUE: u32 = 0x7E00_0000;
/// The player singleton and the address of its `Projectile`-reachable field.
const PLAYER: u32 = 0x011d_ea3c;
const ALLOCATE: u32 = 0x0040_1000;
const TEST_FLAGS: u32 = 0x0044_4d00;
const SETTING_VALUE: u32 = 0x0040_3e20;
const BOOL_SETTING_VALUE: u32 = 0x0040_8d60;
const GET_WEAPON: u32 = 0x0047_6c90;
const GET_BASE_OBJECT: u32 = 0x0041_81e0;
const GET_SHOOTER: u32 = 0x0087_4480;
const GET_DESIRED_TARGET: u32 = 0x009b_4440;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// Whether `address` is registered by the family the tests name (its members may not be
/// doubled). The AI family is not named, so this unit's functions may be.
fn native(address: u32) -> bool {
    (leaf::LEAVES.funcs)().iter().any(|(a, _)| *a == address)
}

/// The exe's data the functions read: the whole data range is mapped.
fn map_data(e: &mut Engine) {
    for page in (0x0100_0000..0x0120_0000).step_by(0x1000) {
        e.map(page, 0x1000);
    }
}

/// The stand-ins and the objects of every test's engine.
fn world(e: &mut Engine) {
    map_data(e);
    for &address in CALLEES {
        // Not the batch's own functions: in its test each is the function under test, which the
        // harness puts in place itself.
        if !native(address) && !BATCH.contains(&address) {
            e.register(address, |_, _| Ret::default());
        }
    }
    for slot in (0..0x800).step_by(4) {
        e.register(SLOT_BASE + slot, |_, _| Ret::default());
    }
    e.register(RETURNS_TRUE, |_, _| 1u32.into_ret());
    e.register(ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(SETTING_VALUE, |e, a| {
        // The setting's value, at +4 of the setting object.
        let _ = e;
        (a[0] + 4).into_ret()
    });
    e.register(BOOL_SETTING_VALUE, |_, a| (a[0] + 4).into_ret());
    e.register(0x0043_d4d0, |_, a| (a[0] + 4).into_ret());
    e.register(TEST_FLAGS, |e, a| {
        (e.mem.u32(a[0] + 0xC8) & a[1] != 0).into_ret()
    });
    e.register(GET_WEAPON, |e, a| e.mem.u32(a[0] + 0xF8).into_ret());
    e.register(GET_SHOOTER, |e, a| e.mem.u32(a[0] + 0xFC).into_ret());
    e.register(GET_DESIRED_TARGET, |e, a| {
        e.mem.u32(a[0] + 0x100).into_ret()
    });
    // A player object at the singleton, so a virtual call on it lands in a vtable.
    let player = object(e, 0x100);
    let position = point_object(e, [4.0, 5.0, 6.0]);
    answer(e, player, 0x1f4, position);
    let root = object(e, 0x40);
    answer(e, player, 0x1d0, root);
    e.mem.set_u32(PLAYER, player);
}

fn vtable(e: &mut Engine) -> u32 {
    let table = e.mem.alloc(0x800);
    for slot in (0..0x800).step_by(4) {
        e.mem.set_u32(table + slot, SLOT_BASE + slot);
    }
    table
}

fn object(e: &mut Engine, size: u32) -> u32 {
    let table = vtable(e);
    let object = e.mem.alloc(size.max(4));
    e.mem.set_u32(object, table);
    object
}

fn projectile(e: &mut Engine) -> Ptr<Projectile> {
    let this = object(e, 0x160);
    // The 3D and the position many functions read through the vtable.
    let position = point_object(e, [1.0, 2.0, 3.0]);
    answer(e, this, 0x1f4, position);
    let root = object(e, 0x40);
    answer(e, this, 0x1d0, root);
    let child = object(e, 0x10);
    answer(e, root, 0xC, child);
    Ptr::new(this)
}

fn actor(e: &mut Engine) -> u32 {
    let actor = object(e, 0x200);
    set_slot(e, actor, 0x100, RETURNS_TRUE);
    // The embedded `Actor`/`MobileObject` vtables the actor value code calls through.
    let table = e.mem.u32(actor);
    for at in [0x88, 0x94, 0xA4] {
        e.mem.set_u32(actor + at, table);
    }
    actor
}

fn set_slot(e: &mut Engine, object: u32, slot: u32, target: u32) {
    let table = e.mem.u32(object);
    e.mem.set_u32(table + slot, target);
}

/// The stub address of a slot answer: from the object and the slot, so both engines of a case
/// register the same one (a collision only means the later answer wins, the same on both).
fn answer_address(base: u32, object: u32, slot: u32) -> u32 {
    let mixed = object.wrapping_mul(0x9E37_79B9) ^ slot;
    base | ((mixed & 0x0003_FFFF) << 2)
}

/// Makes the virtual slot `slot` of `object` answer `value`.
fn answer(e: &mut Engine, object: u32, slot: u32, value: u32) {
    let address = answer_address(0x7A00_0000, object, slot);
    e.register_double(address, move |_, _| value.into_ret());
    set_slot(e, object, slot, address);
}

/// A 0xC-byte point holding `point`, for a slot that answers a position.
fn point_object(e: &mut Engine, point: [f32; 3]) -> u32 {
    let address = e.mem.alloc(0xC);
    for (i, value) in point.iter().enumerate() {
        e.mem.set_f32(address + 4 * i as u32, *value);
    }
    address
}

fn stub(e: &mut Engine, address: u32, value: u32) {
    if native(address) {
        return;
    }
    e.register_double(address, move |_, _| value.into_ret());
}

fn stub_float(e: &mut Engine, address: u32, value: f64) {
    if native(address) {
        return;
    }
    e.register_double(address, move |_, _| Ret {
        st0: value,
        ..Ret::default()
    });
}

fn sequence(e: &mut Engine, address: u32, values: Vec<u32>) {
    if native(address) {
        return;
    }
    let mut index = 0;
    e.register_double(address, move |_, _| {
        let value = values[index.min(values.len() - 1)];
        index += 1;
        value.into_ret()
    });
}

fn set_point(e: &mut Engine, address: u32, point: [f32; 3]) {
    for (i, value) in point.iter().enumerate() {
        e.mem.set_f32(address + 4 * i as u32, *value);
    }
}

/// The common part of every test here: the AI family (this unit) and the leaf family (the helpers
/// it calls through `typed_call!`).
trait Common {
    fn common(self) -> Diff;
}

/// The batch's own addresses: their `typed_call!`s go by address here, each run direct by its
/// own test (the AI family is not named, so another family's native body in this test's call tree
/// can't drag in a family this file doesn't name).
const BATCH: &[u32] = &[
    0x009b_b970,
    0x009b_ba90,
    0x009b_bb40,
    0x009b_bc40,
    0x009b_bc70,
    0x009b_bef0,
    0x009b_c470,
    0x009b_c870,
    0x009b_c890,
    0x009b_c8c0,
    0x009b_c8f0,
    0x009b_ca60,
    0x009b_d540,
    0x009b_d560,
    0x009b_d580,
    0x009b_d5a0,
    0x009b_d5c0,
    0x009b_d760,
    0x009b_d780,
    0x009b_d830,
    0x009b_d860,
    0x009b_da10,
    0x009b_df60,
    0x009b_df80,
    0x009b_dff0,
    0x009b_e0a0,
    0x009b_eae0,
    0x009b_eb00,
    0x009b_ec10,
    0x009b_ec50,
    0x009b_ec90,
    0x009b_ecc0,
    0x009b_f190,
    0x009b_f300,
    0x009b_f370,
    0x009b_f470,
    0x009b_f5a0,
    0x009b_ffb0,
    0x009c_0050,
    0x009c_0070,
    0x009c_0090,
    0x009c_03f0,
    0x009c_0d80,
    0x009c_19e0,
    0x009c_1a00,
    0x009c_1a20,
    0x009c_1a50,
    0x009c_1a70,
    0x009c_1aa0,
    0x009c_1b00,
    0x009c_1b70,
    0x009c_20e0,
    0x009c_2c80,
    0x009c_2e60,
    0x009c_2e80,
    0x009c_2ff0,
    0x009c_30d0,
    0x009c_3190,
    0x009c_3930,
    0x009c_39e0,
    0x009c_3d90,
    0x009c_3e10,
    0x009c_3e60,
    0x009c_3ee0,
    0x009c_3f50,
    0x009c_3f90,
    0x009c_40c0,
    0x009c_43e0,
    0x009c_45d0,
    0x009c_47d0,
    0x009c_4920,
    0x009c_4a40,
    0x009c_4b60,
    0x009c_4c80,
    0x009c_4da0,
    0x009c_4e60,
    0x009c_4ec0,
    0x009c_4f90,
    0x009c_4ff0,
    0x009c_52f0,
    0x009c_5740,
    0x009c_5870,
    0x009c_58e0,
    0x009c_5af0,
    0x009c_5ba0,
    0x009c_5ee0,
    0x009c_5f30,
    0x009c_6030,
    0x009c_6160,
    0x009c_6330,
    0x009c_6440,
];

impl Common for Diff {
    fn common(self) -> Diff {
        self.family(&leaf::LEAVES).goes_by_address(BATCH)
    }
}

const CALLEES: &[u32] = &[
    0x0040_1030,
    0x0040_1170,
    0x0040_3e20,
    0x0040_4010,
    0x0040_6cc0,
    0x0040_7860,
    0x0040_8840,
    0x0040_8d60,
    0x0040_8da0,
    0x0040_ebd0,
    0x0040_fba0,
    0x0040_fbe0,
    0x0040_fbf0,
    0x0041_3f40,
    0x0041_4430,
    0x0041_6870,
    0x0041_81e0,
    0x0041_8900,
    0x0041_a250,
    0x0042_0ba0,
    0x0042_26e0,
    0x0042_5fd0,
    0x0042_ce10,
    0x0042_f730,
    0x0042_f760,
    0x0042_f780,
    0x0043_0830,
    0x0043_6aa0,
    0x0043_7b90,
    0x0043_7c10,
    0x0043_90c0,
    0x0043_9180,
    0x0043_9e90,
    0x0043_9ef0,
    0x0043_9f50,
    0x0043_b1b0,
    0x0043_b300,
    0x0043_b4a0,
    0x0043_b4d0,
    0x0043_b4f0,
    0x0043_b540,
    0x0043_d410,
    0x0043_d4d0,
    0x0043_f8d0,
    0x0043_fa80,
    0x0043_fcd0,
    0x0044_0460,
    0x0044_0490,
    0x0044_1110,
    0x0044_4d00,
    0x0044_5750,
    0x0044_59e0,
    0x0044_6390,
    0x0044_ddc0,
    0x0044_edb0,
    0x0045_0b80,
    0x0045_18e0,
    0x0045_19d0,
    0x0045_3470,
    0x0045_3700,
    0x0045_37b0,
    0x0045_3a70,
    0x0045_43c0,
    0x0045_6610,
    0x0045_7880,
    0x0045_7910,
    0x0045_7990,
    0x0045_85f0,
    0x0045_8620,
    0x0045_86d0,
    0x0045_87f0,
    0x0045_8820,
    0x0045_8e20,
    0x0045_bb20,
    0x0045_bb80,
    0x0045_cd60,
    0x0045_cd80,
    0x0045_cec0,
    0x0046_0140,
    0x0046_10f0,
    0x0046_1130,
    0x0046_9860,
    0x0046_ffb0,
    0x0047_4a80,
    0x0047_4cb0,
    0x0047_53d0,
    0x0047_6a80,
    0x0047_6ab0,
    0x0047_6b70,
    0x0047_6c70,
    0x0047_6c90,
    0x0047_7ba0,
    0x0048_3710,
    0x0048_39c0,
    0x0048_46a0,
    0x0048_4ab0,
    0x0048_73d0,
    0x0048_7f50,
    0x0048_cee0,
    0x0048_ebc0,
    0x0049_3bb0,
    0x0049_41c0,
    0x004a_0bd0,
    0x004a_0c10,
    0x004a_0c90,
    0x004a_1060,
    0x004a_1a10,
    0x004a_3760,
    0x004a_37b0,
    0x004a_3970,
    0x004a_39f0,
    0x004a_3a20,
    0x004a_3a40,
    0x004a_3a70,
    0x004a_3bc0,
    0x004a_3c20,
    0x004a_3d20,
    0x004a_3da0,
    0x004a_3e00,
    0x004a_3f10,
    0x004a_3f70,
    0x004a_3fb0,
    0x004a_3fe0,
    0x004a_40a0,
    0x004a_40c0,
    0x004a_40e0,
    0x004a_4100,
    0x004a_4140,
    0x004a_4180,
    0x004a_41c0,
    0x004a_41e0,
    0x004a_4220,
    0x004a_4240,
    0x004a_46b0,
    0x004a_7290,
    0x004a_8b00,
    0x004a_ae30,
    0x004a_d010,
    0x004a_e750,
    0x004b_29b0,
    0x004b_3890,
    0x004b_4500,
    0x004b_4d50,
    0x004b_5260,
    0x004b_54c0,
    0x004b_5820,
    0x004b_5950,
    0x004b_5980,
    0x004b_59d0,
    0x004b_59f0,
    0x004b_5a80,
    0x004b_6190,
    0x004b_61d0,
    0x004b_6ae0,
    0x004b_6b60,
    0x004b_6c20,
    0x004b_ae00,
    0x004b_cdb0,
    0x004b_cf60,
    0x004b_da70,
    0x004b_df00,
    0x004b_ed60,
    0x004b_ef60,
    0x004c_0bf0,
    0x004d_1360,
    0x004d_5c60,
    0x004e_8510,
    0x004f_b810,
    0x004f_d360,
    0x004f_d380,
    0x004f_d3c0,
    0x004f_d3e0,
    0x004f_d400,
    0x004f_d420,
    0x004f_d4f0,
    0x0050_0a20,
    0x0050_8070,
    0x0050_8100,
    0x0050_dd20,
    0x0051_1840,
    0x0051_7630,
    0x0052_2ba0,
    0x0052_4ac0,
    0x0052_4c90,
    0x0052_5420,
    0x0052_5430,
    0x0052_5b20,
    0x0054_1c80,
    0x0054_1cb0,
    0x0054_71e0,
    0x0054_8230,
    0x0055_32a0,
    0x0055_3300,
    0x0055_3b90,
    0x0055_9450,
    0x0055_af90,
    0x0055_d520,
    0x0056_09f0,
    0x0056_1800,
    0x0056_20e0,
    0x0056_4db0,
    0x0056_7400,
    0x0056_7790,
    0x0056_7ad0,
    0x0056_ded0,
    0x0056_e950,
    0x0056_f930,
    0x0057_02e0,
    0x0057_26e0,
    0x0057_4400,
    0x0057_5690,
    0x0057_5770,
    0x0057_57a0,
    0x0057_57d0,
    0x0057_5830,
    0x0057_6d30,
    0x0057_8060,
    0x0057_8170,
    0x0057_84b0,
    0x0057_b1d0,
    0x0058_6130,
    0x0058_db10,
    0x0058_e790,
    0x0059_ce80,
    0x005a_c750,
    0x005a_e3d0,
    0x005b_5e40,
    0x005b_e5c0,
    0x005d_43c0,
    0x005d_be10,
    0x005d_be60,
    0x005d_bf20,
    0x005d_e080,
    0x005d_e0a0,
    0x005e_58f0,
    0x005f_36f0,
    0x005f_a310,
    0x0061_a2d0,
    0x0062_05a0,
    0x0062_0b80,
    0x0062_1ad0,
    0x0062_2a70,
    0x0062_3090,
    0x0062_31a0,
    0x0062_33c0,
    0x0062_4070,
    0x0062_40b0,
    0x0062_6660,
    0x0062_7920,
    0x0062_86d0,
    0x0062_aea0,
    0x0062_b520,
    0x0062_b8d0,
    0x0062_d350,
    0x0062_d4b0,
    0x0062_e150,
    0x0063_0b40,
    0x0063_1100,
    0x0063_2c30,
    0x0063_2c60,
    0x0063_2ca0,
    0x0063_2ce0,
    0x0063_3c90,
    0x0063_f7b0,
    0x0064_4790,
    0x0064_4930,
    0x0064_5c20,
    0x0066_3b60,
    0x0066_b0d0,
    0x0066_e010,
    0x0066_e330,
    0x0066_ef20,
    0x0067_33e0,
    0x0068_15c0,
    0x0068_38b0,
    0x0068_90b0,
    0x0068_a7d0,
    0x0068_a810,
    0x0068_a830,
    0x0069_6c30,
    0x006a_78f0,
    0x006a_9540,
    0x006a_b360,
    0x006c_a4e0,
    0x006d_2c20,
    0x006f_a820,
    0x0070_c3b0,
    0x0070_c440,
    0x0070_ec90,
    0x0071_6440,
    0x0071_7e50,
    0x0072_6070,
    0x007a_f430,
    0x007f_68a0,
    0x007f_6a20,
    0x0080_0190,
    0x0080_fb00,
    0x0081_0510,
    0x0081_0530,
    0x0081_0550,
    0x0081_0570,
    0x0081_0590,
    0x0081_05c0,
    0x0081_05e0,
    0x0081_0610,
    0x0081_0640,
    0x0081_0660,
    0x0081_26e0,
    0x0081_2870,
    0x0081_f1e0,
    0x0082_1640,
    0x0082_56d0,
    0x0082_5c00,
    0x0082_ee10,
    0x0084_5cc0,
    0x0084_d030,
    0x0084_e3a0,
    0x0085_7230,
    0x0086_48a0,
    0x0086_48e0,
    0x0086_4980,
    0x0086_4a20,
    0x0086_4a60,
    0x0086_5df0,
    0x0086_5e50,
    0x0086_5ee0,
    0x0086_5f20,
    0x0086_5ff0,
    0x0087_4480,
    0x0087_b760,
    0x0087_f390,
    0x0088_5bd0,
    0x0088_5d70,
    0x0088_8960,
    0x0088_b0a0,
    0x0089_9cb0,
    0x0089_a760,
    0x0089_d640,
    0x0089_d900,
    0x008a_8870,
    0x008a_88b0,
    0x008a_c890,
    0x008a_ce90,
    0x008a_ff10,
    0x008b_3d70,
    0x008b_3ef0,
    0x008b_8290,
    0x008b_87a0,
    0x008b_bc10,
    0x008b_c700,
    0x008c_1c30,
    0x008c_1c60,
    0x008c_71b0,
    0x008c_7aa0,
    0x008c_dd90,
    0x008d_6f30,
    0x008d_7510,
    0x008d_8520,
    0x008d_8b80,
    0x0090_5330,
    0x0092_eb50,
    0x0092_ec40,
    0x0092_ed60,
    0x0092_f260,
    0x0093_06d0,
    0x0093_1d70,
    0x0093_1d90,
    0x0093_1ed0,
    0x0093_2880,
    0x0093_2a00,
    0x0093_2b70,
    0x0093_2d60,
    0x0093_2f60,
    0x0095_0bb0,
    0x0096_11e0,
    0x0096_3eb0,
    0x0096_5620,
    0x0096_6980,
    0x0096_69c0,
    0x0096_6a00,
    0x0096_8670,
    0x0096_8f90,
    0x0096_a2d0,
    0x0096_d450,
    0x0096_d470,
    0x0097_5300,
    0x0097_7770,
    0x0097_9070,
    0x0097_9260,
    0x0097_95c0,
    0x0097_f720,
    0x009a_51e0,
    0x009a_52f0,
    0x009a_6080,
    0x009a_7c40,
    0x009a_7f80,
    0x009a_9350,
    0x009a_b090,
    0x009a_b9a0,
    0x009a_be40,
    0x009a_c9c0,
    0x009b_2c90,
    0x009b_2db0,
    0x009b_2e30,
    0x009b_31f0,
    0x009b_3400,
    0x009b_3490,
    0x009b_4020,
    0x009b_4440,
    0x009b_4d90,
    0x009b_5650,
    0x009b_7010,
    0x009b_7af0,
    0x009b_88a0,
    0x009b_88c0,
    0x009b_88e0,
    0x009b_af30,
    0x009b_b6d0,
    0x009c_3d90,
    0x009c_3e10,
    0x009c_3e60,
    0x009c_40c0,
    0x009c_4e60,
    0x009c_4ec0,
    0x009c_4f90,
    0x009c_5af0,
    0x009c_5ba0,
    0x009c_5ee0,
    0x009c_6380,
    0x009c_6440,
    0x009c_71c0,
    0x009c_8b90,
    0x009c_8c40,
    0x009c_8cc0,
    0x009c_8d60,
    0x00a5_82f0,
    0x00a5_9400,
    0x00a5_9660,
    0x00a5_a040,
    0x00a6_d2d0,
    0x00a8_6bf0,
    0x00aa_13e0,
    0x00ad_7480,
    0x00ad_8830,
    0x00ad_88f0,
    0x00ad_8b60,
    0x00ad_8ce0,
    0x00ad_8d10,
    0x00ad_8da0,
    0x00ad_8f20,
    0x00b5_eed0,
    0x00b6_b910,
    0x00b6_bb30,
    0x00c4_b8a0,
    0x00c6_6230,
    0x00c6_6be0,
    0x00c6_9ee0,
    0x00c6_9f50,
    0x00c6_a040,
    0x00c6_a0b0,
    0x00c6_a120,
    0x00c6_a190,
    0x00c6_a350,
    0x00c6_a3d0,
    0x00c6_a4c0,
    0x00c6_d7a0,
    0x00c6_da50,
    0x00c6_de10,
    0x00c7_0c90,
    0x00c7_41e0,
    0x00c7_f690,
    0x00c7_fa90,
    0x00c8_4f10,
    0x00c8_55f0,
    0x00c8_5ef0,
    0x00c9_0510,
    0x00ec_62c0,
];

// ---------------------------------------------------------------------------
// The impact data's save and load

#[test]
fn impact_data_save_game_writes_counts_and_collidee() {
    Diff::new(entry!(
        0x009bb970,
        projectile::projectile_impact_data_save_game(Ptr<ImpactData>, Ptr)
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let impact: Ptr<ImpactData> = Ptr::new(e.mem.alloc(0x30));
        let collidee = object(e, 0x70);
        e.set(impact, ImpactData::pCollidee, collidee);
        e.set(impact, ImpactData::pTargetWorldObject, 0x1234);
        stub(e, 0x004b_6ae0, 5);
        stub(e, 0x004b_6b60, 2);
        vec![impact.addr(), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn impact_data_load_game_reads_world_object_words_from_version_0x11() {
    Diff::new(entry!(
        0x009bba90,
        projectile::projectile_impact_data_load_game(Ptr<ImpactData>, Ptr)
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, _case| {
        world(e);
        let impact: Ptr<ImpactData> = Ptr::new(e.mem.alloc(0x30));
        let buffer = object(e, 0x10);
        stub(e, 0x7E00_0010, 0x11);
        set_slot(e, buffer, 0, 0x7E00_0010);
        vec![impact.addr(), buffer]
    })
    .run()
    .assert_same();
}

#[test]
fn impact_data_finish_load_game_resolves_or_warns() {
    Diff::new(entry!(
        0x009bbb40,
        projectile::fn_009bbb40(Ptr<ImpactData>, u32)
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let impact: Ptr<ImpactData> = Ptr::new(e.mem.alloc(0x30));
        let collidee = object(e, 0x70);
        e.set(impact, ImpactData::pCollidee, collidee);
        e.set(impact, ImpactData::sTargetWorldObjectCount, 3);
        e.set(impact, ImpactData::sTargetWorldObjectIndex, 1);
        stub(e, 0x004b_6ae0, 3);
        stub(e, 0x004b_6c20, 0x4444);
        vec![impact.addr(), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn impact_data_finish_load_game_warns_on_a_changed_count() {
    Diff::new(entry!(
        0x009bbb40,
        projectile::fn_009bbb40(Ptr<ImpactData>, u32)
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let impact: Ptr<ImpactData> = Ptr::new(e.mem.alloc(0x30));
        let collidee = object(e, 0x70);
        e.set(impact, ImpactData::pCollidee, collidee);
        e.set(impact, ImpactData::sTargetWorldObjectCount, 3);
        e.set(impact, ImpactData::sTargetWorldObjectIndex, 1);
        stub(e, 0x004b_6ae0, 4);
        vec![impact.addr(), case.word(0)]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// Small field functions

#[test]
fn base_flag_0x80_check() {
    Diff::new(entry!(0x009bc870, projectile::fn_009bc870(Ptr) -> bool))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            stub(e, 0x004f_d420, case.word(0) & 1);
            vec![0x6000]
        })
        .run()
        .assert_same();
}

#[test]
fn target_deleting_destructor() {
    Diff::new(entry!(
        0x009bc890,
        projectile::fn_009bc890(Ptr, u32) -> Ptr
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        vec![0x6000, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn form_id_known_check() {
    Diff::new(entry!(0x009bc8c0, projectile::fn_009bc8c0(Ptr) -> bool))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            let form = e.mem.alloc(0x20);
            e.mem.set_u32(form + 0xC, 0x00AB_CDEF);
            e.mem.set_u32(0x011c_3f2c, 0x3000);
            stub(e, 0x0046_9860, case.word(0) & 1);
            vec![form]
        })
        .run()
        .assert_same();
}

#[test]
fn float_at_0x730() {
    Diff::new(entry!(0x009bd540, projectile::fn_009bd540(Ptr) -> f32))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            let object = e.mem.alloc(0x740);
            e.mem.set_u32(object + 0x730, case.word(0));
            vec![object]
        })
        .run()
        .assert_same();
}

#[test]
fn pick_cache_assignment() {
    Diff::new(entry!(
        0x009bd560,
        projectile::fn_009bd560(Ptr<Projectile>, u32)
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        vec![this.addr(), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn spread_heading_setter() {
    Diff::new(entry!(
        0x009bd580,
        projectile::fn_009bd580(Ptr<Projectile>, f32)
    ))
    .common()
    .inputs(&[Input::F32])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        vec![this.addr(), case.f32(0).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn spread_looking_setter() {
    Diff::new(entry!(
        0x009bd5a0,
        projectile::fn_009bd5a0(Ptr<Projectile>, f32)
    ))
    .common()
    .inputs(&[Input::F32])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        vec![this.addr(), case.f32(0).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn explosion_timer_setter() {
    Diff::new(entry!(
        0x009bd760,
        projectile::fn_009bd760(Ptr<Projectile>, f32)
    ))
    .common()
    .inputs(&[Input::F32])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        vec![this.addr(), case.f32(0).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn stores_byte_at_0x95() {
    Diff::new(entry!(
        0x009beae0,
        projectile::fn_009beae0(Ptr<Projectile>, u8)
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        vec![this.addr(), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn weapon_source_setter() {
    Diff::new(entry!(
        0x009bdf60,
        projectile::fn_009bdf60(Ptr<Projectile>, u32)
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        vec![this.addr(), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn forwards_to_0055af90() {
    Diff::new(entry!(0x009bd830, projectile::fn_009bd830(Ptr, u32) -> bool))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            stub(e, 0x0055_af90, case.word(0) & 1);
            vec![0x6000, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn hit_count_word() {
    Diff::new(entry!(0x009c0050, projectile::fn_009c0050(Ptr, u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            let this = e.mem.alloc(0x160);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x009c0070, projectile::fn_009c0070(Ptr) -> u32))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            let this = e.mem.alloc(0x160);
            e.mem.set_u32(this + 0x154, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn flag_0x4000_test() {
    Diff::new(entry!(0x009c19e0, projectile::fn_009c19e0(Ptr) -> bool))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            let this = e.mem.alloc(4);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn vector_at_0x90_address() {
    Diff::new(entry!(0x009c1a50, projectile::fn_009c1a50(Ptr) -> u32))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            let this = e.mem.alloc(0x100);
            e.mem.set_u32(this + 0x90, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn filter_info_built_at_result() {
    Diff::new(entry!(
        0x009c1a00,
        projectile::fn_009c1a00(Ptr, u32) -> Ptr
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = e.mem.alloc(0x30);
        e.mem.set_u32(this + 0x24, case.word(0));
        let result = e.mem.alloc(0x20);
        vec![this, result]
    })
    .run()
    .assert_same();
}

#[test]
fn vector_written_at_result() {
    Diff::new(entry!(0x009c1a20, projectile::fn_009c1a20(Ptr, u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            let this = e.mem.alloc(0x100);
            e.mem.set_u32(this + 0x90, case.word(0));
            let result = e.mem.alloc(0x10);
            vec![this, result]
        })
        .run()
        .assert_same();
}

#[test]
fn hit_record_copies() {
    Diff::new(entry!(
        0x009c1a70,
        projectile::fn_009c1a70(Ptr, u32) -> Ptr
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = e.mem.alloc(0x60);
        let source = e.mem.alloc(0x60);
        for offset in (0..0x60).step_by(4) {
            e.mem.set_u32(source + offset, case.word(0) ^ offset);
        }
        vec![this, source]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x009c1aa0, projectile::fn_009c1aa0(Ptr, u32) -> Ptr))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            let this = e.mem.alloc(0x60);
            let source = e.mem.alloc(0x60);
            for offset in (0..0x60).step_by(4) {
                e.mem.set_u32(source + offset, case.word(0) ^ offset);
            }
            vec![this, source]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x009c1b00, projectile::fn_009c1b00(Ptr, u32) -> Ptr))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            let this = e.mem.alloc(0x60);
            let source = e.mem.alloc(0x60);
            for offset in (0..0x60).step_by(4) {
                e.mem.set_u32(source + offset, case.word(0) ^ offset);
            }
            vec![this, source]
        })
        .run()
        .assert_same();
}

#[test]
fn base_object_flag_0x200() {
    Diff::new(entry!(0x009c2e60, projectile::fn_009c2e60(Ptr) -> bool))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            stub(e, 0x004f_d420, case.word(0) & 1);
            vec![0x6000]
        })
        .run()
        .assert_same();
}

#[test]
fn makes_the_projectile_light() {
    Diff::new(entry!(
        0x009c_3d90,
        projectile::fn_009c3d90(Ptr<Projectile>)
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        stub(e, 0x0050_8100, 0);
        // The light base (slot 0x1d0) exists, the base has a light, and the form's flag word
        // decides the early out.
        stub(e, 0x7E00_0010, 0x1111);
        set_slot(e, this.addr(), 0x1d0, 0x7E00_0010);
        stub(e, 0x0041_81e0, 0x2222);
        stub(e, 0x004f_d380, 0x3333);
        stub(e, 0x0050_d810, 0x4444);
        e.mem.set_u32(this.addr() + 8, case.word(0));
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn removes_the_projectile_light() {
    Diff::new(entry!(
        0x009c_3e10,
        projectile::fn_009c3e10(Ptr<Projectile>)
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        e.mem.set_u32(this.addr() + 0x114, case.word(0));
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn fades_the_projectile_light() {
    Diff::new(entry!(
        0x009c_3e60,
        projectile::fn_009c3e60(Ptr<Projectile>)
    ))
    .common()
    .inputs(&[Input::F32])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        e.mem.set_u32(this.addr() + 0x114, 0x1111);
        e.set(this, Projectile::iFlags, 0x20);
        e.mem.set_u32(this.addr() + 0xe0, case.f32(0).to_bits());
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn blends_a_value() {
    Diff::new(entry!(
        0x009c_3f50,
        projectile::fn_009c3f50(f32, f32, f32) -> f32
    ))
    .common()
    .inputs(&[Input::F32, Input::F32, Input::F32])
    .setup(|e, case| {
        world(e);
        e.mem
            .set_u32(0x011c_e1d0 + 4, case.f32(0).to_bits() ^ 0x3f00_0000);
        vec![
            case.f32(0).to_bits(),
            case.f32(1).to_bits(),
            case.f32(2).to_bits(),
        ]
    })
    .float_sweep(64)
    .max_cases(64)
    .run()
    .assert_same();
}

#[test]
fn sets_the_movement_direction() {
    Diff::new(entry!(
        0x009c_4e60,
        projectile::fn_009c4e60(Ptr<Projectile>, u32, u32, u32, bool)
    ))
    .common()
    .inputs(&[Input::Word, Input::Word, Input::Word, Input::Flag])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        e.mem.set_u32(this.addr() + 0x110, case.word(0));
        vec![
            this.addr(),
            case.word(0),
            case.word(1),
            case.word(2),
            case.word(3),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn stops_the_countdown_sound() {
    Diff::new(entry!(
        0x009c_4f90,
        projectile::projectile_stop_countdown_sound(Ptr<Projectile>)
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        e.mem.set_u32(this.addr() + 0x134, case.word(0));
        let first = case.word(0) & 1;
        let second = (case.word(0) >> 1) & 1;
        sequence(e, 0x00ad_8ce0, vec![first, second]);
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn clears_the_impacts_and_owners() {
    Diff::new(entry!(
        0x009c_4da0,
        projectile::fn_009c4da0(Ptr<Projectile>)
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        // One impact on the list; the pop clears it, so the walk ends.
        e.mem.set_u32(this.addr() + 0x88, 0x7000);
        e.mem.set_u32(this.addr() + 0x8c, 0);
        e.register(0x0063_f7b0, |e, a| {
            e.mem.set_u32(a[0], 0);
            e.mem.set_u32(a[0] + 4, 0);
            Ret::default()
        });
        stub(
            e,
            0x008d_8b80,
            if case.word(0) & 1 != 0 { 0x8000 } else { 0 },
        );
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn target_constructor() {
    Diff::new(entry!(0x009c_5ee0, projectile::fn_009c5ee0(Ptr) -> Ptr))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, _case| {
            world(e);
            let this = e.mem.alloc(0x14);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn target_world_point() {
    Diff::new(entry!(0x009c_5f30, projectile::fn_009c5f30(Ptr, Ptr) -> Ptr))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            let this = e.mem.alloc(0x14);
            let out = e.mem.alloc(0xC);
            if case.word(0) & 1 != 0 {
                // A node: the point through the transform.
                let node = object(e, 0x10);
                e.mem.set_u32(this + 4, node);
                e.register(0x0046_1130, |_, _| ret(0x9100));
                e.register(0x0052_4c40, |e, a| {
                    e.mem.set_u32(a[1], a[2]);
                    ret(a[1])
                });
            } else if case.word(0) & 2 != 0 {
                // A reference with a 3D: its bound's center.
                let reference = object(e, 0x10);
                e.mem.set_u32(this, reference);
                let root = object(e, 0x40);
                stub(e, 0x7E00_0010, root);
                set_slot(e, reference, 0x1d0, 0x7E00_0010);
            } else {
                // A reference without a 3D: its position.
                let reference = object(e, 0x10);
                e.mem.set_u32(this, reference);
                let position = point_object(e, [3.0, 2.0, 1.0]);
                stub(e, 0x7E00_0010, position);
                set_slot(e, reference, 0x1f4, 0x7E00_0010);
            }
            vec![this, out]
        })
        .run()
        .assert_same();
}

#[test]
fn aims_at_a_point() {
    Diff::new(entry!(
        0x009c_6030,
        projectile::projectile_aim_at_point(Ptr<Projectile>, u32, u32, u32)
    ))
    .common()
    .inputs(&[Input::F32, Input::F32, Input::F32])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        e.mem.set_u64(0x0101_2060, 0.0f64.to_bits());
        e.mem.set_u64(0x0101_8c00, 2.5f64.to_bits());
        let flat = if case.f32(0).to_bits() & 1 != 0 {
            0.0
        } else {
            1.5
        };
        stub_float(e, 0x0096_6980, flat);
        stub_float(e, 0x0093_1d70, 0.25);
        stub_float(e, 0x004b_1460, 0.5);
        stub_float(e, 0x004b_13c0, 1.0);
        stub_float(e, 0x0040_8840, f64::from(case.f32(1)));
        e.register(0x0043_9ef0, |_, a| ret(a[1]));
        vec![
            this.addr(),
            case.f32(0).to_bits(),
            case.f32(1).to_bits(),
            case.f32(2).to_bits(),
        ]
    })
    .max_cases(32)
    .run()
    .assert_same();
}

#[test]
fn moves_the_collision_into_the_world() {
    Diff::new(entry!(
        0x009c_6160,
        projectile::fn_009c6160(Ptr<Projectile>, u32)
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        // A character controller exists, and the projectile's cell has a world.
        stub(e, 0x0093_06d0, 0x8100);
        stub(e, 0x008d_6f30, 0x8200);
        let world = object(e, 0x40);
        let old_world = object(e, 0x40);
        stub(e, 0x0045_43c0, world);
        stub(
            e,
            0x0062_1ad0,
            if case.word(0) & 1 != 0 {
                old_world
            } else {
                world
            },
        );
        stub(
            e,
            0x0081_0660,
            if case.word(0) & 2 != 0 {
                0x8500
            } else {
                0x8600
            },
        );
        stub(e, 0x0043_fcd0, 0x8500);
        e.set(this, Projectile::iFlags, 4);
        vec![this.addr(), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn sets_the_projectile_orientation() {
    Diff::new(entry!(
        0x009c_6330,
        projectile::projectile_set_projectile_orientation(Ptr<Projectile>, u32)
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        let matrix = e.mem.alloc(0x24);
        for offset in (0..0x24).step_by(4) {
            e.mem.set_u32(matrix + offset, case.word(0) ^ offset);
        }
        vec![this.addr(), matrix]
    })
    .run()
    .assert_same();
}

#[test]
fn character_controller_constructor() {
    Diff::new(entry!(
        0x009c_6440,
        projectile::fn_009c6440(Ptr, u32, u32) -> Ptr
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = e.mem.alloc(0x660);
        vec![this, case.word(0), 0x8500]
    })
    .run()
    .assert_same();
}

#[test]
fn projectile_constructor_sets_defaults() {
    Diff::new(entry!(
        0x009bbc70,
        projectile::projectile_ctor(Ptr<Projectile>, u32) -> Ptr<Projectile>
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        e.mem.set_f32(0x0101_6970, f32::MAX);
        e.mem.set_f32(0x0102_2958, 10000.0);
        e.mem.set_u32(0x011f_426c, 0x3f80_0000);
        let this = projectile(e);
        vec![this.addr(), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn launch_constructor_divides_weapon_damage_by_projectile_count() {
    Diff::new(entry!(
        0x009bbef0,
        projectile::fn_009bbef0(
            Ptr<Projectile>,
            Ptr,
            u32,
            u32,
            u32,
            u32,
            u32,
            f32,
            f32,
        ) -> Ptr<Projectile>
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        e.mem.set_f32(0x0101_6970, f32::MAX);
        e.mem.set_f32(0x0102_2958, 10000.0);
        e.mem.set_u32(0x011f_426c, 0x3f80_0000);
        e.mem.set_f64(0x0105_1678, 1.5);
        let this = projectile(e);
        let weapon = e.mem.alloc(0x200);
        let component = object(e, 0x10);
        e.mem.set_u32(weapon + 0x9C, e.mem.u32(component));
        stub(e, 0x7E00_0020, 30);
        set_slot(e, component, 0x10, 0x7E00_0020);
        stub(e, 0x0052_5b20, 3);
        let shooter = if case.word(0) & 1 != 0 { actor(e) } else { 0 };
        if shooter != 0 {
            let process = object(e, 0x200);
            e.mem.set_u32(shooter + 0x68, process);
            stub(e, 0x008d_8520, process);
            let item = object(e, 0x20);
            stub(e, 0x7E00_0030, item);
            set_slot(e, process, 0x148, 0x7E00_0030);
            stub_float(e, 0x004b_cdb0, 50.0);
            stub(e, 0x0048_73d0, 100);
            stub_float(e, 0x004b_df00, 24.0);
            stub(e, 0x004b_da70, u32::from(case.word(0) & 2 != 0));
        }
        vec![
            this.addr(),
            0x5555,
            shooter,
            weapon,
            1.0f32.to_bits(),
            2.0f32.to_bits(),
            3.0f32.to_bits(),
            0.5f32.to_bits(),
            0.25f32.to_bits(),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn projectile_destructor_clears_everything() {
    Diff::new(entry!(0x009bc470, projectile::fn_009bc470(Ptr<Projectile>)))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            let this = projectile(e);
            let item = e.mem.alloc(0x20);
            e.set(this, Projectile::pSecondaryItemChange, item);
            e.set(
                this,
                Projectile::pTarget,
                if case.word(0) & 1 != 0 { 0x7000 } else { 0 },
            );
            e.set(this, Projectile::iFlags, case.word(0) & 0x480);
            if case.word(0) & 8 != 0 {
                let root = object(e, 0x10);
                stub(e, 0x0043_fcd0, root);
            }
            if case.word(0) & 4 != 0 {
                stub(e, 0x0042_26e0, 1);
            }
            vec![this.addr()]
        })
        .run()
        .assert_same();
}

#[test]
fn deleting_destructor_frees_with_bit_0() {
    Diff::new(entry!(
        0x009bbc40,
        projectile::fn_009bbc40(Ptr<Projectile>, u32) -> Ptr<Projectile>
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        vec![this.addr(), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn creates_type_0x20000_projectile_with_explosion_timer() {
    Diff::new(entry!(
        0x009bd5c0,
        projectile::fn_009bd5c0(Ptr, u32, u32, u32) -> Ptr<Projectile>
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        stub(
            e,
            0x004f_d4f0,
            if case.word(0) & 1 != 0 {
                0x20000
            } else {
                0x10000
            },
        );
        e.register_double(0x009b_4020, |e, a| {
            let vt = vtable(e);
            e.mem.set_u32(a[0], vt);
            a[0].into_ret()
        });
        e.mem.set_f32(0x011c_e6cc + 4, 4.0);
        let shooter = if case.word(0) & 2 != 0 { actor(e) } else { 0 };
        stub(e, 0x0066_e010, 0x7700);
        vec![0x6000, shooter, 0x8888, 0x9999]
    })
    .run()
    .assert_same();
}

#[test]
fn finds_shooters_projectile_of_base() {
    Diff::new(entry!(
        0x009bd780,
        projectile::fn_009bd780(u32, u32) -> Ptr<Projectile>
    ))
    .common()
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        world(e);
        let first = projectile(e);
        let second = projectile(e);
        for p in [first, second] {
            set_slot(e, p.addr(), 0x224, RETURNS_TRUE);
        }
        e.set(second, Projectile::pShooter, case.word(0));
        stub(e, 0x005b_e5c0, 2);
        sequence(e, 0x0096_8670, vec![first.addr(), second.addr()]);
        stub(e, GET_BASE_OBJECT, case.word(1));
        vec![case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn projectile_start_in_the_world() {
    Diff::new(entry!(0x009bda10, projectile::fn_009bda10(Ptr<Projectile>)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2, 0x80, 0x10000])])
        .setup(|e, case| {
            world(e);
            let this = projectile(e);
            e.set(this, Projectile::iFlags, case.word(0));
            e.set(this, Projectile::pWeaponSource, 0x5000);
            let process = object(e, 0x200);
            e.set(this, Projectile::pCurrentProcess, process);
            stub(e, 0x0045_cd60, 0);
            vec![this.addr()]
        })
        .max_cases(16)
        .run()
        .assert_same();
}

#[test]
fn projectile_update_runs_its_steps() {
    Diff::new(entry!(
        0x009becc0,
        projectile::projectile_update(Ptr<Projectile>, u32)
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        e.set(this, Projectile::iFlags, case.word(0) & 0x25);
        e.set(this, Projectile::fAlpha, 1.0);
        stub(e, 0x7E00_0010, 0x9000);
        set_slot(e, this.addr(), 0x1d0, 0x7E00_0010);
        stub_float(e, 0x006c_a4e0, 2.0);
        stub_float(e, 0x0084_d030, 0.25);
        vec![this.addr(), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn moves_along_the_forward_axis() {
    Diff::new(entry!(
        0x009bf300,
        projectile::fn_009bf300(Ptr<Projectile>, f32)
    ))
    .common()
    .inputs(&[Input::F32])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        stub_float(e, 0x0096_69c0, 2.0);
        e.register(0x0043_9ef0, |_, a| ret(a[1]));
        vec![this.addr(), case.f32(0).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn syncs_3d_with_the_reference() {
    Diff::new(entry!(
        0x009bf470,
        projectile::projectile_sync_3d_with_reference(Ptr<Projectile>, u8, u8)
    ))
    .common()
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        stub(e, 0x7E00_0010, 0x9000);
        set_slot(e, this.addr(), 0x1d0, 0x7E00_0010);
        let angles = e.mem.alloc(0xC);
        for offset in [0, 4, 8] {
            e.mem.set_u32(angles + offset, case.word(0) ^ offset);
        }
        stub(e, 0x0043_0830, angles);
        let matrix = e.mem.alloc(0x24);
        stub(e, 0x006a_9540, matrix);
        let vector = point_object(e, [0.5, 0.25, 0.125]);
        stub(e, 0x009b_7010, vector);
        e.set(this, Projectile::iFlags, case.word(1) & 0x40);
        vec![this.addr(), case.word(0) & 1, (case.word(1) >> 1) & 1]
    })
    .run()
    .assert_same();
}

#[test]
fn impact_data_constructor() {
    Diff::new(entry!(
        0x009bffb0,
        projectile::fn_009bffb0(Ptr<ImpactData>) -> Ptr<ImpactData>
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        e.mem.set_u32(0x011f_426c, case.word(0));
        let this: Ptr<ImpactData> = Ptr::new(e.mem.alloc(0x30));
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn aim_projectile_aims_through_the_player() {
    Diff::new(entry!(
        0x009bd860,
        projectile::projectile_aim_projectile(Ptr<Projectile>)
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        e.set(this, Projectile::iFlags, case.word(0) & 0x4_000c);
        e.mem.set_u32(0x011f_2250 + 8, 4);
        stub(e, 0x7E00_0020, 0x2222);
        set_slot(e, e.mem.u32(PLAYER), 0x20C, 0x7E00_0020);
        e.mem.set_f32(0x0102_efc4, 0.5);
        let action = e.mem.alloc(0x10);
        e.mem.set_u8(action + 4, 1);
        stub(e, 0x009c_71c0, action);
        let angles = e.mem.alloc(0xC);
        stub(e, 0x0043_0830, angles);
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn init_3d_scales_and_starts_animations() {
    Diff::new(entry!(
        0x009bdff0,
        projectile::projectile_init_3d(Ptr<Projectile>)
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        let root = object(e, 0x100);
        stub(e, 0x7E00_0010, root);
        set_slot(e, this.addr(), 0x1D0, 0x7E00_0010);
        let node = object(e, 0x10);
        stub(e, 0x7E00_0020, node);
        let angles = e.mem.alloc(0xC);
        stub(e, 0x0043_0830, angles);
        if case.word(0) & 1 != 0 {
            set_slot(e, root, 0xC, 0x7E00_0020);
            stub(e, 0x0057_84b0, 1);
        }
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn re_arms_the_physics_of_a_physical_projectile() {
    Diff::new(entry!(0x009beb00, projectile::fn_009beb00(Ptr<Projectile>)))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            let this = projectile(e);
            e.set(this, Projectile::iFlags, case.word(0) & 0xC);
            e.mem.set_u32(0x011c_3f2c, 0x3000);
            stub(e, 0x0046_9860, 1);
            stub_float(e, 0x0096_69c0, 2.0);
            vec![this.addr()]
        })
        .run()
        .assert_same();
}

#[test]
fn alarms_the_desired_target_of_a_shot() {
    Diff::new(entry!(0x009bf190, projectile::fn_009bf190(Ptr<Projectile>)))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            let this = projectile(e);
            let target = actor(e);
            e.set(this, Projectile::iFlags, case.word(0) & 0xC00);
            e.set(this, Projectile::pDesiredTarget, target);
            stub(e, GET_BASE_OBJECT, 0x6000);
            stub(e, 0x004f_d420, u32::from(case.word(0) & 1 != 0));
            stub_float(e, 0x0088_5bd0, 5.0);
            e.mem.set_f32(0x011c_ed88 + 4, 2.0);
            let process = object(e, 0x200);
            stub(e, 0x008d_8520, process);
            vec![this.addr()]
        })
        .run()
        .assert_same();
}

#[test]
fn moves_towards_a_point() {
    Diff::new(entry!(
        0x009bf370,
        projectile::fn_009bf370(Ptr<Projectile>, f32, u32, u32, u32)
    ))
    .common()
    .inputs(&[Input::F32, Input::Word, Input::Word, Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        let shooter = actor(e);
        e.set(
            this,
            Projectile::pShooter,
            if case.word(1) & 1 != 0 { shooter } else { 0 },
        );
        stub_float(e, 0x0071_6440, 2.0);
        e.register(0x0043_9ef0, |e, a| {
            for axis in [0, 4, 8] {
                let value = e.mem.f32(a[0] + axis) as f64 - e.mem.f32(a[2] + axis) as f64;
                e.mem.set_f32(a[1] + axis, value as f32);
            }
            a[1].into_ret()
        });
        vec![
            this.addr(),
            case.f32(0).to_bits(),
            case.word(1),
            case.word(2),
            case.word(3),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn adds_an_impact() {
    Diff::new(entry!(
        0x009bf5a0,
        projectile::projectile_add_impact(Ptr<Projectile>, u32, Ptr, Ptr, u32, u32, u32) -> bool
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        let location = e.mem.alloc(0xC);
        let normal = e.mem.alloc(0xC);
        set_point(e, location, [1.0, 2.0, 3.0]);
        set_point(e, normal, [0.0, 1.0, 0.0]);
        let collidable = object(e, 0x20);
        let collidee = if case.word(0) & 1 != 0 {
            actor(e)
        } else {
            object(e, 0x30)
        };
        e.set(this, Projectile::iFlags, case.word(0) & 0x1000);
        let desired = if case.word(0) & 2 != 0 { collidee } else { 0 };
        e.set(this, Projectile::pDesiredTarget, desired);
        let target_position = point_object(e, [7.0, 8.0, 9.0]);
        answer(e, collidee, 0x1f4, target_position);
        stub(e, 0x004b_59d0, 0x4500);
        stub(e, 0x0043_b540, 0x4600);
        stub(e, 0x008c_71b0, 0x4700);
        stub(e, 0x004a_3a20, 1);
        stub(e, 0x0043_b4d0, 0xB);
        stub(e, 0x0045_7880, 0x12);
        e.register(0x004a_0bd0, |_, a| ret(a[1]));
        e.register(0x0043_9ef0, |_, a| ret(a[1]));
        vec![
            this.addr(),
            collidee,
            location,
            normal,
            collidable,
            case.word(0),
            0x24,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn starts_the_countdown_sound() {
    Diff::new(entry!(
        0x009c_4ec0,
        projectile::projectile_start_countdown_sound(Ptr<Projectile>)
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        stub(e, 0x00ad_8ce0, case.word(0) & 1);
        stub(e, GET_BASE_OBJECT, 0x6000);
        let sound = object(e, 0x20);
        stub(e, 0x0081_0fd0, sound);
        stub(e, 0x0093_3150, 0x6200);
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn process_change_to_high() {
    Diff::new(entry!(
        0x009c_47d0,
        projectile::fn_009c47d0(Ptr<Projectile>) -> bool
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        let process = if case.word(0) & 1 != 0 {
            object(e, 0x200)
        } else {
            0
        };
        e.set(this, Projectile::pCurrentProcess, process);
        e.register_double(0x008d_7510, |e, a| {
            let vt = vtable(e);
            e.mem.set_u32(a[0], vt);
            a[0].into_ret()
        });
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn process_change_to_middle_high() {
    Diff::new(entry!(
        0x009c_4920,
        projectile::fn_009c4920(Ptr<Projectile>) -> bool
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        let process = if case.word(0) & 1 != 0 {
            object(e, 0x200)
        } else {
            0
        };
        e.set(this, Projectile::pCurrentProcess, process);
        e.register_double(0x0091_3fe0, |e, a| {
            let vt = vtable(e);
            e.mem.set_u32(a[0], vt);
            a[0].into_ret()
        });
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn process_change_to_middle_low() {
    Diff::new(entry!(
        0x009c_4a40,
        projectile::fn_009c4a40(Ptr<Projectile>) -> bool
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        let process = if case.word(0) & 1 != 0 {
            object(e, 0x200)
        } else {
            0
        };
        e.set(this, Projectile::pCurrentProcess, process);
        e.register_double(0x0092_c950, |e, a| {
            let vt = vtable(e);
            e.mem.set_u32(a[0], vt);
            a[0].into_ret()
        });
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn process_change_to_low() {
    Diff::new(entry!(
        0x009c_4b60,
        projectile::fn_009c4b60(Ptr<Projectile>) -> bool
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        let process = if case.word(0) & 1 != 0 {
            object(e, 0x200)
        } else {
            0
        };
        e.set(this, Projectile::pCurrentProcess, process);
        e.register_double(0x0090_6dc0, |e, a| {
            let vt = vtable(e);
            e.mem.set_u32(a[0], vt);
            a[0].into_ret()
        });
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn forgets_a_reference() {
    Diff::new(entry!(
        0x009c_4c80,
        projectile::fn_009c4c80(Ptr<Projectile>, u32)
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        let reference = if case.word(0) & 1 != 0 {
            0x7000
        } else {
            0x7100
        };
        e.set(
            this,
            Projectile::pDesiredTarget,
            if case.word(0) & 2 != 0 { reference } else { 0 },
        );
        e.set(
            this,
            Projectile::pShooter,
            if case.word(0) & 4 != 0 { reference } else { 0 },
        );
        e.set(this, Projectile::iFlags, 0x400);
        let object = e.mem.alloc(4);
        e.mem.set_u32(object, reference);
        stub(
            e,
            0x008d_8b80,
            if case.word(0) & 8 != 0 { object } else { 0 },
        );
        vec![this.addr(), reference]
    })
    .run()
    .assert_same();
}

#[test]
fn projectile_save_game_writes_every_field() {
    Diff::new(entry!(
        0x009c_4ff0,
        projectile::projectile_save_game(Ptr<Projectile>, Ptr)
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        let buffer = object(e, 0x10);
        let item = if case.word(0) & 1 != 0 {
            e.mem.alloc(0x20)
        } else {
            0
        };
        e.set(this, Projectile::pSecondaryItemChange, item);
        vec![this.addr(), buffer]
    })
    .run()
    .assert_same();
}

#[test]
fn projectile_load_game_reads_every_field() {
    Diff::new(entry!(
        0x009c_52f0,
        projectile::projectile_load_game(Ptr<Projectile>, Ptr)
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        let buffer = object(e, 0x10);
        stub(e, 0x7E00_0010, case.word(0) & 0x1f);
        set_slot(e, buffer, 0, 0x7E00_0010);
        vec![this.addr(), buffer]
    })
    .run()
    .assert_same();
}

#[test]
fn finds_an_impact_by_collidee() {
    Diff::new(entry!(
        0x009c_3ee0,
        projectile::fn_009c3ee0(Ptr<Projectile>, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        let data = e.mem.alloc(4);
        e.mem.set_u32(data, case.word(0));
        let node = this.addr() + 0x88;
        e.mem.set_u32(node, data);
        e.mem.set_u32(node + 4, 0);
        vec![this.addr(), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fills_a_circle_of_points() {
    Diff::new(entry!(
        0x009c_3f90,
        projectile::fn_009c3f90(u32, i32, f32, f32, f32, f32, f32, f32, f32, f32)
    ))
    .common()
    .inputs(&[
        Input::Word,
        Input::Of(&[0, 1, 3]),
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
    ])
    .setup(|e, case| {
        world(e);
        let out = e.mem.alloc(0x30);
        e.mem.set_u64(0x0101_ff48, std::f64::consts::TAU.to_bits());
        e.register(0x004e_44b0, |_, _| Ret {
            st0: 0.5,
            ..Ret::default()
        });
        e.register(0x004e_4470, |_, _| Ret {
            st0: 0.25,
            ..Ret::default()
        });
        e.register(0x0043_9e90, |_, a| ret(a[1]));
        e.register(0x0045_bb20, |_, a| ret(a[1]));
        vec![
            out,
            case.word(1),
            case.f32(2).to_bits(),
            case.f32(3).to_bits(),
            case.f32(4).to_bits(),
            case.f32(5).to_bits(),
            case.f32(6).to_bits(),
            case.f32(7).to_bits(),
            case.f32(8).to_bits(),
            case.f32(9).to_bits(),
        ]
    })
    .max_cases(32)
    .run()
    .assert_same();
}

#[test]
fn impact_pick_processes_hits() {
    Diff::new(entry!(
        0x009c0d80,
        projectile::fn_009c0d80(Ptr, Ptr<Projectile>, u32, u32, u8, f32) -> u32
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        let pick = object(e, 0x100);
        let collector = object(e, 0x10);
        let hits = object(e, 0x10);
        e.mem.set_u32(hits + 4, case.word(0) & 1);
        stub(e, 0x008c_dd90, collector);
        stub(e, 0x0046_0140, hits);
        let record = e.mem.alloc(0x60);
        stub(e, 0x004a_46b0, record);
        let end = e.mem.alloc(0xC);
        set_point(e, end, [3.0, 4.0, 5.0]);
        e.register(0x0043_9e90, move |e, a| {
            for axis in [0, 4, 8] {
                let v = e.mem.f32(a[0] + axis) as f64 + e.mem.f32(a[2] + axis) as f64;
                e.mem.set_f32(a[1] + axis, v as f32);
            }
            a[1].into_ret()
        });
        e.set(this, Projectile::iFlags, case.word(0) & 1);
        vec![pick, this.addr(), 0, 0, 0, 1.0f32.to_bits()]
    })
    .max_cases(32)
    .run()
    .assert_same();
}

#[test]
fn impact_effects_of_a_collidee() {
    Diff::new(entry!(
        0x009c_20e0,
        projectile::fn_009c20e0(Ptr<Projectile>, u32, Ptr, Ptr, u32, u32)
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        let location = e.mem.alloc(0xC);
        let normal = e.mem.alloc(0xC);
        set_point(e, location, [1.0, 2.0, 3.0]);
        set_point(e, normal, [0.0, 1.0, 0.0]);
        let collidee = if case.word(0) & 1 != 0 {
            actor(e)
        } else {
            object(e, 0x30)
        };
        e.set(
            this,
            Projectile::pWeaponSource,
            if case.word(0) & 2 != 0 { 0x4500 } else { 0 },
        );
        stub(e, 0x0052_2ba0, 0x4600);
        stub(e, 0x0067_33e0, 0);
        vec![this.addr(), collidee, location, normal, 0, 3]
    })
    .run()
    .assert_same();
}

#[test]
fn vetoes_a_hit() {
    Diff::new(entry!(
        0x009c2c80,
        projectile::fn_009c2c80(u32, u32, u32, u32) -> bool
    ))
    .common()
    .inputs(&[Input::Word, Input::Word, Input::Word, Input::Word])
    .setup(|e, case| {
        world(e);
        let player = e.mem.u32(PLAYER);
        let reference = if case.word(0) & 1 != 0 {
            player
        } else {
            object(e, 0x20)
        };
        let collidable = if case.word(1) & 1 != 0 {
            object(e, 0x20)
        } else {
            0
        };
        let base_object = if case.word(2) & 1 != 0 {
            object(e, 0x20)
        } else {
            0
        };
        stub(
            e,
            0x004b_5950,
            if case.word(3) & 1 != 0 { 0x5000 } else { 0 },
        );
        stub(e, 0x004b_5a80, 0x5100);
        stub(e, 0x0043_b300, u32::from(case.word(3) & 2 != 0));
        stub(e, 0x0043_b540, 0x5200);
        stub(e, 0x008c_71b0, 0x5300);
        stub(e, 0x0043_b4d0, 0x1E);
        stub(e, 0x004f_d4f0, 0x10000);
        vec![reference, collidable, 0, base_object]
    })
    .run()
    .assert_same();
}

#[test]
fn pushes_a_body_hit() {
    Diff::new(entry!(
        0x009c2e80,
        projectile::fn_009c2e80(Ptr<Projectile>, u32, u32, u32, u32, u32, u32, u32)
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        let world_object = if case.word(0) & 1 != 0 { 0x4500 } else { 0 };
        stub(e, 0x004b_59f0, 0x4600);
        let entity = object(e, 0x40);
        stub(e, 0x004b_5a80, entity);
        stub(e, 0x0051_7630, 0);
        stub_float(e, 0x0064_4930, 3.0);
        stub_float(e, 0x0062_b520, 2.0);
        vec![
            this.addr(),
            0x4000_0000,
            0x4100_0000,
            0x4200_0000,
            0x3f80_0000,
            0x3f00_0000,
            0x3e80_0000,
            world_object,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn notifies_the_shooter_of_an_impact() {
    Diff::new(entry!(0x009c2ff0, projectile::fn_009c2ff0(Ptr<Projectile>)))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            let this = projectile(e);
            let shooter = actor(e);
            e.set(
                this,
                Projectile::pShooter,
                if case.word(0) & 1 != 0 { shooter } else { 0 },
            );
            stub(e, GET_BASE_OBJECT, 0x6000);
            stub(e, 0x009b_af30, 1);
            stub(e, 0x006a_b360, 0x6100);
            stub(e, 0x0048_cee0, 1);
            vec![this.addr()]
        })
        .run()
        .assert_same();
}

#[test]
fn reports_a_combat_hit() {
    Diff::new(entry!(
        0x009c30d0,
        projectile::projectile_combat_hit(Ptr<Projectile>, u32, u8)
    ))
    .common()
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        let shooter = actor(e);
        e.set(
            this,
            Projectile::pShooter,
            if case.word(0) & 1 != 0 { shooter } else { 0 },
        );
        e.set(this, Projectile::iFlags, case.word(0) & 0x80000);
        let in_combat = case.word(1) & 1;
        e.register_double(0x008b_c700, move |_, _| in_combat.into_ret());
        vec![this.addr(), 0x7000, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn mine_reacts_to_a_target() {
    Diff::new(entry!(
        0x009c3930,
        projectile::projectile_get_mine_reacts_to_target(Ptr<Projectile>, u32, u32, u32) -> bool
    ))
    .common()
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        let target = object(e, 0x40);
        e.set(
            this,
            Projectile::pShooter,
            if case.word(0) & 1 != 0 { target } else { 0 },
        );
        e.mem
            .set_i32(0x011c_ee48 + 4, i32::from(case.word(0) & 2 != 0));
        stub(e, 0x008b_87a0, case.word(2) % 3);
        stub(
            e,
            0x008b_8290,
            if case.word(1) & 1 != 0 {
                0xffff_ffff
            } else {
                0
            },
        );
        set_slot(
            e,
            target,
            0x22C,
            if case.word(1) & 2 != 0 {
                RETURNS_TRUE
            } else {
                SLOT_BASE + 0x22C
            },
        );
        vec![
            this.addr(),
            target,
            if case.word(1) & 4 != 0 { target } else { 0 },
            if case.word(2) & 1 != 0 { 0x8000 } else { 0 },
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn mine_trigger_checks_the_process_list() {
    Diff::new(entry!(
        0x009c39e0,
        projectile::fn_009c39e0(Ptr<Projectile>) -> bool
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        e.set(this, Projectile::iFlags, case.word(0) & 0x4000);
        stub(e, GET_BASE_OBJECT, 0x6000);
        stub_float(e, 0x0045_cd80, 100.0);
        stub(e, 0x0071_7e50, 0x6100);
        stub(e, 0x005b_e5c0, 0);
        e.mem.set_f32(0x0101_6410, 50.0);
        stub(e, 0x0048_7f50, case.word(0) % 100);
        vec![this.addr()]
    })
    .max_cases(32)
    .run()
    .assert_same();
}

#[test]
fn check_explosion_timer() {
    Diff::new(entry!(
        0x009c3190,
        projectile::projectile_check_explosion(Ptr<Projectile>, f32)
    ))
    .common()
    .inputs(&[Input::F32])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        e.set(this, Projectile::iFlags, 0);
        e.set(this, Projectile::fExplosionTimer, 0.5);
        e.set(this, Projectile::fBlinkTimer, 0.5);
        stub(e, GET_BASE_OBJECT, 0x6000);
        stub(e, 0x004f_d360, 1);
        stub(e, 0x004f_d3c0, 0);
        e.mem.set_u64(0x0102_31b0, f64::from(f32::MAX).to_bits());
        vec![this.addr(), case.f32(0).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn process_impacts_walks_the_list() {
    Diff::new(entry!(
        0x009c1b70,
        projectile::projectile_process_impacts(Ptr<Projectile>) -> bool
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        let vector = point_object(e, [1.0, 2.0, 3.0]);
        stub(e, 0x009b_7010, vector);
        if case.word(0) & 1 != 0 {
            let impact: Ptr<ImpactData> = Ptr::new(e.mem.alloc(0x30));
            let collidee = if case.word(0) & 2 != 0 { actor(e) } else { 0 };
            e.set(impact, ImpactData::pCollidee, collidee);
            e.set(impact, ImpactData::bDoDamage, case.word(0) & 4 != 0);
            let node = this.addr() + 0x88;
            e.mem.set_u32(node, impact.addr());
            e.mem.set_u32(node + 4, 0);
        }
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn finishes_loading_a_projectile() {
    Diff::new(entry!(
        0x009c_5740,
        projectile::fn_009c5740(Ptr<Projectile>, Ptr)
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        let buffer = object(e, 0x10);
        stub(e, 0x7E00_0010, case.word(0) & 0x1f);
        set_slot(e, buffer, 0, 0x7E00_0010);
        e.set(this, Projectile::pShooter, 0x7000);
        e.set(this, Projectile::pDesiredTarget, 0x7100);
        e.set(this, Projectile::pSecondaryItemChange, 0x7200);
        vec![this.addr(), buffer]
    })
    .run()
    .assert_same();
}

#[test]
fn fixes_up_form_ids_after_a_load() {
    Diff::new(entry!(
        0x009c_5870,
        projectile::fn_009c5870(Ptr<Projectile>, Ptr)
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        let buffer = object(e, 0x10);
        stub(e, 0x7E00_0010, case.word(0) & 0x1f);
        set_slot(e, buffer, 0, 0x7E00_0010);
        vec![this.addr(), buffer]
    })
    .run()
    .assert_same();
}

#[test]
fn resets_a_projectile_for_a_load() {
    Diff::new(entry!(
        0x009c_58e0,
        projectile::fn_009c58e0(Ptr<Projectile>, Ptr)
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        let buffer = object(e, 0x10);
        let item = if case.word(0) & 1 != 0 {
            e.mem.alloc(0x20)
        } else {
            0
        };
        e.set(this, Projectile::pSecondaryItemChange, item);
        stub(e, 0x0056_2d00, case.word(0) & 2);
        vec![this.addr(), buffer]
    })
    .run()
    .assert_same();
}

#[test]
fn casts_a_pick_against_a_node() {
    Diff::new(entry!(
        0x009c_5ba0,
        projectile::fn_009c5ba0(u32, u32, u32, u32) -> bool
    ))
    .common()
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, case| {
        world(e);
        let pick = object(e, 0x100);
        let node = if case.word(0) & 1 != 0 {
            object(e, 0x40)
        } else {
            0
        };
        if node != 0 {
            let world_object = object(e, 0x40);
            stub(e, 0x0043_b610, 0x5000);
            stub(e, 0x006f_a820, world_object);
            stub(e, 0x004a_e6a0, 0x5200);
            stub(e, 0x0062_4070, u32::from(case.word(0) & 2 != 0));
        }
        vec![pick, node, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn picks_auto_water() {
    Diff::new(entry!(
        0x009c_5af0,
        projectile::projectile_pick_auto_water(Ptr<Projectile>, Ptr, Ptr) -> bool
    ))
    .common()
    .inputs(&[Input::F32])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        let pick = object(e, 0x100);
        let fraction = e.mem.alloc(4);
        let selector = case.f32(0).to_bits();
        stub(e, 0x008d_6f30, if selector & 1 != 0 { 0x5000 } else { 0 });
        stub(e, 0x0045_18e0, u32::from(selector & 2 != 0));
        stub_float(e, 0x0054_71e0, f64::from(case.f32(0)));
        e.register(0x0045_85f0, |e, a| {
            e.mem.set_f32(a[1] + 8, 10.0);
            Ret::default()
        });
        e.register(0x0045_87f0, |e, a| {
            e.mem.set_f32(a[1] + 8, -10.0);
            Ret::default()
        });
        e.register(0x0043_9ef0, |e, a| {
            for axis in [0, 4, 8] {
                let v = e.mem.f32(a[0] + axis) as f64 - e.mem.f32(a[2] + axis) as f64;
                e.mem.set_f32(a[1] + axis, v as f32);
            }
            a[1].into_ret()
        });
        vec![this.addr(), pick, fraction]
    })
    .max_cases(16)
    .run()
    .assert_same();
}

#[test]
fn changes_the_process_level() {
    Diff::new(entry!(
        0x009c_45d0,
        projectile::projectile_change_process_level(Ptr<Projectile>) -> bool
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        let process = object(e, 0x200);
        if case.word(0) & 1 != 0 {
            e.set(this, Projectile::pCurrentProcess, process);
            e.mem.set_u32(process + 0x28, case.word(0) & 3);
        }
        stub(
            e,
            0x7E00_0010,
            if case.word(0) & 4 != 0 { 0x9000 } else { 0 },
        );
        set_slot(e, this.addr(), 0x1d0, 0x7E00_0010);
        stub(e, 0x7E00_0020, u32::from(case.word(0) & 8 != 0));
        set_slot(e, this.addr(), 0x324, 0x7E00_0020);
        e.mem.set_u32(0x011c_3b3c, 0x5000);
        stub(e, 0x0045_11e0, u32::from(case.word(0) & 16 != 0));
        stub(e, 0x0046_9860, u32::from(case.word(0) & 32 != 0));
        vec![this.addr()]
    })
    .max_cases(64)
    .run()
    .assert_same();
}

#[test]
fn checks_for_a_wall_behind_the_shot() {
    Diff::new(entry!(
        0x009c_40c0,
        projectile::projectile_check_shot_behind_wall(Ptr<Projectile>) -> bool
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        let player = e.mem.u32(PLAYER);
        e.set(
            this,
            Projectile::pShooter,
            if case.word(0) & 1 != 0 { player } else { 0 },
        );
        e.register(0x0043_9ef0, |e, a| {
            for axis in [0, 4, 8] {
                let v = e.mem.f32(a[0] + axis) as f64 - e.mem.f32(a[2] + axis) as f64;
                e.mem.set_f32(a[1] + axis, v as f32);
            }
            a[1].into_ret()
        });
        // The eye and the projectile positions are real points.
        let own = point_object(e, [1.0, 2.0, 3.0]);
        answer(e, this.addr(), 0x1f4, own);
        let eye = point_object(e, [4.0, 5.0, 6.0]);
        answer(e, player, 0x1f4, eye);
        let filter = e.mem.alloc(4);
        stub(e, 0x0093_1ed0, filter);
        stub(e, 0x008d_6f30, 0x5000);
        let world = object(e, 0x40);
        stub(e, 0x0045_43c0, world);
        vec![this.addr()]
    })
    .max_cases(4)
    .run()
    .assert_same();
}

#[test]
fn arms_a_mine() {
    Diff::new(entry!(
        0x009c_43e0,
        projectile::fn_009c43e0(Ptr<Projectile>, u32, u32) -> bool
    ))
    .common()
    .inputs(&[Input::Word, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        e.set(this, Projectile::iFlags, case.word(0) & 0x200);
        e.set(
            this,
            Projectile::fExplosionTimer,
            if case.word(0) & 1 != 0 { f32::MAX } else { 1.0 },
        );
        let shooter = actor(e);
        e.set(
            this,
            Projectile::pShooter,
            if case.word(0) & 2 != 0 { shooter } else { 0 },
        );
        stub(e, GET_BASE_OBJECT, 0x6000);
        stub(e, 0x004f_df20, 1);
        stub(e, 0x0058_6150, 0x6100);
        stub(e, 0x0056_7790, 0x6200);
        stub(e, 0x0040_1170, 8);
        e.mem.set_u32(0x011c_ecdc + 4, 3);
        vec![this.addr(), 0x7000, case.word(1), case.word(2)]
    })
    .max_cases(16)
    .run()
    .assert_same();
}

#[test]
fn positions_the_projectiles_havok_body() {
    Diff::new(entry!(0x009be0a0, projectile::fn_009be0a0(Ptr<Projectile>)))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            let this = projectile(e);
            let process = object(e, 0x200);
            e.set(this, Projectile::pCurrentProcess, process);
            stub(e, 0x0045_cd60, 0);
            stub(e, 0x7E00_0010, 0x9000);
            set_slot(e, this.addr(), 0x1d0, 0x7E00_0010);
            stub(e, 0x008d_6f30, 0x5000);
            stub(e, 0x0045_43c0, 0x5100);
            e.set(this, Projectile::iFlags, case.word(0) & 0xC);
            vec![this.addr()]
        })
        .max_cases(8)
        .run()
        .assert_same();
}

#[test]
fn casts_a_segment_for_a_hit() {
    Diff::new(entry!(
        0x009c_0090,
        projectile::fn_009c0090(Ptr<Projectile>) -> bool
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        stub(e, GET_BASE_OBJECT, 0x6000);
        stub(e, 0x009b_af30, u32::from(case.word(0) & 1 != 0));
        stub(e, 0x006a_b360, 0x6100);
        stub(e, 0x0048_cee0, 1);
        stub(e, 0x008d_6f30, 0x6200);
        stub(e, 0x0045_43c0, 0x6300);
        stub(e, 0x0054_1c80, 0x6400);
        let phantom = object(e, 0x40);
        stub(e, 0x0062_86d0, phantom);
        e.register(0x009b_2e30, |e, a| {
            e.mem.set_u32(a[0] + 4, 1);
            Ret::default()
        });
        let record = e.mem.alloc(0x60);
        stub(e, 0x0062_6660, record);
        stub(e, 0x009b_2c90, 0x6600);
        stub(e, 0x004b_5820, 0x6700);
        stub(e, 0x0056_f930, 0x6800);
        stub(e, 0x004b_5950, 0x6900);
        stub(e, 0x004b_5a80, 0x6a00);
        stub(e, 0x0043_b4f0, 0x6b00);
        stub(e, 0x0043_b4d0, 0x17);
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn launches_a_projectile() {
    Diff::new(entry!(
        0x009bca60,
        projectile::fn_009bca60(Ptr, u32, u32, u32, u32, u32, u32, f32, f32, u32, u32, u8, u8, f32, f32, u32) -> Ptr<Projectile>
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0x10000, 0x20000, 0x40000, 0x100000])])
    .setup(|e, case| {
        world(e);
        let player = e.mem.u32(PLAYER);
        for constructor in [0x009b_7af0, 0x009b_4020, 0x0097_9070, 0x009a_b090, 0x009b_31f0] {
            e.register_double(constructor, |e, a| {
                let vt = vtable(e);
                e.mem.set_u32(a[0], vt);
                a[0].into_ret()
            });
        }
        stub(e, 0x004f_d4f0, case.word(0));
        stub_float(e, 0x0045_3700, 1.0);
        stub(e, 0x0096_6a00, 0);
        stub(e, 0x0044_6390, 0);
        stub(e, 0x005e_58f0, 0);
        stub(e, 0x0058_db10, 0);
        stub(e, 0x004c_0bf0, 0);
        stub(e, 0x004f_d3e0, 0);
        vec![
            0x6000,
            player,
            0,
            0,
            1,
            2,
            3,
            0.5f32.to_bits(),
            0.25f32.to_bits(),
            0x7000,
            0,
            0,
            0,
            0.5f32.to_bits(),
            0.25f32.to_bits(),
            0,
        ]
    })
    .max_cases(8)
    .run()
    .assert_same();
}

#[test]
fn runs_the_target_pick() {
    Diff::new(entry!(
        0x009c03f0,
        projectile::projectile_run_target_pick(Ptr<Projectile>) -> bool
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, _case| {
        world(e);
        let this = projectile(e);
        let point = e.mem.alloc(0xC);
        set_point(e, point, [1.0, 2.0, 3.0]);
        stub(e, 0x7E00_0010, point);
        set_slot(e, this.addr(), 0x1f4, 0x7E00_0010);
        stub(e, 0x008d_6f30, 0x5000);
        let world = object(e, 0x40);
        stub(e, 0x0045_43c0, world);
        let matrix = e.mem.alloc(0x24);
        stub(e, 0x0043_f8d0, matrix);
        stub(e, 0x00c6_6be0, 0);
        stub(e, 0x0054_1cb0, 0x5200);
        stub(e, 0x0097_9260, 0x4059_0000);
        stub(e, 0x0050_8070, 0x4000_0000);
        vec![this.addr()]
    })
    .max_cases(4)
    .run()
    .assert_same();
}

#[test]
fn ends_a_projectile() {
    Diff::new(entry!(0x009bc8f0, projectile::fn_009bc8f0(Ptr<Projectile>)))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            let this = projectile(e);
            e.mem.set_u32(0x011f_20b8 + 4, case.word(0) & 1);
            e.mem.set_u32(0x011c_3f2c, 0x3000);
            stub(e, 0x0046_9860, u32::from(case.word(0) & 2 != 0));
            stub(e, 0x0040_1170, if case.word(0) & 4 != 0 { 0x3E } else { 0 });
            vec![this.addr()]
        })
        .run()
        .assert_same();
}

#[test]
fn explosion_timer_test_of_the_base() {
    Diff::new(entry!(
        0x009bdf80,
        projectile::fn_009bdf80(Ptr<Projectile>) -> bool
    ))
    .common()
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        stub(e, GET_BASE_OBJECT, 0x6000);
        stub(e, 0x005d_e080, u32::from(case.word(0) & 1 != 0));
        stub(e, 0x0097_5300, u32::from(case.word(0) & 2 != 0));
        stub_float(
            e,
            0x0045_cd80,
            if case.word(0) & 4 != 0 { -1.0 } else { 1.0 },
        );
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn process_value_setters() {
    Diff::new(entry!(
        0x009bec10,
        projectile::fn_009bec10(Ptr<Projectile>, f32)
    ))
    .common()
    .inputs(&[Input::F32])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        e.set(this, Projectile::iFlags, case.f32(0).to_bits() & 0x80);
        vec![this.addr(), case.f32(0).to_bits()]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009bec50,
        projectile::fn_009bec50(Ptr<Projectile>, f32) -> bool
    ))
    .common()
    .inputs(&[Input::F32])
    .setup(|e, case| {
        world(e);
        let this = projectile(e);
        e.set(this, Projectile::iFlags, case.f32(0).to_bits() & 0x80);
        vec![this.addr(), case.f32(0).to_bits()]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x009bec90, projectile::fn_009bec90(Ptr<Projectile>)))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            let this = projectile(e);
            e.set(this, Projectile::iFlags, case.word(0) & 1);
            vec![this.addr()]
        })
        .run()
        .assert_same();
}
