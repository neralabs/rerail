//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_map_holds`.
pub(super) unsafe fn if4b1f2f89837592f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>, x4: R<2>, x5: &mut [R<4>; 16], x6: R<2>) -> R<2> {
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z2; 4];
	let mut x12 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(268435455u32);
	let t1 = x4 & t0;
	let t2 = splat(1u32);
	x7 = t1 - t2;
	let t3 = splat(2147483648u32);
	let t4 = x4 & t3;
	let t5 = Z2;
	let t6 = cne_r(t4, t5);
	let t7 = live & t6;
	if any(&t7) {
		let t8 = iota(x2i);
		let t9 = ix_on(t7, t8);
		let t10 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t9, 88);
		let t11 = splat(8u32);
		let t12 = t11 * x7;
		let t13 = t12 + t5;
		let t14 = splat(4u32);
		let t15 = t14 * t13;
		let t16 = splat(480u32);
		let t17 = t16 + t15;
		let t18: R<2> = lo(t17);
		let t19 = t10 + cat_w(t18, Z2);
		x8 = lda_u32(t19, t7);
		let t20: R<2>;
		let t21 = bits(&t7);
		if t21.count_ones() <= 2 {
			let t22 = words4(x1);
			let t23 = words2(x8);
			let mut t24 = [0u32; 8];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j], 2u32);
				t24[j] = t26;
			}
			t20 = regs2(t24);
		} else {
			t20 = iac98e9ce7091c25a(l, lid0, t7, x1, x8, 2u32);
		}
		x9 = t20;
		let t27 = ix_on(t7, t8);
		let t28 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t27, 88);
		let t29 = t11 * x7;
		let t30 = t29 + t2;
		let t31 = t14 * t30;
		let t32 = t16 + t31;
		let t33: R<2> = lo(t32);
		let t34 = t28 + cat_w(t33, Z2);
		x10 = lda_u32(t34, t7);
		x11 = 0u32;
		let mut t35 = t7;
		loop {
			let t36 = splat(x11);
			let t37 = clt_r(t36, x6);
			t35 = t35 & t37;
			if !any(&t35) { break; }
			let t38 = splat(x11);
			let t39 = i6bf107459ecff894(l, lid0, t35, x0, x1, x8, x9, x10, t38);
			let t40 = (x11 as u64).wrapping_mul(8u64) as usize / 8;
			let t41 = ne64(t39, (*x5)[t40]);
			let t42 = t35 & t41;
			{
				let t43 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t42, t43, res);
				live = live & !t42;
			}
			let t44 = t35 & live;
			let t45 = x11;
			x11 = x11.wrapping_add(1u32);
			t35 = t35 & live;
		}
		let t46 = t7 & live;
		if any(&t46) {
			let t47 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t46, t47, res);
			live = live & !t46;
		}
	}
	if any(&live) {
		let t48: R<4>;
		let t49 = bits(&live);
		if t49.count_ones() <= 2 {
			let t50 = words4(x0);
			let t51 = words2(x3);
			let mut t52 = [0u32; 16];
			let mut t53 = t49;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				let t54 = i1ad727a5708afe63(l, lid0, splat(u32::MAX), ((t50[8 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t51[j]);
				let t55: u64 = t54 as usize as u64;
				t52[j] = t55 as u32;
				t52[8 + j] = (t55 >> 32) as u32;
			}
			t48 = regs4(t52);
		} else {
			t48 = ie66122626463e28e(l, lid0, live, x0, x2b, x2i, x3);
		}
		x12 = t48;
		let t56 = addrs_w(x12, live);
		x13 = 0u32;
		let mut t57 = live;
		loop {
			let t58 = splat(x13);
			let t59 = clt_r(t58, x6);
			t57 = t57 & t59;
			if !any(&t57) { break; }
			let t60: R<4>;
			let t61 = bits(&t57);
			if t61.count_ones() <= 2 {
				let t62 = words4(x12);
				let t63 = words2(x7);
				let mut t64 = [0u32; 16];
				let mut t65 = t61;
				while t65 != 0 {
					let j = t65.trailing_zeros() as usize;
					t65 &= t65 - 1;
					let t66 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], x13);
					let t67: u64 = t66 as u64;
					t64[j] = t67 as u32;
					t64[8 + j] = (t67 >> 32) as u32;
				}
				t60 = regs4(t64);
			} else {
				let t68 = splat(x13);
				t60 = i1c5ec8f209decd30(l, lid0, t57, x12, x7, t68);
			}
			let t69 = (x13 as u64).wrapping_mul(8u64) as usize / 8;
			let t70 = ne64(t60, (*x5)[t69]);
			let t71 = t57 & t70;
			{
				let t72 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t71, t72, res);
				live = live & !t71;
			}
			let t73 = t57 & live;
			let t74 = x13;
			x13 = x13.wrapping_add(1u32);
			t57 = t57 & live;
		}
		if any(&live) {
			let t75 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t75, res);
			live = live & !live;
		}
	}
	res
}

