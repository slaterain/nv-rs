use super::{
    addps, load_vec_wrapping as load_vec, mulps, sse_lane, store_vec_wrapping as store_vec,
};
use engine_core::prelude::*;
type Vec4 = [f32; 4];
struct Closest {
    x0: Vec4,
    x2: Vec4,
    x7: Vec4,
    eax: u32,
}
const MANIFOLD_REMOVE_POINT: u32 = 0x00da_e220;
fn case_one_one(e: &Engine, edi: u32, esi: u32) -> Closest {
    let eax = u32::from(e.mem.u8(edi.wrapping_add(0x4))); // 00dae438: MOVZX EAX,byte ptr [EDI + 0x4]
    let ecx = u32::from(e.mem.u8(edi.wrapping_add(0x5))); // 00dae43c: MOVZX ECX,byte ptr [EDI + 0x5]
    let x4 = load_vec(e, eax.wrapping_add(esi)); // 00dae440: MOVAPS XMM4,xmmword ptr [EAX + ESI*0x1]
    let x1 = load_vec(e, ecx.wrapping_add(esi)); // 00dae444: MOVAPS XMM1,xmmword ptr [ECX + ESI*0x1]
    let x3 = x4; // 00dae44a: MOVAPS XMM3,XMM4
    let x3 = subps(x3, x1); // 00dae44d: SUBPS XMM3,XMM1
    let x1 = x3; // 00dae450: MOVAPS XMM1,XMM3
    let x1 = mulps(x1, x3); // 00dae453: MULPS XMM1,XMM3
    let x5 = x1; // 00dae456: MOVAPS XMM5,XMM1
    let x5 = shufps(x5, x1, 0x55); // 00dae459: SHUFPS XMM5,XMM1,0x55
    let x6 = x1; // 00dae45d: MOVAPS XMM6,XMM1
    let x5 = addss(x5, x1); // 00dae460: ADDSS XMM5,XMM1
    let x6 = shufps(x6, x1, 0xaa); // 00dae464: SHUFPS XMM6,XMM1,0xaa
    let x6 = addss(x6, x5); // 00dae468: ADDSS XMM6,XMM5
    let d_78 = x6[0].to_bits(); // 00dae46c: MOVSS dword ptr [ESP + 0x78],XMM6
    let length = x87_load32(d_78);
    let limit = x87_load32(e.mem.u32(esi.wrapping_add(0x11c)));
    if st0_below(limit, length) {
        return Closest::rejected();
    }
    let x7 = load_vec(e, esi.wrapping_add(0x100)); // 00dae48f: MOVAPS XMM7,xmmword ptr [ESI + 0x100]
    let x2 = x3; // 00dae496: MOVAPS XMM2,XMM3
    let x0 = x4; // 00dae499: MOVAPS XMM0,XMM4

    Closest { x0, x2, x7, eax: 0 }
}
fn case_one_three(e: &Engine, edi: u32, esi: u32) -> Closest {
    let eax = u32::from(e.mem.u8(edi.wrapping_add(0x4))); // 00dae5dd: MOVZX EAX,byte ptr [EDI + 0x4]
    let ecx = u32::from(e.mem.u8(edi.wrapping_add(0x5))); // 00dae5e1: MOVZX ECX,byte ptr [EDI + 0x5]
    let edx = u32::from(e.mem.u8(edi.wrapping_add(0x6))); // 00dae5e5: MOVZX EDX,byte ptr [EDI + 0x6]
    let ebx = u32::from(e.mem.u8(edi.wrapping_add(0x7))); // 00dae5e9: MOVZX EBX,byte ptr [EDI + 0x7]
    let x6 = load_vec(e, ebx.wrapping_add(esi)); // 00dae5ed: MOVAPS XMM6,xmmword ptr [EBX + ESI*0x1]
    let x4 = load_vec(e, ecx.wrapping_add(esi)); // 00dae5f1: MOVAPS XMM4,xmmword ptr [ECX + ESI*0x1]
    let x5 = load_vec(e, edx.wrapping_add(esi)); // 00dae5f5: MOVAPS XMM5,xmmword ptr [EDX + ESI*0x1]
    let x0 = load_vec(e, eax.wrapping_add(esi)); // 00dae5f9: MOVAPS XMM0,xmmword ptr [EAX + ESI*0x1]
    let x1 = x6; // 00dae5fd: MOVAPS XMM1,XMM6
    let x1 = subps(x1, x5); // 00dae600: SUBPS XMM1,XMM5
    let x7 = x1; // 00dae603: MOVAPS XMM7,XMM1
    let x7 = shufps(x7, x1, 0xd2); // 00dae606: SHUFPS XMM7,XMM1,0xd2
    let x1 = shufps(x1, x1, 0xc9); // 00dae60a: SHUFPS XMM1,XMM1,0xc9
    let v_50 = x6; // 00dae60e: MOVAPS xmmword ptr [ESP + 0x50],XMM6
    let v_a0 = x1; // 00dae613: MOVAPS xmmword ptr [ESP + 0xa0],XMM1
    let x3 = x4; // 00dae61b: MOVAPS XMM3,XMM4
    let x3 = subps(x3, x6); // 00dae61e: SUBPS XMM3,XMM6
    let x6 = x3; // 00dae621: MOVAPS XMM6,XMM3
    let x6 = shufps(x6, x3, 0xc9); // 00dae624: SHUFPS XMM6,XMM3,0xc9
    let x3 = shufps(x3, x3, 0xd2); // 00dae628: SHUFPS XMM3,XMM3,0xd2
    let v_60 = x3; // 00dae634: MOVAPS xmmword ptr [ESP + 0x60],XMM3
    let v_b0 = x7; // 00dae639: MOVAPS xmmword ptr [ESP + 0xb0],XMM7
    let x7 = mulps(x7, x6); // 00dae641: MULPS XMM7,XMM6
    let v_20 = x5; // 00dae644: MOVAPS xmmword ptr [ESP + 0x20],XMM5
    let x5 = subps(x5, x4); // 00dae649: SUBPS XMM5,XMM4
    let x2 = x0; // 00dae64c: MOVAPS XMM2,XMM0
    let x2 = subps(x2, x4); // 00dae64f: SUBPS XMM2,XMM4
    let x4 = x1; // 00dae652: MOVAPS XMM4,XMM1
    let x4 = mulps(x4, x3); // 00dae655: MULPS XMM4,XMM3
    let x4 = subps(x4, x7); // 00dae658: SUBPS XMM4,XMM7
    let x1 = x4; // 00dae65b: MOVAPS XMM1,XMM4
    let x1 = mulps(x1, x4); // 00dae65e: MULPS XMM1,XMM4
    let x3 = x1; // 00dae661: MOVAPS XMM3,XMM1
    let x3 = shufps(x3, x1, 0x55); // 00dae664: SHUFPS XMM3,XMM1,0x55
    let x3 = addss(x3, x1); // 00dae668: ADDSS XMM3,XMM1
    let x1 = shufps(x1, x1, 0xaa); // 00dae66c: SHUFPS XMM1,XMM1,0xaa
    let x1 = addss(x1, x3); // 00dae670: ADDSS XMM1,XMM3
    let x3 = x1; // 00dae674: MOVAPS XMM3,XMM1
    let v_30 = x6; // 00dae677: MOVAPS xmmword ptr [ESP + 0x30],XMM6
    let x3 = rsqrtss(x3, x3); // 00dae67c: RSQRTSS XMM3,XMM3
    let x6 = x3; // 00dae680: MOVAPS XMM6,XMM3
    let x3 = scalar_vec(e, 0x01011d78); // 00dae683: MOVSS XMM3,dword ptr [0x01011d78]
    let v_40 = x6; // 00dae68b: MOVAPS xmmword ptr [ESP + 0x40],XMM6
    let x7 = x3; // 00dae690: MOVAPS XMM7,XMM3
    let x3 = x1; // 00dae693: MOVAPS XMM3,XMM1
    let x1 = mulss(x1, x6); // 00dae696: MULSS XMM1,XMM6
    let x1 = mulss(x1, x6); // 00dae69a: MULSS XMM1,XMM6
    let x6 = scalar_vec(e, 0x01017718); // 00dae69e: MOVSS XMM6,dword ptr [0x01017718]
    let x6 = subss(x6, x1); // 00dae6a6: SUBSS XMM6,XMM1
    let x1 = scalar_vec(e, 0x01016248); // 00dae6aa: MOVSS XMM1,dword ptr [0x01016248]
    let x1 = mulss(x1, [v_40[0], 0.0, 0.0, 0.0]); // 00dae6b2: MULSS XMM1,dword ptr [ESP + 0x40]
    let x1 = mulss(x1, x6); // 00dae6b8: MULSS XMM1,XMM6
    let x3 = cmpeqss(x3, x7); // 00dae6bc: CMPEQSS XMM3,XMM7
    let x3 = andnps(x3, x1); // 00dae6c1: ANDNPS XMM3,XMM1
    let x1 = x0; // 00dae6c4: MOVAPS XMM1,XMM0
    let x1 = subps(x1, v_20); // 00dae6c7: SUBPS XMM1,xmmword ptr [ESP + 0x20]
    let x6 = x1; // 00dae6cc: MOVAPS XMM6,XMM1
    let x6 = shufps(x6, x1, 0xd2); // 00dae6cf: SHUFPS XMM6,XMM1,0xd2
    let x6 = mulps(x6, v_a0); // 00dae6d3: MULPS XMM6,xmmword ptr [ESP + 0xa0]
    let x1 = shufps(x1, x1, 0xc9); // 00dae6db: SHUFPS XMM1,XMM1,0xc9
    let x1 = mulps(x1, v_b0); // 00dae6df: MULPS XMM1,xmmword ptr [ESP + 0xb0]
    let x1 = subps(x1, x6); // 00dae6e7: SUBPS XMM1,XMM6
    let x3 = shufps(x3, x3, 0x0); // 00dae6ea: SHUFPS XMM3,XMM3,0x0
    let x3 = mulps(x3, x4); // 00dae6ee: MULPS XMM3,XMM4
    let x4 = x0; // 00dae6f1: MOVAPS XMM4,XMM0
    let x4 = subps(x4, v_50); // 00dae6f4: SUBPS XMM4,xmmword ptr [ESP + 0x50]
    let x6 = x4; // 00dae6f9: MOVAPS XMM6,XMM4
    let x6 = shufps(x6, x4, 0xc9); // 00dae6fc: SHUFPS XMM6,XMM4,0xc9
    let x6 = mulps(x6, v_60); // 00dae700: MULPS XMM6,xmmword ptr [ESP + 0x60]
    let x7 = x4; // 00dae705: MOVAPS XMM7,XMM4
    let x7 = shufps(x7, x4, 0xd2); // 00dae708: SHUFPS XMM7,XMM4,0xd2
    let x7 = mulps(x7, v_30); // 00dae70c: MULPS XMM7,xmmword ptr [ESP + 0x30]
    let x6 = subps(x6, x7); // 00dae711: SUBPS XMM6,XMM7
    let x4 = x2; // 00dae714: MOVAPS XMM4,XMM2
    let x1 = mulps(x1, x3); // 00dae717: MULPS XMM1,XMM3
    let x6 = mulps(x6, x3); // 00dae71a: MULPS XMM6,XMM3
    let x4 = shufps(x4, x2, 0xc9); // 00dae71d: SHUFPS XMM4,XMM2,0xc9
    let x7 = x5; // 00dae721: MOVAPS XMM7,XMM5
    let x7 = shufps(x7, x5, 0xd2); // 00dae724: SHUFPS XMM7,XMM5,0xd2
    let x4 = mulps(x4, x7); // 00dae728: MULPS XMM4,XMM7
    let x5 = shufps(x5, x5, 0xc9); // 00dae72b: SHUFPS XMM5,XMM5,0xc9
    let x7 = x2; // 00dae72f: MOVAPS XMM7,XMM2
    let x7 = shufps(x7, x2, 0xd2); // 00dae732: SHUFPS XMM7,XMM2,0xd2
    let x7 = mulps(x7, x5); // 00dae736: MULPS XMM7,XMM5
    let x5 = load_vec(e, esi.wrapping_add(0x100)); // 00dae739: MOVAPS XMM5,xmmword ptr [ESI + 0x100]
    let x4 = subps(x4, x7); // 00dae740: SUBPS XMM4,XMM7
    let x7 = x1; // 00dae743: MOVAPS XMM7,XMM1
    let x7 = shufps(x7, x6, 0x44); // 00dae746: SHUFPS XMM7,XMM6,0x44
    let x4 = mulps(x4, x3); // 00dae74a: MULPS XMM4,XMM3
    let v_30 = x7; // 00dae74d: MOVAPS xmmword ptr [ESP + 0x30],XMM7
    let x5 = mulps(x5, x3); // 00dae752: MULPS XMM5,XMM3
    let x7 = x4; // 00dae755: MOVAPS XMM7,XMM4
    let x7 = shufps(x7, x5, 0x44); // 00dae758: SHUFPS XMM7,XMM5,0x44
    let v_60 = x7; // 00dae75c: MOVAPS xmmword ptr [ESP + 0x60],XMM7
    let x1 = shufps(x1, x6, 0xee); // 00dae761: SHUFPS XMM1,XMM6,0xee
    let x4 = shufps(x4, x5, 0xee); // 00dae765: SHUFPS XMM4,XMM5,0xee

    let (x7, eax) = quad_tail(e, x1, x3, x4, v_30, v_60);
    Closest { x0, x2, x7, eax }
}
fn case_one_two(e: &Engine, edi: u32, esi: u32) -> Closest {
    let edx = u32::from(e.mem.u8(edi.wrapping_add(0x6))); // 00dae4a3: MOVZX EDX,byte ptr [EDI + 0x6]
    let eax = u32::from(e.mem.u8(edi.wrapping_add(0x4))); // 00dae4a7: MOVZX EAX,byte ptr [EDI + 0x4]
    let ecx = u32::from(e.mem.u8(edi.wrapping_add(0x5))); // 00dae4ab: MOVZX ECX,byte ptr [EDI + 0x5]
    let x4 = load_vec(e, edx.wrapping_add(esi)); // 00dae4af: MOVAPS XMM4,xmmword ptr [EDX + ESI*0x1]
    let x0 = load_vec(e, eax.wrapping_add(esi)); // 00dae4b3: MOVAPS XMM0,xmmword ptr [EAX + ESI*0x1]
    let x3 = load_vec(e, ecx.wrapping_add(esi)); // 00dae4b7: MOVAPS XMM3,xmmword ptr [ECX + ESI*0x1]
    let v_20 = x3; // 00dae4bb: MOVAPS xmmword ptr [ESP + 0x20],XMM3
    let x1 = x4; // 00dae4c0: MOVAPS XMM1,XMM4
    let x1 = subps(x1, x3); // 00dae4c3: SUBPS XMM1,XMM3
    let v_40 = x4; // 00dae4ca: MOVAPS xmmword ptr [ESP + 0x40],XMM4
    let x4 = subps(x4, x0); // 00dae4cf: SUBPS XMM4,XMM0
    let x3 = x4; // 00dae4d4: MOVAPS XMM3,XMM4
    let x3 = shufps(x3, x4, 0xc9); // 00dae4d7: SHUFPS XMM3,XMM4,0xc9
    let x5 = x1; // 00dae4db: MOVAPS XMM5,XMM1
    let x5 = shufps(x5, x1, 0xd2); // 00dae4de: SHUFPS XMM5,XMM1,0xd2
    let x3 = mulps(x3, x5); // 00dae4e2: MULPS XMM3,XMM5
    let x5 = x4; // 00dae4e5: MOVAPS XMM5,XMM4
    let x5 = shufps(x5, x4, 0xd2); // 00dae4e8: SHUFPS XMM5,XMM4,0xd2
    let x6 = x1; // 00dae4ec: MOVAPS XMM6,XMM1
    let x6 = shufps(x6, x1, 0xc9); // 00dae4ef: SHUFPS XMM6,XMM1,0xc9
    let x5 = mulps(x5, x6); // 00dae4f3: MULPS XMM5,XMM6
    let x5 = subps(x5, x3); // 00dae4f6: SUBPS XMM5,XMM3
    let x5 = mulps(x5, x5); // 00dae4f9: MULPS XMM5,XMM5
    let v_50 = x5; // 00dae4fc: MOVAPS xmmword ptr [ESP + 0x50],XMM5
    let x4 = mulps(x4, x1); // 00dae501: MULPS XMM4,XMM1
    let x7 = load_vec(e, esi.wrapping_add(0x100)); // 00dae504: MOVAPS XMM7,xmmword ptr [ESI + 0x100]
    let x5 = x4; // 00dae50b: MOVAPS XMM5,XMM4
    let x3 = x0; // 00dae50e: MOVAPS XMM3,XMM0
    let x3 = subps(x3, v_20); // 00dae511: SUBPS XMM3,xmmword ptr [ESP + 0x20]
    let x3 = mulps(x3, x1); // 00dae516: MULPS XMM3,XMM1
    let x5 = unpcklps(x5, x3); // 00dae519: UNPCKLPS XMM5,XMM3
    let x4 = unpckhps(x4, x3); // 00dae51c: UNPCKHPS XMM4,XMM3
    let x3 = v_50; // 00dae51f: MOVAPS XMM3,xmmword ptr [ESP + 0x50]
    let x6 = x5; // 00dae524: MOVAPS XMM6,XMM5
    let x6 = movlhps(x6, x3); // 00dae527: MOVLHPS XMM6,XMM3
    let x3 = x6; // 00dae52a: MOVAPS XMM3,XMM6
    let x3 = movhlps(x3, x5); // 00dae52d: MOVHLPS XMM3,XMM5
    let x5 = v_50; // 00dae530: MOVAPS XMM5,xmmword ptr [ESP + 0x50]
    let x3 = shufps(x3, x5, 0xd4); // 00dae535: SHUFPS XMM3,XMM5,0xd4
    let x4 = shufps(x4, x5, 0xe4); // 00dae539: SHUFPS XMM4,XMM5,0xe4
    let x3 = addps(x3, x6); // 00dae53d: ADDPS XMM3,XMM6
    let x1 = mulps(x1, x1); // 00dae540: MULPS XMM1,XMM1
    let x4 = addps(x4, x3); // 00dae543: ADDPS XMM4,XMM3
    let x3 = x1; // 00dae546: MOVAPS XMM3,XMM1
    let v_100 = x4; // 00dae549: MOVAPS xmmword ptr [ESP + 0x100],XMM4
    let l4 = x87_load32(v_100[3].to_bits());
    let limit = x87_load32(e.mem.u32(esi.wrapping_add(0x11c)));
    let x3 = shufps(x3, x1, 0x55); // 00dae55e: SHUFPS XMM3,XMM1,0x55
    let x5 = x1; // 00dae562: MOVAPS XMM5,XMM1
    let x3 = addss(x3, x1); // 00dae565: ADDSS XMM3,XMM1
    let x5 = shufps(x5, x1, 0xaa); // 00dae569: SHUFPS XMM5,XMM1,0xaa
    let x5 = addss(x5, x3); // 00dae56d: ADDSS XMM5,XMM3
    let d_7c = x5[0].to_bits(); // 00dae571: MOVSS dword ptr [ESP + 0x7c],XMM5
    let product = rounded(limit * x87_m32(d_7c));
    if st0_below(product, l4) {
        return Closest::rejected();
    }
    let x1 = x4; // 00dae588: MOVAPS XMM1,XMM4
    let x1 = cmpltps(x1, [0.0; 4]); // 00dae58b: CMPLTPS XMM1,xmmword ptr [ESP + 0x90]
    let edx = movmskps(x1); // 00dae594: MOVMSKPS EDX,XMM1
    if edx & 3 != 0 {
        return Closest::rejected();
    }
    let x3 = load_vec(e, 0x010ec7f0); // 00dae5a0: MOVAPS XMM3,xmmword ptr [0x010ec7f0]
    let x1 = x4; // 00dae5a7: MOVAPS XMM1,XMM4
    let x1 = shufps(x1, x4, 0x55); // 00dae5aa: SHUFPS XMM1,XMM4,0x55
    let x2 = x4; // 00dae5ae: MOVAPS XMM2,XMM4
    let x2 = addss(x2, x1); // 00dae5b1: ADDSS XMM2,XMM1
    let x1 = v_40; // 00dae5b5: MOVAPS XMM1,xmmword ptr [ESP + 0x40]
    let x4 = divss(x4, x2); // 00dae5ba: DIVSS XMM4,XMM2
    let x4 = shufps(x4, x4, 0x0); // 00dae5be: SHUFPS XMM4,XMM4,0x0
    let x3 = subps(x3, x4); // 00dae5c2: SUBPS XMM3,XMM4
    let x3 = mulps(x3, v_20); // 00dae5c5: MULPS XMM3,xmmword ptr [ESP + 0x20]
    let x1 = mulps(x1, x4); // 00dae5ca: MULPS XMM1,XMM4
    let x3 = addps(x3, x1); // 00dae5cd: ADDPS XMM3,XMM1
    let x2 = x0; // 00dae5d0: MOVAPS XMM2,XMM0
    let x2 = subps(x2, x3); // 00dae5d3: SUBPS XMM2,XMM3

    Closest { x0, x2, x7, eax: 0 }
}
fn case_three_one(e: &Engine, edi: u32, esi: u32) -> Closest {
    let edx = u32::from(e.mem.u8(edi.wrapping_add(0x6))); // 00daea68: MOVZX EDX,byte ptr [EDI + 0x6]
    let eax = u32::from(e.mem.u8(edi.wrapping_add(0x4))); // 00daea6c: MOVZX EAX,byte ptr [EDI + 0x4]
    let ecx = u32::from(e.mem.u8(edi.wrapping_add(0x5))); // 00daea70: MOVZX ECX,byte ptr [EDI + 0x5]
    let x3 = load_vec(e, eax.wrapping_add(esi)); // 00daea74: MOVAPS XMM3,xmmword ptr [EAX + ESI*0x1]
    let x6 = load_vec(e, edx.wrapping_add(esi)); // 00daea78: MOVAPS XMM6,xmmword ptr [EDX + ESI*0x1]
    let x4 = load_vec(e, ecx.wrapping_add(esi)); // 00daea7c: MOVAPS XMM4,xmmword ptr [ECX + ESI*0x1]
    let x1 = x3; // 00daea80: MOVAPS XMM1,XMM3
    let x1 = subps(x1, x6); // 00daea83: SUBPS XMM1,XMM6
    let v_a0 = x3; // 00daea86: MOVAPS xmmword ptr [ESP + 0xa0],XMM3
    let x2 = x3; // 00daea8e: MOVAPS XMM2,XMM3
    let x0 = x6; // 00daea91: MOVAPS XMM0,XMM6
    let x0 = subps(x0, x4); // 00daea94: SUBPS XMM0,XMM4
    let ebx = u32::from(e.mem.u8(edi.wrapping_add(0x7))); // 00daea97: MOVZX EBX,byte ptr [EDI + 0x7]
    let x5 = load_vec(e, ebx.wrapping_add(esi)); // 00daea9b: MOVAPS XMM5,xmmword ptr [EBX + ESI*0x1]
    let v_b0 = x6; // 00daeaa1: MOVAPS xmmword ptr [ESP + 0xb0],XMM6
    let x6 = x0; // 00daeaa9: MOVAPS XMM6,XMM0
    let x6 = shufps(x6, x0, 0xd2); // 00daeaac: SHUFPS XMM6,XMM0,0xd2
    let x0 = shufps(x0, x0, 0xc9); // 00daeab0: SHUFPS XMM0,XMM0,0xc9
    let v_40 = x0; // 00daeab8: MOVAPS xmmword ptr [ESP + 0x40],XMM0
    let v_60 = x4; // 00daeabd: MOVAPS xmmword ptr [ESP + 0x60],XMM4
    let x4 = subps(x4, x3); // 00daeac2: SUBPS XMM4,XMM3
    let x3 = x1; // 00daeac5: MOVAPS XMM3,XMM1
    let x3 = shufps(x3, x1, 0xc9); // 00daeac8: SHUFPS XMM3,XMM1,0xc9
    let x1 = shufps(x1, x1, 0xd2); // 00daeacc: SHUFPS XMM1,XMM1,0xd2
    let x7 = x1; // 00daead0: MOVAPS XMM7,XMM1
    let x1 = x0; // 00daead3: MOVAPS XMM1,XMM0
    let x1 = mulps(x1, x7); // 00daead6: MULPS XMM1,XMM7
    let v_c0 = x3; // 00daead9: MOVAPS xmmword ptr [ESP + 0xc0],XMM3
    let v_20 = x6; // 00daeae1: MOVAPS xmmword ptr [ESP + 0x20],XMM6
    let x6 = mulps(x6, x3); // 00daeae6: MULPS XMM6,XMM3
    let x1 = subps(x1, x6); // 00daeae9: SUBPS XMM1,XMM6
    let x0 = x1; // 00daeaec: MOVAPS XMM0,XMM1
    let x0 = mulps(x0, x1); // 00daeaef: MULPS XMM0,XMM1
    let x3 = x0; // 00daeaf2: MOVAPS XMM3,XMM0
    let x3 = shufps(x3, x0, 0x55); // 00daeaf5: SHUFPS XMM3,XMM0,0x55
    let x3 = addss(x3, x0); // 00daeaf9: ADDSS XMM3,XMM0
    let x0 = shufps(x0, x0, 0xaa); // 00daeafd: SHUFPS XMM0,XMM0,0xaa
    let x0 = addss(x0, x3); // 00daeb01: ADDSS XMM0,XMM3
    let x3 = x0; // 00daeb05: MOVAPS XMM3,XMM0
    let x3 = rsqrtss(x3, x3); // 00daeb08: RSQRTSS XMM3,XMM3
    let x6 = x3; // 00daeb0c: MOVAPS XMM6,XMM3
    let x3 = scalar_vec(e, 0x01011d78); // 00daeb0f: MOVSS XMM3,dword ptr [0x01011d78]
    let v_50 = x7; // 00daeb17: MOVAPS xmmword ptr [ESP + 0x50],XMM7
    let x7 = x3; // 00daeb1c: MOVAPS XMM7,XMM3
    let x3 = x0; // 00daeb1f: MOVAPS XMM3,XMM0
    let x0 = mulss(x0, x6); // 00daeb22: MULSS XMM0,XMM6
    let x0 = mulss(x0, x6); // 00daeb26: MULSS XMM0,XMM6
    let v_30 = x6; // 00daeb2a: MOVAPS xmmword ptr [ESP + 0x30],XMM6
    let x6 = scalar_vec(e, 0x01017718); // 00daeb2f: MOVSS XMM6,dword ptr [0x01017718]
    let x6 = subss(x6, x0); // 00daeb37: SUBSS XMM6,XMM0
    let x0 = scalar_vec(e, 0x01016248); // 00daeb3b: MOVSS XMM0,dword ptr [0x01016248]
    let x0 = mulss(x0, [v_30[0], 0.0, 0.0, 0.0]); // 00daeb43: MULSS XMM0,dword ptr [ESP + 0x30]
    let x3 = cmpeqss(x3, x7); // 00daeb49: CMPEQSS XMM3,XMM7
    let x0 = mulss(x0, x6); // 00daeb4e: MULSS XMM0,XMM6
    let x3 = andnps(x3, x0); // 00daeb52: ANDNPS XMM3,XMM0
    let x6 = x5; // 00daeb55: MOVAPS XMM6,XMM5
    let x6 = subps(x6, v_b0); // 00daeb58: SUBPS XMM6,xmmword ptr [ESP + 0xb0]
    let x0 = x5; // 00daeb60: MOVAPS XMM0,XMM5
    let x0 = subps(x0, v_a0); // 00daeb63: SUBPS XMM0,xmmword ptr [ESP + 0xa0]
    let v_f0 = x5; // 00daeb6b: MOVAPS xmmword ptr [ESP + 0xf0],XMM5
    let x2 = subps(x2, x5); // 00daeb73: SUBPS XMM2,XMM5
    let x3 = shufps(x3, x3, 0x0); // 00daeb78: SHUFPS XMM3,XMM3,0x0
    let x3 = mulps(x3, x1); // 00daeb7c: MULPS XMM3,XMM1
    let x1 = x5; // 00daeb7f: MOVAPS XMM1,XMM5
    let x1 = subps(x1, v_60); // 00daeb82: SUBPS XMM1,xmmword ptr [ESP + 0x60]
    let x5 = x1; // 00daeb87: MOVAPS XMM5,XMM1
    let x5 = shufps(x5, x1, 0xd2); // 00daeb8a: SHUFPS XMM5,XMM1,0xd2
    let x5 = mulps(x5, v_40); // 00daeb8e: MULPS XMM5,xmmword ptr [ESP + 0x40]
    let x1 = shufps(x1, x1, 0xc9); // 00daeb93: SHUFPS XMM1,XMM1,0xc9
    let x1 = mulps(x1, v_20); // 00daeb97: MULPS XMM1,xmmword ptr [ESP + 0x20]
    let x1 = subps(x1, x5); // 00daeb9c: SUBPS XMM1,XMM5
    let x5 = x6; // 00daeb9f: MOVAPS XMM5,XMM6
    let x5 = shufps(x5, x6, 0xc9); // 00daeba2: SHUFPS XMM5,XMM6,0xc9
    let x5 = mulps(x5, v_50); // 00daeba6: MULPS XMM5,xmmword ptr [ESP + 0x50]
    let x7 = x6; // 00daebab: MOVAPS XMM7,XMM6
    let x1 = mulps(x1, x3); // 00daebae: MULPS XMM1,XMM3
    let x7 = shufps(x7, x6, 0xd2); // 00daebb1: SHUFPS XMM7,XMM6,0xd2
    let x7 = mulps(x7, v_c0); // 00daebb5: MULPS XMM7,xmmword ptr [ESP + 0xc0]
    let x6 = x4; // 00daebbd: MOVAPS XMM6,XMM4
    let x6 = shufps(x6, x4, 0xc9); // 00daebc0: SHUFPS XMM6,XMM4,0xc9
    let x5 = subps(x5, x7); // 00daebc4: SUBPS XMM5,XMM7
    let x7 = x0; // 00daebc7: MOVAPS XMM7,XMM0
    let x7 = shufps(x7, x0, 0xd2); // 00daebca: SHUFPS XMM7,XMM0,0xd2
    let x0 = shufps(x0, x0, 0xc9); // 00daebce: SHUFPS XMM0,XMM0,0xc9
    let x6 = mulps(x6, x7); // 00daebd2: MULPS XMM6,XMM7
    let x4 = shufps(x4, x4, 0xd2); // 00daebd5: SHUFPS XMM4,XMM4,0xd2
    let x4 = mulps(x4, x0); // 00daebd9: MULPS XMM4,XMM0
    let x0 = load_vec(e, esi.wrapping_add(0x100)); // 00daebdc: MOVAPS XMM0,xmmword ptr [ESI + 0x100]
    let x4 = subps(x4, x6); // 00daebe3: SUBPS XMM4,XMM6
    let x0 = mulps(x0, x3); // 00daebe6: MULPS XMM0,XMM3
    let v_c0 = x0; // 00daebe9: MOVAPS xmmword ptr [ESP + 0xc0],XMM0
    let x5 = mulps(x5, x3); // 00daebf1: MULPS XMM5,XMM3
    let x6 = x1; // 00daebf4: MOVAPS XMM6,XMM1
    let x6 = shufps(x6, x5, 0x44); // 00daebf7: SHUFPS XMM6,XMM5,0x44
    let v_30 = x6; // 00daebfb: MOVAPS xmmword ptr [ESP + 0x30],XMM6
    let x4 = mulps(x4, x3); // 00daec00: MULPS XMM4,XMM3
    let x6 = x4; // 00daec03: MOVAPS XMM6,XMM4
    let x4 = shufps(x4, v_c0, 0xee); // 00daec06: SHUFPS XMM4,xmmword ptr [ESP + 0xc0],0xee
    let x6 = shufps(x6, x0, 0x44); // 00daec0f: SHUFPS XMM6,XMM0,0x44
    let v_60 = x6; // 00daec13: MOVAPS xmmword ptr [ESP + 0x60],XMM6
    let x0 = x3; // 00daec18: MOVAPS XMM0,XMM3
    let x0 = mulps(x0, x2); // 00daec1b: MULPS XMM0,XMM2
    let x6 = x0; // 00daec1e: MOVAPS XMM6,XMM0
    let x6 = shufps(x6, x0, 0x55); // 00daec21: SHUFPS XMM6,XMM0,0x55
    let x6 = addss(x6, x0); // 00daec25: ADDSS XMM6,XMM0
    let x0 = shufps(x0, x0, 0xaa); // 00daec29: SHUFPS XMM0,XMM0,0xaa
    let x0 = addss(x0, x6); // 00daec2d: ADDSS XMM0,XMM6
    let x0 = shufps(x0, x0, 0x0); // 00daec31: SHUFPS XMM0,XMM0,0x0
    let x0 = mulps(x0, x3); // 00daec35: MULPS XMM0,XMM3
    let x0 = addps(x0, v_f0); // 00daec38: ADDPS XMM0,xmmword ptr [ESP + 0xf0]
    let x1 = shufps(x1, x5, 0xee); // 00daec40: SHUFPS XMM1,XMM5,0xee
    let (x7, eax) = quad_tail(e, x1, x3, x4, v_30, v_60);
    Closest { x0, x2, x7, eax }
}
fn case_two_one(e: &Engine, edi: u32, esi: u32) -> Closest {
    let ecx = u32::from(e.mem.u8(edi.wrapping_add(0x5))); // 00dae76e: MOVZX ECX,byte ptr [EDI + 0x5]
    let eax = u32::from(e.mem.u8(edi.wrapping_add(0x4))); // 00dae772: MOVZX EAX,byte ptr [EDI + 0x4]
    let edx = u32::from(e.mem.u8(edi.wrapping_add(0x6))); // 00dae776: MOVZX EDX,byte ptr [EDI + 0x6]
    let x3 = load_vec(e, eax.wrapping_add(esi)); // 00dae77a: MOVAPS XMM3,xmmword ptr [EAX + ESI*0x1]
    let x4 = load_vec(e, ecx.wrapping_add(esi)); // 00dae77e: MOVAPS XMM4,xmmword ptr [ECX + ESI*0x1]
    let v_50 = x3; // 00dae782: MOVAPS xmmword ptr [ESP + 0x50],XMM3
    let x1 = x4; // 00dae787: MOVAPS XMM1,XMM4
    let x1 = subps(x1, x3); // 00dae78a: SUBPS XMM1,XMM3
    let x3 = load_vec(e, edx.wrapping_add(esi)); // 00dae78d: MOVAPS XMM3,xmmword ptr [EDX + ESI*0x1]
    let v_40 = x3; // 00dae791: MOVAPS xmmword ptr [ESP + 0x40],XMM3
    let v_30 = x4; // 00dae79a: MOVAPS xmmword ptr [ESP + 0x30],XMM4
    let x4 = subps(x4, x3); // 00dae79f: SUBPS XMM4,XMM3
    let x3 = x4; // 00dae7a4: MOVAPS XMM3,XMM4
    let x3 = shufps(x3, x4, 0xc9); // 00dae7a7: SHUFPS XMM3,XMM4,0xc9
    let x5 = x1; // 00dae7ab: MOVAPS XMM5,XMM1
    let x5 = shufps(x5, x1, 0xd2); // 00dae7ae: SHUFPS XMM5,XMM1,0xd2
    let x3 = mulps(x3, x5); // 00dae7b2: MULPS XMM3,XMM5
    let x5 = x4; // 00dae7b5: MOVAPS XMM5,XMM4
    let x5 = shufps(x5, x4, 0xd2); // 00dae7b8: SHUFPS XMM5,XMM4,0xd2
    let x6 = x1; // 00dae7bc: MOVAPS XMM6,XMM1
    let x6 = shufps(x6, x1, 0xc9); // 00dae7bf: SHUFPS XMM6,XMM1,0xc9
    let x5 = mulps(x5, x6); // 00dae7c3: MULPS XMM5,XMM6
    let x5 = subps(x5, x3); // 00dae7c6: SUBPS XMM5,XMM3
    let x3 = v_40; // 00dae7c9: MOVAPS XMM3,xmmword ptr [ESP + 0x40]
    let x3 = subps(x3, v_50); // 00dae7ce: SUBPS XMM3,xmmword ptr [ESP + 0x50]
    let x3 = mulps(x3, x1); // 00dae7d3: MULPS XMM3,XMM1
    let x5 = mulps(x5, x5); // 00dae7d6: MULPS XMM5,XMM5
    let v_20 = x5; // 00dae7d9: MOVAPS xmmword ptr [ESP + 0x20],XMM5
    let x4 = mulps(x4, x1); // 00dae7de: MULPS XMM4,XMM1
    let x7 = load_vec(e, esi.wrapping_add(0x100)); // 00dae7e1: MOVAPS XMM7,xmmword ptr [ESI + 0x100]
    let x5 = x4; // 00dae7e8: MOVAPS XMM5,XMM4
    let x5 = unpcklps(x5, x3); // 00dae7eb: UNPCKLPS XMM5,XMM3
    let x4 = unpckhps(x4, x3); // 00dae7ee: UNPCKHPS XMM4,XMM3
    let x3 = v_20; // 00dae7f1: MOVAPS XMM3,xmmword ptr [ESP + 0x20]
    let x6 = x5; // 00dae7f6: MOVAPS XMM6,XMM5
    let x6 = movlhps(x6, x3); // 00dae7f9: MOVLHPS XMM6,XMM3
    let x3 = x6; // 00dae7fc: MOVAPS XMM3,XMM6
    let x3 = movhlps(x3, x5); // 00dae7ff: MOVHLPS XMM3,XMM5
    let x5 = v_20; // 00dae802: MOVAPS XMM5,xmmword ptr [ESP + 0x20]
    let x3 = shufps(x3, x5, 0xd4); // 00dae807: SHUFPS XMM3,XMM5,0xd4
    let x4 = shufps(x4, x5, 0xe4); // 00dae80b: SHUFPS XMM4,XMM5,0xe4
    let x3 = addps(x3, x6); // 00dae80f: ADDPS XMM3,XMM6
    let x1 = mulps(x1, x1); // 00dae812: MULPS XMM1,XMM1
    let x4 = addps(x4, x3); // 00dae815: ADDPS XMM4,XMM3
    let x3 = x1; // 00dae818: MOVAPS XMM3,XMM1
    let v_e0 = x4; // 00dae81b: MOVAPS xmmword ptr [ESP + 0xe0],XMM4
    let l4 = x87_load32(v_e0[3].to_bits());
    let limit = x87_load32(e.mem.u32(esi.wrapping_add(0x11c)));
    let x3 = shufps(x3, x1, 0x55); // 00dae830: SHUFPS XMM3,XMM1,0x55
    let x5 = x1; // 00dae834: MOVAPS XMM5,XMM1
    let x3 = addss(x3, x1); // 00dae837: ADDSS XMM3,XMM1
    let x5 = shufps(x5, x1, 0xaa); // 00dae83b: SHUFPS XMM5,XMM1,0xaa
    let x5 = addss(x5, x3); // 00dae83f: ADDSS XMM5,XMM3
    let d_80 = x5[0].to_bits(); // 00dae843: MOVSS dword ptr [ESP + 0x80],XMM5
    let product = rounded(limit * x87_m32(d_80));
    if st0_below(product, l4) {
        return Closest::rejected();
    }
    let x1 = x4; // 00dae860: MOVAPS XMM1,XMM4
    let x1 = cmpltps(x1, [0.0; 4]); // 00dae863: CMPLTPS XMM1,xmmword ptr [ESP + 0x90]
    let eax = movmskps(x1); // 00dae86c: MOVMSKPS EAX,XMM1
    if eax & 3 != 0 {
        return Closest::rejected();
    }
    let x0 = x4; // 00dae877: MOVAPS XMM0,XMM4
    let x0 = shufps(x0, x4, 0x55); // 00dae87a: SHUFPS XMM0,XMM4,0x55
    let x1 = x4; // 00dae87e: MOVAPS XMM1,XMM4
    let x1 = addss(x1, x0); // 00dae881: ADDSS XMM1,XMM0
    let x0 = load_vec(e, 0x010ec7f0); // 00dae885: MOVAPS XMM0,xmmword ptr [0x010ec7f0]
    let x4 = divss(x4, x1); // 00dae88c: DIVSS XMM4,XMM1
    let x4 = shufps(x4, x4, 0x0); // 00dae890: SHUFPS XMM4,XMM4,0x0
    let x0 = subps(x0, x4); // 00dae894: SUBPS XMM0,XMM4
    let x0 = mulps(x0, v_30); // 00dae897: MULPS XMM0,xmmword ptr [ESP + 0x30]
    let x4 = mulps(x4, v_50); // 00dae89c: MULPS XMM4,xmmword ptr [ESP + 0x50]
    let x0 = addps(x0, x4); // 00dae8a1: ADDPS XMM0,XMM4
    let x2 = x0; // 00dae8a4: MOVAPS XMM2,XMM0
    let x2 = subps(x2, v_40); // 00dae8a7: SUBPS XMM2,xmmword ptr [ESP + 0x40]

    Closest { x0, x2, x7, eax: 0 }
}
fn case_two_two(e: &Engine, edi: u32, esi: u32) -> Closest {
    let ecx = u32::from(e.mem.u8(edi.wrapping_add(0x5))); // 00dae8b3: MOVZX ECX,byte ptr [EDI + 0x5]
    let ebx = u32::from(e.mem.u8(edi.wrapping_add(0x7))); // 00dae8b7: MOVZX EBX,byte ptr [EDI + 0x7]
    let edx = u32::from(e.mem.u8(edi.wrapping_add(0x6))); // 00dae8bb: MOVZX EDX,byte ptr [EDI + 0x6]
    let eax = u32::from(e.mem.u8(edi.wrapping_add(0x4))); // 00dae8bf: MOVZX EAX,byte ptr [EDI + 0x4]
    let x4 = load_vec(e, ecx.wrapping_add(esi)); // 00dae8c3: MOVAPS XMM4,xmmword ptr [ECX + ESI*0x1]
    let x7 = load_vec(e, ebx.wrapping_add(esi)); // 00dae8c7: MOVAPS XMM7,xmmword ptr [EBX + ESI*0x1]
    let x5 = load_vec(e, edx.wrapping_add(esi)); // 00dae8cb: MOVAPS XMM5,xmmword ptr [EDX + ESI*0x1]
    let x6 = load_vec(e, eax.wrapping_add(esi)); // 00dae8cf: MOVAPS XMM6,xmmword ptr [EAX + ESI*0x1]
    let x1 = x4; // 00dae8d3: MOVAPS XMM1,XMM4
    let x1 = subps(x1, x6); // 00dae8d6: SUBPS XMM1,XMM6
    let v_a0 = x4; // 00dae8d9: MOVAPS xmmword ptr [ESP + 0xa0],XMM4
    let x4 = subps(x4, x7); // 00dae8e1: SUBPS XMM4,XMM7
    let v_d0 = x4; // 00dae8e4: MOVAPS xmmword ptr [ESP + 0xd0],XMM4
    let v_40 = x5; // 00dae8ec: MOVAPS xmmword ptr [ESP + 0x40],XMM5
    let x3 = x7; // 00dae8f5: MOVAPS XMM3,XMM7
    let x3 = subps(x3, x5); // 00dae8f8: SUBPS XMM3,XMM5
    let x4 = x3; // 00dae8fb: MOVAPS XMM4,XMM3
    let x4 = shufps(x4, x3, 0xc9); // 00dae8fe: SHUFPS XMM4,XMM3,0xc9
    let x3 = shufps(x3, x3, 0xd2); // 00dae902: SHUFPS XMM3,XMM3,0xd2
    let v_20 = x7; // 00dae90a: MOVAPS xmmword ptr [ESP + 0x20],XMM7
    let x7 = x1; // 00dae90f: MOVAPS XMM7,XMM1
    let x7 = shufps(x7, x1, 0xd2); // 00dae912: SHUFPS XMM7,XMM1,0xd2
    let x1 = shufps(x1, x1, 0xc9); // 00dae916: SHUFPS XMM1,XMM1,0xc9
    let v_b0 = x6; // 00dae91a: MOVAPS xmmword ptr [ESP + 0xb0],XMM6
    let x6 = subps(x6, x5); // 00dae922: SUBPS XMM6,XMM5
    let x5 = x3; // 00dae925: MOVAPS XMM5,XMM3
    let x3 = x1; // 00dae928: MOVAPS XMM3,XMM1
    let x1 = mulps(x1, x5); // 00dae92b: MULPS XMM1,XMM5
    let v_30 = x5; // 00dae92e: MOVAPS xmmword ptr [ESP + 0x30],XMM5
    let v_60 = x4; // 00dae933: MOVAPS xmmword ptr [ESP + 0x60],XMM4
    let x5 = x7; // 00dae938: MOVAPS XMM5,XMM7
    let x5 = mulps(x5, x4); // 00dae93b: MULPS XMM5,XMM4
    let x1 = subps(x1, x5); // 00dae93e: SUBPS XMM1,XMM5
    let x5 = x1; // 00dae941: MOVAPS XMM5,XMM1
    let x5 = shufps(x5, x1, 0xc9); // 00dae944: SHUFPS XMM5,XMM1,0xc9
    let x1 = shufps(x1, x1, 0xd2); // 00dae948: SHUFPS XMM1,XMM1,0xd2
    let x4 = x1; // 00dae94c: MOVAPS XMM4,XMM1
    let x1 = mulps(x1, v_60); // 00dae94f: MULPS XMM1,xmmword ptr [ESP + 0x60]
    let x4 = mulps(x4, x3); // 00dae954: MULPS XMM4,XMM3
    let x3 = x5; // 00dae957: MOVAPS XMM3,XMM5
    let x5 = mulps(x5, v_30); // 00dae95a: MULPS XMM5,xmmword ptr [ESP + 0x30]
    let x1 = subps(x1, x5); // 00dae95f: SUBPS XMM1,XMM5
    let x3 = mulps(x3, x7); // 00dae962: MULPS XMM3,XMM7
    let x4 = subps(x4, x3); // 00dae965: SUBPS XMM4,XMM3
    let x3 = v_d0; // 00dae968: MOVAPS XMM3,xmmword ptr [ESP + 0xd0]
    let x5 = x1; // 00dae970: MOVAPS XMM5,XMM1
    let x1 = load_vec(e, esi.wrapping_add(0x100)); // 00dae973: MOVAPS XMM1,xmmword ptr [ESI + 0x100]
    let v_130 = x1; // 00dae97a: MOVAPS xmmword ptr [ESP + 0x130],XMM1
    let x1 = x5; // 00dae982: MOVAPS XMM1,XMM5
    let x5 = mulps(x5, x3); // 00dae985: MULPS XMM5,XMM3
    let x1 = mulps(x1, x6); // 00dae988: MULPS XMM1,XMM6
    let x7 = x4; // 00dae98b: MOVAPS XMM7,XMM4
    let x4 = mulps(x4, x3); // 00dae98e: MULPS XMM4,XMM3
    let x7 = mulps(x7, x6); // 00dae991: MULPS XMM7,XMM6
    let x6 = x5; // 00dae994: MOVAPS XMM6,XMM5
    let x5 = x1; // 00dae997: MOVAPS XMM5,XMM1
    let x3 = x6; // 00dae99a: MOVAPS XMM3,XMM6
    let x3 = shufps(x3, x4, 0x44); // 00dae99d: SHUFPS XMM3,XMM4,0x44
    let x6 = shufps(x6, x4, 0xee); // 00dae9a1: SHUFPS XMM6,XMM4,0xee
    let x5 = shufps(x5, x7, 0x44); // 00dae9a5: SHUFPS XMM5,XMM7,0x44
    let x4 = x5; // 00dae9a9: MOVAPS XMM4,XMM5
    let x4 = shufps(x4, x3, 0xdd); // 00dae9ac: SHUFPS XMM4,XMM3,0xdd
    let x5 = shufps(x5, x3, 0x88); // 00dae9b0: SHUFPS XMM5,XMM3,0x88
    let x1 = shufps(x1, x7, 0xee); // 00dae9b4: SHUFPS XMM1,XMM7,0xee
    let x1 = shufps(x1, x6, 0x88); // 00dae9b8: SHUFPS XMM1,XMM6,0x88
    let x4 = addps(x4, x5); // 00dae9bc: ADDPS XMM4,XMM5
    let x1 = addps(x1, x4); // 00dae9bf: ADDPS XMM1,XMM4
    let x3 = x1; // 00dae9c2: MOVAPS XMM3,XMM1
    let x3 = cmpltps(x3, [0.0; 4]); // 00dae9c5: CMPLTPS XMM3,xmmword ptr [ESP + 0x90]
    let eax = movmskps(x3); // 00dae9ce: MOVMSKPS EAX,XMM3
    if eax != 3 && eax != 0xc {
        return Closest::rejected();
    }
    let x3 = load_vec(e, 0x010ec7f0); // 00dae9ed: MOVAPS XMM3,xmmword ptr [0x010ec7f0]
    let x7 = v_130; // 00dae9f4: MOVAPS XMM7,xmmword ptr [ESP + 0x130]
    let x0 = x1; // 00dae9fc: MOVAPS XMM0,XMM1
    let x0 = shufps(x0, x1, 0xaa); // 00dae9ff: SHUFPS XMM0,XMM1,0xaa
    let x2 = x1; // 00daea03: MOVAPS XMM2,XMM1
    let x2 = subss(x2, x0); // 00daea06: SUBSS XMM2,XMM0
    let x0 = x1; // 00daea0a: MOVAPS XMM0,XMM1
    let x0 = divss(x0, x2); // 00daea0d: DIVSS XMM0,XMM2
    let x0 = shufps(x0, x0, 0x0); // 00daea11: SHUFPS XMM0,XMM0,0x0
    let x2 = x0; // 00daea15: MOVAPS XMM2,XMM0
    let x0 = x3; // 00daea18: MOVAPS XMM0,XMM3
    let x0 = subps(x0, x2); // 00daea1b: SUBPS XMM0,XMM2
    let x2 = mulps(x2, v_a0); // 00daea1e: MULPS XMM2,xmmword ptr [ESP + 0xa0]
    let x0 = mulps(x0, v_b0); // 00daea26: MULPS XMM0,xmmword ptr [ESP + 0xb0]
    let x0 = addps(x0, x2); // 00daea2e: ADDPS XMM0,XMM2
    let x2 = x1; // 00daea31: MOVAPS XMM2,XMM1
    let x2 = shufps(x2, x1, 0x55); // 00daea34: SHUFPS XMM2,XMM1,0x55
    let x4 = x2; // 00daea38: MOVAPS XMM4,XMM2
    let x1 = shufps(x1, x1, 0xff); // 00daea3b: SHUFPS XMM1,XMM1,0xff
    let x4 = subss(x4, x1); // 00daea3f: SUBSS XMM4,XMM1
    let x2 = divss(x2, x4); // 00daea43: DIVSS XMM2,XMM4
    let x2 = shufps(x2, x2, 0x0); // 00daea47: SHUFPS XMM2,XMM2,0x0
    let x3 = subps(x3, x2); // 00daea4b: SUBPS XMM3,XMM2
    let x2 = mulps(x2, v_20); // 00daea4e: MULPS XMM2,xmmword ptr [ESP + 0x20]
    let x3 = mulps(x3, v_40); // 00daea53: MULPS XMM3,xmmword ptr [ESP + 0x40]
    let x3 = addps(x3, x2); // 00daea58: ADDPS XMM3,XMM2
    let x2 = x0; // 00daea5b: MOVAPS XMM2,XMM0
    let x2 = subps(x2, x3); // 00daea5e: SUBPS XMM2,XMM3

    Closest { x0, x2, x7, eax: 0 }
}
fn st0_above(st0: f64, operand: f64) -> bool {
    fcom_status(st0, operand) & 0x41 == 0
}
fn quad_tail(e: &Engine, x1: Vec4, x3: Vec4, x4: Vec4, v_30: Vec4, v_60: Vec4) -> (Vec4, u32) {
    let x5 = v_60;
    let x1 = shufps(x1, x4, 0x88);
    let x4 = v_30;
    let x6 = x4;
    let x4 = shufps(x4, x5, 0x88);
    let x6 = shufps(x6, x5, 0xdd);
    let x6 = addps(x6, x4);
    let x1 = addps(x1, x6);
    let x1 = cmpltps(x1, [0.0; 4]);
    let mask = movmskps(x1);
    let mut x7 = x3;
    if mask & 8 != 0 {
        let signs = load_vec(e, SIGN_BITS);
        x7 = xorps(x3, signs);
    }
    (x7, !mask & 7)
}
fn scalar_vec(e: &Engine, address: u32) -> Vec4 {
    [f32::from_bits(e.mem.u32(address)), 0.0, 0.0, 0.0]
}
fn st0_below(st0: f64, operand: f64) -> bool {
    fcom_status(st0, operand) & 5 == 1
}
const SIGN_BITS: u32 = 0x010c_44d0;

