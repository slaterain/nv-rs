//! The differential test of the AI family's `ProcessLists` passes (`engine_typed::ai::process_lists`)
//! against their translations: the level-0 update with the followers (`0096bcd0`), the animation
//! step (`0096cca0`), `Actor::Update` for the actors to process (`0096c7c0`), the visitor pass
//! (`0096bbc0`), the slot-0x350 pass and its task (`0096cda0`, `0096cf60`), the ragdoll pass and
//! its byte (`0096cb50`, `0096cc80`), the fade-in skip (`0096cfa0`), the player's followers check
//! (`0096d520`), the movement pass (`0096db30`), the detection pass (`0096c330`), the magic pass
//! (`009784c0`), the temporary change list and its followers (`0096e870`, `0096e9b0`), the package
//! check's test (`008b0520`) and the two byte setters (`008c8bd0`, `008c8fd0`).
//!
//! The world of a seed: the process lists with their process array (levels 0 and 1), its actors
//! (objects with their own vtables whose slots log and answer a word each, form flags, a parent
//! cell, `bProcessMe`, a process object with its level and its own slot 0x24), some actors'
//! followers (a followers extra and its list, the followers' packages of procedure 1, 7 or other,
//! their own extra packages) and the player. The process array's start, end and element store,
//! the followers extra, the extra package, the follower removal, the hour setter and every other
//! callee outside the AI family are stand-ins that log their words; the AI family's callees and the
//! leaf tests run on both sides.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::ai::{process_lists, AI};
use engine_typed::cell_refs::CELL_REFS;

/// The scene family's functions these tests reach through `typed_call!`: their own tests run them,
/// so here they go by address.
const NATIVES_BY_ADDRESS: &[u32] = &[0x0046_ffb0, 0x0047_02f0, 0x0047_0470];

const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The log (a count, then tag and word pairs) and the stand-ins' answers (one word a tag).
const LOG: u32 = 0x0300_0000;
const ANSWERS: u32 = LOG + 0x3f00;
const MAX_CALLS: usize = 20_000;
/// The player, the updates-disabled byte, the frame timer's time and the float the resting
/// characters regain.
const PLAYER: u32 = 0x011d_ea3c;
const UPDATES_DISABLED: u32 = 0x011e_0e34;
const FRAME_TIME: u32 = 0x011f_6394 + 0xc;
const REST_AMOUNT: u32 = 0x0101_62c0;
/// The float the player's followers get (`01084838`), the tasklet switch's value (`011f126c` +4), the
/// fader manager, the two settings the detection pass reads (+4: their values) and where the
/// stand-ins find the fader's alpha.
const FOLLOWER_DELAY: u32 = 0x0108_4838;
const TASKLET_BYTE: u32 = 0x011f_1270;
const FADER: u32 = 0x011d_8804;
const CLOSE_SETTING: u32 = 0x011c_cf94;
const REPORT_SETTING: u32 = 0x011d_13c8;
const ALPHA: u32 = 0x011d_8808;
/// Where the stand-ins find an actor's followers extra (its extra list +0x20) and its extra
/// package (the list +0x28).
const FOLLOWERS_AT: u32 = 0x20;
const EXTRA_PACKAGE_AT: u32 = 0x28;
/// The world's seeds.
const SEEDS: [u32; 256] = seeds();

const fn seeds() -> [u32; 256] {
    let mut s = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        s[i] = i as u32 + 1;
        i += 1;
    }
    s
}

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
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

fn log_words(e: &mut Engine, tag: u32, a: &[u32]) {
    for (i, w) in (0u32..).zip(a) {
        log(e, tag | (i << 16), *w);
    }
}

/// A stand-in that logs its words under `TAG` and answers the tag's word.
fn logged<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, TAG, a);
    ret(e.mem.u32(ANSWERS + 4 * (TAG & 0x3f)))
}

/// A callee of the magic update or the regeneration: logs its words under `TAG`, answers 0.
fn generic<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, TAG, a);
    Ret::default()
}

/// The stand-in for a slot: logs the slot and its words, answers the object's answer for it (the
/// word at its vtable + `VT_SLOTS` + the slot).
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, 0x8000 | SLOT, a);
    let vt = e.mem.u32(a[0]);
    ret(e.mem.u32(vt + VT_SLOTS + SLOT))
}

/// The stand-in for a slot answering a float: logs like [`slot`], answers the object's word for it
/// as a float in `ST0`.
fn slot_float<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, 0x8000 | SLOT, a);
    let vt = e.mem.u32(a[0]);
    Ret {
        st0: f64::from(f32::from_bits(e.mem.u32(vt + VT_SLOTS + SLOT))),
        ..Ret::default()
    }
}

/// A stand-in that logs its words under `TAG` and answers the float at `AT` in `ST0`.
fn logged_float<const TAG: u32, const AT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, TAG, a);
    Ret {
        st0: f64::from(f32::from_bits(e.mem.u32(AT))),
        ..Ret::default()
    }
}

/// Appends `item` to the list at `list` (its first node in place: item, next).
fn append(e: &mut Engine, list: u32, item: u32) {
    if e.mem.u32(list) == 0 && e.mem.u32(list + 4) == 0 {
        e.mem.set_u32(list, item);
        return;
    }
    let mut node = list;
    while e.mem.u32(node + 4) != 0 {
        node = e.mem.u32(node + 4);
    }
    let added = e.mem.alloc(8);
    e.mem.set_u32(added, item);
    e.mem.set_u32(node + 4, added);
}

/// The seed's word stream.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as u32
    }
    fn pick(&mut self, from: &[u32]) -> u32 {
        from[(self.next() as usize) % from.len()]
    }
}

/// An object of `size` bytes with its own vtable of stand-in slots answering 0.
fn object(e: &mut Engine, size: u32) -> u32 {
    let vt = e.mem.alloc(2 * VT_SLOTS);
    for at in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + at, VT_FN + at);
    }
    let o = e.mem.alloc(size);
    e.mem.set_u32(o, vt);
    o
}

fn answer(e: &mut Engine, object: u32, slot: u32, word: u32) {
    let vt = e.mem.u32(object);
    e.mem.set_u32(vt + VT_SLOTS + slot, word);
}

