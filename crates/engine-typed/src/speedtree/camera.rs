//! The camera base and billboard leaf construction.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{typed_call, Engine};

const CAMERA_VTABLE: u32 = 0x010a_5890;
const BILLBOARD_LEAF_VTABLE: u32 = 0x010a_58fc;

// Typed from 00b3f030
/// `CIdvCamera::CIdvCamera` (Xbox PDB) sets the base vtable and zeros all three position
/// components. Returns the camera.
pub fn construct_camera(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, CAMERA_VTABLE);
    for offset in [4, 8, 0x0c] {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    this
}

// Typed from 00b3f0a0
/// `CIdvCamera` base destructor restores the camera vtable.
pub fn destroy_camera(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), CAMERA_VTABLE);
}

// Typed from 00b3f0c0
/// `CIdvCamera::operator=` (Xbox PDB). The position copies preserve the raw float bits.
pub fn assign_camera_position(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    if this != other {
        for offset in [4, 8, 0x0c] {
            let word = e.mem.u32(other.addr().wrapping_add(offset));
            e.mem.set_u32(this.addr().wrapping_add(offset), word);
        }
    }
    this
}

// Typed from 00b40070
/// `CBillboardLeaf` constructor identified by its vtable. Constructs the camera base, sets the
/// leaf vtable and both input bytes, and initializes the index to -1. Zeros the three basis
/// vectors and the byte at `+0x40`, loads and stores the wind weight through x87, then copies the
/// wind group and the three position words. Returns the leaf.
pub fn construct_billboard_leaf(
    e: &mut Engine,
    this: Ptr,
    position: Ptr,
    first_flag: impl engine_core::abi::OneWord,
    second_flag: impl engine_core::abi::OneWord,
    wind_weight: f32,
    wind_group: u32,
) -> Ptr {
    let base = this.addr();
    typed_call!(FAMILY, 0x00b3_f030, construct_camera(e, this));
    e.mem.set_u32(base, BILLBOARD_LEAF_VTABLE);
    e.mem.set_u8(
        base.wrapping_add(0x10),
        crate::crt::low_byte(second_flag.one_word()),
    );
    e.mem.set_u32(base.wrapping_add(0x14), u32::MAX);
    e.mem.set_u8(
        base.wrapping_add(0x18),
        crate::crt::low_byte(first_flag.one_word()),
    );
    for vector in [0x1c, 0x28, 0x34] {
        for component in [8, 4, 0] {
            e.mem.set_u32(base.wrapping_add(vector + component), 0);
        }
    }
    e.mem.set_u8(base.wrapping_add(0x40), 0);
    e.mem.set_u32(
        base.wrapping_add(0x44),
        x87_quiet_bits(wind_weight.to_bits()),
    );
    e.mem.set_u32(base.wrapping_add(0x48), wind_group);
    for offset in [0, 4, 8] {
        let word = e.mem.u32(position.addr().wrapping_add(offset));
        e.mem.set_u32(base.wrapping_add(4 + offset), word);
    }
    this
}
