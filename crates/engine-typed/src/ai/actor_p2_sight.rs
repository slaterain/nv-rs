//! The `Actor` source unit's part 2 (batch ai-004), the actor's sight and its neighbours: what the
//! actors' detection, combat and the condition functions ask of an actor's eyes.
//!
//! - `Actor::RestoreActorValue` (`0088b740`), which the regeneration steps (`0088b510`, `0088b5a0`,
//!   `0088b660`) end with: a positive amount for a value below 0, a negative one for a value with
//!   the flag `0x200`, through the actor's slot 0x3ac.
//! - The name of the process's package's type (`0088b7f0`, the table `0119bcb0`) and the weapon
//!   reach of the setting `011cf1e0` (`0088b850`).
//! - `Actor::LineOfSight` (`0088b880`): the early answers (no 3D, close by, the process's own test
//!   without a ray), the view cone, the override flag and up to three rays from the sight origin
//!   (the process's object, or the actor's position raised by its eye level, its sneak height or
//!   three quarters of its height) at heights of the target or at its process's objects, through
//!   the cell's pick with a box of the rays and a filter from the character controller.
//! - The sight of a point (`0088c240`): the view cone and one ray to the point, seen when nothing
//!   is hit or the hit is closer than 5 to the point.
//! - `Actor::IsPointInViewCone` (`0088c570`) and `Actor::Has360LineOfSight` (`0088c600`).
//!
//! **Native.** Between these and the AI family's other functions the calls are typed calls; the
//! other families' typed functions are typed calls too (the leaves, the dispatch family's position,
//! word store and lane, the extra data's form, the draw family's object position, the AI queries'
//! combat byte, parent cell and package type, the game update's setting, walking test and cell
//! world, the cell references' loaded test, the havok family's box steps, the pathing family's
//! point maths, thread heap and query radius, the scene's reference of a 3D object). Every slot is
//! called through the slot, and every other callee by address, as the exe calls it.
//!
//! **Threads and floats.** These run on main and on the AI threads, so the family's row says both.
//! Every computed float is the exe's x87 step at the running thread's precision
//! (`engine_core::x87`: the view cone in radians, the eye point's height and the sum it raises the
//! origin by, the target's extent, the rays' heights, the ray's distance scale, the half cone),
//! stored as the exe stores it; a moved float is loaded as `FLD` loads it (a signalling NaN quieted)
//! and compared as the exe's `FCOMP` and flag tests compare it; a value a callee leaves in `ST0` is
//! compared as it is.

use super::{actor_p2_speed, actor_p6b, actor_update, movement, word_as, FAMILY};
use crate::{
    ai_queries, cell_refs, dispatch, draw, extra_data, game_update, havok, pathing, scene,
};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// The player and the `TES` object.
const PLAYER: u32 = 0x011d_ea3c;
const TES: u32 = 0x011d_ea10;
/// The exe's doubles: 0.0 (`01012060`), 0.5 (`01011588`), the close distance 2.0 (`01011590`),
/// the eye point's share of the height 0.75 (`0101de30`), the squared distance 25.0 (`0104f2f0`)
/// and degrees to radians (`01023128`).
const ZERO_DOUBLE: u32 = 0x0101_2060;
const HALF_DOUBLE: u32 = 0x0101_1588;
const CLOSE_DISTANCE: u32 = 0x0101_1590;
const EYE_SHARE: u32 = 0x0101_de30;
const NEAR_SQUARED: u32 = 0x0104_f2f0;
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
/// The floats: the three shares of the target's extent the rays aim at, the box's margin and the
/// numerator of the ray's distance scale.
const RAY_SHARES: [u32; 3] = [0x0101_6264, 0x0101_6248, 0x0101_622c];
const BOX_MARGIN: u32 = 0x011d_f6bc;
const SCALE_NUMERATOR: u32 = 0x011a_32dc;
/// The override byte (sight without rays) and the ray counter.
const OVERRIDE: u32 = 0x011d_f678;
const RAY_COUNTER: u32 = 0x011d_ea34;
/// The settings: the view cone in degrees and the weapon reach.
const VIEW_CONE_SETTING: u32 = 0x011c_d668;
const WEAPON_REACH_SETTING: u32 = 0x011c_f1e0;
/// The package types' names.
const TYPE_NAMES: u32 = 0x0119_bcb0;
/// What `LineOfSight` stores for the ray that was clear (its first, second or third).
const RAY_RESULTS: [u32; 3] = [2, 1, 0];
/// The collision layer of the rays.
const RAY_LAYER: u32 = 0x25;

