//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `packed_get`.
pub(super) unsafe fn i725d74c5282a2592(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: i64 = 0;
	let mut x5: i64 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x3 = i709023ec907c37f3(l, lid0, live, x0, x2);
	if (((x3.wrapping_add(4usize) as *const u32).read_unaligned()) == (0u32)) {
		res = i60f50eb3de826f5d(l, lid0, live, x3, x1);
		return res;
	}
	let t0 = i709023ec907c37f3(l, lid0, live, x0, 0u32);
	x4 = i60f50eb3de826f5d(l, lid0, live, t0, x1);
	x5 = i858d8ff0e83197a8(l, lid0, live, x3.wrapping_add(8usize), x1);
	x6 = (x3.wrapping_add(0usize) as *const u32).read_unaligned();
	if ((x6) == (0u32)) {
		res = x5.wrapping_add(x4);
		return res;
	}
	let t1 = i858d8ff0e83197a8(l, lid0, live, x3.wrapping_add(72usize), x1);
	x7 = t1.wrapping_add(x4 & 1i64.wrapping_shl((x6 as i64) as u32).wrapping_sub(1i64));
	res = ((x5.wrapping_add(x4.wrapping_shr((x6 as i64) as u32)) as u64).wrapping_shl((x6 as u64) as u32) | (x7 as u64)) as i64;
	return res;
}

/// `wv_xprobe`.
pub(super) unsafe fn i7276ddc3f84b493f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> [[u8; 200]; 8] {
	let mut x12 = [[0u8; 200]; 8];
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x10, mut x11] = [Z2; 5];
	let [mut x7, mut x8] = [Z4; 2];
	let mut live = k;
	let mut res: [[u8; 200]; 8] = [[0u8; 200]; 8];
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
		let t5 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t4, 88);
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
		let t19: R<2>;
		let t20 = bits(&t2);
		if t20.count_ones() <= 2 {
			let t21 = words2(x1);
			let mut t22 = [0u32; 8];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i810d499c41928af9(l, lid0, splat(u32::MAX), t21[j], x9);
				t22[j] = t24;
			}
			t19 = regs2(t22);
		} else {
			let t25 = splat(x9);
			t19 = ia1359a0fdae0f49b(l, lid0, t2, x1, t25);
		}
		x10 = t19;
		let t26 = ix_on(t2, t3);
		let t27 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t26, 88);
		let t28: R<2>;
		let t29 = bits(&t2);
		if t29.count_ones() <= 2 {
			let t30 = words4(t27);
			let t31 = words2(x2);
			let mut t32 = [0u32; 8];
			let mut t33 = t29;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = ia512dc333bf3c837(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], x9);
				t32[j] = t34;
			}
			t28 = regs2(t32);
		} else {
			let t35 = splat(x9);
			t28 = i193d88961943e24a(l, lid0, t2, t27, x2, t35);
		}
		x11 = t28;
		let t36 = splat(4294967295u32);
		let t37 = ceq_r(x11, t36);
		let t38 = t2 & !t37;
		let mut t39: R<2> = t37;
		if any(&t38) {
			let t40 = ix_on(t38, t3);
			let t41 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t40, 88);
			let t42: R<2>;
			let t43 = bits(&t38);
			if t43.count_ones() <= 2 {
				let t44 = words4(t41);
				let t45 = words2(x10);
				let mut t46 = [0u32; 8];
				let mut t47 = t43;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = ib45829c242896b34(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j]);
					t46[j] = if t48 { u32::MAX } else { 0 };
				}
				t42 = regs2(t46);
			} else {
				t42 = i6fc59f1b4ef46230(l, lid0, t38, t41, x10);
			}
			let t49 = !t42;
			t39 = bsl_r(t38, t49, t39);
		}
		let t50 = t2 & t39;
		if any(&t50) {
			t18 = t18 | t50;
		}
		let t51: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t18[r])));
		if any(&t51) {
			let t52 = ceq_r(x4, t0);
			let t53 = t51 & t52;
			if any(&t53) {
				x5 = bsl_r(t53, x11, x5);
				let t54 = i67ca29bc64987dfa(l, lid0, t53, x0b, x0i, x10);
				x7 = bsl_w(t53, t54, x7);
			}
			let t55 = t51 & !t52;
			if any(&t55) {
				x6 = bsl_r(t55, x11, x6);
				let t56 = i67ca29bc64987dfa(l, lid0, t55, x0b, x0i, x10);
				x8 = bsl_w(t55, t56, x8);
			}
			let t57 = x4;
			x4 = x4 - t51;
		}
		let t58 = t2 & live;
		let t59 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t60 = iota(x0i);
	let t61 = ix_on(live, t60);
	let t62 = ld_u64(x0b as *const u8, t61, 88);
	let t63 = i861fa077bfc2d100(l, lid0, live, t62, x3);
	let t64 = words2(live);
	for j in 0..8 { if t64[j] != 0 { core::ptr::copy(((t63.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	let t65 = iota(0u32);
	let t66 = words2(t65);
	stj_u32(live, x4, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t66[j] as usize * 200));
	let t67: R<2> = lo(x6);
	let t68 = shl64(cat_w(t67, Z2), 4u64 as u32);
	let t69: R<2> = lo(x5);
	let t70 = cat_w(t69, Z2) | t68;
	let t71 = words2(t65);
	stj_u64(live, t70, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t71[j] as usize * 200));
	let t72 = words2(t65);
	stj_u64(live, x7, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t72[j] as usize * 200));
	let t73 = words2(t65);
	stj_u64(live, x8, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t73[j] as usize * 200));
	for j in 0..8 { { res[j] = (((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `wv_step`.
pub(super) unsafe fn i72803df6c5acb82f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x3, mut x4, mut x5] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i3235ebf0dfd9f4aa(l, lid0, live, x0, x1);
	let t0 = splat(24u32);
	let t1 = x3 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	x4 = lda_u32(t3, live);
	let t4 = splat(48u32);
	x5 = x3 + t4;
	x6 = 0u32;
	let mut t5 = live;
	loop {
		let t6 = bits(&t5);
		if t6.count_ones() <= 2 {
			let mut t7 = t6;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = words4(x0);
				let mut x0_j: *const u8 = ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8;
				let t9 = words2(x2);
				let mut x2_j: u32 = t9[j];
				let t10 = words2(x4);
				let mut x4_j: u32 = t10[j];
				let t11 = words2(x5);
				let mut x5_j: u32 = t11[j];
				let mut x6_j: u32 = x6;
				loop {
					let mut t12: bool = x6_j < x2_j;
					if t12 {
						t12 = x6_j < x4_j;
					}
					if !t12 { break; }
					x5_j = x5_j.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0_j.wrapping_add((x5_j.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
					let t13 = x6_j;
					x6_j = x6_j.wrapping_add(1u32);
				}
				let mut t14 = words2(x5);
				t14[j] = x5_j as u32;
				x5 = regs2(t14);
			}
			break;
		}
		let t15 = splat(x6);
		let t16 = clt_r(t15, x2);
		let t17 = splat(x6);
		let t18 = clt_r(t17, x4);
		let t19 = t16 & t18;
		t5 = t5 & t19;
		if !any(&t5) { break; }
		let t20 = splat(8u32);
		let t21 = x5 + t20;
		let t22: R<2> = lo(t21);
		let t23 = x0 + cat_w(t22, Z2);
		let t24 = lda_u32(t23, t5);
		let t25 = splat(4u32);
		let t26 = t25 * t24;
		let t27 = t20 + t26;
		let t28 = t25 * t27;
		let t29 = x5 + t28;
		x5 = bsl_r(t5, t29, x5);
		let t30 = t5 & live;
		let t31 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `text_len`.
pub(super) unsafe fn i7290521960c4fbd7(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2, mut x3, mut x4] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 32);
	let t2 = Z2;
	x4 = t2;
	let mut t3 = live;
	loop {
		let t4 = i65d3f2a85b7d1d24(l, lid0, t3, x0b, x0i, &mut x1, &mut x2);
		x3 = t4;
		let t5 = cne_r(t4, t2);
		let t6 = splat(4294967295u32);
		let t7 = cne_r(x3, t6);
		let t8 = t5 & t7;
		t3 = t3 & t8;
		if !any(&t3) { break; }
		let t9 = x4 + x3;
		x4 = bsl_r(t3, t9, x4);
	}
	res = x4;
	return res;
}

/// `wv_run_bucket`.
pub(super) unsafe fn i72ca12f30403d7eb(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x4, mut x6, mut x7, mut x9, mut x10] = [Z2; 5];
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(8u64 as usize) as *const u8, t1, 88);
	let t3 = t2 + splat64(360u64);
	x4 = lda_u32(t3, live);
	let t4 = Z2;
	let t5 = ceq_r(x4, t4);
	let t6 = live & t5;
	{
		let t7 = splat(4294967295u32);
		res = bsl_r(t6, t7, res);
		live = live & !t6;
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		x5 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t8, 88);
		let t9 = addrs_w(x5, live);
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
				let t18 = i5c98f649f3f9f57b(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = vgetq_lane_u32::<0>(t18[0]);
			}
			t12 = regs2(t16);
		} else {
			t12 = ife986f66a3317ca9(l, lid0, live, t11, x1);
		}
		x6 = t12;
		let t19 = splat(4294967295u32);
		x7 = t19;
		x8 = 0u32;
		let t20: R<2>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = words2(x4);
			let mut t23 = [0u32; 8];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t22[j]);
				t23[j] = t25;
			}
			t20 = regs2(t23);
		} else {
			t20 = i74cc5bcae0ac2465(l, lid0, live, x4);
		}
		let t26: R<2> = lo(t20);
		let t27 = x5 + cat_w(t26, Z2);
		x9 = lda_u32(t27, live);
		let mut t28 = live;
		loop {
			let t29 = splat(x8);
			let t30 = clt_r(t29, x9);
			let t31 = ceq_r(x7, t19);
			let t32 = t30 & t31;
			t28 = t28 & t32;
			if !any(&t28) { break; }
			let t33: R<2>;
			let t34 = bits(&t28);
			if t34.count_ones() <= 2 {
				let t35 = words4(x5);
				let t36 = words2(x4);
				let mut t37 = [0u32; 8];
				let mut t38 = t34;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t35[8 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8, t36[j], x8, 0u32);
					t37[j] = t39;
				}
				t33 = regs2(t37);
			} else {
				let t40 = splat(x8);
				t33 = i67c4fd54a45ab1bb(l, lid0, t28, x5, x4, t40, 0u32);
			}
			let t41 = ceq_r(t33, x2);
			let t42 = t28 & t41;
			let mut t43: R<2> = t41;
			if any(&t42) {
				let t44: R<2>;
				let t45 = bits(&t42);
				if t45.count_ones() <= 2 {
					let t46 = words4(x5);
					let t47 = words2(x4);
					let mut t48 = [0u32; 8];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], x8, 1u32);
						t48[j] = t50;
					}
					t44 = regs2(t48);
				} else {
					let t51 = splat(x8);
					t44 = i67c4fd54a45ab1bb(l, lid0, t42, x5, x4, t51, 1u32);
				}
				let t52 = ceq_r(t44, x6);
				t43 = bsl_r(t42, t52, t43);
			}
			let t53 = t28 & t43;
			{
				let t54 = splat(x8);
				x7 = bsl_r(t53, t54, x7);
			}
			let t55 = t28 & live;
			let t56 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t57 = ceq_r(x7, t19);
		let t58 = live & t57;
		{
			res = bsl_r(t58, t19, res);
			live = live & !t58;
		}
		if any(&live) {
			let t59: R<2> = R(core::array::from_fn(|r| vshlq_u32(x6[r], vdupq_n_s32((8u32 & 31) as i32))));
			let t60 = x2 | t59;
			let t61 = splat(2654435769u32);
			x10 = t61 ^ t60;
			x11 = 0u32;
			let mut t62 = live;
			loop {
				let t63 = ix_on(t62, t0);
				let t64 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t63, 88);
				let t65: R<2>;
				let t66 = bits(&t62);
				if t66.count_ones() <= 2 {
					let t67 = words4(t64);
					let t68 = words2(x1);
					let mut t69 = [0u32; 8];
					let mut t70 = t66;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t67[8 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, t68[j]);
						t69[j] = t71;
					}
					t65 = regs2(t69);
				} else {
					t65 = icbe997ebadc373c4(l, lid0, t62, t64, x1);
				}
				let t72 = splat(x11);
				let t73 = clt_r(t72, t65);
				t62 = t62 & t73;
				if !any(&t62) { break; }
				let t74: R<2> = R(core::array::from_fn(|r| vshlq_u32(x6[r], vnegq_s32(vdupq_n_s32((x11 & 31) as i32)))));
				let t75 = splat(1u32);
				let t76 = t74 & t75;
				let t77 = cne_r(t76, t4);
				let t78 = t62 & t77;
				if any(&t78) {
					let t79: R<2>;
					let t80 = bits(&t78);
					if t80.count_ones() <= 2 {
						let t81 = words2(x1);
						let mut t82 = [0u32; 8];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = i810d499c41928af9(l, lid0, splat(u32::MAX), t81[j], x11);
							t82[j] = t84;
						}
						t79 = regs2(t82);
					} else {
						let t85 = splat(x11);
						t79 = ia1359a0fdae0f49b(l, lid0, t78, x1, t85);
					}
					let t86 = i85b171cc7c79603b(l, lid0, t78, x0b, x0i, t79);
					let t87: R<2>;
					let t88 = bits(&t78);
					if t88.count_ones() <= 2 {
						let t89 = words2(x10);
						let t90 = words4(t86);
						let mut t91 = [0u32; 8];
						let mut t92 = t88;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = if3e6ac3194b83575(l, lid0, splat(u32::MAX), t89[j], ((t90[8 + j] as u64) << 32 | t90[j] as u64) as i64);
							t91[j] = t93;
						}
						t87 = regs2(t91);
					} else {
						t87 = i025fb9e8d7c8f80d(l, lid0, t78, x10, t86);
					}
					x10 = bsl_r(t78, t87, x10);
				}
				let t94 = t62 & live;
				let t95 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t96: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
			x10 = x10 ^ t96;
			let t97: R<2>;
			let t98 = bits(&live);
			if t98.count_ones() <= 2 {
				let t99 = words4(x5);
				let t100 = words2(x4);
				let t101 = words2(x7);
				let mut t102 = [0u32; 8];
				let mut t103 = t98;
				while t103 != 0 {
					let j = t103.trailing_zeros() as usize;
					t103 &= t103 - 1;
					let t104 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t99[8 + j] as u64) << 32 | t99[j] as u64) as usize as *const u8, t100[j], t101[j], 4u32);
					t102[j] = t104;
				}
				t97 = regs2(t102);
			} else {
				t97 = i67c4fd54a45ab1bb(l, lid0, live, x5, x4, x7, 4u32);
			}
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(live, t97, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
			let t105: R<2>;
			let t106 = bits(&live);
			if t106.count_ones() <= 2 {
				let t107 = words4(x5);
				let t108 = words2(x4);
				let t109 = words2(x7);
				let mut t110 = [0u32; 8];
				let mut t111 = t106;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t107[8 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8, t108[j], t109[j], 3u32);
					t110[j] = t112;
				}
				t105 = regs2(t110);
			} else {
				t105 = i67c4fd54a45ab1bb(l, lid0, live, x5, x4, x7, 3u32);
			}
			let t113: R<2>;
			let t114 = bits(&live);
			if t114.count_ones() <= 2 {
				let t115 = words4(x5);
				let t116 = words2(x4);
				let t117 = words2(x7);
				let mut t118 = [0u32; 8];
				let mut t119 = t114;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], t117[j], 2u32);
					t118[j] = t120;
				}
				t113 = regs2(t118);
			} else {
				t113 = i67c4fd54a45ab1bb(l, lid0, live, x5, x4, x7, 2u32);
			}
			let t121 = splat(1u32);
			let t122 = t113 - t121;
			let t123 = x10 & t122;
			let t124 = splat(4u32);
			let t125 = t124 * t123;
			let t126 = t105 + t125;
			res = bsl_r(live, t126, res);
			live = live & !live;
		}
	}
	res
}

