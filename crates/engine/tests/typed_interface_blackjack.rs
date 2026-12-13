//! The differential tests of the blackjack menu's unit (`engine_typed::interface::blackjack_menu`):
//! every typed function against its translation (`engine-fallout-interface`'s
//! `units/fallout_interface/blackjackmenu.rs`), one Diff each, in the shared world of
//! `typed_interface/arena.rs` (an arena of objects whose words are zero, small numbers, floats,
//! vtables of logging stand-ins and pointers to later objects; the exe's data pages filled alike;
//! a logging stand-in at every address the native code still calls; the menu and its statics put
//! on the arena's objects per case). A callee that is a member of the interface family itself is
//! left out of the stand-ins, so its real typed body (or translation) runs, whichever is on.
//!
//! The file's own unit tests (in `engine-fallout-interface`) keep checking the behaviour on real
//! objects; these check that the native code does what the translation does, call for call and
//! write for write.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::interface;

#[path = "typed_interface/arena.rs"]
mod arena;
use arena::Arg;

/// Every address the native code calls by address (and the translations call): a logging stand-in
/// in each test's world, unless the interface family itself holds it.
const CALLEES: &[u32] = &[
    0x0040_1000,
    0x0040_1030,
    0x0040_37b0,
    0x0040_37d0,
    0x0040_3df0,
    0x0040_6d00,
    0x0040_6d30,
    0x0040_6f60,
    0x0040_8da0,
    0x0041_a250,
    0x0043_8170,
    0x0043_81b0,
    0x0043_b4a0,
    0x0043_c4b0,
    0x0043_d410,
    0x0043_d450,
    0x0044_1110,
    0x0044_7080,
    0x0044_a670,
    0x0045_0b80,
    0x0045_0f90,
    0x0045_3a70,
    0x0045_68c0,
    0x0045_a5e0,
    0x0045_c670,
    0x0045_cd60,
    0x0045_cec0,
    0x0047_02f0,
    0x0047_0470,
    0x0047_a520,
    0x0047_aab0,
    0x0047_b220,
    0x0048_1610,
    0x0048_1680,
    0x0048_18e0,
    0x0048_21a0,
    0x0048_2720,
    0x0048_3710,
    0x0048_fef0,
    0x004a_0fd0,
    0x004a_ae30,
    0x004b_7210,
    0x004b_7240,
    0x004b_c1f0,
    0x004d_5c60,
    0x0050_4e00,
    0x0050_4e40,
    0x0050_4e60,
    0x0050_8100,
    0x0055_9450,
    0x0057_2160,
    0x0057_5610,
    0x0058_6150,
    0x0059_bb30,
    0x005a_6260,
    0x005a_e3d0,
    0x005b_5e40,
    0x0060_c9c0,
    0x0063_17a0,
    0x0063_3c90,
    0x0066_29f0,
    0x0066_b0d0,
    0x0068_15c0,
    0x006e_5cc0,
    0x0070_0320,
    0x0070_52f0,
    0x0071_48c0,
    0x0072_6070,
    0x0073_16d0,
    0x0073_16f0,
    0x0073_ac90,
    0x007c_2180,
    0x007f_d640,
    0x0082_56d0,
    0x0082_5c00,
    0x0084_d030,
    0x0084_e3a0,
    0x008a_dcf0,
    0x008d_80e0,
    0x0090_5820,
    0x0091_4ae0,
    0x0094_4460,
    0x0096_9b20,
    0x0096_9b40,
    0x0096_9b80,
    0x0096_a2d0,
    0x00a0_11b0,
    0x00a0_1290,
    0x00a0_12d0,
    0x00a0_1350,
    0x00a0_1530,
    0x00a0_1b00,
    0x00a0_3c90,
    0x00a1_c520,
    0x00a1_d910,
    0x00a1_dc20,
    0x00a1_dc70,
    0x00a5_9c60,
    0x00a5_9d30,
    0x00a5_ecb0,
    0x00a6_d2d0,
    0x00aa_13e0,
    0x00ad_8830,
    0x00b5_ca70,
    0x00b5_d180,
    0x00b6_bee0,
    0x00b6_c0d0,
    0x00c4_f270,
    0x00c4_f2d0,
    0x00ec_5fce,
    0x00ec_62c0,
    0x00ec_658f,
    0x00ec_7d40,
    0x00fd_f054,
    0x00fd_f060,
];