/// The actor's process (+0x68) and actor value owner (+0xa4).
const PROCESS: u32 = 0x68;
const VALUE_OWNER: u32 = 0xa4;

/// The callees by address: the actor value's flag test, the weapon reach formula, the reference's
/// distance and scale, the pick data's construction and setters, the ray query's construction and
/// destruction, the filter word's parts, the vector copy and the box's start, the vector from a
/// float, the cell world's lock, its counted object's word, the pick's entries' release,
/// `TES::Pick`, the pick's blocked byte and hit point, and the angle helpers.
const VALUE_HAS_FLAGS: u32 = 0x0040_6d70;
const CALC_WEAPON_REACH: u32 = 0x0064_63e0;
const DISTANCE_FROM_REFERENCE: u32 = 0x0057_23b0;
const SCALE: u32 = 0x0056_7400;
const PICK_CONSTRUCT: u32 = 0x004a_3c20;
const PICK_SET_QUERY: u32 = 0x0059_ceb0;
const PICK_SET_START: u32 = 0x004a_3da0;
const PICK_SET_END: u32 = 0x004a_3eb0;
const PICK_SET_FILTER: u32 = 0x004a_3f70;
const PICK_SET_ENTRIES: u32 = 0x0050_0a20;
const PICK_BLOCKED: u32 = 0x0063_2ce0;
const PICK_HIT_POINT: u32 = 0x005d_be60;
const QUERY_CONSTRUCT: u32 = 0x0062_a190;
const QUERY_DESTRUCT: u32 = 0x0059_cee0;
const FILTER_SET_LAYER: u32 = 0x004a_39f0;
const FILTER_GROUP: u32 = 0x004a_3a20;
const FILTER_SET_GROUP: u32 = 0x0059_ce80;
const VECTOR_COPY: u32 = 0x0055_3fc0;
const BOX_START: u32 = 0x0062_8950;
const VECTOR_FROM_FLOAT: u32 = 0x005d_bf20;
const WORLD_LOCK: u32 = 0x0062_19c0;
const COUNTED_WORD: u32 = 0x0062_86d0;
const FREE_ENTRIES: u32 = 0x005e_0b60;
const TES_PICK: u32 = 0x0045_8420;
const Z_ANGLE: u32 = 0x004b_13c0;
const ANGLE_DIFFERENCE: u32 = 0x004b_15e0;

/// A double constant of the exe (a memory operand of an x87 instruction).
fn double_at(e: &Engine, at: u32) -> f64 {
    f64::from_bits(e.mem.u64(at))
}

/// The actor's process (its word +0x68, read afresh where the exe reads it).
fn process_of(e: &Engine, actor: u32) -> u32 {
    e.mem.u32(actor.wrapping_add(PROCESS))
}

/// The bits of a float pushed as an argument through `FLD`/`FSTP` (a signalling NaN quieted).
fn pushed(bits: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(bits))
}

// Typed from 0088b740
/// `Actor::RestoreActorValue` (Xbox PDB; `thiscall(actor, value, amount)`, `RET 8`): an `amount`
/// above 0 goes to the actor's slot 0x3ac (`value`, amount, 0) when the actor value owner's current
/// value (slot 0x14) is below 0; otherwise an `amount` below 0 does when the value has the flag
/// `0x200` (`00406d70`).
pub fn restore_actor_value(e: &mut Engine, this: Ptr, value: u32, amount: f32) {
    let actor = this.addr();
    let amount = amount.to_bits();
    let zero = double_at(e, ZERO_DOUBLE);
    // `FCOMP` with 0.0, `TEST AH, 0x41`, `JNE`: only an amount above 0 (not a NaN) asks the owner.
    if x87_load32(amount) > zero {
        let current = e
            .vcall(actor.wrapping_add(VALUE_OWNER), 0x14, &args![value])
            .f64();
        // `TEST AH, 5`, `JP`: a current value below 0 (not a NaN) takes the amount.
        if current < zero {
            e.vcall(actor, 0x3ac, &args![value, pushed(amount), 0u32]);
            return;
        }
    }
    if e.call(VALUE_HAS_FLAGS, &args![value, 0x200u32]).u8() != 0 && x87_load32(amount) < zero {
        e.vcall(actor, 0x3ac, &args![value, pushed(amount), 0u32]);
    }
}

