//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `parts_seal`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81ec4e14c373c70c(l: &Launch, lid0: u32, x0: *const u8, mut x1: R<1>, x2: u32, x3: u32, arg29: *const u8) -> R<1> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x5, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15, mut x19, mut x20_0, mut x20_4] = [Z1; 10];
	let [mut x13, mut x14, mut x18] = [Z2; 3];
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let t0 = i746938c2b4126d0b(l, lid0, splat(u32::MAX), x1, x2, arg29);
	x1 = splat(t0);
	let t1 = splat(1u32);
	x5 = t1;
	let mut t2 = live;
	loop {
		let t3 = bits(&t2);
		if t3.count_ones() <= 2 {
			let mut t4 = t3;
			while t4 != 0 {
				let j = t4.trailing_zeros() as usize;
				t4 &= t4 - 1;
				let t5 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut x1_j: u32 = t5[j];
				let t6 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut x5_j: u32 = t6[j];
				loop {
					if !(x5_j < x1_j) { break; }
					x5_j = x5_j.wrapping_shl(1u32 as u32);
				}
				let mut t7 = words1(x5);
				t7[j] = x5_j as u32;
				x5 = regs1(t7);
			}
			break;
		}
		let t8: R<1> = R([vcltq_u32(x5[0], x1[0])]);
		t2 = R([vandq_u32(t2[0], t8[0])]);
		if !any(&t2) { break; }
		let t9: R<1> = R([vshlq_u32(x5[0], vdupq_n_s32((1u32 & 31) as i32))]);
		x5 = R([vbslq_u32(t2[0], t9[0], x5[0])]);
	}
	x6 = 2u32;
	let mut t10 = live;
	loop {
		let t11 = splat(x6);
		let t12: R<1> = R([vcleq_u32(t11[0], x5[0])]);
		t10 = R([vandq_u32(t10[0], t12[0])]);
		if !any(&t10) { break; }
		let mut t13 = Z1;
		x7 = x6.wrapping_shr(1u32 as u32);
		't14: loop {
			if !(x7 > 0u32) { break; }
			let t15 = iota(x2);
			x8 = R([vbslq_u32(t10[0], t15[0], x8[0])]);
			let mut t16 = t10;
			loop {
				let t17: R<1> = R([vshlq_u32(x5[0], vdupq_n_s32(-1))]);
				let t18: R<1> = R([vcltq_u32(x8[0], t17[0])]);
				t16 = R([vandq_u32(t16[0], t18[0])]);
				if !any(&t16) { break; }
				let mut t19 = Z1;
				let t20 = splat(x7);
				let mut t21x = [0u32; 16];
				let mut t21y = [0u32; 16];
				for r in 0..1 { vst1q_u32(t21x.as_mut_ptr().add(16 * r), x8[r]); vst1q_u32(t21y.as_mut_ptr().add(16 * r), t20[r]); }
				for j in 0..16 { t21x[j] = (t21x[j] as u32).checked_div(t21y[j] as u32).unwrap_or(0) as u32; }
				x9 = R([vld1q_u32(t21x.as_ptr().add(0))]);
				let t22 = splat(x7);
				let mut t23x = [0u32; 16];
				let mut t23y = [0u32; 16];
				for r in 0..1 { vst1q_u32(t23x.as_mut_ptr().add(16 * r), x8[r]); vst1q_u32(t23y.as_mut_ptr().add(16 * r), t22[r]); }
				for j in 0..16 { t23x[j] = (t23x[j] as u32).checked_rem(t23y[j] as u32).unwrap_or(0) as u32; }
				x10 = R([vld1q_u32(t23x.as_ptr().add(0))]);
				let t24: R<1>;
				if ((x7) == ((x6).wrapping_shr((1u32) as u32))) {
					let t25 = splat(x6);
					let t26: R<1> = R([vmulq_u32(x9[0], t25[0])]);
					t24 = R([vaddq_u32(t26[0], x10[0])]);
				} else {
					let t27 = splat(2u32);
					let t28: R<1> = R([vmulq_u32(x9[0], t27[0])]);
					let t29 = splat(x7);
					let t30: R<1> = R([vmulq_u32(t28[0], t29[0])]);
					t24 = R([vaddq_u32(t30[0], x10[0])]);
				}
				x11 = t24;
				let t31: R<1>;
				if ((x7) == ((x6).wrapping_shr((1u32) as u32))) {
					let t32 = splat(x6);
					let t33: R<1> = R([vmulq_u32(x9[0], t32[0])]);
					let t34 = splat(x6);
					let t35: R<1> = R([vaddq_u32(t33[0], t34[0])]);
					let t36: R<1> = R([vsubq_u32(t35[0], t1[0])]);
					t31 = R([vsubq_u32(t36[0], x10[0])]);
				} else {
					let t37 = splat(x7);
					t31 = R([vaddq_u32(x11[0], t37[0])]);
				}
				x12 = t31;
				let t38: R<1> = R([vcgeq_u32(x12[0], x1[0])]);
				let t39: R<1> = R([vandq_u32(t16[0], t38[0])]);
				if any(&t39) {
					t19 = R([vorrq_u32(t19[0], t39[0])]);
				}
				let t40: R<1> = R([vbicq_u32(vandq_u32(t16[0], live[0]), t19[0])]);
				if any(&t40) {
					let t41 = splat(8u32);
					let t42: R<1> = R([vmulq_u32(t41[0], x11[0])]);
					let t43 = splat(336u32);
					let t44: R<1> = R([vaddq_u32(t43[0], t42[0])]);
					let t45 = ix_on(t40, t44);
					x13 = ld_u64(x0 as *const u8, t45, 1);
					let t46: R<1> = R([vmulq_u32(t41[0], x12[0])]);
					let t47: R<1> = R([vaddq_u32(t43[0], t46[0])]);
					let t48 = ix_on(t40, t47);
					x14 = ld_u64(x0 as *const u8, t48, 1);
					let t49 = lt64s(x14, x13);
					let t50: R<1> = R([vandq_u32(t40[0], t49[0])]);
					{
						let t51: R<1> = R([vmulq_u32(t41[0], x11[0])]);
						let t52: R<1> = R([vaddq_u32(t43[0], t51[0])]);
						let t53 = words1(t52);
						stj_u64(t50, x14, |j| (x0 as *mut u8).add(t53[j] as usize * 1));
						let t54: R<1> = R([vmulq_u32(t41[0], x12[0])]);
						let t55: R<1> = R([vaddq_u32(t43[0], t54[0])]);
						let t56 = words1(t55);
						stj_u64(t50, x13, |j| (x0 as *mut u8).add(t56[j] as usize * 1));
					}
				}
				let t57: R<1> = R([vandq_u32(t16[0], live[0])]);
				let t58 = splat(x3);
				let t59: R<1> = R([vaddq_u32(x8[0], t58[0])]);
				x8 = R([vbslq_u32(t57[0], t59[0], x8[0])]);
			}
			i1524a186ede64168(l, lid0, t10);
			x7 = x7.wrapping_shr(1u32 as u32);
		}
		let t60: R<1> = R([vandq_u32(t10[0], live[0])]);
		x6 = x6.wrapping_shl(1u32 as u32);
	}
	let t61 = Z1;
	x15 = t61;
	x16 = 0u32;
	let mut t62 = live;
	loop {
		let t63 = splat(x16);
		let t64: R<1> = R([vcltq_u32(t63[0], x1[0])]);
		t62 = R([vandq_u32(t62[0], t64[0])]);
		if !any(&t62) { break; }
		x17 = x2.wrapping_add(x16);
		let t65 = iota(x17);
		let t66: R<1> = R([vcltq_u32(t65[0], x1[0])]);
		let mut t67 = Z2;
		let t68: R<1> = R([vandq_u32(t62[0], t66[0])]);
		let t69: R<1> = R([vbicq_u32(t62[0], t66[0])]);
		if any(&t68) {
			let t70: R<2>;
			if (8u32) == 8u32 && ((x17.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 15 * ((8u32) as u64) <= u32::MAX as u64 && all(&t68) {
				let t71 = (x0 as *const u8).add((x17.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
				let t72 = vld2q_u32((t71 as *const u32).add(0));
				t70 = R([t72.0, t72.1]);
			} else {
				let mut t73 = Z2;
				if ((x17.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 15 * ((8u32) as u64) <= u32::MAX as u64 && all(&t68) {
					let t74 = (x0 as *const u8).add((x17.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
					let t75 = (8u32 as usize) * 1;
					t73 = ldj_u64(|j| t74.add(j * t75) as *const u8);
				} else {
					let t76: R<1> = R([vmlaq_u32(vdupq_n_u32(x17.wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
					let t77 = ix_on(t68, t76);
					t73 = ld_u64(x0 as *const u8, t77, 1);
				}
				t70 = t73;
			}
			t67 = R(core::array::from_fn(|r| vbslq_u32(t68[0], t70[r], t67[r])));
		}
		{
			let t78 = splat64(0i64 as u64);
			t67 = R(core::array::from_fn(|r| vbslq_u32(t69[0], t78[r], t67[r])));
		}
		x18 = t67;
		let t79: R<1> = R([vcltq_u32(t65[0], x1[0])]);
		let t80: R<2>;
		if (8u32) == 8u32 && ((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 15 * ((8u32) as u64) <= u32::MAX as u64 && all(&t62) {
			let t81 = (x0 as *const u8).add((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
			let t82 = vld2q_u32((t81 as *const u32).add(0));
			t80 = R([t82.0, t82.1]);
		} else {
			let mut t83 = Z2;
			if ((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 15 * ((8u32) as u64) <= u32::MAX as u64 && all(&t62) {
				let t84 = (x0 as *const u8).add((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
				let t85 = (8u32 as usize) * 1;
				t83 = ldj_u64(|j| t84.add(j * t85) as *const u8);
			} else {
				let t86: R<1> = R([vmlaq_u32(vdupq_n_u32(x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
				let t87 = ix_on(t62, t86);
				t83 = ld_u64(x0 as *const u8, t87, 1);
			}
			t80 = t83;
		}
		let t88 = ne64(t80, x18);
		let t89: R<1> = R([vceqq_u32(t65[0], t61[0])]);
		let t90: R<1> = R([vorrq_u32(t89[0], t88[0])]);
		x19 = R([vandq_u32(t79[0], t90[0])]);
		let mut t91 = Z1;
		let t92: R<1> = R([vandq_u32(t62[0], x19[0])]);
		let t93: R<1> = R([vbicq_u32(t62[0], x19[0])]);
		{
			t91 = R([vbslq_u32(t92[0], t1[0], t91[0])]);
		}
		{
			t91 = R([vbslq_u32(t93[0], t61[0], t91[0])]);
		}
		let t94 = i5f9cdb7de8d76d07(l, lid0, t62, t91, x2, x3, arg29);
		let t95 = iota(0u32);
		let t96 = ix_on(t62, t95);
		x20_0 = ld_u32((t94.as_ptr() as *const u8) as *const u8, t96, 8);
		let t97 = ix_on(t62, t95);
		x20_4 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(4) as *const u8, t97, 8);
		i1524a186ede64168(l, lid0, t62);
		let t98: R<1> = R([vandq_u32(t62[0], x19[0])]);
		{
			let t99: R<1> = R([vaddq_u32(x15[0], x20_0[0])]);
			let t100 = splat(8u32);
			let t101: R<1> = R([vmulq_u32(t100[0], t99[0])]);
			let t102 = splat(336u32);
			let t103: R<1> = R([vaddq_u32(t102[0], t101[0])]);
			let t104 = words1(t103);
			stj_u64(t98, x18, |j| (x0 as *mut u8).add(t104[j] as usize * 1));
		}
		let t105: R<1> = R([vaddq_u32(x15[0], x20_4[0])]);
		x15 = R([vbslq_u32(t62[0], t105[0], x15[0])]);
		i1524a186ede64168(l, lid0, t62);
		let t106: R<1> = R([vandq_u32(t62[0], live[0])]);
		x16 = x16.wrapping_add(x3);
	}
	if (((x2) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 15))) {
	} else {
		let t107 = iota(x2);
		let t108: R<1> = R([vceqq_u32(t107[0], t61[0])]);
		let t109: R<1> = R([vandq_u32(live[0], t108[0])]);
		{
			let t110 = splat(8u32);
			let t111: R<1> = R([vmulq_u32(t110[0], x15[0])]);
			let t112 = splat(16u32);
			let t113: R<1> = R([vaddq_u32(t112[0], t111[0])]);
			let t114 = core::mem::transmute::<R<1>, [u32; 16]>(t113);
			let t115 = bits(&t109);
			if t115 != 0 { let j = 31 - t115.leading_zeros() as usize; (x0.wrapping_add(320usize) as *mut u64).write_unaligned((t114[j] as usize).wrapping_mul(1) as u64); }
			let t116 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
			let t117 = bits(&t109);
			if t117 != 0 { let j = 31 - t117.leading_zeros() as usize; (x0.wrapping_add(328usize) as *mut u64).write_unaligned((t116[j] as usize).wrapping_mul(1) as u64); }
		}
	}
	res = x15;
	return res;
}

/// `cache_reindex`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82f4f665ae52fb72(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i12904d9fceec0513(l, lid0, live, x0);
	if !(t0) {
		return;
	}
	let t1 = icdebbcf750390b4c(l, lid0, live, x0);
	x1 = 2u32.wrapping_mul(t1);
	x2 = 384u32.wrapping_add((x0.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
	let t2: u32;
	if ((x1) > (16u32)) {
		t2 = x1;
	} else {
		t2 = 16u32;
	}
	x1 = t2;
	(x0.wrapping_add((x2 as u64) as usize) as *mut u32).write_unaligned(0u32);
	(x0.wrapping_add((x2.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(5u32);
	x3 = 0u32;
	loop {
		if !(x3 < 4u32) { break; }
		(x0.wrapping_add((x2 as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x3) as u64) as usize) as *mut u16).write_unaligned(0u16);
		let t3 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	(x0.wrapping_add((x2.wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(x1);
	(x0.wrapping_add((x2.wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		(x0.wrapping_add((x2.wrapping_add(32u32).wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *mut u32).write_unaligned(0u32);
		let t4 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	(x0.wrapping_add(352usize) as *mut u64).write_unaligned(x2.wrapping_add(32u32).wrapping_add(4u32.wrapping_mul(x1)).wrapping_sub(384u32) as u64);
	(x0.wrapping_add(360usize) as *mut u64).write_unaligned(x2 as u64);
	(x0.wrapping_add(368usize) as *mut u64).write_unaligned(0u64);
	x5 = 384u32;
	loop {
		if !(x5 < x2) { break; }
		let mut t5: bool = (x0.wrapping_add((x5.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() <= 4u32;
		if t5 {
			t5 = (x0.wrapping_add((x5 as u64) as usize) as *const u32).read_unaligned() != 4294967295u32;
		}
		if t5 {
			id6889acb74cad66e(l, lid0, live, x0, x5);
		}
		x5 = icfbf9a2ce19e136f(l, lid0, live, x0, x5);
	}
}

/// `runs_sign`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i831f1dd950df02ec(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x0.wrapping_add(600usize) as *const u64).read_unaligned().wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *const i32).read_unaligned();
	return res;
}

/// `order_rank_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8356c93e4887a387(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_92: u32 = 0;
	let mut x6_120: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i862f2b8e72c398b1(l, lid0, live, x0, x1, x2);
	x6_92 = (t0.as_ptr().wrapping_add(92) as *const u32).read_unaligned();
	x6_120 = (t0.as_ptr().wrapping_add(120) as *const bool).read_unaligned();
	x7 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_120 {
		t1 = 0u32;
	} else {
		t1 = x6_92;
	}
	res = t1;
	return res;
}

/// `layer_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i837d91e9cd817935(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 280);
	i08f10f040bc01b3c(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 280);
	res = ifcc406ae282bdf4e(l, lid0, live, t4, x1, x2);
	return res;
}

/// `merge_passes_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i843492d8a8622af4(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, x27: u32, x28: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let [mut x34_16, mut x34_20] = [Z1; 2];
	let mut x34_0 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x30 = ia633b00d1c38c00e(l, lid0, arg5, x3, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(16u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = i68b1b0592c76ad56(l, lid0, live, t0.as_ptr(), arg1, arg2, 0i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = i10ec81a4ee76e698(l, lid0, live, t13, t16);
		let t18 = ix_on(live, t14);
		x34_0 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t18, 64);
		let t19 = addrs_w(x34_0, live);
		let t20 = ix_on(live, t14);
		x34_16 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16) as *const u8, t20, 64);
		let t21 = ix_on(live, t14);
		x34_20 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(20) as *const u8, t21, 64);
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t22 = ix_on(live, t14);
		let t23 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t22, 208);
		iff3faa25481d5491(l, lid0, live, t12.as_ptr() as *const u8, 0u32, x34_0, 12u32, x34_0, x34_16, x34_20, t23, x32);
	}
}

/// `room_of_room_of_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i843c3be482c033af(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			x29 = 0u32;
			loop {
				if !(x29 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x30 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t5 = splat(if (x30.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t6: R<1>;
					let t7 = bits(&live);
					let mut t8 = [0u32; 16];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t8[j] = if t10 { u32::MAX } else { 0 };
					}
					t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
					t5 = R([vmvnq_u32(t6[0])]);
				}
				x32 = t5;
				let t11: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t11) {
					(x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t12 = Z1;
				let t13: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t14: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t13) {
					let t15: R<1>;
					let t16 = bits(&t13);
					if t16.count_ones() <= 2 {
						let mut t17 = [0u32; 16];
						let mut t18 = t16;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t20: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t21: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23 = i8bff8d4eea6e9b1b(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, x3, t21, t22);
							t17[j] = t23;
						}
						t15 = core::mem::transmute::<[u32; 16], R<1>>(t17);
					} else {
						let t24: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t26: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = i8bff8d4eea6e9b1b(l, lid0, t13, t0.as_ptr(), t24, t25, x3, t26, t27);
						t15 = splat(t28);
					}
					t12 = R([vbslq_u32(t13[0], t15[0], t12[0])]);
				}
				{
					t12 = R([vbslq_u32(t14[0], t2[0], t12[0])]);
				}
				let t29 = bits(&live);
				let t30 = core::mem::transmute::<R<1>, [u32; 16]>(t12);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					i64171258a33c2bed(l, lid0, x30, x3, t30[j]);
				}
				let t32 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t33 = bits(&live);
			let mut t34 = t33;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `clif_f16_side`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85cae3e35407c01c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: u32, x4: R<1>) -> R<2> {
	let mut x17: u64 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x19, mut x20, mut x24, mut x25, mut x26, mut x27] = [Z1; 18];
	let [mut x18, mut x21, mut x22, mut x23] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	x5 = i3fdfca3265b8e8ff(l, lid0, live, x0, x1, x2, 44u32.wrapping_add(4u32.wrapping_mul(x3)));
	x6 = i3fdfca3265b8e8ff(l, lid0, live, x0, x1, x2, 60u32.wrapping_add(4u32.wrapping_mul(x3)));
	x7 = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(x7[0], t0[0])]);
	let t2 = i6e35aa76efcc5450(l, lid0, live, x0, x1, x2, x6, t1, 4u32);
	x8 = R([t2[0]]);
	let t3: R<1> = R([vmulq_u32(x7[0], t0[0])]);
	let t4: R<1> = R([vaddq_u32(t3[0], t0[0])]);
	let t5 = i6e35aa76efcc5450(l, lid0, live, x0, x1, x2, x6, t4, 4u32);
	x9 = R([t5[0]]);
	let t6 = i3fdfca3265b8e8ff(l, lid0, live, x0, x1, x2, 4u32);
	let t7 = splat(255u32);
	let t8: R<1> = R([vaddq_u32(t6[0], t7[0])]);
	x10 = R([vshlq_u32(t8[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t9: R<1> = R([vmulq_u32(x7[0], t0[0])]);
	let t10: R<1> = R([vsubq_u32(x10[0], t9[0])]);
	x11 = idac1e0f63776b4cc(l, lid0, live, t0, t10);
	let t11: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t12 = splat(3u32);
	x12 = R([vandq_u32(t11[0], t12[0])]);
	let t13 = Z1;
	let t14: R<1> = R([vceqq_u32(x12[0], t13[0])]);
	let mut t15 = Z1;
	let t16: R<1> = R([vandq_u32(live[0], t14[0])]);
	let t17: R<1> = R([vbicq_u32(live[0], t14[0])]);
	{
		t15 = R([vbslq_u32(t16[0], t13[0], t15[0])]);
	}
	if any(&t17) {
		let t18 = splat(1u32);
		let t19: R<1> = R([vsubq_u32(x12[0], t18[0])]);
		let t20 = splat(2u32);
		let t21: R<1> = R([vmulq_u32(t20[0], t19[0])]);
		let t22: R<1> = R([vaddq_u32(x8[0], t21[0])]);
		let t23: R<1>;
		let t24 = bits(&t17);
		if t24.count_ones() <= 2 {
			let t25 = core::mem::transmute::<R<1>, [u32; 16]>(t22);
			let t26 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
			let mut t27 = [0u32; 16];
			let mut t28 = t24;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), t25[j], t26[j]);
				t27[j] = t29;
			}
			t23 = core::mem::transmute::<[u32; 16], R<1>>(t27);
		} else {
			t23 = idac1e0f63776b4cc(l, lid0, t17, t22, x9);
		}
		let t30: R<2>;
		let t31 = bits(&t17);
		if t31.count_ones() <= 2 {
			let t32 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t33 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t34 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let t35 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
			let t36 = core::mem::transmute::<R<1>, [u32; 16]>(t23);
			let mut t37 = [0u32; 32];
			let mut t38 = t31;
			while t38 != 0 {
				let j = t38.trailing_zeros() as usize;
				t38 &= t38 - 1;
				let t39 = i9c6c934080944aa7(l, lid0, splat(u32::MAX), ((t32[16 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, ((t33[16 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8, ((t34[16 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8, t35[j], t36[j], 2u32);
				let t40: u64 = t39;
				t37[j] = t40 as u32;
				t37[16 + j] = (t40 >> 32) as u32;
			}
			t30 = core::mem::transmute::<[u32; 32], R<2>>(t37);
		} else {
			t30 = i6e35aa76efcc5450(l, lid0, t17, x0, x1, x2, x5, t23, 2u32);
		}
		let t41: R<1> = R([t30[0]]);
		t15 = R([vbslq_u32(t17[0], t41[0], t15[0])]);
	}
	x13 = t15;
	let t42 = splat(2u32);
	let t43: R<1> = R([vmulq_u32(t42[0], x12[0])]);
	let t44: R<1> = R([vaddq_u32(x8[0], t43[0])]);
	let t45 = idac1e0f63776b4cc(l, lid0, live, t44, x9);
	let t46 = i6e35aa76efcc5450(l, lid0, live, x0, x1, x2, x5, t45, 2u32);
	x14 = R([t46[0]]);
	let t47: R<1> = R([vmulq_u32(t42[0], x11[0])]);
	x15 = R([vaddq_u32(x8[0], t47[0])]);
	x16 = R([vandq_u32(x4[0], t7[0])]);
	x17 = 9259542123273814144u64;
	let t48: R<1> = R([x16[0]]);
	x18 = cat_w(t48, Z1) * splat64(72340172838076673u64);
	x19 = x13;
	x20 = x13;
	let mut t49 = live;
	loop {
		let t50: R<1> = R([vcltq_u32(x20[0], x14[0])]);
		t49 = R([vandq_u32(t49[0], t50[0])]);
		if !any(&t49) { break; }
		let t51: R<1> = R([vaddq_u32(x15[0], x20[0])]);
		let t52: R<1>;
		let t53 = bits(&t49);
		if t53.count_ones() <= 2 {
			let t54 = core::mem::transmute::<R<1>, [u32; 16]>(t51);
			let t55 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
			let mut t56 = [0u32; 16];
			let mut t57 = t53;
			while t57 != 0 {
				let j = t57.trailing_zeros() as usize;
				t57 &= t57 - 1;
				let t58 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), t54[j], t55[j]);
				t56[j] = t58;
			}
			t52 = core::mem::transmute::<[u32; 16], R<1>>(t56);
		} else {
			t52 = idac1e0f63776b4cc(l, lid0, t49, t51, x9);
		}
		let t59: R<2>;
		let t60 = bits(&t49);
		if t60.count_ones() <= 2 {
			let t61 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t62 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t63 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let t64 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
			let t65 = core::mem::transmute::<R<1>, [u32; 16]>(t52);
			let mut t66 = [0u32; 32];
			let mut t67 = t60;
			while t67 != 0 {
				let j = t67.trailing_zeros() as usize;
				t67 &= t67 - 1;
				let t68 = i9c6c934080944aa7(l, lid0, splat(u32::MAX), ((t61[16 + j] as u64) << 32 | t61[j] as u64) as usize as *const u8, ((t62[16 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, ((t63[16 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], t65[j], 8u32);
				let t69: u64 = t68;
				t66[j] = t69 as u32;
				t66[16 + j] = (t69 >> 32) as u32;
			}
			t59 = core::mem::transmute::<[u32; 32], R<2>>(t66);
		} else {
			t59 = i6e35aa76efcc5450(l, lid0, t49, x0, x1, x2, x5, t52, 8u32);
		}
		x21 = t59;
		let t70 = x21 | splat64(x17);
		let t71 = x18 & splat64(!x17);
		x22 = t70 - t71;
		let t72: R<2> = R(core::array::from_fn(|r| vmvnq_u32(x21[r])));
		let t73 = t72 & x18;
		let t74 = x21 ^ x18;
		let t75 = !t74;
		let t76 = !x22;
		let t77 = t75 & t76;
		let t78 = t73 | t77;
		x23 = splat64(x17) & t78;
		x24 = R([vsubq_u32(x14[0], x20[0])]);
		let t79 = splat(8u32);
		let t80: R<1> = R([vcgeq_u32(x24[0], t79[0])]);
		let mut t81 = Z2;
		let t82: R<1> = R([vandq_u32(t49[0], t80[0])]);
		let t83: R<1> = R([vbicq_u32(t49[0], t80[0])]);
		{
			t81 = R(core::array::from_fn(|r| vbslq_u32(t82[0], x23[r], t81[r])));
		}
		{
			let t84: R<1> = R([vmulq_u32(t79[0], x24[0])]);
			let t85: R<1> = R([t84[0]]);
			let t86 = shlv64(splat64(1u64), t85);
			let t87 = t86 - splat64(1u64);
			let t88 = x23 & t87;
			t81 = R(core::array::from_fn(|r| vbslq_u32(t83[0], t88[r], t81[r])));
		}
		let t89: R<1>;
		let t90 = bits(&t49);
		if t90.count_ones() <= 2 {
			let t91 = core::mem::transmute::<R<2>, [u32; 32]>(t81);
			let mut t92 = [0u32; 16];
			let mut t93 = t90;
			while t93 != 0 {
				let j = t93.trailing_zeros() as usize;
				t93 &= t93 - 1;
				let t94 = i810d938260f55650(l, lid0, splat(u32::MAX), (t91[16 + j] as u64) << 32 | t91[j] as u64);
				t92[j] = t94;
			}
			t89 = core::mem::transmute::<[u32; 16], R<1>>(t92);
		} else {
			t89 = i20c3911fd564d54f(l, lid0, t49, t81);
		}
		let t95: R<1> = R([vaddq_u32(x19[0], t89[0])]);
		x19 = R([vbslq_u32(t49[0], t95[0], x19[0])]);
		let t96: R<1> = R([vandq_u32(t49[0], live[0])]);
		x20 = R([vaddq_u32(x20[0], t79[0])]);
	}
	x13 = x19;
	let t97 = i3fdfca3265b8e8ff(l, lid0, live, x0, x1, x2, 16u32);
	let t98: R<1> = R([vshlq_u32(t97[0], vnegq_s32(vdupq_n_s32(((4u32.wrapping_mul(x3).wrapping_add(16u32) & 31u32) & 31) as i32)))]);
	let t99 = splat(15u32);
	x25 = R([vandq_u32(t98[0], t99[0])]);
	let t100 = splat(1u32);
	let t101: R<1> = R([vsubq_u32(x11[0], t100[0])]);
	let t102: R<1> = R([vmulq_u32(t42[0], t101[0])]);
	let t103: R<1> = R([vaddq_u32(x8[0], t102[0])]);
	let t104 = idac1e0f63776b4cc(l, lid0, live, t103, x9);
	let t105 = i6e35aa76efcc5450(l, lid0, live, x0, x1, x2, x5, t104, 2u32);
	x26 = R([t105[0]]);
	let t106: R<1> = R([vaddq_u32(x15[0], x26[0])]);
	let t107: R<1> = R([vmulq_u32(x13[0], x25[0])]);
	let t108: R<1> = R([vaddq_u32(t106[0], t107[0])]);
	x27 = idac1e0f63776b4cc(l, lid0, live, t108, x9);
	let t109 = i6e35aa76efcc5450(l, lid0, live, x0, x1, x2, x5, x27, 8u32);
	let t110 = i021962cfc8765814(l, lid0, live, x25);
	res = t109 & t110;
	return res;
}

/// `delta_touch`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86173b322fc9a2a3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = splat(x1);
		let t3 = id4b06221d51aeabb(l, lid0, t1, x0, t2);
	}
}

/// `ord_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i862f2b8e72c398b1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8) -> [u8; 128] {
	let mut x5 = [0u8; 128];
	let mut x4: *const u8 = core::ptr::null();
	let mut x6: u32 = 0;
	let mut x3_0: u64 = 0;
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 128] = [0u8; 128];
	if !any(&live) { return res; }
	x3_0 = (x2 as *const u64).read_unaligned();
	x3_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x3_12 = (x2.wrapping_add(12) as *const u32).read_unaligned();
	x4 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t0 = i923e9125912f276d(l, lid0, live, x0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x5.as_mut_ptr() as *const u8) as *mut u8, 64); }
	((x5.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(x3_8);
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t1: u32;
		if ((x6) < (x3_8)) {
			t1 = (x3_0.wrapping_shr((16u32.wrapping_mul(x6) as u64) as u32) as u32) & 65535u32;
		} else {
			t1 = 0u32;
		}
		((x5.as_mut_ptr() as *const u8).wrapping_add(64usize).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t1);
		let t2 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	((x5.as_mut_ptr() as *const u8).wrapping_add(88usize) as *mut u32).write_unaligned(x3_12);
	let t3 = i62312bc9f1c3a77f(l, lid0, live, x4, x3_12, x5.as_mut_ptr() as *const u8);
	((x5.as_mut_ptr() as *const u8).wrapping_add(120usize) as *mut bool).write_unaligned(t3 != 4294967295u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(92usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(36usize) as *const u32).read_unaligned().wrapping_sub(((x5.as_mut_ptr() as *const u8).wrapping_add(32usize) as *const u32).read_unaligned()));
	((x5.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(92usize) as *const u32).read_unaligned().wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0));
	((x5.as_mut_ptr() as *const u8).wrapping_add(100usize) as *mut u32).write_unaligned(384u32.wrapping_add((x4.wrapping_add(352usize) as *const u64).read_unaligned() as u32));
	((x5.as_mut_ptr() as *const u8).wrapping_add(104usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned().wrapping_add(32u32));
	((x5.as_mut_ptr() as *const u8).wrapping_add(108usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(104usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(((x5.as_mut_ptr() as *const u8).wrapping_add(92usize) as *const u32).read_unaligned()).wrapping_add(7u32) & (!7u32)));
	((x5.as_mut_ptr() as *const u8).wrapping_add(112usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(108usize) as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(((x5.as_mut_ptr() as *const u8).wrapping_add(96usize) as *const u32).read_unaligned())));
	((x5.as_mut_ptr() as *const u8).wrapping_add(116usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(112usize) as *const u32).read_unaligned().wrapping_add(16u32));
	res = ((x5.as_mut_ptr() as *const u8) as *const [u8; 128]).read_unaligned();
	return res;
}

/// `consolidate_stats_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8653d506a93cfbcb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i219b64a821183566(l, lid0, live, x0, x1, x2, 1i32 != 0);
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i0aa8d24318f1973d(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = if564251c6af5ebfb(l, lid0, live, t0.as_ptr());
		let t6 = i3d894787257a3a37(l, lid0, live, x8, t5);
		t4 = i98854e79d964f87d(l, lid0, live, t6.as_ptr());
	}
	res = t4;
	return res;
}

/// `clif_rel_group_row`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i865fa900732b7e2f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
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

/// `rel_put`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86775277cdb3258d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: u32, x4: R<2>) {
	let mut live = k;
	let t0 = splat(40u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2 = ic099ede73981c644(l, lid0, live, x0, t1, x2, x3, x4);
}

/// `delta_sort_from`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i869658fcd4733343(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(x1.wrapping_add(4u32) as u64);
	let t1 = lda_u32(t0, live);
	let t2 = Z1;
	let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		t4 = R([vbslq_u32(t5[0], x3[0], t4[0])]);
	}
	{
		t4 = R([vbslq_u32(t6[0], x2[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `consolidate_places_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86d1a1c5871e8631(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, x27: u32, x28: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut x37 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x30 = ia633b00d1c38c00e(l, lid0, arg5, x3, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(16u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = i68b1b0592c76ad56(l, lid0, live, t0.as_ptr(), arg1, arg2, 1i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = i10ec81a4ee76e698(l, lid0, live, t13, t16);
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t19 = ix_on(live, t14);
		let t20 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t19, 208);
		let t21 = i395a41c26edc114a(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t22 = ix_on(live, t14);
		let t23 = ld_u32((t21.as_ptr() as *const u8) as *const u8, t22, 184);
		let t24 = iea67eccbc5506dda(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t25: R<1> = R([vmulq_u32(t23[0], t24[0])]);
		let t26 = i03b1c4100f556941(l, lid0, live, t18, t20, t25);
		let t27 = ix_on(live, t14);
		let t28 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t27, 64);
		let t29 = ix_on(live, t14);
		let t30 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t29, 40);
		let t31 = ix_on(live, t14);
		let t32 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t31, 40);
		x37 = i869658fcd4733343(l, lid0, live, t28, 32u32, t30, t32);
		let t33 = iafa774092d0910a3(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t34: R<1> = R([vcltq_u32(t1[0], t33[0])]);
		let t35: R<1> = R([vandq_u32(live[0], t34[0])]);
		if any(&t35) {
			i1fb898d5d4a4ba6b(l, lid0, t35, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x35, x32);
		}
		let t36 = i395a41c26edc114a(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t37 = ix_on(live, t14);
		let t38 = ld_u32((t36.as_ptr() as *const u8) as *const u8, t37, 184);
		let t39 = iea67eccbc5506dda(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t40: R<1> = R([vmulq_u32(t38[0], t39[0])]);
		let t41: R<1> = R([vcltq_u32(t1[0], t40[0])]);
		let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
		if any(&t42) {
			let t43 = i9555a696e829ff87(l, lid0, t42, t12.as_ptr() as *const u8, 0u32, x35);
			let t44 = bits(&t42);
			if t44.count_ones() <= 2 {
				let t45 = core::mem::transmute::<R<1>, [u32; 16]>(x37);
				let mut t46 = t44;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47: *const u8 = ((t26.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t48: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
					i8d405efc222a9824(l, lid0, x35, t47, t48, t45[j], x32.wrapping_add(j as u32));
				}
			} else {
				i0ff089e5c31e2a10(l, lid0, t42, x35, t26.as_ptr() as *const u8, 0u32, t43.as_ptr() as *const u8, 0u32, x37, x32);
			}
		}
		let t49 = i395a41c26edc114a(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t50 = ix_on(live, t14);
		let t51 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 184);
		let t52 = i9555a696e829ff87(l, lid0, live, t12.as_ptr() as *const u8, 0u32, x35);
		let t53 = ix_on(live, t14);
		let t54 = ld_u32((t52.as_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t53, 200);
		let t55 = splat(1u32);
		let t56: R<1> = R([vaddq_u32(t54[0], t55[0])]);
		let t57: R<1> = R([vmulq_u32(t51[0], t56[0])]);
		let t58: R<1> = R([vcltq_u32(t1[0], t57[0])]);
		let t59: R<1> = R([vandq_u32(live[0], t58[0])]);
		if any(&t59) {
			let t60 = i9555a696e829ff87(l, lid0, t59, t12.as_ptr() as *const u8, 0u32, x35);
			let t61 = bits(&t59);
			if t61.count_ones() <= 2 {
				let t62 = core::mem::transmute::<R<1>, [u32; 16]>(x37);
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64: *const u8 = ((t26.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t65: *const u8 = ((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
					i63053bb417b59ad9(l, lid0, x35, t64, t65, t62[j], x32.wrapping_add(j as u32));
				}
			} else {
				idc447a4279b3b50c(l, lid0, t59, x35, t26.as_ptr() as *const u8, 0u32, t60.as_ptr() as *const u8, 0u32, x37, x32);
			}
		}
	}
}

/// `ukl_tg_exclusive_sum_u64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87f43df5c334a3fc(l: &Launch, lid0: u32, x0: R<2>, x1: u32, x2: u32, arg29_x3: *const u8) -> [[u8; 16]; 16] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14_8: u64 = 0;
	let [mut x7, mut x9, mut x14_0] = [Z2; 3];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 16]; 16] = [[0u8; 16]; 16];
	x4 = x1 & 15u32;
	x5 = x1 >> 4;
	x6 = x2.checked_div(16u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		if !(x8 < 16u32) { break; }
		x9 = i72b9daacfd9152c7(l, lid0, x7, x8);
		if ((x4) as u64 + 15) < ((x8) as u64) {
		} else if (((x4) as u64 + 15) <= u32::MAX as u64 && ((x4) as u64) >= ((x8) as u64)) {
			x7 = x7 + x9;
		} else {
			let t0 = iota(x4);
			let t1 = splat(x8);
			let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
			let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
			{
				let t4 = x7 + x9;
				x7 = R(core::array::from_fn(|r| vbslq_u32(t3[0], t4[r], x7[r])));
			}
		}
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if (((x4) as u64 + 15) <= u32::MAX as u64 && (((15u32) as u64) < ((x4) as u64) || ((15u32) as u64) > ((x4) as u64 + 15))) {
	} else {
		let t5 = iota(x4);
		let t6 = splat(15u32);
		let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
		{
			let t9: R<1> = R([x7[0]]);
			let t10 = bits(&t8);
			if t10 != 0 {
			    let j = 31 - t10.leading_zeros() as usize;
			    (arg29_x3.wrapping_add((2u32.wrapping_mul(x5) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t9)[j]);
			}
			let t11 = shr64(x7, 32u64 as u32);
			let t12: R<1> = R([t11[0]]);
			let t13 = bits(&t8);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (arg29_x3.wrapping_add((2u32.wrapping_mul(x5).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t12)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x10 = 0u64;
	x11 = 0u64;
	x12 = 0u32;
	loop {
		if !(x12 < x6) { break; }
		x13 = ((arg29_x3.wrapping_add((2u32.wrapping_mul(x12).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg29_x3.wrapping_add((2u32.wrapping_mul(x12) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		let t14: u64;
		if ((x12) < (x5)) {
			t14 = x13;
		} else {
			t14 = 0u64;
		}
		x10 = x10.wrapping_add(t14);
		x11 = x11.wrapping_add(x13);
		let t15 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	let t16 = splat64(x10) + x7;
	x14_0 = t16 - x0;
	x14_8 = x11;
	let mut t17 = [[0u8; 16]; 16];
	let t18 = core::mem::transmute::<R<2>, [u32; 32]>(x14_0);
	for j in 0..16 { (t17[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t18[16 + j] as u64) << 32 | t18[j] as u64); (t17[j].as_mut_ptr().add(8) as *mut u64).write_unaligned(x14_8); }
	for j in 0..16 { { res[j] = (((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `k0_index_for`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i882a268fddb8d7ab(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = icdebbcf750390b4c(l, lid0, live, x0);
	x3 = (x0.wrapping_add(368usize) as *const u64).read_unaligned() as u32;
	let mut t0: bool = x1 == 0u32;
	if !t0 {
		t0 = 2u32.wrapping_mul(x3.wrapping_add(x1)) <= x2;
	}
	if t0 {
		res = x2;
		return res;
	}
	let t1: u32;
	if ((x2) > ((16u32).checked_div(2u32).unwrap_or(0))) {
		t1 = 2u32.wrapping_mul(x2);
	} else {
		t1 = 16u32;
	}
	x2 = t1;
	loop {
		if !(2u32.wrapping_mul(x3.wrapping_add(x1)) > x2) { break; }
		x2 = x2.wrapping_mul(2u32);
	}
	res = x2;
	return res;
}

/// `merge_ranges_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i883e9bc8db4dc51f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i219b64a821183566(l, lid0, live, x0, x1, x2, 0i32 != 0);
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i0aa8d24318f1973d(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = if564251c6af5ebfb(l, lid0, live, t0.as_ptr());
		let t6 = idf15d465efeb3803(l, lid0, live, t0.as_ptr());
		let t7 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		t4 = i3587e9efd9ca59e9(l, lid0, live, t5.wrapping_add(8u32), (t6.as_ptr() as *const u32).read_unaligned().wrapping_mul(t7));
	}
	res = t4;
	return res;
}

/// `k0_args`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i88db58b0329f9684(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<1>, x5: &mut R<1>) -> R<1> {
	let [mut x6, mut x7, mut x8] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = splat(0i32 as u32);
	let t0 = iota(x0i);
	let t1: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
	let t2: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	x7 = ica33b404106197cf(l, lid0, live, t5, x4);
	let mut t6 = live;
	loop {
		let t7 = splat(4294967295u32);
		let t8: R<1> = R([vcneq_u32(x7[0], t7[0])]);
		t6 = R([vandq_u32(t6[0], t8[0])]);
		if !any(&t6) { break; }
		let mut t9 = Z1;
		let t10: R<1>;
		let t11 = bits(&t6);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i15c91f119e8ad8ab(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t12[j]);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
			}
			t10 = core::mem::transmute::<[u32; 16], R<1>>(t13);
		} else {
			let t16: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
			let t17: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
			let t18 = cat_w(lo(t16), lo(t17));
			let t19 = splat64(x0b as usize as u64) + t18;
			let t20 = cat_w(lo(t19), hi(t19));
			t10 = i5013bea18f0c96a1(l, lid0, t6, t20, x7);
		}
		let t21: R<1> = R([vmvnq_u32(t10[0])]);
		let t22: R<1> = R([vandq_u32(t6[0], t21[0])]);
		if any(&t22) {
			t9 = R([vorrq_u32(t9[0], t22[0])]);
		}
		let t23: R<1> = R([vbicq_u32(vandq_u32(t6[0], live[0]), t9[0])]);
		if any(&t23) {
			let t24 = ix_on(t23, t0);
			let t25 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t24, 200);
			let t26 = sx64(x3);
			let t27 = x6;
			x6 = R([vsubq_u32(x6[0], t23[0])]);
			let t28 = sx64(t27);
			let t29 = bits(&t23);
			if t29.count_ones() <= 2 {
				let t30 = core::mem::transmute::<R<2>, [u32; 32]>(t25);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let t32 = core::mem::transmute::<R<2>, [u32; 32]>(t26);
				let t33 = core::mem::transmute::<R<2>, [u32; 32]>(t28);
				let t34 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t35 = t29;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 2u32, ((t30[16 + j] as u64) << 32 | t30[j] as u64) as i64, ((t31[j] as usize).wrapping_mul(1) as u64) as i64, ((t32[16 + j] as u64) << 32 | t32[j] as u64) as i64, (-1i32) as i64, ((t33[16 + j] as u64) << 32 | t33[j] as u64) as i64, ((t34[j] as usize).wrapping_mul(1) as u64) as i64);
				}
			} else {
				let t36 = cat_w(lo(x2), Z1);
				let t37 = cat_w(lo(x7), Z1);
				i0f063624a8c4b0a8(l, lid0, t23, x1b, x1i, 2u32, t25, t36, t26, (-1i32) as i64, t28, t37);
			}
			let mut t38 = t23;
			loop {
				x8 = i312d91d5bdcc5cca(l, lid0, t38, x0b, x0i, x1b, x1i, x7, &mut (*x5));
				let t39: R<1> = R([vcneq_u32(x8[0], t7[0])]);
				let t40: R<1> = R([vandq_u32(t38[0], t39[0])]);
				{
					res = R([vbslq_u32(t40[0], x8[0], res[0])]);
					live = R([vbicq_u32(live[0], t40[0])]);
				}
				t38 = R([vandq_u32(t38[0], live[0])]);
				if any(&t38) {
					let t41 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t38 = R([vandq_u32(t38[0], t41[0])]);
				}
				if !any(&t38) { break; }
			}
		}
		let t42: R<1> = R([vandq_u32(t6[0], live[0])]);
		let t43: R<1>;
		let t44 = bits(&t42);
		if t44.count_ones() <= 2 {
			let t45 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let t46 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
			let mut t47 = [0u32; 16];
			let mut t48 = t44;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49 = ibc37f058dd5e112f(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t45[j], t46[j]);
				t47[j] = vgetq_lane_u32::<0>(t49[0]);
			}
			t43 = core::mem::transmute::<[u32; 16], R<1>>(t47);
		} else {
			let t50: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
			let t51: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
			let t52 = cat_w(lo(t50), lo(t51));
			let t53 = splat64(x0b as usize as u64) + t52;
			let t54 = cat_w(lo(t53), hi(t53));
			t43 = i70165bf46e728780(l, lid0, t42, t54, x4, x7);
		}
		x7 = R([vbslq_u32(t42[0], t43[0], x7[0])]);
		t6 = R([vandq_u32(t6[0], live[0])]);
	}
	if any(&live) {
		let t55 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t55[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `order_rank_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i892b57d5f526c3b1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, x27: u32, x28: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x30 = ia633b00d1c38c00e(l, lid0, arg5, x3, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(16u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = i862f2b8e72c398b1(l, lid0, live, t0.as_ptr(), arg1, arg2);
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i297b8b8b38ec277c(l, lid0, live, t12.as_ptr());
		let t14 = i8eb002ce9248a042(l, lid0, live, t12.as_ptr(), (t12.as_ptr().wrapping_add(92usize) as *const u32).read_unaligned(), x32);
		let t15 = splat(4u32);
		let t16: R<1> = R([vmulq_u32(t15[0], t14[0])]);
		let t17 = splat(t13);
		let t18: R<1> = R([vaddq_u32(t17[0], t16[0])]);
		let t19 = iota(x32.wrapping_add((t12.as_ptr().wrapping_add(32usize) as *const u32).read_unaligned()));
		let t20 = words1(t18);
		stj_u32(live, t19, |j| (x34 as *mut u8).add(t20[j] as usize * 1));
	}
}

/// `consolidate_places_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i89aa98717f3763de(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			x29 = 0u32;
			loop {
				if !(x29 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x30 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t5 = splat(if (x30.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t6: R<1>;
					let t7 = bits(&live);
					let mut t8 = [0u32; 16];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t8[j] = if t10 { u32::MAX } else { 0 };
					}
					t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
					t5 = R([vmvnq_u32(t6[0])]);
				}
				x32 = t5;
				let t11: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t11) {
					(x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t12 = Z1;
				let t13: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t14: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t13) {
					let t15: R<1>;
					let t16 = bits(&t13);
					if t16.count_ones() <= 2 {
						let mut t17 = [0u32; 16];
						let mut t18 = t16;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t20: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t21: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23 = ied835fedb1a8baf1(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, x3, t21, t22);
							t17[j] = t23;
						}
						t15 = core::mem::transmute::<[u32; 16], R<1>>(t17);
					} else {
						let t24: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t26: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = ied835fedb1a8baf1(l, lid0, t13, t0.as_ptr(), t24, t25, x3, t26, t27);
						t15 = splat(t28);
					}
					t12 = R([vbslq_u32(t13[0], t15[0], t12[0])]);
				}
				{
					t12 = R([vbslq_u32(t14[0], t2[0], t12[0])]);
				}
				let t29 = bits(&live);
				let t30 = core::mem::transmute::<R<1>, [u32; 16]>(t12);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					i64171258a33c2bed(l, lid0, x30, x3, t30[j]);
				}
				let t32 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t33 = bits(&live);
			let mut t34 = t33;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `k0_pass_place_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a694a4b2a16fbe7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = id0760d95519e7ff2(l, lid0, live, x0, x2);
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = iedeb8262966b3b5c(l, lid0, live, x7);
	let t0: u32;
	if (((x6.wrapping_add(320usize) as *const u64).read_unaligned()) != (18446744073709551615u64)) {
		t0 = 0u32;
	} else {
		t0 = i6874341529fc457a(l, lid0, live, x6, x9);
	}
	res = t0;
	return res;
}

/// `kept_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8aec173d045221e1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<2>, x5: R<1>, x6: *const u8, x7: R<1>, x8: *const u8, x9: R<1>, x10: u32) -> R<1> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x12, mut x13] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i53b1da29d4c24abc(l, lid0, live, x0, a0, x2, x4);
	x12 = Z1;
	x13 = i083acbbb4d434b6f(l, lid0, live, t0.as_ptr() as *const u8, 0u32);
	let mut t1 = live;
	loop {
		let t2 = splat(4294967295u32);
		let t3: R<1> = R([vcneq_u32(x13[0], t2[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let mut t4 = Z1;
		let t5 = ifd2df0bf1b47caff(l, lid0, t1, x0, x1, x13);
		let t6: R<1> = R([vmvnq_u32(t5[0])]);
		let t7: R<1> = R([vandq_u32(t1[0], t6[0])]);
		if any(&t7) {
			t4 = R([vorrq_u32(t4[0], t7[0])]);
		}
		let t8: R<1> = R([vbicq_u32(vandq_u32(t1[0], live[0]), t4[0])]);
		if any(&t8) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x14 = 0u32;
				loop {
					if !(x14 < x3) { break; }
					let t9: R<1> = R([vaddq_u32(x7[0], x12[0])]);
					let t10 = splat(a0);
					let t11 = splat(x14);
					let t12 = i980ec928efbab087(l, lid0, t8, x0, t10, x13, t11);
					let t13 = bits(&t8);
					if t13.count_ones() <= 2 {
						let t14 = core::mem::transmute::<R<1>, [u32; 16]>(t9);
						let t15 = core::mem::transmute::<R<2>, [u32; 32]>(t12);
						let mut t16 = t13;
						while t16 != 0 {
							let j = t16.trailing_zeros() as usize;
							t16 &= t16 - 1;
							ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t14[j], x14, ((t15[16 + j] as u64) << 32 | t15[j] as u64) as i64);
						}
					} else {
						let t17 = splat64(x6 as usize as u64);
						if2cccd7e64f25353(l, lid0, t8, t17, t9, x14, t12);
					}
					let t18 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t19: R<1> = R([vaddq_u32(x7[0], x12[0])]);
				let t20 = bits(&t8);
				if t20.count_ones() <= 2 {
					let t21 = core::mem::transmute::<R<1>, [u32; 16]>(t19);
					let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t23 = t20;
					while t23 != 0 {
						let j = t23.trailing_zeros() as usize;
						t23 &= t23 - 1;
						ia01749e3fb8a189c(l, lid0, splat(u32::MAX), x6, t21[j], t22[j] as i32);
					}
				} else {
					let t24 = splat64(x6 as usize as u64);
					i32ca016f1705c17e(l, lid0, t8, t24, t19, x5);
				}
			}
			let t25 = splat(x10);
			let t26: R<1> = R([vceqq_u32(x5[0], t25[0])]);
			let t27: R<1> = R([vandq_u32(vdupq_n_u32(if x8 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t26[0])]);
			let t28: R<1> = R([vandq_u32(t27[0], t8[0])]);
			if any(&t28) {
				let t29: R<1> = R([vaddq_u32(x9[0], x12[0])]);
				let t30 = bits(&t8);
				if t30.count_ones() <= 2 {
					let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t29);
					let t32 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
					let mut t33 = t30;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						i80ebbc824f838156(l, lid0, splat(u32::MAX), x8, t31[j], ((t32[16 + j] as u64) << 32 | t32[j] as u64) as i64);
					}
				} else {
					idd78f41517331159(l, lid0, t8, x8, t29, x4);
				}
			}
			let t34 = x12;
			x12 = R([vsubq_u32(x12[0], t8[0])]);
		}
		let t35: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t36 = i083acbbb4d434b6f(l, lid0, t35, t0.as_ptr() as *const u8, 0u32);
		x13 = R([vbslq_u32(t35[0], t36[0], x13[0])]);
	}
	res = x12;
	return res;
}

/// `sk_unzigzag`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b094cc3a77ea835(l: &Launch, lid0: u32, x0: u64) -> i64 {
	let mut live = splat(u32::MAX);
	let mut res: i64 = 0;
	res = (x0.wrapping_shr(1u64 as u32) as i64) ^ ((x0 & 1u64) as i64).wrapping_neg();
	return res;
}

/// `layer_index_on`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b1a6ccce6a20687(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut x2: u32 = 0;
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z1; 2];
	let mut x6 = Z2;
	let mut live = k;
	let mut res = Z1;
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
	x3 = R([t7[0]]);
	x4 = 0u32;
	let t8 = ix_on(live, t0);
	let t9 = ld_u64(x0b as *const u8, t8, 64);
	let t10 = t9 + splat64(36u64);
	x5 = lda_u32(t10, live);
	let mut t11 = live;
	loop {
		let t12 = splat(x4);
		let t13: R<1> = R([vcltq_u32(t12[0], x5[0])]);
		t11 = R([vandq_u32(t11[0], t13[0])]);
		if !any(&t11) { break; }
		let t14 = ix_on(t11, t0);
		let t15 = ld_u64(x0b as *const u8, t14, 64);
		let t16: R<1> = R([x3[0]]);
		let t17 = t15 + cat_w(t16, Z1);
		x6 = t17 + splat64(x4.wrapping_mul(120u32) as u64);
		let t18 = addrs_w(x6, t11);
		let t19 = x6 + splat64(0u64);
		let t20: [usize; 16] = core::array::from_fn(|j| t18[j].wrapping_add(0u64 as u64 as usize));
		let t21 = ldj_u32(|j| (t20[j] as *const u8) as *const u8);
		let t22 = splat(1u32);
		let t23: R<1> = R([vceqq_u32(t21[0], t22[0])]);
		let t24 = x6 + splat64(4u64);
		let t25: [usize; 16] = core::array::from_fn(|j| t18[j].wrapping_add(4u64 as u64 as usize));
		let t26 = ldj_u32(|j| (t25[j] as *const u8) as *const u8);
		let t27 = Z1;
		let t28: R<1> = R([vceqq_u32(t26[0], t27[0])]);
		let t29: R<1> = R([vandq_u32(t23[0], t28[0])]);
		let t30 = x6 + splat64(8u64);
		let t31: [usize; 16] = core::array::from_fn(|j| t18[j].wrapping_add(8u64 as u64 as usize));
		let t32 = ldj_u16(|j| (t31[j] as *const u8) as *const u8);
		let t33: R<1> = R([vceqq_u32(t32[0], x1[0])]);
		let t34: R<1> = R([vandq_u32(t29[0], t33[0])]);
		let t35: R<1> = R([vandq_u32(t11[0], t34[0])]);
		{
			let t36 = splat(x4);
			res = R([vbslq_u32(t35[0], t36[0], res[0])]);
			live = R([vbicq_u32(live[0], t35[0])]);
		}
		let t37: R<1> = R([vandq_u32(t11[0], live[0])]);
		let t38 = x4;
		x4 = x4.wrapping_add(1u32);
		t11 = R([vandq_u32(t11[0], live[0])]);
	}
	if any(&live) {
		let t39 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t39[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `drop_parts_drop_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b2ba96b058eb4a2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `room_of_room_of_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8bff8d4eea6e9b1b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `merge_ranks_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c2da9920807caa7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i219b64a821183566(l, lid0, live, x0, x1, x2, 0i32 != 0);
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i0aa8d24318f1973d(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6: u32 = ((t2.as_ptr() as *const *const u8).read_unaligned().wrapping_add(20usize) as *const u32).read_unaligned();
		let t7 = i3587e9efd9ca59e9(l, lid0, live, t6, t5);
		let t8 = idf15d465efeb3803(l, lid0, live, t0.as_ptr());
		let t9 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		t4 = i3587e9efd9ca59e9(l, lid0, live, t7, (t8.as_ptr() as *const u32).read_unaligned().wrapping_mul(t9));
	}
	res = t4;
	return res;
}

/// `delta_tab`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c77112a7f5fe8d8(l: &Launch, lid0: u32, arg0: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8) -> [u8; 176] {
	let mut x22 = [0u8; 176];
	let mut live = splat(u32::MAX);
	let mut res: [u8; 176] = [0u8; 176];
	((x22.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(arg0);
	let t0 = i1bf3fa30c53e9f21(l, lid0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	if true { core::ptr::copy(t0.as_ptr(), (x22.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut u8, 168); }
	res = ((x22.as_mut_ptr() as *const u8) as *const [u8; 176]).read_unaligned();
	return res;
}

/// `phase_ixplace`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8d405efc222a9824(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) {
    let a0: u32 = (x2.wrapping_add(188usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a2: u32 = (x2.wrapping_add(192usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = splat(u32::MAX);
	x5 = x4.checked_div(a0).unwrap_or(0);
	x6 = x4.checked_rem(a0).unwrap_or(0);
	x7 = ib3d2cb72f158fd81(l, lid0, splat(u32::MAX), x0, x2, x5);
	let t0 = icee69bb5ece9cecd(l, lid0, splat(u32::MAX), x0, x2, x5);
	if t0 {
		return;
	}
	x8 = (a1.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned();
	let t1 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, x7.wrapping_add(40u32), 4u32);
	(x0.wrapping_add((t1.wrapping_add(4u32.wrapping_mul(x6)) as u64) as usize) as *mut u32).write_unaligned(a2.wrapping_add(x8.checked_rem(a0).unwrap_or(0)));
	let t2 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, x7.wrapping_add(48u32), 4u32);
	(x0.wrapping_add((t2.wrapping_add(4u32.wrapping_mul(x6)) as u64) as usize) as *mut u32).write_unaligned(((a1.wrapping_add((a3.wrapping_add(8u32.wrapping_mul(x8)) as u64) as usize) as *const u64).read_unaligned().wrapping_shr(32u64 as u32) as u32) & (!1u32));
}

/// `src_diff`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8dc62bcca5db78c2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(176usize) as *const *const u8).read_unaligned();
	let [mut x2, mut x3] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i831f1dd950df02ec(l, lid0, live, a0, x1);
		res = splat(t0 as u32);
		return res;
	}
	let t1 = splat(x1);
	let t2 = id6daf3887a241820(l, lid0, live, x0, t1, &mut x2, &mut x3);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], x3[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], x3[0])]);
	{
		let t6 = splat((-1i32) as u32);
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0])]);
	}
	{
		let t7 = splat(1i32 as u32);
		t3 = R([vbslq_u32(t5[0], t7[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `span_len`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e57f017c4174f5f(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `ukl_atomic_max`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e6f4c4acc0c6d63(l: &Launch, lid0: u32, k: R<1>, arg5_x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 16];
	for r in 0..1 { vst1q_u32(t0.as_mut_ptr().add(16 * r), live[r]); }
	let mut t1 = [0u32; 16];
	for j in 0..16 { if t0[j] != 0 { t1[j] = AtomicU32::from_ptr(arg5_x0 as *mut u32).fetch_max(x1, Relaxed); } }
	res = R([vld1q_u32(t1.as_ptr().add(0))]);
	return res;
}

/// `atoms_end`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8eaea66ddcbc26ce(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if4f8b1f886891105(l, lid0, live, x0, 64u32, 8u32);
	res = (a0.wrapping_add((t0.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `ord_rank`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8eb002ce9248a042(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = R([vandq_u32(t0[0], t1[0])]);
	let t2 = splat(64u32);
	let t3: R<1> = R([vaddq_u32(x3[0], t2[0])]);
	let t4 = splat(x1);
	let t5: R<1> = R([vcltq_u32(t3[0], t4[0])]);
	let mut t6 = Z1;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		let t9: R<1> = R([vaddq_u32(x3[0], t2[0])]);
		t6 = R([vbslq_u32(t7[0], t9[0], t6[0])]);
	}
	{
		let t10 = splat(x1);
		t6 = R([vbslq_u32(t8[0], t10[0], t6[0])]);
	}
	x4 = t6;
	x5 = x3;
	x6 = x3;
	let mut t11 = live;
	loop {
		let t12: R<1> = R([vcltq_u32(x6[0], x4[0])]);
		t11 = R([vandq_u32(t11[0], t12[0])]);
		if !any(&t11) { break; }
		let t13: R<1> = R([vcneq_u32(x6[0], t0[0])]);
		let t14: R<1> = R([vandq_u32(t11[0], t13[0])]);
		let mut t15: R<1> = t13;
		if any(&t14) {
			let t16 = i6e73afdccc076b23(l, lid0, t14, x0, x6, x2);
			t15 = R([vbslq_u32(t14[0], t16[0], t15[0])]);
		}
		let mut t17 = Z1;
		let t18: R<1> = R([vandq_u32(t11[0], t15[0])]);
		let t19: R<1> = R([vbicq_u32(t11[0], t15[0])]);
		{
			let t20 = splat(1u32);
			t17 = R([vbslq_u32(t18[0], t20[0], t17[0])]);
		}
		{
			let t21 = Z1;
			t17 = R([vbslq_u32(t19[0], t21[0], t17[0])]);
		}
		let t22: R<1> = R([vaddq_u32(x5[0], t17[0])]);
		x5 = R([vbslq_u32(t11[0], t22[0], x5[0])]);
		let t23: R<1> = R([vandq_u32(t11[0], live[0])]);
		let t24 = splat(1u32);
		let t25: R<1> = R([vaddq_u32(x6[0], t24[0])]);
		let t26 = x6;
		x6 = t25;
	}
	res = x5;
	return res;
}

/// `delta_batch_out_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f02c66717f393a1(l: &Launch, lid0: u32, x0: *const u8, arg1: *const u8, arg2: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x0 as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(4usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: *const u8 = core::ptr::null();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			x4 = 0u32;
			loop {
				if !(x4 < a0) { break; }
				x5 = arg1.wrapping_add((x4.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let t4: R<1>;
				let t5 = bits(&live);
				let mut t6 = [0u32; 16];
				let mut t7 = t5;
				while t7 != 0 {
					let j = t7.trailing_zeros() as usize;
					t7 &= t7 - 1;
					let t8 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x5);
					t6[j] = if t8 { u32::MAX } else { 0 };
				}
				t4 = core::mem::transmute::<[u32; 16], R<1>>(t6);
				let t9: R<1> = R([vandq_u32(t4[0], live[0])]);
				if any(&t9) {
					(arg2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
				}
				x6 = 0u32;
				loop {
					if !(x6 < a1) { break; }
					x7 = (arg2.wrapping_add((a2.wrapping_add(x4.wrapping_mul(a1)).wrapping_add(x6) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					if ((x7) != (4294967295u32)) {
						(arg2.wrapping_add((65u32.wrapping_add(x7) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x5.wrapping_add((60u32.wrapping_add(x6) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					}
					let t10 = x6;
					x6 = x6.wrapping_add(1u32);
				}
				let t11 = x4;
				x4 = x4.wrapping_add(1u32);
			}
		}
	}
}

/// `order_open_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f1d5e48f98b959c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, x27: u32, x28: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x33 = [0u8; 128];
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x34: *const u8 = core::ptr::null();
	let mut x35: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x30 = ia633b00d1c38c00e(l, lid0, arg5, x3, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(16u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = i862f2b8e72c398b1(l, lid0, live, t0.as_ptr(), arg1, arg2);
		if any(&live) { core::ptr::copy(t12.as_ptr(), (x33.as_mut_ptr() as *const u8) as *mut u8, 128); }
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i09bfa32b7b3a4511(l, lid0, live, x34);
		let t14: u64 = ((x33.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(((x33.as_mut_ptr() as *const u8).wrapping_add(92usize) as *const u32).read_unaligned())).wrapping_add(t13) as u64;
		let t15 = i13d2d51d43a9d28e(l, lid0, live, arg5, 1u32, t14);
		if !(t15) {
			return;
		}
		i82f4f665ae52fb72(l, lid0, live, x34);
		let t16 = i862f2b8e72c398b1(l, lid0, live, t0.as_ptr(), arg1, arg2);
		if any(&live) { core::ptr::copy(t16.as_ptr(), (x33.as_mut_ptr() as *const u8) as *mut u8, 128); }
		(x34.wrapping_add((((x33.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned() as u64) as usize) as *mut u32).write_unaligned(((x33.as_mut_ptr() as *const u8).wrapping_add(88usize) as *const u32).read_unaligned());
		(x34.wrapping_add((((x33.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(((x33.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned());
		x35 = 0u32;
		loop {
			if !(x35 < 4u32) { break; }
			(x34.wrapping_add((((x33.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned() as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x35) as u64) as usize) as *mut u16).write_unaligned(((x33.as_mut_ptr() as *const u8).wrapping_add(64usize).wrapping_add((x35 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u16);
			let t17 = x35;
			x35 = x35.wrapping_add(1u32);
		}
		(x34.wrapping_add((((x33.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned().wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(((x33.as_mut_ptr() as *const u8).wrapping_add(92usize) as *const u32).read_unaligned());
		(x34.wrapping_add((((x33.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned().wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(((x33.as_mut_ptr() as *const u8).wrapping_add(96usize) as *const u32).read_unaligned());
		i15b47feaab53df79(l, lid0, live, x34, ((x33.as_mut_ptr() as *const u8).wrapping_add(112usize) as *const u32).read_unaligned());
	}
}

/// `clif_f16_number`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f3f4b6d55d9f740(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z1;
	let t0 = i542dd618bd791b93(l, lid0, live, x0, x1, x2, 0u32, x3.wrapping_shr(10u32 as u32));
	let t1 = i9c6c934080944aa7(l, lid0, live, x0, x1, x2, t0, x3 & 1023u32, 1u32);
	x4 = t1 as u32;
	x5 = i038efe0b189c8eaa(l, lid0, live, x0, x1, x2, 76u32);
	if ((x4) < (x5)) {
		res = splat(x4);
		return res;
	}
	let t2: R<2>;
	let t3 = bits(&live);
	let mut t4 = [0u32; 32];
	let mut t5 = t3;
	while t5 != 0 {
		let j = t5.trailing_zeros() as usize;
		t5 &= t5 - 1;
		let t6 = ib42f6084e5d3d392(l, lid0, x0, x1, x2, 0u32, x3);
		let t7: u64 = t6;
		t4[j] = t7 as u32;
		t4[16 + j] = (t7 >> 32) as u32;
	}
	t2 = core::mem::transmute::<[u32; 32], R<2>>(t4);
	x6 = R([t2[0]]);
	let t8 = i038efe0b189c8eaa(l, lid0, live, x0, x1, x2, 80u32);
	let t9 = splat(x5.wrapping_add(x4.wrapping_sub(x5).wrapping_mul(t8)));
	res = R([vaddq_u32(t9[0], x6[0])]);
	return res;
}

/// `k0_pass_stmts_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f86f1dc205595aa(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, arg29: *const u8, arg29_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: *const u8 = core::ptr::null();
	let mut x38: *const u8 = core::ptr::null();
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let [mut x42, mut x48, mut x49_0, mut x49_4] = [Z1; 4];
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x33 = ia633b00d1c38c00e(l, lid0, arg5, x3, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
	} else {
		let t1 = iota(x30);
		let t2 = Z1;
		let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<1>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 16];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
				t5 = t6;
			}
			let mut t11 = Z1;
			let t12: R<1> = R([vandq_u32(t4[0], t5[0])]);
			let t13: R<1> = R([vbicq_u32(t4[0], t5[0])]);
			{
				let t14 = splat(1u32);
				t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
			}
			{
				t11 = R([vbslq_u32(t13[0], t2[0], t11[0])]);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	x37 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x38 = id0760d95519e7ff2(l, lid0, splat(u32::MAX), t0.as_ptr(), arg2);
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x40 = iedeb8262966b3b5c(l, lid0, splat(u32::MAX), x38);
	x41 = i6874341529fc457a(l, lid0, splat(u32::MAX), x37, x40);
	let t16 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x40);
	let t17: u32;
	if ((x41) > (0u32)) {
		t17 = x41;
	} else {
		t17 = 1u32;
	}
	let t18 = i13d2d51d43a9d28e(l, lid0, splat(u32::MAX), arg5, 2u32, t16.wrapping_add(40u32.wrapping_mul(t17)) as u64);
	if !(t18) {
		return;
	}
	let t19 = Z1;
	x42 = t19;
	x43 = 0u32;
	loop {
		if !(x43 < x35) { break; }
		let t20 = splat((x37.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x43)) as u64) as usize) as *const u32).read_unaligned());
		x42 = R([vaddq_u32(x42[0], t20[0])]);
		let t21 = x43;
		x43 = x43.wrapping_add(1u32);
	}
	let t22 = i592420048217a63d(l, lid0, t0.as_ptr(), x38, x39, x35);
	x45 = i5a0fb8a3509a2d25(l, lid0, t0.as_ptr(), x38, x35);
	x46 = 0u32;
	loop {
		if !(x46 < x45) { break; }
		x47 = x30.wrapping_add(x46);
		let t23 = iota(x47);
		let t24 = splat(x45);
		let t25: R<1> = R([vcltq_u32(t23[0], t24[0])]);
		let mut t26: R<1> = t25;
		if any(&t25) {
			let t27: R<1>;
			let t28 = bits(&t25);
			if t28.count_ones() <= 2 {
				let mut t29 = [0u32; 16];
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					let t31 = i65f736913df52766(l, lid0, t22.as_ptr(), x47.wrapping_add(j as u32));
					t29[j] = vgetq_lane_u32::<0>(t31[0]);
				}
				t27 = core::mem::transmute::<[u32; 16], R<1>>(t29);
			} else {
				t27 = ie4d9c82e00722f5d(l, lid0, t25, t22.as_ptr(), x47);
			}
			t26 = R([vbslq_u32(t25[0], t27[0], t26[0])]);
		}
		x48 = t26;
		let mut t32 = Z1;
		let t33: R<1> = R([vmvnq_u32(x48[0])]);
		{
			let t34 = splat(1u32);
			t32 = R([vbslq_u32(x48[0], t34[0], t32[0])]);
		}
		{
			t32 = R([vbslq_u32(t33[0], t19[0], t32[0])]);
		}
		let t35 = i5f9cdb7de8d76d07(l, lid0, splat(u32::MAX), t32, x30, x31, arg29);
		let t36 = iota(0u32);
		x49_0 = ld_u32((t35.as_ptr() as *const u8) as *const u8, t36, 8);
		x49_4 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(4) as *const u8, t36, 8);
		{
			let t37: R<1>;
			let t38 = bits(&x48);
			if t38.count_ones() <= 2 {
				let mut t39 = [0u32; 16];
				let mut t40 = t38;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x40);
					t39[j] = t41;
				}
				t37 = core::mem::transmute::<[u32; 16], R<1>>(t39);
			} else {
				let t42 = ifaeaa7447b81b56f(l, lid0, x48, x40);
				t37 = splat(t42);
			}
			let t43: R<1>;
			let t44 = bits(&x48);
			if t44.count_ones() <= 2 {
				let mut t45 = [0u32; 16];
				let mut t46 = t44;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = i6874341529fc457a(l, lid0, splat(u32::MAX), x37, x40);
					t45[j] = t47;
				}
				t43 = core::mem::transmute::<[u32; 16], R<1>>(t45);
			} else {
				let t48 = i6874341529fc457a(l, lid0, x48, x37, x40);
				t43 = splat(t48);
			}
			let t49 = splat(32u32);
			let t50: R<1> = R([vmulq_u32(t49[0], t43[0])]);
			let t51: R<1> = R([vaddq_u32(t37[0], t50[0])]);
			let t52: R<1> = R([vaddq_u32(x42[0], x49_0[0])]);
			let t53 = splat(2u32);
			let t54: R<1> = R([vmulq_u32(t53[0], t52[0])]);
			let t55: R<1> = R([vaddq_u32(t54[0], t19[0])]);
			let t56 = splat(4u32);
			let t57: R<1> = R([vmulq_u32(t56[0], t55[0])]);
			let t58: R<1> = R([vaddq_u32(t51[0], t57[0])]);
			let t59 = splat(x35);
			let t60 = words1(t58);
			stj_u32(x48, t59, |j| (x37 as *mut u8).add(t60[j] as usize * 1));
			let t61: R<1>;
			let t62 = bits(&x48);
			if t62.count_ones() <= 2 {
				let mut t63 = [0u32; 16];
				let mut t64 = t62;
				while t64 != 0 {
					let j = t64.trailing_zeros() as usize;
					t64 &= t64 - 1;
					let t65 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x40);
					t63[j] = t65;
				}
				t61 = core::mem::transmute::<[u32; 16], R<1>>(t63);
			} else {
				let t66 = ifaeaa7447b81b56f(l, lid0, x48, x40);
				t61 = splat(t66);
			}
			let t67: R<1>;
			let t68 = bits(&x48);
			if t68.count_ones() <= 2 {
				let mut t69 = [0u32; 16];
				let mut t70 = t68;
				while t70 != 0 {
					let j = t70.trailing_zeros() as usize;
					t70 &= t70 - 1;
					let t71 = i6874341529fc457a(l, lid0, splat(u32::MAX), x37, x40);
					t69[j] = t71;
				}
				t67 = core::mem::transmute::<[u32; 16], R<1>>(t69);
			} else {
				let t72 = i6874341529fc457a(l, lid0, x48, x37, x40);
				t67 = splat(t72);
			}
			let t73: R<1> = R([vmulq_u32(t49[0], t67[0])]);
			let t74: R<1> = R([vaddq_u32(t61[0], t73[0])]);
			let t75: R<1> = R([vaddq_u32(x42[0], x49_0[0])]);
			let t76: R<1> = R([vmulq_u32(t53[0], t75[0])]);
			let t77 = splat(1u32);
			let t78: R<1> = R([vaddq_u32(t76[0], t77[0])]);
			let t79: R<1> = R([vmulq_u32(t56[0], t78[0])]);
			let t80: R<1> = R([vaddq_u32(t74[0], t79[0])]);
			let t81 = words1(t80);
			stj_u32(x48, t23, |j| (x37 as *mut u8).add(t81[j] as usize * 1));
		}
		x42 = R([vaddq_u32(x42[0], x49_4[0])]);
		x46 = x46.wrapping_add(x31);
	}
}

/// `sk_sign`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8fa391c66739d81b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(1u32);
	let t1: R<1> = R([vandq_u32(x0[0], t0[0])]);
	let t2 = eq64(cat_w(t1, Z1), splat64(0u64));
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6 = splat(1i32 as u32);
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0])]);
	}
	{
		let t7 = splat((-1i32) as u32);
		t3 = R([vbslq_u32(t5[0], t7[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `merge_places_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i900dcdb4094a5d00(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, x27: u32, x28: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut x37 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x30 = ia633b00d1c38c00e(l, lid0, arg5, x3, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(16u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = i68b1b0592c76ad56(l, lid0, live, t0.as_ptr(), arg1, arg2, 0i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = i10ec81a4ee76e698(l, lid0, live, t13, t16);
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t19 = ix_on(live, t14);
		let t20 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t19, 208);
		let t21 = i395a41c26edc114a(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t22 = ix_on(live, t14);
		let t23 = ld_u32((t21.as_ptr() as *const u8) as *const u8, t22, 184);
		let t24 = iea67eccbc5506dda(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t25: R<1> = R([vmulq_u32(t23[0], t24[0])]);
		let t26 = i03b1c4100f556941(l, lid0, live, t18, t20, t25);
		let t27 = ix_on(live, t14);
		let t28 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t27, 64);
		let t29 = ix_on(live, t14);
		let t30 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t29, 40);
		let t31 = ix_on(live, t14);
		let t32 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t31, 40);
		x37 = i869658fcd4733343(l, lid0, live, t28, 32u32, t30, t32);
		let t33 = iafa774092d0910a3(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t34: R<1> = R([vcltq_u32(t1[0], t33[0])]);
		let t35: R<1> = R([vandq_u32(live[0], t34[0])]);
		if any(&t35) {
			i1fb898d5d4a4ba6b(l, lid0, t35, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x35, x32);
		}
		let t36 = i395a41c26edc114a(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t37 = ix_on(live, t14);
		let t38 = ld_u32((t36.as_ptr() as *const u8) as *const u8, t37, 184);
		let t39 = iea67eccbc5506dda(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t40: R<1> = R([vmulq_u32(t38[0], t39[0])]);
		let t41: R<1> = R([vcltq_u32(t1[0], t40[0])]);
		let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
		if any(&t42) {
			let t43 = i9555a696e829ff87(l, lid0, t42, t12.as_ptr() as *const u8, 0u32, x35);
			let t44 = bits(&t42);
			if t44.count_ones() <= 2 {
				let t45 = core::mem::transmute::<R<1>, [u32; 16]>(x37);
				let mut t46 = t44;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47: *const u8 = ((t26.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t48: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
					i8d405efc222a9824(l, lid0, x35, t47, t48, t45[j], x32.wrapping_add(j as u32));
				}
			} else {
				i0ff089e5c31e2a10(l, lid0, t42, x35, t26.as_ptr() as *const u8, 0u32, t43.as_ptr() as *const u8, 0u32, x37, x32);
			}
		}
		let t49 = i395a41c26edc114a(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t50 = ix_on(live, t14);
		let t51 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 184);
		let t52 = i9555a696e829ff87(l, lid0, live, t12.as_ptr() as *const u8, 0u32, x35);
		let t53 = ix_on(live, t14);
		let t54 = ld_u32((t52.as_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t53, 200);
		let t55 = splat(1u32);
		let t56: R<1> = R([vaddq_u32(t54[0], t55[0])]);
		let t57: R<1> = R([vmulq_u32(t51[0], t56[0])]);
		let t58: R<1> = R([vcltq_u32(t1[0], t57[0])]);
		let t59: R<1> = R([vandq_u32(live[0], t58[0])]);
		if any(&t59) {
			let t60 = i9555a696e829ff87(l, lid0, t59, t12.as_ptr() as *const u8, 0u32, x35);
			let t61 = bits(&t59);
			if t61.count_ones() <= 2 {
				let t62 = core::mem::transmute::<R<1>, [u32; 16]>(x37);
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64: *const u8 = ((t26.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t65: *const u8 = ((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
					i63053bb417b59ad9(l, lid0, x35, t64, t65, t62[j], x32.wrapping_add(j as u32));
				}
			} else {
				idc447a4279b3b50c(l, lid0, t59, x35, t26.as_ptr() as *const u8, 0u32, t60.as_ptr() as *const u8, 0u32, x37, x32);
			}
		}
	}
}

/// `r64`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90a502af94061c4f(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_add(63u32) & (!63u32);
	return res;
}

/// `sk_vlen`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90dca857219f549d(l: &Launch, lid0: u32, k: R<1>, mut x0: R<2>) -> R<1> {
	let mut x1 = Z1;
	let mut live = k;
	let mut res = Z1;
	x1 = splat(1u32);
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let mut x0_j: u64 = (t3[16 + j] as u64) << 32 | t3[j] as u64;
				let t4 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut x1_j: u32 = t4[j];
				loop {
					if !(x0_j >= 128u64) { break; }
					let t5 = x1_j;
					x1_j = x1_j.wrapping_add(1u32);
					x0_j = x0_j.wrapping_shr(7u64 as u32);
				}
				let mut t6 = words2(x0);
				t6[j] = x0_j as u32;
				t6[16 + j] = (x0_j as u64 >> 32) as u32;
				x0 = regs2(t6);
				let mut t7 = words1(x1);
				t7[j] = x1_j as u32;
				x1 = regs1(t7);
			}
			break;
		}
		let t8 = ge64(x0, splat64(128u64));
		t0 = R([vandq_u32(t0[0], t8[0])]);
		if !any(&t0) { break; }
		let t9 = x1;
		x1 = R([vsubq_u32(x1[0], t0[0])]);
		let t10: R<1> = R([vandq_u32(t0[0], live[0])]);
		x0 = shr64(x0, 7u64 as u32);
	}
	res = x1;
	return res;
}

/// `consolidate_xpasses_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i914e61b3feab8274(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, x27: u32, x28: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x30 = ia633b00d1c38c00e(l, lid0, arg5, x3, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(16u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = i219b64a821183566(l, lid0, live, t0.as_ptr(), arg1, arg2, 1i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i0aa8d24318f1973d(l, lid0, live, t13, (t12.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t16 = idf15d465efeb3803(l, lid0, live, t12.as_ptr());
		let t17 = ibb398414e703c345(l, lid0, live, t14.as_ptr());
		let t18 = if0f919d1e21f7900(l, lid0, live, t15, (t12.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned(), (t16.as_ptr() as *const u32).read_unaligned().wrapping_mul(t17));
		let t19 = i31094903b6b44f74(l, lid0, live, t14.as_ptr());
		x37 = ia4a1ab86f8177c7b(l, lid0, live, (t14.as_ptr() as *const *const u8).read_unaligned(), 24u32, t19);
		let t20 = splat(x37);
		let t21: R<1> = R([vcltq_u32(t1[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
		if any(&t22) {
			let t23 = i8193aa3baa35a18f(l, lid0, t22, t14.as_ptr());
			let t24: R<1>;
			let t25 = bits(&t22);
			if t25.count_ones() <= 2 {
				let mut t26 = [0u32; 16];
				let mut t27 = t25;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i31094903b6b44f74(l, lid0, splat(u32::MAX), t14.as_ptr());
					t26[j] = t28;
				}
				t24 = core::mem::transmute::<[u32; 16], R<1>>(t26);
			} else {
				let t29 = i31094903b6b44f74(l, lid0, t22, t14.as_ptr());
				t24 = splat(t29);
			}
			let t30 = bits(&t22);
			if t30.count_ones() <= 2 {
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t24);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					ic391731326a70e7b(l, lid0, t23.as_ptr(), (t14.as_ptr() as *const *const u8).read_unaligned(), 24u32, (t14.as_ptr() as *const *const u8).read_unaligned(), (t14.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned(), (t14.as_ptr().wrapping_add(20usize) as *const u32).read_unaligned(), t31[j], x32.wrapping_add(j as u32));
				}
			} else {
				i629872b4d62a17a5(l, lid0, t22, t23.as_ptr(), (t14.as_ptr() as *const *const u8).read_unaligned(), 24u32, (t14.as_ptr() as *const *const u8).read_unaligned(), (t14.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned(), (t14.as_ptr().wrapping_add(20usize) as *const u32).read_unaligned(), t24, x32);
			}
		}
		let t33: R<1> = R([vbicq_u32(live[0], t21[0])]);
		if any(&t33) {
			let t34 = id0bc0e032c7d5e0c(l, lid0, t33, t12.as_ptr(), x35);
			let t35 = i35cd6110cd1705aa(l, lid0, t33, t18.as_ptr(), t34.as_ptr());
			let t36 = idf15d465efeb3803(l, lid0, t33, t12.as_ptr());
			let t37: R<1>;
			let t38 = bits(&t33);
			if t38.count_ones() <= 2 {
				let mut t39 = [0u32; 16];
				let mut t40 = t38;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = ibb398414e703c345(l, lid0, splat(u32::MAX), t14.as_ptr());
					t39[j] = t41;
				}
				t37 = core::mem::transmute::<[u32; 16], R<1>>(t39);
			} else {
				let t42 = ibb398414e703c345(l, lid0, t33, t14.as_ptr());
				t37 = splat(t42);
			}
			let t43 = splat((t36.as_ptr() as *const u32).read_unaligned());
			let t44: R<1> = R([vmulq_u32(t43[0], t37[0])]);
			let t45 = bits(&t33);
			if t45.count_ones() <= 2 {
				let t46 = core::mem::transmute::<R<1>, [u32; 16]>(t44);
				let mut t47 = t45;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					i2f456f3044f14153(l, lid0, t35.as_ptr(), (t14.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t18.as_ptr() as *const *const u8).read_unaligned(), (t18.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t18.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned(), t46[j], x32.wrapping_sub(x37).wrapping_add(j as u32));
				}
			} else {
				ic269844a8aacb6cb(l, lid0, t33, t35.as_ptr(), (t14.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t18.as_ptr() as *const *const u8).read_unaligned(), (t18.as_ptr().wrapping_add(24usize) as *const u32).read_unaligned(), (t18.as_ptr().wrapping_add(28usize) as *const u32).read_unaligned(), t44, x32.wrapping_sub(x37));
			}
		}
	}
}

/// `text_char`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i917c19a67cad7346(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(55296u32);
	let t1: R<1> = R([vcltq_u32(x0[0], t0[0])]);
	let t2 = splat(57344u32);
	let t3: R<1> = R([vcgeq_u32(x0[0], t2[0])]);
	let t4 = splat(1114111u32);
	let t5: R<1> = R([vcleq_u32(x0[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t3[0], t5[0])]);
	res = R([vorrq_u32(t1[0], t6[0])]);
	return res;
}

/// `layer_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i923e9125912f276d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 64] {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3_0: *const u8 = core::ptr::null();
	let mut x3_8: *const u8 = core::ptr::null();
	let mut x3_16: *const u8 = core::ptr::null();
	let mut x3_24: *const u8 = core::ptr::null();
	let mut x3_32: u32 = 0;
	let mut x3_36: u32 = 0;
	let mut x3_40: u32 = 0;
	let mut x3_44: u32 = 0;
	let mut x3_48: u32 = 0;
	let mut x3_52: u32 = 0;
	let mut x3_56: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	x2 = i3263a9b19f7c8ac8(l, lid0, live, x0, x1);
	x3_0 = x2.wrapping_add((x2.wrapping_add(336usize) as *const u64).read_unaligned() as usize);
	x3_8 = x2.wrapping_add((x2.wrapping_add(344usize) as *const u64).read_unaligned() as usize);
	x3_16 = x2.wrapping_add((x2.wrapping_add(352usize) as *const u64).read_unaligned() as usize);
	x3_32 = ie713fe6cb41d6eb5(l, lid0, live, x3_0);
	x3_36 = i33913ec16f0e851f(l, lid0, live, x3_0);
	let t0: u32;
	if (((((x3_0.wrapping_add(4usize) as *const u32).read_unaligned()) & (64u32))) != (0u32)) {
		t0 = (x3_0.wrapping_add(208usize) as *const u32).read_unaligned();
	} else {
		t0 = 4294967295u32;
	}
	x3_40 = t0;
	x3_44 = (x2.wrapping_add(424usize) as *const u32).read_unaligned();
	x3_48 = (x2.wrapping_add(428usize) as *const u32).read_unaligned();
	x3_24 = x2.wrapping_add(424usize).wrapping_add(48usize);
	x3_56 = i9b06c6fc5c7d5fe9(l, lid0, live, x0);
	let mut t1 = [0u8; 64];
	(t1.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x3_0);
	(t1.as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x3_8);
	(t1.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x3_16);
	(t1.as_mut_ptr().add(24) as *mut *const u8).write_unaligned(x3_24);
	(t1.as_mut_ptr().add(32) as *mut u32).write_unaligned(x3_32);
	(t1.as_mut_ptr().add(36) as *mut u32).write_unaligned(x3_36);
	(t1.as_mut_ptr().add(40) as *mut u32).write_unaligned(x3_40);
	(t1.as_mut_ptr().add(44) as *mut u32).write_unaligned(x3_44);
	(t1.as_mut_ptr().add(48) as *mut u32).write_unaligned(x3_48);
	(t1.as_mut_ptr().add(52) as *mut u32).write_unaligned(x3_52);
	(t1.as_mut_ptr().add(56) as *mut *const u8).write_unaligned(x3_56);
	res = (t1.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

