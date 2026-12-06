//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_lower`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c86e7e3bd0ed426(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<1>, x5: *const u8, x6: R<1>, x7: bool) -> R<1> {
	let mut x8 = [[0u8; 56]; 8];
	let mut x21: u32 = 0;
	let mut x29: u32 = 0;
	let mut x35: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x42: u32 = 0;
	let mut x56: u32 = 0;
	let mut x64: u32 = 0;
	let mut x77: u32 = 0;
	let mut x85: u32 = 0;
	let [mut x11, mut x12, mut x14, mut x15, mut x19, mut x20, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x31, mut x32, mut x33, mut x34, mut x36, mut x37, mut x41, mut x43, mut x44, mut x49, mut x50, mut x51, mut x52, mut x53, mut x54, mut x55, mut x58, mut x59, mut x60, mut x61, mut x62, mut x63, mut x65, mut x66, mut x67, mut x68, mut x69, mut x71, mut x72, mut x73, mut x74, mut x75, mut x76, mut x79, mut x80, mut x81, mut x82, mut x83, mut x84, mut x87, mut x88, mut x89, mut x90] = [Z1; 55];
	let [mut x9, mut x10, mut x13, mut x16, mut x17, mut x18, mut x27, mut x30, mut x45, mut x46, mut x47, mut x48, mut x57, mut x70, mut x78, mut x86] = [Z2; 16];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(56))]);
	let t2: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(56))]);
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	let t6 = iead2854e7abc13f0(l, lid0, live, x0, x1, x2, x3, t5);
	let t7: R<1> = R([vmvnq_u32(t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		let t9 = Z1;
		res = R([vbslq_u32(t8[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		x9 = ld_u64((x8.as_mut_ptr() as *const u8) as *const u8, t10, 56);
		let t11 = ix_on(live, t0);
		x10 = ld_u64((x8.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t11, 56);
		let t12 = ix_on(live, t0);
		x11 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t12, 56);
		x12 = ic3c7275db1ca9f10(l, lid0, live, x0, x1, x9, x10);
		let t13: R<2>;
		let t14 = bits(&live);
		if t14.count_ones() <= 2 {
			let mut t15 = [0u32; 16];
			let mut t16 = t14;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17: *const u8 = ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
				let t18 = i4342e5dcb58e215a(l, lid0, x1, t17);
				let t19: u64 = t18 as u64;
				t15[j] = t19 as u32;
				t15[8 + j] = (t19 >> 32) as u32;
			}
			t13 = core::mem::transmute::<[u32; 16], R<2>>(t15);
		} else {
			t13 = i2fa90781a53aff27(l, lid0, live, x1, x8.as_mut_ptr() as *const u8, 0u32);
		}
		x13 = t13;
		x14 = ife9ec0d63de61b63(l, lid0, live, x0, x1, x8.as_mut_ptr() as *const u8, 0u32);
		let t20: R<1>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let mut t22 = [0u32; 8];
			let mut t23 = t21;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24: *const u8 = ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
				let t25 = idf96ffcdaae2c774(l, lid0, x1, t24);
				t22[j] = t25;
			}
			t20 = core::mem::transmute::<[u32; 8], R<1>>(t22);
		} else {
			t20 = i3dae4396a8b52965(l, lid0, live, x1, x8.as_mut_ptr() as *const u8, 0u32);
		}
		x15 = t20;
		let t26: R<2>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let mut t28 = [0u32; 16];
			let mut t29 = t27;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 26u32);
				let t31: u64 = t30 as u64;
				t28[j] = t31 as u32;
				t28[8 + j] = (t31 >> 32) as u32;
			}
			t26 = core::mem::transmute::<[u32; 16], R<2>>(t28);
		} else {
			let t32 = i33c18fc931fb820f(l, lid0, live, x1, 26u32);
			t26 = splat64(t32 as u64);
		}
		x16 = t26;
		let t33: R<2>;
		let t34 = bits(&live);
		if t34.count_ones() <= 2 {
			let mut t35 = [0u32; 16];
			let mut t36 = t34;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 25u32);
				let t38: u64 = t37 as u64;
				t35[j] = t38 as u32;
				t35[8 + j] = (t38 >> 32) as u32;
			}
			t33 = core::mem::transmute::<[u32; 16], R<2>>(t35);
		} else {
			let t39 = i33c18fc931fb820f(l, lid0, live, x1, 25u32);
			t33 = splat64(t39 as u64);
		}
		x17 = t33;
		let t40: R<2>;
		let t41 = bits(&live);
		if t41.count_ones() <= 2 {
			let mut t42 = [0u32; 16];
			let mut t43 = t41;
			while t43 != 0 {
				let j = t43.trailing_zeros() as usize;
				t43 &= t43 - 1;
				let t44 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 27u32);
				let t45: u64 = t44 as u64;
				t42[j] = t45 as u32;
				t42[8 + j] = (t45 >> 32) as u32;
			}
			t40 = core::mem::transmute::<[u32; 16], R<2>>(t42);
		} else {
			let t46 = i33c18fc931fb820f(l, lid0, live, x1, 27u32);
			t40 = splat64(t46 as u64);
		}
		x18 = t40;
		let t47 = splat(4294967295u32);
		x19 = t47;
		let t48 = Z1;
		x20 = t48;
		x21 = 0u32;
		let mut t49 = live;
		loop {
			let t50 = splat(x21);
			let t51: R<1> = R([vcltq_u32(t50[0], x11[0])]);
			t49 = R([vandq_u32(t49[0], t51[0])]);
			if !any(&t49) { break; }
			let t52 = splat64(x1 as usize as u64);
			let t53 = splat(x21);
			let t54 = i46561ee2326a7aac(l, lid0, t49, x0, t52, x8.as_mut_ptr() as *const u8, 0u32, t53);
			let t55 = splat64(x1 as usize as u64);
			let t56 = i9aec6ffaeb57f43e(l, lid0, t49, x0, t55, x8.as_mut_ptr() as *const u8, 0u32, t54);
			let t57: R<1>;
			let t58 = bits(&t49);
			if t58.count_ones() <= 2 {
				let t59 = core::mem::transmute::<R<2>, [u32; 16]>(t56);
				let mut t60 = [0u32; 8];
				let mut t61 = t58;
				while t61 != 0 {
					let j = t61.trailing_zeros() as usize;
					t61 &= t61 - 1;
					let t62 = i2010b12be95456c5(l, lid0, splat(u32::MAX), x1, ((t59[8 + j] as u64) << 32 | t59[j] as u64) as i64);
					t60[j] = if t62 { u32::MAX } else { 0 };
				}
				t57 = core::mem::transmute::<[u32; 8], R<1>>(t60);
			} else {
				let t63 = splat64(x1 as usize as u64);
				t57 = idc24d06265ef9807(l, lid0, t49, t63, t56);
			}
			let t64: R<1> = R([vmvnq_u32(t57[0])]);
			let t65: R<1> = R([vandq_u32(t49[0], t64[0])]);
			if any(&t65) {
				let t66 = x20;
				x20 = R([vsubq_u32(x20[0], t65[0])]);
				let t67 = ix_on(t65, t0);
				let t68 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t67, 56);
				let t69: R<1> = R([vcgtq_u32(t68[0], t48[0])]);
				let t70 = ix_on(t65, t0);
				let t71 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t70, 56);
				let t72: R<1> = R([vceqq_u32(x20[0], t71[0])]);
				let t73: R<1> = R([vandq_u32(t69[0], t72[0])]);
				let t74: R<1> = R([vandq_u32(t65[0], t73[0])]);
				{
					let t75 = splat(x21);
					x19 = R([vbslq_u32(t74[0], t75[0], x19[0])]);
				}
			}
			let t76: R<1> = R([vandq_u32(t49[0], live[0])]);
			let t77 = x21;
			x21 = x21.wrapping_add(1u32);
		}
		let t78 = ix_on(live, t0);
		let t79 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t78, 56);
		let t80: R<1> = R([vceqq_u32(t79[0], t48[0])]);
		let t81: R<1> = R([vmvnq_u32(x12[0])]);
		let t82: R<1> = R([vandq_u32(t80[0], t81[0])]);
		let t83 = ix_on(live, t0);
		let t84 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t83, 56);
		let t85 = splat(1u32);
		let t86: R<1> = R([vaddq_u32(x20[0], t85[0])]);
		let t87: R<1> = R([vceqq_u32(t84[0], t86[0])]);
		x22 = R([vandq_u32(t82[0], t87[0])]);
		let t88: R<1> = R([x9[0]]);
		let t89: R<1> = R([vaddq_u32(x4[0], t48[0])]);
		let t90 = words1(t89);
		stj_u32(live, t88, |j| (x1 as *mut u8).add(t90[j] as usize * 1));
		let t91: R<1> = R([x10[0]]);
		let t92 = splat(4u32);
		let t93: R<1> = R([vaddq_u32(x4[0], t92[0])]);
		let t94 = words1(t93);
		stj_u32(live, t91, |j| (x1 as *mut u8).add(t94[j] as usize * 1));
		let t95: R<1> = R([x13[0]]);
		let t96 = splat(8u32);
		let t97: R<1> = R([vaddq_u32(x4[0], t96[0])]);
		let t98 = words1(t97);
		stj_u32(live, t95, |j| (x1 as *mut u8).add(t98[j] as usize * 1));
		let t99 = ida30069fe7bd5c1b(l, lid0, live, x0, x9);
		let t100 = splat(12u32);
		let t101: R<1> = R([vaddq_u32(x4[0], t100[0])]);
		let t102 = words1(t101);
		stj_u32(live, t99, |j| (x1 as *mut u8).add(t102[j] as usize * 1));
		let t103 = splat(16u32);
		let t104: R<1> = R([vaddq_u32(x4[0], t103[0])]);
		let t105 = words1(t104);
		stj_u32(live, x19, |j| (x1 as *mut u8).add(t105[j] as usize * 1));
		let mut t106 = Z1;
		let t107: R<1> = R([vandq_u32(live[0], x12[0])]);
		let t108: R<1> = R([vbicq_u32(live[0], x12[0])]);
		{
			t106 = R([vbslq_u32(t107[0], t48[0], t106[0])]);
		}
		{
			let mut t109 = Z1;
			let t110: R<1> = R([vandq_u32(t108[0], x22[0])]);
			let t111: R<1> = R([vbicq_u32(t108[0], x22[0])]);
			{
				let t112 = splat(2u32);
				t109 = R([vbslq_u32(t110[0], t112[0], t109[0])]);
			}
			{
				t109 = R([vbslq_u32(t111[0], t85[0], t109[0])]);
			}
			t106 = R([vbslq_u32(t108[0], t109[0], t106[0])]);
		}
		x23 = t106;
		let t113 = ix_on(live, t0);
		let t114 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t113, 56);
		let t115: R<1> = R([vceqq_u32(t114[0], t85[0])]);
		let t116: R<1> = R([vandq_u32(live[0], t115[0])]);
		{
			let mut t117 = Z1;
			let t118: R<1> = R([vandq_u32(t116[0], x12[0])]);
			let t119: R<1> = R([vbicq_u32(t116[0], x12[0])]);
			{
				let t120 = splat(5u32);
				t117 = R([vbslq_u32(t118[0], t120[0], t117[0])]);
			}
			{
				let t121 = splat(3u32);
				t117 = R([vbslq_u32(t119[0], t121[0], t117[0])]);
			}
			x23 = R([vbslq_u32(t116[0], t117[0], x23[0])]);
		}
		let t122 = ix_on(live, t0);
		let t123 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t122, 56);
		let t124 = splat(2u32);
		let t125: R<1> = R([vceqq_u32(t123[0], t124[0])]);
		let t126: R<1> = R([vandq_u32(live[0], t125[0])]);
		{
			let mut t127 = Z1;
			let t128: R<1> = R([vandq_u32(t126[0], x12[0])]);
			let t129: R<1> = R([vbicq_u32(t126[0], x12[0])]);
			{
				let t130 = splat(6u32);
				t127 = R([vbslq_u32(t128[0], t130[0], t127[0])]);
			}
			{
				t127 = R([vbslq_u32(t129[0], t92[0], t127[0])]);
			}
			x23 = R([vbslq_u32(t126[0], t127[0], x23[0])]);
		}
		let t131 = splat(20u32);
		let t132: R<1> = R([vaddq_u32(x4[0], t131[0])]);
		let t133 = words1(t132);
		stj_u32(live, x23, |j| (x1 as *mut u8).add(t133[j] as usize * 1));
		let mut t134 = Z1;
		let t135: R<1> = R([vandq_u32(live[0], x22[0])]);
		let t136: R<1> = R([vbicq_u32(live[0], x22[0])]);
		{
			t134 = R([vbslq_u32(t135[0], t85[0], t134[0])]);
		}
		{
			t134 = R([vbslq_u32(t136[0], t48[0], t134[0])]);
		}
		let t137: R<1> = R([vaddq_u32(x11[0], t134[0])]);
		let t138 = splat(24u32);
		let t139: R<1> = R([vaddq_u32(x4[0], t138[0])]);
		let t140 = words1(t139);
		stj_u32(live, t137, |j| (x1 as *mut u8).add(t140[j] as usize * 1));
		let t141 = splat(28u32);
		let t142: R<1> = R([vaddq_u32(x4[0], t141[0])]);
		let t143 = words1(t142);
		stj_u32(live, t48, |j| (x1 as *mut u8).add(t143[j] as usize * 1));
		let t144 = splat(32u32);
		let t145: R<1> = R([vaddq_u32(x4[0], t144[0])]);
		let t146 = words1(t145);
		stj_u32(live, x14, |j| (x1 as *mut u8).add(t146[j] as usize * 1));
		let t147 = splat(36u32);
		let t148: R<1> = R([vaddq_u32(x4[0], t147[0])]);
		let t149 = words1(t148);
		stj_u32(live, x2, |j| (x1 as *mut u8).add(t149[j] as usize * 1));
		let t150 = splat(40u32);
		let t151: R<1> = R([vaddq_u32(x4[0], t150[0])]);
		let t152 = words1(t151);
		stj_u32(live, x3, |j| (x1 as *mut u8).add(t152[j] as usize * 1));
		let t153 = splat(44u32);
		let t154: R<1> = R([vaddq_u32(x4[0], t153[0])]);
		let t155 = words1(t154);
		stj_u32(live, t48, |j| (x1 as *mut u8).add(t155[j] as usize * 1));
		x24 = t100;
		x25 = t48;
		x26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x27 = splat64(0u64);
		let t156: R<1> = R([vandq_u32(live[0], x22[0])]);
		if any(&t156) {
			let t157: R<1> = R([vmulq_u32(t92[0], x24[0])]);
			let t158: R<1> = R([vaddq_u32(x4[0], t157[0])]);
			let t159 = splat(7u32);
			let t160 = words1(t158);
			stj_u32(t156, t159, |j| (x1 as *mut u8).add(t160[j] as usize * 1));
			let t161: R<1> = R([x13[0]]);
			let t162: R<1> = R([vaddq_u32(x24[0], t85[0])]);
			let t163: R<1> = R([vmulq_u32(t92[0], t162[0])]);
			let t164: R<1> = R([vaddq_u32(x4[0], t163[0])]);
			let t165 = words1(t164);
			stj_u32(t156, t161, |j| (x1 as *mut u8).add(t165[j] as usize * 1));
			let t166: R<1> = R([vaddq_u32(x24[0], t124[0])]);
			let t167: R<1> = R([vmulq_u32(t92[0], t166[0])]);
			let t168: R<1> = R([vaddq_u32(x4[0], t167[0])]);
			let t169 = words1(t168);
			stj_u32(t156, x14, |j| (x1 as *mut u8).add(t169[j] as usize * 1));
			let t170 = splat(3u32);
			let t171: R<1> = R([vaddq_u32(x24[0], t170[0])]);
			let t172: R<1> = R([vmulq_u32(t92[0], t171[0])]);
			let t173: R<1> = R([vaddq_u32(x4[0], t172[0])]);
			let t174 = splat(511u32);
			let t175 = words1(t173);
			stj_u32(t156, t174, |j| (x1 as *mut u8).add(t175[j] as usize * 1));
			let t176: R<1> = R([vaddq_u32(x24[0], t92[0])]);
			let t177: R<1> = R([vmulq_u32(t92[0], t176[0])]);
			let t178: R<1> = R([vaddq_u32(x4[0], t177[0])]);
			let t179 = words1(t178);
			stj_u32(t156, t47, |j| (x1 as *mut u8).add(t179[j] as usize * 1));
			let t180 = splat(5u32);
			let t181: R<1> = R([vaddq_u32(x24[0], t180[0])]);
			let t182: R<1> = R([vmulq_u32(t92[0], t181[0])]);
			let t183: R<1> = R([vaddq_u32(x4[0], t182[0])]);
			let t184 = words1(t183);
			stj_u32(t156, t47, |j| (x1 as *mut u8).add(t184[j] as usize * 1));
			let t185 = splat(6u32);
			let t186: R<1> = R([vaddq_u32(x24[0], t185[0])]);
			let t187: R<1> = R([vmulq_u32(t92[0], t186[0])]);
			let t188: R<1> = R([vaddq_u32(x4[0], t187[0])]);
			let t189 = words1(t188);
			stj_u32(t156, t48, |j| (x1 as *mut u8).add(t189[j] as usize * 1));
			x28 = t48;
			x29 = 0u32;
			let mut t190 = t156;
			loop {
				let t191 = splat(x29);
				let t192: R<1> = R([vcltq_u32(t191[0], x14[0])]);
				t190 = R([vandq_u32(t190[0], t192[0])]);
				if !any(&t190) { break; }
				let t193 = x8.as_mut_ptr() as *const u8;
				x31 = i0bdb27d0700496bf(l, lid0, t190, x0, x1, t193, 0u32, x29, &mut x30);
				x32 = t48;
				let t194: R<1> = R([vaddq_u32(x24[0], t96[0])]);
				let t195 = splat(4u32.wrapping_mul(x29));
				x33 = R([vaddq_u32(t194[0], t195[0])]);
				let t196: R<1> = R([vmulq_u32(t92[0], x33[0])]);
				let t197: R<1> = R([vaddq_u32(x4[0], t196[0])]);
				let t198 = words1(t197);
				stj_u32(t190, t48, |j| (x1 as *mut u8).add(t198[j] as usize * 1));
				let t199: R<1> = R([vceqq_u32(x31[0], t85[0])]);
				let t200: R<1> = R([vandq_u32(t190[0], t199[0])]);
				if any(&t200) {
					let t201: R<1>;
					let t202 = bits(&t200);
					if t202.count_ones() <= 2 {
						let t203 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
						let t204 = core::mem::transmute::<R<1>, [u32; 8]>(x33);
						let t205 = core::mem::transmute::<R<2>, [u32; 16]>(x30);
						let mut t206 = [0u32; 8];
						let mut t207 = t202;
						while t207 != 0 {
							let j = t207.trailing_zeros() as usize;
							t207 &= t207 - 1;
							let t208 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t203[j], t204[j], ((t205[8 + j] as u64) << 32 | t205[j] as u64) as i64);
							t206[j] = t208;
						}
						t201 = core::mem::transmute::<[u32; 8], R<1>>(t206);
					} else {
						t201 = i942dc814623c258a(l, lid0, t200, x1, x4, x33, x30);
					}
					x34 = t201;
					let t209: R<1> = R([vcneq_u32(x34[0], t47[0])]);
					let t210: R<1> = R([vandq_u32(t200[0], t209[0])]);
					if any(&t210) {
						x31 = R([vbslq_u32(t210[0], t170[0], x31[0])]);
						let t211: R<1> = R([vaddq_u32(x34[0], t85[0])]);
						let t212: R<1> = R([vmulq_u32(t92[0], t211[0])]);
						let t213: R<1> = R([vaddq_u32(x4[0], t212[0])]);
						let t214 = ix_on(t210, t213);
						let t215 = ld_u32(x1 as *const u8, t214, 1);
						x32 = R([vbslq_u32(t210[0], t215[0], x32[0])]);
					}
					let t216: R<1> = R([vbicq_u32(t200[0], t209[0])]);
					{
						let t217: R<1>;
						let t218 = bits(&t216);
						if t218.count_ones() <= 2 {
							let mut t219 = [0u32; 8];
							let mut t220 = t218;
							while t220 != 0 {
								let j = t220.trailing_zeros() as usize;
								t220 &= t220 - 1;
								let t221 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 0u32, 254u32, x29);
								t219[j] = t221;
							}
							t217 = core::mem::transmute::<[u32; 8], R<1>>(t219);
						} else {
							let t222 = ia74b283322bfa4b0(l, lid0, t216, 0u32, 254u32, x29);
							t217 = splat(t222);
						}
						x32 = R([vbslq_u32(t216[0], t217[0], x32[0])]);
					}
				}
				let t223: R<1> = R([vbicq_u32(t190[0], t199[0])]);
				if any(&t223) {
					let t224: R<1> = R([vceqq_u32(x31[0], t185[0])]);
					let t225: R<1> = R([vandq_u32(t223[0], t224[0])]);
					{
						res = R([vbslq_u32(t225[0], t185[0], res[0])]);
						live = R([vbicq_u32(live[0], t225[0])]);
					}
					let t226: R<1> = R([vbicq_u32(t223[0], t224[0])]);
					if any(&t226) {
						let t227: R<1> = R([vceqq_u32(x31[0], t48[0])]);
						let t228: R<1> = R([vandq_u32(t226[0], t227[0])]);
						{
							res = R([vbslq_u32(t228[0], t96[0], res[0])]);
							live = R([vbicq_u32(live[0], t228[0])]);
						}
					}
				}
				let t229: R<1> = R([vandq_u32(t190[0], live[0])]);
				if any(&t229) {
					let t230: R<1> = R([vceqq_u32(x31[0], t92[0])]);
					let t231: R<1> = R([vceqq_u32(x31[0], t180[0])]);
					let t232: R<1> = R([vorrq_u32(t230[0], t231[0])]);
					let t233: R<1> = R([vandq_u32(t229[0], t232[0])]);
					{
						let t234 = splat(1u32.wrapping_shl(x29 as u32));
						let t235: R<1> = R([vorrq_u32(x28[0], t234[0])]);
						x28 = R([vbslq_u32(t233[0], t235[0], x28[0])]);
					}
					let t236: R<1> = R([vmulq_u32(t92[0], x33[0])]);
					let t237: R<1> = R([vaddq_u32(x4[0], t236[0])]);
					let t238 = words1(t237);
					stj_u32(t229, x31, |j| (x1 as *mut u8).add(t238[j] as usize * 1));
					let t239: R<1> = R([vaddq_u32(x33[0], t85[0])]);
					let t240: R<1> = R([vmulq_u32(t92[0], t239[0])]);
					let t241: R<1> = R([vaddq_u32(x4[0], t240[0])]);
					let t242 = words1(t241);
					stj_u32(t229, x32, |j| (x1 as *mut u8).add(t242[j] as usize * 1));
					let t243: R<1> = R([x30[0]]);
					let t244: R<1> = R([vaddq_u32(x33[0], t124[0])]);
					let t245: R<1> = R([vmulq_u32(t92[0], t244[0])]);
					let t246: R<1> = R([vaddq_u32(x4[0], t245[0])]);
					let t247 = words1(t246);
					stj_u32(t229, t243, |j| (x1 as *mut u8).add(t247[j] as usize * 1));
					let t248 = shr64(x30, 32u64 as u32);
					let t249: R<1> = R([t248[0]]);
					let t250: R<1> = R([vaddq_u32(x33[0], t170[0])]);
					let t251: R<1> = R([vmulq_u32(t92[0], t250[0])]);
					let t252: R<1> = R([vaddq_u32(x4[0], t251[0])]);
					let t253 = words1(t252);
					stj_u32(t229, t249, |j| (x1 as *mut u8).add(t253[j] as usize * 1));
				}
				let t254: R<1> = R([vandq_u32(t190[0], live[0])]);
				let t255 = x29;
				x29 = x29.wrapping_add(1u32);
				t190 = R([vandq_u32(t190[0], live[0])]);
			}
			let t256: R<1> = R([vandq_u32(t156[0], live[0])]);
			if any(&t256) {
				let t257: R<1> = R([vaddq_u32(x24[0], t159[0])]);
				let t258: R<1> = R([vmulq_u32(t92[0], t257[0])]);
				let t259: R<1> = R([vaddq_u32(x4[0], t258[0])]);
				let t260 = words1(t259);
				stj_u32(t256, x28, |j| (x1 as *mut u8).add(t260[j] as usize * 1));
				let t261: R<1> = R([vmulq_u32(t92[0], x14[0])]);
				let t262: R<1> = R([vaddq_u32(t96[0], t261[0])]);
				let t263: R<1> = R([vaddq_u32(x24[0], t262[0])]);
				x24 = R([vbslq_u32(t256[0], t263[0], x24[0])]);
				x25 = R([vbslq_u32(t256[0], t85[0], x25[0])]);
				let t264 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x26 = R([vbslq_u32(t256[0], t264[0], x26[0])]);
			}
		}
		if any(&live) {
			x35 = 0u32;
			let mut t265 = live;
			loop {
				let t266 = splat(x35);
				let t267: R<1> = R([vcltq_u32(t266[0], x11[0])]);
				t265 = R([vandq_u32(t265[0], t267[0])]);
				if !any(&t265) { break; }
				let mut t268 = Z1;
				x36 = t47;
				let t269: R<1> = R([vcneq_u32(x19[0], t47[0])]);
				let t270: R<1> = R([vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t269[0])]);
				let t271: R<1> = R([vandq_u32(t265[0], t270[0])]);
				{
					x36 = R([vbslq_u32(t271[0], x19[0], x36[0])]);
				}
				let t272: R<1> = R([vbicq_u32(t265[0], t270[0])]);
				if any(&t272) {
					let t273: R<1> = R([vcneq_u32(x19[0], t47[0])]);
					let t274: R<1> = R([vorrq_u32(vdupq_n_u32(if x35 > 0u32 { u32::MAX } else { 0 }), t273[0])]);
					x37 = R([vorrq_u32(t274[0], x22[0])]);
					x38 = 0u32;
					let mut t275 = t272;
					loop {
						let t276 = splat(x38);
						let t277: R<1> = R([vcltq_u32(t276[0], x11[0])]);
						let t278: R<1> = R([vceqq_u32(x36[0], t47[0])]);
						let t279: R<1> = R([vandq_u32(t277[0], t278[0])]);
						let t280: R<1> = R([vandq_u32(t279[0], x37[0])]);
						t275 = R([vandq_u32(t275[0], t280[0])]);
						if !any(&t275) { break; }
						let t281 = shr64(x27, (x38 as u64) as u32);
						let t282: R<1> = R([vandq_u32(t281[0], t85[0])]);
						let t283 = eq64(cat_w(t282, Z1), splat64(0u64));
						let t284: R<1> = R([vandq_u32(t275[0], t283[0])]);
						let mut t285: R<1> = t283;
						if any(&t284) {
							let t286 = i4da135f5faa4ac48(l, lid0, t284, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x4, x24, x38, x12, x22, x13);
							t285 = R([vbslq_u32(t284[0], t286[0], t285[0])]);
						}
						let t287: R<1> = R([vandq_u32(t275[0], t285[0])]);
						{
							let t288 = splat(x38);
							x36 = R([vbslq_u32(t287[0], t288[0], x36[0])]);
						}
						let t289: R<1> = R([vandq_u32(t275[0], live[0])]);
						let t290 = x38;
						x38 = x38.wrapping_add(1u32);
					}
					let t291: R<1> = R([vceqq_u32(x36[0], t47[0])]);
					let t292: R<1> = R([vandq_u32(t272[0], t291[0])]);
					if any(&t292) {
						x39 = 0u32;
						let mut t293 = t292;
						loop {
							let t294 = splat(x39);
							let t295: R<1> = R([vcltq_u32(t294[0], x11[0])]);
							let t296: R<1> = R([vceqq_u32(x36[0], t47[0])]);
							let t297: R<1> = R([vandq_u32(t295[0], t296[0])]);
							t293 = R([vandq_u32(t293[0], t297[0])]);
							if !any(&t293) { break; }
							let t298 = shr64(x27, (x39 as u64) as u32);
							let t299: R<1> = R([vandq_u32(t298[0], t85[0])]);
							let t300 = eq64(cat_w(t299, Z1), splat64(0u64));
							let t301: R<1> = R([vandq_u32(t293[0], t300[0])]);
							let mut t302: R<1> = t300;
							if any(&t301) {
								let t303 = splat(x39);
								let t304 = iab32c142812dfa6f(l, lid0, t301, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, t303, x27, x4, x24);
								let t305: R<1> = R([vmvnq_u32(t304[0])]);
								t302 = R([vbslq_u32(t301[0], t305[0], t302[0])]);
							}
							let t306: R<1> = R([vandq_u32(t293[0], t302[0])]);
							{
								let t307 = splat(x39);
								x36 = R([vbslq_u32(t306[0], t307[0], x36[0])]);
							}
							let t308: R<1> = R([vandq_u32(t293[0], live[0])]);
							let t309 = x39;
							x39 = x39.wrapping_add(1u32);
						}
						x40 = 0u32;
						let mut t310 = t292;
						loop {
							let t311 = bits(&t310);
							if t311.count_ones() <= 2 {
								let mut t312 = t311;
								while t312 != 0 {
									let j = t312.trailing_zeros() as usize;
									t312 &= t312 - 1;
									let t313 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
									let mut x11_j: u32 = t313[j];
									let t314 = core::mem::transmute::<R<2>, [u32; 16]>(x27);
									let mut x27_j: u64 = (t314[8 + j] as u64) << 32 | t314[j] as u64;
									let t315 = core::mem::transmute::<R<1>, [u32; 8]>(x36);
									let mut x36_j: u32 = t315[j];
									let mut x40_j: u32 = x40;
									loop {
										let mut t316: bool = x40_j < x11_j;
										if t316 {
											t316 = x36_j == 4294967295u32;
										}
										if !t316 { break; }
										if (((((x27_j).wrapping_shr((((x40_j) as u64)) as u32)) & (1u64))) == (0u64)) {
											x36_j = x40_j;
										}
										let t317 = x40_j;
										x40_j = x40_j.wrapping_add(1u32);
									}
									let mut t318 = words1(x36);
									t318[j] = x36_j as u32;
									x36 = regs1(t318);
								}
								break;
							}
							let t319 = splat(x40);
							let t320: R<1> = R([vcltq_u32(t319[0], x11[0])]);
							let t321: R<1> = R([vceqq_u32(x36[0], t47[0])]);
							let t322: R<1> = R([vandq_u32(t320[0], t321[0])]);
							t310 = R([vandq_u32(t310[0], t322[0])]);
							if !any(&t310) { break; }
							let t323 = shr64(x27, (x40 as u64) as u32);
							let t324: R<1> = R([vandq_u32(t323[0], t85[0])]);
							let t325 = eq64(cat_w(t324, Z1), splat64(0u64));
							let t326: R<1> = R([vandq_u32(t310[0], t325[0])]);
							{
								let t327 = splat(x40);
								x36 = R([vbslq_u32(t326[0], t327[0], x36[0])]);
							}
							let t328: R<1> = R([vandq_u32(t310[0], live[0])]);
							let t329 = x40;
							x40 = x40.wrapping_add(1u32);
						}
						let mut t330 = splat(if x7 { u32::MAX } else { 0 });
						if (x7) {
							t330 = i4b7e24b243d536fa(l, lid0, t292, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x36);
						}
						let t331: R<1> = R([vandq_u32(t292[0], t330[0])]);
						if any(&t331) {
							x41 = t47;
							x42 = 0u32;
							let mut t332 = t331;
							loop {
								let t333: R<1> = R([vceqq_u32(x41[0], t47[0])]);
								let t334: R<1> = R([vandq_u32(vdupq_n_u32(if x42 < 64u32 { u32::MAX } else { 0 }), t333[0])]);
								t332 = R([vandq_u32(t332[0], t334[0])]);
								if !any(&t332) { break; }
								let t335 = splat(x42);
								let t336: R<1> = R([vaddq_u32(x6[0], t335[0])]);
								let t337 = ix_on(t332, t336);
								x43 = ld_u8(x5 as *const u8, t337, 1);
								let t338: R<1> = R([vcltq_u32(x43[0], x11[0])]);
								let t339: R<1> = R([x43[0]]);
								let t340 = shrv64(x27, t339);
								let t341: R<1> = R([vandq_u32(t340[0], t85[0])]);
								let t342 = eq64(cat_w(t341, Z1), splat64(0u64));
								let t343: R<1> = R([vandq_u32(t338[0], t342[0])]);
								let t344: R<1> = R([vandq_u32(t332[0], t343[0])]);
								let mut t345: R<1> = t343;
								if any(&t344) {
									let t346 = i4b7e24b243d536fa(l, lid0, t344, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x43);
									t345 = R([vbslq_u32(t344[0], t346[0], t345[0])]);
								}
								let t347: R<1> = R([vandq_u32(t332[0], t345[0])]);
								let mut t348: R<1> = t345;
								if any(&t347) {
									let t349 = iab32c142812dfa6f(l, lid0, t347, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x43, x27, x4, x24);
									let t350: R<1> = R([vmvnq_u32(t349[0])]);
									t348 = R([vbslq_u32(t347[0], t350[0], t348[0])]);
								}
								let t351: R<1> = R([vandq_u32(t332[0], t348[0])]);
								{
									x41 = R([vbslq_u32(t351[0], x43[0], x41[0])]);
								}
								let t352: R<1> = R([vandq_u32(t332[0], live[0])]);
								let t353 = x42;
								x42 = x42.wrapping_add(1u32);
							}
							let t354: R<1> = R([vcneq_u32(x41[0], t47[0])]);
							let t355: R<1> = R([vandq_u32(t331[0], t354[0])]);
							{
								x36 = R([vbslq_u32(t355[0], x41[0], x36[0])]);
							}
						}
					}
				}
				let t356: R<1> = R([x36[0]]);
				let t357 = shlv64(splat64(1u64), t356);
				let t358 = x27 | t357;
				x27 = R(core::array::from_fn(|r| vbslq_u32(t265[0], t358[r], x27[r])));
				let t359 = splat64(x1 as usize as u64);
				x44 = i46561ee2326a7aac(l, lid0, t265, x0, t359, x8.as_mut_ptr() as *const u8, 0u32, x36);
				let t360 = splat64(x1 as usize as u64);
				let t361 = x8.as_mut_ptr() as *const u8;
				i8cd572f379eaf597(l, lid0, t265, x0, t360, t361, 0u32, x44, &mut x45, &mut x46);
				let t362 = splat64(x1 as usize as u64);
				x47 = i9aec6ffaeb57f43e(l, lid0, t265, x0, t362, x8.as_mut_ptr() as *const u8, 0u32, x44);
				let t363 = splat64(x1 as usize as u64);
				x48 = if8b8281746756a77(l, lid0, t265, x0, t363, x8.as_mut_ptr() as *const u8, 0u32, x44);
				let t364 = splat64(x1 as usize as u64);
				x49 = ie13352624d8024f1(l, lid0, t265, x0, t364, x8.as_mut_ptr() as *const u8, 0u32, x44);
				let t365 = eq64(x47, x18);
				let t366: R<1> = R([vandq_u32(t265[0], t365[0])]);
				if any(&t366) {
					x50 = x24;
					x51 = i35493cba2245b8f3(l, lid0, t366, x0, x1, x4, x24, x9, x10, x44, &mut x25, &mut x50);
					let t367: R<1> = R([vcneq_u32(x51[0], t48[0])]);
					let t368: R<1> = R([vandq_u32(t366[0], t367[0])]);
					{
						res = R([vbslq_u32(t368[0], x51[0], res[0])]);
						live = R([vbicq_u32(live[0], t368[0])]);
					}
					let t369: R<1> = R([vbicq_u32(vandq_u32(t366[0], live[0]), t268[0])]);
					if any(&t369) {
						x24 = R([vbslq_u32(t369[0], x50[0], x24[0])]);
						t268 = R([vorrq_u32(t268[0], t369[0])]);
					}
				}
				let t370: R<1> = R([vbicq_u32(vandq_u32(t265[0], live[0]), t268[0])]);
				if any(&t370) {
					let t371: R<1> = R([vcneq_u32(x19[0], t47[0])]);
					x52 = R([vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t371[0])]);
					let t372: R<1> = R([vceqq_u32(x19[0], t47[0])]);
					let t373 = eq64(x47, x16);
					let t374: R<1> = R([vorrq_u32(t372[0], t373[0])]);
					let mut t375 = Z1;
					let t376: R<1> = R([vandq_u32(t370[0], t374[0])]);
					let t377: R<1> = R([vbicq_u32(t370[0], t374[0])]);
					{
						t375 = R([vbslq_u32(t376[0], t48[0], t375[0])]);
					}
					{
						let mut t378 = Z1;
						let t379: R<1> = R([vandq_u32(t377[0], x52[0])]);
						let t380: R<1> = R([vbicq_u32(t377[0], x52[0])]);
						{
							t378 = R([vbslq_u32(t379[0], t124[0], t378[0])]);
						}
						{
							let t381: R<1> = R([vcltq_u32(x36[0], x19[0])]);
							let mut t382 = Z1;
							let t383: R<1> = R([vandq_u32(t380[0], t381[0])]);
							let t384: R<1> = R([vbicq_u32(t380[0], t381[0])]);
							{
								t382 = R([vbslq_u32(t383[0], t92[0], t382[0])]);
							}
							{
								let t385 = splat(3u32);
								t382 = R([vbslq_u32(t384[0], t385[0], t382[0])]);
							}
							t378 = R([vbslq_u32(t380[0], t382[0], t378[0])]);
						}
						t375 = R([vbslq_u32(t377[0], t378[0], t375[0])]);
					}
					x53 = t375;
					x54 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x55 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x56 = 0u32;
					let mut t386 = t370;
					loop {
						let t387 = splat(x56);
						let t388: R<1> = R([vcltq_u32(t387[0], x49[0])]);
						t386 = R([vandq_u32(t386[0], t388[0])]);
						if !any(&t386) { break; }
						let t389 = splat64(x1 as usize as u64);
						let t390 = splat(x56);
						let t391 = x8.as_mut_ptr() as *const u8;
						x58 = i5f5168a69d0fd364(l, lid0, t386, x0, t389, t391, 0u32, x44, t390, &mut x57);
						let t392: R<1> = R([vceqq_u32(x58[0], t48[0])]);
						let t393: R<1> = R([vandq_u32(t386[0], t392[0])]);
						{
							res = R([vbslq_u32(t393[0], t96[0], res[0])]);
							live = R([vbicq_u32(live[0], t393[0])]);
						}
						let t394: R<1> = R([vandq_u32(t386[0], live[0])]);
						if any(&t394) {
							let t395: R<1> = R([vceqq_u32(x58[0], t85[0])]);
							let t396: R<1> = R([vandq_u32(t394[0], t395[0])]);
							let mut t397: R<1> = t395;
							if any(&t396) {
								let t398: R<1>;
								let t399 = bits(&t396);
								if t399.count_ones() <= 2 {
									let t400 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let t401 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
									let t402 = core::mem::transmute::<R<2>, [u32; 16]>(x57);
									let mut t403 = [0u32; 8];
									let mut t404 = t399;
									while t404 != 0 {
										let j = t404.trailing_zeros() as usize;
										t404 &= t404 - 1;
										let t405 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t400[j], t401[j], ((t402[8 + j] as u64) << 32 | t402[j] as u64) as i64);
										t403[j] = t405;
									}
									t398 = core::mem::transmute::<[u32; 8], R<1>>(t403);
								} else {
									t398 = i942dc814623c258a(l, lid0, t396, x1, x4, x24, x57);
								}
								let t406: R<1> = R([vceqq_u32(t398[0], t47[0])]);
								t397 = R([vbslq_u32(t396[0], t406[0], t397[0])]);
							}
							let t407: R<1> = R([vandq_u32(t394[0], t397[0])]);
							{
								let t408 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x54 = R([vbslq_u32(t407[0], t408[0], x54[0])]);
							}
							let t409 = splat(6u32);
							let t410: R<1> = R([vceqq_u32(x58[0], t409[0])]);
							let t411: R<1> = R([vandq_u32(t394[0], t410[0])]);
							{
								let t412 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x55 = R([vbslq_u32(t411[0], t412[0], x55[0])]);
							}
						}
						let t413: R<1> = R([vandq_u32(t386[0], live[0])]);
						let t414 = x56;
						x56 = x56.wrapping_add(1u32);
						t386 = R([vandq_u32(t386[0], live[0])]);
					}
					let t415: R<1> = R([vbicq_u32(vandq_u32(t370[0], live[0]), t268[0])]);
					if any(&t415) {
						let t416 = eq64(x47, x16);
						let mut t417 = Z1;
						let t418: R<1> = R([vandq_u32(t415[0], t416[0])]);
						let t419: R<1> = R([vbicq_u32(t415[0], t416[0])]);
						{
							t417 = R([vbslq_u32(t418[0], t47[0], t417[0])]);
						}
						if any(&t419) {
							let t420: R<1>;
							let t421 = bits(&t419);
							if t421.count_ones() <= 2 {
								let t422 = core::mem::transmute::<R<2>, [u32; 16]>(x48);
								let t423 = core::mem::transmute::<R<1>, [u32; 8]>(x49);
								let mut t424 = [0u32; 8];
								let mut t425 = t421;
								while t425 != 0 {
									let j = t425.trailing_zeros() as usize;
									t425 &= t425 - 1;
									let t426 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t422[8 + j] as u64) << 32 | t422[j] as u64) as i64, t423[j]);
									t424[j] = t426;
								}
								t420 = core::mem::transmute::<[u32; 8], R<1>>(t424);
							} else {
								let t427 = splat64(x1 as usize as u64);
								t420 = if1a36b5535dd44a3(l, lid0, t419, t427, x48, x49);
							}
							t417 = R([vbslq_u32(t419[0], t420[0], t417[0])]);
						}
						x59 = t417;
						x62 = t48;
						let t428 = eq64(x47, x16);
						let t429: R<1> = R([vandq_u32(t415[0], t428[0])]);
						if any(&t429) {
							x63 = t47;
							x64 = 0u32;
							let mut t430 = t429;
							loop {
								let t431: R<1> = R([vceqq_u32(x63[0], t47[0])]);
								let t432: R<1> = R([vandq_u32(vdupq_n_u32(if x64 < 6u32 { u32::MAX } else { 0 }), t431[0])]);
								t430 = R([vandq_u32(t430[0], t432[0])]);
								if !any(&t430) { break; }
								let t433: R<2>;
								let t434 = bits(&t430);
								if t434.count_ones() <= 2 {
									let mut t435 = [0u32; 16];
									let mut t436 = t434;
									while t436 != 0 {
										let j = t436.trailing_zeros() as usize;
										t436 &= t436 - 1;
										let t437 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x64));
										let t438: u64 = t437 as u64;
										t435[j] = t438 as u32;
										t435[8 + j] = (t438 >> 32) as u32;
									}
									t433 = core::mem::transmute::<[u32; 16], R<2>>(t435);
								} else {
									let t439 = i33c18fc931fb820f(l, lid0, t430, x1, 7u32.wrapping_add(x64));
									t433 = splat64(t439 as u64);
								}
								let t440 = ne64(t433, splat64(0i64 as u64));
								let t441: R<1> = R([vandq_u32(t430[0], t440[0])]);
								let mut t442: R<1> = t440;
								if any(&t441) {
									let t443: R<2>;
									let t444 = bits(&t441);
									if t444.count_ones() <= 2 {
										let mut t445 = [0u32; 16];
										let mut t446 = t444;
										while t446 != 0 {
											let j = t446.trailing_zeros() as usize;
											t446 &= t446 - 1;
											let t447 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x64));
											let t448: u64 = t447 as u64;
											t445[j] = t448 as u32;
											t445[8 + j] = (t448 >> 32) as u32;
										}
										t443 = core::mem::transmute::<[u32; 16], R<2>>(t445);
									} else {
										let t449 = i33c18fc931fb820f(l, lid0, t441, x1, 7u32.wrapping_add(x64));
										t443 = splat64(t449 as u64);
									}
									let t450 = eq64(t443, x48);
									t442 = R([vbslq_u32(t441[0], t450[0], t442[0])]);
								}
								let t451: R<1> = R([vandq_u32(t430[0], t442[0])]);
								{
									let t452 = splat(x64);
									x63 = R([vbslq_u32(t451[0], t452[0], x63[0])]);
								}
								let t453: R<1> = R([vandq_u32(t430[0], live[0])]);
								let t454 = x64;
								x64 = x64.wrapping_add(1u32);
							}
							let t455: R<1> = R([vceqq_u32(x63[0], t47[0])]);
							let t456: R<1> = R([vandq_u32(t429[0], t455[0])]);
							{
								let t457 = splat(7u32);
								res = R([vbslq_u32(t456[0], t457[0], res[0])]);
								live = R([vbicq_u32(live[0], t456[0])]);
							}
							let t458: R<1> = R([vbicq_u32(vandq_u32(t429[0], live[0]), t268[0])]);
							if any(&t458) {
								let t459: R<1> = R([vorrq_u32(x54[0], x55[0])]);
								let t460: R<1> = R([vandq_u32(t458[0], t459[0])]);
								{
									let t461 = splat(5u32);
									res = R([vbslq_u32(t460[0], t461[0], res[0])]);
									live = R([vbicq_u32(live[0], t460[0])]);
								}
								let t462: R<1> = R([vbicq_u32(vandq_u32(t458[0], live[0]), t268[0])]);
								if any(&t462) {
									let t463 = splat(5u32);
									x60 = R([vbslq_u32(t462[0], t463[0], x60[0])]);
									x61 = R([vbslq_u32(t462[0], x63[0], x61[0])]);
								}
							}
						}
						let t464: R<1> = R([vbicq_u32(t415[0], t428[0])]);
						if any(&t464) {
							let t465 = eq64(x47, x17);
							let t466: R<1> = R([vandq_u32(t464[0], t465[0])]);
							if any(&t466) {
								let t467: R<1> = R([vmvnq_u32(x52[0])]);
								let t468: R<1> = R([vandq_u32(t467[0], x54[0])]);
								let t469: R<1> = R([vandq_u32(t466[0], t468[0])]);
								{
									res = R([vbslq_u32(t469[0], t92[0], res[0])]);
									live = R([vbicq_u32(live[0], t469[0])]);
								}
								let t470: R<1> = R([vbicq_u32(vandq_u32(t466[0], live[0]), t268[0])]);
								if any(&t470) {
									let mut t471 = Z1;
									let t472: R<1> = R([vandq_u32(t470[0], x52[0])]);
									let t473: R<1> = R([vbicq_u32(t470[0], x52[0])]);
									{
										t471 = R([vbslq_u32(t472[0], t85[0], t471[0])]);
									}
									{
										t471 = R([vbslq_u32(t473[0], t92[0], t471[0])]);
									}
									x60 = R([vbslq_u32(t470[0], t471[0], x60[0])]);
									let t474: R<1> = R([vceqq_u32(x59[0], t47[0])]);
									let mut t475 = Z1;
									let t476: R<1> = R([vandq_u32(t470[0], t474[0])]);
									let t477: R<1> = R([vbicq_u32(t470[0], t474[0])]);
									{
										let t478 = splat(255u32);
										t475 = R([vbslq_u32(t476[0], t478[0], t475[0])]);
									}
									{
										t475 = R([vbslq_u32(t477[0], x59[0], t475[0])]);
									}
									x61 = R([vbslq_u32(t470[0], t475[0], x61[0])]);
									x62 = R([vbslq_u32(t470[0], t85[0], x62[0])]);
								}
							}
							let t479: R<1> = R([vbicq_u32(t464[0], t465[0])]);
							if any(&t479) {
								let t480: R<1> = R([vmvnq_u32(x12[0])]);
								let t481: R<1> = R([vandq_u32(x55[0], t480[0])]);
								let t482: R<1> = R([vmvnq_u32(x22[0])]);
								let t483: R<1> = R([vandq_u32(t481[0], t482[0])]);
								let t484: R<1> = R([vorrq_u32(x54[0], t483[0])]);
								let t485: R<1> = R([vbicq_u32(t479[0], t484[0])]);
								let mut t486: R<1> = t484;
								if any(&t485) {
									let t487: R<1> = R([vmvnq_u32(x12[0])]);
									let t488: R<1> = R([vandq_u32(t485[0], t487[0])]);
									let mut t489: R<1> = t487;
									if any(&t488) {
										let t490 = eq64(x48, x13);
										let t491: R<1> = R([vbicq_u32(t488[0], t490[0])]);
										let mut t492: R<1> = t490;
										if any(&t491) {
											let t493 = i754acf1eb9c44677(l, lid0, t491, x0, x48);
											t492 = R([vbslq_u32(t491[0], t493[0], t492[0])]);
										}
										t489 = R([vbslq_u32(t488[0], t492[0], t489[0])]);
									}
									t486 = R([vbslq_u32(t485[0], t489[0], t486[0])]);
								}
								x65 = t486;
								let t494: R<1> = R([vandq_u32(x65[0], x26[0])]);
								let t495: R<1> = R([vorrq_u32(x52[0], t494[0])]);
								let mut t496 = Z1;
								let t497: R<1> = R([vandq_u32(t479[0], t495[0])]);
								let t498: R<1> = R([vbicq_u32(t479[0], t495[0])]);
								{
									t496 = R([vbslq_u32(t497[0], t85[0], t496[0])]);
								}
								{
									let mut t499 = Z1;
									let t500: R<1> = R([vandq_u32(t498[0], x65[0])]);
									let t501: R<1> = R([vbicq_u32(t498[0], x65[0])]);
									{
										t499 = R([vbslq_u32(t500[0], t124[0], t499[0])]);
									}
									{
										let t502 = splat(3u32);
										t499 = R([vbslq_u32(t501[0], t502[0], t499[0])]);
									}
									t496 = R([vbslq_u32(t498[0], t499[0], t496[0])]);
								}
								x60 = R([vbslq_u32(t479[0], t496[0], x60[0])]);
								let t503: R<1> = R([vceqq_u32(x59[0], t47[0])]);
								let mut t504 = Z1;
								let t505: R<1> = R([vandq_u32(t479[0], t503[0])]);
								let t506: R<1> = R([vbicq_u32(t479[0], t503[0])]);
								{
									let t507 = splat(255u32);
									t504 = R([vbslq_u32(t505[0], t507[0], t504[0])]);
								}
								{
									t504 = R([vbslq_u32(t506[0], x59[0], t504[0])]);
								}
								x61 = R([vbslq_u32(t479[0], t504[0], x61[0])]);
							}
						}
						let t508: R<1> = R([vbicq_u32(vandq_u32(t415[0], live[0]), t268[0])]);
						if any(&t508) {
							x66 = t47;
							x67 = splat(255u32);
							let t509: R<1> = R([vceqq_u32(x60[0], t85[0])]);
							let t510: R<1> = R([vceqq_u32(x60[0], t124[0])]);
							let t511: R<1> = R([vorrq_u32(t509[0], t510[0])]);
							let t512: R<1> = R([vandq_u32(t508[0], t511[0])]);
							if any(&t512) {
								let t513: R<1> = R([vceqq_u32(x59[0], t47[0])]);
								let mut t514 = Z1;
								let t515: R<1> = R([vandq_u32(t512[0], t513[0])]);
								let t516: R<1> = R([vbicq_u32(t512[0], t513[0])]);
								{
									t514 = R([vbslq_u32(t515[0], t47[0], t514[0])]);
								}
								if any(&t516) {
									let t517: R<1>;
									let t518 = bits(&t516);
									if t518.count_ones() <= 2 {
										let t519 = core::mem::transmute::<R<1>, [u32; 8]>(x59);
										let mut t520 = [0u32; 8];
										let mut t521 = t518;
										while t521 != 0 {
											let j = t521.trailing_zeros() as usize;
											t521 &= t521 - 1;
											let t522 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t519[j]);
											t520[j] = t522;
										}
										t517 = core::mem::transmute::<[u32; 8], R<1>>(t520);
									} else {
										t517 = i353605ab1b6da8e1(l, lid0, t516, x59);
									}
									t514 = R([vbslq_u32(t516[0], t517[0], t514[0])]);
								}
								x68 = t514;
								x69 = t47;
								let t523: R<1> = R([vcneq_u32(x68[0], t47[0])]);
								let t524: R<1> = R([vandq_u32(t512[0], t523[0])]);
								if any(&t524) {
									let t525 = splat64(x1 as usize as u64);
									let t526 = x8.as_mut_ptr() as *const u8;
									let t527 = i5f5168a69d0fd364(l, lid0, t524, x0, t525, t526, 0u32, x44, x68, &mut x70);
									let t528: R<1> = R([vceqq_u32(t527[0], t85[0])]);
									let t529: R<1> = R([vandq_u32(t524[0], t528[0])]);
									if any(&t529) {
										let t530: R<1>;
										let t531 = bits(&t529);
										if t531.count_ones() <= 2 {
											let t532 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
											let t533 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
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
											t530 = i942dc814623c258a(l, lid0, t529, x1, x4, x24, x70);
										}
										x71 = t530;
										let t538: R<1> = R([vcneq_u32(x71[0], t47[0])]);
										let t539: R<1> = R([vandq_u32(t529[0], t538[0])]);
										if any(&t539) {
											let t540: R<1> = R([vaddq_u32(x71[0], t85[0])]);
											let t541: R<1> = R([vmulq_u32(t92[0], t540[0])]);
											let t542: R<1> = R([vaddq_u32(x4[0], t541[0])]);
											let t543 = ix_on(t539, t542);
											x72 = ld_u32(x1 as *const u8, t543, 1);
											let t544: R<1>;
											let t545 = bits(&t539);
											if t545.count_ones() <= 2 {
												let t546 = core::mem::transmute::<R<1>, [u32; 8]>(x72);
												let mut t547 = [0u32; 8];
												let mut t548 = t545;
												while t548 != 0 {
													let j = t548.trailing_zeros() as usize;
													t548 &= t548 - 1;
													let t549 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t546[j]);
													t547[j] = t549;
												}
												t544 = core::mem::transmute::<[u32; 8], R<1>>(t547);
											} else {
												t544 = i417e6678c131dda1(l, lid0, t539, x72);
											}
											let t550 = splat(6u32);
											let t551: R<1> = R([vcltq_u32(t544[0], t550[0])]);
											let t552: R<1> = R([vandq_u32(t539[0], t551[0])]);
											let mut t553: R<1> = t551;
											if any(&t552) {
												let t554: R<1>;
												let t555 = bits(&t552);
												if t555.count_ones() <= 2 {
													let t556 = core::mem::transmute::<R<1>, [u32; 8]>(x72);
													let mut t557 = [0u32; 8];
													let mut t558 = t555;
													while t558 != 0 {
														let j = t558.trailing_zeros() as usize;
														t558 &= t558 - 1;
														let t559 = iacc2235152d60125(l, lid0, splat(u32::MAX), t556[j]);
														t557[j] = t559;
													}
													t554 = core::mem::transmute::<[u32; 8], R<1>>(t557);
												} else {
													t554 = i8befe95a94bef25a(l, lid0, t552, x72);
												}
												let t560: R<1>;
												let t561 = bits(&t552);
												if t561.count_ones() <= 2 {
													let t562 = core::mem::transmute::<R<1>, [u32; 8]>(x72);
													let mut t563 = [0u32; 8];
													let mut t564 = t561;
													while t564 != 0 {
														let j = t564.trailing_zeros() as usize;
														t564 &= t564 - 1;
														let t565 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t562[j]);
														t563[j] = t565;
													}
													t560 = core::mem::transmute::<[u32; 8], R<1>>(t563);
												} else {
													t560 = i417e6678c131dda1(l, lid0, t552, x72);
												}
												let t566: R<1>;
												let t567 = bits(&t552);
												if t567.count_ones() <= 2 {
													let t568 = core::mem::transmute::<R<1>, [u32; 8]>(t560);
													let mut t569 = [0u32; 8];
													let mut t570 = t567;
													while t570 != 0 {
														let j = t570.trailing_zeros() as usize;
														t570 &= t570 - 1;
														let t571 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t568[j]);
														t569[j] = t571;
													}
													t566 = core::mem::transmute::<[u32; 8], R<1>>(t569);
												} else {
													t566 = i353605ab1b6da8e1(l, lid0, t552, t560);
												}
												let t572: R<1> = R([vceqq_u32(t554[0], t566[0])]);
												t553 = R([vbslq_u32(t552[0], t572[0], t553[0])]);
											}
											let t573: R<1> = R([vandq_u32(t539[0], t553[0])]);
											{
												x69 = R([vbslq_u32(t573[0], x72[0], x69[0])]);
											}
										}
									}
								}
								let t574: R<1> = R([vcneq_u32(x69[0], t47[0])]);
								let t575: R<1> = R([vandq_u32(t512[0], t574[0])]);
								{
									let t576: R<1>;
									let t577 = bits(&t575);
									if t577.count_ones() <= 2 {
										let t578 = core::mem::transmute::<R<1>, [u32; 8]>(x69);
										let mut t579 = [0u32; 8];
										let mut t580 = t577;
										while t580 != 0 {
											let j = t580.trailing_zeros() as usize;
											t580 &= t580 - 1;
											let t581 = i7e6f951f51af87ab(l, lid0, splat(u32::MAX), t578[j]);
											t579[j] = t581;
										}
										t576 = core::mem::transmute::<[u32; 8], R<1>>(t579);
									} else {
										t576 = iede3aa064b7dd162(l, lid0, t575, x69);
									}
									x67 = R([vbslq_u32(t575[0], t576[0], x67[0])]);
								}
								let t582: R<1> = R([vbicq_u32(t512[0], t574[0])]);
								{
									let t583 = splat(6u32);
									let t584: R<1> = R([vceqq_u32(x59[0], t583[0])]);
									let t585: R<1> = R([vandq_u32(x12[0], t584[0])]);
									let t586: R<1> = R([vmvnq_u32(t585[0])]);
									let t587: R<1> = R([vorrq_u32(t586[0], x52[0])]);
									let t588: R<1> = R([vandq_u32(t582[0], t587[0])]);
									{
										x66 = R([vbslq_u32(t588[0], x25[0], x66[0])]);
										x67 = R([vbslq_u32(t588[0], x25[0], x67[0])]);
										let t589 = x25;
										x25 = R([vsubq_u32(x25[0], t588[0])]);
									}
								}
							}
							let t590 = splat64(x1 as usize as u64);
							x73 = i6b40cdb8f8db8b1e(l, lid0, t508, x0, t590, x8.as_mut_ptr() as *const u8, 0u32, x44);
							let t591: R<1> = R([vceqq_u32(x73[0], t47[0])]);
							let mut t592 = Z1;
							let t593: R<1> = R([vandq_u32(t508[0], t591[0])]);
							let t594: R<1> = R([vbicq_u32(t508[0], t591[0])]);
							{
								t592 = R([vbslq_u32(t593[0], t48[0], t592[0])]);
							}
							if any(&t594) {
								let t595: R<1>;
								let t596 = bits(&t594);
								if t596.count_ones() <= 2 {
									let t597 = core::mem::transmute::<R<1>, [u32; 8]>(x73);
									let mut t598 = [0u32; 8];
									let mut t599 = t596;
									while t599 != 0 {
										let j = t599.trailing_zeros() as usize;
										t599 &= t599 - 1;
										let t600 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t597[j], 12u32);
										t598[j] = t600;
									}
									t595 = core::mem::transmute::<[u32; 8], R<1>>(t598);
								} else {
									let t601 = splat64(x1 as usize as u64);
									t595 = ie9dee7158312ecf0(l, lid0, t594, t601, x73, 12u32);
								}
								t592 = R([vbslq_u32(t594[0], t595[0], t592[0])]);
							}
							x74 = t592;
							let t602 = splat64(x1 as usize as u64);
							x75 = ifeff6312a7aa062f(l, lid0, t508, x0, t602, x8.as_mut_ptr() as *const u8, 0u32, x44);
							let t603: R<1> = R([vmulq_u32(t92[0], x24[0])]);
							let t604: R<1> = R([vaddq_u32(x4[0], t603[0])]);
							let t605 = words1(t604);
							stj_u32(t508, x60, |j| (x1 as *mut u8).add(t605[j] as usize * 1));
							let t606: R<1> = R([x48[0]]);
							let t607: R<1> = R([vaddq_u32(x24[0], t85[0])]);
							let t608: R<1> = R([vmulq_u32(t92[0], t607[0])]);
							let t609: R<1> = R([vaddq_u32(x4[0], t608[0])]);
							let t610 = words1(t609);
							stj_u32(t508, t606, |j| (x1 as *mut u8).add(t610[j] as usize * 1));
							let t611: R<1> = R([vaddq_u32(x24[0], t124[0])]);
							let t612: R<1> = R([vmulq_u32(t92[0], t611[0])]);
							let t613: R<1> = R([vaddq_u32(x4[0], t612[0])]);
							let t614 = words1(t613);
							stj_u32(t508, x49, |j| (x1 as *mut u8).add(t614[j] as usize * 1));
							let t615: R<1> = R([x45[0]]);
							let t616: R<1> = R([vaddq_u32(x24[0], t92[0])]);
							let t617: R<1> = R([vmulq_u32(t92[0], t616[0])]);
							let t618: R<1> = R([vaddq_u32(x4[0], t617[0])]);
							let t619 = words1(t618);
							stj_u32(t508, t615, |j| (x1 as *mut u8).add(t619[j] as usize * 1));
							let t620: R<1> = R([x46[0]]);
							let t621 = splat(5u32);
							let t622: R<1> = R([vaddq_u32(x24[0], t621[0])]);
							let t623: R<1> = R([vmulq_u32(t92[0], t622[0])]);
							let t624: R<1> = R([vaddq_u32(x4[0], t623[0])]);
							let t625 = words1(t624);
							stj_u32(t508, t620, |j| (x1 as *mut u8).add(t625[j] as usize * 1));
							let t626 = splat(6u32);
							let t627: R<1> = R([vaddq_u32(x24[0], t626[0])]);
							let t628: R<1> = R([vmulq_u32(t92[0], t627[0])]);
							let t629: R<1> = R([vaddq_u32(x4[0], t628[0])]);
							let t630 = words1(t629);
							stj_u32(t508, x66, |j| (x1 as *mut u8).add(t630[j] as usize * 1));
							x76 = t48;
							x77 = 0u32;
							let mut t631 = t508;
							loop {
								let t632 = splat(x77);
								let t633: R<1> = R([vcltq_u32(t632[0], x49[0])]);
								t631 = R([vandq_u32(t631[0], t633[0])]);
								if !any(&t631) { break; }
								let t634 = splat64(x1 as usize as u64);
								let t635 = splat(x77);
								let t636 = x8.as_mut_ptr() as *const u8;
								x79 = i5f5168a69d0fd364(l, lid0, t631, x0, t634, t636, 0u32, x44, t635, &mut x78);
								x80 = t48;
								let t637: R<1> = R([vaddq_u32(x24[0], t96[0])]);
								let t638 = splat(4u32.wrapping_mul(x77));
								x81 = R([vaddq_u32(t637[0], t638[0])]);
								let t639: R<1> = R([vmulq_u32(t92[0], x81[0])]);
								let t640: R<1> = R([vaddq_u32(x4[0], t639[0])]);
								let t641 = words1(t640);
								stj_u32(t631, t48, |j| (x1 as *mut u8).add(t641[j] as usize * 1));
								let t642: R<1> = R([vceqq_u32(x79[0], t85[0])]);
								let t643: R<1> = R([vandq_u32(t631[0], t642[0])]);
								if any(&t643) {
									let t644: R<1>;
									let t645 = bits(&t643);
									if t645.count_ones() <= 2 {
										let t646 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
										let t647 = core::mem::transmute::<R<1>, [u32; 8]>(x81);
										let t648 = core::mem::transmute::<R<2>, [u32; 16]>(x78);
										let mut t649 = [0u32; 8];
										let mut t650 = t645;
										while t650 != 0 {
											let j = t650.trailing_zeros() as usize;
											t650 &= t650 - 1;
											let t651 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t646[j], t647[j], ((t648[8 + j] as u64) << 32 | t648[j] as u64) as i64);
											t649[j] = t651;
										}
										t644 = core::mem::transmute::<[u32; 8], R<1>>(t649);
									} else {
										t644 = i942dc814623c258a(l, lid0, t643, x1, x4, x81, x78);
									}
									x82 = t644;
									let t652: R<1> = R([vcneq_u32(x82[0], t47[0])]);
									let t653: R<1> = R([vcgeq_u32(x82[0], x24[0])]);
									let t654: R<1> = R([vandq_u32(t652[0], t653[0])]);
									let t655: R<1> = R([vandq_u32(t643[0], t654[0])]);
									if any(&t655) {
										let t656 = splat(3u32);
										x79 = R([vbslq_u32(t655[0], t656[0], x79[0])]);
										let t657: R<1> = R([vaddq_u32(x82[0], t85[0])]);
										let t658: R<1> = R([vmulq_u32(t92[0], t657[0])]);
										let t659: R<1> = R([vaddq_u32(x4[0], t658[0])]);
										let t660 = ix_on(t655, t659);
										let t661 = ld_u32(x1 as *const u8, t660, 1);
										x80 = R([vbslq_u32(t655[0], t661[0], x80[0])]);
									}
									let t662: R<1> = R([vbicq_u32(t643[0], t654[0])]);
									if any(&t662) {
										let t663: R<1> = R([vcneq_u32(x82[0], t47[0])]);
										let t664: R<1> = R([vandq_u32(t662[0], t663[0])]);
										if any(&t664) {
											x79 = R([vbslq_u32(t664[0], t124[0], x79[0])]);
											let t665: R<1> = R([vaddq_u32(x82[0], t85[0])]);
											let t666: R<1> = R([vmulq_u32(t92[0], t665[0])]);
											let t667: R<1> = R([vaddq_u32(x4[0], t666[0])]);
											let t668 = ix_on(t664, t667);
											let t669 = ld_u32(x1 as *const u8, t668, 1);
											x80 = R([vbslq_u32(t664[0], t669[0], x80[0])]);
										}
										let t670: R<1> = R([vbicq_u32(t662[0], t663[0])]);
										{
											let t671: R<1> = R([vcneq_u32(x59[0], t47[0])]);
											let t672: R<1> = R([vandq_u32(x12[0], t671[0])]);
											let t673 = splat(if x77 == 0u32 { u32::MAX } else { 0 });
											let t674: R<1> = R([vandq_u32(t672[0], t673[0])]);
											let t675: R<1> = R([vandq_u32(t670[0], t674[0])]);
											{
												let t676: R<1>;
												let t677 = bits(&t675);
												if t677.count_ones() <= 2 {
													let mut t678 = [0u32; 8];
													let mut t679 = t677;
													while t679 != 0 {
														let j = t679.trailing_zeros() as usize;
														t679 &= t679 - 1;
														let t680 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
														t678[j] = t680;
													}
													t676 = core::mem::transmute::<[u32; 8], R<1>>(t678);
												} else {
													let t681 = ia74b283322bfa4b0(l, lid0, t675, 255u32, 255u32, 0u32);
													t676 = splat(t681);
												}
												x80 = R([vbslq_u32(t675[0], t676[0], x80[0])]);
											}
											let t682: R<1> = R([vbicq_u32(t670[0], t674[0])]);
											{
												let t683: R<1> = R([vceqq_u32(x59[0], t47[0])]);
												let mut t684 = Z1;
												let t685: R<1> = R([vandq_u32(t682[0], t683[0])]);
												let t686: R<1> = R([vbicq_u32(t682[0], t683[0])]);
												{
													let t687 = splat(254u32);
													t684 = R([vbslq_u32(t685[0], t687[0], t684[0])]);
												}
												{
													t684 = R([vbslq_u32(t686[0], x59[0], t684[0])]);
												}
												let t688: R<1>;
												let t689 = bits(&t682);
												if t689.count_ones() <= 2 {
													let t690 = core::mem::transmute::<R<1>, [u32; 8]>(x67);
													let t691 = core::mem::transmute::<R<1>, [u32; 8]>(t684);
													let mut t692 = [0u32; 8];
													let mut t693 = t689;
													while t693 != 0 {
														let j = t693.trailing_zeros() as usize;
														t693 &= t693 - 1;
														let t694 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), t690[j], t691[j], x77);
														t692[j] = t694;
													}
													t688 = core::mem::transmute::<[u32; 8], R<1>>(t692);
												} else {
													t688 = i0ccbb6aa19eaf48c(l, lid0, t682, x67, t684, x77);
												}
												x80 = R([vbslq_u32(t682[0], t688[0], x80[0])]);
											}
										}
									}
								}
								let t695: R<1> = R([vceqq_u32(x79[0], t124[0])]);
								let t696: R<1> = R([vceqq_u32(x79[0], t92[0])]);
								let t697: R<1> = R([vorrq_u32(t695[0], t696[0])]);
								let t698: R<1> = R([vceqq_u32(x79[0], t621[0])]);
								let t699: R<1> = R([vorrq_u32(t697[0], t698[0])]);
								let t700: R<1> = R([vandq_u32(t631[0], t699[0])]);
								{
									let t701 = splat(1u32.wrapping_shl(x77 as u32));
									let t702: R<1> = R([vorrq_u32(x76[0], t701[0])]);
									x76 = R([vbslq_u32(t700[0], t702[0], x76[0])]);
								}
								let t703: R<1> = R([vmulq_u32(t92[0], x81[0])]);
								let t704: R<1> = R([vaddq_u32(x4[0], t703[0])]);
								let t705 = words1(t704);
								stj_u32(t631, x79, |j| (x1 as *mut u8).add(t705[j] as usize * 1));
								let t706: R<1> = R([vaddq_u32(x81[0], t85[0])]);
								let t707: R<1> = R([vmulq_u32(t92[0], t706[0])]);
								let t708: R<1> = R([vaddq_u32(x4[0], t707[0])]);
								let t709 = words1(t708);
								stj_u32(t631, x80, |j| (x1 as *mut u8).add(t709[j] as usize * 1));
								let t710: R<1> = R([x78[0]]);
								let t711: R<1> = R([vaddq_u32(x81[0], t124[0])]);
								let t712: R<1> = R([vmulq_u32(t92[0], t711[0])]);
								let t713: R<1> = R([vaddq_u32(x4[0], t712[0])]);
								let t714 = words1(t713);
								stj_u32(t631, t710, |j| (x1 as *mut u8).add(t714[j] as usize * 1));
								let t715 = shr64(x78, 32u64 as u32);
								let t716: R<1> = R([t715[0]]);
								let t717 = splat(3u32);
								let t718: R<1> = R([vaddq_u32(x81[0], t717[0])]);
								let t719: R<1> = R([vmulq_u32(t92[0], t718[0])]);
								let t720: R<1> = R([vaddq_u32(x4[0], t719[0])]);
								let t721 = words1(t720);
								stj_u32(t631, t716, |j| (x1 as *mut u8).add(t721[j] as usize * 1));
								let t722: R<1> = R([vandq_u32(t631[0], live[0])]);
								let t723 = x77;
								x77 = x77.wrapping_add(1u32);
							}
							let t724: R<1> = R([vshlq_u32(t85[0], vreinterpretq_s32_u32(vandq_u32(x74[0], vdupq_n_u32(31))))]);
							x83 = R([vsubq_u32(t724[0], t85[0])]);
							let t725: R<1> = R([vshlq_u32(x53[0], vdupq_n_s32((8u32 & 31) as i32))]);
							let t726: R<1> = R([vorrq_u32(x61[0], t725[0])]);
							let t727: R<1> = R([vshlq_u32(x62[0], vdupq_n_s32((16u32 & 31) as i32))]);
							let t728: R<1> = R([vorrq_u32(t726[0], t727[0])]);
							let t729: R<1> = R([vandq_u32(x76[0], x83[0])]);
							let t730: R<1> = R([vceqq_u32(t729[0], x83[0])]);
							let t731: R<1> = R([vceqq_u32(x53[0], t124[0])]);
							let t732: R<1> = R([vorrq_u32(t730[0], t731[0])]);
							let t733: R<1> = R([vandq_u32(x75[0], t732[0])]);
							let mut t734 = Z1;
							let t735: R<1> = R([vandq_u32(t508[0], t733[0])]);
							let t736: R<1> = R([vbicq_u32(t508[0], t733[0])]);
							{
								let t737 = splat(536870912u32);
								t734 = R([vbslq_u32(t735[0], t737[0], t734[0])]);
							}
							{
								t734 = R([vbslq_u32(t736[0], t48[0], t734[0])]);
							}
							let t738: R<1> = R([vorrq_u32(t728[0], t734[0])]);
							let t739 = splat(3u32);
							let t740: R<1> = R([vaddq_u32(x24[0], t739[0])]);
							let t741: R<1> = R([vmulq_u32(t92[0], t740[0])]);
							let t742: R<1> = R([vaddq_u32(x4[0], t741[0])]);
							let t743 = words1(t742);
							stj_u32(t508, t738, |j| (x1 as *mut u8).add(t743[j] as usize * 1));
							let t744 = splat(7u32);
							let t745: R<1> = R([vaddq_u32(x24[0], t744[0])]);
							let t746: R<1> = R([vmulq_u32(t92[0], t745[0])]);
							let t747: R<1> = R([vaddq_u32(x4[0], t746[0])]);
							let t748 = words1(t747);
							stj_u32(t508, x76, |j| (x1 as *mut u8).add(t748[j] as usize * 1));
							let t749: R<1> = R([vmulq_u32(t92[0], x49[0])]);
							let t750: R<1> = R([vaddq_u32(t96[0], t749[0])]);
							let t751: R<1> = R([vaddq_u32(x24[0], t750[0])]);
							x24 = R([vbslq_u32(t508[0], t751[0], x24[0])]);
							let t752 = ne64(x47, x16);
							let t753: R<1> = R([vandq_u32(t508[0], t752[0])]);
							{
								let t754 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								x26 = R([vbslq_u32(t753[0], t754[0], x26[0])]);
							}
						}
					}
				}
				let t755: R<1> = R([vandq_u32(t265[0], live[0])]);
				let t756 = x35;
				x35 = x35.wrapping_add(1u32);
				t265 = R([vandq_u32(t265[0], live[0])]);
			}
			if any(&live) {
				let t757: R<1> = R([vandq_u32(live[0], x22[0])]);
				if any(&t757) {
					let t758: R<1> = R([vmulq_u32(t92[0], x24[0])]);
					let t759: R<1> = R([vaddq_u32(x4[0], t758[0])]);
					let t760 = words1(t759);
					stj_u32(t757, t96, |j| (x1 as *mut u8).add(t760[j] as usize * 1));
					let t761: R<1> = R([x13[0]]);
					let t762: R<1> = R([vaddq_u32(x24[0], t85[0])]);
					let t763: R<1> = R([vmulq_u32(t92[0], t762[0])]);
					let t764: R<1> = R([vaddq_u32(x4[0], t763[0])]);
					let t765 = words1(t764);
					stj_u32(t757, t761, |j| (x1 as *mut u8).add(t765[j] as usize * 1));
					let t766: R<1> = R([vaddq_u32(x24[0], t124[0])]);
					let t767: R<1> = R([vmulq_u32(t92[0], t766[0])]);
					let t768: R<1> = R([vaddq_u32(x4[0], t767[0])]);
					let t769 = words1(t768);
					stj_u32(t757, t48, |j| (x1 as *mut u8).add(t769[j] as usize * 1));
					let t770 = splat(3u32);
					let t771: R<1> = R([vaddq_u32(x24[0], t770[0])]);
					let t772: R<1> = R([vmulq_u32(t92[0], t771[0])]);
					let t773: R<1> = R([vaddq_u32(x4[0], t772[0])]);
					let t774 = splat(255u32);
					let t775 = words1(t773);
					stj_u32(t757, t774, |j| (x1 as *mut u8).add(t775[j] as usize * 1));
					let t776: R<1> = R([vaddq_u32(x24[0], t92[0])]);
					let t777: R<1> = R([vmulq_u32(t92[0], t776[0])]);
					let t778: R<1> = R([vaddq_u32(x4[0], t777[0])]);
					let t779 = words1(t778);
					stj_u32(t757, t47, |j| (x1 as *mut u8).add(t779[j] as usize * 1));
					let t780 = splat(5u32);
					let t781: R<1> = R([vaddq_u32(x24[0], t780[0])]);
					let t782: R<1> = R([vmulq_u32(t92[0], t781[0])]);
					let t783: R<1> = R([vaddq_u32(x4[0], t782[0])]);
					let t784 = words1(t783);
					stj_u32(t757, t47, |j| (x1 as *mut u8).add(t784[j] as usize * 1));
					let t785 = splat(6u32);
					let t786: R<1> = R([vaddq_u32(x24[0], t785[0])]);
					let t787: R<1> = R([vmulq_u32(t92[0], t786[0])]);
					let t788: R<1> = R([vaddq_u32(x4[0], t787[0])]);
					let t789 = words1(t788);
					stj_u32(t757, t47, |j| (x1 as *mut u8).add(t789[j] as usize * 1));
					let t790 = splat(7u32);
					let t791: R<1> = R([vaddq_u32(x24[0], t790[0])]);
					let t792: R<1> = R([vmulq_u32(t92[0], t791[0])]);
					let t793: R<1> = R([vaddq_u32(x4[0], t792[0])]);
					let t794 = words1(t793);
					stj_u32(t757, t48, |j| (x1 as *mut u8).add(t794[j] as usize * 1));
					let t795: R<1> = R([vaddq_u32(x4[0], t141[0])]);
					let t796 = words1(t795);
					stj_u32(t757, x25, |j| (x1 as *mut u8).add(t796[j] as usize * 1));
					res = R([vbslq_u32(t757[0], t48[0], res[0])]);
					live = R([vbicq_u32(live[0], t757[0])]);
				}
				if any(&live) {
					let t797: R<1> = R([vmulq_u32(t92[0], x24[0])]);
					let t798: R<1> = R([vaddq_u32(x4[0], t797[0])]);
					let t799 = splat(6u32);
					let t800 = words1(t798);
					stj_u32(live, t799, |j| (x1 as *mut u8).add(t800[j] as usize * 1));
					let t801: R<1> = R([x13[0]]);
					let t802: R<1> = R([vaddq_u32(x24[0], t85[0])]);
					let t803: R<1> = R([vmulq_u32(t92[0], t802[0])]);
					let t804: R<1> = R([vaddq_u32(x4[0], t803[0])]);
					let t805 = words1(t804);
					stj_u32(live, t801, |j| (x1 as *mut u8).add(t805[j] as usize * 1));
					let t806: R<1> = R([vaddq_u32(x24[0], t124[0])]);
					let t807: R<1> = R([vmulq_u32(t92[0], t806[0])]);
					let t808: R<1> = R([vaddq_u32(x4[0], t807[0])]);
					let t809 = words1(t808);
					stj_u32(live, x14, |j| (x1 as *mut u8).add(t809[j] as usize * 1));
					let t810 = splat(255u32);
					let t811: R<1> = R([vorrq_u32(t810[0], x15[0])]);
					let t812 = splat(3u32);
					let t813: R<1> = R([vaddq_u32(x24[0], t812[0])]);
					let t814: R<1> = R([vmulq_u32(t92[0], t813[0])]);
					let t815: R<1> = R([vaddq_u32(x4[0], t814[0])]);
					let t816 = words1(t815);
					stj_u32(live, t811, |j| (x1 as *mut u8).add(t816[j] as usize * 1));
					let t817: R<1> = R([vaddq_u32(x24[0], t92[0])]);
					let t818: R<1> = R([vmulq_u32(t92[0], t817[0])]);
					let t819: R<1> = R([vaddq_u32(x4[0], t818[0])]);
					let t820 = words1(t819);
					stj_u32(live, t47, |j| (x1 as *mut u8).add(t820[j] as usize * 1));
					let t821 = splat(5u32);
					let t822: R<1> = R([vaddq_u32(x24[0], t821[0])]);
					let t823: R<1> = R([vmulq_u32(t92[0], t822[0])]);
					let t824: R<1> = R([vaddq_u32(x4[0], t823[0])]);
					let t825 = words1(t824);
					stj_u32(live, t47, |j| (x1 as *mut u8).add(t825[j] as usize * 1));
					let t826: R<1> = R([vaddq_u32(x24[0], t799[0])]);
					let t827: R<1> = R([vmulq_u32(t92[0], t826[0])]);
					let t828: R<1> = R([vaddq_u32(x4[0], t827[0])]);
					let t829 = words1(t828);
					stj_u32(live, t47, |j| (x1 as *mut u8).add(t829[j] as usize * 1));
					x84 = R([vbslq_u32(live[0], t48[0], x84[0])]);
					x85 = 0u32;
					let mut t830 = live;
					loop {
						let t831 = splat(x85);
						let t832: R<1> = R([vcltq_u32(t831[0], x14[0])]);
						t830 = R([vandq_u32(t830[0], t832[0])]);
						if !any(&t830) { break; }
						let t833 = x8.as_mut_ptr() as *const u8;
						x87 = i0bdb27d0700496bf(l, lid0, t830, x0, x1, t833, 0u32, x85, &mut x86);
						x88 = t48;
						let t834: R<1> = R([vaddq_u32(x24[0], t96[0])]);
						let t835 = splat(4u32.wrapping_mul(x85));
						x89 = R([vaddq_u32(t834[0], t835[0])]);
						let t836: R<1> = R([vceqq_u32(x87[0], t85[0])]);
						let t837: R<1> = R([vandq_u32(t830[0], t836[0])]);
						if any(&t837) {
							let t838: R<1>;
							let t839 = bits(&t837);
							if t839.count_ones() <= 2 {
								let t840 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
								let t841 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
								let t842 = core::mem::transmute::<R<2>, [u32; 16]>(x86);
								let mut t843 = [0u32; 8];
								let mut t844 = t839;
								while t844 != 0 {
									let j = t844.trailing_zeros() as usize;
									t844 &= t844 - 1;
									let t845 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t840[j], t841[j], ((t842[8 + j] as u64) << 32 | t842[j] as u64) as i64);
									t843[j] = t845;
								}
								t838 = core::mem::transmute::<[u32; 8], R<1>>(t843);
							} else {
								t838 = i942dc814623c258a(l, lid0, t837, x1, x4, x24, x86);
							}
							x90 = t838;
							let t846: R<1> = R([vceqq_u32(x90[0], t47[0])]);
							let t847: R<1> = R([vandq_u32(t837[0], t846[0])]);
							{
								res = R([vbslq_u32(t847[0], t799[0], res[0])]);
								live = R([vbicq_u32(live[0], t847[0])]);
							}
							let t848: R<1> = R([vandq_u32(t837[0], live[0])]);
							if any(&t848) {
								x87 = R([vbslq_u32(t848[0], t124[0], x87[0])]);
								let t849: R<1> = R([vaddq_u32(x90[0], t85[0])]);
								let t850: R<1> = R([vmulq_u32(t92[0], t849[0])]);
								let t851: R<1> = R([vaddq_u32(x4[0], t850[0])]);
								let t852 = ix_on(t848, t851);
								let t853 = ld_u32(x1 as *const u8, t852, 1);
								x88 = R([vbslq_u32(t848[0], t853[0], x88[0])]);
							}
						}
						let t854: R<1> = R([vbicq_u32(t830[0], t836[0])]);
						if any(&t854) {
							let t855: R<1> = R([vceqq_u32(x87[0], t799[0])]);
							let t856: R<1> = R([vandq_u32(t854[0], t855[0])]);
							{
								res = R([vbslq_u32(t856[0], t799[0], res[0])]);
								live = R([vbicq_u32(live[0], t856[0])]);
							}
							let t857: R<1> = R([vbicq_u32(t854[0], t855[0])]);
							if any(&t857) {
								let t858: R<1> = R([vceqq_u32(x87[0], t48[0])]);
								let t859: R<1> = R([vandq_u32(t857[0], t858[0])]);
								{
									res = R([vbslq_u32(t859[0], t96[0], res[0])]);
									live = R([vbicq_u32(live[0], t859[0])]);
								}
							}
						}
						let t860: R<1> = R([vandq_u32(t830[0], live[0])]);
						if any(&t860) {
							let t861 = splat(1u32.wrapping_shl(x85 as u32));
							let t862: R<1> = R([vorrq_u32(x84[0], t861[0])]);
							x84 = R([vbslq_u32(t860[0], t862[0], x84[0])]);
							let t863: R<1> = R([vmulq_u32(t92[0], x89[0])]);
							let t864: R<1> = R([vaddq_u32(x4[0], t863[0])]);
							let t865 = words1(t864);
							stj_u32(t860, x87, |j| (x1 as *mut u8).add(t865[j] as usize * 1));
							let t866: R<1> = R([vaddq_u32(x89[0], t85[0])]);
							let t867: R<1> = R([vmulq_u32(t92[0], t866[0])]);
							let t868: R<1> = R([vaddq_u32(x4[0], t867[0])]);
							let t869 = words1(t868);
							stj_u32(t860, x88, |j| (x1 as *mut u8).add(t869[j] as usize * 1));
							let t870: R<1> = R([x86[0]]);
							let t871: R<1> = R([vaddq_u32(x89[0], t124[0])]);
							let t872: R<1> = R([vmulq_u32(t92[0], t871[0])]);
							let t873: R<1> = R([vaddq_u32(x4[0], t872[0])]);
							let t874 = words1(t873);
							stj_u32(t860, t870, |j| (x1 as *mut u8).add(t874[j] as usize * 1));
							let t875 = shr64(x86, 32u64 as u32);
							let t876: R<1> = R([t875[0]]);
							let t877: R<1> = R([vaddq_u32(x89[0], t812[0])]);
							let t878: R<1> = R([vmulq_u32(t92[0], t877[0])]);
							let t879: R<1> = R([vaddq_u32(x4[0], t878[0])]);
							let t880 = words1(t879);
							stj_u32(t860, t876, |j| (x1 as *mut u8).add(t880[j] as usize * 1));
						}
						let t881: R<1> = R([vandq_u32(t830[0], live[0])]);
						let t882 = x85;
						x85 = x85.wrapping_add(1u32);
						t830 = R([vandq_u32(t830[0], live[0])]);
					}
					if any(&live) {
						let t883 = splat(7u32);
						let t884: R<1> = R([vaddq_u32(x24[0], t883[0])]);
						let t885: R<1> = R([vmulq_u32(t92[0], t884[0])]);
						let t886: R<1> = R([vaddq_u32(x4[0], t885[0])]);
						let t887 = words1(t886);
						stj_u32(live, x84, |j| (x1 as *mut u8).add(t887[j] as usize * 1));
						let t888: R<1> = R([vaddq_u32(x4[0], t141[0])]);
						let t889 = words1(t888);
						stj_u32(live, x25, |j| (x1 as *mut u8).add(t889[j] as usize * 1));
						res = R([vbslq_u32(live[0], t48[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `src_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1cab5a160a1e53f8(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 192);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 192);
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(t6);
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			t7 = ida10d64194e4ab8c(l, lid0, t4, t6, x1, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t16 = i1fa6862af16d3223(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 192);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t22, 192);
			let t24 = ie66e47c31f67939d(l, lid0, t18, t21, t23, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t24[r], t17[r])));
		}
		if any(&t19) {
			let t25 = ie6dfbb56dc12d7be(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t25[r], t17[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rr_sym_at`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1cabb754ab9abeab(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 36], x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(328u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	res = cat_w(lo(t3), Z1);
	return res;
}

/// `rr_sym_text`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1cba9b614f67d330(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i1a98d90487dd19e9(l, lid0, live, x0, x1);
	res = ((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(t0 as usize) as *const u32).read_unaligned();
	return res;
}

/// `ukl_sg_shuffle_up_u64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ce004b41c940797(l: &Launch, lid0: u32, x0: R<2>, x1: u32) -> R<2> {
	let [mut x2, mut x3] = [Z1; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0: R<1> = R([x0[0]]);
	x2 = ia43c7531c8b189b5(l, lid0, splat(u32::MAX), t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: R<1> = R([t1[0]]);
	x3 = ia43c7531c8b189b5(l, lid0, splat(u32::MAX), t2, x1);
	let t3: R<1> = R([x3[0]]);
	let t4 = shl64(cat_w(t3, Z1), 32u64 as u32);
	let t5: R<1> = R([x2[0]]);
	res = t4 | cat_w(t5, Z1);
	return res;
}

/// `consolidate_enc_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d073d19c711a448(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ifea3ba90162081d4(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ifea3ba90162081d4(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `layer_entries`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d154bedb7f4de09(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		let t7 = Z1;
		t4 = R([vbslq_u32(t5[0], t7[0], t4[0])]);
	}
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u64(x0b as *const u8, t8, 80);
		let t10 = t9 + splat64(36u64);
		let t11 = lda_u32(t10, t6);
		t4 = R([vbslq_u32(t6[0], t11[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `sk_label_remove`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d3b6fefd414058f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, mut x2: u64) {
	let t0 = splat64(x2);
	let mut x2_w: R<2> = t0;
	let mut x3 = Z1;
	let mut x4 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t1 = ib7c24f594b631e17(l, lid0, live, x1);
	let t2: R<1> = R([vmvnq_u32(t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		x3 = i6530994c99f3902c(l, lid0, live, x0, x1);
		let t4 = ix_on(live, x3);
		x4 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t4, 16);
		let t5 = lt64(x2_w, x4);
		let mut t6 = Z2;
		let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
		let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
		{
			t6 = R(core::array::from_fn(|r| vbslq_u32(t7[0], x2_w[r], t6[r])));
		}
		{
			t6 = R(core::array::from_fn(|r| vbslq_u32(t8[0], x4[r], t6[r])));
		}
		x2_w = t6;
		let t9 = ix_on(live, x3);
		let t10 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t9, 16);
		let t11 = ne64(t10, x1);
		let t12 = eq64(x2_w, splat64(0u64));
		let t13: R<1> = R([vorrq_u32(t11[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		{
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		if any(&live) {
			let t15 = splat64(2u64) * x4;
			let t16 = t15 * x2_w;
			let t17 = x2_w * x2_w;
			let t18 = t16 - t17;
			let t19 = splat64((x0.wrapping_add(64usize) as *const u64).read_unaligned()) - t18;
			let t20 = core::mem::transmute::<R<2>, [u32; 16]>(t19);
			let t21 = bits(&live);
			if t21 != 0 { let j = 31 - t21.leading_zeros() as usize; (x0.wrapping_add(64usize) as *mut u64).write_unaligned((t20[8 + j] as u64) << 32 | t20[j] as u64); }
			let t22 = ix_on(live, x3);
			let t23 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t22, 16);
			let t24 = t23 - x2_w;
			let t25 = words1(x3);
			stj_u64(live, t24, |j| (x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u8).add(t25[j] as usize * 16));
			let t26 = eq64(x4, x2_w);
			let t27: R<1> = R([vandq_u32(live[0], t26[0])]);
			{
				let t28 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
				if any(&t27) { (x0.wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add(72usize) as *const u64).read_unaligned().wrapping_add(1u64)); }
			}
		}
	}
}

/// `merge_segments_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1da309614d7326d2(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_44);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x6_44;
	return res;
}

/// `fx_runs`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1dcd8fe2aa850743(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 56);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t3, 56);
	let t5: R<1> = R([vaddq_u32(t4[0], x2[0])]);
	let t6: R<1> = R([vshlq_n_u32::<2>(t5[0])]);
	let t7: R<1> = R([vshrq_n_u32::<30>(t5[0])]);
	let t8 = cat_w(t6, t7);
	let t9 = t2 + t8;
	let t10 = lda_u32(t9, live);
	res = i46ba30499d95dd4a(l, lid0, live, x0, t10);
	return res;
}

/// `wv_run_bound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e29f629d2eac99f(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x7] = [Z1; 4];
	let mut x6 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ie8a6bfc112ec349b(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = Z1;
		res = R([vbslq_u32(t1[0], t2[0], res[0])]);
		live = R([vbicq_u32(live[0], t1[0])]);
	}
	if any(&live) {
		let t3 = Z1;
		x3 = t3;
		x4 = id3e7b7f17c9d8a5e(l, lid0, live, x0b, x0i, x1, x2, &mut x3);
		x5 = t3;
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vceqq_u32(x4[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
		{
			res = R([vbslq_u32(t6[0], t3[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		if any(&live) {
			let t7 = iota(x0i);
			let t8 = ix_on(live, t7);
			let t9 = ld_u64(x0b as *const u8, t8, 120);
			let t10: R<2>;
			let t11 = bits(&live);
			if t11.count_ones() <= 2 {
				let t12 = core::mem::transmute::<R<2>, [u32; 16]>(t9);
				let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t14 = [0u32; 16];
				let mut t15 = t11;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t17 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t16, t13[j]);
					let t18: u64 = t17 as usize as u64;
					t14[j] = t18 as u32;
					t14[8 + j] = (t18 >> 32) as u32;
				}
				t10 = core::mem::transmute::<[u32; 16], R<2>>(t14);
			} else {
				t10 = i47e8eb63fcaf4db5(l, lid0, live, t9, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x6 = t10;
			let t19 = addrs_w(x6, live);
			let t20 = ix_on(live, t7);
			let t21 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t20, 120);
			let t22: R<1> = R([x4[0]]);
			let t23 = t21 + cat_w(t22, Z1);
			x7 = lda_u32(t23, live);
			let mut t24 = live;
			loop {
				let t25: R<1> = R([vcneq_u32(x7[0], t3[0])]);
				t24 = R([vandq_u32(t24[0], t25[0])]);
				if !any(&t24) { break; }
				let t26 = splat(1u32);
				let t27: R<1> = R([vsubq_u32(x7[0], t26[0])]);
				let t28 = ie082d0ead2bd6fb2(l, lid0, t24, x0b, x0i, x1, x6, t27);
				let t29: R<1> = R([vandq_u32(t24[0], t28[0])]);
				{
					let t30 = x5;
					x5 = R([vsubq_u32(x5[0], t29[0])]);
				}
				let t31: R<1> = R([vandq_u32(t24[0], live[0])]);
				if any(&t31) {
					let t32 = ix_on(t31, t7);
					let t33 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t32, 120);
					let t34: R<1> = R([vsubq_u32(x7[0], t26[0])]);
					let t35 = splat(4u32);
					let t36: R<1> = R([vmulq_u32(t35[0], t34[0])]);
					let t37: R<1> = R([vaddq_u32(x3[0], t36[0])]);
					let t38: R<1> = R([t37[0]]);
					let t39 = t33 + cat_w(t38, Z1);
					x7 = lda_u32(t39, t31);
				}
			}
			res = R([vbslq_u32(live[0], x5[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `merge_passes_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e2bad619e76a466(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iff28c07ef302c81e(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iff28c07ef302c81e(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `clif_col_get`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e345e2bc00b7dd2(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x10: u32 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14: u32 = 0;
	let mut x15: u64 = 0;
	let mut x16: u64 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u64 = 0;
	let mut x28: u64 = 0;
	let mut x29: u64 = 0;
	let mut x30: u64 = 0;
	let mut x31: u64 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u64 = 0;
	let mut x42: u8 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: u8 = 0;
	let mut x50: u8 = 0;
	let mut x51: u64 = 0;
	let mut x52: u8 = 0;
	let mut x53: u64 = 0;
	let mut x54: u64 = 0;
	let mut x55: u32 = 0;
	let mut x56: u32 = 0;
	let mut x57: u32 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let mut x60: u32 = 0;
	let mut x61: u8 = 0;
	let mut x62: u32 = 0;
	let mut x63: u32 = 0;
	let mut x64: u32 = 0;
	let mut x65: u32 = 0;
	let mut x66: u32 = 0;
	let mut x67: u32 = 0;
	let mut x68: u32 = 0;
	let mut x69: u8 = 0;
	let mut x70: u32 = 0;
	let mut x71: u32 = 0;
	let mut x72: u32 = 0;
	let mut x73: u32 = 0;
	let mut x74: u32 = 0;
	let mut x75: u32 = 0;
	let mut x76: u32 = 0;
	let mut x77: u32 = 0;
	let mut x78: u32 = 0;
	let mut x79: u32 = 0;
	let mut x80: u64 = 0;
	let mut x81: u64 = 0;
	let mut x82: u64 = 0;
	let mut x83: u64 = 0;
	let mut x84: u64 = 0;
	let mut x85: u64 = 0;
	let mut x86: u64 = 0;
	let mut x87: u64 = 0;
	let mut x88: u64 = 0;
	let [mut x9, mut x46, mut x47] = [Z2; 3];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x7 = 0u32;
	x8 = 0u64;
	x9 = splat64(0u64);
	x10 = 0u32;
	x11 = 0u64;
	x12 = 0u32;
	x13 = 0u64;
	x14 = 0u32;
	x15 = 0u64;
	x16 = 0u64;
	x17 = 0u32;
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x21 = x5;
	x22 = x6 as u64;
	x23 = x22.wrapping_shr(((x21 & 63u32) as u64) as u32);
	x24 = x23.wrapping_add(1u64);
	x25 = i5923df5ac12442c6(l, lid0, splat(u32::MAX), x24);
	x26 = 63u32.wrapping_sub(x25);
	x27 = 1u64;
	x28 = x27.wrapping_shl(((x26 & 63u32) as u64) as u32);
	x29 = x28.wrapping_add(18446744073709551615u64);
	x30 = x29.wrapping_shl(((x21 & 63u32) as u64) as u32);
	x31 = x22.wrapping_sub(x30);
	x32 = x21.wrapping_add(x26);
	x33 = x32.wrapping_add(18446744073709551614u64 as u32);
	x34 = x31.wrapping_shr(((x33 & 63u32) as u64) as u32) as u32;
	let t0: u32;
	if ((2u32) < (32u32)) {
		t0 = x26.wrapping_shl(2u32 as u32);
	} else {
		t0 = 0u32;
	}
	x35 = t0;
	x36 = x35.wrapping_add(x34);
	let t1: u32;
	if ((((x33) & (63u32))) < (32u32)) {
		t1 = (x27 as u32).wrapping_shl((x33 & 31u32) as u32);
	} else {
		t1 = 0u32;
	}
	x37 = t1;
	x38 = x37.wrapping_add(18446744073709551615u64 as u32);
	x7 = (x31 as u32) & x38;
	let t2: u32;
	if ((3u32) < (32u32)) {
		t2 = x36.wrapping_shl(3u32 as u32);
	} else {
		t2 = 0u32;
	}
	x39 = t2;
	x40 = x4.wrapping_add(x39);
	x8 = (x0.wrapping_add((x40.wrapping_add(8u32) as u64) as usize) as *const u64).read_unaligned();
	x41 = x8 & 1u64;
	x42 = (x41 != 0u64) as u8;
	if ((((x42) as i32)) != (0i32)) {
		x43 = (x8 as u32) & (18446744073709551614u64 as u32);
		x44 = x4.wrapping_add(x43);
		x45 = x7;
		let t3: R<2>;
		let t4 = bits(&live);
		let mut t5 = [0u32; 16];
		let mut t6 = t4;
		while t6 != 0 {
			let j = t6.trailing_zeros() as usize;
			t6 &= t6 - 1;
			let t7 = i3743a8111a6dfa94(l, lid0, x0, x44, x45);
			let t8: u64 = t7;
			t5[j] = t8 as u32;
			t5[8 + j] = (t8 >> 32) as u32;
		}
		t3 = core::mem::transmute::<[u32; 16], R<2>>(t5);
		x46 = t3;
		x47 = x46;
		x9 = x47;
	} else {
		x48 = (x0.wrapping_add((x4 as u64) as usize) as *const u32).read_unaligned();
		x10 = i5c06cd8fdc5c23b4(l, lid0, splat(u32::MAX), x0, x4, x5, x6);
		x49 = (x48 == 4u32) as u8;
		if ((((x49) as i32)) != (0i32)) {
			x12 = (x0.wrapping_add((x10 as u64) as usize) as *const u32).read_unaligned();
			x13 = x12 as u64;
			x14 = (x0.wrapping_add((x4.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			x50 = (x14 == 0u32) as u8;
			if ((((x50) as i32)) != (0i32)) {
				x51 = x13;
				x15 = x51;
			} else {
				x52 = (x14 == (18446744071562067968u64 as u32)) as u8;
				if ((((x52) as i32)) != (0i32)) {
					x53 = ((x12 as i32) as i64) as u64;
					x54 = x53;
					x16 = x54;
				} else {
					x55 = (x14 as i32) as u32;
					let t9: u32;
					if ((3u32) < (32u32)) {
						t9 = x55.wrapping_shl(3u32 as u32);
					} else {
						t9 = 0u32;
					}
					x56 = t9;
					x17 = x4.wrapping_add(x56);
					x57 = (x0.wrapping_add((x17 as u64) as usize) as *const u32).read_unaligned();
					x58 = 0u32;
					x59 = x58;
					x60 = x57;
					x18 = x59;
					x19 = x60;
					't10: loop {
						if !(1i32 != 0) { break; }
						't11: {
							x61 = (x18 < x19) as u8;
							if ((((x61) as i32)) != (0i32)) {
								x62 = x19.wrapping_sub(x18);
								x63 = x62.wrapping_shr(1u32 as u32);
								x64 = x18.wrapping_add(x63);
								x65 = x64;
								let t12: u32;
								if ((3u32) < (32u32)) {
									t12 = x65.wrapping_shl(3u32 as u32);
								} else {
									t12 = 0u32;
								}
								x66 = t12;
								x67 = x17.wrapping_add(x66);
								x68 = (x0.wrapping_add((x67.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
								x69 = (x68 <= x6) as u8;
								x70 = x64.wrapping_add(1u32);
								let t13: u32;
								if ((((x69) as i32)) != (0i32)) {
									t13 = x70;
								} else {
									t13 = x18;
								}
								x71 = t13;
								let t14: u32;
								if ((((x69) as i32)) != (0i32)) {
									t14 = x19;
								} else {
									t14 = x64;
								}
								x72 = t14;
								x73 = x71;
								x74 = x72;
								x18 = x73;
								x19 = x74;
								break 't11;
							} else {
								x75 = x18;
								x20 = x75;
								break 't10;
							}
						}
					}
					x76 = x20;
					let t15: u32;
					if ((3u32) < (32u32)) {
						t15 = x76.wrapping_shl(3u32 as u32);
					} else {
						t15 = 0u32;
					}
					x77 = t15;
					x78 = x17.wrapping_add(x77);
					x79 = (x0.wrapping_add((x78.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
					x80 = x79 as u64;
					x81 = x80.wrapping_shl(32u64 as u32);
					x82 = x81 | x13;
					x83 = x82;
					x16 = x83;
				}
				x84 = x16;
				x15 = x84;
			}
			x85 = x15;
			x11 = x85;
		} else {
			x86 = (x0.wrapping_add((x10 as u64) as usize) as *const u64).read_unaligned();
			x87 = x86;
			x11 = x87;
		}
		x88 = x11;
		x9 = splat64(x88);
	}
	res = x9;
	return res;
}

/// `phase_ixhash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e40c1fd8bb51811(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: u32) {
	let mut x4 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 312);
	let t3 = iota(x3);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(8 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x2b as *const u8, t5, 312);
	let t7: R<1> = R([vcgeq_u32(x4[0], t6[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t7[0])]);
	let mut t9: R<1> = t7;
	if any(&t8) {
		let t10: R<1>;
		let t11 = bits(&t8);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i3af3ceb5f3563f73(l, lid0, splat(u32::MAX), x0, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(312)), t12[j]);
				t13[j] = if t15 { u32::MAX } else { 0 };
			}
			t10 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			t10 = i72ab192a562ec65d(l, lid0, t8, x0, x2b, x2i, x4);
		}
		t9 = R([vbslq_u32(t8[0], t10[0], t9[0])]);
	}
	let mut t16 = Z2;
	let t17: R<1> = R([vandq_u32(live[0], t9[0])]);
	let t18: R<1> = R([vbicq_u32(live[0], t9[0])]);
	{
		let t19 = splat64(0u64);
		t16 = R(core::array::from_fn(|r| vbslq_u32(t17[0], t19[r], t16[r])));
	}
	if any(&t18) {
		let t20 = ix_on(t18, t0);
		let t21 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t20, 312);
		let mut t22x = [0u32; 8];
		let mut t22y = [0u32; 8];
		for r in 0..1 { vst1q_u32(t22x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t22y.as_mut_ptr().add(8 * r), t21[r]); }
		for j in 0..8 { t22x[j] = (t22x[j] as u32).checked_rem(t22y[j] as u32).unwrap_or(0) as u32; }
		let t23: R<1> = R([vld1q_u32(t22x.as_ptr().add(0))]);
		let t24: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(312))]);
		let t25: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(312))]);
		let t26 = cat_w(lo(t24), lo(t25));
		let t27 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t26;
		let t28 = cat_w(lo(t27), hi(t27));
		let t29: R<1> = R([vshlq_n_u32::<5>(x4[0])]);
		let t30: R<1> = R([vshrq_n_u32::<27>(x4[0])]);
		let t31 = cat_w(t29, t30);
		let t32 = t28 + t31;
		let t33: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(312))]);
		let t34: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(312))]);
		let t35 = cat_w(lo(t33), lo(t34));
		let t36 = splat64(x2b.wrapping_add(16u64 as usize) as usize as u64) + t35;
		let t37 = cat_w(lo(t36), hi(t36));
		let t38: R<1> = R([vshlq_n_u32::<2>(x4[0])]);
		let t39: R<1> = R([vshrq_n_u32::<30>(x4[0])]);
		let t40 = cat_w(t38, t39);
		let t41 = t37 + t40;
		let t42 = lda_u32(t41, t18);
		let t43 = i9b379f983897f05c(l, lid0, t18, x2b.wrapping_add(232u64 as usize), x2i, t23, t32, t42);
		t16 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t43[r], t16[r])));
	}
	let t44 = iota(x1i);
	let t45 = ix_on(live, t44);
	let t46 = ld_u64(x1b as *const u8, t45, 104);
	let t47 = ix_on(live, t44);
	let t48 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t47, 104);
	let t49: R<1> = R([vmlaq_u32(vdupq_n_u32(x3.wrapping_mul(8u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
	let t50: R<1> = R([vaddq_u32(t48[0], t49[0])]);
	let t51: R<1> = R([t50[0]]);
	let t52 = t46 + cat_w(t51, Z1);
	sta_u64(t52, live, t16);
}

/// `rel_put`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e669210fcfff2be(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: u32, x4: R<2>) {
	let mut live = k;
	let t0 = splat(40u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2 = i122bc9dbc10b6882(l, lid0, live, x0, t1, x2, x3, x4);
}

/// `killed_above`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e6e2dc1079fe8ee(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	let t0 = i23de7ee9987d4a24(l, lid0, live, x0, x1, x3);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x4 = 0u32;
		let mut t4 = live;
		loop {
			let t5 = splat(x4);
			let t6: R<1> = R([vcltq_u32(t5[0], x1[0])]);
			t4 = R([vandq_u32(t4[0], t6[0])]);
			if !any(&t4) { break; }
			let t7 = ic8cb599f3538252b(l, lid0, t4, x0.wrapping_add((x4 as u64).wrapping_mul(80u64) as usize), x0, x1, x2, x3);
			let t8: R<1> = R([vandq_u32(t4[0], t7[0])]);
			{
				let t9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t8[0], t9[0], res[0])]);
				live = R([vbicq_u32(live[0], t8[0])]);
			}
			let t10: R<1> = R([vandq_u32(t4[0], live[0])]);
			let t11 = x4;
			x4 = x4.wrapping_add(1u32);
			t4 = R([vandq_u32(t4[0], live[0])]);
		}
		if any(&live) {
			let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t12[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wave_map_count_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1eb34e55893f8a91(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `order_rank_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ebe18e566b968cc(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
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
		let t11 = ic2162f4df4cdfd21(l, lid0, live, arg0, arg1, arg2);
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = ibb116806632ad0f2(l, lid0, live, t11.as_ptr());
		let t13 = i3bc1f18c01000776(l, lid0, live, t11.as_ptr(), (t11.as_ptr().wrapping_add(108usize) as *const u32).read_unaligned(), x10);
		let t14 = splat(4u32);
		let t15: R<1> = R([vmulq_u32(t14[0], t13[0])]);
		let t16 = splat(t12);
		let t17: R<1> = R([vaddq_u32(t16[0], t15[0])]);
		let t18 = iota(x10.wrapping_add((t11.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned()));
		let t19 = words1(t17);
		stj_u32(live, t18, |j| (x12 as *mut u8).add(t19[j] as usize * 1));
	}
}

/// `delta_batch_out_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ef39435bbf68aee(l: &Launch, lid0: u32, x0: *const u8, arg1: *const u8, arg2: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x0 as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(4usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: *const u8 = core::ptr::null();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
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
			x4 = 0u32;
			loop {
				if !(x4 < a0) { break; }
				x5 = arg1.wrapping_add((x4.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let t4: R<1>;
				let t5 = bits(&live);
				let mut t6 = [0u32; 8];
				let mut t7 = t5;
				while t7 != 0 {
					let j = t7.trailing_zeros() as usize;
					t7 &= t7 - 1;
					let t8 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x5);
					t6[j] = if t8 { u32::MAX } else { 0 };
				}
				t4 = core::mem::transmute::<[u32; 8], R<1>>(t6);
				let t9 = splat(if (arg2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
				let t10: R<1> = R([vandq_u32(t4[0], t9[0])]);
				let t11: R<1> = R([vandq_u32(t10[0], live[0])]);
				if any(&t11) {
					let t12: u32;
					if (((x5.wrapping_add((90u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
						t12 = 1u32;
					} else {
						t12 = 0u32;
					}
					let t13: u32;
					if (((x5.wrapping_add((91u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
						t13 = 2u32;
					} else {
						t13 = 0u32;
					}
					(arg2.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((a1.wrapping_shl(2u32 as u32) | t12) | t13);
					(arg2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
				}
				x6 = 0u32;
				loop {
					if !(x6 < a2) { break; }
					x7 = (arg2.wrapping_add((a3.wrapping_add(x4.wrapping_mul(a2)).wrapping_add(x6) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					if ((x7) != (4294967295u32)) {
						(arg2.wrapping_add((72u32.wrapping_add(x7) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x5.wrapping_add((60u32.wrapping_add(x6) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					}
					let t14 = x6;
					x6 = x6.wrapping_add(1u32);
				}
				let t15 = x4;
				x4 = x4.wrapping_add(1u32);
			}
		}
	}
}

/// `rows_init`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f036dd376d92b34(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: u32) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		(x0.wrapping_add((x2.wrapping_add(x6.wrapping_mul(776u32)).wrapping_add(0u32) as u64) as usize) as *mut u32).write_unaligned((x3.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() & 255u32);
		let t0: i32;
		if (((x3.wrapping_add((((x6) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (65540u32)) {
			t0 = -2147483648i32;
		} else {
			t0 = 0i32;
		}
		(x0.wrapping_add((x2.wrapping_add(x6.wrapping_mul(776u32)).wrapping_add(4u32) as u64) as usize) as *mut i32).write_unaligned(t0);
		let t1 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	(x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(x5);
	(x0.wrapping_add((x1.wrapping_add(20u32) as u64) as usize) as *mut u32).write_unaligned(x4);
	i0dbf0ffad259971c(l, lid0, live, x0, x1.wrapping_add(24u32), x2, x4, 8u32);
}

/// `fx_inputs`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f502b1cead83b08(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
    let a0: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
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

/// `delta_touch`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f5086f597907bbb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = ia285a6ebcf65d0a0(l, lid0, live, x0, x1);
	}
}

