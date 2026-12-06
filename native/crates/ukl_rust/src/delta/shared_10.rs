//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_xprobe`.
pub(super) unsafe fn i346027867a90e7d2(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> [[u8; 208]; 8] {
	let mut x11 = [[0u8; 208]; 8];
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x10] = [Z2; 4];
	let [mut x7, mut x8] = [Z4; 2];
	let mut live = k;
	let mut res: [[u8; 208]; 8] = [[0u8; 208]; 8];
	if !any(&live) { return res; }
	let t0 = Z2;
	x4 = t0;
	x5 = t0;
	x6 = t0;
	let t1 = splat64(0i64 as u64);
	x7 = t1;
	x8 = t1;
	x9 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = iota(x0i);
		let t4 = ix_on(t2, t3);
		let t5 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t4, 144);
		let t6: R<2>;
		let t7 = bits(&t2);
		if t7.count_ones() <= 2 {
			let t8 = words4(t5);
			let t9 = words2(x1);
			let mut t10 = [0u32; 8];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j]);
				t10[j] = t12;
			}
			t6 = regs2(t10);
		} else {
			t6 = icbe997ebadc373c4(l, lid0, t2, t5, x1);
		}
		let t13 = splat(x9);
		let t14 = clt_r(t13, t6);
		let t15 = splat(2u32);
		let t16 = clt_r(x4, t15);
		let t17 = t14 & t16;
		t2 = t2 & t17;
		if !any(&t2) { break; }
		let mut t18 = Z2;
		let t19 = ix_on(t2, t3);
		let t20 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t19, 144);
		let t21: R<2>;
		let t22 = bits(&t2);
		if t22.count_ones() <= 2 {
			let t23 = words4(t20);
			let t24 = words2(x2);
			let mut t25 = [0u32; 8];
			let mut t26 = t22;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = ia512dc333bf3c837(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j], x9);
				t25[j] = t27;
			}
			t21 = regs2(t25);
		} else {
			let t28 = splat(x9);
			t21 = i193d88961943e24a(l, lid0, t2, t20, x2, t28);
		}
		x10 = t21;
		let t29 = splat(4294967295u32);
		let t30 = ceq_r(x10, t29);
		let t31 = t2 & !t30;
		let mut t32: R<2> = t30;
		if any(&t31) {
			let t33: R<2>;
			let t34 = bits(&t31);
			if t34.count_ones() <= 2 {
				let t35 = words2(x1);
				let mut t36 = [0u32; 8];
				let mut t37 = t34;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38 = i7c395f9954614df1(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t35[j], x9);
					t36[j] = vgetq_lane_u32::<0>(t38[0]);
				}
				t33 = regs2(t36);
			} else {
				let t39 = splat(x9);
				t33 = i2a6e4b0d30a15954(l, lid0, t31, x0b, x0i, x1, t39);
			}
			let t40 = !t33;
			t32 = bsl_r(t31, t40, t32);
		}
		let t41 = t2 & t32;
		if any(&t41) {
			t18 = t18 | t41;
		}
		let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t18[r])));
		if any(&t42) {
			let t43 = ceq_r(x4, t0);
			let t44 = t42 & t43;
			if any(&t44) {
				x5 = bsl_r(t44, x10, x5);
				let t45 = splat(x9);
				let t46 = i083d26d69c25d1b4(l, lid0, t44, x0b, x0i, x1, t45);
				x7 = bsl_w(t44, t46, x7);
			}
			let t47 = t42 & !t43;
			if any(&t47) {
				x6 = bsl_r(t47, x10, x6);
				let t48 = splat(x9);
				let t49 = i083d26d69c25d1b4(l, lid0, t47, x0b, x0i, x1, t48);
				x8 = bsl_w(t47, t49, x8);
			}
			let t50 = x4;
			x4 = x4 - t42;
		}
		let t51 = t2 & live;
		let t52 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t53 = iota(x0i);
	let t54 = ix_on(live, t53);
	let t55 = ld_u64(x0b as *const u8, t54, 144);
	let t56 = i4adc73ec7020fc0b(l, lid0, live, t55, x3);
	let t57 = words2(live);
	for j in 0..8 { if t57[j] != 0 { core::ptr::copy(((t56.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	let t58 = iota(0u32);
	let t59 = words2(t58);
	stj_u32(live, x4, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t59[j] as usize * 208));
	let t60: R<2> = lo(x6);
	let t61 = shl64(cat_w(t60, Z2), 4u64 as u32);
	let t62: R<2> = lo(x5);
	let t63 = cat_w(t62, Z2) | t61;
	let t64 = words2(t58);
	stj_u64(live, t63, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t64[j] as usize * 208));
	let t65 = words2(t58);
	stj_u64(live, x7, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t65[j] as usize * 208));
	let t66 = words2(t58);
	stj_u64(live, x8, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t66[j] as usize * 208));
	for j in 0..8 { { res[j] = (((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *const [u8; 208]).read_unaligned(); } }
	return res;
}

/// `wv_rwalk`.
pub(super) unsafe fn i3472ccf9b72a2342(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: bool, x3: R<4>, x4: R<2>, x5: bool) -> R<2> {
	let mut x16 = [[0u8; 208]; 8];
	let mut x30 = [[0u8; 208]; 8];
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x40: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x17, mut x18, mut x19, mut x20, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x31, mut x33, mut x34, mut x35, mut x38, mut x39] = [Z2; 28];
	let [mut x21, mut x32] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 144);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 144);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x1);
	x6 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = Z2;
	x7 = t6;
	let t7: R<2>;
	if x5 {
		let t8 = ix_on(live, t0);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 144);
		let t10 = icbe997ebadc373c4(l, lid0, live, t9, x1);
		let t11 = splat(1u32);
		t7 = t10 - t11;
	} else {
		t7 = splat(4294967295u32);
	}
	x8 = t7;
	let t12 = splat(4294967295u32);
	let t13 = ceq_r(x6, t12);
	let t14 = live & t13;
	{
		res = bsl_r(t14, t6, res);
		live = live & !t14;
	}
	if any(&live) {
		let t15 = ix_on(live, t0);
		let t16 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t15, 144);
		let t17: R<2>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = words4(t16);
			let t20 = words2(x1);
			let mut t21 = [0u32; 8];
			let mut t22 = t18;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t20[j]);
				t21[j] = t23;
			}
			t17 = regs2(t21);
		} else {
			t17 = i781c451ddbdf025e(l, lid0, live, t16, x1);
		}
		let t24 = splat(2u32);
		let t25 = cne_r(t17, t24);
		let t26 = live & t25;
		if any(&t26) {
			let t27 = ix_on(t26, t0);
			let t28 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t27, 144);
			let t29: R<2>;
			let t30 = bits(&t26);
			if t30.count_ones() <= 2 {
				let t31 = words4(t28);
				let t32 = words2(x1);
				let mut t33 = [0u32; 8];
				let mut t34 = t30;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j]);
					t33[j] = t35;
				}
				t29 = regs2(t33);
			} else {
				t29 = i781c451ddbdf025e(l, lid0, t26, t28, x1);
			}
			let t36 = ix_on(t26, t0);
			let t37 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t36, 144);
			let t38 = ix_on(t26, t0);
			let t39 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t38, 144);
			let t40 = ix_on(t26, t0);
			let t41 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t40, 144);
			let t42: R<2>;
			let t43 = bits(&t26);
			if t43.count_ones() <= 2 {
				let t44 = words4(t39);
				let t45 = words2(t41);
				let mut t46 = [0u32; 8];
				let mut t47 = t43;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], 2u32);
					t46[j] = t48;
				}
				t42 = regs2(t46);
			} else {
				t42 = i3440cf059c1b5924(l, lid0, t26, t39, t41, t24);
			}
			let t49: R<2> = lo(t42);
			let t50 = t37 + cat_w(t49, Z2);
			let t51 = lda_u32(t50, t26);
			let t52: R<2>;
			let t53 = bits(&t26);
			if t53.count_ones() <= 2 {
				let t54 = words2(x6);
				let t55 = words2(t29);
				let t56 = words2(t51);
				let mut t57 = [0u32; 8];
				let mut t58 = t53;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59 = i93b0ad20c28ad0e4(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t54[j], t55[j], t56[j] as i32);
					t57[j] = t59;
				}
				t52 = regs2(t57);
			} else {
				t52 = ic02c97219e108ff5(l, lid0, t26, x0b, x0i, x6, t29, t51);
			}
			x9 = t52;
			let t60 = ix_on(t26, t0);
			let t61 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t60, 144);
			let t62: R<2>;
			let t63 = bits(&t26);
			if t63.count_ones() <= 2 {
				let t64 = words4(t61);
				let t65 = words2(x6);
				let mut t66 = [0u32; 8];
				let mut t67 = t63;
				while t67 != 0 {
					let j = t67.trailing_zeros() as usize;
					t67 &= t67 - 1;
					let t68: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
					let t69 = i71722801c4105559(l, lid0, splat(u32::MAX), ((t64[8 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t68, t65[j]);
					t66[j] = t69;
				}
				t62 = regs2(t66);
			} else {
				t62 = i3c51d53918095f19(l, lid0, t26, t61, x0b.wrapping_add(40u64 as usize), x0i, x6);
			}
			x10 = t62;
			let t70 = ceq_r(x9, t12);
			let t71 = t26 & t70;
			if any(&t71) {
				let t72 = cne_r(x10, t12);
				let mut t73 = Z2;
				let t74 = t71 & t72;
				let t75 = t71 & !t72;
				if any(&t74) {
					let t76 = ib61e9bba2cb4dd33(l, lid0, t74, x0b, x0i, x1, x10, x2, x3, x4, t6);
					t73 = bsl_r(t74, t76, t73);
				}
				{
					t73 = bsl_r(t75, t6, t73);
				}
				res = bsl_r(t71, t73, res);
				live = live & !t71;
			}
			let t77 = t26 & live;
			if any(&t77) {
				let t78 = ix_on(t77, t0);
				let t79 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t78, 144);
				let t80: R<2>;
				let t81 = bits(&t77);
				if t81.count_ones() <= 2 {
					let t82 = words4(t79);
					let t83 = words2(x1);
					let mut t84 = [0u32; 8];
					let mut t85 = t81;
					while t85 != 0 {
						let j = t85.trailing_zeros() as usize;
						t85 &= t85 - 1;
						let t86 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t82[8 + j] as u64) << 32 | t82[j] as u64) as usize as *const u8, t83[j]);
						t84[j] = t86;
					}
					t80 = regs2(t84);
				} else {
					t80 = i781c451ddbdf025e(l, lid0, t77, t79, x1);
				}
				let t87 = splat(4u32);
				x11 = ceq_r(t80, t87);
				let t88 = ix_on(t77, t0);
				let t89 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t88, 144);
				let t90: R<2>;
				let t91 = bits(&t77);
				if t91.count_ones() <= 2 {
					let t92 = words4(t89);
					let t93 = words2(x6);
					let mut t94 = [0u32; 8];
					let mut t95 = t91;
					while t95 != 0 {
						let j = t95.trailing_zeros() as usize;
						t95 &= t95 - 1;
						let t96 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t92[8 + j] as u64) << 32 | t92[j] as u64) as usize as *const u8, t93[j], 2u32);
						t94[j] = t96;
					}
					t90 = regs2(t94);
				} else {
					t90 = iac98e9ce7091c25a(l, lid0, t77, t89, x6, 2u32);
				}
				x12 = t90;
				let t97 = ceq_r(x12, t12);
				let t98 = x11 & t97;
				let t99 = t77 & t98;
				{
					res = bsl_r(t99, t6, res);
					live = live & !t99;
				}
				let t100 = t77 & live;
				if any(&t100) {
					let mut t101 = Z2;
					let t102 = t100 & x11;
					let t103 = t100 & !x11;
					if any(&t102) {
						let t104 = ix_on(t102, t0);
						let t105 = ld_u64(x0b as *const u8, t104, 144);
						let t106: R<2>;
						let t107 = bits(&t102);
						if t107.count_ones() <= 2 {
							let t108 = words4(t105);
							let t109 = words2(x12);
							let mut t110 = [0u32; 8];
							let mut t111 = t107;
							while t111 != 0 {
								let j = t111.trailing_zeros() as usize;
								t111 &= t111 - 1;
								let t112 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t108[8 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8, t109[j]);
								t110[j] = vgetq_lane_u32::<0>(t112[0]);
							}
							t106 = regs2(t110);
						} else {
							t106 = icc4964c5f18c2c5d(l, lid0, t102, t105, x12);
						}
						t101 = bsl_r(t102, t106, t101);
					}
					{
						t101 = bsl_r(t103, t6, t101);
					}
					x13 = t101;
					let t113 = ix_on(t100, t0);
					let t114 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t113, 144);
					let t115: R<2>;
					let t116 = bits(&t100);
					if t116.count_ones() <= 2 {
						let t117 = words4(t114);
						let t118 = words2(x6);
						let mut t119 = [0u32; 8];
						let mut t120 = t116;
						while t120 != 0 {
							let j = t120.trailing_zeros() as usize;
							t120 &= t120 - 1;
							let t121: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
							let t122 = i71722801c4105559(l, lid0, splat(u32::MAX), ((t117[8 + j] as u64) << 32 | t117[j] as u64) as usize as *const u8, t121, t118[j]);
							t119[j] = t122;
						}
						t115 = regs2(t119);
					} else {
						t115 = i3c51d53918095f19(l, lid0, t100, t114, x0b.wrapping_add(40u64 as usize), x0i, x6);
					}
					x14 = t115;
					let t123 = ix_on(t100, t0);
					let t124 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t123, 144);
					let t125: R<2>;
					let t126 = bits(&t100);
					if t126.count_ones() <= 2 {
						let t127 = words4(t124);
						let t128 = words2(x1);
						let mut t129 = [0u32; 8];
						let mut t130 = t126;
						while t130 != 0 {
							let j = t130.trailing_zeros() as usize;
							t130 &= t130 - 1;
							let t131 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t127[8 + j] as u64) << 32 | t127[j] as u64) as usize as *const u8, t128[j]);
							t129[j] = t131;
						}
						t125 = regs2(t129);
					} else {
						t125 = i781c451ddbdf025e(l, lid0, t100, t124, x1);
					}
					let t132 = splat(3u32);
					let t133 = ceq_r(t125, t132);
					let t134 = t100 & t133;
					let mut t135: R<2> = t133;
					if any(&t134) {
						let t136 = ix_on(t134, t0);
						let t137 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t136, 144);
						let t138 = ix_on(t134, t0);
						let t139 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t138, 144);
						let t140 = ix_on(t134, t0);
						let t141 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t140, 144);
						let t142: R<2>;
						let t143 = bits(&t134);
						if t143.count_ones() <= 2 {
							let t144 = words4(t139);
							let t145 = words2(t141);
							let mut t146 = [0u32; 8];
							let mut t147 = t143;
							while t147 != 0 {
								let j = t147.trailing_zeros() as usize;
								t147 &= t147 - 1;
								let t148 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t144[8 + j] as u64) << 32 | t144[j] as u64) as usize as *const u8, t145[j], 2u32);
								t146[j] = t148;
							}
							t142 = regs2(t146);
						} else {
							t142 = i3440cf059c1b5924(l, lid0, t134, t139, t141, t24);
						}
						let t149: R<2> = lo(t142);
						let t150 = t137 + cat_w(t149, Z2);
						let t151 = lda_u32(t150, t134);
						let t152 = splat(0i32 as u32);
						let t153: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t151[r]), vreinterpretq_s32_u32(t152[r]))));
						t135 = bsl_r(t134, t153, t135);
					}
					x15 = t135;
					let t154 = i346027867a90e7d2(l, lid0, t100, x0b, x0i, x1, x6, x9);
					let t155 = words2(t100);
					for j in 0..8 { if t155[j] != 0 { core::ptr::copy(((t154.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x16.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
					ibfac609f8a80d83b(l, lid0, t100, x0b, x0i, x16.as_mut_ptr() as *const u8, 0u32, x1, x6, x14);
					x17 = i4e5e18e2fe9aab18(l, lid0, t100, x16.as_mut_ptr() as *const u8, 0u32);
					let mut t156 = t100;
					loop {
						let t157 = cne_r(x17, t12);
						t156 = t156 & t157;
						if !any(&t156) { break; }
						let mut t158 = Z2;
						let t159 = t156 & x11;
						let mut t160: R<2> = x11;
						if any(&t159) {
							let t161 = cge_r(x17, x13);
							let t162 = t159 & !t161;
							let mut t163: R<2> = t161;
							if any(&t162) {
								let t164 = ix_on(t162, t0);
								let t165 = ld_u64(x0b as *const u8, t164, 144);
								let t166 = ifd16ebe0544f57d1(l, lid0, t162, t165, x12, x17);
								let t167 = !t166;
								t163 = bsl_r(t162, t167, t163);
							}
							t160 = bsl_r(t159, t163, t160);
						}
						let t168 = t156 & t160;
						if any(&t168) {
							t158 = t158 | t168;
						}
						let t169: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t156[r], live[r]), t158[r])));
						if any(&t169) {
							let t170 = ic99a6cc66a617fbf(l, lid0, t169, x0b, x0i, x1, x6, x9, x17);
							let t171 = !t170;
							let t172 = t169 & t171;
							if any(&t172) {
								t158 = t158 | t172;
							}
							let t173: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t169[r], live[r]), t158[r])));
							if any(&t173) {
								let t174 = cne_r(x14, t12);
								let t175 = t173 & t174;
								let mut t176: R<2> = t174;
								if any(&t175) {
									let t177 = ix_on(t175, t0);
									let t178 = ld_u64(x0b as *const u8, t177, 144);
									let t179 = ix_on(t175, t0);
									let t180 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t179, 144);
									let t181 = i6afc06701884d507(l, lid0, t175, t178, t180, x0b.wrapping_add(40u64 as usize), x0i, x6, x14, x9, x17, x15);
									let t182 = !t181;
									t176 = bsl_r(t175, t182, t176);
								}
								let t183 = t173 & t176;
								if any(&t183) {
									t158 = t158 | t183;
								}
								let t184: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t173[r], live[r]), t158[r])));
								if any(&t184) {
									let t185: R<2>;
									let t186 = bits(&t184);
									if t186.count_ones() <= 2 {
										let t187 = words2(x1);
										let t188 = words2(x17);
										let t189 = words4(x3);
										let t190 = words2(x4);
										let t191 = words2(x7);
										let mut t192 = [0u32; 8];
										let mut t193 = t186;
										while t193 != 0 {
											let j = t193.trailing_zeros() as usize;
											t193 &= t193 - 1;
											let t194 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t187[j], t188[j], 1i32, ((t189[8 + j] as u64) << 32 | t189[j] as u64) as usize as *const u8, t190[j], t191[j]);
											t192[j] = t194;
										}
										t185 = regs2(t192);
									} else {
										let t195 = splat(1i32 as u32);
										t185 = i6df27a93120f790b(l, lid0, t184, x0b, x0i, x1, x17, t195, x3, x4, x7);
									}
									x7 = bsl_r(t184, t185, x7);
									if x2 {
										res = bsl_r(t184, x7, res);
										live = live & !t184;
									}
								}
							}
						}
						let t196 = t156 & live;
						let t197 = i4e5e18e2fe9aab18(l, lid0, t196, x16.as_mut_ptr() as *const u8, 0u32);
						x17 = bsl_r(t196, t197, x17);
						t156 = t156 & live;
					}
					let t198 = t100 & live;
					if any(&t198) {
						let t199 = cne_r(x14, t12);
						let mut t200 = Z2;
						let t201 = t198 & t199;
						let t202 = t198 & !t199;
						if any(&t201) {
							let t203 = ib61e9bba2cb4dd33(l, lid0, t201, x0b, x0i, x1, x14, x2, x3, x4, x7);
							t200 = bsl_r(t201, t203, t200);
						}
						{
							t200 = bsl_r(t202, x7, t200);
						}
						res = bsl_r(t198, t200, res);
						live = live & !t198;
					}
				}
			}
		}
		if any(&live) {
			let t204 = ix_on(live, t0);
			let t205 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t204, 144);
			let t206: R<2>;
			let t207 = bits(&live);
			if t207.count_ones() <= 2 {
				let t208 = words4(t205);
				let t209 = words2(x6);
				let mut t210 = [0u32; 8];
				let mut t211 = t207;
				while t211 != 0 {
					let j = t211.trailing_zeros() as usize;
					t211 &= t211 - 1;
					let t212: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
					let t213 = i32782b651db07a7e(l, lid0, splat(u32::MAX), ((t208[8 + j] as u64) << 32 | t208[j] as u64) as usize as *const u8, t212, t209[j]);
					t210[j] = t213;
				}
				t206 = regs2(t210);
			} else {
				t206 = i8ccf176cc15ae152(l, lid0, live, t205, x0b.wrapping_add(40u64 as usize), x0i, x6);
			}
			x18 = t206;
			let t214 = cne_r(x18, t12);
			let t215 = live & t214;
			if any(&t215) {
				let t216: R<2>;
				let t217 = bits(&t215);
				if t217.count_ones() <= 2 {
					let t218 = words2(x18);
					let mut t219 = [0u32; 8];
					let mut t220 = t217;
					while t220 != 0 {
						let j = t220.trailing_zeros() as usize;
						t220 &= t220 - 1;
						let t221: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
						let t222 = i96e579cacd6ed857(l, lid0, splat(u32::MAX), t221, t218[j]);
						t219[j] = t222;
					}
					t216 = regs2(t219);
				} else {
					t216 = ic481cca499dfd2b5(l, lid0, t215, x0b.wrapping_add(40u64 as usize), x0i, x18);
				}
				x19 = t216;
				let t223: R<2>;
				let t224 = bits(&t215);
				if t224.count_ones() <= 2 {
					let t225 = words2(x18);
					let mut t226 = [0u32; 8];
					let mut t227 = t224;
					while t227 != 0 {
						let j = t227.trailing_zeros() as usize;
						t227 &= t227 - 1;
						let t228: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
						let t229 = i37f9ef6056d9171c(l, lid0, splat(u32::MAX), t228, t225[j]);
						t226[j] = t229;
					}
					t223 = regs2(t226);
				} else {
					t223 = ib0f6739f443623fd(l, lid0, t215, x0b.wrapping_add(40u64 as usize), x0i, x18);
				}
				x20 = t223;
				let t230 = cge_r(x19, x20);
				let t231 = t215 & t230;
				{
					res = bsl_r(t231, t6, res);
					live = live & !t231;
				}
				let t232 = t215 & live;
				if any(&t232) {
					let t233 = ix_on(t232, t0);
					let t234 = ld_u64(x0b as *const u8, t233, 144);
					let t235: R<4>;
					let t236 = bits(&t232);
					if t236.count_ones() <= 2 {
						let t237 = words4(t234);
						let t238 = words2(x18);
						let mut t239 = [0u32; 16];
						let mut t240 = t236;
						while t240 != 0 {
							let j = t240.trailing_zeros() as usize;
							t240 &= t240 - 1;
							let t241: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
							let t242 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), ((t237[8 + j] as u64) << 32 | t237[j] as u64) as usize as *const u8, t241, t238[j]);
							let t243: u64 = t242 as usize as u64;
							t239[j] = t243 as u32;
							t239[8 + j] = (t243 >> 32) as u32;
						}
						t235 = regs4(t239);
					} else {
						t235 = i9931b0c52996f4ab(l, lid0, t232, t234, x0b.wrapping_add(40u64 as usize), x0i, x18);
					}
					x21 = t235;
					let t244 = addrs_w(x21, t232);
					x22 = x19;
					let mut t245 = t232;
					loop {
						let t246 = clt_r(x22, x20);
						t245 = t245 & t246;
						if !any(&t245) { break; }
						let mut t247 = Z2;
						let t248 = ix_on(t245, t0);
						let t249 = ld_u64(x0b as *const u8, t248, 144);
						let t250: R<4>;
						let t251 = bits(&t245);
						if t251.count_ones() <= 2 {
							let t252 = words4(t249);
							let mut t253 = [0u32; 16];
							let mut t254 = t251;
							while t254 != 0 {
								let j = t254.trailing_zeros() as usize;
								t254 &= t254 - 1;
								let t255 = id5db5c6602de181a(l, lid0, splat(u32::MAX), ((t252[8 + j] as u64) << 32 | t252[j] as u64) as usize as *const u8);
								let t256: u64 = t255 as usize as u64;
								t253[j] = t256 as u32;
								t253[8 + j] = (t256 >> 32) as u32;
							}
							t250 = regs4(t253);
						} else {
							t250 = i2f5f39f1efc582e8(l, lid0, t245, t249);
						}
						i2d4adda9c378ce6a(l, lid0, t245, t250, 1u32);
						let t257 = i5ac976e5f0350087(l, lid0, t245, x0b, x0i, x1, x21, x22);
						let t258 = !t257;
						let t259 = t245 & t258;
						if any(&t259) {
							t247 = t247 | t259;
						}
						let t260: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t245[r], live[r]), t247[r])));
						if any(&t260) {
							let t261: R<2>;
							let t262 = bits(&t260);
							if t262.count_ones() <= 2 {
								let t263 = words4(x21);
								let t264 = words2(x22);
								let mut t265 = [0u32; 8];
								let mut t266 = t262;
								while t266 != 0 {
									let j = t266.trailing_zeros() as usize;
									t266 &= t266 - 1;
									let t267 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t263[8 + j] as u64) << 32 | t263[j] as u64) as usize as *const u8, t264[j]);
									t265[j] = t267 as u32;
								}
								t261 = regs2(t265);
							} else {
								t261 = i3a9a1e2bf6fa96be(l, lid0, t260, x21, x22);
							}
							let t268: R<2>;
							let t269 = bits(&t260);
							if t269.count_ones() <= 2 {
								let t270 = words2(x1);
								let t271 = words2(x22);
								let t272 = words2(t261);
								let t273 = words4(x3);
								let t274 = words2(x4);
								let t275 = words2(x7);
								let mut t276 = [0u32; 8];
								let mut t277 = t269;
								while t277 != 0 {
									let j = t277.trailing_zeros() as usize;
									t277 &= t277 - 1;
									let t278 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t270[j], t271[j], t272[j] as i32, ((t273[8 + j] as u64) << 32 | t273[j] as u64) as usize as *const u8, t274[j], t275[j]);
									t276[j] = t278;
								}
								t268 = regs2(t276);
							} else {
								t268 = i6df27a93120f790b(l, lid0, t260, x0b, x0i, x1, x22, t261, x3, x4, x7);
							}
							x7 = bsl_r(t260, t268, x7);
							if x2 {
								res = bsl_r(t260, x7, res);
								live = live & !t260;
							}
						}
						let t279 = t245 & live;
						let t280 = x22;
						x22 = x22 - t279;
						t245 = t245 & live;
					}
					let t281 = t232 & live;
					if any(&t281) {
						res = bsl_r(t281, x7, res);
						live = live & !t281;
					}
				}
			}
			if any(&live) {
				let t282: R<2>;
				let t283 = bits(&live);
				if t283.count_ones() <= 2 {
					let mut t284 = [0u32; 8];
					let mut t285 = t283;
					while t285 != 0 {
						let j = t285.trailing_zeros() as usize;
						t285 &= t285 - 1;
						let t286: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
						let t287 = ie1b68fc475318d13(l, lid0, splat(u32::MAX), t286);
						t284[j] = if t287 { u32::MAX } else { 0 };
					}
					t282 = regs2(t284);
				} else {
					t282 = i12c99d22987b5cec(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t288 = !t282;
				let t289 = live & t288;
				{
					res = bsl_r(t289, t6, res);
					live = live & !t289;
				}
				if any(&live) {
					let t290 = ix_on(live, t0);
					let t291 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t290, 144);
					let t292: R<2>;
					let t293 = bits(&live);
					if t293.count_ones() <= 2 {
						let t294 = words4(t291);
						let t295 = words2(x6);
						let mut t296 = [0u32; 8];
						let mut t297 = t293;
						while t297 != 0 {
							let j = t297.trailing_zeros() as usize;
							t297 &= t297 - 1;
							let t298 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t294[8 + j] as u64) << 32 | t294[j] as u64) as usize as *const u8, t295[j], 2u32);
							t296[j] = t298;
						}
						t292 = regs2(t296);
					} else {
						t292 = iac98e9ce7091c25a(l, lid0, live, t291, x6, 2u32);
					}
					x23 = bsl_r(live, t292, x23);
					let t299 = ix_on(live, t0);
					let t300 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t299, 144);
					let t301: R<2>;
					let t302 = bits(&live);
					if t302.count_ones() <= 2 {
						let t303 = words4(t300);
						let t304 = words2(x6);
						let mut t305 = [0u32; 8];
						let mut t306 = t302;
						while t306 != 0 {
							let j = t306.trailing_zeros() as usize;
							t306 &= t306 - 1;
							let t307 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t303[8 + j] as u64) << 32 | t303[j] as u64) as usize as *const u8, t304[j], 3u32);
							t305[j] = t307;
						}
						t301 = regs2(t305);
					} else {
						t301 = iac98e9ce7091c25a(l, lid0, live, t300, x6, 3u32);
					}
					x24 = t301;
					let t308 = ix_on(live, t0);
					let t309 = ld_u64(x0b as *const u8, t308, 144);
					let t310: R<2>;
					let t311 = bits(&live);
					if t311.count_ones() <= 2 {
						let t312 = words4(t309);
						let t313 = words2(x23);
						let mut t314 = [0u32; 8];
						let mut t315 = t311;
						while t315 != 0 {
							let j = t315.trailing_zeros() as usize;
							t315 &= t315 - 1;
							let t316 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t312[8 + j] as u64) << 32 | t312[j] as u64) as usize as *const u8, t313[j]);
							t314[j] = vgetq_lane_u32::<0>(t316[0]);
						}
						t310 = regs2(t314);
					} else {
						t310 = icc4964c5f18c2c5d(l, lid0, live, t309, x23);
					}
					x25 = t310;
					let t317 = ix_on(live, t0);
					let t318 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t317, 144);
					let t319: R<2>;
					let t320 = bits(&live);
					if t320.count_ones() <= 2 {
						let t321 = words4(t318);
						let t322 = words2(x1);
						let mut t323 = [0u32; 8];
						let mut t324 = t320;
						while t324 != 0 {
							let j = t324.trailing_zeros() as usize;
							t324 &= t324 - 1;
							let t325 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), ((t321[8 + j] as u64) << 32 | t321[j] as u64) as usize as *const u8, t322[j]);
							t323[j] = if t325 { u32::MAX } else { 0 };
						}
						t319 = regs2(t323);
					} else {
						t319 = i263e13c2604cb973(l, lid0, live, t318, x1);
					}
					let mut t326 = Z2;
					let t327 = live & t319;
					let t328 = live & !t319;
					{
						let t329 = splat((-1i32) as u32);
						t326 = bsl_r(t327, t329, t326);
					}
					{
						let t330 = splat(1i32 as u32);
						t326 = bsl_r(t328, t330, t326);
					}
					x26 = t326;
					let t331: R<2>;
					let t332 = bits(&live);
					if t332.count_ones() <= 2 {
						let mut t333 = [0u32; 8];
						let mut t334 = t332;
						while t334 != 0 {
							let j = t334.trailing_zeros() as usize;
							t334 &= t334 - 1;
							let t335 = i706233bc64b08379(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)));
							t333[j] = vgetq_lane_u32::<0>(t335[0]);
						}
						t331 = regs2(t333);
					} else {
						t331 = ia3402c539226099e(l, lid0, live, x0b, x0i);
					}
					x27 = bsl_r(live, t331, x27);
					let t336: R<2>;
					let t337 = bits(&live);
					if t337.count_ones() <= 2 {
						let t338 = words2(x26);
						let t339 = words2(x27);
						let mut t340 = [0u32; 8];
						let mut t341 = t337;
						while t341 != 0 {
							let j = t341.trailing_zeros() as usize;
							t341 &= t341 - 1;
							let t342: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
							let t343 = i37f8312f771a9f55(l, lid0, splat(u32::MAX), t342, t338[j] as i32, t339[j] != 0);
							t340[j] = if t343 { u32::MAX } else { 0 };
						}
						t336 = regs2(t340);
					} else {
						t336 = iec5fc59956099c79(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x26, x27);
					}
					x28 = t336;
					let t344: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x26[r])))));
					let t345: R<2>;
					let t346 = bits(&live);
					if t346.count_ones() <= 2 {
						let t347 = words2(t344);
						let t348 = words2(x27);
						let mut t349 = [0u32; 8];
						let mut t350 = t346;
						while t350 != 0 {
							let j = t350.trailing_zeros() as usize;
							t350 &= t350 - 1;
							let t351: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
							let t352 = i37f8312f771a9f55(l, lid0, splat(u32::MAX), t351, t347[j] as i32, t348[j] != 0);
							t349[j] = if t352 { u32::MAX } else { 0 };
						}
						t345 = regs2(t349);
					} else {
						t345 = iec5fc59956099c79(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t344, x27);
					}
					x29 = t345;
					let t353 = ceq_r(x24, t12);
					let t354 = live & t353;
					if any(&t354) {
						let t355 = ceq_r(x23, t12);
						let t356 = !x29;
						let t357 = t355 | t356;
						let t358 = t354 & t357;
						{
							res = bsl_r(t358, t6, res);
							live = live & !t358;
						}
						let t359 = t354 & live;
						if any(&t359) {
							let t360 = ix_on(t359, t0);
							let t361 = ld_u64(x0b as *const u8, t360, 144);
							let t362 = i4adc73ec7020fc0b(l, lid0, t359, t361, x23);
							let t363 = words2(t359);
							for j in 0..8 { if t363[j] != 0 { core::ptr::copy(((t362.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x30.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							x31 = i4e5e18e2fe9aab18(l, lid0, t359, x30.as_mut_ptr() as *const u8, 0u32);
							let mut t364 = t359;
							loop {
								let t365 = cne_r(x31, t12);
								t364 = t364 & t365;
								if !any(&t364) { break; }
								let mut t366 = Z2;
								let t367 = iaa36623fc8e65998(l, lid0, t364, x0b, x0i, x1, x6, x23, x31, x8);
								let t368 = !t367;
								let t369 = t364 & !t368;
								let mut t370: R<2> = t368;
								if any(&t369) {
									let t371 = i0014a771fc8fa07b(l, lid0, t369, x0b, x0i, x1, x6, x31, -1i32);
									let t372 = !t371;
									t370 = bsl_r(t369, t372, t370);
								}
								let t373 = t364 & t370;
								if any(&t373) {
									t366 = t366 | t373;
								}
								let t374: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t364[r], live[r]), t366[r])));
								if any(&t374) {
									let t375: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x26[r])))));
									let t376 = i8a3a34e3cb3a208a(l, lid0, t374, x0b, x0i, x1, x6, x5, x31, t375, x23, x3, x4, x7);
									x7 = bsl_r(t374, t376, x7);
									let t377 = cgt_r(x7, t6);
									let t378: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x2 { u32::MAX } else { 0 }), t377[r])));
									let t379 = t374 & t378;
									{
										res = bsl_r(t379, x7, res);
										live = live & !t379;
									}
								}
								let t380 = t364 & live;
								let t381 = i4e5e18e2fe9aab18(l, lid0, t380, x30.as_mut_ptr() as *const u8, 0u32);
								x31 = bsl_r(t380, t381, x31);
								t364 = t364 & live;
							}
							let t382 = t359 & live;
							if any(&t382) {
								res = bsl_r(t382, x7, res);
								live = live & !t382;
							}
						}
					}
					if any(&live) {
						let t383 = ix_on(live, t0);
						let t384 = ld_u64(x0b as *const u8, t383, 144);
						let t385: R<4>;
						let t386 = bits(&live);
						if t386.count_ones() <= 2 {
							let t387 = words4(t384);
							let mut t388 = [0u32; 16];
							let mut t389 = t386;
							while t389 != 0 {
								let j = t389.trailing_zeros() as usize;
								t389 &= t389 - 1;
								let t390 = id5db5c6602de181a(l, lid0, splat(u32::MAX), ((t387[8 + j] as u64) << 32 | t387[j] as u64) as usize as *const u8);
								let t391: u64 = t390 as usize as u64;
								t388[j] = t391 as u32;
								t388[8 + j] = (t391 >> 32) as u32;
							}
							t385 = regs4(t388);
						} else {
							t385 = i2f5f39f1efc582e8(l, lid0, live, t384);
						}
						x32 = t385;
						let t392 = addrs_w(x32, live);
						x33 = bsl_r(live, x25, x33);
						let mut t393 = Z2;
						let t394 = live & x28;
						let t395 = live & !x28;
						if any(&t394) {
							let t396 = ix_on(t394, t0);
							let t397 = ld_u64(x0b as *const u8, t396, 144);
							let t398: R<2>;
							let t399 = bits(&t394);
							if t399.count_ones() <= 2 {
								let t400 = words4(t397);
								let t401 = words2(x24);
								let mut t402 = [0u32; 8];
								let mut t403 = t399;
								while t403 != 0 {
									let j = t403.trailing_zeros() as usize;
									t403 &= t403 - 1;
									let t404 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t400[8 + j] as u64) << 32 | t400[j] as u64) as usize as *const u8, t401[j]);
									t402[j] = vgetq_lane_u32::<0>(t404[0]);
								}
								t398 = regs2(t402);
							} else {
								t398 = icc4964c5f18c2c5d(l, lid0, t394, t397, x24);
							}
							t393 = bsl_r(t394, t398, t393);
						}
						{
							t393 = bsl_r(t395, x25, t393);
						}
						x34 = bsl_r(live, t393, x34);
						let mut t405 = live;
						loop {
							let t406 = clt_r(x33, x34);
							t405 = t405 & t406;
							if !any(&t405) { break; }
							let mut t407 = Z2;
							i2d4adda9c378ce6a(l, lid0, t405, x32, 1u32);
							let t408 = ix_on(t405, t0);
							let t409 = ld_u64(x0b as *const u8, t408, 144);
							let t410 = ifd16ebe0544f57d1(l, lid0, t405, t409, x24, x33);
							let t411 = !t410;
							let t412 = t405 & !t411;
							let mut t413: R<2> = t411;
							if any(&t412) {
								let t414 = iaa36623fc8e65998(l, lid0, t412, x0b, x0i, x1, x6, x24, x33, x8);
								let t415 = !t414;
								t413 = bsl_r(t412, t415, t413);
							}
							let t416 = t405 & !t413;
							let mut t417: R<2> = t413;
							if any(&t416) {
								let t418 = i0014a771fc8fa07b(l, lid0, t416, x0b, x0i, x1, x6, x33, 1i32);
								let t419 = !t418;
								t417 = bsl_r(t416, t419, t417);
							}
							let t420 = t405 & t417;
							if any(&t420) {
								t407 = t407 | t420;
							}
							let t421: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t405[r], live[r]), t407[r])));
							if any(&t421) {
								let t422 = i8a3a34e3cb3a208a(l, lid0, t421, x0b, x0i, x1, x6, x5, x33, x26, x24, x3, x4, x7);
								x7 = bsl_r(t421, t422, x7);
								let t423 = cgt_r(x7, t6);
								let t424: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x2 { u32::MAX } else { 0 }), t423[r])));
								let t425 = t421 & t424;
								{
									res = bsl_r(t425, x7, res);
									live = live & !t425;
								}
							}
							let t426 = t405 & live;
							let t427 = x33;
							x33 = x33 - t426;
							t405 = t405 & live;
						}
						if any(&live) {
							let t428 = ceq_r(x23, t12);
							let t429 = !x29;
							let t430 = t428 | t429;
							let t431 = live & t430;
							{
								res = bsl_r(t431, x7, res);
								live = live & !t431;
							}
							if any(&live) {
								x35 = bsl_r(live, x24, x35);
								let mut t432 = live;
								loop {
									let t433 = cne_r(x35, t12);
									let t434 = cne_r(x35, x23);
									let t435 = t433 & t434;
									t432 = t432 & t435;
									if !any(&t432) { break; }
									let t436 = ix_on(t432, t0);
									let t437 = ld_u64(x0b as *const u8, t436, 144);
									let t438 = ief9a5e5d927dcf60(l, lid0, t432, t437, x35);
									let t439 = iota(0u32);
									let t440 = ix_on(t432, t439);
									let t441 = ld_u32((t438.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t440, 80);
									x35 = bsl_r(t432, t441, x35);
								}
								let t442 = ceq_r(x35, x23);
								let t443 = live & t442;
								if any(&t443) {
									x35 = x24;
									let mut t444 = t443;
									loop {
										let t445 = cne_r(x35, x23);
										t444 = t444 & t445;
										if !any(&t444) { break; }
										let mut t446 = Z2;
										let t447 = ix_on(t444, t0);
										let t448 = ld_u64(x0b as *const u8, t447, 144);
										let t449 = ief9a5e5d927dcf60(l, lid0, t444, t448, x35);
										x37 = 0u32;
										let t450: R<2>;
										let t451 = bits(&t444);
										if t451.count_ones() <= 2 {
											let mut t452 = [0u32; 8];
											let mut t453 = t451;
											while t453 != 0 {
												let j = t453.trailing_zeros() as usize;
												t453 &= t453 - 1;
												let t454: *const u8 = ((t449.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t455 = i81b359a77dc94dac(l, lid0, splat(u32::MAX), t454);
												t452[j] = t455;
											}
											t450 = regs2(t452);
										} else {
											t450 = i3236d08c000a06c2(l, lid0, t444, t449.as_ptr() as *const u8, 0u32);
										}
										x38 = t450;
										let mut t456 = t444;
										loop {
											let t457 = splat(x37);
											let t458 = clt_r(t457, x38);
											t456 = t456 & t458;
											if !any(&t456) { break; }
											let mut t459 = Z2;
											i2d4adda9c378ce6a(l, lid0, t456, x32, 1u32);
											let t460 = ix_on(t456, t0);
											let t461 = ld_u64(x0b as *const u8, t460, 144);
											let t462 = splat(x37);
											x39 = idab68e9c429e9cd7(l, lid0, t456, t461, t449.as_ptr() as *const u8, 0u32, t462);
											let t463 = ceq_r(x39, t12);
											let t464 = cge_r(x39, x25);
											let t465 = t463 | t464;
											let t466 = t456 & !t465;
											let mut t467: R<2> = t465;
											if any(&t466) {
												let t468 = ix_on(t466, t0);
												let t469 = ld_u64(x0b as *const u8, t468, 144);
												let t470 = iota(0u32);
												let t471 = ix_on(t466, t470);
												let t472 = ld_u32((t449.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t471, 80);
												let t473 = ifd16ebe0544f57d1(l, lid0, t466, t469, t472, x39);
												let t474 = !t473;
												t467 = bsl_r(t466, t474, t467);
											}
											let t475 = t456 & !t467;
											let mut t476: R<2> = t467;
											if any(&t475) {
												let t477 = iaa36623fc8e65998(l, lid0, t475, x0b, x0i, x1, x6, x23, x39, x8);
												let t478 = !t477;
												t476 = bsl_r(t475, t478, t476);
											}
											let t479 = t456 & !t476;
											let mut t480: R<2> = t476;
											if any(&t479) {
												let t481 = i0014a771fc8fa07b(l, lid0, t479, x0b, x0i, x1, x6, x39, -1i32);
												let t482 = !t481;
												t480 = bsl_r(t479, t482, t480);
											}
											let t483 = t456 & t480;
											if any(&t483) {
												t459 = t459 | t483;
											}
											let t484: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t456[r], live[r]), t459[r])));
											if any(&t484) {
												let t485: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x26[r])))));
												let t486 = i8a3a34e3cb3a208a(l, lid0, t484, x0b, x0i, x1, x6, x5, x39, t485, x23, x3, x4, x7);
												x7 = bsl_r(t484, t486, x7);
												let t487 = cgt_r(x7, t6);
												let t488: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x2 { u32::MAX } else { 0 }), t487[r])));
												let t489 = t484 & t488;
												{
													res = bsl_r(t489, x7, res);
													live = live & !t489;
												}
											}
											let t490 = t456 & live;
											let t491 = x37;
											x37 = x37.wrapping_add(1u32);
											t456 = t456 & live;
										}
										let t492: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t444[r], live[r]), t446[r])));
										if any(&t492) {
											let t493 = iota(0u32);
											let t494 = ix_on(t492, t493);
											let t495 = ld_u32((t449.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t494, 80);
											x35 = bsl_r(t492, t495, x35);
										}
										let t496 = t444 & live;
										t444 = t444 & live;
									}
									let t497 = t443 & live;
									if any(&t497) {
										res = bsl_r(t497, x7, res);
										live = live & !t497;
									}
								}
								if any(&live) {
									x40 = 0u32;
									let mut t498 = live;
									loop {
										let t499 = splat(x40);
										let t500 = clt_r(t499, x25);
										t498 = t498 & t500;
										if !any(&t498) { break; }
										let mut t501 = Z2;
										i2d4adda9c378ce6a(l, lid0, t498, x32, 1u32);
										let t502 = ix_on(t498, t0);
										let t503 = ld_u64(x0b as *const u8, t502, 144);
										let t504 = splat(x40);
										let t505 = ifd16ebe0544f57d1(l, lid0, t498, t503, x23, t504);
										let t506 = !t505;
										let t507 = t498 & !t506;
										let mut t508: R<2> = t506;
										if any(&t507) {
											let t509 = ix_on(t507, t0);
											let t510 = ld_u64(x0b as *const u8, t509, 144);
											let t511 = splat(x40);
											let t512 = ifd16ebe0544f57d1(l, lid0, t507, t510, x24, t511);
											t508 = bsl_r(t507, t512, t508);
										}
										let t513 = t498 & !t508;
										let mut t514: R<2> = t508;
										if any(&t513) {
											let t515 = splat(x40);
											let t516 = iaa36623fc8e65998(l, lid0, t513, x0b, x0i, x1, x6, x23, t515, x8);
											let t517 = !t516;
											t514 = bsl_r(t513, t517, t514);
										}
										let t518 = t498 & !t514;
										let mut t519: R<2> = t514;
										if any(&t518) {
											let t520 = splat(x40);
											let t521 = i0014a771fc8fa07b(l, lid0, t518, x0b, x0i, x1, x6, t520, -1i32);
											let t522 = !t521;
											t519 = bsl_r(t518, t522, t519);
										}
										let t523 = t498 & t519;
										if any(&t523) {
											t501 = t501 | t523;
										}
										let t524: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t498[r], live[r]), t501[r])));
										if any(&t524) {
											let t525: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x26[r])))));
											let t526 = splat(x40);
											let t527 = i8a3a34e3cb3a208a(l, lid0, t524, x0b, x0i, x1, x6, x5, t526, t525, x23, x3, x4, x7);
											x7 = bsl_r(t524, t527, x7);
											let t528 = cgt_r(x7, t6);
											let t529: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x2 { u32::MAX } else { 0 }), t528[r])));
											let t530 = t524 & t529;
											{
												res = bsl_r(t530, x7, res);
												live = live & !t530;
											}
										}
										let t531 = t498 & live;
										let t532 = x40;
										x40 = x40.wrapping_add(1u32);
										t498 = t498 & live;
									}
									if any(&live) {
										res = bsl_r(live, x7, res);
										live = live & !live;
									}
								}
							}
						}
					}
				}
			}
		}
	}
	res
}

