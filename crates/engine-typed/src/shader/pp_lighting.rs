//! `BSShaderPPLightingProperty`-derived class (`010b9910`) methods the linker placed in
//! `run_00bb4520`: the constructor and destructor, the RTTI getter, the create function, the pass
//! list set-up and the small vtable jumps.
//!
//! The class is 0x108 bytes: the base `BSShaderPPLightingProperty`'s fields, then its own pass at
//! +0x100. Floats: one compare of a float with 0.0, exact in `f64`.

use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// The class's vtable (`010b9910`) and RTTI record (`012007b0`).
const VTABLE: u32 = 0x010b_9910;
const RTTI: u32 = 0x0120_07b0;
/// The base class's constructor (`00b66f50`) and destructor (`00b67380`), and the allocation
/// (`00aa13e0`).
const PP_LIGHTING_CONSTRUCTOR: u32 = 0x00b6_6f50;
const PP_LIGHTING_DESTRUCTOR: u32 = 0x00b6_7380;
const NI_NEW: u32 = 0x00aa_13e0;
/// The class's own pass word (+0x100).
const OWN_PASS: u32 = 0x100;
/// The base methods the jumps reach: `00b68dc0`, `00b667e0`, `PostLinkObject` (`00b68fe0`)
/// and `GetViewerStrings` (`00b690d0`).
const PP_LIGHTING_SET_STATE: u32 = 0x00b6_8dc0;
const PP_LIGHTING_TEST_GEOMETRY: u32 = 0x00b6_67e0;
const PP_LIGHTING_POST_LINK_OBJECT: u32 = 0x00b6_8fe0;
/// The pass list's maker (`00ba97b0`) at +0x50, and `RenderPassArray::Add` (`00ba9ee0`).
const CHECK_CREATE_PASSES: u32 = 0x00ba_97b0;
const PASSES: u32 = 0x50;
const RENDER_PASS_ARRAY_ADD: u32 = 0x00ba_9ee0;
/// The flags word at +0x20 (bit 1 read).
const FLAGS: u32 = 0x20;

// Typed from 00bb4520
/// The default constructor: the base constructor, the vtable, then the pass at +0x100 cleared.
/// Answers `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(PP_LIGHTING_CONSTRUCTOR, &args![this]);
    e.mem.set_u32(this.addr(), VTABLE);
    e.mem.set_u32(this.addr() + OWN_PASS, 0);
    this
}

// Typed from 00bb44f0
/// A vtable entry: a jump to `00b68dc0` with the same `this` and word.
pub fn jump_68dc0(e: &mut Engine, this: Ptr, word: u32) {
    e.call(PP_LIGHTING_SET_STATE, &args![this, word]);
}

// Typed from 00bb4500
/// A vtable entry: a jump to `00b667e0` with the same `this` and word; answers its bool.
pub fn jump_667e0(e: &mut Engine, this: Ptr, word: u32) -> bool {
    e.call(PP_LIGHTING_TEST_GEOMETRY, &args![this, word]).bool()
}

// Typed from 00bb4510
/// A vtable entry: a jump to `BSShaderPPLightingProperty::PostLinkObject` with the same `this`
/// and word.
pub fn post_link_object(e: &mut Engine, this: Ptr, word: u32) {
    e.call(PP_LIGHTING_POST_LINK_OBJECT, &args![this, word]);
}

// Typed from 00bb45b0
/// The destructor: the vtable, then the base `BSShaderPPLightingProperty` destructor.
pub fn destroy(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(PP_LIGHTING_DESTRUCTOR, &args![this]);
}

// Typed from 00bb45c0
/// A vtable entry (`ECX` unread): answers the address `012007b0`.
pub fn rtti(_e: &mut Engine, _this: Ptr) -> Ptr {
    Ptr::new(RTTI)
}

// Typed from 00bb45d0
/// The creator the stream's registration holds, no arguments: 0x108 bytes allocated; when that
/// succeeds the constructor's body runs on them. Answers the block or null.
pub fn create_object(e: &mut Engine) -> u32 {
    let block = e.call(NI_NEW, &args![0x108u32]).u32();
    if block == 0 {
        return 0;
    }
    typed_call!(FAMILY, 0x00bb_4520, construct(e, Ptr::new(block)));
    block
}

