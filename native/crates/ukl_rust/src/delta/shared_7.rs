//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_xoutputs`.
pub(super) unsafe fn i2ca55e024757d8a1(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<2>, x3: R<4>, x4: R<2>) -> R<2> {
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 88);
	x5 = i57573a10148c7564(l, lid0, live, t2, x2);
	let t3 = splat(1u32);
	let t4 = ceq_r(x5, t3);
	let t5 = splat(2u32);
	let t6 = ceq_r(x5, t5);
	let t7 = t4 | t6;
	let t8 = live & t7;
	if any(&t8) {
		let t9 = i428055e0cc7c85a8(l, lid0, t8, x0b, x0i, x2, 0i32 != 0, x3, x4);
		res = bsl_r(t8, t9, res);
		live = live & !t8;
	}
	if any(&live) {
		let t10 = splat(7u32);
		let t11 = ceq_r(x5, t10);
		let t12 = live & t11;
		if any(&t12) {
			let t13 = ibf575e88b5737da3(l, lid0, t12, x0b, x0i, x1, x2);
			let mut t14 = Z2;
			let t15 = t12 & t13;
			let t16 = t12 & !t13;
			{
				t14 = bsl_r(t15, t3, t14);
			}
			{
				let t17 = Z2;
				t14 = bsl_r(t16, t17, t14);
			}
			x6 = bsl_r(t12, t14, x6);
		}
		let t18 = live & !t11;
		if any(&t18) {
			let t19 = splat(4u32);
			let t20 = ceq_r(x5, t19);
			let t21 = t18 & t20;
			let mut t22: R<2> = t20;
			if any(&t21) {
				let t23 = ix_on(t21, t0);
				let t24 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t23, 88);
				let t25: R<2>;
				let t26 = bits(&t21);
				if t26.count_ones() <= 2 {
					let t27 = words4(t24);
					let t28 = words2(x2);
					let mut t29 = [0u32; 8];
					let mut t30 = t26;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						let t31 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t27[8 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8, t28[j]);
						t29[j] = t31;
					}
					t25 = regs2(t29);
				} else {
					t25 = i781c451ddbdf025e(l, lid0, t21, t24, x2);
				}
				let t32 = ceq_r(t25, t19);
				t22 = bsl_r(t21, t32, t22);
			}
			let t33 = t18 & t22;
			if any(&t33) {
				let t34 = i58faf969c37f237b(l, lid0, t33, x0b, x0i, x2, 0u32);
				let t35 = !t34;
				let t36 = t33 & t35;
				let mut t37: R<2> = t35;
				if any(&t36) {
					let t38 = i58faf969c37f237b(l, lid0, t36, x0b, x0i, x2, 1u32);
					let t39 = !t38;
					t37 = bsl_r(t36, t39, t37);
				}
				let mut t40 = Z2;
				let t41 = t33 & t37;
				let t42 = t33 & !t37;
				{
					t40 = bsl_r(t41, t3, t40);
				}
				{
					let t43 = Z2;
					t40 = bsl_r(t42, t43, t40);
				}
				x6 = bsl_r(t33, t40, x6);
			}
			let t44 = t18 & !t22;
			if any(&t44) {
				let t45 = splat(3u32);
				let t46 = ceq_r(x5, t45);
				let t47 = ceq_r(x5, t19);
				let t48 = t46 | t47;
				let t49 = t44 & t48;
				if any(&t49) {
					let t50 = splat64(0u64);
					let t51 = Z2;
					let t52 = i428055e0cc7c85a8(l, lid0, t49, x0b, x0i, x2, 1i32 != 0, t50, t51);
					let t53 = cgt_r(t52, t51);
					let t54 = ix_on(t49, t0);
					let t55 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t54, 88);
					let t56: R<2>;
					let t57 = bits(&t49);
					if t57.count_ones() <= 2 {
						let t58 = words4(t55);
						let t59 = words2(x2);
						let mut t60 = [0u32; 8];
						let mut t61 = t57;
						while t61 != 0 {
							let j = t61.trailing_zeros() as usize;
							t61 &= t61 - 1;
							let t62 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, t59[j]);
							t60[j] = if t62 { u32::MAX } else { 0 };
						}
						t56 = regs2(t60);
					} else {
						t56 = i263e13c2604cb973(l, lid0, t49, t55, x2);
					}
					let t63: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t53[r])));
					let t64: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t56[r])));
					let t65 = cne_r(t63, t64);
					let mut t66 = Z2;
					let t67 = t49 & t65;
					let t68 = t49 & !t65;
					{
						t66 = bsl_r(t67, t3, t66);
					}
					{
						t66 = bsl_r(t68, t51, t66);
					}
					x6 = bsl_r(t49, t66, x6);
				}
				let t69 = t44 & !t48;
				if any(&t69) {
					let t70 = ix_on(t69, t0);
					let t71 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t70, 88);
					let t72: R<2>;
					let t73 = bits(&t69);
					if t73.count_ones() <= 2 {
						let t74 = words4(t71);
						let t75 = words2(x2);
						let mut t76 = [0u32; 8];
						let mut t77 = t73;
						while t77 != 0 {
							let j = t77.trailing_zeros() as usize;
							t77 &= t77 - 1;
							let t78 = ifb066e14d7cc12e7(l, lid0, splat(u32::MAX), ((t74[8 + j] as u64) << 32 | t74[j] as u64) as usize as *const u8, t75[j]);
							t76[j] = t78;
						}
						t72 = regs2(t76);
					} else {
						t72 = i64766a7a4af7cd88(l, lid0, t69, t71, x2);
					}
					let t79: R<2>;
					let t80 = bits(&t69);
					if t80.count_ones() <= 2 {
						let t81 = words2(x2);
						let mut t82 = [0u32; 8];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = i810d499c41928af9(l, lid0, splat(u32::MAX), t81[j], 0u32);
							t82[j] = t84;
						}
						t79 = regs2(t82);
					} else {
						let t85 = Z2;
						t79 = ia1359a0fdae0f49b(l, lid0, t69, x2, t85);
					}
					let t86 = i7a3a246c60304c3c(l, lid0, t69, x0b, x0i, t79);
					let t87: R<2>;
					let t88 = bits(&t69);
					if t88.count_ones() <= 2 {
						let t89 = words2(x2);
						let mut t90 = [0u32; 8];
						let mut t91 = t88;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							let t92 = i810d499c41928af9(l, lid0, splat(u32::MAX), t89[j], 1u32);
							t90[j] = t92;
						}
						t87 = regs2(t90);
					} else {
						t87 = ia1359a0fdae0f49b(l, lid0, t69, x2, t3);
					}
					let t93 = i7a3a246c60304c3c(l, lid0, t69, x0b, x0i, t87);
					let t94: R<2>;
					let t95 = bits(&t69);
					if t95.count_ones() <= 2 {
						let t96 = words2(t72);
						let t97 = words4(t86);
						let t98 = words4(t93);
						let mut t99 = [0u32; 8];
						let mut t100 = t95;
						while t100 != 0 {
							let j = t100.trailing_zeros() as usize;
							t100 &= t100 - 1;
							let t101 = i0cb4574049686a9f(l, lid0, splat(u32::MAX), t96[j], ((t97[8 + j] as u64) << 32 | t97[j] as u64) as i64, ((t98[8 + j] as u64) << 32 | t98[j] as u64) as i64);
							t99[j] = if t101 { u32::MAX } else { 0 };
						}
						t94 = regs2(t99);
					} else {
						t94 = i3c463b17d7d43b4e(l, lid0, t69, t72, t86, t93);
					}
					let mut t102 = Z2;
					let t103 = t69 & t94;
					let t104 = t69 & !t94;
					{
						t102 = bsl_r(t103, t3, t102);
					}
					{
						let t105 = Z2;
						t102 = bsl_r(t104, t105, t102);
					}
					x6 = bsl_r(t69, t102, x6);
				}
			}
		}
		let t106 = ceq_r(x6, t3);
		let t107 = ne64(x3, splat64(0u64));
		let t108 = t106 & t107;
		let t109 = live & t108;
		if any(&t109) {
			let t110 = ix_on(t109, t0);
			let t111 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t110, 88);
			let t112 = ix_on(t109, t0);
			let t113 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t112, 88);
			let t114 = bits(&t109);
			if t114.count_ones() <= 2 {
				let t115 = words4(t111);
				let t116 = words2(t113);
				let t117 = words4(x3);
				let t118 = words2(x4);
				let mut t119 = t114;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					i801f0b8e448c8dac(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], ((t117[8 + j] as u64) << 32 | t117[j] as u64) as usize as *const u8, t118[j], 1i32, 4294967295u32, 0u32);
				}
			} else {
				let t120 = splat(1i32 as u32);
				let t121 = splat(4294967295u32);
				let t122 = Z2;
				i3256699002eb6545(l, lid0, t109, t111, t113, x3, x4, t120, t121, t122);
			}
		}
		res = bsl_r(live, x6, res);
		live = live & !live;
	}
	res
}

/// `i128_top`.
pub(super) unsafe fn i2cd832293d347ab1(l: &Launch, lid0: u32, k: R<2>) -> [u8; 16] {
	let mut x0_0: u64 = 0;
	let mut x0_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x0_0 = !0u64;
	x0_8 = 9223372036854775807i64;
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut u64).write_unaligned(x0_0);
	(t0.as_mut_ptr().add(8) as *mut i64).write_unaligned(x0_8);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `wv_key_lowest`.