/// `src_item`.
pub(super) unsafe fn i34745592fda252a6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, mut x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> [[u8; 80]; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x4 = [0u8; 80];
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z2;
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = i73e42819266dde6d(l, lid0, live, a0, a1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
	x5 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = t1 & t2;
		if !any(&t1) { break; }
		x6 = ((x4.as_mut_ptr() as *const u8).wrapping_add(48usize) as *const u32).read_unaligned().wrapping_sub(((x4.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
		let t3: R<2>;
		let t4 = bits(&t1);
		if t4.count_ones() <= 2 {
			let mut t5 = [0u32; 8];
			let mut t6 = t4;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = i90ec3571dd8c45c9(l, lid0, splat(u32::MAX), x4.as_mut_ptr() as *const u8);
				t5[j] = t7;
			}
			t3 = regs2(t5);
		} else {
			let t8 = i90ec3571dd8c45c9(l, lid0, t1, x4.as_mut_ptr() as *const u8);
			t3 = splat(t8);
		}
		x7 = t3;
		let t9 = splat(x6);
		let t10 = t9 + x7;
		let t11 = clt_r(x1, t10);
		let t12 = splat(if x5.wrapping_add(1u32) == a2 { u32::MAX } else { 0 });
		let t13 = t11 | t12;
		let t14 = t1 & t13;
		if any(&t14) {
			let t15 = splat(x6);
			let t16 = cge_r(x1, t15);
			(*x3) = bsl_r(t14, t16, *x3);
			let mut t17 = Z2;
			let t18 = t14 & (*x3);
			let t19 = t14 & !(*x3);
			if any(&t18) {
				let t20: R<2>;
				let t21 = bits(&t18);
				if t21.count_ones() <= 2 {
					let mut t22 = [0u32; 8];
					let mut t23 = t21;
					while t23 != 0 {
						let j = t23.trailing_zeros() as usize;
						t23 &= t23 - 1;
						let t24: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
						let t25 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), t24);
						t22[j] = t25;
					}
					t20 = regs2(t22);
				} else {
					let t26: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
					let t27 = i155e2e3d3c310fd2(l, lid0, t18, t26);
					t20 = splat(t27);
				}
				let t28 = t20 + x1;
				let t29 = splat(x6);
				let t30 = t28 - t29;
				let t31: R<4>;
				let t32 = bits(&t18);
				if t32.count_ones() <= 2 {
					let t33 = words2(t30);
					let mut t34 = [0u32; 16];
					let mut t35 = t32;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
						let t37 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), t36, t33[j], 1u32);
						t34[j] = vgetq_lane_u32::<0>(t37[0]);
						t34[8 + j] = vgetq_lane_u32::<0>(t37[2]);
					}
					t31 = regs4(t34);
				} else {
					let t38: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
					let t39 = splat64(t38 as usize as u64);
					let t40 = splat(1u32);
					t31 = iafb2cfadabd7f763(l, lid0, t18, t39, t30, t40);
				}
				let t41: R<2> = lo(t31);
				t17 = bsl_r(t18, t41, t17);
			}
			{
				let t42 = splat(((x4.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
				let t43 = t42 + x1;
				t17 = bsl_r(t19, t43, t17);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t14, t17, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			let t44 = words2(t14);
			for j in 0..8 { if t44[j] != 0 { res[j] = ((x4.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned(); } }
			live = live & !t14;
		}
		let t45 = t1 & live;
		if any(&t45) {
			let t46 = splat(x6);
			let t47 = t46 + x7;
			x1 = x1 - t47;
			let t48 = i73e42819266dde6d(l, lid0, t45, a0, ((x4.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
			if any(&t45) { core::ptr::copy(t48.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
		}
		let t49 = t1 & live;
		let t50 = x5;
		x5 = x5.wrapping_add(1u32);
		t1 = t1 & live;
	}
	res
}

/// `runs_diff`.
pub(super) unsafe fn i348306eb0544d8ea(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(600u64);
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3 = t2 * x1;
	let t4: R<2> = lo(t3);
	let t5 = t1 + cat_w(t4, Z2);
	let t6 = x0 + t5;
	sta_u32(t6, live, x2);
	ia88977b638cc9115(l, lid0, live, x0, x1, x2);
}

/// `delta_sort_start`.
#[inline]
pub(super) unsafe fn i3493ef7f7b80f384(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add((x1 as u64) as usize) as *mut u32).write_unaligned(64u32);
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
}

/// `rr_sym_value`.
pub(super) unsafe fn i34a3946713e3b5e1(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 36], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i7ee35b1b067c6292(l, lid0, live, &mut (*x0), x1);
	let t1 = t0 + splat64(4u64);
	let t2 = (*x0)[2] + t1;
	res = lda_u32(t2, live);
	return res;
}

/// `order_open_items_n`.
pub(super) unsafe fn i34a60ddd1d2ce5d7(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_136: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i8ad9f81663debd9f(l, lid0, live, arg0, x1, x2);
	x6_136 = (t0.as_ptr().wrapping_add(136) as *const bool).read_unaligned();
	x7 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_136 {
		t1 = 0u32;
	} else {
		t1 = 1u32;
	}
	res = t1;
	return res;
}

/// `wv_growsw`.
#[inline]
pub(super) unsafe fn i34b49ad040341e56(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let [mut x4, mut x5, mut x6] = [Z2; 3];
	let [mut x7, mut x8] = [Z4; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = splat(x1);
	let t1 = splat(x2);
	let t2 = splat(u32::MAX);
	res = ie425f0496a5808a2(l, lid0, t2, x0, t0, t1, x3, &mut x4, &mut x7, &mut x5, &mut x8, &mut x6);
	return res;
}

/// `consolidate_enckeys_items_inner`.
pub(super) unsafe fn i34cfe6c40086391f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i494c2b49e2845308(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i494c2b49e2845308(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `text_next`.
pub(super) unsafe fn i34e4134dbb25b0cc(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>, x2: &mut R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 56);
	let t3 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t2);
	let t4 = live & t3;
	{
		let t5 = Z2;
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 56);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
		let t9 = splat(1u32);
		let t10 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t11: R<2> = lo(t8);
		let t12 = t7 + cat_w(t11, Z2);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 56);
		let t15: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t14[r])));
		let t16 = splat(92u32);
		let t17 = cne_r(x3, t16);
		let t18 = t15 | t17;
		let t19 = live & t18;
		if any(&t19) {
			let t20 = splat(128u32);
			let t21 = clt_r(x3, t20);
			let mut t22 = Z2;
			let t23 = t19 & t21;
			let t24 = t19 & !t21;
			{
				t22 = bsl_r(t23, t9, t22);
			}
			{
				let t25 = splat(224u32);
				let t26 = clt_r(x3, t25);
				let mut t27 = Z2;
				let t28 = t24 & t26;
				let t29 = t24 & !t26;
				{
					let t30 = splat(2u32);
					t27 = bsl_r(t28, t30, t27);
				}
				{
					let t31 = splat(240u32);
					let t32 = clt_r(x3, t31);
					let mut t33 = Z2;
					let t34 = t29 & t32;
					let t35 = t29 & !t32;
					{
						let t36 = splat(3u32);
						t33 = bsl_r(t34, t36, t33);
					}
					{
						let t37 = splat(4u32);
						t33 = bsl_r(t35, t37, t33);
					}
					t27 = bsl_r(t29, t33, t27);
				}
				t22 = bsl_r(t24, t27, t22);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t19, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40 = clt_r(t39, x4);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 56);
				let t43 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t42);
				let t44 = t40 & t43;
				t38 = t38 & t44;
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 56);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t48 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t38, t48, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t49: R<2> = lo(t47);
				let t50 = t46 + cat_w(t49, Z2);
				let t51 = lda_u8(t50, t38);
				let t52: R<2> = R(core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t53 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] | t52;
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t38, t53, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
				let t54 = t38 & live;
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t19, x4, res);
			live = live & !t19;
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 56);
			let t58 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t57);
			let t59 = live & t58;
			if any(&t59) {
				let t60 = iccbc0c3bac0a0114(l, lid0, t59, t16, &mut (*x2));
				res = bsl_r(t59, t60, res);
				live = live & !t59;
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 56);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t64 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t64, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t65: R<2> = lo(t63);
				let t66 = t62 + cat_w(t65, Z2);
				x6 = lda_u8(t66, live);
				let t67 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t68: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[r])));
				let t69: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[r])));
				let t70: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[r])));
				let t71: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[r])));
				let t72: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[r])));
				let t73: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t72[r])));
				let t74 = t73;
				't75: {
					let t76: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], Z))));
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = iccbc0c3bac0a0114(l, lid0, t76, t77, &mut (*x2));
						res = bsl_r(t76, t78, res);
						live = live & !t76;
					}
					let t79: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(1)))));
					if any(&t79) {
						let t80 = iccbc0c3bac0a0114(l, lid0, t79, t16, &mut (*x2));
						res = bsl_r(t79, t80, res);
						live = live & !t79;
					}
					let t81: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(2)))));
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = iccbc0c3bac0a0114(l, lid0, t81, t82, &mut (*x2));
						res = bsl_r(t81, t83, res);
						live = live & !t81;
					}
					let t84: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(3)))));
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = iccbc0c3bac0a0114(l, lid0, t84, t85, &mut (*x2));
						res = bsl_r(t84, t86, res);
						live = live & !t84;
					}
					let t87: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(4)))));
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = iccbc0c3bac0a0114(l, lid0, t87, t88, &mut (*x2));
						res = bsl_r(t87, t89, res);
						live = live & !t87;
					}
					let t90: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(5)))));
					if any(&t90) {
						let t91 = ic1a4fc52f02c81ab(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = bsl_r(t90, t91, x7);
						let t92 = splat(4294967295u32);
						let t93 = ceq_r(x7, t92);
						let mut t94 = Z2;
						let t95 = t90 & t93;
						let t96 = t90 & !t93;
						{
							t94 = bsl_r(t95, t92, t94);
						}
						if any(&t96) {
							let t97 = iccbc0c3bac0a0114(l, lid0, t96, x7, &mut (*x2));
							t94 = bsl_r(t96, t97, t94);
						}
						res = bsl_r(t90, t94, res);
						live = live & !t90;
					}
					let t98: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t74[r], vdupq_n_u32(6)))));
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
						let t100 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] - t9;
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t98, t100, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
						let t101 = iccbc0c3bac0a0114(l, lid0, t98, t16, &mut (*x2));
						res = bsl_r(t98, t101, res);
						live = live & !t98;
					}
				}
			}
		}
	}
	res
}