// Typed from 0088b7f0
/// The name of the type (`0041ca90`) of the package the process's slot 0x22c answers, from the
/// table at `0119bcb0` (the condition functions compare it with "Alarm"); 0 without a process or a
/// package. The map has no name for it.
pub fn procedure_name(e: &mut Engine, this: Ptr) -> u32 {
    let actor = this.addr();
    if process_of(e, actor) == 0 {
        return 0;
    }
    if e.vcall(process_of(e, actor), 0x22c, &[]).u32() == 0 {
        return 0;
    }
    let package = e.vcall(process_of(e, actor), 0x22c, &[]).u32();
    let kind = typed_call!(
        ai_queries::FAMILY,
        0x0041_ca90,
        ai_queries::queries::package_type(e, package)
    );
    e.mem
        .u32(TYPE_NAMES.wrapping_add((kind as u32).wrapping_mul(4)))
}

// Typed from 0088b850
/// `CombatFormulas::CalcWeaponReach` (`006463e0`) of the setting `011cf1e0`'s float, pushed as
/// `FLD`/`FSTP` push it; `this` is not read. The map has no name for it.
pub fn weapon_reach(e: &mut Engine, _this: Ptr) -> f32 {
    let value = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, WEAPON_REACH_SETTING)
    );
    let reach = pushed(e.mem.u32(value));
    e.call(CALC_WEAPON_REACH, &args![reach]).f32()
}

/// The view cone in radians as the exe stores it: the setting's degrees (`00403e20`) times
/// `01023128`, as its bits.
fn view_cone(e: &mut Engine) -> u32 {
    let degrees = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, VIEW_CONE_SETTING)
    );
    let degrees = x87_load32(e.mem.u32(degrees));
    x87_store32(x87_mul(degrees, double_at(e, DEGREES_TO_RADIANS)))
}

/// The view cone test of `point` (`0088c570`) with the setting's cone, pushed as `FLD`/`FSTP`
/// push it.
fn in_view_cone(e: &mut Engine, actor: u32, point: u32) -> bool {
    let cone = view_cone(e);
    typed_call!(
        FAMILY,
        0x0088_c570,
        is_point_in_view_cone(e, Ptr::new(actor), Ptr::new(point), pushed(cone))
    )
}

/// The sight origin of `LineOfSight` and `0088c240`, at `origin` (a vector, its constructor
/// `006815c0` first): the position (`0045bb80`) of the object the process's slot 0x6d4 answers when
/// the base form's slot 0x180 answers and the actor is not the player, else the actor's position
/// (`00436aa0`) raised by the eye point: the sneak height (`008854d0`, with `eye_level`) when the
/// walking test (`004997b0`) holds, else the eye level (`008be940`) with `eye_level`, else the
/// height (`008853a0`) times 0.75. The eye point is asked with or without the object. Returns the
/// object, or 0.
fn sight_origin(e: &mut Engine, actor: u32, eye_level: u8, origin: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, origin));
    let mut object = 0;
    let base = typed_call!(
        extra_data::FAMILY,
        0x0041_81e0,
        extra_data::access::save_form(e, actor)
    );
    if e.vcall(base, 0x180, &[]).u32() != 0 && actor != e.mem.u32(PLAYER) {
        object = e.vcall(process_of(e, actor), 0x6d4, &[]).u32();
    }
    let source = if object != 0 {
        typed_call!(
            draw::FAMILY,
            0x0045_bb80,
            draw::packet::world_translate(e, object)
        )
    } else {
        typed_call!(
            dispatch::FAMILY,
            0x0043_6aa0,
            dispatch::refs::position(e, Ptr::new(actor))
        )
        .addr()
    };
    for at in [0, 4, 8] {
        let word = e.mem.u32(source.wrapping_add(at));
        e.mem.set_u32(origin.wrapping_add(at), word);
    }
    // Each is stored to a float (the eye level and the height's share through a double first).
    let height = if typed_call!(
        game_update::FAMILY,
        0x0049_97b0,
        game_update::readers::is_walking(e, actor)
    ) {
        x87_store32(f64::from(typed_call!(
            FAMILY,
            0x0088_54d0,
            actor_p2_speed::sneak_height(e, Ptr::new(actor), word_as(u32::from(eye_level)))
        )))
    } else if eye_level != 0 {
        x87_store32(f64::from(typed_call!(
            FAMILY,
            0x008b_e940,
            actor_p6b::eye_level(e, Ptr::new(actor))
        )))
    } else {
        let height = typed_call!(
            FAMILY,
            0x0088_53a0,
            actor_update::height(e, Ptr::new(actor))
        );
        x87_store32(x87_mul(f64::from(height), double_at(e, EYE_SHARE)))
    };
    if object == 0 {
        let z = origin.wrapping_add(8);
        let raised = x87_store32(x87_add(x87_load32(e.mem.u32(z)), x87_m32(height)));
        e.mem.set_u32(z, raised);
    }
    object
}

