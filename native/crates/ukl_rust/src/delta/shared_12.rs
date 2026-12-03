//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_first`.
pub(super) unsafe fn i51f2c41b8f3cb64b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(1u32);
	let t1 = ceq_r(x1, t0);
	let t2 = live & t1;
	{
		res = bsl_r(t2, x2, res);
		live = live & !t2;
	}
	if any(&live) {
		let t3 = splat(2u32);
		let t4 = ceq_r(x1, t3);
		let t5 = live & t4;
		if any(&t5) {
			let t6: R<2>;
			let t7 = bits(&t5);
			if t7.count_ones() <= 2 {
				let t8 = words4(x0);
				let t9 = words2(x2);
				let mut t10 = [0u32; 8];
				let mut t11 = t7;
				while t11 != 0 {
					let j = t11.trailing_zeros() as usize;
					t11 &= t11 - 1;
					let t12 = i9eb8b08daae6946a(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j]);
					t10[j] = vgetq_lane_u32::<0>(t12[0]);
				}
				t6 = regs2(t10);
			} else {
				t6 = i72547d548afc46df(l, lid0, t5, x0, x2);
			}
			res = bsl_r(t5, t6, res);
			live = live & !t5;
		}
		if any(&live) {
			let t13 = splat(3u32);
			let t14 = ceq_r(x1, t13);
			let t15 = live & t14;
			{
				let t16 = Z2;
				res = bsl_r(t15, t16, res);
				live = live & !t15;
			}
			if any(&live) {
				let t17 = splat(4294967295u32);
				res = bsl_r(live, t17, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `text_ok`.
pub(super) unsafe fn i51fcfb813d3d8df5(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2, mut x3] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 24);
	let mut t2 = live;
	loop {
		let t3 = i06ea902436709e22(l, lid0, t2, x0b, x0i, &mut x1, &mut x2);
		x3 = t3;
		let t4 = Z2;
		let t5 = cne_r(t3, t4);
		t2 = t2 & t5;
		if !any(&t2) { break; }
		let t6 = splat(4294967295u32);
		let t7 = ceq_r(x3, t6);
		let t8 = t2 & t7;
		{
			let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t8, t9, res);
			live = live & !t8;
		}
		t2 = t2 & live;
	}
	if any(&live) {
		let t10 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = live & !live;
	}
	res
}

/// `wave_join_write_items_n`.
#[inline]
pub(super) unsafe fn i5291b4b61331818a(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `runs_sign`.
#[inline]
pub(super) unsafe fn i529b6981f76f2f69(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x0.wrapping_add(600usize) as *const u64).read_unaligned().wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *const i32).read_unaligned();
	return res;
}

/// `text_hex`.
pub(super) unsafe fn i529bc149396b3b04(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, mut x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = clt_r(x1, x2);
	let t1: R<2> = lo(x1);
	let t2 = x0 + cat_w(t1, Z2);
	let t3 = lda_u8(t2, live);
	let t4 = splat(43i32 as u32);
	let t5 = ceq_r(t3, t4);
	let t6 = t0 & t5;
	let t7 = t6 & live;
	if any(&t7) {
		let t8 = splat(1u32);
		let t9 = x1 + t8;
		let t10 = x1;
		x1 = t9;
	}
	let t11 = ceq_r(x1, x2);
	let t12 = t11 & live;
	if any(&t12) {
		res = splat(4294967295u32);
		return res;
	}
	x3 = splat64(0u64);
	let mut t13 = live;
	loop {
		let t14 = clt_r(x1, x2);
		t13 = t13 & t14;
		if !any(&t13) { break; }
		let t15: R<2> = lo(x1);
		let t16 = x0 + cat_w(t15, Z2);
		x4 = lda_u8(t16, t13);
		let t17 = splat(48u32);
		let t18 = x4 - t17;
		let t19 = splat(10u32);
		let t20 = clt_r(t18, t19);
		let mut t21 = Z2;
		let t22 = t13 & t20;
		let t23 = t13 & !t20;
		{
			let t24 = x4 - t17;
			t21 = bsl_r(t22, t24, t21);
		}
		{
			let t25 = splat(32u32);
			let t26 = x4 | t25;
			let t27 = splat(97u32);
			let t28 = t26 - t27;
			let t29 = splat(6u32);
			let t30 = clt_r(t28, t29);
			let mut t31 = Z2;
			let t32 = t23 & t30;
			let t33 = t23 & !t30;
			{
				let t34 = x4 | t25;
				let t35 = t34 - t27;
				let t36 = t35 + t19;
				t31 = bsl_r(t32, t36, t31);
			}
			{
				let t37 = splat(16u32);
				t31 = bsl_r(t33, t37, t31);
			}
			t21 = bsl_r(t23, t31, t21);
		}
		x5 = t21;
		let t38 = splat(16u32);
		let t39 = ceq_r(x5, t38);
		let t40 = t39 & t13;
		if any(&t40) {
			let t41 = splat(4294967295u32);
			res = bsl_r(t13, t41, res);
			live = live & !t13;
		}
		let t42 = t13 & live;
		if any(&t42) {
			let t43 = x3 * splat64(16u64);
			let t44: R<2> = lo(x5);
			let t45 = t43 + cat_w(t44, Z2);
			x3 = bsl_w(t13, t45, x3);
			let t46 = lt64(splat64(4294967295u64), x3);
			let t47 = t46 & t13;
			if any(&t47) {
				let t48 = splat(4294967295u32);
				res = bsl_r(t13, t48, res);
				live = live & !t13;
			}
		}
		let t49 = t13 & live;
		let t50 = splat(1u32);
		let t51 = x1 + t50;
		let t52 = x1;
		x1 = t51;
		t13 = t13 & live;
	}
	if any(&live) {
		let t53: R<2> = lo(x3);
		res = bsl_r(live, t53, res);
		return res;
	}
	res
}

