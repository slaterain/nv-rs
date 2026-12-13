//! The differential tests of the caravan menu's unit (`engine_typed::interface::caravan_menu`):
//! every typed function against its translation (`engine-fallout-interface`'s
//! `units/fallout_interface/caravanmenu.rs`), one Diff each, in the shared world of
//! `typed_interface/arena.rs` (an arena of objects whose words are zero, small numbers, floats,
//! vtables of logging stand-ins and pointers to later objects; the exe's data pages filled alike;
//! a logging stand-in at every address the native code still calls; the menu and its statics put
//! on the arena's objects per case). A callee that is a member of the interface family itself is
//! left out of the stand-ins, so its real typed body (or translation) runs, whichever is on.
//!
//! The files' own unit tests (in `engine-fallout-interface`) keep checking the behaviour on real
//! objects; these check that the native code does what the translation does, call for call and
//! write for write.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::interface;
use engine_typed::interface::caravan_menu::CaravanMenu;

#[path = "typed_interface/arena.rs"]
mod arena;

/// Every address the native code calls by address (and the translations call): a logging stand-in
/// in each test's world, unless the interface family itself holds it.
const CALLEES: &[u32] = &[
    0x0052_6ae0,
    0x00b5_ca70,
    0x0045_0b80,
    0x0084_d030,
    0x0043_fa80,
    0x006a_9540,
    0x009a_4320,
    0x0040_1000,
    0x0096_a2d0,
    0x00a0_0940,
    0x00ec_782f,
    0x0069_4de0,
    0x00a1_c4a0,
    0x0066_b0d0,
    0x0045_0f90,
    0x0040_6d30,
    0x0050_3650,
    0x0045_68c0,
    0x0045_cec0,
    0x0063_3c90,
    0x0044_1110,
    0x00a5_9d30,
    0x004b_7210,
    0x004b_7240,
    0x0040_8da0,
    0x0050_d100,
    0x0071_7de0,
    0x0070_3e80,
    0x0040_1030,
    0x0040_1170,
    0x0040_36b0,
    0x0040_6d00,
    0x0040_fbe0,
    0x0043_8170,
    0x0043_81b0,
    0x0043_ac90,
    0x0043_c490,
    0x0043_d410,
    0x0044_ddc0,
    0x0046_f310,
    0x0047_0470,
    0x0047_a520,
    0x0047_aab0,
    0x0048_e8a0,
    0x004a_8f20,
    0x004a_ae30,
    0x0066_ef50,
    0x004b_71d0,
    0x004b_c1f0,
    0x004c_b320,
    0x0055_9450,
    0x0059_ae10,
    0x005a_e380,
    0x005a_e3d0,
    0x0063_17a0,
    0x0064_7b70,
    0x0068_15c0,
    0x006a_7ad0,
    0x006a_b360,
    0x006b_3eb0,
    0x006e_2b50,
    0x0070_0320,
    0x0070_2450,
    0x0070_3fa0,
    0x0071_5d40,
    0x0072_6070,
    0x0072_9970,
    0x0072_ba80,
    0x007b_52d0,
    0x007c_b2e0,
    0x0084_54f0,
    0x0087_7720,
    0x008d_80e0,
    0x0094_4460,
    0x00a0_9030,
    0x00a0_11b0,
    0x00a0_1290,
    0x00a0_12d0,
    0x00a2_53d0,
    0x00a5_9c60,
    0x00a5_c570,
    0x00a5_d680,
    0x00a6_d2d0,
    0x00ec_62c0,
    0x0040_3df0,
    0x0045_3a70,
    0x0046_f640,
    0x0048_1610,
    0x0048_1680,
    0x0048_18e0,
    0x0048_21a0,
    0x0048_3710,
    0x0048_39c0,
    0x004b_c550,
    0x004b_c5f0,
    0x004d_5c60,
    0x0071_5c60,
    0x007a_f430,
    0x0089_1d70,
    0x00a0_1350,
    0x00a0_3da0,
    0x00a0_7530,
    0x00ad_7550,
    0x00ad_8830,
    0x0045_a5e0,
    0x0045_3470,
    0x0046_faf0,
    0x0047_02f0,
    0x004a_9130,
    0x0057_2160,
    0x006f_2270,
    0x007a_2ca0,
    0x00a1_c520,
    0x00a1_f810,
    0x00a1_f8a0,
    0x00b5_d180,
    0x0043_c4b0,
    0x0071_48c0,
    0x00c4_f270,
    0x0070_9d50,
    0x007f_d640,
    0x00c4_f2d0,
    0x004a_0c90,
    0x0043_f8d0,
    0x0044_0460,
    0x0043_d450,
    0x0055_d520,
    0x0044_a670,
    0x00a0_8b20,
    0x0044_7080,
    0x0058_6150,
    0x00a0_1b00,
    0x00a0_3c90,
    0x0059_bb30,
    0x00a1_dc70,
    0x005b_5e40,
    0x00a0_1530,
    0x00a0_1860,
    0x00a1_dc20,
    0x0048_3a00,
    0x0071_8840,
    0x0071_85e0,
    0x004c_69f0,
    0x0070_52f0,
    0x00aa_13e0,
    0x00a5_ecb0,
    0x007c_2180,
    0x0048_fef0,
    0x00ec_5fce,
    0x00fd_f1c0,
    0x00fd_f1c4,
];

/// The interface family's in-place callees, left out of the translation's calls: the native code
/// reads their words itself. The doubles in [`put_caravan`] answer as the in-place reads would.
const IGNORED_IN_PLACE: &[u32] = &[
    0x004b_7210, // the manager singleton
    0x0093_73f0, // the manager's ready byte
    0x0071_4f00, // the enter stack's top
    0x004d_e070, // the renderer flag byte
    0x0070_9ac0, // the camera's unit scale
    0x004d_e0c0, // the renderer's width
    0x004d_e0d0, // the renderer's height
    0x0040_3e20, // the field-of-view setting's float
    0x00a7_1b70, // NiFrustum's constructor
    0x0057_dd70, // the frustum's tangent: its x87 argument is a register number, kept differently
];