pub(super) unsafe fn i2d21c6ae53e6d2ad(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<2> {
	let mut x15 = [[0u8; 200]; 8];
	let mut x11: u32 = 0;
	let mut x19: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x12, mut x13, mut x16, mut x17, mut x18, mut x20, mut x21] = [Z2; 10];
	let [mut x9, mut x10, mut x14] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x5, t0);
	let t2 = live & t1;
	{
		res = bsl_r(t2, t0, res);
		live = live & !t2;
	}
	if any(&live) {
		let t3 = Z2;
		x6 = t3;
		x7 = t3;
		x8 = t3;
		let t4 = splat64(0i64 as u64);
		x9 = t4;
		x10 = t4;
		x11 = 0u32;
		let mut t5 = live;
		loop {
			let t6 = iota(x0i);
			let t7 = ix_on(t5, t6);
			let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 88);
			let t9: R<2>;
			let t10 = bits(&t5);
			if t10.count_ones() <= 2 {
				let t11 = words4(t8);
				let t12 = words2(x1);
				let mut t13 = [0u32; 8];
				let mut t14 = t10;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j]);
					t13[j] = t15;
				}
				t9 = regs2(t13);
			} else {
				t9 = icbe997ebadc373c4(l, lid0, t5, t8, x1);
			}
			let t16 = splat(x11);
			let t17 = clt_r(t16, t9);
			let t18 = splat(2u32);
			let t19 = clt_r(x6, t18);
			let t20 = t17 & t19;
			t5 = t5 & t20;
			if !any(&t5) { break; }
			let mut t21 = Z2;
			let t22 = ix_on(t5, t6);
			let t23 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t22, 88);
			let t24: R<2>;
			let t25 = bits(&t5);
			if t25.count_ones() <= 2 {
				let t26 = words4(t23);
				let t27 = words2(x2);
				let mut t28 = [0u32; 8];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = ia512dc333bf3c837(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j], x11);
					t28[j] = t30;
				}
				t24 = regs2(t28);
			} else {
				let t31 = splat(x11);
				t24 = i193d88961943e24a(l, lid0, t5, t23, x2, t31);
			}
			x12 = t24;
			let t32 = ix_on(t5, t6);
			let t33 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t32, 88);
			let t34: R<2>;
			let t35 = bits(&t5);
			if t35.count_ones() <= 2 {
				let t36 = words2(x1);
				let mut t37 = [0u32; 8];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = i810d499c41928af9(l, lid0, splat(u32::MAX), t36[j], x11);
					t37[j] = t39;
				}
				t34 = regs2(t37);
			} else {
				let t40 = splat(x11);
				t34 = ia1359a0fdae0f49b(l, lid0, t5, x1, t40);
			}
			let t41: R<2> = lo(t34);
			let t42 = t33 + cat_w(t41, Z2);
			x13 = lda_u32(t42, t5);
			let t43 = ceq_r(x12, t0);
			let t44 = splat(1u32);
			let t45 = cne_r(x13, t44);
			let t46 = splat(4u32);
			let t47 = cne_r(x13, t46);
			let t48 = t45 & t47;
			let t49 = splat(5u32);
			let t50 = cne_r(x13, t49);
			let t51 = t48 & t50;
			let t52 = t43 | t51;
			let t53 = t5 & t52;
			if any(&t53) {
				t21 = t21 | t53;
			}
			let t54: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t5[r], live[r]), t21[r])));
			if any(&t54) {
				let t55 = ceq_r(x13, t44);
				let mut t56 = Z4;
				let t57 = t54 & t55;
				let t58 = t54 & !t55;
				if any(&t57) {
					let t59 = ix_on(t57, t6);
					let t60 = ld_u64(x0b as *const u8, t59, 88);
					let t61 = ix_on(t57, t6);
					let t62 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t61, 88);
					let t63 = splat(x11);
					let t64 = i044dd59df0656fc1(l, lid0, t57, t60, t62, x2, x3, x4, t63);
					t56 = bsl_w(t57, t64, t56);
				}
				if any(&t58) {
					let t65 = ix_on(t58, t6);
					let t66 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t65, 88);
					let t67: R<2>;
					let t68 = bits(&t58);
					if t68.count_ones() <= 2 {
						let t69 = words2(x1);
						let mut t70 = [0u32; 8];
						let mut t71 = t68;
						while t71 != 0 {
							let j = t71.trailing_zeros() as usize;
							t71 &= t71 - 1;
							let t72 = i810d499c41928af9(l, lid0, splat(u32::MAX), t69[j], x11);
							t70[j] = t72;
						}
						t67 = regs2(t70);
					} else {
						let t73 = splat(x11);
						t67 = ia1359a0fdae0f49b(l, lid0, t58, x1, t73);
					}
					let t74: R<4>;
					let t75 = bits(&t58);
					if t75.count_ones() <= 2 {
						let t76 = words4(t66);
						let t77 = words2(t67);
						let mut t78 = [0u32; 16];
						let mut t79 = t75;
						while t79 != 0 {
							let j = t79.trailing_zeros() as usize;
							t79 &= t79 - 1;
							let t80 = i9c44fd97a340ad79(l, lid0, splat(u32::MAX), ((t76[8 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
							let t81: u64 = t80 as u64;
							t78[j] = t81 as u32;
							t78[8 + j] = (t81 >> 32) as u32;
						}
						t74 = regs4(t78);
					} else {
						t74 = i4cd05dd80ba711de(l, lid0, t58, t66, t67);
					}
					t56 = bsl_w(t58, t74, t56);
				}
				x14 = t56;
				let t82 = ceq_r(x6, t3);
				let t83 = t54 & t82;
				{
					x7 = bsl_r(t83, x12, x7);
					x9 = bsl_w(t83, x14, x9);
				}
				let t84 = t54 & !t82;
				{
					x8 = bsl_r(t84, x12, x8);
					x10 = bsl_w(t84, x14, x10);
				}
				let t85 = x6;
				x6 = x6 - t54;
			}
			let t86 = t5 & live;
			let t87 = x11;
			x11 = x11.wrapping_add(1u32);
		}
		let t88 = iota(x0i);
		let t89 = ix_on(live, t88);
		let t90 = ld_u64(x0b as *const u8, t89, 88);
		let t91 = i861fa077bfc2d100(l, lid0, live, t90, x5);
		let t92 = words2(live);
		for j in 0..8 { if t92[j] != 0 { core::ptr::copy(((t91.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
		let t93 = iota(0u32);
		let t94 = words2(t93);
		stj_u32(live, x6, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t94[j] as usize * 200));
		let t95: R<2> = lo(x8);
		let t96 = shl64(cat_w(t95, Z2), 4u64 as u32);
		let t97: R<2> = lo(x7);
		let t98 = cat_w(t97, Z2) | t96;
		let t99 = words2(t93);
		stj_u64(live, t98, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t99[j] as usize * 200));
		let t100 = words2(t93);
		stj_u64(live, x9, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t100[j] as usize * 200));
		let t101 = words2(t93);
		stj_u64(live, x10, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t101[j] as usize * 200));
		x16 = t0;
		x17 = id1bb5b0cf5050be2(l, lid0, live, x15.as_mut_ptr() as *const u8, 0u32);
		let mut t102 = live;
		loop {
			let t103 = cne_r(x17, t0);
			t102 = t102 & t103;
			if !any(&t102) { break; }
			let mut t104 = Z2;
			let t105 = cge_r(x17, x16);
			let t106 = t102 & t105;
			if any(&t106) {
				t104 = t104 | t106;
			}
			let t107: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t102[r], live[r]), t104[r])));
			if any(&t107) {
				x18 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x19 = 0u32;
				let mut t108 = t107;
				loop {
					let t109 = ix_on(t108, t88);
					let t110 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t109, 88);
					let t111: R<2>;
					let t112 = bits(&t108);
					if t112.count_ones() <= 2 {
						let t113 = words4(t110);
						let t114 = words2(x1);
						let mut t115 = [0u32; 8];
						let mut t116 = t112;
						while t116 != 0 {
							let j = t116.trailing_zeros() as usize;
							t116 &= t116 - 1;
							let t117 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t113[8 + j] as u64) << 32 | t113[j] as u64) as usize as *const u8, t114[j]);
							t115[j] = t117;
						}
						t111 = regs2(t115);
					} else {
						t111 = icbe997ebadc373c4(l, lid0, t108, t110, x1);
					}
					let t118 = splat(x19);
					let t119 = clt_r(t118, t111);
					let t120 = t119 & x18;
					t108 = t108 & t120;
					if !any(&t108) { break; }
					let t121: R<2>;
					let t122 = bits(&t108);
					if t122.count_ones() <= 2 {
						let t123 = words2(x1);
						let mut t124 = [0u32; 8];
						let mut t125 = t122;
						while t125 != 0 {
							let j = t125.trailing_zeros() as usize;
							t125 &= t125 - 1;
							let t126 = i810d499c41928af9(l, lid0, splat(u32::MAX), t123[j], x19);
							t124[j] = t126;
						}
						t121 = regs2(t124);
					} else {
						let t127 = splat(x19);
						t121 = ia1359a0fdae0f49b(l, lid0, t108, x1, t127);
					}
					x20 = t121;
					let t128 = ix_on(t108, t88);
					let t129 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t128, 88);
					let t130: R<2> = lo(x20);
					let t131 = t129 + cat_w(t130, Z2);
					x21 = lda_u32(t131, t108);
					let t132 = splat(3u32);
					let t133 = ceq_r(x21, t132);
					let t134 = t108 & t133;
					if any(&t134) {
						let t135 = ix_on(t134, t88);
						let t136 = ld_u64(x0b as *const u8, t135, 88);
						let t137 = ix_on(t134, t88);
						let t138 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t137, 88);
						let t139 = splat(x19);
						let t140 = i044dd59df0656fc1(l, lid0, t134, t136, t138, x2, x5, x17, t139);
						let t141 = ix_on(t134, t88);
						let t142 = ld_u64(x0b as *const u8, t141, 88);
						let t143 = ix_on(t134, t88);
						let t144 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t143, 88);
						let t145 = ix_on(t134, t88);
						let t146 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t145, 88);
						let t147 = splat(4u32);
						let t148 = x20 + t147;
						let t149: R<2> = lo(t148);
						let t150 = t146 + cat_w(t149, Z2);
						let t151 = lda_u32(t150, t134);
						let t152: R<2> = R(core::array::from_fn(|r| vshlq_u32(t151[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
						let t153 = splat(255u32);
						let t154 = t152 & t153;
						let t155 = i044dd59df0656fc1(l, lid0, t134, t142, t144, x2, x5, x17, t154);
						let t156 = eq64(t140, t155);
						x18 = bsl_r(t134, t156, x18);
					}
					let t157 = t108 & !t133;
					if any(&t157) {
						let t158 = splat(4u32);
						let t159 = ceq_r(x21, t158);
						let t160 = splat(5u32);
						let t161 = ceq_r(x21, t160);
						let t162 = t159 | t161;
						let t163 = t157 & t162;
						if any(&t163) {
							let t164 = ix_on(t163, t88);
							let t165 = ld_u64(x0b as *const u8, t164, 88);
							let t166 = ix_on(t163, t88);
							let t167 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t166, 88);
							let t168 = splat(x19);
							let t169 = i044dd59df0656fc1(l, lid0, t163, t165, t167, x2, x5, x17, t168);
							let t170 = ix_on(t163, t88);
							let t171 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t170, 88);
							let t172: R<4>;
							let t173 = bits(&t163);
							if t173.count_ones() <= 2 {
								let t174 = words4(t171);
								let t175 = words2(x20);
								let mut t176 = [0u32; 16];
								let mut t177 = t173;
								while t177 != 0 {
									let j = t177.trailing_zeros() as usize;
									t177 &= t177 - 1;
									let t178 = i9c44fd97a340ad79(l, lid0, splat(u32::MAX), ((t174[8 + j] as u64) << 32 | t174[j] as u64) as usize as *const u8, t175[j]);
									let t179: u64 = t178 as u64;
									t176[j] = t179 as u32;
									t176[8 + j] = (t179 >> 32) as u32;
								}
								t172 = regs4(t176);
							} else {
								t172 = i4cd05dd80ba711de(l, lid0, t163, t171, x20);
							}
							let t180 = eq64(t169, t172);
							x18 = bsl_r(t163, t180, x18);
						}
						let t181 = t157 & !t162;
						if any(&t181) {
							let t182 = splat(1u32);
							let t183 = ceq_r(x21, t182);
							let t184 = t181 & t183;
							if any(&t184) {
								let t185 = ix_on(t184, t88);
								let t186 = ld_u64(x0b as *const u8, t185, 88);
								let t187 = ix_on(t184, t88);
								let t188 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t187, 88);
								let t189 = splat(x19);
								let t190 = i044dd59df0656fc1(l, lid0, t184, t186, t188, x2, x5, x17, t189);
								let t191 = ix_on(t184, t88);
								let t192 = ld_u64(x0b as *const u8, t191, 88);
								let t193 = ix_on(t184, t88);
								let t194 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t193, 88);
								let t195 = splat(x19);
								let t196 = i044dd59df0656fc1(l, lid0, t184, t192, t194, x2, x3, x4, t195);
								let t197 = eq64(t190, t196);
								x18 = bsl_r(t184, t197, x18);
							}
						}
					}
					let t198 = t108 & live;
					let t199 = x19;
					x19 = x19.wrapping_add(1u32);
				}
				let t200 = t107 & x18;
				{
					x16 = bsl_r(t200, x17, x16);
				}
			}
			let t201 = t102 & live;
			let t202 = id1bb5b0cf5050be2(l, lid0, t201, x15.as_mut_ptr() as *const u8, 0u32);
			x17 = bsl_r(t201, t202, x17);
		}
		res = bsl_r(live, x16, res);
		live = live & !live;
	}
	res
}

/// `delta_walk`.
#[inline]
pub(super) unsafe fn i2d4adda9c378ce6a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = live & t0;
	{
		let t2 = x0 + splat64(1u64.wrapping_mul(4u64));
		let t3 = splat(x1);
		let t4 = i1e5b5188ef48fa5e(l, lid0, t1, t2, t3);
	}
}

