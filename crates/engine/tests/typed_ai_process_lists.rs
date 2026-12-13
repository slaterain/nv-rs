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
//! callee are stand-ins that log their words; the leaf tests run on both sides.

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
/// Where the stand-ins find an actor's followers extra (its extra list +0x20), its extra package
/// (the list +0x28) and its current package (+0x70).
const FOLLOWERS_AT: u32 = 0x20;
const EXTRA_PACKAGE_AT: u32 = 0x28;
const CURRENT_PACKAGE: u32 = 0x70;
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
    slots!(0x0 0x10 0x20 0x24 0x70 0xc8 0xd8 0x100 0x160 0x1d0 0x220 0x224 0x22c 0x25c 0x268 0x27c 0x280 0x28c 0x2b0 0x2b8 0x2d8 0x2f8 0x348 0x350 0x360 0x434 0x5f8 0x5fc
        0x4 0xc 0x14 0x34 0x40 0x148 0x3d8 0x3dc 0x3e8 0x700);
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
        ret(if a[0] == 0 {
            0
        } else {
            e.mem.u32(a[0] + FOLLOWERS_AT)
        })
    });
    e.register(0x0041_cb10, |e, a| {
        log_words(e, 0x54, a);
        ret(if a[0] == 0 {
            0
        } else {
            e.mem.u32(a[0] + EXTRA_PACKAGE_AT)
        })
    });
    e.register(0x0088_1510, |e, a| {
        log_words(e, 0x55, a);
        ret(if a[0] == 0 {
            0
        } else {
            e.mem.u32(a[0] + CURRENT_PACKAGE)
        })
    });
    // The follower removed from the extra: a list with only that follower left is emptied.
    e.register(0x0042_2690, |e, a| {
        log_words(e, 0x56, a);
        let followers = if a[0] == 0 {
            0
        } else {
            e.mem.u32(a[0] + FOLLOWERS_AT)
        };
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
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0]) })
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
    // The actor scrap array (`00978ae0`, `00978b60`, native now): its construct and destruct
    // pieces (the base array's constructor and destructor, the memory manager and the thread's
    // scrap heap, the array's initialise and release) are stand-ins.
    e.register(0x008c_1c00, logged::<0x0b>);
    e.register(0x0040_1020, |e, a| {
        log_words(e, 0x11, a);
        ret(e.mem.alloc(0x10))
    });
    e.register(0x00aa_42e0, |e, a| {
        log_words(e, 0x12, a);
        ret(e.mem.alloc(0x20))
    });
    e.register(0x006b_3eb0, |e, a| {
        log_words(e, 0x61, a);
        let block = e.mem.alloc(0x40);
        e.mem.set_u32(a[0] + 4, block);
        e.mem.set_u32(a[0] + 8, 0);
        e.mem.set_u32(a[0] + 0xc, 0);
        ret(0)
    });
    e.register(0x0084_54f0, logged::<0x13>);
    e.register(0x008c_1cb0, logged::<0x14>);
    e.register(0x007c_b2e0, |e, a| {
        let item = e.mem.u32(a[1]);
        log_words(e, 0x62, &[a[0], item]);
        let n = e.mem.u32(a[0] + 8);
        let block = e.mem.u32(a[0] + 4);
        e.mem.set_u32(block + 4 * n, item);
        e.mem.set_u32(a[0] + 8, n + 1);
        ret(0)
    });
    e.register(0x0087_cf10, logged::<0x0e>);
    e.register(0x00c4_4c90, logged::<0x0f>);
    // The ragdoll controller's test (its first word), the node's test, the dialogue with the
    // player, the ragdoll update, the fade-in skip, the end of the interrupt package.
    e.register(0x0055_2490, |e, a| {
        log_words(e, 0x63, a);
        ret(e.mem.u32(a[0]))
    });
    e.register(0x0055_2470, logged::<0x20>);
    // The interface's dialogue test (`IsInDialoguewithPlayer`'s first question; the process's
    // slot 0x2d8 its second).
    e.register(0x0070_50d0, logged::<0x21>);
    e.register(0x0088_8970, logged::<0x22>);
    e.register(0x008f_f030, logged::<0x23>);
    e.register(0x0088_1680, logged::<0x24>);
    // The movement pass: the milliseconds, the process's move and the two other objects' moves.
    e.register(0x0082_5c00, logged::<0x25>);
    e.register(0x008e_51b0, logged::<0x26>);
    e.register(0x009b_ec10, logged::<0x27>);
    e.register(0x009a_e580, logged::<0x28>);
    // The detection pass: the distance to the player (the float at the actor's +0xf0), the test
    // before the check, the fader's alpha, the random spread (half the upper end), the detection
    // level (writes the noticed and unseen bytes), the attack test (writes the reaction), the
    // combat and reaction tests, the settings' values (+4), the insert near the player, the
    // report and the removal of the perceived actor, the empty-level call.
    e.register(0x0057_23b0, |e, a| {
        log_words(e, 0x64, a);
        Ret {
            st0: if a[0] == 0 {
                0.0
            } else {
                f64::from(e.mem.f32(a[0] + 0xf0))
            },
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
    e.register(0x008a_0d10, |e, a| {
        log_words(e, 0x67, a);
        let bytes = e.mem.u32(ANSWERS + 4 * 0x2a);
        e.mem.set_u8(a[3], (bytes & 1) as u8);
        e.mem.set_u8(a[7], ((bytes >> 1) & 1) as u8);
        ret(e.mem.u32(ANSWERS + 4 * 0x2b))
    });
    e.register(0x008b_06d0, |e, a| {
        log_words(e, 0x68, a);
        let reaction = e.mem.u32(ANSWERS + 4 * 0x2c);
        e.mem.set_u32(a[3], reaction);
        ret(e.mem.u32(ANSWERS + 4 * 0x2d))
    });
    e.register(0x008b_c700, logged::<0x2e>);
    e.register(0x0070_5cf0, logged::<0x2f>);
    e.register(0x008a_78f0, logged::<0x30>);
    e.register(0x0040_3e20, |e, a| {
        log_words(e, 0x69, a);
        ret(a[0] + 4)
    });
    // The actors close to the player: the character controller's distance (the controller's
    // float), the compare of two actors' distances (+0xf0).
    e.register(0x008a_3b50, |e, a| {
        log_words(e, 0x6c, a);
        Ret {
            st0: f64::from(e.mem.f32(a[0])),
            ..Ret::default()
        }
    });
    e.register(0x008c_8bb0, logged::<0x34>);
    // The temporary change list: whether it holds the actor, the desired level.
    e.register(0x005f_65d0, logged::<0x35>);
    e.register(0x0093_34b0, logged::<0x36>);
    // The package check's test: the actor's frame count (`00524c90`) and the node's test.
    e.register(0x0052_4c90, logged::<0x37>);
    e.register(0x00b4_e030, logged::<0x38>);
    // The magic update; the leader (the actor's word +0xf8) and the follower added.
    // `Actor::UpdateMagic` and the rest's regeneration (`008c3c40`, `0088b510`, `0088b5a0`, this
    // family's) run on both sides: their callees by address log their words (0x400 on) and answer 0.
    macro_rules! generic_at {
        ($($i:literal => $a:literal),* $(,)?) => { $( e.register($a, generic::<$i>); )* };
    }
    generic_at!(
        0x401 => 0x0086_7950, 0x402 => 0x0048_f7f0, 0x403 => 0x005f_2420, 0x404 => 0x008c_3790,
        0x405 => 0x0081_8b10, 0x406 => 0x0082_3c40, 0x407 => 0x0088_b740, 0x408 => 0x0057_9670,
        0x409 => 0x008b_e6d0, 0x40a => 0x0064_8b00, 0x40b => 0x008b_e7a0, 0x40c => 0x0064_8050,
        0x40d => 0x0066_dda0, 0x40e => 0x005e_58f0,
    );
    e.register(0x0088_1650, |e, a| {
        log_words(e, 0x6a, a);
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 0xf8) })
    });
    e.register(0x008b_c790, logged::<0x3b>);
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
    // Big enough for the PlayerCharacter fields the native bodies read (the perceived list at
    // +0xd48 among them).
    let a = object(e, 0xe50);
    // The magic caster (+0x88), target (+0x94) and actor value owner (+0xa4), embedded objects: the
    // actor's own vtable will do.
    let vt = e.mem.u32(a);
    for at in [0x88, 0x94, 0xa4] {
        e.mem.set_u32(a + at, vt);
    }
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

/// A follower of the seed: a process of a level (or none), its current package and extra package
/// (procedure 1, 7 or another, or none).
fn follower(e: &mut Engine, r: &mut Rng) -> u32 {
    let f = object(e, 0x100);
    let vt = e.mem.u32(f);
    for at in [0x88, 0x94, 0xa4] {
        e.mem.set_u32(f + at, vt);
    }
    let level = r.pick(&[0, 1, 2, 0xffff_ffff]);
    if level != 0xffff_ffff {
        let process = object(e, 0x400);
        e.mem.set_u32(process + 0x28, level);
        e.mem.set_u32(f + 0x68, process);
    }
    for at in [CURRENT_PACKAGE, 0x44 + EXTRA_PACKAGE_AT] {
        let p = match r.pick(&[0, 1, 7, 3, 0]) {
            0 => 0,
            procedure => package(e, procedure),
        };
        e.mem.set_u32(f + at, p);
    }
    f
}