fn addss(dest: Vec4, source: Vec4) -> Vec4 {
    [
        sse_lane(dest[0], source[0], |a, b| a + b),
        dest[1],
        dest[2],
        dest[3],
    ]
}
fn andnps(dest: Vec4, source: Vec4) -> Vec4 {
    let (d, s) = (lane_bits(dest), lane_bits(source));
    from_lane_bits(std::array::from_fn(|lane| !d[lane] & s[lane]))
}
fn from_lane_bits(bits: [u32; 4]) -> Vec4 {
    std::array::from_fn(|lane| f32::from_bits(bits[lane]))
}
fn lane_bits(v: Vec4) -> [u32; 4] {
    std::array::from_fn(|lane| v[lane].to_bits())
}
fn cmpeqss(dest: Vec4, source: Vec4) -> Vec4 {
    let mask = if dest[0] == source[0] { u32::MAX } else { 0 };
    [f32::from_bits(mask), dest[1], dest[2], dest[3]]
}
fn cmpltps(dest: Vec4, source: Vec4) -> Vec4 {
    from_lane_bits(std::array::from_fn(|lane| {
        if dest[lane] < source[lane] {
            u32::MAX
        } else {
            0
        }
    }))
}
fn divss(dest: Vec4, source: Vec4) -> Vec4 {
    [
        sse_lane(dest[0], source[0], |a, b| a / b),
        dest[1],
        dest[2],
        dest[3],
    ]
}
fn fcom_status(st0: f64, operand: f64) -> u8 {
    match st0.partial_cmp(&operand) {
        Some(std::cmp::Ordering::Greater) => 0x00,
        Some(std::cmp::Ordering::Less) => 0x01,
        Some(std::cmp::Ordering::Equal) => 0x40,
        None => 0x45,
    }
}

