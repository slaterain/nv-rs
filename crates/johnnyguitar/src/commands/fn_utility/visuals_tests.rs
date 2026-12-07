//! Tests of `visuals`'s commands, called through their records, with the game functions they call
//! stood in and the sky, references, nodes and textures built here.

use super::*;
use crate::commands::fn_gamebryo::scene::{ADD_STRING, GET_OBJECT_BY_NAME, STRING_COUNT};
use crate::test_support::{int, line, num, s, LIST, RESULT};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// The calls stand-ins saw: each one's address and the words it kept.
type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

/// The console prints made: the format and the first seven argument words.
type Printed = Rc<RefCell<Vec<(Vec<u8>, Vec<u32>)>>>;

/// An engine with the pages the commands read mapped.
fn engine() -> Engine {
    let mut e = crate::test_support::engine(true);
    for page in [SKY & !0xfff, SPLATTER_ROOT & !0xfff, IS_HDR & !0xfff] {
        if !e.mem.is_mapped(page) {
            e.map(page, 0x1000);
        }
    }
    e
}

/// Calls `opcode` on `this` with `args`, `preset` in the result: the handler's `al` and the result.
fn run(e: &mut Engine, opcode: u32, this: u32, args: &[Vec<u8>], preset: f64) -> (u32, f64) {
    let mut words = line(e, opcode, args);
    words[2] = this;
    e.mem.set_f64(RESULT, preset);
    let execute = e.mem.u32(nvse::table::record_of(e, opcode) + 0x18);
    let ok = e.call(execute, &words).eax & 0xff;
    (ok, e.mem.f64(RESULT))
}

/// An argument the reader refuses: a global by script reference 0 (none), so the read fails.
fn unreadable() -> Vec<u8> {
    vec![b'G', 0, 0]
}

/// `addr` stood in: each call's words logged, `ret` answered.
fn stand_in(e: &mut Engine, log: &Log, addr: u32, ret: Ret) {
    let log = log.clone();
    e.register_double(addr, move |_, a| {
        log.borrow_mut().push((addr, a.to_vec()));
        ret
    });
}

/// Console mode on, each print's format and first seven argument words kept.
fn console(e: &mut Engine) -> Printed {
    let console = e.mem.alloc(0x10);
    e.register(0x005e_23f0, |_, _| 1u32.into_ret());
    e.register_double(0x0071_b160, move |_, _| console.into_ret());
    let printed: Printed = Rc::default();
    let p = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        let words = (0..7).map(|i| e.mem.u32(a[2] + 4 * i)).collect();
        p.borrow_mut().push((e.mem.cstr(a[1]), words));
        Ret::default()
    });
    printed
}

/// The two argument words of a double.
fn double_words(value: f64) -> [u32; 2] {
    let bits = value.to_bits();
    [bits as u32, (bits >> 32) as u32]
}

/// The opcodes of the commands built here are their 5.28 slots'.
#[test]
fn the_opcodes_are_the_slots() {
    for (opcode, name) in [
        (TRIGGER_SCREEN_SPLATTER_EX, "TriggerScreenSplatterEx"),
        (SET_BLOCK_TRANSFORM, "SetBlockTransform"),
        (GET_CURRENT_SKY_COLOR, "GetCurrentSkyColor"),
    ] {
        assert_eq!(crate::table::slot(opcode).unwrap().name, name);
    }
}

// ---- GetCurrentSkyColor ----

/// A sky whose colour of kind `k` is `k + 0.25`, `k + 0.5`, `k + 0.75`.
fn sky(e: &mut Engine) -> u32 {
    let sky = e.mem.alloc(0x138);
    e.mem.set_u32(SKY, sky);
    for kind in 0..SKY_COLOR_COUNT {
        for c in 0..3 {
            let value = kind as f32 + 0.25 * (c + 1) as f32;
            e.mem.set_f32(sky + SKY_COLORS + 12 * kind + 4 * c, value);
        }
    }
    sky
}

