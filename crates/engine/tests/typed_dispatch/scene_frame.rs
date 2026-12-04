//! Batch 11 of the scene lane: the small callees the render set-up, the culling walk and the scene's
//! per-frame helpers called by address (`engine_typed::scene::frame`), each against its translation.
//!
//! The world is batch 10's ([`helpers_world`]) with the texture manager's page, two more vtable
//! slots (+0xc8 a renderer's target, the object's word at +0x20; +0xb0 a target's buffer, its word
//! at +0x24) and the RTTI slot (+8) answering the object's word at +0x4c. The texture manager's
//! return (`00b6da10`), an array's element destructor (`0072ba80`) and buffer free (`006a8500`, the
//! pathing family's) stand in, each logging what it is given; every other callee runs, translated
//! on one side and typed on the other.

use super::scene_helpers::{counted, helpers_world, Helpers};
use super::*;
use engine_typed::scene::frame;

/// The texture manager (`011f91a8`), a marked object.
const TEXTURE_MANAGER: u32 = 0x011f_91a8;
/// The `NiRTTI` of the rendered texture kind chosen by index (`012708e4`).
const INDEXED_TARGET_RTTI: u32 = 0x0127_08e4;

/// The world (see the file's comment).
fn frame_world(e: &mut Engine) {
    helpers_world(e);
    e.map(0x011f_9000, 0x1000);
    e.mem.set_u32(TEXTURE_MANAGER, 0x7e00_0000);
    e.register(VT_FN + 8, |e, a| {
        log(e, 8, a[0]);
        ret(e.mem.u32(a[0] + 0x4c))
    });
    e.register(VT_FN + 0xc8, |e, a| {
        log(e, 0xc8, a[0]);
        ret(e.mem.u32(a[0] + 0x20))
    });
    e.register(VT_FN + 0xb0, |e, a| {
        log(e, 0xb0, a[0]);
        log(e, 0x80b0, a.get(1).copied().unwrap_or(0xdead));
        ret(e.mem.u32(a[0] + 0x24))
    });
    // The texture manager's return of a rendered texture (the manager, the texture).
    e.register(0x00b6_da10, |e, a| {
        log(e, 0xda10, a[0]);
        log(e, 0xda11, a[1]);
        ret(0)
    });
    // An array's element destructor (the array, its buffer, its count) and its buffer's free.
    e.register(0x0072_ba80, |e, a| {
        log(e, 0xba80, a[1]);
        log(e, 0xba81, a[2]);
        ret(0)
    });
    e.register(0x006a_8500, |e, a| {
        log(e, 0x8500, a[0]);
        ret(0)
    });
}

/// What every comparison here names: batch 10's families and the draw family's camera store
/// (`00d47a40`) by address.
trait Frame {
    fn frame(self) -> Diff;
}

impl Frame for Diff {
    fn frame(self) -> Diff {
        self.helpers().goes_by_address(&[0x00d4_7a40])
    }
}

// ---- The lists ----

#[test]
fn frame_list_step() {
    // A list of three nodes; the position at each of them (the last's next is null).
    Diff::new(entry!(0x0057_cbe0, frame::list_step(Ptr<_>, Ptr<_>) -> u32))
        .frame()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            frame_world(e);
            let first = tlist(e, &[0x11, 0x22, 0x33]);
            let mut node = first;
            for _ in 0..case.word(0) {
                node = e.mem.u32(node);
            }
            let list = block(e, 8, &[first, 0x5555_5555]);
            vec![list, block(e, 4, &[node])]
        })
        .run()
        .assert_same();
}

