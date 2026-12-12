//! `PlayerCharacter::UpdateAutoAimActor` (`00964260`): the actor the player auto aims at, the
//! crosshair's pick and the point the bullets aim for, on every frame of play (called by the
//! player's update, [`super::player`]). See the family's documentation ([`super`]) for the rules.
//!
//! **Native.** The vector and matrix maths (the pathing and dispatch families' point and matrix
//! functions), the array item and the leaf reads are typed calls or read in place; a setting's
//! value (`00403e20`), the world root and its camera (`0045c670`, `006629f0`: the word +0xac), the
//! platform swap's word (`004b7210`), a weapon's melee test (`006450c0`) and a node's word +0x18
//! (`009611e0`) are read in place; the platform swap test (`004b71d0`) is this family's typed call.
//! What stays by address: the AI family's area (the perceived-actors search `00967090`, the
//! current process type `00931850`, the line of sight `0088b880`, the looking angle `00931d70`,
//! the layer `00931ed0`, the current weapon `008a1710`, the body part index `008b3ef0`, the image
//! space updates `009650a0` and `00965270`), the actors' virtual slots, the screen bounds, the
//! pick and its filter, the camera's rays and the ray cast, the camera matrix, the body part
//! lookups. The emulated frame keeps the exe's layout for the locals the callees get by address.
//!
//! **JIP LN NVSE.** Its `SetPCTarget` seam after the candidates' loop (`0x964675`) is asked at the
//! same point, while the hook has users, as the translation does.
//!
//! **Floats.** Main only. The aim box's half size (a setting times the double 0.005, the low corner
//! negated first) goes through the x87 helpers at the running thread's precision, as it can fall
//! below the float's normal range; the gap plus the double 128 is a sum of two floats rounded once
//! from `f64` (the x87's result). The floats the exe only copies (the epsilon handed to the screen
//! bounds, the radius, the range into a local) are copied as they are, as the translation does.

use super::{readers, FAMILY};
use crate::forms;
use crate::{ai, dispatch, draw, pathing};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_load32, x87_mul, x87_store32};
use engine_core::{args, typed_call, Engine};

/// The platform swap's word (`004b7210`) and the world root (`0045c670`).
const PLATFORM_SWAP_WORD: u32 = 0x011d_8a80;
const WORLD_ROOT: u32 = 0x011d_eb7c;

/// A product or sum the exe stores as a float, rounded once.
#[allow(clippy::cast_possible_truncation)]
fn narrow(value: f64) -> f32 {
    value as f32
}

/// A weapon's melee test (`006450c0`, in place): its type (+0xf4, signed) 0 to 2.
fn is_melee(e: &Engine, weapon: u32) -> bool {
    (0..=2).contains(&(e.mem.u8(weapon.wrapping_add(0xf4)) as i8))
}

const PLAYER: u32 = 0x011d_ea3c;
const TARGET_ACTOR: u32 = 0xd44;
const AUTO_AIM_ACTOR: u32 = 0xd2c;
const TARGET_3D: u32 = 0xd3c;
const AIM_POINT: u32 = 0xd30;
const TARGET_DISTANT: u32 = 0xd40;

const FRAME: u32 = 0x440;
const FRAME_EBP: u32 = 0x400;

const RANGE: u32 = 0x011c_ed64;
const BOX_HALF: u32 = 0x011c_efa4;
const BOX_SCALE: u32 = 0x0102_3b88;
const EPSILON: u32 = 0x0107_18c0;
const MINUS_ONE: u32 = 0x0101_a6b0;
const ONE: u32 = 0x0101_2070;
const DISTANCE_PAD: u32 = 0x0102_e430;
const AIMED_BODY_PART: u32 = 0x011a_59f0;
const INTERFACE_MODE: u32 = 0x011f_2250;
const MODE_ACTOR: u32 = 0x011f_21cc;
const VIEW_RAY_FLAG: u32 = 0x011e_07b8;
const PROCESS_LISTS: u32 = 0x011e_0e80;
const TES: u32 = 0x011d_ea10;

