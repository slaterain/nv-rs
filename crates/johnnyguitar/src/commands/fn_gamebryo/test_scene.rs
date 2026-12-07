//! What the scene-graph commands' tests share: JohnnyGuitar installed with the game functions the
//! commands call stood in (the string table, one handle per text, the search by name, the property and controller
//! lookups, whether 3D work is queued), Gamebryo objects of given classes built here, and a call
//! on a reference through a command's record.

use super::scene::{ADD_STRING, GET_CONTROLLER, GET_OBJECT_BY_NAME, STRING_COUNT};
use crate::test_support::{line, RESULT};
use engine_core::prelude::*;
use nvse::vars::{Container, Data};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

/// The calls a stand-in saw: its address and words.
pub type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

/// What a lookup stand-in answers for a key.
pub type Answers<K> = Rc<RefCell<HashMap<K, u32>>>;

/// `NiAVObject::GetProperty` and `AILinearTaskThreadManager::ShouldQueue3DTask`.
pub const GET_PROPERTY: u32 = 0x00a5_9d30;
pub const SHOULD_QUEUE_3D_TASK: u32 = 0x008c_7aa0;

/// The player's pointer (`*011DEA3C`).
pub const PLAYER: u32 = 0x011d_ea3c;

/// The vtable slots the commands call on objects: `DeleteThis` (+4), `GetRTTI` (+8), `IsNode`
/// (+0xC), `TESObjectREFR::Get3D` (+0x1D0).
pub const DELETE_THIS: u32 = 4;
pub const GET_RTTI: u32 = 8;
pub const IS_NODE: u32 = 0xc;
pub const GET_3D: u32 = 0x1d0;

/// `TESObjectREFR`'s form type (`TESForm::typeID`, +4).
pub const REFERENCE_TYPE: u8 = 0x3a;

/// The stand-ins and what they answer.
pub struct World {
    pub e: Engine,
    pub log: Log,
    /// Each handle the string table made, and its text.
    pub names: Rc<RefCell<HashMap<u32, Vec<u8>>>>,
    /// The object the search finds under a scene by a name.
    pub objects: Answers<(u32, Vec<u8>)>,
    /// The texts the searches by name looked for, in order (read at each search, as the
    /// `NiFixedString` it is given lives on the command's stack only for the call).
    searches: Rc<RefCell<Vec<Vec<u8>>>>,
    /// An object's property of a type.
    pub properties: Answers<(u32, u32)>,
    /// An object's controller of a class.
    pub controllers: Answers<(u32, u32)>,
    /// Whether the game asks for 3D work to be queued.
    pub queue: Rc<Cell<bool>>,
    /// The next free address for a stand-in function.
    next_fn: u32,
}

impl World {
    /// JohnnyGuitar installed answering "installed", the pages of the exe's data the commands
    /// read or the tests build classes in mapped (with the page of the classes the tests make up,
    /// `0F000000`, whose records are roots: no base), the stand-ins registered.
    pub fn new() -> World {
        let mut e = crate::test_support::engine(true);
        for page in [
            0x011a_b000u32,
            0x011d_e000,
            0x011f_3000,
            0x011f_5000,
            0x0120_2000,
            0x0f00_0000,
        ] {
            if !e.mem.is_mapped(page) {
                e.map(page, 0x1000);
            }
        }
        let log: Log = Rc::default();
        let names: Rc<RefCell<HashMap<u32, Vec<u8>>>> = Rc::default();
        let table = names.clone();
        e.register_double(ADD_STRING, move |e, a| {
            let text = e.mem.cstr(a[0]);
            let handle = intern(e, &table, &text);
            let count = e.mem.u32(handle - STRING_COUNT);
            e.mem.set_u32(handle - STRING_COUNT, count + 1);
            handle.into_ret()
        });
        let objects: Answers<(u32, Vec<u8>)> = Rc::default();
        let searches: Rc<RefCell<Vec<Vec<u8>>>> = Rc::default();
        let (table, found, l, searched) = (
            names.clone(),
            objects.clone(),
            log.clone(),
            searches.clone(),
        );
        e.register_double(GET_OBJECT_BY_NAME, move |e, a| {
            l.borrow_mut().push((GET_OBJECT_BY_NAME, a.to_vec()));
            let name = table.borrow()[&e.mem.u32(a[1])].clone();
            searched.borrow_mut().push(name.clone());
            let object = found.borrow().get(&(a[0], name)).copied();
            object.unwrap_or(0).into_ret()
        });
        let properties: Answers<(u32, u32)> = Rc::default();
        let (found, l) = (properties.clone(), log.clone());
        e.register_double(GET_PROPERTY, move |_, a| {
            l.borrow_mut().push((GET_PROPERTY, a.to_vec()));
            let property = found.borrow().get(&(a[0], a[1])).copied();
            property.unwrap_or(0).into_ret()
        });
        let controllers: Answers<(u32, u32)> = Rc::default();
        let found = controllers.clone();
        e.register_double(GET_CONTROLLER, move |_, a| {
            let controller = found.borrow().get(&(a[0], a[1])).copied();
            controller.unwrap_or(0).into_ret()
        });
        let queue = Rc::new(Cell::new(false));
        let asked = queue.clone();
        e.register_double(SHOULD_QUEUE_3D_TASK, move |_, _| {
            u32::from(asked.get()).into_ret()
        });
        World {
            e,
            log,
            names,
            objects,
            searches,
            properties,
            controllers,
            queue,
            next_fn: 0x0f40_0000,
        }
    }