/// `house_header_inner`.
pub(super) unsafe fn i34ef0ea34a6959a3(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i1d8114d53f61549b(l, lid0, live, t11, arg2.wrapping_add(16usize), 16u32);
		if ((((((arg2.wrapping_add(144usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t12.wrapping_add(344usize) as *mut u32).write_unaligned(7u32);
			let t13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t13.wrapping_add(348usize) as *mut u32).write_unaligned(4294967295u32);
			let t14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t14.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t15.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t16.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t17.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t18 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t18.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t19.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t20 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t20.wrapping_add(376usize) as *mut u32).write_unaligned(16843009u32);
			let t21 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t21.wrapping_add(380usize) as *mut u32).write_unaligned(65792u32);
			let t22 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t22.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t23 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t23.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t24 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t24.wrapping_add(392usize) as *mut u32).write_unaligned(50462976u32);
			let t25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t25.wrapping_add(396usize) as *mut u32).write_unaligned(394500u32);
			let t26 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t26.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t27 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t27.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t28 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t28.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t29 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t29.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t30 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t30.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t31 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t31.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t32 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t32.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t33 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t33.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t34 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t34.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t35 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t35.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t36 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t36.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t37 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t37.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t38 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t38.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t39 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t39.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t40 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t40.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t41 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t41.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t42 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t42.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t43 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t43.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t44 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t45 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t44, (t45.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `rr_nodes`.
#[inline]
pub(super) unsafe fn i3564456b4c7d24f6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(40usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `delta_first`.
#[inline]
pub(super) unsafe fn i3582eea3a10c77e6(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = i17446045e25d06db(l, lid0, arg5, x1);
	res = (t0.wrapping_add(3u64.wrapping_mul(4u64) as usize).wrapping_add((x2 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `ch_pv_arity`.
pub(super) unsafe fn i35a848111d7b979d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967294u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = iota(x2i);
		let t4 = ix_on(t2, t3);
		let t5 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t4, 56);
		let t6: R<2>;
		let t7 = bits(&t2);
		if t7.count_ones() <= 2 {
			let t8 = words4(x1);
			let t9 = words2(t5);
			let mut t10 = [0u32; 8];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j], 16u32);
				t10[j] = t12;
			}
			t6 = regs2(t10);
		} else {
			t6 = i1d6107b802806e0e(l, lid0, t2, x1, t5, 16u32);
		}
		let t13: R<2>;
		let t14 = bits(&t2);
		if t14.count_ones() <= 2 {
			let t15 = words2(t6);
			let mut t16 = [0u32; 8];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = iad66f4e48ed3ecd0(l, lid0, splat(u32::MAX), t15[j]);
				t16[j] = t18;
			}
			t13 = regs2(t16);
		} else {
			t13 = i61ffaba85f7e2bd3(l, lid0, t2, t6);
		}
		res = bsl_r(t2, t13, res);
		live = live & !t2;
	}
	if any(&live) {
		x4 = ia0f9e7cde2b8dff1(l, lid0, live, x0, x1, x2b, x2i, x3);
		let t19 = splat(4294967295u32);
		let t20 = cne_r(x4, t19);
		let t21 = live & t20;
		if any(&t21) {
			let t22: R<2>;
			let t23 = bits(&t21);
			if t23.count_ones() <= 2 {
				let t24 = words4(x1);
				let t25 = words2(x4);
				let mut t26 = [0u32; 8];
				let mut t27 = t23;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], 12u32);
					t26[j] = t28;
				}
				t22 = regs2(t26);
			} else {
				t22 = i1d6107b802806e0e(l, lid0, t21, x1, x4, 12u32);
			}
			let t29 = splat(1u32);
			let t30 = t22 + t29;
			res = bsl_r(t21, t30, res);
			live = live & !t21;
		}
		if any(&live) {
			let t31 = iota(x2i);
			let t32 = ix_on(live, t31);
			let t33 = ld_u64(x2b as *const u8, t32, 56);
			let t34 = ix_on(live, t31);
			let t35 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t34, 56);
			let t36 = i13051206617fb895(l, lid0, live, x0, x3);
			let t37 = i01879d3765351561(l, lid0, live, x0, x3);
			let t38 = icfb3d2082cf714c9(l, lid0, live, x0, t33, t35, t36, t37);
			res = bsl_r(live, t38, res);
			live = live & !live;
		}
	}
	res
}

