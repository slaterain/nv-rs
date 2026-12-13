//! Tests of `visual_traits`' commands, called through their records, on forms built in the test's
//! memory (their class's vtable first, their type byte at +4).

use super::super::{SET_EFFECT_SHADER_TRAIT_NUMERIC, VTBL_DEBRIS};
use super::*;
use crate::test_support::*;
use std::cell::RefCell;
use std::rc::Rc;

const IMAD: u8 = 0x54;
const BPTD: u8 = 0x57;
const CELL: u8 = 0x39;
const EFSH: u8 = 0x4f;
const LGTM: u8 = 0x6c;

/// A form of `size` bytes with the class's vtable and the type byte.
fn new_form(e: &mut Engine, size: u32, vtable: u32, kind: u8) -> u32 {
    let f = e.mem.alloc(size);
    e.mem.set_u32(f, vtable);
    e.mem.set_u8(f + 4, kind);
    f
}

/// The console on, each print kept: the format and its argument words.
type Printed = Rc<RefCell<Vec<(Vec<u8>, Vec<u32>)>>>;

fn console(e: &mut Engine) -> Printed {
    let console = e.mem.alloc(0x10);
    e.register(0x005e_23f0, |_, _| 1u32.into_ret());
    e.register_double(0x0071_b160, move |_, _| console.into_ret());
    let printed = Rc::new(RefCell::new(Vec::new()));
    let p = printed.clone();
    e.register_double(0x0071_d0a0, move |e, a| {
        let words = (0..3).map(|i| e.mem.u32(a[2] + 4 * i)).collect();
        p.borrow_mut().push((e.mem.cstr(a[1]), words));
        Ret::default()
    });
    printed
}

/// The double the words after the first hold.
fn double_of(words: &[u32]) -> f64 {
    f64::from_bits(u64::from(words[1]) | (u64::from(words[2]) << 32))
}

/// The string a string command answered.
fn text_of(e: &Engine, result: f64) -> Vec<u8> {
    nvse::vars::string(e, result as u32).expect("a string")
}

/// A `BSString` at `at` holding `text`, in game memory.
fn set_bs_string(e: &mut Engine, at: u32, text: &[u8]) {
    let data = e.mem.alloc(text.len() as u32 + 1);
    e.mem.write(data, text);
    e.mem.set_u32(at, data);
    e.mem.set_u16(at + 4, text.len() as u16);
    e.mem.set_u16(at + 6, text.len() as u16);
}

/// Each opcode is its `fn_form` slot's.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (
            GET_INTERIOR_LIGHTING_TRAIT_NUMERIC,
            "GetInteriorLightingTraitNumeric",
        ),
        (GET_IMOD_ANIMATABLE, "GetIMODAnimatable"),
        (SET_IMOD_ANIMATABLE, "SetIMODAnimatable"),
        (GET_BODY_PART_TRAIT_STRING, "GetBodyPartTraitString"),
        (
            GET_EFFECT_SHADER_TRAIT_NUMERIC,
            "GetEffectShaderTraitNumeric",
        ),
        (GET_EFFECT_SHADER_TEXTURE_PATH, "GetEffectShaderTexturePath"),
        (SET_EFFECT_SHADER_TEXTURE_PATH, "SetEffectShaderTexturePath"),
        (
            GET_LIGHTING_TEMPLATE_TRAIT_NUMERIC,
            "GetLightingTemplateTraitNumeric",
        ),
        (
            SET_LIGHTING_TEMPLATE_TRAIT_NUMERIC,
            "SetLightingTemplateTraitNumeric",
        ),
        (GET_LIGHTING_TEMPLATE_CELL, "GetLightingTemplateCell"),
        (SET_LIGHTING_TEMPLATE_CELL, "SetLightingTemplateCell"),
    ] {
        let slot = crate::table::slot(opcode).unwrap();
        assert_eq!((slot.name, slot.file), (name, "fn_form"));
    }
}