/// `wv_xwalk`.
pub(super) unsafe fn i52a97d25f793a209(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: bool, x3: R<4>, x4: R<2>) -> R<2> {
	let mut x14: u32 = 0;
	let mut x28: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x29, mut x31, mut x32, mut x33, mut x36, mut x37] = [Z2; 27];
	let [mut x19, mut x30] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 88);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 88);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x1);
	x5 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = Z2;
	x6 = t6;
	let t7 = splat(4294967295u32);
	let t8 = ceq_r(x5, t7);
	let t9 = live & t8;
	{
		res = bsl_r(t9, t6, res);
		live = live & !t9;
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 88);
		let t12: R<2>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = words4(t11);
			let t15 = words2(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = t18;
			}
			t12 = regs2(t16);
		} else {
			t12 = i781c451ddbdf025e(l, lid0, live, t11, x1);
		}
		let t19 = splat(2u32);
		let t20 = cne_r(t12, t19);
		let t21 = live & t20;
		if any(&t21) {
			let t22 = ix_on(t21, t0);
			let t23 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t22, 88);
			let t24: R<2>;
			let t25 = bits(&t21);
			if t25.count_ones() <= 2 {
				let t26 = words4(t23);
				let t27 = words2(x1);
				let mut t28 = [0u32; 8];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = t30;
				}
				t24 = regs2(t28);
			} else {
				t24 = i781c451ddbdf025e(l, lid0, t21, t23, x1);
			}
			let t31 = ix_on(t21, t0);
			let t32 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t31, 88);
			let t33 = ix_on(t21, t0);
			let t34 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t33, 88);
			let t35 = ix_on(t21, t0);
			let t36 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t35, 88);
			let t37: R<2>;
			let t38 = bits(&t21);
			if t38.count_ones() <= 2 {
				let t39 = words4(t34);
				let t40 = words2(t36);
				let mut t41 = [0u32; 8];
				let mut t42 = t38;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t40[j], 2u32);
					t41[j] = t43;
				}
				t37 = regs2(t41);
			} else {
				t37 = i3440cf059c1b5924(l, lid0, t21, t34, t36, t19);
			}
			let t44: R<2> = lo(t37);
			let t45 = t32 + cat_w(t44, Z2);
			let t46 = lda_u32(t45, t21);
			let t47: R<2>;
			let t48 = bits(&t21);
			if t48.count_ones() <= 2 {
				let t49 = words2(x5);
				let t50 = words2(t24);
				let t51 = words2(t46);
				let mut t52 = [0u32; 8];
				let mut t53 = t48;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = i3603d14c3a3e6d86(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t49[j], t50[j], t51[j] as i32);
					t52[j] = t54;
				}
				t47 = regs2(t52);
			} else {
				t47 = i8e04424586032415(l, lid0, t21, x0b, x0i, x5, t24, t46);
			}
			x7 = t47;
			let t55 = ix_on(t21, t0);
			let t56 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t55, 88);
			let t57: R<2>;
			let t58 = bits(&t21);
			if t58.count_ones() <= 2 {
				let t59 = words4(t56);
				let t60 = words2(x5);
				let mut t61 = [0u32; 8];
				let mut t62 = t58;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t64 = i2a5caffcd67de917(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t63, t60[j]);
					t61[j] = t64;
				}
				t57 = regs2(t61);
			} else {
				t57 = ie2683c70c839e9cc(l, lid0, t21, t56, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x8 = t57;
			let t65 = ceq_r(x7, t7);
			let t66 = t21 & t65;
			if any(&t66) {
				let t67 = cne_r(x8, t7);
				let mut t68 = Z2;
				let t69 = t66 & t67;
				let t70 = t66 & !t67;
				if any(&t69) {
					let t71 = ic544ea5b03cc53b5(l, lid0, t69, x0b, x0i, x1, x8, x2, x3, x4, t6);
					t68 = bsl_r(t69, t71, t68);
				}
				{
					t68 = bsl_r(t70, t6, t68);
				}
				res = bsl_r(t66, t68, res);
				live = live & !t66;
			}
			let t72 = t21 & live;
			if any(&t72) {
				let t73 = ix_on(t72, t0);
				let t74 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t73, 88);
				let t75: R<2>;
				let t76 = bits(&t72);
				if t76.count_ones() <= 2 {
					let t77 = words4(t74);
					let t78 = words2(x1);
					let mut t79 = [0u32; 8];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j]);
						t79[j] = t81;
					}
					t75 = regs2(t79);
				} else {
					t75 = i781c451ddbdf025e(l, lid0, t72, t74, x1);
				}
				let t82 = splat(4u32);
				x9 = ceq_r(t75, t82);
				let t83 = ix_on(t72, t0);
				let t84 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t83, 88);
				let t85: R<2>;
				let t86 = bits(&t72);
				if t86.count_ones() <= 2 {
					let t87 = words4(t84);
					let t88 = words2(x5);
					let mut t89 = [0u32; 8];
					let mut t90 = t86;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t87[8 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j], 2u32);
						t89[j] = t91;
					}
					t85 = regs2(t89);
				} else {
					t85 = iac98e9ce7091c25a(l, lid0, t72, t84, x5, 2u32);
				}
				x10 = t85;
				let t92 = ceq_r(x10, t7);
				let t93 = x9 & t92;
				let t94 = t72 & t93;
				{
					res = bsl_r(t94, t6, res);
					live = live & !t94;
				}
				let t95 = t72 & live;
				if any(&t95) {
					let mut t96 = Z2;
					let t97 = t95 & x9;
					let t98 = t95 & !x9;
					if any(&t97) {
						let t99 = ix_on(t97, t0);
						let t100 = ld_u64(x0b as *const u8, t99, 88);
						let t101: R<2>;
						let t102 = bits(&t97);
						if t102.count_ones() <= 2 {
							let t103 = words4(t100);
							let t104 = words2(x10);
							let mut t105 = [0u32; 8];
							let mut t106 = t102;
							while t106 != 0 {
								let j = t106.trailing_zeros() as usize;
								t106 &= t106 - 1;
								let t107 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t103[8 + j] as u64) << 32 | t103[j] as u64) as usize as *const u8, t104[j]);
								t105[j] = vgetq_lane_u32::<0>(t107[0]);
							}
							t101 = regs2(t105);
						} else {
							t101 = icc4964c5f18c2c5d(l, lid0, t97, t100, x10);
						}
						t96 = bsl_r(t97, t101, t96);
					}
					{
						t96 = bsl_r(t98, t6, t96);
					}
					x11 = t96;
					let t108 = ix_on(t95, t0);
					let t109 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t108, 88);
					let t110: R<2>;
					let t111 = bits(&t95);
					if t111.count_ones() <= 2 {
						let t112 = words4(t109);
						let t113 = words2(x5);
						let mut t114 = [0u32; 8];
						let mut t115 = t111;
						while t115 != 0 {
							let j = t115.trailing_zeros() as usize;
							t115 &= t115 - 1;
							let t116: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t117 = i2a5caffcd67de917(l, lid0, splat(u32::MAX), ((t112[8 + j] as u64) << 32 | t112[j] as u64) as usize as *const u8, t116, t113[j]);
							t114[j] = t117;
						}
						t110 = regs2(t114);
					} else {
						t110 = ie2683c70c839e9cc(l, lid0, t95, t109, x0b.wrapping_add(40u64 as usize), x0i, x5);
					}
					x12 = t110;
					let t118 = ix_on(t95, t0);
					let t119 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t118, 88);
					let t120: R<2>;
					let t121 = bits(&t95);
					if t121.count_ones() <= 2 {
						let t122 = words4(t119);
						let t123 = words2(x1);
						let mut t124 = [0u32; 8];
						let mut t125 = t121;
						while t125 != 0 {
							let j = t125.trailing_zeros() as usize;
							t125 &= t125 - 1;
							let t126 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t122[8 + j] as u64) << 32 | t122[j] as u64) as usize as *const u8, t123[j]);
							t124[j] = t126;
						}
						t120 = regs2(t124);
					} else {
						t120 = i781c451ddbdf025e(l, lid0, t95, t119, x1);
					}
					let t127 = splat(3u32);
					let t128 = ceq_r(t120, t127);
					let t129 = t95 & t128;
					let mut t130: R<2> = t128;
					if any(&t129) {
						let t131 = ix_on(t129, t0);
						let t132 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t131, 88);
						let t133 = ix_on(t129, t0);
						let t134 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t133, 88);
						let t135 = ix_on(t129, t0);
						let t136 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t135, 88);
						let t137: R<2>;
						let t138 = bits(&t129);
						if t138.count_ones() <= 2 {
							let t139 = words4(t134);
							let t140 = words2(t136);
							let mut t141 = [0u32; 8];
							let mut t142 = t138;
							while t142 != 0 {
								let j = t142.trailing_zeros() as usize;
								t142 &= t142 - 1;
								let t143 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t139[8 + j] as u64) << 32 | t139[j] as u64) as usize as *const u8, t140[j], 2u32);
								t141[j] = t143;
							}
							t137 = regs2(t141);
						} else {
							t137 = i3440cf059c1b5924(l, lid0, t129, t134, t136, t19);
						}
						let t144: R<2> = lo(t137);
						let t145 = t132 + cat_w(t144, Z2);
						let t146 = lda_u32(t145, t129);
						let t147 = splat(0i32 as u32);
						let t148: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t146[r]), vreinterpretq_s32_u32(t147[r]))));
						t130 = bsl_r(t129, t148, t130);
					}
					x13 = t130;
					let t149 = i7ff8715ab9c20090(l, lid0, t95, x0b, x0i, x1, x5, x7);
					x15 = i00f7acb1d50f9f1b(l, lid0, t95, t149.as_ptr() as *const u8, 0u32);
					let mut t150 = t95;
					loop {
						let t151 = cne_r(x15, t7);
						t150 = t150 & t151;
						if !any(&t150) { break; }
						let mut t152 = Z2;
						let t153 = t150 & x9;
						let mut t154: R<2> = x9;
						if any(&t153) {
							let t155 = cge_r(x15, x11);
							let t156 = t153 & !t155;
							let mut t157: R<2> = t155;
							if any(&t156) {
								let t158 = ix_on(t156, t0);
								let t159 = ld_u64(x0b as *const u8, t158, 88);
								let t160 = ifb4fe82a4a368ba3(l, lid0, t156, t159, x10, x15);
								let t161 = !t160;
								t157 = bsl_r(t156, t161, t157);
							}
							t154 = bsl_r(t153, t157, t154);
						}
						let t162 = t150 & t154;
						if any(&t162) {
							t152 = t152 | t162;
						}
						let t163: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t150[r], live[r]), t152[r])));
						if any(&t163) {
							let t164 = ieeccf605cdd4f12b(l, lid0, t163, x0b, x0i, x1, x5, x7, x15);
							let t165 = !t164;
							let t166 = t163 & t165;
							if any(&t166) {
								t152 = t152 | t166;
							}
							let t167: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t163[r], live[r]), t152[r])));
							if any(&t167) {
								let t168 = cne_r(x12, t7);
								let t169 = t167 & t168;
								let mut t170: R<2> = t168;
								if any(&t169) {
									let t171 = ix_on(t169, t0);
									let t172 = ld_u64(x0b as *const u8, t171, 88);
									let t173 = ix_on(t169, t0);
									let t174 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t173, 88);
									let t175 = i458db133558967a3(l, lid0, t169, t172, t174, x0b.wrapping_add(40u64 as usize), x0i, x5, x12, x7, x15, x13);
									let t176 = !t175;
									t170 = bsl_r(t169, t176, t170);
								}
								let t177 = t167 & t170;
								if any(&t177) {
									t152 = t152 | t177;
								}
								let t178: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t167[r], live[r]), t152[r])));
								if any(&t178) {
									let t179: R<2>;
									let t180 = bits(&t178);
									if t180.count_ones() <= 2 {
										let t181 = words2(x1);
										let t182 = words2(x15);
										let t183 = words4(x3);
										let t184 = words2(x4);
										let t185 = words2(x6);
										let mut t186 = [0u32; 8];
										let mut t187 = t180;
										while t187 != 0 {
											let j = t187.trailing_zeros() as usize;
											t187 &= t187 - 1;
											let t188 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t181[j], t182[j], 1i32, ((t183[8 + j] as u64) << 32 | t183[j] as u64) as usize as *const u8, t184[j], t185[j]);
											t186[j] = t188;
										}
										t179 = regs2(t186);
									} else {
										let t189 = splat(1i32 as u32);
										t179 = i95be87d7b8a83887(l, lid0, t178, x0b, x0i, x1, x15, t189, x3, x4, x6);
									}
									x6 = bsl_r(t178, t179, x6);
									if x2 {
										res = bsl_r(t178, x6, res);
										live = live & !t178;
									}
								}
							}
						}
						let t190 = t150 & live;
						let t191 = i00f7acb1d50f9f1b(l, lid0, t190, t149.as_ptr() as *const u8, 0u32);
						x15 = bsl_r(t190, t191, x15);
						t150 = t150 & live;
					}
					let t192 = t95 & live;
					if any(&t192) {
						let t193 = cne_r(x12, t7);
						let mut t194 = Z2;
						let t195 = t192 & t193;
						let t196 = t192 & !t193;
						if any(&t195) {
							let t197 = ic544ea5b03cc53b5(l, lid0, t195, x0b, x0i, x1, x12, x2, x3, x4, x6);
							t194 = bsl_r(t195, t197, t194);
						}
						{
							t194 = bsl_r(t196, x6, t194);
						}
						res = bsl_r(t192, t194, res);
						live = live & !t192;
					}
				}
			}
		}
		if any(&live) {
			let t198 = ix_on(live, t0);
			let t199 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t198, 88);
			let t200: R<2>;
			let t201 = bits(&live);
			if t201.count_ones() <= 2 {
				let t202 = words4(t199);
				let t203 = words2(x5);
				let mut t204 = [0u32; 8];
				let mut t205 = t201;
				while t205 != 0 {
					let j = t205.trailing_zeros() as usize;
					t205 &= t205 - 1;
					let t206: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t207 = i7c39b2c8a27be3d3(l, lid0, splat(u32::MAX), ((t202[8 + j] as u64) << 32 | t202[j] as u64) as usize as *const u8, t206, t203[j]);
					t204[j] = t207;
				}
				t200 = regs2(t204);
			} else {
				t200 = iefb6063232ccadc4(l, lid0, live, t199, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x16 = t200;
			let t208 = cne_r(x16, t7);
			let t209 = live & t208;
			if any(&t209) {
				let t210: R<2>;
				let t211 = bits(&t209);
				if t211.count_ones() <= 2 {
					let t212 = words2(x16);
					let mut t213 = [0u32; 8];
					let mut t214 = t211;
					while t214 != 0 {
						let j = t214.trailing_zeros() as usize;
						t214 &= t214 - 1;
						let t215: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t216 = i96e579cacd6ed857(l, lid0, splat(u32::MAX), t215, t212[j]);
						t213[j] = t216;
					}
					t210 = regs2(t213);
				} else {
					t210 = id2bda353cec2ecde(l, lid0, t209, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x17 = t210;
				let t217: R<2>;
				let t218 = bits(&t209);
				if t218.count_ones() <= 2 {
					let t219 = words2(x16);
					let mut t220 = [0u32; 8];
					let mut t221 = t218;
					while t221 != 0 {
						let j = t221.trailing_zeros() as usize;
						t221 &= t221 - 1;
						let t222: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t223 = i88757a78aa575d89(l, lid0, splat(u32::MAX), t222, t219[j]);
						t220[j] = t223;
					}
					t217 = regs2(t220);
				} else {
					t217 = ie6a3b9b1f90e0f17(l, lid0, t209, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x18 = t217;
				let t224 = cge_r(x17, x18);
				let t225 = t209 & t224;
				{
					res = bsl_r(t225, t6, res);
					live = live & !t225;
				}
				let t226 = t209 & live;
				if any(&t226) {
					let t227 = ix_on(t226, t0);
					let t228 = ld_u64(x0b as *const u8, t227, 88);
					let t229: R<4>;
					let t230 = bits(&t226);
					if t230.count_ones() <= 2 {
						let t231 = words4(t228);
						let t232 = words2(x16);
						let mut t233 = [0u32; 16];
						let mut t234 = t230;
						while t234 != 0 {
							let j = t234.trailing_zeros() as usize;
							t234 &= t234 - 1;
							let t235: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t236 = i1ad727a5708afe63(l, lid0, splat(u32::MAX), ((t231[8 + j] as u64) << 32 | t231[j] as u64) as usize as *const u8, t235, t232[j]);
							let t237: u64 = t236 as usize as u64;
							t233[j] = t237 as u32;
							t233[8 + j] = (t237 >> 32) as u32;
						}
						t229 = regs4(t233);
					} else {
						t229 = ie66122626463e28e(l, lid0, t226, t228, x0b.wrapping_add(40u64 as usize), x0i, x16);
					}
					x19 = t229;
					let t238 = addrs_w(x19, t226);
					x20 = x17;
					let mut t239 = t226;
					loop {
						let t240 = clt_r(x20, x18);
						t239 = t239 & t240;
						if !any(&t239) { break; }
						let mut t241 = Z2;
						let t242 = ix_on(t239, t0);
						let t243 = ld_u64(x0b as *const u8, t242, 88);
						let t244: R<4>;
						let t245 = bits(&t239);
						if t245.count_ones() <= 2 {
							let t246 = words4(t243);
							let mut t247 = [0u32; 16];
							let mut t248 = t245;
							while t248 != 0 {
								let j = t248.trailing_zeros() as usize;
								t248 &= t248 - 1;
								let t249 = id5db5c6602de181a(l, lid0, splat(u32::MAX), ((t246[8 + j] as u64) << 32 | t246[j] as u64) as usize as *const u8);
								let t250: u64 = t249 as usize as u64;
								t247[j] = t250 as u32;
								t247[8 + j] = (t250 >> 32) as u32;
							}
							t244 = regs4(t247);
						} else {
							t244 = i2f5f39f1efc582e8(l, lid0, t239, t243);
						}
						i9495b31cd8f4dbb3(l, lid0, t239, t244, 1u32);
						let t251 = i828844b383d0d098(l, lid0, t239, x0b, x0i, x1, x19, x20);
						let t252 = !t251;
						let t253 = t239 & t252;
						if any(&t253) {
							t241 = t241 | t253;
						}
						let t254: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t239[r], live[r]), t241[r])));
						if any(&t254) {
							let t255: R<2>;
							let t256 = bits(&t254);
							if t256.count_ones() <= 2 {
								let t257 = words4(x19);
								let t258 = words2(x20);
								let mut t259 = [0u32; 8];
								let mut t260 = t256;
								while t260 != 0 {
									let j = t260.trailing_zeros() as usize;
									t260 &= t260 - 1;
									let t261 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t257[8 + j] as u64) << 32 | t257[j] as u64) as usize as *const u8, t258[j]);
									t259[j] = t261 as u32;
								}
								t255 = regs2(t259);
							} else {
								t255 = i3a9a1e2bf6fa96be(l, lid0, t254, x19, x20);
							}
							let t262: R<2>;
							let t263 = bits(&t254);
							if t263.count_ones() <= 2 {
								let t264 = words2(x1);
								let t265 = words2(x20);
								let t266 = words2(t255);
								let t267 = words4(x3);
								let t268 = words2(x4);
								let t269 = words2(x6);
								let mut t270 = [0u32; 8];
								let mut t271 = t263;
								while t271 != 0 {
									let j = t271.trailing_zeros() as usize;
									t271 &= t271 - 1;
									let t272 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t264[j], t265[j], t266[j] as i32, ((t267[8 + j] as u64) << 32 | t267[j] as u64) as usize as *const u8, t268[j], t269[j]);
									t270[j] = t272;
								}
								t262 = regs2(t270);
							} else {
								t262 = i95be87d7b8a83887(l, lid0, t254, x0b, x0i, x1, x20, t255, x3, x4, x6);
							}
							x6 = bsl_r(t254, t262, x6);
							if x2 {
								res = bsl_r(t254, x6, res);
								live = live & !t254;
							}
						}
						let t273 = t239 & live;
						let t274 = x20;
						x20 = x20 - t273;
						t239 = t239 & live;
					}
					let t275 = t226 & live;
					if any(&t275) {
						res = bsl_r(t275, x6, res);
						live = live & !t275;
					}
				}
			}
			if any(&live) {
				let t276: R<2>;
				let t277 = bits(&live);
				if t277.count_ones() <= 2 {
					let mut t278 = [0u32; 8];
					let mut t279 = t277;
					while t279 != 0 {
						let j = t279.trailing_zeros() as usize;
						t279 &= t279 - 1;
						let t280: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t281 = i42e73497ad22bcfd(l, lid0, splat(u32::MAX), t280);
						t278[j] = if t281 { u32::MAX } else { 0 };
					}
					t276 = regs2(t278);
				} else {
					t276 = i794d36bde36f8a6e(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t282 = !t276;
				let t283 = live & t282;
				{
					res = bsl_r(t283, t6, res);
					live = live & !t283;
				}
				if any(&live) {
					let t284 = ix_on(live, t0);
					let t285 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t284, 88);
					let t286: R<2>;
					let t287 = bits(&live);
					if t287.count_ones() <= 2 {
						let t288 = words4(t285);
						let t289 = words2(x5);
						let mut t290 = [0u32; 8];
						let mut t291 = t287;
						while t291 != 0 {
							let j = t291.trailing_zeros() as usize;
							t291 &= t291 - 1;
							let t292 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t288[8 + j] as u64) << 32 | t288[j] as u64) as usize as *const u8, t289[j], 2u32);
							t290[j] = t292;
						}
						t286 = regs2(t290);
					} else {
						t286 = iac98e9ce7091c25a(l, lid0, live, t285, x5, 2u32);
					}
					x21 = bsl_r(live, t286, x21);
					let t293 = ix_on(live, t0);
					let t294 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t293, 88);
					let t295: R<2>;
					let t296 = bits(&live);
					if t296.count_ones() <= 2 {
						let t297 = words4(t294);
						let t298 = words2(x5);
						let mut t299 = [0u32; 8];
						let mut t300 = t296;
						while t300 != 0 {
							let j = t300.trailing_zeros() as usize;
							t300 &= t300 - 1;
							let t301 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t297[8 + j] as u64) << 32 | t297[j] as u64) as usize as *const u8, t298[j], 3u32);
							t299[j] = t301;
						}
						t295 = regs2(t299);
					} else {
						t295 = iac98e9ce7091c25a(l, lid0, live, t294, x5, 3u32);
					}
					x22 = t295;
					let t302 = ix_on(live, t0);
					let t303 = ld_u64(x0b as *const u8, t302, 88);
					let t304: R<2>;
					let t305 = bits(&live);
					if t305.count_ones() <= 2 {
						let t306 = words4(t303);
						let t307 = words2(x21);
						let mut t308 = [0u32; 8];
						let mut t309 = t305;
						while t309 != 0 {
							let j = t309.trailing_zeros() as usize;
							t309 &= t309 - 1;
							let t310 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t306[8 + j] as u64) << 32 | t306[j] as u64) as usize as *const u8, t307[j]);
							t308[j] = vgetq_lane_u32::<0>(t310[0]);
						}
						t304 = regs2(t308);
					} else {
						t304 = icc4964c5f18c2c5d(l, lid0, live, t303, x21);
					}
					x23 = t304;
					let t311 = ix_on(live, t0);
					let t312 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t311, 88);
					let t313: R<2>;
					let t314 = bits(&live);
					if t314.count_ones() <= 2 {
						let t315 = words4(t312);
						let t316 = words2(x1);
						let mut t317 = [0u32; 8];
						let mut t318 = t314;
						while t318 != 0 {
							let j = t318.trailing_zeros() as usize;
							t318 &= t318 - 1;
							let t319 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), ((t315[8 + j] as u64) << 32 | t315[j] as u64) as usize as *const u8, t316[j]);
							t317[j] = if t319 { u32::MAX } else { 0 };
						}
						t313 = regs2(t317);
					} else {
						t313 = i263e13c2604cb973(l, lid0, live, t312, x1);
					}
					let mut t320 = Z2;
					let t321 = live & t313;
					let t322 = live & !t313;
					{
						let t323 = splat((-1i32) as u32);
						t320 = bsl_r(t321, t323, t320);
					}
					{
						let t324 = splat(1i32 as u32);
						t320 = bsl_r(t322, t324, t320);
					}
					x24 = t320;
					let t325: R<2>;
					let t326 = bits(&live);
					if t326.count_ones() <= 2 {
						let mut t327 = [0u32; 8];
						let mut t328 = t326;
						while t328 != 0 {
							let j = t328.trailing_zeros() as usize;
							t328 &= t328 - 1;
							let t329 = ife18e799b38e75b0(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)));
							t327[j] = vgetq_lane_u32::<0>(t329[0]);
						}
						t325 = regs2(t327);
					} else {
						t325 = i48b4841372ac79e4(l, lid0, live, x0b, x0i);
					}
					x25 = bsl_r(live, t325, x25);
					let t330: R<2>;
					let t331 = bits(&live);
					if t331.count_ones() <= 2 {
						let t332 = words2(x24);
						let t333 = words2(x25);
						let mut t334 = [0u32; 8];
						let mut t335 = t331;
						while t335 != 0 {
							let j = t335.trailing_zeros() as usize;
							t335 &= t335 - 1;
							let t336: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t337 = i3bf1a4d00f9b7fff(l, lid0, splat(u32::MAX), t336, t332[j] as i32, t333[j] != 0);
							t334[j] = if t337 { u32::MAX } else { 0 };
						}
						t330 = regs2(t334);
					} else {
						t330 = icf08129370bd50b9(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x24, x25);
					}
					x26 = t330;
					let t338: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
					let t339: R<2>;
					let t340 = bits(&live);
					if t340.count_ones() <= 2 {
						let t341 = words2(t338);
						let t342 = words2(x25);
						let mut t343 = [0u32; 8];
						let mut t344 = t340;
						while t344 != 0 {
							let j = t344.trailing_zeros() as usize;
							t344 &= t344 - 1;
							let t345: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t346 = i3bf1a4d00f9b7fff(l, lid0, splat(u32::MAX), t345, t341[j] as i32, t342[j] != 0);
							t343[j] = if t346 { u32::MAX } else { 0 };
						}
						t339 = regs2(t343);
					} else {
						t339 = icf08129370bd50b9(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t338, x25);
					}
					x27 = t339;
					let t347 = ceq_r(x22, t7);
					let t348 = live & t347;
					if any(&t348) {
						let t349 = ceq_r(x21, t7);
						let t350 = !x27;
						let t351 = t349 | t350;
						let t352 = t348 & t351;
						{
							res = bsl_r(t352, t6, res);
							live = live & !t352;
						}
						let t353 = t348 & live;
						if any(&t353) {
							let t354 = ix_on(t353, t0);
							let t355 = ld_u64(x0b as *const u8, t354, 88);
							let t356 = id8454b1d175a0c9b(l, lid0, t353, t355, x21);
							x29 = i00f7acb1d50f9f1b(l, lid0, t353, t356.as_ptr() as *const u8, 0u32);
							let mut t357 = t353;
							loop {
								let t358 = cne_r(x29, t7);
								t357 = t357 & t358;
								if !any(&t357) { break; }
								let mut t359 = Z2;
								let t360 = ieeccf605cdd4f12b(l, lid0, t357, x0b, x0i, x1, x5, x21, x29);
								let t361 = !t360;
								let t362 = t357 & !t361;
								let mut t363: R<2> = t361;
								if any(&t362) {
									let t364 = id8a7ed1275a97cba(l, lid0, t362, x0b, x0i, x1, x5, x29, -1i32);
									let t365 = !t364;
									t363 = bsl_r(t362, t365, t363);
								}
								let t366 = t357 & t363;
								if any(&t366) {
									t359 = t359 | t366;
								}
								let t367: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t357[r], live[r]), t359[r])));
								if any(&t367) {
									let t368: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
									let t369: R<2>;
									let t370 = bits(&t367);
									if t370.count_ones() <= 2 {
										let t371 = words2(x1);
										let t372 = words2(x29);
										let t373 = words2(t368);
										let t374 = words4(x3);
										let t375 = words2(x4);
										let t376 = words2(x6);
										let mut t377 = [0u32; 8];
										let mut t378 = t370;
										while t378 != 0 {
											let j = t378.trailing_zeros() as usize;
											t378 &= t378 - 1;
											let t379 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t371[j], t372[j], t373[j] as i32, ((t374[8 + j] as u64) << 32 | t374[j] as u64) as usize as *const u8, t375[j], t376[j]);
											t377[j] = t379;
										}
										t369 = regs2(t377);
									} else {
										t369 = i95be87d7b8a83887(l, lid0, t367, x0b, x0i, x1, x29, t368, x3, x4, x6);
									}
									x6 = bsl_r(t367, t369, x6);
									if x2 {
										res = bsl_r(t367, x6, res);
										live = live & !t367;
									}
								}
								let t380 = t357 & live;
								let t381 = i00f7acb1d50f9f1b(l, lid0, t380, t356.as_ptr() as *const u8, 0u32);
								x29 = bsl_r(t380, t381, x29);
								t357 = t357 & live;
							}
							let t382 = t353 & live;
							if any(&t382) {
								res = bsl_r(t382, x6, res);
								live = live & !t382;
							}
						}
					}
					if any(&live) {
						let t383 = ix_on(live, t0);
						let t384 = ld_u64(x0b as *const u8, t383, 88);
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
						x30 = t385;
						let t392 = addrs_w(x30, live);
						x31 = bsl_r(live, x23, x31);
						let mut t393 = Z2;
						let t394 = live & x26;
						let t395 = live & !x26;
						if any(&t394) {
							let t396 = ix_on(t394, t0);
							let t397 = ld_u64(x0b as *const u8, t396, 88);
							let t398: R<2>;
							let t399 = bits(&t394);
							if t399.count_ones() <= 2 {
								let t400 = words4(t397);
								let t401 = words2(x22);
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
								t398 = icc4964c5f18c2c5d(l, lid0, t394, t397, x22);
							}
							t393 = bsl_r(t394, t398, t393);
						}
						{
							t393 = bsl_r(t395, x23, t393);
						}
						x32 = bsl_r(live, t393, x32);
						let mut t405 = live;
						loop {
							let t406 = clt_r(x31, x32);
							t405 = t405 & t406;
							if !any(&t405) { break; }
							let mut t407 = Z2;
							i9495b31cd8f4dbb3(l, lid0, t405, x30, 1u32);
							let t408 = ix_on(t405, t0);
							let t409 = ld_u64(x0b as *const u8, t408, 88);
							let t410 = ifb4fe82a4a368ba3(l, lid0, t405, t409, x22, x31);
							let t411 = !t410;
							let t412 = t405 & !t411;
							let mut t413: R<2> = t411;
							if any(&t412) {
								let t414 = ieeccf605cdd4f12b(l, lid0, t412, x0b, x0i, x1, x5, x22, x31);
								let t415 = !t414;
								t413 = bsl_r(t412, t415, t413);
							}
							let t416 = t405 & !t413;
							let mut t417: R<2> = t413;
							if any(&t416) {
								let t418 = id8a7ed1275a97cba(l, lid0, t416, x0b, x0i, x1, x5, x31, 1i32);
								let t419 = !t418;
								t417 = bsl_r(t416, t419, t417);
							}
							let t420 = t405 & t417;
							if any(&t420) {
								t407 = t407 | t420;
							}
							let t421: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t405[r], live[r]), t407[r])));
							if any(&t421) {
								let t422: R<2>;
								let t423 = bits(&t421);
								if t423.count_ones() <= 2 {
									let t424 = words2(x1);
									let t425 = words2(x31);
									let t426 = words2(x24);
									let t427 = words4(x3);
									let t428 = words2(x4);
									let t429 = words2(x6);
									let mut t430 = [0u32; 8];
									let mut t431 = t423;
									while t431 != 0 {
										let j = t431.trailing_zeros() as usize;
										t431 &= t431 - 1;
										let t432 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t424[j], t425[j], t426[j] as i32, ((t427[8 + j] as u64) << 32 | t427[j] as u64) as usize as *const u8, t428[j], t429[j]);
										t430[j] = t432;
									}
									t422 = regs2(t430);
								} else {
									t422 = i95be87d7b8a83887(l, lid0, t421, x0b, x0i, x1, x31, x24, x3, x4, x6);
								}
								x6 = bsl_r(t421, t422, x6);
								if x2 {
									res = bsl_r(t421, x6, res);
									live = live & !t421;
								}
							}
							let t433 = t405 & live;
							let t434 = x31;
							x31 = x31 - t433;
							t405 = t405 & live;
						}
						if any(&live) {
							let t435 = ceq_r(x21, t7);
							let t436 = !x27;
							let t437 = t435 | t436;
							let t438 = live & t437;
							{
								res = bsl_r(t438, x6, res);
								live = live & !t438;
							}
							if any(&live) {
								x33 = bsl_r(live, x22, x33);
								let mut t439 = live;
								loop {
									let t440 = cne_r(x33, t7);
									let t441 = cne_r(x33, x21);
									let t442 = t440 & t441;
									t439 = t439 & t442;
									if !any(&t439) { break; }
									let t443 = ix_on(t439, t0);
									let t444 = ld_u64(x0b as *const u8, t443, 88);
									let t445 = ief9a5e5d927dcf60(l, lid0, t439, t444, x33);
									let t446 = iota(0u32);
									let t447 = ix_on(t439, t446);
									let t448 = ld_u32((t445.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t447, 80);
									x33 = bsl_r(t439, t448, x33);
								}
								let t449 = ceq_r(x33, x21);
								let t450 = live & t449;
								if any(&t450) {
									x33 = x22;
									let mut t451 = t450;
									loop {
										let t452 = cne_r(x33, x21);
										t451 = t451 & t452;
										if !any(&t451) { break; }
										let mut t453 = Z2;
										let t454 = ix_on(t451, t0);
										let t455 = ld_u64(x0b as *const u8, t454, 88);
										let t456 = ief9a5e5d927dcf60(l, lid0, t451, t455, x33);
										x35 = 0u32;
										let t457: R<2>;
										let t458 = bits(&t451);
										if t458.count_ones() <= 2 {
											let mut t459 = [0u32; 8];
											let mut t460 = t458;
											while t460 != 0 {
												let j = t460.trailing_zeros() as usize;
												t460 &= t460 - 1;
												let t461: *const u8 = ((t456.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t462 = i81b359a77dc94dac(l, lid0, splat(u32::MAX), t461);
												t459[j] = t462;
											}
											t457 = regs2(t459);
										} else {
											t457 = i3236d08c000a06c2(l, lid0, t451, t456.as_ptr() as *const u8, 0u32);
										}
										x36 = t457;
										let mut t463 = t451;
										loop {
											let t464 = splat(x35);
											let t465 = clt_r(t464, x36);
											t463 = t463 & t465;
											if !any(&t463) { break; }
											let mut t466 = Z2;
											i9495b31cd8f4dbb3(l, lid0, t463, x30, 1u32);
											let t467 = ix_on(t463, t0);
											let t468 = ld_u64(x0b as *const u8, t467, 88);
											let t469 = splat(x35);
											x37 = ifefff1a50bc2e2f1(l, lid0, t463, t468, t456.as_ptr() as *const u8, 0u32, t469);
											let t470 = ceq_r(x37, t7);
											let t471 = cge_r(x37, x23);
											let t472 = t470 | t471;
											let t473 = t463 & !t472;
											let mut t474: R<2> = t472;
											if any(&t473) {
												let t475 = ix_on(t473, t0);
												let t476 = ld_u64(x0b as *const u8, t475, 88);
												let t477 = iota(0u32);
												let t478 = ix_on(t473, t477);
												let t479 = ld_u32((t456.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t478, 80);
												let t480 = ifb4fe82a4a368ba3(l, lid0, t473, t476, t479, x37);
												let t481 = !t480;
												t474 = bsl_r(t473, t481, t474);
											}
											let t482 = t463 & !t474;
											let mut t483: R<2> = t474;
											if any(&t482) {
												let t484 = ieeccf605cdd4f12b(l, lid0, t482, x0b, x0i, x1, x5, x21, x37);
												let t485 = !t484;
												t483 = bsl_r(t482, t485, t483);
											}
											let t486 = t463 & !t483;
											let mut t487: R<2> = t483;
											if any(&t486) {
												let t488 = id8a7ed1275a97cba(l, lid0, t486, x0b, x0i, x1, x5, x37, -1i32);
												let t489 = !t488;
												t487 = bsl_r(t486, t489, t487);
											}
											let t490 = t463 & t487;
											if any(&t490) {
												t466 = t466 | t490;
											}
											let t491: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t463[r], live[r]), t466[r])));
											if any(&t491) {
												let t492: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
												let t493: R<2>;
												let t494 = bits(&t491);
												if t494.count_ones() <= 2 {
													let t495 = words2(x1);
													let t496 = words2(x37);
													let t497 = words2(t492);
													let t498 = words4(x3);
													let t499 = words2(x4);
													let t500 = words2(x6);
													let mut t501 = [0u32; 8];
													let mut t502 = t494;
													while t502 != 0 {
														let j = t502.trailing_zeros() as usize;
														t502 &= t502 - 1;
														let t503 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t495[j], t496[j], t497[j] as i32, ((t498[8 + j] as u64) << 32 | t498[j] as u64) as usize as *const u8, t499[j], t500[j]);
														t501[j] = t503;
													}
													t493 = regs2(t501);
												} else {
													t493 = i95be87d7b8a83887(l, lid0, t491, x0b, x0i, x1, x37, t492, x3, x4, x6);
												}
												x6 = bsl_r(t491, t493, x6);
												if x2 {
													res = bsl_r(t491, x6, res);
													live = live & !t491;
												}
											}
											let t504 = t463 & live;
											let t505 = x35;
											x35 = x35.wrapping_add(1u32);
											t463 = t463 & live;
										}
										let t506: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t451[r], live[r]), t453[r])));
										if any(&t506) {
											let t507 = iota(0u32);
											let t508 = ix_on(t506, t507);
											let t509 = ld_u32((t456.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t508, 80);
											x33 = bsl_r(t506, t509, x33);
										}
										let t510 = t451 & live;
										t451 = t451 & live;
									}
									let t511 = t450 & live;
									if any(&t511) {
										res = bsl_r(t511, x6, res);
										live = live & !t511;
									}
								}
								if any(&live) {
									x38 = 0u32;
									let mut t512 = live;
									loop {
										let t513 = splat(x38);
										let t514 = clt_r(t513, x23);
										t512 = t512 & t514;
										if !any(&t512) { break; }
										let mut t515 = Z2;
										i9495b31cd8f4dbb3(l, lid0, t512, x30, 1u32);
										let t516 = ix_on(t512, t0);
										let t517 = ld_u64(x0b as *const u8, t516, 88);
										let t518 = splat(x38);
										let t519 = ifb4fe82a4a368ba3(l, lid0, t512, t517, x21, t518);
										let t520 = !t519;
										let t521 = t512 & !t520;
										let mut t522: R<2> = t520;
										if any(&t521) {
											let t523 = ix_on(t521, t0);
											let t524 = ld_u64(x0b as *const u8, t523, 88);
											let t525 = splat(x38);
											let t526 = ifb4fe82a4a368ba3(l, lid0, t521, t524, x22, t525);
											t522 = bsl_r(t521, t526, t522);
										}
										let t527 = t512 & !t522;
										let mut t528: R<2> = t522;
										if any(&t527) {
											let t529 = splat(x38);
											let t530 = ieeccf605cdd4f12b(l, lid0, t527, x0b, x0i, x1, x5, x21, t529);
											let t531 = !t530;
											t528 = bsl_r(t527, t531, t528);
										}
										let t532 = t512 & !t528;
										let mut t533: R<2> = t528;
										if any(&t532) {
											let t534 = splat(x38);
											let t535 = id8a7ed1275a97cba(l, lid0, t532, x0b, x0i, x1, x5, t534, -1i32);
											let t536 = !t535;
											t533 = bsl_r(t532, t536, t533);
										}
										let t537 = t512 & t533;
										if any(&t537) {
											t515 = t515 | t537;
										}
										let t538: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t512[r], live[r]), t515[r])));
										if any(&t538) {
											let t539: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[r])))));
											let t540: R<2>;
											let t541 = bits(&t538);
											if t541.count_ones() <= 2 {
												let t542 = words2(x1);
												let t543 = words2(t539);
												let t544 = words4(x3);
												let t545 = words2(x4);
												let t546 = words2(x6);
												let mut t547 = [0u32; 8];
												let mut t548 = t541;
												while t548 != 0 {
													let j = t548.trailing_zeros() as usize;
													t548 &= t548 - 1;
													let t549 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t542[j], x38, t543[j] as i32, ((t544[8 + j] as u64) << 32 | t544[j] as u64) as usize as *const u8, t545[j], t546[j]);
													t547[j] = t549;
												}
												t540 = regs2(t547);
											} else {
												let t550 = splat(x38);
												t540 = i95be87d7b8a83887(l, lid0, t538, x0b, x0i, x1, t550, t539, x3, x4, x6);
											}
											x6 = bsl_r(t538, t540, x6);
											if x2 {
												res = bsl_r(t538, x6, res);
												live = live & !t538;
											}
										}
										let t551 = t512 & live;
										let t552 = x38;
										x38 = x38.wrapping_add(1u32);
										t512 = t512 & live;
									}
									if any(&live) {
										res = bsl_r(live, x6, res);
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

/// `runs_net_at`.
#[inline]
pub(super) unsafe fn i52b2d9e8950f5c65(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i5ec5b396dcd46c47(l, lid0, live, x0);
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x1[r])));
	let t2: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x1[r])));
	let t3 = cat_w(t1, t2);
	let t4 = t0 + t3;
	res = ib6e985dd9d3ad122(l, lid0, live, t4);
	return res;
}

