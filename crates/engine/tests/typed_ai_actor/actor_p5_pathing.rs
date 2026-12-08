//! The differential test of the actor's thunks to its `ActorMover` (`008b30f0` to `008b3d50`,
//! `engine_typed::ai::actor_pathing`) against their translations: the mover's creation and
//! destruction, the goals, requests and move modes, the stops, look-at and path state calls, and
//! the mover's flag bytes and the vector.
//!
//! One world of a seed: an actor (its process, mover, and a vtable of stand-in slots), the
//! process (a stand-in for its slot 0x254), the mover (a block with its flag bytes and a vtable of
//! stand-in slots), and an output vector. Every callee by address is a stand-in that answers the
//! seed's word; the harness compares the calls and their words. The thunks' callees are
//! `ActorMover`'s members, each a deep tree, so these tests run without the AI family: the
//! movers' members are stand-ins, and the thunks' typed calls to each other go by address.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input, OTHER_THREADS};
use engine_core::typed::leaf;
use engine_typed::ai::actor_pathing;

const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The stand-ins' answers (one word a tag).
const ANSWERS: u32 = 0x0300_0000;
const SEEDS: [u32; 8] = [1, 2, 3, 4, 5, 6, 7, 8];
/// Floats: ordinary, zeros of both signs, a quiet and a signalling NaN.
const FLOATS: [u32; 6] = [
    0x3f80_0000,
    0,
    0x8000_0000,
    0xbf00_0000,
    0x7fc0_0000,
    0x7f80_0001,
];
/// The floats the thunks only move: an ordinary one and a signalling NaN.
const MOVED: [u32; 2] = [0x3f80_0000, 0x7f80_0001];
const LASTS: [u32; 2] = [0, 0x77];
/// The tags of the members that return a `bool`: `009de2b0`, `009de330`, `009de3e0`, `009de110`,
/// `009dcd40`, `009ddb50` and `009dcb30`.
const BOOL_TAGS: [u32; 7] = [23, 24, 25, 27, 33, 34, 35];

fn said<const TAG: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    Ret {
        eax: e.mem.u32(ANSWERS + 4 * TAG),
        ..Ret::default()
    }
}

/// A slot's stand-in: answers the object's word for it.
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = e.mem.u32(a[0]);
    Ret {
        eax: e.mem.u32(vt + VT_SLOTS + SLOT),
        ..Ret::default()
    }
}

struct Rng(u64);

impl Rng {
    fn pick(&mut self, from: &[u32]) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        from[((self.0 >> 16) as usize) % from.len()]
    }
}

fn object(e: &mut Engine, size: u32, r: &mut Rng) -> u32 {
    let vt = e.mem.alloc(2 * VT_SLOTS);
    for at in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + at, VT_FN + at);
        let word = r.pick(&WORDS);
        e.mem.set_u32(vt + VT_SLOTS + at, word);
    }
    let o = e.mem.alloc(size);
    e.mem.set_u32(o, vt);
    o
}

/// Answers whose low byte is set and clear.
const WORDS: [u32; 4] = [0, 1, 0x1234_5678, 0xffff_ff00];

struct World {
    actor: u32,
    mover: u32,
    out: u32,
}

