//! What touches a tree's leaves: several times a second `UpdateBSTreeNode` asks the leaves' phantom for
//! the characters and bodies in it. A character feels a contact, a body may be thrown about, and both
//! rustle.

use super::tree_collision::construct_vector;
use super::tree_model::{pointer, release_pointer};
use super::tree_node::{model_pointer, BSTreeNode};
use super::trees::{self, SLOT_LEAF_NODE};
use super::FAMILY;
use crate::havok::maths::{load, store};
use crate::{
    ai, animation, collision, dispatch, extra_data, havok, pathing, slot_target, speedtree,
};
use engine_core::ptr::Ptr;
use engine_core::sse::mulps;
use engine_core::typed::leaf;
use engine_core::x87::{
    rsqrt_estimate, x87_add, x87_div, x87_load32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// `strstr` (`cdecl`).
const STRSTR: u32 = 0x00ec_7750;
/// `hkpAllCdBodyPairCollector`'s constructor and destructor, what fills it from a phantom, and an
/// element of its hits.
const COLLECTOR_CONSTRUCT: u32 = 0x0062_d350;
const COLLECTOR_DESTRUCT: u32 = 0x0062_d4b0;
const COLLECT_PENETRATIONS: u32 = 0x0062_3150;
const HIT: u32 = 0x0062_e150;
/// A collidable's phantom and its rigid body (both `cdecl`, null when it is the other).
const COLLIDABLE_PHANTOM: u32 = 0x004b_5950;
const COLLIDABLE_BODY: u32 = 0x004b_59f0;
/// `bhkCharacterController::FindBSReference` (`cdecl(property, object)`).
const FIND_REFERENCE: u32 = 0x00c6_dec0;
/// `hkpRootCdPoint`'s constructor and the collision sound record's.
const CONTACT_CONSTRUCT: u32 = 0x0062_1c40;
const SOUND_CONSTRUCT: u32 = 0x0062_40d0;
/// `ImpactMixer::PlayCollisionSound` (`cdecl(record)`).
const PLAY_COLLISION_SOUND: u32 = 0x0083_7550;
/// Random numbers (`cdecl`): a float in [0, 1), a float in [-1, 1), and an integer between two bounds.
const RANDOM_FRACTION: u32 = 0x005c_5420;
const RANDOM_SIGNED: u32 = 0x004d_fea0;
const RANDOM_INTEGER: u32 = 0x0094_4460;
/// `hkVector4`'s dot product of three lanes (`thiscall(this, out, other)`), squared length and length
/// (`thiscall(this, out)`), and its copy. Each answers `out` but the copy.
const VECTOR_DOT: u32 = 0x0062_b0a0;
const VECTOR_LENGTH_SQUARED: u32 = 0x0063_0100;
const VECTOR_LENGTH: u32 = 0x0063_0b40;
const VECTOR_COPY: u32 = 0x004a_3f10;
/// `hkSimdReal`'s constructor from a float, its float, and its value in all four lanes
/// (`thiscall(this, out)`; answers `out`).
const SIMD_REAL_CONSTRUCT: u32 = 0x005d_bf20;
const SIMD_REAL_FLOAT: u32 = 0x0045_86d0;
const SPLAT: u32 = 0x0056_1240;
/// A vector and a length in the game's units (`cdecl(out, vector)`, which answers `out`, and
/// `cdecl(length)`).
const GAME_POINT: u32 = 0x0045_8620;
const GAME_LENGTH: u32 = 0x0045_87d0;
/// An `hkpShape`'s wrapper (`cdecl`), and that wrapper's material.
const SHAPE_WRAPPER: u32 = 0x004a_3a40;
const SHAPE_MATERIAL: u32 = 0x0062_05a0;
/// An `hkpRigidBody`'s transform, and its `bhkRigidBody` (`cdecl`).
const BODY_TRANSFORM: u32 = 0x004b_4f00;
const BODY_WRAPPER: u32 = 0x004b_5a80;
/// A collision object's world object.
const COLLISION_WORLD_OBJECT: u32 = 0x006f_a820;
/// What the exe calls before and after it reads a `bhkCharacterProxy`'s Havok object (a jump to the
/// wrapper's slot +0x94), and `hkpCharacterProxy`'s velocity.
const PROXY_MARK_READ: u32 = 0x00c8_9720;
const PROXY_VELOCITY: u32 = 0x00ca_c950;

/// `bhkSimpleShapePhantom`'s `NiRTTI`.
const PHANTOM_RTTI: u32 = 0x0126_8230;
/// `"~CF"`, which in a SpeedTree's user data stands before the digit of its own collision frequency.
const TEXT_FREQUENCY: u32 = 0x0106_6a7c;
/// The values of the settings `iCollFreq`, `fUpdateInterval`, `iLowDamp` and `iHighDamp`.
const COLLISION_FREQUENCY: u32 = 0x011d_5ea4;
const UPDATE_INTERVAL: u32 = 0x011d_5e68;
const LOW_DAMP: u32 = 0x011d_5e5c;
const HIGH_DAMP: u32 = 0x011d_5e98;

/// `BSTreeModel::Update` and `bhkWorldObject::GethkWorld`.
const SLOT_MODEL_UPDATE: u32 = 8;
const SLOT_HAVOK_WORLD: u32 = 0x94;
/// A character controller's `hkpCharacterProxyListener`, and its `contactPointAddedCallback`.
const CONTROLLER_LISTENER: u32 = 0x410;
const SLOT_CONTACT_ADDED: u32 = 8;
/// The Havok property an object's reference is kept under.
const PROPERTY_REFERENCE: u32 = 1000;

/// A hit's second collidable: what is in the leaves.
const HIT_COLLIDABLE: u32 = 8;
/// `hkpRootCdPoint`: the contact point, then each side's collidable and shape key.
const CONTACT_LEAVES: u32 = 0x20;
const CONTACT_LEAVES_KEY: u32 = 0x24;
const CONTACT_OTHER: u32 = 0x48;
const CONTACT_OTHER_KEY: u32 = 0x4c;
/// `hkContactPoint`'s normal, with the distance in its last lane.
const CONTACT_NORMAL: u32 = 0x10;

/// The locals of [`update`], as offsets in its frame: the collector; a character's contact (0x70
/// bytes), its direction and its position; a body's velocities, with four vectors each to work out the
/// new one; and for a character and for a body, the sound record (0x24 bytes) and a point after it.
const FRAME_SIZE: u32 = 0x2c0;
const COLLECTOR: u32 = 0;
const CONTACT: u32 = 0x120;
const DIRECTION: u32 = 0x190;
const POSITION: u32 = 0x1a0;
const LINEAR: u32 = 0x1b0;
const ANGULAR: u32 = 0x1c0;
const LINEAR_WORK: u32 = 0x1d0;
const ANGULAR_WORK: u32 = 0x210;
const CHARACTER_SOUND: u32 = 0x250;
const BODY_SOUND: u32 = 0x280;
const SOUND_POINT: u32 = 0x24;
const SPEED: u32 = 0x2b0;

/// The collision sound record: the position first, how hard the collision was, a volume, the two
/// materials, the key that tells one collision from another, and the two bodies.
const SOUND_STRENGTH: u32 = 0xc;
const SOUND_VOLUME: u32 = 0x10;
const SOUND_MATERIALS: u32 = 0x14;
const SOUND_KEY: u32 = 0x18;
const SOUND_BODIES: u32 = 0x1c;
/// The materials of leaves and of a character.
const MATERIAL_LEAVES: u8 = 4;
const MATERIAL_CHARACTER: u8 = 7;

fn copy_vector(e: &mut Engine, to: u32, from: Ptr) {
    let vector = load(e, from.addr());
    store(e, to, vector);
}

/// An `hkTransform`'s translation.
fn translation(e: &mut Engine, transform: u32) -> Ptr {
    typed_call!(
        dispatch::FAMILY,
        0x0043_6aa0,
        dispatch::refs::position(e, Ptr::new(transform))
    )
}

fn random_float(e: &mut Engine, generator: u32) -> f64 {
    e.call(generator, &args![]).f64()
}

fn random_integer(e: &mut Engine, low: u32, high: u32) -> f64 {
    f64::from(e.call(RANDOM_INTEGER, &args![low, high]).i32())
}

// Typed from 0066d7c0
/// The leaves' phantom, null without one (`thiscall(this)`).
pub fn leaf_phantom(e: &mut Engine, this: Ptr<BSTreeNode>) -> u32 {
    let leaves = e.vcall(this.addr(), SLOT_LEAF_NODE, &args![]).u32();
    if leaves == 0 {
        return 0;
    }
    let collision = typed_call!(
        dispatch::FAMILY,
        0x0068_38b0,
        dispatch::scene::collision_word(e, Ptr::new(leaves))
    );
    e.with_stack(4, |e, held| {
        typed_call!(
            animation::FAMILY,
            0x0063_3c90,
            animation::queued::pointer_init(e, held, Ptr::new(collision))
        );
        let phantom = if pointer(e, held.addr()) == 0 {
            0
        } else {
            let collision = pointer(e, held.addr());
            let object = e.call(COLLISION_WORLD_OBJECT, &args![collision]).u32();
            typed_call!(
                dispatch::FAMILY,
                0x0065_3270,
                dispatch::scene::cast_if(e, PHANTOM_RTTI, object)
            )
        };
        release_pointer(e, held.addr());
        phantom
    })
}

// Typed from 0066c160
/// `BSTreeNode::UpdateBSTreeNode` (`thiscall(this, time)`, `RET 4`): the model's level of detail, and
/// when the node's timer fires, what is in the leaves.
pub fn update(e: &mut Engine, this: Ptr<BSTreeNode>, time: f32) {
    let model = e.mem.u32(model_pointer(this));
    if model != 0 {
        if slot_target(e, model, SLOT_MODEL_UPDATE) == 0x0066_9a10 {
            typed_call!(
                FAMILY,
                0x0066_9a10,
                trees::model_update(e, Ptr::new(model), this.cast())
            );
        } else {
            e.vcall(model, SLOT_MODEL_UPDATE, &args![this]);
        }
    }
    let time = f32::from_bits(x87_quiet_bits(time.to_bits()));
    if !typed_call!(
        FAMILY,
        0x0066_ca50,
        trees::timer_fires(e, this.cast(), time)
    ) {
        return;
    }
    let leaves = typed_call!(FAMILY, 0x0066_d7c0, leaf_phantom(e, this));
    if leaves == 0 || e.vcall(leaves, SLOT_HAVOK_WORLD, &args![]).u32() == 0 {
        return;
    }
    let chance = throw_chance(e, this);
    e.with_stack(FRAME_SIZE, |e, frame| {
        let collector = frame.addr() + COLLECTOR;
        e.call(COLLECTOR_CONSTRUCT, &args![collector]);
        e.call(COLLECT_PENETRATIONS, &args![leaves, collector]);
        let hits = typed_call!(
            extra_data::FAMILY,
            0x0041_3f40,
            extra_data::records::plane_center(e, collector)
        );
        let mut index = 0;
        while index < typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, hits)) as i32 {
            let contact = Contact {
                frame: frame.addr(),
                leaves,
                hits,
                index,
            };
            contact.handle(e, chance);
            index += 1;
        }
        e.call(COLLECTOR_DESTRUCT, &args![collector]);
    });
}

