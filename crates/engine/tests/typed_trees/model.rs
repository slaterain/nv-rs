//! `BSTreeModel`.

use super::geometry::{billboard_callees, calls, count};
use super::speed_tree::*;
use super::*;
use engine_core::typed::diff::Case;
use engine_typed::scene::tree_model;

const SPEED_TREE_DESTRUCT: u32 = 0x00b0_3b30;

#[test]
fn model_delete_speed_tree() {
    Diff::new(entry!(0x0066_6910, tree_model::delete_speed_tree(Ptr, u32) -> Ptr))
        .trees()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 0x100])])
        .setup(|e, case| {
            world(e);
            stand_in(e, SPEED_TREE_DESTRUCT, 1, |_, _| Ret::default());
            vec![dirty(e, 0xa0), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn model_is_instance() {
    Diff::new(entry!(0x0066_6f00, tree_model::is_instance(Ptr<_>) -> bool))
        .trees()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 0x102, 0x8000_0002])])
        .setup(|e, case| {
            world(e);
            let model = dirty(e, 0x50);
            e.mem.set_u32(model + 8, case.word(0));
            vec![model]
        })
        .run()
        .assert_same();
}

/// Four counted pointers, the second null, the third one's object on its last reference, behind a
/// count.
fn pointer_array(e: &mut Engine, count: u32) -> u32 {
    let block = dirty(e, 0x14);
    e.mem.set_u32(block, count);
    for (i, references) in [2, 0, 1, 3].into_iter().enumerate() {
        let object = if references == 0 {
            0
        } else {
            counted(e, references)
        };
        e.mem.set_u32(block + 4 + 4 * i as u32, object);
    }
    block + 4
}

#[test]
fn model_delete_pointer_array() {
    Diff::new(entry!(0x0066_7120, tree_model::delete_pointer_array(Ptr, u32) -> Ptr))
        .trees()
        .inputs(&[Input::Of(&[3, 0, 1, 2, 4]), Input::Of(&[4, 0, 1, 3])])
        .setup(|e, case| {
            world(e);
            vec![pointer_array(e, case.word(1)), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn model_construct_pointer() {
    Diff::new(entry!(0x0066_94e0, tree_model::construct_pointer(Ptr) -> Ptr))
        .trees()
        .setup(|e, _| {
            world(e);
            vec![dirty(e, 8)]
        })
        .run()
        .assert_same();
}

#[test]
fn model_create_alpha_property() {
    Diff::new(entry!(0x0066_98f0, tree_model::create_alpha_property() -> Ptr))
        .trees()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            world(e);
            if case.word(0) == 0 {
                crate::ni_allocate(e, |_, _| Ret::default());
            }
            stand_in(e, 0x0043_91c0, 1, |_, a| (a[0] + 0x40).into_ret());
            for setter in [0x0049_ed90, 0x0043_93c0, 0x0043_93e0, 0x0094_db80] {
                stand_in(e, setter, 2, |_, _| Ret::default());
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn model_rigid_body() {
    Diff::new(entry!(0x0066_a630, tree_model::rigid_body(Ptr<_>) -> u32))
        .trees()
        .inputs(&[Input::Of(&[0x1234_5678, 0])])
        .setup(|e, case| {
            world(e);
            let model = dirty(e, 0x50);
            e.mem.set_u32(model + 0x38, case.word(0));
            vec![model]
        })
        .run()
        .assert_same();
}

/// A model that holds everything: each array and pointer its own, some on their last reference. With
/// `full` 0 it holds nothing.
fn full_model(e: &mut Engine, full: u32) -> u32 {
    world(e);
    e.map(0x011f_4000, 0x1000);
    stand_in(e, SPEED_TREE_DESTRUCT, 1, |_, _| Ret::default());
    let model = model(e, 0);
    if full == 0 {
        return model;
    }
    let tree = dirty(e, 0xa0);
    e.mem.set_u32(model + MODEL_TREE, tree);
    for at in [
        MODEL_BRANCH_DATA,
        MODEL_LEAF_DATA,
        MODEL_BRANCH_PROPERTIES,
        MODEL_LEAF_PROPERTIES,
    ] {
        let array = pointer_array(e, 4);
        e.mem.set_u32(model + at, array);
    }
    for (references, at) in (1..).zip([
        0x10,
        MODEL_BILLBOARD,
        MODEL_LEAF_SHADER_DATA,
        MODEL_BRANCH_TEXTURES,
        MODEL_FROND_TEXTURE,
        MODEL_BILLBOARD_TEXTURES,
        MODEL_BODY,
    ]) {
        let held = counted(e, 1 + references % 3);
        e.mem.set_u32(model + at, held);
    }
    model
}

#[test]
fn model_destructors() {
    Diff::new(entry!(0x0066_6800, tree_model::destruct(Ptr<_>)))
        .trees()
        .inputs(&[Input::Flag])
        .setup(|e, case| vec![full_model(e, case.word(0))])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0066_67d0,
        tree_model::delete(Ptr<_>, u32) -> Ptr<_>
    ))
    .trees()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3, 0x100])])
    .setup(|e, case| vec![full_model(e, case.word(0)), case.word(1)])
    .run()
    .assert_same();
}