/// `delta_runs_end`.
pub(super) unsafe fn if4bac6e5356afdfa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u64) -> u64 {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x3 = i0139c86ddb239e64(l, lid0, live, 1032u64);
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		let t0: u32;
		if (((((x0.wrapping_add((((376u32).wrapping_add(x4)) as u64) as usize) as *const u8).read_unaligned()) as u32)) == (1u32)) {
			t0 = 8u32;
		} else {
			t0 = 4u32;
		}
		x3 = i0139c86ddb239e64(l, lid0, live, x3.wrapping_add((t0 as u64).wrapping_mul(x2)));
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t2 = i0139c86ddb239e64(l, lid0, live, x3.wrapping_add(4u64.wrapping_mul(x2)));
	x3 = i0139c86ddb239e64(l, lid0, live, t2.wrapping_add(4u64.wrapping_mul(x2)));
	x5 = i6a8e7296763d5c50(l, lid0, live, x2);
	let t3 = i0139c86ddb239e64(l, lid0, live, x3.wrapping_add(4u64.wrapping_mul(x5)));
	x3 = i0139c86ddb239e64(l, lid0, live, t3.wrapping_add(4u64.wrapping_mul(x5)));
	x6 = 0u32;
	loop {
		if !(x6 < x1) { break; }
		let t4 = ib70510015526e4e2(l, lid0, live, x0, x6);
		if t4 {
			let t5 = i0139c86ddb239e64(l, lid0, live, x3.wrapping_add(4u64.wrapping_mul(x5)));
			x3 = i0139c86ddb239e64(l, lid0, live, t5.wrapping_add(4u64.wrapping_mul(x2)));
		}
		let t6 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x3;
	return res;
}

/// `runs_index`.
pub(super) unsafe fn if532d5805b2f1cbc(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) {
	let mut x9: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x12, mut x14, mut x16, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25] = [Z2; 14];
	let [mut x3, mut x4, mut x11, mut x15, mut x17, mut x20, mut x23] = [Z4; 7];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i89841401eb335ebe(l, lid0, live, x0, x1);
	idcd9b65822c55cf7(l, lid0, live);
	x4 = i225409e879c226f2(l, lid0, live, x0);
	let t0 = addrs_w(x4, live);
	let t1 = x0 + splat64(632u64);
	x5 = lda_u32(t1, live);
	let t2: R<2> = lo(x3);
	x6 = t2 & x5;
	x7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	let mut t3 = live;
	let mut t4 = Z2;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t3 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t3[r], t4[r]), t5[r])));
		if !any(&t3) { break; }
		let mut t6 = Z2;
		let t7: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x6[r])));
		let t8: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x6[r])));
		let t9 = cat_w(t7, t8);
		let t10 = x4 + t9;
		let t11: R<2>;
		let t12 = bits(&t3);
		if t12.count_ones() <= 2 {
			let t13 = words4(t10);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as u64 as usize as *const u8);
				t14[j] = t16;
			}
			t11 = regs2(t14);
		} else {
			t11 = ib6e985dd9d3ad122(l, lid0, t3, t10);
		}
		x8 = t11;
		let t17 = Z2;
		let t18 = ceq_r(x8, t17);
		let t19 = t3 & t18;
		if any(&t19) {
			let t20: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x6[r])));
			let t21: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x6[r])));
			let t22 = cat_w(t20, t21);
			let t23 = x4 + t22;
			let t24 = splat(1u32);
			let t25 = x1 + t24;
			let t26 = ife9d57c6dc79fc4e(l, lid0, t19, t23, t17, t25);
			x8 = bsl_r(t19, t26, x8);
			let t27 = ceq_r(x8, t17);
			let t28 = t19 & t27;
			if any(&t28) {
				let t29 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x7 = bsl_r(t28, t29, x7);
				t4 = t4 | t28;
			}
			let t30: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t19[r], live[r]), t4[r]), t6[r])));
			if any(&t30) {
				let t31 = splat(4294967295u32);
				let t32 = ceq_r(x8, t31);
				let t33 = t30 & t32;
				if any(&t33) {
					t6 = t6 | t33;
				}
			}
		}
		let t34: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t3[r], live[r]), t4[r]), t6[r])));
		if any(&t34) {
			let t35 = bits(&t34);
			if t35.count_ones() <= 2 {
				let mut t36 = t35;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					idcd9b65822c55cf7(l, lid0, splat(u32::MAX));
				}
			} else {
				idcd9b65822c55cf7(l, lid0, t34);
			}
			let t37 = splat(1u32);
			let t38 = x8 - t37;
			let t39: R<2>;
			let t40 = bits(&t34);
			if t40.count_ones() <= 2 {
				let t41 = words4(x0);
				let t42 = words2(t38);
				let t43 = words2(x1);
				let mut t44 = [0u32; 8];
				let mut t45 = t40;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i5eb7d00ccccb48d8(l, lid0, splat(u32::MAX), ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j], t43[j]);
					t44[j] = if t46 { u32::MAX } else { 0 };
				}
				t39 = regs2(t44);
			} else {
				t39 = ib31cdc434f95ab52(l, lid0, t34, x0, t38, x1);
			}
			let t47 = t34 & t39;
			if any(&t47) {
				t4 = t4 | t47;
			}
			let t48: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t34[r], live[r]), t4[r]), t6[r])));
			if any(&t48) {
				let t49 = x6 + t37;
				let t50 = t49 & x5;
				x6 = bsl_r(t48, t50, x6);
			}
		}
		let t51: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t4[r])));
	}
	let t52 = x0 + splat64(608u64);
	let t53 = lda_u64(t52, live);
	let t54 = splat(4u32);
	let t55 = t54 * x1;
	let t56: R<2> = lo(t55);
	let t57 = t53 + cat_w(t56, Z2);
	let t58 = x0 + t57;
	sta_u32(t58, live, x6);
	let t59 = live & x7;
	if any(&t59) {
		x9 = 0u32;
		let t60: R<2>;
		let t61 = bits(&t59);
		if t61.count_ones() <= 2 {
			let t62 = words4(x0);
			let mut t63 = [0u32; 8];
			let mut t64 = t61;
			while t64 != 0 {
				let j = t64.trailing_zeros() as usize;
				t64 &= t64 - 1;
				let t65 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8);
				t63[j] = t65;
			}
			t60 = regs2(t63);
		} else {
			t60 = i61236e0dd72aa90f(l, lid0, t59, x0);
		}
		x10 = t60;
		let mut t66 = t59;
		loop {
			let t67 = splat(x9);
			let t68 = clt_r(t67, x10);
			t66 = t66 & t68;
			if !any(&t66) { break; }
			let mut t69 = Z2;
			let t70 = x0 + splat64(648u32.wrapping_add(8u32.wrapping_mul(x9)) as u64);
			x11 = lda_u64(t70, t66);
			let t71 = eq64(x11, splat64(0u64));
			let t72 = t66 & t71;
			if any(&t72) {
				t69 = t69 | t72;
			}
			let t73: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t66[r], live[r]), t69[r])));
			if any(&t73) {
				let t74 = x0 + x11;
				let t75: R<4>;
				let t76 = bits(&t73);
				if t76.count_ones() <= 2 {
					let t77 = words4(x0);
					let t78 = words2(x1);
					let mut t79 = [0u32; 16];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j], x9);
						let t82: u64 = t81 as u64;
						t79[j] = t82 as u32;
						t79[8 + j] = (t82 >> 32) as u32;
					}
					t75 = regs4(t79);
				} else {
					let t83 = splat(x9);
					t75 = i1c5ec8f209decd30(l, lid0, t73, x0, x1, t83);
				}
				let t84: R<2>;
				let t85 = bits(&t73);
				if t85.count_ones() <= 2 {
					let t86 = words4(t75);
					let t87 = words2(x5);
					let mut t88 = [0u32; 8];
					let mut t89 = t85;
					while t89 != 0 {
						let j = t89.trailing_zeros() as usize;
						t89 &= t89 - 1;
						let t90 = i0564154e4e0dd4d3(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as i64, t87[j]);
						t88[j] = t90;
					}
					t84 = regs2(t88);
				} else {
					t84 = i6d69a71eb8b38c81(l, lid0, t73, t75, x5);
				}
				let t91: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t84[r])));
				let t92: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t84[r])));
				let t93 = cat_w(t91, t92);
				let t94 = t74 + t93;
				let t95 = splat(1u32);
				let t96 = x1 + t95;
				x12 = ie4fc8ca953bb18c1(l, lid0, t73, t94, t96);
				let t97: R<4>;
				let t98 = bits(&t73);
				if t98.count_ones() <= 2 {
					let t99 = words4(x11);
					let t100 = words2(x5);
					let mut t101 = [0u32; 16];
					let mut t102 = t98;
					while t102 != 0 {
						let j = t102.trailing_zeros() as usize;
						t102 &= t102 - 1;
						let t103 = ie86df168e04c778f(l, lid0, splat(u32::MAX), (t99[8 + j] as u64) << 32 | t99[j] as u64, t100[j]);
						let t104: u64 = t103;
						t101[j] = t104 as u32;
						t101[8 + j] = (t104 >> 32) as u32;
					}
					t97 = regs4(t101);
				} else {
					t97 = ib9319917d47ffa77(l, lid0, t73, x11, x5);
				}
				let t105 = t54 * x1;
				let t106: R<2> = lo(t105);
				let t107 = t97 + cat_w(t106, Z2);
				let t108 = x0 + t107;
				sta_u32(t108, t73, x12);
			}
			let t109 = t66 & live;
			let t110 = x9;
			x9 = x9.wrapping_add(1u32);
		}
	}
	let t111 = splat(0i32 as u32);
	let t112: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x2[r]), vreinterpretq_s32_u32(t111[r]))));
	let t113 = t112 & live;
	if any(&t113) {
		x13 = 0u32;
		x14 = i61236e0dd72aa90f(l, lid0, live, x0);
		let mut t114 = live;
		loop {
			let t115 = splat(x13);
			let t116 = clt_r(t115, x14);
			t114 = t114 & t116;
			if !any(&t114) { break; }
			let t117: R<4>;
			let t118 = bits(&t114);
			if t118.count_ones() <= 2 {
				let t119 = words4(x0);
				let t120 = words2(x1);
				let mut t121 = [0u32; 16];
				let mut t122 = t118;
				while t122 != 0 {
					let j = t122.trailing_zeros() as usize;
					t122 &= t122 - 1;
					let t123 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t119[8 + j] as u64) << 32 | t119[j] as u64) as usize as *const u8, t120[j], x13);
					let t124: u64 = t123 as u64;
					t121[j] = t124 as u32;
					t121[8 + j] = (t124 >> 32) as u32;
				}
				t117 = regs4(t121);
			} else {
				let t125 = splat(x13);
				t117 = i1c5ec8f209decd30(l, lid0, t114, x0, x1, t125);
			}
			x15 = t117;
			let t126 = x0 + splat64(376u32.wrapping_add(x13) as u64);
			let t127 = lda_u8(t126, t114);
			let t128 = splat(1u32);
			x16 = ceq_r(t127, t128);
			x17 = x15 ^ splat64(9223372036854775808u64);
			let mut t129 = Z2;
			let t130 = t114 & x16;
			let t131 = t114 & !x16;
			{
				let t132: R<2> = lo(x17);
				t129 = bsl_r(t130, t132, t129);
			}
			{
				let t133: R<2> = lo(x15);
				let t134 = splat(2147483648u32);
				let t135 = t133 ^ t134;
				t129 = bsl_r(t131, t135, t129);
			}
			x18 = t129;
			let mut t136 = Z2;
			let t137 = t114 & x16;
			let t138 = t114 & !x16;
			{
				let t139 = shr64(x17, 32u64 as u32);
				let t140: R<2> = lo(t139);
				t136 = bsl_r(t137, t140, t136);
			}
			{
				let t141 = Z2;
				t136 = bsl_r(t138, t141, t136);
			}
			x19 = t136;
			let t142 = x0 + splat64(776u64);
			x20 = t142 + splat64(16u32.wrapping_mul(x13) as u64);
			let t143 = addrs_w(x20, t114);
			let t144: R<2>;
			let t145 = bits(&t114);
			if t145.count_ones() <= 2 {
				let t146 = words4(x20);
				let mut t147 = [0u32; 8];
				let mut t148 = t145;
				while t148 != 0 {
					let j = t148.trailing_zeros() as usize;
					t148 &= t148 - 1;
					let t149 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t146[8 + j] as u64) << 32 | t146[j] as u64) as usize as *const u8);
					t147[j] = t149;
				}
				t144 = regs2(t147);
			} else {
				t144 = ib6e985dd9d3ad122(l, lid0, t114, x20);
			}
			let t150 = clt_r(x18, t144);
			let t151 = t114 & t150;
			{
				let t152 = i30f3bc89144e4eaa(l, lid0, t151, x20, x18);
			}
			let t153 = x20 + splat64(1u64.wrapping_mul(4u64));
			let t154: [usize; 8] = core::array::from_fn(|j| t143[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
			let t155: R<2>;
			let t156 = bits(&t114);
			if t156.count_ones() <= 2 {
				let t157 = words4(t153);
				let mut t158 = [0u32; 8];
				let mut t159 = t156;
				while t159 != 0 {
					let j = t159.trailing_zeros() as usize;
					t159 &= t159 - 1;
					let t160 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t157[8 + j] as u64) << 32 | t157[j] as u64) as u64 as usize as *const u8);
					t158[j] = t160;
				}
				t155 = regs2(t158);
			} else {
				t155 = ib6e985dd9d3ad122(l, lid0, t114, t153);
			}
			let t161 = cgt_r(x18, t155);
			let t162 = t114 & t161;
			{
				let t163 = x20 + splat64(1u64.wrapping_mul(4u64));
				let t164: [usize; 8] = core::array::from_fn(|j| t143[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
				let t165 = i574d8ee121029aee(l, lid0, t162, t163, x18);
			}
			let t166 = x20 + splat64(2u64.wrapping_mul(4u64));
			let t167: [usize; 8] = core::array::from_fn(|j| t143[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
			let t168: R<2>;
			let t169 = bits(&t114);
			if t169.count_ones() <= 2 {
				let t170 = words4(t166);
				let mut t171 = [0u32; 8];
				let mut t172 = t169;
				while t172 != 0 {
					let j = t172.trailing_zeros() as usize;
					t172 &= t172 - 1;
					let t173 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t170[8 + j] as u64) << 32 | t170[j] as u64) as u64 as usize as *const u8);
					t171[j] = t173;
				}
				t168 = regs2(t171);
			} else {
				t168 = ib6e985dd9d3ad122(l, lid0, t114, t166);
			}
			let t174 = clt_r(x19, t168);
			let t175 = t114 & t174;
			{
				let t176 = x20 + splat64(2u64.wrapping_mul(4u64));
				let t177: [usize; 8] = core::array::from_fn(|j| t143[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
				let t178 = i30f3bc89144e4eaa(l, lid0, t175, t176, x19);
			}
			let t179 = x20 + splat64(3u64.wrapping_mul(4u64));
			let t180: [usize; 8] = core::array::from_fn(|j| t143[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
			let t181: R<2>;
			let t182 = bits(&t114);
			if t182.count_ones() <= 2 {
				let t183 = words4(t179);
				let mut t184 = [0u32; 8];
				let mut t185 = t182;
				while t185 != 0 {
					let j = t185.trailing_zeros() as usize;
					t185 &= t185 - 1;
					let t186 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t183[8 + j] as u64) << 32 | t183[j] as u64) as u64 as usize as *const u8);
					t184[j] = t186;
				}
				t181 = regs2(t184);
			} else {
				t181 = ib6e985dd9d3ad122(l, lid0, t114, t179);
			}
			let t187 = cgt_r(x19, t181);
			let t188 = t114 & t187;
			{
				let t189 = x20 + splat64(3u64.wrapping_mul(4u64));
				let t190: [usize; 8] = core::array::from_fn(|j| t143[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
				let t191 = i574d8ee121029aee(l, lid0, t188, t189, x19);
			}
			let t192 = t114 & live;
			let t193 = x13;
			x13 = x13.wrapping_add(1u32);
		}
	}
	let t194 = i5ec5b396dcd46c47(l, lid0, live, x0);
	let t195: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x6[r])));
	let t196: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x6[r])));
	let t197 = cat_w(t195, t196);
	let t198 = t194 + t197;
	x21 = i1e5b5188ef48fa5e(l, lid0, live, t198, x2);
	let t199 = ceq_r(x21, t111);
	let t200 = cne_r(x2, t111);
	let t201 = t199 & t200;
	let mut t202 = Z2;
	let t203 = live & t201;
	let t204 = live & !t201;
	{
		let t205 = splat(1i32 as u32);
		t202 = bsl_r(t203, t205, t202);
	}
	{
		t202 = bsl_r(t204, t111, t202);
	}
	let t206 = cne_r(x21, t111);
	let t207 = x21 + x2;
	let t208 = ceq_r(t207, t111);
	let t209 = t206 & t208;
	let mut t210 = Z2;
	let t211 = live & t209;
	let t212 = live & !t209;
	{
		let t213 = splat(1i32 as u32);
		t210 = bsl_r(t211, t213, t210);
	}
	{
		t210 = bsl_r(t212, t111, t210);
	}
	x22 = t202 - t210;
	let t214 = cne_r(x22, t111);
	let t215 = live & t214;
	{
		let t216 = x0 + splat64(644u64);
		let t217 = i1e5b5188ef48fa5e(l, lid0, t215, t216, x22);
	}
	let t218 = sx64(x2);
	x23 = x3 * t218;
	let t219 = x0 + splat64(636u64);
	let t220: R<2> = lo(x23);
	x24 = i1e5b5188ef48fa5e(l, lid0, live, t219, t220);
	let t221: R<2> = lo(x23);
	let t222 = x24 + t221;
	let t223 = clt_r(t222, x24);
	let mut t224 = Z2;
	let t225 = live & t223;
	let t226 = live & !t223;
	{
		let t227 = splat(1u32);
		t224 = bsl_r(t225, t227, t224);
	}
	{
		let t228 = Z2;
		t224 = bsl_r(t226, t228, t224);
	}
	x25 = t224;
	let t229 = x0 + splat64(640u64);
	let t230 = shr64(x23, 32u64 as u32);
	let t231: R<2> = lo(t230);
	let t232 = t231 + x25;
	let t233 = i1e5b5188ef48fa5e(l, lid0, live, t229, t232);
}

