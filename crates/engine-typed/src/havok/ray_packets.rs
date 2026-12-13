use crate::havok::{self, FAMILY};
use engine_core::{prelude::*, typed_call};

fn child(e: &mut Engine, tree: u32, key: u16, packed: bool) -> u32 {
    if packed {
        typed_call!(
            FAMILY,
            0x00d9_a4d0,
            havok::scalar::packed_record_address(e, Ptr::new(tree + 28), u32::from(key))
        )
    } else {
        typed_call!(
            FAMILY,
            0x00d1_bb40,
            havok::scalar::indexed_data_address(e, Ptr::new(tree + 28), key)
        )
        .addr()
    }
}
fn copy(e: &mut Engine, to: u32, from: u32, size: u32) {
    for off in (0..size).step_by(4) {
        e.mem.set_u32(to + off, e.mem.u32(from + off));
    }
}
fn intersects(e: &Engine, tree: u32, ray: u32, node: u32, packed: bool) -> bool {
    let mut lo = e.mem.f32(0x01267e30);
    let mut hi = e.mem.f32(0x01012068);
    for axis in 0..3 {
        let j = axis * 4;
        let plane = |side| {
            let bound = if packed {
                f32::from(e.mem.u16(ray + axis * 2 + side * 6))
                    * 32768.0
                    * e.mem.f32(tree + 112 + j)
                    - e.mem.f32(tree + 64 + j)
            } else {
                e.mem.f32(ray + j + side * 16)
            };
            (bound - e.mem.f32(node + j)) * e.mem.f32(node + 16 + j)
        };
        let a = plane(0u32);
        let b = plane(1u32);
        lo = lo.max(a.min(b));
        hi = hi.min(a.max(b));
    }
    lo < hi
}
#[allow(clippy::too_many_arguments)]
fn partition(
    e: &mut Engine,
    packed: bool,
    tree: u32,
    ray: u32,
    subtree: u32,
    nodes: u32,
    collectors: u32,
    chains: u32,
    leaves: u32,
    extra: u32,
    limits: u32,
    indices: u32,
    count: u32,
    room: u32,
    capacity: [u32; 2],
    lists: [u32; 2],
    sizes: [u32; 2],
    rays: [u32; 2],
) {
    for p in sizes {
        e.mem.set_u32(p, 0);
    }
    let offset = if packed { 12 } else { 8 };
    let n = (count as i32).max(0) as u32;
    if e.mem.u16(ray + if packed { 16 } else { 36 }) & 0x8000 != 0 {
        for i in 0..n {
            let id = e.mem.u32(indices + 4 * i);
            if intersects(e, tree, ray, nodes + 32 * id, packed) {
                typed_call!(
                    FAMILY,
                    0x00e2_baa0,
                    havok::scalar::copy_transform_fields(
                        e,
                        Ptr::new(collectors),
                        Ptr::new(leaves + id * 64),
                        extra
                    )
                );
                e.vcall(collectors + offset, 4, &[ray]);
            }
        }
    } else if capacity.iter().all(|v| (*v as i32) >= (count as i32)) && (room as i32) >= 2 && n > 4
    {
        let base = ray + if packed { 12 } else { 32 };
        let right = child(e, tree, e.mem.u16(base + 2), packed);
        let left = child(e, tree, e.mem.u16(base), packed);
        for (dst, src) in rays.into_iter().zip([left, right]) {
            if packed {
                copy(e, dst, src, 20)
            } else {
                typed_call!(FAMILY,0x00d9_a4e0, crate::havok::vector_ops::support_97_the_record_copy_moves_two_vectors_a_word_and_two_halves::the_record_copy_moves_two_vectors_a_word_and_two_halves(e, Ptr::new(dst), src));
            }
        }
        for i in 0..n {
            let id = e.mem.u32(indices + i * 4);
            for j in 0..2 {
                if intersects(e, tree, rays[j], nodes + id * 32, packed) {
                    let len = e.mem.u32(sizes[j]);
                    e.mem.set_u32(lists[j] + len * 4, id);
                    e.mem.set_u32(sizes[j], len + 1);
                }
            }
        }
    } else {
        e.with_stack(0x1400,|e,frame|{
 let f=frame.addr()+0x1290;let mut ids=[0;4];
 for start in (0..n).step_by(4){
 let active=4.min(n-start);
 for lane in 0..active{
 let id=e.mem.u32(indices+4*(start+lane));ids[lane as usize]=id;
 let dst=collectors+lane*128;let src=leaves+id*64;
 typed_call!(FAMILY,0x00e2_baa0,havok::scalar::copy_transform_fields(e,Ptr::new(dst),Ptr::new(src),extra));
 let limit=e.mem.u32(limits+4*id);
 for j in 0..4{e.mem.set_u32(dst+112+j*4,limit);}
 e.mem.set_u32(f+80+lane*4,havok::quiet_bits(limit));
 let chain=if e.mem.u32(src+60)!=0{chains+lane*28}else{0};
 if chain!=0{
 let p=e.mem.u32(src+48);
 for (i,w) in [0x010dbb04,0x3f800000,p,p,e.mem.u32(src+52),0,0].into_iter().enumerate(){e.mem.set_u32(chain+u32::try_from(i).expect("bounded index")*4,w);}
 e.mem.set_u32(0x0126ec04,0x00e2b9b0);
 }
 e.mem.set_u32(dst+96,chain);
 }
 let [a,b,c,d]=ids.map(|id|nodes+id*32);
 typed_call!(FAMILY,0x00e2_baf0, crate::havok::support_search_ops::support_113_transpose_vertex_pairs::transpose_vertex_pairs(e, Ptr::new(f+112), Ptr::new(a), Ptr::new(a+16), Ptr::new(b), Ptr::new(b+16), Ptr::new(c), Ptr::new(c+16), Ptr::new(d), Ptr::new(d+16), e.mem.u32(0x011b3830+4*active)));
 for i in 0..4{let dst=collectors+128*i;e.mem.set_u32(f+64+i*4,if dst==0{0}else{dst+offset});}
 if packed{typed_call!(FAMILY,0x00d1_bfa0, crate::havok::movement_ops::hkaabbtreequeryutils::cast_four_rays_narrow(e, Ptr::new(tree), Ptr::new(ray), Ptr::new(subtree), Ptr::new(f+112), Ptr::new(f+64), Ptr::new(f+80)));}else{typed_call!(FAMILY,0x00d1_ca00, crate::havok::movement_ops::hkaabbtreequeryutils::cast_four_rays_float16(e, Ptr::new(tree), Ptr::new(ray), Ptr::new(subtree), Ptr::new(f+112), Ptr::new(f+64), Ptr::new(f+80)));}
 for i in 0..active{e.mem.set_u32(limits+4*ids[i as usize],havok::quiet_bits(e.mem.u32(collectors+i*128+112)));}
 }
 });
    }
}
fn router(e: &mut Engine) -> u32 {
    typed_call!(FAMILY, 0x00c8_5750, havok::agents::memory_router(e))
}
#[allow(clippy::too_many_arguments)]
fn traverse(
    e: &mut Engine,
    packed: bool,
    tree: u32,
    nodes: u32,
    collectors: u32,
    chains: u32,
    leaves: u32,
    extra: u32,
    count: u32,
) {
    if tree == 0 {
        return;
    }
    e.with_stack(0x1400,|e,frame|{
 let f=frame.addr()+if packed{0xb08}else{0xa80};
 let r=router(e);let limits=e.mem.u32(r);e.mem.set_u32(r,limits+((count*4+127)&!127));
 for i in 0..count{e.mem.set_f32(limits+4*i,1.);}
 for _ in 0..2{typed_call!(FAMILY,0x00e4_e3f0, crate::havok::object_ops::support_116_router_thunk_returns_the_router::router_thunk_returns_the_router(e));}
 let r=router(e);let stack=e.mem.u32(r);e.mem.set_u32(r,stack+if packed{384}else{640});
 let (stride,meta,width,base,temp,ray,sizes,rays)=if packed{(32u32,20u32,20u32,f+168,f+120,f+56,[f+48,f+32],[f+80,f+100])}else{(64,48,40,f+288,f+224,f+176,[f+52,f+60],[f+64,f+112])};
 copy(e,stack,e.mem.u32(tree+16),width);
 e.mem.set_u32(stack+meta,0);e.mem.set_u32(stack+meta+4,0);e.mem.set_u32(stack+meta+8,count);
 let pool=[base,base+1000];let mut live=[count,0];let mut depth=1;
 for i in 0..count{e.mem.set_u32(base+4*i,i);}
 while depth!=0{
 depth-=1;copy(e,temp,stack+stride*depth,stride);copy(e,ray,temp,meta);
 let subtree=e.mem.u32(temp+meta);let side=e.mem.u32(temp+meta+4) as usize;let n=e.mem.u32(temp+meta+8);
 live[side]-=n;
 let lists=[pool[0]+4*live[0],pool[1]+4*live[1]];
 let indices=lists[side];
 if packed{typed_call!(FAMILY,0x00e2_c100, crate::havok::ray_packets::split_packed(e, tree, ray, subtree, nodes, collectors, chains, leaves, extra, limits, indices, n, 10-depth, 250-live[0], 250-live[1], lists[0], sizes[0], lists[1], sizes[1], rays[0], rays[1]));}
 else{typed_call!(FAMILY,0x00e2_bbd0, crate::havok::ray_packets::split_float(e, tree, ray, subtree, nodes, collectors, chains, leaves, extra, limits, indices, n, 10-depth, 250-live[0], 250-live[1], lists[0], sizes[0], lists[1], sizes[1], rays[0], rays[1]));}
 for j in 0..2{
 let amount=e.mem.u32(sizes[j]);if amount==0{continue}
 let record=stack+depth*stride;copy(e,record,rays[j],width);
 let key=e.mem.u16(ray+if packed{14}else{34}+4*u32::try_from(j).expect("bounded index"));
 let address=if j==1&&key==0x7fff{0}else{child(e,tree,key,packed)};
 e.mem.set_u32(record+meta,address);e.mem.set_u32(record+meta+4,u32::try_from(j).expect("bounded index"));e.mem.set_u32(record+meta+8,amount);
 live[j]+=amount;depth+=1;
 }
 }
 for saved in [stack,limits]{let r=router(e);e.mem.set_u32(r,saved);router(e);}
 });
}
// Typed from 00e2bbd0
#[allow(clippy::too_many_arguments)]
pub fn split_float(
    e: &mut Engine,
    tree: u32,
    ray: u32,
    subtree: u32,
    nodes: u32,
    collectors: u32,
    chains: u32,
    leaves: u32,
    extra: u32,
    limits: u32,
    indices: u32,
    count: u32,
    room: u32,
    lc: u32,
    rc: u32,
    left: u32,
    nl: u32,
    right: u32,
    nr: u32,
    a: u32,
    b: u32,
) {
    partition(
        e,
        false,
        tree,
        ray,
        subtree,
        nodes,
        collectors,
        chains,
        leaves,
        extra,
        limits,
        indices,
        count,
        room,
        [lc, rc],
        [left, right],
        [nl, nr],
        [a, b],
    )
}
// Typed from 00e2c100
#[allow(clippy::too_many_arguments)]
pub fn split_packed(
    e: &mut Engine,
    tree: u32,
    ray: u32,
    subtree: u32,
    nodes: u32,
    collectors: u32,
    chains: u32,
    leaves: u32,
    extra: u32,
    limits: u32,
    indices: u32,
    count: u32,
    room: u32,
    lc: u32,
    rc: u32,
    left: u32,
    nl: u32,
    right: u32,
    nr: u32,
    a: u32,
    b: u32,
) {
    partition(
        e,
        true,
        tree,
        ray,
        subtree,
        nodes,
        collectors,
        chains,
        leaves,
        extra,
        limits,
        indices,
        count,
        room,
        [lc, rc],
        [left, right],
        [nl, nr],
        [a, b],
    )
}
// Typed from 00e2c8a0
#[allow(clippy::too_many_arguments)]
pub fn cast_float(
    e: &mut Engine,
    tree: u32,
    nodes: u32,
    collectors: u32,
    chains: u32,
    leaves: u32,
    extra: u32,
    count: u32,
) {
    traverse(
        e, false, tree, nodes, leaves, extra, collectors, chains, count,
    )
}
// Typed from 00e2cc30
#[allow(clippy::too_many_arguments)]
pub fn cast_packed(
    e: &mut Engine,
    tree: u32,
    nodes: u32,
    collectors: u32,
    chains: u32,
    leaves: u32,
    extra: u32,
    count: u32,
) {
    traverse(
        e, true, tree, nodes, leaves, extra, collectors, chains, count,
    )
}
