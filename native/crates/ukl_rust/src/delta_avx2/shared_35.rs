//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_lower`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6bc9b25de009842(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<1>) -> R<1> {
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
	let t0 = i3da385f39f390f6a(l, lid0, live, x0, x2);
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
		x5 = ie66e47c31f67939d(l, lid0, live, t5, t6, t7, t8);
		let t9 = splat(1u32);
		x6 = ie66e47c31f67939d(l, lid0, live, t5, t6, t7, t9);
		let t10 = splat(2u32);
		x7 = ie66e47c31f67939d(l, lid0, live, t5, t6, t7, t10);
		x8 = ibeac787906387e90(l, lid0, live, x0, x1, x5, x6);
		let t11: R<2>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 16];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 23u32);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t11 = core::mem::transmute::<[u32; 16], R<2>>(t13);
		} else {
			let t17 = i33c18fc931fb820f(l, lid0, live, x1, 23u32);
			t11 = splat64(t17 as u64);
		}
		x9 = t11;
		let t18: R<2>;
		let t19 = bits(&live);
		if t19.count_ones() <= 2 {
			let mut t20 = [0u32; 16];
			let mut t21 = t19;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 22u32);
				let t23: u64 = t22 as u64;
				t20[j] = t23 as u32;
				t20[8 + j] = (t23 >> 32) as u32;
			}
			t18 = core::mem::transmute::<[u32; 16], R<2>>(t20);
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
		x18 = i82b491fb608f662b(l, lid0, live, x0, x5, x6, 1i32 != 0, t25, t25);
		let mut t26 = live;
		loop {
			let t27: R<1> = R([vcneq_u32(x18[0], t1[0])]);
			t26 = R([vandq_u32(t26[0], t27[0])]);
			if !any(&t26) { break; }
			x16 = i28f2cc2fe7408237(l, lid0, t26, x0, x18);
			x17 = ia88efc4e3f2d8073(l, lid0, t26, x0, x18);
			x15 = 0i32 != 0;
			let t28 = splat(a2);
			let t29 = splat(4u32);
			let t30 = ie66e47c31f67939d(l, lid0, t26, t5, t28, x18, t29);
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
			x18 = i82b491fb608f662b(l, lid0, t39, x0, x5, x6, x15, x16, x17);
		}
		let t40: R<1> = R([vmvnq_u32(x8[0])]);
		let t41: R<1> = R([vaddq_u32(x14[0], t9[0])]);
		let t42 = splat(x3);
		let t43: R<1> = R([vceqq_u32(t42[0], t41[0])]);
		x19 = R([vandq_u32(t40[0], t43[0])]);
		let t44 = splat64(((-1i32) as i64) as u64);
		let t45 = splat64(((-1i32) as i64) as u64);
		x20 = i18566c200a6d8cbc(l, lid0, live, x0, x5, x6, t44, t45);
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
		let t57 = i07a616ea0f244515(l, lid0, live, x0, x5);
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
				x27 = i91b10acab468a758(l, lid0, t130, x0, x5, x6, t133, t134, t135);
				let t136: R<1> = R([vceqq_u32(x27[0], t1[0])]);
				let t137: R<1> = R([vandq_u32(t130[0], t136[0])]);
				{
					res = R([vbslq_u32(t137[0], t54[0], res[0])]);
					live = R([vbicq_u32(live[0], t137[0])]);
				}
				let t138: R<1> = R([vandq_u32(t130[0], live[0])]);
				if any(&t138) {
					let t139 = cat_w(lo(x27), Z1);
					x29 = ie25f985493d0c36f(l, lid0, t138, x0, x5, t139, &mut x28);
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
							let t149 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
							let t150 = core::mem::transmute::<R<1>, [u32; 8]>(x31);
							let t151 = core::mem::transmute::<R<2>, [u32; 16]>(x28);
							let mut t152 = [0u32; 8];
							let mut t153 = t148;
							while t153 != 0 {
								let j = t153.trailing_zeros() as usize;
								t153 &= t153 - 1;
								let t154 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t149[j], t150[j], ((t151[8 + j] as u64) << 32 | t151[j] as u64) as i64);
								t152[j] = t154;
							}
							t147 = core::mem::transmute::<[u32; 8], R<1>>(t152);
						} else {
							t147 = i942dc814623c258a(l, lid0, t146, x1, x4, x31, x28);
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
								let mut t165 = [0u32; 8];
								let mut t166 = t164;
								while t166 != 0 {
									let j = t166.trailing_zeros() as usize;
									t166 &= t166 - 1;
									let t167 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 0u32, 254u32, x26);
									t165[j] = t167;
								}
								t163 = core::mem::transmute::<[u32; 8], R<1>>(t165);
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
							let t232 = i5abdcebbbdbd28ef(l, lid0, t229, x0, x5, x6, t231);
							let t233 = idbaba508d0a403f6(l, lid0, t229, x0, x1, x4, x21, x5, x6, t232, x8, x19, x7);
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
								let t241 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
								let mut x13_j: u32 = t241[j];
								let t242 = core::mem::transmute::<R<2>, [u32; 16]>(x24);
								let mut x24_j: u64 = (t242[8 + j] as u64) << 32 | t242[j] as u64;
								let t243 = core::mem::transmute::<R<1>, [u32; 8]>(x34);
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
				x38 = i5abdcebbbdbd28ef(l, lid0, t211, x0, x5, x6, x34);
				x39 = i28f2cc2fe7408237(l, lid0, t211, x0, x38);
				x40 = ia88efc4e3f2d8073(l, lid0, t211, x0, x38);
				let t260 = splat(a2);
				x41 = ie66e47c31f67939d(l, lid0, t211, t5, t260, x38, t50);
				let t261 = splat(5u32);
				x42 = ie66e47c31f67939d(l, lid0, t211, t5, t260, x38, t261);
				x43 = i18566c200a6d8cbc(l, lid0, t211, x0, x5, x6, x39, x40);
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
					x49 = i91b10acab468a758(l, lid0, t277, x0, x5, x6, x39, x40, t280);
					let t281: R<1> = R([vceqq_u32(x49[0], t1[0])]);
					let t282: R<1> = R([vandq_u32(t277[0], t281[0])]);
					{
						res = R([vbslq_u32(t282[0], t54[0], res[0])]);
						live = R([vbicq_u32(live[0], t282[0])]);
					}
					let t283: R<1> = R([vandq_u32(t277[0], live[0])]);
					if any(&t283) {
						let t284 = cat_w(lo(x49), Z1);
						x51 = ie25f985493d0c36f(l, lid0, t283, x0, x5, t284, &mut x50);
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
									let t293 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let t294 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
									let t295 = core::mem::transmute::<R<2>, [u32; 16]>(x50);
									let mut t296 = [0u32; 8];
									let mut t297 = t292;
									while t297 != 0 {
										let j = t297.trailing_zeros() as usize;
										t297 &= t297 - 1;
										let t298 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t293[j], t294[j], ((t295[8 + j] as u64) << 32 | t295[j] as u64) as i64);
										t296[j] = t298;
									}
									t291 = core::mem::transmute::<[u32; 8], R<1>>(t296);
								} else {
									t291 = i942dc814623c258a(l, lid0, t289, x1, x4, x21, x50);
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
							let t315 = core::mem::transmute::<R<2>, [u32; 16]>(x42);
							let t316 = core::mem::transmute::<R<1>, [u32; 8]>(x43);
							let mut t317 = [0u32; 8];
							let mut t318 = t314;
							while t318 != 0 {
								let j = t318.trailing_zeros() as usize;
								t318 &= t318 - 1;
								let t319 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t315[8 + j] as u64) << 32 | t315[j] as u64) as i64, t316[j]);
								t317[j] = t319;
							}
							t313 = core::mem::transmute::<[u32; 8], R<1>>(t317);
						} else {
							t313 = i21085499b6ed55be(l, lid0, t312, x1, x42, x43);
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
								let mut t327 = [0u32; 16];
								let mut t328 = t326;
								while t328 != 0 {
									let j = t328.trailing_zeros() as usize;
									t328 &= t328 - 1;
									let t329 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x57));
									let t330: u64 = t329 as u64;
									t327[j] = t330 as u32;
									t327[8 + j] = (t330 >> 32) as u32;
								}
								t325 = core::mem::transmute::<[u32; 16], R<2>>(t327);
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
									let mut t337 = [0u32; 16];
									let mut t338 = t336;
									while t338 != 0 {
										let j = t338.trailing_zeros() as usize;
										t338 &= t338 - 1;
										let t339 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x57));
										let t340: u64 = t339 as u64;
										t337[j] = t340 as u32;
										t337[8 + j] = (t340 >> 32) as u32;
									}
									t335 = core::mem::transmute::<[u32; 16], R<2>>(t337);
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
										let t383 = i754acf1eb9c44677(l, lid0, t381, x0, x42);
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
									let t409 = core::mem::transmute::<R<1>, [u32; 8]>(x52);
									let mut t410 = [0u32; 8];
									let mut t411 = t408;
									while t411 != 0 {
										let j = t411.trailing_zeros() as usize;
										t411 &= t411 - 1;
										let t412 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t409[j]);
										t410[j] = t412;
									}
									t407 = core::mem::transmute::<[u32; 8], R<1>>(t410);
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
								x63 = i91b10acab468a758(l, lid0, t414, x0, x5, x6, x39, x40, x61);
								let t415: R<1> = R([vcneq_u32(x63[0], t1[0])]);
								let t416: R<1> = R([vandq_u32(t414[0], t415[0])]);
								let mut t417: R<1> = t415;
								if any(&t416) {
									let t418 = cat_w(lo(x63), Z1);
									let t419 = ie25f985493d0c36f(l, lid0, t416, x0, x5, t418, &mut x64);
									let t420: R<1> = R([vceqq_u32(t419[0], t9[0])]);
									t417 = R([vbslq_u32(t416[0], t420[0], t417[0])]);
								}
								let t421: R<1> = R([vandq_u32(t414[0], t417[0])]);
								if any(&t421) {
									let t422: R<1>;
									let t423 = bits(&t421);
									if t423.count_ones() <= 2 {
										let t424 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
										let t425 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
										let t426 = core::mem::transmute::<R<2>, [u32; 16]>(x64);
										let mut t427 = [0u32; 8];
										let mut t428 = t423;
										while t428 != 0 {
											let j = t428.trailing_zeros() as usize;
											t428 &= t428 - 1;
											let t429 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t424[j], t425[j], ((t426[8 + j] as u64) << 32 | t426[j] as u64) as i64);
											t427[j] = t429;
										}
										t422 = core::mem::transmute::<[u32; 8], R<1>>(t427);
									} else {
										t422 = i942dc814623c258a(l, lid0, t421, x1, x4, x21, x64);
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
											let t438 = core::mem::transmute::<R<1>, [u32; 8]>(x66);
											let mut t439 = [0u32; 8];
											let mut t440 = t437;
											while t440 != 0 {
												let j = t440.trailing_zeros() as usize;
												t440 &= t440 - 1;
												let t441 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t438[j]);
												t439[j] = t441;
											}
											t436 = core::mem::transmute::<[u32; 8], R<1>>(t439);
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
												let t448 = core::mem::transmute::<R<1>, [u32; 8]>(x66);
												let mut t449 = [0u32; 8];
												let mut t450 = t447;
												while t450 != 0 {
													let j = t450.trailing_zeros() as usize;
													t450 &= t450 - 1;
													let t451 = iacc2235152d60125(l, lid0, splat(u32::MAX), t448[j]);
													t449[j] = t451;
												}
												t446 = core::mem::transmute::<[u32; 8], R<1>>(t449);
											} else {
												t446 = i8befe95a94bef25a(l, lid0, t444, x66);
											}
											let t452: R<1>;
											let t453 = bits(&t444);
											if t453.count_ones() <= 2 {
												let t454 = core::mem::transmute::<R<1>, [u32; 8]>(x66);
												let mut t455 = [0u32; 8];
												let mut t456 = t453;
												while t456 != 0 {
													let j = t456.trailing_zeros() as usize;
													t456 &= t456 - 1;
													let t457 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t454[j]);
													t455[j] = t457;
												}
												t452 = core::mem::transmute::<[u32; 8], R<1>>(t455);
											} else {
												t452 = i417e6678c131dda1(l, lid0, t444, x66);
											}
											let t458: R<1>;
											let t459 = bits(&t444);
											if t459.count_ones() <= 2 {
												let t460 = core::mem::transmute::<R<1>, [u32; 8]>(t452);
												let mut t461 = [0u32; 8];
												let mut t462 = t459;
												while t462 != 0 {
													let j = t462.trailing_zeros() as usize;
													t462 &= t462 - 1;
													let t463 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t460[j]);
													t461[j] = t463;
												}
												t458 = core::mem::transmute::<[u32; 8], R<1>>(t461);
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
									let t470 = core::mem::transmute::<R<1>, [u32; 8]>(x62);
									let mut t471 = [0u32; 8];
									let mut t472 = t469;
									while t472 != 0 {
										let j = t472.trailing_zeros() as usize;
										t472 &= t472 - 1;
										let t473 = i7e6f951f51af87ab(l, lid0, splat(u32::MAX), t470[j]);
										t471[j] = t473;
									}
									t468 = core::mem::transmute::<[u32; 8], R<1>>(t471);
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
							x69 = i91b10acab468a758(l, lid0, t518, x0, x5, x6, x39, x40, t521);
							let t522 = cat_w(lo(x69), Z1);
							x71 = ie25f985493d0c36f(l, lid0, t518, x0, x5, t522, &mut x70);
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
									let t532 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let t533 = core::mem::transmute::<R<1>, [u32; 8]>(x73);
									let t534 = core::mem::transmute::<R<2>, [u32; 16]>(x70);
									let mut t535 = [0u32; 8];
									let mut t536 = t531;
									while t536 != 0 {
										let j = t536.trailing_zeros() as usize;
										t536 &= t536 - 1;
										let t537 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t532[j], t533[j], ((t534[8 + j] as u64) << 32 | t534[j] as u64) as i64);
										t535[j] = t537;
									}
									t530 = core::mem::transmute::<[u32; 8], R<1>>(t535);
								} else {
									t530 = i942dc814623c258a(l, lid0, t529, x1, x4, x73, x70);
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
												let mut t563 = [0u32; 8];
												let mut t564 = t562;
												while t564 != 0 {
													let j = t564.trailing_zeros() as usize;
													t564 &= t564 - 1;
													let t565 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
													t563[j] = t565;
												}
												t561 = core::mem::transmute::<[u32; 8], R<1>>(t563);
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
												let t575 = core::mem::transmute::<R<1>, [u32; 8]>(x60);
												let t576 = core::mem::transmute::<R<1>, [u32; 8]>(t569);
												let mut t577 = [0u32; 8];
												let mut t578 = t574;
												while t578 != 0 {
													let j = t578.trailing_zeros() as usize;
													t578 &= t578 - 1;
													let t579 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), t575[j], t576[j], x68);
													t577[j] = t579;
												}
												t573 = core::mem::transmute::<[u32; 8], R<1>>(t577);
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
						x77 = i91b10acab468a758(l, lid0, t693, x0, x5, x6, t696, t697, t698);
						let t699: R<1> = R([vceqq_u32(x77[0], t1[0])]);
						let t700: R<1> = R([vandq_u32(t693[0], t699[0])]);
						{
							res = R([vbslq_u32(t700[0], t54[0], res[0])]);
							live = R([vbicq_u32(live[0], t700[0])]);
						}
						let t701: R<1> = R([vandq_u32(t693[0], live[0])]);
						if any(&t701) {
							let t702 = cat_w(lo(x77), Z1);
							x79 = ie25f985493d0c36f(l, lid0, t701, x0, x5, t702, &mut x78);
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
									let t709 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let t710 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
									let t711 = core::mem::transmute::<R<2>, [u32; 16]>(x78);
									let mut t712 = [0u32; 8];
									let mut t713 = t708;
									while t713 != 0 {
										let j = t713.trailing_zeros() as usize;
										t713 &= t713 - 1;
										let t714 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t709[j], t710[j], ((t711[8 + j] as u64) << 32 | t711[j] as u64) as i64);
										t712[j] = t714;
									}
									t707 = core::mem::transmute::<[u32; 8], R<1>>(t712);
								} else {
									t707 = i942dc814623c258a(l, lid0, t706, x1, x4, x21, x78);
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

/// `atom_is`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6c85442021b11c9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: *const u8) -> R<1> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		t2 = R([vbslq_u32(t3[0], t0[0], t2[0])]);
	}
	if any(&t4) {
		let t5 = splat(1u32);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7: R<1>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<1>, [u32; 8]>(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i8eaea66ddcbc26ce(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			t7 = ifdd4ef724b8c941a(l, lid0, t4, x0, t6);
		}
		t2 = R([vbslq_u32(t4[0], t7[0], t2[0])]);
	}
	x4 = t2;
	x5 = ifdd4ef724b8c941a(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t13 = live;
	loop {
		let t14 = idc7d0578fbe271c7(l, lid0, t13, x2, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t13[0], t14[0], x8[0])]);
		let t15: R<1> = R([vcneq_u32(t14[0], t0[0])]);
		let t16 = splat(4294967295u32);
		let t17: R<1> = R([vcneq_u32(x8[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(t15[0], t17[0])]);
		t13 = R([vandq_u32(t13[0], t18[0])]);
		if !any(&t13) { break; }
		x9 = 0u32;
		let mut t19 = t13;
		loop {
			let t20 = splat(x9);
			let t21: R<1> = R([vcltq_u32(t20[0], x8[0])]);
			t19 = R([vandq_u32(t19[0], t21[0])]);
			if !any(&t19) { break; }
			let t22: R<1> = R([vcgeq_u32(x4[0], x5[0])]);
			let t23 = splat(x3);
			let t24: R<1> = R([vaddq_u32(t23[0], x4[0])]);
			let t25 = ix_on(t19, t24);
			let t26 = ld_u8(a1 as *const u8, t25, 1);
			let t27: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
			let t28 = splat(255u32);
			let t29: R<1> = R([vandq_u32(t27[0], t28[0])]);
			let t30: R<1> = R([vcneq_u32(t26[0], t29[0])]);
			let t31: R<1> = R([vorrq_u32(t22[0], t30[0])]);
			let t32: R<1> = R([vandq_u32(t31[0], t19[0])]);
			if any(&t32) {
				let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t19[0], t33[0], res[0])]);
				live = R([vbicq_u32(live[0], t19[0])]);
			}
			let t34: R<1> = R([vandq_u32(t19[0], live[0])]);
			let t35 = x9;
			x9 = x9.wrapping_add(1u32);
			let t36 = x4;
			x4 = R([vsubq_u32(x4[0], t34[0])]);
			t19 = R([vandq_u32(t19[0], live[0])]);
		}
		t13 = R([vandq_u32(t13[0], live[0])]);
	}
	if any(&live) {
		let t37: R<1> = R([vceqq_u32(x8[0], t0[0])]);
		let t38: R<1> = R([vceqq_u32(x4[0], x5[0])]);
		let t39: R<1> = R([vandq_u32(t37[0], t38[0])]);
		res = R([vbslq_u32(live[0], t39[0], res[0])]);
		return res;
	}
	res
}