/// The process lists of seed `seed`: level 0 of six actors (one null; some with followers, the
/// player among them now and then), level 1 of two; the stand-ins' answers and the globals.
fn world(e: &mut Engine, seed: u32) -> u32 {
    stand_ins(e);
    let mut r = Rng(0x9e37_79b9_7f4a_7c15 ^ ((u64::from(seed) << 20) | u64::from(seed)));
    let player = object(e, 0xe50);
    e.mem.set_u32(PLAYER, player);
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
/// process's slots 0x22c (a package of procedure 5, 6 or 3, or none), 0x280, 0x360, 0x5fc and
/// 0x70; and the switches, the callees' answers and the settings.
fn seed_passes(e: &mut Engine, seed: u32, actors: &[u32]) {
    let mut r = Rng(0x2545_f491_4f6c_dd1d ^ ((u64::from(seed) << 24) | u64::from(seed)));
    for &a in actors.iter().filter(|&&a| a != 0) {
        let ragdoll = match r.pick(&[0, 1, 2, 2]) {
            0 => 0,
            test => {
                let c = e.mem.alloc(0x60);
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
        e.mem.set_u32(a + 0xf8, leader);
        e.mem.set_u32(a + 0x108, r.pick(&[0, 2, 2]));
        let controller = match r.pick(&[0, 1, 1]) {
            0 => 0,
            _ => {
                let c = e.mem.alloc(8);
                e.mem
                    .set_u32(c, r.pick(&[0x4120_0000, 0x42c8_0000, 0x7fc0_0000]));
                c
            }
        };
        // The character controller: the process's slot 0x28c (`009306d0`).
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
    e.mem.set_u32(ANSWERS + 4 * 0x2a, r.pick(&[0, 1, 2, 3]));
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
    e.mem.set_u32(
        REPORT_SETTING + 4,
        r.pick(&[0x3f80_0000, 0x4000_0000, 0x7fc0_0000]),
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
        self.family_with_doubles(&AI)
            .family(&leaf::LEAVES)
            .family_with_doubles(&CELL_REFS)
            .goes_by_address(&[ENABLE_CHILDREN])
            .goes_by_address(&[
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
            .ignore_calls(&[
                IS_ACTOR,
                IS_NOT_ACTOR,
                DEAD_TIME,
                SLOT_610_BODY,
                0x005d_43c0,
            ])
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
            count(&e, 0x409),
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
    // (`0047c850`, always false), the crouch byte (`00493bb0`) and the form's extra data
    // (`004181e0`): done in place.
    Diff::new(entry!(0x0096_c330, process_lists::detection_pass(Ptr<_>)))
        .common()
        .goes_by_address(&[0x0040_fbf0, 0x0040_fba0])
        .ignore_calls(&[
            0x0043_d4d0,
            0x0084_d030,
            0x0040_ebd0,
            0x0047_c850,
            0x0049_3bb0,
            0x0041_81e0,
        ])
        .inputs(&[Input::Of(&SEEDS)])
        .setup(|e, case| {
            let lists = world(e, case.word(0));
            with_processes(e, lists);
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

/// The new passes' calls, on the translations: some seed reaches each.
#[test]
fn process_lists_passes_reach_their_calls() {
    let rows: [(&str, u32, u32); 10] = [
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
        ("0096c330: slot 0x2b8", 0x0096_c330, 0x8000 | 0x2b8),
        ("0096d520: a follower let go", 0x0096_d520, 0x56),
        ("0096d520: a follower kept", 0x0096_d520, 0x24),
    ];
    let mut taken = [0u32; 10];
    for &seed in &SEEDS {
        for (row, t) in rows.iter().zip(taken.iter_mut()) {
            let mut e = Engine::new_untyped_for_test();
            let lists = world(&mut e, seed);
            give_player_followers(&mut e, lists);
            if row.1 == 0x0096_c330 {
                with_processes(&mut e, lists);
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

// --- ai-056: the second part of ProcessLists ---------------------------------

/// Maps the page of a global the exe has.
fn map(e: &mut Engine, address: u32) {
    let page = address & !0xfff;
    if !e.mem.is_mapped(page) {
        e.map(page, 0x1000);
    }
}

/// Maps the log page when the test has no world.
fn log_ready(e: &mut Engine) {
    if !e.mem.is_mapped(LOG) {
        e.map(LOG, 0x4000);
    }
}

#[test]
fn process_lists_effect_task_array_reallocate() {
    Diff::new(entry!(
        0x006a_be40,
        process_lists::effect_task_array_reallocate(Ptr, u32, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 12, 0x1000]), Input::Of(&[0, 3])])
    .setup(|e, case| {
        log_ready(e);
        map(e, 0x010a_2720);
        e.mem.set_u32(0x010a_2720, 8);
        e.register(0x00aa_54a0, |e, a| {
            log_words(e, 0x75, a);
            ret(e.mem.alloc(a[1].max(4)))
        });
        e.register(0x0040_1460, |e, a| {
            log_words(e, 0x76, a);
            for i in 0..a[2] {
                let byte = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, byte);
            }
            ret(0)
        });
        e.register(0x00aa_5610, logged::<0x77>);
        let array = e.mem.alloc(0x20);
        let heap = e.mem.alloc(0x20);
        e.mem.set_u32(array + 0x10, heap);
        e.mem.set_u32(array + 8, case.word(0) % 5);
        let old = e.mem.alloc(0x40);
        vec![array, old, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn process_lists_print_lists() {
    Diff::new(entry!(
        0x008d_0600,
        process_lists::print_lists(Ptr, u32, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0x1234]), Input::Of(&[0, 7]), Input::Of(&[0])])
    .run()
    .assert_same();
}

#[test]
fn process_lists_update_animation_scenegraph() {
    Diff::new(entry!(
        0x0096_c860,
        process_lists::update_animation_scenegraph(Ptr)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..64])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        e.register(VT_FN + 0x1e4, slot::<0x1e4>);
        e.register(0x0049_3930, logged::<0x70>);
        e.register(0x0045_0b80, logged::<0x71>);
        e.register(0x00b5_d9f0, logged::<0x72>);
        e.register(0x0049_6960, logged::<0x73>);
        vec![lists]
    })
    .run()
    .assert_same();
}

#[test]
fn process_lists_b_update_lighting() {
    Diff::new(entry!(
        0x0096_c950,
        process_lists::b_update_lighting(Ptr) -> u8
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 0x100])])
    .setup(|e, case| {
        let object = e.mem.alloc(0x160);
        e.mem.set_u8(object + 0x14e, case.word(0) as u8);
        vec![object]
    })
    .run()
    .assert_same();
}

#[test]
fn process_lists_animation_task() {
    Diff::new(entry!(0x0096_cb20, process_lists::animation_task(u32, u32)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            log_ready(e);
            e.register(0x006a_7ad0, |e, a| {
                log_words(e, 0x74, a);
                ret(e.mem.u32(a[0] + 4) + 4 * a[1])
            });
            e.register(0x0049_3930, logged::<0x70>);
            let scrap = e.mem.alloc(0x20);
            let block = e.mem.alloc(0x10);
            e.mem.set_u32(scrap + 4, block);
            for i in 0..3 {
                e.mem.set_u32(block + 4 * i, 0xa000 + i);
            }
            vec![scrap, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn process_lists_alive_actor_list() {
    Diff::new(entry!(0x0096_e290, process_lists::alive_actor_list(Ptr) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 0x1000, 0x011e_0e80])])
        .run()
        .assert_same();
}

#[test]
fn process_lists_set_word_fc() {
    Diff::new(entry!(0x0097_07f0, process_lists::set_word_fc(Ptr, u32)))
        .common()
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 0xdead_beef])])
        .setup(|e, case| {
            let object = e.mem.alloc(0x120);
            vec![object, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn process_lists_player_flag_set_and_get() {
    Diff::new(entry!(0x0097_3a70, process_lists::set_player_flag(Ptr, u8)))
        .common()
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 0x100])])
        .setup(|e, case| {
            let object = e.mem.alloc(0x680);
            vec![object, case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_3a90, process_lists::player_flag(Ptr) -> u8))
        .common()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let object = e.mem.alloc(0x680);
            e.mem.set_u8(object + 0x66c, case.word(0) as u8);
            vec![object]
        })
        .run()
        .assert_same();
}

#[test]
fn process_lists_construct() {
    Diff::new(entry!(0x0096_d020, process_lists::construct(Ptr) -> Ptr))
        .common()
        .inputs(&[])
        .setup(|e, _case| {
            log_ready(e);
            map(e, 0x011d_1530);
            e.mem.set_f32(0x011d_1534, 1.5);
            e.register(0x0096_a850, logged::<0x80>);
            e.register(0x004e_e810, logged::<0x81>);
            e.register(0x008c_9330, logged::<0x83>);
            e.register(0x0090_5e30, logged::<0x84>);
            e.register(0x0086_c6a0, logged::<0x85>);
            e.register(0x0040_3d30, |e, a| {
                log_words(e, 0x86, a);
                for i in 0..a[2] {
                    e.mem.set_u8(a[0] + i, a[1] as u8);
                }
                ret(a[0])
            });
            e.register(0x0040_fbf0, logged::<0x87>);
            e.register(0x0040_fba0, logged::<0x88>);
            e.register(0x00fd_f0a4, logged::<0x89>);
            let lists = e.mem.alloc(0x10400);
            vec![lists]
        })
        .run()
        .assert_same();
}

#[test]
fn process_lists_destroy() {
    Diff::new(entry!(0x0096_d290, process_lists::destroy(Ptr)))
        .common()
        .inputs(&[])
        .setup(|e, _case| {
            log_ready(e);
            e.register(0x008f_25e0, logged::<0x8a>);
            e.register(0x0063_f7b0, |e, a| {
                log_words(e, 0x8b, a);
                let next = e.mem.u32(a[0] + 4);
                if next != 0 {
                    e.mem.set_u32(a[0], e.mem.u32(next));
                    e.mem.set_u32(a[0] + 4, e.mem.u32(next + 4));
                } else {
                    e.mem.set_u32(a[0], 0);
                }
                ret(0)
            });
            e.register(0x0055_a2d0, logged::<0x8c>);
            e.register(0x0090_5e50, logged::<0x8d>);
            e.register(0x008c_9430, logged::<0x8e>);
            e.register(0x004e_e840, logged::<0x8f>);
            e.register(0x0096_a950, logged::<0x90>);
            let lists = e.mem.alloc(0x10400);
            for i in 0..5u32 {
                let crime = e.mem.alloc(0x10);
                let node = e.mem.alloc(8);
                e.mem.set_u32(node, crime);
                e.mem.set_u32(lists + 0x44 + 4 * i, node);
            }
            vec![lists]
        })
        .run()
        .assert_same();
}

#[test]
fn process_lists_add_and_remove_reference() {
    Diff::new(entry!(
        0x0096_d450,
        process_lists::add_reference(Ptr, u32, u32, u32, u32, u32)
    ))
    .common()
    .inputs(&[
        Input::Of(&SEEDS[..16]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 0xffff_ffff]),
    ])
    .setup(|e, case| {
        log_ready(e);
        e.register(0x0096_a970, logged::<0x91>);
        let lists = e.mem.alloc(0x100);
        vec![lists, case.word(1), case.word(2), 0, 0, 0]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0096_d470,
        process_lists::remove_reference(Ptr, u32, u32)
    ))
    .common()
    .inputs(&[
        Input::Of(&SEEDS[..16]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 0xffff_ffff]),
    ])
    .setup(|e, case| {
        log_ready(e);
        e.register(0x0096_aaf0, logged::<0x92>);
        let lists = e.mem.alloc(0x100);
        vec![lists, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

/// The extra slots and callees the second part's functions reach, registered after a world.
fn p2_callees(e: &mut Engine) {
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x8 0x24 0x90 0x94 0x9c 0x13c 0x128 0x214 0x218 0x21c 0x234 0x260 0x274 0x2c4 0x2c8 0x2d4
        0x304 0x33c 0x418 0x428 0x480 0x4c8 0x4d4 0x4d8 0x514 0x540 0x57c 0x584 0x5c0 0x5c4
        0x644 0x664 0x69c 0xfc);
    e.register(0x007d_f1f0, logged::<0x93>);
    e.register(0x0088_42c0, logged::<0x94>);
    e.register(0x0041_ca90, logged::<0x95>);
    e.register(0x0049_3bb0, logged::<0x96>);
    e.register(0x0063_f7b0, |e, a| {
        log_words(e, 0x97, a);
        let next = e.mem.u32(a[0] + 4);
        if next != 0 {
            e.mem.set_u32(a[0], e.mem.u32(next));
            e.mem.set_u32(a[0] + 4, e.mem.u32(next + 4));
        } else {
            e.mem.set_u32(a[0], 0);
        }
        ret(0)
    });
    e.register(0x0090_5330, |e, a| {
        log_words(e, 0x98, a);
        let value = e.mem.u32(a[1]);
        remove_value_from_list(e, a[0], value);
        ret(0)
    });
    e.register(0x0086_61e0, |e, a| {
        log_words(e, 0x99, a);
        for i in 0..a[3] {
            let byte = e.mem.u8(a[2] + i);
            e.mem.set_u8(a[0] + i, byte);
        }
        ret(a[0])
    });
    e.register(0x004a_8f20, |e, a| {
        log_words(e, 0x9a, a);
        ret((a[0] as i32).min(a[1] as i32) as u32)
    });
    e.register(0x0093_1e80, logged::<0x9c>);
    e.register(0x0096_aaf0, logged::<0x9d>);
    e.register(0x008d_6f30, |e, a| {
        log_words(e, 0x9e, a);
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 0x40) })
    });
    e.register(0x0057_5d70, |e, a| {
        log_words(e, 0x9f, a);
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 0x3c) })
    });
    let player = e.mem.u32(PLAYER);
    if player != 0 && e.mem.u32(player + 0x68) == 0 {
        let process = object(e, 0x400);
        e.mem.set_u32(player + 0x68, process);
    }
    map(e, 0x0108_2cb0);
    map(e, 0x0103_56d8);
    e.mem.set_u64(0x0108_2cb0, 0.05f64.to_bits());
    e.mem.set_u64(0x0103_56d8, 24.0f64.to_bits());
}

#[test]
fn process_lists_advance_fast_travel_actors() {
    Diff::new(entry!(
        0x0096_dcb0,
        process_lists::advance_fast_travel_actors(Ptr, u32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..32])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        p2_callees(e);
        let list = e.mem.alloc(8);
        let first = e.mem.u32(e.mem.u32(lists + 8));
        append(e, list, first);
        vec![lists, list]
    })
    .run()
    .assert_same();
}

#[test]
fn process_lists_process_high_actors_for_fast_travel() {
    Diff::new(entry!(
        0x0096_df40,
        process_lists::process_high_actors_for_fast_travel(Ptr)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..32])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        p2_callees(e);
        vec![lists]
    })
    .run()
    .assert_same();
}

