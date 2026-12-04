//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `phase_ixmarks`.
pub(super) unsafe fn i7f9190b12deeb220(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<2>, x4: u32) {
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x11, mut x12, mut x13] = [Z2; 8];
	let mut x9 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 312);
	let t3 = iota(x4);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t4x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t4x.as_ptr().add(0)), vld1q_u32(t4x.as_ptr().add(4))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t5, 312);
	let mut t7x = [0u32; 8];
	let mut t7y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t7x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(4 * r), t6[r]); }
	for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_rem(t7y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t7x.as_ptr().add(0)), vld1q_u32(t7x.as_ptr().add(4))]);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x2b as *const u8, t8, 312);
	let t10 = cge_r(x5, t9);
	let t11 = live & t10;
	{
		live = live & !t11;
	}
	if any(&live) {
		x7 = i2363d4b5ee35b12f(l, lid0, live, x0, x2b, x2i, x5);
		let t12 = i102e6ccedea24673(l, lid0, live, x0, x2b, x2i, x5);
		let t13 = live & t12;
		{
			live = live & !t13;
		}
		if any(&live) {
			let t14 = iota(x1i);
			let t15 = ix_on(live, t14);
			let t16 = ld_u64(x1b as *const u8, t15, 104);
			let t17: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t18 = x3 + t17;
			let t19: R<2> = lo(t18);
			let t20 = t16 + cat_w(t19, Z2);
			x8 = lda_u32(t20, live);
			let t21 = ix_on(live, t14);
			let t22 = ld_u64(x1b as *const u8, t21, 104);
			let t23 = ix_on(live, t14);
			let t24 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t23, 104);
			let t25 = splat(8u32);
			let t26 = t25 * x8;
			let t27 = t24 + t26;
			let t28: R<2> = lo(t27);
			let t29 = t22 + cat_w(t28, Z2);
			x9 = lda_u64(t29, live);
			let t30 = splat(32u32);
			let t31 = x7 + t30;
			let t32 = splat64(x0 as usize as u64);
			let t33 = i1c43e472eaa43ec5(l, lid0, live, t32, t31, 4u32);
			let t34: R<2> = lo(x9);
			let t35 = ix_on(live, t0);
			let t36 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t35, 312);
			let t37 = splat(1u32);
			let t38 = t36 - t37;
			let t39 = t34 & t38;
			let t40 = splat(4u32);
			let t41 = t40 * t39;
			let t42 = t33 + t41;
			let t43 = ix_on(live, t42);
			x10 = ld_u32(x0 as *const u8, t43, 1);
			let t44 = shr64(x9, 32u64 as u32);
			let t45: R<2> = lo(t44);
			let t46 = splat(!1u32);
			x11 = t45 & t46;
			x12 = x6;
			let mut t47 = live;
			let mut t48 = Z2;
			loop {
				let t49 = cgt_r(x12, x10);
				let t50 = x12 + t25;
				let t51 = cgt_r(t50, x6);
				let t52 = t49 & t51;
				t47 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t47[r], t48[r]), t52[r])));
				if !any(&t47) { break; }
				let mut t53 = Z2;
				let t54 = ix_on(t47, t14);
				let t55 = ld_u64(x1b as *const u8, t54, 104);
				let t56 = ix_on(t47, t0);
				let t57 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t56, 312);
				let t58 = x5 * t57;
				let t59 = t58 + x12;
				let t60 = t59 - t37;
				let t61 = t40 * t60;
				let t62 = x3 + t61;
				let t63: R<2> = lo(t62);
				let t64 = t55 + cat_w(t63, Z2);
				x13 = lda_u32(t64, t47);
				let t65 = ix_on(t47, t14);
				let t66 = ld_u64(x1b as *const u8, t65, 104);
				let t67 = ix_on(t47, t14);
				let t68 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t67, 104);
				let t69 = t25 * x13;
				let t70 = t68 + t69;
				let t71: R<2> = lo(t70);
				let t72 = t66 + cat_w(t71, Z2);
				let t73 = lda_u64(t72, t47);
				let t74 = shr64(t73, 32u64 as u32);
				let t75: R<2> = lo(t74);
				let t76 = splat(!1u32);
				let t77 = t75 & t76;
				let t78 = cne_r(t77, x11);
				let t79 = t47 & t78;
				if any(&t79) {
					t53 = t53 | t79;
				}
				let t80: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t47[r], live[r]), t48[r]), t53[r])));
				if any(&t80) {
					let t81 = ix_on(t80, t0);
					let t82 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t81, 312);
					let mut t83x = [0u32; 8];
					let mut t83y = [0u32; 8];
					for r in 0..2 { vst1q_u32(t83x.as_mut_ptr().add(4 * r), x13[r]); vst1q_u32(t83y.as_mut_ptr().add(4 * r), t82[r]); }
					for j in 0..8 { t83x[j] = (t83x[j] as u32).checked_rem(t83y[j] as u32).unwrap_or(0) as u32; }
					let t84: R<2> = R([vld1q_u32(t83x.as_ptr().add(0)), vld1q_u32(t83x.as_ptr().add(4))]);
					let t85 = ix_on(t80, t0);
					let t86 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t85, 312);
					let mut t87x = [0u32; 8];
					let mut t87y = [0u32; 8];
					for r in 0..2 { vst1q_u32(t87x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t87y.as_mut_ptr().add(4 * r), t86[r]); }
					for j in 0..8 { t87x[j] = (t87x[j] as u32).checked_rem(t87y[j] as u32).unwrap_or(0) as u32; }
					let t88: R<2> = R([vld1q_u32(t87x.as_ptr().add(0)), vld1q_u32(t87x.as_ptr().add(4))]);
					let t89: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(312))));
					let t90: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(312))));
					let t91 = cat_w(lo(t89), lo(t90));
					let t92 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t91;
					let t93 = cat_w(lo(t92), hi(t92));
					let t94: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x5[r])));
					let t95: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x5[r])));
					let t96 = cat_w(t94, t95);
					let t97 = t93 + t96;
					let t98: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(312))));
					let t99: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(312))));
					let t100 = cat_w(lo(t98), lo(t99));
					let t101 = splat64(x2b.wrapping_add(16u64 as usize) as usize as u64) + t100;
					let t102 = cat_w(lo(t101), hi(t101));
					let t103: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x5[r])));
					let t104: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x5[r])));
					let t105 = cat_w(t103, t104);
					let t106 = t102 + t105;
					let t107 = lda_u32(t106, t80);
					let t108 = ic96277abcc26489d(l, lid0, t80, x2b.wrapping_add(232u64 as usize), x2i, t84, t88, t97, t107);
					let t109 = t80 & t108;
					if any(&t109) {
						let t110 = splat(48u32);
						let t111 = x7 + t110;
						let t112: R<2>;
						let t113 = bits(&t109);
						if t113.count_ones() <= 2 {
							let t114 = words2(t111);
							let mut t115 = [0u32; 8];
							let mut t116 = t113;
							while t116 != 0 {
								let j = t116.trailing_zeros() as usize;
								t116 &= t116 - 1;
								let t117 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x0, t114[j], 4u32);
								t115[j] = t117;
							}
							t112 = regs2(t115);
						} else {
							let t118 = splat64(x0 as usize as u64);
							t112 = i1c43e472eaa43ec5(l, lid0, t109, t118, t111, 4u32);
						}
						let t119 = t40 * x6;
						let t120 = t112 + t119;
						let t121 = ix_on(t109, t120);
						let t122 = ld_u32(x0 as *const u8, t121, 1);
						let t123 = t122 | t37;
						let t124 = words2(t120);
						stj_u32(t109, t123, |j| (x0 as *mut u8).add(t124[j] as usize * 1));
					}
					t48 = t48 | t80;
				}
				let t125: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t47[r], live[r]), t48[r])));
				let t126 = x12;
				x12 = x12 + t125;
			}
		}
	}
}