/// Script locals 1 to 3 in the call's event list (`LIST` +0xC), each -1, at
/// `LIST + 0x200 + 0x10 * (id - 1)` (the value +8).
fn set_locals(e: &mut Engine) {
    for i in 0..3 {
        let local = LIST + 0x200 + 0x10 * i;
        e.mem.set_u32(local, i + 1);
        e.mem.set_f64(local + 8, -1.0);
        let node = LIST + 0x100 + 8 * i;
        e.mem.set_u32(node, local);
        e.mem.set_u32(node + 4, if i < 2 { node + 8 } else { 0 });
    }
    e.mem.set_u32(LIST + 0xc, LIST + 0x100);
}

/// The values of script locals 1 to 3.
fn locals(e: &Engine) -> [f64; 3] {
    std::array::from_fn(|i| e.mem.f64(LIST + 0x200 + 0x10 * i as u32 + 8))
}

/// A script local argument (`f` and its id).
fn local_arg(id: u16) -> Vec<u8> {
    let mut b = vec![b'f'];
    b.extend_from_slice(&id.to_le_bytes());
    b
}

/// GetCurrentSkyColor's arguments: the kind and locals 1 to 3.
fn sky_args(kind: Vec<u8>) -> Vec<Vec<u8>> {
    vec![kind, local_arg(1), local_arg(2), local_arg(3)]
}

/// GetCurrentSkyColor: the kind's colour (`kColors` +0x3C, 12 bytes each) into the three
/// variables, red, green and blue; the result 1. The last kind (9, the upper clouds) too.
#[test]
fn the_sky_color_of_a_kind_goes_into_the_variables() {
    let mut e = engine();
    sky(&mut e);
    set_locals(&mut e);
    let r = run(&mut e, GET_CURRENT_SKY_COLOR, 0, &sky_args(int(3)), 9.0);
    assert_eq!(r, (1, 1.0));
    assert_eq!(locals(&e), [3.25, 3.5, 3.75]);
    let r = run(&mut e, GET_CURRENT_SKY_COLOR, 0, &sky_args(int(9)), 9.0);
    assert_eq!(r, (1, 1.0));
    assert_eq!(locals(&e), [9.25, 9.5, 9.75]);
}

/// GetCurrentSkyColor with a kind of 10 or more (-1 too, read as 0xFFFFFFFF), a failed read, or
/// no sky: the result 0, the variables untouched.
#[test]
fn the_sky_color_needs_a_kind_and_a_sky() {
    let mut e = engine();
    sky(&mut e);
    set_locals(&mut e);
    for kind in [int(10), int(-1), unreadable()] {
        let r = run(&mut e, GET_CURRENT_SKY_COLOR, 0, &sky_args(kind), 9.0);
        assert_eq!(r, (1, 0.0));
        assert_eq!(locals(&e), [-1.0; 3]);
    }
    e.mem.set_u32(SKY, 0);
    let r = run(&mut e, GET_CURRENT_SKY_COLOR, 0, &sky_args(int(3)), 9.0);
    assert_eq!(r, (1, 0.0));
    assert_eq!(locals(&e), [-1.0; 3]);
}

/// GetCurrentSkyColor in console mode echoes `GetCurrentSkyColor %d >> %f %f %f`: the kind, then
/// the three components as doubles. A kind out of range echoes nothing.
#[test]
fn the_sky_color_is_echoed() {
    let mut e = engine();
    sky(&mut e);
    set_locals(&mut e);
    let printed = console(&mut e);
    run(&mut e, GET_CURRENT_SKY_COLOR, 0, &sky_args(int(10)), 0.0);
    assert!(printed.borrow().is_empty());
    run(&mut e, GET_CURRENT_SKY_COLOR, 0, &sky_args(int(2)), 0.0);
    let mut words = vec![2];
    for v in [2.25, 2.5, 2.75] {
        words.extend(double_words(v));
    }
    assert_eq!(
        printed.borrow().as_slice(),
        &[(b"GetCurrentSkyColor %d >> %f %f %f".to_vec(), words)]
    );
}

