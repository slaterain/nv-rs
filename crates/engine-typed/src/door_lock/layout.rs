//! The classes of the door lock family, as the exe lays them out (Xbox PDB names; the PC offsets
//! agree).

use crate::image;
use engine_core::ptr::{Field, Layout, Ptr};

/// `REFR_LOCK`, 0x14 bytes: the base level, the key and the flags (the rest is not read here).
#[derive(Debug, Clone, Copy)]
pub struct RefrLock;

impl Layout for RefrLock {
    const SIZE: u32 = 0x14;
}

#[allow(non_upper_case_globals)]
impl RefrLock {
    /// The lock level.
    pub const cBaseLevel: Field<RefrLock, u8> = Field::new(0x00);
    /// The key form.
    pub const pKey: Field<RefrLock, u32> = Field::new(0x04);
    /// The lock flags (bit 0: locked).
    pub const cFlags: Field<RefrLock, u8> = Field::new(0x08);
}

image! {
    /// `DoorLock` (Xbox PDB), 0x18 bytes.
    pub struct DoorLock / DoorLockImage: 0x18 {
        /// `pDoorCell` (Xbox PDB): `TESObjectCELL*`.
        0x00 pDoorCell: u32,
        /// `pTeleportDoorCell` (Xbox PDB): `TESObjectCELL*`.
        0x04 pTeleportDoorCell: u32,
        /// `pLockData` (Xbox PDB): `REFR_LOCK*`, an owned copy.
        0x08 pLockData: Ptr<RefrLock> = u32,
        /// `pOwnershipForm` (Xbox PDB): `TESForm*`.
        0x0C pOwnershipForm: u32,
        /// `iOwnershipRank` (Xbox PDB).
        0x10 iOwnershipRank: i32,
        /// `pOwnershipGlobal` (Xbox PDB): `TESGlobal*`.
        0x14 pOwnershipGlobal: u32,
    }

    /// `ActorLockData` (Xbox PDB), 0xC bytes.
    pub struct ActorLockData / ActorLockDataImage: 0x0C {
        /// `pActorBase` (Xbox PDB): `TESActorBase*`.
        0x00 pActorBase: u32,
        /// `pInventory` (Xbox PDB): `InventoryChanges*`.
        0x04 pInventory: u32,
        /// `bIsAlarmed` (Xbox PDB).
        0x08 bIsAlarmed: u8,
    }
}