#[test]
fn frame_list_is_empty() {
    // The head and the tail each null or not.
    Diff::new(entry!(0x004a_4460, frame::list_is_empty(Ptr<_>) -> bool))
        .frame()
        .inputs(&[Input::Of(&[0, 0x1234]), Input::Of(&[0, 0x5678])])
        .setup(|e, case| {
            frame_world(e);
            vec![block(e, 8, &[case.word(0), case.word(1)])]
        })
        .run()
        .assert_same();
    // The word against the value: equal or not.
    Diff::new(entry!(0x0082_2510, frame::word_equals(Ptr<_>, u32) -> u32))
        .frame()
        .inputs(&[Input::Of(&[0, 7, 0xffff_ffff]), Input::Of(&[0, 7, 0x107])])
        .setup(|e, case| {
            frame_world(e);
            vec![block(e, 4, &[case.word(0)]), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn frame_cell_has_water() {
    // The flag byte: none, the water bit alone, every bit but it, every bit, a word whose low
    // byte lacks it.
    Diff::new(entry!(0x0045_18e0, frame::cell_has_water(Ptr<_>) -> bool))
        .frame()
        .inputs(&[Input::Of(&[0, 2, 0xfd, 0xff, 0x0201])])
        .setup(|e, case| {
            frame_world(e);
            let cell = block(e, 0x28, &[0x5555_5555; 10]);
            e.mem.set_u32(cell + 0x24, case.word(0));
            vec![cell]
        })
        .run()
        .assert_same();
}

// ---- The getters ----

#[test]
fn frame_getters() {
    // The one-word getters over a block of the case's word.
    let words_of = |e: &mut Engine, case: &Case| {
        frame_world(e);
        vec![block(e, 0x200, &[case.word(0); 0x80])]
    };
    Diff::new(entry!(0x0082_5c00, frame::word_at_14(Ptr<_>) -> u32))
        .frame()
        .inputs(&[Input::Word])
        .setup(words_of)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_6c90, frame::word_at_f8(Ptr<_>) -> u32))
        .frame()
        .inputs(&[Input::Word])
        .setup(words_of)
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_85e0, frame::held_at_8(Ptr<_>) -> u32))
        .frame()
        .inputs(&[Input::Word])
        .setup(words_of)
        .run()
        .assert_same();
    Diff::new(entry!(0x0089_1170, frame::member_at_20(Ptr<_>) -> u32))
        .frame()
        .inputs(&[Input::Word])
        .setup(words_of)
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_6bb0, frame::member_at_14(Ptr<_>) -> Ptr<_>))
        .frame()
        .inputs(&[Input::Word])
        .setup(words_of)
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_8b20, frame::zero_vector() -> Ptr<_>))
        .frame()
        .setup(|e, _| {
            frame_world(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn frame_field_of_view() {
    // The float at +0x670, the special values included.
    Diff::new(entry!(0x0071_0ab0, frame::float_at_670(Ptr<_>) -> f32))
        .frame()
        .inputs(&[Input::F32])
        .setup(|e, case| {
            frame_world(e);
            let player = e.mem.alloc(0x680);
            e.mem.set_u32(player + 0x670, bits(case, 0));
            vec![player]
        })
        .run()
        .assert_same();
}

// ---- The counted pointers ----

/// The held object by the case's word 0: none, the one assigned, its last reference (it deletes
/// itself through slot +4) or one with more; the one assigned by word 1: none or an object.
fn held_and_new(e: &mut Engine, case: &Case) -> (u32, u32) {
    frame_world(e);
    let new = if case.word(1) == 1 { counted(e, 2) } else { 0 };
    let held = match case.word(0) {
        1 => new,
        2 => counted(e, 1),
        3 => counted(e, 5),
        _ => 0,
    };
    (held, new)
}

const HELD_INPUTS: [Input; 2] = [Input::Of(&[0, 1, 2, 3]), Input::Flag];

#[test]
fn frame_pointer_stores() {
    Diff::new(entry!(0x004d_c540, frame::assign_at_8(Ptr<_>, Ptr<_>)))
        .frame()
        .inputs(&HELD_INPUTS)
        .setup(|e, case| {
            let (held, new) = held_and_new(e, case);
            vec![block(e, 0xc, &[0x5555_5555, 0x6666_6666, held]), new]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_0fd0, frame::set_accumulator(Ptr<_>, Ptr<_>)))
        .frame()
        .inputs(&HELD_INPUTS)
        .setup(|e, case| {
            let (held, new) = held_and_new(e, case);
            let process = object(e, 0xd0);
            e.mem.set_u32(process + 0xc4, held);
            vec![process, new]
        })
        .run()
        .assert_same();
    // The other pointer's object: none or one (counted twice); the held one as above.
    Diff::new(entry!(
        0x00c4_6270,
        frame::pointer_assign_from(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .frame()
    .inputs(&HELD_INPUTS)
    .setup(|e, case| {
        let (held, new) = held_and_new(e, case);
        vec![block(e, 4, &[held]), block(e, 4, &[new])]
    })
    .run()
    .assert_same();
}

// ---- The destructors ----

#[test]
fn frame_culling_process_destructors() {
    Diff::new(entry!(0x00a6_93e0, frame::culling_process_base(Ptr<_>)))
        .frame()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            frame_world(e);
            vec![block(e, 8, &[case.word(0), 0x6666_6666])]
        })
        .run()
        .assert_same();
    // The accumulator: none, its last reference or one with more.
    Diff::new(entry!(0x004a_0f60, frame::culling_process_destruct(Ptr<_>)))
        .frame()
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, case| {
            frame_world(e);
            let process = object(e, 0xd0);
            let held = match case.word(0) {
                0 => 0,
                n => counted(e, n),
            };
            e.mem.set_u32(process + 0xc4, held);
            vec![process]
        })
        .run()
        .assert_same();
}

#[test]
fn frame_float_array_destruct() {
    // No buffer, or one with three of eight floats.
    Diff::new(entry!(0x006d_b720, frame::float_array_destruct(Ptr<_>)))
        .frame()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            frame_world(e);
            let buffer = if case.word(0) == 1 {
                e.mem.alloc(0x20)
            } else {
                0
            };
            vec![block(e, 0x10, &[0x5555_5555, buffer, 3, 8])]
        })
        .run()
        .assert_same();
}

// ---- The renderer and the camera ----

/// A renderer whose target is there or not (word 0), whose buffer is there or not (word 1), the
/// buffer's width and height the case's words 2 and 3.
fn renderer_words(e: &mut Engine, case: &Case) -> Vec<u32> {
    frame_world(e);
    let renderer = object(e, 0x50);
    if case.word(0) == 1 {
        let target = object(e, 0x50);
        e.mem.set_u32(renderer + 0x20, target);
        if case.word(1) == 1 {
            let buffer = block(
                e,
                0x10,
                &[0x5555_5555, 0x6666_6666, case.word(2), case.word(3)],
            );
            e.mem.set_u32(target + 0x24, buffer);
        }
    }
    vec![renderer]
}

const RENDERER_INPUTS: [Input; 4] = [Input::Flag, Input::Flag, Input::Word, Input::Word];

#[test]
fn frame_renderer_size() {
    Diff::new(entry!(0x004d_ee10, frame::renderer_width(Ptr<_>) -> u32))
        .frame()
        .inputs(&RENDERER_INPUTS)
        .setup(renderer_words)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_ee70, frame::renderer_height(Ptr<_>) -> u32))
        .frame()
        .inputs(&RENDERER_INPUTS)
        .setup(renderer_words)
        .run()
        .assert_same();
}

