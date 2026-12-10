//! The scripts family: what every running script line goes through to get its values. The
//! expression evaluator (`CExpression`: its construction, the conversion of an infix text to
//! postfix, the tokenizer, `Eval` and its two stacks), the number tests its operands take, and the
//! operand reader (`005ac7a0`) with the two lookups it makes for each variable and referenced
//! object (`Script::GetReferencedObject`, `ScriptLocals::GetVariable`). Every mod's scripts run
//! through these, every frame: a HUD mod, the mod configuration menu and the UI organizer add
//! thousands of evaluated lines a frame.
//!
//! - [`expression`]: `CExpression`, `00593490` to `00594d40`;
//! - [`numbers`]: the text tests of an operand (`IsAnInteger`, `IsAFloat`);
//! - [`value`]: the operand reader and its two lookups;
//! - [`run`]: `Script::Run` and the run manager every script run goes through, a fresh runner, and
//!   the locals' variable set, action flags' clear and set, and the action lookup, and the two
//!   folded getters every run and line reads: the script's header (`this + 0x18`, `00500940`) and
//!   the frame timer's elapsed seconds (the float at +0xc, `0084d030`).
//!
//! What stays by address: the tokenizer (`00593870`; a built-in of it reaches every caller there),
//! the operand reader (`005ac7a0`, a script or frame function of `overridable.tsv`), the CRT's
//! `atol` and `atof`, the script command bodies no typed family covers, the error reports, and the
//! seams the extenders hook: xNVSE's command call inside `Eval` (`005949d4`), JIP LN's double
//! precision operators (`00593fbc`) and the seam before a command's handler in the operand reader
//! (`005acb9d`).
//!
//! Stage 1: the objects stay in guest memory where the game made them; each function stays
//! registered at its exe address. **Threads and floats.** Scripts run on the main thread and on the
//! AI threads (the package and combat scripts the middle-high process runs there), so the row says
//! [`Threads::Both`]. The values are doubles; an arithmetic step is native `f64` maths, rounded to
//! a float's 24 bits on the main thread (its x87 precision), as the exe's `FADD`, `FSUB`, `FMUL`
//! and `FDIV` round there (the exact x87 step only for a result below 2^-1000, where the x87's
//! wider exponent matters); logic, comparisons and integers are exact.

use engine_core::ptr::Ptr;
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{entry, AbiFn};

pub mod commands;
pub mod expression;
pub mod numbers;
pub mod run;
pub mod value;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(11);