// Typed from 00bb5c90
/// One word (a geometry): answers 0 when 0.0 is below the float at +0xe0 (a NaN goes on). Else
/// makes the pass list at +0x50; when it is empty, adds one pass for the geometry: by whether the
/// geometry's +0xb8 block has +0x28 set, bit 9 of its +0x9c block's `u16` +0x18 (false without
/// one) and bit 1 of the flags at +0x20: 0x2ec/0x2ed, 0x2e6/0x2e7 with +0x28; 0x2e0/0x2e1,
/// 0x2da/0x2db without. Answers the pass list.
pub fn setup_passes(e: &mut Engine, this: Ptr, geometry: u32) -> u32 {
    let base = this.addr();
    let value = f64::from(f32::from_bits(e.mem.u32(base + 0xe0)));
    if 0.0 < value {
        return 0;
    }
    let block = e.mem.u32(geometry + 0x9c);
    let mut bit9 = false;
    if block != 0 {
        bit9 = (e.mem.u16(block + 0x18) >> 9) & 1 != 0;
    }
    let data = e.mem.u32(geometry + 0xb8);
    let set = e.mem.u32(data + 0x28) != 0;
    e.call(CHECK_CREATE_PASSES, &args![base, 1u32]);
    let list = e.mem.u32(base + PASSES);
    if e.mem.u32(list + 0x10) != 0 {
        return e.mem.u32(base + PASSES);
    }
    let bit1 = e.mem.u8(base + FLAGS) & 2 != 0;
    let pass: u32 = match (set, bit9, bit1) {
        (true, true, true) => 0x2ed,
        (true, true, false) => 0x2ec,
        (true, false, true) => 0x2e7,
        (true, false, false) => 0x2e6,
        (false, true, true) => 0x2e1,
        (false, true, false) => 0x2e0,
        (false, false, true) => 0x2db,
        (false, false, false) => 0x2da,
    };
    e.call(
        RENDER_PASS_ARRAY_ADD,
        &args![list, geometry, pass, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32],
    );
    e.mem.u32(base + PASSES)
}

/// The base class's member copy (`00b665d0`), the memory manager (`011f6238`) and its
/// allocation (`00aa3e40`), the `RenderPass` constructor (`00ba8ec0`), the base
/// `SetupGeometry` (`00b67a40`), `NiAVObject::GetProperty` (`00a59d30`) and its user
/// (`00654640`).
const PP_LIGHTING_COPY_MEMBERS: u32 = 0x00b6_65d0;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const RENDER_PASS_CONSTRUCTOR: u32 = 0x00ba_8ec0;
const PP_LIGHTING_SETUP_GEOMETRY: u32 = 0x00b6_7a40;
const GET_PROPERTY: u32 = 0x00a5_9d30;
const USE_PROPERTY: u32 = 0x0065_4640;
/// The thread block's allocation context (+0x2b4).
const TLS_CONTEXT: u32 = 0x2b4;
/// `iShader` +0x58, `iShaderPropertyType` +0x1c, the depth bias +0x5c and the first flags word
/// +0x20.
const SHADER: u32 = 0x58;
const SHADER_PROPERTY_TYPE: u32 = 0x1c;
const DEPTH_BIAS: u32 = 0x5c;
const FLAGS0: u32 = 0x20;

// Typed from 00bb4540
/// The constructor that takes an object, one word: the base constructor, the vtable, the
/// object's vtable slot +0xcc with `this`, then `iShader` 0x1d and `iShaderPropertyType` 0xc.
/// Answers `this`.
pub fn construct_with_object(e: &mut Engine, this: Ptr, object: u32) -> Ptr {
    e.call(PP_LIGHTING_CONSTRUCTOR, &args![this]);
    e.mem.set_u32(this.addr(), VTABLE);
    e.vcall(object, 0xcc, &args![this]);
    e.mem.set_u32(this.addr() + SHADER, 0x1d);
    e.mem.set_u32(this.addr() + SHADER_PROPERTY_TYPE, 0xc);
    this
}

// Typed from 00bb4650
/// The scalar deleting destructor: the vtable, the base destructor, then the 0x108-byte free
/// when bit 0 of `flags` is set. Answers `this`.
pub fn delete_object(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(PP_LIGHTING_DESTRUCTOR, &args![this]);
    if super::low8(flags) & 1 != 0 {
        e.call(0x00aa_1460, &args![this, 0x108u32]);
    }
    this
}

// Typed from 00bb4680
/// `CreateClone`, one word (the process): with the thread's allocation context at 0x28 (put back
/// at the end), a 0x108-byte object through the base constructor, this class's vtable and the
/// pass at +0x100 cleared (0 when the allocation fails), then the base member copy into it
/// (which still runs for a null clone). Answers the clone.
pub fn create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let tls = e.tls();
    let saved = e.mem.u32(tls + TLS_CONTEXT);
    e.mem.set_u32(tls + TLS_CONTEXT, 0x28);
    let block = e.call(NI_NEW, &args![0x108u32]).u32();
    let clone = if block == 0 {
        Ptr::NULL
    } else {
        e.call(PP_LIGHTING_CONSTRUCTOR, &args![block]);
        e.mem.set_u32(block, VTABLE);
        e.mem.set_u32(block + OWN_PASS, 0);
        Ptr::new(block)
    };
    e.call(PP_LIGHTING_COPY_MEMBERS, &args![this, clone, process]);
    e.mem.set_u32(tls + TLS_CONTEXT, saved);
    clone
}