fn world(e: &mut Engine, seed: u32) -> World {
    let mut r = Rng(0x9e37_79b9_7f4a_7c15 ^ u64::from(seed).wrapping_mul(0x2545_f491));
    e.map(ANSWERS, 0x1000);
    e.map(0, 0x1000);
    e.map(0x0101_2000, 0x1000);
    e.mem.set_u64(0x0101_2060, 0);
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x0 0x4 0x8 0xc 0x10 0x14 0x254);
    macro_rules! said_at {
        ($($a:literal => $t:literal),* $(,)?) => { $( e.register($a, said::<$t>); )* };
    }
    said_at!(
        0x0040_1000 => 1, 0x009d_ad00 => 2, 0x005d_43c0 => 3, 0x0041_8520 => 4, 0x0047_d0b0 => 5,
        0x006e_bd10 => 6, 0x009d_c950 => 7, 0x0069_e390 => 8, 0x006d_61e0 => 9, 0x009d_ba30 => 10,
        0x009d_ba50 => 11, 0x009d_bb10 => 12, 0x009d_bb60 => 13, 0x009d_bc30 => 14,
        0x009d_bc90 => 15, 0x0049_3bb0 => 16, 0x008a_d8f0 => 17, 0x008d_6f30 => 18,
        0x0057_5d70 => 19, 0x0040_1170 => 20, 0x0043_6aa0 => 21, 0x0068_38b0 => 22,
        0x009d_e2b0 => 23, 0x009d_e330 => 24, 0x009d_e3e0 => 25, 0x009d_cab0 => 26,
        0x009d_e110 => 27, 0x009d_e460 => 28, 0x009d_d0a0 => 29, 0x009d_d0c0 => 30,
        0x009d_cc80 => 31, 0x0097_f2f0 => 32, 0x009d_cd40 => 33, 0x009d_db50 => 34,
        0x009d_cb30 => 35, 0x009d_e3a0 => 36, 0x009d_e160 => 37, 0x009d_e230 => 38,
        0x0046_0140 => 39,
    );
    for tag in 1..40 {
        let word = if BOOL_TAGS.contains(&tag) {
            r.pick(&[0, 1])
        } else {
            r.pick(&WORDS)
        };
        e.mem.set_u32(ANSWERS + 4 * tag, word);
    }
    let kind = r.pick(&[0x39, 0x41, 5]);
    e.mem.set_u32(ANSWERS + 4 * 20, kind);
    let block = e.mem.alloc(0x90);
    e.mem.set_u32(ANSWERS + 4, r.pick(&[0, block]));
    let source = e.mem.alloc(0x10);
    for at in [0, 4, 8] {
        let word = r.pick(&FLOATS);
        e.mem.set_u32(source + at, word);
    }
    e.mem.set_u32(ANSWERS + 4 * 21, source);
    let actor = object(e, 0x400, &mut r);
    let process = object(e, 0x400, &mut r);
    let mover = object(e, 0x90, &mut r);
    for at in [0x72, 0x73, 0x74] {
        let byte = r.pick(&[0, 1, 0xff]);
        e.mem.set_u8(mover + at, byte as u8);
    }
    e.mem.set_u32(actor + 0x68, process);
    let mover_word = r.pick(&[mover, mover, 0]);
    e.mem.set_u32(actor + 0x190, mover_word);
    let out = e.mem.alloc(0x10);
    World { actor, mover, out }
}

/// The thunks' typed calls, by address here (their translations, or the stand-ins): those to other
/// thunks (the request's build, the stop clear, the wait for a path and the stop on the next
/// update), to the `ActorMover` members and to the actor's byte +0x9b setter (`008ad8f0`).
const BY_ADDRESS: &[u32] = &[
    0x008b_3880,
    0x008b_3b10,
    0x008b_3c10,
    0x008b_3c90,
    0x008a_d8f0,
    0x009d_ad00,
    0x009d_ba30,
    0x009d_ba50,
    0x009d_bb10,
    0x009d_bb60,
    0x009d_bc30,
    0x009d_bc90,
    0x009d_c950,
    0x009d_cab0,
    0x009d_cb30,
    0x009d_cc80,
    0x009d_cd40,
    0x009d_db50,
    0x009d_e110,
    0x009d_e2b0,
    0x009d_e330,
    0x009d_e3e0,
    0x009d_e460,
];

type Words = fn(&World, &Case) -> Vec<u32>;

/// The common part of every Diff here: the world of each seed, the further inputs `extra`, the
/// call's words from `words`, and with `mover_always` the actor's mover never missing.
trait OnWorld {
    fn on_world(self, extra: &[Input], words: Words, mover_always: bool) -> Diff;
}

impl OnWorld for Diff {
    fn on_world(self, extra: &[Input], words: Words, mover_always: bool) -> Diff {
        let mut inputs = vec![Input::Of(&SEEDS)];
        inputs.extend_from_slice(extra);
        self.family(&leaf::LEAVES)
            .goes_by_address(BY_ADDRESS)
            .control_words(&[OTHER_THREADS])
            .inputs(&inputs)
            .max_cases(48)
            .setup(move |e, case| {
                let w = world(e, case.word(0));
                if mover_always {
                    e.mem.set_u32(w.actor + 0x190, w.mover);
                }
                words(&w, case)
            })
    }
}