/// [`put_caravan`], with the results menu active: `UpdateTileAlpha`'s -1 index resolves to 3.
fn put_caravan_results(e: &mut Engine, value: u32) {
    put_caravan(e, value);
    e.mem.set_u32(arena::object(3) + 0x28, 3);
}

/// The caravan unit's functions the translation reaches with a plain Rust call (the whole batch,
/// converted or not): their calls are left out of the typed version's, as the translation's plain
/// calls aren't logged.
const PLAIN: &[u32] = &[
    0x0073_b730,
    0x0073_b7e0,
    0x0073_bab0,
    0x0073_bb10,
    0x0073_bb30,
    0x0073_bb40,
    0x0073_bb70,
    0x0073_bba0,
    0x0073_ca50,
    0x0073_cb80,
    0x0073_cba0,
    0x0073_cbc0,
    0x0073_cbe0,
    0x0073_cbf0,
    0x0073_ced0,
    0x0073_d020,
    0x0073_d650,
    0x0073_d850,
    0x0073_ea90,
    0x0074_08d0,
    0x0074_0900,
    0x0074_0920,
    0x0074_0940,
    0x0074_0960,
    0x0074_0e50,
    0x0074_0e70,
    0x0074_0e90,
    0x0074_0eb0,
    0x0074_0ed0,
    0x0074_0ef0,
    0x0074_0f10,
    0x0074_0f30,
    0x0074_1060,
    0x0074_14c0,
    0x0074_1500,
    0x0074_7d00,
    0x0074_7d30,
    0x0074_90e0,
    0x0074_92f0,
    0x0074_9360,
    0x0074_9560,
    0x0074_9740,
    0x0074_9a40,
    0x0074_a000,
    0x0074_a090,
    0x0074_a270,
    0x0074_a2c0,
    0x0074_af70,
    0x0074_b700,
    0x0074_cc70,
    0x0074_d190,
    0x0074_d730,
    0x0074_df90,
    0x0074_e220,
    0x0074_e480,
    0x0074_e6d0,
    0x0074_ecb0,
    0x0074_ed40,
    0x0074_edd0,
    0x0074_ee70,
    0x0074_f360,
    0x0074_f600,
    0x0074_f6c0,
    0x0074_f9b0,
    0x0074_fc00,
    0x0074_fdc0,
    0x0075_2cb0,
    0x0075_2d40,
    0x0075_2df0,
    0x0075_2e20,
    0x0075_3070,
    0x0075_30a0,
    0x0075_30c0,
    0x0075_30f0,
    0x0075_3110,
    0x0075_3140,
    0x0075_3180,
    0x0075_31b0,
    0x0075_31e0,
    0x0075_3210,
];

/// The other families' typed functions this unit's code reaches through `typed_call!`: they go
/// by address in these tests (their stand-ins answer), and their own families' tests run them.
const OTHER_FAMILIES: &[u32] = &[
    0x0040_4eb0,
    0x0040_4ee0,
    0x0082_56d0,
    0x0040_36b0,
    0x0040_fbe0,
    0x0043_d410,
    0x0044_ddc0,
    0x004b_71d0,
    0x0055_9450,
    0x0063_17a0,
    0x0068_15c0,
    0x006a_7ad0,
    0x006a_b360,
    0x006b_3eb0,
    0x0070_0320,
    0x0072_6070,
    0x007b_52d0,
    0x0084_54f0,
    0x0087_7720,
    0x00a0_11b0,
    0x00a0_1290,
    0x00a0_12d0,
    0x00a5_9c60,
    0x00a5_c570,
    0x00ec_62c0,
    0x007a_f430,
    0x0045_a5e0,
    0x0045_3470,
    0x0063_3c90,
    0x004a_0fd0,
    0x0066_29f0,
    0x00b6_c0d0,
    0x0066_b0d0,
    0x0045_cec0,
    0x00b5_d180,
    0x006a_9540,
    0x0043_f8d0,
    0x0044_0460,
    0x0043_d450,
    0x0044_a670,
    0x00a0_8b20,
    0x00a0_1350,
    0x0040_3df0,
    0x0044_1110,
    0x0045_0b80,
    0x0045_0f90,
    0x0045_68c0,
    0x0045_c670,
    0x004b_7210,
    0x0084_d030,
    0x00a5_9d30,
    0x00b5_ca70,
];

/// The numbers of each argument's values, as `Input::Of` cases: the first `n` of them.
static INDEX: [u32; 24] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23,
];

/// What a parameter of these tests takes.
#[derive(Clone, Copy)]
enum Arg {
    /// An object, another one, or null.
    Ptr,
    /// An object, null, 1, a menu id, 0x7fff.
    Word,
    /// Small numbers and the click ids the caravan menu tells apart.
    Int,
    /// 0, 1, 0xff.
    Byte,
    /// Small numbers (a group, an index, a track, a row): 0 to 5, 10 and -1.
    Small,
    /// The keys `DoKey` maps or keeps.
    Key,
    /// Tile ids of `UpdateTileAlpha` that don't recurse into it: every button branch.
    TileAlpha,
    /// A tile, track or row index inside the menu's 0x33 tiles and seven tracks: 0 to 6.
    TileIndex,
    /// The singleton menu itself, or null: a `this` whose fields `put_caravan` sets.
    Menu,
}

const PTRS: [u32; 3] = [
    arena::ARENA + 3 * arena::OBJECT,
    arena::ARENA + 40 * arena::OBJECT,
    0,
];
const WORDS: [u32; 5] = [arena::ARENA + 5 * arena::OBJECT, 0, 1, 0x3eb, 0x7fff];
const INTS: [u32; 10] = [0, 1, 2, 0xf, 0x10, 0x15, 0x1a, 0x43b, 0x43c, 0xffff_ffff];
const BYTES: [u32; 3] = [0, 1, 0xff];
const SMALL: [u32; 8] = [0, 1, 2, 3, 4, 5, 0xa, 0xffff_ffff];
const TILE_ALPHA: [u32; 16] = [
    7,
    8,
    9,
    0xa,
    0xb,
    0xc,
    0xd,
    0xe,
    0x13,
    0x14,
    0x15,
    0x16,
    0x24,
    0x25,
    0x43b,
    0xffff_ffff,
];
const TILE_INDEX: [u32; 7] = [0, 1, 2, 3, 4, 5, 6];
const MENUS: [u32; 2] = [arena::ARENA + 3 * arena::OBJECT, 0];
const KEYS: [u32; 18] = [
    0,
    0x20,
    0x41,
    0x45,
    0x65,
    0x46,
    0x66,
    0x51,
    0x71,
    0x52,
    0x72,
    0x53,
    0x73,
    0x57,
    0x77,
    0x61,
    0x8000_0001,
    0x8000_0004,
];

