//! The debug console unit (the Xbox PDB's `fallout/interface/menuconsole` source), its first
//! part: the console's constructor, its compiler set-up, the singleton, two small members, the
//! line redraw, the visibility toggle and the menu-mode entry. The translation is
//! engine-fallout-interface's `menuconsole.rs`, which these functions replace at the same
//! addresses.
//!
//! **Native.** The console singleton and the console's own fields are read and written in
//! place; the interface manager is the interface unit's [`in_place`] helper.
//!
//! **Floats.** The main thread's precision: the font height is a float truncated by `_ftol2`.

use super::interface_cpp::in_place;
use engine_core::prelude::*;

/// `iConsoleVisibleLines:Menu`.
const CONSOLE_VISIBLE_LINES: u32 = 0x011d_8cfc;
/// The float `DebugText::Print` takes as its 6th argument, the `"|"` cursor and the empty string.
const PRINT_FLOAT_ARGUMENT: u32 = 0x0101_2054;
const CURSOR_TEXT: u32 = 0x0106_fd64;
const EMPTY_STRING: u32 = 0x0101_1584;
/// `DebugText::Instance(1)`, `DebugText::Print` and `DebugText::DeleteAllDebugText`.
const DEBUG_TEXT_INSTANCE: u32 = 0x00a0_d9e0;
const DEBUG_TEXT_PRINT: u32 = 0x00a0_f8b0;
const DEBUG_TEXT_DELETE_ALL: u32 = 0x00a0_de80;
/// The interface's `007023a0` test, its `0070ecf0` test and the console's `00ba8b70`.
const INTERFACE_IS_ACCEPTING_INPUT: u32 = 0x0070_23a0;
/// `MenuConsole::pInstance`.
const CONSOLE_INSTANCE: u32 = 0x011d_8ce8;
/// The console print (`0071d0a0`, this unit) and a `BSStringT`'s destructor.
const CONSOLE_PRINT: u32 = 0x0071_d0a0;
const STRING_DESTRUCT: u32 = 0x0040_37d0;
/// `iConsoleFont:Menu`, `iConsoleTextXPos:Menu` and `iConsoleTextYPos:Menu`.
const CONSOLE_FONT: u32 = 0x011d_8d38;
const CONSOLE_TEXT_X: u32 = 0x011d_8d44;
const CONSOLE_TEXT_Y: u32 = 0x011d_8d08;

layout! {
    /// `MenuConsole` (Xbox PDB), 0x914 bytes (same on PC), the fields these functions touch.
    pub struct MenuConsole: 0x914 {
        0x00 pConsoleCompiler: Ptr,
        0x1C iInputsPos: i32,
        0x24 iLastString: i32,
        0x2C iConsoleLineSpacing: i32,
        0x30 iConsoleXPos: i32,
        0x34 iConsoleYPos: i32,
        0x38 cVisible: i8,
        0x39 bIsActive: bool,
        0x3A bRecordingBatch: bool,
        0x3C iRecordingLineCount: i32,
    }
}

/// The lists inside the console: `xStrings` (the lines shown) at +4 and `xInputs` (the commands
/// typed) at +0x10.
const STRINGS_LIST: u32 = 0x04;
const INPUTS_LIST: u32 = 0x10;

/// Allocator (`operator new` replacement).
const ALLOCATE: u32 = 0x0040_1000;
/// The string lists' constructors.
const STRING_LIST_CONSTRUCT: u32 = 0x0048_f200;
/// The console's `ScriptCompiler` constructor.
const COMPILER_CONSTRUCT: u32 = 0x005a_ea50;
/// The `Font` array (`[0x011f33f8]`, `005bd5b0`).
const FONT_ARRAY: u32 = 0x011f_33f8;
/// `_ftol2_sse`: truncates the float in ST0.
const FTOL: u32 = 0x00ec_62c0;

/// Value of an integer `Setting` (`0043d4d0` in place: its value at +4, 0 without a setting).
fn setting_int(e: &Engine, setting: u32) -> i32 {
    if setting == 0 {
        0
    } else {
        e.mem.i32(setting.wrapping_add(4))
    }
}

/// The console's position as the two floats `Print` takes.
fn console_position(e: &Engine, this: Ptr<MenuConsole>) -> (f32, f32) {
    (
        e.get(this, MenuConsole::iConsoleXPos) as f32,
        e.get(this, MenuConsole::iConsoleYPos) as f32,
    )
}