/// The ray filter word at `filter`: the character controller's word into `controller_word`
/// (`00931ed0`), the filter cleared (`008c71b0`), its layer 0x25 (`004a39f0`) and the controller's
/// group (`004a3a20`, `0059ce80`). Returns the word.
fn ray_filter(e: &mut Engine, actor: u32, controller_word: u32, filter: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x0093_1ed0,
        movement::controller_word(e, Ptr::new(actor), controller_word)
    );
    typed_call!(
        dispatch::FAMILY,
        0x008c_71b0,
        dispatch::refs::store_word(e, Ptr::new(filter), 0)
    );
    e.call(FILTER_SET_LAYER, &args![filter, RAY_LAYER]);
    let group = e.call(FILTER_GROUP, &args![controller_word]).u32();
    e.call(FILTER_SET_GROUP, &args![filter, group]);
    e.mem.u32(filter)
}

// Typed from 0088b880
/// `Actor::LineOfSight` (Xbox PDB; `RET 0x14`): whether the actor sees `target`. False without a
/// target or its 3D (slot 0x1d0); the combat byte is asked (`00493bb0`); false when the target's
/// slot 0x22c holds, the actor's slot 0x360 does not and no ray is cast. The target is the
/// reference when its slot 0x100 holds. True within 2.0 (`005723b0`). Without `cast_ray`: the
/// process's slot 0x2cc (actor, reference, 0, `ignore_view_cone`), false without a process.
/// Otherwise `result_code` gets 3, the view cone (`0088c570`) is tested unless ignored, the override
/// byte (`011df678`) answers true with code 2, and without a parent cell it is false; the rays then
/// tell (`rays`). The exe also stores 1 into its own copy of `ignore_view_cone` when close by,
/// which no caller reads.
pub fn line_of_sight(
    e: &mut Engine,
    this: Ptr,
    cast_ray: bool,
    target: Ptr,
    eye_level: u8,
    result_code: Ptr,
    ignore_view_cone: u8,
) -> bool {
    let actor = this.addr();
    let target = target.addr();
    if target == 0 || e.vcall(target, 0x1d0, &[]).u32() == 0 {
        return false;
    }
    typed_call!(
        ai_queries::FAMILY,
        0x0049_3bb0,
        ai_queries::queries::byte_at_104(e, actor)
    );
    if e.vcall(target, 0x22c, &args![0u32]).u8() != 0
        && e.vcall(actor, 0x360, &[]).u8() == 0
        && !cast_ray
    {
        return false;
    }
    let reference = if e.vcall(target, 0x100, &[]).u8() != 0 {
        target
    } else {
        0
    };
    let distance = e
        .call(DISTANCE_FROM_REFERENCE, &args![actor, target, 0u32, 0u32])
        .f64();
    // `FCOMP` with 2.0, `TEST AH, 0x41`, `JP`: below or equal (not a NaN) sees it at once.
    if distance <= double_at(e, CLOSE_DISTANCE) {
        return true;
    }
    if !cast_ray {
        if process_of(e, actor) == 0 {
            return false;
        }
        let process = process_of(e, actor);
        let words = args![actor, reference, 0u32, u32::from(ignore_view_cone)];
        return e.vcall(process, 0x2cc, &words).u8() != 0;
    }
    let result_code = result_code.addr();
    if result_code != 0 {
        e.mem.set_u32(result_code, 3);
    }
    if ignore_view_cone == 0 {
        let cone = view_cone(e);
        let position = typed_call!(
            dispatch::FAMILY,
            0x0043_6aa0,
            dispatch::refs::position(e, Ptr::new(target))
        );
        if !typed_call!(
            FAMILY,
            0x0088_c570,
            is_point_in_view_cone(e, Ptr::new(actor), position, pushed(cone))
        ) {
            return false;
        }
    }
    if e.mem.u8(OVERRIDE) != 0 {
        if result_code != 0 {
            e.mem.set_u32(result_code, 2);
        }
        return true;
    }
    let cell = typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, actor)
    );
    if cell == 0 {
        return false;
    }
    // The frame of the pick data, the query, the box and the vectors; the offsets below are their
    // distances under its end.
    e.with_stack(0x2c0, |e, frame| {
        let sight = Sight {
            under: frame.addr() + 0x2b0,
            actor,
            target,
            reference,
            result_code,
            cell,
        };
        rays(e, &sight, eye_level)
    })
}

