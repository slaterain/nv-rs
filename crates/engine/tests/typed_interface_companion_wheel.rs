//! The differential tests of the companion wheel menu's unit
//! (`engine_typed::interface::companion_wheel_menu`): every typed function against its translation
//! (`engine-fallout-interface`'s `units/fallout_interface/companionwheelmenu.rs`), one Diff each,
//! in the shared world of `typed_interface/arena.rs` (an arena of objects whose words are zero,
//! small numbers, floats, vtables of logging stand-ins and pointers to later objects; the exe's
//! data pages filled alike; a logging stand-in at every address the native code calls; the wheel
//! and its statics put on the arena's objects per case). A callee that is a member of the
//! interface family itself is left out of the stand-ins, so its real typed body (or translation)
//! runs, whichever is on.
//!
//! The files' own unit tests (in `engine-fallout-interface`) keep checking the behaviour on real
//! objects; these check that the native code does what the translation does, call for call and
//! write for write.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::interface;
use engine_typed::interface::companion_wheel_menu::CompanionWheelMenu;

#[path = "typed_interface/arena.rs"]
mod arena;

/// Every address the native code calls by address (and the translations call): a logging stand-in
/// in each test's world, unless the interface family itself holds it.
const CALLEES: &[u32] = &[
    0x00a0_3c90, // Tile::GetMenu
    0x00ec_43fb, // __RTDynamicCast
    0x0040_1030, // free
    0x0041_fd00,
    0x00a1_c520, // Menu destructor
    0x00a0_1b00, // Tile::ReadFile
    0x00a1_dc70, // Menu::SetMenuTile
    0x007b_78a0,
    0x005b_5e40, // debug message
    0x00a1_dc20, // Menu::PrepForVisibility
    0x00a1_d910, // Menu::StartFadeOut
    0x00a0_1530, // Tile::GetMaximumDepth
    0x00ad_7550, // GetSoundHandleByName
    0x00ad_8830, // BSSoundHandle::Play
    0x00ad_8da0, // FadeOutAndRelease
    0x00ad_8b30, // GetDuration
    0x00ad_8780, // EndAllSoundsOfType
    0x008c_1740, // Actor::GetVariable
    0x008c_16c0, // Actor::SetVariable
    0x0070_2450, // Interface::IsTopMenuID
    0x0071_7280, // PlayMenuSound
    0x0088_4480, // Actor::CanSpeak
    0x008b_06d0, // Actor::GetShouldAttackActor
    0x0042_ce10,
    0x0097_5d10, // Update3DAfterResting
    0x0045_7fe0, // timeGetTime
    0x00ec_7d40, // abs
    0x00ec_6130, // strlen
    0x005d_c330,
    0x0048_3a00, // GetFormByEditorID
    0x0058_db10, // GetDefaultObject
    0x0057_6260, // GetInventoryItem
    0x0044_59e0, // entry deleting destructor
    0x0075_6490, // Do_UseStim (overridable, stays translated)
    0x0061_a720, // GetMatchingInfo
    0x0061_eb60, // GetResultScript
    0x0050_0940,
    0x005d_43c0,
    0x0041_8830,
    0x005a_c1e0, // Script::Run
    0x0067_33e0,
    0x0044_1110,
    0x0040_48e0,
    0x0093_3150, // speech handle
    0x0040_47f0, // BSString constructor
    0x0040_37d0, // BSString destructor
    0x008c_1bc0, // AlwaysShowSubtitles
    0x004b_71d0,
    0x0049_3bb0,
    0x0056_6950,
    0x0060_8d80,
    0x0087_f3d0,
    0x008a_ce90,
    0x008b_3bb0,
    0x008b_3c30,
    0x008a_8e50, // StopAttack
    0x008a_7a90,
    0x008b_b520, // Face
    0x0093_44a0, // GetCurrentPackage
    0x0049_97b0,
    0x0081_5b00, // InterruptCast
    0x0067_8610, // IsInterruptPackage
    0x0041_ca90, // package type
    0x0041_d8a0, // package word
    0x009c_8950, // QuitVATSPlayback
    0x0070_9470, // QueueMenuCreate
    0x0070_2640, // GetMenuModeType
    0x0061_a2d0, // TESTopic::GetTopic
    0x0061_b320, // CreateDialogueItem
    0x0061_9df0,
    0x0057_b7c0,
    0x005c_90d0, // dialogue item deleting destructor
    0x0047_c850,
    0x0055_d520, // reference name
    0x00ec_623a, // sprintf
    0x0070_52f0, // show message
    0x0040_6d00, // the formatter
    0x004b_e2d0, // ItemChange::GetFullName
    0x008a_0c20,
    0x008a_0cd0,
    0x008a_7760,
    // The dialogue item constructor's deep callees, reached through its real body.
    0x0061_e760, // TESTopicInfo::CloneResponseList
    0x0044_dee0, // the response iterator's constructor
    // The dispatch family and the C runtime, reached through typed_call!.
    0x0070_0320,
    0x00a0_1350,
    0x00a0_12d0,
    0x00a0_11b0,
    0x00ec_62c0,
];

