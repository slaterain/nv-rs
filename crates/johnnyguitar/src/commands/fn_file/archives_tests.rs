//! Tests of `IsBSALoaded`, called through its record, over a stand-in of the archive lookup.

use super::*;
use crate::test_support::*;
use std::cell::RefCell;
use std::rc::Rc;

/// The opcode is its `fn_file` slot's.
#[test]
fn the_opcode_is_its_slot() {
    let slot = crate::table::slot(IS_BSA_LOADED).unwrap();
    assert_eq!((slot.name, slot.file), ("IsBSALoaded", "fn_file"));
}

/// The name is looked up as `DATA\<name>` (cut to 259 bytes): 1 when the game has that archive
/// open, else 0; an empty name: 0, not looked up.
#[test]
fn loaded_archives_are_found_by_name() {
    let mut e = engine(true);
    let asked = Rc::new(RefCell::new(Vec::new()));
    let log = asked.clone();
    e.register_double(GET_ARCHIVE_BY_NAME, move |e, w| {
        let name = e.mem.cstr(w[0]);
        let found = name.eq_ignore_ascii_case(b"data\\Fallout - Meshes.bsa");
        log.borrow_mut().push(name);
        u32::from(found).wrapping_mul(0x0f00_0000).into_ret()
    });
    let loaded = |e: &mut Engine, name: &[u8]| call(e, IS_BSA_LOADED, &[s(name)]).1;
    assert_eq!(loaded(&mut e, b"Fallout - Meshes.bsa"), 1.0);
    assert_eq!(loaded(&mut e, b"Mod.bsa"), 0.0);
    assert_eq!(loaded(&mut e, b""), 0.0);
    let long = vec![b'a'; 259];
    assert_eq!(loaded(&mut e, &long), 0.0);
    let mut cut = b"DATA\\".to_vec();
    cut.extend_from_slice(&long[..254]);
    assert_eq!(
        *asked.borrow(),
        vec![
            b"DATA\\Fallout - Meshes.bsa".to_vec(),
            b"DATA\\Mod.bsa".to_vec(),
            cut
        ]
    );
}
