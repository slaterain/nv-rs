//! `BSTreeManager::CreateTree`, from the background-loaded trees, a kept model or a SpeedTree file.

use super::init::*;
use super::manager::*;
use super::*;
use engine_typed::forms::object;
use engine_typed::scene::tree_manager;

const TREES_SETTING: u32 = 0x011d_5cec;
/// The model's path length, which `0048cee0` (the forms family's) asks of the path string.
const MODEL_PATH_LENGTH: u32 = 0x0040_48e0;
const TREE_SEED: u32 = 0x0056_92d0;
const REFERENCE_SCALE: u32 = 0x0056_7400;
const NAME_CONSTRUCT: u32 = 0x0043_8170;
const NAME_DESTRUCT: u32 = 0x0043_81b0;
const SET_NAME: u32 = 0x00a5_b950;

trait Creating {
    fn creating(self) -> Diff;
}

impl Creating for Diff {
    fn creating(self) -> Diff {
        self.manager()
            .speed_trees()
            .local_at(FIND, 2, 4)
            .local_at(NAME_CONSTRUCT, 0, 4)
            .local_at(NAME_DESTRUCT, 0, 4)
            // The trees setting's reader, done in place.
            .ignore_calls(&[0x0040_8d60])
    }
}

/// Where a tree comes from, or why there is none.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Source {
    TreesOff,
    NoForm,
    NoPath,
    NotPresent,
    OtherForm,
    Background,
    NoModel,
    /// A new model from the form's file, and one whose file is missing.
    File,
    NoFile,
    /// A model that only its array holds, and one that another tree holds too.
    Kept,
    Instance,
    NoInstance,
    NoArt,
}
const SOURCES: [Source; 13] = [
    Source::TreesOff,
    Source::NoForm,
    Source::NoPath,
    Source::NotPresent,
    Source::OtherForm,
    Source::Background,
    Source::NoModel,
    Source::File,
    Source::NoFile,
    Source::Kept,
    Source::Instance,
    Source::NoInstance,
    Source::NoArt,
];

/// The functions behind the tree nodes' model getter and the form's setter of its tree.
const NODE_MODEL: u32 = 0x00ff_5300;
const TAKE_TREE: u32 = 0x00ff_5310;
const SET_TREE_SEED: u32 = 0x0056_9350;

/// A tree node whose model getter answers another model every time.
fn tree_node(e: &mut Engine) -> u32 {
    stand_in(e, NODE_MODEL, 1, |e, _| empty_model(e, 1).into_ret());
    let vtable = dirty(e, 0x104);
    e.mem.set_u32(vtable + 0x100, NODE_MODEL);
    let node = dirty(e, 0x10);
    e.mem.set_u32(node, vtable);
    node
}

fn create_world(e: &mut Engine, source: Source, has_reference: bool, scale: f32) -> Vec<u32> {
    let kept = base_model(e, FULL_BASE);
    let loading = match source {
        Source::NoPath => Loading::NoPath,
        Source::NoFile => Loading::NoFile,
        _ => Loading::Made,
    };
    let form = tree_form(e, loading);
    if matches!(source, Source::File | Source::NoFile) {
        tree_files(e, loading, 4, SIZES);
    }
    if source == Source::TreesOff {
        e.mem.set_u8(TREES_SETTING, 0);
    }
    stand_in(e, MODEL_PATH_LENGTH, 1, move |_, _| {
        u32::from(source != Source::NotPresent).into_ret()
    });

    // The model comes from the singleton, the background-loaded tree from `this`.
    let found = (source == Source::Background).then(|| tree_node(e));
    let background = tree_map(e, found);
    let this = manager(e);
    e.mem.set_u32(this + 0x1c, background);
    let singleton = manager(e);
    e.mem.set_u32(singleton + 0x1c, background);
    let is_shared = matches!(source, Source::Instance | Source::NoInstance);
    e.mem.set_u32(kept + 4, if is_shared { 2 } else { 1 });
    let is_new = matches!(source, Source::NoModel | Source::File | Source::NoFile);
    let array = model_array(e, if is_new { 0 } else { kept });
    model_map(e, singleton, 2, &[(form, array)]);
    match source {
        Source::NoModel => no_block_of(e, 0x50),
        Source::NoInstance => no_block_of(e, 0xa0),
        _ => {}
    }

    let reference = dirty(e, 0x30);
    let base = if source == Source::OtherForm {
        form + 4
    } else {
        form
    };
    e.mem.set_u32(reference + 0x20, base);
    stand_in(e, TREE_SEED, 1, |_, _| 0x0000_731a.into_ret());
    stand_in(e, REFERENCE_SCALE, 1, move |_, _| {
        (f64::from(scale) * 1.000_000_1).into_ret()
    });
    stand_in(e, CREATE_ART, 2, move |e, _| {
        if source == Source::NoArt {
            0
        } else {
            tree_node(e)
        }
        .into_ret()
    });
    let name = dirty(e, 8);
    stand_in(e, NAME_CONSTRUCT, 2, move |e, a| {
        e.mem.set_u32(a[0], 0x0555_4444);
        name.into_ret()
    });
    stand_ins(e, &[(SET_NAME, 2), (NAME_DESTRUCT, 1)]);
    vec![
        this,
        if has_reference { reference } else { 0 },
        if source == Source::NoForm { 0 } else { form },
    ]
}

