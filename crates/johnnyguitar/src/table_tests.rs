//! Tests of JohnnyGuitar's slots: pinned to the source's list and as they are written into the table.

use super::*;
use crate::slots::SLOTS;
use crate::test_support::*;

/// The rows of the committed list (`data/source-5.28.tsv`): tab-separated.
fn rows(text: &str) -> Vec<Vec<&str>> {
    text.lines()
        .map(|l| l.trim_end_matches('\r').split('\t').collect())
        .collect()
}

/// Every slot is the source's: opcode, return type, name, macro (the kind; the `ALT` ones and only
/// they have an alias), alias, needing a reference, parameter list, file.
#[test]
fn every_slot_is_the_sources() {
    let rows = rows(include_str!("../data/source-5.28.tsv"));
    assert_eq!(rows.len(), 375);
    assert_eq!(SLOTS.len(), 375);
    for (slot, row) in SLOTS.iter().zip(&rows) {
        let opcode = u32::from_str_radix(row[0], 16).unwrap();
        assert_eq!(slot.opcode, opcode);
        let returns = match row[1] {
            "Default" => NUM,
            "Form" => FORM,
            "String" => STR,
            "Array" => ARR,
            "Ambiguous" => AMB,
            other => panic!("{opcode:04x}: {other}"),
        };
        let kind = match row[3] {
            "COMMAND_PLUGIN" | "COMMAND_ALT_PLUGIN" => Kind::Command,
            "COMMAND_PLUGIN_EXP" => Kind::Expression,
            "CMD_COND_PLUGIN" | "CMD_ALT_COND_PLUGIN" => Kind::Condition,
            other => panic!("{opcode:04x}: {other}"),
        };
        assert_eq!(
            (
                slot.name,
                slot.returns,
                slot.kind,
                slot.alias,
                slot.needs_ref,
                slot.params.name,
                slot.file
            ),
            (row[2], returns, kind, row[4], row[5] == "1", row[6], row[7]),
            "{opcode:04x}"
        );
    }
    assert_eq!(SLOTS[0].opcode, FIRST_OPCODE);
    assert_eq!(SLOTS[374].opcode, LAST_OPCODE);
}

/// The 5.28 release (`0eaeb5f`), not a later development commit: 375 slots to `0x3276` (nothing
/// past it), its plain commands are not condition commands, `GetSequenceAnimGroup` needs no
/// reference and `PathToRef` takes 5.28's list. `GetTimePlayed` and `GetPipBoyMode` are built:
/// installed, they have an execute and no eval or condition flag.
#[test]
fn the_table_is_the_528_releases() {
    assert_eq!(LAST_OPCODE, 0x3276);
    assert!(slot(0x3277).is_none());
    assert_eq!(slot(0x3276).unwrap().name, "GetItemEffectString");
    for (opcode, name) in [
        (0x3102, "IsLevelUpMenuEnabled"),
        (0x3115, "GetJohnnyPatch"),
        (0x3121, "GetTimePlayed"),
        (0x3147, "GetLifeState"),
        (0x3162, "GetRunSpeed"),
        (0x3168, "GetPipBoyMode"),
        (0x316f, "GetSequenceAnimGroup"),
        (0x3187, "IsCompassHostile"),
        (0x31a7, "GetThresholdedActorValue"),
        (0x31e6, "GetMoonPhase"),
        (0x31f8, "IsRadioRefPlaying"),
        (0x320a, "HasHealthDamageEffect"),
        (0x3212, "GetExtraAccuracyPenaltyMult"),
        (0x3243, "GetGrenadeHoldTime"),
        (0x3245, "GetSaidOnce"),
        (0x325e, "GetYieldTimer"),
    ] {
        let s = slot(opcode).unwrap();
        assert_eq!((s.name, s.kind), (name, Kind::Command), "{opcode:04x}");
    }
    assert!(!slot(0x316f).unwrap().needs_ref);
    let path_to_ref = slot(0x323e).unwrap();
    assert_eq!(path_to_ref.name, "PathToRef");
    assert_eq!(
        path_to_ref.params.name,
        "kParams_OneRefOneOptionalFloatOneOptionalInt"
    );
    let e = engine(true);
    for opcode in [0x3121, 0x3168] {
        let record = nvse::table::record_of(&e, opcode);
        assert_ne!(e.mem.u32(record + 0x18), 0, "{opcode:04x}: an execute");
        assert_eq!(e.mem.u32(record + 0x20), 0, "{opcode:04x}: no eval");
        assert_eq!(
            e.mem.u32(record + 0x24),
            0,
            "{opcode:04x}: no condition flag"
        );
    }
}

/// Installed: each slot's record has its names, its parameter count and list, its flags and its
/// return type; a built command has its execute (and a condition its eval), an unbuilt one none.
#[test]
fn installed_the_records_are_written() {
    let e = engine(true);
    let lerp = nvse::table::record_of(&e, 0x3157);
    assert_eq!(nvse::table::guest_text(&e, e.mem.u32(lerp)), b"Lerp");
    assert_ne!(e.mem.u32(lerp + 0x18), 0, "built: an execute");
    let get_editor_id = nvse::table::record_of(&e, 0x3114);
    assert_eq!(
        nvse::table::guest_text(&e, e.mem.u32(get_editor_id + 4)),
        b"GetEdID"
    );
    assert_eq!(nvse::table::return_type(&e, 0x3114), STR);
    // An unbuilt one: named, no handler (a line calling it fails, as without the DLL).
    let unbuilt = SLOTS
        .iter()
        .find(|s| !crate::commands::all().any(|&(op, _, _)| op == s.opcode))
        .expect("an unbuilt slot");
    let record = nvse::table::record_of(&e, unbuilt.opcode);
    assert_eq!(
        nvse::table::guest_text(&e, e.mem.u32(record)),
        unbuilt.name.as_bytes()
    );
    assert_eq!(e.mem.u32(record + 0x18), 0);
}

/// Not installed: no record is written (the opcodes stay xNVSE's empty padding).
#[test]
fn not_installed_no_record() {
    let e = engine(false);
    assert!(e.script_tables().max_opcode <= FIRST_OPCODE);
}