#[test]
fn model_clear() {
    Diff::new(entry!(0x0066_6fc0, tree_model::clear(Ptr<_>)))
        .trees()
        // A model of each type with everything or nothing.
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let model = full_model(e, case.word(0));
            e.mem.set_u32(model + 8, case.word(1));
            vec![model]
        })
        .run()
        .assert_same();
}

#[test]
fn model_clear_reaches_its_branches() {
    for (full, arrays) in [(1, 4), (0, 0)] {
        let setup = |e: &mut Engine, _: &Case| vec![full_model(e, full)];
        let (made, e) = calls(0x0066_6fc0, setup, &[]);
        assert_eq!(count(&made, 0x0066_7120), arrays);
        assert_eq!(count(&made, 0x0066_b0d0), 6);
        let model = setup(&mut Engine::new(), &Case(vec![]))[0];
        assert!((MODEL_BRANCH_DATA..=MODEL_BODY)
            .step_by(4)
            .all(|at| e.mem.u32(model + at) == 0));
    }
}

/// The settings that force a value, in the order the model asks them.
const FORCE_BRANCH_DIMMING: u32 = 0x011d_5db8;
const FORCE_LEAF_DIMMING: u32 = 0x011d_5d24;
const FORCE_CURVE_SCALAR: u32 = 0x011d_5d14;
const FORCE_MIN_BUD_ANGLE: u32 = 0x011d_5c9c;
const FORCE_MAX_BUD_ANGLE: u32 = 0x011d_5c80;
const SETTINGS: [u32; 5] = [
    FORCE_BRANCH_DIMMING,
    FORCE_LEAF_DIMMING,
    FORCE_CURVE_SCALAR,
    FORCE_MIN_BUD_ANGLE,
    FORCE_MAX_BUD_ANGLE,
];

trait Settings {
    /// Runs with each setting a float of its own.
    fn settings(self) -> Diff;
}

impl Settings for Diff {
    fn settings(self) -> Diff {
        self.trees()
            .inputs(&[Input::F32; 5])
            .max_cases(1)
            .float_sweep(FLOAT_SWEEP)
            .setup(|e, case| {
                world(e);
                for (i, setting) in SETTINGS.into_iter().enumerate() {
                    e.mem.set_u32(setting + 4, case.f32(i).to_bits());
                }
                vec![]
            })
    }
}

#[test]
fn model_settings() {
    Diff::new(entry!(0x0066_6f20, tree_model::forced_curve_scalar() -> f32))
        .settings()
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_6f40, tree_model::forced_branch_dimming() -> f32))
        .settings()
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_6f60, tree_model::forced_leaf_dimming() -> f32))
        .settings()
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_6f80, tree_model::forced_min_bud_angle() -> f32))
        .settings()
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_6fa0, tree_model::forced_max_bud_angle() -> f32))
        .settings()
        .run()
        .assert_same();
}