#[test]
fn process_lists_release_or_remove_list() {
    Diff::new(entry!(
        0x0096_e150,
        process_lists::release_or_remove_list(Ptr, u32, u8)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        p2_callees(e);
        let list = e.mem.alloc(8);
        let elements = e.mem.u32(lists + 8);
        append(e, list, e.mem.u32(elements));
        append(e, list, e.mem.u32(elements + 4));
        vec![lists, list, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn process_lists_alive_actor_list_helpers() {
    Diff::new(entry!(
        0x0096_e2b0,
        process_lists::add_alive_actor(Ptr, u32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        p2_callees(e);
        let actor = e.mem.u32(e.mem.u32(lists + 8));
        vec![lists, actor]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0096_e2f0,
        process_lists::remove_alive_actor(Ptr, u32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        p2_callees(e);
        let actor = e.mem.u32(e.mem.u32(lists + 8));
        let list = lists + 0x80;
        append(e, list, actor);
        vec![lists, actor]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0096_e310,
        process_lists::rebuild_alive_actors(Ptr)
    ))
    .common()
    .ignore_calls(&[0x0071_7e50])
    .inputs(&[Input::Of(&SEEDS[..16])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        p2_callees(e);
        vec![lists]
    })
    .run()
    .assert_same();
}

#[test]
fn process_lists_remove_actor_close_to_player() {
    Diff::new(entry!(
        0x0096_e6f0,
        process_lists::remove_actor_close_to_player(Ptr, u32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        p2_callees(e);
        let actor = e.mem.u32(e.mem.u32(lists + 8));
        for i in 0..3 {
            e.mem.set_u32(lists + 0x88 + 4 * i, actor + i);
        }
        e.mem.set_u32(lists + 0x150, 3);
        vec![lists, actor]
    })
    .run()
    .assert_same();
}

#[test]
fn process_lists_is_actor_close_to_player() {
    Diff::new(entry!(
        0x0096_e7d0,
        process_lists::is_actor_close_to_player(Ptr, u32, i32) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16]), Input::Of(&[0, 1, 3, 60])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        p2_callees(e);
        let actor = e.mem.u32(e.mem.u32(lists + 8));
        for i in 0..3 {
            e.mem.set_u32(lists + 0x88 + 4 * i, actor + i);
        }
        e.mem.set_u32(lists + 0x150, 3);
        vec![lists, actor, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn process_lists_p2_temp_change_list_and_collect() {
    Diff::new(entry!(
        0x0096_f400,
        process_lists::remove_actor_from_temp_change_list(Ptr, u32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        p2_callees(e);
        let actor = e.mem.u32(e.mem.u32(lists + 8));
        append(e, lists + 0x78, actor);
        e.mem.set_u32(0x011e_0e38, actor);
        vec![lists, actor]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0096_f450,
        process_lists::collect_actors_for(Ptr, u32, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        p2_callees(e);
        e.register(0x0055_b980, |e, _| {
            log_words(e, 0xa3, &[]);
            ret(8)
        });
        e.register(0x0048_39c0, logged::<0xa4>);
        e.mem.set_u32(ANSWERS + 4 * 0x24, case.word(1));
        let actor = e.mem.u32(e.mem.u32(lists + 8));
        vec![lists, actor, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn process_lists_p2_get_actor_ref_in_high() {
    Diff::new(entry!(
        0x0097_0a20,
        process_lists::get_actor_ref_in_high(Ptr, u32, u32) -> u32
    ))
    .common()
    .ignore_calls(&[0x005d_43c0])
    .inputs(&[Input::Of(&SEEDS[..16]), Input::Of(&[0, 1, 0x1000])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        p2_callees(e);
        e.register(0x0042_16f0, |e, a| {
            log_words(e, 0xa5, a);
            ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 0x10) })
        });
        vec![lists, case.word(1), 0]
    })
    .run()
    .assert_same();
}

#[test]
fn process_lists_p2_pick_actor_in_faction() {
    Diff::new(entry!(
        0x0097_0b30,
        process_lists::pick_actor_in_faction(Ptr, u32, u8, u8) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&SEEDS[..16]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        p2_callees(e);
        with_processes(e, lists);
        map(e, 0x0102_2958);
        e.mem.set_u32(0x0102_2958, 0x461c_4000);
        e.register(0x0041_81e0, |e, a| {
            log_words(e, 0xa6, a);
            ret(e.mem.alloc(0xa0))
        });
        e.register(0x0047_d680, logged::<0xa7>);
        e.mem.set_u32(ANSWERS + 4 * 0x27, case.word(1));
        vec![lists, case.word(1), case.word(2), case.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn process_lists_p2_publish_calendar() {
    Diff::new(entry!(0x0097_0d50, process_lists::publish_calendar(Ptr)))
        .common()
        .goes_by_address(&[0x00ec_62c0])
        .inputs(&[Input::Of(&SEEDS[..16])])
        .setup(|e, case| {
            let lists = world(e, case.word(0));
            p2_callees(e);
            e.register(0x0086_7c60, logged::<0xa8>);
            e.register(0x0086_7d20, logged::<0xa9>);
            map(e, 0x011a_39c4);
            map(e, 0x0101_8f8c);
            e.register(0x005a_c190, logged::<0xab>);
            e.register(0x0089_3340, logged::<0xac>);
            e.register(0x008a_1800, logged::<0xad>);
            e.register(0x0086_7da0, logged_float::<0x58, 0x0101_2000>);
            e.mem.set_u32(0x0101_2000, 12.5f32.to_bits());
            e.mem.set_u32(lists + 0x20, 0);
            e.mem.set_u32(lists + 0x30, 8);
            vec![lists]
        })
        .run()
        .assert_same();
}

#[test]
fn process_lists_p2_distance_list_compare() {
    Diff::new(entry!(
        0x0097_0ee0,
        process_lists::distance_list_compare_fn(u32, u32) -> i32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16]), Input::Of(&SEEDS[..16])])
    .setup(|e, case| {
        log_ready(e);
        map(e, 0x011d_ea3c);
        let first = e.mem.alloc(0x100);
        let second = e.mem.alloc(0x100);
        e.mem.set_u32(first + 0xf0, case.word(0));
        e.mem.set_u32(second + 0xf0, case.word(1));
        e.mem.set_u32(0x011d_ea3c, first);
        e.register(0x0057_23b0, |e, a| {
            log_words(e, 0x64, a);
            Ret {
                st0: f64::from(e.mem.f32(a[0] + 0xf0)),
                ..Ret::default()
            }
        });
        vec![first, second]
    })
    .run()
    .assert_same();
}

/// A list with `value` removed from it (the remove stand-in): the head node's contents are
/// replaced by its successor's when the head goes.
fn remove_value_from_list(e: &mut Engine, list: u32, value: u32) {
    let mut node = list;
    let mut previous = 0u32;
    while node != 0 && e.mem.u32(node) != 0 {
        if e.mem.u32(node) == value {
            let next = e.mem.u32(node + 4);
            if previous == 0 {
                if next != 0 {
                    e.mem.set_u32(node, e.mem.u32(next));
                    e.mem.set_u32(node + 4, e.mem.u32(next + 4));
                } else {
                    e.mem.set_u32(node, 0);
                    e.mem.set_u32(node + 4, 0);
                }
            } else {
                e.mem.set_u32(previous + 4, next);
            }
            return;
        }
        previous = node;
        node = e.mem.u32(node + 4);
    }
}

/// The head node of a list dropped (the pop-front stand-in).
fn pop_front(e: &mut Engine, list: u32) {
    let next = e.mem.u32(list + 4);
    if next != 0 {
        e.mem.set_u32(list, e.mem.u32(next));
        e.mem.set_u32(list + 4, e.mem.u32(next + 4));
    } else {
        e.mem.set_u32(list, 0);
    }
}

/// A world of crimes: six crime lists (kind 0 to 5), each a list of crimes whose kind is at +4,
/// victim at +8, first actor at +0xc, a word at +0x28, a time at +0x34 and a known-by list at
/// +0x38. The stand-ins the crime functions reach are registered too.
fn crime_world(e: &mut Engine, seed: u32) -> u32 {
    let lists = world(e, seed);
    p2_callees(e);
    let mut r = Rng(0x1234_5678 ^ u64::from(seed));
    let victim = e.mem.u32(e.mem.u32(lists + 8));
    for kind in 0..6u32 {
        let count = if kind == 0 {
            r.pick(&[1, 1, 2])
        } else {
            r.pick(&[0, 1, 1, 2])
        };
        if count == 0 {
            e.mem.set_u32(lists + 0x44 + 4 * kind, 0);
            continue;
        }
        let list = e.mem.alloc(8);
        e.mem.set_u32(lists + 0x44 + 4 * kind, list);
        for n in 0..count {
            let crime = e.mem.alloc(0x40);
            e.mem.set_u32(crime + 4, kind);
            e.mem.set_u32(crime + 8, if n == 0 { victim } else { 0 });
            e.mem.set_u32(crime + 0xc, victim);
            e.mem.set_u32(crime + 0x28, r.pick(&[0, 1, 2, 3]));
            e.mem
                .set_u32(crime + 0x34, r.pick(&[0, 0x3f00_0000, 0x4120_0000]));
            let known = e.mem.alloc(8);
            e.mem.set_u32(crime + 0x38, known);
            append(e, known, victim);
            append(e, list, crime);
        }
    }
    e.register(0x009e_32d0, |e, a| {
        log_words(e, 0xa0, a);
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 0x38) })
    });
    e.register(0x008b_cc60, |e, a| {
        log_words(e, 0xa1, a);
        e.mem.set_u32(a[1], e.mem.u32(a[0] + 0x34));
        ret(0)
    });
    e.register(0x0043_5e00, |e, a| {
        log_words(e, 0xa2, a);
        Ret {
            st0: f64::from(e.mem.f32(a[0])),
            ..Ret::default()
        }
    });
    e.register(0x005b_5e40, logged::<0xae>);
    e.register(0x0041_cf00, |e, a| {
        log_words(e, 0xaf, a);
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 0x10) })
    });
    e.register(0x0047_eb90, logged::<0xb0>);
    e.register(0x009e_b9a0, logged::<0xb1>);
    e.register(0x0090_5330, |e, a| {
        log_words(e, 0x98, a);
        let value = e.mem.u32(a[1]);
        remove_value_from_list(e, a[0], value);
        ret(0)
    });
    lists
}

#[test]
fn process_lists_p2_crime_lists() {
    Diff::new(entry!(
        0x0097_1fd0,
        process_lists::take_old_crimes(Ptr, f32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&SEEDS[..16]),
        Input::Of(&[0, 0x3f00_0000, 0x4120_0000]),
    ])
    .setup(|e, case| {
        let lists = crime_world(e, case.word(0));
        vec![lists, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0097_21f0, process_lists::file_crime(Ptr, u32)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..16])])
        .setup(|e, case| {
            let lists = crime_world(e, case.word(0));
            let crime = e.mem.u32(e.mem.u32(e.mem.u32(lists + 0x44)));
            vec![lists, crime]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0097_22e0,
        process_lists::another_known_crime(Ptr, u32, u32) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16])])
    .setup(|e, case| {
        let lists = crime_world(e, case.word(0));
        let actor = e.mem.u32(e.mem.u32(lists + 8));
        let crime = e.mem.u32(e.mem.u32(e.mem.u32(lists + 0x44)));
        vec![lists, actor, crime]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0097_24e0,
        process_lists::first_crime_with_word(Ptr, i32, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16]), Input::Of(&[0, 3, 5, 6])])
    .setup(|e, case| {
        let lists = crime_world(e, case.word(0));
        vec![lists, case.word(1), 1]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0097_2570,
        process_lists::first_crime_of_actor(Ptr, u32, u32, i32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16]), Input::Of(&[0, 3])])
    .setup(|e, case| {
        let lists = crime_world(e, case.word(0));
        let actor = e.mem.u32(e.mem.u32(lists + 8));
        let victim = e.mem.u32(e.mem.u32(lists + 8));
        vec![lists, actor, victim, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0097_2600,
        process_lists::crime_matches(Ptr, u32, u32, u32, i32, u32, i32) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16]), Input::Of(&[0, 3, 0xffff_ffff])])
    .setup(|e, case| {
        let lists = crime_world(e, case.word(0));
        let actor = e.mem.u32(e.mem.u32(lists + 8));
        let victim = e.mem.u32(e.mem.u32(lists + 8));
        vec![lists, victim, actor, 0, case.word(1), 0, 1]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0097_26e0,
        process_lists::remove_crime_from_kind_list(Ptr, u32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16])])
    .setup(|e, case| {
        let lists = crime_world(e, case.word(0));
        let crime = e.mem.u32(e.mem.u32(e.mem.u32(lists + 0x44)));
        vec![lists, crime]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0097_2740,
        process_lists::get_crime_index(Ptr, u32, u32) -> u16
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16]), Input::Of(&[0, 3])])
    .setup(|e, case| {
        let lists = crime_world(e, case.word(0));
        let crime = e.mem.u32(e.mem.u32(e.mem.u32(lists + 0x44)));
        vec![lists, case.word(1), crime]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0097_27c0,
        process_lists::get_crime_by_index(Ptr, u32, u16) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16]), Input::Of(&[0, 3])])
    .setup(|e, case| {
        let lists = crime_world(e, case.word(0));
        vec![lists, case.word(1), 1]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0097_2aa0,
        process_lists::remove_actor_crimes(Ptr, u32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16])])
    .setup(|e, case| {
        let lists = crime_world(e, case.word(0));
        let actor = e.mem.u32(e.mem.u32(lists + 8));
        vec![lists, actor]
    })
    .run()
    .assert_same();
}