/// `phase_encsum`.
pub(super) unsafe fn i72f06e80b7204309(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32) {
	let [mut x2, mut x3, mut x4] = [Z2; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1);
	let t1 = splat(6u32);
	let mut t2x = [0u32; 8];
	let mut t2y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t2x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t2y.as_mut_ptr().add(4 * r), t1[r]); }
	for j in 0..8 { t2x[j] = (t2x[j] as u32).checked_rem(t2y[j] as u32).unwrap_or(0) as u32; }
	x2 = R([vld1q_u32(t2x.as_ptr().add(0)), vld1q_u32(t2x.as_ptr().add(4))]);
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t1[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: R<2> = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	let t5 = iota(x0i);
	let t6 = ix_on(live, t5);
	let t7 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(96u64 as usize) as *const u8, t6, 184);
	let mut t8x = [0u32; 8];
	let mut t8y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t8x.as_mut_ptr().add(4 * r), t4[r]); vst1q_u32(t8y.as_mut_ptr().add(4 * r), t7[r]); }
	for j in 0..8 { t8x[j] = (t8x[j] as u32).checked_rem(t8y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t8x.as_ptr().add(0)), vld1q_u32(t8x.as_ptr().add(4))]);
	let mut t9x = [0u32; 8];
	let mut t9y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t9x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t9y.as_mut_ptr().add(4 * r), t1[r]); }
	for j in 0..8 { t9x[j] = (t9x[j] as u32).checked_div(t9y[j] as u32).unwrap_or(0) as u32; }
	let t10: R<2> = R([vld1q_u32(t9x.as_ptr().add(0)), vld1q_u32(t9x.as_ptr().add(4))]);
	let t11 = ix_on(live, t5);
	let t12 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(96u64 as usize) as *const u8, t11, 184);
	let mut t13x = [0u32; 8];
	let mut t13y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t13x.as_mut_ptr().add(4 * r), t10[r]); vst1q_u32(t13y.as_mut_ptr().add(4 * r), t12[r]); }
	for j in 0..8 { t13x[j] = (t13x[j] as u32).checked_div(t13y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t13x.as_ptr().add(0)), vld1q_u32(t13x.as_ptr().add(4))]);
	let t14 = ix_on(live, t5);
	let t15 = ld_u64(x0b.wrapping_add(32u64 as usize).wrapping_add(16u64 as usize) as *const u8, t14, 184);
	let t16 = ia873f8fd66bbafc9(l, lid0, live, x0b.wrapping_add(72u64 as usize), x0i, t15, x4);
	let t17 = cge_r(x2, t16);
	let t18 = live & t17;
	{
		live = live & !t18;
	}
	if any(&live) {
		let t19 = ic63f7646e8e2e8e9(l, lid0, live, x0b.wrapping_add(72u64 as usize), x0i, x4, x2, x3);
		let t20 = i94b5b4f08aee76ac(l, lid0, live, x0b.wrapping_add(72u64 as usize), x0i, x4, x3, x2);
		i5c2d825bff522ed4(l, lid0, live, x0b, x0i, t19.as_ptr() as *const u8, 0u32, t20);
	}
}

/// `fx_own`.
pub(super) unsafe fn i733c711fdad5643c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: R<2>) -> R<2> {
    let a0: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = iac98e9ce7091c25a(l, lid0, live, x0, x2, 4u32);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32(-3))));
	let t3 = splat(a0);
	let t4 = ceq_r(t2, t3);
	let t5 = t1 & t4;
	let mut t6 = Z2;
	let t7 = live & t5;
	let t8 = live & !t5;
	{
		let t9: R<2> = R(core::array::from_fn(|r| vandq_u32(x3[r], vdupq_n_u32(7u32))));
		t6 = bsl_r(t7, t9, t6);
	}
	{
		t6 = bsl_r(t8, t0, t6);
	}
	res = t6;
	return res;
}

/// `delta_runs_shape_of`.
pub(super) unsafe fn i73421e08a0bddd8a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0: u32;
	if (((x1.wrapping_add(328usize) as *const u32).read_unaligned()) == (810440018u32)) {
		t0 = 344u32;
	} else {
		t0 = 432u32;
	}
	x2 = t0;
	x3 = 0u32;
	loop {
		if !(x3 < 128u32.checked_div(4u32).unwrap_or(0)) { break; }
		(x0.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x3)) as u64) as usize) as *mut u32).write_unaligned((x1.wrapping_add((x2.wrapping_add(4u32.wrapping_mul(x3)) as u64) as usize) as *const u32).read_unaligned());
		let t1 = x3;
		x3 = x3.wrapping_add(1u32);
	}
}

