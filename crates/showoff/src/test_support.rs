//! What the crate's tests share: an engine with xNVSE's table (over stand-ins of the exe's two
//! tables), ShowOff installed answering "installed" or not, and a call through a command's record,
//! as `EvaluateLine` makes it (the same shape as `crates/johnnyguitar`'s test support).

use engine_core::prelude::*;

/// A call's guest data: the compiled line, its offset word, the result, the script, its event list.
pub const DATA: u32 = 0x0300_0000;
pub const OFFSET: u32 = 0x0300_0f00;
pub const RESULT: u32 = 0x0300_0f08;
pub const SCRIPT: u32 = 0x0300_1000;
pub const LIST: u32 = 0x0300_2000;

/// An engine with xNVSE's table and ShowOff installed (`installed`: answering "installed").
pub fn engine(installed: bool) -> Engine {
    let mut e = Engine::new();
    e.map(0x0118_e000, 0x9000);
    e.map(DATA, 0x1_0000);
    nvse::table::install(&mut e);
    crate::set_answers_installed(&mut e, installed);
    crate::install(&mut e);
    e
}

/// A string argument as the compiler writes it: its length, then its bytes.
pub fn s(text: &[u8]) -> Vec<u8> {
    let mut b = (text.len() as u16).to_le_bytes().to_vec();
    b.extend_from_slice(text);
    b
}

/// A float argument (`z` and the double, as the compiler writes a number literal).
pub fn num(v: f64) -> Vec<u8> {
    let mut b = vec![b'z'];
    b.extend_from_slice(&v.to_le_bytes());
    b
}

/// An integer argument (`n`).
pub fn int(v: i32) -> Vec<u8> {
    let mut b = vec![b'n'];
    b.extend_from_slice(&v.to_le_bytes());
    b
}

/// A form argument: script reference `index` (`r`).
pub fn form_arg(index: u16) -> Vec<u8> {
    let mut b = vec![b'r'];
    b.extend_from_slice(&index.to_le_bytes());
    b
}

/// Script reference `index` (from 1) is `form`: the reference list at the script's `+0x44`, each
/// entry's form at `+8` (as `nvse::args` reads an `r` argument).
pub fn script_ref(e: &mut Engine, index: u16, form: u32) {
    let i = u32::from(index);
    let ref_var = 0x0300_a000 + i * 0x10;
    e.mem.set_u32(ref_var + 8, form);
    e.mem.set_u32(ref_var + 0xc, 0);
    let mut node = SCRIPT + 0x44;
    for at in 1..i {
        let next = e.mem.u32(node + 4);
        node = if next == 0 {
            let made = 0x0300_b000 + (at + 1) * 8;
            e.mem.set_u32(node + 4, made);
            made
        } else {
            next
        };
    }
    e.mem.set_u32(node, ref_var);
}

/// Calls `opcode` through its record's execute on the calling reference `this_obj`: the
/// handler's `al` and the result.
pub fn call_on(e: &mut Engine, opcode: u32, this_obj: u32, args: &[Vec<u8>]) -> (u32, f64) {
    let mut words = line(e, opcode, args);
    words[2] = this_obj;
    let execute = e.mem.u32(nvse::table::record_of(e, opcode) + 0x18);
    let ok = e.call(execute, &words).eax & 0xff;
    (ok, e.mem.f64(RESULT))
}

/// Calls `opcode`'s condition eval with `this_obj` and the two parameters: the result (99 before).
pub fn eval(e: &mut Engine, opcode: u32, this_obj: u32, arg1: u32, arg2: u32) -> f64 {
    let at = e.mem.u32(nvse::table::record_of(e, opcode) + 0x20);
    e.mem.set_f64(RESULT, 99.0);
    e.call(at, &[this_obj, arg1, arg2, RESULT]);
    e.mem.f64(RESULT)
}

/// The eight handler words of a call to `opcode` with `args` (its line at [`DATA`], the result 0).
pub fn line(e: &mut Engine, opcode: u32, args: &[Vec<u8>]) -> [u32; 8] {
    e.mem.set_u16(DATA, opcode as u16);
    let bytes: Vec<u8> = args.concat();
    e.mem.set_u16(DATA + 2, bytes.len() as u16 + 2);
    e.mem.set_u16(DATA + 4, args.len() as u16);
    for (i, b) in bytes.iter().enumerate() {
        e.mem.set_u8(DATA + 6 + i as u32, *b);
    }
    e.mem.set_u32(OFFSET, 4);
    e.mem.set_f64(RESULT, 0.0);
    let record = nvse::table::record_of(e, opcode);
    let params = e.mem.u32(record + 0x14);
    [params, DATA, 0, 0, SCRIPT, LIST, RESULT, OFFSET]
}

