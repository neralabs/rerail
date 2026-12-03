//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `text_next`.
pub(super) unsafe fn i8085fc318a6d94b6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 40);
	let t3 = iota(x0i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t4, 40);
	let t6 = cge_r(t2, t5);
	let t7 = live & t6;
	{
		let t8 = Z2;
		res = bsl_r(t7, t8, res);
		live = live & !t7;
	}
	if any(&live) {
		let t9 = ix_on(live, t3);
		let t10 = ld_u64(x0b as *const u8, t9, 40);
		let t11 = ix_on(live, t0);
		let t12 = ld_u32(x1b as *const u8, t11, 40);
		let t13 = t12;
		let t14 = splat(1u32);
		let t15 = t12 + t14;
		let t16 = words2(t0);
		stj_u32(live, t15, |j| (x1b as *mut u8).add(t16[j] as usize * 40));
		let t17: R<2> = lo(t13);
		let t18 = t10 + cat_w(t17, Z2);
		x3 = lda_u8(t18, live);
		let t19 = ix_on(live, t3);
		let t20 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t19, 40);
		let t21: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t20[r])));
		let t22 = splat(92u32);
		let t23 = cne_r(x3, t22);
		let t24 = t21 | t23;
		let t25 = live & t24;
		if any(&t25) {
			let t26 = splat(128u32);
			let t27 = clt_r(x3, t26);
			let mut t28 = Z2;
			let t29 = t25 & t27;
			let t30 = t25 & !t27;
			{
				t28 = bsl_r(t29, t14, t28);
			}
			{
				let t31 = splat(224u32);
				let t32 = clt_r(x3, t31);
				let mut t33 = Z2;
				let t34 = t30 & t32;
				let t35 = t30 & !t32;
				{
					let t36 = splat(2u32);
					t33 = bsl_r(t34, t36, t33);
				}
				{
					let t37 = splat(240u32);
					let t38 = clt_r(x3, t37);
					let mut t39 = Z2;
					let t40 = t35 & t38;
					let t41 = t35 & !t38;
					{
						let t42 = splat(3u32);
						t39 = bsl_r(t40, t42, t39);
					}
					{
						let t43 = splat(4u32);
						t39 = bsl_r(t41, t43, t39);
					}
					t33 = bsl_r(t35, t39, t33);
				}
				t28 = bsl_r(t30, t33, t28);
			}
			x4 = t28;
			let t44 = iota(x2i);
			let t45 = words2(t44);
			stj_u32(t25, x3, |j| (x2b as *mut u8).add(t45[j] as usize * 40));
			x5 = 1u32;
			let mut t46 = t25;
			loop {
				let t47 = splat(x5);
				let t48 = clt_r(t47, x4);
				let t49 = ix_on(t46, t0);
				let t50 = ld_u32(x1b as *const u8, t49, 40);
				let t51 = ix_on(t46, t3);
				let t52 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t51, 40);
				let t53 = clt_r(t50, t52);
				let t54 = t48 & t53;
				t46 = t46 & t54;
				if !any(&t46) { break; }
				let t55 = ix_on(t46, t44);
				let t56 = ld_u32(x2b as *const u8, t55, 40);
				let t57 = ix_on(t46, t3);
				let t58 = ld_u64(x0b as *const u8, t57, 40);
				let t59 = ix_on(t46, t0);
				let t60 = ld_u32(x1b as *const u8, t59, 40);
				let t61 = t60;
				let t62 = t60 + t14;
				let t63 = words2(t0);
				stj_u32(t46, t62, |j| (x1b as *mut u8).add(t63[j] as usize * 40));
				let t64: R<2> = lo(t61);
				let t65 = t58 + cat_w(t64, Z2);
				let t66 = lda_u8(t65, t46);
				let t67: R<2> = R(core::array::from_fn(|r| vshlq_u32(t66[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t68 = t56 | t67;
				let t69 = words2(t44);
				stj_u32(t46, t68, |j| (x2b as *mut u8).add(t69[j] as usize * 40));
				let t70 = t46 & live;
				let t71 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t25, x4, res);
			live = live & !t25;
		}
		if any(&live) {
			let t72 = ix_on(live, t0);
			let t73 = ld_u32(x1b as *const u8, t72, 40);
			let t74 = ix_on(live, t3);
			let t75 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t74, 40);
			let t76 = cge_r(t73, t75);
			let t77 = live & t76;
			if any(&t77) {
				let t78: R<2>;
				let t79 = bits(&t77);
				if t79.count_ones() <= 2 {
					let mut t80 = [0u32; 8];
					let mut t81 = t79;
					while t81 != 0 {
						let j = t81.trailing_zeros() as usize;
						t81 &= t81 - 1;
						let t82 = iea4ea46c36fcc1b9(l, lid0, splat(u32::MAX), 92u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
						t80[j] = t82;
					}
					t78 = regs2(t80);
				} else {
					t78 = idba3517b20a6818b(l, lid0, t77, t22, x2b, x2i);
				}
				res = bsl_r(t77, t78, res);
				live = live & !t77;
			}
			if any(&live) {
				let t83 = ix_on(live, t3);
				let t84 = ld_u64(x0b as *const u8, t83, 40);
				let t85 = ix_on(live, t0);
				let t86 = ld_u32(x1b as *const u8, t85, 40);
				let t87 = t86;
				let t88 = t86 + t14;
				let t89 = words2(t0);
				stj_u32(live, t88, |j| (x1b as *mut u8).add(t89[j] as usize * 40));
				let t90: R<2> = lo(t87);
				let t91 = t84 + cat_w(t90, Z2);
				x6 = lda_u8(t91, live);
				let t92 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t93: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t92[r])));
				let t94: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t93[r])));
				let t95: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t94[r])));
				let t96: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t95[r])));
				let t97: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t96[r])));
				let t98: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t97[r])));
				let t99 = t98;
				't100: {
					let t101: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t99[r], Z))));
					if any(&t101) {
						let t102: R<2>;
						let t103 = bits(&t101);
						if t103.count_ones() <= 2 {
							let mut t104 = [0u32; 8];
							let mut t105 = t103;
							while t105 != 0 {
								let j = t105.trailing_zeros() as usize;
								t105 &= t105 - 1;
								let t106 = iea4ea46c36fcc1b9(l, lid0, splat(u32::MAX), 34u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t104[j] = t106;
							}
							t102 = regs2(t104);
						} else {
							let t107 = splat(34u32);
							t102 = idba3517b20a6818b(l, lid0, t101, t107, x2b, x2i);
						}
						res = bsl_r(t101, t102, res);
						live = live & !t101;
					}
					let t108: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t99[r], vdupq_n_u32(1)))));
					if any(&t108) {
						let t109: R<2>;
						let t110 = bits(&t108);
						if t110.count_ones() <= 2 {
							let mut t111 = [0u32; 8];
							let mut t112 = t110;
							while t112 != 0 {
								let j = t112.trailing_zeros() as usize;
								t112 &= t112 - 1;
								let t113 = iea4ea46c36fcc1b9(l, lid0, splat(u32::MAX), 92u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t111[j] = t113;
							}
							t109 = regs2(t111);
						} else {
							t109 = idba3517b20a6818b(l, lid0, t108, t22, x2b, x2i);
						}
						res = bsl_r(t108, t109, res);
						live = live & !t108;
					}
					let t114: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t99[r], vdupq_n_u32(2)))));
					if any(&t114) {
						let t115: R<2>;
						let t116 = bits(&t114);
						if t116.count_ones() <= 2 {
							let mut t117 = [0u32; 8];
							let mut t118 = t116;
							while t118 != 0 {
								let j = t118.trailing_zeros() as usize;
								t118 &= t118 - 1;
								let t119 = iea4ea46c36fcc1b9(l, lid0, splat(u32::MAX), 10u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t117[j] = t119;
							}
							t115 = regs2(t117);
						} else {
							let t120 = splat(10u32);
							t115 = idba3517b20a6818b(l, lid0, t114, t120, x2b, x2i);
						}
						res = bsl_r(t114, t115, res);
						live = live & !t114;
					}
					let t121: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t99[r], vdupq_n_u32(3)))));
					if any(&t121) {
						let t122: R<2>;
						let t123 = bits(&t121);
						if t123.count_ones() <= 2 {
							let mut t124 = [0u32; 8];
							let mut t125 = t123;
							while t125 != 0 {
								let j = t125.trailing_zeros() as usize;
								t125 &= t125 - 1;
								let t126 = iea4ea46c36fcc1b9(l, lid0, splat(u32::MAX), 9u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t124[j] = t126;
							}
							t122 = regs2(t124);
						} else {
							let t127 = splat(9u32);
							t122 = idba3517b20a6818b(l, lid0, t121, t127, x2b, x2i);
						}
						res = bsl_r(t121, t122, res);
						live = live & !t121;
					}
					let t128: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t99[r], vdupq_n_u32(4)))));
					if any(&t128) {
						let t129: R<2>;
						let t130 = bits(&t128);
						if t130.count_ones() <= 2 {
							let mut t131 = [0u32; 8];
							let mut t132 = t130;
							while t132 != 0 {
								let j = t132.trailing_zeros() as usize;
								t132 &= t132 - 1;
								let t133 = iea4ea46c36fcc1b9(l, lid0, splat(u32::MAX), 13u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t131[j] = t133;
							}
							t129 = regs2(t131);
						} else {
							let t134 = splat(13u32);
							t129 = idba3517b20a6818b(l, lid0, t128, t134, x2b, x2i);
						}
						res = bsl_r(t128, t129, res);
						live = live & !t128;
					}
					let t135: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t99[r], vdupq_n_u32(5)))));
					if any(&t135) {
						let t136: R<2>;
						let t137 = bits(&t135);
						if t137.count_ones() <= 2 {
							let mut t138 = [0u32; 8];
							let mut t139 = t137;
							while t139 != 0 {
								let j = t139.trailing_zeros() as usize;
								t139 &= t139 - 1;
								let t140 = i950209009d5215f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t138[j] = t140;
							}
							t136 = regs2(t138);
						} else {
							t136 = i2c3802fc8bd18872(l, lid0, t135, x0b, x0i, x1b, x1i);
						}
						x7 = bsl_r(t135, t136, x7);
						let t141 = splat(4294967295u32);
						let t142 = ceq_r(x7, t141);
						let mut t143 = Z2;
						let t144 = t135 & t142;
						let t145 = t135 & !t142;
						{
							t143 = bsl_r(t144, t141, t143);
						}
						if any(&t145) {
							let t146: R<2>;
							let t147 = bits(&t145);
							if t147.count_ones() <= 2 {
								let t148 = words2(x7);
								let mut t149 = [0u32; 8];
								let mut t150 = t147;
								while t150 != 0 {
									let j = t150.trailing_zeros() as usize;
									t150 &= t150 - 1;
									let t151 = iea4ea46c36fcc1b9(l, lid0, splat(u32::MAX), t148[j], (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
									t149[j] = t151;
								}
								t146 = regs2(t149);
							} else {
								t146 = idba3517b20a6818b(l, lid0, t145, x7, x2b, x2i);
							}
							t143 = bsl_r(t145, t146, t143);
						}
						res = bsl_r(t135, t143, res);
						live = live & !t135;
					}
					let t152: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t99[r], vdupq_n_u32(6)))));
					if any(&t152) {
						let t153 = ix_on(t152, t0);
						let t154 = ld_u32(x1b as *const u8, t153, 40);
						let t155 = t154;
						let t156 = t154 - t14;
						let t157 = words2(t0);
						stj_u32(t152, t156, |j| (x1b as *mut u8).add(t157[j] as usize * 40));
						let t158: R<2>;
						let t159 = bits(&t152);
						if t159.count_ones() <= 2 {
							let mut t160 = [0u32; 8];
							let mut t161 = t159;
							while t161 != 0 {
								let j = t161.trailing_zeros() as usize;
								t161 &= t161 - 1;
								let t162 = iea4ea46c36fcc1b9(l, lid0, splat(u32::MAX), 92u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t160[j] = t162;
							}
							t158 = regs2(t160);
						} else {
							t158 = idba3517b20a6818b(l, lid0, t152, t22, x2b, x2i);
						}
						res = bsl_r(t152, t158, res);
						live = live & !t152;
					}
				}
			}
		}
	}
	res
}