/// What `LineOfSight`'s rays work with: the end of its frame, the actor, the target and its
/// reference (or 0), where the result code goes (or 0) and the parent cell.
struct Sight {
    under: u32,
    actor: u32,
    target: u32,
    reference: u32,
    result_code: u32,
    cell: u32,
}

impl Sight {
    /// The address `distance` under the frame's end.
    fn at(&self, distance: u32) -> u32 {
        self.under - distance
    }
}

/// The height a ray aims at: the extent times the ray's share plus the base height (`FLD`, `FMUL`,
/// `FADD`), as its bits.
fn ray_height(extent: u32, share: u32, base: u32) -> u32 {
    x87_store32(x87_add(
        x87_mul(x87_load32(extent), x87_m32(share)),
        x87_m32(base),
    ))
}

/// `LineOfSight`'s rays: the sight origin ([`sight_origin`]); false unless the cell is loaded
/// (`004511e0`). The pick data and the query (ignoring the target when its slot 0xfc holds) are
/// made, the ray starts at the origin and ends at the target's position, with the filter
/// ([`ray_filter`]). The target's extent is its bounds' (slots 0x1dc, 0x1d8) z difference times
/// its scale; a reference whose base form's slot 0x180 holds gives its process's objects (slots
/// 0x6d4, 0x6d8) for the first two rays. Three rays for the player as the reference, the actor's
/// word +0x128 as the reference or the actor as the player, else one (the combat controller, slot
/// 0x428, asked between). A box of the origin and every ray's end, widened by the margin, fills
/// the pick's entries from the cell world's counted object (slots 0x60, 0x68) when it counts any.
/// Each ray bumps the counter, gets a distance scale (the numerator over the ray's length when the
/// actor's slot 0x4b4 holds, else 0) and is clear when the pick is not blocked and hits nothing or
/// the target; the first clear one stores its code and sees it. The entries are freed and the query
/// destroyed.
fn rays(e: &mut Engine, sight: &Sight, eye_level: u8) -> bool {
    let (actor, target, reference) = (sight.actor, sight.target, sight.reference);
    let start = sight.at(0x38);
    let pick = sight.at(0x100);
    let query = sight.at(0x190);
    let end = sight.at(0x19c);
    let point = sight.at(0x220);
    let box_min = sight.at(0x240);
    let box_max = sight.at(0x230);

    sight_origin(e, actor, eye_level, start);
    let tes = e.mem.u32(TES);
    if !typed_call!(
        cell_refs::FAMILY,
        0x0045_11e0,
        cell_refs::attach::is_cell_loaded(e, tes, sight.cell, 1)
    ) {
        return false;
    }
    e.call(PICK_CONSTRUCT, &args![pick]);
    let ignored = if target != 0 && e.vcall(target, 0xfc, &[]).u8() != 0 {
        target
    } else {
        0
    };
    e.call(QUERY_CONSTRUCT, &args![query, RAY_LAYER, ignored]);
    e.call(PICK_SET_QUERY, &args![pick, query]);
    let position = typed_call!(
        dispatch::FAMILY,
        0x0043_6aa0,
        dispatch::refs::position(e, Ptr::new(target))
    )
    .addr();
    for at in [0, 4, 8] {
        let word = e.mem.u32(position.wrapping_add(at));
        e.mem.set_u32(end + at, word);
    }
    e.call(PICK_SET_START, &args![pick, start]);
    let filter = ray_filter(e, actor, sight.at(0x1a0), sight.at(0x1a4));
    e.call(PICK_SET_FILTER, &args![pick, filter]);

    // The scale is kept as a double; the extent `FLD`, `FSUB`, `FMUL` and stored to a float.
    let scale = e.call(SCALE, &args![target]).f64();
    let upper = e.vcall(target, 0x1dc, &args![sight.at(0x1b0)]).u32();
    let lower = e.vcall(target, 0x1d8, &args![sight.at(0x1c4)]).u32();
    let difference = x87_sub(
        x87_load32(e.mem.u32(upper.wrapping_add(8))),
        x87_m32(e.mem.u32(lower.wrapping_add(8))),
    );
    let extent = x87_store32(x87_mul(difference, scale));
    let shares = RAY_SHARES.map(|at| x87_quiet_bits(e.mem.u32(at)));
    let mut aims = [0u32; 3];
    if reference != 0 {
        let base = typed_call!(
            extra_data::FAMILY,
            0x0041_81e0,
            extra_data::access::save_form(e, reference)
        );
        if e.vcall(base, 0x180, &[]).u32() != 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, reference));
            aims[0] = e.vcall(process, 0x6d4, &[]).u32();
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, reference));
            aims[1] = e.vcall(process, 0x6d8, &[]).u32();
        }
    }
    let base_height = x87_quiet_bits(e.mem.u32(end + 8));
    e.vcall(actor, 0x428, &[]);
    let rays = if (reference != 0 && reference == e.mem.u32(PLAYER))
        || reference == e.mem.u32(actor.wrapping_add(0x128))
        || actor == e.mem.u32(PLAYER)
    {
        3
    } else {
        1
    };

    let mut entries = 0;
    let world = typed_call!(
        game_update::FAMILY,
        0x0045_43c0,
        game_update::cell_frame::cell_havok_world(e, sight.cell)
    );
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
    e.call(VECTOR_COPY, &args![point, start]);
    e.call(BOX_START, &args![box_min, point, point]);
    for (&aim, &share) in aims.iter().zip(&shares).take(rays) {
        if aim != 0 {
            let at = typed_call!(
                draw::FAMILY,
                0x0045_bb80,
                draw::packet::world_translate(e, aim)
            );
            e.call(VECTOR_COPY, &args![point, at]);
        } else {
            e.call(VECTOR_COPY, &args![point, end]);
            // Kept as a double over the lane's call, then stored to a float.
            let height = ray_height(extent, share, base_height);
            let lane = typed_call!(
                dispatch::FAMILY,
                0x0056_0d30,
                dispatch::math::lane(e, Ptr::new(point), 2)
            );
            e.mem.set_u32(lane.addr(), height);
        }
        typed_call!(
            havok::FAMILY,
            0x0062_85e0,
            havok::area_bound::set_minimum(
                e,
                Ptr::new(box_min),
                Ptr::new(box_min),
                Ptr::new(point)
            )
        );
        typed_call!(
            havok::FAMILY,
            0x0062_8640,
            havok::area_bound::set_maximum(
                e,
                Ptr::new(box_max),
                Ptr::new(box_max),
                Ptr::new(point)
            )
        );
    }
    for (corner, lanes) in [(box_min, sight.at(0x260)), (box_max, sight.at(0x270))] {
        let margin = pushed(e.mem.u32(BOX_MARGIN));
        e.call(VECTOR_FROM_FLOAT, &args![lanes, margin]);
        typed_call!(
            havok::FAMILY,
            0x0062_7920,
            havok::area_bound::scale_by(e, Ptr::new(corner), Ptr::new(lanes))
        );
    }
    e.call(WORLD_LOCK, &args![world]);
    let counted = e.vcall(world, 0x94, &[]).u32();
    let counted = e.call(COUNTED_WORD, &args![counted]).u32();
    let count = e.vcall(counted, 0x60, &[]).i32();
    if count > 0 {
        entries = typed_call!(
            pathing::FAMILY,
            0x006e_7620,
            pathing::search::thread_heap_alloc(e, count as u32, 0)
        );
        if entries != 0 {
            let counted = e.vcall(world, 0x94, &[]).u32();
            let counted = e.call(COUNTED_WORD, &args![counted]).u32();
            e.vcall(counted, 0x68, &args![box_min, entries]);
            e.call(PICK_SET_ENTRIES, &args![pick, entries]);
        }
    }
    e.call(WORLD_LOCK, &args![world]);

    let mut seen = false;
    for (ray, (&aim, &share)) in aims.iter().zip(&shares).enumerate().take(rays) {
        if aim != 0 {
            let at = typed_call!(
                draw::FAMILY,
                0x0045_bb80,
                draw::packet::world_translate(e, aim)
            );
            e.call(PICK_SET_END, &args![pick, at]);
        } else {
            let height = ray_height(extent, share, base_height);
            e.mem.set_u32(end + 8, height);
            e.call(PICK_SET_END, &args![pick, end]);
        }
        let counter = e.mem.u32(RAY_COUNTER).wrapping_add(1);
        e.mem.set_u32(RAY_COUNTER, counter);
        let radius = if e.vcall(actor, 0x4b4, &[]).u8() != 0 {
            let delta = typed_call!(
                pathing::FAMILY,
                0x0043_9ef0,
                pathing::point::subtract(
                    e,
                    Ptr::new(end),
                    Ptr::new(sight.at(0x28c)),
                    Ptr::new(start)
                )
            );
            let length = typed_call!(
                pathing::FAMILY,
                0x0045_7990,
                pathing::point::length(e, delta)
            );
            let numerator = x87_load32(e.mem.u32(SCALE_NUMERATOR));
            pushed(x87_store32(x87_div(numerator, x87_m32(length.to_bits()))))
        } else {
            0.0
        };
        typed_call!(
            pathing::FAMILY,
            0x006d_3b00,
            pathing::pathfind_request_fields::set_target_radius(e, Ptr::new(query), radius)
        );
        let tes = e.mem.u32(TES);
        let hit = e.call(TES_PICK, &args![tes, pick]).u32();
        let hit_reference = if hit != 0 {
            typed_call!(
                scene::FAMILY,
                0x0056_f930,
                scene::helpers::reference_for_3d(e, hit)
            )
        } else {
            0
        };
        if e.call(PICK_BLOCKED, &args![pick]).u8() == 0 && (hit == 0 || hit_reference == target) {
            seen = true;
            if sight.result_code != 0 {
                e.mem.set_u32(sight.result_code, RAY_RESULTS[ray]);
            }
            break;
        }
    }
    if entries != 0 {
        e.call(FREE_ENTRIES, &args![entries]);
    }
    e.call(QUERY_DESTRUCT, &args![query]);
    seen
}