/// `src_of`.
pub(super) unsafe fn i2d77f76d95ae4c9c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [[u8; 40]; 8] {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x4_8: *const u8 = core::ptr::null();
	let mut x5_8: u32 = 0;
	let mut x4_16: *const u8 = core::ptr::null();
	let mut x4_24: u32 = 0;
	let mut x4_28: u32 = 0;
	let mut x4_32: u32 = 0;
	let [mut x6, mut x4_36] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 40]; 8] = [[0u8; 40]; 8];
	if !any(&live) { return res; }
	x4_0 = arg0;
	if x3 {
		x4_8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x4_16 = x4_8.wrapping_add(344usize);
		x4_32 = (x2 as *const u32).read_unaligned();
		let t0 = ib982d6185cf64269(l, lid0, live, x4_8);
		x4_36 = splat(t0);
		x4_24 = 4294967295u32;
		x4_28 = 0u32;
		let mut t1 = [[0u8; 40]; 8];
		let t2 = words2(x4_36);
		for j in 0..8 { (t1[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t1[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8); (t1[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16); (t1[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24); (t1[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); (t1[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t1[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t2[j]); }
		for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
		return res;
	}
	x5_0 = (x2 as *const u32).read_unaligned();
	x5_4 = (x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x4_8 = 0u64 as u64 as usize as *const u8;
	x4_24 = x5_0;
	x4_28 = x5_4;
	x4_32 = x5_8;
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, x5_0);
	let t4 = if760e5411abc21d8(l, lid0, live, arg0, x5_0);
	let t5 = idd17666eae9f8eed(l, lid0, live, t4);
	let t6: u32;
	if t5 {
		t6 = 344u32;
	} else {
		t6 = 432u32;
	}
	x4_16 = t3.wrapping_add((t6 as u64) as usize);
	x4_36 = Z2;
	x6 = splat(x5_0);
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t7 = splat64(arg0 as usize as u64);
		let t8 = ief9a5e5d927dcf60(l, lid0, live, t7, x6);
		let t9 = iota(0u32);
		let t10 = ix_on(live, t9);
		let t11 = ld_u32((t8.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t10, 80);
		let t12 = ix_on(live, t9);
		let t13 = ld_u32((t8.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t12, 80);
		let t14 = t11 - t13;
		let t15 = i20da1b892bfed53a(l, lid0, live, t8.as_ptr() as *const u8, 0u32);
		let t16 = t14 + t15;
		x4_36 = x4_36 + t16;
		let t17 = ix_on(live, t9);
		x6 = ld_u32((t8.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t17, 80);
		let t18 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let mut t19 = [[0u8; 40]; 8];
	let t20 = words2(x4_36);
	for j in 0..8 { (t19[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t19[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8); (t19[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16); (t19[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24); (t19[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); (t19[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t19[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t20[j]); }
	for j in 0..8 { { res[j] = (((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `ch_name`.
#[inline]
pub(super) unsafe fn i2d811dd0d40d6ed8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned() as i64;
	return res;
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn i2dbb1acd05ccc691(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = ib3a2423e48301918(l, lid0, live, x0, x1);
	}
}

/// `ukl_tg_min`.
pub(super) unsafe fn i2e0b654f51d69200(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32, x2: u32, arg8: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x8 = Z2;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		res = i4a382eaf33a9c0b3(l, lid0, live, x0);
		return res;
	}
	x7 = i4a382eaf33a9c0b3(l, lid0, live, x0);
	let t0 = iota(x4);
	let t1 = Z2;
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		if any(&t3) { (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x7); }
	}
	i07563fa947a53de0(l, lid0, live);
	x8 = splat(4294967295u32);
	x9 = x4;
	let mut t4 = live;
	loop {
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let mut t6 = t5;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = words2(x8);
				let mut x8_j: u32 = t7[j];
				let mut x9_j: u32 = x9.wrapping_add(j as u32);
				loop {
					if !(x9_j < x6) { break; }
					let t8: u32;
					if (((arg8.wrapping_add((((x9_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) < (x8_j)) {
						t8 = (arg8.wrapping_add((x9_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					} else {
						t8 = x8_j;
					}
					x8_j = t8;
					x9_j = x9_j.wrapping_add(8u32);
				}
				let mut t9 = words2(x8);
				t9[j] = x8_j as u32;
				x8 = regs2(t9);
			}
			break;
		}
		let t10 = iota(x9);
		let t11 = splat(x6);
		let t12 = clt_r(t10, t11);
		t4 = t4 & t12;
		if !any(&t4) { break; }
		let mut t13: R<2>;
		if all(&t4) {
			let t14 = (arg8 as *const u32).add(x9 as usize);
			t13 = R([vld1q_u32(t14.add(0)), vld1q_u32(t14.add(4))]);
		} else {
			let t15 = ix_on(t4, t10);
			let t16 = arg8 as *const u32;
			let mut t17 = Z2;
			let t18 = words2(t15);
			t17 = ldj_u32(|j| t16.add(t18[j] as usize) as *const u8);
			t13 = t17;
		}
		let t19 = clt_r(t13, x8);
		let mut t20 = Z2;
		let t21 = t4 & t19;
		let t22 = t4 & !t19;
		if any(&t21) {
			let mut t23: R<2>;
			if all(&t21) {
				let t24 = (arg8 as *const u32).add(x9 as usize);
				t23 = R([vld1q_u32(t24.add(0)), vld1q_u32(t24.add(4))]);
			} else {
				let t25 = ix_on(t21, t10);
				let t26 = arg8 as *const u32;
				let mut t27 = Z2;
				let t28 = words2(t25);
				t27 = ldj_u32(|j| t26.add(t28[j] as usize) as *const u8);
				t23 = t27;
			}
			t20 = bsl_r(t21, t23, t20);
		}
		{
			t20 = bsl_r(t22, x8, t20);
		}
		x8 = bsl_r(t4, t20, x8);
		let t29 = t4 & live;
		x9 = x9.wrapping_add(8u32);
	}
	x10 = i4a382eaf33a9c0b3(l, lid0, live, x8);
	i07563fa947a53de0(l, lid0, live);
	res = x10;
	return res;
}

/// `rr_lang_name`.
pub(super) unsafe fn i2e3e7e94b9cf091a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> [[u8; 24]; 8] {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_16: bool = false;
	let mut x6_17: u8 = 0;
	let mut x6_18: u16 = 0;
	let mut x6_20: u32 = 0;
	let [mut x6_8, mut x6_12] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(328usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x4 = 336u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = x4.wrapping_add(4u32.wrapping_mul(x3));
	x6_0 = 0usize as *const u8;
	let t0 = Z2;
	x6_8 = t0;
	x6_12 = t0;
	x6_16 = false;
	x6_17 = 0u8;
	x6_18 = 0u16;
	x6_20 = 0u32;
	x6_0 = x0;
	let t1 = cgt_r(x1, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	if any(&t3) {
		let t5 = splat(1u32);
		let t6 = x1 - t5;
		let t7 = splat(4u32);
		let t8 = t7 * t6;
		let t9 = splat(x4);
		let t10 = t9 + t8;
		let t11 = ix_on(t3, t10);
		let t12 = ld_u32(x0 as *const u8, t11, 1);
		t2 = bsl_r(t3, t12, t2);
	}
	{
		t2 = bsl_r(t4, t0, t2);
	}
	let t13 = splat(x5);
	x6_8 = t13 + t2;
	let t14 = splat(4u32);
	let t15 = t14 * x1;
	let t16 = splat(x4);
	let t17 = t16 + t15;
	let t18 = ix_on(live, t17);
	let t19 = ld_u32(x0 as *const u8, t18, 1);
	let t20 = splat(x5);
	x6_12 = t20 + t19;
	x6_16 = 0i32 != 0;
	let mut t21 = [[0u8; 24]; 8];
	let t22 = words2(x6_8);
	let t23 = words2(x6_12);
	for j in 0..8 { (t21[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0); (t21[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t22[j]); (t21[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t23[j]); (t21[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16); (t21[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17); (t21[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18); (t21[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20); }
	for j in 0..8 { { res[j] = (((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `ch_item_reads`.
pub(super) unsafe fn i2edbf01039f4435c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x4 = (x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned())) as u64) as usize) as *const u32).read_unaligned();
	x5 = x4.wrapping_add(48u32);
	x6 = 0u32;
	x7 = (x0.wrapping_add((x4.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	't0: loop {
		if !(x6 < x7) { break; }
		let mut t1: bool = (x0.wrapping_add((x5.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() == x3;
		if t1 {
			t1 = ((x0.wrapping_add((x5.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 255u32) == 255u32;
		}
		if t1 {
			res = 1i32 != 0;
			return res;
		}
		x5 = x5.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x5.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
		let t2 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
pub(super) unsafe fn i2ef7c4dd2d25830d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i8761ef5d4acfda15(l, lid0, live, x0, x1, x2);
	let t1 = i3450803694a4acbb(l, lid0, live, x0, x1, x2);
	res = t0 + t1;
	return res;
}

/// `probe_next`.
pub(super) unsafe fn i2f2a0da84605eed7(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2, mut x3] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let mut t2 = Z2;
		let mut t3 = t0;
		loop {
			let t4 = iota(x0i);
			let t5 = ix_on(t3, t4);
			let t6 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t5, 200);
			let t7 = splat(3u32);
			let t8 = ceq_r(t6, t7);
			let t9 = ix_on(t3, t4);
			let t10 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t9, 200);
			let t11 = Z2;
			let t12 = cne_r(t10, t11);
			let t13 = t8 & t12;
			t3 = t3 & t13;
			if !any(&t3) { break; }
			let mut t14 = Z2;
			let t15 = ix_on(t3, t4);
			let t16 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t15, 200);
			let t17 = splat(1u32);
			x1 = t16 - t17;
			let t18 = ix_on(t3, t4);
			let t19 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t18, 200);
			x2 = t19 + x1;
			let t20 = ix_on(t3, t4);
			let t21 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 200);
			let t22 = ix_on(t3, t4);
			let t23 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t22, 200);
			let t24 = splat(4u32);
			let t25 = t24 * x1;
			let t26: R<2> = lo(t25);
			let t27 = t23 + cat_w(t26, Z2);
			let t28 = t21 + t27;
			let t29 = lda_u32(t28, t3);
			let t30 = words2(t4);
			stj_u32(t3, t29, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t30[j] as usize * 200));
			let t31 = ix_on(t3, t4);
			let t32 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t31, 200);
			let t33: R<2> = R(core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(200))));
			let t34: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(200))));
			let t35 = cat_w(lo(t33), lo(t34));
			let t36 = splat64(x0b as usize as u64) + t35;
			let t37 = cat_w(lo(t36), hi(t36));
			let t38 = if5e561875f91cac8(l, lid0, t3, t37, x0b.wrapping_add(16u64 as usize), x0i, x2, t32);
			let t39 = splat(0i32 as u32);
			let t40 = cne_r(t38, t39);
			let t41 = t3 & t40;
			if any(&t41) {
				t14 = t14 | t41;
			}
			let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t14[r])));
			if any(&t42) {
				let t43 = ix_on(t42, t4);
				let t44 = ld_u64(x0b as *const u8, t43, 200);
				let t45 = ix_on(t42, t4);
				let t46 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t45, 200);
				let t47 = ix_on(t42, t4);
				let t48 = ld_u32(x0b.wrapping_add(144u64 as usize) as *const u8, t47, 200);
				let t49 = i4ffa883fc754e496(l, lid0, t42, t44, t46, t48, x0b.wrapping_add(16u64 as usize), x0i, x2);
				let t50 = t42 & t49;
				if any(&t50) {
					let t51 = ix_on(t50, t4);
					let t52 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t51, 200);
					i9495b31cd8f4dbb3(l, lid0, t50, t52, 1u32);
					res = bsl_r(t50, x2, res);
					live = live & !t50;
				}
				let t53: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t42[r], live[r]), t14[r])));
				if any(&t53) {
					let t54 = ix_on(t53, t4);
					let t55 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t54, 200);
					ia8fa35be53df36ef(l, lid0, t53, t55, 1u32);
				}
			}
			t3 = t3 & live;
		}
		let t56: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
		if any(&t56) {
			let mut t57 = t56;
			loop {
				let t58 = iota(x0i);
				let t59 = ix_on(t57, t58);
				let t60 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t59, 200);
				let t61 = ix_on(t57, t58);
				let t62 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t61, 200);
				let t63 = clt_r(t60, t62);
				t57 = t57 & t63;
				if !any(&t57) { break; }
				let mut t64 = Z2;
				let t65 = ix_on(t57, t58);
				let t66 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t65, 200);
				let t67 = splat(1u32);
				let t68 = ceq_r(t66, t67);
				let mut t69 = Z2;
				let t70 = t57 & t68;
				let t71 = t57 & !t68;
				if any(&t70) {
					let t72 = ix_on(t70, t58);
					let t73 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t72, 200);
					let t74 = ix_on(t70, t58);
					let t75 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t74, 200);
					let t76 = ix_on(t70, t58);
					let t77 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t76, 200);
					let t78: R<2>;
					let t79 = bits(&t70);
					if t79.count_ones() <= 2 {
						let t80 = words4(t73);
						let t81 = words2(t75);
						let t82 = words2(t77);
						let mut t83 = [0u32; 8];
						let mut t84 = t79;
						while t84 != 0 {
							let j = t84.trailing_zeros() as usize;
							t84 &= t84 - 1;
							let t85 = i78caf5aac05a73b4(l, lid0, splat(u32::MAX), ((t80[8 + j] as u64) << 32 | t80[j] as u64) as usize as *const u8, 0u32, t81[j], t82[j]);
							t83[j] = t85;
						}
						t78 = regs2(t83);
					} else {
						t78 = i45359ba2581b44fa(l, lid0, t70, t73, 0u32, t75, t77);
					}
					t69 = bsl_r(t70, t78, t69);
				}
				if any(&t71) {
					let t86 = ix_on(t71, t58);
					let t87 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t86, 200);
					let t88 = splat(4u32);
					let t89 = ceq_r(t87, t88);
					let mut t90 = Z2;
					let t91 = t71 & t89;
					let t92 = t71 & !t89;
					if any(&t91) {
						let t93 = ix_on(t91, t58);
						let t94 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t93, 200);
						let t95: R<2>;
						let t96 = bits(&t91);
						if t96.count_ones() <= 2 {
							let t97 = words2(t94);
							let mut t98 = [0u32; 8];
							let mut t99 = t96;
							while t99 != 0 {
								let j = t99.trailing_zeros() as usize;
								t99 &= t99 - 1;
								let t100 = i7edaf2175777dc02(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t97[j]);
								t98[j] = t100;
							}
							t95 = regs2(t98);
						} else {
							let t101: R<2> = R(core::array::from_fn(|r| vmulq_u32(t58[r], vdupq_n_u32(200))));
							let t102: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t58[r], vdupq_n_u32(200))));
							let t103 = cat_w(lo(t101), lo(t102));
							let t104 = splat64(x0b as usize as u64) + t103;
							let t105 = cat_w(lo(t104), hi(t104));
							t95 = if3e458982472362b(l, lid0, t91, t105, t94);
						}
						t90 = bsl_r(t91, t95, t90);
					}
					if any(&t92) {
						let t106 = ix_on(t92, t58);
						let t107 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t106, 200);
						let t108 = splat(5u32);
						let t109 = ceq_r(t107, t108);
						let mut t110 = Z2;
						let t111 = t92 & t109;
						let t112 = t92 & !t109;
						if any(&t111) {
							let t113 = ix_on(t111, t58);
							let t114 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t113, 200);
							let t115 = ix_on(t111, t58);
							let t116 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(32u64 as usize) as *const u8, t115, 200);
							let t117 = ix_on(t111, t58);
							let t118 = ld_u32(x0b.wrapping_add(172u64 as usize) as *const u8, t117, 200);
							let t119: R<2> = lo(t118);
							let t120 = t116 + cat_w(t119, Z2);
							let t121 = ix_on(t111, t58);
							let t122 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t121, 200);
							let t123: R<4>;
							let t124 = bits(&t111);
							if t124.count_ones() <= 2 {
								let t125 = words4(t120);
								let t126 = words2(t122);
								let mut t127 = [0u32; 16];
								let mut t128 = t124;
								while t128 != 0 {
									let j = t128.trailing_zeros() as usize;
									t128 &= t128 - 1;
									let t129 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t125[8 + j] as u64) << 32 | t125[j] as u64) as u64 as usize as *const u8, t126[j]);
									let t130: u64 = t129 as u64;
									t127[j] = t130 as u32;
									t127[8 + j] = (t130 >> 32) as u32;
								}
								t123 = regs4(t127);
							} else {
								t123 = i9429ea1a8ac414d9(l, lid0, t111, t120, t122);
							}
							let t131: R<2> = lo(t123);
							let t132 = t114 + t131;
							t110 = bsl_r(t111, t132, t110);
						}
						if any(&t112) {
							let t133 = ix_on(t112, t58);
							let t134 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t133, 200);
							t110 = bsl_r(t112, t134, t110);
						}
						t90 = bsl_r(t92, t110, t90);
					}
					t69 = bsl_r(t71, t90, t69);
				}
				x3 = t69;
				let t135 = ix_on(t57, t58);
				let t136 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t135, 200);
				let t137 = t136;
				let t138 = t136 + t67;
				let t139 = words2(t58);
				stj_u32(t57, t138, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t139[j] as usize * 200));
				let t140 = ix_on(t57, t58);
				let t141 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t140, 200);
				let t142 = clt_r(x3, t141);
				let t143 = ix_on(t57, t58);
				let t144 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(48u64 as usize) as *const u8, t143, 200);
				let t145 = cge_r(x3, t144);
				let t146 = t142 | t145;
				let t147 = t57 & t146;
				if any(&t147) {
					t64 = t64 | t147;
				}
				let t148: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t57[r], live[r]), t64[r])));
				if any(&t148) {
					let t149 = ix_on(t148, t58);
					let t150 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t149, 200);
					let t151 = Z2;
					let t152 = ceq_r(t150, t151);
					let t153 = t148 & t152;
					let mut t154: R<2> = t152;
					if any(&t153) {
						let t155 = ix_on(t153, t58);
						let t156 = ld_u32(x0b.wrapping_add(168u64 as usize) as *const u8, t155, 200);
						let t157: R<2> = R(core::array::from_fn(|r| vmulq_u32(t58[r], vdupq_n_u32(200))));
						let t158: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t58[r], vdupq_n_u32(200))));
						let t159 = cat_w(lo(t157), lo(t158));
						let t160 = splat64(x0b as usize as u64) + t159;
						let t161 = cat_w(lo(t160), hi(t160));
						let t162 = if5e561875f91cac8(l, lid0, t153, t161, x0b.wrapping_add(16u64 as usize), x0i, x3, t156);
						let t163 = splat(0i32 as u32);
						let t164 = cne_r(t162, t163);
						t154 = bsl_r(t153, t164, t154);
					}
					let t165 = t148 & t154;
					if any(&t165) {
						let t166 = ix_on(t165, t58);
						let t167 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t166, 200);
						let t168 = words2(t58);
						stj_u32(t165, t167, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t168[j] as usize * 200));
						t64 = t64 | t165;
					}
					let t169: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t148[r], live[r]), t64[r])));
					if any(&t169) {
						let t170 = ix_on(t169, t58);
						let t171 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t170, 200);
						let t172: R<2> = R(core::array::from_fn(|r| vmulq_u32(t58[r], vdupq_n_u32(200))));
						let t173: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t58[r], vdupq_n_u32(200))));
						let t174 = cat_w(lo(t172), lo(t173));
						let t175 = splat64(x0b as usize as u64) + t174;
						let t176 = cat_w(lo(t175), hi(t175));
						let t177 = if5e561875f91cac8(l, lid0, t169, t176, x0b.wrapping_add(16u64 as usize), x0i, x3, t171);
						let t178 = splat(0i32 as u32);
						let t179 = cne_r(t177, t178);
						let t180 = t169 & t179;
						if any(&t180) {
							let t181 = ix_on(t180, t58);
							let t182 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t181, 200);
							i9495b31cd8f4dbb3(l, lid0, t180, t182, 1u32);
							t64 = t64 | t180;
						}
						let t183: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t169[r], live[r]), t64[r])));
						if any(&t183) {
							let t184 = ix_on(t183, t58);
							let t185 = ld_u64(x0b as *const u8, t184, 200);
							let t186 = ix_on(t183, t58);
							let t187 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t186, 200);
							let t188 = ix_on(t183, t58);
							let t189 = ld_u32(x0b.wrapping_add(144u64 as usize) as *const u8, t188, 200);
							let t190 = i4ffa883fc754e496(l, lid0, t183, t185, t187, t189, x0b.wrapping_add(16u64 as usize), x0i, x3);
							let t191 = t183 & t190;
							if any(&t191) {
								let t192 = ix_on(t191, t58);
								let t193 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t192, 200);
								i9495b31cd8f4dbb3(l, lid0, t191, t193, 1u32);
								res = bsl_r(t191, x3, res);
								live = live & !t191;
							}
							let t194: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t183[r], live[r]), t64[r])));
							if any(&t194) {
								let t195 = ix_on(t194, t58);
								let t196 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t195, 200);
								ia8fa35be53df36ef(l, lid0, t194, t196, 1u32);
							}
						}
					}
				}
				t57 = t57 & live;
			}
			let t197: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t56[r], live[r]), t2[r])));
			if any(&t197) {
				let t198 = iota(x0i);
				let t199 = ix_on(t197, t198);
				let t200 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t199, 200);
				let t201 = splat(4294967295u32);
				let t202 = ceq_r(t200, t201);
				let t203 = t197 & t202;
				{
					res = bsl_r(t203, t201, res);
					live = live & !t203;
				}
				let t204: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t197[r], live[r]), t2[r])));
				if any(&t204) {
					let t205 = ix_on(t204, t198);
					let t206 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t205, 200);
					i12a48d207e5ba241(l, lid0, t204, x0b, x0i, t206);
				}
			}
		}
		let t207 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `rr_sym_text`.
