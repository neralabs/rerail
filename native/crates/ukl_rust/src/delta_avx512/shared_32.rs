//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_lower`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93167a52041a6c58(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<1>, x5: *const u8, x6: R<1>, x7: bool) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x19: bool = false;
	let mut x30: u32 = 0;
	let mut x37: u32 = 0;
	let mut x40: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x45: u32 = 0;
	let mut x63: u32 = 0;
	let mut x72: u32 = 0;
	let mut x83: u32 = 0;
	let mut x91: u32 = 0;
	let [mut x11, mut x15, mut x16, mut x17, mut x18, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x29, mut x31, mut x33, mut x34, mut x35, mut x36, mut x38, mut x39, mut x41, mut x46, mut x48, mut x53, mut x54, mut x55, mut x56, mut x57, mut x58, mut x59, mut x60, mut x61, mut x62, mut x64, mut x66, mut x67, mut x68, mut x69, mut x70, mut x71, mut x73, mut x74, mut x75, mut x76, mut x77, mut x78, mut x80, mut x81, mut x82, mut x84, mut x86, mut x87, mut x88, mut x89, mut x90, mut x92, mut x94, mut x95, mut x96, mut x97] = [Z1; 59];
	let [mut x8, mut x9, mut x10, mut x12, mut x13, mut x14, mut x20, mut x21, mut x28, mut x32, mut x44, mut x47, mut x49, mut x50, mut x51, mut x52, mut x65, mut x79, mut x85, mut x93] = [Z2; 20];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i74dbe2d717d9feac(l, lid0, live, x0, x2);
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
		let t7 = Z1;
		x8 = ida951a5a039503cf(l, lid0, live, t5, t6, x2, t7);
		let t8 = splat(1u32);
		x9 = ida951a5a039503cf(l, lid0, live, t5, t6, x2, t8);
		let t9 = splat(2u32);
		x10 = ida951a5a039503cf(l, lid0, live, t5, t6, x2, t9);
		x11 = i49f4e0b3d7c64e58(l, lid0, live, x0, x1, x8, x9);
		let t10: R<2>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 32];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 29u32);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[16 + j] = (t15 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t12);
		} else {
			let t16 = i33c18fc931fb820f(l, lid0, live, x1, 29u32);
			t10 = splat64(t16 as u64);
		}
		x12 = t10;
		let t17: R<2>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let mut t19 = [0u32; 32];
			let mut t20 = t18;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 28u32);
				let t22: u64 = t21 as u64;
				t19[j] = t22 as u32;
				t19[16 + j] = (t22 >> 32) as u32;
			}
			t17 = core::mem::transmute::<[u32; 32], R<2>>(t19);
		} else {
			let t23 = i33c18fc931fb820f(l, lid0, live, x1, 28u32);
			t17 = splat64(t23 as u64);
		}
		x13 = t17;
		let t24: R<2>;
		let t25 = bits(&live);
		if t25.count_ones() <= 2 {
			let mut t26 = [0u32; 32];
			let mut t27 = t25;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 30u32);
				let t29: u64 = t28 as u64;
				t26[j] = t29 as u32;
				t26[16 + j] = (t29 >> 32) as u32;
			}
			t24 = core::mem::transmute::<[u32; 32], R<2>>(t26);
		} else {
			let t30 = i33c18fc931fb820f(l, lid0, live, x1, 30u32);
			t24 = splat64(t30 as u64);
		}
		x14 = t24;
		x15 = t1;
		x16 = t1;
		x17 = t7;
		x18 = t7;
		x19 = 1i32 != 0;
		let t31 = splat64(0i64 as u64);
		x20 = t31;
		x21 = t31;
		x22 = i4db09abb3756e5a3(l, lid0, live, x0, x8, x9, 1i32 != 0, t31, t31);
		let mut t32 = live;
		loop {
			let t33: R<1> = R([vcneq_u32(x22[0], t1[0])]);
			t32 = R([vandq_u32(t32[0], t33[0])]);
			if !any(&t32) { break; }
			x20 = ic7a29c5649eb8755(l, lid0, t32, x0, x22);
			x21 = i23e7bf80acfcc569(l, lid0, t32, x0, x22);
			x19 = 0i32 != 0;
			let t34 = splat(a2);
			let t35 = splat(4u32);
			let t36 = ida951a5a039503cf(l, lid0, t32, t5, t34, x22, t35);
			let t37 = splat(5u32);
			let t38 = ida951a5a039503cf(l, lid0, t32, t5, t34, x22, t37);
			let t39: R<1>;
			let t40 = bits(&t32);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<2>, [u32; 32]>(t36);
				let t42 = core::mem::transmute::<R<2>, [u32; 32]>(t38);
				let mut t43 = [0u32; 16];
				let mut t44 = t40;
				while t44 != 0 {
					let j = t44.trailing_zeros() as usize;
					t44 &= t44 - 1;
					let t45 = if1d43c2cef214975(l, lid0, splat(u32::MAX), x1, ((t41[16 + j] as u64) << 32 | t41[j] as u64) as i64, ((t42[16 + j] as u64) << 32 | t42[j] as u64) as i64);
					t43[j] = if t45 { u32::MAX } else { 0 };
				}
				t39 = core::mem::transmute::<[u32; 16], R<1>>(t43);
			} else {
				let t46 = splat64(x1 as usize as u64);
				t39 = i65ce425c84c5c49a(l, lid0, t32, t46, t36, t38);
			}
			let t47: R<1> = R([vmvnq_u32(t39[0])]);
			let t48: R<1> = R([vandq_u32(t32[0], t47[0])]);
			{
				let t49 = x18;
				x18 = R([vsubq_u32(x18[0], t48[0])]);
				let t50: R<1> = R([vcgtq_u32(x3[0], t7[0])]);
				let t51: R<1> = R([vceqq_u32(x18[0], x3[0])]);
				let t52: R<1> = R([vandq_u32(t50[0], t51[0])]);
				let t53: R<1> = R([vandq_u32(t48[0], t52[0])]);
				{
					x15 = R([vbslq_u32(t53[0], x22[0], x15[0])]);
					x16 = R([vbslq_u32(t53[0], x17[0], x16[0])]);
				}
			}
			let t54 = x17;
			x17 = R([vsubq_u32(x17[0], t32[0])]);
			let t55: R<1> = R([vandq_u32(t32[0], live[0])]);
			x22 = i4db09abb3756e5a3(l, lid0, t55, x0, x8, x9, x19, x20, x21);
		}
		let t56: R<1> = R([vmvnq_u32(x11[0])]);
		let t57: R<1> = R([vaddq_u32(x18[0], t8[0])]);
		let t58: R<1> = R([vceqq_u32(x3[0], t57[0])]);
		x23 = R([vandq_u32(t56[0], t58[0])]);
		let t59 = splat64(((-1i32) as i64) as u64);
		let t60 = splat64(((-1i32) as i64) as u64);
		x24 = i2435627b751929a8(l, lid0, live, x0, x8, x9, t59, t60);
		let t61: R<1> = R([x8[0]]);
		let t62: R<1> = R([vaddq_u32(x4[0], t7[0])]);
		let t63 = words1(t62);
		stj_u32(live, t61, |j| (x1 as *mut u8).add(t63[j] as usize * 1));
		let t64: R<1> = R([x9[0]]);
		let t65 = splat(4u32);
		let t66: R<1> = R([vaddq_u32(x4[0], t65[0])]);
		let t67 = words1(t66);
		stj_u32(live, t64, |j| (x1 as *mut u8).add(t67[j] as usize * 1));
		let t68: R<1> = R([x10[0]]);
		let t69 = splat(8u32);
		let t70: R<1> = R([vaddq_u32(x4[0], t69[0])]);
		let t71 = words1(t70);
		stj_u32(live, t68, |j| (x1 as *mut u8).add(t71[j] as usize * 1));
		let t72 = i9234923c5dd56789(l, lid0, live, x0, x8);
		let t73 = splat(12u32);
		let t74: R<1> = R([vaddq_u32(x4[0], t73[0])]);
		let t75 = words1(t74);
		stj_u32(live, t72, |j| (x1 as *mut u8).add(t75[j] as usize * 1));
		let t76 = splat(16u32);
		let t77: R<1> = R([vaddq_u32(x4[0], t76[0])]);
		let t78 = words1(t77);
		stj_u32(live, x16, |j| (x1 as *mut u8).add(t78[j] as usize * 1));
		let mut t79 = Z1;
		let t80: R<1> = R([vandq_u32(live[0], x11[0])]);
		let t81: R<1> = R([vbicq_u32(live[0], x11[0])]);
		{
			t79 = R([vbslq_u32(t80[0], t7[0], t79[0])]);
		}
		{
			let mut t82 = Z1;
			let t83: R<1> = R([vandq_u32(t81[0], x23[0])]);
			let t84: R<1> = R([vbicq_u32(t81[0], x23[0])]);
			{
				t82 = R([vbslq_u32(t83[0], t9[0], t82[0])]);
			}
			{
				t82 = R([vbslq_u32(t84[0], t8[0], t82[0])]);
			}
			t79 = R([vbslq_u32(t81[0], t82[0], t79[0])]);
		}
		let t85 = splat(20u32);
		let t86: R<1> = R([vaddq_u32(x4[0], t85[0])]);
		let t87 = words1(t86);
		stj_u32(live, t79, |j| (x1 as *mut u8).add(t87[j] as usize * 1));
		let mut t88 = Z1;
		let t89: R<1> = R([vandq_u32(live[0], x23[0])]);
		let t90: R<1> = R([vbicq_u32(live[0], x23[0])]);
		{
			t88 = R([vbslq_u32(t89[0], t8[0], t88[0])]);
		}
		{
			t88 = R([vbslq_u32(t90[0], t7[0], t88[0])]);
		}
		let t91: R<1> = R([vaddq_u32(x17[0], t88[0])]);
		let t92 = splat(24u32);
		let t93: R<1> = R([vaddq_u32(x4[0], t92[0])]);
		let t94 = words1(t93);
		stj_u32(live, t91, |j| (x1 as *mut u8).add(t94[j] as usize * 1));
		let t95 = splat(28u32);
		let t96: R<1> = R([vaddq_u32(x4[0], t95[0])]);
		let t97 = words1(t96);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t97[j] as usize * 1));
		let t98 = splat(32u32);
		let t99: R<1> = R([vaddq_u32(x4[0], t98[0])]);
		let t100 = words1(t99);
		stj_u32(live, x24, |j| (x1 as *mut u8).add(t100[j] as usize * 1));
		let t101 = splat(36u32);
		let t102: R<1> = R([vaddq_u32(x4[0], t101[0])]);
		let t103 = words1(t102);
		stj_u32(live, x2, |j| (x1 as *mut u8).add(t103[j] as usize * 1));
		let t104 = splat(40u32);
		let t105: R<1> = R([vaddq_u32(x4[0], t104[0])]);
		let t106 = words1(t105);
		stj_u32(live, x3, |j| (x1 as *mut u8).add(t106[j] as usize * 1));
		let t107 = splat(44u32);
		let t108: R<1> = R([vaddq_u32(x4[0], t107[0])]);
		let t109 = words1(t108);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t109[j] as usize * 1));
		x25 = t73;
		x26 = t7;
		x27 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x28 = splat64(0u64);
		let t110: R<1> = R([vandq_u32(live[0], x23[0])]);
		if any(&t110) {
			let t111: R<1> = R([vmulq_u32(t65[0], x25[0])]);
			let t112: R<1> = R([vaddq_u32(x4[0], t111[0])]);
			let t113 = splat(7u32);
			let t114 = words1(t112);
			stj_u32(t110, t113, |j| (x1 as *mut u8).add(t114[j] as usize * 1));
			let t115: R<1> = R([x10[0]]);
			let t116: R<1> = R([vaddq_u32(x25[0], t8[0])]);
			let t117: R<1> = R([vmulq_u32(t65[0], t116[0])]);
			let t118: R<1> = R([vaddq_u32(x4[0], t117[0])]);
			let t119 = words1(t118);
			stj_u32(t110, t115, |j| (x1 as *mut u8).add(t119[j] as usize * 1));
			let t120: R<1> = R([vaddq_u32(x25[0], t9[0])]);
			let t121: R<1> = R([vmulq_u32(t65[0], t120[0])]);
			let t122: R<1> = R([vaddq_u32(x4[0], t121[0])]);
			let t123 = words1(t122);
			stj_u32(t110, x24, |j| (x1 as *mut u8).add(t123[j] as usize * 1));
			let t124 = splat(3u32);
			let t125: R<1> = R([vaddq_u32(x25[0], t124[0])]);
			let t126: R<1> = R([vmulq_u32(t65[0], t125[0])]);
			let t127: R<1> = R([vaddq_u32(x4[0], t126[0])]);
			let t128 = splat(511u32);
			let t129 = words1(t127);
			stj_u32(t110, t128, |j| (x1 as *mut u8).add(t129[j] as usize * 1));
			let t130: R<1> = R([vaddq_u32(x25[0], t65[0])]);
			let t131: R<1> = R([vmulq_u32(t65[0], t130[0])]);
			let t132: R<1> = R([vaddq_u32(x4[0], t131[0])]);
			let t133 = words1(t132);
			stj_u32(t110, t1, |j| (x1 as *mut u8).add(t133[j] as usize * 1));
			let t134 = splat(5u32);
			let t135: R<1> = R([vaddq_u32(x25[0], t134[0])]);
			let t136: R<1> = R([vmulq_u32(t65[0], t135[0])]);
			let t137: R<1> = R([vaddq_u32(x4[0], t136[0])]);
			let t138 = words1(t137);
			stj_u32(t110, t1, |j| (x1 as *mut u8).add(t138[j] as usize * 1));
			let t139 = splat(6u32);
			let t140: R<1> = R([vaddq_u32(x25[0], t139[0])]);
			let t141: R<1> = R([vmulq_u32(t65[0], t140[0])]);
			let t142: R<1> = R([vaddq_u32(x4[0], t141[0])]);
			let t143 = words1(t142);
			stj_u32(t110, t7, |j| (x1 as *mut u8).add(t143[j] as usize * 1));
			x29 = t7;
			x30 = 0u32;
			let mut t144 = t110;
			loop {
				let t145 = splat(x30);
				let t146: R<1> = R([vcltq_u32(t145[0], x24[0])]);
				t144 = R([vandq_u32(t144[0], t146[0])]);
				if !any(&t144) { break; }
				let t147 = splat64(((-1i32) as i64) as u64);
				let t148 = splat64(((-1i32) as i64) as u64);
				let t149 = splat64((x30 as i64) as u64);
				x31 = i3c1f4fb54e7ed30e(l, lid0, t144, x0, x8, x9, t147, t148, t149);
				let t150: R<1> = R([vceqq_u32(x31[0], t1[0])]);
				let t151: R<1> = R([vandq_u32(t144[0], t150[0])]);
				{
					res = R([vbslq_u32(t151[0], t69[0], res[0])]);
					live = R([vbicq_u32(live[0], t151[0])]);
				}
				let t152: R<1> = R([vandq_u32(t144[0], live[0])]);
				if any(&t152) {
					let t153 = cat_w(lo(x31), Z1);
					x33 = i88963862ee3f2f85(l, lid0, t152, x0, x8, t153, &mut x32);
					x34 = t7;
					let t154: R<1> = R([vaddq_u32(x25[0], t69[0])]);
					let t155 = splat(4u32.wrapping_mul(x30));
					x35 = R([vaddq_u32(t154[0], t155[0])]);
					let t156: R<1> = R([vmulq_u32(t65[0], x35[0])]);
					let t157: R<1> = R([vaddq_u32(x4[0], t156[0])]);
					let t158 = words1(t157);
					stj_u32(t152, t7, |j| (x1 as *mut u8).add(t158[j] as usize * 1));
					let t159: R<1> = R([vceqq_u32(x33[0], t8[0])]);
					let t160: R<1> = R([vandq_u32(t152[0], t159[0])]);
					if any(&t160) {
						let t161: R<1>;
						let t162 = bits(&t160);
						if t162.count_ones() <= 2 {
							let t163 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
							let t164 = core::mem::transmute::<R<1>, [u32; 16]>(x35);
							let t165 = core::mem::transmute::<R<2>, [u32; 32]>(x32);
							let mut t166 = [0u32; 16];
							let mut t167 = t162;
							while t167 != 0 {
								let j = t167.trailing_zeros() as usize;
								t167 &= t167 - 1;
								let t168 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t163[j], t164[j], ((t165[16 + j] as u64) << 32 | t165[j] as u64) as i64);
								t166[j] = t168;
							}
							t161 = core::mem::transmute::<[u32; 16], R<1>>(t166);
						} else {
							t161 = ib4ba6d4e10d9f135(l, lid0, t160, x1, x4, x35, x32);
						}
						x36 = t161;
						let t169: R<1> = R([vcneq_u32(x36[0], t1[0])]);
						let t170: R<1> = R([vandq_u32(t160[0], t169[0])]);
						if any(&t170) {
							x33 = R([vbslq_u32(t170[0], t124[0], x33[0])]);
							let t171: R<1> = R([vaddq_u32(x36[0], t8[0])]);
							let t172: R<1> = R([vmulq_u32(t65[0], t171[0])]);
							let t173: R<1> = R([vaddq_u32(x4[0], t172[0])]);
							let t174 = ix_on(t170, t173);
							let t175 = ld_u32(x1 as *const u8, t174, 1);
							x34 = R([vbslq_u32(t170[0], t175[0], x34[0])]);
						}
						let t176: R<1> = R([vbicq_u32(t160[0], t169[0])]);
						{
							let t177: R<1>;
							let t178 = bits(&t176);
							if t178.count_ones() <= 2 {
								let mut t179 = [0u32; 16];
								let mut t180 = t178;
								while t180 != 0 {
									let j = t180.trailing_zeros() as usize;
									t180 &= t180 - 1;
									let t181 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 0u32, 254u32, x30);
									t179[j] = t181;
								}
								t177 = core::mem::transmute::<[u32; 16], R<1>>(t179);
							} else {
								let t182 = ia74b283322bfa4b0(l, lid0, t176, 0u32, 254u32, x30);
								t177 = splat(t182);
							}
							x34 = R([vbslq_u32(t176[0], t177[0], x34[0])]);
						}
					}
					let t183: R<1> = R([vbicq_u32(t152[0], t159[0])]);
					if any(&t183) {
						let t184: R<1> = R([vceqq_u32(x33[0], t139[0])]);
						let t185: R<1> = R([vandq_u32(t183[0], t184[0])]);
						{
							res = R([vbslq_u32(t185[0], t139[0], res[0])]);
							live = R([vbicq_u32(live[0], t185[0])]);
						}
						let t186: R<1> = R([vbicq_u32(t183[0], t184[0])]);
						if any(&t186) {
							let t187: R<1> = R([vceqq_u32(x33[0], t7[0])]);
							let t188: R<1> = R([vandq_u32(t186[0], t187[0])]);
							{
								res = R([vbslq_u32(t188[0], t69[0], res[0])]);
								live = R([vbicq_u32(live[0], t188[0])]);
							}
						}
					}
					let t189: R<1> = R([vandq_u32(t152[0], live[0])]);
					if any(&t189) {
						let t190: R<1> = R([vceqq_u32(x33[0], t65[0])]);
						let t191: R<1> = R([vceqq_u32(x33[0], t134[0])]);
						let t192: R<1> = R([vorrq_u32(t190[0], t191[0])]);
						let t193: R<1> = R([vandq_u32(t189[0], t192[0])]);
						{
							let t194 = splat(1u32.wrapping_shl(x30 as u32));
							let t195: R<1> = R([vorrq_u32(x29[0], t194[0])]);
							x29 = R([vbslq_u32(t193[0], t195[0], x29[0])]);
						}
						let t196: R<1> = R([vmulq_u32(t65[0], x35[0])]);
						let t197: R<1> = R([vaddq_u32(x4[0], t196[0])]);
						let t198 = words1(t197);
						stj_u32(t189, x33, |j| (x1 as *mut u8).add(t198[j] as usize * 1));
						let t199: R<1> = R([vaddq_u32(x35[0], t8[0])]);
						let t200: R<1> = R([vmulq_u32(t65[0], t199[0])]);
						let t201: R<1> = R([vaddq_u32(x4[0], t200[0])]);
						let t202 = words1(t201);
						stj_u32(t189, x34, |j| (x1 as *mut u8).add(t202[j] as usize * 1));
						let t203: R<1> = R([x32[0]]);
						let t204: R<1> = R([vaddq_u32(x35[0], t9[0])]);
						let t205: R<1> = R([vmulq_u32(t65[0], t204[0])]);
						let t206: R<1> = R([vaddq_u32(x4[0], t205[0])]);
						let t207 = words1(t206);
						stj_u32(t189, t203, |j| (x1 as *mut u8).add(t207[j] as usize * 1));
						let t208 = shr64(x32, 32u64 as u32);
						let t209: R<1> = R([t208[0]]);
						let t210: R<1> = R([vaddq_u32(x35[0], t124[0])]);
						let t211: R<1> = R([vmulq_u32(t65[0], t210[0])]);
						let t212: R<1> = R([vaddq_u32(x4[0], t211[0])]);
						let t213 = words1(t212);
						stj_u32(t189, t209, |j| (x1 as *mut u8).add(t213[j] as usize * 1));
					}
				}
				let t214: R<1> = R([vandq_u32(t144[0], live[0])]);
				let t215 = x30;
				x30 = x30.wrapping_add(1u32);
				t144 = R([vandq_u32(t144[0], live[0])]);
			}
			let t216: R<1> = R([vandq_u32(t110[0], live[0])]);
			if any(&t216) {
				let t217: R<1> = R([vaddq_u32(x25[0], t113[0])]);
				let t218: R<1> = R([vmulq_u32(t65[0], t217[0])]);
				let t219: R<1> = R([vaddq_u32(x4[0], t218[0])]);
				let t220 = words1(t219);
				stj_u32(t216, x29, |j| (x1 as *mut u8).add(t220[j] as usize * 1));
				let t221: R<1> = R([vmulq_u32(t65[0], x24[0])]);
				let t222: R<1> = R([vaddq_u32(t69[0], t221[0])]);
				let t223: R<1> = R([vaddq_u32(x25[0], t222[0])]);
				x25 = R([vbslq_u32(t216[0], t223[0], x25[0])]);
				x26 = R([vbslq_u32(t216[0], t8[0], x26[0])]);
				let t224 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x27 = R([vbslq_u32(t216[0], t224[0], x27[0])]);
			}
		}
		if any(&live) {
			x37 = 0u32;
			let mut t225 = live;
			loop {
				let t226 = splat(x37);
				let t227: R<1> = R([vcltq_u32(t226[0], x17[0])]);
				t225 = R([vandq_u32(t225[0], t227[0])]);
				if !any(&t225) { break; }
				let mut t228 = Z1;
				x38 = t1;
				let t229: R<1> = R([vcneq_u32(x15[0], t1[0])]);
				let t230: R<1> = R([vandq_u32(vdupq_n_u32(if x37 == 0u32 { u32::MAX } else { 0 }), t229[0])]);
				let t231: R<1> = R([vandq_u32(t225[0], t230[0])]);
				{
					x38 = R([vbslq_u32(t231[0], x16[0], x38[0])]);
				}
				let t232: R<1> = R([vbicq_u32(t225[0], t230[0])]);
				if any(&t232) {
					let t233: R<1> = R([vcneq_u32(x15[0], t1[0])]);
					let t234: R<1> = R([vorrq_u32(vdupq_n_u32(if x37 > 0u32 { u32::MAX } else { 0 }), t233[0])]);
					x39 = R([vorrq_u32(t234[0], x23[0])]);
					x40 = 0u32;
					let mut t235 = t232;
					loop {
						let t236 = splat(x40);
						let t237: R<1> = R([vcltq_u32(t236[0], x17[0])]);
						let t238: R<1> = R([vceqq_u32(x38[0], t1[0])]);
						let t239: R<1> = R([vandq_u32(t237[0], t238[0])]);
						let t240: R<1> = R([vandq_u32(t239[0], x39[0])]);
						t235 = R([vandq_u32(t235[0], t240[0])]);
						if !any(&t235) { break; }
						let t241 = shr64(x28, (x40 as u64) as u32);
						let t242: R<1> = R([vandq_u32(t241[0], t8[0])]);
						let t243 = eq64(cat_w(t242, Z1), splat64(0u64));
						let t244: R<1> = R([vandq_u32(t235[0], t243[0])]);
						let mut t245: R<1> = t243;
						if any(&t244) {
							let t246 = splat(x40);
							let t247 = iad54ee88b72cd3bc(l, lid0, t244, x0, x8, x9, t246);
							let t248 = ic31ea969dc82444c(l, lid0, t244, x0, x1, x4, x25, x8, x9, t247, x11, x23, x10);
							t245 = R([vbslq_u32(t244[0], t248[0], t245[0])]);
						}
						let t249: R<1> = R([vandq_u32(t235[0], t245[0])]);
						{
							let t250 = splat(x40);
							x38 = R([vbslq_u32(t249[0], t250[0], x38[0])]);
						}
						let t251: R<1> = R([vandq_u32(t235[0], live[0])]);
						let t252 = x40;
						x40 = x40.wrapping_add(1u32);
					}
					x41 = R([vcneq_u32(x38[0], t1[0])]);
					x42 = 0u32;
					let mut t253 = t232;
					loop {
						let t254 = splat(x42);
						let t255: R<1> = R([vcltq_u32(t254[0], x17[0])]);
						let t256: R<1> = R([vceqq_u32(x38[0], t1[0])]);
						let t257: R<1> = R([vandq_u32(t255[0], t256[0])]);
						t253 = R([vandq_u32(t253[0], t257[0])]);
						if !any(&t253) { break; }
						let t258 = shr64(x28, (x42 as u64) as u32);
						let t259: R<1> = R([vandq_u32(t258[0], t8[0])]);
						let t260 = eq64(cat_w(t259, Z1), splat64(0u64));
						let t261: R<1> = R([vandq_u32(t253[0], t260[0])]);
						let mut t262: R<1> = t260;
						if any(&t261) {
							let t263 = splat(x42);
							let t264 = iad54ee88b72cd3bc(l, lid0, t261, x0, x8, x9, t263);
							let t265 = ie0d2efcda7d69202(l, lid0, t261, x0, x1, x4, x25, x8, x9, t264);
							t262 = R([vbslq_u32(t261[0], t265[0], t262[0])]);
						}
						let t266: R<1> = R([vandq_u32(t253[0], t262[0])]);
						{
							let t267 = splat(x42);
							x38 = R([vbslq_u32(t266[0], t267[0], x38[0])]);
						}
						let t268: R<1> = R([vandq_u32(t253[0], live[0])]);
						let t269 = x42;
						x42 = x42.wrapping_add(1u32);
					}
					x43 = 0u32;
					let mut t270 = t232;
					loop {
						let t271 = bits(&t270);
						if t271.count_ones() <= 2 {
							let mut t272 = t271;
							while t272 != 0 {
								let j = t272.trailing_zeros() as usize;
								t272 &= t272 - 1;
								let t273 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
								let mut x17_j: u32 = t273[j];
								let t274 = core::mem::transmute::<R<2>, [u32; 32]>(x28);
								let mut x28_j: u64 = (t274[16 + j] as u64) << 32 | t274[j] as u64;
								let t275 = core::mem::transmute::<R<1>, [u32; 16]>(x38);
								let mut x38_j: u32 = t275[j];
								let mut x43_j: u32 = x43;
								loop {
									let mut t276: bool = x43_j < x17_j;
									if t276 {
										t276 = x38_j == 4294967295u32;
									}
									if !t276 { break; }
									if (((((x28_j).wrapping_shr((((x43_j) as u64)) as u32)) & (1u64))) == (0u64)) {
										x38_j = x43_j;
									}
									let t277 = x43_j;
									x43_j = x43_j.wrapping_add(1u32);
								}
								let mut t278 = words1(x38);
								t278[j] = x38_j as u32;
								x38 = regs1(t278);
							}
							break;
						}
						let t279 = splat(x43);
						let t280: R<1> = R([vcltq_u32(t279[0], x17[0])]);
						let t281: R<1> = R([vceqq_u32(x38[0], t1[0])]);
						let t282: R<1> = R([vandq_u32(t280[0], t281[0])]);
						t270 = R([vandq_u32(t270[0], t282[0])]);
						if !any(&t270) { break; }
						let t283 = shr64(x28, (x43 as u64) as u32);
						let t284: R<1> = R([vandq_u32(t283[0], t8[0])]);
						let t285 = eq64(cat_w(t284, Z1), splat64(0u64));
						let t286: R<1> = R([vandq_u32(t270[0], t285[0])]);
						{
							let t287 = splat(x43);
							x38 = R([vbslq_u32(t286[0], t287[0], x38[0])]);
						}
						let t288: R<1> = R([vandq_u32(t270[0], live[0])]);
						let t289 = x43;
						x43 = x43.wrapping_add(1u32);
					}
					let t290: R<1> = R([vcneq_u32(x38[0], t1[0])]);
					let t291 = splat(if x7 { u32::MAX } else { 0 });
					let t292: R<1> = R([vandq_u32(t290[0], t291[0])]);
					let t293: R<1> = R([vmvnq_u32(x41[0])]);
					let t294: R<1> = R([vandq_u32(t292[0], t293[0])]);
					let t295: R<1> = R([vandq_u32(t232[0], t294[0])]);
					if any(&t295) {
						let t296 = iad54ee88b72cd3bc(l, lid0, t295, x0, x8, x9, x38);
						let t297 = splat(a2);
						x44 = ida951a5a039503cf(l, lid0, t295, t5, t297, t296, t65);
						let t298 = ne64(x44, x12);
						let t299 = ne64(x44, x13);
						let t300: R<1> = R([vandq_u32(t298[0], t299[0])]);
						let t301 = ne64(x44, x14);
						let t302: R<1> = R([vandq_u32(t300[0], t301[0])]);
						let t303: R<1> = R([vandq_u32(t295[0], t302[0])]);
						let mut t304: R<1> = t302;
						if any(&t303) {
							let t305 = iad54ee88b72cd3bc(l, lid0, t303, x0, x8, x9, x38);
							let t306 = ie0d2efcda7d69202(l, lid0, t303, x0, x1, x4, x25, x8, x9, t305);
							t304 = R([vbslq_u32(t303[0], t306[0], t304[0])]);
						}
						let t307: R<1> = R([vandq_u32(t295[0], t304[0])]);
						if any(&t307) {
							x38 = R([vbslq_u32(t307[0], t1[0], x38[0])]);
							x45 = 0u32;
							let mut t308 = t307;
							loop {
								let t309: R<1> = R([vceqq_u32(x38[0], t1[0])]);
								let t310: R<1> = R([vandq_u32(vdupq_n_u32(if x45 < 64u32 { u32::MAX } else { 0 }), t309[0])]);
								t308 = R([vandq_u32(t308[0], t310[0])]);
								if !any(&t308) { break; }
								let t311 = splat(x45);
								let t312: R<1> = R([vaddq_u32(x6[0], t311[0])]);
								let t313 = ix_on(t308, t312);
								x46 = ld_u8(x5 as *const u8, t313, 1);
								let t314: R<1> = R([vcltq_u32(x46[0], x17[0])]);
								let mut t315 = Z2;
								let t316: R<1> = R([vandq_u32(t308[0], t314[0])]);
								let t317: R<1> = R([vbicq_u32(t308[0], t314[0])]);
								if any(&t316) {
									let t318 = iad54ee88b72cd3bc(l, lid0, t316, x0, x8, x9, x46);
									let t319 = ida951a5a039503cf(l, lid0, t316, t5, t297, t318, t65);
									t315 = R(core::array::from_fn(|r| vbslq_u32(t316[0], t319[r], t315[r])));
								}
								{
									t315 = R(core::array::from_fn(|r| vbslq_u32(t317[0], x12[r], t315[r])));
								}
								x47 = t315;
								let t320: R<1> = R([vcltq_u32(x46[0], x17[0])]);
								let t321: R<1> = R([x46[0]]);
								let t322 = shrv64(x28, t321);
								let t323: R<1> = R([vandq_u32(t322[0], t8[0])]);
								let t324 = eq64(cat_w(t323, Z1), splat64(0u64));
								let t325: R<1> = R([vandq_u32(t320[0], t324[0])]);
								let t326 = ne64(x47, x12);
								let t327: R<1> = R([vandq_u32(t325[0], t326[0])]);
								let t328 = ne64(x47, x13);
								let t329: R<1> = R([vandq_u32(t327[0], t328[0])]);
								let t330 = ne64(x47, x14);
								let t331: R<1> = R([vandq_u32(t329[0], t330[0])]);
								let t332: R<1> = R([vandq_u32(t308[0], t331[0])]);
								let mut t333: R<1> = t331;
								if any(&t332) {
									let t334 = iad54ee88b72cd3bc(l, lid0, t332, x0, x8, x9, x46);
									let t335 = ie0d2efcda7d69202(l, lid0, t332, x0, x1, x4, x25, x8, x9, t334);
									t333 = R([vbslq_u32(t332[0], t335[0], t333[0])]);
								}
								let t336: R<1> = R([vandq_u32(t308[0], t333[0])]);
								{
									x38 = R([vbslq_u32(t336[0], x46[0], x38[0])]);
								}
								let t337: R<1> = R([vandq_u32(t308[0], live[0])]);
								let t338 = x45;
								x45 = x45.wrapping_add(1u32);
							}
						}
					}
				}
				let t339: R<1> = R([x38[0]]);
				let t340 = shlv64(splat64(1u64), t339);
				let t341 = x28 | t340;
				x28 = R(core::array::from_fn(|r| vbslq_u32(t225[0], t341[r], x28[r])));
				x48 = iad54ee88b72cd3bc(l, lid0, t225, x0, x8, x9, x38);
				x49 = ic7a29c5649eb8755(l, lid0, t225, x0, x48);
				x50 = i23e7bf80acfcc569(l, lid0, t225, x0, x48);
				let t342 = splat(a2);
				x51 = ida951a5a039503cf(l, lid0, t225, t5, t342, x48, t65);
				let t343 = splat(5u32);
				x52 = ida951a5a039503cf(l, lid0, t225, t5, t342, x48, t343);
				x53 = i2435627b751929a8(l, lid0, t225, x0, x8, x9, x49, x50);
				let t344 = eq64(x51, x14);
				let t345: R<1> = R([vandq_u32(t225[0], t344[0])]);
				if any(&t345) {
					x54 = x25;
					x55 = i34adc9a6ca70609b(l, lid0, t345, x0, x1, x4, x25, x8, x9, x48, &mut x26, &mut x54);
					let t346: R<1> = R([vcneq_u32(x55[0], t7[0])]);
					let t347: R<1> = R([vandq_u32(t345[0], t346[0])]);
					{
						res = R([vbslq_u32(t347[0], x55[0], res[0])]);
						live = R([vbicq_u32(live[0], t347[0])]);
					}
					let t348: R<1> = R([vbicq_u32(vandq_u32(t345[0], live[0]), t228[0])]);
					if any(&t348) {
						x25 = R([vbslq_u32(t348[0], x54[0], x25[0])]);
						t228 = R([vorrq_u32(t228[0], t348[0])]);
					}
				}
				let t349: R<1> = R([vbicq_u32(vandq_u32(t225[0], live[0]), t228[0])]);
				if any(&t349) {
					let t350: R<1>;
					let t351 = bits(&t349);
					if t351.count_ones() <= 2 {
						let t352 = core::mem::transmute::<R<2>, [u32; 32]>(x51);
						let t353 = core::mem::transmute::<R<2>, [u32; 32]>(x52);
						let mut t354 = [0u32; 16];
						let mut t355 = t351;
						while t355 != 0 {
							let j = t355.trailing_zeros() as usize;
							t355 &= t355 - 1;
							let t356 = i73fa946f29de2e4b(l, lid0, splat(u32::MAX), x1, ((t352[16 + j] as u64) << 32 | t352[j] as u64) as i64, ((t353[16 + j] as u64) << 32 | t353[j] as u64) as i64);
							t354[j] = t356;
						}
						t350 = core::mem::transmute::<[u32; 16], R<1>>(t354);
					} else {
						let t357 = splat64(x1 as usize as u64);
						t350 = i1aafb734e9177b4a(l, lid0, t349, t357, x51, x52);
					}
					x56 = t350;
					let t358: R<1> = R([vcneq_u32(x56[0], t7[0])]);
					let t359: R<1> = R([vandq_u32(t349[0], t358[0])]);
					if any(&t359) {
						x57 = x25;
						let t360: R<1> = R([vceqq_u32(x56[0], t9[0])]);
						let t361 = eq64(x51, x13);
						x58 = i10b2c95678264c13(l, lid0, t359, x0, x1, x4, x25, x8, x9, x48, t360, t361, &mut x26, &mut x57);
						let t362: R<1> = R([vcneq_u32(x58[0], t7[0])]);
						let t363: R<1> = R([vandq_u32(t359[0], t362[0])]);
						{
							res = R([vbslq_u32(t363[0], x58[0], res[0])]);
							live = R([vbicq_u32(live[0], t363[0])]);
						}
						let t364: R<1> = R([vbicq_u32(vandq_u32(t359[0], live[0]), t228[0])]);
						if any(&t364) {
							x25 = R([vbslq_u32(t364[0], x57[0], x25[0])]);
							t228 = R([vorrq_u32(t228[0], t364[0])]);
						}
					}
					let t365: R<1> = R([vbicq_u32(vandq_u32(t349[0], live[0]), t228[0])]);
					if any(&t365) {
						let t366: R<1> = R([vcneq_u32(x15[0], t1[0])]);
						x59 = R([vandq_u32(vdupq_n_u32(if x37 == 0u32 { u32::MAX } else { 0 }), t366[0])]);
						let t367: R<1> = R([vceqq_u32(x15[0], t1[0])]);
						let t368 = eq64(x51, x12);
						let t369: R<1> = R([vorrq_u32(t367[0], t368[0])]);
						let mut t370 = Z1;
						let t371: R<1> = R([vandq_u32(t365[0], t369[0])]);
						let t372: R<1> = R([vbicq_u32(t365[0], t369[0])]);
						{
							t370 = R([vbslq_u32(t371[0], t7[0], t370[0])]);
						}
						{
							let mut t373 = Z1;
							let t374: R<1> = R([vandq_u32(t372[0], x59[0])]);
							let t375: R<1> = R([vbicq_u32(t372[0], x59[0])]);
							{
								t373 = R([vbslq_u32(t374[0], t9[0], t373[0])]);
							}
							{
								let t376: R<1> = R([vcltq_u32(x38[0], x16[0])]);
								let mut t377 = Z1;
								let t378: R<1> = R([vandq_u32(t375[0], t376[0])]);
								let t379: R<1> = R([vbicq_u32(t375[0], t376[0])]);
								{
									t377 = R([vbslq_u32(t378[0], t65[0], t377[0])]);
								}
								{
									let t380 = splat(3u32);
									t377 = R([vbslq_u32(t379[0], t380[0], t377[0])]);
								}
								t373 = R([vbslq_u32(t375[0], t377[0], t373[0])]);
							}
							t370 = R([vbslq_u32(t372[0], t373[0], t370[0])]);
						}
						x60 = t370;
						x61 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x62 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x63 = 0u32;
						let mut t381 = t365;
						loop {
							let t382 = splat(x63);
							let t383: R<1> = R([vcltq_u32(t382[0], x53[0])]);
							t381 = R([vandq_u32(t381[0], t383[0])]);
							if !any(&t381) { break; }
							let t384 = splat64((x63 as i64) as u64);
							x64 = i3c1f4fb54e7ed30e(l, lid0, t381, x0, x8, x9, x49, x50, t384);
							let t385: R<1> = R([vceqq_u32(x64[0], t1[0])]);
							let t386: R<1> = R([vandq_u32(t381[0], t385[0])]);
							{
								res = R([vbslq_u32(t386[0], t69[0], res[0])]);
								live = R([vbicq_u32(live[0], t386[0])]);
							}
							let t387: R<1> = R([vandq_u32(t381[0], live[0])]);
							if any(&t387) {
								let t388 = cat_w(lo(x64), Z1);
								x66 = i88963862ee3f2f85(l, lid0, t387, x0, x8, t388, &mut x65);
								let t389: R<1> = R([vceqq_u32(x66[0], t7[0])]);
								let t390: R<1> = R([vandq_u32(t387[0], t389[0])]);
								{
									res = R([vbslq_u32(t390[0], t69[0], res[0])]);
									live = R([vbicq_u32(live[0], t390[0])]);
								}
								let t391: R<1> = R([vandq_u32(t387[0], live[0])]);
								if any(&t391) {
									let t392: R<1> = R([vceqq_u32(x66[0], t8[0])]);
									let t393: R<1> = R([vandq_u32(t391[0], t392[0])]);
									let mut t394: R<1> = t392;
									if any(&t393) {
										let t395: R<1>;
										let t396 = bits(&t393);
										if t396.count_ones() <= 2 {
											let t397 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
											let t398 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
											let t399 = core::mem::transmute::<R<2>, [u32; 32]>(x65);
											let mut t400 = [0u32; 16];
											let mut t401 = t396;
											while t401 != 0 {
												let j = t401.trailing_zeros() as usize;
												t401 &= t401 - 1;
												let t402 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t397[j], t398[j], ((t399[16 + j] as u64) << 32 | t399[j] as u64) as i64);
												t400[j] = t402;
											}
											t395 = core::mem::transmute::<[u32; 16], R<1>>(t400);
										} else {
											t395 = ib4ba6d4e10d9f135(l, lid0, t393, x1, x4, x25, x65);
										}
										let t403: R<1> = R([vceqq_u32(t395[0], t1[0])]);
										t394 = R([vbslq_u32(t393[0], t403[0], t394[0])]);
									}
									let t404: R<1> = R([vandq_u32(t391[0], t394[0])]);
									{
										let t405 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
										x61 = R([vbslq_u32(t404[0], t405[0], x61[0])]);
									}
									let t406 = splat(6u32);
									let t407: R<1> = R([vceqq_u32(x66[0], t406[0])]);
									let t408: R<1> = R([vandq_u32(t391[0], t407[0])]);
									{
										let t409 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
										x62 = R([vbslq_u32(t408[0], t409[0], x62[0])]);
									}
								}
							}
							let t410: R<1> = R([vandq_u32(t381[0], live[0])]);
							let t411 = x63;
							x63 = x63.wrapping_add(1u32);
							t381 = R([vandq_u32(t381[0], live[0])]);
						}
						let t412: R<1> = R([vbicq_u32(vandq_u32(t365[0], live[0]), t228[0])]);
						if any(&t412) {
							let t413 = eq64(x51, x12);
							let mut t414 = Z1;
							let t415: R<1> = R([vandq_u32(t412[0], t413[0])]);
							let t416: R<1> = R([vbicq_u32(t412[0], t413[0])]);
							{
								t414 = R([vbslq_u32(t415[0], t1[0], t414[0])]);
							}
							if any(&t416) {
								let t417: R<1>;
								let t418 = bits(&t416);
								if t418.count_ones() <= 2 {
									let t419 = core::mem::transmute::<R<2>, [u32; 32]>(x52);
									let t420 = core::mem::transmute::<R<1>, [u32; 16]>(x53);
									let mut t421 = [0u32; 16];
									let mut t422 = t418;
									while t422 != 0 {
										let j = t422.trailing_zeros() as usize;
										t422 &= t422 - 1;
										let t423 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t419[16 + j] as u64) << 32 | t419[j] as u64) as i64, t420[j]);
										t421[j] = t423;
									}
									t417 = core::mem::transmute::<[u32; 16], R<1>>(t421);
								} else {
									let t424 = splat64(x1 as usize as u64);
									t417 = i038018cbe473ba35(l, lid0, t416, t424, x52, x53);
								}
								t414 = R([vbslq_u32(t416[0], t417[0], t414[0])]);
							}
							x67 = t414;
							x70 = t7;
							let t425 = eq64(x51, x12);
							let t426: R<1> = R([vandq_u32(t412[0], t425[0])]);
							if any(&t426) {
								x71 = t1;
								x72 = 0u32;
								let mut t427 = t426;
								loop {
									let t428: R<1> = R([vceqq_u32(x71[0], t1[0])]);
									let t429: R<1> = R([vandq_u32(vdupq_n_u32(if x72 < 6u32 { u32::MAX } else { 0 }), t428[0])]);
									t427 = R([vandq_u32(t427[0], t429[0])]);
									if !any(&t427) { break; }
									let t430: R<2>;
									let t431 = bits(&t427);
									if t431.count_ones() <= 2 {
										let mut t432 = [0u32; 32];
										let mut t433 = t431;
										while t433 != 0 {
											let j = t433.trailing_zeros() as usize;
											t433 &= t433 - 1;
											let t434 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x72));
											let t435: u64 = t434 as u64;
											t432[j] = t435 as u32;
											t432[16 + j] = (t435 >> 32) as u32;
										}
										t430 = core::mem::transmute::<[u32; 32], R<2>>(t432);
									} else {
										let t436 = i33c18fc931fb820f(l, lid0, t427, x1, 7u32.wrapping_add(x72));
										t430 = splat64(t436 as u64);
									}
									let t437 = ne64(t430, splat64(0i64 as u64));
									let t438: R<1> = R([vandq_u32(t427[0], t437[0])]);
									let mut t439: R<1> = t437;
									if any(&t438) {
										let t440: R<2>;
										let t441 = bits(&t438);
										if t441.count_ones() <= 2 {
											let mut t442 = [0u32; 32];
											let mut t443 = t441;
											while t443 != 0 {
												let j = t443.trailing_zeros() as usize;
												t443 &= t443 - 1;
												let t444 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x72));
												let t445: u64 = t444 as u64;
												t442[j] = t445 as u32;
												t442[16 + j] = (t445 >> 32) as u32;
											}
											t440 = core::mem::transmute::<[u32; 32], R<2>>(t442);
										} else {
											let t446 = i33c18fc931fb820f(l, lid0, t438, x1, 7u32.wrapping_add(x72));
											t440 = splat64(t446 as u64);
										}
										let t447 = eq64(t440, x52);
										t439 = R([vbslq_u32(t438[0], t447[0], t439[0])]);
									}
									let t448: R<1> = R([vandq_u32(t427[0], t439[0])]);
									{
										let t449 = splat(x72);
										x71 = R([vbslq_u32(t448[0], t449[0], x71[0])]);
									}
									let t450: R<1> = R([vandq_u32(t427[0], live[0])]);
									let t451 = x72;
									x72 = x72.wrapping_add(1u32);
								}
								let t452: R<1> = R([vceqq_u32(x71[0], t1[0])]);
								let t453: R<1> = R([vandq_u32(t426[0], t452[0])]);
								{
									let t454 = splat(7u32);
									res = R([vbslq_u32(t453[0], t454[0], res[0])]);
									live = R([vbicq_u32(live[0], t453[0])]);
								}
								let t455: R<1> = R([vbicq_u32(vandq_u32(t426[0], live[0]), t228[0])]);
								if any(&t455) {
									let t456: R<1> = R([vorrq_u32(x61[0], x62[0])]);
									let t457: R<1> = R([vandq_u32(t455[0], t456[0])]);
									{
										res = R([vbslq_u32(t457[0], t343[0], res[0])]);
										live = R([vbicq_u32(live[0], t457[0])]);
									}
									let t458: R<1> = R([vbicq_u32(vandq_u32(t455[0], live[0]), t228[0])]);
									if any(&t458) {
										x68 = R([vbslq_u32(t458[0], t343[0], x68[0])]);
										x69 = R([vbslq_u32(t458[0], x71[0], x69[0])]);
									}
								}
							}
							let t459: R<1> = R([vbicq_u32(t412[0], t425[0])]);
							if any(&t459) {
								let t460 = eq64(x51, x13);
								let t461: R<1> = R([vandq_u32(t459[0], t460[0])]);
								if any(&t461) {
									let t462: R<1> = R([vmvnq_u32(x59[0])]);
									let t463: R<1> = R([vandq_u32(t462[0], x61[0])]);
									let t464: R<1> = R([vandq_u32(t461[0], t463[0])]);
									{
										res = R([vbslq_u32(t464[0], t65[0], res[0])]);
										live = R([vbicq_u32(live[0], t464[0])]);
									}
									let t465: R<1> = R([vbicq_u32(vandq_u32(t461[0], live[0]), t228[0])]);
									if any(&t465) {
										let mut t466 = Z1;
										let t467: R<1> = R([vandq_u32(t465[0], x59[0])]);
										let t468: R<1> = R([vbicq_u32(t465[0], x59[0])]);
										{
											t466 = R([vbslq_u32(t467[0], t8[0], t466[0])]);
										}
										{
											t466 = R([vbslq_u32(t468[0], t65[0], t466[0])]);
										}
										x68 = R([vbslq_u32(t465[0], t466[0], x68[0])]);
										let t469: R<1> = R([vceqq_u32(x67[0], t1[0])]);
										let mut t470 = Z1;
										let t471: R<1> = R([vandq_u32(t465[0], t469[0])]);
										let t472: R<1> = R([vbicq_u32(t465[0], t469[0])]);
										{
											let t473 = splat(255u32);
											t470 = R([vbslq_u32(t471[0], t473[0], t470[0])]);
										}
										{
											t470 = R([vbslq_u32(t472[0], x67[0], t470[0])]);
										}
										x69 = R([vbslq_u32(t465[0], t470[0], x69[0])]);
										x70 = R([vbslq_u32(t465[0], t8[0], x70[0])]);
									}
								}
								let t474: R<1> = R([vbicq_u32(t459[0], t460[0])]);
								if any(&t474) {
									let t475: R<1> = R([vmvnq_u32(x11[0])]);
									let t476: R<1> = R([vandq_u32(x62[0], t475[0])]);
									let t477: R<1> = R([vmvnq_u32(x23[0])]);
									let t478: R<1> = R([vandq_u32(t476[0], t477[0])]);
									let t479: R<1> = R([vorrq_u32(x61[0], t478[0])]);
									let t480: R<1> = R([vbicq_u32(t474[0], t479[0])]);
									let mut t481: R<1> = t479;
									if any(&t480) {
										let t482: R<1> = R([vmvnq_u32(x11[0])]);
										let t483: R<1> = R([vandq_u32(t480[0], t482[0])]);
										let mut t484: R<1> = t482;
										if any(&t483) {
											let t485 = eq64(x52, x10);
											let t486: R<1> = R([vbicq_u32(t483[0], t485[0])]);
											let mut t487: R<1> = t485;
											if any(&t486) {
												let t488 = i5a85005bef3fa198(l, lid0, t486, x0, x52);
												t487 = R([vbslq_u32(t486[0], t488[0], t487[0])]);
											}
											t484 = R([vbslq_u32(t483[0], t487[0], t484[0])]);
										}
										t481 = R([vbslq_u32(t480[0], t484[0], t481[0])]);
									}
									x73 = t481;
									let t489: R<1> = R([vandq_u32(x73[0], x27[0])]);
									let t490: R<1> = R([vorrq_u32(x59[0], t489[0])]);
									let mut t491 = Z1;
									let t492: R<1> = R([vandq_u32(t474[0], t490[0])]);
									let t493: R<1> = R([vbicq_u32(t474[0], t490[0])]);
									{
										t491 = R([vbslq_u32(t492[0], t8[0], t491[0])]);
									}
									{
										let mut t494 = Z1;
										let t495: R<1> = R([vandq_u32(t493[0], x73[0])]);
										let t496: R<1> = R([vbicq_u32(t493[0], x73[0])]);
										{
											t494 = R([vbslq_u32(t495[0], t9[0], t494[0])]);
										}
										{
											let t497 = splat(3u32);
											t494 = R([vbslq_u32(t496[0], t497[0], t494[0])]);
										}
										t491 = R([vbslq_u32(t493[0], t494[0], t491[0])]);
									}
									x68 = R([vbslq_u32(t474[0], t491[0], x68[0])]);
									let t498: R<1> = R([vceqq_u32(x67[0], t1[0])]);
									let mut t499 = Z1;
									let t500: R<1> = R([vandq_u32(t474[0], t498[0])]);
									let t501: R<1> = R([vbicq_u32(t474[0], t498[0])]);
									{
										let t502 = splat(255u32);
										t499 = R([vbslq_u32(t500[0], t502[0], t499[0])]);
									}
									{
										t499 = R([vbslq_u32(t501[0], x67[0], t499[0])]);
									}
									x69 = R([vbslq_u32(t474[0], t499[0], x69[0])]);
								}
							}
							let t503: R<1> = R([vbicq_u32(vandq_u32(t412[0], live[0]), t228[0])]);
							if any(&t503) {
								x74 = t1;
								x75 = splat(255u32);
								let t504: R<1> = R([vceqq_u32(x68[0], t8[0])]);
								let t505: R<1> = R([vceqq_u32(x68[0], t9[0])]);
								let t506: R<1> = R([vorrq_u32(t504[0], t505[0])]);
								let t507: R<1> = R([vandq_u32(t503[0], t506[0])]);
								if any(&t507) {
									let t508: R<1> = R([vceqq_u32(x67[0], t1[0])]);
									let mut t509 = Z1;
									let t510: R<1> = R([vandq_u32(t507[0], t508[0])]);
									let t511: R<1> = R([vbicq_u32(t507[0], t508[0])]);
									{
										t509 = R([vbslq_u32(t510[0], t1[0], t509[0])]);
									}
									if any(&t511) {
										let t512: R<1>;
										let t513 = bits(&t511);
										if t513.count_ones() <= 2 {
											let t514 = core::mem::transmute::<R<1>, [u32; 16]>(x67);
											let mut t515 = [0u32; 16];
											let mut t516 = t513;
											while t516 != 0 {
												let j = t516.trailing_zeros() as usize;
												t516 &= t516 - 1;
												let t517 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t514[j]);
												t515[j] = t517;
											}
											t512 = core::mem::transmute::<[u32; 16], R<1>>(t515);
										} else {
											t512 = i353605ab1b6da8e1(l, lid0, t511, x67);
										}
										t509 = R([vbslq_u32(t511[0], t512[0], t509[0])]);
									}
									x76 = t509;
									x77 = t1;
									let t518: R<1> = R([vcneq_u32(x76[0], t1[0])]);
									let t519: R<1> = R([vandq_u32(t507[0], t518[0])]);
									if any(&t519) {
										let t520 = cat_w(lo(x76), Z1);
										x78 = i3c1f4fb54e7ed30e(l, lid0, t519, x0, x8, x9, x49, x50, t520);
										let t521: R<1> = R([vcneq_u32(x78[0], t1[0])]);
										let t522: R<1> = R([vandq_u32(t519[0], t521[0])]);
										let mut t523: R<1> = t521;
										if any(&t522) {
											let t524 = cat_w(lo(x78), Z1);
											let t525 = i88963862ee3f2f85(l, lid0, t522, x0, x8, t524, &mut x79);
											let t526: R<1> = R([vceqq_u32(t525[0], t8[0])]);
											t523 = R([vbslq_u32(t522[0], t526[0], t523[0])]);
										}
										let t527: R<1> = R([vandq_u32(t519[0], t523[0])]);
										if any(&t527) {
											let t528: R<1>;
											let t529 = bits(&t527);
											if t529.count_ones() <= 2 {
												let t530 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
												let t531 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
												let t532 = core::mem::transmute::<R<2>, [u32; 32]>(x79);
												let mut t533 = [0u32; 16];
												let mut t534 = t529;
												while t534 != 0 {
													let j = t534.trailing_zeros() as usize;
													t534 &= t534 - 1;
													let t535 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t530[j], t531[j], ((t532[16 + j] as u64) << 32 | t532[j] as u64) as i64);
													t533[j] = t535;
												}
												t528 = core::mem::transmute::<[u32; 16], R<1>>(t533);
											} else {
												t528 = ib4ba6d4e10d9f135(l, lid0, t527, x1, x4, x25, x79);
											}
											x80 = t528;
											let t536: R<1> = R([vcneq_u32(x80[0], t1[0])]);
											let t537: R<1> = R([vandq_u32(t527[0], t536[0])]);
											if any(&t537) {
												let t538: R<1> = R([vaddq_u32(x80[0], t8[0])]);
												let t539: R<1> = R([vmulq_u32(t65[0], t538[0])]);
												let t540: R<1> = R([vaddq_u32(x4[0], t539[0])]);
												let t541 = ix_on(t537, t540);
												x81 = ld_u32(x1 as *const u8, t541, 1);
												let t542: R<1>;
												let t543 = bits(&t537);
												if t543.count_ones() <= 2 {
													let t544 = core::mem::transmute::<R<1>, [u32; 16]>(x81);
													let mut t545 = [0u32; 16];
													let mut t546 = t543;
													while t546 != 0 {
														let j = t546.trailing_zeros() as usize;
														t546 &= t546 - 1;
														let t547 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t544[j]);
														t545[j] = t547;
													}
													t542 = core::mem::transmute::<[u32; 16], R<1>>(t545);
												} else {
													t542 = i417e6678c131dda1(l, lid0, t537, x81);
												}
												let t548 = splat(6u32);
												let t549: R<1> = R([vcltq_u32(t542[0], t548[0])]);
												let t550: R<1> = R([vandq_u32(t537[0], t549[0])]);
												let mut t551: R<1> = t549;
												if any(&t550) {
													let t552: R<1>;
													let t553 = bits(&t550);
													if t553.count_ones() <= 2 {
														let t554 = core::mem::transmute::<R<1>, [u32; 16]>(x81);
														let mut t555 = [0u32; 16];
														let mut t556 = t553;
														while t556 != 0 {
															let j = t556.trailing_zeros() as usize;
															t556 &= t556 - 1;
															let t557 = iacc2235152d60125(l, lid0, splat(u32::MAX), t554[j]);
															t555[j] = t557;
														}
														t552 = core::mem::transmute::<[u32; 16], R<1>>(t555);
													} else {
														t552 = i8befe95a94bef25a(l, lid0, t550, x81);
													}
													let t558: R<1>;
													let t559 = bits(&t550);
													if t559.count_ones() <= 2 {
														let t560 = core::mem::transmute::<R<1>, [u32; 16]>(x81);
														let mut t561 = [0u32; 16];
														let mut t562 = t559;
														while t562 != 0 {
															let j = t562.trailing_zeros() as usize;
															t562 &= t562 - 1;
															let t563 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t560[j]);
															t561[j] = t563;
														}
														t558 = core::mem::transmute::<[u32; 16], R<1>>(t561);
													} else {
														t558 = i417e6678c131dda1(l, lid0, t550, x81);
													}
													let t564: R<1>;
													let t565 = bits(&t550);
													if t565.count_ones() <= 2 {
														let t566 = core::mem::transmute::<R<1>, [u32; 16]>(t558);
														let mut t567 = [0u32; 16];
														let mut t568 = t565;
														while t568 != 0 {
															let j = t568.trailing_zeros() as usize;
															t568 &= t568 - 1;
															let t569 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t566[j]);
															t567[j] = t569;
														}
														t564 = core::mem::transmute::<[u32; 16], R<1>>(t567);
													} else {
														t564 = i353605ab1b6da8e1(l, lid0, t550, t558);
													}
													let t570: R<1> = R([vceqq_u32(t552[0], t564[0])]);
													t551 = R([vbslq_u32(t550[0], t570[0], t551[0])]);
												}
												let t571: R<1> = R([vandq_u32(t537[0], t551[0])]);
												{
													x77 = R([vbslq_u32(t571[0], x81[0], x77[0])]);
												}
											}
										}
									}
									let t572: R<1> = R([vcneq_u32(x77[0], t1[0])]);
									let t573: R<1> = R([vandq_u32(t507[0], t572[0])]);
									{
										let t574: R<1>;
										let t575 = bits(&t573);
										if t575.count_ones() <= 2 {
											let t576 = core::mem::transmute::<R<1>, [u32; 16]>(x77);
											let mut t577 = [0u32; 16];
											let mut t578 = t575;
											while t578 != 0 {
												let j = t578.trailing_zeros() as usize;
												t578 &= t578 - 1;
												let t579 = i7e6f951f51af87ab(l, lid0, splat(u32::MAX), t576[j]);
												t577[j] = t579;
											}
											t574 = core::mem::transmute::<[u32; 16], R<1>>(t577);
										} else {
											t574 = iede3aa064b7dd162(l, lid0, t573, x77);
										}
										x75 = R([vbslq_u32(t573[0], t574[0], x75[0])]);
									}
									let t580: R<1> = R([vbicq_u32(t507[0], t572[0])]);
									{
										let t581 = splat(6u32);
										let t582: R<1> = R([vceqq_u32(x67[0], t581[0])]);
										let t583: R<1> = R([vandq_u32(x11[0], t582[0])]);
										let t584: R<1> = R([vmvnq_u32(t583[0])]);
										let t585: R<1> = R([vorrq_u32(t584[0], x59[0])]);
										let t586: R<1> = R([vandq_u32(t580[0], t585[0])]);
										{
											x74 = R([vbslq_u32(t586[0], x26[0], x74[0])]);
											x75 = R([vbslq_u32(t586[0], x26[0], x75[0])]);
											let t587 = x26;
											x26 = R([vsubq_u32(x26[0], t586[0])]);
										}
									}
								}
								let t588: R<1> = R([vmulq_u32(t65[0], x25[0])]);
								let t589: R<1> = R([vaddq_u32(x4[0], t588[0])]);
								let t590 = words1(t589);
								stj_u32(t503, x68, |j| (x1 as *mut u8).add(t590[j] as usize * 1));
								let t591: R<1> = R([x52[0]]);
								let t592: R<1> = R([vaddq_u32(x25[0], t8[0])]);
								let t593: R<1> = R([vmulq_u32(t65[0], t592[0])]);
								let t594: R<1> = R([vaddq_u32(x4[0], t593[0])]);
								let t595 = words1(t594);
								stj_u32(t503, t591, |j| (x1 as *mut u8).add(t595[j] as usize * 1));
								let t596: R<1> = R([vaddq_u32(x25[0], t9[0])]);
								let t597: R<1> = R([vmulq_u32(t65[0], t596[0])]);
								let t598: R<1> = R([vaddq_u32(x4[0], t597[0])]);
								let t599 = words1(t598);
								stj_u32(t503, x53, |j| (x1 as *mut u8).add(t599[j] as usize * 1));
								let t600: R<1> = R([vshlq_u32(x60[0], vdupq_n_s32((8u32 & 31) as i32))]);
								let t601: R<1> = R([vorrq_u32(x69[0], t600[0])]);
								let t602: R<1> = R([vshlq_u32(x70[0], vdupq_n_s32((16u32 & 31) as i32))]);
								let t603: R<1> = R([vorrq_u32(t601[0], t602[0])]);
								let t604 = splat(3u32);
								let t605: R<1> = R([vaddq_u32(x25[0], t604[0])]);
								let t606: R<1> = R([vmulq_u32(t65[0], t605[0])]);
								let t607: R<1> = R([vaddq_u32(x4[0], t606[0])]);
								let t608 = words1(t607);
								stj_u32(t503, t603, |j| (x1 as *mut u8).add(t608[j] as usize * 1));
								let t609: R<1> = R([x49[0]]);
								let t610: R<1> = R([vaddq_u32(x25[0], t65[0])]);
								let t611: R<1> = R([vmulq_u32(t65[0], t610[0])]);
								let t612: R<1> = R([vaddq_u32(x4[0], t611[0])]);
								let t613 = words1(t612);
								stj_u32(t503, t609, |j| (x1 as *mut u8).add(t613[j] as usize * 1));
								let t614: R<1> = R([x50[0]]);
								let t615: R<1> = R([vaddq_u32(x25[0], t343[0])]);
								let t616: R<1> = R([vmulq_u32(t65[0], t615[0])]);
								let t617: R<1> = R([vaddq_u32(x4[0], t616[0])]);
								let t618 = words1(t617);
								stj_u32(t503, t614, |j| (x1 as *mut u8).add(t618[j] as usize * 1));
								let t619 = splat(6u32);
								let t620: R<1> = R([vaddq_u32(x25[0], t619[0])]);
								let t621: R<1> = R([vmulq_u32(t65[0], t620[0])]);
								let t622: R<1> = R([vaddq_u32(x4[0], t621[0])]);
								let t623 = words1(t622);
								stj_u32(t503, x74, |j| (x1 as *mut u8).add(t623[j] as usize * 1));
								x82 = t7;
								x83 = 0u32;
								let mut t624 = t503;
								loop {
									let t625 = splat(x83);
									let t626: R<1> = R([vcltq_u32(t625[0], x53[0])]);
									t624 = R([vandq_u32(t624[0], t626[0])]);
									if !any(&t624) { break; }
									let t627 = splat64((x83 as i64) as u64);
									x84 = i3c1f4fb54e7ed30e(l, lid0, t624, x0, x8, x9, x49, x50, t627);
									let t628 = cat_w(lo(x84), Z1);
									x86 = i88963862ee3f2f85(l, lid0, t624, x0, x8, t628, &mut x85);
									x87 = t7;
									let t629: R<1> = R([vaddq_u32(x25[0], t69[0])]);
									let t630 = splat(4u32.wrapping_mul(x83));
									x88 = R([vaddq_u32(t629[0], t630[0])]);
									let t631: R<1> = R([vmulq_u32(t65[0], x88[0])]);
									let t632: R<1> = R([vaddq_u32(x4[0], t631[0])]);
									let t633 = words1(t632);
									stj_u32(t624, t7, |j| (x1 as *mut u8).add(t633[j] as usize * 1));
									let t634: R<1> = R([vceqq_u32(x86[0], t8[0])]);
									let t635: R<1> = R([vandq_u32(t624[0], t634[0])]);
									if any(&t635) {
										let t636: R<1>;
										let t637 = bits(&t635);
										if t637.count_ones() <= 2 {
											let t638 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
											let t639 = core::mem::transmute::<R<1>, [u32; 16]>(x88);
											let t640 = core::mem::transmute::<R<2>, [u32; 32]>(x85);
											let mut t641 = [0u32; 16];
											let mut t642 = t637;
											while t642 != 0 {
												let j = t642.trailing_zeros() as usize;
												t642 &= t642 - 1;
												let t643 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t638[j], t639[j], ((t640[16 + j] as u64) << 32 | t640[j] as u64) as i64);
												t641[j] = t643;
											}
											t636 = core::mem::transmute::<[u32; 16], R<1>>(t641);
										} else {
											t636 = ib4ba6d4e10d9f135(l, lid0, t635, x1, x4, x88, x85);
										}
										x89 = t636;
										let t644: R<1> = R([vcneq_u32(x89[0], t1[0])]);
										let t645: R<1> = R([vcgeq_u32(x89[0], x25[0])]);
										let t646: R<1> = R([vandq_u32(t644[0], t645[0])]);
										let t647: R<1> = R([vandq_u32(t635[0], t646[0])]);
										if any(&t647) {
											x86 = R([vbslq_u32(t647[0], t604[0], x86[0])]);
											let t648: R<1> = R([vaddq_u32(x89[0], t8[0])]);
											let t649: R<1> = R([vmulq_u32(t65[0], t648[0])]);
											let t650: R<1> = R([vaddq_u32(x4[0], t649[0])]);
											let t651 = ix_on(t647, t650);
											let t652 = ld_u32(x1 as *const u8, t651, 1);
											x87 = R([vbslq_u32(t647[0], t652[0], x87[0])]);
										}
										let t653: R<1> = R([vbicq_u32(t635[0], t646[0])]);
										if any(&t653) {
											let t654: R<1> = R([vcneq_u32(x89[0], t1[0])]);
											let t655: R<1> = R([vandq_u32(t653[0], t654[0])]);
											if any(&t655) {
												x86 = R([vbslq_u32(t655[0], t9[0], x86[0])]);
												let t656: R<1> = R([vaddq_u32(x89[0], t8[0])]);
												let t657: R<1> = R([vmulq_u32(t65[0], t656[0])]);
												let t658: R<1> = R([vaddq_u32(x4[0], t657[0])]);
												let t659 = ix_on(t655, t658);
												let t660 = ld_u32(x1 as *const u8, t659, 1);
												x87 = R([vbslq_u32(t655[0], t660[0], x87[0])]);
											}
											let t661: R<1> = R([vbicq_u32(t653[0], t654[0])]);
											{
												let t662: R<1> = R([vcneq_u32(x67[0], t1[0])]);
												let t663: R<1> = R([vandq_u32(x11[0], t662[0])]);
												let t664 = splat(if x83 == 0u32 { u32::MAX } else { 0 });
												let t665: R<1> = R([vandq_u32(t663[0], t664[0])]);
												let t666: R<1> = R([vandq_u32(t661[0], t665[0])]);
												{
													let t667: R<1>;
													let t668 = bits(&t666);
													if t668.count_ones() <= 2 {
														let mut t669 = [0u32; 16];
														let mut t670 = t668;
														while t670 != 0 {
															let j = t670.trailing_zeros() as usize;
															t670 &= t670 - 1;
															let t671 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
															t669[j] = t671;
														}
														t667 = core::mem::transmute::<[u32; 16], R<1>>(t669);
													} else {
														let t672 = ia74b283322bfa4b0(l, lid0, t666, 255u32, 255u32, 0u32);
														t667 = splat(t672);
													}
													x87 = R([vbslq_u32(t666[0], t667[0], x87[0])]);
												}
												let t673: R<1> = R([vbicq_u32(t661[0], t665[0])]);
												{
													let t674: R<1> = R([vceqq_u32(x67[0], t1[0])]);
													let mut t675 = Z1;
													let t676: R<1> = R([vandq_u32(t673[0], t674[0])]);
													let t677: R<1> = R([vbicq_u32(t673[0], t674[0])]);
													{
														let t678 = splat(254u32);
														t675 = R([vbslq_u32(t676[0], t678[0], t675[0])]);
													}
													{
														t675 = R([vbslq_u32(t677[0], x67[0], t675[0])]);
													}
													let t679: R<1>;
													let t680 = bits(&t673);
													if t680.count_ones() <= 2 {
														let t681 = core::mem::transmute::<R<1>, [u32; 16]>(x75);
														let t682 = core::mem::transmute::<R<1>, [u32; 16]>(t675);
														let mut t683 = [0u32; 16];
														let mut t684 = t680;
														while t684 != 0 {
															let j = t684.trailing_zeros() as usize;
															t684 &= t684 - 1;
															let t685 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), t681[j], t682[j], x83);
															t683[j] = t685;
														}
														t679 = core::mem::transmute::<[u32; 16], R<1>>(t683);
													} else {
														let t686 = splat(x83);
														t679 = i935f4daf2796e405(l, lid0, t673, x75, t675, t686);
													}
													x87 = R([vbslq_u32(t673[0], t679[0], x87[0])]);
												}
											}
										}
									}
									let t687: R<1> = R([vceqq_u32(x86[0], t9[0])]);
									let t688: R<1> = R([vceqq_u32(x86[0], t65[0])]);
									let t689: R<1> = R([vorrq_u32(t687[0], t688[0])]);
									let t690: R<1> = R([vceqq_u32(x86[0], t343[0])]);
									let t691: R<1> = R([vorrq_u32(t689[0], t690[0])]);
									let t692: R<1> = R([vandq_u32(t624[0], t691[0])]);
									{
										let t693 = splat(1u32.wrapping_shl(x83 as u32));
										let t694: R<1> = R([vorrq_u32(x82[0], t693[0])]);
										x82 = R([vbslq_u32(t692[0], t694[0], x82[0])]);
									}
									let t695: R<1> = R([vmulq_u32(t65[0], x88[0])]);
									let t696: R<1> = R([vaddq_u32(x4[0], t695[0])]);
									let t697 = words1(t696);
									stj_u32(t624, x86, |j| (x1 as *mut u8).add(t697[j] as usize * 1));
									let t698: R<1> = R([vaddq_u32(x88[0], t8[0])]);
									let t699: R<1> = R([vmulq_u32(t65[0], t698[0])]);
									let t700: R<1> = R([vaddq_u32(x4[0], t699[0])]);
									let t701 = words1(t700);
									stj_u32(t624, x87, |j| (x1 as *mut u8).add(t701[j] as usize * 1));
									let t702: R<1> = R([x85[0]]);
									let t703: R<1> = R([vaddq_u32(x88[0], t9[0])]);
									let t704: R<1> = R([vmulq_u32(t65[0], t703[0])]);
									let t705: R<1> = R([vaddq_u32(x4[0], t704[0])]);
									let t706 = words1(t705);
									stj_u32(t624, t702, |j| (x1 as *mut u8).add(t706[j] as usize * 1));
									let t707 = shr64(x85, 32u64 as u32);
									let t708: R<1> = R([t707[0]]);
									let t709: R<1> = R([vaddq_u32(x88[0], t604[0])]);
									let t710: R<1> = R([vmulq_u32(t65[0], t709[0])]);
									let t711: R<1> = R([vaddq_u32(x4[0], t710[0])]);
									let t712 = words1(t711);
									stj_u32(t624, t708, |j| (x1 as *mut u8).add(t712[j] as usize * 1));
									let t713: R<1> = R([vandq_u32(t624[0], live[0])]);
									let t714 = x83;
									x83 = x83.wrapping_add(1u32);
								}
								let t715 = splat(7u32);
								let t716: R<1> = R([vaddq_u32(x25[0], t715[0])]);
								let t717: R<1> = R([vmulq_u32(t65[0], t716[0])]);
								let t718: R<1> = R([vaddq_u32(x4[0], t717[0])]);
								let t719 = words1(t718);
								stj_u32(t503, x82, |j| (x1 as *mut u8).add(t719[j] as usize * 1));
								let t720: R<1> = R([vmulq_u32(t65[0], x53[0])]);
								let t721: R<1> = R([vaddq_u32(t69[0], t720[0])]);
								let t722: R<1> = R([vaddq_u32(x25[0], t721[0])]);
								x25 = R([vbslq_u32(t503[0], t722[0], x25[0])]);
								let t723 = ne64(x51, x12);
								let t724: R<1> = R([vandq_u32(t503[0], t723[0])]);
								{
									let t725 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									x27 = R([vbslq_u32(t724[0], t725[0], x27[0])]);
								}
							}
						}
					}
				}
				let t726: R<1> = R([vandq_u32(t225[0], live[0])]);
				let t727 = x37;
				x37 = x37.wrapping_add(1u32);
				t225 = R([vandq_u32(t225[0], live[0])]);
			}
			if any(&live) {
				let t728: R<1> = R([vandq_u32(live[0], x23[0])]);
				if any(&t728) {
					let t729: R<1> = R([vmulq_u32(t65[0], x25[0])]);
					let t730: R<1> = R([vaddq_u32(x4[0], t729[0])]);
					let t731 = words1(t730);
					stj_u32(t728, t69, |j| (x1 as *mut u8).add(t731[j] as usize * 1));
					let t732: R<1> = R([x10[0]]);
					let t733: R<1> = R([vaddq_u32(x25[0], t8[0])]);
					let t734: R<1> = R([vmulq_u32(t65[0], t733[0])]);
					let t735: R<1> = R([vaddq_u32(x4[0], t734[0])]);
					let t736 = words1(t735);
					stj_u32(t728, t732, |j| (x1 as *mut u8).add(t736[j] as usize * 1));
					let t737: R<1> = R([vaddq_u32(x25[0], t9[0])]);
					let t738: R<1> = R([vmulq_u32(t65[0], t737[0])]);
					let t739: R<1> = R([vaddq_u32(x4[0], t738[0])]);
					let t740 = words1(t739);
					stj_u32(t728, t7, |j| (x1 as *mut u8).add(t740[j] as usize * 1));
					let t741 = splat(3u32);
					let t742: R<1> = R([vaddq_u32(x25[0], t741[0])]);
					let t743: R<1> = R([vmulq_u32(t65[0], t742[0])]);
					let t744: R<1> = R([vaddq_u32(x4[0], t743[0])]);
					let t745 = splat(255u32);
					let t746 = words1(t744);
					stj_u32(t728, t745, |j| (x1 as *mut u8).add(t746[j] as usize * 1));
					let t747: R<1> = R([vaddq_u32(x25[0], t65[0])]);
					let t748: R<1> = R([vmulq_u32(t65[0], t747[0])]);
					let t749: R<1> = R([vaddq_u32(x4[0], t748[0])]);
					let t750 = words1(t749);
					stj_u32(t728, t1, |j| (x1 as *mut u8).add(t750[j] as usize * 1));
					let t751 = splat(5u32);
					let t752: R<1> = R([vaddq_u32(x25[0], t751[0])]);
					let t753: R<1> = R([vmulq_u32(t65[0], t752[0])]);
					let t754: R<1> = R([vaddq_u32(x4[0], t753[0])]);
					let t755 = words1(t754);
					stj_u32(t728, t1, |j| (x1 as *mut u8).add(t755[j] as usize * 1));
					let t756 = splat(6u32);
					let t757: R<1> = R([vaddq_u32(x25[0], t756[0])]);
					let t758: R<1> = R([vmulq_u32(t65[0], t757[0])]);
					let t759: R<1> = R([vaddq_u32(x4[0], t758[0])]);
					let t760 = words1(t759);
					stj_u32(t728, t1, |j| (x1 as *mut u8).add(t760[j] as usize * 1));
					let t761 = splat(7u32);
					let t762: R<1> = R([vaddq_u32(x25[0], t761[0])]);
					let t763: R<1> = R([vmulq_u32(t65[0], t762[0])]);
					let t764: R<1> = R([vaddq_u32(x4[0], t763[0])]);
					let t765 = words1(t764);
					stj_u32(t728, t7, |j| (x1 as *mut u8).add(t765[j] as usize * 1));
					let t766: R<1> = R([vaddq_u32(x4[0], t95[0])]);
					let t767 = words1(t766);
					stj_u32(t728, x26, |j| (x1 as *mut u8).add(t767[j] as usize * 1));
					res = R([vbslq_u32(t728[0], t7[0], res[0])]);
					live = R([vbicq_u32(live[0], t728[0])]);
				}
				if any(&live) {
					let t768: R<1> = R([vmulq_u32(t65[0], x25[0])]);
					let t769: R<1> = R([vaddq_u32(x4[0], t768[0])]);
					let t770 = splat(6u32);
					let t771 = words1(t769);
					stj_u32(live, t770, |j| (x1 as *mut u8).add(t771[j] as usize * 1));
					let t772: R<1> = R([x10[0]]);
					let t773: R<1> = R([vaddq_u32(x25[0], t8[0])]);
					let t774: R<1> = R([vmulq_u32(t65[0], t773[0])]);
					let t775: R<1> = R([vaddq_u32(x4[0], t774[0])]);
					let t776 = words1(t775);
					stj_u32(live, t772, |j| (x1 as *mut u8).add(t776[j] as usize * 1));
					let t777: R<1> = R([vaddq_u32(x25[0], t9[0])]);
					let t778: R<1> = R([vmulq_u32(t65[0], t777[0])]);
					let t779: R<1> = R([vaddq_u32(x4[0], t778[0])]);
					let t780 = words1(t779);
					stj_u32(live, x24, |j| (x1 as *mut u8).add(t780[j] as usize * 1));
					let t781 = splat(3u32);
					let t782: R<1> = R([vaddq_u32(x25[0], t781[0])]);
					let t783: R<1> = R([vmulq_u32(t65[0], t782[0])]);
					let t784: R<1> = R([vaddq_u32(x4[0], t783[0])]);
					let t785 = splat(255u32);
					let t786 = words1(t784);
					stj_u32(live, t785, |j| (x1 as *mut u8).add(t786[j] as usize * 1));
					let t787: R<1> = R([vaddq_u32(x25[0], t65[0])]);
					let t788: R<1> = R([vmulq_u32(t65[0], t787[0])]);
					let t789: R<1> = R([vaddq_u32(x4[0], t788[0])]);
					let t790 = words1(t789);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t790[j] as usize * 1));
					let t791 = splat(5u32);
					let t792: R<1> = R([vaddq_u32(x25[0], t791[0])]);
					let t793: R<1> = R([vmulq_u32(t65[0], t792[0])]);
					let t794: R<1> = R([vaddq_u32(x4[0], t793[0])]);
					let t795 = words1(t794);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t795[j] as usize * 1));
					let t796: R<1> = R([vaddq_u32(x25[0], t770[0])]);
					let t797: R<1> = R([vmulq_u32(t65[0], t796[0])]);
					let t798: R<1> = R([vaddq_u32(x4[0], t797[0])]);
					let t799 = words1(t798);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t799[j] as usize * 1));
					x90 = R([vbslq_u32(live[0], t7[0], x90[0])]);
					x91 = 0u32;
					let mut t800 = live;
					loop {
						let t801 = splat(x91);
						let t802: R<1> = R([vcltq_u32(t801[0], x24[0])]);
						t800 = R([vandq_u32(t800[0], t802[0])]);
						if !any(&t800) { break; }
						let t803 = splat64(((-1i32) as i64) as u64);
						let t804 = splat64(((-1i32) as i64) as u64);
						let t805 = splat64((x91 as i64) as u64);
						x92 = i3c1f4fb54e7ed30e(l, lid0, t800, x0, x8, x9, t803, t804, t805);
						let t806: R<1> = R([vceqq_u32(x92[0], t1[0])]);
						let t807: R<1> = R([vandq_u32(t800[0], t806[0])]);
						{
							res = R([vbslq_u32(t807[0], t69[0], res[0])]);
							live = R([vbicq_u32(live[0], t807[0])]);
						}
						let t808: R<1> = R([vandq_u32(t800[0], live[0])]);
						if any(&t808) {
							let t809 = cat_w(lo(x92), Z1);
							x94 = i88963862ee3f2f85(l, lid0, t808, x0, x8, t809, &mut x93);
							x95 = t7;
							let t810: R<1> = R([vaddq_u32(x25[0], t69[0])]);
							let t811 = splat(4u32.wrapping_mul(x91));
							x96 = R([vaddq_u32(t810[0], t811[0])]);
							let t812: R<1> = R([vceqq_u32(x94[0], t8[0])]);
							let t813: R<1> = R([vandq_u32(t808[0], t812[0])]);
							if any(&t813) {
								let t814: R<1>;
								let t815 = bits(&t813);
								if t815.count_ones() <= 2 {
									let t816 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t817 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
									let t818 = core::mem::transmute::<R<2>, [u32; 32]>(x93);
									let mut t819 = [0u32; 16];
									let mut t820 = t815;
									while t820 != 0 {
										let j = t820.trailing_zeros() as usize;
										t820 &= t820 - 1;
										let t821 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t816[j], t817[j], ((t818[16 + j] as u64) << 32 | t818[j] as u64) as i64);
										t819[j] = t821;
									}
									t814 = core::mem::transmute::<[u32; 16], R<1>>(t819);
								} else {
									t814 = ib4ba6d4e10d9f135(l, lid0, t813, x1, x4, x25, x93);
								}
								x97 = t814;
								let t822: R<1> = R([vceqq_u32(x97[0], t1[0])]);
								let t823: R<1> = R([vandq_u32(t813[0], t822[0])]);
								{
									res = R([vbslq_u32(t823[0], t770[0], res[0])]);
									live = R([vbicq_u32(live[0], t823[0])]);
								}
								let t824: R<1> = R([vandq_u32(t813[0], live[0])]);
								if any(&t824) {
									x94 = R([vbslq_u32(t824[0], t9[0], x94[0])]);
									let t825: R<1> = R([vaddq_u32(x97[0], t8[0])]);
									let t826: R<1> = R([vmulq_u32(t65[0], t825[0])]);
									let t827: R<1> = R([vaddq_u32(x4[0], t826[0])]);
									let t828 = ix_on(t824, t827);
									let t829 = ld_u32(x1 as *const u8, t828, 1);
									x95 = R([vbslq_u32(t824[0], t829[0], x95[0])]);
								}
							}
							let t830: R<1> = R([vbicq_u32(t808[0], t812[0])]);
							if any(&t830) {
								let t831: R<1> = R([vceqq_u32(x94[0], t770[0])]);
								let t832: R<1> = R([vandq_u32(t830[0], t831[0])]);
								{
									res = R([vbslq_u32(t832[0], t770[0], res[0])]);
									live = R([vbicq_u32(live[0], t832[0])]);
								}
								let t833: R<1> = R([vbicq_u32(t830[0], t831[0])]);
								if any(&t833) {
									let t834: R<1> = R([vceqq_u32(x94[0], t7[0])]);
									let t835: R<1> = R([vandq_u32(t833[0], t834[0])]);
									{
										res = R([vbslq_u32(t835[0], t69[0], res[0])]);
										live = R([vbicq_u32(live[0], t835[0])]);
									}
								}
							}
							let t836: R<1> = R([vandq_u32(t808[0], live[0])]);
							if any(&t836) {
								let t837 = splat(1u32.wrapping_shl(x91 as u32));
								let t838: R<1> = R([vorrq_u32(x90[0], t837[0])]);
								x90 = R([vbslq_u32(t836[0], t838[0], x90[0])]);
								let t839: R<1> = R([vmulq_u32(t65[0], x96[0])]);
								let t840: R<1> = R([vaddq_u32(x4[0], t839[0])]);
								let t841 = words1(t840);
								stj_u32(t836, x94, |j| (x1 as *mut u8).add(t841[j] as usize * 1));
								let t842: R<1> = R([vaddq_u32(x96[0], t8[0])]);
								let t843: R<1> = R([vmulq_u32(t65[0], t842[0])]);
								let t844: R<1> = R([vaddq_u32(x4[0], t843[0])]);
								let t845 = words1(t844);
								stj_u32(t836, x95, |j| (x1 as *mut u8).add(t845[j] as usize * 1));
								let t846: R<1> = R([x93[0]]);
								let t847: R<1> = R([vaddq_u32(x96[0], t9[0])]);
								let t848: R<1> = R([vmulq_u32(t65[0], t847[0])]);
								let t849: R<1> = R([vaddq_u32(x4[0], t848[0])]);
								let t850 = words1(t849);
								stj_u32(t836, t846, |j| (x1 as *mut u8).add(t850[j] as usize * 1));
								let t851 = shr64(x93, 32u64 as u32);
								let t852: R<1> = R([t851[0]]);
								let t853: R<1> = R([vaddq_u32(x96[0], t781[0])]);
								let t854: R<1> = R([vmulq_u32(t65[0], t853[0])]);
								let t855: R<1> = R([vaddq_u32(x4[0], t854[0])]);
								let t856 = words1(t855);
								stj_u32(t836, t852, |j| (x1 as *mut u8).add(t856[j] as usize * 1));
							}
						}
						let t857: R<1> = R([vandq_u32(t800[0], live[0])]);
						let t858 = x91;
						x91 = x91.wrapping_add(1u32);
						t800 = R([vandq_u32(t800[0], live[0])]);
					}
					if any(&live) {
						let t859 = splat(7u32);
						let t860: R<1> = R([vaddq_u32(x25[0], t859[0])]);
						let t861: R<1> = R([vmulq_u32(t65[0], t860[0])]);
						let t862: R<1> = R([vaddq_u32(x4[0], t861[0])]);
						let t863 = words1(t862);
						stj_u32(live, x90, |j| (x1 as *mut u8).add(t863[j] as usize * 1));
						let t864: R<1> = R([vaddq_u32(x4[0], t95[0])]);
						let t865 = words1(t864);
						stj_u32(live, x26, |j| (x1 as *mut u8).add(t865[j] as usize * 1));
						res = R([vbslq_u32(live[0], t7[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `blk`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9323889c22cc6d2a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ie34daafc1f55d32c(l, lid0, live, x0, x1);
	let t1 = t0 + splat64(16u64);
	res = lda_u64(t1, live);
	return res;
}

/// `ch_loc`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i935f4daf2796e405(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x1[0], vdupq_n_s32((8u32 & 31) as i32))]);
	let t1: R<1> = R([vorrq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vshlq_u32(x2[0], vdupq_n_s32((16u32 & 31) as i32))]);
	res = R([vorrq_u32(t1[0], t2[0])]);
	return res;
}

/// `wv_claimant`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93af9adafb907877(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: u32, x10: u32) -> R<1> {
	let [mut x11, mut x12] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ida1ddee9d697f8f3(l, lid0, live, x6, x8, 3u32);
	let mut t1 = splat(if (x6.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned().wrapping_shr(28u32 as u32) != 6u32 { u32::MAX } else { 0 });
	if !(((((x6.wrapping_add(((t0) as u64) as usize) as *const u32).read_unaligned()).wrapping_shr((28u32) as u32)) != (6u32))) {
		let t2 = i2112f24cf52d6109(l, lid0, live, x1, x4, x6, x8, x9);
		let t3 = splat(4294967295u32);
		t1 = R([vceqq_u32(t2[0], t3[0])]);
	}
	let t4: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t5 = splat(4294967295u32);
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6: R<1>;
		let t7 = bits(&live);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x6, x8, 0u32);
				t8[j] = t10;
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = ida1ddee9d697f8f3(l, lid0, live, x6, x8, 0u32);
			t6 = splat(t11);
		}
		let t12 = ix_on(live, t6);
		let t13 = ld_u32(x6 as *const u8, t12, 1);
		let t14: R<1>;
		let t15 = bits(&live);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
			let mut t17 = [0u32; 16];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = iefafc038501827ae(l, lid0, splat(u32::MAX), x1, t16[j], x9);
				t17[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 16], R<1>>(t17);
		} else {
			let t20 = splat64(x1 as usize as u64);
			let t21 = splat(x9);
			t14 = iec8b658c75863f83(l, lid0, live, t20, t13, t21);
		}
		x11 = t14;
		let t22: R<1>;
		let t23 = bits(&live);
		if t23.count_ones() <= 2 {
			let mut t24 = [0u32; 16];
			let mut t25 = t23;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i7448cbf4d2685ced(l, lid0, splat(u32::MAX), x1, x4, x6, x8, x9, x10);
				t24[j] = vgetq_lane_u32::<0>(t26[0]);
			}
			t22 = core::mem::transmute::<[u32; 16], R<1>>(t24);
		} else {
			t22 = i7448cbf4d2685ced(l, lid0, live, x1, x4, x6, x8, x9, x10);
		}
		let t27 = splat(x8);
		x12 = i03bbfd0bca831550(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, t27, x11, t22, x9, x10);
		let t28 = splat(4294967295u32);
		let t29: R<1> = R([vcneq_u32(x12[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
		let mut t31: R<1> = t29;
		if any(&t30) {
			let t32 = splat(4u32);
			let t33: R<1> = R([vmulq_u32(t32[0], x12[0])]);
			let t34 = Z1;
			let t35: R<1> = R([vaddq_u32(t33[0], t34[0])]);
			let t36: R<1> = R([vmulq_u32(t32[0], t35[0])]);
			let t37 = splat(384u32);
			let t38: R<1> = R([vaddq_u32(t37[0], t36[0])]);
			let t39 = ix_on(t30, t38);
			let t40 = ld_u32(x7 as *const u8, t39, 1);
			let t41 = splat(x8.wrapping_add(1u32));
			let t42: R<1> = R([vceqq_u32(t40[0], t41[0])]);
			t31 = R([vbslq_u32(t30[0], t42[0], t31[0])]);
		}
		let mut t43 = Z1;
		let t44: R<1> = R([vandq_u32(live[0], t31[0])]);
		let t45: R<1> = R([vbicq_u32(live[0], t31[0])]);
		{
			t43 = R([vbslq_u32(t44[0], x12[0], t43[0])]);
		}
		{
			t43 = R([vbslq_u32(t45[0], t28[0], t43[0])]);
		}
		res = R([vbslq_u32(live[0], t43[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `merge_encruns_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i943fad2b84313349(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i5b8e940c3e463458(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i5b8e940c3e463458(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `order_seal_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i945306a10887187f(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_136: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ic2162f4df4cdfd21(l, lid0, live, arg0, x1, x2);
	x6_136 = (t0.as_ptr().wrapping_add(136) as *const bool).read_unaligned();
	x7 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_136 {
		t1 = 0u32;
	} else {
		t1 = 1u32;
	}
	res = t1;
	return res;
}

/// `fx_own`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `i128_max`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94c1972bad7abb92(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 16]; 16] {
	let mut live = k;
	let mut res: [[u8; 16]; 16] = [[0u8; 16]; 16];
	let t0 = i6d678aecc7ab6084(l, lid0, live, x0b, x0i, x1b, x1i);
	let t1 = i04fd684fac7dfa1c(l, lid0, live, t0, x1b, x1i, x0b, x0i);
	for j in 0..16 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `ch_span`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94cd209cd5fbea49(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x6 = [[0u8; 200]; 16];
	let [mut x5, mut x7] = [Z1; 2];
	let mut x8 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = Z1;
		return res;
	}
	x5 = Z1;
	let t0 = i974fd6e1d832a64c(l, lid0, live, a1, a0, 0u32, x1, 1u32, x2);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	x7 = i22b83cefbc4407b8(l, lid0, live, x6.as_mut_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vcneq_u32(x7[0], t3[0])]);
		t2 = R([vandq_u32(t2[0], t4[0])]);
		if !any(&t2) { break; }
		let t5 = splat64(a1 as usize as u64);
		let t6 = splat(a0);
		let t7 = splat(4u32);
		x8 = ida951a5a039503cf(l, lid0, t2, t5, t6, x7, t7);
		let t8 = splat(2u32);
		let t9 = ida951a5a039503cf(l, lid0, t2, t5, t6, x7, t8);
		let t10 = eq64(t9, x3);
		let t11: R<1> = R([vandq_u32(t2[0], t10[0])]);
		let mut t12: R<1> = t10;
		if any(&t11) {
			let t13 = splat(3u32);
			let t14 = ida951a5a039503cf(l, lid0, t11, t5, t6, x7, t13);
			let t15 = eq64(t14, x4);
			t12 = R([vbslq_u32(t11[0], t15[0], t12[0])]);
		}
		let t16 = ge64s(x8, splat64(0i64 as u64));
		let t17: R<1> = R([vandq_u32(t12[0], t16[0])]);
		let t18: R<1> = R([x8[0]]);
		let t19 = splat(1u32);
		let t20: R<1> = R([vaddq_u32(t18[0], t19[0])]);
		let t21: R<1> = R([vcgtq_u32(t20[0], x5[0])]);
		let t22: R<1> = R([vandq_u32(t17[0], t21[0])]);
		let t23: R<1> = R([vandq_u32(t2[0], t22[0])]);
		{
			let t24: R<1> = R([x8[0]]);
			let t25: R<1> = R([vaddq_u32(t24[0], t19[0])]);
			x5 = R([vbslq_u32(t23[0], t25[0], x5[0])]);
		}
		let t26: R<1> = R([vandq_u32(t2[0], live[0])]);
		x7 = i22b83cefbc4407b8(l, lid0, t26, x6.as_mut_ptr() as *const u8, 0u32);
	}
	res = x5;
	return res;
}

/// `cache_commit_commit_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94de0586fcc07480(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `merge_encplan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95142186267e703a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i25387e31e9d877d6(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i69f60da5feb217b2(l, lid0, live, t12, (t11.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = ibb398414e703c345(l, lid0, live, t13.as_ptr());
		let t16 = ice8caa1ae42aa2e5(l, lid0, live, t14, t11.as_ptr(), t15);
		let t17 = id7694b18c1ef7a03(l, lid0, live, t11.as_ptr(), t13.as_ptr(), x13, t16.as_ptr());
		id7c6d9b190c6a4fc(l, lid0, live, t17.as_ptr(), x13, arg5);
	}
}

/// `kctx`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i951cd31b1ec4a04a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> [[u8; 16]; 16] {
	let [mut x1_8, mut x1_12] = [Z1; 2];
	let mut x1_0 = Z2;
	let mut live = k;
	let mut res: [[u8; 16]; 16] = [[0u8; 16]; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u64(x0b as *const u8, t1, 64);
	let t2 = addrs_w(x1_0, live);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 64);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t4, 64);
	let mut t5 = [[0u8; 16]; 16];
	let t6 = core::mem::transmute::<R<2>, [u32; 32]>(x1_0);
	let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x1_8);
	let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x1_12);
	for j in 0..16 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t6[16 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); }
	for j in 0..16 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `cd_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95883d5f5c3defea(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(320usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_f16_column`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96485fd35a9b4ee0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 32], x2: u32, x3: R<1>) -> R<1> {
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	let t0 = i4c38b4c45e6147e9(l, lid0, live, x0, &mut (*x1), 40u32);
	let t1: R<1> = R([vmulq_u32(x3[0], t0[0])]);
	let t2 = i506f0f95d092ded8(l, lid0, live, x0, &mut (*x1), 0u32);
	x4 = R([vaddq_u32(t1[0], t2[0])]);
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = i4c38b4c45e6147e9(l, lid0, live, x0, &mut (*x1), 4u32);
	let t4: R<1> = R([vshlq_u32(x3[0], vdupq_n_s32((10u32 & 31) as i32))]);
	let t5: R<1> = R([vsubq_u32(t3[0], t4[0])]);
	let t6 = splat(1024u32);
	x5 = idac1e0f63776b4cc(l, lid0, live, t5, t6);
	let t7 = i506f0f95d092ded8(l, lid0, live, x0, &mut (*x1), x2);
	let t8: R<1> = R([vmulq_u32(x5[0], t7[0])]);
	res = R([vaddq_u32(x4[0], t8[0])]);
	return res;
}