#[test]
fn frame_set_viewport() {
    Diff::new(entry!(0x0071_2e60, frame::set_viewport(Ptr<_>, Ptr<_>)))
        .frame()
        .inputs(&[Input::Word, Input::F32])
        .setup(|e, case| {
            frame_world(e);
            let camera = block(e, 0x120, &[0x5555_5555; 0x48]);
            let rect = block(e, 0x10, &[case.word(0), bits(case, 1), !case.word(0), ONE]);
            vec![camera, rect]
        })
        .run()
        .assert_same();
}

#[test]
fn frame_render_target_group() {
    // A null texture; its object none, of the indexed kind or another; the object's index 0 to 2.
    Diff::new(entry!(
        0x00b6_b260,
        frame::render_target_group(Ptr<_>) -> u32
    ))
    .frame()
    .inputs(&[Input::Of(&[1, 0, 2, 3]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        frame_world(e);
        if case.word(0) == 0 {
            return vec![0];
        }
        let texture = block(
            e,
            0x40,
            &[0x5555_5555, 0, 0x0a00_0000, 0x0a00_0001, 0x0a00_0002],
        );
        if case.word(0) != 1 {
            let kind = if case.word(0) == 2 {
                INDEXED_TARGET_RTTI
            } else {
                0x0127_0000
            };
            let o = object(e, 0x50);
            e.mem.set_u32(o + 0x48, case.word(1));
            e.mem.set_u32(o + 0x4c, kind);
            e.mem.set_u32(texture + 0x30, o);
        }
        vec![texture]
    })
    .run()
    .assert_same();
}

// ---- The image space textures ----

/// An image space texture: the rendered byte (+1, word 0), the borrowed byte (+2, word 1) and the
/// held texture (+4, word 2: none, its last reference or one with more); the filter and clamp modes
/// marked.
fn image_texture_words(e: &mut Engine, case: &Case) -> Vec<u32> {
    frame_world(e);
    let held = match case.word(2) {
        0 => 0,
        n => counted(e, n),
    };
    let t = block(e, 0x10, &[0, held, 0x0f00_0001, 0x0c00_0002]);
    e.mem.set_u8(t, 0x77);
    e.mem.set_u8(t + 1, case.word(0) as u8);
    e.mem.set_u8(t + 2, case.word(1) as u8);
    vec![t]
}

const IMAGE_TEXTURE_INPUTS: [Input; 3] = [
    Input::Of(&[0, 1, 0x80]),
    Input::Of(&[0, 1, 0x80]),
    Input::Of(&[0, 1, 2]),
];

#[test]
fn frame_image_space_texture() {
    Diff::new(entry!(
        0x00ba_3770,
        frame::rendered_texture_of(Ptr<_>) -> u32
    ))
    .frame()
    .inputs(&IMAGE_TEXTURE_INPUTS)
    .setup(image_texture_words)
    .run()
    .assert_same();
    Diff::new(entry!(0x00ba_39a0, frame::return_rendered_texture(Ptr<_>)))
        .frame()
        .inputs(&IMAGE_TEXTURE_INPUTS)
        .setup(image_texture_words)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00ba_3a00,
        frame::image_space_texture_destruct(Ptr<_>)
    ))
    .frame()
    .inputs(&IMAGE_TEXTURE_INPUTS)
    .setup(image_texture_words)
    .run()
    .assert_same();
    // The held texture as [`held_and_new`] has it, the new one none or an object.
    Diff::new(entry!(0x00ba_37a0, frame::set_texture(Ptr<_>, u32)))
        .frame()
        .inputs(&HELD_INPUTS)
        .setup(|e, case| {
            let (held, new) = held_and_new(e, case);
            let t = block(e, 0x10, &[0, held, 0x0f00_0001, 0x0c00_0002]);
            vec![t, new]
        })
        .run()
        .assert_same();
}

