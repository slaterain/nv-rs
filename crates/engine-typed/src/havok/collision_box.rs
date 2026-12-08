//! `bhkCollisionBox` (`bhkcollisionbox.obj`): the destructor, `Add`, `Update`, `Init` and the
//! viewer strings.
//!
//! `bhkCollisionBox` (0x20 bytes, vtable `010c477c`) is a `bhkSimpleShapePhantom` that follows a
//! character controller (`+0x18`): its `Update` copies the controller's position to the phantom
//! and sizes the phantom's shape from it.
//!
//! **Threads.** Boxes are added, updated and streamed on the main thread and on the Havok
//! threads: [`Threads::Both`] as the family. **Floats.** The x87 multiplies are done over
//! [`crate::native::Real`] (`at_precision!`): one step rounded to the running thread's precision,
//! stored to `f32`; a loaded float is quieted with [`x87_quiet`].

use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet;
use engine_core::{args, layout, Engine};

use crate::native::Real;

/// `~bhkSimpleShapePhantom` (`00c9eec0`), its `Init` (`00c9f050`) and `GetViewerStrings`
/// (`00c9f270`).
const SIMPLE_SHAPE_PHANTOM_DESTRUCT: u32 = 0x00c9_eec0;
const SIMPLE_SHAPE_PHANTOM_INIT: u32 = 0x00c9_f050;
const SIMPLE_SHAPE_PHANTOM_GET_VIEWER_STRINGS: u32 = 0x00c9_f270;
/// `bhkWorldObject::Add` (`00c85810`, thiscall: the world; answers a bool), `GetAVObject`
/// (`00c85c80`, thiscall on the owner: a word) and `SetAVObject` (`00c85c10`, thiscall: the
/// object and a word).
const WORLD_OBJECT_ADD: u32 = 0x00c8_5810;
const WORLD_OBJECT_GET_AV_OBJECT: u32 = 0x00c8_5c80;
const WORLD_OBJECT_SET_AV_OBJECT: u32 = 0x00c8_5c10;
/// `hkColor::rgbFromChars` (`00cabb00`, cdecl: four bytes) and `bhkWorld::SetDebugObjectColor`
/// (`00c68e30`, thiscall on the world: the object and the color).
const COLOR_FROM_CHARS: u32 = 0x00ca_bb00;
const WORLD_SET_DEBUG_OBJECT_COLOR: u32 = 0x00c6_8e30;
/// The character controller's position (`00621a40`, thiscall: a 16-byte vector) and the
/// function that takes a position vector (`006230f0`, thiscall on the box).
const CONTROLLER_GET_POSITION: u32 = 0x0062_1a40;
const SET_POSITION: u32 = 0x0062_30f0;
/// A function of no effect called on the box (`00a29680`: one `RET`).
const NO_EFFECT: u32 = 0x00a2_9680;
/// `NiGetViewerString` (`00a7d330`, cdecl: name) and the string array's resize (`0096ad30`)
/// and store (`0096ae90`).
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;
/// The vtable of `bhkCollisionBox`, `bNoCollision` and `ms_RTTI` (its first word is the class
/// name).
const COLLISION_BOX_VTABLE: u32 = 0x010c_477c;
const NO_COLLISION: u32 = 0x0126_8440;
const COLLISION_BOX_RTTI: u32 = 0x0126_8444;
/// The default vector (`011f4288`) used when the owner has none, and the `float` constants the
/// update multiplies by: the controller position's scale (`011b21e8`) and the factor of the
/// shape's radius (`0126844c`).
const DEFAULT_VECTOR: u32 = 0x011f_4288;
const POSITION_SCALE: u32 = 0x011b_21e8;
const RADIUS_FACTOR: u32 = 0x0126_844c;
/// The debug color of a box added to a world: (30, 130, 0, 20).
const DEBUG_COLOR: [u32; 4] = [0x1e, 0x82, 0, 0x14];
/// Per-thread word the Havok-allocating functions set to 0x10 (`TLS + 0x2b4`).
const SCOPE_WORD: u32 = 0x2b4;