// ---- SetBlockTransform ----

/// The stand-in of a reference's `Get3D`.
const GET_3D_FN: u32 = 0x0f40_0000;
/// The block's name in the tests.
const HEAD: &[u8] = b"Bip01 Head";

/// A non-player reference whose `Get3D` (vtable +0x1D0) answers its root, with a block named
/// `Bip01 Head` under the root (every transform float 9), the string table stood in (each
/// handle's count at its -8, 2 at first, its text kept) and the search by name answering the block
/// for that name in that root.
struct Block {
    reference: u32,
    root: u32,
    node: u32,
    log: Log,
    names: Rc<RefCell<HashMap<u32, Vec<u8>>>>,
}

fn block(e: &mut Engine) -> Block {
    let log: Log = Rc::default();
    let root = e.mem.alloc(0x100);
    let node = e.mem.alloc(0x100);
    for at in (LOCAL_TRANSFORM..WORLD_TRANSFORM + 0x34).step_by(4) {
        e.mem.set_f32(node + at, 9.0);
    }
    stand_in(e, &log, GET_3D_FN, root.into_ret());
    let vtable = e.mem.alloc(0x200);
    e.mem.set_u32(vtable + GET_3D_SLOT, GET_3D_FN);
    let reference = e.mem.alloc(0x100);
    e.mem.set_u32(reference, vtable);
    let names: Rc<RefCell<HashMap<u32, Vec<u8>>>> = Rc::default();
    let table = names.clone();
    e.register_double(ADD_STRING, move |e, a| {
        let handle = e.mem.alloc(0x40) + STRING_COUNT;
        e.mem.set_u32(handle - STRING_COUNT, 2);
        table.borrow_mut().insert(handle, e.mem.cstr(a[0]));
        handle.into_ret()
    });
    let (table, l) = (names.clone(), log.clone());
    e.register_double(GET_OBJECT_BY_NAME, move |e, a| {
        l.borrow_mut().push((GET_OBJECT_BY_NAME, a.to_vec()));
        let name = table.borrow()[&e.mem.u32(a[1])].clone();
        let found = if a[0] == root && name == HEAD {
            node
        } else {
            0
        };
        found.into_ret()
    });
    Block {
        reference,
        root,
        node,
        log,
        names,
    }
}

/// The words of the calls to `addr`.
fn calls(log: &Log, addr: u32) -> Vec<Vec<u32>> {
    log.borrow()
        .iter()
        .filter(|(at, _)| *at == addr)
        .map(|(_, words)| words.clone())
        .collect()
}

/// The three floats at `at`.
fn floats(e: &Engine, at: u32) -> [f32; 3] {
    std::array::from_fn(|i| e.mem.f32(at + 4 * i as u32))
}

/// SetBlockTransform's name and four values (the booleans not given: a local translation).
fn transform_args(name: &[u8], scale: f64) -> Vec<Vec<u8>> {
    vec![s(name), num(1.5), num(-2.0), num(3.0), num(scale)]
}

