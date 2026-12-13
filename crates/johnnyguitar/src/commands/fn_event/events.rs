//! JohnnyGuitar's event framework (`JG/events/EventFramework.cpp`) and the events of its
//! `JohnnyEvents.cpp` that the built commands register to: OnDying, OnChallengeComplete,
//! OnCrosshair, OnCompleteQuest, OnSettingsUpdate, OnAddPerk, OnRemovePerk, OnActorValueChange
//! (the player's and an NPC's), OnKeyboardControllerSelectionChange, OnSleepWaitEvent and the
//! three render updates here, and the events of [`super::quests`], [`super::actors`],
//! [`super::world`] and [`super::dialogue`].
//!
//! An event keeps its callbacks and a queue of the ones registered since the last frame: a
//! registration goes to the queue (none for the same script with the same filter words), a
//! removal marks the callbacks it matches, and at the main loop ([`update`]) the queue joins the
//! callbacks and the marked ones leave. A callback's script keeps its lambda variables while it is
//! registered (xNVSE's `SaveLambdaVariables`). A filter index whose set is empty lets every value
//! through (`FilterBase::IsInFilter`). The game's seams call the scripts as user functions
//! (xNVSE's `CallFunctionAlt`), with no calling reference, the event's arguments, and only where
//! the callback's filter takes them (OnAddPerk and OnRemovePerk with the actor as the calling
//! reference). A new game or a load ([`reset`]) drops OnDying's, OnLimbGone's, OnCrosshair's and
//! OnProcessLevelChange's callbacks (not their queues).
//!
//! The NVSE messages JohnnyGuitar sends other plugins at each event (`SendNVSEMessage`) are left
//! out: no built-in listens to them.

use engine_core::extend::{Owner, SiteFn, SiteSlot};
use engine_core::prelude::*;
use engine_core::x87::fistp_chop;
use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard};

/// The events built, in the order `JohnnyEvents::Install` creates them (the order [`update`] goes
/// through them).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Dying,
    StartQuest,
    StopQuest,
    SeenDataUpdate,
    LimbGone,
    ChallengeComplete,
    Crosshair,
    CompleteQuest,
    FailQuest,
    SettingsUpdate,
    AddPerk,
    RemovePerk,
    ActorValueChange,
    ProcessLevelChange,
    RadioPostSoundAttach,
    SelectionChange,
    SleepWait,
    TakeBackItem,
    NpcResponse,
    GeneralSubtitle,
    ReputationChange,
    NpcActorValueChange,
    RenderPre,
    RenderGameMode,
    RenderMenu,
}

/// How many events there are.
const COUNT: usize = 25;

/// The kind of filter an event makes (`JGCreateEvent`'s creator).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// `GenericCreateFilter`: `FilterForm`.
    Form,
    /// `FilterFormInt::Create`.
    FormInt,
    /// `FilterInt::Create`.
    Int,
}

impl Event {
    const ALL: [Event; COUNT] = [
        Event::Dying,
        Event::StartQuest,
        Event::StopQuest,
        Event::SeenDataUpdate,
        Event::LimbGone,
        Event::ChallengeComplete,
        Event::Crosshair,
        Event::CompleteQuest,
        Event::FailQuest,
        Event::SettingsUpdate,
        Event::AddPerk,
        Event::RemovePerk,
        Event::ActorValueChange,
        Event::ProcessLevelChange,
        Event::RadioPostSoundAttach,
        Event::SelectionChange,
        Event::SleepWait,
        Event::TakeBackItem,
        Event::NpcResponse,
        Event::GeneralSubtitle,
        Event::ReputationChange,
        Event::NpcActorValueChange,
        Event::RenderPre,
        Event::RenderGameMode,
        Event::RenderMenu,
    ];

    // Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp: Install
    // (`JGCreateEvent`'s filter counts and creators).
    /// Its filter count (`numMaxFilters`) and filter kind.
    fn filters(self) -> (usize, Kind) {
        match self {
            Event::Dying
            | Event::StartQuest
            | Event::StopQuest
            | Event::SeenDataUpdate
            | Event::ChallengeComplete
            | Event::CompleteQuest
            | Event::FailQuest
            | Event::AddPerk
            | Event::RemovePerk => (1, Kind::Form),
            Event::LimbGone => (2, Kind::FormInt),
            Event::Crosshair => (2, Kind::FormInt),
            Event::ActorValueChange => (2, Kind::FormInt),
            Event::ProcessLevelChange => (2, Kind::FormInt),
            Event::RadioPostSoundAttach => (1, Kind::Form),
            Event::SelectionChange => (1, Kind::Int),
            Event::SleepWait => (1, Kind::Int),
            Event::TakeBackItem => (2, Kind::Form),
            Event::NpcResponse => (1, Kind::Int),
            Event::GeneralSubtitle => (1, Kind::FormInt),
            Event::ReputationChange => (1, Kind::Form),
            Event::NpcActorValueChange => (2, Kind::FormInt),
            Event::SettingsUpdate
            | Event::RenderPre
            | Event::RenderGameMode
            | Event::RenderMenu => (0, Kind::Form),
        }
    }
}

/// `TESForm`: its type (+4) and id (+0xC); a reference's base (+0x20); `IsReference` (vtable
/// +0xF0).
const FORM_TYPE: u32 = 4;
const FORM_ID: u32 = 0xc;
const REF_BASE: u32 = 0x20;
const IS_REFERENCE_SLOT: u32 = 0xf0;
/// `FilterForm`'s refused form type, `TESObjectSTAT`.
const STAT: u8 = 0x20;
/// `BGSListForm`'s vtable (`IS_TYPE(form, BGSListForm)`) and its `BSSimpleList` (+0x18): a node's
/// item (+0) and next (+4).
const LIST_VTABLE: u32 = 0x0103_34b4;
const LIST_HEAD: u32 = 0x18;
/// `FilterFormInt`'s refused form: `XMarker` (0x3B).
const XMARKER_ID: u32 = 0x3b;

/// A callback's filter (`FilterBase`): the words it was made with (what `IsFilterEqual` compares)
/// and one set per filter index.
#[derive(Debug)]
struct Filter {
    words: Vec<u32>,
    sets: Vec<HashSet<u32>>,
}

/// `TESForm::IsReference`.
fn is_reference(e: &mut Engine, form: u32) -> bool {
    e.vcall(form, IS_REFERENCE_SLOT, &[]).bool()
}

/// The items of a form list (`BGSListForm::GetFormList`, walked while the node is not empty).
fn list_items(e: &Engine, list: u32) -> Vec<u32> {
    let mut items = Vec::new();
    let mut node = list + LIST_HEAD;
    while node != 0 && !(e.mem.u32(node) == 0 && e.mem.u32(node + 4) == 0) {
        items.push(e.mem.u32(node));
        node = e.mem.u32(node + 4);
    }
    items
}

impl Filter {
    // Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/EventFramework.cpp:
    // FilterForm::SetUpFiltering, FilterInt::SetUpFiltering, FilterFormInt::SetUpFiltering.
    fn new(e: &mut Engine, kind: Kind, words: &[u32]) -> Filter {
        let mut sets = vec![HashSet::new(); words.len()];
        match kind {
            Kind::Form => {
                for (i, &form) in words.iter().enumerate() {
                    if form == 0 || e.mem.u8(form + FORM_TYPE) == STAT {
                        continue;
                    }
                    if is_reference(e, form) {
                        let base = e.mem.u32(form + REF_BASE);
                        sets[i].insert(e.mem.u32(base + FORM_ID));
                    } else if e.mem.u32(form) == LIST_VTABLE {
                        for item in list_items(e, form) {
                            if item != 0
                                && !is_reference(e, item)
                                && e.mem.u8(item + FORM_TYPE) != STAT
                            {
                                sets[i].insert(e.mem.u32(item + FORM_ID));
                            }
                        }
                    } else {
                        sets[i].insert(e.mem.u32(form + FORM_ID));
                    }
                }
            }
            Kind::Int => {
                for (i, &v) in words.iter().enumerate() {
                    if v as i32 != -1 {
                        sets[i].insert(v);
                    }
                }
            }
            Kind::FormInt => {
                // An event of one filter (OnGeneralSubtitle) has no index 1: 5.28 reads past its
                // array there and inserts nowhere.
                if words.get(1).is_some_and(|&w| w as i32 != -1) {
                    sets[1].insert(words[1]);
                }
                let form = words[0];
                let accepted = |e: &Engine, f: u32| e.mem.u32(f + FORM_ID) != XMARKER_ID;
                if form != 0 {
                    if e.mem.u32(form) == LIST_VTABLE {
                        for item in list_items(e, form) {
                            if item != 0 && accepted(e, item) {
                                sets[0].insert(e.mem.u32(item + FORM_ID));
                            }
                        }
                    } else if accepted(e, form) {
                        sets[0].insert(e.mem.u32(form + FORM_ID));
                    }
                }
            }
        }
        Filter {
            words: words.to_vec(),
            sets,
        }
    }

    // Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/EventFramework.cpp:
    // FilterBase::IsInFilter.
    /// The set at `i` is empty or has `v`.
    fn has(&self, i: usize, v: u32) -> bool {
        self.sets
            .get(i)
            .is_some_and(|s| s.is_empty() || s.contains(&v))
    }

    // Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/EventFramework.cpp:
    // FilterForm::IsBaseInFilter.
    /// A reference's base form's id, another form's own, at `i`.
    fn has_base(&self, e: &mut Engine, i: usize, form: u32) -> bool {
        if form == 0 {
            return false;
        }
        let id = if is_reference(e, form) {
            e.mem.u32(e.mem.u32(form + REF_BASE) + FORM_ID)
        } else {
            e.mem.u32(form + FORM_ID)
        };
        self.has(i, id)
    }
}

/// A registered callback (`EventBase`): its script, user flags, removal mark and filter (none
/// for an event without filters).
#[derive(Clone, Debug)]
pub(super) struct Callback {
    pub(super) script: u32,
    pub(super) user_flags: u32,
    deleted: bool,
    filter: Option<Arc<Filter>>,
}

impl Callback {
    /// [`Filter::has`] (no filter: none of its indices exist).
    pub(super) fn has(&self, i: usize, v: u32) -> bool {
        self.filter.as_ref().is_some_and(|f| f.has(i, v))
    }

    /// [`Filter::has_base`] (no filter: none of its indices exist).
    pub(super) fn has_base(&self, e: &mut Engine, i: usize, form: u32) -> bool {
        self.filter.as_ref().is_some_and(|f| f.has_base(e, i, form))
    }
}

/// One event's callbacks (`callbacks`) and queue (`eventAddQueue`).
#[derive(Default)]
struct List {
    callbacks: Vec<Callback>,
    queue: Vec<Callback>,
}

/// Every event's lists: the game's, one for every thread's engine (JG's globals, its queue lock).
#[derive(Default)]
struct Events(Arc<Mutex<[List; COUNT]>>);

fn lists(e: &Engine) -> Option<Arc<Mutex<[List; COUNT]>>> {
    e.ext_get::<Events>().map(|s| s.0.clone())
}

fn lock(lists: &Mutex<[List; COUNT]>) -> MutexGuard<'_, [List; COUNT]> {
    lists.lock().unwrap_or_else(|p| p.into_inner())
}