/// The values of an argument.
fn values(arg: Arg) -> &'static [u32] {
    match arg {
        Arg::Ptr => &PTRS,
        Arg::Word => &WORDS,
        Arg::Int => &INTS,
        Arg::Byte => &BYTES,
        Arg::Small => &SMALL,
        Arg::Key => &KEYS,
        Arg::TileAlpha => &TILE_ALPHA,
        Arg::TileIndex => &TILE_INDEX,
        Arg::Menu => &MENUS,
    }
}

/// Puts the caravan menu and its statics on the arena's objects, with small counts and states,
/// so each branch is reached: `value` picks the menu's state, the flags and the array sizes.
fn put_caravan(e: &mut Engine, value: u32) {
    let me = arena::object(3);
    e.mem.set_u32(0x011d_917c, me); // the menu singleton
    e.mem.set_u32(0x011d_9170, 0x40); // the _current_value trait id
    e.mem.set_u32(0x011d_9174, 0x41); // the _Value trait id
    e.mem.set_u32(0x011d_916c, 0x42); // the _x trait id
    e.mem.set_u32(0x011d_9180, arena::object(4)); // pim
    e.mem.set_u32(0x011d_ea3c, arena::object(5)); // the player
    e.mem.set_u32(0x011d_ea0c, arena::object(6)); // the controls owner
    e.mem.set_u32(me + 0x28, value % 4); // eActiveMenu
    e.mem.set_u32(me + 0x2c, (value / 4) % 0x18); // eGameState
    e.mem.set_u32(me + 0xe74, value); // iFlags
    e.mem.set_u8(me + 0xe78, (value & 1) as u8);
    e.mem.set_u32(me + 0xe6c, arena::object(7)); // the cursors
    e.mem.set_u32(me + 0xe70, arena::object(8));
    // The tiles: all set, but one when the value is odd (so the all-tiles check fails too).
    for i in 0..0x33u32 {
        let set = !(value % 2 == 1 && i == value % 0x33);
        e.mem.set_u32(
            me + 0x30 + 4 * i,
            if set { arena::object(10 + i % 16) } else { 0 },
        );
    }
    // The deck array and each card track: a short size, so the loops end.
    e.mem.set_u32(me + 0xa6c + 8, value % 3);
    for track in 0..7u32 {
        for row in 0..7u32 {
            let array = me + 0xb44 + track * 0x70 + row * 0x10;
            e.mem.set_u32(array + 4, arena::object(40 + row));
            e.mem.set_u32(array + 8, (value + track + row) % 3);
        }
    }
    // The track geometry's seven objects per track.
    for i in 0..49u32 {
        e.mem
            .set_u32(me + 0x198 + 4 * i, arena::object(60 + i % 16));
    }
    // A list to walk (0074a000): its node chain ends at the first node.
    let tile = arena::object(10);
    e.mem.set_u32(me + 0x30 + 4 * (value % 0x33), tile);
    e.mem.set_u32(tile + 4, arena::object(80));
    e.mem.set_u32(arena::object(80), 0);
    // The card list count of the deck: a short list.
    e.register_double(0x005a_e380, |_, _| 0u32.into_ret());
    // An array's size is its word +8, and its elements start at the word +4: the arrays the
    // world didn't set up read a generated word, and a walk of those would run to the budget.
    e.register_double(0x0044_ddc0, |e, words| {
        let size = e.mem.u32(words[0].wrapping_add(8));
        if size <= 0x100 { size } else { 0 }.into_ret()
    });
    // The list walk's callees: a head whose data is empty (the walk ends), the node's data
    // and the next node.
    e.register_double(0x0073_ac90, |e, words| {
        let list = words[0];
        e.mem.u32(list.wrapping_add(8)).into_ret()
    });
    e.register_double(0x0063_17a0, |_, words| words[1].wrapping_add(8).into_ret());
    e.register_double(0x007b_52d0, |_, _| 0u32.into_ret());
    // The update-data constructor answers the block it filled, as the real one does.
    e.register_double(0x0043_d410, |_, words| words[0].into_ret());
    // The manager singleton and its ready byte, as the interface unit reads them in place.
    e.register_double(0x004b_7210, |e, _| e.mem.u32(0x011d_8a80).into_ret());
    e.register_double(0x0093_73f0, |e, _| {
        let manager = e.mem.u32(0x011d_8a80);
        u32::from(manager != 0 && e.mem.u8(manager) != 0).into_ret()
    });
    // The two integer helpers: a stand-in's arbitrary answer would become an address.
    e.register_double(0x004a_8f20, |_, words| {
        (words[0].cast_signed().min(words[1].cast_signed()))
            .cast_unsigned()
            .into_ret()
    });
    e.register_double(0x0064_7b70, |_, words| {
        (words[0].cast_signed().max(words[1].cast_signed()))
            .cast_unsigned()
            .into_ret()
    });
    // The track info: a direction, a suit and a value below, inside or above 21..26.
    for track in 0..6u32 {
        let info = me + 0xde4 + 0xc * track;
        e.mem.set_i32(info, ((value + track) % 3) as i32 - 1);
        e.mem.set_u32(info + 4, track);
        e.mem.set_i32(info + 8, ((value * 7 + track) % 30) as i32);
    }
    // The selection, the hands and the money lists.
    e.mem.set_i32(me + 0xe2c, (value % 3) as i32);
    e.mem.set_i32(me + 0xe30, (value % 6) as i32);
    e.mem.set_i32(me + 0xe34, (value % 7) as i32);
    e.mem.set_u32(me + 0xe4c, arena::object(7));
    e.mem.set_u32(me + 0xe50, arena::object(8));
    for array in [me + 0xb04, me + 0xb14, me + 0xb24, me + 0xb34] {
        e.mem.set_u32(array + 8, value % 3);
    }
    e.mem.set_u32(me + 0x100, arena::object(9)); // the challenger
    for i in 0..3u32 {
        e.mem.set_u32(me + 0x11c + 4 * i, arena::object(20 + i)); // the coin geometry
        e.mem.set_u32(me + 0x128 + 4 * i, arena::object(23 + i)); // the bill geometry
    }
    e.mem.set_u32(me + 0x190, arena::object(26)); // the hand geometry
    for at in [me + 0x134, me + 0x144, me + 0x14c, me + 0x15c] {
        e.mem.set_u32(at, arena::object(27)); // the money lists
    }
    e.mem.set_u32(0x011c_3f2c, arena::object(28)); // the data handler
    e.mem.set_u32(0x011d_91e4, arena::object(29)); // the money root
    e.mem.set_i32(me + 0xae8, (value % 50) as i32); // iAnte
}

