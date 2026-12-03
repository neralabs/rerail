//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wv_given`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98c38aa52d9285c8(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<1>) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x7, mut x8] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t1, 256);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t3, 256);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x2);
	x3 = id498eff907f92423(l, lid0, live, t2, t5);
	let t6 = splat(4294967295u32);
	let t7: R<1> = R([vceqq_u32(x3[0], t6[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t7[0])]);
	let mut t9: R<1> = t7;
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t10, 256);
		let t12 = ix_on(t8, t0);
		let t13 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t12, 256);
		let t14 = ix_on(t8, t0);
		let t15 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t14, 256);
		let t16: R<1>;
		let t17 = bits(&t8);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 32]>(t13);
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(t15);
			let mut t20 = [0u32; 16];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t18[16 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 1u32);
				t20[j] = t22;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t20);
		} else {
			let t23 = splat(1u32);
			t16 = i5eb6b67aede8ef98(l, lid0, t8, t13, t15, t23);
		}
		let t24: R<1> = R([t16[0]]);
		let t25 = t11 + cat_w(t24, Z1);
		let t26 = lda_u32(t25, t8);
		let t27 = splat(8u32);
		let t28: R<1> = R([vmulq_u32(t27[0], t26[0])]);
		let t29 = Z1;
		let t30: R<1> = R([vaddq_u32(t28[0], t29[0])]);
		let t31 = splat(4u32);
		let t32: R<1> = R([vmulq_u32(t31[0], t30[0])]);
		let t33 = splat(448u32);
		let t34: R<1> = R([vaddq_u32(t33[0], t32[0])]);
		let t35 = ix_on(t8, t34);
		let t36 = ld_u32(x1 as *const u8, t35, 1);
		let t37: R<1> = R([vcneq_u32(t36[0], x3[0])]);
		t9 = R([vbslq_u32(t8[0], t37[0], t9[0])]);
	}
	let t38: R<1> = R([vbicq_u32(live[0], t9[0])]);
	let mut t39: R<1> = t9;
	if any(&t38) {
		let t40 = ix_on(t38, t0);
		let t41 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t40, 256);
		let t42 = ix_on(t38, t0);
		let t43 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t42, 256);
		let t44 = ix_on(t38, t0);
		let t45 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t44, 256);
		let t46: R<1>;
		let t47 = bits(&t38);
		if t47.count_ones() <= 2 {
			let t48 = core::mem::transmute::<R<2>, [u32; 32]>(t43);
			let t49 = core::mem::transmute::<R<1>, [u32; 16]>(t45);
			let mut t50 = [0u32; 16];
			let mut t51 = t47;
			while t51 != 0 {
				let j = t51.trailing_zeros() as usize;
				t51 &= t51 - 1;
				let t52 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t48[16 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], 1u32);
				t50[j] = t52;
			}
			t46 = core::mem::transmute::<[u32; 16], R<1>>(t50);
		} else {
			let t53 = splat(1u32);
			t46 = i5eb6b67aede8ef98(l, lid0, t38, t43, t45, t53);
		}
		let t54: R<1> = R([t46[0]]);
		let t55 = t41 + cat_w(t54, Z1);
		let t56 = lda_u32(t55, t38);
		let t57: R<1>;
		let t58 = bits(&t38);
		if t58.count_ones() <= 2 {
			let t59 = core::mem::transmute::<R<1>, [u32; 16]>(t56);
			let mut t60 = [0u32; 16];
			let mut t61 = t58;
			while t61 != 0 {
				let j = t61.trailing_zeros() as usize;
				t61 &= t61 - 1;
				let t62: *const u8 = (x0b.wrapping_add(208u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(256));
				let t63 = i6e091a1103951c8c(l, lid0, splat(u32::MAX), t62, t59[j]);
				t60[j] = if t63 { u32::MAX } else { 0 };
			}
			t57 = core::mem::transmute::<[u32; 16], R<1>>(t60);
		} else {
			t57 = ic0c0c373d67cf196(l, lid0, t38, x0b.wrapping_add(208u64 as usize), x0i, t56);
		}
		let t64: R<1> = R([vmvnq_u32(t57[0])]);
		t39 = R([vbslq_u32(t38[0], t64[0], t39[0])]);
	}
	let t65: R<1> = R([vandq_u32(live[0], t39[0])]);
	{
		let t66 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t65[0], t66[0], res[0])]);
		live = R([vbicq_u32(live[0], t65[0])]);
	}
	if any(&live) {
		let t67 = ix_on(live, t0);
		let t68 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t67, 256);
		let t69: R<1>;
		let t70 = bits(&live);
		if t70.count_ones() <= 2 {
			let t71 = core::mem::transmute::<R<2>, [u32; 32]>(t68);
			let t72 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t73 = [0u32; 16];
			let mut t74 = t70;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t71[16 + j] as u64) << 32 | t71[j] as u64) as usize as *const u8, t72[j], 2u32);
				t73[j] = t75;
			}
			t69 = core::mem::transmute::<[u32; 16], R<1>>(t73);
		} else {
			t69 = i5fc9e3d704c246fd(l, lid0, live, t68, x3, 2u32);
		}
		x4 = t69;
		let t76 = ix_on(live, t0);
		let t77 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t76, 256);
		let t78 = ix_on(live, t0);
		let t79 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t78, 256);
		let t80 = ix_on(live, t0);
		let t81 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t80, 256);
		let t82: R<1>;
		let t83 = bits(&live);
		if t83.count_ones() <= 2 {
			let t84 = core::mem::transmute::<R<2>, [u32; 32]>(t79);
			let t85 = core::mem::transmute::<R<1>, [u32; 16]>(t81);
			let mut t86 = [0u32; 16];
			let mut t87 = t83;
			while t87 != 0 {
				let j = t87.trailing_zeros() as usize;
				t87 &= t87 - 1;
				let t88 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t84[16 + j] as u64) << 32 | t84[j] as u64) as usize as *const u8, t85[j], 4u32);
				t86[j] = t88;
			}
			t82 = core::mem::transmute::<[u32; 16], R<1>>(t86);
		} else {
			let t89 = splat(4u32);
			t82 = i5eb6b67aede8ef98(l, lid0, live, t79, t81, t89);
		}
		let t90: R<1> = R([t82[0]]);
		let t91 = t77 + cat_w(t90, Z1);
		x5 = lda_u32(t91, live);
		let t92: R<1> = R([vceqq_u32(x4[0], t6[0])]);
		let t93: R<1> = R([vandq_u32(live[0], t92[0])]);
		{
			let t94 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t93[0], t94[0], res[0])]);
			live = R([vbicq_u32(live[0], t93[0])]);
		}
		if any(&live) {
			x6 = 0u32;
			let mut t95 = live;
			loop {
				let t96 = ix_on(t95, t0);
				let t97 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t96, 256);
				let t98: R<1>;
				let t99 = bits(&t95);
				if t99.count_ones() <= 2 {
					let t100 = core::mem::transmute::<R<2>, [u32; 32]>(t97);
					let t101 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t102 = [0u32; 16];
					let mut t103 = t99;
					while t103 != 0 {
						let j = t103.trailing_zeros() as usize;
						t103 &= t103 - 1;
						let t104 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t100[16 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8, t101[j]);
						t102[j] = t104;
					}
					t98 = core::mem::transmute::<[u32; 16], R<1>>(t102);
				} else {
					t98 = i6b371e870e33c626(l, lid0, t95, t97, x2);
				}
				let t105 = splat(x6);
				let t106: R<1> = R([vcltq_u32(t105[0], t98[0])]);
				t95 = R([vandq_u32(t95[0], t106[0])]);
				if !any(&t95) { break; }
				let t107: R<1>;
				let t108 = bits(&t95);
				if t108.count_ones() <= 2 {
					let t109 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t110 = [0u32; 16];
					let mut t111 = t108;
					while t111 != 0 {
						let j = t111.trailing_zeros() as usize;
						t111 &= t111 - 1;
						let t112 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t109[j], x6);
						t110[j] = t112;
					}
					t107 = core::mem::transmute::<[u32; 16], R<1>>(t110);
				} else {
					let t113 = splat(x6);
					t107 = i76407ef7fb0397e1(l, lid0, t95, x2, t113);
				}
				x7 = t107;
				let t114 = ix_on(t95, t0);
				let t115 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t114, 256);
				let t116: R<1> = R([x7[0]]);
				let t117 = t115 + cat_w(t116, Z1);
				x8 = lda_u32(t117, t95);
				let t118 = splat(3u32);
				let t119: R<1> = R([vceqq_u32(x8[0], t118[0])]);
				let t120: R<1> = R([vandq_u32(t95[0], t119[0])]);
				let mut t121: R<1> = t119;
				if any(&t120) {
					let t122 = ix_on(t120, t0);
					let t123 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t122, 256);
					let t124 = splat(x6);
					let t125 = i2fda5e62ad5113b8(l, lid0, t120, x0b, x0i, t123, x3, x4, x5, t124);
					let t126 = ix_on(t120, t0);
					let t127 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t126, 256);
					let t128 = ix_on(t120, t0);
					let t129 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t128, 256);
					let t130 = splat(4u32);
					let t131: R<1> = R([vaddq_u32(x7[0], t130[0])]);
					let t132: R<1> = R([t131[0]]);
					let t133 = t129 + cat_w(t132, Z1);
					let t134 = lda_u32(t133, t120);
					let t135: R<1> = R([vshlq_u32(t134[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
					let t136 = splat(255u32);
					let t137: R<1> = R([vandq_u32(t135[0], t136[0])]);
					let t138 = i2fda5e62ad5113b8(l, lid0, t120, x0b, x0i, t127, x3, x4, x5, t137);
					let t139 = ne64(t125, t138);
					t121 = R([vbslq_u32(t120[0], t139[0], t121[0])]);
				}
				let t140: R<1> = R([vandq_u32(t95[0], t121[0])]);
				{
					let t141 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t140[0], t141[0], res[0])]);
					live = R([vbicq_u32(live[0], t140[0])]);
				}
				let t142: R<1> = R([vandq_u32(t95[0], live[0])]);
				if any(&t142) {
					let t143 = splat(4u32);
					let t144: R<1> = R([vceqq_u32(x8[0], t143[0])]);
					let t145 = splat(5u32);
					let t146: R<1> = R([vceqq_u32(x8[0], t145[0])]);
					let t147: R<1> = R([vorrq_u32(t144[0], t146[0])]);
					let t148: R<1> = R([vandq_u32(t142[0], t147[0])]);
					let mut t149: R<1> = t147;
					if any(&t148) {
						let t150 = ix_on(t148, t0);
						let t151 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t150, 256);
						let t152 = splat(x6);
						let t153 = i2fda5e62ad5113b8(l, lid0, t148, x0b, x0i, t151, x3, x4, x5, t152);
						let t154 = ix_on(t148, t0);
						let t155 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t154, 256);
						let t156: R<2>;
						let t157 = bits(&t148);
						if t157.count_ones() <= 2 {
							let t158 = core::mem::transmute::<R<2>, [u32; 32]>(t155);
							let t159 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
							let mut t160 = [0u32; 32];
							let mut t161 = t157;
							while t161 != 0 {
								let j = t161.trailing_zeros() as usize;
								t161 &= t161 - 1;
								let t162 = idc02e0ed499a2234(l, lid0, splat(u32::MAX), ((t158[16 + j] as u64) << 32 | t158[j] as u64) as usize as *const u8, t159[j]);
								let t163: u64 = t162 as u64;
								t160[j] = t163 as u32;
								t160[16 + j] = (t163 >> 32) as u32;
							}
							t156 = core::mem::transmute::<[u32; 32], R<2>>(t160);
						} else {
							t156 = i6b87902b078cd66c(l, lid0, t148, t155, x7);
						}
						let t164 = ne64(t153, t156);
						t149 = R([vbslq_u32(t148[0], t164[0], t149[0])]);
					}
					let t165: R<1> = R([vandq_u32(t142[0], t149[0])]);
					{
						let t166 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t165[0], t166[0], res[0])]);
						live = R([vbicq_u32(live[0], t165[0])]);
					}
				}
				let t167: R<1> = R([vandq_u32(t95[0], live[0])]);
				let t168 = x6;
				x6 = x6.wrapping_add(1u32);
				t95 = R([vandq_u32(t95[0], live[0])]);
			}
			if any(&live) {
				let t169 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t169[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `k0_term`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99400c3f8eed8700(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1b: *const u8, x1i: u32, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x4 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = i7518628096b50e88(l, lid0, live, &mut (*x0), x2);
	let t0 = splat(42u32);
	let t1: R<1> = R([vceqq_u32(x4[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = ie8a881b8ff706423(l, lid0, t2, &mut (*x0), x2);
		let t4 = cat_w(lo(x2), Z1);
		let t5 = splat64(0i64 as u64);
		i64e9456529433c2c(l, lid0, t2, x1b, x1i, 3u32, (*x0)[21], t4, t3, 0i64, t5, t5);
	}
	let t6: R<1> = R([vbicq_u32(live[0], t1[0])]);
	if any(&t6) {
		let t7 = splat(46u32);
		let t8: R<1> = R([vceqq_u32(x4[0], t7[0])]);
		let t9: R<1> = R([vandq_u32(t6[0], t8[0])]);
		if any(&t9) {
			let t10 = idc180c11ec9ead05(l, lid0, t9, &mut (*x0), x2);
			let t11 = Z1;
			let t12: R<1> = R([vceqq_u32(t10[0], t11[0])]);
			let t13: R<1> = R([vandq_u32(t9[0], t12[0])]);
			if any(&t13) {
				let mut t14 = t13;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t14[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
					res = R([vbslq_u32(t14[0], t11[0], res[0])]);
					live = R([vbicq_u32(live[0], t14[0])]);
					t14 = R([vandq_u32(t14[0], live[0])]);
					if any(&t14) {
						let t15 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t14 = R([vandq_u32(t14[0], t15[0])]);
					}
					if !any(&t14) { break; }
				}
			}
			let t16: R<1> = R([vandq_u32(t9[0], live[0])]);
			if any(&t16) {
				let t17 = idc180c11ec9ead05(l, lid0, t16, &mut (*x0), x2);
				let t18 = cat_w(lo(x2), Z1);
				let t19 = cat_w(lo(t17), Z1);
				let t20 = splat64(0i64 as u64);
				i64e9456529433c2c(l, lid0, t16, x1b, x1i, 4u32, (*x0)[21], t18, t19, 0i64, t20, t20);
			}
		}
		let t21: R<1> = R([vbicq_u32(t6[0], t8[0])]);
		if any(&t21) {
			let t22 = splat(44u32);
			let t23: R<1> = R([vceqq_u32(x4[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(t21[0], t23[0])]);
			if any(&t24) {
				let t25 = i7e4632dd75d589b9(l, lid0, t24, &mut (*x0), x2, &mut x5);
				let t26: R<1> = R([vmvnq_u32(t25[0])]);
				let t27: R<1> = R([vandq_u32(t24[0], t26[0])]);
				if any(&t27) {
					let mut t28 = t27;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t28[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t29 = splat(1u32);
						res = R([vbslq_u32(t28[0], t29[0], res[0])]);
						live = R([vbicq_u32(live[0], t28[0])]);
						t28 = R([vandq_u32(t28[0], live[0])]);
						if any(&t28) {
							let t30 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t28 = R([vandq_u32(t28[0], t30[0])]);
						}
						if !any(&t28) { break; }
					}
				}
				let t31: R<1> = R([vandq_u32(t24[0], live[0])]);
				if any(&t31) {
					let t32 = cat_w(lo(x2), Z1);
					let t33 = splat64(0i64 as u64);
					i64e9456529433c2c(l, lid0, t31, x1b, x1i, 5u32, (*x0)[21], t32, x5, 0i64, t33, t33);
				}
			}
			let t34: R<1> = R([vbicq_u32(t21[0], t23[0])]);
			if any(&t34) {
				let t35 = splat(43u32);
				let t36: R<1> = R([vceqq_u32(x4[0], t35[0])]);
				let t37: R<1> = R([vandq_u32(t34[0], t36[0])]);
				if any(&t37) {
					let t38 = cat_w(lo(x2), Z1);
					let t39 = splat64(0i64 as u64);
					i64e9456529433c2c(l, lid0, t37, x1b, x1i, 6u32, (*x0)[21], t38, t39, 0i64, t39, t39);
				}
				let t40: R<1> = R([vbicq_u32(t34[0], t36[0])]);
				if any(&t40) {
					let mut t41 = t40;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t41[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t42 = splat(2u32);
						res = R([vbslq_u32(t41[0], t42[0], res[0])]);
						live = R([vbicq_u32(live[0], t41[0])]);
						t41 = R([vandq_u32(t41[0], live[0])]);
						if any(&t41) {
							let t43 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t41 = R([vandq_u32(t41[0], t43[0])]);
						}
						if !any(&t41) { break; }
					}
				}
			}
		}
	}
	if any(&live) {
		let t44 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t44[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ukl_tg_exclusive_max`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9951ea27a6293565(l: &Launch, lid0: u32, x0: R<1>, x1: u32, x2: u32, shared: *const u8) -> [[u8; 8]; 16] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15_4: u32 = 0;
	let [mut x7, mut x9, mut x10, mut x15_0] = [Z1; 4];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 8]; 16] = [[0u8; 8]; 16];
	x4 = x1 & 15u32;
	x5 = x1 >> 4;
	x6 = x2.checked_div(16u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		if !(x8 < 16u32) { break; }
		x9 = icf257d22f1f2ed3a(l, lid0, splat(u32::MAX), x7, x8);
		let t0: R<1> = R([vcgtq_u32(x9[0], x7[0])]);
		let t1 = iota(x4);
		let t2 = splat(x8);
		let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(t3[0], t0[0])]);
		{
			x7 = R([vbslq_u32(t4[0], x9[0], x7[0])]);
		}
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	x10 = icf257d22f1f2ed3a(l, lid0, splat(u32::MAX), x7, 1u32);
	if (((x4) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 15))) {
	} else {
		let t5 = iota(x4);
		let t6 = Z1;
		let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
		{
			x10 = R([vbslq_u32(t8[0], t6[0], x10[0])]);
		}
	}
	if (((x4) as u64 + 15) <= u32::MAX as u64 && (((15u32) as u64) < ((x4) as u64) || ((15u32) as u64) > ((x4) as u64 + 15))) {
	} else {
		let t9 = iota(x4);
		let t10 = splat(15u32);
		let t11: R<1> = R([vceqq_u32(t9[0], t10[0])]);
		let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
		{
			let t13 = bits(&t12);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (shared.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x7)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x11 = 0u32;
	x12 = 0u32;
	x13 = 0u32;
	loop {
		if !(x13 < x6) { break; }
		x14 = (shared.wrapping_add((x13 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let mut t14: bool = x13 < x5;
		if t14 {
			t14 = x14 > x11;
		}
		if t14 {
			x11 = x14;
		}
		if ((x14) > (x12)) {
			x12 = x14;
		}
		let t15 = x13;
		x13 = x13.wrapping_add(1u32);
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	let t16 = splat(x11);
	let t17: R<1> = R([vcgtq_u32(t16[0], x10[0])]);
	let mut t18 = Z1;
	let t19: R<1> = R([vmvnq_u32(t17[0])]);
	{
		let t20 = splat(x11);
		t18 = R([vbslq_u32(t17[0], t20[0], t18[0])]);
	}
	{
		t18 = R([vbslq_u32(t19[0], x10[0], t18[0])]);
	}
	x15_0 = t18;
	x15_4 = x12;
	let mut t21 = [[0u8; 8]; 16];
	let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x15_0);
	for j in 0..16 { (t21[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t22[j]); (t21[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x15_4); }
	for j in 0..16 { { res[j] = (((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `ch_arg`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99734fffbbb13c35(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(184usize) as *const u32).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(4294967295u32);
		return res;
	}
	let t0 = i14755d68cc167ca3(l, lid0, live, x0, a0, 0u32, x1, 1u32, x2);
	x7 = ic4212d2e419de5ad(l, lid0, live, t0.as_ptr() as *const u8, 0u32);
	let mut t1 = live;
	loop {
		let t2 = splat(4294967295u32);
		let t3: R<1> = R([vcneq_u32(x7[0], t2[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4 = splat(a0);
		let t5 = splat(2u32);
		let t6 = i1c165f4b51a4f777(l, lid0, t1, x0, t4, x7, t5);
		let t7 = eq64(t6, x3);
		let t8: R<1> = R([vandq_u32(t1[0], t7[0])]);
		let mut t9: R<1> = t7;
		if any(&t8) {
			let t10 = splat(3u32);
			let t11 = i1c165f4b51a4f777(l, lid0, t8, x0, t4, x7, t10);
			let t12 = eq64(t11, x4);
			t9 = R([vbslq_u32(t8[0], t12[0], t9[0])]);
		}
		let t13: R<1> = R([vandq_u32(t1[0], t9[0])]);
		let mut t14: R<1> = t9;
		if any(&t13) {
			let t15 = splat(4u32);
			let t16 = i1c165f4b51a4f777(l, lid0, t13, x0, t4, x7, t15);
			let t17: R<1> = R([x5[0]]);
			let t18 = eq64(t16, cat_w(t17, Z1));
			t14 = R([vbslq_u32(t13[0], t18[0], t14[0])]);
		}
		let t19: R<1> = R([vandq_u32(t1[0], t14[0])]);
		if any(&t19) {
			let t20 = splat(5u32);
			let t21 = i1c165f4b51a4f777(l, lid0, t19, x0, t4, x7, t20);
			let t22: R<1> = R([t21[0]]);
			res = R([vbslq_u32(t19[0], t22[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		let t23: R<1> = R([vandq_u32(t1[0], live[0])]);
		x7 = ic4212d2e419de5ad(l, lid0, t23, t0.as_ptr() as *const u8, 0u32);
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t24 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t24[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `enc_bits`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i998f3cd8644295dd(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_clz64(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of64::<u64, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(x0)))));
	let t1 = splat(64u32);
	res = R([vsubq_u32(t1[0], t0[0])]);
	return res;
}

/// `merge_pscan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99902c22a43c1304(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x33 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i4c2ae06c35142095(l, lid0, arg5, ph, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = i04413c2151f27d1a(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2, 0i32 != 0);
	let t17 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t17, (t16.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = ibb398414e703c345(l, lid0, splat(u32::MAX), t18.as_ptr());
	let t21 = if9ee2fac816f33cf(l, lid0, splat(u32::MAX), t19, t16.as_ptr(), t20);
	ic9acdcae39616161(l, lid0, t18.as_ptr(), x39, x30, x31, shared, arg5);
	i38063ae8a7349036(l, lid0, t18.as_ptr(), t21.as_ptr(), x30, x31, shared_x28);
}

/// `tot_b`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99c9e386671eeeeb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(2u32.wrapping_mul(x1).wrapping_add(x2).wrapping_mul(128u32));
	return res;
}

/// `wv_crows`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `k0_args`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99e4223f9f05c2da(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<1>, x5: &mut R<1>) -> R<1> {
	let [mut x6, mut x7, mut x8] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = splat(0i32 as u32);
	x7 = i64e62b13433a9fb9(l, lid0, live, &mut (*x0), x4);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x7[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let mut t3 = Z1;
		let t4 = i2786a5919836a553(l, lid0, t0, &mut (*x0), x7);
		let t5: R<1> = R([vmvnq_u32(t4[0])]);
		let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
		if any(&t6) {
			t3 = R([vorrq_u32(t3[0], t6[0])]);
		}
		let t7: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t3[0])]);
		if any(&t7) {
			let t8 = sx64(x3);
			let t9 = x6;
			x6 = R([vsubq_u32(x6[0], t7[0])]);
			let t10 = sx64(t9);
			let t11 = cat_w(lo(x2), Z1);
			let t12 = cat_w(lo(x7), Z1);
			i64e9456529433c2c(l, lid0, t7, x1b, x1i, 2u32, (*x0)[21], t11, t8, (-1i32) as i64, t10, t12);
			let mut t13 = t7;
			loop {
				x8 = i99400c3f8eed8700(l, lid0, t13, &mut (*x0), x1b, x1i, x7, &mut (*x5));
				let t14: R<1> = R([vcneq_u32(x8[0], t1[0])]);
				let t15: R<1> = R([vandq_u32(t13[0], t14[0])]);
				{
					res = R([vbslq_u32(t15[0], x8[0], res[0])]);
					live = R([vbicq_u32(live[0], t15[0])]);
				}
				t13 = R([vandq_u32(t13[0], live[0])]);
				if any(&t13) {
					let t16 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t13 = R([vandq_u32(t13[0], t16[0])]);
				}
				if !any(&t13) { break; }
			}
		}
		let t17: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t18 = ifd4f5e2011ffb191(l, lid0, t17, &mut (*x0), x4, x7);
		x7 = R([vbslq_u32(t17[0], t18[0], x7[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t19 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t19[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ch_term`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99ff6976682a4add(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: &mut R<2>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(188usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(192usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(196usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(200usize) as *const u32).read_unaligned();
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(0i64 as u64);
	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t0[r], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0].0[r])));
	x4 = if9d89a4abcac14ee(l, lid0, live, x0, a0, x1, x2);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vcneq_u32(x4[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4 = splat(a0);
		let t5 = splat(2u32);
		let t6 = i1c165f4b51a4f777(l, lid0, t3, x0, t4, x4, t5);
		(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(t3[0], t6[r], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0].0[r])));
		let t7 = splat(1u32);
		res = R([vbslq_u32(t3[0], t7[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		x4 = if9d89a4abcac14ee(l, lid0, live, x0, a1, x1, x2);
		let t8: R<1> = R([vcneq_u32(x4[0], t1[0])]);
		let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
		if any(&t9) {
			let t10 = splat(a1);
			let t11 = splat(2u32);
			let t12 = i1c165f4b51a4f777(l, lid0, t9, x0, t10, x4, t11);
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(t9[0], t12[r], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0].0[r])));
			let t13 = splat(4u32);
			res = R([vbslq_u32(t9[0], t13[0], res[0])]);
			live = R([vbicq_u32(live[0], t9[0])]);
		}
		if any(&live) {
			x4 = if9d89a4abcac14ee(l, lid0, live, x0, a2, x1, x2);
			let t14: R<1> = R([vcneq_u32(x4[0], t1[0])]);
			let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
			if any(&t15) {
				let t16 = splat(a2);
				let t17 = splat(2u32);
				let t18 = i1c165f4b51a4f777(l, lid0, t15, x0, t16, x4, t17);
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(t15[0], t18[r], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0].0[r])));
				let t19 = splat(5u32);
				res = R([vbslq_u32(t15[0], t19[0], res[0])]);
				live = R([vbicq_u32(live[0], t15[0])]);
			}
			if any(&live) {
				let t20 = if9d89a4abcac14ee(l, lid0, live, x0, a3, x1, x2);
				let t21: R<1> = R([vcneq_u32(t20[0], t1[0])]);
				let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
				{
					let t23 = splat(6u32);
					res = R([vbslq_u32(t22[0], t23[0], res[0])]);
					live = R([vbicq_u32(live[0], t22[0])]);
				}
				if any(&live) {
					let t24 = Z1;
					res = R([vbslq_u32(live[0], t24[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `k0_pass_keep_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a3c699d1479dffe(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: *const u8 = core::ptr::null();
	let mut x38: *const u8 = core::ptr::null();
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: *const u8 = core::ptr::null();
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: u32 = 0;
	let mut x52: u32 = 0;
	let mut x53: u32 = 0;
	let mut x54: u32 = 0;
	let mut x55: bool = false;
	let mut x56: u32 = 0;
	let mut x59: u32 = 0;
	let mut x60: u32 = 0;
	let mut x68: u32 = 0;
	let mut x69: u32 = 0;
	let mut x73: u32 = 0;
	let mut x74: u32 = 0;
	let [mut x41, mut x50, mut x51, mut x57, mut x58, mut x61, mut x62, mut x63, mut x64, mut x67, mut x70, mut x71, mut x72, mut x65_0, mut x66_0, mut x65_4, mut x66_4] = [Z1; 17];
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x33 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i4c2ae06c35142095(l, lid0, arg5, ph, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	x37 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if (((x37.wrapping_add(320usize) as *const u64).read_unaligned()) != (18446744073709551615u64)) {
		return;
	}
	x38 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
		i1524a186ede64168(l, lid0, splat(u32::MAX));
		x42 = 0u32;
		't16: loop {
			if !(x42 < 8u32) { break; }
			if (((x37.wrapping_add((((352u32).wrapping_add((4u32).wrapping_mul(x42))) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
				return;
			}
			let t17 = x42;
			x42 = x42.wrapping_add(1u32);
		}
		x43 = id0760d95519e7ff2(l, lid0, splat(u32::MAX), t0.as_ptr(), arg2);
		x44 = iedeb8262966b3b5c(l, lid0, splat(u32::MAX), x43);
		x45 = i6874341529fc457a(l, lid0, splat(u32::MAX), x37, x44);
		x46 = 64u32;
		x47 = 0u32;
		x48 = 0u32;
		loop {
			if !(x48 < x44) { break; }
			x49 = x30.wrapping_add(x48);
			let t18 = iota(x49);
			let t19 = splat(x44);
			let t20: R<1> = R([vcltq_u32(t18[0], t19[0])]);
			let mut t21: R<1> = t20;
			if any(&t20) {
				let t22: R<2>;
				let t23 = bits(&t20);
				if t23.count_ones() <= 2 {
					let mut t24 = [0u32; 32];
					let mut t25 = t23;
					while t25 != 0 {
						let j = t25.trailing_zeros() as usize;
						t25 &= t25 - 1;
						let t26 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x43, x49.wrapping_add(j as u32));
						let t27: u64 = t26 as u64;
						t24[j] = t27 as u32;
						t24[16 + j] = (t27 >> 32) as u32;
					}
					t22 = core::mem::transmute::<[u32; 32], R<2>>(t24);
				} else {
					t22 = iad27f547e8f12d89(l, lid0, t20, x43, t18);
				}
				let t28: R<1> = R([t22[0]]);
				let t29: R<1>;
				let t30 = bits(&t20);
				if t30.count_ones() <= 2 {
					let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t28);
					let mut t32 = [0u32; 16];
					let mut t33 = t30;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						let t34 = i3a2bcfc8cb4ea878(l, lid0, splat(u32::MAX), x38, t31[j]);
						t32[j] = t34;
					}
					t29 = core::mem::transmute::<[u32; 16], R<1>>(t32);
				} else {
					t29 = ie753be31fd6aa15a(l, lid0, t20, x38, t28);
				}
				let t35 = splat(4294967295u32);
				let t36: R<1> = R([vceqq_u32(t29[0], t35[0])]);
				t21 = R([vbslq_u32(t20[0], t36[0], t21[0])]);
			}
			x50 = t21;
			let mut t37 = Z1;
			let t38: R<1> = R([vmvnq_u32(x50[0])]);
			{
				let t39 = splat(1u32);
				t37 = R([vbslq_u32(x50[0], t39[0], t37[0])]);
			}
			{
				let t40 = Z1;
				t37 = R([vbslq_u32(t38[0], t40[0], t37[0])]);
			}
			let t41 = i7c10261a91c95018(l, lid0, splat(u32::MAX), t37, x30, x31, shared);
			x47 = x47.wrapping_add(t41);
			x48 = x48.wrapping_add(x31);
		}
		let t42 = splat(x47);
		x47 = i6b52d316c7b8e66f(l, lid0, splat(u32::MAX), t42, x30, shared);
		let t43 = Z1;
		x51 = t43;
		if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
		} else {
			let t44 = iota(x30);
			let t45: R<1> = R([vceqq_u32(t44[0], t43[0])]);
			let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
			{
				let t47: R<1>;
				let t48 = bits(&t46);
				let mut t49 = [0u32; 16];
				let mut t50 = t48;
				while t50 != 0 {
					let j = t50.trailing_zeros() as usize;
					t50 &= t50 - 1;
					let t51 = if4a789fdf7d52a3e(l, lid0, x38, x47);
					t49[j] = t51;
				}
				t47 = core::mem::transmute::<[u32; 16], R<1>>(t49);
				x51 = R([vbslq_u32(t46[0], t47[0], x51[0])]);
			}
		}
		x52 = i6b52d316c7b8e66f(l, lid0, splat(u32::MAX), x51, x30, shared);
		x53 = i882a268fddb8d7ab(l, lid0, splat(u32::MAX), x38, x47);
		let t52 = icdebbcf750390b4c(l, lid0, splat(u32::MAX), x38);
		let t53: u32;
		if ((x53) != (t52)) {
			t53 = 32u32.wrapping_add(4u32.wrapping_mul(x53));
		} else {
			t53 = 0u32;
		}
		x54 = t53;
		let t54: u64 = 384u64.wrapping_add((x38.wrapping_add(352usize) as *const u64).read_unaligned()).wrapping_add(x54 as u64).wrapping_add((x47.wrapping_sub(x52) as u64).wrapping_mul(x46 as u64));
		x55 = i9aee94724eddf553(l, lid0, splat(u32::MAX), arg5, 12u32, t54);
		let t55: u32;
		if x55 {
			t55 = 1u32;
		} else {
			t55 = 0u32;
		}
		let t56 = splat(t55);
		let t57 = i546f9f6ad91caeb2(l, lid0, splat(u32::MAX), t56, x30, x31, shared);
		let t58 = splat(t57);
		let t59 = i6b52d316c7b8e66f(l, lid0, splat(u32::MAX), t58, x30, shared);
		if ((t59) == (0u32)) {
			return;
		}
		if ((x54) != (0u32)) {
			i349f9384c1fb7243(l, lid0, splat(u32::MAX), x38, x53, x30, x31);
		}
		x56 = 384u32.wrapping_add((x38.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
		x57 = t43;
		x58 = t43;
		x59 = 0u32;
		loop {
			if !(x59 < x44) { break; }
			x60 = x30.wrapping_add(x59);
			x61 = t43;
			let t60 = splat(4294967295u32);
			x62 = t60;
			x63 = t43;
			if (((x60) as u64 + 15) <= u32::MAX as u64 && ((x60) as u64) >= ((x44) as u64)) {
			} else if ((x60) as u64 + 15) < ((x44) as u64) {
				let t61 = iota(x60);
				let t62 = iad27f547e8f12d89(l, lid0, splat(u32::MAX), x43, t61);
				x61 = R([t62[0]]);
				x62 = ie753be31fd6aa15a(l, lid0, splat(u32::MAX), x38, x61);
				let t63: R<1>;
				if (4u32) == 4u32 && ((x60.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 {
					let t64 = (x37 as *const u8).add((x60.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
					t63 = R(core::array::from_fn(|r| vld1q_u32((t64 as *const u32).add(16 * r))));
				} else {
					let mut t65 = Z1;
					if ((x60.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 {
						let t66 = (x37 as *const u8).add((x60.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
						let t67 = (4u32 as usize) * 1;
						t65 = ldj_u32(|j| t66.add(j * t67) as *const u8);
					} else {
						let t68: R<1> = R([vmlaq_u32(vdupq_n_u32(x60.wrapping_mul(4u32).wrapping_add(400u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
						t65 = ld_u32(x37 as *const u8, t68, 1);
					}
					t63 = t65;
				}
				x63 = t63;
			} else {
				let t69 = iota(x60);
				let t70 = splat(x44);
				let t71: R<1> = R([vcltq_u32(t69[0], t70[0])]);
				let t72: R<1> = R([vandq_u32(live[0], t71[0])]);
				if any(&t72) {
					let t73: R<2>;
					let t74 = bits(&t72);
					if t74.count_ones() <= 2 {
						let mut t75 = [0u32; 32];
						let mut t76 = t74;
						while t76 != 0 {
							let j = t76.trailing_zeros() as usize;
							t76 &= t76 - 1;
							let t77 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x43, x60.wrapping_add(j as u32));
							let t78: u64 = t77 as u64;
							t75[j] = t78 as u32;
							t75[16 + j] = (t78 >> 32) as u32;
						}
						t73 = core::mem::transmute::<[u32; 32], R<2>>(t75);
					} else {
						t73 = iad27f547e8f12d89(l, lid0, t72, x43, t69);
					}
					let t79: R<1> = R([t73[0]]);
					x61 = R([vbslq_u32(t72[0], t79[0], x61[0])]);
					let t80: R<1>;
					let t81 = bits(&t72);
					if t81.count_ones() <= 2 {
						let t82 = core::mem::transmute::<R<1>, [u32; 16]>(x61);
						let mut t83 = [0u32; 16];
						let mut t84 = t81;
						while t84 != 0 {
							let j = t84.trailing_zeros() as usize;
							t84 &= t84 - 1;
							let t85 = i3a2bcfc8cb4ea878(l, lid0, splat(u32::MAX), x38, t82[j]);
							t83[j] = t85;
						}
						t80 = core::mem::transmute::<[u32; 16], R<1>>(t83);
					} else {
						t80 = ie753be31fd6aa15a(l, lid0, t72, x38, x61);
					}
					x62 = R([vbslq_u32(t72[0], t80[0], x62[0])]);
					let t86: R<1>;
					if (4u32) == 4u32 && ((x60.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t72) {
						let t87 = (x37 as *const u8).add((x60.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
						t86 = R(core::array::from_fn(|r| vld1q_u32((t87 as *const u32).add(16 * r))));
					} else {
						let mut t88 = Z1;
						if ((x60.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t72) {
							let t89 = (x37 as *const u8).add((x60.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
							let t90 = (4u32 as usize) * 1;
							t88 = ldj_u32(|j| t89.add(j * t90) as *const u8);
						} else {
							let t91: R<1> = R([vmlaq_u32(vdupq_n_u32(x60.wrapping_mul(4u32).wrapping_add(400u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
							let t92 = ix_on(t72, t91);
							t88 = ld_u32(x37 as *const u8, t92, 1);
						}
						t86 = t88;
					}
					x63 = R([vbslq_u32(t72[0], t86[0], x63[0])]);
				}
			}
			let t93: R<1> = R([vceqq_u32(x62[0], t60[0])]);
			let t94 = iota(x60);
			let t95 = splat(x44);
			let t96: R<1> = R([vcltq_u32(t94[0], t95[0])]);
			x64 = R([vandq_u32(t96[0], t93[0])]);
			let mut t97 = Z1;
			let t98: R<1> = R([vmvnq_u32(x64[0])]);
			{
				let t99 = splat(1u32);
				t97 = R([vbslq_u32(x64[0], t99[0], t97[0])]);
			}
			{
				t97 = R([vbslq_u32(t98[0], t43[0], t97[0])]);
			}
			let t100 = id8f6ecd9da71ea73(l, lid0, splat(u32::MAX), t97, x30, x31, shared);
			let t101 = iota(0u32);
			x65_0 = ld_u32((t100.as_ptr() as *const u8) as *const u8, t101, 8);
			x65_4 = ld_u32((t100.as_ptr() as *const u8).wrapping_add(4) as *const u8, t101, 8);
			let t102 = id8f6ecd9da71ea73(l, lid0, splat(u32::MAX), x63, x30, x31, shared);
			x66_0 = ld_u32((t102.as_ptr() as *const u8) as *const u8, t101, 8);
			x66_4 = ld_u32((t102.as_ptr() as *const u8).wrapping_add(4) as *const u8, t101, 8);
			let t103 = splat(x52);
			let t104: R<1> = R([vcltq_u32(x58[0], t103[0])]);
			let mut t105 = Z1;
			let t106: R<1> = R([vmvnq_u32(t104[0])]);
			{
				let t107 = splat(x52);
				let t108: R<1> = R([vsubq_u32(t107[0], x58[0])]);
				let t109: R<1> = R([vcltq_u32(t108[0], x65_4[0])]);
				let mut t110 = Z1;
				let t111: R<1> = R([vandq_u32(t104[0], t109[0])]);
				let t112: R<1> = R([vbicq_u32(t104[0], t109[0])]);
				{
					let t113 = splat(x52);
					let t114: R<1> = R([vsubq_u32(t113[0], x58[0])]);
					t110 = R([vbslq_u32(t111[0], t114[0], t110[0])]);
				}
				{
					t110 = R([vbslq_u32(t112[0], x65_4[0], t110[0])]);
				}
				t105 = R([vbslq_u32(t104[0], t110[0], t105[0])]);
			}
			{
				t105 = R([vbslq_u32(t106[0], t43[0], t105[0])]);
			}
			x67 = t105;
			if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
			} else {
				let t115 = iota(x30);
				let t116: R<1> = R([vceqq_u32(t115[0], t43[0])]);
				let t117: R<1> = R([vandq_u32(live[0], t116[0])]);
				{
					x68 = 0u32;
					let mut t118 = t117;
					loop {
						let t119 = splat(x68);
						let t120: R<1> = R([vcltq_u32(t119[0], x67[0])]);
						t118 = R([vandq_u32(t118[0], t120[0])]);
						if !any(&t118) { break; }
						x69 = (x38.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
						if any(&t118) { (shared_x28.wrapping_add((1u32.wrapping_add(x68) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x69); }
						if any(&t118) { (x38.wrapping_add(376usize) as *mut u64).write_unaligned((x38.wrapping_add((x69.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() as u64); }
						let t121: R<1> = R([vandq_u32(t118[0], live[0])]);
						let t122 = x68;
						x68 = x68.wrapping_add(1u32);
					}
				}
			}
			i1524a186ede64168(l, lid0, splat(u32::MAX));
			if (((x60) as u64 + 15) <= u32::MAX as u64 && ((x60) as u64) >= ((x44) as u64)) {
			} else if ((x60) as u64 + 15) < ((x44) as u64) {
				x70 = R([vaddq_u32(x58[0], x65_0[0])]);
				let t123: R<1> = R([vcneq_u32(x62[0], t60[0])]);
				let mut t124 = Z1;
				let t125: R<1> = R([vmvnq_u32(t123[0])]);
				{
					t124 = R([vbslq_u32(t123[0], x62[0], t124[0])]);
				}
				if any(&t125) {
					let t126 = splat(x52);
					let t127: R<1> = R([vcltq_u32(x70[0], t126[0])]);
					let mut t128 = Z1;
					let t129: R<1> = R([vandq_u32(t125[0], t127[0])]);
					let t130: R<1> = R([vbicq_u32(t125[0], t127[0])]);
					if any(&t129) {
						let t131 = splat(1u32);
						let t132: R<1> = R([vaddq_u32(t131[0], x65_0[0])]);
						let t133 = ix_on(t129, t132);
						let t134 = shared_x28 as *const u32;
						let mut t135 = Z1;
						let t136 = words1(t133);
						t135 = ldj_u32(|j| t134.add(t136[j] as usize) as *const u8);
						t128 = R([vbslq_u32(t129[0], t135[0], t128[0])]);
					}
					{
						let t137 = splat(x52);
						let t138: R<1> = R([vsubq_u32(x70[0], t137[0])]);
						let t139 = splat(x46);
						let t140: R<1> = R([vmulq_u32(t138[0], t139[0])]);
						let t141 = splat(x56);
						let t142: R<1> = R([vaddq_u32(t141[0], t140[0])]);
						t128 = R([vbslq_u32(t130[0], t142[0], t128[0])]);
					}
					t124 = R([vbslq_u32(t125[0], t128[0], t124[0])]);
				}
				x71 = t124;
				x72 = R([vaddq_u32(x57[0], x66_0[0])]);
				let t143 = splat(4u32);
				let t144: R<1> = R([vaddq_u32(x71[0], t143[0])]);
				let t145 = words1(t144);
				stjf_u32(t43, |j| (x38 as *mut u8).add(t145[j] as usize * 1));
				x73 = 0u32;
				loop {
					if !(x73 < 4u32) { break; }
					let t146 = splat(0u16 as u32);
					let t147 = words1(x71);
					stjf_u16(t146, |j| (x38.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x73) as u64) as usize) as *mut u8).add(t147[j] as usize * 1));
					let t148 = x73;
					x73 = x73.wrapping_add(1u32);
				}
				let t149 = splat(24u32);
				let t150: R<1> = R([vaddq_u32(x71[0], t149[0])]);
				let t151 = splat(8u32);
				let t152 = words1(t150);
				stjf_u32(t151, |j| (x38 as *mut u8).add(t152[j] as usize * 1));
				let t153 = splat(28u32);
				let t154: R<1> = R([vaddq_u32(x71[0], t153[0])]);
				let t155 = words1(t154);
				stjf_u32(t43, |j| (x38 as *mut u8).add(t155[j] as usize * 1));
				x74 = 0u32;
				loop {
					if !(x74 < 8u32) { break; }
					let t156: R<1> = R([vaddq_u32(x72[0], x63[0])]);
					let t157 = i62bb23e3987d8d8f(l, lid0, splat(u32::MAX), x37, x44, x45, t156, x74);
					let t158 = i62bb23e3987d8d8f(l, lid0, splat(u32::MAX), x37, x44, x45, x72, x74);
					let t159: R<1> = R([vsubq_u32(t157[0], t158[0])]);
					let t160 = splat(32u32);
					let t161: R<1> = R([vaddq_u32(x71[0], t160[0])]);
					let t162 = splat(4u32.wrapping_mul(x74));
					let t163: R<1> = R([vaddq_u32(t161[0], t162[0])]);
					let t164 = words1(t163);
					stjf_u32(t159, |j| (x38 as *mut u8).add(t164[j] as usize * 1));
					let t165 = x74;
					x74 = x74.wrapping_add(1u32);
				}
				let t166 = words1(x71);
				stjf_u32(x61, |j| (x38 as *mut u8).add(t166[j] as usize * 1));
				if any(&x64) {
					i21ebaf69a2308f27(l, lid0, x64, x38, x71);
				}
			} else {
				let t167 = splat(x44);
				let t168: R<1> = R([vcltq_u32(t94[0], t167[0])]);
				let t169: R<1> = R([vandq_u32(live[0], t168[0])]);
				if any(&t169) {
					x70 = R([vaddq_u32(x58[0], x65_0[0])]);
					let t170: R<1> = R([vcneq_u32(x62[0], t60[0])]);
					let mut t171 = Z1;
					let t172: R<1> = R([vandq_u32(t169[0], t170[0])]);
					let t173: R<1> = R([vbicq_u32(t169[0], t170[0])]);
					{
						t171 = R([vbslq_u32(t172[0], x62[0], t171[0])]);
					}
					if any(&t173) {
						let t174 = splat(x52);
						let t175: R<1> = R([vcltq_u32(x70[0], t174[0])]);
						let mut t176 = Z1;
						let t177: R<1> = R([vandq_u32(t173[0], t175[0])]);
						let t178: R<1> = R([vbicq_u32(t173[0], t175[0])]);
						if any(&t177) {
							let t179 = splat(1u32);
							let t180: R<1> = R([vaddq_u32(t179[0], x65_0[0])]);
							let t181 = ix_on(t177, t180);
							let t182 = shared_x28 as *const u32;
							let mut t183 = Z1;
							let t184 = words1(t181);
							t183 = ldj_u32(|j| t182.add(t184[j] as usize) as *const u8);
							t176 = R([vbslq_u32(t177[0], t183[0], t176[0])]);
						}
						{
							let t185 = splat(x52);
							let t186: R<1> = R([vsubq_u32(x70[0], t185[0])]);
							let t187 = splat(x46);
							let t188: R<1> = R([vmulq_u32(t186[0], t187[0])]);
							let t189 = splat(x56);
							let t190: R<1> = R([vaddq_u32(t189[0], t188[0])]);
							t176 = R([vbslq_u32(t178[0], t190[0], t176[0])]);
						}
						t171 = R([vbslq_u32(t173[0], t176[0], t171[0])]);
					}
					x71 = t171;
					x72 = R([vaddq_u32(x57[0], x66_0[0])]);
					let t191 = splat(4u32);
					let t192: R<1> = R([vaddq_u32(x71[0], t191[0])]);
					let t193 = words1(t192);
					stj_u32(t169, t43, |j| (x38 as *mut u8).add(t193[j] as usize * 1));
					x73 = 0u32;
					loop {
						if !(x73 < 4u32) { break; }
						let t194 = splat(0u16 as u32);
						let t195 = words1(x71);
						stj_u16(t169, t194, |j| (x38.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x73) as u64) as usize) as *mut u8).add(t195[j] as usize * 1));
						let t196 = x73;
						x73 = x73.wrapping_add(1u32);
					}
					let t197 = splat(24u32);
					let t198: R<1> = R([vaddq_u32(x71[0], t197[0])]);
					let t199 = splat(8u32);
					let t200 = words1(t198);
					stj_u32(t169, t199, |j| (x38 as *mut u8).add(t200[j] as usize * 1));
					let t201 = splat(28u32);
					let t202: R<1> = R([vaddq_u32(x71[0], t201[0])]);
					let t203 = words1(t202);
					stj_u32(t169, t43, |j| (x38 as *mut u8).add(t203[j] as usize * 1));
					x74 = 0u32;
					loop {
						if !(x74 < 8u32) { break; }
						let t204: R<1> = R([vaddq_u32(x72[0], x63[0])]);
						let t205: R<1>;
						let t206 = bits(&t169);
						if t206.count_ones() <= 2 {
							let t207 = core::mem::transmute::<R<1>, [u32; 16]>(t204);
							let mut t208 = [0u32; 16];
							let mut t209 = t206;
							while t209 != 0 {
								let j = t209.trailing_zeros() as usize;
								t209 &= t209 - 1;
								let t210 = id4852f5a57736384(l, lid0, splat(u32::MAX), x37, x44, x45, t207[j], x74);
								t208[j] = t210;
							}
							t205 = core::mem::transmute::<[u32; 16], R<1>>(t208);
						} else {
							t205 = i62bb23e3987d8d8f(l, lid0, t169, x37, x44, x45, t204, x74);
						}
						let t211: R<1>;
						let t212 = bits(&t169);
						if t212.count_ones() <= 2 {
							let t213 = core::mem::transmute::<R<1>, [u32; 16]>(x72);
							let mut t214 = [0u32; 16];
							let mut t215 = t212;
							while t215 != 0 {
								let j = t215.trailing_zeros() as usize;
								t215 &= t215 - 1;
								let t216 = id4852f5a57736384(l, lid0, splat(u32::MAX), x37, x44, x45, t213[j], x74);
								t214[j] = t216;
							}
							t211 = core::mem::transmute::<[u32; 16], R<1>>(t214);
						} else {
							t211 = i62bb23e3987d8d8f(l, lid0, t169, x37, x44, x45, x72, x74);
						}
						let t217: R<1> = R([vsubq_u32(t205[0], t211[0])]);
						let t218 = splat(32u32);
						let t219: R<1> = R([vaddq_u32(x71[0], t218[0])]);
						let t220 = splat(4u32.wrapping_mul(x74));
						let t221: R<1> = R([vaddq_u32(t219[0], t220[0])]);
						let t222 = words1(t221);
						stj_u32(t169, t217, |j| (x38 as *mut u8).add(t222[j] as usize * 1));
						let t223 = x74;
						x74 = x74.wrapping_add(1u32);
					}
					let t224 = words1(x71);
					stj_u32(t169, x61, |j| (x38 as *mut u8).add(t224[j] as usize * 1));
					let t225: R<1> = R([vandq_u32(t169[0], x64[0])]);
					if any(&t225) {
						i21ebaf69a2308f27(l, lid0, t225, x38, x71);
					}
				}
			}
			x58 = R([vaddq_u32(x58[0], x65_4[0])]);
			x57 = R([vaddq_u32(x57[0], x66_4[0])]);
			i1524a186ede64168(l, lid0, splat(u32::MAX));
			x59 = x59.wrapping_add(x31);
		}
		if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
		} else {
			let t226 = iota(x30);
			let t227: R<1> = R([vceqq_u32(t226[0], t43[0])]);
			let t228: R<1> = R([vandq_u32(live[0], t227[0])]);
			{
				if any(&t228) { (x38.wrapping_add(368usize) as *mut u64).write_unaligned((x38.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(x47 as u64)); }
				if ((x47) > (x52)) {
					if any(&t228) { (x38.wrapping_add(352usize) as *mut u64).write_unaligned(x56.wrapping_add(x47.wrapping_sub(x52).wrapping_mul(x46)).wrapping_sub(384u32) as u64); }
				}
			}
		}
	} else {
		let t229 = iota(x30);
		let t230 = Z1;
		let t231: R<1> = R([vceqq_u32(t229[0], t230[0])]);
		let t232: R<1> = R([vandq_u32(live[0], t231[0])]);
		if any(&t232) {
			x40 = 0u32;
			let mut t233 = t232;
			loop {
				let t234: R<1>;
				let t235 = bits(&t233);
				let mut t236 = [0u32; 16];
				let mut t237 = t235;
				while t237 != 0 {
					let j = t237.trailing_zeros() as usize;
					t237 &= t237 - 1;
					let t238 = i2f8ba3661375c634(l, lid0, x39);
					t236[j] = t238;
				}
				t234 = core::mem::transmute::<[u32; 16], R<1>>(t236);
				let t239 = splat(x40);
				let t240: R<1> = R([vcltq_u32(t239[0], t234[0])]);
				t233 = R([vandq_u32(t233[0], t240[0])]);
				if !any(&t233) { break; }
				let mut t241 = Z1;
				let t242: R<2>;
				let t243 = bits(&t233);
				let mut t244 = [0u32; 32];
				let mut t245 = t243;
				while t245 != 0 {
					let j = t245.trailing_zeros() as usize;
					t245 &= t245 - 1;
					let t246 = ic7474d6b40a5db1b(l, lid0, x39, x40);
					let t247: u64 = t246 as u64;
					t244[j] = t247 as u32;
					t244[16 + j] = (t247 >> 32) as u32;
				}
				t242 = core::mem::transmute::<[u32; 32], R<2>>(t244);
				let t248: R<1> = R([t242[0]]);
				let t249: R<1>;
				let t250 = bits(&t233);
				let t251 = core::mem::transmute::<R<1>, [u32; 16]>(t248);
				let mut t252 = [0u32; 16];
				let mut t253 = t250;
				while t253 != 0 {
					let j = t253.trailing_zeros() as usize;
					t253 &= t253 - 1;
					let t254 = i96e62f9ad7b0f2c5(l, lid0, splat(u32::MAX), x38, t251[j]);
					t252[j] = t254;
				}
				t249 = core::mem::transmute::<[u32; 16], R<1>>(t252);
				x41 = t249;
				let t255 = splat(4294967295u32);
				let t256: R<1> = R([vceqq_u32(x41[0], t255[0])]);
				let t257: R<1> = R([vandq_u32(t233[0], t256[0])]);
				if any(&t257) {
					t241 = R([vorrq_u32(t241[0], t257[0])]);
				}
				let t258: R<1> = R([vbicq_u32(vandq_u32(t233[0], live[0]), t241[0])]);
				if any(&t258) {
					let t259 = words1(x41);
					stj_u32(t258, t255, |j| (x38 as *mut u8).add(t259[j] as usize * 1));
					let t260 = splat(8u32);
					let t261: R<1> = R([vaddq_u32(x41[0], t260[0])]);
					let t262 = splat((x38.wrapping_add(376usize) as *const u64).read_unaligned() as u32);
					let t263 = words1(t261);
					stj_u32(t258, t262, |j| (x38 as *mut u8).add(t263[j] as usize * 1));
					let t264 = core::mem::transmute::<R<1>, [u32; 16]>(x41);
					let t265 = bits(&t258);
					if t265 != 0 { let j = 31 - t265.leading_zeros() as usize; (x38.wrapping_add(376usize) as *mut u64).write_unaligned((t264[j] as usize).wrapping_mul(1) as u64); }
				}
				let t266: R<1> = R([vandq_u32(t233[0], live[0])]);
				let t267 = x40;
				x40 = x40.wrapping_add(1u32);
			}
		}
		i1524a186ede64168(l, lid0, live);
		x42 = 0u32;
		't268: loop {
			if !(x42 < 8u32) { break; }
			if (((x37.wrapping_add((((352u32).wrapping_add((4u32).wrapping_mul(x42))) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
				return;
			}
			let t269 = x42;
			x42 = x42.wrapping_add(1u32);
		}
		x43 = id0760d95519e7ff2(l, lid0, live, t0.as_ptr(), arg2);
		x44 = iedeb8262966b3b5c(l, lid0, live, x43);
		x45 = i6874341529fc457a(l, lid0, live, x37, x44);
		x46 = 64u32;
		x47 = 0u32;
		x48 = 0u32;
		loop {
			if !(x48 < x44) { break; }
			x49 = x30.wrapping_add(x48);
			let t270 = iota(x49);
			let t271 = splat(x44);
			let t272: R<1> = R([vcltq_u32(t270[0], t271[0])]);
			let t273: R<1> = R([vandq_u32(live[0], t272[0])]);
			let mut t274: R<1> = t272;
			if any(&t273) {
				let t275: R<2>;
				let t276 = bits(&t273);
				if t276.count_ones() <= 2 {
					let mut t277 = [0u32; 32];
					let mut t278 = t276;
					while t278 != 0 {
						let j = t278.trailing_zeros() as usize;
						t278 &= t278 - 1;
						let t279 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x43, x49.wrapping_add(j as u32));
						let t280: u64 = t279 as u64;
						t277[j] = t280 as u32;
						t277[16 + j] = (t280 >> 32) as u32;
					}
					t275 = core::mem::transmute::<[u32; 32], R<2>>(t277);
				} else {
					t275 = iad27f547e8f12d89(l, lid0, t273, x43, t270);
				}
				let t281: R<1> = R([t275[0]]);
				let t282: R<1>;
				let t283 = bits(&t273);
				if t283.count_ones() <= 2 {
					let t284 = core::mem::transmute::<R<1>, [u32; 16]>(t281);
					let mut t285 = [0u32; 16];
					let mut t286 = t283;
					while t286 != 0 {
						let j = t286.trailing_zeros() as usize;
						t286 &= t286 - 1;
						let t287 = i3a2bcfc8cb4ea878(l, lid0, splat(u32::MAX), x38, t284[j]);
						t285[j] = t287;
					}
					t282 = core::mem::transmute::<[u32; 16], R<1>>(t285);
				} else {
					t282 = ie753be31fd6aa15a(l, lid0, t273, x38, t281);
				}
				let t288 = splat(4294967295u32);
				let t289: R<1> = R([vceqq_u32(t282[0], t288[0])]);
				t274 = R([vbslq_u32(t273[0], t289[0], t274[0])]);
			}
			x50 = t274;
			let mut t290 = Z1;
			let t291: R<1> = R([vandq_u32(live[0], x50[0])]);
			let t292: R<1> = R([vbicq_u32(live[0], x50[0])]);
			{
				let t293 = splat(1u32);
				t290 = R([vbslq_u32(t291[0], t293[0], t290[0])]);
			}
			{
				t290 = R([vbslq_u32(t292[0], t230[0], t290[0])]);
			}
			let t294 = i7c10261a91c95018(l, lid0, live, t290, x30, x31, shared);
			x47 = x47.wrapping_add(t294);
			x48 = x48.wrapping_add(x31);
		}
		let t295 = splat(x47);
		x47 = i6b52d316c7b8e66f(l, lid0, live, t295, x30, shared);
		x51 = t230;
		let t296: R<1> = R([vceqq_u32(t229[0], t230[0])]);
		let t297: R<1> = R([vandq_u32(live[0], t296[0])]);
		{
			let t298: R<1>;
			let t299 = bits(&t297);
			let mut t300 = [0u32; 16];
			let mut t301 = t299;
			while t301 != 0 {
				let j = t301.trailing_zeros() as usize;
				t301 &= t301 - 1;
				let t302 = if4a789fdf7d52a3e(l, lid0, x38, x47);
				t300[j] = t302;
			}
			t298 = core::mem::transmute::<[u32; 16], R<1>>(t300);
			x51 = R([vbslq_u32(t297[0], t298[0], x51[0])]);
		}
		x52 = i6b52d316c7b8e66f(l, lid0, live, x51, x30, shared);
		x53 = i882a268fddb8d7ab(l, lid0, live, x38, x47);
		let t303 = icdebbcf750390b4c(l, lid0, live, x38);
		let t304: u32;
		if ((x53) != (t303)) {
			t304 = 32u32.wrapping_add(4u32.wrapping_mul(x53));
		} else {
			t304 = 0u32;
		}
		x54 = t304;
		let t305: u64 = 384u64.wrapping_add((x38.wrapping_add(352usize) as *const u64).read_unaligned()).wrapping_add(x54 as u64).wrapping_add((x47.wrapping_sub(x52) as u64).wrapping_mul(x46 as u64));
		x55 = i9aee94724eddf553(l, lid0, live, arg5, 12u32, t305);
		let t306: u32;
		if x55 {
			t306 = 1u32;
		} else {
			t306 = 0u32;
		}
		let t307 = splat(t306);
		let t308 = i546f9f6ad91caeb2(l, lid0, live, t307, x30, x31, shared);
		let t309 = splat(t308);
		let t310 = i6b52d316c7b8e66f(l, lid0, live, t309, x30, shared);
		if ((t310) == (0u32)) {
			return;
		}
		if ((x54) != (0u32)) {
			i349f9384c1fb7243(l, lid0, live, x38, x53, x30, x31);
		}
		x56 = 384u32.wrapping_add((x38.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
		x57 = t230;
		x58 = t230;
		x59 = 0u32;
		loop {
			if !(x59 < x44) { break; }
			x60 = x30.wrapping_add(x59);
			x61 = t230;
			let t311 = splat(4294967295u32);
			x62 = t311;
			x63 = t230;
			let t312 = iota(x60);
			let t313 = splat(x44);
			let t314: R<1> = R([vcltq_u32(t312[0], t313[0])]);
			let t315: R<1> = R([vandq_u32(live[0], t314[0])]);
			if any(&t315) {
				let t316: R<2>;
				let t317 = bits(&t315);
				if t317.count_ones() <= 2 {
					let mut t318 = [0u32; 32];
					let mut t319 = t317;
					while t319 != 0 {
						let j = t319.trailing_zeros() as usize;
						t319 &= t319 - 1;
						let t320 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x43, x60.wrapping_add(j as u32));
						let t321: u64 = t320 as u64;
						t318[j] = t321 as u32;
						t318[16 + j] = (t321 >> 32) as u32;
					}
					t316 = core::mem::transmute::<[u32; 32], R<2>>(t318);
				} else {
					t316 = iad27f547e8f12d89(l, lid0, t315, x43, t312);
				}
				let t322: R<1> = R([t316[0]]);
				x61 = R([vbslq_u32(t315[0], t322[0], x61[0])]);
				let t323: R<1>;
				let t324 = bits(&t315);
				if t324.count_ones() <= 2 {
					let t325 = core::mem::transmute::<R<1>, [u32; 16]>(x61);
					let mut t326 = [0u32; 16];
					let mut t327 = t324;
					while t327 != 0 {
						let j = t327.trailing_zeros() as usize;
						t327 &= t327 - 1;
						let t328 = i3a2bcfc8cb4ea878(l, lid0, splat(u32::MAX), x38, t325[j]);
						t326[j] = t328;
					}
					t323 = core::mem::transmute::<[u32; 16], R<1>>(t326);
				} else {
					t323 = ie753be31fd6aa15a(l, lid0, t315, x38, x61);
				}
				x62 = R([vbslq_u32(t315[0], t323[0], x62[0])]);
				let t329: R<1>;
				if (4u32) == 4u32 && ((x60.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t315) {
					let t330 = (x37 as *const u8).add((x60.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
					t329 = R(core::array::from_fn(|r| vld1q_u32((t330 as *const u32).add(16 * r))));
				} else {
					let mut t331 = Z1;
					if ((x60.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t315) {
						let t332 = (x37 as *const u8).add((x60.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
						let t333 = (4u32 as usize) * 1;
						t331 = ldj_u32(|j| t332.add(j * t333) as *const u8);
					} else {
						let t334: R<1> = R([vmlaq_u32(vdupq_n_u32(x60.wrapping_mul(4u32).wrapping_add(400u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
						let t335 = ix_on(t315, t334);
						t331 = ld_u32(x37 as *const u8, t335, 1);
					}
					t329 = t331;
				}
				x63 = R([vbslq_u32(t315[0], t329[0], x63[0])]);
			}
			let t336: R<1> = R([vceqq_u32(x62[0], t311[0])]);
			let t337 = splat(x44);
			let t338: R<1> = R([vcltq_u32(t312[0], t337[0])]);
			x64 = R([vandq_u32(t338[0], t336[0])]);
			let mut t339 = Z1;
			let t340: R<1> = R([vandq_u32(live[0], x64[0])]);
			let t341: R<1> = R([vbicq_u32(live[0], x64[0])]);
			{
				let t342 = splat(1u32);
				t339 = R([vbslq_u32(t340[0], t342[0], t339[0])]);
			}
			{
				t339 = R([vbslq_u32(t341[0], t230[0], t339[0])]);
			}
			let t343 = id8f6ecd9da71ea73(l, lid0, live, t339, x30, x31, shared);
			let t344 = iota(0u32);
			let t345 = ix_on(live, t344);
			x65_0 = ld_u32((t343.as_ptr() as *const u8) as *const u8, t345, 8);
			let t346 = ix_on(live, t344);
			x65_4 = ld_u32((t343.as_ptr() as *const u8).wrapping_add(4) as *const u8, t346, 8);
			let t347 = id8f6ecd9da71ea73(l, lid0, live, x63, x30, x31, shared);
			let t348 = ix_on(live, t344);
			x66_0 = ld_u32((t347.as_ptr() as *const u8) as *const u8, t348, 8);
			let t349 = ix_on(live, t344);
			x66_4 = ld_u32((t347.as_ptr() as *const u8).wrapping_add(4) as *const u8, t349, 8);
			let t350 = splat(x52);
			let t351: R<1> = R([vcltq_u32(x58[0], t350[0])]);
			let mut t352 = Z1;
			let t353: R<1> = R([vandq_u32(live[0], t351[0])]);
			let t354: R<1> = R([vbicq_u32(live[0], t351[0])]);
			{
				let t355 = splat(x52);
				let t356: R<1> = R([vsubq_u32(t355[0], x58[0])]);
				let t357: R<1> = R([vcltq_u32(t356[0], x65_4[0])]);
				let mut t358 = Z1;
				let t359: R<1> = R([vandq_u32(t353[0], t357[0])]);
				let t360: R<1> = R([vbicq_u32(t353[0], t357[0])]);
				{
					let t361 = splat(x52);
					let t362: R<1> = R([vsubq_u32(t361[0], x58[0])]);
					t358 = R([vbslq_u32(t359[0], t362[0], t358[0])]);
				}
				{
					t358 = R([vbslq_u32(t360[0], x65_4[0], t358[0])]);
				}
				t352 = R([vbslq_u32(t353[0], t358[0], t352[0])]);
			}
			{
				t352 = R([vbslq_u32(t354[0], t230[0], t352[0])]);
			}
			x67 = t352;
			let t363: R<1> = R([vceqq_u32(t229[0], t230[0])]);
			let t364: R<1> = R([vandq_u32(live[0], t363[0])]);
			{
				x68 = 0u32;
				let mut t365 = t364;
				loop {
					let t366 = splat(x68);
					let t367: R<1> = R([vcltq_u32(t366[0], x67[0])]);
					t365 = R([vandq_u32(t365[0], t367[0])]);
					if !any(&t365) { break; }
					x69 = (x38.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
					if any(&t365) { (shared_x28.wrapping_add((1u32.wrapping_add(x68) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x69); }
					if any(&t365) { (x38.wrapping_add(376usize) as *mut u64).write_unaligned((x38.wrapping_add((x69.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() as u64); }
					let t368: R<1> = R([vandq_u32(t365[0], live[0])]);
					let t369 = x68;
					x68 = x68.wrapping_add(1u32);
				}
			}
			i1524a186ede64168(l, lid0, live);
			let t370 = splat(x44);
			let t371: R<1> = R([vcltq_u32(t312[0], t370[0])]);
			let t372: R<1> = R([vandq_u32(live[0], t371[0])]);
			if any(&t372) {
				x70 = R([vaddq_u32(x58[0], x65_0[0])]);
				let t373: R<1> = R([vcneq_u32(x62[0], t311[0])]);
				let mut t374 = Z1;
				let t375: R<1> = R([vandq_u32(t372[0], t373[0])]);
				let t376: R<1> = R([vbicq_u32(t372[0], t373[0])]);
				{
					t374 = R([vbslq_u32(t375[0], x62[0], t374[0])]);
				}
				if any(&t376) {
					let t377 = splat(x52);
					let t378: R<1> = R([vcltq_u32(x70[0], t377[0])]);
					let mut t379 = Z1;
					let t380: R<1> = R([vandq_u32(t376[0], t378[0])]);
					let t381: R<1> = R([vbicq_u32(t376[0], t378[0])]);
					if any(&t380) {
						let t382 = splat(1u32);
						let t383: R<1> = R([vaddq_u32(t382[0], x65_0[0])]);
						let t384 = ix_on(t380, t383);
						let t385 = shared_x28 as *const u32;
						let mut t386 = Z1;
						let t387 = words1(t384);
						t386 = ldj_u32(|j| t385.add(t387[j] as usize) as *const u8);
						t379 = R([vbslq_u32(t380[0], t386[0], t379[0])]);
					}
					{
						let t388 = splat(x52);
						let t389: R<1> = R([vsubq_u32(x70[0], t388[0])]);
						let t390 = splat(x46);
						let t391: R<1> = R([vmulq_u32(t389[0], t390[0])]);
						let t392 = splat(x56);
						let t393: R<1> = R([vaddq_u32(t392[0], t391[0])]);
						t379 = R([vbslq_u32(t381[0], t393[0], t379[0])]);
					}
					t374 = R([vbslq_u32(t376[0], t379[0], t374[0])]);
				}
				x71 = t374;
				x72 = R([vaddq_u32(x57[0], x66_0[0])]);
				let t394 = splat(4u32);
				let t395: R<1> = R([vaddq_u32(x71[0], t394[0])]);
				let t396 = words1(t395);
				stj_u32(t372, t230, |j| (x38 as *mut u8).add(t396[j] as usize * 1));
				x73 = 0u32;
				loop {
					if !(x73 < 4u32) { break; }
					let t397 = splat(0u16 as u32);
					let t398 = words1(x71);
					stj_u16(t372, t397, |j| (x38.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x73) as u64) as usize) as *mut u8).add(t398[j] as usize * 1));
					let t399 = x73;
					x73 = x73.wrapping_add(1u32);
				}
				let t400 = splat(24u32);
				let t401: R<1> = R([vaddq_u32(x71[0], t400[0])]);
				let t402 = splat(8u32);
				let t403 = words1(t401);
				stj_u32(t372, t402, |j| (x38 as *mut u8).add(t403[j] as usize * 1));
				let t404 = splat(28u32);
				let t405: R<1> = R([vaddq_u32(x71[0], t404[0])]);
				let t406 = words1(t405);
				stj_u32(t372, t230, |j| (x38 as *mut u8).add(t406[j] as usize * 1));
				x74 = 0u32;
				loop {
					if !(x74 < 8u32) { break; }
					let t407: R<1> = R([vaddq_u32(x72[0], x63[0])]);
					let t408: R<1>;
					let t409 = bits(&t372);
					if t409.count_ones() <= 2 {
						let t410 = core::mem::transmute::<R<1>, [u32; 16]>(t407);
						let mut t411 = [0u32; 16];
						let mut t412 = t409;
						while t412 != 0 {
							let j = t412.trailing_zeros() as usize;
							t412 &= t412 - 1;
							let t413 = id4852f5a57736384(l, lid0, splat(u32::MAX), x37, x44, x45, t410[j], x74);
							t411[j] = t413;
						}
						t408 = core::mem::transmute::<[u32; 16], R<1>>(t411);
					} else {
						t408 = i62bb23e3987d8d8f(l, lid0, t372, x37, x44, x45, t407, x74);
					}
					let t414: R<1>;
					let t415 = bits(&t372);
					if t415.count_ones() <= 2 {
						let t416 = core::mem::transmute::<R<1>, [u32; 16]>(x72);
						let mut t417 = [0u32; 16];
						let mut t418 = t415;
						while t418 != 0 {
							let j = t418.trailing_zeros() as usize;
							t418 &= t418 - 1;
							let t419 = id4852f5a57736384(l, lid0, splat(u32::MAX), x37, x44, x45, t416[j], x74);
							t417[j] = t419;
						}
						t414 = core::mem::transmute::<[u32; 16], R<1>>(t417);
					} else {
						t414 = i62bb23e3987d8d8f(l, lid0, t372, x37, x44, x45, x72, x74);
					}
					let t420: R<1> = R([vsubq_u32(t408[0], t414[0])]);
					let t421 = splat(32u32);
					let t422: R<1> = R([vaddq_u32(x71[0], t421[0])]);
					let t423 = splat(4u32.wrapping_mul(x74));
					let t424: R<1> = R([vaddq_u32(t422[0], t423[0])]);
					let t425 = words1(t424);
					stj_u32(t372, t420, |j| (x38 as *mut u8).add(t425[j] as usize * 1));
					let t426 = x74;
					x74 = x74.wrapping_add(1u32);
				}
				let t427 = words1(x71);
				stj_u32(t372, x61, |j| (x38 as *mut u8).add(t427[j] as usize * 1));
				let t428: R<1> = R([vandq_u32(t372[0], x64[0])]);
				if any(&t428) {
					i21ebaf69a2308f27(l, lid0, t428, x38, x71);
				}
			}
			x58 = R([vaddq_u32(x58[0], x65_4[0])]);
			x57 = R([vaddq_u32(x57[0], x66_4[0])]);
			i1524a186ede64168(l, lid0, live);
			x59 = x59.wrapping_add(x31);
		}
		let t429: R<1> = R([vceqq_u32(t229[0], t230[0])]);
		let t430: R<1> = R([vandq_u32(live[0], t429[0])]);
		{
			if any(&t430) { (x38.wrapping_add(368usize) as *mut u64).write_unaligned((x38.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(x47 as u64)); }
			if ((x47) > (x52)) {
				if any(&t430) { (x38.wrapping_add(352usize) as *mut u64).write_unaligned(x56.wrapping_add(x47.wrapping_sub(x52).wrapping_mul(x46)).wrapping_sub(384u32) as u64); }
			}
		}
	}
}

/// `fx_lo`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a59188e17211526(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 256);
	let t3 = splat(8u32);
	let t4: R<1> = R([vmulq_u32(t3[0], x1[0])]);
	let t5 = splat(384u32);
	let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = t2 + cat_w(t7, Z1);
	res = lda_u32(t8, live);
	return res;
}

/// `wave_head_header_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a7ac93a7c5a1bc4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ukl_tg_reduce64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a892617d46a491e(l: &Launch, lid0: u32, x0: u32, mut x1: R<2>, x2: u32, x3: u32, shared_x4: *const u8) -> R<2> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x5 = x2 & 15u32;
	x6 = x2 >> 4;
	x7 = x3.checked_div(16u32).unwrap_or(0);
	x8 = 1u32;
	loop {
		if !(x8 < 16u32) { break; }
		let t0 = i662b0223043f9759(l, lid0, x1, x8);
		x1 = core::mem::transmute::<[[u32; 16]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::ukl_reduce64(::rerail_ukl_lanes::every::<16>(), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(x0), ::rerail_ukl_lanes::of64::<u64, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(x1)), ::rerail_ukl_lanes::of64::<u64, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t0)))));
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if ((x7) <= (1u32)) {
		res = x1;
		return res;
	}
	if (((x5) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x5) as u64) || ((0u32) as u64) > ((x5) as u64 + 15))) {
	} else {
		let t1 = iota(x5);
		let t2 = Z1;
		let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			let t5: R<1> = R([x1[0]]);
			let t6 = bits(&t4);
			if t6 != 0 {
			    let j = 31 - t6.leading_zeros() as usize;
			    (shared_x4.wrapping_add((2u32.wrapping_mul(x6) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t5)[j]);
			}
			let t7 = shr64(x1, 32u64 as u32);
			let t8: R<1> = R([t7[0]]);
			let t9 = bits(&t4);
			if t9 != 0 {
			    let j = 31 - t9.leading_zeros() as usize;
			    (shared_x4.wrapping_add((2u32.wrapping_mul(x6).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t8)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x9 = ((shared_x4.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((shared_x4.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
	x10 = 1u32;
	loop {
		if !(x10 < x7) { break; }
		x9 = ::rerail_ukl_lanes::lib_ukl::ukl_reduce64(::rerail_ukl_lanes::every::<16>(), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(x0), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 16>(x9), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 16>(((shared_x4.wrapping_add((2u32.wrapping_mul(x10).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((shared_x4.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64))).0;
		let t10 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	res = splat64(x9);
	return res;
}

/// `sk_page_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a973df47c4d60b2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: u64) -> R<1> {
	let mut x3 = Z1;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ifc23fee657993e91(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = ix_on(live, x3);
		let t5 = x0.wrapping_add(2384usize) as *const u32;
		let mut t6 = Z1;
		let t7 = words1(t4);
		t6 = ldj_u32(|j| t5.add(t7[j] as usize) as *const u8);
		x4 = cat_w(lo(t6), Z1);
		let t8 = eq64(x4, splat64(0u64));
		let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
		{
			let t10 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
			if any(&t9) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(1u64)); }
		}
		let t11 = splat64(2u64) * x4;
		let t12 = t11 * splat64(x2);
		let t13 = t12 + splat64(x2.wrapping_mul(x2));
		let t14 = splat64((x0.wrapping_add(40usize) as *const u64).read_unaligned()) + t13;
		let t15 = core::mem::transmute::<R<2>, [u32; 32]>(t14);
		let t16 = bits(&live);
		if t16 != 0 { let j = 31 - t16.leading_zeros() as usize; (x0.wrapping_add(40usize) as *mut u64).write_unaligned((t15[16 + j] as u64) << 32 | t15[j] as u64); }
		let t17 = ix_on(live, x3);
		let t18 = x0.wrapping_add(2384usize) as *const u32;
		let mut t19 = Z1;
		let t20 = words1(t17);
		t19 = ldj_u32(|j| t18.add(t20[j] as usize) as *const u8);
		let t21 = splat(x2 as u32);
		let t22: R<1> = R([vaddq_u32(t19[0], t21[0])]);
		let t23 = words1(x3);
		stj_u32(live, t22, |j| (x0.wrapping_add(2384usize) as *mut u32).add(t23[j] as usize) as *mut u8);
		let t24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t24[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `enc_end_field`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9aadf7d144cc37b5(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32, x2: u32) -> u32 {
	let mut x3: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x3 = (x0 as u64).wrapping_mul(64u64).wrapping_add(63u64).checked_div(x1 as u64).unwrap_or(0).wrapping_add(1u64);
	let t0: u32;
	if ((x3) < (((x2) as u64))) {
		t0 = x3 as u32;
	} else {
		t0 = x2;
	}
	res = t0;
	return res;
}

/// `own_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9acac1bd600d26a4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: *const u8, x4: R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x6 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i4051357b1f9f6a98(l, lid0, live, x3, x4);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x5 = i578f9ff1ebbafa9d(l, lid0, live, x3, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5: R<1> = R([vcneq_u32(x6[0], x2[0])]);
			t4 = R([vandq_u32(t4[0], t5[0])]);
			if !any(&t4) { break; }
			let t6 = i87cf572f39f39ab4(l, lid0, t4, x0, x6);
			let t7 = ia0b6dcd1e46a5f80(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3, x5, x4);
			let t8: R<1> = R([vandq_u32(t4[0], t7[0])]);
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t8[0], t9[0], res[0])]);
				live = R([vbicq_u32(live[0], t8[0])]);
			}
			let t10: R<1> = R([vandq_u32(t4[0], live[0])]);
			if any(&t10) {
				let t11 = iota(0u32);
				let t12 = ix_on(t10, t11);
				x6 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t12, 80);
			}
			let t13: R<1> = R([vandq_u32(t4[0], live[0])]);
			t4 = R([vandq_u32(t4[0], live[0])]);
		}
		if any(&live) {
			let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `reach`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9aee94724eddf553(l: &Launch, lid0: u32, k: R<1>, arg5: *const u8, x1: u32, x2: u64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	if ((x2) <= ((((arg5.wrapping_add((((x1) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64))) {
		res = 1i32 != 0;
		return res;
	}
	let t0: u32;
	if ((x2) > (4294967295u64)) {
		t0 = 4294967295u32;
	} else {
		t0 = x2 as u32;
	}
	let t1 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_max(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 16>(arg5.wrapping_add((30u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(t0))));
	(arg5.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	res = 0i32 != 0;
	return res;
}

/// `delta_work`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b06c6fc5c7d5fe9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> *const u8 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize).wrapping_add(160usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(8usize).wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(8usize).wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a5: *const u8 = (x0.wrapping_add(8usize).wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a6: *const u8 = (x0.wrapping_add(8usize).wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a7: *const u8 = (x0.wrapping_add(8usize).wrapping_add(40usize) as *const *const u8).read_unaligned();
    let a8: *const u8 = (x0.wrapping_add(8usize).wrapping_add(48usize) as *const *const u8).read_unaligned();
    let a9: *const u8 = (x0.wrapping_add(8usize).wrapping_add(56usize) as *const *const u8).read_unaligned();
    let a10: *const u8 = (x0.wrapping_add(8usize).wrapping_add(64usize) as *const *const u8).read_unaligned();
    let a11: *const u8 = (x0.wrapping_add(8usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a12: *const u8 = (x0.wrapping_add(8usize).wrapping_add(80usize) as *const *const u8).read_unaligned();
    let a13: *const u8 = (x0.wrapping_add(8usize).wrapping_add(88usize) as *const *const u8).read_unaligned();
    let a14: *const u8 = (x0.wrapping_add(8usize).wrapping_add(96usize) as *const *const u8).read_unaligned();
    let a15: *const u8 = (x0.wrapping_add(8usize).wrapping_add(104usize) as *const *const u8).read_unaligned();
    let a16: *const u8 = (x0.wrapping_add(8usize).wrapping_add(112usize) as *const *const u8).read_unaligned();
    let a17: *const u8 = (x0.wrapping_add(8usize).wrapping_add(120usize) as *const *const u8).read_unaligned();
    let a18: *const u8 = (x0.wrapping_add(8usize).wrapping_add(128usize) as *const *const u8).read_unaligned();
    let a19: *const u8 = (x0.wrapping_add(8usize).wrapping_add(136usize) as *const *const u8).read_unaligned();
    let a20: *const u8 = (x0.wrapping_add(8usize).wrapping_add(144usize) as *const *const u8).read_unaligned();
    let a21: *const u8 = (x0.wrapping_add(8usize).wrapping_add(152usize) as *const *const u8).read_unaligned();
	let mut x1: u64 = 0;
	let mut x2: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	x1 = (a0 as *const u64).read_unaligned();
	x2 = a0.wrapping_add(8usize).wrapping_add(x1.wrapping_sub(1u64).wrapping_mul(32u64) as usize);
	let mut t0: bool = x1 == 0u64;
	if !t0 {
		t0 = (x2 as *const u32).read_unaligned() != 4294967295u32;
	}
	if t0 {
		res = 0u64 as u64 as usize as *const u8;
		return res;
	}
	let t1: *const u8;
	if (((a1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
		t1 = (a2 as usize).wrapping_sub((((a1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
	} else {
		let t2: *const u8;
		if (((a1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
			t2 = 0u64 as u64 as usize as *const u8;
		} else {
			let t3: *const u8;
			if (((a1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
				t3 = (a3 as usize).wrapping_sub((((a1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
			} else {
				let t4: *const u8;
				if (((a1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
					t4 = 0u64 as u64 as usize as *const u8;
				} else {
					let t5: *const u8;
					if (((a1.wrapping_add((4u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
						t5 = (a4 as usize).wrapping_sub((((a1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
					} else {
						let t6: *const u8;
						if (((a1.wrapping_add((4u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
							t6 = 0u64 as u64 as usize as *const u8;
						} else {
							let t7: *const u8;
							if (((a1.wrapping_add((6u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
								t7 = (a5 as usize).wrapping_sub((((a1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
							} else {
								let t8: *const u8;
								if (((a1.wrapping_add((6u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
									t8 = 0u64 as u64 as usize as *const u8;
								} else {
									let t9: *const u8;
									if (((a1.wrapping_add((8u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
										t9 = (a6 as usize).wrapping_sub((((a1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
									} else {
										let t10: *const u8;
										if (((a1.wrapping_add((8u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
											t10 = 0u64 as u64 as usize as *const u8;
										} else {
											let t11: *const u8;
											if (((a1.wrapping_add((10u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
												t11 = (a7 as usize).wrapping_sub((((a1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
											} else {
												let t12: *const u8;
												if (((a1.wrapping_add((10u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
													t12 = 0u64 as u64 as usize as *const u8;
												} else {
													let t13: *const u8;
													if (((a1.wrapping_add((12u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
														t13 = (a8 as usize).wrapping_sub((((a1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
													} else {
														let t14: *const u8;
														if (((a1.wrapping_add((12u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
															t14 = 0u64 as u64 as usize as *const u8;
														} else {
															let t15: *const u8;
															if (((a1.wrapping_add((14u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
																t15 = (a9 as usize).wrapping_sub((((a1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
															} else {
																let t16: *const u8;
																if (((a1.wrapping_add((14u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																	t16 = 0u64 as u64 as usize as *const u8;
																} else {
																	let t17: *const u8;
																	if (((a1.wrapping_add((16u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
																		t17 = (a10 as usize).wrapping_sub((((a1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																	} else {
																		let t18: *const u8;
																		if (((a1.wrapping_add((16u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																			t18 = 0u64 as u64 as usize as *const u8;
																		} else {
																			let t19: *const u8;
																			if (((a1.wrapping_add((18u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
																				t19 = (a11 as usize).wrapping_sub((((a1.wrapping_add(19u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																			} else {
																				let t20: *const u8;
																				if (((a1.wrapping_add((18u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																					t20 = 0u64 as u64 as usize as *const u8;
																				} else {
																					let t21: *const u8;
																					if (((a1.wrapping_add((20u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
																						t21 = (a12 as usize).wrapping_sub((((a1.wrapping_add(21u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																					} else {
																						let t22: *const u8;
																						if (((a1.wrapping_add((20u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																							t22 = 0u64 as u64 as usize as *const u8;
																						} else {
																							let t23: *const u8;
																							if (((a1.wrapping_add((22u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
																								t23 = (a13 as usize).wrapping_sub((((a1.wrapping_add(23u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																							} else {
																								let t24: *const u8;
																								if (((a1.wrapping_add((22u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																									t24 = 0u64 as u64 as usize as *const u8;
																								} else {
																									let t25: *const u8;
																									if (((a1.wrapping_add((24u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
																										t25 = (a14 as usize).wrapping_sub((((a1.wrapping_add(25u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																									} else {
																										let t26: *const u8;
																										if (((a1.wrapping_add((24u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																											t26 = 0u64 as u64 as usize as *const u8;
																										} else {
																											let t27: *const u8;
																											if (((a1.wrapping_add((26u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
																												t27 = (a15 as usize).wrapping_sub((((a1.wrapping_add(27u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																											} else {
																												let t28: *const u8;
																												if (((a1.wrapping_add((26u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																													t28 = 0u64 as u64 as usize as *const u8;
																												} else {
																													let t29: *const u8;
																													if (((a1.wrapping_add((28u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
																														t29 = (a16 as usize).wrapping_sub((((a1.wrapping_add(29u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																													} else {
																														let t30: *const u8;
																														if (((a1.wrapping_add((28u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																															t30 = 0u64 as u64 as usize as *const u8;
																														} else {
																															let t31: *const u8;
																															if (((a1.wrapping_add((30u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
																																t31 = (a17 as usize).wrapping_sub((((a1.wrapping_add(31u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																															} else {
																																let t32: *const u8;
																																if (((a1.wrapping_add((30u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																	t32 = 0u64 as u64 as usize as *const u8;
																																} else {
																																	let t33: *const u8;
																																	if (((a1.wrapping_add((32u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
																																		t33 = (a18 as usize).wrapping_sub((((a1.wrapping_add(33u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																																	} else {
																																		let t34: *const u8;
																																		if (((a1.wrapping_add((32u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																			t34 = 0u64 as u64 as usize as *const u8;
																																		} else {
																																			let t35: *const u8;
																																			if (((a1.wrapping_add((34u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
																																				t35 = (a19 as usize).wrapping_sub((((a1.wrapping_add(35u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																																			} else {
																																				let t36: *const u8;
																																				if (((a1.wrapping_add((34u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																					t36 = 0u64 as u64 as usize as *const u8;
																																				} else {
																																					let t37: *const u8;
																																					if (((a1.wrapping_add((36u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
																																						t37 = (a20 as usize).wrapping_sub((((a1.wrapping_add(37u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																																					} else {
																																						let t38: *const u8;
																																						if (((a1.wrapping_add((36u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																							t38 = 0u64 as u64 as usize as *const u8;
																																						} else {
																																							let t39: *const u8;
																																							if (((a1.wrapping_add((38u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (((((x2.wrapping_add(16usize) as *const u64).read_unaligned()).wrapping_shr((32u64) as u32)) as u32))) {
																																								t39 = (a21 as usize).wrapping_sub((((a1.wrapping_add(39u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8;
																																							} else {
																																								let t40: *const u8;
																																								if (((a1.wrapping_add((38u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																									t40 = 0u64 as u64 as usize as *const u8;
																																								} else {
																																									t40 = 0u64 as u64 as usize as *const u8;
																																								}
																																								t39 = t40;
																																							}
																																							t38 = t39;
																																						}
																																						t37 = t38;
																																					}
																																					t36 = t37;
																																				}
																																				t35 = t36;
																																			}
																																			t34 = t35;
																																		}
																																		t33 = t34;
																																	}
																																	t32 = t33;
																																}
																																t31 = t32;
																															}
																															t30 = t31;
																														}
																														t29 = t30;
																													}
																													t28 = t29;
																												}
																												t27 = t28;
																											}
																											t26 = t27;
																										}
																										t25 = t26;
																									}
																									t24 = t25;
																								}
																								t23 = t24;
																							}
																							t22 = t23;
																						}
																						t21 = t22;
																					}
																					t20 = t21;
																				}
																				t19 = t20;
																			}
																			t18 = t19;
																		}
																		t17 = t18;
																	}
																	t16 = t17;
																}
																t15 = t16;
															}
															t14 = t15;
														}
														t13 = t14;
													}
													t12 = t13;
												}
												t11 = t12;
											}
											t10 = t11;
										}
										t9 = t10;
									}
									t8 = t9;
								}
								t7 = t8;
							}
							t6 = t7;
						}
						t5 = t6;
					}
					t4 = t5;
				}
				t3 = t4;
			}
			t2 = t3;
		}
		t1 = t2;
	}
	res = t1.wrapping_add((((x2.wrapping_add(16usize) as *const u64).read_unaligned() as u32) as u64) as usize).wrapping_add(320usize);
	return res;
}

/// `consolidate_sketch_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b085b4eb326aad2(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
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
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 16];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 16];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = ib5556fc1c804217e(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ib5556fc1c804217e(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					idc2664276807d1d5(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `span_at`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b1c3f4b861184ea(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(!x2.wrapping_sub(1u32));
	let t1: R<1> = R([vandq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([x1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5 = sx64(t4);
	let t6 = t5 * splat64((x2 as i64) as u64);
	let t7: R<1> = R([t1[0]]);
	let t8 = cat_w(t7, Z1) + t6;
	res = R([t8[0]]);
	return res;
}

/// `st_neg`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b718872bf565273(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5: R<1> = R([vshlq_u32(t4[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	let t6 = splat(1u32);
	let t7: R<1> = R([vandq_u32(t5[0], t6[0])]);
	let t8 = Z1;
	res = R([vcneq_u32(t7[0], t8[0])]);
	return res;
}

/// `sk_group_add_own_rows`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9bac68fae6846142(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) {
	let mut x5: u32 = 0;
	let mut live = k;
	x5 = x3;
	loop {
		if !(x5 < x4) { break; }
		let t0 = i58919b68fd25ffa7(l, lid0, live, x1, x5, x2);
		ibfb766d4646db05c(l, lid0, live, x0, t0, 1u64);
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
}

/// `wave_head_write_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9bc876b28d4ed830(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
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
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 16];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 16];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = if5c3915f60ca47a5(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = if5c3915f60ca47a5(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					idc2664276807d1d5(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `rec_b`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9be79de6207788fc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(92usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(2u32.wrapping_mul(x1).wrapping_add(x2).wrapping_mul(a1).wrapping_add(x3).wrapping_mul(64u32));
	return res;
}