/// The bits of the chance, in percent, that a body in the leaves is thrown at this update.
fn throw_chance(e: &mut Engine, this: Ptr<BSTreeNode>) -> u32 {
    let model = e.mem.u32(model_pointer(this));
    let tree = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, model));
    let text = typed_call!(
        speedtree::FAMILY,
        0x00b0_d5d0,
        speedtree::speedtreert::tree_user_data_word(e, Ptr::new(tree))
    );
    let tag = e.call(STRSTR, &args![text, TEXT_FREQUENCY]).u32();
    let frequency = if tag == 0 {
        e.mem.i32(COLLISION_FREQUENCY)
    } else {
        i32::from(e.mem.i8(tag.wrapping_add(3))) - i32::from(b'0')
    };
    let interval = x87_load32(e.mem.u32(UPDATE_INTERVAL));
    x87_store32(x87_mul(x87_mul(interval, f64::from(frequency)), 100.0))
}

/// One of the hits of the leaves' phantom.
#[derive(Clone, Copy)]
struct Contact {
    /// The locals of [`update`].
    frame: u32,
    /// The phantom, a `bhkSimpleShapePhantom`.
    leaves: u32,
    /// The collector's `hkArray`.
    hits: u32,
    index: i32,
}

impl Contact {
    /// The collidable that is in the leaves.
    fn collidable(self, e: &mut Engine) -> u32 {
        let hit = e.call(HIT, &args![self.hits, self.index]).u32();
        e.mem.u32(hit.wrapping_add(HIT_COLLIDABLE))
    }