const IS_ACTOR_PERCEIVED: u32 = 0x0096_7090;
const LISTS: u32 = 0x0071_7e50;
const COUNT: u32 = 0x005b_e5c0;
const PROCESS_TYPE: u32 = 0x0093_1850;
const BOUND_TO_SCREEN: u32 = 0x00a7_05f0;
const SET_FLOAT_C: u32 = 0x0063_f790;
const LINE_OF_SIGHT: u32 = 0x0088_b880;
const PICK_DATA_NEW: u32 = 0x004a_3c20;
const FILTER_NEW: u32 = 0x0062_a190;
const FILTER_ADD: u32 = 0x0059_ceb0;
const FILTER_FREE: u32 = 0x0059_cee0;
const LIFT: u32 = 0x0070_c3b0;
const Z_ROTATION: u32 = 0x004a_0c90;
const LOOKING: u32 = 0x0093_1d70;
const X_ROTATION: u32 = 0x0052_4ac0;
const MATRIX_ROW: u32 = 0x005d_f560;
const MATRIX_SET_COLUMN: u32 = 0x005d_f510;
const CAMERA_POSITION: u32 = 0x005d_f5b0;
const PICK_FROM: u32 = 0x004a_3da0;
const PICK_TO: u32 = 0x004a_3eb0;
const LAYER_OF: u32 = 0x0093_1ed0;
const LAYER_SET: u32 = 0x004a_39f0;
const LAYER_FILTER: u32 = 0x004a_3a20;
const LAYER_APPLY: u32 = 0x0059_ce80;
const PICK_LAYER: u32 = 0x004a_3f70;
const PICK_COUNT: u32 = 0x0088_8960;
const SET_PICK_COUNT: u32 = 0x00c6_6230;
const PICK: u32 = 0x0045_8420;
const REFERENCE_FOR_3D: u32 = 0x0056_f930;
const ASSIGN: u32 = 0x0066_b0d0;
const SCREEN_Y: u32 = 0x0079_2760;
const WINDOW_RAY: u32 = 0x00a7_1080;
const CAST_RAY: u32 = 0x008c_fbc0;
const BODY_PART_INDEX: u32 = 0x008b_3ef0;
const SET_AIMED_PART: u32 = 0x007f_3b40;
const BASE_FORM: u32 = 0x0041_81e0;
const BODY_PART: u32 = 0x005e_50f0;
const BODY_PART_BYTE: u32 = 0x005e_5190;
const CURRENT_WEAPON: u32 = 0x008a_1710;
const IRONSIGHTS: u32 = 0x0096_50a0;
const VATS_IMAGE_SPACE: u32 = 0x0096_5270;
const JIP_SET_PC_TARGET: u32 = 0x0096_4675;

#[derive(Clone, Copy)]
struct Frame {
    ebp: u32,
}

impl Frame {
    fn at(self, offset: u32) -> u32 {
        self.ebp.wrapping_add(offset)
    }
}

/// A float setting's value (`00403e20`: its address +4, read in place).
fn setting(e: &Engine, at: u32) -> f32 {
    e.mem.f32(at.wrapping_add(4))
}

fn copy_words(e: &mut Engine, from: u32, to: u32, words: u32) {
    for k in 0..words {
        let w = e.mem.u32(from.wrapping_add(4 * k));
        e.mem.set_u32(to.wrapping_add(4 * k), w);
    }
}

/// `NiPoint3::operator-` (`00439ef0`): `out = a - b`; `out`.
fn subtract(e: &mut Engine, a: u32, out: u32, b: u32) -> u32 {
    typed_call!(
        pathing::FAMILY,
        0x0043_9ef0,
        pathing::point::subtract(e, Ptr::new(a), Ptr::new(out), Ptr::new(b))
    )
    .addr()
}