/// `delta_net_of`.
pub(super) unsafe fn i52ed38ac1854ad4a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<2>) -> R<2> {
    let a0: u32 = (x1.wrapping_add(56usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z2; 4];
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	loop {
		if !(x4 < a0) { break; }
		let t0 = splat(x4);
		let t1 = iafd14c18336caf38(l, lid0, live, x1, x2, t0);
		let t2 = splat64(0u64);
		x3 = icc0936314fd6ce59(l, lid0, live, t2, 0u32, x3, t1);
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t4 = splat64(0u64);
	let t5 = splat64(24301u64);
	x3 = icc0936314fd6ce59(l, lid0, live, t4, 0u32, x3, t5);
	let t6 = iota(x0i);
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x0b as *const u8, t7, 80);
	x5 = i225409e879c226f2(l, lid0, live, t8);
	let t9 = addrs_w(x5, live);
	let t10 = ix_on(live, t6);
	let t11 = ld_u64(x0b as *const u8, t10, 80);
	let t12 = t11 + splat64(632u64);
	x6 = lda_u32(t12, live);
	let t13: R<2> = lo(x3);
	x7 = t13 & x6;
	let mut t14 = live;
	loop {
		let t15 = splat(if true { u32::MAX } else { 0 });
		t14 = t14 & t15;
		if !any(&t14) { break; }
		let t16: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t17: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t18 = cat_w(t16, t17);
		let t19 = x5 + t18;
		let t20: R<2>;
		let t21 = bits(&t14);
		if t21.count_ones() <= 2 {
			let t22 = words4(t19);
			let mut t23 = [0u32; 8];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as u64 as usize as *const u8);
				t23[j] = t25;
			}
			t20 = regs2(t23);
		} else {
			t20 = ib6e985dd9d3ad122(l, lid0, t14, t19);
		}
		x8 = t20;
		let t26 = Z2;
		let t27 = ceq_r(x8, t26);
		let t28 = t14 & t27;
		{
			let t29 = splat(0i32 as u32);
			res = bsl_r(t28, t29, res);
			live = live & !t28;
		}
		let t30 = t14 & live;
		if any(&t30) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t31 = t30;
			loop {
				let t32: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x10 < a0 { u32::MAX } else { 0 }), x9[r])));
				t31 = t31 & t32;
				if !any(&t31) { break; }
				let t33 = ix_on(t31, t6);
				let t34 = ld_u64(x0b as *const u8, t33, 80);
				let t35 = splat(1u32);
				let t36 = x8 - t35;
				let t37: R<4>;
				let t38 = bits(&t31);
				if t38.count_ones() <= 2 {
					let t39 = words4(t34);
					let t40 = words2(t36);
					let mut t41 = [0u32; 16];
					let mut t42 = t38;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						let t43 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t40[j], x10);
						let t44: u64 = t43 as u64;
						t41[j] = t44 as u32;
						t41[8 + j] = (t44 >> 32) as u32;
					}
					t37 = regs4(t41);
				} else {
					let t45 = splat(x10);
					t37 = i1c5ec8f209decd30(l, lid0, t31, t34, t36, t45);
				}
				let t46 = splat(x10);
				let t47 = iafd14c18336caf38(l, lid0, t31, x1, x2, t46);
				let t48 = eq64(t37, t47);
				x9 = bsl_r(t31, t48, x9);
				let t49 = t31 & live;
				let t50 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t51 = t30 & x9;
			if any(&t51) {
				let t52 = ix_on(t51, t6);
				let t53 = ld_u64(x0b as *const u8, t52, 80);
				let t54: R<2>;
				let t55 = bits(&t51);
				if t55.count_ones() <= 2 {
					let t56 = words4(t53);
					let t57 = words2(x7);
					let mut t58 = [0u32; 8];
					let mut t59 = t55;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i324276ec227befc0(l, lid0, splat(u32::MAX), ((t56[8 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8, t57[j]);
						t58[j] = t60 as u32;
					}
					t54 = regs2(t58);
				} else {
					t54 = i52b2d9e8950f5c65(l, lid0, t51, t53, x7);
				}
				res = bsl_r(t51, t54, res);
				live = live & !t51;
			}
		}
		let t61 = t14 & live;
		let t62 = splat(1u32);
		let t63 = x7 + t62;
		x7 = t63 & x6;
		t14 = t14 & live;
	}
	res
}