#[test]
fn create_tree() {
    Diff::new(entry!(
        0x0066_4f50,
        tree_manager::create_tree(Ptr<_>, u32, u32) -> u32
    ))
    .creating()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]),
        Input::Flag,
        Input::F32Swept(0x3eaa_aaab),
    ])
    .float_sweep(FLOAT_SWEEP)
    .setup(|e, case| {
        let source = SOURCES[case.word(0) as usize];
        create_world(e, source, case.word(1) != 0, case.f32(2))
    })
    .run()
    .assert_same();
}

#[test]
fn create_tree_reaches() {
    for source in SOURCES {
        for has_reference in [false, true] {
            let (e, _, result) =
                translated(0x0066_4f50, |e| create_world(e, source, has_reference, 0.3));
            let reached = |at, words| calls(&e, at, words) > 0;
            let without_art = [
                Source::TreesOff,
                Source::NoForm,
                Source::NoPath,
                Source::NotPresent,
                Source::Background,
                Source::NoModel,
                Source::NoFile,
                Source::NoInstance,
            ];
            let is_other_form = source == Source::OtherForm && has_reference;
            let has_art = !without_art.contains(&source) && !is_other_form;
            assert_eq!(reached(CREATE_ART, 2), has_art, "{source:?}");
            assert_eq!(reached(SET_NAME, 2), has_art && source != Source::NoArt);
            assert_eq!(reached(REFERENCE_SCALE, 1), has_art && has_reference);
            if source == Source::Background {
                assert_ne!(result.u32(), 0);
            }
            assert_eq!(reached(CLONE, 1), source == Source::Instance);
            assert_eq!(reached(DELETE_MODEL, 2), source == Source::NoInstance);
        }
    }
}

/// The tree of a tree form (`0050f810`), from each source and without a manager.
#[derive(Clone, Copy, PartialEq, Debug)]
enum FormTree {
    From(Source),
    NoManager,
    NoNodeModel,
}
const FORM_TREES: [FormTree; 5] = [
    FormTree::From(Source::Kept),
    FormTree::From(Source::Background),
    FormTree::From(Source::NotPresent),
    FormTree::NoManager,
    FormTree::NoNodeModel,
];

fn form_world(e: &mut Engine, tree: FormTree, has_reference: bool, form_type: u32) -> Vec<u32> {
    let source = match tree {
        FormTree::From(source) => source,
        FormTree::NoManager | FormTree::NoNodeModel => Source::Kept,
    };
    let words = create_world(e, source, has_reference, 0.3);
    if tree == FormTree::NoManager {
        e.mem.set_u32(MANAGER, 0);
        no_block_of(e, 0x20);
    }
    if tree == FormTree::NoNodeModel {
        stand_in(e, CREATE_ART, 2, |e, _| {
            let node = tree_node(e);
            stand_in(e, NODE_MODEL, 1, |_, _| Ret::default());
            node.into_ret()
        });
    }
    stand_ins(e, &[(TAKE_TREE, 2), (SET_TREE_SEED, 2)]);
    let [reference, form] = [words[1], words[2]];
    let vtable = dirty(e, 0x184);
    e.mem.set_u32(vtable + 0x180, TAKE_TREE);
    e.mem.set_u32(form, vtable);
    e.mem.set_u8(form + 4, form_type as u8);
    vec![form, reference, 0x0bad_0003]
}

#[test]
fn create_tree_of_a_form() {
    Diff::new(entry!(0x0050_f810, object::type_25_result(u32, u32, u32) -> u32))
        .creating()
        // The form's type, read in place.
        .ignore_calls(&[0x0040_1170])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Flag,
            Input::Of(&[0x25, 0x24, 0x125]),
        ])
        .setup(|e, case| {
            let tree = FORM_TREES[case.word(0) as usize];
            form_world(e, tree, case.word(1) != 0, case.word(2))
        })
        .run()
        .assert_same();
}

#[test]
fn create_tree_of_a_form_reaches() {
    for tree in FORM_TREES {
        for has_reference in [false, true] {
            let (e, words, result) =
                translated(0x0050_f810, |e| form_world(e, tree, has_reference, 0x25));
            let none = [FormTree::From(Source::NotPresent), FormTree::NoManager];
            assert_eq!(result.u32() == 0, none.contains(&tree), "{tree:?}");
            assert_eq!(logged_words(&e, TAKE_TREE), [words[0], result.u32()]);
            let gives_seed =
                has_reference && !none.contains(&tree) && tree != FormTree::NoNodeModel;
            assert_eq!(calls(&e, SET_TREE_SEED, 2), u32::from(gives_seed));
        }
    }
}