/// A model without textures, whose settings force the floats `forced` (their bits) and whose form
/// answers `values`, all in the order of [`SETTINGS`].
fn base_setup(e: &mut Engine, forced: [u32; 5], values: [f64; 5], leaf: &[u8]) -> (u32, u32) {
    tree_world(e);
    for (setting, bits) in SETTINGS.into_iter().zip(forced) {
        e.mem.set_u32(setting + 4, bits);
    }
    constructor(e, 0x0051_d0d0, 1, 0x38);
    stand_in(e, 0x00b4_f5e0, 0, |e, a| {
        let mut name = e.mem.cstr(a[1]);
        name.extend(e.mem.cstr(a[2]));
        name.push(b'0' + a[3] as u8);
        e.mem.set_cstr(a[0], &name);
        Ret::default()
    });
    stand_in(e, 0x0045_68c0, 1, |e, a| {
        let made = object(e, 0x20, 1);
        e.mem.set_u32(a[2], made);
        log(e, 0x0045_68c0, a[3]);
        log(e, 0x0045_68c0, a[4]);
        Ret::default()
    });
    stand_in(e, 0x0051_c3b0, 1, |e, a| {
        e.mem
            .set_cstr(a[1], b"Textures\\Trees\\Billboards\\Tree.dds");
        Ret::default()
    });
    e.mem.set_u32(0x011d_ea10, 0x7e50_0000);
    let tree = speed_tree(e, 1, 1, &[b"Leaf.tga"]);
    let [branch, leaf_dimming, curve, least, most] = values;
    let values = [curve, least, most, branch, leaf_dimming, 1.3, 2.9];
    (model(e, tree), form(e, values, leaf, b"Tree.spt"))
}

const DEFAULTS: [u32; 5] = [0xbf80_0000; 5];
const BASE_VALUES: [f64; 5] = [0.35, 0.6, 0.7, 12.1, 48.3];

#[test]
fn model_apply_base_object() {
    Diff::new(entry!(
        0x0066_6940,
        tree_model::apply_base_object(Ptr<_>, Ptr)
    ))
    .trees()
    .inputs(&[
        // Everything there, no form, no tree, an instance, no texture set and no name.
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Of(&[0, MODEL_BRANCH_TEXTURES]),
        Input::Of(&[0, MODEL_FROND_TEXTURE]),
        Input::Of(&[0, MODEL_BILLBOARD_TEXTURES]),
    ])
    .setup(|e, case| {
        let leaf: &[u8] = if case.word(0) == 5 { b"" } else { b"Oak.dds" };
        let (model, form) = base_setup(e, DEFAULTS, BASE_VALUES, leaf);
        for i in 1..4 {
            if case.word(i) != 0 {
                let held = counted(e, 2);
                e.mem.set_u32(model + case.word(i), held);
            }
        }
        match case.word(0) {
            2 => e.mem.set_u32(model + MODEL_TREE, 0),
            3 => e.mem.set_u32(model + 8, 2),
            4 => fail_allocation(e, 0x38),
            _ => {}
        }
        vec![model, if case.word(0) == 1 { 0 } else { form }]
    })
    .run()
    .assert_same();
}

/// The forced and the form's values at once.
#[test]
fn model_apply_base_object_floats() {
    let inputs = [[Input::F32; 5], [Input::F64; 5]].concat();
    Diff::new(entry!(
        0x0066_6940,
        tree_model::apply_base_object(Ptr<_>, Ptr)
    ))
    .trees()
    .inputs(&inputs)
    .max_cases(1)
    .float_sweep(4 * FLOAT_SWEEP)
    .setup(|e, case| {
        let forced = [0, 1, 2, 3, 4].map(|i| case.f32(i).to_bits());
        let values = [5, 6, 7, 8, 9].map(|i| case.f64(i));
        let (model, form) = base_setup(e, forced, values, b"Oak.dds");
        vec![model, form]
    })
    .run()
    .assert_same();
}

/// The bud angles around their range and each other.
const ANGLES: &[u32] = &[
    0xbf80_0000, // -1
    0x0000_0000,
    0x8000_0001, // the next below 0
    0x41f0_0000, // 30
    0x41f0_0001,
    0x42b4_0000, // 90
    0x42b4_0001, // the next above
    0x7fc0_0000, // a NaN
    0x7f80_0001, // a signalling one
];

