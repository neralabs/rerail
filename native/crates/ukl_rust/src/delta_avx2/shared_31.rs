//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `parts_seal`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i946ddbd1dfdfe129(l: &Launch, lid0: u32, x0: *const u8, mut x1: R<1>, x2: u32, x3: u32, arg8: *const u8) -> R<1> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x5, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15, mut x19, mut x20_0, mut x20_4] = [Z1; 10];
	let [mut x13, mut x14, mut x18] = [Z2; 3];
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let t0 = ia87517d7e8824567(l, lid0, splat(u32::MAX), x1, x2, arg8);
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
				let t5 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut x1_j: u32 = t5[j];
				let t6 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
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
				let mut t21x = [0u32; 8];
				let mut t21y = [0u32; 8];
				for r in 0..1 { vst1q_u32(t21x.as_mut_ptr().add(8 * r), x8[r]); vst1q_u32(t21y.as_mut_ptr().add(8 * r), t20[r]); }
				for j in 0..8 { t21x[j] = (t21x[j] as u32).checked_div(t21y[j] as u32).unwrap_or(0) as u32; }
				x9 = R([vld1q_u32(t21x.as_ptr().add(0))]);
				let t22 = splat(x7);
				let mut t23x = [0u32; 8];
				let mut t23y = [0u32; 8];
				for r in 0..1 { vst1q_u32(t23x.as_mut_ptr().add(8 * r), x8[r]); vst1q_u32(t23y.as_mut_ptr().add(8 * r), t22[r]); }
				for j in 0..8 { t23x[j] = (t23x[j] as u32).checked_rem(t23y[j] as u32).unwrap_or(0) as u32; }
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
			if (8u32) == 8u32 && ((x17.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t68) {
				let t71 = (x0 as *const u8).add((x17.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
				let t72 = vld2q_u32((t71 as *const u32).add(0));
				t70 = R([t72.0, t72.1]);
			} else {
				let mut t73 = Z2;
				if ((x17.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t68) {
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
		if (8u32) == 8u32 && ((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t62) {
			let t81 = (x0 as *const u8).add((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
			let t82 = vld2q_u32((t81 as *const u32).add(0));
			t80 = R([t82.0, t82.1]);
		} else {
			let mut t83 = Z2;
			if ((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t62) {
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
		let t94 = ib959f363e7329cc2(l, lid0, t62, t91, x2, x3, arg8);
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
	if (((x2) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 7))) {
	} else {
		let t107 = iota(x2);
		let t108: R<1> = R([vceqq_u32(t107[0], t61[0])]);
		let t109: R<1> = R([vandq_u32(live[0], t108[0])]);
		{
			let t110 = splat(8u32);
			let t111: R<1> = R([vmulq_u32(t110[0], x15[0])]);
			let t112 = splat(16u32);
			let t113: R<1> = R([vaddq_u32(t112[0], t111[0])]);
			let t114 = core::mem::transmute::<R<1>, [u32; 8]>(t113);
			let t115 = bits(&t109);
			if t115 != 0 { let j = 31 - t115.leading_zeros() as usize; (x0.wrapping_add(320usize) as *mut u64).write_unaligned((t114[j] as usize).wrapping_mul(1) as u64); }
			let t116 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
			let t117 = bits(&t109);
			if t117 != 0 { let j = 31 - t117.leading_zeros() as usize; (x0.wrapping_add(328usize) as *mut u64).write_unaligned((t116[j] as usize).wrapping_mul(1) as u64); }
		}
	}
	res = x15;
	return res;
}

/// `fx_own`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9485cf7ab08bfcc9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
    let a0: u32 = (x1.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = i096e30986a79374c(l, lid0, live, x0, x2, 4u32);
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

/// `delta_net_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94c9c8dbe2b963e8(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z1; 4];
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t2, 200);
		let t4 = splat(x4);
		let t5: R<1> = R([vcltq_u32(t4[0], t3[0])]);
		t0 = R([vandq_u32(t0[0], t5[0])]);
		if !any(&t0) { break; }
		let t6 = splat(x4);
		let t7 = i9a821bfbf336214e(l, lid0, t0, x1b, x1i, x2, t6);
		let t8: R<2>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(t7);
			let mut t12 = [0u32; 16];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t10[8 + j] as u64) << 32 | t10[j] as u64, (t11[8 + j] as u64) << 32 | t11[j] as u64);
				let t15: u64 = t14;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t8 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			let t16 = splat64(0u64);
			t8 = i9746db4fcee249a6(l, lid0, t0, t16, 0u32, x3, t7);
		}
		x3 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t8[r], x3[r])));
		let t17: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t19 = splat64(0u64);
	let t20 = splat64(24301u64);
	x3 = i9746db4fcee249a6(l, lid0, live, t19, 0u32, x3, t20);
	let t21 = iota(x0i);
	let t22 = ix_on(live, t21);
	let t23 = ld_u64(x0b as *const u8, t22, 80);
	x5 = i57147dbb4485bbdb(l, lid0, live, t23);
	let t24 = addrs_w(x5, live);
	let t25 = ix_on(live, t21);
	let t26 = ld_u64(x0b as *const u8, t25, 80);
	let t27 = t26 + splat64(632u64);
	x6 = lda_u32(t27, live);
	let t28: R<1> = R([x3[0]]);
	x7 = R([vandq_u32(t28[0], x6[0])]);
	let mut t29 = live;
	loop {
		let t30 = splat(if true { u32::MAX } else { 0 });
		t29 = R([vandq_u32(t29[0], t30[0])]);
		if !any(&t29) { break; }
		let t31: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t32: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t33 = cat_w(t31, t32);
		let t34 = x5 + t33;
		let t35: R<1>;
		let t36 = bits(&t29);
		if t36.count_ones() <= 2 {
			let t37 = core::mem::transmute::<R<2>, [u32; 16]>(t34);
			let mut t38 = [0u32; 8];
			let mut t39 = t36;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as u64 as usize as *const u8);
				t38[j] = t40;
			}
			t35 = core::mem::transmute::<[u32; 8], R<1>>(t38);
		} else {
			t35 = i37864869d0862691(l, lid0, t29, t34);
		}
		x8 = t35;
		let t41 = Z1;
		let t42: R<1> = R([vceqq_u32(x8[0], t41[0])]);
		let t43: R<1> = R([vandq_u32(t29[0], t42[0])]);
		{
			let t44 = splat(0i32 as u32);
			res = R([vbslq_u32(t43[0], t44[0], res[0])]);
			live = R([vbicq_u32(live[0], t43[0])]);
		}
		let t45: R<1> = R([vandq_u32(t29[0], live[0])]);
		if any(&t45) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t46 = t45;
			loop {
				let t47 = iota(x1i);
				let t48 = ix_on(t46, t47);
				let t49 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t48, 200);
				let t50 = splat(x10);
				let t51: R<1> = R([vcltq_u32(t50[0], t49[0])]);
				let t52: R<1> = R([vandq_u32(t51[0], x9[0])]);
				t46 = R([vandq_u32(t46[0], t52[0])]);
				if !any(&t46) { break; }
				let t53 = ix_on(t46, t21);
				let t54 = ld_u64(x0b as *const u8, t53, 80);
				let t55 = splat(1u32);
				let t56: R<1> = R([vsubq_u32(x8[0], t55[0])]);
				let t57: R<2>;
				let t58 = bits(&t46);
				if t58.count_ones() <= 2 {
					let t59 = core::mem::transmute::<R<2>, [u32; 16]>(t54);
					let t60 = core::mem::transmute::<R<1>, [u32; 8]>(t56);
					let mut t61 = [0u32; 16];
					let mut t62 = t58;
					while t62 != 0 {
						let j = t62.trailing_zeros() as usize;
						t62 &= t62 - 1;
						let t63 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t60[j], x10);
						let t64: u64 = t63 as u64;
						t61[j] = t64 as u32;
						t61[8 + j] = (t64 >> 32) as u32;
					}
					t57 = core::mem::transmute::<[u32; 16], R<2>>(t61);
				} else {
					let t65 = splat(x10);
					t57 = ida10d64194e4ab8c(l, lid0, t46, t54, t56, t65);
				}
				let t66 = splat(x10);
				let t67 = i9a821bfbf336214e(l, lid0, t46, x1b, x1i, x2, t66);
				let t68 = eq64(t57, t67);
				x9 = R([vbslq_u32(t46[0], t68[0], x9[0])]);
				let t69: R<1> = R([vandq_u32(t46[0], live[0])]);
				let t70 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t71: R<1> = R([vandq_u32(t45[0], x9[0])]);
			if any(&t71) {
				let t72 = ix_on(t71, t21);
				let t73 = ld_u64(x0b as *const u8, t72, 80);
				let t74: R<1>;
				let t75 = bits(&t71);
				if t75.count_ones() <= 2 {
					let t76 = core::mem::transmute::<R<2>, [u32; 16]>(t73);
					let t77 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut t78 = [0u32; 8];
					let mut t79 = t75;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i97e47de068cd17ae(l, lid0, splat(u32::MAX), ((t76[8 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
						t78[j] = t80 as u32;
					}
					t74 = core::mem::transmute::<[u32; 8], R<1>>(t78);
				} else {
					t74 = icf1759c879d72208(l, lid0, t71, t73, x7);
				}
				res = R([vbslq_u32(t71[0], t74[0], res[0])]);
				live = R([vbicq_u32(live[0], t71[0])]);
			}
		}
		let t81: R<1> = R([vandq_u32(t29[0], live[0])]);
		let t82 = splat(1u32);
		let t83: R<1> = R([vaddq_u32(x7[0], t82[0])]);
		x7 = R([vandq_u32(t83[0], x6[0])]);
		t29 = R([vandq_u32(t29[0], live[0])]);
	}
	res
}

/// `cache_commit_commit_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94de0586fcc07480(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `cd_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95883d5f5c3defea(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(320usize) as *const u32).read_unaligned();
	return res;
}

/// `rr_string`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95f9b6a54f754f26(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: *const u8) -> R<1> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z1; 4];
	let [mut x3_0, mut x4_0] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let t0 = id3efa93df05beb71(l, lid0, splat(u32::MAX), x0, x1);
	let t1 = iota(0u32);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t1, 24);
	let t2 = addrs_w(x3_0, splat(u32::MAX));
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t1, 24);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t1, 24);
	let t3 = id93b383fcb895123(l, lid0, splat(u32::MAX), x0, x1);
	let t4 = splat(46u32);
	let t5: R<1> = R([vcneq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vsubq_u32(x3_12[0], x3_8[0])]);
	let t7 = splat(2u32);
	let t8: R<1> = R([vcltq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vorrq_u32(t5[0], t8[0])]);
	let t10: R<1> = R([x3_8[0]]);
	let t11 = x3_0 + cat_w(t10, Z1);
	let t12 = lda_u8(t11, splat(u32::MAX));
	let t13 = splat(34i32 as u32);
	let t14: R<1> = R([vcneq_u32(t12[0], t13[0])]);
	let t15: R<1> = R([vorrq_u32(t9[0], t14[0])]);
	let t16 = splat(1u32);
	let t17: R<1> = R([vsubq_u32(x3_12[0], t16[0])]);
	let t18: R<1> = R([t17[0]]);
	let t19 = x3_0 + cat_w(t18, Z1);
	let t20 = lda_u8(t19, splat(u32::MAX));
	let t21: R<1> = R([vcneq_u32(t20[0], t13[0])]);
	let t22: R<1> = R([vorrq_u32(t15[0], t21[0])]);
	{
		let t23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t22[0], t23[0], res[0])]);
		live = R([vbicq_u32(live[0], t22[0])]);
	}
	if any(&live) {
		x4_0 = splat64((0usize as *const u8) as usize as u64);
		let t24 = addrs_w(x4_0, live);
		let t25 = Z1;
		x4_8 = t25;
		x4_12 = t25;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t26 = addrs_w(x4_0, live);
		x4_8 = R([vaddq_u32(x3_8[0], t16[0])]);
		x4_12 = R([vsubq_u32(x3_12[0], t16[0])]);
		x4_16 = 1i32 != 0;
		let t27 = core::mem::transmute::<R<2>, [u32; 16]>(x4_0);
		let t28 = bits(&live);
		if t28 != 0 { let j = 31 - t28.leading_zeros() as usize; (x2 as *mut *const u8).write_unaligned(((t27[8 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8); }
		let t29 = bits(&live);
		if t29 != 0 {
		    let j = 31 - t29.leading_zeros() as usize;
		    (x2.wrapping_add(8) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x4_8)[j]);
		}
		let t30 = bits(&live);
		if t30 != 0 {
		    let j = 31 - t30.leading_zeros() as usize;
		    (x2.wrapping_add(12) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x4_12)[j]);
		}
		if any(&live) { (x2.wrapping_add(16) as *mut bool).write_unaligned(x4_16); }
		if any(&live) { (x2.wrapping_add(17) as *mut u8).write_unaligned(x4_17); }
		if any(&live) { (x2.wrapping_add(18) as *mut u16).write_unaligned(x4_18); }
		if any(&live) { (x2.wrapping_add(20) as *mut u32).write_unaligned(x4_20); }
		let mut t31 = [[0u8; 24]; 8];
		let t32 = core::mem::transmute::<R<2>, [u32; 16]>(x4_0);
		let t33 = core::mem::transmute::<R<1>, [u32; 8]>(x4_8);
		let t34 = core::mem::transmute::<R<1>, [u32; 8]>(x4_12);
		for j in 0..8 { (t31[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8); (t31[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t33[j]); (t31[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t34[j]); (t31[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t31[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t31[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t31[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t35: R<1>;
		let t36 = bits(&live);
		if t36.count_ones() <= 2 {
			let mut t37 = [0u32; 8];
			let mut t38 = t36;
			while t38 != 0 {
				let j = t38.trailing_zeros() as usize;
				t38 &= t38 - 1;
				let t39: *const u8 = ((t31.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t40 = i98c01bc4a4fca4f2(l, lid0, splat(u32::MAX), t39);
				t37[j] = vgetq_lane_u32::<0>(t40[0]);
			}
			t35 = core::mem::transmute::<[u32; 8], R<1>>(t37);
		} else {
			t35 = i302f6e1bb6f336e2(l, lid0, live, t31.as_ptr() as *const u8, 0u32);
		}
		res = R([vbslq_u32(live[0], t35[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `runs_claim`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96a440e2de3aaf62(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut x2: u32 = 0;
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x3 = ia580efaaa6ebae1e(l, lid0, live, x0.wrapping_add(336usize), x1);
	let t0 = splat(x1);
	let t1: R<1> = R([vaddq_u32(x3[0], t0[0])]);
	let t2 = splat(x2);
	let t3: R<1> = R([vcgtq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = splat(x1);
		let t6: R<1> = R([vaddq_u32(x3[0], t5[0])]);
		let t7 = splat(x2);
		let t8: R<1> = R([vcgtq_u32(x3[0], t7[0])]);
		let mut t9 = Z1;
		let t10: R<1> = R([vandq_u32(t4[0], t8[0])]);
		let t11: R<1> = R([vbicq_u32(t4[0], t8[0])]);
		{
			t9 = R([vbslq_u32(t10[0], x3[0], t9[0])]);
		}
		{
			let t12 = splat(x2);
			t9 = R([vbslq_u32(t11[0], t12[0], t9[0])]);
		}
		let t13: R<1> = R([vsubq_u32(t6[0], t9[0])]);
		let t14 = splat64(x0.wrapping_add(340usize) as usize as u64);
		let t15 = i71bb1b75f391f696(l, lid0, t4, t14, t13);
		let t16 = splat(4294967295u32);
		res = R([vbslq_u32(t4[0], t16[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x3[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `po_joins`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96b817c07c02905d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	x3 = i64c3eb7aecb3493b(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = i3101405974d17494(l, lid0, live, t2, 26u32);
	let t4 = ne64(x3, t3);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	let mut t6: R<1> = t4;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x1b as *const u8, t7, 64);
		let t9: R<2>;
		let t10 = bits(&t5);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(t8);
			let mut t12 = [0u32; 16];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, 25u32);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t9 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			t9 = i3101405974d17494(l, lid0, t5, t8, 25u32);
		}
		let t16 = ne64(x3, t9);
		t6 = R([vbslq_u32(t5[0], t16[0], t6[0])]);
	}
	let t17: R<1> = R([vandq_u32(live[0], t6[0])]);
	let mut t18: R<1> = t6;
	if any(&t17) {
		let t19 = ix_on(t17, t0);
		let t20 = ld_u64(x1b as *const u8, t19, 64);
		let t21: R<2>;
		let t22 = bits(&t17);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<2>, [u32; 16]>(t20);
			let mut t24 = [0u32; 16];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, 27u32);
				let t27: u64 = t26 as u64;
				t24[j] = t27 as u32;
				t24[8 + j] = (t27 >> 32) as u32;
			}
			t21 = core::mem::transmute::<[u32; 16], R<2>>(t24);
		} else {
			t21 = i3101405974d17494(l, lid0, t17, t20, 27u32);
		}
		let t28 = ne64(x3, t21);
		t18 = R([vbslq_u32(t17[0], t28[0], t18[0])]);
	}
	res = t18;
	return res;
}

/// `cache_sizes`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96e62f9ad7b0f2c5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2 = [0u8; 16];
	let mut live = k;
	let mut res: u32 = 0;
	if any(&live) { core::ptr::write_bytes((x2.as_mut_ptr() as *const u8) as *mut u8, 0, 16); }
	((x2.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(0u32);
	res = i5616f881f1d09f69(l, lid0, live, x0, x1, 0u32, x2.as_mut_ptr() as *const u8);
	return res;
}

/// `change_rows_change_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97181dcae0d24691(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
		let t1 = Z1;
		let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<1>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
				t4 = t5;
			}
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t3[0], t4[0])]);
			let t12: R<1> = R([vbicq_u32(t3[0], t4[0])]);
			{
				let t13 = splat(1u32);
				t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
			}
			{
				t10 = R([vbslq_u32(t12[0], t1[0], t10[0])]);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i4288f7b6373f447d(l, lid0, arg0, arg2, 0i32 != 0, t15, t16, 0u64 as u64 as usize as *const u8, x9, x10, arg8, arg8_x7);
}

/// `ch_is_test`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i972026263624b0b5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<2>, x5: R<2>, x6: R<1>, x7: R<1>, x8: R<1>, x9: R<2>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x20: u32 = 0;
	let [mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x21, mut x22, mut x24] = [Z1; 9];
	let [mut x10, mut x11, mut x12, mut x13, mut x23] = [Z2; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x10 = i28f2cc2fe7408237(l, lid0, live, x0, x6);
	x11 = ia88efc4e3f2d8073(l, lid0, live, x0, x6);
	let t0 = splat64(a0 as usize as u64);
	let t1 = splat(a1);
	let t2 = splat(4u32);
	x12 = ie66e47c31f67939d(l, lid0, live, t0, t1, x6, t2);
	let t3 = splat(5u32);
	x13 = ie66e47c31f67939d(l, lid0, live, t0, t1, x6, t3);
	let t4 = i33c18fc931fb820f(l, lid0, live, x1, 27u32);
	let t5 = eq64(x12, splat64(t4 as u64));
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		x14 = i55c674c02d803d49(l, lid0, t6, x0, x4, x5, x10, x11);
		let t7 = id96194c60cb67019(l, lid0, t6, x0, x1, x2, x3, x4, x5, x6, x14, &mut x15, &mut x16);
		let t8: R<1> = R([vmvnq_u32(t7[0])]);
		let t9: R<1> = R([vandq_u32(t6[0], t8[0])]);
		{
			let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t9[0], t10[0], res[0])]);
			live = R([vbicq_u32(live[0], t9[0])]);
		}
		let t11: R<1> = R([vandq_u32(t6[0], live[0])]);
		if any(&t11) {
			let t12 = splat64(x1 as usize as u64);
			let t13 = i536ff8918a7fb07d(l, lid0, t11, t12, x13, x14, x15, x16, &mut x17);
			let t14 = splat(4294967295u32);
			let t15: R<1> = R([vcneq_u32(t13[0], t14[0])]);
			res = R([vbslq_u32(t11[0], t15[0], res[0])]);
			live = R([vbicq_u32(live[0], t11[0])]);
		}
	}
	if any(&live) {
		x18 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x19 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x20 = 0u32;
		x21 = i55c674c02d803d49(l, lid0, live, x0, x4, x5, x10, x11);
		let mut t16 = live;
		loop {
			let t17 = splat(x20);
			let t18: R<1> = R([vcltq_u32(t17[0], x21[0])]);
			t16 = R([vandq_u32(t16[0], t18[0])]);
			if !any(&t16) { break; }
			let t19 = splat64((x20 as i64) as u64);
			x22 = i5e427e7102d757f3(l, lid0, t16, x0, x4, x5, x10, x11, t19);
			let t20 = splat(4294967295u32);
			let t21: R<1> = R([vceqq_u32(x22[0], t20[0])]);
			let t22: R<1> = R([vandq_u32(t16[0], t21[0])]);
			{
				let t23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t22[0], t23[0], res[0])]);
				live = R([vbicq_u32(live[0], t22[0])]);
			}
			let t24: R<1> = R([vandq_u32(t16[0], live[0])]);
			if any(&t24) {
				let t25 = cat_w(lo(x22), Z1);
				x24 = i34e74c19400f80bd(l, lid0, t24, x0, x4, t25, &mut x23);
				let t26 = Z1;
				let t27: R<1> = R([vceqq_u32(x24[0], t26[0])]);
				let t28: R<1> = R([vandq_u32(t24[0], t27[0])]);
				{
					let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t28[0], t29[0], res[0])]);
					live = R([vbicq_u32(live[0], t28[0])]);
				}
				let t30: R<1> = R([vandq_u32(t24[0], live[0])]);
				if any(&t30) {
					let t31 = splat(1u32);
					let t32: R<1> = R([vceqq_u32(x24[0], t31[0])]);
					let t33: R<1> = R([vandq_u32(t30[0], t32[0])]);
					let mut t34: R<1> = t32;
					if any(&t33) {
						let t35: R<1>;
						let t36 = bits(&t33);
						if t36.count_ones() <= 2 {
							let t37 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
							let t38 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
							let t39 = core::mem::transmute::<R<2>, [u32; 16]>(x23);
							let mut t40 = [0u32; 8];
							let mut t41 = t36;
							while t41 != 0 {
								let j = t41.trailing_zeros() as usize;
								t41 &= t41 - 1;
								let t42 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t37[j], t38[j], ((t39[8 + j] as u64) << 32 | t39[j] as u64) as i64);
								t40[j] = t42;
							}
							t35 = core::mem::transmute::<[u32; 8], R<1>>(t40);
						} else {
							t35 = i942dc814623c258a(l, lid0, t33, x1, x2, x3, x23);
						}
						let t43: R<1> = R([vceqq_u32(t35[0], t20[0])]);
						t34 = R([vbslq_u32(t33[0], t43[0], t34[0])]);
					}
					let t44: R<1> = R([vandq_u32(t30[0], t34[0])]);
					{
						let t45 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x18 = R([vbslq_u32(t44[0], t45[0], x18[0])]);
					}
					let t46 = splat(6u32);
					let t47: R<1> = R([vceqq_u32(x24[0], t46[0])]);
					let t48: R<1> = R([vandq_u32(t30[0], t47[0])]);
					{
						let t49 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x19 = R([vbslq_u32(t48[0], t49[0], x19[0])]);
					}
				}
			}
			let t50: R<1> = R([vandq_u32(t16[0], live[0])]);
			let t51 = x20;
			x20 = x20.wrapping_add(1u32);
			t16 = R([vandq_u32(t16[0], live[0])]);
		}
		if any(&live) {
			let t52: R<1> = R([vandq_u32(live[0], x18[0])]);
			{
				let t53 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t52[0], t53[0], res[0])]);
				live = R([vbicq_u32(live[0], t52[0])]);
			}
			if any(&live) {
				let t54: R<2>;
				let t55 = bits(&live);
				if t55.count_ones() <= 2 {
					let mut t56 = [0u32; 16];
					let mut t57 = t55;
					while t57 != 0 {
						let j = t57.trailing_zeros() as usize;
						t57 &= t57 - 1;
						let t58 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 26u32);
						let t59: u64 = t58 as u64;
						t56[j] = t59 as u32;
						t56[8 + j] = (t59 >> 32) as u32;
					}
					t54 = core::mem::transmute::<[u32; 16], R<2>>(t56);
				} else {
					let t60 = i33c18fc931fb820f(l, lid0, live, x1, 26u32);
					t54 = splat64(t60 as u64);
				}
				let t61 = eq64(x12, t54);
				let t62: R<1> = R([vandq_u32(live[0], t61[0])]);
				{
					let t63: R<1> = R([vmvnq_u32(x19[0])]);
					res = R([vbslq_u32(t62[0], t63[0], res[0])]);
					live = R([vbicq_u32(live[0], t62[0])]);
				}
				if any(&live) {
					let t64: R<2>;
					let t65 = bits(&live);
					if t65.count_ones() <= 2 {
						let mut t66 = [0u32; 16];
						let mut t67 = t65;
						while t67 != 0 {
							let j = t67.trailing_zeros() as usize;
							t67 &= t67 - 1;
							let t68 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 25u32);
							let t69: u64 = t68 as u64;
							t66[j] = t69 as u32;
							t66[8 + j] = (t69 >> 32) as u32;
						}
						t64 = core::mem::transmute::<[u32; 16], R<2>>(t66);
					} else {
						let t70 = i33c18fc931fb820f(l, lid0, live, x1, 25u32);
						t64 = splat64(t70 as u64);
					}
					let t71 = eq64(x12, t64);
					let t72: R<1> = R([vbicq_u32(live[0], t71[0])]);
					let mut t73: R<1> = t71;
					if any(&t72) {
						let t74: R<1> = R([vmvnq_u32(x7[0])]);
						let t75: R<1> = R([vandq_u32(x19[0], t74[0])]);
						let t76: R<1> = R([vmvnq_u32(x8[0])]);
						let t77: R<1> = R([vandq_u32(t75[0], t76[0])]);
						let t78: R<1> = R([vbicq_u32(t72[0], t77[0])]);
						let mut t79: R<1> = t77;
						if any(&t78) {
							let t80: R<1> = R([vmvnq_u32(x7[0])]);
							let t81: R<1> = R([vandq_u32(t78[0], t80[0])]);
							let mut t82: R<1> = t80;
							if any(&t81) {
								let t83 = eq64(x13, x9);
								let t84: R<1> = R([vbicq_u32(t81[0], t83[0])]);
								let mut t85: R<1> = t83;
								if any(&t84) {
									let t86 = i754acf1eb9c44677(l, lid0, t84, x0, x13);
									t85 = R([vbslq_u32(t84[0], t86[0], t85[0])]);
								}
								t82 = R([vbslq_u32(t81[0], t85[0], t82[0])]);
							}
							t79 = R([vbslq_u32(t78[0], t82[0], t79[0])]);
						}
						let t87: R<1> = R([vmvnq_u32(t79[0])]);
						t73 = R([vbslq_u32(t72[0], t87[0], t73[0])]);
					}
					res = R([vbslq_u32(live[0], t73[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `clif_rel_key_mix`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9746db4fcee249a6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	let t0 = splat64(0u64);
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = x5 ^ x6;
	x8 = x7 * splat64(11400714819323198485u64);
	x9 = shr64(x8, 29u64 as u32);
	x10 = x8 ^ x9;
	res = x10;
	return res;
}

/// `po_subset`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9768bd297959f993(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u64) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	loop {
		if !(x5 < x2) { break; }
		if (((((x3).wrapping_shr(((((((x0.wrapping_add(((((x1).wrapping_add(114688u32)).wrapping_add(x5)) as u64) as usize) as *const u8).read_unaligned()) as u32)) as u64)) as u32)) & (1u64))) != (0u64)) {
			x4 = x4 | 1u32.wrapping_shl(x5 as u32);
		}
		let t0 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `doc_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9772a13c6a743c15(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, arg1: *const u8, arg2: *const u8) -> [u8; 176] {
	let mut x3_0: u64 = 0;
	let mut x3_16: u64 = 0;
	let mut x3_24: u64 = 0;
	let mut live = k;
	let mut res: [u8; 176] = [0u8; 176];
	if !any(&live) { return res; }
	x3_0 = (arg2 as *const u64).read_unaligned();
	x3_16 = (arg2.wrapping_add(16) as *const u64).read_unaligned();
	x3_24 = (arg2.wrapping_add(24) as *const u64).read_unaligned();
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ic5ea95a42490b92f(l, lid0, live, t0, x3_0, t1, x3_16, x3_24, t2, t3);
	res = (t4.as_ptr() as *const [u8; 176]).read_unaligned();
	return res;
}

/// `probe_may`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97abe7a30354f859(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9: bool = false;
	let mut x10: u32 = 0;
	let mut x11: i64 = 0;
	let mut x12: u64 = 0;
	let mut x13: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = i23fa898e87babca6(l, lid0, live, (x0 as *const *const u8).read_unaligned(), x1);
	x3 = x2.wrapping_add(432usize);
	x4 = 0u32;
	x5 = (x3.wrapping_add(24usize) as *const u32).read_unaligned();
	't0: loop {
		if !(x4 < x5) { break; }
		't1: {
			x6 = 64u32.wrapping_add(x4.wrapping_mul(16u32));
			x7 = (x3.wrapping_add((x6.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			x8 = (x2.wrapping_add((400u32.wrapping_add(8u32.wrapping_mul(x4)) as u64) as usize) as *const u64).read_unaligned();
			let mut t2: bool = ((x3.wrapping_add((x6 as u64) as usize) as *const u32).read_unaligned() & 16u32) != 0u32;
			if t2 {
				t2 = x7 == (x0.wrapping_add(136usize) as *const u32).read_unaligned();
			}
			let mut t3: bool = t2;
			if t3 {
				t3 = x8 != 0u64;
			}
			x9 = t3;
			x10 = 0u32;
			loop {
				let mut t4: bool = x10 < x7;
				if t4 {
					t4 = x9;
				}
				if !t4 { break; }
				let t5 = ia5c16cbc3ac1a6ed(l, lid0, live, x0, x10);
				x9 = ((x3.wrapping_add((x6.wrapping_add(8u32).wrapping_add(x10) as u64) as usize) as *const u8).read_unaligned() as u32) == t5;
				let t6 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			if !(x9) {
				break 't1;
			}
			x11 = ibbf8b7bab701af3c(l, lid0, live, x0, 0u32);
			if (((x0.wrapping_add(136usize) as *const u32).read_unaligned()) > (1u32)) {
				x12 = 2611923443488327891u64;
				x13 = 0u32;
				loop {
					if !(x13 < (x0.wrapping_add(136usize) as *const u32).read_unaligned()) { break; }
					let t7 = ibbf8b7bab701af3c(l, lid0, live, x0, x13);
					x12 = iaf83e601bf64e9f9(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x12, t7 as u64);
					let t8 = x13;
					x13 = x13.wrapping_add(1u32);
				}
				let t9 = iaf83e601bf64e9f9(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x12, 24301u64);
				x11 = t9 as i64;
			}
			let t10 = i18bd3816eefd2f18(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x11 as u64);
			let t11 = i345e5da101564836(l, lid0, live, x2, x8 as u32, t10);
			if ((t11) == (0u32)) {
				res = 0i32 != 0;
				return res;
			}
		}
		let t12 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = 1i32 != 0;
	return res;
}

/// `phase_encruns`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97d1a4425924dc62(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut x5: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12] = [Z1; 9];
	let [mut x11, mut x13] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(88u64 as usize) as *const u8, t1, 192);
	let t3 = splat(1u32);
	let t4: R<1> = R([vcgtq_u32(t2[0], t3[0])]);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(88u64 as usize) as *const u8, t8, 192);
		t5 = R([vbslq_u32(t6[0], t9[0], t5[0])]);
	}
	{
		t5 = R([vbslq_u32(t7[0], t3[0], t5[0])]);
	}
	x2 = t5;
	let t10 = iota(x1);
	let mut t11x = [0u32; 8];
	let mut t11y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t11x.as_mut_ptr().add(8 * r), t10[r]); vst1q_u32(t11y.as_mut_ptr().add(8 * r), x2[r]); }
	for j in 0..8 { t11x[j] = (t11x[j] as u32).checked_div(t11y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t11x.as_ptr().add(0))]);
	let mut t12x = [0u32; 8];
	let mut t12y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t12x.as_mut_ptr().add(8 * r), t10[r]); vst1q_u32(t12y.as_mut_ptr().add(8 * r), x2[r]); }
	for j in 0..8 { t12x[j] = (t12x[j] as u32).checked_rem(t12y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t12x.as_ptr().add(0))]);
	let t13 = ix_on(live, t0);
	let t14 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(68u64 as usize) as *const u8, t13, 192);
	let t15: R<1> = R([vaddq_u32(t14[0], x3[0])]);
	let t16 = Z1;
	let t17 = if80fce03cd422c47(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, t15, t16, t16);
	let t18 = ix_on(live, t0);
	let t19 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(52u64 as usize) as *const u8, t18, 192);
	let t20 = splat(4u32);
	let t21: R<1> = R([vmulq_u32(t20[0], x3[0])]);
	let t22 = ix_on(live, t0);
	let t23 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(64u64 as usize) as *const u8, t22, 192);
	let t24: R<1> = R([vaddq_u32(t23[0], t3[0])]);
	let t25: R<1> = R([vmulq_u32(t21[0], t24[0])]);
	x6 = R([vaddq_u32(t19[0], t25[0])]);
	let t26 = ix_on(live, t0);
	let t27 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(56u64 as usize) as *const u8, t26, 192);
	let t28 = splat(8u32);
	let t29: R<1> = R([vmulq_u32(t28[0], x3[0])]);
	let t30 = ix_on(live, t0);
	let t31 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(64u64 as usize) as *const u8, t30, 192);
	let t32: R<1> = R([vmulq_u32(t29[0], t31[0])]);
	x7 = R([vaddq_u32(t27[0], t32[0])]);
	let t33: R<1> = R([vceqq_u32(x4[0], t16[0])]);
	let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
	if any(&t34) {
		let t35 = ix_on(t34, t0);
		let t36 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(64u64 as usize) as *const u8, t35, 192);
		let t37 = ix_on(t34, t0);
		let t38 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t37, 192);
		let t39 = ix_on(t34, t0);
		let t40 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t39, 192);
		let t41 = ix_on(t34, t0);
		let t42 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(68u64 as usize) as *const u8, t41, 192);
		let t43: R<1> = R([vaddq_u32(t42[0], x3[0])]);
		let t44: R<1>;
		let t45 = bits(&t34);
		if t45.count_ones() <= 2 {
			let t46 = core::mem::transmute::<R<1>, [u32; 8]>(t43);
			let mut t47 = [0u32; 8];
			let mut t48 = t45;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49: *const u8 = (x0b.wrapping_add(80u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(192));
				let t50 = ie943971df8d11813(l, lid0, splat(u32::MAX), t49, t46[j], 0u32, 0u32);
				t47[j] = t50;
			}
			t44 = core::mem::transmute::<[u32; 8], R<1>>(t47);
		} else {
			t44 = ibfccb36ed2b0fad9(l, lid0, t34, x0b.wrapping_add(80u64 as usize), x0i, t43, t16, t16);
		}
		let t51 = splat(56u32);
		let t52: R<1> = R([vaddq_u32(t44[0], t51[0])]);
		let t53: R<1> = R([t52[0]]);
		let t54 = t40 + cat_w(t53, Z1);
		let t55 = lda_u32(t54, t34);
		let t56: R<1> = R([vmulq_u32(t20[0], t55[0])]);
		let t57: R<1> = R([vaddq_u32(x6[0], t56[0])]);
		let t58: R<1> = R([t57[0]]);
		let t59 = t38 + cat_w(t58, Z1);
		sta_u32(t59, t34, t36);
	}
	let t60 = splat(128u32);
	x8 = R([vmulq_u32(x4[0], t60[0])]);
	let t61 = ix_on(live, t0);
	let t62 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(64u64 as usize) as *const u8, t61, 192);
	let t63: R<1> = R([vaddq_u32(x8[0], t60[0])]);
	x9 = i64966da535ac2d9c(l, lid0, live, t62, t63);
	let t64: R<1> = R([vcgeq_u32(x8[0], x9[0])]);
	let t65: R<1> = R([vandq_u32(live[0], t64[0])]);
	{
		live = R([vbicq_u32(live[0], t65[0])]);
	}
	if any(&live) {
		let t66 = ix_on(live, t0);
		let t67 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t66, 192);
		let t68 = ix_on(live, t0);
		let t69 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(68u64 as usize) as *const u8, t68, 192);
		let t70: R<1> = R([vaddq_u32(t69[0], x3[0])]);
		let t71 = i10f917c933bdc701(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, t70, x4, t16);
		let t72 = splat(60u32);
		let t73: R<1> = R([vaddq_u32(t71[0], t72[0])]);
		let t74: R<1> = R([t73[0]]);
		let t75 = t67 + cat_w(t74, Z1);
		x10 = lda_u32(t75, live);
		let t76: R<1> = R([vcgtq_u32(x8[0], t16[0])]);
		let mut t77 = Z2;
		let t78: R<1> = R([vandq_u32(live[0], t76[0])]);
		let t79: R<1> = R([vbicq_u32(live[0], t76[0])]);
		if any(&t78) {
			let t80: R<1> = R([vsubq_u32(x8[0], t3[0])]);
			let t81 = i9e3314e1ee4283be(l, lid0, t78, x0b, x0i, t17.as_ptr() as *const u8, 0u32, t80);
			t77 = R(core::array::from_fn(|r| vbslq_u32(t78[0], t81[r], t77[r])));
		}
		{
			let t82 = splat64(0i64 as u64);
			t77 = R(core::array::from_fn(|r| vbslq_u32(t79[0], t82[r], t77[r])));
		}
		x11 = t77;
		x12 = x8;
		let mut t83 = live;
		loop {
			let t84: R<1> = R([vcltq_u32(x12[0], x9[0])]);
			t83 = R([vandq_u32(t83[0], t84[0])]);
			if !any(&t83) { break; }
			x13 = i9e3314e1ee4283be(l, lid0, t83, x0b, x0i, t17.as_ptr() as *const u8, 0u32, x12);
			let t85: R<1> = R([vceqq_u32(x12[0], t16[0])]);
			let t86 = ne64(x13, x11);
			let t87: R<1> = R([vorrq_u32(t85[0], t86[0])]);
			let t88: R<1> = R([vandq_u32(t83[0], t87[0])]);
			if any(&t88) {
				let t89 = ix_on(t88, t0);
				let t90 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t89, 192);
				let t91: R<1> = R([vmulq_u32(t20[0], x10[0])]);
				let t92: R<1> = R([vaddq_u32(x6[0], t91[0])]);
				let t93: R<1> = R([t92[0]]);
				let t94 = t90 + cat_w(t93, Z1);
				sta_u32(t94, t88, x12);
				let t95 = ix_on(t88, t0);
				let t96 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t95, 192);
				let t97: R<1> = R([vmulq_u32(t28[0], x10[0])]);
				let t98: R<1> = R([vaddq_u32(x7[0], t97[0])]);
				let t99: R<1> = R([t98[0]]);
				let t100 = t96 + cat_w(t99, Z1);
				sta_u64(t100, t88, x13);
				let t101 = x10;
				x10 = R([vsubq_u32(x10[0], t88[0])]);
			}
			x11 = x13;
			let t102: R<1> = R([vandq_u32(t83[0], live[0])]);
			let t103: R<1> = R([vaddq_u32(x12[0], t3[0])]);
			let t104 = x12;
			x12 = t103;
		}
	}
}

/// `state_owner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97dca44da4d3ad58(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4_44, mut x4_48, mut x4_52] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = i8606449c724b172b(l, lid0, t0, x0, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_44 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44) as *const u8, t5, 80);
		let t6 = ix_on(t0, t4);
		x4_48 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48) as *const u8, t6, 80);
		let t7 = ix_on(t0, t4);
		x4_52 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52) as *const u8, t7, 80);
		let t8: R<1> = R([vcgeq_u32(x2[0], x4_44[0])]);
		let t9: R<1> = R([vandq_u32(t0[0], t8[0])]);
		{
			let t10: R<1> = R([vcltq_u32(x2[0], x4_48[0])]);
			let mut t11 = Z1;
			let t12: R<1> = R([vandq_u32(t9[0], t10[0])]);
			let t13: R<1> = R([vbicq_u32(t9[0], t10[0])]);
			{
				t11 = R([vbslq_u32(t12[0], x3[0], t11[0])]);
			}
			{
				t11 = R([vbslq_u32(t13[0], t1[0], t11[0])]);
			}
			res = R([vbslq_u32(t9[0], t11[0], res[0])]);
			live = R([vbicq_u32(live[0], t9[0])]);
		}
		let t14: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t14) {
			x3 = x4_52;
		}
		let t15: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t16 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t16[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `runs_net_at`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97e47de068cd17ae(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	let t0 = ibe37619447d73233(l, lid0, live, x0);
	let t1 = ic6a60a85d1b7b2a5(l, lid0, live, t0.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize));
	res = t1 as i32;
	return res;
}

/// `merge_sketch_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97e7b9d6d8f3cedb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: *const u8 = core::ptr::null();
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
		let t1 = Z1;
		let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<1>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
				t4 = t5;
			}
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t3[0], t4[0])]);
			let t12: R<1> = R([vbicq_u32(t3[0], t4[0])]);
			{
				let t13 = splat(1u32);
				t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
			}
			{
				t10 = R([vbslq_u32(t12[0], t1[0], t10[0])]);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = i25387e31e9d877d6(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i05ffb0870fa40269(l, lid0, t15.as_ptr(), x17, t18, x13, x9, x10, arg8, arg8_x7, arg5);
}

/// `probe_of_words`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9810d73518edc94f(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: R<1>, x2: *const u8, x3: R<1>, x4: R<1>) -> [[u8; 200]; 8] {
	let mut x5 = [[0u8; 200]; 8];
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 200]; 8] = [[0u8; 200]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = i834f346c3d6670a6(l, lid0, live, t0, x1);
	let t2 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t2[j] != 0 { core::ptr::copy(((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	let t3 = iota(0u32);
	let t4 = words1(t3);
	stj_u32(live, x4, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t4[j] as usize * 200));
	let t5 = splat64(x2 as usize as u64);
	let t6 = words1(t3);
	stj_u64(live, t5, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t6[j] as usize * 200));
	let t7 = words1(t3);
	stj_u32(live, x3, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(132u64 as usize) as *mut u8).add(t7[j] as usize * 200));
	x6 = 0u32;
	let mut t8 = live;
	loop {
		let t9 = splat(x6);
		let t10: R<1> = R([vcltq_u32(t9[0], x4[0])]);
		t8 = R([vandq_u32(t8[0], t10[0])]);
		if !any(&t8) { break; }
		let t11 = ix_on(t8, t3);
		let t12 = ld_u64((x5.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *const u8, t11, 200);
		let t13 = t12 | splat64((x6 as u64).wrapping_shl((4u32.wrapping_mul(x6) as u64) as u32));
		let t14 = words1(t3);
		stj_u64(t8, t13, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t14[j] as usize * 200));
		let t15: R<1> = R([vandq_u32(t8[0], live[0])]);
		let t16 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	for j in 0..8 { { res[j] = (((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `bloom_x`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9868e50c257ca2a9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = 0u32;
	't0: loop {
		if !(x2 < (x0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let t1 = i369924d78e255c9f(l, lid0, live, x0, x2);
		let mut t2: bool = t1 == 16u32;
		if t2 {
			let t3 = x1;
			x1 = x1.wrapping_sub(1u32);
			t2 = t3 == 0u32;
		}
		if t2 {
			res = x2;
			return res;
		}
		let t4 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = 4294967295u32;
	return res;
}

/// `wv_put`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98747490a51aa722(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: *const u8, x3: u32, x4: i32, x5: u32, x6: u32) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x7 = i50f14941f585e4f8(l, lid0, live, x0);
	x8 = ida1ddee9d697f8f3(l, lid0, live, x2, x3, 0u32);
	x9 = 0u32;
	loop {
		if !(x9 < x7) { break; }
		let t0: u32;
		if ((x9) == (3u32)) {
			t0 = 0u32;
		} else {
			let t1 = ida1ddee9d697f8f3(l, lid0, live, x0, x1, x9);
			t0 = (x0.wrapping_add((t1 as u64) as usize) as *const u32).read_unaligned();
		}
		(x2.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(x9)) as u64) as usize) as *mut u32).write_unaligned(t0);
		let t2 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t3 = ida1ddee9d697f8f3(l, lid0, live, x0, x1, 2u32);
	(x2.wrapping_add((x8.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(((x0.wrapping_add((t3 as u64) as usize) as *const u32).read_unaligned() as i32).wrapping_mul(x4) as u32);
	if ((x5) != (4294967295u32)) {
		(x2.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(4u32.wrapping_add(x5))) as u64) as usize) as *mut u32).write_unaligned(x6);
	}
}

/// `wv_map_set`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98815903d58a093c(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<2>, x4: R<1>, x5b: *const u8, x5i: u32, x6: R<1>, x7: R<1>, x8: R<1>) {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x10, mut x13, mut x14] = [Z1; 3];
	let mut x12 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x9 = (a0.wrapping_add(360usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = ia346d8ac53f5ba74(l, lid0, live, x4, x5b, x5i, x6);
	let t1 = splat(x9);
	x10 = R([vandq_u32(t0[0], t1[0])]);
	x11 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x11 <= x9 { u32::MAX } else { 0 });
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let mut t4 = Z1;
		let t5 = x3 + splat64(328u64);
		let t6 = splat(4u32);
		let t7: R<1> = R([vmulq_u32(t6[0], x10[0])]);
		let t8: R<1> = R([t7[0]]);
		x12 = t5 + cat_w(t8, Z1);
		let t9 = addrs_w(x12, t2);
		let t10: R<1> = R([vandq_u32(t2[0], x7[0])]);
		if any(&t10) {
			let t11: R<1>;
			let t12 = bits(&t10);
			if t12.count_ones() <= 2 {
				let t13 = core::mem::transmute::<R<2>, [u32; 16]>(x12);
				let mut t14 = [0u32; 8];
				let mut t15 = t12;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
					t14[j] = t16;
				}
				t11 = core::mem::transmute::<[u32; 8], R<1>>(t14);
			} else {
				t11 = i37864869d0862691(l, lid0, t10, x12);
			}
			x13 = t11;
			let t17: R<1> = R([vshlq_u32(x13[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
			let t18 = splat(7u32);
			let t19: R<1> = R([vandq_u32(t17[0], t18[0])]);
			let t20: R<1> = R([vceqq_u32(t19[0], x4[0])]);
			let t21: R<1> = R([vandq_u32(t10[0], t20[0])]);
			let mut t22: R<1> = t20;
			if any(&t21) {
				let t23 = splat64(arg0 as usize as u64);
				let t24 = splat64(x1 as usize as u64);
				let t25 = i03b015acdefde165(l, lid0, t21, t23, t24, x2, x4, x13, x5b, x5i, x6);
				t22 = R([vbslq_u32(t21[0], t25[0], t22[0])]);
			}
			let t26: R<1> = R([vandq_u32(t10[0], t22[0])]);
			if any(&t26) {
				let t27 = bits(&t26);
				if t27.count_ones() <= 2 {
					let t28 = core::mem::transmute::<R<2>, [u32; 16]>(x12);
					let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
					let mut t30 = t27;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						i71baa845be572bd0(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j]);
					}
				} else {
					icd6747b5aa9dac9c(l, lid0, t26, x12, x8);
				}
				live = R([vbicq_u32(live[0], t26[0])]);
			}
		}
		let t31: R<1> = R([vbicq_u32(t2[0], x7[0])]);
		if any(&t31) {
			let t32 = Z1;
			x14 = ifa235788f3a6c942(l, lid0, t31, x12, t32, x8);
			let t33 = splat(4294967295u32);
			let t34: R<1> = R([vceqq_u32(x14[0], t33[0])]);
			let t35: R<1> = R([vandq_u32(t31[0], t34[0])]);
			if any(&t35) {
				t4 = R([vorrq_u32(t4[0], t35[0])]);
			}
			let t36: R<1> = R([vbicq_u32(vandq_u32(t31[0], live[0]), t4[0])]);
			if any(&t36) {
				let t37: R<1> = R([vceqq_u32(x14[0], t32[0])]);
				let t38: R<1> = R([vandq_u32(t36[0], t37[0])]);
				{
					live = R([vbicq_u32(live[0], t38[0])]);
				}
			}
		}
		let t39: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t4[0])]);
		if any(&t39) {
			let t40 = splat(1u32);
			let t41: R<1> = R([vaddq_u32(x10[0], t40[0])]);
			let t42 = splat(x9);
			let t43: R<1> = R([vandq_u32(t41[0], t42[0])]);
			x10 = R([vbslq_u32(t39[0], t43[0], x10[0])]);
		}
		let t44: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t45 = x11;
		x11 = x11.wrapping_add(1u32);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
}

/// `stat_items`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98854e79d964f87d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(12usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(24usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(24usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a4: u32 = (x0.wrapping_add(12usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a5: u32 = (x0.wrapping_add(24usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_mul(a1).wrapping_add(a2.wrapping_mul(a3)).wrapping_add(a4.wrapping_mul(a5));
	return res;
}

/// `text_ok`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98c01bc4a4fca4f2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> R<1> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x1 = splat(a0);
	let mut t0 = live;
	loop {
		let t1 = i40fa696889852631(l, lid0, t0, x0, &mut x1, &mut x2);
		x3 = t1;
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		t0 = R([vandq_u32(t0[0], t3[0])]);
		if !any(&t0) { break; }
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vceqq_u32(x3[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
		{
			let t7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t6[0], t7[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t8 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t8[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `delta_refer`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98c0c782d35841cc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg2_x1: *const u8, x2: u32) {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add(64usize) as *mut u32).write_unaligned(809911634u32);
	x3 = 0u32;
	x4 = 0u32;
	't0: loop {
		if !(x4 < x2) { break; }
		't1: {
			let mut t2: bool = (arg2_x1.wrapping_add((2u32.wrapping_mul(x4) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 4294967295u32;
			if !t2 {
				t2 = x3 >= 30u32;
			}
			if t2 {
				break 't1;
			}
			(x0.wrapping_add((72u32.wrapping_add(8u32.wrapping_mul(x3)) as u64) as usize) as *mut u32).write_unaligned((arg2_x1.wrapping_add((2u32.wrapping_mul(x4) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(x0.wrapping_add((76u32.wrapping_add(8u32.wrapping_mul(x3)) as u64) as usize) as *mut u32).write_unaligned((arg2_x1.wrapping_add((2u32.wrapping_mul(x4).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t3 = x3;
			x3 = x3.wrapping_add(1u32);
		}
		let t4 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	(x0.wrapping_add(68usize) as *mut u32).write_unaligned(x3);
}

/// `wave_semi_write_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98e0ee49648bc491(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x13, mut x15, mut x17, mut x19, mut x20, mut x21, mut x22, mut x23] = [Z1; 8];
	let mut x18 = Z2;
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
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
		} else {
			let t10 = i43961c6d73e6846f(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = R([vbslq_u32(t3[0], t5[0], t4[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = splat64(x12 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		x13 = ld_u32(x12 as *const u8, t14, 1);
		x14 = (arg2 as *const u32).read_unaligned();
		let t15: R<1> = R([vshlq_u32(x13[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t16: R<1> = R([vcneq_u32(t15[0], t12[0])]);
		let t17: R<1> = R([vandq_u32(live[0], t16[0])]);
		{
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		if any(&live) {
			let t18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = i566f639857e32893(l, lid0, live, x11, t18, x12, x10, x14, 3u32);
			let t19 = splat(4294967295u32);
			let t20: R<1> = R([vceqq_u32(x15[0], t19[0])]);
			let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
			{
				live = R([vbicq_u32(live[0], t21[0])]);
			}
			if any(&live) {
				let t22 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(18u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = ie9b6294900e29a40(l, lid0, live, arg1, t22, t23, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned(), t24);
				x17 = id8f91d3b44be06f4(l, lid0, live, x11, x12, x10, x14);
				let mut t26 = Z2;
				let t27: R<1> = R([vandq_u32(live[0], x17[0])]);
				let t28: R<1> = R([vbicq_u32(live[0], x17[0])]);
				if any(&t27) {
					let t29: R<2>;
					let t30 = bits(&t27);
					if t30.count_ones() <= 2 {
						let mut t31 = [0u32; 16];
						let mut t32 = t30;
						while t32 != 0 {
							let j = t32.trailing_zeros() as usize;
							t32 &= t32 - 1;
							let t33 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t34: u64 = t33 as usize as u64;
							t31[j] = t34 as u32;
							t31[8 + j] = (t34 >> 32) as u32;
						}
						t29 = core::mem::transmute::<[u32; 16], R<2>>(t31);
					} else {
						let t35 = i23fa898e87babca6(l, lid0, t27, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t29 = splat64(t35 as usize as u64);
					}
					t26 = R(core::array::from_fn(|r| vbslq_u32(t27[0], t29[r], t26[r])));
				}
				if any(&t28) {
					let t36: R<2>;
					let t37 = bits(&t28);
					if t37.count_ones() <= 2 {
						let mut t38 = [0u32; 16];
						let mut t39 = t37;
						while t39 != 0 {
							let j = t39.trailing_zeros() as usize;
							t39 &= t39 - 1;
							let t40 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t41: u64 = t40 as usize as u64;
							t38[j] = t41 as u32;
							t38[8 + j] = (t41 >> 32) as u32;
						}
						t36 = core::mem::transmute::<[u32; 16], R<2>>(t38);
					} else {
						let t42 = i23fa898e87babca6(l, lid0, t28, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t36 = splat64(t42 as usize as u64);
					}
					t26 = R(core::array::from_fn(|r| vbslq_u32(t28[0], t36[r], t26[r])));
				}
				x18 = t26;
				let t43 = addrs_w(x18, live);
				let t44 = splat(268435455u32);
				x19 = R([vandq_u32(x13[0], t44[0])]);
				let t45 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t46 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t47 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t48 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x20 = id5cea555beee9295(l, lid0, live, arg0, x11, t45, t46, t47, t48, t25.as_ptr(), x12, x10, x15, 3u32);
				let t49 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t50 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t51 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t52 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x21 = i098c53b51238a528(l, lid0, live, arg0, x11, t49, t50, t51, t52, t25.as_ptr(), x12, x10, x15, 3u32, x18, x19);
				x22 = R([vaddq_u32(x19[0], x21[0])]);
				let mut t53 = live;
				loop {
					let t54: R<1> = R([vaddq_u32(x19[0], x20[0])]);
					let t55: R<1> = R([vcltq_u32(x22[0], t54[0])]);
					t53 = R([vandq_u32(t53[0], t55[0])]);
					if !any(&t53) { break; }
					let t56 = bits(&t53);
					if t56.count_ones() <= 2 {
						let t57 = core::mem::transmute::<R<2>, [u32; 16]>(x18);
						let t58 = core::mem::transmute::<R<1>, [u32; 8]>(x22);
						let mut t59 = t56;
						while t59 != 0 {
							let j = t59.trailing_zeros() as usize;
							t59 &= t59 - 1;
							ia4d682d569154817(l, lid0, splat(u32::MAX), ((t57[8 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8, t58[j]);
						}
					} else {
						i5ac83b123c673d8f(l, lid0, t53, x18, x22);
					}
					let t60: R<1> = R([vandq_u32(t53[0], live[0])]);
					let t61 = splat(1u32);
					let t62: R<1> = R([vaddq_u32(x22[0], t61[0])]);
					let t63 = x22;
					x22 = t62;
				}
				let mut t64: bool = 3u32 == 1u32;
				if !t64 {
					t64 = 3u32 == 2u32;
				}
				let t65: R<1> = R([vmvnq_u32(x17[0])]);
				let t66: R<1> = R([vandq_u32(vdupq_n_u32(if t64 { u32::MAX } else { 0 }), t65[0])]);
				let t67 = Z1;
				let t68: R<1> = R([vcneq_u32(x21[0], t67[0])]);
				let t69: R<1> = R([vandq_u32(t66[0], t68[0])]);
				let t70: R<1> = R([vandq_u32(live[0], t69[0])]);
				{
					let t71: R<2>;
					let t72 = bits(&t70);
					if t72.count_ones() <= 2 {
						let mut t73 = [0u32; 16];
						let mut t74 = t72;
						while t74 != 0 {
							let j = t74.trailing_zeros() as usize;
							t74 &= t74 - 1;
							let t75 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t76: u64 = t75 as usize as u64;
							t73[j] = t76 as u32;
							t73[8 + j] = (t76 >> 32) as u32;
						}
						t71 = core::mem::transmute::<[u32; 16], R<2>>(t73);
					} else {
						let t77 = i23fa898e87babca6(l, lid0, t70, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t71 = splat64(t77 as usize as u64);
					}
					i18dd5391171cd949(l, lid0, t70, t71, 328u32, x21);
				}
				let mut t78: bool = 3u32 == 1u32;
				if !t78 {
					t78 = 3u32 == 2u32;
				}
				let t79: R<1> = R([vmvnq_u32(x17[0])]);
				let t80: R<1> = R([vandq_u32(vdupq_n_u32(if t78 { u32::MAX } else { 0 }), t79[0])]);
				let t81: R<1> = R([vcneq_u32(x21[0], t67[0])]);
				let t82: R<1> = R([vandq_u32(t80[0], t81[0])]);
				let t83: R<1> = R([vandq_u32(live[0], t82[0])]);
				let mut t84: R<1> = t82;
				if any(&t83) {
					let t85: R<1>;
					let t86 = bits(&t83);
					if t86.count_ones() <= 2 {
						let t87 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
						let mut t88 = [0u32; 8];
						let mut t89 = t86;
						while t89 != 0 {
							let j = t89.trailing_zeros() as usize;
							t89 &= t89 - 1;
							let t90 = ice186aa41091bec4(l, lid0, splat(u32::MAX), x11, t87[j]);
							t88[j] = if t90 { u32::MAX } else { 0 };
						}
						t85 = core::mem::transmute::<[u32; 8], R<1>>(t88);
					} else {
						t85 = i7748aecea744287c(l, lid0, t83, x11, x15);
					}
					t84 = R([vbslq_u32(t83[0], t85[0], t84[0])]);
				}
				let t91: R<1> = R([vandq_u32(live[0], t84[0])]);
				{
					let t92: R<2>;
					let t93 = bits(&t91);
					if t93.count_ones() <= 2 {
						let mut t94 = [0u32; 16];
						let mut t95 = t93;
						while t95 != 0 {
							let j = t95.trailing_zeros() as usize;
							t95 &= t95 - 1;
							let t96 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t97: u64 = t96 as usize as u64;
							t94[j] = t97 as u32;
							t94[8 + j] = (t97 >> 32) as u32;
						}
						t92 = core::mem::transmute::<[u32; 16], R<2>>(t94);
					} else {
						let t98 = i23fa898e87babca6(l, lid0, t91, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t92 = splat64(t98 as usize as u64);
					}
					i18dd5391171cd949(l, lid0, t91, t92, 376u32, x21);
				}
				let t99: R<1> = R([vmvnq_u32(x17[0])]);
				let t100: R<1> = R([vandq_u32(vdupq_n_u32(if 3u32 == 2u32 { u32::MAX } else { 0 }), t99[0])]);
				let mut t101 = Z1;
				let t102: R<1> = R([vandq_u32(live[0], t100[0])]);
				let t103: R<1> = R([vbicq_u32(live[0], t100[0])]);
				if any(&t102) {
					let t104: R<2>;
					let t105 = bits(&t102);
					if t105.count_ones() <= 2 {
						let mut t106 = [0u32; 16];
						let mut t107 = t105;
						while t107 != 0 {
							let j = t107.trailing_zeros() as usize;
							t107 &= t107 - 1;
							let t108 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t109: u64 = t108 as usize as u64;
							t106[j] = t109 as u32;
							t106[8 + j] = (t109 >> 32) as u32;
						}
						t104 = core::mem::transmute::<[u32; 16], R<2>>(t106);
					} else {
						let t110 = i23fa898e87babca6(l, lid0, t102, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t104 = splat64(t110 as usize as u64);
					}
					let t111 = i5483f96ee15faef7(l, lid0, t102, arg0, x11, t104, t25.as_ptr(), x12, x10, x15);
					t101 = R([vbslq_u32(t102[0], t111[0], t101[0])]);
				}
				{
					t101 = R([vbslq_u32(t103[0], t67[0], t101[0])]);
				}
				x23 = t101;
				let t112: R<1> = R([vcneq_u32(x23[0], t67[0])]);
				let t113: R<1> = R([vandq_u32(live[0], t112[0])]);
				{
					let t114: R<2>;
					let t115 = bits(&t113);
					if t115.count_ones() <= 2 {
						let mut t116 = [0u32; 16];
						let mut t117 = t115;
						while t117 != 0 {
							let j = t117.trailing_zeros() as usize;
							t117 &= t117 - 1;
							let t118 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t119: u64 = t118 as usize as u64;
							t116[j] = t119 as u32;
							t116[8 + j] = (t119 >> 32) as u32;
						}
						t114 = core::mem::transmute::<[u32; 16], R<2>>(t116);
					} else {
						let t120 = i23fa898e87babca6(l, lid0, t113, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t114 = splat64(t120 as usize as u64);
					}
					i18dd5391171cd949(l, lid0, t113, t114, 336u32, x23);
				}
			}
		}
	}
}

/// `wv_held_before`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9902ab545e5b0644(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: R<1>, x5: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat64(x1 as usize as u64);
	let t1 = i5fc9e3d704c246fd(l, lid0, live, t0, x5, 2u32);
	res = if2a954e413431cea(l, lid0, live, arg0, x2, x3, x4, t1);
	return res;
}

/// `src_cmp`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9939c5f67260e3e8(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [Z1; 2];
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = i54ce8d1602b191d5(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x3);
		let t2: R<1> = R([vcltq_u32(t1[0], x4[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t4, 48);
		let t6 = t5 + splat64(48u32.wrapping_add(x3) as u64);
		x5 = lda_u8(t6, t0);
		x6 = ie9973d9df5f86198(l, lid0, t0, x0b, x0i, x1, x5);
		x7 = ie9973d9df5f86198(l, lid0, t0, x0b, x0i, x2, x5);
		let t7 = ne64(x6, x7);
		let t8: R<1> = R([vandq_u32(t0[0], t7[0])]);
		{
			let t9 = lt64s(x6, x7);
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t8[0], t9[0])]);
			let t12: R<1> = R([vbicq_u32(t8[0], t9[0])]);
			{
				let t13 = splat((-1i32) as u32);
				t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
			}
			{
				let t14 = splat(1i32 as u32);
				t10 = R([vbslq_u32(t12[0], t14[0], t10[0])]);
			}
			res = R([vbslq_u32(t8[0], t10[0], res[0])]);
			live = R([vbicq_u32(live[0], t8[0])]);
		}
		let t15: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t16 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t17 = splat(0i32 as u32);
		res = R([vbslq_u32(live[0], t17[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ch_fn_entries`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i996114869ec8495f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i0497aa5f31fe3e14(l, lid0, live, x0, x1, 1u32);
	x2 = t0.wrapping_shr(8u32 as u32) & 255u32;
	x3 = 1u32;
	loop {
		if !(x3 < 3u32) { break; }
		x4 = i0497aa5f31fe3e14(l, lid0, live, x0, x1, 1u32.wrapping_add(x3));
		let mut t1: bool = x4 != 0u32;
		if t1 {
			t1 = (x4.wrapping_shr(16u32 as u32) & 15u32) > x2;
		}
		if t1 {
			x2 = x4.wrapping_shr(16u32 as u32) & 15u32;
		}
		let t2 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = x2.wrapping_add(1u32);
	return res;
}

/// `key_cols`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i996b45b1f757e0a0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut x3: u32 = 0;
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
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
				let t3 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let mut x0_j: *const u8 = ((t3[8 + j] as u64) << 32 | t3[j] as u64) as usize as *const u8;
				let t4 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut x1_j: u32 = t4[j];
				let t5 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
				let mut x2_j: u64 = (t5[8 + j] as u64) << 32 | t5[j] as u64;
				let mut x3_j: u32 = x3;
				loop {
					if !(x3_j < x1_j) { break; }
					x2_j = x2_j | ((x0_j.wrapping_add((48u32.wrapping_add(x3_j) as u64) as usize) as *const u8).read_unaligned() as u64).wrapping_shl((4u32.wrapping_mul(x3_j) as u64) as u32);
					let t6 = x3_j;
					x3_j = x3_j.wrapping_add(1u32);
				}
				let mut t7 = words2(x2);
				t7[j] = x2_j as u32;
				t7[8 + j] = (x2_j as u64 >> 32) as u32;
				x2 = regs2(t7);
			}
			break;
		}
		let t8 = splat(x3);
		let t9: R<1> = R([vcltq_u32(t8[0], x1[0])]);
		t0 = R([vandq_u32(t0[0], t9[0])]);
		if !any(&t0) { break; }
		let t10 = x0 + splat64(48u32.wrapping_add(x3) as u64);
		let t11 = lda_u8(t10, t0);
		let t12: R<1> = R([t11[0]]);
		let t13 = shl64(cat_w(t12, Z1), (4u32.wrapping_mul(x3) as u64) as u32);
		let t14 = x2 | t13;
		x2 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t14[r], x2[r])));
		let t15: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t16 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = x2;
	return res;
}

/// `cache_commit_commit_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i997960307e454111(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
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
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
		} else {
			let t10 = i43961c6d73e6846f(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = R([vbslq_u32(t3[0], t5[0], t4[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		(x11.wrapping_add(328usize) as *mut u64).write_unaligned((arg2 as *const u64).read_unaligned());
		(x11.wrapping_add(336usize) as *mut u64).write_unaligned(0u64);
	}
}

/// `atoms_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i998d2a54bb932f7d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ib4824771414547f4(l, lid0, live, x0, 0u32);
	let t0 = ib4824771414547f4(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = ib4824771414547f4(l, lid0, live, x0, 48u32);
	x6 = if4f8b1f886891105(l, lid0, live, x0, 80u32, 8u32);
	let t1 = shr64(x2, 32u64 as u32);
	x7 = R([t1[0]]);
	let t2: R<1> = R([x2[0]]);
	let t3 = splat(x5);
	x8 = R([vandq_u32(t2[0], t3[0])]);
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = R([vandq_u32(t4[0], t5[0])]);
		if !any(&t4) { break; }
		let t6 = splat(8u32);
		let t7: R<1> = R([vmulq_u32(t6[0], x8[0])]);
		let t8 = splat(x6);
		let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
		let t10 = ix_on(t4, t9);
		x9 = ld_u32(a0 as *const u8, t10, 1);
		let t11 = Z1;
		let t12: R<1> = R([vceqq_u32(x9[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(t4[0], t12[0])]);
		{
			let t14 = splat(4294967295u32);
			res = R([vbslq_u32(t13[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		let t15: R<1> = R([vandq_u32(t4[0], live[0])]);
		if any(&t15) {
			let t16 = splat(1u32);
			x10 = R([vsubq_u32(x9[0], t16[0])]);
			let t17: R<1> = R([vmulq_u32(t6[0], x8[0])]);
			let t18 = splat(x6);
			let t19: R<1> = R([vaddq_u32(t18[0], t17[0])]);
			let t20 = splat(4u32);
			let t21: R<1> = R([vaddq_u32(t19[0], t20[0])]);
			let t22 = ix_on(t15, t21);
			let t23 = ld_u32(a0 as *const u8, t22, 1);
			let t24: R<1> = R([vceqq_u32(t23[0], x7[0])]);
			let t25 = splat(x3);
			let t26: R<1> = R([vcgeq_u32(x10[0], t25[0])]);
			let t27: R<1> = R([vandq_u32(t24[0], t26[0])]);
			let t28 = splat(x4);
			let t29: R<1> = R([vcltq_u32(x10[0], t28[0])]);
			let t30: R<1> = R([vandq_u32(t27[0], t29[0])]);
			let t31: R<1> = R([vandq_u32(t15[0], t30[0])]);
			let mut t32: R<1> = t30;
			if any(&t31) {
				let t33 = splat(x3);
				let t34: R<1> = R([vsubq_u32(x10[0], t33[0])]);
				let t35: R<1>;
				let t36 = bits(&t31);
				if t36.count_ones() <= 2 {
					let t37 = core::mem::transmute::<R<1>, [u32; 8]>(t34);
					let mut t38 = [0u32; 8];
					let mut t39 = t36;
					while t39 != 0 {
						let j = t39.trailing_zeros() as usize;
						t39 &= t39 - 1;
						let t40 = ic3cbac88e427dff6(l, lid0, splat(u32::MAX), x0, t37[j], (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(56)));
						t38[j] = vgetq_lane_u32::<0>(t40[0]);
					}
					t35 = core::mem::transmute::<[u32; 8], R<1>>(t38);
				} else {
					t35 = i279add497438af22(l, lid0, t31, x0, t34, x1b, x1i);
				}
				t32 = R([vbslq_u32(t31[0], t35[0], t32[0])]);
			}
			let t41: R<1> = R([vandq_u32(t15[0], t32[0])]);
			{
				res = R([vbslq_u32(t41[0], x10[0], res[0])]);
				live = R([vbicq_u32(live[0], t41[0])]);
			}
		}
		let t42: R<1> = R([vandq_u32(t4[0], live[0])]);
		let t43 = splat(1u32);
		let t44: R<1> = R([vaddq_u32(x8[0], t43[0])]);
		let t45 = splat(x5);
		x8 = R([vandq_u32(t44[0], t45[0])]);
		t4 = R([vandq_u32(t4[0], live[0])]);
	}
	res
}

/// `wv_px_first`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9992ed5c1553530e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: R<1>) -> R<1> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x6 <= x3 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: R<1>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let mut t4 = [0u32; 8];
			let mut t5 = t3;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = i15fcd1a59d87bbe6(l, lid0, splat(u32::MAX), x0, x6);
				t4[j] = t6;
			}
			t2 = core::mem::transmute::<[u32; 8], R<1>>(t4);
		} else {
			let t7 = i15fcd1a59d87bbe6(l, lid0, t0, x0, x6);
			t2 = splat(t7);
		}
		let t8: R<1>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(t2);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ib46858e26e0899ab(l, lid0, splat(u32::MAX), x0, t10[j]);
				t11[j] = t13;
			}
			t8 = core::mem::transmute::<[u32; 8], R<1>>(t11);
		} else {
			let t14 = splat64(x0 as usize as u64);
			t8 = i8b008846a4031683(l, lid0, t0, t14, t2);
		}
		let t15 = splat(24u32);
		let t16: R<1> = R([vaddq_u32(t8[0], t15[0])]);
		let t17 = ix_on(t0, t16);
		x7 = ld_u32(x0 as *const u8, t17, 1);
		x8 = 1u32;
		let mut t18 = t0;
		loop {
			let t19 = splat(x8);
			let t20: R<1> = R([vcltq_u32(t19[0], x7[0])]);
			let mut t21: bool = x6 < x3;
			if !t21 {
				t21 = x8 < x4;
			}
			let t22 = splat(if t21 { u32::MAX } else { 0 });
			let t23: R<1> = R([vandq_u32(t20[0], t22[0])]);
			t18 = R([vandq_u32(t18[0], t23[0])]);
			if !any(&t18) { break; }
			let t24: R<1>;
			let t25 = bits(&t18);
			if t25.count_ones() <= 2 {
				let mut t26 = [0u32; 8];
				let mut t27 = t25;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = ic58fd18bbabcca99(l, lid0, splat(u32::MAX), x0, x1, x2, x6, x8);
					t26[j] = vgetq_lane_u32::<0>(t28[0]);
				}
				t24 = core::mem::transmute::<[u32; 8], R<1>>(t26);
			} else {
				t24 = ic58fd18bbabcca99(l, lid0, t18, x0, x1, x2, x6, x8);
			}
			let t29: R<1> = R([vceqq_u32(t24[0], x5[0])]);
			let t30: R<1> = R([vandq_u32(t18[0], t29[0])]);
			{
				let t31 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t30[0], t31[0], res[0])]);
				live = R([vbicq_u32(live[0], t30[0])]);
			}
			let t32: R<1> = R([vandq_u32(t18[0], live[0])]);
			let t33 = x8;
			x8 = x8.wrapping_add(1u32);
			t18 = R([vandq_u32(t18[0], live[0])]);
		}
		let t34: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t35 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t36 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t36[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `merge_passes_more`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99a9b593118a673c(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i25387e31e9d877d6(l, lid0, splat(u32::MAX), arg0, x1, x2, 0i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t1, x6_44);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0ae9de9c8bf4cb17(l, lid0, x7_0, 12u32, x6_44);
	return res;
}

/// `wv_run_bucket`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99b32a2c13e8392a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x4, mut x6, mut x7, mut x9, mut x10] = [Z1; 5];
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3 = t2 + splat64(360u64);
	x4 = lda_u32(t3, live);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(x4[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t7 = splat(4294967295u32);
		res = R([vbslq_u32(t6[0], t7[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		x5 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t8, 120);
		let t9 = addrs_w(x5, live);
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 120);
		let t12: R<1>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 16]>(t11);
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = id0b07d7c33c54756(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = vgetq_lane_u32::<0>(t18[0]);
			}
			t12 = core::mem::transmute::<[u32; 8], R<1>>(t16);
		} else {
			t12 = i520f3b4e29864296(l, lid0, live, t11, x1);
		}
		x6 = t12;
		let t19 = splat(4294967295u32);
		x7 = t19;
		x8 = 0u32;
		let t20: R<1>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t23 = [0u32; 8];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t22[j]);
				t23[j] = t25;
			}
			t20 = core::mem::transmute::<[u32; 8], R<1>>(t23);
		} else {
			t20 = i6014be497089977a(l, lid0, live, x4);
		}
		let t26: R<1> = R([t20[0]]);
		let t27 = x5 + cat_w(t26, Z1);
		x9 = lda_u32(t27, live);
		let mut t28 = live;
		loop {
			let t29 = splat(x8);
			let t30: R<1> = R([vcltq_u32(t29[0], x9[0])]);
			let t31: R<1> = R([vceqq_u32(x7[0], t19[0])]);
			let t32: R<1> = R([vandq_u32(t30[0], t31[0])]);
			t28 = R([vandq_u32(t28[0], t32[0])]);
			if !any(&t28) { break; }
			let t33: R<1>;
			let t34 = bits(&t28);
			if t34.count_ones() <= 2 {
				let t35 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
				let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut t37 = [0u32; 8];
				let mut t38 = t34;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t35[8 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8, t36[j], x8, 0u32);
					t37[j] = t39;
				}
				t33 = core::mem::transmute::<[u32; 8], R<1>>(t37);
			} else {
				let t40 = splat(x8);
				t33 = i7eaadaf05cc83777(l, lid0, t28, x5, x4, t40, 0u32);
			}
			let t41: R<1> = R([vceqq_u32(t33[0], x2[0])]);
			let t42: R<1> = R([vandq_u32(t28[0], t41[0])]);
			let mut t43: R<1> = t41;
			if any(&t42) {
				let t44: R<1>;
				let t45 = bits(&t42);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
					let t47 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t48 = [0u32; 8];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], x8, 1u32);
						t48[j] = t50;
					}
					t44 = core::mem::transmute::<[u32; 8], R<1>>(t48);
				} else {
					let t51 = splat(x8);
					t44 = i7eaadaf05cc83777(l, lid0, t42, x5, x4, t51, 1u32);
				}
				let t52: R<1> = R([vceqq_u32(t44[0], x6[0])]);
				t43 = R([vbslq_u32(t42[0], t52[0], t43[0])]);
			}
			let t53: R<1> = R([vandq_u32(t28[0], t43[0])]);
			{
				let t54 = splat(x8);
				x7 = R([vbslq_u32(t53[0], t54[0], x7[0])]);
			}
			let t55: R<1> = R([vandq_u32(t28[0], live[0])]);
			let t56 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t57: R<1> = R([vceqq_u32(x7[0], t19[0])]);
		let t58: R<1> = R([vandq_u32(live[0], t57[0])]);
		{
			res = R([vbslq_u32(t58[0], t19[0], res[0])]);
			live = R([vbicq_u32(live[0], t58[0])]);
		}
		if any(&live) {
			let t59: R<1> = R([vshlq_u32(x6[0], vdupq_n_s32((8u32 & 31) as i32))]);
			let t60: R<1> = R([vorrq_u32(x2[0], t59[0])]);
			let t61 = splat(2654435769u32);
			x10 = R([veorq_u32(t61[0], t60[0])]);
			x11 = 0u32;
			let mut t62 = live;
			loop {
				let t63 = ix_on(t62, t0);
				let t64 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t63, 120);
				let t65: R<1>;
				let t66 = bits(&t62);
				if t66.count_ones() <= 2 {
					let t67 = core::mem::transmute::<R<2>, [u32; 16]>(t64);
					let t68 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut t69 = [0u32; 8];
					let mut t70 = t66;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t67[8 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, t68[j]);
						t69[j] = t71;
					}
					t65 = core::mem::transmute::<[u32; 8], R<1>>(t69);
				} else {
					t65 = i6b371e870e33c626(l, lid0, t62, t64, x1);
				}
				let t72 = splat(x11);
				let t73: R<1> = R([vcltq_u32(t72[0], t65[0])]);
				t62 = R([vandq_u32(t62[0], t73[0])]);
				if !any(&t62) { break; }
				let t74: R<1> = R([vshlq_u32(x6[0], vnegq_s32(vdupq_n_s32((x11 & 31) as i32)))]);
				let t75 = splat(1u32);
				let t76: R<1> = R([vandq_u32(t74[0], t75[0])]);
				let t77: R<1> = R([vcneq_u32(t76[0], t4[0])]);
				let t78: R<1> = R([vandq_u32(t62[0], t77[0])]);
				if any(&t78) {
					let t79: R<1>;
					let t80 = bits(&t78);
					if t80.count_ones() <= 2 {
						let t81 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
						let mut t82 = [0u32; 8];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t81[j], x11);
							t82[j] = t84;
						}
						t79 = core::mem::transmute::<[u32; 8], R<1>>(t82);
					} else {
						let t85 = splat(x11);
						t79 = i76407ef7fb0397e1(l, lid0, t78, x1, t85);
					}
					let t86 = i312b9e02c9c7f268(l, lid0, t78, x0b, x0i, t79);
					let t87: R<1>;
					let t88 = bits(&t78);
					if t88.count_ones() <= 2 {
						let t89 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
						let t90 = core::mem::transmute::<R<2>, [u32; 16]>(t86);
						let mut t91 = [0u32; 8];
						let mut t92 = t88;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = i2051413a3e6cf3cc(l, lid0, splat(u32::MAX), t89[j], ((t90[8 + j] as u64) << 32 | t90[j] as u64) as i64);
							t91[j] = t93;
						}
						t87 = core::mem::transmute::<[u32; 8], R<1>>(t91);
					} else {
						t87 = i6a7b18f3f38f0fb7(l, lid0, t78, x10, t86);
					}
					x10 = R([vbslq_u32(t78[0], t87[0], x10[0])]);
				}
				let t94: R<1> = R([vandq_u32(t62[0], live[0])]);
				let t95 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t96: R<1> = R([vshlq_u32(x10[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
			x10 = R([veorq_u32(x10[0], t96[0])]);
			let t97: R<1>;
			let t98 = bits(&live);
			if t98.count_ones() <= 2 {
				let t99 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
				let t100 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let t101 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t102 = [0u32; 8];
				let mut t103 = t98;
				while t103 != 0 {
					let j = t103.trailing_zeros() as usize;
					t103 &= t103 - 1;
					let t104 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t99[8 + j] as u64) << 32 | t99[j] as u64) as usize as *const u8, t100[j], t101[j], 4u32);
					t102[j] = t104;
				}
				t97 = core::mem::transmute::<[u32; 8], R<1>>(t102);
			} else {
				t97 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 4u32);
			}
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t97[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t105: R<1>;
			let t106 = bits(&live);
			if t106.count_ones() <= 2 {
				let t107 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
				let t108 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let t109 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t110 = [0u32; 8];
				let mut t111 = t106;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t107[8 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8, t108[j], t109[j], 3u32);
					t110[j] = t112;
				}
				t105 = core::mem::transmute::<[u32; 8], R<1>>(t110);
			} else {
				t105 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 3u32);
			}
			let t113: R<1>;
			let t114 = bits(&live);
			if t114.count_ones() <= 2 {
				let t115 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
				let t116 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let t117 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t118 = [0u32; 8];
				let mut t119 = t114;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], t117[j], 2u32);
					t118[j] = t120;
				}
				t113 = core::mem::transmute::<[u32; 8], R<1>>(t118);
			} else {
				t113 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 2u32);
			}
			let t121 = splat(1u32);
			let t122: R<1> = R([vsubq_u32(t113[0], t121[0])]);
			let t123: R<1> = R([vandq_u32(x10[0], t122[0])]);
			let t124 = splat(4u32);
			let t125: R<1> = R([vmulq_u32(t124[0], t123[0])]);
			let t126: R<1> = R([vaddq_u32(t105[0], t125[0])]);
			res = R([vbslq_u32(live[0], t126[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `enc_sizes`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99ba57168d0dc66d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 248] {
    let a0: u32 = (x0.wrapping_add(84usize) as *const u32).read_unaligned();
    let a1: i64 = (x0 as *const i64).read_unaligned();
    let a2: i64 = (x0.wrapping_add(8usize) as *const i64).read_unaligned();
    let a3: u64 = (x0.wrapping_add(40usize) as *const u64).read_unaligned();
    let a4: i64 = (x0.wrapping_add(40usize).wrapping_add(8usize) as *const i64).read_unaligned();
    let a5: u32 = (x0.wrapping_add(80usize) as *const u32).read_unaligned();
    let a6: i64 = (x0.wrapping_add(16usize) as *const i64).read_unaligned();
    let a7: u64 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
	let mut x2 = [0u8; 248];
	let mut x3: u32 = 0;
	let mut x5: bool = false;
	let mut x6: u32 = 0;
	let mut x7: u64 = 0;
	let mut x4_0: u64 = 0;
	let mut x4_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 248] = [0u8; 248];
	if !any(&live) { return res; }
	if any(&live) { core::ptr::copy(x0, (x2.as_mut_ptr() as *const u8) as *mut u8, 88); }
	let mut t0: bool = a0 == 0u32;
	if !t0 {
		t0 = a1 == a2;
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(88usize) as *mut bool).write_unaligned(t0);
	let t1: i64;
	if ((a0) == (0u32)) {
		t1 = 0i64;
	} else {
		t1 = a1;
	}
	let t2 = id5b56aa1e377c4f9(l, lid0, live, a0, t1);
	if any(&live) { core::ptr::copy(t2.as_ptr(), (x2.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut u8, 64); }
	if ((x2.as_mut_ptr() as *const u8).wrapping_add(88usize) as *const bool).read_unaligned() {
		res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 248]).read_unaligned();
		return res;
	}
	x3 = a0;
	let t3 = i06f9887af9339b8b(l, lid0, live, x0.wrapping_add(56usize), x0.wrapping_add(40usize));
	x4_0 = (t3.as_ptr() as *const u64).read_unaligned();
	x4_8 = (t3.as_ptr().wrapping_add(8) as *const i64).read_unaligned();
	x5 = (a3 as i64).wrapping_shr(63i64 as u32) == a4;
	((x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *mut u64).write_unaligned(!0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut u32).write_unaligned(64u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut i64).write_unaligned(0i64);
	let mut t4: bool = x4_8 == 0i64;
	if t4 {
		t4 = x5;
	}
	if t4 {
		let t5 = i8e8c8f05a0dfba13(l, lid0, live, x4_0);
		((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut u32).write_unaligned(t5);
		let t6 = i0923fb02808295b1(l, lid0, live, x3 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *const u32).read_unaligned());
		((x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *mut u64).write_unaligned(t6);
		((x2.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut i64).write_unaligned(a3 as i64);
	}
	let t7 = i8e8c8f05a0dfba13(l, lid0, live, (a2 as u64).wrapping_sub(a1 as u64));
	((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *mut u32).write_unaligned(t7);
	let t8 = i0923fb02808295b1(l, lid0, live, x3 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(192usize) as *mut u64).write_unaligned(t8);
	let t9 = i8e8c8f05a0dfba13(l, lid0, live, x3 as u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(164usize) as *mut u32).write_unaligned(t9);
	let t10: u64;
	if ((a5) > (x1)) {
		t10 = (!0u64).checked_div(4u64).unwrap_or(0);
	} else {
		t10 = i0923fb02808295b1(l, lid0, live, a5 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *const u32).read_unaligned());
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(200usize) as *mut u64).write_unaligned(t10);
	let t11: u64;
	if ((a5) > (x1)) {
		t11 = (!0u64).checked_div(4u64).unwrap_or(0);
	} else {
		t11 = i0923fb02808295b1(l, lid0, live, a5 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(164usize) as *const u32).read_unaligned());
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(208usize) as *mut u64).write_unaligned(t11);
	x6 = x3.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32);
	let t12 = i8e8c8f05a0dfba13(l, lid0, live, (a6 as u64).wrapping_sub(a1 as u64));
	((x2.as_mut_ptr() as *const u8).wrapping_add(168usize) as *mut u32).write_unaligned(t12);
	let t13 = i8e8c8f05a0dfba13(l, lid0, live, a7);
	((x2.as_mut_ptr() as *const u8).wrapping_add(172usize) as *mut u32).write_unaligned(7u32.wrapping_add(t13));
	((x2.as_mut_ptr() as *const u8).wrapping_add(216usize) as *mut u64).write_unaligned(a7.checked_div(64u64).unwrap_or(0).wrapping_add(2u64));
	let t14 = i0923fb02808295b1(l, lid0, live, x6 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(168usize) as *const u32).read_unaligned());
	let t15 = i0923fb02808295b1(l, lid0, live, x6 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(172usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(224usize) as *mut u64).write_unaligned(t14.wrapping_add(t15));
	x7 = ((x2.as_mut_ptr() as *const u8).wrapping_add(192usize) as *const u64).read_unaligned();
	let t16: u64;
	if (((((x2.as_mut_ptr() as *const u8).wrapping_add(200usize) as *const u64).read_unaligned()).wrapping_add(((x2.as_mut_ptr() as *const u8).wrapping_add(208usize) as *const u64).read_unaligned())) < (x7)) {
		t16 = ((x2.as_mut_ptr() as *const u8).wrapping_add(200usize) as *const u64).read_unaligned().wrapping_add(((x2.as_mut_ptr() as *const u8).wrapping_add(208usize) as *const u64).read_unaligned());
	} else {
		t16 = x7;
	}
	x7 = t16;
	let t17: u64;
	if ((((x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *const u64).read_unaligned()) < (x7)) {
		t17 = ((x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *const u64).read_unaligned();
	} else {
		t17 = x7;
	}
	x7 = t17;
	let t18: u64;
	if (((((x2.as_mut_ptr() as *const u8).wrapping_add(216usize) as *const u64).read_unaligned()).wrapping_add(((x2.as_mut_ptr() as *const u8).wrapping_add(224usize) as *const u64).read_unaligned())) < (x7)) {
		t18 = ((x2.as_mut_ptr() as *const u8).wrapping_add(216usize) as *const u64).read_unaligned().wrapping_add(((x2.as_mut_ptr() as *const u8).wrapping_add(224usize) as *const u64).read_unaligned());
	} else {
		t18 = x7;
	}
	x7 = t18;
	((x2.as_mut_ptr() as *const u8).wrapping_add(240usize) as *mut u64).write_unaligned(x7);
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 248]).read_unaligned();
	return res;
}

/// `tot_b`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99c9e386671eeeeb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(2u32.wrapping_mul(x1).wrapping_add(x2).wrapping_mul(128u32));
	return res;
}

/// `wv_crows`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99d65954ff583573(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: i64 = 0;
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(x1).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned() as i64;
	x3 = x2.wrapping_add(((x0.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(x1).wrapping_add(1u32))) as u64) as usize) as *const u32).read_unaligned() as i32) as i64);
	if ((x2) == (x3)) {
		res = 0u32;
		return res;
	}
	let t0: u32;
	if ((x2) > (0i64)) {
		t0 = 1u32;
	} else {
		t0 = 0u32;
	}
	let t1: u32;
	if ((x3) > (0i64)) {
		t1 = 1u32;
	} else {
		t1 = 0u32;
	}
	res = t0.wrapping_add(t1);
	return res;
}