/// SetBlockTransform with a name and four values: the block found in the reference's `Get3D` root
/// by a temporary name (the scene graph searched; the name's count taken back down) takes the
/// three values as its local translation and the fourth as its local scale; its local rotation
/// and world transform untouched; the result 1.
#[test]
fn a_block_takes_its_local_translation_and_scale() {
    let mut e = engine();
    let b = block(&mut e);
    let r = run(
        &mut e,
        SET_BLOCK_TRANSFORM,
        b.reference,
        &transform_args(HEAD, 0.5),
        9.0,
    );
    assert_eq!(r, (1, 1.0));
    let local = b.node + LOCAL_TRANSFORM;
    assert_eq!(floats(&e, local + TRANSLATE), [1.5, -2.0, 3.0]);
    assert_eq!(e.mem.f32(local + SCALE), 0.5);
    assert_eq!(floats(&e, local), [9.0; 3]);
    let world = b.node + WORLD_TRANSFORM;
    assert_eq!(floats(&e, world + TRANSLATE), [9.0; 3]);
    assert_eq!(e.mem.f32(world + SCALE), 9.0);
    assert_eq!(calls(&b.log, GET_3D_FN), vec![vec![b.reference]]);
    let lookups = calls(&b.log, GET_OBJECT_BY_NAME);
    assert_eq!(lookups.len(), 1);
    assert_eq!((lookups[0][0], lookups[0][2]), (b.root, 1));
    let names = b.names.borrow();
    let asked: Vec<_> = names
        .iter()
        .map(|(handle, name)| (name.clone(), e.mem.u32(handle - STRING_COUNT)))
        .collect();
    assert_eq!(asked, vec![(HEAD.to_vec(), 1)]);
}

/// A negative fourth value leaves the scale as it is; 0 sets it.
#[test]
fn a_negative_scale_is_left_alone() {
    let mut e = engine();
    let b = block(&mut e);
    let args = transform_args(HEAD, -1.0);
    assert_eq!(
        run(&mut e, SET_BLOCK_TRANSFORM, b.reference, &args, 9.0),
        (1, 1.0)
    );
    assert_eq!(e.mem.f32(b.node + LOCAL_TRANSFORM + SCALE), 9.0);
    let args = transform_args(HEAD, 0.0);
    assert_eq!(
        run(&mut e, SET_BLOCK_TRANSFORM, b.reference, &args, 9.0),
        (1, 1.0)
    );
    assert_eq!(e.mem.f32(b.node + LOCAL_TRANSFORM + SCALE), 0.0);
}

/// SetBlockTransform on the player searches its render state's root (+0x64, its +0x14), not its
/// `Get3D`; without a render state the search gets no scene (and finds nothing here).
#[test]
fn the_player_is_searched_in_its_third_person_root() {
    let mut e = engine();
    let b = block(&mut e);
    e.mem.set_u32(PLAYER, b.reference);
    let state = e.mem.alloc(0x20);
    e.mem.set_u32(state + RENDER_STATE_ROOT, b.root);
    e.mem.set_u32(b.reference + REFR_RENDER_STATE, state);
    let args = transform_args(HEAD, 0.5);
    assert_eq!(
        run(&mut e, SET_BLOCK_TRANSFORM, b.reference, &args, 9.0),
        (1, 1.0)
    );
    assert!(calls(&b.log, GET_3D_FN).is_empty());
    assert_eq!(calls(&b.log, GET_OBJECT_BY_NAME)[0][0], b.root);
    e.mem.set_u32(b.reference + REFR_RENDER_STATE, 0);
    assert_eq!(
        run(&mut e, SET_BLOCK_TRANSFORM, b.reference, &args, 9.0),
        (1, 0.0)
    );
    assert_eq!(calls(&b.log, GET_OBJECT_BY_NAME)[1][0], 0);
}

/// SetBlockTransform's failures, each the result 0 with nothing written: no block of that name, no
/// calling reference (nothing looked up), and a failed read: here a line of all eight arguments
/// compiled the game's way, whose first boolean (`kNVSEParamType_Boolean`, 0x8002, past the
/// game's last parameter type) the game's reader refuses.
#[test]
fn nothing_is_set_without_a_block() {
    let mut e = engine();
    let b = block(&mut e);
    let args = transform_args(b"Bip01 Neck", 0.5);
    assert_eq!(
        run(&mut e, SET_BLOCK_TRANSFORM, b.reference, &args, 9.0),
        (1, 0.0)
    );
    let args = transform_args(HEAD, 0.5);
    assert_eq!(run(&mut e, SET_BLOCK_TRANSFORM, 0, &args, 9.0), (1, 0.0));
    assert_eq!(calls(&b.log, GET_OBJECT_BY_NAME).len(), 1);
    let mut args = transform_args(HEAD, 0.5);
    args.extend([int(1), int(1), int(0)]);
    assert_eq!(
        run(&mut e, SET_BLOCK_TRANSFORM, b.reference, &args, 9.0),
        (1, 0.0)
    );
    assert_eq!(calls(&b.log, GET_OBJECT_BY_NAME).len(), 1);
    assert_eq!(floats(&e, b.node + LOCAL_TRANSFORM + TRANSLATE), [9.0; 3]);
    assert_eq!(e.mem.f32(b.node + LOCAL_TRANSFORM + SCALE), 9.0);
}