#[test]
fn model_apply_base_object_angles() {
    let setup = |e: &mut Engine, case: &Case| {
        let angle = |i: usize| f64::from(f32::from_bits(case.word(i)));
        let mut forced = DEFAULTS;
        (forced[3], forced[4]) = (case.word(0), case.word(1));
        let mut values = BASE_VALUES;
        (values[3], values[4]) = (angle(2), angle(3));
        let (model, form) = base_setup(e, forced, values, b"Oak.dds");
        for at in [
            MODEL_BRANCH_TEXTURES,
            MODEL_FROND_TEXTURE,
            MODEL_BILLBOARD_TEXTURES,
        ] {
            let held = counted(e, 2);
            e.mem.set_u32(model + at, held);
        }
        vec![model, form]
    };
    // Every pair of forced angles with a good and a bad pair of the form's, and the other way round.
    for inputs in [
        [
            Input::Of(ANGLES),
            Input::Of(ANGLES),
            Input::Of(&[0x41f0_0000, 0x42b4_0001]),
            Input::Of(&[0x42b4_0000]),
        ],
        [
            Input::Of(&[0xbf80_0000]),
            Input::Of(&[0x41f0_0000]),
            Input::Of(ANGLES),
            Input::Of(ANGLES),
        ],
    ] {
        Diff::new(entry!(
            0x0066_6940,
            tree_model::apply_base_object(Ptr<_>, Ptr)
        ))
        .trees()
        .inputs(&inputs)
        .setup(setup)
        .run()
        .assert_same();
    }
}

/// How often the form is asked for an angle and the SpeedTree given one.
#[test]
fn model_apply_base_object_reaches_its_branches() {
    const NAN: u32 = 0x7fc0_0000;
    let half = 0.5f32.to_bits();
    let two = 2.0f32.to_bits();
    for (forced, values, asked, given) in [
        // The defaults leave every value to the form.
        (DEFAULTS, BASE_VALUES, [1; 5], [1; 4]),
        ([half; 5], BASE_VALUES, [0; 5], [1; 4]),
        // A NaN asks nobody and is given to nobody.
        ([NAN; 5], BASE_VALUES, [0; 5], [0; 4]),
        (
            [two, two, two, two, half],
            BASE_VALUES,
            [1, 1, 0, 1, 1],
            [1; 4],
        ),
        (DEFAULTS, [-1.0; 5], [1; 5], [0; 4]),
        (DEFAULTS, [1.5, 1.5, 0.5, 91.0, 92.0], [1; 5], [0; 4]),
        (DEFAULTS, [0.5, 0.5, 0.5, 40.0, 30.0], [1; 5], [1, 1, 0, 0]),
    ] {
        let setup = |e: &mut Engine, _: &Case| {
            let (model, form) = base_setup(e, forced, values, b"Oak.dds");
            vec![model, form]
        };
        let (made, _) = calls(0x0066_6940, setup, &[]);
        let slots =
            [0x1ac, 0x1b4, 0x194, 0x19c, 0x1a4].map(|slot| count(&made, 0x00ff_7000 + slot));
        assert_eq!(slots, asked, "{forced:x?} {values:?}");
        let setters =
            [0x00b0_7390, 0x00b0_73c0, 0x00b0_7490, 0x00b0_74c0].map(|at| count(&made, at));
        assert_eq!(setters, given, "{forced:x?} {values:?}");
    }
}

/// The texture paths the model asks for.
#[test]
fn model_apply_base_object_names_the_textures() {
    let mut e = Engine::new();
    let (model, form) = base_setup(&mut e, DEFAULTS, BASE_VALUES, b"Oak.dds");
    let names = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let seen = names.clone();
    e.register_double(0x0045_68c0, move |e, a| {
        seen.lock().unwrap().push((9, e.mem.cstr(a[1])));
        Ret::default()
    });
    // The fixture's objects bring their own stand-in for the slot.
    let set = object(&mut e, 0x38, 0);
    e.register_double(0x0051_d0d0, move |_, _| set.into_ret());
    let seen = names.clone();
    e.register_double(0x00ff_6094, move |e, a| {
        seen.lock().unwrap().push((a[1], e.mem.cstr(a[2])));
        Ret::default()
    });
    e.call(0x0066_6940, &[model, form]);
    let names: Vec<(u32, String)> = names
        .lock()
        .unwrap()
        .iter()
        .map(|(index, name)| (*index, String::from_utf8_lossy(name).into_owned()))
        .collect();
    let expected = [
        (0, "Textures\\Trees\\Branches\\Bark01.dds"),
        (1, "Textures\\Trees\\Branches\\Bark01.dds_n1"),
        (9, "Textures\\Trees\\Leaves\\Oak.dds"),
        (0, "Textures\\Trees\\Billboards\\Tree.dds"),
    ]
    .map(|(index, name)| (index, name.to_owned()));
    assert_eq!(names, expected);
}