/// `probe_cmp`.
pub(super) unsafe fn if5e561875f91cac8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x3);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = regs2(t6);
		} else {
			let t9 = splat(x4);
			t3 = icf0024cbfeca44f8(l, lid0, t0, x0, t9);
		}
		x5 = id82f446fd66e91d4(l, lid0, t0, x1b, x1i, x2, t3);
		let t10: R<4>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = words4(x0);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = regs4(t13);
		} else {
			t10 = i67f0783701390ef3(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18 = t0 & t17;
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z2;
			let t21 = t18 & t19;
			let t22 = t18 & !t19;
			{
				let t23 = splat((-1i32) as u32);
				t20 = bsl_r(t21, t23, t20);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = bsl_r(t22, t24, t20);
			}
			res = bsl_r(t18, t20, res);
			live = live & !t18;
		}
		let t25 = t0 & live;
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = bsl_r(live, t27, res);
		live = live & !live;
	}
	res
}

/// `ch_bound`.
pub(super) unsafe fn if61539b47c5bb02b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: i64) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 12u32;
	't0: loop {
		if !(x4 < x2) { break; }
		x5 = (x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul(x4.wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned();
		x6 = 0u32;
		't1: loop {
			if !(x6 < x5) { break; }
			x7 = x4.wrapping_add(8u32).wrapping_add(4u32.wrapping_mul(x6));
			if ((x7) >= (x2)) {
				res = 4294967295u32;
				return res;
			}
			let mut t2: bool = (x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul(x7)) as u64) as usize) as *const u32).read_unaligned() == 1u32;
			if t2 {
				let t3 = i3f142ec200f4a070(l, lid0, live, x0, x1, x7.wrapping_add(2u32));
				t2 = t3 == x3;
			}
			if t2 {
				res = x7;
				return res;
			}
			let t4 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		x4 = x4.wrapping_add(8u32.wrapping_add(4u32.wrapping_mul(x5)));
	}
	res = 4294967295u32;
	return res;
}

/// `member_kill`.
pub(super) unsafe fn if63430f1313e714d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: R<2>) -> R<2> {
    let a0: bool = (x1.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x1.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a3: u32 = (x1.wrapping_add(52usize) as *const u32).read_unaligned();
    let a4: u32 = (x1.wrapping_add(56usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if !(a0) {
		let t0 = i155e2e3d3c310fd2(l, lid0, live, a1);
		let t1 = splat(t0);
		let t2 = t1 + x2;
		let t3 = splat64(a1 as usize as u64);
		let t4 = splat(1u32);
		let t5 = iafb2cfadabd7f763(l, lid0, live, t3, t2, t4);
		res = lo(t5);
		return res;
	}
	let t6 = splat64(a2 as usize as u64);
	let t7 = ic2cfa652d24348c0(l, lid0, live, t6, x2);
	let t8 = !t7;
	let t9 = live & !t8;
	let mut t10: R<2> = t8;
	if any(&t9) {
		let t11: R<2>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let t13 = words2(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ifb57c48b9450edad(l, lid0, splat(u32::MAX), a2, t13[j]);
				t14[j] = t16 as u32;
			}
			t11 = regs2(t14);
		} else {
			t11 = i3cb15ad2945a3dbc(l, lid0, t9, t6, x2);
		}
		let t17 = splat(0i32 as u32);
		let t18: R<2> = R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(t11[r]), vreinterpretq_s32_u32(t17[r]))));
		t10 = bsl_r(t9, t18, t10);
	}
	let t19 = live & t10;
	{
		let t20 = splat(4294967295u32);
		res = bsl_r(t19, t20, res);
		live = live & !t19;
	}
	if any(&live) {
		let t21 = splat(a3);
		let t22 = splat(a4);
		let t23 = i2a6c0b66dd61ee36(l, lid0, live, x0, t21, t6, x2, t22);
		x4 = ifa0fd9df13f4070d(l, lid0, live, t23.as_ptr() as *const u8, 0u32);
		let mut t24 = live;
		loop {
			let t25 = splat(4294967295u32);
			let t26 = cne_r(x4, t25);
			t24 = t24 & t26;
			if !any(&t24) { break; }
			x5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x6 = 0u32;
			let mut t27 = t24;
			loop {
				let t28: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x6 < a4 { u32::MAX } else { 0 }), x5[r])));
				t27 = t27 & t28;
				if !any(&t27) { break; }
				let t29 = splat(x6);
				let t30 = id82f446fd66e91d4(l, lid0, t27, (t23.as_ptr() as *const u8).wrapping_add(16u64 as usize), 0u32, x4, t29);
				let t31: R<4>;
				let t32 = bits(&t27);
				if t32.count_ones() <= 2 {
					let t33 = words2(x2);
					let mut t34 = [0u32; 16];
					let mut t35 = t32;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), a2, t33[j], x6);
						let t37: u64 = t36 as u64;
						t34[j] = t37 as u32;
						t34[8 + j] = (t37 >> 32) as u32;
					}
					t31 = regs4(t34);
				} else {
					let t38 = splat(x6);
					t31 = i1c5ec8f209decd30(l, lid0, t27, t6, x2, t38);
				}
				let t39 = eq64(t30, t31);
				x5 = bsl_r(t27, t39, x5);
				let t40 = t27 & live;
				let t41 = x6;
				x6 = x6.wrapping_add(1u32);
			}
			let t42 = t24 & x5;
			{
				res = bsl_r(t42, x4, res);
				live = live & !t42;
			}
			let t43 = t24 & live;
			x4 = ifa0fd9df13f4070d(l, lid0, t43, t23.as_ptr() as *const u8, 0u32);
			t24 = t24 & live;
		}
		if any(&live) {
			let t44 = splat(4294967295u32);
			res = bsl_r(live, t44, res);
			live = live & !live;
		}
	}
	res
}

/// `ow_same`.
pub(super) unsafe fn if66303f59a74f9d1(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<4>, x4: R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2 = clt_r(t1, x4);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = x3 + splat64((x5 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, t0);
		let t5 = id97e25f9351766c3(l, lid0, t0, x0b, x0i, x1, t4);
		let t6 = x3 + splat64((x5 as u64).wrapping_mul(4u64));
		let t7 = lda_u32(t6, t0);
		let t8 = id97e25f9351766c3(l, lid0, t0, x0b, x0i, x2, t7);
		let t9 = ne64(t5, t8);
		let t10 = t0 & t9;
		{
			let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t10, t11, res);
			live = live & !t10;
		}
		let t12 = t0 & live;
		let t13 = x5;
		x5 = x5.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t14, res);
		live = live & !live;
	}
	res
}

/// `ic_bits`.
pub(super) unsafe fn if686c342a652ee2a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>) -> R<4> {
	let [mut x3, mut x4] = [Z2; 2];
	let [mut x5, mut x6] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = shr64(x1, 6u64 as u32);
	x3 = lo(t0);
	let t1 = splat(63u32);
	x4 = lo(x1) & t1;
	let t2 = splat(8u32);
	let t3 = t2 * x3;
	let t4: R<2> = lo(t3);
	let t5 = x0 + cat_w(t4, Z2);
	x5 = lda_u64(t5, live);
	let t6 = t2 * x3;
	let t7 = t6 + t2;
	let t8: R<2> = lo(t7);
	let t9 = x0 + cat_w(t8, Z2);
	x6 = lda_u64(t9, live);
	let t10: R<2> = lo(x4);
	let t11 = shrv64(x5, t10);
	let t12 = shl64(x6, 1u64 as u32);
	let t13 = t1 - x4;
	let t14: R<2> = lo(t13);
	let t15 = shlv64(t12, t14);
	let t16 = t11 | t15;
	res = t16 & x2;
	return res;
}

/// `ukl_sg_shuffle_up`.
pub(super) unsafe fn if6a0d53e184e9146(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = words2(x0);
	let t2 = splat(x1);
	let t3 = words2(t2);
	let mut t4 = [0u32; 8];
	for j in 0..8 { let v: u32 = match (j as usize).checked_sub(t3[j] as usize) { Some(s) if (t0 >> s) & 1 != 0 => t1[s], Some(_) if !true => 0, _ => t1[j] }; t4[j] = v; }
	x2 = regs2(t4);
	let t5 = iota(lid0);
	let t6 = splat(x1);
	let t7 = cge_r(t5, t6);
	let mut t8 = Z2;
	let t9 = live & t7;
	let t10 = live & !t7;
	{
		t8 = bsl_r(t9, x2, t8);
	}
	{
		t8 = bsl_r(t10, x0, t8);
	}
	res = t8;
	return res;
}