    fn handle(self, e: &mut Engine, chance: u32) {
        let collidable = self.collidable(e);
        let phantom = e.call(COLLIDABLE_PHANTOM, &args![collidable]).u32();
        let collidable = self.collidable(e);
        let body = e.call(COLLIDABLE_BODY, &args![collidable]).u32();
        if phantom != 0 {
            let reference = e
                .call(FIND_REFERENCE, &args![PROPERTY_REFERENCE, phantom])
                .u32();
            if reference == 0 {
                return;
            }
            let controller = typed_call!(
                ai::FAMILY,
                0x0093_06d0,
                ai::mobile_object::char_controller(e, Ptr::new(reference))
            );
            if controller != 0 {
                self.touch_character(e, phantom, controller);
            }
        } else if body != 0 {
            let roll = random_integer(e, 0, 100);
            // `FCOMPP; TEST AH, 1; JNZ`: an unordered chance throws nothing.
            if x87_load32(chance) >= roll {
                self.throw_body(e, Ptr::new(body));
            }
        }
    }

    /// Tells the character's controller of a contact in a random direction, and rustles.
    fn touch_character(self, e: &mut Engine, phantom: u32, controller: u32) {
        let [contact, direction, position] =
            [CONTACT, DIRECTION, POSITION].map(|local| self.frame + local);
        e.call(CONTACT_CONSTRUCT, &args![contact]);
        let [z, y, x] = [(); 3].map(|()| x87_store32(random_float(e, RANDOM_FRACTION)));
        construct_vector(e, direction, [x, y, z, 0]);
        typed_call!(FAMILY, 0x0066_c930, normalize(e, Ptr::new(direction)));
        let collidable = self.collidable(e);
        let transform = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, collidable));
        let from = translation(e, transform);
        copy_vector(e, position, from);
        typed_call!(
            FAMILY,
            0x0066_c9c0,
            set_contact_point(e, Ptr::new(contact), position, direction, 0.0)
        );
        let side = typed_call!(
            dispatch::FAMILY,
            0x0043_b560,
            dispatch::scene::loaded_handle(e, Ptr::new(self.leaves))
        );
        e.mem.set_u32(contact + CONTACT_LEAVES, side);
        let collidable = self.collidable(e);
        e.mem.set_u32(contact + CONTACT_OTHER, collidable);
        e.mem.set_u32(contact + CONTACT_OTHER_KEY, 0);
        e.mem.set_u32(contact + CONTACT_LEAVES_KEY, 0);
        e.vcall(
            controller.wrapping_add(CONTROLLER_LISTENER),
            SLOT_CONTACT_ADDED,
            &args![0u32, contact],
        );

        self.play_sound(e, CHARACTER_SOUND, phantom, |e, sound, point| {
            e.mem
                .set_u8(sound + SOUND_MATERIALS + 1, MATERIAL_CHARACTER);
            typed_call!(
                FAMILY,
                0x0066_ca00,
                character_velocity(e, Ptr::new(controller), point)
            );
            let speed = typed_call!(
                pathing::FAMILY,
                0x0045_7990,
                pathing::point::length(e, Ptr::new(point))
            );
            e.mem
                .set_u32(sound + SOUND_STRENGTH, x87_quiet_bits(speed.to_bits()));
            set_sound_position(e, sound, point, position);
            0
        });
    }

    /// Plays the sound of `other` in the leaves, with the record at `local`: `fill` gives the record
    /// (its first word) the other side's material, the strength and the position, with a point (its
    /// second) to work in, and answers the body to name.
    fn play_sound(
        self,
        e: &mut Engine,
        local: u32,
        other: u32,
        fill: impl FnOnce(&mut Engine, u32, u32) -> u32,
    ) {
        let sound = self.frame + local;
        let point = sound + SOUND_POINT;
        e.call(SOUND_CONSTRUCT, &args![sound]);
        e.mem.set_u8(sound + SOUND_MATERIALS, MATERIAL_LEAVES);
        e.mem.set_f32(sound + SOUND_VOLUME, 1.0);
        e.mem
            .set_u32(sound + SOUND_KEY, other.wrapping_add(self.leaves));
        let body = fill(e, sound, point);
        e.mem.set_u32(sound + SOUND_BODIES, body);
        e.mem.set_u32(sound + SOUND_BODIES + 4, 0);
        e.call(PLAY_COLLISION_SOUND, &args![sound]);
    }

    /// Gives the body new velocities in random directions, where it has any to speak of, and rustles.
    fn throw_body(self, e: &mut Engine, body: Ptr) {
        let [linear, angular] = [LINEAR, ANGULAR].map(|local| self.frame + local);
        let from = typed_call!(
            collision::FAMILY,
            0x0056_0dc0,
            collision::body::linear_velocity_of(e, body)
        );
        copy_vector(e, linear, from);
        let from = typed_call!(
            dispatch::FAMILY,
            0x0056_0e50,
            dispatch::scene::body_vector_of(e, body)
        );
        copy_vector(e, angular, from);

        let work = self.frame + LINEAR_WORK;
        if let Some(speed) = speed_above_one(e, linear, work) {
            let high = e.mem.u32(HIGH_DAMP);
            let low = e.mem.u32(LOW_DAMP);
            let loss = x87_div(random_integer(e, low, high), 100.0);
            let speed = x87_store32(x87_mul(x87_sub(1.0, loss), speed));
            let velocity = random_velocity(e, speed, work);
            typed_call!(
                havok::FAMILY,
                0x0056_16d0,
                havok::keyframe::rigid_set_linear_velocity(e, body, velocity)
            );
        }
        let work = self.frame + ANGULAR_WORK;
        if let Some(speed) = speed_above_one(e, angular, work) {
            // A spin grows ninetyfold: the exe adds 90.0 to the fraction, not 0.9.
            let gain = x87_add(x87_div(random_integer(e, 0, 20), 100.0), 90.0);
            let speed = x87_store32(x87_mul(gain, speed));
            let velocity = random_velocity(e, speed, work);
            typed_call!(
                havok::FAMILY,
                0x0056_1800,
                havok::keyframe::rigid_set_angular_velocity(e, body, velocity)
            );
        }

        self.play_sound(e, BODY_SOUND, body.addr(), |e, sound, point| {
            let material = self.material(e);
            e.mem.set_u8(sound + SOUND_MATERIALS + 1, material);
            let speed = x87_store32(measured(e, VECTOR_LENGTH, linear, self.frame + SPEED));
            let speed = e.call(GAME_LENGTH, &args![speed]).f64();
            e.mem.set_u32(sound + SOUND_STRENGTH, x87_store32(speed));
            let transform = e.call(BODY_TRANSFORM, &args![body]).u32();
            let position = translation(e, transform);
            set_sound_position(e, sound, point, position.addr());
            e.call(BODY_WRAPPER, &args![body]).u32()
        });
    }

    /// The material of the shape in the leaves, 0 without a wrapper.
    fn material(self, e: &mut Engine) -> u8 {
        let collidable = self.collidable(e);
        let shape = e.mem.u32(collidable);
        match e.call(SHAPE_WRAPPER, &args![shape]).u32() {
            0 => 0,
            wrapper => e.call(SHAPE_MATERIAL, &args![wrapper]).u8(),
        }
    }
}