/// `clif_f16_size`.
pub(super) unsafe fn i35bc10ea8643afa1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	x3 = ie00bdf17a9f084ef(l, lid0, live, x0, x1, x2);
	let t0 = splat(1u32);
	let t1 = lo(x3) & t0;
	let t2 = ne64(cat_w(t1, Z2), splat64(0u64));
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		t3 = bsl_r(t4, t0, t3);
	}
	if any(&t5) {
		let t6 = shr64(x3, 1u64 as u32);
		let t7: R<2> = lo(t6);
		let t8: R<2>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = words2(t7);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i510e486e7e244b00(l, lid0, splat(u32::MAX), t10[j], 1u32);
				t11[j] = t13;
			}
			t8 = regs2(t11);
		} else {
			t8 = i5e81ecd502428075(l, lid0, t5, t7, t0);
		}
		t3 = bsl_r(t5, t8, t3);
	}
	res = t3;
	return res;
}

/// `text_same`.
pub(super) unsafe fn i35ceaaddb4ee9348(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> R<2> {
	let mut x2 = [[0u8; 40]; 8];
	let mut x3 = [[0u8; 40]; 8];
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i1f71eeb1ac36348e(l, lid0, live, x0);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(t0.as_ptr(), ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *mut u8, 40); } }
	let t2 = i1f71eeb1ac36348e(l, lid0, live, x1);
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { core::ptr::copy(t2.as_ptr(), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *mut u8, 40); } }
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = t4 & t5;
		if !any(&t4) { break; }
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10: *const u8 = ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t11 = i3f8c6069bb6b026a(l, lid0, t10);
				t8[j] = t11 as u32;
			}
			t6 = regs2(t8);
		} else {
			t6 = i19d308f22aa905f3(l, lid0, t4, x2.as_mut_ptr() as *const u8, 0u32);
		}
		x4 = t6;
		let t12: R<2>;
		let t13 = bits(&t4);
		if t13.count_ones() <= 2 {
			let mut t14 = [0u32; 8];
			let mut t15 = t13;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16: *const u8 = ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t17 = i3f8c6069bb6b026a(l, lid0, t16);
				t14[j] = t17 as u32;
			}
			t12 = regs2(t14);
		} else {
			t12 = i19d308f22aa905f3(l, lid0, t4, x3.as_mut_ptr() as *const u8, 0u32);
		}
		x5 = t12;
		let t18 = cne_r(x4, x5);
		let t19 = t4 & t18;
		{
			let t20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t19, t20, res);
			live = live & !t19;
		}
		let t21 = t4 & live;
		if any(&t21) {
			let t22 = splat(0i32 as u32);
			let t23: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t22[r]))));
			let t24 = t21 & t23;
			{
				let t25 = splat((-1i32) as u32);
				let t26 = ceq_r(x4, t25);
				res = bsl_r(t24, t26, res);
				live = live & !t24;
			}
		}
		let t27 = t4 & live;
		t4 = t4 & live;
	}
	res
}

