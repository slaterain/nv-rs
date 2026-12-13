//! `BSTreeManager` and the tree settings.

use super::*;
use engine_typed::scene::{tree_manager, trees};

/// The float settings' objects; a setting's value is at `+4`.
const NEAR_DISTANCE_BASE: u32 = 0x011d_5d64;
const FAR_DISTANCE_BASE: u32 = 0x011d_5d74;
const LOD_MULTIPLIER: u32 = 0x011f_9158;
const TREE_SIZE_CONVERSION: u32 = 0x011d_5d30;

/// The four settings, each a float of the case.
fn of_the_settings(diff: Diff) -> Diff {
    diff.trees()
        .inputs(&[Input::F32, Input::F32, Input::F32, Input::F32])
        .float_sweep(FLOAT_SWEEP)
        .setup(|e, case| {
            world(e);
            for (i, setting) in [
                NEAR_DISTANCE_BASE,
                FAR_DISTANCE_BASE,
                LOD_MULTIPLIER,
                TREE_SIZE_CONVERSION,
            ]
            .into_iter()
            .enumerate()
            {
                e.mem.set_u32(setting + 4, case.f32(i).to_bits());
            }
            vec![]
        })
}

#[test]
fn manager_distances() {
    Diff::new(entry!(0x0066_5570, tree_manager::near_distance() -> f32))
        .with(of_the_settings)
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_55a0, tree_manager::near_distance_base() -> f32))
        .with(of_the_settings)
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_55c0, tree_manager::far_distance() -> f32))
        .with(of_the_settings)
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_55f0, tree_manager::far_distance_base() -> f32))
        .with(of_the_settings)
        .run()
        .assert_same();
    Diff::new(entry!(0x0066_b0b0, tree_manager::tree_size_conversion() -> f32))
        .with(of_the_settings)
        .run()
        .assert_same();
}

pub(super) const MANAGER: u32 = 0x011d_5c48;
pub(super) const TES: u32 = 0x011d_ea10;
const SHADER_CANOPY_SHADOW: u32 = 0x011f_95e4;
const MODEL_MAP_VTABLE: u32 = 0x0106_6434;
const MODEL_MAP_BASE_VTABLE: u32 = 0x0106_64c4;
/// The settings `bForceFullLOD`, `iCanopyShadowScale` and `bEnableTrees`; a value is at `+4`.
const FORCE_FULL_LOD: u32 = 0x011d_5d00;
pub(super) const CANOPY_SHADOW_SCALE: u32 = 0x011d_5d98;
const TREES: u32 = 0x011d_5ce8;
const SHADER_CANOPY_SHADOW_SCALE: u32 = 0x011f_d890;

/// The functions behind the test's virtual slots.
pub(super) const FIND: u32 = 0x00ff_5100;
const INSERT: u32 = 0x00ff_5110;
const REMOVE: u32 = 0x00ff_5120;
const DELETE: u32 = 0x00ff_5130;

pub(super) const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;

pub(super) trait Managers {
    /// The families the manager and the models' initialisation reach.
    fn manager(self) -> Diff;
    /// [`Managers::manager`] with [`Trees::trees_crt_by_address`], for the tests that reach `asin`.
    fn manager_crt_by_address(self) -> Diff;
}

impl Managers for Diff {
    fn manager(self) -> Diff {
        manager_families(self.trees())
    }

    fn manager_crt_by_address(self) -> Diff {
        manager_families(self.trees_crt_by_address())
    }
}

fn manager_families(d: Diff) -> Diff {
    d.family_with_doubles(&pathing::PATHING)
        .family_with_doubles(&ai::AI)
        .family_with_doubles(&ai_queries::AI_QUERIES)
        .family_with_doubles(&save::SAVE)
        .family_with_doubles(&scripts::SCRIPTS)
        .family_with_doubles(&draw::DRAW)
        .family_with_doubles(&lockfree::LOCKFREE)
        // The heap context scopes' word is alone in a native frame.
        .local_at(0x0040_4eb0, 0, 4)
        .local_at(0x0040_4f00, 0, 4)
        .local_at(0x0040_4ee0, 0, 4)
        .local_at(0x0040_4f70, 0, 4)
}