/// The record's position from a vector in Havok's units, through `point`.
fn set_sound_position(e: &mut Engine, sound: u32, point: u32, vector: u32) {
    let position = e.call(GAME_POINT, &args![point, vector]).u32();
    for axis in [0, 4, 8] {
        let word = e.mem.u32(position.wrapping_add(axis));
        e.mem.set_u32(sound + axis, word);
    }
}

/// What `measure` ([`VECTOR_LENGTH_SQUARED`] or [`VECTOR_LENGTH`]) makes of the vector, through `out`.
fn measured(e: &mut Engine, measure: u32, vector: u32, out: u32) -> f64 {
    let real = e.call(measure, &args![vector, out]).u32();
    e.call(SIMD_REAL_FLOAT, &args![real]).f64()
}

/// The vector's length when it is above 1 (an unordered one is not). Uses the first two vectors of
/// `work`.
fn speed_above_one(e: &mut Engine, vector: u32, work: u32) -> Option<f64> {
    (measured(e, VECTOR_LENGTH_SQUARED, vector, work) > 1.0)
        .then(|| measured(e, VECTOR_LENGTH, vector, work + 0x10))
}

/// A velocity of `speed` in a random direction that leans down. Uses the last two vectors of `work`.
fn random_velocity(e: &mut Engine, speed: u32, work: u32) -> Ptr {
    let velocity = Ptr::new(work + 0x20);
    let factor = Ptr::new(work + 0x30);
    let x = x87_store32(random_float(e, RANDOM_SIGNED));
    let y = x87_store32(random_float(e, RANDOM_SIGNED));
    let z = x87_store32(x87_sub(random_float(e, RANDOM_SIGNED), 0.25));
    construct_vector(e, velocity.addr(), [x, y, z, 0]);
    typed_call!(FAMILY, 0x0066_c930, normalize(e, velocity));
    e.call(SIMD_REAL_CONSTRUCT, &args![factor, speed]);
    typed_call!(
        havok::FAMILY,
        0x0062_7920,
        havok::area_bound::scale_by(e, velocity, factor)
    );
    velocity
}

