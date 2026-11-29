//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `sk_remove`.
pub(super) unsafe fn i4e9b8e7145a242db(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, mut x2: u64) {
	let t0 = splat64(x2);
	let mut x2_w: R<16> = t0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x10: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x4, mut x9, mut x11] = [Z8; 3];
	let [mut x3, mut x8] = [Z16; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t1 = addrs_w(x0, live);
	let t2 = ldj_u64(|j| (t1[j] as *const u8) as *const u8);
	let t3 = lt64(x2_w, t2);
	let mut t4 = Z16;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		t4 = bsl_w(t5, x2_w, t4);
	}
	{
		let t7 = ldj_u64(|j| (t1[j] as *const u8) as *const u8);
		t4 = bsl_w(t6, t7, t4);
	}
	x2_w = t4;
	let t8 = eq64(x2_w, splat64(0u64));
	let t9 = t8 & live;
	if any(&t9) {
		return;
	}
	x3 = ie470f66fecb60874(l, lid0, live, x1);
	x4 = i26b8899bbd894cbb(l, lid0, live, x3);
	x5 = icdecb7ce71921e31(l, lid0, live, x3);
	let t10 = splat64(0u64) - x2_w;
	i363ca48f3b8439de(l, lid0, live, x0, x3, t10);
	let t11 = ldj_u64(|j| (t1[j] as *const u8) as *const u8);
	let t12 = t11 - x2_w;
	sta_u64(x0, live, t12);
	let t13 = x0 + splat64(8u64);
	let t14: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(8u64 as u64 as usize));
	let t15 = ldj_u64(|j| (t14[j] as *const u8) as *const u8);
	let t16 = eq64(t15, splat64(2u64));
	let t17 = t16 & live;
	if any(&t17) {
		idad60df83581d517(l, lid0, live, x0, x1, x2_w);
	} else {
		let t18 = x0 + splat64(8u64);
		let t19: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(8u64 as u64 as usize));
		let t20 = ldj_u64(|j| (t19[j] as *const u8) as *const u8);
		let t21 = eq64(t20, splat64(1u64));
		let t22 = t21 & live;
		if any(&t22) {
			i5ada5d3e6a189e3d(l, lid0, live, x0, x1, x2_w);
		} else {
			let t23 = x0 + splat64(8u64);
			let t24: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(8u64 as u64 as usize));
			let t25 = ldj_u64(|j| (t24[j] as *const u8) as *const u8);
			let t26 = eq64(t25, splat64(0u64));
			let t27 = t26 & live;
			if any(&t27) {
				let t28 = i264bff052c7e5ed0(l, lid0, live, x0, x1, x2_w);
				let t29 = ne64(t28, splat64(0i64 as u64));
				let t30 = t29 & live;
				if any(&t30) {
					return;
				}
				x6 = 0u32;
				loop {
					if !(x6 < 256u32) { break; }
					let t31 = x0 + splat64(80u64);
					let t32: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(80u64 as u64 as usize));
					let t33 = t31 + splat64(x6 as u64);
					let t34: [usize; 32] = core::array::from_fn(|j| t32[j].wrapping_add((x6 as u64) as u64 as usize));
					let t35 = splat(0u8 as u32);
					sta_u8(t33, live, t35);
					let t36 = x6;
					x6 = x6.wrapping_add(1u32);
				}
				x7 = 0u32;
				let mut t37 = live;
				loop {
					let t38 = x0 + splat64(16u64);
					let t39: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(16u64 as u64 as usize));
					let t40 = ldj_u64(|j| (t39[j] as *const u8) as *const u8);
					let t41 = lt64(splat64(x7 as u64), t40);
					t37 = t37 & t41;
					if !any(&t37) { break; }
					let mut t42 = Z8;
					let t43 = x0 + splat64(1360u64);
					let t44: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(1360u64 as u64 as usize));
					let t45 = t43 + splat64((x7 as u64).wrapping_mul(16u64));
					let t46: [usize; 32] = core::array::from_fn(|j| t44[j].wrapping_add((x7 as u64).wrapping_mul(16u64) as u64 as usize));
					let t47 = t45 + splat64(1u64.wrapping_mul(8u64));
					let t48: [usize; 32] = core::array::from_fn(|j| t46[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
					let t49 = ldj_u64(|j| (t48[j] as *const u8) as *const u8);
					let t50 = ge64s(splat64(0i64 as u64), t49);
					let t51 = t50 & t37;
					if any(&t51) {
						t42 = t42 | t37;
					}
					let t52: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t37[r], live[r]), t42[r])));
					if any(&t52) {
						let t53 = x0 + splat64(1360u64);
						let t54: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(1360u64 as u64 as usize));
						let t55 = t53 + splat64((x7 as u64).wrapping_mul(16u64));
						let t56: [usize; 32] = core::array::from_fn(|j| t54[j].wrapping_add((x7 as u64).wrapping_mul(16u64) as u64 as usize));
						let t57 = t55 + splat64(0u64.wrapping_mul(8u64));
						let t58: [usize; 32] = core::array::from_fn(|j| t56[j].wrapping_add(0u64.wrapping_mul(8u64) as u64 as usize));
						let t59 = ldj_u64(|j| (t58[j] as *const u8) as *const u8);
						x8 = ie470f66fecb60874(l, lid0, t37, t59);
						x9 = i26b8899bbd894cbb(l, lid0, t37, x8);
						x10 = icdecb7ce71921e31(l, lid0, t37, x8);
						let t60 = x0 + splat64(80u64);
						let t61: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(80u64 as u64 as usize));
						let t62: R<8> = lo(x9);
						let t63 = t60 + cat_w(t62, Z8);
						let t64 = lda_u8(t63, t37);
						let t65 = splat(x10);
						let t66 = cgt_r(t65, t64);
						let t67 = t66 & t37;
						if any(&t67) {
							let t68 = x0 + splat64(80u64);
							let t69: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(80u64 as u64 as usize));
							let t70: R<8> = lo(x9);
							let t71 = t68 + cat_w(t70, Z8);
							let t72 = splat((x10 as u8) as u32);
							sta_u8(t71, t37, t72);
						}
					}
					let t73 = t37 & live;
					let t74 = x7;
					x7 = x7.wrapping_add(1u32);
				}
			} else {
				x11 = iddba0acdbad5ec7f(l, lid0, live, x4, x5);
				let t75 = x0 + splat64(51536u64);
				let t76: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(51536u64 as u64 as usize));
				let t77: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
				let t78: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
				let t79 = cat_w(t77, t78);
				let t80 = t75 + t79;
				let t81 = lda_u32(t80, live);
				let t82: R<8> = lo(x2_w);
				let t83 = cgt_r(t81, t82);
				let mut t84 = Z8;
				let t85 = live & t83;
				let t86 = live & !t83;
				{
					let t87 = x0 + splat64(51536u64);
					let t88: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(51536u64 as u64 as usize));
					let t89: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
					let t90: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
					let t91 = cat_w(t89, t90);
					let t92 = t87 + t91;
					let t93 = lda_u32(t92, t85);
					let t94: R<8> = lo(x2_w);
					let t95 = t93 - t94;
					t84 = bsl_r(t85, t95, t84);
				}
				{
					let t96 = Z8;
					t84 = bsl_r(t86, t96, t84);
				}
				let t97 = x0 + splat64(51536u64);
				let t98: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(51536u64 as u64 as usize));
				let t99: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
				let t100: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
				let t101 = cat_w(t99, t100);
				let t102 = t97 + t101;
				sta_u32(t102, live, t84);
				let t103: u32;
				if ((x5) < (32u32)) {
					t103 = x5;
				} else {
					t103 = 32u32;
				}
				x12 = t103;
				let t104 = x0 + splat64(51536u64);
				let t105: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(51536u64 as u64 as usize));
				let t106: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x11[r])));
				let t107: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x11[r])));
				let t108 = cat_w(t106, t107);
				let t109 = t104 + t108;
				let t110 = lda_u32(t109, live);
				let t111 = Z8;
				let t112 = ceq_r(t110, t111);
				let t113 = x0 + splat64(80u64);
				let t114: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(80u64 as u64 as usize));
				let t115: R<8> = lo(x4);
				let t116 = t113 + cat_w(t115, Z8);
				let t117 = lda_u8(t116, live);
				let t118 = splat(x12);
				let t119 = cge_r(t118, t117);
				let t120 = t112 & t119;
				let t121 = t120 & live;
				if any(&t121) {
					let t122 = i49542cd2063b140d(l, lid0, live, x0, x4);
					let t123 = x0 + splat64(80u64);
					let t124: [usize; 32] = core::array::from_fn(|j| t1[j].wrapping_add(80u64 as u64 as usize));
					let t125: R<8> = lo(x4);
					let t126 = t123 + cat_w(t125, Z8);
					let t127 = splat(t122 as u32);
					sta_u8(t126, live, t127);
				}
			}
		}
	}
}

/// `replaced_one`.
pub(super) unsafe fn i4f2001f47aaf6ffa(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: u32, x2: R<16>, x3: R<8>, x4: u32, x5: u32, x6: R<16>, x7: R<8>) -> R<8> {
	let mut x8 = [[0u8; 112]; 32];
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x9, mut x10, mut x11] = [Z8; 3];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i692add01555605f3(l, lid0, live, x2, x3);
	let t1 = splat(0i32 as u32);
	let t2: R<8> = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t0[r]), vreinterpretq_s32_u32(t1[r]))));
	let t3 = live & t2;
	{
		let t4 = Z8;
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = Z8;
		let t6 = i3030b5bb4997407d(l, lid0, live, x2, x3, t5);
		let t7 = i11adeac4ce794e32(l, lid0, live, arg0, x1, 0u32, t6);
		let t8 = words8(live);
		for j in 0..32 { if t8[j] != 0 { core::ptr::copy(((t7.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *mut u8, 112); } }
		let t9 = iota(0u32);
		let t10: R<8> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
		let t11: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
		let t12 = cat_w(lo(t10), lo(t11));
		let t13 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t12;
		let t14 = cat_w(lo(t13), hi(t13));
		x9 = iaf24b82921555732(l, lid0, live, t14);
		let mut t15 = live;
		loop {
			let t16 = splat(4294967295u32);
			let t17 = cne_r(x9, t16);
			t15 = t15 & t17;
			if !any(&t15) { break; }
			let t18 = idcd04cb591c3a17b(l, lid0, t15, arg0, x1, x9, x2, x3, x4);
			let t19 = t15 & t18;
			{
				res = bsl_r(t19, t5, res);
				live = live & !t19;
			}
			let t20 = t15 & live;
			let t21: R<8> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
			let t22: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
			let t23 = cat_w(lo(t21), lo(t22));
			let t24 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t23;
			let t25 = cat_w(lo(t24), hi(t24));
			x9 = iaf24b82921555732(l, lid0, t20, t25);
			t15 = t15 & live;
		}
		if any(&live) {
			x10 = t5;
			if ((x5) > (0u32)) {
				let t26 = i3030b5bb4997407d(l, lid0, live, x2, x3, t5);
				let t27 = i11adeac4ce794e32(l, lid0, live, arg0, x1, 0u32, t26);
				let t28 = words8(live);
				for j in 0..32 { if t28[j] != 0 { core::ptr::copy(((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *mut u8, 112); } }
				let t29: R<8> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
				let t30: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
				let t31 = cat_w(lo(t29), lo(t30));
				let t32 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t31;
				let t33 = cat_w(lo(t32), hi(t32));
				x11 = iaf24b82921555732(l, lid0, live, t33);
				let mut t34 = live;
				loop {
					let t35 = splat(4294967295u32);
					let t36 = cne_r(x11, t35);
					t34 = t34 & t36;
					if !any(&t34) { break; }
					let t37 = idcd04cb591c3a17b(l, lid0, t34, arg0, x1, x11, x2, x3, x5);
					let t38 = t34 & t37;
					if any(&t38) {
						let t39 = ne64(x6, splat64(0u64));
						let t40 = t38 & t39;
						if any(&t40) {
							x12 = 0u32;
							loop {
								if !(x12 < x4) { break; }
								let t41 = x7 + x10;
								let t42 = splat64(arg0 as usize as u64);
								let t43 = splat(x1);
								let t44 = splat(x12);
								let t45 = i0ab755b231253cb0(l, lid0, t40, t42, t43, x11, t44);
								ic3475f98e8ec8a03(l, lid0, t40, x6, t41, x12, t45);
								let t46 = x12;
								x12 = x12.wrapping_add(1u32);
							}
							let t47 = x7 + x10;
							let t48 = splat((-1i32) as u32);
							i60a6117cd69cc18e(l, lid0, t40, x6, t47, t48);
						}
						let t49 = x10;
						x10 = x10 - t38;
					}
					let t50 = t34 & live;
					let t51: R<8> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(112))));
					let t52: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(112))));
					let t53 = cat_w(lo(t51), lo(t52));
					let t54 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t53;
					let t55 = cat_w(lo(t54), hi(t54));
					x11 = iaf24b82921555732(l, lid0, t50, t55);
				}
			} else {
				x13 = 0u32;
				x14 = i866cfd77ea063483(l, lid0, live, arg0, x1);
				loop {
					if !(x13 < x14) { break; }
					let t56 = splat64(arg0 as usize as u64);
					let t57 = splat(x1);
					let t58 = splat(x13);
					let t59 = i93dc9b9e9d6f96a3(l, lid0, live, t56, t57, t58);
					let t60 = live & t59;
					if any(&t60) {
						let t61 = ne64(x6, splat64(0u64));
						let t62 = t60 & t61;
						if any(&t62) {
							x15 = 0u32;
							loop {
								if !(x15 < x4) { break; }
								let t63 = x7 + x10;
								let t64 = splat64(arg0 as usize as u64);
								let t65 = splat(x1);
								let t66 = splat(x13);
								let t67 = splat(x15);
								let t68 = i0ab755b231253cb0(l, lid0, t62, t64, t65, t66, t67);
								ic3475f98e8ec8a03(l, lid0, t62, x6, t63, x15, t68);
								let t69 = x15;
								x15 = x15.wrapping_add(1u32);
							}
							let t70 = x7 + x10;
							let t71 = splat((-1i32) as u32);
							i60a6117cd69cc18e(l, lid0, t62, x6, t70, t71);
						}
						let t72 = x10;
						x10 = x10 - t60;
					}
					let t73 = x13;
					x13 = x13.wrapping_add(1u32);
				}
			}
			let t74 = ne64(x6, splat64(0u64));
			let t75 = live & t74;
			{
				x16 = 0u32;
				loop {
					if !(x16 < x4) { break; }
					let t76 = x7 + x10;
					let t77 = splat(x16);
					let t78 = i3030b5bb4997407d(l, lid0, t75, x2, x3, t77);
					ic3475f98e8ec8a03(l, lid0, t75, x6, t76, x16, t78);
					let t79 = x16;
					x16 = x16.wrapping_add(1u32);
				}
				let t80 = x7 + x10;
				let t81 = splat(1i32 as u32);
				i60a6117cd69cc18e(l, lid0, t75, x6, t80, t81);
			}
			let t82 = splat(1u32);
			let t83 = x10 + t82;
			res = bsl_r(live, t83, res);
			live = live & !live;
		}
	}
	res
}

