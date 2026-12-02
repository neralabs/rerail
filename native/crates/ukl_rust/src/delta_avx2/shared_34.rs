//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_lower`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc82511d21b6025b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x15: bool = false;
	let mut x28: u32 = 0;
	let mut x35: u32 = 0;
	let mut x47: u32 = 0;
	let mut x56: u32 = 0;
	let mut x67: u32 = 0;
	let mut x75: u32 = 0;
	let [mut x8, mut x11, mut x12, mut x13, mut x14, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x27, mut x29, mut x31, mut x32, mut x33, mut x34, mut x36, mut x41, mut x42, mut x43, mut x44, mut x45, mut x46, mut x48, mut x50, mut x51, mut x52, mut x53, mut x54, mut x55, mut x57, mut x58, mut x59, mut x60, mut x61, mut x62, mut x64, mut x65, mut x66, mut x68, mut x70, mut x71, mut x72, mut x73, mut x74, mut x76, mut x78, mut x79, mut x80, mut x81] = [Z1; 52];
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x16, mut x17, mut x25, mut x26, mut x30, mut x37, mut x38, mut x39, mut x40, mut x49, mut x63, mut x69, mut x77] = [Z2; 18];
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
		x8 = i2b7c2cc4089ad482(l, lid0, live, x0, x1, x5, x6);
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
		let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x18 = i272c73b78eed0b26(l, lid0, live, x0, x5, x6, t26, t25, t25);
		let mut t27 = live;
		loop {
			let t28: R<1> = R([vcneq_u32(x18[0], t1[0])]);
			t27 = R([vandq_u32(t27[0], t28[0])]);
			if !any(&t27) { break; }
			x16 = i28f2cc2fe7408237(l, lid0, t27, x0, x18);
			x17 = ia88efc4e3f2d8073(l, lid0, t27, x0, x18);
			x15 = 0i32 != 0;
			let t29 = splat(a2);
			let t30 = splat(4u32);
			let t31 = ie66e47c31f67939d(l, lid0, t27, t5, t29, x18, t30);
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
			x18 = i272c73b78eed0b26(l, lid0, t40, x0, x5, x6, t41, x16, x17);
		}
		let t42: R<1> = R([vmvnq_u32(x8[0])]);
		let t43: R<1> = R([vaddq_u32(x14[0], t9[0])]);
		let t44 = splat(x3);
		let t45: R<1> = R([vceqq_u32(t44[0], t43[0])]);
		x19 = R([vandq_u32(t42[0], t45[0])]);
		let t46 = splat64(((-1i32) as i64) as u64);
		let t47 = splat64(((-1i32) as i64) as u64);
		x20 = i6466b69ba5a2cf9c(l, lid0, live, x0, x5, x6, t46, t47);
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
		let t59 = i5ffb4b256a841601(l, lid0, live, x0, x5);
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
				x29 = i707f797609f85360(l, lid0, t132, x0, x5, x6, t135, t136, t137);
				let t138: R<1> = R([vceqq_u32(x29[0], t1[0])]);
				let t139: R<1> = R([vandq_u32(t132[0], t138[0])]);
				{
					res = R([vbslq_u32(t139[0], t56[0], res[0])]);
					live = R([vbicq_u32(live[0], t139[0])]);
				}
				let t140: R<1> = R([vandq_u32(t132[0], live[0])]);
				if any(&t140) {
					let t141 = cat_w(lo(x29), Z1);
					x31 = ib0360fdc4e1853a7(l, lid0, t140, x0, x5, t141, &mut x30);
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
							let t151 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
							let t152 = core::mem::transmute::<R<1>, [u32; 8]>(x33);
							let t153 = core::mem::transmute::<R<2>, [u32; 16]>(x30);
							let mut t154 = [0u32; 8];
							let mut t155 = t150;
							while t155 != 0 {
								let j = t155.trailing_zeros() as usize;
								t155 &= t155 - 1;
								let t156 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t151[j], t152[j], ((t153[8 + j] as u64) << 32 | t153[j] as u64) as i64);
								t154[j] = t156;
							}
							t149 = core::mem::transmute::<[u32; 8], R<1>>(t154);
						} else {
							t149 = i942dc814623c258a(l, lid0, t148, x1, x4, x33, x30);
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
								let mut t167 = [0u32; 8];
								let mut t168 = t166;
								while t168 != 0 {
									let j = t168.trailing_zeros() as usize;
									t168 &= t168 - 1;
									let t169 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 0u32, 254u32, x28);
									t167[j] = t169;
								}
								t165 = core::mem::transmute::<[u32; 8], R<1>>(t167);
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
					let t220 = i272c73b78eed0b26(l, lid0, t219, x0, x5, x6, x23, x25, x26);
					x36 = R([vbslq_u32(t219[0], t220[0], x36[0])]);
					let t221: R<1> = R([vceqq_u32(x36[0], x11[0])]);
					let t222: R<1> = R([vandq_u32(t219[0], t221[0])]);
					if any(&t222) {
						let t223 = i28f2cc2fe7408237(l, lid0, t222, x0, x36);
						x25 = R(core::array::from_fn(|r| vbslq_u32(t222[0], t223[r], x25[r])));
						let t224 = ia88efc4e3f2d8073(l, lid0, t222, x0, x36);
						x26 = R(core::array::from_fn(|r| vbslq_u32(t222[0], t224[r], x26[r])));
						let t225 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x23 = R([vbslq_u32(t222[0], t225[0], x23[0])]);
						let t226 = i272c73b78eed0b26(l, lid0, t222, x0, x5, x6, x23, x25, x26);
						x36 = R([vbslq_u32(t222[0], t226[0], x36[0])]);
					}
					let t227 = i28f2cc2fe7408237(l, lid0, t219, x0, x36);
					x25 = R(core::array::from_fn(|r| vbslq_u32(t219[0], t227[r], x25[r])));
					let t228 = ia88efc4e3f2d8073(l, lid0, t219, x0, x36);
					x26 = R(core::array::from_fn(|r| vbslq_u32(t219[0], t228[r], x26[r])));
					let t229 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x23 = R([vbslq_u32(t219[0], t229[0], x23[0])]);
				}
				x37 = i28f2cc2fe7408237(l, lid0, t213, x0, x36);
				x38 = ia88efc4e3f2d8073(l, lid0, t213, x0, x36);
				let t230 = splat(a2);
				x39 = ie66e47c31f67939d(l, lid0, t213, t5, t230, x36, t52);
				let t231 = splat(5u32);
				x40 = ie66e47c31f67939d(l, lid0, t213, t5, t230, x36, t231);
				x41 = i6466b69ba5a2cf9c(l, lid0, t213, x0, x5, x6, x37, x38);
				let t232: R<1> = R([vcneq_u32(x11[0], t1[0])]);
				x42 = R([vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t232[0])]);
				let t233: R<1> = R([vceqq_u32(x11[0], t1[0])]);
				let t234 = splat(if x35 == 0u32 { u32::MAX } else { 0 });
				let t235: R<1> = R([vorrq_u32(t233[0], t234[0])]);
				let mut t236 = Z1;
				let t237: R<1> = R([vandq_u32(t213[0], t235[0])]);
				let t238: R<1> = R([vbicq_u32(t213[0], t235[0])]);
				{
					let t239 = splat(x35);
					t236 = R([vbslq_u32(t237[0], t239[0], t236[0])]);
				}
				{
					let t240 = splat(x35);
					let t241: R<1> = R([vcgtq_u32(t240[0], x12[0])]);
					let mut t242 = Z1;
					let t243: R<1> = R([vandq_u32(t238[0], t241[0])]);
					let t244: R<1> = R([vbicq_u32(t238[0], t241[0])]);
					{
						t242 = R([vbslq_u32(t243[0], t9[0], t242[0])]);
					}
					{
						t242 = R([vbslq_u32(t244[0], t8[0], t242[0])]);
					}
					let t245 = splat(x35.wrapping_sub(1u32));
					let t246: R<1> = R([vaddq_u32(t245[0], t242[0])]);
					t236 = R([vbslq_u32(t238[0], t246[0], t236[0])]);
				}
				x43 = t236;
				let t247: R<1> = R([vceqq_u32(x11[0], t1[0])]);
				let t248 = eq64(x39, x9);
				let t249: R<1> = R([vorrq_u32(t247[0], t248[0])]);
				let mut t250 = Z1;
				let t251: R<1> = R([vandq_u32(t213[0], t249[0])]);
				let t252: R<1> = R([vbicq_u32(t213[0], t249[0])]);
				{
					t250 = R([vbslq_u32(t251[0], t8[0], t250[0])]);
				}
				{
					let mut t253 = Z1;
					let t254: R<1> = R([vandq_u32(t252[0], x42[0])]);
					let t255: R<1> = R([vbicq_u32(t252[0], x42[0])]);
					{
						t253 = R([vbslq_u32(t254[0], t10[0], t253[0])]);
					}
					{
						let t256: R<1> = R([vcltq_u32(x43[0], x12[0])]);
						let mut t257 = Z1;
						let t258: R<1> = R([vandq_u32(t255[0], t256[0])]);
						let t259: R<1> = R([vbicq_u32(t255[0], t256[0])]);
						{
							t257 = R([vbslq_u32(t258[0], t52[0], t257[0])]);
						}
						{
							let t260 = splat(3u32);
							t257 = R([vbslq_u32(t259[0], t260[0], t257[0])]);
						}
						t253 = R([vbslq_u32(t255[0], t257[0], t253[0])]);
					}
					t250 = R([vbslq_u32(t252[0], t253[0], t250[0])]);
				}
				x44 = t250;
				x45 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x46 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x47 = 0u32;
				let mut t261 = t213;
				loop {
					let t262 = splat(x47);
					let t263: R<1> = R([vcltq_u32(t262[0], x41[0])]);
					t261 = R([vandq_u32(t261[0], t263[0])]);
					if !any(&t261) { break; }
					let t264 = splat(x47);
					x48 = i707f797609f85360(l, lid0, t261, x0, x5, x6, x37, x38, t264);
					let t265: R<1> = R([vceqq_u32(x48[0], t1[0])]);
					let t266: R<1> = R([vandq_u32(t261[0], t265[0])]);
					{
						res = R([vbslq_u32(t266[0], t56[0], res[0])]);
						live = R([vbicq_u32(live[0], t266[0])]);
					}
					let t267: R<1> = R([vandq_u32(t261[0], live[0])]);
					if any(&t267) {
						let t268 = cat_w(lo(x48), Z1);
						x50 = ib0360fdc4e1853a7(l, lid0, t267, x0, x5, t268, &mut x49);
						let t269: R<1> = R([vceqq_u32(x50[0], t8[0])]);
						let t270: R<1> = R([vandq_u32(t267[0], t269[0])]);
						{
							res = R([vbslq_u32(t270[0], t56[0], res[0])]);
							live = R([vbicq_u32(live[0], t270[0])]);
						}
						let t271: R<1> = R([vandq_u32(t267[0], live[0])]);
						if any(&t271) {
							let t272: R<1> = R([vceqq_u32(x50[0], t9[0])]);
							let t273: R<1> = R([vandq_u32(t271[0], t272[0])]);
							let mut t274: R<1> = t272;
							if any(&t273) {
								let t275: R<1>;
								let t276 = bits(&t273);
								if t276.count_ones() <= 2 {
									let t277 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let t278 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
									let t279 = core::mem::transmute::<R<2>, [u32; 16]>(x49);
									let mut t280 = [0u32; 8];
									let mut t281 = t276;
									while t281 != 0 {
										let j = t281.trailing_zeros() as usize;
										t281 &= t281 - 1;
										let t282 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t277[j], t278[j], ((t279[8 + j] as u64) << 32 | t279[j] as u64) as i64);
										t280[j] = t282;
									}
									t275 = core::mem::transmute::<[u32; 8], R<1>>(t280);
								} else {
									t275 = i942dc814623c258a(l, lid0, t273, x1, x4, x21, x49);
								}
								let t283: R<1> = R([vceqq_u32(t275[0], t1[0])]);
								t274 = R([vbslq_u32(t273[0], t283[0], t274[0])]);
							}
							let t284: R<1> = R([vandq_u32(t271[0], t274[0])]);
							{
								let t285 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x45 = R([vbslq_u32(t284[0], t285[0], x45[0])]);
							}
							let t286 = splat(6u32);
							let t287: R<1> = R([vceqq_u32(x50[0], t286[0])]);
							let t288: R<1> = R([vandq_u32(t271[0], t287[0])]);
							{
								let t289 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x46 = R([vbslq_u32(t288[0], t289[0], x46[0])]);
							}
						}
					}
					let t290: R<1> = R([vandq_u32(t261[0], live[0])]);
					let t291 = x47;
					x47 = x47.wrapping_add(1u32);
					t261 = R([vandq_u32(t261[0], live[0])]);
				}
				let t292: R<1> = R([vandq_u32(t213[0], live[0])]);
				if any(&t292) {
					let t293 = eq64(x39, x9);
					let mut t294 = Z1;
					let t295: R<1> = R([vandq_u32(t292[0], t293[0])]);
					let t296: R<1> = R([vbicq_u32(t292[0], t293[0])]);
					{
						t294 = R([vbslq_u32(t295[0], t1[0], t294[0])]);
					}
					if any(&t296) {
						let t297: R<1>;
						let t298 = bits(&t296);
						if t298.count_ones() <= 2 {
							let t299 = core::mem::transmute::<R<2>, [u32; 16]>(x40);
							let t300 = core::mem::transmute::<R<1>, [u32; 8]>(x41);
							let mut t301 = [0u32; 8];
							let mut t302 = t298;
							while t302 != 0 {
								let j = t302.trailing_zeros() as usize;
								t302 &= t302 - 1;
								let t303 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t299[8 + j] as u64) << 32 | t299[j] as u64) as i64, t300[j]);
								t301[j] = t303;
							}
							t297 = core::mem::transmute::<[u32; 8], R<1>>(t301);
						} else {
							t297 = i21085499b6ed55be(l, lid0, t296, x1, x40, x41);
						}
						t294 = R([vbslq_u32(t296[0], t297[0], t294[0])]);
					}
					x51 = t294;
					x54 = t8;
					let t304 = eq64(x39, x9);
					let t305: R<1> = R([vandq_u32(t292[0], t304[0])]);
					if any(&t305) {
						x55 = t1;
						x56 = 0u32;
						let mut t306 = t305;
						loop {
							let t307: R<1> = R([vceqq_u32(x55[0], t1[0])]);
							let t308: R<1> = R([vandq_u32(vdupq_n_u32(if x56 < 6u32 { u32::MAX } else { 0 }), t307[0])]);
							t306 = R([vandq_u32(t306[0], t308[0])]);
							if !any(&t306) { break; }
							let t309: R<2>;
							let t310 = bits(&t306);
							if t310.count_ones() <= 2 {
								let mut t311 = [0u32; 16];
								let mut t312 = t310;
								while t312 != 0 {
									let j = t312.trailing_zeros() as usize;
									t312 &= t312 - 1;
									let t313 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x56));
									let t314: u64 = t313 as u64;
									t311[j] = t314 as u32;
									t311[8 + j] = (t314 >> 32) as u32;
								}
								t309 = core::mem::transmute::<[u32; 16], R<2>>(t311);
							} else {
								let t315 = i33c18fc931fb820f(l, lid0, t306, x1, 7u32.wrapping_add(x56));
								t309 = splat64(t315 as u64);
							}
							let t316 = ne64(t309, splat64(0i64 as u64));
							let t317: R<1> = R([vandq_u32(t306[0], t316[0])]);
							let mut t318: R<1> = t316;
							if any(&t317) {
								let t319: R<2>;
								let t320 = bits(&t317);
								if t320.count_ones() <= 2 {
									let mut t321 = [0u32; 16];
									let mut t322 = t320;
									while t322 != 0 {
										let j = t322.trailing_zeros() as usize;
										t322 &= t322 - 1;
										let t323 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x56));
										let t324: u64 = t323 as u64;
										t321[j] = t324 as u32;
										t321[8 + j] = (t324 >> 32) as u32;
									}
									t319 = core::mem::transmute::<[u32; 16], R<2>>(t321);
								} else {
									let t325 = i33c18fc931fb820f(l, lid0, t317, x1, 7u32.wrapping_add(x56));
									t319 = splat64(t325 as u64);
								}
								let t326 = eq64(t319, x40);
								t318 = R([vbslq_u32(t317[0], t326[0], t318[0])]);
							}
							let t327: R<1> = R([vandq_u32(t306[0], t318[0])]);
							{
								let t328 = splat(x56);
								x55 = R([vbslq_u32(t327[0], t328[0], x55[0])]);
							}
							let t329: R<1> = R([vandq_u32(t306[0], live[0])]);
							let t330 = x56;
							x56 = x56.wrapping_add(1u32);
						}
						let t331: R<1> = R([vceqq_u32(x55[0], t1[0])]);
						let t332: R<1> = R([vandq_u32(t305[0], t331[0])]);
						{
							let t333 = splat(7u32);
							res = R([vbslq_u32(t332[0], t333[0], res[0])]);
							live = R([vbicq_u32(live[0], t332[0])]);
						}
						let t334: R<1> = R([vandq_u32(t305[0], live[0])]);
						if any(&t334) {
							let t335: R<1> = R([vorrq_u32(x45[0], x46[0])]);
							let t336: R<1> = R([vandq_u32(t334[0], t335[0])]);
							{
								res = R([vbslq_u32(t336[0], t231[0], res[0])]);
								live = R([vbicq_u32(live[0], t336[0])]);
							}
							let t337: R<1> = R([vandq_u32(t334[0], live[0])]);
							if any(&t337) {
								x52 = R([vbslq_u32(t337[0], t231[0], x52[0])]);
								x53 = R([vbslq_u32(t337[0], x55[0], x53[0])]);
							}
						}
					}
					let t338: R<1> = R([vbicq_u32(t292[0], t304[0])]);
					if any(&t338) {
						let t339 = eq64(x39, x10);
						let t340: R<1> = R([vandq_u32(t338[0], t339[0])]);
						if any(&t340) {
							let t341: R<1> = R([vmvnq_u32(x42[0])]);
							let t342: R<1> = R([vandq_u32(t341[0], x45[0])]);
							let t343: R<1> = R([vandq_u32(t340[0], t342[0])]);
							{
								res = R([vbslq_u32(t343[0], t52[0], res[0])]);
								live = R([vbicq_u32(live[0], t343[0])]);
							}
							let t344: R<1> = R([vandq_u32(t340[0], live[0])]);
							if any(&t344) {
								let mut t345 = Z1;
								let t346: R<1> = R([vandq_u32(t344[0], x42[0])]);
								let t347: R<1> = R([vbicq_u32(t344[0], x42[0])]);
								{
									t345 = R([vbslq_u32(t346[0], t9[0], t345[0])]);
								}
								{
									t345 = R([vbslq_u32(t347[0], t52[0], t345[0])]);
								}
								x52 = R([vbslq_u32(t344[0], t345[0], x52[0])]);
								let t348: R<1> = R([vceqq_u32(x51[0], t1[0])]);
								let mut t349 = Z1;
								let t350: R<1> = R([vandq_u32(t344[0], t348[0])]);
								let t351: R<1> = R([vbicq_u32(t344[0], t348[0])]);
								{
									let t352 = splat(255u32);
									t349 = R([vbslq_u32(t350[0], t352[0], t349[0])]);
								}
								{
									t349 = R([vbslq_u32(t351[0], x51[0], t349[0])]);
								}
								x53 = R([vbslq_u32(t344[0], t349[0], x53[0])]);
								x54 = R([vbslq_u32(t344[0], t9[0], x54[0])]);
							}
						}
						let t353: R<1> = R([vbicq_u32(t338[0], t339[0])]);
						if any(&t353) {
							let t354: R<1> = R([vmvnq_u32(x8[0])]);
							let t355: R<1> = R([vandq_u32(x46[0], t354[0])]);
							let t356: R<1> = R([vmvnq_u32(x19[0])]);
							let t357: R<1> = R([vandq_u32(t355[0], t356[0])]);
							x57 = R([vorrq_u32(x45[0], t357[0])]);
							let t358: R<1> = R([vandq_u32(x57[0], x24[0])]);
							let t359: R<1> = R([vorrq_u32(x42[0], t358[0])]);
							let mut t360 = Z1;
							let t361: R<1> = R([vandq_u32(t353[0], t359[0])]);
							let t362: R<1> = R([vbicq_u32(t353[0], t359[0])]);
							{
								t360 = R([vbslq_u32(t361[0], t9[0], t360[0])]);
							}
							{
								let mut t363 = Z1;
								let t364: R<1> = R([vandq_u32(t362[0], x57[0])]);
								let t365: R<1> = R([vbicq_u32(t362[0], x57[0])]);
								{
									t363 = R([vbslq_u32(t364[0], t10[0], t363[0])]);
								}
								{
									let t366 = splat(3u32);
									t363 = R([vbslq_u32(t365[0], t366[0], t363[0])]);
								}
								t360 = R([vbslq_u32(t362[0], t363[0], t360[0])]);
							}
							x52 = R([vbslq_u32(t353[0], t360[0], x52[0])]);
							let t367: R<1> = R([vceqq_u32(x51[0], t1[0])]);
							let mut t368 = Z1;
							let t369: R<1> = R([vandq_u32(t353[0], t367[0])]);
							let t370: R<1> = R([vbicq_u32(t353[0], t367[0])]);
							{
								let t371 = splat(255u32);
								t368 = R([vbslq_u32(t369[0], t371[0], t368[0])]);
							}
							{
								t368 = R([vbslq_u32(t370[0], x51[0], t368[0])]);
							}
							x53 = R([vbslq_u32(t353[0], t368[0], x53[0])]);
						}
					}
					let t372: R<1> = R([vandq_u32(t292[0], live[0])]);
					if any(&t372) {
						x58 = t1;
						x59 = splat(255u32);
						let t373: R<1> = R([vceqq_u32(x52[0], t9[0])]);
						let t374: R<1> = R([vceqq_u32(x52[0], t10[0])]);
						let t375: R<1> = R([vorrq_u32(t373[0], t374[0])]);
						let t376: R<1> = R([vandq_u32(t372[0], t375[0])]);
						if any(&t376) {
							let t377: R<1> = R([vceqq_u32(x51[0], t1[0])]);
							let mut t378 = Z1;
							let t379: R<1> = R([vandq_u32(t376[0], t377[0])]);
							let t380: R<1> = R([vbicq_u32(t376[0], t377[0])]);
							{
								t378 = R([vbslq_u32(t379[0], t1[0], t378[0])]);
							}
							if any(&t380) {
								let t381: R<1>;
								let t382 = bits(&t380);
								if t382.count_ones() <= 2 {
									let t383 = core::mem::transmute::<R<1>, [u32; 8]>(x51);
									let mut t384 = [0u32; 8];
									let mut t385 = t382;
									while t385 != 0 {
										let j = t385.trailing_zeros() as usize;
										t385 &= t385 - 1;
										let t386 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t383[j]);
										t384[j] = t386;
									}
									t381 = core::mem::transmute::<[u32; 8], R<1>>(t384);
								} else {
									t381 = i353605ab1b6da8e1(l, lid0, t380, x51);
								}
								t378 = R([vbslq_u32(t380[0], t381[0], t378[0])]);
							}
							x60 = t378;
							x61 = t1;
							let t387: R<1> = R([vcneq_u32(x60[0], t1[0])]);
							let t388: R<1> = R([vandq_u32(t376[0], t387[0])]);
							if any(&t388) {
								x62 = i707f797609f85360(l, lid0, t388, x0, x5, x6, x37, x38, x60);
								let t389: R<1> = R([vcneq_u32(x62[0], t1[0])]);
								let t390: R<1> = R([vandq_u32(t388[0], t389[0])]);
								let mut t391: R<1> = t389;
								if any(&t390) {
									let t392 = cat_w(lo(x62), Z1);
									let t393 = ib0360fdc4e1853a7(l, lid0, t390, x0, x5, t392, &mut x63);
									let t394: R<1> = R([vceqq_u32(t393[0], t9[0])]);
									t391 = R([vbslq_u32(t390[0], t394[0], t391[0])]);
								}
								let t395: R<1> = R([vandq_u32(t388[0], t391[0])]);
								if any(&t395) {
									let t396: R<1>;
									let t397 = bits(&t395);
									if t397.count_ones() <= 2 {
										let t398 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
										let t399 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
										let t400 = core::mem::transmute::<R<2>, [u32; 16]>(x63);
										let mut t401 = [0u32; 8];
										let mut t402 = t397;
										while t402 != 0 {
											let j = t402.trailing_zeros() as usize;
											t402 &= t402 - 1;
											let t403 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t398[j], t399[j], ((t400[8 + j] as u64) << 32 | t400[j] as u64) as i64);
											t401[j] = t403;
										}
										t396 = core::mem::transmute::<[u32; 8], R<1>>(t401);
									} else {
										t396 = i942dc814623c258a(l, lid0, t395, x1, x4, x21, x63);
									}
									x64 = t396;
									let t404: R<1> = R([vcneq_u32(x64[0], t1[0])]);
									let t405: R<1> = R([vandq_u32(t395[0], t404[0])]);
									if any(&t405) {
										let t406: R<1> = R([vaddq_u32(x64[0], t9[0])]);
										let t407: R<1> = R([vmulq_u32(t52[0], t406[0])]);
										let t408: R<1> = R([vaddq_u32(x4[0], t407[0])]);
										let t409 = ix_on(t405, t408);
										x65 = ld_u32(x1 as *const u8, t409, 1);
										let t410: R<1>;
										let t411 = bits(&t405);
										if t411.count_ones() <= 2 {
											let t412 = core::mem::transmute::<R<1>, [u32; 8]>(x65);
											let mut t413 = [0u32; 8];
											let mut t414 = t411;
											while t414 != 0 {
												let j = t414.trailing_zeros() as usize;
												t414 &= t414 - 1;
												let t415 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t412[j]);
												t413[j] = t415;
											}
											t410 = core::mem::transmute::<[u32; 8], R<1>>(t413);
										} else {
											t410 = i417e6678c131dda1(l, lid0, t405, x65);
										}
										let t416 = splat(6u32);
										let t417: R<1> = R([vcltq_u32(t410[0], t416[0])]);
										let t418: R<1> = R([vandq_u32(t405[0], t417[0])]);
										let mut t419: R<1> = t417;
										if any(&t418) {
											let t420: R<1>;
											let t421 = bits(&t418);
											if t421.count_ones() <= 2 {
												let t422 = core::mem::transmute::<R<1>, [u32; 8]>(x65);
												let mut t423 = [0u32; 8];
												let mut t424 = t421;
												while t424 != 0 {
													let j = t424.trailing_zeros() as usize;
													t424 &= t424 - 1;
													let t425 = iacc2235152d60125(l, lid0, splat(u32::MAX), t422[j]);
													t423[j] = t425;
												}
												t420 = core::mem::transmute::<[u32; 8], R<1>>(t423);
											} else {
												t420 = i8befe95a94bef25a(l, lid0, t418, x65);
											}
											let t426: R<1>;
											let t427 = bits(&t418);
											if t427.count_ones() <= 2 {
												let t428 = core::mem::transmute::<R<1>, [u32; 8]>(x65);
												let mut t429 = [0u32; 8];
												let mut t430 = t427;
												while t430 != 0 {
													let j = t430.trailing_zeros() as usize;
													t430 &= t430 - 1;
													let t431 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t428[j]);
													t429[j] = t431;
												}
												t426 = core::mem::transmute::<[u32; 8], R<1>>(t429);
											} else {
												t426 = i417e6678c131dda1(l, lid0, t418, x65);
											}
											let t432: R<1>;
											let t433 = bits(&t418);
											if t433.count_ones() <= 2 {
												let t434 = core::mem::transmute::<R<1>, [u32; 8]>(t426);
												let mut t435 = [0u32; 8];
												let mut t436 = t433;
												while t436 != 0 {
													let j = t436.trailing_zeros() as usize;
													t436 &= t436 - 1;
													let t437 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t434[j]);
													t435[j] = t437;
												}
												t432 = core::mem::transmute::<[u32; 8], R<1>>(t435);
											} else {
												t432 = i353605ab1b6da8e1(l, lid0, t418, t426);
											}
											let t438: R<1> = R([vceqq_u32(t420[0], t432[0])]);
											t419 = R([vbslq_u32(t418[0], t438[0], t419[0])]);
										}
										let t439: R<1> = R([vandq_u32(t405[0], t419[0])]);
										{
											x61 = R([vbslq_u32(t439[0], x65[0], x61[0])]);
										}
									}
								}
							}
							let t440: R<1> = R([vcneq_u32(x61[0], t1[0])]);
							let t441: R<1> = R([vandq_u32(t376[0], t440[0])]);
							{
								let t442: R<1>;
								let t443 = bits(&t441);
								if t443.count_ones() <= 2 {
									let t444 = core::mem::transmute::<R<1>, [u32; 8]>(x61);
									let mut t445 = [0u32; 8];
									let mut t446 = t443;
									while t446 != 0 {
										let j = t446.trailing_zeros() as usize;
										t446 &= t446 - 1;
										let t447 = i7e6f951f51af87ab(l, lid0, splat(u32::MAX), t444[j]);
										t445[j] = t447;
									}
									t442 = core::mem::transmute::<[u32; 8], R<1>>(t445);
								} else {
									t442 = iede3aa064b7dd162(l, lid0, t441, x61);
								}
								x59 = R([vbslq_u32(t441[0], t442[0], x59[0])]);
							}
							let t448: R<1> = R([vbicq_u32(t376[0], t440[0])]);
							{
								let t449 = splat(6u32);
								let t450: R<1> = R([vceqq_u32(x51[0], t449[0])]);
								let t451: R<1> = R([vandq_u32(x8[0], t450[0])]);
								let t452: R<1> = R([vmvnq_u32(t451[0])]);
								let t453: R<1> = R([vorrq_u32(t452[0], x42[0])]);
								let t454: R<1> = R([vandq_u32(t448[0], t453[0])]);
								{
									x58 = R([vbslq_u32(t454[0], x22[0], x58[0])]);
									x59 = R([vbslq_u32(t454[0], x22[0], x59[0])]);
									let t455 = x22;
									x22 = R([vsubq_u32(x22[0], t454[0])]);
								}
							}
						}
						let t456: R<1> = R([vmulq_u32(t52[0], x21[0])]);
						let t457: R<1> = R([vaddq_u32(x4[0], t456[0])]);
						let t458 = words1(t457);
						stj_u32(t372, x52, |j| (x1 as *mut u8).add(t458[j] as usize * 1));
						let t459: R<1> = R([x40[0]]);
						let t460: R<1> = R([vaddq_u32(x21[0], t9[0])]);
						let t461: R<1> = R([vmulq_u32(t52[0], t460[0])]);
						let t462: R<1> = R([vaddq_u32(x4[0], t461[0])]);
						let t463 = words1(t462);
						stj_u32(t372, t459, |j| (x1 as *mut u8).add(t463[j] as usize * 1));
						let t464: R<1> = R([vaddq_u32(x21[0], t10[0])]);
						let t465: R<1> = R([vmulq_u32(t52[0], t464[0])]);
						let t466: R<1> = R([vaddq_u32(x4[0], t465[0])]);
						let t467 = words1(t466);
						stj_u32(t372, x41, |j| (x1 as *mut u8).add(t467[j] as usize * 1));
						let t468: R<1> = R([vshlq_u32(x44[0], vdupq_n_s32((8u32 & 31) as i32))]);
						let t469: R<1> = R([vorrq_u32(x53[0], t468[0])]);
						let t470: R<1> = R([vshlq_u32(x54[0], vdupq_n_s32((16u32 & 31) as i32))]);
						let t471: R<1> = R([vorrq_u32(t469[0], t470[0])]);
						let t472 = splat(3u32);
						let t473: R<1> = R([vaddq_u32(x21[0], t472[0])]);
						let t474: R<1> = R([vmulq_u32(t52[0], t473[0])]);
						let t475: R<1> = R([vaddq_u32(x4[0], t474[0])]);
						let t476 = words1(t475);
						stj_u32(t372, t471, |j| (x1 as *mut u8).add(t476[j] as usize * 1));
						let t477: R<1> = R([x37[0]]);
						let t478: R<1> = R([vaddq_u32(x21[0], t52[0])]);
						let t479: R<1> = R([vmulq_u32(t52[0], t478[0])]);
						let t480: R<1> = R([vaddq_u32(x4[0], t479[0])]);
						let t481 = words1(t480);
						stj_u32(t372, t477, |j| (x1 as *mut u8).add(t481[j] as usize * 1));
						let t482: R<1> = R([x38[0]]);
						let t483: R<1> = R([vaddq_u32(x21[0], t231[0])]);
						let t484: R<1> = R([vmulq_u32(t52[0], t483[0])]);
						let t485: R<1> = R([vaddq_u32(x4[0], t484[0])]);
						let t486 = words1(t485);
						stj_u32(t372, t482, |j| (x1 as *mut u8).add(t486[j] as usize * 1));
						let t487 = splat(6u32);
						let t488: R<1> = R([vaddq_u32(x21[0], t487[0])]);
						let t489: R<1> = R([vmulq_u32(t52[0], t488[0])]);
						let t490: R<1> = R([vaddq_u32(x4[0], t489[0])]);
						let t491 = words1(t490);
						stj_u32(t372, x58, |j| (x1 as *mut u8).add(t491[j] as usize * 1));
						x66 = t8;
						x67 = 0u32;
						let mut t492 = t372;
						loop {
							let t493 = splat(x67);
							let t494: R<1> = R([vcltq_u32(t493[0], x41[0])]);
							t492 = R([vandq_u32(t492[0], t494[0])]);
							if !any(&t492) { break; }
							let t495 = splat(x67);
							x68 = i707f797609f85360(l, lid0, t492, x0, x5, x6, x37, x38, t495);
							let t496 = cat_w(lo(x68), Z1);
							x70 = ib0360fdc4e1853a7(l, lid0, t492, x0, x5, t496, &mut x69);
							x71 = t8;
							let t497: R<1> = R([vaddq_u32(x21[0], t56[0])]);
							let t498 = splat(4u32.wrapping_mul(x67));
							x72 = R([vaddq_u32(t497[0], t498[0])]);
							let t499: R<1> = R([vmulq_u32(t52[0], x72[0])]);
							let t500: R<1> = R([vaddq_u32(x4[0], t499[0])]);
							let t501 = words1(t500);
							stj_u32(t492, t8, |j| (x1 as *mut u8).add(t501[j] as usize * 1));
							let t502: R<1> = R([vceqq_u32(x70[0], t9[0])]);
							let t503: R<1> = R([vandq_u32(t492[0], t502[0])]);
							if any(&t503) {
								let t504: R<1>;
								let t505 = bits(&t503);
								if t505.count_ones() <= 2 {
									let t506 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let t507 = core::mem::transmute::<R<1>, [u32; 8]>(x72);
									let t508 = core::mem::transmute::<R<2>, [u32; 16]>(x69);
									let mut t509 = [0u32; 8];
									let mut t510 = t505;
									while t510 != 0 {
										let j = t510.trailing_zeros() as usize;
										t510 &= t510 - 1;
										let t511 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t506[j], t507[j], ((t508[8 + j] as u64) << 32 | t508[j] as u64) as i64);
										t509[j] = t511;
									}
									t504 = core::mem::transmute::<[u32; 8], R<1>>(t509);
								} else {
									t504 = i942dc814623c258a(l, lid0, t503, x1, x4, x72, x69);
								}
								x73 = t504;
								let t512: R<1> = R([vcneq_u32(x73[0], t1[0])]);
								let t513: R<1> = R([vcgeq_u32(x73[0], x21[0])]);
								let t514: R<1> = R([vandq_u32(t512[0], t513[0])]);
								let t515: R<1> = R([vandq_u32(t503[0], t514[0])]);
								if any(&t515) {
									x70 = R([vbslq_u32(t515[0], t472[0], x70[0])]);
									let t516: R<1> = R([vaddq_u32(x73[0], t9[0])]);
									let t517: R<1> = R([vmulq_u32(t52[0], t516[0])]);
									let t518: R<1> = R([vaddq_u32(x4[0], t517[0])]);
									let t519 = ix_on(t515, t518);
									let t520 = ld_u32(x1 as *const u8, t519, 1);
									x71 = R([vbslq_u32(t515[0], t520[0], x71[0])]);
								}
								let t521: R<1> = R([vbicq_u32(t503[0], t514[0])]);
								if any(&t521) {
									let t522: R<1> = R([vcneq_u32(x73[0], t1[0])]);
									let t523: R<1> = R([vandq_u32(t521[0], t522[0])]);
									if any(&t523) {
										x70 = R([vbslq_u32(t523[0], t10[0], x70[0])]);
										let t524: R<1> = R([vaddq_u32(x73[0], t9[0])]);
										let t525: R<1> = R([vmulq_u32(t52[0], t524[0])]);
										let t526: R<1> = R([vaddq_u32(x4[0], t525[0])]);
										let t527 = ix_on(t523, t526);
										let t528 = ld_u32(x1 as *const u8, t527, 1);
										x71 = R([vbslq_u32(t523[0], t528[0], x71[0])]);
									}
									let t529: R<1> = R([vbicq_u32(t521[0], t522[0])]);
									{
										let t530: R<1> = R([vcneq_u32(x51[0], t1[0])]);
										let t531: R<1> = R([vandq_u32(x8[0], t530[0])]);
										let t532 = splat(if x67 == 0u32 { u32::MAX } else { 0 });
										let t533: R<1> = R([vandq_u32(t531[0], t532[0])]);
										let t534: R<1> = R([vandq_u32(t529[0], t533[0])]);
										{
											let t535: R<1>;
											let t536 = bits(&t534);
											if t536.count_ones() <= 2 {
												let mut t537 = [0u32; 8];
												let mut t538 = t536;
												while t538 != 0 {
													let j = t538.trailing_zeros() as usize;
													t538 &= t538 - 1;
													let t539 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
													t537[j] = t539;
												}
												t535 = core::mem::transmute::<[u32; 8], R<1>>(t537);
											} else {
												let t540 = ia74b283322bfa4b0(l, lid0, t534, 255u32, 255u32, 0u32);
												t535 = splat(t540);
											}
											x71 = R([vbslq_u32(t534[0], t535[0], x71[0])]);
										}
										let t541: R<1> = R([vbicq_u32(t529[0], t533[0])]);
										{
											let t542: R<1> = R([vceqq_u32(x51[0], t1[0])]);
											let mut t543 = Z1;
											let t544: R<1> = R([vandq_u32(t541[0], t542[0])]);
											let t545: R<1> = R([vbicq_u32(t541[0], t542[0])]);
											{
												let t546 = splat(254u32);
												t543 = R([vbslq_u32(t544[0], t546[0], t543[0])]);
											}
											{
												t543 = R([vbslq_u32(t545[0], x51[0], t543[0])]);
											}
											let t547: R<1>;
											let t548 = bits(&t541);
											if t548.count_ones() <= 2 {
												let t549 = core::mem::transmute::<R<1>, [u32; 8]>(x59);
												let t550 = core::mem::transmute::<R<1>, [u32; 8]>(t543);
												let mut t551 = [0u32; 8];
												let mut t552 = t548;
												while t552 != 0 {
													let j = t552.trailing_zeros() as usize;
													t552 &= t552 - 1;
													let t553 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), t549[j], t550[j], x67);
													t551[j] = t553;
												}
												t547 = core::mem::transmute::<[u32; 8], R<1>>(t551);
											} else {
												t547 = i0ccbb6aa19eaf48c(l, lid0, t541, x59, t543, x67);
											}
											x71 = R([vbslq_u32(t541[0], t547[0], x71[0])]);
										}
									}
								}
							}
							let t554: R<1> = R([vceqq_u32(x70[0], t10[0])]);
							let t555: R<1> = R([vceqq_u32(x70[0], t52[0])]);
							let t556: R<1> = R([vorrq_u32(t554[0], t555[0])]);
							let t557: R<1> = R([vceqq_u32(x70[0], t231[0])]);
							let t558: R<1> = R([vorrq_u32(t556[0], t557[0])]);
							let t559: R<1> = R([vandq_u32(t492[0], t558[0])]);
							{
								let t560 = splat(1u32.wrapping_shl(x67 as u32));
								let t561: R<1> = R([vorrq_u32(x66[0], t560[0])]);
								x66 = R([vbslq_u32(t559[0], t561[0], x66[0])]);
							}
							let t562: R<1> = R([vmulq_u32(t52[0], x72[0])]);
							let t563: R<1> = R([vaddq_u32(x4[0], t562[0])]);
							let t564 = words1(t563);
							stj_u32(t492, x70, |j| (x1 as *mut u8).add(t564[j] as usize * 1));
							let t565: R<1> = R([vaddq_u32(x72[0], t9[0])]);
							let t566: R<1> = R([vmulq_u32(t52[0], t565[0])]);
							let t567: R<1> = R([vaddq_u32(x4[0], t566[0])]);
							let t568 = words1(t567);
							stj_u32(t492, x71, |j| (x1 as *mut u8).add(t568[j] as usize * 1));
							let t569: R<1> = R([x69[0]]);
							let t570: R<1> = R([vaddq_u32(x72[0], t10[0])]);
							let t571: R<1> = R([vmulq_u32(t52[0], t570[0])]);
							let t572: R<1> = R([vaddq_u32(x4[0], t571[0])]);
							let t573 = words1(t572);
							stj_u32(t492, t569, |j| (x1 as *mut u8).add(t573[j] as usize * 1));
							let t574 = shr64(x69, 32u64 as u32);
							let t575: R<1> = R([t574[0]]);
							let t576: R<1> = R([vaddq_u32(x72[0], t472[0])]);
							let t577: R<1> = R([vmulq_u32(t52[0], t576[0])]);
							let t578: R<1> = R([vaddq_u32(x4[0], t577[0])]);
							let t579 = words1(t578);
							stj_u32(t492, t575, |j| (x1 as *mut u8).add(t579[j] as usize * 1));
							let t580: R<1> = R([vandq_u32(t492[0], live[0])]);
							let t581 = x67;
							x67 = x67.wrapping_add(1u32);
						}
						let t582 = splat(7u32);
						let t583: R<1> = R([vaddq_u32(x21[0], t582[0])]);
						let t584: R<1> = R([vmulq_u32(t52[0], t583[0])]);
						let t585: R<1> = R([vaddq_u32(x4[0], t584[0])]);
						let t586 = words1(t585);
						stj_u32(t372, x66, |j| (x1 as *mut u8).add(t586[j] as usize * 1));
						let t587: R<1> = R([vmulq_u32(t52[0], x41[0])]);
						let t588: R<1> = R([vaddq_u32(t56[0], t587[0])]);
						let t589: R<1> = R([vaddq_u32(x21[0], t588[0])]);
						x21 = R([vbslq_u32(t372[0], t589[0], x21[0])]);
						let t590 = ne64(x39, x9);
						let t591: R<1> = R([vandq_u32(t372[0], t590[0])]);
						{
							let t592 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							x24 = R([vbslq_u32(t591[0], t592[0], x24[0])]);
						}
					}
				}
				let t593: R<1> = R([vandq_u32(t213[0], live[0])]);
				let t594 = x35;
				x35 = x35.wrapping_add(1u32);
				t213 = R([vandq_u32(t213[0], live[0])]);
			}
			if any(&live) {
				let t595: R<1> = R([vandq_u32(live[0], x19[0])]);
				if any(&t595) {
					let t596: R<1> = R([vmulq_u32(t52[0], x21[0])]);
					let t597: R<1> = R([vaddq_u32(x4[0], t596[0])]);
					let t598 = words1(t597);
					stj_u32(t595, t56, |j| (x1 as *mut u8).add(t598[j] as usize * 1));
					let t599: R<1> = R([x7[0]]);
					let t600: R<1> = R([vaddq_u32(x21[0], t9[0])]);
					let t601: R<1> = R([vmulq_u32(t52[0], t600[0])]);
					let t602: R<1> = R([vaddq_u32(x4[0], t601[0])]);
					let t603 = words1(t602);
					stj_u32(t595, t599, |j| (x1 as *mut u8).add(t603[j] as usize * 1));
					let t604: R<1> = R([vaddq_u32(x21[0], t10[0])]);
					let t605: R<1> = R([vmulq_u32(t52[0], t604[0])]);
					let t606: R<1> = R([vaddq_u32(x4[0], t605[0])]);
					let t607 = words1(t606);
					stj_u32(t595, t8, |j| (x1 as *mut u8).add(t607[j] as usize * 1));
					let t608 = splat(3u32);
					let t609: R<1> = R([vaddq_u32(x21[0], t608[0])]);
					let t610: R<1> = R([vmulq_u32(t52[0], t609[0])]);
					let t611: R<1> = R([vaddq_u32(x4[0], t610[0])]);
					let t612 = splat(255u32);
					let t613 = words1(t611);
					stj_u32(t595, t612, |j| (x1 as *mut u8).add(t613[j] as usize * 1));
					let t614: R<1> = R([vaddq_u32(x21[0], t52[0])]);
					let t615: R<1> = R([vmulq_u32(t52[0], t614[0])]);
					let t616: R<1> = R([vaddq_u32(x4[0], t615[0])]);
					let t617 = words1(t616);
					stj_u32(t595, t1, |j| (x1 as *mut u8).add(t617[j] as usize * 1));
					let t618 = splat(5u32);
					let t619: R<1> = R([vaddq_u32(x21[0], t618[0])]);
					let t620: R<1> = R([vmulq_u32(t52[0], t619[0])]);
					let t621: R<1> = R([vaddq_u32(x4[0], t620[0])]);
					let t622 = words1(t621);
					stj_u32(t595, t1, |j| (x1 as *mut u8).add(t622[j] as usize * 1));
					let t623 = splat(6u32);
					let t624: R<1> = R([vaddq_u32(x21[0], t623[0])]);
					let t625: R<1> = R([vmulq_u32(t52[0], t624[0])]);
					let t626: R<1> = R([vaddq_u32(x4[0], t625[0])]);
					let t627 = words1(t626);
					stj_u32(t595, t1, |j| (x1 as *mut u8).add(t627[j] as usize * 1));
					let t628 = splat(7u32);
					let t629: R<1> = R([vaddq_u32(x21[0], t628[0])]);
					let t630: R<1> = R([vmulq_u32(t52[0], t629[0])]);
					let t631: R<1> = R([vaddq_u32(x4[0], t630[0])]);
					let t632 = words1(t631);
					stj_u32(t595, t8, |j| (x1 as *mut u8).add(t632[j] as usize * 1));
					let t633: R<1> = R([vaddq_u32(x4[0], t82[0])]);
					let t634 = words1(t633);
					stj_u32(t595, x22, |j| (x1 as *mut u8).add(t634[j] as usize * 1));
					res = R([vbslq_u32(t595[0], t8[0], res[0])]);
					live = R([vbicq_u32(live[0], t595[0])]);
				}
				if any(&live) {
					let t635: R<1> = R([vmulq_u32(t52[0], x21[0])]);
					let t636: R<1> = R([vaddq_u32(x4[0], t635[0])]);
					let t637 = splat(6u32);
					let t638 = words1(t636);
					stj_u32(live, t637, |j| (x1 as *mut u8).add(t638[j] as usize * 1));
					let t639: R<1> = R([x7[0]]);
					let t640: R<1> = R([vaddq_u32(x21[0], t9[0])]);
					let t641: R<1> = R([vmulq_u32(t52[0], t640[0])]);
					let t642: R<1> = R([vaddq_u32(x4[0], t641[0])]);
					let t643 = words1(t642);
					stj_u32(live, t639, |j| (x1 as *mut u8).add(t643[j] as usize * 1));
					let t644: R<1> = R([vaddq_u32(x21[0], t10[0])]);
					let t645: R<1> = R([vmulq_u32(t52[0], t644[0])]);
					let t646: R<1> = R([vaddq_u32(x4[0], t645[0])]);
					let t647 = words1(t646);
					stj_u32(live, x20, |j| (x1 as *mut u8).add(t647[j] as usize * 1));
					let t648 = splat(3u32);
					let t649: R<1> = R([vaddq_u32(x21[0], t648[0])]);
					let t650: R<1> = R([vmulq_u32(t52[0], t649[0])]);
					let t651: R<1> = R([vaddq_u32(x4[0], t650[0])]);
					let t652 = splat(255u32);
					let t653 = words1(t651);
					stj_u32(live, t652, |j| (x1 as *mut u8).add(t653[j] as usize * 1));
					let t654: R<1> = R([vaddq_u32(x21[0], t52[0])]);
					let t655: R<1> = R([vmulq_u32(t52[0], t654[0])]);
					let t656: R<1> = R([vaddq_u32(x4[0], t655[0])]);
					let t657 = words1(t656);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t657[j] as usize * 1));
					let t658 = splat(5u32);
					let t659: R<1> = R([vaddq_u32(x21[0], t658[0])]);
					let t660: R<1> = R([vmulq_u32(t52[0], t659[0])]);
					let t661: R<1> = R([vaddq_u32(x4[0], t660[0])]);
					let t662 = words1(t661);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t662[j] as usize * 1));
					let t663: R<1> = R([vaddq_u32(x21[0], t637[0])]);
					let t664: R<1> = R([vmulq_u32(t52[0], t663[0])]);
					let t665: R<1> = R([vaddq_u32(x4[0], t664[0])]);
					let t666 = words1(t665);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t666[j] as usize * 1));
					x74 = t8;
					x75 = 0u32;
					let mut t667 = live;
					loop {
						let t668 = splat(x75);
						let t669: R<1> = R([vcltq_u32(t668[0], x20[0])]);
						t667 = R([vandq_u32(t667[0], t669[0])]);
						if !any(&t667) { break; }
						let t670 = splat64(((-1i32) as i64) as u64);
						let t671 = splat64(((-1i32) as i64) as u64);
						let t672 = splat(x75);
						x76 = i707f797609f85360(l, lid0, t667, x0, x5, x6, t670, t671, t672);
						let t673: R<1> = R([vceqq_u32(x76[0], t1[0])]);
						let t674: R<1> = R([vandq_u32(t667[0], t673[0])]);
						{
							res = R([vbslq_u32(t674[0], t56[0], res[0])]);
							live = R([vbicq_u32(live[0], t674[0])]);
						}
						let t675: R<1> = R([vandq_u32(t667[0], live[0])]);
						if any(&t675) {
							let t676 = cat_w(lo(x76), Z1);
							x78 = ib0360fdc4e1853a7(l, lid0, t675, x0, x5, t676, &mut x77);
							x79 = t8;
							let t677: R<1> = R([vaddq_u32(x21[0], t56[0])]);
							let t678 = splat(4u32.wrapping_mul(x75));
							x80 = R([vaddq_u32(t677[0], t678[0])]);
							let t679: R<1> = R([vceqq_u32(x78[0], t9[0])]);
							let t680: R<1> = R([vandq_u32(t675[0], t679[0])]);
							if any(&t680) {
								let t681: R<1>;
								let t682 = bits(&t680);
								if t682.count_ones() <= 2 {
									let t683 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let t684 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
									let t685 = core::mem::transmute::<R<2>, [u32; 16]>(x77);
									let mut t686 = [0u32; 8];
									let mut t687 = t682;
									while t687 != 0 {
										let j = t687.trailing_zeros() as usize;
										t687 &= t687 - 1;
										let t688 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t683[j], t684[j], ((t685[8 + j] as u64) << 32 | t685[j] as u64) as i64);
										t686[j] = t688;
									}
									t681 = core::mem::transmute::<[u32; 8], R<1>>(t686);
								} else {
									t681 = i942dc814623c258a(l, lid0, t680, x1, x4, x21, x77);
								}
								x81 = t681;
								let t689: R<1> = R([vceqq_u32(x81[0], t1[0])]);
								let t690: R<1> = R([vandq_u32(t680[0], t689[0])]);
								{
									res = R([vbslq_u32(t690[0], t637[0], res[0])]);
									live = R([vbicq_u32(live[0], t690[0])]);
								}
								let t691: R<1> = R([vandq_u32(t680[0], live[0])]);
								if any(&t691) {
									x78 = R([vbslq_u32(t691[0], t10[0], x78[0])]);
									let t692: R<1> = R([vaddq_u32(x81[0], t9[0])]);
									let t693: R<1> = R([vmulq_u32(t52[0], t692[0])]);
									let t694: R<1> = R([vaddq_u32(x4[0], t693[0])]);
									let t695 = ix_on(t691, t694);
									let t696 = ld_u32(x1 as *const u8, t695, 1);
									x79 = R([vbslq_u32(t691[0], t696[0], x79[0])]);
								}
							}
							let t697: R<1> = R([vbicq_u32(t675[0], t679[0])]);
							if any(&t697) {
								let t698: R<1> = R([vceqq_u32(x78[0], t637[0])]);
								let t699: R<1> = R([vandq_u32(t697[0], t698[0])]);
								{
									res = R([vbslq_u32(t699[0], t637[0], res[0])]);
									live = R([vbicq_u32(live[0], t699[0])]);
								}
								let t700: R<1> = R([vbicq_u32(t697[0], t698[0])]);
								if any(&t700) {
									let t701: R<1> = R([vceqq_u32(x78[0], t8[0])]);
									let t702: R<1> = R([vandq_u32(t700[0], t701[0])]);
									{
										res = R([vbslq_u32(t702[0], t56[0], res[0])]);
										live = R([vbicq_u32(live[0], t702[0])]);
									}
								}
							}
							let t703: R<1> = R([vandq_u32(t675[0], live[0])]);
							if any(&t703) {
								let t704 = splat(1u32.wrapping_shl(x75 as u32));
								let t705: R<1> = R([vorrq_u32(x74[0], t704[0])]);
								x74 = R([vbslq_u32(t703[0], t705[0], x74[0])]);
								let t706: R<1> = R([vmulq_u32(t52[0], x80[0])]);
								let t707: R<1> = R([vaddq_u32(x4[0], t706[0])]);
								let t708 = words1(t707);
								stj_u32(t703, x78, |j| (x1 as *mut u8).add(t708[j] as usize * 1));
								let t709: R<1> = R([vaddq_u32(x80[0], t9[0])]);
								let t710: R<1> = R([vmulq_u32(t52[0], t709[0])]);
								let t711: R<1> = R([vaddq_u32(x4[0], t710[0])]);
								let t712 = words1(t711);
								stj_u32(t703, x79, |j| (x1 as *mut u8).add(t712[j] as usize * 1));
								let t713: R<1> = R([x77[0]]);
								let t714: R<1> = R([vaddq_u32(x80[0], t10[0])]);
								let t715: R<1> = R([vmulq_u32(t52[0], t714[0])]);
								let t716: R<1> = R([vaddq_u32(x4[0], t715[0])]);
								let t717 = words1(t716);
								stj_u32(t703, t713, |j| (x1 as *mut u8).add(t717[j] as usize * 1));
								let t718 = shr64(x77, 32u64 as u32);
								let t719: R<1> = R([t718[0]]);
								let t720: R<1> = R([vaddq_u32(x80[0], t648[0])]);
								let t721: R<1> = R([vmulq_u32(t52[0], t720[0])]);
								let t722: R<1> = R([vaddq_u32(x4[0], t721[0])]);
								let t723 = words1(t722);
								stj_u32(t703, t719, |j| (x1 as *mut u8).add(t723[j] as usize * 1));
							}
						}
						let t724: R<1> = R([vandq_u32(t667[0], live[0])]);
						let t725 = x75;
						x75 = x75.wrapping_add(1u32);
						t667 = R([vandq_u32(t667[0], live[0])]);
					}
					if any(&live) {
						let t726 = splat(7u32);
						let t727: R<1> = R([vaddq_u32(x21[0], t726[0])]);
						let t728: R<1> = R([vmulq_u32(t52[0], t727[0])]);
						let t729: R<1> = R([vaddq_u32(x4[0], t728[0])]);
						let t730 = words1(t729);
						stj_u32(live, x74, |j| (x1 as *mut u8).add(t730[j] as usize * 1));
						let t731: R<1> = R([vaddq_u32(x4[0], t82[0])]);
						let t732 = words1(t731);
						stj_u32(live, x22, |j| (x1 as *mut u8).add(t732[j] as usize * 1));
						res = R([vbslq_u32(live[0], t8[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `k0_item`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc9d8d950bb73c84(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: R<1>, x4: &mut [R<2>; 25], x5: &mut R<1>) -> R<1> {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i57debe07090db760(l, lid0, live, arg0, arg2);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = iedeb8262966b3b5c(l, lid0, live, x7);
	let t0 = ifaeaa7447b81b56f(l, lid0, live, x9);
	let t1 = i6874341529fc457a(l, lid0, live, x6, x9);
	let t2 = splat(2u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t4 = Z1;
	let t5: R<1> = R([vaddq_u32(t3[0], t4[0])]);
	let t6 = splat(4u32);
	let t7: R<1> = R([vmulq_u32(t6[0], t5[0])]);
	let t8 = splat(t0.wrapping_add(32u32.wrapping_mul(t1)));
	let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(x6 as *const u8, t10, 1);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t11[0], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0])]);
	let t12 = iea2b4a651cce46e4(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	let t13 = iota(0u32);
	let t14 = ix_on(live, t13);
	let t15 = ld_u64((t12.as_ptr() as *const u8) as *const u8, t14, 168);
	(*x4)[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t15[r], (*x4)[0][r])));
	let t16 = ix_on(live, t13);
	let t17 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(8) as *const u8, t16, 168);
	(*x4)[1] = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], (*x4)[1][r])));
	let t18 = ix_on(live, t13);
	let t19 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(16) as *const u8, t18, 168);
	(*x4)[2] = R(core::array::from_fn(|r| vbslq_u32(live[0], t19[r], (*x4)[2][r])));
	let t20 = ix_on(live, t13);
	let t21 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(24) as *const u8, t20, 168);
	(*x4)[3] = R(core::array::from_fn(|r| vbslq_u32(live[0], t21[r], (*x4)[3][r])));
	let t22 = ix_on(live, t13);
	let t23 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(32) as *const u8, t22, 168);
	(*x4)[4] = R(core::array::from_fn(|r| vbslq_u32(live[0], t23[r], (*x4)[4][r])));
	let t24 = ix_on(live, t13);
	let t25 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(40) as *const u8, t24, 168);
	(*x4)[5] = R(core::array::from_fn(|r| vbslq_u32(live[0], t25[r], (*x4)[5][r])));
	let t26 = ix_on(live, t13);
	let t27 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(48) as *const u8, t26, 168);
	(*x4)[6] = R(core::array::from_fn(|r| vbslq_u32(live[0], t27[r], (*x4)[6][r])));
	let t28 = ix_on(live, t13);
	let t29 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(56) as *const u8, t28, 168);
	(*x4)[7] = R(core::array::from_fn(|r| vbslq_u32(live[0], t29[r], (*x4)[7][r])));
	let t30 = ix_on(live, t13);
	let t31 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(64) as *const u8, t30, 168);
	(*x4)[8] = R(core::array::from_fn(|r| vbslq_u32(live[0], t31[r], (*x4)[8][r])));
	let t32 = ix_on(live, t13);
	let t33 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(72) as *const u8, t32, 168);
	(*x4)[9] = R(core::array::from_fn(|r| vbslq_u32(live[0], t33[r], (*x4)[9][r])));
	let t34 = ix_on(live, t13);
	let t35 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(80) as *const u8, t34, 168);
	(*x4)[10] = R(core::array::from_fn(|r| vbslq_u32(live[0], t35[r], (*x4)[10][r])));
	let t36 = ix_on(live, t13);
	let t37 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(88) as *const u8, t36, 168);
	(*x4)[11] = R(core::array::from_fn(|r| vbslq_u32(live[0], t37[r], (*x4)[11][r])));
	let t38 = ix_on(live, t13);
	let t39 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(96) as *const u8, t38, 168);
	(*x4)[12] = R(core::array::from_fn(|r| vbslq_u32(live[0], t39[r], (*x4)[12][r])));
	let t40 = ix_on(live, t13);
	let t41 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(104) as *const u8, t40, 168);
	(*x4)[13] = R(core::array::from_fn(|r| vbslq_u32(live[0], t41[r], (*x4)[13][r])));
	let t42 = ix_on(live, t13);
	let t43 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(112) as *const u8, t42, 168);
	(*x4)[14] = R(core::array::from_fn(|r| vbslq_u32(live[0], t43[r], (*x4)[14][r])));
	let t44 = ix_on(live, t13);
	let t45 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(120) as *const u8, t44, 168);
	(*x4)[15] = R(core::array::from_fn(|r| vbslq_u32(live[0], t45[r], (*x4)[15][r])));
	let t46 = ix_on(live, t13);
	let t47 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(128) as *const u8, t46, 168);
	(*x4)[16] = R(core::array::from_fn(|r| vbslq_u32(live[0], t47[r], (*x4)[16][r])));
	let t48 = ix_on(live, t13);
	let t49 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(136) as *const u8, t48, 168);
	(*x4)[17] = R(core::array::from_fn(|r| vbslq_u32(live[0], t49[r], (*x4)[17][r])));
	let t50 = ix_on(live, t13);
	let t51 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(144) as *const u8, t50, 168);
	(*x4)[18] = R(core::array::from_fn(|r| vbslq_u32(live[0], t51[r], (*x4)[18][r])));
	let t52 = ix_on(live, t13);
	let t53 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(152) as *const u8, t52, 168);
	(*x4)[19] = R(core::array::from_fn(|r| vbslq_u32(live[0], t53[r], (*x4)[19][r])));
	let t54 = ix_on(live, t13);
	let t55 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(160) as *const u8, t54, 168);
	(*x4)[20] = R(core::array::from_fn(|r| vbslq_u32(live[0], t55[r], (*x4)[20][r])));
	let t56 = iad27f547e8f12d89(l, lid0, live, x7, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	(*x4)[21] = R(core::array::from_fn(|r| vbslq_u32(live[0], t56[r], (*x4)[21][r])));
	let t57 = splat64(((x6.wrapping_add(384usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[22] = R(core::array::from_fn(|r| vbslq_u32(live[0], t57[r], (*x4)[22][r])));
	let t58 = splat64(((x6.wrapping_add(388usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[23] = R(core::array::from_fn(|r| vbslq_u32(live[0], t58[r], (*x4)[23][r])));
	let t59 = splat64(((x6.wrapping_add(392usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[24] = R(core::array::from_fn(|r| vbslq_u32(live[0], t59[r], (*x4)[24][r])));
	let t60 = ifaeaa7447b81b56f(l, lid0, live, x9);
	let t61 = i6874341529fc457a(l, lid0, live, x6, x9);
	let t62: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t63 = splat(1u32);
	let t64: R<1> = R([vaddq_u32(t62[0], t63[0])]);
	let t65: R<1> = R([vmulq_u32(t6[0], t64[0])]);
	let t66 = splat(t60.wrapping_add(32u32.wrapping_mul(t61)));
	let t67: R<1> = R([vaddq_u32(t66[0], t65[0])]);
	let t68 = ix_on(live, t67);
	res = ld_u32(x6 as *const u8, t68, 1);
	return res;
}

/// `ukl_sg_inclusive_sum`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcc264b50ac979e0(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	res = iaea1e11abd58ac4f(l, lid0, live, x0, x1);
	return res;
}

/// `anti_rows_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idce2665280f603ee(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `atoms_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcf3ff116d802510(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<2>) -> R<1> {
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
	't4: loop {
		if !true { break; }
		let t5 = splat(8u32);
		let t6: R<1> = R([vmulq_u32(t5[0], x8[0])]);
		let t7 = splat(x6);
		let t8: R<1> = R([vaddq_u32(t7[0], t6[0])]);
		let t9 = ix_on(live, t8);
		x9 = ld_u32(a0 as *const u8, t9, 1);
		let t10 = Z1;
		let t11: R<1> = R([vceqq_u32(x9[0], t10[0])]);
		let t12: R<1> = R([vandq_u32(t11[0], live[0])]);
		if any(&t12) {
			res = splat(4294967295u32);
			return res;
		}
		let t13 = splat(1u32);
		x10 = R([vsubq_u32(x9[0], t13[0])]);
		let t14: R<1> = R([vmulq_u32(t5[0], x8[0])]);
		let t15 = splat(x6);
		let t16: R<1> = R([vaddq_u32(t15[0], t14[0])]);
		let t17 = splat(4u32);
		let t18: R<1> = R([vaddq_u32(t16[0], t17[0])]);
		let t19 = ix_on(live, t18);
		let t20 = ld_u32(a0 as *const u8, t19, 1);
		let t21: R<1> = R([vceqq_u32(t20[0], x7[0])]);
		let t22 = splat(x3);
		let t23: R<1> = R([vcgeq_u32(x10[0], t22[0])]);
		let t24: R<1> = R([vandq_u32(t21[0], t23[0])]);
		let t25 = splat(x4);
		let t26: R<1> = R([vcltq_u32(x10[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t24[0], t26[0])]);
		let t28: R<1> = R([vandq_u32(live[0], t27[0])]);
		let mut t29: R<1> = t27;
		if any(&t28) {
			let t30 = splat(x3);
			let t31: R<1> = R([vsubq_u32(x10[0], t30[0])]);
			let t32: R<1>;
			let t33 = bits(&t28);
			if t33.count_ones() <= 2 {
				let t34 = core::mem::transmute::<R<1>, [u32; 8]>(t31);
				let mut t35 = [0u32; 8];
				let mut t36 = t33;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = i6d10e4035c4ab0cf(l, lid0, splat(u32::MAX), x0, t34[j], x1);
					t35[j] = vgetq_lane_u32::<0>(t37[0]);
				}
				t32 = core::mem::transmute::<[u32; 8], R<1>>(t35);
			} else {
				t32 = ic6c85442021b11c9(l, lid0, t28, x0, t31, x1);
			}
			t29 = R([vbslq_u32(t28[0], t32[0], t29[0])]);
		}
		let t38: R<1> = R([vandq_u32(t29[0], live[0])]);
		if any(&t38) {
			res = x10;
			return res;
		}
		let t39: R<1> = R([vaddq_u32(x8[0], t13[0])]);
		let t40 = splat(x5);
		x8 = R([vandq_u32(t39[0], t40[0])]);
	}
	res
}

/// `text_unicode`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd72bf3c478e7af9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: &mut R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t0 = splat(a0);
	let t1: R<1> = R([vcltq_u32(x2[0], t0[0])]);
	let t2 = ix_on(live, x2);
	let t3 = ld_u8(a1 as *const u8, t2, 1);
	let t4 = splat(123i32 as u32);
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t1[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = splat(1u32);
		let t9: R<1> = R([vaddq_u32(x2[0], t8[0])]);
		x3 = R([vbslq_u32(t7[0], t9[0], x3[0])]);
		x4 = R([vbslq_u32(t7[0], x3[0], x4[0])]);
		let mut t10 = t7;
		loop {
			let t11 = bits(&t10);
			if t11.count_ones() <= 2 {
				let mut t12 = t11;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut x4_j: u32 = t13[j];
					loop {
						let mut t14: bool = x4_j < a0;
						if t14 {
							t14 = ((a1.wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t14 { break; }
						let t15 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t16 = words1(x4);
					t16[j] = x4_j as u32;
					x4 = regs1(t16);
				}
				break;
			}
			let t17: R<1> = R([vcltq_u32(x4[0], t0[0])]);
			let t18 = ix_on(t10, x4);
			let t19 = ld_u8(a1 as *const u8, t18, 1);
			let t20 = splat(125i32 as u32);
			let t21: R<1> = R([vcneq_u32(t19[0], t20[0])]);
			let t22: R<1> = R([vandq_u32(t17[0], t21[0])]);
			t10 = R([vandq_u32(t10[0], t22[0])]);
			if !any(&t10) { break; }
			let t23: R<1> = R([vandq_u32(t10[0], live[0])]);
			let t24 = x4;
			x4 = R([vsubq_u32(x4[0], t23[0])]);
		}
		let t25: R<1> = R([vcltq_u32(x4[0], t0[0])]);
		let mut t26 = Z1;
		let t27: R<1> = R([vandq_u32(t7[0], t25[0])]);
		let t28: R<1> = R([vbicq_u32(t7[0], t25[0])]);
		{
			let t29: R<1> = R([vaddq_u32(x4[0], t8[0])]);
			t26 = R([vbslq_u32(t27[0], t29[0], t26[0])]);
		}
		{
			t26 = R([vbslq_u32(t28[0], x4[0], t26[0])]);
		}
		x5 = R([vbslq_u32(t7[0], t26[0], x5[0])]);
	}
	let t30: R<1> = R([vbicq_u32(live[0], t6[0])]);
	if any(&t30) {
		x3 = R([vbslq_u32(t30[0], x2[0], x3[0])]);
		let t31: R<1>;
		let t32 = bits(&t30);
		if t32.count_ones() <= 2 {
			let t33 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t34 = [0u32; 8];
			let mut t35 = t32;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), a1, t33[j], a0, 4u32);
				t34[j] = t36;
			}
			t31 = core::mem::transmute::<[u32; 8], R<1>>(t34);
		} else {
			let t37 = splat64(a1 as usize as u64);
			t31 = i10dfb54ebaf6a1b2(l, lid0, t30, t37, x2, t0, 4u32);
		}
		x5 = R([vbslq_u32(t30[0], t31[0], x5[0])]);
		x4 = R([vbslq_u32(t30[0], t31[0], x4[0])]);
		let t38 = splat(4294967295u32);
		let t39: R<1> = R([vceqq_u32(x4[0], t38[0])]);
		let t40: R<1> = R([vandq_u32(t30[0], t39[0])]);
		{
			res = R([vbslq_u32(t40[0], t38[0], res[0])]);
			live = R([vbicq_u32(live[0], t40[0])]);
		}
	}
	if any(&live) {
		let t41: R<1>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t45 = [0u32; 8];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), a1, t43[j], t44[j]);
				t45[j] = t47;
			}
			t41 = core::mem::transmute::<[u32; 8], R<1>>(t45);
		} else {
			let t48 = splat64(a1 as usize as u64);
			t41 = i44b6451f94dd9343(l, lid0, live, t48, x3, x4);
		}
		x6 = t41;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x5[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t49 = splat(4294967295u32);
		let t50: R<1> = R([vceqq_u32(x6[0], t49[0])]);
		let t51: R<1> = R([vandq_u32(live[0], t50[0])]);
		{
			res = R([vbslq_u32(t51[0], t49[0], res[0])]);
			live = R([vbicq_u32(live[0], t51[0])]);
		}
		if any(&live) {
			let t52 = splat(55296u32);
			let t53: R<1> = R([vcgeq_u32(x6[0], t52[0])]);
			let t54 = splat(56320u32);
			let t55: R<1> = R([vcltq_u32(x6[0], t54[0])]);
			let t56: R<1> = R([vandq_u32(t53[0], t55[0])]);
			let t57 = splat(1u32);
			let t58: R<1> = R([vaddq_u32(x5[0], t57[0])]);
			let t59: R<1> = R([vcltq_u32(t58[0], t0[0])]);
			let t60: R<1> = R([vandq_u32(t56[0], t59[0])]);
			let t61 = ix_on(live, x5);
			let t62 = ld_u8(a1 as *const u8, t61, 1);
			let t63 = splat(92i32 as u32);
			let t64: R<1> = R([vceqq_u32(t62[0], t63[0])]);
			let t65: R<1> = R([vandq_u32(t60[0], t64[0])]);
			let t66: R<1> = R([vaddq_u32(x5[0], t57[0])]);
			let t67 = ix_on(live, t66);
			let t68 = ld_u8(a1 as *const u8, t67, 1);
			let t69 = splat(117i32 as u32);
			let t70: R<1> = R([vceqq_u32(t68[0], t69[0])]);
			let t71: R<1> = R([vandq_u32(t65[0], t70[0])]);
			let t72: R<1> = R([vandq_u32(live[0], t71[0])]);
			if any(&t72) {
				let t73 = splat(2u32);
				let t74: R<1> = R([vaddq_u32(x5[0], t73[0])]);
				let t75: R<1>;
				let t76 = bits(&t72);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<1>, [u32; 8]>(t74);
					let mut t78 = [0u32; 8];
					let mut t79 = t76;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), a1, t77[j], a0, 4u32);
						t78[j] = t80;
					}
					t75 = core::mem::transmute::<[u32; 8], R<1>>(t78);
				} else {
					let t81 = splat64(a1 as usize as u64);
					t75 = i10dfb54ebaf6a1b2(l, lid0, t72, t81, t74, t0, 4u32);
				}
				x7 = t75;
				let t82: R<1> = R([vceqq_u32(x7[0], t49[0])]);
				let mut t83 = Z1;
				let t84: R<1> = R([vandq_u32(t72[0], t82[0])]);
				let t85: R<1> = R([vbicq_u32(t72[0], t82[0])]);
				{
					t83 = R([vbslq_u32(t84[0], t49[0], t83[0])]);
				}
				if any(&t85) {
					let t86: R<1> = R([vaddq_u32(x5[0], t73[0])]);
					let t87: R<1>;
					let t88 = bits(&t85);
					if t88.count_ones() <= 2 {
						let t89 = core::mem::transmute::<R<1>, [u32; 8]>(t86);
						let t90 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut t91 = [0u32; 8];
						let mut t92 = t88;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), a1, t89[j], t90[j]);
							t91[j] = t93;
						}
						t87 = core::mem::transmute::<[u32; 8], R<1>>(t91);
					} else {
						let t94 = splat64(a1 as usize as u64);
						t87 = i44b6451f94dd9343(l, lid0, t85, t94, t86, x7);
					}
					t83 = R([vbslq_u32(t85[0], t87[0], t83[0])]);
				}
				x8 = t83;
				let t95: R<1> = R([vcgeq_u32(x8[0], t54[0])]);
				let t96 = splat(57344u32);
				let t97: R<1> = R([vcltq_u32(x8[0], t96[0])]);
				let t98: R<1> = R([vandq_u32(t95[0], t97[0])]);
				let t99: R<1> = R([vandq_u32(t72[0], t98[0])]);
				if any(&t99) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t99[0], x7[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
					let t100: R<1> = R([vsubq_u32(x6[0], t52[0])]);
					let t101: R<1> = R([vshlq_u32(t100[0], vdupq_n_s32((10u32 & 31) as i32))]);
					let t102 = splat(65536u32);
					let t103: R<1> = R([vaddq_u32(t102[0], t101[0])]);
					let t104: R<1> = R([vsubq_u32(x8[0], t54[0])]);
					let t105: R<1> = R([vaddq_u32(t103[0], t104[0])]);
					res = R([vbslq_u32(t99[0], t105[0], res[0])]);
					live = R([vbicq_u32(live[0], t99[0])]);
				}
			}
			if any(&live) {
				let t106: R<1>;
				let t107 = bits(&live);
				if t107.count_ones() <= 2 {
					let t108 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut t109 = [0u32; 8];
					let mut t110 = t107;
					while t110 != 0 {
						let j = t110.trailing_zeros() as usize;
						t110 &= t110 - 1;
						let t111 = i79dee5d0bcb56b80(l, lid0, splat(u32::MAX), t108[j]);
						t109[j] = if t111 { u32::MAX } else { 0 };
					}
					t106 = core::mem::transmute::<[u32; 8], R<1>>(t109);
				} else {
					t106 = i917c19a67cad7346(l, lid0, live, x6);
				}
				let mut t112 = Z1;
				let t113: R<1> = R([vandq_u32(live[0], t106[0])]);
				let t114: R<1> = R([vbicq_u32(live[0], t106[0])]);
				{
					t112 = R([vbslq_u32(t113[0], x6[0], t112[0])]);
				}
				{
					t112 = R([vbslq_u32(t114[0], t49[0], t112[0])]);
				}
				res = R([vbslq_u32(live[0], t112[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `parts_put`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd78f41517331159(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(336u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4 = words1(t3);
	stj_u64(live, x2, |j| (x0 as *mut u8).add(t4[j] as usize * 1));
}

/// `wave_filter_scan_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iddaebe3e2d5d900a(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_f16_checkpoint`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide9609e8fea1c079(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<2> {
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	x3 = ie7b0a19cc4546f6b(l, lid0, live, x0, x1, 3u32);
	let t0: R<1> = R([vshlq_u32(x2[0], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))]);
	x4 = id5fca817e27ac488(l, lid0, live, x0, x1, 4u32, t0);
	let t1 = splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32));
	let t2: R<1> = R([vandq_u32(x2[0], t1[0])]);
	let t3: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t4 = id54357cdfcf8d192(l, lid0, live, x0, x1, x4, t3, 8u32);
	let t5 = i021962cfc8765814(l, lid0, live, x3);
	res = t4 & t5;
	return res;
}

/// `wave_head_claim_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide9c348f86fc9505(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x28: u32 = 0;
	let [mut x19, mut x20, mut x23, mut x24, mut x25, mut x26, mut x27, mut x30, mut x31, mut x32, mut x33, mut x34] = [Z1; 12];
	let mut x29 = Z2;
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
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = splat64(x15 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32(x15 as *const u8, t14, 1);
		let t16: R<1> = R([vshlq_u32(t15[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t17 = splat(6u32);
		let t18: R<1> = R([vcneq_u32(t16[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		{
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			x17 = (arg2 as *const u32).read_unaligned();
			x18 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			x19 = i2aa5136ac93be583(l, lid0, live, x11, x14, x15, t0, x17);
			let t20 = splat64(x15 as usize as u64);
			let t21 = Z1;
			let t22 = i5eb6b67aede8ef98(l, lid0, live, t20, t0, t21);
			let t23 = ix_on(live, t22);
			let t24 = ld_u32(x15 as *const u8, t23, 1);
			let t25 = splat64(x11 as usize as u64);
			x20 = i1a84fe774798b209(l, lid0, live, t25, t24, x17);
			x21 = (x16.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub(1u32);
			let t26 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t27 = i0b6ac3606c4febd2(l, lid0, live, arg1, t26, 5u32, x18);
			let t28 = splat64(x15 as usize as u64);
			let t29 = splat(2u32);
			let t30 = i5eb6b67aede8ef98(l, lid0, live, t28, t0, t29);
			let t31 = ix_on(live, t30);
			x23 = ld_u32(x15 as *const u8, t31, 1);
			let t32 = i4ea844f3aceed192(l, lid0, live, x11, x14, x15, t0, x17);
			let t33 = splat(4294967295u32);
			x24 = R([vcneq_u32(t32[0], t33[0])]);
			x25 = ic982afd408b30615(l, lid0, live, x11, x14, x15, t0, x17, x18);
			let t34 = ifb786e3c6795291d(l, lid0, live, arg0, x11, x12, x13, x14, t27.as_ptr(), x15, t0, x20, x25);
			let t35 = splat(x21);
			x26 = R([vandq_u32(t34[0], t35[0])]);
			x27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			x28 = 0u32;
			let mut t36 = live;
			let mut t37 = Z1;
			loop {
				let t38 = splat(if x28 <= x21 { u32::MAX } else { 0 });
				t36 = R([vandq_u32(vbicq_u32(t36[0], t37[0]), t38[0])]);
				if !any(&t36) { break; }
				let t39 = splat(16u32);
				let t40: R<1> = R([vmulq_u32(t39[0], x26[0])]);
				let t41: R<1> = R([t40[0]]);
				let t42 = splat64(x16.wrapping_add(384usize) as usize as u64) + cat_w(t41, Z1);
				x29 = cat_w(lo(t42), hi(t42));
				let t43 = addrs_w(x29, t36);
				let t44: R<1>;
				let t45 = bits(&t36);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<2>, [u32; 16]>(x29);
					let mut t47 = [0u32; 8];
					let mut t48 = t45;
					while t48 != 0 {
						let j = t48.trailing_zeros() as usize;
						t48 &= t48 - 1;
						let t49 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8);
						t47[j] = t49;
					}
					t44 = core::mem::transmute::<[u32; 8], R<1>>(t47);
				} else {
					t44 = i37864869d0862691(l, lid0, t36, x29);
				}
				x30 = t44;
				let t50: R<1> = R([vceqq_u32(x30[0], t21[0])]);
				let t51: R<1> = R([vandq_u32(t36[0], t50[0])]);
				{
					let t52 = iota(x10.wrapping_add(1u32));
					let t53 = ifa235788f3a6c942(l, lid0, t51, x29, t21, t52);
					x30 = R([vbslq_u32(t51[0], t53[0], x30[0])]);
				}
				let t54: R<1> = R([vceqq_u32(x30[0], t21[0])]);
				let t55: R<1> = R([vandq_u32(t36[0], t54[0])]);
				if any(&t55) {
					let t56 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					x27 = R([vbslq_u32(t55[0], t56[0], x27[0])]);
					t37 = R([vorrq_u32(t37[0], t55[0])]);
				}
				let t57: R<1> = R([vbicq_u32(vandq_u32(t36[0], live[0]), t37[0])]);
				if any(&t57) {
					let t58 = splat(1u32);
					let t59: R<1> = R([vsubq_u32(x30[0], t58[0])]);
					let t60 = ife332f7f4a291d99(l, lid0, t57, arg0, x11, x12, x13, x14, t27.as_ptr(), x15, t0, x20, x25, t59, x17, x18);
					let t61: R<1> = R([vandq_u32(t57[0], t60[0])]);
					if any(&t61) {
						t37 = R([vorrq_u32(t37[0], t61[0])]);
					}
					let t62: R<1> = R([vbicq_u32(vandq_u32(t57[0], live[0]), t37[0])]);
					if any(&t62) {
						let t63: R<1> = R([vaddq_u32(x26[0], t58[0])]);
						let t64 = splat(x21);
						let t65: R<1> = R([vandq_u32(t63[0], t64[0])]);
						x26 = R([vbslq_u32(t62[0], t65[0], x26[0])]);
					}
				}
				let t66: R<1> = R([vbicq_u32(vandq_u32(t36[0], live[0]), t37[0])]);
				let t67 = x28;
				x28 = x28.wrapping_add(1u32);
			}
			let t68: R<1> = R([vandq_u32(live[0], x24[0])]);
			{
				let t69 = splat(4u32);
				let t70: R<1> = R([vmulq_u32(t69[0], x26[0])]);
				let t71 = splat(1u32);
				let t72: R<1> = R([vaddq_u32(t70[0], t71[0])]);
				let t73: R<1> = R([vmulq_u32(t69[0], t72[0])]);
				let t74: R<1> = R([t73[0]]);
				let t75 = splat64(x16.wrapping_add(384usize) as usize as u64) + cat_w(t74, Z1);
				let t76 = cat_w(lo(t75), hi(t75));
				let t77 = i6f740536c8e71488(l, lid0, t68, t76, x23);
				x31 = R([vbslq_u32(t68[0], x27[0], x31[0])]);
			}
			let t78: R<1> = R([vbicq_u32(live[0], x24[0])]);
			if any(&t78) {
				let t79 = splat(2147483647u32);
				x32 = R([vandq_u32(x25[0], t79[0])]);
				let t80 = splat(x18.wrapping_mul(8u32));
				let t81: R<1> = R([vaddq_u32(t80[0], x32[0])]);
				let t82: R<1>;
				let t83 = bits(&t78);
				if t83.count_ones() <= 2 {
					let t84 = core::mem::transmute::<R<1>, [u32; 8]>(t81);
					let mut t85 = [0u32; 8];
					let mut t86 = t83;
					while t86 != 0 {
						let j = t86.trailing_zeros() as usize;
						t86 &= t86 - 1;
						let t87 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x14, t84[j]);
						t85[j] = if t87 { u32::MAX } else { 0 };
					}
					t82 = core::mem::transmute::<[u32; 8], R<1>>(t85);
				} else {
					let t88 = splat64(x14 as usize as u64);
					t82 = i34384edc517d1117(l, lid0, t78, t88, t81);
				}
				x33 = t82;
				let t89: R<1> = R([vandq_u32(t78[0], x33[0])]);
				if any(&t89) {
					let t90 = splat(4u32);
					let t91: R<1> = R([vmulq_u32(t90[0], x26[0])]);
					let t92: R<1> = R([vaddq_u32(t91[0], t29[0])]);
					let t93: R<1> = R([vmulq_u32(t90[0], t92[0])]);
					let t94 = i91f8736d44ce3acf(l, lid0, t89, arg0, x11, x14, t27.as_ptr(), x15, x10);
					let t95: R<1> = R([t94[0]]);
					let t96: R<1> = R([vsubq_u32(t33[0], t95[0])]);
					let t97: R<1> = R([t93[0]]);
					let t98 = splat64(x16.wrapping_add(384usize) as usize as u64) + cat_w(t97, Z1);
					let t99 = cat_w(lo(t98), hi(t98));
					let t100 = i44b6f6fa60418a4c(l, lid0, t89, t99, t96);
				}
				let t101: R<1> = R([vandq_u32(t78[0], x33[0])]);
				let mut t102: R<1> = x33;
				if any(&t101) {
					let t103: R<2>;
					let t104 = bits(&t101);
					if t104.count_ones() <= 2 {
						let mut t105 = [0u32; 16];
						let mut t106 = t104;
						while t106 != 0 {
							let j = t106.trailing_zeros() as usize;
							t106 &= t106 - 1;
							let t107 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t108: u64 = t107 as usize as u64;
							t105[j] = t108 as u32;
							t105[8 + j] = (t108 >> 32) as u32;
						}
						t103 = core::mem::transmute::<[u32; 16], R<2>>(t105);
					} else {
						let t109 = i23fa898e87babca6(l, lid0, t101, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t103 = splat64(t109 as usize as u64);
					}
					let t110 = i364642b83bd1dc2e(l, lid0, t101, arg0, x11, x12, x13, x14, t27.as_ptr(), x15, x10, x20, t103, x32);
					let t111: R<1> = R([vcneq_u32(t110[0], t33[0])]);
					t102 = R([vbslq_u32(t101[0], t111[0], t102[0])]);
				}
				x34 = t102;
				let t112: R<1> = R([vmvnq_u32(x34[0])]);
				let t113: R<1> = R([vandq_u32(x27[0], t112[0])]);
				let t114: R<1> = R([vandq_u32(t78[0], t113[0])]);
				let mut t115: R<1> = t113;
				if any(&t114) {
					let t116: R<1> = R([vceqq_u32(x19[0], t33[0])]);
					let t117: R<1> = R([vbicq_u32(t114[0], t116[0])]);
					let mut t118: R<1> = t116;
					if any(&t117) {
						let t119 = i0e28ff9efa0e842f(l, lid0, t117, arg0, x11, x12, x13, x14, t27.as_ptr(), x15, x10, x20, x19);
						let t120: R<1> = R([vcneq_u32(t119[0], t33[0])]);
						let t121 = splat(0i32 as u32);
						let t122: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x23[0]), vreinterpretq_s32_u32(t121[0]))]);
						let t123: R<1> = R([vshrq_n_u32::<31>(t120[0])]);
						let t124: R<1> = R([vshrq_n_u32::<31>(t122[0])]);
						let t125: R<1> = R([vceqq_u32(t123[0], t124[0])]);
						t118 = R([vbslq_u32(t117[0], t125[0], t118[0])]);
					}
					t115 = R([vbslq_u32(t114[0], t118[0], t115[0])]);
				}
				x31 = R([vbslq_u32(t78[0], t115[0], x31[0])]);
			}
			let t126: R<1> = R([vmvnq_u32(x31[0])]);
			let t127: R<1> = R([vandq_u32(live[0], t126[0])]);
			{
				let t128: R<1>;
				let t129 = bits(&t127);
				if t129.count_ones() <= 2 {
					let mut t130 = [0u32; 8];
					let mut t131 = t129;
					while t131 != 0 {
						let j = t131.trailing_zeros() as usize;
						t131 &= t131 - 1;
						let t132 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x10.wrapping_add(j as u32), 3u32);
						t130[j] = t132;
					}
					t128 = core::mem::transmute::<[u32; 8], R<1>>(t130);
				} else {
					let t133 = splat64(x15 as usize as u64);
					t128 = i5eb6b67aede8ef98(l, lid0, t127, t133, t0, t12);
				}
				let t134 = splat(1879048191u32);
				let t135 = words1(t128);
				stj_u32(t127, t134, |j| (x15 as *mut u8).add(t135[j] as usize * 1));
			}
		}
	}
}

/// `phase_dscan`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idec5723a36beba07(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, arg8_x4: *const u8) {
	let mut x5: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x6, mut x9, mut x10_0, mut x10_8] = [Z2; 4];
	let mut live = splat(u32::MAX);
	let t0 = i31094903b6b44f74(l, lid0, splat(u32::MAX), x0);
	x5 = t0.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	let t1 = splat64(0u64);
	x6 = t1;
	x7 = 0u32;
	loop {
		if !(x7 < x5) { break; }
		x8 = x2.wrapping_add(x7);
		let t2 = iota(x8);
		let t3 = splat(x5);
		let t4: R<1> = R([vcltq_u32(t2[0], t3[0])]);
		let mut t5 = Z2;
		let t6: R<1> = R([vmvnq_u32(t4[0])]);
		if any(&t4) {
			let t7: R<2>;
			if (8u32) == 8u32 && ((x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t4) {
				let t8 = ((x1 as *const *const u8).read_unaligned() as *const u8).add((x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned()) as usize) * 1);
				let t9 = vld2q_u32((t8 as *const u32).add(0));
				t7 = R([t9.0, t9.1]);
			} else {
				let mut t10 = Z2;
				if ((x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t4) {
					let t11 = ((x1 as *const *const u8).read_unaligned() as *const u8).add((x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned()) as usize) * 1);
					let t12 = (8u32 as usize) * 1;
					t10 = ldj_u64(|j| t11.add(j * t12) as *const u8);
				} else {
					let t13: R<1> = R([vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
					let t14 = ix_on(t4, t13);
					t10 = ld_u64((x1 as *const *const u8).read_unaligned() as *const u8, t14, 1);
				}
				t7 = t10;
			}
			t5 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], t5[r])));
		}
		{
			t5 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t1[r], t5[r])));
		}
		x9 = t5;
		let t15 = i39744ced93c9e87a(l, lid0, x9, x2, x3, arg8_x4);
		let t16 = iota(0u32);
		x10_0 = ld_u64((t15.as_ptr() as *const u8) as *const u8, t16, 16);
		x10_8 = ld_u64((t15.as_ptr() as *const u8).wrapping_add(8) as *const u8, t16, 16);
		if (((x8) as u64 + 7) <= u32::MAX as u64 && ((x8) as u64) >= ((x5) as u64)) {
		} else if ((x8) as u64 + 7) < ((x5) as u64) {
			let t17 = x6 + x10_0;
			let t18: R<1> = R([vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
			let t19 = words1(t18);
			stjf_u64(t17, |j| ((x1 as *const *const u8).read_unaligned() as *mut u8).add(t19[j] as usize * 1));
		} else {
			let t20 = splat(x5);
			let t21: R<1> = R([vcltq_u32(t2[0], t20[0])]);
			let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
			{
				let t23 = x6 + x10_0;
				let t24: R<1> = R([vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
				let t25 = words1(t24);
				stj_u64(t22, t23, |j| ((x1 as *const *const u8).read_unaligned() as *mut u8).add(t25[j] as usize * 1));
			}
		}
		x6 = x6 + x10_8;
		x7 = x7.wrapping_add(x3);
	}
	if (((x2) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 7))) {
		return;
	} else {
		let t26 = iota(x2);
		let t27 = Z1;
		let t28: R<1> = R([vcneq_u32(t26[0], t27[0])]);
		let t29: R<1> = R([vandq_u32(live[0], t28[0])]);
		{
			live = R([vbicq_u32(live[0], t29[0])]);
		}
		if any(&live) {
			let t30 = core::mem::transmute::<R<2>, [u32; 16]>(x6);
			let t31 = bits(&live);
			if t31 != 0 { let j = 31 - t31.leading_zeros() as usize; ((x1 as *const *const u8).read_unaligned().wrapping_add(((x1.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x5)) as u64) as usize) as *mut u64).write_unaligned((t30[8 + j] as u64) << 32 | t30[j] as u64); }
			let t32 = core::mem::transmute::<R<2>, [u32; 16]>(x6);
			let t33 = bits(&live);
			if t33 != 0 { let j = 31 - t33.leading_zeros() as usize; ((x0 as *const *const u8).read_unaligned().wrapping_add(40usize) as *mut u64).write_unaligned((t32[8 + j] as u64) << 32 | t32[j] as u64); }
		}
	}
}

