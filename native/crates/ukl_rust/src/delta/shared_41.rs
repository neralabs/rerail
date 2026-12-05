//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_run_walk`.
pub(super) unsafe fn id4a37a50ee4e64a7(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: bool, x4: R<4>, x5: R<2>, mut x6: R<2>) -> R<2> {
	let [mut x7, mut x8, mut x11, mut x13, mut x14, mut x15] = [Z2; 6];
	let [mut x9, mut x10, mut x12] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = if16236dec3605959(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
	let t1 = live & t0;
	{
		res = bsl_r(t1, x6, res);
		live = live & !t1;
	}
	if any(&live) {
		let t2 = Z2;
		x7 = t2;
		x8 = ieb6f112d9c60a996(l, lid0, live, x0b, x0i, x1, x2, &mut x7);
		let t3 = splat(4294967295u32);
		let t4 = ceq_r(x8, t3);
		let t5 = live & t4;
		{
			res = bsl_r(t5, x6, res);
			live = live & !t5;
		}
		if any(&live) {
			let t6 = iota(x0i);
			let t7 = ix_on(live, t6);
			x9 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t7, 120);
			let t8 = addrs_w(x9, live);
			let t9 = ix_on(live, t6);
			let t10 = ld_u64(x0b as *const u8, t9, 120);
			let t11: R<4>;
			let t12 = bits(&live);
			if t12.count_ones() <= 2 {
				let t13 = words4(t10);
				let t14 = words2(x2);
				let mut t15 = [0u32; 16];
				let mut t16 = t12;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t18 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, t17, t14[j]);
					let t19: u64 = t18 as usize as u64;
					t15[j] = t19 as u32;
					t15[8 + j] = (t19 >> 32) as u32;
				}
				t11 = regs4(t15);
			} else {
				t11 = ifdd55757cc152651(l, lid0, live, t10, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x10 = t11;
			let t20 = addrs_w(x10, live);
			let t21: R<2>;
			let t22 = bits(&live);
			if t22.count_ones() <= 2 {
				let t23 = words4(x10);
				let mut t24 = [0u32; 8];
				let mut t25 = t22;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8);
					t24[j] = t26;
				}
				t21 = regs2(t24);
			} else {
				t21 = i61236e0dd72aa90f(l, lid0, live, x10);
			}
			let t27 = splat(1u32);
			x11 = t21 - t27;
			let t28 = ix_on(live, t6);
			let t29 = ld_u64(x0b as *const u8, t28, 120);
			let t30: R<4>;
			let t31 = bits(&live);
			if t31.count_ones() <= 2 {
				let t32 = words4(t29);
				let mut t33 = [0u32; 16];
				let mut t34 = t31;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = id5db5c6602de181a(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8);
					let t36: u64 = t35 as usize as u64;
					t33[j] = t36 as u32;
					t33[8 + j] = (t36 >> 32) as u32;
				}
				t30 = regs4(t33);
			} else {
				t30 = ifbde9d973cc876c7(l, lid0, live, t29);
			}
			x12 = t30;
			let t37 = addrs_w(x12, live);
			let t38: R<2> = lo(x8);
			let t39 = x9 + cat_w(t38, Z2);
			x13 = lda_u32(t39, live);
			let mut t40 = live;
			loop {
				let t41 = cne_r(x13, t2);
				t40 = t40 & t41;
				if !any(&t40) { break; }
				let mut t42 = Z2;
				x14 = x13 - t27;
				x15 = ic89c111de4ea7955(l, lid0, t40, x0b, x0i, x1, x10, x14);
				let t43 = t40 & x15;
				{
					i9495b31cd8f4dbb3(l, lid0, t43, x12, 1u32);
				}
				let t44: R<2>;
				let t45 = bits(&t40);
				if t45.count_ones() <= 2 {
					let t46 = words4(x10);
					let t47 = words2(x14);
					let mut t48 = [0u32; 8];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j]);
						t48[j] = t50 as u32;
					}
					t44 = regs2(t48);
				} else {
					t44 = i3a9a1e2bf6fa96be(l, lid0, t40, x10, x14);
				}
				let t51 = splat(0i32 as u32);
				let t52: R<2> = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t44[r]), vreinterpretq_s32_u32(t51[r]))));
				let t53 = t40 & t52;
				if any(&t53) {
					t42 = t42 | t53;
				}
				let t54: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t40[r], live[r]), t42[r])));
				if any(&t54) {
					let t55: R<2>;
					let t56 = bits(&t54);
					if t56.count_ones() <= 2 {
						let mut t57 = [0u32; 8];
						let mut t58 = t56;
						while t58 != 0 {
							let j = t58.trailing_zeros() as usize;
							t58 &= t58 - 1;
							let t59: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t60 = ib6294ed1fdc3a1aa(l, lid0, splat(u32::MAX), t59);
							t57[j] = if t60 { u32::MAX } else { 0 };
						}
						t55 = regs2(t57);
					} else {
						t55 = if99e63e9e76a5f25(l, lid0, t54, x0b.wrapping_add(40u64 as usize), x0i);
					}
					let t61 = t54 & t55;
					let mut t62: R<2> = t55;
					if any(&t61) {
						let t63: R<4>;
						let t64 = bits(&t61);
						if t64.count_ones() <= 2 {
							let t65 = words4(x10);
							let t66 = words2(x14);
							let t67 = words2(x11);
							let mut t68 = [0u32; 16];
							let mut t69 = t64;
							while t69 != 0 {
								let j = t69.trailing_zeros() as usize;
								t69 &= t69 - 1;
								let t70 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j], t67[j]);
								let t71: u64 = t70 as u64;
								t68[j] = t71 as u32;
								t68[8 + j] = (t71 >> 32) as u32;
							}
							t63 = regs4(t68);
						} else {
							t63 = i1c5ec8f209decd30(l, lid0, t61, x10, x14, x11);
						}
						let t72 = ix_on(t61, t6);
						let t73 = ld_u32(x0b.wrapping_add(40u64 as usize).wrapping_add(48u64 as usize) as *const u8, t72, 120);
						let t74: R<2> = lo(t73);
						let t75 = lt64s(cat_w(t74, Z2), t63);
						t62 = bsl_r(t61, t75, t62);
					}
					let t76 = t54 & t62;
					if any(&t76) {
						t42 = t42 | t76;
					}
					let t77: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t54[r], live[r]), t42[r])));
					if any(&t77) {
						let t78 = i519a032ee3feae1a(l, lid0, t77, x0b, x0i, x1, x10, x14);
						let t79 = !t78;
						let t80 = t77 & t79;
						if any(&t80) {
							t42 = t42 | t80;
						}
						let t81: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t77[r], live[r]), t42[r])));
						if any(&t81) {
							let t82 = splat(2147483648u32);
							let t83 = x14 | t82;
							let t84: R<2>;
							let t85 = bits(&t81);
							if t85.count_ones() <= 2 {
								let t86 = words2(x1);
								let t87 = words2(t83);
								let t88 = words4(x4);
								let t89 = words2(x5);
								let t90 = words2(x6);
								let mut t91 = [0u32; 8];
								let mut t92 = t85;
								while t92 != 0 {
									let j = t92.trailing_zeros() as usize;
									t92 &= t92 - 1;
									let t93 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t86[j], t87[j], 1i32, ((t88[8 + j] as u64) << 32 | t88[j] as u64) as usize as *const u8, t89[j], t90[j]);
									t91[j] = t93;
								}
								t84 = regs2(t91);
							} else {
								let t94 = splat(1i32 as u32);
								t84 = iaca6dcb7086c6fe6(l, lid0, t81, x0b, x0i, x1, t83, t94, x4, x5, x6);
							}
							x6 = bsl_r(t81, t84, x6);
							if x3 {
								res = bsl_r(t81, x6, res);
								live = live & !t81;
							}
						}
					}
				}
				let t95 = t40 & live;
				if any(&t95) {
					let t96 = x13 - t27;
					let t97 = splat(4u32);
					let t98 = t97 * t96;
					let t99 = x7 + t98;
					let t100: R<2> = lo(t99);
					let t101 = x9 + cat_w(t100, Z2);
					let t102 = lda_u32(t101, t95);
					x13 = bsl_r(t95, t102, x13);
				}
				t40 = t40 & live;
			}
			if any(&live) {
				res = bsl_r(live, x6, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `ukl_atomic_max`.
#[inline]
pub(super) unsafe fn id4dc394187a5c3ac(l: &Launch, lid0: u32, k: R<2>, arg5_x0: *const u8, x1: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: R<2> = R(core::array::from_fn(|r| vbslq_u32(live[r], x1[r], Z)));
	let t1 = vmaxvq_u32(vmaxq_u32(t0[0], t0[1]));
	if t1 != 0 { AtomicU32::from_ptr(arg5_x0 as *mut u32).fetch_max(t1, Relaxed); }
	return res;
}

/// `wv_xoutputs`.
pub(super) unsafe fn id500c28021a45ff1(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<2>, x3: R<4>, x4: R<2>) -> R<2> {
	let [mut x5, mut x6, mut x7, mut x8] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	x5 = i57573a10148c7564(l, lid0, live, t2, x2);
	let t3 = Z2;
	x7 = t3;
	let t4 = splat(2u32);
	let t5 = ceq_r(x5, t4);
	let mut t6 = Z2;
	let t7 = live & t5;
	let t8 = live & !t5;
	if any(&t7) {
		let t9 = i007b2ed762343eb9(l, lid0, t7, x0b, x0i, x2, &mut x6, &mut x7);
		t6 = bsl_r(t7, t9, t6);
	}
	{
		let t10 = splat(4294967295u32);
		t6 = bsl_r(t8, t10, t6);
	}
	x8 = t6;
	let t11 = splat(4294967295u32);
	let t12 = cne_r(x8, t11);
	let t13 = live & t12;
	if any(&t13) {
		let t14 = ic822e6cdebf07ae5(l, lid0, t13, x0b, x0i, x2, x8, x3, x4);
		res = bsl_r(t13, t14, res);
		live = live & !t13;
	}
	if any(&live) {
		let t15 = splat(1u32);
		let t16 = ceq_r(x5, t15);
		let t17 = ceq_r(x5, t4);
		let t18 = t16 | t17;
		let t19 = live & t18;
		if any(&t19) {
			let t20 = iae6561015bba725d(l, lid0, t19, x0b, x0i, x2, 0i32 != 0, x3, x4);
			res = bsl_r(t19, t20, res);
			live = live & !t19;
		}
		if any(&live) {
			let t21 = splat(7u32);
			let t22 = ceq_r(x5, t21);
			let t23 = live & t22;
			if any(&t23) {
				let t24 = i796201816ff9a8fa(l, lid0, t23, x0b, x0i, x1, x2);
				let mut t25 = Z2;
				let t26 = t23 & t24;
				let t27 = t23 & !t24;
				{
					t25 = bsl_r(t26, t15, t25);
				}
				{
					t25 = bsl_r(t27, t3, t25);
				}
				x6 = bsl_r(t23, t25, x6);
			}
			let t28 = live & !t22;
			if any(&t28) {
				let t29 = splat(4u32);
				let t30 = ceq_r(x5, t29);
				let t31 = t28 & t30;
				let mut t32: R<2> = t30;
				if any(&t31) {
					let t33 = ix_on(t31, t0);
					let t34 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t33, 120);
					let t35: R<2>;
					let t36 = bits(&t31);
					if t36.count_ones() <= 2 {
						let t37 = words4(t34);
						let t38 = words2(x2);
						let mut t39 = [0u32; 8];
						let mut t40 = t36;
						while t40 != 0 {
							let j = t40.trailing_zeros() as usize;
							t40 &= t40 - 1;
							let t41 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8, t38[j]);
							t39[j] = t41;
						}
						t35 = regs2(t39);
					} else {
						t35 = i781c451ddbdf025e(l, lid0, t31, t34, x2);
					}
					let t42 = ceq_r(t35, t29);
					t32 = bsl_r(t31, t42, t32);
				}
				let t43 = t28 & t32;
				if any(&t43) {
					let t44 = ic3b58a5e0c2b3ccc(l, lid0, t43, x0b, x0i, x2, 0u32);
					let t45 = !t44;
					let t46 = t43 & t45;
					let mut t47: R<2> = t45;
					if any(&t46) {
						let t48 = ic3b58a5e0c2b3ccc(l, lid0, t46, x0b, x0i, x2, 1u32);
						let t49 = !t48;
						t47 = bsl_r(t46, t49, t47);
					}
					let mut t50 = Z2;
					let t51 = t43 & t47;
					let t52 = t43 & !t47;
					{
						t50 = bsl_r(t51, t15, t50);
					}
					{
						t50 = bsl_r(t52, t3, t50);
					}
					x6 = bsl_r(t43, t50, x6);
				}
				let t53 = t28 & !t32;
				if any(&t53) {
					let t54 = splat(3u32);
					let t55 = ceq_r(x5, t54);
					let t56 = ceq_r(x5, t29);
					let t57 = t55 | t56;
					let t58 = t53 & t57;
					if any(&t58) {
						let t59 = splat64(0u64);
						let t60 = iae6561015bba725d(l, lid0, t58, x0b, x0i, x2, 1i32 != 0, t59, t3);
						let t61 = cgt_r(t60, t3);
						let t62 = ix_on(t58, t0);
						let t63 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t62, 120);
						let t64: R<2>;
						let t65 = bits(&t58);
						if t65.count_ones() <= 2 {
							let t66 = words4(t63);
							let t67 = words2(x2);
							let mut t68 = [0u32; 8];
							let mut t69 = t65;
							while t69 != 0 {
								let j = t69.trailing_zeros() as usize;
								t69 &= t69 - 1;
								let t70 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, t67[j]);
								t68[j] = if t70 { u32::MAX } else { 0 };
							}
							t64 = regs2(t68);
						} else {
							t64 = i263e13c2604cb973(l, lid0, t58, t63, x2);
						}
						let t71: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t61[r])));
						let t72: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t64[r])));
						let t73 = cne_r(t71, t72);
						let mut t74 = Z2;
						let t75 = t58 & t73;
						let t76 = t58 & !t73;
						{
							t74 = bsl_r(t75, t15, t74);
						}
						{
							t74 = bsl_r(t76, t3, t74);
						}
						x6 = bsl_r(t58, t74, x6);
					}
					let t77 = t53 & !t57;
					if any(&t77) {
						let t78 = ix_on(t77, t0);
						let t79 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t78, 120);
						let t80: R<2>;
						let t81 = bits(&t77);
						if t81.count_ones() <= 2 {
							let t82 = words4(t79);
							let t83 = words2(x2);
							let mut t84 = [0u32; 8];
							let mut t85 = t81;
							while t85 != 0 {
								let j = t85.trailing_zeros() as usize;
								t85 &= t85 - 1;
								let t86 = ifb066e14d7cc12e7(l, lid0, splat(u32::MAX), ((t82[8 + j] as u64) << 32 | t82[j] as u64) as usize as *const u8, t83[j]);
								t84[j] = t86;
							}
							t80 = regs2(t84);
						} else {
							t80 = i64766a7a4af7cd88(l, lid0, t77, t79, x2);
						}
						let t87: R<2>;
						let t88 = bits(&t77);
						if t88.count_ones() <= 2 {
							let t89 = words2(x2);
							let mut t90 = [0u32; 8];
							let mut t91 = t88;
							while t91 != 0 {
								let j = t91.trailing_zeros() as usize;
								t91 &= t91 - 1;
								let t92 = i810d499c41928af9(l, lid0, splat(u32::MAX), t89[j], 0u32);
								t90[j] = t92;
							}
							t87 = regs2(t90);
						} else {
							t87 = ia1359a0fdae0f49b(l, lid0, t77, x2, t3);
						}
						let t93 = ib1b6c33306a322c0(l, lid0, t77, x0b, x0i, t87);
						let t94: R<2>;
						let t95 = bits(&t77);
						if t95.count_ones() <= 2 {
							let t96 = words2(x2);
							let mut t97 = [0u32; 8];
							let mut t98 = t95;
							while t98 != 0 {
								let j = t98.trailing_zeros() as usize;
								t98 &= t98 - 1;
								let t99 = i810d499c41928af9(l, lid0, splat(u32::MAX), t96[j], 1u32);
								t97[j] = t99;
							}
							t94 = regs2(t97);
						} else {
							t94 = ia1359a0fdae0f49b(l, lid0, t77, x2, t15);
						}
						let t100 = ib1b6c33306a322c0(l, lid0, t77, x0b, x0i, t94);
						let t101: R<2>;
						let t102 = bits(&t77);
						if t102.count_ones() <= 2 {
							let t103 = words2(t80);
							let t104 = words4(t93);
							let t105 = words4(t100);
							let mut t106 = [0u32; 8];
							let mut t107 = t102;
							while t107 != 0 {
								let j = t107.trailing_zeros() as usize;
								t107 &= t107 - 1;
								let t108 = i0cb4574049686a9f(l, lid0, splat(u32::MAX), t103[j], ((t104[8 + j] as u64) << 32 | t104[j] as u64) as i64, ((t105[8 + j] as u64) << 32 | t105[j] as u64) as i64);
								t106[j] = if t108 { u32::MAX } else { 0 };
							}
							t101 = regs2(t106);
						} else {
							t101 = i3c463b17d7d43b4e(l, lid0, t77, t80, t93, t100);
						}
						let mut t109 = Z2;
						let t110 = t77 & t101;
						let t111 = t77 & !t101;
						{
							t109 = bsl_r(t110, t15, t109);
						}
						{
							t109 = bsl_r(t111, t3, t109);
						}
						x6 = bsl_r(t77, t109, x6);
					}
				}
			}
			let t112 = ceq_r(x6, t15);
			let t113 = ne64(x3, splat64(0u64));
			let t114 = t112 & t113;
			let t115 = live & t114;
			if any(&t115) {
				let t116 = ix_on(t115, t0);
				let t117 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t116, 120);
				let t118 = ix_on(t115, t0);
				let t119 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t118, 120);
				let t120 = bits(&t115);
				if t120.count_ones() <= 2 {
					let t121 = words4(t117);
					let t122 = words2(t119);
					let t123 = words4(x3);
					let t124 = words2(x4);
					let mut t125 = t120;
					while t125 != 0 {
						let j = t125.trailing_zeros() as usize;
						t125 &= t125 - 1;
						i801f0b8e448c8dac(l, lid0, splat(u32::MAX), ((t121[8 + j] as u64) << 32 | t121[j] as u64) as usize as *const u8, t122[j], ((t123[8 + j] as u64) << 32 | t123[j] as u64) as usize as *const u8, t124[j], 1i32, 4294967295u32, 0u32);
					}
				} else {
					let t126 = splat(1i32 as u32);
					i3256699002eb6545(l, lid0, t115, t117, t119, x3, x4, t126, t11, t3);
				}
			}
			res = bsl_r(live, x6, res);
			live = live & !live;
		}
	}
	res
}

