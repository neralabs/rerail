//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `src_item`.
#[inline(never)]
pub(super) unsafe fn ib3313b0e3ac56ce4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, mut x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 8], x3: &mut [uint32x4_t; 8]) -> [[u8; 64]; 32] {
	let mut x5: u32 = 0;
	let [mut x6, mut x7, mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_24, mut x4_28, mut x4_32, mut x4_36, mut x4_40, mut x4_44, mut x4_48, mut x4_52, mut x4_56, mut x4_60] = [[Z; 8]; 16];
	let mut x4_16 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 64]; 32] = [[0u8; 64]; 32];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 40);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32((x0b).wrapping_add((24u64) as usize) as *const u8, t3, 40);
	let t5 = i6521578ba54439a8(l, lid0, live, t2, t4);
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	x4_0 = ld_u32((t5.as_ptr() as *const u8) as *const u8, t7, 64);
	let t8 = ix_on(live, t6);
	x4_4 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(4) as *const u8, t8, 64);
	let t9 = ix_on(live, t6);
	x4_8 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 64);
	let t10 = ix_on(live, t6);
	x4_12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t10, 64);
	let t11 = ix_on(live, t6);
	x4_16 = ld_u64((t5.as_ptr() as *const u8).wrapping_add(16) as *const u8, t11, 64);
	let t12 = addrs_w(x4_16, live);
	let t13 = ix_on(live, t6);
	x4_24 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(24) as *const u8, t13, 64);
	let t14 = ix_on(live, t6);
	x4_28 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(28) as *const u8, t14, 64);
	let t15 = ix_on(live, t6);
	x4_32 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(32) as *const u8, t15, 64);
	let t16 = ix_on(live, t6);
	x4_36 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(36) as *const u8, t16, 64);
	let t17 = ix_on(live, t6);
	x4_40 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(40) as *const u8, t17, 64);
	let t18 = ix_on(live, t6);
	x4_44 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(44) as *const u8, t18, 64);
	let t19 = ix_on(live, t6);
	x4_48 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(48) as *const u8, t19, 64);
	let t20 = ix_on(live, t6);
	x4_52 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(52) as *const u8, t20, 64);
	let t21 = ix_on(live, t6);
	x4_56 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(56) as *const u8, t21, 64);
	let t22 = ix_on(live, t6);
	x4_60 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(60) as *const u8, t22, 64);
	x5 = 0u32;
	let mut t23 = live;
	loop {
		// Lanes part: each its own rounds.
		let t24 = splat(if true { u32::MAX } else { 0 });
		t23 = and_r(t23, t24);
		if !(any(&t23)) { break; }
		x6 = sub_r(x4_36, x4_32);
		let mut t25 = [[0u8; 64]; 32];
		let t26 = words8(x4_0);
		let t27 = words8(x4_4);
		let t28 = words8(x4_8);
		let t29 = words8(x4_12);
		let t30 = words16(x4_16);
		let t31 = words8(x4_24);
		let t32 = words8(x4_28);
		let t33 = words8(x4_32);
		let t34 = words8(x4_36);
		let t35 = words8(x4_40);
		let t36 = words8(x4_44);
		let t37 = words8(x4_48);
		let t38 = words8(x4_52);
		let t39 = words8(x4_56);
		let t40 = words8(x4_60);
		for j in 0..32 { (t25[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t26[j]); (t25[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t27[j]); (t25[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t28[j]); (t25[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t29[j]); (t25[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned((((t30[32 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8)); (t25[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t31[j]); (t25[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t32[j]); (t25[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t33[j]); (t25[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t34[j]); (t25[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t35[j]); (t25[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t36[j]); (t25[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t37[j]); (t25[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t38[j]); (t25[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t39[j]); (t25[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t40[j]); }
		x7 = ieade5784f75a55bf(l, lid0, t23, (t25.as_ptr() as *const u8), 0u32);
		let t41 = add_r(x6, x7);
		let t42 = clt_r(x1, t41);
		let t43 = ix_on(t23, t0);
		let t44 = ld_u32((x0b).wrapping_add((28u64) as usize) as *const u8, t43, 40);
		let t45 = splat((x5).wrapping_add(1u32));
		let t46 = ceq_r(t45, t44);
		let t47 = orr_r(t42, t46);
		let t48 = and_r(t23, t47);
		if any(&t48) {
			let t49 = cge_r(x1, x6);
			(*x3) = bsl_r(t48, t49, (*x3));
			let mut t50 = [Z; 8];
			let t51 = and_r(t48, (*x3));
			let t52 = bic_r(t48, (*x3));
			if any(&t51) {
				let t53 = i37fe9192d745a96a(l, lid0, t51, x4_16);
				let t54 = add_r(t53, x1);
				let t55 = sub_r(t54, x6);
				let t56 = splat(1u32);
				let t57 = i29bf871469ed5a6c(l, lid0, t51, x4_16, t55, t56);
				let t58: [uint32x4_t; 8] = lo(t57);
				t50 = bsl_r(t51, t58, t50);
			}
			{
				let t59 = add_r(x4_32, x1);
				t50 = bsl_r(t52, t59, t50);
			}
			(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t48, t50, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			let mut t60 = [[0u8; 64]; 32];
			let t61 = words8(x4_0);
			let t62 = words8(x4_4);
			let t63 = words8(x4_8);
			let t64 = words8(x4_12);
			let t65 = words16(x4_16);
			let t66 = words8(x4_24);
			let t67 = words8(x4_28);
			let t68 = words8(x4_32);
			let t69 = words8(x4_36);
			let t70 = words8(x4_40);
			let t71 = words8(x4_44);
			let t72 = words8(x4_48);
			let t73 = words8(x4_52);
			let t74 = words8(x4_56);
			let t75 = words8(x4_60);
			for j in 0..32 { (t60[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t61[j]); (t60[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t62[j]); (t60[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t63[j]); (t60[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t64[j]); (t60[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned((((t65[32 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8)); (t60[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t66[j]); (t60[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t67[j]); (t60[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t68[j]); (t60[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t69[j]); (t60[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t70[j]); (t60[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t71[j]); (t60[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t72[j]); (t60[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t73[j]); (t60[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t74[j]); (t60[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t75[j]); }
			let t76 = words8(t48);
			for j in 0..32 { if t76[j] != 0 { res[j] = (((t60.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
			live = bic_r(live, t48);
		}
		let t77 = and_r(t23, live);
		if any(&t77) {
			let t78 = add_r(x6, x7);
			x1 = sub_r(x1, t78);
			let t79 = ix_on(t77, t0);
			let t80 = ld_u64(x0b as *const u8, t79, 40);
			let t81 = i6521578ba54439a8(l, lid0, t77, t80, x4_40);
			let t82 = ix_on(t77, t6);
			x4_0 = ld_u32((t81.as_ptr() as *const u8) as *const u8, t82, 64);
			let t83 = ix_on(t77, t6);
			x4_4 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(4) as *const u8, t83, 64);
			let t84 = ix_on(t77, t6);
			x4_8 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(8) as *const u8, t84, 64);
			let t85 = ix_on(t77, t6);
			x4_12 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(12) as *const u8, t85, 64);
			let t86 = ix_on(t77, t6);
			x4_16 = ld_u64((t81.as_ptr() as *const u8).wrapping_add(16) as *const u8, t86, 64);
			let t87 = addrs_w(x4_16, t77);
			let t88 = ix_on(t77, t6);
			x4_24 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(24) as *const u8, t88, 64);
			let t89 = ix_on(t77, t6);
			x4_28 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(28) as *const u8, t89, 64);
			let t90 = ix_on(t77, t6);
			x4_32 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(32) as *const u8, t90, 64);
			let t91 = ix_on(t77, t6);
			x4_36 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(36) as *const u8, t91, 64);
			let t92 = ix_on(t77, t6);
			x4_40 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(40) as *const u8, t92, 64);
			let t93 = ix_on(t77, t6);
			x4_44 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(44) as *const u8, t93, 64);
			let t94 = ix_on(t77, t6);
			x4_48 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(48) as *const u8, t94, 64);
			let t95 = ix_on(t77, t6);
			x4_52 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(52) as *const u8, t95, 64);
			let t96 = ix_on(t77, t6);
			x4_56 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(56) as *const u8, t96, 64);
			let t97 = ix_on(t77, t6);
			x4_60 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(60) as *const u8, t97, 64);
		}
		let t98 = and_r(t23, live);
		let t99 = x5;
		x5 = (x5).wrapping_add(1u32);
		t23 = and_r(t23, live);
	}
	res
}

/// `cache_next`.
#[inline(never)]
pub(super) unsafe fn ib3908c25c50cfd4b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(24u32);
	let t1 = add_r(x1, t0);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = add64(x0, cat_w(t2, [Z; 8]));
	x2 = lda_u32(t3, live);
	let t4 = splat(28u32);
	let t5 = add_r(x1, t4);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7 = add64(x0, cat_w(t6, [Z; 8]));
	x3 = lda_u32(t7, live);
	let t8 = splat(32u32);
	let t9 = add_r(x1, t8);
	let t10 = splat(4u32);
	let t11 = mul_r(t10, x2);
	let t12 = splat(7u32);
	let t13 = add_r(t11, t12);
	let t14 = splat(!(7u32));
	let t15 = and_r(t13, t14);
	let t16 = add_r(t9, t15);
	let t17 = splat(8u32);
	let t18 = mul_r(t17, x3);
	res = add_r(t16, t18);
	return res;
}

/// `merge_rowsout_items_inner`.
#[inline(never)]
pub(super) unsafe fn ib402c13a3a9ebc38(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t11 = iaab8b3539e0a85ea(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `merge_xpasses_items_inner`.
#[inline(never)]
pub(super) unsafe fn ib41545ddf9b51c25(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t11 = ide21871ddd86c050(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `consolidate_seal_items_n`.
#[inline(always)]
pub(super) unsafe fn ib41bc70139ba6a39(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `merge_segments_items_inner`.
#[inline(never)]
pub(super) unsafe fn ib46269eaacbd1f4b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t11 = i0cc2aa53abe8e62d(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `k0_put`.
#[inline(never)]
pub(super) unsafe fn ib4accc27c4548351(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32, x2: [uint32x4_t; 16]) {
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8((x0b).wrapping_add((128u64) as usize) as *const u8, t1, 136);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(((x0b).wrapping_add((32u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t3, 136);
	let t5 = splat(4294967295u32);
	let t6 = cne_r(t4, t5);
	let t7 = tst_r(t2, t2);
	let t8 = and_r(t7, t6);
	let t9 = and_r(live, t8);
	if any(&t9) {
		x3 = 0u32;
		let mut t10 = t9;
		loop {
			// Lanes part: each its own rounds.
			let t11 = i31b1213b5ff1af03(l, lid0, t10, x1);
			let t12 = splat(x3);
			let t13 = clt_r(t12, t11);
			t10 = and_r(t10, t13);
			if !(any(&t10)) { break; }
			let t14 = ix_on(t10, t0);
			let t15 = ld_u64(((x0b).wrapping_add((64u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(8u64)) as usize) as *const u8, t14, 136);
			let t16 = ix_on(t10, t0);
			let t17 = ld_u32(((x0b).wrapping_add((32u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t16, 136);
			let t18 = add64(x2, splat64((((x3) as u64)).wrapping_mul(8u64)));
			let t19 = lda_u64(t18, t10);
			id90aa6635912d5e6(l, lid0, t10, t15, t17, x3, t19);
			let t20 = and_r(t10, live);
			let t21 = x3;
			x3 = (x3).wrapping_add(1u32);
		}
		let t22 = ix_on(t9, t0);
		let t23 = ld_u64(((x0b).wrapping_add((64u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(8u64)) as usize) as *const u8, t22, 136);
		let t24 = ix_on(t9, t0);
		let t25 = ld_u32(((x0b).wrapping_add((32u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t24, 136);
		let t26 = ix_on(t9, t0);
		let t27 = ld_u32((x0b).wrapping_add((132u64) as usize) as *const u8, t26, 136);
		i8354c0011105e940(l, lid0, t9, t23, t25, t27);
		let t28 = ix_on(t9, t0);
		let t29 = ld_u32(((x0b).wrapping_add((32u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t28, 136);
		let t30 = t29;
		let t31 = splat(1u32);
		let t32 = add_r(t29, t31);
		let t33 = words8(t0);
		stj_u32(t9, t32, |j| (((x0b).wrapping_add((32u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t33[j] as usize * 136));
	}
	let t34 = ix_on(live, t0);
	let t35 = ld_u32((x0b).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t34, 136);
	let t36 = t35;
	let t37 = splat(1u32);
	let t38 = add_r(t35, t37);
	let t39 = words8(t0);
	stj_u32(live, t38, |j| ((x0b).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t39[j] as usize * 136));
}

/// `consolidate_passes_items_n`.
#[inline(never)]
pub(super) unsafe fn ib4fb92e1473e244a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6_36 = [Z; 8];
	let [mut x8, mut x7_0] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i6a028b45a56b99f1(l, lid0, live, arg0, x1, x2, ((1i32) != 0));
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(((arg0) as usize as u64));
	let t4 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i335cdf2d5e145d93(l, lid0, live, t3, t4);
	let t6 = i07cae3d296f5f096(l, lid0, live, t5, x6_36);
	let t7 = ix_on(live, t1);
	x7_0 = ld_u64((t6.as_ptr() as *const u8) as *const u8, t7, 64);
	let t8 = addrs_w(x7_0, live);
	let t9 = splat64(((arg0) as usize as u64));
	let t10 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t9, t10);
	let t11 = addrs_w(x8, live);
	let t12 = splat(12u32);
	res = ief2a7f47b6ddd250(l, lid0, live, x7_0, t12, x6_36);
	return res;
}

/// `text_it`.
#[inline(never)]
pub(super) unsafe fn ib53200c6c133f469(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [[u8; 40]; 32] {
	let mut x1_28: u32 = 0;
	let mut x1_32: u32 = 0;
	let mut x1_36: u32 = 0;
	let [mut x1_0, mut x1_4, mut x1_8, mut x1_12, mut x1_16, mut x1_20, mut x1_24] = [[Z; 8]; 7];
	let mut live = k;
	let mut res: [[u8; 40]; 32] = [[0u8; 40]; 32];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u32(x0b as *const u8, t1, 32);
	let t2 = ix_on(live, t0);
	x1_4 = ld_u32(x0b.wrapping_add(4) as *const u8, t2, 32);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(8) as *const u8, t3, 32);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(12) as *const u8, t4, 32);
	let t5 = ix_on(live, t0);
	x1_16 = ld_u32(x0b.wrapping_add(16) as *const u8, t5, 32);
	let t6 = ix_on(live, t0);
	x1_20 = ld_u32(x0b.wrapping_add(20) as *const u8, t6, 32);
	let t7 = ix_on(live, t0);
	x1_24 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t7, 32);
	x1_28 = 0u32;
	x1_32 = 0u32;
	x1_36 = 0u32;
	let mut t8 = [[0u8; 40]; 32];
	let t9 = words8(x1_0);
	let t10 = words8(x1_4);
	let t11 = words8(x1_8);
	let t12 = words8(x1_12);
	let t13 = words8(x1_16);
	let t14 = words8(x1_20);
	let t15 = words8(x1_24);
	for j in 0..32 { (t8[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t9[j]); (t8[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t10[j]); (t8[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t11[j]); (t8[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t12[j]); (t8[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t13[j]); (t8[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t14[j]); (t8[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t15[j]); (t8[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x1_28); (t8[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x1_32); (t8[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x1_36); }
	for j in 0..32 { { res[j] = (((t8.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `layer_part_of`.
#[inline(never)]
pub(super) unsafe fn ib5642aabd443d400(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((48u64) as usize) as *const u8, t1, 64);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let mut t5 = [Z; 16];
	let t6 = and_r(live, t4);
	let t7 = bic_r(live, t4);
	{
		let t8 = splat64(((0i64) as u64));
		t5 = bsl_w(t6, t8, t5);
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32((x0b).wrapping_add((48u64) as usize) as *const u8, t9, 64);
		let t11 = i7eaa9147392598ad(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w(t7, t11, t5);
	}
	res = t5;
	return res;
}

/// `order_fences_items_n`.
#[inline(never)]
pub(super) unsafe fn ib6390841013d91ed(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let [mut x6_96, mut x6_120] = [[Z; 8]; 2];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i557b9e2ec4ebb98f(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_96 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(96) as *const u8, t2, 128);
	let t3 = ix_on(live, t1);
	let t4 = ld_u8((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t3, 128);
	x6_120 = tst_r(t4, t4);
	let t5 = splat64(((arg0) as usize as u64));
	let t6 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i335cdf2d5e145d93(l, lid0, live, t5, t6);
	let t7 = addrs_w(x7, live);
	let mut t8 = [Z; 8];
	let t9 = and_r(live, x6_120);
	let t10 = bic_r(live, x6_120);
	{
		let t11 = [Z; 8];
		t8 = bsl_r(t9, t11, t8);
	}
	{
		t8 = bsl_r(t10, x6_96, t8);
	}
	res = t8;
	return res;
}

/// `phase_pscan`.
#[inline(never)]
pub(super) unsafe fn ib65a609eac2f1a1b(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: u32, x3: u32, arg8: *const u8, arg5: *const u8) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x10, mut x11_0, mut x11_4] = [[Z; 8]; 5];
	let mut live = splat(u32::MAX);
	x6 = i8f5c2dc3a8947b95(l, lid0, splat(u32::MAX), x0b, x0i);
	let t0 = [Z; 8];
	x7 = t0;
	x8 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t1 = splat(x8);
		let t2 = clt_r(t1, x6);
		if !(any(&t2)) { break; }
		x9 = x2.wrapping_add(x8);
		let t3 = iota(x9);
		let t4 = clt_r(t3, x6);
		let mut t5 = [Z; 8];
		let t6 = mvn_r(t4);
		if any(&t4) {
			let t7 = iota(x0i);
			let t8 = ix_on(t4, t7);
			let t9 = ld_u64(x0b as *const u8, t8, 64);
			let t10 = ix_on(t4, t7);
			let t11 = ld_u32((x0b).wrapping_add((52u64) as usize) as *const u8, t10, 64);
			let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t13 = add_r(t11, t12);
			let t14: [uint32x4_t; 8] = lo(t13);
			let t15 = add64(t9, cat_w(t14, [Z; 8]));
			let t16 = lda_u32(t15, t4);
			t5 = bsl_r(t4, t16, t5);
		}
		{
			t5 = bsl_r(t6, t0, t5);
		}
		x10 = t5;
		let t17 = i43b6a1ad53b56a4d(l, lid0, splat(u32::MAX), x10, x2, x3, arg8);
		let t18 = iota(0u32);
		x11_0 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t18, 8);
		x11_4 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(4) as *const u8, t18, 8);
		let t19 = clt_r(t3, x6);
		if any(&t19) {
			let t20 = cne_r(x10, t0);
			let t21 = and_r(t19, t20);
			if any(&t21) {
				let t22 = iota(x0i);
				let t23 = ix_on(t21, t22);
				let t24 = ld_u64(x0b as *const u8, t23, 64);
				let t25 = ix_on(t21, t22);
				let t26 = ld_u32((x0b).wrapping_add((56u64) as usize) as *const u8, t25, 64);
				let t27 = add_r(x7, x11_0);
				let t28 = splat(4u32);
				let t29 = mul_r(t28, t27);
				let t30 = add_r(t26, t29);
				let t31: [uint32x4_t; 8] = lo(t30);
				let t32 = add64(t24, cat_w(t31, [Z; 8]));
				sta_u32(t32, t21, t3);
			}
			let t33 = add_r(x7, x11_0);
			let t34 = add_r(t33, x10);
			let t35 = splat(1u32);
			let t36 = sub_r(t34, t35);
			let t37 = iota(x0i);
			let t38 = ix_on(t19, t37);
			let t39 = ld_u64(x0b as *const u8, t38, 64);
			let t40 = ix_on(t19, t37);
			let t41 = ld_u32((x0b).wrapping_add((24u64) as usize) as *const u8, t40, 64);
			let t42: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t43 = add_r(t41, t42);
			let t44: [uint32x4_t; 8] = lo(t43);
			let t45 = add64(t39, cat_w(t44, [Z; 8]));
			sta_u32(t45, t19, t36);
		}
		x7 = add_r(x7, x11_4);
		x8 = (x8).wrapping_add(x3);
	}
	if (((x2) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t46 = iota(x2);
		let t47 = cne_r(t46, t0);
		let t48 = and_r(live, t47);
		{
			live = bic_r(live, t48);
		}
		if any(&live) {
			let t49 = iota(x0i);
			let t50 = ix_on(live, t49);
			let t51 = ld_u64(x0b as *const u8, t50, 64);
			let t52 = ix_on(live, t49);
			let t53 = ld_u32((x0b).wrapping_add((56u64) as usize) as *const u8, t52, 64);
			let t54 = splat(4u32);
			let t55 = mul_r(t54, x7);
			let t56 = add_r(t53, t55);
			let t57: [uint32x4_t; 8] = lo(t56);
			let t58 = add64(t51, cat_w(t57, [Z; 8]));
			sta_u32(t58, live, x6);
			let t59 = ix_on(live, t49);
			let t60 = ld_u64(x0b as *const u8, t59, 64);
			let t61 = add64(t60, splat64(20u64));
			sta_u32(t61, live, x7);
			let t62 = i336ea059f4954a88(l, lid0, live, x1);
			let t63 = i1534d545a4e03154(l, lid0, live, x1, arg5, 1u32, t62, x7);
		}
	}
}

/// `rr_number`.
#[inline(never)]
pub(super) unsafe fn ib660548da04d8878(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [[Z; 8]; 5];
	let [mut x6, mut x7, mut x3_0] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i0517f1dee7f62eee(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(44u32);
	let t2 = cne_r(t0, t1);
	let t3 = and_r(live, t2);
	{
		let t4 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t3, t4, res);
		live = bic_r(live, t3);
	}
	if any(&live) {
		let t5 = i7de19a53f870d677(l, lid0, live, &mut (*x0), x1);
		let t6 = iota(0u32);
		let t7 = ix_on(live, t6);
		x3_0 = ld_u64((t5.as_ptr() as *const u8) as *const u8, t7, 24);
		let t8 = addrs_w(x3_0, live);
		let t9 = ix_on(live, t6);
		x3_8 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 24);
		let t10 = ix_on(live, t6);
		x3_12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t10, 24);
		x4 = x3_8;
		let t11 = clt_r(x4, x3_12);
		let t12: [uint32x4_t; 8] = lo(x4);
		let t13 = add64(x3_0, cat_w(t12, [Z; 8]));
		let t14 = lda_u8(t13, live);
		let t15 = splat(((45i32) as u32));
		let t16 = ceq_r(t14, t15);
		x5 = and_r(t11, t16);
		let t17 = clt_r(x4, x3_12);
		let t18: [uint32x4_t; 8] = lo(x4);
		let t19 = add64(x3_0, cat_w(t18, [Z; 8]));
		let t20 = lda_u8(t19, live);
		let t21 = ceq_r(t20, t15);
		let t22: [uint32x4_t; 8] = lo(x4);
		let t23 = add64(x3_0, cat_w(t22, [Z; 8]));
		let t24 = lda_u8(t23, live);
		let t25 = splat(((43i32) as u32));
		let t26 = ceq_r(t24, t25);
		let t27 = orr_r(t21, t26);
		let t28 = and_r(t17, t27);
		let t29 = and_r(live, t28);
		{
			let t30 = x4;
			x4 = sub_r(x4, t29);
		}
		let t31 = ceq_r(x4, x3_12);
		let t32 = and_r(live, t31);
		{
			let t33 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t32, t33, res);
			live = bic_r(live, t32);
		}
		if any(&live) {
			x6 = splat64(0u64);
			let mut t34 = [Z; 16];
			let t35 = and_r(live, x5);
			let t36 = bic_r(live, x5);
			{
				let t37 = splat64(9223372036854775808u64);
				t34 = bsl_w(t35, t37, t34);
			}
			{
				let t38 = splat64(9223372036854775807u64);
				t34 = bsl_w(t36, t38, t34);
			}
			x7 = t34;
			let mut t39 = live;
			loop {
				// Lanes part: each its own rounds.
				let t40 = clt_r(x4, x3_12);
				t39 = and_r(t39, t40);
				if !(any(&t39)) { break; }
				let t41: [uint32x4_t; 8] = lo(x4);
				let t42 = add64(x3_0, cat_w(t41, [Z; 8]));
				let t43 = lda_u8(t42, t39);
				let t44 = splat(48u32);
				x8 = sub_r(t43, t44);
				let t45 = splat(9u32);
				let t46 = cgt_r(x8, t45);
				let t47: [uint32x4_t; 8] = lo(x8);
				let t48 = sub64(x7, cat_w(t47, [Z; 8]));
				let t49 = splat(10u32);
				let (mut t50xl, mut t50xh, mut t50yl, mut t50yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
				vst1q_u32(t50xl.as_mut_ptr().add(0), t48[0]); vst1q_u32(t50xh.as_mut_ptr().add(0), t48[8]); vst1q_u32(t50yl.as_mut_ptr().add(0), t49[0]); vst1q_u32(t50yh.as_mut_ptr().add(0), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(4), t48[1]); vst1q_u32(t50xh.as_mut_ptr().add(4), t48[9]); vst1q_u32(t50yl.as_mut_ptr().add(4), t49[1]); vst1q_u32(t50yh.as_mut_ptr().add(4), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(8), t48[2]); vst1q_u32(t50xh.as_mut_ptr().add(8), t48[10]); vst1q_u32(t50yl.as_mut_ptr().add(8), t49[2]); vst1q_u32(t50yh.as_mut_ptr().add(8), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(12), t48[3]); vst1q_u32(t50xh.as_mut_ptr().add(12), t48[11]); vst1q_u32(t50yl.as_mut_ptr().add(12), t49[3]); vst1q_u32(t50yh.as_mut_ptr().add(12), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(16), t48[4]); vst1q_u32(t50xh.as_mut_ptr().add(16), t48[12]); vst1q_u32(t50yl.as_mut_ptr().add(16), t49[4]); vst1q_u32(t50yh.as_mut_ptr().add(16), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(20), t48[5]); vst1q_u32(t50xh.as_mut_ptr().add(20), t48[13]); vst1q_u32(t50yl.as_mut_ptr().add(20), t49[5]); vst1q_u32(t50yh.as_mut_ptr().add(20), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(24), t48[6]); vst1q_u32(t50xh.as_mut_ptr().add(24), t48[14]); vst1q_u32(t50yl.as_mut_ptr().add(24), t49[6]); vst1q_u32(t50yh.as_mut_ptr().add(24), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(28), t48[7]); vst1q_u32(t50xh.as_mut_ptr().add(28), t48[15]); vst1q_u32(t50yl.as_mut_ptr().add(28), t49[7]); vst1q_u32(t50yh.as_mut_ptr().add(28), Z);
				for j in 0..32 { let q = (((t50xh[j] as u64) << 32 | t50xl[j] as u64) as u64).checked_div(((t50yh[j] as u64) << 32 | t50yl[j] as u64) as u64).unwrap_or(0) as u64; t50xl[j] = q as u32; t50xh[j] = (q >> 32) as u32; }
				let t51: [uint32x4_t; 8] = [vld1q_u32(t50xl.as_ptr().add(0)), vld1q_u32(t50xl.as_ptr().add(4)), vld1q_u32(t50xl.as_ptr().add(8)), vld1q_u32(t50xl.as_ptr().add(12)), vld1q_u32(t50xl.as_ptr().add(16)), vld1q_u32(t50xl.as_ptr().add(20)), vld1q_u32(t50xl.as_ptr().add(24)), vld1q_u32(t50xl.as_ptr().add(28))];
				let t52: [uint32x4_t; 8] = [vld1q_u32(t50xh.as_ptr().add(0)), vld1q_u32(t50xh.as_ptr().add(4)), vld1q_u32(t50xh.as_ptr().add(8)), vld1q_u32(t50xh.as_ptr().add(12)), vld1q_u32(t50xh.as_ptr().add(16)), vld1q_u32(t50xh.as_ptr().add(20)), vld1q_u32(t50xh.as_ptr().add(24)), vld1q_u32(t50xh.as_ptr().add(28))];
				let t53 = cat_w(t51, t52);
				let t54 = lt64(t53, x6);
				let t55 = orr_r(t46, t54);
				let t56 = and_r(t39, t55);
				{
					let t57 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
					res = bsl_r(t56, t57, res);
					live = bic_r(live, t56);
				}
				let t58 = and_r(t39, live);
				if any(&t58) {
					let t59 = mul64(x6, splat64(10u64));
					let t60: [uint32x4_t; 8] = lo(x8);
					let t61 = add64(t59, cat_w(t60, [Z; 8]));
					x6 = bsl_w(t58, t61, x6);
				}
				let t62 = and_r(t39, live);
				let t63 = splat(1u32);
				let t64 = add_r(x4, t63);
				let t65 = x4;
				x4 = t64;
				t39 = and_r(t39, live);
			}
			if any(&live) {
				let mut t66 = [Z; 16];
				let t67 = and_r(live, x5);
				let t68 = bic_r(live, x5);
				{
					let t69 = sub64(splat64(0u64), x6);
					t66 = bsl_w(t67, t69, t66);
				}
				{
					t66 = bsl_w(t68, x6, t66);
				}
				(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 16]; 1]))[0] = bsl_w(live, t66, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 16]; 1]))[0]);
				let t70 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(live, t70, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `merge_place_inner`.
#[inline(never)]
pub(super) unsafe fn ib69cb6038a81fd39(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x11, mut x13] = [[Z; 8]; 2];
	let mut x17 = [Z; 16];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = iee8b7f1c84c1c788(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = i1cf5822ae9a62d6d(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = [Z; 8];
			let t12 = and_r(t4, t8);
			let t13 = bic_r(t4, t8);
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = ia2aa659e5846d98b(l, lid0, splat(u32::MAX), arg0, arg1, arg2, ((0i32) != 0));
	let t17 = splat64(((arg0) as usize as u64));
	let t18 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32(((t16.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t20, 40);
	let t22 = i07cae3d296f5f096(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(((arg0) as usize as u64));
	let t24 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if7427150a26a82ee(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	i84257535bf5bd9d4(l, lid0, (t16.as_ptr() as *const u8), 0u32, (t22.as_ptr() as *const u8), 0u32, x17, x13, x9, x10, arg8);
}

/// `layer_get`.
#[inline(never)]
pub(super) unsafe fn ib7a7274d68be2431(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((56u64) as usize) as *const u8, t1, 128);
	if06e3cdc13152cc3(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 128);
	res = i29bf871469ed5a6c(l, lid0, live, t4, x1, x2);
	return res;
}

/// `layer_index_on`.
#[inline(never)]
pub(super) unsafe fn ib7bbebdcc82f8fe6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [[Z; 8]; 2];
	let mut x6 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = 112u32;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = add64(t2, splat64(((x2) as u64)));
	let t4 = lda_u32(t3, live);
	let t5 = sx64(t4);
	let t6 = mul64(t5, splat64(((8i64) as u64)));
	let t7 = add64(splat64(((((((x2) & (!(7u32)))) as i64)) as u64)), t6);
	x3 = lo(t7);
	x4 = 0u32;
	let t8 = ix_on(live, t0);
	let t9 = ld_u64(x0b as *const u8, t8, 64);
	let t10 = add64(t9, splat64(36u64));
	x5 = lda_u32(t10, live);
	let mut t11 = live;
	loop {
		// Lanes part: each its own rounds.
		let t12 = splat(x4);
		let t13 = clt_r(t12, x5);
		t11 = and_r(t11, t13);
		if !(any(&t11)) { break; }
		let t14 = ix_on(t11, t0);
		let t15 = ld_u64(x0b as *const u8, t14, 64);
		let t16: [uint32x4_t; 8] = lo(x3);
		let t17 = add64(t15, cat_w(t16, [Z; 8]));
		x6 = add64(t17, splat64((((x4).wrapping_mul(120u32)) as u64)));
		let t18 = addrs_w(x6, t11);
		let t19 = add64(x6, splat64(0u64));
		let t20: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add((0u64) as u64 as usize));
		let t21 = ldj_u32(|j| (t20[j] as *const u8) as *const u8);
		let t22 = splat(1u32);
		let t23 = ceq_r(t21, t22);
		let t24 = add64(x6, splat64(4u64));
		let t25: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add((4u64) as u64 as usize));
		let t26 = ldj_u32(|j| (t25[j] as *const u8) as *const u8);
		let t27 = [Z; 8];
		let t28 = ceq_r(t26, t27);
		let t29 = and_r(t23, t28);
		let t30 = add64(x6, splat64(8u64));
		let t31: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add((8u64) as u64 as usize));
		let t32 = ldj_u16(|j| (t31[j] as *const u8) as *const u8);
		let t33 = ceq_r(t32, x1);
		let t34 = and_r(t29, t33);
		let t35 = and_r(t11, t34);
		{
			let t36 = splat(x4);
			res = bsl_r(t35, t36, res);
			live = bic_r(live, t35);
		}
		let t37 = and_r(t11, live);
		let t38 = x4;
		x4 = (x4).wrapping_add(1u32);
		t11 = and_r(t11, live);
	}
	if any(&live) {
		let t39 = splat(4294967295u32);
		res = bsl_r(live, t39, res);
		live = bic_r(live, live);
	}
	res
}

/// `k0_pass_stmts_items_n`.
#[inline(never)]
pub(super) unsafe fn ib8123dbe4e282ffc(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x11: u32 = 0;
	let [mut x9, mut x10] = [[Z; 8]; 2];
	let [mut x6, mut x7, mut x8] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((arg0) as usize as u64));
	let t1 = splat((x1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = i335cdf2d5e145d93(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	x7 = i260a9cb7e7e91b08(l, lid0, live, arg0, x2);
	let t3 = addrs_w(x7, live);
	let t4 = splat64(((arg0) as usize as u64));
	let t5 = splat((x1.wrapping_add((13u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t4, t5);
	let t6 = addrs_w(x8, live);
	x9 = ifa3c062e7d5a68c9(l, lid0, live, x7);
	x10 = [Z; 8];
	x11 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t7 = splat(x11);
		let t8 = clt_r(t7, x9);
		let t9 = and_r(t8, live);
		if !(any(&t9)) { break; }
		let t10 = add64(x6, splat64((((400u32).wrapping_add((4u32).wrapping_mul(x11))) as u64)));
		let t11: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(((((400u32).wrapping_add((4u32).wrapping_mul(x11))) as u64)) as u64 as usize));
		let t12 = ldj_u32(|j| (t11[j] as *const u8) as *const u8);
		x10 = add_r(x10, t12);
		let t13 = x11;
		x11 = (x11).wrapping_add(1u32);
	}
	let t14 = splat(4u32);
	let t15 = mul_r(t14, x9);
	let t16 = splat(400u32);
	let t17 = add_r(t16, t15);
	let t18: [uint32x4_t; 8] = lo(t17);
	let t19 = add64(x6, cat_w(t18, [Z; 8]));
	sta_u32(t19, live, x10);
	res = x9;
	return res;
}

/// `text_utf8`.
#[inline(never)]
pub(super) unsafe fn ib8b3c6d213d2d5ab(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: *const u8) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = and_r(live, t1);
	if any(&t2) {
		let t3 = bits(&t2);
		if t3 != 0 {
		    let j = 31 - t3.leading_zeros() as usize;
		    (x1 as *mut u32).write_unaligned(words8(x0)[j]);
		}
		let t4 = splat(1u32);
		res = bsl_r(t2, t4, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t5 = splat(2048u32);
		let t6 = clt_r(x0, t5);
		let t7 = and_r(live, t6);
		if any(&t7) {
			let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((6u32) & 31) as i32))));
			let t9 = splat(192u32);
			let t10 = orr_r(t9, t8);
			let t11 = splat(63u32);
			let t12 = and_r(x0, t11);
			let t13 = orr_r(t0, t12);
			let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t13[r], vdupq_n_s32(((8u32) & 31) as i32)));
			let t15 = orr_r(t10, t14);
			let t16 = bits(&t7);
			if t16 != 0 {
			    let j = 31 - t16.leading_zeros() as usize;
			    (x1 as *mut u32).write_unaligned(words8(t15)[j]);
			}
			let t17 = splat(2u32);
			res = bsl_r(t7, t17, res);
			live = bic_r(live, t7);
		}
		if any(&live) {
			let t18 = splat(65536u32);
			let t19 = clt_r(x0, t18);
			let t20 = and_r(live, t19);
			if any(&t20) {
				let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((12u32) & 31) as i32))));
				let t22 = splat(224u32);
				let t23 = orr_r(t22, t21);
				let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((6u32) & 31) as i32))));
				let t25 = splat(63u32);
				let t26 = and_r(t24, t25);
				let t27 = orr_r(t0, t26);
				let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t27[r], vdupq_n_s32(((8u32) & 31) as i32)));
				let t29 = orr_r(t23, t28);
				let t30 = and_r(x0, t25);
				let t31 = orr_r(t0, t30);
				let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32(((16u32) & 31) as i32)));
				let t33 = orr_r(t29, t32);
				let t34 = bits(&t20);
				if t34 != 0 {
				    let j = 31 - t34.leading_zeros() as usize;
				    (x1 as *mut u32).write_unaligned(words8(t33)[j]);
				}
				let t35 = splat(3u32);
				res = bsl_r(t20, t35, res);
				live = bic_r(live, t20);
			}
			if any(&live) {
				let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((18u32) & 31) as i32))));
				let t37 = splat(240u32);
				let t38 = orr_r(t37, t36);
				let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((12u32) & 31) as i32))));
				let t40 = splat(63u32);
				let t41 = and_r(t39, t40);
				let t42 = orr_r(t0, t41);
				let t43: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t42[r], vdupq_n_s32(((8u32) & 31) as i32)));
				let t44 = orr_r(t38, t43);
				let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((6u32) & 31) as i32))));
				let t46 = and_r(t45, t40);
				let t47 = orr_r(t0, t46);
				let t48: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t47[r], vdupq_n_s32(((16u32) & 31) as i32)));
				let t49 = orr_r(t44, t48);
				let t50 = and_r(x0, t40);
				let t51 = orr_r(t0, t50);
				let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32(((24u32) & 31) as i32)));
				let t53 = orr_r(t49, t52);
				let t54 = bits(&live);
				if t54 != 0 {
				    let j = 31 - t54.leading_zeros() as usize;
				    (x1 as *mut u32).write_unaligned(words8(t53)[j]);
				}
				let t55 = splat(4u32);
				res = bsl_r(live, t55, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `consolidate_stats_items_inner`.
#[inline(never)]
pub(super) unsafe fn ib9163c70755e7cee(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t11 = i2f8458dfa60b24d4(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `side_a`.
#[inline(never)]
pub(super) unsafe fn ib9306cf2fa62a21e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg2: *const u8) -> [u8; 8] {
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 8] = [0u8; 8];
	if !any(&live) { return res; }
	x1_0 = 0u32;
	x1_4 = 0u32;
	x1_0 = (((arg2 as *const u64).read_unaligned()) as u32);
	x1_4 = (((arg2.wrapping_add(8u64 as usize) as *const u64).read_unaligned()) as u32);
	let mut t0 = [0u8; 8];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	res = (t0.as_ptr() as *const [u8; 8]).read_unaligned();
	return res;
}

/// `ukl_tg_barrier_device`.
#[inline(always)]
pub(super) unsafe fn ib94e29d335e87dd6(l: &Launch, lid0: u32, k: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
}

/// `phase_ixplace`.
#[inline(never)]
pub(super) unsafe fn ibb8569faf2525908(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: [uint32x4_t; 8], x4: [uint32x4_t; 8]) {
	let [mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x2b).wrapping_add((188u64) as usize) as *const u8, t1, 200);
	let mut t3x = [0u32; 32];
	let mut t3y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..32 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x5 = [vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4)), vld1q_u32(t3x.as_ptr().add(8)), vld1q_u32(t3x.as_ptr().add(12)), vld1q_u32(t3x.as_ptr().add(16)), vld1q_u32(t3x.as_ptr().add(20)), vld1q_u32(t3x.as_ptr().add(24)), vld1q_u32(t3x.as_ptr().add(28))];
	let t4 = ix_on(live, t0);
	let t5 = ld_u32((x2b).wrapping_add((188u64) as usize) as *const u8, t4, 200);
	let mut t6x = [0u32; 32];
	let mut t6y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t5[r]); }
	for j in 0..32 { t6x[j] = (t6x[j] as u32).checked_rem(t6y[j] as u32).unwrap_or(0) as u32; }
	x6 = [vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4)), vld1q_u32(t6x.as_ptr().add(8)), vld1q_u32(t6x.as_ptr().add(12)), vld1q_u32(t6x.as_ptr().add(16)), vld1q_u32(t6x.as_ptr().add(20)), vld1q_u32(t6x.as_ptr().add(24)), vld1q_u32(t6x.as_ptr().add(28))];
	x7 = i722b67144445c4a8(l, lid0, live, x0, x2b, x2i, x5);
	let t7 = i2d7a9816beac3e5e(l, lid0, live, x0, x2b, x2i, x5);
	let t8 = and_r(live, t7);
	{
		live = bic_r(live, t8);
	}
	if any(&live) {
		let t9 = iota(x1i);
		let t10 = ix_on(live, t9);
		let t11 = ld_u64(x1b as *const u8, t10, 40);
		let t12 = splat(4u32);
		let t13 = mul_r(t12, x4);
		let t14 = add_r(x3, t13);
		let t15: [uint32x4_t; 8] = lo(t14);
		let t16 = add64(t11, cat_w(t15, [Z; 8]));
		x8 = lda_u32(t16, live);
		let t17 = ix_on(live, t0);
		let t18 = ld_u32((x2b).wrapping_add((192u64) as usize) as *const u8, t17, 200);
		let t19 = ix_on(live, t0);
		let t20 = ld_u32((x2b).wrapping_add((188u64) as usize) as *const u8, t19, 200);
		let mut t21x = [0u32; 32];
		let mut t21y = [0u32; 32];
		for r in 0..8 { vst1q_u32(t21x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t21y.as_mut_ptr().add(4 * r), t20[r]); }
		for j in 0..32 { t21x[j] = (t21x[j] as u32).checked_rem(t21y[j] as u32).unwrap_or(0) as u32; }
		let t22: [uint32x4_t; 8] = [vld1q_u32(t21x.as_ptr().add(0)), vld1q_u32(t21x.as_ptr().add(4)), vld1q_u32(t21x.as_ptr().add(8)), vld1q_u32(t21x.as_ptr().add(12)), vld1q_u32(t21x.as_ptr().add(16)), vld1q_u32(t21x.as_ptr().add(20)), vld1q_u32(t21x.as_ptr().add(24)), vld1q_u32(t21x.as_ptr().add(28))];
		let t23 = add_r(t18, t22);
		let t24 = splat(40u32);
		let t25 = add_r(x7, t24);
		let t26 = i1983d2922802057f(l, lid0, live, x0, t25, 4u32);
		let t27 = mul_r(t12, x6);
		let t28 = add_r(t26, t27);
		let t29: [uint32x4_t; 8] = lo(t28);
		let t30 = add64(x0, cat_w(t29, [Z; 8]));
		sta_u32(t30, live, t23);
		let t31 = ix_on(live, t9);
		let t32 = ld_u64(x1b as *const u8, t31, 40);
		let t33 = ix_on(live, t9);
		let t34 = ld_u32((x1b).wrapping_add((20u64) as usize) as *const u8, t33, 40);
		let t35 = splat(8u32);
		let t36 = mul_r(t35, x8);
		let t37 = add_r(t34, t36);
		let t38: [uint32x4_t; 8] = lo(t37);
		let t39 = add64(t32, cat_w(t38, [Z; 8]));
		let t40 = lda_u64(t39, live);
		let t41 = shr64(t40, ((32u64) as u32));
		let t42: [uint32x4_t; 8] = lo(t41);
		let t43 = splat(!(1u32));
		let t44 = and_r(t42, t43);
		let t45 = splat(48u32);
		let t46 = add_r(x7, t45);
		let t47 = i1983d2922802057f(l, lid0, live, x0, t46, 4u32);
		let t48 = mul_r(t12, x6);
		let t49 = add_r(t47, t48);
		let t50: [uint32x4_t; 8] = lo(t49);
		let t51 = add64(x0, cat_w(t50, [Z; 8]));
		sta_u32(t51, live, t44);
	}
}

/// `merge_passes_more`.
#[inline(never)]
pub(super) unsafe fn ibc879ad4f7d891c0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6_36 = [Z; 8];
	let [mut x8, mut x7_0] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i6a028b45a56b99f1(l, lid0, live, arg0, x1, x2, ((0i32) != 0));
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(((arg0) as usize as u64));
	let t4 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i335cdf2d5e145d93(l, lid0, live, t3, t4);
	let t6 = i07cae3d296f5f096(l, lid0, live, t5, x6_36);
	let t7 = ix_on(live, t1);
	x7_0 = ld_u64((t6.as_ptr() as *const u8) as *const u8, t7, 64);
	let t8 = addrs_w(x7_0, live);
	let t9 = splat64(((arg0) as usize as u64));
	let t10 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t9, t10);
	let t11 = addrs_w(x8, live);
	let t12 = splat(12u32);
	res = i1841cd4003c69111(l, lid0, live, x7_0, t12, x6_36);
	return res;
}

/// `merge_seal_items_inner`.
#[inline(never)]
pub(super) unsafe fn ibcb13ce04c21e19c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t6 = icec580bc440f8f86(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `cache_is_key`.
#[inline(never)]
pub(super) unsafe fn ibcffac509b54cdae(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = lo(x1);
	let t1 = add64(x0, cat_w(t0, [Z; 8]));
	let t2 = lda_u32(t1, live);
	let t3 = cne_r(t2, x2);
	let t4 = splat(4u32);
	let t5 = add_r(x1, t4);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7 = add64(x0, cat_w(t6, [Z; 8]));
	let t8 = lda_u32(t7, live);
	let t9 = cne_r(t8, x3);
	let t10 = orr_r(t3, t9);
	let t11 = and_r(t10, live);
	if any(&t11) {
		res = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		return res;
	}
	x5 = 0u32;
	let mut t12 = live;
	loop {
		// Lanes part: each its own rounds.
		let t13 = splat(x5);
		let t14 = clt_r(t13, x3);
		t12 = and_r(t12, t14);
		if !(any(&t12)) { break; }
		let t15 = i8150f7a37d234bd7(l, lid0, t12, x0, x1, x5);
		let t16 = add64(x4, splat64((((x5) as u64)).wrapping_mul(4u64)));
		let t17 = lda_u32(t16, t12);
		let t18 = cne_r(t15, t17);
		let t19 = and_r(t18, t12);
		if any(&t19) {
			let t20 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t12, t20, res);
			live = bic_r(live, t12);
		}
		let t21 = and_r(t12, live);
		let t22 = x5;
		x5 = (x5).wrapping_add(1u32);
		t12 = and_r(t12, live);
	}
	if any(&live) {
		let t23 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t23, res);
		return res;
	}
	res
}

/// `clif_rows_get`.
#[inline(never)]
pub(super) unsafe fn ibd2d83a3aa1845a5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x5, mut x6, mut x7] = [[Z; 8]; 3];
	let [mut x4, mut x8, mut x9] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	let t0 = [Z; 8];
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = add64(x4, splat64(8u64));
	let t2 = add64(x0, t1);
	x7 = lda_u32(t2, live);
	x8 = ie3ebcf7546d715cd(l, lid0, live, x0, x4, x6);
	x9 = i9cee83ae926503c7(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `clif_f16_checkpoint`.
#[inline(never)]
pub(super) unsafe fn ibd3532c6f30ee236(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: &mut [[uint32x4_t; 16]; 21], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x3, mut x4] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	x3 = i32125ed8fef2fe2f(l, lid0, live, x0, &mut (*x1), 3u32);
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32(((7u32) & 31) as i32))));
	x4 = i5e6d587efb31dd87(l, lid0, live, x0, &mut (*x1), 4u32, t0);
	let t1 = splat(((1024u32).checked_div(8u32).unwrap_or(0)).wrapping_sub(1u32));
	let t2 = and_r(x2, t1);
	let t3 = mul_r(t2, x3);
	let t4 = id8bec8fd8f07f0b1(l, lid0, live, x0, &mut (*x1), x4, t3, 8u32);
	let t5 = i782cd39214e5e9d5(l, lid0, live, x3);
	res = and_r(t4, t5);
	return res;
}

/// `intern_scan_inner`.
#[inline(never)]
pub(super) unsafe fn ibe17a81e67991ccc(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x19: u32 = 0;
	let mut x26: *const u8 = core::ptr::null();
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x34: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: u32 = 0;
	let mut x50: u32 = 0;
	let [mut x11, mut x13, mut x18, mut x20, mut x21, mut x31, mut x32, mut x33, mut x35, mut x36, mut x42, mut x43, mut x45, mut x46, mut x47, mut x56, mut x57, mut x29_0, mut x37_0, mut x38_0, mut x29_4, mut x29_8, mut x29_12, mut x29_16, mut x29_20, mut x29_24, mut x29_25, mut x29_26, mut x29_28] = [[Z; 8]; 29];
	let [mut x17, mut x22, mut x23, mut x24, mut x25, mut x30, mut x39, mut x40, mut x41, mut x44, mut x51, mut x52, mut x53, mut x54, mut x55] = [[Z; 16]; 15];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = iee8b7f1c84c1c788(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = i1cf5822ae9a62d6d(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = [Z; 8];
			let t12 = and_r(t4, t8);
			let t13 = bic_r(t4, t8);
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = i8d7dde8d0b56227c(l, lid0, splat(u32::MAX), arg0, arg1, arg2);
	let t17 = splat64(((arg0) as usize as u64));
	let t18 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = ia2e021fc18694ff3(l, lid0, splat(u32::MAX), t19);
	let t21 = splat64(((arg0) as usize as u64));
	let t22 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t21, t22);
	let t23 = addrs_w(x17, splat(u32::MAX));
	let t24 = iota(0u32);
	let t25 = ld_u64(((t16.as_ptr() as *const u8)).wrapping_add((24u64) as usize) as *const u8, t24, 168);
	x18 = i5c34085571e1f6ec(l, lid0, splat(u32::MAX), t25);
	let t26 = ld_u64(((t16.as_ptr() as *const u8)).wrapping_add((24u64) as usize) as *const u8, t24, 168);
	let t27 = splat(1u32);
	let t28 = sub_r(x18, t27);
	let t29 = i42c2ba695c96a8c0(l, lid0, splat(u32::MAX), t26, t28);
	let t30 = i1981fef19e15b130(l, lid0, splat(u32::MAX), (t29.as_ptr() as *const u8), 0u32);
	let t31 = iee55da66956f179f(l, lid0, splat(u32::MAX), (t20.as_ptr() as *const u8), 0u32, (t29.as_ptr() as *const u8), 0u32, t30);
	let t32 = splat(4294967295u32);
	let t33 = ceq_r(t31, t32);
	let mut t34 = [Z; 8];
	let t35 = mvn_r(t33);
	{
		t34 = bsl_r(t33, x18, t34);
	}
	{
		t34 = bsl_r(t35, t0, t34);
	}
	x20 = t34;
	let t36 = splat(2u32);
	let t37 = add_r(x20, t36);
	let t38 = ic4ba0ba44d1f314f(l, lid0, splat(u32::MAX), x17);
	let t39 = mul_r(t36, t38);
	x21 = add_r(t37, t39);
	x22 = i044d2751e96232d5(l, lid0, splat(u32::MAX), (t20.as_ptr() as *const u8), 0u32, 0u32);
	x23 = i044d2751e96232d5(l, lid0, splat(u32::MAX), (t20.as_ptr() as *const u8), 0u32, 16u32);
	x24 = i044d2751e96232d5(l, lid0, splat(u32::MAX), (t20.as_ptr() as *const u8), 0u32, 24u32);
	let t40 = i044d2751e96232d5(l, lid0, splat(u32::MAX), (t20.as_ptr() as *const u8), 0u32, 48u32);
	let t41 = add64(t40, splat64(1u64));
	let t42 = splat(4u32);
	let (mut t43xl, mut t43xh, mut t43yl, mut t43yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
	vst1q_u32(t43xl.as_mut_ptr().add(0), t41[0]); vst1q_u32(t43xh.as_mut_ptr().add(0), t41[8]); vst1q_u32(t43yl.as_mut_ptr().add(0), t42[0]); vst1q_u32(t43yh.as_mut_ptr().add(0), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(4), t41[1]); vst1q_u32(t43xh.as_mut_ptr().add(4), t41[9]); vst1q_u32(t43yl.as_mut_ptr().add(4), t42[1]); vst1q_u32(t43yh.as_mut_ptr().add(4), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(8), t41[2]); vst1q_u32(t43xh.as_mut_ptr().add(8), t41[10]); vst1q_u32(t43yl.as_mut_ptr().add(8), t42[2]); vst1q_u32(t43yh.as_mut_ptr().add(8), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(12), t41[3]); vst1q_u32(t43xh.as_mut_ptr().add(12), t41[11]); vst1q_u32(t43yl.as_mut_ptr().add(12), t42[3]); vst1q_u32(t43yh.as_mut_ptr().add(12), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(16), t41[4]); vst1q_u32(t43xh.as_mut_ptr().add(16), t41[12]); vst1q_u32(t43yl.as_mut_ptr().add(16), t42[4]); vst1q_u32(t43yh.as_mut_ptr().add(16), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(20), t41[5]); vst1q_u32(t43xh.as_mut_ptr().add(20), t41[13]); vst1q_u32(t43yl.as_mut_ptr().add(20), t42[5]); vst1q_u32(t43yh.as_mut_ptr().add(20), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(24), t41[6]); vst1q_u32(t43xh.as_mut_ptr().add(24), t41[14]); vst1q_u32(t43yl.as_mut_ptr().add(24), t42[6]); vst1q_u32(t43yh.as_mut_ptr().add(24), Z);
	vst1q_u32(t43xl.as_mut_ptr().add(28), t41[7]); vst1q_u32(t43xh.as_mut_ptr().add(28), t41[15]); vst1q_u32(t43yl.as_mut_ptr().add(28), t42[7]); vst1q_u32(t43yh.as_mut_ptr().add(28), Z);
	for j in 0..32 { let q = (((t43xh[j] as u64) << 32 | t43xl[j] as u64) as u64).checked_div(((t43yh[j] as u64) << 32 | t43yl[j] as u64) as u64).unwrap_or(0) as u64; t43xl[j] = q as u32; t43xh[j] = (q >> 32) as u32; }
	let t44: [uint32x4_t; 8] = [vld1q_u32(t43xl.as_ptr().add(0)), vld1q_u32(t43xl.as_ptr().add(4)), vld1q_u32(t43xl.as_ptr().add(8)), vld1q_u32(t43xl.as_ptr().add(12)), vld1q_u32(t43xl.as_ptr().add(16)), vld1q_u32(t43xl.as_ptr().add(20)), vld1q_u32(t43xl.as_ptr().add(24)), vld1q_u32(t43xl.as_ptr().add(28))];
	let t45: [uint32x4_t; 8] = [vld1q_u32(t43xh.as_ptr().add(0)), vld1q_u32(t43xh.as_ptr().add(4)), vld1q_u32(t43xh.as_ptr().add(8)), vld1q_u32(t43xh.as_ptr().add(12)), vld1q_u32(t43xh.as_ptr().add(16)), vld1q_u32(t43xh.as_ptr().add(20)), vld1q_u32(t43xh.as_ptr().add(24)), vld1q_u32(t43xh.as_ptr().add(28))];
	let t46 = cat_w(t44, t45);
	x25 = mul64(t46, splat64(3u64));
	x26 = arg8_x7.wrapping_add(((((2u32).wrapping_mul(x10)) as u64)).wrapping_mul(4u64) as usize);
	x27 = 0u32;
	let mut t47 = live;
	loop {
		// Lanes part: each its own rounds.
		let t48 = splat(x27);
		let t49 = clt_r(t48, x21);
		t47 = and_r(t47, t49);
		if !(any(&t47)) { break; }
		x28 = x9.wrapping_add(x27);
		x29_24 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		x29_25 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		x29_28 = t32;
		let t50 = iota(x28);
		let t51 = clt_r(t50, x21);
		let t52 = and_r(t47, t51);
		if any(&t52) {
			let t53: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t24[r], vdupq_n_u32(168)));
			let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t24[r], vdupq_n_u32(168)));
			let t55 = cat_w(lo(t53), lo(t54));
			let t56 = add64(splat64((((t16.as_ptr() as *const u8)) as usize as u64)), t55);
			let t57 = cat_w(lo(t56), hi(t56));
			let t58 = idbc4e48a69336eac(l, lid0, t52, t57, x17, x20, t50);
			let t59 = ix_on(t52, t24);
			let t60 = ld_u32((t58.as_ptr() as *const u8) as *const u8, t59, 32);
			x29_0 = bsl_r(t52, t60, x29_0);
			let t61 = ix_on(t52, t24);
			let t62 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(4) as *const u8, t61, 32);
			x29_4 = bsl_r(t52, t62, x29_4);
			let t63 = ix_on(t52, t24);
			let t64 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(8) as *const u8, t63, 32);
			x29_8 = bsl_r(t52, t64, x29_8);
			let t65 = ix_on(t52, t24);
			let t66 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(12) as *const u8, t65, 32);
			x29_12 = bsl_r(t52, t66, x29_12);
			let t67 = ix_on(t52, t24);
			let t68 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(16) as *const u8, t67, 32);
			x29_16 = bsl_r(t52, t68, x29_16);
			let t69 = ix_on(t52, t24);
			let t70 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(20) as *const u8, t69, 32);
			x29_20 = bsl_r(t52, t70, x29_20);
			let t71 = ix_on(t52, t24);
			let t72 = ld_u8((t58.as_ptr() as *const u8).wrapping_add(24) as *const u8, t71, 32);
			let t73 = tst_r(t72, t72);
			x29_24 = bsl_r(t52, t73, x29_24);
			let t74 = ix_on(t52, t24);
			let t75 = ld_u8((t58.as_ptr() as *const u8).wrapping_add(25) as *const u8, t74, 32);
			let t76 = tst_r(t75, t75);
			x29_25 = bsl_r(t52, t76, x29_25);
			let t77 = ix_on(t52, t24);
			let t78 = ld_u16((t58.as_ptr() as *const u8).wrapping_add(26) as *const u8, t77, 32);
			x29_26 = bsl_r(t52, t78, x29_26);
			let t79 = ix_on(t52, t24);
			let t80 = ld_u32((t58.as_ptr() as *const u8).wrapping_add(28) as *const u8, t79, 32);
			x29_28 = bsl_r(t52, t80, x29_28);
		}
		let mut t81 = [Z; 16];
		let t82 = and_r(t47, x29_24);
		let t83 = bic_r(t47, x29_24);
		if any(&t82) {
			let mut t84 = [[0u8; 32]; 32];
			let t85 = words8(x29_0);
			let t86 = words8(x29_4);
			let t87 = words8(x29_8);
			let t88 = words8(x29_12);
			let t89 = words8(x29_16);
			let t90 = words8(x29_20);
			let t91 = words8(x29_24);
			let t92 = words8(x29_25);
			let t93 = words8(x29_26);
			let t94 = words8(x29_28);
			for j in 0..32 { (t84[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t85[j]); (t84[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t86[j]); (t84[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t87[j]); (t84[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t88[j]); (t84[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t89[j]); (t84[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t90[j]); (t84[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t91[j] != 0)); (t84[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t92[j] != 0)); (t84[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(((t93[j]) as u16)); (t84[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t94[j]); }
			let t95: [uint32x4_t; 16];
			let t96 = bits(&t82);
			if t96.count_ones() <= 2 {
				let mut t97 = [0u32; 64];
				let mut t98 = t96;
				while t98 != 0 {
					let j = t98.trailing_zeros() as usize;
					t98 &= t98 - 1;
					let t99: *const u8 = ((t84.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32));
					let t100 = i0ae56069120d990b(l, lid0, splat(u32::MAX), t99);
					t97[j] = vgetq_lane_u32::<0>(t100[0]);
					t97[32 + j] = vgetq_lane_u32::<0>(t100[8]);
				}
				t95 = regs16(t97);
			} else {
				t95 = if5babe05cda9774a(l, lid0, t82, (t84.as_ptr() as *const u8), 0u32);
			}
			t81 = bsl_w(t82, t95, t81);
		}
		{
			let t101 = splat64(0u64);
			t81 = bsl_w(t83, t101, t81);
		}
		x30 = t81;
		let mut t102 = [Z; 8];
		let t103 = and_r(t47, x29_24);
		let t104 = bic_r(t47, x29_24);
		if any(&t103) {
			let mut t105 = [[0u8; 32]; 32];
			let t106 = words8(x29_0);
			let t107 = words8(x29_4);
			let t108 = words8(x29_8);
			let t109 = words8(x29_12);
			let t110 = words8(x29_16);
			let t111 = words8(x29_20);
			let t112 = words8(x29_24);
			let t113 = words8(x29_25);
			let t114 = words8(x29_26);
			let t115 = words8(x29_28);
			for j in 0..32 { (t105[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t106[j]); (t105[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t107[j]); (t105[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t108[j]); (t105[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t109[j]); (t105[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t110[j]); (t105[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t111[j]); (t105[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t112[j] != 0)); (t105[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t113[j] != 0)); (t105[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(((t114[j]) as u16)); (t105[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t115[j]); }
			let t116: [uint32x4_t; 8];
			let t117 = bits(&t103);
			if t117.count_ones() <= 2 {
				let t118 = words16(x30);
				let mut t119 = [0u32; 32];
				let mut t120 = t117;
				while t120 != 0 {
					let j = t120.trailing_zeros() as usize;
					t120 &= t120 - 1;
					let t121: *const u8 = ((t20.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(16));
					let t122: *const u8 = ((t105.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32));
					let t123 = splat64(((t118[32 + j] as u64) << 32 | t118[j] as u64));
					let t124 = id73a9f013be4168e(l, lid0, splat(u32::MAX), t121, t122, t123);
					t119[j] = vgetq_lane_u32::<0>(t124[0]);
				}
				t116 = regs8(t119);
			} else {
				t116 = i9217b549b893b8f7(l, lid0, t103, (t20.as_ptr() as *const u8), 0u32, (t105.as_ptr() as *const u8), 0u32, x30);
			}
			t102 = bsl_r(t103, t116, t102);
		}
		{
			t102 = bsl_r(t104, t32, t102);
		}
		x31 = t102;
		let t125 = and_r(x29_24, x29_25);
		let t126 = ceq_r(x31, t32);
		x32 = and_r(t125, t126);
		let mut t127 = [Z; 8];
		let t128 = and_r(t47, x32);
		let t129 = bic_r(t47, x32);
		{
			t127 = bsl_r(t128, t50, t127);
		}
		{
			t127 = bsl_r(t129, t32, t127);
		}
		if ((x9.wrapping_mul(2u32)) as u64) + 31 * ((2u32) as u64) <= u32::MAX as u64 {
			let t130 = (arg8_x7 as *mut u32).add((x9.wrapping_mul(2u32)) as usize);
			let t131 = (2u32) as usize;
			stj_u32(t47, t127, |j| t130.add(j * t131) as *mut u8);
		} else {
			let t132: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32)));
			let t133 = words8(t132);
			stj_u32(t47, t127, |j| (arg8_x7 as *mut u32).add(t133[j] as usize) as *mut u8);
		}
		let t134: [uint32x4_t; 8] = lo(x30);
		if ((x9.wrapping_mul(2u32).wrapping_add(1u32)) as u64) + 31 * ((2u32) as u64) <= u32::MAX as u64 {
			let t135 = (arg8_x7 as *mut u32).add((x9.wrapping_mul(2u32).wrapping_add(1u32)) as usize);
			let t136 = (2u32) as usize;
			stj_u32(t47, t134, |j| t135.add(j * t136) as *mut u8);
		} else {
			let t137: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32).wrapping_add(1u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(2u32)));
			let t138 = words8(t137);
			stj_u32(t47, t134, |j| (arg8_x7 as *mut u32).add(t138[j] as usize) as *mut u8);
		}
		i5fd0095a33e0e8fd(l, lid0, t47);
		x33 = t32;
		x34 = 0u32;
		let mut t139 = t47;
		loop {
			// Lanes part: each its own rounds.
			let t140 = iota(x9);
			let t141 = splat(x34);
			let t142 = cgt_r(t140, t141);
			let t143 = and_r(x32, t142);
			let t144 = ceq_r(x33, t32);
			let t145 = and_r(t143, t144);
			t139 = and_r(t139, t145);
			if !(any(&t139)) { break; }
			let mut t146 = splat(if (((arg8_x7.wrapping_add(((((2u32).wrapping_mul(x34)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (4294967295u32)) { u32::MAX } else { 0 });
			if ((((arg8_x7.wrapping_add(((((2u32).wrapping_mul(x34)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (4294967295u32))) {
				let t147: [uint32x4_t; 8] = lo(x30);
				let t148 = splat((arg8_x7.wrapping_add((((((2u32).wrapping_mul(x34)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t146 = ceq_r(t148, t147);
			}
			let t149 = and_r(t139, t146);
			let mut t150: [uint32x4_t; 8] = t146;
			if any(&t149) {
				let t151: u32 = (arg8_x7.wrapping_add(((((2u32).wrapping_mul(x34)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t152: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t24[r], vdupq_n_u32(168)));
				let t153: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t24[r], vdupq_n_u32(168)));
				let t154 = cat_w(lo(t152), lo(t153));
				let t155 = add64(splat64((((t16.as_ptr() as *const u8)) as usize as u64)), t154);
				let t156 = cat_w(lo(t155), hi(t155));
				let t157 = splat(t151);
				let t158 = idbc4e48a69336eac(l, lid0, t149, t156, x17, x20, t157);
				let mut t159 = [[0u8; 32]; 32];
				let t160 = words8(x29_0);
				let t161 = words8(x29_4);
				let t162 = words8(x29_8);
				let t163 = words8(x29_12);
				let t164 = words8(x29_16);
				let t165 = words8(x29_20);
				let t166 = words8(x29_24);
				let t167 = words8(x29_25);
				let t168 = words8(x29_26);
				let t169 = words8(x29_28);
				for j in 0..32 { (t159[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t160[j]); (t159[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t161[j]); (t159[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t162[j]); (t159[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t163[j]); (t159[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t164[j]); (t159[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t165[j]); (t159[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t166[j] != 0)); (t159[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t167[j] != 0)); (t159[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(((t168[j]) as u16)); (t159[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t169[j]); }
				let t170 = i0648f85f2d14b33b(l, lid0, t149, (t158.as_ptr() as *const u8), 0u32, (t159.as_ptr() as *const u8), 0u32);
				t150 = bsl_r(t149, t170, t150);
			}
			let t171 = and_r(t139, t150);
			{
				let t172 = splat(x34);
				x33 = bsl_r(t171, t172, x33);
			}
			let t173 = and_r(t139, live);
			let t174 = x34;
			x34 = (x34).wrapping_add(1u32);
		}
		let t175 = ceq_r(x33, t32);
		x35 = and_r(x32, t175);
		let mut t176 = [Z; 8];
		let t177 = and_r(t47, x35);
		let t178 = bic_r(t47, x35);
		if any(&t177) {
			let mut t179 = [[0u8; 32]; 32];
			let t180 = words8(x29_0);
			let t181 = words8(x29_4);
			let t182 = words8(x29_8);
			let t183 = words8(x29_12);
			let t184 = words8(x29_16);
			let t185 = words8(x29_20);
			let t186 = words8(x29_24);
			let t187 = words8(x29_25);
			let t188 = words8(x29_26);
			let t189 = words8(x29_28);
			for j in 0..32 { (t179[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t180[j]); (t179[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t181[j]); (t179[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t182[j]); (t179[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t183[j]); (t179[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t184[j]); (t179[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t185[j]); (t179[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t186[j] != 0)); (t179[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t187[j] != 0)); (t179[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(((t188[j]) as u16)); (t179[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t189[j]); }
			let t190: [uint32x4_t; 8];
			let t191 = bits(&t177);
			if t191.count_ones() <= 2 {
				let mut t192 = [0u32; 32];
				let mut t193 = t191;
				while t193 != 0 {
					let j = t193.trailing_zeros() as usize;
					t193 &= t193 - 1;
					let t194: *const u8 = ((t179.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(32));
					let t195 = idf99990de21a945e(l, lid0, splat(u32::MAX), t194);
					t192[j] = vgetq_lane_u32::<0>(t195[0]);
				}
				t190 = regs8(t192);
			} else {
				t190 = iea80ac9899539f25(l, lid0, t177, (t179.as_ptr() as *const u8), 0u32);
			}
			t176 = bsl_r(t177, t190, t176);
		}
		{
			t176 = bsl_r(t178, t0, t176);
		}
		x36 = t176;
		let mut t196 = [Z; 8];
		let t197 = and_r(t47, x35);
		let t198 = bic_r(t47, x35);
		{
			t196 = bsl_r(t197, t27, t196);
		}
		{
			t196 = bsl_r(t198, t0, t196);
		}
		let t199 = i43b6a1ad53b56a4d(l, lid0, t47, t196, x9, x10, arg8);
		let t200 = ix_on(t47, t24);
		x37_0 = ld_u32((t199.as_ptr() as *const u8) as *const u8, t200, 8);
		let t201 = i43b6a1ad53b56a4d(l, lid0, t47, x36, x9, x10, arg8);
		let t202 = ix_on(t47, t24);
		x38_0 = ld_u32((t201.as_ptr() as *const u8) as *const u8, t202, 8);
		x39 = i044d2751e96232d5(l, lid0, t47, (t20.as_ptr() as *const u8), 0u32, 32u32);
		x40 = i044d2751e96232d5(l, lid0, t47, (t20.as_ptr() as *const u8), 0u32, 40u32);
		x41 = i044d2751e96232d5(l, lid0, t47, (t20.as_ptr() as *const u8), 0u32, 56u32);
		let t203: [uint32x4_t; 8] = lo(x37_0);
		let t204 = add64(x39, cat_w(t203, [Z; 8]));
		let t205 = lt64(t204, x23);
		let t206 = and_r(x35, t205);
		let t207: [uint32x4_t; 8] = lo(x38_0);
		let t208 = add64(x40, cat_w(t207, [Z; 8]));
		let t209: [uint32x4_t; 8] = lo(x36);
		let t210 = add64(t208, cat_w(t209, [Z; 8]));
		let t211 = ge64(x24, t210);
		let t212 = and_r(t206, t211);
		let t213: [uint32x4_t; 8] = lo(x37_0);
		let t214 = add64(x41, cat_w(t213, [Z; 8]));
		let t215 = lt64(t214, x25);
		x42 = and_r(t212, t215);
		x43 = t32;
		let t216 = and_r(t47, x42);
		if any(&t216) {
			let t217 = i259c5b2d5cdd4e9a(l, lid0, t216, (t20.as_ptr() as *const u8), 0u32, 88u32, 1u32);
			let t218 = add64(t217, x40);
			let t219: [uint32x4_t; 8] = lo(x38_0);
			x44 = add64(t218, cat_w(t219, [Z; 8]));
			x45 = x29_8;
			let mut t220 = t216;
			loop {
				// Lanes part: each its own rounds.
				let mut t221 = [[0u8; 32]; 32];
				let t222 = words8(x29_0);
				let t223 = words8(x29_4);
				let t224 = words8(x29_8);
				let t225 = words8(x29_12);
				let t226 = words8(x29_16);
				let t227 = words8(x29_20);
				let t228 = words8(x29_24);
				let t229 = words8(x29_25);
				let t230 = words8(x29_26);
				let t231 = words8(x29_28);
				for j in 0..32 { (t221[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t222[j]); (t221[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t223[j]); (t221[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t224[j]); (t221[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t225[j]); (t221[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t226[j]); (t221[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t227[j]); (t221[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t228[j] != 0)); (t221[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t229[j] != 0)); (t221[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(((t230[j]) as u16)); (t221[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t231[j]); }
				let t232 = (t221.as_ptr() as *const u8);
				let t233 = i2c1faffbd69db481(l, lid0, t220, t232, 0u32, &mut x45, &mut x46);
				x47 = bsl_r(t220, t233, x47);
				let t234 = cne_r(t233, t0);
				let t235 = cne_r(x47, t32);
				let t236 = and_r(t234, t235);
				t220 = and_r(t220, t236);
				if !(any(&t220)) { break; }
				x48 = 0u32;
				let mut t237 = t220;
				loop {
					// Lanes part: each its own rounds.
					let t238 = splat(x48);
					let t239 = clt_r(t238, x47);
					t237 = and_r(t237, t239);
					if !(any(&t237)) { break; }
					let t240: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x46[r], vnegq_s32(vdupq_n_s32((((8u32).wrapping_mul(x48)) & 31) as i32))));
					let t241: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t240[r], vdupq_n_u32(255)));
					let t242 = ix_on(t237, t24);
					let t243 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t242, 16);
					let t244 = add64(x44, splat64(1u64));
					let t245 = x44;
					x44 = bsl_w(t237, t244, x44);
					let t246 = add64(t243, t245);
					sta_u8(t246, t237, t241);
					let t247 = and_r(t237, live);
					let t248 = x48;
					x48 = (x48).wrapping_add(1u32);
				}
			}
			let t249: [uint32x4_t; 8] = lo(x38_0);
			let t250 = add64(x40, cat_w(t249, [Z; 8]));
			let t251: [uint32x4_t; 8] = lo(x36);
			let t252 = add64(t250, cat_w(t251, [Z; 8]));
			let t253 = ix_on(t216, t24);
			let t254 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t253, 16);
			let t255 = i259c5b2d5cdd4e9a(l, lid0, t216, (t20.as_ptr() as *const u8), 0u32, 64u32, 8u32);
			let t256: [uint32x4_t; 8] = lo(x37_0);
			let t257 = add64(x39, cat_w(t256, [Z; 8]));
			let t258 = mul64(splat64(8u64), t257);
			let t259 = add64(t255, t258);
			let t260 = add64(t254, t259);
			sta_u64(t260, t216, t252);
			let t261 = ix_on(t216, t24);
			let t262 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t261, 16);
			let t263 = i259c5b2d5cdd4e9a(l, lid0, t216, (t20.as_ptr() as *const u8), 0u32, 72u32, 8u32);
			let t264: [uint32x4_t; 8] = lo(x37_0);
			let t265 = add64(x39, cat_w(t264, [Z; 8]));
			let t266 = mul64(splat64(8u64), t265);
			let t267 = add64(t263, t266);
			let t268 = add64(t262, t267);
			sta_u64(t268, t216, x30);
			let t269 = add64(x22, x39);
			let t270: [uint32x4_t; 8] = lo(x37_0);
			let t271 = add64(t269, cat_w(t270, [Z; 8]));
			let t272: [uint32x4_t; 8] = lo(t271);
			x43 = bsl_r(t216, t272, x43);
		}
		let t273 = (x26 as *mut u32).add((x9) as usize);
		if all(&t47) {
			vst1q_u32(t273.add(0), x43[0]);
			vst1q_u32(t273.add(4), x43[1]);
			vst1q_u32(t273.add(8), x43[2]);
			vst1q_u32(t273.add(12), x43[3]);
			vst1q_u32(t273.add(16), x43[4]);
			vst1q_u32(t273.add(20), x43[5]);
			vst1q_u32(t273.add(24), x43[6]);
			vst1q_u32(t273.add(28), x43[7]);
		} else {
			stj_u32(t47, x43, |j| t273.add(j) as *mut u8);
		}
		let mut t274 = [Z; 8];
		let t275 = and_r(t47, x42);
		let t276 = bic_r(t47, x42);
		{
			t274 = bsl_r(t275, t27, t274);
		}
		{
			t274 = bsl_r(t276, t0, t274);
		}
		x49 = i7f7a5196cb109211(l, lid0, t47, t274, x9, x10, arg8);
		let mut t277 = [Z; 8];
		let t278 = and_r(t47, x42);
		let t279 = bic_r(t47, x42);
		{
			t277 = bsl_r(t278, x36, t277);
		}
		{
			t277 = bsl_r(t279, t0, t277);
		}
		x50 = i7f7a5196cb109211(l, lid0, t47, t277, x9, x10, arg8);
		ib94e29d335e87dd6(l, lid0, t47);
		let t280 = iota(x9);
		let t281 = ceq_r(t280, t0);
		let t282 = splat(if ((x49) > (0u32)) { u32::MAX } else { 0 });
		let t283 = and_r(t281, t282);
		let t284 = and_r(t47, t283);
		if any(&t284) {
			x51 = i259c5b2d5cdd4e9a(l, lid0, t284, (t20.as_ptr() as *const u8), 0u32, 80u32, 8u32);
			x52 = i044d2751e96232d5(l, lid0, t284, (t20.as_ptr() as *const u8), 0u32, 48u32);
			x53 = x39;
			let mut t285 = t284;
			loop {
				// Lanes part: each its own rounds.
				let t286 = add64(x39, splat64(((x49) as u64)));
				let t287 = lt64(x53, t286);
				t285 = and_r(t285, t287);
				if !(any(&t285)) { break; }
				let t288 = ix_on(t285, t24);
				let t289 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t288, 16);
				let t290 = i259c5b2d5cdd4e9a(l, lid0, t285, (t20.as_ptr() as *const u8), 0u32, 72u32, 8u32);
				let t291 = mul64(splat64(8u64), x53);
				let t292 = add64(t290, t291);
				let t293 = add64(t289, t292);
				x54 = lda_u64(t293, t285);
				x55 = and_r(x54, x52);
				loop {
					// Rounds of one condition: every lane goes on.
					let t294 = ix_on(t285, t24);
					let t295 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t294, 16);
					let t296 = mul64(splat64(8u64), x55);
					let t297 = add64(x51, t296);
					let t298 = add64(t295, t297);
					let t299 = lda_u64(t298, t285);
					let t300 = ne64(t299, splat64(0u64));
					let t301 = and_r(t300, t285);
					if !(any(&t301)) { break; }
					let t302 = add64(x55, splat64(1u64));
					x55 = and_r(t302, x52);
				}
				let t303 = and_r(x54, splat64(18446744069414584320u64));
				let t304 = add64(x22, x53);
				let t305 = add64(t304, splat64(1u64));
				let t306 = orr_r(t303, t305);
				let t307 = ix_on(t285, t24);
				let t308 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t307, 16);
				let t309 = mul64(splat64(8u64), x55);
				let t310 = add64(x51, t309);
				let t311 = add64(t308, t310);
				sta_u64(t311, t285, t306);
				let t312 = and_r(t285, live);
				let t313 = add64(x53, splat64(1u64));
				let t314 = x53;
				x53 = bsl_w(t312, t313, x53);
			}
			let t315 = add64(x41, splat64(((x49) as u64)));
			let t316 = ix_on(t284, t24);
			let t317 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t316, 16);
			let t318 = ix_on(t284, t24);
			let t319 = ld_u64(((t20.as_ptr() as *const u8)).wrapping_add((8u64) as usize) as *const u8, t318, 16);
			let t320 = add64(t319, splat64(56u64));
			let t321 = add64(t317, t320);
			sta_u64(t321, t284, t315);
			let t322 = add64(x40, splat64(((x50) as u64)));
			let t323 = ix_on(t284, t24);
			let t324 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t323, 16);
			let t325 = ix_on(t284, t24);
			let t326 = ld_u64(((t20.as_ptr() as *const u8)).wrapping_add((8u64) as usize) as *const u8, t325, 16);
			let t327 = add64(t326, splat64(40u64));
			let t328 = add64(t324, t327);
			sta_u64(t328, t284, t322);
			let t329 = add64(x39, splat64(((x49) as u64)));
			let t330 = ix_on(t284, t24);
			let t331 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t330, 16);
			let t332 = ix_on(t284, t24);
			let t333 = ld_u64(((t20.as_ptr() as *const u8)).wrapping_add((8u64) as usize) as *const u8, t332, 16);
			let t334 = add64(t333, splat64(32u64));
			let t335 = add64(t331, t334);
			sta_u64(t335, t284, t329);
		}
		ib94e29d335e87dd6(l, lid0, t47);
		let t336 = cne_r(x29_28, t32);
		let t337 = and_r(x29_24, t336);
		let t338 = and_r(t47, t337);
		if any(&t338) {
			x56 = x31;
			let t339 = mvn_r(x29_25);
			let t340 = ceq_r(x31, t32);
			let t341 = and_r(t339, t340);
			let t342 = and_r(t338, t341);
			if any(&t342) {
				let mut t343 = [[0u8; 32]; 32];
				let t344 = words8(x29_0);
				let t345 = words8(x29_4);
				let t346 = words8(x29_8);
				let t347 = words8(x29_12);
				let t348 = words8(x29_16);
				let t349 = words8(x29_20);
				let t350 = words8(x29_24);
				let t351 = words8(x29_25);
				let t352 = words8(x29_26);
				let t353 = words8(x29_28);
				for j in 0..32 { (t343[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t344[j]); (t343[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t345[j]); (t343[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t346[j]); (t343[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t347[j]); (t343[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t348[j]); (t343[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t349[j]); (t343[j].as_mut_ptr().add(24) as *mut bool).write_unaligned((t350[j] != 0)); (t343[j].as_mut_ptr().add(25) as *mut bool).write_unaligned((t351[j] != 0)); (t343[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(((t352[j]) as u16)); (t343[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t353[j]); }
				x57 = i9217b549b893b8f7(l, lid0, t342, (t20.as_ptr() as *const u8), 0u32, (t343.as_ptr() as *const u8), 0u32, x30);
				let t354 = cne_r(x57, t32);
				let t355 = add64(x22, x39);
				let t356: [uint32x4_t; 8] = lo(x37_0);
				let t357 = add64(t355, cat_w(t356, [Z; 8]));
				let t358: [uint32x4_t; 8] = lo(x57);
				let t359 = lt64(cat_w(t358, [Z; 8]), t357);
				let t360 = and_r(t354, t359);
				let mut t361 = [Z; 8];
				let t362 = and_r(t342, t360);
				let t363 = bic_r(t342, t360);
				{
					t361 = bsl_r(t362, x57, t361);
				}
				{
					t361 = bsl_r(t363, t0, t361);
				}
				x56 = bsl_r(t342, t361, x56);
			}
			let t364 = bic_r(t338, t341);
			if any(&t364) {
				let t365 = and_r(t364, x35);
				{
					x56 = bsl_r(t365, x43, x56);
				}
				let t366 = bic_r(t364, x35);
				if any(&t366) {
					let t367 = and_r(t366, x32);
					if any(&t367) {
						let t368 = ix_on(t367, x33);
						let t369 = x26 as *const u32;
						let mut t370 = [Z; 8];
						let t371 = words8(t368);
						t370 = ldj_u32(|j| t369.add(t371[j] as usize) as *const u8);
						x56 = bsl_r(t367, t370, x56);
					}
				}
			}
			let t372: [uint32x4_t; 8] = lo(x29_28);
			let t373 = add64(x17, cat_w(t372, [Z; 8]));
			sta_u32(t373, t338, x56);
		}
		i5fd0095a33e0e8fd(l, lid0, t47);
		let t374 = and_r(t47, live);
		x27 = (x27).wrapping_add(x10);
	}
}

/// `clif_f16_start`.
#[inline(never)]
pub(super) unsafe fn ibe6b9862bcfdec7a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = ifa9be41c1587e377(l, lid0, live, x0, x1, x2);
	let t1 = add64(x1, splat64(((((92u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)));
	let t2 = lda_u32(t1, live);
	res = ic66877c3eb8a5d9c(l, lid0, live, t0, t2);
	return res;
}

/// `merge_passes_items_n`.
#[inline(never)]
pub(super) unsafe fn ibe6ccaea00db1686(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6_36 = [Z; 8];
	let [mut x8, mut x7_0] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i6a028b45a56b99f1(l, lid0, live, arg0, x1, x2, ((0i32) != 0));
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(((arg0) as usize as u64));
	let t4 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i335cdf2d5e145d93(l, lid0, live, t3, t4);
	let t6 = i07cae3d296f5f096(l, lid0, live, t5, x6_36);
	let t7 = ix_on(live, t1);
	x7_0 = ld_u64((t6.as_ptr() as *const u8) as *const u8, t7, 64);
	let t8 = addrs_w(x7_0, live);
	let t9 = splat64(((arg0) as usize as u64));
	let t10 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t9, t10);
	let t11 = addrs_w(x8, live);
	let t12 = splat(12u32);
	res = ief2a7f47b6ddd250(l, lid0, live, x7_0, t12, x6_36);
	return res;
}

/// `rr_sym_at`.
#[inline(never)]
pub(super) unsafe fn ibf22aa903e7bac76(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(16u64));
	let t1 = lda_u64(t0, live);
	let t2 = add64(t1, splat64(344u64));
	let t3 = lda_u32(t2, live);
	let t4 = add64(x0, splat64(16u64));
	let t5 = lda_u64(t4, live);
	let t6 = add64(t5, splat64(348u64));
	let t7 = lda_u32(t6, live);
	let t8 = add_r(t3, t7);
	let t9 = splat(7u32);
	let t10 = add_r(t8, t9);
	let t11 = splat(!(7u32));
	let t12 = and_r(t10, t11);
	let t13 = splat(488u32);
	let t14 = add_r(t13, t12);
	let t15 = splat(8u32);
	let t16 = mul_r(t15, x1);
	let t17 = add_r(t14, t16);
	res = cat_w(lo(t17), [Z; 8]);
	return res;
}

/// `rr_text`.
#[inline(never)]
pub(super) unsafe fn ibf2760d840ca6527(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 24]; 32] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [[Z; 8]; 2];
	let mut x2_0 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	if !any(&live) { return res; }
	x2_0 = splat64((((0usize as *const u8)) as usize as u64));
	let t0 = addrs_w(x2_0, live);
	let t1 = [Z; 8];
	x2_8 = t1;
	x2_12 = t1;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	let t2 = addrs_w(x0, live);
	x2_0 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	let t3 = addrs_w(x2_0, live);
	let t4 = add64(x0, splat64(8u64));
	let t5: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((8u64) as u64 as usize));
	let t6 = ldj_u64(|j| (t5[j] as *const u8) as *const u8);
	let t7 = add64(x0, splat64(32u64));
	let t8: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((32u64) as u64 as usize));
	x2_8 = ibe6b9862bcfdec7a(l, lid0, live, t6, t7, x1);
	let t9 = add64(x0, splat64(8u64));
	let t10: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((8u64) as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12 = add64(x0, splat64(32u64));
	let t13: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((32u64) as u64 as usize));
	x2_12 = i54aefff6a36a50e7(l, lid0, live, t11, t12, x1);
	x2_16 = ((0i32) != 0);
	let mut t14 = [[0u8; 24]; 32];
	let t15 = words16(x2_0);
	let t16 = words8(x2_8);
	let t17 = words8(x2_12);
	for j in 0..32 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t15[32 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8)); (t14[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t16[j]); (t14[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t17[j]); (t14[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t14[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t14[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t14[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..32 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `consolidate_digests_items_n`.
#[inline(never)]
pub(super) unsafe fn ibf56bb0be00d5918(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x6_36 = [Z; 8];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i6a028b45a56b99f1(l, lid0, live, arg0, x1, x2, ((1i32) != 0));
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(((arg0) as usize as u64));
	let t4 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i335cdf2d5e145d93(l, lid0, live, t3, t4);
	let t6 = i07cae3d296f5f096(l, lid0, live, t5, x6_36);
	let t7 = splat64(((arg0) as usize as u64));
	let t8 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	let t10 = i1a6450ccb336631b(l, lid0, live, (t6.as_ptr() as *const u8), 0u32);
	let mut t11 = [Z; 8];
	let t12 = and_r(live, t10);
	let t13 = bic_r(live, t10);
	{
		let t14 = [Z; 8];
		t11 = bsl_r(t12, t14, t11);
	}
	if any(&t13) {
		let t15 = i8f5c2dc3a8947b95(l, lid0, t13, (t6.as_ptr() as *const u8), 0u32);
		let t16 = splat(64u32);
		let t17 = add_r(t15, t16);
		let t18 = splat(1u32);
		let t19 = sub_r(t17, t18);
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-6)));
		t11 = bsl_r(t13, t20, t11);
	}
	res = t11;
	return res;
}

/// `sk_labels_begin`.
#[inline(never)]
pub(super) unsafe fn ibf92febd3aae6df2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = add64(x0, splat64(48u64));
	let t1 = splat64(128u64);
	sta_u64(t0, live, t1);
	x1 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x1) < (128u32))) { break; }
		let t2 = add64(x0, splat64(18768u64));
		let t3 = add64(t2, splat64((((x1) as u64)).wrapping_mul(16u64)));
		let t4 = add64(t3, splat64((0u64).wrapping_mul(8u64)));
		let t5 = splat64(((-1i64) as u64));
		sta_u64(t4, live, t5);
		let t6 = add64(x0, splat64(18768u64));
		let t7 = add64(t6, splat64((((x1) as u64)).wrapping_mul(16u64)));
		let t8 = add64(t7, splat64((1u64).wrapping_mul(8u64)));
		let t9 = splat64(((0i64) as u64));
		sta_u64(t8, live, t9);
		let t10 = x1;
		x1 = (x1).wrapping_add(1u32);
	}
	let t11 = add64(x0, splat64(72u64));
	let t12 = splat64(0u64);
	sta_u64(t11, live, t12);
	let t13 = add64(x0, splat64(64u64));
	sta_u64(t13, live, t12);
	let t14 = add64(x0, splat64(56u64));
	sta_u64(t14, live, t12);
	let t15 = add64(x0, splat64(8u64));
	let t16 = splat64(2u64);
	sta_u64(t15, live, t16);
	let t17 = add64(x0, splat64(16u64));
	let t18 = splat64(18446744073709551615u64);
	sta_u64(t17, live, t18);
}

/// `cache_grows`.
#[inline(never)]
pub(super) unsafe fn ic0f0cd35414bbaff(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(368u64));
	let t1 = lda_u64(t0, live);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = splat(1u32);
	let t4 = add_r(t2, t3);
	let t5 = splat(2u32);
	let t6 = mul_r(t5, t4);
	let t7 = i957dd3e86c77cd55(l, lid0, live, x0);
	res = cgt_r(t6, t7);
	return res;
}

/// `rel_get`.
#[inline(always)]
pub(super) unsafe fn ic1149f1f04a29b47(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	res = i28d4ae83c05f4777(l, lid0, live, x0, 0u64, x1, x2, 0u64);
	return res;
}

/// `clif_rel_group`.
#[inline(never)]
pub(super) unsafe fn ic15f29c3462690ea(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u64, x2: [uint32x4_t; 8], x3: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x4: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u64 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let [mut x5, mut x9, mut x17, mut x19, mut x24, mut x32, mut x33, mut x34] = [[Z; 8]; 8];
	let [mut x6, mut x7, mut x8, mut x10, mut x13, mut x14, mut x15, mut x16, mut x18, mut x22, mut x23, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x35, mut x36, mut x37, mut x38, mut x39] = [[Z; 16]; 23];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x4 = 0u64;
	x5 = [Z; 8];
	let t0 = splat64(0u64);
	x6 = t0;
	x7 = t0;
	x8 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = add64(x0, splat64((x4).wrapping_add(112u64)));
	x9 = lda_u32(t1, live);
	x10 = sx64(x9);
	x11 = (x4).wrapping_add(112u64);
	x12 = ((x11) & (18446744073709551608u64));
	x13 = mul64(x10, splat64(8u64));
	x14 = add64(splat64(x12), x13);
	x15 = cat_w(lo(x5), [Z; 8]);
	x16 = mul64(x15, splat64(120u64));
	x7 = add64(x14, x16);
	let t2 = add64(x7, splat64(36u64));
	let t3 = add64(x0, t2);
	x17 = lda_u32(t3, live);
	x18 = cat_w(lo(x17), [Z; 8]);
	let t4 = eq64(x18, splat64(0u64));
	x19 = core::array::from_fn(|r| vshrq_n_u32::<31>(t4[r]));
	let t5 = splat(((0i32) as u32));
	let t6 = cne_r(x19, t5);
	let t7 = and_r(live, t6);
	{
		x20 = 0u64;
		x21 = x20;
		let t8 = splat64(x21);
		x8 = bsl_w(t7, t8, x8);
	}
	let t9 = bic_r(live, t6);
	{
		let t10 = add64(x7, splat64(24u64));
		let t11 = add64(x0, t10);
		x22 = lda_u64(t11, t9);
		x23 = and_r(x6, x22);
		let t12 = add64(x7, splat64(32u64));
		let t13 = add64(x0, t12);
		x24 = lda_u32(t13, t9);
		x25 = sx64(x24);
		x26 = add64(x7, splat64(32u64));
		x27 = and_r(x26, splat64(18446744073709551612u64));
		x28 = mul64(x25, splat64(4u64));
		x29 = add64(x27, x28);
		x30 = shl64(x23, ((2u64) as u32));
		x31 = add64(x29, x30);
		let t14 = add64(x0, x31);
		x32 = lda_u32(t14, t9);
		let t15 = add64(x31, splat64(4u64));
		let t16 = add64(x0, t15);
		x33 = lda_u32(t16, t9);
		x34 = sub_r(x33, x32);
		x35 = cat_w(lo(x32), [Z; 8]);
		x36 = shl64(x35, ((32u64) as u32));
		x37 = cat_w(lo(x34), [Z; 8]);
		x38 = orr_r(x36, x37);
		x39 = x38;
		x8 = bsl_w(t9, x39, x8);
	}
	res = x8;
	return res;
}

/// `docs_seal`.
#[inline(never)]
pub(super) unsafe fn ic1b8cb801d310eeb(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(64u32);
	let t1 = mul_r(t0, x1);
	let t2 = splat(32u32);
	let t3 = add_r(t2, t1);
	let t4 = add64(x0, splat64(320u64));
	let t5 = cat_w(lo(t3), [Z; 8]);
	sta_u64(t4, live, t5);
	let t6 = add64(x0, splat64(328u64));
	let t7 = cat_w(lo(x1), [Z; 8]);
	sta_u64(t6, live, t7);
}

/// `ukl_tg_exclusive_sum_u64`.
#[inline(never)]
pub(super) unsafe fn ic2068e7040612fbd(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: u32, x2: u32, arg8_x3: *const u8) -> [[u8; 16]; 32] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14_8: u64 = 0;
	let [mut x7, mut x9, mut x14_0] = [[Z; 16]; 3];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 16]; 32] = [[0u8; 16]; 32];
	x4 = (x1 & 31u32);
	x5 = (x1 >> 5);
	x6 = (x2).checked_div(32u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x8) < (32u32))) { break; }
		x9 = iadf79724ebd4bb05(l, lid0, x7, x8);
		if ((x4) as u64 + 31) < ((x8) as u64) {
		} else if (((x4) as u64 + 31) <= u32::MAX as u64 && ((x4) as u64) >= ((x8) as u64)) {
			x7 = add64(x7, x9);
		} else {
			// Lanes part: the chunk's lanes on both sides of the bound.
			let t0 = iota(x4);
			let t1 = splat(x8);
			let t2 = cge_r(t0, t1);
			let t3 = and_r(live, t2);
			{
				let t4 = add64(x7, x9);
				x7 = bsl_w(t3, t4, x7);
			}
		}
		x8 = (x8).wrapping_shl((1u32) as u32);
	}
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((31u32) as u64) < ((x4) as u64) || ((31u32) as u64) > ((x4) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t5 = iota(x4);
		let t6 = splat(31u32);
		let t7 = ceq_r(t5, t6);
		let t8 = and_r(live, t7);
		{
			let t9: [uint32x4_t; 8] = lo(x7);
			let t10 = bits(&t8);
			if t10 != 0 {
			    let j = 31 - t10.leading_zeros() as usize;
			    (arg8_x3.wrapping_add(((((2u32).wrapping_mul(x5)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t9)[j]);
			}
			let t11 = shr64(x7, ((32u64) as u32));
			let t12: [uint32x4_t; 8] = lo(t11);
			let t13 = bits(&t8);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (arg8_x3.wrapping_add((((((2u32).wrapping_mul(x5)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t12)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x10 = 0u64;
	x11 = 0u64;
	x12 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x12) < (x6))) { break; }
		x13 = ((((((arg8_x3.wrapping_add((((((2u32).wrapping_mul(x12)).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)).wrapping_shl((32u64) as u32)) | ((((arg8_x3.wrapping_add(((((2u32).wrapping_mul(x12)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64)));
		let t14: u64;
		if ((x12) < (x5)) {
			t14 = x13;
		} else {
			t14 = 0u64;
		}
		x10 = (x10).wrapping_add(t14);
		x11 = (x11).wrapping_add(x13);
		let t15 = x12;
		x12 = (x12).wrapping_add(1u32);
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	let t16 = add64(splat64(x10), x7);
	x14_0 = sub64(t16, x0);
	x14_8 = x11;
	let mut t17 = [[0u8; 16]; 32];
	let t18 = words16(x14_0);
	for j in 0..32 { (t17[j].as_mut_ptr().add(0) as *mut u64).write_unaligned(((t18[32 + j] as u64) << 32 | t18[j] as u64)); (t17[j].as_mut_ptr().add(8) as *mut u64).write_unaligned(x14_8); }
	for j in 0..32 { { res[j] = (((t17.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `ukl_atomic_add_at`.
#[inline(always)]
pub(super) unsafe fn ic336b051b6f0f2e9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i859f495cc828a1fd(l, lid0, live, x0, x1);
	let t1 = splat(x2);
	res = i80271ceade114d9a(l, lid0, live, t0, t1);
	return res;
}

/// `merge_sort_items_inner`.
#[inline(never)]
pub(super) unsafe fn ic344707e4de4ad16(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t11 = i1d56286c7b7ddc97(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `order_rank_items_n`.
#[inline(never)]
pub(super) unsafe fn ic3c23283288f4f6d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let [mut x6_92, mut x6_120] = [[Z; 8]; 2];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i557b9e2ec4ebb98f(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_92 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(92) as *const u8, t2, 128);
	let t3 = ix_on(live, t1);
	let t4 = ld_u8((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t3, 128);
	x6_120 = tst_r(t4, t4);
	let t5 = splat64(((arg0) as usize as u64));
	let t6 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i335cdf2d5e145d93(l, lid0, live, t5, t6);
	let t7 = addrs_w(x7, live);
	let mut t8 = [Z; 8];
	let t9 = and_r(live, x6_120);
	let t10 = bic_r(live, x6_120);
	{
		let t11 = [Z; 8];
		t8 = bsl_r(t9, t11, t8);
	}
	{
		t8 = bsl_r(t10, x6_92, t8);
	}
	res = t8;
	return res;
}