/// How many times the stand-in at `at` was called with `words` logged words.
pub(super) fn calls(e: &Engine, at: u32, words: u32) -> u32 {
    let entries = e.mem.u32(LOG);
    let logged = (0..entries).filter(|n| e.mem.u32(LOG + 4 + 8 * n) == at);
    logged.count() as u32 / words
}

/// The words of every call to the stand-in at `at`, in order.
pub(super) fn logged_words(e: &Engine, at: u32) -> Vec<u32> {
    (0..e.mem.u32(LOG))
        .filter(|n| e.mem.u32(LOG + 4 + 8 * n) == at)
        .map(|n| e.mem.u32(LOG + 8 + 8 * n))
        .collect()
}

/// The translation of `address` run once on what `setup` makes.
pub(super) fn translated(
    address: u32,
    setup: impl FnOnce(&mut Engine) -> Vec<u32>,
) -> (Engine, Vec<u32>, Ret) {
    let mut e = Engine::new_untyped_for_test();
    let words = setup(&mut e);
    let result = e.call(address, &words);
    (e, words, result)
}

/// The allocators, with nothing for a request of `size` bytes.
pub(super) fn no_block_of(e: &mut Engine, size: u32) {
    stand_in(e, ALLOCATE, 2, move |e, a| block_or_none(e, a[1], size));
    crate::ni_allocate(e, move |e, n| block_or_none(e, n, size));
}

fn block_or_none(e: &mut Engine, size: u32, refused: u32) -> Ret {
    if size == refused { 0 } else { dirty(e, size) }.into_ret()
}

pub(super) fn stand_ins(e: &mut Engine, of: &[(u32, usize)]) {
    for &(at, words) in of {
        stand_in(e, at, words, |_, _| Ret::default());
    }
}

/// A constructor that answers an object elsewhere, on its third reference.
pub(super) fn constructor(e: &mut Engine, at: u32, words: usize) {
    stand_in(e, at, words, |e, _| counted(e, 3).into_ret());
}

/// [`world`] with the manager's globals and the model map's vtables, every setting with a value of
/// its own.
pub(super) fn manager_world(e: &mut Engine) {
    world(e);
    for page in [
        0x0106_6000,
        0x0118_9000,
        0x011a_d000,
        0x011c_7000,
        0x011d_e000,
        0x011f_4000,
        0x011f_6000,
        0x011f_8000,
        0x011f_d000,
    ] {
        e.map(page, 0x1000);
    }
    for (word, value) in (0x011d_5c4c..0x011d_5df0).step_by(4).zip(0x0101_0101u32..) {
        e.mem.set_u32(word, value);
    }
    e.mem.set_u8(TREES + 4, 1);
    for (vtable, delete, new_item, free_item) in [
        (MODEL_MAP_VTABLE, 0x0066_5c80, 0x0048_6a90, 0x0066_6050),
        (MODEL_MAP_BASE_VTABLE, 0x0066_6270, 0x00ec_60fa, 0x00ec_60fa),
    ] {
        let slots = [
            delete,
            0x006c_6a60,
            0x006b_81d0,
            0x0086_3840,
            0x0045_34f0,
            new_item,
            free_item,
        ];
        for (slot, function) in (0..).zip(slots) {
            e.mem.set_u32(vtable + 4 * slot, function);
        }
    }
    stand_in(e, 0x0048_6a90, 1, |e, _| dirty(e, 0xc).into_ret());
    stand_ins(
        e,
        &[
            (0x0066_6050, 2),
            (0x00aa_10f0, 1),
            // The lock's enter and leave (the game update family's) run: `EnterCriticalSection`
            // and the leave they call stand in.
            (0x00fd_f05c, 1),
            (0x0082_f1f0, 1),
        ],
    );
    stand_in(e, 0x00aa_1070, 1, |e, a| dirty(e, a[0]).into_ret());
}

/// A manager of `dirty` words without a model map, made the singleton.
pub(super) fn manager(e: &mut Engine) -> u32 {
    let manager = dirty(e, 0x20);
    for pointer in [0, 4, 8, 0xc, 0x10] {
        e.mem.set_u32(manager + pointer, 0);
    }
    e.mem.set_u32(MANAGER, manager);
    manager
}