/// An array of counted textures (vtable, elements at +4, 16-bit size at +0xa and count at +0xc) of
/// size word 0 (0 to 3) with slot 1 null and the others set, its count the non-null slots.
fn texture_array(e: &mut Engine, size: u32) -> u32 {
    let elements = block(e, 0x40, &[0x0d00_0000, 0, 0x0d00_0002]);
    let a = block(e, 0x10, &[0x5555_5555, elements, 0, 0]);
    let count = (0..size).filter(|&i| i != 1).count() as u16;
    e.mem.set_u16(a + 0xa, size as u16);
    e.mem.set_u16(a + 0xc, count);
    a
}

#[test]
fn frame_texture_array_set_at() {
    // The size 0 to 3; the index 0 to 4 (slot 1 null, the others set within the size); the word
    // stored null or not.
    Diff::new(entry!(
        0x00ba_3aa0,
        frame::texture_array_set_at(Ptr<_>, u32, Ptr<_>)
    ))
    .frame()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Flag,
    ])
    .setup(|e, case| {
        frame_world(e);
        let a = texture_array(e, case.word(0));
        let word = if case.word(2) == 1 { 0x0e00_0000 } else { 0 };
        vec![a, case.word(1), block(e, 4, &[word])]
    })
    .run()
    .assert_same();
    // The effect's textures at +0x28; the texture none or one (its camera stored); the camera.
    Diff::new(entry!(
        0x00ba_3cb0,
        frame::effect_set_texture(Ptr<_>, u32, u32, u32)
    ))
    .frame()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 4]),
        Input::Flag,
        Input::Word,
    ])
    .setup(|e, case| {
        frame_world(e);
        let a = texture_array(e, case.word(0));
        let effect = e.mem.alloc(0x40);
        for i in 0..4 {
            e.mem.set_u32(effect + 0x28 + 4 * i, e.mem.u32(a + 4 * i));
        }
        let texture = if case.word(2) == 1 {
            block(e, 0x10, &[0x5555_5555, 1, 0x6666_6666])
        } else {
            0
        };
        vec![effect, case.word(1), texture, case.word(3)]
    })
    .run()
    .assert_same();
}

// ---- The world space's terrain manager ----

/// A world space (`TESWorldSpace`, 0xec bytes): its terrain manager (+0x3c) marked, its parent use
/// flags (+0x4e) and its parent (+0x70).
fn world_space(e: &mut Engine, mark: u32, flags: u32, parent: u32) -> u32 {
    let w = block(e, 0xec, &[]);
    e.mem.set_u32(w + 0x3c, 0x0700_0000 + mark);
    e.mem.set_u16(w + 0x4e, flags as u16);
    e.mem.set_u32(w + 0x70, parent);
    w
}