fn movhlps(dest: Vec4, source: Vec4) -> Vec4 {
    [source[2], source[3], dest[2], dest[3]]
}
fn movlhps(dest: Vec4, source: Vec4) -> Vec4 {
    [dest[0], dest[1], source[0], source[1]]
}
fn movmskps(v: Vec4) -> u32 {
    (0..4).fold(0, |mask, lane| mask | ((v[lane].to_bits() >> 31) << lane))
}

fn mulss(dest: Vec4, source: Vec4) -> Vec4 {
    [
        sse_lane(dest[0], source[0], |a, b| a * b),
        dest[1],
        dest[2],
        dest[3],
    ]
}
fn rsqrtss(dest: Vec4, source: Vec4) -> Vec4 {
    [
        engine_core::estimate::rsqrt(source[0]),
        dest[1],
        dest[2],
        dest[3],
    ]
}
fn shufps(dest: Vec4, source: Vec4, selector: u8) -> Vec4 {
    [
        dest[usize::from(selector & 3)],
        dest[usize::from((selector >> 2) & 3)],
        source[usize::from((selector >> 4) & 3)],
        source[usize::from((selector >> 6) & 3)],
    ]
}

fn subps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a - b))
}
fn subss(dest: Vec4, source: Vec4) -> Vec4 {
    [
        sse_lane(dest[0], source[0], |a, b| a - b),
        dest[1],
        dest[2],
        dest[3],
    ]
}
fn unpckhps(dest: Vec4, source: Vec4) -> Vec4 {
    [dest[2], source[2], dest[3], source[3]]
}
fn unpcklps(dest: Vec4, source: Vec4) -> Vec4 {
    [dest[0], source[0], dest[1], source[1]]
}
fn xorps(dest: Vec4, source: Vec4) -> Vec4 {
    let (d, s) = (lane_bits(dest), lane_bits(source));
    from_lane_bits(std::array::from_fn(|lane| d[lane] ^ s[lane]))
}
// Typed from 00dae3a0
pub fn a_segment_entry_that_passes_writes_its_output_record(
    e: &mut Engine,
    record: u32,
    points: u32,
    start: u32,
    cell: u32,
    object: u32,
) {
    let original = u32::from(e.mem.u8(record + 2));
    let mut count = original;
    let mut index = start;
    if index >= original {
        return;
    }
    let table_start = record + 4 + count * 8;
    let mut table = table_start;
    let mut entry = record + 4 + index * 8;
    loop {
        let out = e.mem.u32(cell);
        let first = u32::from(e.mem.u8(entry));
        let second = u32::from(e.mem.u8(entry + 1));
        let slot = second + 4 * first;
        let case = if slot > 0xd {
            0
        } else {
            [0u8, 7, 7, 7, 7, 1, 2, 3, 7, 4, 5, 7, 7, 6][slot as usize]
        };
        let closest = match case {
            1 => case_one_one(e, entry, points),
            2 => case_one_two(e, entry, points),
            3 => case_one_three(e, entry, points),
            4 => case_two_one(e, entry, points),
            5 => case_two_two(e, entry, points),
            6 => case_three_one(e, entry, points),
            _ => Closest::rejected(),
        };
        let mut kept = false;
        if closest.eax == 0 {
            let depth = x87_load32(e.mem.u32(points + 0x114));
            let product = mulps(closest.x7, closest.x2);
            let sum = addss(shufps(product, product, 0x55), product);
            let total = addss(shufps(product, product, 0xaa), sum);
            let s = x87_load32(total[0].to_bits());
            let gap = store_float(rounded(depth - s));
            let base = x87_load32(e.mem.u32(points + 0x110));
            let gap_vec = [f32::from_bits(gap), 0.0, 0.0, 0.0];
            let both = store_float(rounded(base + x87_m32(e.mem.u32(points + 0x114))));
            let rest = x87_load32(store_float(rounded(s - x87_m32(both))));
            let limit = x87_load32(e.mem.u32(points + 0x118));
            if st0_above(limit, rest) {
                let x2 = mulps(shufps(gap_vec, gap_vec, 0), closest.x7);
                store_vec(e, out + 0x10, closest.x7);
                let x2 = addps(x2, closest.x0);
                store_vec(e, out, x2);
                e.mem.set_u32(out + 0x1c, store_float(rest));
                let id = u32::from(e.mem.u16(entry + 2));
                e.mem.set_u32(out + 0x20, id);
                let moved = e.mem.u32(cell);
                e.mem.set_u32(cell, moved.wrapping_add(0x30));
                kept = true;
            }
        }
        if !kept {
            let id = u32::from(e.mem.u16(entry + 2));
            if id != 0xffff {
                let extra = e.mem.u32(cell + 4);
                e.vcall(object, 0x14, &args![id, extra]);
            }
            let last = e.mem.u32(table - 8);
            index = index.wrapping_sub(1);
            table -= 8;
            e.mem.set_u32(entry, last);
            let last_second = e.mem.u32(table + 4);
            count -= 1;
            e.mem.set_u32(entry + 4, last_second);
            // `SUB EDI,0x8` at 00daed70: the entry pointer steps back with the
            // index, so the entry moved in from the end is looked at next.
            entry = entry.wrapping_sub(8);
        }
        index = index.wrapping_add(1);
        entry += 8;
        if index >= count {
            break;
        }
    }
    if original > count {
        e.mem.set_u8(record + 2, count.to_le_bytes()[0]);
        let mut destination = record + count * 8 + 4;
        let mut remaining =
            (i32::from(e.mem.u8(record + 1)) + i32::from(e.mem.u8(record)) - 1) >> 1;
        if remaining >= 0 {
            let distance = table_start - destination;
            loop {
                let moved = e.mem.u32(destination + distance);
                e.mem.set_u32(destination, moved);
                destination += 4;
                remaining -= 1;
                if remaining < 0 {
                    break;
                }
            }
        }
        e.call(MANIFOLD_REMOVE_POINT, &args![record]);
    }
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}

impl Closest {
    fn rejected() -> Self {
        Closest {
            x0: [0.0; 4],
            x2: [0.0; 4],
            x7: [0.0; 4],
            eax: 1,
        }
    }
}
