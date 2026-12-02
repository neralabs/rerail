//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_lower`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i42fac0b98b9dc8a6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x15: bool = false;
	let mut x28: u32 = 0;
	let mut x35: u32 = 0;
	let mut x46: u32 = 0;
	let mut x55: u32 = 0;
	let mut x65: u32 = 0;
	let mut x73: u32 = 0;
	let [mut x8, mut x11, mut x12, mut x13, mut x14, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x27, mut x29, mut x31, mut x32, mut x33, mut x34, mut x36, mut x41, mut x42, mut x43, mut x44, mut x45, mut x47, mut x49, mut x50, mut x51, mut x52, mut x53, mut x54, mut x56, mut x57, mut x58, mut x59, mut x60, mut x62, mut x63, mut x64, mut x66, mut x68, mut x69, mut x70, mut x71, mut x72, mut x74, mut x76, mut x77, mut x78, mut x79] = [Z1; 50];
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x16, mut x17, mut x25, mut x26, mut x30, mut x37, mut x38, mut x39, mut x40, mut x48, mut x61, mut x67, mut x75] = [Z2; 18];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i649cf44627ba54aa(l, lid0, live, x0, x2);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = Z1;
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = splat64(a0 as usize as u64);
		let t6 = splat(a1);
		let t7 = iota(x2);
		let t8 = Z1;
		x5 = i35c2d45e0abb7129(l, lid0, live, t5, t6, t7, t8);
		let t9 = splat(1u32);
		x6 = i35c2d45e0abb7129(l, lid0, live, t5, t6, t7, t9);
		let t10 = splat(2u32);
		x7 = i35c2d45e0abb7129(l, lid0, live, t5, t6, t7, t10);
		x8 = iec2ec8e54707aa58(l, lid0, live, x0, x1, x5, x6);
		let t11: R<2>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 32];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 23u32);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[16 + j] = (t16 >> 32) as u32;
			}
			t11 = core::mem::transmute::<[u32; 32], R<2>>(t13);
		} else {
			let t17 = i33c18fc931fb820f(l, lid0, live, x1, 23u32);
			t11 = splat64(t17 as u64);
		}
		x9 = t11;
		let t18: R<2>;
		let t19 = bits(&live);
		if t19.count_ones() <= 2 {
			let mut t20 = [0u32; 32];
			let mut t21 = t19;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 22u32);
				let t23: u64 = t22 as u64;
				t20[j] = t23 as u32;
				t20[16 + j] = (t23 >> 32) as u32;
			}
			t18 = core::mem::transmute::<[u32; 32], R<2>>(t20);
		} else {
			let t24 = i33c18fc931fb820f(l, lid0, live, x1, 22u32);
			t18 = splat64(t24 as u64);
		}
		x10 = t18;
		x11 = t1;
		x12 = t1;
		x13 = t8;
		x14 = t8;
		x15 = 1i32 != 0;
		let t25 = splat64(0i64 as u64);
		x16 = t25;
		x17 = t25;
		let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x18 = i51d611231c342a04(l, lid0, live, x0, x5, x6, t26, t25, t25);
		let mut t27 = live;
		loop {
			let t28: R<1> = R([vcneq_u32(x18[0], t1[0])]);
			t27 = R([vandq_u32(t27[0], t28[0])]);
			if !any(&t27) { break; }
			x16 = i7d19448374910ed6(l, lid0, t27, x0, x18);
			x17 = i4482cd6f36c0d1a2(l, lid0, t27, x0, x18);
			x15 = 0i32 != 0;
			let t29 = splat(a2);
			let t30 = splat(4u32);
			let t31 = i35c2d45e0abb7129(l, lid0, t27, t5, t29, x18, t30);
			let t32 = ne64(t31, x9);
			let t33: R<1> = R([vandq_u32(t27[0], t32[0])]);
			{
				let t34 = x14;
				x14 = R([vsubq_u32(x14[0], t33[0])]);
				let t35 = splat(x3);
				let t36: R<1> = R([vceqq_u32(x14[0], t35[0])]);
				let t37: R<1> = R([vandq_u32(vdupq_n_u32(if x3 > 0u32 { u32::MAX } else { 0 }), t36[0])]);
				let t38: R<1> = R([vandq_u32(t33[0], t37[0])]);
				{
					x11 = R([vbslq_u32(t38[0], x18[0], x11[0])]);
					x12 = R([vbslq_u32(t38[0], x13[0], x12[0])]);
				}
			}
			let t39 = x13;
			x13 = R([vsubq_u32(x13[0], t27[0])]);
			let t40: R<1> = R([vandq_u32(t27[0], live[0])]);
			let t41 = splat(if x15 { u32::MAX } else { 0 });
			x18 = i51d611231c342a04(l, lid0, t40, x0, x5, x6, t41, x16, x17);
		}
		let t42: R<1> = R([vmvnq_u32(x8[0])]);
		let t43: R<1> = R([vaddq_u32(x14[0], t9[0])]);
		let t44 = splat(x3);
		let t45: R<1> = R([vceqq_u32(t44[0], t43[0])]);
		x19 = R([vandq_u32(t42[0], t45[0])]);
		let t46 = splat64(((-1i32) as i64) as u64);
		let t47 = splat64(((-1i32) as i64) as u64);
		x20 = ibc0de9185dc3a746(l, lid0, live, x0, x5, x6, t46, t47);
		let t48: R<1> = R([x5[0]]);
		let t49: R<1> = R([vaddq_u32(x4[0], t8[0])]);
		let t50 = words1(t49);
		stj_u32(live, t48, |j| (x1 as *mut u8).add(t50[j] as usize * 1));
		let t51: R<1> = R([x6[0]]);
		let t52 = splat(4u32);
		let t53: R<1> = R([vaddq_u32(x4[0], t52[0])]);
		let t54 = words1(t53);
		stj_u32(live, t51, |j| (x1 as *mut u8).add(t54[j] as usize * 1));
		let t55: R<1> = R([x7[0]]);
		let t56 = splat(8u32);
		let t57: R<1> = R([vaddq_u32(x4[0], t56[0])]);
		let t58 = words1(t57);
		stj_u32(live, t55, |j| (x1 as *mut u8).add(t58[j] as usize * 1));
		let t59 = i3aa00e8cb1c20754(l, lid0, live, x0, x5);
		let t60 = splat(12u32);
		let t61: R<1> = R([vaddq_u32(x4[0], t60[0])]);
		let t62 = words1(t61);
		stj_u32(live, t59, |j| (x1 as *mut u8).add(t62[j] as usize * 1));
		let t63 = splat(16u32);
		let t64: R<1> = R([vaddq_u32(x4[0], t63[0])]);
		let t65 = words1(t64);
		stj_u32(live, x12, |j| (x1 as *mut u8).add(t65[j] as usize * 1));
		let mut t66 = Z1;
		let t67: R<1> = R([vandq_u32(live[0], x8[0])]);
		let t68: R<1> = R([vbicq_u32(live[0], x8[0])]);
		{
			t66 = R([vbslq_u32(t67[0], t8[0], t66[0])]);
		}
		{
			let mut t69 = Z1;
			let t70: R<1> = R([vandq_u32(t68[0], x19[0])]);
			let t71: R<1> = R([vbicq_u32(t68[0], x19[0])]);
			{
				t69 = R([vbslq_u32(t70[0], t10[0], t69[0])]);
			}
			{
				t69 = R([vbslq_u32(t71[0], t9[0], t69[0])]);
			}
			t66 = R([vbslq_u32(t68[0], t69[0], t66[0])]);
		}
		let t72 = splat(20u32);
		let t73: R<1> = R([vaddq_u32(x4[0], t72[0])]);
		let t74 = words1(t73);
		stj_u32(live, t66, |j| (x1 as *mut u8).add(t74[j] as usize * 1));
		let mut t75 = Z1;
		let t76: R<1> = R([vandq_u32(live[0], x19[0])]);
		let t77: R<1> = R([vbicq_u32(live[0], x19[0])]);
		{
			t75 = R([vbslq_u32(t76[0], t9[0], t75[0])]);
		}
		{
			t75 = R([vbslq_u32(t77[0], t8[0], t75[0])]);
		}
		let t78: R<1> = R([vaddq_u32(x13[0], t75[0])]);
		let t79 = splat(24u32);
		let t80: R<1> = R([vaddq_u32(x4[0], t79[0])]);
		let t81 = words1(t80);
		stj_u32(live, t78, |j| (x1 as *mut u8).add(t81[j] as usize * 1));
		let t82 = splat(28u32);
		let t83: R<1> = R([vaddq_u32(x4[0], t82[0])]);
		let t84 = words1(t83);
		stj_u32(live, t8, |j| (x1 as *mut u8).add(t84[j] as usize * 1));
		let t85 = splat(32u32);
		let t86: R<1> = R([vaddq_u32(x4[0], t85[0])]);
		let t87 = words1(t86);
		stj_u32(live, x20, |j| (x1 as *mut u8).add(t87[j] as usize * 1));
		let t88 = splat(36u32);
		let t89: R<1> = R([vaddq_u32(x4[0], t88[0])]);
		let t90 = words1(t89);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t90[j] as usize * 1));
		let t91 = splat(40u32);
		let t92: R<1> = R([vaddq_u32(x4[0], t91[0])]);
		let t93 = splat(x3);
		let t94 = words1(t92);
		stj_u32(live, t93, |j| (x1 as *mut u8).add(t94[j] as usize * 1));
		let t95 = splat(44u32);
		let t96: R<1> = R([vaddq_u32(x4[0], t95[0])]);
		let t97 = words1(t96);
		stj_u32(live, t8, |j| (x1 as *mut u8).add(t97[j] as usize * 1));
		x21 = t60;
		x22 = t8;
		x23 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x25 = t25;
		x26 = t25;
		let t98: R<1> = R([vandq_u32(live[0], x19[0])]);
		if any(&t98) {
			let t99: R<1> = R([vmulq_u32(t52[0], x21[0])]);
			let t100: R<1> = R([vaddq_u32(x4[0], t99[0])]);
			let t101 = splat(7u32);
			let t102 = words1(t100);
			stj_u32(t98, t101, |j| (x1 as *mut u8).add(t102[j] as usize * 1));
			let t103: R<1> = R([x7[0]]);
			let t104: R<1> = R([vaddq_u32(x21[0], t9[0])]);
			let t105: R<1> = R([vmulq_u32(t52[0], t104[0])]);
			let t106: R<1> = R([vaddq_u32(x4[0], t105[0])]);
			let t107 = words1(t106);
			stj_u32(t98, t103, |j| (x1 as *mut u8).add(t107[j] as usize * 1));
			let t108: R<1> = R([vaddq_u32(x21[0], t10[0])]);
			let t109: R<1> = R([vmulq_u32(t52[0], t108[0])]);
			let t110: R<1> = R([vaddq_u32(x4[0], t109[0])]);
			let t111 = words1(t110);
			stj_u32(t98, x20, |j| (x1 as *mut u8).add(t111[j] as usize * 1));
			let t112 = splat(3u32);
			let t113: R<1> = R([vaddq_u32(x21[0], t112[0])]);
			let t114: R<1> = R([vmulq_u32(t52[0], t113[0])]);
			let t115: R<1> = R([vaddq_u32(x4[0], t114[0])]);
			let t116 = splat(511u32);
			let t117 = words1(t115);
			stj_u32(t98, t116, |j| (x1 as *mut u8).add(t117[j] as usize * 1));
			let t118: R<1> = R([vaddq_u32(x21[0], t52[0])]);
			let t119: R<1> = R([vmulq_u32(t52[0], t118[0])]);
			let t120: R<1> = R([vaddq_u32(x4[0], t119[0])]);
			let t121 = words1(t120);
			stj_u32(t98, t1, |j| (x1 as *mut u8).add(t121[j] as usize * 1));
			let t122 = splat(5u32);
			let t123: R<1> = R([vaddq_u32(x21[0], t122[0])]);
			let t124: R<1> = R([vmulq_u32(t52[0], t123[0])]);
			let t125: R<1> = R([vaddq_u32(x4[0], t124[0])]);
			let t126 = words1(t125);
			stj_u32(t98, t1, |j| (x1 as *mut u8).add(t126[j] as usize * 1));
			let t127 = splat(6u32);
			let t128: R<1> = R([vaddq_u32(x21[0], t127[0])]);
			let t129: R<1> = R([vmulq_u32(t52[0], t128[0])]);
			let t130: R<1> = R([vaddq_u32(x4[0], t129[0])]);
			let t131 = words1(t130);
			stj_u32(t98, t8, |j| (x1 as *mut u8).add(t131[j] as usize * 1));
			x27 = t8;
			x28 = 0u32;
			let mut t132 = t98;
			loop {
				let t133 = splat(x28);
				let t134: R<1> = R([vcltq_u32(t133[0], x20[0])]);
				t132 = R([vandq_u32(t132[0], t134[0])]);
				if !any(&t132) { break; }
				let t135 = splat64(((-1i32) as i64) as u64);
				let t136 = splat64(((-1i32) as i64) as u64);
				let t137 = splat(x28);
				x29 = ic410caec45c8c914(l, lid0, t132, x0, x5, x6, t135, t136, t137);
				let t138: R<1> = R([vceqq_u32(x29[0], t1[0])]);
				let t139: R<1> = R([vandq_u32(t132[0], t138[0])]);
				{
					res = R([vbslq_u32(t139[0], t56[0], res[0])]);
					live = R([vbicq_u32(live[0], t139[0])]);
				}
				let t140: R<1> = R([vandq_u32(t132[0], live[0])]);
				if any(&t140) {
					let t141 = cat_w(lo(x29), Z1);
					x31 = ia3b0d74f9fa584b0(l, lid0, t140, x0, x5, t141, &mut x30);
					x32 = t8;
					let t142: R<1> = R([vaddq_u32(x21[0], t56[0])]);
					let t143 = splat(4u32.wrapping_mul(x28));
					x33 = R([vaddq_u32(t142[0], t143[0])]);
					let t144: R<1> = R([vmulq_u32(t52[0], x33[0])]);
					let t145: R<1> = R([vaddq_u32(x4[0], t144[0])]);
					let t146 = words1(t145);
					stj_u32(t140, t8, |j| (x1 as *mut u8).add(t146[j] as usize * 1));
					let t147: R<1> = R([vceqq_u32(x31[0], t9[0])]);
					let t148: R<1> = R([vandq_u32(t140[0], t147[0])]);
					if any(&t148) {
						let t149: R<1>;
						let t150 = bits(&t148);
						if t150.count_ones() <= 2 {
							let t151 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
							let t152 = core::mem::transmute::<R<1>, [u32; 16]>(x33);
							let t153 = core::mem::transmute::<R<2>, [u32; 32]>(x30);
							let mut t154 = [0u32; 16];
							let mut t155 = t150;
							while t155 != 0 {
								let j = t155.trailing_zeros() as usize;
								t155 &= t155 - 1;
								let t156 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t151[j], t152[j], ((t153[16 + j] as u64) << 32 | t153[j] as u64) as i64);
								t154[j] = t156;
							}
							t149 = core::mem::transmute::<[u32; 16], R<1>>(t154);
						} else {
							t149 = ib4ba6d4e10d9f135(l, lid0, t148, x1, x4, x33, x30);
						}
						x34 = t149;
						let t157: R<1> = R([vcneq_u32(x34[0], t1[0])]);
						let t158: R<1> = R([vandq_u32(t148[0], t157[0])]);
						if any(&t158) {
							x31 = R([vbslq_u32(t158[0], t112[0], x31[0])]);
							let t159: R<1> = R([vaddq_u32(x34[0], t9[0])]);
							let t160: R<1> = R([vmulq_u32(t52[0], t159[0])]);
							let t161: R<1> = R([vaddq_u32(x4[0], t160[0])]);
							let t162 = ix_on(t158, t161);
							let t163 = ld_u32(x1 as *const u8, t162, 1);
							x32 = R([vbslq_u32(t158[0], t163[0], x32[0])]);
						}
						let t164: R<1> = R([vbicq_u32(t148[0], t157[0])]);
						{
							let t165: R<1>;
							let t166 = bits(&t164);
							if t166.count_ones() <= 2 {
								let mut t167 = [0u32; 16];
								let mut t168 = t166;
								while t168 != 0 {
									let j = t168.trailing_zeros() as usize;
									t168 &= t168 - 1;
									let t169 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 0u32, 254u32, x28);
									t167[j] = t169;
								}
								t165 = core::mem::transmute::<[u32; 16], R<1>>(t167);
							} else {
								let t170 = ia74b283322bfa4b0(l, lid0, t164, 0u32, 254u32, x28);
								t165 = splat(t170);
							}
							x32 = R([vbslq_u32(t164[0], t165[0], x32[0])]);
						}
					}
					let t171: R<1> = R([vbicq_u32(t140[0], t147[0])]);
					if any(&t171) {
						let t172: R<1> = R([vceqq_u32(x31[0], t127[0])]);
						let t173: R<1> = R([vandq_u32(t171[0], t172[0])]);
						{
							res = R([vbslq_u32(t173[0], t127[0], res[0])]);
							live = R([vbicq_u32(live[0], t173[0])]);
						}
						let t174: R<1> = R([vbicq_u32(t171[0], t172[0])]);
						if any(&t174) {
							let t175: R<1> = R([vceqq_u32(x31[0], t8[0])]);
							let t176: R<1> = R([vandq_u32(t174[0], t175[0])]);
							{
								res = R([vbslq_u32(t176[0], t56[0], res[0])]);
								live = R([vbicq_u32(live[0], t176[0])]);
							}
						}
					}
					let t177: R<1> = R([vandq_u32(t140[0], live[0])]);
					if any(&t177) {
						let t178: R<1> = R([vceqq_u32(x31[0], t52[0])]);
						let t179: R<1> = R([vceqq_u32(x31[0], t122[0])]);
						let t180: R<1> = R([vorrq_u32(t178[0], t179[0])]);
						let t181: R<1> = R([vandq_u32(t177[0], t180[0])]);
						{
							let t182 = splat(1u32.wrapping_shl(x28 as u32));
							let t183: R<1> = R([vorrq_u32(x27[0], t182[0])]);
							x27 = R([vbslq_u32(t181[0], t183[0], x27[0])]);
						}
						let t184: R<1> = R([vmulq_u32(t52[0], x33[0])]);
						let t185: R<1> = R([vaddq_u32(x4[0], t184[0])]);
						let t186 = words1(t185);
						stj_u32(t177, x31, |j| (x1 as *mut u8).add(t186[j] as usize * 1));
						let t187: R<1> = R([vaddq_u32(x33[0], t9[0])]);
						let t188: R<1> = R([vmulq_u32(t52[0], t187[0])]);
						let t189: R<1> = R([vaddq_u32(x4[0], t188[0])]);
						let t190 = words1(t189);
						stj_u32(t177, x32, |j| (x1 as *mut u8).add(t190[j] as usize * 1));
						let t191: R<1> = R([x30[0]]);
						let t192: R<1> = R([vaddq_u32(x33[0], t10[0])]);
						let t193: R<1> = R([vmulq_u32(t52[0], t192[0])]);
						let t194: R<1> = R([vaddq_u32(x4[0], t193[0])]);
						let t195 = words1(t194);
						stj_u32(t177, t191, |j| (x1 as *mut u8).add(t195[j] as usize * 1));
						let t196 = shr64(x30, 32u64 as u32);
						let t197: R<1> = R([t196[0]]);
						let t198: R<1> = R([vaddq_u32(x33[0], t112[0])]);
						let t199: R<1> = R([vmulq_u32(t52[0], t198[0])]);
						let t200: R<1> = R([vaddq_u32(x4[0], t199[0])]);
						let t201 = words1(t200);
						stj_u32(t177, t197, |j| (x1 as *mut u8).add(t201[j] as usize * 1));
					}
				}
				let t202: R<1> = R([vandq_u32(t132[0], live[0])]);
				let t203 = x28;
				x28 = x28.wrapping_add(1u32);
				t132 = R([vandq_u32(t132[0], live[0])]);
			}
			let t204: R<1> = R([vandq_u32(t98[0], live[0])]);
			if any(&t204) {
				let t205: R<1> = R([vaddq_u32(x21[0], t101[0])]);
				let t206: R<1> = R([vmulq_u32(t52[0], t205[0])]);
				let t207: R<1> = R([vaddq_u32(x4[0], t206[0])]);
				let t208 = words1(t207);
				stj_u32(t204, x27, |j| (x1 as *mut u8).add(t208[j] as usize * 1));
				let t209: R<1> = R([vmulq_u32(t52[0], x20[0])]);
				let t210: R<1> = R([vaddq_u32(t56[0], t209[0])]);
				let t211: R<1> = R([vaddq_u32(x21[0], t210[0])]);
				x21 = R([vbslq_u32(t204[0], t211[0], x21[0])]);
				x22 = R([vbslq_u32(t204[0], t9[0], x22[0])]);
				let t212 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x24 = R([vbslq_u32(t204[0], t212[0], x24[0])]);
			}
		}
		if any(&live) {
			x35 = 0u32;
			let mut t213 = live;
			loop {
				let t214 = splat(x35);
				let t215: R<1> = R([vcltq_u32(t214[0], x13[0])]);
				t213 = R([vandq_u32(t213[0], t215[0])]);
				if !any(&t213) { break; }
				let t216: R<1> = R([vcneq_u32(x11[0], t1[0])]);
				let t217: R<1> = R([vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t216[0])]);
				let t218: R<1> = R([vandq_u32(t213[0], t217[0])]);
				{
					x36 = R([vbslq_u32(t218[0], x11[0], x36[0])]);
				}
				let t219: R<1> = R([vbicq_u32(t213[0], t217[0])]);
				if any(&t219) {
					let t220 = i51d611231c342a04(l, lid0, t219, x0, x5, x6, x23, x25, x26);
					x36 = R([vbslq_u32(t219[0], t220[0], x36[0])]);
					let t221: R<1> = R([vceqq_u32(x36[0], x11[0])]);
					let t222: R<1> = R([vandq_u32(t219[0], t221[0])]);
					if any(&t222) {
						let t223 = i7d19448374910ed6(l, lid0, t222, x0, x36);
						x25 = R(core::array::from_fn(|r| vbslq_u32(t222[0], t223[r], x25[r])));
						let t224 = i4482cd6f36c0d1a2(l, lid0, t222, x0, x36);
						x26 = R(core::array::from_fn(|r| vbslq_u32(t222[0], t224[r], x26[r])));
						let t225 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x23 = R([vbslq_u32(t222[0], t225[0], x23[0])]);
						let t226 = i51d611231c342a04(l, lid0, t222, x0, x5, x6, x23, x25, x26);
						x36 = R([vbslq_u32(t222[0], t226[0], x36[0])]);
					}
					let t227 = i7d19448374910ed6(l, lid0, t219, x0, x36);
					x25 = R(core::array::from_fn(|r| vbslq_u32(t219[0], t227[r], x25[r])));
					let t228 = i4482cd6f36c0d1a2(l, lid0, t219, x0, x36);
					x26 = R(core::array::from_fn(|r| vbslq_u32(t219[0], t228[r], x26[r])));
					let t229 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x23 = R([vbslq_u32(t219[0], t229[0], x23[0])]);
				}
				x37 = i7d19448374910ed6(l, lid0, t213, x0, x36);
				x38 = i4482cd6f36c0d1a2(l, lid0, t213, x0, x36);
				let t230 = splat(a2);
				x39 = i35c2d45e0abb7129(l, lid0, t213, t5, t230, x36, t52);
				let t231 = splat(5u32);
				x40 = i35c2d45e0abb7129(l, lid0, t213, t5, t230, x36, t231);
				x41 = ibc0de9185dc3a746(l, lid0, t213, x0, x5, x6, x37, x38);
				let t232: R<1> = R([vcneq_u32(x11[0], t1[0])]);
				x42 = R([vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t232[0])]);
				let t233: R<1> = R([vceqq_u32(x11[0], t1[0])]);
				let t234 = eq64(x39, x9);
				let t235: R<1> = R([vorrq_u32(t233[0], t234[0])]);
				let mut t236 = Z1;
				let t237: R<1> = R([vandq_u32(t213[0], t235[0])]);
				let t238: R<1> = R([vbicq_u32(t213[0], t235[0])]);
				{
					t236 = R([vbslq_u32(t237[0], t8[0], t236[0])]);
				}
				{
					let mut t239 = Z1;
					let t240: R<1> = R([vandq_u32(t238[0], x42[0])]);
					let t241: R<1> = R([vbicq_u32(t238[0], x42[0])]);
					{
						t239 = R([vbslq_u32(t240[0], t10[0], t239[0])]);
					}
					{
						let t242 = splat(3u32);
						t239 = R([vbslq_u32(t241[0], t242[0], t239[0])]);
					}
					t236 = R([vbslq_u32(t238[0], t239[0], t236[0])]);
				}
				x43 = t236;
				x44 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x45 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x46 = 0u32;
				let mut t243 = t213;
				loop {
					let t244 = splat(x46);
					let t245: R<1> = R([vcltq_u32(t244[0], x41[0])]);
					t243 = R([vandq_u32(t243[0], t245[0])]);
					if !any(&t243) { break; }
					let t246 = splat(x46);
					x47 = ic410caec45c8c914(l, lid0, t243, x0, x5, x6, x37, x38, t246);
					let t247: R<1> = R([vceqq_u32(x47[0], t1[0])]);
					let t248: R<1> = R([vandq_u32(t243[0], t247[0])]);
					{
						res = R([vbslq_u32(t248[0], t56[0], res[0])]);
						live = R([vbicq_u32(live[0], t248[0])]);
					}
					let t249: R<1> = R([vandq_u32(t243[0], live[0])]);
					if any(&t249) {
						let t250 = cat_w(lo(x47), Z1);
						x49 = ia3b0d74f9fa584b0(l, lid0, t249, x0, x5, t250, &mut x48);
						let t251: R<1> = R([vceqq_u32(x49[0], t8[0])]);
						let t252: R<1> = R([vandq_u32(t249[0], t251[0])]);
						{
							res = R([vbslq_u32(t252[0], t56[0], res[0])]);
							live = R([vbicq_u32(live[0], t252[0])]);
						}
						let t253: R<1> = R([vandq_u32(t249[0], live[0])]);
						if any(&t253) {
							let t254: R<1> = R([vceqq_u32(x49[0], t9[0])]);
							let t255: R<1> = R([vandq_u32(t253[0], t254[0])]);
							let mut t256: R<1> = t254;
							if any(&t255) {
								let t257: R<1>;
								let t258 = bits(&t255);
								if t258.count_ones() <= 2 {
									let t259 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t260 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
									let t261 = core::mem::transmute::<R<2>, [u32; 32]>(x48);
									let mut t262 = [0u32; 16];
									let mut t263 = t258;
									while t263 != 0 {
										let j = t263.trailing_zeros() as usize;
										t263 &= t263 - 1;
										let t264 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t259[j], t260[j], ((t261[16 + j] as u64) << 32 | t261[j] as u64) as i64);
										t262[j] = t264;
									}
									t257 = core::mem::transmute::<[u32; 16], R<1>>(t262);
								} else {
									t257 = ib4ba6d4e10d9f135(l, lid0, t255, x1, x4, x21, x48);
								}
								let t265: R<1> = R([vceqq_u32(t257[0], t1[0])]);
								t256 = R([vbslq_u32(t255[0], t265[0], t256[0])]);
							}
							let t266: R<1> = R([vandq_u32(t253[0], t256[0])]);
							{
								let t267 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x44 = R([vbslq_u32(t266[0], t267[0], x44[0])]);
							}
							let t268 = splat(6u32);
							let t269: R<1> = R([vceqq_u32(x49[0], t268[0])]);
							let t270: R<1> = R([vandq_u32(t253[0], t269[0])]);
							{
								let t271 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x45 = R([vbslq_u32(t270[0], t271[0], x45[0])]);
							}
						}
					}
					let t272: R<1> = R([vandq_u32(t243[0], live[0])]);
					let t273 = x46;
					x46 = x46.wrapping_add(1u32);
					t243 = R([vandq_u32(t243[0], live[0])]);
				}
				let t274: R<1> = R([vandq_u32(t213[0], live[0])]);
				if any(&t274) {
					let t275 = eq64(x39, x9);
					let mut t276 = Z1;
					let t277: R<1> = R([vandq_u32(t274[0], t275[0])]);
					let t278: R<1> = R([vbicq_u32(t274[0], t275[0])]);
					{
						t276 = R([vbslq_u32(t277[0], t1[0], t276[0])]);
					}
					if any(&t278) {
						let t279: R<1>;
						let t280 = bits(&t278);
						if t280.count_ones() <= 2 {
							let t281 = core::mem::transmute::<R<2>, [u32; 32]>(x40);
							let t282 = core::mem::transmute::<R<1>, [u32; 16]>(x41);
							let mut t283 = [0u32; 16];
							let mut t284 = t280;
							while t284 != 0 {
								let j = t284.trailing_zeros() as usize;
								t284 &= t284 - 1;
								let t285 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t281[16 + j] as u64) << 32 | t281[j] as u64) as i64, t282[j]);
								t283[j] = t285;
							}
							t279 = core::mem::transmute::<[u32; 16], R<1>>(t283);
						} else {
							t279 = i7804de745f772c98(l, lid0, t278, x1, x40, x41);
						}
						t276 = R([vbslq_u32(t278[0], t279[0], t276[0])]);
					}
					x50 = t276;
					x53 = t8;
					let t286 = eq64(x39, x9);
					let t287: R<1> = R([vandq_u32(t274[0], t286[0])]);
					if any(&t287) {
						x54 = t1;
						x55 = 0u32;
						let mut t288 = t287;
						loop {
							let t289: R<1> = R([vceqq_u32(x54[0], t1[0])]);
							let t290: R<1> = R([vandq_u32(vdupq_n_u32(if x55 < 6u32 { u32::MAX } else { 0 }), t289[0])]);
							t288 = R([vandq_u32(t288[0], t290[0])]);
							if !any(&t288) { break; }
							let t291: R<2>;
							let t292 = bits(&t288);
							if t292.count_ones() <= 2 {
								let mut t293 = [0u32; 32];
								let mut t294 = t292;
								while t294 != 0 {
									let j = t294.trailing_zeros() as usize;
									t294 &= t294 - 1;
									let t295 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x55));
									let t296: u64 = t295 as u64;
									t293[j] = t296 as u32;
									t293[16 + j] = (t296 >> 32) as u32;
								}
								t291 = core::mem::transmute::<[u32; 32], R<2>>(t293);
							} else {
								let t297 = i33c18fc931fb820f(l, lid0, t288, x1, 7u32.wrapping_add(x55));
								t291 = splat64(t297 as u64);
							}
							let t298 = ne64(t291, splat64(0i64 as u64));
							let t299: R<1> = R([vandq_u32(t288[0], t298[0])]);
							let mut t300: R<1> = t298;
							if any(&t299) {
								let t301: R<2>;
								let t302 = bits(&t299);
								if t302.count_ones() <= 2 {
									let mut t303 = [0u32; 32];
									let mut t304 = t302;
									while t304 != 0 {
										let j = t304.trailing_zeros() as usize;
										t304 &= t304 - 1;
										let t305 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x55));
										let t306: u64 = t305 as u64;
										t303[j] = t306 as u32;
										t303[16 + j] = (t306 >> 32) as u32;
									}
									t301 = core::mem::transmute::<[u32; 32], R<2>>(t303);
								} else {
									let t307 = i33c18fc931fb820f(l, lid0, t299, x1, 7u32.wrapping_add(x55));
									t301 = splat64(t307 as u64);
								}
								let t308 = eq64(t301, x40);
								t300 = R([vbslq_u32(t299[0], t308[0], t300[0])]);
							}
							let t309: R<1> = R([vandq_u32(t288[0], t300[0])]);
							{
								let t310 = splat(x55);
								x54 = R([vbslq_u32(t309[0], t310[0], x54[0])]);
							}
							let t311: R<1> = R([vandq_u32(t288[0], live[0])]);
							let t312 = x55;
							x55 = x55.wrapping_add(1u32);
						}
						let t313: R<1> = R([vceqq_u32(x54[0], t1[0])]);
						let t314: R<1> = R([vandq_u32(t287[0], t313[0])]);
						{
							let t315 = splat(7u32);
							res = R([vbslq_u32(t314[0], t315[0], res[0])]);
							live = R([vbicq_u32(live[0], t314[0])]);
						}
						let t316: R<1> = R([vandq_u32(t287[0], live[0])]);
						if any(&t316) {
							let t317: R<1> = R([vorrq_u32(x44[0], x45[0])]);
							let t318: R<1> = R([vandq_u32(t316[0], t317[0])]);
							{
								res = R([vbslq_u32(t318[0], t231[0], res[0])]);
								live = R([vbicq_u32(live[0], t318[0])]);
							}
							let t319: R<1> = R([vandq_u32(t316[0], live[0])]);
							if any(&t319) {
								x51 = R([vbslq_u32(t319[0], t231[0], x51[0])]);
								x52 = R([vbslq_u32(t319[0], x54[0], x52[0])]);
							}
						}
					}
					let t320: R<1> = R([vbicq_u32(t274[0], t286[0])]);
					if any(&t320) {
						let t321 = eq64(x39, x10);
						let t322: R<1> = R([vandq_u32(t320[0], t321[0])]);
						if any(&t322) {
							let t323: R<1> = R([vmvnq_u32(x42[0])]);
							let t324: R<1> = R([vandq_u32(t323[0], x44[0])]);
							let t325: R<1> = R([vandq_u32(t322[0], t324[0])]);
							{
								res = R([vbslq_u32(t325[0], t52[0], res[0])]);
								live = R([vbicq_u32(live[0], t325[0])]);
							}
							let t326: R<1> = R([vandq_u32(t322[0], live[0])]);
							if any(&t326) {
								let mut t327 = Z1;
								let t328: R<1> = R([vandq_u32(t326[0], x42[0])]);
								let t329: R<1> = R([vbicq_u32(t326[0], x42[0])]);
								{
									t327 = R([vbslq_u32(t328[0], t9[0], t327[0])]);
								}
								{
									t327 = R([vbslq_u32(t329[0], t52[0], t327[0])]);
								}
								x51 = R([vbslq_u32(t326[0], t327[0], x51[0])]);
								let t330: R<1> = R([vceqq_u32(x50[0], t1[0])]);
								let mut t331 = Z1;
								let t332: R<1> = R([vandq_u32(t326[0], t330[0])]);
								let t333: R<1> = R([vbicq_u32(t326[0], t330[0])]);
								{
									let t334 = splat(255u32);
									t331 = R([vbslq_u32(t332[0], t334[0], t331[0])]);
								}
								{
									t331 = R([vbslq_u32(t333[0], x50[0], t331[0])]);
								}
								x52 = R([vbslq_u32(t326[0], t331[0], x52[0])]);
								x53 = R([vbslq_u32(t326[0], t9[0], x53[0])]);
							}
						}
						let t335: R<1> = R([vbicq_u32(t320[0], t321[0])]);
						if any(&t335) {
							let t336: R<1> = R([vandq_u32(x44[0], x24[0])]);
							let t337: R<1> = R([vorrq_u32(x42[0], t336[0])]);
							let mut t338 = Z1;
							let t339: R<1> = R([vandq_u32(t335[0], t337[0])]);
							let t340: R<1> = R([vbicq_u32(t335[0], t337[0])]);
							{
								t338 = R([vbslq_u32(t339[0], t9[0], t338[0])]);
							}
							{
								let mut t341 = Z1;
								let t342: R<1> = R([vandq_u32(t340[0], x44[0])]);
								let t343: R<1> = R([vbicq_u32(t340[0], x44[0])]);
								{
									t341 = R([vbslq_u32(t342[0], t10[0], t341[0])]);
								}
								{
									let t344 = splat(3u32);
									t341 = R([vbslq_u32(t343[0], t344[0], t341[0])]);
								}
								t338 = R([vbslq_u32(t340[0], t341[0], t338[0])]);
							}
							x51 = R([vbslq_u32(t335[0], t338[0], x51[0])]);
							let t345: R<1> = R([vceqq_u32(x50[0], t1[0])]);
							let mut t346 = Z1;
							let t347: R<1> = R([vandq_u32(t335[0], t345[0])]);
							let t348: R<1> = R([vbicq_u32(t335[0], t345[0])]);
							{
								let t349 = splat(255u32);
								t346 = R([vbslq_u32(t347[0], t349[0], t346[0])]);
							}
							{
								t346 = R([vbslq_u32(t348[0], x50[0], t346[0])]);
							}
							x52 = R([vbslq_u32(t335[0], t346[0], x52[0])]);
						}
					}
					let t350: R<1> = R([vandq_u32(t274[0], live[0])]);
					if any(&t350) {
						x56 = t1;
						x57 = splat(255u32);
						let t351: R<1> = R([vceqq_u32(x51[0], t9[0])]);
						let t352: R<1> = R([vceqq_u32(x51[0], t10[0])]);
						let t353: R<1> = R([vorrq_u32(t351[0], t352[0])]);
						let t354: R<1> = R([vandq_u32(t350[0], t353[0])]);
						if any(&t354) {
							let t355: R<1> = R([vceqq_u32(x50[0], t1[0])]);
							let mut t356 = Z1;
							let t357: R<1> = R([vandq_u32(t354[0], t355[0])]);
							let t358: R<1> = R([vbicq_u32(t354[0], t355[0])]);
							{
								t356 = R([vbslq_u32(t357[0], t1[0], t356[0])]);
							}
							if any(&t358) {
								let t359: R<1>;
								let t360 = bits(&t358);
								if t360.count_ones() <= 2 {
									let t361 = core::mem::transmute::<R<1>, [u32; 16]>(x50);
									let mut t362 = [0u32; 16];
									let mut t363 = t360;
									while t363 != 0 {
										let j = t363.trailing_zeros() as usize;
										t363 &= t363 - 1;
										let t364 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t361[j]);
										t362[j] = t364;
									}
									t359 = core::mem::transmute::<[u32; 16], R<1>>(t362);
								} else {
									t359 = i353605ab1b6da8e1(l, lid0, t358, x50);
								}
								t356 = R([vbslq_u32(t358[0], t359[0], t356[0])]);
							}
							x58 = t356;
							x59 = t1;
							let t365: R<1> = R([vcneq_u32(x58[0], t1[0])]);
							let t366: R<1> = R([vandq_u32(t354[0], t365[0])]);
							if any(&t366) {
								x60 = ic410caec45c8c914(l, lid0, t366, x0, x5, x6, x37, x38, x58);
								let t367: R<1> = R([vcneq_u32(x60[0], t1[0])]);
								let t368: R<1> = R([vandq_u32(t366[0], t367[0])]);
								let mut t369: R<1> = t367;
								if any(&t368) {
									let t370 = cat_w(lo(x60), Z1);
									let t371 = ia3b0d74f9fa584b0(l, lid0, t368, x0, x5, t370, &mut x61);
									let t372: R<1> = R([vceqq_u32(t371[0], t9[0])]);
									t369 = R([vbslq_u32(t368[0], t372[0], t369[0])]);
								}
								let t373: R<1> = R([vandq_u32(t366[0], t369[0])]);
								if any(&t373) {
									let t374: R<1>;
									let t375 = bits(&t373);
									if t375.count_ones() <= 2 {
										let t376 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t377 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
										let t378 = core::mem::transmute::<R<2>, [u32; 32]>(x61);
										let mut t379 = [0u32; 16];
										let mut t380 = t375;
										while t380 != 0 {
											let j = t380.trailing_zeros() as usize;
											t380 &= t380 - 1;
											let t381 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t376[j], t377[j], ((t378[16 + j] as u64) << 32 | t378[j] as u64) as i64);
											t379[j] = t381;
										}
										t374 = core::mem::transmute::<[u32; 16], R<1>>(t379);
									} else {
										t374 = ib4ba6d4e10d9f135(l, lid0, t373, x1, x4, x21, x61);
									}
									x62 = t374;
									let t382: R<1> = R([vcneq_u32(x62[0], t1[0])]);
									let t383: R<1> = R([vandq_u32(t373[0], t382[0])]);
									if any(&t383) {
										let t384: R<1> = R([vaddq_u32(x62[0], t9[0])]);
										let t385: R<1> = R([vmulq_u32(t52[0], t384[0])]);
										let t386: R<1> = R([vaddq_u32(x4[0], t385[0])]);
										let t387 = ix_on(t383, t386);
										x63 = ld_u32(x1 as *const u8, t387, 1);
										let t388: R<1>;
										let t389 = bits(&t383);
										if t389.count_ones() <= 2 {
											let t390 = core::mem::transmute::<R<1>, [u32; 16]>(x63);
											let mut t391 = [0u32; 16];
											let mut t392 = t389;
											while t392 != 0 {
												let j = t392.trailing_zeros() as usize;
												t392 &= t392 - 1;
												let t393 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t390[j]);
												t391[j] = t393;
											}
											t388 = core::mem::transmute::<[u32; 16], R<1>>(t391);
										} else {
											t388 = i417e6678c131dda1(l, lid0, t383, x63);
										}
										let t394 = splat(6u32);
										let t395: R<1> = R([vcltq_u32(t388[0], t394[0])]);
										let t396: R<1> = R([vandq_u32(t383[0], t395[0])]);
										let mut t397: R<1> = t395;
										if any(&t396) {
											let t398: R<1>;
											let t399 = bits(&t396);
											if t399.count_ones() <= 2 {
												let t400 = core::mem::transmute::<R<1>, [u32; 16]>(x63);
												let mut t401 = [0u32; 16];
												let mut t402 = t399;
												while t402 != 0 {
													let j = t402.trailing_zeros() as usize;
													t402 &= t402 - 1;
													let t403 = iacc2235152d60125(l, lid0, splat(u32::MAX), t400[j]);
													t401[j] = t403;
												}
												t398 = core::mem::transmute::<[u32; 16], R<1>>(t401);
											} else {
												t398 = i8befe95a94bef25a(l, lid0, t396, x63);
											}
											let t404: R<1>;
											let t405 = bits(&t396);
											if t405.count_ones() <= 2 {
												let t406 = core::mem::transmute::<R<1>, [u32; 16]>(x63);
												let mut t407 = [0u32; 16];
												let mut t408 = t405;
												while t408 != 0 {
													let j = t408.trailing_zeros() as usize;
													t408 &= t408 - 1;
													let t409 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t406[j]);
													t407[j] = t409;
												}
												t404 = core::mem::transmute::<[u32; 16], R<1>>(t407);
											} else {
												t404 = i417e6678c131dda1(l, lid0, t396, x63);
											}
											let t410: R<1>;
											let t411 = bits(&t396);
											if t411.count_ones() <= 2 {
												let t412 = core::mem::transmute::<R<1>, [u32; 16]>(t404);
												let mut t413 = [0u32; 16];
												let mut t414 = t411;
												while t414 != 0 {
													let j = t414.trailing_zeros() as usize;
													t414 &= t414 - 1;
													let t415 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t412[j]);
													t413[j] = t415;
												}
												t410 = core::mem::transmute::<[u32; 16], R<1>>(t413);
											} else {
												t410 = i353605ab1b6da8e1(l, lid0, t396, t404);
											}
											let t416: R<1> = R([vceqq_u32(t398[0], t410[0])]);
											t397 = R([vbslq_u32(t396[0], t416[0], t397[0])]);
										}
										let t417: R<1> = R([vandq_u32(t383[0], t397[0])]);
										{
											x59 = R([vbslq_u32(t417[0], x63[0], x59[0])]);
										}
									}
								}
							}
							let t418: R<1> = R([vcneq_u32(x59[0], t1[0])]);
							let t419: R<1> = R([vandq_u32(t354[0], t418[0])]);
							{
								let t420: R<1>;
								let t421 = bits(&t419);
								if t421.count_ones() <= 2 {
									let t422 = core::mem::transmute::<R<1>, [u32; 16]>(x59);
									let mut t423 = [0u32; 16];
									let mut t424 = t421;
									while t424 != 0 {
										let j = t424.trailing_zeros() as usize;
										t424 &= t424 - 1;
										let t425 = i7e6f951f51af87ab(l, lid0, splat(u32::MAX), t422[j]);
										t423[j] = t425;
									}
									t420 = core::mem::transmute::<[u32; 16], R<1>>(t423);
								} else {
									t420 = iede3aa064b7dd162(l, lid0, t419, x59);
								}
								x57 = R([vbslq_u32(t419[0], t420[0], x57[0])]);
							}
							let t426: R<1> = R([vbicq_u32(t354[0], t418[0])]);
							{
								let t427 = splat(6u32);
								let t428: R<1> = R([vceqq_u32(x50[0], t427[0])]);
								let t429: R<1> = R([vandq_u32(x8[0], t428[0])]);
								let t430: R<1> = R([vmvnq_u32(t429[0])]);
								let t431: R<1> = R([vorrq_u32(t430[0], x42[0])]);
								let t432: R<1> = R([vandq_u32(t426[0], t431[0])]);
								{
									x56 = R([vbslq_u32(t432[0], x22[0], x56[0])]);
									x57 = R([vbslq_u32(t432[0], x22[0], x57[0])]);
									let t433 = x22;
									x22 = R([vsubq_u32(x22[0], t432[0])]);
								}
							}
						}
						let t434: R<1> = R([vmulq_u32(t52[0], x21[0])]);
						let t435: R<1> = R([vaddq_u32(x4[0], t434[0])]);
						let t436 = words1(t435);
						stj_u32(t350, x51, |j| (x1 as *mut u8).add(t436[j] as usize * 1));
						let t437: R<1> = R([x40[0]]);
						let t438: R<1> = R([vaddq_u32(x21[0], t9[0])]);
						let t439: R<1> = R([vmulq_u32(t52[0], t438[0])]);
						let t440: R<1> = R([vaddq_u32(x4[0], t439[0])]);
						let t441 = words1(t440);
						stj_u32(t350, t437, |j| (x1 as *mut u8).add(t441[j] as usize * 1));
						let t442: R<1> = R([vaddq_u32(x21[0], t10[0])]);
						let t443: R<1> = R([vmulq_u32(t52[0], t442[0])]);
						let t444: R<1> = R([vaddq_u32(x4[0], t443[0])]);
						let t445 = words1(t444);
						stj_u32(t350, x41, |j| (x1 as *mut u8).add(t445[j] as usize * 1));
						let t446: R<1> = R([vshlq_u32(x43[0], vdupq_n_s32((8u32 & 31) as i32))]);
						let t447: R<1> = R([vorrq_u32(x52[0], t446[0])]);
						let t448: R<1> = R([vshlq_u32(x53[0], vdupq_n_s32((16u32 & 31) as i32))]);
						let t449: R<1> = R([vorrq_u32(t447[0], t448[0])]);
						let t450 = splat(3u32);
						let t451: R<1> = R([vaddq_u32(x21[0], t450[0])]);
						let t452: R<1> = R([vmulq_u32(t52[0], t451[0])]);
						let t453: R<1> = R([vaddq_u32(x4[0], t452[0])]);
						let t454 = words1(t453);
						stj_u32(t350, t449, |j| (x1 as *mut u8).add(t454[j] as usize * 1));
						let t455: R<1> = R([x37[0]]);
						let t456: R<1> = R([vaddq_u32(x21[0], t52[0])]);
						let t457: R<1> = R([vmulq_u32(t52[0], t456[0])]);
						let t458: R<1> = R([vaddq_u32(x4[0], t457[0])]);
						let t459 = words1(t458);
						stj_u32(t350, t455, |j| (x1 as *mut u8).add(t459[j] as usize * 1));
						let t460: R<1> = R([x38[0]]);
						let t461: R<1> = R([vaddq_u32(x21[0], t231[0])]);
						let t462: R<1> = R([vmulq_u32(t52[0], t461[0])]);
						let t463: R<1> = R([vaddq_u32(x4[0], t462[0])]);
						let t464 = words1(t463);
						stj_u32(t350, t460, |j| (x1 as *mut u8).add(t464[j] as usize * 1));
						let t465 = splat(6u32);
						let t466: R<1> = R([vaddq_u32(x21[0], t465[0])]);
						let t467: R<1> = R([vmulq_u32(t52[0], t466[0])]);
						let t468: R<1> = R([vaddq_u32(x4[0], t467[0])]);
						let t469 = words1(t468);
						stj_u32(t350, x56, |j| (x1 as *mut u8).add(t469[j] as usize * 1));
						x64 = t8;
						x65 = 0u32;
						let mut t470 = t350;
						loop {
							let t471 = splat(x65);
							let t472: R<1> = R([vcltq_u32(t471[0], x41[0])]);
							t470 = R([vandq_u32(t470[0], t472[0])]);
							if !any(&t470) { break; }
							let t473 = splat(x65);
							x66 = ic410caec45c8c914(l, lid0, t470, x0, x5, x6, x37, x38, t473);
							let t474 = cat_w(lo(x66), Z1);
							x68 = ia3b0d74f9fa584b0(l, lid0, t470, x0, x5, t474, &mut x67);
							x69 = t8;
							let t475: R<1> = R([vaddq_u32(x21[0], t56[0])]);
							let t476 = splat(4u32.wrapping_mul(x65));
							x70 = R([vaddq_u32(t475[0], t476[0])]);
							let t477: R<1> = R([vmulq_u32(t52[0], x70[0])]);
							let t478: R<1> = R([vaddq_u32(x4[0], t477[0])]);
							let t479 = words1(t478);
							stj_u32(t470, t8, |j| (x1 as *mut u8).add(t479[j] as usize * 1));
							let t480: R<1> = R([vceqq_u32(x68[0], t9[0])]);
							let t481: R<1> = R([vandq_u32(t470[0], t480[0])]);
							if any(&t481) {
								let t482: R<1>;
								let t483 = bits(&t481);
								if t483.count_ones() <= 2 {
									let t484 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t485 = core::mem::transmute::<R<1>, [u32; 16]>(x70);
									let t486 = core::mem::transmute::<R<2>, [u32; 32]>(x67);
									let mut t487 = [0u32; 16];
									let mut t488 = t483;
									while t488 != 0 {
										let j = t488.trailing_zeros() as usize;
										t488 &= t488 - 1;
										let t489 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t484[j], t485[j], ((t486[16 + j] as u64) << 32 | t486[j] as u64) as i64);
										t487[j] = t489;
									}
									t482 = core::mem::transmute::<[u32; 16], R<1>>(t487);
								} else {
									t482 = ib4ba6d4e10d9f135(l, lid0, t481, x1, x4, x70, x67);
								}
								x71 = t482;
								let t490: R<1> = R([vcneq_u32(x71[0], t1[0])]);
								let t491: R<1> = R([vcgeq_u32(x71[0], x21[0])]);
								let t492: R<1> = R([vandq_u32(t490[0], t491[0])]);
								let t493: R<1> = R([vandq_u32(t481[0], t492[0])]);
								if any(&t493) {
									x68 = R([vbslq_u32(t493[0], t450[0], x68[0])]);
									let t494: R<1> = R([vaddq_u32(x71[0], t9[0])]);
									let t495: R<1> = R([vmulq_u32(t52[0], t494[0])]);
									let t496: R<1> = R([vaddq_u32(x4[0], t495[0])]);
									let t497 = ix_on(t493, t496);
									let t498 = ld_u32(x1 as *const u8, t497, 1);
									x69 = R([vbslq_u32(t493[0], t498[0], x69[0])]);
								}
								let t499: R<1> = R([vbicq_u32(t481[0], t492[0])]);
								if any(&t499) {
									let t500: R<1> = R([vcneq_u32(x71[0], t1[0])]);
									let t501: R<1> = R([vandq_u32(t499[0], t500[0])]);
									if any(&t501) {
										x68 = R([vbslq_u32(t501[0], t10[0], x68[0])]);
										let t502: R<1> = R([vaddq_u32(x71[0], t9[0])]);
										let t503: R<1> = R([vmulq_u32(t52[0], t502[0])]);
										let t504: R<1> = R([vaddq_u32(x4[0], t503[0])]);
										let t505 = ix_on(t501, t504);
										let t506 = ld_u32(x1 as *const u8, t505, 1);
										x69 = R([vbslq_u32(t501[0], t506[0], x69[0])]);
									}
									let t507: R<1> = R([vbicq_u32(t499[0], t500[0])]);
									{
										let t508: R<1> = R([vcneq_u32(x50[0], t1[0])]);
										let t509: R<1> = R([vandq_u32(x8[0], t508[0])]);
										let t510 = splat(if x65 == 0u32 { u32::MAX } else { 0 });
										let t511: R<1> = R([vandq_u32(t509[0], t510[0])]);
										let t512: R<1> = R([vandq_u32(t507[0], t511[0])]);
										{
											let t513: R<1>;
											let t514 = bits(&t512);
											if t514.count_ones() <= 2 {
												let mut t515 = [0u32; 16];
												let mut t516 = t514;
												while t516 != 0 {
													let j = t516.trailing_zeros() as usize;
													t516 &= t516 - 1;
													let t517 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
													t515[j] = t517;
												}
												t513 = core::mem::transmute::<[u32; 16], R<1>>(t515);
											} else {
												let t518 = ia74b283322bfa4b0(l, lid0, t512, 255u32, 255u32, 0u32);
												t513 = splat(t518);
											}
											x69 = R([vbslq_u32(t512[0], t513[0], x69[0])]);
										}
										let t519: R<1> = R([vbicq_u32(t507[0], t511[0])]);
										{
											let t520: R<1> = R([vceqq_u32(x50[0], t1[0])]);
											let mut t521 = Z1;
											let t522: R<1> = R([vandq_u32(t519[0], t520[0])]);
											let t523: R<1> = R([vbicq_u32(t519[0], t520[0])]);
											{
												let t524 = splat(254u32);
												t521 = R([vbslq_u32(t522[0], t524[0], t521[0])]);
											}
											{
												t521 = R([vbslq_u32(t523[0], x50[0], t521[0])]);
											}
											let t525: R<1>;
											let t526 = bits(&t519);
											if t526.count_ones() <= 2 {
												let t527 = core::mem::transmute::<R<1>, [u32; 16]>(x57);
												let t528 = core::mem::transmute::<R<1>, [u32; 16]>(t521);
												let mut t529 = [0u32; 16];
												let mut t530 = t526;
												while t530 != 0 {
													let j = t530.trailing_zeros() as usize;
													t530 &= t530 - 1;
													let t531 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), t527[j], t528[j], x65);
													t529[j] = t531;
												}
												t525 = core::mem::transmute::<[u32; 16], R<1>>(t529);
											} else {
												t525 = i0ccbb6aa19eaf48c(l, lid0, t519, x57, t521, x65);
											}
											x69 = R([vbslq_u32(t519[0], t525[0], x69[0])]);
										}
									}
								}
							}
							let t532: R<1> = R([vceqq_u32(x68[0], t10[0])]);
							let t533: R<1> = R([vceqq_u32(x68[0], t52[0])]);
							let t534: R<1> = R([vorrq_u32(t532[0], t533[0])]);
							let t535: R<1> = R([vceqq_u32(x68[0], t231[0])]);
							let t536: R<1> = R([vorrq_u32(t534[0], t535[0])]);
							let t537: R<1> = R([vandq_u32(t470[0], t536[0])]);
							{
								let t538 = splat(1u32.wrapping_shl(x65 as u32));
								let t539: R<1> = R([vorrq_u32(x64[0], t538[0])]);
								x64 = R([vbslq_u32(t537[0], t539[0], x64[0])]);
							}
							let t540: R<1> = R([vmulq_u32(t52[0], x70[0])]);
							let t541: R<1> = R([vaddq_u32(x4[0], t540[0])]);
							let t542 = words1(t541);
							stj_u32(t470, x68, |j| (x1 as *mut u8).add(t542[j] as usize * 1));
							let t543: R<1> = R([vaddq_u32(x70[0], t9[0])]);
							let t544: R<1> = R([vmulq_u32(t52[0], t543[0])]);
							let t545: R<1> = R([vaddq_u32(x4[0], t544[0])]);
							let t546 = words1(t545);
							stj_u32(t470, x69, |j| (x1 as *mut u8).add(t546[j] as usize * 1));
							let t547: R<1> = R([x67[0]]);
							let t548: R<1> = R([vaddq_u32(x70[0], t10[0])]);
							let t549: R<1> = R([vmulq_u32(t52[0], t548[0])]);
							let t550: R<1> = R([vaddq_u32(x4[0], t549[0])]);
							let t551 = words1(t550);
							stj_u32(t470, t547, |j| (x1 as *mut u8).add(t551[j] as usize * 1));
							let t552 = shr64(x67, 32u64 as u32);
							let t553: R<1> = R([t552[0]]);
							let t554: R<1> = R([vaddq_u32(x70[0], t450[0])]);
							let t555: R<1> = R([vmulq_u32(t52[0], t554[0])]);
							let t556: R<1> = R([vaddq_u32(x4[0], t555[0])]);
							let t557 = words1(t556);
							stj_u32(t470, t553, |j| (x1 as *mut u8).add(t557[j] as usize * 1));
							let t558: R<1> = R([vandq_u32(t470[0], live[0])]);
							let t559 = x65;
							x65 = x65.wrapping_add(1u32);
						}
						let t560 = splat(7u32);
						let t561: R<1> = R([vaddq_u32(x21[0], t560[0])]);
						let t562: R<1> = R([vmulq_u32(t52[0], t561[0])]);
						let t563: R<1> = R([vaddq_u32(x4[0], t562[0])]);
						let t564 = words1(t563);
						stj_u32(t350, x64, |j| (x1 as *mut u8).add(t564[j] as usize * 1));
						let t565: R<1> = R([vmulq_u32(t52[0], x41[0])]);
						let t566: R<1> = R([vaddq_u32(t56[0], t565[0])]);
						let t567: R<1> = R([vaddq_u32(x21[0], t566[0])]);
						x21 = R([vbslq_u32(t350[0], t567[0], x21[0])]);
						let t568 = ne64(x39, x9);
						let t569: R<1> = R([vandq_u32(t350[0], t568[0])]);
						{
							let t570 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							x24 = R([vbslq_u32(t569[0], t570[0], x24[0])]);
						}
					}
				}
				let t571: R<1> = R([vandq_u32(t213[0], live[0])]);
				let t572 = x35;
				x35 = x35.wrapping_add(1u32);
				t213 = R([vandq_u32(t213[0], live[0])]);
			}
			if any(&live) {
				let t573: R<1> = R([vandq_u32(live[0], x19[0])]);
				if any(&t573) {
					let t574: R<1> = R([vmulq_u32(t52[0], x21[0])]);
					let t575: R<1> = R([vaddq_u32(x4[0], t574[0])]);
					let t576 = words1(t575);
					stj_u32(t573, t56, |j| (x1 as *mut u8).add(t576[j] as usize * 1));
					let t577: R<1> = R([x7[0]]);
					let t578: R<1> = R([vaddq_u32(x21[0], t9[0])]);
					let t579: R<1> = R([vmulq_u32(t52[0], t578[0])]);
					let t580: R<1> = R([vaddq_u32(x4[0], t579[0])]);
					let t581 = words1(t580);
					stj_u32(t573, t577, |j| (x1 as *mut u8).add(t581[j] as usize * 1));
					let t582: R<1> = R([vaddq_u32(x21[0], t10[0])]);
					let t583: R<1> = R([vmulq_u32(t52[0], t582[0])]);
					let t584: R<1> = R([vaddq_u32(x4[0], t583[0])]);
					let t585 = words1(t584);
					stj_u32(t573, t8, |j| (x1 as *mut u8).add(t585[j] as usize * 1));
					let t586 = splat(3u32);
					let t587: R<1> = R([vaddq_u32(x21[0], t586[0])]);
					let t588: R<1> = R([vmulq_u32(t52[0], t587[0])]);
					let t589: R<1> = R([vaddq_u32(x4[0], t588[0])]);
					let t590 = splat(255u32);
					let t591 = words1(t589);
					stj_u32(t573, t590, |j| (x1 as *mut u8).add(t591[j] as usize * 1));
					let t592: R<1> = R([vaddq_u32(x21[0], t52[0])]);
					let t593: R<1> = R([vmulq_u32(t52[0], t592[0])]);
					let t594: R<1> = R([vaddq_u32(x4[0], t593[0])]);
					let t595 = words1(t594);
					stj_u32(t573, t1, |j| (x1 as *mut u8).add(t595[j] as usize * 1));
					let t596 = splat(5u32);
					let t597: R<1> = R([vaddq_u32(x21[0], t596[0])]);
					let t598: R<1> = R([vmulq_u32(t52[0], t597[0])]);
					let t599: R<1> = R([vaddq_u32(x4[0], t598[0])]);
					let t600 = words1(t599);
					stj_u32(t573, t1, |j| (x1 as *mut u8).add(t600[j] as usize * 1));
					let t601 = splat(6u32);
					let t602: R<1> = R([vaddq_u32(x21[0], t601[0])]);
					let t603: R<1> = R([vmulq_u32(t52[0], t602[0])]);
					let t604: R<1> = R([vaddq_u32(x4[0], t603[0])]);
					let t605 = words1(t604);
					stj_u32(t573, t1, |j| (x1 as *mut u8).add(t605[j] as usize * 1));
					let t606 = splat(7u32);
					let t607: R<1> = R([vaddq_u32(x21[0], t606[0])]);
					let t608: R<1> = R([vmulq_u32(t52[0], t607[0])]);
					let t609: R<1> = R([vaddq_u32(x4[0], t608[0])]);
					let t610 = words1(t609);
					stj_u32(t573, t8, |j| (x1 as *mut u8).add(t610[j] as usize * 1));
					let t611: R<1> = R([vaddq_u32(x4[0], t82[0])]);
					let t612 = words1(t611);
					stj_u32(t573, x22, |j| (x1 as *mut u8).add(t612[j] as usize * 1));
					res = R([vbslq_u32(t573[0], t8[0], res[0])]);
					live = R([vbicq_u32(live[0], t573[0])]);
				}
				if any(&live) {
					let t613: R<1> = R([vmulq_u32(t52[0], x21[0])]);
					let t614: R<1> = R([vaddq_u32(x4[0], t613[0])]);
					let t615 = splat(6u32);
					let t616 = words1(t614);
					stj_u32(live, t615, |j| (x1 as *mut u8).add(t616[j] as usize * 1));
					let t617: R<1> = R([x7[0]]);
					let t618: R<1> = R([vaddq_u32(x21[0], t9[0])]);
					let t619: R<1> = R([vmulq_u32(t52[0], t618[0])]);
					let t620: R<1> = R([vaddq_u32(x4[0], t619[0])]);
					let t621 = words1(t620);
					stj_u32(live, t617, |j| (x1 as *mut u8).add(t621[j] as usize * 1));
					let t622: R<1> = R([vaddq_u32(x21[0], t10[0])]);
					let t623: R<1> = R([vmulq_u32(t52[0], t622[0])]);
					let t624: R<1> = R([vaddq_u32(x4[0], t623[0])]);
					let t625 = words1(t624);
					stj_u32(live, x20, |j| (x1 as *mut u8).add(t625[j] as usize * 1));
					let t626 = splat(3u32);
					let t627: R<1> = R([vaddq_u32(x21[0], t626[0])]);
					let t628: R<1> = R([vmulq_u32(t52[0], t627[0])]);
					let t629: R<1> = R([vaddq_u32(x4[0], t628[0])]);
					let t630 = splat(255u32);
					let t631 = words1(t629);
					stj_u32(live, t630, |j| (x1 as *mut u8).add(t631[j] as usize * 1));
					let t632: R<1> = R([vaddq_u32(x21[0], t52[0])]);
					let t633: R<1> = R([vmulq_u32(t52[0], t632[0])]);
					let t634: R<1> = R([vaddq_u32(x4[0], t633[0])]);
					let t635 = words1(t634);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t635[j] as usize * 1));
					let t636 = splat(5u32);
					let t637: R<1> = R([vaddq_u32(x21[0], t636[0])]);
					let t638: R<1> = R([vmulq_u32(t52[0], t637[0])]);
					let t639: R<1> = R([vaddq_u32(x4[0], t638[0])]);
					let t640 = words1(t639);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t640[j] as usize * 1));
					let t641: R<1> = R([vaddq_u32(x21[0], t615[0])]);
					let t642: R<1> = R([vmulq_u32(t52[0], t641[0])]);
					let t643: R<1> = R([vaddq_u32(x4[0], t642[0])]);
					let t644 = words1(t643);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t644[j] as usize * 1));
					x72 = t8;
					x73 = 0u32;
					let mut t645 = live;
					loop {
						let t646 = splat(x73);
						let t647: R<1> = R([vcltq_u32(t646[0], x20[0])]);
						t645 = R([vandq_u32(t645[0], t647[0])]);
						if !any(&t645) { break; }
						let t648 = splat64(((-1i32) as i64) as u64);
						let t649 = splat64(((-1i32) as i64) as u64);
						let t650 = splat(x73);
						x74 = ic410caec45c8c914(l, lid0, t645, x0, x5, x6, t648, t649, t650);
						let t651: R<1> = R([vceqq_u32(x74[0], t1[0])]);
						let t652: R<1> = R([vandq_u32(t645[0], t651[0])]);
						{
							res = R([vbslq_u32(t652[0], t56[0], res[0])]);
							live = R([vbicq_u32(live[0], t652[0])]);
						}
						let t653: R<1> = R([vandq_u32(t645[0], live[0])]);
						if any(&t653) {
							let t654 = cat_w(lo(x74), Z1);
							x76 = ia3b0d74f9fa584b0(l, lid0, t653, x0, x5, t654, &mut x75);
							x77 = t8;
							let t655: R<1> = R([vaddq_u32(x21[0], t56[0])]);
							let t656 = splat(4u32.wrapping_mul(x73));
							x78 = R([vaddq_u32(t655[0], t656[0])]);
							let t657: R<1> = R([vceqq_u32(x76[0], t9[0])]);
							let t658: R<1> = R([vandq_u32(t653[0], t657[0])]);
							if any(&t658) {
								let t659: R<1>;
								let t660 = bits(&t658);
								if t660.count_ones() <= 2 {
									let t661 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t662 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
									let t663 = core::mem::transmute::<R<2>, [u32; 32]>(x75);
									let mut t664 = [0u32; 16];
									let mut t665 = t660;
									while t665 != 0 {
										let j = t665.trailing_zeros() as usize;
										t665 &= t665 - 1;
										let t666 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t661[j], t662[j], ((t663[16 + j] as u64) << 32 | t663[j] as u64) as i64);
										t664[j] = t666;
									}
									t659 = core::mem::transmute::<[u32; 16], R<1>>(t664);
								} else {
									t659 = ib4ba6d4e10d9f135(l, lid0, t658, x1, x4, x21, x75);
								}
								x79 = t659;
								let t667: R<1> = R([vceqq_u32(x79[0], t1[0])]);
								let t668: R<1> = R([vandq_u32(t658[0], t667[0])]);
								{
									res = R([vbslq_u32(t668[0], t615[0], res[0])]);
									live = R([vbicq_u32(live[0], t668[0])]);
								}
								let t669: R<1> = R([vandq_u32(t658[0], live[0])]);
								if any(&t669) {
									x76 = R([vbslq_u32(t669[0], t10[0], x76[0])]);
									let t670: R<1> = R([vaddq_u32(x79[0], t9[0])]);
									let t671: R<1> = R([vmulq_u32(t52[0], t670[0])]);
									let t672: R<1> = R([vaddq_u32(x4[0], t671[0])]);
									let t673 = ix_on(t669, t672);
									let t674 = ld_u32(x1 as *const u8, t673, 1);
									x77 = R([vbslq_u32(t669[0], t674[0], x77[0])]);
								}
							}
							let t675: R<1> = R([vbicq_u32(t653[0], t657[0])]);
							if any(&t675) {
								let t676: R<1> = R([vceqq_u32(x76[0], t615[0])]);
								let t677: R<1> = R([vandq_u32(t675[0], t676[0])]);
								{
									res = R([vbslq_u32(t677[0], t615[0], res[0])]);
									live = R([vbicq_u32(live[0], t677[0])]);
								}
								let t678: R<1> = R([vbicq_u32(t675[0], t676[0])]);
								if any(&t678) {
									let t679: R<1> = R([vceqq_u32(x76[0], t8[0])]);
									let t680: R<1> = R([vandq_u32(t678[0], t679[0])]);
									{
										res = R([vbslq_u32(t680[0], t56[0], res[0])]);
										live = R([vbicq_u32(live[0], t680[0])]);
									}
								}
							}
							let t681: R<1> = R([vandq_u32(t653[0], live[0])]);
							if any(&t681) {
								let t682 = splat(1u32.wrapping_shl(x73 as u32));
								let t683: R<1> = R([vorrq_u32(x72[0], t682[0])]);
								x72 = R([vbslq_u32(t681[0], t683[0], x72[0])]);
								let t684: R<1> = R([vmulq_u32(t52[0], x78[0])]);
								let t685: R<1> = R([vaddq_u32(x4[0], t684[0])]);
								let t686 = words1(t685);
								stj_u32(t681, x76, |j| (x1 as *mut u8).add(t686[j] as usize * 1));
								let t687: R<1> = R([vaddq_u32(x78[0], t9[0])]);
								let t688: R<1> = R([vmulq_u32(t52[0], t687[0])]);
								let t689: R<1> = R([vaddq_u32(x4[0], t688[0])]);
								let t690 = words1(t689);
								stj_u32(t681, x77, |j| (x1 as *mut u8).add(t690[j] as usize * 1));
								let t691: R<1> = R([x75[0]]);
								let t692: R<1> = R([vaddq_u32(x78[0], t10[0])]);
								let t693: R<1> = R([vmulq_u32(t52[0], t692[0])]);
								let t694: R<1> = R([vaddq_u32(x4[0], t693[0])]);
								let t695 = words1(t694);
								stj_u32(t681, t691, |j| (x1 as *mut u8).add(t695[j] as usize * 1));
								let t696 = shr64(x75, 32u64 as u32);
								let t697: R<1> = R([t696[0]]);
								let t698: R<1> = R([vaddq_u32(x78[0], t626[0])]);
								let t699: R<1> = R([vmulq_u32(t52[0], t698[0])]);
								let t700: R<1> = R([vaddq_u32(x4[0], t699[0])]);
								let t701 = words1(t700);
								stj_u32(t681, t697, |j| (x1 as *mut u8).add(t701[j] as usize * 1));
							}
						}
						let t702: R<1> = R([vandq_u32(t645[0], live[0])]);
						let t703 = x73;
						x73 = x73.wrapping_add(1u32);
						t645 = R([vandq_u32(t645[0], live[0])]);
					}
					if any(&live) {
						let t704 = splat(7u32);
						let t705: R<1> = R([vaddq_u32(x21[0], t704[0])]);
						let t706: R<1> = R([vmulq_u32(t52[0], t705[0])]);
						let t707: R<1> = R([vaddq_u32(x4[0], t706[0])]);
						let t708 = words1(t707);
						stj_u32(live, x72, |j| (x1 as *mut u8).add(t708[j] as usize * 1));
						let t709: R<1> = R([vaddq_u32(x4[0], t82[0])]);
						let t710 = words1(t709);
						stj_u32(live, x22, |j| (x1 as *mut u8).add(t710[j] as usize * 1));
						res = R([vbslq_u32(live[0], t8[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `wv_is_end`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i432ee795c44c84ee(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(6u32);
	let t1: R<1> = R([vceqq_u32(x0[0], t0[0])]);
	let t2 = splat(8u32);
	let t3: R<1> = R([vceqq_u32(x0[0], t2[0])]);
	res = R([vorrq_u32(t1[0], t3[0])]);
	return res;
}

/// `wv_owner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i433e69b9369c774b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	let t1 = ie3f59bb709e17b41(l, lid0, live, t0, x1);
	let t2 = i432ee795c44c84ee(l, lid0, live, t1);
	let t3 = splat(if x2 < (x0.wrapping_add(456usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
	let t4: R<1> = R([vandq_u32(t2[0], t3[0])]);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8 = splat(5u32);
		t5 = R([vbslq_u32(t6[0], t8[0], t5[0])]);
	}
	if any(&t7) {
		let t9: R<1>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t12 = [0u32; 16];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = ic848a1b9e59e9e96(l, lid0, splat(u32::MAX), x0, t11[j]);
				t12[j] = t14;
			}
			t9 = core::mem::transmute::<[u32; 16], R<1>>(t12);
		} else {
			let t15 = splat64(x0 as usize as u64);
			t9 = ie3f59bb709e17b41(l, lid0, t7, t15, x1);
		}
		let t16: R<1>;
		let t17 = bits(&t7);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<1>, [u32; 16]>(t9);
			let mut t19 = [0u32; 16];
			let mut t20 = t17;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = id46bae68a696b38f(l, lid0, splat(u32::MAX), t18[j]);
				t19[j] = t21;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t19);
		} else {
			t16 = if6b32ef2b360713a(l, lid0, t7, t9);
		}
		t5 = R([vbslq_u32(t7[0], t16[0], t5[0])]);
	}
	res = t5;
	return res;
}

/// `merge_places_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4345bc92ea12dbf9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t7 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t8 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		let t10 = i3587e9efd9ca59e9(l, lid0, live, t5, t9);
		let t11 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t12 = i78f67fed557d87ff(l, lid0, live, t0.as_ptr(), x8);
		let t13: u32 = (t11.as_ptr() as *const u32).read_unaligned().wrapping_mul((t12.as_ptr().wrapping_add(228usize) as *const u32).read_unaligned().wrapping_add(1u32));
		let t14 = i3587e9efd9ca59e9(l, lid0, live, t10, t13);
		let t15 = ic2fb3db72f4cba9e(l, lid0, live, (t0.as_ptr().wrapping_add(16usize) as *const *const u8).read_unaligned());
		let t16 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		t4 = i3587e9efd9ca59e9(l, lid0, live, t14, t15.wrapping_mul(t16));
	}
	res = t4;
	return res;
}