/// `consolidate_pscan_items_n`.
pub(super) unsafe fn i4f7c4e0b70535807(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x7: u32 = 0;
	let mut x6_36 = Z8;
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i14dcb7a8e787edf1(l, lid0, live, t3, t4);
	let t6 = icbb0833934d4103a(l, lid0, live, t5, x6_36);
	let t7 = splat64(arg0 as usize as u64);
	let t8 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	let t10 = i3a9ca5f6474f16e3(l, lid0, live, t6.as_ptr() as *const u8, 0u32);
	let mut t11 = Z8;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		let t14 = Z8;
		t11 = bsl_r(t12, t14, t11);
	}
	{
		let t15 = splat(1u32);
		t11 = bsl_r(t13, t15, t11);
	}
	res = t11;
	return res;
}

/// `ukl_mask64`.
#[inline]
pub(super) unsafe fn i4fd259b310b6c096(l: &Launch, lid0: u32, k: R<8>, x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) >= (64u32)) {
		t0 = !0u64;
	} else {
		t0 = 1u64.wrapping_shl((x0 as u64) as u32).wrapping_sub(1u64);
	}
	res = t0;
	return res;
}

/// `clif_f16_size`.
pub(super) unsafe fn i50e4676829f81f2a(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: R<8>) -> R<8> {
	let mut x3 = Z16;
	let mut live = k;
	let mut res = Z8;
	x3 = ia031d77dfb97a2e6(l, lid0, live, x0, &mut (*x1), x2);
	let t0 = splat(1u32);
	let t1 = lo(x3) & t0;
	let t2 = ne64(cat_w(t1, Z8), splat64(0u64));
	let mut t3 = Z8;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		t3 = bsl_r(t4, t0, t3);
	}
	if any(&t5) {
		let t6 = shr64(x3, 1u64 as u32);
		let t7: R<8> = lo(t6);
		let t8: R<8>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = words8(t7);
			let mut t11 = [0u32; 32];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = splat(t10[j]);
				let t14 = i520caa401f923901(l, lid0, splat(u32::MAX), t13, t0);
				t11[j] = vgetq_lane_u32::<0>(t14[0]);
			}
			t8 = regs8(t11);
		} else {
			t8 = i520caa401f923901(l, lid0, t5, t7, t0);
		}
		t3 = bsl_r(t5, t8, t3);
	}
	res = t3;
	return res;
}

/// `row_before`.
pub(super) unsafe fn i515778fde1ddc2b1(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>, x2: R<16>, x3: R<8>) -> R<8> {
	let mut x4: u32 = 0;
	let mut x5 = Z8;
	let [mut x6, mut x7] = [Z16; 2];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t2, 4160);
		let t4 = splat(x4);
		let t5 = clt_r(t4, t3);
		t0 = t0 & t5;
		if !any(&t0) { break; }
		let t6 = ix_on(t0, t1);
		let t7 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t6, 4160);
		let t8 = t7 + splat64(x4 as u64);
		x5 = lda_u8(t8, t0);
		x6 = ie9d4ec2264fb253e(l, lid0, t0, x0b, x0i, x1, x5);
		x7 = i6f87f41d98fb1ad6(l, lid0, t0, x2, x3, x5);
		let t9 = ne64(x6, x7);
		let t10 = t0 & t9;
		{
			let t11 = lt64s(x6, x7);
			res = bsl_r(t10, t11, res);
			live = live & !t10;
		}
		let t12 = t0 & live;
		let t13 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t14 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t14, res);
		live = live & !live;
	}
	res
}

/// `rr_first`.
pub(super) unsafe fn i51ed1dabe5a19435(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(32u64);
	res = i619452dc55cb1166(l, lid0, live, t1, t2, x1);
	return res;
}

/// `ukl_max`.
pub(super) unsafe fn i520caa401f923901(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = clt_r(x0, x1);
	let mut t1 = Z8;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		t1 = bsl_r(t2, x1, t1);
	}
	{
		t1 = bsl_r(t3, x0, t1);
	}
	res = t1;
	return res;
}

/// `layer_index_on`.
pub(super) unsafe fn i52207997a68f378a(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>) -> R<8> {
	let mut x2: u32 = 0;
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z8; 2];
	let mut x6 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x2 = 112u32;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(x2 as u64);
	let t4 = lda_u32(t3, live);
	let t5 = sx64(t4);
	let t6 = t5 * splat64(8i64 as u64);
	let t7 = splat64(((x2 & (!7u32)) as i64) as u64) + t6;
	x3 = lo(t7);
	x4 = 0u32;
	let t8 = ix_on(live, t0);
	let t9 = ld_u64(x0b as *const u8, t8, 64);
	let t10 = t9 + splat64(36u64);
	x5 = lda_u32(t10, live);
	let mut t11 = live;
	loop {
		let t12 = splat(x4);
		let t13 = clt_r(t12, x5);
		t11 = t11 & t13;
		if !any(&t11) { break; }
		let t14 = ix_on(t11, t0);
		let t15 = ld_u64(x0b as *const u8, t14, 64);
		let t16: R<8> = lo(x3);
		let t17 = t15 + cat_w(t16, Z8);
		x6 = t17 + splat64(x4.wrapping_mul(120u32) as u64);
		let t18 = addrs_w(x6, t11);
		let t19 = x6 + splat64(0u64);
		let t20: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add(0u64 as u64 as usize));
		let t21 = ldj_u32(|j| (t20[j] as *const u8) as *const u8);
		let t22 = splat(1u32);
		let t23 = ceq_r(t21, t22);
		let t24 = x6 + splat64(4u64);
		let t25: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add(4u64 as u64 as usize));
		let t26 = ldj_u32(|j| (t25[j] as *const u8) as *const u8);
		let t27 = Z8;
		let t28 = ceq_r(t26, t27);
		let t29 = t23 & t28;
		let t30 = x6 + splat64(8u64);
		let t31: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add(8u64 as u64 as usize));
		let t32 = ldj_u16(|j| (t31[j] as *const u8) as *const u8);
		let t33 = ceq_r(t32, x1);
		let t34 = t29 & t33;
		let t35 = t11 & t34;
		{
			let t36 = splat(x4);
			res = bsl_r(t35, t36, res);
			live = live & !t35;
		}
		let t37 = t11 & live;
		let t38 = x4;
		x4 = x4.wrapping_add(1u32);
		t11 = t11 & live;
	}
	if any(&live) {
		let t39 = splat(4294967295u32);
		res = bsl_r(live, t39, res);
		live = live & !live;
	}
	res
}

/// `n_out`.
pub(super) unsafe fn i52a33c8f4bf24118(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(0u64);
	res = lda_u32(t3, live);
	return res;
}

/// `consolidate_count_inner`.
pub(super) unsafe fn i52cab8d87c5aed3d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x11, mut x13, mut x21, mut x22, mut x16_24, mut x16_28, mut x16_32, mut x15_36] = [Z8; 8];
	let [mut x17, mut x16_0] = [Z16; 2];
	let mut live = splat(u32::MAX);
	let t0 = Z8;
	x11 = t0;
	x12 = i8bb35fefc50dc938(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<8> = t6;
			if any(&t7) {
				let t9 = iac1e5aade7120a4a(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z8;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = i44672e7a7c238691(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t17 = iota(0u32);
	x15_36 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36) as *const u8, t17, 40);
	let t18 = splat64(arg0 as usize as u64);
	let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t18, t19);
	let t21 = icbb0833934d4103a(l, lid0, splat(u32::MAX), t20, x15_36);
	x16_0 = ld_u64((t21.as_ptr() as *const u8) as *const u8, t17, 64);
	let t22 = addrs_w(x16_0, splat(u32::MAX));
	x16_24 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(24) as *const u8, t17, 64);
	x16_28 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(28) as *const u8, t17, 64);
	x16_32 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(32) as *const u8, t17, 64);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	loop {
		if !(x20 < 64u32) { break; }
		let t26 = splat(64u32);
		let t27 = x13 * t26;
		let t28 = splat(x20);
		let t29 = t27 + t28;
		let t30 = iota(x9);
		x21 = t29 + t30;
		let t31 = clt_r(x21, x15_36);
		let t32 = iota(x9.wrapping_add(x20));
		let t33 = clt_r(t32, t26);
		let t34 = t33 & t31;
		let mut t35 = Z8;
		let t36 = !t34;
		{
			let t37 = splat(4u32);
			let t38 = t37 * x21;
			let t39 = x16_24 + t38;
			let t40: R<8> = lo(t39);
			let t41 = x16_0 + cat_w(t40, Z8);
			let t42 = lda_u32(t41, t34);
			t35 = bsl_r(t34, t42, t35);
		}
		{
			let t43 = splat(0i32 as u32);
			t35 = bsl_r(t36, t43, t35);
		}
		x22 = t35;
		let t44 = splat(0i32 as u32);
		let t45 = cne_r(x22, t44);
		let mut t46 = Z8;
		let t47 = !t45;
		{
			let t48 = splat(1u32);
			t46 = bsl_r(t45, t48, t46);
		}
		{
			t46 = bsl_r(t47, t0, t46);
		}
		let t49 = i72356638ef934b81(l, lid0, splat(u32::MAX), t46, x9, x10, arg8);
		x18 = x18.wrapping_add(t49);
		let t50: R<8> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x22[r]), vreinterpretq_s32_u32(t44[r]))));
		let mut t51 = Z8;
		let t52 = !t50;
		{
			let t53 = splat(1u32);
			t51 = bsl_r(t50, t53, t51);
		}
		{
			t51 = bsl_r(t52, t0, t51);
		}
		let t54 = i72356638ef934b81(l, lid0, splat(u32::MAX), t51, x9, x10, arg8);
		x19 = x19.wrapping_add(t54);
		x20 = x20.wrapping_add(x10);
	}
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t55 = iota(x9);
		let t56 = ceq_r(t55, t0);
		let t57 = live & t56;
		{
			let t58 = splat(4u32);
			let t59 = t58 * x13;
			let t60 = x16_28 + t59;
			let t61: R<8> = lo(t60);
			let t62 = x16_0 + cat_w(t61, Z8);
			let t63 = splat(x18);
			sta_u32(t62, t57, t63);
			let t64 = t58 * x13;
			let t65 = x16_32 + t64;
			let t66: R<8> = lo(t65);
			let t67 = x16_0 + cat_w(t66, Z8);
			let t68 = splat(x19);
			sta_u32(t67, t57, t68);
		}
	}
}