/// Gives the manager a model map of `buckets` buckets with `items`, (form, array).
pub(super) fn model_map(e: &mut Engine, manager: u32, buckets: u32, items: &[(u32, u32)]) -> u32 {
    let map = dirty(e, 0x10);
    let table = e.mem.alloc(4 * buckets);
    for (word, value) in [MODEL_MAP_VTABLE, buckets, table, items.len() as u32]
        .into_iter()
        .enumerate()
    {
        e.mem.set_u32(map + 4 * word as u32, value);
    }
    for &(form, array) in items {
        let bucket = table + 4 * (form % buckets);
        let item = dirty(e, 0xc);
        for (word, value) in [e.mem.u32(bucket), form, array].into_iter().enumerate() {
            e.mem.set_u32(item + 4 * word as u32, value);
        }
        e.mem.set_u32(bucket, item);
    }
    e.mem.set_u32(manager, map);
    map
}

/// An array of one model pointer behind its count.
pub(super) fn model_array(e: &mut Engine, model: u32) -> u32 {
    let block = dirty(e, 8);
    e.mem.set_u32(block, 1);
    e.mem.set_u32(block + 4, model);
    block + 4
}

/// A `BSTreeModel`-sized counted object of seed `seed`.
fn model(e: &mut Engine, references: u32, seed: u32) -> u32 {
    let other = counted(e, 1);
    let vtable = e.mem.u32(other);
    let model = dirty(e, 0x50);
    e.mem.set_u32(model, vtable);
    e.mem.set_u32(model + 4, references);
    e.mem.set_u32(model + 0x40, seed);
    model
}

/// The sizes the constructor asks for: the material, the alpha property, the flags and the map.
const CONSTRUCTOR_BLOCKS: &[u32] = &[0, 0x4c, 0x1c, 0x10, 0x40];

/// What the background-loaded tree map's constructor calls by address in its translation and the
/// lock-free maps' native code does in place.
const LOCK_FREE_IN_PLACE: &[u32] = &[0x0044_d7f0, 0x0096_a2d0];

/// The constructor without a block of `refused` bytes.
fn construct_world(e: &mut Engine, refused: u32, full_lod: u32, scale: u32) {
    manager_world(e);
    no_block_of(e, refused);
    e.mem.set_u32(FORCE_FULL_LOD + 4, full_lod);
    e.mem.set_u32(CANOPY_SHADOW_SCALE + 4, scale);
    e.mem.set_u32(SHADER_CANOPY_SHADOW_SCALE, 0x1234_5678);
    for (at, words) in [(0x00a7_5650, 1), (0x0043_91c0, 1), (0x00c4_2ff0, 2)] {
        constructor(e, at, words);
    }
    stand_in(e, 0x004b_c450, 2, |e, a| {
        for word in 0..3 {
            let bits = e.mem.u32(a[1] + 4 * word);
            log(e, 0x004b_c451, bits);
        }
        Ret::default()
    });
    for setter in [0x0043_93c0, 0x0043_93e0, 0x0094_db80, 0x0049_ed90] {
        stand_in(e, setter, 2, |_, _| Ret::default());
    }
    // `TlsAlloc`, for the background-loaded tree map's interfaces.
    stand_in(e, 0x00fd_f048, 0, |_, _| 7.into_ret());
}

#[test]
fn manager_construct() {
    Diff::new(entry!(
        0x0066_4440,
        tree_manager::construct(Ptr<_>) -> Ptr<_>
    ))
    .manager()
    .ignore_calls(LOCK_FREE_IN_PLACE)
    .inputs(&[
        Input::Of(CONSTRUCTOR_BLOCKS),
        Input::Of(&[0x0101_0100, 0x0101_0101, 2]),
        Input::Of(&[0x0100_0001, 0, u32::MAX]),
    ])
    .setup(|e, case| {
        construct_world(e, case.word(0), case.word(1), case.word(2));
        vec![dirty(e, 0x20)]
    })
    .run()
    .assert_same();
}

#[test]
fn manager_construct_reaches() {
    for (&refused, missing) in CONSTRUCTOR_BLOCKS.iter().zip([0, 8, 0xc, 0x10, 0x1c]) {
        let (e, words, result) = translated(0x0066_4440, |e| {
            construct_world(e, refused, 2, 0x0100_0001);
            vec![dirty(e, 0x20)]
        });
        assert_eq!(result.u32(), words[0]);
        for pointer in [8, 0xc, 0x10, 0x1c] {
            let is_null = e.mem.u32(words[0] + pointer) == 0;
            assert_eq!(is_null, pointer == missing, "{refused:#x} {pointer:#x}");
        }
        assert_eq!(e.mem.u8(words[0] + 0x1b), 2);
        assert_eq!(e.mem.f32(SHADER_CANOPY_SHADOW_SCALE), 16_777_216.0);
    }
}