/// `wave_retract_scan_inner`.
pub(super) unsafe fn i7356ff83ff3135dd(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x21: bool = false;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: bool = false;
	let mut x34: bool = false;
	let [mut x28, mut x29] = [Z2; 2];
	let mut x22 = Z4;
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
		x15 = id97af64fc56f8a79(l, lid0, live, x12);
		if ((x14) == (4u32)) {
			let mut t11: bool = (x12.wrapping_add(352usize) as *const u32).read_unaligned() == 0u32;
			if !t11 {
				t11 = (x12.wrapping_add(356usize) as *const u32).read_unaligned() != 0u32;
			}
			if t11 {
				return;
			}
			x16 = (x12.wrapping_add(364usize) as *const u32).read_unaligned();
			x17 = (x12.wrapping_add(368usize) as *const u32).read_unaligned();
			x18 = 0u32;
			loop {
				if !(x18 < x15) { break; }
				x19 = (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
				x20 = (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned();
				x21 = x20 != 0u32;
				let mut t12: bool = x16 == 1u32;
				if t12 {
					t12 = x19 == 1u32;
				}
				let mut t13: bool = t12;
				if t13 {
					t13 = (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(4u32))) as u64) as usize) as *const u32).read_unaligned() == x17;
				}
				if t13 {
					let t14: u32;
					if !(x21) {
						t14 = 5u32;
					} else {
						let t15: u32;
						if (((4294967295u32).wrapping_sub(x20)) <= (x17)) {
							t15 = 2u32;
						} else {
							t15 = 7u32;
						}
						t14 = t15;
					}
					(x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(5u32))) as u64) as usize) as *mut u32).write_unaligned(t14);
				} else {
					let mut t16: bool = x16 == 2u32;
					if t16 {
						t16 = x19 == 3u32;
					}
					let mut t17: bool = t16;
					if t17 {
						t17 = x21;
					}
					if t17 {
						(x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x18).wrapping_add(5u32))) as u64) as usize) as *mut u32).write_unaligned(6u32);
					}
				}
				let t18 = x18;
				x18 = x18.wrapping_add(1u32);
			}
		}
		x22 = splat64(0u64);
		x23 = 0u32;
		't19: loop {
			if !(x23 < 8u32) { break; }
			't20: {
				x24 = 0u32;
				x25 = 0u32;
				x26 = 0u32;
				't21: loop {
					if !(x26 < x15) { break; }
					't22: {
						let t23 = i8cede7595aeba7d7(l, lid0, live, x11, x12, x26, x13, x14);
						if ((t23) != (x23)) {
							break 't22;
						}
						x27 = (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x26).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
						let t24 = i4de9470dc72e4c0a(l, lid0, live, x27);
						let t25: u32;
						if t24 {
							t25 = 1u32;
						} else {
							t25 = 0u32;
						}
						let t26 = i0592d0bdf8f5b70c(l, lid0, live, x27);
						let t27: u32;
						if t26 {
							t27 = 1u32;
						} else {
							t27 = 0u32;
						}
						x24 = x24.wrapping_add(t25.wrapping_add(t27));
						let t28 = i0592d0bdf8f5b70c(l, lid0, live, x27);
						if t28 {
							let t29 = x25;
							x25 = x25.wrapping_add(1u32);
						}
					}
					let t30 = x26;
					x26 = x26.wrapping_add(1u32);
				}
				if ((x14) == (4u32)) {
					(x12.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(x23)) as u64) as usize) as *mut u32).write_unaligned(x25);
				}
				if ((x24) == (0u32)) {
					break 't20;
				}
				let t31: u32 = (arg1.wrapping_add((2u32.wrapping_add(x23) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t32 = if760e5411abc21d8(l, lid0, live, arg0, t31);
				x28 = i365322609480ee58(l, lid0, live, t32, x24);
				let t33 = splat(4294967295u32);
				let t34 = ceq_r(x28, t33);
				let mut t35 = Z2;
				let t36 = live & t34;
				let t37 = live & !t34;
				{
					let t38 = splat(268435455u32);
					t35 = bsl_r(t36, t38, t35);
				}
				{
					t35 = bsl_r(t37, x28, t35);
				}
				x29 = t35;
				x30 = 0u32;
				't39: loop {
					if !(x30 < 2u32) { break; }
					x31 = 0u32;
					't40: loop {
						if !(x31 < x15) { break; }
						't41: {
							let t42 = i8cede7595aeba7d7(l, lid0, live, x11, x12, x31, x13, x14);
							if ((t42) != (x23)) {
								break 't41;
							}
							x32 = (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x31).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
							x33 = i4de9470dc72e4c0a(l, lid0, live, x32);
							x34 = i0592d0bdf8f5b70c(l, lid0, live, x32);
							let t43: i32;
							if ((x30) != (0u32)) {
								t43 = (!x34) as i32;
							} else {
								t43 = (!x33) as i32;
							}
							if ((t43) != 0) {
								break 't41;
							}
							let mut t44: bool = x30 != 0u32;
							if t44 {
								t44 = x33;
							}
							if t44 {
								let t45 = bits(&live);
								if t45 != 0 {
								    let j = 31 - t45.leading_zeros() as usize;
								    (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x31).wrapping_add(6u32))) as u64) as usize) as *mut u32).write_unaligned(words2(x29)[j]);
								}
							} else {
								let t46 = bits(&live);
								if t46 != 0 {
								    let j = 31 - t46.leading_zeros() as usize;
								    (x12.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x31).wrapping_add(3u32))) as u64) as usize) as *mut u32).write_unaligned(words2(x29)[j]);
								}
							}
							let t47 = splat(268435455u32);
							let t48 = cne_r(x29, t47);
							let t49 = live & t48;
							{
								let t50 = x29;
								x29 = x29 - t49;
								let t51 = x22 + splat64(1u64);
								let t52 = x22;
								x22 = bsl_w(t49, t51, x22);
							}
						}
						let t53 = x31;
						x31 = x31.wrapping_add(1u32);
					}
					let t54 = x30;
					x30 = x30.wrapping_add(1u32);
				}
			}
			let t55 = x23;
			x23 = x23.wrapping_add(1u32);
		}
		let t56 = splat64((x12.wrapping_add(344usize) as *const u64).read_unaligned()) + x22;
		let t57 = words4(t56);
		let t58 = bits(&live);
		if t58 != 0 { let j = 31 - t58.leading_zeros() as usize; (x12.wrapping_add(344usize) as *mut u64).write_unaligned((t57[8 + j] as u64) << 32 | t57[j] as u64); }
	}
}

/// `refused`.
#[inline]
pub(super) unsafe fn i736016fbe3cc6873(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(8usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `blob_find`.
pub(super) unsafe fn i73a60a5a8a73ab81(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: &mut [R<4>; 4], x3: &mut [R<2>; 3]) -> R<2> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i851e628b688fdd07(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	x5 = ifa0fd9df13f4070d(l, lid0, live, t1.as_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4 = cne_r(x5, t3);
		t2 = t2 & t4;
		if !any(&t2) { break; }
		let mut t5 = Z2;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t6 = t2;
		loop {
			let t7: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[r])));
			t6 = t6 & t7;
			if !any(&t6) { break; }
			let t8 = splat(x7);
			let t9 = if08e35f1cfba5c48(l, lid0, t6, x0, x1, x5, t8);
			let t10 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t11 = eq64(t9, (*x2)[t10]);
			x6 = bsl_r(t6, t11, x6);
			let t12 = t6 & live;
			let t13 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t14 = !x6;
		let t15 = t2 & t14;
		if any(&t15) {
			t5 = t5 | t15;
		}
		let t16: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t5[r])));
		if any(&t16) {
			let t17 = splat(4u32);
			let t18 = if08e35f1cfba5c48(l, lid0, t16, x0, x1, x5, t17);
			let t19: R<2> = lo(t18);
			(*x3)[0] = bsl_r(t16, t19, (*x3)[0]);
			let t20 = splat(5u32);
			let t21 = if08e35f1cfba5c48(l, lid0, t16, x0, x1, x5, t20);
			let t22: R<2> = lo(t21);
			(*x3)[1] = bsl_r(t16, t22, (*x3)[1]);
			let t23 = splat(6u32);
			let t24 = if08e35f1cfba5c48(l, lid0, t16, x0, x1, x5, t23);
			let t25: R<2> = lo(t24);
			(*x3)[2] = bsl_r(t16, t25, (*x3)[2]);
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t16, t26, res);
			live = live & !t16;
		}
		let t27 = t2 & live;
		let t28 = ifa0fd9df13f4070d(l, lid0, t27, t1.as_ptr() as *const u8, 0u32);
		x5 = bsl_r(t27, t28, x5);
		t2 = t2 & live;
	}
	if any(&live) {
		let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t29, res);
		live = live & !live;
	}
	res
}