/// `src_place_pass`.
pub(super) unsafe fn i5347406a31a706ac(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<16>, x2: u32, x3: R<16>, x4: R<8>, x5: R<8>, x6: R<8>, x7: R<8>) {
	let [mut x8, mut x9] = [Z8; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(x2);
	x8 = ifcdb611415f47ad9(l, lid0, live, x1, t0, x4, x5);
	let t1 = splat(x2);
	x9 = icc0bded01d26610c(l, lid0, live, x1, t1, x4, x5);
	let t2 = splat(4u32);
	let t3 = t2 * x7;
	let t4 = x8 + t3;
	let t5: R<8> = lo(t4);
	let t6 = x3 + cat_w(t5, Z8);
	let t7 = lda_u32(t6, live);
	let t8 = x1 + splat64(x2 as u64);
	let t9 = lda_u32(t8, live);
	let t10 = i6ecbb84a4aa4a072(l, lid0, live, x0b, x0i, x3, x8, x6, t9, x7);
	let t11 = t2 * t10;
	let t12 = x9 + t11;
	let t13: R<8> = lo(t12);
	let t14 = x3 + cat_w(t13, Z8);
	sta_u32(t14, live, t7);
}

/// `consolidate_segments_items_inner`.
pub(super) unsafe fn i53f8779b0d18c7eb(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = i4b1967edc5600c43(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `named_blocks_named_blocks_items_inner`.
pub(super) unsafe fn i549d634a41d88493(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					t6 = ibc4ea69756599bae(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `text_utf8`.
pub(super) unsafe fn i55193ebbd98c819e(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: &mut R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = live & t1;
	if any(&t2) {
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(t2, x0, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
		let t3 = splat(1u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = splat(2048u32);
		let t5 = clt_r(x0, t4);
		let t6 = live & t5;
		if any(&t6) {
			let t7: R<8> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
			let t8 = splat(192u32);
			let t9 = t8 | t7;
			let t10 = splat(63u32);
			let t11 = x0 & t10;
			let t12 = t0 | t11;
			let t13: R<8> = R(core::array::from_fn(|r| vshlq_u32(t12[r], vdupq_n_s32((8u32 & 31) as i32))));
			let t14 = t9 | t13;
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(t6, t14, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
			let t15 = splat(2u32);
			res = bsl_r(t6, t15, res);
			live = live & !t6;
		}
		if any(&live) {
			let t16 = splat(65536u32);
			let t17 = clt_r(x0, t16);
			let t18 = live & t17;
			if any(&t18) {
				let t19: R<8> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t20 = splat(224u32);
				let t21 = t20 | t19;
				let t22: R<8> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t23 = splat(63u32);
				let t24 = t22 & t23;
				let t25 = t0 | t24;
				let t26: R<8> = R(core::array::from_fn(|r| vshlq_u32(t25[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t27 = t21 | t26;
				let t28 = x0 & t23;
				let t29 = t0 | t28;
				let t30: R<8> = R(core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t31 = t27 | t30;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(t18, t31, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
				let t32 = splat(3u32);
				res = bsl_r(t18, t32, res);
				live = live & !t18;
			}
			if any(&live) {
				let t33: R<8> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))));
				let t34 = splat(240u32);
				let t35 = t34 | t33;
				let t36: R<8> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t37 = splat(63u32);
				let t38 = t36 & t37;
				let t39 = t0 | t38;
				let t40: R<8> = R(core::array::from_fn(|r| vshlq_u32(t39[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t41 = t35 | t40;
				let t42: R<8> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t43 = t42 & t37;
				let t44 = t0 | t43;
				let t45: R<8> = R(core::array::from_fn(|r| vshlq_u32(t44[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t46 = t41 | t45;
				let t47 = x0 & t37;
				let t48 = t0 | t47;
				let t49: R<8> = R(core::array::from_fn(|r| vshlq_u32(t48[r], vdupq_n_s32((24u32 & 31) as i32))));
				let t50 = t46 | t49;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0] = bsl_r(live, t50, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<8>; 1]))[0]);
				let t51 = splat(4u32);
				res = bsl_r(live, t51, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `clif_f16_end_of`.
#[inline]
pub(super) unsafe fn i5542a65e67b32c5c(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: &mut [R<16>; 21], x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = i50e4676829f81f2a(l, lid0, live, x0, &mut (*x1), x2);
	res = i232dc25ee781ba31(l, lid0, live, x0, &mut (*x1), x2, t0);
	return res;
}

/// `cache_reindex`.
pub(super) unsafe fn i557948453b9eba55(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let [mut x1, mut x2, mut x5] = [Z8; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iab384722e5c0d392(l, lid0, live, x0);
	let t1 = !t0;
	let t2 = live & t1;
	{
		live = live & !t2;
	}
	if any(&live) {
		let t3 = iffcfced099be1765(l, lid0, live, x0);
		let t4 = splat(2u32);
		x1 = t4 * t3;
		let t5 = x0 + splat64(352u64);
		let t6 = lda_u64(t5, live);
		let t7: R<8> = lo(t6);
		let t8 = splat(384u32);
		x2 = t8 + t7;
		let t9 = splat(16u32);
		let t10 = cgt_r(x1, t9);
		let mut t11 = Z8;
		let t12 = live & t10;
		let t13 = live & !t10;
		{
			t11 = bsl_r(t12, x1, t11);
		}
		{
			t11 = bsl_r(t13, t9, t11);
		}
		x1 = t11;
		let t14: R<8> = lo(x2);
		let t15 = x0 + cat_w(t14, Z8);
		let t16 = Z8;
		sta_u32(t15, live, t16);
		let t17 = splat(4u32);
		let t18 = x2 + t17;
		let t19: R<8> = lo(t18);
		let t20 = x0 + cat_w(t19, Z8);
		let t21 = splat(5u32);
		sta_u32(t20, live, t21);
		x3 = 0u32;
		loop {
			if !(x3 < 4u32) { break; }
			let t22: R<8> = lo(x2);
			let t23 = x0 + cat_w(t22, Z8);
			let t24 = t23 + splat64(8u64);
			let t25 = t24 + splat64(2u32.wrapping_mul(x3) as u64);
			let t26 = splat(0u16 as u32);
			sta_u16(t25, live, t26);
			let t27 = x3;
			x3 = x3.wrapping_add(1u32);
		}
		let t28 = splat(24u32);
		let t29 = x2 + t28;
		let t30: R<8> = lo(t29);
		let t31 = x0 + cat_w(t30, Z8);
		sta_u32(t31, live, x1);
		let t32 = splat(28u32);
		let t33 = x2 + t32;
		let t34: R<8> = lo(t33);
		let t35 = x0 + cat_w(t34, Z8);
		sta_u32(t35, live, t16);
		x4 = 0u32;
		let mut t36 = live;
		loop {
			let t37 = splat(x4);
			let t38 = clt_r(t37, x1);
			t36 = t36 & t38;
			if !any(&t36) { break; }
			let t39 = splat(32u32);
			let t40 = x2 + t39;
			let t41 = splat(4u32.wrapping_mul(x4));
			let t42 = t40 + t41;
			let t43: R<8> = lo(t42);
			let t44 = x0 + cat_w(t43, Z8);
			sta_u32(t44, t36, t16);
			let t45 = t36 & live;
			let t46 = x4;
			x4 = x4.wrapping_add(1u32);
		}
		let t47 = splat(32u32);
		let t48 = x2 + t47;
		let t49 = t17 * x1;
		let t50 = t48 + t49;
		let t51 = t50 - t8;
		let t52 = x0 + splat64(352u64);
		let t53 = cat_w(lo(t51), Z8);
		sta_u64(t52, live, t53);
		let t54 = x0 + splat64(360u64);
		let t55 = cat_w(lo(x2), Z8);
		sta_u64(t54, live, t55);
		let t56 = x0 + splat64(368u64);
		let t57 = splat64(0u64);
		sta_u64(t56, live, t57);
		x5 = t8;
		let mut t58 = live;
		loop {
			let t59 = clt_r(x5, x2);
			t58 = t58 & t59;
			if !any(&t58) { break; }
			let t60 = x5 + t17;
			let t61: R<8> = lo(t60);
			let t62 = x0 + cat_w(t61, Z8);
			let t63 = lda_u32(t62, t58);
			let t64 = cle_r(t63, t17);
			let t65: R<8> = lo(x5);
			let t66 = x0 + cat_w(t65, Z8);
			let t67 = lda_u32(t66, t58);
			let t68 = splat(4294967295u32);
			let t69 = cne_r(t67, t68);
			let t70 = t64 & t69;
			let t71 = t58 & t70;
			{
				i7523879db9252f41(l, lid0, t71, x0, x5);
			}
			let t72 = t58 & live;
			x5 = iaa79c0ff84bf0fde(l, lid0, t72, x0, x5);
		}
	}
}

/// `ord_of`.
pub(super) unsafe fn i55fcc1d4b616d76b(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8) -> [[u8; 128]; 32] {
	let mut x5 = [[0u8; 128]; 32];
	let mut x6: u32 = 0;
	let mut x3_0: u64 = 0;
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut x4 = Z16;
	let mut live = k;
	let mut res: [[u8; 128]; 32] = [[0u8; 128]; 32];
	if !any(&live) { return res; }
	x3_0 = (x2 as *const u64).read_unaligned();
	x3_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x3_12 = (x2.wrapping_add(12) as *const u32).read_unaligned();
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x4 = i14dcb7a8e787edf1(l, lid0, live, t0, t1);
	let t2 = addrs_w(x4, live);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = id5833010f269c4c7(l, lid0, live, t3, t4);
	let t6 = words8(live);
	for j in 0..32 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)) as *mut u8, 64); } }
	let t7 = splat(x3_8);
	let t8 = iota(0u32);
	let t9 = words8(t8);
	stj_u32(live, t7, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *mut u8).add(t9[j] as usize * 128));
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t10: u32;
		if ((x6) < (x3_8)) {
			t10 = (x3_0.wrapping_shr((16u32.wrapping_mul(x6) as u64) as u32) as u32) & 65535u32;
		} else {
			t10 = 0u32;
		}
		let t11 = splat(t10);
		let t12 = words8(t8);
		stj_u32(live, t11, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t12[j] as usize * 128));
		let t13 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t14 = splat(x3_12);
	let t15 = words8(t8);
	stj_u32(live, t14, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(88u64 as usize) as *mut u8).add(t15[j] as usize * 128));
	let t16 = i44263a26bb17a8f7(l, lid0, live, x4, x3_12, x5.as_mut_ptr() as *const u8, 0u32);
	let t17 = splat(4294967295u32);
	let t18 = cne_r(t16, t17);
	let t19: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t18[r])));
	let t20 = words8(t8);
	stj_u8(live, t19, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(120u64 as usize) as *mut u8).add(t20[j] as usize * 128));
	let t21 = ix_on(live, t8);
	let t22 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t21, 128);
	let t23 = ix_on(live, t8);
	let t24 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t23, 128);
	let t25 = t22 - t24;
	let t26 = words8(t8);
	stj_u32(live, t25, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *mut u8).add(t26[j] as usize * 128));
	let t27 = ix_on(live, t8);
	let t28 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t27, 128);
	let t29 = splat(64u32);
	let t30 = t28 + t29;
	let t31 = splat(1u32);
	let t32 = t30 - t31;
	let t33: R<8> = R(core::array::from_fn(|r| vshlq_u32(t32[r], vdupq_n_s32(-6))));
	let t34 = words8(t8);
	stj_u32(live, t33, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t34[j] as usize * 128));
	let t35 = x4 + splat64(352u64);
	let t36: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(352u64 as u64 as usize));
	let t37 = ldj_u64(|j| (t36[j] as *const u8) as *const u8);
	let t38: R<8> = lo(t37);
	let t39 = splat(384u32);
	let t40 = t39 + t38;
	let t41 = words8(t8);
	stj_u32(live, t40, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t41[j] as usize * 128));
	let t42 = ix_on(live, t8);
	let t43 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t42, 128);
	let t44 = splat(32u32);
	let t45 = t43 + t44;
	let t46 = words8(t8);
	stj_u32(live, t45, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t46[j] as usize * 128));
	let t47 = ix_on(live, t8);
	let t48 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *const u8, t47, 128);
	let t49 = ix_on(live, t8);
	let t50 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t49, 128);
	let t51 = splat(4u32);
	let t52 = t51 * t50;
	let t53 = splat(7u32);
	let t54 = t52 + t53;
	let t55 = splat(!7u32);
	let t56 = t54 & t55;
	let t57 = t48 + t56;
	let t58 = words8(t8);
	stj_u32(live, t57, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *mut u8).add(t58[j] as usize * 128));
	let t59 = ix_on(live, t8);
	let t60 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *const u8, t59, 128);
	let t61 = ix_on(live, t8);
	let t62 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *const u8, t61, 128);
	let t63 = splat(8u32);
	let t64 = t63 * t62;
	let t65 = t60 + t64;
	let t66 = words8(t8);
	stj_u32(live, t65, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t66[j] as usize * 128));
	let t67 = ix_on(live, t8);
	let t68 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *const u8, t67, 128);
	let t69 = splat(16u32);
	let t70 = t68 + t69;
	let t71 = words8(t8);
	stj_u32(live, t70, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(116u64 as usize) as *mut u8).add(t71[j] as usize * 128));
	for j in 0..32 { { res[j] = (((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)) as *const [u8; 128]).read_unaligned(); } }
	return res;
}

/// `ukl_min`.
pub(super) unsafe fn i564707fa4b421b4f(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = clt_r(x0, x1);
	let mut t1 = Z8;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		t1 = bsl_r(t2, x0, t1);
	}
	{
		t1 = bsl_r(t3, x1, t1);
	}
	res = t1;
	return res;
}

