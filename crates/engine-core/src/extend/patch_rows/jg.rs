//! JohnnyGuitar NVSE's seams and wraps: its editor-id restoration (`internal/JG/
//! EditorIDRestoration.cpp`, `InitHooks`), the first piece of JohnnyGuitar built in, step
//! "jg-edid", and the seams of its events (`JG/events/JohnnyEvents.cpp`), step "jg-events". Rows by
//! address, owner `super::JG`; the handlers are `crates/johnnyguitar`'s, in with its rows
//! ("JohnnyGuitar's editor ids", "JohnnyGuitar installed"). The vtable slots it writes (its getter
//! and setter on the form classes' +0x130 / +0x134, the nine classes that store a name wrapped,
//! `SleepWaitMenu`'s click handler, `RaceSexMenu`'s destructor, the actors' four process level
//! moves, `TESReputation`'s change mark) need no row.
//!
//! Step "jg-systems": the game seams of the JohnnyGuitar systems its setters fill (map marker
//! icons, reputation icons, NPC accuracy, dialogue response overrides, the barter filter, the barber
//! menu's sets; the 5.28 release's `JohnnyPatches::Install` and `JohnnyFixes::Install`), installed
//! while JohnnyGuitar answers "installed".

use super::super::Entry;
use super::JG;

const fn row(addr: u32) -> Entry {
    Entry {
        addr,
        owners: JG,
        step: "jg-edid",
    }
}

const fn systems(addr: u32) -> Entry {
    Entry {
        addr,
        owners: JG,
        step: "jg-systems",
    }
}

/// A seam of its events (`JG/events/JohnnyEvents.cpp`, `Hooks::Init`), in with JohnnyGuitar answering
/// "installed"; each translation reads [`crate::Engine::jg_events`] before asking it.
const fn event(addr: u32) -> Entry {
    Entry {
        addr,
        owners: JG,
        step: "jg-events",
    }
}

