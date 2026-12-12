use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00cbfd20
pub fn hkp_agent_register_util_register_all_agents(e: &mut Engine, dispatcher: u32) {
    typed_call!(FAMILY,0x00d4_6410,crate::havok::object_ops::support_93_registers_the_nineteen_pairs::registers_the_nineteen_pairs(e,Ptr::new(dispatcher)));
    e.call(0x00d4_5f80, &args![dispatcher]);
    typed_call!(
        FAMILY,
        0x00d4_4d50,
        crate::havok::sdk::hkpmultisphereagent::registration_makes_two_records(e, dispatcher)
    );
    typed_call!(FAMILY,0x00cb_fc10, crate::havok::dispatch_ops::hkpagentregisterutil::first_group_clears_the_flag_around_the_registrations(e, dispatcher));
    typed_call!(
        FAMILY,
        0x00cf_b1e0,
        crate::havok::scalar::set_dispatch_flag(e, Ptr::new(dispatcher), 0u8)
    );
    typed_call!(
        FAMILY,
        0x00d4_4310,
        crate::havok::sdk::support_93_registers_the_two_records::registers_the_two_records(
            e,
            Ptr::new(dispatcher)
        )
    );
    typed_call!(
        FAMILY,
        0x00cf_b1e0,
        crate::havok::scalar::set_dispatch_flag(e, Ptr::new(dispatcher), 1u8)
    );
    typed_call!(FAMILY,0x00cb_fc60, crate::havok::dispatch_ops::hkpagentregisterutil::second_group_sets_the_flag_around_two_registrations(e, dispatcher));
    e.call(0x00d4_3120, &args![dispatcher]);
    typed_call!(
        FAMILY,
        0x00d4_2960,
        crate::havok::sdk::support_93_finds_the_ends_of_both_chains::registers_the_record_twice(
            e,
            Ptr::new(dispatcher)
        )
    );
    typed_call!(FAMILY,0x00cb_fcb0, crate::havok::dispatch_ops::hkpagentregisterutil::third_group_passes_the_two_extra_words_to_the_second_registration(e, dispatcher));
}