/// `docs_len`.
#[inline]
pub(super) unsafe fn i5666b9a2c516bdc8(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(328u64);
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `rr_leaf`.
pub(super) unsafe fn i56c6989295ba56ba(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = ib2cc596476c05895(l, lid0, live, x0, x1);
	let t1 = !t0;
	let t2 = live & t1;
	let mut t3: R<8> = t1;
	if any(&t2) {
		let t4 = x0 + splat64(8u64);
		let t5 = lda_u64(t4, t2);
		let t6 = x0 + splat64(32u64);
		let t7 = i619452dc55cb1166(l, lid0, t2, t5, t6, x1);
		let t8 = splat(4294967295u32);
		let t9 = ceq_r(t7, t8);
		t3 = bsl_r(t2, t9, t3);
	}
	res = t3;
	return res;
}

/// `delta_wide_grid`.
pub(super) unsafe fn i56fd6f9842446f8e(l: &Launch, lid0: u32, k: R<8>, arg5: *const u8, x1: *const u8) {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = i138283625c5ea9fe(l, lid0, live, arg5, x1);
	x3 = 0u32;
	x4 = 0u32;
	loop {
		if !(x4 < (x1.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
		(x2.wrapping_add((3u32.wrapping_add(x4) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
		x3 = x3.wrapping_add((arg5.wrapping_add((x4.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)).wrapping_add(107u32 & (!15u32)).wrapping_add(64u32).wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	(x2.wrapping_add((3u32.wrapping_add((x1.wrapping_add(8usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x2.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `consolidate_ranges_items_n`.
pub(super) unsafe fn i575eddd02dc5e1bb(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i14dcb7a8e787edf1(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = icbb0833934d4103a(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i3a9ca5f6474f16e3(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = Z8;
	let t13 = live & t11;
	let t14 = live & !t11;
	{
		let t15 = Z8;
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = id3e580d9edf3d164(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t17 = splat(8u32);
		let t18 = t16 + t17;
		let t19 = i4beaff460365082e(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t20 = ix_on(t14, t4);
		let t21 = ld_u32((t19.as_ptr() as *const u8) as *const u8, t20, 184);
		let t22 = if641a39680684fdd(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t23 = t21 * t22;
		let t24: R<8>;
		let t25 = bits(&t14);
		if t25.count_ones() <= 2 {
			let t26 = words8(t18);
			let t27 = words8(t23);
			let mut t28 = [0u32; 32];
			let mut t29 = t25;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = splat(t26[j]);
				let t31 = splat(t27[j]);
				let t32 = iec923a33b47f9a1a(l, lid0, splat(u32::MAX), t30, t31);
				t28[j] = vgetq_lane_u32::<0>(t32[0]);
			}
			t24 = regs8(t28);
		} else {
			t24 = iec923a33b47f9a1a(l, lid0, t14, t18, t23);
		}
		t12 = bsl_r(t14, t24, t12);
	}
	res = t12;
	return res;
}

/// `sk_vlen`.
pub(super) unsafe fn i57de9b3acce46712(l: &Launch, lid0: u32, k: R<8>, mut x0: R<16>) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 1u32;
	loop {
		let t0 = ge64(x0, splat64(128u64));
		let t1 = t0 & live;
		if !any(&t1) { break; }
		let t2 = x1;
		x1 = x1.wrapping_add(1u32);
		x0 = shr64(x0, 7u64 as u32);
	}
	res = x1;
	return res;
}

/// `k_arity`.
pub(super) unsafe fn i58a65e486f1ac2bd(l: &Launch, lid0: u32, k: R<8>, x0: u32) -> R<8> {
	let mut x1 = [[0u8; 32]; 32];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = words8(live);
	for j in 0..32 { if t0[j] != 0 { core::ptr::write_bytes(((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *mut u8, 0, 32); } }
	let t1 = splat(3u32);
	let t2 = iota(0u32);
	let t3 = words8(t2);
	stj_u32(live, t1, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t3[j] as usize * 32));
	let t4 = splat(6u32);
	let t5 = words8(t2);
	stj_u32(live, t4, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t5[j] as usize * 32));
	let t6 = words8(t2);
	stj_u32(live, t4, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t6[j] as usize * 32));
	let t7 = words8(t2);
	stj_u32(live, t1, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t7[j] as usize * 32));
	let t8 = words8(t2);
	stj_u32(live, t1, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t8[j] as usize * 32));
	let t9 = words8(t2);
	stj_u32(live, t1, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u8).add(t9[j] as usize * 32));
	let t10 = splat(2u32);
	let t11 = words8(t2);
	stj_u32(live, t10, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t11[j] as usize * 32));
	let t12 = words8(t2);
	stj_u32(live, t10, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u8).add(t12[j] as usize * 32));
	let t13 = ix_on(live, t2);
	res = ld_u32((x1.as_mut_ptr() as *const u8).wrapping_add((x0 as u64).wrapping_mul(4u64) as usize) as *const u8, t13, 32);
	return res;
}

/// `clif_rows_get`.
pub(super) unsafe fn i591a85ba11140680(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>, x3: R<8>) -> R<16> {
	let [mut x5, mut x6, mut x7] = [Z8; 3];
	let [mut x4, mut x8, mut x9] = [Z16; 3];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	let t0 = Z8;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = x4 + splat64(8u64);
	let t2 = x0 + t1;
	x7 = lda_u32(t2, live);
	x8 = i2611d476ee2d1e54(l, lid0, live, x0, x4, x6);
	x9 = i13b4b0d4a16ee8e3(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `k0_doc`.
pub(super) unsafe fn i593ba73f8ced2c7b(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: R<16>, x2: R<16>, x3: R<8>) -> [[u8; 168]; 32] {
	let mut live = k;
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x3;
	let t2 = splat(1u32);
	let t3 = t1 + t2;
	let t4 = t0 * t3;
	let t5 = splat(352u32);
	let t6 = t5 + t4;
	let t7: R<8> = lo(t6);
	let t8 = x1 + cat_w(t7, Z8);
	let t9 = lda_u64(t8, live);
	let t10: R<8> = lo(t9);
	let t11 = splat64(arg0 as usize as u64);
	let t12 = i14dcb7a8e787edf1(l, lid0, live, t11, t10);
	let t13 = t0 * x3;
	let t14 = splat(4u32);
	let t15 = t13 + t14;
	let t16 = t0 * t15;
	let t17 = t5 + t16;
	let t18: R<8> = lo(t17);
	let t19 = x1 + cat_w(t18, Z8);
	let t20 = lda_u64(t19, live);
	let t21 = t0 * x3;
	let t22 = splat(2u32);
	let t23 = t21 + t22;
	let t24 = t0 * t23;
	let t25 = t5 + t24;
	let t26: R<8> = lo(t25);
	let t27 = x1 + cat_w(t26, Z8);
	let t28 = lda_u64(t27, live);
	let t29: R<8> = lo(t28);
	let t30 = splat64(arg0 as usize as u64);
	let t31 = i14dcb7a8e787edf1(l, lid0, live, t30, t29);
	let t32 = t0 * x3;
	let t33 = splat(6u32);
	let t34 = t32 + t33;
	let t35 = t0 * t34;
	let t36 = t5 + t35;
	let t37: R<8> = lo(t36);
	let t38 = x1 + cat_w(t37, Z8);
	let t39 = lda_u64(t38, live);
	let t40 = t0 * x3;
	let t41 = splat(3u32);
	let t42 = t40 + t41;
	let t43 = t0 * t42;
	let t44 = t5 + t43;
	let t45: R<8> = lo(t44);
	let t46 = x1 + cat_w(t45, Z8);
	let t47 = lda_u64(t46, live);
	let t48: R<8> = lo(t47);
	let t49 = splat64(arg0 as usize as u64);
	let t50 = i14dcb7a8e787edf1(l, lid0, live, t49, t48);
	let t51 = id8ae0fef815d7d2c(l, lid0, live, t12, t20, t31, t39, t50, x2);
	for j in 0..32 { { res[j] = (((t51.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `merge_stats_items_n`.
pub(super) unsafe fn i595cc01f1126dbf6(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i44672e7a7c238691(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i14dcb7a8e787edf1(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = icbb0833934d4103a(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i14dcb7a8e787edf1(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i3a9ca5f6474f16e3(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = Z8;
	let t13 = live & t11;
	let t14 = live & !t11;
	{
		let t15 = Z8;
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = id3e580d9edf3d164(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t17 = i95f354e845394004(l, lid0, t14, x8, t16);
		let t18: R<8>;
		let t19 = bits(&t14);
		if t19.count_ones() <= 2 {
			let mut t20 = [0u32; 32];
			let mut t21 = t19;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22: *const u8 = ((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(36));
				let t23 = iea4e7107905ef956(l, lid0, splat(u32::MAX), t22);
				t20[j] = t23;
			}
			t18 = regs8(t20);
		} else {
			t18 = i315b21c8ed3259c4(l, lid0, t14, t17.as_ptr() as *const u8, 0u32);
		}
		t12 = bsl_r(t14, t18, t12);
	}
	res = t12;
	return res;
}

/// `merge_ranks_items_inner`.
pub(super) unsafe fn i597eae14a2a313b9(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = ic42f13d8aca9f609(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `k0_total`.
pub(super) unsafe fn i59e26fd0a64bf471(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = t0 * x1;
	let t2 = splat(400u32);
	let t3 = t2 + t1;
	let t4: R<8> = lo(t3);
	let t5 = x0 + cat_w(t4, Z8);
	res = lda_u32(t5, live);
	return res;
}

/// `sk_page_remove`.
pub(super) unsafe fn i5ada5d3e6a189e3d(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, mut x2: R<16>) {
	let mut x3 = Z8;
	let mut x4 = Z16;
	let mut live = k;
	if !any(&live) { return; }
	x3 = ia1ba9a3817b3abe4(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = t1 & live;
	if any(&t2) {
		return;
	}
	let t3 = x0 + splat64(2384u64);
	let t4: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r])));
	let t5: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r])));
	let t6 = cat_w(t4, t5);
	let t7 = t3 + t6;
	let t8 = lda_u32(t7, live);
	x4 = cat_w(lo(t8), Z8);
	let t9 = lt64(x2, x4);
	let mut t10 = Z16;
	let t11 = live & t9;
	let t12 = live & !t9;
	{
		t10 = bsl_w(t11, x2, t10);
	}
	{
		t10 = bsl_w(t12, x4, t10);
	}
	x2 = t10;
	let t13 = eq64(x2, splat64(0u64));
	let t14 = t13 & live;
	if any(&t14) {
		return;
	}
	let t15 = x0 + splat64(40u64);
	let t16 = lda_u64(t15, live);
	let t17 = splat64(2u64) * x4;
	let t18 = t17 * x2;
	let t19 = x2 * x2;
	let t20 = t18 - t19;
	let t21 = t16 - t20;
	sta_u64(t15, live, t21);
	let t22 = x0 + splat64(2384u64);
	let t23: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r])));
	let t24: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r])));
	let t25 = cat_w(t23, t24);
	let t26 = t22 + t25;
	let t27 = lda_u32(t26, live);
	let t28: R<8> = lo(x2);
	let t29 = t27 - t28;
	sta_u32(t26, live, t29);
	let t30 = x0 + splat64(2384u64);
	let t31: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r])));
	let t32: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r])));
	let t33 = cat_w(t31, t32);
	let t34 = t30 + t33;
	let t35 = lda_u32(t34, live);
	let t36 = Z8;
	let t37 = ceq_r(t35, t36);
	let t38 = t37 & live;
	if any(&t38) {
		let t39 = x0 + splat64(32u64);
		let t40 = lda_u64(t39, live);
		let t41 = t40;
		let t42 = t40 - splat64(1u64);
		sta_u64(t39, live, t42);
	}
}

/// `src_written`.
pub(super) unsafe fn i5b2de6dd9ee34bbf(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32) -> R<8> {
	let mut x2: u32 = 0;
	let mut x1 = Z8;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x1 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	x2 = 0u32;
	loop {
		let t0 = iota(x0i);
		let t1 = ix_on(live, t0);
		let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
		let t3 = t2 + splat64(24u64);
		let t4 = lda_u32(t3, live);
		let t5 = splat(x2);
		let t6 = clt_r(t5, t4);
		let t7 = t6 & live;
		if !any(&t7) { break; }
		let t8 = live & x1;
		let mut t9: R<8> = x1;
		if any(&t8) {
			let t10 = ix_on(t8, t0);
			let t11 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t10, 40);
			let t12 = ida25a73044482f61(l, lid0, t8, t11, x2);
			let t13 = splat(8u32);
			let t14 = ceq_r(t12, t13);
			t9 = bsl_r(t8, t14, t9);
		}
		x1 = t9;
		let t15 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	let t16 = iota(x0i);
	let t17 = ix_on(live, t16);
	let t18 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t17, 40);
	let t19 = t18 + splat64(12u64);
	let t20 = lda_u32(t19, live);
	let t21 = Z8;
	let t22 = ceq_r(t20, t21);
	let t23 = x1 & t22;
	let t24 = ix_on(live, t16);
	let t25 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t24, 40);
	let t26 = t25 + splat64(8u64);
	let t27 = lda_u32(t26, live);
	let t28 = ceq_r(t27, t21);
	let t29 = t23 & t28;
	let t30 = live & t29;
	let mut t31: R<8> = t29;
	if any(&t30) {
		let t32 = id3e580d9edf3d164(l, lid0, t30, x0b, x0i);
		let t33 = splat(16u32);
		let t34 = cle_r(t32, t33);
		t31 = bsl_r(t30, t34, t31);
	}
	res = t31;
	return res;
}

/// `consolidate_sort_items_inner`.
pub(super) unsafe fn i5bde8b6baadfeb15(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = ieb04ff5a3a63b354(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `rel_end`.
#[inline]
pub(super) unsafe fn i5c582d5f67deb08d(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = if47e88e206054137(l, lid0, live, x0);
	let t1 = i20d9acc1c15a60b4(l, lid0, live, x0, 0u64);
	res = t0 + t1;
	return res;
}

/// `semi_key`.
pub(super) unsafe fn i5c991ad5a0b31992(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: u32, x3: R<8>, x4: &mut R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = 1i32 != 0;
	let t1 = i6df89fc7deaf969f(l, lid0, live, arg0, x1, x2, t0, x3, &mut (*x4));
	let t2 = live & t1;
	{
		let t3 = splat(1i32 as u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = 0i32 != 0;
		let t5 = i6df89fc7deaf969f(l, lid0, live, arg0, x1, x2, t4, x3, &mut (*x4));
		let mut t6 = Z8;
		let t7 = live & t5;
		let t8 = live & !t5;
		{
			let t9 = splat((-1i32) as u32);
			t6 = bsl_r(t7, t9, t6);
		}
		{
			let t10 = splat(0i32 as u32);
			t6 = bsl_r(t8, t10, t6);
		}
		res = bsl_r(live, t6, res);
		live = live & !live;
	}
	res
}

/// `atoms_word`.
pub(super) unsafe fn i5dd8f9e2a914685b(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: u32) -> R<16> {
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 16);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 16);
	let t5 = t4 + splat64(x1 as u64);
	let t6 = t2 + t5;
	res = lda_u64(t6, live);
	return res;
}

/// `src_less`.
pub(super) unsafe fn i5e62c70005c1a4f8(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<8>, x2: R<8>) -> R<8> {
	let mut x3 = Z8;
	let mut live = k;
	let mut res = Z8;
	x3 = i7ab19e01a7c3131e(l, lid0, live, x0b, x0i, x1, x2);
	let t0 = splat(0i32 as u32);
	let t1: R<8> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x3[r]), vreinterpretq_s32_u32(t0[r]))));
	let t2 = ceq_r(x3, t0);
	let t3 = clt_r(x1, x2);
	let t4 = t2 & t3;
	res = t1 | t4;
	return res;
}

/// `merge_open_items_inner`.
pub(super) unsafe fn i5ea73f1299c9142a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z8;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = iac1e5aade7120a4a(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					t6 = icb5113acbb740fce(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i9d87fe6f1590986e(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i56fd6f9842446f8e(l, lid0, live, arg5, x3);
		}
	}
}

/// `order_seal_items_n`.
pub(super) unsafe fn i5f87a84f4bfbf314(l: &Launch, lid0: u32, k: R<8>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<8> {
	let mut x6_120 = Z8;
	let mut x7 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = i55fcc1d4b616d76b(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	let t3 = ld_u8((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t2, 128);
	x6_120 = tst_r(t3, t3);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i14dcb7a8e787edf1(l, lid0, live, t4, t5);
	let t6 = addrs_w(x7, live);
	let mut t7 = Z8;
	let t8 = live & x6_120;
	let t9 = live & !x6_120;
	{
		let t10 = Z8;
		t7 = bsl_r(t8, t10, t7);
	}
	{
		let t11 = splat(1u32);
		t7 = bsl_r(t9, t11, t7);
	}
	res = t7;
	return res;
}

/// `k0_atom`.
pub(super) unsafe fn i6095cfb36ad4e77b(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<8>, x3: R<16>, x4: R<16>, x5: R<8>, x6: &mut R<8>) -> R<8> {
	let mut x9 = [[0u8; 48]; 32];
	let [mut x8, mut x10] = [Z8; 2];
	let mut x7 = Z16;
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x8 = i25b6e433711e782c(l, lid0, t0, x0b, x0i, x5, &mut x7, &mut (*x6));
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x8, t1);
		let t3 = t0 & t2;
		{
			res = bsl_r(t3, x8, res);
			live = live & !t3;
		}
		t0 = t0 & live;
		if any(&t0) {
			let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			t0 = t0 & t4;
		}
		if !any(&t0) { break; }
	}
	if any(&live) {
		loop {
			let t5 = words8(live);
			for j in 0..32 { if t5[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
			let t6 = iota(x0i);
			let t7 = ix_on(live, t6);
			let t8 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t7, 200);
			let t9 = iota(0u32);
			let t10 = words8(t9);
			stj_u64(live, t8, |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t10[j] as usize * 48));
			let t11 = cat_w(lo(x2), Z8);
			let t12 = words8(t9);
			stj_u64(live, t11, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t12[j] as usize * 48));
			let t13 = words8(t9);
			stj_u64(live, x3, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t13[j] as usize * 48));
			let t14 = splat64(((-1i32) as i64) as u64);
			let t15 = words8(t9);
			stj_u64(live, t14, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t15[j] as usize * 48));
			let t16 = words8(t9);
			stj_u64(live, x4, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t16[j] as usize * 48));
			let t17 = words8(t9);
			stj_u64(live, x7, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t17[j] as usize * 48));
			let t18: R<8> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(48))));
			let t19: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(48))));
			let t20 = cat_w(lo(t18), lo(t19));
			let t21 = splat64((x9.as_mut_ptr() as *const u8) as usize as u64) + t20;
			let t22 = cat_w(lo(t21), hi(t21));
			i6ca2dbef85233c18(l, lid0, live, x1b, x1i, 1u32, t22);
			if !(0i32 != 0) { break; }
		}
		let t23 = iota(x0i);
		let t24: R<8> = R(core::array::from_fn(|r| vmulq_u32(t23[r], vdupq_n_u32(200))));
		let t25: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t23[r], vdupq_n_u32(200))));
		let t26 = cat_w(lo(t24), lo(t25));
		let t27 = splat64(x0b as usize as u64) + t26;
		let t28 = cat_w(lo(t27), hi(t27));
		x10 = i9f2ea8f352e68f8d(l, lid0, live, t28, x5, 30u32);
		let t29 = splat(4294967295u32);
		let t30 = ceq_r(x10, t29);
		let mut t31 = Z8;
		let t32 = live & t30;
		let t33 = live & !t30;
		{
			t31 = bsl_r(t32, t29, t31);
		}
		if any(&t33) {
			let t34 = i38ed46862e2b93bb(l, lid0, t33, x0b, x0i, x1b, x1i, x2, x3, x10, &mut (*x6));
			t31 = bsl_r(t33, t34, t31);
		}
		res = bsl_r(live, t31, res);
		live = live & !live;
	}
	res
}