/// `sk_register`.
pub(super) unsafe fn i80c36ebfa4a2e5c8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u8 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u8 = 0;
	if !any(&live) { return res; }
	x2 = 32u32;
	't0: loop {
		if !(x2 > 0u32) { break; }
		if (((x0.wrapping_add(51536usize).wrapping_add(((((((x1).wrapping_mul(32u32)).wrapping_add(x2)).wrapping_sub(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) > (0u32)) {
			res = x2 as u8;
			return res;
		}
		let t1 = x2;
		x2 = x2.wrapping_sub(1u32);
	}
	res = 0u8;
	return res;
}

/// `probe_open`.
pub(super) unsafe fn i80cf90151b3a375e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) {
	let mut x2: u32 = 0;
	let mut x6: u32 = 0;
	let mut x9: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x4, mut x5, mut x10, mut x12, mut x13, mut x14, mut x19, mut x20, mut x21, mut x8_0, mut x8_4] = [Z2; 11];
	let [mut x3, mut x7, mut x11, mut x16, mut x18] = [Z4; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 200);
	let t3 = ief9a5e5d927dcf60(l, lid0, live, t2, x1);
	let t4 = words2(live);
	for j in 0..8 { if t4[j] != 0 { core::ptr::copy(((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(16u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 80); } }
	let t5 = words2(t0);
	stj_u32(live, x1, |j| (x0b.wrapping_add(140u64 as usize) as *mut u8).add(t5[j] as usize * 200));
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t7, 80);
	let t9 = words2(t0);
	stj_u32(live, t8, |j| (x0b.wrapping_add(144u64 as usize) as *mut u8).add(t9[j] as usize * 200));
	let t10 = ix_on(live, t6);
	let t11 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t10, 80);
	let t12 = words2(t0);
	stj_u32(live, t11, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t12[j] as usize * 200));
	let t13 = ix_on(live, t6);
	let t14 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t13, 80);
	let t15 = words2(t0);
	stj_u32(live, t14, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t15[j] as usize * 200));
	let t16 = splat(2u32);
	let t17 = words2(t0);
	stj_u32(live, t16, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t17[j] as usize * 200));
	let t18 = ix_on(live, t6);
	let t19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t18, 80);
	let t20 = ix_on(live, t6);
	let t21 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t20, 80);
	let t22 = ceq_r(t19, t21);
	let t23 = ix_on(live, t0);
	let t24 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t23, 200);
	let t25 = Z2;
	let t26 = ceq_r(t24, t25);
	let t27 = ix_on(live, t0);
	let t28 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t27, 200);
	let t29 = splat(4294967295u32);
	let t30 = ceq_r(t28, t29);
	let t31 = t26 & t30;
	let t32 = t22 | t31;
	let t33 = live & t32;
	{
		live = live & !t33;
	}
	if any(&live) {
		let t34 = ix_on(live, t6);
		let t35 = ld_u8((t3.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t34, 80);
		let t36 = tst_r(t35, t35);
		let t37 = live & t36;
		if any(&t37) {
			let t38 = ix_on(t37, t0);
			let t39 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t38, 200);
			let t40 = ceq_r(t39, t25);
			let t41 = t37 & t40;
			{
				live = live & !t41;
			}
			let t42 = t37 & live;
			if any(&t42) {
				let t43: R<2>;
				let t44 = bits(&t42);
				if t44.count_ones() <= 2 {
					let mut t45 = [0u32; 8];
					let mut t46 = t44;
					while t46 != 0 {
						let j = t46.trailing_zeros() as usize;
						t46 &= t46 - 1;
						let t47 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
						t45[j] = t47;
					}
					t43 = regs2(t45);
				} else {
					let t48: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
					let t49: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
					let t50 = cat_w(lo(t48), lo(t49));
					let t51 = splat64(x0b as usize as u64) + t50;
					let t52 = cat_w(lo(t51), hi(t51));
					t43 = icf0024cbfeca44f8(l, lid0, t42, t52, t25);
				}
				let t53 = splat(16u32);
				let t54 = clt_r(t43, t53);
				let mut t55 = Z4;
				let t56 = t42 & t54;
				let t57 = t42 & !t54;
				if any(&t56) {
					let t58 = ix_on(t56, t6);
					let t59 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t58, 80);
					let t60: R<2>;
					let t61 = bits(&t56);
					if t61.count_ones() <= 2 {
						let mut t62 = [0u32; 8];
						let mut t63 = t61;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							t62[j] = t64;
						}
						t60 = regs2(t62);
					} else {
						let t65: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
						let t66: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
						let t67 = cat_w(lo(t65), lo(t66));
						let t68 = splat64(x0b as usize as u64) + t67;
						let t69 = cat_w(lo(t68), hi(t68));
						t60 = icf0024cbfeca44f8(l, lid0, t56, t69, t25);
					}
					let t70 = splat(8u32);
					let t71 = t70 * t60;
					let t72 = splat(648u32);
					let t73 = t72 + t71;
					let t74: R<2> = lo(t73);
					let t75 = t59 + cat_w(t74, Z2);
					let t76 = lda_u64(t75, t56);
					t55 = bsl_w(t56, t76, t55);
				}
				{
					let t77 = splat64(0u64);
					t55 = bsl_w(t57, t77, t55);
				}
				x3 = t55;
				let t78 = eq64(x3, splat64(0u64));
				let t79 = t42 & t78;
				{
					live = live & !t79;
				}
				let t80 = t42 & live;
				if any(&t80) {
					let t81 = ix_on(t80, t6);
					let t82 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t81, 80);
					let t83 = t82 + splat64(632u64);
					x4 = lda_u32(t83, t80);
					let t84 = splat(3u32);
					let t85 = words2(t0);
					stj_u32(t80, t84, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t85[j] as usize * 200));
					let t86: R<4>;
					let t87 = bits(&t80);
					if t87.count_ones() <= 2 {
						let t88 = words4(x3);
						let t89 = words2(x4);
						let mut t90 = [0u32; 16];
						let mut t91 = t87;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							let t92 = ie86df168e04c778f(l, lid0, splat(u32::MAX), (t88[8 + j] as u64) << 32 | t88[j] as u64, t89[j]);
							let t93: u64 = t92;
							t90[j] = t93 as u32;
							t90[8 + j] = (t93 >> 32) as u32;
						}
						t86 = regs4(t90);
					} else {
						t86 = ib9319917d47ffa77(l, lid0, t80, x3, x4);
					}
					let t94 = words2(t0);
					stj_u64(t80, t86, |j| (x0b.wrapping_add(176u64 as usize) as *mut u8).add(t94[j] as usize * 200));
					let t95 = ix_on(t80, t6);
					let t96 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t95, 80);
					let t97: R<4>;
					let t98 = bits(&t80);
					if t98.count_ones() <= 2 {
						let mut t99 = [0u32; 16];
						let mut t100 = t98;
						while t100 != 0 {
							let j = t100.trailing_zeros() as usize;
							t100 &= t100 - 1;
							let t101 = i78b4390185000550(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							let t102: u64 = t101 as u64;
							t99[j] = t102 as u32;
							t99[8 + j] = (t102 >> 32) as u32;
						}
						t97 = regs4(t99);
					} else {
						let t103: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
						let t104: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
						let t105 = cat_w(lo(t103), lo(t104));
						let t106 = splat64(x0b as usize as u64) + t105;
						let t107 = cat_w(lo(t106), hi(t106));
						t97 = i95408792bd69b80d(l, lid0, t80, t107, 0u32);
					}
					let t108: R<2>;
					let t109 = bits(&t80);
					if t109.count_ones() <= 2 {
						let t110 = words4(t97);
						let t111 = words2(x4);
						let mut t112 = [0u32; 8];
						let mut t113 = t109;
						while t113 != 0 {
							let j = t113.trailing_zeros() as usize;
							t113 &= t113 - 1;
							let t114 = i0564154e4e0dd4d3(l, lid0, splat(u32::MAX), ((t110[8 + j] as u64) << 32 | t110[j] as u64) as i64, t111[j]);
							t112[j] = t114;
						}
						t108 = regs2(t112);
					} else {
						t108 = i6d69a71eb8b38c81(l, lid0, t80, t97, x4);
					}
					let t115 = splat(4u32);
					let t116 = t115 * t108;
					let t117: R<2> = lo(t116);
					let t118 = x3 + cat_w(t117, Z2);
					let t119 = t96 + t118;
					let t120 = lda_u32(t119, t80);
					let t121 = words2(t0);
					stj_u32(t80, t120, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t121[j] as usize * 200));
					let t122 = words2(t0);
					stj_u32(t80, t25, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t122[j] as usize * 200));
					live = live & !t80;
				}
			}
		}
		if any(&live) {
			let t123 = ix_on(live, t0);
			let t124 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t123, 200);
			let t125 = cne_r(t124, t25);
			let t126 = live & t125;
			let mut t127: R<2> = t125;
			if any(&t126) {
				let t128: R<2>;
				let t129 = bits(&t126);
				if t129.count_ones() <= 2 {
					let t130 = words2(x1);
					let mut t131 = [0u32; 8];
					let mut t132 = t129;
					while t132 != 0 {
						let j = t132.trailing_zeros() as usize;
						t132 &= t132 - 1;
						let t133 = i7bf205d91fe6e7c7(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t130[j]);
						t131[j] = if t133 { u32::MAX } else { 0 };
					}
					t128 = regs2(t131);
				} else {
					let t134: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
					let t135: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
					let t136 = cat_w(lo(t134), lo(t135));
					let t137 = splat64(x0b as usize as u64) + t136;
					let t138 = cat_w(lo(t137), hi(t137));
					t128 = ib029daa5f1c5d911(l, lid0, t126, t138, x1);
				}
				let t139 = !t128;
				t127 = bsl_r(t126, t139, t127);
			}
			let t140 = live & t127;
			if any(&t140) {
				let t141 = ix_on(t140, t0);
				let t142 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t141, 200);
				let t143 = words2(t0);
				stj_u32(t140, t142, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t143[j] as usize * 200));
				live = live & !t140;
			}
			if any(&live) {
				let t144: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
				let t145: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
				let t146 = cat_w(lo(t144), lo(t145));
				let t147 = splat64(x0b as usize as u64) + t146;
				let t148 = cat_w(lo(t147), hi(t147));
				let t149 = ibbedec37e491e990(l, lid0, live, t148, t3.as_ptr() as *const u8, 0u32);
				let t150 = live & t149;
				{
					live = live & !t150;
				}
				if any(&live) {
					let t151 = ix_on(live, t0);
					let t152 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t151, 200);
					let t153 = ceq_r(t152, t25);
					let t154 = live & t153;
					{
						live = live & !t154;
					}
					if any(&live) {
						x5 = t25;
						let mut t155 = live;
						loop {
							let t156 = ix_on(t155, t0);
							let t157 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t156, 200);
							let t158 = clt_r(x5, t157);
							let t159 = ix_on(t155, t6);
							let t160 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t159, 80);
							let t161 = clt_r(x5, t160);
							let t162 = t158 & t161;
							let t163 = t155 & t162;
							let mut t164: R<2> = t162;
							if any(&t163) {
								let t165 = ix_on(t163, t6);
								let t166 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t165, 80);
								let t167: R<2> = lo(x5);
								let t168 = t166 + cat_w(t167, Z2);
								let t169 = lda_u8(t168, t163);
								let t170: R<2>;
								let t171 = bits(&t163);
								if t171.count_ones() <= 2 {
									let t172 = words2(x5);
									let mut t173 = [0u32; 8];
									let mut t174 = t171;
									while t174 != 0 {
										let j = t174.trailing_zeros() as usize;
										t174 &= t174 - 1;
										let t175 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t172[j]);
										t173[j] = t175;
									}
									t170 = regs2(t173);
								} else {
									let t176: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
									let t177: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
									let t178 = cat_w(lo(t176), lo(t177));
									let t179 = splat64(x0b as usize as u64) + t178;
									let t180 = cat_w(lo(t179), hi(t179));
									t170 = icf0024cbfeca44f8(l, lid0, t163, t180, x5);
								}
								let t181 = ceq_r(t169, t170);
								t164 = bsl_r(t163, t181, t164);
							}
							t155 = t155 & t164;
							if !any(&t155) { break; }
							let t182 = x5;
							x5 = x5 - t155;
						}
						x6 = 0u32;
						let mut t183 = live;
						loop {
							let mut t184 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
							if (((x6) < (2u32))) {
								let t185 = ix_on(t183, t0);
								let t186 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t185, 200);
								t184 = clt_r(x5, t186);
							}
							t183 = t183 & t184;
							if !any(&t183) { break; }
							let mut t187 = Z2;
							let mut t188 = splat(if x6 == 1u32 { u32::MAX } else { 0 });
							if (((x6) == (1u32))) {
								let t189 = ix_on(t183, t0);
								let t190 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t189, 200);
								let t191 = splat(1u32);
								t188 = ceq_r(t190, t191);
							}
							let t192 = ix_on(t183, t6);
							let t193 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t192, 80);
							let t194 = ne64(t193, splat64(0u64));
							let t195 = t188 & t194;
							let t196 = ix_on(t183, t6);
							let t197 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t196, 80);
							let t198 = cne_r(t197, t16);
							let t199 = t195 & t198;
							let t200 = t183 & t199;
							if any(&t200) {
								let t201 = ix_on(t200, t6);
								let t202 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t201, 80);
								let t203: R<2>;
								let t204 = bits(&t200);
								if t204.count_ones() <= 2 {
									let mut t205 = [0u32; 8];
									let mut t206 = t204;
									while t206 != 0 {
										let j = t206.trailing_zeros() as usize;
										t206 &= t206 - 1;
										let t207 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
										t205[j] = t207;
									}
									t203 = regs2(t205);
								} else {
									let t208: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
									let t209: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
									let t210 = cat_w(lo(t208), lo(t209));
									let t211 = splat64(x0b as usize as u64) + t210;
									let t212 = cat_w(lo(t211), hi(t211));
									t203 = icf0024cbfeca44f8(l, lid0, t200, t212, t25);
								}
								let t213: R<4>;
								let t214 = bits(&t200);
								if t214.count_ones() <= 2 {
									let t215 = words4(t202);
									let t216 = words2(t203);
									let mut t217 = [0u32; 16];
									let mut t218 = t214;
									while t218 != 0 {
										let j = t218.trailing_zeros() as usize;
										t218 &= t218 - 1;
										let t219 = i628b15295eef7236(l, lid0, splat(u32::MAX), ((t215[8 + j] as u64) << 32 | t215[j] as u64) as usize as *const u8, t216[j]);
										let t220: u64 = t219 as usize as u64;
										t217[j] = t220 as u32;
										t217[8 + j] = (t220 >> 32) as u32;
									}
									t213 = regs4(t217);
								} else {
									t213 = i36d67f34075042e9(l, lid0, t200, t202, t203);
								}
								x7 = t213;
								let t221 = addrs_w(x7, t200);
								let t222 = ne64(x7, splat64(0u64));
								let t223 = t200 & t222;
								if any(&t223) {
									let t224: R<4>;
									let t225 = bits(&t223);
									if t225.count_ones() <= 2 {
										let mut t226 = [0u32; 16];
										let mut t227 = t225;
										while t227 != 0 {
											let j = t227.trailing_zeros() as usize;
											t227 &= t227 - 1;
											let t228 = i78b4390185000550(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
											let t229: u64 = t228 as u64;
											t226[j] = t229 as u32;
											t226[8 + j] = (t229 >> 32) as u32;
										}
										t224 = regs4(t226);
									} else {
										let t230: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
										let t231: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
										let t232 = cat_w(lo(t230), lo(t231));
										let t233 = splat64(x0b as usize as u64) + t232;
										let t234 = cat_w(lo(t233), hi(t233));
										t224 = i95408792bd69b80d(l, lid0, t223, t234, 0u32);
									}
									let t235 = i581794477f5ef7a3(l, lid0, t223, x7, t224);
									let t236 = ix_on(t223, t6);
									let t237 = ld_u32((t235.as_ptr() as *const u8) as *const u8, t236, 8);
									x8_0 = bsl_r(t223, t237, x8_0);
									let t238 = ix_on(t223, t6);
									let t239 = ld_u32((t235.as_ptr() as *const u8).wrapping_add(4) as *const u8, t238, 8);
									x8_4 = bsl_r(t223, t239, x8_4);
									let t240 = splat(5u32);
									let t241 = words2(t0);
									stj_u32(t223, t240, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t241[j] as usize * 200));
									let t242 = x7 + splat64(136u64);
									let t243: [usize; 8] = core::array::from_fn(|j| t221[j].wrapping_add(136u64 as u64 as usize));
									let t244 = ix_on(t223, t6);
									let t245 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t244, 80);
									let t246 = t242 - t245;
									let t247: u64 = 1i64 as u64;
									let t248 = splat(t247 as u32);
									let t249 = splat((t247 >> 32) as u32);
									let (mut t250xl, mut t250xh, mut t250yl, mut t250yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
									vst1q_u32(t250xl.as_mut_ptr().add(0), t246[0]); vst1q_u32(t250xh.as_mut_ptr().add(0), t246[2]); vst1q_u32(t250yl.as_mut_ptr().add(0), t248[0]); vst1q_u32(t250yh.as_mut_ptr().add(0), t249[0]);
									vst1q_u32(t250xl.as_mut_ptr().add(4), t246[1]); vst1q_u32(t250xh.as_mut_ptr().add(4), t246[3]); vst1q_u32(t250yl.as_mut_ptr().add(4), t248[1]); vst1q_u32(t250yh.as_mut_ptr().add(4), t249[1]);
									for j in 0..8 { let q = (((t250xh[j] as u64) << 32 | t250xl[j] as u64) as i64).checked_div(((t250yh[j] as u64) << 32 | t250yl[j] as u64) as i64).unwrap_or(0) as u64; t250xl[j] = q as u32; t250xh[j] = (q >> 32) as u32; }
									let t251: R<2> = R([vld1q_u32(t250xl.as_ptr().add(0)), vld1q_u32(t250xl.as_ptr().add(4))]);
									let t252: R<2> = R([vld1q_u32(t250xh.as_ptr().add(0)), vld1q_u32(t250xh.as_ptr().add(4))]);
									let t253 = cat_w(t251, t252);
									let t254: R<2> = lo(t253);
									let t255 = words2(t0);
									stj_u32(t223, t254, |j| (x0b.wrapping_add(168u64 as usize) as *mut u8).add(t255[j] as usize * 200));
									let t256 = words2(t0);
									stj_u32(t223, x8_0, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t256[j] as usize * 200));
									let t257 = words2(t0);
									stj_u32(t223, x8_4, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t257[j] as usize * 200));
									live = live & !t223;
								}
							}
							let t258: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t183[r], live[r]), t187[r])));
							if any(&t258) {
								x9 = 0u32;
								let t259: R<2>;
								let t260 = bits(&t258);
								if t260.count_ones() <= 2 {
									let mut t261 = [0u32; 8];
									let mut t262 = t260;
									while t262 != 0 {
										let j = t262.trailing_zeros() as usize;
										t262 &= t262 - 1;
										let t263: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t264 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), t263);
										t261[j] = t264;
									}
									t259 = regs2(t261);
								} else {
									t259 = if0d8b5b59f0be40f(l, lid0, t258, t3.as_ptr() as *const u8, 0u32);
								}
								x10 = t259;
								let mut t265 = t258;
								loop {
									let t266 = splat(x9);
									let t267 = clt_r(t266, x10);
									t265 = t265 & t267;
									if !any(&t265) { break; }
									let mut t268 = Z2;
									let t269: R<4>;
									let t270 = bits(&t265);
									if t270.count_ones() <= 2 {
										let mut t271 = [0u32; 16];
										let mut t272 = t270;
										while t272 != 0 {
											let j = t272.trailing_zeros() as usize;
											t272 &= t272 - 1;
											let t273: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t274 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), t273, x9);
											let t275: u64 = t274 as usize as u64;
											t271[j] = t275 as u32;
											t271[8 + j] = (t275 >> 32) as u32;
										}
										t269 = regs4(t271);
									} else {
										t269 = ia40b53429d39a233(l, lid0, t265, t3.as_ptr() as *const u8, 0u32, x9);
									}
									x11 = t269;
									let t276 = addrs_w(x11, t265);
									let t277 = x11 + splat64(0u64);
									let t278: [usize; 8] = core::array::from_fn(|j| t276[j].wrapping_add(0u64 as u64 as usize));
									x12 = ldj_u32(|j| (t278[j] as *const u8) as *const u8);
									let t279 = x11 + splat64(4u64);
									let t280: [usize; 8] = core::array::from_fn(|j| t276[j].wrapping_add(4u64 as u64 as usize));
									x13 = ldj_u32(|j| (t280[j] as *const u8) as *const u8);
									let t281: R<2>;
									if ((x6) == (0u32)) {
										let t282 = ceq_r(x13, t16);
										let t283 = ix_on(t265, t0);
										let t284 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t283, 200);
										let t285 = cge_r(x12, t284);
										let t286 = t282 & t285;
										t281 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t286[r])));
									} else {
										let t287 = ceq_r(x13, t25);
										let t288 = ix_on(t265, t0);
										let t289 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t288, 200);
										let t290 = ceq_r(x12, t289);
										let t291 = t287 & t290;
										t281 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t291[r])));
									}
									x14 = tst_r(t281, t281);
									x15 = 0u32;
									let mut t292 = t265;
									loop {
										let t293 = ix_on(t292, t0);
										let t294 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t293, 200);
										let t295 = splat(x15);
										let t296 = clt_r(t295, t294);
										let t297 = t296 & x14;
										t292 = t292 & t297;
										if !any(&t292) { break; }
										let t298: R<2>;
										let t299 = bits(&t292);
										if t299.count_ones() <= 2 {
											let t300 = words4(x11);
											let mut t301 = [0u32; 8];
											let mut t302 = t299;
											while t302 != 0 {
												let j = t302.trailing_zeros() as usize;
												t302 &= t302 - 1;
												let t303 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t300[8 + j] as u64) << 32 | t300[j] as u64) as usize as *const u8, x15);
												t301[j] = t303;
											}
											t298 = regs2(t301);
										} else {
											let t304 = splat(x15);
											t298 = ifb0d6a70d95b3f3a(l, lid0, t292, x11, t304);
										}
										let t305: R<2>;
										let t306 = bits(&t292);
										if t306.count_ones() <= 2 {
											let mut t307 = [0u32; 8];
											let mut t308 = t306;
											while t308 != 0 {
												let j = t308.trailing_zeros() as usize;
												t308 &= t308 - 1;
												let t309 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x15);
												t307[j] = t309;
											}
											t305 = regs2(t307);
										} else {
											let t310: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
											let t311: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
											let t312 = cat_w(lo(t310), lo(t311));
											let t313 = splat64(x0b as usize as u64) + t312;
											let t314 = cat_w(lo(t313), hi(t313));
											let t315 = splat(x15);
											t305 = icf0024cbfeca44f8(l, lid0, t292, t314, t315);
										}
										let t316 = ceq_r(t298, t305);
										x14 = bsl_r(t292, t316, x14);
										let t317 = t292 & live;
										let t318 = x15;
										x15 = x15.wrapping_add(1u32);
									}
									let t319 = !x14;
									let t320 = t265 & t319;
									if any(&t320) {
										t268 = t268 | t320;
									}
									let t321: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t265[r], live[r]), t268[r])));
									if any(&t321) {
										if ((x6) == (0u32)) {
											let t322 = splat(4u32);
											let t323 = words2(t0);
											stj_u32(t321, t322, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t323[j] as usize * 200));
											let t324: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
											let t325: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
											let t326 = cat_w(lo(t324), lo(t325));
											let t327 = splat64(x0b as usize as u64) + t326;
											let t328 = cat_w(lo(t327), hi(t327));
											ida57a639e58a41fc(l, lid0, t321, t328, x11);
											live = live & !t321;
										}
										let t329: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t321[r], live[r]), t268[r])));
										if any(&t329) {
											x16 = splat64(2611923443488327891u64);
											x17 = 0u32;
											let mut t330 = t329;
											loop {
												let t331 = ix_on(t330, t0);
												let t332 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t331, 200);
												let t333 = splat(x17);
												let t334 = clt_r(t333, t332);
												t330 = t330 & t334;
												if !any(&t330) { break; }
												let t335 = ix_on(t330, t6);
												let t336 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t335, 80);
												let t337: R<4>;
												let t338 = bits(&t330);
												if t338.count_ones() <= 2 {
													let mut t339 = [0u32; 16];
													let mut t340 = t338;
													while t340 != 0 {
														let j = t340.trailing_zeros() as usize;
														t340 &= t340 - 1;
														let t341 = i78b4390185000550(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x17);
														let t342: u64 = t341 as u64;
														t339[j] = t342 as u32;
														t339[8 + j] = (t342 >> 32) as u32;
													}
													t337 = regs4(t339);
												} else {
													let t343: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
													let t344: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
													let t345 = cat_w(lo(t343), lo(t344));
													let t346 = splat64(x0b as usize as u64) + t345;
													let t347 = cat_w(lo(t346), hi(t346));
													t337 = i95408792bd69b80d(l, lid0, t330, t347, x17);
												}
												let t348: R<4>;
												let t349 = bits(&t330);
												if t349.count_ones() <= 2 {
													let t350 = words4(t336);
													let t351 = words4(x16);
													let t352 = words4(t337);
													let mut t353 = [0u32; 16];
													let mut t354 = t349;
													while t354 != 0 {
														let j = t354.trailing_zeros() as usize;
														t354 &= t354 - 1;
														let t355 = i643aab572f1ef094(l, lid0, splat(u32::MAX), ((t350[8 + j] as u64) << 32 | t350[j] as u64) as usize as *const u8, 0u32, (t351[8 + j] as u64) << 32 | t351[j] as u64, (t352[8 + j] as u64) << 32 | t352[j] as u64);
														let t356: u64 = t355;
														t353[j] = t356 as u32;
														t353[8 + j] = (t356 >> 32) as u32;
													}
													t348 = regs4(t353);
												} else {
													t348 = icc0936314fd6ce59(l, lid0, t330, t336, 0u32, x16, t337);
												}
												x16 = bsl_w(t330, t348, x16);
												let t357 = t330 & live;
												let t358 = x17;
												x17 = x17.wrapping_add(1u32);
											}
											let t359 = ix_on(t329, t6);
											let t360 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t359, 80);
											let t361: R<4>;
											let t362 = bits(&t329);
											if t362.count_ones() <= 2 {
												let t363 = words4(t360);
												let t364 = words4(x16);
												let mut t365 = [0u32; 16];
												let mut t366 = t362;
												while t366 != 0 {
													let j = t366.trailing_zeros() as usize;
													t366 &= t366 - 1;
													let t367 = i3e811829acc2f529(l, lid0, splat(u32::MAX), ((t363[8 + j] as u64) << 32 | t363[j] as u64) as usize as *const u8, 0u32, x9, (t364[8 + j] as u64) << 32 | t364[j] as u64);
													let t368: u64 = t367;
													t365[j] = t368 as u32;
													t365[8 + j] = (t368 >> 32) as u32;
												}
												t361 = regs4(t365);
											} else {
												t361 = i121ee0d20bc50bf1(l, lid0, t329, t360, 0u32, x9, x16);
											}
											x18 = t361;
											let t369 = splat(1u32);
											let t370 = words2(t0);
											stj_u32(t329, t369, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t370[j] as usize * 200));
											let t371 = splat(x9);
											let t372 = words2(t0);
											stj_u32(t329, t371, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t372[j] as usize * 200));
											let t373 = shr64(x18, 32u64 as u32);
											let t374: R<2> = lo(t373);
											let t375 = words2(t0);
											stj_u32(t329, t374, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t375[j] as usize * 200));
											let t376 = ix_on(t329, t0);
											let t377 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t376, 200);
											let t378: R<2> = lo(x18);
											let t379 = t377 + t378;
											let t380 = words2(t0);
											stj_u32(t329, t379, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t380[j] as usize * 200));
											live = live & !t329;
										}
									}
									let t381 = t265 & live;
									let t382 = x9;
									x9 = x9.wrapping_add(1u32);
									t265 = t265 & live;
								}
							}
							let t383 = t183 & live;
							let t384 = x6;
							x6 = x6.wrapping_add(1u32);
							t183 = t183 & live;
						}
						if any(&live) {
							let t385 = ceq_r(x5, t25);
							let t386 = live & t385;
							{
								live = live & !t386;
							}
							if any(&live) {
								let t387 = ix_on(live, t6);
								x19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t387, 80);
								let t388 = ix_on(live, t6);
								x20 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t388, 80);
								let mut t389 = live;
								loop {
									let t390 = clt_r(x19, x20);
									t389 = t389 & t390;
									if !any(&t389) { break; }
									let t391 = x19 + x20;
									x21 = R(core::array::from_fn(|r| vshlq_u32(t391[r], vdupq_n_s32(-1))));
									let t392: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
									let t393: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
									let t394 = cat_w(lo(t392), lo(t393));
									let t395 = splat64(x0b as usize as u64) + t394;
									let t396 = cat_w(lo(t395), hi(t395));
									let t397 = i127c1a5a88677cf8(l, lid0, t389, t396, t3.as_ptr() as *const u8, 0u32, x21, x5);
									let t398 = splat(0i32 as u32);
									let t399: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t397[r]), vreinterpretq_s32_u32(t398[r]))));
									let t400 = t389 & t399;
									{
										let t401 = splat(1u32);
										let t402 = x21 + t401;
										x19 = bsl_r(t400, t402, x19);
									}
									let t403 = t389 & !t399;
									{
										x20 = bsl_r(t403, x21, x20);
									}
								}
								let t404 = words2(t0);
								stj_u32(live, t25, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t404[j] as usize * 200));
								let t405 = words2(t0);
								stj_u32(live, x5, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t405[j] as usize * 200));
								let t406 = words2(t0);
								stj_u32(live, x19, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t406[j] as usize * 200));
							}
						}
					}
				}
			}
		}
	}
}