/// GetInteriorLightingTraitNumeric: traits 0 to 15 read back from an interior cell's lighting
/// data (colour bytes, signed integers, floats) and echoed with the trait and the value; an
/// exterior, a trait out of range, a cell without lighting data or not a cell: 0, no echo.
#[test]
fn interior_lighting_traits_are_read() {
    let mut e = engine(true);
    let printed = console(&mut e);
    let cell = new_form(&mut e, 0xe0, VTBL_CELL, CELL);
    e.mem.set_u8(cell + 0x24, 1);
    let data = e.mem.alloc(0x2c);
    e.mem.set_u32(cell + 0x48, data);
    script_ref(&mut e, 1, cell);
    for (at, v) in [(0u32, 10u8), (1, 11), (2, 12), (4, 13), (5, 14), (6, 15)] {
        e.mem.set_u8(data + at, v);
    }
    for (at, v) in [(8u32, 20u8), (9, 21), (0xa, 22)] {
        e.mem.set_u8(data + at, v);
    }
    e.mem.set_f32(data + 0xc, 64.5);
    e.mem.set_f32(data + 0x10, 128.25);
    e.mem.set_u32(data + 0x14, (-45i32) as u32);
    e.mem.set_u32(data + 0x18, 90);
    e.mem.set_f32(data + 0x1c, 0.5);
    e.mem.set_f32(data + 0x20, 9000.0);
    e.mem.set_f32(data + 0x24, 2.0);

    let get = |e: &mut Engine, which: i32| {
        call(
            e,
            GET_INTERIOR_LIGHTING_TRAIT_NUMERIC,
            &[form_arg(1), int(which)],
        )
        .1
    };
    let expected = [
        10.0, 11.0, 12.0, 13.0, 14.0, 15.0, -45.0, 90.0, 0.5, 20.0, 21.0, 22.0, 64.5, 128.25, 2.0,
        9000.0,
    ];
    for (which, want) in expected.iter().enumerate() {
        assert_eq!(get(&mut e, which as i32), *want, "trait {which}");
    }
    let log = printed.borrow();
    assert_eq!(log.len(), 16);
    assert_eq!(
        log[6].0,
        b"GetInteriorLightingTraitNumeric %d >> %.2f".to_vec()
    );
    assert_eq!(log[6].1[0], 6);
    drop(log);
    let last = printed.borrow()[6].1.clone();
    assert_eq!(double_of(&last), -45.0);
    printed.borrow_mut().clear();

    for out in [16, -1] {
        assert_eq!(get(&mut e, out), 0.0);
    }
    e.mem.set_u8(cell + 0x24, 0);
    assert_eq!(get(&mut e, 0), 0.0, "an exterior");
    e.mem.set_u8(cell + 0x24, 1);
    e.mem.set_u32(cell + 0x48, 0);
    assert_eq!(get(&mut e, 0), 0.0, "no lighting data");
    let stat = new_form(&mut e, 0x50, 0x0102_ba2c, 0x20);
    script_ref(&mut e, 1, stat);
    assert_eq!(get(&mut e, 0), 0.0);
    assert!(printed.borrow().is_empty());
}

/// GetIMODAnimatable and SetIMODAnimatable: the byte at +0x20, set only to 0 or 1; the echoes
/// `GetIMODAnimatable >> %.f` and `SetIMODAnimatable >> %d`; another form or value leaves the
/// result as it was (0 here, the call's own).
#[test]
fn imod_animatable_is_read_and_set() {
    let mut e = engine(true);
    let printed = console(&mut e);
    let imod = new_form(&mut e, 0x6a0, VTBL_IMAGE_SPACE_MODIFIER, IMAD);
    script_ref(&mut e, 1, imod);

    assert_eq!(
        call(&mut e, SET_IMOD_ANIMATABLE, &[form_arg(1), int(1)]).1,
        1.0
    );
    assert_eq!(e.mem.u8(imod + 0x20), 1);
    assert_eq!(call(&mut e, GET_IMOD_ANIMATABLE, &[form_arg(1)]).1, 1.0);
    assert_eq!(
        call(&mut e, SET_IMOD_ANIMATABLE, &[form_arg(1), int(0)]).1,
        1.0
    );
    assert_eq!(call(&mut e, GET_IMOD_ANIMATABLE, &[form_arg(1)]).1, 0.0);
    {
        let log = printed.borrow();
        assert_eq!(log[0].0, b"SetIMODAnimatable >> %d".to_vec());
        assert_eq!(log[0].1[0], 1);
        assert_eq!(log[1].0, b"GetIMODAnimatable >> %.f".to_vec());
        assert_eq!(double_of(&[0, log[1].1[0], log[1].1[1]]), 1.0);
        assert_eq!(log.len(), 4);
    }

    e.mem.set_u8(imod + 0x20, 1);
    for out in [2, -1] {
        let r = call(&mut e, SET_IMOD_ANIMATABLE, &[form_arg(1), int(out)]).1;
        assert_eq!((r, e.mem.u8(imod + 0x20)), (0.0, 1));
    }
    let cell = new_form(&mut e, 0xe0, VTBL_CELL, CELL);
    script_ref(&mut e, 2, cell);
    assert_eq!(call(&mut e, GET_IMOD_ANIMATABLE, &[form_arg(2)]).1, 0.0);
    assert_eq!(
        call(&mut e, SET_IMOD_ANIMATABLE, &[form_arg(2), int(1)]).1,
        0.0
    );
    assert_eq!(printed.borrow().len(), 4);
}