/// The functions of this unit the translation reaches with a plain Rust call (the whole batch,
/// converted or not): their calls are left out of the typed version's, as the translation's plain
/// calls aren't logged. `Do_UseStim` is not here: the translation calls it by address.
/// The functions of this unit the translation reaches with a plain Rust call (converted or
/// not): their calls are left out of the typed version's, as the translation's plain calls
/// aren't logged. `Do_UseStim` is not here: the translation calls it by address, and neither
/// are the functions only a vtable or an `e.call` reaches.
const PLAIN: &[u32] = &[
    0x0075_4c60,
    0x0075_5260,
    0x0075_5270,
    0x0075_5660,
    0x0075_5680,
    0x0075_57d0,
    0x0075_5c50,
    0x0075_5d90,
    0x0075_5dc0,
    0x0075_60c0,
    0x0075_61b0,
    0x0075_62b0,
    0x0075_63a0,
    0x0075_68d0,
    0x0075_6930,
    0x0075_6960,
    0x0075_6980,
    0x0075_73d0,
    0x0075_75b0,
];

/// The other families' typed functions this unit's code reaches through `typed_call!`: they go
/// by address in these tests (their stand-ins answer), and their own families' tests run them.
const OTHER_FAMILIES: &[u32] = &[
    0x0070_0320,
    0x00a0_1350,
    0x00a0_12d0,
    0x00a0_11b0,
    0x00ec_62c0,
];

/// The exe's statics these tests put on the arena's objects.
const OPEN_WHEEL: u32 = 0x011d_92b8;
const PLAYER_GLOBAL: u32 = 0x011d_ea3c;
const STICK_X: u32 = 0x011d_8a5c;
const STICK_Y: u32 = 0x011d_8a5e;
const STICK_OTHER: u32 = 0x011d_8a74;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const ONE_DOUBLE: u32 = 0x0101_2070;
const ANGLE_UP: u32 = 0x0107_1e2c;
const ANGLE_DOWN: u32 = 0x0107_1e28;
const HALF_TURN: u32 = 0x0107_1e20;
const SUBTITLES_SETTING: u32 = 0x011d_8928;
const FULL_TURN: u32 = 0x0104_eea0;
const BAND_1_HIGH: u32 = 0x0107_1e78;
const BAND_1_VALUE: u32 = 0x0104_e2b4;
const BAND_2_LOW: u32 = 0x0107_1e70;
const BAND_2_VALUE: u32 = 0x0107_1e68;
const BAND_3_LOW: u32 = 0x0107_1e60;
const BAND_3_HIGH: u32 = 0x0107_1e58;
const BAND_3_VALUE: u32 = 0x0107_1e50;
const BAND_4_LOW: u32 = 0x0107_1e48;
const BAND_4_VALUE: u32 = 0x0107_1e40;
const VALUE_6006_DOUBLE: u32 = 0x0107_04f0;
const VALUE_102_DOUBLE: u32 = 0x0107_04e8;

/// What a parameter of these tests takes.
#[derive(Clone, Copy)]
enum Arg {
    /// An object, another one, or null.
    Ptr,
    /// An object, null, 1, the wheel's class, 0x7fff.
    Word,
    /// The wheel's button ids and a few others.
    Int,
    /// 0, 1, 0xff.
    Byte,
    /// Float bit patterns: 0, 1, 0.5, -1, a NaN, a big one.
    F32,
    /// The wheel object the state is put on (`put_wheel`'s).
    Menu,
}

const PTRS: [u32; 3] = [
    arena::ARENA + 3 * arena::OBJECT,
    arena::ARENA + 40 * arena::OBJECT,
    0,
];
/// The wheel object the state is put on.
const MENUS: [u32; 1] = [arena::ARENA + arena::OBJECT];
const WORDS: [u32; 5] = [arena::ARENA + 5 * arena::OBJECT, 0, 1, 0x433, 0x7fff];
const INTS: [u32; 14] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 0xffff_ffff];
const BYTES: [u32; 3] = [0, 1, 0xff];
/// Angle values in each of the four bands, none of them, and a NaN.
const FLOATS: [u32; 6] = [
    0,
    0x3fcc_cccd,
    0x400c_cccd,
    0x404c_cccd,
    0x7fc0_0000,
    0xbf80_0000,
];

/// The values of an argument.
fn values(arg: Arg) -> &'static [u32] {
    match arg {
        Arg::Ptr => &PTRS,
        Arg::Word => &WORDS,
        Arg::Int => &INTS,
        Arg::Byte => &BYTES,
        Arg::F32 => &FLOATS,
        Arg::Menu => &MENUS,
    }
}

/// The indices of an argument's values.
static INDEX: [u32; 24] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23,
];