#[inline]
pub(super) unsafe fn i2f4392dda65280d4(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ie527b10443531526(l, lid0, live, &mut (*x0), x1);
	let t1 = (*x0)[2] + t0;
	res = lda_u32(t1, live);
	return res;
}

/// `delta_work`.
pub(super) unsafe fn i2f5f39f1efc582e8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x1 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	let t3 = x1 - splat64(1u64);
	let t4 = t3 * splat64(32u64);
	x2 = t1 + t4;
	let t5 = addrs_w(x2, live);
	let t6 = ne64(x1, splat64(0u64));
	let t7 = ldj_u32(|j| (t5[j] as *const u8) as *const u8);
	let t8 = splat(4294967295u32);
	let t9 = ceq_r(t7, t8);
	let t10 = t6 & t9;
	let mut t11 = Z4;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		let t14 = x2 + splat64(16u64);
		let t15: [usize; 8] = core::array::from_fn(|j| t5[j].wrapping_add(16u64 as u64 as usize));
		let t16 = ldj_u64(|j| (t15[j] as *const u8) as *const u8);
		let t17 = t16 + splat64(320u64);
		t11 = bsl_w(t12, t17, t11);
	}
	{
		let t18 = splat64(0u64);
		t11 = bsl_w(t13, t18, t11);
	}
	res = t11;
	return res;
}

