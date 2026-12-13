//! Tests of ShowOff's slots: pinned to the source's list and as they are written into the table.

use super::*;
use crate::slots::SLOTS;
use crate::test_support::*;
use nvse::table::{record_of, Record};

/// The rows of the committed list (`data/source-1.84.tsv`): tab-separated.
fn rows(text: &str) -> Vec<Vec<&str>> {
    text.lines()
        .map(|l| l.trim_end_matches('\r').split('\t').collect())
        .collect()
}

/// Every slot is the source's: opcode, return type, name, macro (the kind; the `ALT` ones and only
/// they have an alias), alias, needing a reference, parameter list, file.
#[test]
fn every_slot_is_the_sources() {
    let rows = rows(include_str!("../data/source-1.84.tsv"));
    assert_eq!(rows.len(), 215);
    assert_eq!(SLOTS.len(), 215);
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
            "COMMAND_PLUGIN_EXP"
            | "COMMAND_ALT_PLUGIN_EXP"
            | "COMMAND_PLUGIN_EXP_SAFE"
            | "COMMAND_ALT_PLUGIN_EXP_SAFE" => Kind::Expression,
            "CMD_COND_PLUGIN" | "CMD_ALT_COND_PLUGIN" => Kind::Condition,
            "CMD_COND_ONLY_PLUGIN" => Kind::ConditionOnly,
            other => panic!("{opcode:04x}: {other}"),
        };
        assert_eq!(
            row[3].contains("ALT"),
            !row[4].is_empty(),
            "{opcode:04x}: an alias exactly for an ALT macro"
        );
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
    for (i, slot) in SLOTS.iter().enumerate() {
        assert_eq!(slot.opcode, FIRST_OPCODE + i as u32, "consecutive");
    }
    assert_eq!(SLOTS[214].opcode, LAST_OPCODE);
}

/// The 1.84 release (`3df48c8`), not a later commit: 215 slots from `0x3C93` to `0x3D69`
/// (nothing past it, the `_DEBUG` registrations left out), the aliases text scripts call
/// (`CloseFileSO`, `GetINIFloat_Cached`), a plain command whose source has an unused eval
/// (`GetExplosionRefRadius`), the one condition-only command and an expression command of
/// ambiguous return.
#[test]
fn the_table_is_the_184_releases() {
    assert_eq!((FIRST_OPCODE, LAST_OPCODE), (0x3c93, 0x3d69));
    assert!(slot(0x3c92).is_none() && slot(0x3d6a).is_none());
    for (opcode, name, alias, kind) in [
        (0x3c93, "ModNumericGameSetting", "", Kind::Command),
        (
            0x3c96,
            "GetPlayerCanPickpocketEquippedItems",
            "GetPCCanStealEqItems",
            Kind::Condition,
        ),
        (0x3cf2, "GetExplosionRefRadius", "", Kind::Command),
        (0x3d1a, "ReadFromJSONFile", "ReadFromJSON", Kind::Expression),
        (
            0x3d29,
            "GetINIFloatOrDefault_Cached",
            "GetINIFloat_Cached",
            Kind::Expression,
        ),
        (
            0x3d2c,
            "ClearFileCacheShowOff",
            "CloseFileSO",
            Kind::Expression,
        ),
        (0x3d55, "GetHitLocationLingering", "", Kind::ConditionOnly),
        (0x3d69, "GetSpellUsageNumEx", "", Kind::Condition),
    ] {
        let s = slot(opcode).unwrap();
        assert_eq!(
            (s.name, s.alias, s.kind),
            (name, alias, kind),
            "{opcode:04x}"
        );
    }
    assert_eq!(slot(0x3d1a).unwrap().returns, AMB);
}