/// `st_rel`.
#[inline]
pub(super) unsafe fn i363b06b5ed58c25c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `runs_claim`.
pub(super) unsafe fn i365322609480ee58(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut x2: u32 = 0;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x3 = i10f8f4ce6b9f29da(l, lid0, live, x0.wrapping_add(336usize), x1);
	let t0 = splat(x1);
	let t1 = x3 + t0;
	let t2 = splat(x2);
	let t3 = cgt_r(t1, t2);
	let t4 = live & t3;
	if any(&t4) {
		let t5 = splat(x1);
		let t6 = x3 + t5;
		let t7 = splat(x2);
		let t8 = cgt_r(x3, t7);
		let mut t9 = Z2;
		let t10 = t4 & t8;
		let t11 = t4 & !t8;
		{
			t9 = bsl_r(t10, x3, t9);
		}
		{
			let t12 = splat(x2);
			t9 = bsl_r(t11, t12, t9);
		}
		let t13 = t6 - t9;
		let t14 = splat64(x0.wrapping_add(340usize) as usize as u64);
		let t15 = i1e5b5188ef48fa5e(l, lid0, t4, t14, t13);
		let t16 = splat(4294967295u32);
		res = bsl_r(t4, t16, res);
		live = live & !t4;
	}
	if any(&live) {
		res = bsl_r(live, x3, res);
		live = live & !live;
	}
	res
}