/// `runs_diff`.
pub(super) unsafe fn i60a6117cd69cc18e(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(600u64);
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3 = t2 * x1;
	let t4: R<8> = lo(t3);
	let t5 = t1 + cat_w(t4, Z8);
	let t6 = x0 + t5;
	sta_u32(t6, live, x2);
}

/// `clif_f16_first_child`.
pub(super) unsafe fn i619452dc55cb1166(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	let t0 = iec0b331edfd3cca9(l, lid0, live, x0, x1, x2);
	let t1 = splat(1u32);
	let t2 = cgt_r(t0, t1);
	let mut t3 = Z8;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = x2 + t1;
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `rr_entry`.
pub(super) unsafe fn i620bef5450aaa834(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(24u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(8u64);
	let t3 = lda_u64(t2, live);
	let t4 = x0 + splat64(32u64);
	let t5 = i1f01a1df4c41b97e(l, lid0, live, t3, t4, x1);
	let t6 = splat(4u32);
	let t7 = t6 * t5;
	let t8 = splat(336u32);
	let t9 = t8 + t7;
	let t10: R<8> = lo(t9);
	let t11 = t1 + cat_w(t10, Z8);
	res = lda_u32(t11, live);
	return res;
}

/// `chunks_hold`.
pub(super) unsafe fn i6264140b23e21dc8(l: &Launch, lid0: u32, k: R<8>, x0: R<8>, x1: R<8>) -> R<16> {
	let mut x2 = Z8;
	let mut live = k;
	let mut res = Z16;
	x2 = R(core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32(-2))));
	let t0: R<8> = lo(x2);
	let t1 = shlv64(splat64(1u64), t0);
	let t2 = t1 - splat64(1u64);
	let t3: R<8> = lo(x1);
	let t4 = shlv64(t2, t3);
	let t5: R<8> = R(core::array::from_fn(|r| vandq_u32(x0[r], vdupq_n_u32(3u32))));
	let t6 = i3538d1813139b185(l, lid0, live, x0, x1);
	let t7: R<8> = lo(t5);
	let t8 = cat_w(t7, Z8) * t6;
	res = t4 + t8;
	return res;
}