/// `ranged_get`.
pub(super) unsafe fn i80d994ca27dbd6c7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let [mut x5, mut x6] = [Z2; 2];
	let [mut x3, mut x4, mut x7, mut x8] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = i1c43e472eaa43ec5(l, lid0, live, x0, t0, 4u32);
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = splat(24u32);
	let t5 = x2 * t4;
	let t6: R<2> = lo(t5);
	x3 = t3 + cat_w(t6, Z2);
	let t7 = addrs_w(x3, live);
	let t8 = splat(16u32);
	let t9 = i1c43e472eaa43ec5(l, lid0, live, x3, t8, 8u32);
	let t10: R<2> = lo(t9);
	x4 = x3 + cat_w(t10, Z2);
	let t11 = addrs_w(x4, live);
	x5 = R(core::array::from_fn(|r| vshlq_u32(x1[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
	let t12 = splat(4095u32);
	x6 = x1 & t12;
	let t13 = x3 + splat64(8u64);
	let t14: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(8u64 as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(1u32);
	let t17 = ceq_r(t15, t16);
	let t18 = live & t17;
	if any(&t18) {
		let t19 = splat(64u32);
		let t20 = x5 * t19;
		let t21: R<2> = lo(t20);
		let t22 = x4 + cat_w(t21, Z2);
		let t23: R<4>;
		let t24 = bits(&t18);
		if t24.count_ones() <= 2 {
			let t25 = words4(t22);
			let t26 = words2(x6);
			let mut t27 = [0u32; 16];
			let mut t28 = t24;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t25[8 + j] as u64) << 32 | t25[j] as u64) as u64 as usize as *const u8, t26[j]);
				let t30: u64 = t29 as u64;
				t27[j] = t30 as u32;
				t27[8 + j] = (t30 >> 32) as u32;
			}
			t23 = regs4(t27);
		} else {
			t23 = i9429ea1a8ac414d9(l, lid0, t18, t22, x6);
		}
		res = bsl_w(t18, t23, res);
		live = live & !t18;
	}
	if any(&live) {
		let t31 = splat(2u32);
		let t32 = t31 * x5;
		let t33 = splat(64u32);
		let t34 = t32 * t33;
		let t35: R<2> = lo(t34);
		let t36 = x4 + cat_w(t35, Z2);
		let t37: R<4>;
		let t38 = bits(&live);
		if t38.count_ones() <= 2 {
			let t39 = words4(t36);
			let t40 = words2(x6);
			let mut t41 = [0u32; 16];
			let mut t42 = t38;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as u64 as usize as *const u8, t40[j]);
				let t44: u64 = t43 as u64;
				t41[j] = t44 as u32;
				t41[8 + j] = (t44 >> 32) as u32;
			}
			t37 = regs4(t41);
		} else {
			t37 = i9429ea1a8ac414d9(l, lid0, live, t36, x6);
		}
		x7 = t37;
		let t45 = t31 * x5;
		let t46 = t45 + t16;
		let t47 = t46 * t33;
		let t48: R<2> = lo(t47);
		let t49 = x4 + cat_w(t48, Z2);
		let t50: R<4>;
		let t51 = bits(&live);
		if t51.count_ones() <= 2 {
			let t52 = words4(t49);
			let t53 = words2(x6);
			let mut t54 = [0u32; 16];
			let mut t55 = t51;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t52[8 + j] as u64) << 32 | t52[j] as u64) as u64 as usize as *const u8, t53[j]);
				let t57: u64 = t56 as u64;
				t54[j] = t57 as u32;
				t54[8 + j] = (t57 >> 32) as u32;
			}
			t50 = regs4(t54);
		} else {
			t50 = i9429ea1a8ac414d9(l, lid0, live, t49, x6);
		}
		x8 = t50;
		let t58 = x3 + splat64(4u64);
		let t59: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(4u64 as u64 as usize));
		let t60 = ldj_u32(|j| (t59[j] as *const u8) as *const u8);
		let t61: R<2> = lo(t60);
		let t62 = shlv64(x7, t61);
		let t63 = t62 | x8;
		res = bsl_w(live, t63, res);
		live = live & !live;
	}
	res
}