/// `wv_xbound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic711d17f4b3a8f6d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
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
	x2 = id5731f759ce68c43(l, lid0, live, t2, t5);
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
				let t19 = core::mem::transmute::<R<2>, [u32; 16]>(t16);
				let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t21 = [0u32; 8];
				let mut t22 = t18;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t24 = icdb8a3469405e6fc(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t23, t20[j]);
					t21[j] = t24;
				}
				t17 = core::mem::transmute::<[u32; 8], R<1>>(t21);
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
					let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t30 = [0u32; 8];
					let mut t31 = t28;
					while t31 != 0 {
						let j = t31.trailing_zeros() as usize;
						t31 &= t31 - 1;
						let t32: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t33 = i652e6620f433241a(l, lid0, splat(u32::MAX), t32, t29[j]);
						t30[j] = t33;
					}
					t27 = core::mem::transmute::<[u32; 8], R<1>>(t30);
				} else {
					t27 = i9f7bdbe58f46332b(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
				}
				x5 = t27;
				let t34: R<1>;
				let t35 = bits(&t26);
				if t35.count_ones() <= 2 {
					let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t37 = [0u32; 8];
					let mut t38 = t35;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t40 = i3e0b48153e3edc2e(l, lid0, splat(u32::MAX), t39, t36[j]);
						t37[j] = t40;
					}
					t34 = core::mem::transmute::<[u32; 8], R<1>>(t37);
				} else {
					t34 = i96b5d874534095ab(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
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
					let mut t50 = [0u32; 8];
					let mut t51 = t49;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t53 = ic95fc8ed205069ce(l, lid0, splat(u32::MAX), t52);
						t50[j] = if t53 { u32::MAX } else { 0 };
					}
					t48 = core::mem::transmute::<[u32; 8], R<1>>(t50);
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
				let t66 = core::mem::transmute::<R<2>, [u32; 16]>(t61);
				let t67 = core::mem::transmute::<R<1>, [u32; 8]>(t63);
				let mut t68 = [0u32; 8];
				let mut t69 = t65;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, t67[j], 2u32);
					t68[j] = t70;
				}
				t64 = core::mem::transmute::<[u32; 8], R<1>>(t68);
			} else {
				t64 = i5eb6b67aede8ef98(l, lid0, t57, t61, t63, t12);
			}
			let t71: R<1> = R([t64[0]]);
			let t72 = t59 + cat_w(t71, Z1);
			let t73 = lda_u32(t72, t57);
			let t74: R<1>;
			let t75 = bits(&t57);
			if t75.count_ones() <= 2 {
				let t76 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let t77 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let t78 = core::mem::transmute::<R<1>, [u32; 8]>(t73);
				let mut t79 = [0u32; 8];
				let mut t80 = t75;
				while t80 != 0 {
					let j = t80.trailing_zeros() as usize;
					t80 &= t80 - 1;
					let t81 = ic539ad46c1a64814(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t76[j], t77[j], t78[j] as i32);
					t79[j] = t81;
				}
				t74 = core::mem::transmute::<[u32; 8], R<1>>(t79);
			} else {
				t74 = i5b54aea518ae52a9(l, lid0, t57, x0b, x0i, x2, x3, t73);
			}
			x7 = t74;
			let t82 = ix_on(t57, t0);
			let t83 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t82, 88);
			let t84: R<1>;
			let t85 = bits(&t57);
			if t85.count_ones() <= 2 {
				let t86 = core::mem::transmute::<R<2>, [u32; 16]>(t83);
				let t87 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t88 = [0u32; 8];
				let mut t89 = t85;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t91 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, t90, t87[j]);
					t88[j] = t91;
				}
				t84 = core::mem::transmute::<[u32; 8], R<1>>(t88);
			} else {
				t84 = i43f6c8d4c7fa56ef(l, lid0, t57, t83, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x8 = t84;
			let t92: R<1> = R([vcneq_u32(x8[0], t8[0])]);
			let mut t93 = Z1;
			let t94: R<1> = R([vandq_u32(t57[0], t92[0])]);
			let t95: R<1> = R([vbicq_u32(t57[0], t92[0])]);
			if any(&t94) {
				let t96 = idd55a18eb8e9c032(l, lid0, t94, x0b, x0i, x1, x8);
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
						let t109 = core::mem::transmute::<R<2>, [u32; 16]>(t106);
						let t110 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t111 = [0u32; 8];
						let mut t112 = t108;
						while t112 != 0 {
							let j = t112.trailing_zeros() as usize;
							t112 &= t112 - 1;
							let t113 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t109[8 + j] as u64) << 32 | t109[j] as u64) as usize as *const u8, t110[j], 2u32);
							t111[j] = t113;
						}
						t107 = core::mem::transmute::<[u32; 8], R<1>>(t111);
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
					let t118 = i38d8658a55506545(l, lid0, t117, x0b, x0i, x1, x2, x7);
					let t119 = i6f0a706f700b1f04(l, lid0, t117, t118.as_ptr() as *const u8, 0u32);
					let t120: R<1> = R([vaddq_u32(t119[0], x9[0])]);
					res = R([vbslq_u32(t117[0], t120[0], res[0])]);
					live = R([vbicq_u32(live[0], t117[0])]);
				}
			}
		}
		if any(&live) {
			let t121 = ix_on(live, t0);
			let t122 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t121, 88);
			let t123: R<1>;
			let t124 = bits(&live);
			if t124.count_ones() <= 2 {
				let t125 = core::mem::transmute::<R<2>, [u32; 16]>(t122);
				let t126 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t127 = [0u32; 8];
				let mut t128 = t124;
				while t128 != 0 {
					let j = t128.trailing_zeros() as usize;
					t128 &= t128 - 1;
					let t129 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t125[8 + j] as u64) << 32 | t125[j] as u64) as usize as *const u8, t126[j], 2u32);
					t127[j] = t129;
				}
				t123 = core::mem::transmute::<[u32; 8], R<1>>(t127);
			} else {
				t123 = i5fc9e3d704c246fd(l, lid0, live, t122, x2, 2u32);
			}
			x11 = t123;
			let t130 = ix_on(live, t0);
			let t131 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t130, 88);
			let t132: R<1>;
			let t133 = bits(&live);
			if t133.count_ones() <= 2 {
				let t134 = core::mem::transmute::<R<2>, [u32; 16]>(t131);
				let t135 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t136 = [0u32; 8];
				let mut t137 = t133;
				while t137 != 0 {
					let j = t137.trailing_zeros() as usize;
					t137 &= t137 - 1;
					let t138 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t134[8 + j] as u64) << 32 | t134[j] as u64) as usize as *const u8, t135[j], 3u32);
					t136[j] = t138;
				}
				t132 = core::mem::transmute::<[u32; 8], R<1>>(t136);
			} else {
				t132 = i5fc9e3d704c246fd(l, lid0, live, t131, x2, 3u32);
			}
			x12 = t132;
			let t139 = ix_on(live, t0);
			let t140 = ld_u64(x0b as *const u8, t139, 88);
			let t141: R<1>;
			let t142 = bits(&live);
			if t142.count_ones() <= 2 {
				let t143 = core::mem::transmute::<R<2>, [u32; 16]>(t140);
				let t144 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
				let mut t145 = [0u32; 8];
				let mut t146 = t142;
				while t146 != 0 {
					let j = t146.trailing_zeros() as usize;
					t146 &= t146 - 1;
					let t147 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t143[8 + j] as u64) << 32 | t143[j] as u64) as usize as *const u8, t144[j]);
					t145[j] = vgetq_lane_u32::<0>(t147[0]);
				}
				t141 = core::mem::transmute::<[u32; 8], R<1>>(t145);
			} else {
				t141 = ia931b8b27c609d86(l, lid0, live, t140, x11);
			}
			x13 = t141;
			let t148 = ix_on(live, t0);
			let t149 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t148, 88);
			let t150: R<1>;
			let t151 = bits(&live);
			if t151.count_ones() <= 2 {
				let t152 = core::mem::transmute::<R<2>, [u32; 16]>(t149);
				let t153 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t154 = [0u32; 8];
				let mut t155 = t151;
				while t155 != 0 {
					let j = t155.trailing_zeros() as usize;
					t155 &= t155 - 1;
					let t156 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t152[8 + j] as u64) << 32 | t152[j] as u64) as usize as *const u8, t153[j]);
					t154[j] = if t156 { u32::MAX } else { 0 };
				}
				t150 = core::mem::transmute::<[u32; 8], R<1>>(t154);
			} else {
				t150 = i9b718872bf565273(l, lid0, live, t149, x1);
			}
			let mut t157 = Z1;
			let t158: R<1> = R([vandq_u32(live[0], t150[0])]);
			let t159: R<1> = R([vbicq_u32(live[0], t150[0])]);
			{
				let t160 = splat((-1i32) as u32);
				t157 = R([vbslq_u32(t158[0], t160[0], t157[0])]);
			}
			{
				let t161 = splat(1i32 as u32);
				t157 = R([vbslq_u32(t159[0], t161[0], t157[0])]);
			}
			x14 = t157;
			let t162: R<1>;
			let t163 = bits(&live);
			if t163.count_ones() <= 2 {
				let mut t164 = [0u32; 8];
				let mut t165 = t163;
				while t165 != 0 {
					let j = t165.trailing_zeros() as usize;
					t165 &= t165 - 1;
					let t166 = i2f3ce20c262c4bff(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)));
					t164[j] = vgetq_lane_u32::<0>(t166[0]);
				}
				t162 = core::mem::transmute::<[u32; 8], R<1>>(t164);
			} else {
				t162 = i86dfb1cfb598a9c2(l, lid0, live, x0b, x0i);
			}
			x15 = t162;
			let t167: R<1>;
			let t168 = bits(&live);
			if t168.count_ones() <= 2 {
				let t169 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
				let t170 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
				let mut t171 = [0u32; 8];
				let mut t172 = t168;
				while t172 != 0 {
					let j = t172.trailing_zeros() as usize;
					t172 &= t172 - 1;
					let t173: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t174 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t173, t169[j] as i32, t170[j] != 0);
					t171[j] = if t174 { u32::MAX } else { 0 };
				}
				t167 = core::mem::transmute::<[u32; 8], R<1>>(t171);
			} else {
				t167 = i88ad238efce0cfa7(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x14, x15);
			}
			x16 = t167;
			let t175: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x14[0])))]);
			let t176: R<1>;
			let t177 = bits(&live);
			if t177.count_ones() <= 2 {
				let t178 = core::mem::transmute::<R<1>, [u32; 8]>(t175);
				let t179 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
				let mut t180 = [0u32; 8];
				let mut t181 = t177;
				while t181 != 0 {
					let j = t181.trailing_zeros() as usize;
					t181 &= t181 - 1;
					let t182: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t183 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t182, t178[j] as i32, t179[j] != 0);
					t180[j] = if t183 { u32::MAX } else { 0 };
				}
				t176 = core::mem::transmute::<[u32; 8], R<1>>(t180);
			} else {
				t176 = i88ad238efce0cfa7(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t175, x15);
			}
			x17 = t176;
			let t184: R<1> = R([vceqq_u32(x12[0], t8[0])]);
			let t185: R<1> = R([vandq_u32(live[0], t184[0])]);
			if any(&t185) {
				let t186: R<1> = R([vceqq_u32(x11[0], t8[0])]);
				let t187: R<1> = R([vmvnq_u32(x17[0])]);
				let t188: R<1> = R([vorrq_u32(t186[0], t187[0])]);
				let t189: R<1> = R([vandq_u32(t185[0], t188[0])]);
				{
					let t190 = Z1;
					res = R([vbslq_u32(t189[0], t190[0], res[0])]);
					live = R([vbicq_u32(live[0], t189[0])]);
				}
				let t191: R<1> = R([vandq_u32(t185[0], live[0])]);
				if any(&t191) {
					let t192 = ix_on(t191, t0);
					let t193 = ld_u64(x0b as *const u8, t192, 88);
					let t194 = ib2b2d3ebf762a722(l, lid0, t191, t193, x11);
					let t195 = i6f0a706f700b1f04(l, lid0, t191, t194.as_ptr() as *const u8, 0u32);
					res = R([vbslq_u32(t191[0], t195[0], res[0])]);
					live = R([vbicq_u32(live[0], t191[0])]);
				}
			}
			if any(&live) {
				let mut t196 = Z1;
				let t197: R<1> = R([vandq_u32(live[0], x16[0])]);
				let t198: R<1> = R([vbicq_u32(live[0], x16[0])]);
				if any(&t197) {
					let t199 = ix_on(t197, t0);
					let t200 = ld_u64(x0b as *const u8, t199, 88);
					let t201: R<1>;
					let t202 = bits(&t197);
					if t202.count_ones() <= 2 {
						let t203 = core::mem::transmute::<R<2>, [u32; 16]>(t200);
						let t204 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
						let mut t205 = [0u32; 8];
						let mut t206 = t202;
						while t206 != 0 {
							let j = t206.trailing_zeros() as usize;
							t206 &= t206 - 1;
							let t207 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t203[8 + j] as u64) << 32 | t203[j] as u64) as usize as *const u8, t204[j]);
							t205[j] = vgetq_lane_u32::<0>(t207[0]);
						}
						t201 = core::mem::transmute::<[u32; 8], R<1>>(t205);
					} else {
						t201 = ia931b8b27c609d86(l, lid0, t197, t200, x12);
					}
					let t208: R<1> = R([vsubq_u32(t201[0], x13[0])]);
					t196 = R([vbslq_u32(t197[0], t208[0], t196[0])]);
				}
				{
					let t209 = Z1;
					t196 = R([vbslq_u32(t198[0], t209[0], t196[0])]);
				}
				x19 = t196;
				let t210: R<1> = R([vceqq_u32(x11[0], t8[0])]);
				let t211: R<1> = R([vmvnq_u32(x17[0])]);
				let t212: R<1> = R([vorrq_u32(t210[0], t211[0])]);
				let t213: R<1> = R([vandq_u32(live[0], t212[0])]);
				{
					res = R([vbslq_u32(t213[0], x19[0], res[0])]);
					live = R([vbicq_u32(live[0], t213[0])]);
				}
				if any(&live) {
					x20 = x12;
					let mut t214 = live;
					loop {
						let t215: R<1> = R([vcneq_u32(x20[0], t8[0])]);
						let t216: R<1> = R([vcneq_u32(x20[0], x11[0])]);
						let t217: R<1> = R([vandq_u32(t215[0], t216[0])]);
						t214 = R([vandq_u32(t214[0], t217[0])]);
						if !any(&t214) { break; }
						let t218 = ix_on(t214, t0);
						let t219 = ld_u64(x0b as *const u8, t218, 88);
						let t220 = i8606449c724b172b(l, lid0, t214, t219, x20);
						let t221 = iota(0u32);
						let t222 = ix_on(t214, t221);
						let t223 = ld_u32((t220.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t222, 80);
						x20 = R([vbslq_u32(t214[0], t223[0], x20[0])]);
					}
					let t224: R<1> = R([vcneq_u32(x20[0], x11[0])]);
					let t225: R<1> = R([vandq_u32(live[0], t224[0])]);
					{
						let t226: R<1> = R([vaddq_u32(x19[0], x13[0])]);
						res = R([vbslq_u32(t225[0], t226[0], res[0])]);
						live = R([vbicq_u32(live[0], t225[0])]);
					}
					if any(&live) {
						x20 = x12;
						let mut t227 = live;
						loop {
							let t228: R<1> = R([vcneq_u32(x20[0], x11[0])]);
							t227 = R([vandq_u32(t227[0], t228[0])]);
							if !any(&t227) { break; }
							let t229 = ix_on(t227, t0);
							let t230 = ld_u64(x0b as *const u8, t229, 88);
							let t231 = i8606449c724b172b(l, lid0, t227, t230, x20);
							let t232: R<1>;
							let t233 = bits(&t227);
							if t233.count_ones() <= 2 {
								let mut t234 = [0u32; 8];
								let mut t235 = t233;
								while t235 != 0 {
									let j = t235.trailing_zeros() as usize;
									t235 &= t235 - 1;
									let t236: *const u8 = ((t231.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
									let t237 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t236);
									t234[j] = t237;
								}
								t232 = core::mem::transmute::<[u32; 8], R<1>>(t234);
							} else {
								t232 = i54e2521cc0e44927(l, lid0, t227, t231.as_ptr() as *const u8, 0u32);
							}
							let t238: R<1> = R([vaddq_u32(x19[0], t232[0])]);
							x19 = R([vbslq_u32(t227[0], t238[0], x19[0])]);
							let t239 = iota(0u32);
							let t240 = ix_on(t227, t239);
							x20 = ld_u32((t231.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t240, 80);
							let t241: R<1> = R([vandq_u32(t227[0], live[0])]);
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

/// `xctx`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic71b905d35ba6aeb(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8) -> [[u8; 112]; 8] {
	let mut x3 = [[0u8; 112]; 8];
	let mut live = k;
	let mut res: [[u8; 112]; 8] = [[0u8; 112]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 104);
	let t3 = iota(0u32);
	let t4 = words1(t3);
	stj_u64(live, t2, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t4[j] as usize * 112));
	let t5 = splat64(x2 as usize as u64);
	let t6 = words1(t3);
	stj_u64(live, t5, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t6[j] as usize * 112));
	let t7 = ix_on(live, t0);
	let t8 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t7, 104);
	let t9 = words1(t3);
	stj_u32(live, t8, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t9[j] as usize * 112));
	let t10 = iota(x1i);
	let t11 = ix_on(live, t10);
	let t12 = ld_u32(x1b.wrapping_add(220u64 as usize) as *const u8, t11, 304);
	let t13 = words1(t3);
	stj_u32(live, t12, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(20u64 as usize) as *mut u8).add(t13[j] as usize * 112));
	let t14 = ix_on(live, t10);
	let t15 = ld_u32(x1b.wrapping_add(228u64 as usize) as *const u8, t14, 304);
	let t16 = splat(1u32);
	let t17: R<1> = R([vsubq_u32(t15[0], t16[0])]);
	let t18 = words1(t3);
	stj_u32(live, t17, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t18[j] as usize * 112));
	let t19 = ix_on(live, t10);
	let t20 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t19, 304);
	let t21 = words1(t3);
	stj_u32(live, t20, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *mut u8).add(t21[j] as usize * 112));
	let t22 = ix_on(live, t10);
	let t23 = ld_u32(x1b as *const u8, t22, 304);
	let t24 = words1(t3);
	stj_u32(live, t23, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t24[j] as usize * 112));
	let t25 = ix_on(live, t10);
	let t26 = ld_u32(x1b.wrapping_add(216u64 as usize) as *const u8, t25, 304);
	let t27 = splat(112u32);
	let t28: R<1> = R([vaddq_u32(t26[0], t27[0])]);
	let t29 = splat64(x2 as usize as u64);
	let t30 = i9b1c3f4b861184ea(l, lid0, live, t29, t28, 8u32);
	let t31 = words1(t3);
	stj_u32(live, t30, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as *mut u8).add(t31[j] as usize * 112));
	let t32 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t32[j] != 0 { core::ptr::copy((x1b.wrapping_add(232u64 as usize) as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(304)), ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *mut u8, 72); } }
	for j in 0..8 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *const [u8; 112]).read_unaligned(); } }
	return res;
}