/// `work_of`.
pub(super) unsafe fn i8011cc25480912c7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 64] {
	let mut x3: u32 = 0;
	let mut x2_0: *const u8 = core::ptr::null();
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: u32 = 0;
	let mut x2_28: u32 = 0;
	let mut x2_32: u32 = 0;
	let mut x2_36: u32 = 0;
	let mut x2_40: u32 = 0;
	let mut x2_44: u32 = 0;
	let mut x2_48: u32 = 0;
	let mut x2_52: u32 = 0;
	let mut x2_56: u32 = 0;
	let mut x2_60: u32 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	let t0 = id485d043f084d5f2(l, lid0, live, 560u32);
	x2_0 = x0.wrapping_add((t0 as u64) as usize);
	x2_8 = x1;
	x2_12 = x1.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	x3 = 64u32;
	x2_16 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_20 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_24 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_28 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x2_12.wrapping_add(1u32))));
	x2_32 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x2_12.wrapping_add(1u32))));
	x2_36 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_40 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_44 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_48 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1.wrapping_add(1u32))));
	x2_52 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_56 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1.wrapping_add(1u32))));
	x2_60 = x3;
	let mut t1 = [0u8; 64];
	(t1.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0);
	(t1.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t1.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t1.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t1.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t1.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
	(t1.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
	(t1.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
	(t1.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
	(t1.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
	(t1.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
	(t1.as_mut_ptr().add(48) as *mut u32).write_unaligned(x2_48);
	(t1.as_mut_ptr().add(52) as *mut u32).write_unaligned(x2_52);
	(t1.as_mut_ptr().add(56) as *mut u32).write_unaligned(x2_56);
	(t1.as_mut_ptr().add(60) as *mut u32).write_unaligned(x2_60);
	res = (t1.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `wv_levelled`.
pub(super) unsafe fn i8012ae76150c141c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(324u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(128u32);
	let t3 = t2 * x1;
	let t4 = t1 + t3;
	let t5 = splat(8u32);
	let t6 = t4 + t5;
	let t7: R<2> = lo(t6);
	let t8 = x0 + cat_w(t7, Z2);
	let t9 = lda_u32(t8, live);
	let t10 = Z2;
	res = cne_r(t9, t10);
	return res;
}

/// `wv_put`.
pub(super) unsafe fn i801f0b8e448c8dac(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: *const u8, x3: u32, x4: i32, x5: u32, x6: u32) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x7 = if736152a29a6eb13(l, lid0, live, x0);
	x8 = i42df9b8a8d868343(l, lid0, live, x2, x3, 0u32);
	x9 = 0u32;
	loop {
		if !(x9 < x7) { break; }
		let t0: u32;
		if ((x9) == (3u32)) {
			t0 = 0u32;
		} else {
			let t1 = i42df9b8a8d868343(l, lid0, live, x0, x1, x9);
			t0 = (x0.wrapping_add((t1 as u64) as usize) as *const u32).read_unaligned();
		}
		(x2.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(x9)) as u64) as usize) as *mut u32).write_unaligned(t0);
		let t2 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t3 = i42df9b8a8d868343(l, lid0, live, x0, x1, 2u32);
	(x2.wrapping_add((x8.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(((x0.wrapping_add((t3 as u64) as usize) as *const u32).read_unaligned() as i32).wrapping_mul(x4) as u32);
	if ((x5) != (4294967295u32)) {
		(x2.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(4u32.wrapping_add(x5))) as u64) as usize) as *mut u32).write_unaligned(x6);
	}
}

/// `sk_register`.
pub(super) unsafe fn i8023114378e37f59(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = 32u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x2 > 0u32 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = splat(32u32);
		let t3 = x1 * t2;
		let t4 = splat(x2);
		let t5 = t3 + t4;
		let t6 = splat(1u32);
		let t7 = t5 - t6;
		let t8 = ix_on(t0, t7);
		let t9 = x0.wrapping_add(51536usize) as *const u32;
		let mut t10 = Z2;
		let t11 = words2(t8);
		t10 = ldj_u32(|j| t9.add(t11[j] as usize) as *const u8);
		let t12 = Z2;
		let t13 = cgt_r(t10, t12);
		let t14 = t0 & t13;
		{
			let t15 = splat((x2 as u8) as u32);
			res = bsl_r(t14, t15, res);
			live = live & !t14;
		}
		let t16 = t0 & live;
		let t17 = x2;
		x2 = x2.wrapping_sub(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t18 = splat(0u8 as u32);
		res = bsl_r(live, t18, res);
		live = live & !live;
	}
	res
}

/// `wv_seeds`.
pub(super) unsafe fn i8048b1c987e0f35b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32) -> u32 {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x5 = (x2.wrapping_add(352usize) as *const u32).read_unaligned();
	let mut t0: bool = x4 != 3u32;
	if t0 {
		t0 = x5 != 0u32;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = (x2.wrapping_add(356usize) as *const u32).read_unaligned() != 0u32;
	}
	if t1 {
		res = 0u32;
		return res;
	}
	if ((x4) == (0u32)) {
		let t2 = i6416d751ff0676a5(l, lid0, live, x1);
		res = (x0.wrapping_add(500usize) as *const u32).read_unaligned().wrapping_mul(t2);
		return res;
	}
	if ((x4) == (1u32)) {
		res = (x0.wrapping_add(512usize) as *const u32).read_unaligned();
		return res;
	}
	let mut t3: bool = x4 == 2u32;
	if t3 {
		t3 = x5 >= 2u32;
	}
	let mut t4: bool = t3;
	if t4 {
		t4 = (x2.wrapping_add(364usize) as *const u32).read_unaligned() != 2u32;
	}
	if t4 {
		let t5 = i519535595313cd10(l, lid0, live, x0, x2);
		res = (x0.wrapping_add(536usize) as *const u32).read_unaligned().wrapping_sub(t5);
		return res;
	}
	if ((x4) == (2u32)) {
		let t6 = i519535595313cd10(l, lid0, live, x0, x2);
		res = (x0.wrapping_add(520usize) as *const u32).read_unaligned().wrapping_sub(t6);
		return res;
	}
	let mut t7: bool = x4 == 4u32;
	if t7 {
		t7 = (x2.wrapping_add(364usize) as *const u32).read_unaligned() == 0u32;
	}
	if t7 {
		res = 0u32;
		return res;
	}
	if ((x5) != (0u32)) {
		res = (x0.wrapping_add(528usize) as *const u32).read_unaligned().wrapping_mul((x3.wrapping_add(320usize) as *const u32).read_unaligned());
		return res;
	}
	let t8 = id97af64fc56f8a79(l, lid0, live, x2);
	res = (x0.wrapping_add(528usize) as *const u32).read_unaligned().wrapping_mul(t8);
	return res;
}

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

/// `sk_log2_q30`.
pub(super) unsafe fn i80d8433f1d113168(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: R<2>) -> R<4> {
	let mut x4: u32 = 0;
	let [mut x1, mut x2, mut x3] = [Z4; 3];
	let mut live = k;
	let mut res = Z4;
	let t0: R<2> = lo(x0i);
	let t1 = splat64(x0b as usize as u64) + cat_w(t0, Z2);
	let t2 = cat_w(lo(t1), hi(t1));
	let t3 = i0cfeab65699c236e(l, lid0, live, t2);
	let t4: R<2> = lo(t3);
	x1 = splat64(63u64) - cat_w(t4, Z2);
	let t5: R<2> = lo(x0i);
	let t6 = splat64(x0b as usize as u64) + cat_w(t5, Z2);
	let t7 = cat_w(lo(t6), hi(t6));
	let t8 = shl64(t7, 30u64 as u32);
	let t9: R<2> = lo(x1);
	x2 = shrv64(t8, t9);
	x3 = splat64(0u64);
	x4 = 0u32;
	loop {
		if !(x4 < 30u32) { break; }
		let t10 = x2 * x2;
		x2 = shr64(t10, 30u64 as u32);
		x3 = shl64(x3, 1u64 as u32);
		let t11 = ge64(x2, splat64(1u64.wrapping_shl(31u64 as u32)));
		let t12 = live & t11;
		{
			let t13 = shr64(x2, 1u64 as u32);
			x2 = bsl_w(t12, t13, x2);
			let t14 = x3 | splat64(1u64);
			x3 = bsl_w(t12, t14, x3);
		}
		let t15 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t16 = shl64(x1, 30u64 as u32);
	res = t16 | x3;
	return res;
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

/// `ukl_atomic_cas`.
#[inline]
pub(super) unsafe fn i813e3ae44051dae3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 8];
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { t0[j] = AtomicU32::from_ptr(x0 as *mut u32).compare_exchange(x1 as u32, x2 as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	res = R([vld1q_u32(t0.as_ptr().add(0)), vld1q_u32(t0.as_ptr().add(4))]);
	return res;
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

/// `wv_own_set_chain`.
pub(super) unsafe fn i818d8f54b485131b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2, mut x3, mut x4] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 112);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 112);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t5, 112);
	let t7 = Z2;
	let t8 = i3440cf059c1b5924(l, lid0, live, t4, t6, t7);
	let t9: R<2> = lo(t8);
	let t10 = t2 + cat_w(t9, Z2);
	x1 = lda_u32(t10, live);
	let t11 = ix_on(live, t0);
	let t12 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t11, 112);
	let t13 = ix_on(live, t0);
	let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 112);
	let t15 = ix_on(live, t0);
	let t16 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t15, 112);
	let t17 = i3235ebf0dfd9f4aa(l, lid0, live, t16, x1);
	let t18 = splat(24u32);
	let t19 = t17 + t18;
	let t20: R<2> = lo(t19);
	let t21 = t14 + cat_w(t20, Z2);
	let t22 = lda_u32(t21, live);
	x2 = i72803df6c5acb82f(l, lid0, live, t12, x1, t22);
	let t23 = ix_on(live, t0);
	let t24 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t23, 112);
	let t25 = i57573a10148c7564(l, lid0, live, t24, x2);
	let t26 = splat(6u32);
	let t27 = cne_r(t25, t26);
	let t28 = live & !t27;
	let mut t29: R<2> = t27;
	if any(&t28) {
		let t30 = ix_on(t28, t0);
		let t31 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t30, 112);
		let t32: R<2>;
		let t33 = bits(&t28);
		if t33.count_ones() <= 2 {
			let t34 = words4(t31);
			let t35 = words2(x2);
			let mut t36 = [0u32; 8];
			let mut t37 = t33;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = i6e4935fbf878fea9(l, lid0, splat(u32::MAX), ((t34[8 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8, t35[j]);
				t36[j] = if t38 { u32::MAX } else { 0 };
			}
			t32 = regs2(t36);
		} else {
			t32 = ib20786128e90e4c4(l, lid0, t28, t31, x2);
		}
		t29 = bsl_r(t28, t32, t29);
	}
	let t39 = live & t29;
	{
		let t40 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t39, t40, res);
		live = live & !t39;
	}
	if any(&live) {
		let t41 = ix_on(live, t0);
		let t42 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t41, 112);
		let t43 = ix_on(live, t0);
		let t44 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t43, 112);
		let t45: R<2>;
		let t46 = bits(&live);
		if t46.count_ones() <= 2 {
			let t47 = words4(t44);
			let t48 = words2(x2);
			let mut t49 = [0u32; 8];
			let mut t50 = t46;
			while t50 != 0 {
				let j = t50.trailing_zeros() as usize;
				t50 &= t50 - 1;
				let t51 = i363b06b5ed58c25c(l, lid0, splat(u32::MAX), ((t47[8 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8, t48[j]);
				t49[j] = t51;
			}
			t45 = regs2(t49);
		} else {
			t45 = id903ea0259d66032(l, lid0, live, t44, x2);
		}
		let t52: R<2>;
		let t53 = bits(&live);
		if t53.count_ones() <= 2 {
			let t54 = words4(t42);
			let t55 = words2(t45);
			let mut t56 = [0u32; 8];
			let mut t57 = t53;
			while t57 != 0 {
				let j = t57.trailing_zeros() as usize;
				t57 &= t57 - 1;
				let t58 = i2b9699e1792e407b(l, lid0, splat(u32::MAX), ((t54[8 + j] as u64) << 32 | t54[j] as u64) as usize as *const u8, t55[j]);
				t56[j] = vgetq_lane_u32::<0>(t58[0]);
			}
			t52 = regs2(t56);
		} else {
			t52 = i1a46d011370c78c3(l, lid0, live, t42, t45);
		}
		x3 = t52;
		let t59 = splat(4294967295u32);
		let t60 = ceq_r(x3, t59);
		let mut t61 = Z2;
		let t62 = live & t60;
		let t63 = live & !t60;
		{
			t61 = bsl_r(t62, t59, t61);
		}
		if any(&t63) {
			let t64 = ix_on(t63, t0);
			let t65 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t64, 112);
			let t66: R<2>;
			let t67 = bits(&t63);
			if t67.count_ones() <= 2 {
				let t68 = words4(t65);
				let t69 = words2(x3);
				let mut t70 = [0u32; 8];
				let mut t71 = t67;
				while t71 != 0 {
					let j = t71.trailing_zeros() as usize;
					t71 &= t71 - 1;
					let t72: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
					let t73 = i7c39b2c8a27be3d3(l, lid0, splat(u32::MAX), ((t68[8 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8, t72, t69[j]);
					t70[j] = t73;
				}
				t66 = regs2(t70);
			} else {
				t66 = iff449c080cb7f5a0(l, lid0, t63, t65, x0b.wrapping_add(40u64 as usize), x0i, x3);
			}
			t61 = bsl_r(t63, t66, t61);
		}
		x4 = t61;
		let t74 = cne_r(x4, t59);
		let t75 = live & t74;
		let mut t76: R<2> = t74;
		if any(&t75) {
			let t77 = ix_on(t75, t0);
			let t78 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t77, 112);
			let t79 = ix_on(t75, t0);
			let t80 = ld_u32(x0b.wrapping_add(40u64 as usize).wrapping_add(28u64 as usize) as *const u8, t79, 112);
			let t81 = splat(8u32);
			let t82 = t80 * t81;
			let t83 = t82 + x4;
			let t84: R<2>;
			let t85 = bits(&t75);
			if t85.count_ones() <= 2 {
				let t86 = words4(t78);
				let t87 = words2(t83);
				let mut t88 = [0u32; 8];
				let mut t89 = t85;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, t87[j]);
					t88[j] = if t90 { u32::MAX } else { 0 };
				}
				t84 = regs2(t88);
			} else {
				t84 = i8012ae76150c141c(l, lid0, t75, t78, t83);
			}
			t76 = bsl_r(t75, t84, t76);
		}
		res = bsl_r(live, t76, res);
		live = live & !live;
	}
	res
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

/// `wv_bound`.
pub(super) unsafe fn i81ed58b0db4080a9(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<2>, x10: u32) -> R<2> {
	let mut x13: u32 = 0;
	let [mut x11, mut x12, mut x14, mut x15] = [Z2; 4];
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
		let t5 = ib44e12bbe29473d5(l, lid0, t2, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t3, t4);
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
					let t40 = ib44e12bbe29473d5(l, lid0, t38, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t39, t22);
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
			let t74 = live & t73;
			if any(&t74) {
				let t75 = splat64(x4 as usize as u64);
				let t76 = iota(x8);
				let t77 = ic10f40986f653ef1(l, lid0, t74, arg0, x1, t75, x7, t76, x6);
				let t78 = i829442d865ce6731(l, lid0, t74, t77.as_ptr() as *const u8, 0u32, x9);
				res = bsl_r(t74, t78, res);
				live = live & !t74;
			}
			if any(&live) {
				let t79 = splat(2u32);
				let t80 = ceq_r(x11, t79);
				let t81 = live & t80;
				if any(&t81) {
					x14 = t22;
					x15 = t22;
					let t82 = splat64(x4 as usize as u64);
					let t83 = iota(x8);
					let t84 = ic10f40986f653ef1(l, lid0, t81, arg0, x1, t82, x7, t83, x6);
					let t85 = t84.as_ptr() as *const u8;
					let t86 = i5ab88d051193380b(l, lid0, t81, t85, 0u32, x9, &mut x14, &mut x15);
					res = bsl_r(t81, x14, res);
					live = live & !t81;
				}
				if any(&live) {
					let t87 = splat(3u32);
					let t88 = ceq_r(x11, t87);
					let t89 = splat(4u32);
					let t90 = ceq_r(x11, t89);
					let t91 = t88 | t90;
					let t92 = live & t91;
					{
						res = bsl_r(t92, t72, res);
						live = live & !t92;
					}
					if any(&live) {
						let t93 = splat64(0u64);
						let t94 = ib44e12bbe29473d5(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t93, t22);
						res = bsl_r(live, t94, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `consolidate_segments_inner`.
pub(super) unsafe fn i8202dff7d8dd47fa(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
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
		let t11 = i7761051ecbad1227(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i205e1cb4f68ef3ae(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `wv_xbound`.
pub(super) unsafe fn i829442d865ce6731(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut x10: u32 = 0;
	let mut x18: u32 = 0;
	let mut x21: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x19, mut x20] = [Z2; 17];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 112);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 112);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x1);
	x2 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t6, 112);
	x3 = i781c451ddbdf025e(l, lid0, live, t7, x1);
	let t8 = splat(4294967295u32);
	let t9 = ceq_r(x2, t8);
	let t10 = live & t9;
	{
		let t11 = Z2;
		res = bsl_r(t10, t11, res);
		live = live & !t10;
	}
	if any(&live) {
		let t12 = splat(2u32);
		let t13 = ceq_r(x3, t12);
		let t14 = live & t13;
		if any(&t14) {
			let t15 = ix_on(t14, t0);
			let t16 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t15, 112);
			let t17: R<2>;
			let t18 = bits(&t14);
			if t18.count_ones() <= 2 {
				let t19 = words4(t16);
				let t20 = words2(x2);
				let mut t21 = [0u32; 8];
				let mut t22 = t18;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
					let t24 = i7c39b2c8a27be3d3(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t23, t20[j]);
					t21[j] = t24;
				}
				t17 = regs2(t21);
			} else {
				t17 = iff449c080cb7f5a0(l, lid0, t14, t16, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x4 = t17;
			let t25 = cne_r(x4, t8);
			let t26 = t14 & t25;
			if any(&t26) {
				let t27: R<2>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = words2(x4);
					let mut t30 = [0u32; 8];
					let mut t31 = t28;
					while t31 != 0 {
						let j = t31.trailing_zeros() as usize;
						t31 &= t31 - 1;
						let t32: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
						let t33 = i96e579cacd6ed857(l, lid0, splat(u32::MAX), t32, t29[j]);
						t30[j] = t33;
					}
					t27 = regs2(t30);
				} else {
					t27 = i79cb560bf65695d2(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
				}
				x5 = t27;
				let t34: R<2>;
				let t35 = bits(&t26);
				if t35.count_ones() <= 2 {
					let t36 = words2(x4);
					let mut t37 = [0u32; 8];
					let mut t38 = t35;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
						let t40 = i630fa43a8988e92a(l, lid0, splat(u32::MAX), t39, t36[j]);
						t37[j] = t40;
					}
					t34 = regs2(t37);
				} else {
					t34 = ibd7728091cc82978(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
				}
				x6 = t34;
				let t41 = clt_r(x5, x6);
				let mut t42 = Z2;
				let t43 = t26 & t41;
				let t44 = t26 & !t41;
				{
					let t45 = x6 - x5;
					t42 = bsl_r(t43, t45, t42);
				}
				{
					let t46 = Z2;
					t42 = bsl_r(t44, t46, t42);
				}
				res = bsl_r(t26, t42, res);
				live = live & !t26;
			}
			let t47 = t14 & live;
			if any(&t47) {
				let t48: R<2>;
				let t49 = bits(&t47);
				if t49.count_ones() <= 2 {
					let mut t50 = [0u32; 8];
					let mut t51 = t49;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
						let t53 = i42e73497ad22bcfd(l, lid0, splat(u32::MAX), t52);
						t50[j] = if t53 { u32::MAX } else { 0 };
					}
					t48 = regs2(t50);
				} else {
					t48 = i36af8b65c74b16d4(l, lid0, t47, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t54 = !t48;
				let t55 = t47 & t54;
				{
					let t56 = Z2;
					res = bsl_r(t55, t56, res);
					live = live & !t55;
				}
			}
		}
		let t57 = live & !t13;
		if any(&t57) {
			let t58 = ix_on(t57, t0);
			let t59 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t58, 112);
			let t60 = ix_on(t57, t0);
			let t61 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t60, 112);
			let t62 = ix_on(t57, t0);
			let t63 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t62, 112);
			let t64: R<2>;
			let t65 = bits(&t57);
			if t65.count_ones() <= 2 {
				let t66 = words4(t61);
				let t67 = words2(t63);
				let mut t68 = [0u32; 8];
				let mut t69 = t65;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, t67[j], 2u32);
					t68[j] = t70;
				}
				t64 = regs2(t68);
			} else {
				t64 = i3440cf059c1b5924(l, lid0, t57, t61, t63, t12);
			}
			let t71: R<2> = lo(t64);
			let t72 = t59 + cat_w(t71, Z2);
			let t73 = lda_u32(t72, t57);
			let t74: R<2>;
			let t75 = bits(&t57);
			if t75.count_ones() <= 2 {
				let t76 = words2(x2);
				let t77 = words2(x3);
				let t78 = words2(t73);
				let mut t79 = [0u32; 8];
				let mut t80 = t75;
				while t80 != 0 {
					let j = t80.trailing_zeros() as usize;
					t80 &= t80 - 1;
					let t81 = i3603d14c3a3e6d86(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)), t76[j], t77[j], t78[j] as i32);
					t79[j] = t81;
				}
				t74 = regs2(t79);
			} else {
				t74 = i2decb9f555bd8b30(l, lid0, t57, x0b, x0i, x2, x3, t73);
			}
			x7 = t74;
			let t82 = ix_on(t57, t0);
			let t83 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t82, 112);
			let t84: R<2>;
			let t85 = bits(&t57);
			if t85.count_ones() <= 2 {
				let t86 = words4(t83);
				let t87 = words2(x2);
				let mut t88 = [0u32; 8];
				let mut t89 = t85;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
					let t91 = i2a5caffcd67de917(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, t90, t87[j]);
					t88[j] = t91;
				}
				t84 = regs2(t88);
			} else {
				t84 = ia678df1c1eef456b(l, lid0, t57, t83, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x8 = t84;
			let t92 = cne_r(x8, t8);
			let mut t93 = Z2;
			let t94 = t57 & t92;
			let t95 = t57 & !t92;
			if any(&t94) {
				let t96 = i5e765109608ce5a0(l, lid0, t94, x0b, x0i, x1, x8);
				t93 = bsl_r(t94, t96, t93);
			}
			{
				let t97 = Z2;
				t93 = bsl_r(t95, t97, t93);
			}
			x9 = t93;
			let t98 = ceq_r(x7, t8);
			let t99 = t57 & t98;
			{
				res = bsl_r(t99, x9, res);
				live = live & !t99;
			}
			let t100 = t57 & live;
			if any(&t100) {
				let t101 = splat(4u32);
				let t102 = ceq_r(x3, t101);
				let t103 = t100 & t102;
				let mut t104: R<2> = t102;
				if any(&t103) {
					let t105 = ix_on(t103, t0);
					let t106 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t105, 112);
					let t107: R<2>;
					let t108 = bits(&t103);
					if t108.count_ones() <= 2 {
						let t109 = words4(t106);
						let t110 = words2(x2);
						let mut t111 = [0u32; 8];
						let mut t112 = t108;
						while t112 != 0 {
							let j = t112.trailing_zeros() as usize;
							t112 &= t112 - 1;
							let t113 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t109[8 + j] as u64) << 32 | t109[j] as u64) as usize as *const u8, t110[j], 2u32);
							t111[j] = t113;
						}
						t107 = regs2(t111);
					} else {
						t107 = iac98e9ce7091c25a(l, lid0, t103, t106, x2, 2u32);
					}
					let t114 = ceq_r(t107, t8);
					t104 = bsl_r(t103, t114, t104);
				}
				let t115 = t100 & t104;
				{
					let t116 = Z2;
					res = bsl_r(t115, t116, res);
					live = live & !t115;
				}
				let t117 = t100 & live;
				if any(&t117) {
					let t118 = i5f3eadd6a7976622(l, lid0, t117, x0b, x0i, x1, x2, x7);
					let t119 = bits(&t117);
					if t119.count_ones() <= 2 {
						let t120 = words2(x2);
						let t121 = words2(x8);
						let mut t122 = t119;
						while t122 != 0 {
							let j = t122.trailing_zeros() as usize;
							t122 &= t122 - 1;
							let t123: *const u8 = ((t118.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
							i7bd63c3f12c00107(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)), t123, t120[j], t121[j]);
						}
					} else {
						let t124 = iota(0u32);
						let t125: R<2> = R(core::array::from_fn(|r| vmulq_u32(t124[r], vdupq_n_u32(200))));
						let t126: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t124[r], vdupq_n_u32(200))));
						let t127 = cat_w(lo(t125), lo(t126));
						let t128 = splat64((t118.as_ptr() as *const u8) as usize as u64) + t127;
						let t129 = cat_w(lo(t128), hi(t128));
						i66ea30370277840c(l, lid0, t117, x0b, x0i, t129, x2, x8);
					}
					let t130 = i5a08291f26a0caff(l, lid0, t117, t118.as_ptr() as *const u8, 0u32);
					let t131 = t130 + x9;
					res = bsl_r(t117, t131, res);
					live = live & !t117;
				}
			}
		}
		if any(&live) {
			let t132 = ix_on(live, t0);
			let t133 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t132, 112);
			let t134: R<2>;
			let t135 = bits(&live);
			if t135.count_ones() <= 2 {
				let t136 = words4(t133);
				let t137 = words2(x2);
				let mut t138 = [0u32; 8];
				let mut t139 = t135;
				while t139 != 0 {
					let j = t139.trailing_zeros() as usize;
					t139 &= t139 - 1;
					let t140 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t136[8 + j] as u64) << 32 | t136[j] as u64) as usize as *const u8, t137[j], 2u32);
					t138[j] = t140;
				}
				t134 = regs2(t138);
			} else {
				t134 = iac98e9ce7091c25a(l, lid0, live, t133, x2, 2u32);
			}
			x11 = t134;
			let t141 = ix_on(live, t0);
			let t142 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t141, 112);
			let t143: R<2>;
			let t144 = bits(&live);
			if t144.count_ones() <= 2 {
				let t145 = words4(t142);
				let t146 = words2(x2);
				let mut t147 = [0u32; 8];
				let mut t148 = t144;
				while t148 != 0 {
					let j = t148.trailing_zeros() as usize;
					t148 &= t148 - 1;
					let t149 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t145[8 + j] as u64) << 32 | t145[j] as u64) as usize as *const u8, t146[j], 3u32);
					t147[j] = t149;
				}
				t143 = regs2(t147);
			} else {
				t143 = iac98e9ce7091c25a(l, lid0, live, t142, x2, 3u32);
			}
			x12 = t143;
			let t150 = ix_on(live, t0);
			let t151 = ld_u64(x0b as *const u8, t150, 112);
			let t152: R<2>;
			let t153 = bits(&live);
			if t153.count_ones() <= 2 {
				let t154 = words4(t151);
				let t155 = words2(x11);
				let mut t156 = [0u32; 8];
				let mut t157 = t153;
				while t157 != 0 {
					let j = t157.trailing_zeros() as usize;
					t157 &= t157 - 1;
					let t158 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t154[8 + j] as u64) << 32 | t154[j] as u64) as usize as *const u8, t155[j]);
					t156[j] = vgetq_lane_u32::<0>(t158[0]);
				}
				t152 = regs2(t156);
			} else {
				t152 = icc4964c5f18c2c5d(l, lid0, live, t151, x11);
			}
			x13 = t152;
			let t159 = ix_on(live, t0);
			let t160 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t159, 112);
			let t161: R<2>;
			let t162 = bits(&live);
			if t162.count_ones() <= 2 {
				let t163 = words4(t160);
				let t164 = words2(x1);
				let mut t165 = [0u32; 8];
				let mut t166 = t162;
				while t166 != 0 {
					let j = t166.trailing_zeros() as usize;
					t166 &= t166 - 1;
					let t167 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), ((t163[8 + j] as u64) << 32 | t163[j] as u64) as usize as *const u8, t164[j]);
					t165[j] = if t167 { u32::MAX } else { 0 };
				}
				t161 = regs2(t165);
			} else {
				t161 = i263e13c2604cb973(l, lid0, live, t160, x1);
			}
			let mut t168 = Z2;
			let t169 = live & t161;
			let t170 = live & !t161;
			{
				let t171 = splat((-1i32) as u32);
				t168 = bsl_r(t169, t171, t168);
			}
			{
				let t172 = splat(1i32 as u32);
				t168 = bsl_r(t170, t172, t168);
			}
			x14 = t168;
			let t173: R<2>;
			let t174 = bits(&live);
			if t174.count_ones() <= 2 {
				let mut t175 = [0u32; 8];
				let mut t176 = t174;
				while t176 != 0 {
					let j = t176.trailing_zeros() as usize;
					t176 &= t176 - 1;
					let t177 = ife18e799b38e75b0(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)));
					t175[j] = vgetq_lane_u32::<0>(t177[0]);
				}
				t173 = regs2(t175);
			} else {
				t173 = i818d8f54b485131b(l, lid0, live, x0b, x0i);
			}
			x15 = t173;
			let t178: R<2>;
			let t179 = bits(&live);
			if t179.count_ones() <= 2 {
				let t180 = words2(x14);
				let t181 = words2(x15);
				let mut t182 = [0u32; 8];
				let mut t183 = t179;
				while t183 != 0 {
					let j = t183.trailing_zeros() as usize;
					t183 &= t183 - 1;
					let t184: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
					let t185 = i3bf1a4d00f9b7fff(l, lid0, splat(u32::MAX), t184, t180[j] as i32, t181[j] != 0);
					t182[j] = if t185 { u32::MAX } else { 0 };
				}
				t178 = regs2(t182);
			} else {
				t178 = ieba21de73748c0d5(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x14, x15);
			}
			x16 = t178;
			let t186: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x14[r])))));
			let t187: R<2>;
			let t188 = bits(&live);
			if t188.count_ones() <= 2 {
				let t189 = words2(t186);
				let t190 = words2(x15);
				let mut t191 = [0u32; 8];
				let mut t192 = t188;
				while t192 != 0 {
					let j = t192.trailing_zeros() as usize;
					t192 &= t192 - 1;
					let t193: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
					let t194 = i3bf1a4d00f9b7fff(l, lid0, splat(u32::MAX), t193, t189[j] as i32, t190[j] != 0);
					t191[j] = if t194 { u32::MAX } else { 0 };
				}
				t187 = regs2(t191);
			} else {
				t187 = ieba21de73748c0d5(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t186, x15);
			}
			x17 = t187;
			let t195 = ceq_r(x12, t8);
			let t196 = live & t195;
			if any(&t196) {
				let t197 = ceq_r(x11, t8);
				let t198 = !x17;
				let t199 = t197 | t198;
				let t200 = t196 & t199;
				{
					let t201 = Z2;
					res = bsl_r(t200, t201, res);
					live = live & !t200;
				}
				let t202 = t196 & live;
				if any(&t202) {
					let t203 = ix_on(t202, t0);
					let t204 = ld_u64(x0b as *const u8, t203, 112);
					let t205 = i861fa077bfc2d100(l, lid0, t202, t204, x11);
					let t206 = i5a08291f26a0caff(l, lid0, t202, t205.as_ptr() as *const u8, 0u32);
					res = bsl_r(t202, t206, res);
					live = live & !t202;
				}
			}
			if any(&live) {
				let mut t207 = Z2;
				let t208 = live & x16;
				let t209 = live & !x16;
				if any(&t208) {
					let t210 = ix_on(t208, t0);
					let t211 = ld_u64(x0b as *const u8, t210, 112);
					let t212: R<2>;
					let t213 = bits(&t208);
					if t213.count_ones() <= 2 {
						let t214 = words4(t211);
						let t215 = words2(x12);
						let mut t216 = [0u32; 8];
						let mut t217 = t213;
						while t217 != 0 {
							let j = t217.trailing_zeros() as usize;
							t217 &= t217 - 1;
							let t218 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t214[8 + j] as u64) << 32 | t214[j] as u64) as usize as *const u8, t215[j]);
							t216[j] = vgetq_lane_u32::<0>(t218[0]);
						}
						t212 = regs2(t216);
					} else {
						t212 = icc4964c5f18c2c5d(l, lid0, t208, t211, x12);
					}
					let t219 = t212 - x13;
					t207 = bsl_r(t208, t219, t207);
				}
				{
					let t220 = Z2;
					t207 = bsl_r(t209, t220, t207);
				}
				x19 = t207;
				let t221 = ceq_r(x11, t8);
				let t222 = !x17;
				let t223 = t221 | t222;
				let t224 = live & t223;
				{
					res = bsl_r(t224, x19, res);
					live = live & !t224;
				}
				if any(&live) {
					x20 = x12;
					let mut t225 = live;
					loop {
						let t226 = cne_r(x20, t8);
						let t227 = cne_r(x20, x11);
						let t228 = t226 & t227;
						t225 = t225 & t228;
						if !any(&t225) { break; }
						let t229 = ix_on(t225, t0);
						let t230 = ld_u64(x0b as *const u8, t229, 112);
						let t231 = ief9a5e5d927dcf60(l, lid0, t225, t230, x20);
						let t232 = iota(0u32);
						let t233 = ix_on(t225, t232);
						let t234 = ld_u32((t231.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t233, 80);
						x20 = bsl_r(t225, t234, x20);
					}
					let t235 = cne_r(x20, x11);
					let t236 = live & t235;
					{
						let t237 = x19 + x13;
						res = bsl_r(t236, t237, res);
						live = live & !t236;
					}
					if any(&live) {
						x20 = x12;
						let mut t238 = live;
						loop {
							let t239 = cne_r(x20, x11);
							t238 = t238 & t239;
							if !any(&t238) { break; }
							let t240 = ix_on(t238, t0);
							let t241 = ld_u64(x0b as *const u8, t240, 112);
							let t242 = ief9a5e5d927dcf60(l, lid0, t238, t241, x20);
							let t243: R<2>;
							let t244 = bits(&t238);
							if t244.count_ones() <= 2 {
								let mut t245 = [0u32; 8];
								let mut t246 = t244;
								while t246 != 0 {
									let j = t246.trailing_zeros() as usize;
									t246 &= t246 - 1;
									let t247: *const u8 = ((t242.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
									let t248 = i81b359a77dc94dac(l, lid0, splat(u32::MAX), t247);
									t245[j] = t248;
								}
								t243 = regs2(t245);
							} else {
								t243 = i3236d08c000a06c2(l, lid0, t238, t242.as_ptr() as *const u8, 0u32);
							}
							let t249 = x19 + t243;
							x19 = bsl_r(t238, t249, x19);
							let t250 = iota(0u32);
							let t251 = ix_on(t238, t250);
							x20 = ld_u32((t242.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t251, 80);
							let t252 = t238 & live;
						}
						res = bsl_r(live, x19, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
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

/// `probe_open`.
pub(super) unsafe fn i8366292887aa9c72(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x9: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x5, mut x10, mut x12, mut x13, mut x14, mut x19, mut x20, mut x21, mut x8_0, mut x8_4] = [Z2; 10];
	let [mut x7, mut x11, mut x16, mut x18] = [Z4; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i73e42819266dde6d(l, lid0, live, (x0 as *const *const u8).read_unaligned(), x1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), x0.wrapping_add(16usize) as *mut u8, 80); }
	(x0.wrapping_add(144usize) as *mut u32).write_unaligned(x1);
	(x0.wrapping_add(148usize) as *mut u32).write_unaligned((t0.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned());
	(x0.wrapping_add(160usize) as *mut u32).write_unaligned((t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	(x0.wrapping_add(164usize) as *mut u32).write_unaligned((t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned());
	(x0.wrapping_add(152usize) as *mut u32).write_unaligned(2u32);
	let mut t1: bool = (t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned() == (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned();
	if !t1 {
		let mut t2: bool = (x0.wrapping_add(136usize) as *const u32).read_unaligned() == 0u32;
		if t2 {
			t2 = (x0.wrapping_add(184usize) as *const u32).read_unaligned() == 4294967295u32;
		}
		t1 = t2;
	}
	if t1 {
		return;
	}
	if (t0.as_ptr().wrapping_add(64usize) as *const bool).read_unaligned() {
		if (((x0.wrapping_add(136usize) as *const u32).read_unaligned()) == (0u32)) {
			return;
		}
		let t3 = i4d6c91b83dbac2f6(l, lid0, live, x0, 0u32);
		let t4: u64;
		if ((t3) < (16u32)) {
			let t5 = i4d6c91b83dbac2f6(l, lid0, live, x0, 0u32);
			t4 = ((t0.as_ptr() as *const *const u8).read_unaligned().wrapping_add((648u32.wrapping_add(8u32.wrapping_mul(t5)) as u64) as usize) as *const u64).read_unaligned();
		} else {
			t4 = 0u64;
		}
		x3 = t4;
		if ((x3) == (0u64)) {
			return;
		}
		x4 = ((t0.as_ptr() as *const *const u8).read_unaligned().wrapping_add(632usize) as *const u32).read_unaligned();
		(x0.wrapping_add(152usize) as *mut u32).write_unaligned(3u32);
		let t6 = ie86df168e04c778f(l, lid0, live, x3, x4);
		(x0.wrapping_add(176usize) as *mut u64).write_unaligned(t6);
		let t7 = ic0ae91276da04f33(l, lid0, live, x0, 0u32);
		let t8 = i0564154e4e0dd4d3(l, lid0, live, t7, x4);
		(x0.wrapping_add(160usize) as *mut u32).write_unaligned(((t0.as_ptr() as *const *const u8).read_unaligned().wrapping_add(x3.wrapping_add(4u32.wrapping_mul(t8) as u64) as usize) as *const u32).read_unaligned());
		(x0.wrapping_add(164usize) as *mut u32).write_unaligned(0u32);
		return;
	}
	let mut t9: bool = (x0.wrapping_add(136usize) as *const u32).read_unaligned() != 0u32;
	if t9 {
		let t10 = ica391756c013cc73(l, lid0, live, x0, x1);
		t9 = !t10;
	}
	if t9 {
		(x0.wrapping_add(164usize) as *mut u32).write_unaligned((x0.wrapping_add(160usize) as *const u32).read_unaligned());
		return;
	}
	let t11 = i8389d2c68215f982(l, lid0, live, x0, t0.as_ptr());
	let t12 = live & t11;
	{
		live = live & !t12;
	}
	if any(&live) {
		if (((x0.wrapping_add(136usize) as *const u32).read_unaligned()) == (0u32)) {
			return;
		}
		let t13 = Z2;
		x5 = t13;
		let mut t14 = live;
		loop {
			let t15 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
			let t16 = clt_r(x5, t15);
			let t17 = splat((t0.as_ptr().wrapping_add(56usize) as *const u32).read_unaligned());
			let t18 = clt_r(x5, t17);
			let t19 = t16 & t18;
			let t20 = t14 & t19;
			let mut t21: R<2> = t19;
			if any(&t20) {
				let t22 = ix_on(t20, x5);
				let t23 = ld_u8((t0.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned() as *const u8, t22, 1);
				let t24: R<2>;
				let t25 = bits(&t20);
				if t25.count_ones() <= 2 {
					let t26 = words2(x5);
					let mut t27 = [0u32; 8];
					let mut t28 = t25;
					while t28 != 0 {
						let j = t28.trailing_zeros() as usize;
						t28 &= t28 - 1;
						let t29 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), x0, t26[j]);
						t27[j] = t29;
					}
					t24 = regs2(t27);
				} else {
					let t30 = splat64(x0 as usize as u64);
					t24 = icf0024cbfeca44f8(l, lid0, t20, t30, x5);
				}
				let t31 = ceq_r(t23, t24);
				t21 = bsl_r(t20, t31, t21);
			}
			t14 = t14 & t21;
			if !any(&t14) { break; }
			let t32 = x5;
			x5 = x5 - t14;
		}
		x6 = 0u32;
		let mut t33 = live;
		loop {
			let mut t34 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
			if (((x6) < (2u32))) {
				let t35 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
				t34 = clt_r(x5, t35);
			}
			t33 = t33 & t34;
			if !any(&t33) { break; }
			let mut t36 = Z2;
			let mut t37: bool = x6 == 1u32;
			if t37 {
				t37 = (x0.wrapping_add(136usize) as *const u32).read_unaligned() == 1u32;
			}
			let mut t38: bool = t37;
			if t38 {
				t38 = (t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() != (0u64 as u64 as usize as *const u8);
			}
			let mut t39: bool = t38;
			if t39 {
				t39 = (t0.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned() != 2u32;
			}
			if t39 {
				let t40: R<2>;
				let t41 = bits(&t33);
				if t41.count_ones() <= 2 {
					let mut t42 = [0u32; 8];
					let mut t43 = t41;
					while t43 != 0 {
						let j = t43.trailing_zeros() as usize;
						t43 &= t43 - 1;
						let t44 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), x0, 0u32);
						t42[j] = t44;
					}
					t40 = regs2(t42);
				} else {
					let t45 = i4d6c91b83dbac2f6(l, lid0, t33, x0, 0u32);
					t40 = splat(t45);
				}
				let t46: R<4>;
				let t47 = bits(&t33);
				if t47.count_ones() <= 2 {
					let t48 = words2(t40);
					let mut t49 = [0u32; 16];
					let mut t50 = t47;
					while t50 != 0 {
						let j = t50.trailing_zeros() as usize;
						t50 &= t50 - 1;
						let t51 = i628b15295eef7236(l, lid0, splat(u32::MAX), (t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned(), t48[j]);
						let t52: u64 = t51 as usize as u64;
						t49[j] = t52 as u32;
						t49[8 + j] = (t52 >> 32) as u32;
					}
					t46 = regs4(t49);
				} else {
					let t53 = splat64((t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() as usize as u64);
					t46 = i36d67f34075042e9(l, lid0, t33, t53, t40);
				}
				x7 = t46;
				let t54 = addrs_w(x7, t33);
				let t55 = ne64(x7, splat64(0u64));
				let t56 = t33 & t55;
				if any(&t56) {
					let t57: R<4>;
					let t58 = bits(&t56);
					if t58.count_ones() <= 2 {
						let mut t59 = [0u32; 16];
						let mut t60 = t58;
						while t60 != 0 {
							let j = t60.trailing_zeros() as usize;
							t60 &= t60 - 1;
							let t61 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), x0, 0u32);
							let t62: u64 = t61 as u64;
							t59[j] = t62 as u32;
							t59[8 + j] = (t62 >> 32) as u32;
						}
						t57 = regs4(t59);
					} else {
						let t63 = ic0ae91276da04f33(l, lid0, t56, x0, 0u32);
						t57 = splat64(t63 as u64);
					}
					let t64 = i581794477f5ef7a3(l, lid0, t56, x7, t57);
					let t65 = iota(0u32);
					let t66 = ix_on(t56, t65);
					let t67 = ld_u32((t64.as_ptr() as *const u8) as *const u8, t66, 8);
					x8_0 = bsl_r(t56, t67, x8_0);
					let t68 = ix_on(t56, t65);
					let t69 = ld_u32((t64.as_ptr() as *const u8).wrapping_add(4) as *const u8, t68, 8);
					x8_4 = bsl_r(t56, t69, x8_4);
					if any(&t56) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(5u32); }
					let t70 = x7 + splat64(136u64);
					let t71: [usize; 8] = core::array::from_fn(|j| t54[j].wrapping_add(136u64 as u64 as usize));
					let t72 = t70 - splat64(((t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() as usize as i64) as u64);
					let t73: u64 = 1i64 as u64;
					let t74 = splat(t73 as u32);
					let t75 = splat((t73 >> 32) as u32);
					let (mut t76xl, mut t76xh, mut t76yl, mut t76yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
					vst1q_u32(t76xl.as_mut_ptr().add(0), t72[0]); vst1q_u32(t76xh.as_mut_ptr().add(0), t72[2]); vst1q_u32(t76yl.as_mut_ptr().add(0), t74[0]); vst1q_u32(t76yh.as_mut_ptr().add(0), t75[0]);
					vst1q_u32(t76xl.as_mut_ptr().add(4), t72[1]); vst1q_u32(t76xh.as_mut_ptr().add(4), t72[3]); vst1q_u32(t76yl.as_mut_ptr().add(4), t74[1]); vst1q_u32(t76yh.as_mut_ptr().add(4), t75[1]);
					for j in 0..8 { let q = (((t76xh[j] as u64) << 32 | t76xl[j] as u64) as i64).checked_div(((t76yh[j] as u64) << 32 | t76yl[j] as u64) as i64).unwrap_or(0) as u64; t76xl[j] = q as u32; t76xh[j] = (q >> 32) as u32; }
					let t77: R<2> = R([vld1q_u32(t76xl.as_ptr().add(0)), vld1q_u32(t76xl.as_ptr().add(4))]);
					let t78: R<2> = R([vld1q_u32(t76xh.as_ptr().add(0)), vld1q_u32(t76xh.as_ptr().add(4))]);
					let t79 = cat_w(t77, t78);
					let t80: R<2> = lo(t79);
					let t81 = bits(&t56);
					if t81 != 0 {
					    let j = 31 - t81.leading_zeros() as usize;
					    (x0.wrapping_add(172usize) as *mut u32).write_unaligned(words2(t80)[j]);
					}
					let t82 = bits(&t56);
					if t82 != 0 {
					    let j = 31 - t82.leading_zeros() as usize;
					    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(words2(x8_0)[j]);
					}
					let t83 = bits(&t56);
					if t83 != 0 {
					    let j = 31 - t83.leading_zeros() as usize;
					    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(words2(x8_4)[j]);
					}
					live = live & !t56;
				}
			}
			let t84: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t33[r], live[r]), t36[r])));
			if any(&t84) {
				x9 = 0u32;
				let t85: R<2>;
				let t86 = bits(&t84);
				if t86.count_ones() <= 2 {
					let mut t87 = [0u32; 8];
					let mut t88 = t86;
					while t88 != 0 {
						let j = t88.trailing_zeros() as usize;
						t88 &= t88 - 1;
						let t89 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), t0.as_ptr());
						t87[j] = t89;
					}
					t85 = regs2(t87);
				} else {
					let t90 = i8eb4362199b4fe16(l, lid0, t84, t0.as_ptr());
					t85 = splat(t90);
				}
				x10 = t85;
				let mut t91 = t84;
				loop {
					let t92 = splat(x9);
					let t93 = clt_r(t92, x10);
					t91 = t91 & t93;
					if !any(&t91) { break; }
					let mut t94 = Z2;
					let t95: R<4>;
					let t96 = bits(&t91);
					if t96.count_ones() <= 2 {
						let mut t97 = [0u32; 16];
						let mut t98 = t96;
						while t98 != 0 {
							let j = t98.trailing_zeros() as usize;
							t98 &= t98 - 1;
							let t99 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), t0.as_ptr(), x9);
							let t100: u64 = t99 as usize as u64;
							t97[j] = t100 as u32;
							t97[8 + j] = (t100 >> 32) as u32;
						}
						t95 = regs4(t97);
					} else {
						let t101 = ic74a0ba20f882411(l, lid0, t91, t0.as_ptr(), x9);
						t95 = splat64(t101 as usize as u64);
					}
					x11 = t95;
					let t102 = addrs_w(x11, t91);
					let t103 = x11 + splat64(0u64);
					let t104: [usize; 8] = core::array::from_fn(|j| t102[j].wrapping_add(0u64 as u64 as usize));
					x12 = ldj_u32(|j| (t104[j] as *const u8) as *const u8);
					let t105 = x11 + splat64(4u64);
					let t106: [usize; 8] = core::array::from_fn(|j| t102[j].wrapping_add(4u64 as u64 as usize));
					x13 = ldj_u32(|j| (t106[j] as *const u8) as *const u8);
					let t107: R<2>;
					if ((x6) == (0u32)) {
						let t108 = splat(2u32);
						let t109 = ceq_r(x13, t108);
						let t110 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
						let t111 = cge_r(x12, t110);
						let t112 = t109 & t111;
						t107 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t112[r])));
					} else {
						let t113 = ceq_r(x13, t13);
						let t114 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
						let t115 = ceq_r(x12, t114);
						let t116 = t113 & t115;
						t107 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t116[r])));
					}
					x14 = tst_r(t107, t107);
					x15 = 0u32;
					let mut t117 = t91;
					loop {
						let t118: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x15 < (x0.wrapping_add(136usize) as *const u32).read_unaligned() { u32::MAX } else { 0 }), x14[r])));
						t117 = t117 & t118;
						if !any(&t117) { break; }
						let t119: R<2>;
						let t120 = bits(&t117);
						if t120.count_ones() <= 2 {
							let t121 = words4(x11);
							let mut t122 = [0u32; 8];
							let mut t123 = t120;
							while t123 != 0 {
								let j = t123.trailing_zeros() as usize;
								t123 &= t123 - 1;
								let t124 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t121[8 + j] as u64) << 32 | t121[j] as u64) as usize as *const u8, x15);
								t122[j] = t124;
							}
							t119 = regs2(t122);
						} else {
							let t125 = splat(x15);
							t119 = ifb0d6a70d95b3f3a(l, lid0, t117, x11, t125);
						}
						let t126: R<2>;
						let t127 = bits(&t117);
						if t127.count_ones() <= 2 {
							let mut t128 = [0u32; 8];
							let mut t129 = t127;
							while t129 != 0 {
								let j = t129.trailing_zeros() as usize;
								t129 &= t129 - 1;
								let t130 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), x0, x15);
								t128[j] = t130;
							}
							t126 = regs2(t128);
						} else {
							let t131 = i4d6c91b83dbac2f6(l, lid0, t117, x0, x15);
							t126 = splat(t131);
						}
						let t132 = ceq_r(t119, t126);
						x14 = bsl_r(t117, t132, x14);
						let t133 = t117 & live;
						let t134 = x15;
						x15 = x15.wrapping_add(1u32);
					}
					let t135 = !x14;
					let t136 = t91 & t135;
					if any(&t136) {
						t94 = t94 | t136;
					}
					let t137: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t91[r], live[r]), t94[r])));
					if any(&t137) {
						if ((x6) == (0u32)) {
							if any(&t137) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(4u32); }
							let t138 = splat64(x0 as usize as u64);
							i861a343857d6449d(l, lid0, t137, t138, x11);
							live = live & !t137;
						}
						let t139: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t137[r], live[r]), t94[r])));
						if any(&t139) {
							x16 = splat64(2611923443488327891u64);
							x17 = 0u32;
							loop {
								if !(x17 < (x0.wrapping_add(136usize) as *const u32).read_unaligned()) { break; }
								let t140: R<4>;
								let t141 = bits(&t139);
								if t141.count_ones() <= 2 {
									let mut t142 = [0u32; 16];
									let mut t143 = t141;
									while t143 != 0 {
										let j = t143.trailing_zeros() as usize;
										t143 &= t143 - 1;
										let t144 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), x0, x17);
										let t145: u64 = t144 as u64;
										t142[j] = t145 as u32;
										t142[8 + j] = (t145 >> 32) as u32;
									}
									t140 = regs4(t142);
								} else {
									let t146 = ic0ae91276da04f33(l, lid0, t139, x0, x17);
									t140 = splat64(t146 as u64);
								}
								let t147: R<4>;
								let t148 = bits(&t139);
								if t148.count_ones() <= 2 {
									let t149 = words4(x16);
									let t150 = words4(t140);
									let mut t151 = [0u32; 16];
									let mut t152 = t148;
									while t152 != 0 {
										let j = t152.trailing_zeros() as usize;
										t152 &= t152 - 1;
										let t153 = i643aab572f1ef094(l, lid0, splat(u32::MAX), (t0.as_ptr() as *const *const u8).read_unaligned(), 0u32, (t149[8 + j] as u64) << 32 | t149[j] as u64, (t150[8 + j] as u64) << 32 | t150[j] as u64);
										let t154: u64 = t153;
										t151[j] = t154 as u32;
										t151[8 + j] = (t154 >> 32) as u32;
									}
									t147 = regs4(t151);
								} else {
									let t155 = splat64((t0.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
									t147 = icc0936314fd6ce59(l, lid0, t139, t155, 0u32, x16, t140);
								}
								x16 = t147;
								let t156 = x17;
								x17 = x17.wrapping_add(1u32);
							}
							let t157: R<4>;
							let t158 = bits(&t139);
							if t158.count_ones() <= 2 {
								let t159 = words4(x16);
								let mut t160 = [0u32; 16];
								let mut t161 = t158;
								while t161 != 0 {
									let j = t161.trailing_zeros() as usize;
									t161 &= t161 - 1;
									let t162 = i3e811829acc2f529(l, lid0, splat(u32::MAX), (t0.as_ptr() as *const *const u8).read_unaligned(), 0u32, x9, (t159[8 + j] as u64) << 32 | t159[j] as u64);
									let t163: u64 = t162;
									t160[j] = t163 as u32;
									t160[8 + j] = (t163 >> 32) as u32;
								}
								t157 = regs4(t160);
							} else {
								let t164 = splat64((t0.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
								t157 = i121ee0d20bc50bf1(l, lid0, t139, t164, 0u32, x9, x16);
							}
							x18 = t157;
							if any(&t139) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(1u32); }
							if any(&t139) { (x0.wrapping_add(156usize) as *mut u32).write_unaligned(x9); }
							let t165 = shr64(x18, 32u64 as u32);
							let t166: R<2> = lo(t165);
							let t167 = bits(&t139);
							if t167 != 0 {
							    let j = 31 - t167.leading_zeros() as usize;
							    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(words2(t166)[j]);
							}
							let t168: R<2> = lo(x18);
							let t169 = splat((x0.wrapping_add(160usize) as *const u32).read_unaligned());
							let t170 = t169 + t168;
							let t171 = bits(&t139);
							if t171 != 0 {
							    let j = 31 - t171.leading_zeros() as usize;
							    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(words2(t170)[j]);
							}
							live = live & !t139;
						}
					}
					let t172 = t91 & live;
					let t173 = x9;
					x9 = x9.wrapping_add(1u32);
					t91 = t91 & live;
				}
			}
			let t174 = t33 & live;
			let t175 = x6;
			x6 = x6.wrapping_add(1u32);
			t33 = t33 & live;
		}
		if any(&live) {
			let t176 = ceq_r(x5, t13);
			let t177 = live & t176;
			{
				live = live & !t177;
			}
			if any(&live) {
				x19 = splat((t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
				x20 = splat((t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned());
				let mut t178 = live;
				loop {
					let t179 = clt_r(x19, x20);
					t178 = t178 & t179;
					if !any(&t178) { break; }
					let t180 = x19 + x20;
					x21 = R(core::array::from_fn(|r| vshlq_u32(t180[r], vdupq_n_s32(-1))));
					let t181 = splat64(x0 as usize as u64);
					let t182 = i0bf7bf38402a93be(l, lid0, t178, t181, t0.as_ptr(), x21, x5);
					let t183 = splat(0i32 as u32);
					let t184: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t182[r]), vreinterpretq_s32_u32(t183[r]))));
					let t185 = t178 & t184;
					{
						let t186 = splat(1u32);
						let t187 = x21 + t186;
						x19 = bsl_r(t185, t187, x19);
					}
					let t188 = t178 & !t184;
					{
						x20 = bsl_r(t188, x21, x20);
					}
				}
				(x0.wrapping_add(152usize) as *mut u32).write_unaligned(0u32);
				let t189 = bits(&live);
				if t189 != 0 {
				    let j = 31 - t189.leading_zeros() as usize;
				    (x0.wrapping_add(168usize) as *mut u32).write_unaligned(words2(x5)[j]);
				}
				let t190 = bits(&live);
				if t190 != 0 {
				    let j = 31 - t190.leading_zeros() as usize;
				    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(words2(x19)[j]);
				}
			}
		}
	}
}