/// The other families' typed functions this unit's code reaches through `typed_call!`: they go
/// by address in these tests (their stand-ins answer), and their own families' tests run them.
const OTHER_FAMILIES: &[u32] = &[
    0x0043_d450,
    0x0045_cd60,
    0x0055_9450,
    0x0068_15c0,
    0x0072_6070,
    0x0082_56d0,
    0x0084_e3a0,
];

/// The numbers of each argument's values, as `Input::Of` cases: the first `n` of them.
static INDEX: [u32; 24] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23,
];

/// The values of an argument, as `typed_interface/arena.rs` lists them.
fn values(arg: Arg) -> &'static [u32] {
    const PTRS: [u32; 3] = [
        arena::ARENA + 3 * arena::OBJECT,
        arena::ARENA + 40 * arena::OBJECT,
        0,
    ];
    const WORDS: [u32; 5] = [arena::ARENA + 5 * arena::OBJECT, 0, 1, 0x3eb, 0x7fff];
    const INTS: [u32; 8] = [0, 1, 2, 0x3e9, 0x3ef, 0x43c, 0x43d, 1000];
    const BYTES: [u32; 3] = [0, 1, 0xff];
    const F32S: [u32; 5] = [0x3f80_0000, 0xbf00_0000, 0, 0x7fc0_0000, 0x7149_f2ca];
    const SMALL: [u32; 8] = [0, 1, 2, 3, 4, 5, 0xa, 0xffff_ffff];
    const TILE_IDS: [u32; 13] = [
        0xffff_ffff,
        0,
        1,
        2,
        3,
        7,
        8,
        0x12,
        0x13,
        0x1f,
        0x20,
        0x3b,
        0x3c,
    ];
    const OBJECTS_ONE: [u32; 1] = [arena::ARENA + 3 * arena::OBJECT];
    match arg {
        Arg::Ptr => &PTRS,
        Arg::Word => &WORDS,
        Arg::Int => &INTS,
        Arg::Byte => &BYTES,
        Arg::F32 => &F32S,
        Arg::Small => &SMALL,
        Arg::TileId => &TILE_IDS,
        Arg::Object => &OBJECTS_ONE,
        _ => panic!("this file's tests use no such argument"),
    }
}

/// The tests' shared world: the arena of `typed_interface/arena.rs`, with the blackjack menu and
/// its statics put on its objects (`put`), and a stand-in at every callee that is not a member of
/// the interface family itself.
trait InBlackjackArena {
    /// The family named, the four seeds and `args`'s values as the cases plus `extra`'s for the
    /// menu's state, the world built with stand-ins at [`CALLEES`]; `max_calls` bounds one run.
    fn in_blackjack(
        self,
        args: &'static [Arg],
        extra: &'static [u32],
        put: fn(&mut Engine, u32),
        max_calls: usize,
    ) -> Diff;
}

impl InBlackjackArena for Diff {
    fn in_blackjack(
        self,
        args: &'static [Arg],
        extra: &'static [u32],
        put: fn(&mut Engine, u32),
        max_calls: usize,
    ) -> Diff {
        let mut inputs = vec![Input::Of(arena::SEEDS)];
        inputs.extend(args.iter().map(|a| Input::Of(&INDEX[..values(*a).len()])));
        inputs.push(Input::Of(extra));
        self.family(&engine_typed::interface::INTERFACE)
            .ignore_calls(IGNORED_IN_PLACE)
            .goes_by_address(OTHER_FAMILIES)
            .inputs(&inputs)
            .max_cases(24)
            .max_calls(max_calls)
            .setup(move |e, case| {
                let members: Vec<u32> = (engine_typed::interface::INTERFACE.funcs)()
                    .iter()
                    .map(|(addr, _)| *addr)
                    .collect();
                let kept: Vec<u32> = CALLEES
                    .iter()
                    .copied()
                    .filter(|addr| !members.contains(addr))
                    .collect();
                arena::world(e, case.word(0), &kept, &[]);
                put(e, case.word(1 + args.len()));
                args.iter()
                    .enumerate()
                    .map(|(i, a)| values(*a)[case.word(i + 1) as usize])
                    .collect()
            })
    }
}