/// `cache_slots`.
pub(super) unsafe fn if6cfa2182ee8fe25(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = (x0.wrapping_add(360usize) as *const u64).read_unaligned() as u32;
	let t0: u32;
	if ((x1) == (0u32)) {
		t0 = 0u32;
	} else {
		t0 = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `rel_own_len`.
pub(super) unsafe fn if7097fcf22841b78(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	let t1 = x1 + t0;
	let t2 = Z2;
	let t3 = t1 + t2;
	let t4: R<2> = lo(t3);
	let t5 = x0 + cat_w(t4, Z2);
	res = lda_u32(t5, live);
	return res;
}

/// `docs_of_docs_of_items_n`.
#[inline]
pub(super) unsafe fn if71d5b67cf53d272(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `fr_stride`.
#[inline]
pub(super) unsafe fn if736152a29a6eb13(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(324usize) as *const u32).read_unaligned();
	return res;
}

/// `blk`.
#[inline]
pub(super) unsafe fn if760e5411abc21d8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = idfa1a83c27d7ed48(l, lid0, live, x0, x1);
	res = (t0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	return res;
}

/// `wv_rfits`.
pub(super) unsafe fn if76d06749069cfd4(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 88);
		let t4: R<2>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let t6 = words4(t3);
			let t7 = words2(x1);
			let mut t8 = [0u32; 8];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, t7[j]);
				t8[j] = t10;
			}
			t4 = regs2(t8);
		} else {
			t4 = icbe997ebadc373c4(l, lid0, t0, t3, x1);
		}
		let t11 = splat(x4);
		let t12 = clt_r(t11, t4);
		t0 = t0 & t12;
		if !any(&t0) { break; }
		let t13: R<2>;
		let t14 = bits(&t0);
		if t14.count_ones() <= 2 {
			let t15 = words2(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i810d499c41928af9(l, lid0, splat(u32::MAX), t15[j], x4);
				t16[j] = t18;
			}
			t13 = regs2(t16);
		} else {
			let t19 = splat(x4);
			t13 = ia1359a0fdae0f49b(l, lid0, t0, x1, t19);
		}
		x5 = t13;
		let t20 = ix_on(t0, t1);
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 88);
		let t22: R<2> = lo(x5);
		let t23 = t21 + cat_w(t22, Z2);
		let t24 = lda_u32(t23, t0);
		let t25 = splat(3u32);
		let t26 = ceq_r(t24, t25);
		let t27 = t0 & t26;
		if any(&t27) {
			let t28: R<4>;
			let t29 = bits(&t27);
			if t29.count_ones() <= 2 {
				let t30 = words4(x2);
				let t31 = words2(x3);
				let mut t32 = [0u32; 16];
				let mut t33 = t29;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], x4);
					let t35: u64 = t34 as u64;
					t32[j] = t35 as u32;
					t32[8 + j] = (t35 >> 32) as u32;
				}
				t28 = regs4(t32);
			} else {
				let t36 = splat(x4);
				t28 = i1c5ec8f209decd30(l, lid0, t27, x2, x3, t36);
			}
			let t37 = ix_on(t27, t1);
			let t38 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t37, 88);
			let t39 = splat(4u32);
			let t40 = x5 + t39;
			let t41: R<2> = lo(t40);
			let t42 = t38 + cat_w(t41, Z2);
			let t43 = lda_u32(t42, t27);
			let t44: R<2> = R(core::array::from_fn(|r| vshlq_u32(t43[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
			let t45 = splat(255u32);
			let t46 = t44 & t45;
			let t47: R<4>;
			let t48 = bits(&t27);
			if t48.count_ones() <= 2 {
				let t49 = words4(x2);
				let t50 = words2(x3);
				let t51 = words2(t46);
				let mut t52 = [0u32; 16];
				let mut t53 = t48;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j]);
					let t55: u64 = t54 as u64;
					t52[j] = t55 as u32;
					t52[8 + j] = (t55 >> 32) as u32;
				}
				t47 = regs4(t52);
			} else {
				t47 = i1c5ec8f209decd30(l, lid0, t27, x2, x3, t46);
			}
			let t56 = ne64(t28, t47);
			let t57 = t27 & t56;
			{
				let t58 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t57, t58, res);
				live = live & !t57;
			}
		}
		let t59 = t0 & !t26;
		if any(&t59) {
			let t60 = ix_on(t59, t1);
			let t61 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t60, 88);
			let t62: R<2>;
			let t63 = bits(&t59);
			if t63.count_ones() <= 2 {
				let t64 = words4(t61);
				let t65 = words2(x5);
				let mut t66 = [0u32; 8];
				let mut t67 = t63;
				while t67 != 0 {
					let j = t67.trailing_zeros() as usize;
					t67 &= t67 - 1;
					let t68 = ib45829c242896b34(l, lid0, splat(u32::MAX), ((t64[8 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j]);
					t66[j] = if t68 { u32::MAX } else { 0 };
				}
				t62 = regs2(t66);
			} else {
				t62 = i6fc59f1b4ef46230(l, lid0, t59, t61, x5);
			}
			let t69 = t59 & t62;
			let mut t70: R<2> = t62;
			if any(&t69) {
				let t71: R<4>;
				let t72 = bits(&t69);
				if t72.count_ones() <= 2 {
					let t73 = words4(x2);
					let t74 = words2(x3);
					let mut t75 = [0u32; 16];
					let mut t76 = t72;
					while t76 != 0 {
						let j = t76.trailing_zeros() as usize;
						t76 &= t76 - 1;
						let t77 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t73[8 + j] as u64) << 32 | t73[j] as u64) as usize as *const u8, t74[j], x4);
						let t78: u64 = t77 as u64;
						t75[j] = t78 as u32;
						t75[8 + j] = (t78 >> 32) as u32;
					}
					t71 = regs4(t75);
				} else {
					let t79 = splat(x4);
					t71 = i1c5ec8f209decd30(l, lid0, t69, x2, x3, t79);
				}
				let t80 = i67ca29bc64987dfa(l, lid0, t69, x0b, x0i, x5);
				let t81 = ne64(t71, t80);
				t70 = bsl_r(t69, t81, t70);
			}
			let t82 = t59 & t70;
			{
				let t83 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t82, t83, res);
				live = live & !t82;
			}
		}
		let t84 = t0 & live;
		let t85 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t86 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t86, res);
		live = live & !live;
	}
	res
}