// Typed from 00bb5dd0
/// The class's single pass for `geometry`, made once and kept at +0x100: 0 when bit 26 or 27 of
/// the first flag word is set; otherwise the kept pass, or a new 0x10-byte `RenderPass` from the
/// memory manager for `geometry` (pass 0x1da with bit 1 of the flags and vertex colours on the
/// geometry data, 0x1d9 with bit 1 only, 0x1d8 with colours only, else 0x1d7; first pass, no
/// lights), stored and answered (a failed allocation stores and answers 0).
pub fn own_pass(e: &mut Engine, this: Ptr, geometry: u32) -> u32 {
    let flags = e.mem.u32(this.addr() + FLAGS0);
    if flags & 0x0400_0000 != 0 || flags & 0x0800_0000 != 0 {
        return 0;
    }
    let data = e.mem.u32(geometry + 0xb8);
    let colours = e.mem.u32(data + 0x28) != 0;
    if e.mem.u32(this.addr() + OWN_PASS) != 0 {
        return e.mem.u32(this.addr() + OWN_PASS);
    }
    let pass_enum: u32 = match (super::low8(flags) & 2 != 0, colours) {
        (true, true) => 0x1da,
        (true, false) => 0x1d9,
        (false, true) => 0x1d8,
        (false, false) => 0x1d7,
    };
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x10u32])
        .u32();
    if block == 0 {
        e.mem.set_u32(this.addr() + OWN_PASS, 0);
        return e.mem.u32(this.addr() + OWN_PASS);
    }
    let pass = e
        .call(
            RENDER_PASS_CONSTRUCTOR,
            &args![block, geometry, pass_enum, 1u32, 0u32, 0u32],
        )
        .u32();
    e.mem.set_u32(this.addr() + OWN_PASS, pass);
    pass
}

// Typed from 00bb5ff0
/// The class's `SetupGeometry` on `geometry`; with bit 19 of the first flag word set the depth
/// bias becomes 1.0; then the geometry's property 10, when it has one, goes to `00654640` on the
/// geometry. Answers what `SetupGeometry` answered.
pub fn setup_geometry(e: &mut Engine, this: Ptr, geometry: u32) -> bool {
    let set_up = e
        .call(PP_LIGHTING_SETUP_GEOMETRY, &args![this, geometry])
        .u8();
    if e.mem.u32(this.addr() + FLAGS0) & 0x0008_0000 != 0 {
        e.mem.set_u32(this.addr() + DEPTH_BIAS, 1.0f32.to_bits());
    }
    let property = e.call(GET_PROPERTY, &args![geometry, 0xau32]).u32();
    if property != 0 {
        e.call(USE_PROPERTY, &args![geometry, property]);
    }
    set_up != 0
}

/// `BSShaderPPLightingProperty::GetViewerStrings` (`00b690d0`), `NiGetViewerString`
/// (`00a7d330`) and the string array's grow (`0096ad30`) and set (`0096ae90`).
const PP_LIGHTING_VIEWER_STRINGS: u32 = 0x00b6_90d0;
const VIEWER_STRING: u32 = 0x00a7_d330;
const ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const ARRAY_SET_AT: u32 = 0x0096_ae90;

// Typed from 00bb5fa0
/// `GetViewerStrings`, one word (the string array; `this` only passed in `ECX`): the base's
/// viewer strings run, then the class name is added at the array's end (grown first when full).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    e.call(PP_LIGHTING_VIEWER_STRINGS, &args![this, strings]);
    let rtti = e.mem.u32(RTTI);
    let string = e.call(VIEWER_STRING, &args![rtti]).u32();
    let index = u32::from(e.mem.u16(strings + 0xa));
    if index >= u32::from(e.mem.u16(strings + 8)) {
        let grow = u32::from(e.mem.u16(strings + 0xe));
        e.call(ARRAY_SET_SIZE, &args![strings, grow.wrapping_add(index)]);
    }
    e.with_stack(4, |e, element| {
        e.mem.set_u32(element.addr(), string);
        e.call(ARRAY_SET_AT, &args![strings, index, element.addr()]);
    });
}