/// What a dispatch goes through: the event's callbacks as they are now (a script it calls may
/// register or remove, which waits for the next update anyway).
pub(super) fn callbacks(e: &Engine, event: Event) -> Vec<Callback> {
    match lists(e) {
        Some(l) => lock(&l)[event as usize].callbacks.clone(),
        None => Vec::new(),
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/EventFramework.cpp:
// EventInformation::RegisterEvent.
/// Queues `script` for `event` with the filter made from `words` (as many as the event has
/// filters) and `user_flags`, unless a callback or queued one of the same script has the same
/// filter words (any one, for an event without filters).
pub fn register(e: &mut Engine, event: Event, script: u32, words: &[u32], user_flags: u32) {
    let Some(lists) = lists(e) else {
        return;
    };
    let (count, kind) = event.filters();
    {
        let l = lock(&lists);
        let list = &l[event as usize];
        for cb in list.callbacks.iter().chain(&list.queue) {
            if cb.script != script {
                continue;
            }
            let Some(filter) = &cb.filter else {
                return;
            };
            if filter.words[..] == words[..count] {
                return;
            }
        }
    }
    nvse::lambda::save_variables(e, script);
    let filter = (count != 0).then(|| Arc::new(Filter::new(e, kind, &words[..count])));
    lock(&lists)[event as usize].queue.push(Callback {
        script,
        user_flags,
        deleted: false,
        filter,
    });
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/EventFramework.cpp:
// EventInformation::RemoveEvent.
/// Marks each callback of `script` whose filter words are `words` (every one, for an event
/// without filters); the queue is not looked at.
pub fn remove(e: &mut Engine, event: Event, script: u32, words: &[u32]) {
    let Some(lists) = lists(e) else {
        return;
    };
    let mut l = lock(&lists);
    for cb in l[event as usize].callbacks.iter_mut() {
        if cb.script != script {
            continue;
        }
        let skip = cb
            .filter
            .as_ref()
            .is_some_and(|f| f.words[..] != words[..f.words.len()]);
        if !skip {
            cb.deleted = true;
        }
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp: Register.
/// [`register`] when `toggle`, else [`remove`].
pub fn set(e: &mut Engine, event: Event, script: u32, words: &[u32], toggle: bool, flags: u32) {
    if toggle {
        register(e, event, script, words, flags);
    } else {
        remove(e, event, script, words);
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp: Update
// (`AddQueuedEvents`, `DeleteEvents`).
/// At the main loop: each event's queue joins its callbacks, then its marked callbacks leave (and
/// their scripts' lambda variables go).
pub fn update(e: &mut Engine) {
    let Some(lists) = lists(e) else {
        return;
    };
    let mut gone = Vec::new();
    {
        let mut l = lock(&lists);
        for event in Event::ALL {
            let list = &mut l[event as usize];
            let queued = std::mem::take(&mut list.queue);
            list.callbacks.extend(queued);
            list.callbacks.retain(|cb| {
                if cb.deleted {
                    gone.push(cb.script);
                }
                !cb.deleted
            });
        }
    }
    for script in gone {
        nvse::lambda::unsave_variables(e, script);
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/EventFramework.cpp:
// EventInformation::FlushEventCallbacks.
/// Drops the event's callbacks (their scripts' lambda variables go); its queue stays.
pub fn flush(e: &mut Engine, event: Event) {
    let Some(lists) = lists(e) else {
        return;
    };
    let gone = std::mem::take(&mut lock(&lists)[event as usize].callbacks);
    for cb in gone {
        nvse::lambda::unsave_variables(e, cb.script);
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp: Reset.
/// At a new game and before a load: OnDying's, OnLimbGone's, OnCrosshair's and
/// OnProcessLevelChange's callbacks dropped, and the owner of the items taken back forgotten.
pub fn reset(e: &mut Engine) {
    flush(e, Event::Dying);
    flush(e, Event::LimbGone);
    flush(e, Event::Crosshair);
    flush(e, Event::ProcessLevelChange);
    super::actors::forget_item_owner(e);
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/JohnnyGuitarNVSE.cpp: MessageHandler
// (`JohnnyEvents::Update` at the main loop, `JohnnyEvents::Reset` at a new game and before a load).
/// JohnnyGuitar's listener, for its events (only while it answers "installed").
pub fn message(e: &mut Engine, m: &nvse::plugins::Message) {
    use nvse::plugins::msg;
    match m.kind {
        msg::MAIN_GAME_LOOP => update(e),
        msg::NEW_GAME | msg::PRE_LOAD_GAME => reset(e),
        _ => {}
    }
}

// ---- the calls ----

/// Calls `script` as a user function with no calling reference and `args` (xNVSE's
/// `CallFunctionAlt`, an `InternalFunctionCaller` with the arguments as raw words).
pub(super) fn call(e: &mut Engine, script: u32, args: Vec<u32>) {
    call_on(e, script, 0, args);
}

/// [`call`] with `this_obj` as the calling reference.
#[cfg(not(test))]
fn call_on(e: &mut Engine, script: u32, this_obj: u32, args: Vec<u32>) {
    nvse::functions::call(
        e,
        nvse::functions::Caller::internal(script, this_obj, 0, args),
    );
}

#[cfg(test)]
thread_local! {
    static CALLS: std::cell::RefCell<Vec<(u32, u32, Vec<u32>)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// The tests' stand-in: the call recorded.
#[cfg(test)]
fn call_on(_: &mut Engine, script: u32, this_obj: u32, args: Vec<u32>) {
    CALLS.with(|c| c.borrow_mut().push((script, this_obj, args)));
}

/// The calls recorded since the last look (script, calling reference, arguments).
#[cfg(test)]
pub fn calls_on() -> Vec<(u32, u32, Vec<u32>)> {
    CALLS.with(|c| std::mem::take(&mut *c.borrow_mut()))
}

/// [`calls_on`] without the calling references (script, arguments).
#[cfg(test)]
pub fn calls() -> Vec<(u32, Vec<u32>)> {
    calls_on().into_iter().map(|(s, _, a)| (s, a)).collect()
}

// ---- the dispatches ----

/// The player (`PlayerCharacter::GetSingleton`, `*011DEA3C`).
pub(crate) const PLAYER: u32 = 0x011d_ea3c;
/// `TESForm::IsActor` (vtable +0x100), `Actor::IsPlayerRef` (+0x360), `Actor::lifeState` (+0x108,
/// 1 dying) and the reference's full name (`TESObjectREFR::GetFullName`, `0055D520`,
/// `thiscall`).
const IS_ACTOR_SLOT: u32 = 0x100;
const IS_PLAYER_REF_SLOT: u32 = 0x360;
const LIFE_STATE: u32 = 0x108;
const DYING: u32 = 1;
const FULL_NAME: u32 = 0x0055_d520;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// HandlePreRenderEvent, HandleRenderGameEvent, HandleRenderMenuEvent (their callbacks).
/// Every callback, with no arguments.
fn render(e: &mut Engine, event: Event) {
    for cb in callbacks(e, event) {
        call(e, cb.script, Vec::new());
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp: HandleDyingEvent.
/// A dying actor that has a name or is the player: each callback whose filter has its base, with
/// the actor.
fn dying(e: &mut Engine, actor: u32) {
    if !e.vcall(actor, IS_ACTOR_SLOT, &[]).bool() || e.mem.u32(actor + LIFE_STATE) != DYING {
        return;
    }
    let name = e.call(FULL_NAME, &[actor]).u32();
    // A null name counts as unnamed (5.28 reads `GetFullName()[0]` unchecked).
    let named = name != 0 && e.mem.u8(name) != 0;
    if !named && actor != e.mem.u32(PLAYER) {
        return;
    }
    for cb in callbacks(e, Event::Dying) {
        if cb.filter.as_ref().is_some_and(|f| f.has_base(e, 0, actor)) {
            call(e, cb.script, vec![actor]);
        }
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// HandleCrosshairEvent (its callbacks).
/// The reference under the crosshair: each callback whose filter has the reference or its base
/// (index 0) and its base's form type (index 1), with the reference.
fn crosshair(e: &mut Engine, reference: u32) {
    if reference == 0 {
        return;
    }
    let base = e.mem.u32(reference + REF_BASE);
    let id = e.mem.u32(reference + FORM_ID);
    for cb in callbacks(e, Event::Crosshair) {
        if (cb.has(0, id) || cb.has(0, e.mem.u32(base + FORM_ID)))
            && cb.has(1, u32::from(e.mem.u8(base + FORM_TYPE)))
        {
            call(e, cb.script, vec![reference]);
        }
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// HandleChallengeCompleteEvent (its callbacks).
/// A completed challenge: each callback whose filter has it, with the challenge.
fn challenge_complete(e: &mut Engine, challenge: u32) {
    for cb in callbacks(e, Event::ChallengeComplete) {
        if cb
            .filter
            .as_ref()
            .is_some_and(|f| f.has_base(e, 0, challenge))
        {
            call(e, cb.script, vec![challenge]);
        }
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// HandleQuestComplete (its callbacks).
/// A completed quest: each callback whose filter has it, with the quest.
fn complete_quest(e: &mut Engine, quest: u32) {
    for cb in callbacks(e, Event::CompleteQuest) {
        if cb.filter.as_ref().is_some_and(|f| f.has_base(e, 0, quest)) {
            call(e, cb.script, vec![quest]);
        }
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// HandleSettingsUpdate (its callbacks).
/// The settings saved: every callback, with no arguments.
fn settings_update(e: &mut Engine) {
    for cb in callbacks(e, Event::SettingsUpdate) {
        call(e, cb.script, Vec::new());
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// HandleAddPerkEvent (its callbacks).
/// A perk about to be set to `rank` on `actor`: each callback whose filter has the perk, on the
/// actor, with the perk, the rank less one and the rank (the byte's, promoted to ints).
fn add_perk(e: &mut Engine, actor: u32, perk: u32, rank: u8) {
    let previous = (i32::from(rank) - 1) as u32;
    for cb in callbacks(e, Event::AddPerk) {
        if cb.filter.as_ref().is_some_and(|f| f.has_base(e, 0, perk)) {
            call_on(e, cb.script, actor, vec![perk, previous, u32::from(rank)]);
        }
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// HandleRemovePerkEvent (its callbacks).
/// A perk about to be removed from `actor`: each callback whose filter has the perk, on the
/// actor, with the perk.
fn remove_perk(e: &mut Engine, actor: u32, perk: u32) {
    for cb in callbacks(e, Event::RemovePerk) {
        if cb.filter.as_ref().is_some_and(|f| f.has_base(e, 0, perk)) {
            call_on(e, cb.script, actor, vec![perk]);
        }
    }
}

/// `ActorValueOwner::GetActorValueF` (vtable +0xC) and `GetAsForm` (+0x24).
const GET_ACTOR_VALUE_SLOT: u32 = 0xc;
const AS_FORM_SLOT: u32 = 0x24;
/// The callback's user flag for the values as they are (`UserFlags.Get(1)`), else floored.
pub(super) const FULL_VALUES: u32 = 1;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// HandleAVChangeEvent.
/// A change of actor value `index` from `previous` by `delta` (with no change callback the
/// previous value is the owner's value less `delta`): when the owner is a form and the floored
/// value changed, and the form is the player, the callbacks whose filter has the index, with the
/// index and the previous and new values (floored unless the callback's flag 1). Another form's
/// change goes to OnNPCActorValueChange ([`super::actors`]).
fn av_change(e: &mut Engine, owner: u32, index: u32, previous: f32, delta: f32, callback: u32) {
    let previous = if callback == 0 {
        e.vcall(owner, GET_ACTOR_VALUE_SLOT, &[index]).f32() - delta
    } else {
        previous
    };
    let new = previous + delta;
    let new_floor = new.floor();
    let previous_floor = previous.floor();
    let form = e.vcall(owner, AS_FORM_SLOT, &[]).u32();
    let int = |v: f32| fistp_chop(f64::from(v));
    if form == 0 || int(new_floor) == int(previous_floor) {
        return;
    }
    let actor = e.vcall(form, IS_ACTOR_SLOT, &[]).bool();
    if !(actor && e.vcall(form, IS_PLAYER_REF_SLOT, &[]).bool()) {
        super::actors::npc_av_change(e, form, actor, index, previous, new);
        return;
    }
    for cb in callbacks(e, Event::ActorValueChange) {
        if cb.has(1, index) {
            let full = cb.user_flags & FULL_VALUES != 0;
            let new = if full { new } else { new_floor };
            let previous = if full { previous } else { previous_floor };
            call(e, cb.script, vec![index, previous.to_bits(), new.to_bits()]);
        }
    }
}

/// `SleepWaitMenu::isRest` (+0x45).
const IS_REST: u32 = 0x45;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp: HandleOnSleepWait.
/// The sleep/wait menu's button: each callback whose filter has 1 (wait) or 2 (sleep), or 0, with
/// that value.
fn sleep_wait(e: &mut Engine, menu: u32) {
    let value = u32::from(e.mem.u8(menu + IS_REST)) + 1;
    for cb in callbacks(e, Event::SleepWait) {
        if cb.has(0, value) || cb.has(0, 0) {
            call(e, cb.script, vec![value]);
        }
    }
}

/// `Menu::GetID` (vtable +0x34).
const MENU_ID_SLOT: u32 = 0x34;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp: HandleInputSwitch.
/// The keyboard or controller moved the selection: each callback whose filter has the frontmost
/// menu's id (-1 for none), or 0, with that id.
fn selection_change(e: &mut Engine, menu: u32) {
    let id = if menu != 0 {
        e.vcall(menu, MENU_ID_SLOT, &[]).u32()
    } else {
        u32::MAX
    };
    for cb in callbacks(e, Event::SelectionChange) {
        if cb.has(0, id) || cb.has(0, 0) {
            call(e, cb.script, vec![id]);
        }
    }
}

// ---- the seams ----

/// The seams (`JohnnyEvents::Install`), each with its handler.
const SITES: [(SiteSlot, SiteFn); 16] = [
    (
        SiteSlot::new(Owner::JohnnyGuitar, 0x005d_4e5b),
        add_perk_site,
    ),
    (
        SiteSlot::new(Owner::JohnnyGuitar, 0x005d_4f89),
        remove_perk_site,
    ),
    (
        SiteSlot::new(Owner::JohnnyGuitar, 0x005f_5c78),
        challenge_site,
    ),
    (
        SiteSlot::new(Owner::JohnnyGuitar, 0x005f_6222),
        challenge_site,
    ),
    (
        SiteSlot::new(Owner::JohnnyGuitar, 0x0060_ca78),
        complete_quest_site,
    ),
    (SiteSlot::new(Owner::JohnnyGuitar, 0x0066_ee50), av_site),
    (
        SiteSlot::new(Owner::JohnnyGuitar, 0x0071_5cd5),
        selection_site,
    ),
    (
        SiteSlot::new(Owner::JohnnyGuitar, 0x0071_8059),
        selection_site,
    ),
    (
        SiteSlot::new(Owner::JohnnyGuitar, 0x0077_6010),
        crosshair_site,
    ),
    (
        SiteSlot::new(Owner::JohnnyGuitar, 0x0078_65bd),
        add_perk_site,
    ),
    (
        SiteSlot::new(Owner::JohnnyGuitar, 0x007d_6d73),
        settings_site,
    ),
    (
        SiteSlot::new(Owner::JohnnyGuitar, 0x007e_772d),
        add_perk_site,
    ),
    (
        SiteSlot::new(Owner::JohnnyGuitar, 0x0087_0244),
        game_mode_site,
    ),
    (
        SiteSlot::new(Owner::JohnnyGuitar, 0x0087_02a9),
        rendered_menu_site,
    ),
    (SiteSlot::new(Owner::JohnnyGuitar, 0x0089_f4a4), dying_site),
    (
        SiteSlot::new(Owner::JohnnyGuitar, 0x0094_3748),
        pre_update_site,
    ),
];

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp: AVChangeEventAsm.
/// At the start of the change report, when the actor value has an info (words: the owner, the
/// index, the previous value's and the change's bits, the info's change callback): the event. The
/// exe goes on at the callback test.
fn av_site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    av_change(
        e,
        w[0],
        w[1],
        f32::from_bits(w[2]),
        f32::from_bits(w[3]),
        w[4],
    );
    None
}

/// `MenuManager`'s instance (`0071E290`, `cdecl`, create), its frontmost menu (`00720E60`,
/// `thiscall`), `InterfaceManager::SetCurrentFocusTarget` (`00715860`, `thiscall`: the manager, the
/// tile, the type, play sounds) and the manager's `activeTileAlt` (+0xBC).
const MENU_MANAGER: u32 = 0x0071_e290;
const FRONTMOST_MENU: u32 = 0x0072_0e60;
const SET_CURRENT_FOCUS_TARGET: u32 = 0x0071_5860;
const ACTIVE_TILE_ALT: u32 = 0xbc;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// InputSwitchHook::Hook.
/// A focus change (words: the call's four): the frontmost menu taken, the call made, and the event
/// when the target was not already the keyboard's.
fn selection_site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    let manager = e.call(MENU_MANAGER, &args![1u32]).u32();
    let frontmost = e.call(FRONTMOST_MENU, &args![manager]).u32();
    let fire = e.mem.u32(w[0] + ACTIVE_TILE_ALT) != w[1];
    e.call(SET_CURRENT_FOCUS_TARGET, &[w[0], w[1], w[2], w[3]]);
    if fire {
        selection_change(e, frontmost);
    }
    Some(0)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// HandleAddPerkEvent.
/// Before a perk's rank is set (the script command's, the level-up menu's and the trait menu's;
/// words: the actor, the perk, the rank, the teammate flag): the event with the rank's byte. The
/// exe sets the rank after it.
fn add_perk_site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    add_perk(e, w[0], w[1], w[2] as u8);
    None
}

/// `Actor::GetPerkRank` (vtable +0x4A0: the perk, the teammate flag; a byte).
const GET_PERK_RANK_SLOT: u32 = 0x4a0;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// HandleRemovePerkEvent.
/// In place of the RemovePerk command's removal (words: the actor, the perk, the teammate flag):
/// a perk the actor has no rank of is not removed (the call taken); otherwise the event, and the
/// exe removes it after.
fn remove_perk_site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    if e.vcall(w[0], GET_PERK_RANK_SLOT, &[w[1], w[2]]).u8() == 0 {
        return Some(0);
    }
    remove_perk(e, w[0], w[1]);
    None
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// HandleChallengeCompleteEvent.
/// A challenge completed, before its kind is read (words: the challenge): the event.
fn challenge_site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    challenge_complete(e, w[0]);
    None
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// HandleQuestComplete.
/// A quest completed, before its name is shown (words: the quest): the event.
fn complete_quest_site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    complete_quest(e, w[0]);
    None
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// HandleSettingsUpdate.
/// The settings saved, before the first singleton is taken: the event.
fn settings_site(e: &mut Engine, _: &[u32]) -> Option<u32> {
    settings_update(e);
    None
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// HandleCrosshairEvent.
/// Before the crosshair reference's target type (words: the reference): the event.
fn crosshair_site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    crosshair(e, w[0]);
    None
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// HandleRenderGameEvent.
fn game_mode_site(e: &mut Engine, _: &[u32]) -> Option<u32> {
    render(e, Event::RenderGameMode);
    None
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// HandleRenderMenuEvent.
fn rendered_menu_site(e: &mut Engine, _: &[u32]) -> Option<u32> {
    render(e, Event::RenderMenu);
    None
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// HandlePreRenderEvent.
fn pre_update_site(e: &mut Engine, _: &[u32]) -> Option<u32> {
    render(e, Event::RenderPre);
    None
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp: OnDyingEventAsm.
/// At `Actor::Kill`'s epilogue, on every return (words: the actor): the event.
fn dying_site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    dying(e, w[0]);
    None
}

/// `SleepWaitMenu`'s click handler slot (vtable `010763AC` +0xC), the exe's handler there
/// (`SleepWaitMenu::DoClick`, `007C0220`, `thiscall`: the menu, the tile id, the tile) and JG's
/// routine for it.
pub const SLEEP_WAIT_CLICK_SLOT: u32 = 0x0107_63b8;
const SLEEP_WAIT_DO_CLICK: u32 = 0x007c_0220;
pub const SLEEP_WAIT_CLICK: u32 = crate::ROUTINES + 0x100;
/// The button that fires the event.
const SLEEP_WAIT_BUTTON: u32 = 4;

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp:
// HandleSleepWaitClick.
/// The click handler (`thiscall`: the menu, the tile id, the tile): the exe's own first, then the
/// event for tile 4. The exe's handler runs off an outermost kernel hold (a nested hook keeps its
/// enclosing one): finishing a wait closes the menu and waits for background loads that need it.
fn sleep_wait_click(e: &mut Engine, w: &[u32]) -> Ret {
    engine_core::real_threads::without_kernel_lock_mut_if_outermost(e, |e| {
        e.call(SLEEP_WAIT_DO_CLICK, &[w[0], w[1], w[2]])
    });
    if w[1] == SLEEP_WAIT_BUTTON {
        sleep_wait(e, w[0]);
    }
    Ret::default()
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/events/JohnnyEvents.cpp: Install (the
// events built and their hooks).
/// While JohnnyGuitar answers "installed": the lists, the seams and their flag, the sleep/wait
/// menu's click handler, and the main loop's message.
pub fn install(e: &mut Engine) {
    // Made before the threads start: every thread's engine shares them.
    e.ext_free::<Events>();
    for (slot, handler) in SITES {
        e.on_site(slot, handler);
    }
    e.set_jg_events(true);
    // nv-rs's own: an engine without the exe's data (a test's) has no vtable there.
    if e.mem.is_mapped(SLEEP_WAIT_CLICK_SLOT) {
        e.register(SLEEP_WAIT_CLICK, sleep_wait_click);
        e.mem.set_u32(SLEEP_WAIT_CLICK_SLOT, SLEEP_WAIT_CLICK);
    }
    nvse::plugins::listen_per_frame(e);
}