/// `phase_sketch`.
pub(super) unsafe fn i626e310c68e8b527(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1: R<16>, x2: R<16>, x3: R<8>, x4: u32, x5: u32, arg8: *const u8, arg8_x7: *const u8, arg5: *const u8) {
	let mut x17: u32 = 0;
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let [mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x18, mut x20, mut x21] = [Z8; 9];
	let [mut x9, mut x10] = [Z16; 2];
	let mut live = splat(u32::MAX);
	let t0 = x2 + splat64((383u32 & (!63u32)) as u64);
	let t1 = splat(84352u32);
	let t2 = x3 * t1;
	let t3: R<8> = lo(t2);
	x9 = t0 + cat_w(t3, Z8);
	let t4 = addrs_w(x9, splat(u32::MAX));
	let t5 = splat64(0u64);
	x10 = t5;
	let t6 = addrs_w(x10, splat(u32::MAX));
	let t7 = splat(4294967295u32);
	x11 = t7;
	let t8 = Z8;
	x12 = t8;
	let t9 = iota(x0i);
	let t10 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t9, 40);
	let t11 = cne_r(t10, t7);
	if any(&t11) {
		let t12 = ld_u64(x0b as *const u8, t9, 40);
		let t13 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t9, 40);
		x10 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t12, t13);
		let t14 = addrs_w(x10, splat(u32::MAX));
		let t15 = x10 + splat64(336u64);
		let t16: [usize; 32] = core::array::from_fn(|j| t14[j].wrapping_add(336u64 as u64 as usize));
		let t17 = ldj_u64(|j| (t16[j] as *const u8) as *const u8);
		x13 = lo(t17);
		let t18 = splat(216u32);
		let t19 = x13 + t18;
		x14 = iffbd4ad78b670a46(l, lid0, splat(u32::MAX), x10, t19, 1u32);
		let t20 = x13 + t18;
		let t21 = i90a94aa711c726c2(l, lid0, splat(u32::MAX), x10, t20);
		let t22 = splat(8u32);
		let t23 = t22 * x3;
		let t24 = cgt_r(t21, t23);
		let mut t25: R<8> = t24;
		if any(&t24) {
			let t26 = t22 * x3;
			let t27 = x14 + t26;
			let t28 = i90a94aa711c726c2(l, lid0, t24, x10, t27);
			let t29 = cgt_r(t28, t8);
			t25 = bsl_r(t24, t29, t25);
		}
		if any(&t25) {
			let t30 = t22 * x3;
			let t31 = x14 + t30;
			x11 = iffbd4ad78b670a46(l, lid0, splat(u32::MAX), x10, t31, 1u32);
			let t32 = t22 * x3;
			let t33 = x14 + t32;
			let t34 = i90a94aa711c726c2(l, lid0, splat(u32::MAX), x10, t33);
			x12 = x11 + t34;
		}
	}
	let t35 = cne_r(x11, t7);
	if any(&t35) {
		i3b6795fd19491958(l, lid0, x9, x10, x11, x12, x4, x5);
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x15 = i634b67ef59769b9f(l, lid0, splat(u32::MAX), x1);
	x16 = i8c5794eed8137f93(l, lid0, splat(u32::MAX), x1);
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
	} else {
		let t36 = iota(x4);
		let t37 = ceq_r(t36, t8);
		let t38 = live & t37;
		if any(&t38) {
			ie4ca7f581dc0d771(l, lid0, t38, x9);
			let t39 = cne_r(x11, t7);
			let t40 = t38 & t39;
			let mut t41: R<8> = t39;
			if any(&t40) {
				let t42 = if3def19c0e2079d6(l, lid0, t40, x9, x10, x11, x12);
				let t43 = !t42;
				t41 = bsl_r(t40, t43, t41);
			}
			let t44 = t41 & t38;
			if any(&t44) {
				ie4ca7f581dc0d771(l, lid0, t38, x9);
			}
			x17 = 0u32;
			x18 = i9dc62015e99a40eb(l, lid0, t38, x1, x15);
			loop {
				let t45 = splat(x17);
				let t46 = clt_r(t45, x18);
				let t47 = t46 & t38;
				if !any(&t47) { break; }
				let t48 = splat(x17);
				let t49 = id625b229c6ec5a59(l, lid0, t38, x1, x15, t48, x3);
				i1c04ad5caa32c3e5(l, lid0, t38, x9, t49, 1u64);
				let t50 = x17;
				x17 = x17.wrapping_add(1u32);
			}
			x19 = 0u32;
			x20 = i9dc62015e99a40eb(l, lid0, t38, x1, x16);
			loop {
				let t51 = splat(x19);
				let t52 = clt_r(t51, x20);
				let t53 = t52 & t38;
				if !any(&t53) { break; }
				let t54 = ix_on(t38, t9);
				let t55 = ld_u64(x0b as *const u8, t54, 40);
				let t56 = ix_on(t38, t9);
				let t57 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t56, 40);
				let t58 = splat(x19);
				let t59 = splat(1u32);
				let t60 = id625b229c6ec5a59(l, lid0, t38, x1, x16, t58, t59);
				let t61: R<8> = lo(t60);
				let t62 = if997e35f7f32224f(l, lid0, t38, t55, t57, t61, x3);
				i4e9b8e7145a242db(l, lid0, t38, x9, t62, 1u64);
				let t63 = x19;
				x19 = x19.wrapping_add(1u32);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x21 = ie91c38764679f091(l, lid0, x9, t5, 0u32, x4, x5, arg8);
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
	} else {
		let t64 = iota(x4);
		let t65 = ceq_r(t64, t8);
		let t66 = live & t65;
		{
			let t67 = splat(8u32);
			let t68 = i2eae0f7f2024913d(l, lid0, t66, arg5, 1u32, x21, t67);
			let t69 = bits(&t66);
			if t69 != 0 {
			    let j = 31 - t69.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t68)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x22 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	if ((x22) == (4294967295u32)) {
		return;
	}
	let t70 = ie91c38764679f091(l, lid0, x9, x1, x22, x4, x5, arg8);
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
	} else {
		let t71 = iota(x4);
		let t72 = ceq_r(t71, t8);
		let t73 = live & t72;
		{
			let t74 = splat(216u32);
			let t75 = x15 + t74;
			let t76 = iffbd4ad78b670a46(l, lid0, t73, x1, t75, 1u32);
			let t77 = splat(8u32);
			let t78 = t77 * x3;
			let t79 = t76 + t78;
			let t80 = splat(x22);
			i0bd272bbcaad3414(l, lid0, t73, x1, t79, t80, x21, 1u32);
		}
	}
}

/// `clif_col_get`.
#[inline(never)]
pub(super) unsafe fn i62b9bf44199640ce(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<16>, x2: R<8>, x3: R<8>) -> R<16> {
	let mut x27: u64 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let [mut x5, mut x6, mut x12, mut x14, mut x18, mut x19, mut x20, mut x42, mut x45, mut x48, mut x49, mut x50, mut x52, mut x57, mut x60, mut x61, mut x62, mut x63, mut x64, mut x68, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x75, mut x79] = [Z8; 28];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11, mut x13, mut x15, mut x16, mut x17, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x37, mut x38, mut x39, mut x40, mut x41, mut x43, mut x44, mut x46, mut x47, mut x51, mut x53, mut x54, mut x55, mut x56, mut x65, mut x66, mut x67, mut x76, mut x77, mut x78, mut x80, mut x81, mut x82, mut x83, mut x84, mut x85, mut x86, mut x87, mut x88] = [Z16; 54];
	let mut live = k;
	let mut res = Z16;
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x4 = t0;
	let t1 = Z8;
	x5 = t1;
	x6 = t1;
	x7 = t0;
	x8 = t0;
	x9 = t0;
	x10 = t0;
	x11 = t0;
	x12 = t1;
	x13 = t0;
	x14 = t1;
	x15 = t0;
	x16 = t0;
	x17 = t0;
	x18 = t1;
	x19 = t1;
	x20 = t1;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x21 = cat_w(lo(x5), Z8);
	x22 = cat_w(lo(x6), Z8);
	let t2: R<8> = lo(x21);
	let t3 = splat(63u32);
	let t4 = t2 & t3;
	let t5: R<8> = lo(t4);
	x23 = shrv64(x22, t5);
	x24 = x23 + splat64(1u64);
	let t6 = ia50f8f01f1558ab1(l, lid0, live, x24);
	x25 = cat_w(lo(t6), Z8);
	x26 = splat64(63u64) - x25;
	x27 = 1u64;
	let t7: R<8> = lo(x26);
	let t8 = t7 & t3;
	let t9: R<8> = lo(t8);
	x28 = shlv64(splat64(x27), t9);
	x29 = x28 + splat64(18446744073709551615u64);
	let t10: R<8> = lo(x21);
	let t11 = t10 & t3;
	let t12: R<8> = lo(t11);
	x30 = shlv64(x29, t12);
	x31 = x22 - x30;
	x32 = x21 + x26;
	x33 = x32 + splat64(18446744073709551614u64);
	let t13: R<8> = lo(x33);
	let t14 = t13 & t3;
	let t15: R<8> = lo(t14);
	x34 = shrv64(x31, t15);
	x35 = shl64(x26, 2u64 as u32);
	x36 = x35 + x34;
	let t16: R<8> = lo(x33);
	let t17 = t16 & t3;
	let t18: R<8> = lo(t17);
	x37 = shlv64(splat64(x27), t18);
	x38 = x37 + splat64(18446744073709551615u64);
	x7 = x31 & x38;
	x39 = shl64(x36, 3u64 as u32);
	x40 = x4 + x39;
	let t19 = x40 + splat64(8u64);
	let t20 = x0 + t19;
	x8 = lda_u64(t20, live);
	let t21 = splat(1u32);
	let t22 = lo(x8) & t21;
	x41 = cat_w(lo(t22), Z8);
	let t23 = ne64(x41, splat64(0u64));
	x42 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t23[r])));
	let t24 = splat(0i32 as u32);
	let t25 = cne_r(x42, t24);
	let t26 = live & t25;
	if any(&t26) {
		x43 = x8 & splat64(18446744073709551614u64);
		x44 = x4 + x43;
		x45 = lo(x7);
		x46 = if87e5695d2ffb6c0(l, lid0, t26, x0, x44, x45);
		x47 = x46;
		x9 = bsl_w(t26, x47, x9);
	}
	let t27 = live & !t25;
	if any(&t27) {
		let t28 = x0 + x4;
		x48 = lda_u32(t28, t27);
		x10 = i4c99a37042755def(l, lid0, t27, x0, x4, x5, x6);
		let t29 = splat(4u32);
		let t30 = ceq_r(x48, t29);
		x49 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t30[r])));
		let t31 = cne_r(x49, t24);
		let t32 = t27 & t31;
		if any(&t32) {
			let t33 = x0 + x10;
			x12 = lda_u32(t33, t32);
			x13 = cat_w(lo(x12), Z8);
			let t34 = x4 + splat64(4u64);
			let t35 = x0 + t34;
			x14 = lda_u32(t35, t32);
			let t36 = ceq_r(x14, t1);
			x50 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t36[r])));
			let t37 = cne_r(x50, t24);
			let t38 = t32 & t37;
			if any(&t38) {
				x51 = x13;
				x15 = bsl_w(t38, x51, x15);
			}
			let t39 = t32 & !t37;
			if any(&t39) {
				let t40 = splat(18446744071562067968u64 as u32);
				let t41 = ceq_r(x14, t40);
				x52 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t41[r])));
				let t42 = cne_r(x52, t24);
				let t43 = t39 & t42;
				if any(&t43) {
					x53 = sx64(x12);
					x54 = x53;
					x16 = bsl_w(t43, x54, x16);
				}
				let t44 = t39 & !t42;
				if any(&t44) {
					x55 = sx64(x14);
					x56 = shl64(x55, 3u64 as u32);
					x17 = x4 + x56;
					let t45 = x0 + x17;
					x57 = lda_u32(t45, t44);
					x58 = 0u32;
					x59 = x58;
					x60 = x57;
					x18 = splat(x59);
					x19 = x60;
					let mut t46 = t44;
					let mut t47 = Z8;
					loop {
						let t48 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						t46 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t46[r], t47[r]), t48[r])));
						if !any(&t46) { break; }
						let mut t49 = Z8;
						let t50 = clt_r(x18, x19);
						x61 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t50[r])));
						let t51 = cne_r(x61, t24);
						let t52 = t46 & t51;
						if any(&t52) {
							x62 = x19 - x18;
							x63 = R(core::array::from_fn(|r| vshlq_u32(x62[r], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))));
							x64 = x18 + x63;
							x65 = cat_w(lo(x64), Z8);
							x66 = shl64(x65, 3u64 as u32);
							x67 = x17 + x66;
							let t53 = x67 + splat64(8u64);
							let t54 = x0 + t53;
							x68 = lda_u32(t54, t52);
							let t55 = cle_r(x68, x6);
							x69 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t55[r])));
							x70 = x64 + t21;
							let t56 = cne_r(x69, t24);
							let mut t57 = Z8;
							let t58 = t52 & t56;
							let t59 = t52 & !t56;
							{
								t57 = bsl_r(t58, x70, t57);
							}
							{
								t57 = bsl_r(t59, x18, t57);
							}
							x71 = t57;
							let t60 = cne_r(x69, t24);
							let mut t61 = Z8;
							let t62 = t52 & t60;
							let t63 = t52 & !t60;
							{
								t61 = bsl_r(t62, x19, t61);
							}
							{
								t61 = bsl_r(t63, x64, t61);
							}
							x72 = t61;
							x73 = x71;
							x74 = x72;
							x18 = bsl_r(t52, x73, x18);
							x19 = bsl_r(t52, x74, x19);
							t49 = t49 | t52;
						}
						let t64 = t46 & !t51;
						if any(&t64) {
							x75 = x18;
							x20 = bsl_r(t64, x75, x20);
							t47 = t47 | t64;
						}
					}
					x76 = cat_w(lo(x20), Z8);
					x77 = shl64(x76, 3u64 as u32);
					x78 = x17 + x77;
					let t65 = x78 + splat64(4u64);
					let t66 = x0 + t65;
					x79 = lda_u32(t66, t44);
					x80 = cat_w(lo(x79), Z8);
					x81 = shl64(x80, 32u64 as u32);
					x82 = x81 | x13;
					x83 = x82;
					x16 = bsl_w(t44, x83, x16);
				}
				x84 = x16;
				x15 = bsl_w(t39, x84, x15);
			}
			x85 = x15;
			x11 = bsl_w(t32, x85, x11);
		}
		let t67 = t27 & !t31;
		if any(&t67) {
			let t68 = x0 + x10;
			x86 = lda_u64(t68, t67);
			x87 = x86;
			x11 = bsl_w(t67, x87, x11);
		}
		x88 = x11;
		x9 = bsl_w(t27, x88, x9);
	}
	res = x9;
	return res;
}

/// `text_ascii`.
pub(super) unsafe fn i6338a85874ec2438(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1: R<8>, x2: R<8>, x3: u32) -> R<8> {
	let [mut x4, mut x5] = [Z8; 2];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = splat(x3);
	let t1 = x1 + t0;
	x4 = i564707fa4b421b4f(l, lid0, live, t1, x2);
	x5 = x1;
	let mut t2 = live;
	loop {
		let t3 = clt_r(x5, x4);
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4: R<8> = lo(x5);
		let t5 = x0 + cat_w(t4, Z8);
		let t6 = lda_u8(t5, t2);
		let t7 = splat(128u32);
		let t8 = cge_r(t6, t7);
		let t9 = t2 & t8;
		{
			let t10 = splat(4294967295u32);
			res = bsl_r(t9, t10, res);
			live = live & !t9;
		}
		let t11 = t2 & live;
		let t12 = splat(1u32);
		let t13 = x5 + t12;
		let t14 = x5;
		x5 = t13;
		t2 = t2 & live;
	}
	if any(&live) {
		res = bsl_r(live, x4, res);
		live = live & !live;
	}
	res
}

