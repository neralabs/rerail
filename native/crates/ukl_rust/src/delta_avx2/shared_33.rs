//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_lower`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i865f67adf0d8e081(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<1>, x5: *const u8, x6: R<1>, x7: bool) -> R<1> {
	let mut x8 = [[0u8; 56]; 8];
	let mut x21: u32 = 0;
	let mut x32: u32 = 0;
	let mut x39: u32 = 0;
	let mut x42: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let mut x49: u32 = 0;
	let mut x63: u32 = 0;
	let mut x71: u32 = 0;
	let mut x84: u32 = 0;
	let mut x92: u32 = 0;
	let [mut x11, mut x12, mut x14, mut x15, mut x19, mut x20, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x31, mut x34, mut x35, mut x36, mut x37, mut x38, mut x40, mut x43, mut x44, mut x48, mut x50, mut x51, mut x56, mut x57, mut x58, mut x59, mut x60, mut x61, mut x62, mut x65, mut x66, mut x67, mut x68, mut x69, mut x70, mut x72, mut x73, mut x74, mut x75, mut x76, mut x78, mut x79, mut x80, mut x81, mut x82, mut x83, mut x86, mut x87, mut x88, mut x89, mut x90, mut x91, mut x94, mut x95, mut x96, mut x97] = [Z1; 60];
	let [mut x9, mut x10, mut x13, mut x16, mut x17, mut x18, mut x30, mut x33, mut x41, mut x52, mut x53, mut x54, mut x55, mut x64, mut x77, mut x85, mut x93] = [Z2; 17];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(56))]);
	let t2: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(56))]);
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	let t6 = i25ec13cf0a7d4524(l, lid0, live, x0, x1, x2, x3, t5);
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
		let t88 = ix_on(live, t0);
		let t89 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t88, 56);
		let t90 = splat(2u32);
		let t91: R<1> = R([vceqq_u32(t89[0], t90[0])]);
		let mut t92 = Z1;
		let t93: R<1> = R([vandq_u32(live[0], t91[0])]);
		let t94: R<1> = R([vbicq_u32(live[0], t91[0])]);
		if any(&t93) {
			let t95 = ix_on(t93, t0);
			let t96 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t95, 56);
			let t97: R<1>;
			let t98 = bits(&t93);
			if t98.count_ones() <= 2 {
				let t99 = core::mem::transmute::<R<1>, [u32; 8]>(t96);
				let mut t100 = [0u32; 8];
				let mut t101 = t98;
				while t101 != 0 {
					let j = t101.trailing_zeros() as usize;
					t101 &= t101 - 1;
					let t102 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t99[j], 4u32);
					t100[j] = t102;
				}
				t97 = core::mem::transmute::<[u32; 8], R<1>>(t100);
			} else {
				let t103 = splat64(x1 as usize as u64);
				t97 = ie9dee7158312ecf0(l, lid0, t93, t103, t96, 4u32);
			}
			t92 = R([vbslq_u32(t93[0], t97[0], t92[0])]);
		}
		{
			t92 = R([vbslq_u32(t94[0], t48[0], t92[0])]);
		}
		x23 = t92;
		let t104 = splat(3u32);
		let t105: R<1> = R([vceqq_u32(x23[0], t104[0])]);
		let t106 = splat(4u32);
		let t107: R<1> = R([vceqq_u32(x23[0], t106[0])]);
		let t108: R<1> = R([vorrq_u32(t105[0], t107[0])]);
		let t109: R<1> = R([vmvnq_u32(x12[0])]);
		let t110: R<1> = R([vandq_u32(t108[0], t109[0])]);
		let t111 = ix_on(live, t0);
		let t112 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t111, 56);
		let t113: R<1> = R([vaddq_u32(x20[0], t85[0])]);
		let t114: R<1> = R([vceqq_u32(t112[0], t113[0])]);
		x24 = R([vandq_u32(t110[0], t114[0])]);
		x25 = R([vorrq_u32(x22[0], x24[0])]);
		let t115: R<1> = R([x9[0]]);
		let t116: R<1> = R([vaddq_u32(x4[0], t48[0])]);
		let t117 = words1(t116);
		stj_u32(live, t115, |j| (x1 as *mut u8).add(t117[j] as usize * 1));
		let t118: R<1> = R([x10[0]]);
		let t119: R<1> = R([vaddq_u32(x4[0], t106[0])]);
		let t120 = words1(t119);
		stj_u32(live, t118, |j| (x1 as *mut u8).add(t120[j] as usize * 1));
		let t121: R<1> = R([x13[0]]);
		let t122 = splat(8u32);
		let t123: R<1> = R([vaddq_u32(x4[0], t122[0])]);
		let t124 = words1(t123);
		stj_u32(live, t121, |j| (x1 as *mut u8).add(t124[j] as usize * 1));
		let t125 = ida30069fe7bd5c1b(l, lid0, live, x0, x9);
		let t126 = splat(12u32);
		let t127: R<1> = R([vaddq_u32(x4[0], t126[0])]);
		let t128 = words1(t127);
		stj_u32(live, t125, |j| (x1 as *mut u8).add(t128[j] as usize * 1));
		let t129 = splat(16u32);
		let t130: R<1> = R([vaddq_u32(x4[0], t129[0])]);
		let t131 = words1(t130);
		stj_u32(live, x19, |j| (x1 as *mut u8).add(t131[j] as usize * 1));
		let mut t132 = Z1;
		let t133: R<1> = R([vandq_u32(live[0], x12[0])]);
		let t134: R<1> = R([vbicq_u32(live[0], x12[0])]);
		{
			t132 = R([vbslq_u32(t133[0], t48[0], t132[0])]);
		}
		{
			let mut t135 = Z1;
			let t136: R<1> = R([vandq_u32(t134[0], x22[0])]);
			let t137: R<1> = R([vbicq_u32(t134[0], x22[0])]);
			{
				t135 = R([vbslq_u32(t136[0], t90[0], t135[0])]);
			}
			{
				t135 = R([vbslq_u32(t137[0], t85[0], t135[0])]);
			}
			t132 = R([vbslq_u32(t134[0], t135[0], t132[0])]);
		}
		x26 = t132;
		let t138 = ix_on(live, t0);
		let t139 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t138, 56);
		let t140: R<1> = R([vceqq_u32(t139[0], t85[0])]);
		let t141: R<1> = R([vandq_u32(live[0], t140[0])]);
		{
			let mut t142 = Z1;
			let t143: R<1> = R([vandq_u32(t141[0], x12[0])]);
			let t144: R<1> = R([vbicq_u32(t141[0], x12[0])]);
			{
				let t145 = splat(5u32);
				t142 = R([vbslq_u32(t143[0], t145[0], t142[0])]);
			}
			{
				t142 = R([vbslq_u32(t144[0], t104[0], t142[0])]);
			}
			x26 = R([vbslq_u32(t141[0], t142[0], x26[0])]);
		}
		let t146 = ix_on(live, t0);
		let t147 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t146, 56);
		let t148: R<1> = R([vceqq_u32(t147[0], t90[0])]);
		let t149: R<1> = R([vandq_u32(live[0], t148[0])]);
		{
			let mut t150 = Z1;
			let t151: R<1> = R([vandq_u32(t149[0], x12[0])]);
			let t152: R<1> = R([vbicq_u32(t149[0], x12[0])]);
			{
				let t153 = splat(6u32);
				t150 = R([vbslq_u32(t151[0], t153[0], t150[0])]);
			}
			{
				let mut t154 = Z1;
				let t155: R<1> = R([vandq_u32(t152[0], x24[0])]);
				let t156: R<1> = R([vbicq_u32(t152[0], x24[0])]);
				{
					let t157 = splat(7u32);
					t154 = R([vbslq_u32(t155[0], t157[0], t154[0])]);
				}
				{
					t154 = R([vbslq_u32(t156[0], t106[0], t154[0])]);
				}
				t150 = R([vbslq_u32(t152[0], t154[0], t150[0])]);
			}
			x26 = R([vbslq_u32(t149[0], t150[0], x26[0])]);
		}
		let t158 = splat(20u32);
		let t159: R<1> = R([vaddq_u32(x4[0], t158[0])]);
		let t160 = words1(t159);
		stj_u32(live, x26, |j| (x1 as *mut u8).add(t160[j] as usize * 1));
		let mut t161 = Z1;
		let t162: R<1> = R([vandq_u32(live[0], x25[0])]);
		let t163: R<1> = R([vbicq_u32(live[0], x25[0])]);
		{
			t161 = R([vbslq_u32(t162[0], t85[0], t161[0])]);
		}
		{
			t161 = R([vbslq_u32(t163[0], t48[0], t161[0])]);
		}
		let t164: R<1> = R([vaddq_u32(x11[0], t161[0])]);
		let t165 = splat(24u32);
		let t166: R<1> = R([vaddq_u32(x4[0], t165[0])]);
		let t167 = words1(t166);
		stj_u32(live, t164, |j| (x1 as *mut u8).add(t167[j] as usize * 1));
		let t168 = splat(28u32);
		let t169: R<1> = R([vaddq_u32(x4[0], t168[0])]);
		let t170 = words1(t169);
		stj_u32(live, t48, |j| (x1 as *mut u8).add(t170[j] as usize * 1));
		let t171 = splat(32u32);
		let t172: R<1> = R([vaddq_u32(x4[0], t171[0])]);
		let t173 = words1(t172);
		stj_u32(live, x14, |j| (x1 as *mut u8).add(t173[j] as usize * 1));
		let t174 = splat(36u32);
		let t175: R<1> = R([vaddq_u32(x4[0], t174[0])]);
		let t176 = words1(t175);
		stj_u32(live, x2, |j| (x1 as *mut u8).add(t176[j] as usize * 1));
		let t177 = splat(40u32);
		let t178: R<1> = R([vaddq_u32(x4[0], t177[0])]);
		let t179 = words1(t178);
		stj_u32(live, x3, |j| (x1 as *mut u8).add(t179[j] as usize * 1));
		let t180 = splat(44u32);
		let t181: R<1> = R([vaddq_u32(x4[0], t180[0])]);
		let t182 = words1(t181);
		stj_u32(live, t48, |j| (x1 as *mut u8).add(t182[j] as usize * 1));
		x27 = t126;
		x28 = t48;
		x29 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x30 = splat64(0u64);
		let t183: R<1> = R([vandq_u32(live[0], x22[0])]);
		if any(&t183) {
			let t184: R<1> = R([vmulq_u32(t106[0], x27[0])]);
			let t185: R<1> = R([vaddq_u32(x4[0], t184[0])]);
			let t186 = splat(7u32);
			let t187 = words1(t185);
			stj_u32(t183, t186, |j| (x1 as *mut u8).add(t187[j] as usize * 1));
			let t188: R<1> = R([x13[0]]);
			let t189: R<1> = R([vaddq_u32(x27[0], t85[0])]);
			let t190: R<1> = R([vmulq_u32(t106[0], t189[0])]);
			let t191: R<1> = R([vaddq_u32(x4[0], t190[0])]);
			let t192 = words1(t191);
			stj_u32(t183, t188, |j| (x1 as *mut u8).add(t192[j] as usize * 1));
			let t193: R<1> = R([vaddq_u32(x27[0], t90[0])]);
			let t194: R<1> = R([vmulq_u32(t106[0], t193[0])]);
			let t195: R<1> = R([vaddq_u32(x4[0], t194[0])]);
			let t196 = words1(t195);
			stj_u32(t183, x14, |j| (x1 as *mut u8).add(t196[j] as usize * 1));
			let t197: R<1> = R([vaddq_u32(x27[0], t104[0])]);
			let t198: R<1> = R([vmulq_u32(t106[0], t197[0])]);
			let t199: R<1> = R([vaddq_u32(x4[0], t198[0])]);
			let t200 = splat(511u32);
			let t201 = words1(t199);
			stj_u32(t183, t200, |j| (x1 as *mut u8).add(t201[j] as usize * 1));
			let t202: R<1> = R([vaddq_u32(x27[0], t106[0])]);
			let t203: R<1> = R([vmulq_u32(t106[0], t202[0])]);
			let t204: R<1> = R([vaddq_u32(x4[0], t203[0])]);
			let t205 = words1(t204);
			stj_u32(t183, t47, |j| (x1 as *mut u8).add(t205[j] as usize * 1));
			let t206 = splat(5u32);
			let t207: R<1> = R([vaddq_u32(x27[0], t206[0])]);
			let t208: R<1> = R([vmulq_u32(t106[0], t207[0])]);
			let t209: R<1> = R([vaddq_u32(x4[0], t208[0])]);
			let t210 = words1(t209);
			stj_u32(t183, t47, |j| (x1 as *mut u8).add(t210[j] as usize * 1));
			let t211 = splat(6u32);
			let t212: R<1> = R([vaddq_u32(x27[0], t211[0])]);
			let t213: R<1> = R([vmulq_u32(t106[0], t212[0])]);
			let t214: R<1> = R([vaddq_u32(x4[0], t213[0])]);
			let t215 = words1(t214);
			stj_u32(t183, t48, |j| (x1 as *mut u8).add(t215[j] as usize * 1));
			x31 = t48;
			x32 = 0u32;
			let mut t216 = t183;
			loop {
				let t217 = splat(x32);
				let t218: R<1> = R([vcltq_u32(t217[0], x14[0])]);
				t216 = R([vandq_u32(t216[0], t218[0])]);
				if !any(&t216) { break; }
				let t219 = x8.as_mut_ptr() as *const u8;
				x34 = i6e23c816121d50bf(l, lid0, t216, x0, x1, t219, 0u32, x32, &mut x33);
				x35 = t48;
				let t220: R<1> = R([vaddq_u32(x27[0], t122[0])]);
				let t221 = splat(4u32.wrapping_mul(x32));
				x36 = R([vaddq_u32(t220[0], t221[0])]);
				let t222: R<1> = R([vmulq_u32(t106[0], x36[0])]);
				let t223: R<1> = R([vaddq_u32(x4[0], t222[0])]);
				let t224 = words1(t223);
				stj_u32(t216, t48, |j| (x1 as *mut u8).add(t224[j] as usize * 1));
				let t225: R<1> = R([vceqq_u32(x34[0], t85[0])]);
				let t226: R<1> = R([vandq_u32(t216[0], t225[0])]);
				if any(&t226) {
					let t227: R<1>;
					let t228 = bits(&t226);
					if t228.count_ones() <= 2 {
						let t229 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
						let t230 = core::mem::transmute::<R<1>, [u32; 8]>(x36);
						let t231 = core::mem::transmute::<R<2>, [u32; 16]>(x33);
						let mut t232 = [0u32; 8];
						let mut t233 = t228;
						while t233 != 0 {
							let j = t233.trailing_zeros() as usize;
							t233 &= t233 - 1;
							let t234 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t229[j], t230[j], ((t231[8 + j] as u64) << 32 | t231[j] as u64) as i64);
							t232[j] = t234;
						}
						t227 = core::mem::transmute::<[u32; 8], R<1>>(t232);
					} else {
						t227 = i942dc814623c258a(l, lid0, t226, x1, x4, x36, x33);
					}
					x37 = t227;
					let t235: R<1> = R([vcneq_u32(x37[0], t47[0])]);
					let t236: R<1> = R([vandq_u32(t226[0], t235[0])]);
					if any(&t236) {
						x34 = R([vbslq_u32(t236[0], t104[0], x34[0])]);
						let t237: R<1> = R([vaddq_u32(x37[0], t85[0])]);
						let t238: R<1> = R([vmulq_u32(t106[0], t237[0])]);
						let t239: R<1> = R([vaddq_u32(x4[0], t238[0])]);
						let t240 = ix_on(t236, t239);
						let t241 = ld_u32(x1 as *const u8, t240, 1);
						x35 = R([vbslq_u32(t236[0], t241[0], x35[0])]);
					}
					let t242: R<1> = R([vbicq_u32(t226[0], t235[0])]);
					{
						let t243: R<1>;
						let t244 = bits(&t242);
						if t244.count_ones() <= 2 {
							let mut t245 = [0u32; 8];
							let mut t246 = t244;
							while t246 != 0 {
								let j = t246.trailing_zeros() as usize;
								t246 &= t246 - 1;
								let t247 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 0u32, 254u32, x32);
								t245[j] = t247;
							}
							t243 = core::mem::transmute::<[u32; 8], R<1>>(t245);
						} else {
							let t248 = ia74b283322bfa4b0(l, lid0, t242, 0u32, 254u32, x32);
							t243 = splat(t248);
						}
						x35 = R([vbslq_u32(t242[0], t243[0], x35[0])]);
					}
				}
				let t249: R<1> = R([vbicq_u32(t216[0], t225[0])]);
				if any(&t249) {
					let t250: R<1> = R([vceqq_u32(x34[0], t211[0])]);
					let t251: R<1> = R([vandq_u32(t249[0], t250[0])]);
					{
						res = R([vbslq_u32(t251[0], t211[0], res[0])]);
						live = R([vbicq_u32(live[0], t251[0])]);
					}
					let t252: R<1> = R([vbicq_u32(t249[0], t250[0])]);
					if any(&t252) {
						let t253: R<1> = R([vceqq_u32(x34[0], t48[0])]);
						let t254: R<1> = R([vandq_u32(t252[0], t253[0])]);
						{
							res = R([vbslq_u32(t254[0], t122[0], res[0])]);
							live = R([vbicq_u32(live[0], t254[0])]);
						}
					}
				}
				let t255: R<1> = R([vandq_u32(t216[0], live[0])]);
				if any(&t255) {
					let t256: R<1> = R([vceqq_u32(x34[0], t106[0])]);
					let t257: R<1> = R([vceqq_u32(x34[0], t206[0])]);
					let t258: R<1> = R([vorrq_u32(t256[0], t257[0])]);
					let t259: R<1> = R([vandq_u32(t255[0], t258[0])]);
					{
						let t260 = splat(1u32.wrapping_shl(x32 as u32));
						let t261: R<1> = R([vorrq_u32(x31[0], t260[0])]);
						x31 = R([vbslq_u32(t259[0], t261[0], x31[0])]);
					}
					let t262: R<1> = R([vmulq_u32(t106[0], x36[0])]);
					let t263: R<1> = R([vaddq_u32(x4[0], t262[0])]);
					let t264 = words1(t263);
					stj_u32(t255, x34, |j| (x1 as *mut u8).add(t264[j] as usize * 1));
					let t265: R<1> = R([vaddq_u32(x36[0], t85[0])]);
					let t266: R<1> = R([vmulq_u32(t106[0], t265[0])]);
					let t267: R<1> = R([vaddq_u32(x4[0], t266[0])]);
					let t268 = words1(t267);
					stj_u32(t255, x35, |j| (x1 as *mut u8).add(t268[j] as usize * 1));
					let t269: R<1> = R([x33[0]]);
					let t270: R<1> = R([vaddq_u32(x36[0], t90[0])]);
					let t271: R<1> = R([vmulq_u32(t106[0], t270[0])]);
					let t272: R<1> = R([vaddq_u32(x4[0], t271[0])]);
					let t273 = words1(t272);
					stj_u32(t255, t269, |j| (x1 as *mut u8).add(t273[j] as usize * 1));
					let t274 = shr64(x33, 32u64 as u32);
					let t275: R<1> = R([t274[0]]);
					let t276: R<1> = R([vaddq_u32(x36[0], t104[0])]);
					let t277: R<1> = R([vmulq_u32(t106[0], t276[0])]);
					let t278: R<1> = R([vaddq_u32(x4[0], t277[0])]);
					let t279 = words1(t278);
					stj_u32(t255, t275, |j| (x1 as *mut u8).add(t279[j] as usize * 1));
				}
				let t280: R<1> = R([vandq_u32(t216[0], live[0])]);
				let t281 = x32;
				x32 = x32.wrapping_add(1u32);
				t216 = R([vandq_u32(t216[0], live[0])]);
			}
			let t282: R<1> = R([vandq_u32(t183[0], live[0])]);
			if any(&t282) {
				let t283: R<1> = R([vaddq_u32(x27[0], t186[0])]);
				let t284: R<1> = R([vmulq_u32(t106[0], t283[0])]);
				let t285: R<1> = R([vaddq_u32(x4[0], t284[0])]);
				let t286 = words1(t285);
				stj_u32(t282, x31, |j| (x1 as *mut u8).add(t286[j] as usize * 1));
				let t287: R<1> = R([vmulq_u32(t106[0], x14[0])]);
				let t288: R<1> = R([vaddq_u32(t122[0], t287[0])]);
				let t289: R<1> = R([vaddq_u32(x27[0], t288[0])]);
				x27 = R([vbslq_u32(t282[0], t289[0], x27[0])]);
				x28 = R([vbslq_u32(t282[0], t85[0], x28[0])]);
				let t290 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x29 = R([vbslq_u32(t282[0], t290[0], x29[0])]);
			}
		}
		if any(&live) {
			let t291: R<1> = R([vandq_u32(live[0], x24[0])]);
			if any(&t291) {
				let t292 = ix_on(t291, t0);
				let t293 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t292, 56);
				let t294: R<1>;
				let t295 = bits(&t291);
				if t295.count_ones() <= 2 {
					let t296 = core::mem::transmute::<R<1>, [u32; 8]>(t293);
					let mut t297 = [0u32; 8];
					let mut t298 = t295;
					while t298 != 0 {
						let j = t298.trailing_zeros() as usize;
						t298 &= t298 - 1;
						let t299 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t296[j], 12u32);
						t297[j] = t299;
					}
					t294 = core::mem::transmute::<[u32; 8], R<1>>(t297);
				} else {
					let t300 = splat64(x1 as usize as u64);
					t294 = ie9dee7158312ecf0(l, lid0, t291, t300, t293, 12u32);
				}
				x38 = t294;
				let t301: R<1> = R([vmulq_u32(t106[0], x27[0])]);
				let t302: R<1> = R([vaddq_u32(x4[0], t301[0])]);
				let t303 = splat(7u32);
				let t304 = words1(t302);
				stj_u32(t291, t303, |j| (x1 as *mut u8).add(t304[j] as usize * 1));
				let t305 = ix_on(t291, t0);
				let t306 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t305, 56);
				let t307: R<1>;
				let t308 = bits(&t291);
				if t308.count_ones() <= 2 {
					let t309 = core::mem::transmute::<R<1>, [u32; 8]>(t306);
					let mut t310 = [0u32; 8];
					let mut t311 = t308;
					while t311 != 0 {
						let j = t311.trailing_zeros() as usize;
						t311 &= t311 - 1;
						let t312 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t309[j], 8u32);
						t310[j] = t312;
					}
					t307 = core::mem::transmute::<[u32; 8], R<1>>(t310);
				} else {
					let t313 = splat64(x1 as usize as u64);
					t307 = ie9dee7158312ecf0(l, lid0, t291, t313, t306, 8u32);
				}
				let t314: R<1>;
				let t315 = bits(&t291);
				if t315.count_ones() <= 2 {
					let t316 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let t317 = core::mem::transmute::<R<1>, [u32; 8]>(t307);
					let mut t318 = [0u32; 8];
					let mut t319 = t315;
					while t319 != 0 {
						let j = t319.trailing_zeros() as usize;
						t319 &= t319 - 1;
						let t320 = ifb675e8bacc06e11(l, lid0, splat(u32::MAX), t316[j], t317[j], 0u32);
						t318[j] = t320;
					}
					t314 = core::mem::transmute::<[u32; 8], R<1>>(t318);
				} else {
					t314 = iac93a5ecc9e9f7cf(l, lid0, t291, x2, t307, t48);
				}
				let t321: R<1> = R([vaddq_u32(x27[0], t85[0])]);
				let t322: R<1> = R([vmulq_u32(t106[0], t321[0])]);
				let t323: R<1> = R([vaddq_u32(x4[0], t322[0])]);
				let t324 = words1(t323);
				stj_u32(t291, t314, |j| (x1 as *mut u8).add(t324[j] as usize * 1));
				let t325: R<1> = R([vaddq_u32(x38[0], t85[0])]);
				let t326: R<1> = R([vaddq_u32(x27[0], t90[0])]);
				let t327: R<1> = R([vmulq_u32(t106[0], t326[0])]);
				let t328: R<1> = R([vaddq_u32(x4[0], t327[0])]);
				let t329 = words1(t328);
				stj_u32(t291, t325, |j| (x1 as *mut u8).add(t329[j] as usize * 1));
				let t330: R<1> = R([vaddq_u32(x27[0], t104[0])]);
				let t331: R<1> = R([vmulq_u32(t106[0], t330[0])]);
				let t332: R<1> = R([vaddq_u32(x4[0], t331[0])]);
				let t333 = splat(511u32);
				let t334 = words1(t332);
				stj_u32(t291, t333, |j| (x1 as *mut u8).add(t334[j] as usize * 1));
				let t335 = ix_on(t291, t0);
				let t336 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t335, 56);
				let t337: R<1>;
				let t338 = bits(&t291);
				if t338.count_ones() <= 2 {
					let t339 = core::mem::transmute::<R<1>, [u32; 8]>(t336);
					let mut t340 = [0u32; 8];
					let mut t341 = t338;
					while t341 != 0 {
						let j = t341.trailing_zeros() as usize;
						t341 &= t341 - 1;
						let t342 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t339[j], 0u32);
						t340[j] = t342;
					}
					t337 = core::mem::transmute::<[u32; 8], R<1>>(t340);
				} else {
					let t343 = splat64(x1 as usize as u64);
					t337 = ie9dee7158312ecf0(l, lid0, t291, t343, t336, 0u32);
				}
				let t344: R<1> = R([vaddq_u32(x27[0], t106[0])]);
				let t345: R<1> = R([vmulq_u32(t106[0], t344[0])]);
				let t346: R<1> = R([vaddq_u32(x4[0], t345[0])]);
				let t347 = words1(t346);
				stj_u32(t291, t337, |j| (x1 as *mut u8).add(t347[j] as usize * 1));
				let t348 = splat(5u32);
				let t349: R<1> = R([vaddq_u32(x27[0], t348[0])]);
				let t350: R<1> = R([vmulq_u32(t106[0], t349[0])]);
				let t351: R<1> = R([vaddq_u32(x4[0], t350[0])]);
				let t352 = splat(4294967293u32);
				let t353 = words1(t351);
				stj_u32(t291, t352, |j| (x1 as *mut u8).add(t353[j] as usize * 1));
				let t354 = splat(6u32);
				let t355: R<1> = R([vaddq_u32(x27[0], t354[0])]);
				let t356: R<1> = R([vmulq_u32(t106[0], t355[0])]);
				let t357: R<1> = R([vaddq_u32(x4[0], t356[0])]);
				let t358 = words1(t357);
				stj_u32(t291, t48, |j| (x1 as *mut u8).add(t358[j] as usize * 1));
				let t359: R<1> = R([vaddq_u32(x27[0], t303[0])]);
				let t360: R<1> = R([vmulq_u32(t106[0], t359[0])]);
				let t361: R<1> = R([vaddq_u32(x4[0], t360[0])]);
				let t362 = words1(t361);
				stj_u32(t291, t48, |j| (x1 as *mut u8).add(t362[j] as usize * 1));
				x39 = 0u32;
				let mut t363 = t291;
				loop {
					let t364 = splat(x39);
					let t365: R<1> = R([vcleq_u32(t364[0], x38[0])]);
					t363 = R([vandq_u32(t363[0], t365[0])]);
					if !any(&t363) { break; }
					let t366: R<1> = R([vaddq_u32(x27[0], t122[0])]);
					let t367 = splat(4u32.wrapping_mul(x39));
					x40 = R([vaddq_u32(t366[0], t367[0])]);
					let t368 = splat(x39);
					let t369: R<1> = R([vcltq_u32(t368[0], x38[0])]);
					let mut t370 = Z2;
					let t371: R<1> = R([vandq_u32(t363[0], t369[0])]);
					let t372: R<1> = R([vbicq_u32(t363[0], t369[0])]);
					if any(&t371) {
						let t373 = ix_on(t371, t0);
						let t374 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t373, 56);
						let t375: R<2>;
						let t376 = bits(&t371);
						if t376.count_ones() <= 2 {
							let t377 = core::mem::transmute::<R<1>, [u32; 8]>(t374);
							let mut t378 = [0u32; 16];
							let mut t379 = t376;
							while t379 != 0 {
								let j = t379.trailing_zeros() as usize;
								t379 &= t379 - 1;
								let t380 = ib6f5ad8b632b4f82(l, lid0, splat(u32::MAX), x1, t377[j], x39);
								let t381: u64 = t380 as u64;
								t378[j] = t381 as u32;
								t378[8 + j] = (t381 >> 32) as u32;
							}
							t375 = core::mem::transmute::<[u32; 16], R<2>>(t378);
						} else {
							let t382 = splat64(x1 as usize as u64);
							let t383 = splat(x39);
							t375 = if30d68ace53489cf(l, lid0, t371, t382, t374, t383);
						}
						t370 = R(core::array::from_fn(|r| vbslq_u32(t371[0], t375[r], t370[r])));
					}
					{
						let t384 = splat64(0i64 as u64);
						t370 = R(core::array::from_fn(|r| vbslq_u32(t372[0], t384[r], t370[r])));
					}
					x41 = t370;
					let t385 = splat(x39);
					let t386: R<1> = R([vcltq_u32(t385[0], x38[0])]);
					let mut t387 = Z1;
					let t388: R<1> = R([vandq_u32(t363[0], t386[0])]);
					let t389: R<1> = R([vbicq_u32(t363[0], t386[0])]);
					{
						t387 = R([vbslq_u32(t388[0], t85[0], t387[0])]);
					}
					{
						t387 = R([vbslq_u32(t389[0], t354[0], t387[0])]);
					}
					let t390: R<1> = R([vmulq_u32(t106[0], x40[0])]);
					let t391: R<1> = R([vaddq_u32(x4[0], t390[0])]);
					let t392 = words1(t391);
					stj_u32(t363, t387, |j| (x1 as *mut u8).add(t392[j] as usize * 1));
					let t393 = splat(x39);
					let t394: R<1> = R([vcltq_u32(t393[0], x38[0])]);
					let mut t395 = Z1;
					let t396: R<1> = R([vandq_u32(t363[0], t394[0])]);
					let t397: R<1> = R([vbicq_u32(t363[0], t394[0])]);
					if any(&t396) {
						let t398: R<1>;
						let t399 = bits(&t396);
						if t399.count_ones() <= 2 {
							let mut t400 = [0u32; 8];
							let mut t401 = t399;
							while t401 != 0 {
								let j = t401.trailing_zeros() as usize;
								t401 &= t401 - 1;
								let t402 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 0u32, 254u32, x39);
								t400[j] = t402;
							}
							t398 = core::mem::transmute::<[u32; 8], R<1>>(t400);
						} else {
							let t403 = ia74b283322bfa4b0(l, lid0, t396, 0u32, 254u32, x39);
							t398 = splat(t403);
						}
						t395 = R([vbslq_u32(t396[0], t398[0], t395[0])]);
					}
					{
						t395 = R([vbslq_u32(t397[0], t48[0], t395[0])]);
					}
					let t404: R<1> = R([vaddq_u32(x40[0], t85[0])]);
					let t405: R<1> = R([vmulq_u32(t106[0], t404[0])]);
					let t406: R<1> = R([vaddq_u32(x4[0], t405[0])]);
					let t407 = words1(t406);
					stj_u32(t363, t395, |j| (x1 as *mut u8).add(t407[j] as usize * 1));
					let t408: R<1> = R([x41[0]]);
					let t409: R<1> = R([vaddq_u32(x40[0], t90[0])]);
					let t410: R<1> = R([vmulq_u32(t106[0], t409[0])]);
					let t411: R<1> = R([vaddq_u32(x4[0], t410[0])]);
					let t412 = words1(t411);
					stj_u32(t363, t408, |j| (x1 as *mut u8).add(t412[j] as usize * 1));
					let t413 = shr64(x41, 32u64 as u32);
					let t414: R<1> = R([t413[0]]);
					let t415: R<1> = R([vaddq_u32(x40[0], t104[0])]);
					let t416: R<1> = R([vmulq_u32(t106[0], t415[0])]);
					let t417: R<1> = R([vaddq_u32(x4[0], t416[0])]);
					let t418 = words1(t417);
					stj_u32(t363, t414, |j| (x1 as *mut u8).add(t418[j] as usize * 1));
					let t419: R<1> = R([vandq_u32(t363[0], live[0])]);
					let t420 = x39;
					x39 = x39.wrapping_add(1u32);
				}
				let t421: R<1> = R([vaddq_u32(x38[0], t85[0])]);
				let t422: R<1> = R([vmulq_u32(t106[0], t421[0])]);
				let t423: R<1> = R([vaddq_u32(t122[0], t422[0])]);
				let t424: R<1> = R([vaddq_u32(x27[0], t423[0])]);
				x27 = R([vbslq_u32(t291[0], t424[0], x27[0])]);
				x28 = R([vbslq_u32(t291[0], t85[0], x28[0])]);
				let t425 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x29 = R([vbslq_u32(t291[0], t425[0], x29[0])]);
			}
			x42 = 0u32;
			let mut t426 = live;
			loop {
				let t427 = splat(x42);
				let t428: R<1> = R([vcltq_u32(t427[0], x11[0])]);
				t426 = R([vandq_u32(t426[0], t428[0])]);
				if !any(&t426) { break; }
				let mut t429 = Z1;
				x43 = t47;
				let t430: R<1> = R([vcneq_u32(x19[0], t47[0])]);
				let t431: R<1> = R([vandq_u32(vdupq_n_u32(if x42 == 0u32 { u32::MAX } else { 0 }), t430[0])]);
				let t432: R<1> = R([vandq_u32(t426[0], t431[0])]);
				{
					x43 = R([vbslq_u32(t432[0], x19[0], x43[0])]);
				}
				let t433: R<1> = R([vbicq_u32(t426[0], t431[0])]);
				if any(&t433) {
					let t434: R<1> = R([vcneq_u32(x19[0], t47[0])]);
					let t435: R<1> = R([vorrq_u32(vdupq_n_u32(if x42 > 0u32 { u32::MAX } else { 0 }), t434[0])]);
					x44 = R([vorrq_u32(t435[0], x25[0])]);
					x45 = 0u32;
					let mut t436 = t433;
					loop {
						let t437 = splat(x45);
						let t438: R<1> = R([vcltq_u32(t437[0], x11[0])]);
						let t439: R<1> = R([vceqq_u32(x43[0], t47[0])]);
						let t440: R<1> = R([vandq_u32(t438[0], t439[0])]);
						let t441: R<1> = R([vandq_u32(t440[0], x44[0])]);
						t436 = R([vandq_u32(t436[0], t441[0])]);
						if !any(&t436) { break; }
						let t442 = shr64(x30, (x45 as u64) as u32);
						let t443: R<1> = R([vandq_u32(t442[0], t85[0])]);
						let t444 = eq64(cat_w(t443, Z1), splat64(0u64));
						let t445: R<1> = R([vandq_u32(t436[0], t444[0])]);
						let mut t446: R<1> = t444;
						if any(&t445) {
							let t447 = i7180106298b3c50f(l, lid0, t445, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x4, x27, x45, x12, x22, x13);
							t446 = R([vbslq_u32(t445[0], t447[0], t446[0])]);
						}
						let t448: R<1> = R([vandq_u32(t436[0], t446[0])]);
						{
							let t449 = splat(x45);
							x43 = R([vbslq_u32(t448[0], t449[0], x43[0])]);
						}
						let t450: R<1> = R([vandq_u32(t436[0], live[0])]);
						let t451 = x45;
						x45 = x45.wrapping_add(1u32);
					}
					let t452: R<1> = R([vceqq_u32(x43[0], t47[0])]);
					let t453: R<1> = R([vandq_u32(t433[0], t452[0])]);
					if any(&t453) {
						x46 = 0u32;
						let mut t454 = t453;
						loop {
							let t455 = splat(x46);
							let t456: R<1> = R([vcltq_u32(t455[0], x11[0])]);
							let t457: R<1> = R([vceqq_u32(x43[0], t47[0])]);
							let t458: R<1> = R([vandq_u32(t456[0], t457[0])]);
							t454 = R([vandq_u32(t454[0], t458[0])]);
							if !any(&t454) { break; }
							let t459 = shr64(x30, (x46 as u64) as u32);
							let t460: R<1> = R([vandq_u32(t459[0], t85[0])]);
							let t461 = eq64(cat_w(t460, Z1), splat64(0u64));
							let t462: R<1> = R([vandq_u32(t454[0], t461[0])]);
							let mut t463: R<1> = t461;
							if any(&t462) {
								let t464 = splat(x46);
								let t465 = i457d8bae70a5d568(l, lid0, t462, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, t464, x30, x4, x27);
								let t466: R<1> = R([vmvnq_u32(t465[0])]);
								t463 = R([vbslq_u32(t462[0], t466[0], t463[0])]);
							}
							let t467: R<1> = R([vandq_u32(t454[0], t463[0])]);
							{
								let t468 = splat(x46);
								x43 = R([vbslq_u32(t467[0], t468[0], x43[0])]);
							}
							let t469: R<1> = R([vandq_u32(t454[0], live[0])]);
							let t470 = x46;
							x46 = x46.wrapping_add(1u32);
						}
						x47 = 0u32;
						let mut t471 = t453;
						loop {
							let t472 = bits(&t471);
							if t472.count_ones() <= 2 {
								let mut t473 = t472;
								while t473 != 0 {
									let j = t473.trailing_zeros() as usize;
									t473 &= t473 - 1;
									let t474 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
									let mut x11_j: u32 = t474[j];
									let t475 = core::mem::transmute::<R<2>, [u32; 16]>(x30);
									let mut x30_j: u64 = (t475[8 + j] as u64) << 32 | t475[j] as u64;
									let t476 = core::mem::transmute::<R<1>, [u32; 8]>(x43);
									let mut x43_j: u32 = t476[j];
									let mut x47_j: u32 = x47;
									loop {
										let mut t477: bool = x47_j < x11_j;
										if t477 {
											t477 = x43_j == 4294967295u32;
										}
										if !t477 { break; }
										if (((((x30_j).wrapping_shr((((x47_j) as u64)) as u32)) & (1u64))) == (0u64)) {
											x43_j = x47_j;
										}
										let t478 = x47_j;
										x47_j = x47_j.wrapping_add(1u32);
									}
									let mut t479 = words1(x43);
									t479[j] = x43_j as u32;
									x43 = regs1(t479);
								}
								break;
							}
							let t480 = splat(x47);
							let t481: R<1> = R([vcltq_u32(t480[0], x11[0])]);
							let t482: R<1> = R([vceqq_u32(x43[0], t47[0])]);
							let t483: R<1> = R([vandq_u32(t481[0], t482[0])]);
							t471 = R([vandq_u32(t471[0], t483[0])]);
							if !any(&t471) { break; }
							let t484 = shr64(x30, (x47 as u64) as u32);
							let t485: R<1> = R([vandq_u32(t484[0], t85[0])]);
							let t486 = eq64(cat_w(t485, Z1), splat64(0u64));
							let t487: R<1> = R([vandq_u32(t471[0], t486[0])]);
							{
								let t488 = splat(x47);
								x43 = R([vbslq_u32(t487[0], t488[0], x43[0])]);
							}
							let t489: R<1> = R([vandq_u32(t471[0], live[0])]);
							let t490 = x47;
							x47 = x47.wrapping_add(1u32);
						}
						let mut t491 = splat(if x7 { u32::MAX } else { 0 });
						if (x7) {
							t491 = i4b7e24b243d536fa(l, lid0, t453, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x43);
						}
						let t492: R<1> = R([vandq_u32(t453[0], t491[0])]);
						if any(&t492) {
							x48 = t47;
							x49 = 0u32;
							let mut t493 = t492;
							loop {
								let t494: R<1> = R([vceqq_u32(x48[0], t47[0])]);
								let t495: R<1> = R([vandq_u32(vdupq_n_u32(if x49 < 64u32 { u32::MAX } else { 0 }), t494[0])]);
								t493 = R([vandq_u32(t493[0], t495[0])]);
								if !any(&t493) { break; }
								let t496 = splat(x49);
								let t497: R<1> = R([vaddq_u32(x6[0], t496[0])]);
								let t498 = ix_on(t493, t497);
								x50 = ld_u8(x5 as *const u8, t498, 1);
								let t499: R<1> = R([vcltq_u32(x50[0], x11[0])]);
								let t500: R<1> = R([x50[0]]);
								let t501 = shrv64(x30, t500);
								let t502: R<1> = R([vandq_u32(t501[0], t85[0])]);
								let t503 = eq64(cat_w(t502, Z1), splat64(0u64));
								let t504: R<1> = R([vandq_u32(t499[0], t503[0])]);
								let t505: R<1> = R([vandq_u32(t493[0], t504[0])]);
								let mut t506: R<1> = t504;
								if any(&t505) {
									let t507 = i4b7e24b243d536fa(l, lid0, t505, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x50);
									t506 = R([vbslq_u32(t505[0], t507[0], t506[0])]);
								}
								let t508: R<1> = R([vandq_u32(t493[0], t506[0])]);
								let mut t509: R<1> = t506;
								if any(&t508) {
									let t510 = i457d8bae70a5d568(l, lid0, t508, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x50, x30, x4, x27);
									let t511: R<1> = R([vmvnq_u32(t510[0])]);
									t509 = R([vbslq_u32(t508[0], t511[0], t509[0])]);
								}
								let t512: R<1> = R([vandq_u32(t493[0], t509[0])]);
								{
									x48 = R([vbslq_u32(t512[0], x50[0], x48[0])]);
								}
								let t513: R<1> = R([vandq_u32(t493[0], live[0])]);
								let t514 = x49;
								x49 = x49.wrapping_add(1u32);
							}
							let t515: R<1> = R([vcneq_u32(x48[0], t47[0])]);
							let t516: R<1> = R([vandq_u32(t492[0], t515[0])]);
							{
								x43 = R([vbslq_u32(t516[0], x48[0], x43[0])]);
							}
						}
					}
				}
				let t517: R<1> = R([x43[0]]);
				let t518 = shlv64(splat64(1u64), t517);
				let t519 = x30 | t518;
				x30 = R(core::array::from_fn(|r| vbslq_u32(t426[0], t519[r], x30[r])));
				let t520 = splat64(x1 as usize as u64);
				x51 = i46561ee2326a7aac(l, lid0, t426, x0, t520, x8.as_mut_ptr() as *const u8, 0u32, x43);
				let t521 = splat64(x1 as usize as u64);
				let t522 = x8.as_mut_ptr() as *const u8;
				i8cd572f379eaf597(l, lid0, t426, x0, t521, t522, 0u32, x51, &mut x52, &mut x53);
				let t523 = splat64(x1 as usize as u64);
				x54 = i9aec6ffaeb57f43e(l, lid0, t426, x0, t523, x8.as_mut_ptr() as *const u8, 0u32, x51);
				let t524 = splat64(x1 as usize as u64);
				x55 = if0e23a56bbb9ac5f(l, lid0, t426, x0, t524, x8.as_mut_ptr() as *const u8, 0u32, x51);
				let t525 = splat64(x1 as usize as u64);
				x56 = iadc3227e2a0c73d1(l, lid0, t426, x0, t525, x8.as_mut_ptr() as *const u8, 0u32, x51);
				let t526 = eq64(x54, x18);
				let t527: R<1> = R([vandq_u32(t426[0], t526[0])]);
				if any(&t527) {
					x57 = x27;
					x58 = i35493cba2245b8f3(l, lid0, t527, x0, x1, x4, x27, x9, x10, x51, &mut x28, &mut x57);
					let t528: R<1> = R([vcneq_u32(x58[0], t48[0])]);
					let t529: R<1> = R([vandq_u32(t527[0], t528[0])]);
					{
						res = R([vbslq_u32(t529[0], x58[0], res[0])]);
						live = R([vbicq_u32(live[0], t529[0])]);
					}
					let t530: R<1> = R([vbicq_u32(vandq_u32(t527[0], live[0]), t429[0])]);
					if any(&t530) {
						x27 = R([vbslq_u32(t530[0], x57[0], x27[0])]);
						t429 = R([vorrq_u32(t429[0], t530[0])]);
					}
				}
				let t531: R<1> = R([vbicq_u32(vandq_u32(t426[0], live[0]), t429[0])]);
				if any(&t531) {
					let t532: R<1> = R([vcneq_u32(x19[0], t47[0])]);
					x59 = R([vandq_u32(vdupq_n_u32(if x42 == 0u32 { u32::MAX } else { 0 }), t532[0])]);
					let t533: R<1> = R([vceqq_u32(x19[0], t47[0])]);
					let t534 = eq64(x54, x16);
					let t535: R<1> = R([vorrq_u32(t533[0], t534[0])]);
					let mut t536 = Z1;
					let t537: R<1> = R([vandq_u32(t531[0], t535[0])]);
					let t538: R<1> = R([vbicq_u32(t531[0], t535[0])]);
					{
						t536 = R([vbslq_u32(t537[0], t48[0], t536[0])]);
					}
					{
						let mut t539 = Z1;
						let t540: R<1> = R([vandq_u32(t538[0], x59[0])]);
						let t541: R<1> = R([vbicq_u32(t538[0], x59[0])]);
						{
							t539 = R([vbslq_u32(t540[0], t90[0], t539[0])]);
						}
						{
							let t542: R<1> = R([vcltq_u32(x43[0], x19[0])]);
							let mut t543 = Z1;
							let t544: R<1> = R([vandq_u32(t541[0], t542[0])]);
							let t545: R<1> = R([vbicq_u32(t541[0], t542[0])]);
							{
								t543 = R([vbslq_u32(t544[0], t106[0], t543[0])]);
							}
							{
								t543 = R([vbslq_u32(t545[0], t104[0], t543[0])]);
							}
							t539 = R([vbslq_u32(t541[0], t543[0], t539[0])]);
						}
						t536 = R([vbslq_u32(t538[0], t539[0], t536[0])]);
					}
					x60 = t536;
					x61 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x62 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x63 = 0u32;
					let mut t546 = t531;
					loop {
						let t547 = splat(x63);
						let t548: R<1> = R([vcltq_u32(t547[0], x56[0])]);
						t546 = R([vandq_u32(t546[0], t548[0])]);
						if !any(&t546) { break; }
						let t549 = splat64(x1 as usize as u64);
						let t550 = splat(x63);
						let t551 = x8.as_mut_ptr() as *const u8;
						x65 = i32816739e65cf974(l, lid0, t546, x0, t549, t551, 0u32, x51, t550, &mut x64);
						let t552: R<1> = R([vceqq_u32(x65[0], t48[0])]);
						let t553: R<1> = R([vandq_u32(t546[0], t552[0])]);
						{
							res = R([vbslq_u32(t553[0], t122[0], res[0])]);
							live = R([vbicq_u32(live[0], t553[0])]);
						}
						let t554: R<1> = R([vandq_u32(t546[0], live[0])]);
						if any(&t554) {
							let t555: R<1> = R([vceqq_u32(x65[0], t85[0])]);
							let t556: R<1> = R([vandq_u32(t554[0], t555[0])]);
							let mut t557: R<1> = t555;
							if any(&t556) {
								let t558: R<1>;
								let t559 = bits(&t556);
								if t559.count_ones() <= 2 {
									let t560 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let t561 = core::mem::transmute::<R<1>, [u32; 8]>(x27);
									let t562 = core::mem::transmute::<R<2>, [u32; 16]>(x64);
									let mut t563 = [0u32; 8];
									let mut t564 = t559;
									while t564 != 0 {
										let j = t564.trailing_zeros() as usize;
										t564 &= t564 - 1;
										let t565 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t560[j], t561[j], ((t562[8 + j] as u64) << 32 | t562[j] as u64) as i64);
										t563[j] = t565;
									}
									t558 = core::mem::transmute::<[u32; 8], R<1>>(t563);
								} else {
									t558 = i942dc814623c258a(l, lid0, t556, x1, x4, x27, x64);
								}
								let t566: R<1> = R([vceqq_u32(t558[0], t47[0])]);
								t557 = R([vbslq_u32(t556[0], t566[0], t557[0])]);
							}
							let t567: R<1> = R([vandq_u32(t554[0], t557[0])]);
							{
								let t568 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x61 = R([vbslq_u32(t567[0], t568[0], x61[0])]);
							}
							let t569 = splat(6u32);
							let t570: R<1> = R([vceqq_u32(x65[0], t569[0])]);
							let t571: R<1> = R([vandq_u32(t554[0], t570[0])]);
							{
								let t572 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x62 = R([vbslq_u32(t571[0], t572[0], x62[0])]);
							}
						}
						let t573: R<1> = R([vandq_u32(t546[0], live[0])]);
						let t574 = x63;
						x63 = x63.wrapping_add(1u32);
						t546 = R([vandq_u32(t546[0], live[0])]);
					}
					let t575: R<1> = R([vbicq_u32(vandq_u32(t531[0], live[0]), t429[0])]);
					if any(&t575) {
						let t576 = eq64(x54, x16);
						let mut t577 = Z1;
						let t578: R<1> = R([vandq_u32(t575[0], t576[0])]);
						let t579: R<1> = R([vbicq_u32(t575[0], t576[0])]);
						{
							t577 = R([vbslq_u32(t578[0], t47[0], t577[0])]);
						}
						if any(&t579) {
							let t580: R<1>;
							let t581 = bits(&t579);
							if t581.count_ones() <= 2 {
								let t582 = core::mem::transmute::<R<2>, [u32; 16]>(x55);
								let t583 = core::mem::transmute::<R<1>, [u32; 8]>(x56);
								let mut t584 = [0u32; 8];
								let mut t585 = t581;
								while t585 != 0 {
									let j = t585.trailing_zeros() as usize;
									t585 &= t585 - 1;
									let t586 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t582[8 + j] as u64) << 32 | t582[j] as u64) as i64, t583[j]);
									t584[j] = t586;
								}
								t580 = core::mem::transmute::<[u32; 8], R<1>>(t584);
							} else {
								let t587 = splat64(x1 as usize as u64);
								t580 = if1a36b5535dd44a3(l, lid0, t579, t587, x55, x56);
							}
							t577 = R([vbslq_u32(t579[0], t580[0], t577[0])]);
						}
						x66 = t577;
						x69 = t48;
						let t588 = eq64(x54, x16);
						let t589: R<1> = R([vandq_u32(t575[0], t588[0])]);
						if any(&t589) {
							x70 = t47;
							x71 = 0u32;
							let mut t590 = t589;
							loop {
								let t591: R<1> = R([vceqq_u32(x70[0], t47[0])]);
								let t592: R<1> = R([vandq_u32(vdupq_n_u32(if x71 < 6u32 { u32::MAX } else { 0 }), t591[0])]);
								t590 = R([vandq_u32(t590[0], t592[0])]);
								if !any(&t590) { break; }
								let t593: R<2>;
								let t594 = bits(&t590);
								if t594.count_ones() <= 2 {
									let mut t595 = [0u32; 16];
									let mut t596 = t594;
									while t596 != 0 {
										let j = t596.trailing_zeros() as usize;
										t596 &= t596 - 1;
										let t597 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x71));
										let t598: u64 = t597 as u64;
										t595[j] = t598 as u32;
										t595[8 + j] = (t598 >> 32) as u32;
									}
									t593 = core::mem::transmute::<[u32; 16], R<2>>(t595);
								} else {
									let t599 = i33c18fc931fb820f(l, lid0, t590, x1, 7u32.wrapping_add(x71));
									t593 = splat64(t599 as u64);
								}
								let t600 = ne64(t593, splat64(0i64 as u64));
								let t601: R<1> = R([vandq_u32(t590[0], t600[0])]);
								let mut t602: R<1> = t600;
								if any(&t601) {
									let t603: R<2>;
									let t604 = bits(&t601);
									if t604.count_ones() <= 2 {
										let mut t605 = [0u32; 16];
										let mut t606 = t604;
										while t606 != 0 {
											let j = t606.trailing_zeros() as usize;
											t606 &= t606 - 1;
											let t607 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x71));
											let t608: u64 = t607 as u64;
											t605[j] = t608 as u32;
											t605[8 + j] = (t608 >> 32) as u32;
										}
										t603 = core::mem::transmute::<[u32; 16], R<2>>(t605);
									} else {
										let t609 = i33c18fc931fb820f(l, lid0, t601, x1, 7u32.wrapping_add(x71));
										t603 = splat64(t609 as u64);
									}
									let t610 = eq64(t603, x55);
									t602 = R([vbslq_u32(t601[0], t610[0], t602[0])]);
								}
								let t611: R<1> = R([vandq_u32(t590[0], t602[0])]);
								{
									let t612 = splat(x71);
									x70 = R([vbslq_u32(t611[0], t612[0], x70[0])]);
								}
								let t613: R<1> = R([vandq_u32(t590[0], live[0])]);
								let t614 = x71;
								x71 = x71.wrapping_add(1u32);
							}
							let t615: R<1> = R([vceqq_u32(x70[0], t47[0])]);
							let t616: R<1> = R([vandq_u32(t589[0], t615[0])]);
							{
								let t617 = splat(7u32);
								res = R([vbslq_u32(t616[0], t617[0], res[0])]);
								live = R([vbicq_u32(live[0], t616[0])]);
							}
							let t618: R<1> = R([vbicq_u32(vandq_u32(t589[0], live[0]), t429[0])]);
							if any(&t618) {
								let t619: R<1> = R([vorrq_u32(x61[0], x62[0])]);
								let t620: R<1> = R([vandq_u32(t618[0], t619[0])]);
								{
									let t621 = splat(5u32);
									res = R([vbslq_u32(t620[0], t621[0], res[0])]);
									live = R([vbicq_u32(live[0], t620[0])]);
								}
								let t622: R<1> = R([vbicq_u32(vandq_u32(t618[0], live[0]), t429[0])]);
								if any(&t622) {
									let t623 = splat(5u32);
									x67 = R([vbslq_u32(t622[0], t623[0], x67[0])]);
									x68 = R([vbslq_u32(t622[0], x70[0], x68[0])]);
								}
							}
						}
						let t624: R<1> = R([vbicq_u32(t575[0], t588[0])]);
						if any(&t624) {
							let t625 = eq64(x54, x17);
							let t626: R<1> = R([vandq_u32(t624[0], t625[0])]);
							if any(&t626) {
								let t627: R<1> = R([vmvnq_u32(x59[0])]);
								let t628: R<1> = R([vandq_u32(t627[0], x61[0])]);
								let t629: R<1> = R([vandq_u32(t626[0], t628[0])]);
								{
									res = R([vbslq_u32(t629[0], t106[0], res[0])]);
									live = R([vbicq_u32(live[0], t629[0])]);
								}
								let t630: R<1> = R([vbicq_u32(vandq_u32(t626[0], live[0]), t429[0])]);
								if any(&t630) {
									let mut t631 = Z1;
									let t632: R<1> = R([vandq_u32(t630[0], x59[0])]);
									let t633: R<1> = R([vbicq_u32(t630[0], x59[0])]);
									{
										t631 = R([vbslq_u32(t632[0], t85[0], t631[0])]);
									}
									{
										t631 = R([vbslq_u32(t633[0], t106[0], t631[0])]);
									}
									x67 = R([vbslq_u32(t630[0], t631[0], x67[0])]);
									let t634: R<1> = R([vceqq_u32(x66[0], t47[0])]);
									let mut t635 = Z1;
									let t636: R<1> = R([vandq_u32(t630[0], t634[0])]);
									let t637: R<1> = R([vbicq_u32(t630[0], t634[0])]);
									{
										let t638 = splat(255u32);
										t635 = R([vbslq_u32(t636[0], t638[0], t635[0])]);
									}
									{
										t635 = R([vbslq_u32(t637[0], x66[0], t635[0])]);
									}
									x68 = R([vbslq_u32(t630[0], t635[0], x68[0])]);
									x69 = R([vbslq_u32(t630[0], t85[0], x69[0])]);
								}
							}
							let t639: R<1> = R([vbicq_u32(t624[0], t625[0])]);
							if any(&t639) {
								let t640: R<1> = R([vmvnq_u32(x12[0])]);
								let t641: R<1> = R([vandq_u32(x62[0], t640[0])]);
								let t642: R<1> = R([vmvnq_u32(x22[0])]);
								let t643: R<1> = R([vandq_u32(t641[0], t642[0])]);
								let t644: R<1> = R([vorrq_u32(x61[0], t643[0])]);
								let t645: R<1> = R([vbicq_u32(t639[0], t644[0])]);
								let mut t646: R<1> = t644;
								if any(&t645) {
									let t647: R<1> = R([vmvnq_u32(x12[0])]);
									let t648: R<1> = R([vandq_u32(t645[0], t647[0])]);
									let mut t649: R<1> = t647;
									if any(&t648) {
										let t650 = eq64(x55, x13);
										let t651: R<1> = R([vbicq_u32(t648[0], t650[0])]);
										let mut t652: R<1> = t650;
										if any(&t651) {
											let t653 = i754acf1eb9c44677(l, lid0, t651, x0, x55);
											t652 = R([vbslq_u32(t651[0], t653[0], t652[0])]);
										}
										t649 = R([vbslq_u32(t648[0], t652[0], t649[0])]);
									}
									t646 = R([vbslq_u32(t645[0], t649[0], t646[0])]);
								}
								x72 = t646;
								let t654: R<1> = R([vandq_u32(x72[0], x29[0])]);
								let t655: R<1> = R([vorrq_u32(x59[0], t654[0])]);
								let mut t656 = Z1;
								let t657: R<1> = R([vandq_u32(t639[0], t655[0])]);
								let t658: R<1> = R([vbicq_u32(t639[0], t655[0])]);
								{
									t656 = R([vbslq_u32(t657[0], t85[0], t656[0])]);
								}
								{
									let mut t659 = Z1;
									let t660: R<1> = R([vandq_u32(t658[0], x72[0])]);
									let t661: R<1> = R([vbicq_u32(t658[0], x72[0])]);
									{
										t659 = R([vbslq_u32(t660[0], t90[0], t659[0])]);
									}
									{
										t659 = R([vbslq_u32(t661[0], t104[0], t659[0])]);
									}
									t656 = R([vbslq_u32(t658[0], t659[0], t656[0])]);
								}
								x67 = R([vbslq_u32(t639[0], t656[0], x67[0])]);
								let t662: R<1> = R([vceqq_u32(x66[0], t47[0])]);
								let mut t663 = Z1;
								let t664: R<1> = R([vandq_u32(t639[0], t662[0])]);
								let t665: R<1> = R([vbicq_u32(t639[0], t662[0])]);
								{
									let t666 = splat(255u32);
									t663 = R([vbslq_u32(t664[0], t666[0], t663[0])]);
								}
								{
									t663 = R([vbslq_u32(t665[0], x66[0], t663[0])]);
								}
								x68 = R([vbslq_u32(t639[0], t663[0], x68[0])]);
							}
						}
						let t667: R<1> = R([vbicq_u32(vandq_u32(t575[0], live[0]), t429[0])]);
						if any(&t667) {
							x73 = t47;
							x74 = splat(255u32);
							let t668: R<1> = R([vceqq_u32(x67[0], t85[0])]);
							let t669: R<1> = R([vceqq_u32(x67[0], t90[0])]);
							let t670: R<1> = R([vorrq_u32(t668[0], t669[0])]);
							let t671: R<1> = R([vandq_u32(t667[0], t670[0])]);
							if any(&t671) {
								let t672: R<1> = R([vceqq_u32(x66[0], t47[0])]);
								let mut t673 = Z1;
								let t674: R<1> = R([vandq_u32(t671[0], t672[0])]);
								let t675: R<1> = R([vbicq_u32(t671[0], t672[0])]);
								{
									t673 = R([vbslq_u32(t674[0], t47[0], t673[0])]);
								}
								if any(&t675) {
									let t676: R<1>;
									let t677 = bits(&t675);
									if t677.count_ones() <= 2 {
										let t678 = core::mem::transmute::<R<1>, [u32; 8]>(x66);
										let mut t679 = [0u32; 8];
										let mut t680 = t677;
										while t680 != 0 {
											let j = t680.trailing_zeros() as usize;
											t680 &= t680 - 1;
											let t681 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t678[j]);
											t679[j] = t681;
										}
										t676 = core::mem::transmute::<[u32; 8], R<1>>(t679);
									} else {
										t676 = i353605ab1b6da8e1(l, lid0, t675, x66);
									}
									t673 = R([vbslq_u32(t675[0], t676[0], t673[0])]);
								}
								x75 = t673;
								x76 = t47;
								let t682: R<1> = R([vcneq_u32(x75[0], t47[0])]);
								let t683: R<1> = R([vandq_u32(t671[0], t682[0])]);
								if any(&t683) {
									let t684 = splat64(x1 as usize as u64);
									let t685 = x8.as_mut_ptr() as *const u8;
									let t686 = i32816739e65cf974(l, lid0, t683, x0, t684, t685, 0u32, x51, x75, &mut x77);
									let t687: R<1> = R([vceqq_u32(t686[0], t85[0])]);
									let t688: R<1> = R([vandq_u32(t683[0], t687[0])]);
									if any(&t688) {
										let t689: R<1>;
										let t690 = bits(&t688);
										if t690.count_ones() <= 2 {
											let t691 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
											let t692 = core::mem::transmute::<R<1>, [u32; 8]>(x27);
											let t693 = core::mem::transmute::<R<2>, [u32; 16]>(x77);
											let mut t694 = [0u32; 8];
											let mut t695 = t690;
											while t695 != 0 {
												let j = t695.trailing_zeros() as usize;
												t695 &= t695 - 1;
												let t696 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t691[j], t692[j], ((t693[8 + j] as u64) << 32 | t693[j] as u64) as i64);
												t694[j] = t696;
											}
											t689 = core::mem::transmute::<[u32; 8], R<1>>(t694);
										} else {
											t689 = i942dc814623c258a(l, lid0, t688, x1, x4, x27, x77);
										}
										x78 = t689;
										let t697: R<1> = R([vcneq_u32(x78[0], t47[0])]);
										let t698: R<1> = R([vandq_u32(t688[0], t697[0])]);
										if any(&t698) {
											let t699: R<1> = R([vaddq_u32(x78[0], t85[0])]);
											let t700: R<1> = R([vmulq_u32(t106[0], t699[0])]);
											let t701: R<1> = R([vaddq_u32(x4[0], t700[0])]);
											let t702 = ix_on(t698, t701);
											x79 = ld_u32(x1 as *const u8, t702, 1);
											let t703: R<1>;
											let t704 = bits(&t698);
											if t704.count_ones() <= 2 {
												let t705 = core::mem::transmute::<R<1>, [u32; 8]>(x79);
												let mut t706 = [0u32; 8];
												let mut t707 = t704;
												while t707 != 0 {
													let j = t707.trailing_zeros() as usize;
													t707 &= t707 - 1;
													let t708 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t705[j]);
													t706[j] = t708;
												}
												t703 = core::mem::transmute::<[u32; 8], R<1>>(t706);
											} else {
												t703 = i417e6678c131dda1(l, lid0, t698, x79);
											}
											let t709 = splat(6u32);
											let t710: R<1> = R([vcltq_u32(t703[0], t709[0])]);
											let t711: R<1> = R([vandq_u32(t698[0], t710[0])]);
											let mut t712: R<1> = t710;
											if any(&t711) {
												let t713: R<1>;
												let t714 = bits(&t711);
												if t714.count_ones() <= 2 {
													let t715 = core::mem::transmute::<R<1>, [u32; 8]>(x79);
													let mut t716 = [0u32; 8];
													let mut t717 = t714;
													while t717 != 0 {
														let j = t717.trailing_zeros() as usize;
														t717 &= t717 - 1;
														let t718 = iacc2235152d60125(l, lid0, splat(u32::MAX), t715[j]);
														t716[j] = t718;
													}
													t713 = core::mem::transmute::<[u32; 8], R<1>>(t716);
												} else {
													t713 = i8befe95a94bef25a(l, lid0, t711, x79);
												}
												let t719: R<1>;
												let t720 = bits(&t711);
												if t720.count_ones() <= 2 {
													let t721 = core::mem::transmute::<R<1>, [u32; 8]>(x79);
													let mut t722 = [0u32; 8];
													let mut t723 = t720;
													while t723 != 0 {
														let j = t723.trailing_zeros() as usize;
														t723 &= t723 - 1;
														let t724 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t721[j]);
														t722[j] = t724;
													}
													t719 = core::mem::transmute::<[u32; 8], R<1>>(t722);
												} else {
													t719 = i417e6678c131dda1(l, lid0, t711, x79);
												}
												let t725: R<1>;
												let t726 = bits(&t711);
												if t726.count_ones() <= 2 {
													let t727 = core::mem::transmute::<R<1>, [u32; 8]>(t719);
													let mut t728 = [0u32; 8];
													let mut t729 = t726;
													while t729 != 0 {
														let j = t729.trailing_zeros() as usize;
														t729 &= t729 - 1;
														let t730 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t727[j]);
														t728[j] = t730;
													}
													t725 = core::mem::transmute::<[u32; 8], R<1>>(t728);
												} else {
													t725 = i353605ab1b6da8e1(l, lid0, t711, t719);
												}
												let t731: R<1> = R([vceqq_u32(t713[0], t725[0])]);
												t712 = R([vbslq_u32(t711[0], t731[0], t712[0])]);
											}
											let t732: R<1> = R([vandq_u32(t698[0], t712[0])]);
											{
												x76 = R([vbslq_u32(t732[0], x79[0], x76[0])]);
											}
										}
									}
								}
								let t733: R<1> = R([vcneq_u32(x76[0], t47[0])]);
								let t734: R<1> = R([vandq_u32(t671[0], t733[0])]);
								{
									let t735: R<1>;
									let t736 = bits(&t734);
									if t736.count_ones() <= 2 {
										let t737 = core::mem::transmute::<R<1>, [u32; 8]>(x76);
										let mut t738 = [0u32; 8];
										let mut t739 = t736;
										while t739 != 0 {
											let j = t739.trailing_zeros() as usize;
											t739 &= t739 - 1;
											let t740 = i7e6f951f51af87ab(l, lid0, splat(u32::MAX), t737[j]);
											t738[j] = t740;
										}
										t735 = core::mem::transmute::<[u32; 8], R<1>>(t738);
									} else {
										t735 = iede3aa064b7dd162(l, lid0, t734, x76);
									}
									x74 = R([vbslq_u32(t734[0], t735[0], x74[0])]);
								}
								let t741: R<1> = R([vbicq_u32(t671[0], t733[0])]);
								{
									let t742 = splat(6u32);
									let t743: R<1> = R([vceqq_u32(x66[0], t742[0])]);
									let t744: R<1> = R([vandq_u32(x12[0], t743[0])]);
									let t745: R<1> = R([vmvnq_u32(t744[0])]);
									let t746: R<1> = R([vorrq_u32(t745[0], x59[0])]);
									let t747: R<1> = R([vandq_u32(t741[0], t746[0])]);
									{
										x73 = R([vbslq_u32(t747[0], x28[0], x73[0])]);
										x74 = R([vbslq_u32(t747[0], x28[0], x74[0])]);
										let t748 = x28;
										x28 = R([vsubq_u32(x28[0], t747[0])]);
									}
								}
							}
							let t749 = splat64(x1 as usize as u64);
							x80 = ie8cd3526ec4f212f(l, lid0, t667, x0, t749, x8.as_mut_ptr() as *const u8, 0u32, x51);
							let t750: R<1> = R([vceqq_u32(x80[0], t47[0])]);
							let mut t751 = Z1;
							let t752: R<1> = R([vandq_u32(t667[0], t750[0])]);
							let t753: R<1> = R([vbicq_u32(t667[0], t750[0])]);
							{
								t751 = R([vbslq_u32(t752[0], t48[0], t751[0])]);
							}
							if any(&t753) {
								let t754: R<1>;
								let t755 = bits(&t753);
								if t755.count_ones() <= 2 {
									let t756 = core::mem::transmute::<R<1>, [u32; 8]>(x80);
									let mut t757 = [0u32; 8];
									let mut t758 = t755;
									while t758 != 0 {
										let j = t758.trailing_zeros() as usize;
										t758 &= t758 - 1;
										let t759 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t756[j], 12u32);
										t757[j] = t759;
									}
									t754 = core::mem::transmute::<[u32; 8], R<1>>(t757);
								} else {
									let t760 = splat64(x1 as usize as u64);
									t754 = ie9dee7158312ecf0(l, lid0, t753, t760, x80, 12u32);
								}
								t751 = R([vbslq_u32(t753[0], t754[0], t751[0])]);
							}
							x81 = t751;
							let t761 = splat64(x1 as usize as u64);
							x82 = i8b77244ceb7879f3(l, lid0, t667, x0, t761, x8.as_mut_ptr() as *const u8, 0u32, x51);
							let t762: R<1> = R([vmulq_u32(t106[0], x27[0])]);
							let t763: R<1> = R([vaddq_u32(x4[0], t762[0])]);
							let t764 = words1(t763);
							stj_u32(t667, x67, |j| (x1 as *mut u8).add(t764[j] as usize * 1));
							let t765: R<1> = R([x55[0]]);
							let t766: R<1> = R([vaddq_u32(x27[0], t85[0])]);
							let t767: R<1> = R([vmulq_u32(t106[0], t766[0])]);
							let t768: R<1> = R([vaddq_u32(x4[0], t767[0])]);
							let t769 = words1(t768);
							stj_u32(t667, t765, |j| (x1 as *mut u8).add(t769[j] as usize * 1));
							let t770: R<1> = R([vaddq_u32(x27[0], t90[0])]);
							let t771: R<1> = R([vmulq_u32(t106[0], t770[0])]);
							let t772: R<1> = R([vaddq_u32(x4[0], t771[0])]);
							let t773 = words1(t772);
							stj_u32(t667, x56, |j| (x1 as *mut u8).add(t773[j] as usize * 1));
							let t774: R<1> = R([x52[0]]);
							let t775: R<1> = R([vaddq_u32(x27[0], t106[0])]);
							let t776: R<1> = R([vmulq_u32(t106[0], t775[0])]);
							let t777: R<1> = R([vaddq_u32(x4[0], t776[0])]);
							let t778 = words1(t777);
							stj_u32(t667, t774, |j| (x1 as *mut u8).add(t778[j] as usize * 1));
							let t779: R<1> = R([x53[0]]);
							let t780 = splat(5u32);
							let t781: R<1> = R([vaddq_u32(x27[0], t780[0])]);
							let t782: R<1> = R([vmulq_u32(t106[0], t781[0])]);
							let t783: R<1> = R([vaddq_u32(x4[0], t782[0])]);
							let t784 = words1(t783);
							stj_u32(t667, t779, |j| (x1 as *mut u8).add(t784[j] as usize * 1));
							let t785 = splat(6u32);
							let t786: R<1> = R([vaddq_u32(x27[0], t785[0])]);
							let t787: R<1> = R([vmulq_u32(t106[0], t786[0])]);
							let t788: R<1> = R([vaddq_u32(x4[0], t787[0])]);
							let t789 = words1(t788);
							stj_u32(t667, x73, |j| (x1 as *mut u8).add(t789[j] as usize * 1));
							x83 = t48;
							x84 = 0u32;
							let mut t790 = t667;
							loop {
								let t791 = splat(x84);
								let t792: R<1> = R([vcltq_u32(t791[0], x56[0])]);
								t790 = R([vandq_u32(t790[0], t792[0])]);
								if !any(&t790) { break; }
								let t793 = splat64(x1 as usize as u64);
								let t794 = splat(x84);
								let t795 = x8.as_mut_ptr() as *const u8;
								x86 = i32816739e65cf974(l, lid0, t790, x0, t793, t795, 0u32, x51, t794, &mut x85);
								x87 = t48;
								let t796: R<1> = R([vaddq_u32(x27[0], t122[0])]);
								let t797 = splat(4u32.wrapping_mul(x84));
								x88 = R([vaddq_u32(t796[0], t797[0])]);
								let t798: R<1> = R([vmulq_u32(t106[0], x88[0])]);
								let t799: R<1> = R([vaddq_u32(x4[0], t798[0])]);
								let t800 = words1(t799);
								stj_u32(t790, t48, |j| (x1 as *mut u8).add(t800[j] as usize * 1));
								let t801: R<1> = R([vceqq_u32(x86[0], t85[0])]);
								let t802: R<1> = R([vandq_u32(t790[0], t801[0])]);
								if any(&t802) {
									let t803: R<1>;
									let t804 = bits(&t802);
									if t804.count_ones() <= 2 {
										let t805 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
										let t806 = core::mem::transmute::<R<1>, [u32; 8]>(x88);
										let t807 = core::mem::transmute::<R<2>, [u32; 16]>(x85);
										let mut t808 = [0u32; 8];
										let mut t809 = t804;
										while t809 != 0 {
											let j = t809.trailing_zeros() as usize;
											t809 &= t809 - 1;
											let t810 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t805[j], t806[j], ((t807[8 + j] as u64) << 32 | t807[j] as u64) as i64);
											t808[j] = t810;
										}
										t803 = core::mem::transmute::<[u32; 8], R<1>>(t808);
									} else {
										t803 = i942dc814623c258a(l, lid0, t802, x1, x4, x88, x85);
									}
									x89 = t803;
									let t811: R<1> = R([vcneq_u32(x89[0], t47[0])]);
									let t812: R<1> = R([vcgeq_u32(x89[0], x27[0])]);
									let t813: R<1> = R([vandq_u32(t811[0], t812[0])]);
									let t814: R<1> = R([vandq_u32(t802[0], t813[0])]);
									if any(&t814) {
										x86 = R([vbslq_u32(t814[0], t104[0], x86[0])]);
										let t815: R<1> = R([vaddq_u32(x89[0], t85[0])]);
										let t816: R<1> = R([vmulq_u32(t106[0], t815[0])]);
										let t817: R<1> = R([vaddq_u32(x4[0], t816[0])]);
										let t818 = ix_on(t814, t817);
										let t819 = ld_u32(x1 as *const u8, t818, 1);
										x87 = R([vbslq_u32(t814[0], t819[0], x87[0])]);
									}
									let t820: R<1> = R([vbicq_u32(t802[0], t813[0])]);
									if any(&t820) {
										let t821: R<1> = R([vcneq_u32(x89[0], t47[0])]);
										let t822: R<1> = R([vandq_u32(t820[0], t821[0])]);
										if any(&t822) {
											x86 = R([vbslq_u32(t822[0], t90[0], x86[0])]);
											let t823: R<1> = R([vaddq_u32(x89[0], t85[0])]);
											let t824: R<1> = R([vmulq_u32(t106[0], t823[0])]);
											let t825: R<1> = R([vaddq_u32(x4[0], t824[0])]);
											let t826 = ix_on(t822, t825);
											let t827 = ld_u32(x1 as *const u8, t826, 1);
											x87 = R([vbslq_u32(t822[0], t827[0], x87[0])]);
										}
										let t828: R<1> = R([vbicq_u32(t820[0], t821[0])]);
										{
											let t829: R<1> = R([vcneq_u32(x66[0], t47[0])]);
											let t830: R<1> = R([vandq_u32(x12[0], t829[0])]);
											let t831 = splat(if x84 == 0u32 { u32::MAX } else { 0 });
											let t832: R<1> = R([vandq_u32(t830[0], t831[0])]);
											let t833: R<1> = R([vandq_u32(t828[0], t832[0])]);
											{
												let t834: R<1>;
												let t835 = bits(&t833);
												if t835.count_ones() <= 2 {
													let mut t836 = [0u32; 8];
													let mut t837 = t835;
													while t837 != 0 {
														let j = t837.trailing_zeros() as usize;
														t837 &= t837 - 1;
														let t838 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
														t836[j] = t838;
													}
													t834 = core::mem::transmute::<[u32; 8], R<1>>(t836);
												} else {
													let t839 = ia74b283322bfa4b0(l, lid0, t833, 255u32, 255u32, 0u32);
													t834 = splat(t839);
												}
												x87 = R([vbslq_u32(t833[0], t834[0], x87[0])]);
											}
											let t840: R<1> = R([vbicq_u32(t828[0], t832[0])]);
											{
												let t841: R<1> = R([vceqq_u32(x66[0], t47[0])]);
												let mut t842 = Z1;
												let t843: R<1> = R([vandq_u32(t840[0], t841[0])]);
												let t844: R<1> = R([vbicq_u32(t840[0], t841[0])]);
												{
													let t845 = splat(254u32);
													t842 = R([vbslq_u32(t843[0], t845[0], t842[0])]);
												}
												{
													t842 = R([vbslq_u32(t844[0], x66[0], t842[0])]);
												}
												let t846: R<1>;
												let t847 = bits(&t840);
												if t847.count_ones() <= 2 {
													let t848 = core::mem::transmute::<R<1>, [u32; 8]>(x74);
													let t849 = core::mem::transmute::<R<1>, [u32; 8]>(t842);
													let mut t850 = [0u32; 8];
													let mut t851 = t847;
													while t851 != 0 {
														let j = t851.trailing_zeros() as usize;
														t851 &= t851 - 1;
														let t852 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), t848[j], t849[j], x84);
														t850[j] = t852;
													}
													t846 = core::mem::transmute::<[u32; 8], R<1>>(t850);
												} else {
													t846 = i0ccbb6aa19eaf48c(l, lid0, t840, x74, t842, x84);
												}
												x87 = R([vbslq_u32(t840[0], t846[0], x87[0])]);
											}
										}
									}
								}
								let t853: R<1> = R([vceqq_u32(x86[0], t90[0])]);
								let t854: R<1> = R([vceqq_u32(x86[0], t106[0])]);
								let t855: R<1> = R([vorrq_u32(t853[0], t854[0])]);
								let t856: R<1> = R([vceqq_u32(x86[0], t780[0])]);
								let t857: R<1> = R([vorrq_u32(t855[0], t856[0])]);
								let t858: R<1> = R([vandq_u32(t790[0], t857[0])]);
								{
									let t859 = splat(1u32.wrapping_shl(x84 as u32));
									let t860: R<1> = R([vorrq_u32(x83[0], t859[0])]);
									x83 = R([vbslq_u32(t858[0], t860[0], x83[0])]);
								}
								let t861: R<1> = R([vmulq_u32(t106[0], x88[0])]);
								let t862: R<1> = R([vaddq_u32(x4[0], t861[0])]);
								let t863 = words1(t862);
								stj_u32(t790, x86, |j| (x1 as *mut u8).add(t863[j] as usize * 1));
								let t864: R<1> = R([vaddq_u32(x88[0], t85[0])]);
								let t865: R<1> = R([vmulq_u32(t106[0], t864[0])]);
								let t866: R<1> = R([vaddq_u32(x4[0], t865[0])]);
								let t867 = words1(t866);
								stj_u32(t790, x87, |j| (x1 as *mut u8).add(t867[j] as usize * 1));
								let t868: R<1> = R([x85[0]]);
								let t869: R<1> = R([vaddq_u32(x88[0], t90[0])]);
								let t870: R<1> = R([vmulq_u32(t106[0], t869[0])]);
								let t871: R<1> = R([vaddq_u32(x4[0], t870[0])]);
								let t872 = words1(t871);
								stj_u32(t790, t868, |j| (x1 as *mut u8).add(t872[j] as usize * 1));
								let t873 = shr64(x85, 32u64 as u32);
								let t874: R<1> = R([t873[0]]);
								let t875: R<1> = R([vaddq_u32(x88[0], t104[0])]);
								let t876: R<1> = R([vmulq_u32(t106[0], t875[0])]);
								let t877: R<1> = R([vaddq_u32(x4[0], t876[0])]);
								let t878 = words1(t877);
								stj_u32(t790, t874, |j| (x1 as *mut u8).add(t878[j] as usize * 1));
								let t879: R<1> = R([vandq_u32(t790[0], live[0])]);
								let t880 = x84;
								x84 = x84.wrapping_add(1u32);
							}
							let t881: R<1> = R([vshlq_u32(t85[0], vreinterpretq_s32_u32(vandq_u32(x81[0], vdupq_n_u32(31))))]);
							x90 = R([vsubq_u32(t881[0], t85[0])]);
							let t882: R<1> = R([vshlq_u32(x60[0], vdupq_n_s32((8u32 & 31) as i32))]);
							let t883: R<1> = R([vorrq_u32(x68[0], t882[0])]);
							let t884: R<1> = R([vshlq_u32(x69[0], vdupq_n_s32((16u32 & 31) as i32))]);
							let t885: R<1> = R([vorrq_u32(t883[0], t884[0])]);
							let t886: R<1> = R([vandq_u32(x83[0], x90[0])]);
							let t887: R<1> = R([vceqq_u32(t886[0], x90[0])]);
							let t888: R<1> = R([vceqq_u32(x60[0], t90[0])]);
							let t889: R<1> = R([vorrq_u32(t887[0], t888[0])]);
							let t890: R<1> = R([vandq_u32(x82[0], t889[0])]);
							let mut t891 = Z1;
							let t892: R<1> = R([vandq_u32(t667[0], t890[0])]);
							let t893: R<1> = R([vbicq_u32(t667[0], t890[0])]);
							{
								let t894 = splat(536870912u32);
								t891 = R([vbslq_u32(t892[0], t894[0], t891[0])]);
							}
							{
								t891 = R([vbslq_u32(t893[0], t48[0], t891[0])]);
							}
							let t895: R<1> = R([vorrq_u32(t885[0], t891[0])]);
							let t896: R<1> = R([vaddq_u32(x27[0], t104[0])]);
							let t897: R<1> = R([vmulq_u32(t106[0], t896[0])]);
							let t898: R<1> = R([vaddq_u32(x4[0], t897[0])]);
							let t899 = words1(t898);
							stj_u32(t667, t895, |j| (x1 as *mut u8).add(t899[j] as usize * 1));
							let t900 = splat(7u32);
							let t901: R<1> = R([vaddq_u32(x27[0], t900[0])]);
							let t902: R<1> = R([vmulq_u32(t106[0], t901[0])]);
							let t903: R<1> = R([vaddq_u32(x4[0], t902[0])]);
							let t904 = words1(t903);
							stj_u32(t667, x83, |j| (x1 as *mut u8).add(t904[j] as usize * 1));
							let t905: R<1> = R([vmulq_u32(t106[0], x56[0])]);
							let t906: R<1> = R([vaddq_u32(t122[0], t905[0])]);
							let t907: R<1> = R([vaddq_u32(x27[0], t906[0])]);
							x27 = R([vbslq_u32(t667[0], t907[0], x27[0])]);
							let t908 = ne64(x54, x16);
							let t909: R<1> = R([vandq_u32(t667[0], t908[0])]);
							{
								let t910 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								x29 = R([vbslq_u32(t909[0], t910[0], x29[0])]);
							}
						}
					}
				}
				let t911: R<1> = R([vandq_u32(t426[0], live[0])]);
				let t912 = x42;
				x42 = x42.wrapping_add(1u32);
				t426 = R([vandq_u32(t426[0], live[0])]);
			}
			if any(&live) {
				let t913: R<1> = R([vandq_u32(live[0], x22[0])]);
				if any(&t913) {
					let t914: R<1> = R([vmulq_u32(t106[0], x27[0])]);
					let t915: R<1> = R([vaddq_u32(x4[0], t914[0])]);
					let t916 = words1(t915);
					stj_u32(t913, t122, |j| (x1 as *mut u8).add(t916[j] as usize * 1));
					let t917: R<1> = R([x13[0]]);
					let t918: R<1> = R([vaddq_u32(x27[0], t85[0])]);
					let t919: R<1> = R([vmulq_u32(t106[0], t918[0])]);
					let t920: R<1> = R([vaddq_u32(x4[0], t919[0])]);
					let t921 = words1(t920);
					stj_u32(t913, t917, |j| (x1 as *mut u8).add(t921[j] as usize * 1));
					let t922: R<1> = R([vaddq_u32(x27[0], t90[0])]);
					let t923: R<1> = R([vmulq_u32(t106[0], t922[0])]);
					let t924: R<1> = R([vaddq_u32(x4[0], t923[0])]);
					let t925 = words1(t924);
					stj_u32(t913, t48, |j| (x1 as *mut u8).add(t925[j] as usize * 1));
					let t926: R<1> = R([vaddq_u32(x27[0], t104[0])]);
					let t927: R<1> = R([vmulq_u32(t106[0], t926[0])]);
					let t928: R<1> = R([vaddq_u32(x4[0], t927[0])]);
					let t929 = splat(255u32);
					let t930 = words1(t928);
					stj_u32(t913, t929, |j| (x1 as *mut u8).add(t930[j] as usize * 1));
					let t931: R<1> = R([vaddq_u32(x27[0], t106[0])]);
					let t932: R<1> = R([vmulq_u32(t106[0], t931[0])]);
					let t933: R<1> = R([vaddq_u32(x4[0], t932[0])]);
					let t934 = words1(t933);
					stj_u32(t913, t47, |j| (x1 as *mut u8).add(t934[j] as usize * 1));
					let t935 = splat(5u32);
					let t936: R<1> = R([vaddq_u32(x27[0], t935[0])]);
					let t937: R<1> = R([vmulq_u32(t106[0], t936[0])]);
					let t938: R<1> = R([vaddq_u32(x4[0], t937[0])]);
					let t939 = words1(t938);
					stj_u32(t913, t47, |j| (x1 as *mut u8).add(t939[j] as usize * 1));
					let t940 = splat(6u32);
					let t941: R<1> = R([vaddq_u32(x27[0], t940[0])]);
					let t942: R<1> = R([vmulq_u32(t106[0], t941[0])]);
					let t943: R<1> = R([vaddq_u32(x4[0], t942[0])]);
					let t944 = words1(t943);
					stj_u32(t913, t47, |j| (x1 as *mut u8).add(t944[j] as usize * 1));
					let t945 = splat(7u32);
					let t946: R<1> = R([vaddq_u32(x27[0], t945[0])]);
					let t947: R<1> = R([vmulq_u32(t106[0], t946[0])]);
					let t948: R<1> = R([vaddq_u32(x4[0], t947[0])]);
					let t949 = words1(t948);
					stj_u32(t913, t48, |j| (x1 as *mut u8).add(t949[j] as usize * 1));
					let t950: R<1> = R([vaddq_u32(x4[0], t168[0])]);
					let t951 = words1(t950);
					stj_u32(t913, x28, |j| (x1 as *mut u8).add(t951[j] as usize * 1));
					res = R([vbslq_u32(t913[0], t48[0], res[0])]);
					live = R([vbicq_u32(live[0], t913[0])]);
				}
				if any(&live) {
					let t952: R<1> = R([vmulq_u32(t106[0], x27[0])]);
					let t953: R<1> = R([vaddq_u32(x4[0], t952[0])]);
					let t954 = splat(6u32);
					let t955 = words1(t953);
					stj_u32(live, t954, |j| (x1 as *mut u8).add(t955[j] as usize * 1));
					let t956: R<1> = R([x13[0]]);
					let t957: R<1> = R([vaddq_u32(x27[0], t85[0])]);
					let t958: R<1> = R([vmulq_u32(t106[0], t957[0])]);
					let t959: R<1> = R([vaddq_u32(x4[0], t958[0])]);
					let t960 = words1(t959);
					stj_u32(live, t956, |j| (x1 as *mut u8).add(t960[j] as usize * 1));
					let t961: R<1> = R([vaddq_u32(x27[0], t90[0])]);
					let t962: R<1> = R([vmulq_u32(t106[0], t961[0])]);
					let t963: R<1> = R([vaddq_u32(x4[0], t962[0])]);
					let t964 = words1(t963);
					stj_u32(live, x14, |j| (x1 as *mut u8).add(t964[j] as usize * 1));
					let t965 = splat(255u32);
					let t966: R<1> = R([vorrq_u32(t965[0], x15[0])]);
					let t967: R<1> = R([vaddq_u32(x27[0], t104[0])]);
					let t968: R<1> = R([vmulq_u32(t106[0], t967[0])]);
					let t969: R<1> = R([vaddq_u32(x4[0], t968[0])]);
					let t970 = words1(t969);
					stj_u32(live, t966, |j| (x1 as *mut u8).add(t970[j] as usize * 1));
					let t971: R<1> = R([vaddq_u32(x27[0], t106[0])]);
					let t972: R<1> = R([vmulq_u32(t106[0], t971[0])]);
					let t973: R<1> = R([vaddq_u32(x4[0], t972[0])]);
					let t974 = words1(t973);
					stj_u32(live, t47, |j| (x1 as *mut u8).add(t974[j] as usize * 1));
					let t975 = splat(5u32);
					let t976: R<1> = R([vaddq_u32(x27[0], t975[0])]);
					let t977: R<1> = R([vmulq_u32(t106[0], t976[0])]);
					let t978: R<1> = R([vaddq_u32(x4[0], t977[0])]);
					let t979 = words1(t978);
					stj_u32(live, t47, |j| (x1 as *mut u8).add(t979[j] as usize * 1));
					let t980: R<1> = R([vaddq_u32(x27[0], t954[0])]);
					let t981: R<1> = R([vmulq_u32(t106[0], t980[0])]);
					let t982: R<1> = R([vaddq_u32(x4[0], t981[0])]);
					let t983 = words1(t982);
					stj_u32(live, t47, |j| (x1 as *mut u8).add(t983[j] as usize * 1));
					x91 = R([vbslq_u32(live[0], t48[0], x91[0])]);
					x92 = 0u32;
					let mut t984 = live;
					loop {
						let t985 = splat(x92);
						let t986: R<1> = R([vcltq_u32(t985[0], x14[0])]);
						t984 = R([vandq_u32(t984[0], t986[0])]);
						if !any(&t984) { break; }
						let t987 = x8.as_mut_ptr() as *const u8;
						x94 = i6e23c816121d50bf(l, lid0, t984, x0, x1, t987, 0u32, x92, &mut x93);
						x95 = t48;
						let t988: R<1> = R([vaddq_u32(x27[0], t122[0])]);
						let t989 = splat(4u32.wrapping_mul(x92));
						x96 = R([vaddq_u32(t988[0], t989[0])]);
						let t990: R<1> = R([vceqq_u32(x94[0], t85[0])]);
						let t991: R<1> = R([vandq_u32(t984[0], t990[0])]);
						if any(&t991) {
							let t992: R<1>;
							let t993 = bits(&t991);
							if t993.count_ones() <= 2 {
								let t994 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
								let t995 = core::mem::transmute::<R<1>, [u32; 8]>(x27);
								let t996 = core::mem::transmute::<R<2>, [u32; 16]>(x93);
								let mut t997 = [0u32; 8];
								let mut t998 = t993;
								while t998 != 0 {
									let j = t998.trailing_zeros() as usize;
									t998 &= t998 - 1;
									let t999 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t994[j], t995[j], ((t996[8 + j] as u64) << 32 | t996[j] as u64) as i64);
									t997[j] = t999;
								}
								t992 = core::mem::transmute::<[u32; 8], R<1>>(t997);
							} else {
								t992 = i942dc814623c258a(l, lid0, t991, x1, x4, x27, x93);
							}
							x97 = t992;
							let t1000: R<1> = R([vceqq_u32(x97[0], t47[0])]);
							let t1001: R<1> = R([vandq_u32(t991[0], t1000[0])]);
							{
								res = R([vbslq_u32(t1001[0], t954[0], res[0])]);
								live = R([vbicq_u32(live[0], t1001[0])]);
							}
							let t1002: R<1> = R([vandq_u32(t991[0], live[0])]);
							if any(&t1002) {
								x94 = R([vbslq_u32(t1002[0], t90[0], x94[0])]);
								let t1003: R<1> = R([vaddq_u32(x97[0], t85[0])]);
								let t1004: R<1> = R([vmulq_u32(t106[0], t1003[0])]);
								let t1005: R<1> = R([vaddq_u32(x4[0], t1004[0])]);
								let t1006 = ix_on(t1002, t1005);
								let t1007 = ld_u32(x1 as *const u8, t1006, 1);
								x95 = R([vbslq_u32(t1002[0], t1007[0], x95[0])]);
							}
						}
						let t1008: R<1> = R([vbicq_u32(t984[0], t990[0])]);
						if any(&t1008) {
							let t1009: R<1> = R([vceqq_u32(x94[0], t954[0])]);
							let t1010: R<1> = R([vandq_u32(t1008[0], t1009[0])]);
							{
								res = R([vbslq_u32(t1010[0], t954[0], res[0])]);
								live = R([vbicq_u32(live[0], t1010[0])]);
							}
							let t1011: R<1> = R([vbicq_u32(t1008[0], t1009[0])]);
							if any(&t1011) {
								let t1012: R<1> = R([vceqq_u32(x94[0], t48[0])]);
								let t1013: R<1> = R([vandq_u32(t1011[0], t1012[0])]);
								{
									res = R([vbslq_u32(t1013[0], t122[0], res[0])]);
									live = R([vbicq_u32(live[0], t1013[0])]);
								}
							}
						}
						let t1014: R<1> = R([vandq_u32(t984[0], live[0])]);
						if any(&t1014) {
							let t1015 = splat(1u32.wrapping_shl(x92 as u32));
							let t1016: R<1> = R([vorrq_u32(x91[0], t1015[0])]);
							x91 = R([vbslq_u32(t1014[0], t1016[0], x91[0])]);
							let t1017: R<1> = R([vmulq_u32(t106[0], x96[0])]);
							let t1018: R<1> = R([vaddq_u32(x4[0], t1017[0])]);
							let t1019 = words1(t1018);
							stj_u32(t1014, x94, |j| (x1 as *mut u8).add(t1019[j] as usize * 1));
							let t1020: R<1> = R([vaddq_u32(x96[0], t85[0])]);
							let t1021: R<1> = R([vmulq_u32(t106[0], t1020[0])]);
							let t1022: R<1> = R([vaddq_u32(x4[0], t1021[0])]);
							let t1023 = words1(t1022);
							stj_u32(t1014, x95, |j| (x1 as *mut u8).add(t1023[j] as usize * 1));
							let t1024: R<1> = R([x93[0]]);
							let t1025: R<1> = R([vaddq_u32(x96[0], t90[0])]);
							let t1026: R<1> = R([vmulq_u32(t106[0], t1025[0])]);
							let t1027: R<1> = R([vaddq_u32(x4[0], t1026[0])]);
							let t1028 = words1(t1027);
							stj_u32(t1014, t1024, |j| (x1 as *mut u8).add(t1028[j] as usize * 1));
							let t1029 = shr64(x93, 32u64 as u32);
							let t1030: R<1> = R([t1029[0]]);
							let t1031: R<1> = R([vaddq_u32(x96[0], t104[0])]);
							let t1032: R<1> = R([vmulq_u32(t106[0], t1031[0])]);
							let t1033: R<1> = R([vaddq_u32(x4[0], t1032[0])]);
							let t1034 = words1(t1033);
							stj_u32(t1014, t1030, |j| (x1 as *mut u8).add(t1034[j] as usize * 1));
						}
						let t1035: R<1> = R([vandq_u32(t984[0], live[0])]);
						let t1036 = x92;
						x92 = x92.wrapping_add(1u32);
						t984 = R([vandq_u32(t984[0], live[0])]);
					}
					if any(&live) {
						let t1037 = splat(7u32);
						let t1038: R<1> = R([vaddq_u32(x27[0], t1037[0])]);
						let t1039: R<1> = R([vmulq_u32(t106[0], t1038[0])]);
						let t1040: R<1> = R([vaddq_u32(x4[0], t1039[0])]);
						let t1041 = words1(t1040);
						stj_u32(live, x91, |j| (x1 as *mut u8).add(t1041[j] as usize * 1));
						let t1042: R<1> = R([vaddq_u32(x4[0], t168[0])]);
						let t1043 = words1(t1042);
						stj_u32(live, x28, |j| (x1 as *mut u8).add(t1043[j] as usize * 1));
						res = R([vbslq_u32(live[0], t48[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `clif_rel_group_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i865fa900732b7e2f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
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
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = (x0.wrapping_add((x4.wrapping_add(112u32) as u64) as usize) as *const u32).read_unaligned();
	x8 = (x7 as i32) as u32;
	x9 = x4.wrapping_add(112u32);
	x10 = x9 & (18446744073709551608u64 as u32);
	x11 = x8.wrapping_mul(8u32);
	x12 = x10.wrapping_add(x11);
	x13 = x5;
	x14 = x13.wrapping_mul(120u32);
	x15 = x12.wrapping_add(x14);
	x16 = (x0.wrapping_add((x15.wrapping_add(40u32) as u64) as usize) as *const u32).read_unaligned();
	x17 = (x16 as i32) as u32;
	x18 = x15.wrapping_add(40u32);
	x19 = x18 & (18446744073709551612u64 as u32);
	x20 = x17.wrapping_mul(4u32);
	x21 = x19.wrapping_add(x20);
	x22 = x6;
	x23 = x22.wrapping_mul(4u32);
	x24 = x21.wrapping_add(x23);
	x25 = (x0.wrapping_add((x24 as u64) as usize) as *const u32).read_unaligned();
	res = x25;
	return res;
}

/// `rel_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8662c43f4e55a1aa(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i8cdcd4922b1d51e5(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

/// `po_kind`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8685deecc548af0a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 128);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b as *const u8, t3, 128);
	let t5 = ie2370b7c81bef6e8(l, lid0, live, x0, t4, x1b.wrapping_add(72u64 as usize), x1i, x2);
	res = i9aec6ffaeb57f43e(l, lid0, live, x0, t2, x1b.wrapping_add(72u64 as usize), x1i, t5);
	return res;
}

/// `delta_sort_from`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i869658fcd4733343(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(x1.wrapping_add(4u32) as u64);
	let t1 = lda_u32(t0, live);
	let t2 = Z1;
	let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		t4 = R([vbslq_u32(t5[0], x3[0], t4[0])]);
	}
	{
		t4 = R([vbslq_u32(t6[0], x2[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `ukl_atomic_cas`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86bd19840e42dfa3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
	let t2 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
	let mut t3 = [0u32; 8];
	let t4 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).compare_exchange(t1[j] as u32, t2[j] as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	return res;
}

/// `kctx`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86bfd904adce98a5(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> [[u8; 16]; 8] {
	let [mut x1_8, mut x1_12] = [Z1; 2];
	let mut x1_0 = Z2;
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u64(x0b as *const u8, t1, 64);
	let t2 = addrs_w(x1_0, live);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 64);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t4, 64);
	let mut t5 = [[0u8; 16]; 8];
	let t6 = core::mem::transmute::<R<2>, [u32; 16]>(x1_0);
	let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x1_8);
	let t8 = core::mem::transmute::<R<1>, [u32; 8]>(x1_12);
	for j in 0..8 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); }
	for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `wv_xval`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86eca713492d37df(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	let t1 = ld_u32(a0 as *const u8, t0, 1);
	let t2 = splat(2u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = splat(4u32);
		let t8: R<1> = R([vaddq_u32(x1[0], t7[0])]);
		let t9 = ix_on(t5, t8);
		let t10 = ld_u32(a0 as *const u8, t9, 1);
		let t11 = ic7eec1b8898611c6(l, lid0, t5, x0, t10);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t11[r], t4[r])));
	}
	if any(&t6) {
		let t12: R<2>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t15 = [0u32; 16];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = idc02e0ed499a2234(l, lid0, splat(u32::MAX), a0, t14[j]);
				let t18: u64 = t17 as u64;
				t15[j] = t18 as u32;
				t15[8 + j] = (t18 >> 32) as u32;
			}
			t12 = core::mem::transmute::<[u32; 16], R<2>>(t15);
		} else {
			let t19 = splat64(a0 as usize as u64);
			t12 = i6b87902b078cd66c(l, lid0, t6, t19, x1);
		}
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t12[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `px_hash_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86ffbeee3bdf5b02(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x3[0], vdupq_n_s32((8u32 & 31) as i32))]);
	let t1: R<1> = R([vorrq_u32(x2[0], t0[0])]);
	let t2 = splat(2654435769u32);
	x4 = R([veorq_u32(t2[0], t1[0])]);
	x5 = 0u32;
	loop {
		if !(x5 < 16u32) { break; }
		let t3: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((x5 & 31) as i32)))]);
		let t4 = splat(1u32);
		let t5: R<1> = R([vandq_u32(t3[0], t4[0])]);
		let t6 = Z1;
		let t7: R<1> = R([vcneq_u32(t5[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
		{
			let t9: R<2>;
			let t10 = bits(&t8);
			if t10.count_ones() <= 2 {
				let t11 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t13 = [0u32; 16];
				let mut t14 = t10;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j], x5);
					let t16: u64 = t15 as u64;
					t13[j] = t16 as u32;
					t13[8 + j] = (t16 >> 32) as u32;
				}
				t9 = core::mem::transmute::<[u32; 16], R<2>>(t13);
			} else {
				let t17 = splat(x5);
				t9 = ida10d64194e4ab8c(l, lid0, t8, x0, x1, t17);
			}
			let t18: R<1>;
			let t19 = bits(&t8);
			if t19.count_ones() <= 2 {
				let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let t21 = core::mem::transmute::<R<2>, [u32; 16]>(t9);
				let mut t22 = [0u32; 8];
				let mut t23 = t19;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i2051413a3e6cf3cc(l, lid0, splat(u32::MAX), t20[j], ((t21[8 + j] as u64) << 32 | t21[j] as u64) as i64);
					t22[j] = t24;
				}
				t18 = core::mem::transmute::<[u32; 8], R<1>>(t22);
			} else {
				t18 = i6a7b18f3f38f0fb7(l, lid0, t8, x4, t9);
			}
			x4 = R([vbslq_u32(t8[0], t18[0], x4[0])]);
		}
		let t25 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t26: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
	res = R([veorq_u32(x4[0], t26[0])]);
	return res;
}

/// `fx_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i871c39e838db4d29(l: &Launch, lid0: u32, k: R<1>, arg1: *const u8, x1: *const u8, x2: R<2>, x3: u32, x4: u32, x5: u32, x6: R<2>) -> [[u8; 56]; 8] {
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x7_8: *const u8 = core::ptr::null();
	let mut x7_32: u32 = 0;
	let mut x7_36: u32 = 0;
	let mut x7_40: u32 = 0;
	let mut x7_44: u32 = 0;
	let mut x7_48: u32 = 0;
	let mut x7_52: u32 = 0;
	let [mut x7_16, mut x7_24] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 56]; 8] = [[0u8; 56]; 8];
	if !any(&live) { return res; }
	x7_0 = arg1;
	x7_8 = x1;
	x7_16 = x2;
	let t0 = addrs_w(x7_16, live);
	x7_24 = x6;
	let t1 = addrs_w(x7_24, live);
	x7_32 = x3;
	x7_36 = x4;
	x7_40 = (x1.wrapping_add(352usize) as *const u32).read_unaligned();
	x7_44 = (x1.wrapping_add(364usize) as *const u32).read_unaligned();
	x7_48 = (x1.wrapping_add(368usize) as *const u32).read_unaligned();
	x7_52 = x5;
	let mut t2 = [[0u8; 56]; 8];
	let t3 = core::mem::transmute::<R<2>, [u32; 16]>(x7_16);
	let t4 = core::mem::transmute::<R<2>, [u32; 16]>(x7_24);
	for j in 0..8 { (t2[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x7_0); (t2[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x7_8); (t2[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t3[8 + j] as u64) << 32 | t3[j] as u64) as usize as *const u8); (t2[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned(((t4[8 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); (t2[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x7_32); (t2[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x7_36); (t2[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x7_40); (t2[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(x7_44); (t2[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(x7_48); (t2[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(x7_52); }
	for j in 0..8 { { res[j] = (((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56)) as *const [u8; 56]).read_unaligned(); } }
	return res;
}

/// `delta_key_slot`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87318ad3e22927be(l: &Launch, lid0: u32, k: R<1>, x0: i64, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ((x0 as u64).wrapping_mul(11400714819323198485u64).wrapping_shr(32u64 as u32) as u32) & x1;
	return res;
}

/// `row_is`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87362c40f01ecb75(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5 = Z1;
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	x5 = i54ce8d1602b191d5(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x5[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = splat(x4);
		let t4 = ie6dfbb56dc12d7be(l, lid0, t0, x1b, x1i, x2, t3);
		let t5 = splat(x4);
		let t6 = ie9973d9df5f86198(l, lid0, t0, x0b, x0i, x3, t5);
		let t7 = ne64(t4, t6);
		let t8: R<1> = R([vandq_u32(t0[0], t7[0])]);
		{
			let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t8[0], t9[0], res[0])]);
			live = R([vbicq_u32(live[0], t8[0])]);
		}
		let t10: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t11 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t12 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t12[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `sk_log2_q30`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i873b1ba40a39209f(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x1, mut x2, mut x3] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	let t0: R<1> = R([x0i[0]]);
	let t1 = splat64(x0b as usize as u64) + cat_w(t0, Z1);
	let t2 = cat_w(lo(t1), hi(t1));
	let t3 = i61797481f6227663(l, lid0, live, t2);
	let t4: R<1> = R([t3[0]]);
	x1 = splat64(63u64) - cat_w(t4, Z1);
	let t5: R<1> = R([x0i[0]]);
	let t6 = splat64(x0b as usize as u64) + cat_w(t5, Z1);
	let t7 = cat_w(lo(t6), hi(t6));
	let t8 = shl64(t7, 30u64 as u32);
	let t9: R<1> = R([x1[0]]);
	x2 = shrv64(t8, t9);
	x3 = splat64(0u64);
	x4 = 0u32;
	loop {
		if !(x4 < 30u32) { break; }
		let t10 = x2 * x2;
		x2 = shr64(t10, 30u64 as u32);
		x3 = shl64(x3, 1u64 as u32);
		let t11 = ge64(x2, splat64(1u64.wrapping_shl(31u64 as u32)));
		let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
		{
			let t13 = shr64(x2, 1u64 as u32);
			x2 = R(core::array::from_fn(|r| vbslq_u32(t12[0], t13[r], x2[r])));
			let t14 = x3 | splat64(1u64);
			x3 = R(core::array::from_fn(|r| vbslq_u32(t12[0], t14[r], x3[r])));
		}
		let t15 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t16 = shl64(x1, 30u64 as u32);
	res = t16 | x3;
	return res;
}

/// `wv_gw_at`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8785c2347cffe6bc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i494a69caff6ca1dc(l, lid0, live, x0);
	res = t0.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(x1).wrapping_add(x2)));
	return res;
}

/// `merge_places_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87929c38e73e6f4c(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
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
		let t12 = i224b40db9777a11f(l, lid0, live, t0.as_ptr(), x8);
		let t13: u32 = (t11.as_ptr() as *const u32).read_unaligned().wrapping_mul((t12.as_ptr().wrapping_add(228usize) as *const u32).read_unaligned().wrapping_add(1u32));
		let t14 = i3587e9efd9ca59e9(l, lid0, live, t10, t13);
		let t15 = ic2fb3db72f4cba9e(l, lid0, live, (t0.as_ptr().wrapping_add(16usize) as *const *const u8).read_unaligned());
		let t16 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		t4 = i3587e9efd9ca59e9(l, lid0, live, t14, t15.wrapping_mul(t16));
	}
	res = t4;
	return res;
}

/// `drop_parts_drop_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87962c87e222d5c7(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x18 = [0u8; 5200];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: i64 = 0;
	let [mut x21, mut x24, mut x27, mut x28_0, mut x28_4] = [Z1; 5];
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
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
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
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const i64).read_unaligned();
	x16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = i1a47a14b5a70c5b7(l, lid0, arg0, x15_0 as u32, x18.as_mut_ptr() as *const u8);
	x20 = i2f8ba3661375c634(l, lid0, x16);
	let t15 = Z1;
	x21 = t15;
	x22 = x9;
	loop {
		let t16 = iota(x22);
		let t17 = splat(x20);
		let t18: R<1> = R([vcltq_u32(t16[0], t17[0])]);
		if !all(&t18) { break; }
		let t19 = id58c46b49e6c4cec(l, lid0, splat(u32::MAX), x16, x22);
		let t20 = i9c961fb505c8f61e(l, lid0, splat(u32::MAX), x18.as_mut_ptr() as *const u8, x19, t19, 0u64 as u64 as usize as *const u8, t15, 0i32);
		x21 = R([vaddq_u32(x21[0], t20[0])]);
		x22 = x22.wrapping_add(x10);
	}
	let mut t21 = live;
	loop {
		let t22 = iota(x22);
		let t23 = splat(x20);
		let t24: R<1> = R([vcltq_u32(t22[0], t23[0])]);
		t21 = R([vandq_u32(t21[0], t24[0])]);
		if !any(&t21) { break; }
		let t25: R<2>;
		let t26 = bits(&t21);
		if t26.count_ones() <= 2 {
			let mut t27 = [0u32; 16];
			let mut t28 = t26;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = ic7474d6b40a5db1b(l, lid0, x16, x22.wrapping_add(j as u32));
				let t30: u64 = t29 as u64;
				t27[j] = t30 as u32;
				t27[8 + j] = (t30 >> 32) as u32;
			}
			t25 = core::mem::transmute::<[u32; 16], R<2>>(t27);
		} else {
			t25 = id58c46b49e6c4cec(l, lid0, t21, x16, x22);
		}
		let t31 = i9c961fb505c8f61e(l, lid0, t21, x18.as_mut_ptr() as *const u8, x19, t25, 0u64 as u64 as usize as *const u8, t15, 0i32);
		let t32: R<1> = R([vaddq_u32(x21[0], t31[0])]);
		x21 = R([vbslq_u32(t21[0], t32[0], x21[0])]);
		let t33: R<1> = R([vandq_u32(t21[0], live[0])]);
		x22 = x22.wrapping_add(x10);
	}
	let t34 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), x21, x9, x10, arg8);
	x21 = splat(t34);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t35 = iota(x9);
		let t36: R<1> = R([vceqq_u32(t35[0], t15[0])]);
		let t37: R<1> = R([vandq_u32(live[0], t36[0])]);
		{
			let t38 = splat64(x17 as usize as u64);
			let t39 = i5e3ec8b09dba24e5(l, lid0, t37, t38, x21);
			let t40 = bits(&t37);
			if t40 != 0 {
			    let j = 31 - t40.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t39)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x23 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x24 = t15;
	if ((x23) == (4294967295u32)) {
		return;
	}
	x25 = 0u32;
	loop {
		if !(x25 < x20) { break; }
		x26 = x9.wrapping_add(x25);
		let t41 = iota(x26);
		let t42 = splat(x20);
		let t43: R<1> = R([vcltq_u32(t41[0], t42[0])]);
		let mut t44 = Z1;
		let t45: R<1> = R([vmvnq_u32(t43[0])]);
		if any(&t43) {
			let t46: R<2>;
			let t47 = bits(&t43);
			if t47.count_ones() <= 2 {
				let mut t48 = [0u32; 16];
				let mut t49 = t47;
				while t49 != 0 {
					let j = t49.trailing_zeros() as usize;
					t49 &= t49 - 1;
					let t50 = ic7474d6b40a5db1b(l, lid0, x16, x26.wrapping_add(j as u32));
					let t51: u64 = t50 as u64;
					t48[j] = t51 as u32;
					t48[8 + j] = (t51 >> 32) as u32;
				}
				t46 = core::mem::transmute::<[u32; 16], R<2>>(t48);
			} else {
				t46 = id58c46b49e6c4cec(l, lid0, t43, x16, x26);
			}
			let t52 = i9c961fb505c8f61e(l, lid0, t43, x18.as_mut_ptr() as *const u8, x19, t46, 0u64 as u64 as usize as *const u8, t15, 0i32);
			t44 = R([vbslq_u32(t43[0], t52[0], t44[0])]);
		}
		{
			t44 = R([vbslq_u32(t45[0], t15[0], t44[0])]);
		}
		x27 = t44;
		let t53 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		let t54 = iota(0u32);
		x28_0 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t54, 8);
		x28_4 = ld_u32((t53.as_ptr() as *const u8).wrapping_add(4) as *const u8, t54, 8);
		let t55: R<1> = R([vcneq_u32(x27[0], t15[0])]);
		if any(&t55) {
			let t56: R<2>;
			let t57 = bits(&t55);
			if t57.count_ones() <= 2 {
				let mut t58 = [0u32; 16];
				let mut t59 = t57;
				while t59 != 0 {
					let j = t59.trailing_zeros() as usize;
					t59 &= t59 - 1;
					let t60 = ic7474d6b40a5db1b(l, lid0, x16, x26.wrapping_add(j as u32));
					let t61: u64 = t60 as u64;
					t58[j] = t61 as u32;
					t58[8 + j] = (t61 >> 32) as u32;
				}
				t56 = core::mem::transmute::<[u32; 16], R<2>>(t58);
			} else {
				t56 = id58c46b49e6c4cec(l, lid0, t55, x16, x26);
			}
			let t62 = splat(x23);
			let t63: R<1> = R([vaddq_u32(t62[0], x24[0])]);
			let t64: R<1> = R([vaddq_u32(t63[0], x28_0[0])]);
			let t65 = i9c961fb505c8f61e(l, lid0, t55, x18.as_mut_ptr() as *const u8, x19, t56, x17, t64, x15_8 as i32);
		}
		x24 = R([vaddq_u32(x24[0], x28_4[0])]);
		x25 = x25.wrapping_add(x10);
	}
}

/// `src_rank`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87a72dc36b8ae511(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = R([vandq_u32(t0[0], t1[0])]);
	let t2 = splat(64u32);
	let t3: R<1> = R([vaddq_u32(x3[0], t2[0])]);
	let t4: R<1> = R([vcltq_u32(t3[0], x1[0])]);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8: R<1> = R([vaddq_u32(x3[0], t2[0])]);
		t5 = R([vbslq_u32(t6[0], t8[0], t5[0])]);
	}
	{
		t5 = R([vbslq_u32(t7[0], x1[0], t5[0])]);
	}
	x4 = t5;
	x5 = x3;
	x6 = x3;
	let mut t9 = live;
	loop {
		let t10: R<1> = R([vcltq_u32(x6[0], x4[0])]);
		t9 = R([vandq_u32(t9[0], t10[0])]);
		if !any(&t9) { break; }
		let t11: R<1> = R([vcneq_u32(x6[0], t0[0])]);
		let t12: R<1> = R([vandq_u32(t9[0], t11[0])]);
		let mut t13: R<1> = t11;
		if any(&t12) {
			let t14 = i004a643bb23d612e(l, lid0, t12, x0b, x0i, x6, t0);
			t13 = R([vbslq_u32(t12[0], t14[0], t13[0])]);
		}
		let mut t15 = Z1;
		let t16: R<1> = R([vandq_u32(t9[0], t13[0])]);
		let t17: R<1> = R([vbicq_u32(t9[0], t13[0])]);
		{
			let t18 = splat(1u32);
			t15 = R([vbslq_u32(t16[0], t18[0], t15[0])]);
		}
		{
			let t19 = Z1;
			t15 = R([vbslq_u32(t17[0], t19[0], t15[0])]);
		}
		let t20: R<1> = R([vaddq_u32(x5[0], t15[0])]);
		x5 = R([vbslq_u32(t9[0], t20[0], x5[0])]);
		let t21: R<1> = R([vandq_u32(t9[0], live[0])]);
		let t22 = splat(1u32);
		let t23: R<1> = R([vaddq_u32(x6[0], t22[0])]);
		let t24 = x6;
		x6 = t23;
	}
	res = x5;
	return res;
}

/// `phase_encsum`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87ce024d2df104bb(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32) {
	let [mut x2, mut x3, mut x4] = [Z1; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1);
	let t1 = splat(6u32);
	let mut t2x = [0u32; 8];
	let mut t2y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t2x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t2y.as_mut_ptr().add(8 * r), t1[r]); }
	for j in 0..8 { t2x[j] = (t2x[j] as u32).checked_rem(t2y[j] as u32).unwrap_or(0) as u32; }
	x2 = R([vld1q_u32(t2x.as_ptr().add(0))]);
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t3x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t3y.as_mut_ptr().add(8 * r), t1[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: R<1> = R([vld1q_u32(t3x.as_ptr().add(0))]);
	let t5 = iota(x0i);
	let t6 = ix_on(live, t5);
	let t7 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(96u64 as usize) as *const u8, t6, 192);
	let mut t8x = [0u32; 8];
	let mut t8y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t8x.as_mut_ptr().add(8 * r), t4[r]); vst1q_u32(t8y.as_mut_ptr().add(8 * r), t7[r]); }
	for j in 0..8 { t8x[j] = (t8x[j] as u32).checked_rem(t8y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t8x.as_ptr().add(0))]);
	let mut t9x = [0u32; 8];
	let mut t9y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t9x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t9y.as_mut_ptr().add(8 * r), t1[r]); }
	for j in 0..8 { t9x[j] = (t9x[j] as u32).checked_div(t9y[j] as u32).unwrap_or(0) as u32; }
	let t10: R<1> = R([vld1q_u32(t9x.as_ptr().add(0))]);
	let t11 = ix_on(live, t5);
	let t12 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(96u64 as usize) as *const u8, t11, 192);
	let mut t13x = [0u32; 8];
	let mut t13y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t13x.as_mut_ptr().add(8 * r), t10[r]); vst1q_u32(t13y.as_mut_ptr().add(8 * r), t12[r]); }
	for j in 0..8 { t13x[j] = (t13x[j] as u32).checked_div(t13y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t13x.as_ptr().add(0))]);
	let t14 = ix_on(live, t5);
	let t15 = ld_u64(x0b.wrapping_add(32u64 as usize).wrapping_add(16u64 as usize) as *const u8, t14, 192);
	let t16 = i0663a20dba79e2e6(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, t15, x4);
	let t17: R<1> = R([vcgeq_u32(x2[0], t16[0])]);
	let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
	{
		live = R([vbicq_u32(live[0], t18[0])]);
	}
	if any(&live) {
		let t19 = if80fce03cd422c47(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, x4, x2, x3);
		let t20 = ibfccb36ed2b0fad9(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, x4, x3, x2);
		idac5cff89be93cdf(l, lid0, live, x0b, x0i, t19.as_ptr() as *const u8, 0u32, t20);
	}
}

