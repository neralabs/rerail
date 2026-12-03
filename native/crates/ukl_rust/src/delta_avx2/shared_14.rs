//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `ch_lower`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c68274171600973(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(176usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(180usize) as *const u32).read_unaligned();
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
	let t0 = i1af02db21e05b0fe(l, lid0, live, x0, x2);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = Z1;
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = splat(a0);
		let t6 = iota(x2);
		let t7 = Z1;
		x5 = ic1a56cf9cc48f4da(l, lid0, live, x0, t5, t6, t7);
		let t8 = splat(1u32);
		x6 = ic1a56cf9cc48f4da(l, lid0, live, x0, t5, t6, t8);
		let t9 = splat(2u32);
		x7 = ic1a56cf9cc48f4da(l, lid0, live, x0, t5, t6, t9);
		x8 = i2f46a30204957e2b(l, lid0, live, x0, x1, x5, x6);
		let t10: R<2>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 16];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 23u32);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			let t16 = i33c18fc931fb820f(l, lid0, live, x1, 23u32);
			t10 = splat64(t16 as u64);
		}
		x9 = t10;
		let t17: R<2>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let mut t19 = [0u32; 16];
			let mut t20 = t18;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 22u32);
				let t22: u64 = t21 as u64;
				t19[j] = t22 as u32;
				t19[8 + j] = (t22 >> 32) as u32;
			}
			t17 = core::mem::transmute::<[u32; 16], R<2>>(t19);
		} else {
			let t23 = i33c18fc931fb820f(l, lid0, live, x1, 22u32);
			t17 = splat64(t23 as u64);
		}
		x10 = t17;
		x11 = t1;
		x12 = t1;
		x13 = t7;
		x14 = t7;
		x15 = 1i32 != 0;
		let t24 = splat64(0i64 as u64);
		x16 = t24;
		x17 = t24;
		let t25 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x18 = i815d2541ed14d357(l, lid0, live, x0, x5, x6, t25, t24, t24);
		let mut t26 = live;
		loop {
			let t27: R<1> = R([vcneq_u32(x18[0], t1[0])]);
			t26 = R([vandq_u32(t26[0], t27[0])]);
			if !any(&t26) { break; }
			x16 = ibe0425f2631d71c8(l, lid0, t26, x0, x18);
			x17 = i37da0f39837951a2(l, lid0, t26, x0, x18);
			x15 = 0i32 != 0;
			let t28 = splat(a1);
			let t29 = splat(4u32);
			let t30 = ic1a56cf9cc48f4da(l, lid0, t26, x0, t28, x18, t29);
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
			let t40 = splat(if x15 { u32::MAX } else { 0 });
			x18 = i815d2541ed14d357(l, lid0, t39, x0, x5, x6, t40, x16, x17);
		}
		let t41: R<1> = R([vmvnq_u32(x8[0])]);
		let t42: R<1> = R([vaddq_u32(x14[0], t8[0])]);
		let t43 = splat(x3);
		let t44: R<1> = R([vceqq_u32(t43[0], t42[0])]);
		x19 = R([vandq_u32(t41[0], t44[0])]);
		let t45 = splat64(((-1i32) as i64) as u64);
		let t46 = splat64(((-1i32) as i64) as u64);
		x20 = i880e8f0894358d2a(l, lid0, live, x0, x5, x6, t45, t46);
		let t47: R<1> = R([x5[0]]);
		let t48: R<1> = R([vaddq_u32(x4[0], t7[0])]);
		let t49 = words1(t48);
		stj_u32(live, t47, |j| (x1 as *mut u8).add(t49[j] as usize * 1));
		let t50: R<1> = R([x6[0]]);
		let t51 = splat(4u32);
		let t52: R<1> = R([vaddq_u32(x4[0], t51[0])]);
		let t53 = words1(t52);
		stj_u32(live, t50, |j| (x1 as *mut u8).add(t53[j] as usize * 1));
		let t54: R<1> = R([x7[0]]);
		let t55 = splat(8u32);
		let t56: R<1> = R([vaddq_u32(x4[0], t55[0])]);
		let t57 = words1(t56);
		stj_u32(live, t54, |j| (x1 as *mut u8).add(t57[j] as usize * 1));
		let t58 = i7992184f09b44934(l, lid0, live, x0, x5);
		let t59 = splat(12u32);
		let t60: R<1> = R([vaddq_u32(x4[0], t59[0])]);
		let t61 = words1(t60);
		stj_u32(live, t58, |j| (x1 as *mut u8).add(t61[j] as usize * 1));
		let t62 = splat(16u32);
		let t63: R<1> = R([vaddq_u32(x4[0], t62[0])]);
		let t64 = words1(t63);
		stj_u32(live, x12, |j| (x1 as *mut u8).add(t64[j] as usize * 1));
		let mut t65 = Z1;
		let t66: R<1> = R([vandq_u32(live[0], x8[0])]);
		let t67: R<1> = R([vbicq_u32(live[0], x8[0])]);
		{
			t65 = R([vbslq_u32(t66[0], t7[0], t65[0])]);
		}
		{
			let mut t68 = Z1;
			let t69: R<1> = R([vandq_u32(t67[0], x19[0])]);
			let t70: R<1> = R([vbicq_u32(t67[0], x19[0])]);
			{
				t68 = R([vbslq_u32(t69[0], t9[0], t68[0])]);
			}
			{
				t68 = R([vbslq_u32(t70[0], t8[0], t68[0])]);
			}
			t65 = R([vbslq_u32(t67[0], t68[0], t65[0])]);
		}
		let t71 = splat(20u32);
		let t72: R<1> = R([vaddq_u32(x4[0], t71[0])]);
		let t73 = words1(t72);
		stj_u32(live, t65, |j| (x1 as *mut u8).add(t73[j] as usize * 1));
		let mut t74 = Z1;
		let t75: R<1> = R([vandq_u32(live[0], x19[0])]);
		let t76: R<1> = R([vbicq_u32(live[0], x19[0])]);
		{
			t74 = R([vbslq_u32(t75[0], t8[0], t74[0])]);
		}
		{
			t74 = R([vbslq_u32(t76[0], t7[0], t74[0])]);
		}
		let t77: R<1> = R([vaddq_u32(x13[0], t74[0])]);
		let t78 = splat(24u32);
		let t79: R<1> = R([vaddq_u32(x4[0], t78[0])]);
		let t80 = words1(t79);
		stj_u32(live, t77, |j| (x1 as *mut u8).add(t80[j] as usize * 1));
		let t81 = splat(28u32);
		let t82: R<1> = R([vaddq_u32(x4[0], t81[0])]);
		let t83 = words1(t82);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t83[j] as usize * 1));
		let t84 = splat(32u32);
		let t85: R<1> = R([vaddq_u32(x4[0], t84[0])]);
		let t86 = words1(t85);
		stj_u32(live, x20, |j| (x1 as *mut u8).add(t86[j] as usize * 1));
		let t87 = splat(36u32);
		let t88: R<1> = R([vaddq_u32(x4[0], t87[0])]);
		let t89 = words1(t88);
		stj_u32(live, t6, |j| (x1 as *mut u8).add(t89[j] as usize * 1));
		let t90 = splat(40u32);
		let t91: R<1> = R([vaddq_u32(x4[0], t90[0])]);
		let t92 = splat(x3);
		let t93 = words1(t91);
		stj_u32(live, t92, |j| (x1 as *mut u8).add(t93[j] as usize * 1));
		let t94 = splat(44u32);
		let t95: R<1> = R([vaddq_u32(x4[0], t94[0])]);
		let t96 = words1(t95);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t96[j] as usize * 1));
		x21 = t59;
		x22 = t7;
		x23 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x25 = t24;
		x26 = t24;
		let t97: R<1> = R([vandq_u32(live[0], x19[0])]);
		if any(&t97) {
			let t98: R<1> = R([vmulq_u32(t51[0], x21[0])]);
			let t99: R<1> = R([vaddq_u32(x4[0], t98[0])]);
			let t100 = splat(7u32);
			let t101 = words1(t99);
			stj_u32(t97, t100, |j| (x1 as *mut u8).add(t101[j] as usize * 1));
			let t102: R<1> = R([x7[0]]);
			let t103: R<1> = R([vaddq_u32(x21[0], t8[0])]);
			let t104: R<1> = R([vmulq_u32(t51[0], t103[0])]);
			let t105: R<1> = R([vaddq_u32(x4[0], t104[0])]);
			let t106 = words1(t105);
			stj_u32(t97, t102, |j| (x1 as *mut u8).add(t106[j] as usize * 1));
			let t107: R<1> = R([vaddq_u32(x21[0], t9[0])]);
			let t108: R<1> = R([vmulq_u32(t51[0], t107[0])]);
			let t109: R<1> = R([vaddq_u32(x4[0], t108[0])]);
			let t110 = words1(t109);
			stj_u32(t97, x20, |j| (x1 as *mut u8).add(t110[j] as usize * 1));
			let t111 = splat(3u32);
			let t112: R<1> = R([vaddq_u32(x21[0], t111[0])]);
			let t113: R<1> = R([vmulq_u32(t51[0], t112[0])]);
			let t114: R<1> = R([vaddq_u32(x4[0], t113[0])]);
			let t115 = splat(511u32);
			let t116 = words1(t114);
			stj_u32(t97, t115, |j| (x1 as *mut u8).add(t116[j] as usize * 1));
			let t117: R<1> = R([vaddq_u32(x21[0], t51[0])]);
			let t118: R<1> = R([vmulq_u32(t51[0], t117[0])]);
			let t119: R<1> = R([vaddq_u32(x4[0], t118[0])]);
			let t120 = words1(t119);
			stj_u32(t97, t1, |j| (x1 as *mut u8).add(t120[j] as usize * 1));
			let t121 = splat(5u32);
			let t122: R<1> = R([vaddq_u32(x21[0], t121[0])]);
			let t123: R<1> = R([vmulq_u32(t51[0], t122[0])]);
			let t124: R<1> = R([vaddq_u32(x4[0], t123[0])]);
			let t125 = words1(t124);
			stj_u32(t97, t1, |j| (x1 as *mut u8).add(t125[j] as usize * 1));
			let t126 = splat(6u32);
			let t127: R<1> = R([vaddq_u32(x21[0], t126[0])]);
			let t128: R<1> = R([vmulq_u32(t51[0], t127[0])]);
			let t129: R<1> = R([vaddq_u32(x4[0], t128[0])]);
			let t130 = words1(t129);
			stj_u32(t97, t7, |j| (x1 as *mut u8).add(t130[j] as usize * 1));
			x27 = t7;
			x28 = 0u32;
			let mut t131 = t97;
			loop {
				let t132 = splat(x28);
				let t133: R<1> = R([vcltq_u32(t132[0], x20[0])]);
				t131 = R([vandq_u32(t131[0], t133[0])]);
				if !any(&t131) { break; }
				let t134 = splat64(((-1i32) as i64) as u64);
				let t135 = splat64(((-1i32) as i64) as u64);
				let t136 = splat(x28);
				x29 = icfb1efb1c5c51427(l, lid0, t131, x0, x5, x6, t134, t135, t136);
				let t137: R<1> = R([vceqq_u32(x29[0], t1[0])]);
				let t138: R<1> = R([vandq_u32(t131[0], t137[0])]);
				{
					res = R([vbslq_u32(t138[0], t55[0], res[0])]);
					live = R([vbicq_u32(live[0], t138[0])]);
				}
				let t139: R<1> = R([vandq_u32(t131[0], live[0])]);
				if any(&t139) {
					let t140 = cat_w(lo(x29), Z1);
					x31 = i995e20939b5c3c3c(l, lid0, t139, x0, x5, t140, &mut x30);
					x32 = t7;
					let t141: R<1> = R([vaddq_u32(x21[0], t55[0])]);
					let t142 = splat(4u32.wrapping_mul(x28));
					x33 = R([vaddq_u32(t141[0], t142[0])]);
					let t143: R<1> = R([vmulq_u32(t51[0], x33[0])]);
					let t144: R<1> = R([vaddq_u32(x4[0], t143[0])]);
					let t145 = words1(t144);
					stj_u32(t139, t7, |j| (x1 as *mut u8).add(t145[j] as usize * 1));
					let t146: R<1> = R([vceqq_u32(x31[0], t8[0])]);
					let t147: R<1> = R([vandq_u32(t139[0], t146[0])]);
					if any(&t147) {
						let t148: R<1>;
						let t149 = bits(&t147);
						if t149.count_ones() <= 2 {
							let t150 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
							let t151 = core::mem::transmute::<R<1>, [u32; 8]>(x33);
							let t152 = core::mem::transmute::<R<2>, [u32; 16]>(x30);
							let mut t153 = [0u32; 8];
							let mut t154 = t149;
							while t154 != 0 {
								let j = t154.trailing_zeros() as usize;
								t154 &= t154 - 1;
								let t155 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t150[j], t151[j], ((t152[8 + j] as u64) << 32 | t152[j] as u64) as i64);
								t153[j] = t155;
							}
							t148 = core::mem::transmute::<[u32; 8], R<1>>(t153);
						} else {
							t148 = i942dc814623c258a(l, lid0, t147, x1, x4, x33, x30);
						}
						x34 = t148;
						let t156: R<1> = R([vcneq_u32(x34[0], t1[0])]);
						let t157: R<1> = R([vandq_u32(t147[0], t156[0])]);
						if any(&t157) {
							x31 = R([vbslq_u32(t157[0], t111[0], x31[0])]);
							let t158: R<1> = R([vaddq_u32(x34[0], t8[0])]);
							let t159: R<1> = R([vmulq_u32(t51[0], t158[0])]);
							let t160: R<1> = R([vaddq_u32(x4[0], t159[0])]);
							let t161 = ix_on(t157, t160);
							let t162 = ld_u32(x1 as *const u8, t161, 1);
							x32 = R([vbslq_u32(t157[0], t162[0], x32[0])]);
						}
						let t163: R<1> = R([vbicq_u32(t147[0], t156[0])]);
						{
							let t164: R<1>;
							let t165 = bits(&t163);
							if t165.count_ones() <= 2 {
								let mut t166 = [0u32; 8];
								let mut t167 = t165;
								while t167 != 0 {
									let j = t167.trailing_zeros() as usize;
									t167 &= t167 - 1;
									let t168 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 0u32, 254u32, x28);
									t166[j] = t168;
								}
								t164 = core::mem::transmute::<[u32; 8], R<1>>(t166);
							} else {
								let t169 = ia74b283322bfa4b0(l, lid0, t163, 0u32, 254u32, x28);
								t164 = splat(t169);
							}
							x32 = R([vbslq_u32(t163[0], t164[0], x32[0])]);
						}
					}
					let t170: R<1> = R([vbicq_u32(t139[0], t146[0])]);
					if any(&t170) {
						let t171: R<1> = R([vceqq_u32(x31[0], t126[0])]);
						let t172: R<1> = R([vandq_u32(t170[0], t171[0])]);
						{
							res = R([vbslq_u32(t172[0], t126[0], res[0])]);
							live = R([vbicq_u32(live[0], t172[0])]);
						}
						let t173: R<1> = R([vbicq_u32(t170[0], t171[0])]);
						if any(&t173) {
							let t174: R<1> = R([vceqq_u32(x31[0], t7[0])]);
							let t175: R<1> = R([vandq_u32(t173[0], t174[0])]);
							{
								res = R([vbslq_u32(t175[0], t55[0], res[0])]);
								live = R([vbicq_u32(live[0], t175[0])]);
							}
						}
					}
					let t176: R<1> = R([vandq_u32(t139[0], live[0])]);
					if any(&t176) {
						let t177: R<1> = R([vceqq_u32(x31[0], t51[0])]);
						let t178: R<1> = R([vceqq_u32(x31[0], t121[0])]);
						let t179: R<1> = R([vorrq_u32(t177[0], t178[0])]);
						let t180: R<1> = R([vandq_u32(t176[0], t179[0])]);
						{
							let t181 = splat(1u32.wrapping_shl(x28 as u32));
							let t182: R<1> = R([vorrq_u32(x27[0], t181[0])]);
							x27 = R([vbslq_u32(t180[0], t182[0], x27[0])]);
						}
						let t183: R<1> = R([vmulq_u32(t51[0], x33[0])]);
						let t184: R<1> = R([vaddq_u32(x4[0], t183[0])]);
						let t185 = words1(t184);
						stj_u32(t176, x31, |j| (x1 as *mut u8).add(t185[j] as usize * 1));
						let t186: R<1> = R([vaddq_u32(x33[0], t8[0])]);
						let t187: R<1> = R([vmulq_u32(t51[0], t186[0])]);
						let t188: R<1> = R([vaddq_u32(x4[0], t187[0])]);
						let t189 = words1(t188);
						stj_u32(t176, x32, |j| (x1 as *mut u8).add(t189[j] as usize * 1));
						let t190: R<1> = R([x30[0]]);
						let t191: R<1> = R([vaddq_u32(x33[0], t9[0])]);
						let t192: R<1> = R([vmulq_u32(t51[0], t191[0])]);
						let t193: R<1> = R([vaddq_u32(x4[0], t192[0])]);
						let t194 = words1(t193);
						stj_u32(t176, t190, |j| (x1 as *mut u8).add(t194[j] as usize * 1));
						let t195 = shr64(x30, 32u64 as u32);
						let t196: R<1> = R([t195[0]]);
						let t197: R<1> = R([vaddq_u32(x33[0], t111[0])]);
						let t198: R<1> = R([vmulq_u32(t51[0], t197[0])]);
						let t199: R<1> = R([vaddq_u32(x4[0], t198[0])]);
						let t200 = words1(t199);
						stj_u32(t176, t196, |j| (x1 as *mut u8).add(t200[j] as usize * 1));
					}
				}
				let t201: R<1> = R([vandq_u32(t131[0], live[0])]);
				let t202 = x28;
				x28 = x28.wrapping_add(1u32);
				t131 = R([vandq_u32(t131[0], live[0])]);
			}
			let t203: R<1> = R([vandq_u32(t97[0], live[0])]);
			if any(&t203) {
				let t204: R<1> = R([vaddq_u32(x21[0], t100[0])]);
				let t205: R<1> = R([vmulq_u32(t51[0], t204[0])]);
				let t206: R<1> = R([vaddq_u32(x4[0], t205[0])]);
				let t207 = words1(t206);
				stj_u32(t203, x27, |j| (x1 as *mut u8).add(t207[j] as usize * 1));
				let t208: R<1> = R([vmulq_u32(t51[0], x20[0])]);
				let t209: R<1> = R([vaddq_u32(t55[0], t208[0])]);
				let t210: R<1> = R([vaddq_u32(x21[0], t209[0])]);
				x21 = R([vbslq_u32(t203[0], t210[0], x21[0])]);
				x22 = R([vbslq_u32(t203[0], t8[0], x22[0])]);
				let t211 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x24 = R([vbslq_u32(t203[0], t211[0], x24[0])]);
			}
		}
		if any(&live) {
			x35 = 0u32;
			let mut t212 = live;
			loop {
				let t213 = splat(x35);
				let t214: R<1> = R([vcltq_u32(t213[0], x13[0])]);
				t212 = R([vandq_u32(t212[0], t214[0])]);
				if !any(&t212) { break; }
				let t215: R<1> = R([vcneq_u32(x11[0], t1[0])]);
				let t216: R<1> = R([vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t215[0])]);
				let t217: R<1> = R([vandq_u32(t212[0], t216[0])]);
				{
					x36 = R([vbslq_u32(t217[0], x11[0], x36[0])]);
				}
				let t218: R<1> = R([vbicq_u32(t212[0], t216[0])]);
				if any(&t218) {
					let t219 = i815d2541ed14d357(l, lid0, t218, x0, x5, x6, x23, x25, x26);
					x36 = R([vbslq_u32(t218[0], t219[0], x36[0])]);
					let t220: R<1> = R([vceqq_u32(x36[0], x11[0])]);
					let t221: R<1> = R([vandq_u32(t218[0], t220[0])]);
					if any(&t221) {
						let t222 = ibe0425f2631d71c8(l, lid0, t221, x0, x36);
						x25 = R(core::array::from_fn(|r| vbslq_u32(t221[0], t222[r], x25[r])));
						let t223 = i37da0f39837951a2(l, lid0, t221, x0, x36);
						x26 = R(core::array::from_fn(|r| vbslq_u32(t221[0], t223[r], x26[r])));
						let t224 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x23 = R([vbslq_u32(t221[0], t224[0], x23[0])]);
						let t225 = i815d2541ed14d357(l, lid0, t221, x0, x5, x6, x23, x25, x26);
						x36 = R([vbslq_u32(t221[0], t225[0], x36[0])]);
					}
					let t226 = ibe0425f2631d71c8(l, lid0, t218, x0, x36);
					x25 = R(core::array::from_fn(|r| vbslq_u32(t218[0], t226[r], x25[r])));
					let t227 = i37da0f39837951a2(l, lid0, t218, x0, x36);
					x26 = R(core::array::from_fn(|r| vbslq_u32(t218[0], t227[r], x26[r])));
					let t228 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x23 = R([vbslq_u32(t218[0], t228[0], x23[0])]);
				}
				x37 = ibe0425f2631d71c8(l, lid0, t212, x0, x36);
				x38 = i37da0f39837951a2(l, lid0, t212, x0, x36);
				let t229 = splat(a1);
				x39 = ic1a56cf9cc48f4da(l, lid0, t212, x0, t229, x36, t51);
				let t230 = splat(5u32);
				x40 = ic1a56cf9cc48f4da(l, lid0, t212, x0, t229, x36, t230);
				x41 = i880e8f0894358d2a(l, lid0, t212, x0, x5, x6, x37, x38);
				let t231: R<1> = R([vcneq_u32(x11[0], t1[0])]);
				x42 = R([vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t231[0])]);
				let t232: R<1> = R([vceqq_u32(x11[0], t1[0])]);
				let t233 = splat(if x35 == 0u32 { u32::MAX } else { 0 });
				let t234: R<1> = R([vorrq_u32(t232[0], t233[0])]);
				let mut t235 = Z1;
				let t236: R<1> = R([vandq_u32(t212[0], t234[0])]);
				let t237: R<1> = R([vbicq_u32(t212[0], t234[0])]);
				{
					let t238 = splat(x35);
					t235 = R([vbslq_u32(t236[0], t238[0], t235[0])]);
				}
				{
					let t239 = splat(x35);
					let t240: R<1> = R([vcgtq_u32(t239[0], x12[0])]);
					let mut t241 = Z1;
					let t242: R<1> = R([vandq_u32(t237[0], t240[0])]);
					let t243: R<1> = R([vbicq_u32(t237[0], t240[0])]);
					{
						t241 = R([vbslq_u32(t242[0], t8[0], t241[0])]);
					}
					{
						t241 = R([vbslq_u32(t243[0], t7[0], t241[0])]);
					}
					let t244 = splat(x35.wrapping_sub(1u32));
					let t245: R<1> = R([vaddq_u32(t244[0], t241[0])]);
					t235 = R([vbslq_u32(t237[0], t245[0], t235[0])]);
				}
				x43 = t235;
				let t246: R<1> = R([vceqq_u32(x11[0], t1[0])]);
				let t247 = eq64(x39, x9);
				let t248: R<1> = R([vorrq_u32(t246[0], t247[0])]);
				let mut t249 = Z1;
				let t250: R<1> = R([vandq_u32(t212[0], t248[0])]);
				let t251: R<1> = R([vbicq_u32(t212[0], t248[0])]);
				{
					t249 = R([vbslq_u32(t250[0], t7[0], t249[0])]);
				}
				{
					let mut t252 = Z1;
					let t253: R<1> = R([vandq_u32(t251[0], x42[0])]);
					let t254: R<1> = R([vbicq_u32(t251[0], x42[0])]);
					{
						t252 = R([vbslq_u32(t253[0], t9[0], t252[0])]);
					}
					{
						let t255: R<1> = R([vcltq_u32(x43[0], x12[0])]);
						let mut t256 = Z1;
						let t257: R<1> = R([vandq_u32(t254[0], t255[0])]);
						let t258: R<1> = R([vbicq_u32(t254[0], t255[0])]);
						{
							t256 = R([vbslq_u32(t257[0], t51[0], t256[0])]);
						}
						{
							let t259 = splat(3u32);
							t256 = R([vbslq_u32(t258[0], t259[0], t256[0])]);
						}
						t252 = R([vbslq_u32(t254[0], t256[0], t252[0])]);
					}
					t249 = R([vbslq_u32(t251[0], t252[0], t249[0])]);
				}
				x44 = t249;
				x45 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x46 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x47 = 0u32;
				let mut t260 = t212;
				loop {
					let t261 = splat(x47);
					let t262: R<1> = R([vcltq_u32(t261[0], x41[0])]);
					t260 = R([vandq_u32(t260[0], t262[0])]);
					if !any(&t260) { break; }
					let t263 = splat(x47);
					x48 = icfb1efb1c5c51427(l, lid0, t260, x0, x5, x6, x37, x38, t263);
					let t264: R<1> = R([vceqq_u32(x48[0], t1[0])]);
					let t265: R<1> = R([vandq_u32(t260[0], t264[0])]);
					{
						res = R([vbslq_u32(t265[0], t55[0], res[0])]);
						live = R([vbicq_u32(live[0], t265[0])]);
					}
					let t266: R<1> = R([vandq_u32(t260[0], live[0])]);
					if any(&t266) {
						let t267 = cat_w(lo(x48), Z1);
						x50 = i995e20939b5c3c3c(l, lid0, t266, x0, x5, t267, &mut x49);
						let t268: R<1> = R([vceqq_u32(x50[0], t7[0])]);
						let t269: R<1> = R([vandq_u32(t266[0], t268[0])]);
						{
							res = R([vbslq_u32(t269[0], t55[0], res[0])]);
							live = R([vbicq_u32(live[0], t269[0])]);
						}
						let t270: R<1> = R([vandq_u32(t266[0], live[0])]);
						if any(&t270) {
							let t271: R<1> = R([vceqq_u32(x50[0], t8[0])]);
							let t272: R<1> = R([vandq_u32(t270[0], t271[0])]);
							let mut t273: R<1> = t271;
							if any(&t272) {
								let t274: R<1>;
								let t275 = bits(&t272);
								if t275.count_ones() <= 2 {
									let t276 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let t277 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
									let t278 = core::mem::transmute::<R<2>, [u32; 16]>(x49);
									let mut t279 = [0u32; 8];
									let mut t280 = t275;
									while t280 != 0 {
										let j = t280.trailing_zeros() as usize;
										t280 &= t280 - 1;
										let t281 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t276[j], t277[j], ((t278[8 + j] as u64) << 32 | t278[j] as u64) as i64);
										t279[j] = t281;
									}
									t274 = core::mem::transmute::<[u32; 8], R<1>>(t279);
								} else {
									t274 = i942dc814623c258a(l, lid0, t272, x1, x4, x21, x49);
								}
								let t282: R<1> = R([vceqq_u32(t274[0], t1[0])]);
								t273 = R([vbslq_u32(t272[0], t282[0], t273[0])]);
							}
							let t283: R<1> = R([vandq_u32(t270[0], t273[0])]);
							{
								let t284 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x45 = R([vbslq_u32(t283[0], t284[0], x45[0])]);
							}
							let t285 = splat(6u32);
							let t286: R<1> = R([vceqq_u32(x50[0], t285[0])]);
							let t287: R<1> = R([vandq_u32(t270[0], t286[0])]);
							{
								let t288 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x46 = R([vbslq_u32(t287[0], t288[0], x46[0])]);
							}
						}
					}
					let t289: R<1> = R([vandq_u32(t260[0], live[0])]);
					let t290 = x47;
					x47 = x47.wrapping_add(1u32);
					t260 = R([vandq_u32(t260[0], live[0])]);
				}
				let t291: R<1> = R([vandq_u32(t212[0], live[0])]);
				if any(&t291) {
					let t292 = eq64(x39, x9);
					let mut t293 = Z1;
					let t294: R<1> = R([vandq_u32(t291[0], t292[0])]);
					let t295: R<1> = R([vbicq_u32(t291[0], t292[0])]);
					{
						t293 = R([vbslq_u32(t294[0], t1[0], t293[0])]);
					}
					if any(&t295) {
						let t296: R<1>;
						let t297 = bits(&t295);
						if t297.count_ones() <= 2 {
							let t298 = core::mem::transmute::<R<2>, [u32; 16]>(x40);
							let t299 = core::mem::transmute::<R<1>, [u32; 8]>(x41);
							let mut t300 = [0u32; 8];
							let mut t301 = t297;
							while t301 != 0 {
								let j = t301.trailing_zeros() as usize;
								t301 &= t301 - 1;
								let t302 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t298[8 + j] as u64) << 32 | t298[j] as u64) as i64, t299[j]);
								t300[j] = t302;
							}
							t296 = core::mem::transmute::<[u32; 8], R<1>>(t300);
						} else {
							t296 = i21085499b6ed55be(l, lid0, t295, x1, x40, x41);
						}
						t293 = R([vbslq_u32(t295[0], t296[0], t293[0])]);
					}
					x51 = t293;
					x54 = t7;
					let t303 = eq64(x39, x9);
					let t304: R<1> = R([vandq_u32(t291[0], t303[0])]);
					if any(&t304) {
						x55 = t1;
						x56 = 0u32;
						let mut t305 = t304;
						loop {
							let t306: R<1> = R([vceqq_u32(x55[0], t1[0])]);
							let t307: R<1> = R([vandq_u32(vdupq_n_u32(if x56 < 6u32 { u32::MAX } else { 0 }), t306[0])]);
							t305 = R([vandq_u32(t305[0], t307[0])]);
							if !any(&t305) { break; }
							let t308: R<2>;
							let t309 = bits(&t305);
							if t309.count_ones() <= 2 {
								let mut t310 = [0u32; 16];
								let mut t311 = t309;
								while t311 != 0 {
									let j = t311.trailing_zeros() as usize;
									t311 &= t311 - 1;
									let t312 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x56));
									let t313: u64 = t312 as u64;
									t310[j] = t313 as u32;
									t310[8 + j] = (t313 >> 32) as u32;
								}
								t308 = core::mem::transmute::<[u32; 16], R<2>>(t310);
							} else {
								let t314 = i33c18fc931fb820f(l, lid0, t305, x1, 7u32.wrapping_add(x56));
								t308 = splat64(t314 as u64);
							}
							let t315 = ne64(t308, splat64(0i64 as u64));
							let t316: R<1> = R([vandq_u32(t305[0], t315[0])]);
							let mut t317: R<1> = t315;
							if any(&t316) {
								let t318: R<2>;
								let t319 = bits(&t316);
								if t319.count_ones() <= 2 {
									let mut t320 = [0u32; 16];
									let mut t321 = t319;
									while t321 != 0 {
										let j = t321.trailing_zeros() as usize;
										t321 &= t321 - 1;
										let t322 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x56));
										let t323: u64 = t322 as u64;
										t320[j] = t323 as u32;
										t320[8 + j] = (t323 >> 32) as u32;
									}
									t318 = core::mem::transmute::<[u32; 16], R<2>>(t320);
								} else {
									let t324 = i33c18fc931fb820f(l, lid0, t316, x1, 7u32.wrapping_add(x56));
									t318 = splat64(t324 as u64);
								}
								let t325 = eq64(t318, x40);
								t317 = R([vbslq_u32(t316[0], t325[0], t317[0])]);
							}
							let t326: R<1> = R([vandq_u32(t305[0], t317[0])]);
							{
								let t327 = splat(x56);
								x55 = R([vbslq_u32(t326[0], t327[0], x55[0])]);
							}
							let t328: R<1> = R([vandq_u32(t305[0], live[0])]);
							let t329 = x56;
							x56 = x56.wrapping_add(1u32);
						}
						let t330: R<1> = R([vceqq_u32(x55[0], t1[0])]);
						let t331: R<1> = R([vandq_u32(t304[0], t330[0])]);
						{
							let t332 = splat(7u32);
							res = R([vbslq_u32(t331[0], t332[0], res[0])]);
							live = R([vbicq_u32(live[0], t331[0])]);
						}
						let t333: R<1> = R([vandq_u32(t304[0], live[0])]);
						if any(&t333) {
							let t334: R<1> = R([vorrq_u32(x45[0], x46[0])]);
							let t335: R<1> = R([vandq_u32(t333[0], t334[0])]);
							{
								res = R([vbslq_u32(t335[0], t230[0], res[0])]);
								live = R([vbicq_u32(live[0], t335[0])]);
							}
							let t336: R<1> = R([vandq_u32(t333[0], live[0])]);
							if any(&t336) {
								x52 = R([vbslq_u32(t336[0], t230[0], x52[0])]);
								x53 = R([vbslq_u32(t336[0], x55[0], x53[0])]);
							}
						}
					}
					let t337: R<1> = R([vbicq_u32(t291[0], t303[0])]);
					if any(&t337) {
						let t338 = eq64(x39, x10);
						let t339: R<1> = R([vandq_u32(t337[0], t338[0])]);
						if any(&t339) {
							let t340: R<1> = R([vmvnq_u32(x42[0])]);
							let t341: R<1> = R([vandq_u32(t340[0], x45[0])]);
							let t342: R<1> = R([vandq_u32(t339[0], t341[0])]);
							{
								res = R([vbslq_u32(t342[0], t51[0], res[0])]);
								live = R([vbicq_u32(live[0], t342[0])]);
							}
							let t343: R<1> = R([vandq_u32(t339[0], live[0])]);
							if any(&t343) {
								let mut t344 = Z1;
								let t345: R<1> = R([vandq_u32(t343[0], x42[0])]);
								let t346: R<1> = R([vbicq_u32(t343[0], x42[0])]);
								{
									t344 = R([vbslq_u32(t345[0], t8[0], t344[0])]);
								}
								{
									t344 = R([vbslq_u32(t346[0], t51[0], t344[0])]);
								}
								x52 = R([vbslq_u32(t343[0], t344[0], x52[0])]);
								let t347: R<1> = R([vceqq_u32(x51[0], t1[0])]);
								let mut t348 = Z1;
								let t349: R<1> = R([vandq_u32(t343[0], t347[0])]);
								let t350: R<1> = R([vbicq_u32(t343[0], t347[0])]);
								{
									let t351 = splat(255u32);
									t348 = R([vbslq_u32(t349[0], t351[0], t348[0])]);
								}
								{
									t348 = R([vbslq_u32(t350[0], x51[0], t348[0])]);
								}
								x53 = R([vbslq_u32(t343[0], t348[0], x53[0])]);
								x54 = R([vbslq_u32(t343[0], t8[0], x54[0])]);
							}
						}
						let t352: R<1> = R([vbicq_u32(t337[0], t338[0])]);
						if any(&t352) {
							let t353: R<1> = R([vmvnq_u32(x8[0])]);
							let t354: R<1> = R([vandq_u32(x46[0], t353[0])]);
							let t355: R<1> = R([vmvnq_u32(x19[0])]);
							let t356: R<1> = R([vandq_u32(t354[0], t355[0])]);
							let t357: R<1> = R([vorrq_u32(x45[0], t356[0])]);
							let t358: R<1> = R([vbicq_u32(t352[0], t357[0])]);
							let mut t359: R<1> = t357;
							if any(&t358) {
								let t360: R<1> = R([vmvnq_u32(x8[0])]);
								let t361: R<1> = R([vandq_u32(t358[0], t360[0])]);
								let mut t362: R<1> = t360;
								if any(&t361) {
									let t363 = eq64(x40, x7);
									let t364: R<1> = R([vbicq_u32(t361[0], t363[0])]);
									let mut t365: R<1> = t363;
									if any(&t364) {
										let t366 = i456223ef99bfba22(l, lid0, t364, x0, x40);
										t365 = R([vbslq_u32(t364[0], t366[0], t365[0])]);
									}
									t362 = R([vbslq_u32(t361[0], t365[0], t362[0])]);
								}
								t359 = R([vbslq_u32(t358[0], t362[0], t359[0])]);
							}
							x57 = t359;
							let t367: R<1> = R([vandq_u32(x57[0], x24[0])]);
							let t368: R<1> = R([vorrq_u32(x42[0], t367[0])]);
							let mut t369 = Z1;
							let t370: R<1> = R([vandq_u32(t352[0], t368[0])]);
							let t371: R<1> = R([vbicq_u32(t352[0], t368[0])]);
							{
								t369 = R([vbslq_u32(t370[0], t8[0], t369[0])]);
							}
							{
								let mut t372 = Z1;
								let t373: R<1> = R([vandq_u32(t371[0], x57[0])]);
								let t374: R<1> = R([vbicq_u32(t371[0], x57[0])]);
								{
									t372 = R([vbslq_u32(t373[0], t9[0], t372[0])]);
								}
								{
									let t375 = splat(3u32);
									t372 = R([vbslq_u32(t374[0], t375[0], t372[0])]);
								}
								t369 = R([vbslq_u32(t371[0], t372[0], t369[0])]);
							}
							x52 = R([vbslq_u32(t352[0], t369[0], x52[0])]);
							let t376: R<1> = R([vceqq_u32(x51[0], t1[0])]);
							let mut t377 = Z1;
							let t378: R<1> = R([vandq_u32(t352[0], t376[0])]);
							let t379: R<1> = R([vbicq_u32(t352[0], t376[0])]);
							{
								let t380 = splat(255u32);
								t377 = R([vbslq_u32(t378[0], t380[0], t377[0])]);
							}
							{
								t377 = R([vbslq_u32(t379[0], x51[0], t377[0])]);
							}
							x53 = R([vbslq_u32(t352[0], t377[0], x53[0])]);
						}
					}
					let t381: R<1> = R([vandq_u32(t291[0], live[0])]);
					if any(&t381) {
						x58 = t1;
						x59 = splat(255u32);
						let t382: R<1> = R([vceqq_u32(x52[0], t8[0])]);
						let t383: R<1> = R([vceqq_u32(x52[0], t9[0])]);
						let t384: R<1> = R([vorrq_u32(t382[0], t383[0])]);
						let t385: R<1> = R([vandq_u32(t381[0], t384[0])]);
						if any(&t385) {
							let t386: R<1> = R([vceqq_u32(x51[0], t1[0])]);
							let mut t387 = Z1;
							let t388: R<1> = R([vandq_u32(t385[0], t386[0])]);
							let t389: R<1> = R([vbicq_u32(t385[0], t386[0])]);
							{
								t387 = R([vbslq_u32(t388[0], t1[0], t387[0])]);
							}
							if any(&t389) {
								let t390: R<1>;
								let t391 = bits(&t389);
								if t391.count_ones() <= 2 {
									let t392 = core::mem::transmute::<R<1>, [u32; 8]>(x51);
									let mut t393 = [0u32; 8];
									let mut t394 = t391;
									while t394 != 0 {
										let j = t394.trailing_zeros() as usize;
										t394 &= t394 - 1;
										let t395 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t392[j]);
										t393[j] = t395;
									}
									t390 = core::mem::transmute::<[u32; 8], R<1>>(t393);
								} else {
									t390 = i353605ab1b6da8e1(l, lid0, t389, x51);
								}
								t387 = R([vbslq_u32(t389[0], t390[0], t387[0])]);
							}
							x60 = t387;
							x61 = t1;
							let t396: R<1> = R([vcneq_u32(x60[0], t1[0])]);
							let t397: R<1> = R([vandq_u32(t385[0], t396[0])]);
							if any(&t397) {
								x62 = icfb1efb1c5c51427(l, lid0, t397, x0, x5, x6, x37, x38, x60);
								let t398: R<1> = R([vcneq_u32(x62[0], t1[0])]);
								let t399: R<1> = R([vandq_u32(t397[0], t398[0])]);
								let mut t400: R<1> = t398;
								if any(&t399) {
									let t401 = cat_w(lo(x62), Z1);
									let t402 = i995e20939b5c3c3c(l, lid0, t399, x0, x5, t401, &mut x63);
									let t403: R<1> = R([vceqq_u32(t402[0], t8[0])]);
									t400 = R([vbslq_u32(t399[0], t403[0], t400[0])]);
								}
								let t404: R<1> = R([vandq_u32(t397[0], t400[0])]);
								if any(&t404) {
									let t405: R<1>;
									let t406 = bits(&t404);
									if t406.count_ones() <= 2 {
										let t407 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
										let t408 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
										let t409 = core::mem::transmute::<R<2>, [u32; 16]>(x63);
										let mut t410 = [0u32; 8];
										let mut t411 = t406;
										while t411 != 0 {
											let j = t411.trailing_zeros() as usize;
											t411 &= t411 - 1;
											let t412 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t407[j], t408[j], ((t409[8 + j] as u64) << 32 | t409[j] as u64) as i64);
											t410[j] = t412;
										}
										t405 = core::mem::transmute::<[u32; 8], R<1>>(t410);
									} else {
										t405 = i942dc814623c258a(l, lid0, t404, x1, x4, x21, x63);
									}
									x64 = t405;
									let t413: R<1> = R([vcneq_u32(x64[0], t1[0])]);
									let t414: R<1> = R([vandq_u32(t404[0], t413[0])]);
									if any(&t414) {
										let t415: R<1> = R([vaddq_u32(x64[0], t8[0])]);
										let t416: R<1> = R([vmulq_u32(t51[0], t415[0])]);
										let t417: R<1> = R([vaddq_u32(x4[0], t416[0])]);
										let t418 = ix_on(t414, t417);
										x65 = ld_u32(x1 as *const u8, t418, 1);
										let t419: R<1>;
										let t420 = bits(&t414);
										if t420.count_ones() <= 2 {
											let t421 = core::mem::transmute::<R<1>, [u32; 8]>(x65);
											let mut t422 = [0u32; 8];
											let mut t423 = t420;
											while t423 != 0 {
												let j = t423.trailing_zeros() as usize;
												t423 &= t423 - 1;
												let t424 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t421[j]);
												t422[j] = t424;
											}
											t419 = core::mem::transmute::<[u32; 8], R<1>>(t422);
										} else {
											t419 = i417e6678c131dda1(l, lid0, t414, x65);
										}
										let t425 = splat(6u32);
										let t426: R<1> = R([vcltq_u32(t419[0], t425[0])]);
										let t427: R<1> = R([vandq_u32(t414[0], t426[0])]);
										let mut t428: R<1> = t426;
										if any(&t427) {
											let t429: R<1>;
											let t430 = bits(&t427);
											if t430.count_ones() <= 2 {
												let t431 = core::mem::transmute::<R<1>, [u32; 8]>(x65);
												let mut t432 = [0u32; 8];
												let mut t433 = t430;
												while t433 != 0 {
													let j = t433.trailing_zeros() as usize;
													t433 &= t433 - 1;
													let t434 = iacc2235152d60125(l, lid0, splat(u32::MAX), t431[j]);
													t432[j] = t434;
												}
												t429 = core::mem::transmute::<[u32; 8], R<1>>(t432);
											} else {
												t429 = i8befe95a94bef25a(l, lid0, t427, x65);
											}
											let t435: R<1>;
											let t436 = bits(&t427);
											if t436.count_ones() <= 2 {
												let t437 = core::mem::transmute::<R<1>, [u32; 8]>(x65);
												let mut t438 = [0u32; 8];
												let mut t439 = t436;
												while t439 != 0 {
													let j = t439.trailing_zeros() as usize;
													t439 &= t439 - 1;
													let t440 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t437[j]);
													t438[j] = t440;
												}
												t435 = core::mem::transmute::<[u32; 8], R<1>>(t438);
											} else {
												t435 = i417e6678c131dda1(l, lid0, t427, x65);
											}
											let t441: R<1>;
											let t442 = bits(&t427);
											if t442.count_ones() <= 2 {
												let t443 = core::mem::transmute::<R<1>, [u32; 8]>(t435);
												let mut t444 = [0u32; 8];
												let mut t445 = t442;
												while t445 != 0 {
													let j = t445.trailing_zeros() as usize;
													t445 &= t445 - 1;
													let t446 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t443[j]);
													t444[j] = t446;
												}
												t441 = core::mem::transmute::<[u32; 8], R<1>>(t444);
											} else {
												t441 = i353605ab1b6da8e1(l, lid0, t427, t435);
											}
											let t447: R<1> = R([vceqq_u32(t429[0], t441[0])]);
											t428 = R([vbslq_u32(t427[0], t447[0], t428[0])]);
										}
										let t448: R<1> = R([vandq_u32(t414[0], t428[0])]);
										{
											x61 = R([vbslq_u32(t448[0], x65[0], x61[0])]);
										}
									}
								}
							}
							let t449: R<1> = R([vcneq_u32(x61[0], t1[0])]);
							let t450: R<1> = R([vandq_u32(t385[0], t449[0])]);
							{
								let t451: R<1>;
								let t452 = bits(&t450);
								if t452.count_ones() <= 2 {
									let t453 = core::mem::transmute::<R<1>, [u32; 8]>(x61);
									let mut t454 = [0u32; 8];
									let mut t455 = t452;
									while t455 != 0 {
										let j = t455.trailing_zeros() as usize;
										t455 &= t455 - 1;
										let t456 = i7e6f951f51af87ab(l, lid0, splat(u32::MAX), t453[j]);
										t454[j] = t456;
									}
									t451 = core::mem::transmute::<[u32; 8], R<1>>(t454);
								} else {
									t451 = iede3aa064b7dd162(l, lid0, t450, x61);
								}
								x59 = R([vbslq_u32(t450[0], t451[0], x59[0])]);
							}
							let t457: R<1> = R([vbicq_u32(t385[0], t449[0])]);
							{
								let t458 = splat(6u32);
								let t459: R<1> = R([vceqq_u32(x51[0], t458[0])]);
								let t460: R<1> = R([vandq_u32(x8[0], t459[0])]);
								let t461: R<1> = R([vmvnq_u32(t460[0])]);
								let t462: R<1> = R([vorrq_u32(t461[0], x42[0])]);
								let t463: R<1> = R([vandq_u32(t457[0], t462[0])]);
								{
									x58 = R([vbslq_u32(t463[0], x22[0], x58[0])]);
									x59 = R([vbslq_u32(t463[0], x22[0], x59[0])]);
									let t464 = x22;
									x22 = R([vsubq_u32(x22[0], t463[0])]);
								}
							}
						}
						let t465: R<1> = R([vmulq_u32(t51[0], x21[0])]);
						let t466: R<1> = R([vaddq_u32(x4[0], t465[0])]);
						let t467 = words1(t466);
						stj_u32(t381, x52, |j| (x1 as *mut u8).add(t467[j] as usize * 1));
						let t468: R<1> = R([x40[0]]);
						let t469: R<1> = R([vaddq_u32(x21[0], t8[0])]);
						let t470: R<1> = R([vmulq_u32(t51[0], t469[0])]);
						let t471: R<1> = R([vaddq_u32(x4[0], t470[0])]);
						let t472 = words1(t471);
						stj_u32(t381, t468, |j| (x1 as *mut u8).add(t472[j] as usize * 1));
						let t473: R<1> = R([vaddq_u32(x21[0], t9[0])]);
						let t474: R<1> = R([vmulq_u32(t51[0], t473[0])]);
						let t475: R<1> = R([vaddq_u32(x4[0], t474[0])]);
						let t476 = words1(t475);
						stj_u32(t381, x41, |j| (x1 as *mut u8).add(t476[j] as usize * 1));
						let t477: R<1> = R([vshlq_u32(x44[0], vdupq_n_s32((8u32 & 31) as i32))]);
						let t478: R<1> = R([vorrq_u32(x53[0], t477[0])]);
						let t479: R<1> = R([vshlq_u32(x54[0], vdupq_n_s32((16u32 & 31) as i32))]);
						let t480: R<1> = R([vorrq_u32(t478[0], t479[0])]);
						let t481 = splat(3u32);
						let t482: R<1> = R([vaddq_u32(x21[0], t481[0])]);
						let t483: R<1> = R([vmulq_u32(t51[0], t482[0])]);
						let t484: R<1> = R([vaddq_u32(x4[0], t483[0])]);
						let t485 = words1(t484);
						stj_u32(t381, t480, |j| (x1 as *mut u8).add(t485[j] as usize * 1));
						let t486: R<1> = R([x37[0]]);
						let t487: R<1> = R([vaddq_u32(x21[0], t51[0])]);
						let t488: R<1> = R([vmulq_u32(t51[0], t487[0])]);
						let t489: R<1> = R([vaddq_u32(x4[0], t488[0])]);
						let t490 = words1(t489);
						stj_u32(t381, t486, |j| (x1 as *mut u8).add(t490[j] as usize * 1));
						let t491: R<1> = R([x38[0]]);
						let t492: R<1> = R([vaddq_u32(x21[0], t230[0])]);
						let t493: R<1> = R([vmulq_u32(t51[0], t492[0])]);
						let t494: R<1> = R([vaddq_u32(x4[0], t493[0])]);
						let t495 = words1(t494);
						stj_u32(t381, t491, |j| (x1 as *mut u8).add(t495[j] as usize * 1));
						let t496 = splat(6u32);
						let t497: R<1> = R([vaddq_u32(x21[0], t496[0])]);
						let t498: R<1> = R([vmulq_u32(t51[0], t497[0])]);
						let t499: R<1> = R([vaddq_u32(x4[0], t498[0])]);
						let t500 = words1(t499);
						stj_u32(t381, x58, |j| (x1 as *mut u8).add(t500[j] as usize * 1));
						x66 = t7;
						x67 = 0u32;
						let mut t501 = t381;
						loop {
							let t502 = splat(x67);
							let t503: R<1> = R([vcltq_u32(t502[0], x41[0])]);
							t501 = R([vandq_u32(t501[0], t503[0])]);
							if !any(&t501) { break; }
							let t504 = splat(x67);
							x68 = icfb1efb1c5c51427(l, lid0, t501, x0, x5, x6, x37, x38, t504);
							let t505 = cat_w(lo(x68), Z1);
							x70 = i995e20939b5c3c3c(l, lid0, t501, x0, x5, t505, &mut x69);
							x71 = t7;
							let t506: R<1> = R([vaddq_u32(x21[0], t55[0])]);
							let t507 = splat(4u32.wrapping_mul(x67));
							x72 = R([vaddq_u32(t506[0], t507[0])]);
							let t508: R<1> = R([vmulq_u32(t51[0], x72[0])]);
							let t509: R<1> = R([vaddq_u32(x4[0], t508[0])]);
							let t510 = words1(t509);
							stj_u32(t501, t7, |j| (x1 as *mut u8).add(t510[j] as usize * 1));
							let t511: R<1> = R([vceqq_u32(x70[0], t8[0])]);
							let t512: R<1> = R([vandq_u32(t501[0], t511[0])]);
							if any(&t512) {
								let t513: R<1>;
								let t514 = bits(&t512);
								if t514.count_ones() <= 2 {
									let t515 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let t516 = core::mem::transmute::<R<1>, [u32; 8]>(x72);
									let t517 = core::mem::transmute::<R<2>, [u32; 16]>(x69);
									let mut t518 = [0u32; 8];
									let mut t519 = t514;
									while t519 != 0 {
										let j = t519.trailing_zeros() as usize;
										t519 &= t519 - 1;
										let t520 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t515[j], t516[j], ((t517[8 + j] as u64) << 32 | t517[j] as u64) as i64);
										t518[j] = t520;
									}
									t513 = core::mem::transmute::<[u32; 8], R<1>>(t518);
								} else {
									t513 = i942dc814623c258a(l, lid0, t512, x1, x4, x72, x69);
								}
								x73 = t513;
								let t521: R<1> = R([vcneq_u32(x73[0], t1[0])]);
								let t522: R<1> = R([vcgeq_u32(x73[0], x21[0])]);
								let t523: R<1> = R([vandq_u32(t521[0], t522[0])]);
								let t524: R<1> = R([vandq_u32(t512[0], t523[0])]);
								if any(&t524) {
									x70 = R([vbslq_u32(t524[0], t481[0], x70[0])]);
									let t525: R<1> = R([vaddq_u32(x73[0], t8[0])]);
									let t526: R<1> = R([vmulq_u32(t51[0], t525[0])]);
									let t527: R<1> = R([vaddq_u32(x4[0], t526[0])]);
									let t528 = ix_on(t524, t527);
									let t529 = ld_u32(x1 as *const u8, t528, 1);
									x71 = R([vbslq_u32(t524[0], t529[0], x71[0])]);
								}
								let t530: R<1> = R([vbicq_u32(t512[0], t523[0])]);
								if any(&t530) {
									let t531: R<1> = R([vcneq_u32(x73[0], t1[0])]);
									let t532: R<1> = R([vandq_u32(t530[0], t531[0])]);
									if any(&t532) {
										x70 = R([vbslq_u32(t532[0], t9[0], x70[0])]);
										let t533: R<1> = R([vaddq_u32(x73[0], t8[0])]);
										let t534: R<1> = R([vmulq_u32(t51[0], t533[0])]);
										let t535: R<1> = R([vaddq_u32(x4[0], t534[0])]);
										let t536 = ix_on(t532, t535);
										let t537 = ld_u32(x1 as *const u8, t536, 1);
										x71 = R([vbslq_u32(t532[0], t537[0], x71[0])]);
									}
									let t538: R<1> = R([vbicq_u32(t530[0], t531[0])]);
									{
										let t539: R<1> = R([vcneq_u32(x51[0], t1[0])]);
										let t540: R<1> = R([vandq_u32(x8[0], t539[0])]);
										let t541 = splat(if x67 == 0u32 { u32::MAX } else { 0 });
										let t542: R<1> = R([vandq_u32(t540[0], t541[0])]);
										let t543: R<1> = R([vandq_u32(t538[0], t542[0])]);
										{
											let t544: R<1>;
											let t545 = bits(&t543);
											if t545.count_ones() <= 2 {
												let mut t546 = [0u32; 8];
												let mut t547 = t545;
												while t547 != 0 {
													let j = t547.trailing_zeros() as usize;
													t547 &= t547 - 1;
													let t548 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
													t546[j] = t548;
												}
												t544 = core::mem::transmute::<[u32; 8], R<1>>(t546);
											} else {
												let t549 = ia74b283322bfa4b0(l, lid0, t543, 255u32, 255u32, 0u32);
												t544 = splat(t549);
											}
											x71 = R([vbslq_u32(t543[0], t544[0], x71[0])]);
										}
										let t550: R<1> = R([vbicq_u32(t538[0], t542[0])]);
										{
											let t551: R<1> = R([vceqq_u32(x51[0], t1[0])]);
											let mut t552 = Z1;
											let t553: R<1> = R([vandq_u32(t550[0], t551[0])]);
											let t554: R<1> = R([vbicq_u32(t550[0], t551[0])]);
											{
												let t555 = splat(254u32);
												t552 = R([vbslq_u32(t553[0], t555[0], t552[0])]);
											}
											{
												t552 = R([vbslq_u32(t554[0], x51[0], t552[0])]);
											}
											let t556: R<1>;
											let t557 = bits(&t550);
											if t557.count_ones() <= 2 {
												let t558 = core::mem::transmute::<R<1>, [u32; 8]>(x59);
												let t559 = core::mem::transmute::<R<1>, [u32; 8]>(t552);
												let mut t560 = [0u32; 8];
												let mut t561 = t557;
												while t561 != 0 {
													let j = t561.trailing_zeros() as usize;
													t561 &= t561 - 1;
													let t562 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), t558[j], t559[j], x67);
													t560[j] = t562;
												}
												t556 = core::mem::transmute::<[u32; 8], R<1>>(t560);
											} else {
												t556 = i0ccbb6aa19eaf48c(l, lid0, t550, x59, t552, x67);
											}
											x71 = R([vbslq_u32(t550[0], t556[0], x71[0])]);
										}
									}
								}
							}
							let t563: R<1> = R([vceqq_u32(x70[0], t9[0])]);
							let t564: R<1> = R([vceqq_u32(x70[0], t51[0])]);
							let t565: R<1> = R([vorrq_u32(t563[0], t564[0])]);
							let t566: R<1> = R([vceqq_u32(x70[0], t230[0])]);
							let t567: R<1> = R([vorrq_u32(t565[0], t566[0])]);
							let t568: R<1> = R([vandq_u32(t501[0], t567[0])]);
							{
								let t569 = splat(1u32.wrapping_shl(x67 as u32));
								let t570: R<1> = R([vorrq_u32(x66[0], t569[0])]);
								x66 = R([vbslq_u32(t568[0], t570[0], x66[0])]);
							}
							let t571: R<1> = R([vmulq_u32(t51[0], x72[0])]);
							let t572: R<1> = R([vaddq_u32(x4[0], t571[0])]);
							let t573 = words1(t572);
							stj_u32(t501, x70, |j| (x1 as *mut u8).add(t573[j] as usize * 1));
							let t574: R<1> = R([vaddq_u32(x72[0], t8[0])]);
							let t575: R<1> = R([vmulq_u32(t51[0], t574[0])]);
							let t576: R<1> = R([vaddq_u32(x4[0], t575[0])]);
							let t577 = words1(t576);
							stj_u32(t501, x71, |j| (x1 as *mut u8).add(t577[j] as usize * 1));
							let t578: R<1> = R([x69[0]]);
							let t579: R<1> = R([vaddq_u32(x72[0], t9[0])]);
							let t580: R<1> = R([vmulq_u32(t51[0], t579[0])]);
							let t581: R<1> = R([vaddq_u32(x4[0], t580[0])]);
							let t582 = words1(t581);
							stj_u32(t501, t578, |j| (x1 as *mut u8).add(t582[j] as usize * 1));
							let t583 = shr64(x69, 32u64 as u32);
							let t584: R<1> = R([t583[0]]);
							let t585: R<1> = R([vaddq_u32(x72[0], t481[0])]);
							let t586: R<1> = R([vmulq_u32(t51[0], t585[0])]);
							let t587: R<1> = R([vaddq_u32(x4[0], t586[0])]);
							let t588 = words1(t587);
							stj_u32(t501, t584, |j| (x1 as *mut u8).add(t588[j] as usize * 1));
							let t589: R<1> = R([vandq_u32(t501[0], live[0])]);
							let t590 = x67;
							x67 = x67.wrapping_add(1u32);
						}
						let t591 = splat(7u32);
						let t592: R<1> = R([vaddq_u32(x21[0], t591[0])]);
						let t593: R<1> = R([vmulq_u32(t51[0], t592[0])]);
						let t594: R<1> = R([vaddq_u32(x4[0], t593[0])]);
						let t595 = words1(t594);
						stj_u32(t381, x66, |j| (x1 as *mut u8).add(t595[j] as usize * 1));
						let t596: R<1> = R([vmulq_u32(t51[0], x41[0])]);
						let t597: R<1> = R([vaddq_u32(t55[0], t596[0])]);
						let t598: R<1> = R([vaddq_u32(x21[0], t597[0])]);
						x21 = R([vbslq_u32(t381[0], t598[0], x21[0])]);
						let t599 = ne64(x39, x9);
						let t600: R<1> = R([vandq_u32(t381[0], t599[0])]);
						{
							let t601 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							x24 = R([vbslq_u32(t600[0], t601[0], x24[0])]);
						}
					}
				}
				let t602: R<1> = R([vandq_u32(t212[0], live[0])]);
				let t603 = x35;
				x35 = x35.wrapping_add(1u32);
				t212 = R([vandq_u32(t212[0], live[0])]);
			}
			if any(&live) {
				let t604: R<1> = R([vandq_u32(live[0], x19[0])]);
				if any(&t604) {
					let t605: R<1> = R([vmulq_u32(t51[0], x21[0])]);
					let t606: R<1> = R([vaddq_u32(x4[0], t605[0])]);
					let t607 = words1(t606);
					stj_u32(t604, t55, |j| (x1 as *mut u8).add(t607[j] as usize * 1));
					let t608: R<1> = R([x7[0]]);
					let t609: R<1> = R([vaddq_u32(x21[0], t8[0])]);
					let t610: R<1> = R([vmulq_u32(t51[0], t609[0])]);
					let t611: R<1> = R([vaddq_u32(x4[0], t610[0])]);
					let t612 = words1(t611);
					stj_u32(t604, t608, |j| (x1 as *mut u8).add(t612[j] as usize * 1));
					let t613: R<1> = R([vaddq_u32(x21[0], t9[0])]);
					let t614: R<1> = R([vmulq_u32(t51[0], t613[0])]);
					let t615: R<1> = R([vaddq_u32(x4[0], t614[0])]);
					let t616 = words1(t615);
					stj_u32(t604, t7, |j| (x1 as *mut u8).add(t616[j] as usize * 1));
					let t617 = splat(3u32);
					let t618: R<1> = R([vaddq_u32(x21[0], t617[0])]);
					let t619: R<1> = R([vmulq_u32(t51[0], t618[0])]);
					let t620: R<1> = R([vaddq_u32(x4[0], t619[0])]);
					let t621 = splat(255u32);
					let t622 = words1(t620);
					stj_u32(t604, t621, |j| (x1 as *mut u8).add(t622[j] as usize * 1));
					let t623: R<1> = R([vaddq_u32(x21[0], t51[0])]);
					let t624: R<1> = R([vmulq_u32(t51[0], t623[0])]);
					let t625: R<1> = R([vaddq_u32(x4[0], t624[0])]);
					let t626 = words1(t625);
					stj_u32(t604, t1, |j| (x1 as *mut u8).add(t626[j] as usize * 1));
					let t627 = splat(5u32);
					let t628: R<1> = R([vaddq_u32(x21[0], t627[0])]);
					let t629: R<1> = R([vmulq_u32(t51[0], t628[0])]);
					let t630: R<1> = R([vaddq_u32(x4[0], t629[0])]);
					let t631 = words1(t630);
					stj_u32(t604, t1, |j| (x1 as *mut u8).add(t631[j] as usize * 1));
					let t632 = splat(6u32);
					let t633: R<1> = R([vaddq_u32(x21[0], t632[0])]);
					let t634: R<1> = R([vmulq_u32(t51[0], t633[0])]);
					let t635: R<1> = R([vaddq_u32(x4[0], t634[0])]);
					let t636 = words1(t635);
					stj_u32(t604, t1, |j| (x1 as *mut u8).add(t636[j] as usize * 1));
					let t637 = splat(7u32);
					let t638: R<1> = R([vaddq_u32(x21[0], t637[0])]);
					let t639: R<1> = R([vmulq_u32(t51[0], t638[0])]);
					let t640: R<1> = R([vaddq_u32(x4[0], t639[0])]);
					let t641 = words1(t640);
					stj_u32(t604, t7, |j| (x1 as *mut u8).add(t641[j] as usize * 1));
					let t642: R<1> = R([vaddq_u32(x4[0], t81[0])]);
					let t643 = words1(t642);
					stj_u32(t604, x22, |j| (x1 as *mut u8).add(t643[j] as usize * 1));
					res = R([vbslq_u32(t604[0], t7[0], res[0])]);
					live = R([vbicq_u32(live[0], t604[0])]);
				}
				if any(&live) {
					let t644: R<1> = R([vmulq_u32(t51[0], x21[0])]);
					let t645: R<1> = R([vaddq_u32(x4[0], t644[0])]);
					let t646 = splat(6u32);
					let t647 = words1(t645);
					stj_u32(live, t646, |j| (x1 as *mut u8).add(t647[j] as usize * 1));
					let t648: R<1> = R([x7[0]]);
					let t649: R<1> = R([vaddq_u32(x21[0], t8[0])]);
					let t650: R<1> = R([vmulq_u32(t51[0], t649[0])]);
					let t651: R<1> = R([vaddq_u32(x4[0], t650[0])]);
					let t652 = words1(t651);
					stj_u32(live, t648, |j| (x1 as *mut u8).add(t652[j] as usize * 1));
					let t653: R<1> = R([vaddq_u32(x21[0], t9[0])]);
					let t654: R<1> = R([vmulq_u32(t51[0], t653[0])]);
					let t655: R<1> = R([vaddq_u32(x4[0], t654[0])]);
					let t656 = words1(t655);
					stj_u32(live, x20, |j| (x1 as *mut u8).add(t656[j] as usize * 1));
					let t657 = splat(3u32);
					let t658: R<1> = R([vaddq_u32(x21[0], t657[0])]);
					let t659: R<1> = R([vmulq_u32(t51[0], t658[0])]);
					let t660: R<1> = R([vaddq_u32(x4[0], t659[0])]);
					let t661 = splat(255u32);
					let t662 = words1(t660);
					stj_u32(live, t661, |j| (x1 as *mut u8).add(t662[j] as usize * 1));
					let t663: R<1> = R([vaddq_u32(x21[0], t51[0])]);
					let t664: R<1> = R([vmulq_u32(t51[0], t663[0])]);
					let t665: R<1> = R([vaddq_u32(x4[0], t664[0])]);
					let t666 = words1(t665);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t666[j] as usize * 1));
					let t667 = splat(5u32);
					let t668: R<1> = R([vaddq_u32(x21[0], t667[0])]);
					let t669: R<1> = R([vmulq_u32(t51[0], t668[0])]);
					let t670: R<1> = R([vaddq_u32(x4[0], t669[0])]);
					let t671 = words1(t670);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t671[j] as usize * 1));
					let t672: R<1> = R([vaddq_u32(x21[0], t646[0])]);
					let t673: R<1> = R([vmulq_u32(t51[0], t672[0])]);
					let t674: R<1> = R([vaddq_u32(x4[0], t673[0])]);
					let t675 = words1(t674);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t675[j] as usize * 1));
					x74 = t7;
					x75 = 0u32;
					let mut t676 = live;
					loop {
						let t677 = splat(x75);
						let t678: R<1> = R([vcltq_u32(t677[0], x20[0])]);
						t676 = R([vandq_u32(t676[0], t678[0])]);
						if !any(&t676) { break; }
						let t679 = splat64(((-1i32) as i64) as u64);
						let t680 = splat64(((-1i32) as i64) as u64);
						let t681 = splat(x75);
						x76 = icfb1efb1c5c51427(l, lid0, t676, x0, x5, x6, t679, t680, t681);
						let t682: R<1> = R([vceqq_u32(x76[0], t1[0])]);
						let t683: R<1> = R([vandq_u32(t676[0], t682[0])]);
						{
							res = R([vbslq_u32(t683[0], t55[0], res[0])]);
							live = R([vbicq_u32(live[0], t683[0])]);
						}
						let t684: R<1> = R([vandq_u32(t676[0], live[0])]);
						if any(&t684) {
							let t685 = cat_w(lo(x76), Z1);
							x78 = i995e20939b5c3c3c(l, lid0, t684, x0, x5, t685, &mut x77);
							x79 = t7;
							let t686: R<1> = R([vaddq_u32(x21[0], t55[0])]);
							let t687 = splat(4u32.wrapping_mul(x75));
							x80 = R([vaddq_u32(t686[0], t687[0])]);
							let t688: R<1> = R([vceqq_u32(x78[0], t8[0])]);
							let t689: R<1> = R([vandq_u32(t684[0], t688[0])]);
							if any(&t689) {
								let t690: R<1>;
								let t691 = bits(&t689);
								if t691.count_ones() <= 2 {
									let t692 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let t693 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
									let t694 = core::mem::transmute::<R<2>, [u32; 16]>(x77);
									let mut t695 = [0u32; 8];
									let mut t696 = t691;
									while t696 != 0 {
										let j = t696.trailing_zeros() as usize;
										t696 &= t696 - 1;
										let t697 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t692[j], t693[j], ((t694[8 + j] as u64) << 32 | t694[j] as u64) as i64);
										t695[j] = t697;
									}
									t690 = core::mem::transmute::<[u32; 8], R<1>>(t695);
								} else {
									t690 = i942dc814623c258a(l, lid0, t689, x1, x4, x21, x77);
								}
								x81 = t690;
								let t698: R<1> = R([vceqq_u32(x81[0], t1[0])]);
								let t699: R<1> = R([vandq_u32(t689[0], t698[0])]);
								{
									res = R([vbslq_u32(t699[0], t646[0], res[0])]);
									live = R([vbicq_u32(live[0], t699[0])]);
								}
								let t700: R<1> = R([vandq_u32(t689[0], live[0])]);
								if any(&t700) {
									x78 = R([vbslq_u32(t700[0], t9[0], x78[0])]);
									let t701: R<1> = R([vaddq_u32(x81[0], t8[0])]);
									let t702: R<1> = R([vmulq_u32(t51[0], t701[0])]);
									let t703: R<1> = R([vaddq_u32(x4[0], t702[0])]);
									let t704 = ix_on(t700, t703);
									let t705 = ld_u32(x1 as *const u8, t704, 1);
									x79 = R([vbslq_u32(t700[0], t705[0], x79[0])]);
								}
							}
							let t706: R<1> = R([vbicq_u32(t684[0], t688[0])]);
							if any(&t706) {
								let t707: R<1> = R([vceqq_u32(x78[0], t646[0])]);
								let t708: R<1> = R([vandq_u32(t706[0], t707[0])]);
								{
									res = R([vbslq_u32(t708[0], t646[0], res[0])]);
									live = R([vbicq_u32(live[0], t708[0])]);
								}
								let t709: R<1> = R([vbicq_u32(t706[0], t707[0])]);
								if any(&t709) {
									let t710: R<1> = R([vceqq_u32(x78[0], t7[0])]);
									let t711: R<1> = R([vandq_u32(t709[0], t710[0])]);
									{
										res = R([vbslq_u32(t711[0], t55[0], res[0])]);
										live = R([vbicq_u32(live[0], t711[0])]);
									}
								}
							}
							let t712: R<1> = R([vandq_u32(t684[0], live[0])]);
							if any(&t712) {
								let t713 = splat(1u32.wrapping_shl(x75 as u32));
								let t714: R<1> = R([vorrq_u32(x74[0], t713[0])]);
								x74 = R([vbslq_u32(t712[0], t714[0], x74[0])]);
								let t715: R<1> = R([vmulq_u32(t51[0], x80[0])]);
								let t716: R<1> = R([vaddq_u32(x4[0], t715[0])]);
								let t717 = words1(t716);
								stj_u32(t712, x78, |j| (x1 as *mut u8).add(t717[j] as usize * 1));
								let t718: R<1> = R([vaddq_u32(x80[0], t8[0])]);
								let t719: R<1> = R([vmulq_u32(t51[0], t718[0])]);
								let t720: R<1> = R([vaddq_u32(x4[0], t719[0])]);
								let t721 = words1(t720);
								stj_u32(t712, x79, |j| (x1 as *mut u8).add(t721[j] as usize * 1));
								let t722: R<1> = R([x77[0]]);
								let t723: R<1> = R([vaddq_u32(x80[0], t9[0])]);
								let t724: R<1> = R([vmulq_u32(t51[0], t723[0])]);
								let t725: R<1> = R([vaddq_u32(x4[0], t724[0])]);
								let t726 = words1(t725);
								stj_u32(t712, t722, |j| (x1 as *mut u8).add(t726[j] as usize * 1));
								let t727 = shr64(x77, 32u64 as u32);
								let t728: R<1> = R([t727[0]]);
								let t729: R<1> = R([vaddq_u32(x80[0], t657[0])]);
								let t730: R<1> = R([vmulq_u32(t51[0], t729[0])]);
								let t731: R<1> = R([vaddq_u32(x4[0], t730[0])]);
								let t732 = words1(t731);
								stj_u32(t712, t728, |j| (x1 as *mut u8).add(t732[j] as usize * 1));
							}
						}
						let t733: R<1> = R([vandq_u32(t676[0], live[0])]);
						let t734 = x75;
						x75 = x75.wrapping_add(1u32);
						t676 = R([vandq_u32(t676[0], live[0])]);
					}
					if any(&live) {
						let t735 = splat(7u32);
						let t736: R<1> = R([vaddq_u32(x21[0], t735[0])]);
						let t737: R<1> = R([vmulq_u32(t51[0], t736[0])]);
						let t738: R<1> = R([vaddq_u32(x4[0], t737[0])]);
						let t739 = words1(t738);
						stj_u32(live, x74, |j| (x1 as *mut u8).add(t739[j] as usize * 1));
						let t740: R<1> = R([vaddq_u32(x4[0], t81[0])]);
						let t741 = words1(t740);
						stj_u32(live, x22, |j| (x1 as *mut u8).add(t741[j] as usize * 1));
						res = R([vbslq_u32(live[0], t7[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `consolidate_enckeys_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c877926095904a8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_76: u32 = 0;
	let mut x9_92: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i841aecc0a15585cd(l, lid0, live, x0, x1, x2, 1i32 != 0);
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = if9ee2fac816f33cf(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_76 = (t5.as_ptr().wrapping_add(76) as *const u32).read_unaligned();
	x9_92 = (t5.as_ptr().wrapping_add(92) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = 2u32.wrapping_mul(x9_76).wrapping_mul(x9_92);
	}
	res = t7;
	return res;
}

/// `clif_f16_parent_step`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c96d54672b12719(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<2> {
	let [mut x4, mut x6, mut x7] = [Z1; 3];
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat64(4294967295u64);
		res = R(core::array::from_fn(|r| vbslq_u32(t2[0], t3[r], res[r])));
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = splat(1u32);
		x4 = R([vsubq_u32(x3[0], t4[0])]);
		let t5: R<2>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t11 = [0u32; 16];
			let mut t12 = t6;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = iee7b28b6d3293f87(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				let t14: u64 = t13;
				t11[j] = t14 as u32;
				t11[8 + j] = (t14 >> 32) as u32;
			}
			t5 = core::mem::transmute::<[u32; 16], R<2>>(t11);
		} else {
			t5 = i82ac07425ed4ddce(l, lid0, live, x0, x1, x2, x4);
		}
		x5 = t5;
		let t15: R<1> = R([vandq_u32(x5[0], t4[0])]);
		let t16 = eq64(cat_w(t15, Z1), splat64(0u64));
		let t17: R<1> = R([vandq_u32(live[0], t16[0])]);
		{
			let t18 = cat_w(lo(x4), Z1);
			res = R(core::array::from_fn(|r| vbslq_u32(t17[0], t18[r], res[r])));
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		if any(&live) {
			let t19 = shr64(x5, 2u64 as u32);
			x6 = R([t19[0]]);
			let t20: R<1> = R([vsubq_u32(x6[0], t4[0])]);
			let t21: R<1> = R([vcgeq_u32(t20[0], x3[0])]);
			let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
			{
				let t23 = splat64(4294967295u64);
				res = R(core::array::from_fn(|r| vbslq_u32(t22[0], t23[r], res[r])));
				live = R([vbicq_u32(live[0], t22[0])]);
			}
			if any(&live) {
				x7 = R([vsubq_u32(x3[0], x6[0])]);
				let t24 = splat(2u32);
				let t25: R<1> = R([vandq_u32(x5[0], t24[0])]);
				let t26 = ne64(cat_w(t25, Z1), splat64(0u64));
				let t27: R<1> = R([vandq_u32(live[0], t26[0])]);
				{
					let t28 = cat_w(lo(x7), Z1);
					res = R(core::array::from_fn(|r| vbslq_u32(t27[0], t28[r], res[r])));
					live = R([vbicq_u32(live[0], t27[0])]);
				}
				if any(&live) {
					let t29: R<1> = R([vceqq_u32(x7[0], t0[0])]);
					let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
					{
						let t31 = splat64(4294967295u64);
						res = R(core::array::from_fn(|r| vbslq_u32(t30[0], t31[r], res[r])));
						live = R([vbicq_u32(live[0], t30[0])]);
					}
					if any(&live) {
						let t32: u64 = 1u64.wrapping_shl(32u64 as u32);
						let t33 = splat(t32 as u32);
						let t34 = splat((t32 >> 32) as u32);
						let t35: R<1> = R([vorrq_u32(t33[0], x7[0])]);
						let t36 = cat_w(t35, lo(t34));
						res = R(core::array::from_fn(|r| vbslq_u32(live[0], t36[r], res[r])));
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `phase_enc`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3cdec83c7e144a50(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut x9: [R<2>; 6] = [Z2; 6];
	let mut x10: [R<2>; 6] = [Z2; 6];
	let mut x11: [R<2>; 6] = [Z2; 6];
	let mut x12: [R<2>; 6] = [Z2; 6];
	let mut x13: [R<2>; 6] = [Z2; 6];
	let mut x14: [R<2>; 6] = [Z2; 6];
	let mut x16: [R<2>; 6] = [Z2; 6];
	let mut x15: [R<2>; 6] = [Z2; 6];
	let mut x17: [R<2>; 6] = [Z2; 6];
	let mut x18: [R<1>; 6] = [Z1; 6];
	let mut x5: u32 = 0;
	let mut x27: u32 = 0;
	let mut x32: u32 = 0;
	let mut x34: u32 = 0;
	let mut x37: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x8, mut x23, mut x24, mut x28, mut x38] = [Z1; 10];
	let [mut x19, mut x20, mut x21, mut x22, mut x25, mut x26, mut x29, mut x30, mut x31, mut x33, mut x35_0, mut x36_0, mut x35_8, mut x36_8] = [Z2; 14];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(88u64 as usize) as *const u8, t1, 352);
	let t3 = iota(x1);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(8 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x2 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(88u64 as usize) as *const u8, t5, 352);
	let mut t7x = [0u32; 8];
	let mut t7y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t7x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(8 * r), t6[r]); }
	for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_rem(t7y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t7x.as_ptr().add(0))]);
	let t8 = ix_on(live, t0);
	let t9 = ld_u64(x0b.wrapping_add(32u64 as usize).wrapping_add(184u64 as usize) as *const u8, t8, 352);
	x4 = i9fca4691bd1014ce(l, lid0, live, x0b.wrapping_add(240u64 as usize), x0i, t9, x2);
	let t10 = Z1;
	let t11: R<1> = R([vceqq_u32(x4[0], t10[0])]);
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	{
		live = R([vbicq_u32(live[0], t12[0])]);
	}
	if any(&live) {
		let t13 = ix_on(live, t0);
		let t14 = ld_u32(x0b.wrapping_add(240u64 as usize).wrapping_add(72u64 as usize) as *const u8, t13, 352);
		let t15 = splat(2u32);
		let t16: R<1> = R([vceqq_u32(t14[0], t15[0])]);
		let mut t17 = Z1;
		let t18: R<1> = R([vandq_u32(live[0], t16[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], t16[0])]);
		{
			let t20 = splat(128u32);
			let t21: R<1> = R([vmulq_u32(x3[0], t20[0])]);
			let t22: R<1> = R([vshlq_u32(t21[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
			t17 = R([vbslq_u32(t18[0], t22[0], t17[0])]);
		}
		{
			t17 = R([vbslq_u32(t19[0], t10[0], t17[0])]);
		}
		let t23 = ia3ae3cb3109ff31a(l, lid0, live, x0b.wrapping_add(240u64 as usize), x0i, x2, t10, t17);
		let t24 = splat(128u32);
		let t25: R<1> = R([vmulq_u32(x3[0], t24[0])]);
		let t26 = iota(0u32);
		let t27 = ix_on(live, t26);
		let t28 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t27, 32);
		x6 = R([vsubq_u32(t25[0], t28[0])]);
		let t29 = ix_on(live, t26);
		let t30 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t29, 32);
		let t31: R<1> = R([vaddq_u32(x6[0], t24[0])]);
		x7 = i64966da535ac2d9c(l, lid0, live, t30, t31);
		let t32 = splat(6u32);
		x8 = R([vceqq_u32(x4[0], t32[0])]);
		x19 = i04601883ceb9c1e3(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t10);
		x20 = i3bbfba42b82c8d52(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t10, x8);
		let t33 = ix_on(live, t26);
		let t34 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t33, 32);
		let t35 = splat(1u32);
		let t36: R<1> = R([vsubq_u32(t34[0], t35[0])]);
		x21 = i04601883ceb9c1e3(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t36);
		let t37 = ix_on(live, t26);
		let t38 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t37, 32);
		let t39: R<1> = R([vsubq_u32(t38[0], t35[0])]);
		x22 = i3bbfba42b82c8d52(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t39, x8);
		x23 = R([vcgtq_u32(x6[0], t10[0])]);
		x24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		let mut t40 = Z2;
		let t41: R<1> = R([vandq_u32(live[0], x23[0])]);
		let t42: R<1> = R([vbicq_u32(live[0], x23[0])]);
		if any(&t41) {
			let t43: R<1> = R([vsubq_u32(x6[0], t35[0])]);
			let t44 = i04601883ceb9c1e3(l, lid0, t41, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t43);
			t40 = R(core::array::from_fn(|r| vbslq_u32(t41[0], t44[r], t40[r])));
		}
		{
			let t45 = splat64(0i64 as u64);
			t40 = R(core::array::from_fn(|r| vbslq_u32(t42[0], t45[r], t40[r])));
		}
		x25 = t40;
		let mut t46 = Z2;
		let t47: R<1> = R([vandq_u32(live[0], x23[0])]);
		let t48: R<1> = R([vbicq_u32(live[0], x23[0])]);
		if any(&t47) {
			let t49: R<1> = R([vsubq_u32(x6[0], t35[0])]);
			let t50 = i3bbfba42b82c8d52(l, lid0, t47, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t49, x8);
			t46 = R(core::array::from_fn(|r| vbslq_u32(t47[0], t50[r], t46[r])));
		}
		{
			let t51 = splat64(0i64 as u64);
			t46 = R(core::array::from_fn(|r| vbslq_u32(t48[0], t51[r], t46[r])));
		}
		x26 = t46;
		x27 = 0u32;
		let mut t52 = live;
		loop {
			let t53 = splat(x27);
			let t54: R<1> = R([vcltq_u32(t53[0], x4[0])]);
			t52 = R([vandq_u32(t52[0], t54[0])]);
			if !any(&t52) { break; }
			let t55: R<2>;
			let t56 = bits(&t52);
			if t56.count_ones() <= 2 {
				let t57 = core::mem::transmute::<R<2>, [u32; 16]>(x19);
				let t58 = core::mem::transmute::<R<2>, [u32; 16]>(x20);
				let mut t59 = [0u32; 16];
				let mut t60 = t56;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					let t61 = iefb0112ff9c6b25b(l, lid0, splat(u32::MAX), x27, ((t57[8 + j] as u64) << 32 | t57[j] as u64) as i64, ((t58[8 + j] as u64) << 32 | t58[j] as u64) as i64);
					let t62: u64 = t61 as u64;
					t59[j] = t62 as u32;
					t59[8 + j] = (t62 >> 32) as u32;
				}
				t55 = core::mem::transmute::<[u32; 16], R<2>>(t59);
			} else {
				let t63 = splat(x27);
				t55 = ie95de5869cc4d87b(l, lid0, t52, t63, x19, x20);
			}
			let t64 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			x9[t64] = R(core::array::from_fn(|r| vbslq_u32(t52[0], t55[r], x9[t64][r])));
			let t65 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t66: R<2>;
			let t67 = bits(&t52);
			if t67.count_ones() <= 2 {
				let t68 = core::mem::transmute::<R<2>, [u32; 16]>(x21);
				let t69 = core::mem::transmute::<R<2>, [u32; 16]>(x22);
				let mut t70 = [0u32; 16];
				let mut t71 = t67;
				while t71 != 0 {
					let j = t71.trailing_zeros() as usize;
					t71 &= t71 - 1;
					let t72 = iefb0112ff9c6b25b(l, lid0, splat(u32::MAX), x27, ((t68[8 + j] as u64) << 32 | t68[j] as u64) as i64, ((t69[8 + j] as u64) << 32 | t69[j] as u64) as i64);
					let t73: u64 = t72 as u64;
					t70[j] = t73 as u32;
					t70[8 + j] = (t73 >> 32) as u32;
				}
				t66 = core::mem::transmute::<[u32; 16], R<2>>(t70);
			} else {
				let t74 = splat(x27);
				t66 = ie95de5869cc4d87b(l, lid0, t52, t74, x21, x22);
			}
			let t75 = ix_on(t52, t26);
			let t76 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t75, 32);
			let t77: R<2>;
			let t78 = bits(&t52);
			if t78.count_ones() <= 2 {
				let t79 = core::mem::transmute::<R<2>, [u32; 16]>(x9[t65]);
				let t80 = core::mem::transmute::<R<2>, [u32; 16]>(t66);
				let t81 = core::mem::transmute::<R<1>, [u32; 8]>(t76);
				let mut t82 = [0u32; 16];
				let mut t83 = t78;
				while t83 != 0 {
					let j = t83.trailing_zeros() as usize;
					t83 &= t83 - 1;
					let t84 = i477b64830f37bf10(l, lid0, splat(u32::MAX), ((t79[8 + j] as u64) << 32 | t79[j] as u64) as i64, ((t80[8 + j] as u64) << 32 | t80[j] as u64) as i64, t81[j]);
					let t85: u64 = t84 as u64;
					t82[j] = t85 as u32;
					t82[8 + j] = (t85 >> 32) as u32;
				}
				t77 = core::mem::transmute::<[u32; 16], R<2>>(t82);
			} else {
				t77 = i8173a8c2b63de0e2(l, lid0, t52, x9[t65], t66, t76);
			}
			let t86 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			x10[t86] = R(core::array::from_fn(|r| vbslq_u32(t52[0], t77[r], x10[t86][r])));
			let t87 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t88 = splat64(9223372036854775807i64 as u64);
			x11[t87] = R(core::array::from_fn(|r| vbslq_u32(t52[0], t88[r], x11[t87][r])));
			let t89 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t90 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
			x12[t89] = R(core::array::from_fn(|r| vbslq_u32(t52[0], t90[r], x12[t89][r])));
			let t91: R<2>;
			let t92 = bits(&t52);
			if t92.count_ones() <= 2 {
				let t93 = core::mem::transmute::<R<2>, [u32; 16]>(x25);
				let t94 = core::mem::transmute::<R<2>, [u32; 16]>(x26);
				let mut t95 = [0u32; 16];
				let mut t96 = t92;
				while t96 != 0 {
					let j = t96.trailing_zeros() as usize;
					t96 &= t96 - 1;
					let t97 = iefb0112ff9c6b25b(l, lid0, splat(u32::MAX), x27, ((t93[8 + j] as u64) << 32 | t93[j] as u64) as i64, ((t94[8 + j] as u64) << 32 | t94[j] as u64) as i64);
					let t98: u64 = t97 as u64;
					t95[j] = t98 as u32;
					t95[8 + j] = (t98 >> 32) as u32;
				}
				t91 = core::mem::transmute::<[u32; 16], R<2>>(t95);
			} else {
				let t99 = splat(x27);
				t91 = ie95de5869cc4d87b(l, lid0, t52, t99, x25, x26);
			}
			let t100 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			x13[t100] = R(core::array::from_fn(|r| vbslq_u32(t52[0], t91[r], x13[t100][r])));
			let t101 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t102 = splat64(!0u64);
			x14[t101] = R(core::array::from_fn(|r| vbslq_u32(t52[0], t102[r], x14[t101][r])));
			let t103 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t104 = splat64(9223372036854775807i64 as u64);
			x16[t103] = R(core::array::from_fn(|r| vbslq_u32(t52[0], t104[r], x16[t103][r])));
			let t105 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t106 = splat64(0u64);
			x15[t105] = R(core::array::from_fn(|r| vbslq_u32(t52[0], t106[r], x15[t105][r])));
			let t107 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t108 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
			x17[t107] = R(core::array::from_fn(|r| vbslq_u32(t52[0], t108[r], x17[t107][r])));
			let t109 = (x27 as u64).wrapping_mul(4u64) as usize / 4;
			x18[t109] = R([vbslq_u32(t52[0], t10[0], x18[t109][0])]);
			let t110: R<1> = R([vandq_u32(t52[0], live[0])]);
			let t111 = x27;
			x27 = x27.wrapping_add(1u32);
		}
		x28 = x6;
		let mut t112 = live;
		loop {
			let t113: R<1> = R([vcltq_u32(x28[0], x7[0])]);
			t112 = R([vandq_u32(t112[0], t113[0])]);
			if !any(&t112) { break; }
			x29 = i04601883ceb9c1e3(l, lid0, t112, x0b, x0i, t23.as_ptr() as *const u8, 0u32, x28);
			x30 = i3bbfba42b82c8d52(l, lid0, t112, x0b, x0i, t23.as_ptr() as *const u8, 0u32, x28, x8);
			x31 = x29 - x30;
			let t114 = x29 ^ x30;
			let t115 = x29 ^ x31;
			let t116 = t114 & t115;
			let t117 = lt64s(t116, splat64(0i64 as u64));
			let t118: R<1> = R([vandq_u32(x8[0], t117[0])]);
			let t119: R<1> = R([vorrq_u32(x24[0], t118[0])]);
			x24 = R([vbslq_u32(t112[0], t119[0], x24[0])]);
			x32 = 0u32;
			let mut t120 = t112;
			loop {
				let t121 = splat(x32);
				let t122: R<1> = R([vcltq_u32(t121[0], x4[0])]);
				t120 = R([vandq_u32(t120[0], t122[0])]);
				if !any(&t120) { break; }
				let t123: R<2>;
				let t124 = bits(&t120);
				if t124.count_ones() <= 2 {
					let t125 = core::mem::transmute::<R<2>, [u32; 16]>(x29);
					let t126 = core::mem::transmute::<R<2>, [u32; 16]>(x30);
					let mut t127 = [0u32; 16];
					let mut t128 = t124;
					while t128 != 0 {
						let j = t128.trailing_zeros() as usize;
						t128 &= t128 - 1;
						let t129 = iefb0112ff9c6b25b(l, lid0, splat(u32::MAX), x32, ((t125[8 + j] as u64) << 32 | t125[j] as u64) as i64, ((t126[8 + j] as u64) << 32 | t126[j] as u64) as i64);
						let t130: u64 = t129 as u64;
						t127[j] = t130 as u32;
						t127[8 + j] = (t130 >> 32) as u32;
					}
					t123 = core::mem::transmute::<[u32; 16], R<2>>(t127);
				} else {
					let t131 = splat(x32);
					t123 = ie95de5869cc4d87b(l, lid0, t120, t131, x29, x30);
				}
				x33 = t123;
				let t132 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				let t133 = lt64s(x33, x11[t132]);
				let mut t134 = Z2;
				let t135: R<1> = R([vandq_u32(t120[0], t133[0])]);
				let t136: R<1> = R([vbicq_u32(t120[0], t133[0])]);
				{
					t134 = R(core::array::from_fn(|r| vbslq_u32(t135[0], x33[r], t134[r])));
				}
				{
					let t137 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
					t134 = R(core::array::from_fn(|r| vbslq_u32(t136[0], x11[t137][r], t134[r])));
				}
				let t138 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x11[t138] = R(core::array::from_fn(|r| vbslq_u32(t120[0], t134[r], x11[t138][r])));
				let t139 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				let t140 = lt64s(x12[t139], x33);
				let mut t141 = Z2;
				let t142: R<1> = R([vandq_u32(t120[0], t140[0])]);
				let t143: R<1> = R([vbicq_u32(t120[0], t140[0])]);
				{
					t141 = R(core::array::from_fn(|r| vbslq_u32(t142[0], x33[r], t141[r])));
				}
				{
					let t144 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
					t141 = R(core::array::from_fn(|r| vbslq_u32(t143[0], x12[t144][r], t141[r])));
				}
				let t145 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x12[t145] = R(core::array::from_fn(|r| vbslq_u32(t120[0], t141[r], x12[t145][r])));
				let t146 = (x32 as u64).wrapping_mul(4u64) as usize / 4;
				let t147: R<1> = R([vmvnq_u32(x23[0])]);
				let t148 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				let t149 = ne64(x33, x13[t148]);
				let t150: R<1> = R([vorrq_u32(t147[0], t149[0])]);
				let mut t151 = Z1;
				let t152: R<1> = R([vandq_u32(t120[0], t150[0])]);
				let t153: R<1> = R([vbicq_u32(t120[0], t150[0])]);
				{
					t151 = R([vbslq_u32(t152[0], t35[0], t151[0])]);
				}
				{
					t151 = R([vbslq_u32(t153[0], t10[0], t151[0])]);
				}
				let t154: R<1> = R([vaddq_u32(x18[t146][0], t151[0])]);
				x18[t146] = R([vbslq_u32(t120[0], t154[0], x18[t146][0])]);
				let t155 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x13[t155] = R(core::array::from_fn(|r| vbslq_u32(t120[0], x33[r], x13[t155][r])));
				let t156 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				let t157 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				let t158 = ie76baf3ba956a120(l, lid0, t120, x33, x9[t156], x28, x10[t157]);
				let t159 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x35_0 = x14[t159];
				let t160 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x35_8 = x16[t160];
				let t161 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x36_0 = x15[t161];
				let t162 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x36_8 = x17[t162];
				let mut t163 = [[0u8; 16]; 8];
				let t164 = core::mem::transmute::<R<2>, [u32; 16]>(x35_0);
				let t165 = core::mem::transmute::<R<2>, [u32; 16]>(x35_8);
				for j in 0..8 { (t163[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t164[8 + j] as u64) << 32 | t164[j] as u64); (t163[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t165[8 + j] as u64) << 32 | t165[j] as u64) as i64); }
				let t166 = iaa4a33f2b90f3199(l, lid0, t120, t163.as_ptr() as *const u8, 0u32, t158.as_ptr() as *const u8, 0u32);
				let t167 = ix_on(t120, t26);
				x35_0 = ld_u64((t166.as_ptr() as *const u8) as *const u8, t167, 16);
				let t168 = ix_on(t120, t26);
				x35_8 = ld_u64((t166.as_ptr() as *const u8).wrapping_add(8) as *const u8, t168, 16);
				let mut t169 = [[0u8; 16]; 8];
				let t170 = core::mem::transmute::<R<2>, [u32; 16]>(x36_0);
				let t171 = core::mem::transmute::<R<2>, [u32; 16]>(x36_8);
				for j in 0..8 { (t169[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t170[8 + j] as u64) << 32 | t170[j] as u64); (t169[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t171[8 + j] as u64) << 32 | t171[j] as u64) as i64); }
				let t172 = i4d053d48d59f3043(l, lid0, t120, t169.as_ptr() as *const u8, 0u32, t158.as_ptr() as *const u8, 0u32);
				let t173 = ix_on(t120, t26);
				x36_0 = ld_u64((t172.as_ptr() as *const u8) as *const u8, t173, 16);
				let t174 = ix_on(t120, t26);
				x36_8 = ld_u64((t172.as_ptr() as *const u8).wrapping_add(8) as *const u8, t174, 16);
				let t175 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x14[t175] = R(core::array::from_fn(|r| vbslq_u32(t120[0], x35_0[r], x14[t175][r])));
				let t176 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x16[t176] = R(core::array::from_fn(|r| vbslq_u32(t120[0], x35_8[r], x16[t176][r])));
				let t177 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x15[t177] = R(core::array::from_fn(|r| vbslq_u32(t120[0], x36_0[r], x15[t177][r])));
				let t178 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x17[t178] = R(core::array::from_fn(|r| vbslq_u32(t120[0], x36_8[r], x17[t178][r])));
				let t179: R<1> = R([vandq_u32(t120[0], live[0])]);
				let t180 = x32;
				x32 = x32.wrapping_add(1u32);
			}
			x23 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			let t181: R<1> = R([vandq_u32(t112[0], live[0])]);
			let t182: R<1> = R([vaddq_u32(x28[0], t35[0])]);
			let t183 = x28;
			x28 = t182;
		}
		x37 = 0u32;
		let mut t184 = live;
		loop {
			let t185 = splat(x37);
			let t186: R<1> = R([vcltq_u32(t185[0], x4[0])]);
			t184 = R([vandq_u32(t184[0], t186[0])]);
			if !any(&t184) { break; }
			let t187: R<1>;
			let t188 = bits(&t184);
			if t188.count_ones() <= 2 {
				let t189 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let t190 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t191 = [0u32; 8];
				let mut t192 = t188;
				while t192 != 0 {
					let j = t192.trailing_zeros() as usize;
					t192 &= t192 - 1;
					let t193: *const u8 = (x0b.wrapping_add(240u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352));
					let t194 = i4d3fc0f9a8c091bd(l, lid0, splat(u32::MAX), t193, t189[j], t190[j], x37);
					t191[j] = t194;
				}
				t187 = core::mem::transmute::<[u32; 8], R<1>>(t191);
			} else {
				let t195 = splat(x37);
				t187 = i5b4abc1025b10e9d(l, lid0, t184, x0b.wrapping_add(240u64 as usize), x0i, x2, x3, t195);
			}
			x38 = t187;
			let t196 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t197 = ix_on(t184, t0);
			let t198 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t197, 352);
			let t199: R<1> = R([x38[0]]);
			let t200 = t198 + cat_w(t199, Z1);
			sta_u64(t200, t184, x11[t196]);
			let t201 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t202 = ix_on(t184, t0);
			let t203 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t202, 352);
			let t204 = splat(8u32);
			let t205: R<1> = R([vaddq_u32(x38[0], t204[0])]);
			let t206: R<1> = R([t205[0]]);
			let t207 = t203 + cat_w(t206, Z1);
			sta_u64(t207, t184, x12[t201]);
			let t208 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t209 = ix_on(t184, t0);
			let t210 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t209, 352);
			let t211 = splat(16u32);
			let t212: R<1> = R([vaddq_u32(x38[0], t211[0])]);
			let t213: R<1> = R([t212[0]]);
			let t214 = t210 + cat_w(t213, Z1);
			sta_u64(t214, t184, x14[t208]);
			let t215 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t216 = ix_on(t184, t0);
			let t217 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t216, 352);
			let t218 = splat(24u32);
			let t219: R<1> = R([vaddq_u32(x38[0], t218[0])]);
			let t220: R<1> = R([t219[0]]);
			let t221 = t217 + cat_w(t220, Z1);
			sta_u64(t221, t184, x16[t215]);
			let t222 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t223 = ix_on(t184, t0);
			let t224 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t223, 352);
			let t225 = splat(32u32);
			let t226: R<1> = R([vaddq_u32(x38[0], t225[0])]);
			let t227: R<1> = R([t226[0]]);
			let t228 = t224 + cat_w(t227, Z1);
			sta_u64(t228, t184, x15[t222]);
			let t229 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t230 = ix_on(t184, t0);
			let t231 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t230, 352);
			let t232 = splat(40u32);
			let t233: R<1> = R([vaddq_u32(x38[0], t232[0])]);
			let t234: R<1> = R([t233[0]]);
			let t235 = t231 + cat_w(t234, Z1);
			sta_u64(t235, t184, x17[t229]);
			let t236 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
			let t237: R<1> = R([vandq_u32(vdupq_n_u32(if x37 == 0u32 { u32::MAX } else { 0 }), x24[0])]);
			let mut t238 = Z1;
			let t239: R<1> = R([vandq_u32(t184[0], t237[0])]);
			let t240: R<1> = R([vbicq_u32(t184[0], t237[0])]);
			{
				let t241 = splat(65536u32);
				t238 = R([vbslq_u32(t239[0], t241[0], t238[0])]);
			}
			{
				t238 = R([vbslq_u32(t240[0], t10[0], t238[0])]);
			}
			let t242: R<1> = R([vorrq_u32(x18[t236][0], t238[0])]);
			let t243 = ix_on(t184, t0);
			let t244 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t243, 352);
			let t245 = splat(56u32);
			let t246: R<1> = R([vaddq_u32(x38[0], t245[0])]);
			let t247: R<1> = R([t246[0]]);
			let t248 = t244 + cat_w(t247, Z1);
			sta_u32(t248, t184, t242);
			let t249: R<1> = R([vandq_u32(t184[0], live[0])]);
			let t250 = x37;
			x37 = x37.wrapping_add(1u32);
		}
	}
}

/// `clif_tape_first_child`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d224947887b68bd(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((12u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t1 = lda_u32(t0, live);
	let t2 = splat(17u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(t3[0], live[0])]);
	if any(&t4) {
		res = i29a10be0c0972377(l, lid0, live, x0, x1, x2, x3);
		return res;
	}
	res = i177615c9c5bebd40(l, lid0, live, x0, x1, x2, x3);
	return res;
}

/// `clif_f16_number`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d2eea09c6c74b0a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let [mut x4, mut x5, mut x6] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	let t1 = i362aa42edd4b3eca(l, lid0, live, x0, x1, x2, 0u32, t0);
	let t2 = splat(1023u32);
	let t3: R<1> = R([vandq_u32(x3[0], t2[0])]);
	let t4 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x1)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x2)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t1)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t3)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(1u32))));
	x4 = R([t4[0]]);
	x5 = i3fdfca3265b8e8ff(l, lid0, live, x0, x1, x2, 76u32);
	let t5: R<1> = R([vcltq_u32(x4[0], x5[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		res = R([vbslq_u32(t6[0], x4[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t7: R<2>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t10 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t13 = [0u32; 16];
			let mut t14 = t8;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i38e6f43a850a4569(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, 0u32, t12[j]);
				let t16: u64 = t15;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 16], R<2>>(t13);
		} else {
			t7 = iad011ab2fd400934(l, lid0, live, x0, x1, x2, 0u32, x3);
		}
		x6 = R([t7[0]]);
		let t17: R<1> = R([vsubq_u32(x4[0], x5[0])]);
		let t18: R<1>;
		let t19 = bits(&live);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t21 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t22 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t23 = [0u32; 8];
			let mut t24 = t19;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i038efe0b189c8eaa(l, lid0, splat(u32::MAX), ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, 80u32);
				t23[j] = t25;
			}
			t18 = core::mem::transmute::<[u32; 8], R<1>>(t23);
		} else {
			t18 = i3fdfca3265b8e8ff(l, lid0, live, x0, x1, x2, 80u32);
		}
		let t26: R<1> = R([vmulq_u32(t17[0], t18[0])]);
		let t27: R<1> = R([vaddq_u32(x5[0], t26[0])]);
		let t28: R<1> = R([vaddq_u32(t27[0], x6[0])]);
		res = R([vbslq_u32(live[0], t28[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ch_view_node_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d6e11819a6812e6(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (2u32)) {
		t0 = 3u32;
	} else {
		let t1: u32;
		if ((x0) == (3u32)) {
			t1 = 2u32;
		} else {
			let t2: u32;
			if ((x0) == (6u32)) {
				t2 = 4294967295u32;
			} else {
				t2 = 1u32;
			}
			t1 = t2;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `merge_place_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3daadd5e4900a130(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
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
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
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
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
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
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = iaa81c77728185438(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2, 0i32 != 0);
	let t17 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = iota(0u32);
	let t19 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t18, 208);
	let t20 = ia88c326129157283(l, lid0, splat(u32::MAX), t17, t19);
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	ia870ef899d922695(l, lid0, t16.as_ptr() as *const u8, 0u32, t20.as_ptr() as *const u8, 0u32, x39, x35, x30, x31, shared);
}

/// `fx_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e0b48153e3edc2e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add((384u32.wrapping_add(8u32.wrapping_mul(x1)).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `merge_segments_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e276f8bffe8f9cf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_204: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i841aecc0a15585cd(l, lid0, live, x0, x1, x2, 0i32 != 0);
	x6_204 = (t0.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_204);
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x6_204;
	return res;
}

/// `delta_touch`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e3235967d463520(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(t1)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x1))));
	}
}

/// `wv_px_first`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e45e3cada239277(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) -> R<1> {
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
				let t6 = if0fc942ef121545b(l, lid0, splat(u32::MAX), x0, 520u32, x6);
				t4[j] = t6;
			}
			t2 = core::mem::transmute::<[u32; 8], R<1>>(t4);
		} else {
			let t7 = if0fc942ef121545b(l, lid0, t0, x0, 520u32, x6);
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
					let t28 = i325f0b5007266986(l, lid0, splat(u32::MAX), x0, x1, x2, x6, x8);
					t26[j] = vgetq_lane_u32::<0>(t28[0]);
				}
				t24 = core::mem::transmute::<[u32; 8], R<1>>(t26);
			} else {
				t24 = i325f0b5007266986(l, lid0, t18, x0, x1, x2, x6, x8);
			}
			let t29 = splat(x5);
			let t30: R<1> = R([vceqq_u32(t24[0], t29[0])]);
			let t31: R<1> = R([vandq_u32(t18[0], t30[0])]);
			{
				let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t31[0], t32[0], res[0])]);
				live = R([vbicq_u32(live[0], t31[0])]);
			}
			let t33: R<1> = R([vandq_u32(t18[0], live[0])]);
			let t34 = x8;
			x8 = x8.wrapping_add(1u32);
			t18 = R([vandq_u32(t18[0], live[0])]);
		}
		let t35: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t36 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t37 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t37[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `delta_key_slot`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e5aa0d5c66006d2(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = x0 * splat64(11400714819323198485u64);
	let t1 = shr64(t0, 32u64 as u32);
	let t2: R<1> = R([t1[0]]);
	res = R([vandq_u32(t2[0], x1[0])]);
	return res;
}

/// `delta_batch_in_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e65605225b88df5(l: &Launch, lid0: u32, bp: &BatchP, meter: *mut u32, batch: *mut u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x4: bool = false;
	let mut x5: u32 = 0;
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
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
			x4 = ((batch as *const u8).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
			if x4 {
				((batch as *const u8).wrapping_add((8u32.wrapping_add(bp.launch) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
			} else {
				((batch as *const u8).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((batch as *const u8).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
			}
			x5 = 0u32;
			loop {
				if !(x5 < bp.w) { break; }
				x6 = (meter as *const u8).wrapping_add((x5.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				if x4 {
					(x6.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
				}
				x7 = 0u32;
				loop {
					if !(x7 < bp.ns) { break; }
					x8 = ((batch as *const u8).wrapping_add((bp.map_at.wrapping_add(x5.wrapping_mul(bp.ns)).wrapping_add(x7) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					if ((x8) != (4294967295u32)) {
						(x6.wrapping_add((60u32.wrapping_add(x7) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((batch as *const u8).wrapping_add((72u32.wrapping_add(x8) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					}
					let t4 = x7;
					x7 = x7.wrapping_add(1u32);
				}
				let t5 = x5;
				x5 = x5.wrapping_add(1u32);
			}
		}
	}
}

/// `sha_rotr`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e781e8730a8d263(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((x1 & 31) as i32)))]);
	let t1: R<1> = R([vshlq_u32(x0[0], vdupq_n_s32((32u32.wrapping_sub(x1) & 31) as i32))]);
	res = R([vorrq_u32(t0[0], t1[0])]);
	return res;
}

/// `wave_retract_scan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ead14e70c742a27(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x42: bool = false;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: u32 = 0;
	let mut x49: u32 = 0;
	let [mut x47, mut x48] = [Z1; 2];
	let mut x43 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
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
		x33 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x36 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		x37 = i95883d5f5c3defea(l, lid0, live, x34);
		if ((x36) == (4u32)) {
			let mut t12: bool = (x34.wrapping_add(352usize) as *const u32).read_unaligned() == 0u32;
			if !t12 {
				t12 = (x34.wrapping_add(356usize) as *const u32).read_unaligned() != 0u32;
			}
			if t12 {
				return;
			}
			x38 = (x34.wrapping_add(364usize) as *const u32).read_unaligned();
			x39 = (x34.wrapping_add(368usize) as *const u32).read_unaligned();
			x40 = 0u32;
			loop {
				if !(x40 < x37) { break; }
				x41 = (x34.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x40).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
				x42 = (x34.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x40).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned() != 0u32;
				let mut t13: bool = x38 == 1u32;
				if t13 {
					t13 = x41 == 1u32;
				}
				let mut t14: bool = t13;
				if t14 {
					t14 = (x34.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x40).wrapping_add(4u32))) as u64) as usize) as *const u32).read_unaligned() == x39;
				}
				if t14 {
					let t15: u32;
					if x42 {
						t15 = 2u32;
					} else {
						t15 = 5u32;
					}
					(x34.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x40).wrapping_add(5u32))) as u64) as usize) as *mut u32).write_unaligned(t15);
				} else {
					let mut t16: bool = x38 == 2u32;
					if t16 {
						t16 = x41 == 3u32;
					}
					let mut t17: bool = t16;
					if t17 {
						t17 = x42;
					}
					if t17 {
						(x34.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x40).wrapping_add(5u32))) as u64) as usize) as *mut u32).write_unaligned(6u32);
					}
				}
				let t18 = x40;
				x40 = x40.wrapping_add(1u32);
			}
		}
		x43 = splat64(0u64);
		x44 = 0u32;
		't19: loop {
			if !(x44 < 8u32) { break; }
			't20: {
				x45 = 0u32;
				x46 = 0u32;
				loop {
					if !(x46 < x37) { break; }
					let t21 = ic9750fd86458a92d(l, lid0, live, x33, x34, x46, x35, x36);
					if ((t21) == (x44)) {
						let t22 = x45;
						x45 = x45.wrapping_add(1u32);
					}
					let t23 = x46;
					x46 = x46.wrapping_add(1u32);
				}
				if ((x45) == (0u32)) {
					break 't20;
				}
				let t24: u32 = (arg1.wrapping_add((2u32.wrapping_add(x44) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t25 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), t24);
				x47 = i04d8b92a4343f2d1(l, lid0, live, t25, x45);
				let t26 = splat(4294967295u32);
				let t27: R<1> = R([vceqq_u32(x47[0], t26[0])]);
				let mut t28 = Z1;
				let t29: R<1> = R([vandq_u32(live[0], t27[0])]);
				let t30: R<1> = R([vbicq_u32(live[0], t27[0])]);
				{
					let t31 = splat(268435455u32);
					t28 = R([vbslq_u32(t29[0], t31[0], t28[0])]);
				}
				{
					t28 = R([vbslq_u32(t30[0], x47[0], t28[0])]);
				}
				x48 = t28;
				x49 = 0u32;
				't32: loop {
					if !(x49 < x37) { break; }
					't33: {
						let t34 = ic9750fd86458a92d(l, lid0, live, x33, x34, x49, x35, x36);
						if ((t34) != (x44)) {
							break 't33;
						}
						let t35 = bits(&live);
						if t35 != 0 {
						    let j = 31 - t35.leading_zeros() as usize;
						    (x34.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x49).wrapping_add(3u32))) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x48)[j]);
						}
						let t36 = splat(268435455u32);
						let t37: R<1> = R([vcneq_u32(x48[0], t36[0])]);
						let t38: R<1> = R([vandq_u32(live[0], t37[0])]);
						{
							let t39 = x48;
							x48 = R([vsubq_u32(x48[0], t38[0])]);
							let t40 = x43 + splat64(1u64);
							let t41 = x43;
							x43 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t40[r], x43[r])));
						}
					}
					let t42 = x49;
					x49 = x49.wrapping_add(1u32);
				}
			}
			let t43 = x44;
			x44 = x44.wrapping_add(1u32);
		}
		let t44 = splat64((x34.wrapping_add(344usize) as *const u64).read_unaligned()) + x43;
		let t45 = core::mem::transmute::<R<2>, [u32; 16]>(t44);
		let t46 = bits(&live);
		if t46 != 0 { let j = 31 - t46.leading_zeros() as usize; (x34.wrapping_add(344usize) as *mut u64).write_unaligned((t45[8 + j] as u64) << 32 | t45[j] as u64); }
	}
}

