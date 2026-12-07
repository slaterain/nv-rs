//! Tests of `fn_av::alt`'s commands, called through their records, over stand-ins of the game's
//! actor value commands.

use super::*;
use crate::test_support::*;
use std::cell::RefCell;
use std::rc::Rc;

const FORWARDS: [(u32, &str, u32); 6] = [
    (GET_ACTOR_VALUE_ALT, "GetActorValueAlt", 0x005b_d8a0),
    (MOD_ACTOR_VALUE_ALT, "ModActorValueAlt", 0x005b_de40),
    (SET_ACTOR_VALUE_ALT, "SetActorValueAlt", 0x005b_dcd0),
    (FORCE_ACTOR_VALUE_ALT, "ForceActorValueAlt", 0x005b_e190),
    (DAMAGE_ACTOR_VALUE_ALT, "DamageActorValueAlt", 0x005b_df20),
    (RESTORE_ACTOR_VALUE_ALT, "RestoreActorValueAlt", 0x005b_e080),
];

/// Each opcode is its `fn_av` slot's.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name, _) in FORWARDS {
        let slot = crate::table::slot(opcode).unwrap();
        assert_eq!((slot.name, slot.file), (name, "fn_av"));
    }
}

/// Each command calls its game command once with the eight words it was given (so the game reads
/// them by JohnnyGuitar's parameters), and answers what the game command answers, true or false.
#[test]
fn each_command_forwards_its_call_to_the_games() {
    let mut e = engine(true);
    let calls = Rc::new(RefCell::new(Vec::new()));
    for (_, _, game) in FORWARDS {
        let calls = calls.clone();
        e.register_double(game, move |e, a| {
            calls.borrow_mut().push((game, a.to_vec()));
            e.mem.set_f64(a[6], f64::from(game));
            u32::from(game != 0x005b_d8a0).into_ret()
        });
    }
    for (opcode, _, game) in FORWARDS {
        calls.borrow_mut().clear();
        let words = line(&mut e, opcode, &[int(5), int(10)]);
        let execute = e.mem.u32(nvse::table::record_of(&e, opcode) + 0x18);
        let answer = e.call(execute, &words).eax & 0xff;
        assert_eq!(*calls.borrow(), vec![(game, words.to_vec())]);
        assert_eq!(answer, u32::from(game != 0x005b_d8a0));
        assert_eq!(e.mem.f64(RESULT), f64::from(game));
    }
}