/// The further stand-ins the AI passes reach: packages and their targets, alarm tests, combat
/// and dialogue tests, the furniture chain, the followers and the temporary change list's
/// decisions.
fn p2_more(e: &mut Engine) {
    p2_callees(e);
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x60 0x9c 0x200 0x204 0x284 0x288 0x324 0x364 0x1f4 0x418 0x428 0x2c4 0x480
        0x4d4 0x4d8 0x514 0x540 0x57c 0x584 0x5c0 0x5c4 0x644 0x664 0x69c);
    e.register(0x0093_44a0, |e, a| {
        log_words(e, 0xc0, a);
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 0x70) })
    });
    e.register(0x0088_1510, |e, a| {
        log_words(e, 0xc7, a);
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 0x70) })
    });
    e.register(0x0063_2d20, logged::<0xc1>);
    e.register(0x0083_fd60, logged::<0xc2>);
    e.register(0x009e_c810, logged::<0xc3>);
    e.register(0x009e_c850, logged::<0xc4>);
    e.register(0x0056_8e50, |e, a| {
        log_words(e, 0xc5, a);
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 0x44) })
    });
    e.register(0x0042_5fd0, |e, a| {
        log_words(e, 0xc6, a);
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0]) })
    });
    e.register(0x0088_6080, |e, a| {
        log_words(e, 0xc8, a);
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 0x50) })
    });
    e.register(0x009f_3390, logged::<0xc9>);
    e.register(0x0067_f390, |e, a| {
        log_words(e, 0xca, a);
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0]) })
    });
    e.register(0x0067_8ca0, |e, a| {
        log_words(e, 0xcb, a);
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 4) })
    });
    e.register(0x0056_9b80, logged::<0xcc>);
    e.register(0x0056_8680, |e, a| {
        log_words(e, 0xcd, a);
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0]) })
    });
    e.register(0x0050_9420, logged::<0xce>);
    e.register(0x0050_93f0, logged::<0xcf>);
    e.register(0x0056_82c0, |e, a| {
        log_words(e, 0xd0, a);
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 8) })
    });
    e.register(0x0056_8500, logged::<0xd1>);
    e.register(0x0056_7790, logged::<0xd2>);
    e.register(0x0057_85e0, logged::<0xd3>);
    e.register(0x0088_d2f0, logged::<0xd4>);
    e.register(0x006d_6f80, logged::<0xd5>);
    e.register(0x0057_5830, logged::<0xd6>);
    e.register(0x0056_2020, logged::<0xd7>);
    e.register(0x00c3_dfa0, logged::<0xd8>);
    e.register(0x0045_0b60, logged::<0xd9>);
    e.register(0x008a_81e0, |e, a| {
        log_words(e, 0xda, a);
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 0x84) })
    });
    e.register(0x0040_30b0, |e, a| {
        log_words(e, 0xdb, a);
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 0x14) })
    });
    e.register(0x0098_18b0, logged::<0xdc>);
    e.register(0x008b_c700, logged::<0xdd>);
    e.register(0x008a_61b0, logged::<0xde>);
    e.register(0x008b_cb40, logged::<0xdf>);
    e.register(0x0041_cf30, logged::<0xe0>);
    e.register(0x005d_8a70, logged::<0xe1>);
    e.register(0x0042_e800, |e, a| {
        log_words(e, 0xe2, a);
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 0x14) })
    });
    e.register(0x008b_8ca0, |e, a| {
        log_words(e, 0xe3, a);
        ret(4)
    });
    e.register(0x005a_2270, logged::<0xe4>);
    e.register(0x0089_3530, logged_float::<0xe5, 0x0101_2000>);
    e.register(0x005f_0b00, |e, a| {
        log_words(e, 0xe6, a);
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 0x90) })
    });
    e.register(0x0047_f600, logged::<0xe7>);
    e.register(0x0051_6bf0, logged::<0xe8>);
    e.register(0x0095_4a70, logged::<0xeb>);
    e.register(0x008a_d910, logged::<0xec>);
    e.register(0x0057_4900, logged::<0xee>);
    e.register(0x0070_5190, logged::<0xef>);
    e.register(0x0092_f160, logged::<0xf0>);
    e.register(0x0048_4e60, logged::<0xf1>);
    e.register(0x0087_f3d0, logged::<0xf2>);
    e.register(0x0087_f4a0, logged::<0xf3>);
    e.register(0x0052_6100, |e, _| {
        log_words(e, 0xf4, &[]);
        ret(1000)
    });
    e.register(0x0086_7e30, |e, a| {
        log_words(e, 0xf5, a);
        ret(500)
    });
    e.register(0x0056_7d20, logged::<0xf6>);
    e.register(0x0052_6320, logged::<0xf7>);
    e.register(0x0070_2640, |e, _| {
        log_words(e, 0xf8, &[]);
        ret(0x3f0)
    });
    e.register(0x0041_df90, |e, a| {
        log_words(e, 0xf9, a);
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 0x20) })
    });
    e.register(0x0041_de40, logged::<0xfa>);
    e.register(0x0041_dfd0, logged::<0xfb>);
    e.register(0x0057_2270, logged::<0xfc>);
    e.register(0x0040_fbf0, logged::<0xfd>);
    e.register(0x0040_fba0, logged::<0xfe>);
    e.register(0x0078_d200, |e, a| {
        log_words(e, 0xff, a);
        ret(1)
    });
    e.register(0x0096_a970, logged::<0x100>);
    e.register(0x0096_aaf0, logged::<0x101>);
    e.register(0x0093_1e80, logged::<0x103>);
    e.register(0x0089_5110, logged::<0x104>);
    e.register(0x0049_3bb0, logged::<0x96>);
    e.register(0x0097_fa10, logged::<0x105>);
    e.register(0x0056_53d0, logged::<0x106>);
    e.register(0x008a_0d10, |e, a| {
        log_words(e, 0x107, a);
        e.mem.set_u32(a[3], e.mem.u32(ANSWERS + 4 * 0xa));
        ret(e.mem.u32(ANSWERS + 4 * 0x2b))
    });
    e.register(0x005a_e380, |e, a| {
        log_words(e, 0x108, a);
        ret(2)
    });
    e.register(0x0043_7bd0, logged::<0x29>);
    e.register(0x0057_23b0, |e, a| {
        log_words(e, 0x64, a);
        Ret {
            st0: if a[0] == 0 {
                0.0
            } else {
                f64::from(e.mem.f32(a[0] + 0xf0))
            },
            ..Ret::default()
        }
    });
    e.register(0x0084_d030, |e, a| {
        log_words(e, 0x109, a);
        Ret {
            st0: f64::from(e.mem.f32(a[0] + 0xc)),
            ..Ret::default()
        }
    });
    e.register(0x0086_7da0, logged_float::<0x58, 0x0101_2000>);
    e.mem.set_u32(0x0101_2000, 12.5f32.to_bits());
    e.mem.set_u32(0x0101_2060, 0); // 0.0 as a double's low word (high word 0)
    map(e, 0x0102_c188);
    e.mem.set_u64(0x0102_c188, 350.0f64.to_bits());
    map(e, 0x011d_df38);
    e.mem.set_u32(0x011d_df38, 0);
}

#[test]
fn process_lists_p2_alarms_and_packages() {
    Diff::new(entry!(
        0x0097_11e0,
        process_lists::send_actors_yell_alarm(Ptr, u32, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        p2_more(e);
        with_processes(e, lists);
        e.mem.set_u32(lists + 0x20, 0);
        e.mem.set_u32(lists + 0x30, 8);
        let reference = e.mem.u32(e.mem.u32(lists + 8));
        let nodes = e.mem.alloc(8);
        append(e, nodes, e.mem.u32(e.mem.u32(lists + 8) + 4));
        vec![lists, reference, nodes]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0097_15c0,
        process_lists::send_actors_alarm(Ptr, u32, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        p2_more(e);
        with_processes(e, lists);
        e.mem.set_u32(lists + 0x20, 0);
        e.mem.set_u32(lists + 0x30, 8);
        let target = e.mem.u32(e.mem.u32(lists + 8));
        let nodes = e.mem.alloc(8);
        append(e, nodes, e.mem.u32(e.mem.u32(lists + 8) + 4));
        vec![lists, target, nodes]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0097_19e0,
        process_lists::get_actors_process_crime_alarm(Ptr, u32, u8) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        p2_more(e);
        with_processes(e, lists);
        e.mem.set_u32(lists + 0x20, 0);
        e.mem.set_u32(lists + 0x30, 8);
        let crime = e.mem.alloc(0x10);
        vec![lists, crime, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0097_1ba0,
        process_lists::turn_off_movement_in_high(Ptr)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        p2_more(e);
        with_processes(e, lists);
        vec![lists]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0097_1c30,
        process_lists::list_actors_working_on(Ptr, u32, u32, u8) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&SEEDS[..16]),
        Input::Of(&[0, 2]),
        Input::Of(&[0x12, 0x15]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        p2_more(e);
        with_processes(e, lists);
        e.mem.set_u32(lists + 0x20, 0);
        e.mem.set_u32(lists + 0x30, 8);
        vec![lists, case.word(1), case.word(2), case.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn process_lists_p2_combat_fatigue_and_followers() {
    Diff::new(entry!(
        0x0097_2840,
        process_lists::update_combat_targets(Ptr, u32, u8)
    ))
    .common()
    .ignore_calls(&[0x005d_43c0])
    .ignore_calls(&[0x0071_7e50])
    .inputs(&[Input::Of(&SEEDS[..16]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        let lists = world_at_the_game_lists(e, case.word(0));
        p2_more(e);
        with_processes(e, lists);
        e.mem.set_u32(0x011e_0e84 + 0x1c, 0);
        e.mem.set_u32(0x011e_0e84 + 0x2c, 8);
        let target = e.mem.u32(e.mem.u32(lists + 8));
        vec![lists, target, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0097_2bb0, process_lists::fatigue_pass(Ptr)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..16])])
        .setup(|e, case| {
            let lists = world(e, case.word(0));
            p2_more(e);
            with_processes(e, lists);
            vec![lists]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0097_3460,
        process_lists::actor_wants_reference(Ptr, u32) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        p2_more(e);
        with_processes(e, lists);
        let reference = e.mem.u32(e.mem.u32(lists + 8));
        vec![lists, reference]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0097_3590,
        process_lists::build_follower_list_recursive(Ptr, u32, u32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        p2_more(e);
        with_processes(e, lists);
        let reference = e.mem.u32(e.mem.u32(lists + 8));
        let list = e.mem.alloc(8);
        vec![lists, reference, list]
    })
    .run()
    .assert_same();
}

#[test]
fn process_lists_p2_notice_and_owner() {
    Diff::new(entry!(
        0x0097_3710,
        process_lists::highest_notice_value(Ptr, u32, u8) -> i32
    ))
    .common()
    .ignore_calls(&[0x005d_43c0])
    .inputs(&[Input::Of(&SEEDS[..16]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        p2_more(e);
        with_processes(e, lists);
        let reference = e.mem.u32(e.mem.u32(lists + 8));
        vec![lists, reference, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0097_3ab0,
        process_lists::owner_actor_of(Ptr, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        p2_more(e);
        with_processes(e, lists);
        let reference = e.mem.u32(e.mem.u32(lists + 8));
        vec![lists, reference]
    })
    .run()
    .assert_same();
}

#[test]
fn process_lists_p2_process_slots() {
    Diff::new(entry!(
        0x0097_3cb0,
        process_lists::tell_processes_reference(Ptr, u32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        p2_more(e);
        with_processes(e, lists);
        let reference = e.mem.u32(e.mem.u32(lists + 8));
        vec![lists, reference]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0097_3d50,
        process_lists::object_with_base_value(Ptr, u32) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        p2_more(e);
        with_processes(e, lists);
        vec![lists, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0097_3de0,
        process_lists::end_interrupt_far_actors(Ptr)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        p2_more(e);
        with_processes(e, lists);
        e.register(0x0055_b980, |e, _| {
            log_words(e, 0xa3, &[]);
            ret(8)
        });
        vec![lists]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0097_3ee0,
        process_lists::end_interrupt_for_reference(Ptr, u32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        p2_more(e);
        with_processes(e, lists);
        e.register(0x0055_b980, |e, _| {
            log_words(e, 0xa3, &[]);
            ret(8)
        });
        let reference = e.mem.u32(e.mem.u32(lists + 8));
        vec![lists, reference]
    })
    .run()
    .assert_same();
}

#[test]
fn process_lists_p2_update_package_targets() {
    Diff::new(entry!(
        0x0097_0810,
        process_lists::update_package_targets(Ptr, u32)
    ))
    .common()
    .ignore_calls(&[0x0071_7e50])
    .inputs(&[Input::Of(&SEEDS[..16])])
    .setup(|e, case| {
        let lists = world_at_the_game_lists(e, case.word(0));
        p2_more(e);
        with_processes(e, lists);
        e.register(0x0041_c930, logged::<0x10a>);
        e.register(0x0042_ce10, logged::<0x10b>);
        e.mem.set_u32(0x011e_0e84 + 0x1c, 0);
        e.mem.set_u32(0x011e_0e84 + 0x2c, 8);
        let target = e.mem.u32(e.mem.u32(lists + 8));
        vec![lists, target]
    })
    .run()
    .assert_same();
}

#[test]
fn process_lists_p2_actors_detecting_reference() {
    Diff::new(entry!(
        0x0097_0f60,
        process_lists::actors_detecting_reference(Ptr, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        p2_more(e);
        with_processes(e, lists);
        let actor = e.mem.u32(e.mem.u32(lists + 8));
        let reference = e.mem.alloc(0x40);
        e.mem.set_u32(reference + 0xc, actor);
        vec![lists, reference]
    })
    .run()
    .assert_same();
}

#[test]
fn process_lists_p2_change_process_level_temp_list() {
    Diff::new(entry!(
        0x0096_eb40,
        process_lists::change_process_level_temp_list(Ptr)
    ))
    .common()
    .ignore_calls(&[0x0093_1850])
    .inputs(&[Input::Of(&SEEDS[..24])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        p2_more(e);
        with_processes(e, lists);
        let elements = e.mem.u32(lists + 8);
        for i in 0..4u32 {
            let actor = e.mem.u32(elements + 4 * i);
            if actor != 0 {
                answer(e, actor, 0xfc, 1);
                append(e, lists + 0x78, actor);
            }
        }
        vec![lists]
    })
    .max_cases(48)
    .run()
    .assert_same();
}

#[test]
fn process_lists_p2_place_actors_in_beds_or_chairs() {
    Diff::new(entry!(
        0x0097_2d30,
        process_lists::place_actors_in_beds_or_chairs(Ptr)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..12])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        p2_more(e);
        with_processes(e, lists);
        let tes = e.mem.alloc(0x40);
        e.mem.set_u32(0x011d_ea10, tes);
        let furniture = e.mem.alloc(0x100);
        let base = e.mem.alloc(0x40);
        e.mem.set_u32(furniture + 0x20, base);
        e.mem
            .set_u32(furniture + 0x40, e.mem.u32(e.mem.u32(lists + 8)));
        let furniture_list = e.mem.alloc(8);
        append(e, furniture_list, furniture);
        e.mem.set_u32(0x0101_2100, furniture_list);
        e.register(0x0055_ac00, |e, a| {
            log_words(e, 0x10c, a);
            ret(e.mem.u32(0x0101_2100))
        });
        e.register(0x0057_5ca0, |e, a| {
            log_words(e, 0x10e, a);
            ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 0x40) })
        });
        e.register(0x0049_38e0, logged::<0x10f>);
        e.register(0x008a_3b30, logged::<0x110>);
        e.register(0x0089_1d30, |e, a| {
            log_words(e, 0x111, a);
            ret(1)
        });
        vec![lists]
    })
    .max_cases(24)
    .run()
    .assert_same();
}

/// A world of temporary effects: the two effect lists of a world (some effect objects in each,
/// their slots answered), and the `NiPointer` list stand-ins the effect sweeps reach.
fn effect_world(e: &mut Engine, seed: u32) -> u32 {
    let lists = world(e, seed);
    p2_callees(e);
    let mut r = Rng(0xfeed_face ^ u64::from(seed));
    for list_at in [0x58u32, 0x60] {
        let n = r.pick(&[0, 1, 2]);
        for _ in 0..n {
            let effect = object(e, 0x100);
            answer(e, effect, 0x9c, r.pick(&[0, 2, 4, 5, 6, 7]));
            answer(e, effect, 0x94, r.pick(&[0, 1]));
            answer(e, effect, 0x90, r.pick(&[0, 1]));
            e.mem.set_u32(effect + 0xc, e.mem.u32(e.mem.u32(lists + 8)));
            append(e, lists + list_at, effect);
        }
    }
    e.register(0x0063_3c90, |e, a| {
        log_words(e, 0xb2, a);
        e.mem.set_u32(a[0], a[1]);
        ret(0)
    });
    e.register(0x0045_cec0, logged::<0xb3>);
    e.register(0x0063_1620, |e, a| {
        log_words(e, 0xb4, a);
        let effect = e.mem.u32(a[1]);
        let mut node = a[0];
        let mut previous = 0u32;
        while node != 0 && e.mem.u32(node) != 0 {
            if e.mem.u32(node) == effect {
                let next = e.mem.u32(node + 4);
                if previous == 0 {
                    if next != 0 {
                        e.mem.set_u32(node, e.mem.u32(next));
                        e.mem.set_u32(node + 4, e.mem.u32(next + 4));
                    } else {
                        e.mem.set_u32(node, 0);
                        e.mem.set_u32(node + 4, 0);
                    }
                } else {
                    e.mem.set_u32(previous + 4, next);
                }
                break;
            }
            previous = node;
            node = e.mem.u32(node + 4);
        }
        ret(0)
    });
    e.register(0x0052_a9b0, |e, a| {
        log_words(e, 0xb5, a);
        let effect = e.mem.u32(a[1]);
        append(e, a[0], effect);
        ret(0)
    });
    e.register(0x004a_4460, |e, a| {
        log_words(e, 0xb6, a);
        ret(u32::from(e.mem.u32(a[0]) == 0 && e.mem.u32(a[0] + 4) == 0))
    });
    e.register(0x004e_e8a0, |e, a| {
        log_words(e, 0xb7, a);
        pop_front(e, a[0]);
        ret(0)
    });
    e.register(0x0086_8490, logged::<0xb8>);
    e.register(0x0041_fd00, logged::<0xb9>);
    e.register(0x00ec_43fb, |e, a| {
        log_words(e, 0xba, a);
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 0x80) })
    });
    e.register(0x0070_0300, |e, a| {
        log_words(e, 0xbb, a);
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 0x10) })
    });
    e.register(0x0049_0e40, |e, a| {
        log_words(e, 0xbc, a);
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 0x20) })
    });
    e.register(0x0045_0f90, logged::<0xbd>);
    lists
}

#[test]
fn process_lists_p2_effect_lists() {
    Diff::new(entry!(
        0x0097_3fd0,
        process_lists::add_temp_effect(Ptr, u32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16]), Input::Of(&[0, 2, 4, 6, 7])])
    .setup(|e, case| {
        let lists = effect_world(e, case.word(0));
        let effect = object(e, 0x100);
        answer(e, effect, 0x9c, case.word(1));
        vec![lists, effect]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0097_40a0,
        process_lists::remove_effects_of_reference(Ptr, u32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16])])
    .setup(|e, case| {
        let lists = effect_world(e, case.word(0));
        let reference = e.mem.u32(e.mem.u32(lists + 8));
        vec![lists, reference]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0097_4290,
        process_lists::remove_caster_effects(Ptr, u32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16])])
    .setup(|e, case| {
        let lists = effect_world(e, case.word(0));
        let owner = e.mem.u32(e.mem.u32(lists + 8));
        let mut node = lists + 0x58;
        while node != 0 && e.mem.u32(node) != 0 {
            let effect = e.mem.u32(node);
            let caster = object(e, 0x40);
            e.mem.set_u32(caster + 0x10, owner);
            e.mem.set_u32(effect + 0x80, caster);
            node = e.mem.u32(node + 4);
        }
        vec![lists, owner]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0097_4420,
        process_lists::update_temp_effects(Ptr, f32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16]), Input::Of(&[0, 0x3f80_0000])])
    .setup(|e, case| {
        let lists = effect_world(e, case.word(0));
        no_nulls(e, lists);
        vec![lists, case.word(1)]
    })
    .run()
    .assert_same();
}