/// `parts_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7474d6b40a5db1b(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> i64 {
	let mut live = splat(u32::MAX);
	let mut res: i64 = 0;
	res = (x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *const i64).read_unaligned();
	return res;
}

/// `ch_view_arity`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic77ae4622f2e0427(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (0u32)) {
		t0 = 5u32;
	} else {
		let mut t1: bool = x0 == 2u32;
		if !t1 {
			t1 = x0 == 3u32;
		}
		let t2: u32;
		if t1 {
			t2 = 4u32;
		} else {
			t2 = 3u32;
		}
		t0 = t2;
	}
	res = t0;
	return res;
}

/// `src_diff`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7957dd0db293cb5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4_44, mut x4_64] = [Z1; 4];
	let mut x4_0 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i831f1dd950df02ec(l, lid0, live, a0, x1);
		res = splat(t0 as u32);
		return res;
	}
	let t1 = splat(x1);
	let t2 = ie513e820767d760f(l, lid0, live, x0, t1, &mut x2, &mut x3);
	let t3 = iota(0u32);
	let t4 = ix_on(live, t3);
	x4_0 = ld_u64((t2.as_ptr() as *const u8) as *const u8, t4, 80);
	let t5 = addrs_w(x4_0, live);
	let t6 = ix_on(live, t3);
	x4_44 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(44) as *const u8, t6, 80);
	let t7 = ix_on(live, t3);
	let t8 = ld_u8((t2.as_ptr() as *const u8).wrapping_add(64) as *const u8, t7, 80);
	x4_64 = R([vtstq_u32(t8[0], t8[0])]);
	let mut t9 = Z1;
	let t10: R<1> = R([vandq_u32(live[0], x3[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], x3[0])]);
	{
		let t12 = splat((-1i32) as u32);
		t9 = R([vbslq_u32(t10[0], t12[0], t9[0])]);
	}
	if any(&t11) {
		let mut t13 = Z1;
		let t14: R<1> = R([vandq_u32(t11[0], x4_64[0])]);
		let t15: R<1> = R([vbicq_u32(t11[0], x4_64[0])]);
		if any(&t14) {
			let t16: R<1> = R([vsubq_u32(x2[0], x4_44[0])]);
			let t17: R<1>;
			let t18 = bits(&t14);
			if t18.count_ones() <= 2 {
				let t19 = core::mem::transmute::<R<2>, [u32; 16]>(x4_0);
				let t20 = core::mem::transmute::<R<1>, [u32; 8]>(t16);
				let mut t21 = [0u32; 8];
				let mut t22 = t18;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t20[j]);
					t21[j] = t23 as u32;
				}
				t17 = core::mem::transmute::<[u32; 8], R<1>>(t21);
			} else {
				t17 = i1c16358baa90b734(l, lid0, t14, x4_0, t16);
			}
			t13 = R([vbslq_u32(t14[0], t17[0], t13[0])]);
		}
		{
			let t24 = splat(1i32 as u32);
			t13 = R([vbslq_u32(t15[0], t24[0], t13[0])]);
		}
		t9 = R([vbslq_u32(t11[0], t13[0], t9[0])]);
	}
	res = t9;
	return res;
}