layout! {
    /// `bhkCollisionBox` (Xbox PDB, 0x20 bytes).
    pub struct BhkCollisionBox: 0x20 {
        /// `phkObject` (Xbox PDB): the Havok phantom.
        0x08 phkObject: Ptr,
        /// `pInfo` (Xbox PDB).
        0x0C pInfo: Ptr,
        /// `iFlags` (Xbox PDB).
        0x10 iFlags: u32,
        /// `cFlags` (Xbox PDB).
        0x14 cFlags: u8,
        /// `pCharController` (Xbox PDB).
        0x18 pCharController: Ptr,
        /// `bDisabled` (Xbox PDB).
        0x1C bDisabled: bool,
    }
}

/// An x87 `FLD dword` of the float at `address`.
fn load_quiet(e: &Engine, address: u32) -> f32 {
    x87_quiet(e.mem.f32(address))
}

/// Sets the per-thread word `TLS + 0x2b4` to 0x10, answering the thread block and the old value.
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let thread = e.tls();
    let saved = e.mem.u32(thread + SCOPE_WORD);
    e.mem.set_u32(thread + SCOPE_WORD, 0x10);
    (thread, saved)
}

fn leave_scope(e: &mut Engine, scope: (u32, u32)) {
    e.mem.set_u32(scope.0 + SCOPE_WORD, scope.1);
}

/// Stores the string pointer `text` in the string array: grows the array by its grow-by
/// (`0096ad30`) when the size (`+0xa`) has reached the capacity (`+8`), then stores through
/// `0096ae90` (array, index = the old size, address of the pointer).
fn store_text(e: &mut Engine, array: u32, text: u32) {
    let size = u32::from(e.mem.u16(array + 0xa));
    if size >= u32::from(e.mem.u16(array + 8)) {
        let grow_by = u32::from(e.mem.u16(array + 0xe));
        e.call(STRING_ARRAY_SET_SIZE, &args![array, grow_by + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRING_ARRAY_SET_AT, &args![array, size, slot]);
    });
}

// Typed from 00cbe880
/// `bhkCollisionBox::~bhkCollisionBox`: sets the vtable and continues in
/// `~bhkSimpleShapePhantom` (`00c9eec0`).
pub fn bhk_collision_box_destructor(e: &mut Engine, this: Ptr<BhkCollisionBox>) {
    e.mem.set_u32(this.addr(), COLLISION_BOX_VTABLE);
    e.call(SIMPLE_SHAPE_PHANTOM_DESTRUCT, &args![this]);
}

// Typed from 00cbe890
/// `bhkCollisionBox::Add`, `(world)`: answers false at once for a disabled box (`+0x1c`).
/// Otherwise `bhkWorldObject::Add` (`00c85810`) adds it, and when that succeeded the world gets
/// the debug color (`rgbFromChars(30, 130, 0, 20)`, `00cabb00`) for the box (`00c68e30`).
/// Answers the result of the add.
pub fn bhk_collision_box_add(e: &mut Engine, this: Ptr<BhkCollisionBox>, world: Ptr) -> u8 {
    if e.get(this, BhkCollisionBox::bDisabled) {
        return 0;
    }
    let added = e.call(WORLD_OBJECT_ADD, &args![this, world]).u8();
    if added != 0 {
        let color = e
            .call(
                COLOR_FROM_CHARS,
                &args![
                    DEBUG_COLOR[0],
                    DEBUG_COLOR[1],
                    DEBUG_COLOR[2],
                    DEBUG_COLOR[3]
                ],
            )
            .u32();
        e.call(WORLD_SET_DEBUG_OBJECT_COLOR, &args![world, this, color]);
    }
    added
}