const NO_TREE: u32 = 1;
const INSTANCE: u32 = 2;
const NO_BILLBOARD: u32 = 3;
const NO_FILE: u32 = 4;
const NOT_LOADED: u32 = 5;
const NO_OBJECT: u32 = 6;
const TWO_OBJECTS: u32 = 7;
/// The file's object is no `NiAVObject`, and it is null.
const OTHER_KIND: u32 = 8;
const NULL_OBJECT: u32 = 9;
const NO_COLLISION: u32 = 10;
const NO_BODY: u32 = 11;
const CREATE_CASES: &[u32] = &[
    0,
    NO_TREE,
    INSTANCE,
    NO_BILLBOARD,
    NO_FILE,
    NOT_LOADED,
    NO_OBJECT,
    TWO_OBJECTS,
    OTHER_KIND,
    NULL_OBJECT,
    NO_COLLISION,
    NO_BODY,
];
const PATHS: [&[u8]; 4] = [b"Shrub\\Oak01.spt", b"a.spt", b".spt", b""];
const CREATE_TREE_BODY: u32 = 0x00c8_1380;

fn create_setup(e: &mut Engine, case: u32, path: u32, height: u32, width: u32) -> Vec<u32> {
    tree_world(e);
    geometry::constructors(e);
    billboard_callees(e, 0, 1);
    let tree = speed_tree(e, 1, 1, &[b"Leaf.tga"]);
    let model = model(e, tree);
    let held = counted(e, 1);
    words(
        e,
        model + MODEL_BODY,
        &[held, 0.4f32.to_bits(), 5, 1, height, width],
    );
    match case {
        NO_TREE => e.mem.set_u32(model + MODEL_TREE, 0),
        INSTANCE => e.mem.set_u32(model + 8, 2),
        _ => {}
    }
    let form = form(e, FORM_VALUES, b"Leaf.dds", PATHS[path as usize]);
    stand_in(e, 0x0051_d250, 1, move |_, _| {
        // Only the low byte is the answer.
        (0x6b00 | u32::from(case != NO_BILLBOARD)).into_ret()
    });
    stand_in(e, 0x0043_cfd0, 0, |e, a| {
        e.mem.write(a[0], &[0x5d; 0x40]);
        a[0].into_ret()
    });
    // `FileFinder::Exist` (the game update family's) runs: the finder (`011f81dc`) is set and its
    // `Exist` (`00afe0d0`, the finder first) stands in.
    e.map(0x011f_8000, 0x1000);
    let finder = dirty(e, 4);
    e.mem.set_u32(0x011f_81dc, finder);
    stand_in(e, 0x00af_e0d0, 0, move |e, a| {
        for &word in &a[2..5] {
            log(e, 0x0045_6a20, word);
        }
        (if case == NO_FILE { 0 } else { 0x100u32 }).into_ret()
    });
    stand_in(e, 0x00c3_a8a0, 0, move |e, a| {
        log(e, 0x00c3_a8a0, a[2]);
        (0x6b00 | u32::from(case != NOT_LOADED)).into_ret()
    });
    stand_in(e, 0x0043_b1e0, 0, move |_, _| {
        match case {
            NO_OBJECT => 0u32,
            TWO_OBJECTS => 2,
            _ => 1,
        }
        .into_ret()
    });
    // The object's class derives from `NiAVObject`, or from something else.
    let rtti = dirty(e, 8);
    let base = if case == OTHER_KIND { 0 } else { 0x011f_4280 };
    e.mem.set_u32(rtti + 4, base);
    let loaded = object(e, 0x20, 1);
    let vtable = e.mem.u32(loaded);
    stand_in(e, 0x00ff_8008, 1, move |_, _| rtti.into_ret());
    e.mem.set_u32(vtable + 8, 0x00ff_8008);
    stand_in(e, 0x0043_b200, 0, move |e, a| {
        log(e, 0x0043_b200, a[1]);
        (if case == NULL_OBJECT { 0 } else { loaded }).into_ret()
    });
    let collision = dirty(e, 0x20);
    stand_in(e, 0x004a_8b00, 1, move |_, a| {
        // A null object has no collision object either.
        (if case == NO_COLLISION || a[0] == 0 {
            0
        } else {
            collision
        })
        .into_ret()
    });
    let body = counted(e, 3);
    stand_in(e, 0x006f_a820, 1, move |_, _| {
        (if case == NO_BODY { 0 } else { body }).into_ret()
    });
    let own_body = counted(e, 0);
    stand_in(e, CREATE_TREE_BODY, 2, move |_, _| own_body.into_ret());
    stand_in(e, 0x0043_d090, 0, |_, _| Ret::default());
    vec![model, form]
}