/// `delta_batch_in_inner`.
pub(super) unsafe fn id51918f3e2a19461(l: &Launch, lid0: u32, x0: *const u8, arg1: *const u8, arg2: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x4: bool = false;
	let mut x5: u32 = 0;
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			x4 = (arg2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
			if x4 {
				(arg2.wrapping_add((8u32.wrapping_add((x0.wrapping_add(8usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
			} else {
				(arg2.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((arg2.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
			}
			x5 = 0u32;
			loop {
				if !(x5 < (x0 as *const u32).read_unaligned()) { break; }
				x6 = arg1.wrapping_add((x5.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				if x4 {
					(x6.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
				}
				x7 = 0u32;
				loop {
					if !(x7 < (x0.wrapping_add(4usize) as *const u32).read_unaligned()) { break; }
					x8 = (arg2.wrapping_add(((x0.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_add(x5.wrapping_mul((x0.wrapping_add(4usize) as *const u32).read_unaligned())).wrapping_add(x7) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					if ((x8) != (4294967295u32)) {
						(x6.wrapping_add((60u32.wrapping_add(x7) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((arg2.wrapping_add((72u32.wrapping_add(x8) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					}
					let t4 = x7;
					x7 = x7.wrapping_add(1u32);
				}
				let t5 = x5;
				x5 = x5.wrapping_add(1u32);
			}
		}
	}
}

/// `clif_f16_checkpoint`.
pub(super) unsafe fn id5a932b1465afc85(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<4> {
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	x3 = ibf12e0dfc47d0513(l, lid0, live, x0, x1, 3u32);
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))));
	x4 = i8c4b0bf47ab15e17(l, lid0, live, x0, x1, 4u32, t0);
	let t1 = splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32));
	let t2 = x2 & t1;
	let t3 = t2 * x3;
	let t4 = ic65a01c882b55ec6(l, lid0, live, x0, x1, x4, t3, 8u32);
	let t5 = icaf6156530ff21ea(l, lid0, live, x3);
	res = t4 & t5;
	return res;
}

/// `layer_end`.
pub(super) unsafe fn id5b59eaf3cbf8865(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut x2 = Z2;
	let mut x1 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(336u64);
	let t1 = lda_u64(t0, live);
	x1 = x0 + t1;
	let t2 = addrs_w(x1, live);
	let t3 = x0 + splat64(444u64);
	x2 = lda_u32(t3, live);
	let t4 = Z2;
	let t5 = ceq_r(x2, t4);
	let t6 = live & !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8 = x0 + splat64(392u64);
		let t9 = lda_u64(t8, t6);
		let t10 = eq64(t9, splat64(0u64));
		t7 = bsl_r(t6, t10, t7);
	}
	let t11 = live & t7;
	if any(&t11) {
		let t12: R<2>;
		let t13 = bits(&t11);
		if t13.count_ones() <= 2 {
			let t14 = words4(x1);
			let mut t15 = [0u32; 8];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = i75e0822080ef6781(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8);
				t15[j] = t17;
			}
			t12 = regs2(t15);
		} else {
			t12 = iab637e69ae2fad5d(l, lid0, t11, x1);
		}
		res = bsl_r(t11, t12, res);
		live = live & !t11;
	}
	if any(&live) {
		let t18: R<2>;
		let t19 = bits(&live);
		if t19.count_ones() <= 2 {
			let t20 = words4(x1);
			let mut t21 = [0u32; 8];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8);
				t21[j] = t23;
			}
			t18 = regs2(t21);
		} else {
			t18 = ied1a1717c6a5b3c8(l, lid0, live, x1);
		}
		let t24 = x0 + splat64(392u64);
		let t25 = lda_u64(t24, live);
		let t26 = x0 + t25;
		let t27 = splat(2u32);
		let t28 = ceq_r(x2, t27);
		let mut t29 = Z2;
		let t30 = live & t28;
		let t31 = live & !t28;
		{
			let t32 = splat(4u32);
			t29 = bsl_r(t30, t32, t29);
		}
		{
			let t33 = splat(4u32);
			t29 = bsl_r(t31, t33, t29);
		}
		let t34: R<2> = lo(t29);
		let t35 = t26 + cat_w(t34, Z2);
		let t36 = lda_u32(t35, live);
		let t37 = t18 + t36;
		res = bsl_r(live, t37, res);
		live = live & !live;
	}
	res
}

/// `delta_work`.
pub(super) unsafe fn id5db5c6602de181a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> *const u8 {
	let mut x1: u64 = 0;
	let mut x2: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	x1 = (x0 as *const u64).read_unaligned();
	x2 = x0.wrapping_add(8usize).wrapping_add(x1.wrapping_sub(1u64).wrapping_mul(32u64) as usize);
	let mut t0: bool = x1 != 0u64;
	if t0 {
		t0 = (x2 as *const u32).read_unaligned() == 4294967295u32;
	}
	let t1: *const u8;
	if t0 {
		t1 = (x2.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(320usize);
	} else {
		t1 = 0u64 as u64 as usize as *const u8;
	}
	res = t1;
	return res;
}

/// `consolidate_header_inner`.
pub(super) unsafe fn id5f34aa184b4acaa(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i3582eea3a10c77e6(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i1d8114d53f61549b(l, lid0, live, t11, arg2.wrapping_add(0usize), 1u32);
	}
}

/// `cache_hash`.
pub(super) unsafe fn id5f3bfe3600ac355(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32, x2: *const u8) -> R<2> {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 0u64;
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		x3 = x3 | ((x2.wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl((16u32.wrapping_mul(x4) as u64) as u32);
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t1: u64 = (x1 as u64).wrapping_shl(40u64 as u32);
	let t2 = splat(t1 as u32);
	let t3 = splat((t1 >> 32) as u32);
	let t4 = x0 ^ t2;
	let t5 = cat_w(t4, lo(t3));
	x5 = t5 * splat64(11400714819323198485u64);
	x5 = x5 ^ splat64(x3.wrapping_mul(14029467366897019727u64));
	let t6 = shr64(x5, 29u64 as u32);
	x5 = x5 ^ t6;
	let t7 = shr64(x5, 32u64 as u32);
	res = lo(t7);
	return res;
}

/// `atom_is`.
pub(super) unsafe fn id5f5a128c9d3b9ab(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: *const u8) -> R<2> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = ib161abb0e61ee47a(l, lid0, live, x0, 88u32, 1u32);
	let t0: u32;
	if ((x1) == (0u32)) {
		t0 = 0u32;
	} else {
		t0 = i8789064763663711(l, lid0, live, x0, x1.wrapping_sub(1u32));
	}
	x4 = t0;
	x5 = i8789064763663711(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t1 = live;
	loop {
		let t2 = if1a329d55dbcbb82(l, lid0, t1, x2, &mut x6, &mut x7);
		x8 = bsl_r(t1, t2, x8);
		let t3 = Z2;
		let t4 = cne_r(t2, t3);
		let t5 = splat(4294967295u32);
		let t6 = cne_r(x8, t5);
		let t7 = t4 & t6;
		t1 = t1 & t7;
		if !any(&t1) { break; }
		x9 = 0u32;
		let mut t8 = t1;
		loop {
			let t9 = splat(x9);
			let t10 = clt_r(t9, x8);
			t8 = t8 & t10;
			if !any(&t8) { break; }
			let mut t11 = splat(if x4 >= x5 { u32::MAX } else { 0 });
			if !(((x4) >= (x5))) {
				let t12: R<2> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))));
				let t13 = splat(255u32);
				let t14 = t12 & t13;
				let t15 = splat((a1.wrapping_add((x3.wrapping_add(x4) as u64) as usize) as *const u8).read_unaligned() as u32);
				t11 = cne_r(t15, t14);
			}
			let t16 = t11 & t8;
			if any(&t16) {
				let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t8, t17, res);
				live = live & !t8;
			}
			let t18 = t8 & live;
			let t19 = x9;
			x9 = x9.wrapping_add(1u32);
			let t20 = x4;
			x4 = x4.wrapping_add(1u32);
			t8 = t8 & live;
		}
		t1 = t1 & live;
	}
	if any(&live) {
		let t21 = Z2;
		let t22 = ceq_r(x8, t21);
		let t23 = splat(if x4 == x5 { u32::MAX } else { 0 });
		let t24 = t22 & t23;
		res = bsl_r(live, t24, res);
		return res;
	}
	res
}

/// `chains_scan_inner`.
pub(super) unsafe fn id675764e721d8e0e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i3582eea3a10c77e6(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i96dd00cb5a01aa24(l, lid0, live, arg0, arg2);
		x13 = 0u32;
		x14 = 0u32;
		x15 = 0u32;
		x16 = 0u32;
		x17 = 0u32;
		loop {
			if !(x17 < x12) { break; }
			x18 = 2576u32.wrapping_add(16u32.wrapping_mul(x17));
			x19 = (x11.wrapping_add((x18.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			x20 = (x11.wrapping_add((x18.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
			x13 = x13.wrapping_add(x19);
			x14 = x14.wrapping_add(x19.wrapping_mul((x11.wrapping_add((x18 as u64) as usize) as *const u32).read_unaligned()));
			let mut t11: bool = x19 > 0u32;
			if t11 {
				t11 = (x20 & 65535u32) > x15;
			}
			if t11 {
				x15 = x20 & 65535u32;
			}
			x16 = x16.wrapping_add(x19.wrapping_mul(x20.wrapping_shr(16u32 as u32)));
			let t12 = x17;
			x17 = x17.wrapping_add(1u32);
		}
		x21 = 16u32;
		loop {
			if !(x21 < 2u32.wrapping_mul(x16.wrapping_add(x13))) { break; }
			x21 = x21.wrapping_mul(2u32);
		}
		x22 = 2576u32.wrapping_add(16u32.wrapping_mul(x12)).wrapping_add(7u32) & (!7u32);
		x23 = x22.wrapping_add(8u32.wrapping_mul(x21));
		x24 = x23.wrapping_add(4u32.wrapping_mul(x13));
		x25 = x24.wrapping_add(4u32.wrapping_mul(x13)).wrapping_add(7u32) & (!7u32);
		x26 = x25.wrapping_add(4u32.wrapping_mul(x14));
		let t13 = i8e0c80718530827d(l, lid0, live, arg5, 11u32, x26 as u64);
		if !(t13) {
			return;
		}
		x27 = 0u32;
		x28 = x25;
		x29 = 0u32;
		loop {
			if !(x29 < x12) { break; }
			x30 = 2576u32.wrapping_add(16u32.wrapping_mul(x29));
			x31 = (x11.wrapping_add((x30 as u64) as usize) as *const u32).read_unaligned();
			x32 = (x11.wrapping_add((x30.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			(x11.wrapping_add((x30 as u64) as usize) as *mut u32).write_unaligned(x27);
			x33 = 0u32;
			loop {
				if !(x33 < x32) { break; }
				(x11.wrapping_add((x23.wrapping_add(4u32.wrapping_mul(x27)) as u64) as usize) as *mut u32).write_unaligned(x28);
				let t14 = x27;
				x27 = x27.wrapping_add(1u32);
				x28 = x28.wrapping_add(4u32.wrapping_mul(x31));
				let t15 = x33;
				x33 = x33.wrapping_add(1u32);
			}
			let t16 = x29;
			x29 = x29.wrapping_add(1u32);
		}
		x34 = 0u32;
		loop {
			if !(x34 < 2u32.wrapping_mul(x21)) { break; }
			(x11.wrapping_add((x22.wrapping_add(4u32.wrapping_mul(x34)) as u64) as usize) as *mut u32).write_unaligned(0u32);
			let t17 = x34;
			x34 = x34.wrapping_add(1u32);
		}
		(x11.wrapping_add(448usize) as *mut u32).write_unaligned(x12);
		(x11.wrapping_add(452usize) as *mut u32).write_unaligned(x13);
		(x11.wrapping_add(456usize) as *mut u32).write_unaligned(x15);
		(x11.wrapping_add(480usize) as *mut u32).write_unaligned(x21);
		(x11.wrapping_add(484usize) as *mut u32).write_unaligned(x22);
		(x11.wrapping_add(488usize) as *mut u32).write_unaligned(x23);
		(x11.wrapping_add(504usize) as *mut u32).write_unaligned(x24);
		(x11.wrapping_add(492usize) as *mut u32).write_unaligned(x26);
	}
}

/// `bloom_words`.
pub(super) unsafe fn id6a5a87afdb46d2f(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(10u32);
	let t1 = x0 * t0;
	let t2 = splat(63u32);
	let t3 = t1 + t2;
	x1 = R(core::array::from_fn(|r| vshlq_u32(t3[r], vdupq_n_s32(-6))));
	x2 = splat(1u32);
	let mut t4 = live;
	loop {
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let mut t6 = t5;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = words2(x1);
				let mut x1_j: u32 = t7[j];
				let t8 = words2(x2);
				let mut x2_j: u32 = t8[j];
				loop {
					if !(x2_j < x1_j) { break; }
					x2_j = x2_j.wrapping_mul(2u32);
				}
				let mut t9 = words2(x2);
				t9[j] = x2_j as u32;
				x2 = regs2(t9);
			}
			break;
		}
		let t10 = clt_r(x2, x1);
		t4 = t4 & t10;
		if !any(&t4) { break; }
		let t11 = splat(2u32);
		let t12 = x2 * t11;
		x2 = bsl_r(t4, t12, x2);
	}
	res = x2;
	return res;
}

/// `po_arity`.
pub(super) unsafe fn id7807d52205fa905(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b.wrapping_add(32u64 as usize) as *const u8, t3, 64);
	x3 = if325b24a298b10d1(l, lid0, live, x0, t2, t4, x2);
	let t5 = ix_on(live, t0);
	let t6 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t5, 64);
	let t7 = ix_on(live, t0);
	let t8 = ld_u64(x1b.wrapping_add(32u64 as usize) as *const u8, t7, 64);
	let t9 = i1402d12c24b15e5d(l, lid0, live, x0, x3);
	let t10 = ic73746ec1e691f71(l, lid0, live, x0, x3);
	res = i0fef4c6c6236848c(l, lid0, live, x0, t6, t8, t9, t10);
	return res;
}

/// `rr_child`.
pub(super) unsafe fn id7b7b92daa0cd349(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 34], x1: R<2>, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = i51c338a95997ab09(l, lid0, live, &mut (*x0), x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = i2d38ed1af57f01c4(l, lid0, t0, &mut (*x0), x3);
		let t4 = splat(x2);
		let t5 = ceq_r(t3, t4);
		let t6 = t0 & t5;
		{
			res = bsl_r(t6, x3, res);
			live = live & !t6;
		}
		let t7 = t0 & live;
		x3 = ic34c543e0f862541(l, lid0, t7, &mut (*x0), x1, x3);
		t0 = t0 & live;
	}
	if any(&live) {
		let t8 = splat(4294967295u32);
		res = bsl_r(live, t8, res);
		live = live & !live;
	}
	res
}

/// `state_first`.
pub(super) unsafe fn id7d15ff9ae16096e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: R<4>) -> R<2> {
	let mut x4 = [[0u8; 200]; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	let t1 = splat(x1);
	let t2 = i851e628b688fdd07(l, lid0, live, t0, t1, x2, x3);
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	res = ia1e5bde1aff41bb7(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
	return res;
}

/// `layer_get`.
pub(super) unsafe fn id82f446fd66e91d4(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t1, 200);
	i44c231b308580042(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t3, 200);
	let t5 = tst_r(t4, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7 = ix_on(t6, t0);
		let t8 = ld_u64(x0b as *const u8, t7, 200);
		let t9 = ix_on(t6, t0);
		let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 200);
		let t11 = x1 - t10;
		let t12: R<4>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = words4(t8);
			let t15 = words2(t11);
			let t16 = words2(x2);
			let mut t17 = [0u32; 16];
			let mut t18 = t13;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
				let t20: u64 = t19 as u64;
				t17[j] = t20 as u32;
				t17[8 + j] = (t20 >> 32) as u32;
			}
			t12 = regs4(t17);
		} else {
			t12 = i1c5ec8f209decd30(l, lid0, t6, t8, t11, x2);
		}
		res = bsl_w(t6, t12, res);
		live = live & !t6;
	}
	if any(&live) {
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t21, 200);
		let t23 = eq64(t22, splat64(0u64));
		let t24 = live & t23;
		if any(&t24) {
			let t25 = ix_on(t24, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 200);
			let t27: R<4>;
			let t28 = bits(&t24);
			if t28.count_ones() <= 2 {
				let t29 = words4(t26);
				let t30 = words2(x1);
				let t31 = words2(x2);
				let mut t32 = [0u32; 16];
				let mut t33 = t28;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j]);
					t32[j] = vgetq_lane_u32::<0>(t34[0]);
					t32[8 + j] = vgetq_lane_u32::<0>(t34[2]);
				}
				t27 = regs4(t32);
			} else {
				t27 = iafb2cfadabd7f763(l, lid0, t24, t26, x1, x2);
			}
			res = bsl_w(t24, t27, res);
			live = live & !t24;
		}
		if any(&live) {
			let t35 = ix_on(live, t0);
			let t36 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t35, 200);
			let t37 = splat(2u32);
			let t38 = ceq_r(t36, t37);
			let mut t39 = Z4;
			let t40 = live & t38;
			let t41 = live & !t38;
			if any(&t40) {
				let t42 = ix_on(t40, t0);
				let t43 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t42, 200);
				let t44 = ix_on(t40, t0);
				let t45 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t44, 200);
				let t46 = x1 - t45;
				let t47: R<4>;
				let t48 = bits(&t40);
				if t48.count_ones() <= 2 {
					let t49 = words4(t43);
					let t50 = words2(t46);
					let t51 = words2(x2);
					let mut t52 = [0u32; 16];
					let mut t53 = t48;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = ifd4caa56b51b686f(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j]);
						let t55: u64 = t54 as u64;
						t52[j] = t55 as u32;
						t52[8 + j] = (t55 >> 32) as u32;
					}
					t47 = regs4(t52);
				} else {
					t47 = i80d994ca27dbd6c7(l, lid0, t40, t43, t46, x2);
				}
				t39 = bsl_w(t40, t47, t39);
			}
			if any(&t41) {
				let t56 = ix_on(t41, t0);
				let t57 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t56, 200);
				let t58 = ix_on(t41, t0);
				let t59 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t58, 200);
				let t60 = x1 - t59;
				let t61: R<4>;
				let t62 = bits(&t41);
				if t62.count_ones() <= 2 {
					let t63 = words4(t57);
					let t64 = words2(t60);
					let t65 = words2(x2);
					let mut t66 = [0u32; 16];
					let mut t67 = t62;
					while t67 != 0 {
						let j = t67.trailing_zeros() as usize;
						t67 &= t67 - 1;
						let t68 = i725d74c5282a2592(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], t65[j]);
						let t69: u64 = t68 as u64;
						t66[j] = t69 as u32;
						t66[8 + j] = (t69 >> 32) as u32;
					}
					t61 = regs4(t66);
				} else {
					t61 = i65892bd76409583f(l, lid0, t41, t57, t60, x2);
				}
				t39 = bsl_w(t41, t61, t39);
			}
			res = bsl_w(live, t39, res);
			live = live & !live;
		}
	}
	res
}