/// `square_map_inner`.
pub(super) unsafe fn i530d280061fd4d3c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u64 = 0;
	let mut x14 = Z4;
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
		x13 = (x11.wrapping_add(328usize) as *const u64).read_unaligned();
		(x12.wrapping_add(320usize) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(x13)));
		(x12.wrapping_add(328usize) as *mut u64).write_unaligned(x13);
		let t11 = (x11.wrapping_add(336usize) as *const u8).add((x10 as usize) * 8);
		let mut t12: R<4>;
		if all(&live) {
			let t13 = vld2q_u32((t11 as *const u32).add(0));
			let t14 = vld2q_u32((t11 as *const u32).add(8));
			t12 = R([t13.0, t14.0, t13.1, t14.1]);
		} else {
			let t15 = ix_on(live, t0);
			t12 = ld_u64(x11.wrapping_add(336usize) as *const u8, t15, 8);
		}
		x14 = t12;
		let t16 = x14 * x14;
		let t17 = (x12.wrapping_add(336usize) as *const u8).add((x10 as usize) * 8);
		if all(&live) {
			vst2q_u32((t17 as *mut u32).add(0), uint32x4x2_t(t16[0], t16[2]));
			vst2q_u32((t17 as *mut u32).add(8), uint32x4x2_t(t16[1], t16[3]));
		} else {
			stj_u64(live, t16, |j| (t17 as *mut u64).add(j) as *mut u8);
		}
	}
}