/// `parts_len`.
#[inline]
pub(super) unsafe fn i2f8ba3661375c634(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (x0.wrapping_add(328usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `own_bloom_hash`.
pub(super) unsafe fn i2fafd149ba1b8105(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut x7: u32 = 0;
	let mut x4 = Z2;
	let [mut x5, mut x6] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	x4 = i2b3d2f33c87cdced(l, lid0, live, x1, x2);
	let t0 = i23cceac276089d8e(l, lid0, live, x1, x2, 0u32);
	x5 = iaace7c4c811772a6(l, lid0, live, x0b, x0i, x3, t0);
	let t1 = splat(1u32);
	let t2 = cgt_r(x4, t1);
	let t3 = live & t2;
	if any(&t3) {
		x6 = splat64(2611923443488327891u64);
		x7 = 0u32;
		let mut t4 = t3;
		loop {
			let t5 = splat(x7);
			let t6 = clt_r(t5, x4);
			t4 = t4 & t6;
			if !any(&t4) { break; }
			let t7: R<2>;
			let t8 = bits(&t4);
			if t8.count_ones() <= 2 {
				let t9 = words4(x1);
				let t10 = words2(x2);
				let mut t11 = [0u32; 8];
				let mut t12 = t8;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = i439450e6d7138323(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], x7);
					t11[j] = t13;
				}
				t7 = regs2(t11);
			} else {
				t7 = i23cceac276089d8e(l, lid0, t4, x1, x2, x7);
			}
			let t14 = iaace7c4c811772a6(l, lid0, t4, x0b, x0i, x3, t7);
			let t15: R<4>;
			let t16 = bits(&t4);
			if t16.count_ones() <= 2 {
				let t17 = words4(x6);
				let t18 = words4(t14);
				let mut t19 = [0u32; 16];
				let mut t20 = t16;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = i643aab572f1ef094(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t17[8 + j] as u64) << 32 | t17[j] as u64, (t18[8 + j] as u64) << 32 | t18[j] as u64);
					let t22: u64 = t21;
					t19[j] = t22 as u32;
					t19[8 + j] = (t22 >> 32) as u32;
				}
				t15 = regs4(t19);
			} else {
				let t23 = splat64(0u64);
				t15 = icc0936314fd6ce59(l, lid0, t4, t23, 0u32, x6, t14);
			}
			x6 = bsl_w(t4, t15, x6);
			let t24 = t4 & live;
			let t25 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t26: R<4>;
		let t27 = bits(&t3);
		if t27.count_ones() <= 2 {
			let t28 = words4(x6);
			let mut t29 = [0u32; 16];
			let mut t30 = t27;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = i643aab572f1ef094(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t28[8 + j] as u64) << 32 | t28[j] as u64, 24301u64);
				let t32: u64 = t31;
				t29[j] = t32 as u32;
				t29[8 + j] = (t32 >> 32) as u32;
			}
			t26 = regs4(t29);
		} else {
			let t33 = splat64(0u64);
			let t34 = splat64(24301u64);
			t26 = icc0936314fd6ce59(l, lid0, t3, t33, 0u32, x6, t34);
		}
		x5 = bsl_w(t3, t26, x5);
	}
	res = i25de595641eb1ce0(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x5);
	return res;
}

/// `named_blocks_named_blocks_items_inner`.
pub(super) unsafe fn i2fdfcd1e381c5022(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iea504be7be73463c(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iea504be7be73463c(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `state_first`.
#[inline]
pub(super) unsafe fn i2fe1879d59798115(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: R<4>) -> R<2> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	let t1 = splat(x1);
	let t2 = i851e628b688fdd07(l, lid0, live, t0, t1, x2, x3);
	res = i2f2a0da84605eed7(l, lid0, live, t2.as_ptr() as *const u8, 0u32);
	return res;
}

/// `sw_of`.
pub(super) unsafe fn i2fe4c665d2f99699(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> [u8; 104] {
    let a0: u32 = (x1.wrapping_add(36usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x1.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x3 = [0u8; 104];
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x4_0: u32 = 0;
	let mut x4_8: u32 = 0;
	let mut x4_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 104] = [0u8; 104];
	if !any(&live) { return res; }
	((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x0);
	let t0 = i506ec0c0a150216d(l, lid0, live, x1);
	x4_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x4_8 = (t0.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
	x4_12 = (t0.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x5 = a0;
	x6 = x4_0.wrapping_add(x4_8).wrapping_mul(x2);
	let t1 = id485d043f084d5f2(l, lid0, live, 320u32);
	x7 = t1.wrapping_add(4194304u32);
	x8 = x5.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut u32).write_unaligned(x7);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(8u32.wrapping_mul(x5)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(12usize) as *mut u32).write_unaligned(x7);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(8u32.wrapping_mul(x8.wrapping_add(1u32))));
	((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut u32).write_unaligned(x7);
	let t2 = i407b4bff98b9e255(l, lid0, live, x5);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(16u32.wrapping_mul(t2)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(20usize) as *mut u32).write_unaligned(x7);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(8u32.wrapping_mul(x6)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut u32).write_unaligned(x7);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(4u32.wrapping_mul(x6)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(28usize) as *mut u32).write_unaligned(x7);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(4u32.wrapping_mul(x6)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut u32).write_unaligned(x2);
	let t3 = i20fd5c7dce12d036(l, lid0, live, x1);
	((x3.as_mut_ptr() as *const u8).wrapping_add(68usize) as *mut u32).write_unaligned(t3);
	((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u32).write_unaligned((a1.wrapping_add(12usize) as *const u32).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(76usize) as *mut u32).write_unaligned(x4_12);
	((x3.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(x4_8);
	((x3.as_mut_ptr() as *const u8).wrapping_add(84usize) as *mut u32).write_unaligned(x4_0);
	((x3.as_mut_ptr() as *const u8).wrapping_add(88usize) as *mut u32).write_unaligned(x2.wrapping_add(128u32).wrapping_sub(1u32).checked_div(128u32).unwrap_or(0));
	((x3.as_mut_ptr() as *const u8).wrapping_add(92usize) as *mut u32).write_unaligned(x2.wrapping_add(128u32).checked_div(128u32).unwrap_or(0));
	let t4: u32;
	if ((((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u32).read_unaligned()) == (2u32)) {
		t4 = x2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
	} else {
		t4 = 1u32;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut u32).write_unaligned(t4);
	let t5: u32;
	if ((((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u32).read_unaligned()) == (0u32)) {
		t5 = 0u32;
	} else {
		t5 = ((x3.as_mut_ptr() as *const u8).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add(2u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned()));
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(100usize) as *mut u32).write_unaligned(t5);
	let t6: u32;
	if ((((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u32).read_unaligned()) == (2u32)) {
		t6 = 2u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(68usize) as *const u32).read_unaligned()).wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(96usize) as *const u32).read_unaligned());
	} else {
		t6 = 4u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(68usize) as *const u32).read_unaligned()).wrapping_add(6u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(76usize) as *const u32).read_unaligned()));
	}
	x9 = t6;
	((x3.as_mut_ptr() as *const u8).wrapping_add(36usize) as *mut u32).write_unaligned(x7);
	let t7: u32 = x7.wrapping_add(384u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned()).wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(88usize) as *const u32).read_unaligned()));
	x7 = id485d043f084d5f2(l, lid0, live, t7);
	((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(x7);
	let t8: u32 = x7.wrapping_add(768u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned()).wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(96usize) as *const u32).read_unaligned()));
	x7 = id485d043f084d5f2(l, lid0, live, t8);
	((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(x7);
	let t9: u32 = x7.wrapping_add(128u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(76usize) as *const u32).read_unaligned()).wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(92usize) as *const u32).read_unaligned()));
	x7 = id485d043f084d5f2(l, lid0, live, t9);
	((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(x7);
	let t10: u32 = x7.wrapping_add(256u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(76usize) as *const u32).read_unaligned()));
	x7 = id485d043f084d5f2(l, lid0, live, t10);
	((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(x7);
	let t11: u32 = x7.wrapping_add(4u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_mul(x2.wrapping_add(1u32)));
	x7 = id485d043f084d5f2(l, lid0, live, t11);
	((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(x7);
	let t12: u32 = x7.wrapping_add(8u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_mul(x2));
	x7 = id485d043f084d5f2(l, lid0, live, t12);
	((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(x7);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(64u32).wrapping_add(32u32.wrapping_mul(x9)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut u32).write_unaligned(x7);
	res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 104]).read_unaligned();
	return res;
}

/// `k0_pass_count_items_n`.
pub(super) unsafe fn i302237a936e4d3b5(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = ib13af61765e5a2b3(l, lid0, live, arg0, x2);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = i6416d751ff0676a5(l, lid0, live, x7);
	res = i1bb0b02f9dad0f9f(l, lid0, live, x6, x9);
	return res;
}

/// `ch_negates_own`.
pub(super) unsafe fn i302f4ba8dc7e3b32(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x4 = i11e4c49613bc6079(l, lid0, live, x0, x2, x3);
	x5 = (x0.wrapping_add((x2.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x3)) as u64) as usize) as *const u32).read_unaligned())) as u64) as usize) as *const u32).read_unaligned();
	x6 = x5.wrapping_add(48u32);
	x7 = 0u32;
	x8 = (x0.wrapping_add((x5.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	't0: loop {
		if !(x7 < x8) { break; }
		x9 = (x0.wrapping_add((x6.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		x10 = (x0.wrapping_add((x6.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
		let mut t1: bool = (x10.wrapping_shr(16u32 as u32) & 1u32) != 0u32;
		if t1 {
			t1 = (x10 & 255u32) == 255u32;
		}
		let mut t2: bool = t1;
		if t2 {
			let mut t3: bool = x9 == x4;
			if !t3 {
				t3 = i165aac099f28d54b(l, lid0, live, x0, x1, x2, x9, x4);
			}
			t2 = t3;
		}
		if t2 {
			res = 1i32 != 0;
			return res;
		}
		x6 = x6.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x6.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `wave_source_scan_inner`.
pub(super) unsafe fn i306121bccd351636(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
				if (((x20).wrapping_shr((28u32) as u32)) != (1u32)) {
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
		x23 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x24 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x26 = x21;
		x27 = x22;
		x28 = 0u32;
		't24: loop {
			if !(x28 < x13) { break; }
			't25: {
				let t26 = i42df9b8a8d868343(l, lid0, live, x12, x28, 3u32);
				x29 = (x12.wrapping_add((t26 as u64) as usize) as *const u32).read_unaligned();
				if (((x29).wrapping_shr((28u32) as u32)) != (1u32)) {
					break 't25;
				}
				let t27 = i9568d7140582a59f(l, lid0, live, x11, x12, x28, x18);
				if t27 {
					let t28 = i42df9b8a8d868343(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t28 as u64) as usize) as *mut u32).write_unaligned(268435456u32 | x27);
					x27 = x27.wrapping_add(x29 & 268435455u32);
				} else {
					let t29 = i42df9b8a8d868343(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t29 as u64) as usize) as *mut u32).write_unaligned(268435456u32 | x26);
					x26 = x26.wrapping_add(x29 & 268435455u32);
				}
			}
			let t30 = x28;
			x28 = x28.wrapping_add(1u32);
		}
		(x23.wrapping_add(320usize) as *mut u32).write_unaligned(x26);
		(x23.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		(x24.wrapping_add(320usize) as *mut u32).write_unaligned(x27);
		(x24.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		let mut t31: bool = 1u32 == 1u32;
		if !t31 {
			t31 = 1u32 == 2u32;
		}
		let mut t32: bool = t31;
		if !t32 {
			t32 = 1u32 == 3u32;
		}
		if t32 {
			(x25.wrapping_add(336usize) as *mut u64).write_unaligned((x25.wrapping_add(336usize) as *const u64).read_unaligned().wrapping_add(x16 as u64));
		}
	}
}

/// `member_kills`.
pub(super) unsafe fn i306aa01d6508df8e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = i3146a318632fbd1d(l, lid0, t5, x0b, x0i, x1b, x1i, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t7[r]), vreinterpretq_s32_u32(t8[r]))));
		let t10: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t9[r])));
		t4 = bsl_r(t5, t10, t4);
	}
	if any(&t6) {
		let t11 = ia03d76c79544e6d7(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t11[r])));
		t4 = bsl_r(t6, t12, t4);
	}
	res = tst_r(t4, t4);
	return res;
}

/// `k0_text`.
pub(super) unsafe fn i30b1449c4dfc3628(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = iota(x0i);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	let t6 = i39548da37fca9810(l, lid0, live, t5, x1);
	res = cat_w(lo(t6), Z2);
	return res;
}