/// `DebugText::Instance(1)->Print(text, x, y, 1, -1, <float>, font, 0)`: writes a line of text
/// at the console's position.
fn debug_text_print(e: &mut Engine, text: u32, x: f32, y: f32, font: u32) {
    let instance = e.call(DEBUG_TEXT_INSTANCE, &args![1u32]).u32();
    let argument: f32 = e.global(PRINT_FLOAT_ARGUMENT);
    e.call(
        DEBUG_TEXT_PRINT,
        &args![instance, text, x, y, 1u32, -1i32, argument, font, 0u32],
    );
}

// Typed from 0071af10
/// `MenuConsole::MenuConsole`: constructs the two string lists, clears the state and reads the
/// position and font metrics from the console settings (line spacing is the console font's
/// height plus 3). Returns `this`.
pub fn fn_0071af10(e: &mut Engine, this: Ptr<MenuConsole>) -> Ptr<MenuConsole> {
    e.call(STRING_LIST_CONSTRUCT, &args![this.addr() + STRINGS_LIST]);
    e.call(STRING_LIST_CONSTRUCT, &args![this.addr() + INPUTS_LIST]);
    e.set(this, MenuConsole::bIsActive, false);
    e.set(this, MenuConsole::pConsoleCompiler, Ptr::NULL);
    e.set(this, MenuConsole::iLastString, 0);
    e.set(this, MenuConsole::cVisible, 0);
    e.set(this, MenuConsole::iInputsPos, 0);
    let font = setting_int(e, CONSOLE_FONT);
    // `005bd5b0` and `005bd5c0` (in place): the font array's element.
    let fonts = e.mem.u32(FONT_ARRAY);
    let font_object = e
        .mem
        .u32(fonts.wrapping_add((font - 1).wrapping_mul(4) as u32));
    // `005bd580` (in place): the object's float at +0x38, or 0.0 without one.
    let height_at = e.mem.u32(font_object.wrapping_add(0x38));
    let height = if height_at == 0 {
        0.0
    } else {
        e.mem.f32(height_at)
    };
    let height = e.call(FTOL, &args![f64::from(height)]).i32();
    e.set(
        this,
        MenuConsole::iConsoleLineSpacing,
        height.wrapping_add(3),
    );
    let x = setting_int(e, CONSOLE_TEXT_X);
    e.set(this, MenuConsole::iConsoleXPos, x);
    let y = setting_int(e, CONSOLE_TEXT_Y);
    e.set(this, MenuConsole::iConsoleYPos, y);
    e.set(this, MenuConsole::bRecordingBatch, false);
    e.set(this, MenuConsole::iRecordingLineCount, 0);
    // The output file name (+0x810, 260 bytes) is cleared (`00403d30`, in place).
    for offset in (0..0x104u32).step_by(4) {
        e.mem.set_u32(this.addr() + 0x810 + offset, 0);
    }
    this
}

// Typed from 0071b0e0
/// `MenuConsole::Init` (Xbox PDB): creates the console's `ScriptCompiler`.
pub fn menu_console_init(e: &mut Engine, this: Ptr<MenuConsole>) {
    let memory = e.call(ALLOCATE, &args![1u32]).u32();
    let compiler = if memory != 0 {
        e.call(COMPILER_CONSTRUCT, &args![memory]).u32()
    } else {
        0
    };
    e.set(this, MenuConsole::pConsoleCompiler, Ptr::new(compiler));
}

// Typed from 0071b160
/// `MenuConsole::Instance` (Xbox PDB): the console singleton. With `create` set and no console
/// yet, builds one and initialises it.
pub fn menu_console_instance(e: &mut Engine, create: u8) -> Ptr<MenuConsole> {
    let existing = e.mem.u32(CONSOLE_INSTANCE);
    if existing != 0 || create == 0 {
        return Ptr::new(e.mem.u32(CONSOLE_INSTANCE));
    }
    let memory = e.call(ALLOCATE, &args![0x914u32]).u32();
    let console = if memory != 0 {
        typed_call!(super::FAMILY, 0x0071_af10, fn_0071af10(e, Ptr::new(memory))).addr()
    } else {
        0
    };
    e.mem.set_u32(CONSOLE_INSTANCE, console);
    typed_call!(
        super::FAMILY,
        0x0071_b0e0,
        menu_console_init(e, Ptr::new(console))
    );
    Ptr::new(e.mem.u32(CONSOLE_INSTANCE))
}

// Typed from 0071d010
/// Stores a byte at `this + 0x20`. The "new fonts" / "old fonts" commands call it on the font
/// array global (`[0x011f33f8]`) with 1 / 0.
pub fn fn_0071d010(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr() + 0x20, value);
}