/// `wv_pcol`.
pub(super) unsafe fn i836b5d2101121677(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
    let a0: u32 = (x0.wrapping_add(92usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(108usize) as *const u32).read_unaligned();
	let mut x2: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(4294967295u32);
		return res;
	}
	x2 = 0u32;
	let mut t0 = live;
	loop {
		let t1: R<2>;
		let t2 = bits(&t0);
		if t2.count_ones() <= 2 {
			let mut t3 = [0u32; 8];
			let mut t4 = t2;
			while t4 != 0 {
				let j = t4.trailing_zeros() as usize;
				t4 &= t4 - 1;
				let t5 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), a1, a0);
				t3[j] = t5;
			}
			t1 = regs2(t3);
		} else {
			let t6 = i39bde8eeb991a296(l, lid0, t0, a1, a0);
			t1 = splat(t6);
		}
		let t7 = splat(x2);
		let t8 = clt_r(t7, t1);
		t0 = t0 & t8;
		if !any(&t0) { break; }
		let t9: R<2>;
		let t10 = bits(&t0);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 8];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i810d499c41928af9(l, lid0, splat(u32::MAX), a0, x2);
				t11[j] = t13;
			}
			t9 = regs2(t11);
		} else {
			let t14 = i810d499c41928af9(l, lid0, t0, a0, x2);
			t9 = splat(t14);
		}
		x3 = t9;
		let t15 = splat(4u32);
		let t16 = x3 + t15;
		let t17 = ix_on(t0, t16);
		x4 = ld_u32(a1 as *const u8, t17, 1);
		let t18 = ix_on(t0, x3);
		let t19 = ld_u32(a1 as *const u8, t18, 1);
		let t20 = splat(2u32);
		let t21 = ceq_r(t19, t20);
		let t22 = splat(255u32);
		let t23 = x4 & t22;
		let t24 = splat(a2);
		let t25 = ceq_r(t23, t24);
		let t26 = t21 & t25;
		let t27: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
		let t28 = t27 & t22;
		let t29 = splat(x1);
		let t30 = ceq_r(t28, t29);
		let t31 = t26 & t30;
		let t32 = t0 & t31;
		{
			let t33 = splat(x2);
			res = bsl_r(t32, t33, res);
			live = live & !t32;
		}
		let t34 = t0 & live;
		let t35 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t36 = splat(4294967295u32);
		res = bsl_r(live, t36, res);
		live = live & !live;
	}
	res
}