    /// The string table's handle of `text` (made with its count 1 when new).
    pub fn handle(&mut self, text: &[u8]) -> u32 {
        intern(&mut self.e, &self.names, text)
    }

    /// A function (at `at`, or at a new address) that logs its words, then the three words of the
    /// `NiUpdateData` its word `data` points at when given; it answers 0.
    pub fn update_function(&mut self, at: Option<u32>, data: Option<usize>) -> u32 {
        let at = at.unwrap_or_else(|| {
            self.next_fn += 0x10;
            self.next_fn - 0x10
        });
        let log = self.log.clone();
        self.e.register_double(at, move |e, a| {
            let mut words = a.to_vec();
            if let Some(i) = data {
                words.extend((0..3).map(|k| e.mem.u32(a[i] + 4 * k)));
            }
            log.borrow_mut().push((at, words));
            Ret::default()
        });
        at
    }

    /// A function at a new address that logs its words and answers `ret`.
    pub fn function(&mut self, ret: Ret) -> u32 {
        let at = self.next_fn;
        self.next_fn += 0x10;
        let log = self.log.clone();
        self.e.register_double(at, move |_, a| {
            log.borrow_mut().push((at, a.to_vec()));
            ret
        });
        at
    }

    /// A function at a new address that answers `this` (its first word).
    pub fn returns_this(&mut self) -> u32 {
        let at = self.next_fn;
        self.next_fn += 0x10;
        self.e.register_double(at, |_, a| a[0].into_ret());
        at
    }

    /// A vtable of a class: `GetRTTI` answers `rtti`, `IsNode` the object for a node, else 0; every
    /// other slot 0 until set.
    pub fn class(&mut self, rtti: u32, node: bool) -> u32 {
        let vtable = self.e.mem.alloc(0x800);
        let get_rtti = self.function(rtti.into_ret());
        self.e.mem.set_u32(vtable + GET_RTTI, get_rtti);
        let is_node = if node {
            self.returns_this()
        } else {
            self.function(Ret::default())
        };
        self.e.mem.set_u32(vtable + IS_NODE, is_node);
        vtable
    }

    /// An object of the vtable, its reference count 1, with room for any class's fields.
    pub fn object(&mut self, vtable: u32) -> u32 {
        let object = self.e.mem.alloc(0x200);
        self.e.mem.set_u32(object, vtable);
        self.e.mem.set_u32(object + 4, 1);
        object
    }

    /// The class record at `rtti` (an exe address the commands compare with) given `base`.
    pub fn rtti(&mut self, rtti: u32, base: u32) {
        self.e.mem.set_u32(rtti + 4, base);
    }

    /// `name` found under `scene` as `object`.
    pub fn named(&mut self, scene: u32, name: &[u8], object: u32) {
        self.objects
            .borrow_mut()
            .insert((scene, name.to_vec()), object);
    }

