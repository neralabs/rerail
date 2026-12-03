//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_lower`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0f3812175f95bb0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x15: bool = false;
	let mut x26: u32 = 0;
	let mut x33: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x48: u32 = 0;
	let mut x57: u32 = 0;
	let mut x68: u32 = 0;
	let mut x76: u32 = 0;
	let [mut x8, mut x11, mut x12, mut x13, mut x14, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x25, mut x27, mut x29, mut x30, mut x31, mut x32, mut x34, mut x35, mut x38, mut x43, mut x44, mut x45, mut x46, mut x47, mut x49, mut x51, mut x52, mut x53, mut x54, mut x55, mut x56, mut x58, mut x59, mut x60, mut x61, mut x62, mut x63, mut x65, mut x66, mut x67, mut x69, mut x71, mut x72, mut x73, mut x74, mut x75, mut x77, mut x79, mut x80, mut x81, mut x82] = [Z1; 52];
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x16, mut x17, mut x24, mut x28, mut x39, mut x40, mut x41, mut x42, mut x50, mut x64, mut x70, mut x78] = [Z2; 17];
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
		x8 = ie1cbd11c4817ebbd(l, lid0, live, x0, x1, x5, x6);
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
		x18 = if671c9f24eb0d27a(l, lid0, live, x0, x5, x6, 1i32 != 0, t25, t25);
		let mut t26 = live;
		loop {
			let t27: R<1> = R([vcneq_u32(x18[0], t1[0])]);
			t26 = R([vandq_u32(t26[0], t27[0])]);
			if !any(&t26) { break; }
			x16 = i7d19448374910ed6(l, lid0, t26, x0, x18);
			x17 = i4482cd6f36c0d1a2(l, lid0, t26, x0, x18);
			x15 = 0i32 != 0;
			let t28 = splat(a2);
			let t29 = splat(4u32);
			let t30 = i35c2d45e0abb7129(l, lid0, t26, t5, t28, x18, t29);
			let t31 = ne64(t30, x9);
			let t32: R<1> = R([vandq_u32(t26[0], t31[0])]);
			{
				let t33 = x14;
				x14 = R([vsubq_u32(x14[0], t32[0])]);
				let t34 = splat(x3);
				let t35: R<1> = R([vceqq_u32(x14[0], t34[0])]);
				let t36: R<1> = R([vandq_u32(vdupq_n_u32(if x3 > 0u32 { u32::MAX } else { 0 }), t35[0])]);
				let t37: R<1> = R([vandq_u32(t32[0], t36[0])]);
				{
					x11 = R([vbslq_u32(t37[0], x18[0], x11[0])]);
					x12 = R([vbslq_u32(t37[0], x13[0], x12[0])]);
				}
			}
			let t38 = x13;
			x13 = R([vsubq_u32(x13[0], t26[0])]);
			let t39: R<1> = R([vandq_u32(t26[0], live[0])]);
			x18 = if671c9f24eb0d27a(l, lid0, t39, x0, x5, x6, x15, x16, x17);
		}
		let t40: R<1> = R([vmvnq_u32(x8[0])]);
		let t41: R<1> = R([vaddq_u32(x14[0], t9[0])]);
		let t42 = splat(x3);
		let t43: R<1> = R([vceqq_u32(t42[0], t41[0])]);
		x19 = R([vandq_u32(t40[0], t43[0])]);
		let t44 = splat64(((-1i32) as i64) as u64);
		let t45 = splat64(((-1i32) as i64) as u64);
		x20 = i1b60c81a4e63b2f5(l, lid0, live, x0, x5, x6, t44, t45);
		let t46: R<1> = R([x5[0]]);
		let t47: R<1> = R([vaddq_u32(x4[0], t8[0])]);
		let t48 = words1(t47);
		stj_u32(live, t46, |j| (x1 as *mut u8).add(t48[j] as usize * 1));
		let t49: R<1> = R([x6[0]]);
		let t50 = splat(4u32);
		let t51: R<1> = R([vaddq_u32(x4[0], t50[0])]);
		let t52 = words1(t51);
		stj_u32(live, t49, |j| (x1 as *mut u8).add(t52[j] as usize * 1));
		let t53: R<1> = R([x7[0]]);
		let t54 = splat(8u32);
		let t55: R<1> = R([vaddq_u32(x4[0], t54[0])]);
		let t56 = words1(t55);
		stj_u32(live, t53, |j| (x1 as *mut u8).add(t56[j] as usize * 1));
		let t57 = i44c2e899c9c701ff(l, lid0, live, x0, x5);
		let t58 = splat(12u32);
		let t59: R<1> = R([vaddq_u32(x4[0], t58[0])]);
		let t60 = words1(t59);
		stj_u32(live, t57, |j| (x1 as *mut u8).add(t60[j] as usize * 1));
		let t61 = splat(16u32);
		let t62: R<1> = R([vaddq_u32(x4[0], t61[0])]);
		let t63 = words1(t62);
		stj_u32(live, x12, |j| (x1 as *mut u8).add(t63[j] as usize * 1));
		let mut t64 = Z1;
		let t65: R<1> = R([vandq_u32(live[0], x8[0])]);
		let t66: R<1> = R([vbicq_u32(live[0], x8[0])]);
		{
			t64 = R([vbslq_u32(t65[0], t8[0], t64[0])]);
		}
		{
			let mut t67 = Z1;
			let t68: R<1> = R([vandq_u32(t66[0], x19[0])]);
			let t69: R<1> = R([vbicq_u32(t66[0], x19[0])]);
			{
				t67 = R([vbslq_u32(t68[0], t10[0], t67[0])]);
			}
			{
				t67 = R([vbslq_u32(t69[0], t9[0], t67[0])]);
			}
			t64 = R([vbslq_u32(t66[0], t67[0], t64[0])]);
		}
		let t70 = splat(20u32);
		let t71: R<1> = R([vaddq_u32(x4[0], t70[0])]);
		let t72 = words1(t71);
		stj_u32(live, t64, |j| (x1 as *mut u8).add(t72[j] as usize * 1));
		let mut t73 = Z1;
		let t74: R<1> = R([vandq_u32(live[0], x19[0])]);
		let t75: R<1> = R([vbicq_u32(live[0], x19[0])]);
		{
			t73 = R([vbslq_u32(t74[0], t9[0], t73[0])]);
		}
		{
			t73 = R([vbslq_u32(t75[0], t8[0], t73[0])]);
		}
		let t76: R<1> = R([vaddq_u32(x13[0], t73[0])]);
		let t77 = splat(24u32);
		let t78: R<1> = R([vaddq_u32(x4[0], t77[0])]);
		let t79 = words1(t78);
		stj_u32(live, t76, |j| (x1 as *mut u8).add(t79[j] as usize * 1));
		let t80 = splat(28u32);
		let t81: R<1> = R([vaddq_u32(x4[0], t80[0])]);
		let t82 = words1(t81);
		stj_u32(live, t8, |j| (x1 as *mut u8).add(t82[j] as usize * 1));
		let t83 = splat(32u32);
		let t84: R<1> = R([vaddq_u32(x4[0], t83[0])]);
		let t85 = words1(t84);
		stj_u32(live, x20, |j| (x1 as *mut u8).add(t85[j] as usize * 1));
		let t86 = splat(36u32);
		let t87: R<1> = R([vaddq_u32(x4[0], t86[0])]);
		let t88 = words1(t87);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t88[j] as usize * 1));
		let t89 = splat(40u32);
		let t90: R<1> = R([vaddq_u32(x4[0], t89[0])]);
		let t91 = splat(x3);
		let t92 = words1(t90);
		stj_u32(live, t91, |j| (x1 as *mut u8).add(t92[j] as usize * 1));
		let t93 = splat(44u32);
		let t94: R<1> = R([vaddq_u32(x4[0], t93[0])]);
		let t95 = words1(t94);
		stj_u32(live, t8, |j| (x1 as *mut u8).add(t95[j] as usize * 1));
		x21 = t58;
		x22 = t8;
		x23 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x24 = splat64(0u64);
		let t96: R<1> = R([vandq_u32(live[0], x19[0])]);
		if any(&t96) {
			let t97: R<1> = R([vmulq_u32(t50[0], x21[0])]);
			let t98: R<1> = R([vaddq_u32(x4[0], t97[0])]);
			let t99 = splat(7u32);
			let t100 = words1(t98);
			stj_u32(t96, t99, |j| (x1 as *mut u8).add(t100[j] as usize * 1));
			let t101: R<1> = R([x7[0]]);
			let t102: R<1> = R([vaddq_u32(x21[0], t9[0])]);
			let t103: R<1> = R([vmulq_u32(t50[0], t102[0])]);
			let t104: R<1> = R([vaddq_u32(x4[0], t103[0])]);
			let t105 = words1(t104);
			stj_u32(t96, t101, |j| (x1 as *mut u8).add(t105[j] as usize * 1));
			let t106: R<1> = R([vaddq_u32(x21[0], t10[0])]);
			let t107: R<1> = R([vmulq_u32(t50[0], t106[0])]);
			let t108: R<1> = R([vaddq_u32(x4[0], t107[0])]);
			let t109 = words1(t108);
			stj_u32(t96, x20, |j| (x1 as *mut u8).add(t109[j] as usize * 1));
			let t110 = splat(3u32);
			let t111: R<1> = R([vaddq_u32(x21[0], t110[0])]);
			let t112: R<1> = R([vmulq_u32(t50[0], t111[0])]);
			let t113: R<1> = R([vaddq_u32(x4[0], t112[0])]);
			let t114 = splat(511u32);
			let t115 = words1(t113);
			stj_u32(t96, t114, |j| (x1 as *mut u8).add(t115[j] as usize * 1));
			let t116: R<1> = R([vaddq_u32(x21[0], t50[0])]);
			let t117: R<1> = R([vmulq_u32(t50[0], t116[0])]);
			let t118: R<1> = R([vaddq_u32(x4[0], t117[0])]);
			let t119 = words1(t118);
			stj_u32(t96, t1, |j| (x1 as *mut u8).add(t119[j] as usize * 1));
			let t120 = splat(5u32);
			let t121: R<1> = R([vaddq_u32(x21[0], t120[0])]);
			let t122: R<1> = R([vmulq_u32(t50[0], t121[0])]);
			let t123: R<1> = R([vaddq_u32(x4[0], t122[0])]);
			let t124 = words1(t123);
			stj_u32(t96, t1, |j| (x1 as *mut u8).add(t124[j] as usize * 1));
			let t125 = splat(6u32);
			let t126: R<1> = R([vaddq_u32(x21[0], t125[0])]);
			let t127: R<1> = R([vmulq_u32(t50[0], t126[0])]);
			let t128: R<1> = R([vaddq_u32(x4[0], t127[0])]);
			let t129 = words1(t128);
			stj_u32(t96, t8, |j| (x1 as *mut u8).add(t129[j] as usize * 1));
			x25 = t8;
			x26 = 0u32;
			let mut t130 = t96;
			loop {
				let t131 = splat(x26);
				let t132: R<1> = R([vcltq_u32(t131[0], x20[0])]);
				t130 = R([vandq_u32(t130[0], t132[0])]);
				if !any(&t130) { break; }
				let t133 = splat64(((-1i32) as i64) as u64);
				let t134 = splat64(((-1i32) as i64) as u64);
				let t135 = splat(x26);
				x27 = i3a5066547be8fd43(l, lid0, t130, x0, x5, x6, t133, t134, t135);
				let t136: R<1> = R([vceqq_u32(x27[0], t1[0])]);
				let t137: R<1> = R([vandq_u32(t130[0], t136[0])]);
				{
					res = R([vbslq_u32(t137[0], t54[0], res[0])]);
					live = R([vbicq_u32(live[0], t137[0])]);
				}
				let t138: R<1> = R([vandq_u32(t130[0], live[0])]);
				if any(&t138) {
					let t139 = cat_w(lo(x27), Z1);
					x29 = i4bcf12b7be54f12c(l, lid0, t138, x0, x5, t139, &mut x28);
					x30 = t8;
					let t140: R<1> = R([vaddq_u32(x21[0], t54[0])]);
					let t141 = splat(4u32.wrapping_mul(x26));
					x31 = R([vaddq_u32(t140[0], t141[0])]);
					let t142: R<1> = R([vmulq_u32(t50[0], x31[0])]);
					let t143: R<1> = R([vaddq_u32(x4[0], t142[0])]);
					let t144 = words1(t143);
					stj_u32(t138, t8, |j| (x1 as *mut u8).add(t144[j] as usize * 1));
					let t145: R<1> = R([vceqq_u32(x29[0], t9[0])]);
					let t146: R<1> = R([vandq_u32(t138[0], t145[0])]);
					if any(&t146) {
						let t147: R<1>;
						let t148 = bits(&t146);
						if t148.count_ones() <= 2 {
							let t149 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
							let t150 = core::mem::transmute::<R<1>, [u32; 16]>(x31);
							let t151 = core::mem::transmute::<R<2>, [u32; 32]>(x28);
							let mut t152 = [0u32; 16];
							let mut t153 = t148;
							while t153 != 0 {
								let j = t153.trailing_zeros() as usize;
								t153 &= t153 - 1;
								let t154 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t149[j], t150[j], ((t151[16 + j] as u64) << 32 | t151[j] as u64) as i64);
								t152[j] = t154;
							}
							t147 = core::mem::transmute::<[u32; 16], R<1>>(t152);
						} else {
							t147 = ib4ba6d4e10d9f135(l, lid0, t146, x1, x4, x31, x28);
						}
						x32 = t147;
						let t155: R<1> = R([vcneq_u32(x32[0], t1[0])]);
						let t156: R<1> = R([vandq_u32(t146[0], t155[0])]);
						if any(&t156) {
							x29 = R([vbslq_u32(t156[0], t110[0], x29[0])]);
							let t157: R<1> = R([vaddq_u32(x32[0], t9[0])]);
							let t158: R<1> = R([vmulq_u32(t50[0], t157[0])]);
							let t159: R<1> = R([vaddq_u32(x4[0], t158[0])]);
							let t160 = ix_on(t156, t159);
							let t161 = ld_u32(x1 as *const u8, t160, 1);
							x30 = R([vbslq_u32(t156[0], t161[0], x30[0])]);
						}
						let t162: R<1> = R([vbicq_u32(t146[0], t155[0])]);
						{
							let t163: R<1>;
							let t164 = bits(&t162);
							if t164.count_ones() <= 2 {
								let mut t165 = [0u32; 16];
								let mut t166 = t164;
								while t166 != 0 {
									let j = t166.trailing_zeros() as usize;
									t166 &= t166 - 1;
									let t167 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 0u32, 254u32, x26);
									t165[j] = t167;
								}
								t163 = core::mem::transmute::<[u32; 16], R<1>>(t165);
							} else {
								let t168 = ia74b283322bfa4b0(l, lid0, t162, 0u32, 254u32, x26);
								t163 = splat(t168);
							}
							x30 = R([vbslq_u32(t162[0], t163[0], x30[0])]);
						}
					}
					let t169: R<1> = R([vbicq_u32(t138[0], t145[0])]);
					if any(&t169) {
						let t170: R<1> = R([vceqq_u32(x29[0], t125[0])]);
						let t171: R<1> = R([vandq_u32(t169[0], t170[0])]);
						{
							res = R([vbslq_u32(t171[0], t125[0], res[0])]);
							live = R([vbicq_u32(live[0], t171[0])]);
						}
						let t172: R<1> = R([vbicq_u32(t169[0], t170[0])]);
						if any(&t172) {
							let t173: R<1> = R([vceqq_u32(x29[0], t8[0])]);
							let t174: R<1> = R([vandq_u32(t172[0], t173[0])]);
							{
								res = R([vbslq_u32(t174[0], t54[0], res[0])]);
								live = R([vbicq_u32(live[0], t174[0])]);
							}
						}
					}
					let t175: R<1> = R([vandq_u32(t138[0], live[0])]);
					if any(&t175) {
						let t176: R<1> = R([vceqq_u32(x29[0], t50[0])]);
						let t177: R<1> = R([vceqq_u32(x29[0], t120[0])]);
						let t178: R<1> = R([vorrq_u32(t176[0], t177[0])]);
						let t179: R<1> = R([vandq_u32(t175[0], t178[0])]);
						{
							let t180 = splat(1u32.wrapping_shl(x26 as u32));
							let t181: R<1> = R([vorrq_u32(x25[0], t180[0])]);
							x25 = R([vbslq_u32(t179[0], t181[0], x25[0])]);
						}
						let t182: R<1> = R([vmulq_u32(t50[0], x31[0])]);
						let t183: R<1> = R([vaddq_u32(x4[0], t182[0])]);
						let t184 = words1(t183);
						stj_u32(t175, x29, |j| (x1 as *mut u8).add(t184[j] as usize * 1));
						let t185: R<1> = R([vaddq_u32(x31[0], t9[0])]);
						let t186: R<1> = R([vmulq_u32(t50[0], t185[0])]);
						let t187: R<1> = R([vaddq_u32(x4[0], t186[0])]);
						let t188 = words1(t187);
						stj_u32(t175, x30, |j| (x1 as *mut u8).add(t188[j] as usize * 1));
						let t189: R<1> = R([x28[0]]);
						let t190: R<1> = R([vaddq_u32(x31[0], t10[0])]);
						let t191: R<1> = R([vmulq_u32(t50[0], t190[0])]);
						let t192: R<1> = R([vaddq_u32(x4[0], t191[0])]);
						let t193 = words1(t192);
						stj_u32(t175, t189, |j| (x1 as *mut u8).add(t193[j] as usize * 1));
						let t194 = shr64(x28, 32u64 as u32);
						let t195: R<1> = R([t194[0]]);
						let t196: R<1> = R([vaddq_u32(x31[0], t110[0])]);
						let t197: R<1> = R([vmulq_u32(t50[0], t196[0])]);
						let t198: R<1> = R([vaddq_u32(x4[0], t197[0])]);
						let t199 = words1(t198);
						stj_u32(t175, t195, |j| (x1 as *mut u8).add(t199[j] as usize * 1));
					}
				}
				let t200: R<1> = R([vandq_u32(t130[0], live[0])]);
				let t201 = x26;
				x26 = x26.wrapping_add(1u32);
				t130 = R([vandq_u32(t130[0], live[0])]);
			}
			let t202: R<1> = R([vandq_u32(t96[0], live[0])]);
			if any(&t202) {
				let t203: R<1> = R([vaddq_u32(x21[0], t99[0])]);
				let t204: R<1> = R([vmulq_u32(t50[0], t203[0])]);
				let t205: R<1> = R([vaddq_u32(x4[0], t204[0])]);
				let t206 = words1(t205);
				stj_u32(t202, x25, |j| (x1 as *mut u8).add(t206[j] as usize * 1));
				let t207: R<1> = R([vmulq_u32(t50[0], x20[0])]);
				let t208: R<1> = R([vaddq_u32(t54[0], t207[0])]);
				let t209: R<1> = R([vaddq_u32(x21[0], t208[0])]);
				x21 = R([vbslq_u32(t202[0], t209[0], x21[0])]);
				x22 = R([vbslq_u32(t202[0], t9[0], x22[0])]);
				let t210 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x23 = R([vbslq_u32(t202[0], t210[0], x23[0])]);
			}
		}
		if any(&live) {
			x33 = 0u32;
			let mut t211 = live;
			loop {
				let t212 = splat(x33);
				let t213: R<1> = R([vcltq_u32(t212[0], x13[0])]);
				t211 = R([vandq_u32(t211[0], t213[0])]);
				if !any(&t211) { break; }
				x34 = t1;
				let t214: R<1> = R([vcneq_u32(x11[0], t1[0])]);
				let t215: R<1> = R([vandq_u32(vdupq_n_u32(if x33 == 0u32 { u32::MAX } else { 0 }), t214[0])]);
				let t216: R<1> = R([vandq_u32(t211[0], t215[0])]);
				{
					x34 = R([vbslq_u32(t216[0], x12[0], x34[0])]);
				}
				let t217: R<1> = R([vbicq_u32(t211[0], t215[0])]);
				if any(&t217) {
					let t218: R<1> = R([vcneq_u32(x11[0], t1[0])]);
					let t219: R<1> = R([vorrq_u32(vdupq_n_u32(if x33 > 0u32 { u32::MAX } else { 0 }), t218[0])]);
					x35 = R([vorrq_u32(t219[0], x19[0])]);
					x36 = 0u32;
					let mut t220 = t217;
					loop {
						let t221 = splat(x36);
						let t222: R<1> = R([vcltq_u32(t221[0], x13[0])]);
						let t223: R<1> = R([vceqq_u32(x34[0], t1[0])]);
						let t224: R<1> = R([vandq_u32(t222[0], t223[0])]);
						let t225: R<1> = R([vandq_u32(t224[0], x35[0])]);
						t220 = R([vandq_u32(t220[0], t225[0])]);
						if !any(&t220) { break; }
						let t226 = shr64(x24, (x36 as u64) as u32);
						let t227: R<1> = R([vandq_u32(t226[0], t9[0])]);
						let t228 = eq64(cat_w(t227, Z1), splat64(0u64));
						let t229: R<1> = R([vandq_u32(t220[0], t228[0])]);
						let mut t230: R<1> = t228;
						if any(&t229) {
							let t231 = splat(x36);
							let t232 = icebaea3d734a5085(l, lid0, t229, x0, x5, x6, t231);
							let t233 = i00ead6be79cdf15f(l, lid0, t229, x0, x1, x4, x21, x5, x6, t232, x8, x19, x7);
							t230 = R([vbslq_u32(t229[0], t233[0], t230[0])]);
						}
						let t234: R<1> = R([vandq_u32(t220[0], t230[0])]);
						{
							let t235 = splat(x36);
							x34 = R([vbslq_u32(t234[0], t235[0], x34[0])]);
						}
						let t236: R<1> = R([vandq_u32(t220[0], live[0])]);
						let t237 = x36;
						x36 = x36.wrapping_add(1u32);
					}
					x37 = 0u32;
					let mut t238 = t217;
					loop {
						let t239 = bits(&t238);
						if t239.count_ones() <= 2 {
							let mut t240 = t239;
							while t240 != 0 {
								let j = t240.trailing_zeros() as usize;
								t240 &= t240 - 1;
								let t241 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
								let mut x13_j: u32 = t241[j];
								let t242 = core::mem::transmute::<R<2>, [u32; 32]>(x24);
								let mut x24_j: u64 = (t242[16 + j] as u64) << 32 | t242[j] as u64;
								let t243 = core::mem::transmute::<R<1>, [u32; 16]>(x34);
								let mut x34_j: u32 = t243[j];
								let mut x37_j: u32 = x37;
								loop {
									let mut t244: bool = x37_j < x13_j;
									if t244 {
										t244 = x34_j == 4294967295u32;
									}
									if !t244 { break; }
									if (((((x24_j).wrapping_shr((((x37_j) as u64)) as u32)) & (1u64))) == (0u64)) {
										x34_j = x37_j;
									}
									let t245 = x37_j;
									x37_j = x37_j.wrapping_add(1u32);
								}
								let mut t246 = words1(x34);
								t246[j] = x34_j as u32;
								x34 = regs1(t246);
							}
							break;
						}
						let t247 = splat(x37);
						let t248: R<1> = R([vcltq_u32(t247[0], x13[0])]);
						let t249: R<1> = R([vceqq_u32(x34[0], t1[0])]);
						let t250: R<1> = R([vandq_u32(t248[0], t249[0])]);
						t238 = R([vandq_u32(t238[0], t250[0])]);
						if !any(&t238) { break; }
						let t251 = shr64(x24, (x37 as u64) as u32);
						let t252: R<1> = R([vandq_u32(t251[0], t9[0])]);
						let t253 = eq64(cat_w(t252, Z1), splat64(0u64));
						let t254: R<1> = R([vandq_u32(t238[0], t253[0])]);
						{
							let t255 = splat(x37);
							x34 = R([vbslq_u32(t254[0], t255[0], x34[0])]);
						}
						let t256: R<1> = R([vandq_u32(t238[0], live[0])]);
						let t257 = x37;
						x37 = x37.wrapping_add(1u32);
					}
				}
				let t258: R<1> = R([x34[0]]);
				let t259 = shlv64(splat64(1u64), t258);
				x24 = x24 | t259;
				x38 = icebaea3d734a5085(l, lid0, t211, x0, x5, x6, x34);
				x39 = i7d19448374910ed6(l, lid0, t211, x0, x38);
				x40 = i4482cd6f36c0d1a2(l, lid0, t211, x0, x38);
				let t260 = splat(a2);
				x41 = i35c2d45e0abb7129(l, lid0, t211, t5, t260, x38, t50);
				let t261 = splat(5u32);
				x42 = i35c2d45e0abb7129(l, lid0, t211, t5, t260, x38, t261);
				x43 = i1b60c81a4e63b2f5(l, lid0, t211, x0, x5, x6, x39, x40);
				let t262: R<1> = R([vcneq_u32(x11[0], t1[0])]);
				x44 = R([vandq_u32(vdupq_n_u32(if x33 == 0u32 { u32::MAX } else { 0 }), t262[0])]);
				let t263: R<1> = R([vceqq_u32(x11[0], t1[0])]);
				let t264 = eq64(x41, x9);
				let t265: R<1> = R([vorrq_u32(t263[0], t264[0])]);
				let mut t266 = Z1;
				let t267: R<1> = R([vandq_u32(t211[0], t265[0])]);
				let t268: R<1> = R([vbicq_u32(t211[0], t265[0])]);
				{
					t266 = R([vbslq_u32(t267[0], t8[0], t266[0])]);
				}
				{
					let mut t269 = Z1;
					let t270: R<1> = R([vandq_u32(t268[0], x44[0])]);
					let t271: R<1> = R([vbicq_u32(t268[0], x44[0])]);
					{
						t269 = R([vbslq_u32(t270[0], t10[0], t269[0])]);
					}
					{
						let t272: R<1> = R([vcltq_u32(x34[0], x12[0])]);
						let mut t273 = Z1;
						let t274: R<1> = R([vandq_u32(t271[0], t272[0])]);
						let t275: R<1> = R([vbicq_u32(t271[0], t272[0])]);
						{
							t273 = R([vbslq_u32(t274[0], t50[0], t273[0])]);
						}
						{
							let t276 = splat(3u32);
							t273 = R([vbslq_u32(t275[0], t276[0], t273[0])]);
						}
						t269 = R([vbslq_u32(t271[0], t273[0], t269[0])]);
					}
					t266 = R([vbslq_u32(t268[0], t269[0], t266[0])]);
				}
				x45 = t266;
				x46 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x47 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x48 = 0u32;
				let mut t277 = t211;
				loop {
					let t278 = splat(x48);
					let t279: R<1> = R([vcltq_u32(t278[0], x43[0])]);
					t277 = R([vandq_u32(t277[0], t279[0])]);
					if !any(&t277) { break; }
					let t280 = splat(x48);
					x49 = i3a5066547be8fd43(l, lid0, t277, x0, x5, x6, x39, x40, t280);
					let t281: R<1> = R([vceqq_u32(x49[0], t1[0])]);
					let t282: R<1> = R([vandq_u32(t277[0], t281[0])]);
					{
						res = R([vbslq_u32(t282[0], t54[0], res[0])]);
						live = R([vbicq_u32(live[0], t282[0])]);
					}
					let t283: R<1> = R([vandq_u32(t277[0], live[0])]);
					if any(&t283) {
						let t284 = cat_w(lo(x49), Z1);
						x51 = i4bcf12b7be54f12c(l, lid0, t283, x0, x5, t284, &mut x50);
						let t285: R<1> = R([vceqq_u32(x51[0], t8[0])]);
						let t286: R<1> = R([vandq_u32(t283[0], t285[0])]);
						{
							res = R([vbslq_u32(t286[0], t54[0], res[0])]);
							live = R([vbicq_u32(live[0], t286[0])]);
						}
						let t287: R<1> = R([vandq_u32(t283[0], live[0])]);
						if any(&t287) {
							let t288: R<1> = R([vceqq_u32(x51[0], t9[0])]);
							let t289: R<1> = R([vandq_u32(t287[0], t288[0])]);
							let mut t290: R<1> = t288;
							if any(&t289) {
								let t291: R<1>;
								let t292 = bits(&t289);
								if t292.count_ones() <= 2 {
									let t293 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t294 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
									let t295 = core::mem::transmute::<R<2>, [u32; 32]>(x50);
									let mut t296 = [0u32; 16];
									let mut t297 = t292;
									while t297 != 0 {
										let j = t297.trailing_zeros() as usize;
										t297 &= t297 - 1;
										let t298 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t293[j], t294[j], ((t295[16 + j] as u64) << 32 | t295[j] as u64) as i64);
										t296[j] = t298;
									}
									t291 = core::mem::transmute::<[u32; 16], R<1>>(t296);
								} else {
									t291 = ib4ba6d4e10d9f135(l, lid0, t289, x1, x4, x21, x50);
								}
								let t299: R<1> = R([vceqq_u32(t291[0], t1[0])]);
								t290 = R([vbslq_u32(t289[0], t299[0], t290[0])]);
							}
							let t300: R<1> = R([vandq_u32(t287[0], t290[0])]);
							{
								let t301 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x46 = R([vbslq_u32(t300[0], t301[0], x46[0])]);
							}
							let t302 = splat(6u32);
							let t303: R<1> = R([vceqq_u32(x51[0], t302[0])]);
							let t304: R<1> = R([vandq_u32(t287[0], t303[0])]);
							{
								let t305 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x47 = R([vbslq_u32(t304[0], t305[0], x47[0])]);
							}
						}
					}
					let t306: R<1> = R([vandq_u32(t277[0], live[0])]);
					let t307 = x48;
					x48 = x48.wrapping_add(1u32);
					t277 = R([vandq_u32(t277[0], live[0])]);
				}
				let t308: R<1> = R([vandq_u32(t211[0], live[0])]);
				if any(&t308) {
					let t309 = eq64(x41, x9);
					let mut t310 = Z1;
					let t311: R<1> = R([vandq_u32(t308[0], t309[0])]);
					let t312: R<1> = R([vbicq_u32(t308[0], t309[0])]);
					{
						t310 = R([vbslq_u32(t311[0], t1[0], t310[0])]);
					}
					if any(&t312) {
						let t313: R<1>;
						let t314 = bits(&t312);
						if t314.count_ones() <= 2 {
							let t315 = core::mem::transmute::<R<2>, [u32; 32]>(x42);
							let t316 = core::mem::transmute::<R<1>, [u32; 16]>(x43);
							let mut t317 = [0u32; 16];
							let mut t318 = t314;
							while t318 != 0 {
								let j = t318.trailing_zeros() as usize;
								t318 &= t318 - 1;
								let t319 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t315[16 + j] as u64) << 32 | t315[j] as u64) as i64, t316[j]);
								t317[j] = t319;
							}
							t313 = core::mem::transmute::<[u32; 16], R<1>>(t317);
						} else {
							t313 = i7804de745f772c98(l, lid0, t312, x1, x42, x43);
						}
						t310 = R([vbslq_u32(t312[0], t313[0], t310[0])]);
					}
					x52 = t310;
					x55 = t8;
					let t320 = eq64(x41, x9);
					let t321: R<1> = R([vandq_u32(t308[0], t320[0])]);
					if any(&t321) {
						x56 = t1;
						x57 = 0u32;
						let mut t322 = t321;
						loop {
							let t323: R<1> = R([vceqq_u32(x56[0], t1[0])]);
							let t324: R<1> = R([vandq_u32(vdupq_n_u32(if x57 < 6u32 { u32::MAX } else { 0 }), t323[0])]);
							t322 = R([vandq_u32(t322[0], t324[0])]);
							if !any(&t322) { break; }
							let t325: R<2>;
							let t326 = bits(&t322);
							if t326.count_ones() <= 2 {
								let mut t327 = [0u32; 32];
								let mut t328 = t326;
								while t328 != 0 {
									let j = t328.trailing_zeros() as usize;
									t328 &= t328 - 1;
									let t329 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x57));
									let t330: u64 = t329 as u64;
									t327[j] = t330 as u32;
									t327[16 + j] = (t330 >> 32) as u32;
								}
								t325 = core::mem::transmute::<[u32; 32], R<2>>(t327);
							} else {
								let t331 = i33c18fc931fb820f(l, lid0, t322, x1, 7u32.wrapping_add(x57));
								t325 = splat64(t331 as u64);
							}
							let t332 = ne64(t325, splat64(0i64 as u64));
							let t333: R<1> = R([vandq_u32(t322[0], t332[0])]);
							let mut t334: R<1> = t332;
							if any(&t333) {
								let t335: R<2>;
								let t336 = bits(&t333);
								if t336.count_ones() <= 2 {
									let mut t337 = [0u32; 32];
									let mut t338 = t336;
									while t338 != 0 {
										let j = t338.trailing_zeros() as usize;
										t338 &= t338 - 1;
										let t339 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x57));
										let t340: u64 = t339 as u64;
										t337[j] = t340 as u32;
										t337[16 + j] = (t340 >> 32) as u32;
									}
									t335 = core::mem::transmute::<[u32; 32], R<2>>(t337);
								} else {
									let t341 = i33c18fc931fb820f(l, lid0, t333, x1, 7u32.wrapping_add(x57));
									t335 = splat64(t341 as u64);
								}
								let t342 = eq64(t335, x42);
								t334 = R([vbslq_u32(t333[0], t342[0], t334[0])]);
							}
							let t343: R<1> = R([vandq_u32(t322[0], t334[0])]);
							{
								let t344 = splat(x57);
								x56 = R([vbslq_u32(t343[0], t344[0], x56[0])]);
							}
							let t345: R<1> = R([vandq_u32(t322[0], live[0])]);
							let t346 = x57;
							x57 = x57.wrapping_add(1u32);
						}
						let t347: R<1> = R([vceqq_u32(x56[0], t1[0])]);
						let t348: R<1> = R([vandq_u32(t321[0], t347[0])]);
						{
							let t349 = splat(7u32);
							res = R([vbslq_u32(t348[0], t349[0], res[0])]);
							live = R([vbicq_u32(live[0], t348[0])]);
						}
						let t350: R<1> = R([vandq_u32(t321[0], live[0])]);
						if any(&t350) {
							let t351: R<1> = R([vorrq_u32(x46[0], x47[0])]);
							let t352: R<1> = R([vandq_u32(t350[0], t351[0])]);
							{
								res = R([vbslq_u32(t352[0], t261[0], res[0])]);
								live = R([vbicq_u32(live[0], t352[0])]);
							}
							let t353: R<1> = R([vandq_u32(t350[0], live[0])]);
							if any(&t353) {
								x53 = R([vbslq_u32(t353[0], t261[0], x53[0])]);
								x54 = R([vbslq_u32(t353[0], x56[0], x54[0])]);
							}
						}
					}
					let t354: R<1> = R([vbicq_u32(t308[0], t320[0])]);
					if any(&t354) {
						let t355 = eq64(x41, x10);
						let t356: R<1> = R([vandq_u32(t354[0], t355[0])]);
						if any(&t356) {
							let t357: R<1> = R([vmvnq_u32(x44[0])]);
							let t358: R<1> = R([vandq_u32(t357[0], x46[0])]);
							let t359: R<1> = R([vandq_u32(t356[0], t358[0])]);
							{
								res = R([vbslq_u32(t359[0], t50[0], res[0])]);
								live = R([vbicq_u32(live[0], t359[0])]);
							}
							let t360: R<1> = R([vandq_u32(t356[0], live[0])]);
							if any(&t360) {
								let mut t361 = Z1;
								let t362: R<1> = R([vandq_u32(t360[0], x44[0])]);
								let t363: R<1> = R([vbicq_u32(t360[0], x44[0])]);
								{
									t361 = R([vbslq_u32(t362[0], t9[0], t361[0])]);
								}
								{
									t361 = R([vbslq_u32(t363[0], t50[0], t361[0])]);
								}
								x53 = R([vbslq_u32(t360[0], t361[0], x53[0])]);
								let t364: R<1> = R([vceqq_u32(x52[0], t1[0])]);
								let mut t365 = Z1;
								let t366: R<1> = R([vandq_u32(t360[0], t364[0])]);
								let t367: R<1> = R([vbicq_u32(t360[0], t364[0])]);
								{
									let t368 = splat(255u32);
									t365 = R([vbslq_u32(t366[0], t368[0], t365[0])]);
								}
								{
									t365 = R([vbslq_u32(t367[0], x52[0], t365[0])]);
								}
								x54 = R([vbslq_u32(t360[0], t365[0], x54[0])]);
								x55 = R([vbslq_u32(t360[0], t9[0], x55[0])]);
							}
						}
						let t369: R<1> = R([vbicq_u32(t354[0], t355[0])]);
						if any(&t369) {
							let t370: R<1> = R([vmvnq_u32(x8[0])]);
							let t371: R<1> = R([vandq_u32(x47[0], t370[0])]);
							let t372: R<1> = R([vmvnq_u32(x19[0])]);
							let t373: R<1> = R([vandq_u32(t371[0], t372[0])]);
							let t374: R<1> = R([vorrq_u32(x46[0], t373[0])]);
							let t375: R<1> = R([vbicq_u32(t369[0], t374[0])]);
							let mut t376: R<1> = t374;
							if any(&t375) {
								let t377: R<1> = R([vmvnq_u32(x8[0])]);
								let t378: R<1> = R([vandq_u32(t375[0], t377[0])]);
								let mut t379: R<1> = t377;
								if any(&t378) {
									let t380 = eq64(x42, x7);
									let t381: R<1> = R([vbicq_u32(t378[0], t380[0])]);
									let mut t382: R<1> = t380;
									if any(&t381) {
										let t383 = ia1123f684fd932c7(l, lid0, t381, x0, x42);
										t382 = R([vbslq_u32(t381[0], t383[0], t382[0])]);
									}
									t379 = R([vbslq_u32(t378[0], t382[0], t379[0])]);
								}
								t376 = R([vbslq_u32(t375[0], t379[0], t376[0])]);
							}
							x58 = t376;
							let t384: R<1> = R([vandq_u32(x58[0], x23[0])]);
							let t385: R<1> = R([vorrq_u32(x44[0], t384[0])]);
							let mut t386 = Z1;
							let t387: R<1> = R([vandq_u32(t369[0], t385[0])]);
							let t388: R<1> = R([vbicq_u32(t369[0], t385[0])]);
							{
								t386 = R([vbslq_u32(t387[0], t9[0], t386[0])]);
							}
							{
								let mut t389 = Z1;
								let t390: R<1> = R([vandq_u32(t388[0], x58[0])]);
								let t391: R<1> = R([vbicq_u32(t388[0], x58[0])]);
								{
									t389 = R([vbslq_u32(t390[0], t10[0], t389[0])]);
								}
								{
									let t392 = splat(3u32);
									t389 = R([vbslq_u32(t391[0], t392[0], t389[0])]);
								}
								t386 = R([vbslq_u32(t388[0], t389[0], t386[0])]);
							}
							x53 = R([vbslq_u32(t369[0], t386[0], x53[0])]);
							let t393: R<1> = R([vceqq_u32(x52[0], t1[0])]);
							let mut t394 = Z1;
							let t395: R<1> = R([vandq_u32(t369[0], t393[0])]);
							let t396: R<1> = R([vbicq_u32(t369[0], t393[0])]);
							{
								let t397 = splat(255u32);
								t394 = R([vbslq_u32(t395[0], t397[0], t394[0])]);
							}
							{
								t394 = R([vbslq_u32(t396[0], x52[0], t394[0])]);
							}
							x54 = R([vbslq_u32(t369[0], t394[0], x54[0])]);
						}
					}
					let t398: R<1> = R([vandq_u32(t308[0], live[0])]);
					if any(&t398) {
						x59 = t1;
						x60 = splat(255u32);
						let t399: R<1> = R([vceqq_u32(x53[0], t9[0])]);
						let t400: R<1> = R([vceqq_u32(x53[0], t10[0])]);
						let t401: R<1> = R([vorrq_u32(t399[0], t400[0])]);
						let t402: R<1> = R([vandq_u32(t398[0], t401[0])]);
						if any(&t402) {
							let t403: R<1> = R([vceqq_u32(x52[0], t1[0])]);
							let mut t404 = Z1;
							let t405: R<1> = R([vandq_u32(t402[0], t403[0])]);
							let t406: R<1> = R([vbicq_u32(t402[0], t403[0])]);
							{
								t404 = R([vbslq_u32(t405[0], t1[0], t404[0])]);
							}
							if any(&t406) {
								let t407: R<1>;
								let t408 = bits(&t406);
								if t408.count_ones() <= 2 {
									let t409 = core::mem::transmute::<R<1>, [u32; 16]>(x52);
									let mut t410 = [0u32; 16];
									let mut t411 = t408;
									while t411 != 0 {
										let j = t411.trailing_zeros() as usize;
										t411 &= t411 - 1;
										let t412 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t409[j]);
										t410[j] = t412;
									}
									t407 = core::mem::transmute::<[u32; 16], R<1>>(t410);
								} else {
									t407 = i353605ab1b6da8e1(l, lid0, t406, x52);
								}
								t404 = R([vbslq_u32(t406[0], t407[0], t404[0])]);
							}
							x61 = t404;
							x62 = t1;
							let t413: R<1> = R([vcneq_u32(x61[0], t1[0])]);
							let t414: R<1> = R([vandq_u32(t402[0], t413[0])]);
							if any(&t414) {
								x63 = i3a5066547be8fd43(l, lid0, t414, x0, x5, x6, x39, x40, x61);
								let t415: R<1> = R([vcneq_u32(x63[0], t1[0])]);
								let t416: R<1> = R([vandq_u32(t414[0], t415[0])]);
								let mut t417: R<1> = t415;
								if any(&t416) {
									let t418 = cat_w(lo(x63), Z1);
									let t419 = i4bcf12b7be54f12c(l, lid0, t416, x0, x5, t418, &mut x64);
									let t420: R<1> = R([vceqq_u32(t419[0], t9[0])]);
									t417 = R([vbslq_u32(t416[0], t420[0], t417[0])]);
								}
								let t421: R<1> = R([vandq_u32(t414[0], t417[0])]);
								if any(&t421) {
									let t422: R<1>;
									let t423 = bits(&t421);
									if t423.count_ones() <= 2 {
										let t424 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t425 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
										let t426 = core::mem::transmute::<R<2>, [u32; 32]>(x64);
										let mut t427 = [0u32; 16];
										let mut t428 = t423;
										while t428 != 0 {
											let j = t428.trailing_zeros() as usize;
											t428 &= t428 - 1;
											let t429 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t424[j], t425[j], ((t426[16 + j] as u64) << 32 | t426[j] as u64) as i64);
											t427[j] = t429;
										}
										t422 = core::mem::transmute::<[u32; 16], R<1>>(t427);
									} else {
										t422 = ib4ba6d4e10d9f135(l, lid0, t421, x1, x4, x21, x64);
									}
									x65 = t422;
									let t430: R<1> = R([vcneq_u32(x65[0], t1[0])]);
									let t431: R<1> = R([vandq_u32(t421[0], t430[0])]);
									if any(&t431) {
										let t432: R<1> = R([vaddq_u32(x65[0], t9[0])]);
										let t433: R<1> = R([vmulq_u32(t50[0], t432[0])]);
										let t434: R<1> = R([vaddq_u32(x4[0], t433[0])]);
										let t435 = ix_on(t431, t434);
										x66 = ld_u32(x1 as *const u8, t435, 1);
										let t436: R<1>;
										let t437 = bits(&t431);
										if t437.count_ones() <= 2 {
											let t438 = core::mem::transmute::<R<1>, [u32; 16]>(x66);
											let mut t439 = [0u32; 16];
											let mut t440 = t437;
											while t440 != 0 {
												let j = t440.trailing_zeros() as usize;
												t440 &= t440 - 1;
												let t441 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t438[j]);
												t439[j] = t441;
											}
											t436 = core::mem::transmute::<[u32; 16], R<1>>(t439);
										} else {
											t436 = i417e6678c131dda1(l, lid0, t431, x66);
										}
										let t442 = splat(6u32);
										let t443: R<1> = R([vcltq_u32(t436[0], t442[0])]);
										let t444: R<1> = R([vandq_u32(t431[0], t443[0])]);
										let mut t445: R<1> = t443;
										if any(&t444) {
											let t446: R<1>;
											let t447 = bits(&t444);
											if t447.count_ones() <= 2 {
												let t448 = core::mem::transmute::<R<1>, [u32; 16]>(x66);
												let mut t449 = [0u32; 16];
												let mut t450 = t447;
												while t450 != 0 {
													let j = t450.trailing_zeros() as usize;
													t450 &= t450 - 1;
													let t451 = iacc2235152d60125(l, lid0, splat(u32::MAX), t448[j]);
													t449[j] = t451;
												}
												t446 = core::mem::transmute::<[u32; 16], R<1>>(t449);
											} else {
												t446 = i8befe95a94bef25a(l, lid0, t444, x66);
											}
											let t452: R<1>;
											let t453 = bits(&t444);
											if t453.count_ones() <= 2 {
												let t454 = core::mem::transmute::<R<1>, [u32; 16]>(x66);
												let mut t455 = [0u32; 16];
												let mut t456 = t453;
												while t456 != 0 {
													let j = t456.trailing_zeros() as usize;
													t456 &= t456 - 1;
													let t457 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t454[j]);
													t455[j] = t457;
												}
												t452 = core::mem::transmute::<[u32; 16], R<1>>(t455);
											} else {
												t452 = i417e6678c131dda1(l, lid0, t444, x66);
											}
											let t458: R<1>;
											let t459 = bits(&t444);
											if t459.count_ones() <= 2 {
												let t460 = core::mem::transmute::<R<1>, [u32; 16]>(t452);
												let mut t461 = [0u32; 16];
												let mut t462 = t459;
												while t462 != 0 {
													let j = t462.trailing_zeros() as usize;
													t462 &= t462 - 1;
													let t463 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t460[j]);
													t461[j] = t463;
												}
												t458 = core::mem::transmute::<[u32; 16], R<1>>(t461);
											} else {
												t458 = i353605ab1b6da8e1(l, lid0, t444, t452);
											}
											let t464: R<1> = R([vceqq_u32(t446[0], t458[0])]);
											t445 = R([vbslq_u32(t444[0], t464[0], t445[0])]);
										}
										let t465: R<1> = R([vandq_u32(t431[0], t445[0])]);
										{
											x62 = R([vbslq_u32(t465[0], x66[0], x62[0])]);
										}
									}
								}
							}
							let t466: R<1> = R([vcneq_u32(x62[0], t1[0])]);
							let t467: R<1> = R([vandq_u32(t402[0], t466[0])]);
							{
								let t468: R<1>;
								let t469 = bits(&t467);
								if t469.count_ones() <= 2 {
									let t470 = core::mem::transmute::<R<1>, [u32; 16]>(x62);
									let mut t471 = [0u32; 16];
									let mut t472 = t469;
									while t472 != 0 {
										let j = t472.trailing_zeros() as usize;
										t472 &= t472 - 1;
										let t473 = i7e6f951f51af87ab(l, lid0, splat(u32::MAX), t470[j]);
										t471[j] = t473;
									}
									t468 = core::mem::transmute::<[u32; 16], R<1>>(t471);
								} else {
									t468 = iede3aa064b7dd162(l, lid0, t467, x62);
								}
								x60 = R([vbslq_u32(t467[0], t468[0], x60[0])]);
							}
							let t474: R<1> = R([vbicq_u32(t402[0], t466[0])]);
							{
								let t475 = splat(6u32);
								let t476: R<1> = R([vceqq_u32(x52[0], t475[0])]);
								let t477: R<1> = R([vandq_u32(x8[0], t476[0])]);
								let t478: R<1> = R([vmvnq_u32(t477[0])]);
								let t479: R<1> = R([vorrq_u32(t478[0], x44[0])]);
								let t480: R<1> = R([vandq_u32(t474[0], t479[0])]);
								{
									x59 = R([vbslq_u32(t480[0], x22[0], x59[0])]);
									x60 = R([vbslq_u32(t480[0], x22[0], x60[0])]);
									let t481 = x22;
									x22 = R([vsubq_u32(x22[0], t480[0])]);
								}
							}
						}
						let t482: R<1> = R([vmulq_u32(t50[0], x21[0])]);
						let t483: R<1> = R([vaddq_u32(x4[0], t482[0])]);
						let t484 = words1(t483);
						stj_u32(t398, x53, |j| (x1 as *mut u8).add(t484[j] as usize * 1));
						let t485: R<1> = R([x42[0]]);
						let t486: R<1> = R([vaddq_u32(x21[0], t9[0])]);
						let t487: R<1> = R([vmulq_u32(t50[0], t486[0])]);
						let t488: R<1> = R([vaddq_u32(x4[0], t487[0])]);
						let t489 = words1(t488);
						stj_u32(t398, t485, |j| (x1 as *mut u8).add(t489[j] as usize * 1));
						let t490: R<1> = R([vaddq_u32(x21[0], t10[0])]);
						let t491: R<1> = R([vmulq_u32(t50[0], t490[0])]);
						let t492: R<1> = R([vaddq_u32(x4[0], t491[0])]);
						let t493 = words1(t492);
						stj_u32(t398, x43, |j| (x1 as *mut u8).add(t493[j] as usize * 1));
						let t494: R<1> = R([vshlq_u32(x45[0], vdupq_n_s32((8u32 & 31) as i32))]);
						let t495: R<1> = R([vorrq_u32(x54[0], t494[0])]);
						let t496: R<1> = R([vshlq_u32(x55[0], vdupq_n_s32((16u32 & 31) as i32))]);
						let t497: R<1> = R([vorrq_u32(t495[0], t496[0])]);
						let t498 = splat(3u32);
						let t499: R<1> = R([vaddq_u32(x21[0], t498[0])]);
						let t500: R<1> = R([vmulq_u32(t50[0], t499[0])]);
						let t501: R<1> = R([vaddq_u32(x4[0], t500[0])]);
						let t502 = words1(t501);
						stj_u32(t398, t497, |j| (x1 as *mut u8).add(t502[j] as usize * 1));
						let t503: R<1> = R([x39[0]]);
						let t504: R<1> = R([vaddq_u32(x21[0], t50[0])]);
						let t505: R<1> = R([vmulq_u32(t50[0], t504[0])]);
						let t506: R<1> = R([vaddq_u32(x4[0], t505[0])]);
						let t507 = words1(t506);
						stj_u32(t398, t503, |j| (x1 as *mut u8).add(t507[j] as usize * 1));
						let t508: R<1> = R([x40[0]]);
						let t509: R<1> = R([vaddq_u32(x21[0], t261[0])]);
						let t510: R<1> = R([vmulq_u32(t50[0], t509[0])]);
						let t511: R<1> = R([vaddq_u32(x4[0], t510[0])]);
						let t512 = words1(t511);
						stj_u32(t398, t508, |j| (x1 as *mut u8).add(t512[j] as usize * 1));
						let t513 = splat(6u32);
						let t514: R<1> = R([vaddq_u32(x21[0], t513[0])]);
						let t515: R<1> = R([vmulq_u32(t50[0], t514[0])]);
						let t516: R<1> = R([vaddq_u32(x4[0], t515[0])]);
						let t517 = words1(t516);
						stj_u32(t398, x59, |j| (x1 as *mut u8).add(t517[j] as usize * 1));
						x67 = t8;
						x68 = 0u32;
						let mut t518 = t398;
						loop {
							let t519 = splat(x68);
							let t520: R<1> = R([vcltq_u32(t519[0], x43[0])]);
							t518 = R([vandq_u32(t518[0], t520[0])]);
							if !any(&t518) { break; }
							let t521 = splat(x68);
							x69 = i3a5066547be8fd43(l, lid0, t518, x0, x5, x6, x39, x40, t521);
							let t522 = cat_w(lo(x69), Z1);
							x71 = i4bcf12b7be54f12c(l, lid0, t518, x0, x5, t522, &mut x70);
							x72 = t8;
							let t523: R<1> = R([vaddq_u32(x21[0], t54[0])]);
							let t524 = splat(4u32.wrapping_mul(x68));
							x73 = R([vaddq_u32(t523[0], t524[0])]);
							let t525: R<1> = R([vmulq_u32(t50[0], x73[0])]);
							let t526: R<1> = R([vaddq_u32(x4[0], t525[0])]);
							let t527 = words1(t526);
							stj_u32(t518, t8, |j| (x1 as *mut u8).add(t527[j] as usize * 1));
							let t528: R<1> = R([vceqq_u32(x71[0], t9[0])]);
							let t529: R<1> = R([vandq_u32(t518[0], t528[0])]);
							if any(&t529) {
								let t530: R<1>;
								let t531 = bits(&t529);
								if t531.count_ones() <= 2 {
									let t532 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t533 = core::mem::transmute::<R<1>, [u32; 16]>(x73);
									let t534 = core::mem::transmute::<R<2>, [u32; 32]>(x70);
									let mut t535 = [0u32; 16];
									let mut t536 = t531;
									while t536 != 0 {
										let j = t536.trailing_zeros() as usize;
										t536 &= t536 - 1;
										let t537 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t532[j], t533[j], ((t534[16 + j] as u64) << 32 | t534[j] as u64) as i64);
										t535[j] = t537;
									}
									t530 = core::mem::transmute::<[u32; 16], R<1>>(t535);
								} else {
									t530 = ib4ba6d4e10d9f135(l, lid0, t529, x1, x4, x73, x70);
								}
								x74 = t530;
								let t538: R<1> = R([vcneq_u32(x74[0], t1[0])]);
								let t539: R<1> = R([vcgeq_u32(x74[0], x21[0])]);
								let t540: R<1> = R([vandq_u32(t538[0], t539[0])]);
								let t541: R<1> = R([vandq_u32(t529[0], t540[0])]);
								if any(&t541) {
									x71 = R([vbslq_u32(t541[0], t498[0], x71[0])]);
									let t542: R<1> = R([vaddq_u32(x74[0], t9[0])]);
									let t543: R<1> = R([vmulq_u32(t50[0], t542[0])]);
									let t544: R<1> = R([vaddq_u32(x4[0], t543[0])]);
									let t545 = ix_on(t541, t544);
									let t546 = ld_u32(x1 as *const u8, t545, 1);
									x72 = R([vbslq_u32(t541[0], t546[0], x72[0])]);
								}
								let t547: R<1> = R([vbicq_u32(t529[0], t540[0])]);
								if any(&t547) {
									let t548: R<1> = R([vcneq_u32(x74[0], t1[0])]);
									let t549: R<1> = R([vandq_u32(t547[0], t548[0])]);
									if any(&t549) {
										x71 = R([vbslq_u32(t549[0], t10[0], x71[0])]);
										let t550: R<1> = R([vaddq_u32(x74[0], t9[0])]);
										let t551: R<1> = R([vmulq_u32(t50[0], t550[0])]);
										let t552: R<1> = R([vaddq_u32(x4[0], t551[0])]);
										let t553 = ix_on(t549, t552);
										let t554 = ld_u32(x1 as *const u8, t553, 1);
										x72 = R([vbslq_u32(t549[0], t554[0], x72[0])]);
									}
									let t555: R<1> = R([vbicq_u32(t547[0], t548[0])]);
									{
										let t556: R<1> = R([vcneq_u32(x52[0], t1[0])]);
										let t557: R<1> = R([vandq_u32(x8[0], t556[0])]);
										let t558 = splat(if x68 == 0u32 { u32::MAX } else { 0 });
										let t559: R<1> = R([vandq_u32(t557[0], t558[0])]);
										let t560: R<1> = R([vandq_u32(t555[0], t559[0])]);
										{
											let t561: R<1>;
											let t562 = bits(&t560);
											if t562.count_ones() <= 2 {
												let mut t563 = [0u32; 16];
												let mut t564 = t562;
												while t564 != 0 {
													let j = t564.trailing_zeros() as usize;
													t564 &= t564 - 1;
													let t565 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
													t563[j] = t565;
												}
												t561 = core::mem::transmute::<[u32; 16], R<1>>(t563);
											} else {
												let t566 = ia74b283322bfa4b0(l, lid0, t560, 255u32, 255u32, 0u32);
												t561 = splat(t566);
											}
											x72 = R([vbslq_u32(t560[0], t561[0], x72[0])]);
										}
										let t567: R<1> = R([vbicq_u32(t555[0], t559[0])]);
										{
											let t568: R<1> = R([vceqq_u32(x52[0], t1[0])]);
											let mut t569 = Z1;
											let t570: R<1> = R([vandq_u32(t567[0], t568[0])]);
											let t571: R<1> = R([vbicq_u32(t567[0], t568[0])]);
											{
												let t572 = splat(254u32);
												t569 = R([vbslq_u32(t570[0], t572[0], t569[0])]);
											}
											{
												t569 = R([vbslq_u32(t571[0], x52[0], t569[0])]);
											}
											let t573: R<1>;
											let t574 = bits(&t567);
											if t574.count_ones() <= 2 {
												let t575 = core::mem::transmute::<R<1>, [u32; 16]>(x60);
												let t576 = core::mem::transmute::<R<1>, [u32; 16]>(t569);
												let mut t577 = [0u32; 16];
												let mut t578 = t574;
												while t578 != 0 {
													let j = t578.trailing_zeros() as usize;
													t578 &= t578 - 1;
													let t579 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), t575[j], t576[j], x68);
													t577[j] = t579;
												}
												t573 = core::mem::transmute::<[u32; 16], R<1>>(t577);
											} else {
												t573 = i0ccbb6aa19eaf48c(l, lid0, t567, x60, t569, x68);
											}
											x72 = R([vbslq_u32(t567[0], t573[0], x72[0])]);
										}
									}
								}
							}
							let t580: R<1> = R([vceqq_u32(x71[0], t10[0])]);
							let t581: R<1> = R([vceqq_u32(x71[0], t50[0])]);
							let t582: R<1> = R([vorrq_u32(t580[0], t581[0])]);
							let t583: R<1> = R([vceqq_u32(x71[0], t261[0])]);
							let t584: R<1> = R([vorrq_u32(t582[0], t583[0])]);
							let t585: R<1> = R([vandq_u32(t518[0], t584[0])]);
							{
								let t586 = splat(1u32.wrapping_shl(x68 as u32));
								let t587: R<1> = R([vorrq_u32(x67[0], t586[0])]);
								x67 = R([vbslq_u32(t585[0], t587[0], x67[0])]);
							}
							let t588: R<1> = R([vmulq_u32(t50[0], x73[0])]);
							let t589: R<1> = R([vaddq_u32(x4[0], t588[0])]);
							let t590 = words1(t589);
							stj_u32(t518, x71, |j| (x1 as *mut u8).add(t590[j] as usize * 1));
							let t591: R<1> = R([vaddq_u32(x73[0], t9[0])]);
							let t592: R<1> = R([vmulq_u32(t50[0], t591[0])]);
							let t593: R<1> = R([vaddq_u32(x4[0], t592[0])]);
							let t594 = words1(t593);
							stj_u32(t518, x72, |j| (x1 as *mut u8).add(t594[j] as usize * 1));
							let t595: R<1> = R([x70[0]]);
							let t596: R<1> = R([vaddq_u32(x73[0], t10[0])]);
							let t597: R<1> = R([vmulq_u32(t50[0], t596[0])]);
							let t598: R<1> = R([vaddq_u32(x4[0], t597[0])]);
							let t599 = words1(t598);
							stj_u32(t518, t595, |j| (x1 as *mut u8).add(t599[j] as usize * 1));
							let t600 = shr64(x70, 32u64 as u32);
							let t601: R<1> = R([t600[0]]);
							let t602: R<1> = R([vaddq_u32(x73[0], t498[0])]);
							let t603: R<1> = R([vmulq_u32(t50[0], t602[0])]);
							let t604: R<1> = R([vaddq_u32(x4[0], t603[0])]);
							let t605 = words1(t604);
							stj_u32(t518, t601, |j| (x1 as *mut u8).add(t605[j] as usize * 1));
							let t606: R<1> = R([vandq_u32(t518[0], live[0])]);
							let t607 = x68;
							x68 = x68.wrapping_add(1u32);
						}
						let t608 = splat(7u32);
						let t609: R<1> = R([vaddq_u32(x21[0], t608[0])]);
						let t610: R<1> = R([vmulq_u32(t50[0], t609[0])]);
						let t611: R<1> = R([vaddq_u32(x4[0], t610[0])]);
						let t612 = words1(t611);
						stj_u32(t398, x67, |j| (x1 as *mut u8).add(t612[j] as usize * 1));
						let t613: R<1> = R([vmulq_u32(t50[0], x43[0])]);
						let t614: R<1> = R([vaddq_u32(t54[0], t613[0])]);
						let t615: R<1> = R([vaddq_u32(x21[0], t614[0])]);
						x21 = R([vbslq_u32(t398[0], t615[0], x21[0])]);
						let t616 = ne64(x41, x9);
						let t617: R<1> = R([vandq_u32(t398[0], t616[0])]);
						{
							let t618 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							x23 = R([vbslq_u32(t617[0], t618[0], x23[0])]);
						}
					}
				}
				let t619: R<1> = R([vandq_u32(t211[0], live[0])]);
				let t620 = x33;
				x33 = x33.wrapping_add(1u32);
				t211 = R([vandq_u32(t211[0], live[0])]);
			}
			if any(&live) {
				let t621: R<1> = R([vandq_u32(live[0], x19[0])]);
				if any(&t621) {
					let t622: R<1> = R([vmulq_u32(t50[0], x21[0])]);
					let t623: R<1> = R([vaddq_u32(x4[0], t622[0])]);
					let t624 = words1(t623);
					stj_u32(t621, t54, |j| (x1 as *mut u8).add(t624[j] as usize * 1));
					let t625: R<1> = R([x7[0]]);
					let t626: R<1> = R([vaddq_u32(x21[0], t9[0])]);
					let t627: R<1> = R([vmulq_u32(t50[0], t626[0])]);
					let t628: R<1> = R([vaddq_u32(x4[0], t627[0])]);
					let t629 = words1(t628);
					stj_u32(t621, t625, |j| (x1 as *mut u8).add(t629[j] as usize * 1));
					let t630: R<1> = R([vaddq_u32(x21[0], t10[0])]);
					let t631: R<1> = R([vmulq_u32(t50[0], t630[0])]);
					let t632: R<1> = R([vaddq_u32(x4[0], t631[0])]);
					let t633 = words1(t632);
					stj_u32(t621, t8, |j| (x1 as *mut u8).add(t633[j] as usize * 1));
					let t634 = splat(3u32);
					let t635: R<1> = R([vaddq_u32(x21[0], t634[0])]);
					let t636: R<1> = R([vmulq_u32(t50[0], t635[0])]);
					let t637: R<1> = R([vaddq_u32(x4[0], t636[0])]);
					let t638 = splat(255u32);
					let t639 = words1(t637);
					stj_u32(t621, t638, |j| (x1 as *mut u8).add(t639[j] as usize * 1));
					let t640: R<1> = R([vaddq_u32(x21[0], t50[0])]);
					let t641: R<1> = R([vmulq_u32(t50[0], t640[0])]);
					let t642: R<1> = R([vaddq_u32(x4[0], t641[0])]);
					let t643 = words1(t642);
					stj_u32(t621, t1, |j| (x1 as *mut u8).add(t643[j] as usize * 1));
					let t644 = splat(5u32);
					let t645: R<1> = R([vaddq_u32(x21[0], t644[0])]);
					let t646: R<1> = R([vmulq_u32(t50[0], t645[0])]);
					let t647: R<1> = R([vaddq_u32(x4[0], t646[0])]);
					let t648 = words1(t647);
					stj_u32(t621, t1, |j| (x1 as *mut u8).add(t648[j] as usize * 1));
					let t649 = splat(6u32);
					let t650: R<1> = R([vaddq_u32(x21[0], t649[0])]);
					let t651: R<1> = R([vmulq_u32(t50[0], t650[0])]);
					let t652: R<1> = R([vaddq_u32(x4[0], t651[0])]);
					let t653 = words1(t652);
					stj_u32(t621, t1, |j| (x1 as *mut u8).add(t653[j] as usize * 1));
					let t654 = splat(7u32);
					let t655: R<1> = R([vaddq_u32(x21[0], t654[0])]);
					let t656: R<1> = R([vmulq_u32(t50[0], t655[0])]);
					let t657: R<1> = R([vaddq_u32(x4[0], t656[0])]);
					let t658 = words1(t657);
					stj_u32(t621, t8, |j| (x1 as *mut u8).add(t658[j] as usize * 1));
					let t659: R<1> = R([vaddq_u32(x4[0], t80[0])]);
					let t660 = words1(t659);
					stj_u32(t621, x22, |j| (x1 as *mut u8).add(t660[j] as usize * 1));
					res = R([vbslq_u32(t621[0], t8[0], res[0])]);
					live = R([vbicq_u32(live[0], t621[0])]);
				}
				if any(&live) {
					let t661: R<1> = R([vmulq_u32(t50[0], x21[0])]);
					let t662: R<1> = R([vaddq_u32(x4[0], t661[0])]);
					let t663 = splat(6u32);
					let t664 = words1(t662);
					stj_u32(live, t663, |j| (x1 as *mut u8).add(t664[j] as usize * 1));
					let t665: R<1> = R([x7[0]]);
					let t666: R<1> = R([vaddq_u32(x21[0], t9[0])]);
					let t667: R<1> = R([vmulq_u32(t50[0], t666[0])]);
					let t668: R<1> = R([vaddq_u32(x4[0], t667[0])]);
					let t669 = words1(t668);
					stj_u32(live, t665, |j| (x1 as *mut u8).add(t669[j] as usize * 1));
					let t670: R<1> = R([vaddq_u32(x21[0], t10[0])]);
					let t671: R<1> = R([vmulq_u32(t50[0], t670[0])]);
					let t672: R<1> = R([vaddq_u32(x4[0], t671[0])]);
					let t673 = words1(t672);
					stj_u32(live, x20, |j| (x1 as *mut u8).add(t673[j] as usize * 1));
					let t674 = splat(3u32);
					let t675: R<1> = R([vaddq_u32(x21[0], t674[0])]);
					let t676: R<1> = R([vmulq_u32(t50[0], t675[0])]);
					let t677: R<1> = R([vaddq_u32(x4[0], t676[0])]);
					let t678 = splat(255u32);
					let t679 = words1(t677);
					stj_u32(live, t678, |j| (x1 as *mut u8).add(t679[j] as usize * 1));
					let t680: R<1> = R([vaddq_u32(x21[0], t50[0])]);
					let t681: R<1> = R([vmulq_u32(t50[0], t680[0])]);
					let t682: R<1> = R([vaddq_u32(x4[0], t681[0])]);
					let t683 = words1(t682);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t683[j] as usize * 1));
					let t684 = splat(5u32);
					let t685: R<1> = R([vaddq_u32(x21[0], t684[0])]);
					let t686: R<1> = R([vmulq_u32(t50[0], t685[0])]);
					let t687: R<1> = R([vaddq_u32(x4[0], t686[0])]);
					let t688 = words1(t687);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t688[j] as usize * 1));
					let t689: R<1> = R([vaddq_u32(x21[0], t663[0])]);
					let t690: R<1> = R([vmulq_u32(t50[0], t689[0])]);
					let t691: R<1> = R([vaddq_u32(x4[0], t690[0])]);
					let t692 = words1(t691);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t692[j] as usize * 1));
					x75 = t8;
					x76 = 0u32;
					let mut t693 = live;
					loop {
						let t694 = splat(x76);
						let t695: R<1> = R([vcltq_u32(t694[0], x20[0])]);
						t693 = R([vandq_u32(t693[0], t695[0])]);
						if !any(&t693) { break; }
						let t696 = splat64(((-1i32) as i64) as u64);
						let t697 = splat64(((-1i32) as i64) as u64);
						let t698 = splat(x76);
						x77 = i3a5066547be8fd43(l, lid0, t693, x0, x5, x6, t696, t697, t698);
						let t699: R<1> = R([vceqq_u32(x77[0], t1[0])]);
						let t700: R<1> = R([vandq_u32(t693[0], t699[0])]);
						{
							res = R([vbslq_u32(t700[0], t54[0], res[0])]);
							live = R([vbicq_u32(live[0], t700[0])]);
						}
						let t701: R<1> = R([vandq_u32(t693[0], live[0])]);
						if any(&t701) {
							let t702 = cat_w(lo(x77), Z1);
							x79 = i4bcf12b7be54f12c(l, lid0, t701, x0, x5, t702, &mut x78);
							x80 = t8;
							let t703: R<1> = R([vaddq_u32(x21[0], t54[0])]);
							let t704 = splat(4u32.wrapping_mul(x76));
							x81 = R([vaddq_u32(t703[0], t704[0])]);
							let t705: R<1> = R([vceqq_u32(x79[0], t9[0])]);
							let t706: R<1> = R([vandq_u32(t701[0], t705[0])]);
							if any(&t706) {
								let t707: R<1>;
								let t708 = bits(&t706);
								if t708.count_ones() <= 2 {
									let t709 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t710 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
									let t711 = core::mem::transmute::<R<2>, [u32; 32]>(x78);
									let mut t712 = [0u32; 16];
									let mut t713 = t708;
									while t713 != 0 {
										let j = t713.trailing_zeros() as usize;
										t713 &= t713 - 1;
										let t714 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t709[j], t710[j], ((t711[16 + j] as u64) << 32 | t711[j] as u64) as i64);
										t712[j] = t714;
									}
									t707 = core::mem::transmute::<[u32; 16], R<1>>(t712);
								} else {
									t707 = ib4ba6d4e10d9f135(l, lid0, t706, x1, x4, x21, x78);
								}
								x82 = t707;
								let t715: R<1> = R([vceqq_u32(x82[0], t1[0])]);
								let t716: R<1> = R([vandq_u32(t706[0], t715[0])]);
								{
									res = R([vbslq_u32(t716[0], t663[0], res[0])]);
									live = R([vbicq_u32(live[0], t716[0])]);
								}
								let t717: R<1> = R([vandq_u32(t706[0], live[0])]);
								if any(&t717) {
									x79 = R([vbslq_u32(t717[0], t10[0], x79[0])]);
									let t718: R<1> = R([vaddq_u32(x82[0], t9[0])]);
									let t719: R<1> = R([vmulq_u32(t50[0], t718[0])]);
									let t720: R<1> = R([vaddq_u32(x4[0], t719[0])]);
									let t721 = ix_on(t717, t720);
									let t722 = ld_u32(x1 as *const u8, t721, 1);
									x80 = R([vbslq_u32(t717[0], t722[0], x80[0])]);
								}
							}
							let t723: R<1> = R([vbicq_u32(t701[0], t705[0])]);
							if any(&t723) {
								let t724: R<1> = R([vceqq_u32(x79[0], t663[0])]);
								let t725: R<1> = R([vandq_u32(t723[0], t724[0])]);
								{
									res = R([vbslq_u32(t725[0], t663[0], res[0])]);
									live = R([vbicq_u32(live[0], t725[0])]);
								}
								let t726: R<1> = R([vbicq_u32(t723[0], t724[0])]);
								if any(&t726) {
									let t727: R<1> = R([vceqq_u32(x79[0], t8[0])]);
									let t728: R<1> = R([vandq_u32(t726[0], t727[0])]);
									{
										res = R([vbslq_u32(t728[0], t54[0], res[0])]);
										live = R([vbicq_u32(live[0], t728[0])]);
									}
								}
							}
							let t729: R<1> = R([vandq_u32(t701[0], live[0])]);
							if any(&t729) {
								let t730 = splat(1u32.wrapping_shl(x76 as u32));
								let t731: R<1> = R([vorrq_u32(x75[0], t730[0])]);
								x75 = R([vbslq_u32(t729[0], t731[0], x75[0])]);
								let t732: R<1> = R([vmulq_u32(t50[0], x81[0])]);
								let t733: R<1> = R([vaddq_u32(x4[0], t732[0])]);
								let t734 = words1(t733);
								stj_u32(t729, x79, |j| (x1 as *mut u8).add(t734[j] as usize * 1));
								let t735: R<1> = R([vaddq_u32(x81[0], t9[0])]);
								let t736: R<1> = R([vmulq_u32(t50[0], t735[0])]);
								let t737: R<1> = R([vaddq_u32(x4[0], t736[0])]);
								let t738 = words1(t737);
								stj_u32(t729, x80, |j| (x1 as *mut u8).add(t738[j] as usize * 1));
								let t739: R<1> = R([x78[0]]);
								let t740: R<1> = R([vaddq_u32(x81[0], t10[0])]);
								let t741: R<1> = R([vmulq_u32(t50[0], t740[0])]);
								let t742: R<1> = R([vaddq_u32(x4[0], t741[0])]);
								let t743 = words1(t742);
								stj_u32(t729, t739, |j| (x1 as *mut u8).add(t743[j] as usize * 1));
								let t744 = shr64(x78, 32u64 as u32);
								let t745: R<1> = R([t744[0]]);
								let t746: R<1> = R([vaddq_u32(x81[0], t674[0])]);
								let t747: R<1> = R([vmulq_u32(t50[0], t746[0])]);
								let t748: R<1> = R([vaddq_u32(x4[0], t747[0])]);
								let t749 = words1(t748);
								stj_u32(t729, t745, |j| (x1 as *mut u8).add(t749[j] as usize * 1));
							}
						}
						let t750: R<1> = R([vandq_u32(t693[0], live[0])]);
						let t751 = x76;
						x76 = x76.wrapping_add(1u32);
						t693 = R([vandq_u32(t693[0], live[0])]);
					}
					if any(&live) {
						let t752 = splat(7u32);
						let t753: R<1> = R([vaddq_u32(x21[0], t752[0])]);
						let t754: R<1> = R([vmulq_u32(t50[0], t753[0])]);
						let t755: R<1> = R([vaddq_u32(x4[0], t754[0])]);
						let t756 = words1(t755);
						stj_u32(live, x75, |j| (x1 as *mut u8).add(t756[j] as usize * 1));
						let t757: R<1> = R([vaddq_u32(x4[0], t80[0])]);
						let t758 = words1(t757);
						stj_u32(live, x22, |j| (x1 as *mut u8).add(t758[j] as usize * 1));
						res = R([vbslq_u32(live[0], t8[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `wv_xbound`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic10eac9796819e43(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut x10: u32 = 0;
	let mut x18: u32 = 0;
	let mut x21: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x19, mut x20] = [Z1; 17];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 88);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 88);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x1);
	x2 = id498eff907f92423(l, lid0, live, t2, t5);
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t6, 88);
	x3 = i4e7f85ed6c92bde8(l, lid0, live, t7, x1);
	let t8 = splat(4294967295u32);
	let t9: R<1> = R([vceqq_u32(x2[0], t8[0])]);
	let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
	{
		let t11 = Z1;
		res = R([vbslq_u32(t10[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], t10[0])]);
	}
	if any(&live) {
		let t12 = splat(2u32);
		let t13: R<1> = R([vceqq_u32(x3[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		if any(&t14) {
			let t15 = ix_on(t14, t0);
			let t16 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t15, 88);
			let t17: R<1>;
			let t18 = bits(&t14);
			if t18.count_ones() <= 2 {
				let t19 = core::mem::transmute::<R<2>, [u32; 32]>(t16);
				let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t21 = [0u32; 16];
				let mut t22 = t18;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t24 = icdb8a3469405e6fc(l, lid0, splat(u32::MAX), ((t19[16 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t23, t20[j]);
					t21[j] = t24;
				}
				t17 = core::mem::transmute::<[u32; 16], R<1>>(t21);
			} else {
				t17 = ie2eafda16d6e3230(l, lid0, t14, t16, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x4 = t17;
			let t25: R<1> = R([vcneq_u32(x4[0], t8[0])]);
			let t26: R<1> = R([vandq_u32(t14[0], t25[0])]);
			if any(&t26) {
				let t27: R<1>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t30 = [0u32; 16];
					let mut t31 = t28;
					while t31 != 0 {
						let j = t31.trailing_zeros() as usize;
						t31 &= t31 - 1;
						let t32: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t33 = i652e6620f433241a(l, lid0, splat(u32::MAX), t32, t29[j]);
						t30[j] = t33;
					}
					t27 = core::mem::transmute::<[u32; 16], R<1>>(t30);
				} else {
					t27 = i9f7bdbe58f46332b(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
				}
				x5 = t27;
				let t34: R<1>;
				let t35 = bits(&t26);
				if t35.count_ones() <= 2 {
					let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
					let mut t37 = [0u32; 16];
					let mut t38 = t35;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t40 = if8f43676eb316925(l, lid0, splat(u32::MAX), t39, t36[j]);
						t37[j] = t40;
					}
					t34 = core::mem::transmute::<[u32; 16], R<1>>(t37);
				} else {
					t34 = i0c267048319444d5(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
				}
				x6 = t34;
				let t41: R<1> = R([vcltq_u32(x5[0], x6[0])]);
				let mut t42 = Z1;
				let t43: R<1> = R([vandq_u32(t26[0], t41[0])]);
				let t44: R<1> = R([vbicq_u32(t26[0], t41[0])]);
				{
					let t45: R<1> = R([vsubq_u32(x6[0], x5[0])]);
					t42 = R([vbslq_u32(t43[0], t45[0], t42[0])]);
				}
				{
					let t46 = Z1;
					t42 = R([vbslq_u32(t44[0], t46[0], t42[0])]);
				}
				res = R([vbslq_u32(t26[0], t42[0], res[0])]);
				live = R([vbicq_u32(live[0], t26[0])]);
			}
			let t47: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t47) {
				let t48: R<1>;
				let t49 = bits(&t47);
				if t49.count_ones() <= 2 {
					let mut t50 = [0u32; 16];
					let mut t51 = t49;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t53 = ic95fc8ed205069ce(l, lid0, splat(u32::MAX), t52);
						t50[j] = if t53 { u32::MAX } else { 0 };
					}
					t48 = core::mem::transmute::<[u32; 16], R<1>>(t50);
				} else {
					t48 = i8e38b58981893d2e(l, lid0, t47, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t54: R<1> = R([vmvnq_u32(t48[0])]);
				let t55: R<1> = R([vandq_u32(t47[0], t54[0])]);
				{
					let t56 = Z1;
					res = R([vbslq_u32(t55[0], t56[0], res[0])]);
					live = R([vbicq_u32(live[0], t55[0])]);
				}
			}
		}
		let t57: R<1> = R([vbicq_u32(live[0], t13[0])]);
		if any(&t57) {
			let t58 = ix_on(t57, t0);
			let t59 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t58, 88);
			let t60 = ix_on(t57, t0);
			let t61 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t60, 88);
			let t62 = ix_on(t57, t0);
			let t63 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t62, 88);
			let t64: R<1>;
			let t65 = bits(&t57);
			if t65.count_ones() <= 2 {
				let t66 = core::mem::transmute::<R<2>, [u32; 32]>(t61);
				let t67 = core::mem::transmute::<R<1>, [u32; 16]>(t63);
				let mut t68 = [0u32; 16];
				let mut t69 = t65;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t66[16 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, t67[j], 2u32);
					t68[j] = t70;
				}
				t64 = core::mem::transmute::<[u32; 16], R<1>>(t68);
			} else {
				t64 = i5eb6b67aede8ef98(l, lid0, t57, t61, t63, t12);
			}
			let t71: R<1> = R([t64[0]]);
			let t72 = t59 + cat_w(t71, Z1);
			let t73 = lda_u32(t72, t57);
			let t74: R<1>;
			let t75 = bits(&t57);
			if t75.count_ones() <= 2 {
				let t76 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let t77 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let t78 = core::mem::transmute::<R<1>, [u32; 16]>(t73);
				let mut t79 = [0u32; 16];
				let mut t80 = t75;
				while t80 != 0 {
					let j = t80.trailing_zeros() as usize;
					t80 &= t80 - 1;
					let t81 = ic539ad46c1a64814(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t76[j], t77[j], t78[j] as i32);
					t79[j] = t81;
				}
				t74 = core::mem::transmute::<[u32; 16], R<1>>(t79);
			} else {
				t74 = i23753609bf7f5270(l, lid0, t57, x0b, x0i, x2, x3, t73);
			}
			x7 = t74;
			let t82 = ix_on(t57, t0);
			let t83 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t82, 88);
			let t84: R<1>;
			let t85 = bits(&t57);
			if t85.count_ones() <= 2 {
				let t86 = core::mem::transmute::<R<2>, [u32; 32]>(t83);
				let t87 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t88 = [0u32; 16];
				let mut t89 = t85;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t91 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), ((t86[16 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, t90, t87[j]);
					t88[j] = t91;
				}
				t84 = core::mem::transmute::<[u32; 16], R<1>>(t88);
			} else {
				t84 = i633422854b9495ab(l, lid0, t57, t83, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x8 = t84;
			let t92: R<1> = R([vcneq_u32(x8[0], t8[0])]);
			let mut t93 = Z1;
			let t94: R<1> = R([vandq_u32(t57[0], t92[0])]);
			let t95: R<1> = R([vbicq_u32(t57[0], t92[0])]);
			if any(&t94) {
				let t96 = i2875fb7622cadf07(l, lid0, t94, x0b, x0i, x1, x8);
				t93 = R([vbslq_u32(t94[0], t96[0], t93[0])]);
			}
			{
				let t97 = Z1;
				t93 = R([vbslq_u32(t95[0], t97[0], t93[0])]);
			}
			x9 = t93;
			let t98: R<1> = R([vceqq_u32(x7[0], t8[0])]);
			let t99: R<1> = R([vandq_u32(t57[0], t98[0])]);
			{
				res = R([vbslq_u32(t99[0], x9[0], res[0])]);
				live = R([vbicq_u32(live[0], t99[0])]);
			}
			let t100: R<1> = R([vandq_u32(t57[0], live[0])]);
			if any(&t100) {
				let t101 = splat(4u32);
				let t102: R<1> = R([vceqq_u32(x3[0], t101[0])]);
				let t103: R<1> = R([vandq_u32(t100[0], t102[0])]);
				let mut t104: R<1> = t102;
				if any(&t103) {
					let t105 = ix_on(t103, t0);
					let t106 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t105, 88);
					let t107: R<1>;
					let t108 = bits(&t103);
					if t108.count_ones() <= 2 {
						let t109 = core::mem::transmute::<R<2>, [u32; 32]>(t106);
						let t110 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
						let mut t111 = [0u32; 16];
						let mut t112 = t108;
						while t112 != 0 {
							let j = t112.trailing_zeros() as usize;
							t112 &= t112 - 1;
							let t113 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t109[16 + j] as u64) << 32 | t109[j] as u64) as usize as *const u8, t110[j], 2u32);
							t111[j] = t113;
						}
						t107 = core::mem::transmute::<[u32; 16], R<1>>(t111);
					} else {
						t107 = i5fc9e3d704c246fd(l, lid0, t103, t106, x2, 2u32);
					}
					let t114: R<1> = R([vceqq_u32(t107[0], t8[0])]);
					t104 = R([vbslq_u32(t103[0], t114[0], t104[0])]);
				}
				let t115: R<1> = R([vandq_u32(t100[0], t104[0])]);
				{
					let t116 = Z1;
					res = R([vbslq_u32(t115[0], t116[0], res[0])]);
					live = R([vbicq_u32(live[0], t115[0])]);
				}
				let t117: R<1> = R([vandq_u32(t100[0], live[0])]);
				if any(&t117) {
					let t118 = ibf31c45eed148603(l, lid0, t117, x0b, x0i, x1, x2, x7);
					let t119 = bits(&t117);
					if t119.count_ones() <= 2 {
						let t120 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
						let t121 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
						let mut t122 = t119;
						while t122 != 0 {
							let j = t122.trailing_zeros() as usize;
							t122 &= t122 - 1;
							let t123: *const u8 = ((t118.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
							i8e574a2edd9c500c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t123, t120[j], t121[j]);
						}
					} else {
						let t124 = iota(0u32);
						let t125: R<1> = R([vmulq_u32(t124[0], vdupq_n_u32(200))]);
						let t126: R<1> = R([vmulhiq_u32(t124[0], vdupq_n_u32(200))]);
						let t127 = cat_w(lo(t125), lo(t126));
						let t128 = splat64((t118.as_ptr() as *const u8) as usize as u64) + t127;
						let t129 = cat_w(lo(t128), hi(t128));
						id8a37b01425f85c3(l, lid0, t117, x0b, x0i, t129, x2, x8);
					}
					let t130 = id337e5d18bab02fa(l, lid0, t117, t118.as_ptr() as *const u8, 0u32);
					let t131: R<1> = R([vaddq_u32(t130[0], x9[0])]);
					res = R([vbslq_u32(t117[0], t131[0], res[0])]);
					live = R([vbicq_u32(live[0], t117[0])]);
				}
			}
		}
		if any(&live) {
			let t132 = ix_on(live, t0);
			let t133 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t132, 88);
			let t134: R<1>;
			let t135 = bits(&live);
			if t135.count_ones() <= 2 {
				let t136 = core::mem::transmute::<R<2>, [u32; 32]>(t133);
				let t137 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t138 = [0u32; 16];
				let mut t139 = t135;
				while t139 != 0 {
					let j = t139.trailing_zeros() as usize;
					t139 &= t139 - 1;
					let t140 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t136[16 + j] as u64) << 32 | t136[j] as u64) as usize as *const u8, t137[j], 2u32);
					t138[j] = t140;
				}
				t134 = core::mem::transmute::<[u32; 16], R<1>>(t138);
			} else {
				t134 = i5fc9e3d704c246fd(l, lid0, live, t133, x2, 2u32);
			}
			x11 = t134;
			let t141 = ix_on(live, t0);
			let t142 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t141, 88);
			let t143: R<1>;
			let t144 = bits(&live);
			if t144.count_ones() <= 2 {
				let t145 = core::mem::transmute::<R<2>, [u32; 32]>(t142);
				let t146 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t147 = [0u32; 16];
				let mut t148 = t144;
				while t148 != 0 {
					let j = t148.trailing_zeros() as usize;
					t148 &= t148 - 1;
					let t149 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t145[16 + j] as u64) << 32 | t145[j] as u64) as usize as *const u8, t146[j], 3u32);
					t147[j] = t149;
				}
				t143 = core::mem::transmute::<[u32; 16], R<1>>(t147);
			} else {
				t143 = i5fc9e3d704c246fd(l, lid0, live, t142, x2, 3u32);
			}
			x12 = t143;
			let t150 = ix_on(live, t0);
			let t151 = ld_u64(x0b as *const u8, t150, 88);
			let t152: R<1>;
			let t153 = bits(&live);
			if t153.count_ones() <= 2 {
				let t154 = core::mem::transmute::<R<2>, [u32; 32]>(t151);
				let t155 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
				let mut t156 = [0u32; 16];
				let mut t157 = t153;
				while t157 != 0 {
					let j = t157.trailing_zeros() as usize;
					t157 &= t157 - 1;
					let t158 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t154[16 + j] as u64) << 32 | t154[j] as u64) as usize as *const u8, t155[j]);
					t156[j] = vgetq_lane_u32::<0>(t158[0]);
				}
				t152 = core::mem::transmute::<[u32; 16], R<1>>(t156);
			} else {
				t152 = i1076c85d08a18ff8(l, lid0, live, t151, x11);
			}
			x13 = t152;
			let t159 = ix_on(live, t0);
			let t160 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t159, 88);
			let t161: R<1>;
			let t162 = bits(&live);
			if t162.count_ones() <= 2 {
				let t163 = core::mem::transmute::<R<2>, [u32; 32]>(t160);
				let t164 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t165 = [0u32; 16];
				let mut t166 = t162;
				while t166 != 0 {
					let j = t166.trailing_zeros() as usize;
					t166 &= t166 - 1;
					let t167 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t163[16 + j] as u64) << 32 | t163[j] as u64) as usize as *const u8, t164[j]);
					t165[j] = if t167 { u32::MAX } else { 0 };
				}
				t161 = core::mem::transmute::<[u32; 16], R<1>>(t165);
			} else {
				t161 = i9b718872bf565273(l, lid0, live, t160, x1);
			}
			let mut t168 = Z1;
			let t169: R<1> = R([vandq_u32(live[0], t161[0])]);
			let t170: R<1> = R([vbicq_u32(live[0], t161[0])]);
			{
				let t171 = splat((-1i32) as u32);
				t168 = R([vbslq_u32(t169[0], t171[0], t168[0])]);
			}
			{
				let t172 = splat(1i32 as u32);
				t168 = R([vbslq_u32(t170[0], t172[0], t168[0])]);
			}
			x14 = t168;
			let t173: R<1>;
			let t174 = bits(&live);
			if t174.count_ones() <= 2 {
				let mut t175 = [0u32; 16];
				let mut t176 = t174;
				while t176 != 0 {
					let j = t176.trailing_zeros() as usize;
					t176 &= t176 - 1;
					let t177 = i01089102cb6f5ae7(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)));
					t175[j] = vgetq_lane_u32::<0>(t177[0]);
				}
				t173 = core::mem::transmute::<[u32; 16], R<1>>(t175);
			} else {
				t173 = ib4d838bf73f2190d(l, lid0, live, x0b, x0i);
			}
			x15 = t173;
			let t178: R<1>;
			let t179 = bits(&live);
			if t179.count_ones() <= 2 {
				let t180 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
				let t181 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
				let mut t182 = [0u32; 16];
				let mut t183 = t179;
				while t183 != 0 {
					let j = t183.trailing_zeros() as usize;
					t183 &= t183 - 1;
					let t184: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t185 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t184, t180[j] as i32, t181[j] != 0);
					t182[j] = if t185 { u32::MAX } else { 0 };
				}
				t178 = core::mem::transmute::<[u32; 16], R<1>>(t182);
			} else {
				t178 = i88ad238efce0cfa7(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x14, x15);
			}
			x16 = t178;
			let t186: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x14[0])))]);
			let t187: R<1>;
			let t188 = bits(&live);
			if t188.count_ones() <= 2 {
				let t189 = core::mem::transmute::<R<1>, [u32; 16]>(t186);
				let t190 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
				let mut t191 = [0u32; 16];
				let mut t192 = t188;
				while t192 != 0 {
					let j = t192.trailing_zeros() as usize;
					t192 &= t192 - 1;
					let t193: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t194 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t193, t189[j] as i32, t190[j] != 0);
					t191[j] = if t194 { u32::MAX } else { 0 };
				}
				t187 = core::mem::transmute::<[u32; 16], R<1>>(t191);
			} else {
				t187 = i88ad238efce0cfa7(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t186, x15);
			}
			x17 = t187;
			let t195: R<1> = R([vceqq_u32(x12[0], t8[0])]);
			let t196: R<1> = R([vandq_u32(live[0], t195[0])]);
			if any(&t196) {
				let t197: R<1> = R([vceqq_u32(x11[0], t8[0])]);
				let t198: R<1> = R([vmvnq_u32(x17[0])]);
				let t199: R<1> = R([vorrq_u32(t197[0], t198[0])]);
				let t200: R<1> = R([vandq_u32(t196[0], t199[0])]);
				{
					let t201 = Z1;
					res = R([vbslq_u32(t200[0], t201[0], res[0])]);
					live = R([vbicq_u32(live[0], t200[0])]);
				}
				let t202: R<1> = R([vandq_u32(t196[0], live[0])]);
				if any(&t202) {
					let t203 = ix_on(t202, t0);
					let t204 = ld_u64(x0b as *const u8, t203, 88);
					let t205 = if0cb4182d19b6116(l, lid0, t202, t204, x11);
					let t206 = id337e5d18bab02fa(l, lid0, t202, t205.as_ptr() as *const u8, 0u32);
					res = R([vbslq_u32(t202[0], t206[0], res[0])]);
					live = R([vbicq_u32(live[0], t202[0])]);
				}
			}
			if any(&live) {
				let mut t207 = Z1;
				let t208: R<1> = R([vandq_u32(live[0], x16[0])]);
				let t209: R<1> = R([vbicq_u32(live[0], x16[0])]);
				if any(&t208) {
					let t210 = ix_on(t208, t0);
					let t211 = ld_u64(x0b as *const u8, t210, 88);
					let t212: R<1>;
					let t213 = bits(&t208);
					if t213.count_ones() <= 2 {
						let t214 = core::mem::transmute::<R<2>, [u32; 32]>(t211);
						let t215 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
						let mut t216 = [0u32; 16];
						let mut t217 = t213;
						while t217 != 0 {
							let j = t217.trailing_zeros() as usize;
							t217 &= t217 - 1;
							let t218 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t214[16 + j] as u64) << 32 | t214[j] as u64) as usize as *const u8, t215[j]);
							t216[j] = vgetq_lane_u32::<0>(t218[0]);
						}
						t212 = core::mem::transmute::<[u32; 16], R<1>>(t216);
					} else {
						t212 = i1076c85d08a18ff8(l, lid0, t208, t211, x12);
					}
					let t219: R<1> = R([vsubq_u32(t212[0], x13[0])]);
					t207 = R([vbslq_u32(t208[0], t219[0], t207[0])]);
				}
				{
					let t220 = Z1;
					t207 = R([vbslq_u32(t209[0], t220[0], t207[0])]);
				}
				x19 = t207;
				let t221: R<1> = R([vceqq_u32(x11[0], t8[0])]);
				let t222: R<1> = R([vmvnq_u32(x17[0])]);
				let t223: R<1> = R([vorrq_u32(t221[0], t222[0])]);
				let t224: R<1> = R([vandq_u32(live[0], t223[0])]);
				{
					res = R([vbslq_u32(t224[0], x19[0], res[0])]);
					live = R([vbicq_u32(live[0], t224[0])]);
				}
				if any(&live) {
					x20 = x12;
					let mut t225 = live;
					loop {
						let t226: R<1> = R([vcneq_u32(x20[0], t8[0])]);
						let t227: R<1> = R([vcneq_u32(x20[0], x11[0])]);
						let t228: R<1> = R([vandq_u32(t226[0], t227[0])]);
						t225 = R([vandq_u32(t225[0], t228[0])]);
						if !any(&t225) { break; }
						let t229 = ix_on(t225, t0);
						let t230 = ld_u64(x0b as *const u8, t229, 88);
						let t231 = i134db8613b1ab0de(l, lid0, t225, t230, x20);
						let t232 = iota(0u32);
						let t233 = ix_on(t225, t232);
						let t234 = ld_u32((t231.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t233, 80);
						x20 = R([vbslq_u32(t225[0], t234[0], x20[0])]);
					}
					let t235: R<1> = R([vcneq_u32(x20[0], x11[0])]);
					let t236: R<1> = R([vandq_u32(live[0], t235[0])]);
					{
						let t237: R<1> = R([vaddq_u32(x19[0], x13[0])]);
						res = R([vbslq_u32(t236[0], t237[0], res[0])]);
						live = R([vbicq_u32(live[0], t236[0])]);
					}
					if any(&live) {
						x20 = x12;
						let mut t238 = live;
						loop {
							let t239: R<1> = R([vcneq_u32(x20[0], x11[0])]);
							t238 = R([vandq_u32(t238[0], t239[0])]);
							if !any(&t238) { break; }
							let t240 = ix_on(t238, t0);
							let t241 = ld_u64(x0b as *const u8, t240, 88);
							let t242 = i134db8613b1ab0de(l, lid0, t238, t241, x20);
							let t243: R<1>;
							let t244 = bits(&t238);
							if t244.count_ones() <= 2 {
								let mut t245 = [0u32; 16];
								let mut t246 = t244;
								while t246 != 0 {
									let j = t246.trailing_zeros() as usize;
									t246 &= t246 - 1;
									let t247: *const u8 = ((t242.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
									let t248 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t247);
									t245[j] = t248;
								}
								t243 = core::mem::transmute::<[u32; 16], R<1>>(t245);
							} else {
								t243 = i042de1e4b481dca5(l, lid0, t238, t242.as_ptr() as *const u8, 0u32);
							}
							let t249: R<1> = R([vaddq_u32(x19[0], t243[0])]);
							x19 = R([vbslq_u32(t238[0], t249[0], x19[0])]);
							let t250 = iota(0u32);
							let t251 = ix_on(t238, t250);
							x20 = ld_u32((t242.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t251, 80);
							let t252: R<1> = R([vandq_u32(t238[0], live[0])]);
						}
						res = R([vbslq_u32(live[0], x19[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `wave_head_header_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic189fab750f7ac40(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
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
	let mut x26: u32 = 0;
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
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x11 = (t11.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(0u32)));
			x12 = 0u32;
			loop {
				if !(x12 < 32u32) { break; }
				let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t13.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x12)) as u64) as usize) as *mut u32).write_unaligned((t12.wrapping_add((x11.wrapping_add(4u32.wrapping_mul(x12)) as u64) as usize) as *const u32).read_unaligned());
				let t14 = x12;
				x12 = x12.wrapping_add(1u32);
			}
			let t15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t16 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t15, (t16.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((1u32) as u32)) & (1u32))) != 0) {
			let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x13 = (t17.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(1u32)));
			x14 = 0u32;
			loop {
				if !(x14 < 32u32) { break; }
				let t18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t19.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x14)) as u64) as usize) as *mut u32).write_unaligned((t18.wrapping_add((x13.wrapping_add(4u32.wrapping_mul(x14)) as u64) as usize) as *const u32).read_unaligned());
				let t20 = x14;
				x14 = x14.wrapping_add(1u32);
			}
			let t21 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t22 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t21, (t22.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((2u32) as u32)) & (1u32))) != 0) {
			let t23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = (t23.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(2u32)));
			x16 = 0u32;
			loop {
				if !(x16 < 32u32) { break; }
				let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t25.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x16)) as u64) as usize) as *mut u32).write_unaligned((t24.wrapping_add((x15.wrapping_add(4u32.wrapping_mul(x16)) as u64) as usize) as *const u32).read_unaligned());
				let t26 = x16;
				x16 = x16.wrapping_add(1u32);
			}
			let t27 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t28 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t27, (t28.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((3u32) as u32)) & (1u32))) != 0) {
			let t29 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x17 = (t29.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(3u32)));
			x18 = 0u32;
			loop {
				if !(x18 < 32u32) { break; }
				let t30 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t31 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t31.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x18)) as u64) as usize) as *mut u32).write_unaligned((t30.wrapping_add((x17.wrapping_add(4u32.wrapping_mul(x18)) as u64) as usize) as *const u32).read_unaligned());
				let t32 = x18;
				x18 = x18.wrapping_add(1u32);
			}
			let t33 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t34 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t33, (t34.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((4u32) as u32)) & (1u32))) != 0) {
			let t35 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x19 = (t35.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(4u32)));
			x20 = 0u32;
			loop {
				if !(x20 < 32u32) { break; }
				let t36 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t37 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t37.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *mut u32).write_unaligned((t36.wrapping_add((x19.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *const u32).read_unaligned());
				let t38 = x20;
				x20 = x20.wrapping_add(1u32);
			}
			let t39 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t40 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t39, (t40.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((5u32) as u32)) & (1u32))) != 0) {
			let t41 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x21 = (t41.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(5u32)));
			x22 = 0u32;
			loop {
				if !(x22 < 32u32) { break; }
				let t42 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t43 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t43.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x22)) as u64) as usize) as *mut u32).write_unaligned((t42.wrapping_add((x21.wrapping_add(4u32.wrapping_mul(x22)) as u64) as usize) as *const u32).read_unaligned());
				let t44 = x22;
				x22 = x22.wrapping_add(1u32);
			}
			let t45 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t46 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t45, (t46.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((6u32) as u32)) & (1u32))) != 0) {
			let t47 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x23 = (t47.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(6u32)));
			x24 = 0u32;
			loop {
				if !(x24 < 32u32) { break; }
				let t48 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t49.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x24)) as u64) as usize) as *mut u32).write_unaligned((t48.wrapping_add((x23.wrapping_add(4u32.wrapping_mul(x24)) as u64) as usize) as *const u32).read_unaligned());
				let t50 = x24;
				x24 = x24.wrapping_add(1u32);
			}
			let t51 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t52 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t51, (t52.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((7u32) as u32)) & (1u32))) != 0) {
			let t53 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x25 = (t53.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(7u32)));
			x26 = 0u32;
			loop {
				if !(x26 < 32u32) { break; }
				let t54 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t55 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t55.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x26)) as u64) as usize) as *mut u32).write_unaligned((t54.wrapping_add((x25.wrapping_add(4u32.wrapping_mul(x26)) as u64) as usize) as *const u32).read_unaligned());
				let t56 = x26;
				x26 = x26.wrapping_add(1u32);
			}
			let t57 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t58 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t57, (t58.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `merge_sort_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1be1d08d4ea21d9(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i07c9c1b771c1a842(l, lid0, arg0);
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
							let t24 = i2bf54f615fcff1f1(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i2bf54f615fcff1f1(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_writes`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1ed42fd1b467e8a(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x0[0], t0[0])]);
	let t2 = splat(4294967294u32);
	let t3: R<1> = R([vcneq_u32(x0[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(t1[0], t3[0])]);
	let t5 = splat(4294967293u32);
	let t6: R<1> = R([vcneq_u32(x0[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(t4[0], t6[0])]);
	let t8 = splat(4294967292u32);
	let t9: R<1> = R([vcneq_u32(x0[0], t8[0])]);
	res = R([vandq_u32(t7[0], t9[0])]);
	return res;
}

/// `ord_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2162f4df4cdfd21(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8) -> [u8; 144] {
	let mut x5 = [0u8; 144];
	let mut x4: *const u8 = core::ptr::null();
	let mut x6: u32 = 0;
	let mut x3_0: u64 = 0;
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 144] = [0u8; 144];
	if !any(&live) { return res; }
	x3_0 = (x2 as *const u64).read_unaligned();
	x3_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x3_12 = (x2.wrapping_add(12) as *const u32).read_unaligned();
	x4 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t0 = iccf92246b536d40a(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x5.as_mut_ptr() as *const u8) as *mut u8, 80); }
	((x5.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut u32).write_unaligned(x3_8);
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t1: u32;
		if ((x6) < (x3_8)) {
			t1 = (x3_0.wrapping_shr((16u32.wrapping_mul(x6) as u64) as u32) as u32) & 65535u32;
		} else {
			t1 = 0u32;
		}
		((x5.as_mut_ptr() as *const u8).wrapping_add(80usize).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t1);
		let t2 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	((x5.as_mut_ptr() as *const u8).wrapping_add(104usize) as *mut u32).write_unaligned(x3_12);
	let t3 = ie7fef533ff36bfe2(l, lid0, live, x4, x3_12, x5.as_mut_ptr() as *const u8);
	((x5.as_mut_ptr() as *const u8).wrapping_add(136usize) as *mut bool).write_unaligned(t3 != 4294967295u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(108usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(48usize) as *const u32).read_unaligned().wrapping_sub(((x5.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned()));
	((x5.as_mut_ptr() as *const u8).wrapping_add(112usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(108usize) as *const u32).read_unaligned().wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0));
	((x5.as_mut_ptr() as *const u8).wrapping_add(116usize) as *mut u32).write_unaligned(384u32.wrapping_add((x4.wrapping_add(352usize) as *const u64).read_unaligned() as u32));
	((x5.as_mut_ptr() as *const u8).wrapping_add(120usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned().wrapping_add(32u32));
	((x5.as_mut_ptr() as *const u8).wrapping_add(124usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(120usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(((x5.as_mut_ptr() as *const u8).wrapping_add(108usize) as *const u32).read_unaligned()).wrapping_add(7u32) & (!7u32)));
	((x5.as_mut_ptr() as *const u8).wrapping_add(128usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(124usize) as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(((x5.as_mut_ptr() as *const u8).wrapping_add(112usize) as *const u32).read_unaligned())));
	((x5.as_mut_ptr() as *const u8).wrapping_add(132usize) as *mut u32).write_unaligned(((x5.as_mut_ptr() as *const u8).wrapping_add(128usize) as *const u32).read_unaligned().wrapping_add(16u32));
	res = ((x5.as_mut_ptr() as *const u8) as *const [u8; 144]).read_unaligned();
	return res;
}

/// `ic_len`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic222c997abfacc75(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	return res;
}

/// `wave_gate_gate_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic231b790186eee6d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `blk`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic267aa2fe6fa075e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i02e5ae8359211b98(l, lid0, live, x0, x1);
	let t1 = t0 + splat64(16u64);
	res = lda_u64(t1, live);
	return res;
}

/// `clif_rel_group`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic27d7adb93d375ca(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: u32, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let [mut x6, mut x7, mut x9, mut x10, mut x13, mut x14, mut x17, mut x19, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34] = [Z1; 21];
	let [mut x8, mut x18, mut x35, mut x36, mut x37, mut x38, mut x39] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	let t0 = Z1;
	x6 = t0;
	x7 = t0;
	x8 = splat64(0u64);
	x4 = x1;
	x5 = x2;
	x6 = R([x3[0]]);
	let t1 = x0 + splat64(x4.wrapping_add(112u32) as u64);
	x9 = lda_u32(t1, live);
	x10 = x9;
	x11 = x4.wrapping_add(112u32);
	x12 = x11 & (18446744073709551608u64 as u32);
	let t2 = splat(8u32);
	x13 = R([vmulq_u32(x10[0], t2[0])]);
	let t3 = splat(x12);
	x14 = R([vaddq_u32(t3[0], x13[0])]);
	x15 = x5;
	x16 = x15.wrapping_mul(120u32);
	let t4 = splat(x16);
	x7 = R([vaddq_u32(x14[0], t4[0])]);
	let t5 = splat(36u32);
	let t6: R<1> = R([vaddq_u32(x7[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = x0 + cat_w(t7, Z1);
	x17 = lda_u32(t8, live);
	x18 = cat_w(lo(x17), Z1);
	let t9 = eq64(x18, splat64(0u64));
	x19 = R([vshrq_n_u32::<31>(t9[0])]);
	let t10 = splat(0i32 as u32);
	let t11: R<1> = R([vcneq_u32(x19[0], t10[0])]);
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	{
		x20 = 0u64;
		x21 = x20;
		let t13 = splat64(x21);
		x8 = R(core::array::from_fn(|r| vbslq_u32(t12[0], t13[r], x8[r])));
	}
	let t14: R<1> = R([vbicq_u32(live[0], t11[0])]);
	{
		let t15 = splat(24u32);
		let t16: R<1> = R([vaddq_u32(x7[0], t15[0])]);
		let t17: R<1> = R([t16[0]]);
		let t18 = x0 + cat_w(t17, Z1);
		x22 = lda_u32(t18, t14);
		x23 = R([vandq_u32(x6[0], x22[0])]);
		let t19 = splat(32u32);
		let t20: R<1> = R([vaddq_u32(x7[0], t19[0])]);
		let t21: R<1> = R([t20[0]]);
		let t22 = x0 + cat_w(t21, Z1);
		x24 = lda_u32(t22, t14);
		x25 = x24;
		x26 = R([vaddq_u32(x7[0], t19[0])]);
		let t23 = splat(18446744073709551612u64 as u32);
		x27 = R([vandq_u32(x26[0], t23[0])]);
		let t24 = splat(4u32);
		x28 = R([vmulq_u32(x25[0], t24[0])]);
		x29 = R([vaddq_u32(x27[0], x28[0])]);
		let t25: R<1>;
		if ((2u32) < (32u32)) {
			t25 = R([vshlq_u32(x23[0], vdupq_n_s32((2u32 & 31) as i32))]);
		} else {
			t25 = t0;
		}
		x30 = t25;
		x31 = R([vaddq_u32(x29[0], x30[0])]);
		let t26: R<1> = R([x31[0]]);
		let t27 = x0 + cat_w(t26, Z1);
		x32 = lda_u32(t27, t14);
		let t28: R<1> = R([vaddq_u32(x31[0], t24[0])]);
		let t29: R<1> = R([t28[0]]);
		let t30 = x0 + cat_w(t29, Z1);
		x33 = lda_u32(t30, t14);
		x34 = R([vsubq_u32(x33[0], x32[0])]);
		x35 = cat_w(lo(x32), Z1);
		x36 = shl64(x35, 32u64 as u32);
		x37 = cat_w(lo(x34), Z1);
		x38 = x36 | x37;
		x39 = x38;
		x8 = R(core::array::from_fn(|r| vbslq_u32(t14[0], x39[r], x8[r])));
	}
	res = x8;
	return res;
}

/// `ukl_tg_exclusive_sum`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic28e8299ae6df8b2(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 16] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x7_0, mut x7_4] = [Z1; 7];
	let mut live = k;
	let mut res: [[u8; 8]; 16] = [[0u8; 8]; 16];
	if !any(&live) { return res; }
	x4 = x1 & 15u32;
	x5 = x1 >> 4;
	x6 = x2.checked_div(16u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		x8 = Z1;
		let t0 = iota(x4);
		x9 = ie48d075a382fb305(l, lid0, live, x0, t0, &mut x8);
		x7_0 = R([vsubq_u32(x9[0], x0[0])]);
		x7_4 = x8;
		let mut t1 = [[0u8; 8]; 16];
		let t2 = core::mem::transmute::<R<1>, [u32; 16]>(x7_0);
		let t3 = core::mem::transmute::<R<1>, [u32; 16]>(x7_4);
		for j in 0..16 { (t1[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t2[j]); (t1[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t3[j]); }
		for j in 0..16 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		return res;
	}
	let t4 = iota(x4);
	x10 = icd8e507a95feb1e1(l, lid0, live, x0, t4);
	let t5 = splat(15u32);
	let t6: R<1> = R([vceqq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		let t8 = bits(&t7);
		if t8 != 0 {
		    let j = 31 - t8.leading_zeros() as usize;
		    (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x10)[j]);
		}
	}
	i20df2760bcb5ce2d(l, lid0, live);
	if ((x6) <= (16u32)) {
		let t9 = splat(x6);
		let t10: R<1> = R([vcltq_u32(t4[0], t9[0])]);
		let mut t11 = Z1;
		let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
		let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
		if any(&t12) {
			let mut t14: R<1>;
			if all(&t12) {
				let t15 = (arg8 as *const u32).add(x4 as usize);
				t14 = R([vld1q_u32(t15.add(0))]);
			} else {
				let t16 = ix_on(t12, t4);
				let t17 = arg8 as *const u32;
				let mut t18 = Z1;
				let t19 = words1(t16);
				t18 = ldj_u32(|j| t17.add(t19[j] as usize) as *const u8);
				t14 = t18;
			}
			t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
		}
		{
			let t20 = Z1;
			t11 = R([vbslq_u32(t13[0], t20[0], t11[0])]);
		}
		x11 = t11;
		x12 = icd8e507a95feb1e1(l, lid0, live, x11, t4);
		let t21: R<1> = R([vsubq_u32(x12[0], x11[0])]);
		let t22 = splat(x5);
		let t23 = i598495a9c52a294f(l, lid0, live, t21, t22);
		let t24: R<1> = R([vaddq_u32(t23[0], x10[0])]);
		x7_0 = R([vsubq_u32(t24[0], x0[0])]);
		x7_4 = i598495a9c52a294f(l, lid0, live, x12, t5);
	} else {
		let t25 = iota(x1);
		let t26 = Z1;
		let t27: R<1> = R([vceqq_u32(t25[0], t26[0])]);
		let t28: R<1> = R([vandq_u32(live[0], t27[0])]);
		{
			x13 = 0u32;
			x14 = 0u32;
			loop {
				if !(x14 < x6) { break; }
				x15 = (arg8.wrapping_add((x14 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				if any(&t28) { (arg8.wrapping_add((x14 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
				x13 = x13.wrapping_add(x15);
				let t29 = x14;
				x14 = x14.wrapping_add(1u32);
			}
			if any(&t28) { (arg8.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
		}
		i20df2760bcb5ce2d(l, lid0, live);
		let t30 = splat((arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t31: R<1> = R([vaddq_u32(t30[0], x10[0])]);
		x7_0 = R([vsubq_u32(t31[0], x0[0])]);
		x7_4 = splat((arg8.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	}
	i20df2760bcb5ce2d(l, lid0, live);
	let mut t32 = [[0u8; 8]; 16];
	let t33 = core::mem::transmute::<R<1>, [u32; 16]>(x7_0);
	let t34 = core::mem::transmute::<R<1>, [u32; 16]>(x7_4);
	for j in 0..16 { (t32[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t33[j]); (t32[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t34[j]); }
	for j in 0..16 { { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