/// `probe_open_below`.
pub(super) unsafe fn i8389d2c68215f982(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> R<2> {
    let a0: u32 = (x1.wrapping_add(56usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x1.wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x1.wrapping_add(44usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(48usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x1 as *const *const u8).read_unaligned();
	let mut x2: u32 = 0;
	let mut x11: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: *const u8 = core::ptr::null();
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x14, mut x17, mut x18, mut x19, mut x20] = [Z2; 14];
	let mut x13 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if (((x0.wrapping_add(184usize) as *const u32).read_unaligned()) == (4294967295u32)) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x2 = (x0.wrapping_add(136usize) as *const u32).read_unaligned();
	x3 = Z2;
	let mut t0 = live;
	loop {
		let t1 = splat(x2);
		let t2 = clt_r(x3, t1);
		let t3 = splat(a0);
		let t4 = clt_r(x3, t3);
		let t5 = t2 & t4;
		let t6 = t0 & t5;
		let mut t7: R<2> = t5;
		if any(&t6) {
			let t8 = ix_on(t6, x3);
			let t9 = ld_u8(a1 as *const u8, t8, 1);
			let t10: R<2>;
			let t11 = bits(&t6);
			if t11.count_ones() <= 2 {
				let t12 = words2(x3);
				let mut t13 = [0u32; 8];
				let mut t14 = t11;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), x0, t12[j]);
					t13[j] = t15;
				}
				t10 = regs2(t13);
			} else {
				let t16 = splat64(x0 as usize as u64);
				t10 = icf0024cbfeca44f8(l, lid0, t6, t16, x3);
			}
			let t17 = ceq_r(t9, t10);
			t7 = bsl_r(t6, t17, t7);
		}
		t0 = t0 & t7;
		if !any(&t0) { break; }
		let t18 = x3;
		x3 = x3 - t0;
	}
	let t19 = splat(x2);
	let t20 = ceq_r(x3, t19);
	let t21 = splat(if x2 < a0 { u32::MAX } else { 0 });
	let t22 = t20 & t21;
	let t23 = splat(if ((a1.wrapping_add((x2 as u64) as usize) as *const u8).read_unaligned() as u32) == (x0.wrapping_add(184usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
	let t24 = t22 & t23;
	let t25 = live & t24;
	if any(&t25) {
		x4 = splat(a2);
		let t26 = splat(a3);
		x5 = t26;
		let mut t27 = t25;
		loop {
			let t28 = clt_r(x4, x5);
			t27 = t27 & t28;
			if !any(&t27) { break; }
			let t29 = x4 + x5;
			x6 = R(core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32(-1))));
			let t30 = splat64(x0 as usize as u64);
			let t31 = splat(x2);
			let t32 = i0bf7bf38402a93be(l, lid0, t27, t30, x1, x6, t31);
			let t33 = splat(0i32 as u32);
			let t34: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t32[r]), vreinterpretq_s32_u32(t33[r]))));
			let t35 = t27 & t34;
			{
				let t36 = splat(1u32);
				let t37 = x6 + t36;
				x4 = bsl_r(t35, t37, x4);
			}
			let t38 = t27 & !t34;
			{
				x5 = bsl_r(t38, x6, x5);
			}
		}
		x7 = x4;
		x5 = t26;
		let mut t39 = t25;
		loop {
			let t40 = clt_r(x4, x5);
			t39 = t39 & t40;
			if !any(&t39) { break; }
			let t41 = x4 + x5;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t41[r], vdupq_n_s32(-1))));
			let t42 = splat64(x0 as usize as u64);
			let t43 = splat(x2);
			let t44 = i0bf7bf38402a93be(l, lid0, t39, t42, x1, x8, t43);
			let t45 = splat(0i32 as u32);
			let t46: R<2> = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t44[r]), vreinterpretq_s32_u32(t45[r]))));
			let t47 = t39 & t46;
			{
				let t48 = splat(1u32);
				let t49 = x8 + t48;
				x4 = bsl_r(t47, t49, x4);
			}
			let t50 = t39 & !t46;
			{
				x5 = bsl_r(t50, x8, x5);
			}
		}
		x9 = x4;
		x4 = x7;
		x5 = x9;
		let mut t51 = t25;
		loop {
			let t52 = clt_r(x4, x5);
			t51 = t51 & t52;
			if !any(&t51) { break; }
			let t53 = x4 + x5;
			x10 = R(core::array::from_fn(|r| vshlq_u32(t53[r], vdupq_n_s32(-1))));
			let t54 = splat((x0.wrapping_add(184usize) as *const u32).read_unaligned());
			let t55 = iafd14c18336caf38(l, lid0, t51, x1, x10, t54);
			let t56 = lt64s(t55, splat64((x0.wrapping_add(192usize) as *const i64).read_unaligned() as u64));
			let t57 = t51 & t56;
			{
				let t58 = splat(1u32);
				let t59 = x10 + t58;
				x4 = bsl_r(t57, t59, x4);
			}
			let t60 = t51 & !t56;
			{
				x5 = bsl_r(t60, x10, x5);
			}
		}
		if any(&t25) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(0u32); }
		if any(&t25) { (x0.wrapping_add(168usize) as *mut u32).write_unaligned(x2); }
		let t61 = bits(&t25);
		if t61 != 0 {
		    let j = 31 - t61.leading_zeros() as usize;
		    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(words2(x7)[j]);
		}
		let t62 = bits(&t25);
		if t62 != 0 {
		    let j = 31 - t62.leading_zeros() as usize;
		    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(words2(x4)[j]);
		}
		let t63 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t25, t63, res);
		live = live & !t25;
	}
	if any(&live) {
		x11 = 0u32;
		let t64: R<2>;
		let t65 = bits(&live);
		if t65.count_ones() <= 2 {
			let mut t66 = [0u32; 8];
			let mut t67 = t65;
			while t67 != 0 {
				let j = t67.trailing_zeros() as usize;
				t67 &= t67 - 1;
				let t68 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), x1);
				t66[j] = t68;
			}
			t64 = regs2(t66);
		} else {
			let t69 = i8eb4362199b4fe16(l, lid0, live, x1);
			t64 = splat(t69);
		}
		x12 = t64;
		let mut t70 = live;
		loop {
			let t71 = splat(x11);
			let t72 = clt_r(t71, x12);
			t70 = t70 & t72;
			if !any(&t70) { break; }
			let mut t73 = Z2;
			let t74: R<4>;
			let t75 = bits(&t70);
			if t75.count_ones() <= 2 {
				let mut t76 = [0u32; 16];
				let mut t77 = t75;
				while t77 != 0 {
					let j = t77.trailing_zeros() as usize;
					t77 &= t77 - 1;
					let t78 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), x1, x11);
					let t79: u64 = t78 as usize as u64;
					t76[j] = t79 as u32;
					t76[8 + j] = (t79 >> 32) as u32;
				}
				t74 = regs4(t76);
			} else {
				let t80 = ic74a0ba20f882411(l, lid0, t70, x1, x11);
				t74 = splat64(t80 as usize as u64);
			}
			x13 = t74;
			let t81 = addrs_w(x13, t70);
			let t82 = x13 + splat64(4u64);
			let t83: [usize; 8] = core::array::from_fn(|j| t81[j].wrapping_add(4u64 as u64 as usize));
			let t84 = ldj_u32(|j| (t83[j] as *const u8) as *const u8);
			let t85 = splat(2u32);
			let t86 = ceq_r(t84, t85);
			let t87 = x13 + splat64(0u64);
			let t88: [usize; 8] = core::array::from_fn(|j| t81[j].wrapping_add(0u64 as u64 as usize));
			let t89 = ldj_u32(|j| (t88[j] as *const u8) as *const u8);
			let t90 = splat(x2);
			let t91 = cgt_r(t89, t90);
			let t92 = t86 & t91;
			let t93 = t70 & t92;
			let mut t94: R<2> = t92;
			if any(&t93) {
				let t95: R<2>;
				let t96 = bits(&t93);
				if t96.count_ones() <= 2 {
					let t97 = words4(x13);
					let mut t98 = [0u32; 8];
					let mut t99 = t96;
					while t99 != 0 {
						let j = t99.trailing_zeros() as usize;
						t99 &= t99 - 1;
						let t100 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t97[8 + j] as u64) << 32 | t97[j] as u64) as usize as *const u8, x2);
						t98[j] = t100;
					}
					t95 = regs2(t98);
				} else {
					let t101 = splat(x2);
					t95 = ifb0d6a70d95b3f3a(l, lid0, t93, x13, t101);
				}
				let t102 = splat((x0.wrapping_add(184usize) as *const u32).read_unaligned());
				let t103 = ceq_r(t95, t102);
				t94 = bsl_r(t93, t103, t94);
			}
			x14 = t94;
			x15 = 0u32;
			let mut t104 = t70;
			loop {
				let t105: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x15 < x2 { u32::MAX } else { 0 }), x14[r])));
				t104 = t104 & t105;
				if !any(&t104) { break; }
				let t106: R<2>;
				let t107 = bits(&t104);
				if t107.count_ones() <= 2 {
					let t108 = words4(x13);
					let mut t109 = [0u32; 8];
					let mut t110 = t107;
					while t110 != 0 {
						let j = t110.trailing_zeros() as usize;
						t110 &= t110 - 1;
						let t111 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t108[8 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8, x15);
						t109[j] = t111;
					}
					t106 = regs2(t109);
				} else {
					let t112 = splat(x15);
					t106 = ifb0d6a70d95b3f3a(l, lid0, t104, x13, t112);
				}
				let t113: R<2>;
				let t114 = bits(&t104);
				if t114.count_ones() <= 2 {
					let mut t115 = [0u32; 8];
					let mut t116 = t114;
					while t116 != 0 {
						let j = t116.trailing_zeros() as usize;
						t116 &= t116 - 1;
						let t117 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), x0, x15);
						t115[j] = t117;
					}
					t113 = regs2(t115);
				} else {
					let t118 = i4d6c91b83dbac2f6(l, lid0, t104, x0, x15);
					t113 = splat(t118);
				}
				let t119 = ceq_r(t106, t113);
				x14 = bsl_r(t104, t119, x14);
				let t120 = t104 & live;
				let t121 = x15;
				x15 = x15.wrapping_add(1u32);
			}
			let t122 = !x14;
			let t123 = t70 & t122;
			if any(&t123) {
				t73 = t73 | t123;
			}
			let t124: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t70[r], live[r]), t73[r])));
			if any(&t124) {
				if any(&t124) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(4u32); }
				if ((x2) != (0u32)) {
					let t125 = splat64(x0 as usize as u64);
					i861a343857d6449d(l, lid0, t124, t125, x13);
				} else {
					x16 = a4;
					let t126 = x13 - splat64((x16 as usize as i64) as u64);
					let t127: u64 = 1i64 as u64;
					let t128 = splat(t127 as u32);
					let t129 = splat((t127 >> 32) as u32);
					let (mut t130xl, mut t130xh, mut t130yl, mut t130yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
					vst1q_u32(t130xl.as_mut_ptr().add(0), t126[0]); vst1q_u32(t130xh.as_mut_ptr().add(0), t126[2]); vst1q_u32(t130yl.as_mut_ptr().add(0), t128[0]); vst1q_u32(t130yh.as_mut_ptr().add(0), t129[0]);
					vst1q_u32(t130xl.as_mut_ptr().add(4), t126[1]); vst1q_u32(t130xh.as_mut_ptr().add(4), t126[3]); vst1q_u32(t130yl.as_mut_ptr().add(4), t128[1]); vst1q_u32(t130yh.as_mut_ptr().add(4), t129[1]);
					for j in 0..8 { let q = (((t130xh[j] as u64) << 32 | t130xl[j] as u64) as i64).checked_div(((t130yh[j] as u64) << 32 | t130yl[j] as u64) as i64).unwrap_or(0) as u64; t130xl[j] = q as u32; t130xh[j] = (q >> 32) as u32; }
					let t131: R<2> = R([vld1q_u32(t130xl.as_ptr().add(0)), vld1q_u32(t130xl.as_ptr().add(4))]);
					let t132: R<2> = R([vld1q_u32(t130xh.as_ptr().add(0)), vld1q_u32(t130xh.as_ptr().add(4))]);
					let t133 = cat_w(t131, t132);
					x17 = lo(t133);
					let t134 = splat(40u32);
					let t135 = x17 + t134;
					let t136: R<2>;
					let t137 = bits(&t124);
					if t137.count_ones() <= 2 {
						let t138 = words2(t135);
						let mut t139 = [0u32; 8];
						let mut t140 = t137;
						while t140 != 0 {
							let j = t140.trailing_zeros() as usize;
							t140 &= t140 - 1;
							let t141 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x16, t138[j], 4u32);
							t139[j] = t141;
						}
						t136 = regs2(t139);
					} else {
						let t142 = splat64(x16 as usize as u64);
						t136 = i1c43e472eaa43ec5(l, lid0, t124, t142, t135, 4u32);
					}
					let t143 = bits(&t124);
					if t143 != 0 {
					    let j = 31 - t143.leading_zeros() as usize;
					    (x0.wrapping_add(172usize) as *mut u32).write_unaligned(words2(t136)[j]);
					}
					if any(&t124) { (x0.wrapping_add(160usize) as *mut u32).write_unaligned(0u32); }
					let t144 = x17 + t134;
					let t145: R<2>;
					let t146 = bits(&t124);
					if t146.count_ones() <= 2 {
						let t147 = words2(t144);
						let mut t148 = [0u32; 8];
						let mut t149 = t146;
						while t149 != 0 {
							let j = t149.trailing_zeros() as usize;
							t149 &= t149 - 1;
							let t150 = i73dce52077d13813(l, lid0, splat(u32::MAX), x16, t147[j]);
							t148[j] = t150;
						}
						t145 = regs2(t148);
					} else {
						let t151 = splat64(x16 as usize as u64);
						t145 = ie9d32d32f2cbad6b(l, lid0, t124, t151, t144);
					}
					let t152 = bits(&t124);
					if t152 != 0 {
					    let j = 31 - t152.leading_zeros() as usize;
					    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(words2(t145)[j]);
					}
				}
				x18 = splat((x0.wrapping_add(160usize) as *const u32).read_unaligned());
				x19 = splat((x0.wrapping_add(164usize) as *const u32).read_unaligned());
				let mut t153 = t124;
				loop {
					let t154 = clt_r(x18, x19);
					t153 = t153 & t154;
					if !any(&t153) { break; }
					let t155 = x18 + x19;
					x20 = R(core::array::from_fn(|r| vshlq_u32(t155[r], vdupq_n_s32(-1))));
					let t156: R<2>;
					let t157 = bits(&t153);
					if t157.count_ones() <= 2 {
						let t158 = words2(x20);
						let mut t159 = [0u32; 8];
						let mut t160 = t157;
						while t160 != 0 {
							let j = t160.trailing_zeros() as usize;
							t160 &= t160 - 1;
							let t161 = i7edaf2175777dc02(l, lid0, splat(u32::MAX), x0, t158[j]);
							t159[j] = t161;
						}
						t156 = regs2(t159);
					} else {
						let t162 = splat64(x0 as usize as u64);
						t156 = if3e458982472362b(l, lid0, t153, t162, x20);
					}
					let t163 = splat((x0.wrapping_add(184usize) as *const u32).read_unaligned());
					let t164 = iafd14c18336caf38(l, lid0, t153, x1, t156, t163);
					let t165 = lt64s(t164, splat64((x0.wrapping_add(192usize) as *const i64).read_unaligned() as u64));
					let t166 = t153 & t165;
					{
						let t167 = splat(1u32);
						let t168 = x20 + t167;
						x18 = bsl_r(t166, t168, x18);
					}
					let t169 = t153 & !t165;
					{
						x19 = bsl_r(t169, x20, x19);
					}
				}
				let t170 = bits(&t124);
				if t170 != 0 {
				    let j = 31 - t170.leading_zeros() as usize;
				    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(words2(x18)[j]);
				}
				let t171 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t124, t171, res);
				live = live & !t124;
			}
			let t172 = t70 & live;
			let t173 = x11;
			x11 = x11.wrapping_add(1u32);
			t70 = t70 & live;
		}
		if any(&live) {
			let t174 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t174, res);
			live = live & !live;
		}
	}
	res
}