/// `st_col`.
#[inline]
pub(super) unsafe fn i810d499c41928af9(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x1))));
	return res;
}

/// `wv_flips`.
pub(super) unsafe fn i8134d7ec9cbf6042(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>, x4: i32) -> R<2> {
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 88);
	let t3 = i263e13c2604cb973(l, lid0, live, t2, x1);
	let t4 = !t3;
	let t5 = live & t4;
	{
		let t6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t5, t6, res);
		live = live & !t5;
	}
	if any(&live) {
		let t7 = ix_on(live, t0);
		let t8 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t7, 88);
		let t9: u32;
		if ((x4) > (0i32)) {
			t9 = 3u32;
		} else {
			t9 = 2u32;
		}
		let t10: R<2>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = words4(t8);
			let t13 = words2(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j], t9);
				t14[j] = t16;
			}
			t10 = regs2(t14);
		} else {
			t10 = iac98e9ce7091c25a(l, lid0, live, t8, x2, t9);
		}
		x5 = t10;
		let t17 = ix_on(live, t0);
		let t18 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t17, 88);
		let t19: u32;
		if ((x4) > (0i32)) {
			t19 = 2u32;
		} else {
			t19 = 3u32;
		}
		let t20: R<2>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = words4(t18);
			let t23 = words2(x2);
			let mut t24 = [0u32; 8];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j], t19);
				t24[j] = t26;
			}
			t20 = regs2(t24);
		} else {
			t20 = iac98e9ce7091c25a(l, lid0, live, t18, x2, t19);
		}
		x6 = t20;
		let t27 = i54a9f117491ac042(l, lid0, live, x0b, x0i, x1, x2, x5, x3, x6);
		let t28 = splat(4294967295u32);
		let t29 = ceq_r(t27, t28);
		let t30 = live & t29;
		let mut t31: R<2> = t29;
		if any(&t30) {
			let t32 = i54a9f117491ac042(l, lid0, t30, x0b, x0i, x1, x2, x5, x3, x5);
			let t33 = ceq_r(t32, x3);
			t31 = bsl_r(t30, t33, t31);
		}
		res = bsl_r(live, t31, res);
		live = live & !live;
	}
	res
}