/// Calls `opcode` through its record's execute: the handler's `al` and the result.
pub fn call(e: &mut Engine, opcode: u32, args: &[Vec<u8>]) -> (u32, f64) {
    call_on(e, opcode, 0, args)
}

/// The world the aux timers and string maps act on, over stand-ins in [`DATA`]'s pages and the
/// game's globals: the player, a reference and its base form, all in the game's form map
/// (`011C54C0`: the size +4, the buckets +8, items `next`, `key`, `value`); the calling script
/// of mod [`MOD`] and a second script of mod [`OTHER_MOD`] (each one's last file, `+0x40C`);
/// `MarkAsModified` (vtable `+0x48`) recorded ([`marks`]); the frame's state ([`GAME`]: the time
/// multipliers as `double`s at +0 and +8, menu mode at +0x10, the console open at +0x14) read by
/// stand-ins of the game's getters, the frame's seconds at `011F63A0` (0.5), the player's turbo
/// off and its multiplier 4; the save's files each loaded as itself.
pub mod world {
    use super::*;
    use std::cell::RefCell;

    pub const PLAYER_REF: u32 = 0x0300_3000;
    pub const REF: u32 = 0x0300_4000;
    pub const BASE: u32 = 0x0300_4100;
    /// A reference that is not in the form map.
    pub const GONE: u32 = 0x0300_4200;
    pub const OTHER_SCRIPT: u32 = 0x0300_4300;
    pub const PLAYER_ID: u32 = 0x14;
    pub const REF_ID: u32 = 0x0700_0801;
    pub const BASE_ID: u32 = 0x0700_0900;
    pub const GONE_ID: u32 = 0x0700_0aaa;
    pub const MOD: u32 = 7;
    pub const OTHER_MOD: u32 = 9;
    pub const GAME: u32 = 0x0300_9000;
    pub const SECONDS: u32 = 0x011f_63a0;
    pub const TURBO_MULT: u32 = 0x011d_0fac;
    pub const START_MENU: u32 = 0x011d_aac0;
    /// The save's `BGSSaveLoadGame` (`*011DDF38`): its changed forms' map at +0, `saveMods` at
    /// +0x44.
    pub const SAVE_LOAD: u32 = 0x0300_c000;
    const CHANGES: u32 = 0x0300_c400;
    const REF_VT: u32 = 0x0300_5000;
    const PLAIN_VT: u32 = 0x0300_5400;
    const FORM_MAP: u32 = 0x0300_6000;
    const ITEMS: u32 = 0x0300_6400;
    const FILE: u32 = 0x0300_7000;
    const OTHER_FILE: u32 = 0x0300_7800;
    const MARK_AS_MODIFIED: u32 = 0x00a0_2000;

    thread_local! {
        static MARKS: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
    }

    /// The references `MarkAsModified(0)` was called on since the last look.
    pub fn marks() -> Vec<u32> {
        MARKS.with(|m| std::mem::take(&mut *m.borrow_mut()))
    }

    fn map_insert(e: &mut Engine, map: u32, items: u32, n: u32, id: u32, value: u32) {
        let item = items + 0x10 * n;
        let bucket = e.mem.u32(map + 8) + 4 * (id % 16);
        e.mem.set_u32(item, e.mem.u32(bucket));
        e.mem.set_u32(item + 4, id);
        e.mem.set_u32(item + 8, value);
        e.mem.set_u32(bucket, item);
    }

    /// The save holds changes of the form `id` (item `n` of its map).
    pub fn changed(e: &mut Engine, id: u32, n: u32) {
        map_insert(e, CHANGES, CHANGES + 0x100, n, id, 1);
    }

    /// The save's file `saved` is loaded as `now` today (0xFF: not loaded), for ShowOff's and
    /// xNVSE's resolutions both.
    pub fn file(e: &mut Engine, saved: u8, now: u8) {
        e.mem.set_u8(SAVE_LOAD + 0x44 + u32::from(saved), now);
        e.ext::<nvse::Nvse>().saveload.preload_mods[usize::from(saved)] = now;
    }