/// `rr_lang_fns_at`.
pub(super) unsafe fn id835f5f0473d9410(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = (x0.wrapping_add(328usize) as *const u32).read_unaligned();
	x2 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x3 = 336u32.wrapping_add(4u32.wrapping_mul(x1));
	res = x3.wrapping_add(4u32.wrapping_mul(x2)).wrapping_add((x0.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x2.wrapping_sub(1u32))) as u64) as usize) as *const u32).read_unaligned()).wrapping_add(3u32) & (!3u32);
	return res;
}

/// `sk_labels_begin`.
pub(super) unsafe fn id84be3b65dfadb76(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add(48usize) as *mut u64).write_unaligned(128u64);
	x1 = 0u32;
	loop {
		if !(x1 < 128u32) { break; }
		(x0.wrapping_add(18768usize).wrapping_add((x1 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(-1i64);
		(x0.wrapping_add(18768usize).wrapping_add((x1 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(0i64);
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	(x0.wrapping_add(72usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(56usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(8usize) as *mut u64).write_unaligned(2u64);
	(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
}

/// `wave_filter_scan_inner`.
pub(super) unsafe fn id88ff0683bb9f50e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: *const u8 = core::ptr::null();
	let mut x24: *const u8 = core::ptr::null();
	let mut x25: *const u8 = core::ptr::null();
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i3582eea3a10c77e6(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = ib088d4c63183690b(l, lid0, live, x12);
		x14 = 0u32;
		x15 = 0u32;
		x16 = 0u32;
		x17 = i6c8d9ff3a92adc0d(l, lid0, live, x11);
		x18 = (arg2 as *const u32).read_unaligned();
		x19 = 0u32;
		't11: loop {
			if !(x19 < x13) { break; }
			't12: {
				let t13 = i42df9b8a8d868343(l, lid0, live, x12, x19, 3u32);
				x20 = (x12.wrapping_add((t13 as u64) as usize) as *const u32).read_unaligned();
				if (((x20).wrapping_shr((28u32) as u32)) != (5u32)) {
					break 't12;
				}
				let t14 = i9568d7140582a59f(l, lid0, live, x11, x12, x19, x18);
				if t14 {
					x15 = x15.wrapping_add(x20 & 268435455u32);
				} else {
					x14 = x14.wrapping_add(x20 & 268435455u32);
					let t15 = x16;
					x16 = x16.wrapping_add(1u32);
				}
			}
			let t16 = x19;
			x19 = x19.wrapping_add(1u32);
		}
		let t17: u32;
		if (((arg2.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
			t17 = 0u32;
		} else {
			let t18 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t17 = ib088d4c63183690b(l, lid0, live, t18);
		}
		x21 = t17;
		let t19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x22 = ib088d4c63183690b(l, lid0, live, t19);
		let t20: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x21.wrapping_add(x14))) as u64;
		let t21 = i8e0c80718530827d(l, lid0, live, arg5, 4u32, t20);
		if !(t21) {
			return;
		}
		let t22: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x22.wrapping_add(x15))) as u64;
		let t23 = i8e0c80718530827d(l, lid0, live, arg5, 7u32, t22);
		if !(t23) {
			return;
		}
		let t24 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i6d204e5f9f891431(l, lid0, live, x11, x12, t24, x13, x18, 5u32);
		x23 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x24 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x26 = x21;
		x27 = x22;
		x28 = 0u32;
		't25: loop {
			if !(x28 < x13) { break; }
			't26: {
				let t27 = i42df9b8a8d868343(l, lid0, live, x12, x28, 3u32);
				x29 = (x12.wrapping_add((t27 as u64) as usize) as *const u32).read_unaligned();
				if (((x29).wrapping_shr((28u32) as u32)) != (5u32)) {
					break 't26;
				}
				let t28 = i9568d7140582a59f(l, lid0, live, x11, x12, x28, x18);
				if t28 {
					let t29 = i42df9b8a8d868343(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t29 as u64) as usize) as *mut u32).write_unaligned(1342177280u32 | x27);
					x27 = x27.wrapping_add(x29 & 268435455u32);
				} else {
					let t30 = i42df9b8a8d868343(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t30 as u64) as usize) as *mut u32).write_unaligned(1342177280u32 | x26);
					x26 = x26.wrapping_add(x29 & 268435455u32);
				}
			}
			let t31 = x28;
			x28 = x28.wrapping_add(1u32);
		}
		(x23.wrapping_add(320usize) as *mut u32).write_unaligned(x26);
		(x23.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		(x24.wrapping_add(320usize) as *mut u32).write_unaligned(x27);
		(x24.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		let mut t32: bool = 5u32 == 1u32;
		if !t32 {
			t32 = 5u32 == 2u32;
		}
		let mut t33: bool = t32;
		if !t33 {
			t33 = 5u32 == 3u32;
		}
		if t33 {
			(x25.wrapping_add(336usize) as *mut u64).write_unaligned((x25.wrapping_add(336usize) as *const u64).read_unaligned().wrapping_add(x16 as u64));
		}
	}
}

