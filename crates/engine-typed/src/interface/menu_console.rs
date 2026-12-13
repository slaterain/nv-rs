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

/// The `TES` singleton pointer variable (`00457070` returns the current cell).
const TES_SINGLETON: u32 = 0x011d_ea10;
/// `"{unknown}"`.
const UNKNOWN_NAME: u32 = 0x0101_20d8;
/// The `Setting` byte (`00408d60` returns its pointer) that makes `dump textures` list menu
/// textures too.
const DUMP_MENU_TEXTURES: u32 = 0x011d_ec98;
const TEXTURES_FILE_NAME: u32 = 0x0106_fe78;
const TEXTURES_FILE_FAILED: u32 = 0x0106_fe4c;
const TEXTURES_HEADER_FORMAT: u32 = 0x0106_fde8;
const TEXTURES_FOOTER_FORMAT: u32 = 0x0106_fda8;
const TEXTURES_DUMPED_MESSAGE: u32 = 0x0106_fd68;
/// Run-time type descriptor of the texture class `00456510`'s items are checked against
/// (`0043b300(descriptor, item)`).
const TEXTURE_TYPE: u32 = 0x011f_444c;
/// The textures' list: its first item, the type test, the skip test of a menu texture and the
/// object's words at +0x24 and +0x2c.
const TEXTURE_LIST_FIRST: u32 = 0x0045_6510;
const IS_KIND_OF: u32 = 0x0043_b300;
const MENU_TEXTURE: u32 = 0x0071_dca0;
/// The current cell (`00457070`) and its worldspace (`0054ddd0`).
const CURRENT_CELL: u32 = 0x0045_7070;
const CELL_WORLDSPACE: u32 = 0x0054_ddd0;
/// `snprintf`, `strlen` and the file's constructor, write and close.
const SNPRINTF: u32 = 0x0040_6d00;
const STRLEN: u32 = 0x0044_a670;
const FILE_CONSTRUCT: u32 = 0x00b0_0260;
const FILE_WRITE: u32 = 0x0047_3180;
const FILE_CLOSE: u32 = 0x00af_fd10;
/// Writes a line to the console through the console singleton (cdecl: format, arguments).
const PRINT_TO_CONSOLE: u32 = 0x0070_3c00;

/// `0059bb30` (in place): the word at +0x24.
fn word_at_24(e: &Engine, this: u32) -> u32 {
    e.mem.u32(this.wrapping_add(0x24))
}

/// `0055b980` (in place): the word at +0x2c, a list node's next.
fn next_node(e: &Engine, node: u32) -> u32 {
    e.mem.u32(node.wrapping_add(0x2c))
}

/// `00408da0` (in place): the text of the string at `string + 4`, or the exe's empty string
/// (`01011584`) when it has none.
fn string_text(e: &Engine, string: u32) -> u32 {
    let text = e.mem.u32(string.wrapping_add(4));
    if text == 0 {
        EMPTY_STRING
    } else {
        text
    }
}