#[test]
fn actor_p5_pathing_mover_lifetime() {
    Diff::new(entry!(0x008b_30f0, actor_pathing::create_mover(Ptr<_>)))
        .on_world(&[], |w, _| vec![w.actor], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_3180, actor_pathing::destroy_mover(Ptr<_>)))
        .on_world(&[], |w, _| vec![w.actor], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008b_3200,
        actor_pathing::pass_to_mover(Ptr<_>, u32)
    ))
    .on_world(
        &[Input::Of(&[0, 7])],
        |w, case| vec![w.actor, case.word(1)],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn actor_p5_pathing_goals_with_the_process_default() {
    Diff::new(entry!(
        0x008b_3630,
        actor_pathing::set_pathfinding_goal(Ptr<_>, u32) -> bool
    ))
    .on_world(
        &[Input::Of(&[0, 0x500])],
        |w, case| vec![w.actor, case.word(1)],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_3690,
        actor_pathing::set_pathfinding_goal_ov2(Ptr<_>, u32, u32, u32, f32, u32) -> bool
    ))
    .on_world(
        &[Input::Of(&MOVED), Input::Of(&LASTS)],
        |w, case| vec![w.actor, 1, 2, 3, case.word(1), case.word(2)],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_36f0,
        actor_pathing::set_pathfinding_goal_ov3(Ptr<_>, u32, f32, u32) -> bool
    ))
    .on_world(
        &[Input::Of(&MOVED), Input::Of(&LASTS)],
        |w, case| vec![w.actor, 1, case.word(1), case.word(2)],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_3750,
        actor_pathing::set_pathfinding_goal_with_float(
            Ptr<_>,
            u32,
            u32,
            u32,
            f32,
            f32,
            u32,
        ) -> bool
    ))
    .on_world(
        &[Input::Of(&MOVED), Input::Of(&LASTS)],
        |w, case| vec![w.actor, 1, 2, 3, case.word(1), 0x4000_0000, case.word(2)],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_37c0,
        actor_pathing::set_pathfinding_goal_at_reference_with_float(Ptr<_>, u32, f32, u32)
    ))
    .on_world(
        &[Input::Of(&MOVED), Input::Of(&LASTS)],
        |w, case| vec![w.actor, 1, case.word(1), case.word(2)],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn actor_p5_pathing_requests_and_their_places() {
    Diff::new(entry!(
        0x008b_3880,
        actor_pathing::build_request(Ptr<_>, u32, u32, u32, u32, f32, u32)
    ))
    .on_world(
        &[Input::Of(&MOVED)],
        |w, case| vec![w.actor, 0x600, 2, 3, 4, case.word(1), 6],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_38d0,
        actor_pathing::build_request_ov2(Ptr<_>, u32, u32, u32, f32, u32)
    ))
    .on_world(
        &[Input::Of(&[0, 0x700]), Input::Of(&MOVED)],
        |w, case| vec![w.actor, 0x600, 2, case.word(1), case.word(2), 6],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_3820,
        actor_pathing::current_pathing_request(Ptr<_>) -> u32
    ))
    .on_world(&[], |w, _| vec![w.actor], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_3840,
        actor_pathing::current_pathfinding_goal(Ptr<_>, u32) -> u32
    ))
    .on_world(
        &[Input::Of(&[0, 9])],
        |w, case| vec![w.actor, case.word(1)],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_3860,
        actor_pathing::path_end_location(Ptr<_>, u32) -> u32
    ))
    .on_world(
        &[Input::Of(&[0, 9])],
        |w, case| vec![w.actor, case.word(1)],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_39a0,
        actor_pathing::path_node_location(Ptr<_>, u32, u32) -> u32
    ))
    .on_world(
        &[Input::Of(&[0, 9])],
        |w, case| vec![w.actor, case.word(1), 3],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_3cb0,
        actor_pathing::set_detection_door(Ptr<_>, u32) -> u32
    ))
    .on_world(
        &[Input::Of(&[0, 9])],
        |w, case| vec![w.actor, case.word(1)],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn actor_p5_pathing_the_movers_plain_thunks() {
    Diff::new(entry!(
        0x008b_3960,
        actor_pathing::is_path_valid(Ptr<_>) -> u32
    ))
    .on_world(&[], |w, _| vec![w.actor], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_3980,
        actor_pathing::current_path_node(Ptr<_>) -> u32
    ))
    .on_world(&[], |w, _| vec![w.actor], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_39d0,
        actor_pathing::failed_path_destination(Ptr<_>) -> u32
    ))
    .on_world(&[], |w, _| vec![w.actor], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_3ab0,
        actor_pathing::stop_moving(Ptr<_>) -> u32
    ))
    .on_world(&[], |w, _| vec![w.actor], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_3ad0,
        actor_pathing::force_stop_moving(Ptr<_>) -> u32
    ))
    .on_world(&[], |w, _| vec![w.actor], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_3b90,
        actor_pathing::is_pathing_failed(Ptr<_>) -> u32
    ))
    .on_world(&[], |w, _| vec![w.actor], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_3bb0,
        actor_pathing::is_pathing_complete(Ptr<_>) -> u32
    ))
    .on_world(&[], |w, _| vec![w.actor], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_3c30,
        actor_pathing::is_rotating(Ptr<_>) -> u32
    ))
    .on_world(&[], |w, _| vec![w.actor], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_3c50,
        actor_pathing::path_handler_slot_3c(Ptr<_>) -> u32
    ))
    .on_world(&[], |w, _| vec![w.actor], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_3d30,
        actor_pathing::clear_look_at_target(Ptr<_>) -> u32
    ))
    .on_world(&[], |w, _| vec![w.actor], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_3d50,
        actor_pathing::cached_move_delta(Ptr<_>) -> u32
    ))
    .on_world(&[], |w, _| vec![w.actor], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_3cd0,
        actor_pathing::set_look_at_target(Ptr<_>, f32, f32, f32) -> u32
    ))
    .on_world(
        &[Input::Of(&MOVED)],
        |w, case| vec![w.actor, case.word(1), 0x4000_0000, 0xbf80_0000],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn actor_p5_pathing_the_move_mode_slots() {
    Diff::new(entry!(
        0x008b_39f0,
        actor_pathing::set_move_mode(Ptr<_>, u32) -> u32
    ))
    .on_world(
        &[Input::Of(&[0, 0x201])],
        |w, case| vec![w.actor, case.word(1)],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_3a20,
        actor_pathing::force_move_mode(Ptr<_>, u32) -> u32
    ))
    .on_world(
        &[Input::Of(&[0, 0x201])],
        |w, case| vec![w.actor, case.word(1)],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_3a50,
        actor_pathing::clear_forced_move_mode(Ptr<_>) -> u32
    ))
    .on_world(&[], |w, _| vec![w.actor], true)
    .run()
    .assert_same();
}