/// `rel_continue_far`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7a97ec65ebd02c0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32, x3: u32, x4: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2 = splat(x4);
	let t3 = words1(t1);
	stj_u32(live, t2, |j| (x0 as *mut u8).add(t3[j] as usize * 1));
	let t4 = splat(208u32);
	let t5: R<1> = R([vaddq_u32(x1[0], t4[0])]);
	let t6 = splat(x2);
	let t7 = words1(t5);
	stj_u32(live, t6, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
	let t8 = splat(144u32);
	let t9: R<1> = R([vaddq_u32(x1[0], t8[0])]);
	let t10 = splat64((x3 as i64) as u64);
	let t11 = words1(t9);
	stj_u64(live, t10, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
	let t12 = splat(4u32);
	let t13: R<1> = R([vaddq_u32(x1[0], t12[0])]);
	let t14 = ix_on(live, t13);
	let t15 = ld_u32(x0 as *const u8, t14, 1);
	let t16 = splat(82u32);
	let t17: R<1> = R([vorrq_u32(t15[0], t16[0])]);
	let t18 = words1(t13);
	stj_u32(live, t17, |j| (x0 as *mut u8).add(t18[j] as usize * 1));
}

/// `drop_parts_drop_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7b9d6ba740827b6(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `consolidate_stats_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7c327144948ab2e(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i56dd51b4131eaad8(l, lid0, live, t0.as_ptr(), x8);
		t4 = i98854e79d964f87d(l, lid0, live, t5.as_ptr());
	}
	res = t4;
	return res;
}

