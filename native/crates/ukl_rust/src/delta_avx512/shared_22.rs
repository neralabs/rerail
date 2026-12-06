//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_xown`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a1b1c6f5b92be85(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x1);
	x2 = id498eff907f92423(l, lid0, live, t2, t5);
	let t6 = splat(4294967295u32);
	let t7: R<1> = R([vceqq_u32(x2[0], t6[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t7[0])]);
	let mut t9: R<1> = t7;
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 120);
		let t12: R<1>;
		let t13 = bits(&t8);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 32]>(t11);
			let t15 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t16 = [0u32; 16];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t14[16 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = t18;
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t16);
		} else {
			t12 = i4e7f85ed6c92bde8(l, lid0, t8, t11, x1);
		}
		let t19 = splat(2u32);
		let t20: R<1> = R([vceqq_u32(t12[0], t19[0])]);
		t9 = R([vbslq_u32(t8[0], t20[0], t9[0])]);
	}
	let t21 = ix_on(live, t0);
	let t22 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t21, 120);
	let t23 = splat(12u32);
	let t24: R<1> = R([vaddq_u32(x1[0], t23[0])]);
	let t25: R<1> = R([t24[0]]);
	let t26 = t22 + cat_w(t25, Z1);
	let t27 = lda_u32(t26, live);
	let t28 = splat(536870912u32);
	let t29: R<1> = R([vandq_u32(t27[0], t28[0])]);
	let t30 = Z1;
	let t31: R<1> = R([vcneq_u32(t29[0], t30[0])]);
	let t32: R<1> = R([vorrq_u32(t9[0], t31[0])]);
	let t33: R<1> = R([vbicq_u32(live[0], t32[0])]);
	let mut t34: R<1> = t32;
	if any(&t33) {
		let t35 = ix_on(t33, t0);
		let t36 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t35, 120);
		let t37: R<1>;
		let t38 = bits(&t33);
		if t38.count_ones() <= 2 {
			let t39 = core::mem::transmute::<R<2>, [u32; 32]>(t36);
			let t40 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t41 = [0u32; 16];
			let mut t42 = t38;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
				let t44 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), ((t39[16 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t43, t40[j]);
				t41[j] = t44;
			}
			t37 = core::mem::transmute::<[u32; 16], R<1>>(t41);
		} else {
			t37 = i173f440489d068de(l, lid0, t33, t36, x0b.wrapping_add(40u64 as usize), x0i, x2);
		}
		let t45: R<1> = R([vcneq_u32(t37[0], t6[0])]);
		t34 = R([vbslq_u32(t33[0], t45[0], t34[0])]);
	}
	res = t34;
	return res;
}

/// `ch_before`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a57ff17ddeab67d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = lt64s(x0, x2);
	let t1 = eq64(x0, x2);
	let t2 = lt64s(x1, x3);
	let t3: R<1> = R([vandq_u32(t1[0], t2[0])]);
	res = R([vorrq_u32(t0[0], t3[0])]);
	return res;
}