// Typed from 0071d800
/// `MenuConsole::DumpTextures` (Xbox PDB): collects up to 200 loaded textures from the texture
/// list (the ones `0071dca0` does not reject, unless the `DUMP_MENU_TEXTURES` setting is on) and
/// writes a header with the current cell, grid and worldspace to `textures.txt`, then reports the
/// result on the console.
///
/// Faithful to the code: the position search for the slot reads the occupied slots without
/// comparing anything, so the first empty slot is always the one taken (the list is not sorted);
/// the per-texture loop rewrites the header buffer instead of formatting a line; and the total
/// memory reported is always 0.
pub fn menu_console_dump_textures(e: &mut Engine, this: Ptr<MenuConsole>) {
    // The exe's frame (`SUB ESP,0x770` under the exception record, then the record link): the
    // texture slots at `EBP-0x32c` (+0x454), the text buffer at `EBP-0x754` (+0x2c).
    e.with_stack(0x780, |e, frame| {
        let slots = frame.addr() + 0x454;
        // `00403d30` (in place): zeroes the 200 slots.
        for i in 0..200u32 {
            e.mem.set_u32(slots.wrapping_add(4 * i), 0);
        }
        let mut node = e.call(TEXTURE_LIST_FIRST, &args![]).u32();
        while node != 0 {
            if e.call(IS_KIND_OF, &args![TEXTURE_TYPE, node]).bool() {
                let texture = node;
                let size = word_at_24(e, texture);
                if size != 0 {
                    // `00408d60` (in place): the setting's byte at +4.
                    let include_menu_textures = e.mem.u8(DUMP_MENU_TEXTURES.wrapping_add(4)) != 0;
                    if include_menu_textures || !e.call(MENU_TEXTURE, &args![this, texture]).bool()
                    {
                        let mut position = -1i32;
                        let mut i = 0i32;
                        while i < 200 && position == -1 {
                            let slot = e.mem.u32(slots.wrapping_add(4 * i as u32));
                            if slot == 0 {
                                position = i;
                            } else {
                                // `0059bb30` (in place): read and dropped.
                                let _ = word_at_24(e, slot);
                            }
                            i += 1;
                        }
                        if position != -1 {
                            let mut j = 199i32;
                            while position < j {
                                let moved = e.mem.u32(slots.wrapping_add(4 * (j - 1) as u32));
                                e.mem.set_u32(slots.wrapping_add(4 * j as u32), moved);
                                j -= 1;
                            }
                            e.mem
                                .set_u32(slots.wrapping_add(4 * position as u32), texture);
                        }
                    }
                }
            }
            node = next_node(e, node);
        }
        let memory = e.call(ALLOCATE, &args![0x158u32]).u32();
        let file = if memory != 0 {
            e.call(
                FILE_CONSTRUCT,
                &args![memory, TEXTURES_FILE_NAME, 1u32, 0x1000u32, 1u32],
            )
            .u32()
        } else {
            0
        };
        if file == 0 || !e.vcall(file, 0x20, &args![0u32, 0u32]).bool() {
            e.call(PRINT_TO_CONSOLE, &args![TEXTURES_FILE_FAILED]);
            return;
        }
        let total_memory = 0u32;
        let tes: u32 = e.global(TES_SINGLETON);
        // The worldspace name of the current cell, or "{unknown}".
        let world_name = if e.call(CURRENT_CELL, &args![tes]).u32() != 0 {
            let cell = e.call(CURRENT_CELL, &args![tes]).u32();
            if e.call(CELL_WORLDSPACE, &args![cell]).u32() != 0 {
                let cell = e.call(CURRENT_CELL, &args![tes]).u32();
                let world = e.call(CELL_WORLDSPACE, &args![cell]).u32();
                string_text(e, world.wrapping_add(0x18))
            } else {
                UNKNOWN_NAME
            }
        } else {
            UNKNOWN_NAME
        };
        // The name of the current cell, or "{unknown}".
        let cell_name = if e.call(CURRENT_CELL, &args![tes]).u32() != 0 {
            let cell = e.call(CURRENT_CELL, &args![tes]).u32();
            string_text(e, cell.wrapping_add(0x18))
        } else {
            UNKNOWN_NAME
        };
        // `0045cd60` (in place): the word at +0x28.
        let grid_y = e.mem.u32(tes.wrapping_add(0x28));
        let grid_x = word_at_24(e, tes);
        let buffer = frame.addr() + 0x2c;
        e.call(
            SNPRINTF,
            &args![
                buffer,
                0x400u32,
                TEXTURES_HEADER_FORMAT,
                cell_name,
                grid_x,
                grid_y,
                world_name
            ],
        );
        let length = e.call(STRLEN, &args![buffer]).u32();
        e.call(FILE_WRITE, &args![file, buffer, length]);
        let mut i = 0u32;
        while i < 200 {
            let texture = e.mem.u32(slots.wrapping_add(4 * i));
            if texture == 0 {
                break;
            }
            // `0059bb30` (in place): read and dropped.
            let _ = word_at_24(e, texture);
            let name = e.vcall(texture, 0x9c, &args![]).u32();
            // The name characters are written into the buffer (`0043b1b0`).
            e.call(0x0043_b1b0, &args![name]);
            let length = e.call(STRLEN, &args![buffer]).u32();
            e.call(FILE_WRITE, &args![file, buffer, length]);
            i += 1;
        }
        e.call(
            SNPRINTF,
            &args![buffer, 0x400u32, TEXTURES_FOOTER_FORMAT, total_memory],
        );
        let length = e.call(STRLEN, &args![buffer]).u32();
        e.call(FILE_WRITE, &args![file, buffer, length]);
        e.call(FILE_CLOSE, &args![file]);
        e.call(PRINT_TO_CONSOLE, &args![TEXTURES_DUMPED_MESSAGE]);
    });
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

/// `BSStringT::Format(format, va_list)` (`this`, format, list).
const STRING_FORMAT_LIST: u32 = 0x0040_6f90;
/// `BSStringT` length (its `sLen`).
const STRING_LENGTH: u32 = 0x0040_48e0;
/// `BSStringT::operator=(const char *)`.
const STRING_ASSIGN: u32 = 0x0043_8390;
/// `0071dd90` (the console's text set), `NiTList::AddTail` and its remove-into-a-temp.
const CONSOLE_TEXT_SET: u32 = 0x0071_dd90;
const STRING_LIST_ADD_TAIL: u32 = 0x0071_df60;
const STRING_LIST_REMOVE: u32 = 0x0071_dfa0;
/// `Font::LineBreakText` (Xbox PDB) and the two console tests before the print.
const FONT_LINE_BREAK_TEXT: u32 = 0x00a1_60c0;
const CONSOLE_SINGLETON_TEST: u32 = 0x0070_5ea0;
const CONSOLE_MODE_TEST: u32 = 0x0070_edf0;
/// `iConsoleHistorySize:Menu`.
const CONSOLE_HISTORY_SIZE: u32 = 0x011d_8cf0;

// Typed from 0071d0a0
/// `MenuConsole::Print` (Xbox PDB): formats `format` with the `va_list` at `arguments`, wraps the
/// text with the console font to the console width and appends each wrapped line to the list of
/// lines shown (dropping the oldest lines above `iConsoleHistorySize`). Redraws when the view was
/// following the last line.
///
/// It does nothing while the console singleton check `00705ea0` holds and the `0070edf0` check
/// fails.
pub fn fn_0071d0a0(e: &mut Engine, this: Ptr<MenuConsole>, format: u32, arguments: u32) {
    // JIP LN NVSE's G35 at `0x0071D0D2` (group GA's row and handler, a fix row:
    // `SafeWrite16(0x71D0D2, 0x1BEB)`, a jump to 0x71D0EF): an answer skips both tests, so the
    // line is printed while the loading menu is up too. One load while JIP's fixes are not in.
    let print_while_loading = e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0
        && e.site(0x0071_d0d2, &[this.addr()]).is_some();
    if !print_while_loading
        && e.call(CONSOLE_SINGLETON_TEST, &args![]).bool()
        && !e.call(CONSOLE_MODE_TEST, &args![]).bool()
    {
        return;
    }
    // The exe's frame (`SUB ESP,0x840` under the exception record, then `ESI` and the record
    // link): the text at `EBP-0x1c` (+0x838), the width at `EBP-0x828` (+0x2c), the word at
    // `EBP-0x10` (+0x844; the exe stores 0 at 0071d12c and with_stack zeroes it, and 00a160c0
    // reads it at 00a1616a), the line buffer at `EBP-0x824` (+0x30, 0x808 bytes up to the
    // text; the copy is not bounded), the line at `EBP-0x83c` (+0x18), the removed line at
    // `EBP-0x848` (+0xc).
    e.with_stack(0x854, |e, frame| {
        let text = frame.addr() + 0x838;
        // `004037b0` (in place): the empty string.
        in_place::empty_string(e, text);
        e.call(STRING_FORMAT_LIST, &args![text, format, arguments]);
        let c_text = e.mem.u32(text);
        e.call(CONSOLE_TEXT_SET, &args![this, c_text]);
        let size = frame.addr() + 0x2c;
        e.mem.set_u32(size, 0x4b0);
        let in_out_word = frame.addr() + 0x844;
        let font = setting_int(e, CONSOLE_FONT);
        // `005bd5b0` and `005bd5c0` (in place): the font array's element.
        let fonts = e.mem.u32(FONT_ARRAY);
        let font_object = e
            .mem
            .u32(fonts.wrapping_add((font - 1).wrapping_mul(4) as u32));
        let lines = e
            .call(
                FONT_LINE_BREAK_TEXT,
                &args![font_object, text, size, in_out_word, 0u32, 0u32],
            )
            .i32();
        if lines == 0 {
            e.call(STRING_DESTRUCT, &args![text]);
            return;
        }
        // The wrapped text, with a NUL after each line, is copied into the stack buffer (the
        // exe does not bound the copy).
        let length = e.call(STRING_LENGTH, &args![text]).u32();
        let buffer = frame.addr() + 0x30;
        for i in 0..=length {
            let c_text = e.mem.u32(text);
            let byte = e.mem.u8(c_text.wrapping_add(i));
            e.mem.set_u8(buffer.wrapping_add(i), byte);
        }
        let mut cursor = buffer;
        let strings = this.addr() + STRINGS_LIST;
        for index in 0..lines {
            let mut was_last = false;
            // `0044ddc0` (in place): the list's count at +8.
            let count = e.mem.u32(strings.wrapping_add(8)) as i32;
            if e.get(this, MenuConsole::iLastString) == count {
                was_last = true;
            }
            let line = frame.addr() + 0x18;
            in_place::empty_string(e, line);
            e.call(STRING_ASSIGN, &args![line, cursor]);
            // Appends the line to the list.
            e.call(STRING_LIST_ADD_TAIL, &args![strings, line]);
            if was_last {
                let count = e.mem.u32(strings.wrapping_add(8)) as i32;
                e.set(this, MenuConsole::iLastString, count);
            }
            loop {
                let count = e.mem.u32(strings.wrapping_add(8)) as i32;
                let limit = setting_int(e, CONSOLE_HISTORY_SIZE);
                if count <= limit {
                    break;
                }
                // Removes the first line into a temporary string.
                let removed = frame.addr() + 0xc;
                e.call(STRING_LIST_REMOVE, &args![strings, removed]);
                e.call(STRING_DESTRUCT, &args![removed]);
                let last = e.get(this, MenuConsole::iLastString);
                e.set(this, MenuConsole::iLastString, last - 1);
            }
            if index + 1 < lines {
                // On to the next NUL-separated line.
                while e.mem.i8(cursor) != 0 {
                    cursor = cursor.wrapping_add(1);
                }
                cursor = cursor.wrapping_add(1);
            }
            e.call(STRING_DESTRUCT, &args![line]);
        }
        let count = e.mem.u32(strings.wrapping_add(8)) as i32;
        if e.get(this, MenuConsole::iLastString) == count {
            typed_call!(
                super::FAMILY,
                0x0071_d410,
                menu_console_refresh_lines(e, this)
            );
        }
        e.call(STRING_DESTRUCT, &args![text]);
    });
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
        entry!(0x0071_d0a0, fn_0071d0a0(Ptr<MenuConsole>, u32, u32)),
        entry!(0x0071_d380, fn_0071d380(Ptr<MenuConsole>, i32)),
        entry!(0x0071_d410, menu_console_refresh_lines(Ptr<MenuConsole>)),
        entry!(
            0x0071_d580,
            menu_console_toggle_visible(Ptr<MenuConsole>) -> u8
        ),
        entry!(0x0071_d620, fn_0071d620(Ptr<MenuConsole>, i8)),
        entry!(0x0071_d750, fn_0071d750(Ptr)),
        entry!(0x0071_d800, menu_console_dump_textures(Ptr<MenuConsole>)),
        entry!(
            0x0071_d770,
            menu_console_on_enter_menu_mode(Ptr<MenuConsole>)
        ),
    ]
}