/// A manager with every pointer held; `map` gives it a background-loaded tree map, `models` a model
/// map.
fn full_manager(e: &mut Engine, map: bool, models: bool) -> u32 {
    manager_world(e);
    let manager = manager(e);
    for (pointer, references) in [(4, 1), (8, 2), (0xc, 1), (0x10, 3)] {
        let object = counted(e, references);
        e.mem.set_u32(manager + pointer, object);
    }
    let background = if map { tree_map(e, None) } else { 0 };
    e.mem.set_u32(manager + 0x1c, background);
    if models {
        let model = model(e, 1, 5);
        let array = model_array(e, model);
        model_map(e, manager, 3, &[(0x1234_5670, array)]);
    }
    let shadow = counted(e, 1);
    e.mem.set_u32(SHADER_CANOPY_SHADOW, shadow);
    stand_ins(e, &[(0x0045_1570, 1), (0x0045_1520, 1), (0x004f_3310, 0)]);
    manager
}

#[test]
fn manager_destruct() {
    Diff::new(entry!(0x0066_4740, tree_manager::destruct(Ptr<_>)))
        .manager()
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| vec![full_manager(e, case.word(0) != 0, case.word(1) != 0)])
        .run()
        .assert_same();
}

#[test]
fn manager_delete() {
    Diff::new(entry!(
        0x0066_4990,
        tree_manager::delete(Ptr<_>, u32) -> Ptr<_>
    ))
    .manager()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 0x100])])
    .setup(|e, case| vec![full_manager(e, true, true), case.word(0)])
    .run()
    .assert_same();
}

#[test]
fn manager_destroy() {
    Diff::new(entry!(0x0066_4940, tree_manager::destroy()))
        .manager()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            full_manager(e, true, true);
            if case.word(0) == 0 {
                e.mem.set_u32(MANAGER, 0);
            }
            vec![]
        })
        .run()
        .assert_same();
}

fn create_world(e: &mut Engine, exists: bool, refused: u32) {
    construct_world(e, refused, 2, 9);
    if exists {
        full_manager(e, true, true);
        // `full_manager` made the world again.
        construct_world(e, refused, 2, 9);
        stand_ins(e, &[(0x0045_1570, 1), (0x0045_1520, 1), (0x004f_3310, 0)]);
    }
}