trait InCaravanArena {
    /// The family named, the four seeds and `args`'s values as the cases plus `extra`'s for the
    /// menu's state, the world built with stand-ins at [`CALLEES`]; `max_calls` bounds one run.
    fn in_caravan(
        self,
        addr: u32,
        args: &'static [Arg],
        extra: &'static [u32],
        put: fn(&mut Engine, u32),
        max_calls: usize,
    ) -> Diff;
}

impl InCaravanArena for Diff {
    fn in_caravan(
        self,
        addr: u32,
        args: &'static [Arg],
        extra: &'static [u32],
        put: fn(&mut Engine, u32),
        max_calls: usize,
    ) -> Diff {
        let mut inputs = vec![Input::Of(arena::SEEDS)];
        inputs.extend(args.iter().map(|a| Input::Of(&INDEX[..values(*a).len()])));
        inputs.push(Input::Of(extra));
        let plain: Vec<u32> = PLAIN.iter().copied().filter(|a| *a != addr).collect();
        self.family_with_doubles(&interface::INTERFACE)
            .ignore_calls(IGNORED_IN_PLACE)
            .translation_calls_plainly(&plain)
            .goes_by_address(OTHER_FAMILIES)
            .inputs(&inputs)
            .max_cases(24)
            .max_calls(max_calls)
            .setup(move |e, case| {
                let members: Vec<u32> = (interface::INTERFACE.funcs)()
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

#[test]
fn caravan_array_ni_destructor() {
    Diff::new(entry!(
        0x007530a0,
        interface::caravan_menu::fn_007530a0(Ptr)
    ))
    .in_caravan(0x007530a0, &[Arg::Ptr], &[0, 1, 2, 3], put_caravan, 400)
    .run()
    .assert_same();
}

#[test]
fn caravan_array_card_destructor() {
    Diff::new(entry!(
        0x007530f0,
        interface::caravan_menu::fn_007530f0(Ptr)
    ))
    .in_caravan(0x007530f0, &[Arg::Ptr], &[0, 1, 2, 3], put_caravan, 400)
    .run()
    .assert_same();
}

#[test]
fn caravan_array_ai_destructor() {
    Diff::new(entry!(
        0x00753210,
        interface::caravan_menu::fn_00753210(Ptr)
    ))
    .in_caravan(0x00753210, &[Arg::Ptr], &[0, 1, 2, 3], put_caravan, 400)
    .run()
    .assert_same();
}

#[test]
fn caravan_print_what_is_he_thinking() {
    Diff::new(entry!(
        0x0073b730,
        interface::caravan_menu::caravan_ai_package_print_what_is_he_thinking(Ptr, u32)
    ))
    .in_caravan(
        0x0073b730,
        &[Arg::Ptr, Arg::Word],
        &[0, 1, 2, 3],
        put_caravan,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_set_flag() {
    Diff::new(entry!(
        0x0073bab0,
        interface::caravan_menu::caravan_menu_set_flag(Ptr<CaravanMenu>, u32, u8)
    ))
    .in_caravan(
        0x0073bab0,
        &[Arg::Ptr, Arg::Word, Arg::Byte],
        &[0, 1, 2, 3],
        put_caravan,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_clear_flags() {
    Diff::new(entry!(
        0x0073bb10,
        interface::caravan_menu::caravan_menu_clear_flags(Ptr<CaravanMenu>)
    ))
    .in_caravan(0x0073bb10, &[Arg::Ptr], &[0, 1, 2, 3], put_caravan, 400)
    .run()
    .assert_same();
}

#[test]
fn caravan_get_class() {
    Diff::new(entry!(
        0x0073bb30,
        interface::caravan_menu::caravan_menu_get_class(Ptr<CaravanMenu>) -> u32
    ))
    .in_caravan(0x0073bb30, &[Arg::Ptr], &[0, 1, 2, 3], put_caravan, 400)
    .run()
    .assert_same();
}

#[test]
fn caravan_attach_tile_by_id() {
    Diff::new(entry!(
        0x0073bb40,
        interface::caravan_menu::caravan_menu_attach_tile_by_id(Ptr<CaravanMenu>, i32, u32)
    ))
    .in_caravan(
        0x0073bb40,
        &[Arg::Ptr, Arg::Int, Arg::Word],
        &[0, 1, 2, 3],
        put_caravan,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x0073bb70,
        interface::caravan_menu::caravan_menu_scalar_deleting_destructor(
            Ptr<CaravanMenu>,
            u32,
        )
            -> Ptr<CaravanMenu>
    ))
    .in_caravan(
        0x0073bb70,
        &[Arg::Ptr, Arg::Word],
        &[0, 1, 2, 3],
        put_caravan,
        5000,
    )
    .max_cases(1)
    .run()
    .assert_same();
}

#[test]
fn caravan_close() {
    Diff::new(entry!(
        0x0073ca50,
        interface::caravan_menu::caravan_menu_close()
    ))
    .in_caravan(0x0073ca50, &[], &[0, 1, 2, 3], put_caravan, 400)
    .run()
    .assert_same();
}

#[test]
fn caravan_card_list_first() {
    Diff::new(entry!(0x0073cba0, interface::caravan_menu::fn_0073cba0(Ptr) -> u32))
        .in_caravan(0x0073cba0, &[Arg::Ptr], &[0, 1, 2, 3], put_caravan, 400)
        .run()
        .assert_same();
}

#[test]
fn caravan_card_list_second() {
    Diff::new(entry!(0x0073cbc0, interface::caravan_menu::fn_0073cbc0(Ptr) -> u32))
        .in_caravan(0x0073cbc0, &[Arg::Ptr], &[0, 1, 2, 3], put_caravan, 400)
        .run()
        .assert_same();
}

#[test]
fn caravan_class_without_object() {
    Diff::new(entry!(0x0073cbe0, interface::caravan_menu::fn_0073cbe0() -> u32))
        .in_caravan(0x0073cbe0, &[], &[0, 1, 2, 3], put_caravan, 400)
        .run()
        .assert_same();
}

#[test]
fn caravan_card_byte_98() {
    Diff::new(entry!(0x0073cb80, interface::caravan_menu::fn_0073cb80(Ptr) -> u8))
        .in_caravan(0x0073cb80, &[Arg::Ptr], &[0, 1, 2, 3], put_caravan, 400)
        .run()
        .assert_same();
}

#[test]
fn caravan_accepts_two_and_zero() {
    Diff::new(entry!(0x007408d0, interface::caravan_menu::fn_007408d0(Ptr, i32) -> bool))
        .in_caravan(
            0x007408d0,
            &[Arg::Ptr, Arg::Int],
            &[0, 1, 2, 3],
            put_caravan,
            400,
        )
        .run()
        .assert_same();
}

#[test]
fn caravan_word_61c() {
    Diff::new(entry!(0x00740900, interface::caravan_menu::fn_00740900(Ptr) -> u32))
        .in_caravan(0x00740900, &[Arg::Ptr], &[0, 1, 2, 3], put_caravan, 400)
        .run()
        .assert_same();
}

#[test]
fn caravan_word_620() {
    Diff::new(entry!(0x00740920, interface::caravan_menu::fn_00740920(Ptr) -> u32))
        .in_caravan(0x00740920, &[Arg::Ptr], &[0, 1, 2, 3], put_caravan, 400)
        .run()
        .assert_same();
}

#[test]
fn caravan_word_624() {
    Diff::new(entry!(0x00740940, interface::caravan_menu::fn_00740940(Ptr) -> u32))
        .in_caravan(0x00740940, &[Arg::Ptr], &[0, 1, 2, 3], put_caravan, 400)
        .run()
        .assert_same();
}

#[test]
fn caravan_word_628() {
    Diff::new(entry!(0x00740960, interface::caravan_menu::fn_00740960(Ptr) -> u32))
        .in_caravan(0x00740960, &[Arg::Ptr], &[0, 1, 2, 3], put_caravan, 400)
        .run()
        .assert_same();
}

#[test]
fn caravan_word_62c() {
    Diff::new(entry!(0x00740e50, interface::caravan_menu::fn_00740e50(Ptr) -> u32))
        .in_caravan(0x00740e50, &[Arg::Ptr], &[0, 1, 2, 3], put_caravan, 400)
        .run()
        .assert_same();
}

#[test]
fn caravan_store_61c() {
    Diff::new(entry!(
        0x00740e70,
        interface::caravan_menu::fn_00740e70(Ptr, u32)
    ))
    .in_caravan(
        0x00740e70,
        &[Arg::Ptr, Arg::Word],
        &[0, 1, 2, 3],
        put_caravan,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_store_620() {
    Diff::new(entry!(
        0x00740e90,
        interface::caravan_menu::fn_00740e90(Ptr, u32)
    ))
    .in_caravan(
        0x00740e90,
        &[Arg::Ptr, Arg::Word],
        &[0, 1, 2, 3],
        put_caravan,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_store_624() {
    Diff::new(entry!(
        0x00740eb0,
        interface::caravan_menu::fn_00740eb0(Ptr, u32)
    ))
    .in_caravan(
        0x00740eb0,
        &[Arg::Ptr, Arg::Word],
        &[0, 1, 2, 3],
        put_caravan,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_store_628() {
    Diff::new(entry!(
        0x00740ed0,
        interface::caravan_menu::fn_00740ed0(Ptr, u32)
    ))
    .in_caravan(
        0x00740ed0,
        &[Arg::Ptr, Arg::Word],
        &[0, 1, 2, 3],
        put_caravan,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_store_62c() {
    Diff::new(entry!(
        0x00740ef0,
        interface::caravan_menu::fn_00740ef0(Ptr, u32)
    ))
    .in_caravan(
        0x00740ef0,
        &[Arg::Ptr, Arg::Word],
        &[0, 1, 2, 3],
        put_caravan,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_has_flag() {
    Diff::new(entry!(
        0x00740f10,
        interface::caravan_menu::caravan_menu_has_flag(Ptr<CaravanMenu>, u32) -> bool
    ))
    .in_caravan(
        0x00740f10,
        &[Arg::Ptr, Arg::Word],
        &[0, 1, 2, 3],
        put_caravan,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_has_all_tiles() {
    Diff::new(entry!(
        0x007414c0,
        interface::caravan_menu::caravan_menu_has_all_tiles(Ptr<CaravanMenu>) -> bool
    ))
    .in_caravan(0x007414c0, &[Arg::Ptr], &[0, 1, 2, 3], put_caravan, 400)
    .run()
    .assert_same();
}

#[test]
fn caravan_half_screen_x() {
    Diff::new(entry!(0x00747d00, interface::caravan_menu::fn_00747d00(Ptr) -> i32))
        .in_caravan(0x00747d00, &[Arg::Ptr], &[0, 1, 2, 3], put_caravan, 400)
        .run()
        .assert_same();
}

#[test]
fn caravan_do_down_click() {
    Diff::new(entry!(
        0x007492f0,
        interface::caravan_menu::caravan_menu_do_down_click(Ptr<CaravanMenu>, i32, u32)
    ))
    .in_caravan(
        0x007492f0,
        &[Arg::Ptr, Arg::Int, Arg::Word],
        &[0, 1, 2, 3],
        put_caravan,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_do_key() {
    Diff::new(entry!(
        0x00749360,
        interface::caravan_menu::caravan_menu_do_key(Ptr<CaravanMenu>, i32) -> bool
    ))
    .in_caravan(
        0x00749360,
        &[Arg::Ptr, Arg::Key],
        &[0, 1, 2, 3],
        put_caravan,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_set_child_trait() {
    Diff::new(entry!(
        0x0074a000,
        interface::caravan_menu::fn_0074a000(Ptr<CaravanMenu>, u32, u32)
    ))
    .in_caravan(
        0x0074a000,
        &[Arg::Ptr, Arg::TileIndex, Arg::Word],
        &[0, 1, 2, 3],
        put_caravan,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_cancel_confirm() {
    Diff::new(entry!(
        0x0074a270,
        interface::caravan_menu::caravan_menu_cancel_confirm_func()
    ))
    .in_caravan(0x0074a270, &[], &[0, 1, 2, 3], put_caravan, 400)
    .run()
    .assert_same();
}

#[test]
fn caravan_select_whole_track() {
    Diff::new(entry!(
        0x0074ecb0,
        interface::caravan_menu::caravan_menu_select_whole_track(Ptr<CaravanMenu>, u32)
    ))
    .in_caravan(
        0x0074ecb0,
        &[Arg::Ptr, Arg::Small],
        &[0, 1, 2, 3],
        put_caravan,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_deselect_whole_track() {
    Diff::new(entry!(
        0x0074ed40,
        interface::caravan_menu::caravan_menu_deselect_whole_track(Ptr<CaravanMenu>, u32)
    ))
    .in_caravan(
        0x0074ed40,
        &[Arg::Ptr, Arg::Small],
        &[0, 1, 2, 3],
        put_caravan,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_deselect_track_card() {
    Diff::new(entry!(
        0x0074edd0,
        interface::caravan_menu::caravan_menu_deselect_track_card(Ptr<CaravanMenu>)
    ))
    .in_caravan(0x0074edd0, &[Arg::Ptr], &[0, 1, 2, 3], put_caravan, 400)
    .run()
    .assert_same();
}

#[test]
fn caravan_track_row_value() {
    Diff::new(entry!(
        0x0074f600,
        interface::caravan_menu::fn_0074f600(Ptr<CaravanMenu>, u32, u32) -> i32
    ))
    .in_caravan(
        0x0074f600,
        &[Arg::Ptr, Arg::TileIndex, Arg::TileIndex],
        &[0, 1, 2, 3],
        put_caravan,
        4000,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_count_rows_of_value() {
    Diff::new(entry!(
        0x00752cb0,
        interface::caravan_menu::fn_00752cb0(Ptr<CaravanMenu>, u32, i32) -> i32
    ))
    .in_caravan(
        0x00752cb0,
        &[Arg::Ptr, Arg::Small, Arg::Int],
        &[0, 1, 2, 3],
        put_caravan,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_sum_rows_of_suit() {
    Diff::new(entry!(
        0x00752d40,
        interface::caravan_menu::fn_00752d40(Ptr<CaravanMenu>, u32, u32) -> u32
    ))
    .in_caravan(
        0x00752d40,
        &[Arg::Ptr, Arg::Small, Arg::Word],
        &[0, 1, 2, 3],
        put_caravan,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_track_total_side() {
    Diff::new(entry!(
        0x00752df0,
        interface::caravan_menu::fn_00752df0(Ptr<CaravanMenu>, i32) -> i32
    ))
    .in_caravan(
        0x00752df0,
        &[Arg::Ptr, Arg::Int],
        &[0, 1, 2, 3],
        put_caravan,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_array_ni_constructor() {
    Diff::new(entry!(0x00753070, interface::caravan_menu::fn_00753070(Ptr) -> Ptr))
        .in_caravan(0x00753070, &[Arg::Ptr], &[0, 1, 2, 3], put_caravan, 400)
        .run()
        .assert_same();
}

#[test]
fn caravan_array_card_constructor() {
    Diff::new(entry!(0x007530c0, interface::caravan_menu::fn_007530c0(Ptr) -> Ptr))
        .in_caravan(0x007530c0, &[Arg::Ptr], &[0, 1, 2, 3], put_caravan, 400)
        .run()
        .assert_same();
}

#[test]
fn caravan_array_ai_constructor() {
    Diff::new(entry!(0x00753110, interface::caravan_menu::fn_00753110(Ptr) -> Ptr))
        .in_caravan(0x00753110, &[Arg::Ptr], &[0, 1, 2, 3], put_caravan, 400)
        .run()
        .assert_same();
}

#[test]
fn caravan_array_remove_last() {
    Diff::new(entry!(
        0x00753140,
        interface::caravan_menu::fn_00753140(Ptr)
    ))
    .in_caravan(0x00753140, &[Arg::Ptr], &[0, 1, 2, 3], put_caravan, 400)
    .run()
    .assert_same();
}

#[test]
fn caravan_array_ni_deleting_destructor() {
    Diff::new(entry!(0x00753180, interface::caravan_menu::fn_00753180(Ptr, u32) -> Ptr))
        .in_caravan(
            0x00753180,
            &[Arg::Ptr, Arg::Word],
            &[0, 1, 2, 3],
            put_caravan,
            400,
        )
        .run()
        .assert_same();
}

#[test]
fn caravan_array_card_deleting_destructor() {
    Diff::new(entry!(0x007531b0, interface::caravan_menu::fn_007531b0(Ptr, u32) -> Ptr))
        .in_caravan(
            0x007531b0,
            &[Arg::Ptr, Arg::Word],
            &[0, 1, 2, 3],
            put_caravan,
            400,
        )
        .run()
        .assert_same();
}

#[test]
fn caravan_array_ai_deleting_destructor() {
    Diff::new(entry!(0x007531e0, interface::caravan_menu::fn_007531e0(Ptr, u32) -> Ptr))
        .in_caravan(
            0x007531e0,
            &[Arg::Ptr, Arg::Word],
            &[0, 1, 2, 3],
            put_caravan,
            400,
        )
        .run()
        .assert_same();
}

#[test]
fn caravan_prepare_caravan_data() {
    Diff::new(entry!(
        0x0073ced0,
        interface::caravan_menu::caravan_menu_prepare_caravan_data(Ptr<CaravanMenu>) -> bool
    ))
    .in_caravan(0x0073ced0, &[Arg::Ptr], &[0, 1, 2, 3], put_caravan, 4000)
    .run()
    .assert_same();
}

#[test]
fn caravan_prepare_betting_currency() {
    Diff::new(entry!(
        0x0073d650,
        interface::caravan_menu::caravan_menu_prepare_betting_currency(Ptr<CaravanMenu>)
    ))
    .in_caravan(0x0073d650, &[Arg::Ptr], &[0, 1, 2, 3], put_caravan, 4000)
    .run()
    .assert_same();
}

#[test]
fn caravan_do_click() {
    Diff::new(entry!(
        0x00749560,
        interface::caravan_menu::caravan_menu_do_click(Ptr<CaravanMenu>, i32, u32)
    ))
    .in_caravan(
        0x00749560,
        &[Arg::Ptr, Arg::Int, Arg::Word],
        &[0, 1, 2, 3],
        put_caravan,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_load_new_bill() {
    Diff::new(entry!(
        0x0074f9b0,
        interface::caravan_menu::caravan_menu_load_new_bill(Ptr<CaravanMenu>, i32)
    ))
    .in_caravan(
        0x0074f9b0,
        &[Arg::Ptr, Arg::Int],
        &[0, 1, 2, 3],
        put_caravan,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_load_new_coin() {
    Diff::new(entry!(
        0x0074fc00,
        interface::caravan_menu::fn_0074fc00(Ptr<CaravanMenu>, i32)
    ))
    .in_caravan(
        0x0074fc00,
        &[Arg::Ptr, Arg::Int],
        &[0, 1, 2, 3],
        put_caravan,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_update_track_value() {
    Diff::new(entry!(
        0x0074ee70,
        interface::caravan_menu::caravan_menu_update_track_value(Ptr<CaravanMenu>, u32)
    ))
    .in_caravan(
        0x0074ee70,
        &[Arg::Ptr, Arg::TileIndex],
        &[0, 1, 2, 3],
        put_caravan,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_handle_track_selection() {
    Diff::new(entry!(
        0x0074f360,
        interface::caravan_menu::caravan_menu_handle_track_selection(Ptr<CaravanMenu>, i32, i32)
    ))
    .in_caravan(
        0x0074f360,
        &[Arg::Ptr, Arg::Int, Arg::Int],
        &[0, 1, 2, 3],
        put_caravan,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_is_valid_card_placement() {
    Diff::new(entry!(
        0x0074f6c0,
        interface::caravan_menu::caravan_menu_is_valid_card_placement(
            Ptr<CaravanMenu>,
            i32,
            i32,
            i32,
            u8,
        ) -> bool
    ))
    .in_caravan(
        0x0074f6c0,
        &[Arg::Ptr, Arg::Int, Arg::Int, Arg::Int, Arg::Byte],
        &[0, 1, 2, 3],
        put_caravan,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_is_game_over() {
    Diff::new(entry!(
        0x00752e20,
        interface::caravan_menu::caravan_menu_is_game_over(Ptr<CaravanMenu>) -> bool
    ))
    .in_caravan(0x00752e20, &[Arg::Ptr], &[0, 1, 2, 3], put_caravan, 4000)
    .run()
    .assert_same();
}

#[test]
fn caravan_select_deck_card() {
    Diff::new(entry!(
        0x0074e480,
        interface::caravan_menu::caravan_menu_select_deck_card(Ptr<CaravanMenu>, u8)
    ))
    .in_caravan(
        0x0074e480,
        &[Arg::Ptr, Arg::Byte],
        &[0, 1, 2, 3],
        put_caravan,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_item_select_callback() {
    Diff::new(entry!(
        0x0074a090,
        interface::caravan_menu::caravan_menu_item_select_callback(i32)
    ))
    .in_caravan(0x0074a090, &[Arg::Int], &[0, 1, 2, 3], put_caravan, 4000)
    .run()
    .assert_same();
}

#[test]
fn caravan_update_caravan_flags() {
    Diff::new(entry!(
        0x00749740,
        interface::caravan_menu::caravan_menu_update_caravan_flags(Ptr<CaravanMenu>)
    ))
    .in_caravan(0x00749740, &[Arg::Ptr], &[0, 1, 2, 3], put_caravan, 400)
    .run()
    .assert_same();
}

#[test]
fn caravan_update_tile_alpha() {
    Diff::new(entry!(
        0x00749a40,
        interface::caravan_menu::caravan_menu_update_tile_alpha(Ptr<CaravanMenu>, i32)
    ))
    .in_caravan(
        0x00749a40,
        &[Arg::Ptr, Arg::TileAlpha],
        &[0, 1, 2, 3],
        put_caravan_results,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_pay_ante() {
    Diff::new(entry!(
        0x0074cc70,
        interface::caravan_menu::fn_0074cc70(Ptr<CaravanMenu>, u8)
    ))
    .in_caravan(
        0x0074cc70,
        &[Arg::Ptr, Arg::Byte],
        &[0, 1, 2, 3],
        put_caravan,
        4000,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_prepare_results_menu() {
    Diff::new(entry!(
        0x00740980,
        interface::caravan_menu::caravan_menu_prepare_results_menu(Ptr<CaravanMenu>)
    ))
    .in_caravan(0x00740980, &[Arg::Ptr], &[0, 1, 2, 3], put_caravan, 4000)
    .run()
    .assert_same();
}

#[test]
fn caravan_do_gamepad_up_event() {
    Diff::new(entry!(
        0x007490e0,
        interface::caravan_menu::caravan_menu_do_gamepad_up_event(
            Ptr<CaravanMenu>,
            i32,
            u32,
        ) -> bool
    ))
    .in_caravan(
        0x007490e0,
        &[Arg::Ptr, Arg::Int, Arg::Word],
        &[0, 1, 2, 3],
        put_caravan,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_show_selected_card() {
    Diff::new(entry!(
        0x0074df90,
        interface::caravan_menu::fn_0074df90(Ptr<CaravanMenu>)
    ))
    .in_caravan(0x0074df90, &[Arg::Menu], &[0, 1, 2, 3], put_caravan, 4000)
    .run()
    .assert_same();
}

#[test]
fn caravan_show_track_card() {
    Diff::new(entry!(
        0x0074e220,
        interface::caravan_menu::fn_0074e220(Ptr<CaravanMenu>, u32, u32, u32)
    ))
    .in_caravan(
        0x0074e220,
        &[Arg::Ptr, Arg::Small, Arg::Small, Arg::Small],
        &[0, 1, 2, 3],
        put_caravan,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_deck_meter_textures() {
    Diff::new(entry!(
        0x0074af70,
        interface::caravan_menu::fn_0074af70(Ptr<CaravanMenu>, u32)
    ))
    .in_caravan(
        0x0074af70,
        &[Arg::Ptr, Arg::Small],
        &[0, 1, 2, 3],
        put_caravan,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_fn_0074d190() {
    Diff::new(entry!(
        0x0074d190,
        interface::caravan_menu::fn_0074d190(Ptr<CaravanMenu>, u8)
    ))
    .in_caravan(
        0x0074d190,
        &[Arg::Ptr, Arg::Byte],
        &[0, 1, 2, 3],
        put_caravan,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_menu_constructor_diff() {
    Diff::new(entry!(
        0x0073b7e0,
        interface::caravan_menu::caravan_menu_constructor(Ptr<CaravanMenu>) -> Ptr<CaravanMenu>
    ))
    .in_caravan(0x0073b7e0, &[Arg::Ptr], &[0, 1, 2, 3], put_caravan, 400)
    .run()
    .assert_same();
}

#[test]
fn caravan_update_betting_ui() {
    Diff::new(entry!(
        0x0074a2c0,
        interface::caravan_menu::caravan_menu_update_betting_ui(Ptr<CaravanMenu>, i32, i32)
    ))
    .in_caravan(
        0x0074a2c0,
        &[Arg::Ptr, Arg::Int, Arg::Int],
        &[0, 1, 2, 3],
        put_caravan,
        4000,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_update_game_hand_textures() {
    Diff::new(entry!(
        0x0074d730,
        interface::caravan_menu::caravan_menu_update_game_hand_textures(Ptr<CaravanMenu>, u8, u32)
    ))
    .in_caravan(
        0x0074d730,
        &[Arg::Ptr, Arg::Byte, Arg::Word],
        &[0, 1, 2, 3],
        put_caravan,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_swap_deck_building_textures() {
    Diff::new(entry!(
        0x0074b700,
        interface::caravan_menu::caravan_menu_swap_deck_building_textures(
            Ptr<CaravanMenu>,
            i32,
            u8,
        )
    ))
    .in_caravan(
        0x0074b700,
        &[Arg::Ptr, Arg::Int, Arg::Byte],
        &[0, 1, 2, 3],
        put_caravan,
        4000,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_destructor() {
    // The destructor makes many calls (the models, the track rows, the animation lists): a
    // larger budget than the macro's.
    Diff::new(entry!(
        0x0073_bba0,
        interface::caravan_menu::caravan_menu_destructor(Ptr<CaravanMenu>)
    ))
    .in_caravan(0x0073_bba0, &[Arg::Ptr], &[0, 1, 2, 3], put_caravan, 20000)
    .run()
    .assert_same();
}

#[test]
fn caravan_render_scene() {
    Diff::new(entry!(
        0x00740f30,
        interface::caravan_menu::caravan_menu_render_scene()
    ))
    .in_caravan(0x00740f30, &[], &[0, 1, 2, 3], put_caravan, 4000)
    .run()
    .assert_same();
}

#[test]
fn caravan_select_track_card() {
    Diff::new(entry!(
        0x0074e6d0,
        interface::caravan_menu::caravan_menu_select_track_card(Ptr<CaravanMenu>, i32, i32)
    ))
    .in_caravan(
        0x0074e6d0,
        &[Arg::Ptr, Arg::Int, Arg::Int],
        &[0, 1, 2, 3],
        put_caravan,
        400,
    )
    .run()
    .assert_same();
}

#[test]
fn caravan_prepare_ante_menu() {
    Diff::new(entry!(
        0x0073d020,
        interface::caravan_menu::caravan_menu_prepare_ante_menu(Ptr<CaravanMenu>)
    ))
    .in_caravan(0x0073d020, &[Arg::Ptr], &[0, 1, 2, 3], put_caravan, 4000)
    .run()
    .assert_same();
}

#[test]
fn caravan_create() {
    Diff::new(entry!(0x00741060, interface::caravan_menu::caravan_menu_create(u32, u32, u32, u32, u32) -> u32))
        .in_caravan(0x00741060, &[Arg::Ptr, Arg::Word, Arg::Int, Arg::Int, Arg::Word], &[0, 1, 2, 3], put_caravan, 400)
        .run()
        .assert_same();
}

#[test]
fn caravan_prepare_shared_3d_elements() {
    Diff::new(entry!(
        0x0073cbf0,
        interface::caravan_menu::caravan_menu_prepare_shared_3d_elements(Ptr<CaravanMenu>)
    ))
    .in_caravan(0x0073cbf0, &[Arg::Ptr], &[0, 1, 2, 3], put_caravan, 400)
    .run()
    .assert_same();
}

#[test]
fn caravan_prepare_deck_menu() {
    Diff::new(entry!(
        0x0073d850,
        interface::caravan_menu::caravan_menu_prepare_deck_menu(Ptr<CaravanMenu>)
    ))
    .in_caravan(0x0073d850, &[Arg::Ptr], &[0, 1, 2, 3], put_caravan, 4000)
    .run()
    .assert_same();
}