/// `xt_of`.
pub(super) unsafe fn i30c0c29a2cb8240f(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: R<2>, x5: *const u8) -> [u8; 88] {
	let mut x6 = [0u8; 88];
	let mut live = k;
	let mut res: [u8; 88] = [0u8; 88];
	if !any(&live) { return res; }
	((x6.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(arg0);
	((x6.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x1);
	((x6.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x2);
	((x6.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x3);
	let t0 = bits(&live);
	if t0 != 0 {
	    let j = 31 - t0.leading_zeros() as usize;
	    ((x6.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut u32).write_unaligned(words2(x4)[j]);
	}
	if any(&live) { core::ptr::copy(x5, (x6.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u8, 48); }
	res = ((x6.as_mut_ptr() as *const u8) as *const [u8; 88]).read_unaligned();
	return res;
}

/// `ukl_atomic_min`.
#[inline]
pub(super) unsafe fn i30f3bc89144e4eaa(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let mut t2 = [0u32; 8];
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_min(t1[j] as u32, Relaxed) as u32; } }
	return res;
}

/// `clif_rel_len`.
pub(super) unsafe fn i30fbe18febf78706(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x2 = 0u32;
	x2 = x1;
	x3 = x2.wrapping_add(40u32);
	x4 = i5cd2345e57cc6f38(l, lid0, live, x0, x3);
	res = x4;
	return res;
}

/// `enc_put`.
pub(super) unsafe fn i31152829ae00169e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: *const u8, x4: R<2>, x5: u32, x6: R<2>, x7: u32, arg5: *const u8) -> R<2> {
    let a0: u32 = (x3 as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(4usize) as *const u32).read_unaligned();
    let a2: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a3: u32 = (x3.wrapping_add(8usize) as *const u32).read_unaligned();
    let a4: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a5: i64 = (x3.wrapping_add(24usize) as *const i64).read_unaligned();
    let a6: i64 = (x3.wrapping_add(32usize) as *const i64).read_unaligned();
    let a7: i64 = (x3.wrapping_add(40usize) as *const i64).read_unaligned();
    let a8: u64 = (x3.wrapping_add(48usize) as *const u64).read_unaligned();
    let a9: u64 = (x3.wrapping_add(56usize) as *const u64).read_unaligned();
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	let t1 = x2 + t0;
	let t2 = splat(a0);
	let t3 = words2(t1);
	stj_u32(live, t2, |j| (x0 as *mut u8).add(t3[j] as usize * 1));
	let t4 = splat(4u32);
	let t5 = x2 + t4;
	let t6 = splat(a1);
	let t7 = words2(t5);
	stj_u32(live, t6, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
	let t8 = splat(8u32);
	let t9 = x2 + t8;
	let t10 = splat(a2);
	let t11 = words2(t9);
	stj_u32(live, t10, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
	let t12 = splat(12u32);
	let t13 = x2 + t12;
	let t14 = splat(a3);
	let t15 = words2(t13);
	stj_u32(live, t14, |j| (x0 as *mut u8).add(t15[j] as usize * 1));
	let t16 = splat(16u32);
	let t17 = x2 + t16;
	let t18 = splat(a4);
	let t19 = words2(t17);
	stj_u32(live, t18, |j| (x0 as *mut u8).add(t19[j] as usize * 1));
	let t20 = x2 + t16;
	let t21 = t20 + t4;
	let t22 = words2(t21);
	stj_u32(live, t0, |j| (x0 as *mut u8).add(t22[j] as usize * 1));
	let t23 = splat(24u32);
	let t24 = x2 + t23;
	let t25 = splat64(a5 as u64);
	let t26 = words2(t24);
	stj_u64(live, t25, |j| (x0 as *mut u8).add(t26[j] as usize * 1));
	let t27 = splat(32u32);
	let t28 = x2 + t27;
	let t29 = splat64(a6 as u64);
	let t30 = words2(t28);
	stj_u64(live, t29, |j| (x0 as *mut u8).add(t30[j] as usize * 1));
	let t31 = splat(40u32);
	let t32 = x2 + t31;
	let t33 = splat64(a7 as u64);
	let t34 = words2(t32);
	stj_u64(live, t33, |j| (x0 as *mut u8).add(t34[j] as usize * 1));
	let t35 = splat(48u32);
	let t36 = x2 + t35;
	i56bee6919b727b41(l, lid0, live, x0, t36, t0, t0, 8u32);
	let t37 = splat(56u32);
	let t38 = x2 + t37;
	i56bee6919b727b41(l, lid0, live, x0, t38, t0, t0, 8u32);
	if ((a0) == (0u32)) {
		res = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x9 = a8 as u32;
	x10 = a9 as u32;
	x11 = i8eac44cf4742a1ab(l, lid0, live, arg5, 1u32, 8u32.wrapping_mul(x9.wrapping_add(x10)), 8u32);
	let t39 = splat(4294967295u32);
	let t40 = ceq_r(x11, t39);
	let t41 = live & t40;
	{
		let t42 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t41, t42, res);
		live = live & !t41;
	}
	if any(&live) {
		let t43 = x2 + t35;
		let t44 = bits(&live);
		if t44.count_ones() <= 2 {
			let t45 = words2(t43);
			let t46 = words2(x11);
			let mut t47 = t44;
			while t47 != 0 {
				let j = t47.trailing_zeros() as usize;
				t47 &= t47 - 1;
				i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t45[j], t46[j], x9, 8u32);
			}
		} else {
			let t48 = splat(x9);
			i56bee6919b727b41(l, lid0, live, x0, t43, x11, t48, 8u32);
		}
		let t49 = bits(&live);
		if t49.count_ones() <= 2 {
			let t50 = words2(x2);
			let t51 = words2(x4);
			let t52 = words2(x6);
			let mut t53 = t49;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				i4e0b5e16c8068612(l, lid0, splat(u32::MAX), x1, t50[j], x9, 0u32, t51[j], x5, t52[j], x7);
			}
		} else {
			let t54 = splat(x9);
			i68732970d93581a7(l, lid0, live, x1, x2, t54, 0u32, x4, x5, x6, x7);
		}
		if ((x10) == (0u32)) {
			let t55 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t55, res);
			live = live & !live;
		}
		if any(&live) {
			let t56 = x2 + t37;
			let t57 = splat(8u32.wrapping_mul(x9));
			let t58 = x11 + t57;
			let t59 = bits(&live);
			if t59.count_ones() <= 2 {
				let t60 = words2(t56);
				let t61 = words2(t58);
				let mut t62 = t59;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t60[j], t61[j], x10, 8u32);
				}
			} else {
				let t63 = splat(x10);
				i56bee6919b727b41(l, lid0, live, x0, t56, t58, t63, 8u32);
			}
			let t64 = bits(&live);
			if t64.count_ones() <= 2 {
				let t65 = words2(x2);
				let t66 = words2(x4);
				let t67 = words2(x6);
				let mut t68 = t64;
				while t68 != 0 {
					let j = t68.trailing_zeros() as usize;
					t68 &= t68 - 1;
					i4e0b5e16c8068612(l, lid0, splat(u32::MAX), x1, t65[j], x10, 1u32, t66[j], x5, t67[j], x7);
				}
			} else {
				let t69 = splat(x10);
				i68732970d93581a7(l, lid0, live, x1, x2, t69, 1u32, x4, x5, x6, x7);
			}
			let t70 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t70, res);
			live = live & !live;
		}
	}
	res
}

/// `clif_f16_end`.
pub(super) unsafe fn i311ec5eee0046483(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = ia509dae4e5390207(l, lid0, live, x0, x1, x2);
	let t0 = i888d2cecb13af4b4(l, lid0, live, x0, x1, x2);
	let t1 = i5e81ecd502428075(l, lid0, live, t0, x3);
	let t2: u32 = (x1.wrapping_add((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	let t3 = splat(t2);
	res = if09668606600aa7b(l, lid0, live, t1, t3);
	return res;
}

/// `delta_net_of`.
pub(super) unsafe fn i3146a318632fbd1d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z2; 4];
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t2, 200);
		let t4 = splat(x4);
		let t5 = clt_r(t4, t3);
		t0 = t0 & t5;
		if !any(&t0) { break; }
		let t6 = splat(x4);
		let t7 = i12dd8b8c50acfd93(l, lid0, t0, x1b, x1i, x2, t6);
		let t8: R<4>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = words4(x3);
			let t11 = words4(t7);
			let mut t12 = [0u32; 16];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i643aab572f1ef094(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t10[8 + j] as u64) << 32 | t10[j] as u64, (t11[8 + j] as u64) << 32 | t11[j] as u64);
				let t15: u64 = t14;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t8 = regs4(t12);
		} else {
			let t16 = splat64(0u64);
			t8 = icc0936314fd6ce59(l, lid0, t0, t16, 0u32, x3, t7);
		}
		x3 = bsl_w(t0, t8, x3);
		let t17 = t0 & live;
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t19 = splat64(0u64);
	let t20 = splat64(24301u64);
	x3 = icc0936314fd6ce59(l, lid0, live, t19, 0u32, x3, t20);
	let t21 = iota(x0i);
	let t22 = ix_on(live, t21);
	let t23 = ld_u64(x0b as *const u8, t22, 80);
	x5 = i225409e879c226f2(l, lid0, live, t23);
	let t24 = addrs_w(x5, live);
	let t25 = ix_on(live, t21);
	let t26 = ld_u64(x0b as *const u8, t25, 80);
	let t27 = t26 + splat64(632u64);
	x6 = lda_u32(t27, live);
	let t28: R<2> = lo(x3);
	x7 = t28 & x6;
	let mut t29 = live;
	loop {
		let t30 = splat(if true { u32::MAX } else { 0 });
		t29 = t29 & t30;
		if !any(&t29) { break; }
		let t31: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t32: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t33 = cat_w(t31, t32);
		let t34 = x5 + t33;
		let t35: R<2>;
		let t36 = bits(&t29);
		if t36.count_ones() <= 2 {
			let t37 = words4(t34);
			let mut t38 = [0u32; 8];
			let mut t39 = t36;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as u64 as usize as *const u8);
				t38[j] = t40;
			}
			t35 = regs2(t38);
		} else {
			t35 = ib6e985dd9d3ad122(l, lid0, t29, t34);
		}
		x8 = t35;
		let t41 = Z2;
		let t42 = ceq_r(x8, t41);
		let t43 = t29 & t42;
		{
			let t44 = splat(0i32 as u32);
			res = bsl_r(t43, t44, res);
			live = live & !t43;
		}
		let t45 = t29 & live;
		if any(&t45) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t46 = t45;
			loop {
				let t47 = iota(x1i);
				let t48 = ix_on(t46, t47);
				let t49 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t48, 200);
				let t50 = splat(x10);
				let t51 = clt_r(t50, t49);
				let t52 = t51 & x9;
				t46 = t46 & t52;
				if !any(&t46) { break; }
				let t53 = ix_on(t46, t21);
				let t54 = ld_u64(x0b as *const u8, t53, 80);
				let t55 = splat(1u32);
				let t56 = x8 - t55;
				let t57: R<4>;
				let t58 = bits(&t46);
				if t58.count_ones() <= 2 {
					let t59 = words4(t54);
					let t60 = words2(t56);
					let mut t61 = [0u32; 16];
					let mut t62 = t58;
					while t62 != 0 {
						let j = t62.trailing_zeros() as usize;
						t62 &= t62 - 1;
						let t63 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t60[j], x10);
						let t64: u64 = t63 as u64;
						t61[j] = t64 as u32;
						t61[8 + j] = (t64 >> 32) as u32;
					}
					t57 = regs4(t61);
				} else {
					let t65 = splat(x10);
					t57 = i1c5ec8f209decd30(l, lid0, t46, t54, t56, t65);
				}
				let t66 = splat(x10);
				let t67 = i12dd8b8c50acfd93(l, lid0, t46, x1b, x1i, x2, t66);
				let t68 = eq64(t57, t67);
				x9 = bsl_r(t46, t68, x9);
				let t69 = t46 & live;
				let t70 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t71 = t45 & x9;
			if any(&t71) {
				let t72 = ix_on(t71, t21);
				let t73 = ld_u64(x0b as *const u8, t72, 80);
				let t74: R<2>;
				let t75 = bits(&t71);
				if t75.count_ones() <= 2 {
					let t76 = words4(t73);
					let t77 = words2(x7);
					let mut t78 = [0u32; 8];
					let mut t79 = t75;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i324276ec227befc0(l, lid0, splat(u32::MAX), ((t76[8 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
						t78[j] = t80 as u32;
					}
					t74 = regs2(t78);
				} else {
					t74 = i52b2d9e8950f5c65(l, lid0, t71, t73, x7);
				}
				res = bsl_r(t71, t74, res);
				live = live & !t71;
			}
		}
		let t81 = t29 & live;
		let t82 = splat(1u32);
		let t83 = x7 + t82;
		x7 = t83 & x6;
		t29 = t29 & live;
	}
	res
}