/// `wv_given`.
pub(super) unsafe fn i813651afda0a3a43(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x7, mut x8] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 88);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 88);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x2);
	x3 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x3, t6);
	let t8 = live & !t7;
	let mut t9: R<2> = t7;
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t10, 88);
		let t12 = ix_on(t8, t0);
		let t13 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t12, 88);
		let t14 = ix_on(t8, t0);
		let t15 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t14, 88);
		let t16: R<2>;
		let t17 = bits(&t8);
		if t17.count_ones() <= 2 {
			let t18 = words4(t13);
			let t19 = words2(t15);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 1u32);
				t20[j] = t22;
			}
			t16 = regs2(t20);
		} else {
			let t23 = splat(1u32);
			t16 = i3440cf059c1b5924(l, lid0, t8, t13, t15, t23);
		}
		let t24: R<2> = lo(t16);
		let t25 = t11 + cat_w(t24, Z2);
		let t26 = lda_u32(t25, t8);
		let t27 = splat(8u32);
		let t28 = t27 * t26;
		let t29 = Z2;
		let t30 = t28 + t29;
		let t31 = splat(4u32);
		let t32 = t31 * t30;
		let t33 = splat(480u32);
		let t34 = t33 + t32;
		let t35 = ix_on(t8, t34);
		let t36 = ld_u32(x1 as *const u8, t35, 1);
		let t37 = cne_r(t36, x3);
		t9 = bsl_r(t8, t37, t9);
	}
	let t38 = live & !t9;
	let mut t39: R<2> = t9;
	if any(&t38) {
		let t40 = ix_on(t38, t0);
		let t41 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t40, 88);
		let t42 = ix_on(t38, t0);
		let t43 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t42, 88);
		let t44 = ix_on(t38, t0);
		let t45 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t44, 88);
		let t46: R<2>;
		let t47 = bits(&t38);
		if t47.count_ones() <= 2 {
			let t48 = words4(t43);
			let t49 = words2(t45);
			let mut t50 = [0u32; 8];
			let mut t51 = t47;
			while t51 != 0 {
				let j = t51.trailing_zeros() as usize;
				t51 &= t51 - 1;
				let t52 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], 1u32);
				t50[j] = t52;
			}
			t46 = regs2(t50);
		} else {
			let t53 = splat(1u32);
			t46 = i3440cf059c1b5924(l, lid0, t38, t43, t45, t53);
		}
		let t54: R<2> = lo(t46);
		let t55 = t41 + cat_w(t54, Z2);
		let t56 = lda_u32(t55, t38);
		let t57: R<2>;
		let t58 = bits(&t38);
		if t58.count_ones() <= 2 {
			let t59 = words2(t56);
			let mut t60 = [0u32; 8];
			let mut t61 = t58;
			while t61 != 0 {
				let j = t61.trailing_zeros() as usize;
				t61 &= t61 - 1;
				let t62: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
				let t63 = i20eabe5e36e4057b(l, lid0, splat(u32::MAX), t62, t59[j]);
				t60[j] = if t63 { u32::MAX } else { 0 };
			}
			t57 = regs2(t60);
		} else {
			t57 = id0152f30929451c8(l, lid0, t38, x0b.wrapping_add(40u64 as usize), x0i, t56);
		}
		let t64 = !t57;
		t39 = bsl_r(t38, t64, t39);
	}
	let t65 = live & t39;
	{
		let t66 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t65, t66, res);
		live = live & !t65;
	}
	if any(&live) {
		let t67 = ix_on(live, t0);
		let t68 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t67, 88);
		let t69: R<2>;
		let t70 = bits(&live);
		if t70.count_ones() <= 2 {
			let t71 = words4(t68);
			let t72 = words2(x3);
			let mut t73 = [0u32; 8];
			let mut t74 = t70;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t71[8 + j] as u64) << 32 | t71[j] as u64) as usize as *const u8, t72[j], 2u32);
				t73[j] = t75;
			}
			t69 = regs2(t73);
		} else {
			t69 = iac98e9ce7091c25a(l, lid0, live, t68, x3, 2u32);
		}
		x4 = t69;
		let t76 = ix_on(live, t0);
		let t77 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t76, 88);
		let t78 = ix_on(live, t0);
		let t79 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t78, 88);
		let t80 = ix_on(live, t0);
		let t81 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t80, 88);
		let t82: R<2>;
		let t83 = bits(&live);
		if t83.count_ones() <= 2 {
			let t84 = words4(t79);
			let t85 = words2(t81);
			let mut t86 = [0u32; 8];
			let mut t87 = t83;
			while t87 != 0 {
				let j = t87.trailing_zeros() as usize;
				t87 &= t87 - 1;
				let t88 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t84[8 + j] as u64) << 32 | t84[j] as u64) as usize as *const u8, t85[j], 4u32);
				t86[j] = t88;
			}
			t82 = regs2(t86);
		} else {
			let t89 = splat(4u32);
			t82 = i3440cf059c1b5924(l, lid0, live, t79, t81, t89);
		}
		let t90: R<2> = lo(t82);
		let t91 = t77 + cat_w(t90, Z2);
		x5 = lda_u32(t91, live);
		let t92 = ceq_r(x4, t6);
		let t93 = live & t92;
		{
			let t94 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t93, t94, res);
			live = live & !t93;
		}
		if any(&live) {
			x6 = 0u32;
			let mut t95 = live;
			loop {
				let t96 = ix_on(t95, t0);
				let t97 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t96, 88);
				let t98: R<2>;
				let t99 = bits(&t95);
				if t99.count_ones() <= 2 {
					let t100 = words4(t97);
					let t101 = words2(x2);
					let mut t102 = [0u32; 8];
					let mut t103 = t99;
					while t103 != 0 {
						let j = t103.trailing_zeros() as usize;
						t103 &= t103 - 1;
						let t104 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t100[8 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8, t101[j]);
						t102[j] = t104;
					}
					t98 = regs2(t102);
				} else {
					t98 = icbe997ebadc373c4(l, lid0, t95, t97, x2);
				}
				let t105 = splat(x6);
				let t106 = clt_r(t105, t98);
				t95 = t95 & t106;
				if !any(&t95) { break; }
				let t107: R<2>;
				let t108 = bits(&t95);
				if t108.count_ones() <= 2 {
					let t109 = words2(x2);
					let mut t110 = [0u32; 8];
					let mut t111 = t108;
					while t111 != 0 {
						let j = t111.trailing_zeros() as usize;
						t111 &= t111 - 1;
						let t112 = i810d499c41928af9(l, lid0, splat(u32::MAX), t109[j], x6);
						t110[j] = t112;
					}
					t107 = regs2(t110);
				} else {
					let t113 = splat(x6);
					t107 = ia1359a0fdae0f49b(l, lid0, t95, x2, t113);
				}
				x7 = t107;
				let t114 = ix_on(t95, t0);
				let t115 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t114, 88);
				let t116: R<2> = lo(x7);
				let t117 = t115 + cat_w(t116, Z2);
				x8 = lda_u32(t117, t95);
				let t118 = splat(3u32);
				let t119 = ceq_r(x8, t118);
				let t120 = t95 & t119;
				let mut t121: R<2> = t119;
				if any(&t120) {
					let t122 = ix_on(t120, t0);
					let t123 = ld_u64(x0b as *const u8, t122, 88);
					let t124 = ix_on(t120, t0);
					let t125 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t124, 88);
					let t126 = splat(x6);
					let t127 = i307cd8044ba18967(l, lid0, t120, t123, t125, x3, x4, x5, t126);
					let t128 = ix_on(t120, t0);
					let t129 = ld_u64(x0b as *const u8, t128, 88);
					let t130 = ix_on(t120, t0);
					let t131 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t130, 88);
					let t132 = ix_on(t120, t0);
					let t133 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t132, 88);
					let t134 = splat(4u32);
					let t135 = x7 + t134;
					let t136: R<2> = lo(t135);
					let t137 = t133 + cat_w(t136, Z2);
					let t138 = lda_u32(t137, t120);
					let t139: R<2> = R(core::array::from_fn(|r| vshlq_u32(t138[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
					let t140 = splat(255u32);
					let t141 = t139 & t140;
					let t142 = i307cd8044ba18967(l, lid0, t120, t129, t131, x3, x4, x5, t141);
					let t143 = ne64(t127, t142);
					t121 = bsl_r(t120, t143, t121);
				}
				let t144 = t95 & t121;
				{
					let t145 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t144, t145, res);
					live = live & !t144;
				}
				let t146 = t95 & live;
				if any(&t146) {
					let t147 = splat(4u32);
					let t148 = ceq_r(x8, t147);
					let t149 = splat(5u32);
					let t150 = ceq_r(x8, t149);
					let t151 = t148 | t150;
					let t152 = t146 & t151;
					let mut t153: R<2> = t151;
					if any(&t152) {
						let t154 = ix_on(t152, t0);
						let t155 = ld_u64(x0b as *const u8, t154, 88);
						let t156 = ix_on(t152, t0);
						let t157 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t156, 88);
						let t158 = splat(x6);
						let t159 = i307cd8044ba18967(l, lid0, t152, t155, t157, x3, x4, x5, t158);
						let t160 = ix_on(t152, t0);
						let t161 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t160, 88);
						let t162: R<4>;
						let t163 = bits(&t152);
						if t163.count_ones() <= 2 {
							let t164 = words4(t161);
							let t165 = words2(x7);
							let mut t166 = [0u32; 16];
							let mut t167 = t163;
							while t167 != 0 {
								let j = t167.trailing_zeros() as usize;
								t167 &= t167 - 1;
								let t168 = i9c44fd97a340ad79(l, lid0, splat(u32::MAX), ((t164[8 + j] as u64) << 32 | t164[j] as u64) as usize as *const u8, t165[j]);
								let t169: u64 = t168 as u64;
								t166[j] = t169 as u32;
								t166[8 + j] = (t169 >> 32) as u32;
							}
							t162 = regs4(t166);
						} else {
							t162 = i4cd05dd80ba711de(l, lid0, t152, t161, x7);
						}
						let t170 = ne64(t159, t162);
						t153 = bsl_r(t152, t170, t153);
					}
					let t171 = t146 & t153;
					{
						let t172 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t171, t172, res);
						live = live & !t171;
					}
				}
				let t173 = t95 & live;
				let t174 = x6;
				x6 = x6.wrapping_add(1u32);
				t95 = t95 & live;
			}
			if any(&live) {
				let t175 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t175, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `scan_gather`.
pub(super) unsafe fn i81449de98578a493(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: u32, x5: *const u8, x6: u32, x7: u32, arg8: *const u8) -> u64 {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x13, mut x14_0, mut x14_4] = [Z2; 3];
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x9 = 0u32;
	let t0 = splat(x4);
	x10 = ie582e0d07ffefe09(l, lid0, live, t0, x6, arg8);
	x11 = ie582e0d07ffefe09(l, lid0, live, x3, x6, arg8);
	loop {
		let mut t1: bool = x9 < x7;
		if t1 {
			t1 = x10 < x11;
		}
		if !t1 { break; }
		x12 = x6.wrapping_add(x10);
		let t2 = iota(x12);
		let t3 = clt_r(t2, x3);
		let t4 = live & t3;
		let mut t5: R<2> = t3;
		if any(&t4) {
			let t6: R<2>;
			let t7 = bits(&t4);
			if t7.count_ones() <= 2 {
				let t8 = words2(x2);
				let mut t9 = [0u32; 8];
				let mut t10 = t7;
				while t10 != 0 {
					let j = t10.trailing_zeros() as usize;
					t10 &= t10 - 1;
					let t11 = id24ae86ab81fe725(l, lid0, x0, x1, t8[j], x12.wrapping_add(j as u32));
					t9[j] = if t11 { u32::MAX } else { 0 };
				}
				t6 = regs2(t9);
			} else {
				t6 = icd652ada8d801c58(l, lid0, t4, x0, x1, x2, t2);
			}
			t5 = bsl_r(t4, t6, t5);
		}
		x13 = t5;
		let mut t12 = Z2;
		let t13 = live & x13;
		let t14 = live & !x13;
		{
			let t15 = splat(1u32);
			t12 = bsl_r(t13, t15, t12);
		}
		{
			let t16 = Z2;
			t12 = bsl_r(t14, t16, t12);
		}
		let t17 = i0f499d605d2cc203(l, lid0, live, t12, x6, x7, arg8);
		let t18 = iota(0u32);
		let t19 = ix_on(live, t18);
		x14_0 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t19, 8);
		let t20 = ix_on(live, t18);
		x14_4 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(4) as *const u8, t20, 8);
		let t21 = splat(x9);
		let t22 = t21 + x14_0;
		let t23 = splat(x7);
		let t24 = clt_r(t22, t23);
		let t25 = x13 & t24;
		let t26 = live & t25;
		{
			let t27 = splat(x9);
			let t28 = t27 + x14_0;
			let t29 = words2(t28);
			stj_u32(t26, t2, |j| (x5 as *mut u32).add(t29[j] as usize) as *mut u8);
		}
		let t30 = splat(x9);
		let t31 = t30 + x14_0;
		let t32 = splat(x7);
		let t33 = cge_r(t31, t32);
		let t34 = x13 & t33;
		let mut t35 = Z2;
		let t36 = live & t34;
		let t37 = live & !t34;
		{
			t35 = bsl_r(t36, t2, t35);
		}
		{
			let t38 = splat(4294967295u32);
			t35 = bsl_r(t37, t38, t35);
		}
		x15 = i2e0b654f51d69200(l, lid0, live, t35, x6, x7, arg8);
		let t39: u32;
		if ((x15) != (4294967295u32)) {
			t39 = x15;
		} else {
			let t40: u32;
			if (((x10).wrapping_add(x7)) < (x11)) {
				t40 = x10.wrapping_add(x7);
			} else {
				t40 = x11;
			}
			t39 = t40;
		}
		let t41 = splat(t39);
		x10 = ie582e0d07ffefe09(l, lid0, live, t41, x6, arg8);
		let t42 = splat(x9);
		let t43 = t42 + x14_4;
		let t44 = splat(x7);
		let t45 = clt_r(t43, t44);
		let mut t46 = Z2;
		let t47 = live & t45;
		let t48 = live & !t45;
		{
			let t49 = splat(x9);
			let t50 = t49 + x14_4;
			t46 = bsl_r(t47, t50, t46);
		}
		{
			let t51 = splat(x7);
			t46 = bsl_r(t48, t51, t46);
		}
		x9 = ie582e0d07ffefe09(l, lid0, live, t46, x6, arg8);
	}
	i07563fa947a53de0(l, lid0, live);
	res = (x10 as u64).wrapping_shl(32u64 as u32) | (x9 as u64);
	return res;
}

/// `ord_passes`.
pub(super) unsafe fn i81a1ec6efbb41758(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	x2 = 64u64;
	loop {
		if !(x2 < (x0 as u64)) { break; }
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
		x2 = x2.wrapping_mul(16u64);
	}
	res = x1;
	return res;
}

/// `member_kills_n`.
pub(super) unsafe fn i81b359a77dc94dac(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if a0 {
		t0 = a1.wrapping_sub(a2);
	} else {
		let t1 = i75e0822080ef6781(l, lid0, live, a3);
		let t2 = i155e2e3d3c310fd2(l, lid0, live, a3);
		t0 = t1.wrapping_sub(t2);
	}
	res = t0;
	return res;
}

/// `clif_f16_columns`.
#[inline]
pub(super) unsafe fn i81d4b4ae07135b6b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = iac9fa283c5a82b22(l, lid0, live, x0, x1, 20u32.wrapping_add(4u32.wrapping_mul(x2)));
	return res;
}

/// `runs_slot`.
#[inline]
pub(super) unsafe fn i82bd232b6bfb46f6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x0.wrapping_add(608usize) as *const u64).read_unaligned().wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `sk_hash`.
#[inline]
pub(super) unsafe fn i82d5e9f9a24ae36f(l: &Launch, lid0: u32, k: R<2>, x0: i64) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = i8e2182a05471c889(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x0 as u64);
	return res;
}

/// `runs_set`.
pub(super) unsafe fn i82f47eb9807485e2(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<4>) {
	let mut x4 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1 = t0 * x2;
	let t2 = splat(472u32);
	let t3 = t2 + t1;
	let t4: R<2> = lo(t3);
	let t5 = x0 + cat_w(t4, Z2);
	x4 = lda_u64(t5, live);
	let t6 = splat(376u32);
	let t7 = t6 + x2;
	let t8: R<2> = lo(t7);
	let t9 = x0 + cat_w(t8, Z2);
	let t10 = lda_u8(t9, live);
	let t11 = Z2;
	let t12 = cne_r(t10, t11);
	let t13 = t12 & live;
	if any(&t13) {
		let t14 = t0 * x1;
		let t15: R<2> = lo(t14);
		let t16 = x4 + cat_w(t15, Z2);
		let t17 = x0 + t16;
		sta_u64(t17, live, x3);
	} else {
		let t18: R<2> = lo(x3);
		let t19 = splat(4u32);
		let t20 = t19 * x1;
		let t21: R<2> = lo(t20);
		let t22 = x4 + cat_w(t21, Z2);
		let t23 = x0 + t22;
		sta_u32(t23, live, t18);
	}
}

/// `clif_t_hop`.
pub(super) unsafe fn i82fb0a6a0a57f8c2(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x2 + x3;
	let t1 = splat(1u32);
	let t2 = x2 + t1;
	let t3 = i5e81ecd502428075(l, lid0, live, t0, t2);
	let t4 = x1 + splat64((4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t5 = lda_u32(t4, live);
	let t6 = if09668606600aa7b(l, lid0, live, t3, t5);
	let t7 = x2 + t1;
	res = i5e81ecd502428075(l, lid0, live, t6, t7);
	return res;
}

/// `clif_f16_start`.
pub(super) unsafe fn i83c91bf0d058a1d6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8761ef5d4acfda15(l, lid0, live, x0, x1, x2);
	let t1 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = lda_u32(t1, live);
	res = if09668606600aa7b(l, lid0, live, t0, t2);
	return res;
}

/// `clif_f16_number`.
pub(super) unsafe fn i84342b91e35797ad(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t1 = i27659de0b5698625(l, lid0, live, x0, &mut (*x1), 0u32, t0);
	let t2 = splat(1023u32);
	let t3 = x2 & t2;
	let t4 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), t1, t3, 1u32);
	x3 = lo(t4);
	x4 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 76u32);
	let t5 = clt_r(x3, x4);
	let t6 = live & t5;
	{
		res = bsl_r(t6, x3, res);
		live = live & !t6;
	}
	if any(&live) {
		let t7 = ia506212ae8d56a3e(l, lid0, live, x0, &mut (*x1), 0u32, x2);
		x5 = lo(t7);
		let t8 = x3 - x4;
		let t9 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 80u32);
		let t10 = t8 * t9;
		let t11 = x4 + t10;
		let t12 = t11 + x5;
		res = bsl_r(live, t12, res);
		live = live & !live;
	}
	res
}