/// GetBodyPartTraitString: the part's (0 to 14) string 1 to 5 at its `BSString`s (+4, +0xC, +0x14,
/// +0x1C, +0x24); `""` for an empty one, trait 0 or 6, a part the data lacks, part 15 or another
/// form (the type byte is checked, not the vtable).
#[test]
fn body_part_strings_are_answered() {
    let mut e = engine(true);
    let data = new_form(&mut e, 0x74, 0, BPTD);
    let part = e.mem.alloc(0xb0);
    e.mem.set_u32(data + 0x34 + 4 * 3, part);
    for (i, text) in [
        &b"Bip01 L Arm"[..],
        b"LeftArm",
        b"Bip01 L Hand",
        b"Left Arm",
    ]
    .into_iter()
    .enumerate()
    {
        set_bs_string(&mut e, part + 4 + 8 * i as u32, text);
    }
    script_ref(&mut e, 1, data);
    let get = |e: &mut Engine, part: i32, which: i32| {
        let (_, r) = call(
            e,
            GET_BODY_PART_TRAIT_STRING,
            &[form_arg(1), int(part), int(which)],
        );
        text_of(e, r)
    };
    assert_eq!(get(&mut e, 3, 1), b"Bip01 L Arm");
    assert_eq!(get(&mut e, 3, 2), b"LeftArm");
    assert_eq!(get(&mut e, 3, 3), b"Bip01 L Hand");
    assert_eq!(get(&mut e, 3, 4), b"Left Arm");
    assert_eq!(get(&mut e, 3, 5), b"", "an empty string");
    assert_eq!(get(&mut e, 3, 0), b"");
    assert_eq!(get(&mut e, 3, 6), b"");
    assert_eq!(get(&mut e, 2, 1), b"", "a part the data lacks");
    assert_eq!(get(&mut e, 15, 1), b"");
    let other = new_form(&mut e, 0x74, 0, 0x20);
    script_ref(&mut e, 1, other);
    assert_eq!(get(&mut e, 3, 1), b"", "not a body part data");
}

/// GetEffectShaderTraitNumeric: the data word (+0x18 + 4 * trait) read by the trait's kind as
/// `SetEffectShaderTraitNumeric` writes it: the flags byte, a colour given back as `0xRRGGBB`
/// (echoed in hex), a whole number, the debris' form id (0 for none), a float. Not a shader or
/// trait 77: 0.
#[test]
fn effect_shader_traits_round_trip() {
    let mut e = engine(true);
    let printed = console(&mut e);
    let shader = new_form(&mut e, 0x170, VTBL_EFFECT_SHADER, EFSH);
    let debris = new_form(&mut e, 0x24, VTBL_DEBRIS, 0x52);
    e.mem.set_u32(debris + 0xc, 0x0001_0a01);
    e.register_double(0x0048_39c0, move |_, a| {
        let found = if a[0] == 0x0001_0a01 { debris } else { 0 };
        found.into_ret()
    });
    script_ref(&mut e, 1, shader);
    let get = |e: &mut Engine, which: i32| {
        call(
            e,
            GET_EFFECT_SHADER_TRAIT_NUMERIC,
            &[form_arg(1), int(which)],
        )
        .1
    };
    let set = |e: &mut Engine, which: i32, v: f64| {
        call(
            e,
            SET_EFFECT_SHADER_TRAIT_NUMERIC,
            &[form_arg(1), int(which), num(v)],
        )
        .1
    };
    assert_eq!(get(&mut e, 61), 0.0, "no debris");
    assert_eq!(set(&mut e, 0, 5.0), 1.0);
    assert_eq!(get(&mut e, 0), 5.0);
    assert_eq!(set(&mut e, 4, f64::from(0x0012_3456)), 1.0);
    assert_eq!(get(&mut e, 4), f64::from(0x0012_3456));
    assert_eq!(set(&mut e, 26, 7.0), 1.0);
    assert_eq!(get(&mut e, 26), 7.0);
    assert_eq!(set(&mut e, 5, 2.5), 1.0);
    assert_eq!(get(&mut e, 5), 2.5);
    assert_eq!(set(&mut e, 61, f64::from(0x0001_0a01)), 1.0);
    assert_eq!(get(&mut e, 61), f64::from(0x0001_0a01));

    let log = printed.borrow();
    assert_eq!(log[2].0, b"GetEffectShaderTraitNumeric %d >> 0x%X".to_vec());
    assert_eq!(log[2].1[..2], [4, 0x0012_3456]);
    assert_eq!(log[3].0, b"GetEffectShaderTraitNumeric %d >> %.2f".to_vec());
    assert_eq!(double_of(&log[4].1), 2.5);
    drop(log);

    assert_eq!(get(&mut e, 77), 0.0);
    let cell = new_form(&mut e, 0xe0, VTBL_CELL, CELL);
    script_ref(&mut e, 1, cell);
    assert_eq!(get(&mut e, 5), 0.0);
}