/// Puts the wheel, its companion, the player and the exe's constants on the arena's objects and
/// data, with a state picked by `value` so each branch is reached: the tiles set from a pattern,
/// the flags and the selection from its bits, the sticks from its low bits.
fn put_wheel(e: &mut Engine, value: u32) {
    let menu = arena::object(1);
    let companion = arena::object(2);
    let player = arena::object(3);
    // No wheel open for one value kind, so the early returns run.
    e.set_global(OPEN_WHEEL, if value & 0x40 != 0 { 0 } else { menu });
    e.set_global(PLAYER_GLOBAL, player);
    // The subtitles setting's byte: on or off by the value, so both paths of the subtitle run.
    e.mem
        .set_u8(SUBTITLES_SETTING + 4, u8::from(value % 2 == 0));
    // The wheel's companion (none for one value in six, so the guards' both sides run) and its
    // process (the word at +0x68 of it).
    let companion = if value % 6 == 5 { 0 } else { companion };
    e.mem.set_u32(menu + 0x68, companion);
    e.mem
        .set_u32(companion.wrapping_add(0x68), arena::object(4));
    e.mem.set_u32(player.wrapping_add(0x68), arena::object(5));
    // The sixteen tiles: a pattern by the value, so some are 0.
    for i in 0..16u32 {
        let set = (value >> (i % 5)) & 1 == 0;
        e.mem.set_u32(
            menu + 0x28 + 4 * i,
            if set { arena::object(10 + i) } else { 0 },
        );
    }
    for (offset, k) in [(0x4cu32, 20u32), (0x50, 21), (0x54, 22), (0x58, 23)] {
        let set = value & 0x20 == 0;
        e.mem
            .set_u32(menu + offset, if set { arena::object(k) } else { 0 });
    }
    e.mem.set_u8(menu + 0x6c, (value & 1) as u8);
    e.mem.set_u8(menu + 0x6d, ((value >> 1) & 1) as u8);
    e.mem.set_u8(menu + 0x6e, ((value >> 2) & 1) as u8);
    e.mem.set_u8(menu + 0x6f, ((value >> 3) & 1) as u8);
    e.mem.set_u32(menu + 0x70, (value % 19).wrapping_sub(1));
    e.mem.set_u8(menu + 0x74, (value & 1) as u8);
    e.mem.set_u32(
        menu + 0x78,
        if value % 3 == 0 { 0 } else { 100 * (value % 3) },
    );
    // The sticks: none, one moved, both, each direction, the extremes.
    const STICKS: [(i16, i16, i16); 10] = [
        (0, 0, 0),
        (1000, -20000, 300),
        (-1000, 20000, -300),
        (20000, 100, -20000),
        (-1, -0x8000, 0x7fff),
        (5000, 5000, 5000),
        (-20000, 0, 20000),
        (0, -20000, 0),
        (1000, 0, 20000),
        (0, 0, 20000),
    ];
    let (x, y, other) = STICKS[(value % 10) as usize];
    e.mem.set_u16(STICK_X, x as u16);
    e.mem.set_u16(STICK_Y, y as u16);
    e.mem.set_u16(STICK_OTHER, other as u16);
    e.set_pad_dead_zone_left(if value % 2 == 0 { 0x1ea9 } else { 4000 });
    // The angle constants, the bands and the doubles the create compares with.
    e.set_global(ZERO_DOUBLE, 0.0f64);
    e.set_global(ONE_DOUBLE, 1.0f64);
    e.set_global(VALUE_6006_DOUBLE, 6006.0f64);
    e.set_global(VALUE_102_DOUBLE, 102.0f64);
    e.set_global(HALF_TURN, 3.5f64);
    e.set_global(FULL_TURN, 6.0f64);
    e.set_global(BAND_1_HIGH, 1.0f64);
    e.set_global(BAND_2_LOW, 1.5f64);
    e.set_global(BAND_3_LOW, 2.0f64);
    e.set_global(BAND_3_HIGH, 2.5f64);
    e.set_global(BAND_4_LOW, 3.0f64);
    for (at, bits) in [
        (ANGLE_UP, 0x3fc0_0000u32),
        (ANGLE_DOWN, 0x4000_0000),
        (BAND_1_VALUE, 0x3f80_0000),
        (BAND_2_VALUE, 0x4000_0000),
        (BAND_3_VALUE, 0x4040_0000),
        (BAND_4_VALUE, 0x4080_0000),
    ] {
        e.mem.set_u32(at, bits);
    }
    // The wheel's vtable slots the tests need to answer exactly: the menu class Create checks,
    // the click slot, and the selected button's class.
    let class = if value & 0x80 != 0 { 0x400u32 } else { 0x433 };
    e.register_double(arena::CODE + 0x34, move |_, _| class.into_ret());
    // The tile read and the menu it answers (none for one value, so Create's failure runs).
    let tile = arena::object(30);
    e.register_double(0x00a0_1b00, move |_, _| tile.into_ret());
    let menu_answer = if value & 0x40 != 0 { 0 } else { menu };
    e.register_double(0x00a0_3c90, move |_, _| menu_answer.into_ret());
    e.register_double(0x007b_78a0, move |_, _| {
        u32::from(value & 0x100 == 0).into_ret()
    });
    // The trait Create reads: 6006 for one value kind, 102 for another, else neither. The angle
    // bands' radial traits are a window [0, 3): an angle inside it highlights, one outside not.
    let trait_value = if value & 0x200 != 0 {
        6006.0f64
    } else if value & 0x400 != 0 {
        102.0
    } else {
        0.5
    };
    e.register_double(0x00a0_11b0, move |_, words| {
        match words[1] {
            0x1006 => 0.0f64,
            0x1007 => 3.0,
            _ => trait_value,
        }
        .into_ret()
    });
    // The wheel's idle path: a ready manager (its singleton and byte put here) and a gamepad in
    // use, so the stick's angle runs.
    if value & 0x20 != 0 {
        let manager = arena::object(60);
        e.mem.set_u32(0x011d_8a80, manager);
        e.mem.set_u8(manager, 1);
        e.mem.set_u32(manager.wrapping_add(0x114), 0x433);
        e.mem.set_u32(manager.wrapping_add(0x118), 0);
        e.mem.set_u8(manager.wrapping_add(0x7d), 0);
        e.register_double(0x004b_71d0, |_, _| 1u32.into_ret());
    }
    // The talk-to's guards open (its early returns' slots answer 0), so its talk runs; the
    // spoken dialogue item's path has a greeting topic, an item with a first response and no
    // next one, whose object passes its test, and the wheel's id 9 or not by another bit.
    if value & 0x8 != 0 {
        e.register_double(arena::CODE + 0x2e8, |_, _| Ret::default()); // the companion's
        e.register_double(arena::CODE + 0x12c, |_, _| Ret::default()); // the process's 0x52c
        e.register_double(arena::CODE + 0x210, |_, _| Ret::default()); // the process's 0x610
        e.register_double(arena::CODE + 0x230, |_, _| Ret::default()); // the companion's
        e.register_double(arena::CODE + 0x22c, |_, _| Ret::default()); // the companion's
        e.register_double(0x0049_3bb0, |_, _| 0u32.into_ret());
        e.register_double(0x0060_8d80, |_, _| 0u32.into_ret());
        e.register_double(0x0087_f3d0, |_, _| 0u32.into_ret());
        e.register_double(0x0049_97b0, move |_, _| {
            u32::from(value & 0x10 != 0).into_ret()
        });
        e.register_double(0x008a_ce90, |_, _| 1u32.into_ret());
        let topic = arena::object(50);
        let item = arena::object(51);
        e.register_double(0x0061_a2d0, move |_, _| topic.into_ret());
        e.register_double(0x0061_b320, move |_, _| item.into_ret());
        e.register_double(0x0061_9df0, |_, _| 1u32.into_ret());
        e.mem.set_u32(item, 1);
        e.mem.set_u32(item.wrapping_add(4), 0);
        e.mem.set_u32(item.wrapping_add(8), 0);
        e.register_double(arena::CODE + 0x214, move |_, _| {
            if value & 0x10 != 0 { 9u32 } else { 0 }.into_ret()
        });
    }
    // The stick angle's maths: atan-input passed through, and abs.
    e.register_double(0x005d_c330, |_, words| {
        f64::from(f32::from_bits(words[0])).into_ret()
    });
    e.register(0x00ec_7d40, |_, words| {
        (words[0] as i32).wrapping_abs().into_ret()
    });
}