/// `semi_key`.
pub(super) unsafe fn i53420f98b0522833(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: u32, x3: R<2>, x4: &mut R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = 1i32 != 0;
	let t1 = ic0c6f959a6740d97(l, lid0, live, arg0, x1, x2, t0, x3, &mut (*x4));
	let t2 = live & t1;
	{
		let t3 = splat(1i32 as u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = 0i32 != 0;
		let t5 = ic0c6f959a6740d97(l, lid0, live, arg0, x1, x2, t4, x3, &mut (*x4));
		let mut t6 = Z2;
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

/// `wv_rhead`.
pub(super) unsafe fn i5346cbd8ff03a08b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(a0 as usize as u64);
	let t1 = iac98e9ce7091c25a(l, lid0, live, t0, x1, 4u32);
	let t2 = splat(4294967295u32);
	let t3 = cne_r(t1, t2);
	let t4 = live & t3;
	if any(&t4) {
		let t5: R<2>;
		let t6 = bits(&t4);
		if t6.count_ones() <= 2 {
			let t7 = words2(x1);
			let mut t8 = [0u32; 8];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), a0, t7[j], 2u32);
				t8[j] = t10;
			}
			t5 = regs2(t8);
		} else {
			t5 = iac98e9ce7091c25a(l, lid0, t4, t0, x1, 2u32);
		}
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t11: R<2>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 8];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i42e73497ad22bcfd(l, lid0, splat(u32::MAX), x0.wrapping_add(40usize));
				t13[j] = if t15 { u32::MAX } else { 0 };
			}
			t11 = regs2(t13);
		} else {
			let t16 = i42e73497ad22bcfd(l, lid0, live, x0.wrapping_add(40usize));
			t11 = splat(if t16 { u32::MAX } else { 0 });
		}
		let t17 = !t11;
		let t18 = live & t17;
		if any(&t18) {
			let t19: R<2>;
			let t20 = bits(&t18);
			if t20.count_ones() <= 2 {
				let t21 = words2(x1);
				let mut t22 = [0u32; 8];
				let mut t23 = t20;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), a0, t21[j], 3u32);
					t22[j] = t24;
				}
				t19 = regs2(t22);
			} else {
				t19 = iac98e9ce7091c25a(l, lid0, t18, t0, x1, 3u32);
			}
			res = bsl_r(t18, t19, res);
			live = live & !t18;
		}
		if any(&live) {
			let t25: R<2>;
			let t26 = bits(&live);
			if t26.count_ones() <= 2 {
				let t27 = words2(x1);
				let t28 = words2(x2);
				let t29 = words2(x3);
				let mut t30 = [0u32; 8];
				let mut t31 = t26;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = id36ce466eb85d1b0(l, lid0, splat(u32::MAX), a0, t27[j], t28[j], t29[j] as i32);
					t30[j] = t32;
				}
				t25 = regs2(t30);
			} else {
				t25 = ibb919bbb73ddef64(l, lid0, live, t0, x1, x2, x3);
			}
			res = bsl_r(live, t25, res);
			live = live & !live;
		}
	}
	res
}

/// `side_a`.
pub(super) unsafe fn i53473e6930dfeb65(l: &Launch, lid0: u32, k: R<2>, arg2: *const u8) -> [u8; 8] {
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 8] = [0u8; 8];
	if !any(&live) { return res; }
	x1_0 = 0u32;
	x1_4 = 0u32;
	x1_0 = (arg2 as *const u64).read_unaligned() as u32;
	x1_4 = (arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
	let mut t0 = [0u8; 8];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	res = (t0.as_ptr() as *const [u8; 8]).read_unaligned();
	return res;
}

/// `wv_map_entry`.
pub(super) unsafe fn i5394e59d62bfd03a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: *const u8, x3: R<2>, x4b: *const u8, x4i: u32, x5: R<2>) -> R<2> {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x2.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x8, mut x10] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = (a0.wrapping_add(360usize) as *const u32).read_unaligned();
	if ((x6) == (0u32)) {
		res = Z2;
		return res;
	}
	x7 = x6.wrapping_sub(1u32);
	let t0 = i61f6438d28732ad7(l, lid0, live, x3, x4b, x4i, x5);
	let t1 = splat(x7);
	x8 = t0 & t1;
	x9 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x9 <= x7 { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5 = t4 * x8;
		let t6 = splat(328u32);
		let t7 = t6 + t5;
		let t8 = ix_on(t2, t7);
		x10 = ld_u32(a1 as *const u8, t8, 1);
		let t9 = Z2;
		let t10 = ceq_r(x10, t9);
		let t11 = t2 & t10;
		{
			res = bsl_r(t11, t9, res);
			live = live & !t11;
		}
		let t12 = t2 & live;
		if any(&t12) {
			let t13: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
			let t14 = splat(7u32);
			let t15 = t13 & t14;
			let t16 = ceq_r(t15, x3);
			let t17 = t12 & t16;
			let mut t18: R<2> = t16;
			if any(&t17) {
				let t19 = i3820dfe49a94a1c8(l, lid0, t17, x0, x1, x2, x3, x10, x4b, x4i, x5);
				t18 = bsl_r(t17, t19, t18);
			}
			let t20 = t12 & t18;
			{
				res = bsl_r(t20, x10, res);
				live = live & !t20;
			}
			let t21 = t12 & live;
			if any(&t21) {
				let t22 = splat(1u32);
				let t23 = x8 + t22;
				let t24 = splat(x7);
				x8 = t23 & t24;
			}
		}
		let t25 = t2 & live;
		let t26 = x9;
		x9 = x9.wrapping_add(1u32);
		t2 = t2 & live;
	}
	if any(&live) {
		let t27 = Z2;
		res = bsl_r(live, t27, res);
		live = live & !live;
	}
	res
}

/// `ukl_atomic_add`.
#[inline]
pub(super) unsafe fn i53c6808f93654530(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let mut t2 = [0u32; 8];
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_add(t1[j] as u32, Relaxed) as u32; } }
	return res;
}

/// `entry_col`.
#[inline]
pub(super) unsafe fn i5420a553dc7525b2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x1) as u64) as usize) as *const u16).read_unaligned() as u32;
	return res;
}

/// `enc_min`.
#[inline]
pub(super) unsafe fn i5448c2ef59dd0f74(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) < (x1)) {
		t0 = x0;
	} else {
		t0 = x1;
	}
	res = t0;
	return res;
}