/// `own_get`.
pub(super) unsafe fn i843ae6d3a7f54909(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 184);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 184);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t9, 184);
		let t11 = splat(4u32);
		let t12 = t11 * x1;
		let t13 = t10 + t12;
		let t14: R<2> = lo(t13);
		let t15 = t8 + cat_w(t14, Z2);
		let t16 = lda_u32(t15, t5);
		let t17 = ib65330f6f2948d5c(l, lid0, t5, x0b.wrapping_add(32u64 as usize), x0i, t16, x2);
		t4 = bsl_w(t5, t17, t4);
	}
	if any(&t6) {
		let t18 = ix_on(t6, t0);
		let t19 = ld_u64(x0b as *const u8, t18, 184);
		let t20 = ix_on(t6, t0);
		let t21 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 184);
		let t22: R<4>;
		let t23 = bits(&t6);
		if t23.count_ones() <= 2 {
			let t24 = words4(t19);
			let t25 = words2(t21);
			let t26 = words2(x1);
			let t27 = words2(x2);
			let mut t28 = [0u32; 16];
			let mut t29 = t23;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i2a7d88ba22bba310(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], t26[j], t27[j]);
				t28[j] = vgetq_lane_u32::<0>(t30[0]);
				t28[8 + j] = vgetq_lane_u32::<0>(t30[2]);
			}
			t22 = regs4(t28);
		} else {
			t22 = i947fcedc5fa78b41(l, lid0, t6, t19, t21, x1, x2);
		}
		t4 = bsl_w(t6, t22, t4);
	}
	res = t4;
	return res;
}

/// `enc_first_field`.
#[inline]
pub(super) unsafe fn i84708bc6268f454b(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (x0 as u64).wrapping_mul(64u64).checked_div(x1 as u64).unwrap_or(0) as u32;
	return res;
}

/// `own_of`.
pub(super) unsafe fn i84a6dbccb467aa3f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> [u8; 72] {
    let a0: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x2 = [0u8; 72];
	let mut live = k;
	let mut res: [u8; 72] = [0u8; 72];
	if !any(&live) { return res; }
	((x2.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x1);
	let t0 = id485d043f084d5f2(l, lid0, live, 560u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x1.wrapping_add((t0 as u64) as usize));
	((x2.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut u32).write_unaligned((x1.wrapping_add(336usize) as *const u64).read_unaligned() as u32);
	let t1 = i8011cc25480912c7(l, lid0, live, x1, a0);
	((x2.as_mut_ptr() as *const u8).wrapping_add(20usize) as *mut u32).write_unaligned((t1.as_ptr().wrapping_add(60usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut bool).write_unaligned((a1.wrapping_add(12usize) as *const u32).read_unaligned() != 0u32);
	if any(&live) { core::ptr::copy(x0, (x2.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut u8, 40); }
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 72]).read_unaligned();
	return res;
}

/// `text_it`.
pub(super) unsafe fn i84e508317d5a7390(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> [[u8; 40]; 8] {
	let mut x1_28: u32 = 0;
	let mut x1_32: u32 = 0;
	let mut x1_36: u32 = 0;
	let [mut x1_0, mut x1_4, mut x1_8, mut x1_12, mut x1_16, mut x1_20, mut x1_24] = [Z2; 7];
	let mut live = k;
	let mut res: [[u8; 40]; 8] = [[0u8; 40]; 8];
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
	x1_24 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 32);
	x1_28 = 0u32;
	x1_32 = 0u32;
	x1_36 = 0u32;
	let mut t8 = [[0u8; 40]; 8];
	let t9 = words2(x1_0);
	let t10 = words2(x1_4);
	let t11 = words2(x1_8);
	let t12 = words2(x1_12);
	let t13 = words2(x1_16);
	let t14 = words2(x1_20);
	let t15 = words2(x1_24);
	for j in 0..8 { (t8[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t9[j]); (t8[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t10[j]); (t8[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t11[j]); (t8[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t12[j]); (t8[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t13[j]); (t8[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t14[j]); (t8[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t15[j]); (t8[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x1_28); (t8[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x1_32); (t8[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x1_36); }
	for j in 0..8 { { res[j] = (((t8.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `atoms_end`.
pub(super) unsafe fn i85189773dee835a0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ib161abb0e61ee47a(l, lid0, live, x0, 64u32, 8u32);
	let t1 = splat(8u32);
	let t2 = t1 * x1;
	let t3 = splat(t0);
	let t4 = t3 + t2;
	let t5 = ix_on(live, t4);
	res = ld_u32(a0 as *const u8, t5, 1);
	return res;
}

/// `desc_row`.
pub(super) unsafe fn i851c09288cf0ff52(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let [mut x2, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	x4 = Z2;
	x5 = x2;
	loop {
		let t4 = clt_r(x4, x5);
		let t5 = t4 & live;
		if !any(&t5) { break; }
		let t6 = x4 + x5;
		x6 = R(core::array::from_fn(|r| vshlq_u32(t6[r], vdupq_n_s32(-1))));
		let t7: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x6[r])));
		let t8: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x6[r])));
		let t9 = cat_w(t7, t8);
		let t10 = x3 + t9;
		let t11 = lda_u32(t10, live);
		let t12 = clt_r(t11, x1);
		let t13 = t12 & live;
		if any(&t13) {
			let t14 = splat(1u32);
			x4 = x6 + t14;
		} else {
			x5 = x6;
		}
	}
	let t15 = clt_r(x4, x2);
	let t16: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r])));
	let t17: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r])));
	let t18 = cat_w(t16, t17);
	let t19 = x3 + t18;
	let t20 = lda_u32(t19, live);
	let t21 = ceq_r(t20, x1);
	let t22 = t15 & t21;
	let mut t23 = Z4;
	let t24 = live & t22;
	let t25 = live & !t22;
	{
		let t26: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r])));
		let t27: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r])));
		let t28 = cat_w(t26, t27);
		let t29 = x3 + t28;
		t23 = bsl_w(t24, t29, t23);
	}
	{
		let t30 = splat64(0u64);
		t23 = bsl_w(t25, t30, t23);
	}
	res = t23;
	return res;
}

/// `semi_row`.
pub(super) unsafe fn i85328647280a723d(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg2: *const u8, x2: bool, x3: R<2>, x4: &mut R<2>) -> R<2> {
	let mut x7: bool = false;
	let mut x5_0: u32 = 0;
	let mut x6_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x6_4: u32 = 0;
	let [mut x8, mut x9, mut x11, mut x12] = [Z2; 4];
	let mut x10 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i53473e6930dfeb65(l, lid0, live, arg2);
	x5_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x5_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	let t1 = ie0aca342e0e9e438(l, lid0, live, arg2);
	x6_0 = (t1.as_ptr() as *const u32).read_unaligned();
	x6_4 = (t1.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x7 = (arg2.wrapping_add(48usize) as *const u32).read_unaligned() != 0u32;
	let t2 = splat64(arg0 as usize as u64);
	let t3 = splat(x5_0);
	x8 = i3a6737fe9119ad83(l, lid0, live, t2, t3, x3);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat(x5_4);
	x9 = i3a6737fe9119ad83(l, lid0, live, t4, t5, x3);
	let t6 = !x9;
	let t7 = x8 & t6;
	let t8 = live & t7;
	if any(&t8) {
		let t9 = splat(x5_0);
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(t8, t9, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
		let mut t10 = splat(if !x2 { u32::MAX } else { 0 });
		if !(!(x2)) {
			let t11 = splat64(arg0 as usize as u64);
			let t12 = splat(x5_0);
			let t13 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
			let t14 = if08e35f1cfba5c48(l, lid0, t8, t11, t12, x3, t13);
			let t15 = if97b51ead512f521(l, lid0, t8, arg0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t14);
			let t16: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t15[r])));
			let t17 = splat((x7 as i32) as u32);
			t10 = cne_r(t16, t17);
		}
		let mut t18 = Z2;
		let t19 = t8 & t10;
		let t20 = t8 & !t10;
		{
			let t21 = splat((-1i32) as u32);
			t18 = bsl_r(t19, t21, t18);
		}
		{
			let t22 = splat(0i32 as u32);
			t18 = bsl_r(t20, t22, t18);
		}
		res = bsl_r(t8, t18, res);
		live = live & !t8;
	}
	if any(&live) {
		let t23 = !x8;
		let t24 = x9 & t23;
		let t25 = live & t24;
		if any(&t25) {
			let t26 = splat(x5_4);
			(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(t25, t26, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
			let mut t27 = splat(if !x2 { u32::MAX } else { 0 });
			if !(!(x2)) {
				let t28 = splat64(arg0 as usize as u64);
				let t29 = splat(x5_4);
				let t30 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				let t31 = if08e35f1cfba5c48(l, lid0, t25, t28, t29, x3, t30);
				let t32 = if97b51ead512f521(l, lid0, t25, arg0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), t31);
				let t33: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t32[r])));
				let t34 = splat((x7 as i32) as u32);
				t27 = cne_r(t33, t34);
			}
			let mut t35 = Z2;
			let t36 = t25 & t27;
			let t37 = t25 & !t27;
			{
				let t38 = splat(1i32 as u32);
				t35 = bsl_r(t36, t38, t35);
			}
			{
				let t39 = splat(0i32 as u32);
				t35 = bsl_r(t37, t39, t35);
			}
			res = bsl_r(t25, t35, res);
			live = live & !t25;
		}
		if any(&live) {
			let t40 = !x8;
			let t41 = splat(if !x2 { u32::MAX } else { 0 });
			let t42 = t40 | t41;
			let t43 = live & t42;
			{
				let t44 = splat(0i32 as u32);
				res = bsl_r(t43, t44, res);
				live = live & !t43;
			}
			if any(&live) {
				let t45 = splat(x5_4);
				(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = bsl_r(live, t45, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0]);
				let t46 = splat64(arg0 as usize as u64);
				let t47 = splat(x5_4);
				let t48 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
				x10 = if08e35f1cfba5c48(l, lid0, live, t46, t47, x3, t48);
				x11 = if97b51ead512f521(l, lid0, live, arg0, x6_0, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				x12 = if97b51ead512f521(l, lid0, live, arg0, x6_4, (arg2.wrapping_add(44usize) as *const u32).read_unaligned(), x10);
				let t49: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x12[r])));
				let t50: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x11[r])));
				let t51 = ceq_r(t49, t50);
				let t52 = live & t51;
				{
					let t53 = splat(0i32 as u32);
					res = bsl_r(t52, t53, res);
					live = live & !t52;
				}
				if any(&live) {
					let t54: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x12[r])));
					let t55 = splat((x7 as i32) as u32);
					let t56 = cne_r(t54, t55);
					let mut t57 = Z2;
					let t58 = live & t56;
					let t59 = live & !t56;
					{
						let t60 = splat(1i32 as u32);
						t57 = bsl_r(t58, t60, t57);
					}
					{
						let t61 = splat((-1i32) as u32);
						t57 = bsl_r(t59, t61, t57);
					}
					res = bsl_r(live, t57, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `phase_segments`.
pub(super) unsafe fn i8537b6efffc18ed5(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32) {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t3, 64);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t5, 64);
	x3 = ic7aab19cdb1ec431(l, lid0, live, t2, 12u32, t4, t6);
	let t7 = iota(x2);
	let t8 = Z2;
	let t9 = cgt_r(t7, t8);
	let t10 = live & t9;
	let mut t11: R<2> = t9;
	if any(&t10) {
		let t12 = ix_on(t10, t0);
		let t13 = ld_u64(x1b as *const u8, t12, 64);
		let t14: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_sub(1u32).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
		let t15 = x3 + t14;
		let t16: R<2> = lo(t15);
		let t17 = t13 + cat_w(t16, Z2);
		let t18 = lda_u32(t17, t10);
		let t19 = ix_on(t10, t0);
		let t20 = ld_u64(x1b as *const u8, t19, 64);
		let t21: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
		let t22 = x3 + t21;
		let t23: R<2> = lo(t22);
		let t24 = t20 + cat_w(t23, Z2);
		let t25 = lda_u32(t24, t10);
		let t26 = ia893995ad5e9f059(l, lid0, t10, x0b, x0i, t18, t25);
		let t27 = splat(0i32 as u32);
		let t28 = ceq_r(t26, t27);
		t11 = bsl_r(t10, t28, t11);
	}
	let t29 = live & t11;
	if any(&t29) {
		let t30 = ix_on(t29, t0);
		let t31 = ld_u64(x1b as *const u8, t30, 64);
		let t32 = ix_on(t29, t0);
		let t33 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t32, 64);
		let t34: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
		let t35 = t33 + t34;
		let t36: R<2> = lo(t35);
		let t37 = t31 + cat_w(t36, Z2);
		let t38 = splat(0i32 as u32);
		sta_u32(t37, t29, t38);
		live = live & !t29;
	}
	if any(&live) {
		let t39 = splat(0i32 as u32);
		x4 = t39;
		x5 = x2;
		let mut t40 = live;
		loop {
			let t41 = iota(x0i);
			let t42 = ix_on(t40, t41);
			let t43 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t42, 40);
			let t44 = iota(x5);
			let t45 = clt_r(t44, t43);
			let t46 = t40 & t45;
			let mut t47: R<2> = t45;
			if any(&t46) {
				let t48 = ceq_r(t44, t7);
				let t49 = t46 & !t48;
				let mut t50: R<2> = t48;
				if any(&t49) {
					let t51 = ix_on(t49, t0);
					let t52 = ld_u64(x1b as *const u8, t51, 64);
					let t53: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
					let t54 = x3 + t53;
					let t55: R<2> = lo(t54);
					let t56 = t52 + cat_w(t55, Z2);
					let t57 = lda_u32(t56, t49);
					let t58 = ix_on(t49, t0);
					let t59 = ld_u64(x1b as *const u8, t58, 64);
					let t60: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
					let t61 = x3 + t60;
					let t62: R<2> = lo(t61);
					let t63 = t59 + cat_w(t62, Z2);
					let t64 = lda_u32(t63, t49);
					let t65 = ia893995ad5e9f059(l, lid0, t49, x0b, x0i, t57, t64);
					let t66 = ceq_r(t65, t39);
					t50 = bsl_r(t49, t66, t50);
				}
				t47 = bsl_r(t46, t50, t47);
			}
			t40 = t40 & t47;
			if !any(&t40) { break; }
			let t67 = ix_on(t40, t0);
			let t68 = ld_u64(x1b as *const u8, t67, 64);
			let t69: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t70 = x3 + t69;
			let t71: R<2> = lo(t70);
			let t72 = t68 + cat_w(t71, Z2);
			let t73 = lda_u32(t72, t40);
			let t74: R<2>;
			let t75 = bits(&t40);
			if t75.count_ones() <= 2 {
				let t76 = words2(t73);
				let mut t77 = [0u32; 8];
				let mut t78 = t75;
				while t78 != 0 {
					let j = t78.trailing_zeros() as usize;
					t78 &= t78 - 1;
					let t79 = i62c9fa80473e30d6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)), t76[j]);
					t77[j] = vgetq_lane_u32::<0>(t79[0]);
				}
				t74 = regs2(t77);
			} else {
				t74 = ief14ea44ae8deec8(l, lid0, t40, x0b, x0i, t73);
			}
			let t80 = x4 + t74;
			x4 = bsl_r(t40, t80, x4);
			let t81 = t40 & live;
			x5 = x5.wrapping_add(1u32);
		}
		let t82 = splat((-1i32) as u32);
		let t83: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t82[r]))));
		let t84 = splat(1i32 as u32);
		let t85: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t84[r]))));
		let t86 = t83 | t85;
		let t87 = live & t86;
		if any(&t87) {
			i146bee5e3689b34e(l, lid0, t87, x1b, x1i, 1u32);
		}
		let t88 = splat((-1i32) as u32);
		let t89: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t88[r]))));
		let mut t90 = Z2;
		let t91 = live & t89;
		let t92 = live & !t89;
		{
			let t93 = splat((-1i32) as u32);
			t90 = bsl_r(t91, t93, t90);
		}
		{
			let t94: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t84[r]))));
			let mut t95 = Z2;
			let t96 = t92 & t94;
			let t97 = t92 & !t94;
			{
				t95 = bsl_r(t96, t84, t95);
			}
			{
				t95 = bsl_r(t97, x4, t95);
			}
			t90 = bsl_r(t92, t95, t90);
		}
		let t98 = ix_on(live, t0);
		let t99 = ld_u64(x1b as *const u8, t98, 64);
		let t100 = ix_on(live, t0);
		let t101 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t100, 64);
		let t102: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
		let t103 = t101 + t102;
		let t104: R<2> = lo(t103);
		let t105 = t99 + cat_w(t104, Z2);
		sta_u32(t105, live, t90);
	}
}

