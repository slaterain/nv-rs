//! What the systems' tests and their commands' tests share: JohnnyGuitar installed answering
//! "installed" with the game functions the systems call stood in, forms built in the test, and the
//! script's reference list a form argument names.

use crate::test_support::{self, SCRIPT};
use engine_core::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

/// The stand-ins a form's vtable slots call: true, false.
pub const TRUE_FN: u32 = 0x0f10_0000;
pub const FALSE_FN: u32 = 0x0f10_0010;

/// `test_support::engine(installed)` with the game's heap stood in (each allocation a fresh block,
/// each free logged in the answer), the exe's data pages the systems read mapped, and the two
/// slot stand-ins.
pub fn engine(installed: bool) -> (Engine, Rc<RefCell<Vec<u32>>>) {
    let mut e = test_support::engine(installed);
    for page in [0x011a_0000u32, 0x011c_a000, 0x011f_6000] {
        if !e.mem.is_mapped(page) {
            e.map(page, 0x1000);
        }
    }
    e.register_double(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
    let freed = Rc::new(RefCell::new(Vec::new()));
    let log = freed.clone();
    e.register_double(0x00aa_4060, move |_, a| {
        log.borrow_mut().push(a[1]);
        Ret::default()
    });
    e.register(TRUE_FN, |_, _| 1u32.into_ret());
    e.register(FALSE_FN, |_, _| 0u32.into_ret());
    (e, freed)
}

/// A vtable whose `IsReference` (+0xF0) and `IsActor` (+0x100) answer as given.
pub fn class(e: &mut Engine, reference: bool, actor: bool) -> u32 {
    let vtable = e.mem.alloc(0x200);
    let answer = |yes: bool| if yes { TRUE_FN } else { FALSE_FN };
    e.mem.set_u32(vtable + 0xf0, answer(reference));
    e.mem.set_u32(vtable + 0x100, answer(actor));
    vtable
}

/// A form of `vtable`, form type `kind` and id `id`, with room for a reference's fields.
pub fn form(e: &mut Engine, vtable: u32, kind: u8, id: u32) -> u32 {
    let form = e.mem.alloc(0x100);
    e.mem.set_u32(form, vtable);
    e.mem.set_u8(form + 4, kind);
    e.mem.set_u32(form + 0xc, id);
    form
}

/// The script's reference list holding `forms`: argument `r(1)` names the first.
pub fn refs(e: &mut Engine, forms: &[u32]) {
    let mut node = SCRIPT + 0x44;
    for (i, &form) in forms.iter().enumerate() {
        let var = e.mem.alloc(0x10);
        e.mem.set_u32(var + 8, form);
        e.mem.set_u32(node, var);
        let next = if i + 1 < forms.len() {
            e.mem.alloc(8)
        } else {
            0
        };
        e.mem.set_u32(node + 4, next);
        node = next;
    }
}

/// A form argument: reference `index` (from 1) of the script's list.
pub fn r(index: u16) -> Vec<u8> {
    let mut b = vec![b'r'];
    b.extend_from_slice(&index.to_le_bytes());
    b
}

/// A `BSSimpleList` of `items` (its first node answered).
pub fn list(e: &mut Engine, items: &[u32]) -> u32 {
    let first = e.mem.alloc(8);
    let mut node = first;
    for (i, &item) in items.iter().enumerate() {
        e.mem.set_u32(node, item);
        let next = if i + 1 < items.len() {
            e.mem.alloc(8)
        } else {
            0
        };
        e.mem.set_u32(node + 4, next);
        node = next;
    }
    first
}

/// The text at a guest address.
pub fn text(e: &Engine, at: u32) -> Vec<u8> {
    e.mem.cstr(at)
}

/// The calls a stand-in logged: its address and its words.
pub type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

/// `TESForm::GetFormByNumericID` (`004839C0`) stood in: the form of each `(id, form)`, else none.
pub fn forms_by_id(e: &mut Engine, forms: &[(u32, u32)]) {
    let forms = forms.to_vec();
    e.register_double(0x0048_39c0, move |_, a| {
        forms
            .iter()
            .find(|&&(id, _)| id == a[0])
            .map_or(0, |&(_, form)| form)
            .into_ret()
    });
}

/// The game functions a land's reload (`LandRemapping::ReloadModel`) calls.
pub const LAND_GET_DATA_X: u32 = 0x0053_3fd0;
pub const LAND_GET_DATA_Y: u32 = 0x0053_4010;
pub const GRASS_REMOVE: u32 = 0x00b6_1570;
pub const REMOVE_EXTRA_DATA: u32 = 0x00a5_be90;
pub const CELL_GET_MOPP: u32 = 0x0053_7b30;
pub const MOPP_KILL: u32 = 0x0062_1e60;
pub const LAND_UNLOAD: u32 = 0x0053_6d80;
pub const LAND_LOAD: u32 = 0x0053_5b90;
pub const LAND_ATTACH: u32 = 0x0053_74f0;
pub const CELL_SETUP_MOPP: u32 = 0x0055_35f0;
pub const ROOT_CAMERA: u32 = 0x0052_4c90;
pub const UPDATE_GRASS: u32 = 0x0057_d0a0;
/// Stand-ins a land node's vtable holds: `GetObjectByName` (+0x9C), `DetachChild` (+0xE8).
pub const NODE_FIND: u32 = 0x0f10_0100;
pub const NODE_DETACH: u32 = 0x0f10_0110;
/// The words the fixed strings' pointers hold: the texture percent tag and `DecalNode`.
pub const TEX_PERC_TAG: u32 = 0x0f20_0000;
pub const DECAL_NAME: u32 = 0x0f20_0010;
/// What the stand-ins answer: a land's cell X and Y, a cell's MOPP.
pub const CELL_X: i32 = 5;
pub const CELL_Y: i32 = -3;
pub const MOPP: u32 = 0x0f30_0000;

/// The game functions a land's reload calls stood in, each call logged: the cell X and Y
/// [`CELL_X`], [`CELL_Y`]; a cell's MOPP [`MOPP`]; `LoadVertices` true; the world's camera at
/// (1, 2, 3); a node's `GetObjectByName` answering the word at the node's +0x40 (its decal); the
/// fixed strings' pointers [`TEX_PERC_TAG`], [`DECAL_NAME`].
pub fn land_game(e: &mut Engine) -> Calls {
    for page in [0x011c_6000u32, 0x011f_9000] {
        if !e.mem.is_mapped(page) {
            e.map(page, 0x1000);
        }
    }
    e.mem.set_u32(0x011f_94bc, TEX_PERC_TAG);
    e.mem.set_u32(0x011c_61d4, DECAL_NAME);
    let camera = e.mem.alloc(0x100);
    e.mem.set_f32(camera + 0x8c, 1.0);
    e.mem.set_f32(camera + 0x90, 2.0);
    e.mem.set_f32(camera + 0x94, 3.0);
    let calls = Calls::default();
    let answers: [(u32, Option<u32>); 14] = [
        (LAND_GET_DATA_X, Some(CELL_X as u32)),
        (LAND_GET_DATA_Y, Some(CELL_Y as u32)),
        (GRASS_REMOVE, None),
        (REMOVE_EXTRA_DATA, None),
        (NODE_FIND, None),
        (NODE_DETACH, None),
        (CELL_GET_MOPP, Some(MOPP)),
        (MOPP_KILL, None),
        (LAND_UNLOAD, None),
        (LAND_LOAD, Some(1)),
        (LAND_ATTACH, None),
        (CELL_SETUP_MOPP, None),
        (ROOT_CAMERA, Some(camera)),
        (UPDATE_GRASS, None),
    ];
    for (at, answer) in answers {
        let log = calls.clone();
        e.register_double(at, move |e, a| {
            log.borrow_mut().push((at, a.to_vec()));
            match (at, answer) {
                (NODE_FIND, _) => e.mem.u32(a[0] + 0x40).into_ret(),
                (_, Some(v)) => v.into_ret(),
                (_, None) => Ret::default(),
            }
        });
    }
    calls
}

/// A land (type 0x42) with id `id` in `cell` (+0x20); when `loaded`, marked loaded (+0x1C bit 8)
/// with loaded data (+0x28) whose first quadrant's node (its vtable's `GetObjectByName` and
/// `DetachChild` the stand-ins) holds a decal (at +0x40). The land and that node (0 when not
/// loaded).
pub fn new_land(e: &mut Engine, id: u32, cell: u32, loaded: bool) -> (u32, u32) {
    let land = e.mem.alloc(0x40);
    e.mem.set_u8(land + 4, 0x42);
    e.mem.set_u32(land + 0xc, id);
    e.mem.set_u32(land + 0x20, cell);
    if !loaded {
        return (land, 0);
    }
    e.mem.set_u32(land + 0x1c, 8);
    let vtable = e.mem.alloc(0x100);
    e.mem.set_u32(vtable + 0x9c, NODE_FIND);
    e.mem.set_u32(vtable + 0xe8, NODE_DETACH);
    let node = e.mem.alloc(0x80);
    e.mem.set_u32(node, vtable);
    let decal = e.mem.alloc(0x10);
    e.mem.set_u32(node + 0x40, decal);
    let meshes = e.mem.alloc(0x10);
    e.mem.set_u32(meshes, node);
    let data = e.mem.alloc(0xa4);
    e.mem.set_u32(data, meshes);
    e.mem.set_u32(land + 0x28, data);
    (land, node)
}

/// The whole reload of a land [`new_land`] made loaded in `cell`, as the stand-ins log it.
pub fn reload_calls(e: &Engine, land: u32, node: u32, cell: u32) -> Vec<(u32, Vec<u32>)> {
    let decal = e.mem.u32(node + 0x40);
    let one = 1.0f32.to_bits();
    vec![
        (LAND_GET_DATA_X, vec![land]),
        (LAND_GET_DATA_Y, vec![land]),
        (GRASS_REMOVE, vec![CELL_X as u32, CELL_Y as u32]),
        (REMOVE_EXTRA_DATA, vec![node, TEX_PERC_TAG]),
        (NODE_FIND, vec![node, DECAL_NAME]),
        (NODE_DETACH, vec![node, decal]),
        (CELL_GET_MOPP, vec![cell]),
        (MOPP_KILL, vec![MOPP]),
        (LAND_UNLOAD, vec![land]),
        (LAND_LOAD, vec![land, 0]),
        (LAND_ATTACH, vec![land]),
        (CELL_SETUP_MOPP, vec![cell]),
        (ROOT_CAMERA, vec![]),
        (
            UPDATE_GRASS,
            vec![one, 2.0f32.to_bits(), 3.0f32.to_bits(), 0, one, 0, one],
        ),
    ]
}