/// `NV_TYPED=scripts`. Native code, so on by its differential tests and planted mutants (the
/// native-code rule of 2026-11-11) unless `NV_TYPED` says otherwise.
pub static SCRIPTS: Family = Family {
    name: "scripts",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

/// The family's functions, by exe address.
#[rustfmt::skip]
fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0059_3490, expression::construct(Ptr) -> Ptr),
        entry!(0x0059_4b60, expression::operator_stack_construct(Ptr) -> Ptr),
        entry!(0x0059_4c60, expression::operand_stack_construct(Ptr) -> Ptr),
        entry!(0x0059_34d0, expression::set_error(Ptr, u32)),
        entry!(0x0059_3500, expression::to_postfix(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x0059_3870, expression::next_token(Ptr, Ptr, Ptr, Ptr, bool, Ptr) -> u32),
        entry!(0x0059_3db0, expression::eval(Ptr, Ptr, u32, u32, u32, u32, i32, u8) -> f64),
        entry!(0x0059_4b80, expression::operator_push(Ptr, u32)),
        entry!(0x0059_4bc0, expression::operator_pop(Ptr) -> u32),
        entry!(0x0059_4c00, expression::operator_is_empty(Ptr) -> bool),
        entry!(0x0059_4c20, expression::operator_is_full(Ptr) -> bool),
        entry!(0x0059_4c40, expression::operator_clear(Ptr)),
        entry!(0x0059_4c80, expression::operand_push(Ptr, u32, u32, u32, u32)),
        entry!(0x0059_4cd0, expression::operand_pop(Ptr, Ptr) -> Ptr),
        entry!(0x0059_4d20, expression::operand_is_empty(Ptr) -> bool),
        entry!(0x0059_4d40, expression::operand_clear(Ptr)),
        entry!(0x004b_1230, numbers::is_an_integer(Ptr) -> bool),
        entry!(0x004b_12d0, numbers::is_a_float(Ptr) -> bool),
        entry!(0x005a_c7a0, value::read_operand(u32, u32, u32, u32, u32, u32, u32, u8) -> bool),
        entry!(0x005a_c4f0, value::referenced_object(Ptr, u32, u32) -> u32),
        entry!(0x005a_9140, value::get_variable(Ptr, u32, Ptr) -> f64),
        entry!(0x005a_c1e0, run::script_run(Ptr, u32, u32, u32, u8) -> bool),
        entry!(0x0050_0940, run::plus_18(Ptr) -> u32),
        entry!(0x0084_d030, run::float_at_c(Ptr) -> f64),
        entry!(0x005a_c340, run::run_effect_start(Ptr, u32, u32)),
        entry!(0x005a_c380, run::run_effect_finish(Ptr, u32, u32)),
        entry!(0x005a_c3c0, run::run_effect_update(Ptr, u32, u32, f32)),
        entry!(0x005e_24d0, run::manager_instance() -> Ptr),
        entry!(
            0x005e_2590,
            run::manager_run(Ptr, Ptr, Ptr, Ptr, Ptr, u8, u8, u8, f32) -> bool
        ),
        entry!(0x005e_0c60, run::construct_runner(Ptr) -> Ptr),
        entry!(0x005e_2850, run::runner_is_busy(Ptr) -> bool),
        entry!(0x005e_2730, run::manager_init_action_list(Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x005a_e2e0, run::forget_referenced_objects(Ptr)),
        entry!(0x005a_8ea0, run::clear_action_flags(Ptr)),
        entry!(0x005a_9290, run::set_variable(Ptr, u32, f64)),
        entry!(0x005a_90b0, run::find_action(Ptr, u32, bool) -> Ptr),
        entry!(0x005a_8e20, run::set_locals_action_flag(Ptr, u32, u32) -> bool),
        entry!(0x005c_8450, commands::a::script_get_disposition(commands::ScriptArgs) -> bool),
        entry!(0x005c_84b0, commands::a::fn_005c84b0(commands::ScriptArgs) -> bool),
        entry!(0x005c_84d0, commands::a::fn_005c84d0(commands::ScriptArgs) -> bool),
        entry!(0x005c_84f0, commands::a::fn_005c84f0(commands::ScriptArgs) -> bool),
        entry!(0x005c_8510, commands::a::script_mod_disposition(commands::ScriptArgs) -> bool),
        entry!(0x005c_85c0, commands::a::script_get_dead_count(commands::ScriptArgs) -> bool),
        entry!(0x005c_8620, commands::a::script_show_map(commands::ScriptArgs) -> bool),
        entry!(0x005c_9670, commands::a::script_set_alert_function(commands::ScriptArgs) -> bool),
        entry!(0x005c_9700, commands::a::fn_005c9700(commands::ScriptArgs) -> bool),
        entry!(0x005c_9720, commands::a::fn_005c9720(commands::ScriptArgs) -> bool),
        entry!(0x005c_9740, commands::a::fn_005c9740(commands::ScriptArgs) -> bool),
        entry!(0x005c_9790, commands::a::fn_005c9790(commands::ScriptArgs) -> bool),
        entry!(0x005c_98e0, commands::a::fn_005c98e0(commands::ScriptArgs) -> bool),
        entry!(0x005c_9980, commands::a::fn_005c9980(commands::ScriptArgs) -> bool),
        entry!(0x005c_9a00, commands::a::script_print_hdr_param_function() -> bool),
        entry!(0x005c_9b30, commands::a::fn_005c9b30(Ptr) -> f32),
        entry!(0x005c_9b50, commands::a::fn_005c9b50(Ptr) -> f32),
        entry!(0x005c_9b70, commands::a::fn_005c9b70(Ptr) -> f32),
        entry!(0x005c_9b90, commands::a::fn_005c9b90(Ptr) -> f32),
        entry!(0x005c_9bb0, commands::a::fn_005c9bb0(Ptr) -> f32),
        entry!(0x005c_9bd0, commands::a::fn_005c9bd0(Ptr) -> f32),
        entry!(0x005c_9bf0, commands::a::fn_005c9bf0(Ptr) -> f32),
        entry!(0x005c_9c10, commands::a::fn_005c9c10(Ptr) -> f32),
        entry!(0x005c_9c30, commands::a::fn_005c9c30(Ptr) -> f32),
        entry!(0x005c_9c50, commands::a::fn_005c9c50(Ptr) -> f32),
        entry!(0x005c_9c70, commands::a::fn_005c9c70(Ptr) -> f32),
        entry!(0x005c_9c90, commands::a::fn_005c9c90(Ptr) -> f32),
        entry!(0x005c_9cb0, commands::a::fn_005c9cb0(Ptr) -> f32),
        entry!(0x005c_9cd0, commands::a::fn_005c9cd0(Ptr) -> f32),
        entry!(0x005c_9cf0, commands::a::fn_005c9cf0(commands::ScriptArgs) -> bool),
        entry!(0x005c_a4f0, commands::a::fn_005ca4f0(Ptr) -> bool),
        entry!(0x005c_ad20, commands::b::fn_005cad20(commands::ScriptArgs) -> bool),
        entry!(0x005c_ae30, commands::b::fn_005cae30(commands::ScriptArgs) -> bool),
        entry!(
            0x005c_af40,
            commands::b::script_get_player_controls_disabled_function(commands::ScriptArgs) -> bool
        ),
        entry!(0x005c_b050, commands::b::script_get_heading_angle_function(commands::ScriptArgs) -> bool),
        entry!(0x005c_b0c0, commands::b::script_pick_idle_function(commands::ScriptArgs) -> bool),
        entry!(0x005c_b2d0, commands::b::script_play_idle_function(commands::ScriptArgs) -> bool),
        entry!(
            0x005c_b580,
            commands::b::script_play_vats_cameras_function(commands::ScriptArgs) -> bool
        ),
        entry!(0x005c_b660, commands::b::fn_005cb660(commands::ScriptArgs) -> bool),
        entry!(
            0x005c_b690,
            commands::b::script_is_weapon_in_list_function(commands::ScriptArgs) -> bool
        ),
        entry!(0x005c_b6f0, commands::b::fn_005cb6f0(commands::ScriptArgs) -> bool),
        entry!(0x005c_b720, commands::b::fn_005cb720(commands::ScriptArgs) -> bool),
        entry!(0x005c_b750, commands::b::fn_005cb750(commands::ScriptArgs) -> bool),
        entry!(0x005c_b780, commands::b::fn_005cb780(commands::ScriptArgs) -> bool),
        entry!(0x005c_b7b0, commands::b::fn_005cb7b0(commands::ScriptArgs) -> bool),
        entry!(
            0x005c_b7e0,
            commands::b::script_is_weapon_skill_type_function(commands::ScriptArgs) -> bool
        ),
        entry!(0x005c_b850, commands::b::fn_005cb850(commands::ScriptArgs) -> bool),
        entry!(0x005c_b880, commands::b::fn_005cb880(commands::ScriptArgs) -> bool),
        entry!(0x005c_b8b0, commands::b::fn_005cb8b0(commands::ScriptArgs) -> bool),
        entry!(
            0x005c_b8e0,
            commands::b::script_show_quest_targets_function(commands::ScriptArgs) -> bool
        ),
        entry!(0x005c_bb50, commands::c::fn_005cbb50(Ptr) -> u32),
        entry!(0x005c_bb70, commands::c::fn_005cbb70(Ptr) -> u32),
        entry!(0x005c_bbb0, commands::c::fn_005cbbb0(commands::ScriptArgs) -> bool),
        entry!(0x005c_bd90, commands::c::fn_005cbd90(u32, u32, u32) -> u32),
        entry!(0x005c_bdb0, commands::c::fn_005cbdb0(commands::ScriptArgs) -> bool),
        entry!(0x005c_bf80, commands::c::script_lock_function(commands::ScriptArgs) -> bool),
        entry!(0x005c_c120, commands::c::script_unlock_function(commands::ScriptArgs) -> bool),
        entry!(0x005c_c240, commands::c::fn_005cc240(commands::ScriptArgs) -> bool),
        entry!(0x005c_c2f0, commands::c::script_get_crime_function(commands::ScriptArgs) -> bool),
        entry!(0x005c_c370, commands::c::fn_005cc370(commands::ScriptArgs) -> bool),
        entry!(0x005c_c3a0, commands::c::fn_005cc3a0(commands::ScriptArgs) -> bool),
        entry!(0x005c_c3d0, commands::c::fn_005cc3d0(commands::ScriptArgs) -> bool),
        entry!(0x005c_c400, commands::c::fn_005cc400(commands::ScriptArgs) -> bool),
        entry!(0x005c_c430, commands::c::fn_005cc430(commands::ScriptArgs) -> bool),
        entry!(0x005c_c460, commands::c::fn_005cc460(commands::ScriptArgs) -> bool),
        entry!(0x005c_c490, commands::c::fn_005cc490(commands::ScriptArgs) -> bool),
        entry!(0x005c_c4c0, commands::c::fn_005cc4c0(commands::ScriptArgs) -> bool),
        entry!(0x005c_c4f0, commands::c::fn_005cc4f0(commands::ScriptArgs) -> bool),
        entry!(0x005c_c7a0, commands::c::fn_005cc7a0(Ptr, u8)),
        entry!(0x005c_c7c0, commands::c::fn_005cc7c0(commands::ScriptArgs) -> bool),
        entry!(0x005c_c910, commands::c::fn_005cc910(commands::ScriptArgs) -> bool),
        entry!(0x005c_c940, commands::c::fn_005cc940(commands::ScriptArgs) -> bool),
        entry!(0x005c_c970, commands::c::script_add_flames_function(commands::ScriptArgs) -> bool),
        entry!(0x005c_ca50, commands::c::script_remove_flames_function(commands::ScriptArgs) -> bool),
        entry!(0x005c_caf0, commands::c::fn_005ccaf0(commands::ScriptArgs) -> bool),
        entry!(
            0x005c_cb20,
            commands::c::script_move_to_function_base(Ptr, Ptr, f32, f32, f32)
        ),
        entry!(0x005c_cf50, commands::c::script_move_to_function(commands::ScriptArgs) -> bool),
        entry!(0x005c_d0e0, commands::c::fn_005cd0e0(commands::ScriptArgs) -> bool),
        entry!(
            0x005c_d330,
            commands::c::script_move_to_quest_target_function(commands::ScriptArgs) -> bool
        ),
        entry!(
            0x005c_d440,
            commands::c::script_get_is_current_package_function(commands::ScriptArgs) -> bool
        ),
        entry!(0x005c_d4b0, commands::c::fn_005cd4b0(commands::ScriptArgs) -> bool),
        entry!(0x005c_d570, commands::c::fn_005cd570(commands::ScriptArgs) -> bool),
        entry!(0x005c_d590, commands::c::fn_005cd590(commands::ScriptArgs) -> bool),
        entry!(0x005c_d5b0, commands::c::script_wake_up_pc_function(commands::ScriptArgs) -> bool),
        entry!(0x005c_d630, commands::c::fn_005cd630(commands::ScriptArgs) -> bool),
        entry!(0x005c_d650, commands::c::fn_005cd650(commands::ScriptArgs) -> bool),
        entry!(
            0x005c_d750,
            commands::c::script_select_player_spell_function(commands::ScriptArgs) -> bool
        ),
        entry!(0x005c_d870, commands::c::fn_005cd870(commands::ScriptArgs) -> bool),
        entry!(0x005c_d8f0, commands::c::fn_005cd8f0(Ptr, u8)),
        entry!(0x005c_d910, commands::c::fn_005cd910(commands::ScriptArgs) -> bool),
    ]
}