/// The interface family's in-place callees, left out of the translation's calls (the family does
/// their work in its own body): every list, without the calls this unit itself makes, which stay
/// real calls on both sides. See `typed_interface/arena.rs`.
const IGNORED_IN_PLACE: &[u32] = &[
    0x004b_7210, // the manager singleton, answered in place by the interface unit
    0x0093_73f0, // the manager's ready byte, answered in place by the interface unit
    0x0057_dd70, // the camera's frustum tangent, answered in place by the camera set-up
    0x0070_9ac0, // the camera's unit scale, answered in place by the camera set-up
    0x0040_1170,
    0x0040_3970,
    0x0040_39a0,
    0x0040_39c0,
    0x0040_3a00,
    0x0040_3ba0,
    0x0040_3c60,
    0x0040_3c80,
    0x0040_3d30,
    0x0040_3e20,
    0x0040_3e60,
    0x0040_3ea0,
    0x0040_3ee0,
    0x0040_4730,
    0x0040_4920,
    0x0040_6d70,
    0x0040_6db0,
    0x0040_8b50,
    0x0040_8d60,
    0x0040_e210,
    0x0040_ebd0,
    0x0041_6870,
    0x0041_8900,
    0x0042_f5a0,
    0x0043_8220,
    0x0043_d4d0,
    0x0044_0da0,
    0x0044_ddc0,
    0x0044_edb0,
    0x0045_2dc0,
    0x0046_0140,
    0x0046_0fb0,
    0x0046_1150,
    0x0047_ee30,
    0x004a_4020,
    0x004a_8f20,
    0x004b_e180,
    0x004c_0bd0,
    0x004d_1360,
    0x004d_5e00,
    0x004d_c1f0,
    0x004d_c200,
    0x004d_e070,
    0x004d_e0c0,
    0x004d_e0d0,
    0x004e_a970,
    0x004f_adc0,
    0x004f_b070,
    0x004f_d380,
    0x004f_d3a0,
    0x004f_d3c0,
    0x004f_d400,
    0x0051_4450,
    0x0052_6ac0,
    0x0052_9ea0,
    0x0055_b980,
    0x0056_c7f0,
    0x0057_cbe0,
    0x0058_cba0,
    0x0059_e400,
    0x005a_5dc0,
    0x005a_60d0,
    0x005a_6150,
    0x005a_e380,
    0x005b_6f70,
    0x005b_d580,
    0x005b_d5b0,
    0x005b_d5c0,
    0x005c_bb50,
    0x005d_ef70,
    0x005e_3fa0,
    0x005e_3fc0,
    0x005e_c330,
    0x005f_5930,
    0x005f_65d0,
    0x0060_2170,
    0x0061_55c0,
    0x0064_4640,
    0x0064_7b70,
    0x0066_3b40,
    0x0066_3b60,
    0x0066_94e0,
    0x0067_1d10,
    0x0068_3520,
    0x006a_1b60,
    0x006e_6da0,
    0x006e_cd40,
    0x0070_37c0,
    0x0070_4370,
    0x0070_b8d0,
    0x0070_ed80,
    0x0070_ede0,
    0x0071_4d70,
    0x0071_4f00,
    0x0071_4f70,
    0x0071_6980,
    0x0071_7e50,
    0x0077_00d0,
    0x0077_32b0,
    0x0078_24b0,
    0x007a_1950,
    0x007a_62e0,
    0x007a_f430,
    0x007b_5370,
    0x007f_df30,
    0x0081_0fd0,
    0x0083_3c20,
    0x0084_3150,
    0x0087_4480,
    0x0087_7720,
    0x008d_6f30,
    0x008d_8520,
    0x008d_f040,
    0x0093_73f0,
    0x0096_11e0,
    0x0096_6a50,
    0x0097_4d90,
    0x0097_ae90,
    0x0098_2bc0,
    0x0098_4f60,
    0x009b_4440,
    0x009b_7010,
    0x009b_df60,
    0x009c_1a50,
    0x009c_8640,
    0x00a1_c4a0,
    0x00a7_1b70,
    0x00ec_61c0,
];