#[test]
fn model_create_geometry() {
    Diff::new(entry!(
        0x0066_7190,
        tree_model::create_geometry(Ptr<_>, Ptr)
    ))
    .trees_crt_by_address()
    .inputs(&[
        Input::Of(CREATE_CASES),
        Input::Of(&[0, 1, 2, 3]),
        // 100, 64 and the next above.
        Input::Of(&[0x42c8_0000, 0x4280_0000, 0x4280_0001]),
    ])
    .setup(|e, case| {
        let width = 9.3f32.to_bits();
        let words = create_setup(e, case.word(0), case.word(1), case.word(2), width);
        asin_stand_in(e);
        words
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn model_create_geometry_trunk() {
    Diff::new(entry!(
        0x0066_7190,
        tree_model::create_geometry(Ptr<_>, Ptr)
    ))
    .trees_crt_by_address()
    .inputs(&[Input::F32, Input::F32])
    .max_cases(1)
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        let [height, width] = [0, 1].map(|i| case.f32(i).to_bits());
        let words = create_setup(e, NO_FILE, 0, height, width);
        asin_stand_in(e);
        words
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn model_create_geometry_reaches_its_branches() {
    let high = 100.0f32.to_bits();
    let low = 64.0f32.to_bits();
    for (case, height, expected) in [
        (0, high, [1, 1, 1, 1, 1, 0]),
        (NO_TREE, high, [0; 6]),
        (INSTANCE, high, [0; 6]),
        (NO_BILLBOARD, high, [1, 1, 0, 1, 1, 0]),
        (NO_FILE, high, [1, 1, 1, 0, 0, 1]),
        (NO_FILE, low, [1, 1, 1, 0, 0, 0]),
        (NO_FILE, f32::NAN.to_bits(), [1, 1, 1, 0, 0, 0]),
        (NOT_LOADED, high, [1, 1, 1, 0, 0, 1]),
        (NO_OBJECT, high, [1, 1, 1, 0, 0, 1]),
        (TWO_OBJECTS, high, [1, 1, 1, 0, 0, 1]),
        (OTHER_KIND, high, [1, 1, 1, 1, 0, 1]),
        (NULL_OBJECT, high, [1, 1, 1, 1, 0, 1]),
        (NO_COLLISION, high, [1, 1, 1, 1, 0, 1]),
        (NO_BODY, high, [1, 1, 1, 1, 1, 1]),
    ] {
        let setup = |e: &mut Engine, _: &Case| create_setup(e, case, 0, height, high);
        let (made, _) = calls(0x0066_7190, setup, &[]);
        let counts = [
            0x0066_7470,
            0x0066_8500,
            0x0066_9500,
            0x004a_8b00,
            0x006f_a820,
            CREATE_TREE_BODY,
        ]
        .map(|at| count(&made, at));
        assert_eq!(counts, expected, "case {case}");
    }
}

/// The collision file of each path: the last four characters go when there are more than four.
#[test]
fn model_create_geometry_names_the_collision_file() {
    for (path, expected) in [
        (0, "Data\\Meshes\\TreesShrub\\Oak01.NIF"),
        (1, "Data\\Meshes\\Treesa.NIF"),
        (2, "Data\\Meshes\\Trees.spt.NIF"),
        (3, "Data\\Meshes\\Trees.NIF"),
    ] {
        let mut e = Engine::new();
        let words = create_setup(&mut e, 0, path, 0, 0);
        let asked = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let seen = asked.clone();
        e.register_double(0x0045_6a20, move |e, a| {
            *seen.lock().unwrap() = e.mem.cstr(a[0]);
            Ret::default()
        });
        e.call(0x0066_7190, &words);
        assert_eq!(String::from_utf8_lossy(&asked.lock().unwrap()), expected);
    }
}