    /// A reference (not the player; its form type `TESObjectREFR`, 0x3A, at +4, as xNVSE's
    /// reader checks a reference argument's) whose `Get3D` answers `root`.
    pub fn reference(&mut self, root: u32) -> u32 {
        let vtable = self.e.mem.alloc(0x800);
        let get_3d = self.function(root.into_ret());
        self.e.mem.set_u32(vtable + GET_3D, get_3d);
        let reference = self.e.mem.alloc(0x100);
        self.e.mem.set_u32(reference, vtable);
        self.e.mem.set_u8(reference + 4, REFERENCE_TYPE);
        reference
    }

    /// The words of the calls to `addr`.
    pub fn calls(&self, addr: u32) -> Vec<Vec<u32>> {
        self.log
            .borrow()
            .iter()
            .filter(|(at, _)| *at == addr)
            .map(|(_, words)| words.clone())
            .collect()
    }

    /// The texts the searches by name looked for, in order.
    pub fn searched(&self) -> Vec<Vec<u8>> {
        self.searches.borrow().clone()
    }

    /// Whether every handle the string table gave is back to the count it was made with (each
    /// `AddString` taken down again).
    pub fn names_released(&self) -> bool {
        self.names
            .borrow()
            .keys()
            .all(|&h| self.e.mem.u32(h - STRING_COUNT) == 1)
    }

    /// Calls `opcode` on `this` with `args`, the result 9 before: the handler's `al` and the
    /// result.
    pub fn call_on(&mut self, opcode: u32, this: u32, args: &[Vec<u8>]) -> (u32, f64) {
        let mut words = line(&mut self.e, opcode, args);
        words[2] = this;
        self.e.mem.set_f64(RESULT, 9.0);
        let record = nvse::table::record_of(&self.e, opcode);
        let execute = self.e.mem.u32(record + 0x18);
        let ok = self.e.call(execute, &words).eax & 0xff;
        (ok, self.e.mem.f64(RESULT))
    }
}

/// The table's handle of `text`: the one it has, else a new one with its count 1 (8 bytes before
/// it), as the game's table keeps one handle per text.
fn intern(e: &mut Engine, names: &RefCell<HashMap<u32, Vec<u8>>>, text: &[u8]) -> u32 {
    let known = names
        .borrow()
        .iter()
        .find(|(_, t)| t.as_slice() == text)
        .map(|(&h, _)| h);
    known.unwrap_or_else(|| {
        let handle = e.mem.alloc(0x40) + STRING_COUNT;
        e.mem.set_u32(handle - STRING_COUNT, 1);
        names.borrow_mut().insert(handle, text.to_vec());
        handle
    })
}

/// The console's lines, as printed.
pub type Printed = Rc<RefCell<Vec<String>>>;

/// Console mode on, each print's line kept, formatted from its format and words (`%s` a text,
/// `%f` a double, `%u` a word).
pub fn console(e: &mut Engine) -> Printed {
    let console = e.mem.alloc(0x10);
    e.register(0x005e_23f0, |_, _| 1u32.into_ret());
    e.register_double(0x0071_b160, move |_, _| console.into_ret());
    let printed: Printed = Rc::default();
    let p = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        let format = e.mem.cstr(a[1]);
        let mut words = a[2];
        let mut line = String::new();
        let mut i = 0;
        while i < format.len() {
            if format[i] == b'%' && i + 1 < format.len() {
                match format[i + 1] {
                    b's' => {
                        let text = e.mem.cstr(e.mem.u32(words));
                        line.push_str(&String::from_utf8_lossy(&text));
                        words += 4;
                    }
                    b'f' => {
                        line.push_str(&format!("{:.6}", e.mem.f64(words)));
                        words += 8;
                    }
                    _ => {
                        line.push_str(&e.mem.u32(words).to_string());
                        words += 4;
                    }
                }
                i += 2;
            } else {
                line.push(char::from(format[i]));
                i += 1;
            }
        }
        p.borrow_mut().push(line);
        Ret::default()
    });
    printed
}

/// The numbers of the array a result names.
pub fn numbers(e: &Engine, id: f64) -> Vec<f64> {
    let array = nvse::vars::array(e, id as u32).expect("an array");
    match &array.elements {
        Container::Array(v) => v
            .iter()
            .map(|x| match x.data {
                Data::Number(n) => n,
                ref other => panic!("{other:?}"),
            })
            .collect(),
        _ => panic!("a packed array"),
    }
}

/// An argument the reader refuses: a global by script reference 0 (none), so the read fails.
pub fn unreadable() -> Vec<u8> {
    vec![b'G', 0, 0]
}