/// `po_estimate`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96bb68d8619f3b76(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<1>, x5: R<2>, x6: &mut R<1>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x18: [R<2>; 3] = [Z2; 3];
	let mut x20: [R<2>; 3] = [Z2; 3];
	let mut x12: u32 = 0;
	let mut x19: u32 = 0;
	let [mut x7, mut x10, mut x11, mut x14, mut x17] = [Z1; 5];
	let [mut x8, mut x9, mut x13, mut x15, mut x16, mut x21] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x7 = ifbbc87708bebc75e(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = splat(3u32);
	(*(core::ptr::addr_of_mut!(*x6) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t0[0], (*(core::ptr::addr_of_mut!(*x6) as *mut [R<1>; 1]))[0].0[0])]);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(x4[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4: R<2>;
		let t5 = bits(&t3);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
			let mut t7 = [0u32; 32];
			let mut t8 = t5;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t6[16 + j] as u64) << 32 | t6[j] as u64, 65536u64);
				let t10: u64 = t9;
				t7[j] = t10 as u32;
				t7[16 + j] = (t10 >> 32) as u32;
			}
			t4 = core::mem::transmute::<[u32; 32], R<2>>(t7);
		} else {
			let t11 = splat64(65536u64);
			t4 = i10d091c8a05d7d02(l, lid0, t3, x5, t11);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t3[0], t4[r], res[r])));
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		x8 = splat64(0u64);
		x10 = t1;
		let t12 = splat(4294967295u32);
		x11 = t12;
		x12 = 0u32;
		let mut t13 = live;
		loop {
			let t14 = splat(x12);
			let t15: R<1> = R([vcltq_u32(t14[0], x7[0])]);
			let t16 = splat(if x12 < 16u32 { u32::MAX } else { 0 });
			let t17: R<1> = R([vandq_u32(t15[0], t16[0])]);
			t13 = R([vandq_u32(t13[0], t17[0])]);
			if !any(&t13) { break; }
			let mut t18 = Z1;
			let t19: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((x12 & 31) as i32)))]);
			let t20 = splat(1u32);
			let t21: R<1> = R([vandq_u32(t19[0], t20[0])]);
			let t22: R<1> = R([vceqq_u32(t21[0], t1[0])]);
			let t23: R<1> = R([vandq_u32(t13[0], t22[0])]);
			if any(&t23) {
				t18 = R([vorrq_u32(t18[0], t23[0])]);
			}
			let t24: R<1> = R([vbicq_u32(vandq_u32(t13[0], live[0]), t18[0])]);
			if any(&t24) {
				x14 = i537ac7fdc85f3e5d(l, lid0, t24, x0, x1b, x1i, x2, x12, &mut x13);
				ic665a6575418501c(l, lid0, t24, a0, x3, x12, &mut x18);
				let t25 = splat(4u32);
				let t26: R<1> = R([vceqq_u32(x14[0], t25[0])]);
				let t27 = splat(5u32);
				let t28: R<1> = R([vceqq_u32(x14[0], t27[0])]);
				let t29: R<1> = R([vorrq_u32(t26[0], t28[0])]);
				let t30: R<1> = R([vandq_u32(t24[0], t29[0])]);
				let mut t31: R<1> = t29;
				if any(&t30) {
					let t32 = i024ba36ed90663af(l, lid0, t30, a0, x3, x12, x13, &mut x15);
					t31 = R([vbslq_u32(t30[0], t32[0], t31[0])]);
				}
				let t33: R<1> = R([vandq_u32(t24[0], t31[0])]);
				{
					let t34: R<2>;
					let t35 = bits(&t33);
					if t35.count_ones() <= 2 {
						let t36 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
						let mut t37 = [0u32; 32];
						let mut t38 = t35;
						while t38 != 0 {
							let j = t38.trailing_zeros() as usize;
							t38 &= t38 - 1;
							let t39 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t36[16 + j] as u64) << 32 | t36[j] as u64, 65536u64);
							let t40: u64 = t39;
							t37[j] = t40 as u32;
							t37[16 + j] = (t40 >> 32) as u32;
						}
						t34 = core::mem::transmute::<[u32; 32], R<2>>(t37);
					} else {
						let t41 = splat64(65536u64);
						t34 = i10d091c8a05d7d02(l, lid0, t33, x15, t41);
					}
					x16 = R(core::array::from_fn(|r| vbslq_u32(t33[0], t34[r], x16[r])));
					x17 = R([vbslq_u32(t33[0], t20[0], x17[0])]);
				}
				let t42: R<1> = R([vbicq_u32(t24[0], t31[0])]);
				{
					let t43 = eq64(x18[0], splat64(0u64));
					let t44: R<1> = R([vandq_u32(t42[0], t43[0])]);
					{
						let t45: R<2>;
						let t46 = bits(&t44);
						if t46.count_ones() <= 2 {
							let t47 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
							let mut t48 = [0u32; 32];
							let mut t49 = t46;
							while t49 != 0 {
								let j = t49.trailing_zeros() as usize;
								t49 &= t49 - 1;
								let t50 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t47[16 + j] as u64) << 32 | t47[j] as u64, 65536u64);
								let t51: u64 = t50;
								t48[j] = t51 as u32;
								t48[16 + j] = (t51 >> 32) as u32;
							}
							t45 = core::mem::transmute::<[u32; 32], R<2>>(t48);
						} else {
							let t52 = splat64(65536u64);
							t45 = i10d091c8a05d7d02(l, lid0, t44, x5, t52);
						}
						x16 = R(core::array::from_fn(|r| vbslq_u32(t44[0], t45[r], x16[r])));
						x17 = R([vbslq_u32(t44[0], t25[0], x17[0])]);
					}
					let t53: R<1> = R([vbicq_u32(t42[0], t43[0])]);
					{
						let t54: R<2>;
						let t55 = bits(&t53);
						if t55.count_ones() <= 2 {
							let t56 = core::mem::transmute::<R<2>, [u32; 32]>(x18[2]);
							let mut t57 = [0u32; 32];
							let mut t58 = t55;
							while t58 != 0 {
								let j = t58.trailing_zeros() as usize;
								t58 &= t58 - 1;
								let t59 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t56[16 + j] as u64) << 32 | t56[j] as u64, 65536u64);
								let t60: u64 = t59;
								t57[j] = t60 as u32;
								t57[16 + j] = (t60 >> 32) as u32;
							}
							t54 = core::mem::transmute::<[u32; 32], R<2>>(t57);
						} else {
							let t61 = splat64(65536u64);
							t54 = i10d091c8a05d7d02(l, lid0, t53, x18[2], t61);
						}
						let (mut t62xl, mut t62xh, mut t62yl, mut t62yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
						vst1q_u32(t62xl.as_mut_ptr().add(0), t54[0]); vst1q_u32(t62xh.as_mut_ptr().add(0), t54[1]); vst1q_u32(t62yl.as_mut_ptr().add(0), x18[0][0]); vst1q_u32(t62yh.as_mut_ptr().add(0), x18[0][1]);
						for j in 0..16 { let q = (((t62xh[j] as u64) << 32 | t62xl[j] as u64) as u64).checked_div(((t62yh[j] as u64) << 32 | t62yl[j] as u64) as u64).unwrap_or(0) as u64; t62xl[j] = q as u32; t62xh[j] = (q >> 32) as u32; }
						let t63: R<1> = R([vld1q_u32(t62xl.as_ptr().add(0))]);
						let t64: R<1> = R([vld1q_u32(t62xh.as_ptr().add(0))]);
						let t65 = cat_w(t63, t64);
						x16 = R(core::array::from_fn(|r| vbslq_u32(t53[0], t65[r], x16[r])));
						let t66 = splat(2u32);
						x17 = R([vbslq_u32(t53[0], t66[0], x17[0])]);
					}
				}
				let t67: R<1> = R([vceqq_u32(x11[0], t12[0])]);
				let t68 = lt64(x16, x8);
				let t69: R<1> = R([vorrq_u32(t67[0], t68[0])]);
				let t70: R<1> = R([vandq_u32(t24[0], t69[0])]);
				{
					x8 = R(core::array::from_fn(|r| vbslq_u32(t70[0], x16[r], x8[r])));
					x10 = R([vbslq_u32(t70[0], x17[0], x10[0])]);
					let t71 = splat(x12);
					x11 = R([vbslq_u32(t70[0], t71[0], x11[0])]);
				}
			}
			let t72: R<1> = R([vandq_u32(t13[0], live[0])]);
			let t73 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		x9 = x8;
		(*(core::ptr::addr_of_mut!(*x6) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x10[0], (*(core::ptr::addr_of_mut!(*x6) as *mut [R<1>; 1]))[0].0[0])]);
		x19 = 0u32;
		let mut t74 = live;
		loop {
			let t75 = splat(x19);
			let t76: R<1> = R([vcltq_u32(t75[0], x7[0])]);
			let t77 = splat(if x19 < 16u32 { u32::MAX } else { 0 });
			let t78: R<1> = R([vandq_u32(t76[0], t77[0])]);
			t74 = R([vandq_u32(t74[0], t78[0])]);
			if !any(&t74) { break; }
			let mut t79 = Z1;
			let t80: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((x19 & 31) as i32)))]);
			let t81 = splat(1u32);
			let t82: R<1> = R([vandq_u32(t80[0], t81[0])]);
			let t83: R<1> = R([vceqq_u32(t82[0], t1[0])]);
			let t84 = splat(x19);
			let t85: R<1> = R([vceqq_u32(t84[0], x11[0])]);
			let t86: R<1> = R([vorrq_u32(t83[0], t85[0])]);
			let t87: R<1> = R([vandq_u32(t74[0], t86[0])]);
			if any(&t87) {
				t79 = R([vorrq_u32(t79[0], t87[0])]);
			}
			let t88: R<1> = R([vbicq_u32(vandq_u32(t74[0], live[0]), t79[0])]);
			if any(&t88) {
				ic665a6575418501c(l, lid0, t88, a0, x3, x19, &mut x20);
				x21 = x20[1];
				let t89 = lt64(splat64(1u64), x21);
				let mut t90 = Z2;
				let t91: R<1> = R([vandq_u32(t88[0], t89[0])]);
				let t92: R<1> = R([vbicq_u32(t88[0], t89[0])]);
				{
					t90 = R(core::array::from_fn(|r| vbslq_u32(t91[0], x21[r], t90[r])));
				}
				{
					let t93 = splat64(1u64);
					t90 = R(core::array::from_fn(|r| vbslq_u32(t92[0], t93[r], t90[r])));
				}
				let (mut t94xl, mut t94xh, mut t94yl, mut t94yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
				vst1q_u32(t94xl.as_mut_ptr().add(0), x9[0]); vst1q_u32(t94xh.as_mut_ptr().add(0), x9[1]); vst1q_u32(t94yl.as_mut_ptr().add(0), t90[0]); vst1q_u32(t94yh.as_mut_ptr().add(0), t90[1]);
				for j in 0..16 { let q = (((t94xh[j] as u64) << 32 | t94xl[j] as u64) as u64).checked_div(((t94yh[j] as u64) << 32 | t94yl[j] as u64) as u64).unwrap_or(0) as u64; t94xl[j] = q as u32; t94xh[j] = (q >> 32) as u32; }
				let t95: R<1> = R([vld1q_u32(t94xl.as_ptr().add(0))]);
				let t96: R<1> = R([vld1q_u32(t94xh.as_ptr().add(0))]);
				let t97 = cat_w(t95, t96);
				x9 = R(core::array::from_fn(|r| vbslq_u32(t88[0], t97[r], x9[r])));
			}
			let t98: R<1> = R([vandq_u32(t74[0], live[0])]);
			let t99 = x19;
			x19 = x19.wrapping_add(1u32);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], x9[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `cache_sizes`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `intern_scan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i971cc3da7f7b099a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ibd03912201acf7ca(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ibd03912201acf7ca(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `clif_rel_key_mix`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `probe_of2`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i974fd6e1d832a64c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: R<2>, x4: u32, x5: R<2>) -> [[u8; 200]; 16] {
	let mut x6 = [[0u8; 200]; 16];
	let mut live = k;
	let mut res: [[u8; 200]; 16] = [[0u8; 200]; 16];
	if !any(&live) { return res; }
	let t0 = i4f31f119f8080060(l, lid0, live, x0, x1);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t1[j] != 0 { core::ptr::copy(t0.as_ptr(), ((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	let t2 = splat(2u32);
	let t3 = iota(0u32);
	let t4 = words1(t3);
	stj_u32(live, t2, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t4[j] as usize * 200));
	let t5 = splat64((x2 as u64) | (x4 as u64).wrapping_shl(4u64 as u32));
	let t6 = words1(t3);
	stj_u64(live, t5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t6[j] as usize * 200));
	let t7 = words1(t3);
	stj_u64(live, x3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t7[j] as usize * 200));
	let t8 = words1(t3);
	stj_u64(live, x5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t8[j] as usize * 200));
	for j in 0..16 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `po_subset`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `k0_text`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97b09f2a8134fd28(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 37], x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = idf11481dc9cc4bc3(l, lid0, live, &mut (*x0), x1);
	res = cat_w(lo(t0), Z1);
	return res;
}

/// `runs_net_at`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97e47de068cd17ae(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	let t0 = ibe37619447d73233(l, lid0, live, x0);
	let t1 = ic6a60a85d1b7b2a5(l, lid0, live, t0.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize));
	res = t1 as i32;
	return res;
}

/// `wv_xval`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i980a4da9a986ac37(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3: R<1> = R([x1[0]]);
	let t4 = t2 + cat_w(t3, Z1);
	let t5 = lda_u32(t4, live);
	let t6 = splat(2u32);
	let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
	let mut t8 = Z2;
	let t9: R<1> = R([vandq_u32(live[0], t7[0])]);
	let t10: R<1> = R([vbicq_u32(live[0], t7[0])]);
	if any(&t9) {
		let t11 = ix_on(t9, t0);
		let t12 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t11, 120);
		let t13 = splat(4u32);
		let t14: R<1> = R([vaddq_u32(x1[0], t13[0])]);
		let t15: R<1> = R([t14[0]]);
		let t16 = t12 + cat_w(t15, Z1);
		let t17 = lda_u32(t16, t9);
		let t18 = id41f4a188e54e889(l, lid0, t9, x0b, x0i, t17);
		t8 = R(core::array::from_fn(|r| vbslq_u32(t9[0], t18[r], t8[r])));
	}
	if any(&t10) {
		let t19 = ix_on(t10, t0);
		let t20 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t19, 120);
		let t21: R<2>;
		let t22 = bits(&t10);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<2>, [u32; 32]>(t20);
			let t24 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t25 = [0u32; 32];
			let mut t26 = t22;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = idc02e0ed499a2234(l, lid0, splat(u32::MAX), ((t23[16 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j]);
				let t28: u64 = t27 as u64;
				t25[j] = t28 as u32;
				t25[16 + j] = (t28 >> 32) as u32;
			}
			t21 = core::mem::transmute::<[u32; 32], R<2>>(t25);
		} else {
			t21 = i6b87902b078cd66c(l, lid0, t10, t20, x1);
		}
		t8 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t21[r], t8[r])));
	}
	res = t8;
	return res;
}

/// `bloom_x`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `clif_rel_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98735690a6c407b9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u64) -> R<2> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u8 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u8 = 0;
	let mut x19: u8 = 0;
	let mut x20: u8 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u64 = 0;
	let mut x26: u32 = 0;
	let mut x27: u8 = 0;
	let mut x28: u8 = 0;
	let mut x29: u8 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x9, mut x37, mut x38, mut x42, mut x43] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = 0u32;
	x6 = 0u32;
	x7 = 0u32;
	x8 = 0u32;
	x9 = splat64(0u64);
	x10 = 0u32;
	x11 = 0u32;
	x12 = 0u32;
	x13 = 0u64;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4 as u32;
	x14 = (x0.wrapping_add((x5.wrapping_add(144u32) as u64) as usize) as *const u64).read_unaligned();
	x15 = (x14 != 0u64) as u8;
	if ((((x15) as i32)) != (0i32)) {
		x16 = x5;
		x10 = x16;
		't0: loop {
			if !(1i32 != 0) { break; }
			't1: {
				x17 = (x0.wrapping_add((x10.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
				x13 = (x0.wrapping_add((x10.wrapping_add(144u32) as u64) as usize) as *const u64).read_unaligned();
				x18 = (x6 < x17) as u8;
				x19 = (x13 != 0u64) as u8;
				x20 = ((x18 as i32) & (x19 as i32)) as u8;
				if ((((x20) as i32)) != (0i32)) {
					x21 = (x0.wrapping_add((x10.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
					x22 = x21 & 64u32;
					let t2: u32;
					if ((x22) != (0u32)) {
						t2 = x8;
					} else {
						t2 = x10;
					}
					x23 = t2;
					x24 = x23.wrapping_add(x13 as u32);
					x25 = (x0.wrapping_add((x10.wrapping_add(152u32) as u64) as usize) as *const u64).read_unaligned();
					x26 = (x0.wrapping_add((x10.wrapping_add(160u32) as u64) as usize) as *const u32).read_unaligned();
					x27 = (x25 != 0u64) as u8;
					x28 = (x6 < x26) as u8;
					x29 = ((x27 as i32) & (x28 as i32)) as u8;
					x30 = x10.wrapping_add(x25 as u32);
					let t3: u32;
					if ((((x29) as i32)) != (0i32)) {
						t3 = x30;
					} else {
						t3 = x24;
					}
					x31 = t3;
					x32 = x31;
					x10 = x32;
					break 't1;
				} else {
					x33 = x10;
					x34 = x17;
					x11 = x33;
					x12 = x34;
					break 't0;
				}
			}
		}
		x35 = x6.wrapping_sub(x12);
		x36 = x11.wrapping_add(40u32);
		x37 = i5dc4dbab765c1694(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		x39 = (x0.wrapping_add((x5.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
		x40 = x6.wrapping_sub(x39);
		x41 = x5.wrapping_add(40u32);
		x42 = i5dc4dbab765c1694(l, lid0, live, x0, x41, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