/// Installed: each slot's record has its names, its parameter count and list, its parser, its
/// flags and its return type, and handlers only where a module builds the command.
#[test]
fn installed_the_records_are_written() {
    let e = engine(true);
    assert_eq!(e.script_tables().max_opcode, LAST_OPCODE + 1);
    for slot in SLOTS.iter() {
        let r = Record::read(&e, record_of(&e, slot.opcode));
        assert_eq!(
            nvse::table::guest_text(&e, r.long_name),
            slot.name.as_bytes()
        );
        assert_eq!(
            nvse::table::guest_text(&e, r.short_name),
            slot.alias.as_bytes()
        );
        assert_eq!(r.opcode, slot.opcode);
        assert_eq!(r.needs_ref, u16::from(slot.needs_ref));
        assert_eq!(usize::from(r.param_count), slot.params.list.len());
        for (i, p) in slot.params.list.iter().enumerate() {
            let at = r.params + 12 * i as u32;
            assert_eq!(
                nvse::table::guest_text(&e, e.mem.u32(at)),
                p.name.as_bytes()
            );
            assert_eq!(e.mem.u32(at + 4), p.kind);
            assert_eq!(e.mem.u32(at + 8), u32::from(p.optional));
        }
        let parse = if slot.kind == Kind::Expression {
            nvse::table::EXPRESSION_PARSE
        } else {
            nvse::table::DEFAULT_PARSE
        };
        assert_eq!(r.parse, parse, "{:04x}", slot.opcode);
        assert_eq!(r.flags, slot.kind.flags(), "{:04x}", slot.opcode);
        let handlers = match crate::commands::all().find(|&&(op, _, _)| op == slot.opcode) {
            Some(&(_, execute, eval)) => (
                execute.map_or(0, |_| execute_address(slot.opcode)),
                eval.map_or(0, |_| nvse::table::eval_address(slot.opcode)),
            ),
            None => (0, 0),
        };
        assert_eq!((r.execute, r.eval), handlers, "{:04x}", slot.opcode);
        assert_eq!(nvse::table::return_type(&e, slot.opcode), slot.returns);
    }
}

/// Not installed: no record is written (the opcodes stay past xNVSE's table, as without the DLL),
/// and a built command's handlers go nowhere.
#[test]
fn not_installed_no_record() {
    let mut e = engine(false);
    assert!(e.script_tables().max_opcode <= FIRST_OPCODE);
    set_handlers(&mut e, 0x3c93, Some(echo), None);
    assert!(!e.is_registered(execute_address(0x3c93)));
}

/// A test command: the result is its float argument plus its string argument's length.
fn echo(e: &mut Engine, w: &[u32]) -> Ret {
    let a = nvse::CommandArgs::new(w);
    let read = nvse::commands::Read::of(e, &a);
    let value = f64::from(read.float(1, 0.0)) + read.text(0).len() as f64;
    a.set_result(e, value);
    nvse::handled(true)
}

/// A test condition eval (its words are not read here).
fn always(_: &mut Engine, _: &[u32]) -> Ret {
    nvse::handled(true)
}

/// A built command's execute goes into its record and gets its arguments through its parameter
/// list (`ModNumericGameSetting`: a string and a float).
#[test]
fn a_built_command_answers_through_its_record() {
    let mut e = engine(true);
    set_handlers(&mut e, 0x3c93, Some(echo), None);
    let r = Record::read(&e, record_of(&e, 0x3c93));
    assert_eq!((r.execute, r.eval), (execute_address(0x3c93), 0));
    assert_eq!(
        call(&mut e, 0x3c93, &[s(b"fJumpHeightMin"), num(2.5)]),
        (1, 16.5)
    );
}

/// A condition-only command (`GetHitLocationLingering`) gets an eval and no execute; a condition
/// command (`GetSpellUsageNumEx`) both.
#[test]
fn a_condition_only_command_has_no_execute() {
    let mut e = engine(true);
    set_handlers(&mut e, 0x3d55, None, Some(always));
    let r = Record::read(&e, record_of(&e, 0x3d55));
    assert_eq!(
        (r.execute, r.eval, r.flags),
        (0, nvse::table::eval_address(0x3d55), 1)
    );
    set_handlers(&mut e, 0x3d69, Some(echo), Some(always));
    let r = Record::read(&e, record_of(&e, 0x3d69));
    assert_eq!(
        (r.execute, r.eval, r.flags),
        (
            execute_address(0x3d69),
            nvse::table::eval_address(0x3d69),
            1
        )
    );
}

/// Handlers that do not match the slot's kind are refused: a plain command given an eval.
#[test]
#[should_panic(expected = "handlers that do not match its kind")]
fn handlers_must_match_the_kind() {
    let mut e = engine(true);
    set_handlers(&mut e, 0x3c93, Some(echo), Some(always));
}