/// `probe_open_within`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a6d14604dd241de(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> R<1> {
    let a0: u32 = (x1.wrapping_add(56usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x1.wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x1.wrapping_add(44usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(48usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x1 as *const *const u8).read_unaligned();
	let mut x2: u32 = 0;
	let mut x13: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: *const u8 = core::ptr::null();
	let mut x22: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x14, mut x16, mut x19, mut x20, mut x21, mut x23, mut x24] = [Z1; 17];
	let mut x15 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if (((x0.wrapping_add(184usize) as *const u32).read_unaligned()) == (4294967295u32)) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x2 = (x0.wrapping_add(136usize) as *const u32).read_unaligned();
	x3 = Z1;
	let mut t0 = live;
	loop {
		let t1 = splat(x2);
		let t2: R<1> = R([vcltq_u32(x3[0], t1[0])]);
		let t3 = splat(a0);
		let t4: R<1> = R([vcltq_u32(x3[0], t3[0])]);
		let t5: R<1> = R([vandq_u32(t2[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
		let mut t7: R<1> = t5;
		if any(&t6) {
			let t8 = ix_on(t6, x3);
			let t9 = ld_u8(a1 as *const u8, t8, 1);
			let t10: R<1>;
			let t11 = bits(&t6);
			if t11.count_ones() <= 2 {
				let t12 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t13 = [0u32; 16];
				let mut t14 = t11;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, t12[j]);
					t13[j] = t15;
				}
				t10 = core::mem::transmute::<[u32; 16], R<1>>(t13);
			} else {
				let t16 = splat64(x0 as usize as u64);
				t10 = i046cb95311d890c8(l, lid0, t6, t16, x3);
			}
			let t17: R<1> = R([vceqq_u32(t9[0], t10[0])]);
			t7 = R([vbslq_u32(t6[0], t17[0], t7[0])]);
		}
		t0 = R([vandq_u32(t0[0], t7[0])]);
		if !any(&t0) { break; }
		let t18 = x3;
		x3 = R([vsubq_u32(x3[0], t0[0])]);
	}
	let t19 = splat(x2);
	let t20: R<1> = R([vceqq_u32(x3[0], t19[0])]);
	let t21 = splat(if x2 < a0 { u32::MAX } else { 0 });
	let t22: R<1> = R([vandq_u32(t20[0], t21[0])]);
	let t23 = splat(if ((a1.wrapping_add((x2 as u64) as usize) as *const u8).read_unaligned() as u32) == (x0.wrapping_add(184usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
	let t24: R<1> = R([vandq_u32(t22[0], t23[0])]);
	let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
	if any(&t25) {
		x4 = splat(a2);
		let t26 = splat(a3);
		x5 = t26;
		let mut t27 = t25;
		loop {
			let t28: R<1> = R([vcltq_u32(x4[0], x5[0])]);
			t27 = R([vandq_u32(t27[0], t28[0])]);
			if !any(&t27) { break; }
			let t29: R<1> = R([vaddq_u32(x4[0], x5[0])]);
			x6 = R([vshlq_u32(t29[0], vdupq_n_s32(-1))]);
			let t30 = splat64(x0 as usize as u64);
			let t31 = splat(x2);
			let t32 = i72b07e6ed00a2552(l, lid0, t27, t30, x1, x6, t31);
			let t33 = splat(0i32 as u32);
			let t34: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t32[0]), vreinterpretq_s32_u32(t33[0]))]);
			let t35: R<1> = R([vandq_u32(t27[0], t34[0])]);
			{
				let t36 = splat(1u32);
				let t37: R<1> = R([vaddq_u32(x6[0], t36[0])]);
				x4 = R([vbslq_u32(t35[0], t37[0], x4[0])]);
			}
			let t38: R<1> = R([vbicq_u32(t27[0], t34[0])]);
			{
				x5 = R([vbslq_u32(t38[0], x6[0], x5[0])]);
			}
		}
		x7 = x4;
		x5 = t26;
		let mut t39 = t25;
		loop {
			let t40: R<1> = R([vcltq_u32(x4[0], x5[0])]);
			t39 = R([vandq_u32(t39[0], t40[0])]);
			if !any(&t39) { break; }
			let t41: R<1> = R([vaddq_u32(x4[0], x5[0])]);
			x8 = R([vshlq_u32(t41[0], vdupq_n_s32(-1))]);
			let t42 = splat64(x0 as usize as u64);
			let t43 = splat(x2);
			let t44 = i72b07e6ed00a2552(l, lid0, t39, t42, x1, x8, t43);
			let t45 = splat(0i32 as u32);
			let t46: R<1> = R([vcleq_s32(vreinterpretq_s32_u32(t44[0]), vreinterpretq_s32_u32(t45[0]))]);
			let t47: R<1> = R([vandq_u32(t39[0], t46[0])]);
			{
				let t48 = splat(1u32);
				let t49: R<1> = R([vaddq_u32(x8[0], t48[0])]);
				x4 = R([vbslq_u32(t47[0], t49[0], x4[0])]);
			}
			let t50: R<1> = R([vbicq_u32(t39[0], t46[0])]);
			{
				x5 = R([vbslq_u32(t50[0], x8[0], x5[0])]);
			}
		}
		x9 = x4;
		x4 = x7;
		x5 = x9;
		let mut t51 = t25;
		loop {
			let t52: R<1> = R([vcltq_u32(x4[0], x5[0])]);
			t51 = R([vandq_u32(t51[0], t52[0])]);
			if !any(&t51) { break; }
			let t53: R<1> = R([vaddq_u32(x4[0], x5[0])]);
			x10 = R([vshlq_u32(t53[0], vdupq_n_s32(-1))]);
			let t54 = splat((x0.wrapping_add(184usize) as *const u32).read_unaligned());
			let t55 = i3a009b85300785f3(l, lid0, t51, x1, x10, t54);
			let t56 = lt64s(t55, splat64((x0.wrapping_add(192usize) as *const i64).read_unaligned() as u64));
			let t57: R<1> = R([vandq_u32(t51[0], t56[0])]);
			{
				let t58 = splat(1u32);
				let t59: R<1> = R([vaddq_u32(x10[0], t58[0])]);
				x4 = R([vbslq_u32(t57[0], t59[0], x4[0])]);
			}
			let t60: R<1> = R([vbicq_u32(t51[0], t56[0])]);
			{
				x5 = R([vbslq_u32(t60[0], x10[0], x5[0])]);
			}
		}
		x11 = x4;
		x5 = x9;
		let mut t61 = t25;
		loop {
			let t62: R<1> = R([vcltq_u32(x4[0], x5[0])]);
			t61 = R([vandq_u32(t61[0], t62[0])]);
			if !any(&t61) { break; }
			let t63: R<1> = R([vaddq_u32(x4[0], x5[0])]);
			x12 = R([vshlq_u32(t63[0], vdupq_n_s32(-1))]);
			let t64 = splat((x0.wrapping_add(184usize) as *const u32).read_unaligned());
			let t65 = i3a009b85300785f3(l, lid0, t61, x1, x12, t64);
			let t66 = ge64s(splat64((x0.wrapping_add(200usize) as *const i64).read_unaligned() as u64), t65);
			let t67: R<1> = R([vandq_u32(t61[0], t66[0])]);
			{
				let t68 = splat(1u32);
				let t69: R<1> = R([vaddq_u32(x12[0], t68[0])]);
				x4 = R([vbslq_u32(t67[0], t69[0], x4[0])]);
			}
			let t70: R<1> = R([vbicq_u32(t61[0], t66[0])]);
			{
				x5 = R([vbslq_u32(t70[0], x12[0], x5[0])]);
			}
		}
		if any(&t25) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(0u32); }
		if any(&t25) { (x0.wrapping_add(168usize) as *mut u32).write_unaligned(x2); }
		let t71 = bits(&t25);
		if t71 != 0 {
		    let j = 31 - t71.leading_zeros() as usize;
		    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x11)[j]);
		}
		let t72 = bits(&t25);
		if t72 != 0 {
		    let j = 31 - t72.leading_zeros() as usize;
		    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x4)[j]);
		}
		let t73 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t25[0], t73[0], res[0])]);
		live = R([vbicq_u32(live[0], t25[0])]);
	}
	if any(&live) {
		x13 = 0u32;
		let t74: R<1>;
		let t75 = bits(&live);
		if t75.count_ones() <= 2 {
			let mut t76 = [0u32; 16];
			let mut t77 = t75;
			while t77 != 0 {
				let j = t77.trailing_zeros() as usize;
				t77 &= t77 - 1;
				let t78 = id58af15ebada9a13(l, lid0, splat(u32::MAX), x1);
				t76[j] = t78;
			}
			t74 = core::mem::transmute::<[u32; 16], R<1>>(t76);
		} else {
			let t79 = id58af15ebada9a13(l, lid0, live, x1);
			t74 = splat(t79);
		}
		x14 = t74;
		let mut t80 = live;
		loop {
			let t81 = splat(x13);
			let t82: R<1> = R([vcltq_u32(t81[0], x14[0])]);
			t80 = R([vandq_u32(t80[0], t82[0])]);
			if !any(&t80) { break; }
			let mut t83 = Z1;
			let t84: R<2>;
			let t85 = bits(&t80);
			if t85.count_ones() <= 2 {
				let mut t86 = [0u32; 32];
				let mut t87 = t85;
				while t87 != 0 {
					let j = t87.trailing_zeros() as usize;
					t87 &= t87 - 1;
					let t88 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), x1, x13);
					let t89: u64 = t88 as usize as u64;
					t86[j] = t89 as u32;
					t86[16 + j] = (t89 >> 32) as u32;
				}
				t84 = core::mem::transmute::<[u32; 32], R<2>>(t86);
			} else {
				let t90 = i2c591d154bbbacce(l, lid0, t80, x1, x13);
				t84 = splat64(t90 as usize as u64);
			}
			x15 = t84;
			let t91 = addrs_w(x15, t80);
			let t92 = x15 + splat64(4u64);
			let t93: [usize; 16] = core::array::from_fn(|j| t91[j].wrapping_add(4u64 as u64 as usize));
			let t94 = ldj_u32(|j| (t93[j] as *const u8) as *const u8);
			let t95 = splat(2u32);
			let t96: R<1> = R([vceqq_u32(t94[0], t95[0])]);
			let t97 = x15 + splat64(0u64);
			let t98: [usize; 16] = core::array::from_fn(|j| t91[j].wrapping_add(0u64 as u64 as usize));
			let t99 = ldj_u32(|j| (t98[j] as *const u8) as *const u8);
			let t100 = splat(x2);
			let t101: R<1> = R([vcgtq_u32(t99[0], t100[0])]);
			let t102: R<1> = R([vandq_u32(t96[0], t101[0])]);
			let t103: R<1> = R([vandq_u32(t80[0], t102[0])]);
			let mut t104: R<1> = t102;
			if any(&t103) {
				let t105: R<1>;
				let t106 = bits(&t103);
				if t106.count_ones() <= 2 {
					let t107 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
					let mut t108 = [0u32; 16];
					let mut t109 = t106;
					while t109 != 0 {
						let j = t109.trailing_zeros() as usize;
						t109 &= t109 - 1;
						let t110 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t107[16 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8, x2);
						t108[j] = t110;
					}
					t105 = core::mem::transmute::<[u32; 16], R<1>>(t108);
				} else {
					let t111 = splat(x2);
					t105 = i71630803d8011a34(l, lid0, t103, x15, t111);
				}
				let t112 = splat((x0.wrapping_add(184usize) as *const u32).read_unaligned());
				let t113: R<1> = R([vceqq_u32(t105[0], t112[0])]);
				t104 = R([vbslq_u32(t103[0], t113[0], t104[0])]);
			}
			x16 = t104;
			x17 = 0u32;
			let mut t114 = t80;
			loop {
				let t115: R<1> = R([vandq_u32(vdupq_n_u32(if x17 < x2 { u32::MAX } else { 0 }), x16[0])]);
				t114 = R([vandq_u32(t114[0], t115[0])]);
				if !any(&t114) { break; }
				let t116: R<1>;
				let t117 = bits(&t114);
				if t117.count_ones() <= 2 {
					let t118 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
					let mut t119 = [0u32; 16];
					let mut t120 = t117;
					while t120 != 0 {
						let j = t120.trailing_zeros() as usize;
						t120 &= t120 - 1;
						let t121 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t118[16 + j] as u64) << 32 | t118[j] as u64) as usize as *const u8, x17);
						t119[j] = t121;
					}
					t116 = core::mem::transmute::<[u32; 16], R<1>>(t119);
				} else {
					let t122 = splat(x17);
					t116 = i71630803d8011a34(l, lid0, t114, x15, t122);
				}
				let t123: R<1>;
				let t124 = bits(&t114);
				if t124.count_ones() <= 2 {
					let mut t125 = [0u32; 16];
					let mut t126 = t124;
					while t126 != 0 {
						let j = t126.trailing_zeros() as usize;
						t126 &= t126 - 1;
						let t127 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, x17);
						t125[j] = t127;
					}
					t123 = core::mem::transmute::<[u32; 16], R<1>>(t125);
				} else {
					let t128 = ia5c16cbc3ac1a6ed(l, lid0, t114, x0, x17);
					t123 = splat(t128);
				}
				let t129: R<1> = R([vceqq_u32(t116[0], t123[0])]);
				x16 = R([vbslq_u32(t114[0], t129[0], x16[0])]);
				let t130: R<1> = R([vandq_u32(t114[0], live[0])]);
				let t131 = x17;
				x17 = x17.wrapping_add(1u32);
			}
			let t132: R<1> = R([vmvnq_u32(x16[0])]);
			let t133: R<1> = R([vandq_u32(t80[0], t132[0])]);
			if any(&t133) {
				t83 = R([vorrq_u32(t83[0], t133[0])]);
			}
			let t134: R<1> = R([vbicq_u32(vandq_u32(t80[0], live[0]), t83[0])]);
			if any(&t134) {
				if any(&t134) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(4u32); }
				if ((x2) != (0u32)) {
					let t135 = splat64(x0 as usize as u64);
					iefbd6f1376c69a03(l, lid0, t134, t135, x15);
				} else {
					x18 = a4;
					let t136 = x15 - splat64((x18 as usize as i64) as u64);
					let t137: u64 = 1i64 as u64;
					let t138 = splat(t137 as u32);
					let t139 = splat((t137 >> 32) as u32);
					let (mut t140xl, mut t140xh, mut t140yl, mut t140yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
					vst1q_u32(t140xl.as_mut_ptr().add(0), t136[0]); vst1q_u32(t140xh.as_mut_ptr().add(0), t136[1]); vst1q_u32(t140yl.as_mut_ptr().add(0), t138[0]); vst1q_u32(t140yh.as_mut_ptr().add(0), t139[0]);
					for j in 0..16 { let q = (((t140xh[j] as u64) << 32 | t140xl[j] as u64) as i64).checked_div(((t140yh[j] as u64) << 32 | t140yl[j] as u64) as i64).unwrap_or(0) as u64; t140xl[j] = q as u32; t140xh[j] = (q >> 32) as u32; }
					let t141: R<1> = R([vld1q_u32(t140xl.as_ptr().add(0))]);
					let t142: R<1> = R([vld1q_u32(t140xh.as_ptr().add(0))]);
					let t143 = cat_w(t141, t142);
					x19 = R([t143[0]]);
					let t144 = splat(40u32);
					let t145: R<1> = R([vaddq_u32(x19[0], t144[0])]);
					let t146: R<1>;
					let t147 = bits(&t134);
					if t147.count_ones() <= 2 {
						let t148 = core::mem::transmute::<R<1>, [u32; 16]>(t145);
						let mut t149 = [0u32; 16];
						let mut t150 = t147;
						while t150 != 0 {
							let j = t150.trailing_zeros() as usize;
							t150 &= t150 - 1;
							let t151 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x18, t148[j], 4u32);
							t149[j] = t151;
						}
						t146 = core::mem::transmute::<[u32; 16], R<1>>(t149);
					} else {
						let t152 = splat64(x18 as usize as u64);
						t146 = i9b1c3f4b861184ea(l, lid0, t134, t152, t145, 4u32);
					}
					let t153 = bits(&t134);
					if t153 != 0 {
					    let j = 31 - t153.leading_zeros() as usize;
					    (x0.wrapping_add(172usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t146)[j]);
					}
					if any(&t134) { (x0.wrapping_add(160usize) as *mut u32).write_unaligned(0u32); }
					let t154: R<1> = R([vaddq_u32(x19[0], t144[0])]);
					let t155: R<1>;
					let t156 = bits(&t134);
					if t156.count_ones() <= 2 {
						let t157 = core::mem::transmute::<R<1>, [u32; 16]>(t154);
						let mut t158 = [0u32; 16];
						let mut t159 = t156;
						while t159 != 0 {
							let j = t159.trailing_zeros() as usize;
							t159 &= t159 - 1;
							let t160 = i6cd9c82ced3f1e84(l, lid0, splat(u32::MAX), x18, t157[j]);
							t158[j] = t160;
						}
						t155 = core::mem::transmute::<[u32; 16], R<1>>(t158);
					} else {
						let t161 = splat64(x18 as usize as u64);
						t155 = ia794f45399d118eb(l, lid0, t134, t161, t154);
					}
					let t162 = bits(&t134);
					if t162 != 0 {
					    let j = 31 - t162.leading_zeros() as usize;
					    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t155)[j]);
					}
				}
				x20 = splat((x0.wrapping_add(160usize) as *const u32).read_unaligned());
				x21 = splat((x0.wrapping_add(164usize) as *const u32).read_unaligned());
				x22 = (x0.wrapping_add(164usize) as *const u32).read_unaligned();
				let mut t163 = t134;
				loop {
					let t164: R<1> = R([vcltq_u32(x20[0], x21[0])]);
					t163 = R([vandq_u32(t163[0], t164[0])]);
					if !any(&t163) { break; }
					let t165: R<1> = R([vaddq_u32(x20[0], x21[0])]);
					x23 = R([vshlq_u32(t165[0], vdupq_n_s32(-1))]);
					let t166: R<1>;
					let t167 = bits(&t163);
					if t167.count_ones() <= 2 {
						let t168 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
						let mut t169 = [0u32; 16];
						let mut t170 = t167;
						while t170 != 0 {
							let j = t170.trailing_zeros() as usize;
							t170 &= t170 - 1;
							let t171 = i46bbd718f10b34e1(l, lid0, splat(u32::MAX), x0, t168[j]);
							t169[j] = t171;
						}
						t166 = core::mem::transmute::<[u32; 16], R<1>>(t169);
					} else {
						let t172 = splat64(x0 as usize as u64);
						t166 = i6f93f05bd9060bb2(l, lid0, t163, t172, x23);
					}
					let t173 = splat((x0.wrapping_add(184usize) as *const u32).read_unaligned());
					let t174 = i3a009b85300785f3(l, lid0, t163, x1, t166, t173);
					let t175 = lt64s(t174, splat64((x0.wrapping_add(192usize) as *const i64).read_unaligned() as u64));
					let t176: R<1> = R([vandq_u32(t163[0], t175[0])]);
					{
						let t177 = splat(1u32);
						let t178: R<1> = R([vaddq_u32(x23[0], t177[0])]);
						x20 = R([vbslq_u32(t176[0], t178[0], x20[0])]);
					}
					let t179: R<1> = R([vbicq_u32(t163[0], t175[0])]);
					{
						x21 = R([vbslq_u32(t179[0], x23[0], x21[0])]);
					}
				}
				let t180 = bits(&t134);
				if t180 != 0 {
				    let j = 31 - t180.leading_zeros() as usize;
				    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x20)[j]);
				}
				x21 = splat(x22);
				let mut t181 = t134;
				loop {
					let t182: R<1> = R([vcltq_u32(x20[0], x21[0])]);
					t181 = R([vandq_u32(t181[0], t182[0])]);
					if !any(&t181) { break; }
					let t183: R<1> = R([vaddq_u32(x20[0], x21[0])]);
					x24 = R([vshlq_u32(t183[0], vdupq_n_s32(-1))]);
					let t184: R<1>;
					let t185 = bits(&t181);
					if t185.count_ones() <= 2 {
						let t186 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
						let mut t187 = [0u32; 16];
						let mut t188 = t185;
						while t188 != 0 {
							let j = t188.trailing_zeros() as usize;
							t188 &= t188 - 1;
							let t189 = i46bbd718f10b34e1(l, lid0, splat(u32::MAX), x0, t186[j]);
							t187[j] = t189;
						}
						t184 = core::mem::transmute::<[u32; 16], R<1>>(t187);
					} else {
						let t190 = splat64(x0 as usize as u64);
						t184 = i6f93f05bd9060bb2(l, lid0, t181, t190, x24);
					}
					let t191 = splat((x0.wrapping_add(184usize) as *const u32).read_unaligned());
					let t192 = i3a009b85300785f3(l, lid0, t181, x1, t184, t191);
					let t193 = ge64s(splat64((x0.wrapping_add(200usize) as *const i64).read_unaligned() as u64), t192);
					let t194: R<1> = R([vandq_u32(t181[0], t193[0])]);
					{
						let t195 = splat(1u32);
						let t196: R<1> = R([vaddq_u32(x24[0], t195[0])]);
						x20 = R([vbslq_u32(t194[0], t196[0], x20[0])]);
					}
					let t197: R<1> = R([vbicq_u32(t181[0], t193[0])]);
					{
						x21 = R([vbslq_u32(t197[0], x24[0], x21[0])]);
					}
				}
				let t198 = bits(&t134);
				if t198 != 0 {
				    let j = 31 - t198.leading_zeros() as usize;
				    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x20)[j]);
				}
				let t199 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t134[0], t199[0], res[0])]);
				live = R([vbicq_u32(live[0], t134[0])]);
			}
			let t200: R<1> = R([vandq_u32(t80[0], live[0])]);
			let t201 = x13;
			x13 = x13.wrapping_add(1u32);
			t80 = R([vandq_u32(t80[0], live[0])]);
		}
		if any(&live) {
			let t202 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t202[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `ukl_min`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a8e63d4f8652547(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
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

/// `sk_reg`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5aa00a19c3fbfef0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = shr64(x0, 56u64 as u32);
	res = R([t0[0]]);
	return res;
}

/// `cand_id`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ac47a3bdf59cfdc(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, mut x2: R<1>) -> R<1> {
    let a0: bool = (x1.wrapping_add(20usize) as *const bool).read_unaligned();
    let a1: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a4: u32 = (x1 as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if a0 {
		res = x2;
		return res;
	}
	let t0 = splat(a1.wrapping_sub(a2));
	let t1: R<1> = R([vcltq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(a2);
		let t4: R<1> = R([vaddq_u32(t3[0], x2[0])]);
		res = R([vbslq_u32(t2[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t5 = splat(a1.wrapping_sub(a2));
		x2 = R([vsubq_u32(x2[0], t5[0])]);
		x3 = a3;
		let mut t6 = live;
		loop {
			let mut t7: bool = x3 != a4;
			if t7 {
				t7 = x3 != 4294967295u32;
			}
			let t8 = splat(if t7 { u32::MAX } else { 0 });
			t6 = R([vandq_u32(t6[0], t8[0])]);
			if !any(&t6) { break; }
			let t9 = iccf92246b536d40a(l, lid0, t6, arg0, x3);
			let t10: R<1>;
			let t11 = bits(&t6);
			if t11.count_ones() <= 2 {
				let mut t12 = [0u32; 16];
				let mut t13 = t11;
				while t13 != 0 {
					let j = t13.trailing_zeros() as usize;
					t13 &= t13 - 1;
					let t14 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t9.as_ptr());
					t12[j] = t14;
				}
				t10 = core::mem::transmute::<[u32; 16], R<1>>(t12);
			} else {
				let t15 = ib1c631c7e82f2595(l, lid0, t6, t9.as_ptr());
				t10 = splat(t15);
			}
			x5 = t10;
			let t16: R<1> = R([vcltq_u32(x2[0], x5[0])]);
			let t17: R<1> = R([vandq_u32(t6[0], t16[0])]);
			if any(&t17) {
				let t18 = splat64(arg0 as usize as u64);
				x6 = i847ee7071c7999f0(l, lid0, t17, t18, t9.as_ptr(), x2);
				let t19 = splat(a2);
				let t20: R<1> = R([vcltq_u32(x6[0], t19[0])]);
				let mut t21 = Z1;
				let t22: R<1> = R([vandq_u32(t17[0], t20[0])]);
				let t23: R<1> = R([vbicq_u32(t17[0], t20[0])]);
				{
					t21 = R([vbslq_u32(t22[0], x6[0], t21[0])]);
				}
				{
					let t24 = splat(4294967295u32);
					t21 = R([vbslq_u32(t23[0], t24[0], t21[0])]);
				}
				res = R([vbslq_u32(t17[0], t21[0], res[0])]);
				live = R([vbicq_u32(live[0], t17[0])]);
			}
			let t25: R<1> = R([vandq_u32(t6[0], live[0])]);
			if any(&t25) {
				x2 = R([vsubq_u32(x2[0], x5[0])]);
				x3 = (t9.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned();
			}
			let t26: R<1> = R([vandq_u32(t6[0], live[0])]);
			t6 = R([vandq_u32(t6[0], live[0])]);
		}
		if any(&live) {
			let t27 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t27[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wv_hole`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ac83b123c673d8f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) {
	let mut x4: u32 = 0;
	let [mut x2, mut x3] = [Z1; 2];
	let mut live = k;
	if !any(&live) { return; }
	x2 = if5adf496533b22be(l, lid0, live, x0);
	let t0 = Z1;
	x3 = i5eb6b67aede8ef98(l, lid0, live, x0, x1, t0);
	x4 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x4);
		let t3: R<1> = R([vcltq_u32(t2[0], x2[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4: u32;
		if ((x4) == (0u32)) {
			t4 = 4294967295u32;
		} else {
			t4 = 0u32;
		}
		let t5 = splat(4u32.wrapping_mul(x4));
		let t6: R<1> = R([vaddq_u32(x3[0], t5[0])]);
		let t7: R<1> = R([t6[0]]);
		let t8 = x0 + cat_w(t7, Z1);
		let t9 = splat(t4);
		sta_u32(t8, t1, t9);
		let t10: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t11 = x4;
		x4 = x4.wrapping_add(1u32);
	}
}

/// `house_probe_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ad6e826caee1188(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x15_8: u32 = 0;
	let [mut x20, mut x24, mut x27, mut x29, mut x28_0, mut x28_4] = [Z1; 6];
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
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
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
				let mut t7 = [0u32; 16];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x16 = id6cb6480bc2e3961(l, lid0, splat(u32::MAX), arg1, arg0, arg2);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x16);
	let t15 = Z1;
	x20 = t15;
	x21 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x18);
	x22 = x9;
	loop {
		let t16 = iota(x22);
		let t17 = splat(x19);
		let t18: R<1> = R([vcltq_u32(t16[0], t17[0])]);
		if !all(&t18) { break; }
		let t19 = i1f76f9f0f2c19158(l, lid0, splat(u32::MAX), arg0, x17, x18, x21, x15_8, x22);
		let mut t20 = Z1;
		let t21: R<1> = R([vmvnq_u32(t19[0])]);
		{
			let t22 = splat(1u32);
			t20 = R([vbslq_u32(t19[0], t22[0], t20[0])]);
		}
		{
			t20 = R([vbslq_u32(t21[0], t15[0], t20[0])]);
		}
		x20 = R([vaddq_u32(x20[0], t20[0])]);
		x22 = x22.wrapping_add(x10);
	}
	let mut t23 = live;
	loop {
		let t24 = iota(x22);
		let t25 = splat(x19);
		let t26: R<1> = R([vcltq_u32(t24[0], t25[0])]);
		t23 = R([vandq_u32(t23[0], t26[0])]);
		if !any(&t23) { break; }
		let t27 = i1f76f9f0f2c19158(l, lid0, t23, arg0, x17, x18, x21, x15_8, x22);
		let mut t28 = Z1;
		let t29: R<1> = R([vandq_u32(t23[0], t27[0])]);
		let t30: R<1> = R([vbicq_u32(t23[0], t27[0])]);
		{
			let t31 = splat(1u32);
			t28 = R([vbslq_u32(t29[0], t31[0], t28[0])]);
		}
		{
			t28 = R([vbslq_u32(t30[0], t15[0], t28[0])]);
		}
		let t32: R<1> = R([vaddq_u32(x20[0], t28[0])]);
		x20 = R([vbslq_u32(t23[0], t32[0], x20[0])]);
		let t33: R<1> = R([vandq_u32(t23[0], live[0])]);
		x22 = x22.wrapping_add(x10);
	}
	let t34 = i1900aeba042390b3(l, lid0, splat(u32::MAX), x20, x9, x10, arg8);
	x20 = splat(t34);
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
	} else {
		let t35 = iota(x9);
		let t36: R<1> = R([vceqq_u32(t35[0], t15[0])]);
		let t37: R<1> = R([vandq_u32(live[0], t36[0])]);
		{
			let t38 = splat64(x18 as usize as u64);
			let t39 = i5867f467bf142651(l, lid0, t37, t38, x20);
			let t40 = bits(&t37);
			if t40 != 0 {
			    let j = 31 - t40.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t39)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x23 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x24 = t15;
	x25 = 0u32;
	loop {
		if !(x25 < x19) { break; }
		x26 = x9.wrapping_add(x25);
		let t41 = iota(x26);
		let t42 = splat(x19);
		let t43: R<1> = R([vcltq_u32(t41[0], t42[0])]);
		let mut t44: R<1> = t43;
		if any(&t43) {
			let t45 = i1f76f9f0f2c19158(l, lid0, t43, arg0, x17, x18, x21, x15_8, x26);
			t44 = R([vbslq_u32(t43[0], t45[0], t44[0])]);
		}
		let mut t46 = Z1;
		let t47: R<1> = R([vmvnq_u32(t44[0])]);
		{
			let t48 = splat(1u32);
			t46 = R([vbslq_u32(t44[0], t48[0], t46[0])]);
		}
		{
			t46 = R([vbslq_u32(t47[0], t15[0], t46[0])]);
		}
		x27 = t46;
		let t49 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		let t50 = iota(0u32);
		x28_0 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 8);
		x28_4 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(4) as *const u8, t50, 8);
		let t51: R<1> = R([vcneq_u32(x27[0], t15[0])]);
		let t52 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
		let t53: R<1> = R([vandq_u32(t51[0], t52[0])]);
		if any(&t53) {
			let t54 = splat(x23);
			let t55: R<1> = R([vaddq_u32(t54[0], x24[0])]);
			x29 = R([vaddq_u32(t55[0], x28_0[0])]);
			x30 = 0u32;
			loop {
				if !(x30 < 4u32) { break; }
				let t56: R<2>;
				let t57 = bits(&t53);
				if t57.count_ones() <= 2 {
					let mut t58 = [0u32; 32];
					let mut t59 = t57;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x17, x26.wrapping_add(j as u32), x30);
						let t61: u64 = t60 as u64;
						t58[j] = t61 as u32;
						t58[16 + j] = (t61 >> 32) as u32;
					}
					t56 = core::mem::transmute::<[u32; 32], R<2>>(t58);
				} else {
					t56 = ibe660331f38e0100(l, lid0, t53, x17, x26, x30);
				}
				let t62 = bits(&t53);
				if t62.count_ones() <= 2 {
					let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x29);
					let t64 = core::mem::transmute::<R<2>, [u32; 32]>(t56);
					let mut t65 = t62;
					while t65 != 0 {
						let j = t65.trailing_zeros() as usize;
						t65 &= t65 - 1;
						ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x18, t63[j], x30, ((t64[16 + j] as u64) << 32 | t64[j] as u64) as i64);
					}
				} else {
					let t66 = splat64(x18 as usize as u64);
					let t67 = splat(x30);
					ieada0311f9031904(l, lid0, t53, t66, x29, t67, t56);
				}
				let t68 = x30;
				x30 = x30.wrapping_add(1u32);
			}
			x31 = 0u32;
			loop {
				if !(x31 < 3u32) { break; }
				let t69: R<2>;
				let t70 = bits(&t53);
				if t70.count_ones() <= 2 {
					let mut t71 = [0u32; 32];
					let mut t72 = t70;
					while t72 != 0 {
						let j = t72.trailing_zeros() as usize;
						t72 &= t72 - 1;
						let t73 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x16, x26.wrapping_add(j as u32), x31);
						let t74: u64 = t73 as u64;
						t71[j] = t74 as u32;
						t71[16 + j] = (t74 >> 32) as u32;
					}
					t69 = core::mem::transmute::<[u32; 32], R<2>>(t71);
				} else {
					let t75 = splat64(x16 as usize as u64);
					let t76 = splat(x31);
					t69 = ida10d64194e4ab8c(l, lid0, t53, t75, t41, t76);
				}
				let t77 = bits(&t53);
				if t77.count_ones() <= 2 {
					let t78 = core::mem::transmute::<R<1>, [u32; 16]>(x29);
					let t79 = core::mem::transmute::<R<2>, [u32; 32]>(t69);
					let mut t80 = t77;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x18, t78[j], 4u32.wrapping_add(x31), ((t79[16 + j] as u64) << 32 | t79[j] as u64) as i64);
					}
				} else {
					let t81 = splat64(x18 as usize as u64);
					let t82 = splat(4u32.wrapping_add(x31));
					ieada0311f9031904(l, lid0, t53, t81, x29, t82, t69);
				}
				let t83 = x31;
				x31 = x31.wrapping_add(1u32);
			}
			let t84 = splat64(x18 as usize as u64);
			let t85 = splat(1i32 as u32);
			i08f29643d6b14a44(l, lid0, t53, t84, x29, t85);
		}
		if (((x26) as u64 + 15) <= u32::MAX as u64 && ((x26) as u64) >= ((x19) as u64)) {
		} else if ((x26) as u64 + 15) < ((x19) as u64) {
			let t86: R<1> = R([vcneq_u32(x27[0], t15[0])]);
			let t87 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
			let t88: R<1> = R([vandq_u32(t86[0], t87[0])]);
			let mut t89 = Z1;
			let t90: R<1> = R([vmvnq_u32(t88[0])]);
			{
				let t91 = splat(1u32);
				t89 = R([vbslq_u32(t88[0], t91[0], t89[0])]);
			}
			{
				t89 = R([vbslq_u32(t90[0], t15[0], t89[0])]);
			}
			let t92: R<1> = R([vmlaq_u32(vdupq_n_u32(x26.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(32u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
			let t93 = words1(t92);
			stjf_u32(t89, |j| (x17 as *mut u8).add(t93[j] as usize * 1));
		} else {
			let t94 = splat(x19);
			let t95: R<1> = R([vcltq_u32(t41[0], t94[0])]);
			let t96: R<1> = R([vandq_u32(live[0], t95[0])]);
			{
				let t97: R<1> = R([vcneq_u32(x27[0], t15[0])]);
				let t98 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
				let t99: R<1> = R([vandq_u32(t97[0], t98[0])]);
				let mut t100 = Z1;
				let t101: R<1> = R([vandq_u32(t96[0], t99[0])]);
				let t102: R<1> = R([vbicq_u32(t96[0], t99[0])]);
				{
					let t103 = splat(1u32);
					t100 = R([vbslq_u32(t101[0], t103[0], t100[0])]);
				}
				{
					t100 = R([vbslq_u32(t102[0], t15[0], t100[0])]);
				}
				let t104: R<1> = R([vmlaq_u32(vdupq_n_u32(x26.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(32u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
				let t105 = words1(t104);
				stj_u32(t96, t100, |j| (x17 as *mut u8).add(t105[j] as usize * 1));
			}
		}
		x24 = R([vaddq_u32(x24[0], x28_4[0])]);
		x25 = x25.wrapping_add(x10);
	}
}

/// `sk_varint`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ad7abb50c6bcaf2(l: &Launch, lid0: u32, x0: *const u8) -> u64 {
	let mut x1: u64 = 0;
	let mut x2: u32 = 0;
	let mut x3: u8 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	x1 = 0u64;
	x2 = 0u32;
	't0: loop {
		if !(x2 < 64u32) { break; }
		x3 = i0f21845251b93e01(l, lid0, x0);
		x1 = x1 | (((x3 as u32) & 127u32) as u64).wrapping_shl((x2 as u64) as u32);
		if ((((((x3) as u32)) & (128u32))) == (0u32)) {
			res = x1;
			return res;
		}
		x2 = x2.wrapping_add(7u32);
	}
	(x0.wrapping_add(16usize) as *mut bool).write_unaligned(0i32 != 0);
	res = 0u64;
	return res;
}

/// `st_grouped`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b157b12ed25e48f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = ((x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 234881024u32).wrapping_shr(25u32 as u32);
	let t0 = ic848a1b9e59e9e96(l, lid0, live, x0, x1);
	let mut t1: bool = t0 == 6u32;
	if t1 {
		let mut t2: bool = x2 == 1u32;
		if !t2 {
			t2 = x2 == 2u32;
		}
		t1 = t2;
	}
	res = t1;
	return res;
}

/// `ch_fn_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b15aa6af28abf99(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x3 = 0u32;
	't0: loop {
		if !(x3 < 83u32) { break; }
		x4 = i620aca10881b087b(l, lid0, live, x0, x3, 0u32);
		let mut t1: bool = x4 != 0u32;
		if t1 {
			t1 = (x4 as i64) == x1;
		}
		let mut t2: bool = t1;
		if t2 {
			let t3 = i620aca10881b087b(l, lid0, live, x0, x3, 1u32);
			t2 = (t3.wrapping_shr(8u32 as u32) & 255u32) == x2;
		}
		if t2 {
			res = x3;
			return res;
		}
		let t4 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = 4294967295u32;
	return res;
}

/// `rel_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b1c99225d1588e5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i98735690a6c407b9(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

/// `rr_entry`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b3cdf1b7f03a38b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(24u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(8u64);
	let t3 = lda_u64(t2, live);
	let t4 = x0 + splat64(40u64);
	let t5 = ia1c8b69b0997968e(l, lid0, live, t3, t4, x1);
	let t6 = splat(4u32);
	let t7: R<1> = R([vmulq_u32(t6[0], t5[0])]);
	let t8 = splat(336u32);
	let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
	let t10: R<1> = R([t9[0]]);
	let t11 = t1 + cat_w(t10, Z1);
	res = lda_u32(t11, live);
	return res;
}

/// `ch_step_next`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b5ab549180cda2f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = x1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
	return res;
}

/// `k0_is_shape`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b828c208bfaf57e(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 36], x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = eq64((*x0)[28], splat64(0i64 as u64));
	let t1: R<1> = R([vbicq_u32(live[0], t0[0])]);
	let mut t2: R<1> = t0;
	if any(&t1) {
		let t3 = i3e691a3cc1cf10fb(l, lid0, t1, &mut (*x0), x1);
		let t4 = splat(18u32);
		let t5: R<1> = R([vcneq_u32(t3[0], t4[0])]);
		t2 = R([vbslq_u32(t1[0], t5[0], t2[0])]);
	}
	let t6: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t6[0], t7[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		x2 = i322debb8e775abfd(l, lid0, live, &mut (*x0), x1, 2u32);
		let t8 = splat(4294967295u32);
		let t9: R<1> = R([vcneq_u32(x2[0], t8[0])]);
		let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
		let mut t11: R<1> = t9;
		if any(&t10) {
			let t12 = i38555f512d713716(l, lid0, t10, &mut (*x0), x2);
			let t13 = eq64(t12, (*x0)[28]);
			t11 = R([vbslq_u32(t10[0], t13[0], t11[0])]);
		}
		res = R([vbslq_u32(live[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `merge_encruns_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b8e940c3e463458(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_80: u32 = 0;
	let mut x9_88: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = ice8caa1ae42aa2e5(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_80 = (t5.as_ptr().wrapping_add(80) as *const u32).read_unaligned();
	x9_88 = (t5.as_ptr().wrapping_add(88) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		let t8: u32;
		if ((x9_88) > (1u32)) {
			t8 = x9_88;
		} else {
			t8 = 1u32;
		}
		t7 = x9_80.wrapping_mul(t8);
	}
	res = t7;
	return res;
}

/// `wv_owner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b939061065d5392(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = ic848a1b9e59e9e96(l, lid0, live, x0, x1);
	let t1 = i094ffa6fb960e195(l, lid0, live, t0);
	let t2: u32;
	if t1 {
		t2 = 5u32;
	} else {
		let t3 = ic848a1b9e59e9e96(l, lid0, live, x0, x1);
		t2 = id46bae68a696b38f(l, lid0, live, t3);
	}
	res = t2;
	return res;
}

/// `ch_pv_agg`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bb52577fc4c8f63(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4294967294u32);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2 = splat(4294967295u32);
	let t3: R<1> = R([vceqq_u32(x3[0], t2[0])]);
	let t4: R<1> = R([vorrq_u32(t1[0], t3[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t4[0])]);
	let mut t6: R<1> = t4;
	if any(&t5) {
		let t7 = ibb1f684c5def415d(l, lid0, t5, x0, x1, x3);
		let t8: R<1> = R([vmvnq_u32(t7[0])]);
		t6 = R([vbslq_u32(t5[0], t8[0], t6[0])]);
	}
	let t9: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		res = R([vbslq_u32(t9[0], t2[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		let t10 = iota(x2i);
		let t11 = ix_on(live, t10);
		let t12 = ld_u32(x2b.wrapping_add(36u64 as usize) as *const u8, t11, 56);
		let t13 = ix_on(live, t10);
		let t14 = ld_u32(x2b.wrapping_add(40u64 as usize) as *const u8, t13, 56);
		let t15 = i7d19448374910ed6(l, lid0, live, x0, x3);
		let t16: R<1>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(t12);
			let t20 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
			let t21 = core::mem::transmute::<R<2>, [u32; 32]>(t15);
			let mut t22 = [0u32; 16];
			let mut t23 = t17;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i961c7704632f6b18(l, lid0, splat(u32::MAX), ((t18[16 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], t20[j], ((t21[16 + j] as u64) << 32 | t21[j] as u64) as i64);
				t22[j] = t24;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t22);
		} else {
			t16 = i996388b40448b62a(l, lid0, live, x1, t12, t14, t15);
		}
		res = R([vbslq_u32(live[0], t16[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `blob_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bb5e7c796812763(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: &mut [R<2>; 4], x3: &mut [R<1>; 3]) -> R<1> {
	let mut x4 = [[0u8; 208]; 16];
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i41ff470613f9dc09(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	let t2 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t2[j] != 0 { core::ptr::copy(((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	x5 = i73db4e1a9f328985(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
	let mut t3 = live;
	loop {
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vcneq_u32(x5[0], t4[0])]);
		t3 = R([vandq_u32(t3[0], t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t7 = t3;
		loop {
			let t8: R<1> = R([vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[0])]);
			t7 = R([vandq_u32(t7[0], t8[0])]);
			if !any(&t7) { break; }
			let t9 = splat(x7);
			let t10 = i694e1522b53c85dd(l, lid0, t7, x0, x1, x5, t9);
			let t11 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t12 = eq64(t10, (*x2)[t11]);
			x6 = R([vbslq_u32(t7[0], t12[0], x6[0])]);
			let t13: R<1> = R([vandq_u32(t7[0], live[0])]);
			let t14 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t15: R<1> = R([vmvnq_u32(x6[0])]);
		let t16: R<1> = R([vandq_u32(t3[0], t15[0])]);
		if any(&t16) {
			t6 = R([vorrq_u32(t6[0], t16[0])]);
		}
		let t17: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t6[0])]);
		if any(&t17) {
			let t18 = splat(4u32);
			let t19 = i694e1522b53c85dd(l, lid0, t17, x0, x1, x5, t18);
			let t20: R<1> = R([t19[0]]);
			(*x3)[0] = R([vbslq_u32(t17[0], t20[0], (*x3)[0][0])]);
			let t21 = splat(5u32);
			let t22 = i694e1522b53c85dd(l, lid0, t17, x0, x1, x5, t21);
			let t23: R<1> = R([t22[0]]);
			(*x3)[1] = R([vbslq_u32(t17[0], t23[0], (*x3)[1][0])]);
			let t24 = splat(6u32);
			let t25 = i694e1522b53c85dd(l, lid0, t17, x0, x1, x5, t24);
			let t26: R<1> = R([t25[0]]);
			(*x3)[2] = R([vbslq_u32(t17[0], t26[0], (*x3)[2][0])]);
			let t27 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t17[0], t27[0], res[0])]);
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		let t28: R<1> = R([vandq_u32(t3[0], live[0])]);
		let t29 = i73db4e1a9f328985(l, lid0, t28, x4.as_mut_ptr() as *const u8, 0u32);
		x5 = R([vbslq_u32(t28[0], t29[0], x5[0])]);
		t3 = R([vandq_u32(t3[0], live[0])]);
	}
	if any(&live) {
		let t30 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t30[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `seq_b`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bbb94840f076e1b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> [u8; 32] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(68usize) as *const u32).read_unaligned();
	let mut x3_0: u32 = 0;
	let mut x3_4: u32 = 0;
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut x3_16: u32 = 0;
	let mut x3_20: u32 = 0;
	let mut x3_24: u32 = 0;
	let mut x3_28: u32 = 0;
	let mut live = k;
	let mut res: [u8; 32] = [0u8; 32];
	if !any(&live) { return res; }
	let t0: u32;
	if ((x2) == (0u32)) {
		t0 = 3u32;
	} else {
		t0 = 4u32;
	}
	x3_0 = t0;
	x3_4 = x1;
	x3_8 = x2;
	x3_12 = x1;
	x3_16 = 0u32;
	let t1 = ie943971df8d11813(l, lid0, live, x0, a1.wrapping_add(x1), 0u32, 0u32);
	x3_20 = (a0.wrapping_add((t1.wrapping_add(56u32) as u64) as usize) as *const u32).read_unaligned().wrapping_add(x2);
	x3_24 = i9be79de6207788fc(l, lid0, live, x0, x1, x2, 0u32);
	x3_28 = 64u32;
	let mut t2 = [0u8; 32];
	(t2.as_mut_ptr().add(0) as *mut u32).write_unaligned(x3_0);
	(t2.as_mut_ptr().add(4) as *mut u32).write_unaligned(x3_4);
	(t2.as_mut_ptr().add(8) as *mut u32).write_unaligned(x3_8);
	(t2.as_mut_ptr().add(12) as *mut u32).write_unaligned(x3_12);
	(t2.as_mut_ptr().add(16) as *mut u32).write_unaligned(x3_16);
	(t2.as_mut_ptr().add(20) as *mut u32).write_unaligned(x3_20);
	(t2.as_mut_ptr().add(24) as *mut u32).write_unaligned(x3_24);
	(t2.as_mut_ptr().add(28) as *mut u32).write_unaligned(x3_28);
	res = (t2.as_ptr() as *const [u8; 32]).read_unaligned();
	return res;
}

/// `phase_encruns`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bd6b9983b6b9c9e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32) {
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
	let mut t11x = [0u32; 16];
	let mut t11y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t11x.as_mut_ptr().add(16 * r), t10[r]); vst1q_u32(t11y.as_mut_ptr().add(16 * r), x2[r]); }
	for j in 0..16 { t11x[j] = (t11x[j] as u32).checked_div(t11y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t11x.as_ptr().add(0))]);
	let mut t12x = [0u32; 16];
	let mut t12y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t12x.as_mut_ptr().add(16 * r), t10[r]); vst1q_u32(t12y.as_mut_ptr().add(16 * r), x2[r]); }
	for j in 0..16 { t12x[j] = (t12x[j] as u32).checked_rem(t12y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t12x.as_ptr().add(0))]);
	let t13 = ix_on(live, t0);
	let t14 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(68u64 as usize) as *const u8, t13, 192);
	let t15: R<1> = R([vaddq_u32(t14[0], x3[0])]);
	let t16 = Z1;
	let t17 = i38c7001976501ebb(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, t15, t16, t16);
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
			let t46 = core::mem::transmute::<R<1>, [u32; 16]>(t43);
			let mut t47 = [0u32; 16];
			let mut t48 = t45;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49: *const u8 = (x0b.wrapping_add(80u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(192));
				let t50 = ie943971df8d11813(l, lid0, splat(u32::MAX), t49, t46[j], 0u32, 0u32);
				t47[j] = t50;
			}
			t44 = core::mem::transmute::<[u32; 16], R<1>>(t47);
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
			let t81 = ia03328262e046c91(l, lid0, t78, x0b, x0i, t17.as_ptr() as *const u8, 0u32, t80);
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
			x13 = ia03328262e046c91(l, lid0, t83, x0b, x0i, t17.as_ptr() as *const u8, 0u32, x12);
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

/// `consolidate_place_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bff8852ccb1ac8f(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_44);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = (t2.as_ptr().wrapping_add(12usize) as *const u32).read_unaligned();
	}
	res = t4;
	return res;
}

/// `clif_col_at`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c06cd8fdc5c23b4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u64 = 0;
	let mut x15: u64 = 0;
	let mut x16: u64 = 0;
	let mut x17: u64 = 0;
	let mut x18: u64 = 0;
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
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = (x0.wrapping_add((x4 as u64) as usize) as *const u32).read_unaligned();
	x8 = x5;
	x9 = x6 as u64;
	x10 = x9.wrapping_shr(((x8 & 63u32) as u64) as u32);
	x11 = x10.wrapping_add(1u64);
	x12 = i5923df5ac12442c6(l, lid0, live, x11);
	x13 = 63u32.wrapping_sub(x12);
	x14 = 1u64;
	x15 = x14.wrapping_shl(((x13 & 63u32) as u64) as u32);
	x16 = x15.wrapping_add(18446744073709551615u64);
	x17 = x16.wrapping_shl(((x8 & 63u32) as u64) as u32);
	x18 = x9.wrapping_sub(x17);
	x19 = x8.wrapping_add(x13);
	x20 = x19.wrapping_add(18446744073709551614u64 as u32);
	x21 = x18.wrapping_shr(((x20 & 63u32) as u64) as u32) as u32;
	let t0: u32;
	if ((2u32) < (32u32)) {
		t0 = x13.wrapping_shl(2u32 as u32);
	} else {
		t0 = 0u32;
	}
	x22 = t0;
	x23 = x22.wrapping_add(x21);
	let t1: u32;
	if ((((x20) & (63u32))) < (32u32)) {
		t1 = (x14 as u32).wrapping_shl((x20 & 31u32) as u32);
	} else {
		t1 = 0u32;
	}
	x24 = t1;
	x25 = x24.wrapping_add(18446744073709551615u64 as u32);
	x26 = (x18 as u32) & x25;
	let t2: u32;
	if ((3u32) < (32u32)) {
		t2 = x23.wrapping_shl(3u32 as u32);
	} else {
		t2 = 0u32;
	}
	x27 = t2;
	x28 = x4.wrapping_add(x27);
	x29 = (x0.wrapping_add((x28.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	x30 = x4.wrapping_add(x29);
	x31 = x7;
	x32 = x26.wrapping_mul(x31);
	x33 = x30.wrapping_add(x32);
	res = x33;
	return res;
}

/// `rg_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c19617aed58d7aa(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5 = splat(4u32);
	let t6: R<1> = R([vmulq_u32(t5[0], t4[0])]);
	let t7: R<1> = R([vaddq_u32(t0[0], t6[0])]);
	let t8: R<1> = R([vmulq_u32(t5[0], t7[0])]);
	res = R([vaddq_u32(x1[0], t8[0])]);
	return res;
}

/// `i128_max`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ca1addfe31db917(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> [u8; 16] {
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	let t0 = i51f172e069326144(l, lid0, live, x0, x1);
	let t1 = i39424e0107048d74(l, lid0, live, t0, x1, x0);
	res = (t1.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `probe_open_within`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ca4e8d3e42f0a85(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> R<1> {
    let a0: u32 = (x1.wrapping_add(56usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x1.wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x1.wrapping_add(44usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(48usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x1 as *const *const u8).read_unaligned();
	let mut x2: u32 = 0;
	let mut x13: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: *const u8 = core::ptr::null();
	let mut x22: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x14, mut x16, mut x19, mut x20, mut x21, mut x23, mut x24] = [Z1; 17];
	let mut x15 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if (((x0.wrapping_add(184usize) as *const u32).read_unaligned()) == (4294967295u32)) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x2 = (x0.wrapping_add(136usize) as *const u32).read_unaligned();
	x3 = Z1;
	let mut t0 = live;
	loop {
		let t1 = splat(x2);
		let t2: R<1> = R([vcltq_u32(x3[0], t1[0])]);
		let t3 = splat(a0);
		let t4: R<1> = R([vcltq_u32(x3[0], t3[0])]);
		let t5: R<1> = R([vandq_u32(t2[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
		let mut t7: R<1> = t5;
		if any(&t6) {
			let t8 = ix_on(t6, x3);
			let t9 = ld_u8(a1 as *const u8, t8, 1);
			let t10: R<1>;
			let t11 = bits(&t6);
			if t11.count_ones() <= 2 {
				let t12 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t13 = [0u32; 16];
				let mut t14 = t11;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, t12[j]);
					t13[j] = t15;
				}
				t10 = core::mem::transmute::<[u32; 16], R<1>>(t13);
			} else {
				let t16 = splat64(x0 as usize as u64);
				t10 = i046cb95311d890c8(l, lid0, t6, t16, x3);
			}
			let t17: R<1> = R([vceqq_u32(t9[0], t10[0])]);
			t7 = R([vbslq_u32(t6[0], t17[0], t7[0])]);
		}
		t0 = R([vandq_u32(t0[0], t7[0])]);
		if !any(&t0) { break; }
		let t18 = x3;
		x3 = R([vsubq_u32(x3[0], t0[0])]);
	}
	let t19 = splat(x2);
	let t20: R<1> = R([vceqq_u32(x3[0], t19[0])]);
	let t21 = splat(if x2 < a0 { u32::MAX } else { 0 });
	let t22: R<1> = R([vandq_u32(t20[0], t21[0])]);
	let t23 = splat(if ((a1.wrapping_add((x2 as u64) as usize) as *const u8).read_unaligned() as u32) == (x0.wrapping_add(184usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
	let t24: R<1> = R([vandq_u32(t22[0], t23[0])]);
	let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
	if any(&t25) {
		x4 = splat(a2);
		let t26 = splat(a3);
		x5 = t26;
		let mut t27 = t25;
		loop {
			let t28: R<1> = R([vcltq_u32(x4[0], x5[0])]);
			t27 = R([vandq_u32(t27[0], t28[0])]);
			if !any(&t27) { break; }
			let t29: R<1> = R([vaddq_u32(x4[0], x5[0])]);
			x6 = R([vshlq_u32(t29[0], vdupq_n_s32(-1))]);
			let t30 = splat64(x0 as usize as u64);
			let t31 = splat(x2);
			let t32 = i4d0f8e1e1330d108(l, lid0, t27, t30, x1, x6, t31);
			let t33 = splat(0i32 as u32);
			let t34: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t32[0]), vreinterpretq_s32_u32(t33[0]))]);
			let t35: R<1> = R([vandq_u32(t27[0], t34[0])]);
			{
				let t36 = splat(1u32);
				let t37: R<1> = R([vaddq_u32(x6[0], t36[0])]);
				x4 = R([vbslq_u32(t35[0], t37[0], x4[0])]);
			}
			let t38: R<1> = R([vbicq_u32(t27[0], t34[0])]);
			{
				x5 = R([vbslq_u32(t38[0], x6[0], x5[0])]);
			}
		}
		x7 = x4;
		x5 = t26;
		let mut t39 = t25;
		loop {
			let t40: R<1> = R([vcltq_u32(x4[0], x5[0])]);
			t39 = R([vandq_u32(t39[0], t40[0])]);
			if !any(&t39) { break; }
			let t41: R<1> = R([vaddq_u32(x4[0], x5[0])]);
			x8 = R([vshlq_u32(t41[0], vdupq_n_s32(-1))]);
			let t42 = splat64(x0 as usize as u64);
			let t43 = splat(x2);
			let t44 = i4d0f8e1e1330d108(l, lid0, t39, t42, x1, x8, t43);
			let t45 = splat(0i32 as u32);
			let t46: R<1> = R([vcleq_s32(vreinterpretq_s32_u32(t44[0]), vreinterpretq_s32_u32(t45[0]))]);
			let t47: R<1> = R([vandq_u32(t39[0], t46[0])]);
			{
				let t48 = splat(1u32);
				let t49: R<1> = R([vaddq_u32(x8[0], t48[0])]);
				x4 = R([vbslq_u32(t47[0], t49[0], x4[0])]);
			}
			let t50: R<1> = R([vbicq_u32(t39[0], t46[0])]);
			{
				x5 = R([vbslq_u32(t50[0], x8[0], x5[0])]);
			}
		}
		x9 = x4;
		x4 = x7;
		x5 = x9;
		let mut t51 = t25;
		loop {
			let t52: R<1> = R([vcltq_u32(x4[0], x5[0])]);
			t51 = R([vandq_u32(t51[0], t52[0])]);
			if !any(&t51) { break; }
			let t53: R<1> = R([vaddq_u32(x4[0], x5[0])]);
			x10 = R([vshlq_u32(t53[0], vdupq_n_s32(-1))]);
			let t54 = splat((x0.wrapping_add(184usize) as *const u32).read_unaligned());
			let t55 = i730ff9f0933b731c(l, lid0, t51, x1, x10, t54);
			let t56 = lt64s(t55, splat64((x0.wrapping_add(192usize) as *const i64).read_unaligned() as u64));
			let t57: R<1> = R([vandq_u32(t51[0], t56[0])]);
			{
				let t58 = splat(1u32);
				let t59: R<1> = R([vaddq_u32(x10[0], t58[0])]);
				x4 = R([vbslq_u32(t57[0], t59[0], x4[0])]);
			}
			let t60: R<1> = R([vbicq_u32(t51[0], t56[0])]);
			{
				x5 = R([vbslq_u32(t60[0], x10[0], x5[0])]);
			}
		}
		x11 = x4;
		x5 = x9;
		let mut t61 = t25;
		loop {
			let t62: R<1> = R([vcltq_u32(x4[0], x5[0])]);
			t61 = R([vandq_u32(t61[0], t62[0])]);
			if !any(&t61) { break; }
			let t63: R<1> = R([vaddq_u32(x4[0], x5[0])]);
			x12 = R([vshlq_u32(t63[0], vdupq_n_s32(-1))]);
			let t64 = splat((x0.wrapping_add(184usize) as *const u32).read_unaligned());
			let t65 = i730ff9f0933b731c(l, lid0, t61, x1, x12, t64);
			let t66 = ge64s(splat64((x0.wrapping_add(200usize) as *const i64).read_unaligned() as u64), t65);
			let t67: R<1> = R([vandq_u32(t61[0], t66[0])]);
			{
				let t68 = splat(1u32);
				let t69: R<1> = R([vaddq_u32(x12[0], t68[0])]);
				x4 = R([vbslq_u32(t67[0], t69[0], x4[0])]);
			}
			let t70: R<1> = R([vbicq_u32(t61[0], t66[0])]);
			{
				x5 = R([vbslq_u32(t70[0], x12[0], x5[0])]);
			}
		}
		if any(&t25) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(0u32); }
		if any(&t25) { (x0.wrapping_add(168usize) as *mut u32).write_unaligned(x2); }
		let t71 = bits(&t25);
		if t71 != 0 {
		    let j = 31 - t71.leading_zeros() as usize;
		    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x11)[j]);
		}
		let t72 = bits(&t25);
		if t72 != 0 {
		    let j = 31 - t72.leading_zeros() as usize;
		    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x4)[j]);
		}
		let t73 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t25[0], t73[0], res[0])]);
		live = R([vbicq_u32(live[0], t25[0])]);
	}
	if any(&live) {
		x13 = 0u32;
		let t74: R<1>;
		let t75 = bits(&live);
		if t75.count_ones() <= 2 {
			let mut t76 = [0u32; 16];
			let mut t77 = t75;
			while t77 != 0 {
				let j = t77.trailing_zeros() as usize;
				t77 &= t77 - 1;
				let t78 = id58af15ebada9a13(l, lid0, splat(u32::MAX), x1);
				t76[j] = t78;
			}
			t74 = core::mem::transmute::<[u32; 16], R<1>>(t76);
		} else {
			let t79 = id58af15ebada9a13(l, lid0, live, x1);
			t74 = splat(t79);
		}
		x14 = t74;
		let mut t80 = live;
		loop {
			let t81 = splat(x13);
			let t82: R<1> = R([vcltq_u32(t81[0], x14[0])]);
			t80 = R([vandq_u32(t80[0], t82[0])]);
			if !any(&t80) { break; }
			let mut t83 = Z1;
			let t84: R<2>;
			let t85 = bits(&t80);
			if t85.count_ones() <= 2 {
				let mut t86 = [0u32; 32];
				let mut t87 = t85;
				while t87 != 0 {
					let j = t87.trailing_zeros() as usize;
					t87 &= t87 - 1;
					let t88 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), x1, x13);
					let t89: u64 = t88 as usize as u64;
					t86[j] = t89 as u32;
					t86[16 + j] = (t89 >> 32) as u32;
				}
				t84 = core::mem::transmute::<[u32; 32], R<2>>(t86);
			} else {
				let t90 = i2c591d154bbbacce(l, lid0, t80, x1, x13);
				t84 = splat64(t90 as usize as u64);
			}
			x15 = t84;
			let t91 = addrs_w(x15, t80);
			let t92 = x15 + splat64(4u64);
			let t93: [usize; 16] = core::array::from_fn(|j| t91[j].wrapping_add(4u64 as u64 as usize));
			let t94 = ldj_u32(|j| (t93[j] as *const u8) as *const u8);
			let t95 = splat(2u32);
			let t96: R<1> = R([vceqq_u32(t94[0], t95[0])]);
			let t97 = x15 + splat64(0u64);
			let t98: [usize; 16] = core::array::from_fn(|j| t91[j].wrapping_add(0u64 as u64 as usize));
			let t99 = ldj_u32(|j| (t98[j] as *const u8) as *const u8);
			let t100 = splat(x2);
			let t101: R<1> = R([vcgtq_u32(t99[0], t100[0])]);
			let t102: R<1> = R([vandq_u32(t96[0], t101[0])]);
			let t103: R<1> = R([vandq_u32(t80[0], t102[0])]);
			let mut t104: R<1> = t102;
			if any(&t103) {
				let t105: R<1>;
				let t106 = bits(&t103);
				if t106.count_ones() <= 2 {
					let t107 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
					let mut t108 = [0u32; 16];
					let mut t109 = t106;
					while t109 != 0 {
						let j = t109.trailing_zeros() as usize;
						t109 &= t109 - 1;
						let t110 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t107[16 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8, x2);
						t108[j] = t110;
					}
					t105 = core::mem::transmute::<[u32; 16], R<1>>(t108);
				} else {
					let t111 = splat(x2);
					t105 = i71630803d8011a34(l, lid0, t103, x15, t111);
				}
				let t112 = splat((x0.wrapping_add(184usize) as *const u32).read_unaligned());
				let t113: R<1> = R([vceqq_u32(t105[0], t112[0])]);
				t104 = R([vbslq_u32(t103[0], t113[0], t104[0])]);
			}
			x16 = t104;
			x17 = 0u32;
			let mut t114 = t80;
			loop {
				let t115: R<1> = R([vandq_u32(vdupq_n_u32(if x17 < x2 { u32::MAX } else { 0 }), x16[0])]);
				t114 = R([vandq_u32(t114[0], t115[0])]);
				if !any(&t114) { break; }
				let t116: R<1>;
				let t117 = bits(&t114);
				if t117.count_ones() <= 2 {
					let t118 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
					let mut t119 = [0u32; 16];
					let mut t120 = t117;
					while t120 != 0 {
						let j = t120.trailing_zeros() as usize;
						t120 &= t120 - 1;
						let t121 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t118[16 + j] as u64) << 32 | t118[j] as u64) as usize as *const u8, x17);
						t119[j] = t121;
					}
					t116 = core::mem::transmute::<[u32; 16], R<1>>(t119);
				} else {
					let t122 = splat(x17);
					t116 = i71630803d8011a34(l, lid0, t114, x15, t122);
				}
				let t123: R<1>;
				let t124 = bits(&t114);
				if t124.count_ones() <= 2 {
					let mut t125 = [0u32; 16];
					let mut t126 = t124;
					while t126 != 0 {
						let j = t126.trailing_zeros() as usize;
						t126 &= t126 - 1;
						let t127 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, x17);
						t125[j] = t127;
					}
					t123 = core::mem::transmute::<[u32; 16], R<1>>(t125);
				} else {
					let t128 = ia5c16cbc3ac1a6ed(l, lid0, t114, x0, x17);
					t123 = splat(t128);
				}
				let t129: R<1> = R([vceqq_u32(t116[0], t123[0])]);
				x16 = R([vbslq_u32(t114[0], t129[0], x16[0])]);
				let t130: R<1> = R([vandq_u32(t114[0], live[0])]);
				let t131 = x17;
				x17 = x17.wrapping_add(1u32);
			}
			let t132: R<1> = R([vmvnq_u32(x16[0])]);
			let t133: R<1> = R([vandq_u32(t80[0], t132[0])]);
			if any(&t133) {
				t83 = R([vorrq_u32(t83[0], t133[0])]);
			}
			let t134: R<1> = R([vbicq_u32(vandq_u32(t80[0], live[0]), t83[0])]);
			if any(&t134) {
				if any(&t134) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(4u32); }
				if ((x2) != (0u32)) {
					let t135 = splat64(x0 as usize as u64);
					icd2ffb5d024fa7d7(l, lid0, t134, t135, x15);
				} else {
					x18 = a4;
					let t136 = x15 - splat64((x18 as usize as i64) as u64);
					let t137: u64 = 1i64 as u64;
					let t138 = splat(t137 as u32);
					let t139 = splat((t137 >> 32) as u32);
					let (mut t140xl, mut t140xh, mut t140yl, mut t140yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
					vst1q_u32(t140xl.as_mut_ptr().add(0), t136[0]); vst1q_u32(t140xh.as_mut_ptr().add(0), t136[1]); vst1q_u32(t140yl.as_mut_ptr().add(0), t138[0]); vst1q_u32(t140yh.as_mut_ptr().add(0), t139[0]);
					for j in 0..16 { let q = (((t140xh[j] as u64) << 32 | t140xl[j] as u64) as i64).checked_div(((t140yh[j] as u64) << 32 | t140yl[j] as u64) as i64).unwrap_or(0) as u64; t140xl[j] = q as u32; t140xh[j] = (q >> 32) as u32; }
					let t141: R<1> = R([vld1q_u32(t140xl.as_ptr().add(0))]);
					let t142: R<1> = R([vld1q_u32(t140xh.as_ptr().add(0))]);
					let t143 = cat_w(t141, t142);
					x19 = R([t143[0]]);
					let t144 = splat(40u32);
					let t145: R<1> = R([vaddq_u32(x19[0], t144[0])]);
					let t146: R<1>;
					let t147 = bits(&t134);
					if t147.count_ones() <= 2 {
						let t148 = core::mem::transmute::<R<1>, [u32; 16]>(t145);
						let mut t149 = [0u32; 16];
						let mut t150 = t147;
						while t150 != 0 {
							let j = t150.trailing_zeros() as usize;
							t150 &= t150 - 1;
							let t151 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x18, t148[j], 4u32);
							t149[j] = t151;
						}
						t146 = core::mem::transmute::<[u32; 16], R<1>>(t149);
					} else {
						let t152 = splat64(x18 as usize as u64);
						t146 = i9b1c3f4b861184ea(l, lid0, t134, t152, t145, 4u32);
					}
					let t153 = bits(&t134);
					if t153 != 0 {
					    let j = 31 - t153.leading_zeros() as usize;
					    (x0.wrapping_add(172usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t146)[j]);
					}
					if any(&t134) { (x0.wrapping_add(160usize) as *mut u32).write_unaligned(0u32); }
					let t154: R<1> = R([vaddq_u32(x19[0], t144[0])]);
					let t155: R<1>;
					let t156 = bits(&t134);
					if t156.count_ones() <= 2 {
						let t157 = core::mem::transmute::<R<1>, [u32; 16]>(t154);
						let mut t158 = [0u32; 16];
						let mut t159 = t156;
						while t159 != 0 {
							let j = t159.trailing_zeros() as usize;
							t159 &= t159 - 1;
							let t160 = i6cd9c82ced3f1e84(l, lid0, splat(u32::MAX), x18, t157[j]);
							t158[j] = t160;
						}
						t155 = core::mem::transmute::<[u32; 16], R<1>>(t158);
					} else {
						let t161 = splat64(x18 as usize as u64);
						t155 = ia794f45399d118eb(l, lid0, t134, t161, t154);
					}
					let t162 = bits(&t134);
					if t162 != 0 {
					    let j = 31 - t162.leading_zeros() as usize;
					    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t155)[j]);
					}
				}
				x20 = splat((x0.wrapping_add(160usize) as *const u32).read_unaligned());
				x21 = splat((x0.wrapping_add(164usize) as *const u32).read_unaligned());
				x22 = (x0.wrapping_add(164usize) as *const u32).read_unaligned();
				let mut t163 = t134;
				loop {
					let t164: R<1> = R([vcltq_u32(x20[0], x21[0])]);
					t163 = R([vandq_u32(t163[0], t164[0])]);
					if !any(&t163) { break; }
					let t165: R<1> = R([vaddq_u32(x20[0], x21[0])]);
					x23 = R([vshlq_u32(t165[0], vdupq_n_s32(-1))]);
					let t166: R<1>;
					let t167 = bits(&t163);
					if t167.count_ones() <= 2 {
						let t168 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
						let mut t169 = [0u32; 16];
						let mut t170 = t167;
						while t170 != 0 {
							let j = t170.trailing_zeros() as usize;
							t170 &= t170 - 1;
							let t171 = i46bbd718f10b34e1(l, lid0, splat(u32::MAX), x0, t168[j]);
							t169[j] = t171;
						}
						t166 = core::mem::transmute::<[u32; 16], R<1>>(t169);
					} else {
						let t172 = splat64(x0 as usize as u64);
						t166 = i6f93f05bd9060bb2(l, lid0, t163, t172, x23);
					}
					let t173 = splat((x0.wrapping_add(184usize) as *const u32).read_unaligned());
					let t174 = i730ff9f0933b731c(l, lid0, t163, x1, t166, t173);
					let t175 = lt64s(t174, splat64((x0.wrapping_add(192usize) as *const i64).read_unaligned() as u64));
					let t176: R<1> = R([vandq_u32(t163[0], t175[0])]);
					{
						let t177 = splat(1u32);
						let t178: R<1> = R([vaddq_u32(x23[0], t177[0])]);
						x20 = R([vbslq_u32(t176[0], t178[0], x20[0])]);
					}
					let t179: R<1> = R([vbicq_u32(t163[0], t175[0])]);
					{
						x21 = R([vbslq_u32(t179[0], x23[0], x21[0])]);
					}
				}
				let t180 = bits(&t134);
				if t180 != 0 {
				    let j = 31 - t180.leading_zeros() as usize;
				    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x20)[j]);
				}
				x21 = splat(x22);
				let mut t181 = t134;
				loop {
					let t182: R<1> = R([vcltq_u32(x20[0], x21[0])]);
					t181 = R([vandq_u32(t181[0], t182[0])]);
					if !any(&t181) { break; }
					let t183: R<1> = R([vaddq_u32(x20[0], x21[0])]);
					x24 = R([vshlq_u32(t183[0], vdupq_n_s32(-1))]);
					let t184: R<1>;
					let t185 = bits(&t181);
					if t185.count_ones() <= 2 {
						let t186 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
						let mut t187 = [0u32; 16];
						let mut t188 = t185;
						while t188 != 0 {
							let j = t188.trailing_zeros() as usize;
							t188 &= t188 - 1;
							let t189 = i46bbd718f10b34e1(l, lid0, splat(u32::MAX), x0, t186[j]);
							t187[j] = t189;
						}
						t184 = core::mem::transmute::<[u32; 16], R<1>>(t187);
					} else {
						let t190 = splat64(x0 as usize as u64);
						t184 = i6f93f05bd9060bb2(l, lid0, t181, t190, x24);
					}
					let t191 = splat((x0.wrapping_add(184usize) as *const u32).read_unaligned());
					let t192 = i730ff9f0933b731c(l, lid0, t181, x1, t184, t191);
					let t193 = ge64s(splat64((x0.wrapping_add(200usize) as *const i64).read_unaligned() as u64), t192);
					let t194: R<1> = R([vandq_u32(t181[0], t193[0])]);
					{
						let t195 = splat(1u32);
						let t196: R<1> = R([vaddq_u32(x24[0], t195[0])]);
						x20 = R([vbslq_u32(t194[0], t196[0], x20[0])]);
					}
					let t197: R<1> = R([vbicq_u32(t181[0], t193[0])]);
					{
						x21 = R([vbslq_u32(t197[0], x24[0], x21[0])]);
					}
				}
				let t198 = bits(&t134);
				if t198 != 0 {
				    let j = 31 - t198.leading_zeros() as usize;
				    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x20)[j]);
				}
				let t199 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t134[0], t199[0], res[0])]);
				live = R([vbicq_u32(live[0], t134[0])]);
			}
			let t200: R<1> = R([vandq_u32(t80[0], live[0])]);
			let t201 = x13;
			x13 = x13.wrapping_add(1u32);
			t80 = R([vandq_u32(t80[0], live[0])]);
		}
		if any(&live) {
			let t202 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t202[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wave_head_window_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ca9703430803922(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x22: [R<1>; 6] = [Z1; 6];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x37: u64 = 0;
	let [mut x23, mut x24, mut x25, mut x26, mut x34, mut x35, mut x36, mut x38, mut x39, mut x42, mut x44, mut x45] = [Z1; 12];
	let [mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x40, mut x41, mut x43, mut x46, mut x47] = [Z2; 12];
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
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
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x18 = (arg2 as *const u32).read_unaligned();
		x19 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x20 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = ie9b6294900e29a40(l, lid0, live, arg1, t11, t12, 5u32, x19, 2u32, t13);
		let t15 = t14.as_ptr();
		x23 = i47b0ca5abd2b42d4(l, lid0, live, arg0, x11, x12, x13, x14, t15, x15, x16, t0, x18, x19, &mut x22);
		let t16 = splat(4294967295u32);
		let t17: R<1> = R([vceqq_u32(x23[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		{
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			x24 = x22[1];
			x25 = x22[0];
			x26 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t19 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t20 = splat(1u32);
			let t21: R<1> = R([vaddq_u32(x24[0], t20[0])]);
			let t22 = splat(8u32);
			let t23: R<1> = R([vmulq_u32(t22[0], t21[0])]);
			let t24: R<1> = R([vaddq_u32(t19[0], t23[0])]);
			let t25 = ix_on(live, t24);
			x27 = ld_u64(x16 as *const u8, t25, 1);
			let t26: R<1> = R([x27[0]]);
			let t27 = i3454b666cfa3062e(l, lid0, live, x16, x23, 1u32);
			let t28 = ix_on(live, t27);
			let t29 = ld_u32(x16 as *const u8, t28, 1);
			let t30 = sx64(t29);
			let t31: R<1> = R([t26[0]]);
			x28 = cat_w(t31, Z1) + t30;
			let t32 = shr64(x27, 32u64 as u32);
			let t33: R<1> = R([t32[0]]);
			let t34 = i3454b666cfa3062e(l, lid0, live, x16, x23, 2u32);
			let t35 = ix_on(live, t34);
			let t36 = ld_u32(x16 as *const u8, t35, 1);
			let t37 = sx64(t36);
			let t38: R<1> = R([t33[0]]);
			x29 = cat_w(t38, Z1) + t37;
			let t39 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t40 = splat(5u32);
			let t41: R<1> = R([vaddq_u32(x24[0], t40[0])]);
			let t42: R<1> = R([vmulq_u32(t22[0], t41[0])]);
			let t43: R<1> = R([vaddq_u32(t39[0], t42[0])]);
			let t44 = ix_on(live, t43);
			let t45 = ld_u64(x16 as *const u8, t44, 1);
			let t46: R<1> = R([t45[0]]);
			x30 = cat_w(lo(t46), Z1);
			let t47 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t48 = splat(2u32);
			let t49: R<1> = R([vaddq_u32(x24[0], t48[0])]);
			let t50: R<1> = R([vmulq_u32(t22[0], t49[0])]);
			let t51: R<1> = R([vaddq_u32(t47[0], t50[0])]);
			let t52 = ix_on(live, t51);
			x31 = ld_u64(x16 as *const u8, t52, 1);
			let t53 = splat64(0i64 as u64);
			x33 = t53;
			let t54 = i3454b666cfa3062e(l, lid0, live, x16, x23, 3u32);
			let t55 = ix_on(live, t54);
			let t56 = ld_u32(x16 as *const u8, t55, 1);
			x34 = i23bbc4f920737b3e(l, lid0, live, x16, t56, x24, x25);
			let t57 = Z1;
			x35 = t57;
			let t58 = i3454b666cfa3062e(l, lid0, live, x16, x23, 3u32);
			let t59 = words1(t58);
			stj_u32(live, x34, |j| (x16 as *mut u8).add(t59[j] as usize * 1));
			let t60 = ifdc3e647ce911520(l, lid0, live, x20);
			if !(t60) {
				x32 = x28;
				x33 = i5323374fd293c9c9(l, lid0, live, x16, x34, x24);
			} else {
				x36 = ie2aff8f1643826b0(l, lid0, live, x17, x16, x26, x22[2], x24);
				let t61: R<1> = R([vcneq_u32(x36[0], t16[0])]);
				let t62 = splat(if x20 == 5u32 { u32::MAX } else { 0 });
				let t63: R<1> = R([vandq_u32(t61[0], t62[0])]);
				let t64: R<1> = R([vandq_u32(live[0], t63[0])]);
				if any(&t64) {
					let t65: R<1> = R([x31[0]]);
					if1ef1f2a2a561cdc(l, lid0, t64, x17, x36, t65);
				}
				let t66: R<1> = R([vceqq_u32(x36[0], t16[0])]);
				let t67: R<1> = R([vandq_u32(live[0], t66[0])]);
				if any(&t67) {
					let t68: R<1> = R([x31[0]]);
					let t69 = i00462e36cf3f13e2(l, lid0, t67, x17, x16, x26, x22[2], x24, t68);
					x36 = R([vbslq_u32(t67[0], t69[0], x36[0])]);
				}
				let t70 = i0d81873318838a68(l, lid0, live, x17, x36, x25);
				let t71: R<1> = R([vaddq_u32(x36[0], t22[0])]);
				let t72 = i10464fd7240d0ad5(l, lid0, live, x17, 0u32);
				let t73 = splat(8u32.wrapping_mul(t72));
				let t74: R<1> = R([vaddq_u32(t71[0], t73[0])]);
				let t75 = splat(20u32);
				let t76: R<1> = R([vaddq_u32(t74[0], t75[0])]);
				let t77 = ix_on(live, t76);
				x38 = ld_u32(x17 as *const u8, t77, 1);
				x32 = x28 - x30;
				let t78: R<1> = R([x38[0]]);
				let t79 = cat_w(t78, Z1) - x32;
				let t80 = lt64s(x32, t79);
				let t81: R<1> = R([vandq_u32(live[0], t80[0])]);
				if any(&t81) {
					let t82 = iaf6cd94945876a9e(l, lid0, t81, x17, x16, x26, x36, x25, x22[2], x24);
					x38 = R([vbslq_u32(t81[0], t82[0], x38[0])]);
				}
				x39 = x34;
				let mut t83 = live;
				loop {
					let t84: R<1> = R([vcneq_u32(x39[0], t57[0])]);
					t83 = R([vandq_u32(t83[0], t84[0])]);
					if !any(&t83) { break; }
					let t85: R<2>;
					let t86 = bits(&t83);
					if t86.count_ones() <= 2 {
						let t87 = core::mem::transmute::<R<1>, [u32; 16]>(x39);
						let t88 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
						let mut t89 = [0u32; 32];
						let mut t90 = t86;
						while t90 != 0 {
							let j = t90.trailing_zeros() as usize;
							t90 &= t90 - 1;
							let t91 = i474a90082156f088(l, lid0, x16, t87[j], t88[j]);
							let t92: u64 = t91 as u64;
							t89[j] = t92 as u32;
							t89[16 + j] = (t92 >> 32) as u32;
						}
						t85 = core::mem::transmute::<[u32; 32], R<2>>(t89);
					} else {
						t85 = i5323374fd293c9c9(l, lid0, t83, x16, x39, x24);
					}
					x40 = t85;
					let t93: R<1> = R([vsubq_u32(x39[0], t20[0])]);
					let t94 = splat(4u32);
					let t95: R<1> = R([vmulq_u32(t94[0], t93[0])]);
					let t96: R<1> = R([vaddq_u32(t95[0], t48[0])]);
					let t97: R<1> = R([vmulq_u32(t94[0], t96[0])]);
					let t98 = splat(384u32);
					let t99: R<1> = R([vaddq_u32(t98[0], t97[0])]);
					let t100 = ix_on(t83, t99);
					let t101 = ld_u32(x16 as *const u8, t100, 1);
					let t102: R<1> = R([vsubq_u32(x39[0], t20[0])]);
					let t103: R<1> = R([vmulq_u32(t94[0], t102[0])]);
					let t104: R<1> = R([vaddq_u32(t103[0], t20[0])]);
					let t105: R<1> = R([vmulq_u32(t94[0], t104[0])]);
					let t106: R<1> = R([vaddq_u32(t98[0], t105[0])]);
					let t107 = ix_on(t83, t106);
					let t108 = ld_u32(x16 as *const u8, t107, 1);
					let t109 = sx64(t108);
					let t110: R<1> = R([t101[0]]);
					x41 = cat_w(t110, Z1) + t109;
					let t111: R<1>;
					let t112 = bits(&t83);
					if t112.count_ones() <= 2 {
						let t113 = core::mem::transmute::<R<1>, [u32; 16]>(x39);
						let t114 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
						let mut t115 = [0u32; 16];
						let mut t116 = t112;
						while t116 != 0 {
							let j = t116.trailing_zeros() as usize;
							t116 &= t116 - 1;
							let t117 = i980e1ba3199b9e14(l, lid0, x16, t113[j], t114[j]);
							t115[j] = t117;
						}
						t111 = core::mem::transmute::<[u32; 16], R<1>>(t115);
					} else {
						t111 = i2102b9b2a062ae0a(l, lid0, t83, x16, x39, x24);
					}
					x39 = t111;
					x42 = lt64s(x32, x31);
					let t118: R<1> = R([vmvnq_u32(x42[0])]);
					let t119: R<1> = R([vandq_u32(t83[0], t118[0])]);
					if any(&t119) {
						x43 = t53;
						let t120 = x22[2];
						let t121 = 0i32 != 0;
						let t122 = ib908f0e65f4e088b(l, lid0, t119, x17, x16, x26, x36, x25, t120, x24, t121, &mut x38, &mut x43);
						let t123: R<1>;
						let t124 = bits(&t119);
						if t124.count_ones() <= 2 {
							let t125 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
							let t126 = core::mem::transmute::<R<2>, [u32; 32]>(x40);
							let t127 = core::mem::transmute::<R<2>, [u32; 32]>(x43);
							let mut t128 = [0u32; 16];
							let mut t129 = t124;
							while t129 != 0 {
								let j = t129.trailing_zeros() as usize;
								t129 &= t129 - 1;
								let t130 = i683642ad3f58906b(l, lid0, splat(u32::MAX), t125[j], ((t126[16 + j] as u64) << 32 | t126[j] as u64) as i64, ((t127[16 + j] as u64) << 32 | t127[j] as u64) as i64);
								t128[j] = if t130 { u32::MAX } else { 0 };
							}
							t123 = core::mem::transmute::<[u32; 16], R<1>>(t128);
						} else {
							t123 = ibc9696348bf0613f(l, lid0, t119, x25, x40, x43);
						}
						x42 = R([vbslq_u32(t119[0], t123[0], x42[0])]);
						let t131: R<1> = R([vandq_u32(t119[0], x42[0])]);
						if any(&t131) {
							let t132: R<1>;
							let t133 = bits(&t131);
							if t133.count_ones() <= 2 {
								let t134 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
								let t135 = core::mem::transmute::<R<1>, [u32; 16]>(x22[2]);
								let t136 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
								let t137 = core::mem::transmute::<R<2>, [u32; 32]>(x43);
								let mut t138 = [0u32; 16];
								let mut t139 = t133;
								while t139 != 0 {
									let j = t139.trailing_zeros() as usize;
									t139 &= t139 - 1;
									let t140 = ic7eabcbec12d9eb2(l, lid0, x17, x16, t134[j], t135[j], t136[j], ((t137[16 + j] as u64) << 32 | t137[j] as u64) as i64);
									t138[j] = vgetq_lane_u32::<0>(t140[0]);
								}
								t132 = core::mem::transmute::<[u32; 16], R<1>>(t138);
							} else {
								let t141 = splat64(x17 as usize as u64);
								t132 = i673b64811a02beb8(l, lid0, t131, t141, x16, x26, x22[2], x24, x43);
							}
							x44 = t132;
							let t142: R<1> = R([vaddq_u32(x44[0], t22[0])]);
							let t143: R<1>;
							let t144 = bits(&t131);
							if t144.count_ones() <= 2 {
								let mut t145 = [0u32; 16];
								let mut t146 = t144;
								while t146 != 0 {
									let j = t146.trailing_zeros() as usize;
									t146 &= t146 - 1;
									let t147 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
									t145[j] = t147;
								}
								t143 = core::mem::transmute::<[u32; 16], R<1>>(t145);
							} else {
								let t148 = i10464fd7240d0ad5(l, lid0, t131, x17, 0u32);
								t143 = splat(t148);
							}
							let t149: R<1> = R([vaddq_u32(t143[0], t20[0])]);
							let t150: R<1> = R([vmulq_u32(t22[0], t149[0])]);
							let t151: R<1> = R([vaddq_u32(t142[0], t150[0])]);
							let t152 = ix_on(t131, t151);
							let t153 = ld_u32(x17 as *const u8, t152, 1);
							let t154: R<1> = R([t153[0]]);
							let t155 = x29 + cat_w(t154, Z1);
							x29 = R(core::array::from_fn(|r| vbslq_u32(t131[0], t155[r], x29[r])));
							iaa9e96f521ce21b4(l, lid0, t131, x17, x44);
							let t156: R<1>;
							let t157 = bits(&t131);
							if t157.count_ones() <= 2 {
								let t158 = core::mem::transmute::<R<1>, [u32; 16]>(x38);
								let mut t159 = [0u32; 16];
								let mut t160 = t157;
								while t160 != 0 {
									let j = t160.trailing_zeros() as usize;
									t160 &= t160 - 1;
									let t161: *const u8 = ((t70.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8));
									let t162 = ic52704c0f7a0921d(l, lid0, x17, t161, t158[j]);
									t159[j] = t162;
								}
								t156 = core::mem::transmute::<[u32; 16], R<1>>(t159);
							} else {
								t156 = i36b61c5ec47a852e(l, lid0, t131, x17, t70.as_ptr() as *const u8, 0u32, x38);
							}
							x38 = R([vbslq_u32(t131[0], t156[0], x38[0])]);
							let t163 = x32 - splat64(1i64 as u64);
							let t164 = x32;
							x32 = R(core::array::from_fn(|r| vbslq_u32(t131[0], t163[r], x32[r])));
						}
					}
					let t165: R<1>;
					let t166 = bits(&t83);
					if t166.count_ones() <= 2 {
						let t167 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
						let t168 = core::mem::transmute::<R<1>, [u32; 16]>(x22[2]);
						let t169 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
						let t170 = core::mem::transmute::<R<2>, [u32; 32]>(x40);
						let mut t171 = [0u32; 16];
						let mut t172 = t166;
						while t172 != 0 {
							let j = t172.trailing_zeros() as usize;
							t172 &= t172 - 1;
							let t173 = ic7eabcbec12d9eb2(l, lid0, x17, x16, t167[j], t168[j], t169[j], ((t170[16 + j] as u64) << 32 | t170[j] as u64) as i64);
							t171[j] = vgetq_lane_u32::<0>(t173[0]);
						}
						t165 = core::mem::transmute::<[u32; 16], R<1>>(t171);
					} else {
						let t174 = splat64(x17 as usize as u64);
						t165 = i673b64811a02beb8(l, lid0, t83, t174, x16, x26, x22[2], x24, x40);
					}
					x45 = t165;
					let t175: R<1> = R([vcneq_u32(x45[0], t16[0])]);
					let t176: R<1> = R([vandq_u32(x42[0], t175[0])]);
					let t177: R<1> = R([vandq_u32(t83[0], t176[0])]);
					{
						let t178: R<1> = R([x41[0]]);
						let t179: R<1> = R([vaddq_u32(x45[0], t22[0])]);
						let t180: R<1>;
						let t181 = bits(&t177);
						if t181.count_ones() <= 2 {
							let mut t182 = [0u32; 16];
							let mut t183 = t181;
							while t183 != 0 {
								let j = t183.trailing_zeros() as usize;
								t183 &= t183 - 1;
								let t184 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
								t182[j] = t184;
							}
							t180 = core::mem::transmute::<[u32; 16], R<1>>(t182);
						} else {
							let t185 = i10464fd7240d0ad5(l, lid0, t177, x17, 0u32);
							t180 = splat(t185);
						}
						let t186: R<1> = R([vaddq_u32(t180[0], t20[0])]);
						let t187: R<1> = R([vmulq_u32(t22[0], t186[0])]);
						let t188: R<1> = R([vaddq_u32(t179[0], t187[0])]);
						let t189 = words1(t188);
						stj_u32(t177, t178, |j| (x17 as *mut u8).add(t189[j] as usize * 1));
					}
					let t190: R<1> = R([vbicq_u32(t83[0], t176[0])]);
					if any(&t190) {
						let t191: R<1> = R([vandq_u32(t190[0], x42[0])]);
						if any(&t191) {
							let t192: R<1>;
							let t193 = bits(&t191);
							if t193.count_ones() <= 2 {
								let t194 = core::mem::transmute::<R<1>, [u32; 16]>(x38);
								let t195 = core::mem::transmute::<R<2>, [u32; 32]>(x40);
								let mut t196 = [0u32; 16];
								let mut t197 = t193;
								while t197 != 0 {
									let j = t197.trailing_zeros() as usize;
									t197 &= t197 - 1;
									let t198: *const u8 = ((t70.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8));
									let t199 = if61dbf92631dc002(l, lid0, splat(u32::MAX), x17, t198, t194[j], ((t195[16 + j] as u64) << 32 | t195[j] as u64) as i64);
									t196[j] = t199;
								}
								t192 = core::mem::transmute::<[u32; 16], R<1>>(t196);
							} else {
								t192 = i62dba7958b5f03f5(l, lid0, t191, x17, t70.as_ptr() as *const u8, 0u32, x38, x40);
							}
							x38 = R([vbslq_u32(t191[0], t192[0], x38[0])]);
							let t200: R<1> = R([x41[0]]);
							i352d25ff9b17a8bd(l, lid0, t191, x17, x16, x26, x22[2], x24, x40, t200);
						}
						let t201: R<1> = R([vbicq_u32(t190[0], x42[0])]);
						{
							let t202 = x29 + x41;
							x29 = R(core::array::from_fn(|r| vbslq_u32(t201[0], t202[r], x29[r])));
						}
					}
					let t203: R<1> = R([vandq_u32(t83[0], x42[0])]);
					{
						let t204 = x32 + splat64(1i64 as u64);
						let t205 = x32;
						x32 = R(core::array::from_fn(|r| vbslq_u32(t203[0], t204[r], x32[r])));
					}
					let t206: R<1> = R([vandq_u32(t83[0], live[0])]);
				}
				let t207: R<1> = R([vaddq_u32(x36[0], t22[0])]);
				let t208 = i10464fd7240d0ad5(l, lid0, live, x17, 0u32);
				let t209 = splat(8u32.wrapping_mul(t208));
				let t210: R<1> = R([vaddq_u32(t207[0], t209[0])]);
				let t211: R<1> = R([vaddq_u32(t210[0], t75[0])]);
				let t212 = words1(t211);
				stj_u32(live, x38, |j| (x17 as *mut u8).add(t212[j] as usize * 1));
				let t213 = eq64(x32, splat64(0i64 as u64));
				let t214: R<1> = R([vandq_u32(live[0], t213[0])]);
				if any(&t214) {
					let t215 = eq64(x29, splat64(0i64 as u64));
					let mut t216 = Z1;
					let t217: R<1> = R([vandq_u32(t214[0], t215[0])]);
					let t218: R<1> = R([vbicq_u32(t214[0], t215[0])]);
					{
						t216 = R([vbslq_u32(t217[0], t20[0], t216[0])]);
					}
					{
						t216 = R([vbslq_u32(t218[0], t48[0], t216[0])]);
					}
					x35 = R([vbslq_u32(t214[0], t216[0], x35[0])]);
					i9d21df7faef4d82f(l, lid0, t214, x17, x16, x26, x36, x25, x22[2], x24);
					let t219: R<1> = R([vceqq_u32(x35[0], t20[0])]);
					let t220: R<1> = R([vandq_u32(t214[0], t219[0])]);
					if any(&t220) {
						i85a1f2dfbfe58d0b(l, lid0, t220, x17, x36);
					}
					let t221: R<1> = R([vbicq_u32(t214[0], t219[0])]);
					{
						let t222: R<1> = R([vaddq_u32(x36[0], t22[0])]);
						let t223: R<1>;
						let t224 = bits(&t221);
						if t224.count_ones() <= 2 {
							let mut t225 = [0u32; 16];
							let mut t226 = t224;
							while t226 != 0 {
								let j = t226.trailing_zeros() as usize;
								t226 &= t226 - 1;
								let t227 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
								t225[j] = t227;
							}
							t223 = core::mem::transmute::<[u32; 16], R<1>>(t225);
						} else {
							let t228 = i10464fd7240d0ad5(l, lid0, t221, x17, 0u32);
							t223 = splat(t228);
						}
						let t229: R<1> = R([vmulq_u32(t22[0], t223[0])]);
						let t230: R<1> = R([vaddq_u32(t222[0], t229[0])]);
						let t231: R<1> = R([vaddq_u32(t230[0], t57[0])]);
						let t232 = words1(t231);
						stj_u32(t221, t57, |j| (x17 as *mut u8).add(t232[j] as usize * 1));
						let t233: R<1> = R([x29[0]]);
						let t234: R<1> = R([vaddq_u32(x36[0], t22[0])]);
						let t235: R<1>;
						let t236 = bits(&t221);
						if t236.count_ones() <= 2 {
							let mut t237 = [0u32; 16];
							let mut t238 = t236;
							while t238 != 0 {
								let j = t238.trailing_zeros() as usize;
								t238 &= t238 - 1;
								let t239 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
								t237[j] = t239;
							}
							t235 = core::mem::transmute::<[u32; 16], R<1>>(t237);
						} else {
							let t240 = i10464fd7240d0ad5(l, lid0, t221, x17, 0u32);
							t235 = splat(t240);
						}
						let t241: R<1> = R([vmulq_u32(t22[0], t235[0])]);
						let t242: R<1> = R([vaddq_u32(t234[0], t241[0])]);
						let t243 = splat(4u32);
						let t244: R<1> = R([vaddq_u32(t242[0], t243[0])]);
						let t245 = words1(t244);
						stj_u32(t221, t233, |j| (x17 as *mut u8).add(t245[j] as usize * 1));
					}
				}
				let t246: R<1> = R([vbicq_u32(live[0], t213[0])]);
				if any(&t246) {
					x46 = t53;
					x47 = t53;
					let t247 = x22[2];
					let t248 = 1i32 != 0;
					let t249 = ib908f0e65f4e088b(l, lid0, t246, x17, x16, x26, x36, x25, t247, x24, t248, &mut x38, &mut x46);
					let t250 = x22[2];
					let t251 = 0i32 != 0;
					let t252 = ib908f0e65f4e088b(l, lid0, t246, x17, x16, x26, x36, x25, t250, x24, t251, &mut x38, &mut x47);
					x33 = R(core::array::from_fn(|r| vbslq_u32(t246[0], x46[r], x33[r])));
					let t253: R<1> = R([vaddq_u32(x36[0], t22[0])]);
					let t254: R<1>;
					let t255 = bits(&t246);
					if t255.count_ones() <= 2 {
						let mut t256 = [0u32; 16];
						let mut t257 = t255;
						while t257 != 0 {
							let j = t257.trailing_zeros() as usize;
							t257 &= t257 - 1;
							let t258 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
							t256[j] = t258;
						}
						t254 = core::mem::transmute::<[u32; 16], R<1>>(t256);
					} else {
						let t259 = i10464fd7240d0ad5(l, lid0, t246, x17, 0u32);
						t254 = splat(t259);
					}
					let t260: R<1> = R([vmulq_u32(t22[0], t254[0])]);
					let t261: R<1> = R([vaddq_u32(t253[0], t260[0])]);
					let t262: R<1> = R([vaddq_u32(t261[0], t75[0])]);
					let t263 = words1(t262);
					stj_u32(t246, x38, |j| (x17 as *mut u8).add(t263[j] as usize * 1));
					let t264: R<1> = R([x32[0]]);
					let t265: R<1> = R([vaddq_u32(x36[0], t22[0])]);
					let t266: R<1>;
					let t267 = bits(&t246);
					if t267.count_ones() <= 2 {
						let mut t268 = [0u32; 16];
						let mut t269 = t267;
						while t269 != 0 {
							let j = t269.trailing_zeros() as usize;
							t269 &= t269 - 1;
							let t270 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
							t268[j] = t270;
						}
						t266 = core::mem::transmute::<[u32; 16], R<1>>(t268);
					} else {
						let t271 = i10464fd7240d0ad5(l, lid0, t246, x17, 0u32);
						t266 = splat(t271);
					}
					let t272: R<1> = R([vmulq_u32(t22[0], t266[0])]);
					let t273: R<1> = R([vaddq_u32(t265[0], t272[0])]);
					let t274: R<1> = R([vaddq_u32(t273[0], t57[0])]);
					let t275 = words1(t274);
					stj_u32(t246, t264, |j| (x17 as *mut u8).add(t275[j] as usize * 1));
					let t276: R<1> = R([x29[0]]);
					let t277: R<1> = R([vaddq_u32(x36[0], t22[0])]);
					let t278: R<1>;
					let t279 = bits(&t246);
					if t279.count_ones() <= 2 {
						let mut t280 = [0u32; 16];
						let mut t281 = t279;
						while t281 != 0 {
							let j = t281.trailing_zeros() as usize;
							t281 &= t281 - 1;
							let t282 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
							t280[j] = t282;
						}
						t278 = core::mem::transmute::<[u32; 16], R<1>>(t280);
					} else {
						let t283 = i10464fd7240d0ad5(l, lid0, t246, x17, 0u32);
						t278 = splat(t283);
					}
					let t284: R<1> = R([vmulq_u32(t22[0], t278[0])]);
					let t285: R<1> = R([vaddq_u32(t277[0], t284[0])]);
					let t286 = splat(4u32);
					let t287: R<1> = R([vaddq_u32(t285[0], t286[0])]);
					let t288 = words1(t287);
					stj_u32(t246, t276, |j| (x17 as *mut u8).add(t288[j] as usize * 1));
					let t289: R<1> = R([vaddq_u32(x36[0], t22[0])]);
					let t290: R<1>;
					let t291 = bits(&t246);
					if t291.count_ones() <= 2 {
						let mut t292 = [0u32; 16];
						let mut t293 = t291;
						while t293 != 0 {
							let j = t293.trailing_zeros() as usize;
							t293 &= t293 - 1;
							let t294 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
							t292[j] = t294;
						}
						t290 = core::mem::transmute::<[u32; 16], R<1>>(t292);
					} else {
						let t295 = i10464fd7240d0ad5(l, lid0, t246, x17, 0u32);
						t290 = splat(t295);
					}
					let t296: R<1> = R([vmulq_u32(t22[0], t290[0])]);
					let t297: R<1> = R([vaddq_u32(t289[0], t296[0])]);
					let t298 = splat(32u32);
					let t299: R<1> = R([vaddq_u32(t297[0], t298[0])]);
					let t300 = words1(t299);
					stj_u64(t246, x33, |j| (x17 as *mut u8).add(t300[j] as usize * 1));
					let t301: R<1> = R([vaddq_u32(x36[0], t22[0])]);
					let t302: R<1>;
					let t303 = bits(&t246);
					if t303.count_ones() <= 2 {
						let mut t304 = [0u32; 16];
						let mut t305 = t303;
						while t305 != 0 {
							let j = t305.trailing_zeros() as usize;
							t305 &= t305 - 1;
							let t306 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
							t304[j] = t306;
						}
						t302 = core::mem::transmute::<[u32; 16], R<1>>(t304);
					} else {
						let t307 = i10464fd7240d0ad5(l, lid0, t246, x17, 0u32);
						t302 = splat(t307);
					}
					let t308: R<1> = R([vmulq_u32(t22[0], t302[0])]);
					let t309: R<1> = R([vaddq_u32(t301[0], t308[0])]);
					let t310 = splat(40u32);
					let t311: R<1> = R([vaddq_u32(t309[0], t310[0])]);
					let t312 = words1(t311);
					stj_u64(t246, x47, |j| (x17 as *mut u8).add(t312[j] as usize * 1));
					let t313: R<1> = R([vaddq_u32(x36[0], t22[0])]);
					let t314: R<1>;
					let t315 = bits(&t246);
					if t315.count_ones() <= 2 {
						let mut t316 = [0u32; 16];
						let mut t317 = t315;
						while t317 != 0 {
							let j = t317.trailing_zeros() as usize;
							t317 &= t317 - 1;
							let t318 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
							t316[j] = t318;
						}
						t314 = core::mem::transmute::<[u32; 16], R<1>>(t316);
					} else {
						let t319 = i10464fd7240d0ad5(l, lid0, t246, x17, 0u32);
						t314 = splat(t319);
					}
					let t320: R<1> = R([vmulq_u32(t22[0], t314[0])]);
					let t321: R<1> = R([vaddq_u32(t313[0], t320[0])]);
					let t322 = splat(24u32);
					let t323: R<1> = R([vaddq_u32(t321[0], t322[0])]);
					let t324 = ix_on(t246, t323);
					let t325 = ld_u32(x17 as *const u8, t324, 1);
					let t326: R<1> = R([vorrq_u32(t325[0], t20[0])]);
					let t327: R<1> = R([vaddq_u32(x36[0], t22[0])]);
					let t328: R<1>;
					let t329 = bits(&t246);
					if t329.count_ones() <= 2 {
						let mut t330 = [0u32; 16];
						let mut t331 = t329;
						while t331 != 0 {
							let j = t331.trailing_zeros() as usize;
							t331 &= t331 - 1;
							let t332 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
							t330[j] = t332;
						}
						t328 = core::mem::transmute::<[u32; 16], R<1>>(t330);
					} else {
						let t333 = i10464fd7240d0ad5(l, lid0, t246, x17, 0u32);
						t328 = splat(t333);
					}
					let t334: R<1> = R([vmulq_u32(t22[0], t328[0])]);
					let t335: R<1> = R([vaddq_u32(t327[0], t334[0])]);
					let t336: R<1> = R([vaddq_u32(t335[0], t322[0])]);
					let t337 = words1(t336);
					stj_u32(t246, t326, |j| (x17 as *mut u8).add(t337[j] as usize * 1));
				}
			}
			let t338: R<1> = R([x32[0]]);
			let t339: R<1> = R([x29[0]]);
			let t340: R<1> = R([t339[0]]);
			let t341 = shl64(cat_w(t340, Z1), 32u64 as u32);
			let t342: R<1> = R([t338[0]]);
			let t343 = cat_w(t342, Z1) | t341;
			let t344 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t345 = splat(6u32);
			let t346: R<1> = R([vaddq_u32(x24[0], t345[0])]);
			let t347: R<1> = R([vmulq_u32(t22[0], t346[0])]);
			let t348: R<1> = R([vaddq_u32(t344[0], t347[0])]);
			let t349 = words1(t348);
			stj_u64(live, t343, |j| (x16 as *mut u8).add(t349[j] as usize * 1));
			let t350 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t351 = splat(7u32);
			let t352: R<1> = R([vaddq_u32(x24[0], t351[0])]);
			let t353: R<1> = R([vmulq_u32(t22[0], t352[0])]);
			let t354: R<1> = R([vaddq_u32(t350[0], t353[0])]);
			let t355 = words1(t354);
			stj_u64(live, x33, |j| (x16 as *mut u8).add(t355[j] as usize * 1));
			let t356 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t357: R<1> = R([vaddq_u32(x24[0], t22[0])]);
			let t358: R<1> = R([vmulq_u32(t22[0], t357[0])]);
			let t359: R<1> = R([vaddq_u32(t356[0], t358[0])]);
			let t360 = cat_w(lo(x35), Z1);
			let t361 = words1(t359);
			stj_u64(live, t360, |j| (x16 as *mut u8).add(t361[j] as usize * 1));
		}
	}
}

/// `fx_rounds_own`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5cc621eeec140c84(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ie1eeaa6b4dd15968(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2 = iota(x1i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t3, 56);
	let t5 = Z1;
	let t6: R<1> = R([vcneq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(t1[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	let mut t9: R<1> = t7;
	if any(&t8) {
		let t10 = ix_on(t8, t2);
		let t11 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t10, 56);
		let t12 = splat(8u32);
		let t13: R<1> = R([vmulq_u32(t11[0], t12[0])]);
		let t14: R<1> = R([vaddq_u32(t13[0], x3[0])]);
		let t15: R<1>;
		let t16 = bits(&t8);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t18 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
			let mut t19 = [0u32; 16];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), ((t17[16 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
				t19[j] = if t21 { u32::MAX } else { 0 };
			}
			t15 = core::mem::transmute::<[u32; 16], R<1>>(t19);
		} else {
			t15 = i34384edc517d1117(l, lid0, t8, x0, t14);
		}
		t9 = R([vbslq_u32(t8[0], t15[0], t9[0])]);
	}
	let mut t22 = Z1;
	let t23: R<1> = R([vandq_u32(live[0], t9[0])]);
	let t24: R<1> = R([vbicq_u32(live[0], t9[0])]);
	{
		t22 = R([vbslq_u32(t23[0], x3[0], t22[0])]);
	}
	{
		t22 = R([vbslq_u32(t24[0], t0[0], t22[0])]);
	}
	res = t22;
	return res;
}

/// `ukl_ctz64`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5cdd584c9bcaa26f(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (0u64)) {
		t0 = 64u32;
	} else {
		t0 = 63u32.wrapping_sub((((x0 & 0u64.wrapping_sub(x0)) as u64).leading_zeros() as u64) as u32);
	}
	res = t0;
	return res;
}

/// `clif_f16_slot`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5cec7ee857b7521b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 31], x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i5f77f6d797fbcc68(l, lid0, live, x0, &mut (*x1), 0u32, x2);
	return res;
}

/// `hp_up_near`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5cfa47ceb118f54b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, mut x2: u32) {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	't0: loop {
		if !(x2.checked_div(2u32).unwrap_or(0) > 0u32) { break; }
		x3 = 2u32.wrapping_mul(x2.checked_div(2u32).unwrap_or(0).wrapping_sub(1u32).checked_div(2u32).unwrap_or(0));
		let t1: i64 = (x0.wrapping_add((a1.wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const i64).read_unaligned();
		let t2: i64 = (x0.wrapping_add((a1.wrapping_add(8u32.wrapping_mul(x3)) as u64) as usize) as *const i64).read_unaligned();
		let t3 = i683642ad3f58906b(l, lid0, live, a0, t1, t2);
		if !(t3) {
			break 't0;
		}
		i0fddecb4ff05f357(l, lid0, live, x0, x1, x2, x3);
		x2 = x3;
	}
}