/// `ic_get`.
pub(super) unsafe fn i858d8ff0e83197a8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i64 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: i64 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: *const u8 = core::ptr::null();
	let mut x11: u32 = 0;
	let mut x12: u64 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u32 = 0;
	let mut x16: u64 = 0;
	let mut x17: u64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(0usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(4usize) as *const u32).read_unaligned();
	x4 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	x5 = (x0.wrapping_add(24usize) as *const i64).read_unaligned();
	if ((x2) == (0u32)) {
		res = x5;
		return res;
	}
	if ((x2) == (1u32)) {
		let t0 = i4d701c88fb99c125(l, lid0, live, x0);
		let t1 = i7f6e73bf88b6e7ad(l, lid0, live, x3);
		let t2 = i2227fffacd1c5c72(l, lid0, live, t0, (x1 as u64).wrapping_mul(x3 as u64), t1);
		res = x5.wrapping_add(t2 as i64);
		return res;
	}
	if ((x2) == (2u32)) {
		x6 = 0u32;
		x7 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
		loop {
			if !(x7.wrapping_sub(x6) > 1u32) { break; }
			x8 = x6.wrapping_add(x7).checked_div(2u32).unwrap_or(0);
			let t3 = ia8b423c11546ccb5(l, lid0, live, x0, x8);
			if ((t3) <= (x1)) {
				x6 = x8;
			} else {
				x7 = x8;
			}
		}
		let t4 = i4d701c88fb99c125(l, lid0, live, x0);
		let t5 = i7f6e73bf88b6e7ad(l, lid0, live, x3);
		let t6 = i2227fffacd1c5c72(l, lid0, live, t4, (x6 as u64).wrapping_mul(x3 as u64), t5);
		res = x5.wrapping_add(t6 as i64);
		return res;
	}
	if ((x2) == (3u32)) {
		let t7: u64;
		if ((x3) == (0u32)) {
			t7 = 0u64;
		} else {
			let t8 = i4d701c88fb99c125(l, lid0, live, x0);
			let t9 = i7f6e73bf88b6e7ad(l, lid0, live, x3);
			t7 = i2227fffacd1c5c72(l, lid0, live, t8, (x1 as u64).wrapping_mul(x3 as u64), t9);
		}
		x9 = t7;
		let t10 = i65def697ce86e620(l, lid0, live, x1, (x0.wrapping_add(32usize) as *const i64).read_unaligned());
		res = x5.wrapping_add(t10).wrapping_add((x0.wrapping_add(40usize) as *const i64).read_unaligned()).wrapping_add(x9 as i64);
		return res;
	}
	if ((x2) == (4u32)) {
		x10 = i29b115a976c7bf8e(l, lid0, live, x0);
		x11 = x1.wrapping_shr(7u32 as u32);
		let t11 = ic5274842bcb4f6c2(l, lid0, live, (x0.wrapping_add(16usize) as *const u32).read_unaligned() as u64, x3);
		x12 = t11.wrapping_mul(64u64);
		let t12 = i7f6e73bf88b6e7ad(l, lid0, live, x3);
		x13 = i2227fffacd1c5c72(l, lid0, live, x10, (x11 as u64).wrapping_mul(x3 as u64), t12);
		let t13 = i7f6e73bf88b6e7ad(l, lid0, live, x4);
		x14 = i2227fffacd1c5c72(l, lid0, live, x10, x12.wrapping_add((x11 as u64).wrapping_mul(x4 as u64)), t13);
		x15 = (x14 & 127u64) as u32;
		let t14 = i4d701c88fb99c125(l, lid0, live, x0);
		let t15 = i7f6e73bf88b6e7ad(l, lid0, live, x15);
		let t16: u64 = x14.wrapping_shr(7u64 as u32).wrapping_add(((x1 & 127u32) as u64).wrapping_mul(x15 as u64));
		x16 = i2227fffacd1c5c72(l, lid0, live, t14, t16, t15);
		res = x5.wrapping_add(x13 as i64).wrapping_add(x16 as i64);
		return res;
	}
	let t17 = i4d701c88fb99c125(l, lid0, live, x0);
	let t18 = i7f6e73bf88b6e7ad(l, lid0, live, x4);
	x17 = i2227fffacd1c5c72(l, lid0, live, t17, (x1 as u64).wrapping_mul(x4 as u64), t18);
	let t19 = i29b115a976c7bf8e(l, lid0, live, x0);
	let t20 = i7f6e73bf88b6e7ad(l, lid0, live, x3);
	let t21 = i2227fffacd1c5c72(l, lid0, live, t19, x17.wrapping_mul(x3 as u64), t20);
	res = x5.wrapping_add(t21 as i64);
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i85a42443cdd6af6a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = ia684d7ad60807054(l, lid0, live, x0, x1, x2);
	let t1 = i65a42414a609f36e(l, lid0, live, x0, t0);
	res = i28cd41d04e698da9(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `n_add`.
pub(super) unsafe fn i85c279888c4e1613(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(4u64);
	res = lda_u32(t3, live);
	return res;
}

/// `ch_view_node_col`.
pub(super) unsafe fn i85d1fdb37ae7eb81(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(2u32);
	let t1 = ceq_r(x0, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat(3u32);
		t2 = bsl_r(t3, t5, t2);
	}
	{
		let t6 = splat(3u32);
		let t7 = ceq_r(x0, t6);
		let mut t8 = Z2;
		let t9 = t4 & t7;
		let t10 = t4 & !t7;
		{
			t8 = bsl_r(t9, t0, t8);
		}
		{
			let t11 = splat(6u32);
			let t12 = ceq_r(x0, t11);
			let mut t13 = Z2;
			let t14 = t10 & t12;
			let t15 = t10 & !t12;
			{
				let t16 = splat(4294967295u32);
				t13 = bsl_r(t14, t16, t13);
			}
			{
				let t17 = splat(1u32);
				t13 = bsl_r(t15, t17, t13);
			}
			t8 = bsl_r(t10, t13, t8);
		}
		t2 = bsl_r(t4, t8, t2);
	}
	res = t2;
	return res;
}

/// `wave_filter_scan_items_inner`.
pub(super) unsafe fn i85f2f30359ba5709(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i032d8f467052d4eb(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i032d8f467052d4eb(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `own_get`.
pub(super) unsafe fn i86475c2069432f04(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 112);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 112);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t9, 112);
		let t11 = splat(4u32);
		let t12 = t11 * x1;
		let t13 = t10 + t12;
		let t14: R<2> = lo(t13);
		let t15 = t8 + cat_w(t14, Z2);
		let t16 = lda_u32(t15, t5);
		let t17 = ibb88135bdbfd5512(l, lid0, t5, x0b.wrapping_add(32u64 as usize), x0i, t16, x2);
		t4 = bsl_w(t5, t17, t4);
	}
	if any(&t6) {
		let t18 = ix_on(t6, t0);
		let t19 = ld_u64(x0b as *const u8, t18, 112);
		let t20 = ix_on(t6, t0);
		let t21 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 112);
		let t22: R<4>;
		let t23 = bits(&t6);
		if t23.count_ones() <= 2 {
			let t24 = words4(t19);
			let t25 = words2(t21);
			let t26 = words2(x1);
			let t27 = words2(x2);
			let mut t28 = [0u32; 16];
			let mut t29 = t23;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i2a7d88ba22bba310(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], t26[j], t27[j]);
				t28[j] = vgetq_lane_u32::<0>(t30[0]);
				t28[8 + j] = vgetq_lane_u32::<0>(t30[2]);
			}
			t22 = regs4(t28);
		} else {
			t22 = i947fcedc5fa78b41(l, lid0, t6, t19, t21, x1, x2);
		}
		t4 = bsl_w(t6, t22, t4);
	}
	res = t4;
	return res;
}

/// `wv_owner`.
pub(super) unsafe fn i8651d39cc92f5b48(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = if0a5a4c89b79c623(l, lid0, live, x0, x1);
	let t1 = i3abc32d4dd4c7f9e(l, lid0, live, t0);
	let t2: u32;
	if t1 {
		t2 = 5u32;
	} else {
		let t3 = if0a5a4c89b79c623(l, lid0, live, x0, x1);
		t2 = if32a785b3af23fd0(l, lid0, live, t3);
	}
	res = t2;
	return res;
}