/// `merge_encsum_inner`.
pub(super) unsafe fn i73cd54b3779fd592(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i2d77f76d95ae4c9c(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i7ecc7e43b0d5e686(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ieca51bb6970e45be(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		i72f06e80b7204309(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `span_len`.
#[inline]
pub(super) unsafe fn i73dce52077d13813(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `layer_of`.
pub(super) unsafe fn i73e42819266dde6d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 80] {
	let mut x3 = [0u8; 80];
	let mut x2: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: [u8; 80] = [0u8; 80];
	if !any(&live) { return res; }
	x2 = if760e5411abc21d8(l, lid0, live, x0, x1);
	let t0 = id5db5c6602de181a(l, lid0, live, x0);
	((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut *const u8).write_unaligned(t0);
	let t1 = idd17666eae9f8eed(l, lid0, live, x2);
	if t1 {
		((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(1i32 != 0);
		((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x2);
		let t2 = ia1d39e564367d042(l, lid0, live, x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(t2);
		let t3 = i66b3d4aeaecfe11a(l, lid0, live, x0, ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
		((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(t3);
		let t4 = ib982d6185cf64269(l, lid0, live, x2);
		((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned().wrapping_add(t4));
		((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned((x2.wrapping_add(344usize) as *const u32).read_unaligned());
		((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned((x2.wrapping_add(348usize) as *const u32).read_unaligned());
		((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x2.wrapping_add(344usize).wrapping_add(48usize));
		((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
		((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(0u32);
		res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
		return res;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(0i32 != 0);
	((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x2.wrapping_add((x2.wrapping_add(336usize) as *const u64).read_unaligned() as usize));
	((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x2.wrapping_add((x2.wrapping_add(344usize) as *const u64).read_unaligned() as usize));
	((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x2.wrapping_add((x2.wrapping_add(352usize) as *const u64).read_unaligned() as usize));
	let t5 = i155e2e3d3c310fd2(l, lid0, live, ((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(t5);
	((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned((x2.wrapping_add(444usize) as *const u32).read_unaligned());
	let mut t6: bool = ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned() != 0u32;
	if t6 {
		t6 = (x2.wrapping_add(392usize) as *const u64).read_unaligned() != 0u64;
	}
	let t7: *const u8;
	if t6 {
		t7 = x2.wrapping_add((x2.wrapping_add(392usize) as *const u64).read_unaligned() as usize);
	} else {
		t7 = 0u64 as u64 as usize as *const u8;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(t7);
	let t8 = i6660b36bab760404(l, lid0, live, x2);
	((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(t8);
	let t9: u32;
	if (((((((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(4usize) as *const u32).read_unaligned()) & (64u32))) != (0u32)) {
		t9 = (((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(208usize) as *const u32).read_unaligned();
	} else {
		t9 = 4294967295u32;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(t9);
	((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned((x2.wrapping_add(432usize) as *const u32).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned((x2.wrapping_add(436usize) as *const u32).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x2.wrapping_add(432usize).wrapping_add(48usize));
	res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
	return res;
}

/// `clif_f16_get`.
#[inline(never)]
pub(super) unsafe fn i7403ab9df5a606ff(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> R<4> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u64 = 0;
	let mut x7: u64 = 0;
	let mut live = k;
	let mut res = Z4;
	x4 = i05d8562f3c727123(l, lid0, live, x0, x1, x2);
	x5 = iaeda6d3dce6dac8f(l, lid0, live, x0, x1, 1u32.wrapping_add(x2), x3.wrapping_shr(10u32 as u32));
	x6 = i994290b359c24673(l, lid0, live, x4);
	let t0 = id24ad362ddeee67f(l, lid0, live, x0, x1, x5, (x3 & 1023u32).wrapping_mul(x4), 8u32);
	x7 = t0 & x6;
	let t1: R<4>;
	if ((x7) == (x6)) {
		let t2: R<4>;
		let t3 = bits(&live);
		let mut t4 = [0u32; 16];
		let mut t5 = t3;
		while t5 != 0 {
			let j = t5.trailing_zeros() as usize;
			t5 &= t5 - 1;
			let t6 = i9ffe2023ea0d1fe7(l, lid0, x0, x1, x2.wrapping_add(1u32), x3);
			let t7: u64 = t6;
			t4[j] = t7 as u32;
			t4[8 + j] = (t7 >> 32) as u32;
		}
		t2 = regs4(t4);
		t1 = t2;
	} else {
		t1 = splat64(x7);
	}
	res = t1;
	return res;
}

/// `docs_of_docs_of_items_inner`.
pub(super) unsafe fn i740c5120214a7304(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = if71d5b67cf53d272(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if71d5b67cf53d272(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `px_at`.
#[inline]
pub(super) unsafe fn i74cc5bcae0ac2465(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(4u32);
	let t1 = t0 * x0;
	let t2 = splat(328u32);
	res = t2 + t1;
	return res;
}

/// `semi_change_semi_inner`.
pub(super) unsafe fn i754c24d672e30cff(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut live = splat(u32::MAX);
	x11 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i3582eea3a10c77e6(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	ifdf5c843f5fd9d61(l, lid0, arg0, arg2, 1i32 != 0, t15, t16, t17, x9, x10, arg8, arg8_x7);
}

/// `wv_head_col`.
pub(super) unsafe fn i7583385cbac86f7f(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9: u32) -> R<4> {
	let mut x11: u32 = 0;
	let mut x10 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z2;
	let t2 = i3440cf059c1b5924(l, lid0, live, t0, x7, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = i5ea6efd146c1e7fe(l, lid0, live, x1, t4);
	let t6 = cne_r(t5, t1);
	let t7 = live & t6;
	if any(&t7) {
		let t8 = i6710d8142efa820f(l, lid0, t7, arg0, x1, x4, x6, x7, x5);
		let t9: R<2>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = words2(x8);
			let mut t12 = [0u32; 8];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i810d499c41928af9(l, lid0, splat(u32::MAX), t11[j], x9);
				t12[j] = t14;
			}
			t9 = regs2(t12);
		} else {
			let t15 = splat(x9);
			t9 = ia1359a0fdae0f49b(l, lid0, t7, x8, t15);
		}
		let t16 = i85b171cc7c79603b(l, lid0, t7, t8.as_ptr() as *const u8, 0u32, t9);
		res = bsl_w(t7, t16, res);
		live = live & !t7;
	}
	if any(&live) {
		let t17: R<2>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = words2(x7);
			let mut t20 = [0u32; 8];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x6, t19[j], 1u32);
				t20[j] = t22;
			}
			t17 = regs2(t20);
		} else {
			let t23 = splat64(x6 as usize as u64);
			let t24 = splat(1u32);
			t17 = i3440cf059c1b5924(l, lid0, live, t23, x7, t24);
		}
		let t25 = ix_on(live, t17);
		x10 = ld_u32(x6 as *const u8, t25, 1);
		let t26 = iddf31b00df11b380(l, lid0, live, arg0, x2, x10, x3);
		let t27: R<4>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = words2(x10);
			let mut t30 = [0u32; 16];
			let mut t31 = t28;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x2, t29[j]);
				let t33: u64 = t32 as u64;
				t30[j] = t33 as u32;
				t30[8 + j] = (t33 >> 32) as u32;
			}
			t27 = regs4(t30);
		} else {
			t27 = i0f38248479890c42(l, lid0, live, x2, x10);
		}
		let t34: R<2>;
		let t35 = bits(&live);
		if t35.count_ones() <= 2 {
			let t36 = words2(x8);
			let mut t37 = [0u32; 8];
			let mut t38 = t35;
			while t38 != 0 {
				let j = t38.trailing_zeros() as usize;
				t38 &= t38 - 1;
				let t39 = i810d499c41928af9(l, lid0, splat(u32::MAX), t36[j], x9);
				t37[j] = t39;
			}
			t34 = regs2(t37);
		} else {
			let t40 = splat(x9);
			t34 = ia1359a0fdae0f49b(l, lid0, live, x8, t40);
		}
		let t41: R<4>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = words4(t27);
			let t44 = words2(x7);
			let t45 = words2(t34);
			let mut t46 = [0u32; 16];
			let mut t47 = t42;
			while t47 != 0 {
				let j = t47.trailing_zeros() as usize;
				t47 &= t47 - 1;
				let t48: *const u8 = ((t26.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
				let t49 = id8ca0cc452a728e2(l, lid0, splat(u32::MAX), x1, t48, ((t43[8 + j] as u64) << 32 | t43[j] as u64) as i64, x6, t44[j], t45[j]);
				t46[j] = vgetq_lane_u32::<0>(t49[0]);
				t46[8 + j] = vgetq_lane_u32::<0>(t49[2]);
			}
			t41 = regs4(t46);
		} else {
			let t50 = iota(0u32);
			let t51: R<2> = R(core::array::from_fn(|r| vmulq_u32(t50[r], vdupq_n_u32(168))));
			let t52: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t50[r], vdupq_n_u32(168))));
			let t53 = cat_w(lo(t51), lo(t52));
			let t54 = splat64((t26.as_ptr() as *const u8) as usize as u64) + t53;
			let t55 = cat_w(lo(t54), hi(t54));
			t41 = i93e420f144ec6cbe(l, lid0, live, x1, t55, t27, x6, x7, t34);
		}
		res = bsl_w(live, t41, res);
		live = live & !live;
	}
	res
}

/// `merge_enckeys_items_n`.
pub(super) unsafe fn i75b671ff745a6e9b(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_76: u32 = 0;
	let mut x9_92: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i967e50dd4d3dab34(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = i2fe4c665d2f99699(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_76 = (t5.as_ptr().wrapping_add(76) as *const u32).read_unaligned();
	x9_92 = (t5.as_ptr().wrapping_add(92) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = 2u32.wrapping_mul(x9_76).wrapping_mul(x9_92);
	}
	res = t7;
	return res;
}

/// `rel_end`.
#[inline]
pub(super) unsafe fn i75e0822080ef6781(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i155e2e3d3c310fd2(l, lid0, live, x0);
	let t1 = i30fbe18febf78706(l, lid0, live, x0, 0u32);
	res = t0.wrapping_add(t1);
	return res;
}

/// `merge_xpasses_inner`.
pub(super) unsafe fn i7617892368cd161e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x15 = Z2;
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
		let t11 = i2d77f76d95ae4c9c(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i7ecc7e43b0d5e686(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = i64061235876550ca(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		x15 = ib3fd310d2b406559(l, lid0, live, t21, 24u32, t22);
		let t23 = clt_r(t0, x15);
		let t24 = live & t23;
		if any(&t24) {
			let t25 = i4b04de308366e025(l, lid0, t24, t16.as_ptr() as *const u8, 0u32);
			let t26 = ix_on(t24, t13);
			let t27 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t26, 64);
			let t28 = ix_on(t24, t13);
			let t29 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t28, 64);
			let t30 = ix_on(t24, t13);
			let t31 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t30, 64);
			let t32 = ix_on(t24, t13);
			let t33 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t32, 64);
			let t34: R<2>;
			let t35 = bits(&t24);
			if t35.count_ones() <= 2 {
				let mut t36 = [0u32; 8];
				let mut t37 = t35;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t39 = i09079509f58307b1(l, lid0, splat(u32::MAX), t38);
					t36[j] = t39;
				}
				t34 = regs2(t36);
			} else {
				t34 = i64061235876550ca(l, lid0, t24, t16.as_ptr() as *const u8, 0u32);
			}
			let t40 = bits(&t24);
			if t40.count_ones() <= 2 {
				let t41 = words4(t27);
				let t42 = words4(t29);
				let t43 = words2(t31);
				let t44 = words2(t33);
				let t45 = words2(t34);
				let mut t46 = t40;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47: *const u8 = ((t25.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					i61293251d7a0c423(l, lid0, t47, ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, 24u32, ((t42[8 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, t43[j], t44[j], t45[j], x10.wrapping_add(j as u32));
				}
			} else {
				i19ab2297ca75ab39(l, lid0, t24, t25.as_ptr() as *const u8, 0u32, t27, 24u32, t29, t31, t33, t34, x10);
			}
		}
		let t48 = live & !t23;
		if any(&t48) {
			let t49 = ib168dc9bf30b59ac(l, lid0, t48, t11.as_ptr() as *const u8, 0u32, x13);
			let t50 = i425792c10bbc355b(l, lid0, t48, t19.as_ptr() as *const u8, 0u32, t49.as_ptr() as *const u8, 0u32, x13);
			let t51 = ix_on(t48, t13);
			let t52 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t51, 64);
			let t53 = ix_on(t48, t13);
			let t54 = ld_u64((t19.as_ptr() as *const u8) as *const u8, t53, 104);
			let t55 = ix_on(t48, t13);
			let t56 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t55, 104);
			let t57 = ix_on(t48, t13);
			let t58 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t57, 104);
			let t59 = id620926582a9821e(l, lid0, t48, t11.as_ptr() as *const u8, 0u32);
			let t60 = ix_on(t48, t13);
			let t61 = ld_u32((t59.as_ptr() as *const u8) as *const u8, t60, 216);
			let t62 = id620926582a9821e(l, lid0, t48, t11.as_ptr() as *const u8, 0u32);
			let t63 = ix_on(t48, t13);
			let t64 = ld_u32((t62.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t63, 216);
			let t65 = t61 + t64;
			let t66: R<2>;
			let t67 = bits(&t48);
			if t67.count_ones() <= 2 {
				let mut t68 = [0u32; 8];
				let mut t69 = t67;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t71 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t70);
					t68[j] = t71;
				}
				t66 = regs2(t68);
			} else {
				t66 = i85c279888c4e1613(l, lid0, t48, t16.as_ptr() as *const u8, 0u32);
			}
			let t72 = t65 * t66;
			let t73 = t0 - x15;
			ie20ee7ccc466d3cc(l, lid0, t48, t50.as_ptr() as *const u8, 0u32, t52, 32u32, t54, t56, t58, t72, t73);
		}
	}
}

/// `wv_end_rel`.
pub(super) unsafe fn i76649c5a99dbdd2d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<2> {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i42df9b8a8d868343(l, lid0, live, x2, x3, 0u32);
	x5 = (x2.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned();
	let t1 = ic9e63fa5ddec24e2(l, lid0, live, x0, x5);
	let t2: R<2>;
	if ((t1) == (0u32)) {
		t2 = splat(4294967295u32);
	} else {
		let t3 = ice037572c33bfb1c(l, lid0, live, x0, x5, x4);
		let t4 = i363b06b5ed58c25c(l, lid0, live, x0, t3);
		t2 = i2b9699e1792e407b(l, lid0, live, x1, t4);
	}
	res = t2;
	return res;
}

/// `wave_filter_count_items_n`.
#[inline]
pub(super) unsafe fn i76832db87f7c5878(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `wave_head_count_inner`.
pub(super) unsafe fn i769153cf92f47f23(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let mut x16 = Z2;
	let mut x18 = Z4;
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
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x16 = if13544873f84bf1e(l, lid0, live, x13, x14, x11, t0, (arg2 as *const u32).read_unaligned(), x15);
		let t11 = ieff45cb2eb5b3c2b(l, lid0, live, x16);
		let mut t12 = Z2;
		let t13 = live & t11;
		let t14 = live & !t11;
		{
			let t15 = splat(1610612737u32);
			t12 = bsl_r(t13, t15, t12);
		}
		{
			let t16 = Z2;
			t12 = bsl_r(t14, t16, t12);
		}
		let t17 = splat64(x11 as usize as u64);
		let t18 = splat(3u32);
		let t19 = i3440cf059c1b5924(l, lid0, live, t17, t0, t18);
		let t20 = words2(t19);
		stj_u32(live, t12, |j| (x11 as *mut u8).add(t20[j] as usize * 1));
		let t21 = splat(4294967294u32);
		let t22 = ceq_r(x16, t21);
		let t23 = live & t22;
		if any(&t23) {
			let t24: R<4>;
			let t25 = bits(&t23);
			if t25.count_ones() <= 2 {
				let mut t26 = [0u32; 16];
				let mut t27 = t25;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t29: u64 = t28 as usize as u64;
					t26[j] = t29 as u32;
					t26[8 + j] = (t29 >> 32) as u32;
				}
				t24 = regs4(t26);
			} else {
				let t30 = if760e5411abc21d8(l, lid0, t23, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t24 = splat64(t30 as usize as u64);
			}
			let t31 = i4157b3a16e0df7c5(l, lid0, t23, arg1, x12, t24, 5u32, x15, 2u32);
			let t32: R<2>;
			let t33 = bits(&t23);
			if t33.count_ones() <= 2 {
				let mut t34 = [0u32; 8];
				let mut t35 = t33;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x11, x10.wrapping_add(j as u32), 1u32);
					t34[j] = t36;
				}
				t32 = regs2(t34);
			} else {
				let t37 = splat64(x11 as usize as u64);
				let t38 = splat(1u32);
				t32 = i3440cf059c1b5924(l, lid0, t23, t37, t0, t38);
			}
			let t39 = ix_on(t23, t32);
			let t40 = ld_u32(x11 as *const u8, t39, 1);
			let t41 = splat(8u32);
			let t42 = t41 * t40;
			let t43 = splat(2u32);
			let t44 = t42 + t43;
			let t45 = splat(4u32);
			let t46 = t45 * t44;
			let t47: R<2> = lo(t46);
			let t48 = splat64(x12.wrapping_add(480usize) as usize as u64) + cat_w(t47, Z2);
			x18 = cat_w(lo(t48), hi(t48));
			let t49 = addrs_w(x18, t23);
			let t50 = i67ddc78d55bfa48b(l, lid0, t23, arg0, x13, x14, t31.as_ptr() as *const u8, 0u32, x11, x10);
			let t51: R<2> = lo(t50);
			let t52 = splat(4294967295u32);
			let t53 = t52 - t51;
			let t54 = i574d8ee121029aee(l, lid0, t23, x18, t53);
		}
		let t55 = live & !t22;
		{
			let t56 = splat(4294967293u32);
			let t57 = ceq_r(x16, t56);
			let t58 = t55 & t57;
			{
				ie156a8186161e7b1(l, lid0, t58, x12, arg5, 1u32);
			}
			let t59 = t55 & !t57;
			{
				let t60 = splat(4294967292u32);
				let t61 = ceq_r(x16, t60);
				let t62 = t59 & t61;
				{
					ie156a8186161e7b1(l, lid0, t62, x12, arg5, 4u32);
				}
			}
		}
	}
}

/// `ungiven_one`.
pub(super) unsafe fn i76ba62ef6f89f1f9(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: *const u8, x6: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x8 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(x1);
	let t2 = iota(x2);
	let t3 = ifd16ebe0544f57d1(l, lid0, live, t0, t1, t2);
	let t4 = !t3;
	let t5 = live & t4;
	{
		let t6 = Z2;
		res = bsl_r(t5, t6, res);
		live = live & !t5;
	}
	if any(&live) {
		x7 = 0u32;
		let t7: R<2>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 8];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = ib982d6185cf64269(l, lid0, splat(u32::MAX), x3);
				t9[j] = t11;
			}
			t7 = regs2(t9);
		} else {
			let t12 = ib982d6185cf64269(l, lid0, live, x3);
			t7 = splat(t12);
		}
		x8 = t7;
		let mut t13 = live;
		loop {
			let t14 = splat(x7);
			let t15 = clt_r(t14, x8);
			t13 = t13 & t15;
			if !any(&t13) { break; }
			let t16: R<2>;
			let t17 = bits(&t13);
			if t17.count_ones() <= 2 {
				let mut t18 = [0u32; 8];
				let mut t19 = t17;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), x3, x7);
					t18[j] = t20 as u32;
				}
				t16 = regs2(t18);
			} else {
				let t21 = i529b6981f76f2f69(l, lid0, t13, x3, x7);
				t16 = splat(t21 as u32);
			}
			let t22 = splat(0i32 as u32);
			let t23: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t16[r]), vreinterpretq_s32_u32(t22[r]))));
			let t24 = t13 & t23;
			let mut t25: R<2> = t23;
			if any(&t24) {
				let t26 = splat(x7);
				let t27 = i595b1e5e251a40d0(l, lid0, t24, arg0, x1, t2, x3, t26, x4);
				t25 = bsl_r(t24, t27, t25);
			}
			let t28 = t13 & t25;
			{
				let t29 = Z2;
				res = bsl_r(t28, t29, res);
				live = live & !t28;
			}
			let t30 = t13 & live;
			let t31 = x7;
			x7 = x7.wrapping_add(1u32);
			t13 = t13 & live;
		}
		if any(&live) {
			if ((x5) != (((0u64) as u64 as usize as *const u8))) {
				x9 = 0u32;
				loop {
					if !(x9 < x4) { break; }
					let t32 = splat64(arg0 as usize as u64);
					let t33 = splat(x1);
					let t34 = splat(x9);
					let t35 = ia4c7ba2e38eb0621(l, lid0, live, t32, t33, t2, t34);
					let t36 = bits(&live);
					if t36.count_ones() <= 2 {
						let t37 = words2(x6);
						let t38 = words4(t35);
						let mut t39 = t36;
						while t39 != 0 {
							let j = t39.trailing_zeros() as usize;
							t39 &= t39 - 1;
							ia8276a87e970ddf6(l, lid0, splat(u32::MAX), x5, t37[j], x9, ((t38[8 + j] as u64) << 32 | t38[j] as u64) as i64);
						}
					} else {
						let t40 = splat64(x5 as usize as u64);
						let t41 = splat(x9);
						i7c9459bd73b0d288(l, lid0, live, t40, x6, t41, t35);
					}
					let t42 = x9;
					x9 = x9.wrapping_add(1u32);
				}
				let t43 = splat64(x5 as usize as u64);
				let t44 = splat((-1i32) as u32);
				ifdb3816370b19eb4(l, lid0, live, t43, x6, t44);
			}
			let t45 = splat(1u32);
			res = bsl_r(live, t45, res);
			live = live & !live;
		}
	}
	res
}

/// `ix_entry`.
#[inline]
pub(super) unsafe fn i7742afe5b101574c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
    let a0: u32 = (x1.wrapping_add(216usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie0ed307f4b175115(l, lid0, live, x0, a0.wrapping_add(112u32), 8u32);
	res = t0.wrapping_add(x2.wrapping_mul(120u32));
	return res;
}

/// `atoms_place`.
pub(super) unsafe fn i77a37cc8c881b22a(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u64) {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = splat(u32::MAX);
	x3 = ib161abb0e61ee47a(l, lid0, splat(u32::MAX), x0, 80u32, 8u32);
	x4 = i0770a6795668aa05(l, lid0, splat(u32::MAX), x0, 48u32);
	x5 = (x2 as u32) & x4;
	loop {
		if !(((x0 as *const *const u8).read_unaligned().wrapping_add((x3.wrapping_add(8u32.wrapping_mul(x5)) as u64) as usize) as *const u32).read_unaligned() != 0u32) { break; }
		x5 = x5.wrapping_add(1u32) & x4;
	}
	((x0 as *const *const u8).read_unaligned().wrapping_add((x3.wrapping_add(8u32.wrapping_mul(x5)).wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x2.wrapping_shr(32u64 as u32) as u32);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x3.wrapping_add(8u32.wrapping_mul(x5)) as u64) as usize) as *mut u32).write_unaligned(x1.wrapping_add(1u32));
}

/// `wv_held_in`.
pub(super) unsafe fn i77cec205a14144cb(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x4, t0);
	let t2 = live & t1;
	{
		res = bsl_r(t2, t0, res);
		live = live & !t2;
	}
	if any(&live) {
		let t3: R<2>;
		let t4 = bits(&live);
		if t4.count_ones() <= 2 {
			let t5 = words2(x2);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i13babbf6d7dbc257(l, lid0, splat(u32::MAX), x1, t5[j]);
				t6[j] = t8;
			}
			t3 = regs2(t6);
		} else {
			t3 = i398b978bd722342d(l, lid0, live, x1, x2);
		}
		let t9 = i886022cadc64afd3(l, lid0, live, arg0, x4, x1, t3, x3);
		let t10 = i840139ea1bf638e4(l, lid0, live, t9.as_ptr() as *const u8, 0u32);
		res = bsl_r(live, t10, res);
		live = live & !live;
	}
	res
}

/// `umax`.
#[inline]
pub(super) unsafe fn i77d0fa05e70b412e(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) > (x1)) {
		t0 = x0;
	} else {
		t0 = x1;
	}
	res = t0;
	return res;
}

/// `enc_b`.
pub(super) unsafe fn i780c3bd4a31f0a6c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: bool) -> i64 {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	let mut t0: bool = x3;
	if t0 {
		t0 = a0 == 0u32;
	}
	let t1: i64;
	if t0 {
		t1 = i4cdf67f8d663fc61(l, lid0, live, x0, a1.wrapping_add(x2), 0u32);
	} else {
		t1 = 0i64;
	}
	res = t1;
	return res;
}

/// `st_side`.
pub(super) unsafe fn i781c451ddbdf025e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5: R<2> = R(core::array::from_fn(|r| vshlq_u32(t4[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t6 = splat(255u32);
	res = t5 & t6;
	return res;
}

/// `atom_hash`.
pub(super) unsafe fn i783b7f0ee032e565(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> R<4> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5] = [Z2; 3];
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	x3 = splat(a0);
	x6 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = i7f1a38ec8da207b9(l, lid0, t1, x0, &mut x3, &mut x4);
		x5 = t2;
		let t3 = Z2;
		let t4 = cne_r(t2, t3);
		let t5 = splat(4294967295u32);
		let t6 = cne_r(x5, t5);
		let t7 = t4 & t6;
		t1 = t1 & t7;
		if !any(&t1) { break; }
		x7 = 0u32;
		loop {
			let t8 = splat(x7);
			let t9 = clt_r(t8, x5);
			let t10 = t9 & t1;
			if !any(&t10) { break; }
			let t11: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))));
			let t12 = splat(255u32);
			let t13 = t11 & t12;
			let t14: R<2> = lo(t13);
			let t15 = shl64(cat_w(t14, Z2), (8u32.wrapping_mul(x6.checked_rem(8u32).unwrap_or(0)) as u64) as u32);
			let t16 = x2 | t15;
			x2 = bsl_w(t1, t16, x2);
			if (((x6).checked_rem(8u32).unwrap_or(0)) == (7u32)) {
				let t17: R<4>;
				let t18 = bits(&t1);
				if t18.count_ones() <= 2 {
					let t19 = words4(x1);
					let t20 = words4(x2);
					let mut t21 = [0u32; 16];
					let mut t22 = t18;
					while t22 != 0 {
						let j = t22.trailing_zeros() as usize;
						t22 &= t22 - 1;
						let t23 = i7d91501c8582fa84(l, lid0, splat(u32::MAX), (t19[8 + j] as u64) << 32 | t19[j] as u64, (t20[8 + j] as u64) << 32 | t20[j] as u64);
						let t24: u64 = t23;
						t21[j] = t24 as u32;
						t21[8 + j] = (t24 >> 32) as u32;
					}
					t17 = regs4(t21);
				} else {
					t17 = i0a4e63736ece0b4f(l, lid0, t1, x1, x2);
				}
				x1 = bsl_w(t1, t17, x1);
				x2 = bsl_w(t1, t0, x2);
			}
			let t25 = x7;
			x7 = x7.wrapping_add(1u32);
			let t26 = x6;
			x6 = x6.wrapping_add(1u32);
		}
	}
	if (((x6).checked_rem(8u32).unwrap_or(0)) != (0u32)) {
		x1 = i0a4e63736ece0b4f(l, lid0, live, x1, x2);
	}
	let t27 = splat64(x6 as u64);
	res = i0a4e63736ece0b4f(l, lid0, live, x1, t27);
	return res;
}

/// `chunk_rows`.
#[inline]
pub(super) unsafe fn i7854d5b16008f027(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vdupq_n_s32(-2))));
	let t1 = x1 + t0;
	let t2 = splat(2u32);
	let t3 = t1 - t2;
	let t4: R<2> = lo(t3);
	res = shlv64(splat64(1u64), t4);
	return res;
}

/// `clif_rel_group_row`.
pub(super) unsafe fn i78caf5aac05a73b4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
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
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = (x0.wrapping_add((x4.wrapping_add(112u32) as u64) as usize) as *const u32).read_unaligned();
	x8 = (x7 as i32) as u32;
	x9 = x4.wrapping_add(112u32);
	x10 = x9 & (18446744073709551608u64 as u32);
	x11 = x8.wrapping_mul(8u32);
	x12 = x10.wrapping_add(x11);
	x13 = x5;
	x14 = x13.wrapping_mul(120u32);
	x15 = x12.wrapping_add(x14);
	x16 = (x0.wrapping_add((x15.wrapping_add(40u32) as u64) as usize) as *const u32).read_unaligned();
	x17 = (x16 as i32) as u32;
	x18 = x15.wrapping_add(40u32);
	x19 = x18 & (18446744073709551612u64 as u32);
	x20 = x17.wrapping_mul(4u32);
	x21 = x19.wrapping_add(x20);
	x22 = x6;
	x23 = x22.wrapping_mul(4u32);
	x24 = x21.wrapping_add(x23);
	x25 = (x0.wrapping_add((x24 as u64) as usize) as *const u32).read_unaligned();
	res = x25;
	return res;
}

/// `fx_inputs`.
pub(super) unsafe fn i794d36bde36f8a6e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t1, 88);
	let t3 = splat(1u32);
	let t4 = cle_r(t2, t3);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t5, 88);
	let t7 = splat(2u32);
	let t8 = ceq_r(t6, t7);
	res = t4 | t8;
	return res;
}

/// `ch_counted`.
pub(super) unsafe fn i798d0bea175c5416(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: bool = false;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	let t0 = i3a357f98df726ba0(l, lid0, live, x0, x3);
	if !(t0) {
		res = 0i32 != 0;
		return res;
	}
	x4 = 0i32 != 0;
	x5 = 0u32;
	't1: loop {
		if !(x5 < x1) { break; }
		't2: {
			let t3 = i3a357f98df726ba0(l, lid0, live, x0, x5);
			let mut t4: bool = !t3;
			if !t4 {
				let t5 = i11e4c49613bc6079(l, lid0, live, x0, x2, x5);
				let t6 = i11e4c49613bc6079(l, lid0, live, x0, x2, x3);
				t4 = t5 != t6;
			}
			if t4 {
				break 't2;
			}
			let t7 = id3090f9738a4a3e7(l, lid0, live, x0, x5);
			if ((((t7) & (2u32))) != (0u32)) {
				res = 0i32 != 0;
				return res;
			}
			let t8 = id3090f9738a4a3e7(l, lid0, live, x0, x5);
			if ((((t8) & (1u32))) != (0u32)) {
				x4 = 1i32 != 0;
			}
		}
		let t9 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `consolidate_passes_more`.
pub(super) unsafe fn i79ce103420aa762f(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i967e50dd4d3dab34(l, lid0, splat(u32::MAX), arg0, x1, x2, 1i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t1, x6_36);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0ae9de9c8bf4cb17(l, lid0, x7_0, 12u32, x6_36);
	return res;
}

/// `ic_words`.
pub(super) unsafe fn i7a07396f215cbf07(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0: R<2> = lo(x1);
	let t1 = x0 * cat_w(t0, Z2);
	let t2 = t1 + splat64(63u64);
	let t3 = splat(64u32);
	let (mut t4xl, mut t4xh, mut t4yl, mut t4yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	vst1q_u32(t4xl.as_mut_ptr().add(0), t2[0]); vst1q_u32(t4xh.as_mut_ptr().add(0), t2[2]); vst1q_u32(t4yl.as_mut_ptr().add(0), t3[0]); vst1q_u32(t4yh.as_mut_ptr().add(0), Z);
	vst1q_u32(t4xl.as_mut_ptr().add(4), t2[1]); vst1q_u32(t4xh.as_mut_ptr().add(4), t2[3]); vst1q_u32(t4yl.as_mut_ptr().add(4), t3[1]); vst1q_u32(t4yh.as_mut_ptr().add(4), Z);
	for j in 0..8 { let q = (((t4xh[j] as u64) << 32 | t4xl[j] as u64) as u64).checked_div(((t4yh[j] as u64) << 32 | t4yl[j] as u64) as u64).unwrap_or(0) as u64; t4xl[j] = q as u32; t4xh[j] = (q >> 32) as u32; }
	let t5: R<2> = R([vld1q_u32(t4xl.as_ptr().add(0)), vld1q_u32(t4xl.as_ptr().add(4))]);
	let t6: R<2> = R([vld1q_u32(t4xh.as_ptr().add(0)), vld1q_u32(t4xh.as_ptr().add(4))]);
	let t7 = cat_w(t5, t6);
	res = t7 + splat64(1u64);
	return res;
}

/// `wave_seed_open_items_n`.
#[inline]
pub(super) unsafe fn i7a6ea09ec350b933(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `text_char`.
pub(super) unsafe fn i7a843731b7f7d17b(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 < 55296u32;
	if !t0 {
		let mut t1: bool = x0 >= 57344u32;
		if t1 {
			t1 = x0 <= 1114111u32;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `kill_less`.
pub(super) unsafe fn i7abf894af2b501d6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> bool {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = (a0.wrapping_add((a1.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	x4 = (a0.wrapping_add((a1.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned();
	if ((x3) != (x4)) {
		res = x3 < x4;
		return res;
	}
	x5 = (a0.wrapping_add((a2.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	x6 = (a0.wrapping_add((a2.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned();
	if ((x5) != (x6)) {
		res = x5 < x6;
		return res;
	}
	res = x1 < x2;
	return res;
}

/// `wv_same`.
pub(super) unsafe fn i7bcbb47cc2129310(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9: R<2>, x10: R<2>, x11: u32, x12: u32) -> R<2> {
	let mut x15: u32 = 0;
	let [mut x13, mut x14] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z2;
	let t2 = i3440cf059c1b5924(l, lid0, live, t0, x10, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = splat64(x1 as usize as u64);
	let t6 = splat(x11);
	x13 = i72803df6c5acb82f(l, lid0, live, t5, t4, t6);
	let t7 = i7c63572b443c778e(l, lid0, live, x1, x4, x6, x10, x11, x12);
	let t8 = ceq_r(t7, x9);
	let t9 = live & t8;
	let mut t10: R<2> = t8;
	if any(&t9) {
		let t11: R<2>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let t13 = words2(x13);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x1, t13[j]);
				t14[j] = t16;
			}
			t11 = regs2(t14);
		} else {
			let t17 = splat64(x1 as usize as u64);
			t11 = icbe997ebadc373c4(l, lid0, t9, t17, x13);
		}
		let t18: R<2>;
		let t19 = bits(&t9);
		if t19.count_ones() <= 2 {
			let t20 = words2(x8);
			let mut t21 = [0u32; 8];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x1, t20[j]);
				t21[j] = t23;
			}
			t18 = regs2(t21);
		} else {
			let t24 = splat64(x1 as usize as u64);
			t18 = icbe997ebadc373c4(l, lid0, t9, t24, x8);
		}
		let t25 = ceq_r(t11, t18);
		t10 = bsl_r(t9, t25, t10);
	}
	x14 = t10;
	x15 = 0u32;
	let mut t26 = live;
	loop {
		let t27: R<2>;
		let t28 = bits(&t26);
		if t28.count_ones() <= 2 {
			let t29 = words2(x8);
			let mut t30 = [0u32; 8];
			let mut t31 = t28;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x1, t29[j]);
				t30[j] = t32;
			}
			t27 = regs2(t30);
		} else {
			let t33 = splat64(x1 as usize as u64);
			t27 = icbe997ebadc373c4(l, lid0, t26, t33, x8);
		}
		let t34 = splat(x15);
		let t35 = clt_r(t34, t27);
		let t36 = t35 & x14;
		t26 = t26 & t36;
		if !any(&t26) { break; }
		let t37 = i7583385cbac86f7f(l, lid0, t26, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x15);
		let t38 = i7583385cbac86f7f(l, lid0, t26, arg0, x1, x2, x3, x4, x5, x6, x10, x13, x15);
		let t39 = eq64(t37, t38);
		x14 = bsl_r(t26, t39, x14);
		let t40 = t26 & live;
		let t41 = x15;
		x15 = x15.wrapping_add(1u32);
	}
	res = x14;
	return res;
}

/// `rr_next`.
pub(super) unsafe fn i7bd3ed22fae52435(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i9996e38d7b608f9f(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x2);
	let t0 = i9996e38d7b608f9f(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
	let t1 = clt_r(x3, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		t2 = bsl_r(t3, x3, t2);
	}
	{
		let t5 = splat(4294967295u32);
		t2 = bsl_r(t4, t5, t2);
	}
	res = t2;
	return res;
}

/// `wv_below`.
pub(super) unsafe fn i7bd63c3f12c00107(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(40usize).wrapping_add(40usize) as *const u32).read_unaligned();
	let mut live = k;
	if !any(&live) { return; }
	let mut t0: bool = x3 != 4294967295u32;
	if t0 {
		t0 = i18605706a9b4bec2(l, lid0, live, x0.wrapping_add(40usize));
	}
	if t0 {
		let t1 = i4e5e03d51a50f3d7(l, lid0, live, a0, x2, 1u32);
		i34024716c6c96717(l, lid0, live, x1, t1.wrapping_sub(1u32), (a1 as i64).wrapping_add(1i64));
	}
}

/// `k0_doc`.
pub(super) unsafe fn i7bfe21ca43a09ecd(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<2>) -> [[u8; 168]; 8] {
	let mut live = k;
	let mut res: [[u8; 168]; 8] = [[0u8; 168]; 8];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x3;
	let t2 = splat(1u32);
	let t3 = t1 + t2;
	let t4 = t0 * t3;
	let t5 = splat(352u32);
	let t6 = t5 + t4;
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x1 as *const u8, t7, 1);
	let t9: R<2> = lo(t8);
	let t10 = splat64(arg0 as usize as u64);
	let t11 = i09ae6b003498f218(l, lid0, live, t10, t9);
	let t12 = t0 * x3;
	let t13 = splat(4u32);
	let t14 = t12 + t13;
	let t15 = t0 * t14;
	let t16 = t5 + t15;
	let t17 = ix_on(live, t16);
	let t18 = ld_u64(x1 as *const u8, t17, 1);
	let t19 = t0 * x3;
	let t20 = splat(2u32);
	let t21 = t19 + t20;
	let t22 = t0 * t21;
	let t23 = t5 + t22;
	let t24 = ix_on(live, t23);
	let t25 = ld_u64(x1 as *const u8, t24, 1);
	let t26: R<2> = lo(t25);
	let t27 = splat64(arg0 as usize as u64);
	let t28 = i09ae6b003498f218(l, lid0, live, t27, t26);
	let t29 = t0 * x3;
	let t30 = splat(6u32);
	let t31 = t29 + t30;
	let t32 = t0 * t31;
	let t33 = t5 + t32;
	let t34 = ix_on(live, t33);
	let t35 = ld_u64(x1 as *const u8, t34, 1);
	let t36 = t0 * x3;
	let t37 = splat(7u32);
	let t38 = t36 + t37;
	let t39 = t0 * t38;
	let t40 = t5 + t39;
	let t41 = ix_on(live, t40);
	let t42 = ld_u64(x1 as *const u8, t41, 1);
	let t43 = t0 * x3;
	let t44 = splat(3u32);
	let t45 = t43 + t44;
	let t46 = t0 * t45;
	let t47 = t5 + t46;
	let t48 = ix_on(live, t47);
	let t49 = ld_u64(x1 as *const u8, t48, 1);
	let t50: R<2> = lo(t49);
	let t51 = splat64(arg0 as usize as u64);
	let t52 = i09ae6b003498f218(l, lid0, live, t51, t50);
	let t53 = icf228d49ee844fbc(l, lid0, live, t11, t18, t28, t35, t42, t52, x2);
	for j in 0..8 { { res[j] = (((t53.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `cache_hash`.
pub(super) unsafe fn i7c18cd262a36a9ac(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32, x2: &mut [R<2>; 4]) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		let t0 = (x4 as u64).wrapping_mul(4u64) as usize / 4;
		let t1: R<2> = lo((*x2)[t0]);
		let t2 = shl64(cat_w(t1, Z2), (16u32.wrapping_mul(x4) as u64) as u32);
		x3 = x3 | t2;
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t4: u64 = (x1 as u64).wrapping_shl(40u64 as u32);
	let t5 = splat(t4 as u32);
	let t6 = splat((t4 >> 32) as u32);
	let t7 = x0 ^ t5;
	let t8 = cat_w(t7, lo(t6));
	x5 = t8 * splat64(11400714819323198485u64);
	let t9 = x3 * splat64(14029467366897019727u64);
	x5 = x5 ^ t9;
	let t10 = shr64(x5, 29u64 as u32);
	x5 = x5 ^ t10;
	let t11 = shr64(x5, 32u64 as u32);
	res = lo(t11);
	return res;
}

/// `fx_own`.
pub(super) unsafe fn i7c39b2c8a27be3d3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
    let a0: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = i4e5e03d51a50f3d7(l, lid0, live, x0, x2, 4u32);
	let mut t0: bool = x3 != 4294967295u32;
	if t0 {
		t0 = x3.checked_div(8u32).unwrap_or(0) == a0;
	}
	let t1: u32;
	if t0 {
		t1 = x3.checked_rem(8u32).unwrap_or(0);
	} else {
		t1 = 4294967295u32;
	}
	res = t1;
	return res;
}

/// `wv_port`.
pub(super) unsafe fn i7c63572b443c778e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<2>, x4: u32, x5: u32) -> R<2> {
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = if13544873f84bf1e(l, lid0, live, x0, x1, x2, x3, x4, x5);
	let t0 = splat64(x2 as usize as u64);
	let t1 = splat(2u32);
	let t2 = i3440cf059c1b5924(l, lid0, live, t0, x3, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x2 as *const u8, t3, 1);
	let t5 = splat(0i32 as u32);
	let t6: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t4[r]), vreinterpretq_s32_u32(t5[r]))));
	let t7 = live & t6;
	let mut t8: R<2> = t6;
	if any(&t7) {
		let t9: R<2>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = words2(x3);
			let mut t12 = [0u32; 8];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4f49256f8d20c8e1(l, lid0, splat(u32::MAX), x0, x1, x2, t11[j], x4);
				t12[j] = vgetq_lane_u32::<0>(t14[0]);
			}
			t9 = regs2(t12);
		} else {
			t9 = i37d536e85cd75f23(l, lid0, t7, x0, x1, x2, x3, x4);
		}
		let t15 = splat(4294967295u32);
		let t16 = ceq_r(t9, t15);
		t8 = bsl_r(t7, t16, t8);
	}
	x7 = t8;
	let mut t17 = Z2;
	let t18 = live & x7;
	let t19 = live & !x7;
	{
		let t20 = splat(2147483648u32);
		t17 = bsl_r(t18, t20, t17);
	}
	{
		let t21 = Z2;
		t17 = bsl_r(t19, t21, t17);
	}
	res = x6 | t17;
	return res;
}

/// `runs_set`.
pub(super) unsafe fn i7c9459bd73b0d288(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<4>) {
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
	let t13 = live & t12;
	{
		let t14 = t0 * x1;
		let t15: R<2> = lo(t14);
		let t16 = x4 + cat_w(t15, Z2);
		let t17 = x0 + t16;
		sta_u64(t17, t13, x3);
	}
	let t18 = live & !t12;
	{
		let t19: R<2> = lo(x3);
		let t20 = splat(4u32);
		let t21 = t20 * x1;
		let t22: R<2> = lo(t21);
		let t23 = x4 + cat_w(t22, Z2);
		let t24 = x0 + t23;
		sta_u32(t24, t18, t19);
	}
}

/// `runs_slot`.
pub(super) unsafe fn i7cb0a6d71b7d99ed(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(608u64);
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3 = t2 * x1;
	let t4: R<2> = lo(t3);
	let t5 = t1 + cat_w(t4, Z2);
	let t6 = x0 + t5;
	res = lda_u32(t6, live);
	return res;
}

/// `merge_pscan_items_inner`.
pub(super) unsafe fn i7cd17890880044a3(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ib524275ae95af594(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib524275ae95af594(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `replace_rows_replace_items_inner`.
pub(super) unsafe fn i7ce48ce2a0293cc6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i0f7d46afe00846ee(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i0f7d46afe00846ee(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `sk_label_add`.
pub(super) unsafe fn i7d46a77c76a00f34(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: u64) -> R<2> {
	let mut x3 = Z2;
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ica40f2af5d38ade3(l, lid0, live, x1);
	let t1 = !t0;
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let mut t4 = splat(if (x0.wrapping_add(56usize) as *const u64).read_unaligned() >= 1024u64 { u32::MAX } else { 0 });
		if ((((x0.wrapping_add(56usize) as *const u64).read_unaligned()) >= (1024u64))) {
			let t5: R<2>;
			let t6 = bits(&live);
			if t6.count_ones() <= 2 {
				let t7 = words4(x1);
				let mut t8 = [0u32; 8];
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = if1e07663626b592f(l, lid0, splat(u32::MAX), x0, ((t7[8 + j] as u64) << 32 | t7[j] as u64) as i64);
					t8[j] = t10;
				}
				t5 = regs2(t8);
			} else {
				t5 = i286f656df1121ce3(l, lid0, live, x0, x1);
			}
			let t11 = ix_on(live, t5);
			let t12 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t11, 16);
			t4 = eq64(t12, splat64((-1i64) as u64));
		}
		let t13 = live & t4;
		{
			let t14 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t13, t14, res);
			live = live & !t13;
		}
		if any(&live) {
			let t15 = bits(&live);
			if t15.count_ones() <= 2 {
				let mut t16 = t15;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					icb9bd5c53a915464(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				icb9bd5c53a915464(l, lid0, live, x0);
			}
			let t17: R<2>;
			let t18 = bits(&live);
			if t18.count_ones() <= 2 {
				let t19 = words4(x1);
				let mut t20 = [0u32; 8];
				let mut t21 = t18;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					let t22 = if1e07663626b592f(l, lid0, splat(u32::MAX), x0, ((t19[8 + j] as u64) << 32 | t19[j] as u64) as i64);
					t20[j] = t22;
				}
				t17 = regs2(t20);
			} else {
				t17 = i286f656df1121ce3(l, lid0, live, x0, x1);
			}
			x3 = t17;
			let t23 = ix_on(live, x3);
			let t24 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t23, 16);
			let t25 = eq64(t24, splat64((-1i64) as u64));
			let t26 = live & t25;
			{
				let t27 = words2(x3);
				stj_u64(t26, x1, |j| (x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut u8).add(t27[j] as usize * 16));
				let t28 = splat64(0i64 as u64);
				let t29 = words2(x3);
				stj_u64(t26, t28, |j| (x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u8).add(t29[j] as usize * 16));
				let t30 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
				if any(&t26) { (x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64)); }
			}
			let t31 = live & !t25;
			if any(&t31) {
				let t32 = ix_on(t31, x3);
				let t33 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t32, 16);
				let t34 = eq64(t33, splat64(0i64 as u64));
				let t35 = t31 & t34;
				{
					let t36 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
					if any(&t35) { (x0.wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add(72usize) as *const u64).read_unaligned().wrapping_sub(1u64)); }
				}
			}
			let t37 = ix_on(live, x3);
			x4 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t37, 16);
			let t38 = splat64(2u64) * x4;
			let t39 = t38 * splat64(x2);
			let t40 = t39 + splat64(x2.wrapping_mul(x2));
			let t41 = splat64((x0.wrapping_add(64usize) as *const u64).read_unaligned()) + t40;
			let t42 = words4(t41);
			let t43 = bits(&live);
			if t43 != 0 { let j = 31 - t43.leading_zeros() as usize; (x0.wrapping_add(64usize) as *mut u64).write_unaligned((t42[8 + j] as u64) << 32 | t42[j] as u64); }
			let t44 = ix_on(live, x3);
			let t45 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t44, 16);
			let t46 = t45 + splat64((x2 as i64) as u64);
			let t47 = words2(x3);
			stj_u64(live, t46, |j| (x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u8).add(t47[j] as usize * 16));
			let t48 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t48, res);
			live = live & !live;
		}
	}
	res
}

/// `wv_add64`.
pub(super) unsafe fn i7d58d311ce219c5e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<2>) {
	let mut x3 = Z2;
	let mut live = k;
	let t0 = x0 + splat64(x1 as u64);
	x3 = i1e5b5188ef48fa5e(l, lid0, live, t0, x2);
	let t1 = x3 + x2;
	let t2 = clt_r(t1, x3);
	let t3 = live & t2;
	{
		let t4 = x0 + splat64(x1 as u64);
		let t5 = t4 + splat64(4u64);
		let t6 = splat(1u32);
		let t7 = i1e5b5188ef48fa5e(l, lid0, t3, t5, t6);
	}
}

/// `k0_pass_place_items_n`.
pub(super) unsafe fn i7d6847bffe6158c0(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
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
	let t0: u32;
	if (((x6.wrapping_add(320usize) as *const u64).read_unaligned()) != (18446744073709551615u64)) {
		t0 = 0u32;
	} else {
		t0 = i1bb0b02f9dad0f9f(l, lid0, live, x6, x9);
	}
	res = t0;
	return res;
}

/// `sk_ranks_begin`.
pub(super) unsafe fn i7d8b1704d682291d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = 0u32;
	loop {
		if !(x1 < 8192u32) { break; }
		(x0.wrapping_add(51536usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
	}
}

/// `atom_mix`.
#[inline]
pub(super) unsafe fn i7d91501c8582fa84(l: &Launch, lid0: u32, k: R<2>, mut x0: u64, x1: u64) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	x0 = (x0 ^ x1).wrapping_mul(11400714819323198485u64);
	res = x0 ^ x0.wrapping_shr(29u64 as u32);
	return res;
}

/// `k0_pass_header_items_n`.
#[inline]
pub(super) unsafe fn i7d95f306e190d22a(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `k0_nodes`.
#[inline]
pub(super) unsafe fn i7e1e5d25ad7f6620(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(2u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t1 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t0);
	let t2: *const u8 = t1.wrapping_add((x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(6u32))) as u64) as usize) as *const u64).read_unaligned() as usize);
	res = i020a41f1fc91f3cf(l, lid0, splat(u32::MAX), t2, 24u64);
	return res;
}

/// `i128_lt`.
pub(super) unsafe fn i7e223387545d92bf(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> bool {
    let a0: i64 = (x0.wrapping_add(8usize) as *const i64).read_unaligned();
    let a1: i64 = (x1.wrapping_add(8usize) as *const i64).read_unaligned();
    let a2: u64 = (x0 as *const u64).read_unaligned();
    let a3: u64 = (x1 as *const u64).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = a0 < a1;
	if !t0 {
		let mut t1: bool = a0 == a1;
		if t1 {
			t1 = a2 < a3;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `i128_sub`.
pub(super) unsafe fn i7e40a0e4af61aa62(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 16]; 8] {
	let [mut x2_0, mut x2_8] = [Z4; 2];
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 16);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b as *const u8, t4, 16);
	x2_0 = t2 - t5;
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t6, 16);
	let t8 = ix_on(live, t3);
	let t9 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t8, 16);
	let t10 = t7 - t9;
	let t11 = ix_on(live, t0);
	let t12 = ld_u64(x0b as *const u8, t11, 16);
	let t13 = ix_on(live, t3);
	let t14 = ld_u64(x1b as *const u8, t13, 16);
	let t15 = lt64(t12, t14);
	let mut t16 = Z2;
	let t17 = live & t15;
	let t18 = live & !t15;
	{
		let t19 = splat(1u32);
		t16 = bsl_r(t17, t19, t16);
	}
	{
		let t20 = Z2;
		t16 = bsl_r(t18, t20, t16);
	}
	let t21: R<2> = lo(t16);
	x2_8 = t10 - cat_w(t21, Z2);
	let mut t22 = [[0u8; 16]; 8];
	let t23 = words4(x2_0);
	let t24 = words4(x2_8);
	for j in 0..8 { (t22[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t23[8 + j] as u64) << 32 | t23[j] as u64); (t22[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t24[8 + j] as u64) << 32 | t24[j] as u64) as i64); }
	for j in 0..8 { { res[j] = (((t22.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `choice_bytes`.
pub(super) unsafe fn i7e41c95dae8e91a7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u64 {
    let a0: u32 = (x0 as *const u32).read_unaligned();
    let a1: u64 = (x0.wrapping_add(48usize) as *const u64).read_unaligned();
    let a2: u64 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	let t0: u64;
	if ((a0) == (0u32)) {
		t0 = 0u64;
	} else {
		t0 = 8u64.wrapping_mul(a1.wrapping_add(a2));
	}
	res = t0;
	return res;
}

/// `key_cols`.
pub(super) unsafe fn i7e57535812a06708(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut x3: u32 = 0;
	let mut x2 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x2 = splat64(0u64);
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = words4(x0);
				let mut x0_j: *const u8 = ((t3[8 + j] as u64) << 32 | t3[j] as u64) as usize as *const u8;
				let t4 = words2(x1);
				let mut x1_j: u32 = t4[j];
				let t5 = words4(x2);
				let mut x2_j: u64 = (t5[8 + j] as u64) << 32 | t5[j] as u64;
				let mut x3_j: u32 = x3;
				loop {
					if !(x3_j < x1_j) { break; }
					x2_j = x2_j | ((x0_j.wrapping_add((48u32.wrapping_add(x3_j) as u64) as usize) as *const u8).read_unaligned() as u64).wrapping_shl((4u32.wrapping_mul(x3_j) as u64) as u32);
					let t6 = x3_j;
					x3_j = x3_j.wrapping_add(1u32);
				}
				let mut t7 = words4(x2);
				t7[j] = x2_j as u32;
				t7[8 + j] = (x2_j as u64 >> 32) as u32;
				x2 = regs4(t7);
			}
			break;
		}
		let t8 = splat(x3);
		let t9 = clt_r(t8, x1);
		t0 = t0 & t9;
		if !any(&t0) { break; }
		let t10 = x0 + splat64(48u32.wrapping_add(x3) as u64);
		let t11 = lda_u8(t10, t0);
		let t12: R<2> = lo(t11);
		let t13 = shl64(cat_w(t12, Z2), (4u32.wrapping_mul(x3) as u64) as u32);
		let t14 = x2 | t13;
		x2 = bsl_w(t0, t14, x2);
		let t15 = t0 & live;
		let t16 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = x2;
	return res;
}