#[test]
fn actor_p5_pathing_the_movers_flag_bytes_and_the_vector() {
    Diff::new(entry!(
        0x008b_3af0,
        actor_pathing::clear_stop_movement_of_actor(Ptr<_>)
    ))
    .on_world(&[], |w, _| vec![w.actor], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_3b10,
        actor_pathing::clear_stop_movement(Ptr<_>)
    ))
    .on_world(&[], |w, _| vec![w.mover], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_3bf0,
        actor_pathing::is_waiting_on_path(Ptr<_>) -> u8
    ))
    .on_world(&[], |w, _| vec![w.actor], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_3c70,
        actor_pathing::stop_movement_next_update_of_actor(Ptr<_>) -> u8
    ))
    .on_world(&[], |w, _| vec![w.actor], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_3c10,
        actor_pathing::waiting_for_path(Ptr<_>) -> u8
    ))
    .on_world(&[], |w, _| vec![w.mover], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_3c90,
        actor_pathing::stop_movement_next_update(Ptr<_>) -> u8
    ))
    .on_world(&[], |w, _| vec![w.mover], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_3d10,
        actor_pathing::face_target_point(Ptr<_>) -> u8
    ))
    .on_world(&[], |w, _| vec![w.mover], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_3b30,
        actor_pathing::vector_at(Ptr<_>, Ptr<_>, f32) -> Ptr<_>
    ))
    .on_world(
        &[Input::Of(&FLOATS)],
        |w, case| vec![w.actor, w.out, case.word(1)],
        false,
    )
    .run()
    .assert_same();
}
