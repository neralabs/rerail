//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `runs_index`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff6918dd667735a9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) {
	let mut x9: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x12, mut x14, mut x16, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25] = [Z1; 14];
	let [mut x3, mut x4, mut x11, mut x15, mut x17, mut x20, mut x23] = [Z2; 7];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i506db4f56735f035(l, lid0, live, x0, x1);
	::rerail_ukl_lanes::lib_ukl::ukl_share_fence(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)));
	x4 = i57147dbb4485bbdb(l, lid0, live, x0);
	let t0 = addrs_w(x4, live);
	let t1 = x0 + splat64(632u64);
	x5 = lda_u32(t1, live);
	let t2: R<1> = R([x3[0]]);
	x6 = R([vandq_u32(t2[0], x5[0])]);
	x7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	let mut t3 = live;
	let mut t4 = Z1;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t3 = R([vandq_u32(vbicq_u32(t3[0], t4[0]), t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		let t7: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
		let t8: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
		let t9 = cat_w(t7, t8);
		let t10 = x4 + t9;
		x8 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t3)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t10)))));
		let t11 = Z1;
		let t12: R<1> = R([vceqq_u32(x8[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(t3[0], t12[0])]);
		if any(&t13) {
			let t14: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
			let t15: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
			let t16 = cat_w(t14, t15);
			let t17 = x4 + t16;
			let t18 = splat(1u32);
			let t19: R<1> = R([vaddq_u32(x1[0], t18[0])]);
			let t20 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_cas(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t13)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t17)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(0u32), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t19)))));
			x8 = R([vbslq_u32(t13[0], t20[0], x8[0])]);
			let t21: R<1> = R([vceqq_u32(x8[0], t11[0])]);
			let t22: R<1> = R([vandq_u32(t13[0], t21[0])]);
			if any(&t22) {
				let t23 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x7 = R([vbslq_u32(t22[0], t23[0], x7[0])]);
				t4 = R([vorrq_u32(t4[0], t22[0])]);
			}
			let t24: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t13[0], live[0]), t4[0]), t6[0])]);
			if any(&t24) {
				let t25 = splat(4294967295u32);
				let t26: R<1> = R([vceqq_u32(x8[0], t25[0])]);
				let t27: R<1> = R([vandq_u32(t24[0], t26[0])]);
				if any(&t27) {
					t6 = R([vorrq_u32(t6[0], t27[0])]);
				}
			}
		}
		let t28: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t3[0], live[0]), t4[0]), t6[0])]);
		if any(&t28) {
			::rerail_ukl_lanes::lib_ukl::ukl_share_fence(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t28)));
			let t29 = splat(1u32);
			let t30: R<1> = R([vsubq_u32(x8[0], t29[0])]);
			let t31: R<1>;
			let t32 = bits(&t28);
			if t32.count_ones() <= 2 {
				let t33 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t34 = core::mem::transmute::<R<1>, [u32; 16]>(t30);
				let t35 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t36 = [0u32; 16];
				let mut t37 = t32;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38 = i796fff9e652aac03(l, lid0, splat(u32::MAX), ((t33[16 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8, t34[j], t35[j]);
					t36[j] = if t38 { u32::MAX } else { 0 };
				}
				t31 = core::mem::transmute::<[u32; 16], R<1>>(t36);
			} else {
				t31 = i7fa74f03bba4ffd6(l, lid0, t28, x0, t30, x1);
			}
			let t39: R<1> = R([vandq_u32(t28[0], t31[0])]);
			if any(&t39) {
				t4 = R([vorrq_u32(t4[0], t39[0])]);
			}
			let t40: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t28[0], live[0]), t4[0]), t6[0])]);
			if any(&t40) {
				let t41: R<1> = R([vaddq_u32(x6[0], t29[0])]);
				let t42: R<1> = R([vandq_u32(t41[0], x5[0])]);
				x6 = R([vbslq_u32(t40[0], t42[0], x6[0])]);
			}
		}
		let t43: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t4[0])]);
	}
	let t44 = x0 + splat64(608u64);
	let t45 = lda_u64(t44, live);
	let t46 = splat(4u32);
	let t47: R<1> = R([vmulq_u32(t46[0], x1[0])]);
	let t48: R<1> = R([t47[0]]);
	let t49 = t45 + cat_w(t48, Z1);
	let t50 = x0 + t49;
	sta_u32(t50, live, x6);
	let t51: R<1> = R([vandq_u32(live[0], x7[0])]);
	if any(&t51) {
		x9 = 0u32;
		let t52: R<1>;
		let t53 = bits(&t51);
		if t53.count_ones() <= 2 {
			let t54 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t55 = [0u32; 16];
			let mut t56 = t53;
			while t56 != 0 {
				let j = t56.trailing_zeros() as usize;
				t56 &= t56 - 1;
				let t57 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t54[16 + j] as u64) << 32 | t54[j] as u64) as usize as *const u8);
				t55[j] = t57;
			}
			t52 = core::mem::transmute::<[u32; 16], R<1>>(t55);
		} else {
			t52 = i6cd760f636978dbc(l, lid0, t51, x0);
		}
		x10 = t52;
		let mut t58 = t51;
		loop {
			let t59 = splat(x9);
			let t60: R<1> = R([vcltq_u32(t59[0], x10[0])]);
			t58 = R([vandq_u32(t58[0], t60[0])]);
			if !any(&t58) { break; }
			let mut t61 = Z1;
			let t62 = x0 + splat64(648u32.wrapping_add(8u32.wrapping_mul(x9)) as u64);
			x11 = lda_u64(t62, t58);
			let t63 = eq64(x11, splat64(0u64));
			let t64: R<1> = R([vandq_u32(t58[0], t63[0])]);
			if any(&t64) {
				t61 = R([vorrq_u32(t61[0], t64[0])]);
			}
			let t65: R<1> = R([vbicq_u32(vandq_u32(t58[0], live[0]), t61[0])]);
			if any(&t65) {
				let t66 = x0 + x11;
				let t67: R<2>;
				let t68 = bits(&t65);
				if t68.count_ones() <= 2 {
					let t69 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
					let t70 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut t71 = [0u32; 32];
					let mut t72 = t68;
					while t72 != 0 {
						let j = t72.trailing_zeros() as usize;
						t72 &= t72 - 1;
						let t73 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t69[16 + j] as u64) << 32 | t69[j] as u64) as usize as *const u8, t70[j], x9);
						let t74: u64 = t73 as u64;
						t71[j] = t74 as u32;
						t71[16 + j] = (t74 >> 32) as u32;
					}
					t67 = core::mem::transmute::<[u32; 32], R<2>>(t71);
				} else {
					let t75 = splat(x9);
					t67 = ida10d64194e4ab8c(l, lid0, t65, x0, x1, t75);
				}
				let t76: R<1>;
				let t77 = bits(&t65);
				if t77.count_ones() <= 2 {
					let t78 = core::mem::transmute::<R<2>, [u32; 32]>(t67);
					let t79 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t80 = [0u32; 16];
					let mut t81 = t77;
					while t81 != 0 {
						let j = t81.trailing_zeros() as usize;
						t81 &= t81 - 1;
						let t82 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t78[16 + j] as u64) << 32 | t78[j] as u64) as i64, t79[j]);
						t80[j] = t82;
					}
					t76 = core::mem::transmute::<[u32; 16], R<1>>(t80);
				} else {
					t76 = i3e5aa0d5c66006d2(l, lid0, t65, t67, x5);
				}
				let t83: R<1> = R([vshlq_n_u32::<2>(t76[0])]);
				let t84: R<1> = R([vshrq_n_u32::<30>(t76[0])]);
				let t85 = cat_w(t83, t84);
				let t86 = t66 + t85;
				let t87 = splat(1u32);
				let t88: R<1> = R([vaddq_u32(x1[0], t87[0])]);
				x12 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_exchange(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t65)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t86)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t88)))));
				let t89: R<2>;
				let t90 = bits(&t65);
				if t90.count_ones() <= 2 {
					let t91 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
					let t92 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t93 = [0u32; 32];
					let mut t94 = t90;
					while t94 != 0 {
						let j = t94.trailing_zeros() as usize;
						t94 &= t94 - 1;
						let t95 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t91[16 + j] as u64) << 32 | t91[j] as u64, t92[j]);
						let t96: u64 = t95;
						t93[j] = t96 as u32;
						t93[16 + j] = (t96 >> 32) as u32;
					}
					t89 = core::mem::transmute::<[u32; 32], R<2>>(t93);
				} else {
					t89 = ib078bf246a262a09(l, lid0, t65, x11, x5);
				}
				let t97: R<1> = R([vmulq_u32(t46[0], x1[0])]);
				let t98: R<1> = R([t97[0]]);
				let t99 = t89 + cat_w(t98, Z1);
				let t100 = x0 + t99;
				sta_u32(t100, t65, x12);
			}
			let t101: R<1> = R([vandq_u32(t58[0], live[0])]);
			let t102 = x9;
			x9 = x9.wrapping_add(1u32);
		}
	}
	let t103 = splat(0i32 as u32);
	let t104: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x2[0]), vreinterpretq_s32_u32(t103[0]))]);
	let t105: R<1> = R([vandq_u32(t104[0], live[0])]);
	if any(&t105) {
		x13 = 0u32;
		x14 = i6cd760f636978dbc(l, lid0, live, x0);
		let mut t106 = live;
		loop {
			let t107 = splat(x13);
			let t108: R<1> = R([vcltq_u32(t107[0], x14[0])]);
			t106 = R([vandq_u32(t106[0], t108[0])]);
			if !any(&t106) { break; }
			let t109: R<2>;
			let t110 = bits(&t106);
			if t110.count_ones() <= 2 {
				let t111 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let t112 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t113 = [0u32; 32];
				let mut t114 = t110;
				while t114 != 0 {
					let j = t114.trailing_zeros() as usize;
					t114 &= t114 - 1;
					let t115 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t111[16 + j] as u64) << 32 | t111[j] as u64) as usize as *const u8, t112[j], x13);
					let t116: u64 = t115 as u64;
					t113[j] = t116 as u32;
					t113[16 + j] = (t116 >> 32) as u32;
				}
				t109 = core::mem::transmute::<[u32; 32], R<2>>(t113);
			} else {
				let t117 = splat(x13);
				t109 = ida10d64194e4ab8c(l, lid0, t106, x0, x1, t117);
			}
			x15 = t109;
			let t118 = x0 + splat64(376u32.wrapping_add(x13) as u64);
			let t119 = lda_u8(t118, t106);
			let t120 = splat(1u32);
			x16 = R([vceqq_u32(t119[0], t120[0])]);
			x17 = x15 ^ splat64(9223372036854775808u64);
			let mut t121 = Z1;
			let t122: R<1> = R([vandq_u32(t106[0], x16[0])]);
			let t123: R<1> = R([vbicq_u32(t106[0], x16[0])]);
			{
				let t124: R<1> = R([x17[0]]);
				t121 = R([vbslq_u32(t122[0], t124[0], t121[0])]);
			}
			{
				let t125: R<1> = R([x15[0]]);
				let t126 = splat(2147483648u32);
				let t127: R<1> = R([veorq_u32(t125[0], t126[0])]);
				t121 = R([vbslq_u32(t123[0], t127[0], t121[0])]);
			}
			x18 = t121;
			let mut t128 = Z1;
			let t129: R<1> = R([vandq_u32(t106[0], x16[0])]);
			let t130: R<1> = R([vbicq_u32(t106[0], x16[0])]);
			{
				let t131 = shr64(x17, 32u64 as u32);
				let t132: R<1> = R([t131[0]]);
				t128 = R([vbslq_u32(t129[0], t132[0], t128[0])]);
			}
			{
				let t133 = Z1;
				t128 = R([vbslq_u32(t130[0], t133[0], t128[0])]);
			}
			x19 = t128;
			let t134 = x0 + splat64(776u64);
			x20 = t134 + splat64(16u32.wrapping_mul(x13) as u64);
			let t135 = addrs_w(x20, t106);
			let t136 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t106)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(x20)))));
			let t137: R<1> = R([vcltq_u32(x18[0], t136[0])]);
			let t138: R<1> = R([vandq_u32(t106[0], t137[0])]);
			{
				let t139 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_min(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t138)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(x20)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x18)))));
			}
			let t140 = x20 + splat64(1u64.wrapping_mul(4u64));
			let t141: [usize; 16] = core::array::from_fn(|j| t135[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
			let t142 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t106)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t140)))));
			let t143: R<1> = R([vcgtq_u32(x18[0], t142[0])]);
			let t144: R<1> = R([vandq_u32(t106[0], t143[0])]);
			{
				let t145 = x20 + splat64(1u64.wrapping_mul(4u64));
				let t146: [usize; 16] = core::array::from_fn(|j| t135[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
				let t147 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_max(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t144)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t145)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x18)))));
			}
			let t148 = x20 + splat64(2u64.wrapping_mul(4u64));
			let t149: [usize; 16] = core::array::from_fn(|j| t135[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
			let t150 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t106)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t148)))));
			let t151: R<1> = R([vcltq_u32(x19[0], t150[0])]);
			let t152: R<1> = R([vandq_u32(t106[0], t151[0])]);
			{
				let t153 = x20 + splat64(2u64.wrapping_mul(4u64));
				let t154: [usize; 16] = core::array::from_fn(|j| t135[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
				let t155 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_min(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t152)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t153)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x19)))));
			}
			let t156 = x20 + splat64(3u64.wrapping_mul(4u64));
			let t157: [usize; 16] = core::array::from_fn(|j| t135[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
			let t158 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t106)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t156)))));
			let t159: R<1> = R([vcgtq_u32(x19[0], t158[0])]);
			let t160: R<1> = R([vandq_u32(t106[0], t159[0])]);
			{
				let t161 = x20 + splat64(3u64.wrapping_mul(4u64));
				let t162: [usize; 16] = core::array::from_fn(|j| t135[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
				let t163 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_max(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t160)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t161)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x19)))));
			}
			let t164: R<1> = R([vandq_u32(t106[0], live[0])]);
			let t165 = x13;
			x13 = x13.wrapping_add(1u32);
		}
	}
	let t166 = if3dd915c981a8c52(l, lid0, live, x0);
	let t167: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
	let t168: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
	let t169 = cat_w(t167, t168);
	let t170 = t166 + t169;
	x21 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t170)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x2)))));
	let t171: R<1> = R([vceqq_u32(x21[0], t103[0])]);
	let t172: R<1> = R([vcneq_u32(x2[0], t103[0])]);
	let t173: R<1> = R([vandq_u32(t171[0], t172[0])]);
	let mut t174 = Z1;
	let t175: R<1> = R([vandq_u32(live[0], t173[0])]);
	let t176: R<1> = R([vbicq_u32(live[0], t173[0])]);
	{
		let t177 = splat(1i32 as u32);
		t174 = R([vbslq_u32(t175[0], t177[0], t174[0])]);
	}
	{
		t174 = R([vbslq_u32(t176[0], t103[0], t174[0])]);
	}
	let t178: R<1> = R([vcneq_u32(x21[0], t103[0])]);
	let t179: R<1> = R([vaddq_u32(x21[0], x2[0])]);
	let t180: R<1> = R([vceqq_u32(t179[0], t103[0])]);
	let t181: R<1> = R([vandq_u32(t178[0], t180[0])]);
	let mut t182 = Z1;
	let t183: R<1> = R([vandq_u32(live[0], t181[0])]);
	let t184: R<1> = R([vbicq_u32(live[0], t181[0])]);
	{
		let t185 = splat(1i32 as u32);
		t182 = R([vbslq_u32(t183[0], t185[0], t182[0])]);
	}
	{
		t182 = R([vbslq_u32(t184[0], t103[0], t182[0])]);
	}
	x22 = R([vsubq_u32(t174[0], t182[0])]);
	let t186: R<1> = R([vcneq_u32(x22[0], t103[0])]);
	let t187: R<1> = R([vandq_u32(live[0], t186[0])]);
	{
		let t188 = x0 + splat64(644u64);
		let t189 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t187)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t188)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x22)))));
	}
	let t190 = sx64(x2);
	x23 = x3 * t190;
	let t191 = x0 + splat64(636u64);
	let t192: R<1> = R([x23[0]]);
	x24 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t191)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t192)))));
	let t193: R<1> = R([x23[0]]);
	let t194: R<1> = R([vaddq_u32(x24[0], t193[0])]);
	let t195: R<1> = R([vcltq_u32(t194[0], x24[0])]);
	let mut t196 = Z1;
	let t197: R<1> = R([vandq_u32(live[0], t195[0])]);
	let t198: R<1> = R([vbicq_u32(live[0], t195[0])]);
	{
		let t199 = splat(1u32);
		t196 = R([vbslq_u32(t197[0], t199[0], t196[0])]);
	}
	{
		let t200 = Z1;
		t196 = R([vbslq_u32(t198[0], t200[0], t196[0])]);
	}
	x25 = t196;
	let t201 = x0 + splat64(640u64);
	let t202 = shr64(x23, 32u64 as u32);
	let t203: R<1> = R([t202[0]]);
	let t204: R<1> = R([vaddq_u32(t203[0], x25[0])]);
	let t205 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of64::<usize, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t201)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t204)))));
}