/// `ch_lower`.
pub(super) unsafe fn id8ac5aae1374cee7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>, x5: *const u8, x6: R<2>, x7: bool) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x19: bool = false;
	let mut x30: u32 = 0;
	let mut x37: u32 = 0;
	let mut x40: u32 = 0;
	let mut x42: u32 = 0;
	let mut x44: u32 = 0;
	let mut x59: u32 = 0;
	let mut x68: u32 = 0;
	let mut x79: u32 = 0;
	let mut x87: u32 = 0;
	let [mut x11, mut x15, mut x16, mut x17, mut x18, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x29, mut x31, mut x33, mut x34, mut x35, mut x36, mut x38, mut x39, mut x41, mut x45, mut x47, mut x52, mut x53, mut x54, mut x55, mut x56, mut x57, mut x58, mut x60, mut x62, mut x63, mut x64, mut x65, mut x66, mut x67, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x76, mut x77, mut x78, mut x80, mut x82, mut x83, mut x84, mut x85, mut x86, mut x88, mut x90, mut x91, mut x92, mut x93] = [Z2; 56];
	let [mut x8, mut x9, mut x10, mut x12, mut x13, mut x14, mut x20, mut x21, mut x28, mut x32, mut x43, mut x46, mut x48, mut x49, mut x50, mut x51, mut x61, mut x75, mut x81, mut x89] = [Z4; 20];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i0783555482ba722f(l, lid0, live, x0, x2);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		let t4 = Z2;
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = splat64(a0 as usize as u64);
		let t6 = splat(a1);
		let t7 = Z2;
		x8 = i6fd4fd02b9903dc0(l, lid0, live, t5, t6, x2, t7);
		let t8 = splat(1u32);
		x9 = i6fd4fd02b9903dc0(l, lid0, live, t5, t6, x2, t8);
		let t9 = splat(2u32);
		x10 = i6fd4fd02b9903dc0(l, lid0, live, t5, t6, x2, t9);
		x11 = ifaaddb657c01ec76(l, lid0, live, x0, x1, x8, x9);
		let t10: R<4>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 16];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 26u32);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t10 = regs4(t12);
		} else {
			let t16 = i2d811dd0d40d6ed8(l, lid0, live, x1, 26u32);
			t10 = splat64(t16 as u64);
		}
		x12 = t10;
		let t17: R<4>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let mut t19 = [0u32; 16];
			let mut t20 = t18;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 25u32);
				let t22: u64 = t21 as u64;
				t19[j] = t22 as u32;
				t19[8 + j] = (t22 >> 32) as u32;
			}
			t17 = regs4(t19);
		} else {
			let t23 = i2d811dd0d40d6ed8(l, lid0, live, x1, 25u32);
			t17 = splat64(t23 as u64);
		}
		x13 = t17;
		let t24: R<4>;
		let t25 = bits(&live);
		if t25.count_ones() <= 2 {
			let mut t26 = [0u32; 16];
			let mut t27 = t25;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 27u32);
				let t29: u64 = t28 as u64;
				t26[j] = t29 as u32;
				t26[8 + j] = (t29 >> 32) as u32;
			}
			t24 = regs4(t26);
		} else {
			let t30 = i2d811dd0d40d6ed8(l, lid0, live, x1, 27u32);
			t24 = splat64(t30 as u64);
		}
		x14 = t24;
		x15 = t1;
		x16 = t1;
		x17 = t7;
		x18 = t7;
		x19 = 1i32 != 0;
		let t31 = splat64(0i64 as u64);
		x20 = t31;
		x21 = t31;
		x22 = i0394297a2d3236d8(l, lid0, live, x0, x8, x9, 1i32 != 0, t31, t31);
		let mut t32 = live;
		loop {
			let t33 = cne_r(x22, t1);
			t32 = t32 & t33;
			if !any(&t32) { break; }
			x20 = i1402d12c24b15e5d(l, lid0, t32, x0, x22);
			x21 = ic73746ec1e691f71(l, lid0, t32, x0, x22);
			x19 = 0i32 != 0;
			let t34 = splat(a2);
			let t35 = splat(4u32);
			let t36 = i6fd4fd02b9903dc0(l, lid0, t32, t5, t34, x22, t35);
			let t37: R<2>;
			let t38 = bits(&t32);
			if t38.count_ones() <= 2 {
				let t39 = words4(t36);
				let mut t40 = [0u32; 8];
				let mut t41 = t38;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					let t42 = icbed154f2bface7a(l, lid0, splat(u32::MAX), x1, ((t39[8 + j] as u64) << 32 | t39[j] as u64) as i64);
					t40[j] = if t42 { u32::MAX } else { 0 };
				}
				t37 = regs2(t40);
			} else {
				let t43 = splat64(x1 as usize as u64);
				t37 = i8b09ae887d7f6382(l, lid0, t32, t43, t36);
			}
			let t44 = !t37;
			let t45 = t32 & t44;
			{
				let t46 = x18;
				x18 = x18 - t45;
				let t47 = cgt_r(x3, t7);
				let t48 = ceq_r(x18, x3);
				let t49 = t47 & t48;
				let t50 = t45 & t49;
				{
					x15 = bsl_r(t50, x22, x15);
					x16 = bsl_r(t50, x17, x16);
				}
			}
			let t51 = x17;
			x17 = x17 - t32;
			let t52 = t32 & live;
			x22 = i0394297a2d3236d8(l, lid0, t52, x0, x8, x9, x19, x20, x21);
		}
		let t53 = !x11;
		let t54 = x18 + t8;
		let t55 = ceq_r(x3, t54);
		x23 = t53 & t55;
		let t56 = splat64(((-1i32) as i64) as u64);
		let t57 = splat64(((-1i32) as i64) as u64);
		x24 = i0fef4c6c6236848c(l, lid0, live, x0, x8, x9, t56, t57);
		let t58: R<2> = lo(x8);
		let t59 = x4 + t7;
		let t60 = words2(t59);
		stj_u32(live, t58, |j| (x1 as *mut u8).add(t60[j] as usize * 1));
		let t61: R<2> = lo(x9);
		let t62 = splat(4u32);
		let t63 = x4 + t62;
		let t64 = words2(t63);
		stj_u32(live, t61, |j| (x1 as *mut u8).add(t64[j] as usize * 1));
		let t65: R<2> = lo(x10);
		let t66 = splat(8u32);
		let t67 = x4 + t66;
		let t68 = words2(t67);
		stj_u32(live, t65, |j| (x1 as *mut u8).add(t68[j] as usize * 1));
		let t69 = iec52126f3e375dfb(l, lid0, live, x0, x8);
		let t70 = splat(12u32);
		let t71 = x4 + t70;
		let t72 = words2(t71);
		stj_u32(live, t69, |j| (x1 as *mut u8).add(t72[j] as usize * 1));
		let t73 = splat(16u32);
		let t74 = x4 + t73;
		let t75 = words2(t74);
		stj_u32(live, x16, |j| (x1 as *mut u8).add(t75[j] as usize * 1));
		let mut t76 = Z2;
		let t77 = live & x11;
		let t78 = live & !x11;
		{
			t76 = bsl_r(t77, t7, t76);
		}
		{
			let mut t79 = Z2;
			let t80 = t78 & x23;
			let t81 = t78 & !x23;
			{
				t79 = bsl_r(t80, t9, t79);
			}
			{
				t79 = bsl_r(t81, t8, t79);
			}
			t76 = bsl_r(t78, t79, t76);
		}
		let t82 = splat(20u32);
		let t83 = x4 + t82;
		let t84 = words2(t83);
		stj_u32(live, t76, |j| (x1 as *mut u8).add(t84[j] as usize * 1));
		let mut t85 = Z2;
		let t86 = live & x23;
		let t87 = live & !x23;
		{
			t85 = bsl_r(t86, t8, t85);
		}
		{
			t85 = bsl_r(t87, t7, t85);
		}
		let t88 = x17 + t85;
		let t89 = splat(24u32);
		let t90 = x4 + t89;
		let t91 = words2(t90);
		stj_u32(live, t88, |j| (x1 as *mut u8).add(t91[j] as usize * 1));
		let t92 = splat(28u32);
		let t93 = x4 + t92;
		let t94 = words2(t93);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t94[j] as usize * 1));
		let t95 = splat(32u32);
		let t96 = x4 + t95;
		let t97 = words2(t96);
		stj_u32(live, x24, |j| (x1 as *mut u8).add(t97[j] as usize * 1));
		let t98 = splat(36u32);
		let t99 = x4 + t98;
		let t100 = words2(t99);
		stj_u32(live, x2, |j| (x1 as *mut u8).add(t100[j] as usize * 1));
		let t101 = splat(40u32);
		let t102 = x4 + t101;
		let t103 = words2(t102);
		stj_u32(live, x3, |j| (x1 as *mut u8).add(t103[j] as usize * 1));
		let t104 = splat(44u32);
		let t105 = x4 + t104;
		let t106 = words2(t105);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t106[j] as usize * 1));
		x25 = t70;
		x26 = t7;
		x27 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x28 = splat64(0u64);
		let t107 = live & x23;
		if any(&t107) {
			let t108 = t62 * x25;
			let t109 = x4 + t108;
			let t110 = splat(7u32);
			let t111 = words2(t109);
			stj_u32(t107, t110, |j| (x1 as *mut u8).add(t111[j] as usize * 1));
			let t112: R<2> = lo(x10);
			let t113 = x25 + t8;
			let t114 = t62 * t113;
			let t115 = x4 + t114;
			let t116 = words2(t115);
			stj_u32(t107, t112, |j| (x1 as *mut u8).add(t116[j] as usize * 1));
			let t117 = x25 + t9;
			let t118 = t62 * t117;
			let t119 = x4 + t118;
			let t120 = words2(t119);
			stj_u32(t107, x24, |j| (x1 as *mut u8).add(t120[j] as usize * 1));
			let t121 = splat(3u32);
			let t122 = x25 + t121;
			let t123 = t62 * t122;
			let t124 = x4 + t123;
			let t125 = splat(511u32);
			let t126 = words2(t124);
			stj_u32(t107, t125, |j| (x1 as *mut u8).add(t126[j] as usize * 1));
			let t127 = x25 + t62;
			let t128 = t62 * t127;
			let t129 = x4 + t128;
			let t130 = words2(t129);
			stj_u32(t107, t1, |j| (x1 as *mut u8).add(t130[j] as usize * 1));
			let t131 = splat(5u32);
			let t132 = x25 + t131;
			let t133 = t62 * t132;
			let t134 = x4 + t133;
			let t135 = words2(t134);
			stj_u32(t107, t1, |j| (x1 as *mut u8).add(t135[j] as usize * 1));
			let t136 = splat(6u32);
			let t137 = x25 + t136;
			let t138 = t62 * t137;
			let t139 = x4 + t138;
			let t140 = words2(t139);
			stj_u32(t107, t7, |j| (x1 as *mut u8).add(t140[j] as usize * 1));
			x29 = t7;
			x30 = 0u32;
			let mut t141 = t107;
			loop {
				let t142 = splat(x30);
				let t143 = clt_r(t142, x24);
				t141 = t141 & t143;
				if !any(&t141) { break; }
				let t144 = splat64(((-1i32) as i64) as u64);
				let t145 = splat64(((-1i32) as i64) as u64);
				let t146 = splat64((x30 as i64) as u64);
				x31 = i6b9055e007f22be3(l, lid0, t141, x0, x8, x9, t144, t145, t146);
				let t147 = ceq_r(x31, t1);
				let t148 = t141 & t147;
				{
					res = bsl_r(t148, t66, res);
					live = live & !t148;
				}
				let t149 = t141 & live;
				if any(&t149) {
					let t150 = cat_w(lo(x31), Z2);
					x33 = idda650566f6ef327(l, lid0, t149, x0, x8, t150, &mut x32);
					x34 = t7;
					let t151 = x25 + t66;
					let t152 = splat(4u32.wrapping_mul(x30));
					x35 = t151 + t152;
					let t153 = t62 * x35;
					let t154 = x4 + t153;
					let t155 = words2(t154);
					stj_u32(t149, t7, |j| (x1 as *mut u8).add(t155[j] as usize * 1));
					let t156 = ceq_r(x33, t8);
					let t157 = t149 & t156;
					if any(&t157) {
						let t158: R<2>;
						let t159 = bits(&t157);
						if t159.count_ones() <= 2 {
							let t160 = words2(x4);
							let t161 = words2(x35);
							let t162 = words4(x32);
							let mut t163 = [0u32; 8];
							let mut t164 = t159;
							while t164 != 0 {
								let j = t164.trailing_zeros() as usize;
								t164 &= t164 - 1;
								let t165 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t160[j], t161[j], ((t162[8 + j] as u64) << 32 | t162[j] as u64) as i64);
								t163[j] = t165;
							}
							t158 = regs2(t163);
						} else {
							t158 = i54bcb1da4862f156(l, lid0, t157, x1, x4, x35, x32);
						}
						x36 = t158;
						let t166 = cne_r(x36, t1);
						let t167 = t157 & t166;
						if any(&t167) {
							x33 = bsl_r(t167, t121, x33);
							let t168 = x36 + t8;
							let t169 = t62 * t168;
							let t170 = x4 + t169;
							let t171 = ix_on(t167, t170);
							let t172 = ld_u32(x1 as *const u8, t171, 1);
							x34 = bsl_r(t167, t172, x34);
						}
						let t173 = t157 & !t166;
						{
							let t174: R<2>;
							let t175 = bits(&t173);
							if t175.count_ones() <= 2 {
								let mut t176 = [0u32; 8];
								let mut t177 = t175;
								while t177 != 0 {
									let j = t177.trailing_zeros() as usize;
									t177 &= t177 - 1;
									let t178 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 0u32, 254u32, x30);
									t176[j] = t178;
								}
								t174 = regs2(t176);
							} else {
								let t179 = i1810c14a5cd977f1(l, lid0, t173, 0u32, 254u32, x30);
								t174 = splat(t179);
							}
							x34 = bsl_r(t173, t174, x34);
						}
					}
					let t180 = t149 & !t156;
					if any(&t180) {
						let t181 = ceq_r(x33, t136);
						let t182 = t180 & t181;
						{
							res = bsl_r(t182, t136, res);
							live = live & !t182;
						}
						let t183 = t180 & !t181;
						if any(&t183) {
							let t184 = ceq_r(x33, t7);
							let t185 = t183 & t184;
							{
								res = bsl_r(t185, t66, res);
								live = live & !t185;
							}
						}
					}
					let t186 = t149 & live;
					if any(&t186) {
						let t187 = ceq_r(x33, t62);
						let t188 = ceq_r(x33, t131);
						let t189 = t187 | t188;
						let t190 = t186 & t189;
						{
							let t191 = splat(1u32.wrapping_shl(x30 as u32));
							let t192 = x29 | t191;
							x29 = bsl_r(t190, t192, x29);
						}
						let t193 = t62 * x35;
						let t194 = x4 + t193;
						let t195 = words2(t194);
						stj_u32(t186, x33, |j| (x1 as *mut u8).add(t195[j] as usize * 1));
						let t196 = x35 + t8;
						let t197 = t62 * t196;
						let t198 = x4 + t197;
						let t199 = words2(t198);
						stj_u32(t186, x34, |j| (x1 as *mut u8).add(t199[j] as usize * 1));
						let t200: R<2> = lo(x32);
						let t201 = x35 + t9;
						let t202 = t62 * t201;
						let t203 = x4 + t202;
						let t204 = words2(t203);
						stj_u32(t186, t200, |j| (x1 as *mut u8).add(t204[j] as usize * 1));
						let t205 = shr64(x32, 32u64 as u32);
						let t206: R<2> = lo(t205);
						let t207 = x35 + t121;
						let t208 = t62 * t207;
						let t209 = x4 + t208;
						let t210 = words2(t209);
						stj_u32(t186, t206, |j| (x1 as *mut u8).add(t210[j] as usize * 1));
					}
				}
				let t211 = t141 & live;
				let t212 = x30;
				x30 = x30.wrapping_add(1u32);
				t141 = t141 & live;
			}
			let t213 = t107 & live;
			if any(&t213) {
				let t214 = x25 + t110;
				let t215 = t62 * t214;
				let t216 = x4 + t215;
				let t217 = words2(t216);
				stj_u32(t213, x29, |j| (x1 as *mut u8).add(t217[j] as usize * 1));
				let t218 = t62 * x24;
				let t219 = t66 + t218;
				let t220 = x25 + t219;
				x25 = bsl_r(t213, t220, x25);
				x26 = bsl_r(t213, t8, x26);
				let t221 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x27 = bsl_r(t213, t221, x27);
			}
		}
		if any(&live) {
			x37 = 0u32;
			let mut t222 = live;
			loop {
				let t223 = splat(x37);
				let t224 = clt_r(t223, x17);
				t222 = t222 & t224;
				if !any(&t222) { break; }
				let mut t225 = Z2;
				x38 = t1;
				let t226 = cne_r(x15, t1);
				let t227: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x37 == 0u32 { u32::MAX } else { 0 }), t226[r])));
				let t228 = t222 & t227;
				{
					x38 = bsl_r(t228, x16, x38);
				}
				let t229 = t222 & !t227;
				if any(&t229) {
					let t230 = cne_r(x15, t1);
					let t231: R<2> = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if x37 > 0u32 { u32::MAX } else { 0 }), t230[r])));
					x39 = t231 | x23;
					x40 = 0u32;
					let mut t232 = t229;
					loop {
						let t233 = splat(x40);
						let t234 = clt_r(t233, x17);
						let t235 = ceq_r(x38, t1);
						let t236 = t234 & t235;
						let t237 = t236 & x39;
						t232 = t232 & t237;
						if !any(&t232) { break; }
						let t238 = shr64(x28, (x40 as u64) as u32);
						let t239 = lo(t238) & t8;
						let t240 = eq64(cat_w(t239, Z2), splat64(0u64));
						let t241 = t232 & t240;
						let mut t242: R<2> = t240;
						if any(&t241) {
							let t243 = splat(x40);
							let t244 = if325b24a298b10d1(l, lid0, t241, x0, x8, x9, t243);
							let t245 = idf1c20c0fc6a0553(l, lid0, t241, x0, x1, x4, x25, x8, x9, t244, x11, x23, x10);
							t242 = bsl_r(t241, t245, t242);
						}
						let t246 = t232 & t242;
						{
							let t247 = splat(x40);
							x38 = bsl_r(t246, t247, x38);
						}
						let t248 = t232 & live;
						let t249 = x40;
						x40 = x40.wrapping_add(1u32);
					}
					x41 = cne_r(x38, t1);
					x42 = 0u32;
					let mut t250 = t229;
					loop {
						let t251 = bits(&t250);
						if t251.count_ones() <= 2 {
							let mut t252 = t251;
							while t252 != 0 {
								let j = t252.trailing_zeros() as usize;
								t252 &= t252 - 1;
								let t253 = words2(x17);
								let mut x17_j: u32 = t253[j];
								let t254 = words4(x28);
								let mut x28_j: u64 = (t254[8 + j] as u64) << 32 | t254[j] as u64;
								let t255 = words2(x38);
								let mut x38_j: u32 = t255[j];
								let mut x42_j: u32 = x42;
								loop {
									let mut t256: bool = x42_j < x17_j;
									if t256 {
										t256 = x38_j == 4294967295u32;
									}
									if !t256 { break; }
									if (((((x28_j).wrapping_shr((((x42_j) as u64)) as u32)) & (1u64))) == (0u64)) {
										x38_j = x42_j;
									}
									let t257 = x42_j;
									x42_j = x42_j.wrapping_add(1u32);
								}
								let mut t258 = words2(x38);
								t258[j] = x38_j as u32;
								x38 = regs2(t258);
							}
							break;
						}
						let t259 = splat(x42);
						let t260 = clt_r(t259, x17);
						let t261 = ceq_r(x38, t1);
						let t262 = t260 & t261;
						t250 = t250 & t262;
						if !any(&t250) { break; }
						let t263 = shr64(x28, (x42 as u64) as u32);
						let t264 = lo(t263) & t8;
						let t265 = eq64(cat_w(t264, Z2), splat64(0u64));
						let t266 = t250 & t265;
						{
							let t267 = splat(x42);
							x38 = bsl_r(t266, t267, x38);
						}
						let t268 = t250 & live;
						let t269 = x42;
						x42 = x42.wrapping_add(1u32);
					}
					let t270 = cne_r(x38, t1);
					let t271 = splat(if x7 { u32::MAX } else { 0 });
					let t272 = t270 & t271;
					let t273 = !x41;
					let t274 = t272 & t273;
					let t275 = t229 & t274;
					if any(&t275) {
						let t276 = if325b24a298b10d1(l, lid0, t275, x0, x8, x9, x38);
						let t277 = splat(a2);
						x43 = i6fd4fd02b9903dc0(l, lid0, t275, t5, t277, t276, t62);
						let t278 = ne64(x43, x12);
						let t279 = ne64(x43, x13);
						let t280 = t278 & t279;
						let t281 = ne64(x43, x14);
						let t282 = t280 & t281;
						let t283 = t275 & t282;
						if any(&t283) {
							x38 = bsl_r(t283, t1, x38);
							x44 = 0u32;
							let mut t284 = t283;
							loop {
								let t285 = ceq_r(x38, t1);
								let t286: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x44 < 64u32 { u32::MAX } else { 0 }), t285[r])));
								t284 = t284 & t286;
								if !any(&t284) { break; }
								let t287 = splat(x44);
								let t288 = x6 + t287;
								let t289 = ix_on(t284, t288);
								x45 = ld_u8(x5 as *const u8, t289, 1);
								let t290 = clt_r(x45, x17);
								let mut t291 = Z4;
								let t292 = t284 & t290;
								let t293 = t284 & !t290;
								if any(&t292) {
									let t294 = if325b24a298b10d1(l, lid0, t292, x0, x8, x9, x45);
									let t295 = i6fd4fd02b9903dc0(l, lid0, t292, t5, t277, t294, t62);
									t291 = bsl_w(t292, t295, t291);
								}
								{
									t291 = bsl_w(t293, x12, t291);
								}
								x46 = t291;
								let t296 = clt_r(x45, x17);
								let t297: R<2> = lo(x45);
								let t298 = shrv64(x28, t297);
								let t299 = lo(t298) & t8;
								let t300 = eq64(cat_w(t299, Z2), splat64(0u64));
								let t301 = t296 & t300;
								let t302 = ne64(x46, x12);
								let t303 = t301 & t302;
								let t304 = ne64(x46, x13);
								let t305 = t303 & t304;
								let t306 = ne64(x46, x14);
								let t307 = t305 & t306;
								let t308 = t284 & t307;
								{
									x38 = bsl_r(t308, x45, x38);
								}
								let t309 = t284 & live;
								let t310 = x44;
								x44 = x44.wrapping_add(1u32);
							}
						}
					}
				}
				let t311: R<2> = lo(x38);
				let t312 = shlv64(splat64(1u64), t311);
				let t313 = x28 | t312;
				x28 = bsl_w(t222, t313, x28);
				x47 = if325b24a298b10d1(l, lid0, t222, x0, x8, x9, x38);
				x48 = i1402d12c24b15e5d(l, lid0, t222, x0, x47);
				x49 = ic73746ec1e691f71(l, lid0, t222, x0, x47);
				let t314 = splat(a2);
				x50 = i6fd4fd02b9903dc0(l, lid0, t222, t5, t314, x47, t62);
				let t315 = splat(5u32);
				x51 = i6fd4fd02b9903dc0(l, lid0, t222, t5, t314, x47, t315);
				x52 = i0fef4c6c6236848c(l, lid0, t222, x0, x8, x9, x48, x49);
				let t316 = eq64(x50, x14);
				let t317 = t222 & t316;
				if any(&t317) {
					x53 = x25;
					x54 = ic86ca52042c67d42(l, lid0, t317, x0, x1, x4, x25, x8, x9, x47, &mut x26, &mut x53);
					let t318 = cne_r(x54, t7);
					let t319 = t317 & t318;
					{
						res = bsl_r(t319, x54, res);
						live = live & !t319;
					}
					let t320: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t317[r], live[r]), t225[r])));
					if any(&t320) {
						x25 = bsl_r(t320, x53, x25);
						t225 = t225 | t320;
					}
				}
				let t321: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t222[r], live[r]), t225[r])));
				if any(&t321) {
					let t322 = cne_r(x15, t1);
					x55 = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x37 == 0u32 { u32::MAX } else { 0 }), t322[r])));
					let t323 = ceq_r(x15, t1);
					let t324 = eq64(x50, x12);
					let t325 = t323 | t324;
					let mut t326 = Z2;
					let t327 = t321 & t325;
					let t328 = t321 & !t325;
					{
						t326 = bsl_r(t327, t7, t326);
					}
					{
						let mut t329 = Z2;
						let t330 = t328 & x55;
						let t331 = t328 & !x55;
						{
							t329 = bsl_r(t330, t9, t329);
						}
						{
							let t332 = clt_r(x38, x16);
							let mut t333 = Z2;
							let t334 = t331 & t332;
							let t335 = t331 & !t332;
							{
								t333 = bsl_r(t334, t62, t333);
							}
							{
								let t336 = splat(3u32);
								t333 = bsl_r(t335, t336, t333);
							}
							t329 = bsl_r(t331, t333, t329);
						}
						t326 = bsl_r(t328, t329, t326);
					}
					x56 = t326;
					x57 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x58 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x59 = 0u32;
					let mut t337 = t321;
					loop {
						let t338 = splat(x59);
						let t339 = clt_r(t338, x52);
						t337 = t337 & t339;
						if !any(&t337) { break; }
						let t340 = splat64((x59 as i64) as u64);
						x60 = i6b9055e007f22be3(l, lid0, t337, x0, x8, x9, x48, x49, t340);
						let t341 = ceq_r(x60, t1);
						let t342 = t337 & t341;
						{
							res = bsl_r(t342, t66, res);
							live = live & !t342;
						}
						let t343 = t337 & live;
						if any(&t343) {
							let t344 = cat_w(lo(x60), Z2);
							x62 = idda650566f6ef327(l, lid0, t343, x0, x8, t344, &mut x61);
							let t345 = ceq_r(x62, t7);
							let t346 = t343 & t345;
							{
								res = bsl_r(t346, t66, res);
								live = live & !t346;
							}
							let t347 = t343 & live;
							if any(&t347) {
								let t348 = ceq_r(x62, t8);
								let t349 = t347 & t348;
								let mut t350: R<2> = t348;
								if any(&t349) {
									let t351: R<2>;
									let t352 = bits(&t349);
									if t352.count_ones() <= 2 {
										let t353 = words2(x4);
										let t354 = words2(x25);
										let t355 = words4(x61);
										let mut t356 = [0u32; 8];
										let mut t357 = t352;
										while t357 != 0 {
											let j = t357.trailing_zeros() as usize;
											t357 &= t357 - 1;
											let t358 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t353[j], t354[j], ((t355[8 + j] as u64) << 32 | t355[j] as u64) as i64);
											t356[j] = t358;
										}
										t351 = regs2(t356);
									} else {
										t351 = i54bcb1da4862f156(l, lid0, t349, x1, x4, x25, x61);
									}
									let t359 = ceq_r(t351, t1);
									t350 = bsl_r(t349, t359, t350);
								}
								let t360 = t347 & t350;
								{
									let t361 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
									x57 = bsl_r(t360, t361, x57);
								}
								let t362 = splat(6u32);
								let t363 = ceq_r(x62, t362);
								let t364 = t347 & t363;
								{
									let t365 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
									x58 = bsl_r(t364, t365, x58);
								}
							}
						}
						let t366 = t337 & live;
						let t367 = x59;
						x59 = x59.wrapping_add(1u32);
						t337 = t337 & live;
					}
					let t368: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t321[r], live[r]), t225[r])));
					if any(&t368) {
						let t369 = eq64(x50, x12);
						let mut t370 = Z2;
						let t371 = t368 & t369;
						let t372 = t368 & !t369;
						{
							t370 = bsl_r(t371, t1, t370);
						}
						if any(&t372) {
							let t373: R<2>;
							let t374 = bits(&t372);
							if t374.count_ones() <= 2 {
								let t375 = words4(x51);
								let t376 = words2(x52);
								let mut t377 = [0u32; 8];
								let mut t378 = t374;
								while t378 != 0 {
									let j = t378.trailing_zeros() as usize;
									t378 &= t378 - 1;
									let t379 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t375[8 + j] as u64) << 32 | t375[j] as u64) as i64, t376[j]);
									t377[j] = t379;
								}
								t373 = regs2(t377);
							} else {
								let t380 = splat64(x1 as usize as u64);
								t373 = iec951196566f6949(l, lid0, t372, t380, x51, x52);
							}
							t370 = bsl_r(t372, t373, t370);
						}
						x63 = t370;
						x66 = t7;
						let t381 = eq64(x50, x12);
						let t382 = t368 & t381;
						if any(&t382) {
							x67 = t1;
							x68 = 0u32;
							let mut t383 = t382;
							loop {
								let t384 = ceq_r(x67, t1);
								let t385: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x68 < 6u32 { u32::MAX } else { 0 }), t384[r])));
								t383 = t383 & t385;
								if !any(&t383) { break; }
								let t386: R<4>;
								let t387 = bits(&t383);
								if t387.count_ones() <= 2 {
									let mut t388 = [0u32; 16];
									let mut t389 = t387;
									while t389 != 0 {
										let j = t389.trailing_zeros() as usize;
										t389 &= t389 - 1;
										let t390 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x68));
										let t391: u64 = t390 as u64;
										t388[j] = t391 as u32;
										t388[8 + j] = (t391 >> 32) as u32;
									}
									t386 = regs4(t388);
								} else {
									let t392 = i2d811dd0d40d6ed8(l, lid0, t383, x1, 7u32.wrapping_add(x68));
									t386 = splat64(t392 as u64);
								}
								let t393 = ne64(t386, splat64(0i64 as u64));
								let t394 = t383 & t393;
								let mut t395: R<2> = t393;
								if any(&t394) {
									let t396: R<4>;
									let t397 = bits(&t394);
									if t397.count_ones() <= 2 {
										let mut t398 = [0u32; 16];
										let mut t399 = t397;
										while t399 != 0 {
											let j = t399.trailing_zeros() as usize;
											t399 &= t399 - 1;
											let t400 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x68));
											let t401: u64 = t400 as u64;
											t398[j] = t401 as u32;
											t398[8 + j] = (t401 >> 32) as u32;
										}
										t396 = regs4(t398);
									} else {
										let t402 = i2d811dd0d40d6ed8(l, lid0, t394, x1, 7u32.wrapping_add(x68));
										t396 = splat64(t402 as u64);
									}
									let t403 = eq64(t396, x51);
									t395 = bsl_r(t394, t403, t395);
								}
								let t404 = t383 & t395;
								{
									let t405 = splat(x68);
									x67 = bsl_r(t404, t405, x67);
								}
								let t406 = t383 & live;
								let t407 = x68;
								x68 = x68.wrapping_add(1u32);
							}
							let t408 = ceq_r(x67, t1);
							let t409 = t382 & t408;
							{
								let t410 = splat(7u32);
								res = bsl_r(t409, t410, res);
								live = live & !t409;
							}
							let t411: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t382[r], live[r]), t225[r])));
							if any(&t411) {
								let t412 = x57 | x58;
								let t413 = t411 & t412;
								{
									res = bsl_r(t413, t315, res);
									live = live & !t413;
								}
								let t414: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t411[r], live[r]), t225[r])));
								if any(&t414) {
									x64 = bsl_r(t414, t315, x64);
									x65 = bsl_r(t414, x67, x65);
								}
							}
						}
						let t415 = t368 & !t381;
						if any(&t415) {
							let t416 = eq64(x50, x13);
							let t417 = t415 & t416;
							if any(&t417) {
								let t418 = !x55;
								let t419 = t418 & x57;
								let t420 = t417 & t419;
								{
									res = bsl_r(t420, t62, res);
									live = live & !t420;
								}
								let t421: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t417[r], live[r]), t225[r])));
								if any(&t421) {
									let mut t422 = Z2;
									let t423 = t421 & x55;
									let t424 = t421 & !x55;
									{
										t422 = bsl_r(t423, t8, t422);
									}
									{
										t422 = bsl_r(t424, t62, t422);
									}
									x64 = bsl_r(t421, t422, x64);
									let t425 = ceq_r(x63, t1);
									let mut t426 = Z2;
									let t427 = t421 & t425;
									let t428 = t421 & !t425;
									{
										let t429 = splat(255u32);
										t426 = bsl_r(t427, t429, t426);
									}
									{
										t426 = bsl_r(t428, x63, t426);
									}
									x65 = bsl_r(t421, t426, x65);
									x66 = bsl_r(t421, t8, x66);
								}
							}
							let t430 = t415 & !t416;
							if any(&t430) {
								let t431 = !x11;
								let t432 = x58 & t431;
								let t433 = !x23;
								let t434 = t432 & t433;
								let t435 = x57 | t434;
								let t436 = t430 & !t435;
								let mut t437: R<2> = t435;
								if any(&t436) {
									let t438 = !x11;
									let t439 = t436 & t438;
									let mut t440: R<2> = t438;
									if any(&t439) {
										let t441 = eq64(x51, x10);
										let t442 = t439 & !t441;
										let mut t443: R<2> = t441;
										if any(&t442) {
											let t444 = i9aea369e64cc41cb(l, lid0, t442, x0, x51);
											t443 = bsl_r(t442, t444, t443);
										}
										t440 = bsl_r(t439, t443, t440);
									}
									t437 = bsl_r(t436, t440, t437);
								}
								x69 = t437;
								let t445 = x69 & x27;
								let t446 = x55 | t445;
								let mut t447 = Z2;
								let t448 = t430 & t446;
								let t449 = t430 & !t446;
								{
									t447 = bsl_r(t448, t8, t447);
								}
								{
									let mut t450 = Z2;
									let t451 = t449 & x69;
									let t452 = t449 & !x69;
									{
										t450 = bsl_r(t451, t9, t450);
									}
									{
										let t453 = splat(3u32);
										t450 = bsl_r(t452, t453, t450);
									}
									t447 = bsl_r(t449, t450, t447);
								}
								x64 = bsl_r(t430, t447, x64);
								let t454 = ceq_r(x63, t1);
								let mut t455 = Z2;
								let t456 = t430 & t454;
								let t457 = t430 & !t454;
								{
									let t458 = splat(255u32);
									t455 = bsl_r(t456, t458, t455);
								}
								{
									t455 = bsl_r(t457, x63, t455);
								}
								x65 = bsl_r(t430, t455, x65);
							}
						}
						let t459: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t368[r], live[r]), t225[r])));
						if any(&t459) {
							x70 = t1;
							x71 = splat(255u32);
							let t460 = ceq_r(x64, t8);
							let t461 = ceq_r(x64, t9);
							let t462 = t460 | t461;
							let t463 = t459 & t462;
							if any(&t463) {
								let t464 = ceq_r(x63, t1);
								let mut t465 = Z2;
								let t466 = t463 & t464;
								let t467 = t463 & !t464;
								{
									t465 = bsl_r(t466, t1, t465);
								}
								if any(&t467) {
									let t468: R<2>;
									let t469 = bits(&t467);
									if t469.count_ones() <= 2 {
										let t470 = words2(x63);
										let mut t471 = [0u32; 8];
										let mut t472 = t469;
										while t472 != 0 {
											let j = t472.trailing_zeros() as usize;
											t472 &= t472 - 1;
											let t473 = icf4397005e52595b(l, lid0, splat(u32::MAX), t470[j]);
											t471[j] = t473;
										}
										t468 = regs2(t471);
									} else {
										t468 = i85d1fdb37ae7eb81(l, lid0, t467, x63);
									}
									t465 = bsl_r(t467, t468, t465);
								}
								x72 = t465;
								x73 = t1;
								let t474 = cne_r(x72, t1);
								let t475 = t463 & t474;
								if any(&t475) {
									let t476 = cat_w(lo(x72), Z2);
									x74 = i6b9055e007f22be3(l, lid0, t475, x0, x8, x9, x48, x49, t476);
									let t477 = cne_r(x74, t1);
									let t478 = t475 & t477;
									let mut t479: R<2> = t477;
									if any(&t478) {
										let t480 = cat_w(lo(x74), Z2);
										let t481 = idda650566f6ef327(l, lid0, t478, x0, x8, t480, &mut x75);
										let t482 = ceq_r(t481, t8);
										t479 = bsl_r(t478, t482, t479);
									}
									let t483 = t475 & t479;
									if any(&t483) {
										let t484: R<2>;
										let t485 = bits(&t483);
										if t485.count_ones() <= 2 {
											let t486 = words2(x4);
											let t487 = words2(x25);
											let t488 = words4(x75);
											let mut t489 = [0u32; 8];
											let mut t490 = t485;
											while t490 != 0 {
												let j = t490.trailing_zeros() as usize;
												t490 &= t490 - 1;
												let t491 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t486[j], t487[j], ((t488[8 + j] as u64) << 32 | t488[j] as u64) as i64);
												t489[j] = t491;
											}
											t484 = regs2(t489);
										} else {
											t484 = i54bcb1da4862f156(l, lid0, t483, x1, x4, x25, x75);
										}
										x76 = t484;
										let t492 = cne_r(x76, t1);
										let t493 = t483 & t492;
										if any(&t493) {
											let t494 = x76 + t8;
											let t495 = t62 * t494;
											let t496 = x4 + t495;
											let t497 = ix_on(t493, t496);
											x77 = ld_u32(x1 as *const u8, t497, 1);
											let t498: R<2>;
											let t499 = bits(&t493);
											if t499.count_ones() <= 2 {
												let t500 = words2(x77);
												let mut t501 = [0u32; 8];
												let mut t502 = t499;
												while t502 != 0 {
													let j = t502.trailing_zeros() as usize;
													t502 &= t502 - 1;
													let t503 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t500[j]);
													t501[j] = t503;
												}
												t498 = regs2(t501);
											} else {
												t498 = i08a8dcbf66ebc119(l, lid0, t493, x77);
											}
											let t504 = splat(6u32);
											let t505 = clt_r(t498, t504);
											let t506 = t493 & t505;
											let mut t507: R<2> = t505;
											if any(&t506) {
												let t508: R<2>;
												let t509 = bits(&t506);
												if t509.count_ones() <= 2 {
													let t510 = words2(x77);
													let mut t511 = [0u32; 8];
													let mut t512 = t509;
													while t512 != 0 {
														let j = t512.trailing_zeros() as usize;
														t512 &= t512 - 1;
														let t513 = i0e1cf35503f2806a(l, lid0, splat(u32::MAX), t510[j]);
														t511[j] = t513;
													}
													t508 = regs2(t511);
												} else {
													t508 = i573ef13bf854d876(l, lid0, t506, x77);
												}
												let t514: R<2>;
												let t515 = bits(&t506);
												if t515.count_ones() <= 2 {
													let t516 = words2(x77);
													let mut t517 = [0u32; 8];
													let mut t518 = t515;
													while t518 != 0 {
														let j = t518.trailing_zeros() as usize;
														t518 &= t518 - 1;
														let t519 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t516[j]);
														t517[j] = t519;
													}
													t514 = regs2(t517);
												} else {
													t514 = i08a8dcbf66ebc119(l, lid0, t506, x77);
												}
												let t520: R<2>;
												let t521 = bits(&t506);
												if t521.count_ones() <= 2 {
													let t522 = words2(t514);
													let mut t523 = [0u32; 8];
													let mut t524 = t521;
													while t524 != 0 {
														let j = t524.trailing_zeros() as usize;
														t524 &= t524 - 1;
														let t525 = icf4397005e52595b(l, lid0, splat(u32::MAX), t522[j]);
														t523[j] = t525;
													}
													t520 = regs2(t523);
												} else {
													t520 = i85d1fdb37ae7eb81(l, lid0, t506, t514);
												}
												let t526 = ceq_r(t508, t520);
												t507 = bsl_r(t506, t526, t507);
											}
											let t527 = t493 & t507;
											{
												x73 = bsl_r(t527, x77, x73);
											}
										}
									}
								}
								let t528 = cne_r(x73, t1);
								let t529 = t463 & t528;
								{
									let t530: R<2>;
									let t531 = bits(&t529);
									if t531.count_ones() <= 2 {
										let t532 = words2(x73);
										let mut t533 = [0u32; 8];
										let mut t534 = t531;
										while t534 != 0 {
											let j = t534.trailing_zeros() as usize;
											t534 &= t534 - 1;
											let t535 = ia7539ad540ac8326(l, lid0, splat(u32::MAX), t532[j]);
											t533[j] = t535;
										}
										t530 = regs2(t533);
									} else {
										t530 = ia483ae27748a776f(l, lid0, t529, x73);
									}
									x71 = bsl_r(t529, t530, x71);
								}
								let t536 = t463 & !t528;
								{
									let t537 = splat(6u32);
									let t538 = ceq_r(x63, t537);
									let t539 = x11 & t538;
									let t540 = !t539;
									let t541 = t540 | x55;
									let t542 = t536 & t541;
									{
										x70 = bsl_r(t542, x26, x70);
										x71 = bsl_r(t542, x26, x71);
										let t543 = x26;
										x26 = x26 - t542;
									}
								}
							}
							let t544 = t62 * x25;
							let t545 = x4 + t544;
							let t546 = words2(t545);
							stj_u32(t459, x64, |j| (x1 as *mut u8).add(t546[j] as usize * 1));
							let t547: R<2> = lo(x51);
							let t548 = x25 + t8;
							let t549 = t62 * t548;
							let t550 = x4 + t549;
							let t551 = words2(t550);
							stj_u32(t459, t547, |j| (x1 as *mut u8).add(t551[j] as usize * 1));
							let t552 = x25 + t9;
							let t553 = t62 * t552;
							let t554 = x4 + t553;
							let t555 = words2(t554);
							stj_u32(t459, x52, |j| (x1 as *mut u8).add(t555[j] as usize * 1));
							let t556: R<2> = R(core::array::from_fn(|r| vshlq_u32(x56[r], vdupq_n_s32((8u32 & 31) as i32))));
							let t557 = x65 | t556;
							let t558: R<2> = R(core::array::from_fn(|r| vshlq_u32(x66[r], vdupq_n_s32((16u32 & 31) as i32))));
							let t559 = t557 | t558;
							let t560 = splat(3u32);
							let t561 = x25 + t560;
							let t562 = t62 * t561;
							let t563 = x4 + t562;
							let t564 = words2(t563);
							stj_u32(t459, t559, |j| (x1 as *mut u8).add(t564[j] as usize * 1));
							let t565: R<2> = lo(x48);
							let t566 = x25 + t62;
							let t567 = t62 * t566;
							let t568 = x4 + t567;
							let t569 = words2(t568);
							stj_u32(t459, t565, |j| (x1 as *mut u8).add(t569[j] as usize * 1));
							let t570: R<2> = lo(x49);
							let t571 = x25 + t315;
							let t572 = t62 * t571;
							let t573 = x4 + t572;
							let t574 = words2(t573);
							stj_u32(t459, t570, |j| (x1 as *mut u8).add(t574[j] as usize * 1));
							let t575 = splat(6u32);
							let t576 = x25 + t575;
							let t577 = t62 * t576;
							let t578 = x4 + t577;
							let t579 = words2(t578);
							stj_u32(t459, x70, |j| (x1 as *mut u8).add(t579[j] as usize * 1));
							x78 = t7;
							x79 = 0u32;
							let mut t580 = t459;
							loop {
								let t581 = splat(x79);
								let t582 = clt_r(t581, x52);
								t580 = t580 & t582;
								if !any(&t580) { break; }
								let t583 = splat64((x79 as i64) as u64);
								x80 = i6b9055e007f22be3(l, lid0, t580, x0, x8, x9, x48, x49, t583);
								let t584 = cat_w(lo(x80), Z2);
								x82 = idda650566f6ef327(l, lid0, t580, x0, x8, t584, &mut x81);
								x83 = t7;
								let t585 = x25 + t66;
								let t586 = splat(4u32.wrapping_mul(x79));
								x84 = t585 + t586;
								let t587 = t62 * x84;
								let t588 = x4 + t587;
								let t589 = words2(t588);
								stj_u32(t580, t7, |j| (x1 as *mut u8).add(t589[j] as usize * 1));
								let t590 = ceq_r(x82, t8);
								let t591 = t580 & t590;
								if any(&t591) {
									let t592: R<2>;
									let t593 = bits(&t591);
									if t593.count_ones() <= 2 {
										let t594 = words2(x4);
										let t595 = words2(x84);
										let t596 = words4(x81);
										let mut t597 = [0u32; 8];
										let mut t598 = t593;
										while t598 != 0 {
											let j = t598.trailing_zeros() as usize;
											t598 &= t598 - 1;
											let t599 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t594[j], t595[j], ((t596[8 + j] as u64) << 32 | t596[j] as u64) as i64);
											t597[j] = t599;
										}
										t592 = regs2(t597);
									} else {
										t592 = i54bcb1da4862f156(l, lid0, t591, x1, x4, x84, x81);
									}
									x85 = t592;
									let t600 = cne_r(x85, t1);
									let t601 = cge_r(x85, x25);
									let t602 = t600 & t601;
									let t603 = t591 & t602;
									if any(&t603) {
										x82 = bsl_r(t603, t560, x82);
										let t604 = x85 + t8;
										let t605 = t62 * t604;
										let t606 = x4 + t605;
										let t607 = ix_on(t603, t606);
										let t608 = ld_u32(x1 as *const u8, t607, 1);
										x83 = bsl_r(t603, t608, x83);
									}
									let t609 = t591 & !t602;
									if any(&t609) {
										let t610 = cne_r(x85, t1);
										let t611 = t609 & t610;
										if any(&t611) {
											x82 = bsl_r(t611, t9, x82);
											let t612 = x85 + t8;
											let t613 = t62 * t612;
											let t614 = x4 + t613;
											let t615 = ix_on(t611, t614);
											let t616 = ld_u32(x1 as *const u8, t615, 1);
											x83 = bsl_r(t611, t616, x83);
										}
										let t617 = t609 & !t610;
										{
											let t618 = cne_r(x63, t1);
											let t619 = x11 & t618;
											let t620 = splat(if x79 == 0u32 { u32::MAX } else { 0 });
											let t621 = t619 & t620;
											let t622 = t617 & t621;
											{
												let t623: R<2>;
												let t624 = bits(&t622);
												if t624.count_ones() <= 2 {
													let mut t625 = [0u32; 8];
													let mut t626 = t624;
													while t626 != 0 {
														let j = t626.trailing_zeros() as usize;
														t626 &= t626 - 1;
														let t627 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
														t625[j] = t627;
													}
													t623 = regs2(t625);
												} else {
													let t628 = i1810c14a5cd977f1(l, lid0, t622, 255u32, 255u32, 0u32);
													t623 = splat(t628);
												}
												x83 = bsl_r(t622, t623, x83);
											}
											let t629 = t617 & !t621;
											{
												let t630 = ceq_r(x63, t1);
												let mut t631 = Z2;
												let t632 = t629 & t630;
												let t633 = t629 & !t630;
												{
													let t634 = splat(254u32);
													t631 = bsl_r(t632, t634, t631);
												}
												{
													t631 = bsl_r(t633, x63, t631);
												}
												let t635: R<2>;
												let t636 = bits(&t629);
												if t636.count_ones() <= 2 {
													let t637 = words2(x71);
													let t638 = words2(t631);
													let mut t639 = [0u32; 8];
													let mut t640 = t636;
													while t640 != 0 {
														let j = t640.trailing_zeros() as usize;
														t640 &= t640 - 1;
														let t641 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), t637[j], t638[j], x79);
														t639[j] = t641;
													}
													t635 = regs2(t639);
												} else {
													t635 = ice59b9c68fba87dd(l, lid0, t629, x71, t631, x79);
												}
												x83 = bsl_r(t629, t635, x83);
											}
										}
									}
								}
								let t642 = ceq_r(x82, t9);
								let t643 = ceq_r(x82, t62);
								let t644 = t642 | t643;
								let t645 = ceq_r(x82, t315);
								let t646 = t644 | t645;
								let t647 = t580 & t646;
								{
									let t648 = splat(1u32.wrapping_shl(x79 as u32));
									let t649 = x78 | t648;
									x78 = bsl_r(t647, t649, x78);
								}
								let t650 = t62 * x84;
								let t651 = x4 + t650;
								let t652 = words2(t651);
								stj_u32(t580, x82, |j| (x1 as *mut u8).add(t652[j] as usize * 1));
								let t653 = x84 + t8;
								let t654 = t62 * t653;
								let t655 = x4 + t654;
								let t656 = words2(t655);
								stj_u32(t580, x83, |j| (x1 as *mut u8).add(t656[j] as usize * 1));
								let t657: R<2> = lo(x81);
								let t658 = x84 + t9;
								let t659 = t62 * t658;
								let t660 = x4 + t659;
								let t661 = words2(t660);
								stj_u32(t580, t657, |j| (x1 as *mut u8).add(t661[j] as usize * 1));
								let t662 = shr64(x81, 32u64 as u32);
								let t663: R<2> = lo(t662);
								let t664 = x84 + t560;
								let t665 = t62 * t664;
								let t666 = x4 + t665;
								let t667 = words2(t666);
								stj_u32(t580, t663, |j| (x1 as *mut u8).add(t667[j] as usize * 1));
								let t668 = t580 & live;
								let t669 = x79;
								x79 = x79.wrapping_add(1u32);
							}
							let t670 = splat(7u32);
							let t671 = x25 + t670;
							let t672 = t62 * t671;
							let t673 = x4 + t672;
							let t674 = words2(t673);
							stj_u32(t459, x78, |j| (x1 as *mut u8).add(t674[j] as usize * 1));
							let t675 = t62 * x52;
							let t676 = t66 + t675;
							let t677 = x25 + t676;
							x25 = bsl_r(t459, t677, x25);
							let t678 = ne64(x50, x12);
							let t679 = t459 & t678;
							{
								let t680 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								x27 = bsl_r(t679, t680, x27);
							}
						}
					}
				}
				let t681 = t222 & live;
				let t682 = x37;
				x37 = x37.wrapping_add(1u32);
				t222 = t222 & live;
			}
			if any(&live) {
				let t683 = live & x23;
				if any(&t683) {
					let t684 = t62 * x25;
					let t685 = x4 + t684;
					let t686 = words2(t685);
					stj_u32(t683, t66, |j| (x1 as *mut u8).add(t686[j] as usize * 1));
					let t687: R<2> = lo(x10);
					let t688 = x25 + t8;
					let t689 = t62 * t688;
					let t690 = x4 + t689;
					let t691 = words2(t690);
					stj_u32(t683, t687, |j| (x1 as *mut u8).add(t691[j] as usize * 1));
					let t692 = x25 + t9;
					let t693 = t62 * t692;
					let t694 = x4 + t693;
					let t695 = words2(t694);
					stj_u32(t683, t7, |j| (x1 as *mut u8).add(t695[j] as usize * 1));
					let t696 = splat(3u32);
					let t697 = x25 + t696;
					let t698 = t62 * t697;
					let t699 = x4 + t698;
					let t700 = splat(255u32);
					let t701 = words2(t699);
					stj_u32(t683, t700, |j| (x1 as *mut u8).add(t701[j] as usize * 1));
					let t702 = x25 + t62;
					let t703 = t62 * t702;
					let t704 = x4 + t703;
					let t705 = words2(t704);
					stj_u32(t683, t1, |j| (x1 as *mut u8).add(t705[j] as usize * 1));
					let t706 = splat(5u32);
					let t707 = x25 + t706;
					let t708 = t62 * t707;
					let t709 = x4 + t708;
					let t710 = words2(t709);
					stj_u32(t683, t1, |j| (x1 as *mut u8).add(t710[j] as usize * 1));
					let t711 = splat(6u32);
					let t712 = x25 + t711;
					let t713 = t62 * t712;
					let t714 = x4 + t713;
					let t715 = words2(t714);
					stj_u32(t683, t1, |j| (x1 as *mut u8).add(t715[j] as usize * 1));
					let t716 = splat(7u32);
					let t717 = x25 + t716;
					let t718 = t62 * t717;
					let t719 = x4 + t718;
					let t720 = words2(t719);
					stj_u32(t683, t7, |j| (x1 as *mut u8).add(t720[j] as usize * 1));
					let t721 = x4 + t92;
					let t722 = words2(t721);
					stj_u32(t683, x26, |j| (x1 as *mut u8).add(t722[j] as usize * 1));
					res = bsl_r(t683, t7, res);
					live = live & !t683;
				}
				if any(&live) {
					let t723 = t62 * x25;
					let t724 = x4 + t723;
					let t725 = splat(6u32);
					let t726 = words2(t724);
					stj_u32(live, t725, |j| (x1 as *mut u8).add(t726[j] as usize * 1));
					let t727: R<2> = lo(x10);
					let t728 = x25 + t8;
					let t729 = t62 * t728;
					let t730 = x4 + t729;
					let t731 = words2(t730);
					stj_u32(live, t727, |j| (x1 as *mut u8).add(t731[j] as usize * 1));
					let t732 = x25 + t9;
					let t733 = t62 * t732;
					let t734 = x4 + t733;
					let t735 = words2(t734);
					stj_u32(live, x24, |j| (x1 as *mut u8).add(t735[j] as usize * 1));
					let t736 = splat(3u32);
					let t737 = x25 + t736;
					let t738 = t62 * t737;
					let t739 = x4 + t738;
					let t740 = splat(255u32);
					let t741 = words2(t739);
					stj_u32(live, t740, |j| (x1 as *mut u8).add(t741[j] as usize * 1));
					let t742 = x25 + t62;
					let t743 = t62 * t742;
					let t744 = x4 + t743;
					let t745 = words2(t744);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t745[j] as usize * 1));
					let t746 = splat(5u32);
					let t747 = x25 + t746;
					let t748 = t62 * t747;
					let t749 = x4 + t748;
					let t750 = words2(t749);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t750[j] as usize * 1));
					let t751 = x25 + t725;
					let t752 = t62 * t751;
					let t753 = x4 + t752;
					let t754 = words2(t753);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t754[j] as usize * 1));
					x86 = bsl_r(live, t7, x86);
					x87 = 0u32;
					let mut t755 = live;
					loop {
						let t756 = splat(x87);
						let t757 = clt_r(t756, x24);
						t755 = t755 & t757;
						if !any(&t755) { break; }
						let t758 = splat64(((-1i32) as i64) as u64);
						let t759 = splat64(((-1i32) as i64) as u64);
						let t760 = splat64((x87 as i64) as u64);
						x88 = i6b9055e007f22be3(l, lid0, t755, x0, x8, x9, t758, t759, t760);
						let t761 = ceq_r(x88, t1);
						let t762 = t755 & t761;
						{
							res = bsl_r(t762, t66, res);
							live = live & !t762;
						}
						let t763 = t755 & live;
						if any(&t763) {
							let t764 = cat_w(lo(x88), Z2);
							x90 = idda650566f6ef327(l, lid0, t763, x0, x8, t764, &mut x89);
							x91 = t7;
							let t765 = x25 + t66;
							let t766 = splat(4u32.wrapping_mul(x87));
							x92 = t765 + t766;
							let t767 = ceq_r(x90, t8);
							let t768 = t763 & t767;
							if any(&t768) {
								let t769: R<2>;
								let t770 = bits(&t768);
								if t770.count_ones() <= 2 {
									let t771 = words2(x4);
									let t772 = words2(x25);
									let t773 = words4(x89);
									let mut t774 = [0u32; 8];
									let mut t775 = t770;
									while t775 != 0 {
										let j = t775.trailing_zeros() as usize;
										t775 &= t775 - 1;
										let t776 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t771[j], t772[j], ((t773[8 + j] as u64) << 32 | t773[j] as u64) as i64);
										t774[j] = t776;
									}
									t769 = regs2(t774);
								} else {
									t769 = i54bcb1da4862f156(l, lid0, t768, x1, x4, x25, x89);
								}
								x93 = t769;
								let t777 = ceq_r(x93, t1);
								let t778 = t768 & t777;
								{
									res = bsl_r(t778, t725, res);
									live = live & !t778;
								}
								let t779 = t768 & live;
								if any(&t779) {
									x90 = bsl_r(t779, t9, x90);
									let t780 = x93 + t8;
									let t781 = t62 * t780;
									let t782 = x4 + t781;
									let t783 = ix_on(t779, t782);
									let t784 = ld_u32(x1 as *const u8, t783, 1);
									x91 = bsl_r(t779, t784, x91);
								}
							}
							let t785 = t763 & !t767;
							if any(&t785) {
								let t786 = ceq_r(x90, t725);
								let t787 = t785 & t786;
								{
									res = bsl_r(t787, t725, res);
									live = live & !t787;
								}
								let t788 = t785 & !t786;
								if any(&t788) {
									let t789 = ceq_r(x90, t7);
									let t790 = t788 & t789;
									{
										res = bsl_r(t790, t66, res);
										live = live & !t790;
									}
								}
							}
							let t791 = t763 & live;
							if any(&t791) {
								let t792 = splat(1u32.wrapping_shl(x87 as u32));
								let t793 = x86 | t792;
								x86 = bsl_r(t791, t793, x86);
								let t794 = t62 * x92;
								let t795 = x4 + t794;
								let t796 = words2(t795);
								stj_u32(t791, x90, |j| (x1 as *mut u8).add(t796[j] as usize * 1));
								let t797 = x92 + t8;
								let t798 = t62 * t797;
								let t799 = x4 + t798;
								let t800 = words2(t799);
								stj_u32(t791, x91, |j| (x1 as *mut u8).add(t800[j] as usize * 1));
								let t801: R<2> = lo(x89);
								let t802 = x92 + t9;
								let t803 = t62 * t802;
								let t804 = x4 + t803;
								let t805 = words2(t804);
								stj_u32(t791, t801, |j| (x1 as *mut u8).add(t805[j] as usize * 1));
								let t806 = shr64(x89, 32u64 as u32);
								let t807: R<2> = lo(t806);
								let t808 = x92 + t736;
								let t809 = t62 * t808;
								let t810 = x4 + t809;
								let t811 = words2(t810);
								stj_u32(t791, t807, |j| (x1 as *mut u8).add(t811[j] as usize * 1));
							}
						}
						let t812 = t755 & live;
						let t813 = x87;
						x87 = x87.wrapping_add(1u32);
						t755 = t755 & live;
					}
					if any(&live) {
						let t814 = splat(7u32);
						let t815 = x25 + t814;
						let t816 = t62 * t815;
						let t817 = x4 + t816;
						let t818 = words2(t817);
						stj_u32(live, x86, |j| (x1 as *mut u8).add(t818[j] as usize * 1));
						let t819 = x4 + t92;
						let t820 = words2(t819);
						stj_u32(live, x26, |j| (x1 as *mut u8).add(t820[j] as usize * 1));
						res = bsl_r(live, t7, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `st_rel`.
pub(super) unsafe fn id903ea0259d66032(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	res = lda_u32(t3, live);
	return res;
}

/// `plan_lines_fold_inner`.
pub(super) unsafe fn id91aa3e1c7790862(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i3582eea3a10c77e6(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		if (((arg2.wrapping_add(72usize) as *const u64).read_unaligned()) != (0u64)) {
			let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i25a9945f2025dea0(l, lid0, live, t11, x10.wrapping_mul(1704u32).wrapping_add(336u32), 1704u32);
			return;
		}
		let t12 = ib749dab2528b49a1(l, lid0, live, arg0, arg2);
		let t13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i993fecd7be4a3d32(l, lid0, live, t12.as_ptr(), t13, t14, t15, x10);
	}
}

/// `cd_n`.
#[inline]
pub(super) unsafe fn id97af64fc56f8a79(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(320usize) as *const u32).read_unaligned();
	return res;
}

/// `consolidate_passes_items_inner`.
pub(super) unsafe fn id97b3361030aa52c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = ief1e61236c7f4f8c(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ief1e61236c7f4f8c(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t31[j]);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t34 = bits(&live);
			let mut t35 = t34;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `po_cheaper`.
#[inline]
pub(super) unsafe fn id97e938e9bdbf24a(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<4>, x2: R<2>, x3: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = clt_r(x0, x2);
	let t1 = ceq_r(x0, x2);
	let t2 = lt64(x1, x3);
	let t3 = t1 & t2;
	res = t0 | t3;
	return res;
}

/// `clif_rows_get`.
pub(super) unsafe fn id99151583d553e8f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 5];
	let mut x9 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = Z2;
	x4 = t0;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = splat(8u32);
	let t2 = x4 + t1;
	let t3: R<2> = lo(t2);
	let t4 = x0 + cat_w(t3, Z2);
	x7 = lda_u32(t4, live);
	x8 = i20806e5a1a1214f9(l, lid0, live, x0, x4, x6);
	let t5: R<4>;
	let t6 = bits(&live);
	let t7 = words4(x0);
	let t8 = words2(x8);
	let t9 = words2(x7);
	let t10 = words2(x5);
	let mut t11 = [0u32; 16];
	let mut t12 = t6;
	while t12 != 0 {
		let j = t12.trailing_zeros() as usize;
		t12 &= t12 - 1;
		let t13 = ic8eea3aa1b823a87(l, lid0, ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], t9[j], t10[j]);
		t11[j] = vgetq_lane_u32::<0>(t13[0]);
		t11[8 + j] = vgetq_lane_u32::<0>(t13[2]);
	}
	t5 = regs4(t11);
	x9 = t5;
	res = x9;
	return res;
}