// --- ai-057: ProcessLists from 009746c0 to 00978ea0 -----------------------------------------

/// Every effect held by the two temporary effect lists of `lists`.
fn each_effect(e: &mut Engine, lists: u32, mut visit: impl FnMut(&mut Engine, u32)) {
    for at in [0x58u32, 0x60] {
        let mut node = lists + at;
        while node != 0 {
            let effect = e.mem.u32(node);
            if effect != 0 {
                visit(e, effect);
            }
            node = e.mem.u32(node + 4);
        }
    }
}

/// Field `field` of the `index`th effect of the two lists, or 0 when there are fewer.
fn effect_field(e: &mut Engine, lists: u32, index: u32, field: u32) -> u32 {
    let mut seen = 0u32;
    let mut answer = 0u32;
    each_effect(e, lists, |e, effect| {
        if seen == index {
            answer = e.mem.u32(effect + field);
        }
        seen = seen.wrapping_add(1);
    });
    answer
}

/// Fills every effect of the two lists with the fields the shader-hit sweeps read.
fn seed_effects(e: &mut Engine, lists: u32) {
    let mut index = 0u32;
    each_effect(e, lists, |e, effect| {
        let i = index;
        index = index.wrapping_add(1);
        e.mem.set_u32(effect + 0x20, i & 1);
        e.mem.set_u32(effect + 0xc, i % 3);
        e.mem
            .set_u32(effect + 0x10, FLOATS[(i as usize) % FLOATS.len()]);
        e.mem.set_u32(effect + 0x14, i & 1);
        e.mem.set_u32(effect + 0x28, i & 1);
        e.mem.set_u32(effect + 0x2c, i % 3);
        e.mem.set_u32(effect + 0x30, i % 2);
        let owner = object(e, 0x40);
        let texture = object(e, 0x20);
        answer(e, texture, 4, i % 2);
        e.mem.set_u32(owner + 0x30, texture);
        e.mem.set_u32(effect + 0x18, owner);
    });
}

/// The stand-ins the shader-hit effect sweeps reach.
fn effect_sweep_callees(e: &mut Engine) {
    e.register(VT_FN + 0xc4, slot::<0xc4>);
    // The effect class test: odd effects are of the asked class.
    e.register(0x0043_b300, |e, a| {
        log_words(e, 0xc0, a);
        ret(u32::from(a[1] != 0 && e.mem.u32(a[1] + 0x20) & 1 != 0))
    });
    // The effect's worldspace (also the muzzle flash's reference).
    e.register(0x0044_1110, |e, a| {
        log_words(e, 0xc1, a);
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 0xc) })
    });
    e.register(0x0046_1310, logged::<0xc2>);
    e.register(0x0092_9260, logged::<0xc3>);
    e.register(0x0055_b980, |e, a| {
        log_words(e, 0xc4, a);
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 0x2c) })
    });
    e.register(0x0040_8b20, |e, a| {
        log_words(e, 0xc5, a);
        ret(u32::from(a[0] == a[1]))
    });
    e.register(0x0062_1b00, |e, a| {
        log_words(e, 0xc6, a);
        Ret {
            st0: f64::from(f32::from_bits(if a[0] == 0 {
                0
            } else {
                e.mem.u32(a[0] + 0x10)
            })),
            ..Ret::default()
        }
    });
    e.register(0x0054_3c30, |e, a| {
        log_words(e, 0xc7, a);
        ret(u32::from(a[0] != 0 && e.mem.u32(a[0] + 0x14) & 1 != 0))
    });
    e.register(0x0059_bb30, |e, a| {
        log_words(e, 0xc8, a);
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 0x30) })
    });
    e.register(0x0070_43c0, |e, a| {
        log_words(e, 0xc9, a);
        ret(u32::from(a[0] == 0))
    });
    e.register(0x0082_16c0, logged::<0xca>);
}

#[test]
fn process_lists_p3_shader_hit_effect_sweeps() {
    Diff::new(entry!(0x0097_49b0, process_lists::fn_009749b0(Ptr, u32)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let lists = effect_world(e, case.word(0));
            effect_sweep_callees(e);
            seed_effects(e, lists);
            let worldspace = effect_field(e, lists, case.word(1), 0xc);
            vec![lists, worldspace]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0097_4a50,
        process_lists::processlists_finish_magic_shader_hit_effect(Ptr, u32, u32)
    ))
    .common()
    .inputs(&[
        Input::Of(&SEEDS[..8]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        let lists = effect_world(e, case.word(0));
        effect_sweep_callees(e);
        seed_effects(e, lists);
        let worldspace = effect_field(e, lists, case.word(1), 0xc);
        let shader = effect_field(e, lists, case.word(2), 0x30);
        vec![lists, worldspace, shader]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0097_4af0, process_lists::fn_00974af0(Ptr, u32)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            let lists = effect_world(e, case.word(0));
            effect_sweep_callees(e);
            seed_effects(e, lists);
            let shader = effect_field(e, lists, case.word(1), 0x30);
            vec![lists, shader]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0097_4b80,
        process_lists::fn_00974b80(Ptr, u32, u32)
    ))
    .common()
    .inputs(&[
        Input::Of(&SEEDS[..8]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        let lists = effect_world(e, case.word(0));
        effect_sweep_callees(e);
        seed_effects(e, lists);
        let worldspace = effect_field(e, lists, case.word(1), 0xc);
        let name = effect_field(e, lists, case.word(2), 0x2c);
        vec![lists, worldspace, name]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0097_4c30, process_lists::fn_00974c30(Ptr)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8])])
        .setup(|e, case| {
            let lists = effect_world(e, case.word(0));
            effect_sweep_callees(e);
            seed_effects(e, lists);
            vec![lists]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_4cb0, process_lists::fn_00974cb0(Ptr, u32) -> u32))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let lists = effect_world(e, case.word(0));
            effect_sweep_callees(e);
            seed_effects(e, lists);
            let worldspace = effect_field(e, lists, case.word(1), 0xc);
            vec![lists, worldspace]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0097_4db0,
        process_lists::processlists_find_and_cleanup_weapon_shader_hit_effect(Ptr, u32, u32)
    ))
    .common()
    .inputs(&[
        Input::Of(&SEEDS[..8]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        let lists = effect_world(e, case.word(0));
        effect_sweep_callees(e);
        seed_effects(e, lists);
        let worldspace = effect_field(e, lists, case.word(1), 0xc);
        let shader = effect_field(e, lists, case.word(2), 0x30);
        vec![lists, worldspace, shader]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0097_4e90, process_lists::fn_00974e90(Ptr, u32, u32) -> bool))
        .common()
        .inputs(&[
            Input::Of(&SEEDS[..8]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            let lists = effect_world(e, case.word(0));
            effect_sweep_callees(e);
            seed_effects(e, lists);
            vec![lists, case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// An array object of `BSSimpleArray` shape: vtable, buffer (+4), size (+8), capacity (+0xc).
fn array_object(e: &mut Engine, size: u32, capacity: u32) -> u32 {
    let array = object(e, 0x20);
    let buffer = e.mem.alloc(0x40);
    e.mem.set_u32(array + 4, buffer);
    e.mem.set_u32(array + 8, size);
    e.mem.set_u32(array + 0xc, capacity);
    array
}

/// The stand-ins the scrap array helpers reach.
fn array_callees(e: &mut Engine) {
    e.map(LOG, 0x4000);
    e.register(VT_FN + 4, slot::<4>);
    e.register(0x0043_8b90, |e, a| {
        log_words(e, 0xd0, a);
        ret(u32::from(e.mem.u32(a[0] + 8) == e.mem.u32(a[0] + 0xc)))
    });
    e.register(0x009a_3910, |e, a| {
        log_words(e, 0xd1, a);
        ret(8)
    });
    e.register(0x006d_c590, logged::<0xd2>);
    e.register(0x0040_1020, |e, a| {
        log_words(e, 0xd3, a);
        ret(e.mem.alloc(0x10))
    });
    e.register(0x00aa_42e0, |e, a| {
        log_words(e, 0xd4, a);
        ret(e.mem.alloc(0x10))
    });
    e.register(0x006b_3eb0, logged::<0xd5>);
    e.register(0x006b_3f40, logged::<0xd6>);
    e.register(0x0084_54f0, logged::<0xd7>);
    e.register(0x008c_1c00, logged::<0xd8>);
    e.register(0x008c_1cb0, logged::<0xd9>);
    e.register(0x0040_1030, logged::<0xda>);
    e.register(0x00aa_54a0, |e, a| {
        log_words(e, 0xdb, a);
        ret(e.mem.alloc(0x40))
    });
}

#[test]
fn process_lists_p3_scrap_arrays() {
    Diff::new(entry!(0x0097_8bc0, process_lists::fn_00978bc0(Ptr) -> u32))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8]), Input::Of(&[0, 1, 4, 5])])
        .setup(|e, case| {
            array_callees(e);
            let size = case.word(1) % 5;
            let capacity = if case.word(1) & 1 == 0 {
                size
            } else {
                size + 1
            };
            let array = array_object(e, size, capacity);
            let buffer = e.mem.alloc(0x40);
            answer(e, array, 4, buffer);
            vec![array]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_89e0, process_lists::bs_scrap_array_animation_constructor(Ptr) -> Ptr))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8])])
        .setup(|e, _| {
            array_callees(e);
            vec![object(e, 0x20)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_8a60, process_lists::fn_00978a60(Ptr)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8])])
        .setup(|e, _| {
            array_callees(e);
            vec![object(e, 0x20)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_8a80, process_lists::fn_00978a80(Ptr)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8])])
        .setup(|e, _| {
            array_callees(e);
            vec![object(e, 0x20)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_8ae0, process_lists::fn_00978ae0(Ptr) -> Ptr))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8])])
        .setup(|e, _| {
            array_callees(e);
            vec![object(e, 0x20)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_8b60, process_lists::fn_00978b60(Ptr)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8])])
        .setup(|e, _| {
            array_callees(e);
            vec![object(e, 0x20)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_8c50, process_lists::fn_00978c50(Ptr) -> Ptr))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8])])
        .setup(|e, _| {
            array_callees(e);
            vec![object(e, 0x20)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_8cd0, process_lists::fn_00978cd0(Ptr)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8])])
        .setup(|e, _| {
            array_callees(e);
            vec![object(e, 0x20)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_8cf0, process_lists::fn_00978cf0(Ptr)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8])])
        .setup(|e, _| {
            array_callees(e);
            vec![object(e, 0x20)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_8d50, process_lists::bs_scrap_array_effect_task_data_allocate(Ptr, u32) -> u32))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8]), Input::Of(&[0, 1, 3, 5])])
        .setup(|e, case| {
            array_callees(e);
            e.map(0x010a_2000, 0x1000);
            e.mem.set_u32(0x010a_2720, 0x10);
            let array = object(e, 0x20);
            let heap = e.mem.alloc(0x10);
            e.mem.set_u32(array + 0x10, heap);
            vec![array, case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_8d80, process_lists::bs_simple_array_animation_scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8]), Input::Flag])
        .setup(|e, case| {
            array_callees(e);
            vec![object(e, 0x20), case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_8db0, process_lists::bs_scrap_array_animation_scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8]), Input::Flag])
        .setup(|e, case| {
            array_callees(e);
            vec![object(e, 0x20), case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_8de0, process_lists::bs_scrap_array_actor_scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8]), Input::Flag])
        .setup(|e, case| {
            array_callees(e);
            vec![object(e, 0x20), case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_8e10, process_lists::bs_simple_array_effect_task_data_scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8]), Input::Flag])
        .setup(|e, case| {
            array_callees(e);
            vec![object(e, 0x20), case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_8e40, process_lists::bs_scrap_array_effect_task_data_scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8]), Input::Flag])
        .setup(|e, case| {
            array_callees(e);
            vec![object(e, 0x20), case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_8e70, process_lists::fn_00978e70(Ptr) -> Ptr))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8])])
        .setup(|e, _| {
            array_callees(e);
            vec![object(e, 0x20)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_8ea0, process_lists::fn_00978ea0(Ptr) -> Ptr))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8])])
        .setup(|e, _| {
            array_callees(e);
            vec![object(e, 0x20)]
        })
        .run()
        .assert_same();
}