/// `sk_decode_in`.
pub(super) unsafe fn i544b2f19d30962d2(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: bool) -> bool {
	let mut x5 = [0u8; 24];
	let mut x16 = [0u8; 24];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u64 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u64 = 0;
	let mut x17: u64 = 0;
	let mut x18: i64 = 0;
	let mut x19: u64 = 0;
	let mut x20: i64 = 0;
	let mut x21: u64 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	if true { core::ptr::write_bytes((x5.as_mut_ptr() as *const u8) as *mut u8, 0, 24); }
	((x5.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x1);
	((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(x2);
	((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(x3);
	((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut bool).write_unaligned(1i32 != 0);
	let t0 = i0f21845251b93e01(l, lid0, x5.as_mut_ptr() as *const u8);
	if ((((t0) as u32)) != (1u32)) {
		res = 0i32 != 0;
		return res;
	}
	let t1 = i0f21845251b93e01(l, lid0, x5.as_mut_ptr() as *const u8);
	x6 = t1 as u32;
	iea1a89895a6ffe6b(l, lid0, x0);
	let t2 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
	(x0 as *mut u64).write_unaligned(t2);
	x7 = 0u32;
	loop {
		if !(x7 < 256u32) { break; }
		let t3 = i0f21845251b93e01(l, lid0, x5.as_mut_ptr() as *const u8);
		(x0.wrapping_add(80usize).wrapping_add((x7 as u64) as usize) as *mut u8).write_unaligned(t3);
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x8 = 0u32;
	loop {
		if !(x8 < 256u32) { break; }
		let t5 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
		let t6 = i8b094cc3a77ea835(l, lid0, t5);
		(x0.wrapping_add(336usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *mut i32).write_unaligned(t6 as i32);
		let t7 = x8;
		x8 = x8.wrapping_add(1u32);
	}
	x9 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
	if !(((x5.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const bool).read_unaligned()) {
		res = 0i32 != 0;
		return res;
	}
	if ((x6) == (0u32)) {
		if ((x9) > (64u64)) {
			res = 0i32 != 0;
			return res;
		}
		x10 = 0u32;
		loop {
			if !((x10 as u64) < x9) { break; }
			let t8 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
			let t9 = i8b094cc3a77ea835(l, lid0, t8);
			(x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(t9);
			let t10 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
			(x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(t10 as i64);
			(x0.wrapping_add(16usize) as *mut u64).write_unaligned(x10.wrapping_add(1u32) as u64);
			let t11 = x10;
			x10 = x10.wrapping_add(1u32);
		}
	} else {
		if ((x6) == (1u32)) {
			let t12 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
			let t13 = i8b094cc3a77ea835(l, lid0, t12);
			(x0.wrapping_add(24usize) as *mut i64).write_unaligned(t13);
			if !(x4) {
				x11 = 0u32;
				loop {
					if !(x11 < 4096u32) { break; }
					(x0.wrapping_add(2384usize).wrapping_add((x11 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
					let t14 = x11;
					x11 = x11.wrapping_add(1u32);
				}
			}
			(x0.wrapping_add(40usize) as *mut u64).write_unaligned(0u64);
			(x0.wrapping_add(32usize) as *mut u64).write_unaligned(0u64);
			x12 = 0u64;
			x13 = 0u64;
			't15: loop {
				if !(x13 < x9) { break; }
				x14 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
				x12 = x12.wrapping_add(x14);
				let mut t16: bool = x13 > 0u64;
				if t16 {
					t16 = x14 == 0u64;
				}
				let mut t17: bool = t16;
				if !t17 {
					t17 = x12 >= 4096u64;
				}
				if t17 {
					res = 0i32 != 0;
					return res;
				}
				x15 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
				(x0.wrapping_add(2384usize).wrapping_add(x12.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x15 as u32);
				let t18 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
				(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(1u64));
				(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(x15.wrapping_mul(x15)));
				let t19 = x13;
				x13 = x13.wrapping_add(1u64);
			}
			(x0.wrapping_add(8usize) as *mut u64).write_unaligned(1u64);
			(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
		} else {
			if ((x6) == (2u32)) {
				if true { core::ptr::copy(x5.as_mut_ptr() as *const u8, (x16.as_mut_ptr() as *const u8) as *mut u8, 24); }
				x17 = 0u64;
				't20: loop {
					if !(x17 < x9) { break; }
					let t21 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
					x18 = t21 as i64;
					let t22 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
					let t23 = i19fcaa672e9c3893(l, lid0, splat(u32::MAX), x18);
					if !(t23) {
						res = 0i32 != 0;
						return res;
					}
					let t24 = x17;
					x17 = x17.wrapping_add(1u64);
				}
				let mut t25: bool = x9 > 1024u64;
				if !t25 {
					t25 = !((x5.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const bool).read_unaligned();
				}
				if t25 {
					res = 0i32 != 0;
					return res;
				}
				id84be3b65dfadb76(l, lid0, splat(u32::MAX), x0);
				x19 = 0u64;
				loop {
					if !(x19 < x9) { break; }
					let t26 = i5ad7abb50c6bcaf2(l, lid0, x16.as_mut_ptr() as *const u8);
					x20 = t26 as i64;
					let t27 = i5ad7abb50c6bcaf2(l, lid0, x16.as_mut_ptr() as *const u8);
					i86f4914f715e4109(l, lid0, splat(u32::MAX), x0, x20, t27);
					let t28 = x19;
					x19 = x19.wrapping_add(1u64);
				}
			} else {
				if ((x6) == (3u32)) {
					if !(x4) {
						i7d8b1704d682291d(l, lid0, splat(u32::MAX), x0);
					}
					x21 = 0u64;
					x22 = 0u64;
					't29: loop {
						if !(x22 < x9) { break; }
						x23 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
						x21 = x21.wrapping_add(x23);
						let mut t30: bool = x22 > 0u64;
						if t30 {
							t30 = x23 == 0u64;
						}
						let mut t31: bool = t30;
						if !t31 {
							t31 = x21 >= 8192u64;
						}
						if t31 {
							res = 0i32 != 0;
							return res;
						}
						let t32 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
						(x0.wrapping_add(51536usize).wrapping_add(x21.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t32 as u32);
						let t33 = x22;
						x22 = x22.wrapping_add(1u64);
					}
					(x0.wrapping_add(8usize) as *mut u64).write_unaligned(3u64);
					(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
				} else {
					res = 0i32 != 0;
					return res;
				}
			}
		}
	}
	let mut t34: bool = ((x5.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const bool).read_unaligned();
	if t34 {
		t34 = ((x5.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const u32).read_unaligned() == x3;
	}
	res = t34;
	return res;
}

/// `refs_header_inner`.
pub(super) unsafe fn i5454dc71762dab82(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i1d8114d53f61549b(l, lid0, live, t11, arg2.wrapping_add(0usize), 30u32);
	}
}

/// `phase_enc`.
pub(super) unsafe fn i545abd91cc59a365(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut x9: [R<4>; 6] = [Z4; 6];
	let mut x10: [R<4>; 6] = [Z4; 6];
	let mut x11: [R<4>; 6] = [Z4; 6];
	let mut x12: [R<4>; 6] = [Z4; 6];
	let mut x13: [R<4>; 6] = [Z4; 6];
	let mut x14: [R<4>; 6] = [Z4; 6];
	let mut x16: [R<4>; 6] = [Z4; 6];
	let mut x15: [R<4>; 6] = [Z4; 6];
	let mut x17: [R<4>; 6] = [Z4; 6];
	let mut x18: [R<2>; 6] = [Z2; 6];
	let mut x5: u32 = 0;
	let mut x27: u32 = 0;
	let mut x32: u32 = 0;
	let mut x34: u32 = 0;
	let mut x37: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x8, mut x23, mut x24, mut x28, mut x38] = [Z2; 10];
	let [mut x19, mut x20, mut x21, mut x22, mut x25, mut x26, mut x29, mut x30, mut x31, mut x33, mut x35_0, mut x36_0, mut x35_8, mut x36_8] = [Z4; 14];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(88u64 as usize) as *const u8, t1, 184);
	let t3 = iota(x1);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t4x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x2 = R([vld1q_u32(t4x.as_ptr().add(0)), vld1q_u32(t4x.as_ptr().add(4))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(88u64 as usize) as *const u8, t5, 184);
	let mut t7x = [0u32; 8];
	let mut t7y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t7x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(4 * r), t6[r]); }
	for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_rem(t7y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t7x.as_ptr().add(0)), vld1q_u32(t7x.as_ptr().add(4))]);
	let t8 = ix_on(live, t0);
	let t9 = ld_u64(x0b.wrapping_add(32u64 as usize).wrapping_add(16u64 as usize) as *const u8, t8, 184);
	x4 = ia873f8fd66bbafc9(l, lid0, live, x0b.wrapping_add(72u64 as usize), x0i, t9, x2);
	let t10 = Z2;
	let t11 = ceq_r(x4, t10);
	let t12 = live & t11;
	{
		live = live & !t12;
	}
	if any(&live) {
		let t13 = ix_on(live, t0);
		let t14 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(72u64 as usize) as *const u8, t13, 184);
		let t15 = splat(2u32);
		let t16 = ceq_r(t14, t15);
		let mut t17 = Z2;
		let t18 = live & t16;
		let t19 = live & !t16;
		{
			let t20 = splat(128u32);
			let t21 = x3 * t20;
			let t22: R<2> = R(core::array::from_fn(|r| vshlq_u32(t21[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
			t17 = bsl_r(t18, t22, t17);
		}
		{
			t17 = bsl_r(t19, t10, t17);
		}
		let t23 = ic63f7646e8e2e8e9(l, lid0, live, x0b.wrapping_add(72u64 as usize), x0i, x2, t10, t17);
		let t24 = splat(128u32);
		let t25 = x3 * t24;
		let t26 = iota(0u32);
		let t27 = ix_on(live, t26);
		let t28 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t27, 32);
		x6 = t25 - t28;
		let t29 = ix_on(live, t26);
		let t30 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t29, 32);
		let t31 = x6 + t24;
		x7 = i3fbb7c903d16894b(l, lid0, live, t30, t31);
		let t32 = splat(6u32);
		x8 = ceq_r(x4, t32);
		x19 = iae6bf2aa31b99726(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t10);
		x20 = i6b492f5d116eee6d(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t10, x8);
		let t33 = ix_on(live, t26);
		let t34 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t33, 32);
		let t35 = splat(1u32);
		let t36 = t34 - t35;
		x21 = iae6bf2aa31b99726(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t36);
		let t37 = ix_on(live, t26);
		let t38 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t37, 32);
		let t39 = t38 - t35;
		x22 = i6b492f5d116eee6d(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t39, x8);
		x23 = cgt_r(x6, t10);
		x24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		let mut t40 = Z4;
		let t41 = live & x23;
		let t42 = live & !x23;
		if any(&t41) {
			let t43 = x6 - t35;
			let t44 = iae6bf2aa31b99726(l, lid0, t41, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t43);
			t40 = bsl_w(t41, t44, t40);
		}
		{
			let t45 = splat64(0i64 as u64);
			t40 = bsl_w(t42, t45, t40);
		}
		x25 = t40;
		let mut t46 = Z4;
		let t47 = live & x23;
		let t48 = live & !x23;
		if any(&t47) {
			let t49 = x6 - t35;
			let t50 = i6b492f5d116eee6d(l, lid0, t47, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t49, x8);
			t46 = bsl_w(t47, t50, t46);
		}
		{
			let t51 = splat64(0i64 as u64);
			t46 = bsl_w(t48, t51, t46);
		}
		x26 = t46;
		x27 = 0u32;
		let mut t52 = live;
		loop {
			let t53 = splat(x27);
			let t54 = clt_r(t53, x4);
			t52 = t52 & t54;
			if !any(&t52) { break; }
			let t55: R<4>;
			let t56 = bits(&t52);
			if t56.count_ones() <= 2 {
				let t57 = words4(x19);
				let t58 = words4(x20);
				let mut t59 = [0u32; 16];
				let mut t60 = t56;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					let t61 = i71d15240d8745ba2(l, lid0, splat(u32::MAX), x27, ((t57[8 + j] as u64) << 32 | t57[j] as u64) as i64, ((t58[8 + j] as u64) << 32 | t58[j] as u64) as i64);
					let t62: u64 = t61 as u64;
					t59[j] = t62 as u32;
					t59[8 + j] = (t62 >> 32) as u32;
				}
				t55 = regs4(t59);
			} else {
				let t63 = splat(x27);
				t55 = i442736a7501b38d7(l, lid0, t52, t63, x19, x20);
			}
			let t64 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			x9[t64] = bsl_w(t52, t55, x9[t64]);
			let t65 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t66: R<4>;
			let t67 = bits(&t52);
			if t67.count_ones() <= 2 {
				let t68 = words4(x21);
				let t69 = words4(x22);
				let mut t70 = [0u32; 16];
				let mut t71 = t67;
				while t71 != 0 {
					let j = t71.trailing_zeros() as usize;
					t71 &= t71 - 1;
					let t72 = i71d15240d8745ba2(l, lid0, splat(u32::MAX), x27, ((t68[8 + j] as u64) << 32 | t68[j] as u64) as i64, ((t69[8 + j] as u64) << 32 | t69[j] as u64) as i64);
					let t73: u64 = t72 as u64;
					t70[j] = t73 as u32;
					t70[8 + j] = (t73 >> 32) as u32;
				}
				t66 = regs4(t70);
			} else {
				let t74 = splat(x27);
				t66 = i442736a7501b38d7(l, lid0, t52, t74, x21, x22);
			}
			let t75 = ix_on(t52, t26);
			let t76 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t75, 32);
			let t77: R<4>;
			let t78 = bits(&t52);
			if t78.count_ones() <= 2 {
				let t79 = words4(x9[t65]);
				let t80 = words4(t66);
				let t81 = words2(t76);
				let mut t82 = [0u32; 16];
				let mut t83 = t78;
				while t83 != 0 {
					let j = t83.trailing_zeros() as usize;
					t83 &= t83 - 1;
					let t84 = ibd7d757c3beef502(l, lid0, splat(u32::MAX), ((t79[8 + j] as u64) << 32 | t79[j] as u64) as i64, ((t80[8 + j] as u64) << 32 | t80[j] as u64) as i64, t81[j]);
					let t85: u64 = t84 as u64;
					t82[j] = t85 as u32;
					t82[8 + j] = (t85 >> 32) as u32;
				}
				t77 = regs4(t82);
			} else {
				t77 = ib8bc61976d86f639(l, lid0, t52, x9[t65], t66, t76);
			}
			let t86 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			x10[t86] = bsl_w(t52, t77, x10[t86]);
			let t87 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t88 = splat64(9223372036854775807i64 as u64);
			x11[t87] = bsl_w(t52, t88, x11[t87]);
			let t89 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t90 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
			x12[t89] = bsl_w(t52, t90, x12[t89]);
			let t91: R<4>;
			let t92 = bits(&t52);
			if t92.count_ones() <= 2 {
				let t93 = words4(x25);
				let t94 = words4(x26);
				let mut t95 = [0u32; 16];
				let mut t96 = t92;
				while t96 != 0 {
					let j = t96.trailing_zeros() as usize;
					t96 &= t96 - 1;
					let t97 = i71d15240d8745ba2(l, lid0, splat(u32::MAX), x27, ((t93[8 + j] as u64) << 32 | t93[j] as u64) as i64, ((t94[8 + j] as u64) << 32 | t94[j] as u64) as i64);
					let t98: u64 = t97 as u64;
					t95[j] = t98 as u32;
					t95[8 + j] = (t98 >> 32) as u32;
				}
				t91 = regs4(t95);
			} else {
				let t99 = splat(x27);
				t91 = i442736a7501b38d7(l, lid0, t52, t99, x25, x26);
			}
			let t100 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			x13[t100] = bsl_w(t52, t91, x13[t100]);
			let t101 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t102 = splat64(!0u64);
			x14[t101] = bsl_w(t52, t102, x14[t101]);
			let t103 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t104 = splat64(9223372036854775807i64 as u64);
			x16[t103] = bsl_w(t52, t104, x16[t103]);
			let t105 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t106 = splat64(0u64);
			x15[t105] = bsl_w(t52, t106, x15[t105]);
			let t107 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t108 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
			x17[t107] = bsl_w(t52, t108, x17[t107]);
			let t109 = (x27 as u64).wrapping_mul(4u64) as usize / 4;
			x18[t109] = bsl_r(t52, t10, x18[t109]);
			let t110 = t52 & live;
			let t111 = x27;
			x27 = x27.wrapping_add(1u32);
		}
		x28 = x6;
		let mut t112 = live;
		loop {
			let t113 = clt_r(x28, x7);
			t112 = t112 & t113;
			if !any(&t112) { break; }
			x29 = iae6bf2aa31b99726(l, lid0, t112, x0b, x0i, t23.as_ptr() as *const u8, 0u32, x28);
			x30 = i6b492f5d116eee6d(l, lid0, t112, x0b, x0i, t23.as_ptr() as *const u8, 0u32, x28, x8);
			x31 = x29 - x30;
			let t114 = x29 ^ x30;
			let t115 = x29 ^ x31;
			let t116 = t114 & t115;
			let t117 = lt64s(t116, splat64(0i64 as u64));
			let t118 = x8 & t117;
			let t119 = x24 | t118;
			x24 = bsl_r(t112, t119, x24);
			x32 = 0u32;
			let mut t120 = t112;
			loop {
				let t121 = splat(x32);
				let t122 = clt_r(t121, x4);
				t120 = t120 & t122;
				if !any(&t120) { break; }
				let t123: R<4>;
				let t124 = bits(&t120);
				if t124.count_ones() <= 2 {
					let t125 = words4(x29);
					let t126 = words4(x30);
					let mut t127 = [0u32; 16];
					let mut t128 = t124;
					while t128 != 0 {
						let j = t128.trailing_zeros() as usize;
						t128 &= t128 - 1;
						let t129 = i71d15240d8745ba2(l, lid0, splat(u32::MAX), x32, ((t125[8 + j] as u64) << 32 | t125[j] as u64) as i64, ((t126[8 + j] as u64) << 32 | t126[j] as u64) as i64);
						let t130: u64 = t129 as u64;
						t127[j] = t130 as u32;
						t127[8 + j] = (t130 >> 32) as u32;
					}
					t123 = regs4(t127);
				} else {
					let t131 = splat(x32);
					t123 = i442736a7501b38d7(l, lid0, t120, t131, x29, x30);
				}
				x33 = t123;
				let t132 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				let t133 = lt64s(x33, x11[t132]);
				let mut t134 = Z4;
				let t135 = t120 & t133;
				let t136 = t120 & !t133;
				{
					t134 = bsl_w(t135, x33, t134);
				}
				{
					let t137 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
					t134 = bsl_w(t136, x11[t137], t134);
				}
				let t138 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x11[t138] = bsl_w(t120, t134, x11[t138]);
				let t139 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				let t140 = lt64s(x12[t139], x33);
				let mut t141 = Z4;
				let t142 = t120 & t140;
				let t143 = t120 & !t140;
				{
					t141 = bsl_w(t142, x33, t141);
				}
				{
					let t144 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
					t141 = bsl_w(t143, x12[t144], t141);
				}
				let t145 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x12[t145] = bsl_w(t120, t141, x12[t145]);
				let t146 = (x32 as u64).wrapping_mul(4u64) as usize / 4;
				let t147 = !x23;
				let t148 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				let t149 = ne64(x33, x13[t148]);
				let t150 = t147 | t149;
				let mut t151 = Z2;
				let t152 = t120 & t150;
				let t153 = t120 & !t150;
				{
					t151 = bsl_r(t152, t35, t151);
				}
				{
					t151 = bsl_r(t153, t10, t151);
				}
				let t154 = x18[t146] + t151;
				x18[t146] = bsl_r(t120, t154, x18[t146]);
				let t155 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x13[t155] = bsl_w(t120, x33, x13[t155]);
				let t156 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				let t157 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				let t158 = i3d2399c3f172273a(l, lid0, t120, x33, x9[t156], x28, x10[t157]);
				let t159 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x35_0 = x14[t159];
				let t160 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x35_8 = x16[t160];
				let t161 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x36_0 = x15[t161];
				let t162 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x36_8 = x17[t162];
				let mut t163 = [[0u8; 16]; 8];
				let t164 = words4(x35_0);
				let t165 = words4(x35_8);
				for j in 0..8 { (t163[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t164[8 + j] as u64) << 32 | t164[j] as u64); (t163[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t165[8 + j] as u64) << 32 | t165[j] as u64) as i64); }
				let t166 = i9d36d878d8d1dbaf(l, lid0, t120, t163.as_ptr() as *const u8, 0u32, t158.as_ptr() as *const u8, 0u32);
				let t167 = ix_on(t120, t26);
				x35_0 = ld_u64((t166.as_ptr() as *const u8) as *const u8, t167, 16);
				let t168 = ix_on(t120, t26);
				x35_8 = ld_u64((t166.as_ptr() as *const u8).wrapping_add(8) as *const u8, t168, 16);
				let mut t169 = [[0u8; 16]; 8];
				let t170 = words4(x36_0);
				let t171 = words4(x36_8);
				for j in 0..8 { (t169[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t170[8 + j] as u64) << 32 | t170[j] as u64); (t169[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t171[8 + j] as u64) << 32 | t171[j] as u64) as i64); }
				let t172 = i1d982a365fc955e1(l, lid0, t120, t169.as_ptr() as *const u8, 0u32, t158.as_ptr() as *const u8, 0u32);
				let t173 = ix_on(t120, t26);
				x36_0 = ld_u64((t172.as_ptr() as *const u8) as *const u8, t173, 16);
				let t174 = ix_on(t120, t26);
				x36_8 = ld_u64((t172.as_ptr() as *const u8).wrapping_add(8) as *const u8, t174, 16);
				let t175 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x14[t175] = bsl_w(t120, x35_0, x14[t175]);
				let t176 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x16[t176] = bsl_w(t120, x35_8, x16[t176]);
				let t177 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x15[t177] = bsl_w(t120, x36_0, x15[t177]);
				let t178 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x17[t178] = bsl_w(t120, x36_8, x17[t178]);
				let t179 = t120 & live;
				let t180 = x32;
				x32 = x32.wrapping_add(1u32);
			}
			x23 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			let t181 = t112 & live;
			let t182 = x28 + t35;
			let t183 = x28;
			x28 = t182;
		}
		x37 = 0u32;
		let mut t184 = live;
		loop {
			let t185 = splat(x37);
			let t186 = clt_r(t185, x4);
			t184 = t184 & t186;
			if !any(&t184) { break; }
			let t187: R<2>;
			let t188 = bits(&t184);
			if t188.count_ones() <= 2 {
				let t189 = words2(x2);
				let t190 = words2(x3);
				let mut t191 = [0u32; 8];
				let mut t192 = t188;
				while t192 != 0 {
					let j = t192.trailing_zeros() as usize;
					t192 &= t192 - 1;
					let t193: *const u8 = (x0b.wrapping_add(72u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184));
					let t194 = i4fb2673becf516c2(l, lid0, splat(u32::MAX), t193, t189[j], t190[j], x37);
					t191[j] = t194;
				}
				t187 = regs2(t191);
			} else {
				let t195 = splat(x37);
				t187 = i9dc3d0eee19dc4fc(l, lid0, t184, x0b.wrapping_add(72u64 as usize), x0i, x2, x3, t195);
			}
			x38 = t187;
			let t196 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t197 = ix_on(t184, t0);
			let t198 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t197, 184);
			let t199: R<2> = lo(x38);
			let t200 = t198 + cat_w(t199, Z2);
			sta_u64(t200, t184, x11[t196]);
			let t201 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t202 = ix_on(t184, t0);
			let t203 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t202, 184);
			let t204 = splat(8u32);
			let t205 = x38 + t204;
			let t206: R<2> = lo(t205);
			let t207 = t203 + cat_w(t206, Z2);
			sta_u64(t207, t184, x12[t201]);
			let t208 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t209 = ix_on(t184, t0);
			let t210 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t209, 184);
			let t211 = splat(16u32);
			let t212 = x38 + t211;
			let t213: R<2> = lo(t212);
			let t214 = t210 + cat_w(t213, Z2);
			sta_u64(t214, t184, x14[t208]);
			let t215 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t216 = ix_on(t184, t0);
			let t217 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t216, 184);
			let t218 = splat(24u32);
			let t219 = x38 + t218;
			let t220: R<2> = lo(t219);
			let t221 = t217 + cat_w(t220, Z2);
			sta_u64(t221, t184, x16[t215]);
			let t222 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t223 = ix_on(t184, t0);
			let t224 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t223, 184);
			let t225 = splat(32u32);
			let t226 = x38 + t225;
			let t227: R<2> = lo(t226);
			let t228 = t224 + cat_w(t227, Z2);
			sta_u64(t228, t184, x15[t222]);
			let t229 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t230 = ix_on(t184, t0);
			let t231 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t230, 184);
			let t232 = splat(40u32);
			let t233 = x38 + t232;
			let t234: R<2> = lo(t233);
			let t235 = t231 + cat_w(t234, Z2);
			sta_u64(t235, t184, x17[t229]);
			let t236 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
			let t237: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x37 == 0u32 { u32::MAX } else { 0 }), x24[r])));
			let mut t238 = Z2;
			let t239 = t184 & t237;
			let t240 = t184 & !t237;
			{
				let t241 = splat(65536u32);
				t238 = bsl_r(t239, t241, t238);
			}
			{
				t238 = bsl_r(t240, t10, t238);
			}
			let t242 = x18[t236] | t238;
			let t243 = ix_on(t184, t0);
			let t244 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t243, 184);
			let t245 = splat(56u32);
			let t246 = x38 + t245;
			let t247: R<2> = lo(t246);
			let t248 = t244 + cat_w(t247, Z2);
			sta_u32(t248, t184, t242);
			let t249 = t184 & live;
			let t250 = x37;
			x37 = x37.wrapping_add(1u32);
		}
	}
}