/// The transform the booleans choose: with "Is Rotation" the rotation is made from the three
/// angles (`FromEulerAnglesXYZ` on the transform's matrix, its +0) and the translation left alone;
/// with "World Data" the world transform (+0x68) changes, else the local one (+0x34); the scale
/// either way. (The booleans reach the command only in a line of xNVSE's compiler override, which
/// these tests do not build, so this is checked on the transform itself.)
#[test]
fn the_booleans_choose_the_rotation_and_the_world_transform() {
    for (rotate, world) in [(true, true), (true, false), (false, true)] {
        let mut e = engine();
        let log: Log = Rc::default();
        stand_in(&mut e, &log, FROM_EULER, Ret::default());
        let node = e.mem.alloc(0x100);
        for at in (LOCAL_TRANSFORM..WORLD_TRANSFORM + 0x34).step_by(4) {
            e.mem.set_f32(node + at, 9.0);
        }
        set_transform(&mut e, node, [0.25, 0.5, 0.75], 2.0, rotate, world);
        let (changed, kept) = if world {
            (node + WORLD_TRANSFORM, node + LOCAL_TRANSFORM)
        } else {
            (node + LOCAL_TRANSFORM, node + WORLD_TRANSFORM)
        };
        if rotate {
            let angles = [0.25f32, 0.5, 0.75].map(f32::to_bits);
            let words = [vec![changed], angles.to_vec()].concat();
            assert_eq!(calls(&log, FROM_EULER), vec![words]);
            assert_eq!(floats(&e, changed + TRANSLATE), [9.0; 3]);
        } else {
            assert!(calls(&log, FROM_EULER).is_empty());
            assert_eq!(floats(&e, changed + TRANSLATE), [0.25, 0.5, 0.75]);
        }
        assert_eq!(e.mem.f32(changed + SCALE), 2.0);
        assert_eq!(floats(&e, kept + TRANSLATE), [9.0; 3]);
        assert_eq!(e.mem.f32(kept + SCALE), 9.0);
    }
}

// ---- TriggerScreenSplatterEx ----

/// The stand-ins of a texture's `DeleteThis` and the splatter root's `AttachChild`.
const DELETE_FN: u32 = 0x0f40_0100;
const ATTACH_FN: u32 = 0x0f40_0200;

/// A splatter's scene: the TES, three textures (`alpha.dds`, `color.dds` and `flare.dds` make
/// them, each counted once), a texture the first shape's property holds as its alpha (counted
/// once), the node `CreateGeometry` answers with two shapes, the extra data `NiNew` answers, the
/// splatter root; the game functions stood in and their calls logged (`CreateTextureImage`'s
/// `this` and two flags with its path kept apart, the extra data's constructor with the
/// `BSSplatterData`'s four words, `Update` with the update data's time and five bools).
struct Splatter {
    tes: u32,
    textures: [u32; 3],
    held: u32,
    node: u32,
    properties: [u32; 2],
    extra: u32,
    root: u32,
    log: Log,
    paths: Rc<RefCell<Vec<Vec<u8>>>>,
}

