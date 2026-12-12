//! The differential test of the forms family's form components after `TESForm`'s unit
//! (`engine_typed::forms::component_parts`, `0048_8f10` to `0048_ef40`) against their translations.
//!
//! The world: components and buffers filled with `0x6b6b6b6b` and distinct words, and a control
//! page of words the stand-ins answer, set from a seed so that the seeds take different branches.
//! What stands in: the strings' members, the components' `InitializeDataComponent` and
//! `ClearDataComponent` bodies, the counted array's release (its answer from the seed, and on one
//! seed a shrink of the pointer array it is called from), the allocator's free, the lists' removals (relinking the test's nodes as the list does) and
//! destructors, the form map's lookup, the record writer's resize, `strcpy_s` and `strrchr` (doing
//! their work), the RTTI cast, the biped icon path and the save buffers' write and read. What runs as
//! itself: the base component's and the list head's constructors and the empty base destructor
//! (left out of the translations' calls, as the typed code does them in place or leaves them out),
//! the extra data family's change flag getters, the leaves, the C runtime's `memcpy` wrapper and `operator new`, the
//! AI family's `008c6060` and `TESForm`'s chunk writers and form lookup.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::ai::AI;
use engine_typed::crt::CRT;
use engine_typed::draw_f;
use engine_typed::extra_data::EXTRA_DATA;
use engine_typed::forms::{component_parts, FORMS};

/// The bodies the typed code does in place or leaves out: the base component's constructor, the
/// empty list head's and the empty base destructor.
const IN_PLACE: &[u32] = &[0x0040_2d30, 0x0096_a2d0, 0x0048_3710];
/// `TESForm`'s one-line bodies its chunk writers do in place: the big-endian byte, the word and
/// half swaps and the chunk header's swap.
const CHUNK_IN_PLACE: &[u32] = &[0x0040_1500, 0x0040_1080, 0x0040_7a90, 0x0041_41e0];

/// The control page: what the stand-ins answer and what they were handed.
const CONTROL: u32 = 0x0300_0000;
/// The counted array's release's answer, and the pointer array it shrinks (0 for none).
const RELEASE_ANSWER: u32 = CONTROL;
const SHRINK_ARRAY: u32 = CONTROL + 4;
/// The string length's answer (it grows by one on each call), the string text's answer.
const LENGTH_ANSWER: u32 = CONTROL + 8;
const TEXT_ANSWER: u32 = CONTROL + 0xc;
/// The RTTI cast's answer, the biped icon path's, and the seam's (0 for none).
const CAST_ANSWER: u32 = CONTROL + 0x10;
const ICON_ANSWER: u32 = CONTROL + 0x14;
const SEAM_ANSWER: u32 = CONTROL + 0x18;
/// The block the record writer's resize answers.
const RESIZED: u32 = CONTROL + 0x1c;
/// What the form map's lookup does not find: ids with this low byte.
const MISSING_LOW_BYTE: u32 = 0x99;

/// The record writer's globals: its buffer, size and the target's big-endian byte; the form map.
const SAVE_BUFFER: u32 = 0x011c_54cc;
const SAVE_BUFFER_SIZE: u32 = 0x011c_54d0;
const BIG_ENDIAN: u32 = 0x011c_54ba;
const FORM_MAP: u32 = 0x011c_54c0;
/// The texture paths' suffixes in the exe's `.rdata`.
const NORMAL_MAP_SUFFIX: u32 = 0x0101_d7ec;
const SKIN_MAP_SUFFIX: u32 = 0x0101_d7f4;

/// The callees that stand in.
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
const STRING_DESTRUCT: u32 = 0x0040_37d0;
const STRING_SET: u32 = 0x0040_37f0;
const STRING_LENGTH: u32 = 0x0040_48e0;
const STRING_TEXT: u32 = 0x0040_8da0;
const STRING_COPY: u32 = 0x0040_6d30;
const STRING_FIND_LAST: u32 = 0x0040_ab30;
/// The memory manager's `Deallocate`, which the native `operator delete` calls.
const DEALLOCATE: u32 = 0x00aa_4060;
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const BIPED_ICON_PATH: u32 = 0x0048_0ef0;
const COUNTED_WORDS_RELEASE: u32 = 0x0048_9620;
const MODEL_DESTRUCT: u32 = 0x0048_9070;
/// `LEVELED_OBJECT`'s deleting destructor, called on each script-added entry.
const LEVELED_OBJECT_DELETE: u32 = 0x0048_1760;
const LIST_DESTRUCT: u32 = 0x0046_ffb0;
const LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
const LIST_REMOVE_AFTER: u32 = 0x0090_5330;
const MAP_LOOKUP: u32 = 0x0085_3130;
const BUFFER_RESIZE: u32 = 0x0042_f5d0;
const SAVE_BUFFER_WRITE: u32 = 0x0086_5e50;
const LOAD_BUFFER_READ: u32 = 0x0086_4980;
/// The components' `InitializeDataComponent` and `ClearDataComponent` bodies.
const COMPONENT_BODIES: &[u32] = &[
    0x0048_9040,
    0x0048_9b40,
    0x0048_a470,
    0x0048_b590,
    0x0048_bad0,
    0x0048_baf0,
    0x0048_d0d0,
    0x0091_0b10,
];