/// `rows_rel`.
#[inline]
pub(super) unsafe fn i634b67ef59769b9f(l: &Launch, lid0: u32, k: R<8>, x0: R<16>) -> R<8> {
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(336u64);
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `phase_ixmarks`.
pub(super) unsafe fn i6355af2bdfeaf555(l: &Launch, lid0: u32, k: R<8>, x0: R<16>, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<8>, x4: R<8>) {
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x11, mut x12, mut x13] = [Z8; 8];
	let mut x9 = Z16;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t1, 200);
	let mut t3x = [0u32; 32];
	let mut t3y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..32 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4)), vld1q_u32(t3x.as_ptr().add(8)), vld1q_u32(t3x.as_ptr().add(12)), vld1q_u32(t3x.as_ptr().add(16)), vld1q_u32(t3x.as_ptr().add(20)), vld1q_u32(t3x.as_ptr().add(24)), vld1q_u32(t3x.as_ptr().add(28))]);
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t4, 200);
	let mut t6x = [0u32; 32];
	let mut t6y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t5[r]); }
	for j in 0..32 { t6x[j] = (t6x[j] as u32).checked_rem(t6y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4)), vld1q_u32(t6x.as_ptr().add(8)), vld1q_u32(t6x.as_ptr().add(12)), vld1q_u32(t6x.as_ptr().add(16)), vld1q_u32(t6x.as_ptr().add(20)), vld1q_u32(t6x.as_ptr().add(24)), vld1q_u32(t6x.as_ptr().add(28))]);
	x7 = i009f935663b809d0(l, lid0, live, x0, x2b, x2i, x5);
	let t7 = i7f46a57c346a0f22(l, lid0, live, x0, x2b, x2i, x5);
	let t8 = live & t7;
	{
		live = live & !t8;
	}
	if any(&live) {
		let t9 = iota(x1i);
		let t10 = ix_on(live, t9);
		let t11 = ld_u64(x1b as *const u8, t10, 40);
		let t12 = splat(4u32);
		let t13 = t12 * x4;
		let t14 = x3 + t13;
		let t15: R<8> = lo(t14);
		let t16 = t11 + cat_w(t15, Z8);
		x8 = lda_u32(t16, live);
		let t17 = ix_on(live, t9);
		let t18 = ld_u64(x1b as *const u8, t17, 40);
		let t19 = ix_on(live, t9);
		let t20 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t19, 40);
		let t21 = splat(8u32);
		let t22 = t21 * x8;
		let t23 = t20 + t22;
		let t24: R<8> = lo(t23);
		let t25 = t18 + cat_w(t24, Z8);
		x9 = lda_u64(t25, live);
		let t26 = splat(32u32);
		let t27 = x7 + t26;
		let t28 = iffbd4ad78b670a46(l, lid0, live, x0, t27, 4u32);
		let t29: R<8> = lo(x9);
		let t30 = ix_on(live, t0);
		let t31 = ld_u32(x2b.wrapping_add(196u64 as usize) as *const u8, t30, 200);
		let t32 = splat(1u32);
		let t33 = t31 - t32;
		let t34 = t29 & t33;
		let t35 = t12 * t34;
		let t36 = t28 + t35;
		let t37: R<8> = lo(t36);
		let t38 = x0 + cat_w(t37, Z8);
		x10 = lda_u32(t38, live);
		let t39 = shr64(x9, 32u64 as u32);
		let t40: R<8> = lo(t39);
		let t41 = splat(!1u32);
		x11 = t40 & t41;
		x12 = x6;
		let mut t42 = live;
		let mut t43 = Z8;
		loop {
			let t44 = cgt_r(x12, x10);
			let t45 = x12 + t21;
			let t46 = cgt_r(t45, x6);
			let t47 = t44 & t46;
			t42 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t42[r], t43[r]), t47[r])));
			if !any(&t42) { break; }
			let mut t48 = Z8;
			let t49 = ix_on(t42, t9);
			let t50 = ld_u64(x1b as *const u8, t49, 40);
			let t51 = ix_on(t42, t0);
			let t52 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t51, 200);
			let t53 = x5 * t52;
			let t54 = t53 + x12;
			let t55 = t54 - t32;
			let t56 = t12 * t55;
			let t57 = x3 + t56;
			let t58: R<8> = lo(t57);
			let t59 = t50 + cat_w(t58, Z8);
			x13 = lda_u32(t59, t42);
			let t60 = ix_on(t42, t9);
			let t61 = ld_u64(x1b as *const u8, t60, 40);
			let t62 = ix_on(t42, t9);
			let t63 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t62, 40);
			let t64 = t21 * x13;
			let t65 = t63 + t64;
			let t66: R<8> = lo(t65);
			let t67 = t61 + cat_w(t66, Z8);
			let t68 = lda_u64(t67, t42);
			let t69 = shr64(t68, 32u64 as u32);
			let t70: R<8> = lo(t69);
			let t71 = splat(!1u32);
			let t72 = t70 & t71;
			let t73 = cne_r(t72, x11);
			let t74 = t42 & t73;
			if any(&t74) {
				t48 = t48 | t74;
			}
			let t75: R<8> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t42[r], live[r]), t43[r]), t48[r])));
			if any(&t75) {
				let t76 = ix_on(t75, t0);
				let t77 = ld_u32(x2b.wrapping_add(184u64 as usize) as *const u8, t76, 200);
				let t78 = ix_on(t75, t0);
				let t79 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t78, 200);
				let mut t80x = [0u32; 32];
				let mut t80y = [0u32; 32];
				for r in 0..8 { vst1q_u32(t80x.as_mut_ptr().add(4 * r), x13[r]); vst1q_u32(t80y.as_mut_ptr().add(4 * r), t79[r]); }
				for j in 0..32 { t80x[j] = (t80x[j] as u32).checked_rem(t80y[j] as u32).unwrap_or(0) as u32; }
				let t81: R<8> = R([vld1q_u32(t80x.as_ptr().add(0)), vld1q_u32(t80x.as_ptr().add(4)), vld1q_u32(t80x.as_ptr().add(8)), vld1q_u32(t80x.as_ptr().add(12)), vld1q_u32(t80x.as_ptr().add(16)), vld1q_u32(t80x.as_ptr().add(20)), vld1q_u32(t80x.as_ptr().add(24)), vld1q_u32(t80x.as_ptr().add(28))]);
				let t82 = ix_on(t75, t0);
				let t83 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t82, 200);
				let mut t84x = [0u32; 32];
				let mut t84y = [0u32; 32];
				for r in 0..8 { vst1q_u32(t84x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t84y.as_mut_ptr().add(4 * r), t83[r]); }
				for j in 0..32 { t84x[j] = (t84x[j] as u32).checked_rem(t84y[j] as u32).unwrap_or(0) as u32; }
				let t85: R<8> = R([vld1q_u32(t84x.as_ptr().add(0)), vld1q_u32(t84x.as_ptr().add(4)), vld1q_u32(t84x.as_ptr().add(8)), vld1q_u32(t84x.as_ptr().add(12)), vld1q_u32(t84x.as_ptr().add(16)), vld1q_u32(t84x.as_ptr().add(20)), vld1q_u32(t84x.as_ptr().add(24)), vld1q_u32(t84x.as_ptr().add(28))]);
				let t86: R<8> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
				let t87: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
				let t88 = cat_w(lo(t86), lo(t87));
				let t89 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t88;
				let t90 = cat_w(lo(t89), hi(t89));
				let t91: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x5[r])));
				let t92: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x5[r])));
				let t93 = cat_w(t91, t92);
				let t94 = t90 + t93;
				let t95: R<8> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
				let t96: R<8> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
				let t97 = cat_w(lo(t95), lo(t96));
				let t98 = splat64(x2b.wrapping_add(4u64 as usize) as usize as u64) + t97;
				let t99 = cat_w(lo(t98), hi(t98));
				let t100: R<8> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x5[r])));
				let t101: R<8> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x5[r])));
				let t102 = cat_w(t100, t101);
				let t103 = t99 + t102;
				let t104 = lda_u32(t103, t75);
				let t105 = i9f0557f77222afe4(l, lid0, t75, x0, t77, t81, t85, t94, t104);
				let t106 = t75 & t105;
				{
					let t107 = splat(48u32);
					let t108 = x7 + t107;
					let t109 = iffbd4ad78b670a46(l, lid0, t106, x0, t108, 4u32);
					let t110 = t12 * x6;
					let t111 = t109 + t110;
					let t112: R<8> = lo(t111);
					let t113 = x0 + cat_w(t112, Z8);
					let t114 = lda_u32(t113, t106);
					let t115 = t114 | t32;
					sta_u32(t113, t106, t115);
				}
				t43 = t43 | t75;
			}
			let t116: R<8> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t42[r], live[r]), t43[r])));
			let t117 = x12;
			x12 = x12 + t116;
		}
	}
}