/// Puts the blackjack menu and its statics on the arena's objects, with small counts and bets,
/// and gives the callees whose answers drive loops a short answer: `value` is the menu's state
/// (or whatever the test's extra input means).
fn put_blackjack(e: &mut Engine, value: u32) {
    let me = arena::object(3);
    e.mem.set_u32(0x011d_9050, me); // the menu singleton
    e.mem.set_u32(0x011d_9054, arena::object(4)); // the bet record
    e.mem.set_u32(0x011d_9058, arena::object(5)); // the casino
    e.mem.set_u32(0x011d_9044, 0x40); // the label trait id
    e.mem.set_u32(0x011d_9048, 0x41); // the value trait id
    e.mem.set_u32(0x011d_9098, arena::object(6)); // the table model holder
    e.mem.set_u32(0x011d_90bc, arena::object(7)); // the camera holder
    e.mem.set_u32(0x011c_3b3c, arena::object(8)); // the model loader
    e.mem.set_u32(0x011d_ea10, arena::object(9)); // the texture manager
    e.mem.set_u32(0x011d_ea3c, arena::object(10)); // the player
    e.mem.set_u32(0x0119_fe40, 2); // the minimum bet
    e.mem.set_u32(0x0119_fe3c, 500); // the maximum bet
    e.mem.set_u32(0x011d_8a80, arena::object(12)); // the interface manager singleton
    e.mem.set_u32(0x011d_90f0, 1); // the idle object already made
    e.mem.set_u32(0x011d_90e4, arena::object(11));
    for at in [0x011d_90e0u32, 0x011d_90dc, 0x011d_90d8] {
        e.mem.set_u32(at, 0);
    }
    // The menu's fields: a small state, one deck, small counts and bets, empty hands.
    e.mem.set_u32(me + 0x28, value & 0xf);
    e.mem.set_u32(me + 0x7c, 1);
    e.mem.set_i32(me + 0x68, 7);
    e.mem.set_i32(me + 0x6c, 10);
    e.mem.set_i32(me + 0x70, 5);
    e.mem.set_i32(me + 0x74, 100);
    e.mem.set_u32(me + 0xd9c, 1);
    e.mem.set_u32(me + 0xda0, 10);
    e.mem.set_u8(me + 0xdac, 0);
    for i in 0..3 {
        e.mem.set_u32(me + 0x84 + 4 * i, 1);
        e.mem.set_u32(me + 0xd90 + 4 * i, 0);
    }
    // The casino data the deck loop reads: one deck, no shuffle, a small limit.
    let data = arena::object(50);
    e.mem.set_u32(data + 4, 0x3fc0_0000); // 1.5f
    e.mem.set_u32(data, 0x3e80_0000); // 0.25f
    e.mem.set_u32(data + 0x24, 1);
    e.mem.set_u8(data + 0x34, 0);
    e.mem.set_i32(data + 0x28, 1000);
    e.register_double(0x0050_4e60, move |_, _| data.into_ret());
    // A short name, so the path loops that scan for a dot or a backslash end.
    e.register_double(0x0044_a670, |_, _| 4u32.into_ret());
    // A card index below the cards left, so a deck access stays in the arena.
    e.register_double(0x0094_4460, |_, words| (words[1] / 2).into_ret());
    // The manager singleton and its ready byte, as the interface unit answers them in place.
    e.register_double(0x004b_7210, |e, _| e.mem.u32(0x011d_8a80).into_ret());
    e.register_double(0x0093_73f0, |e, _| {
        let manager = e.mem.u32(0x011d_8a80);
        u32::from(manager != 0 && e.mem.u8(manager) != 0).into_ret()
    });
    // A path with a folder, a card name and a dot, copied into the buffers the code scans.
    e.register_double(0x0040_6d30, |e, words| {
        let (dest, cap) = (words[0], words[1]);
        for (i, byte) in b"a\\b\\folder\\card_x\0".iter().enumerate() {
            if (i as u32) < cap {
                e.mem.set_u8(dest.wrapping_add(i as u32), *byte);
            }
        }
        Ret::default()
    });
    // A real first-of-set search on the copied text, so the scan loops end. The set is the
    // exe's backslash string, which the world's data pages don't hold.
    e.register_double(0x0048_12f0, |e, words| {
        let (text, set) = (words[0], words[1]);
        let wanted = if set == 0x0101_3444 {
            b'\\'
        } else {
            e.mem.u8(set)
        };
        let mut p = text;
        while p != 0 && e.mem.u8(p) != 0 {
            if e.mem.u8(p) == wanted {
                return p.into_ret();
            }
            p = p.wrapping_add(1);
        }
        0u32.into_ret()
    });
}