/// `wv_present`.
pub(super) unsafe fn id998220b1ab1eee5(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>, x4: R<2>, x5: R<2>, x6: R<2>, x7: R<2>) -> R<2> {
	let mut x11: [R<4>; 16] = [Z4; 16];
	let mut x12: u32 = 0;
	let [mut x8, mut x10, mut x13, mut x14] = [Z2; 4];
	let mut x9 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iac98e9ce7091c25a(l, lid0, live, x1, x3, 1u32);
	let t1 = splat(1u32);
	x8 = t0 - t1;
	x9 = ia67d20369d5c0b98(l, lid0, live, x0, x1, x3, x5, x6, x8);
	let t2 = if99e63e9e76a5f25(l, lid0, live, x2b, x2i);
	let t3 = live & t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5 = iota(x2i);
		let t6 = ix_on(t3, t5);
		let t7 = ld_u32(x2b.wrapping_add(48u64 as usize) as *const u8, t6, 120);
		let t8: R<2> = lo(t7);
		let t9 = lt64s(cat_w(t8, Z2), x9);
		t4 = bsl_r(t3, t9, t4);
	}
	let t10 = live & t4;
	{
		let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t10, t11, res);
		live = live & !t10;
	}
	if any(&live) {
		let t12: R<2>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let mut t14 = [0u32; 8];
			let mut t15 = t13;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ib6294ed1fdc3a1aa(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)));
				t14[j] = if t16 { u32::MAX } else { 0 };
			}
			t12 = regs2(t14);
		} else {
			t12 = if99e63e9e76a5f25(l, lid0, live, x2b, x2i);
		}
		let t17 = live & t12;
		let mut t18: R<2> = t12;
		if any(&t17) {
			let t19 = iota(x2i);
			let t20 = ix_on(t17, t19);
			let t21 = ld_u32(x2b.wrapping_add(48u64 as usize) as *const u8, t20, 120);
			let t22: R<2> = lo(t21);
			let t23 = eq64(x9, cat_w(t22, Z2));
			t18 = bsl_r(t17, t23, t18);
		}
		x10 = t18;
		x12 = 0u32;
		let mut t24 = live;
		loop {
			let t25 = splat(x12);
			let t26 = clt_r(t25, x8);
			t24 = t24 & t26;
			if !any(&t24) { break; }
			let t27 = splat(x12);
			let t28 = ia67d20369d5c0b98(l, lid0, t24, x0, x1, x3, x5, x6, t27);
			let t29 = x12 as usize;
			x11[t29] = bsl_w(t24, t28, x11[t29]);
			let t30 = t24 & live;
			let t31 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		x13 = i2b1a20cf33bd7f27(l, lid0, live, x0, x1, x2b, x2i, x4, &mut x11, x8);
		let t32 = Z2;
		let t33 = ceq_r(x13, t32);
		let t34 = live & t33;
		{
			let t35 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t34, t35, res);
			live = live & !t34;
		}
		if any(&live) {
			let t36 = splat(2147483648u32);
			let t37 = x13 & t36;
			let t38 = cne_r(t37, t32);
			let t39 = live & t38;
			{
				let t40 = !x10;
				res = bsl_r(t39, t40, res);
				live = live & !t39;
			}
			if any(&live) {
				let t41 = splat(268435455u32);
				let t42 = x13 & t41;
				x14 = t42 - t1;
				let t43 = live & x7;
				let mut t44: R<2> = x7;
				if any(&t43) {
					let t45: R<2>;
					let t46 = bits(&t43);
					if t46.count_ones() <= 2 {
						let t47 = words2(x4);
						let mut t48 = [0u32; 8];
						let mut t49 = t46;
						while t49 != 0 {
							let j = t49.trailing_zeros() as usize;
							t49 &= t49 - 1;
							let t50 = i96e579cacd6ed857(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t47[j]);
							t48[j] = t50;
						}
						t45 = regs2(t48);
					} else {
						t45 = ib02e2bdb232ec22f(l, lid0, t43, x2b, x2i, x4);
					}
					let t51 = cge_r(x14, t45);
					t44 = bsl_r(t43, t51, t44);
				}
				let t52 = live & t44;
				let mut t53: R<2> = t44;
				if any(&t52) {
					let t54: R<2>;
					let t55 = bits(&t52);
					if t55.count_ones() <= 2 {
						let t56 = words2(x4);
						let mut t57 = [0u32; 8];
						let mut t58 = t55;
						while t58 != 0 {
							let j = t58.trailing_zeros() as usize;
							t58 &= t58 - 1;
							let t59 = i88757a78aa575d89(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t56[j]);
							t57[j] = t59;
						}
						t54 = regs2(t57);
					} else {
						t54 = i1d90177fe1bf76b0(l, lid0, t52, x2b, x2i, x4);
					}
					let t60 = clt_r(x14, t54);
					t53 = bsl_r(t52, t60, t53);
				}
				let t61 = live & t53;
				let mut t62: R<2> = t53;
				if any(&t61) {
					let t63: R<2>;
					let t64 = bits(&t61);
					if t64.count_ones() <= 2 {
						let mut t65 = [0u32; 8];
						let mut t66 = t64;
						while t66 != 0 {
							let j = t66.trailing_zeros() as usize;
							t66 &= t66 - 1;
							let t67 = i7a0335b93e6afd38(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)));
							t65[j] = if t67 { u32::MAX } else { 0 };
						}
						t63 = regs2(t65);
					} else {
						t63 = if16236dec3605959(l, lid0, t61, x2b, x2i);
					}
					let t68 = t61 & !t63;
					let mut t69: R<2> = t63;
					if any(&t68) {
						let t70: R<4>;
						let t71 = bits(&t68);
						if t71.count_ones() <= 2 {
							let t72 = words4(x0);
							let t73 = words2(x4);
							let mut t74 = [0u32; 16];
							let mut t75 = t71;
							while t75 != 0 {
								let j = t75.trailing_zeros() as usize;
								t75 &= t75 - 1;
								let t76 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), ((t72[8 + j] as u64) << 32 | t72[j] as u64) as usize as *const u8, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t73[j]);
								let t77: u64 = t76 as usize as u64;
								t74[j] = t77 as u32;
								t74[8 + j] = (t77 >> 32) as u32;
							}
							t70 = regs4(t74);
						} else {
							t70 = ifdd55757cc152651(l, lid0, t68, x0, x2b, x2i, x4);
						}
						let t78: R<2>;
						let t79 = bits(&t68);
						if t79.count_ones() <= 2 {
							let t80 = words4(t70);
							let t81 = words2(x14);
							let mut t82 = [0u32; 8];
							let mut t83 = t79;
							while t83 != 0 {
								let j = t83.trailing_zeros() as usize;
								t83 &= t83 - 1;
								let t84 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t80[8 + j] as u64) << 32 | t80[j] as u64) as usize as *const u8, t81[j]);
								t82[j] = t84 as u32;
							}
							t78 = regs2(t82);
						} else {
							t78 = i3a9a1e2bf6fa96be(l, lid0, t68, t70, x14);
						}
						let t85 = splat(0i32 as u32);
						let t86: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t78[r]), vreinterpretq_s32_u32(t85[r]))));
						t69 = bsl_r(t68, t86, t69);
					}
					t62 = bsl_r(t61, t69, t62);
				}
				res = bsl_r(live, t62, res);
				live = live & !live;
			}
		}
	}
	res
}