/// `NiPoint3::operator+` (`00439e90`): `out = a + b`; `out`.
fn add(e: &mut Engine, a: u32, out: u32, b: u32) -> u32 {
    typed_call!(
        pathing::FAMILY,
        0x0043_9e90,
        pathing::point::add(e, Ptr::new(a), Ptr::new(out), Ptr::new(b))
    )
    .addr()
}

/// `NiPoint3::Length` (`00457990`).
fn length(e: &mut Engine, at: u32) -> f32 {
    typed_call!(
        pathing::FAMILY,
        0x0045_7990,
        pathing::point::length(e, Ptr::new(at))
    )
}

/// The matrix times a vector (`004b4500`): `out`.
fn rotate(e: &mut Engine, matrix: u32, out: u32, vector: u32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x004b_4500,
        dispatch::math::rotate(e, Ptr::new(matrix), Ptr::new(out), Ptr::new(vector))
    )
    .addr()
}

/// A node's world translation (`0045bb80`, `+0x8c`).
fn world_translate(e: &mut Engine, object: u32) -> u32 {
    typed_call!(
        draw::FAMILY,
        0x0045_bb80,
        draw::packet::world_translate(e, object)
    )
}

/// `PlayerCharacter::IsActorPerceived` (`00967090`, the AI family's area: by address): the entry of
/// `actor` in the player's perceived list, or 0.
fn perceived(e: &mut Engine, player: u32, actor: u32) -> u32 {
    e.call(IS_ACTOR_PERCEIVED, &args![player, actor]).u32()
}

/// One actor of the scan: a living, not sneaking, high-process actor with 3D the player perceives,
/// closer than `range`, whose screen bounds meet the aim box and which is in the player's line of
/// sight becomes the target actor; a hostile one also the best actor (and the range its distance).
#[allow(clippy::too_many_arguments)]
fn candidate(
    e: &mut Engine,
    f: Frame,
    this: u32,
    camera: u32,
    actor: u32,
    best: &mut u32,
    range: &mut f32,
) {
    let player = e.mem.u32(PLAYER);
    if actor == 0
        || e.vcall(actor, 0x100, &args![]).u8() == 0
        || e.vcall(actor, 0x22c, &args![0u32]).u8() != 0
        || e.call(PROCESS_TYPE, &args![actor]).u32() != 0
        || e.vcall(actor, 0x1d0, &args![]).u32() == 0
        || perceived(e, player, actor) == 0
    {
        return;
    }
    let own = e.vcall(this, 0x1f4, &args![]).u32();
    let at = e.vcall(actor, 0x1f4, &args![]).u32();
    subtract(e, at, f.at(0xffff_ffb4), own);
    let distance = length(e, f.at(0xffff_ffb4));
    let entry = perceived(e, player, actor);
    let hostile = e.mem.u8(entry.wrapping_add(4));
    if (*range).partial_cmp(&distance) != Some(std::cmp::Ordering::Greater) {
        return;
    }
    let actor_node = e.vcall(actor, 0x1d0, &args![]).u32();
    let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, actor_node));
    copy_words(e, bound, f.at(0xffff_ff6c), 4);
    let epsilon = e.mem.f32(EPSILON);
    e.call(
        BOUND_TO_SCREEN,
        &args![
            camera,
            f.at(0xffff_ff6c),
            f.at(0xffff_ff88),
            f.at(0xffff_ff7c),
            epsilon
        ],
    );
    let radius_at = e.vcall(actor, 0x1dc, &args![f.at(0xffff_ff60)]).u32();
    let radius = e.mem.f32(radius_at);
    e.call(SET_FLOAT_C, &args![f.at(0xffff_ff6c), radius]);
    let epsilon = e.mem.f32(EPSILON);
    e.call(
        BOUND_TO_SCREEN,
        &args![
            camera,
            f.at(0xffff_ff6c),
            f.at(0xffff_ffa0),
            f.at(0xffff_ff94),
            epsilon
        ],
    );
    let low = e.mem.f32(f.at(0xffff_ffcc));
    let high = e.mem.f32(f.at(0xffff_ffd0));
    let minus_one = e.mem.f64(MINUS_ONE);
    let one = e.mem.f64(ONE);
    let first = e.mem.f32(f.at(0xffff_ffa0));
    let second = e.mem.f32(f.at(0xffff_ff94));
    let third = e.mem.f32(f.at(0xffff_ff8c));
    let fourth = e.mem.f32(f.at(0xffff_ff80));
    let hidden = (f64::from(first) == minus_one && f64::from(second) == one)
        || (low > first && low > second)
        || (high < first && high < second)
        || (f64::from(third) == minus_one && f64::from(fourth) == one)
        || (low > third && low > fourth)
        || (high < third && high < fourth);
    if hidden {
        return;
    }
    if e.call(LINE_OF_SIGHT, &args![player, 0u32, actor, 1u32, 0u32, 0u32])
        .u8()
        == 0
    {
        return;
    }
    e.mem.set_u32(this.wrapping_add(TARGET_ACTOR), actor);
    if hostile != 0 {
        *best = actor;
        *range = distance;
    }
}