    /// [`engine`] (installed) in the world.
    pub fn engine() -> Engine {
        MARKS.with(|m| m.borrow_mut().clear());
        let mut e = super::engine(true);
        for page in [
            0x011c_5000,
            0x011d_0000,
            0x011d_a000,
            0x011d_d000,
            0x011d_e000,
            0x011f_6000,
        ] {
            if !e.mem.is_mapped(page) {
                e.map(page, 0x1000);
            }
        }
        e.mem.set_u32(0x011c_54c0, FORM_MAP);
        e.mem.set_u32(FORM_MAP + 4, 16);
        e.mem.set_u32(FORM_MAP + 8, FORM_MAP + 0x100);
        e.mem.set_u32(REF_VT + 0xf0, 0x008d_0360);
        for vt in [REF_VT, PLAIN_VT] {
            e.mem.set_u32(vt + 0x48, MARK_AS_MODIFIED);
        }
        let forms = [
            (PLAYER_REF, PLAYER_ID, REF_VT),
            (REF, REF_ID, REF_VT),
            (BASE, BASE_ID, PLAIN_VT),
            (GONE, GONE_ID, REF_VT),
        ];
        for (n, &(at, id, vt)) in forms.iter().enumerate() {
            e.mem.set_u32(at, vt);
            e.mem.set_u32(at + 0xc, id);
            if at != GONE {
                map_insert(&mut e, FORM_MAP, ITEMS, n as u32, id, at);
            }
        }
        e.mem.set_u32(REF + 0x20, BASE);
        e.mem.set_u32(0x011d_ea3c, PLAYER_REF);
        e.mem.set_u8(FILE + 0x40c, MOD as u8);
        e.mem.set_u8(OTHER_FILE + 0x40c, OTHER_MOD as u8);
        e.mem.set_u32(SCRIPT + 0xc, 0x0700_0001);
        e.mem.set_u32(SCRIPT + 0x10, FILE);
        e.mem.set_u32(OTHER_SCRIPT + 0xc, 0x0900_0001);
        e.mem.set_u32(OTHER_SCRIPT + 0x10, OTHER_FILE);
        e.mem.set_u32(0x011d_df38, SAVE_LOAD);
        e.mem.set_u32(SAVE_LOAD, CHANGES);
        e.mem.set_u32(CHANGES + 4, 16);
        e.mem.set_u32(CHANGES + 8, CHANGES + 0x40);
        e.ext::<nvse::Nvse>().saveload.preload_mods = (0..=0xffu8).collect();
        for i in 0..0xffu8 {
            e.mem.set_u8(SAVE_LOAD + 0x44 + u32::from(i), i);
        }
        e.mem.set_f64(GAME, 1.0);
        e.mem.set_f64(GAME + 8, 1.0);
        e.mem.set_f32(SECONDS, 0.5);
        e.mem.set_f32(TURBO_MULT, 4.0);
        e.register(MARK_AS_MODIFIED, |_, w| {
            assert_eq!(w[1], 0, "MarkAsModified(0)");
            MARKS.with(|m| m.borrow_mut().push(w[0]));
            Ret::default()
        });
        e.register(0x0071_6440, |e, _| Ret {
            st0: e.mem.f64(GAME),
            ..Ret::default()
        });
        e.register(0x009c_8cc0, |e, w| {
            assert_eq!(w[0], 0x011f_2250, "V.A.T.S.'s time object");
            Ret {
                st0: e.mem.f64(GAME + 8),
                ..Ret::default()
            }
        });
        e.register(0x0070_2360, |e, _| Ret {
            eax: u32::from(e.mem.u8(GAME + 0x10)),
            ..Ret::default()
        });
        e.register(0x0071_b160, |_, _| Ret {
            eax: GAME + 0x20,
            ..Ret::default()
        });
        e.register(0x004a_4020, |e, w| Ret {
            eax: u32::from(e.mem.u8(w[0] - 0x20 + 0x14)),
            ..Ret::default()
        });
        crate::events::calls();
        crate::events::on_call(None);
        e
    }

    /// One frame: xNVSE's `MainGameLoop` message to the listeners.
    pub fn frame(e: &mut Engine) {
        nvse::plugins::dispatch(e, nvse::plugins::msg::MAIN_GAME_LOOP, 0, 0);
    }
}