/// `probe_of`.
pub(super) unsafe fn i83a36e73de56c0f6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32, x3: R<4>) -> [[u8; 200]; 8] {
	let mut x4 = [[0u8; 200]; 8];
	let mut live = k;
	let mut res: [[u8; 200]; 8] = [[0u8; 200]; 8];
	if !any(&live) { return res; }
	let t0 = i861fa077bfc2d100(l, lid0, live, x0, x1);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	let t2 = splat(1u32);
	let t3 = iota(0u32);
	let t4 = words2(t3);
	stj_u32(live, t2, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t4[j] as usize * 200));
	let t5 = splat64(x2 as u64);
	let t6 = words2(t3);
	stj_u64(live, t5, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t6[j] as usize * 200));
	let t7 = words2(t3);
	stj_u64(live, x3, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t7[j] as usize * 200));
	for j in 0..8 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `wave_semi_scan_inner`.
pub(super) unsafe fn i83c194e1870bf432(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
				if (((x20).wrapping_shr((28u32) as u32)) != (3u32)) {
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
		i6d204e5f9f891431(l, lid0, live, x11, x12, t24, x13, x18, 3u32);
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
				if (((x29).wrapping_shr((28u32) as u32)) != (3u32)) {
					break 't26;
				}
				let t28 = i9568d7140582a59f(l, lid0, live, x11, x12, x28, x18);
				if t28 {
					let t29 = i42df9b8a8d868343(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t29 as u64) as usize) as *mut u32).write_unaligned(805306368u32 | x27);
					x27 = x27.wrapping_add(x29 & 268435455u32);
				} else {
					let t30 = i42df9b8a8d868343(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t30 as u64) as usize) as *mut u32).write_unaligned(805306368u32 | x26);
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
		let mut t32: bool = 3u32 == 1u32;
		if !t32 {
			t32 = 3u32 == 2u32;
		}
		let mut t33: bool = t32;
		if !t33 {
			t33 = 3u32 == 3u32;
		}
		if t33 {
			(x25.wrapping_add(336usize) as *mut u64).write_unaligned((x25.wrapping_add(336usize) as *const u64).read_unaligned().wrapping_add(x16 as u64));
		}
	}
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