fn splatter(e: &mut Engine, enabled: bool, hdr: bool) -> Splatter {
    let log: Log = Rc::default();
    let tes = e.mem.alloc(0xc4);
    e.mem.set_u32(TES, tes);
    let texture_vtable = e.mem.alloc(0x10);
    e.mem.set_u32(texture_vtable + DELETE_THIS_SLOT, DELETE_FN);
    let texture = |e: &mut Engine| {
        let t = e.mem.alloc(0x40);
        e.mem.set_u32(t, texture_vtable);
        e.mem.set_u32(t + REF_COUNT, 1);
        t
    };
    let textures = [texture(e), texture(e), texture(e)];
    let held = texture(e);
    stand_in(e, &log, DELETE_FN, Ret::default());
    let made: HashMap<Vec<u8>, u32> = [
        b"alpha.dds".to_vec(),
        b"color.dds".to_vec(),
        b"flare.dds".to_vec(),
    ]
    .into_iter()
    .zip(textures)
    .collect();
    let paths: Rc<RefCell<Vec<Vec<u8>>>> = Rc::default();
    let (p, l) = (paths.clone(), log.clone());
    e.register_double(CREATE_TEXTURE_IMAGE, move |e, a| {
        let path = e.mem.cstr(a[1]);
        if let Some(&t) = made.get(&path) {
            e.mem.set_u32(a[2], t);
        }
        p.borrow_mut().push(path);
        l.borrow_mut()
            .push((CREATE_TEXTURE_IMAGE, vec![a[0], a[3], a[4]]));
        Ret::default()
    });
    let properties = [e.mem.alloc(0x70), e.mem.alloc(0x70)];
    e.mem.set_u32(properties[0] + SPLATTER_TEXTURES, held);
    let children = e.mem.alloc(8);
    for (i, property) in properties.iter().enumerate() {
        let shape = e.mem.alloc(0xc4);
        e.mem.set_u32(shape + SHADER_PROPERTY, *property);
        e.mem.set_u32(children + 4 * i as u32, shape);
    }
    let node = e.mem.alloc(0xac);
    e.mem.set_u32(node + NODE_CHILDREN, children);
    stand_in(e, &log, CREATE_GEOMETRY, node.into_ret());
    let extra = e.mem.alloc(SPLATTER_EXTRA_DATA_SIZE);
    stand_in(e, &log, NI_NEW, extra.into_ret());
    let l = log.clone();
    e.register_double(SPLATTER_EXTRA_DATA, move |e, a| {
        let mut words = vec![a[0]];
        words.extend((0..4).map(|i| e.mem.u32(a[1] + 4 * i)));
        l.borrow_mut().push((SPLATTER_EXTRA_DATA, words));
        a[0].into_ret()
    });
    stand_in(e, &log, ADD_EXTRA_DATA, 1u32.into_ret());
    let root_vtable = e.mem.alloc(0x100);
    e.mem.set_u32(root_vtable + ATTACH_CHILD_SLOT, ATTACH_FN);
    let root = e.mem.alloc(0xac);
    e.mem.set_u32(root, root_vtable);
    e.mem.set_u32(SPLATTER_ROOT, root);
    stand_in(e, &log, ATTACH_FN, Ret::default());
    stand_in(e, &log, SET_FADE_SOURCE_RECURSE, Ret::default());
    let l = log.clone();
    e.register_double(NI_UPDATE, move |e, a| {
        let mut words = vec![a[0], e.mem.u32(a[1])];
        words.extend((4..9).map(|i| u32::from(e.mem.u8(a[1] + i))));
        l.borrow_mut().push((NI_UPDATE, words));
        Ret::default()
    });
    e.mem.set_u8(SPLATTER_ENABLED, u8::from(enabled));
    e.mem.set_u8(IS_HDR, u8::from(hdr));
    e.mem.set_u32(SPLATTER_COUNT, 5);
    e.mem.set_u8(NO_FADE, 7);
    Splatter {
        tes,
        textures,
        held,
        node,
        properties,
        extra,
        root,
        log,
        paths,
    }
}