/// Set- and GetEffectShaderTexturePath: textures 0 to 2 (the `TESTexture`s at +0x14C, +0x158,
/// +0x164, their `BSString` at +4): a path that outgrows the buffer takes a new one from the
/// game's heap and frees the old, a shorter one is copied over it, an empty one frees it and
/// leaves none (read back as `""`); texture 3 or another form: 0, nothing set or assigned.
#[test]
fn effect_shader_texture_paths_are_set_and_read() {
    let mut e = engine(true);
    e.register_double(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
    let freed = Rc::new(RefCell::new(Vec::new()));
    let f = freed.clone();
    e.register_double(0x00aa_4060, move |_, a| {
        f.borrow_mut().push(a[1]);
        Ret::default()
    });
    let shader = new_form(&mut e, 0x170, VTBL_EFFECT_SHADER, EFSH);
    script_ref(&mut e, 1, shader);
    let set = |e: &mut Engine, which: i32, path: &[u8]| {
        call(
            e,
            SET_EFFECT_SHADER_TEXTURE_PATH,
            &[form_arg(1), int(which), s(path)],
        )
        .1
    };
    let get = |e: &mut Engine, which: i32| {
        let (_, r) = call(
            e,
            GET_EFFECT_SHADER_TEXTURE_PATH,
            &[form_arg(1), int(which)],
        );
        text_of(e, r)
    };
    assert_eq!(get(&mut e, 1), b"", "none yet");

    assert_eq!(set(&mut e, 1, b"fx\\a.dds"), 1.0);
    let texture = shader + 0x158;
    let first = e.mem.u32(texture + 4);
    assert_eq!(e.mem.cstr(first), b"fx\\a.dds");
    assert_eq!(e.mem.u16(texture + 8), 8);
    assert_eq!(e.mem.u16(texture + 0xa), 8);
    assert_eq!(get(&mut e, 1), b"fx\\a.dds");

    assert_eq!(set(&mut e, 1, b"fx\\b.dds"), 1.0);
    assert_eq!(e.mem.u32(texture + 4), first, "fits: copied over");
    assert!(freed.borrow().is_empty());
    assert_eq!(set(&mut e, 1, b"fx\\longer.dds"), 1.0);
    assert_ne!(e.mem.u32(texture + 4), first);
    assert_eq!(*freed.borrow(), [first]);
    assert_eq!(get(&mut e, 1), b"fx\\longer.dds");
    assert_eq!(e.mem.u16(texture + 0xa), 13);

    let second = e.mem.u32(texture + 4);
    assert_eq!(set(&mut e, 1, b""), 1.0);
    assert_eq!(e.mem.u32(texture + 4), 0);
    assert_eq!(e.mem.u16(texture + 8), 0);
    assert_eq!(e.mem.u16(texture + 0xa), 0);
    assert_eq!(*freed.borrow(), [first, second]);
    assert_eq!(get(&mut e, 1), b"");

    assert_eq!(set(&mut e, 0, b"f.dds"), 1.0);
    assert_eq!(e.mem.cstr(e.mem.u32(shader + 0x14c + 4)), b"f.dds");
    assert_eq!(set(&mut e, 2, b"h.dds"), 1.0);
    assert_eq!(e.mem.cstr(e.mem.u32(shader + 0x164 + 4)), b"h.dds");
    assert_eq!(set(&mut e, 3, b"x.dds"), 0.0);
    assert_eq!(
        call(
            &mut e,
            GET_EFFECT_SHADER_TEXTURE_PATH,
            &[form_arg(1), int(3)]
        )
        .1,
        0.0
    );
    let cell = new_form(&mut e, 0xe0, VTBL_CELL, CELL);
    script_ref(&mut e, 2, cell);
    assert_eq!(
        call(
            &mut e,
            SET_EFFECT_SHADER_TEXTURE_PATH,
            &[form_arg(2), int(0), s(b"x.dds")]
        )
        .1,
        0.0
    );
}

/// Set- and GetLightingTemplateTraitNumeric: traits 1 to 16 (ambient, directional, fog colour
/// bytes; fog near and far; directional XY and Z whole numbers; fade, clip distance, power) by
/// their offsets from +0x18; the setter leaves the result 0; the getter echoes
/// `GetLightingTemplateTraitNumeric %d >> %f`; trait 0 or 17 or another form does nothing.
#[test]
fn lighting_template_traits_round_trip() {
    let mut e = engine(true);
    let printed = console(&mut e);
    let template = new_form(&mut e, 0x44, VTBL_LIGHTING_TEMPLATE, LGTM);
    script_ref(&mut e, 1, template);
    let set = |e: &mut Engine, which: i32, v: f64| {
        call(
            e,
            SET_LIGHTING_TEMPLATE_TRAIT_NUMERIC,
            &[form_arg(1), int(which), num(v)],
        )
        .1
    };
    let get = |e: &mut Engine, which: i32| {
        call(
            e,
            GET_LIGHTING_TEMPLATE_TRAIT_NUMERIC,
            &[form_arg(1), int(which)],
        )
        .1
    };
    let values = [
        10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0, 90.0, 100.5, 200.25, 45.0, 30.0, 0.5,
        8000.0, 2.5,
    ];
    for (i, v) in values.iter().enumerate() {
        assert_eq!(set(&mut e, i as i32 + 1, *v), 0.0, "the setter's result");
    }
    assert_eq!(e.mem.u8(template + 0x18), 10);
    assert_eq!(e.mem.u8(template + 0x1c + 2), 60);
    assert_eq!(e.mem.u8(template + 0x20 + 2), 90);
    assert_eq!(e.mem.f32(template + 0x24), 100.5);
    assert_eq!(e.mem.f32(template + 0x28), 200.25);
    assert_eq!(e.mem.u32(template + 0x2c), 45);
    assert_eq!(e.mem.u32(template + 0x30), 30);
    assert_eq!(e.mem.f32(template + 0x34), 0.5);
    assert_eq!(e.mem.f32(template + 0x38), 8000.0);
    assert_eq!(e.mem.f32(template + 0x3c), 2.5);
    for (i, v) in values.iter().enumerate() {
        assert_eq!(get(&mut e, i as i32 + 1), *v, "trait {}", i + 1);
    }
    let log = printed.borrow();
    assert_eq!(log.len(), 16);
    assert_eq!(
        log[9].0,
        b"GetLightingTemplateTraitNumeric %d >> %f".to_vec()
    );
    assert_eq!((log[9].1[0], double_of(&log[9].1)), (10, 100.5));
    drop(log);

    let before = e.mem.u32(template + 0x18);
    for out in [0, 17, -1] {
        assert_eq!(set(&mut e, out, 99.0), 0.0);
        assert_eq!(get(&mut e, out), 0.0);
    }
    assert_eq!(e.mem.u32(template + 0x18), before);
    let cell = new_form(&mut e, 0xe0, VTBL_CELL, CELL);
    script_ref(&mut e, 1, cell);
    assert_eq!(get(&mut e, 1), 0.0);
    assert_eq!(printed.borrow().len(), 16);
}

/// The lighting template cell commands do nothing but answer 0.
#[test]
fn lighting_template_cell_is_empty() {
    let mut e = engine(true);
    let template = new_form(&mut e, 0x44, VTBL_LIGHTING_TEMPLATE, LGTM);
    let cell = new_form(&mut e, 0xe0, VTBL_CELL, CELL);
    e.mem.set_u32(template + 0x40, cell);
    script_ref(&mut e, 1, template);
    script_ref(&mut e, 2, cell);
    assert_eq!(
        call(&mut e, GET_LIGHTING_TEMPLATE_CELL, &[form_arg(1)]).1,
        0.0
    );
    assert_eq!(
        call(
            &mut e,
            SET_LIGHTING_TEMPLATE_CELL,
            &[form_arg(1), form_arg(2)]
        )
        .1,
        0.0
    );
    assert_eq!(e.mem.u32(template + 0x40), cell);
}