#[test]
fn frame_parent_using() {
    // With a parent or not; the flags none, bit 0, bit 1, all six or all but them; which value
    // 0, 1, 5, 6 or -1.
    Diff::new(entry!(0x0058_6390, frame::parent_using(Ptr<_>, i32) -> u32))
        .frame()
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, 1, 2, 0x3f, 0xffc0]),
            Input::Of(&[1, 0, 5, 6, 0xffff_ffff]),
        ])
        .setup(|e, case| {
            frame_world(e);
            let parent = if case.word(0) == 1 {
                world_space(e, 1, 0, 0)
            } else {
                0
            };
            vec![world_space(e, 0, case.word(1), parent), case.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn frame_terrain_manager() {
    // Three world spaces up a chain: whether the first uses its parent's terrain (bit 1) and has a
    // parent, and the same for the second; the third has none.
    Diff::new(entry!(0x0058_6170, frame::terrain_manager(Ptr<_>) -> u32))
        .frame()
        .inputs(&[
            Input::Of(&[0, 2, 0xfffd]),
            Input::Flag,
            Input::Of(&[0, 2]),
            Input::Flag,
        ])
        .setup(|e, case| {
            frame_world(e);
            let w2 = world_space(e, 2, 0x3f, 0);
            let w1 = world_space(e, 1, case.word(2), if case.word(3) == 1 { w2 } else { 0 });
            let w0 = world_space(e, 0, case.word(0), if case.word(1) == 1 { w1 } else { 0 });
            vec![w0]
        })
        .run()
        .assert_same();
}

// ---- The guard ----

/// Batch 11's bodies with their sizes (Ghidra): the family's new members. None is answered in place
/// beyond them (the counts' inlined steps call no body).
const BATCH11_BODIES: &[(u32, u32)] = &[
    (0x0057_cbe0, 0x29),
    (0x0045_18e0, 0x18),
    (0x0082_5c00, 0x11),
    (0x0045_8b20, 0xa),
    (0x00a6_93e0, 7),
    (0x0047_6c90, 0x14),
    (0x004d_c540, 0x1c),
    (0x0055_85e0, 0x16),
    (0x006d_b720, 0x1e),
    (0x004a_4460, 0x3a),
    (0x0082_2510, 0x1a),
    (0x004a_0fd0, 0x1f),
    (0x004a_0f60, 0x62),
    (0x004d_ee70, 0x51),
    (0x004d_ee10, 0x51),
    (0x00c4_6270, 0x73),
    (0x00b6_b260, 0x36),
    (0x00ba_3770, 0xd),
    (0x00ba_37a0, 0x46),
    (0x00ba_3cb0, 0x27),
    (0x00ba_3aa0, 0x69),
    (0x00ba_39a0, 0x55),
    (0x00ba_3a00, 0x99),
    (0x0058_6170, 0x32),
    (0x0058_6390, 0x33),
    (0x0089_1170, 0x11),
    (0x0071_2e60, 0x2f),
    (0x0071_0ab0, 0x14),
    (0x007d_6bb0, 0x11),
];

/// None of batch 11's bodies holds an extender's wrap or site or is overridable (`all_wraps`,
/// `all_sites`, `overridable.tsv`), and each is a member of the scene family.
#[test]
fn frame_bodies_are_not_wrapped() {
    use engine_core::extend::{all_sites, all_wraps};
    let wrapped: Vec<u32> = all_wraps().map(|w| w.addr).collect();
    let sites: Vec<u32> = all_sites().map(|s| s.addr).collect();
    let overridable: Vec<u32> = include_str!("../../../engine-core/data/overridable.tsv")
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .filter_map(|l| u32::from_str_radix(l.split('\t').next().unwrap_or_default(), 16).ok())
        .collect();
    let members: Vec<u32> = (engine_typed::scene::SCENE.funcs)()
        .iter()
        .map(|&(addr, _)| addr)
        .collect();
    for &(body, size) in BATCH11_BODIES {
        let inside = |x: u32| (body..body + size).contains(&x);
        assert!(!wrapped.iter().any(|&w| inside(w)), "{body:08x} is wrapped");
        assert!(!sites.iter().any(|&s| inside(s)), "{body:08x} holds a site");
        assert!(
            !overridable.iter().any(|&o| inside(o)),
            "{body:08x} is overridable"
        );
        assert!(members.contains(&body), "{body:08x} is not a scene member");
    }
}
