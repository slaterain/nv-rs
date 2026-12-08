//! Tests of `fn_actors`' commands, called through their records (and their condition evals),
//! with stand-ins of the exe's god mode test, the player's actor values and carry weight.

use super::*;
use crate::game::fixtures;
use crate::test_support::*;

/// Each opcode is its `SO_fn_Actors` slot's.
#[test]
fn the_opcodes_are_their_slots() {
    let slot = crate::table::slot(GET_IS_PLAYER_OVERENCUMBERED).unwrap();
    assert_eq!(
        (slot.name, slot.file),
        ("GetIsPlayerOverencumbered", "SO_fn_Actors")
    );
}

/// The player at `0x11DEA3C`: its actor value owner's `GetActorValueInt` answers the weight
/// (the word at `+0x200`) for code 0x2E, the carry weight stand-in the double at `+0x208`; god
/// mode the byte at `+0x210`.
const GET_AV_STAND_IN: u32 = 0x0fff_0008;
fn player(e: &mut Engine, weight: i32, max: f64, god: bool) -> u32 {
    let p = e.mem.alloc(0x300);
    let vtable = e.mem.alloc(0x10);
    e.mem.set_u32(vtable + GET_ACTOR_VALUE_INT, GET_AV_STAND_IN);
    e.mem.set_u32(p + AV_OWNER, vtable);
    e.mem.set_u32(p + 0x200, weight as u32);
    e.mem.set_f64(p + 0x208, max);
    e.mem.set_u8(p + 0x210, u8::from(god));
    e.mem.set_u32(crate::game::PLAYER, p);
    p
}

fn engine() -> Engine {
    let mut e = crate::test_support::engine(true);
    fixtures::install(&mut e);
    e.register(GET_AV_STAND_IN, |e, a| {
        assert_eq!(a[1], INVENTORY_WEIGHT);
        e.mem.u32(a[0] - AV_OWNER + 0x200).into_ret()
    });
    e.register(MAX_CARRY_WEIGHT, |e, a| Ret {
        st0: e.mem.f64(a[0] + 0x208),
        ..Ret::default()
    });
    e.register(IS_GOD_MODE, |e, _| {
        let p = e.mem.u32(crate::game::PLAYER);
        u32::from(e.mem.u8(p + 0x210)).into_ret()
    });
    e
}

/// GetIsPlayerOverencumbered: 1 only when the carry weight is below the inventory weight (equal
/// is not, nor a NaN carry weight); god mode answers 0 unless the argument (or the eval's first
/// parameter) asks to ignore it.
#[test]
fn overencumbered_compares_the_weights() {
    let mut e = engine();
    for (weight, max, answer) in [
        (151, 150.0, 1.0),
        (150, 150.0, 0.0),
        (150, 149.5, 1.0),
        (10, f64::NAN, 0.0),
        (-1, -1.5, 1.0),
    ] {
        player(&mut e, weight, max, false);
        assert_eq!(
            call(&mut e, GET_IS_PLAYER_OVERENCUMBERED, &[]),
            (1, answer),
            "{weight} over {max}"
        );
        assert_eq!(eval(&mut e, GET_IS_PLAYER_OVERENCUMBERED, 0, 0, 0), answer);
    }
    player(&mut e, 200, 150.0, true);
    assert_eq!(call(&mut e, GET_IS_PLAYER_OVERENCUMBERED, &[]), (1, 0.0));
    assert_eq!(eval(&mut e, GET_IS_PLAYER_OVERENCUMBERED, 0, 0, 0), 0.0);
    assert_eq!(
        call(&mut e, GET_IS_PLAYER_OVERENCUMBERED, &[int(1)]),
        (1, 1.0)
    );
    assert_eq!(eval(&mut e, GET_IS_PLAYER_OVERENCUMBERED, 0, 1, 0), 1.0);
}