/// TriggerScreenSplatterEx's arguments: the count, duration 2.5, size 1.5, opacity 0.75, the three
/// paths, and the no-fade integer when given.
fn splatter_args(count: i32, paths: [&[u8]; 3], no_fade: Option<i32>) -> Vec<Vec<u8>> {
    let mut args = vec![int(count), num(2.5), num(1.5), num(0.75)];
    args.extend(paths.map(s));
    args.extend(no_fade.map(int));
    args
}

/// The three paths that make the three textures.
const PATHS: [&[u8]; 3] = [b"alpha.dds", b"color.dds", b"flare.dds"];

/// The textures a property holds.
fn held(e: &Engine, property: u32) -> [u32; 2] {
    [0, 1].map(|i| e.mem.u32(property + SPLATTER_TEXTURES + 4 * i))
}

/// TriggerScreenSplatterEx with three paths and HDR on: each texture made (`CreateTextureImage` on
/// the TES, its two flags off), the no-fade flag 1, then the splatter: the geometry (the count,
/// the size, the opacity), the game's count up by the count, a `BSCustomSplatterExtraData` (0x1C
/// bytes) made with age 0, the duration, alpha 1 and the count and added to the node, the alpha
/// and colour textures on the first shape's property (the texture it held let go: deleted at a
/// count of 0) and the flare on the second's, each counted up, the node attached to the splatter
/// root (first available), its fade source the extra data's alpha (+0x14), and the root updated
/// with zeroed update data; the result 1.
#[test]
fn a_splatter_is_made_with_the_three_textures() {
    let mut e = engine();
    let sp = splatter(&mut e, true, true);
    let args = splatter_args(4, PATHS, Some(1));
    let r = run(&mut e, TRIGGER_SCREEN_SPLATTER_EX, 0, &args, 9.0);
    assert_eq!(r, (1, 1.0));
    assert_eq!(*sp.paths.borrow(), PATHS.map(<[u8]>::to_vec).to_vec());
    let made = (CREATE_TEXTURE_IMAGE, vec![sp.tes, 0, 0]);
    let geometry = vec![4, 1.5f32.to_bits(), 0.75f32.to_bits()];
    let data = vec![sp.extra, 0, 2.5f32.to_bits(), 1.0f32.to_bits(), 4];
    assert_eq!(
        *sp.log.borrow(),
        vec![
            made.clone(),
            made.clone(),
            made,
            (CREATE_GEOMETRY, geometry),
            (NI_NEW, vec![SPLATTER_EXTRA_DATA_SIZE]),
            (SPLATTER_EXTRA_DATA, data),
            (ADD_EXTRA_DATA, vec![sp.node, sp.extra]),
            (DELETE_FN, vec![sp.held]),
            (ATTACH_FN, vec![sp.root, sp.node, 1]),
            (SET_FADE_SOURCE_RECURSE, vec![sp.node, sp.extra + 0x14]),
            (NI_UPDATE, vec![sp.root, 0, 0, 0, 0, 0, 0]),
        ]
    );
    assert_eq!(e.mem.u8(NO_FADE), 1);
    assert_eq!(e.mem.u32(SPLATTER_COUNT), 9);
    assert_eq!(held(&e, sp.properties[0]), [sp.textures[0], sp.textures[1]]);
    assert_eq!(held(&e, sp.properties[1])[0], sp.textures[2]);
    for t in sp.textures {
        assert_eq!(e.mem.u32(t + REF_COUNT), 2);
    }
    assert_eq!(e.mem.u32(sp.held + REF_COUNT), 0);
}