/// `chains_scan_items_inner`.
pub(super) unsafe fn i54b1aedecff26ef5(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					id0cf9d0055c9bfeb(l, lid0, arg0);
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
							let t24 = i4842ca45fcc05a3d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4842ca45fcc05a3d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ch_bound`.
pub(super) unsafe fn i54bcb1da4862f156(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<4>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x4, mut x5, mut x7] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = splat(12u32);
	let mut t0 = live;
	loop {
		let t1 = clt_r(x4, x2);
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = splat(2u32);
		let t3 = x4 + t2;
		let t4 = splat(4u32);
		let t5 = t4 * t3;
		let t6 = x1 + t5;
		let t7 = ix_on(t0, t6);
		x5 = ld_u32(x0 as *const u8, t7, 1);
		x6 = 0u32;
		let mut t8 = t0;
		loop {
			let t9 = splat(x6);
			let t10 = clt_r(t9, x5);
			t8 = t8 & t10;
			if !any(&t8) { break; }
			let t11 = splat(8u32);
			let t12 = x4 + t11;
			let t13 = splat(4u32.wrapping_mul(x6));
			x7 = t12 + t13;
			let t14 = cge_r(x7, x2);
			let t15 = t8 & t14;
			{
				let t16 = splat(4294967295u32);
				res = bsl_r(t15, t16, res);
				live = live & !t15;
			}
			let t17 = t8 & live;
			if any(&t17) {
				let t18 = t4 * x7;
				let t19 = x1 + t18;
				let t20 = ix_on(t17, t19);
				let t21 = ld_u32(x0 as *const u8, t20, 1);
				let t22 = splat(1u32);
				let t23 = ceq_r(t21, t22);
				let t24 = t17 & t23;
				let mut t25: R<2> = t23;
				if any(&t24) {
					let t26 = x7 + t2;
					let t27: R<4>;
					let t28 = bits(&t24);
					if t28.count_ones() <= 2 {
						let t29 = words2(x1);
						let t30 = words2(t26);
						let mut t31 = [0u32; 16];
						let mut t32 = t28;
						while t32 != 0 {
							let j = t32.trailing_zeros() as usize;
							t32 &= t32 - 1;
							let t33 = i3f142ec200f4a070(l, lid0, splat(u32::MAX), x0, t29[j], t30[j]);
							let t34: u64 = t33 as u64;
							t31[j] = t34 as u32;
							t31[8 + j] = (t34 >> 32) as u32;
						}
						t27 = regs4(t31);
					} else {
						t27 = i89189c3cbb151930(l, lid0, t24, x0, x1, t26);
					}
					let t35 = eq64(t27, x3);
					t25 = bsl_r(t24, t35, t25);
				}
				let t36 = t17 & t25;
				{
					res = bsl_r(t36, x7, res);
					live = live & !t36;
				}
			}
			let t37 = t8 & live;
			let t38 = x6;
			x6 = x6.wrapping_add(1u32);
			t8 = t8 & live;
		}
		let t39 = t0 & live;
		if any(&t39) {
			let t40 = t4 * x5;
			let t41 = splat(8u32);
			let t42 = t41 + t40;
			x4 = x4 + t42;
		}
		t0 = t0 & live;
	}
	if any(&live) {
		let t43 = splat(4294967295u32);
		res = bsl_r(live, t43, res);
		live = live & !live;
	}
	res
}

/// `k0_is_statement`.
pub(super) unsafe fn i54e2463060880eb8(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> R<2> {
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let mut t0 = splat(if x1 != 0u32 { u32::MAX } else { 0 });
	if (((x1) != (0u32))) {
		let t1 = ib8e24ae35c41914d(l, lid0, splat(u32::MAX), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
		let t2 = Z2;
		t0 = ceq_r(t1, t2);
	}
	let mut t3: R<2> = t0;
	if any(&t0) {
		let t4: R<2>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i634a554b1170625f(l, lid0, splat(u32::MAX), x0, x1);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t4 = regs2(t6);
		} else {
			t4 = i634a554b1170625f(l, lid0, t0, x0, x1);
		}
		t3 = bsl_r(t0, t4, t3);
	}
	res = t3;
	return res;
}

/// `member_kills`.
pub(super) unsafe fn i54ef49fc9387b7c1(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<4>, x3: R<2>) -> R<2> {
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
		let t7 = ia9be802e42a25c01(l, lid0, t5, x0b, x0i, x1b, x1i, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t7[r]), vreinterpretq_s32_u32(t8[r]))));
		let t10: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t9[r])));
		t4 = bsl_r(t5, t10, t4);
	}
	if any(&t6) {
		let t11 = i2479ca07a84346ca(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t11[r])));
		t4 = bsl_r(t6, t12, t4);
	}
	res = tst_r(t4, t4);
	return res;
}

/// `fx_runs`.
pub(super) unsafe fn i5529e19255337dce(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: R<2>) -> R<4> {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(a1);
	let t1 = t0 + x2;
	let t2 = ix_on(live, t1);
	let t3 = a0 as *const u32;
	let mut t4 = Z2;
	let t5 = words2(t2);
	t4 = ldj_u32(|j| t3.add(t5[j] as usize) as *const u8);
	res = i09ae6b003498f218(l, lid0, live, x0, t4);
	return res;
}

/// `phase_place`.
pub(super) unsafe fn i552b0d9febbf6820(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8, x3: u32, x4: u32, x5: u32, arg8: *const u8) {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x7, mut x8, mut x11, mut x14, mut x15, mut x16, mut x18, mut x12_0, mut x13_0, mut x12_4, mut x13_4] = [Z2; 11];
	let mut live = splat(u32::MAX);
	let t0 = iota(x1i);
	let t1 = ld_u64(x1b as *const u8, t0, 64);
	let t2 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t0, 64);
	let t3 = splat(4u32.wrapping_mul(x3));
	let t4 = t2 + t3;
	let t5: R<2> = lo(t4);
	let t6 = t1 + cat_w(t5, Z2);
	x7 = lda_u32(t6, splat(u32::MAX));
	let t7 = ld_u64(x1b as *const u8, t0, 64);
	let t8 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t0, 64);
	let t9 = splat(4u32.wrapping_mul(x3));
	let t10 = t8 + t9;
	let t11: R<2> = lo(t10);
	let t12 = t7 + cat_w(t11, Z2);
	x8 = lda_u32(t12, splat(u32::MAX));
	x9 = 0u32;
	loop {
		if !(x9 < 64u32) { break; }
		x10 = x4.wrapping_add(x3.wrapping_mul(64u32).wrapping_add(x9));
		let t13 = iota(x0i);
		let t14 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t13, 40);
		let t15 = iota(x10);
		let t16 = clt_r(t15, t14);
		let t17 = iota(x4.wrapping_add(x9));
		let t18 = splat(64u32);
		let t19 = clt_r(t17, t18);
		let t20 = t19 & t16;
		let mut t21 = Z2;
		let t22 = !t20;
		if any(&t20) {
			let t23 = ix_on(t20, t0);
			let t24 = ld_u64(x1b as *const u8, t23, 64);
			let t25 = ix_on(t20, t0);
			let t26 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t25, 64);
			let t27: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t28 = t26 + t27;
			let t29: R<2> = lo(t28);
			let t30 = t24 + cat_w(t29, Z2);
			let t31 = lda_u32(t30, t20);
			t21 = bsl_r(t20, t31, t21);
		}
		{
			let t32 = splat(0i32 as u32);
			t21 = bsl_r(t22, t32, t21);
		}
		x11 = t21;
		let t33 = splat(0i32 as u32);
		let t34 = cne_r(x11, t33);
		let mut t35 = Z2;
		let t36 = !t34;
		{
			let t37 = splat(1u32);
			t35 = bsl_r(t34, t37, t35);
		}
		{
			let t38 = Z2;
			t35 = bsl_r(t36, t38, t35);
		}
		let t39 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t35, x4, x5, arg8);
		let t40 = iota(0u32);
		x12_0 = ld_u32((t39.as_ptr() as *const u8) as *const u8, t40, 8);
		x12_4 = ld_u32((t39.as_ptr() as *const u8).wrapping_add(4) as *const u8, t40, 8);
		let t41: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t33[r]))));
		let mut t42 = Z2;
		let t43 = !t41;
		{
			let t44 = splat(1u32);
			t42 = bsl_r(t41, t44, t42);
		}
		{
			let t45 = Z2;
			t42 = bsl_r(t43, t45, t42);
		}
		let t46 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t42, x4, x5, arg8);
		x13_0 = ld_u32((t46.as_ptr() as *const u8) as *const u8, t40, 8);
		x13_4 = ld_u32((t46.as_ptr() as *const u8).wrapping_add(4) as *const u8, t40, 8);
		let t47 = cne_r(x11, t33);
		if any(&t47) {
			x14 = x7 + x12_0;
			x15 = x8 + x13_0;
			let t48 = ix_on(t47, t0);
			let t49 = ld_u64(x1b as *const u8, t48, 64);
			let t50 = ix_on(t47, t0);
			let t51 = ld_u64(x1b as *const u8, t50, 64);
			let t52 = ix_on(t47, t0);
			let t53 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t52, 64);
			let t54 = ix_on(t47, t0);
			let t55 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t54, 64);
			let t56: R<2>;
			let t57 = bits(&t47);
			if t57.count_ones() <= 2 {
				let t58 = words4(t51);
				let t59 = words2(t53);
				let t60 = words2(t55);
				let mut t61 = [0u32; 8];
				let mut t62 = t57;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = ice860f928a9372d0(l, lid0, splat(u32::MAX), ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, 12u32, t59[j], t60[j]);
					t61[j] = t63;
				}
				t56 = regs2(t61);
			} else {
				t56 = ic7aab19cdb1ec431(l, lid0, t47, t51, 12u32, t53, t55);
			}
			let t64: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t65 = t56 + t64;
			let t66: R<2> = lo(t65);
			let t67 = t49 + cat_w(t66, Z2);
			x16 = lda_u32(t67, t47);
			let t68 = ix_on(t47, t0);
			let t69 = ld_u64(x1b as *const u8, t68, 64);
			let t70 = ix_on(t47, t0);
			let t71 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t70, 64);
			let t72 = splat(4u32);
			let t73 = t72 * x14;
			let t74 = t71 + t73;
			let t75: R<2> = lo(t74);
			let t76 = t69 + cat_w(t75, Z2);
			sta_u32(t76, t47, x16);
			let t77: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t33[r]))));
			let mut t78 = Z2;
			let t79 = t47 & t77;
			let t80 = t47 & !t77;
			{
				let t81 = splat(1u32);
				t78 = bsl_r(t79, t81, t78);
			}
			{
				let t82 = splat(4294967295u32);
				t78 = bsl_r(t80, t82, t78);
			}
			let t83 = ix_on(t47, t0);
			let t84 = ld_u64(x1b as *const u8, t83, 64);
			let t85 = ix_on(t47, t0);
			let t86 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t85, 64);
			let t87 = t72 * x14;
			let t88 = t86 + t87;
			let t89: R<2> = lo(t88);
			let t90 = t84 + cat_w(t89, Z2);
			sta_u32(t90, t47, t78);
			let t91 = ix_on(t47, t0);
			let t92 = ld_u64(x1b as *const u8, t91, 64);
			let t93 = ix_on(t47, t0);
			let t94 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t93, 64);
			let t95 = t72 * x14;
			let t96 = t94 + t95;
			let t97: R<2> = lo(t96);
			let t98 = t92 + cat_w(t97, Z2);
			sta_u32(t98, t47, x15);
			let t99: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t33[r]))));
			let t100 = ix_on(t47, t13);
			let t101 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t100, 40);
			let t102 = t101 + splat64(12u64);
			let t103 = lda_u32(t102, t47);
			let t104 = Z2;
			let t105 = cne_r(t103, t104);
			let t106 = t99 & t105;
			let t107 = t47 & t106;
			if any(&t107) {
				let t108 = ix_on(t107, t0);
				let t109 = ld_u64(x1b as *const u8, t108, 64);
				let t110 = ix_on(t107, t0);
				let t111 = ld_u32(x1b.wrapping_add(60u64 as usize) as *const u8, t110, 64);
				let t112 = t72 * x15;
				let t113 = t111 + t112;
				let t114: R<2> = lo(t113);
				let t115 = t109 + cat_w(t114, Z2);
				sta_u32(t115, t107, x16);
			}
			let t116 = t47 & !t106;
			if any(&t116) {
				let t117: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t33[r]))));
				let t118 = t116 & t117;
				if any(&t118) {
					x17 = 0u32;
					let t119: R<2>;
					let t120 = bits(&t118);
					if t120.count_ones() <= 2 {
						let mut t121 = [0u32; 8];
						let mut t122 = t120;
						while t122 != 0 {
							let j = t122.trailing_zeros() as usize;
							t122 &= t122 - 1;
							let t123 = i20fd5c7dce12d036(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
							t121[j] = t123;
						}
						t119 = regs2(t121);
					} else {
						t119 = i44320737b8ba6a8a(l, lid0, t118, x0b, x0i);
					}
					x18 = t119;
					let mut t124 = t118;
					loop {
						let t125 = splat(x17);
						let t126 = clt_r(t125, x18);
						t124 = t124 & t126;
						if !any(&t124) { break; }
						let t127: R<2>;
						let t128 = bits(&t124);
						if t128.count_ones() <= 2 {
							let mut t129 = [0u32; 8];
							let mut t130 = t128;
							while t130 != 0 {
								let j = t130.trailing_zeros() as usize;
								t130 &= t130 - 1;
								let t131 = ib9507f17ac7b4be4(l, lid0, splat(u32::MAX), x2);
								t129[j] = t131;
							}
							t127 = regs2(t129);
						} else {
							let t132 = ib9507f17ac7b4be4(l, lid0, t124, x2);
							t127 = splat(t132);
						}
						let t133 = splat(x17);
						let t134 = i29f65ca31f6a7bd9(l, lid0, t124, x0b, x0i, x16, t133);
						icebc6bd4484b74ed(l, lid0, t124, x2, t127, x15, x17, t134);
						let t135 = t124 & live;
						let t136 = x17;
						x17 = x17.wrapping_add(1u32);
					}
				}
			}
		}
		x7 = x7 + x12_4;
		x8 = x8 + x13_4;
		x9 = x9.wrapping_add(x5);
	}
}

/// `ix_less`.
pub(super) unsafe fn i552f5e98072c429a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x10: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x8, mut x9, mut x11, mut x14, mut x15] = [Z2; 8];
	let [mut x6, mut x7, mut x12, mut x13] = [Z4; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t1, 112);
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t4, 112);
	let mut t6x = [0u32; 8];
	let mut t6y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), x2[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t5[r]); }
	for j in 0..8 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4))]);
	let t7 = cne_r(x3, x4);
	let t8 = live & t7;
	{
		let t9 = clt_r(x3, x4);
		res = bsl_r(t8, t9, res);
		live = live & !t8;
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t10, 112);
		let t12 = cge_r(x3, t11);
		let t13 = live & t12;
		if any(&t13) {
			let t14 = ix_on(t13, t0);
			let t15 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(32u64 as usize).wrapping_add(16u64 as usize) as *const u8, t14, 112);
			let t16 = ix_on(t13, t0);
			let t17 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t16, 112);
			let t18 = x3 - t17;
			let t19: R<2>;
			let t20 = bits(&t13);
			if t20.count_ones() <= 2 {
				let t21 = words4(t15);
				let t22 = words2(t18);
				let mut t23 = [0u32; 8];
				let mut t24 = t20;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = ife423366230c8253(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, t22[j]);
					t23[j] = t25;
				}
				t19 = regs2(t23);
			} else {
				t19 = i01c3737e505defc3(l, lid0, t13, t15, t18);
			}
			x5 = t19;
			let t26 = ix_on(t13, t0);
			let t27 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t26, 112);
			let mut t28x = [0u32; 8];
			let mut t28y = [0u32; 8];
			for r in 0..2 { vst1q_u32(t28x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t28y.as_mut_ptr().add(4 * r), t27[r]); }
			for j in 0..8 { t28x[j] = (t28x[j] as u32).checked_rem(t28y[j] as u32).unwrap_or(0) as u32; }
			let t29: R<2> = R([vld1q_u32(t28x.as_ptr().add(0)), vld1q_u32(t28x.as_ptr().add(4))]);
			x6 = i86475c2069432f04(l, lid0, t13, x0b.wrapping_add(40u64 as usize), x0i, t29, x5);
			let t30 = ix_on(t13, t0);
			let t31 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t30, 112);
			let mut t32x = [0u32; 8];
			let mut t32y = [0u32; 8];
			for r in 0..2 { vst1q_u32(t32x.as_mut_ptr().add(4 * r), x2[r]); vst1q_u32(t32y.as_mut_ptr().add(4 * r), t31[r]); }
			for j in 0..8 { t32x[j] = (t32x[j] as u32).checked_rem(t32y[j] as u32).unwrap_or(0) as u32; }
			let t33: R<2> = R([vld1q_u32(t32x.as_ptr().add(0)), vld1q_u32(t32x.as_ptr().add(4))]);
			x7 = i86475c2069432f04(l, lid0, t13, x0b.wrapping_add(40u64 as usize), x0i, t33, x5);
			let t34 = ne64(x6, x7);
			let mut t35 = Z2;
			let t36 = t13 & t34;
			let t37 = t13 & !t34;
			{
				let t38 = lt64s(x6, x7);
				let t39: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t38[r])));
				t35 = bsl_r(t36, t39, t35);
			}
			{
				let t40 = clt_r(x1, x2);
				let t41: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t40[r])));
				t35 = bsl_r(t37, t41, t35);
			}
			let t42 = tst_r(t35, t35);
			res = bsl_r(t13, t42, res);
			live = live & !t13;
		}
		if any(&live) {
			let t43 = ix_on(live, t0);
			let t44 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t43, 112);
			let t45 = cge_r(x3, t44);
			let t46 = live & t45;
			if any(&t46) {
				let t47 = ix_on(t46, t0);
				let t48 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t47, 112);
				let t49 = splat(120u32);
				let t50 = x3 * t49;
				x8 = t48 + t50;
				let t51 = ix_on(t46, t0);
				let t52 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t51, 112);
				let t53 = Z2;
				let t54 = x8 + t53;
				let t55: R<2> = lo(t54);
				let t56 = t52 + cat_w(t55, Z2);
				x9 = lda_u32(t56, t46);
				x10 = 0u32;
				let mut t57 = t46;
				loop {
					let t58 = splat(x10);
					let t59 = clt_r(t58, x9);
					t57 = t57 & t59;
					if !any(&t57) { break; }
					let t60 = ix_on(t57, t0);
					let t61 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t60, 112);
					let t62: R<2> = lo(x8);
					let t63 = t61 + cat_w(t62, Z2);
					let t64 = t63 + splat64(8u64);
					let t65 = t64 + splat64(2u32.wrapping_mul(x10) as u64);
					x11 = lda_u16(t65, t57);
					let t66 = ix_on(t57, t0);
					let t67 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t66, 112);
					let mut t68x = [0u32; 8];
					let mut t68y = [0u32; 8];
					for r in 0..2 { vst1q_u32(t68x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t68y.as_mut_ptr().add(4 * r), t67[r]); }
					for j in 0..8 { t68x[j] = (t68x[j] as u32).checked_rem(t68y[j] as u32).unwrap_or(0) as u32; }
					let t69: R<2> = R([vld1q_u32(t68x.as_ptr().add(0)), vld1q_u32(t68x.as_ptr().add(4))]);
					x12 = i86475c2069432f04(l, lid0, t57, x0b.wrapping_add(40u64 as usize), x0i, t69, x11);
					let t70 = ix_on(t57, t0);
					let t71 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t70, 112);
					let mut t72x = [0u32; 8];
					let mut t72y = [0u32; 8];
					for r in 0..2 { vst1q_u32(t72x.as_mut_ptr().add(4 * r), x2[r]); vst1q_u32(t72y.as_mut_ptr().add(4 * r), t71[r]); }
					for j in 0..8 { t72x[j] = (t72x[j] as u32).checked_rem(t72y[j] as u32).unwrap_or(0) as u32; }
					let t73: R<2> = R([vld1q_u32(t72x.as_ptr().add(0)), vld1q_u32(t72x.as_ptr().add(4))]);
					x13 = i86475c2069432f04(l, lid0, t57, x0b.wrapping_add(40u64 as usize), x0i, t73, x11);
					let t74 = ne64(x12, x13);
					let t75 = t57 & t74;
					{
						let t76 = lt64s(x12, x13);
						res = bsl_r(t75, t76, res);
						live = live & !t75;
					}
					let t77 = t57 & live;
					let t78 = x10;
					x10 = x10.wrapping_add(1u32);
					t57 = t57 & live;
				}
				let t79 = t46 & live;
				if any(&t79) {
					let t80 = clt_r(x1, x2);
					res = bsl_r(t79, t80, res);
					live = live & !t79;
				}
			}
			if any(&live) {
				let t81 = ix_on(live, t0);
				let t82 = ld_u64(x0b as *const u8, t81, 112);
				let t83 = ix_on(live, t0);
				let t84 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t83, 112);
				let t85 = splat(8u32);
				let t86 = t85 * x1;
				let t87 = t84 + t86;
				let t88: R<2> = lo(t87);
				let t89 = t82 + cat_w(t88, Z2);
				let t90 = lda_u64(t89, live);
				let t91: R<2> = lo(t90);
				let t92 = ix_on(live, t0);
				let t93 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t92, 112);
				x14 = t91 & t93;
				let t94 = ix_on(live, t0);
				let t95 = ld_u64(x0b as *const u8, t94, 112);
				let t96 = ix_on(live, t0);
				let t97 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t96, 112);
				let t98 = t85 * x2;
				let t99 = t97 + t98;
				let t100: R<2> = lo(t99);
				let t101 = t95 + cat_w(t100, Z2);
				let t102 = lda_u64(t101, live);
				let t103: R<2> = lo(t102);
				let t104 = ix_on(live, t0);
				let t105 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t104, 112);
				x15 = t103 & t105;
				let t106 = cne_r(x14, x15);
				let t107 = live & t106;
				{
					let t108 = clt_r(x14, x15);
					res = bsl_r(t107, t108, res);
					live = live & !t107;
				}
				if any(&live) {
					let t109 = clt_r(x1, x2);
					res = bsl_r(live, t109, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `n_add`.
#[inline]
pub(super) unsafe fn i5530df9743aa1ba0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(4usize) as *const u32).read_unaligned();
	return res;
}

/// `wv_lost`.
pub(super) unsafe fn i55481fb557eee282(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i42df9b8a8d868343(l, lid0, live, x2, x3, 2u32);
	let mut t1 = splat(if ((x2.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned() as i32) < 0i32 { u32::MAX } else { 0 });
	if ((((((x2.wrapping_add(((t0) as u64) as usize) as *const u32).read_unaligned()) as i32)) < (0i32))) {
		let t2 = i4f49256f8d20c8e1(l, lid0, live, x0, x1, x2, x3, x4);
		let t3 = splat(4294967295u32);
		t1 = ceq_r(t2, t3);
	}
	res = t1;
	return res;
}

/// `rel_seal`.
pub(super) unsafe fn i5593c94f1575f9de(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0: u32;
	if ((x2) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		t0 = x2;
	}
	(x0.wrapping_add((x1 as u64) as usize).wrapping_add(16usize) as *mut u16).write_unaligned(t0 as u16);
	let t1: u32;
	if ((x2) == (4294967295u32)) {
		t1 = 0u32;
	} else {
		t1 = 1u32;
	}
	(x0.wrapping_add((x1.wrapping_add(32u32) as u64) as usize) as *mut u32).write_unaligned(t1);
	(x0.wrapping_add((x1.wrapping_add(36u32) as u64) as usize) as *mut u32).write_unaligned(x3);
	let t2 = iab27b13fd62717fc(l, lid0, live, x0, x1);
	(x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(t2);
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() | 1u32);
}