/// `delta_set_grid`.
pub(super) unsafe fn if86a1b14a932516f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32) {
	let mut live = splat(u32::MAX);
	(x0.wrapping_add((0u32.wrapping_add((x1 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x2);
	let t0: u32;
	if (((x1.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
		t0 = x2;
	} else {
		t0 = x2.wrapping_add(8u32).wrapping_sub(1u32).checked_div(8u32).unwrap_or(0);
	}
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t0);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())).wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `tot_b`.
#[inline]
pub(super) unsafe fn if8cd1d344a5c367a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(2u32.wrapping_mul(x1).wrapping_add(x2).wrapping_mul(128u32));
	return res;
}

/// `i128_min`.
#[inline]
pub(super) unsafe fn if8cf5903955962d1(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 16]; 8] {
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	let t0 = id9ca17cde85251c6(l, lid0, live, x1b, x1i, x0b, x0i);
	let t1 = i9a4372d8cb3d8956(l, lid0, live, t0, x1b, x1i, x0b, x0i);
	for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `consolidate_encsum_inner`.
pub(super) unsafe fn if8fb596d33ba0869(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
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
		let t11 = i2d77f76d95ae4c9c(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i7ecc7e43b0d5e686(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ieca51bb6970e45be(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		i72f06e80b7204309(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `delta_runs_cap`.
pub(super) unsafe fn if90636a8eaa64427(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(344usize) as *const u32).read_unaligned();
	x3 = 0u64;
	x4 = x1;
	loop {
		if !(x3 < x4) { break; }
		x5 = x3.wrapping_add(x4.wrapping_sub(x3).wrapping_add(1u64).checked_div(2u64).unwrap_or(0));
		let t0 = if4bac6e5356afdfa(l, lid0, live, x0, x2, x5);
		if (((320u64).wrapping_add((t0).wrapping_sub(320u64))) <= (x1)) {
			x3 = x5;
		} else {
			x4 = x5.wrapping_sub(1u64);
		}
	}
	res = x3 as u32;
	return res;
}

/// `rr_view`.
pub(super) unsafe fn if90ce4306912dfb4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: *const u8) {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = (x0.wrapping_add(36usize) as *const u8).read_unaligned() as u32;
	x4 = (x0.wrapping_add(37usize) as *const u8).read_unaligned() as u32;
	x5 = (x0.wrapping_add(38usize) as *const u8).read_unaligned() as u32;
	x6 = ((x3 | x4.wrapping_shl(4u32 as u32)) | x5.wrapping_shl(8u32 as u32)) | ((x0.wrapping_add(10usize) as *const u8).read_unaligned() as u32).wrapping_shl(12u32 as u32);
	x7 = 0u32;
	loop {
		if !(x7 < 4u32) { break; }
		x6 = x6 | ((x0.wrapping_add((32u32.wrapping_add(x7) as u64) as usize) as *const u8).read_unaligned() as u32).wrapping_shl(16u32.wrapping_add(4u32.wrapping_mul(x7)) as u32);
		let t0 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x8 = i020a41f1fc91f3cf(l, lid0, live, x0, 84u64);
	x9 = 0u32;
	loop {
		if !(x9 < 34u32) { break; }
		(x2.wrapping_add((x9 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
		let t1 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t2 = i020a41f1fc91f3cf(l, lid0, live, x0, 24u64);
	(x2.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t2);
	(x2.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(16u32);
	(x2.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x6);
	let t3 = i020a41f1fc91f3cf(l, lid0, live, x0, 44u64);
	(x2.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t3);
	(x2.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x2.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32.wrapping_add(x3));
	(x2.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32.wrapping_add(x3).wrapping_add(x4));
	(x2.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32.wrapping_add(x3).wrapping_add(x4).wrapping_add(x5));
	let t4 = i020a41f1fc91f3cf(l, lid0, live, x0, 40u64);
	(x2.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t4);
	x10 = 0u32;
	loop {
		if !(x10 < 8u32) { break; }
		let t5 = i020a41f1fc91f3cf(l, lid0, live, x0, 48u32.wrapping_add(4u32.wrapping_mul(x10)) as u64);
		(x2.wrapping_add((11u32.wrapping_add(x10) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t5);
		let t6 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	(x2.wrapping_add(19u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(255u32);
	(x2.wrapping_add(20u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(14641u32);
	let t7 = i020a41f1fc91f3cf(l, lid0, live, x0, 16u64);
	(x2.wrapping_add(23u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t7);
	let t8 = i020a41f1fc91f3cf(l, lid0, live, x0, 80u64);
	(x2.wrapping_add(24u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t8);
	let t9 = i020a41f1fc91f3cf(l, lid0, live, x0, 12u64);
	(x2.wrapping_add(25u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t9.wrapping_add(1u32));
	let t10: u32;
	if ((x1) > (((x8) as u64))) {
		t10 = x8.wrapping_add(7u32).checked_div(8u32).unwrap_or(0).wrapping_mul(8u32);
	} else {
		t10 = 0u32;
	}
	(x2.wrapping_add(30u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t10);
}

/// `wv_given`.
pub(super) unsafe fn if9100aa969150349(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<2>) -> R<2> {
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
					let t127 = i4b8eb34cae9926bb(l, lid0, t120, t123, t125, x3, x4, x5, t126);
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
					let t142 = i4b8eb34cae9926bb(l, lid0, t120, t129, t131, x3, x4, x5, t141);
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
						let t159 = i4b8eb34cae9926bb(l, lid0, t152, t155, t157, x3, x4, x5, t158);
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

/// `wv_hole`.
pub(super) unsafe fn if95e4e6dd2e959f3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = if736152a29a6eb13(l, lid0, live, x0);
	x3 = i42df9b8a8d868343(l, lid0, live, x0, x1, 0u32);
	x4 = 0u32;
	loop {
		if !(x4 < x2) { break; }
		let t0: u32;
		if ((x4) == (0u32)) {
			t0 = 4294967295u32;
		} else {
			t0 = 0u32;
		}
		(x0.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *mut u32).write_unaligned(t0);
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
}

/// `probe_next`.
pub(super) unsafe fn ifa0fd9df13f4070d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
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
			let t41 = t3 & !t40;
			let mut t42: R<2> = t40;
			if any(&t41) {
				let t43: R<2> = R(core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(200))));
				let t44: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(200))));
				let t45 = cat_w(lo(t43), lo(t44));
				let t46 = splat64(x0b as usize as u64) + t45;
				let t47 = cat_w(lo(t46), hi(t46));
				let t48 = i59f38709b2d91b80(l, lid0, t41, t47, x0b.wrapping_add(16u64 as usize), x0i, x2);
				t42 = bsl_r(t41, t48, t42);
			}
			let t49 = t3 & t42;
			if any(&t49) {
				t14 = t14 | t49;
			}
			let t50: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t14[r])));
			if any(&t50) {
				let t51 = ix_on(t50, t4);
				let t52 = ld_u64(x0b as *const u8, t51, 200);
				let t53 = ix_on(t50, t4);
				let t54 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t53, 200);
				let t55 = ix_on(t50, t4);
				let t56 = ld_u32(x0b.wrapping_add(144u64 as usize) as *const u8, t55, 200);
				let t57 = i4ffa883fc754e496(l, lid0, t50, t52, t54, t56, x0b.wrapping_add(16u64 as usize), x0i, x2);
				let t58 = t50 & t57;
				if any(&t58) {
					let t59 = ix_on(t58, t4);
					let t60 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t59, 200);
					i9495b31cd8f4dbb3(l, lid0, t58, t60, 1u32);
					res = bsl_r(t58, x2, res);
					live = live & !t58;
				}
				let t61: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t50[r], live[r]), t14[r])));
				if any(&t61) {
					let t62 = ix_on(t61, t4);
					let t63 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t62, 200);
					ia8fa35be53df36ef(l, lid0, t61, t63, 1u32);
				}
			}
			t3 = t3 & live;
		}
		let t64: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
		if any(&t64) {
			let mut t65 = t64;
			loop {
				let t66 = iota(x0i);
				let t67 = ix_on(t65, t66);
				let t68 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t67, 200);
				let t69 = ix_on(t65, t66);
				let t70 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t69, 200);
				let t71 = clt_r(t68, t70);
				t65 = t65 & t71;
				if !any(&t65) { break; }
				let mut t72 = Z2;
				let t73 = ix_on(t65, t66);
				let t74 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t73, 200);
				let t75 = splat(1u32);
				let t76 = ceq_r(t74, t75);
				let mut t77 = Z2;
				let t78 = t65 & t76;
				let t79 = t65 & !t76;
				if any(&t78) {
					let t80 = ix_on(t78, t66);
					let t81 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t80, 200);
					let t82 = ix_on(t78, t66);
					let t83 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t82, 200);
					let t84 = ix_on(t78, t66);
					let t85 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t84, 200);
					let t86: R<2>;
					let t87 = bits(&t78);
					if t87.count_ones() <= 2 {
						let t88 = words4(t81);
						let t89 = words2(t83);
						let t90 = words2(t85);
						let mut t91 = [0u32; 8];
						let mut t92 = t87;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = i78caf5aac05a73b4(l, lid0, splat(u32::MAX), ((t88[8 + j] as u64) << 32 | t88[j] as u64) as usize as *const u8, 0u32, t89[j], t90[j]);
							t91[j] = t93;
						}
						t86 = regs2(t91);
					} else {
						t86 = i45359ba2581b44fa(l, lid0, t78, t81, 0u32, t83, t85);
					}
					t77 = bsl_r(t78, t86, t77);
				}
				if any(&t79) {
					let t94 = ix_on(t79, t66);
					let t95 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t94, 200);
					let t96 = splat(4u32);
					let t97 = ceq_r(t95, t96);
					let mut t98 = Z2;
					let t99 = t79 & t97;
					let t100 = t79 & !t97;
					if any(&t99) {
						let t101 = ix_on(t99, t66);
						let t102 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t101, 200);
						let t103: R<2>;
						let t104 = bits(&t99);
						if t104.count_ones() <= 2 {
							let t105 = words2(t102);
							let mut t106 = [0u32; 8];
							let mut t107 = t104;
							while t107 != 0 {
								let j = t107.trailing_zeros() as usize;
								t107 &= t107 - 1;
								let t108 = i7edaf2175777dc02(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t105[j]);
								t106[j] = t108;
							}
							t103 = regs2(t106);
						} else {
							let t109: R<2> = R(core::array::from_fn(|r| vmulq_u32(t66[r], vdupq_n_u32(200))));
							let t110: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t66[r], vdupq_n_u32(200))));
							let t111 = cat_w(lo(t109), lo(t110));
							let t112 = splat64(x0b as usize as u64) + t111;
							let t113 = cat_w(lo(t112), hi(t112));
							t103 = if3e458982472362b(l, lid0, t99, t113, t102);
						}
						t98 = bsl_r(t99, t103, t98);
					}
					if any(&t100) {
						let t114 = ix_on(t100, t66);
						let t115 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t114, 200);
						let t116 = splat(5u32);
						let t117 = ceq_r(t115, t116);
						let mut t118 = Z2;
						let t119 = t100 & t117;
						let t120 = t100 & !t117;
						if any(&t119) {
							let t121 = ix_on(t119, t66);
							let t122 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t121, 200);
							let t123 = ix_on(t119, t66);
							let t124 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(32u64 as usize) as *const u8, t123, 200);
							let t125 = ix_on(t119, t66);
							let t126 = ld_u32(x0b.wrapping_add(172u64 as usize) as *const u8, t125, 200);
							let t127: R<2> = lo(t126);
							let t128 = t124 + cat_w(t127, Z2);
							let t129 = ix_on(t119, t66);
							let t130 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t129, 200);
							let t131: R<4>;
							let t132 = bits(&t119);
							if t132.count_ones() <= 2 {
								let t133 = words4(t128);
								let t134 = words2(t130);
								let mut t135 = [0u32; 16];
								let mut t136 = t132;
								while t136 != 0 {
									let j = t136.trailing_zeros() as usize;
									t136 &= t136 - 1;
									let t137 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t133[8 + j] as u64) << 32 | t133[j] as u64) as u64 as usize as *const u8, t134[j]);
									let t138: u64 = t137 as u64;
									t135[j] = t138 as u32;
									t135[8 + j] = (t138 >> 32) as u32;
								}
								t131 = regs4(t135);
							} else {
								t131 = i9429ea1a8ac414d9(l, lid0, t119, t128, t130);
							}
							let t139: R<2> = lo(t131);
							let t140 = t122 + t139;
							t118 = bsl_r(t119, t140, t118);
						}
						if any(&t120) {
							let t141 = ix_on(t120, t66);
							let t142 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t141, 200);
							t118 = bsl_r(t120, t142, t118);
						}
						t98 = bsl_r(t100, t118, t98);
					}
					t77 = bsl_r(t79, t98, t77);
				}
				x3 = t77;
				let t143 = ix_on(t65, t66);
				let t144 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t143, 200);
				let t145 = t144;
				let t146 = t144 + t75;
				let t147 = words2(t66);
				stj_u32(t65, t146, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t147[j] as usize * 200));
				let t148 = ix_on(t65, t66);
				let t149 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t148, 200);
				let t150 = clt_r(x3, t149);
				let t151 = ix_on(t65, t66);
				let t152 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(48u64 as usize) as *const u8, t151, 200);
				let t153 = cge_r(x3, t152);
				let t154 = t150 | t153;
				let t155 = t65 & t154;
				if any(&t155) {
					t72 = t72 | t155;
				}
				let t156: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t65[r], live[r]), t72[r])));
				if any(&t156) {
					let t157 = ix_on(t156, t66);
					let t158 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t157, 200);
					let t159 = Z2;
					let t160 = ceq_r(t158, t159);
					let t161 = t156 & t160;
					let mut t162: R<2> = t160;
					if any(&t161) {
						let t163 = ix_on(t161, t66);
						let t164 = ld_u32(x0b.wrapping_add(168u64 as usize) as *const u8, t163, 200);
						let t165: R<2> = R(core::array::from_fn(|r| vmulq_u32(t66[r], vdupq_n_u32(200))));
						let t166: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t66[r], vdupq_n_u32(200))));
						let t167 = cat_w(lo(t165), lo(t166));
						let t168 = splat64(x0b as usize as u64) + t167;
						let t169 = cat_w(lo(t168), hi(t168));
						let t170 = if5e561875f91cac8(l, lid0, t161, t169, x0b.wrapping_add(16u64 as usize), x0i, x3, t164);
						let t171 = splat(0i32 as u32);
						let t172 = cne_r(t170, t171);
						t162 = bsl_r(t161, t172, t162);
					}
					let t173 = t156 & t162;
					if any(&t173) {
						let t174 = ix_on(t173, t66);
						let t175 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t174, 200);
						let t176 = words2(t66);
						stj_u32(t173, t175, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t176[j] as usize * 200));
						t72 = t72 | t173;
					}
					let t177: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t156[r], live[r]), t72[r])));
					if any(&t177) {
						let t178 = ix_on(t177, t66);
						let t179 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t178, 200);
						let t180: R<2> = R(core::array::from_fn(|r| vmulq_u32(t66[r], vdupq_n_u32(200))));
						let t181: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t66[r], vdupq_n_u32(200))));
						let t182 = cat_w(lo(t180), lo(t181));
						let t183 = splat64(x0b as usize as u64) + t182;
						let t184 = cat_w(lo(t183), hi(t183));
						let t185 = if5e561875f91cac8(l, lid0, t177, t184, x0b.wrapping_add(16u64 as usize), x0i, x3, t179);
						let t186 = splat(0i32 as u32);
						let t187 = cne_r(t185, t186);
						let t188 = t177 & !t187;
						let mut t189: R<2> = t187;
						if any(&t188) {
							let t190: R<2> = R(core::array::from_fn(|r| vmulq_u32(t66[r], vdupq_n_u32(200))));
							let t191: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t66[r], vdupq_n_u32(200))));
							let t192 = cat_w(lo(t190), lo(t191));
							let t193 = splat64(x0b as usize as u64) + t192;
							let t194 = cat_w(lo(t193), hi(t193));
							let t195 = i59f38709b2d91b80(l, lid0, t188, t194, x0b.wrapping_add(16u64 as usize), x0i, x3);
							t189 = bsl_r(t188, t195, t189);
						}
						let t196 = t177 & t189;
						if any(&t196) {
							let t197 = ix_on(t196, t66);
							let t198 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t197, 200);
							i9495b31cd8f4dbb3(l, lid0, t196, t198, 1u32);
							t72 = t72 | t196;
						}
						let t199: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t177[r], live[r]), t72[r])));
						if any(&t199) {
							let t200 = ix_on(t199, t66);
							let t201 = ld_u64(x0b as *const u8, t200, 200);
							let t202 = ix_on(t199, t66);
							let t203 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t202, 200);
							let t204 = ix_on(t199, t66);
							let t205 = ld_u32(x0b.wrapping_add(144u64 as usize) as *const u8, t204, 200);
							let t206 = i4ffa883fc754e496(l, lid0, t199, t201, t203, t205, x0b.wrapping_add(16u64 as usize), x0i, x3);
							let t207 = t199 & t206;
							if any(&t207) {
								let t208 = ix_on(t207, t66);
								let t209 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t208, 200);
								i9495b31cd8f4dbb3(l, lid0, t207, t209, 1u32);
								res = bsl_r(t207, x3, res);
								live = live & !t207;
							}
							let t210: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t199[r], live[r]), t72[r])));
							if any(&t210) {
								let t211 = ix_on(t210, t66);
								let t212 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t211, 200);
								ia8fa35be53df36ef(l, lid0, t210, t212, 1u32);
							}
						}
					}
				}
				t65 = t65 & live;
			}
			let t213: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t64[r], live[r]), t2[r])));
			if any(&t213) {
				let t214 = iota(x0i);
				let t215 = ix_on(t213, t214);
				let t216 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t215, 200);
				let t217 = splat(4294967295u32);
				let t218 = ceq_r(t216, t217);
				let t219 = t213 & t218;
				{
					res = bsl_r(t219, t217, res);
					live = live & !t219;
				}
				let t220: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t213[r], live[r]), t2[r])));
				if any(&t220) {
					let t221 = ix_on(t220, t214);
					let t222 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t221, 200);
					i12a48d207e5ba241(l, lid0, t220, x0b, x0i, t222);
				}
			}
		}
		let t223 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `state_owner`.