/// The stand-ins and the exe's data.
fn stand_ins(e: &mut Engine) {
    e.map(LOG, 0x4000);
    for page in [
        0x0101_2000,
        0x0101_6000,
        0x0103_0000,
        0x011c_c000,
        0x011c_d000,
        0x011d_0000,
        0x011d_1000,
        0x011d_8000,
        0x0101_7000,
        0x0108_4000,
        0x011d_e000,
        0x011e_0000,
        0x011f_1000,
        0x011f_2000,
        0x011f_6000,
        0x0120_2000,
        0x0102_9000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f32(REST_AMOUNT, 2.0);
    // The exe's doubles 0.0 and 1.0 the translations compare with, 1000.0 (milliseconds a second)
    // and the float the player's followers get (`01084838`).
    e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
    e.mem.set_u64(0x0101_7b70, 1000.0f64.to_bits());
    e.mem.set_f32(FOLLOWER_DELAY, 0.25);
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x0 0x10 0x20 0x24 0x48 0x70 0xc8 0xd8 0x100 0x160 0x1d0 0x20c 0x220 0x224 0x22c 0x25c 0x268 0x27c 0x280 0x288 0x28c 0x2b0 0x2b8 0x2d8 0x2f8 0x348 0x350 0x360 0x3ac 0x434 0x5f8 0x5fc
        0x4 0xc 0x14 0x30 0x34 0x40 0x144 0x148 0x3d8 0x3dc 0x3e8 0x700);
    e.register(VT_FN + 0x2b4, slot_float::<0x2b4>);
    e.register(VT_FN + 0x4b0, slot_float::<0x4b0>);
    e.register(VT_FN + 0x610, slot::<0x610>);
    // The process array: a level's start (+0x10) and end (+0x20) and the element store (+4).
    e.register(0x005d_e0f0, |e, a| {
        log_words(e, 0x50, a);
        ret(e.mem.u32(a[0] + 0x10 + 4 * a[1]))
    });
    e.register(0x005b_e5c0, |e, a| {
        log_words(e, 0x51, a);
        ret(e.mem.u32(a[0] + 0x20 + 4 * a[1]))
    });
    e.register(0x0096_8670, |e, a| {
        log_words(e, 0x52, a);
        let elements = e.mem.u32(a[0] + 4);
        ret(e.mem.u32(elements + 4 * a[1]))
    });
    // The followers extra and the extra package of an extra list.
    e.register(0x0042_2700, |e, a| {
        log_words(e, 0x53, a);
        ret(e.mem.u32(a[0] + FOLLOWERS_AT))
    });
    e.register(0x0041_cb10, |e, a| {
        log_words(e, 0x54, a);
        ret(e.mem.u32(a[0] + EXTRA_PACKAGE_AT))
    });
    // The follower removed from the extra: a list with only that follower left is emptied.
    e.register(0x0042_2690, |e, a| {
        log_words(e, 0x56, a);
        let followers = e.mem.u32(a[0] + FOLLOWERS_AT);
        if followers != 0 {
            let first = e.mem.u32(followers + 0xc);
            if first != 0 && e.mem.u32(first) == a[1] && e.mem.u32(first + 4) == 0 {
                e.mem.set_u32(first, 0);
            }
        }
        ret(0)
    });
    // The process's hour (`ProcessSetHour`).
    e.register(0x0069_3d50, |e, a| {
        log_words(e, 0x57, a);
        e.mem.set_u32(a[0] + 0x20, a[1]);
        ret(0)
    });
    // `Calendar::GetHour`: 12.5.
    e.register(0x0086_7da0, |e, a| {
        log_words(e, 0x58, a);
        Ret {
            st0: 12.5,
            ..Ret::default()
        }
    });
    // The lists: a new one (allocated, then constructed empty), an item added (by its address), a
    // value pushed (by its address), emptied and deleted.
    e.register(0x0040_1000, |e, a| {
        log_words(e, 0x59, a);
        ret(e.mem.alloc(a[0].max(4)))
    });
    e.register(0x0096_a2d0, |e, a| {
        log_words(e, 0x5a, a);
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, 0);
        ret(a[0])
    });
    e.register(0x0090_5820, |e, a| {
        log_words(e, 0x5b, a);
        let item = e.mem.u32(a[1]);
        append(e, a[0], item);
        ret(0)
    });
    e.register(0x005a_e3d0, |e, a| {
        log_words(e, 0x5c, a);
        let item = e.mem.u32(a[1]);
        append(e, a[0], item);
        ret(0)
    });
    e.register(0x0047_0470, |e, a| {
        log_words(e, 0x5d, a);
        if a[0] != 0 {
            e.mem.set_u32(a[0], 0);
            e.mem.set_u32(a[0] + 4, 0);
        }
        ret(0)
    });
    // The cell's test: the cell's first word.
    e.register(0x0045_0ff0, |e, a| {
        log_words(e, 0x5e, a);
        ret(e.mem.u32(a[0]))
    });
    e.register(0x0047_02f0, logged::<0x01>);
    e.register(0x0042_2720, logged::<0x02>);
    e.register(0x0040_4eb0, logged::<0x03>);
    e.register(0x0040_4ee0, logged::<0x04>);
    // The passes AI threads 1 and 2 add: the tasklet switch's value, the scrap array (made with
    // an element block, pushed onto, destroyed), the task's build and run.
    e.register(0x0040_8d60, |e, a| {
        log_words(e, 0x60, a);
        ret(TASKLET_BYTE)
    });
    e.register(0x0097_8ae0, |e, a| {
        log_words(e, 0x61, a);
        let block = e.mem.alloc(0x40);
        e.mem.set_u32(a[0] + 4, block);
        e.mem.set_u32(a[0] + 8, 0);
        ret(a[0])
    });
    e.register(0x007c_b2e0, |e, a| {
        let item = e.mem.u32(a[1]);
        log_words(e, 0x62, &[a[0], item]);
        let n = e.mem.u32(a[0] + 8);
        let block = e.mem.u32(a[0] + 4);
        e.mem.set_u32(block + 4 * n, item);
        e.mem.set_u32(a[0] + 8, n + 1);
        ret(0)
    });
    e.register(0x0097_8b60, logged::<0x0d>);
    e.register(0x0087_cf10, logged::<0x0e>);
    e.register(0x00c4_4c90, logged::<0x0f>);
    // The ragdoll controller's test (its first word), the node's test, the dialogue with the
    // player, the ragdoll update's ragdoll animation (its first call) and controller test, the
    // fade-in skip.
    e.register(0x0055_2490, |e, a| {
        log_words(e, 0x63, a);
        ret(e.mem.u32(a[0]))
    });
    e.register(0x0055_2470, logged::<0x20>);
    // The interface's dialogue test (`IsInDialoguewithPlayer`'s first question; the process's
    // slot 0x2d8 its second).
    e.register(0x0070_50d0, logged::<0x21>);
    e.register(0x00c7_d630, logged::<0x22>);
    e.register(0x0049_55a0, generic::<0x40f>);
    e.register(0x008f_f030, logged::<0x23>);
    // The movement pass: the milliseconds, the process's move and the two other objects' moves.
    e.register(0x0082_5c00, logged::<0x25>);
    e.register(0x008e_51b0, logged::<0x26>);
    e.register(0x009b_ec10, logged::<0x27>);
    e.register(0x009a_e580, logged::<0x28>);
    // The detection pass: the distance to the player (the float at the actor's +0xf0), the test
    // before the check, the fader's alpha, the random spread (half the upper end), the reaction
    // test, the settings' values (+4), the insert near the player, the report and the removal of
    // the perceived actor, the empty-level call. The detection level, the attack test
    // (`Actor::GetShouldAttackActor`), the combat test and the behaviour test (the AI family's) run
    // as themselves: the player has no process, so its detection level is 0; the actor's
    // aggression is its cached values owner's slot 0x30, a faction pair's reaction (`0048c1b0`)
    // the reaction word, the player's acceptance of a faction (`005a2270`) the attack word; the
    // perception test and the faction changes answer 0 (the entry point is the magic update's,
    // below).
    e.register(0x0057_23b0, |e, a| {
        log_words(e, 0x64, a);
        Ret {
            st0: f64::from(e.mem.f32(a[0] + 0xf0)),
            ..Ret::default()
        }
    });
    e.register(0x0043_7bd0, logged::<0x29>);
    e.register(0x0070_14e0, logged_float::<0x65, ALPHA>);
    e.register(0x0047_6b70, |e, a| {
        log_words(e, 0x66, a);
        Ret {
            st0: f64::from(f32::from_bits(a[1])) * 0.5,
            ..Ret::default()
        }
    });
    e.register(0x0048_c1b0, logged::<0x2c>);
    e.register(0x005a_2270, logged::<0x2d>);
    e.register(0x0093_dee0, generic::<0x410>);
    e.register(0x0042_e800, generic::<0x412>);
    e.register(0x0070_5cf0, logged::<0x2f>);
    e.register(0x0040_3e20, |e, a| {
        log_words(e, 0x69, a);
        ret(a[0] + 4)
    });
    // The actors close to the player: the compare of two actors' distances (+0xf0).
    e.register(0x0097_0ee0, |e, a| {
        log_words(e, 0x6d, a);
        let (x, y) = (e.mem.f32(a[0] + 0xf0), e.mem.f32(a[1] + 0xf0));
        ret(if x < y { 0xffff_ffff } else { u32::from(x > y) })
    });
    e.register(0x0096_6f20, logged::<0x32>);
    e.register(0x0096_7350, logged::<0x33>);
    e.register(0x008c_8bb0, logged::<0x34>);
    // The temporary change list: whether it holds the actor, the desired level.
    e.register(0x005f_65d0, logged::<0x35>);
    e.register(0x0093_34b0, logged::<0x36>);
    // The package check's test: the actor's frame count (`00524c90`) and the node's test.
    e.register(0x0052_4c90, logged::<0x37>);
    e.register(0x00b4_e030, logged::<0x38>);
    // The magic update and the follower added. `Actor::UpdateMagic` and the rest's regeneration
    // (`008c3c40`, `0088b510`, `0088b5a0`, `0088b740`, this family's) run on both sides: their
    // callees by address log their words (0x400 on) and answer 0.
    macro_rules! generic_at {
        ($($i:literal => $a:literal),* $(,)?) => { $( e.register($a, generic::<$i>); )* };
    }
    generic_at!(
        0x401 => 0x0086_7950, 0x402 => 0x0048_f7f0, 0x403 => 0x005f_2420, 0x405 => 0x0081_8b10,
        0x406 => 0x0082_3c40, 0x407 => 0x0040_6d70, 0x408 => 0x0057_9670,
        0x40a => 0x0064_8b00, 0x40c => 0x0064_8050,
        0x40d => 0x0066_dda0, 0x40e => 0x005e_58f0,
    );
    // `Actor::AddFollower` (`008bc790`, this family's) adds through the extra data list's add.
    e.register(0x0042_2480, logged::<0x3b>);
    // The excess dead: the death test, `IsDead`, the actor's list (its extra data list's,
    // `0041dca0`, which the cell references' `0056ac90` asks), the fade, the stack list's
    // destructor.
    e.register(0x0057_7de0, logged::<0x3c>);
    e.register(0x0057_22c0, logged::<0x3d>);
    e.register(ENABLE_CHILDREN, logged::<0x3e>);
    e.register(0x008f_eb60, logged::<0x3f>);
    e.register(0x0046_ffb0, logged::<0x06>);
    // The imports the locks ask: `GetCurrentThreadId`, `InterlockedCompareExchange`,
    // `InterlockedIncrement` and `InterlockedDecrement`.
    e.register(0x00fd_f1d0, |_, _| ret(0x1234));
    e.register(0x00fd_f1bc, |e, a| {
        let old = e.mem.u32(a[0]);
        if old == a[2] {
            e.mem.set_u32(a[0], a[1]);
        }
        ret(old)
    });
    e.register(0x00fd_f1c0, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(0x00fd_f1c4, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.mem.set_u32(0x0101_6970, f32::MAX.to_bits());
}

/// A package of procedure `procedure`.
fn package(e: &mut Engine, procedure: u32) -> u32 {
    let p = e.mem.alloc(0x40);
    e.mem.set_u8(p + 0x20, procedure as u8);
    p
}

/// An actor of the seed: form flags, its slots' answers (a character or not, a 3D node, its
/// process's slot 0x24), a parent cell (passing its test or not), `bProcessMe`, a process object of
/// a level (or none); with `followers`, a followers extra whose list holds them.
fn actor(e: &mut Engine, r: &mut Rng, followers: &[u32]) -> u32 {
    let a = object(e, 0x190);
    // The magic caster (+0x88), target (+0x94) and actor value owner (+0xa4), embedded objects: the
    // actor's own vtable will do. The cached values' owner (+0xa8) has its own, whose slot 0x30
    // (the aggression) [`seed_passes`] answers.
    let vt = e.mem.u32(a);
    for at in [0x88, 0x94, 0xa4] {
        e.mem.set_u32(a + at, vt);
    }
    let owner = object(e, 4);
    let owner_vt = e.mem.u32(owner);
    e.mem.set_u32(a + 0xa8, owner_vt);
    let flags = r.pick(&[0, 0, 0, 0x20, 0x800, 0x0020_0000]);
    e.mem.set_u32(a + 8, flags);
    let character = r.pick(&[1, 1, 1, 0]);
    answer(e, a, 0x100, character);
    let node = r.pick(&[0, 0x0bad_0000, 0x0bad_0000]);
    answer(e, a, 0x1d0, node);
    let cell = match r.pick(&[0, 1, 2, 2]) {
        0 => 0,
        test => {
            let c = e.mem.alloc(8);
            e.mem.set_u32(c, test - 1);
            c
        }
    };
    e.mem.set_u32(a + 0x40, cell);
    e.mem.set_u8(a + 0xbc, r.pick(&[0, 1, 1]) as u8);
    let level = r.pick(&[0, 0, 0, 1, 0xffff_ffff]);
    if level != 0xffff_ffff {
        let process = object(e, 0x400);
        e.mem.set_u32(process + 0x28, level);
        e.mem.set_u32(a + 0x68, process);
    }
    if !followers.is_empty() {
        let extra = e.mem.alloc(0x20);
        let list = e.mem.alloc(8);
        for &f in followers {
            append(e, list, f);
        }
        e.mem.set_u32(extra + 0xc, list);
        e.mem.set_u32(a + 0x44 + FOLLOWERS_AT, extra);
    }
    a
}

/// A follower of the seed: a process of a level (or none), its current package (the process's slot
/// 0x22c) and extra package (procedure 1, 7 or another, or none).
fn follower(e: &mut Engine, r: &mut Rng) -> u32 {
    let f = object(e, 0x130);
    let vt = e.mem.u32(f);
    for at in [0x88, 0x94, 0xa4, 0xa8] {
        e.mem.set_u32(f + at, vt);
    }
    let level = r.pick(&[0, 1, 2, 0xffff_ffff]);
    if level != 0xffff_ffff {
        let process = object(e, 0x400);
        e.mem.set_u32(process + 0x28, level);
        e.mem.set_u32(f + 0x68, process);
    }
    for extra in [false, true] {
        let p = match r.pick(&[0, 1, 7, 3, 0]) {
            0 => 0,
            procedure => package(e, procedure),
        };
        if extra {
            e.mem.set_u32(f + 0x44 + EXTRA_PACKAGE_AT, p);
        } else if level != 0xffff_ffff {
            let process = e.mem.u32(f + 0x68);
            answer(e, process, 0x22c, p);
        }
    }
    f
}

/// The process lists of seed `seed`: level 0 of six actors (one null; some with followers, the
/// player among them now and then), level 1 of two; the stand-ins' answers and the globals.
fn world(e: &mut Engine, seed: u32) -> u32 {
    stand_ins(e);
    let mut r = Rng(0x9e37_79b9_7f4a_7c15 ^ ((u64::from(seed) << 20) | u64::from(seed)));
    let player = object(e, 0x700);
    e.mem.set_u32(PLAYER, player);
    let vt = e.mem.u32(player);
    e.mem.set_u32(player + 0xa8, vt);
    // The player's sleep time (`0094df60`: sleeping or resting while above 0).
    e.mem.set_u32(player + 0x654, u32::from(seed % 4 == 0));
    let mut level_0 = Vec::new();
    for i in 0..6 {
        if i == 4 && r.pick(&[0, 1]) == 1 {
            level_0.push(0);
            continue;
        }
        let followers: Vec<u32> = match r.pick(&[0, 1, 1, 2, 3]) {
            0 => Vec::new(),
            n => (0..n)
                .map(|_| match r.pick(&[0, 1, 1, 1, 2]) {
                    0 => 0,
                    2 => player,
                    _ => follower(e, &mut r),
                })
                .collect(),
        };
        level_0.push(actor(e, &mut r, &followers));
    }
    let level_1: Vec<u32> = (0..2).map(|_| actor(e, &mut r, &[])).collect();
    let lists = e.mem.alloc(0x10400);
    let array = lists + 4;
    let elements = e.mem.alloc(0x40);
    for (i, &a) in (0u32..).zip(level_0.iter().chain(&level_1)) {
        e.mem.set_u32(elements + 4 * i, a);
    }
    e.mem.set_u32(array + 4, elements);
    e.mem.set_u32(array + 0x10, 0);
    e.mem.set_u32(array + 0x20, 6);
    e.mem.set_u32(array + 0x14, 6);
    e.mem.set_u32(array + 0x24, 8);
    e.mem.set_u32(lists + 0x103b0, 0x55);
    e.mem
        .set_u8(UPDATES_DISABLED, r.pick(&[0, 0, 0, 0, 1]) as u8);
    e.mem
        .set_u32(FRAME_TIME, r.pick(&[0x3c88_8889, 0x7f80_0001]));
    e.mem.set_u32(ANSWERS + 4 * 7, r.pick(&[0, 1, 0x100]));
    e.mem.set_u32(ANSWERS + 4 * 0xa, r.pick(&[0, 1]));
    let actors: Vec<u32> = level_0.iter().chain(&level_1).copied().collect();
    seed_passes(e, seed, &actors);
    lists
}

/// A float's bits from the seed's picks.
const FLOATS: [u32; 5] = [0xbf80_0000, 0, 0x3f00_0000, 0x4120_0000, 0x7fc0_0000];
/// The processes' slot 0x4b0 (the excess dead's key): three different negatives, so the smallest
/// one's pick compares different values.
const DEAD_KEYS: [u32; 5] = [
    0xbf80_0000,
    0xbf00_0000,
    0x3f00_0000,
    0xc000_0000,
    0x7fc0_0000,
];

/// The fields the AI threads' other passes read, from a second word stream (so the first one's
/// picks stay as they were): each actor's ragdoll controller (+0xac, its first word the test's
/// answer), a 3D node object (slot 0x10's answer), the slots 0x160, 0x220, 0x224, 0x22c, 0x2b4 (a
/// float) and 0x360, the distance to the player (+0xf0) and the crouch byte (+0x104); its
/// process's leader (+0xc, which `00881650` reads at its +4 block's +8), slots 0x22c (a package of
/// procedure 5, 6 or 3, or none), 0x280, 0x360, 0x5fc and 0x70; and the switches, the callees'
/// answers, the actors' aggression (tag 0x2a's word) and the settings.
fn seed_passes(e: &mut Engine, seed: u32, actors: &[u32]) {
    let mut r = Rng(0x2545_f491_4f6c_dd1d ^ ((u64::from(seed) << 24) | u64::from(seed)));
    for &a in actors.iter().filter(|&&a| a != 0) {
        let ragdoll = match r.pick(&[0, 1, 2, 2]) {
            0 => 0,
            test => {
                let c = e.mem.alloc(0x240);
                e.mem.set_u32(c, test - 1);
                c
            }
        };
        e.mem.set_u32(a + 0xac, ragdoll);
        let vt = e.mem.u32(a);
        if e.mem.u32(vt + VT_SLOTS + 0x1d0) != 0 {
            let node = object(e, 0x20);
            answer(e, node, 0x10, r.pick(&[0, 1, 1]));
            answer(e, a, 0x1d0, node);
        }
        for s in [0x160, 0x220, 0x224, 0x22c, 0x360] {
            answer(e, a, s, r.pick(&[0, 0, 1]));
        }
        answer(e, a, 0x2b4, r.pick(&FLOATS));
        e.mem
            .set_u32(a + 0xf0, r.pick(&[0x42c8_0000, 0x459c_4000, 0x7fc0_0000]));
        e.mem.set_u8(a + 0x104, r.pick(&[0, 1]) as u8);
        let player = e.mem.u32(PLAYER);
        let leader = r.pick(&[0, actors[0], actors[1], actors[2], player]);
        let process = e.mem.u32(a + 0x68);
        if process != 0 {
            e.mem.set_u32(process + 0xc, leader);
        }
        e.mem.set_u32(a + 0x108, r.pick(&[0, 2, 2]));
        // The combat targets (+0x12c, `008bc700`'s array: its buffer +4 and count +8): the player
        // for an actor at rest (+0x108 0), another actor otherwise.
        let targets = e.mem.alloc(4);
        let at_rest = e.mem.u32(a + 0x108) == 0;
        e.mem
            .set_u32(targets, if at_rest { player } else { actors[0] });
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(array + 4, targets);
        e.mem.set_u32(array + 8, 1);
        e.mem.set_u32(a + 0x12c, array);
        let controller = match r.pick(&[0, 1, 1]) {
            0 => 0,
            _ => {
                let c = e.mem.alloc(0x600);
                e.mem
                    .set_u32(c + 0x5fc, r.pick(&[0x4120_0000, 0x42c8_0000, 0x7fc0_0000]));
                c
            }
        };
        // The character controller (its distance at +0x5fc, `008a3b50`): the process's slot 0x28c
        // (`009306d0`).
        let process = e.mem.u32(a + 0x68);
        if process != 0 {
            answer(e, process, 0x28c, controller);
            answer(e, process, 0x2d8, 1);
        }
        // The form's extra data (+0x20): its object at +0x30 answers slot 0x20.
        let form = e.mem.alloc(0xa0);
        let data = object(e, 0x10);
        answer(e, data, 0x20, r.pick(&[0, 0, 1]));
        let vt = e.mem.u32(data);
        e.mem.set_u32(form + 0x30, vt);
        e.mem.set_u32(a + 0x20, form);
        let process = e.mem.u32(a + 0x68);
        if process != 0 {
            let p = match r.pick(&[0, 0, 5, 6, 3]) {
                0 => 0,
                procedure => package(e, procedure),
            };
            answer(e, process, 0x22c, p);
            for s in [0x280, 0x360, 0x5fc, 0x70] {
                answer(e, process, s, r.pick(&[0, 1, 1]));
            }
            let p = match r.pick(&[0, 2, 2, 1]) {
                0 => 0,
                procedure => package(e, procedure),
            };
            answer(e, process, 0x27c, p);
            answer(e, process, 0x610, r.pick(&[0, 0, 1]));
            answer(e, process, 0x4b0, r.pick(&DEAD_KEYS));
        }
    }
    e.mem.set_u8(TASKLET_BYTE, r.pick(&[0, 1]) as u8);
    for tag in [0x20, 0x21, 0x29, 0x2e, 0x2f, 0x30, 0x35, 0x38] {
        e.mem.set_u32(ANSWERS + 4 * tag, r.pick(&[0, 0, 1]));
    }
    e.mem
        .set_u32(ANSWERS + 4 * 0x25, r.pick(&[0, 1500, 123_456]));
    let aggression = r.pick(&[0, 1, 2, 3]);
    e.mem.set_u32(ANSWERS + 4 * 0x2a, aggression);
    for &a in actors.iter().filter(|&&a| a != 0) {
        answer(e, a + 0xa8, 0x30, aggression);
    }
    e.mem
        .set_u32(ANSWERS + 4 * 0x2b, r.pick(&[0, 1, 2, 3, 0xffff_ffff]));
    e.mem.set_u32(ANSWERS + 4 * 0x2c, r.pick(&[0, 1, 2, 3]));
    e.mem.set_u32(ANSWERS + 4 * 0x2d, r.pick(&[0, 0, 1]));
    e.mem.set_u32(ANSWERS + 4 * 0x36, r.pick(&[0, 1, 2]));
    e.mem.set_u32(
        ALPHA,
        r.pick(&[0, 0, 0x3f00_0000, 0x7fc0_0000, 0xbf80_0000]),
    );
    e.mem.set_u32(FADER, 0x00fa_de00);
    e.mem
        .set_u32(CLOSE_SETTING + 4, r.pick(&[0x447a_0000, 0x42c8_0000]));
    // The report's level: -1.0 (the player's detection level 0 is above it), 2.0 or a NaN.
    e.mem.set_u32(
        REPORT_SETTING + 4,
        r.pick(&[0xbf80_0000, 0x4000_0000, 0x7fc0_0000]),
    );
    e.mem.set_u32(0x0103_0ff0, 0x3f4c_cccd);
    e.mem
        .set_u32(0x0101_712c, r.pick(&[0x40a0_0000, 0x3f00_0000]));
    e.mem.set_u32(0x011c_de30, r.pick(&[2, 5, 50]));
    // The excess dead's settings: the timers, the collected and seen minimums.
    for at in [0x011d_0a88, 0x011d_1534] {
        e.mem.set_u32(at, r.pick(&[0x4120_0000, 0x7fc0_0000]));
    }
    for at in [0x011d_0cdc, 0x011d_0968] {
        e.mem.set_u32(at, r.pick(&[0, 1, 2]));
    }
    for at in [0x011d_09a4, 0x011d_08fc] {
        e.mem.set_u32(at, r.pick(&[0, 3, 30]));
    }
    for tag in [0x3c, 0x3d] {
        e.mem.set_u32(ANSWERS + 4 * tag, r.pick(&[0, 0, 0, 1]));
    }
    // The actor's list (`0041dca0`): none, or a list that is empty or holds a word.
    let list = e.mem.alloc(8);
    e.mem.set_u32(ANSWERS + 4 * 0x3e, r.pick(&[0, 0, 0, list]));
    e.mem.set_u32(list, r.pick(&[0, 0x0bad_0000]));
    // The exe's bodies in the character test and the excess dead's two process slots, for half
    // the seeds (drawn last, so the picks above stay as they were).
    if r.pick(&[0, 1]) == 1 {
        for &a in actors.iter().filter(|&&a| a != 0) {
            real_bodies(e, a);
        }
    }
}

/// The exe's bodies the typed passes answer in place: an actor's slot 0x100 (`Actor`'s `008d0360`
/// for a character, a reference's `0047c850` otherwise) and its process's slots 0x4b0 and 0x610
/// (`HighProcess`' `008d8f90` and `008d9610`, the words they read set to the stand-ins' answers).
fn real_bodies(e: &mut Engine, a: u32) {
    let vt = e.mem.u32(a);
    let character = e.mem.u32(vt + VT_SLOTS + 0x100) != 0;
    e.mem
        .set_u32(vt + 0x100, if character { IS_ACTOR } else { IS_NOT_ACTOR });
    let process = e.mem.u32(a + 0x68);
    if process != 0 {
        let pvt = e.mem.u32(process);
        let key = e.mem.u32(pvt + VT_SLOTS + 0x4b0);
        e.mem.set_u32(process + 0x330, key);
        let word = e.mem.u32(pvt + VT_SLOTS + 0x610);
        e.mem.set_u32(process + 0x3e8, word);
        e.mem.set_u32(pvt + 0x4b0, DEAD_TIME);
        e.mem.set_u32(pvt + 0x610, SLOT_610_BODY);
    }
}

/// The bodies [`real_bodies`] puts in the slots.
const IS_ACTOR: u32 = 0x008d_0360;
const IS_NOT_ACTOR: u32 = 0x0047_c850;
const DEAD_TIME: u32 = 0x008d_8f90;
const SLOT_610_BODY: u32 = 0x008d_9610;

/// The extra data list's enable state children (the extra data family's), which the actor's list
/// (`0056ac90`) asks.
const ENABLE_CHILDREN: u32 = 0x0041_dca0;

/// The common part of every test here.
trait Common {
    fn common(self) -> Diff;
}

impl Common for Diff {
    fn common(self) -> Diff {
        self.family(&AI)
            .family(&leaf::LEAVES)
            .family(&CELL_REFS)
            .goes_by_address(&[ENABLE_CHILDREN])
            .goes_by_address(&[
                0x0042_2480,
                0x0049_3bb0,
                0x0071_9b20,
                0x0041_ca90,
                0x0041_cf00,
                0x0067_8610,
                0x0067_a380,
                0x0067_ab50,
                0x0070_50d0,
                0x0082_3c40,
                0x0096_d490,
                0x005d_e0f0,
                0x005b_e5c0,
                0x0096_8670,
                0x0042_2700,
                0x0041_cb10,
                0x0042_2690,
                0x0042_2720,
                0x0069_3d50,
            ])
            // The exe's bodies [`real_bodies`] puts in the slots, answered in place.
            .ignore_calls(&[IS_ACTOR, IS_NOT_ACTOR, DEAD_TIME, SLOT_610_BODY])
            .max_calls(MAX_CALLS)
    }
}

/// The level-0 update's comparisons.
trait Level0 {
    /// Over `seeds` and the three times (1.0, 0.0, a signalling NaN), at most `cases` of them.
    fn level_0(self, seeds: &'static [u32], cases: usize) -> Diff;
}

impl Level0 for Diff {
    fn level_0(self, seeds: &'static [u32], cases: usize) -> Diff {
        self.common()
            // The process level, the extra list, the package's procedure, the list's empty test,
            // the list node's item and next, the frame time, the integer setting's value, the
            // held-back byte and the words +0x108 and +0x28: one-load bodies done in place; the
            // byte clear (`008c8bd0`) and the package step's byte (`008c8fd0`) done in place too.
            .ignore_calls(&[
                0x008c_8bd0,
                0x008c_8fd0,
                0x0043_d4d0,
                0x0052_5420,
                0x004f_8960,
                0x0045_cd60,
                0x0093_1850,
                0x005d_43c0,
                0x0041_ca90,
                0x0082_56d0,
                0x0068_15c0,
                0x0072_6070,
                0x0084_d030,
            ])
            // The profiling scope: its own word (the translation keeps the current actor beside it).
            .local_at(0x0040_4eb0, 0, 4)
            .local_at(0x0040_4ee0, 0, 4)
            .inputs(&[Input::Of(seeds), Input::Of(&[0x3f80_0000, 0, 0x7f80_0001])])
            .max_cases(cases)
            .setup(|e, case| {
                let lists = world(e, case.word(0));
                vec![lists, case.word(1), 0x77]
            })
    }
}

#[test]
fn process_lists_update_high() {
    // Each case runs the whole level-0 update (about 1.4 s in a debug build), so not all 768: with
    // 256 asked, the 258 cases are every seed at 1.0 and the first seed at each time (the
    // branches are the reach test's, on every seed). The time reaches only the actors' own update
    // (slot 0x25c's word, quieted), so 16 seeds at each of the three times compare that too.
    Diff::new(entry!(
        0x0096_bcd0,
        process_lists::update_high(Ptr<_>, f32, u32)
    ))
    .level_0(&SEEDS, 256)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0096_bcd0,
        process_lists::update_high(Ptr<_>, f32, u32)
    ))
    .level_0(&SEEDS[..16], 48)
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn process_lists_animation_step_and_update_actors() {
    Diff::new(entry!(0x0096_cca0, process_lists::animation_step(Ptr<_>)))
        .common()
        .ignore_calls(&[0x008d_6f30])
        .inputs(&[Input::Of(&SEEDS)])
        .setup(|e, case| vec![world(e, case.word(0))])
        .run()
        .assert_same();
    Diff::new(entry!(0x0096_c7c0, process_lists::update_actors(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&SEEDS)])
        .setup(|e, case| vec![world(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn process_lists_visit_level() {
    // The visitor names level 0, 1 or one past the array's (whose start and end read 0).
    Diff::new(entry!(0x0096_bbc0, process_lists::visit_level(Ptr<_>, u32)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..64]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let lists = world(e, case.word(0));
            let visitor = object(e, 0x10);
            e.mem.set_u32(visitor + 4, case.word(1));
            vec![lists, visitor]
        })
        .run()
        .assert_same();
}

/// How many calls the log holds under `tag` (its first word).
fn count(e: &Engine, tag: u32) -> u32 {
    let n = e.mem.u32(LOG);
    (0..n).filter(|i| e.mem.u32(LOG + 4 + 8 * i) == tag).count() as u32
}

/// The level-0 update's branches, on the translation: every one reached by some seed.
#[test]
fn process_lists_update_high_reaches_every_branch() {
    let branches = [
        "an actor's own update",
        "the package check",
        "rested",
        "the temporary change list",
        "a follower copied",
        "a follower let go",
        "a follower's hour",
        "the extra removed",
    ];
    let mut taken = [0u32; 8];
    // The seeds of the second Diff (every time) that reach an actor's own update.
    let mut own_in_first_16 = 0;
    for &seed in &SEEDS {
        let mut e = Engine::new_untyped_for_test();
        let lists = world(&mut e, seed);
        e.call(0x0096_bcd0, &[lists, 0x3f80_0000, 0]);
        let hits = [
            count(&e, 0x8000 | 0x25c),
            count(&e, 0x8000 | 0x24),
            count(&e, 0x408),
            count(&e, 0x35),
            count(&e, 0x5b),
            count(&e, 0x56),
            count(&e, 0x57),
            count(&e, 0x02),
        ];
        if seed <= 16 && hits[0] > 0 {
            own_in_first_16 += 1;
        }
        for (t, h) in taken.iter_mut().zip(hits) {
            *t += u32::from(h > 0);
        }
    }
    for (name, n) in branches.iter().zip(taken) {
        assert!(n > 0, "0096bcd0: no seed reaches \"{name}\": {taken:?}");
    }
    assert!(
        own_in_first_16 > 0,
        "0096bcd0: no seed of 16 reaches an actor's own update"
    );
}

/// The animation step's and `Actor::Update`'s calls, on the translations: some seed reaches each.
#[test]
fn process_lists_steps_reach_their_calls() {
    let (mut stepped, mut updated) = (0, 0);
    for &seed in &SEEDS {
        let mut e = Engine::new_untyped_for_test();
        let lists = world(&mut e, seed);
        e.call(0x0096_cca0, &[lists]);
        stepped += u32::from(count(&e, 0x8000 | 0x268) > 0);
        let mut e = Engine::new_untyped_for_test();
        let lists = world(&mut e, seed);
        e.call(0x0096_c7c0, &[lists]);
        updated += u32::from(count(&e, 0x8000 | 0x2f8) > 0);
    }
    assert!(stepped > 0 && stepped < 256, "0096cca0: {stepped}");
    assert!(updated > 0 && updated < 256, "0096c7c0: {updated}");
}

/// The process lists of a seed copied to the game's own (`011e0e80`), which the movement pass
/// walks whatever its `this`.
fn world_at_the_game_lists(e: &mut Engine, seed: u32) -> u32 {
    let lists = world(e, seed);
    let header = e.mem.bytes(lists + 4, 0x40);
    e.mem.write(0x011e_0e84, &header);
    lists
}

#[test]
fn process_lists_slot_350_pass_and_task() {
    // The scrap array's count (`0044ddc0`), its element (`006a7ad0`, `00877a30`) and the parent
    // cell (`008d6f30`): one-load bodies done in place.
    Diff::new(entry!(0x0096_cda0, process_lists::update_slot_350(Ptr<_>)))
        .common()
        .ignore_calls(&[0x008d_6f30, 0x0044_ddc0])
        .inputs(&[Input::Of(&SEEDS)])
        .setup(|e, case| vec![world(e, case.word(0))])
        .run()
        .assert_same();
    Diff::new(entry!(0x0096_cf60, process_lists::slot_350_task(u32, u32)))
        .common()
        .ignore_calls(&[0x006a_7ad0, 0x0087_7a30])
        .inputs(&[Input::Of(&SEEDS[..32]), Input::Of(&[0, 1, 5])])
        .setup(|e, case| {
            let lists = world(e, case.word(0));
            // The process array's element store as the scrap array (its block at +4).
            vec![lists + 4, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn process_lists_ragdoll_pass_and_skip_fade_in() {
    Diff::new(entry!(0x0096_cb50, process_lists::ragdoll_pass(Ptr<_>)))
        .common()
        .ignore_calls(&[0x0096_cc80])
        .inputs(&[Input::Of(&SEEDS)])
        .setup(|e, case| vec![world(e, case.word(0))])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0096_cc80,
        process_lists::set_ragdoll_byte(Ptr<_>, u8)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 0xff])])
    .setup(|e, case| {
        let controller = e.mem.alloc(0x60);
        vec![controller, case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0096_cfa0, process_lists::skip_fade_in(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..64])])
        .setup(|e, case| vec![world(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn process_lists_check_player_followers() {
    // The player gets the followers of the seed's first actor that has some.
    Diff::new(entry!(0x0096_d520, process_lists::check_player_followers()))
        .common()
        .ignore_calls(&[
            0x0093_1850,
            0x005d_43c0,
            0x0041_ca90,
            0x0082_56d0,
            0x0068_15c0,
            0x0072_6070,
        ])
        .inputs(&[Input::Of(&SEEDS)])
        .setup(|e, case| {
            let lists = world(e, case.word(0));
            give_player_followers(e, lists);
            vec![]
        })
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

/// Moves the followers extra of the first level-0 actor that has one onto the player.
fn give_player_followers(e: &mut Engine, lists: u32) {
    let elements = e.mem.u32(lists + 8);
    let player = e.mem.u32(PLAYER);
    for i in 0..6 {
        let a = e.mem.u32(elements + 4 * i);
        if a != 0 && e.mem.u32(a + 0x44 + FOLLOWERS_AT) != 0 {
            let extra = e.mem.u32(a + 0x44 + FOLLOWERS_AT);
            e.mem.set_u32(player + 0x44 + FOLLOWERS_AT, extra);
            return;
        }
    }
}

#[test]
fn process_lists_movement_pass() {
    // The time (a 60th of a second, a NaN), the flag, the level (0, 1 and one past the array's).
    Diff::new(entry!(
        0x0096_db30,
        process_lists::movement_pass(Ptr<_>, f32, u8, u32)
    ))
    .common()
    .goes_by_address(&[0x007d_f1f0])
    // `008d8520` (the actor's process) is read in place.
    .ignore_calls(&[0x0071_7e50, 0x008d_8520])
    .inputs(&[
        Input::Of(&SEEDS),
        Input::Of(&[0x3c88_8889, 0x7fc0_0000]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
    ])
    .max_cases(768)
    .setup(|e, case| {
        let lists = world_at_the_game_lists(e, case.word(0));
        no_nulls(e, lists);
        with_processes(e, lists);
        vec![0x55, case.word(1), case.word(2), case.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn process_lists_detection_pass() {
    // The frame time (`0084d030`), the spread's minimum (`0040ebd0`), the base data's test
    // (`0047c850`, always false), the crouch byte (`00493bb0`), the form's extra data
    // (`004181e0`), and under the attack test the extra data list (`005d43c0`) and the base
    // form's faction list (`005d8a70`): done in place. The attack test's faction changes and
    // pair reaction are other families' (by address).
    Diff::new(entry!(0x0096_c330, process_lists::detection_pass(Ptr<_>)))
        .common()
        .goes_by_address(&[0x0040_fbf0, 0x0040_fba0, 0x0042_e800, 0x0048_c1b0])
        .ignore_calls(&[
            0x0043_d4d0,
            0x0084_d030,
            0x0040_ebd0,
            0x0047_c850,
            0x0049_3bb0,
            0x0041_81e0,
            0x005d_43c0,
            0x005d_8a70,
        ])
        .inputs(&[Input::Of(&SEEDS)])
        .setup(|e, case| {
            let lists = world(e, case.word(0));
            with_processes(e, lists);
            with_factions(e, lists);
            vec![lists]
        })
        .run()
        .assert_same();
}

/// Every actor of the two levels with a process: the detection and movement passes ask each one's
/// process, as the game's actors in the process lists always have one.
fn with_processes(e: &mut Engine, lists: u32) {
    let elements = e.mem.u32(lists + 8);
    for i in 0..8 {
        let a = e.mem.u32(elements + 4 * i);
        if a != 0 && e.mem.u32(a + 0x68) == 0 {
            let process = object(e, 0x400);
            e.mem.set_u32(a + 0x68, process);
        }
    }
}

/// One faction of rank 0 in the list (+0x5c, the next node at +0x60) of every actor's base form
/// (+0x20) and of the player's (a form of its own): the attack test, running as itself, combines
/// one pair's reaction.
fn with_factions(e: &mut Engine, lists: u32) {
    let entry = e.mem.alloc(8);
    let faction = e.mem.alloc(0x40);
    e.mem.set_u32(entry, faction);
    e.mem.set_u32(entry + 4, 0);
    let player = e.mem.u32(PLAYER);
    let player_form = e.mem.alloc(0xa0);
    e.mem.set_u32(player + 0x20, player_form);
    let elements = e.mem.u32(lists + 8);
    let mut forms = vec![player_form];
    for i in 0..8 {
        let a = e.mem.u32(elements + 4 * i);
        if a != 0 {
            forms.push(e.mem.u32(a + 0x20));
        }
    }
    for form in forms {
        e.mem.set_u32(form + 0x5c, entry);
        e.mem.set_u32(form + 0x60, 0);
    }
}

/// The new passes' calls, on the translations: some seed reaches each.
#[test]
fn process_lists_passes_reach_their_calls() {
    let rows: [(&str, u32, u32); 12] = [
        ("0096cda0: slot 0x350", 0x0096_cda0, 0x8000 | 0x350),
        ("0096cda0: the scrap array pushed", 0x0096_cda0, 0x62),
        ("0096cda0: the task run", 0x0096_cda0, 0x0f),
        ("0096cb50: the ragdoll update", 0x0096_cb50, 0x22),
        ("0096cb50: the controller's byte", 0x0096_cb50, 0x0096_cc80),
        ("0096c330: the check started", 0x0096_c330, 0x8000 | 0x2b0),
        (
            "0096c330: inserted near the player",
            0x0096_c330,
            0x8000 | 0x28c,
        ),
        ("0096c330: reported", 0x0096_c330, 0x32),
        ("0096c330: removed", 0x0096_c330, 0x33),
        ("0096c330: slot 0x2b8", 0x0096_c330, 0x8000 | 0x2b8),
        ("0096d520: a follower let go", 0x0096_d520, 0x56),
        ("0096d520: a follower kept", 0x0096_d520, 0x8000 | 0x288),
    ];
    let mut taken = [0u32; 12];
    for &seed in &SEEDS {
        for (row, t) in rows.iter().zip(taken.iter_mut()) {
            let mut e = Engine::new_untyped_for_test();
            let lists = world(&mut e, seed);
            give_player_followers(&mut e, lists);
            if row.1 == 0x0096_c330 {
                with_processes(&mut e, lists);
                with_factions(&mut e, lists);
            }
            if row.2 == 0x0096_cc80 {
                // The byte set on some controller: `0096cc80` is a plain call there.
                e.register(0x0096_cc80, logged::<0x39>);
            }
            let words: &[u32] = if row.1 == 0x0096_d520 { &[] } else { &[lists] };
            e.call(row.1, words);
            let tag = if row.2 == 0x0096_cc80 { 0x39 } else { row.2 };
            *t += u32::from(count(&e, tag) > 0);
        }
    }
    for (row, n) in rows.iter().zip(taken) {
        assert!(n > 0, "{}: no seed of 256", row.0);
    }
}

#[test]
fn process_lists_magic_pass_and_temp_list_followers() {
    Diff::new(entry!(0x0097_84c0, process_lists::update_magic(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..64])])
        .setup(|e, case| vec![world(e, case.word(0))])
        .run()
        .assert_same();
    // The temporary change list holds the level-0 actors that are there (and the first again).
    Diff::new(entry!(
        0x0096_e9b0,
        process_lists::temp_list_followers(Ptr<_>)
    ))
    .common()
    .ignore_calls(&[0x0041_ca90, 0x0068_15c0, 0x0072_6070])
    .inputs(&[Input::Of(&SEEDS)])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        temp_list(e, lists);
        vec![lists]
    })
    .run()
    .assert_same();
}

/// Puts the level-0 actors (and the first once more) on the temporary change list (+0x78).
fn temp_list(e: &mut Engine, lists: u32) {
    let elements = e.mem.u32(lists + 8);
    for i in [0, 1, 2, 3, 5, 0] {
        let a = e.mem.u32(elements + 4 * i);
        append(e, lists + 0x78, a);
    }
}

/// The magic pass's and the temporary change list's calls, on the translations.
#[test]
fn process_lists_temp_list_reaches_its_calls() {
    let (mut magic, mut told, mut added) = (0, 0, 0);
    for &seed in &SEEDS {
        let mut e = Engine::new_untyped_for_test();
        let lists = world(&mut e, seed);
        e.call(0x0097_84c0, &[lists]);
        magic += u32::from(count(&e, 0x8000 | 0x34) > 0);
        let mut e = Engine::new_untyped_for_test();
        let lists = world(&mut e, seed);
        temp_list(&mut e, lists);
        e.call(0x0096_e9b0, &[lists]);
        told += u32::from(count(&e, 0x8000 | 0xc8) > 0);
        added += u32::from(count(&e, 0x3b) > 0);
    }
    assert!(magic > 0, "0097_84c0: no seed updates the magic");
    for (name, n) in [("slot 0xc8", told), ("follower added", added)] {
        assert!(n > 0 && n < 256, "0096e9b0 {name}: {n} seeds of 256");
    }
}

#[test]
fn process_lists_level_0_callees() {
    // The package check's test on every level-0 actor (the null one left out).
    Diff::new(entry!(
        0x008b_0520,
        process_lists::package_check_due(Ptr<_>) -> bool
    ))
    .common()
    .ignore_calls(&[0x0041_ca90])
    .inputs(&[Input::Of(&SEEDS[..128]), Input::Of(&[0, 1, 2, 3, 5])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        let actor = e.mem.u32(e.mem.u32(lists + 8) + 4 * case.word(1));
        // The exe asks this only of an actor with a process.
        if e.mem.u32(actor + 0x68) == 0 {
            let process = object(e, 0x400);
            e.mem.set_u32(actor + 0x68, process);
        }
        vec![actor]
    })
    .run()
    .assert_same();
    // The temporary change list (holding the first actor or not) and each level-0 actor.
    Diff::new(entry!(
        0x0096_e870,
        process_lists::add_to_temp_change_list(Ptr<_>, u32)
    ))
    .common()
    .ignore_calls(&[0x0045_cd60])
    .inputs(&[Input::Of(&SEEDS[..128]), Input::Of(&[0, 1, 2, 3, 5])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        let actor = e.mem.u32(e.mem.u32(lists + 8) + 4 * case.word(1));
        vec![lists, actor]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x008c_8bd0, process_lists::clear_level_0_byte()))
        .common()
        .inputs(&[Input::Of(&[0, 1, 0xff])])
        .setup(|e, case| {
            stand_ins(e);
            e.mem.set_u8(0x011e_01dd, case.word(0) as u8);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008c_8fd0,
        process_lists::set_package_step(Ptr<_>, u8)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 0xff])])
    .setup(|e, case| {
        let process = e.mem.alloc(0x300);
        vec![process, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn process_lists_remove_excess_dead() {
    // The time (a 60th of a second, a NaN, -1.0: the timer stays positive), processing held back
    // or not, and level 0 as it is or five times over (30 actors: 25 seen lets the byte pick).
    Diff::new(entry!(
        0x0097_7130,
        process_lists::remove_excess_dead(Ptr<_>, f32)
    ))
    .common()
    .ignore_calls(EXCESS_DEAD_IN_PLACE)
    .inputs(&[
        Input::Of(&SEEDS),
        Input::Of(&[0x3c88_8889, 0x7fc0_0000, 0xbf80_0000]),
        Input::Flag,
        Input::Flag,
    ])
    .max_cases(1024)
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        e.mem.set_u8(0x011d_ea2a, case.word(2) as u8);
        if case.word(3) != 0 {
            crowd(e, lists);
        }
        vec![lists, case.word(1)]
    })
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
    // At the minimum: every level-0 character collected (five or six, or five times that in the
    // crowd, held back) and the seen minimum 0, the collected minimum each count from 1 to 6 (five
    // times that in the crowd), so for each seed one minimum equals the count collected and fades.
    Diff::new(entry!(
        0x0097_7130,
        process_lists::remove_excess_dead(Ptr<_>, f32)
    ))
    .common()
    .ignore_calls(EXCESS_DEAD_IN_PLACE)
    .inputs(&[
        Input::Of(&SEEDS[..8]),
        Input::Of(&[1, 2, 3, 4, 5, 6]),
        Input::Flag,
    ])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        collectable(e, lists);
        let crowded = case.word(2) != 0;
        if crowded {
            crowd(e, lists);
        }
        e.mem.set_u8(0x011d_ea2a, u8::from(crowded));
        let minimum = case.word(1) * if crowded { 5 } else { 1 };
        for at in [0x011d_0cdc, 0x011d_0968] {
            e.mem.set_u32(at, minimum);
        }
        for at in [0x011d_09a4, 0x011d_08fc] {
            e.mem.set_u32(at, 0);
        }
        vec![lists, 0x3c88_8889]
    })
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

/// The callees the excess dead's typed code does in place (its Diffs ignore them), with the
/// reference's extra data list (`005d43c0`) of the actor's list.
const EXCESS_DEAD_IN_PLACE: &[u32] = &[
    0x005d_43c0,
    0x0043_d4d0,
    0x0052_5420,
    0x004f_8960,
    0x0045_cd60,
    0x0082_56d0,
    0x0068_15c0,
    0x0072_6070,
];

/// Every level-0 character collectable by the excess dead: a character (slot 0x100, its real body
/// a character's when it has one) without the form flag 0x200000, its +0x108 2 and its slot 0x160
/// 0, a process (one given when it has none) at level 0 whose slot 0x610 answers 0 and whose slot
/// 0x4b0 answers -1.0 less its index (each key different, the last the smallest; the words the
/// real bodies read the same); neither death test holds and no character has a list.
fn collectable(e: &mut Engine, lists: u32) {
    let elements = e.mem.u32(lists + 8);
    for i in 0..6 {
        let a = e.mem.u32(elements + 4 * i);
        if a == 0 {
            continue;
        }
        answer(e, a, 0x100, 1);
        let vt = e.mem.u32(a);
        if e.mem.u32(vt + 0x100) == IS_NOT_ACTOR {
            e.mem.set_u32(vt + 0x100, IS_ACTOR);
        }
        let flags = e.mem.u32(a + 8);
        e.mem.set_u32(a + 8, flags & !0x0020_0000);
        e.mem.set_u32(a + 0x108, 2);
        answer(e, a, 0x160, 0);
        let mut process = e.mem.u32(a + 0x68);
        if process == 0 {
            process = object(e, 0x400);
            e.mem.set_u32(a + 0x68, process);
        }
        e.mem.set_u32(process + 0x28, 0);
        answer(e, process, 0x610, 0);
        e.mem.set_u32(process + 0x3e8, 0);
        let key = (-1.0 - i as f32).to_bits();
        answer(e, process, 0x4b0, key);
        e.mem.set_u32(process + 0x330, key);
    }
    for tag in [0x3c, 0x3d, 0x3e] {
        e.mem.set_u32(ANSWERS + 4 * tag, 0);
    }
}

/// Level 0 five times over (30 actors), level 1 after it.
fn crowd(e: &mut Engine, lists: u32) {
    let array = lists + 4;
    let old = e.mem.u32(array + 4);
    let elements = e.mem.alloc(0x100);
    for i in 0..30 {
        let a = e.mem.u32(old + 4 * (i % 6));
        e.mem.set_u32(elements + 4 * i, a);
    }
    for i in 0..2 {
        let a = e.mem.u32(old + 4 * (6 + i));
        e.mem.set_u32(elements + 4 * (30 + i), a);
    }
    e.mem.set_u32(array + 4, elements);
    e.mem.set_u32(array + 0x20, 30);
    e.mem.set_u32(array + 0x14, 30);
    e.mem.set_u32(array + 0x24, 32);
}

/// The excess dead's two fades, on the translation: some seed reaches each.
#[test]
fn process_lists_remove_excess_dead_reaches_both_fades() {
    let (mut first, mut smallest) = (0, 0);
    for &seed in &SEEDS {
        for held in [0u8, 1] {
            let mut e = Engine::new_untyped_for_test();
            let lists = world(&mut e, seed);
            crowd(&mut e, lists);
            e.mem.set_u8(0x011d_ea2a, held);
            e.call(0x0097_7130, &[lists, 0x3c88_8889]);
            let faded = u32::from(count(&e, 0x3f) > 0);
            if held == 1 {
                first += faded;
            } else {
                smallest += faded;
            }
        }
    }
    assert!(first > 0 && smallest > 0, "00977130: {first} {smallest}");
}

/// The actors close to the player: the level-0 actors that are there, sorted or not, and the
/// count the seed's picks give.
fn close_actors(e: &mut Engine, lists: u32, seed: u32) {
    let elements = e.mem.u32(lists + 8);
    let mut n = 0;
    for i in [2, 0, 5, 1, 3] {
        let a = e.mem.u32(elements + 4 * i);
        if a != 0 && n < seed % 6 {
            e.mem.set_u32(lists + 0x88 + 4 * n, a);
            n += 1;
        }
    }
    e.mem.set_u32(lists + 0x150, n);
}

#[test]
fn process_lists_close_to_player() {
    // Each level-0 actor inserted (some already in the array).
    Diff::new(entry!(
        0x0096_e3c0,
        process_lists::insert_close_to_player(Ptr<_>, u32)
    ))
    .common()
    .goes_by_address(&[0x0040_fbf0, 0x0040_fba0])
    .ignore_calls(&[0x0043_d4d0])
    .inputs(&[Input::Of(&SEEDS[..128]), Input::Of(&[0, 1, 2, 3, 5])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        close_actors(e, lists, case.word(0));
        let actor = e.mem.u32(e.mem.u32(lists + 8) + 4 * case.word(1));
        vec![lists, actor]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0096_e570,
        process_lists::sort_close_to_player(Ptr<_>)
    ))
    .common()
    .goes_by_address(&[0x0040_fbf0, 0x0040_fba0])
    .ignore_calls(&[0x0043_d4d0])
    .inputs(&[Input::Of(&SEEDS)])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        close_actors(e, lists, case.word(0));
        vec![lists]
    })
    .run()
    .assert_same();
}

#[test]
fn process_lists_rebuild_close_to_player() {
    // The array emptied (`memset`, in place), then the close level-0 actors inserted into the
    // game's lists and sorted.
    Diff::new(entry!(
        0x0097_7660,
        process_lists::rebuild_close_to_player(Ptr<_>)
    ))
    .common()
    .goes_by_address(&[0x0040_fbf0, 0x0040_fba0])
    .ignore_calls(&[0x0043_d4d0, 0x0069_5390, 0x00ec_61c0])
    .inputs(&[Input::Of(&SEEDS)])
    .setup(|e, case| {
        let lists = world_at_the_game_lists(e, case.word(0));
        close_actors(e, lists, case.word(0));
        vec![lists]
    })
    .run()
    .assert_same();
}

/// The null slot of level 0 (when the seed made one) filled with the first actor, and the copy at
/// the game's lists: the movement pass calls a slot of every object it walks, as the exe does.
fn no_nulls(e: &mut Engine, lists: u32) {
    let elements = e.mem.u32(lists + 8);
    let first = e.mem.u32(elements);
    for i in 0..8 {
        if e.mem.u32(elements + 4 * i) == 0 {
            e.mem.set_u32(elements + 4 * i, first);
        }
    }
}

/// Word `i` of the first call a stand-in logged under `tag`, if it was called.
fn first_word(e: &Engine, tag: u32, i: u32) -> Option<u32> {
    let n = e.mem.u32(LOG);
    (0..n)
        .find(|k| e.mem.u32(LOG + 4 + 8 * k) == (tag | (i << 16)))
        .map(|k| e.mem.u32(LOG + 8 + 8 * k))
}

/// The answer an object's stand-in slot gives.
fn slot_answer(e: &Engine, object: u32, slot: u32) -> u32 {
    let vt = e.mem.u32(object);
    e.mem.u32(vt + VT_SLOTS + slot)
}

/// The close-to-player array's entries (+0x88) and count (+0x150).
fn close_entries(e: &Engine, lists: u32) -> Vec<u32> {
    let n = e.mem.u32(lists + 0x150).min(50);
    (0..n).map(|k| e.mem.u32(lists + 0x88 + 4 * k)).collect()
}

/// More branches, on the translations: the excess dead's smallest pick, the package check's test,
/// the temporary change list's reasons, the movement pass's other objects and level-0 move, the
/// actors close to the player's insert and sort, and the exe's bodies in the slots. Some seed
/// reaches each.
#[test]
fn process_lists_more_branches_are_reached() {
    let rows = [
        "00977130: the smallest is not the first collected",
        "008b0520: procedure 5 or 6 asks the process's slot 0x280",
        "008b0520: the process's slot 0x5fc true calls its slot 0x5f8",
        "008b0520: the node's test",
        "0096e870: something not a character pushed",
        "0096e870: pushed for its slot 0x22c",
        "0096e870: pushed for its level",
        "0096e870: pushed for its process's slot 0x360",
        "0096e870: pushed for its form flag 0x20",
        "0096e870: pushed while the player sleeps",
        "0096e870: the byte +0x82 set",
        "0096db30: an object's slot 0x224 move",
        "0096db30: an object's slot 0x220 move",
        "0096db30: the process's move at level 0",
        "0096e3c0: an insertion before the last entry",
        "0096e3c0: an insertion at the cap",
        "0096e570: entries swapped",
        "0096e570: the entries past the cap cleared",
        "slot 0x100: Actor's body",
        "slot 0x100: a reference's body",
        "slots 0x4b0 and 0x610: HighProcess' bodies",
    ];
    let mut taken = [0u32; 21];
    for &seed in &SEEDS {
        let mut hit = [false; 21];
        // Not held back, every character collected and both minimums 0: the one faded is the one
        // with the smallest key, the last, not the first collected.
        let mut e = Engine::new_untyped_for_test();
        let lists = world(&mut e, seed);
        collectable(&mut e, lists);
        e.mem.set_u8(0x011d_ea2a, 0);
        for at in [0x011d_0cdc, 0x011d_0968, 0x011d_09a4, 0x011d_08fc] {
            e.mem.set_u32(at, 0);
        }
        e.call(0x0097_7130, &[lists, 0x3c88_8889]);
        let elements = e.mem.u32(lists + 8);
        let first = (0..6)
            .map(|i| e.mem.u32(elements + 4 * i))
            .find(|&a| a != 0);
        hit[0] = first_word(&e, 0x3f, 1).is_some_and(|faded| Some(faded) != first);
        for i in [0u32, 1, 2, 3, 5] {
            // The package check's test of an actor with a process.
            let mut e = Engine::new_untyped_for_test();
            let lists = world(&mut e, seed);
            let actor = e.mem.u32(e.mem.u32(lists + 8) + 4 * i);
            if actor != 0 && e.mem.u32(actor + 0x68) != 0 {
                e.call(0x008b_0520, &[actor]);
                hit[1] |= count(&e, 0x8000 | 0x280) > 0;
                hit[2] |= count(&e, 0x8000 | 0x5f8) > 0;
                hit[3] |= count(&e, 0x38) > 0;
            }
            // The temporary change list: why each pushed actor was pushed (the first reason that
            // holds, in the exe's order).
            let mut e = Engine::new_untyped_for_test();
            let lists = world(&mut e, seed);
            let actor = e.mem.u32(e.mem.u32(lists + 8) + 4 * i);
            if actor == 0 {
                continue;
            }
            e.call(0x0096_e870, &[lists, actor]);
            if count(&e, 0x5c) == 0 {
                continue;
            }
            if slot_answer(&e, actor, 0x100) & 0xff == 0 {
                hit[4] = true;
                continue;
            }
            let process = e.mem.u32(actor + 0x68);
            let reasons = [
                slot_answer(&e, actor, 0x22c) & 0xff != 0,
                e.mem.u32(process + 0x28) != e.mem.u32(ANSWERS + 4 * 0x36),
                slot_answer(&e, process, 0x360) & 0xff != 0,
                e.mem.u32(actor + 8) & 0x20 != 0,
                e.mem.u32(ANSWERS + 4 * 0xa) & 0xff != 0,
            ];
            if let Some(k) = reasons.iter().position(|&r| r) {
                hit[5 + k] = true;
            }
            hit[10] |= e.mem.u8(actor + 0x82) != 0;
        }
        for level in [0u32, 1] {
            let mut e = Engine::new_untyped_for_test();
            let lists = world_at_the_game_lists(&mut e, seed);
            no_nulls(&mut e, lists);
            with_processes(&mut e, lists);
            e.call(0x0096_db30, &[0x55, 0x3c88_8889, 0, level]);
            hit[11] |= count(&e, 0x27) > 0;
            hit[12] |= count(&e, 0x28) > 0;
            hit[13] |= level == 0 && count(&e, 0x26) > 0;
        }
        for i in [0u32, 1, 2, 3, 5] {
            let mut e = Engine::new_untyped_for_test();
            let lists = world(&mut e, seed);
            close_actors(&mut e, lists, seed);
            let actor = e.mem.u32(e.mem.u32(lists + 8) + 4 * i);
            let before = close_entries(&e, lists);
            if actor == 0 || before.contains(&actor) {
                continue;
            }
            e.call(0x0096_e3c0, &[lists, actor]);
            let after = close_entries(&e, lists);
            let at = (0..50).find(|&k| e.mem.u32(lists + 0x88 + 4 * k) == actor);
            if let Some(at) = at {
                hit[14] |= (at as usize) < before.len();
                hit[15] |= after.len() == before.len();
            }
        }
        let mut e = Engine::new_untyped_for_test();
        let lists = world(&mut e, seed);
        close_actors(&mut e, lists, seed);
        let before = close_entries(&e, lists);
        e.call(0x0096_e570, &[lists]);
        let after = close_entries(&e, lists);
        hit[16] = after[..] != before[..after.len()];
        hit[17] = after.len() < before.len();
        // The excess dead with the crowd: the character test and the two process slots.
        let mut e = Engine::new_untyped_for_test();
        let lists = world(&mut e, seed);
        crowd(&mut e, lists);
        e.call_log = Some(Vec::new());
        e.call(0x0097_7130, &[lists, 0x3c88_8889]);
        let log = e.call_log.take().unwrap_or_default();
        let called = |addr: u32| log.iter().any(|(a, _)| *a == addr);
        hit[18] = called(IS_ACTOR);
        hit[19] = called(IS_NOT_ACTOR);
        hit[20] = called(DEAD_TIME) && called(SLOT_610_BODY);
        for (t, h) in taken.iter_mut().zip(hit) {
            *t += u32::from(h);
        }
    }
    for (row, n) in rows.iter().zip(taken) {
        assert!(n > 0, "{row}: no seed of 256");
    }
}