/// A Diff of a function of the wheel's unit: the family named, the four seeds, `args`'s values and
/// `extra`'s as the cases, the world built with stand-ins at [`CALLEES`] and [`put_wheel`] writing
/// each case's state.
fn wheel_diff(
    diff: Diff,
    addr: u32,
    args: &'static [Arg],
    extra: &'static [u32],
    put: fn(&mut Engine, u32),
) -> Diff {
    let mut inputs = vec![Input::Of(arena::SEEDS)];
    inputs.extend(args.iter().map(|a| Input::Of(&INDEX[..values(*a).len()])));
    inputs.push(Input::Of(extra));
    // The function under test is the one call the entry makes; the translation's plain calls of
    // the rest of the batch are what the typed version logs.
    let plain: Vec<u32> = PLAIN.iter().copied().filter(|a| *a != addr).collect();
    diff.family_with_doubles(&interface::INTERFACE)
        .translation_calls_plainly(&plain)
        .goes_by_address(OTHER_FAMILIES)
        .ignore_calls(INTERFACE_CPP_IN_PLACE_IN_PLACE)
        .ignore_calls(INTERFACE_CPP_P2_IN_PLACE)
        .ignore_calls(MENU_MANAGER_IN_PLACE)
        .ignore_calls(MENU_MANAGER_P2_IN_PLACE)
        .ignore_calls(ITEM_LIST_BOX_IN_PLACE)
        .ignore_calls(SMALL_UNITS_IN_PLACE)
        .ignore_calls(STATS_MENU_IN_PLACE)
        .ignore_calls(MAP_MENU_P2_IN_PLACE)
        .ignore_calls(MAP_MENU_P3_IN_PLACE)
        .inputs(&inputs)
        .max_cases(24)
        .max_calls(600)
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

/// [`wheel_diff`] with the default state writer, for the tests.
trait InWheelArena {
    fn in_wheel(self, addr: u32, args: &'static [Arg], extra: &'static [u32]) -> Diff;
}

impl InWheelArena for Diff {
    fn in_wheel(self, addr: u32, args: &'static [Arg], extra: &'static [u32]) -> Diff {
        wheel_diff(self, addr, args, extra, put_wheel)
    }
}

/// `interface::interface_cpp::in_place::ADDRESSES` of `engine-typed`, written out: the guard's scan reads constants of the
/// test file, not path-qualified ones.
const INTERFACE_CPP_IN_PLACE_IN_PLACE: &[u32] = &[
    0x004b_7210,
    0x0093_73f0,
    0x00a0_9030,
    0x0071_4f00,
    0x0071_4f70,
    0x0058_6150,
    0x0070_4370,
    0x0046_0fb0,
    0x178,
    0x0060_2170,
    0x1dc,
    0x0064_4640,
    0x0087_4480,
    0x009b_4440,
    0x009b_7010,
    0x0071_4d70,
    0x0098_4f60,
    0x18,
    0x009b_df60,
    0x005e_3fc0,
    0x004f_d3c0,
    0x0059_bb30,
    0x0070_37c0,
    0x0056_c7f0,
    0x0055_9450,
    0x0072_6070,
    0x0084_e3a0,
    0xc,
    0x0057_cbe0,
    0x0087_7720,
    0x007f_df30,
    0x004a_4020,
    0x005b_6f70,
    0x0097_4d90,
    0x0040_3df0,
    0x0043_d4d0,
    0x0040_3e20,
    0x0040_37b0,
    0x0040_3970,
    0x0040_39c0,
    0x0040_3a00,
    0x0040_3d30,
    0x00ec_61c0,
    0x0041_8900,
    0x0048_3710,
    0x0077_32b0,
    0x004f_b070,
    0x004e_a970,
    0x004d_e070,
    0x004d_e0c0,
    0x004d_e0d0,
    0x00a7_1b70,
    0x005b_d5b0,
    0x005b_d5c0,
    0x005b_d580,
];

/// `interface::interface_cpp_p2::IN_PLACE` of `engine-typed`, written out: the guard's scan reads constants of the
/// test file, not path-qualified ones.
const INTERFACE_CPP_P2_IN_PLACE: &[u32] = &[
    0x0047_ee30,
    0x12,
    0x0084_3150,
    0x14,
    0x0098_2bc0,
    0x15,
    0x004a_8f20,
    0x0070_b8d0,
    0x0040_8d60,
    0x008d_f040,
    0x80,
    0x0078_24b0,
    0x84,
    0x0097_ae90,
    0xbc,
    0x004f_d400,
    0xa0,
    0x004d_c200,
    0x004d_c1f0,
    0x0043_c4b0,
    0x0045_cd60,
    0x28,
    0x0040_1170,
    0x0052_9ea0,
    0x20,
    0x0052_6ac0,
    0x24,
    0x0068_3520,
    0x0068_15c0,
    0x0044_ddc0,
    0x008d_8520,
    0x68,
    0x004d_1360,
    0x7bc,
    0x004c_0bd0,
    0x80,
    0x0051_4450,
    0x08,
    0x004b_e180,
    0x17c,
    0x0066_3b60,
    0x19c,
    0x0066_3b40,
    0xc4,
    0x0040_8da0,
    0x0040_ebd0,
    0x0040_e210,
    0x0098_4f60,
    0x18,
];

/// `interface::menu_manager::IN_PLACE` of `engine-typed`, written out: the guard's scan reads constants of the
/// test file, not path-qualified ones.
const MENU_MANAGER_IN_PLACE: &[u32] = &[
    0x0041_a250,
    0x0063_3c90,
    0x0066_94e0,
    0x0063_17a0,
    0x007b_52d0,
    0x00a1_c4a0,
    0x0096_a2d0,
    0x0070_ede0,
    0x3f5,
    0x004f_d3a0,
    0x74,
    0x0067_1d10,
    0x30,
    0x007a_f430,
    0x20,
    0x0071_6980,
];

/// `interface::menu_manager_p2::IN_PLACE` of `engine-typed`, written out: the guard's scan reads constants of the
/// test file, not path-qualified ones.
const MENU_MANAGER_P2_IN_PLACE: &[u32] = &[0x006e_cd40, 0x0064_7b70, 0x007a_1950];

/// `interface::item_list_box::IN_PLACE` of `engine-typed`, written out: the guard's scan reads constants of the
/// test file, not path-qualified ones.
const ITEM_LIST_BOX_IN_PLACE: &[u32] = &[0x0082_56d0, 0x007a_62e0, 0x0040_4920];

/// `interface::small_units::IN_PLACE` of `engine-typed`, written out: the guard's scan reads constants of the
/// test file, not path-qualified ones.
const SMALL_UNITS_IN_PLACE: &[u32] = &[0x006e_6da0, 0x005a_e380];

/// `interface::stats_menu::IN_PLACE` of `engine-typed`, written out: the guard's scan reads constants of the
/// test file, not path-qualified ones.
const STATS_MENU_IN_PLACE: &[u32] = &[
    0x0081_0fd0,
    0x98,
    0x0040_3c80,
    0x0082_5c00,
    0x14,
    0x0040_3e60,
    0x58,
    0x0058_cba0,
    0x0040_3ea0,
    0x10,
    0x0040_3ee0,
    0x0040_3c60,
    0x0040_3ba0,
    0x0055_b980,
    0x2c,
    0x0083_3c20,
    0x10,
    0x005f_65d0,
    0x0073_ac90,
    0x007b_5370,
    0x0070_ed80,
    0x0045_3a70,
    0x0040_6db0,
    0x0040_39a0,
    0x004d_5e00,
    0x3eb,
    0x0096_11e0,
    0x18,
    0x009c_1a50,
    0x90,
    0x0040_4730,
    0x0040_8b50,
    0x0040_6d70,
    0x44,
    0x0042_f5a0,
    0x005a_e380,
    0x0061_55c0,
    0x44,
    0x48,
];

/// `interface::map_menu_p2::IN_PLACE` of `engine-typed`, written out: the guard's scan reads constants of the
/// test file, not path-qualified ones.
const MAP_MENU_P2_IN_PLACE: &[u32] = &[
    0x0043_8220,
    0x009c_8640,
    0x60,
    0x004f_d380,
    0x70,
    0x0044_edb0,
    0x10,
    0x005c_bb50,
    0x6b8,
    0x0096_6a50,
    0x5e4,
    0x004f_adc0,
    0x74,
    0x0046_1150,
    0x98,
    0x005f_5930,
    0x5c,
    0x005a_60d0,
    0x70,
    0x005a_6150,
    0x70,
    0x005d_ef70,
    0x70,
    0x005e_3fa0,
    0x6c,
    0x006a_1b60,
    0x54,
    0x005a_5dc0,
    0x20,
    0x005e_c330,
    0x0059_e400,
    0x3c,
    0x0044_0da0,
    0x800,
    0x0077_00d0,
    0x91,
];

/// `interface::map_menu_p3::IN_PLACE` of `engine-typed`, written out: the guard's scan reads constants of the
/// test file, not path-qualified ones.
const MAP_MENU_P3_IN_PLACE: &[u32] = &[
    0x0046_0140,
    0x10,
    0x008d_6f30,
    0x40,
    0x0045_2dc0,
    0x0041_6870,
    0x0071_7e50,
];

#[test]
fn get_class_answers_0x433() {
    Diff::new(entry!(
        0x0075_4bf0,
        interface::companion_wheel_menu::companion_wheel_menu_get_class(
            Ptr<CompanionWheelMenu>,
        ) -> u32
    ))
    .in_wheel(0x0075_4bf0, &[Arg::Ptr], &[0, 1, 2, 3])
    .run()
    .assert_same();
}
#[test]
fn scalar_deleting_destructor_frees_with_bit_0() {
    Diff::new(entry!(
        0x0075_4c30,
        interface::companion_wheel_menu::companion_wheel_menu_scalar_deleting_destructor(
            Ptr<CompanionWheelMenu>,
            u32,
        )
            -> Ptr<
            CompanionWheelMenu,
        >
    ))
    .in_wheel(0x0075_4c30, &[Arg::Menu, Arg::Byte], &[0, 1, 2, 3])
    .run()
    .assert_same();
}
#[test]
fn destructor_talks_when_asked() {
    Diff::new(entry!(
        0x0075_4c60,
        interface::companion_wheel_menu::fn_00754c60(Ptr<CompanionWheelMenu>)
    ))
    .in_wheel(0x0075_4c60, &[Arg::Menu], &[0, 1, 2, 3, 4, 5, 6, 7])
    .run()
    .assert_same();
}
#[test]
fn create_companion_wheel_menu() {
    Diff::new(entry!(
        0x0075_4cf0,
        interface::companion_wheel_menu::companion_wheel_menu_create_companion_wheel_menu(u32) -> bool
    ))
    .in_wheel(0x0075_4cf0, &[Arg::Word], &[0, 1, 2, 3])
    .run()
    .assert_same();
}
#[test]
fn should_open_needs_a_speaking_friendly_actor() {
    Diff::new(entry!(
        0x0075_4d90,
        interface::companion_wheel_menu::companion_wheel_menu_get_should_companion_wheel_open(u32) -> bool
    ))
    .in_wheel(0x0075_4d90, &[Arg::Word], &[0, 1, 2, 3])
    .run()
    .assert_same();
}
#[test]
fn create_reads_the_flags_and_shows_the_wheel() {
    Diff::new(entry!(
        0x0075_4de0,
        interface::companion_wheel_menu::companion_wheel_menu_create(u32) -> u32
    ))
    .in_wheel(
        0x0075_4de0,
        &[Arg::Word],
        &[
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0x40, 0x80, 0x100, 0x200, 0x400, 0x140,
        ],
    )
    .run()
    .assert_same();
}
#[test]
fn menu_class_without_object() {
    Diff::new(entry!(
        0x0075_5260,
        interface::companion_wheel_menu::fn_00755260() -> u32
    ))
    .in_wheel(0x0075_5260, &[], &[0, 1, 2, 3])
    .run()
    .assert_same();
}
#[test]
fn close_fades_the_bark_and_the_menu() {
    Diff::new(entry!(
        0x0075_5270,
        interface::companion_wheel_menu::companion_wheel_menu_close(u8)
    ))
    .in_wheel(0x0075_5270, &[Arg::Byte], &[0, 1, 2, 3, 0x40])
    .run()
    .assert_same();
}
#[test]
fn do_click_dispatches_by_button() {
    Diff::new(entry!(
        0x0075_52e0,
        interface::companion_wheel_menu::companion_wheel_menu_do_click(
            Ptr<CompanionWheelMenu>,
            i32,
            u32,
        )
    ))
    .in_wheel(
        0x0075_52e0,
        &[Arg::Menu, Arg::Int, Arg::Word],
        &[0, 1, 2, 3],
    )
    .run()
    .assert_same();
}
#[test]
fn do_idle_clears_the_subtitle_and_turns_the_stick_into_an_angle() {
    Diff::new(entry!(
        0x0075_5480,
        interface::companion_wheel_menu::companion_wheel_menu_do_idle(Ptr<CompanionWheelMenu>)
    ))
    .in_wheel(
        0x0075_5480,
        &[Arg::Menu],
        &[
            0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x2b,
        ],
    )
    .run()
    .assert_same();
}
#[test]
fn fn_00755660_passes_the_float_on() {
    Diff::new(entry!(
        0x0075_5660,
        interface::companion_wheel_menu::fn_00755660(f32) -> f64
    ))
    .in_wheel(0x0075_5660, &[Arg::F32], &[0, 1, 2, 3])
    .run()
    .assert_same();
}
#[test]
fn fn_00755680_reads_the_managers_byte() {
    Diff::new(entry!(
        0x0075_5680,
        interface::companion_wheel_menu::fn_00755680(Ptr) -> bool
    ))
    .in_wheel(0x0075_5680, &[Arg::Ptr], &[0, 1, 2, 3])
    .run()
    .assert_same();
}
#[test]
fn do_gamepad_clicks_the_selection_or_close() {
    Diff::new(entry!(
        0x0075_56b0,
        interface::companion_wheel_menu::companion_wheel_menu_do_gamepad(
            Ptr<CompanionWheelMenu>,
            i32,
            u32,
        ) -> bool
    ))
    .in_wheel(
        0x0075_56b0,
        &[Arg::Menu, Arg::Int, Arg::Word],
        &[0, 1, 2, 3, 4, 5],
    )
    .run()
    .assert_same();
}
#[test]
fn do_enter_highlights_buttons_0_to_7_and_11() {
    Diff::new(entry!(
        0x0075_5760,
        interface::companion_wheel_menu::companion_wheel_menu_do_enter(
            Ptr<CompanionWheelMenu>,
            i32,
            u32,
        )
    ))
    .in_wheel(
        0x0075_5760,
        &[Arg::Menu, Arg::Int, Arg::Word],
        &[0, 1, 2, 3, 4, 5],
    )
    .run()
    .assert_same();
}
#[test]
fn set_button_as_highlighted_moves_the_selection() {
    Diff::new(entry!(
        0x0075_57d0,
        interface::companion_wheel_menu::companion_wheel_menu_set_button_as_highlighted(
            Ptr<CompanionWheelMenu>,
            i32,
            u8,
        )
    ))
    .in_wheel(
        0x0075_57d0,
        &[Arg::Menu, Arg::Int, Arg::Byte],
        &[0, 1, 2, 3, 4, 5, 6, 7],
    )
    .run()
    .assert_same();
}
#[test]
fn highlight_by_angle_snaps_and_finds_the_radial_tile() {
    Diff::new(entry!(
        0x0075_5c50,
        interface::companion_wheel_menu::companion_wheel_menu_set_button_as_highlighted_ov2(
            Ptr<CompanionWheelMenu>,
            u32,
        )
    ))
    .in_wheel(0x0075_5c50, &[Arg::Menu, Arg::F32], &[0, 1, 2, 3, 4, 5])
    .run()
    .assert_same();
}
#[test]
fn fn_00755d90_sets_the_context_tile() {
    Diff::new(entry!(
        0x0075_5d90,
        interface::companion_wheel_menu::fn_00755d90(Ptr<CompanionWheelMenu>, u32)
    ))
    .in_wheel(0x0075_5d90, &[Arg::Menu, Arg::Word], &[0, 1, 2, 3])
    .run()
    .assert_same();
}
#[test]
fn context_text_formats_the_values() {
    Diff::new(entry!(
        0x0075_5dc0,
        interface::companion_wheel_menu::companion_wheel_menu_set_button_context_text(
            Ptr<CompanionWheelMenu>,
            i32,
        )
    ))
    .in_wheel(0x0075_5dc0, &[Arg::Menu, Arg::Int], &[0, 1, 2, 3, 4, 5])
    .run()
    .assert_same();
}
#[test]
fn toggle_near_far() {
    Diff::new(entry!(
        0x0075_60c0,
        interface::companion_wheel_menu::companion_wheel_menu_do_toggle_near_far(
            Ptr<CompanionWheelMenu>,
        )
    ))
    .in_wheel(0x0075_60c0, &[Arg::Menu], &[0, 1, 2, 3])
    .run()
    .assert_same();
}
#[test]
fn toggle_aggressive_passive_sets_the_variable() {
    Diff::new(entry!(
        0x0075_61b0,
        interface::companion_wheel_menu::companion_wheel_menu_do_toggle_aggressive_passive(
            Ptr<CompanionWheelMenu>,
        )
    ))
    .in_wheel(0x0075_61b0, &[Arg::Menu], &[0, 1, 2, 3])
    .run()
    .assert_same();
}
#[test]
fn toggle_ranged_melee_needs_a_companion() {
    Diff::new(entry!(
        0x0075_62b0,
        interface::companion_wheel_menu::companion_wheel_menu_do_toggle_ranged_melee(
            Ptr<CompanionWheelMenu>,
        )
    ))
    .in_wheel(0x0075_62b0, &[Arg::Menu], &[0, 1, 2, 3])
    .run()
    .assert_same();
}
#[test]
fn toggle_stay_follow() {
    Diff::new(entry!(
        0x0075_63a0,
        interface::companion_wheel_menu::companion_wheel_menu_do_toggle_stay_follow(
            Ptr<CompanionWheelMenu>,
        )
    ))
    .in_wheel(0x0075_63a0, &[Arg::Menu], &[0, 1, 2, 3])
    .run()
    .assert_same();
}
#[test]
fn trade_closes_and_runs_its_command() {
    Diff::new(entry!(
        0x0075_68d0,
        interface::companion_wheel_menu::fn_007568d0(Ptr<CompanionWheelMenu>)
    ))
    .in_wheel(0x0075_68d0, &[Arg::Menu], &[0, 1, 2, 3])
    .run()
    .assert_same();
}
#[test]
fn inventory_button_opens_the_companions_inventory() {
    Diff::new(entry!(
        0x0075_6930,
        interface::companion_wheel_menu::fn_00756930(Ptr<CompanionWheelMenu>)
    ))
    .in_wheel(0x0075_6930, &[Arg::Menu], &[0, 1, 2, 3])
    .run()
    .assert_same();
}
#[test]
fn talk_button_marks_the_talk_and_closes() {
    Diff::new(entry!(
        0x0075_6960,
        interface::companion_wheel_menu::fn_00756960(Ptr<CompanionWheelMenu>)
    ))
    .in_wheel(0x0075_6960, &[Arg::Menu], &[0, 1, 2, 3])
    .run()
    .assert_same();
}
#[test]
fn talk_to_runs_its_paths() {
    Diff::new(entry!(
        0x0075_6980,
        interface::companion_wheel_menu::fn_00756980(Ptr<CompanionWheelMenu>)
    ))
    .in_wheel(
        0x0075_6980,
        &[Arg::Menu],
        &[
            8, 9, 10, 11, 12, 13, 14, 15, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f,
        ],
    )
    .run()
    .assert_same();
}
#[test]
fn reactivity_bark_speaks_and_shows_the_subtitle() {
    Diff::new(entry!(
        0x0075_73d0,
        interface::companion_wheel_menu::companion_wheel_menu_play_reactivity_bark(
            Ptr<CompanionWheelMenu>,
            u32,
        )
    ))
    .in_wheel(0x0075_73d0, &[Arg::Menu, Arg::Word], &[0, 1, 2, 3, 4, 5])
    .run()
    .assert_same();
}
#[test]
fn follower_command_runs_both_result_scripts() {
    Diff::new(entry!(
        0x0075_75b0,
        interface::companion_wheel_menu::companion_wheel_menu_run_follower_command_script(
            Ptr<CompanionWheelMenu>,
            u32,
        )
    ))
    .in_wheel(0x0075_75b0, &[Arg::Menu, Arg::Word], &[0, 1, 2, 3])
    .run()
    .assert_same();
}
#[test]
fn subtitle_shows_and_times() {
    Diff::new(entry!(
        0x0075_7690,
        interface::companion_wheel_menu::companion_wheel_menu_display_companion_wheel_subtitle(
            Ptr<CompanionWheelMenu>,
            u32,
            u32,
            u32,
            u32,
            u32,
        )
    ))
    .in_wheel(
        0x0075_7690,
        &[
            Arg::Menu,
            Arg::Word,
            Arg::Word,
            Arg::Word,
            Arg::Word,
            Arg::Word,
        ],
        &[0, 1, 2, 3, 4, 5],
    )
    .run()
    .assert_same();
}