/// The stand-ins the muzzle flash list functions reach: the flash's reference (+0x1c), key A
/// (+0x14) and key B (+0x18), the description's two key words, the list's remove, the flash's
/// construct, start and delete and `operator new`.
fn muzzle_flash_callees(e: &mut Engine) {
    e.map(LOG, 0x4000);
    e.register(0x0044_1110, |e, a| {
        log_words(e, 0xe0, a);
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 0x1c) })
    });
    e.register(0x0082_5c00, |e, a| {
        log_words(e, 0xe1, a);
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 0x14) })
    });
    e.register(0x0041_81e0, |e, a| {
        log_words(e, 0xe2, a);
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 0x10) })
    });
    e.register(0x0047_6c90, |e, a| {
        log_words(e, 0xe3, a);
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 0x20) })
    });
    e.register(0x0090_5330, |e, a| {
        log_words(e, 0xe4, a);
        let value = e.mem.u32(a[1]);
        remove_value_from_list(e, a[0], value);
        ret(0)
    });
    e.register(0x0040_1000, |e, a| {
        log_words(e, 0xe5, a);
        let memory = e.mem.alloc(a[0].max(4));
        // The fired flash's enable timer stays positive: `009bb690` returns at once.
        e.mem.set_u32(memory + 4, 0x3f80_0000);
        ret(memory)
    });
    e.register(0x009b_acb0, |e, a| {
        log_words(e, 0xe6, a);
        ret(a[0])
    });
    e.register(0x0056_4db0, logged::<0xe7>);
    e.register(0x005a_e3d0, |e, a| {
        log_words(e, 0xe8, a);
        let item = e.mem.u32(a[1]);
        append(e, a[0], item);
        ret(0)
    });
    e.register(0x008d_9f70, logged::<0xea>);
    // The flash fired (`009bb690`, native now): its zero double and its early return.
    e.map(0x0101_2000, 0x1000);
    e.mem.set_u64(0x0101_2060, 0.0f64.to_bits());
}

#[test]
fn process_lists_p3_muzzle_flash_list() {
    // 00978660: a flash of the wanted reference is removed and deleted.
    Diff::new(entry!(0x0097_8660, process_lists::fn_00978660(Ptr, u32)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            muzzle_flash_callees(e);
            let lists = e.mem.alloc(0x200);
            let mut flashes = Vec::new();
            for i in 0..3 {
                let flash = object(e, 0x40);
                e.mem.set_u32(flash + 0x1c, i % 2);
                flashes.push(flash);
            }
            for flash in &flashes {
                append(e, lists + 0x68, *flash);
            }
            let reference = if case.word(1) == 2 {
                7
            } else {
                e.mem.u32(flashes[case.word(1) as usize] + 0x1c)
            };
            vec![lists, reference]
        })
        .run()
        .assert_same();
    // 00978740: a matching flash is found and started, or a new one is made.
    Diff::new(entry!(
        0x0097_8740,
        process_lists::fn_00978740(Ptr, u32, u32)
    ))
    .common()
    .inputs(&[
        Input::Of(&SEEDS[..8]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        muzzle_flash_callees(e);
        let lists = e.mem.alloc(0x200);
        let description = object(e, 0x40);
        e.mem.set_u32(description + 0x10, case.word(1));
        e.mem.set_u32(description + 0x20, case.word(2));
        let flash = object(e, 0x40);
        e.mem.set_u32(flash + 4, 0x3f80_0000);
        e.mem.set_u32(flash + 0x14, case.word(1));
        e.mem.set_u32(flash + 0x18, case.word(2));
        let reference = if case.word(0) & 1 == 0 { 0 } else { 5 };
        e.mem.set_u32(flash + 0x1c, reference);
        append(e, lists + 0x68, flash);
        vec![lists, description, reference]
    })
    .run()
    .assert_same();
}

#[test]
fn process_lists_p3_list_count_and_getters() {
    // 00978990: counts the nodes whose item's first word is not zero.
    Diff::new(entry!(0x0097_8990, process_lists::fn_00978990(Ptr) -> u32))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8])])
        .setup(|e, case| {
            let list = e.mem.alloc(8);
            for i in 0..4 {
                let item = e.mem.alloc(4);
                e.mem.set_u32(
                    item,
                    if (case.word(0) >> i) & 1 == 0 {
                        0
                    } else {
                        i + 1
                    },
                );
                append(e, list, item);
            }
            vec![list]
        })
        .run()
        .assert_same();
    // 00977c70 and 00977c90: the float at +0x43c and the store at +0x440.
    Diff::new(entry!(0x0097_7c70, process_lists::fn_00977c70(Ptr) -> f32))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8])])
        .setup(|e, case| {
            let process = object(e, 0x500);
            e.mem.set_u32(
                process + 0x43c,
                FLOATS[(case.word(0) as usize) % FLOATS.len()],
            );
            vec![process]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_7c90, process_lists::fn_00977c90(Ptr, f32)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8]), Input::F32])
        .setup(|e, case| {
            let process = object(e, 0x500);
            vec![process, case.f32(1).to_bits()]
        })
        .run()
        .assert_same();
    // 00977770: nothing, with its two stack words.
    Diff::new(entry!(
        0x0097_7770,
        process_lists::fn_00977770(Ptr, u32, u32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..8]), Input::Word])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        vec![lists, case.word(1), case.word(1) ^ 0xffff]
    })
    .run()
    .assert_same();
}

/// Gives every zone-0 and zone-1 actor of `lists` a process when it has none.
fn give_processes(e: &mut Engine, lists: u32) {
    let elements = e.mem.u32(lists + 8);
    for i in 0..8 {
        let a = e.mem.u32(elements + 4 * i);
        if a != 0 && e.mem.u32(a + 0x68) == 0 {
            let process = object(e, 0x400);
            e.mem.set_u32(a + 0x68, process);
        }
    }
}

#[test]
fn process_lists_p3_actor_loops() {
    // 00977540: every actor of levels 0 and 1, then the player.
    Diff::new(entry!(0x0097_7540, process_lists::fn_00977540(Ptr)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8])])
        .setup(|e, case| {
            let lists = world(e, case.word(0));
            give_processes(e, lists);
            e.register(0x008c_30a0, logged::<0xeb>);
            vec![lists]
        })
        .run()
        .assert_same();
    // 009785d0: slot 0x100 of every level-0 actor's process.
    Diff::new(entry!(0x0097_85d0, process_lists::fn_009785d0(Ptr)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8])])
        .setup(|e, case| {
            let lists = world(e, case.word(0));
            give_processes(e, lists);
            vec![lists]
        })
        .run()
        .assert_same();
    // 00978420: slot 0x268 of every level-0 actor with the quieted time.
    Diff::new(entry!(
        0x0097_8420,
        process_lists::fn_00978420(Ptr, f32, u32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..8]), Input::F32])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        vec![lists, case.f32(1).to_bits(), 0]
    })
    .run()
    .assert_same();
    // 00975ea0: levels 3 and 2, their actors' slots 0x22c and 0x208.
    Diff::new(entry!(0x0097_5ea0, process_lists::fn_00975ea0(Ptr)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8])])
        .setup(|e, case| {
            let lists = world(e, case.word(0));
            e.register(VT_FN + 0x208, slot::<0x208>);
            // Levels 2 and 3 over the level-1 actors.
            for level in [2u32, 3] {
                e.mem.set_u32(lists + 4 + 0x10 + 4 * level, 0);
                e.mem.set_u32(lists + 4 + 0x20 + 4 * level, 8);
            }
            // Half the actors answer slot 0x22c with true.
            let elements = e.mem.u32(lists + 8);
            for i in 0..8 {
                let a = e.mem.u32(elements + 4 * i);
                if a != 0 {
                    answer(e, a, 0x22c, i & 1);
                }
            }
            vec![lists]
        })
        .run()
        .assert_same();
    // 00975f90: every level-0 actor whose slot 0x22c(0) is false.
    Diff::new(entry!(0x0097_5f90, process_lists::fn_00975f90(Ptr)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8])])
        .setup(|e, case| {
            let lists = world(e, case.word(0));
            e.register(0x0048_3710, logged::<0xec>);
            let elements = e.mem.u32(lists + 8);
            for i in 0..6 {
                let a = e.mem.u32(elements + 4 * i);
                if a != 0 {
                    answer(e, a, 0x22c, i & 1);
                }
            }
            vec![lists]
        })
        .run()
        .assert_same();
}

/// A bare `ProcessLists` block (nothing constructed) for the save and load functions.
fn bare_lists(e: &mut Engine) -> u32 {
    e.mem.alloc(0x10400)
}

/// Five crime lists on `lists`, each with `counts[i]` crime objects holding their own words at +8,
/// +0xc and +0x10.
fn crime_lists(e: &mut Engine, lists: u32, counts: &[u32; 5]) -> Vec<u32> {
    let mut crimes = Vec::new();
    for (i, &count) in counts.iter().enumerate() {
        let list = e.mem.alloc(8);
        e.mem.set_u32(lists + 0x44 + 4 * i as u32, list);
        for j in 0..count {
            let crime = object(e, 0x40);
            e.mem.set_u32(crime + 8, i as u32);
            e.mem.set_u32(crime + 0xc, j);
            e.mem.set_u32(crime + 0x10, (i as u32) ^ j);
            append(e, list, crime);
            crimes.push(crime);
        }
    }
    crimes
}

/// The address the save stream's position stand-in answers.
const STREAM_BUFFER: u32 = 0x0300_1000;

/// Answers the saved effects' slots 0xa0 (saved or not), 0xa4 (its size) and 0xac (its data).
fn seed_effect_save(e: &mut Engine, lists: u32) {
    e.register(VT_FN + 0xa0, slot::<0xa0>);
    e.register(VT_FN + 0xa4, slot::<0xa4>);
    e.register(VT_FN + 0xac, slot::<0xac>);
    let mut index = 0u32;
    each_effect(e, lists, |e, effect| {
        answer(e, effect, 0xa0, index & 1);
        answer(e, effect, 0xa4, index % 5);
        index = index.wrapping_add(1);
    });
}