// Typed from 0066c930
/// `hkVector4`'s normalisation of three lanes with the `RSQRTSS` estimate (`thiscall(this)`): all
/// four lanes are multiplied.
pub fn normalize(e: &mut Engine, this: Ptr) {
    e.with_stack(0x40, |e, frame| {
        let dot = frame.addr();
        let [estimate, real, lanes] = [0x10, 0x20, 0x30].map(|offset| dot + offset);
        let squared = e.call(VECTOR_DOT, &args![this, dot, this]).u32();
        let mut root = load(e, squared);
        root[0] = rsqrt_estimate(root[0]);
        store(e, estimate, root);
        copy_vector(e, real, Ptr::new(estimate));
        let lanes = e.call(SPLAT, &args![real, lanes]).u32();
        let product = mulps(load(e, this.addr()), load(e, lanes));
        store(e, this.addr(), product);
    });
}

// Typed from 0066c9c0
/// `hkContactPoint`'s position, normal and distance (`thiscall(this, position, normal, distance)`,
/// `RET 0xc`).
pub fn set_contact_point(e: &mut Engine, this: Ptr, position: u32, normal: u32, distance: f32) {
    e.call(VECTOR_COPY, &args![this, position]);
    let at = this.addr() + CONTACT_NORMAL;
    e.call(VECTOR_COPY, &args![at, normal]);
    let lane = typed_call!(
        dispatch::FAMILY,
        0x0056_0d30,
        dispatch::math::lane(e, Ptr::new(at), 3)
    );
    e.mem
        .set_u32(lane.addr(), x87_quiet_bits(distance.to_bits()));
}

// Typed from 0066ca00
/// `bhkCharacterProxy::GetLinearVelocity` (`thiscall(this, out)`, `RET 4`): in the game's units, `out`
/// left alone without an `hkpCharacterProxy`.
pub fn character_velocity(e: &mut Engine, this: Ptr, out: u32) {
    let proxy = typed_call!(
        dispatch::FAMILY,
        0x0062_0b80,
        dispatch::scene::word_8(e, this.addr())
    );
    if proxy == 0 {
        return;
    }
    e.call(PROXY_MARK_READ, &args![this]);
    let velocity = e.call(PROXY_VELOCITY, &args![proxy]).u32();
    e.call(GAME_POINT, &args![out, velocity]);
    e.call(PROXY_MARK_READ, &args![this]);
}