/// The seeds; the scalar deleting destructors' flags (bit 0 clear and set, other bits around it);
/// the words a call answers in `AL` (0, 1, a high word whose low byte is 0, one whose is 1).
const SEEDS: &[u32] = &[0, 1, 2, 3];
const FLAGS: &[u32] = &[0, 1, 2, 3, 0xffff_fffe, 0xffff_ffff];
const AL_ANSWERS: &[u32] = &[0, 1, 0x1234_5600, 0x0000_0101, 0xffff_ffff];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// A stand-in that writes its own address over the first word of `this`, so a store moved across
/// it shows.
fn marks<const MARK: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[0], MARK);
    ret(a[0])
}

/// A block of `n` bytes of `0x6b6b6b6b`, its words from `+0x10` on distinct.
fn patterned(e: &mut Engine, n: u32) -> u32 {
    let at = e.mem.alloc(n);
    for i in (0..n).step_by(4) {
        let word = if i < 0x10 {
            0x6b6b_6b6b
        } else {
            0x6b00_0000 + i
        };
        e.mem.set_u32(at + i, word);
    }
    at
}

/// The world of a seed: the control page, the stand-ins.
fn world(e: &mut Engine, seed: u32) {
    e.map(CONTROL, 0x1000);
    e.mem.set_u32(RELEASE_ANSWER, AL_ANSWERS[seed as usize]);
    for callee in COMPONENT_BODIES {
        e.register(*callee, nothing);
    }
    e.register(STRING_CONSTRUCT, marks::<STRING_CONSTRUCT>);
    for callee in [
        STRING_DESTRUCT,
        STRING_SET,
        DEALLOCATE,
        MODEL_DESTRUCT,
        LEVELED_OBJECT_DELETE,
        LIST_DESTRUCT,
        SAVE_BUFFER_WRITE,
        LOAD_BUFFER_READ,
    ] {
        e.register(callee, nothing);
    }
    // The release: its answer, and the pointer array's count one less when one is named.
    e.register(COUNTED_WORDS_RELEASE, |e, _| {
        let array = e.mem.u32(SHRINK_ARRAY);
        if array != 0 {
            let count = e.mem.u32(array);
            e.mem.set_u32(array, count.wrapping_sub(1));
        }
        ret(e.mem.u32(RELEASE_ANSWER))
    });
}

/// The cases the tests share, as steps of the `Diff` chain.
trait Cases {
    /// The forms family, and the bodies done in place left out.
    fn components(self) -> Diff;
    /// A constructor or destructor of one word: a patterned component on each seed.
    fn one_component(self) -> Diff;
    /// The record writer's tests: the chunk writers and what they reach.
    fn chunks(self) -> Diff;
}

impl Cases for Diff {
    fn components(self) -> Diff {
        self.family(&FORMS).ignore_calls(IN_PLACE)
    }

    fn one_component(self) -> Diff {
        self.components()
            .inputs(&[Input::Of(SEEDS)])
            .setup(|e, case| {
                world(e, case.word(0));
                vec![patterned(e, 0x40 + 4 * case.word(0))]
            })
    }

    fn chunks(self) -> Diff {
        self.components()
            .family(&CRT)
            .family(&leaf::LEAVES)
            .ignore_calls(CHUNK_IN_PLACE)
    }
}

#[test]
fn model_construct() {
    Diff::new(entry!(
        0x0048_8f50,
        component_parts::model_construct(u32) -> u32
    ))
    .one_component()
    .run()
    .assert_same();
}

#[test]
fn counted_words_construct() {
    Diff::new(entry!(
        0x0048_8fd0,
        component_parts::counted_words_construct(u32) -> u32
    ))
    .one_component()
    .run()
    .assert_same();
}

