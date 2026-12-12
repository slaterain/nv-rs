use engine_core::prelude::*;

// Typed from 00d27200
pub fn forward_inner_arguments(e: &mut Engine, words: &[u32]) -> Ret {
    let receiver = e.mem.u32(words[0] + 24);
    e.vcall(receiver, 16, &words[1..])
}

// Typed from 00e22470
pub fn supporting_vertex(e: &mut Engine, words: &[u32]) -> Ret {
    let receiver = e.mem.u32(words[0] + 4);
    e.vcall(receiver, 8, &words[1..])
}

// Typed from 00ddca00
pub fn forward_handler_arguments(e: &mut Engine, words: &[u32]) -> Ret {
    let receiver = e.mem.u32(words[0].wrapping_sub(8));
    e.vcall(receiver, 28, &words[1..])
}

// Typed from 00ddcab0
pub fn forward_with_process_id(e: &mut Engine, words: &[u32]) -> Ret {
    let receiver = e.mem.u32(words[0].wrapping_sub(8));
    let mut args = words[1..].to_vec();
    args[2] = e.global::<u32>(0x0126_9cdc);
    e.vcall(receiver, 52, &args)
}

// Typed from 00ddcad0
pub fn forward_handler_slot_sixteen(e: &mut Engine, words: &[u32]) -> Ret {
    let receiver = e.mem.u32(words[0].wrapping_sub(8));
    e.vcall(receiver, 64, &words[1..])
}

// Typed from 00ddcae0
pub fn forward_handler_slot_seventeen(e: &mut Engine, words: &[u32]) -> Ret {
    let receiver = e.mem.u32(words[0].wrapping_sub(8));
    e.vcall(receiver, 68, &words[1..])
}

// Typed from 00cc0410
pub fn print_formatted_arguments(e: &mut Engine, words: &[u32]) -> Ret {
    let arguments = &words[2..];
    let len = u32::try_from(arguments.len()).expect("argument count fits in a game word");
    e.with_stack(0x2728, |e, buf| {
        e.with_stack((4 * len).max(4), |e, list| {
            for (i, &word) in (0u32..).zip(arguments) {
                e.mem.set_u32(list.addr() + 4 * i, word);
            }
            e.call(0x00cb_0f50, &args![buf, 0x2728u32, words[1], list]);
        });
        let writer = e.mem.u32(words[0] + 8);
        e.call(0x00cc_0080, &args![writer, buf]);
    });
    Ret::default()
}
