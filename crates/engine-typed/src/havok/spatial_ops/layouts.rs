//! Havok record layouts shared by the operations and their differential fixtures.

crate::image! {
    pub struct HkpBpNode / HkpBpNodeImage: 0x10 {
        0x00 min_y: u16,
        0x02 min_z: u16,
        0x04 max_y: u16,
        0x06 max_z: u16,
        0x08 min_x: u16,
        0x0a max_x: u16,
        0x0c handle: u32,
    }
}

pub use crate::havok::sweep_ops::layouts::Hkp3AxisSweep;