#[test]
fn counted_words_destruct() {
    Diff::new(entry!(
        0x0048_8ff0,
        component_parts::counted_words_destruct(u32) -> bool
    ))
    .one_component()
    .run()
    .assert_same();
}

#[test]
fn model_list_construct() {
    Diff::new(entry!(
        0x0048_9a60,
        component_parts::model_list_construct(u32) -> u32
    ))
    .one_component()
    .run()
    .assert_same();
}

#[test]
fn model_list_destruct() {
    Diff::new(entry!(
        0x0048_9ae0,
        component_parts::model_list_destruct(u32)
    ))
    .one_component()
    .goes_by_address(&[LIST_DESTRUCT])
    .run()
    .assert_same();
}

#[test]
fn texture_swap_construct() {
    Diff::new(entry!(
        0x0048_a3d0,
        component_parts::texture_swap_construct(u32) -> u32
    ))
    .one_component()
    .run()
    .assert_same();
}

#[test]
fn produce_form_construct() {
    Diff::new(entry!(
        0x0048_b560,
        component_parts::produce_form_construct(u32) -> u32
    ))
    .one_component()
    .run()
    .assert_same();
}

#[test]
fn race_form_construct() {
    Diff::new(entry!(
        0x0048_b800,
        component_parts::race_form_construct(u32) -> u32
    ))
    .one_component()
    .family(&AI)
    .run()
    .assert_same();
}

#[test]
fn reaction_form_construct() {
    Diff::new(entry!(
        0x0048_ba00,
        component_parts::reaction_form_construct(u32) -> u32
    ))
    .one_component()
    .run()
    .assert_same();
}

#[test]
fn reaction_form_destruct() {
    Diff::new(entry!(
        0x0048_ba70,
        component_parts::reaction_form_destruct(u32)
    ))
    .one_component()
    .goes_by_address(&[LIST_DESTRUCT])
    .run()
    .assert_same();
}

#[test]
fn scriptable_form_construct() {
    Diff::new(entry!(
        0x0048_cc50,
        component_parts::scriptable_form_construct(u32) -> u32
    ))
    .one_component()
    .run()
    .assert_same();
}

#[test]
fn scriptable_form_initialize() {
    Diff::new(entry!(
        0x0048_cc80,
        component_parts::scriptable_form_initialize(u32)
    ))
    .one_component()
    .run()
    .assert_same();
}

#[test]
fn string_part_clear() {
    Diff::new(entry!(0x0048_ce80, component_parts::string_part_clear(u32)))
        .one_component()
        .run()
        .assert_same();
}

#[test]
fn spell_list_construct() {
    Diff::new(entry!(
        0x0048_cfe0,
        component_parts::spell_list_construct(u32) -> u32
    ))
    .one_component()
    .run()
    .assert_same();
}

#[test]
fn spell_list_destruct() {
    Diff::new(entry!(
        0x0048_d060,
        component_parts::spell_list_destruct(u32)
    ))
    .one_component()
    .goes_by_address(&[LIST_DESTRUCT])
    .run()
    .assert_same();
}

#[test]
fn texture_destruct() {
    Diff::new(entry!(0x0048_e2e0, component_parts::texture_destruct(u32)))
        .one_component()
        .run()
        .assert_same();
}

#[test]
fn textures_folder() {
    Diff::new(entry!(
        0x0048_e720,
        component_parts::textures_folder(u32) -> u32
    ))
    .one_component()
    .run()
    .assert_same();
}

#[test]
fn value_form_construct() {
    Diff::new(entry!(
        0x0048_e7a0,
        component_parts::value_form_construct(u32) -> u32
    ))
    .one_component()
    .family(&AI)
    .run()
    .assert_same();
}

#[test]
fn value_form_destruct() {
    Diff::new(entry!(
        0x0048_e7d0,
        component_parts::value_form_destruct(u32)
    ))
    .one_component()
    .run()
    .assert_same();
}

#[test]
fn weight_form_construct() {
    Diff::new(entry!(
        0x0048_eac0,
        component_parts::weight_form_construct(u32) -> u32
    ))
    .one_component()
    .run()
    .assert_same();
}

#[test]
fn weight_form_destruct() {
    Diff::new(entry!(
        0x0048_eaf0,
        component_parts::weight_form_destruct(u32)
    ))
    .one_component()
    .run()
    .assert_same();
}

#[test]
fn anim_sequence_base_construct() {
    Diff::new(entry!(
        0x0048_ef40,
        component_parts::anim_sequence_base_construct(u32) -> u32
    ))
    .one_component()
    .run()
    .assert_same();
}

