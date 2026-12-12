use super::layouts::BhkRagdollPenetrationUtil;
use engine_core::prelude::*;
const SYSTEM_ARRAY_VTABLE: u32 = 0x010c_7310;
const UTIL_VTABLE: u32 = 0x010c_7324;
// Typed from 00ca0dc0
pub fn construction_empties_the_util_and_keeps_its_group(
    e: &mut Engine,
    this: Ptr<BhkRagdollPenetrationUtil>,
) -> Ptr<BhkRagdollPenetrationUtil> {
    let array = this.addr() + 4;
    e.set(this, BhkRagdollPenetrationUtil::vtable, UTIL_VTABLE);
    e.set(
        this,
        BhkRagdollPenetrationUtil::activeSystemsVtable,
        SYSTEM_ARRAY_VTABLE,
    );
    e.set(this, BhkRagdollPenetrationUtil::pActiveSystems, Ptr::NULL);
    e.set(this, BhkRagdollPenetrationUtil::iActiveSystemsSize, 0);
    e.set(this, BhkRagdollPenetrationUtil::iActiveSystemsReserved, 0);
    e.set(
        this,
        BhkRagdollPenetrationUtil::bAttemptToInitializeNextUpdate,
        false,
    );
    e.set(this, BhkRagdollPenetrationUtil::uiInitAttempts, 0);
    e.set(this, BhkRagdollPenetrationUtil::timerStart, 0);
    e.set(this, BhkRagdollPenetrationUtil::timerLimit, 0);
    let buffer = e.mem.u32(array + 4);
    if buffer != 0 {
        e.vcall(array, 8, &args![buffer]);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 0xc, 0);
        e.mem.set_u32(array + 8, 0);
    }
    e.set(this, BhkRagdollPenetrationUtil::timerLimit, 0);
    this
}