/// `consolidate_encwords_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffb64e946b7a45a8(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
		let t12 = i7fb54eae4240f8ad(l, lid0, live, t0.as_ptr(), arg1, arg2, 1i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = i9f1df5d194b99a0f(l, lid0, live, t13, t16);
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t19 = iea67eccbc5506dda(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t20 = i9c84a482678b7404(l, lid0, live, t18, t12.as_ptr() as *const u8, 0u32, t19);
		let t21 = i01dafae6215df449(l, lid0, live, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x35, t20.as_ptr() as *const u8, 0u32);
		i28bbcd9b0a7d0e59(l, lid0, live, t21.as_ptr() as *const u8, 0u32, x35, x32);
	}
}

/// `consolidate_open_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffc0dea497817942(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `text_utf8`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffd6f69c934f0972(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1b: *const u8, x1i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1: R<1> = R([vcltq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = iota(x1i);
		let t4 = words1(t3);
		stj_u32(t2, x0, |j| (x1b as *mut u8).add(t4[j] as usize * 40));
		let t5 = splat(1u32);
		res = R([vbslq_u32(t2[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t6 = splat(2048u32);
		let t7: R<1> = R([vcltq_u32(x0[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
		if any(&t8) {
			let t9: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
			let t10 = splat(192u32);
			let t11: R<1> = R([vorrq_u32(t10[0], t9[0])]);
			let t12 = splat(63u32);
			let t13: R<1> = R([vandq_u32(x0[0], t12[0])]);
			let t14: R<1> = R([vorrq_u32(t0[0], t13[0])]);
			let t15: R<1> = R([vshlq_u32(t14[0], vdupq_n_s32((8u32 & 31) as i32))]);
			let t16: R<1> = R([vorrq_u32(t11[0], t15[0])]);
			let t17 = iota(x1i);
			let t18 = words1(t17);
			stj_u32(t8, t16, |j| (x1b as *mut u8).add(t18[j] as usize * 40));
			let t19 = splat(2u32);
			res = R([vbslq_u32(t8[0], t19[0], res[0])]);
			live = R([vbicq_u32(live[0], t8[0])]);
		}
		if any(&live) {
			let t20 = splat(65536u32);
			let t21: R<1> = R([vcltq_u32(x0[0], t20[0])]);
			let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
			if any(&t22) {
				let t23: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
				let t24 = splat(224u32);
				let t25: R<1> = R([vorrq_u32(t24[0], t23[0])]);
				let t26: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
				let t27 = splat(63u32);
				let t28: R<1> = R([vandq_u32(t26[0], t27[0])]);
				let t29: R<1> = R([vorrq_u32(t0[0], t28[0])]);
				let t30: R<1> = R([vshlq_u32(t29[0], vdupq_n_s32((8u32 & 31) as i32))]);
				let t31: R<1> = R([vorrq_u32(t25[0], t30[0])]);
				let t32: R<1> = R([vandq_u32(x0[0], t27[0])]);
				let t33: R<1> = R([vorrq_u32(t0[0], t32[0])]);
				let t34: R<1> = R([vshlq_u32(t33[0], vdupq_n_s32((16u32 & 31) as i32))]);
				let t35: R<1> = R([vorrq_u32(t31[0], t34[0])]);
				let t36 = iota(x1i);
				let t37 = words1(t36);
				stj_u32(t22, t35, |j| (x1b as *mut u8).add(t37[j] as usize * 40));
				let t38 = splat(3u32);
				res = R([vbslq_u32(t22[0], t38[0], res[0])]);
				live = R([vbicq_u32(live[0], t22[0])]);
			}
			if any(&live) {
				let t39: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))]);
				let t40 = splat(240u32);
				let t41: R<1> = R([vorrq_u32(t40[0], t39[0])]);
				let t42: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
				let t43 = splat(63u32);
				let t44: R<1> = R([vandq_u32(t42[0], t43[0])]);
				let t45: R<1> = R([vorrq_u32(t0[0], t44[0])]);
				let t46: R<1> = R([vshlq_u32(t45[0], vdupq_n_s32((8u32 & 31) as i32))]);
				let t47: R<1> = R([vorrq_u32(t41[0], t46[0])]);
				let t48: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
				let t49: R<1> = R([vandq_u32(t48[0], t43[0])]);
				let t50: R<1> = R([vorrq_u32(t0[0], t49[0])]);
				let t51: R<1> = R([vshlq_u32(t50[0], vdupq_n_s32((16u32 & 31) as i32))]);
				let t52: R<1> = R([vorrq_u32(t47[0], t51[0])]);
				let t53: R<1> = R([vandq_u32(x0[0], t43[0])]);
				let t54: R<1> = R([vorrq_u32(t0[0], t53[0])]);
				let t55: R<1> = R([vshlq_u32(t54[0], vdupq_n_s32((24u32 & 31) as i32))]);
				let t56: R<1> = R([vorrq_u32(t52[0], t55[0])]);
				let t57 = iota(x1i);
				let t58 = words1(t57);
				stj_u32(live, t56, |j| (x1b as *mut u8).add(t58[j] as usize * 40));
				let t59 = splat(4u32);
				res = R([vbslq_u32(live[0], t59[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `runs_len`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifffd04008e69d207(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let [mut x1, mut x2] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(336u64);
	x1 = lda_u32(t0, live);
	let t1 = x0 + splat64(332u64);
	x2 = lda_u32(t1, live);
	let t2: R<1> = R([vcltq_u32(x1[0], x2[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		t3 = R([vbslq_u32(t4[0], x1[0], t3[0])]);
	}
	{
		t3 = R([vbslq_u32(t5[0], x2[0], t3[0])]);
	}
	res = t3;
	return res;
}