#[test]
fn manager_create() {
    Diff::new(entry!(0x0066_4870, tree_manager::create(u8)))
        .manager()
        .ignore_calls(LOCK_FREE_IN_PLACE)
        .inputs(&[
            Input::Of(&[0, 1, 0xff00, 0x8000_0080]),
            Input::Flag,
            Input::Of(&[0, 0x20]),
        ])
        .setup(|e, case| {
            create_world(e, case.word(1) != 0, case.word(2));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn manager_create_reaches() {
    for (replace, exists, refused) in [(0, true, 0), (1, true, 0), (0, false, 0), (1, true, 0x20)] {
        let mut old = 0;
        let (e, _, _) = translated(0x0066_4870, |e| {
            create_world(e, exists, refused);
            old = e.mem.u32(MANAGER);
            vec![replace]
        });
        let now = e.mem.u32(MANAGER);
        assert_eq!(now == old, exists && replace == 0);
        assert_eq!(now == 0, refused == 0x20);
        // Without a manager `old` is null, and the new one's map deletes a null block too.
        let deleted = old != 0 && logged_words(&e, DEALLOCATE).contains(&old);
        assert_eq!(deleted, exists && replace != 0);
    }
}

#[test]
fn manager_singleton() {
    Diff::new(entry!(0x0066_4840, trees::tree_manager(u8) -> Ptr<_>))
        .manager()
        .ignore_calls(LOCK_FREE_IN_PLACE)
        .inputs(&[
            Input::Of(&[0, 1, 0x100, 0x8000_0080]),
            Input::Flag,
            Input::Of(&[0, 0x20]),
        ])
        .setup(|e, case| {
            create_world(e, case.word(1) != 0, case.word(2));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// The manager's switches, read from a manager made for it.
#[test]
fn manager_switches_of_a_new_manager() {
    for entry in [
        entry!(0x0054_ee20, trees::trees_on() -> u8),
        entry!(0x005b_9790, trees::leaves_visible() -> bool),
        entry!(0x0066_9fb0, trees::lod_forced() -> u8),
    ] {
        Diff::new(entry)
            .manager()
            .ignore_calls(LOCK_FREE_IN_PLACE)
            // The trees setting's reader, done in place.
            .ignore_calls(&[0x0040_8d60])
            .inputs(&[Input::Of(&[1, 0, 0x80]), Input::Of(&[0x0101_0100, 1, 0x80])])
            .setup(|e, case| {
                construct_world(e, 0, case.word(1), 9);
                e.mem.set_u8(TREES + 4, case.word(0) as u8);
                vec![]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn manager_set_shader_canopy_shadow() {
    Diff::new(entry!(
        0x0066_4820,
        tree_manager::set_shader_canopy_shadow(u32)
    ))
    .manager()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        manager_world(e);
        let held = match case.word(1) {
            0 => 0,
            references => counted(e, references),
        };
        e.mem.set_u32(SHADER_CANOPY_SHADOW, held);
        vec![if case.word(0) == 0 { 0 } else { counted(e, 5) }]
    })
    .run()
    .assert_same();
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Array {
    NoForm,
    NoMap,
    OtherForm,
    Known,
    NoBlock,
}
const ARRAYS: [Array; 5] = [
    Array::NoForm,
    Array::NoMap,
    Array::OtherForm,
    Array::Known,
    Array::NoBlock,
];
const FORM: u32 = 0x1234_5670;

fn array_world(e: &mut Engine, array: Array) -> Vec<u32> {
    manager_world(e);
    let manager = manager(e);
    if array != Array::NoMap {
        // Two forms in the form's own bucket and one in another.
        let form = if array == Array::Known {
            FORM
        } else {
            FORM + 5
        };
        let items = [
            (FORM + 1, 0x0bad_0001),
            (form, 0x0bad_0002),
            (FORM + 10, 0x0bad_0003),
        ];
        model_map(e, manager, 5, &items);
    }
    if array == Array::NoBlock {
        no_block_of(e, 8);
    }
    vec![manager, if array == Array::NoForm { 0 } else { FORM }]
}

#[test]
fn manager_model_array() {
    Diff::new(entry!(
        0x0066_49c0,
        tree_manager::model_array(Ptr<_>, u32) -> u32
    ))
    .manager()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| array_world(e, ARRAYS[case.word(0) as usize]))
    .run()
    .assert_same();
}

#[test]
fn manager_model_array_reaches() {
    for array in ARRAYS {
        let (e, words, result) = translated(0x0066_49c0, |e| array_world(e, array));
        let map = e.mem.u32(words[0]);
        match array {
            Array::NoForm | Array::NoBlock => assert_eq!(result.u32(), 0),
            Array::Known => assert_eq!(result.u32(), 0x0bad_0002),
            Array::NoMap | Array::OtherForm => {
                assert_eq!(e.mem.u32(result.u32() - 4), 1);
                assert_eq!(e.mem.u32(result.u32()), 0);
            }
        }
        let items = match array {
            Array::NoMap => 1,
            Array::OtherForm | Array::NoBlock => 4,
            Array::NoForm | Array::Known => 3,
        };
        assert_eq!(e.mem.u32(map + 0xc), items, "{array:?}");
        assert_eq!(
            e.mem.u32(map + 4),
            if array == Array::NoMap { 0x25 } else { 5 }
        );
    }
}

/// `GetModel`'s form: none, one whose slot is empty, or one with a model on 1 or 4 references.
fn model_world(e: &mut Engine, kept: u32, held: u32, refused: u32) -> Vec<u32> {
    manager_world(e);
    no_block_of(e, refused);
    let manager = manager(e);
    let kept_model = match kept {
        0 | 1 => 0,
        references => model(e, references - 1, 0x7ff),
    };
    let array = model_array(e, kept_model);
    model_map(e, manager, 2, &[(FORM, array)]);
    let out = dirty(e, 4);
    let object = match held {
        0 => 0,
        1 => kept_model,
        _ => counted(e, 1),
    };
    e.mem.set_u32(out, object);
    vec![manager, if kept == 0 { 0 } else { FORM }, 0, out]
}

#[test]
fn manager_model() {
    Diff::new(entry!(
        0x0066_4b50,
        tree_manager::model(Ptr<_>, u32, u32, u32)
    ))
    .manager()
    .inputs(&[
        Input::Of(&[0, 1, 2, 5]),
        Input::Of(&[0x7ff, 0x7fe, 0]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 0x50]),
    ])
    .setup(|e, case| {
        let mut words = model_world(e, case.word(0), case.word(2), case.word(3));
        words[2] = case.word(1);
        words
    })
    .run()
    .assert_same();
}

#[test]
fn manager_model_reaches() {
    // A form without a model gets one, in its array as well; a model of another seed comes as it is.
    let (e, words, _) = translated(0x0066_4b50, |e| model_world(e, 1, 0, 0));
    let made = e.mem.u32(words[3]);
    assert_eq!(e.mem.u32(made), 0x0106_6768);
    assert_eq!(e.mem.u32(made + 4), 2);
    let (e, words, _) = translated(0x0066_4b50, |e| model_world(e, 1, 2, 0x50));
    assert_eq!(e.mem.u32(words[3]), 0);
    for seed in [0x7ff, 0x7fe] {
        let (e, words, _) = translated(0x0066_4b50, |e| {
            let mut words = model_world(e, 5, 0, 0);
            words[2] = seed;
            words
        });
        assert_eq!(e.mem.u32(e.mem.u32(words[3]) + 4), 5);
    }
}

/// The references of the models `clear_models` finds, in the map's order; 0 is an empty slot and
/// `NO_ARRAY` a form without an array.
const NO_ARRAY: u32 = u32::MAX;
const CLEARED: [&[u32]; 7] = [
    &[],
    &[1, 0, 1],
    &[2, 3],
    &[1, 2, 0, 1, 3],
    &[NO_ARRAY, 1, 2],
    &[NO_ARRAY, NO_ARRAY],
    &[1, 1, 1, 1],
];

fn clear_world(e: &mut Engine, references: Option<&[u32]>) -> u32 {
    manager_world(e);
    let manager = manager(e);
    let Some(references) = references else {
        return manager;
    };
    let items: Vec<(u32, u32)> = references
        .iter()
        .zip(FORM..)
        .map(|(&references, form)| {
            let array = match references {
                NO_ARRAY => 0,
                0 => model_array(e, 0),
                references => {
                    let model = model(e, references, form);
                    model_array(e, model)
                }
            };
            (form, array)
        })
        .collect();
    model_map(e, manager, 3, &items);
    manager
}

#[test]
fn manager_clear_models() {
    Diff::new(entry!(0x0066_4cd0, tree_manager::clear_models(u8)))
        .manager()
        .inputs(&[
            Input::Of(&[0, 1, 0xff00, 0x8000_0080]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
        ])
        .setup(|e, case| {
            clear_world(e, CLEARED.get(case.word(1) as usize).copied());
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn manager_clear_models_reaches() {
    for references in CLEARED {
        let (e, _, _) = translated(0x0066_4cd0, |e| {
            clear_world(e, Some(references));
            vec![1]
        });
        let map = e.mem.u32(e.mem.u32(MANAGER));
        // An unreferenced model's array goes with its form; a form without an array stays.
        let left = references.iter().filter(|&&r| r > 1).count() as u32;
        if left == 0 {
            assert_eq!(map, 0, "{references:?}");
        } else {
            assert_eq!(e.mem.u32(map + 0xc), left, "{references:?}");
        }
        let (e, _, _) = translated(0x0066_4cd0, |e| {
            clear_world(e, Some(references));
            vec![0]
        });
        assert_eq!(e.mem.u32(e.mem.u32(MANAGER)), 0);
    }
}

/// A background-loaded tree map that answers `found` to a lookup, and an insertion with the word at
/// [`TAKEN`]. A removal replaces the manager's map and the found word.
pub(super) fn tree_map(e: &mut Engine, found: Option<u32>) -> u32 {
    stand_in(e, FIND, 2, move |e, a| {
        let word = e.mem.u32(a[2]);
        log(e, FIND + 1, word);
        if let Some(tree) = found {
            e.mem.set_u32(a[2], tree);
        }
        // Only the low byte is the answer.
        (0x5500 + u32::from(found.is_some())).into_ret()
    });
    stand_in(e, INSERT, 2, |e, a| {
        for word in [e.mem.u32(a[2]), a[3]] {
            log(e, INSERT + 1, word);
        }
        e.mem.u32(TAKEN).into_ret()
    });
    stand_ins(e, &[(REMOVE, 2), (DELETE, 2)]);
    let vtable = dirty(e, 0x18);
    for (slot, function) in [(0, DELETE), (8, FIND), (0x10, INSERT), (0x14, REMOVE)] {
        e.mem.set_u32(vtable + slot, function);
    }
    let map = dirty(e, 0x40);
    e.mem.set_u32(map, vtable);
    map
}

/// An unused word of the log's page.
const TAKEN: u32 = LOG + LOG_SIZE - 4;

/// An object whose deleting destructor (slot 0) is logged.
fn deletable(e: &mut Engine) -> u32 {
    stand_ins(e, &[(DELETE, 2)]);
    let vtable = dirty(e, 4);
    e.mem.set_u32(vtable, DELETE);
    let object = dirty(e, 0x10);
    e.mem.set_u32(object, vtable);
    object
}

#[test]
fn manager_add_background_loaded_tree() {
    Diff::new(entry!(
        0x0066_5b80,
        tree_manager::add_background_loaded_tree(Ptr<_>, u32, u32)
    ))
    .manager()
    .local_at(INSERT, 2, 4)
    .inputs(&[Input::Of(&[0, 1, 0x100, 0x180]), Input::Flag])
    .setup(|e, case| {
        manager_world(e);
        let manager = manager(e);
        let map = tree_map(e, None);
        e.mem.set_u32(manager + 0x1c, map);
        e.mem.set_u32(TAKEN, case.word(0));
        let tree = if case.word(1) == 0 { 0 } else { deletable(e) };
        vec![manager, 0x0123_4567, tree]
    })
    .run()
    .assert_same();
}

#[test]
fn manager_remove_background_loaded_tree() {
    Diff::new(entry!(
        0x0066_5be0,
        tree_manager::remove_background_loaded_tree(Ptr<_>, u32)
    ))
    .manager()
    .local_at(FIND, 2, 4)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        manager_world(e);
        let manager = manager(e);
        let found = [None, Some(0), Some(0x0765_4321)][case.word(0) as usize];
        let map = tree_map(e, found);
        e.mem.set_u32(manager + 0x1c, map);
        stand_ins(e, &[(0x00c4_5830, 1)]);
        vec![manager, 0x0123_4567]
    })
    .run()
    .assert_same();
}

/// A counted pixel data object of one level whose level 0 of face 0 (`0064dac0`) is `pixels`: the
/// pixels at +0x50, the offset table at +0x5c (level 0 at 0, the face's size after it) and the
/// level count at +0x60.
fn pixel_data(e: &mut Engine, pixels: u32) -> u32 {
    let counted = counted(e, 3);
    let data = dirty(e, 0x74);
    e.mem.set_u32(data, e.mem.u32(counted));
    e.mem.set_u32(data + 4, 3);
    let offsets = e.mem.alloc(8);
    e.mem.set_u32(offsets, 0);
    e.mem.set_u32(offsets + 4, 0x300);
    e.mem.set_u32(data + 0x50, pixels);
    e.mem.set_u32(data + 0x5c, offsets);
    e.mem.set_u32(data + 0x60, 1);
    data
}

/// How the canopy shadow comes about: kept, loaded by `TES`, not loaded by it, or without a `TES`.
const SHADOWS: &[u32] = &[0, 1, 2, 3];

fn canopy_world(e: &mut Engine, shadow: u32, refused: u32) {
    manager_world(e);
    no_block_of(e, refused);
    if refused != 0 {
        e.map(0, 0x1000);
    }
    let manager = manager(e);
    let kept = if shadow == 0 { counted(e, 4) } else { 0 };
    e.mem.set_u32(manager + 4, kept);
    let old = counted(e, 2);
    e.mem.set_u32(SHADER_CANOPY_SHADOW, old);
    let tes = if shadow == 3 { 0 } else { dirty(e, 0x10) };
    e.mem.set_u32(TES, tes);
    stand_in(e, 0x0045_68c0, 5, move |e, a| {
        if shadow == 1 {
            let loaded = counted(e, 1);
            e.mem.set_u32(a[2], loaded);
        }
        Ret::default()
    });
    stand_ins(e, &[(0x0045_6800, 3), (0x004f_31b0, 1), (0x0043_81b0, 1)]);
    let pixels = dirty(e, 0x310);
    stand_in(e, 0x00a7_c190, 6, move |e, _| {
        pixel_data(e, pixels).into_ret()
    });
    stand_in(e, 0x0043_8170, 2, |e, _| dirty(e, 8).into_ret());
    stand_in(e, 0x0043_b1b0, 1, |_, _| 0x0555_4444.into_ret());
    constructor(e, 0x00a5_ff10, 3);
}

#[test]
fn manager_canopy_shadow() {
    Diff::new(entry!(0x0066_5610, tree_manager::canopy_shadow() -> u32))
        .manager()
        .inputs(&[Input::Of(SHADOWS), Input::Of(&[0, 0x74])])
        .setup(|e, case| {
            canopy_world(e, case.word(0), case.word(1));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn manager_canopy_shadow_reaches() {
    for &shadow in SHADOWS {
        let (e, _, result) = translated(0x0066_5610, |e| {
            canopy_world(e, shadow, 0);
            vec![]
        });
        assert_eq!(
            calls(&e, 0x0045_68c0, 5),
            u32::from(matches!(shadow, 1 | 2))
        );
        assert_eq!(calls(&e, 0x00a5_ff10, 3), u32::from(shadow >= 2));
        assert_eq!(e.mem.u32(SHADER_CANOPY_SHADOW) == result.u32(), shadow != 0);
    }
}

#[test]
fn manager_clear_canopy_shadow() {
    Diff::new(entry!(0x0066_5860, tree_manager::clear_canopy_shadow()))
        .manager()
        .inputs(&[Input::Of(SHADOWS)])
        .setup(|e, case| {
            canopy_world(e, case.word(0), 0);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn manager_construct_model_map() {
    let check = |d: Diff| {
        d.manager()
            .inputs(&[Input::Of(&[0x25, 1, 0, 3])])
            .setup(|e, case| {
                manager_world(e);
                stand_in(e, 0x00aa_1070, 1, |e, a| dirty(e, a[0] + 8).into_ret());
                vec![dirty(e, 0x10), case.word(0)]
            })
    };
    Diff::new(entry!(
        0x0066_5c50,
        tree_manager::construct_model_map(Ptr<_>, u32) -> Ptr<_>
    ))
    .with(check)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0066_5f50,
        tree_manager::construct_model_map_base(Ptr<_>, u32) -> Ptr<_>
    ))
    .with(check)
    .run()
    .assert_same();
}

fn filled_map(e: &mut Engine) -> u32 {
    manager_world(e);
    let manager = manager(e);
    let map = model_map(e, manager, 3, &[(FORM, 1), (FORM + 3, 2), (FORM + 1, 3)]);
    e.mem.set_u32(map, 0x0bad_f00d);
    map
}

#[test]
fn manager_delete_model_map() {
    let check = |d: Diff, is_base: bool| {
        d.manager()
            .inputs(&[Input::Of(&[0, 1, 2, 3, 0x100])])
            .setup(move |e, case| {
                let map = filled_map(e);
                if is_base {
                    // Its slots are pure: the items have gone by now.
                    let table = e.mem.u32(map + 8);
                    e.mem.write(table, &[0; 12]);
                }
                vec![map, case.word(0)]
            })
    };
    Diff::new(entry!(
        0x0066_5c80,
        tree_manager::delete_model_map(Ptr<_>, u32) -> Ptr<_>
    ))
    .with(|d| check(d, false))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0066_6270,
        tree_manager::delete_model_map_base(Ptr<_>, u32) -> Ptr<_>
    ))
    .with(|d| check(d, true))
    .run()
    .assert_same();
}

#[test]
fn manager_destruct_model_map() {
    Diff::new(entry!(
        0x0066_5fc0,
        tree_manager::destruct_model_map(Ptr<_>)
    ))
    .manager()
    .setup(|e, _| vec![filled_map(e)])
    .run()
    .assert_same();
}