/// `delta_stopped`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43961c6d73e6846f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	if !t0 {
		t0 = (x0.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	}
	res = t0;
	return res;
}

/// `phase_freeze`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43b050164629515a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i5d1e6755a9f85b05(l, lid0, live, x1);
	let t1 = i7e18a80d14e51ea7(l, lid0, live, x0);
	if34c62a603e7e2dc(l, lid0, live, x1, t0, (a0.wrapping_add(48usize) as *const u8).read_unaligned() as u32, (t1.as_ptr() as *const u32).read_unaligned());
	let t2 = i51ca57f8c0a59267(l, lid0, live, x0, x1);
	let t3 = i089732c819d78a5d(l, lid0, live, t2.as_ptr());
	let t4 = i5d1e6755a9f85b05(l, lid0, live, x1);
	(x1.wrapping_add((t4.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(t3);
	let t5 = ib8f6ffb1bfcd4b89(l, lid0, live, x1);
	if34c62a603e7e2dc(l, lid0, live, x1, t5, 0u32, 0u32);
	let t6 = i5f24ed675e925d7d(l, lid0, live, x1);
	if34c62a603e7e2dc(l, lid0, live, x1, t6, 0u32, 0u32);
}

/// `delta_start`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43b1945caa0dc020(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let [mut x2, mut x3] = [Z1; 2];
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	x2 = Z1;
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t6 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t7 = [0u32; 32];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i23fa898e87babca6(l, lid0, splat(u32::MAX), ((t5[16 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j]);
				let t10: u64 = t9 as usize as u64;
				t7[j] = t10 as u32;
				t7[16 + j] = (t10 >> 32) as u32;
			}
			t3 = core::mem::transmute::<[u32; 32], R<2>>(t7);
		} else {
			t3 = i24e21c856eda1733(l, lid0, t0, x0, x3);
		}
		x4 = t3;
		let t11 = addrs_w(x4, t0);
		let t12: R<1>;
		let t13 = bits(&t0);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
			let mut t15 = [0u32; 16];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t14[16 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8);
				t15[j] = if t17 { u32::MAX } else { 0 };
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t15);
		} else {
			t12 = i4b7806d9e7fd4f05(l, lid0, t0, x4);
		}
		let t18: R<1> = R([vmvnq_u32(t12[0])]);
		let t19: R<1> = R([vandq_u32(t0[0], t18[0])]);
		if any(&t19) {
			let t20: R<1>;
			let t21 = bits(&t19);
			if t21.count_ones() <= 2 {
				let t22 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
				let mut t23 = [0u32; 16];
				let mut t24 = t21;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = if298084b9426c423(l, lid0, splat(u32::MAX), ((t22[16 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8);
					t23[j] = t25;
				}
				t20 = core::mem::transmute::<[u32; 16], R<1>>(t23);
			} else {
				t20 = i2c932108ba5b6433(l, lid0, t19, x4);
			}
			let t26: R<1> = R([vaddq_u32(x2[0], t20[0])]);
			res = R([vbslq_u32(t19[0], t26[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		let t27: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t27) {
			let t28: R<1>;
			let t29 = bits(&t27);
			if t29.count_ones() <= 2 {
				let t30 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
				let mut t31 = [0u32; 16];
				let mut t32 = t29;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), ((t30[16 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8);
					t31[j] = t33;
				}
				t28 = core::mem::transmute::<[u32; 16], R<1>>(t31);
			} else {
				t28 = ifffd04008e69d207(l, lid0, t27, x4);
			}
			let t34: R<1> = R([vaddq_u32(x2[0], t28[0])]);
			x2 = R([vbslq_u32(t27[0], t34[0], x2[0])]);
			let t35: R<1>;
			let t36 = bits(&t27);
			if t36.count_ones() <= 2 {
				let t37 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
				let mut t38 = [0u32; 16];
				let mut t39 = t36;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = i62d8bbccd25488cd(l, lid0, splat(u32::MAX), ((t37[16 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8);
					t38[j] = t40;
				}
				t35 = core::mem::transmute::<[u32; 16], R<1>>(t38);
			} else {
				t35 = i096028717b329210(l, lid0, t27, x4);
			}
			x3 = t35;
		}
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x2[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ukl_atomic_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43c26d38fba320c6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 16];
	for r in 0..1 { vst1q_u32(t0.as_mut_ptr().add(16 * r), live[r]); }
	let mut t1 = [0u32; 16];
	let mut t2 = 0u32;
	for j in 0..16 { t1[j] = t2; t2 += t0[j] & 1; }
	let t3: R<1> = R([vld1q_u32(t1.as_ptr().add(0))]);
	let t4 = AtomicU32::from_ptr(x0 as *mut u32).fetch_add(x1.wrapping_mul(t2), Relaxed);
	res = R([vmlaq_u32(vdupq_n_u32(t4), t3[0], vdupq_n_u32(x1))]);
	return res;
}

/// `cands_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43d14417e5c076d2(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8) -> [u8; 24] {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: bool = false;
	let mut x2_21: u8 = 0;
	let mut x2_22: u16 = 0;
	let mut live = splat(u32::MAX);
	let mut res: [u8; 24] = [0u8; 24];
	x2_0 = a0;
	x2_4 = a1;
	x2_8 = i79a67b89af92e6ed(l, lid0, splat(u32::MAX), arg0, a0);
	x2_12 = i79a67b89af92e6ed(l, lid0, splat(u32::MAX), arg0, a1);
	x3 = a1;
	x4 = 0u32;
	loop {
		let mut t0: bool = x3 != 4294967295u32;
		if t0 {
			t0 = x3 != a0;
		}
		if !t0 { break; }
		let t1 = iccf92246b536d40a(l, lid0, splat(u32::MAX), arg0, x3);
		let t2 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t1.as_ptr());
		x4 = x4.wrapping_add(t2);
		x3 = (t1.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned();
	}
	let mut t3: bool = a0 == 4294967295u32;
	if !t3 {
		t3 = x3 != a0;
	}
	x2_20 = t3;
	let t4: u32;
	if x2_20 {
		let t5: u32;
		if ((x2_8) > (x2_12)) {
			t5 = x2_8;
		} else {
			t5 = x2_12;
		}
		t4 = t5;
	} else {
		t4 = x2_12.wrapping_sub(x2_8).wrapping_add(x4);
	}
	x2_16 = t4;
	let mut t6 = [0u8; 24];
	(t6.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
	(t6.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
	(t6.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t6.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t6.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t6.as_mut_ptr().add(20) as *mut bool).write_unaligned(x2_20);
	(t6.as_mut_ptr().add(21) as *mut u8).write_unaligned(x2_21);
	(t6.as_mut_ptr().add(22) as *mut u16).write_unaligned(x2_22);
	res = (t6.as_ptr() as *const [u8; 24]).read_unaligned();
	return res;
}

/// `clif_f16_slot`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i441ddada7021dfc0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i097996eee91be24d(l, lid0, live, x0, &mut (*x1), 0u32, x2);
	return res;
}

/// `state_owner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44227a70812e0d62(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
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
		let t3 = i134db8613b1ab0de(l, lid0, t0, x0, x3);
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

/// `house_hash_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i445fe583227e7ddc(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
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
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i45ec392597444c18(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 16];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = ib969cad30dabc045(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib969cad30dabc045(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t31[j]);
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

/// `merge_passes_more`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4464444c16b1aa87(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = if8f9aedd80c5c525(l, lid0, splat(u32::MAX), arg0, x1, x2, 0i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t1, x6_36);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0ae9de9c8bf4cb17(l, lid0, x7_0, 12u32, x6_36);
	return res;
}

/// `wv_outputs`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44736e6c04613206(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: u32, x8: R<1>, x9: u32, x10: *const u8, x11: R<1>) -> R<1> {
	let mut x13: u32 = 0;
	let [mut x12, mut x15, mut x16, mut x18, mut x19, mut x20, mut x21, mut x23, mut x24, mut x25] = [Z1; 10];
	let [mut x14, mut x17, mut x22] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = ie3f59bb709e17b41(l, lid0, live, t0, x8);
	let t2 = i432ee795c44c84ee(l, lid0, live, t1);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		if ((x10) != (((0u64) as u64 as usize as *const u8))) {
			let t4 = bits(&t3);
			if t4.count_ones() <= 2 {
				let t5 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
				let mut t6 = t4;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i98747490a51aa722(l, lid0, splat(u32::MAX), x6, x7.wrapping_add(j as u32), x10, t5[j], 1i32, 4294967295u32, 0u32);
				}
			} else {
				let t7 = splat64(x6 as usize as u64);
				let t8 = iota(x7);
				let t9 = splat(4294967295u32);
				let t10 = Z1;
				ib34899c41a35db44(l, lid0, t3, t7, t8, x10, x11, 1i32, t9, t10);
			}
		}
		let t11 = splat(1u32);
		res = R([vbslq_u32(t3[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t12: R<1>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let mut t14 = [0u32; 16];
			let mut t15 = t13;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x6, x7.wrapping_add(j as u32), 0u32);
				t14[j] = t16;
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			let t17 = splat64(x6 as usize as u64);
			let t18 = iota(x7);
			let t19 = Z1;
			t12 = i5eb6b67aede8ef98(l, lid0, live, t17, t18, t19);
		}
		let t20 = ix_on(live, t12);
		let t21 = ld_u32(x6 as *const u8, t20, 1);
		let t22: R<1>;
		let t23 = bits(&live);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<1>, [u32; 16]>(t21);
			let mut t25 = [0u32; 16];
			let mut t26 = t23;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = i40d7fc972253f69e(l, lid0, splat(u32::MAX), x1, t24[j]);
				t25[j] = t27;
			}
			t22 = core::mem::transmute::<[u32; 16], R<1>>(t25);
		} else {
			t22 = ie87b9e27d1fb4d24(l, lid0, live, x1, t21);
		}
		let t28 = Z1;
		let t29: R<1> = R([vcneq_u32(t22[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
		if any(&t30) {
			let t31 = iota(x7);
			let t32 = i9360360d5ea4c073(l, lid0, t30, arg0, x1, x4, x6, t31);
			let t33 = i18000daa91dd572a(l, lid0, t30, t32.as_ptr() as *const u8, 0u32, x5, x8, x10, x11);
			res = R([vbslq_u32(t30[0], t33[0], res[0])]);
			live = R([vbicq_u32(live[0], t30[0])]);
		}
		if any(&live) {
			let t34: R<1>;
			let t35 = bits(&live);
			if t35.count_ones() <= 2 {
				let mut t36 = [0u32; 16];
				let mut t37 = t35;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x6, x7.wrapping_add(j as u32), 1u32);
					t36[j] = t38;
				}
				t34 = core::mem::transmute::<[u32; 16], R<1>>(t36);
			} else {
				let t39 = splat64(x6 as usize as u64);
				let t40 = iota(x7);
				let t41 = splat(1u32);
				t34 = i5eb6b67aede8ef98(l, lid0, live, t39, t40, t41);
			}
			let t42 = ix_on(live, t34);
			x12 = ld_u32(x6 as *const u8, t42, 1);
			let t43 = i17899a62daded2ff(l, lid0, live, arg0, x2, x12, x3);
			let t44: R<2>;
			let t45 = bits(&live);
			if t45.count_ones() <= 2 {
				let t46 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
				let mut t47 = [0u32; 32];
				let mut t48 = t45;
				while t48 != 0 {
					let j = t48.trailing_zeros() as usize;
					t48 &= t48 - 1;
					let t49 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x2, t46[j]);
					let t50: u64 = t49 as u64;
					t47[j] = t50 as u32;
					t47[16 + j] = (t50 >> 32) as u32;
				}
				t44 = core::mem::transmute::<[u32; 32], R<2>>(t47);
			} else {
				t44 = iad27f547e8f12d89(l, lid0, live, x2, x12);
			}
			x14 = t44;
			x15 = t28;
			let mut t51: bool = x9 == 1u32;
			if !t51 {
				t51 = x9 == 2u32;
			}
			if t51 {
				let t52: R<1>;
				let t53 = bits(&live);
				if t53.count_ones() <= 2 {
					let t54 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
					let mut t55 = [0u32; 16];
					let mut t56 = t53;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), x1, t54[j]);
						t55[j] = t57;
					}
					t52 = core::mem::transmute::<[u32; 16], R<1>>(t55);
				} else {
					let t58 = splat64(x1 as usize as u64);
					t52 = iad5df55d7c5124bd(l, lid0, live, t58, x8);
				}
				x16 = t52;
				let t59: R<2>;
				let t60 = bits(&live);
				if t60.count_ones() <= 2 {
					let t61 = core::mem::transmute::<R<2>, [u32; 32]>(x14);
					let t62 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
					let mut t63 = [0u32; 32];
					let mut t64 = t60;
					while t64 != 0 {
						let j = t64.trailing_zeros() as usize;
						t64 &= t64 - 1;
						let t65: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
						let t66 = i140bac435834a0e3(l, lid0, x1, t65, ((t61[16 + j] as u64) << 32 | t61[j] as u64) as i64, x6, x7.wrapping_add(j as u32), t62[j]);
						t63[j] = vgetq_lane_u32::<0>(t66[0]);
						t63[16 + j] = vgetq_lane_u32::<0>(t66[1]);
					}
					t59 = core::mem::transmute::<[u32; 32], R<2>>(t63);
				} else {
					let t67 = iota(0u32);
					let t68: R<1> = R([vmulq_u32(t67[0], vdupq_n_u32(168))]);
					let t69: R<1> = R([vmulhiq_u32(t67[0], vdupq_n_u32(168))]);
					let t70 = cat_w(lo(t68), lo(t69));
					let t71 = splat64((t43.as_ptr() as *const u8) as usize as u64) + t70;
					let t72 = cat_w(lo(t71), hi(t71));
					t59 = if15eec92dc387f5c(l, lid0, live, x1, t72, x14, x6, x7, x8);
				}
				x17 = t59;
				x18 = R([x17[0]]);
				let t73 = shr64(x17, 32u64 as u32);
				x19 = R([t73[0]]);
				let t74: R<1>;
				let t75 = bits(&live);
				if t75.count_ones() <= 2 {
					let t76 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
					let t77 = core::mem::transmute::<R<1>, [u32; 16]>(x18);
					let mut t78 = [0u32; 16];
					let mut t79 = t75;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
						let t81 = i76acb8dbef277f11(l, lid0, splat(u32::MAX), t80, t76[j], t77[j]);
						t78[j] = vgetq_lane_u32::<0>(t81[0]);
					}
					t74 = core::mem::transmute::<[u32; 16], R<1>>(t78);
				} else {
					t74 = i231c235da155e5b7(l, lid0, live, t43.as_ptr() as *const u8, 0u32, x19, x18);
				}
				x20 = t74;
				let mut t82 = live;
				loop {
					let t83 = splat(4294967295u32);
					let t84: R<1> = R([vcneq_u32(x20[0], t83[0])]);
					t82 = R([vandq_u32(t82[0], t84[0])]);
					if !any(&t82) { break; }
					let t85: R<1>;
					let t86 = bits(&t82);
					if t86.count_ones() <= 2 {
						let t87 = core::mem::transmute::<R<2>, [u32; 32]>(x14);
						let t88 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
						let t89 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
						let mut t90 = [0u32; 16];
						let mut t91 = t86;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							let t92: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t93 = i80ed2983b35b6e2b(l, lid0, x1, t92, ((t87[16 + j] as u64) << 32 | t87[j] as u64) as i64, x6, x7.wrapping_add(j as u32), t88[j], t89[j]);
							t90[j] = vgetq_lane_u32::<0>(t93[0]);
						}
						t85 = core::mem::transmute::<[u32; 16], R<1>>(t90);
					} else {
						let t94 = iota(0u32);
						let t95: R<1> = R([vmulq_u32(t94[0], vdupq_n_u32(168))]);
						let t96: R<1> = R([vmulhiq_u32(t94[0], vdupq_n_u32(168))]);
						let t97 = cat_w(lo(t95), lo(t96));
						let t98 = splat64((t43.as_ptr() as *const u8) as usize as u64) + t97;
						let t99 = cat_w(lo(t98), hi(t98));
						t85 = i039ab9986397a9a1(l, lid0, t82, x1, t99, x14, x6, x7, x8, x20);
					}
					let t100: R<1> = R([vandq_u32(t82[0], t85[0])]);
					{
						if ((x10) != (((0u64) as u64 as usize as *const u8))) {
							let t101: R<1> = R([vaddq_u32(x11[0], x15[0])]);
							let t102 = bits(&t100);
							if t102.count_ones() <= 2 {
								let t103 = core::mem::transmute::<R<1>, [u32; 16]>(t101);
								let t104 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
								let t105 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
								let mut t106 = t102;
								while t106 != 0 {
									let j = t106.trailing_zeros() as usize;
									t106 &= t106 - 1;
									i98747490a51aa722(l, lid0, splat(u32::MAX), x6, x7.wrapping_add(j as u32), x10, t103[j], 1i32, t104[j], t105[j]);
								}
							} else {
								let t107 = splat64(x6 as usize as u64);
								let t108 = iota(x7);
								ib34899c41a35db44(l, lid0, t100, t107, t108, x10, t101, 1i32, x16, x20);
							}
						}
						let t109 = x15;
						x15 = R([vsubq_u32(x15[0], t100[0])]);
					}
					let t110: R<1> = R([vandq_u32(t82[0], live[0])]);
					let t111: R<1>;
					let t112 = bits(&t110);
					if t112.count_ones() <= 2 {
						let t113 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
						let t114 = core::mem::transmute::<R<1>, [u32; 16]>(x18);
						let t115 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
						let mut t116 = [0u32; 16];
						let mut t117 = t112;
						while t117 != 0 {
							let j = t117.trailing_zeros() as usize;
							t117 &= t117 - 1;
							let t118: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t119 = i31efad080ea63b2f(l, lid0, splat(u32::MAX), t118, t113[j], t114[j], t115[j]);
							t116[j] = vgetq_lane_u32::<0>(t119[0]);
						}
						t111 = core::mem::transmute::<[u32; 16], R<1>>(t116);
					} else {
						let t120 = iota(0u32);
						let t121: R<1> = R([vmulq_u32(t120[0], vdupq_n_u32(168))]);
						let t122: R<1> = R([vmulhiq_u32(t120[0], vdupq_n_u32(168))]);
						let t123 = cat_w(lo(t121), lo(t122));
						let t124 = splat64((t43.as_ptr() as *const u8) as usize as u64) + t123;
						let t125 = cat_w(lo(t124), hi(t124));
						t111 = iaa488a4acb8e10e9(l, lid0, t110, t125, x19, x18, x20);
					}
					x20 = t111;
				}
				res = R([vbslq_u32(live[0], x15[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
			if any(&live) {
				if ((x9) == (3u32)) {
					x21 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					let t126: R<2>;
					let t127 = bits(&live);
					if t127.count_ones() <= 2 {
						let t128 = core::mem::transmute::<R<2>, [u32; 32]>(x14);
						let t129 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
						let mut t130 = [0u32; 32];
						let mut t131 = t127;
						while t131 != 0 {
							let j = t131.trailing_zeros() as usize;
							t131 &= t131 - 1;
							let t132: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t133 = i140bac435834a0e3(l, lid0, x1, t132, ((t128[16 + j] as u64) << 32 | t128[j] as u64) as i64, x6, x7.wrapping_add(j as u32), t129[j]);
							t130[j] = vgetq_lane_u32::<0>(t133[0]);
							t130[16 + j] = vgetq_lane_u32::<0>(t133[1]);
						}
						t126 = core::mem::transmute::<[u32; 32], R<2>>(t130);
					} else {
						let t134 = iota(0u32);
						let t135: R<1> = R([vmulq_u32(t134[0], vdupq_n_u32(168))]);
						let t136: R<1> = R([vmulhiq_u32(t134[0], vdupq_n_u32(168))]);
						let t137 = cat_w(lo(t135), lo(t136));
						let t138 = splat64((t43.as_ptr() as *const u8) as usize as u64) + t137;
						let t139 = cat_w(lo(t138), hi(t138));
						t126 = if15eec92dc387f5c(l, lid0, live, x1, t139, x14, x6, x7, x8);
					}
					x22 = t126;
					x23 = R([x22[0]]);
					let t140 = shr64(x22, 32u64 as u32);
					x24 = R([t140[0]]);
					let t141: R<1>;
					let t142 = bits(&live);
					if t142.count_ones() <= 2 {
						let t143 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
						let t144 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
						let mut t145 = [0u32; 16];
						let mut t146 = t142;
						while t146 != 0 {
							let j = t146.trailing_zeros() as usize;
							t146 &= t146 - 1;
							let t147: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t148 = i76acb8dbef277f11(l, lid0, splat(u32::MAX), t147, t143[j], t144[j]);
							t145[j] = vgetq_lane_u32::<0>(t148[0]);
						}
						t141 = core::mem::transmute::<[u32; 16], R<1>>(t145);
					} else {
						t141 = i231c235da155e5b7(l, lid0, live, t43.as_ptr() as *const u8, 0u32, x24, x23);
					}
					x25 = t141;
					let mut t149 = live;
					let mut t150 = Z1;
					loop {
						let t151 = splat(4294967295u32);
						let t152: R<1> = R([vcneq_u32(x25[0], t151[0])]);
						t149 = R([vandq_u32(vbicq_u32(t149[0], t150[0]), t152[0])]);
						if !any(&t149) { break; }
						let t153: R<1>;
						let t154 = bits(&t149);
						if t154.count_ones() <= 2 {
							let t155 = core::mem::transmute::<R<2>, [u32; 32]>(x14);
							let t156 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
							let t157 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
							let mut t158 = [0u32; 16];
							let mut t159 = t154;
							while t159 != 0 {
								let j = t159.trailing_zeros() as usize;
								t159 &= t159 - 1;
								let t160: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
								let t161 = i80ed2983b35b6e2b(l, lid0, x1, t160, ((t155[16 + j] as u64) << 32 | t155[j] as u64) as i64, x6, x7.wrapping_add(j as u32), t156[j], t157[j]);
								t158[j] = vgetq_lane_u32::<0>(t161[0]);
							}
							t153 = core::mem::transmute::<[u32; 16], R<1>>(t158);
						} else {
							let t162 = iota(0u32);
							let t163: R<1> = R([vmulq_u32(t162[0], vdupq_n_u32(168))]);
							let t164: R<1> = R([vmulhiq_u32(t162[0], vdupq_n_u32(168))]);
							let t165 = cat_w(lo(t163), lo(t164));
							let t166 = splat64((t43.as_ptr() as *const u8) as usize as u64) + t165;
							let t167 = cat_w(lo(t166), hi(t166));
							t153 = i039ab9986397a9a1(l, lid0, t149, x1, t167, x14, x6, x7, x8, x25);
						}
						let t168: R<1> = R([vandq_u32(t149[0], t153[0])]);
						if any(&t168) {
							let t169 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x21 = R([vbslq_u32(t168[0], t169[0], x21[0])]);
							t150 = R([vorrq_u32(t150[0], t168[0])]);
						}
						let t170: R<1> = R([vbicq_u32(vandq_u32(t149[0], live[0]), t150[0])]);
						let t171: R<1>;
						let t172 = bits(&t170);
						if t172.count_ones() <= 2 {
							let t173 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
							let t174 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
							let t175 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
							let mut t176 = [0u32; 16];
							let mut t177 = t172;
							while t177 != 0 {
								let j = t177.trailing_zeros() as usize;
								t177 &= t177 - 1;
								let t178: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
								let t179 = i31efad080ea63b2f(l, lid0, splat(u32::MAX), t178, t173[j], t174[j], t175[j]);
								t176[j] = vgetq_lane_u32::<0>(t179[0]);
							}
							t171 = core::mem::transmute::<[u32; 16], R<1>>(t176);
						} else {
							let t180 = iota(0u32);
							let t181: R<1> = R([vmulq_u32(t180[0], vdupq_n_u32(168))]);
							let t182: R<1> = R([vmulhiq_u32(t180[0], vdupq_n_u32(168))]);
							let t183 = cat_w(lo(t181), lo(t182));
							let t184 = splat64((t43.as_ptr() as *const u8) as usize as u64) + t183;
							let t185 = cat_w(lo(t184), hi(t184));
							t171 = iaa488a4acb8e10e9(l, lid0, t170, t185, x24, x23, x25);
						}
						x25 = t171;
					}
					let t186: R<1>;
					let t187 = bits(&live);
					if t187.count_ones() <= 2 {
						let t188 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
						let mut t189 = [0u32; 16];
						let mut t190 = t187;
						while t190 != 0 {
							let j = t190.trailing_zeros() as usize;
							t190 &= t190 - 1;
							let t191 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), x1, t188[j]);
							t189[j] = if t191 { u32::MAX } else { 0 };
						}
						t186 = core::mem::transmute::<[u32; 16], R<1>>(t189);
					} else {
						let t192 = splat64(x1 as usize as u64);
						t186 = i9b718872bf565273(l, lid0, live, t192, x8);
					}
					let t193: R<1> = R([vshrq_n_u32::<31>(x21[0])]);
					let t194: R<1> = R([vshrq_n_u32::<31>(t186[0])]);
					let t195: R<1> = R([vcneq_u32(t193[0], t194[0])]);
					let mut t196 = Z1;
					let t197: R<1> = R([vandq_u32(live[0], t195[0])]);
					let t198: R<1> = R([vbicq_u32(live[0], t195[0])]);
					{
						let t199 = splat(1u32);
						t196 = R([vbslq_u32(t197[0], t199[0], t196[0])]);
					}
					{
						t196 = R([vbslq_u32(t198[0], t28[0], t196[0])]);
					}
					x15 = t196;
				} else {
					let t200: R<1>;
					let t201 = bits(&live);
					if t201.count_ones() <= 2 {
						let t202 = core::mem::transmute::<R<2>, [u32; 32]>(x14);
						let t203 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
						let mut t204 = [0u32; 16];
						let mut t205 = t201;
						while t205 != 0 {
							let j = t205.trailing_zeros() as usize;
							t205 &= t205 - 1;
							let t206: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t207 = ie3311545432d75b0(l, lid0, x1, t206, ((t202[16 + j] as u64) << 32 | t202[j] as u64) as i64, x6, x7.wrapping_add(j as u32), t203[j]);
							t204[j] = vgetq_lane_u32::<0>(t207[0]);
						}
						t200 = core::mem::transmute::<[u32; 16], R<1>>(t204);
					} else {
						let t208 = iota(0u32);
						let t209: R<1> = R([vmulq_u32(t208[0], vdupq_n_u32(168))]);
						let t210: R<1> = R([vmulhiq_u32(t208[0], vdupq_n_u32(168))]);
						let t211 = cat_w(lo(t209), lo(t210));
						let t212 = splat64((t43.as_ptr() as *const u8) as usize as u64) + t211;
						let t213 = cat_w(lo(t212), hi(t212));
						t200 = i576086d3134f1a1a(l, lid0, live, x1, t213, x14, x6, x7, x8);
					}
					let mut t214 = Z1;
					let t215: R<1> = R([vandq_u32(live[0], t200[0])]);
					let t216: R<1> = R([vbicq_u32(live[0], t200[0])]);
					{
						let t217 = splat(1u32);
						t214 = R([vbslq_u32(t215[0], t217[0], t214[0])]);
					}
					{
						t214 = R([vbslq_u32(t216[0], t28[0], t214[0])]);
					}
					x15 = t214;
				}
				let t218 = splat(1u32);
				let t219: R<1> = R([vceqq_u32(x15[0], t218[0])]);
				let t220 = splat(if x10 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 });
				let t221: R<1> = R([vandq_u32(t219[0], t220[0])]);
				let t222: R<1> = R([vandq_u32(live[0], t221[0])]);
				{
					let t223 = bits(&t222);
					if t223.count_ones() <= 2 {
						let t224 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
						let mut t225 = t223;
						while t225 != 0 {
							let j = t225.trailing_zeros() as usize;
							t225 &= t225 - 1;
							i98747490a51aa722(l, lid0, splat(u32::MAX), x6, x7.wrapping_add(j as u32), x10, t224[j], 1i32, 4294967295u32, 0u32);
						}
					} else {
						let t226 = splat64(x6 as usize as u64);
						let t227 = iota(x7);
						let t228 = splat(4294967295u32);
						ib34899c41a35db44(l, lid0, t222, t226, t227, x10, x11, 1i32, t228, t28);
					}
				}
				res = R([vbslq_u32(live[0], x15[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `ch_sj`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4482cd6f36c0d1a2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(a0 as usize as u64);
	let t1 = splat(a1);
	let t2 = splat(3u32);
	res = i35c2d45e0abb7129(l, lid0, live, t0, t1, x1, t2);
	return res;
}

/// `text_hex`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44b6451f94dd9343(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, mut x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x4, mut x5] = [Z1; 2];
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1> = R([vcltq_u32(x1[0], x2[0])]);
	let t1: R<1> = R([x1[0]]);
	let t2 = x0 + cat_w(t1, Z1);
	let t3 = lda_u8(t2, live);
	let t4 = splat(43i32 as u32);
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		let t8 = x1;
		x1 = R([vsubq_u32(x1[0], t7[0])]);
	}
	let t9: R<1> = R([vceqq_u32(x1[0], x2[0])]);
	let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
	{
		let t11 = splat(4294967295u32);
		res = R([vbslq_u32(t10[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], t10[0])]);
	}
	if any(&live) {
		x3 = splat64(0u64);
		let mut t12 = live;
		loop {
			let t13: R<1> = R([vcltq_u32(x1[0], x2[0])]);
			t12 = R([vandq_u32(t12[0], t13[0])]);
			if !any(&t12) { break; }
			let t14: R<1> = R([x1[0]]);
			let t15 = x0 + cat_w(t14, Z1);
			x4 = lda_u8(t15, t12);
			let t16 = splat(48u32);
			let t17: R<1> = R([vsubq_u32(x4[0], t16[0])]);
			let t18 = splat(10u32);
			let t19: R<1> = R([vcltq_u32(t17[0], t18[0])]);
			let mut t20 = Z1;
			let t21: R<1> = R([vandq_u32(t12[0], t19[0])]);
			let t22: R<1> = R([vbicq_u32(t12[0], t19[0])]);
			{
				let t23: R<1> = R([vsubq_u32(x4[0], t16[0])]);
				t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
			}
			{
				let t24 = splat(32u32);
				let t25: R<1> = R([vorrq_u32(x4[0], t24[0])]);
				let t26 = splat(97u32);
				let t27: R<1> = R([vsubq_u32(t25[0], t26[0])]);
				let t28 = splat(6u32);
				let t29: R<1> = R([vcltq_u32(t27[0], t28[0])]);
				let mut t30 = Z1;
				let t31: R<1> = R([vandq_u32(t22[0], t29[0])]);
				let t32: R<1> = R([vbicq_u32(t22[0], t29[0])]);
				{
					let t33: R<1> = R([vorrq_u32(x4[0], t24[0])]);
					let t34: R<1> = R([vsubq_u32(t33[0], t26[0])]);
					let t35: R<1> = R([vaddq_u32(t34[0], t18[0])]);
					t30 = R([vbslq_u32(t31[0], t35[0], t30[0])]);
				}
				{
					let t36 = splat(16u32);
					t30 = R([vbslq_u32(t32[0], t36[0], t30[0])]);
				}
				t20 = R([vbslq_u32(t22[0], t30[0], t20[0])]);
			}
			x5 = t20;
			let t37 = splat(16u32);
			let t38: R<1> = R([vceqq_u32(x5[0], t37[0])]);
			let t39: R<1> = R([vandq_u32(t12[0], t38[0])]);
			{
				let t40 = splat(4294967295u32);
				res = R([vbslq_u32(t39[0], t40[0], res[0])]);
				live = R([vbicq_u32(live[0], t39[0])]);
			}
			let t41: R<1> = R([vandq_u32(t12[0], live[0])]);
			if any(&t41) {
				let t42 = x3 * splat64(16u64);
				let t43: R<1> = R([x5[0]]);
				let t44 = t42 + cat_w(t43, Z1);
				x3 = R(core::array::from_fn(|r| vbslq_u32(t41[0], t44[r], x3[r])));
				let t45 = lt64(splat64(4294967295u64), x3);
				let t46: R<1> = R([vandq_u32(t41[0], t45[0])]);
				{
					let t47 = splat(4294967295u32);
					res = R([vbslq_u32(t46[0], t47[0], res[0])]);
					live = R([vbicq_u32(live[0], t46[0])]);
				}
			}
			let t48: R<1> = R([vandq_u32(t12[0], live[0])]);
			let t49 = splat(1u32);
			let t50: R<1> = R([vaddq_u32(x1[0], t49[0])]);
			let t51 = x1;
			x1 = t50;
			t12 = R([vandq_u32(t12[0], live[0])]);
		}
		if any(&live) {
			let t52: R<1> = R([x3[0]]);
			res = R([vbslq_u32(live[0], t52[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `rr_counted`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44cc0483fd77e7fd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ibfe5968a097745a0(l, lid0, live, x0, x1);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4: R<1>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 16];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ic53750207a546cbd(l, lid0, splat(u32::MAX), x0, x1);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t4 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			t4 = ic53750207a546cbd(l, lid0, t2, x0, x1);
		}
		let t9 = splat(51u32);
		let t10: R<1> = R([vcltq_u32(t4[0], t9[0])]);
		t3 = R([vbslq_u32(t2[0], t10[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `text_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44ecaa5fe41c6be1(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: &mut R<1>, x2: &mut R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 56);
	let t3: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = Z1;
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 56);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
		let t9 = splat(1u32);
		let t10: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t10[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t11: R<1> = R([t8[0]]);
		let t12 = t7 + cat_w(t11, Z1);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 56);
		let t15: R<1> = R([vceqzq_u32(t14[0])]);
		let t16 = splat(92u32);
		let t17: R<1> = R([vcneq_u32(x3[0], t16[0])]);
		let t18: R<1> = R([vorrq_u32(t15[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		if any(&t19) {
			let t20 = splat(128u32);
			let t21: R<1> = R([vcltq_u32(x3[0], t20[0])]);
			let mut t22 = Z1;
			let t23: R<1> = R([vandq_u32(t19[0], t21[0])]);
			let t24: R<1> = R([vbicq_u32(t19[0], t21[0])]);
			{
				t22 = R([vbslq_u32(t23[0], t9[0], t22[0])]);
			}
			{
				let t25 = splat(224u32);
				let t26: R<1> = R([vcltq_u32(x3[0], t25[0])]);
				let mut t27 = Z1;
				let t28: R<1> = R([vandq_u32(t24[0], t26[0])]);
				let t29: R<1> = R([vbicq_u32(t24[0], t26[0])]);
				{
					let t30 = splat(2u32);
					t27 = R([vbslq_u32(t28[0], t30[0], t27[0])]);
				}
				{
					let t31 = splat(240u32);
					let t32: R<1> = R([vcltq_u32(x3[0], t31[0])]);
					let mut t33 = Z1;
					let t34: R<1> = R([vandq_u32(t29[0], t32[0])]);
					let t35: R<1> = R([vbicq_u32(t29[0], t32[0])]);
					{
						let t36 = splat(3u32);
						t33 = R([vbslq_u32(t34[0], t36[0], t33[0])]);
					}
					{
						let t37 = splat(4u32);
						t33 = R([vbslq_u32(t35[0], t37[0], t33[0])]);
					}
					t27 = R([vbslq_u32(t29[0], t33[0], t27[0])]);
				}
				t22 = R([vbslq_u32(t24[0], t27[0], t22[0])]);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t19[0], x3[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40: R<1> = R([vcltq_u32(t39[0], x4[0])]);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 56);
				let t43: R<1> = R([vcltq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t42[0])]);
				let t44: R<1> = R([vandq_u32(t40[0], t43[0])]);
				t38 = R([vandq_u32(t38[0], t44[0])]);
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 56);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t48: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t48[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t49: R<1> = R([t47[0]]);
				let t50 = t46 + cat_w(t49, Z1);
				let t51 = lda_u8(t50, t38);
				let t52: R<1> = R([vshlq_u32(t51[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
				let t53: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0], t52[0])]);
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t53[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
				let t54: R<1> = R([vandq_u32(t38[0], live[0])]);
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = R([vbslq_u32(t19[0], x4[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 56);
			let t58: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t57[0])]);
			let t59: R<1> = R([vandq_u32(live[0], t58[0])]);
			if any(&t59) {
				let t60 = i7d881ea48724f194(l, lid0, t59, t16, &mut (*x2));
				res = R([vbslq_u32(t59[0], t60[0], res[0])]);
				live = R([vbicq_u32(live[0], t59[0])]);
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 56);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t64: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t64[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t65: R<1> = R([t63[0]]);
				let t66 = t62 + cat_w(t65, Z1);
				x6 = lda_u8(t66, live);
				let t67 = R([vdupq_n_u32(6)]);
				let t68: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[0])]);
				let t69: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[0])]);
				let t70: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[0])]);
				let t71: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[0])]);
				let t72: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[0])]);
				let t73: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t72[0])]);
				let t74 = t73;
				't75: {
					let t76: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], Z))]);
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = i7d881ea48724f194(l, lid0, t76, t77, &mut (*x2));
						res = R([vbslq_u32(t76[0], t78[0], res[0])]);
						live = R([vbicq_u32(live[0], t76[0])]);
					}
					let t79: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(1)))]);
					if any(&t79) {
						let t80 = i7d881ea48724f194(l, lid0, t79, t16, &mut (*x2));
						res = R([vbslq_u32(t79[0], t80[0], res[0])]);
						live = R([vbicq_u32(live[0], t79[0])]);
					}
					let t81: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(2)))]);
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = i7d881ea48724f194(l, lid0, t81, t82, &mut (*x2));
						res = R([vbslq_u32(t81[0], t83[0], res[0])]);
						live = R([vbicq_u32(live[0], t81[0])]);
					}
					let t84: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(3)))]);
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = i7d881ea48724f194(l, lid0, t84, t85, &mut (*x2));
						res = R([vbslq_u32(t84[0], t86[0], res[0])]);
						live = R([vbicq_u32(live[0], t84[0])]);
					}
					let t87: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(4)))]);
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = i7d881ea48724f194(l, lid0, t87, t88, &mut (*x2));
						res = R([vbslq_u32(t87[0], t89[0], res[0])]);
						live = R([vbicq_u32(live[0], t87[0])]);
					}
					let t90: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(5)))]);
					if any(&t90) {
						let t91 = i5530767f3090da99(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = R([vbslq_u32(t90[0], t91[0], x7[0])]);
						let t92 = splat(4294967295u32);
						let t93: R<1> = R([vceqq_u32(x7[0], t92[0])]);
						let mut t94 = Z1;
						let t95: R<1> = R([vandq_u32(t90[0], t93[0])]);
						let t96: R<1> = R([vbicq_u32(t90[0], t93[0])]);
						{
							t94 = R([vbslq_u32(t95[0], t92[0], t94[0])]);
						}
						if any(&t96) {
							let t97 = i7d881ea48724f194(l, lid0, t96, x7, &mut (*x2));
							t94 = R([vbslq_u32(t96[0], t97[0], t94[0])]);
						}
						res = R([vbslq_u32(t90[0], t94[0], res[0])]);
						live = R([vbicq_u32(live[0], t90[0])]);
					}
					let t98: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(6)))]);
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
						let t100: R<1> = R([vsubq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t98[0], t100[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
						let t101 = i7d881ea48724f194(l, lid0, t98, t16, &mut (*x2));
						res = R([vbslq_u32(t98[0], t101[0], res[0])]);
						live = R([vbicq_u32(live[0], t98[0])]);
					}
				}
			}
		}
	}
	res
}

/// `probe_cmp_at`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44f5f6c5305c2a82(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = x0 + splat64(16u64);
	let t1 = idc55d78fa496ca83(l, lid0, live, x0, x1);
	res = ie07c40addd6f16d9(l, lid0, live, x0, t0, t1, x2);
	return res;
}

/// `rr_sym_text`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44f9aaa37e5201d4(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i8fda428490c5036f(l, lid0, live, &mut (*x0), x1);
	let t1 = (*x0)[2] + t0;
	res = lda_u32(t1, live);
	return res;
}

/// `src_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4506ff4cce5525ff(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 184);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 184);
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(t6);
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t12 = [0u32; 32];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[16 + j] = (t15 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 32], R<2>>(t12);
		} else {
			t7 = ida10d64194e4ab8c(l, lid0, t4, t6, x1, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t16 = ib60f1fc721e12e27(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 184);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t22, 184);
			let t24 = i35c2d45e0abb7129(l, lid0, t18, t21, t23, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t24[r], t17[r])));
		}
		if any(&t19) {
			let t25 = i034dcc8d62770ea2(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t25[r], t17[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `atoms_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i450a732a387dd703(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>) -> R<1> {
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
					let t37 = core::mem::transmute::<R<1>, [u32; 16]>(t34);
					let mut t38 = [0u32; 16];
					let mut t39 = t36;
					while t39 != 0 {
						let j = t39.trailing_zeros() as usize;
						t39 &= t39 - 1;
						let t40 = ic09a807fc5542f37(l, lid0, splat(u32::MAX), x0, t37[j], (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(56)));
						t38[j] = vgetq_lane_u32::<0>(t40[0]);
					}
					t35 = core::mem::transmute::<[u32; 16], R<1>>(t38);
				} else {
					t35 = i64b748e93d5fad5a(l, lid0, t31, x0, t34, x1b, x1i);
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

