//! The differential tests of the NiMain base classes' natives (`engine_typed::nimain`) against
//! their translations, in one test program: each module is one class or source unit with its own
//! world, and compares every registered address of it under the control words of the threads
//! that run it.

use engine as _;

#[path = "typed_nimain/palette.rs"]
mod palette;
#[path = "typed_nimain/particle_meshes.rs"]
mod particle_meshes;
#[path = "typed_nimain/particle_meshes_data.rs"]
mod particle_meshes_data;
#[path = "typed_nimain/particles.rs"]
mod particles;
#[path = "typed_nimain/particles_data.rs"]
mod particles_data;
#[path = "typed_nimain/persistent_src_texture_renderer_data.rs"]
mod persistent_src_texture_renderer_data;
#[path = "typed_nimain/pixel_data.rs"]
mod pixel_data;
#[path = "typed_nimain/pixel_data_xenon.rs"]
mod pixel_data_xenon;
#[path = "typed_nimain/pixel_format.rs"]
mod pixel_format;
#[path = "typed_nimain/plane.rs"]
mod plane;
#[path = "typed_nimain/point3.rs"]
mod point3;
#[path = "typed_nimain/point3_xenon.rs"]
mod point3_xenon;
#[path = "typed_nimain/point_light.rs"]
mod point_light;
#[path = "typed_nimain/property.rs"]
mod property;
#[path = "typed_nimain/quaternion.rs"]
mod quaternion;