// Typed from 00cbe8d0
/// `bhkCollisionBox::Update`: does nothing while `bNoCollision` (`01268440`) is set or without
/// a character controller. The position vector and a weight come from the controller's owner
/// (`+0x594`) when it has one whose `GetAVObject(0)` (`00c85c80`) answers an object: the vector
/// at that object's `+0x20` (the default `011f4288` when 0), its three first lanes copied and
/// its fourth lane the weight. Otherwise the vector is the controller's position (`00621a40`)
/// with its first three lanes multiplied by the scale `011b21e8` and the weight 1. A weight that
/// is not above 0 (NaN included) becomes 1. The phantom's shape (the first word of the Havok
/// object's `+0x10`; `00a29680` runs twice on the box first) gets the radius `0126844c` times
/// the weight at its `+0x10`, and the box takes the vector (`006230f0`).
pub fn bhk_collision_box_update(e: &mut Engine, this: Ptr<BhkCollisionBox>) {
    if e.mem.u8(NO_COLLISION) != 0 {
        return;
    }
    let controller = e.get(this, BhkCollisionBox::pCharController);
    if controller.addr() == 0 {
        return;
    }
    let owner = e.mem.u32(controller.addr() + 0x594);
    let object = if owner != 0 {
        e.call(WORLD_OBJECT_GET_AV_OBJECT, &args![owner, 0u32])
            .u32()
    } else {
        0
    };
    e.with_stack(0x10, |e, vector| {
        let base = vector.addr();
        let mut weight = if object != 0 {
            let mut source = e.mem.u32(object + 0x20);
            if source == 0 {
                source = DEFAULT_VECTOR;
            }
            for lane in 0..3 {
                let word = e.mem.u32(source + 4 * lane);
                e.mem.set_u32(base + 4 * lane, word);
            }
            load_quiet(e, source + 0xc)
        } else {
            let position = e.call(CONTROLLER_GET_POSITION, &args![controller]).u32();
            for lane in 0..4 {
                let word = e.mem.u32(position + 4 * lane);
                e.mem.set_u32(base + 4 * lane, word);
            }
            let scale = load_quiet(e, POSITION_SCALE);
            for lane in 0..3 {
                let value = load_quiet(e, base + 4 * lane);
                let product =
                    at_precision!((R::load(value.to_bits()) * R::load(scale.to_bits())).store());
                e.mem.set_u32(base + 4 * lane, product);
            }
            1.0
        };
        let object_pointer = e.get(this, BhkCollisionBox::phkObject).addr();
        let shape = if object_pointer != 0 {
            e.call(NO_EFFECT, &args![this]);
            e.call(NO_EFFECT, &args![this]);
            e.mem.u32(object_pointer + 0x10)
        } else {
            0
        };
        let positive = weight > 0.0;
        if !positive {
            weight = 1.0;
        }
        let factor = load_quiet(e, RADIUS_FACTOR);
        let radius = at_precision!((R::load(factor.to_bits()) * R::load(weight.to_bits())).store());
        e.mem.set_u32(shape + 0x10, radius);
        e.call(SET_POSITION, &args![this, vector]);
    });
}

// Typed from 00cbe9f0
/// `bhkCollisionBox::Init`, `(cinfo, controller)`: clears `bDisabled`, runs
/// `bhkSimpleShapePhantom::Init` (`00c9f050`) on the Cinfo and stores the controller at
/// `+0x18`. With a controller, `SetAVObject` (`00c85c10`) is given the object its owner
/// (`+0x594`) answers from `GetAVObject(0)` (`00c85c80`), or 0 without an owner, and 0.
pub fn bhk_collision_box_init(
    e: &mut Engine,
    this: Ptr<BhkCollisionBox>,
    cinfo: Ptr,
    controller: Ptr,
) {
    e.set(this, BhkCollisionBox::bDisabled, false);
    e.call(SIMPLE_SHAPE_PHANTOM_INIT, &args![this, cinfo]);
    e.set(this, BhkCollisionBox::pCharController, controller);
    if controller.addr() == 0 {
        return;
    }
    let owner = e.mem.u32(controller.addr() + 0x594);
    let object = if owner != 0 {
        e.call(WORLD_OBJECT_GET_AV_OBJECT, &args![owner, 0u32])
            .u32()
    } else {
        0
    };
    e.call(WORLD_OBJECT_SET_AV_OBJECT, &args![this, object, 0u32]);
}

// Typed from 00cbea40
/// `bhkCollisionBox::GetViewerStrings`, `(strings)`: inside the `TLS + 0x2b4 = 0x10` scope, the
/// base strings (`00c9f270`) and the class name (`NiGetViewerString` of the first word of the
/// RTTI at `01268444`) stored in the string array.
pub fn bhk_collision_box_get_viewer_strings(
    e: &mut Engine,
    this: Ptr<BhkCollisionBox>,
    strings: Ptr,
) {
    let scope = enter_scope(e);
    e.call(
        SIMPLE_SHAPE_PHANTOM_GET_VIEWER_STRINGS,
        &args![this, strings],
    );
    let name = e.mem.u32(COLLISION_BOX_RTTI);
    let text = e.call(GET_VIEWER_STRING, &args![name]).u32();
    store_text(e, strings.addr(), text);
    leave_scope(e, scope);
}