fn float_to_int(e: &mut Engine, value: f32) -> u32 {
    let low = typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, f64::from(value))
    );
    crate::crt::low_word(low)
}

/// The camera's ray through the screen object's point (+0x38, +0x40, truncated).
fn window_ray(e: &mut Engine, origin: u32, direction: u32) {
    let screen = e.mem.u32(PLATFORM_SWAP_WORD);
    let y = e.call(SCREEN_Y, &args![screen]).f32();
    let y = float_to_int(e, y);
    let screen = e.mem.u32(PLATFORM_SWAP_WORD);
    let x = typed_call!(
        ai::FAMILY,
        0x009a_9350,
        ai::combat_utilities::sectors::float_at_38(e, Ptr::new(screen))
    );
    let x = float_to_int(e, x);
    let holder = e.mem.u32(WORLD_ROOT);
    let camera = e.mem.u32(holder.wrapping_add(0xac));
    e.call(WINDOW_RAY, &args![camera, x, y, origin, direction, 0u32]);
}

/// `008cfbc0(node, origin xyz, end xyz, &distance, 0)`.
fn cast(e: &mut Engine, at: u32, origin: u32, end: u32, distance: u32) -> u32 {
    let o = [
        e.mem.u32(origin),
        e.mem.u32(origin.wrapping_add(4)),
        e.mem.u32(origin.wrapping_add(8)),
    ];
    let d = [
        e.mem.u32(end),
        e.mem.u32(end.wrapping_add(4)),
        e.mem.u32(end.wrapping_add(8)),
    ];
    e.call(
        CAST_RAY,
        &args![at, o[0], o[1], o[2], d[0], d[1], d[2], distance, 0u32],
    )
    .u32()
}

/// V.A.T.S.'s mode (`0044ddc0` on `011f2250`: its word +8, in place).
fn interface_mode(e: &Engine) -> u32 {
    e.mem.u32(INTERFACE_MODE.wrapping_add(8))
}

// Typed from 00964260
/// `PlayerCharacter::UpdateAutoAimActor` (Xbox PDB; `thiscall`).
pub fn update_auto_aim_actor(e: &mut Engine, this: u32) {
    e.with_stack(FRAME + 0x10, |e, raw| {
        let f = Frame {
            ebp: (raw.addr() + FRAME_EBP + 0xf) & !0xf,
        };
        in_frame(e, f, this);
    });
}

