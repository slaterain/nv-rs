//! The debug console unit (the Xbox PDB's `fallout/interface/menuconsole` source), its first
//! part: the console's constructor, its compiler set-up, the singleton and two small members.
//! The translation is engine-fallout-interface's `menuconsole.rs`, which these functions
//! replace at the same addresses.
//!
//! **Native.** The console singleton and the console's own fields are read and written in
//! place; the interface manager is the interface unit's [`in_place`] helper.
//!
//! **Floats.** The main thread's precision: the font height is a float truncated by `_ftol2`.

use engine_core::prelude::*;

/// `MenuConsole::pInstance`.
const CONSOLE_INSTANCE: u32 = 0x011d_8ce8;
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
const LIST_CONSTRUCT_0048F200: u32 = 0x0048_f200;
/// The console's `ScriptCompiler` constructor.
const COMPILER_CONSTRUCT: u32 = 0x005a_ea50;
/// The `Font` array (`[0x011f33f8]`, `005bd5b0`).
const FONT_ARRAY: u32 = 0x011f_33f8;
/// `_ftol2_sse`: truncates the float in ST0.
const FTOL: u32 = 0x00ec_62c0;

/// Value of an integer `Setting` (`0043d4d0` in place: its value at +4).
fn setting_int(e: &Engine, setting: u32) -> i32 {
    e.mem.i32(setting.wrapping_add(4))
}

// Typed from 0071af10
/// `MenuConsole::MenuConsole`: constructs the two string lists, clears the state and reads the
/// position and font metrics from the console settings (line spacing is the console font's
/// height plus 3). Returns `this`.
pub fn fn_0071af10(e: &mut Engine, this: Ptr<MenuConsole>) -> Ptr<MenuConsole> {
    e.call(LIST_CONSTRUCT_0048F200, &args![this.addr() + STRINGS_LIST]);
    e.call(LIST_CONSTRUCT_0048F200, &args![this.addr() + INPUTS_LIST]);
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

// Typed from 0071d750
/// Clears the dword at +0xF0 of the `Interface` (set when the console is hidden).
pub fn fn_0071d750(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr() + 0xf0, 0);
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
        entry!(0x0071_d750, fn_0071d750(Ptr)),
    ]
}