/// The stand-ins the crime save and load reach.
fn save_callees(e: &mut Engine) {
    e.map(LOG, 0x4000);
    e.map(0x011d_e000, 0x1000);
    e.mem.set_u32(0x011d_e45c, STREAM_BUFFER);
    e.register(VT_FN, slot::<0>);
    e.map(STREAM_BUFFER, 0x1000);
    e.register(0x0085_79b0, |e, a| {
        log_words(e, 0xf0, a);
        ret(0)
    });
    e.register(0x0082_5c00, |e, a| {
        log_words(e, 0xf1, a);
        ret(STREAM_BUFFER)
    });
    e.register(0x009e_bca0, logged::<0xf2>);
    e.register(0x009e_bb80, |e, a| {
        log_words(e, 0xf3, a);
        ret(4)
    });
    e.register(0x0086_5e50, logged::<0xf4>);
    e.register(0x0086_5f20, |e, a| {
        log_words(e, 0xf5, a);
        ret(STREAM_BUFFER + 0x100)
    });
    e.register(0x0086_5ff0, logged::<0xf6>);
    e.register(0x0086_4980, logged::<0xf7>);
    e.register(0x0086_4a60, |e, a| {
        log_words(e, 0xf8, a);
        ret(2)
    });
    e.register(0x009e_bfe0, logged::<0xf9>);
    e.register(0x009e_c1a0, logged::<0xfa>);
    e.register(0x009e_b420, |e, a| {
        log_words(e, 0xfb, a);
        ret(a[0])
    });
    e.register(0x009e_c400, logged::<0xfc>);
    e.register(0x008f_25e0, logged::<0xfd>);
    e.register(0x0063_f7b0, |e, a| {
        log_words(e, 0xfe, a);
        let next = e.mem.u32(a[0] + 4);
        if next != 0 {
            e.mem.set_u32(a[0], e.mem.u32(next));
            e.mem.set_u32(a[0] + 4, e.mem.u32(next + 4));
        } else {
            e.mem.set_u32(a[0], 0);
        }
        ret(0)
    });
    e.register(0x0047_02f0, logged::<0xff>);
}

#[test]
fn process_lists_p3_crime_save_and_load() {
    // 00975450: the save size of the crime lists.
    Diff::new(entry!(0x0097_5450, process_lists::fn_00975450(Ptr) -> u16))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8])])
        .setup(|e, case| {
            save_callees(e);
            let lists = bare_lists(e);
            let counts = [
                case.word(0) % 3,
                (case.word(0) >> 2) % 3,
                (case.word(0) >> 4) % 3,
                0,
                (case.word(0) >> 6) % 3,
            ];
            crime_lists(e, lists, &counts);
            vec![lists]
        })
        .run()
        .assert_same();
    // 009754f0: the stream save of the crime lists.
    Diff::new(entry!(
        0x0097_54f0,
        process_lists::processlists_save_game(Ptr)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..8])])
    .setup(|e, case| {
        save_callees(e);
        let lists = bare_lists(e);
        let counts = [1, 2, 0, 1, 3];
        crime_lists(e, lists, &counts);
        vec![lists]
    })
    .local_at(0x0085_79b0, 1, 2)
    .run()
    .assert_same();
    // 009755b0: the size of the saved temporary effects.
    Diff::new(entry!(0x0097_55b0, process_lists::fn_009755b0(Ptr) -> u32))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8])])
        .setup(|e, case| {
            let lists = effect_world(e, case.word(0));
            seed_effect_save(e, lists);
            vec![lists]
        })
        .run()
        .assert_same();
    // 009756c0: the stream save of the temporary effects.
    Diff::new(entry!(
        0x0097_56c0,
        process_lists::processlists_save_temp_effects_list(Ptr)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..8])])
    .setup(|e, case| {
        let lists = effect_world(e, case.word(0));
        seed_effect_save(e, lists);
        save_callees(e);
        vec![lists]
    })
    .local_at(0x0085_79b0, 1, 1)
    .run()
    .assert_same();
    // 00975840: the buffer save.
    Diff::new(entry!(
        0x0097_5840,
        process_lists::processlists_save_game_ov2(Ptr, u32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..8])])
    .setup(|e, case| {
        save_callees(e);
        let lists = bare_lists(e);
        crime_lists(e, lists, &[1, 0, 2, 1, 0]);
        vec![lists, object(e, 0x40)]
    })
    .run()
    .assert_same();
    // 00975930: the buffer load.
    Diff::new(entry!(
        0x0097_5930,
        process_lists::processlists_load_game(Ptr, u32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..8]), Input::Of(&[0, 0x12, 0x20])])
    .setup(|e, case| {
        save_callees(e);
        let lists = bare_lists(e);
        crime_lists(e, lists, &[1, 0, 2, 0, 0]);
        let buffer = object(e, 0x40);
        answer(e, buffer, 0, case.word(1));
        vec![lists, buffer]
    })
    .run()
    .assert_same();
    // 00975af0: the load's second pass.
    Diff::new(entry!(0x0097_5af0, process_lists::fn_00975af0(Ptr, u32)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8])])
        .setup(|e, case| {
            let lists = world(e, case.word(0));
            save_callees(e);
            crime_lists(e, lists, &[1, 0, 2, 1, 0]);
            e.set_global(0x011e_0e80, lists);
            vec![lists, object(e, 0x40)]
        })
        .translation_calls_plainly(&[0x0096_e310])
        .ignore_calls(&[0x0071_7e50])
        .run()
        .assert_same();
    // 00975b60: the crime state cleared.
    Diff::new(entry!(0x0097_5b60, process_lists::fn_00975b60(Ptr, u32)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8])])
        .setup(|e, case| {
            let lists = world(e, case.word(0));
            save_callees(e);
            crime_lists(e, lists, &[1, 0, 2, 1, 0]);
            vec![lists, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn process_lists_p3_dialog_projectiles_and_crimes() {
    // 00974fc0: the actors in dialogue whose partner is not the player.
    Diff::new(entry!(
        0x0097_4fc0,
        process_lists::processlists_stop_all_actors_in_dialog(Ptr)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..8])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        e.register(VT_FN + 0x2c8, slot::<0x2c8>);
        e.register(VT_FN + 0x288, slot::<0x288>);
        e.register(0x0093_36c0, |e, a| {
            log_words(e, 0xed, a);
            ret(u32::from(a[0] != 0 && e.mem.u32(a[0]) & 1 == 0))
        });
        let player = e.mem.u32(PLAYER);
        let elements = e.mem.u32(lists + 8);
        for i in 0..6 {
            let a = e.mem.u32(elements + 4 * i);
            if a != 0 {
                answer(e, a, 0x2c8, if i & 1 == 0 { player } else { a });
            }
        }
        vec![lists]
    })
    .run()
    .assert_same();
    // 00975080: the projectile post-process list walked and pruned.
    Diff::new(entry!(0x0097_5080, process_lists::fn_00975080(Ptr)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8])])
        .setup(|e, case| {
            let lists = world(e, case.word(0));
            e.register(0x0090_5330, |e, a| {
                log_words(e, 0xe4, a);
                let value = e.mem.u32(a[1]);
                remove_value_from_list(e, a[0], value);
                ret(0)
            });
            e.register(0x00ec_43fb, |e, a| {
                log_words(e, 0xee, a);
                ret(if a[0] != 0 && e.mem.u32(a[0] + 0x80) == a[3] {
                    a[0]
                } else {
                    0
                })
            });
            e.register(0x009b_ec50, |e, a| {
                log_words(e, 0xef, a);
                ret(u32::from(a[0] != 0 && e.mem.u32(a[0]) & 1 == 0))
            });
            for i in 0..3 {
                let item = object(e, 0x90);
                e.mem.set_u32(item, i);
                e.mem.set_u32(
                    item + 0x80,
                    if i & 1 == 0 { 0x0118_9dbc } else { 0x011a_0e88 },
                );
                append(e, lists + 0x70, item);
            }
            vec![lists]
        })
        .run()
        .assert_same();
    // 00975160: projectiles killed at levels 0 and 1.
    Diff::new(entry!(
        0x0097_5160,
        process_lists::processlists_kill_all_projectiles(Ptr)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..8])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        e.register(VT_FN + 0xc4, slot::<0xc4>);
        e.register(0x00ec_43fb, |e, a| {
            log_words(e, 0xee, a);
            ret(if a[0] != 0 && e.mem.u32(a[0] + 0x80) == a[3] {
                a[0]
            } else {
                0
            })
        });
        e.register(0x0041_81e0, |e, a| {
            log_words(e, 0xf0, a);
            ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 0x84) })
        });
        e.register(0x005d_e080, |e, a| {
            log_words(e, 0xf1, a);
            ret(u32::from(a[0] != 0 && e.mem.u32(a[0]) & 1 == 0))
        });
        e.register(0x009b_c8f0, logged::<0xf2>);
        e.register(0x004f_d420, |e, a| {
            log_words(e, 0xf3, a);
            ret(u32::from(a[0] != 0 && e.mem.u32(a[0]) & 2 == 0))
        });
        let elements = e.mem.u32(lists + 8);
        for i in 0..8 {
            let a = e.mem.u32(elements + 4 * i);
            if a != 0 {
                e.mem.set_u32(
                    a + 0x80,
                    match i % 3 {
                        0 => 0x011a_0e88,
                        1 => 0x011a_28e0,
                        _ => 0x0118_9dbc,
                    },
                );
                e.mem.set_u32(a + 0x84, if i & 1 == 0 { a } else { 0 });
            }
        }
        vec![lists]
    })
    .run()
    .assert_same();
    // 00975300: the test KillAllProjectiles applies to a projectile's object.
    Diff::new(entry!(0x0097_5300, process_lists::fn_00975300(u32) -> bool))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.map(LOG, 0x4000);
            e.register(0x004f_d420, |e, a| {
                log_words(e, 0xf3, a);
                ret(u32::from(a[0] != 0 && e.mem.u32(a[0]) & 2 == 0))
            });
            let object = object(e, 0x20);
            vec![if case.word(0) == 0 { 0 } else { object }]
        })
        .run()
        .assert_same();
    // 00975320: a reference removed from the crime lists, or reported to their entries.
    Diff::new(entry!(0x0097_5320, process_lists::fn_00975320(Ptr, u32)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let lists = world(e, case.word(0));
            save_callees(e);
            e.register(0x009e_ba00, logged::<0x10a>);
            let reference = object(e, 0x100);
            let crimes = crime_lists(e, lists, &[1, 2, 0, 1, 1]);
            match case.word(1) {
                0 => e.mem.set_u32(crimes[1] + 8, reference),
                1 => e.mem.set_u32(crimes[0] + 0xc, reference),
                _ => {}
            }
            vec![lists, reference]
        })
        .run()
        .assert_same();
}