/// The flags words a buffer's change flags are tested on: none, the bit alone, all but it, all,
/// and the bit with its neighbours.
const LEVELED_FLAGS: &[u32] = &[0, 0x8000_0000, 0x7fff_ffff, 0xffff_ffff, 0xc000_0001];
const LIST_FLAGS: &[u32] = &[0, 4, 0xffff_fffb, 0xffff_ffff, 0x0000_0106];
const WEIGHT_FLAGS: &[u32] = &[0, 2, 0xffff_fffd, 0xffff_ffff, 0x0000_0103];
/// A load buffer's flags word (`0042ce30`) and a save buffer's save kind (`00428110`, unaligned).
const BUFFER_FLAGS_AT: u32 = 0x2c;
const SAVE_KIND_AT: u32 = 0x17;

/// A save or load buffer with `word` at `offset`, patterned around it.
fn buffer(e: &mut Engine, offset: u32, word: u32) -> u32 {
    let at = patterned(e, 0x40);
    e.mem.set_u32(at + offset, word);
    at
}

#[test]
fn leveled_list_revert() {
    Diff::new(entry!(
        0x0048_8f10,
        component_parts::leveled_list_revert(u32, u32)
    ))
    .family(&leaf::LEAVES)
    .family(&FORMS)
    .family(&EXTRA_DATA)
    .inputs(&[Input::Of(SEEDS), Input::Of(LEVELED_FLAGS)])
    .setup(|e, case| {
        world(e, case.word(0));
        let this = patterned(e, 0x20 + 4 * case.word(0));
        script_added(e, this, case.word(0));
        vec![this, buffer(e, BUFFER_FLAGS_AT, case.word(1))]
    })
    .run()
    .assert_same();
}

/// The script-added list at +0x14 with one entry more per seed, its items distinct, and the
/// leveled list at +4 holding every other one of them (the odd ones) and an entry of its own last.
/// The head's removal and the removal by item are the exe's bodies ([`list_removals`]).
fn script_added(e: &mut Engine, this: u32, seed: u32) {
    let mut next = 0;
    let mut kept = patterned(e, 8);
    e.mem.set_u32(kept, 0x0d00_0000 + seed);
    e.mem.set_u32(kept + 4, 0);
    for i in 0..=seed {
        let item = 0x0c00_0000 + 0x10 * seed + i;
        let node = patterned(e, 8);
        e.mem.set_u32(node, item);
        e.mem.set_u32(node + 4, next);
        next = node;
        if i & 1 != 0 {
            let leveled = patterned(e, 8);
            e.mem.set_u32(leveled, item);
            e.mem.set_u32(leveled + 4, kept);
            kept = leveled;
        }
    }
    e.mem.set_u32(this + 0x14, e.mem.u32(next));
    e.mem.set_u32(this + 0x18, e.mem.u32(next + 4));
    e.mem.set_u32(this + 4, e.mem.u32(kept));
    e.mem.set_u32(this + 8, e.mem.u32(kept + 4));
    list_removals(e);
}

/// The list's head removal (`0063f7b0`) and removal by item (`00905330`) as the exe's bodies do
/// them. The head removal moves the second node's words into the head (clearing the second's next)
/// or clears the head's item when alone. The removal by item does nothing for a null item or an
/// empty list (`0090533c`), else takes out the first node from the given one whose item equals it
/// (`00905371`): the given node by its second node's words (cleared when alone), a later node
/// unlinked with its next cleared. The node let go is deleted by the exe; here it is left.
fn list_removals(e: &mut Engine) {
    e.register(LIST_REMOVE_HEAD, |e, a| {
        let second = e.mem.u32(a[0] + 4);
        if second == 0 {
            e.mem.set_u32(a[0], 0);
        } else {
            e.mem.set_u32(a[0] + 4, e.mem.u32(second + 4));
            e.mem.set_u32(a[0], e.mem.u32(second));
            e.mem.set_u32(second + 4, 0);
        }
        ret(0)
    });
    e.register(LIST_REMOVE_AFTER, |e, a| {
        let item = e.mem.u32(a[1]);
        let head = a[0];
        if item == 0 || (e.mem.u32(head + 4) == 0 && e.mem.u32(head) == 0) {
            return ret(0);
        }
        let (mut node, mut previous) = (head, head);
        while node != 0 && e.mem.u32(node) != item {
            previous = node;
            node = e.mem.u32(node + 4);
        }
        if node == 0 {
            return ret(0);
        }
        if node == head {
            let second = e.mem.u32(head + 4);
            if second == 0 {
                e.mem.set_u32(head, 0);
            } else {
                e.mem.set_u32(head + 4, e.mem.u32(second + 4));
                e.mem.set_u32(head, e.mem.u32(second));
                e.mem.set_u32(second + 4, 0);
            }
        } else {
            e.mem.set_u32(previous + 4, e.mem.u32(node + 4));
            e.mem.set_u32(node + 4, 0);
        }
        ret(0)
    });
}