// Typed from 0071d380
/// Moves the last line shown by `delta`: the result is kept between `iConsoleVisibleLines` and
/// the number of lines.
pub fn fn_0071d380(e: &mut Engine, this: Ptr<MenuConsole>, delta: i32) {
    // `0044ddc0` (in place): the word at +8 of the strings list, its count.
    let strings = this.addr() + STRINGS_LIST;
    let count = e.mem.u32(strings.wrapping_add(8)) as i32;
    let mut target = e.get(this, MenuConsole::iLastString).wrapping_add(delta);
    if target > count {
        target = count;
    }
    let visible = setting_int(e, CONSOLE_VISIBLE_LINES);
    if target - visible <= 0 {
        target = visible;
    }
    if target > count {
        target = count;
    }
    e.set(this, MenuConsole::iLastString, target);
}

// Typed from 0071d620
/// Sets the visibility state. When it changes between hidden and shown: showing draws the
/// cursor (or a blank line when the interface's `007023a0` test fails), scrolls to the last line
/// and redraws; hiding deletes all debug text and clears the interface's field at +0xF0.
pub fn fn_0071d620(e: &mut Engine, this: Ptr<MenuConsole>, state: i8) {
    let old = e.get(this, MenuConsole::cVisible);
    e.set(this, MenuConsole::cVisible, state);
    if (state > 0) == (old > 0) {
        return;
    }
    if state > 0 {
        typed_call!(
            leaf::FAMILY,
            0x0040_fbe0,
            engine_core::typed::leaf::nothing(e)
        );
        let interface = in_place::manager(e);
        let (x, y) = console_position(e, this);
        if e.call(INTERFACE_IS_ACCEPTING_INPUT, &args![interface])
            .bool()
        {
            let font = setting_int(e, CONSOLE_FONT);
            debug_text_print(e, CURSOR_TEXT, x, y, font as u32);
            let count = e.mem.u32(this.addr() + STRINGS_LIST + 8) as i32;
            typed_call!(super::FAMILY, 0x0071_d380, fn_0071d380(e, this, count));
        } else {
            debug_text_print(e, EMPTY_STRING, x, y, 0);
        }
        e.call(0x0071d410, &args![this]);
    } else {
        typed_call!(
            leaf::FAMILY,
            0x0040_fbe0,
            engine_core::typed::leaf::nothing(e)
        );
        let instance = e.call(DEBUG_TEXT_INSTANCE, &args![1u32]).u32();
        e.call(DEBUG_TEXT_DELETE_ALL, &args![instance]);
        let interface = in_place::manager(e);
        typed_call!(
            super::FAMILY,
            0x0071_d750,
            fn_0071d750(e, Ptr::new(interface))
        );
    }
}

// Typed from 0071d750
/// Clears the dword at +0xF0 of the `Interface` (set when the console is hidden).
pub fn fn_0071d750(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr() + 0xf0, 0);
}

/// `MenuConsole::PrintLine` (Xbox PDB): `printf`-style line written to the console; `arguments`
/// are the words after the format string. Cdecl, `this` is the first stack word. The temporary
/// `BSStringT` the original constructs and destroys is never used and is kept for its calls.
pub fn menu_console_print_line(
    e: &mut Engine,
    this: Ptr<MenuConsole>,
    format: u32,
    arguments: &[u32],
) {
    e.with_stack(0x1c, |e, frame| {
        let scratch = frame.addr() + 0x8;
        // `004037b0` (in place): the empty string.
        in_place::empty_string(e, scratch);
        // The `va_list` is a copy of the argument words.
        let words = arguments.len().max(1);
        let list = e.mem.alloc(4 * super::word(words));
        for (i, word) in arguments.iter().enumerate() {
            e.mem.set_u32(list + 4 * super::word(i), *word);
        }
        e.call(CONSOLE_PRINT, &args![this, format, list]);
        e.mem.free(list);
        e.call(STRING_DESTRUCT, &args![scratch]);
    });
}

// Typed from 0071d030
/// Registry form of [`menu_console_print_line`]: words are `this`, the format, then the
/// arguments.
pub fn print_line_entry(e: &mut Engine, words: &[u32]) -> Ret {
    menu_console_print_line(e, Ptr::new(words[0]), words[1], &words[2..]);
    Ret::default()
}