/// `docs_of_docs_of_inner`.
pub(super) unsafe fn i638d70e51abbe9e4(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x26 = [[0u8; 24]; 32];
	let mut x27 = [[0u8; 24]; 32];
	let mut x28 = [[0u8; 24]; 32];
	let mut x34 = [[0u8; 64]; 32];
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x19: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x35: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: u32 = 0;
	let mut x15_12: u32 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let [mut x11, mut x13, mut x20, mut x21, mut x29, mut x30, mut x33, mut x31_0, mut x31_4] = [Z8; 9];
	let [mut x16, mut x17, mut x18, mut x22, mut x23, mut x32] = [Z16; 6];
	let mut live = splat(u32::MAX);
	let t0 = Z8;
	x11 = t0;
	x12 = i8bb35fefc50dc938(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<8> = t6;
			if any(&t7) {
				let t9 = iac1e5aade7120a4a(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z8;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i69f5de72baf24582(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	let t16 = splat64(arg0 as usize as u64);
	let t17 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x16, splat(u32::MAX));
	let t19 = splat64(arg0 as usize as u64);
	let t20 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t19, t20);
	let t21 = addrs_w(x17, splat(u32::MAX));
	let t22 = splat64(arg0 as usize as u64);
	let t23 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i14dcb7a8e787edf1(l, lid0, splat(u32::MAX), t22, t23);
	let t24 = addrs_w(x18, splat(u32::MAX));
	x19 = x15_0 as u32;
	x20 = t0;
	x21 = i112ab5d1cad8a56e(l, lid0, splat(u32::MAX), x16);
	x22 = splat64(9223372036854775807u64);
	let t25 = splat64(0u64);
	x23 = t25;
	x24 = 0u32;
	loop {
		let t26 = splat(x24);
		let t27 = clt_r(t26, x21);
		if !any(&t27) { break; }
		x25 = x9.wrapping_add(x24);
		let t28 = iota(x25);
		let t29 = clt_r(t28, x21);
		let mut t30: R<8> = t29;
		if any(&t29) {
			let t31 = i692add01555605f3(l, lid0, t29, x16, t28);
			let t32 = splat(0i32 as u32);
			let t33: R<8> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t31[r]), vreinterpretq_s32_u32(t32[r]))));
			t30 = bsl_r(t29, t33, t30);
		}
		x29 = t30;
		x30 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		if any(&x29) {
			let t34 = idd254c62585135ff(l, lid0, x29, arg0, x19, x16, t28, x15_12, x26.as_mut_ptr() as *const u8, 0u32);
			x30 = bsl_r(x29, t34, x30);
			let t35 = idd254c62585135ff(l, lid0, x29, arg0, x19, x16, t28, x15_16, x27.as_mut_ptr() as *const u8, 0u32);
			let t36 = t35 & x30;
			x30 = bsl_r(x29, t36, x30);
			let t37 = idd254c62585135ff(l, lid0, x29, arg0, x19, x16, t28, x15_20, x28.as_mut_ptr() as *const u8, 0u32);
			let t38 = t37 & x30;
			x30 = bsl_r(x29, t38, x30);
		}
		let mut t39 = Z8;
		let t40 = !x30;
		{
			let t41 = splat(1u32);
			t39 = bsl_r(x30, t41, t39);
		}
		{
			t39 = bsl_r(t40, t0, t39);
		}
		let t42 = i3ebf1609fc7aaec5(l, lid0, splat(u32::MAX), t39, x9, x10, arg8);
		let t43 = iota(0u32);
		x31_0 = ld_u32((t42.as_ptr() as *const u8) as *const u8, t43, 8);
		x31_4 = ld_u32((t42.as_ptr() as *const u8).wrapping_add(4) as *const u8, t43, 8);
		let t44 = !x30;
		let t45 = x29 & t44;
		let mut t46 = Z16;
		let t47 = !t45;
		{
			let t48 = cat_w(lo(t28), Z8);
			t46 = bsl_w(t45, t48, t46);
		}
		{
			let t49 = splat64(9223372036854775807u64);
			t46 = bsl_w(t47, t49, t46);
		}
		x32 = i1edbd17857f92c9f(l, lid0, 1u32, t46, x9, x10, arg8);
		let t50 = lt64(x32, x22);
		let mut t51 = Z16;
		let t52 = !t50;
		{
			t51 = bsl_w(t50, x32, t51);
		}
		{
			t51 = bsl_w(t52, x22, t51);
		}
		x22 = t51;
		let mut t53 = Z16;
		let t54 = !x30;
		if any(&x30) {
			let t55 = ix_on(x30, t43);
			let t56 = ld_u64((x28.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t55, 24);
			let t57 = splat(8u32);
			let (mut t58xl, mut t58xh, mut t58yl, mut t58yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
			vst1q_u32(t58xl.as_mut_ptr().add(0), t56[0]); vst1q_u32(t58xh.as_mut_ptr().add(0), t56[8]); vst1q_u32(t58yl.as_mut_ptr().add(0), t57[0]); vst1q_u32(t58yh.as_mut_ptr().add(0), Z);
			vst1q_u32(t58xl.as_mut_ptr().add(4), t56[1]); vst1q_u32(t58xh.as_mut_ptr().add(4), t56[9]); vst1q_u32(t58yl.as_mut_ptr().add(4), t57[1]); vst1q_u32(t58yh.as_mut_ptr().add(4), Z);
			vst1q_u32(t58xl.as_mut_ptr().add(8), t56[2]); vst1q_u32(t58xh.as_mut_ptr().add(8), t56[10]); vst1q_u32(t58yl.as_mut_ptr().add(8), t57[2]); vst1q_u32(t58yh.as_mut_ptr().add(8), Z);
			vst1q_u32(t58xl.as_mut_ptr().add(12), t56[3]); vst1q_u32(t58xh.as_mut_ptr().add(12), t56[11]); vst1q_u32(t58yl.as_mut_ptr().add(12), t57[3]); vst1q_u32(t58yh.as_mut_ptr().add(12), Z);
			vst1q_u32(t58xl.as_mut_ptr().add(16), t56[4]); vst1q_u32(t58xh.as_mut_ptr().add(16), t56[12]); vst1q_u32(t58yl.as_mut_ptr().add(16), t57[4]); vst1q_u32(t58yh.as_mut_ptr().add(16), Z);
			vst1q_u32(t58xl.as_mut_ptr().add(20), t56[5]); vst1q_u32(t58xh.as_mut_ptr().add(20), t56[13]); vst1q_u32(t58yl.as_mut_ptr().add(20), t57[5]); vst1q_u32(t58yh.as_mut_ptr().add(20), Z);
			vst1q_u32(t58xl.as_mut_ptr().add(24), t56[6]); vst1q_u32(t58xh.as_mut_ptr().add(24), t56[14]); vst1q_u32(t58yl.as_mut_ptr().add(24), t57[6]); vst1q_u32(t58yh.as_mut_ptr().add(24), Z);
			vst1q_u32(t58xl.as_mut_ptr().add(28), t56[7]); vst1q_u32(t58xh.as_mut_ptr().add(28), t56[15]); vst1q_u32(t58yl.as_mut_ptr().add(28), t57[7]); vst1q_u32(t58yh.as_mut_ptr().add(28), Z);
			for j in 0..32 { let q = (((t58xh[j] as u64) << 32 | t58xl[j] as u64) as u64).checked_div(((t58yh[j] as u64) << 32 | t58yl[j] as u64) as u64).unwrap_or(0) as u64; t58xl[j] = q as u32; t58xh[j] = (q >> 32) as u32; }
			let t59: R<8> = R([vld1q_u32(t58xl.as_ptr().add(0)), vld1q_u32(t58xl.as_ptr().add(4)), vld1q_u32(t58xl.as_ptr().add(8)), vld1q_u32(t58xl.as_ptr().add(12)), vld1q_u32(t58xl.as_ptr().add(16)), vld1q_u32(t58xl.as_ptr().add(20)), vld1q_u32(t58xl.as_ptr().add(24)), vld1q_u32(t58xl.as_ptr().add(28))]);
			let t60: R<8> = R([vld1q_u32(t58xh.as_ptr().add(0)), vld1q_u32(t58xh.as_ptr().add(4)), vld1q_u32(t58xh.as_ptr().add(8)), vld1q_u32(t58xh.as_ptr().add(12)), vld1q_u32(t58xh.as_ptr().add(16)), vld1q_u32(t58xh.as_ptr().add(20)), vld1q_u32(t58xh.as_ptr().add(24)), vld1q_u32(t58xh.as_ptr().add(28))]);
			let t61 = cat_w(t59, t60);
			t53 = bsl_w(x30, t61, t53);
		}
		{
			t53 = bsl_w(t54, t25, t53);
		}
		let t62 = i1edbd17857f92c9f(l, lid0, 0u32, t53, x9, x10, arg8);
		x23 = x23 + t62;
		if any(&x30) {
			x33 = x20 + x31_0;
			let t63 = words8(x30);
			for j in 0..32 { if t63[j] != 0 { core::ptr::write_bytes(((x34.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *mut u8, 0, 64); } }
			let t64 = splat(x15_8);
			let t65 = i3030b5bb4997407d(l, lid0, x30, x16, t28, t64);
			let t66 = words8(t43);
			stj_u64(x30, t65, |j| ((x34.as_mut_ptr() as *const u8) as *mut u8).add(t66[j] as usize * 64));
			let t67 = ix_on(x30, t43);
			let t68 = ld_u32((x26.as_mut_ptr() as *const u8) as *const u8, t67, 24);
			let t69 = cat_w(lo(t68), Z8);
			let t70 = words8(t43);
			stj_u64(x30, t69, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t70[j] as usize * 64));
			let t71 = ix_on(x30, t43);
			let t72 = ld_u32((x27.as_mut_ptr() as *const u8) as *const u8, t71, 24);
			let t73 = cat_w(lo(t72), Z8);
			let t74 = words8(t43);
			stj_u64(x30, t73, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t74[j] as usize * 64));
			let t75 = ix_on(x30, t43);
			let t76 = ld_u32((x28.as_mut_ptr() as *const u8) as *const u8, t75, 24);
			let t77 = cat_w(lo(t76), Z8);
			let t78 = words8(t43);
			stj_u64(x30, t77, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t78[j] as usize * 64));
			let t79 = ix_on(x30, t43);
			let t80 = ld_u64((x26.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t79, 24);
			let t81 = words8(t43);
			stj_u64(x30, t80, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t81[j] as usize * 64));
			let t82 = ix_on(x30, t43);
			let t83 = ld_u64((x26.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t82, 24);
			let t84 = words8(t43);
			stj_u64(x30, t83, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t84[j] as usize * 64));
			let t85 = ix_on(x30, t43);
			let t86 = ld_u64((x27.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t85, 24);
			let t87 = words8(t43);
			stj_u64(x30, t86, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(48) as *mut u8).add(t87[j] as usize * 64));
			let t88 = ix_on(x30, t43);
			let t89 = ld_u64((x27.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t88, 24);
			let t90 = words8(t43);
			stj_u64(x30, t89, |j| ((x34.as_mut_ptr() as *const u8).wrapping_add(56) as *mut u8).add(t90[j] as usize * 64));
			x35 = 0u32;
			loop {
				if !(x35 < 8u32) { break; }
				let t91 = ix_on(x30, t43);
				let t92 = ld_u64((x34.as_mut_ptr() as *const u8).wrapping_add((x35 as u64).wrapping_mul(8u64) as usize) as *const u8, t91, 64);
				let t93 = splat(8u32);
				let t94 = t93 * x33;
				let t95 = splat(x35);
				let t96 = t94 + t95;
				let t97 = t93 * t96;
				let t98 = splat(352u32);
				let t99 = t98 + t97;
				let t100: R<8> = lo(t99);
				let t101 = x17 + cat_w(t100, Z8);
				sta_u64(t101, x30, t92);
				let t102 = x35;
				x35 = x35.wrapping_add(1u32);
			}
			let t103 = splat(3u32);
			let t104 = t103 * x33;
			let t105 = ix_on(x30, t43);
			let t106 = ld_u32((x26.as_mut_ptr() as *const u8) as *const u8, t105, 24);
			let t107: R<8> = lo(t106);
			let t108 = shl64(cat_w(t107, Z8), 32u64 as u32);
			let t109 = ix_on(x30, t43);
			let t110 = ld_u64((x26.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t109, 24);
			let t111 = t108 | t110;
			id4c2b826c05cae72(l, lid0, x30, x18, t104, t111);
			let t112 = t103 * x33;
			let t113 = splat(1u32);
			let t114 = t112 + t113;
			let t115 = ix_on(x30, t43);
			let t116 = ld_u32((x27.as_mut_ptr() as *const u8) as *const u8, t115, 24);
			let t117: R<8> = lo(t116);
			let t118 = shl64(cat_w(t117, Z8), 32u64 as u32);
			let t119 = ix_on(x30, t43);
			let t120 = ld_u64((x27.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t119, 24);
			let t121 = t118 | t120;
			id4c2b826c05cae72(l, lid0, x30, x18, t114, t121);
			let t122 = t103 * x33;
			let t123 = splat(2u32);
			let t124 = t122 + t123;
			let t125 = ix_on(x30, t43);
			let t126 = ld_u32((x28.as_mut_ptr() as *const u8) as *const u8, t125, 24);
			let t127: R<8> = lo(t126);
			let t128 = shl64(cat_w(t127, Z8), 32u64 as u32);
			let t129 = t128 | splat64(320u64);
			id4c2b826c05cae72(l, lid0, x30, x18, t124, t129);
		}
		x20 = x20 + x31_4;
		x24 = x24.wrapping_add(x10);
	}
	ibee3cd598e607d4b(l, lid0, splat(u32::MAX));
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
		return;
	} else {
		let t130 = iota(x9);
		let t131 = cne_r(t130, t0);
		let t132 = live & t131;
		{
			live = live & !t132;
		}
		if any(&live) {
			let t133 = ne64(x22, splat64(9223372036854775807u64));
			let t134 = x17 + splat64(336u64);
			let t135: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(336u64 as u64 as usize));
			let t136 = ldj_u64(|j| (t135[j] as *const u8) as *const u8);
			let t137 = eq64(t136, splat64((9223372036854775808u64 as i64) as u64));
			let t138 = t133 & t137;
			let t139 = live & t138;
			{
				let t140: R<8> = lo(x22);
				let t141 = splat(x15_8);
				let t142 = i3030b5bb4997407d(l, lid0, t139, x16, t140, t141);
				let t143 = x17 + splat64(336u64);
				let t144: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(336u64 as u64 as usize));
				sta_u64(t143, t139, t142);
			}
			if0688042dfb22207(l, lid0, live, x17, x20);
			let t145 = x17 + splat64(344u64);
			let t146: [usize; 32] = core::array::from_fn(|j| t21[j].wrapping_add(344u64 as u64 as usize));
			sta_u64(t145, live, x23);
			let t147 = splat(3u32);
			let t148 = t147 * x20;
			let t149 = i37bd73fb32ab1aa1(l, lid0, live, x18, t148);
		}
	}
}

/// `layer_kills`.
pub(super) unsafe fn i63a91bab19f971f4(l: &Launch, lid0: u32, k: R<8>, x0b: *const u8, x0i: u32, x1: R<16>, x2: R<8>) -> R<8> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z8; 6];
	let mut live = k;
	let mut res = Z8;
	if !any(&live) { return res; }
	x3 = i466992e238c0aa9e(l, lid0, live, x0b, x0i, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 4160);
		let t7 = if47e88e206054137(l, lid0, live, t6);
		let t8 = ix_on(live, t4);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 4160);
		let t10 = splat(5u32);
		let t11 = i9f4b759c72a7bdff(l, lid0, live, t9, x3, t10);
		let t12: R<8> = lo(t11);
		x4 = t7 + t12;
		let t13 = ix_on(live, t4);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 4160);
		let t15 = splat(3u32);
		let t16 = i9f4b759c72a7bdff(l, lid0, live, t14, x3, t15);
		x5 = lo(t16);
		x6 = x4;
		x7 = x4 + x5;
		let mut t17 = live;
		loop {
			let t18 = clt_r(x6, x7);
			t17 = t17 & t18;
			if !any(&t17) { break; }
			let t19 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-1))));
			let t20 = ix_on(t17, t4);
			let t21 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t20, 4160);
			i933f3ac571183a37(l, lid0, t17, t21, 1u32);
			let t22 = ix_on(t17, t4);
			let t23 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t22, 4160);
			let t24 = splat(1u32);
			let t25 = i9f4b759c72a7bdff(l, lid0, t17, t23, x8, t24);
			let t26: R<8> = lo(t25);
			let t27 = clt_r(t26, x2);
			let t28 = t17 & t27;
			{
				let t29 = x8 + t24;
				x6 = bsl_r(t28, t29, x6);
			}
			let t30 = t17 & !t27;
			{
				x7 = bsl_r(t30, x8, x7);
			}
		}
		let t31 = x4 + x5;
		let t32 = clt_r(x6, t31);
		let t33 = live & t32;
		let mut t34: R<8> = t32;
		if any(&t33) {
			let t35 = ix_on(t33, t4);
			let t36 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t35, 4160);
			let t37 = splat(1u32);
			let t38 = i9f4b759c72a7bdff(l, lid0, t33, t36, x6, t37);
			let t39: R<8> = lo(t38);
			let t40 = ceq_r(t39, x2);
			t34 = bsl_r(t33, t40, t34);
		}
		res = bsl_r(live, t34, res);
		live = live & !live;
	}
	res
}

/// `cache_open_open_inner`.
pub(super) unsafe fn i6417efe775cb7d2d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x11: u64 = 0;
	let [mut x7, mut x9, mut x12] = [Z8; 3];
	let mut x10 = Z16;
	let mut live = splat(u32::MAX);
	let t0 = Z8;
	x7 = t0;
	let t1 = gid0 >> 5;
	x8 = i8bb35fefc50dc938(l, lid0, arg5, x3, t1, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t2 = splat(32u32);
	let t3 = x7 * t2;
	let t4 = iota(gid0);
	x9 = t4 - t3;
	let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t6 = cge_r(x9, t5);
	let t7 = !t6;
	let mut t8: R<8> = t6;
	if any(&t7) {
		let t9 = iac1e5aade7120a4a(l, lid0, t7, arg5);
		let t10 = splat(if t9 { u32::MAX } else { 0 });
		t8 = bsl_r(t7, t10, t8);
	}
	{
		live = live & !t8;
	}
	if any(&live) {
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = id82e3f7ba45cd0d0(l, lid0, live, t11, t12);
		let t13 = addrs_w(x10, live);
		x11 = (arg2 as *const u64).read_unaligned();
		let t14 = x10 + splat64(336u64);
		let t15: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(336u64 as u64 as usize));
		let t16 = ldj_u64(|j| (t15[j] as *const u8) as *const u8);
		let t17 = eq64(t16, splat64(0u64));
		let t18 = x10 + splat64(328u64);
		let t19: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(328u64 as u64 as usize));
		let t20 = ldj_u64(|j| (t19[j] as *const u8) as *const u8);
		let t21 = eq64(t20, splat64(x11));
		x12 = t17 & t21;
		let t22 = x10 + splat64(320u64);
		let t23: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(320u64 as u64 as usize));
		let t24 = splat64(64u64);
		sta_u64(t22, live, t24);
		let mut t25 = Z8;
		let t26 = live & x12;
		let t27 = live & !x12;
		{
			let t28 = splat(1u32);
			t25 = bsl_r(t26, t28, t25);
		}
		{
			t25 = bsl_r(t27, t0, t25);
		}
		let t29 = x10 + splat64(344u64);
		let t30: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(344u64 as u64 as usize));
		let t31 = cat_w(lo(t25), Z8);
		sta_u64(t29, live, t31);
		let t32 = !x12;
		let t33 = live & t32;
		{
			let t34 = x10 + splat64(352u64);
			let t35: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(352u64 as u64 as usize));
			let t36 = splat64(0u64);
			sta_u64(t34, t33, t36);
			let t37 = x10 + splat64(360u64);
			let t38: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(360u64 as u64 as usize));
			sta_u64(t37, t33, t36);
			let t39 = x10 + splat64(368u64);
			let t40: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(368u64 as u64 as usize));
			sta_u64(t39, t33, t36);
			let t41 = x10 + splat64(376u64);
			let t42: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(376u64 as u64 as usize));
			sta_u64(t41, t33, t36);
			let t43 = x10 + splat64(328u64);
			let t44: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(328u64 as u64 as usize));
			sta_u64(t43, t33, t36);
		}
		let t45 = x10 + splat64(336u64);
		let t46: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(336u64 as u64 as usize));
		let t47 = splat64(1u64);
		sta_u64(t45, live, t47);
	}
}