#[test]
fn weight_form_save_game() {
    Diff::new(entry!(
        0x0048_ea40,
        component_parts::weight_form_save_game(u32, u32)
    ))
    .family(&FORMS)
    .family(&EXTRA_DATA)
    .inputs(&[Input::Of(SEEDS), Input::Of(WEIGHT_FLAGS)])
    .setup(|e, case| {
        world(e, case.word(0));
        let this = patterned(e, 0x20 + 4 * case.word(0));
        vec![this, buffer(e, SAVE_KIND_AT, case.word(1))]
    })
    .run()
    .assert_same();
}

#[test]
fn weight_form_load_game() {
    Diff::new(entry!(
        0x0048_ea80,
        component_parts::weight_form_load_game(u32, u32)
    ))
    .family(&FORMS)
    .family(&EXTRA_DATA)
    .inputs(&[Input::Of(SEEDS), Input::Of(WEIGHT_FLAGS)])
    .setup(|e, case| {
        world(e, case.word(0));
        let this = patterned(e, 0x20 + 4 * case.word(0));
        vec![this, buffer(e, SAVE_KIND_AT, case.word(1))]
    })
    .run()
    .assert_same();
}

#[test]
fn model_delete() {
    Diff::new(entry!(
        0x0048_9010,
        component_parts::model_delete(u32, u32) -> u32
    ))
    .components()
    .family(&draw_f::DRAW_F)
    .inputs(&[Input::Of(FLAGS)])
    .setup(|e, case| {
        world(e, 0);
        vec![patterned(e, 0x20), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn counted_words_delete() {
    Diff::new(entry!(
        0x0048_a0a0,
        component_parts::counted_words_delete(u32, u32) -> u32
    ))
    .components()
    .family(&draw_f::DRAW_F)
    .inputs(&[Input::Of(SEEDS), Input::Of(FLAGS)])
    .setup(|e, case| {
        world(e, case.word(0));
        vec![patterned(e, 0x10), case.word(1)]
    })
    .run()
    .assert_same();
}

/// The counts a counted word array holds: none, one, a few, the byte's sign bit and its top.
const WORD_COUNTS: &[u32] = &[0, 1, 3, 0x80, 0xff];

#[test]
fn counted_words_copy() {
    Diff::new(entry!(
        0x0048_99f0,
        component_parts::counted_words_copy(u32, u32)
    ))
    .components()
    .family(&CRT)
    .inputs(&[Input::Of(SEEDS), Input::Of(WORD_COUNTS)])
    .setup(|e, case| {
        world(e, case.word(0));
        // The release leaves its own count and block behind, which the copy writes over.
        e.register(COUNTED_WORDS_RELEASE, |e, a| {
            e.mem.set_u8(a[0], 0x5a);
            e.mem.set_u32(a[0] + 4, 0x0bad_0004);
            ret(1)
        });
        let count = case.word(1);
        let words = e.mem.alloc(4 * count + 4);
        for i in 0..count {
            e.mem
                .set_u32(words + 4 * i, 0x7100_0000 + 0x100 * case.word(0) + i);
        }
        let other = patterned(e, 0x10);
        e.mem.set_u8(other, count as u8);
        e.mem.set_u32(other + 4, words);
        vec![patterned(e, 0x10), other]
    })
    .run()
    .assert_same();
}

/// The pointer arrays' counts: none, one, two and five elements.
const ARRAY_COUNTS: &[u32] = &[0, 1, 2, 5];

#[test]
fn pointer_array_clear() {
    // Seed 3's release shrinks the array as it goes, so a count read once walks past it.
    Diff::new(entry!(
        0x0048_a010,
        component_parts::pointer_array_clear(u32)
    ))
    .components()
    .family(&draw_f::DRAW_F)
    .inputs(&[Input::Of(SEEDS), Input::Of(ARRAY_COUNTS), Input::Flag])
    .setup(|e, case| {
        world(e, case.word(0));
        let (seed, count) = (case.word(0), case.word(1));
        let this = patterned(e, 0x10);
        e.mem.set_u32(this, count);
        if case.word(2) == 0 {
            e.mem.set_u32(this + 4, 0);
        } else {
            let block = patterned(e, 4 * count + 4);
            for i in 0..count {
                let element = if (i + seed) % 3 == 0 {
                    0
                } else {
                    patterned(e, 0x10)
                };
                e.mem.set_u32(block + 4 * i, element);
            }
            e.mem.set_u32(this + 4, block);
        }
        if seed == 3 {
            e.mem.set_u32(SHRINK_ARRAY, this);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

/// The record writer's world: a patterned buffer the resize answers, its size and byte order from
/// the seed.
fn record_writer(e: &mut Engine, seed: u32) {
    e.map(0x011c_5000, 0x1000);
    let block = patterned(e, 0x200);
    e.mem.set_u32(RESIZED, block);
    e.mem.set_u32(SAVE_BUFFER, block);
    e.mem.set_u32(SAVE_BUFFER_SIZE, 0x10 + 4 * seed);
    e.mem.set_u8(BIG_ENDIAN, (seed & 1) as u8);
    e.register(BUFFER_RESIZE, |e, _| ret(e.mem.u32(RESIZED)));
}

#[test]
fn race_form_save() {
    Diff::new(entry!(0x0048_b830, component_parts::race_form_save(u32)))
        .chunks()
        .inputs(&[Input::Of(SEEDS), Input::Flag])
        .setup(|e, case| {
            world(e, case.word(0));
            record_writer(e, case.word(0));
            let this = patterned(e, 0x10);
            let race = if case.word(1) == 0 {
                0
            } else {
                let race = patterned(e, 0x20);
                e.mem.set_u32(race + 0xc, 0x0012_3400 + case.word(0));
                race
            };
            e.mem.set_u32(this + 4, race);
            vec![this]
        })
        .run()
        .assert_same();
}

/// The string lengths answered first (each later call answers one more): none, one, a few, the
/// text's last byte, and all ones, whose next answer wraps to 0.
const LENGTHS: &[u32] = &[0, 1, 5, 0x1e, 0xffff_ffff];

/// The string's stand-ins: its length (one more on each call) and a patterned text.
fn string_part(e: &mut Engine, length: u32) {
    e.mem.set_u32(LENGTH_ANSWER, length);
    let text = patterned(e, 0x40);
    e.mem.set_u32(TEXT_ANSWER, text);
    e.register(STRING_LENGTH, |e, _| {
        let length = e.mem.u32(LENGTH_ANSWER);
        e.mem.set_u32(LENGTH_ANSWER, length.wrapping_add(1));
        ret(length)
    });
    e.register(STRING_TEXT, |e, _| ret(e.mem.u32(TEXT_ANSWER)));
}

#[test]
fn string_part_save() {
    Diff::new(entry!(0x0048_cea0, component_parts::string_part_save(u32)))
        .chunks()
        .inputs(&[Input::Of(SEEDS), Input::Of(LENGTHS)])
        .setup(|e, case| {
            world(e, case.word(0));
            record_writer(e, case.word(0));
            string_part(e, case.word(1));
            vec![patterned(e, 0x10)]
        })
        .run()
        .assert_same();
}

#[test]
fn string_part_length() {
    Diff::new(entry!(
        0x0048_cee0,
        component_parts::string_part_length(u32) -> u32
    ))
    .components()
    .inputs(&[Input::Of(LENGTHS)])
    .setup(|e, case| {
        world(e, 0);
        string_part(e, case.word(0));
        vec![patterned(e, 0x10)]
    })
    .run()
    .assert_same();
}

/// The texture name's first word (its text): none, or some.
const TEXT_WORDS: &[u32] = &[0, 0x0712_3450];

#[test]
fn texture_initialize() {
    Diff::new(entry!(
        0x0048_e340,
        component_parts::texture_initialize(u32)
    ))
    .components()
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(SEEDS), Input::Of(TEXT_WORDS)])
    .setup(|e, case| {
        world(e, case.word(0));
        let this = patterned(e, 0x10 + 4 * case.word(0));
        e.mem.set_u32(this + 4, case.word(1));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn texture_construct() {
    // The string's constructor leaves the text word the case gives.
    Diff::new(entry!(
        0x0048_e270,
        component_parts::texture_construct(u32) -> u32
    ))
    .components()
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(SEEDS), Input::Of(TEXT_WORDS)])
    .setup(|e, case| {
        world(e, case.word(0));
        e.mem.set_u32(TEXT_ANSWER, case.word(1));
        e.register(STRING_CONSTRUCT, |e, a| {
            let text = e.mem.u32(TEXT_ANSWER);
            e.mem.set_u32(a[0], text);
            ret(a[0])
        });
        vec![patterned(e, 0x10 + 4 * case.word(0))]
    })
    .run()
    .assert_same();
}

/// The texture paths' sources: an extension after a dot in a folder's name, none, only one, and a
/// trailing dot.
const PATHS: &[&[u8]] = &[b"a.b/face.dds", b"noext", b".dds", b"textures\\x."];

/// `strcpy_s` and `strrchr` doing their work, and the exe's suffixes.
fn string_functions(e: &mut Engine) {
    e.register(STRING_COPY, |e, a| {
        let text = e.mem.cstr(a[2]);
        assert!(text.len() < a[1] as usize, "the copy fits its buffer");
        e.mem.set_cstr(a[0], &text);
        ret(0)
    });
    e.register(STRING_FIND_LAST, |e, a| {
        let text = e.mem.cstr(a[0]);
        let found = text.iter().rposition(|&c| u32::from(c) == a[1]);
        ret(found.map_or(0, |i| a[0] + i as u32))
    });
    e.map(NORMAL_MAP_SUFFIX & !0xfff, 0x1000);
    e.mem.set_cstr(NORMAL_MAP_SUFFIX, b"_n.dds");
    e.mem.set_cstr(SKIN_MAP_SUFFIX, b"_sk.dds");
}

/// A texture path's case: the source of the case's index and a patterned destination.
fn path_case(e: &mut Engine, index: u32) -> Vec<u32> {
    world(e, 0);
    string_functions(e);
    let source = patterned(e, 0x40);
    e.mem.set_cstr(source, PATHS[index as usize]);
    vec![source, patterned(e, 0x104)]
}

#[test]
fn normal_map_path() {
    Diff::new(entry!(
        0x0048_e660,
        component_parts::normal_map_path(u32, u32)
    ))
    .components()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| path_case(e, case.word(0)))
    .run()
    .assert_same();
}

#[test]
fn skin_map_path() {
    Diff::new(entry!(
        0x0048_e6c0,
        component_parts::skin_map_path(u32, u32)
    ))
    .components()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| path_case(e, case.word(0)))
    .run()
    .assert_same();
}

#[test]
fn form_texture_path() {
    // JIP LN's fix bit: 0 off, 1 on with its seam answering nothing, 2 on with a path.
    Diff::new(entry!(
        0x0048_e730,
        component_parts::form_texture_path(u32, u32) -> u32
    ))
    .components()
    .inputs(&[
        Input::Of(SEEDS),
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        world(e, case.word(0));
        let texture = patterned(e, 0x10);
        e.mem
            .set_u32(CAST_ANSWER, if case.word(1) != 0 { texture } else { 0 });
        e.mem.set_u32(
            ICON_ANSWER,
            if case.word(2) != 0 {
                0x0720_0000 + case.word(0)
            } else {
                0
            },
        );
        e.mem.set_u32(TEXT_ANSWER, 0x0730_0000 + case.word(0));
        e.register(DYNAMIC_CAST, |e, _| ret(e.mem.u32(CAST_ANSWER)));
        e.register(BIPED_ICON_PATH, |e, _| ret(e.mem.u32(ICON_ANSWER)));
        e.register(STRING_TEXT, |e, _| ret(e.mem.u32(TEXT_ANSWER)));
        if case.word(3) != 0 {
            e.set_jip_patches(engine_core::extend::jip_patches::FIXES);
            e.mem.set_u32(
                SEAM_ANSWER,
                if case.word(3) == 2 {
                    0x0740_0000 + case.word(0)
                } else {
                    0
                },
            );
            e.on_site_for_test(0x0048_e761, |e, a| {
                let answer = e.mem.u32(SEAM_ANSWER);
                (answer != 0).then(|| answer ^ a[0] ^ a[1].rotate_left(8))
            });
        }
        let form = patterned(e, 0x20);
        vec![form, 0x0000_0100 + case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn float_at_b8() {
    // A signalling NaN shows the load's quieting; the others pass as they are.
    Diff::new(entry!(
        0x0048_ee50,
        component_parts::float_at_b8(u32) -> f32
    ))
    .components()
    .inputs(&[Input::F32])
    .setup(|e, case| {
        world(e, 0);
        let this = patterned(e, 0xc0);
        e.mem.set_u32(this + 0xb8, case.f32(0).to_bits());
        vec![this]
    })
    .run()
    .assert_same();
}

/// A form list's items, one per node: no item, an id of 0, an id the map finds, one it does not.
#[derive(Clone, Copy)]
enum Item {
    None,
    Zero,
    Found,
    Missing,
}

/// The lists the resolve walks: empty, one item of each kind, and longer ones that remove at the
/// head and after a kept node, and keep nodes on both sides of a removal. A node without an item
/// comes only before the first kept node: after one, the removal by item refuses the null item
/// (`0090533c`) and the exe's walk goes back to the same node for good.
const LISTS: &[&[Item]] = &[
    &[],
    &[Item::Found],
    &[Item::Missing],
    &[Item::None, Item::Found],
    &[Item::Found, Item::Missing, Item::Found],
    &[
        Item::None,
        Item::Found,
        Item::Zero,
        Item::Missing,
        Item::Found,
    ],
    &[Item::Missing, Item::Zero, Item::Found, Item::Missing],
];

/// The list's node `[item, next]` stand-ins and the form map's lookup.
fn form_list_world(e: &mut Engine) {
    e.map(0x011c_5000, 0x1000);
    let map = patterned(e, 0x10);
    e.mem.set_u32(FORM_MAP, map);
    // The lookup (map, key, result): the form for every id but the missing ones.
    e.register(MAP_LOOKUP, |e, a| {
        if a[1] & 0xff == MISSING_LOW_BYTE {
            return ret(0);
        }
        e.mem.set_u32(a[2], 0x0a00_0000 ^ a[1]);
        ret(1)
    });
    list_removals(e);
}

/// The component with its list at +4 built from `items`, the ids distinct by seed.
fn form_list(e: &mut Engine, seed: u32, items: &[Item]) -> u32 {
    let this = patterned(e, 0x10);
    e.mem.set_u32(this + 4, 0);
    e.mem.set_u32(this + 8, 0);
    let mut node = this + 4;
    for (i, kind) in (0u32..).zip(items) {
        if i > 0 {
            let next = patterned(e, 8);
            e.mem.set_u32(next + 4, 0);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
        let id = 0x0001_0000 * (seed + 1) + 0x100 * i;
        let word = match kind {
            Item::None => None,
            Item::Zero => Some(0),
            Item::Found => Some(id | 1),
            Item::Missing => Some(id | MISSING_LOW_BYTE),
        };
        let item = word.map_or(0, |word| {
            let item = patterned(e, 4);
            e.mem.set_u32(item, word);
            item
        });
        e.mem.set_u32(node, item);
    }
    this
}

#[test]
fn resolve_form_list() {
    Diff::new(entry!(
        0x0048_cb40,
        component_parts::resolve_form_list(u32, u32)
    ))
    .components()
    .family(&draw_f::DRAW_F)
    .family(&EXTRA_DATA)
    .family(&leaf::LEAVES)
    .goes_by_address(&[MAP_LOOKUP])
    .inputs(&[
        Input::Of(SEEDS),
        Input::Of(LIST_FLAGS),
        Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
    ])
    .setup(|e, case| {
        world(e, case.word(0));
        form_list_world(e);
        let this = form_list(e, case.word(0), LISTS[case.word(2) as usize]);
        vec![this, buffer(e, SAVE_KIND_AT, case.word(1))]
    })
    .run()
    .assert_same();
}

/// The resolve keeps the found items, each now its form, in order and linked, and takes out the
/// empty, zero and missing ones: from none, found, zero, missing, found, the two found.
#[test]
fn resolve_form_list_keeps_the_found_items() {
    let mut e = Engine::new();
    e.set_call_budget(Some(100_000));
    world(&mut e, 0);
    form_list_world(&mut e);
    let this = form_list(&mut e, 0, LISTS[5]);
    let mut node = e.mem.u32(this + 8);
    let mut items = vec![];
    while node != 0 {
        items.push(e.mem.u32(node));
        node = e.mem.u32(node + 4);
    }
    let found = [items[0], items[3]];
    let ids = found.map(|item| e.mem.u32(item));
    let buffer = buffer(&mut e, SAVE_KIND_AT, 4);
    component_parts::resolve_form_list(&mut e, this, buffer);
    assert_eq!(e.mem.u32(this + 4), found[0]);
    assert_eq!(e.mem.u32(found[0]), 0x0a00_0000 ^ ids[0]);
    let second = e.mem.u32(this + 8);
    assert_eq!(e.mem.u32(second), found[1]);
    assert_eq!(e.mem.u32(found[1]), 0x0a00_0000 ^ ids[1]);
    assert_eq!(e.mem.u32(second + 4), 0);
}