#[test]
fn process_lists_p3_resting_and_flush() {
    // 00975d10: the 3D update after resting.
    Diff::new(entry!(
        0x0097_5d10,
        process_lists::processlists_update_3d_after_resting(Ptr)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..8]), Input::Flag, Input::Flag])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        p2_callees(e);
        e.map(0x011c_3000, 0x1000);
        e.register(VT_FN + 0x1cc, slot::<0x1cc>);
        e.register(0x0055_b980, |e, a| {
            log_words(e, 0x100, a);
            ret(8)
        });
        e.register(0x008d_6f30, |e, a| {
            log_words(e, 0x101, a);
            ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 0x40) })
        });
        e.register(0x0045_11e0, |e, a| {
            log_words(e, 0x102, a);
            ret(u32::from(a[1] != 0 && e.mem.u32(a[1]) & 1 == a[2] & 1))
        });
        e.register(0x0044_5750, |e, a| {
            log_words(e, 0x103, a);
            ret(u32::from(a[1] & 1 == 0))
        });
        e.register(0x0054_8230, |e, a| {
            log_words(e, 0x104, a);
            let vt = e.mem.u32(a[1]);
            e.mem.set_u32(vt + VT_SLOTS + 0x1d0, 0x0bad_0000);
            ret(0)
        });
        e.register(0x0045_9870, logged::<0x105>);
        e.register(0x0045_0b60, logged::<0x107>);
        let tes = object(e, 0x100);
        e.mem.set_u32(0x011d_ea10, tes);
        e.register(0x0055_ac00, |e, a| {
            log_words(e, 0x106, a);
            ret(0)
        });
        e.mem.set_u8(0x011d_8909, case.word(1) as u8);
        let elements = e.mem.u32(lists + 8);
        for i in 0..8 {
            let a = e.mem.u32(elements + 4 * i);
            if a != 0 {
                answer(e, a, 0x22c, 1);
                let cell = e.mem.u32(a + 0x40);
                if cell != 0 {
                    e.mem.set_u32(cell, case.word(2) & 1);
                }
            }
        }
        vec![lists]
    })
    .translation_calls_plainly(&[0x0097_2d30])
    .run()
    .assert_same();
    // 00976030: the non-persistent actors flushed, in each mode.
    Diff::new(entry!(
        0x0097_6030,
        process_lists::processlists_flush_non_persistent_actors(Ptr, u32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..8]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        p2_callees(e);
        e.map(0x0102_e000, 0x1000);
        e.mem
            .set_u64(0x0102_ed48, f64::from(case.word(1) + 1).to_bits());
        // An actor is dropped once (its destructor stand-in marks it) and skipped after.
        e.register(0x0056_5450, |e, a| {
            log_words(e, 0x107, a);
            ret(u32::from(e.mem.u8(a[0] + 0xe00) != 0))
        });
        e.register(VT_FN + 0x10, |e, a| {
            log_words(e, 0x10b, a);
            e.mem.set_u8(a[0] + 0xe00, 1);
            ret(0)
        });
        e.register(0x0057_15d0, |e, a| {
            log_words(e, 0x108, a);
            ret(if a[0] == 0 { 0 } else { a[0] & 0xffff })
        });
        e.register(0x0040_4dc0, |e, a| {
            log_words(e, 0x109, a);
            ret(u32::from(a[0] == a[1]))
        });
        vec![lists, case.word(1)]
    })
    .run()
    .assert_same();
    // 009764a0: an actor near the player in combat, or that would attack.
    Diff::new(entry!(0x0097_64a0, process_lists::fn_009764a0(Ptr, u8) -> bool))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8]), Input::Flag])
        .setup(|e, case| {
            let lists = world(e, case.word(0));
            p2_callees(e);
            e.register(VT_FN + 0x344, slot::<0x344>);
            e.register(VT_FN + 0x52c, slot::<0x52c>);
            e.mem.set_u32(0x011d_0bb8, 0x459c_4000);
            e.mem.set_u32(0x011d_04b8, 0x42c8_0000);
            let player = e.mem.u32(PLAYER);
            let elements = e.mem.u32(lists + 8);
            for i in 0..6 {
                let a = e.mem.u32(elements + 4 * i);
                if a != 0 {
                    answer(e, a, 0x22c, i & 1);
                    let process = e.mem.u32(a + 0x68);
                    if process != 0 {
                        answer(e, process, 0x52c, if i % 3 == 0 { a } else { 0 });
                    }
                }
            }
            let _ = player;
            vec![lists, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn process_lists_p3_effect_task_and_shutdown() {
    // 009746c0: the temporary effect update, delegated or done with the task manager.
    Diff::new(entry!(0x0097_46c0, process_lists::fn_009746c0(Ptr, f32)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8]), Input::Flag, Input::F32])
        .setup(|e, case| {
            let lists = effect_world(e, case.word(0));
            array_callees(e);
            no_nulls(e, lists);
            // The scrap arrays' vtables: their slot 4 (the allocator) is the stand-in.
            e.map(0x0108_c000, 0x1000);
            for vtable in [0x0108_c264u32, 0x0108_c278] {
                let buffer = e.mem.alloc(0x100);
                e.mem.set_u32(vtable + 4, VT_FN + 4);
                e.mem.set_u32(vtable + 0x800 + 4, buffer);
            }
            e.mem.set_u8(TASKLET_BYTE, case.word(1) as u8);
            e.register(0x006a_1440, |e, a| {
                log_words(e, 0x110, a);
                let buffer = e.mem.u32(a[0] + 4);
                ret(buffer + 12 * a[1])
            });
            e.register(0x006a_7af0, |e, a| {
                log_words(e, 0x111, a);
                let buffer = e.mem.u32(a[0] + 4);
                ret(buffer + 12 * a[1])
            });
            vec![lists, case.f32(2).to_bits()]
        })
        .translation_calls_plainly(&[0x0097_4420])
        .local_at(0x0097_8c50, 0, 0x14)
        .local_at(0x0097_8bc0, 0, 0x14)
        .local_at(0x006a_1440, 0, 0x14)
        .local_at(0x0044_ddc0, 0, 0x14)
        .local_at(0x0087_cf10, 0, 0x20)
        .local_at(0x00c4_4c90, 1, 0x20)
        .local_at(0x006a_7af0, 0, 0x14)
        .local_at(0x0097_8cf0, 0, 0x14)
        .run()
        .assert_same();
    // 00974960: a record's effect updated, expired or not.
    Diff::new(entry!(0x0097_4960, process_lists::fn_00974960(u32, u32)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let lists = world(e, case.word(0));
            p2_callees(e);
            let array = e.mem.alloc(0x20);
            let buffer = e.mem.alloc(0x60);
            e.mem.set_u32(array + 4, buffer);
            for i in 0..3 {
                let record = buffer + 12 * i;
                let effect = object(e, 0x100);
                answer(e, effect, 0x94, (i + case.word(1)) & 1);
                e.mem.set_u32(record, effect);
                e.mem.set_u32(record + 4, FLOATS[i as usize % FLOATS.len()]);
                e.mem.set_u8(record + 9, 0);
            }
            e.register(0x006a_7af0, |e, a| {
                log_words(e, 0x111, a);
                let buffer = e.mem.u32(a[0] + 4);
                ret(buffer + 12 * a[1])
            });
            let _ = lists;
            vec![array, case.word(1) % 3]
        })
        .run()
        .assert_same();
    // 00975cf0: the effect systems' reset.
    Diff::new(entry!(0x0097_5cf0, process_lists::fn_00975cf0()))
        .common()
        .inputs(&[Input::Of(&SEEDS[..4])])
        .setup(|e, _| {
            e.map(LOG, 0x4000);
            e.map(0x011d_6000, 0x1000);
            e.register(0x004e_e920, logged::<0x112>);
            vec![]
        })
        .run()
        .assert_same();
    // 00975c50: the temporary effects shut down.
    Diff::new(entry!(0x0097_5c50, process_lists::fn_00975c50(Ptr, u32)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8]), Input::Word])
        .setup(|e, case| {
            let lists = effect_world(e, case.word(0));
            e.map(0x011d_6000, 0x1000);
            e.register(0x004e_e920, logged::<0x112>);
            e.register(0x004e_e7d0, logged::<0x113>);
            e.register(0x0049_fef0, logged::<0x114>);
            e.register(0x004a_42a0, logged::<0x115>);
            vec![lists, case.word(1)]
        })
        .run()
        .assert_same();
}

/// Registers a vtable stand-in for each slot: the object's answer at `VT_SLOTS + slot`.
macro_rules! p3_slots {
    ($e:ident, $($s:literal)*) => { $( $e.register(VT_FN + $s, slot::<$s>); )* };
}

#[test]
fn process_lists_p3_radiation() {
    Diff::new(entry!(0x0097_77a0, process_lists::fn_009777a0(Ptr)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let lists = world(e, case.word(0));
            p2_callees(e);
            p3_slots!(e, 0x258 0x768 0x1f4);
            e.register(0x009c_1a50, |e, a| {
                log_words(e, 0x12a, a);
                ret(e.mem.alloc(0x10))
            });
            e.register(0x004b_9ba0, |e, a| {
                log_words(e, 0x12b, a);
                ret(e.mem.u32(a[0]))
            });
            e.register(0x006b_7f20, |e, a| {
                log_words(e, 0x12c, a);
                let current = e.mem.u32(a[1]);
                e.mem.set_u32(a[3], current);
                e.mem.set_u32(a[1], e.mem.u32(current + 4));
                ret(0)
            });
            e.register(0x0042_2320, |e, a| {
                log_words(e, 0x12d, a);
                Ret {
                    st0: f64::from(e.mem.f32(a[0] + 0x10)),
                    ..Ret::default()
                }
            });
            e.register(0x0042_2450, |e, a| {
                log_words(e, 0x12e, a);
                Ret {
                    st0: f64::from(e.mem.f32(a[0] + 0x14)),
                    ..Ret::default()
                }
            });
            e.register(0x0064_8e50, |e, a| {
                log_words(e, 0x12f, a);
                Ret {
                    st0: f64::from(a[0] as f32 + a[1] as f32 - a[2] as f32),
                    ..Ret::default()
                }
            });
            e.register(0x008c_4330, |e, a| {
                log_words(e, 0x130, a);
                Ret {
                    st0: f64::from(if a[0] == 0 {
                        1.0
                    } else {
                        f32::from_bits(e.mem.u32(a[0] + 0xf4))
                    }),
                    ..Ret::default()
                }
            });
            e.register(0x0090_4430, |e, a| {
                log_words(e, 0x131, a);
                Ret {
                    st0: f64::from(if a[0] == 0 {
                        0.0
                    } else {
                        f32::from_bits(e.mem.u32(a[0] + 0x434))
                    }),
                    ..Ret::default()
                }
            });
            e.register(0x008b_cc80, |e, a| {
                log_words(e, 0x132, a);
                ret(u32::from(a[0] & 1 == 0))
            });
            e.register(0x008b_3bb0, |e, a| {
                log_words(e, 0x133, a);
                ret(u32::from(a[0] & 1 == 0))
            });
            e.register(0x008b_39f0, logged::<0x134>);
            e.register(0x0089_82c0, logged::<0x135>);
            e.register(0x0090_42a0, logged::<0x136>);
            e.mem.set_u32(0x011d_0db4, 0x3f00_0000);
            e.mem.set_u32(0x011c_d878, 0x3e80_0000);
            e.map(0x011c_9000, 0x1000);
            e.mem.set_u8(0x011f_12d8, case.word(1) as u8);
            // Two references in a chain, both with extra data.
            let head = object(e, 0x40);
            let second = object(e, 0x40);
            e.mem.set_u32(head + 4, second);
            e.mem.set_u32(second + 4, 0);
            let iterator = e.mem.alloc(0x10);
            e.mem.set_u32(iterator, head);
            // The sources' extra data: a radius and an inner radius.
            for reference in [head, second] {
                let extra = object(e, 0x40);
                e.mem.set_u32(extra + 0x10, 0x4120_0000);
                e.mem.set_u32(extra + 0x14, 0x4000_0000);
                e.mem.set_u32(reference + 0x44, extra);
            }
            e.mem.set_u32(0x011c_95c8, head);
            let elements = e.mem.u32(lists + 8);
            for i in 0..6 {
                let a = e.mem.u32(elements + 4 * i);
                if a != 0 {
                    let process = e.mem.u32(a + 0x68);
                    e.mem.set_u32(a + 0xf4, 0x3f80_0000);
                    if process != 0 {
                        e.mem
                            .set_u32(process + 0x43c, FLOATS[(i as usize) % FLOATS.len()]);
                        e.mem
                            .set_u32(process + 0x434, FLOATS[(i as usize + 1) % FLOATS.len()]);
                    }
                }
            }
            vec![lists]
        })
        .local_at(0x006b_7f20, 1, 4)
        .local_at(0x006b_7f20, 2, 4)
        .local_at(0x006b_7f20, 3, 4)
        .run()
        .assert_same();
}

#[test]
fn process_lists_p3_greeting() {
    Diff::new(entry!(
        0x0097_7cb0,
        process_lists::fn_00977cb0(Ptr, u32, u32, u8)
    ))
    .common()
    .inputs(&[
        Input::Of(&SEEDS[..8]),
        Input::Of(&[0, 1, 3, 5, 7, 8, 9, 10, 11, 12]),
        Input::Flag,
    ])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        p2_callees(e);
        give_processes(e, lists);
        p3_slots!(e, 0x214 0x30c 0x42c);
        e.register(0x0088_4480, |e, a| {
            log_words(e, 0x138, a);
            ret(u32::from(a[0] & 1 == 0))
        });
        e.register(0x008a_67f0, |e, a| {
            log_words(e, 0x139, a);
            ret(u32::from(a[0] & 1 == 0))
        });
        e.register(0x0061_a2d0, |e, a| {
            log_words(e, 0x13a, a);
            ret(a[1])
        });
        e.register(0x008b_c3d0, logged::<0x13b>);
        e.register(0x0057_85e0, |e, a| {
            log_words(e, 0x13d, a);
            ret(u32::from(a[0] == a[1]))
        });
        e.register(0x008a_78f0, logged::<0x30>);
        e.register(0x0049_3bb0, logged::<0x96>);
        e.register(0x008a_0d10, |e, a| {
            log_words(e, 0x13e, a);
            e.mem.set_u8(a[3], (a[0] & 1) as u8);
            ret(if a[0] & 1 == 0 { 3 } else { 0 })
        });
        // The greeting timers: the action one due, the knock object one spent.
        e.mem.set_f32(lists + 0x154, 0.0);
        e.mem.set_f32(lists + 0x158, 0.0);
        e.mem.set_u32(0x011d_000c + 4, 0x3f80_0000);
        e.mem.set_u32(0x011d_0174 + 4, 0x4000_0000);
        // Three actors close to the player.
        e.mem.set_u32(lists + 0x150, 3);
        let player = e.mem.u32(PLAYER);
        let elements = e.mem.u32(lists + 8);
        for i in 0..3 {
            let a = e.mem.u32(elements + 4 * i);
            e.mem.set_u32(lists + 0x88 + 4 * i, a);
            if a != 0 {
                answer(e, a, 0x214, i & 1);
                e.mem.set_u8(a + 0x18d, (i & 1) as u8);
            }
        }
        let first = e.mem.u32(elements);
        e.mem.set_u8(first + 0x18d, 1);
        answer(e, player, 0x42c, first);
        vec![lists, case.word(1), 0x1234, case.word(2)]
    })
    .local_at(0x008a_0d10, 3, 4)
    .run()
    .assert_same();
}

#[test]
fn process_lists_p3_frame_update() {
    // 009781a0: the greeting timer lowered by the exe's 0.5 double.
    Diff::new(entry!(0x0097_81a0, process_lists::fn_009781a0(Ptr)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..8])])
        .setup(|e, case| {
            e.map(LOG, 0x4000);
            e.map(0x0101_1000, 0x1000);
            e.mem.set_u64(0x0101_1598, 0.5f64.to_bits());
            let process = object(e, 0x200);
            e.mem.set_u32(
                process + 0x154,
                FLOATS[(case.word(0) as usize) % FLOATS.len()],
            );
            vec![process]
        })
        .run()
        .assert_same();
}