/// `wave_seed_seed_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7c3505ac0219cb7(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let [mut x16, mut x17, mut x18, mut x19] = [Z1; 4];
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
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		x15 = i50f14941f585e4f8(l, lid0, live, x13);
		let t11 = splat64(x13 as usize as u64);
		let t12 = Z1;
		x16 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		x18 = t12;
		x19 = t12;
		if ((x14) == (0u32)) {
			x20 = (x11.wrapping_add(500usize) as *const u32).read_unaligned();
			let t13 = splat(x20);
			let mut t14x = [0u32; 8];
			let mut t14y = [0u32; 8];
			for r in 0..1 { vst1q_u32(t14x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t14y.as_mut_ptr().add(8 * r), t13[r]); }
			for j in 0..8 { t14x[j] = (t14x[j] as u32).checked_rem(t14y[j] as u32).unwrap_or(0) as u32; }
			let t15: R<1> = R([vld1q_u32(t14x.as_ptr().add(0))]);
			x17 = i18020c1d9e92c5db(l, lid0, live, x11, 500u32, t15);
			let t16 = splat(x20);
			let mut t17x = [0u32; 8];
			let mut t17y = [0u32; 8];
			for r in 0..1 { vst1q_u32(t17x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t17y.as_mut_ptr().add(8 * r), t16[r]); }
			for j in 0..8 { t17x[j] = (t17x[j] as u32).checked_div(t17y[j] as u32).unwrap_or(0) as u32; }
			x18 = R([vld1q_u32(t17x.as_ptr().add(0))]);
		} else {
			if ((x14) == (1u32)) {
				x17 = i18020c1d9e92c5db(l, lid0, live, x11, 512u32, t0);
			} else {
				if ((x14) == (2u32)) {
					let t18 = iaa542842cbbedec1(l, lid0, live, x11, x12);
					let t19 = iota(x10.wrapping_add(t18));
					x17 = i18020c1d9e92c5db(l, lid0, live, x11, 520u32, t19);
				} else {
					x21 = (x11.wrapping_add(528usize) as *const u32).read_unaligned();
					let t20 = splat(x21);
					let mut t21x = [0u32; 8];
					let mut t21y = [0u32; 8];
					for r in 0..1 { vst1q_u32(t21x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t21y.as_mut_ptr().add(8 * r), t20[r]); }
					for j in 0..8 { t21x[j] = (t21x[j] as u32).checked_rem(t21y[j] as u32).unwrap_or(0) as u32; }
					let t22: R<1> = R([vld1q_u32(t21x.as_ptr().add(0))]);
					x17 = i18020c1d9e92c5db(l, lid0, live, x11, 528u32, t22);
					let t23: R<1>;
					if (((x12.wrapping_add(352usize) as *const u32).read_unaligned()) != (0u32)) {
						let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t25 = splat(x21);
						let mut t26x = [0u32; 8];
						let mut t26y = [0u32; 8];
						for r in 0..1 { vst1q_u32(t26x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t26y.as_mut_ptr().add(8 * r), t25[r]); }
						for j in 0..8 { t26x[j] = (t26x[j] as u32).checked_div(t26y[j] as u32).unwrap_or(0) as u32; }
						let t27: R<1> = R([vld1q_u32(t26x.as_ptr().add(0))]);
						let t28 = splat(4u32);
						let t29: R<1> = R([vmulq_u32(t28[0], t27[0])]);
						let t30 = splat(384u32);
						let t31: R<1> = R([vaddq_u32(t30[0], t29[0])]);
						let t32 = ix_on(live, t31);
						t23 = ld_u32(t24 as *const u8, t32, 1);
					} else {
						let t33 = splat(x21);
						let mut t34x = [0u32; 8];
						let mut t34y = [0u32; 8];
						for r in 0..1 { vst1q_u32(t34x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t34y.as_mut_ptr().add(8 * r), t33[r]); }
						for j in 0..8 { t34x[j] = (t34x[j] as u32).checked_div(t34y[j] as u32).unwrap_or(0) as u32; }
						t23 = R([vld1q_u32(t34x.as_ptr().add(0))]);
					}
					x18 = t23;
					let t35 = splat(8u32);
					let t36: R<1> = R([vmulq_u32(t35[0], x18[0])]);
					let t37 = splat(1u32);
					let t38: R<1> = R([vaddq_u32(t36[0], t37[0])]);
					let t39 = splat(4u32);
					let t40: R<1> = R([vmulq_u32(t39[0], t38[0])]);
					let t41 = splat(448u32);
					let t42: R<1> = R([vaddq_u32(t41[0], t40[0])]);
					let t43 = ix_on(live, t42);
					x19 = ld_u32(x12 as *const u8, t43, 1);
				}
			}
		}
		x22 = 0u32;
		loop {
			if !(x22 < x15) { break; }
			let t44 = splat(4u32.wrapping_mul(x22));
			let t45: R<1> = R([vaddq_u32(x16[0], t44[0])]);
			let t46 = words1(t45);
			stj_u32(live, t12, |j| (x13 as *mut u8).add(t46[j] as usize * 1));
			let t47 = x22;
			x22 = x22.wrapping_add(1u32);
		}
		let t48: R<1> = R([vaddq_u32(x16[0], t12[0])]);
		let t49 = words1(t48);
		stj_u32(live, x17, |j| (x13 as *mut u8).add(t49[j] as usize * 1));
		let t50 = splat(4u32);
		let t51: R<1> = R([vaddq_u32(x16[0], t50[0])]);
		let t52 = words1(t51);
		stj_u32(live, x18, |j| (x13 as *mut u8).add(t52[j] as usize * 1));
		let t53 = splat(8u32);
		let t54: R<1> = R([vaddq_u32(x16[0], t53[0])]);
		let t55 = splat(1u32);
		let t56 = words1(t54);
		stj_u32(live, t55, |j| (x13 as *mut u8).add(t56[j] as usize * 1));
		if ((x15) > (4u32)) {
			let t57 = splat(16u32);
			let t58: R<1> = R([vaddq_u32(x16[0], t57[0])]);
			let t59 = words1(t58);
			stj_u32(live, x19, |j| (x13 as *mut u8).add(t59[j] as usize * 1));
		}
	}
}