#[allow(clippy::too_many_lines)]
fn in_frame(e: &mut Engine, f: Frame, this: u32) {
    if e.vcall(this, 0x1d0, &args![]).u32() == 0 {
        return;
    }
    let mut best = 0u32;
    let mut range = setting(e, RANGE);
    let holder = e.mem.u32(WORLD_ROOT);
    let camera = e.mem.u32(holder.wrapping_add(0xac));
    // `FLD` the setting (`FCHS` for the low corner), `FMUL` the double: at the thread's precision.
    let half_bits = setting(e, BOX_HALF).to_bits();
    let half = f32::from_bits(x87_store32(x87_mul(
        x87_load32(half_bits),
        e.mem.f64(BOX_SCALE),
    )));
    let half_bits = setting(e, BOX_HALF).to_bits();
    let negative = f32::from_bits(x87_store32(x87_mul(
        -x87_load32(half_bits),
        e.mem.f64(BOX_SCALE),
    )));
    typed_call!(
        dispatch::FAMILY,
        0x0045_2dc0,
        dispatch::math::point2_new(e, Ptr::new(f.at(0xffff_ffcc)), negative, half)
    );
    e.mem.set_u32(this.wrapping_add(TARGET_ACTOR), 0);
    let mut index = 0u32;
    loop {
        let lists = e.call(LISTS, &args![PROCESS_LISTS]).u32();
        if index >= e.call(COUNT, &args![lists, 0u32]).u32() {
            break;
        }
        let lists = e.call(LISTS, &args![PROCESS_LISTS]).u32();
        let actor = typed_call!(
            dispatch::FAMILY,
            0x0096_8670,
            dispatch::refs::array_item(e, Ptr::new(lists), index)
        );
        candidate(e, f, this, camera, actor, &mut best, &mut range);
        index += 1;
    }
    // JIP LN's SetPCTarget seam (`0x964675`), while the hook has users; its answer not read.
    if e.hook_users(engine_core::extend::Hook::SetPCTarget) != 0 {
        e.site(JIP_SET_PC_TARGET, &[this]);
    }
    e.call(PICK_DATA_NEW, &args![f.at(0xffff_fea0)]);
    e.call(FILTER_NEW, &args![f.at(0xffff_fe20), 0x25u32, best]);
    if best != 0 {
        e.call(FILTER_ADD, &args![f.at(0xffff_fea0), f.at(0xffff_fe20)]);
    }
    let position = e.vcall(this, 0x1f4, &args![]).u32();
    copy_words(e, position, f.at(0xffff_fe14), 3);
    let reach = setting(e, RANGE);
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, f.at(0xffff_fe08), 0.0f32, reach, 0.0f32)
    );
    let origin = f.at(0xffff_fe14);
    let direction = f.at(0xffff_fe08);
    if interface_mode(e) == 4 || e.mem.u8(VIEW_RAY_FLAG) != 0 {
        let lift = e.call(LIFT, &args![this]).f32();
        let z = e.mem.f32(origin.wrapping_add(8));
        e.mem.set_f32(origin.wrapping_add(8), lift + z);
        let heading = e.vcall(this, 0x2bc, &args![0u32]).f32();
        e.call(Z_ROTATION, &args![f.at(0xffff_fde4), heading]);
        let looking = e.call(LOOKING, &args![this]).f32();
        e.call(X_ROTATION, &args![f.at(0xffff_fdc0), looking]);
        let product = typed_call!(
            dispatch::FAMILY,
            0x0043_f8d0,
            dispatch::math::multiply(
                e,
                Ptr::new(f.at(0xffff_fde4)),
                Ptr::new(f.at(0xffff_fd9c)),
                Ptr::new(f.at(0xffff_fdc0))
            )
        )
        .addr();
        copy_words(e, product, f.at(0xffff_fde4), 9);
        let rotated = rotate(e, f.at(0xffff_fde4), f.at(0xffff_fd84), direction);
        let sum = add(e, rotated, f.at(0xffff_fd90), origin);
        copy_words(e, sum, direction, 3);
    } else {
        let matrix = typed_call!(
            forms::FAMILY,
            0x0046_1130,
            forms::unplaced_members::member_68(e, camera)
        );
        copy_words(e, matrix, f.at(0xffff_fd60), 9);
        for axis in 0..3u32 {
            e.call(
                MATRIX_ROW,
                &args![
                    f.at(0xffff_fd60),
                    axis,
                    f.at(0xffff_fd34),
                    f.at(0xffff_fd38),
                    f.at(0xffff_fd30)
                ],
            );
            e.call(
                MATRIX_SET_COLUMN,
                &args![f.at(0xffff_fd3c), axis, f.at(0xffff_fd30)],
            );
        }
        let at = e.call(CAMERA_POSITION, &args![this]).u32();
        copy_words(e, at, origin, 3);
        let rotated = rotate(e, f.at(0xffff_fd3c), f.at(0xffff_fd18), direction);
        let sum = add(e, rotated, f.at(0xffff_fd24), origin);
        copy_words(e, sum, direction, 3);
    }
    e.call(PICK_FROM, &args![f.at(0xffff_fea0), origin]);
    e.call(PICK_TO, &args![f.at(0xffff_fea0), direction]);
    e.call(LAYER_OF, &args![this, f.at(0xffff_fd14)]);
    typed_call!(
        dispatch::FAMILY,
        0x008c_71b0,
        dispatch::refs::store_word(e, Ptr::new(f.at(0xffff_fd10)), 0)
    );
    e.call(LAYER_SET, &args![f.at(0xffff_fd10), 0x25u32]);
    let filter = e.call(LAYER_FILTER, &args![f.at(0xffff_fd14)]).u32();
    e.call(LAYER_APPLY, &args![f.at(0xffff_fd10), filter]);
    let word = e.mem.u32(f.at(0xffff_fd10));
    e.call(PICK_LAYER, &args![f.at(0xffff_fea0), word]);
    let previous = e.call(PICK_COUNT, &args![]).u8();
    e.call(SET_PICK_COUNT, &args![1u32]);
    let tes = e.mem.u32(TES);
    let picked = e.call(PICK, &args![tes, f.at(0xffff_fea0)]).u32();
    e.call(SET_PICK_COUNT, &args![u32::from(previous)]);
    let picked_reference = if picked != 0 {
        e.call(REFERENCE_FOR_3D, &args![picked]).u32()
    } else {
        0
    };
    e.call(ASSIGN, &args![this.wrapping_add(TARGET_3D), picked]);
    let ray_length = e.mem.f32(f.at(0xffff_fee0));
    let difference = subtract(e, direction, f.at(0xffff_fce8), origin);
    let scaled = typed_call!(
        dispatch::FAMILY,
        0x0045_bb20,
        dispatch::math::times(
            e,
            Ptr::new(difference),
            Ptr::new(f.at(0xffff_fcf4)),
            ray_length
        )
    )
    .addr();
    let aim = add(e, origin, f.at(0xffff_fcdc), scaled);
    copy_words(e, aim, this.wrapping_add(AIM_POINT), 3);
    let process = e.mem.u32(this.wrapping_add(0x68));
    let weapon = e.vcall(process, 0x148, &args![]).u32();
    let weapon_form = if weapon != 0 {
        e.mem.u32(weapon.wrapping_add(8))
    } else {
        0
    };
    if interface_mode(e) != 2 && picked_reference != 0 && picked_reference == best {
        let best_node = e.vcall(best, 0x1d0, &args![]).u32();
        let reach = setting(e, RANGE);
        e.mem.set_f32(f.at(0xffff_fcc4), reach);
        window_ray(e, f.at(0xffff_fcb8), f.at(0xffff_fcac));
        let hit = cast(
            e,
            best_node,
            f.at(0xffff_fcb8),
            f.at(0xffff_fcac),
            f.at(0xffff_fcc4),
        );
        if hit != 0 {
            let reference = e.call(REFERENCE_FOR_3D, &args![hit]).u32();
            if reference != 0 && e.vcall(reference, 0x100, &args![]).u8() != 0 {
                e.mem.set_u32(this.wrapping_add(TARGET_ACTOR), reference);
            }
        }
    } else if interface_mode(e) == 2
        && e.mem.u32(MODE_ACTOR) != 0
        && weapon_form != 0
        && !is_melee(e, weapon_form)
        && !typed_call!(FAMILY, 0x004b_71d0, readers::platform_swap(e))
    {
        let target = e.mem.u32(MODE_ACTOR);
        let target_node = e.vcall(target, 0x1d0, &args![]).u32();
        let player = e.mem.u32(PLAYER);
        let own_node = e.vcall(player, 0x1d0, &args![]).u32();
        let own = world_translate(e, own_node);
        let other_node = e.vcall(target, 0x1d0, &args![]).u32();
        let other = world_translate(e, other_node);
        let between = subtract(e, other, f.at(0xffff_fc94), own);
        let gap = length(e, between);
        e.mem.set_f32(
            f.at(0xffff_fc90),
            narrow(f64::from(gap) + e.mem.f64(DISTANCE_PAD)),
        );
        window_ray(e, f.at(0xffff_fc84), f.at(0xffff_fc78));
        let hit = cast(
            e,
            target_node,
            f.at(0xffff_fc84),
            f.at(0xffff_fc78),
            f.at(0xffff_fc90),
        );
        if hit != 0 {
            let reference = e.call(REFERENCE_FOR_3D, &args![hit]).u32();
            e.mem.set_u32(AIMED_BODY_PART, u32::MAX);
            if e.vcall(reference, 0x100, &args![]).u8() != 0 {
                let part = if e.vcall(hit, 0xc, &args![]).u32() != 0 {
                    e.vcall(hit, 0xc, &args![]).u32()
                } else {
                    e.mem.u32(hit.wrapping_add(0x18))
                };
                let piece = e.call(BODY_PART_INDEX, &args![reference, part]).u32();
                e.call(SET_AIMED_PART, &args![piece]);
                let base = e.call(BASE_FORM, &args![reference]).u32();
                let parts = e.vcall(base, 0x180, &args![]).u32();
                if parts != 0 {
                    let found = e.call(BODY_PART, &args![parts, piece]).u32();
                    if found != 0 {
                        let byte = e.call(BODY_PART_BYTE, &args![found]).u8();
                        e.mem.set_u32(AIMED_BODY_PART, i32::from(byte as i8) as u32);
                    }
                }
            }
        }
    }
    if picked_reference != 0
        && picked_reference == best
        && e.call(CURRENT_WEAPON, &args![this]).u32() != 0
    {
        let weapon = e.call(CURRENT_WEAPON, &args![this]).u32();
        if !is_melee(e, weapon) {
            best = 0;
        }
    }
    e.mem.set_u32(this.wrapping_add(AUTO_AIM_ACTOR), best);
    let aimed = f.at(0xffff_fc50);
    if picked_reference != 0 {
        let at = e.vcall(picked_reference, 0x1f4, &args![]).u32();
        let difference = subtract(e, at, f.at(0xffff_fc44), origin);
        copy_words(e, difference, aimed, 3);
    }
    let distance = length(e, aimed);
    let distant = if picked_reference != 0 {
        let screen = e.mem.u32(PLATFORM_SWAP_WORD);
        let limit = e.mem.i32(screen.wrapping_add(0x18));
        f64::from(distance) > f64::from(limit)
    } else {
        false
    };
    e.mem
        .set_u8(this.wrapping_add(TARGET_DISTANT), u8::from(distant));
    e.call(IRONSIGHTS, &args![this]);
    e.call(VATS_IMAGE_SPACE, &args![this]);
    e.call(FILTER_FREE, &args![f.at(0xffff_fe20)]);
}