/// The seams (by address).
pub(in super::super) const SITES: &[Entry] = &[
    // `ReplaceCall(0x451CBA, hk_GetFormEditorID)`: `TESObjectCELL::GetCellName` 00451cb0.
    row(0x0045_1cba),
    // `WriteRelJump(0x4679F8, 0x467A84)`: the load's own insertion into the editor id map skipped
    // (`fn_00467780`'s registration of a loaded form).
    row(0x0046_79f8),
    // `PatchMemoryNop(.., 5)`: the hand registrations of GameYear, GameMonth, GameDay, GameHour,
    // GameDaysPassed, TimeScale (`GenerateDefaultObjects` 0046a370) ...
    row(0x0046_ca2b),
    row(0x0046_cb0d),
    row(0x0046_cbef),
    row(0x0046_ccd1),
    row(0x0046_cdaf),
    row(0x0046_ce91),
    // ... and PlayCredits.
    row(0x0046_dc77),
    // `ReplaceCall(0x48449A, hk_DetachEditorIDs)`: `TESForm::SetTemporary` 00484490's call of
    // `RemoveFromDataStructures` (the seam right after it).
    row(0x0048_449a),
    // `ReplaceCall(.., hk_GetFormEditorID)`: `TESForm::GetFormDetailedString` 004868f0,
    // `TESObjectCELL::SaveRenderFailureData` 005586e0, the reference's +0x130 (0055d480), its
    // `GetFormDetailedString` (0055d540), `InitItem` 0055d760 (three).
    row(0x0048_6903),
    // `WriteRelCall(0x4CB976, HandleTakeBackItem)`: `InventoryChanges::RemoveStolenItems` 004cb5f0's
    // removal of the item (`004c37d0`).
    event(0x004c_b976),
    // `RadioTuneOnHook<0x511816>` (a `ReplaceCall`): the activation 005113f0's radio call
    // (`008325b0`), the event after it.
    event(0x0051_1816),
    // `NPCAccuracy::Install`'s `HookNPCAccuracy<0x0524019>` (a `WriteRelCall` over the call):
    // FireWeapon's (00523150) call of the actor's stat 2 (008b0dd0) for the gun spread, its answer
    // times the multipliers.
    systems(0x0052_4019),
    // `WriteRelCall(0x55678A, ..)` and `(0x557053, HandleSeenDataUpdateEvent)`: the cell's extra
    // data list (`004610d0`) taken to store new seen data, in 00555f60 and
    // `TESObjectCELL::GetIntSeenSection` 00556ef0.
    event(0x0055_678a),
    event(0x0055_7053),
    row(0x0055_8796),
    row(0x0055_d498),
    row(0x0055_d683),
    row(0x0055_df83),
    row(0x0055_e076),
    row(0x0055_e0cc),
    // `WriteRelCall(0x572FF1, HandleLimbGoneEvent)`: `TESObjectREFR::SetDismembered` 00572fc0's
    // dismemberment (`00430410`).
    event(0x0057_2ff1),
    // `RadioTuneOnHook<0x579C64>` and `<0x57A23A>`: 00579ac0's radio calls (start, stop).
    event(0x0057_9c64),
    event(0x0057_a23a),
    // `ReplaceCall(0x58D7BC, hk_SetFormEditorID)`: `BGSDefaultObjectManager`'s constructor.
    row(0x0058_d7bc),
    // `WriteRelCall(0x5D4E5B, HandleAddPerkEvent)` (and the three bytes after it NOPed): the rank's
    // setting (the actor's slot +0x498) in `Script::AddPerkFunction` 005d4d90.
    event(0x005d_4e5b),
    // `WriteRelCall(0x5D4F89, HandleRemovePerkEvent)` (likewise): the removal (slot +0x49C) in the
    // RemovePerk command 005d4f00; JG's handler removes only a perk the actor has.
    event(0x005d_4f89),
    // `WriteRelCall(0x5F5C78, ..)` and `(0x5F6222, HandleChallengeCompleteEvent)`: a completed
    // challenge's kind (`006a1b60`) in 005f5950 and 005f6110.
    event(0x005f_5c78),
    event(0x005f_6222),
    // `WriteRelJump(0x60CA24, OnQuestStartStopEventAsm)`: the epilogue of 0060c9c0, the quest's
    // enabled bit set or cleared.
    event(0x0060_ca24),
    // `WriteRelCall(0x60CA78, HandleQuestComplete)`: the quest's name shown (`0077a480`) when
    // 0060ca30 sets the completed flag.
    event(0x0060_ca78),
    // `WriteRelCall(0x60CB5A, HandleQuestFail)`: `TESQuest::SetFailed` 0060caf0's quest name shown
    // (`0077a480`).
    event(0x0060_cb5a),
    // `ExtraReputationIcons::Install`'s call detours: the level box's icon (`006167d0`, both
    // paths of 006155f0) ...
    systems(0x0061_56a2),
    systems(0x0061_56fb),
    // ... and the change messages' icon setting strings (`00403df0`) in AddReputationExact
    // 00615730, RemoveReputationExact 00615a00, AddReputation 00615c90, RemoveReputation 00615fa0.
    systems(0x0061_5855),
    systems(0x0061_594c),
    systems(0x0061_5b19),
    systems(0x0061_5c04),
    systems(0x0061_5e06),
    systems(0x0061_5f0b),
    systems(0x0061_610a),
    systems(0x0061_6203),
    // `PatchMemoryNop(0x61A243, 5)`: the default topics' hand registration (0061a040).
    row(0x0061_a243),
    // `ReplaceCall(0x61DA92, hk_GetFormEditorID)`: `TESTopicInfo::GetFormDetailedString` 0061d950.
    row(0x0061_da92),
    // `WriteRelJump(0x66EE50, AVChangeEventAsm)`: the start of the change report 0066ee50; its
    // own info lookup, then the event when there is an info, then the report's callback test.
    event(0x0066_ee50),
    // `ReplaceCall(0x66FF57, hk_SetFormEditorID)`: `ActorValueInfo`'s constructor (0066fe40).
    row(0x0066_ff57),
    // `WriteRelCall(0x7052B8, HandleOnGeneralSubtitleEvent)`: `Interface::ShowSubtitle` 00705210's
    // `HUDMainMenu::ShowSubtitle` (`00774fd0`).
    event(0x0070_52b8),
    // `ReplaceCall(.., GetNameForConsole)`: the console's selected reference
    // (`InterfaceManager::DisplayCurrentPickRef` 00710ad0; `MenuConsole::Idle` below).
    row(0x0071_0bfc),
    // `InputSwitchHook<0x715CD5>`: `InterfaceManager::GetDefaultFocus`
    // 00715ca0's focus change (`00715860`) ...
    event(0x0071_5cd5),
    // ... and `<0x718059>`: `InterfaceManager::DoGamepad` 00717f80's.
    event(0x0071_8059),
    // `GetNameForConsole` again: `MenuConsole::Idle` 0071b210.
    row(0x0071_b748),
    // `BarterFilter::Install`'s `BarterLeftHook` and `BarterRightHook` (the pushed filter's address
    // replaced): `BarterMenu::DoClick` 0072d770's filter steps (both lists) ...
    systems(0x0072_da1c),
    systems(0x0072_daca),
    // ... and 0072dc30's refill (the player's list, the vendor's).
    systems(0x0072_e1be),
    systems(0x0072_e207),
    // `WriteRelCall(0x7630FD, HandleOnNPCResponseEvent)`: `DialogMenu::LoadNextScreen` 00762ff0's
    // move to the topic's next response (`0083e110`).
    event(0x0076_30fd),
    // `WriteRelCall(0x776010, HandleCrosshairEvent)`: `HUDMainMenu::SetInfoForRef` 00775a00's target
    // type
    // (`00579280`).
    event(0x0077_6010),
    // `ExtraUISounds::Install`'s `WriteRelCall(0x77A8E9, UIUpdateSoundHook)`:
    // `HUDMainMenu::UpdateQuestText` 0077a650's play of the quest notice's sound (00ad8830).
    systems(0x0077_a8e9),
    // `WriteRelCall(0x7865BD, HandleAddPerkEvent)`: the level-up menu's perk given (00786570).
    event(0x0078_65bd),
    // `ExtraMarkerIcons::Install` (`0x79D330` NOPs, the call at `0x79D332`): the world map marker's
    // icon path in `MapMenu::UpdateWorldMap` 0079cdb0.
    systems(0x0079_d330),
    // `RSMBarberHook::Install`'s `WriteRelCall`s over the race/sex menu's playable tests: the
    // facial hair list's head part test (`005e7a60`) in `RaceSexMenu::_Create` 007acb60 ...
    systems(0x007a_d35c),
    // ... and the hair test (`005fdf40`) in the hair list's refill 007af300 and in the
    // replacement hair's search after a race or sex change 007b1ca0.
    systems(0x007a_f35b),
    systems(0x007b_1d4a),
    // `WriteRelCall(0x7D6D73, HandleSettingsUpdate)`: the start menu's settings saved (007d6d70),
    // its first singleton (`0045d180`).
    event(0x007d_6d73),
    // `WriteRelCall(0x7E772D, HandleAddPerkEvent)`: the trait menu's trait given (007e76e0).
    event(0x007e_772d),
    // `DialogueResponseOverride::Install`'s `WriteRelJump(0x83D413, ..)`: the `DialogueResponse`
    // constructor's (0083d280) `RET 0x14`.
    systems(0x0083_d413),
    // `WriteRelCall(0x870244, HandleRenderGameEvent)` and `(0x8702A9, HandleRenderMenuEvent)`:
    // the world render (`008706b0`) of `Main::Swap` 0086ff70, in game mode and in rendered menu mode.
    event(0x0087_0244),
    event(0x0087_02a9),
    // `WriteRelCall(0x8752F2, SetViewmodelFrustumHook)`: the frame's second draw 00875110's
    // `NiCamera::SetViewFrustum` (00a6faf0) for the first-person view.
    systems(0x0087_52f2),
    // `WriteRelJump(0x89F4A4, OnDyingEventAsm)`: `Actor::Kill` 0089d900's epilogue, which every
    // return reaches (the common tail after its last sound handle destructor, and the jumps from
    // 0x89D95C, 0x89D985, 0x89DAEF and 0x89DF2A).
    event(0x0089_f4a4),
    // `WriteRelCall(0x8F24A1, GetExtraDataListHook)`: the take-back package 008f21f0's extra data
    // list of the actor (`005d43c0`) before its merchant container test.
    event(0x008f_24a1),
    // `WriteRelCall(0x943748, HandlePreRenderEvent)`: `PlayerCharacter::Update` 0093e860's dialogue
    // test (`007050d0`).
    event(0x0094_3748),
    // `CameraOverride::Install`'s `WriteRelCall`s over the camera node's `SetLocalTranslate`
    // (00440460) and `SetLocalRotate` (0043fa80): `PlayerCharacter::UpdateUFOCamera` 0094a8c0's
    // ...
    systems(0x0094_ad8a),
    systems(0x0094_ad9d),
    // ... and `PlayerCharacter::UpdateCamera` 0094ae40's.
    systems(0x0094_bdc2),
    systems(0x0094_bdd5),
    // `WriteRelJump(0xC5244A, NiCameraGetAltHook)` (5.28's JohnnyPatches.cpp): the camera copy at
    // the end of `BSSceneGraph::SetCameraFOV` 00c52020, with JohnnyGuitar answering "installed".
    row(0x00c5_244a),
];

/// The wraps.
pub(in super::super) const WRAPS: &[Entry] = &[
    // `WriteRelJump(0x474CB0, hk_GetFormEditorIDLength)`.
    row(0x0047_4cb0),
    // `WriteRelJump(0x483A00, hk_GetFormByEditorID)`: the lookup by name under JG's lock.
    row(0x0048_3a00),
];