pub(super) unsafe fn ifa46a9c4b99a643c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let [mut x3, mut x4_44, mut x4_48, mut x4_52] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat(x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = splat64(x0 as usize as u64);
		let t4 = ief9a5e5d927dcf60(l, lid0, t0, t3, x3);
		let t5 = iota(0u32);
		let t6 = ix_on(t0, t5);
		x4_44 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(44) as *const u8, t6, 80);
		let t7 = ix_on(t0, t5);
		x4_48 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(48) as *const u8, t7, 80);
		let t8 = ix_on(t0, t5);
		x4_52 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(52) as *const u8, t8, 80);
		let t9 = splat(x2);
		let t10 = cge_r(t9, x4_44);
		let t11 = t0 & t10;
		{
			let t12 = splat(x2);
			let t13 = clt_r(t12, x4_48);
			let mut t14 = Z2;
			let t15 = t11 & t13;
			let t16 = t11 & !t13;
			{
				t14 = bsl_r(t15, x3, t14);
			}
			{
				t14 = bsl_r(t16, t1, t14);
			}
			res = bsl_r(t11, t14, res);
			live = live & !t11;
		}
		let t17 = t0 & live;
		if any(&t17) {
			x3 = x4_52;
		}
		let t18 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t19 = splat(4294967295u32);
		res = bsl_r(live, t19, res);
		live = live & !live;
	}
	res
}