/// `probe_cmp_at`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic819e417fc938f07(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = x0 + splat64(16u64);
	let t1 = idc55d78fa496ca83(l, lid0, live, x0, x1);
	res = i5c44b52a63abc7a4(l, lid0, live, x0, t0, t1, x2);
	return res;
}

/// `st_op`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic848a1b9e59e9e96(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `member_kills`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8cb599f3538252b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1>;
	if a0 {
		let t1 = i180ca8d5ab5706b0(l, lid0, live, x0, x1b, x1i, x3);
		let t2 = splat(0i32 as u32);
		let t3: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t1[0]), vreinterpretq_s32_u32(t2[0]))]);
		t0 = R([vshrq_n_u32::<31>(t3[0])]);
	} else {
		let t4 = ic9c97a18f7cd0212(l, lid0, live, x0, x2, x3);
		t0 = R([vshrq_n_u32::<31>(t4[0])]);
	}
	res = R([vtstq_u32(t0[0], t0[0])]);
	return res;
}

/// `clif_f16_start`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9547b89660574b4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i7695187dc5b9870f(l, lid0, live, x0, x1, x2);
	let t1: u32 = (x1.wrapping_add((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	let t2 = splat(t1);
	res = idac1e0f63776b4cc(l, lid0, live, t0, t2);
	return res;
}

/// `fx_inputs`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic95fc8ed205069ce(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
    let a0: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = a0 <= 1u32;
	if !t0 {
		t0 = a1 == 2u32;
	}
	res = t0;
	return res;
}

/// `wv_settled`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9750fd86458a92d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> u32 {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32 = (x1.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(0u32))) as u64) as usize) as *const u32).read_unaligned();
	x5 = i096e30986a79374c(l, lid0, live, x0, t0, 4u32);
	x6 = (x1.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
	let mut t1: bool = x5 == 4294967295u32;
	if !t1 {
		t1 = x5.checked_div(8u32).unwrap_or(0) != x3;
	}
	if t1 {
		res = 4294967295u32;
		return res;
	}
	let t2: i32;
	if ((x4) == (4u32)) {
		let mut t3: bool = x6 == 5u32;
		if !t3 {
			t3 = x6 == 6u32;
		}
		t2 = t3 as i32;
	} else {
		let mut t4: bool = x4 == 3u32;
		if t4 {
			t4 = x6 == 0u32;
		}
		let mut t5: bool = t4;
		if t5 {
			t5 = (x1.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned() == 0u32;
		}
		t2 = t5 as i32;
	}
	x7 = t2 != 0;
	let t6: u32;
	if x7 {
		t6 = x5.checked_rem(8u32).unwrap_or(0);
	} else {
		t6 = 4294967295u32;
	}
	res = t6;
	return res;
}

/// `k0_pass_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9b2a2b6cf15b18b(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `chains_place_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9b74180b9f57e88(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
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
					ifbd03ab25f4d2ce4(l, lid0, arg0);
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
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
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
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = ic2d0a0315839dc95(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ic2d0a0315839dc95(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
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