/// `sk_clear_form`.
pub(super) unsafe fn i8658ba6f8ff7fb00(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0: u32;
	if (((x3).wrapping_sub(x2)) >= (2u32)) {
		t0 = (x1.wrapping_add((x2.wrapping_add(1u32) as u64) as usize) as *const u8).read_unaligned() as u32;
	} else {
		t0 = 4294967295u32;
	}
	x6 = t0;
	if ((x6) == (1u32)) {
		x7 = x4;
		loop {
			let t1 = iota(x7);
			let t2 = splat(4096u32);
			let t3 = clt_r(t1, t2);
			if !all(&t3) { break; }
			let t4 = Z2;
			let t5 = (x0.wrapping_add(2384usize) as *mut u32).add(x7 as usize);
			vst1q_u32(t5.add(0), t4[0]);
			vst1q_u32(t5.add(4), t4[1]);
			x7 = x7.wrapping_add(x5);
		}
		let mut t6 = live;
		loop {
			let t7 = iota(x7);
			let t8 = splat(4096u32);
			let t9 = clt_r(t7, t8);
			t6 = t6 & t9;
			if !any(&t6) { break; }
			let t10 = Z2;
			let t11 = (x0.wrapping_add(2384usize) as *mut u32).add(x7 as usize);
			if all(&t6) {
				vst1q_u32(t11.add(0), t10[0]);
				vst1q_u32(t11.add(4), t10[1]);
			} else {
				stj_u32(t6, t10, |j| t11.add(j) as *mut u8);
			}
			let t12 = t6 & live;
			x7 = x7.wrapping_add(x5);
		}
	}
	if ((x6) == (3u32)) {
		x8 = x4;
		loop {
			let t13 = iota(x8);
			let t14 = splat(8192u32);
			let t15 = clt_r(t13, t14);
			if !all(&t15) { break; }
			let t16 = Z2;
			let t17 = (x0.wrapping_add(51536usize) as *mut u32).add(x8 as usize);
			vst1q_u32(t17.add(0), t16[0]);
			vst1q_u32(t17.add(4), t16[1]);
			x8 = x8.wrapping_add(x5);
		}
		let mut t18 = live;
		loop {
			let t19 = iota(x8);
			let t20 = splat(8192u32);
			let t21 = clt_r(t19, t20);
			t18 = t18 & t21;
			if !any(&t18) { break; }
			let t22 = Z2;
			let t23 = (x0.wrapping_add(51536usize) as *mut u32).add(x8 as usize);
			if all(&t18) {
				vst1q_u32(t23.add(0), t22[0]);
				vst1q_u32(t23.add(4), t22[1]);
			} else {
				stj_u32(t18, t22, |j| t23.add(j) as *mut u8);
			}
			let t24 = t18 & live;
			x8 = x8.wrapping_add(x5);
		}
	}
}

/// `merge_digests_items_n`.
pub(super) unsafe fn i86b8e403b5c03004(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i967e50dd4d3dab34(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, x6_36);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		t4 = t5.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	}
	res = t4;
	return res;
}

/// `bloom_words`.
pub(super) unsafe fn i86be5c68b4e5ff9a(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = x0.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
	x2 = 1u32;
	loop {
		if !(x2 < x1) { break; }
		x2 = x2.wrapping_mul(2u32);
	}
	res = x2;
	return res;
}

/// `layer_get`.
pub(super) unsafe fn i86d79f21cbc1c474(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: R<2>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x0i);
	let t1 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t0, 80);
	ieed7a9f8320a919b(l, lid0, live, t1, 1u32);
	let t2 = ix_on(live, x0i);
	let t3 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t2, 80);
	let t4 = tst_r(t3, t3);
	let t5 = live & t4;
	if any(&t5) {
		let t6 = ix_on(t5, x0i);
		let t7 = ld_u64(x0b as *const u8, t6, 80);
		let t8 = ix_on(t5, x0i);
		let t9 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t8, 80);
		let t10 = x1 - t9;
		let t11: R<4>;
		let t12 = bits(&t5);
		if t12.count_ones() <= 2 {
			let t13 = words4(t7);
			let t14 = words2(t10);
			let t15 = words2(x2);
			let mut t16 = [0u32; 16];
			let mut t17 = t12;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, t14[j], t15[j]);
				let t19: u64 = t18 as u64;
				t16[j] = t19 as u32;
				t16[8 + j] = (t19 >> 32) as u32;
			}
			t11 = regs4(t16);
		} else {
			t11 = i1c5ec8f209decd30(l, lid0, t5, t7, t10, x2);
		}
		res = bsl_w(t5, t11, res);
		live = live & !t5;
	}
	if any(&live) {
		let t20 = ix_on(live, x0i);
		let t21 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t20, 80);
		let t22 = eq64(t21, splat64(0u64));
		let t23 = live & t22;
		if any(&t23) {
			let t24 = ix_on(t23, x0i);
			let t25 = ld_u64(x0b as *const u8, t24, 80);
			let t26: R<4>;
			let t27 = bits(&t23);
			if t27.count_ones() <= 2 {
				let t28 = words4(t25);
				let t29 = words2(x1);
				let t30 = words2(x2);
				let mut t31 = [0u32; 16];
				let mut t32 = t27;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], t30[j]);
					t31[j] = vgetq_lane_u32::<0>(t33[0]);
					t31[8 + j] = vgetq_lane_u32::<0>(t33[2]);
				}
				t26 = regs4(t31);
			} else {
				t26 = iafb2cfadabd7f763(l, lid0, t23, t25, x1, x2);
			}
			res = bsl_w(t23, t26, res);
			live = live & !t23;
		}
		if any(&live) {
			let t34 = ix_on(live, x0i);
			let t35 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t34, 80);
			let t36 = splat(2u32);
			let t37 = ceq_r(t35, t36);
			let mut t38 = Z4;
			let t39 = live & t37;
			let t40 = live & !t37;
			if any(&t39) {
				let t41 = ix_on(t39, x0i);
				let t42 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t41, 80);
				let t43 = ix_on(t39, x0i);
				let t44 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t43, 80);
				let t45 = x1 - t44;
				let t46: R<4>;
				let t47 = bits(&t39);
				if t47.count_ones() <= 2 {
					let t48 = words4(t42);
					let t49 = words2(t45);
					let t50 = words2(x2);
					let mut t51 = [0u32; 16];
					let mut t52 = t47;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = ifd4caa56b51b686f(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], t50[j]);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[8 + j] = (t54 >> 32) as u32;
					}
					t46 = regs4(t51);
				} else {
					t46 = i80d994ca27dbd6c7(l, lid0, t39, t42, t45, x2);
				}
				t38 = bsl_w(t39, t46, t38);
			}
			if any(&t40) {
				let t55 = ix_on(t40, x0i);
				let t56 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t55, 80);
				let t57 = ix_on(t40, x0i);
				let t58 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t57, 80);
				let t59 = x1 - t58;
				let t60: R<4>;
				let t61 = bits(&t40);
				if t61.count_ones() <= 2 {
					let t62 = words4(t56);
					let t63 = words2(t59);
					let t64 = words2(x2);
					let mut t65 = [0u32; 16];
					let mut t66 = t61;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = i725d74c5282a2592(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
						let t68: u64 = t67 as u64;
						t65[j] = t68 as u32;
						t65[8 + j] = (t68 >> 32) as u32;
					}
					t60 = regs4(t65);
				} else {
					t60 = i65892bd76409583f(l, lid0, t40, t56, t59, x2);
				}
				t38 = bsl_w(t40, t60, t38);
			}
			res = bsl_w(live, t38, res);
			live = live & !live;
		}
	}
	res
}

/// `clif_rel_get`.
pub(super) unsafe fn i86f245fc0d0797d7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<2>, x3: R<2>, x4: u64) -> R<4> {
	let mut x5: u32 = 0;
	let mut x8: u32 = 0;
	let mut x16: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x6, mut x7, mut x10, mut x11, mut x12, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x39, mut x40] = [Z2; 27];
	let [mut x9, mut x13, mut x14, mut x25, mut x37, mut x38, mut x42, mut x43] = [Z4; 8];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x5 = 0u32;
	let t0 = Z2;
	x6 = t0;
	x7 = t0;
	x8 = 0u32;
	let t1 = splat64(0u64);
	x9 = t1;
	x10 = t0;
	x11 = t0;
	x12 = t0;
	x13 = t1;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4 as u32;
	let t2 = x0 + splat64(x5.wrapping_add(144u32) as u64);
	x14 = lda_u64(t2, live);
	let t3 = ne64(x14, splat64(0u64));
	x15 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t3[r])));
	let t4 = splat(0i32 as u32);
	let t5 = cne_r(x15, t4);
	let t6 = live & t5;
	if any(&t6) {
		x16 = x5;
		x10 = splat(x16);
		let mut t7 = t6;
		let mut t8 = Z2;
		loop {
			let t9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			t7 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t7[r], t8[r]), t9[r])));
			if !any(&t7) { break; }
			let mut t10 = Z2;
			let t11 = splat(8u32);
			let t12 = x10 + t11;
			let t13: R<2> = lo(t12);
			let t14 = x0 + cat_w(t13, Z2);
			x17 = lda_u32(t14, t7);
			let t15 = splat(144u32);
			let t16 = x10 + t15;
			let t17: R<2> = lo(t16);
			let t18 = x0 + cat_w(t17, Z2);
			x13 = lda_u64(t18, t7);
			let t19 = clt_r(x6, x17);
			x18 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t19[r])));
			let t20 = ne64(x13, splat64(0u64));
			x19 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t20[r])));
			let t21 = x18 & x19;
			x20 = R(core::array::from_fn(|r| vandq_u32(t21[r], vdupq_n_u32(255))));
			let t22 = cne_r(x20, t4);
			let t23 = t7 & t22;
			if any(&t23) {
				let t24 = splat(4u32);
				let t25 = x10 + t24;
				let t26: R<2> = lo(t25);
				let t27 = x0 + cat_w(t26, Z2);
				x21 = lda_u32(t27, t23);
				let t28 = splat(64u32);
				x22 = x21 & t28;
				let t29 = cne_r(x22, t0);
				let mut t30 = Z2;
				let t31 = t23 & t29;
				let t32 = t23 & !t29;
				{
					let t33 = splat(x8);
					t30 = bsl_r(t31, t33, t30);
				}
				{
					t30 = bsl_r(t32, x10, t30);
				}
				x23 = t30;
				let t34: R<2> = lo(x13);
				x24 = x23 + t34;
				let t35 = splat(152u32);
				let t36 = x10 + t35;
				let t37: R<2> = lo(t36);
				let t38 = x0 + cat_w(t37, Z2);
				x25 = lda_u64(t38, t23);
				let t39 = splat(160u32);
				let t40 = x10 + t39;
				let t41: R<2> = lo(t40);
				let t42 = x0 + cat_w(t41, Z2);
				x26 = lda_u32(t42, t23);
				let t43 = ne64(x25, splat64(0u64));
				x27 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t43[r])));
				let t44 = clt_r(x6, x26);
				x28 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t44[r])));
				let t45 = x27 & x28;
				x29 = R(core::array::from_fn(|r| vandq_u32(t45[r], vdupq_n_u32(255))));
				let t46: R<2> = lo(x25);
				x30 = x10 + t46;
				let t47 = cne_r(x29, t4);
				let mut t48 = Z2;
				let t49 = t23 & t47;
				let t50 = t23 & !t47;
				{
					t48 = bsl_r(t49, x30, t48);
				}
				{
					t48 = bsl_r(t50, x24, t48);
				}
				x31 = t48;
				x32 = x31;
				x10 = bsl_r(t23, x32, x10);
				t10 = t10 | t23;
			}
			let t51 = t7 & !t22;
			if any(&t51) {
				x33 = x10;
				x34 = x17;
				x11 = bsl_r(t51, x33, x11);
				x12 = bsl_r(t51, x34, x12);
				t8 = t8 | t51;
			}
		}
		x35 = x6 - x12;
		let t52 = splat(40u32);
		x36 = x11 + t52;
		let t53: R<4>;
		let t54 = bits(&t6);
		if t54.count_ones() <= 2 {
			let t55 = words4(x0);
			let t56 = words2(x36);
			let t57 = words2(x35);
			let t58 = words2(x7);
			let mut t59 = [0u32; 16];
			let mut t60 = t54;
			while t60 != 0 {
				let j = t60.trailing_zeros() as usize;
				t60 &= t60 - 1;
				let t61 = i6480e056465cad7e(l, lid0, splat(u32::MAX), ((t55[8 + j] as u64) << 32 | t55[j] as u64) as usize as *const u8, t56[j], t57[j], t58[j]);
				t59[j] = vgetq_lane_u32::<0>(t61[0]);
				t59[8 + j] = vgetq_lane_u32::<0>(t61[2]);
			}
			t53 = regs4(t59);
		} else {
			t53 = id99151583d553e8f(l, lid0, t6, x0, x36, x35, x7);
		}
		x37 = t53;
		x38 = x37;
		x9 = bsl_w(t6, x38, x9);
	}
	let t62 = live & !t5;
	if any(&t62) {
		let t63 = x0 + splat64(x5.wrapping_add(8u32) as u64);
		x39 = lda_u32(t63, t62);
		x40 = x6 - x39;
		x41 = x5.wrapping_add(40u32);
		let t64: R<4>;
		let t65 = bits(&t62);
		if t65.count_ones() <= 2 {
			let t66 = words4(x0);
			let t67 = words2(x40);
			let t68 = words2(x7);
			let mut t69 = [0u32; 16];
			let mut t70 = t65;
			while t70 != 0 {
				let j = t70.trailing_zeros() as usize;
				t70 &= t70 - 1;
				let t71 = i6480e056465cad7e(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, x41, t67[j], t68[j]);
				t69[j] = vgetq_lane_u32::<0>(t71[0]);
				t69[8 + j] = vgetq_lane_u32::<0>(t71[2]);
			}
			t64 = regs4(t69);
		} else {
			let t72 = splat(x41);
			t64 = id99151583d553e8f(l, lid0, t62, x0, t72, x40, x7);
		}
		x42 = t64;
		x43 = x42;
		x9 = bsl_w(t62, x43, x9);
	}
	res = x9;
	return res;
}

/// `sk_label_put`.
pub(super) unsafe fn i86f4914f715e4109(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i64, x2: u64) {
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	if ((x2) == (0u64)) {
		return;
	}
	icb9bd5c53a915464(l, lid0, live, x0);
	x3 = if1e07663626b592f(l, lid0, live, x0, x1);
	if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((0u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (-1i64)) {
		let t0 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
		(x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64));
	}
	(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x1);
	(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x2 as i64);
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned((x0.wrapping_add(64usize) as *const u64).read_unaligned().wrapping_add(x2.wrapping_mul(x2)));
}

