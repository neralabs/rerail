//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_lower`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b5c603d66f4719a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<1>) -> R<1> {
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
		x8 = i2dfb5cea78abe04f(l, lid0, live, x0, x1, x5, x6);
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
		x18 = ic854306bd4237f31(l, lid0, live, x0, x5, x6, 1i32 != 0, t25, t25);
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
			x18 = ic854306bd4237f31(l, lid0, t39, x0, x5, x6, x15, x16, x17);
		}
		let t40: R<1> = R([vmvnq_u32(x8[0])]);
		let t41: R<1> = R([vaddq_u32(x14[0], t9[0])]);
		let t42 = splat(x3);
		let t43: R<1> = R([vceqq_u32(t42[0], t41[0])]);
		x19 = R([vandq_u32(t40[0], t43[0])]);
		let t44 = splat64(((-1i32) as i64) as u64);
		let t45 = splat64(((-1i32) as i64) as u64);
		x20 = iddc5bbbdef5f84cc(l, lid0, live, x0, x5, x6, t44, t45);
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
		let t57 = i9d90e90e305838c7(l, lid0, live, x0, x5);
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
				x27 = i2cb668d942dbcb3e(l, lid0, t130, x0, x5, x6, t133, t134, t135);
				let t136: R<1> = R([vceqq_u32(x27[0], t1[0])]);
				let t137: R<1> = R([vandq_u32(t130[0], t136[0])]);
				{
					res = R([vbslq_u32(t137[0], t54[0], res[0])]);
					live = R([vbicq_u32(live[0], t137[0])]);
				}
				let t138: R<1> = R([vandq_u32(t130[0], live[0])]);
				if any(&t138) {
					let t139 = cat_w(lo(x27), Z1);
					x29 = i025c8d8432461b26(l, lid0, t138, x0, x5, t139, &mut x28);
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
							let t232 = i569248d88b30b595(l, lid0, t229, x0, x5, x6, t231);
							let t233 = i0672bf998852062b(l, lid0, t229, x0, x1, x4, x21, x5, x6, t232, x8, x19, x7);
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
				x38 = i569248d88b30b595(l, lid0, t211, x0, x5, x6, x34);
				x39 = i7d19448374910ed6(l, lid0, t211, x0, x38);
				x40 = i4482cd6f36c0d1a2(l, lid0, t211, x0, x38);
				let t260 = splat(a2);
				x41 = i35c2d45e0abb7129(l, lid0, t211, t5, t260, x38, t50);
				let t261 = splat(5u32);
				x42 = i35c2d45e0abb7129(l, lid0, t211, t5, t260, x38, t261);
				x43 = iddc5bbbdef5f84cc(l, lid0, t211, x0, x5, x6, x39, x40);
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
					x49 = i2cb668d942dbcb3e(l, lid0, t277, x0, x5, x6, x39, x40, t280);
					let t281: R<1> = R([vceqq_u32(x49[0], t1[0])]);
					let t282: R<1> = R([vandq_u32(t277[0], t281[0])]);
					{
						res = R([vbslq_u32(t282[0], t54[0], res[0])]);
						live = R([vbicq_u32(live[0], t282[0])]);
					}
					let t283: R<1> = R([vandq_u32(t277[0], live[0])]);
					if any(&t283) {
						let t284 = cat_w(lo(x49), Z1);
						x51 = i025c8d8432461b26(l, lid0, t283, x0, x5, t284, &mut x50);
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
								x63 = i2cb668d942dbcb3e(l, lid0, t414, x0, x5, x6, x39, x40, x61);
								let t415: R<1> = R([vcneq_u32(x63[0], t1[0])]);
								let t416: R<1> = R([vandq_u32(t414[0], t415[0])]);
								let mut t417: R<1> = t415;
								if any(&t416) {
									let t418 = cat_w(lo(x63), Z1);
									let t419 = i025c8d8432461b26(l, lid0, t416, x0, x5, t418, &mut x64);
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
							x69 = i2cb668d942dbcb3e(l, lid0, t518, x0, x5, x6, x39, x40, t521);
							let t522 = cat_w(lo(x69), Z1);
							x71 = i025c8d8432461b26(l, lid0, t518, x0, x5, t522, &mut x70);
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
						x77 = i2cb668d942dbcb3e(l, lid0, t693, x0, x5, x6, t696, t697, t698);
						let t699: R<1> = R([vceqq_u32(x77[0], t1[0])]);
						let t700: R<1> = R([vandq_u32(t693[0], t699[0])]);
						{
							res = R([vbslq_u32(t700[0], t54[0], res[0])]);
							live = R([vbicq_u32(live[0], t700[0])]);
						}
						let t701: R<1> = R([vandq_u32(t693[0], live[0])]);
						if any(&t701) {
							let t702 = cat_w(lo(x77), Z1);
							x79 = i025c8d8432461b26(l, lid0, t701, x0, x5, t702, &mut x78);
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

/// `consolidate_ranges_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ba6ef5a8b6b66ea(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i616e74c1fa308039(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i616e74c1fa308039(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `consolidate_encsum_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9c14294d97fc858b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = id668ddb0980a4300(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id668ddb0980a4300(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `delta_guard_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9c7f79f08c233e85(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, arg2: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
    let a4: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
    let a5: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
    let a6: u32 = (x1.wrapping_add(36usize) as *const u32).read_unaligned();
    let a7: u32 = (x1.wrapping_add(40usize) as *const u32).read_unaligned();
    let a8: u32 = (x1.wrapping_add(44usize) as *const u32).read_unaligned();
    let a9: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a10: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a11: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x5 = [0u8; 32];
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x8 = Z1;
	let mut x4 = Z2;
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
			let t4: R<2>;
			let t5 = bits(&live);
			let mut t6 = [0u32; 32];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, a0);
				let t9: u64 = t8 as usize as u64;
				t6[j] = t9 as u32;
				t6[16 + j] = (t9 >> 32) as u32;
			}
			t4 = core::mem::transmute::<[u32; 32], R<2>>(t6);
			x4 = t4;
			let t10 = addrs_w(x4, live);
			if any(&live) { core::ptr::write_bytes((x5.as_mut_ptr() as *const u8) as *mut u8, 0, 32); }
			((x5.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(a1);
			((x5.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(a2);
			((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(a3);
			((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(a4);
			((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(a5);
			((x5.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(a6);
			((x5.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u32).write_unaligned(a7);
			((x5.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u32).write_unaligned(a8);
			x6 = 1i32 != 0;
			x7 = 0u32;
			loop {
				let mut t11: bool = x7 < a9;
				if t11 {
					t11 = x7 < 8u32;
				}
				if !t11 { break; }
				let t12 = x4 + splat64(320u64);
				let t13: [usize; 16] = core::array::from_fn(|j| t10[j].wrapping_add(320u64 as u64 as usize));
				let t14 = t12 + splat64(4u32.wrapping_mul(((x5.as_mut_ptr() as *const u8).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64);
				let t15: [usize; 16] = core::array::from_fn(|j| t13[j].wrapping_add((4u32.wrapping_mul(((x5.as_mut_ptr() as *const u8).wrapping_add((x7 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) as u64) as u64 as usize));
				let t16 = ldj_u32(|j| (t15[j] as *const u8) as *const u8);
				x8 = R([vcneq_u32(t16[0], t1[0])]);
				let t17: R<1> = R([vshrq_n_u32::<31>(x8[0])]);
				let t18 = splat(if (a10.wrapping_shr(x7 as u32) & 1u32) != 0u32 { 1 } else { 0 });
				let t19: R<1> = R([vceqq_u32(t17[0], t18[0])]);
				let t20: R<1> = R([vandq_u32(t19[0], live[0])]);
				if any(&t20) {
					x6 = 0i32 != 0;
				}
				let t21 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			if x6 {
				return;
			}
			x9 = 0u32;
			loop {
				if !(x9 < a11) { break; }
				x10 = 0u32;
				loop {
					if !(x10 < 32u32) { break; }
					(arg2.wrapping_add((x9.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)).wrapping_add(32u32).wrapping_add(x10) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
					let t22 = x10;
					x10 = x10.wrapping_add(1u32);
				}
				let t23 = x9;
				x9 = x9.wrapping_add(1u32);
			}
		}
	}
}

/// `k0_doc`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9cfba28390378804(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>) -> [[u8; 168]; 16] {
	let mut live = k;
	let mut res: [[u8; 168]; 16] = [[0u8; 168]; 16];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x3[0])]);
	let t2 = splat(1u32);
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmulq_u32(t0[0], t3[0])]);
	let t5 = splat(352u32);
	let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x1 as *const u8, t7, 1);
	let t9: R<1> = R([t8[0]]);
	let t10 = splat64(arg0 as usize as u64);
	let t11 = i24e21c856eda1733(l, lid0, live, t10, t9);
	let t12: R<1> = R([vmulq_u32(t0[0], x3[0])]);
	let t13 = splat(4u32);
	let t14: R<1> = R([vaddq_u32(t12[0], t13[0])]);
	let t15: R<1> = R([vmulq_u32(t0[0], t14[0])]);
	let t16: R<1> = R([vaddq_u32(t5[0], t15[0])]);
	let t17 = ix_on(live, t16);
	let t18 = ld_u64(x1 as *const u8, t17, 1);
	let t19: R<1> = R([vmulq_u32(t0[0], x3[0])]);
	let t20 = splat(2u32);
	let t21: R<1> = R([vaddq_u32(t19[0], t20[0])]);
	let t22: R<1> = R([vmulq_u32(t0[0], t21[0])]);
	let t23: R<1> = R([vaddq_u32(t5[0], t22[0])]);
	let t24 = ix_on(live, t23);
	let t25 = ld_u64(x1 as *const u8, t24, 1);
	let t26: R<1> = R([t25[0]]);
	let t27 = splat64(arg0 as usize as u64);
	let t28 = i24e21c856eda1733(l, lid0, live, t27, t26);
	let t29: R<1> = R([vmulq_u32(t0[0], x3[0])]);
	let t30 = splat(6u32);
	let t31: R<1> = R([vaddq_u32(t29[0], t30[0])]);
	let t32: R<1> = R([vmulq_u32(t0[0], t31[0])]);
	let t33: R<1> = R([vaddq_u32(t5[0], t32[0])]);
	let t34 = ix_on(live, t33);
	let t35 = ld_u64(x1 as *const u8, t34, 1);
	let t36: R<1> = R([vmulq_u32(t0[0], x3[0])]);
	let t37 = splat(7u32);
	let t38: R<1> = R([vaddq_u32(t36[0], t37[0])]);
	let t39: R<1> = R([vmulq_u32(t0[0], t38[0])]);
	let t40: R<1> = R([vaddq_u32(t5[0], t39[0])]);
	let t41 = ix_on(live, t40);
	let t42 = ld_u64(x1 as *const u8, t41, 1);
	let t43: R<1> = R([vmulq_u32(t0[0], x3[0])]);
	let t44 = splat(3u32);
	let t45: R<1> = R([vaddq_u32(t43[0], t44[0])]);
	let t46: R<1> = R([vmulq_u32(t0[0], t45[0])]);
	let t47: R<1> = R([vaddq_u32(t5[0], t46[0])]);
	let t48 = ix_on(live, t47);
	let t49 = ld_u64(x1 as *const u8, t48, 1);
	let t50: R<1> = R([t49[0]]);
	let t51 = splat64(arg0 as usize as u64);
	let t52 = i24e21c856eda1733(l, lid0, live, t51, t50);
	let t53 = iaaf06ca677bdc6b1(l, lid0, live, t11, t18, t28, t35, t42, t52, x2);
	for j in 0..16 { { res[j] = (((t53.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `merge_pscan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d62e63c3f5e46e9(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let mut x18: u32 = 0;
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
	let t15 = if8f9aedd80c5c525(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = ibb398414e703c345(l, lid0, splat(u32::MAX), t17.as_ptr());
	let t20 = i8529fe52b165be2c(l, lid0, splat(u32::MAX), t18, t15.as_ptr(), t19);
	if382b2afcdb58f9f(l, lid0, t17.as_ptr(), x17, x9, x10, arg8, arg5);
	icf8b5fb81314175e(l, lid0, t17.as_ptr(), t20.as_ptr(), x9, x10, arg8_x7);
}

/// `is_delta`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d717b69ec7f538a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(328usize) as *const u32).read_unaligned() == 810440018u32;
	return res;
}

/// `state_owner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d7d5c5c7e3eed44(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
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
		let t1 = iccf92246b536d40a(l, lid0, live, x0, x3);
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

/// `ch_stratum`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d90e90e305838c7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(4294967295u32);
		return res;
	}
	x2 = ida81f07666563766(l, lid0, live, a1, a0, 0u32, x1);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x2[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		t2 = R([vbslq_u32(t3[0], t0[0], t2[0])]);
	}
	if any(&t4) {
		let t5 = splat64(a1 as usize as u64);
		let t6 = splat(a0);
		let t7 = splat(1u32);
		let t8 = i35c2d45e0abb7129(l, lid0, t4, t5, t6, x2, t7);
		let t9: R<1> = R([t8[0]]);
		t2 = R([vbslq_u32(t4[0], t9[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `one_chunk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e8c38cba9212e07(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	loop {
		let t0: u32;
		if ((x0) > (1u32)) {
			t0 = x0;
		} else {
			t0 = 1u32;
		}
		if !(1u32.wrapping_shl(x1 as u32) < t0) { break; }
		let t1 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	let t2: u32;
	if (((x1).wrapping_add(2u32)) > (4u32)) {
		t2 = x1.wrapping_add(2u32);
	} else {
		t2 = 4u32;
	}
	res = t2;
	return res;
}

/// `merge_encruns_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9eaf71535e2d6db8(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i2c9bed2bcd406934(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ifaf1a6fbb6f826b8(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = i32aaf0d32a4883b4(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		i68f488d688797766(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `packed_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9eed04bc3e56aedf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: i64 = 0;
	let mut x5: i64 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x3 = ic9c37b461257cb30(l, lid0, live, x0, x2);
	if (((x3.wrapping_add(4usize) as *const u32).read_unaligned()) == (0u32)) {
		res = iba4b1aab4d86ce52(l, lid0, live, x3, x1);
		return res;
	}
	let t0 = ic9c37b461257cb30(l, lid0, live, x0, 0u32);
	x4 = iba4b1aab4d86ce52(l, lid0, live, t0, x1);
	x5 = i69b7e33750a67faf(l, lid0, live, x3.wrapping_add(8usize), x1);
	x6 = (x3.wrapping_add(0usize) as *const u32).read_unaligned();
	if ((x6) == (0u32)) {
		res = x5.wrapping_add(x4);
		return res;
	}
	let t1 = i69b7e33750a67faf(l, lid0, live, x3.wrapping_add(72usize), x1);
	x7 = t1.wrapping_add(x4 & 1i64.wrapping_shl((x6 as i64) as u32).wrapping_sub(1i64));
	res = ((x5.wrapping_add(x4.wrapping_shr((x6 as i64) as u32)) as u64).wrapping_shl((x6 as u64) as u32) | (x7 as u64)) as i64;
	return res;
}

/// `sk_sign`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ef947b75eb11bf3(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	let t0: i32;
	if ((((x0) & (1u64))) == (0u64)) {
		t0 = 1i32;
	} else {
		t0 = -1i32;
	}
	res = t0;
	return res;
}

/// `work_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f1df5d194b99a0f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 64]; 16] {
	let mut x2_0: *const u8 = core::ptr::null();
	let [mut x3, mut x2_8, mut x2_12, mut x2_16, mut x2_20, mut x2_24, mut x2_28, mut x2_32, mut x2_36, mut x2_40, mut x2_44, mut x2_48, mut x2_52, mut x2_56, mut x2_60] = [Z1; 15];
	let mut live = k;
	let mut res: [[u8; 64]; 16] = [[0u8; 64]; 16];
	if !any(&live) { return res; }
	let t0 = i90a502af94061c4f(l, lid0, live, 560u32);
	x2_0 = x0.wrapping_add((t0 as u64) as usize);
	x2_8 = x1;
	let t1 = splat(64u32);
	let t2: R<1> = R([vaddq_u32(x1[0], t1[0])]);
	let t3 = splat(1u32);
	let t4: R<1> = R([vsubq_u32(t2[0], t3[0])]);
	x2_12 = R([vshlq_u32(t4[0], vdupq_n_s32(-6))]);
	x3 = t1;
	x2_16 = x3;
	let t5 = splat(4u32);
	let t6: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t7: R<1> = R([vaddq_u32(x3[0], t6[0])]);
	x3 = icf62698554079511(l, lid0, live, t7);
	x2_20 = x3;
	let t8: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t9: R<1> = R([vaddq_u32(x3[0], t8[0])]);
	x3 = icf62698554079511(l, lid0, live, t9);
	x2_24 = x3;
	let t10: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t11: R<1> = R([vaddq_u32(x3[0], t10[0])]);
	x3 = icf62698554079511(l, lid0, live, t11);
	x2_28 = x3;
	let t12: R<1> = R([vaddq_u32(x2_12[0], t3[0])]);
	let t13: R<1> = R([vmulq_u32(t5[0], t12[0])]);
	let t14: R<1> = R([vaddq_u32(x3[0], t13[0])]);
	x3 = icf62698554079511(l, lid0, live, t14);
	x2_32 = x3;
	let t15: R<1> = R([vaddq_u32(x2_12[0], t3[0])]);
	let t16: R<1> = R([vmulq_u32(t5[0], t15[0])]);
	let t17: R<1> = R([vaddq_u32(x3[0], t16[0])]);
	x3 = icf62698554079511(l, lid0, live, t17);
	x2_36 = x3;
	let t18: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t19: R<1> = R([vaddq_u32(x3[0], t18[0])]);
	x3 = icf62698554079511(l, lid0, live, t19);
	x2_40 = x3;
	let t20: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t21: R<1> = R([vaddq_u32(x3[0], t20[0])]);
	x3 = icf62698554079511(l, lid0, live, t21);
	x2_44 = x3;
	let t22: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t23: R<1> = R([vaddq_u32(x3[0], t22[0])]);
	x3 = icf62698554079511(l, lid0, live, t23);
	x2_48 = x3;
	let t24: R<1> = R([vaddq_u32(x1[0], t3[0])]);
	let t25: R<1> = R([vmulq_u32(t5[0], t24[0])]);
	let t26: R<1> = R([vaddq_u32(x3[0], t25[0])]);
	x3 = icf62698554079511(l, lid0, live, t26);
	x2_52 = x3;
	let t27: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t28: R<1> = R([vaddq_u32(x3[0], t27[0])]);
	x3 = icf62698554079511(l, lid0, live, t28);
	x2_56 = x3;
	let t29: R<1> = R([vaddq_u32(x1[0], t3[0])]);
	let t30: R<1> = R([vmulq_u32(t5[0], t29[0])]);
	let t31: R<1> = R([vaddq_u32(x3[0], t30[0])]);
	x3 = icf62698554079511(l, lid0, live, t31);
	x2_60 = x3;
	let mut t32 = [[0u8; 64]; 16];
	let t33 = core::mem::transmute::<R<1>, [u32; 16]>(x2_8);
	let t34 = core::mem::transmute::<R<1>, [u32; 16]>(x2_12);
	let t35 = core::mem::transmute::<R<1>, [u32; 16]>(x2_16);
	let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x2_20);
	let t37 = core::mem::transmute::<R<1>, [u32; 16]>(x2_24);
	let t38 = core::mem::transmute::<R<1>, [u32; 16]>(x2_28);
	let t39 = core::mem::transmute::<R<1>, [u32; 16]>(x2_32);
	let t40 = core::mem::transmute::<R<1>, [u32; 16]>(x2_36);
	let t41 = core::mem::transmute::<R<1>, [u32; 16]>(x2_40);
	let t42 = core::mem::transmute::<R<1>, [u32; 16]>(x2_44);
	let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x2_48);
	let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x2_52);
	let t45 = core::mem::transmute::<R<1>, [u32; 16]>(x2_56);
	let t46 = core::mem::transmute::<R<1>, [u32; 16]>(x2_60);
	for j in 0..16 { (t32[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0); (t32[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t33[j]); (t32[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t34[j]); (t32[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t35[j]); (t32[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t36[j]); (t32[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t37[j]); (t32[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t38[j]); (t32[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t39[j]); (t32[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t40[j]); (t32[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t41[j]); (t32[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t42[j]); (t32[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t43[j]); (t32[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t44[j]); (t32[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t45[j]); (t32[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t46[j]); }
	for j in 0..16 { { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `ic_data`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f64ced9b7cb9384(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = idbd574e8f70b9cd0(l, lid0, live, x0, 48u32, 8u32);
	res = x0.wrapping_add((t0 as u64) as usize);
	return res;
}

/// `fx_lo`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f7bdbe58f46332b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 88);
	let t3 = splat(8u32);
	let t4: R<1> = R([vmulq_u32(t3[0], x1[0])]);
	let t5 = splat(384u32);
	let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = t2 + cat_w(t7, Z1);
	res = lda_u32(t8, live);
	return res;
}

/// `text_ascii`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ff7f83863c5fd9d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = i5a8e63d4f8652547(l, lid0, live, x1.wrapping_add(x3), x2);
	x5 = x1;
	't0: loop {
		if !(x5 < x4) { break; }
		if (((((x0.wrapping_add(((x5) as u64) as usize) as *const u8).read_unaligned()) as u32)) >= (128u32)) {
			res = 4294967295u32;
			return res;
		}
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `k0_pass_count_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia055505550a71d0d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11 = [[0u8; 200]; 16];
	let mut x15 = [[0u8; 136]; 16];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: *const u8 = core::ptr::null();
	let mut x19: *const u8 = core::ptr::null();
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let [mut x12, mut x13, mut x14, mut x16] = [Z1; 4];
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
		let t11 = splat(4294967295u32);
		x13 = t11;
		let t12 = x11.as_mut_ptr() as *const u8;
		x14 = ic8d0e22a2c5c15e8(l, lid0, live, arg0, arg1, arg2, t0, t12, 0u32, &mut x12);
		let t13 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t13[j] != 0 { core::ptr::write_bytes(((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
		let t14 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t14[j] != 0 { core::ptr::write_bytes(((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t15 = Z1;
		let t16 = iota(0u32);
		let t17 = words1(t16);
		stj_u32(live, t15, |j| ((x15.as_mut_ptr() as *const u8) as *mut u8).add(t17[j] as usize * 136));
		let t18 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t18[j] != 0 { core::ptr::write_bytes(((x15.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t19 = words1(t16);
		stj_u32(live, t15, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t19[j] as usize * 136));
		let t20 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t20[j] != 0 { core::ptr::write_bytes(((x15.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
		let t21 = splat64(0u64);
		let t22 = words1(t16);
		stj_u64(live, t21, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t22[j] as usize * 136));
		let t23 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t24 = words1(t16);
		stj_u8(live, t23, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t24[j] as usize * 136));
		let t25 = splat(0i32 as u32);
		let t26 = words1(t16);
		stj_u32(live, t25, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t26[j] as usize * 136));
		let t27 = x11.as_mut_ptr() as *const u8;
		let t28 = x15.as_mut_ptr() as *const u8;
		x16 = i951112aea2a5a020(l, lid0, live, t27, 0u32, t28, 0u32, x14, &mut x13);
		x17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x18 = i57debe07090db760(l, lid0, live, arg0, arg2);
		x19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x20 = iedeb8262966b3b5c(l, lid0, live, x18);
		x21 = 0u32;
		loop {
			if !(x21 < 8u32) { break; }
			let t29 = ix_on(live, t16);
			let t30 = ld_u32((x15.as_mut_ptr() as *const u8).wrapping_add((x21 as u64).wrapping_mul(4u64) as usize) as *const u8, t29, 136);
			let t31 = ifaeaa7447b81b56f(l, lid0, live, x20);
			let t32: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(x21).wrapping_mul(4u32).wrapping_add(t31)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
			let t33 = words1(t32);
			stj_u32(live, t30, |j| (x17 as *mut u8).add(t33[j] as usize * 1));
			let t34 = x21;
			x21 = x21.wrapping_add(1u32);
		}
		let t35: R<1> = R([vcneq_u32(x16[0], t11[0])]);
		let t36: R<1> = R([vandq_u32(live[0], t35[0])]);
		{
			let t37: R<1>;
			let t38 = bits(&t36);
			if t38.count_ones() <= 2 {
				let mut t39 = [0u32; 16];
				let mut t40 = t38;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x20);
					t39[j] = t41;
				}
				t37 = core::mem::transmute::<[u32; 16], R<1>>(t39);
			} else {
				let t42 = ifaeaa7447b81b56f(l, lid0, t36, x20);
				t37 = splat(t42);
			}
			let t43: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
			let t44: R<1> = R([vaddq_u32(t37[0], t43[0])]);
			let t45 = words1(t44);
			stj_u32(t36, t11, |j| (x17 as *mut u8).add(t45[j] as usize * 1));
		}
	}
}

/// `merge_sketch_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia07175662836e525(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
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
		t4 = icc6aaa53443cdadb(l, lid0, live, t0.as_ptr());
	}
	res = t4;
	return res;
}

/// `wave_seed_seed_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia078b85ac9e58f21(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ida2fd85f5e9bcda1(l, lid0, live, t0, t1, t2, t3, (x2.wrapping_add(8usize) as *const u32).read_unaligned());
	return res;
}

/// `i128_lt`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia093cc804de6ba16(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 16);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t4, 88);
	let t6 = lt64s(t2, t5);
	let t7 = ix_on(live, t0);
	let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 16);
	let t9 = ix_on(live, t3);
	let t10 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t9, 88);
	let t11 = eq64(t8, t10);
	let t12 = ix_on(live, t0);
	let t13 = ld_u64(x0b as *const u8, t12, 16);
	let t14 = ix_on(live, t3);
	let t15 = ld_u64(x1b as *const u8, t14, 88);
	let t16 = lt64(t13, t15);
	let t17: R<1> = R([vandq_u32(t11[0], t16[0])]);
	res = R([vorrq_u32(t6[0], t17[0])]);
	return res;
}

/// `wave_head_scan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0be9a22b5dc95b2(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i83f656a06270983a(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i83f656a06270983a(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ch_derived`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1123f684fd932c7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x2 = 0u32;
	x3 = i7054678da36b5b17(l, lid0, live, a1, a0);
	let mut t0 = live;
	loop {
		let t1 = splat(if x2 < x3 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = i3d50bbc1402ec244(l, lid0, t0, a1, a0, x2);
		let t3: R<1> = R([vandq_u32(t0[0], t2[0])]);
		let mut t4: R<1> = t2;
		if any(&t3) {
			let t5 = iae91517f75f7df19(l, lid0, t3, a1, a0, x2, 2u32);
			let t6 = eq64(t5, x1);
			t4 = R([vbslq_u32(t3[0], t6[0], t4[0])]);
		}
		let t7: R<1> = R([vandq_u32(t0[0], t4[0])]);
		{
			let t8 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t7[0], t8[0], res[0])]);
			live = R([vbicq_u32(live[0], t7[0])]);
		}
		let t9: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t10 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `enc_row`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1382836287051cd(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t1, 184);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(176u64 as usize) as *const u8, t3, 184);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(84u64 as usize) as *const u8, t5, 184);
	let t7: R<1> = R([vaddq_u32(t6[0], x1[0])]);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(64u64 as usize) as *const u8, t8, 184);
	let t10: R<1> = R([vmulq_u32(t7[0], t9[0])]);
	let t11: R<1> = R([vaddq_u32(t10[0], x2[0])]);
	let t12 = splat(4u32);
	let t13: R<1> = R([vmulq_u32(t12[0], t11[0])]);
	let t14: R<1> = R([vaddq_u32(t4[0], t13[0])]);
	let t15: R<1> = R([t14[0]]);
	let t16 = t2 + cat_w(t15, Z1);
	let t17 = lda_u32(t16, live);
	let t18 = ix_on(live, t0);
	let t19 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(64u64 as usize) as *const u8, t18, 184);
	let mut t20x = [0u32; 16];
	let mut t20y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t20x.as_mut_ptr().add(16 * r), t17[r]); vst1q_u32(t20y.as_mut_ptr().add(16 * r), t19[r]); }
	for j in 0..16 { t20x[j] = (t20x[j] as u32).checked_rem(t20y[j] as u32).unwrap_or(0) as u32; }
	res = R([vld1q_u32(t20x.as_ptr().add(0))]);
	return res;
}

/// `room_of_room_of_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1948fcaf33b3391(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i85c291d689c0386b(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i85c291d689c0386b(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