// Typed from 0088c240
/// Whether the actor sees the point `point` (`RET 0xc`; the map has no name for it): the view cone
/// first (`0088c570`, unless `ignore_view_cone`); false without a parent cell or with the cell not
/// loaded (`004511e0`, after the sight origin, `sight_origin`). One ray from the origin to the
/// point, its query ignoring the actor, with the filter (`ray_filter`): seen when it hits
/// nothing, or when the hit point (`005dbe60`) is less than 5 from the point (squared length below
/// 25, not a NaN). The query is destroyed after the ray.
pub fn point_in_sight(
    e: &mut Engine,
    this: Ptr,
    point: Ptr,
    eye_level: u8,
    ignore_view_cone: bool,
) -> bool {
    let actor = this.addr();
    let point = point.addr();
    if !ignore_view_cone && !in_view_cone(e, actor, point) {
        return false;
    }
    let cell = typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, actor)
    );
    if cell == 0 {
        return false;
    }
    e.with_stack(0x1c0, |e, frame| {
        let under = |distance: u32| frame.addr() + 0x1b0 - distance;
        let (start, pick, query) = (under(0x2c), under(0x100), under(0x180));
        sight_origin(e, actor, eye_level, start);
        let tes = e.mem.u32(TES);
        if !typed_call!(
            cell_refs::FAMILY,
            0x0045_11e0,
            cell_refs::attach::is_cell_loaded(e, tes, cell, 1)
        ) {
            return false;
        }
        e.call(PICK_CONSTRUCT, &args![pick]);
        e.call(QUERY_CONSTRUCT, &args![query, RAY_LAYER, actor]);
        e.call(PICK_SET_QUERY, &args![pick, query]);
        e.call(PICK_SET_START, &args![pick, start]);
        e.call(PICK_SET_END, &args![pick, point]);
        let filter = ray_filter(e, actor, under(0x184), under(0x188));
        e.call(PICK_SET_FILTER, &args![pick, filter]);
        let tes = e.mem.u32(TES);
        let seen = if e.call(TES_PICK, &args![tes, pick]).u32() == 0 {
            true
        } else {
            let (hit_point, difference) = (under(0x19c), under(0x1a8));
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, hit_point));
            e.call(PICK_HIT_POINT, &args![pick, hit_point]);
            typed_call!(
                pathing::FAMILY,
                0x0043_9ef0,
                pathing::point::subtract(
                    e,
                    Ptr::new(hit_point),
                    Ptr::new(difference),
                    Ptr::new(point)
                )
            );
            let squared = typed_call!(
                pathing::FAMILY,
                0x004a_7290,
                pathing::point::length_squared(e, Ptr::new(difference))
            );
            // `FCOMP` with 25.0, `TEST AH, 5`, `JP`: below it (not a NaN) is seen.
            f64::from(squared) < double_at(e, NEAR_SQUARED)
        };
        e.call(QUERY_DESTRUCT, &args![query]);
        seen
    })
}