/// With HDR off the flare is not set; a path that makes no texture leaves its slot as it is; a
/// texture the property already holds is neither let go nor counted up again.
#[test]
fn only_the_textures_made_are_set() {
    let mut e = engine();
    let sp = splatter(&mut e, true, false);
    e.mem
        .set_u32(sp.properties[0] + SPLATTER_TEXTURES, sp.textures[0]);
    e.mem
        .set_u32(sp.properties[0] + SPLATTER_TEXTURES + 4, sp.held);
    let args = splatter_args(1, [b"alpha.dds", b"none.dds", b"flare.dds"], None);
    let r = run(&mut e, TRIGGER_SCREEN_SPLATTER_EX, 0, &args, 9.0);
    assert_eq!(r, (1, 1.0));
    assert_eq!(held(&e, sp.properties[0]), [sp.textures[0], sp.held]);
    assert_eq!(held(&e, sp.properties[1]), [0, 0]);
    assert_eq!(e.mem.u32(sp.textures[0] + REF_COUNT), 1);
    assert_eq!(e.mem.u32(sp.textures[2] + REF_COUNT), 1);
    assert_eq!(e.mem.u32(sp.held + REF_COUNT), 1);
    assert!(calls(&sp.log, DELETE_FN).is_empty());
    assert_eq!(e.mem.u8(NO_FADE), 0);
    assert_eq!(calls(&sp.log, ATTACH_FN).len(), 1);
}

/// With splatters disabled, or a count of 0, the textures are still made and the no-fade flag set
/// (0 for no integer), but no splatter is made; the result 1.
#[test]
fn no_splatter_while_disabled_or_for_none() {
    for (enabled, count) in [(false, 4), (true, 0)] {
        let mut e = engine();
        let sp = splatter(&mut e, enabled, true);
        let args = splatter_args(count, PATHS, None);
        let r = run(&mut e, TRIGGER_SCREEN_SPLATTER_EX, 0, &args, 9.0);
        assert_eq!(r, (1, 1.0));
        assert_eq!(calls(&sp.log, CREATE_TEXTURE_IMAGE).len(), 3);
        assert_eq!(sp.log.borrow().len(), 3);
        assert_eq!(e.mem.u8(NO_FADE), 0);
        assert_eq!(e.mem.u32(SPLATTER_COUNT), 5);
        assert_eq!(held(&e, sp.properties[0]), [sp.held, 0]);
    }
}

/// A failed read: the result 0 and the handler answers false; no texture made, the no-fade flag
/// left as it was.
#[test]
fn a_failed_read_answers_false() {
    let mut e = engine();
    let sp = splatter(&mut e, true, true);
    let mut args = splatter_args(4, PATHS, Some(1));
    args[0] = unreadable();
    let r = run(&mut e, TRIGGER_SCREEN_SPLATTER_EX, 0, &args, 9.0);
    assert_eq!(r, (0, 0.0));
    assert!(sp.log.borrow().is_empty());
    assert_eq!(e.mem.u8(NO_FADE), 7);
}

/// A path past JohnnyGuitar's `MAX_PATH` buffer, read whole (`NV_NVSE_LIST_GUARD`): handed on
/// whole, in a buffer of its own size, and the caller's frame above the command's own is left as
/// it was.
#[test]
fn a_long_path_read_whole_stays_in_its_buffer() {
    let mut e = engine();
    let sp = splatter(&mut e, true, true);
    nvse::commands::array::set_fix(&mut e, nvse::commands::array::LIST_GUARD, true);
    let long = vec![b'a'; 512];
    let args = splatter_args(
        4,
        [&b"alpha.dds"[..], b"color.dds", long.as_slice()],
        Some(1),
    );
    e.with_stack(0x800, |e, caller| {
        for i in 0..0x800 {
            e.mem.set_u8(caller.addr() + i, 0xcc);
        }
        assert_eq!(run(e, TRIGGER_SCREEN_SPLATTER_EX, 0, &args, 9.0), (1, 1.0));
        assert!((0..0x800).all(|i| e.mem.u8(caller.addr() + i) == 0xcc));
    });
    assert_eq!(
        *sp.paths.borrow(),
        [b"alpha.dds".to_vec(), b"color.dds".to_vec(), long]
    );
}