/// `wave_retract_write_inner`.
pub(super) unsafe fn i3154858da58d444f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x26: [R<4>; 16] = [Z4; 16];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x27: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24] = [Z2; 10];
	let [mut x25, mut x28] = [Z4; 2];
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
		x13 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x14 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		x15 = ic2857a3e659cefad(l, lid0, live, x11, x12, x10, x13, x14);
		let t11: R<2>;
		if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t12 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
			t11 = R(core::array::from_fn(|r| vld1q_u32((t12 as *const u32).add(4 * r))));
		} else {
			let mut t13 = Z2;
			if ((x10.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t14 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				let t15 = (8u32.wrapping_mul(4u32) as usize) * 1;
				t13 = ldj_u32(|j| t14.add(j * t15) as *const u8);
			} else {
				let t16: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
				let t17 = ix_on(live, t16);
				t13 = ld_u32(x12 as *const u8, t17, 1);
			}
			t11 = t13;
		}
		x16 = t11;
		let t18 = splat(4294967295u32);
		let t19 = ceq_r(x15, t18);
		let t20 = splat(268435455u32);
		let t21 = ceq_r(x16, t20);
		let t22 = t19 | t21;
		let t23 = live & t22;
		{
			live = live & !t23;
		}
		if any(&live) {
			let t24: R<2>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t25 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				t24 = R(core::array::from_fn(|r| vld1q_u32((t25 as *const u32).add(4 * r))));
			} else {
				let mut t26 = Z2;
				if ((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t27 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
					let t28 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t26 = ldj_u32(|j| t27.add(j * t28) as *const u8);
				} else {
					let t29: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t30 = ix_on(live, t29);
					t26 = ld_u32(x12 as *const u8, t30, 1);
				}
				t24 = t26;
			}
			x17 = t24;
			let t31: R<2>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t32 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				t31 = R(core::array::from_fn(|r| vld1q_u32((t32 as *const u32).add(4 * r))));
			} else {
				let mut t33 = Z2;
				if ((x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t34 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
					let t35 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t33 = ldj_u32(|j| t34.add(j * t35) as *const u8);
				} else {
					let t36: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t37 = ix_on(live, t36);
					t33 = ld_u32(x12 as *const u8, t37, 1);
				}
				t31 = t33;
			}
			x18 = t31;
			let t38 = splat64(x11 as usize as u64);
			x19 = iac98e9ce7091c25a(l, lid0, live, t38, x18, 2u32);
			let t39: R<2>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t40 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				t39 = R(core::array::from_fn(|r| vld1q_u32((t40 as *const u32).add(4 * r))));
			} else {
				let mut t41 = Z2;
				if ((x10.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t42 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
					let t43 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t41 = ldj_u32(|j| t42.add(j * t43) as *const u8);
				} else {
					let t44: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t45 = ix_on(live, t44);
					t41 = ld_u32(x12 as *const u8, t45, 1);
				}
				t39 = t41;
			}
			x20 = t39;
			let t46 = splat64(x11 as usize as u64);
			x21 = iac98e9ce7091c25a(l, lid0, live, t46, x18, 1u32);
			x22 = ib83cb564d102eddc(l, lid0, live, x17);
			x23 = ia7a2c4b5a3498501(l, lid0, live, x17);
			let t47 = splat(7u32);
			let t48 = ceq_r(x17, t47);
			let mut t49 = Z2;
			let t50 = live & t48;
			let t51 = live & !t48;
			if any(&t50) {
				let t52: R<2>;
				if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(6u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t50) {
					let t53 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(6u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
					t52 = R(core::array::from_fn(|r| vld1q_u32((t53 as *const u32).add(4 * r))));
				} else {
					let mut t54 = Z2;
					if ((x10.wrapping_mul(8u32).wrapping_add(6u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t50) {
						let t55 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(6u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
						let t56 = (8u32.wrapping_mul(4u32) as usize) * 1;
						t54 = ldj_u32(|j| t55.add(j * t56) as *const u8);
					} else {
						let t57: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(6u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
						let t58 = ix_on(t50, t57);
						t54 = ld_u32(x12 as *const u8, t58, 1);
					}
					t52 = t54;
				}
				t49 = bsl_r(t50, t52, t49);
			}
			{
				t49 = bsl_r(t51, x16, t49);
			}
			x24 = t49;
			let t59 = ceq_r(x24, t20);
			let t60 = live & t59;
			{
				live = live & !t60;
			}
			if any(&live) {
				let t61 = splat(2u32);
				let t62 = t61 + x15;
				let t63 = ix_on(live, t62);
				let t64 = arg1 as *const u32;
				let mut t65 = Z2;
				let t66 = words2(t63);
				t65 = ldj_u32(|j| t64.add(t66[j] as usize) as *const u8);
				let t67 = splat64(arg0 as usize as u64);
				x25 = i09ae6b003498f218(l, lid0, live, t67, t65);
				let t68 = addrs_w(x25, live);
				x27 = 0u32;
				let mut t69 = live;
				loop {
					let t70 = splat(x27);
					let t71 = clt_r(t70, x21);
					t69 = t69 & t71;
					if !any(&t69) { break; }
					let t72 = splat64(arg0 as usize as u64);
					let t73 = splat(x27);
					x28 = ia4c7ba2e38eb0621(l, lid0, t69, t72, x19, x20, t73);
					let t74 = splat(x27.wrapping_add(1u32));
					let t75 = clt_r(t74, x21);
					let t76 = t69 & t75;
					{
						let t77 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
						x26[t77] = bsl_w(t76, x28, x26[t77]);
					}
					let t78 = t69 & x22;
					{
						let t79 = bits(&t78);
						if t79.count_ones() <= 2 {
							let t80 = words4(x25);
							let t81 = words2(x16);
							let t82 = words4(x28);
							let mut t83 = t79;
							while t83 != 0 {
								let j = t83.trailing_zeros() as usize;
								t83 &= t83 - 1;
								ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t80[8 + j] as u64) << 32 | t80[j] as u64) as usize as *const u8, t81[j], x27, ((t82[8 + j] as u64) << 32 | t82[j] as u64) as i64);
							}
						} else {
							let t84 = splat(x27);
							i7c9459bd73b0d288(l, lid0, t78, x25, x16, t84, x28);
						}
					}
					let t85 = t69 & x23;
					if any(&t85) {
						let t86 = splat(x27.wrapping_add(1u32));
						let t87 = ceq_r(t86, x21);
						let mut t88 = Z4;
						let t89 = t85 & t87;
						let t90 = t85 & !t87;
						if any(&t89) {
							let t91: R<2>;
							if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t89) {
								let t92 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
								t91 = R(core::array::from_fn(|r| vld1q_u32((t92 as *const u32).add(4 * r))));
							} else {
								let mut t93 = Z2;
								if ((x10.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t89) {
									let t94 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
									let t95 = (8u32.wrapping_mul(4u32) as usize) * 1;
									t93 = ldj_u32(|j| t94.add(j * t95) as *const u8);
								} else {
									let t96: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
									let t97 = ix_on(t89, t96);
									t93 = ld_u32(x12 as *const u8, t97, 1);
								}
								t91 = t93;
							}
							let t98 = t18 - t91;
							let t99 = cat_w(lo(t98), Z2);
							t88 = bsl_w(t89, t99, t88);
						}
						{
							t88 = bsl_w(t90, x28, t88);
						}
						let t100 = bits(&t85);
						if t100.count_ones() <= 2 {
							let t101 = words4(x25);
							let t102 = words2(x24);
							let t103 = words4(t88);
							let mut t104 = t100;
							while t104 != 0 {
								let j = t104.trailing_zeros() as usize;
								t104 &= t104 - 1;
								ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t101[8 + j] as u64) << 32 | t101[j] as u64) as usize as *const u8, t102[j], x27, ((t103[8 + j] as u64) << 32 | t103[j] as u64) as i64);
							}
						} else {
							let t105 = splat(x27);
							i7c9459bd73b0d288(l, lid0, t85, x25, x24, t105, t88);
						}
					}
					let t106 = t69 & live;
					let t107 = x27;
					x27 = x27.wrapping_add(1u32);
				}
				let t108 = live & x22;
				{
					let t109 = splat((-1i32) as u32);
					ifdb3816370b19eb4(l, lid0, t108, x25, x16, t109);
				}
				let t110 = live & x23;
				{
					let t111 = splat(1i32 as u32);
					ifdb3816370b19eb4(l, lid0, t110, x25, x24, t111);
				}
				if ((x14) != (4u32)) {
					return;
				}
				let t112 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t113 = i3155d5f1660c1e67(l, lid0, live, arg1, x12, t112, 2u32, x13, x14);
				let t114 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t115 = splat(1u32);
				let t116 = x21 - t115;
				let t117: R<2> = R(core::array::from_fn(|r| vshlq_u32(x15[r], vdupq_n_s32((28u32 & 31) as i32))));
				let t118 = x24 + t115;
				let t119 = t117 | t118;
				let t120 = splat64(t114 as usize as u64);
				let t121 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				let t122 = t113.as_ptr();
				i5ac7798e9fea152e(l, lid0, live, arg0, x11, t122, t120, x15, &mut x26, t116, t121, t119);
				let mut t123 = Z2;
				let t124 = live & x23;
				let t125 = live & !x23;
				{
					let t126 = splat(4u32);
					t123 = bsl_r(t124, t126, t123);
				}
				{
					let t127 = splat(3u32);
					t123 = bsl_r(t125, t127, t123);
				}
				let t128: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
				let t129 = words2(t128);
				stj_u32(live, t123, |j| (x12 as *mut u8).add(t129[j] as usize * 1));
				let t130 = live & x23;
				{
					let t131: R<4>;
					let t132 = bits(&t130);
					if t132.count_ones() <= 2 {
						let mut t133 = [0u32; 16];
						let mut t134 = t132;
						while t134 != 0 {
							let j = t134.trailing_zeros() as usize;
							t134 &= t134 - 1;
							let t135 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t136: u64 = t135 as usize as u64;
							t133[j] = t136 as u32;
							t133[8 + j] = (t136 >> 32) as u32;
						}
						t131 = regs4(t133);
					} else {
						let t137 = if760e5411abc21d8(l, lid0, t130, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t131 = splat64(t137 as usize as u64);
					}
					let t138 = splat((x12.wrapping_add(360usize) as *const u32).read_unaligned());
					i2889758599c467db(l, lid0, t130, t131, t138, x15, x25, x24);
				}
			}
		}
	}
}