// Typed from 0088c570
/// `Actor::IsPointInViewCone` (Xbox PDB; `RET 8`): the direction from the actor's position to
/// `point` (`00439ef0`), its angle (`004b13c0`) and its difference (`004b15e0`) from the heading
/// (slot 0x2bc with 0), each stored to a float; true when half of `cone` is above the difference's
/// magnitude (`00408840`), not a NaN.
pub fn is_point_in_view_cone(e: &mut Engine, this: Ptr, point: Ptr, cone: f32) -> bool {
    let actor = this.addr();
    let position = typed_call!(
        dispatch::FAMILY,
        0x0043_6aa0,
        dispatch::refs::position(e, this)
    );
    e.with_stack(0x20, |e, scratch| {
        let direction = scratch.addr();
        typed_call!(
            pathing::FAMILY,
            0x0043_9ef0,
            pathing::point::subtract(e, point.cast(), Ptr::new(direction), position.cast())
        );
        let angle = x87_store32(e.call(Z_ANGLE, &args![direction]).f64());
        let heading = x87_store32(e.vcall(actor, 0x2bc, &args![0u32]).f64());
        let words = args![heading, x87_quiet_bits(angle), direction + 0x10];
        let difference = x87_store32(e.call(ANGLE_DIFFERENCE, &words).f64());
        let magnitude = typed_call!(
            pathing::FAMILY,
            0x0040_8840,
            pathing::point::abs(e, pushed(difference))
        );
        // `FMUL` by 0.5, `FCOMPP`, `TEST AH, 0x41`, `JNE`: true only for a half cone above it.
        x87_mul(x87_load32(cone.to_bits()), double_at(e, HALF_DOUBLE)) > f64::from(magnitude)
    })
}

// Typed from 0088c600
/// `Actor::Has360LineOfSight` (Xbox PDB; `RET 4`): the byte +0x1c of the entry the process's slot
/// 0x504 answers for (`argument`, 0); 0 without a process or an entry.
pub fn has_360_line_of_sight(e: &mut Engine, this: Ptr, argument: u32) -> u8 {
    let actor = this.addr();
    if process_of(e, actor) == 0 {
        return 0;
    }
    let entry = e
        .vcall(process_of(e, actor), 0x504, &args![argument, 0u32])
        .u32();
    if entry == 0 {
        return 0;
    }
    e.mem.u8(entry.wrapping_add(0x1c))
}