/// `cache_open_open_items_n`.
#[inline]
pub(super) unsafe fn i36c058eb18e83913(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `packed_perm`.
pub(super) unsafe fn i36d67f34075042e9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut x3: u32 = 0;
	let mut x4 = Z2;
	let mut x2 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	let t1 = i1c43e472eaa43ec5(l, lid0, live, x0, t0, 8u32);
	let t2: R<2> = lo(t1);
	x2 = x0 + cat_w(t2, Z2);
	let t3 = addrs_w(x2, live);
	x3 = 0u32;
	let t4 = x0 + splat64(12u64);
	x4 = lda_u32(t4, live);
	let mut t5 = live;
	loop {
		let t6 = splat(x3);
		let t7 = clt_r(t6, x4);
		t5 = t5 & t7;
		if !any(&t5) { break; }
		let t8 = x2 + splat64(x3.wrapping_mul(200u32) as u64);
		let t9: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add((x3.wrapping_mul(200u32) as u64) as u64 as usize));
		let t10 = t8 + splat64(0u64);
		let t11: [usize; 8] = core::array::from_fn(|j| t9[j].wrapping_add(0u64 as u64 as usize));
		let t12 = ldj_u32(|j| (t11[j] as *const u8) as *const u8);
		let t13 = ceq_r(t12, x1);
		let t14 = t5 & t13;
		{
			let t15 = x2 + splat64(x3.wrapping_mul(200u32) as u64);
			let t16: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add((x3.wrapping_mul(200u32) as u64) as u64 as usize));
			res = bsl_w(t14, t15, res);
			live = live & !t14;
		}
		let t17 = t5 & live;
		let t18 = x3;
		x3 = x3.wrapping_add(1u32);
		t5 = t5 & live;
	}
	if any(&live) {
		let t19 = splat64(0u64);
		res = bsl_w(live, t19, res);
		live = live & !live;
	}
	res
}