/// `fx_of`.
pub(super) unsafe fn i3155d5f1660c1e67(l: &Launch, lid0: u32, k: R<2>, arg1: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> [u8; 48] {
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_8: *const u8 = core::ptr::null();
	let mut x6_16: *const u8 = core::ptr::null();
	let mut x6_24: u32 = 0;
	let mut x6_28: u32 = 0;
	let mut x6_32: u32 = 0;
	let mut x6_36: u32 = 0;
	let mut x6_40: u32 = 0;
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: [u8; 48] = [0u8; 48];
	if !any(&live) { return res; }
	x6_0 = arg1;
	x6_8 = x1;
	x6_16 = x2;
	x6_24 = x3;
	x6_28 = x4;
	x6_32 = (x1.wrapping_add(352usize) as *const u32).read_unaligned();
	x6_36 = (x1.wrapping_add(364usize) as *const u32).read_unaligned();
	x6_40 = (x1.wrapping_add(368usize) as *const u32).read_unaligned();
	x6_44 = x5;
	let mut t0 = [0u8; 48];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0);
	(t0.as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x6_8);
	(t0.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x6_16);
	(t0.as_mut_ptr().add(24) as *mut u32).write_unaligned(x6_24);
	(t0.as_mut_ptr().add(28) as *mut u32).write_unaligned(x6_28);
	(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x6_32);
	(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x6_36);
	(t0.as_mut_ptr().add(40) as *mut u32).write_unaligned(x6_40);
	(t0.as_mut_ptr().add(44) as *mut u32).write_unaligned(x6_44);
	res = (t0.as_ptr() as *const [u8; 48]).read_unaligned();
	return res;
}

/// `atoms_find`.
pub(super) unsafe fn i321969ec677cac39(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<4>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i0770a6795668aa05(l, lid0, live, x0, 0u32);
	let t0 = i0770a6795668aa05(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = i0770a6795668aa05(l, lid0, live, x0, 48u32);
	x6 = ib161abb0e61ee47a(l, lid0, live, x0, 80u32, 8u32);
	let t1 = shr64(x2, 32u64 as u32);
	x7 = lo(t1);
	let t2: R<2> = lo(x2);
	let t3 = splat(x5);
	x8 = t2 & t3;
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = t4 & t5;
		if !any(&t4) { break; }
		let t6 = splat(8u32);
		let t7 = t6 * x8;
		let t8 = splat(x6);
		let t9 = t8 + t7;
		let t10 = ix_on(t4, t9);
		x9 = ld_u32(a0 as *const u8, t10, 1);
		let t11 = Z2;
		let t12 = ceq_r(x9, t11);
		let t13 = t4 & t12;
		{
			let t14 = splat(4294967295u32);
			res = bsl_r(t13, t14, res);
			live = live & !t13;
		}
		let t15 = t4 & live;
		if any(&t15) {
			let t16 = splat(1u32);
			x10 = x9 - t16;
			let t17 = t6 * x8;
			let t18 = splat(x6);
			let t19 = t18 + t17;
			let t20 = splat(4u32);
			let t21 = t19 + t20;
			let t22 = ix_on(t15, t21);
			let t23 = ld_u32(a0 as *const u8, t22, 1);
			let t24 = ceq_r(t23, x7);
			let t25 = splat(x3);
			let t26 = cge_r(x10, t25);
			let t27 = t24 & t26;
			let t28 = splat(x4);
			let t29 = clt_r(x10, t28);
			let t30 = t27 & t29;
			let t31 = t15 & t30;
			let mut t32: R<2> = t30;
			if any(&t31) {
				let t33 = splat(x3);
				let t34 = x10 - t33;
				let t35: R<2>;
				let t36 = bits(&t31);
				if t36.count_ones() <= 2 {
					let t37 = words2(t34);
					let mut t38 = [0u32; 8];
					let mut t39 = t36;
					while t39 != 0 {
						let j = t39.trailing_zeros() as usize;
						t39 &= t39 - 1;
						let t40 = i2bde88909a74ba64(l, lid0, splat(u32::MAX), x0, t37[j], x1);
						t38[j] = vgetq_lane_u32::<0>(t40[0]);
					}
					t35 = regs2(t38);
				} else {
					t35 = id2a5b9a33af8c319(l, lid0, t31, x0, t34, x1);
				}
				t32 = bsl_r(t31, t35, t32);
			}
			let t41 = t15 & t32;
			{
				res = bsl_r(t41, x10, res);
				live = live & !t41;
			}
		}
		let t42 = t4 & live;
		let t43 = splat(1u32);
		let t44 = x8 + t43;
		let t45 = splat(x5);
		x8 = t44 & t45;
		t4 = t4 & live;
	}
	res
}

/// `wv_chain_at`.
pub(super) unsafe fn i3235ebf0dfd9f4aa(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(488u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4u32);
	let t3 = t2 * x1;
	let t4 = t1 + t3;
	let t5: R<2> = lo(t4);
	let t6 = x0 + cat_w(t5, Z2);
	res = lda_u32(t6, live);
	return res;
}

/// `member_kills_n`.
pub(super) unsafe fn i3236d08c000a06c2(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t7, 80);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 80);
		let t11 = t8 - t10;
		t4 = bsl_r(t5, t11, t4);
	}
	if any(&t6) {
		let t12 = ix_on(t6, t0);
		let t13 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t12, 80);
		let t14: R<2>;
		let t15 = bits(&t6);
		if t15.count_ones() <= 2 {
			let t16 = words4(t13);
			let mut t17 = [0u32; 8];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i75e0822080ef6781(l, lid0, splat(u32::MAX), ((t16[8 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8);
				t17[j] = t19;
			}
			t14 = regs2(t17);
		} else {
			t14 = iab637e69ae2fad5d(l, lid0, t6, t13);
		}
		let t20 = ix_on(t6, t0);
		let t21 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 80);
		let t22: R<2>;
		let t23 = bits(&t6);
		if t23.count_ones() <= 2 {
			let t24 = words4(t21);
			let mut t25 = [0u32; 8];
			let mut t26 = t23;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8);
				t25[j] = t27;
			}
			t22 = regs2(t25);
		} else {
			t22 = ied1a1717c6a5b3c8(l, lid0, t6, t21);
		}
		let t28 = t14 - t22;
		t4 = bsl_r(t6, t28, t4);
	}
	res = t4;
	return res;
}

/// `runs_net_at`.
#[inline]
pub(super) unsafe fn i324276ec227befc0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	let t0 = ie4787f40faf932a0(l, lid0, live, x0);
	let t1 = icb00ca30815f117c(l, lid0, live, t0.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize));
	res = t1 as i32;
	return res;
}

/// `wv_put`.
pub(super) unsafe fn i3256699002eb6545(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>, x3: R<2>, x4: R<2>, x5: R<2>, x6: R<2>) {
	let mut x9: u32 = 0;
	let [mut x7, mut x8] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	x7 = i1b770397930c0f71(l, lid0, live, x0);
	let t0 = Z2;
	x8 = i3440cf059c1b5924(l, lid0, live, x2, x3, t0);
	x9 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x9);
		let t3 = clt_r(t2, x7);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let t4: R<2>;
		if ((x9) == (3u32)) {
			t4 = t0;
		} else {
			let t5: R<2>;
			let t6 = bits(&t1);
			if t6.count_ones() <= 2 {
				let t7 = words4(x0);
				let t8 = words2(x1);
				let mut t9 = [0u32; 8];
				let mut t10 = t6;
				while t10 != 0 {
					let j = t10.trailing_zeros() as usize;
					t10 &= t10 - 1;
					let t11 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], x9);
					t9[j] = t11;
				}
				t5 = regs2(t9);
			} else {
				let t12 = splat(x9);
				t5 = i3440cf059c1b5924(l, lid0, t1, x0, x1, t12);
			}
			let t13: R<2> = lo(t5);
			let t14 = x0 + cat_w(t13, Z2);
			t4 = lda_u32(t14, t1);
		}
		let t15 = splat(4u32.wrapping_mul(x9));
		let t16 = x8 + t15;
		let t17: R<2> = lo(t16);
		let t18 = x2 + cat_w(t17, Z2);
		sta_u32(t18, t1, t4);
		let t19 = t1 & live;
		let t20 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t21 = splat(2u32);
	let t22 = i3440cf059c1b5924(l, lid0, live, x0, x1, t21);
	let t23: R<2> = lo(t22);
	let t24 = x0 + cat_w(t23, Z2);
	let t25 = lda_u32(t24, live);
	let t26 = t25 * x4;
	let t27 = splat(8u32);
	let t28 = x8 + t27;
	let t29: R<2> = lo(t28);
	let t30 = x2 + cat_w(t29, Z2);
	sta_u32(t30, live, t26);
	let t31 = splat(4294967295u32);
	let t32 = cne_r(x5, t31);
	let t33 = live & t32;
	{
		let t34 = splat(4u32);
		let t35 = t34 + x5;
		let t36 = t34 * t35;
		let t37 = x8 + t36;
		let t38: R<2> = lo(t37);
		let t39 = x2 + cat_w(t38, Z2);
		sta_u32(t39, t33, x6);
	}
}

/// `wave_join_count_inner`.
pub(super) unsafe fn i3297e943737f3d9d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let [mut x13, mut x15] = [Z2; 2];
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
		let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = ib23290c7d4749a89(l, lid0, live, x11, t11, x12, x10, (arg2 as *const u32).read_unaligned(), 2u32);
		let t12 = splat(4294967295u32);
		let t13 = ceq_r(x13, t12);
		let t14 = live & t13;
		{
			live = live & !t14;
		}
		if any(&live) {
			let t15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = i3155d5f1660c1e67(l, lid0, live, arg1, t15, t16, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
			let t18 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t20 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = i3e0d539abb2f13c3(l, lid0, live, arg0, x11, t18, t19, t20, t21, t17.as_ptr(), x12, x10, x13, 2u32);
			let t22 = splat(536870912u32);
			let t23 = t22 | x15;
			let t24 = splat64(x12 as usize as u64);
			let t25 = splat(3u32);
			let t26 = i3440cf059c1b5924(l, lid0, live, t24, t0, t25);
			let t27 = words2(t26);
			stj_u32(live, t23, |j| (x12 as *mut u8).add(t27[j] as usize * 1));
		}
	}
}

/// `wave_gate_gate_items_n`.
#[inline]
pub(super) unsafe fn i32aadc4e87456110(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_xany`.
pub(super) unsafe fn i32c367498a140b78(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 88);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 88);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x1);
	x3 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x3, t6);
	let t8 = live & t7;
	{
		let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t8, t9, res);
		live = live & !t8;
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t10, 88);
		let t12 = ix_on(live, t0);
		let t13 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t12, 88);
		let t14 = ix_on(live, t0);
		let t15 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t14, 88);
		let t16: R<2>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let t18 = words4(t13);
			let t19 = words2(t15);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 2u32);
				t20[j] = t22;
			}
			t16 = regs2(t20);
		} else {
			let t23 = splat(2u32);
			t16 = i3440cf059c1b5924(l, lid0, live, t13, t15, t23);
		}
		let t24: R<2> = lo(t16);
		let t25 = t11 + cat_w(t24, Z2);
		let t26 = lda_u32(t25, live);
		let t27: R<2>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = words2(x3);
			let t30 = words2(t26);
			let mut t31 = [0u32; 8];
			let mut t32 = t28;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = i3603d14c3a3e6d86(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t29[j], x2, t30[j] as i32);
				t31[j] = t33;
			}
			t27 = regs2(t31);
		} else {
			let t34 = splat(x2);
			t27 = i8e04424586032415(l, lid0, live, x0b, x0i, x3, t34, t26);
		}
		x4 = t27;
		let t35 = ceq_r(x4, t6);
		let t36 = live & t35;
		{
			let t37 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t36, t37, res);
			live = live & !t36;
		}
		if any(&live) {
			let t38 = i014dc7fece4952c3(l, lid0, live, x0b, x0i, x1, x3, x4);
			x6 = i2f2a0da84605eed7(l, lid0, live, t38.as_ptr() as *const u8, 0u32);
			let mut t39 = live;
			loop {
				let t40 = cne_r(x6, t6);
				t39 = t39 & t40;
				if !any(&t39) { break; }
				let t41 = ia66453e7e44ba6e3(l, lid0, t39, x0b, x0i, x1, x3, x4, x6);
				let t42 = t39 & t41;
				{
					let t43 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t42, t43, res);
					live = live & !t42;
				}
				let t44 = t39 & live;
				x6 = i2f2a0da84605eed7(l, lid0, t44, t38.as_ptr() as *const u8, 0u32);
				t39 = t39 & live;
			}
			if any(&live) {
				let t45 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t45, res);
				live = live & !live;
			}
		}
	}
	res
}