/// `state_live`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idef096152e91649b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = i97dca44da4d3ad58(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4 = i8606449c724b172b(l, lid0, t2, x0, x3);
		let t5 = ib9cf2bbef2c9adbc(l, lid0, t2, x0, x1, x3, t4.as_ptr() as *const u8, 0u32, x2);
		t3 = R([vbslq_u32(t2[0], t5[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `enc_row`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf0e54a19bd5efd7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(176usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(72usize).wrapping_add(84usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(72usize).wrapping_add(64usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add((a1.wrapping_add(4u32.wrapping_mul(a2.wrapping_add(x1).wrapping_mul(a3).wrapping_add(x2))) as u64) as usize) as *const u32).read_unaligned().checked_rem(a3).unwrap_or(0);
	return res;
}

/// `ukl_atomic_cas`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf5b6583818d6bfe(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 8];
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t1[j] != 0 { t0[j] = AtomicU32::from_ptr(x0 as *mut u32).compare_exchange(x1 as u32, x2 as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	return res;
}

/// `wv_count_before`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idff00d8c87d122da(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: u32, x8: R<1>, x9: R<1>) -> R<2> {
	let [mut x10, mut x11] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x4 as usize as u64);
	x10 = i5fc9e3d704c246fd(l, lid0, live, t0, x9, 2u32);
	x11 = i62b564457a3b474a(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x10);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vceqq_u32(x11[0], t1[0])]);
	let mut t3 = Z2;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6 = splat64(0i64 as u64);
		t3 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t6[r], t3[r])));
	}
	if any(&t5) {
		let t7: R<1>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x1, t9[j]);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			let t13 = splat64(x1 as usize as u64);
			t7 = i6b371e870e33c626(l, lid0, t5, t13, x8);
		}
		let t14 = splat64(arg0 as usize as u64);
		let t15 = ie66e47c31f67939d(l, lid0, t5, t14, x10, x11, t7);
		t3 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t15[r], t3[r])));
	}
	res = t3;
	return res;
}