#[test]
fn blackjack_unnamed_00733fd0_diff() {
    Diff::new(entry!(
        0x00733fd0,
        interface::blackjack_menu::fn_00733fd0(Ptr, f32)
    ))
    .in_blackjack(&[Arg::Object, Arg::F32], &[0], put_blackjack, 400)
    .run()
    .assert_same();
}

#[test]
fn blackjack_unnamed_00731710_diff() {
    Diff::new(entry!(
        0x00731710,
        interface::blackjack_menu::fn_00731710(Ptr) -> Ptr
    ))
    .in_blackjack(&[Arg::Object], &[0], put_blackjack, 400)
    .run()
    .assert_same();
}

#[test]
fn blackjack_get_class_diff() {
    Diff::new(entry!(
        0x00731790,
        interface::blackjack_menu::black_jack_menu_get_class(Ptr) -> u32
    ))
    .in_blackjack(&[Arg::Object], &[0], put_blackjack, 400)
    .run()
    .assert_same();
}

#[test]
fn blackjack_attach_tile_by_id_diff() {
    Diff::new(entry!(
        0x007317a0,
        interface::blackjack_menu::black_jack_menu_attach_tile_by_id(Ptr, i32, u32)
    ))
    .in_blackjack(
        &[Arg::Object, Arg::TileId, Arg::Word],
        &[0],
        put_blackjack,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn blackjack_scalar_deleting_destructor_diff() {
    Diff::new(entry!(
        0x007317d0,
        interface::blackjack_menu::black_jack_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .in_blackjack(&[Arg::Object, Arg::Word], &[0], put_blackjack, 800)
    .run()
    .assert_same();
}

#[test]
fn blackjack_unnamed_00731d30_diff() {
    Diff::new(entry!(0x00731d30, interface::blackjack_menu::fn_00731d30()))
        .in_blackjack(&[], &[0], put_blackjack, 400)
        .run()
        .assert_same();
}

#[test]
fn blackjack_unnamed_007324f0_diff() {
    Diff::new(entry!(
        0x007324f0,
        interface::blackjack_menu::fn_007324f0(Ptr, u32) -> Ptr
    ))
    .in_blackjack(&[Arg::Object, Arg::Ptr], &[0], put_blackjack, 400)
    .run()
    .assert_same();
}

#[test]
fn blackjack_unnamed_00733f50_diff() {
    Diff::new(entry!(
        0x00733f50,
        interface::blackjack_menu::fn_00733f50(Ptr) -> Ptr
    ))
    .in_blackjack(&[Arg::Object], &[0], put_blackjack, 400)
    .run()
    .assert_same();
}

#[test]
fn blackjack_unnamed_00733f80_diff() {
    Diff::new(entry!(
        0x00733f80,
        interface::blackjack_menu::fn_00733f80() -> u32
    ))
    .in_blackjack(&[], &[0], put_blackjack, 400)
    .run()
    .assert_same();
}

#[test]
fn blackjack_unnamed_00733f90_diff() {
    Diff::new(entry!(
        0x00733f90,
        interface::blackjack_menu::fn_00733f90(Ptr) -> bool
    ))
    .in_blackjack(&[Arg::Object], &[0], put_blackjack, 400)
    .run()
    .assert_same();
}

#[test]
fn blackjack_unnamed_00734d30_diff() {
    Diff::new(entry!(
        0x00734d30,
        interface::blackjack_menu::fn_00734d30(Ptr, u32) -> bool
    ))
    .in_blackjack(&[Arg::Object, Arg::Word], &[0], put_blackjack, 400)
    .run()
    .assert_same();
}

#[test]
fn blackjack_unnamed_00734d50_diff() {
    Diff::new(entry!(
        0x00734d50,
        interface::blackjack_menu::fn_00734d50(Ptr, u32, u8)
    ))
    .in_blackjack(
        &[Arg::Object, Arg::Word, Arg::Byte],
        &[0],
        put_blackjack,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn blackjack_unnamed_00737e30_diff() {
    Diff::new(entry!(
        0x00737e30,
        interface::blackjack_menu::fn_00737e30(Ptr) -> u32
    ))
    .in_blackjack(&[Arg::Object], &[0], put_blackjack, 400)
    .run()
    .assert_same();
}

#[test]
fn blackjack_set_tile_text_alpha_diff() {
    Diff::new(entry!(
        0x00738c30,
        interface::blackjack_menu::black_jack_menu_set_tile_text_alpha(Ptr, i32, f32)
    ))
    .in_blackjack(
        &[Arg::Object, Arg::TileId, Arg::F32],
        &[0],
        put_blackjack,
        800,
    )
    .run()
    .assert_same();
}

#[test]
fn blackjack_unnamed_00738fb0_diff() {
    Diff::new(entry!(
        0x00738fb0,
        interface::blackjack_menu::fn_00738fb0(Ptr, i32) -> i32
    ))
    .in_blackjack(&[Arg::Object, Arg::Int], &[0], put_blackjack, 400)
    .run()
    .assert_same();
}

#[test]
fn blackjack_unnamed_00738ff0_diff() {
    Diff::new(entry!(
        0x00738ff0,
        interface::blackjack_menu::fn_00738ff0(Ptr, u32) -> i32
    ))
    .in_blackjack(&[Arg::Object, Arg::Word], &[0], put_blackjack, 800)
    .run()
    .assert_same();
}

#[test]
fn blackjack_unnamed_007395a0_diff() {
    Diff::new(entry!(
        0x007395a0,
        interface::blackjack_menu::fn_007395a0(Ptr) -> bool
    ))
    .in_blackjack(&[Arg::Object], &[0], put_blackjack, 800)
    .run()
    .assert_same();
}

#[test]
fn blackjack_unnamed_00739650_diff() {
    Diff::new(entry!(
        0x00739650,
        interface::blackjack_menu::fn_00739650(Ptr, u8) -> bool
    ))
    .in_blackjack(&[Arg::Object, Arg::Byte], &[0], put_blackjack, 400)
    .run()
    .assert_same();
}

#[test]
fn blackjack_unnamed_00739970_diff() {
    Diff::new(entry!(
        0x00739970,
        interface::blackjack_menu::fn_00739970(Ptr, u8)
    ))
    .in_blackjack(&[Arg::Object, Arg::Byte], &[0], put_blackjack, 400)
    .run()
    .assert_same();
}

#[test]
fn blackjack_unnamed_007399d0_diff() {
    Diff::new(entry!(
        0x007399d0,
        interface::blackjack_menu::fn_007399d0(Ptr)
    ))
    .in_blackjack(&[Arg::Object], &[0], put_blackjack, 400)
    .run()
    .assert_same();
}

#[test]
fn blackjack_unnamed_007399f0_diff() {
    Diff::new(entry!(
        0x007399f0,
        interface::blackjack_menu::fn_007399f0(Ptr)
    ))
    .in_blackjack(&[Arg::Object], &[0], put_blackjack, 800)
    .run()
    .assert_same();
}

#[test]
fn blackjack_unnamed_00739ad0_diff() {
    Diff::new(entry!(
        0x00739ad0,
        interface::blackjack_menu::fn_00739ad0(Ptr)
    ))
    .in_blackjack(&[Arg::Object], &[0], put_blackjack, 400)
    .run()
    .assert_same();
}

#[test]
fn blackjack_unnamed_0073ab40_diff() {
    Diff::new(entry!(
        0x0073ab40,
        interface::blackjack_menu::fn_0073ab40(Ptr)
    ))
    .in_blackjack(&[Arg::Object], &[0], put_blackjack, 800)
    .run()
    .assert_same();
}

#[test]
fn blackjack_set_bet_chips_diff() {
    Diff::new(entry!(
        0x00739b30,
        interface::blackjack_menu::black_jack_menu_set_bet_chips(Ptr)
    ))
    .in_blackjack(&[Arg::Object], &[0], put_blackjack, 2000)
    .run()
    .assert_same();
}

#[test]
fn blackjack_prepare_3d_elements_diff() {
    Diff::new(entry!(
        0x00732540,
        interface::blackjack_menu::black_jack_menu_prepare_3d_elements(Ptr)
    ))
    .in_blackjack(&[Arg::Object], &[0], put_blackjack, 5000)
    .run()
    .assert_same();
}

#[test]
fn blackjack_create_diff() {
    Diff::new(entry!(
        0x00733630,
        interface::blackjack_menu::black_jack_menu_create(u32, u32, u32, i32) -> u32
    ))
    .in_blackjack(
        &[Arg::Word, Arg::Word, Arg::Word, Arg::Int],
        &[0],
        put_blackjack,
        5000,
    )
    .family_with_doubles(&engine_typed::scene::SCENE)
    .run()
    .assert_same();
}

#[test]
fn blackjack_do_click_diff() {
    Diff::new(entry!(
        0x00733ff0,
        interface::blackjack_menu::black_jack_menu_do_click(Ptr, i32, u32)
    ))
    .in_blackjack(
        &[Arg::Object, Arg::Int, Arg::Word],
        &[0, 3, 4, 5, 6, 7, 8, 9, 0xa, 0xb, 0xc, 0xd],
        put_blackjack,
        5000,
    )
    .run()
    .assert_same();
}

#[test]
fn blackjack_do_idle_diff() {
    Diff::new(entry!(
        0x00734db0,
        interface::blackjack_menu::black_jack_menu_do_idle(Ptr)
    ))
    .in_blackjack(
        &[Arg::Object],
        &[1, 2, 3, 4, 7, 8, 9, 0xa, 0xb, 0xc, 0xd],
        put_blackjack,
        5000,
    )
    .run()
    .assert_same();
}

#[test]
fn blackjack_unnamed_00731800_diff() {
    Diff::new(entry!(
        0x00731800,
        interface::blackjack_menu::fn_00731800(Ptr)
    ))
    .in_blackjack(&[Arg::Object], &[0], put_blackjack, 2000)
    .run()
    .assert_same();
}

#[test]
fn blackjack_unnamed_00733500_diff() {
    Diff::new(entry!(0x00733500, interface::blackjack_menu::fn_00733500()))
        .in_blackjack(&[], &[0], put_blackjack, 800)
        .run()
        .assert_same();
}

#[test]
fn blackjack_unnamed_00737e50_diff() {
    Diff::new(entry!(
        0x00737e50,
        interface::blackjack_menu::fn_00737e50(Ptr)
    ))
    .in_blackjack(&[Arg::Object], &[0], put_blackjack, 2000)
    .run()
    .assert_same();
}

#[test]
fn blackjack_unnamed_00738270_diff() {
    Diff::new(entry!(
        0x00738270,
        interface::blackjack_menu::fn_00738270(Ptr)
    ))
    .in_blackjack(&[Arg::Object], &[0], put_blackjack, 2000)
    .run()
    .assert_same();
}

#[test]
fn blackjack_set_bet_tiles_diff() {
    Diff::new(entry!(
        0x00738cc0,
        interface::blackjack_menu::black_jack_menu_set_bet_tiles(u8)
    ))
    .in_blackjack(&[Arg::Byte], &[0], put_blackjack, 800)
    .run()
    .assert_same();
}

#[test]
fn blackjack_unnamed_007393f0_diff() {
    Diff::new(entry!(
        0x007393f0,
        interface::blackjack_menu::fn_007393f0(Ptr) -> i32
    ))
    .in_blackjack(&[Arg::Object], &[0], put_blackjack, 2000)
    .run()
    .assert_same();
}

#[test]
fn blackjack_unnamed_00739090_diff() {
    Diff::new(entry!(
        0x00739090,
        interface::blackjack_menu::fn_00739090(Ptr, u32, u8, u8) -> u32
    ))
    .in_blackjack(
        &[Arg::Object, Arg::Word, Arg::Byte, Arg::Byte],
        &[0],
        put_blackjack,
        1000,
    )
    .run()
    .assert_same();
}

#[test]
fn blackjack_swap_card_textures_diff() {
    Diff::new(entry!(
        0x007396e0,
        interface::blackjack_menu::black_jack_menu_swap_card_textures(Ptr, i32, i32, u32)
    ))
    .in_blackjack(
        &[Arg::Object, Arg::Int, Arg::Small, Arg::Ptr],
        &[0],
        put_blackjack,
        1000,
    )
    .run()
    .assert_same();
}

#[test]
fn blackjack_init_casino_data_diff() {
    Diff::new(entry!(
        0x00731d70,
        interface::blackjack_menu::black_jack_menu_init_casino_data(Ptr) -> bool
    ))
    .in_blackjack(&[Arg::Object], &[0], put_blackjack, 5000)
    .run()
    .assert_same();
}

#[test]
fn blackjack_update_tile_alpha_diff() {
    Diff::new(entry!(
        0x00738560,
        interface::blackjack_menu::black_jack_menu_update_tile_alpha(Ptr, i32)
    ))
    .in_blackjack(&[Arg::Object, Arg::TileId], &[0], put_blackjack, 2000)
    .run()
    .assert_same();
}
