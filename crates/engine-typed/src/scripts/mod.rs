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
//!   the frame timer's elapsed seconds (the float at +0xc, `0084d030`);
//! - [`run_manager`]: the run manager's profiler, console echo, error report, error code, clear
//!   and script variable swap and load;
//! - [`condition`], [`quest`], [`quest_records`] and [`quest_stages`]: a condition list and its
//!   items (set-up, values, save and load, evaluation), a quest's record code and stage members,
//!   and a quest stage item's record code;
//! - [`vats`] and [`script_args`]: the VATS value command and its condition function, and the
//!   eight-word argument block of a script command body;
//! - [`messages`]: the message-box commands (`ShowMessage` and its formatter, the box's answer
//!   callback and reset, the answer reader) and [`race`]: `TESRace`'s constructor, destructor
//!   and data slots;
//! - [`dialogue`]: the dialogue commands (`SayTo`, `Say`, `ResetAI`, `EvaluatePackage`), the
//!   player command beside them and a dialogue item's deleting destructor.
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
pub mod condition;
pub mod dialogue;
pub mod expression;
pub mod messages;
pub mod numbers;
pub mod quest;
pub mod quest_records;
pub mod quest_stages;
pub mod race;
pub mod run;
pub mod run_manager;
pub mod script_args;
pub mod value;
pub mod vats;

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
        entry!(0x005e_1140, run_manager::profiler_add_seconds(Ptr, f32)),
        entry!(0x005e_23f0, run_manager::console_echo() -> u8),
        entry!(
            0x005e_2410,
            run_manager::report_error(Ptr, Ptr, u32, run_manager::VarArgs)
        ),
        entry!(0x005e_24b0, run_manager::set_error_code(Ptr, u32, u32)),
        entry!(0x005e_2550, run_manager::manager_clear(Ptr)),
        entry!(0x005e_2870, run_manager::swap_script_variable(Ptr)),
        entry!(0x005e_2a20, run_manager::script_variable_load(Ptr, Ptr)),
        entry!(0x0060_f240, quest_records::stage_data_construct(Ptr) -> Ptr),
        entry!(0x0060_f260, quest_records::stage_cleanup(Ptr)),
        entry!(0x0060_f2c0, quest_records::stage_find_item(Ptr, u8) -> u32),
        entry!(0x0060_f3a0, quest_records::stage_clear_item_list(Ptr)),
        entry!(
            0x0060_f410,
            quest_records::stage_item_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x0060_f5f0, quest_records::stage_item_destructor(Ptr)),
        entry!(0x0060_ff70, quest_records::quest_target_construct(Ptr) -> Ptr),
        entry!(0x0060_ffe0, quest_records::quest_target_destructor(Ptr)),
        entry!(0x0061_0040, quest_records::quest_target_init_item(Ptr, Ptr)),
        entry!(0x0061_0120, quest_records::quest_target_load(Ptr, Ptr)),
        entry!(0x0061_0190, quest_records::quest_target_flag_bit_0(Ptr) -> bool),
        entry!(
            0x0061_01b0,
            quest_records::quest_target_get_reference(Ptr, u8) -> Ptr
        ),
        entry!(0x0068_1220, condition::condition_set_up(Ptr, i32)),
        entry!(0x0068_1460, condition::condition_set_function(Ptr, u32)),
        entry!(0x0068_1490, condition::condition_value(Ptr) -> f32),
        entry!(0x0068_14e0, condition::condition_uses_global(Ptr) -> bool),
        entry!(0x0068_1500, condition::condition_set_value(Ptr, f32)),
        entry!(0x0068_1530, condition::condition_set_operator(Ptr, i32)),
        entry!(0x0068_1170, condition::condition_swap(Ptr)),
        entry!(
            0x0068_1600,
            condition::condition_evaluate(Ptr, u32, u32, Ptr) -> u8
        ),
        entry!(0x0068_0910, condition::condition_save(Ptr)),
        entry!(0x0068_0960, condition::condition_load(Ptr, Ptr)),
        entry!(0x0068_0a20, condition::condition_init_item(Ptr, u32)),
        entry!(0x0068_0a70, condition::condition_list_copy(Ptr, u32, u32)),
        entry!(0x0068_0b70, condition::condition_lists_differ(Ptr, u32) -> bool),
        entry!(0x0068_0c30, condition::condition_is_true(Ptr, u32, u32) -> bool),
        entry!(
            0x0068_0c60,
            condition::condition_is_true_ov2(Ptr, u32, u32, Ptr, u8) -> bool
        ),
        entry!(
            0x0068_0f70,
            condition::condition_get_condition_item(Ptr, i32) -> u32
        ),
        entry!(0x0068_11e0, condition::condition_item_construct(Ptr) -> Ptr),
        entry!(0x0068_1590, condition::condition_item_copy(Ptr, u32, u32)),
        entry!(0x0068_15d0, condition::condition_items_differ(Ptr, u32) -> bool),
        entry!(0x0068_1840, condition::condition_item_save(Ptr)),
        entry!(0x0068_1950, condition::condition_item_load(Ptr, Ptr)),
        entry!(0x0068_19e0, condition::condition_item_init_item(Ptr, u32)),
        entry!(0x0060_f6a0, quest_stages::stage_item_load(Ptr, Ptr) -> bool),
        entry!(
            0x0060_fa10,
            quest_stages::stage_item_init_item(Ptr, Ptr, Ptr)
        ),
        entry!(0x0060_fb60, quest_stages::stage_item_set_done(Ptr, u8)),
        entry!(0x0060_fd70, quest_stages::stage_item_completes(Ptr) -> bool),
        entry!(0x0060_fd90, quest_stages::stage_item_fails(Ptr) -> bool),
        entry!(
            0x0060_fdb0,
            quest_stages::stage_item_get_log_entry(Ptr, u32) -> u32
        ),
        entry!(0x0060_caf0, quest::tes_quest_set_failed(Ptr, u8)),
        entry!(0x0060_cba0, quest::quest_init_item(Ptr)),
        entry!(0x0060_cd00, quest::quest_set_data_bit_4(Ptr, u8)),
        entry!(0x0060_cd60, quest::tes_quest_save(Ptr)),
        entry!(0x0060_ce80, quest::quest_swap_delay(Ptr)),
        entry!(0x0060_ceb0, quest::quest_load(Ptr, Ptr) -> bool),
        entry!(0x0060_d490, quest::stage_item_set_log_entry(Ptr, u8)),
        entry!(0x0060_d4b0, quest::stage_item_set_index(Ptr, u8)),
        entry!(0x0060_d510, quest::tes_quest_set_stage_done(Ptr, u8) -> bool),
        entry!(0x0060_d5e0, quest::quest_data_bit_3(Ptr) -> bool),
        entry!(0x0060_d600, quest::tes_quest_stage_done_byte(Ptr, u8) -> u8),
        entry!(0x0060_d670, quest::tes_quest_raise_current_stage(Ptr)),
        entry!(0x0060_d700, quest::tes_quest_current_stage(Ptr) -> u8),
        entry!(0x0060_f210, quest::quest_stage_construct(Ptr) -> Ptr),
        entry!(0x0060_f320, quest::stage_init_items(Ptr, Ptr)),
        entry!(0x0060_f440, quest::quest_stage_load_data(Ptr, Ptr)),
        entry!(0x0060_f520, quest::quest_stage_item_construct(Ptr) -> Ptr),
        entry!(0x0060_f4a0, quest::quest_stage_mark_done(Ptr, Ptr, u8)),
        entry!(
            0x005c_8a50,
            dialogue::fn_005c8a50(script_args::ScriptArgs) -> bool
        ),
        entry!(
            0x005c_90d0,
            dialogue::dialogue_item_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x005c_9100, dialogue::say_to(script_args::ScriptArgs) -> bool),
        entry!(0x005c_9530, dialogue::reset_ai(script_args::ScriptArgs) -> bool),
        entry!(
            0x005c_95a0,
            dialogue::evaluate_package(script_args::ScriptArgs) -> bool
        ),
        entry!(
            0x005c_9610,
            dialogue::player_command(script_args::ScriptArgs) -> bool
        ),
        entry!(0x0061_0210, race::race_construct(Ptr) -> Ptr),
        entry!(0x0061_0430, race::race_text(Ptr) -> u32),
        entry!(0x0061_0470, race::race_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0061_04a0, race::body_model_construct(Ptr) -> Ptr),
        entry!(0x0061_04c0, race::race_destructor(Ptr)),
        entry!(0x0061_06a0, race::race_initialize_data(Ptr)),
        entry!(0x0061_0ac0, race::race_clear_data(Ptr)),
        entry!(
            0x005b_4550,
            messages::show_text_box(script_args::ScriptArgs) -> bool
        ),
        entry!(
            0x005b_4630,
            messages::show_message(script_args::ScriptArgs) -> bool
        ),
        entry!(0x005b_4940, messages::reset_message_answer()),
        entry!(
            0x005b_4960,
            messages::format_message_text(u32, u32, u32, u32, u32, u32, u32, Ptr, u32, u32) -> bool
        ),
        entry!(0x005b_4a70, messages::message_answer_callback()),
        entry!(
            0x005b_4a80,
            messages::message_answer(script_args::ScriptArgs) -> bool
        ),
        entry!(
            0x0059_4dc0,
            vats::get_vats_value_function(script_args::ScriptArgs) -> bool
        ),
        entry!(
            0x0059_4e40,
            vats::get_vats_value_condition_function(u32, i32, u32, Ptr) -> bool
        ),
    ]
}