// Typed from 0071d410
/// `MenuConsole::RefreshLines` (Xbox PDB): redraws the visible lines. Lines above the first
/// existing one are blanked, then the lines up to `iLastString` are drawn from the list, each one
/// `iConsoleLineSpacing` lower than the one before, ending at `iConsoleYPos`.
pub fn menu_console_refresh_lines(e: &mut Engine, this: Ptr<MenuConsole>) {
    let strings = this.addr() + STRINGS_LIST;
    // `00559450` (in place): the strings list's first node.
    let mut node = e.mem.u32(strings);
    let visible = setting_int(e, CONSOLE_VISIBLE_LINES);
    let spacing = e.get(this, MenuConsole::iConsoleLineSpacing);
    let mut y = e.get(this, MenuConsole::iConsoleYPos) - visible * spacing;
    let last = e.get(this, MenuConsole::iLastString);
    let mut index = last - setting_int(e, CONSOLE_VISIBLE_LINES);
    while index < 0 {
        let (x, _) = console_position(e, this);
        debug_text_print(e, 0, x, y as f32, 0);
        index += 1;
        y += e.get(this, MenuConsole::iConsoleLineSpacing);
    }
    let mut skipped = 0;
    while skipped < index {
        // `007b52d0` (in place): a node's next, its first word.
        node = e.mem.u32(node);
        skipped += 1;
    }
    while index < last {
        let font = setting_int(e, CONSOLE_FONT);
        // `006317a0` (in place): the address of a node's item, its +8.
        let data = node.wrapping_add(8);
        // `00559450` (in place): the string's characters.
        let line = e.mem.u32(data);
        let (x, _) = console_position(e, this);
        debug_text_print(e, line, x, y as f32, font as u32);
        node = e.mem.u32(node);
        index += 1;
        y += e.get(this, MenuConsole::iConsoleLineSpacing);
    }
}

// Typed from 0071d580
/// `MenuConsole::ToggleVisible` (Xbox PDB): hidden -> visible (returns 1). Visible while the
/// interface's `0070ecf0` test holds and the top two entries of its menu stack are 3 and 0 ->
/// state 2; every other case hides the console. Returns 0 unless it was shown.
pub fn menu_console_toggle_visible(e: &mut Engine, this: Ptr<MenuConsole>) -> u8 {
    e.call(0x00ba_8b70, &args![]);
    let state = e.get(this, MenuConsole::cVisible);
    if state == 0 {
        typed_call!(super::FAMILY, 0x0071_d620, fn_0071d620(e, this, 1));
        return 1;
    }
    if state == 1 {
        let interface = in_place::manager(e);
        if e.call(0x0070_ecf0, &args![interface]).bool() {
            let interface = in_place::manager(e);
            // `00714f70` (in place): the enter stack's entry.
            if in_place::enter_stack(e, interface, 0) == 3 {
                let interface = in_place::manager(e);
                if in_place::enter_stack(e, interface, 1) == 0 {
                    typed_call!(super::FAMILY, 0x0071_d620, fn_0071d620(e, this, 2));
                    return 0;
                }
            }
            typed_call!(super::FAMILY, 0x0071_d620, fn_0071d620(e, this, 0));
            return 0;
        }
    }
    typed_call!(super::FAMILY, 0x0071_d620, fn_0071d620(e, this, 0));
    0
}

// Typed from 0071d770
/// `MenuConsole::OnEnterMenuMode` (Xbox PDB): with the console visible, draws the cursor, scrolls
/// to the last line, redraws and calls `00703310(0)`.
pub fn menu_console_on_enter_menu_mode(e: &mut Engine, this: Ptr<MenuConsole>) {
    if e.get(this, MenuConsole::cVisible) > 0 {
        let font = setting_int(e, CONSOLE_FONT);
        let (x, y) = console_position(e, this);
        debug_text_print(e, CURSOR_TEXT, x, y, font as u32);
        let count = e.mem.u32(this.addr() + STRINGS_LIST + 8) as i32;
        typed_call!(super::FAMILY, 0x0071_d380, fn_0071d380(e, this, count));
        typed_call!(
            super::FAMILY,
            0x0071_d410,
            menu_console_refresh_lines(e, this)
        );
        e.call(0x0070_3310, &args![0u32]);
    }
}

/// This unit's native functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0071_af10,
            fn_0071af10(Ptr<MenuConsole>) -> Ptr<MenuConsole>
        ),
        entry!(0x0071_b0e0, menu_console_init(Ptr<MenuConsole>)),
        entry!(0x0071_b160, menu_console_instance(u8) -> Ptr<MenuConsole>),
        entry!(0x0071_d010, fn_0071d010(Ptr, u8)),
        (0x0071_d030, print_line_entry as AbiFn),
        entry!(0x0071_d380, fn_0071d380(Ptr<MenuConsole>, i32)),
        entry!(0x0071_d410, menu_console_refresh_lines(Ptr<MenuConsole>)),
        entry!(
            0x0071_d580,
            menu_console_toggle_visible(Ptr<MenuConsole>) -> u8
        ),
        entry!(0x0071_d620, fn_0071d620(Ptr<MenuConsole>, i8)),
        entry!(0x0071_d750, fn_0071d750(Ptr)),
        entry!(
            0x0071_d770,
            menu_console_on_enter_menu_mode(Ptr<MenuConsole>)
        ),
    ]
}