/// `ch_fn_entries`.
pub(super) unsafe fn i36f2b86f912bc539(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let [mut x2, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x0 as usize as u64);
	let t1 = splat(1u32);
	let t2 = i964e6830cbee7fa4(l, lid0, live, t0, x1, t1);
	let t3: R<2> = R(core::array::from_fn(|r| vshlq_u32(t2[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t4 = splat(255u32);
	x2 = t3 & t4;
	x3 = 1u32;
	loop {
		if !(x3 < 3u32) { break; }
		let t5 = splat64(x0 as usize as u64);
		let t6 = splat(1u32.wrapping_add(x3));
		x4 = i964e6830cbee7fa4(l, lid0, live, t5, x1, t6);
		let t7 = Z2;
		let t8 = cne_r(x4, t7);
		let t9: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
		let t10 = splat(15u32);
		let t11 = t9 & t10;
		let t12 = cgt_r(t11, x2);
		let t13 = t8 & t12;
		let t14 = live & t13;
		{
			let t15: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
			let t16 = t15 & t10;
			x2 = bsl_r(t14, t16, x2);
		}
		let t17 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = x2 + t1;
	return res;
}

/// `rr_of`.
pub(super) unsafe fn i36f569fabe94e15a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: *const u8, x3: u64, x4: u64, x5: *const u8, x6: *const u8) -> [u8; 176] {
	let mut x7 = [0u8; 176];
	let mut live = k;
	let mut res: [u8; 176] = [0u8; 176];
	if !any(&live) { return res; }
	((x7.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x0.wrapping_add(x1 as usize));
	((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x2.wrapping_add(x3 as usize));
	((x7.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x5);
	((x7.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x6);
	((x7.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
	let t0: *const u8 = ((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const *const u8).read_unaligned();
	if90ce4306912dfb4(l, lid0, live, t0, x4, (x7.as_mut_ptr() as *const u8).wrapping_add(40usize));
	res = ((x7.as_mut_ptr() as *const u8) as *const [u8; 176]).read_unaligned();
	return res;
}

/// `clif_col_sealed`.
#[inline(never)]
pub(super) unsafe fn i3743a8111a6dfa94(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> u64 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut x7: u64 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11: u32 = 0;
	let mut x12: u64 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u64 = 0;
	let mut x16: u64 = 0;
	let mut x17: u64 = 0;
	let mut x18: u64 = 0;
	let mut x19: u64 = 0;
	let mut x20: u64 = 0;
	let mut x21: u32 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut x25: u64 = 0;
	let mut x26: u64 = 0;
	let mut x27: u32 = 0;
	let mut x28: u64 = 0;
	let mut x29: u64 = 0;
	let mut x30: u64 = 0;
	let mut x31: u8 = 0;
	let mut x32: u64 = 0;
	let mut x33: u8 = 0;
	let mut x34: u64 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u8 = 0;
	let mut x41: u64 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: u64 = 0;
	let mut x47: u64 = 0;
	let mut x48: u64 = 0;
	let mut x49: u64 = 0;
	let mut x50: u32 = 0;
	let mut x51: u64 = 0;
	let mut x52: u64 = 0;
	let mut x53: u64 = 0;
	let mut x54: u64 = 0;
	let mut x55: u64 = 0;
	let mut x56: u8 = 0;
	let mut x57: u64 = 0;
	let mut x58: u64 = 0;
	let mut x59: u64 = 0;
	let mut x60: u64 = 0;
	let mut x61: u64 = 0;
	let mut x62: u64 = 0;
	let mut x63: u8 = 0;
	let mut x64: u64 = 0;
	let mut x65: u64 = 0;
	let mut x66: u32 = 0;
	let mut x67: u32 = 0;
	let mut x68: u32 = 0;
	let mut x69: u32 = 0;
	let mut x70: u64 = 0;
	let mut x71: u64 = 0;
	let mut x72: u64 = 0;
	let mut x73: u64 = 0;
	let mut x74: u32 = 0;
	let mut x75: u64 = 0;
	let mut x76: u64 = 0;
	let mut x77: u64 = 0;
	let mut x78: u64 = 0;
	let mut x79: u64 = 0;
	let mut x80: u64 = 0;
	let mut x81: u64 = 0;
	let mut x82: u64 = 0;
	let mut x83: u8 = 0;
	let mut x84: u32 = 0;
	let mut x85: u64 = 0;
	let mut x86: u64 = 0;
	let mut x87: u64 = 0;
	let mut x88: u8 = 0;
	let mut x89: u64 = 0;
	let mut x90: u32 = 0;
	let mut x91: u64 = 0;
	let mut x92: u32 = 0;
	let mut x93: u32 = 0;
	let mut x94: u32 = 0;
	let mut x95: u32 = 0;
	let mut x96: u32 = 0;
	let mut x97: u64 = 0;
	let mut x98: u64 = 0;
	let mut x99: u64 = 0;
	let mut x100: u8 = 0;
	let mut x101: u64 = 0;
	let mut x102: u64 = 0;
	let mut x103: u64 = 0;
	let mut x104: u32 = 0;
	let mut x105: u32 = 0;
	let mut x106: u32 = 0;
	let mut x107: u32 = 0;
	let mut x108: u64 = 0;
	let mut x109: u64 = 0;
	let mut x110: u64 = 0;
	let mut x111: u64 = 0;
	let mut x112: u32 = 0;
	let mut x113: u64 = 0;
	let mut x114: u64 = 0;
	let mut x115: u64 = 0;
	let mut x116: u8 = 0;
	let mut x117: u64 = 0;
	let mut x118: u64 = 0;
	let mut x119: u64 = 0;
	let mut x120: u64 = 0;
	let mut x121: u64 = 0;
	let mut x122: u64 = 0;
	let mut x123: u32 = 0;
	let mut x124: u32 = 0;
	let mut x125: u32 = 0;
	let mut x126: u32 = 0;
	let mut x127: u64 = 0;
	let mut x128: u64 = 0;
	let mut x129: u64 = 0;
	let mut x130: u64 = 0;
	let mut x131: u32 = 0;
	let mut x132: u64 = 0;
	let mut x133: u64 = 0;
	let mut x134: u64 = 0;
	let mut x135: u64 = 0;
	let mut x136: u64 = 0;
	let mut x137: u8 = 0;
	let mut x138: u32 = 0;
	let mut x139: u64 = 0;
	let mut x140: u64 = 0;
	let mut x141: u64 = 0;
	let mut x142: u64 = 0;
	let mut x143: u8 = 0;
	let mut x144: u64 = 0;
	let mut x145: u64 = 0;
	let mut x146: u64 = 0;
	let mut x147: u32 = 0;
	let mut x148: u32 = 0;
	let mut x149: u32 = 0;
	let mut x150: u32 = 0;
	let mut x151: u64 = 0;
	let mut x152: u64 = 0;
	let mut x153: u64 = 0;
	let mut x154: u64 = 0;
	let mut x155: u32 = 0;
	let mut x156: u64 = 0;
	let mut x157: u64 = 0;
	let mut x158: u64 = 0;
	let mut x159: u32 = 0;
	let mut x160: u32 = 0;
	let mut x161: u32 = 0;
	let mut x162: u32 = 0;
	let mut x163: u32 = 0;
	let mut x164: u32 = 0;
	let mut x165: u64 = 0;
	let mut x166: u32 = 0;
	let mut x167: u32 = 0;
	let mut x168: u32 = 0;
	let mut x169: u32 = 0;
	let mut x170: u64 = 0;
	let mut x171: u64 = 0;
	let mut x172: u64 = 0;
	let mut x173: u64 = 0;
	let mut x174: u32 = 0;
	let mut x175: u64 = 0;
	let mut x176: u64 = 0;
	let mut x177: u64 = 0;
	let mut x178: u64 = 0;
	let mut x179: u64 = 0;
	let mut x180: u32 = 0;
	let mut x181: u64 = 0;
	let mut x182: u64 = 0;
	let mut x183: u64 = 0;
	let mut x184: u64 = 0;
	let mut x185: u8 = 0;
	let mut x186: u64 = 0;
	let mut x187: u64 = 0;
	let mut x188: u32 = 0;
	let mut x189: u64 = 0;
	let mut x190: u32 = 0;
	let mut x191: u32 = 0;
	let mut x192: u32 = 0;
	let mut x193: u32 = 0;
	let mut x194: u32 = 0;
	let mut x195: u32 = 0;
	let mut x196: u64 = 0;
	let mut x197: u64 = 0;
	let mut x198: u64 = 0;
	let mut x199: u64 = 0;
	let mut x200: u64 = 0;
	let mut x201: u64 = 0;
	let mut x202: u64 = 0;
	let mut x203: u32 = 0;
	let mut x204: u32 = 0;
	let mut x205: u32 = 0;
	let mut x206: u32 = 0;
	let mut x207: u64 = 0;
	let mut x208: u64 = 0;
	let mut x209: u64 = 0;
	let mut x210: u64 = 0;
	let mut x211: u32 = 0;
	let mut x212: u64 = 0;
	let mut x213: u64 = 0;
	let mut x214: u64 = 0;
	let mut x215: u64 = 0;
	let mut x216: u64 = 0;
	let mut x217: u32 = 0;
	let mut x218: u32 = 0;
	let mut x219: u32 = 0;
	let mut x220: u32 = 0;
	let mut x221: u64 = 0;
	let mut x222: u64 = 0;
	let mut x223: u64 = 0;
	let mut x224: u64 = 0;
	let mut x225: u32 = 0;
	let mut x226: u64 = 0;
	let mut x227: u64 = 0;
	let mut x228: u64 = 0;
	let mut x229: u64 = 0;
	let mut x230: u64 = 0;
	let mut x231: u64 = 0;
	let mut x232: u64 = 0;
	let mut x233: u64 = 0;
	let mut x234: u64 = 0;
	let mut x235: u64 = 0;
	let mut x236: u64 = 0;
	let mut x237: u8 = 0;
	let mut x238: u64 = 0;
	let mut x239: u64 = 0;
	let mut x240: u32 = 0;
	let mut x241: u32 = 0;
	let mut x242: u32 = 0;
	let mut x243: u32 = 0;
	let mut x244: u64 = 0;
	let mut x245: u64 = 0;
	let mut x246: u64 = 0;
	let mut x247: u64 = 0;
	let mut x248: u32 = 0;
	let mut x249: u64 = 0;
	let mut x250: u64 = 0;
	let mut x251: u64 = 0;
	let mut x252: u64 = 0;
	let mut x253: u64 = 0;
	let mut x254: u64 = 0;
	let mut x255: u64 = 0;
	let mut x256: u64 = 0;
	let mut x257: u64 = 0;
	let mut x258: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	x3 = 0u32;
	x4 = 0u32;
	x5 = 0u64;
	x6 = 0u32;
	x7 = 0u64;
	x8 = 0u64;
	x9 = 0u64;
	x10 = 0u64;
	x11 = 0u32;
	x12 = 0u64;
	x13 = 0u64;
	x14 = 0u64;
	x15 = 0u64;
	x16 = 0u64;
	x17 = 0u64;
	x18 = 0u64;
	x19 = 0u64;
	x20 = 0u64;
	x21 = 0u32;
	x22 = 0u64;
	x23 = 0u64;
	x24 = 0u64;
	x25 = 0u64;
	x26 = 0u64;
	x3 = x1;
	x4 = x2;
	x5 = x4 as u64;
	x6 = (x0.wrapping_add((x3 as u64) as usize) as *const u32).read_unaligned();
	x27 = (x0.wrapping_add((x3.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x7 = x27 as u64;
	x8 = (x0.wrapping_add((x3.wrapping_add(24u32) as u64) as usize) as *const u64).read_unaligned();
	x28 = 1u64;
	x29 = x28.wrapping_shl((((x7 as u32) & 63u32) as u64) as u32);
	x30 = x29.wrapping_add(18446744073709551615u64);
	x31 = (x7 >= 64u64) as u8;
	x32 = 18446744073709551615u64;
	let t0: u64;
	if ((((x31) as i32)) != (0i32)) {
		t0 = x32;
	} else {
		t0 = x30;
	}
	x9 = t0;
	x33 = (x6 == 0u32) as u8;
	if ((((x33) as i32)) != (0i32)) {
		x34 = x8;
		x10 = x34;
	} else {
		x35 = (x0.wrapping_add((x3.wrapping_add(48u32) as u64) as usize) as *const u32).read_unaligned();
		x36 = (x35 as i32) as u32;
		x37 = x3.wrapping_add(48u32);
		x38 = x37 & (18446744073709551608u64 as u32);
		x39 = x36.wrapping_mul(8u32);
		x11 = x38.wrapping_add(x39);
		x40 = (x6 == 1u32) as u8;
		if ((((x40) as i32)) != (0i32)) {
			x41 = x5.wrapping_mul(x7);
			x42 = x41.wrapping_shr(6u64 as u32) as u32;
			x43 = (x41 as u32) & 63u32;
			let t1: u32;
			if ((3u32) < (32u32)) {
				t1 = x42.wrapping_shl(3u32 as u32);
			} else {
				t1 = 0u32;
			}
			x44 = t1;
			x45 = x11.wrapping_add(x44);
			x46 = (x0.wrapping_add((x45 as u64) as usize) as *const u64).read_unaligned();
			x47 = (x0.wrapping_add((x45.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
			x48 = x46.wrapping_shr(((x43 & 63u32) as u64) as u32);
			x49 = x47.wrapping_shl(1u64 as u32);
			x50 = 63u32.wrapping_sub(x43);
			x51 = x49.wrapping_shl(((x50 & 63u32) as u64) as u32);
			x52 = x48 | x51;
			x53 = x52 & x9;
			x54 = x8.wrapping_add(x53);
			x55 = x54;
			x12 = x55;
		} else {
			x56 = (x6 == 3u32) as u8;
			if ((((x56) as i32)) != (0i32)) {
				x57 = (x0.wrapping_add((x3.wrapping_add(32u32) as u64) as usize) as *const u64).read_unaligned();
				x14 = (x0.wrapping_add((x3.wrapping_add(40u32) as u64) as usize) as *const u64).read_unaligned();
				x58 = (x57 as i64).wrapping_shr(16i64 as u32) as u64;
				x59 = x57 & 65535u64;
				x60 = x5.wrapping_mul(x58);
				x61 = x5.wrapping_mul(x59);
				x62 = x61.wrapping_shr(16u64 as u32);
				x15 = x60.wrapping_add(x62);
				x63 = (x7 == 0u64) as u8;
				x16 = x5.wrapping_mul(x7);
				if ((((x63) as i32)) != (0i32)) {
					x64 = 0u64;
					x65 = x64;
					x17 = x65;
				} else {
					x66 = x16.wrapping_shr(6u64 as u32) as u32;
					x67 = (x16 as u32) & 63u32;
					let t2: u32;
					if ((3u32) < (32u32)) {
						t2 = x66.wrapping_shl(3u32 as u32);
					} else {
						t2 = 0u32;
					}
					x68 = t2;
					x69 = x11.wrapping_add(x68);
					x70 = (x0.wrapping_add((x69 as u64) as usize) as *const u64).read_unaligned();
					x71 = (x0.wrapping_add((x69.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
					x72 = x70.wrapping_shr(((x67 & 63u32) as u64) as u32);
					x73 = x71.wrapping_shl(1u64 as u32);
					x74 = 63u32.wrapping_sub(x67);
					x75 = x73.wrapping_shl(((x74 & 63u32) as u64) as u32);
					x76 = x72 | x75;
					x77 = x76 & x9;
					x78 = x77;
					x17 = x78;
				}
				x79 = x8.wrapping_add(x15);
				x80 = x79.wrapping_add(x14);
				x81 = x80.wrapping_add(x17);
				x82 = x81;
				x13 = x82;
			} else {
				x83 = (x6 == 2u32) as u8;
				if ((((x83) as i32)) != (0i32)) {
					x84 = (x0.wrapping_add((x3.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
					x19 = x84 as u64;
					x85 = 1u64;
					x86 = x85.wrapping_shl((((x19 as u32) & 63u32) as u64) as u32);
					x87 = x86.wrapping_add(18446744073709551615u64);
					x88 = (x19 >= 64u64) as u8;
					x89 = 18446744073709551615u64;
					let t3: u64;
					if ((((x88) as i32)) != (0i32)) {
						t3 = x89;
					} else {
						t3 = x87;
					}
					x20 = t3;
					x90 = (x0.wrapping_add((x3.wrapping_add(16u32) as u64) as usize) as *const u32).read_unaligned();
					x91 = x90 as u64;
					x92 = (x0.wrapping_add((x3.wrapping_add(56u32) as u64) as usize) as *const u32).read_unaligned();
					x93 = (x92 as i32) as u32;
					x94 = x3.wrapping_add(56u32);
					x95 = x94 & (18446744073709551608u64 as u32);
					x96 = x93.wrapping_mul(8u32);
					x21 = x95.wrapping_add(x96);
					x97 = 0u64;
					x98 = x97;
					x99 = x91;
					x22 = x98;
					x23 = x99;
					't4: loop {
						if !(1i32 != 0) { break; }
						't5: {
							x25 = x23.wrapping_sub(x22);
							x100 = (x25 > 1u64) as u8;
							if ((((x100) as i32)) != (0i32)) {
								x101 = x25.wrapping_shr(1u64 as u32);
								x102 = x22.wrapping_add(x101);
								x103 = x102.wrapping_mul(x19);
								x104 = x103.wrapping_shr(6u64 as u32) as u32;
								x105 = (x103 as u32) & 63u32;
								let t6: u32;
								if ((3u32) < (32u32)) {
									t6 = x104.wrapping_shl(3u32 as u32);
								} else {
									t6 = 0u32;
								}
								x106 = t6;
								x107 = x21.wrapping_add(x106);
								x108 = (x0.wrapping_add((x107 as u64) as usize) as *const u64).read_unaligned();
								x109 = (x0.wrapping_add((x107.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
								x110 = x108.wrapping_shr(((x105 & 63u32) as u64) as u32);
								x111 = x109.wrapping_shl(1u64 as u32);
								x112 = 63u32.wrapping_sub(x105);
								x113 = x111.wrapping_shl(((x112 & 63u32) as u64) as u32);
								x114 = x110 | x113;
								x115 = x114 & x20;
								x116 = (x115 <= x5) as u8;
								let t7: u64;
								if ((((x116) as i32)) != (0i32)) {
									t7 = x102;
								} else {
									t7 = x22;
								}
								x117 = t7;
								let t8: u64;
								if ((((x116) as i32)) != (0i32)) {
									t8 = x23;
								} else {
									t8 = x102;
								}
								x118 = t8;
								x119 = x117;
								x120 = x118;
								x22 = x119;
								x23 = x120;
								break 't5;
							} else {
								x121 = x22;
								x24 = x121;
								break 't4;
							}
						}
					}
					x122 = x24.wrapping_mul(x7);
					x123 = x122.wrapping_shr(6u64 as u32) as u32;
					x124 = (x122 as u32) & 63u32;
					let t9: u32;
					if ((3u32) < (32u32)) {
						t9 = x123.wrapping_shl(3u32 as u32);
					} else {
						t9 = 0u32;
					}
					x125 = t9;
					x126 = x11.wrapping_add(x125);
					x127 = (x0.wrapping_add((x126 as u64) as usize) as *const u64).read_unaligned();
					x128 = (x0.wrapping_add((x126.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
					x129 = x127.wrapping_shr(((x124 & 63u32) as u64) as u32);
					x130 = x128.wrapping_shl(1u64 as u32);
					x131 = 63u32.wrapping_sub(x124);
					x132 = x130.wrapping_shl(((x131 & 63u32) as u64) as u32);
					x133 = x129 | x132;
					x134 = x133 & x9;
					x135 = x8.wrapping_add(x134);
					x136 = x135;
					x18 = x136;
				} else {
					x137 = (x6 == 5u32) as u8;
					if ((((x137) as i32)) != (0i32)) {
						x138 = (x0.wrapping_add((x3.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
						x139 = x138 as u64;
						x140 = 1u64;
						x141 = x140.wrapping_shl((((x139 as u32) & 63u32) as u64) as u32);
						x142 = x141.wrapping_add(18446744073709551615u64);
						x143 = (x139 >= 64u64) as u8;
						x144 = 18446744073709551615u64;
						let t10: u64;
						if ((((x143) as i32)) != (0i32)) {
							t10 = x144;
						} else {
							t10 = x142;
						}
						x145 = t10;
						x146 = x5.wrapping_mul(x139);
						x147 = x146.wrapping_shr(6u64 as u32) as u32;
						x148 = (x146 as u32) & 63u32;
						let t11: u32;
						if ((3u32) < (32u32)) {
							t11 = x147.wrapping_shl(3u32 as u32);
						} else {
							t11 = 0u32;
						}
						x149 = t11;
						x150 = x11.wrapping_add(x149);
						x151 = (x0.wrapping_add((x150 as u64) as usize) as *const u64).read_unaligned();
						x152 = (x0.wrapping_add((x150.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
						x153 = x151.wrapping_shr(((x148 & 63u32) as u64) as u32);
						x154 = x152.wrapping_shl(1u64 as u32);
						x155 = 63u32.wrapping_sub(x148);
						x156 = x154.wrapping_shl(((x155 & 63u32) as u64) as u32);
						x157 = x153 | x156;
						x158 = x157 & x145;
						x159 = (x0.wrapping_add((x3.wrapping_add(56u32) as u64) as usize) as *const u32).read_unaligned();
						x160 = (x159 as i32) as u32;
						x161 = x3.wrapping_add(56u32);
						x162 = x161 & (18446744073709551608u64 as u32);
						x163 = x160.wrapping_mul(8u32);
						x164 = x162.wrapping_add(x163);
						x165 = x158.wrapping_mul(x7);
						x166 = x165.wrapping_shr(6u64 as u32) as u32;
						x167 = (x165 as u32) & 63u32;
						let t12: u32;
						if ((3u32) < (32u32)) {
							t12 = x166.wrapping_shl(3u32 as u32);
						} else {
							t12 = 0u32;
						}
						x168 = t12;
						x169 = x164.wrapping_add(x168);
						x170 = (x0.wrapping_add((x169 as u64) as usize) as *const u64).read_unaligned();
						x171 = (x0.wrapping_add((x169.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
						x172 = x170.wrapping_shr(((x167 & 63u32) as u64) as u32);
						x173 = x171.wrapping_shl(1u64 as u32);
						x174 = 63u32.wrapping_sub(x167);
						x175 = x173.wrapping_shl(((x174 & 63u32) as u64) as u32);
						x176 = x172 | x175;
						x177 = x176 & x9;
						x178 = x8.wrapping_add(x177);
						x179 = x178;
						x26 = x179;
					} else {
						x180 = (x0.wrapping_add((x3.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
						x181 = x180 as u64;
						x182 = 1u64;
						x183 = x182.wrapping_shl((((x181 as u32) & 63u32) as u64) as u32);
						x184 = x183.wrapping_add(18446744073709551615u64);
						x185 = (x181 >= 64u64) as u8;
						x186 = 18446744073709551615u64;
						let t13: u64;
						if ((((x185) as i32)) != (0i32)) {
							t13 = x186;
						} else {
							t13 = x184;
						}
						x187 = t13;
						x188 = (x0.wrapping_add((x3.wrapping_add(16u32) as u64) as usize) as *const u32).read_unaligned();
						x189 = x188 as u64;
						x190 = (x0.wrapping_add((x3.wrapping_add(56u32) as u64) as usize) as *const u32).read_unaligned();
						x191 = (x190 as i32) as u32;
						x192 = x3.wrapping_add(56u32);
						x193 = x192 & (18446744073709551608u64 as u32);
						x194 = x191.wrapping_mul(8u32);
						x195 = x193.wrapping_add(x194);
						x196 = x189.wrapping_mul(x7);
						x197 = x196.wrapping_add(63u64);
						x198 = x197.wrapping_shr(6u64 as u32);
						x199 = x198.wrapping_add(1u64);
						x200 = x199.wrapping_shl(6u64 as u32);
						x201 = x5.wrapping_shr(7u64 as u32);
						x202 = x201.wrapping_mul(x7);
						x203 = x202.wrapping_shr(6u64 as u32) as u32;
						x204 = (x202 as u32) & 63u32;
						let t14: u32;
						if ((3u32) < (32u32)) {
							t14 = x203.wrapping_shl(3u32 as u32);
						} else {
							t14 = 0u32;
						}
						x205 = t14;
						x206 = x195.wrapping_add(x205);
						x207 = (x0.wrapping_add((x206 as u64) as usize) as *const u64).read_unaligned();
						x208 = (x0.wrapping_add((x206.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
						x209 = x207.wrapping_shr(((x204 & 63u32) as u64) as u32);
						x210 = x208.wrapping_shl(1u64 as u32);
						x211 = 63u32.wrapping_sub(x204);
						x212 = x210.wrapping_shl(((x211 & 63u32) as u64) as u32);
						x213 = x209 | x212;
						x214 = x213 & x9;
						x215 = x201.wrapping_mul(x181);
						x216 = x200.wrapping_add(x215);
						x217 = x216.wrapping_shr(6u64 as u32) as u32;
						x218 = (x216 as u32) & 63u32;
						let t15: u32;
						if ((3u32) < (32u32)) {
							t15 = x217.wrapping_shl(3u32 as u32);
						} else {
							t15 = 0u32;
						}
						x219 = t15;
						x220 = x195.wrapping_add(x219);
						x221 = (x0.wrapping_add((x220 as u64) as usize) as *const u64).read_unaligned();
						x222 = (x0.wrapping_add((x220.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
						x223 = x221.wrapping_shr(((x218 & 63u32) as u64) as u32);
						x224 = x222.wrapping_shl(1u64 as u32);
						x225 = 63u32.wrapping_sub(x218);
						x226 = x224.wrapping_shl(((x225 & 63u32) as u64) as u32);
						x227 = x223 | x226;
						x228 = x227 & x187;
						x229 = x228 & 127u64;
						x230 = x228.wrapping_shr(7u64 as u32);
						x231 = x5 & 127u64;
						x232 = x231.wrapping_mul(x229);
						x233 = x230.wrapping_add(x232);
						x234 = 1u64;
						x235 = x234.wrapping_shl((((x229 as u32) & 63u32) as u64) as u32);
						x236 = x235.wrapping_add(18446744073709551615u64);
						x237 = (x229 >= 64u64) as u8;
						x238 = 18446744073709551615u64;
						let t16: u64;
						if ((((x237) as i32)) != (0i32)) {
							t16 = x238;
						} else {
							t16 = x236;
						}
						x239 = t16;
						x240 = x233.wrapping_shr(6u64 as u32) as u32;
						x241 = (x233 as u32) & 63u32;
						let t17: u32;
						if ((3u32) < (32u32)) {
							t17 = x240.wrapping_shl(3u32 as u32);
						} else {
							t17 = 0u32;
						}
						x242 = t17;
						x243 = x11.wrapping_add(x242);
						x244 = (x0.wrapping_add((x243 as u64) as usize) as *const u64).read_unaligned();
						x245 = (x0.wrapping_add((x243.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
						x246 = x244.wrapping_shr(((x241 & 63u32) as u64) as u32);
						x247 = x245.wrapping_shl(1u64 as u32);
						x248 = 63u32.wrapping_sub(x241);
						x249 = x247.wrapping_shl(((x248 & 63u32) as u64) as u32);
						x250 = x246 | x249;
						x251 = x250 & x239;
						x252 = x8.wrapping_add(x214);
						x253 = x252.wrapping_add(x251);
						x254 = x253;
						x26 = x254;
					}
					x255 = x26;
					x18 = x255;
				}
				x256 = x18;
				x13 = x256;
			}
			x257 = x13;
			x12 = x257;
		}
		x258 = x12;
		x10 = x258;
	}
	res = x10;
	return res;
}

/// `hp_pop_near`.
#[inline(never)]
pub(super) unsafe fn i37794388f244ad49(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, mut x2: u32) -> u32 {
	let mut x3: i64 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: i64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = x2;
	x2 = x2.wrapping_sub(1u32);
	if ((x2) == (0u32)) {
		res = 0u32;
		return res;
	}
	x3 = (x0.wrapping_add(((x1 as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const i64).read_unaligned();
	x4 = 0u32;
	't1: loop {
		if !true { break; }
		x5 = 4294967295u32;
		x6 = 1u32;
		loop {
			if !(x6 <= 2u32) { break; }
			x7 = 2u32.wrapping_mul(2u32.wrapping_mul(x4).wrapping_add(x6));
			let mut t2: bool = x7 < x2;
			if t2 {
				let mut t3: bool = x5 == 4294967295u32;
				if !t3 {
					let t4: i64 = (x0.wrapping_add(((x1 as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x7)) as u64) as usize) as *const i64).read_unaligned();
					let t5: i64 = (x0.wrapping_add(((x1 as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x5)) as u64) as usize) as *const i64).read_unaligned();
					t3 = i088676441a878bd2(l, lid0, live, (x1.wrapping_add(4usize) as *const u32).read_unaligned(), t4, t5);
				}
				t2 = t3;
			}
			if t2 {
				x5 = x7;
			}
			let t6 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		let mut t7: bool = x5 == 4294967295u32;
		if !t7 {
			let t8: i64 = (x0.wrapping_add(((x1 as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x5)) as u64) as usize) as *const i64).read_unaligned();
			let t9 = i088676441a878bd2(l, lid0, live, (x1.wrapping_add(4usize) as *const u32).read_unaligned(), t8, x3);
			t7 = !t9;
		}
		if t7 {
			break 't1;
		}
		(x0.wrapping_add(((x1 as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(2u32.wrapping_mul(x4))) as u64) as usize) as *mut i64).write_unaligned((x0.wrapping_add(((x1 as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x5)) as u64) as usize) as *const i64).read_unaligned());
		x4 = x5.checked_div(2u32).unwrap_or(0);
		let mut t10: bool = x5.wrapping_add(1u32) < x2;
		if t10 {
			let t11: i64 = (x0.wrapping_add(((x1 as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x5.wrapping_add(1u32))) as u64) as usize) as *const i64).read_unaligned();
			t10 = i088676441a878bd2(l, lid0, live, (x1.wrapping_add(4usize) as *const u32).read_unaligned(), t11, x3);
		}
		if t10 {
			x8 = (x0.wrapping_add(((x1 as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x5.wrapping_add(1u32))) as u64) as usize) as *const i64).read_unaligned();
			(x0.wrapping_add(((x1 as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x5.wrapping_add(1u32))) as u64) as usize) as *mut i64).write_unaligned(x3);
			x3 = x8;
		}
	}
	(x0.wrapping_add(((x1 as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(2u32.wrapping_mul(x4))) as u64) as usize) as *mut i64).write_unaligned(x3);
	res = x2;
	return res;
}

/// `wave_head_window_items_inner`.
pub(super) unsafe fn i377c5b743fa1c20e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ib1d2e5fb00cf7ec7(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib1d2e5fb00cf7ec7(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `delta_start`.
pub(super) unsafe fn i37867a42e1c832f7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	x2 = Z2;
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<4>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let t6 = words2(x3);
			let mut t7 = [0u32; 16];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = if760e5411abc21d8(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j]);
				let t10: u64 = t9 as usize as u64;
				t7[j] = t10 as u32;
				t7[8 + j] = (t10 >> 32) as u32;
			}
			t3 = regs4(t7);
		} else {
			t3 = i3d841357b9cedabc(l, lid0, t0, x0, x3);
		}
		x4 = t3;
		let t11 = addrs_w(x4, t0);
		let t12: R<2>;
		let t13 = bits(&t0);
		if t13.count_ones() <= 2 {
			let t14 = words4(x4);
			let mut t15 = [0u32; 8];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8);
				t15[j] = if t17 { u32::MAX } else { 0 };
			}
			t12 = regs2(t15);
		} else {
			t12 = idf1bf0d3e4699a50(l, lid0, t0, x4);
		}
		let t18 = !t12;
		let t19 = t18 & t0;
		if any(&t19) {
			let t20: R<2>;
			let t21 = bits(&t0);
			if t21.count_ones() <= 2 {
				let t22 = words4(x4);
				let mut t23 = [0u32; 8];
				let mut t24 = t21;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i6660b36bab760404(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8);
					t23[j] = t25;
				}
				t20 = regs2(t23);
			} else {
				t20 = i93fe12b46b73f42e(l, lid0, t0, x4);
			}
			let t26 = x2 + t20;
			res = bsl_r(t0, t26, res);
			live = live & !t0;
		}
		let t27 = t0 & live;
		if any(&t27) {
			let t28: R<2>;
			let t29 = bits(&t0);
			if t29.count_ones() <= 2 {
				let t30 = words4(x4);
				let mut t31 = [0u32; 8];
				let mut t32 = t29;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = ib982d6185cf64269(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8);
					t31[j] = t33;
				}
				t28 = regs2(t31);
			} else {
				t28 = ibac6f3f262721009(l, lid0, t0, x4);
			}
			let t34 = x2 + t28;
			x2 = bsl_r(t0, t34, x2);
			let t35: R<2>;
			let t36 = bits(&t0);
			if t36.count_ones() <= 2 {
				let t37 = words4(x4);
				let mut t38 = [0u32; 8];
				let mut t39 = t36;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = ia1d39e564367d042(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8);
					t38[j] = t40;
				}
				t35 = regs2(t38);
			} else {
				t35 = i6f108149736d4ed5(l, lid0, t0, x4);
			}
			x3 = t35;
		}
		t0 = t0 & live;
	}
	if any(&live) {
		res = bsl_r(live, x2, res);
		return res;
	}
	res
}