/// `sk_label_add`.
pub(super) unsafe fn ifa49ba47416eaa35(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i64, x2: u64) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i19fcaa672e9c3893(l, lid0, live, x1);
	if !(t0) {
		res = 0i32 != 0;
		return res;
	}
	let mut t1: bool = (x0.wrapping_add(56usize) as *const u64).read_unaligned() >= 1024u64;
	if t1 {
		let t2 = if1e07663626b592f(l, lid0, live, x0, x1);
		t1 = (x0.wrapping_add(18768usize).wrapping_add((t2 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() == (-1i64);
	}
	if t1 {
		res = 0i32 != 0;
		return res;
	}
	icb9bd5c53a915464(l, lid0, live, x0);
	x3 = if1e07663626b592f(l, lid0, live, x0, x1);
	if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((0u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (-1i64)) {
		(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x1);
		(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(0i64);
		let t3 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
		(x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64));
	} else {
		if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (0i64)) {
			let t4 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
			(x0.wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add(72usize) as *const u64).read_unaligned().wrapping_sub(1u64));
		}
	}
	x4 = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned((x0.wrapping_add(64usize) as *const u64).read_unaligned().wrapping_add(2u64.wrapping_mul(x4).wrapping_mul(x2).wrapping_add(x2.wrapping_mul(x2))));
	(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned((x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_add(x2 as i64));
	res = 1i32 != 0;
	return res;
}

/// `clif_f16_end`.
pub(super) unsafe fn ifa6978d87cfeec8a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i5c3fec8d65256663(l, lid0, live, x0, &mut (*x1), x2);
	let t0 = icd3c7d28c75e8845(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = i5e81ecd502428075(l, lid0, live, t0, x3);
	let t2 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = if09668606600aa7b(l, lid0, live, t1, *((*x1)[t2 / 8].as_mut_ptr().add((t2 % 8 / 4) * 2) as *mut R<2>));
	return res;
}

/// `clif_f16_view`.
#[inline]
pub(super) unsafe fn ifae9b95e5cbf8944(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = (x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = *((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 2) as *mut R<2>);
	return res;
}

/// `clif_f16_first_child`.
pub(super) unsafe fn ifaea727c6e91740c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ia061ef9dd1b68524(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = splat(1u32);
	let t2 = cgt_r(t0, t1);
	let mut t3 = Z2;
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

/// `st_view`.
#[inline]
pub(super) unsafe fn ifb066e14d7cc12e7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 255u32;
	return res;
}

/// `entry_col`.
pub(super) unsafe fn ifb0d6a70d95b3f3a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = splat(2u32);
	let t2 = t1 * x1;
	let t3: R<2> = lo(t2);
	let t4 = t0 + cat_w(t3, Z2);
	res = lda_u16(t4, live);
	return res;
}

/// `state_live`.
pub(super) unsafe fn ifb4fe82a4a368ba3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = i38679ee84258c964(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = ief9a5e5d927dcf60(l, lid0, t2, x0, x3);
		let t5 = i46e8369a64d201c9(l, lid0, t2, x0, x1, x3, t4.as_ptr() as *const u8, 0u32, x2);
		t3 = bsl_r(t2, t5, t3);
	}
	res = t3;
	return res;
}

/// `uglycl_gate_run_items_inner`.
pub(super) unsafe fn ifb5469049bfd0151(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i8c42ab8d187c551f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i8c42ab8d187c551f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `runs_net`.
#[inline]
pub(super) unsafe fn ifb57c48b9450edad(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	let t0 = i82bd232b6bfb46f6(l, lid0, live, x0, x1);
	res = i324276ec227befc0(l, lid0, live, x0, t0);
	return res;
}

/// `clif_rel_get`.
pub(super) unsafe fn ifb775c7899067a58(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u64) -> R<4> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u8 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u8 = 0;
	let mut x19: u8 = 0;
	let mut x20: u8 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u64 = 0;
	let mut x26: u32 = 0;
	let mut x27: u8 = 0;
	let mut x28: u8 = 0;
	let mut x29: u8 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x9, mut x37, mut x38, mut x42, mut x43] = [Z4; 5];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x5 = 0u32;
	x6 = 0u32;
	x7 = 0u32;
	x8 = 0u32;
	x9 = splat64(0u64);
	x10 = 0u32;
	x11 = 0u32;
	x12 = 0u32;
	x13 = 0u64;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4 as u32;
	x14 = (x0.wrapping_add((x5.wrapping_add(144u32) as u64) as usize) as *const u64).read_unaligned();
	x15 = (x14 != 0u64) as u8;
	if ((((x15) as i32)) != (0i32)) {
		x16 = x5;
		x10 = x16;
		't0: loop {
			if !(1i32 != 0) { break; }
			't1: {
				x17 = (x0.wrapping_add((x10.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
				x13 = (x0.wrapping_add((x10.wrapping_add(144u32) as u64) as usize) as *const u64).read_unaligned();
				x18 = (x6 < x17) as u8;
				x19 = (x13 != 0u64) as u8;
				x20 = ((x18 as i32) & (x19 as i32)) as u8;
				if ((((x20) as i32)) != (0i32)) {
					x21 = (x0.wrapping_add((x10.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
					x22 = x21 & 64u32;
					let t2: u32;
					if ((x22) != (0u32)) {
						t2 = x8;
					} else {
						t2 = x10;
					}
					x23 = t2;
					x24 = x23.wrapping_add(x13 as u32);
					x25 = (x0.wrapping_add((x10.wrapping_add(152u32) as u64) as usize) as *const u64).read_unaligned();
					x26 = (x0.wrapping_add((x10.wrapping_add(160u32) as u64) as usize) as *const u32).read_unaligned();
					x27 = (x25 != 0u64) as u8;
					x28 = (x6 < x26) as u8;
					x29 = ((x27 as i32) & (x28 as i32)) as u8;
					x30 = x10.wrapping_add(x25 as u32);
					let t3: u32;
					if ((((x29) as i32)) != (0i32)) {
						t3 = x30;
					} else {
						t3 = x24;
					}
					x31 = t3;
					x32 = x31;
					x10 = x32;
					break 't1;
				} else {
					x33 = x10;
					x34 = x17;
					x11 = x33;
					x12 = x34;
					break 't0;
				}
			}
		}
		x35 = x6.wrapping_sub(x12);
		x36 = x11.wrapping_add(40u32);
		x37 = i6480e056465cad7e(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		x39 = (x0.wrapping_add((x5.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
		x40 = x6.wrapping_sub(x39);
		x41 = x5.wrapping_add(40u32);
		x42 = i6480e056465cad7e(l, lid0, live, x0, x41, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

/// `wv_match_bound`.
pub(super) unsafe fn ifb8a3b91482cdae0(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32) -> R<2> {
	let [mut x7, mut x8, mut x9, mut x10] = [Z2; 4];
	let mut x6 = Z4;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x6 = i1d307324dcf4171d(l, lid0, x0, x1, x2, x3, x4, x5);
	x7 = lo(x6);
	let t0 = shr64(x6, 32u64 as u32);
	x8 = lo(t0);
	x9 = Z2;
	let t1 = splat(1u32);
	let t2 = ceq_r(x8, t1);
	{
		res = bsl_r(t2, t1, res);
		live = live & !t2;
	}
	if any(&live) {
		let t3 = splat(3u32);
		let t4 = ceq_r(x8, t3);
		let t5 = live & t4;
		if any(&t5) {
			let t6: R<2>;
			let t7 = bits(&t5);
			if t7.count_ones() <= 2 {
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i920e942b95977ca7(l, lid0, splat(u32::MAX), x1);
					t8[j] = t10;
				}
				t6 = regs2(t8);
			} else {
				let t11 = i920e942b95977ca7(l, lid0, t5, x1);
				t6 = splat(t11);
			}
			res = bsl_r(t5, t6, res);
			live = live & !t5;
		}
		if any(&live) {
			let t12 = splat(2u32);
			let t13 = ceq_r(x8, t12);
			let t14 = live & t13;
			{
				let t15: R<2>;
				let t16 = bits(&t14);
				if t16.count_ones() <= 2 {
					let t17 = words2(x7);
					let mut t18 = [0u32; 8];
					let mut t19 = t16;
					while t19 != 0 {
						let j = t19.trailing_zeros() as usize;
						t19 &= t19 - 1;
						let t20 = i9eb8b08daae6946a(l, lid0, splat(u32::MAX), x1, t17[j]);
						t18[j] = vgetq_lane_u32::<0>(t20[0]);
					}
					t15 = regs2(t18);
				} else {
					let t21 = splat64(x1 as usize as u64);
					t15 = i72547d548afc46df(l, lid0, t14, t21, x7);
				}
				x10 = t15;
				let mut t22 = t14;
				loop {
					let t23 = splat(4294967295u32);
					let t24 = cne_r(x10, t23);
					t22 = t22 & t24;
					if !any(&t22) { break; }
					let t25 = x9;
					x9 = x9 - t22;
					let t26 = t22 & live;
					let t27: R<2>;
					let t28 = bits(&t26);
					if t28.count_ones() <= 2 {
						let t29 = words2(x7);
						let t30 = words2(x10);
						let mut t31 = [0u32; 8];
						let mut t32 = t28;
						while t32 != 0 {
							let j = t32.trailing_zeros() as usize;
							t32 &= t32 - 1;
							let t33 = i7bd3ed22fae52435(l, lid0, splat(u32::MAX), x1, t29[j], t30[j]);
							t31[j] = vgetq_lane_u32::<0>(t33[0]);
						}
						t27 = regs2(t31);
					} else {
						let t34 = splat64(x1 as usize as u64);
						t27 = ib76dbaa90689c1a3(l, lid0, t26, t34, x7, x10);
					}
					x10 = t27;
				}
			}
			res = bsl_r(live, x9, res);
			live = live & !live;
		}
	}
	res
}

/// `semi_change_semi_items_n`.
#[inline]
pub(super) unsafe fn ifbc28ab93f782049(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `gone_one`.
pub(super) unsafe fn ifbf7c7d56ed73c2c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: *const u8, x7: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<2>;
	if ((x5) != (0u32)) {
		t0 = i0566ee45851f1e2e(l, lid0, live, arg0, x1, x2, x3, x4, x5.wrapping_sub(1u32), x6, x7);
	} else {
		t0 = i76ba62ef6f89f1f9(l, lid0, live, arg0, x1, x2, x3, x4, x6, x7);
	}
	res = t0;
	return res;
}

/// `sk_page_remove`.
pub(super) unsafe fn ifbf9035fa4b2c381(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, mut x2: u64) {
	let t0 = splat64(x2);
	let mut x2_w: R<4> = t0;
	let mut x3 = Z2;
	let mut x4 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	x3 = i68763132ef77cfc5(l, lid0, live, x0, x1);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x3, t1);
	let t3 = live & t2;
	{
		live = live & !t3;
	}
	if any(&live) {
		let t4 = ix_on(live, x3);
		let t5 = x0.wrapping_add(2384usize) as *const u32;
		let mut t6 = Z2;
		let t7 = words2(t4);
		t6 = ldj_u32(|j| t5.add(t7[j] as usize) as *const u8);
		x4 = cat_w(lo(t6), Z2);
		let t8 = lt64(x2_w, x4);
		let mut t9 = Z4;
		let t10 = live & t8;
		let t11 = live & !t8;
		{
			t9 = bsl_w(t10, x2_w, t9);
		}
		{
			t9 = bsl_w(t11, x4, t9);
		}
		x2_w = t9;
		let t12 = eq64(x2_w, splat64(0u64));
		let t13 = live & t12;
		{
			live = live & !t13;
		}
		if any(&live) {
			let t14 = splat64(2u64) * x4;
			let t15 = t14 * x2_w;
			let t16 = x2_w * x2_w;
			let t17 = t15 - t16;
			let t18 = splat64((x0.wrapping_add(40usize) as *const u64).read_unaligned()) - t17;
			let t19 = words4(t18);
			let t20 = bits(&live);
			if t20 != 0 { let j = 31 - t20.leading_zeros() as usize; (x0.wrapping_add(40usize) as *mut u64).write_unaligned((t19[8 + j] as u64) << 32 | t19[j] as u64); }
			let t21 = ix_on(live, x3);
			let t22 = x0.wrapping_add(2384usize) as *const u32;
			let mut t23 = Z2;
			let t24 = words2(t21);
			t23 = ldj_u32(|j| t22.add(t24[j] as usize) as *const u8);
			let t25: R<2> = lo(x2_w);
			let t26 = t23 - t25;
			let t27 = words2(x3);
			stj_u32(live, t26, |j| (x0.wrapping_add(2384usize) as *mut u32).add(t27[j] as usize) as *mut u8);
			let t28 = ix_on(live, x3);
			let t29 = x0.wrapping_add(2384usize) as *const u32;
			let mut t30 = Z2;
			let t31 = words2(t28);
			t30 = ldj_u32(|j| t29.add(t31[j] as usize) as *const u8);
			let t32 = Z2;
			let t33 = ceq_r(t30, t32);
			let t34 = live & t33;
			{
				let t35 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
				if any(&t34) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_sub(1u64)); }
			}
		}
	}
}

/// `probe_cmp`.
pub(super) unsafe fn ifc126db09d5a6d0f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x3);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = regs2(t6);
		} else {
			let t9 = splat(x4);
			t3 = icf0024cbfeca44f8(l, lid0, t0, x0, t9);
		}
		x5 = i28cd41d04e698da9(l, lid0, t0, x1b, x1i, x2, t3);
		let t10: R<4>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = words4(x0);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = regs4(t13);
		} else {
			t10 = i67f0783701390ef3(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18 = t0 & t17;
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z2;
			let t21 = t18 & t19;
			let t22 = t18 & !t19;
			{
				let t23 = splat((-1i32) as u32);
				t20 = bsl_r(t21, t23, t20);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = bsl_r(t22, t24, t20);
			}
			res = bsl_r(t18, t20, res);
			live = live & !t18;
		}
		let t25 = t0 & live;
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = bsl_r(live, t27, res);
		live = live & !live;
	}
	res
}

/// `wv_px_chain`.
pub(super) unsafe fn ifc2dc792248371e5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(520usize) as *const u32).read_unaligned();
	let t0: u32;
	if ((x1) < (x2)) {
		t0 = id0261111f972eda2(l, lid0, live, x0, 520u32, x1);
	} else {
		t0 = id0261111f972eda2(l, lid0, live, x0, 528u32, x1.wrapping_sub(x2));
	}
	res = t0;
	return res;
}

/// `state_owner`.
pub(super) unsafe fn ifc56bd0ba8570b03(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4_44: u32 = 0;
	let mut x4_48: u32 = 0;
	let mut x4_52: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = x1;
	't0: loop {
		if !(x3 != 4294967295u32) { break; }
		let t1 = i73e42819266dde6d(l, lid0, live, x0, x3);
		x4_44 = (t1.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
		x4_48 = (t1.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
		x4_52 = (t1.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
		if ((x2) >= (x4_44)) {
			let t2: u32;
			if ((x2) < (x4_48)) {
				t2 = x3;
			} else {
				t2 = 4294967295u32;
			}
			res = t2;
			return res;
		}
		x3 = x4_52;
	}
	res = 4294967295u32;
	return res;
}

/// `wave_gate_lowest_items_inner`.
pub(super) unsafe fn ifc6c0e9afde5720b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iae8bbbbdcee838e6(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iae8bbbbdcee838e6(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `atoms_of`.
pub(super) unsafe fn ifcad5b58eb78c146(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> [u8; 16] {
	let mut x1_0: *const u8 = core::ptr::null();
	let mut x1_8: u32 = 0;
	let mut x1_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x1_0 = 0usize as *const u8;
	x1_8 = 0u32;
	x1_12 = 0u32;
	x1_0 = x0;
	x1_8 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `rec_b`.
#[inline]
pub(super) unsafe fn ifd164391b4825da7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(92usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(2u32.wrapping_mul(x1).wrapping_add(x2).wrapping_mul(a1).wrapping_add(x3).wrapping_mul(64u32));
	return res;
}

/// `state_live`.
pub(super) unsafe fn ifd16ebe0544f57d1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = i38679ee84258c964(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = ief9a5e5d927dcf60(l, lid0, t2, x0, x3);
		let t5 = i8f21f7a4087aa8cf(l, lid0, t2, x0, x1, x3, t4.as_ptr() as *const u8, 0u32, x2);
		t3 = bsl_r(t2, t5, t3);
	}
	res = t3;
	return res;
}

/// `wv_bound`.
pub(super) unsafe fn ifd4348313673715c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<2>, x10: u32) -> R<2> {
	let mut x13: u32 = 0;
	let [mut x11, mut x12] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	x11 = i57573a10148c7564(l, lid0, live, t0, x9);
	let t1 = i9bf1d2051ef4eca5(l, lid0, live, x11);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = splat64(0u64);
		let t4 = Z2;
		let t5 = ib309266a27eb0a1e(l, lid0, t2, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t3, t4);
		res = bsl_r(t2, t5, res);
		live = live & !t2;
	}
	if any(&live) {
		let t6: R<2>;
		let t7 = bits(&live);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 0u32);
				t8[j] = t10;
			}
			t6 = regs2(t8);
		} else {
			let t11 = splat64(x7 as usize as u64);
			let t12 = iota(x8);
			let t13 = Z2;
			t6 = i3440cf059c1b5924(l, lid0, live, t11, t12, t13);
		}
		let t14 = ix_on(live, t6);
		let t15 = ld_u32(x7 as *const u8, t14, 1);
		let t16: R<2>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let t18 = words2(t15);
			let mut t19 = [0u32; 8];
			let mut t20 = t17;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = ic9e63fa5ddec24e2(l, lid0, splat(u32::MAX), x1, t18[j]);
				t19[j] = t21;
			}
			t16 = regs2(t19);
		} else {
			t16 = i5ea6efd146c1e7fe(l, lid0, live, x1, t15);
		}
		let t22 = Z2;
		let t23 = ceq_r(t16, t22);
		let t24 = live & t23;
		if any(&t24) {
			let t25 = splat(3u32);
			let t26 = ceq_r(x11, t25);
			let t27 = splat(4u32);
			let t28 = ceq_r(x11, t27);
			let t29 = t26 | t28;
			let t30 = t24 & t29;
			{
				let t31 = splat(1u32);
				res = bsl_r(t30, t31, res);
				live = live & !t30;
			}
			let t32 = t24 & live;
			if any(&t32) {
				let t33 = splat(1u32);
				let t34 = cne_r(x11, t33);
				let t35 = splat(2u32);
				let t36 = cne_r(x11, t35);
				let t37 = t34 & t36;
				let t38 = t32 & t37;
				if any(&t38) {
					let t39 = splat64(0u64);
					let t40 = ib309266a27eb0a1e(l, lid0, t38, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t39, t22);
					res = bsl_r(t38, t40, res);
					live = live & !t38;
				}
				let t41 = t32 & live;
				if any(&t41) {
					let t42: R<2>;
					let t43 = bits(&t41);
					if t43.count_ones() <= 2 {
						let mut t44 = [0u32; 8];
						let mut t45 = t43;
						while t45 != 0 {
							let j = t45.trailing_zeros() as usize;
							t45 &= t45 - 1;
							let t46 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
							t44[j] = t46;
						}
						t42 = regs2(t44);
					} else {
						let t47 = splat64(x7 as usize as u64);
						let t48 = iota(x8);
						t42 = i3440cf059c1b5924(l, lid0, t41, t47, t48, t33);
					}
					let t49 = ix_on(t41, t42);
					x12 = ld_u32(x7 as *const u8, t49, 1);
					let t50 = iddf31b00df11b380(l, lid0, t41, arg0, x2, x12, x3);
					let t51: R<4>;
					let t52 = bits(&t41);
					if t52.count_ones() <= 2 {
						let t53 = words2(x12);
						let mut t54 = [0u32; 16];
						let mut t55 = t52;
						while t55 != 0 {
							let j = t55.trailing_zeros() as usize;
							t55 &= t55 - 1;
							let t56 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x2, t53[j]);
							let t57: u64 = t56 as u64;
							t54[j] = t57 as u32;
							t54[8 + j] = (t57 >> 32) as u32;
						}
						t51 = regs4(t54);
					} else {
						t51 = i0f38248479890c42(l, lid0, t41, x2, x12);
					}
					let t58: R<2>;
					let t59 = bits(&t41);
					if t59.count_ones() <= 2 {
						let t60 = words4(t51);
						let t61 = words2(x9);
						let mut t62 = [0u32; 8];
						let mut t63 = t59;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64: *const u8 = ((t50.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t65 = ifb8a3b91482cdae0(l, lid0, x1, t64, ((t60[8 + j] as u64) << 32 | t60[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t61[j]);
							t62[j] = vgetq_lane_u32::<0>(t65[0]);
						}
						t58 = regs2(t62);
					} else {
						let t66 = iota(0u32);
						let t67: R<2> = R(core::array::from_fn(|r| vmulq_u32(t66[r], vdupq_n_u32(168))));
						let t68: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t66[r], vdupq_n_u32(168))));
						let t69 = cat_w(lo(t67), lo(t68));
						let t70 = splat64((t50.as_ptr() as *const u8) as usize as u64) + t69;
						let t71 = cat_w(lo(t70), hi(t70));
						t58 = i723c65d529f6f8a4(l, lid0, t41, x1, t71, t51, x7, x8, x9);
					}
					res = bsl_r(t41, t58, res);
					live = live & !t41;
				}
			}
		}
		if any(&live) {
			let t72 = splat(1u32);
			let t73 = ceq_r(x11, t72);
			let t74 = splat(2u32);
			let t75 = ceq_r(x11, t74);
			let t76 = t73 | t75;
			let t77 = live & t76;
			if any(&t77) {
				let t78 = iota(x8);
				let t79 = i6710d8142efa820f(l, lid0, t77, arg0, x1, x4, x7, t78, x6);
				let t80 = ie0430b06de00f427(l, lid0, t77, t79.as_ptr() as *const u8, 0u32, x9);
				res = bsl_r(t77, t80, res);
				live = live & !t77;
			}
			if any(&live) {
				let t81 = splat(3u32);
				let t82 = ceq_r(x11, t81);
				let t83 = splat(4u32);
				let t84 = ceq_r(x11, t83);
				let t85 = t82 | t84;
				let t86 = live & t85;
				{
					res = bsl_r(t86, t72, res);
					live = live & !t86;
				}
				if any(&live) {
					let t87 = splat64(0u64);
					let t88 = ib309266a27eb0a1e(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t87, t22);
					res = bsl_r(live, t88, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `ranged_get`.
pub(super) unsafe fn ifd4caa56b51b686f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: *const u8 = core::ptr::null();
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut x8: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	let t0 = ie0ed307f4b175115(l, lid0, live, x0, 8u32, 4u32);
	x3 = x0.wrapping_add((t0 as u64) as usize).wrapping_add((x2.wrapping_mul(24u32) as u64) as usize);
	let t1 = ie0ed307f4b175115(l, lid0, live, x3, 16u32, 8u32);
	x4 = x3.wrapping_add((t1 as u64) as usize);
	x5 = x1.wrapping_shr(12u32 as u32);
	x6 = x1 & 4095u32;
	if (((x3.wrapping_add(8usize) as *const u32).read_unaligned()) == (1u32)) {
		res = i858d8ff0e83197a8(l, lid0, live, x4.wrapping_add((x5.wrapping_mul(64u32) as u64) as usize), x6);
		return res;
	}
	x7 = i858d8ff0e83197a8(l, lid0, live, x4.wrapping_add((2u32.wrapping_mul(x5).wrapping_mul(64u32) as u64) as usize), x6);
	let t2: *const u8 = x4.wrapping_add((2u32.wrapping_mul(x5).wrapping_add(1u32).wrapping_mul(64u32) as u64) as usize);
	x8 = i858d8ff0e83197a8(l, lid0, live, t2, x6);
	res = ((x7 as u64).wrapping_shl(((x3.wrapping_add(4usize) as *const u32).read_unaligned() as u64) as u32) | (x8 as u64)) as i64;
	return res;
}

/// `atoms_set`.
#[inline]
pub(super) unsafe fn ifd980862627f80c9(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) {
	let mut live = splat(u32::MAX);
	((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(8usize) as *const u32).read_unaligned().wrapping_add(x1) as u64) as usize) as *mut u64).write_unaligned(x2 as u64);
}

/// `wv_run_walk`.
pub(super) unsafe fn ifdaa4f6ff86b7f67(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: bool, x4: R<4>, x5: R<2>, mut x6: R<2>) -> R<2> {
	let [mut x7, mut x8, mut x11, mut x13, mut x14, mut x15] = [Z2; 6];
	let [mut x9, mut x10, mut x12] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ie81b143e3568787d(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
	let t1 = live & t0;
	{
		res = bsl_r(t1, x6, res);
		live = live & !t1;
	}
	if any(&live) {
		let t2 = Z2;
		x7 = t2;
		x8 = id5f4e78aff4733a4(l, lid0, live, x0b, x0i, x1, x2, &mut x7);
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
			x9 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t7, 88);
			let t8 = addrs_w(x9, live);
			let t9 = ix_on(live, t6);
			let t10 = ld_u64(x0b as *const u8, t9, 88);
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
					let t17: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t18 = i1ad727a5708afe63(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, t17, t14[j]);
					let t19: u64 = t18 as usize as u64;
					t15[j] = t19 as u32;
					t15[8 + j] = (t19 >> 32) as u32;
				}
				t11 = regs4(t15);
			} else {
				t11 = ie66122626463e28e(l, lid0, live, t10, x0b.wrapping_add(40u64 as usize), x0i, x2);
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
			let t29 = ld_u64(x0b as *const u8, t28, 88);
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
				t30 = i2f5f39f1efc582e8(l, lid0, live, t29);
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
				x15 = ie761fd6def1dae0b(l, lid0, t40, x0b, x0i, x1, x10, x14);
				let t43 = t40 & x15;
				{
					i2d4adda9c378ce6a(l, lid0, t43, x12, 1u32);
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
							let t59: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t60 = i18605706a9b4bec2(l, lid0, splat(u32::MAX), t59);
							t57[j] = if t60 { u32::MAX } else { 0 };
						}
						t55 = regs2(t57);
					} else {
						t55 = iffc1a83b28f522b4(l, lid0, t54, x0b.wrapping_add(40u64 as usize), x0i);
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
						let t73 = ld_u32(x0b.wrapping_add(40u64 as usize).wrapping_add(40u64 as usize) as *const u8, t72, 88);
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
						let t78 = if76d06749069cfd4(l, lid0, t77, x0b, x0i, x1, x10, x14);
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
									let t93 = ibb76d9f04fa9ab38(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t86[j], t87[j], 1i32, ((t88[8 + j] as u64) << 32 | t88[j] as u64) as usize as *const u8, t89[j], t90[j]);
									t91[j] = t93;
								}
								t84 = regs2(t91);
							} else {
								let t94 = splat(1i32 as u32);
								t84 = i4bf9c5552f1e3c80(l, lid0, t81, x0b, x0i, x1, t83, t94, x4, x5, x6);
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

/// `runs_diff`.
pub(super) unsafe fn ifdb3816370b19eb4(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) {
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
	if532d5805b2f1cbc(l, lid0, live, x0, x1, x2);
}

/// `state_end`.
pub(super) unsafe fn ifdbc22b1ff5e4746(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x1) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		let t1 = i73e42819266dde6d(l, lid0, live, x0, x1);
		t0 = (t1.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

