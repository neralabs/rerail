//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_lower`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaef3e5929303abaf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<1>, x5: *const u8, x6: R<1>, x7: bool) -> R<1> {
	let mut x8 = [[0u8; 56]; 8];
	let mut x21: u32 = 0;
	let mut x27: u32 = 0;
	let mut x38: u32 = 0;
	let mut x45: u32 = 0;
	let mut x48: u32 = 0;
	let mut x51: u32 = 0;
	let mut x52: u32 = 0;
	let mut x53: u32 = 0;
	let mut x55: u32 = 0;
	let mut x69: u32 = 0;
	let mut x77: u32 = 0;
	let mut x90: u32 = 0;
	let mut x98: u32 = 0;
	let [mut x11, mut x12, mut x14, mut x15, mut x20, mut x22, mut x25, mut x26, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x37, mut x40, mut x41, mut x42, mut x43, mut x44, mut x46, mut x49, mut x50, mut x54, mut x56, mut x57, mut x62, mut x63, mut x64, mut x65, mut x66, mut x67, mut x68, mut x71, mut x72, mut x73, mut x74, mut x75, mut x76, mut x78, mut x79, mut x80, mut x81, mut x82, mut x84, mut x85, mut x86, mut x87, mut x88, mut x89, mut x92, mut x93, mut x94, mut x95, mut x96, mut x97, mut x100, mut x101, mut x102, mut x103] = [Z1; 62];
	let [mut x9, mut x10, mut x13, mut x16, mut x17, mut x18, mut x19, mut x23, mut x24, mut x36, mut x39, mut x47, mut x58, mut x59, mut x60, mut x61, mut x70, mut x83, mut x91, mut x99] = [Z2; 20];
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
		let t47 = splat64(0i64 as u64);
		x19 = t47;
		x20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x21 = 0u32;
		let mut t48 = live;
		loop {
			let t49 = splat(x21);
			let t50: R<1> = R([vcltq_u32(t49[0], x11[0])]);
			let t51: R<1> = R([vandq_u32(t50[0], x12[0])]);
			let t52: R<1> = R([vmvnq_u32(x20[0])]);
			let t53: R<1> = R([vandq_u32(t51[0], t52[0])]);
			t48 = R([vandq_u32(t48[0], t53[0])]);
			if !any(&t48) { break; }
			let mut t54 = Z1;
			let t55 = splat64(x1 as usize as u64);
			let t56 = splat(x21);
			x22 = i46561ee2326a7aac(l, lid0, t48, x0, t55, x8.as_mut_ptr() as *const u8, 0u32, t56);
			let t57 = splat64(x1 as usize as u64);
			x23 = i9aec6ffaeb57f43e(l, lid0, t48, x0, t57, x8.as_mut_ptr() as *const u8, 0u32, x22);
			let t58 = eq64(x23, x16);
			let t59 = eq64(x23, x18);
			let t60: R<1> = R([vorrq_u32(t58[0], t59[0])]);
			let t61: R<1> = R([vbicq_u32(t48[0], t60[0])]);
			let mut t62: R<1> = t60;
			if any(&t61) {
				let t63 = splat64(x1 as usize as u64);
				let t64 = if0e23a56bbb9ac5f(l, lid0, t61, x0, t63, x8.as_mut_ptr() as *const u8, 0u32, x22);
				let t65 = splat64(x1 as usize as u64);
				let t66 = iadc3227e2a0c73d1(l, lid0, t61, x0, t65, x8.as_mut_ptr() as *const u8, 0u32, x22);
				let t67: R<1>;
				let t68 = bits(&t61);
				if t68.count_ones() <= 2 {
					let t69 = core::mem::transmute::<R<2>, [u32; 16]>(t64);
					let t70 = core::mem::transmute::<R<1>, [u32; 8]>(t66);
					let mut t71 = [0u32; 8];
					let mut t72 = t68;
					while t72 != 0 {
						let j = t72.trailing_zeros() as usize;
						t72 &= t72 - 1;
						let t73 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t69[8 + j] as u64) << 32 | t69[j] as u64) as i64, t70[j]);
						t71[j] = t73;
					}
					t67 = core::mem::transmute::<[u32; 8], R<1>>(t71);
				} else {
					let t74 = splat64(x1 as usize as u64);
					t67 = if1a36b5535dd44a3(l, lid0, t61, t74, t64, t66);
				}
				let t75 = splat(4294967295u32);
				let t76: R<1> = R([vceqq_u32(t67[0], t75[0])]);
				t62 = R([vbslq_u32(t61[0], t76[0], t62[0])]);
			}
			let t77: R<1> = R([vandq_u32(t48[0], t62[0])]);
			if any(&t77) {
				t54 = R([vorrq_u32(t54[0], t77[0])]);
			}
			let t78: R<1> = R([vbicq_u32(vandq_u32(t48[0], live[0]), t54[0])]);
			if any(&t78) {
				let t79 = splat64(x1 as usize as u64);
				let t80 = Z1;
				let t81 = x8.as_mut_ptr() as *const u8;
				let t82 = i32816739e65cf974(l, lid0, t78, x0, t79, t81, 0u32, x22, t80, &mut x24);
				let t83 = splat(1u32);
				let t84: R<1> = R([vceqq_u32(t82[0], t83[0])]);
				let t85: R<1> = R([vandq_u32(t78[0], t84[0])]);
				{
					x19 = R(core::array::from_fn(|r| vbslq_u32(t85[0], x24[r], x19[r])));
					let t86 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					x20 = R([vbslq_u32(t85[0], t86[0], x20[0])]);
				}
			}
			let t87: R<1> = R([vandq_u32(t48[0], live[0])]);
			let t88 = x21;
			x21 = x21.wrapping_add(1u32);
		}
		let t89 = splat(4294967295u32);
		x25 = t89;
		let t90 = Z1;
		x26 = t90;
		x27 = 0u32;
		let mut t91 = live;
		loop {
			let t92 = splat(x27);
			let t93: R<1> = R([vcltq_u32(t92[0], x11[0])]);
			t91 = R([vandq_u32(t91[0], t93[0])]);
			if !any(&t91) { break; }
			let t94 = splat64(x1 as usize as u64);
			let t95 = splat(x27);
			let t96 = i46561ee2326a7aac(l, lid0, t91, x0, t94, x8.as_mut_ptr() as *const u8, 0u32, t95);
			let t97 = splat64(x1 as usize as u64);
			let t98 = i9aec6ffaeb57f43e(l, lid0, t91, x0, t97, x8.as_mut_ptr() as *const u8, 0u32, t96);
			let t99: R<1>;
			let t100 = bits(&t91);
			if t100.count_ones() <= 2 {
				let t101 = core::mem::transmute::<R<2>, [u32; 16]>(t98);
				let mut t102 = [0u32; 8];
				let mut t103 = t100;
				while t103 != 0 {
					let j = t103.trailing_zeros() as usize;
					t103 &= t103 - 1;
					let t104 = i2010b12be95456c5(l, lid0, splat(u32::MAX), x1, ((t101[8 + j] as u64) << 32 | t101[j] as u64) as i64);
					t102[j] = if t104 { u32::MAX } else { 0 };
				}
				t99 = core::mem::transmute::<[u32; 8], R<1>>(t102);
			} else {
				let t105 = splat64(x1 as usize as u64);
				t99 = idc24d06265ef9807(l, lid0, t91, t105, t98);
			}
			let t106: R<1> = R([vmvnq_u32(t99[0])]);
			let t107: R<1> = R([vandq_u32(t91[0], t106[0])]);
			if any(&t107) {
				let t108 = x26;
				x26 = R([vsubq_u32(x26[0], t107[0])]);
				let t109 = ix_on(t107, t0);
				let t110 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t109, 56);
				let t111: R<1> = R([vcgtq_u32(t110[0], t90[0])]);
				let t112 = ix_on(t107, t0);
				let t113 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t112, 56);
				let t114: R<1> = R([vceqq_u32(x26[0], t113[0])]);
				let t115: R<1> = R([vandq_u32(t111[0], t114[0])]);
				let t116: R<1> = R([vandq_u32(t107[0], t115[0])]);
				{
					let t117 = splat(x27);
					x25 = R([vbslq_u32(t116[0], t117[0], x25[0])]);
				}
			}
			let t118: R<1> = R([vandq_u32(t91[0], live[0])]);
			let t119 = x27;
			x27 = x27.wrapping_add(1u32);
		}
		let t120 = ix_on(live, t0);
		let t121 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t120, 56);
		let t122: R<1> = R([vceqq_u32(t121[0], t90[0])]);
		let t123: R<1> = R([vmvnq_u32(x12[0])]);
		let t124: R<1> = R([vandq_u32(t122[0], t123[0])]);
		let t125 = ix_on(live, t0);
		let t126 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t125, 56);
		let t127 = splat(1u32);
		let t128: R<1> = R([vaddq_u32(x26[0], t127[0])]);
		let t129: R<1> = R([vceqq_u32(t126[0], t128[0])]);
		x28 = R([vandq_u32(t124[0], t129[0])]);
		let t130 = ix_on(live, t0);
		let t131 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t130, 56);
		let t132 = splat(2u32);
		let t133: R<1> = R([vceqq_u32(t131[0], t132[0])]);
		let mut t134 = Z1;
		let t135: R<1> = R([vandq_u32(live[0], t133[0])]);
		let t136: R<1> = R([vbicq_u32(live[0], t133[0])]);
		if any(&t135) {
			let t137 = ix_on(t135, t0);
			let t138 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t137, 56);
			let t139: R<1>;
			let t140 = bits(&t135);
			if t140.count_ones() <= 2 {
				let t141 = core::mem::transmute::<R<1>, [u32; 8]>(t138);
				let mut t142 = [0u32; 8];
				let mut t143 = t140;
				while t143 != 0 {
					let j = t143.trailing_zeros() as usize;
					t143 &= t143 - 1;
					let t144 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t141[j], 4u32);
					t142[j] = t144;
				}
				t139 = core::mem::transmute::<[u32; 8], R<1>>(t142);
			} else {
				let t145 = splat64(x1 as usize as u64);
				t139 = ie9dee7158312ecf0(l, lid0, t135, t145, t138, 4u32);
			}
			t134 = R([vbslq_u32(t135[0], t139[0], t134[0])]);
		}
		{
			t134 = R([vbslq_u32(t136[0], t90[0], t134[0])]);
		}
		x29 = t134;
		let t146 = splat(3u32);
		let t147: R<1> = R([vceqq_u32(x29[0], t146[0])]);
		let t148 = splat(4u32);
		let t149: R<1> = R([vceqq_u32(x29[0], t148[0])]);
		let t150: R<1> = R([vorrq_u32(t147[0], t149[0])]);
		let t151: R<1> = R([vmvnq_u32(x12[0])]);
		let t152: R<1> = R([vandq_u32(t150[0], t151[0])]);
		let t153 = ix_on(live, t0);
		let t154 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t153, 56);
		let t155: R<1> = R([vaddq_u32(x26[0], t127[0])]);
		let t156: R<1> = R([vceqq_u32(t154[0], t155[0])]);
		x30 = R([vandq_u32(t152[0], t156[0])]);
		x31 = R([vorrq_u32(x28[0], x30[0])]);
		let t157: R<1> = R([x9[0]]);
		let t158: R<1> = R([vaddq_u32(x4[0], t90[0])]);
		let t159 = words1(t158);
		stj_u32(live, t157, |j| (x1 as *mut u8).add(t159[j] as usize * 1));
		let t160: R<1> = R([x10[0]]);
		let t161: R<1> = R([vaddq_u32(x4[0], t148[0])]);
		let t162 = words1(t161);
		stj_u32(live, t160, |j| (x1 as *mut u8).add(t162[j] as usize * 1));
		let t163: R<1> = R([x13[0]]);
		let t164 = splat(8u32);
		let t165: R<1> = R([vaddq_u32(x4[0], t164[0])]);
		let t166 = words1(t165);
		stj_u32(live, t163, |j| (x1 as *mut u8).add(t166[j] as usize * 1));
		let t167 = ida30069fe7bd5c1b(l, lid0, live, x0, x9);
		let t168 = splat(12u32);
		let t169: R<1> = R([vaddq_u32(x4[0], t168[0])]);
		let t170 = words1(t169);
		stj_u32(live, t167, |j| (x1 as *mut u8).add(t170[j] as usize * 1));
		let t171 = splat(16u32);
		let t172: R<1> = R([vaddq_u32(x4[0], t171[0])]);
		let t173 = words1(t172);
		stj_u32(live, x25, |j| (x1 as *mut u8).add(t173[j] as usize * 1));
		let mut t174 = Z1;
		let t175: R<1> = R([vandq_u32(live[0], x12[0])]);
		let t176: R<1> = R([vbicq_u32(live[0], x12[0])]);
		{
			t174 = R([vbslq_u32(t175[0], t90[0], t174[0])]);
		}
		{
			let mut t177 = Z1;
			let t178: R<1> = R([vandq_u32(t176[0], x28[0])]);
			let t179: R<1> = R([vbicq_u32(t176[0], x28[0])]);
			{
				t177 = R([vbslq_u32(t178[0], t132[0], t177[0])]);
			}
			{
				t177 = R([vbslq_u32(t179[0], t127[0], t177[0])]);
			}
			t174 = R([vbslq_u32(t176[0], t177[0], t174[0])]);
		}
		x32 = t174;
		let t180 = ix_on(live, t0);
		let t181 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t180, 56);
		let t182: R<1> = R([vceqq_u32(t181[0], t127[0])]);
		let t183: R<1> = R([vandq_u32(live[0], t182[0])]);
		{
			let mut t184 = Z1;
			let t185: R<1> = R([vandq_u32(t183[0], x12[0])]);
			let t186: R<1> = R([vbicq_u32(t183[0], x12[0])]);
			{
				let t187 = splat(5u32);
				t184 = R([vbslq_u32(t185[0], t187[0], t184[0])]);
			}
			{
				t184 = R([vbslq_u32(t186[0], t146[0], t184[0])]);
			}
			x32 = R([vbslq_u32(t183[0], t184[0], x32[0])]);
		}
		let t188 = ix_on(live, t0);
		let t189 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t188, 56);
		let t190: R<1> = R([vceqq_u32(t189[0], t132[0])]);
		let t191: R<1> = R([vandq_u32(live[0], t190[0])]);
		{
			let mut t192 = Z1;
			let t193: R<1> = R([vandq_u32(t191[0], x12[0])]);
			let t194: R<1> = R([vbicq_u32(t191[0], x12[0])]);
			{
				let t195 = splat(6u32);
				t192 = R([vbslq_u32(t193[0], t195[0], t192[0])]);
			}
			{
				let mut t196 = Z1;
				let t197: R<1> = R([vandq_u32(t194[0], x30[0])]);
				let t198: R<1> = R([vbicq_u32(t194[0], x30[0])]);
				{
					let t199 = splat(7u32);
					t196 = R([vbslq_u32(t197[0], t199[0], t196[0])]);
				}
				{
					t196 = R([vbslq_u32(t198[0], t148[0], t196[0])]);
				}
				t192 = R([vbslq_u32(t194[0], t196[0], t192[0])]);
			}
			x32 = R([vbslq_u32(t191[0], t192[0], x32[0])]);
		}
		let t200 = splat(20u32);
		let t201: R<1> = R([vaddq_u32(x4[0], t200[0])]);
		let t202 = words1(t201);
		stj_u32(live, x32, |j| (x1 as *mut u8).add(t202[j] as usize * 1));
		let mut t203 = Z1;
		let t204: R<1> = R([vandq_u32(live[0], x31[0])]);
		let t205: R<1> = R([vbicq_u32(live[0], x31[0])]);
		{
			t203 = R([vbslq_u32(t204[0], t127[0], t203[0])]);
		}
		{
			t203 = R([vbslq_u32(t205[0], t90[0], t203[0])]);
		}
		let t206: R<1> = R([vaddq_u32(x11[0], t203[0])]);
		let t207 = splat(24u32);
		let t208: R<1> = R([vaddq_u32(x4[0], t207[0])]);
		let t209 = words1(t208);
		stj_u32(live, t206, |j| (x1 as *mut u8).add(t209[j] as usize * 1));
		let t210 = splat(28u32);
		let t211: R<1> = R([vaddq_u32(x4[0], t210[0])]);
		let t212 = words1(t211);
		stj_u32(live, t90, |j| (x1 as *mut u8).add(t212[j] as usize * 1));
		let t213 = splat(32u32);
		let t214: R<1> = R([vaddq_u32(x4[0], t213[0])]);
		let t215 = words1(t214);
		stj_u32(live, x14, |j| (x1 as *mut u8).add(t215[j] as usize * 1));
		let t216 = splat(36u32);
		let t217: R<1> = R([vaddq_u32(x4[0], t216[0])]);
		let t218 = words1(t217);
		stj_u32(live, x2, |j| (x1 as *mut u8).add(t218[j] as usize * 1));
		let t219 = splat(40u32);
		let t220: R<1> = R([vaddq_u32(x4[0], t219[0])]);
		let t221 = words1(t220);
		stj_u32(live, x3, |j| (x1 as *mut u8).add(t221[j] as usize * 1));
		let t222 = splat(44u32);
		let t223: R<1> = R([vaddq_u32(x4[0], t222[0])]);
		let t224 = words1(t223);
		stj_u32(live, t90, |j| (x1 as *mut u8).add(t224[j] as usize * 1));
		x33 = t168;
		x34 = t90;
		x35 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x36 = splat64(0u64);
		let t225: R<1> = R([vandq_u32(live[0], x28[0])]);
		if any(&t225) {
			let t226: R<1> = R([vmulq_u32(t148[0], x33[0])]);
			let t227: R<1> = R([vaddq_u32(x4[0], t226[0])]);
			let t228 = splat(7u32);
			let t229 = words1(t227);
			stj_u32(t225, t228, |j| (x1 as *mut u8).add(t229[j] as usize * 1));
			let t230: R<1> = R([x13[0]]);
			let t231: R<1> = R([vaddq_u32(x33[0], t127[0])]);
			let t232: R<1> = R([vmulq_u32(t148[0], t231[0])]);
			let t233: R<1> = R([vaddq_u32(x4[0], t232[0])]);
			let t234 = words1(t233);
			stj_u32(t225, t230, |j| (x1 as *mut u8).add(t234[j] as usize * 1));
			let t235: R<1> = R([vaddq_u32(x33[0], t132[0])]);
			let t236: R<1> = R([vmulq_u32(t148[0], t235[0])]);
			let t237: R<1> = R([vaddq_u32(x4[0], t236[0])]);
			let t238 = words1(t237);
			stj_u32(t225, x14, |j| (x1 as *mut u8).add(t238[j] as usize * 1));
			let t239: R<1> = R([vaddq_u32(x33[0], t146[0])]);
			let t240: R<1> = R([vmulq_u32(t148[0], t239[0])]);
			let t241: R<1> = R([vaddq_u32(x4[0], t240[0])]);
			let t242 = splat(511u32);
			let t243 = words1(t241);
			stj_u32(t225, t242, |j| (x1 as *mut u8).add(t243[j] as usize * 1));
			let t244: R<1> = R([vaddq_u32(x33[0], t148[0])]);
			let t245: R<1> = R([vmulq_u32(t148[0], t244[0])]);
			let t246: R<1> = R([vaddq_u32(x4[0], t245[0])]);
			let t247 = words1(t246);
			stj_u32(t225, t89, |j| (x1 as *mut u8).add(t247[j] as usize * 1));
			let t248 = splat(5u32);
			let t249: R<1> = R([vaddq_u32(x33[0], t248[0])]);
			let t250: R<1> = R([vmulq_u32(t148[0], t249[0])]);
			let t251: R<1> = R([vaddq_u32(x4[0], t250[0])]);
			let t252 = words1(t251);
			stj_u32(t225, t89, |j| (x1 as *mut u8).add(t252[j] as usize * 1));
			let t253 = splat(6u32);
			let t254: R<1> = R([vaddq_u32(x33[0], t253[0])]);
			let t255: R<1> = R([vmulq_u32(t148[0], t254[0])]);
			let t256: R<1> = R([vaddq_u32(x4[0], t255[0])]);
			let t257 = words1(t256);
			stj_u32(t225, t90, |j| (x1 as *mut u8).add(t257[j] as usize * 1));
			x37 = t90;
			x38 = 0u32;
			let mut t258 = t225;
			loop {
				let t259 = splat(x38);
				let t260: R<1> = R([vcltq_u32(t259[0], x14[0])]);
				t258 = R([vandq_u32(t258[0], t260[0])]);
				if !any(&t258) { break; }
				let t261 = x8.as_mut_ptr() as *const u8;
				x40 = i6e23c816121d50bf(l, lid0, t258, x0, x1, t261, 0u32, x38, &mut x39);
				x41 = t90;
				let t262: R<1> = R([vaddq_u32(x33[0], t164[0])]);
				let t263 = splat(4u32.wrapping_mul(x38));
				x42 = R([vaddq_u32(t262[0], t263[0])]);
				let t264: R<1> = R([vmulq_u32(t148[0], x42[0])]);
				let t265: R<1> = R([vaddq_u32(x4[0], t264[0])]);
				let t266 = words1(t265);
				stj_u32(t258, t90, |j| (x1 as *mut u8).add(t266[j] as usize * 1));
				let t267: R<1> = R([vceqq_u32(x40[0], t127[0])]);
				let t268: R<1> = R([vandq_u32(t258[0], t267[0])]);
				if any(&t268) {
					let t269: R<1>;
					let t270 = bits(&t268);
					if t270.count_ones() <= 2 {
						let t271 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
						let t272 = core::mem::transmute::<R<1>, [u32; 8]>(x42);
						let t273 = core::mem::transmute::<R<2>, [u32; 16]>(x39);
						let mut t274 = [0u32; 8];
						let mut t275 = t270;
						while t275 != 0 {
							let j = t275.trailing_zeros() as usize;
							t275 &= t275 - 1;
							let t276 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t271[j], t272[j], ((t273[8 + j] as u64) << 32 | t273[j] as u64) as i64);
							t274[j] = t276;
						}
						t269 = core::mem::transmute::<[u32; 8], R<1>>(t274);
					} else {
						t269 = i942dc814623c258a(l, lid0, t268, x1, x4, x42, x39);
					}
					x43 = t269;
					let t277: R<1> = R([vcneq_u32(x43[0], t89[0])]);
					let t278: R<1> = R([vandq_u32(t268[0], t277[0])]);
					if any(&t278) {
						x40 = R([vbslq_u32(t278[0], t146[0], x40[0])]);
						let t279: R<1> = R([vaddq_u32(x43[0], t127[0])]);
						let t280: R<1> = R([vmulq_u32(t148[0], t279[0])]);
						let t281: R<1> = R([vaddq_u32(x4[0], t280[0])]);
						let t282 = ix_on(t278, t281);
						let t283 = ld_u32(x1 as *const u8, t282, 1);
						x41 = R([vbslq_u32(t278[0], t283[0], x41[0])]);
					}
					let t284: R<1> = R([vbicq_u32(t268[0], t277[0])]);
					{
						let t285: R<1>;
						let t286 = bits(&t284);
						if t286.count_ones() <= 2 {
							let mut t287 = [0u32; 8];
							let mut t288 = t286;
							while t288 != 0 {
								let j = t288.trailing_zeros() as usize;
								t288 &= t288 - 1;
								let t289 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 0u32, 254u32, x38);
								t287[j] = t289;
							}
							t285 = core::mem::transmute::<[u32; 8], R<1>>(t287);
						} else {
							let t290 = ia74b283322bfa4b0(l, lid0, t284, 0u32, 254u32, x38);
							t285 = splat(t290);
						}
						x41 = R([vbslq_u32(t284[0], t285[0], x41[0])]);
					}
				}
				let t291: R<1> = R([vbicq_u32(t258[0], t267[0])]);
				if any(&t291) {
					let t292: R<1> = R([vceqq_u32(x40[0], t253[0])]);
					let t293: R<1> = R([vandq_u32(t291[0], t292[0])]);
					{
						res = R([vbslq_u32(t293[0], t253[0], res[0])]);
						live = R([vbicq_u32(live[0], t293[0])]);
					}
					let t294: R<1> = R([vbicq_u32(t291[0], t292[0])]);
					if any(&t294) {
						let t295: R<1> = R([vceqq_u32(x40[0], t90[0])]);
						let t296: R<1> = R([vandq_u32(t294[0], t295[0])]);
						{
							res = R([vbslq_u32(t296[0], t164[0], res[0])]);
							live = R([vbicq_u32(live[0], t296[0])]);
						}
					}
				}
				let t297: R<1> = R([vandq_u32(t258[0], live[0])]);
				if any(&t297) {
					let t298: R<1> = R([vceqq_u32(x40[0], t148[0])]);
					let t299: R<1> = R([vceqq_u32(x40[0], t248[0])]);
					let t300: R<1> = R([vorrq_u32(t298[0], t299[0])]);
					let t301: R<1> = R([vandq_u32(t297[0], t300[0])]);
					{
						let t302 = splat(1u32.wrapping_shl(x38 as u32));
						let t303: R<1> = R([vorrq_u32(x37[0], t302[0])]);
						x37 = R([vbslq_u32(t301[0], t303[0], x37[0])]);
					}
					let t304: R<1> = R([vmulq_u32(t148[0], x42[0])]);
					let t305: R<1> = R([vaddq_u32(x4[0], t304[0])]);
					let t306 = words1(t305);
					stj_u32(t297, x40, |j| (x1 as *mut u8).add(t306[j] as usize * 1));
					let t307: R<1> = R([vaddq_u32(x42[0], t127[0])]);
					let t308: R<1> = R([vmulq_u32(t148[0], t307[0])]);
					let t309: R<1> = R([vaddq_u32(x4[0], t308[0])]);
					let t310 = words1(t309);
					stj_u32(t297, x41, |j| (x1 as *mut u8).add(t310[j] as usize * 1));
					let t311: R<1> = R([x39[0]]);
					let t312: R<1> = R([vaddq_u32(x42[0], t132[0])]);
					let t313: R<1> = R([vmulq_u32(t148[0], t312[0])]);
					let t314: R<1> = R([vaddq_u32(x4[0], t313[0])]);
					let t315 = words1(t314);
					stj_u32(t297, t311, |j| (x1 as *mut u8).add(t315[j] as usize * 1));
					let t316 = shr64(x39, 32u64 as u32);
					let t317: R<1> = R([t316[0]]);
					let t318: R<1> = R([vaddq_u32(x42[0], t146[0])]);
					let t319: R<1> = R([vmulq_u32(t148[0], t318[0])]);
					let t320: R<1> = R([vaddq_u32(x4[0], t319[0])]);
					let t321 = words1(t320);
					stj_u32(t297, t317, |j| (x1 as *mut u8).add(t321[j] as usize * 1));
				}
				let t322: R<1> = R([vandq_u32(t258[0], live[0])]);
				let t323 = x38;
				x38 = x38.wrapping_add(1u32);
				t258 = R([vandq_u32(t258[0], live[0])]);
			}
			let t324: R<1> = R([vandq_u32(t225[0], live[0])]);
			if any(&t324) {
				let t325: R<1> = R([vaddq_u32(x33[0], t228[0])]);
				let t326: R<1> = R([vmulq_u32(t148[0], t325[0])]);
				let t327: R<1> = R([vaddq_u32(x4[0], t326[0])]);
				let t328 = words1(t327);
				stj_u32(t324, x37, |j| (x1 as *mut u8).add(t328[j] as usize * 1));
				let t329: R<1> = R([vmulq_u32(t148[0], x14[0])]);
				let t330: R<1> = R([vaddq_u32(t164[0], t329[0])]);
				let t331: R<1> = R([vaddq_u32(x33[0], t330[0])]);
				x33 = R([vbslq_u32(t324[0], t331[0], x33[0])]);
				x34 = R([vbslq_u32(t324[0], t127[0], x34[0])]);
				let t332 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x35 = R([vbslq_u32(t324[0], t332[0], x35[0])]);
			}
		}
		if any(&live) {
			let t333: R<1> = R([vandq_u32(live[0], x30[0])]);
			if any(&t333) {
				let t334 = ix_on(t333, t0);
				let t335 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t334, 56);
				let t336: R<1>;
				let t337 = bits(&t333);
				if t337.count_ones() <= 2 {
					let t338 = core::mem::transmute::<R<1>, [u32; 8]>(t335);
					let mut t339 = [0u32; 8];
					let mut t340 = t337;
					while t340 != 0 {
						let j = t340.trailing_zeros() as usize;
						t340 &= t340 - 1;
						let t341 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t338[j], 12u32);
						t339[j] = t341;
					}
					t336 = core::mem::transmute::<[u32; 8], R<1>>(t339);
				} else {
					let t342 = splat64(x1 as usize as u64);
					t336 = ie9dee7158312ecf0(l, lid0, t333, t342, t335, 12u32);
				}
				x44 = t336;
				let t343: R<1> = R([vmulq_u32(t148[0], x33[0])]);
				let t344: R<1> = R([vaddq_u32(x4[0], t343[0])]);
				let t345 = splat(7u32);
				let t346 = words1(t344);
				stj_u32(t333, t345, |j| (x1 as *mut u8).add(t346[j] as usize * 1));
				let t347 = ix_on(t333, t0);
				let t348 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t347, 56);
				let t349: R<1>;
				let t350 = bits(&t333);
				if t350.count_ones() <= 2 {
					let t351 = core::mem::transmute::<R<1>, [u32; 8]>(t348);
					let mut t352 = [0u32; 8];
					let mut t353 = t350;
					while t353 != 0 {
						let j = t353.trailing_zeros() as usize;
						t353 &= t353 - 1;
						let t354 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t351[j], 8u32);
						t352[j] = t354;
					}
					t349 = core::mem::transmute::<[u32; 8], R<1>>(t352);
				} else {
					let t355 = splat64(x1 as usize as u64);
					t349 = ie9dee7158312ecf0(l, lid0, t333, t355, t348, 8u32);
				}
				let t356: R<1>;
				let t357 = bits(&t333);
				if t357.count_ones() <= 2 {
					let t358 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let t359 = core::mem::transmute::<R<1>, [u32; 8]>(t349);
					let mut t360 = [0u32; 8];
					let mut t361 = t357;
					while t361 != 0 {
						let j = t361.trailing_zeros() as usize;
						t361 &= t361 - 1;
						let t362 = ifb675e8bacc06e11(l, lid0, splat(u32::MAX), t358[j], t359[j], 0u32);
						t360[j] = t362;
					}
					t356 = core::mem::transmute::<[u32; 8], R<1>>(t360);
				} else {
					t356 = iac93a5ecc9e9f7cf(l, lid0, t333, x2, t349, t90);
				}
				let t363: R<1> = R([vaddq_u32(x33[0], t127[0])]);
				let t364: R<1> = R([vmulq_u32(t148[0], t363[0])]);
				let t365: R<1> = R([vaddq_u32(x4[0], t364[0])]);
				let t366 = words1(t365);
				stj_u32(t333, t356, |j| (x1 as *mut u8).add(t366[j] as usize * 1));
				let t367: R<1> = R([vaddq_u32(x44[0], t127[0])]);
				let t368: R<1> = R([vaddq_u32(x33[0], t132[0])]);
				let t369: R<1> = R([vmulq_u32(t148[0], t368[0])]);
				let t370: R<1> = R([vaddq_u32(x4[0], t369[0])]);
				let t371 = words1(t370);
				stj_u32(t333, t367, |j| (x1 as *mut u8).add(t371[j] as usize * 1));
				let t372: R<1> = R([vaddq_u32(x33[0], t146[0])]);
				let t373: R<1> = R([vmulq_u32(t148[0], t372[0])]);
				let t374: R<1> = R([vaddq_u32(x4[0], t373[0])]);
				let t375 = splat(511u32);
				let t376 = words1(t374);
				stj_u32(t333, t375, |j| (x1 as *mut u8).add(t376[j] as usize * 1));
				let t377 = ix_on(t333, t0);
				let t378 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t377, 56);
				let t379: R<1>;
				let t380 = bits(&t333);
				if t380.count_ones() <= 2 {
					let t381 = core::mem::transmute::<R<1>, [u32; 8]>(t378);
					let mut t382 = [0u32; 8];
					let mut t383 = t380;
					while t383 != 0 {
						let j = t383.trailing_zeros() as usize;
						t383 &= t383 - 1;
						let t384 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t381[j], 0u32);
						t382[j] = t384;
					}
					t379 = core::mem::transmute::<[u32; 8], R<1>>(t382);
				} else {
					let t385 = splat64(x1 as usize as u64);
					t379 = ie9dee7158312ecf0(l, lid0, t333, t385, t378, 0u32);
				}
				let t386: R<1> = R([vaddq_u32(x33[0], t148[0])]);
				let t387: R<1> = R([vmulq_u32(t148[0], t386[0])]);
				let t388: R<1> = R([vaddq_u32(x4[0], t387[0])]);
				let t389 = words1(t388);
				stj_u32(t333, t379, |j| (x1 as *mut u8).add(t389[j] as usize * 1));
				let t390 = splat(5u32);
				let t391: R<1> = R([vaddq_u32(x33[0], t390[0])]);
				let t392: R<1> = R([vmulq_u32(t148[0], t391[0])]);
				let t393: R<1> = R([vaddq_u32(x4[0], t392[0])]);
				let t394 = splat(4294967293u32);
				let t395 = words1(t393);
				stj_u32(t333, t394, |j| (x1 as *mut u8).add(t395[j] as usize * 1));
				let t396 = splat(6u32);
				let t397: R<1> = R([vaddq_u32(x33[0], t396[0])]);
				let t398: R<1> = R([vmulq_u32(t148[0], t397[0])]);
				let t399: R<1> = R([vaddq_u32(x4[0], t398[0])]);
				let t400 = words1(t399);
				stj_u32(t333, t90, |j| (x1 as *mut u8).add(t400[j] as usize * 1));
				let t401: R<1> = R([vaddq_u32(x33[0], t345[0])]);
				let t402: R<1> = R([vmulq_u32(t148[0], t401[0])]);
				let t403: R<1> = R([vaddq_u32(x4[0], t402[0])]);
				let t404 = words1(t403);
				stj_u32(t333, t90, |j| (x1 as *mut u8).add(t404[j] as usize * 1));
				x45 = 0u32;
				let mut t405 = t333;
				loop {
					let t406 = splat(x45);
					let t407: R<1> = R([vcleq_u32(t406[0], x44[0])]);
					t405 = R([vandq_u32(t405[0], t407[0])]);
					if !any(&t405) { break; }
					let t408: R<1> = R([vaddq_u32(x33[0], t164[0])]);
					let t409 = splat(4u32.wrapping_mul(x45));
					x46 = R([vaddq_u32(t408[0], t409[0])]);
					let t410 = splat(x45);
					let t411: R<1> = R([vcltq_u32(t410[0], x44[0])]);
					let mut t412 = Z2;
					let t413: R<1> = R([vandq_u32(t405[0], t411[0])]);
					let t414: R<1> = R([vbicq_u32(t405[0], t411[0])]);
					if any(&t413) {
						let t415 = ix_on(t413, t0);
						let t416 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t415, 56);
						let t417: R<2>;
						let t418 = bits(&t413);
						if t418.count_ones() <= 2 {
							let t419 = core::mem::transmute::<R<1>, [u32; 8]>(t416);
							let mut t420 = [0u32; 16];
							let mut t421 = t418;
							while t421 != 0 {
								let j = t421.trailing_zeros() as usize;
								t421 &= t421 - 1;
								let t422 = ib6f5ad8b632b4f82(l, lid0, splat(u32::MAX), x1, t419[j], x45);
								let t423: u64 = t422 as u64;
								t420[j] = t423 as u32;
								t420[8 + j] = (t423 >> 32) as u32;
							}
							t417 = core::mem::transmute::<[u32; 16], R<2>>(t420);
						} else {
							let t424 = splat64(x1 as usize as u64);
							let t425 = splat(x45);
							t417 = if30d68ace53489cf(l, lid0, t413, t424, t416, t425);
						}
						t412 = R(core::array::from_fn(|r| vbslq_u32(t413[0], t417[r], t412[r])));
					}
					{
						t412 = R(core::array::from_fn(|r| vbslq_u32(t414[0], t47[r], t412[r])));
					}
					x47 = t412;
					let t426 = splat(x45);
					let t427: R<1> = R([vcltq_u32(t426[0], x44[0])]);
					let mut t428 = Z1;
					let t429: R<1> = R([vandq_u32(t405[0], t427[0])]);
					let t430: R<1> = R([vbicq_u32(t405[0], t427[0])]);
					{
						t428 = R([vbslq_u32(t429[0], t127[0], t428[0])]);
					}
					{
						t428 = R([vbslq_u32(t430[0], t396[0], t428[0])]);
					}
					let t431: R<1> = R([vmulq_u32(t148[0], x46[0])]);
					let t432: R<1> = R([vaddq_u32(x4[0], t431[0])]);
					let t433 = words1(t432);
					stj_u32(t405, t428, |j| (x1 as *mut u8).add(t433[j] as usize * 1));
					let t434 = splat(x45);
					let t435: R<1> = R([vcltq_u32(t434[0], x44[0])]);
					let mut t436 = Z1;
					let t437: R<1> = R([vandq_u32(t405[0], t435[0])]);
					let t438: R<1> = R([vbicq_u32(t405[0], t435[0])]);
					if any(&t437) {
						let t439: R<1>;
						let t440 = bits(&t437);
						if t440.count_ones() <= 2 {
							let mut t441 = [0u32; 8];
							let mut t442 = t440;
							while t442 != 0 {
								let j = t442.trailing_zeros() as usize;
								t442 &= t442 - 1;
								let t443 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 0u32, 254u32, x45);
								t441[j] = t443;
							}
							t439 = core::mem::transmute::<[u32; 8], R<1>>(t441);
						} else {
							let t444 = ia74b283322bfa4b0(l, lid0, t437, 0u32, 254u32, x45);
							t439 = splat(t444);
						}
						t436 = R([vbslq_u32(t437[0], t439[0], t436[0])]);
					}
					{
						t436 = R([vbslq_u32(t438[0], t90[0], t436[0])]);
					}
					let t445: R<1> = R([vaddq_u32(x46[0], t127[0])]);
					let t446: R<1> = R([vmulq_u32(t148[0], t445[0])]);
					let t447: R<1> = R([vaddq_u32(x4[0], t446[0])]);
					let t448 = words1(t447);
					stj_u32(t405, t436, |j| (x1 as *mut u8).add(t448[j] as usize * 1));
					let t449: R<1> = R([x47[0]]);
					let t450: R<1> = R([vaddq_u32(x46[0], t132[0])]);
					let t451: R<1> = R([vmulq_u32(t148[0], t450[0])]);
					let t452: R<1> = R([vaddq_u32(x4[0], t451[0])]);
					let t453 = words1(t452);
					stj_u32(t405, t449, |j| (x1 as *mut u8).add(t453[j] as usize * 1));
					let t454 = shr64(x47, 32u64 as u32);
					let t455: R<1> = R([t454[0]]);
					let t456: R<1> = R([vaddq_u32(x46[0], t146[0])]);
					let t457: R<1> = R([vmulq_u32(t148[0], t456[0])]);
					let t458: R<1> = R([vaddq_u32(x4[0], t457[0])]);
					let t459 = words1(t458);
					stj_u32(t405, t455, |j| (x1 as *mut u8).add(t459[j] as usize * 1));
					let t460: R<1> = R([vandq_u32(t405[0], live[0])]);
					let t461 = x45;
					x45 = x45.wrapping_add(1u32);
				}
				let t462: R<1> = R([vaddq_u32(x44[0], t127[0])]);
				let t463: R<1> = R([vmulq_u32(t148[0], t462[0])]);
				let t464: R<1> = R([vaddq_u32(t164[0], t463[0])]);
				let t465: R<1> = R([vaddq_u32(x33[0], t464[0])]);
				x33 = R([vbslq_u32(t333[0], t465[0], x33[0])]);
				x34 = R([vbslq_u32(t333[0], t127[0], x34[0])]);
				let t466 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x35 = R([vbslq_u32(t333[0], t466[0], x35[0])]);
			}
			x48 = 0u32;
			let mut t467 = live;
			loop {
				let t468 = splat(x48);
				let t469: R<1> = R([vcltq_u32(t468[0], x11[0])]);
				t467 = R([vandq_u32(t467[0], t469[0])]);
				if !any(&t467) { break; }
				let mut t470 = Z1;
				x49 = t89;
				let t471: R<1> = R([vcneq_u32(x25[0], t89[0])]);
				let t472: R<1> = R([vandq_u32(vdupq_n_u32(if x48 == 0u32 { u32::MAX } else { 0 }), t471[0])]);
				let t473: R<1> = R([vandq_u32(t467[0], t472[0])]);
				{
					x49 = R([vbslq_u32(t473[0], x25[0], x49[0])]);
				}
				let t474: R<1> = R([vbicq_u32(t467[0], t472[0])]);
				if any(&t474) {
					let t475: R<1> = R([vcneq_u32(x25[0], t89[0])]);
					let t476: R<1> = R([vorrq_u32(vdupq_n_u32(if x48 > 0u32 { u32::MAX } else { 0 }), t475[0])]);
					x50 = R([vorrq_u32(t476[0], x31[0])]);
					x51 = 0u32;
					let mut t477 = t474;
					loop {
						let t478 = splat(x51);
						let t479: R<1> = R([vcltq_u32(t478[0], x11[0])]);
						let t480: R<1> = R([vceqq_u32(x49[0], t89[0])]);
						let t481: R<1> = R([vandq_u32(t479[0], t480[0])]);
						let t482: R<1> = R([vandq_u32(t481[0], x50[0])]);
						t477 = R([vandq_u32(t477[0], t482[0])]);
						if !any(&t477) { break; }
						let t483 = shr64(x36, (x51 as u64) as u32);
						let t484: R<1> = R([vandq_u32(t483[0], t127[0])]);
						let t485 = eq64(cat_w(t484, Z1), splat64(0u64));
						let t486: R<1> = R([vandq_u32(t477[0], t485[0])]);
						let mut t487: R<1> = t485;
						if any(&t486) {
							let t488 = i7180106298b3c50f(l, lid0, t486, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x4, x33, x51, x12, x28, x13);
							t487 = R([vbslq_u32(t486[0], t488[0], t487[0])]);
						}
						let t489: R<1> = R([vandq_u32(t477[0], t487[0])]);
						{
							let t490 = splat(x51);
							x49 = R([vbslq_u32(t489[0], t490[0], x49[0])]);
						}
						let t491: R<1> = R([vandq_u32(t477[0], live[0])]);
						let t492 = x51;
						x51 = x51.wrapping_add(1u32);
					}
					let t493: R<1> = R([vceqq_u32(x49[0], t89[0])]);
					let t494: R<1> = R([vandq_u32(t474[0], t493[0])]);
					if any(&t494) {
						x52 = 0u32;
						let mut t495 = t494;
						loop {
							let t496 = splat(x52);
							let t497: R<1> = R([vcltq_u32(t496[0], x11[0])]);
							let t498: R<1> = R([vceqq_u32(x49[0], t89[0])]);
							let t499: R<1> = R([vandq_u32(t497[0], t498[0])]);
							t495 = R([vandq_u32(t495[0], t499[0])]);
							if !any(&t495) { break; }
							let t500 = shr64(x36, (x52 as u64) as u32);
							let t501: R<1> = R([vandq_u32(t500[0], t127[0])]);
							let t502 = eq64(cat_w(t501, Z1), splat64(0u64));
							let t503: R<1> = R([vandq_u32(t495[0], t502[0])]);
							let mut t504: R<1> = t502;
							if any(&t503) {
								let t505 = splat(x52);
								let t506 = i457d8bae70a5d568(l, lid0, t503, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, t505, x36, x4, x33);
								let t507: R<1> = R([vmvnq_u32(t506[0])]);
								t504 = R([vbslq_u32(t503[0], t507[0], t504[0])]);
							}
							let t508: R<1> = R([vandq_u32(t495[0], t504[0])]);
							{
								let t509 = splat(x52);
								x49 = R([vbslq_u32(t508[0], t509[0], x49[0])]);
							}
							let t510: R<1> = R([vandq_u32(t495[0], live[0])]);
							let t511 = x52;
							x52 = x52.wrapping_add(1u32);
						}
						x53 = 0u32;
						let mut t512 = t494;
						loop {
							let t513 = bits(&t512);
							if t513.count_ones() <= 2 {
								let mut t514 = t513;
								while t514 != 0 {
									let j = t514.trailing_zeros() as usize;
									t514 &= t514 - 1;
									let t515 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
									let mut x11_j: u32 = t515[j];
									let t516 = core::mem::transmute::<R<2>, [u32; 16]>(x36);
									let mut x36_j: u64 = (t516[8 + j] as u64) << 32 | t516[j] as u64;
									let t517 = core::mem::transmute::<R<1>, [u32; 8]>(x49);
									let mut x49_j: u32 = t517[j];
									let mut x53_j: u32 = x53;
									loop {
										let mut t518: bool = x53_j < x11_j;
										if t518 {
											t518 = x49_j == 4294967295u32;
										}
										if !t518 { break; }
										if (((((x36_j).wrapping_shr((((x53_j) as u64)) as u32)) & (1u64))) == (0u64)) {
											x49_j = x53_j;
										}
										let t519 = x53_j;
										x53_j = x53_j.wrapping_add(1u32);
									}
									let mut t520 = words1(x49);
									t520[j] = x49_j as u32;
									x49 = regs1(t520);
								}
								break;
							}
							let t521 = splat(x53);
							let t522: R<1> = R([vcltq_u32(t521[0], x11[0])]);
							let t523: R<1> = R([vceqq_u32(x49[0], t89[0])]);
							let t524: R<1> = R([vandq_u32(t522[0], t523[0])]);
							t512 = R([vandq_u32(t512[0], t524[0])]);
							if !any(&t512) { break; }
							let t525 = shr64(x36, (x53 as u64) as u32);
							let t526: R<1> = R([vandq_u32(t525[0], t127[0])]);
							let t527 = eq64(cat_w(t526, Z1), splat64(0u64));
							let t528: R<1> = R([vandq_u32(t512[0], t527[0])]);
							{
								let t529 = splat(x53);
								x49 = R([vbslq_u32(t528[0], t529[0], x49[0])]);
							}
							let t530: R<1> = R([vandq_u32(t512[0], live[0])]);
							let t531 = x53;
							x53 = x53.wrapping_add(1u32);
						}
						let mut t532 = splat(if x7 { u32::MAX } else { 0 });
						if (x7) {
							t532 = i4b7e24b243d536fa(l, lid0, t494, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x49);
						}
						let t533: R<1> = R([vandq_u32(t494[0], t532[0])]);
						if any(&t533) {
							x54 = t89;
							x55 = 0u32;
							let mut t534 = t533;
							loop {
								let t535: R<1> = R([vceqq_u32(x54[0], t89[0])]);
								let t536: R<1> = R([vandq_u32(vdupq_n_u32(if x55 < 64u32 { u32::MAX } else { 0 }), t535[0])]);
								t534 = R([vandq_u32(t534[0], t536[0])]);
								if !any(&t534) { break; }
								let t537 = splat(x55);
								let t538: R<1> = R([vaddq_u32(x6[0], t537[0])]);
								let t539 = ix_on(t534, t538);
								x56 = ld_u8(x5 as *const u8, t539, 1);
								let t540: R<1> = R([vcltq_u32(x56[0], x11[0])]);
								let t541: R<1> = R([x56[0]]);
								let t542 = shrv64(x36, t541);
								let t543: R<1> = R([vandq_u32(t542[0], t127[0])]);
								let t544 = eq64(cat_w(t543, Z1), splat64(0u64));
								let t545: R<1> = R([vandq_u32(t540[0], t544[0])]);
								let t546: R<1> = R([vandq_u32(t534[0], t545[0])]);
								let mut t547: R<1> = t545;
								if any(&t546) {
									let t548 = i4b7e24b243d536fa(l, lid0, t546, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x56);
									t547 = R([vbslq_u32(t546[0], t548[0], t547[0])]);
								}
								let t549: R<1> = R([vandq_u32(t534[0], t547[0])]);
								let mut t550: R<1> = t547;
								if any(&t549) {
									let t551 = i457d8bae70a5d568(l, lid0, t549, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x56, x36, x4, x33);
									let t552: R<1> = R([vmvnq_u32(t551[0])]);
									t550 = R([vbslq_u32(t549[0], t552[0], t550[0])]);
								}
								let t553: R<1> = R([vandq_u32(t534[0], t550[0])]);
								{
									x54 = R([vbslq_u32(t553[0], x56[0], x54[0])]);
								}
								let t554: R<1> = R([vandq_u32(t534[0], live[0])]);
								let t555 = x55;
								x55 = x55.wrapping_add(1u32);
							}
							let t556: R<1> = R([vcneq_u32(x54[0], t89[0])]);
							let t557: R<1> = R([vandq_u32(t533[0], t556[0])]);
							{
								x49 = R([vbslq_u32(t557[0], x54[0], x49[0])]);
							}
						}
					}
				}
				let t558: R<1> = R([x49[0]]);
				let t559 = shlv64(splat64(1u64), t558);
				let t560 = x36 | t559;
				x36 = R(core::array::from_fn(|r| vbslq_u32(t467[0], t560[r], x36[r])));
				let t561 = splat64(x1 as usize as u64);
				x57 = i46561ee2326a7aac(l, lid0, t467, x0, t561, x8.as_mut_ptr() as *const u8, 0u32, x49);
				let t562 = splat64(x1 as usize as u64);
				let t563 = x8.as_mut_ptr() as *const u8;
				i8cd572f379eaf597(l, lid0, t467, x0, t562, t563, 0u32, x57, &mut x58, &mut x59);
				let t564 = splat64(x1 as usize as u64);
				x60 = i9aec6ffaeb57f43e(l, lid0, t467, x0, t564, x8.as_mut_ptr() as *const u8, 0u32, x57);
				let t565 = splat64(x1 as usize as u64);
				x61 = if0e23a56bbb9ac5f(l, lid0, t467, x0, t565, x8.as_mut_ptr() as *const u8, 0u32, x57);
				let t566 = splat64(x1 as usize as u64);
				x62 = iadc3227e2a0c73d1(l, lid0, t467, x0, t566, x8.as_mut_ptr() as *const u8, 0u32, x57);
				let t567 = eq64(x60, x18);
				let t568: R<1> = R([vandq_u32(t467[0], t567[0])]);
				if any(&t568) {
					x63 = x33;
					x64 = i35493cba2245b8f3(l, lid0, t568, x0, x1, x4, x33, x9, x10, x57, &mut x34, &mut x63);
					let t569: R<1> = R([vcneq_u32(x64[0], t90[0])]);
					let t570: R<1> = R([vandq_u32(t568[0], t569[0])]);
					{
						res = R([vbslq_u32(t570[0], x64[0], res[0])]);
						live = R([vbicq_u32(live[0], t570[0])]);
					}
					let t571: R<1> = R([vbicq_u32(vandq_u32(t568[0], live[0]), t470[0])]);
					if any(&t571) {
						x33 = R([vbslq_u32(t571[0], x63[0], x33[0])]);
						t470 = R([vorrq_u32(t470[0], t571[0])]);
					}
				}
				let t572: R<1> = R([vbicq_u32(vandq_u32(t467[0], live[0]), t470[0])]);
				if any(&t572) {
					let t573: R<1> = R([vcneq_u32(x25[0], t89[0])]);
					x65 = R([vandq_u32(vdupq_n_u32(if x48 == 0u32 { u32::MAX } else { 0 }), t573[0])]);
					let t574: R<1> = R([vceqq_u32(x25[0], t89[0])]);
					let t575 = eq64(x60, x16);
					let t576: R<1> = R([vorrq_u32(t574[0], t575[0])]);
					let mut t577 = Z1;
					let t578: R<1> = R([vandq_u32(t572[0], t576[0])]);
					let t579: R<1> = R([vbicq_u32(t572[0], t576[0])]);
					{
						t577 = R([vbslq_u32(t578[0], t90[0], t577[0])]);
					}
					{
						let mut t580 = Z1;
						let t581: R<1> = R([vandq_u32(t579[0], x65[0])]);
						let t582: R<1> = R([vbicq_u32(t579[0], x65[0])]);
						{
							t580 = R([vbslq_u32(t581[0], t132[0], t580[0])]);
						}
						{
							let t583: R<1> = R([vcltq_u32(x49[0], x25[0])]);
							let mut t584 = Z1;
							let t585: R<1> = R([vandq_u32(t582[0], t583[0])]);
							let t586: R<1> = R([vbicq_u32(t582[0], t583[0])]);
							{
								t584 = R([vbslq_u32(t585[0], t148[0], t584[0])]);
							}
							{
								t584 = R([vbslq_u32(t586[0], t146[0], t584[0])]);
							}
							t580 = R([vbslq_u32(t582[0], t584[0], t580[0])]);
						}
						t577 = R([vbslq_u32(t579[0], t580[0], t577[0])]);
					}
					x66 = t577;
					x67 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x68 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x69 = 0u32;
					let mut t587 = t572;
					loop {
						let t588 = splat(x69);
						let t589: R<1> = R([vcltq_u32(t588[0], x62[0])]);
						t587 = R([vandq_u32(t587[0], t589[0])]);
						if !any(&t587) { break; }
						let t590 = splat64(x1 as usize as u64);
						let t591 = splat(x69);
						let t592 = x8.as_mut_ptr() as *const u8;
						x71 = i32816739e65cf974(l, lid0, t587, x0, t590, t592, 0u32, x57, t591, &mut x70);
						let t593: R<1> = R([vceqq_u32(x71[0], t90[0])]);
						let t594: R<1> = R([vandq_u32(t587[0], t593[0])]);
						{
							res = R([vbslq_u32(t594[0], t164[0], res[0])]);
							live = R([vbicq_u32(live[0], t594[0])]);
						}
						let t595: R<1> = R([vandq_u32(t587[0], live[0])]);
						if any(&t595) {
							let t596: R<1> = R([vceqq_u32(x71[0], t127[0])]);
							let t597: R<1> = R([vandq_u32(t595[0], t596[0])]);
							let mut t598: R<1> = t596;
							if any(&t597) {
								let t599: R<1>;
								let t600 = bits(&t597);
								if t600.count_ones() <= 2 {
									let t601 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let t602 = core::mem::transmute::<R<1>, [u32; 8]>(x33);
									let t603 = core::mem::transmute::<R<2>, [u32; 16]>(x70);
									let mut t604 = [0u32; 8];
									let mut t605 = t600;
									while t605 != 0 {
										let j = t605.trailing_zeros() as usize;
										t605 &= t605 - 1;
										let t606 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t601[j], t602[j], ((t603[8 + j] as u64) << 32 | t603[j] as u64) as i64);
										t604[j] = t606;
									}
									t599 = core::mem::transmute::<[u32; 8], R<1>>(t604);
								} else {
									t599 = i942dc814623c258a(l, lid0, t597, x1, x4, x33, x70);
								}
								let t607: R<1> = R([vceqq_u32(t599[0], t89[0])]);
								t598 = R([vbslq_u32(t597[0], t607[0], t598[0])]);
							}
							let t608: R<1> = R([vandq_u32(t595[0], t598[0])]);
							{
								let t609 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x67 = R([vbslq_u32(t608[0], t609[0], x67[0])]);
							}
							let t610 = splat(6u32);
							let t611: R<1> = R([vceqq_u32(x71[0], t610[0])]);
							let t612: R<1> = R([vandq_u32(t595[0], t611[0])]);
							{
								let t613 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x68 = R([vbslq_u32(t612[0], t613[0], x68[0])]);
							}
						}
						let t614: R<1> = R([vandq_u32(t587[0], live[0])]);
						let t615 = x69;
						x69 = x69.wrapping_add(1u32);
						t587 = R([vandq_u32(t587[0], live[0])]);
					}
					let t616: R<1> = R([vbicq_u32(vandq_u32(t572[0], live[0]), t470[0])]);
					if any(&t616) {
						let t617 = eq64(x60, x16);
						let mut t618 = Z1;
						let t619: R<1> = R([vandq_u32(t616[0], t617[0])]);
						let t620: R<1> = R([vbicq_u32(t616[0], t617[0])]);
						{
							t618 = R([vbslq_u32(t619[0], t89[0], t618[0])]);
						}
						if any(&t620) {
							let t621: R<1>;
							let t622 = bits(&t620);
							if t622.count_ones() <= 2 {
								let t623 = core::mem::transmute::<R<2>, [u32; 16]>(x61);
								let t624 = core::mem::transmute::<R<1>, [u32; 8]>(x62);
								let mut t625 = [0u32; 8];
								let mut t626 = t622;
								while t626 != 0 {
									let j = t626.trailing_zeros() as usize;
									t626 &= t626 - 1;
									let t627 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t623[8 + j] as u64) << 32 | t623[j] as u64) as i64, t624[j]);
									t625[j] = t627;
								}
								t621 = core::mem::transmute::<[u32; 8], R<1>>(t625);
							} else {
								let t628 = splat64(x1 as usize as u64);
								t621 = if1a36b5535dd44a3(l, lid0, t620, t628, x61, x62);
							}
							t618 = R([vbslq_u32(t620[0], t621[0], t618[0])]);
						}
						x72 = t618;
						x75 = t90;
						let t629 = eq64(x60, x16);
						let t630: R<1> = R([vandq_u32(t616[0], t629[0])]);
						if any(&t630) {
							x76 = t89;
							x77 = 0u32;
							let mut t631 = t630;
							loop {
								let t632: R<1> = R([vceqq_u32(x76[0], t89[0])]);
								let t633: R<1> = R([vandq_u32(vdupq_n_u32(if x77 < 6u32 { u32::MAX } else { 0 }), t632[0])]);
								t631 = R([vandq_u32(t631[0], t633[0])]);
								if !any(&t631) { break; }
								let t634: R<2>;
								let t635 = bits(&t631);
								if t635.count_ones() <= 2 {
									let mut t636 = [0u32; 16];
									let mut t637 = t635;
									while t637 != 0 {
										let j = t637.trailing_zeros() as usize;
										t637 &= t637 - 1;
										let t638 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x77));
										let t639: u64 = t638 as u64;
										t636[j] = t639 as u32;
										t636[8 + j] = (t639 >> 32) as u32;
									}
									t634 = core::mem::transmute::<[u32; 16], R<2>>(t636);
								} else {
									let t640 = i33c18fc931fb820f(l, lid0, t631, x1, 7u32.wrapping_add(x77));
									t634 = splat64(t640 as u64);
								}
								let t641 = ne64(t634, splat64(0i64 as u64));
								let t642: R<1> = R([vandq_u32(t631[0], t641[0])]);
								let mut t643: R<1> = t641;
								if any(&t642) {
									let t644: R<2>;
									let t645 = bits(&t642);
									if t645.count_ones() <= 2 {
										let mut t646 = [0u32; 16];
										let mut t647 = t645;
										while t647 != 0 {
											let j = t647.trailing_zeros() as usize;
											t647 &= t647 - 1;
											let t648 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x77));
											let t649: u64 = t648 as u64;
											t646[j] = t649 as u32;
											t646[8 + j] = (t649 >> 32) as u32;
										}
										t644 = core::mem::transmute::<[u32; 16], R<2>>(t646);
									} else {
										let t650 = i33c18fc931fb820f(l, lid0, t642, x1, 7u32.wrapping_add(x77));
										t644 = splat64(t650 as u64);
									}
									let t651 = eq64(t644, x61);
									t643 = R([vbslq_u32(t642[0], t651[0], t643[0])]);
								}
								let t652: R<1> = R([vandq_u32(t631[0], t643[0])]);
								{
									let t653 = splat(x77);
									x76 = R([vbslq_u32(t652[0], t653[0], x76[0])]);
								}
								let t654: R<1> = R([vandq_u32(t631[0], live[0])]);
								let t655 = x77;
								x77 = x77.wrapping_add(1u32);
							}
							let t656: R<1> = R([vceqq_u32(x76[0], t89[0])]);
							let t657: R<1> = R([vandq_u32(t630[0], t656[0])]);
							{
								let t658 = splat(7u32);
								res = R([vbslq_u32(t657[0], t658[0], res[0])]);
								live = R([vbicq_u32(live[0], t657[0])]);
							}
							let t659: R<1> = R([vbicq_u32(vandq_u32(t630[0], live[0]), t470[0])]);
							if any(&t659) {
								let t660: R<1> = R([vorrq_u32(x67[0], x68[0])]);
								let t661: R<1> = R([vandq_u32(t659[0], t660[0])]);
								{
									let t662 = splat(5u32);
									res = R([vbslq_u32(t661[0], t662[0], res[0])]);
									live = R([vbicq_u32(live[0], t661[0])]);
								}
								let t663: R<1> = R([vbicq_u32(vandq_u32(t659[0], live[0]), t470[0])]);
								if any(&t663) {
									let t664 = splat(5u32);
									x73 = R([vbslq_u32(t663[0], t664[0], x73[0])]);
									x74 = R([vbslq_u32(t663[0], x76[0], x74[0])]);
								}
							}
						}
						let t665: R<1> = R([vbicq_u32(t616[0], t629[0])]);
						if any(&t665) {
							let t666 = eq64(x60, x17);
							let t667: R<1> = R([vandq_u32(t665[0], t666[0])]);
							if any(&t667) {
								let t668: R<1> = R([vmvnq_u32(x65[0])]);
								let t669: R<1> = R([vandq_u32(t668[0], x67[0])]);
								let t670: R<1> = R([vandq_u32(t667[0], t669[0])]);
								{
									res = R([vbslq_u32(t670[0], t148[0], res[0])]);
									live = R([vbicq_u32(live[0], t670[0])]);
								}
								let t671: R<1> = R([vbicq_u32(vandq_u32(t667[0], live[0]), t470[0])]);
								if any(&t671) {
									let mut t672 = Z1;
									let t673: R<1> = R([vandq_u32(t671[0], x65[0])]);
									let t674: R<1> = R([vbicq_u32(t671[0], x65[0])]);
									{
										t672 = R([vbslq_u32(t673[0], t127[0], t672[0])]);
									}
									{
										t672 = R([vbslq_u32(t674[0], t148[0], t672[0])]);
									}
									x73 = R([vbslq_u32(t671[0], t672[0], x73[0])]);
									let t675: R<1> = R([vceqq_u32(x72[0], t89[0])]);
									let mut t676 = Z1;
									let t677: R<1> = R([vandq_u32(t671[0], t675[0])]);
									let t678: R<1> = R([vbicq_u32(t671[0], t675[0])]);
									{
										let t679 = splat(255u32);
										t676 = R([vbslq_u32(t677[0], t679[0], t676[0])]);
									}
									{
										t676 = R([vbslq_u32(t678[0], x72[0], t676[0])]);
									}
									x74 = R([vbslq_u32(t671[0], t676[0], x74[0])]);
									x75 = R([vbslq_u32(t671[0], t127[0], x75[0])]);
								}
							}
							let t680: R<1> = R([vbicq_u32(t665[0], t666[0])]);
							if any(&t680) {
								let t681: R<1> = R([vmvnq_u32(x12[0])]);
								let t682: R<1> = R([vandq_u32(x68[0], t681[0])]);
								let t683: R<1> = R([vmvnq_u32(x28[0])]);
								let t684: R<1> = R([vandq_u32(t682[0], t683[0])]);
								let t685: R<1> = R([vorrq_u32(x67[0], t684[0])]);
								let t686: R<1> = R([vbicq_u32(t680[0], t685[0])]);
								let mut t687: R<1> = t685;
								if any(&t686) {
									let t688: R<1> = R([vmvnq_u32(x12[0])]);
									let t689: R<1> = R([vandq_u32(t686[0], t688[0])]);
									let mut t690: R<1> = t688;
									if any(&t689) {
										let t691 = eq64(x61, x13);
										let t692: R<1> = R([vbicq_u32(t689[0], t691[0])]);
										let mut t693: R<1> = t691;
										if any(&t692) {
											let t694 = i754acf1eb9c44677(l, lid0, t692, x0, x61);
											t693 = R([vbslq_u32(t692[0], t694[0], t693[0])]);
										}
										t690 = R([vbslq_u32(t689[0], t693[0], t690[0])]);
									}
									t687 = R([vbslq_u32(t686[0], t690[0], t687[0])]);
								}
								x78 = t687;
								let t695: R<1> = R([vandq_u32(x78[0], x35[0])]);
								let t696: R<1> = R([vorrq_u32(x65[0], t695[0])]);
								let mut t697 = Z1;
								let t698: R<1> = R([vandq_u32(t680[0], t696[0])]);
								let t699: R<1> = R([vbicq_u32(t680[0], t696[0])]);
								{
									t697 = R([vbslq_u32(t698[0], t127[0], t697[0])]);
								}
								{
									let mut t700 = Z1;
									let t701: R<1> = R([vandq_u32(t699[0], x78[0])]);
									let t702: R<1> = R([vbicq_u32(t699[0], x78[0])]);
									{
										t700 = R([vbslq_u32(t701[0], t132[0], t700[0])]);
									}
									{
										t700 = R([vbslq_u32(t702[0], t146[0], t700[0])]);
									}
									t697 = R([vbslq_u32(t699[0], t700[0], t697[0])]);
								}
								x73 = R([vbslq_u32(t680[0], t697[0], x73[0])]);
								let t703: R<1> = R([vceqq_u32(x72[0], t89[0])]);
								let mut t704 = Z1;
								let t705: R<1> = R([vandq_u32(t680[0], t703[0])]);
								let t706: R<1> = R([vbicq_u32(t680[0], t703[0])]);
								{
									let t707 = splat(255u32);
									t704 = R([vbslq_u32(t705[0], t707[0], t704[0])]);
								}
								{
									t704 = R([vbslq_u32(t706[0], x72[0], t704[0])]);
								}
								x74 = R([vbslq_u32(t680[0], t704[0], x74[0])]);
							}
						}
						let t708: R<1> = R([vbicq_u32(vandq_u32(t616[0], live[0]), t470[0])]);
						if any(&t708) {
							x79 = t89;
							x80 = splat(255u32);
							let t709: R<1> = R([vceqq_u32(x73[0], t127[0])]);
							let t710: R<1> = R([vceqq_u32(x73[0], t132[0])]);
							let t711: R<1> = R([vorrq_u32(t709[0], t710[0])]);
							let t712: R<1> = R([vandq_u32(t708[0], t711[0])]);
							if any(&t712) {
								let t713: R<1> = R([vceqq_u32(x72[0], t89[0])]);
								let mut t714 = Z1;
								let t715: R<1> = R([vandq_u32(t712[0], t713[0])]);
								let t716: R<1> = R([vbicq_u32(t712[0], t713[0])]);
								{
									t714 = R([vbslq_u32(t715[0], t89[0], t714[0])]);
								}
								if any(&t716) {
									let t717: R<1>;
									let t718 = bits(&t716);
									if t718.count_ones() <= 2 {
										let t719 = core::mem::transmute::<R<1>, [u32; 8]>(x72);
										let mut t720 = [0u32; 8];
										let mut t721 = t718;
										while t721 != 0 {
											let j = t721.trailing_zeros() as usize;
											t721 &= t721 - 1;
											let t722 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t719[j]);
											t720[j] = t722;
										}
										t717 = core::mem::transmute::<[u32; 8], R<1>>(t720);
									} else {
										t717 = i353605ab1b6da8e1(l, lid0, t716, x72);
									}
									t714 = R([vbslq_u32(t716[0], t717[0], t714[0])]);
								}
								x81 = t714;
								x82 = t89;
								let t723: R<1> = R([vcneq_u32(x81[0], t89[0])]);
								let t724: R<1> = R([vandq_u32(t712[0], t723[0])]);
								if any(&t724) {
									let t725 = splat64(x1 as usize as u64);
									let t726 = x8.as_mut_ptr() as *const u8;
									let t727 = i32816739e65cf974(l, lid0, t724, x0, t725, t726, 0u32, x57, x81, &mut x83);
									let t728: R<1> = R([vceqq_u32(t727[0], t127[0])]);
									let t729: R<1> = R([vandq_u32(t724[0], t728[0])]);
									if any(&t729) {
										let t730: R<1>;
										let t731 = bits(&t729);
										if t731.count_ones() <= 2 {
											let t732 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
											let t733 = core::mem::transmute::<R<1>, [u32; 8]>(x33);
											let t734 = core::mem::transmute::<R<2>, [u32; 16]>(x83);
											let mut t735 = [0u32; 8];
											let mut t736 = t731;
											while t736 != 0 {
												let j = t736.trailing_zeros() as usize;
												t736 &= t736 - 1;
												let t737 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t732[j], t733[j], ((t734[8 + j] as u64) << 32 | t734[j] as u64) as i64);
												t735[j] = t737;
											}
											t730 = core::mem::transmute::<[u32; 8], R<1>>(t735);
										} else {
											t730 = i942dc814623c258a(l, lid0, t729, x1, x4, x33, x83);
										}
										x84 = t730;
										let t738: R<1> = R([vcneq_u32(x84[0], t89[0])]);
										let t739: R<1> = R([vandq_u32(t729[0], t738[0])]);
										if any(&t739) {
											let t740: R<1> = R([vaddq_u32(x84[0], t127[0])]);
											let t741: R<1> = R([vmulq_u32(t148[0], t740[0])]);
											let t742: R<1> = R([vaddq_u32(x4[0], t741[0])]);
											let t743 = ix_on(t739, t742);
											x85 = ld_u32(x1 as *const u8, t743, 1);
											let t744: R<1>;
											let t745 = bits(&t739);
											if t745.count_ones() <= 2 {
												let t746 = core::mem::transmute::<R<1>, [u32; 8]>(x85);
												let mut t747 = [0u32; 8];
												let mut t748 = t745;
												while t748 != 0 {
													let j = t748.trailing_zeros() as usize;
													t748 &= t748 - 1;
													let t749 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t746[j]);
													t747[j] = t749;
												}
												t744 = core::mem::transmute::<[u32; 8], R<1>>(t747);
											} else {
												t744 = i417e6678c131dda1(l, lid0, t739, x85);
											}
											let t750 = splat(6u32);
											let t751: R<1> = R([vcltq_u32(t744[0], t750[0])]);
											let t752: R<1> = R([vandq_u32(t739[0], t751[0])]);
											let mut t753: R<1> = t751;
											if any(&t752) {
												let t754: R<1>;
												let t755 = bits(&t752);
												if t755.count_ones() <= 2 {
													let t756 = core::mem::transmute::<R<1>, [u32; 8]>(x85);
													let mut t757 = [0u32; 8];
													let mut t758 = t755;
													while t758 != 0 {
														let j = t758.trailing_zeros() as usize;
														t758 &= t758 - 1;
														let t759 = iacc2235152d60125(l, lid0, splat(u32::MAX), t756[j]);
														t757[j] = t759;
													}
													t754 = core::mem::transmute::<[u32; 8], R<1>>(t757);
												} else {
													t754 = i8befe95a94bef25a(l, lid0, t752, x85);
												}
												let t760: R<1>;
												let t761 = bits(&t752);
												if t761.count_ones() <= 2 {
													let t762 = core::mem::transmute::<R<1>, [u32; 8]>(x85);
													let mut t763 = [0u32; 8];
													let mut t764 = t761;
													while t764 != 0 {
														let j = t764.trailing_zeros() as usize;
														t764 &= t764 - 1;
														let t765 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t762[j]);
														t763[j] = t765;
													}
													t760 = core::mem::transmute::<[u32; 8], R<1>>(t763);
												} else {
													t760 = i417e6678c131dda1(l, lid0, t752, x85);
												}
												let t766: R<1>;
												let t767 = bits(&t752);
												if t767.count_ones() <= 2 {
													let t768 = core::mem::transmute::<R<1>, [u32; 8]>(t760);
													let mut t769 = [0u32; 8];
													let mut t770 = t767;
													while t770 != 0 {
														let j = t770.trailing_zeros() as usize;
														t770 &= t770 - 1;
														let t771 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t768[j]);
														t769[j] = t771;
													}
													t766 = core::mem::transmute::<[u32; 8], R<1>>(t769);
												} else {
													t766 = i353605ab1b6da8e1(l, lid0, t752, t760);
												}
												let t772: R<1> = R([vceqq_u32(t754[0], t766[0])]);
												t753 = R([vbslq_u32(t752[0], t772[0], t753[0])]);
											}
											let t773: R<1> = R([vandq_u32(t739[0], t753[0])]);
											{
												x82 = R([vbslq_u32(t773[0], x85[0], x82[0])]);
											}
										}
									}
								}
								let t774: R<1> = R([vcneq_u32(x82[0], t89[0])]);
								let t775: R<1> = R([vandq_u32(t712[0], t774[0])]);
								{
									let t776: R<1>;
									let t777 = bits(&t775);
									if t777.count_ones() <= 2 {
										let t778 = core::mem::transmute::<R<1>, [u32; 8]>(x82);
										let mut t779 = [0u32; 8];
										let mut t780 = t777;
										while t780 != 0 {
											let j = t780.trailing_zeros() as usize;
											t780 &= t780 - 1;
											let t781 = i7e6f951f51af87ab(l, lid0, splat(u32::MAX), t778[j]);
											t779[j] = t781;
										}
										t776 = core::mem::transmute::<[u32; 8], R<1>>(t779);
									} else {
										t776 = iede3aa064b7dd162(l, lid0, t775, x82);
									}
									x80 = R([vbslq_u32(t775[0], t776[0], x80[0])]);
								}
								let t782: R<1> = R([vbicq_u32(t712[0], t774[0])]);
								{
									let t783 = splat(6u32);
									let t784: R<1> = R([vceqq_u32(x72[0], t783[0])]);
									let t785: R<1> = R([vandq_u32(x12[0], t784[0])]);
									let t786: R<1> = R([vmvnq_u32(t785[0])]);
									let t787: R<1> = R([vorrq_u32(t786[0], x65[0])]);
									let t788: R<1> = R([vandq_u32(t782[0], t787[0])]);
									{
										x79 = R([vbslq_u32(t788[0], x34[0], x79[0])]);
										x80 = R([vbslq_u32(t788[0], x34[0], x80[0])]);
										let t789 = x34;
										x34 = R([vsubq_u32(x34[0], t788[0])]);
									}
								}
							}
							let t790 = splat64(x1 as usize as u64);
							x86 = ie8cd3526ec4f212f(l, lid0, t708, x0, t790, x8.as_mut_ptr() as *const u8, 0u32, x57);
							let t791: R<1> = R([vceqq_u32(x86[0], t89[0])]);
							let mut t792 = Z1;
							let t793: R<1> = R([vandq_u32(t708[0], t791[0])]);
							let t794: R<1> = R([vbicq_u32(t708[0], t791[0])]);
							{
								t792 = R([vbslq_u32(t793[0], t90[0], t792[0])]);
							}
							if any(&t794) {
								let t795: R<1>;
								let t796 = bits(&t794);
								if t796.count_ones() <= 2 {
									let t797 = core::mem::transmute::<R<1>, [u32; 8]>(x86);
									let mut t798 = [0u32; 8];
									let mut t799 = t796;
									while t799 != 0 {
										let j = t799.trailing_zeros() as usize;
										t799 &= t799 - 1;
										let t800 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t797[j], 12u32);
										t798[j] = t800;
									}
									t795 = core::mem::transmute::<[u32; 8], R<1>>(t798);
								} else {
									let t801 = splat64(x1 as usize as u64);
									t795 = ie9dee7158312ecf0(l, lid0, t794, t801, x86, 12u32);
								}
								t792 = R([vbslq_u32(t794[0], t795[0], t792[0])]);
							}
							x87 = t792;
							let t802 = splat64(x1 as usize as u64);
							x88 = i8b77244ceb7879f3(l, lid0, t708, x0, t802, x8.as_mut_ptr() as *const u8, 0u32, x57);
							let t803: R<1> = R([vmulq_u32(t148[0], x33[0])]);
							let t804: R<1> = R([vaddq_u32(x4[0], t803[0])]);
							let t805 = words1(t804);
							stj_u32(t708, x73, |j| (x1 as *mut u8).add(t805[j] as usize * 1));
							let t806: R<1> = R([x61[0]]);
							let t807: R<1> = R([vaddq_u32(x33[0], t127[0])]);
							let t808: R<1> = R([vmulq_u32(t148[0], t807[0])]);
							let t809: R<1> = R([vaddq_u32(x4[0], t808[0])]);
							let t810 = words1(t809);
							stj_u32(t708, t806, |j| (x1 as *mut u8).add(t810[j] as usize * 1));
							let t811: R<1> = R([vaddq_u32(x33[0], t132[0])]);
							let t812: R<1> = R([vmulq_u32(t148[0], t811[0])]);
							let t813: R<1> = R([vaddq_u32(x4[0], t812[0])]);
							let t814 = words1(t813);
							stj_u32(t708, x62, |j| (x1 as *mut u8).add(t814[j] as usize * 1));
							let t815: R<1> = R([x58[0]]);
							let t816: R<1> = R([vaddq_u32(x33[0], t148[0])]);
							let t817: R<1> = R([vmulq_u32(t148[0], t816[0])]);
							let t818: R<1> = R([vaddq_u32(x4[0], t817[0])]);
							let t819 = words1(t818);
							stj_u32(t708, t815, |j| (x1 as *mut u8).add(t819[j] as usize * 1));
							let t820: R<1> = R([x59[0]]);
							let t821 = splat(5u32);
							let t822: R<1> = R([vaddq_u32(x33[0], t821[0])]);
							let t823: R<1> = R([vmulq_u32(t148[0], t822[0])]);
							let t824: R<1> = R([vaddq_u32(x4[0], t823[0])]);
							let t825 = words1(t824);
							stj_u32(t708, t820, |j| (x1 as *mut u8).add(t825[j] as usize * 1));
							let t826 = splat(6u32);
							let t827: R<1> = R([vaddq_u32(x33[0], t826[0])]);
							let t828: R<1> = R([vmulq_u32(t148[0], t827[0])]);
							let t829: R<1> = R([vaddq_u32(x4[0], t828[0])]);
							let t830 = words1(t829);
							stj_u32(t708, x79, |j| (x1 as *mut u8).add(t830[j] as usize * 1));
							x89 = t90;
							x90 = 0u32;
							let mut t831 = t708;
							loop {
								let t832 = splat(x90);
								let t833: R<1> = R([vcltq_u32(t832[0], x62[0])]);
								t831 = R([vandq_u32(t831[0], t833[0])]);
								if !any(&t831) { break; }
								let t834 = splat64(x1 as usize as u64);
								let t835 = splat(x90);
								let t836 = x8.as_mut_ptr() as *const u8;
								x92 = i32816739e65cf974(l, lid0, t831, x0, t834, t836, 0u32, x57, t835, &mut x91);
								x93 = t90;
								let t837: R<1> = R([vaddq_u32(x33[0], t164[0])]);
								let t838 = splat(4u32.wrapping_mul(x90));
								x94 = R([vaddq_u32(t837[0], t838[0])]);
								let t839: R<1> = R([vmulq_u32(t148[0], x94[0])]);
								let t840: R<1> = R([vaddq_u32(x4[0], t839[0])]);
								let t841 = words1(t840);
								stj_u32(t831, t90, |j| (x1 as *mut u8).add(t841[j] as usize * 1));
								let t842: R<1> = R([vceqq_u32(x92[0], t127[0])]);
								let t843: R<1> = R([vandq_u32(t831[0], t842[0])]);
								if any(&t843) {
									let t844: R<1>;
									let t845 = bits(&t843);
									if t845.count_ones() <= 2 {
										let t846 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
										let t847 = core::mem::transmute::<R<1>, [u32; 8]>(x94);
										let t848 = core::mem::transmute::<R<2>, [u32; 16]>(x91);
										let mut t849 = [0u32; 8];
										let mut t850 = t845;
										while t850 != 0 {
											let j = t850.trailing_zeros() as usize;
											t850 &= t850 - 1;
											let t851 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t846[j], t847[j], ((t848[8 + j] as u64) << 32 | t848[j] as u64) as i64);
											t849[j] = t851;
										}
										t844 = core::mem::transmute::<[u32; 8], R<1>>(t849);
									} else {
										t844 = i942dc814623c258a(l, lid0, t843, x1, x4, x94, x91);
									}
									x95 = t844;
									let t852: R<1> = R([vcneq_u32(x95[0], t89[0])]);
									let t853: R<1> = R([vcgeq_u32(x95[0], x33[0])]);
									let t854: R<1> = R([vandq_u32(t852[0], t853[0])]);
									let t855: R<1> = R([vandq_u32(t843[0], t854[0])]);
									if any(&t855) {
										x92 = R([vbslq_u32(t855[0], t146[0], x92[0])]);
										let t856: R<1> = R([vaddq_u32(x95[0], t127[0])]);
										let t857: R<1> = R([vmulq_u32(t148[0], t856[0])]);
										let t858: R<1> = R([vaddq_u32(x4[0], t857[0])]);
										let t859 = ix_on(t855, t858);
										let t860 = ld_u32(x1 as *const u8, t859, 1);
										x93 = R([vbslq_u32(t855[0], t860[0], x93[0])]);
									}
									let t861: R<1> = R([vbicq_u32(t843[0], t854[0])]);
									if any(&t861) {
										let t862: R<1> = R([vcneq_u32(x95[0], t89[0])]);
										let t863: R<1> = R([vandq_u32(t861[0], t862[0])]);
										if any(&t863) {
											x92 = R([vbslq_u32(t863[0], t132[0], x92[0])]);
											let t864: R<1> = R([vaddq_u32(x95[0], t127[0])]);
											let t865: R<1> = R([vmulq_u32(t148[0], t864[0])]);
											let t866: R<1> = R([vaddq_u32(x4[0], t865[0])]);
											let t867 = ix_on(t863, t866);
											let t868 = ld_u32(x1 as *const u8, t867, 1);
											x93 = R([vbslq_u32(t863[0], t868[0], x93[0])]);
										}
										let t869: R<1> = R([vbicq_u32(t861[0], t862[0])]);
										{
											let t870: R<1> = R([vcneq_u32(x72[0], t89[0])]);
											let t871: R<1> = R([vandq_u32(x12[0], t870[0])]);
											let t872 = splat(if x90 == 0u32 { u32::MAX } else { 0 });
											let t873: R<1> = R([vandq_u32(t871[0], t872[0])]);
											let t874: R<1> = R([vandq_u32(t869[0], t873[0])]);
											{
												let t875: R<1>;
												let t876 = bits(&t874);
												if t876.count_ones() <= 2 {
													let mut t877 = [0u32; 8];
													let mut t878 = t876;
													while t878 != 0 {
														let j = t878.trailing_zeros() as usize;
														t878 &= t878 - 1;
														let t879 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
														t877[j] = t879;
													}
													t875 = core::mem::transmute::<[u32; 8], R<1>>(t877);
												} else {
													let t880 = ia74b283322bfa4b0(l, lid0, t874, 255u32, 255u32, 0u32);
													t875 = splat(t880);
												}
												x93 = R([vbslq_u32(t874[0], t875[0], x93[0])]);
											}
											let t881: R<1> = R([vbicq_u32(t869[0], t873[0])]);
											{
												let t882: R<1> = R([vceqq_u32(x72[0], t89[0])]);
												let t883: R<1> = R([vandq_u32(t882[0], x20[0])]);
												let t884 = eq64(x91, x19);
												let t885: R<1> = R([vandq_u32(t883[0], t884[0])]);
												let t886: R<1> = R([vandq_u32(t881[0], t885[0])]);
												{
													x92 = R([vbslq_u32(t886[0], t132[0], x92[0])]);
													let t887: R<1>;
													let t888 = bits(&t886);
													if t888.count_ones() <= 2 {
														let mut t889 = [0u32; 8];
														let mut t890 = t888;
														while t890 != 0 {
															let j = t890.trailing_zeros() as usize;
															t890 &= t890 - 1;
															let t891 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
															t889[j] = t891;
														}
														t887 = core::mem::transmute::<[u32; 8], R<1>>(t889);
													} else {
														let t892 = ia74b283322bfa4b0(l, lid0, t886, 255u32, 255u32, 0u32);
														t887 = splat(t892);
													}
													x93 = R([vbslq_u32(t886[0], t887[0], x93[0])]);
												}
												let t893: R<1> = R([vbicq_u32(t881[0], t885[0])]);
												{
													let t894: R<1> = R([vceqq_u32(x72[0], t89[0])]);
													let mut t895 = Z1;
													let t896: R<1> = R([vandq_u32(t893[0], t894[0])]);
													let t897: R<1> = R([vbicq_u32(t893[0], t894[0])]);
													{
														let t898 = splat(254u32);
														t895 = R([vbslq_u32(t896[0], t898[0], t895[0])]);
													}
													{
														t895 = R([vbslq_u32(t897[0], x72[0], t895[0])]);
													}
													let t899: R<1>;
													let t900 = bits(&t893);
													if t900.count_ones() <= 2 {
														let t901 = core::mem::transmute::<R<1>, [u32; 8]>(x80);
														let t902 = core::mem::transmute::<R<1>, [u32; 8]>(t895);
														let mut t903 = [0u32; 8];
														let mut t904 = t900;
														while t904 != 0 {
															let j = t904.trailing_zeros() as usize;
															t904 &= t904 - 1;
															let t905 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), t901[j], t902[j], x90);
															t903[j] = t905;
														}
														t899 = core::mem::transmute::<[u32; 8], R<1>>(t903);
													} else {
														t899 = i0ccbb6aa19eaf48c(l, lid0, t893, x80, t895, x90);
													}
													x93 = R([vbslq_u32(t893[0], t899[0], x93[0])]);
												}
											}
										}
									}
								}
								let t906: R<1> = R([vceqq_u32(x92[0], t132[0])]);
								let t907: R<1> = R([vceqq_u32(x92[0], t148[0])]);
								let t908: R<1> = R([vorrq_u32(t906[0], t907[0])]);
								let t909: R<1> = R([vceqq_u32(x92[0], t821[0])]);
								let t910: R<1> = R([vorrq_u32(t908[0], t909[0])]);
								let t911: R<1> = R([vandq_u32(t831[0], t910[0])]);
								{
									let t912 = splat(1u32.wrapping_shl(x90 as u32));
									let t913: R<1> = R([vorrq_u32(x89[0], t912[0])]);
									x89 = R([vbslq_u32(t911[0], t913[0], x89[0])]);
								}
								let t914: R<1> = R([vmulq_u32(t148[0], x94[0])]);
								let t915: R<1> = R([vaddq_u32(x4[0], t914[0])]);
								let t916 = words1(t915);
								stj_u32(t831, x92, |j| (x1 as *mut u8).add(t916[j] as usize * 1));
								let t917: R<1> = R([vaddq_u32(x94[0], t127[0])]);
								let t918: R<1> = R([vmulq_u32(t148[0], t917[0])]);
								let t919: R<1> = R([vaddq_u32(x4[0], t918[0])]);
								let t920 = words1(t919);
								stj_u32(t831, x93, |j| (x1 as *mut u8).add(t920[j] as usize * 1));
								let t921: R<1> = R([x91[0]]);
								let t922: R<1> = R([vaddq_u32(x94[0], t132[0])]);
								let t923: R<1> = R([vmulq_u32(t148[0], t922[0])]);
								let t924: R<1> = R([vaddq_u32(x4[0], t923[0])]);
								let t925 = words1(t924);
								stj_u32(t831, t921, |j| (x1 as *mut u8).add(t925[j] as usize * 1));
								let t926 = shr64(x91, 32u64 as u32);
								let t927: R<1> = R([t926[0]]);
								let t928: R<1> = R([vaddq_u32(x94[0], t146[0])]);
								let t929: R<1> = R([vmulq_u32(t148[0], t928[0])]);
								let t930: R<1> = R([vaddq_u32(x4[0], t929[0])]);
								let t931 = words1(t930);
								stj_u32(t831, t927, |j| (x1 as *mut u8).add(t931[j] as usize * 1));
								let t932: R<1> = R([vandq_u32(t831[0], live[0])]);
								let t933 = x90;
								x90 = x90.wrapping_add(1u32);
							}
							let t934: R<1> = R([vshlq_u32(t127[0], vreinterpretq_s32_u32(vandq_u32(x87[0], vdupq_n_u32(31))))]);
							x96 = R([vsubq_u32(t934[0], t127[0])]);
							let t935: R<1> = R([vshlq_u32(x66[0], vdupq_n_s32((8u32 & 31) as i32))]);
							let t936: R<1> = R([vorrq_u32(x74[0], t935[0])]);
							let t937: R<1> = R([vshlq_u32(x75[0], vdupq_n_s32((16u32 & 31) as i32))]);
							let t938: R<1> = R([vorrq_u32(t936[0], t937[0])]);
							let t939: R<1> = R([vandq_u32(x89[0], x96[0])]);
							let t940: R<1> = R([vceqq_u32(t939[0], x96[0])]);
							let t941: R<1> = R([vceqq_u32(x66[0], t132[0])]);
							let t942: R<1> = R([vorrq_u32(t940[0], t941[0])]);
							let t943: R<1> = R([vandq_u32(x88[0], t942[0])]);
							let mut t944 = Z1;
							let t945: R<1> = R([vandq_u32(t708[0], t943[0])]);
							let t946: R<1> = R([vbicq_u32(t708[0], t943[0])]);
							{
								let t947 = splat(536870912u32);
								t944 = R([vbslq_u32(t945[0], t947[0], t944[0])]);
							}
							{
								t944 = R([vbslq_u32(t946[0], t90[0], t944[0])]);
							}
							let t948: R<1> = R([vorrq_u32(t938[0], t944[0])]);
							let t949: R<1> = R([vaddq_u32(x33[0], t146[0])]);
							let t950: R<1> = R([vmulq_u32(t148[0], t949[0])]);
							let t951: R<1> = R([vaddq_u32(x4[0], t950[0])]);
							let t952 = words1(t951);
							stj_u32(t708, t948, |j| (x1 as *mut u8).add(t952[j] as usize * 1));
							let t953 = splat(7u32);
							let t954: R<1> = R([vaddq_u32(x33[0], t953[0])]);
							let t955: R<1> = R([vmulq_u32(t148[0], t954[0])]);
							let t956: R<1> = R([vaddq_u32(x4[0], t955[0])]);
							let t957 = words1(t956);
							stj_u32(t708, x89, |j| (x1 as *mut u8).add(t957[j] as usize * 1));
							let t958: R<1> = R([vmulq_u32(t148[0], x62[0])]);
							let t959: R<1> = R([vaddq_u32(t164[0], t958[0])]);
							let t960: R<1> = R([vaddq_u32(x33[0], t959[0])]);
							x33 = R([vbslq_u32(t708[0], t960[0], x33[0])]);
							let t961 = ne64(x60, x16);
							let t962: R<1> = R([vandq_u32(t708[0], t961[0])]);
							{
								let t963 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								x35 = R([vbslq_u32(t962[0], t963[0], x35[0])]);
							}
						}
					}
				}
				let t964: R<1> = R([vandq_u32(t467[0], live[0])]);
				let t965 = x48;
				x48 = x48.wrapping_add(1u32);
				t467 = R([vandq_u32(t467[0], live[0])]);
			}
			if any(&live) {
				let t966: R<1> = R([vandq_u32(live[0], x28[0])]);
				if any(&t966) {
					let t967: R<1> = R([vmulq_u32(t148[0], x33[0])]);
					let t968: R<1> = R([vaddq_u32(x4[0], t967[0])]);
					let t969 = words1(t968);
					stj_u32(t966, t164, |j| (x1 as *mut u8).add(t969[j] as usize * 1));
					let t970: R<1> = R([x13[0]]);
					let t971: R<1> = R([vaddq_u32(x33[0], t127[0])]);
					let t972: R<1> = R([vmulq_u32(t148[0], t971[0])]);
					let t973: R<1> = R([vaddq_u32(x4[0], t972[0])]);
					let t974 = words1(t973);
					stj_u32(t966, t970, |j| (x1 as *mut u8).add(t974[j] as usize * 1));
					let t975: R<1> = R([vaddq_u32(x33[0], t132[0])]);
					let t976: R<1> = R([vmulq_u32(t148[0], t975[0])]);
					let t977: R<1> = R([vaddq_u32(x4[0], t976[0])]);
					let t978 = words1(t977);
					stj_u32(t966, t90, |j| (x1 as *mut u8).add(t978[j] as usize * 1));
					let t979: R<1> = R([vaddq_u32(x33[0], t146[0])]);
					let t980: R<1> = R([vmulq_u32(t148[0], t979[0])]);
					let t981: R<1> = R([vaddq_u32(x4[0], t980[0])]);
					let t982 = splat(255u32);
					let t983 = words1(t981);
					stj_u32(t966, t982, |j| (x1 as *mut u8).add(t983[j] as usize * 1));
					let t984: R<1> = R([vaddq_u32(x33[0], t148[0])]);
					let t985: R<1> = R([vmulq_u32(t148[0], t984[0])]);
					let t986: R<1> = R([vaddq_u32(x4[0], t985[0])]);
					let t987 = words1(t986);
					stj_u32(t966, t89, |j| (x1 as *mut u8).add(t987[j] as usize * 1));
					let t988 = splat(5u32);
					let t989: R<1> = R([vaddq_u32(x33[0], t988[0])]);
					let t990: R<1> = R([vmulq_u32(t148[0], t989[0])]);
					let t991: R<1> = R([vaddq_u32(x4[0], t990[0])]);
					let t992 = words1(t991);
					stj_u32(t966, t89, |j| (x1 as *mut u8).add(t992[j] as usize * 1));
					let t993 = splat(6u32);
					let t994: R<1> = R([vaddq_u32(x33[0], t993[0])]);
					let t995: R<1> = R([vmulq_u32(t148[0], t994[0])]);
					let t996: R<1> = R([vaddq_u32(x4[0], t995[0])]);
					let t997 = words1(t996);
					stj_u32(t966, t89, |j| (x1 as *mut u8).add(t997[j] as usize * 1));
					let t998 = splat(7u32);
					let t999: R<1> = R([vaddq_u32(x33[0], t998[0])]);
					let t1000: R<1> = R([vmulq_u32(t148[0], t999[0])]);
					let t1001: R<1> = R([vaddq_u32(x4[0], t1000[0])]);
					let t1002 = words1(t1001);
					stj_u32(t966, t90, |j| (x1 as *mut u8).add(t1002[j] as usize * 1));
					let t1003: R<1> = R([vaddq_u32(x4[0], t210[0])]);
					let t1004 = words1(t1003);
					stj_u32(t966, x34, |j| (x1 as *mut u8).add(t1004[j] as usize * 1));
					res = R([vbslq_u32(t966[0], t90[0], res[0])]);
					live = R([vbicq_u32(live[0], t966[0])]);
				}
				if any(&live) {
					let t1005: R<1> = R([vmulq_u32(t148[0], x33[0])]);
					let t1006: R<1> = R([vaddq_u32(x4[0], t1005[0])]);
					let t1007 = splat(6u32);
					let t1008 = words1(t1006);
					stj_u32(live, t1007, |j| (x1 as *mut u8).add(t1008[j] as usize * 1));
					let t1009: R<1> = R([x13[0]]);
					let t1010: R<1> = R([vaddq_u32(x33[0], t127[0])]);
					let t1011: R<1> = R([vmulq_u32(t148[0], t1010[0])]);
					let t1012: R<1> = R([vaddq_u32(x4[0], t1011[0])]);
					let t1013 = words1(t1012);
					stj_u32(live, t1009, |j| (x1 as *mut u8).add(t1013[j] as usize * 1));
					let t1014: R<1> = R([vaddq_u32(x33[0], t132[0])]);
					let t1015: R<1> = R([vmulq_u32(t148[0], t1014[0])]);
					let t1016: R<1> = R([vaddq_u32(x4[0], t1015[0])]);
					let t1017 = words1(t1016);
					stj_u32(live, x14, |j| (x1 as *mut u8).add(t1017[j] as usize * 1));
					let t1018 = splat(255u32);
					let t1019: R<1> = R([vorrq_u32(t1018[0], x15[0])]);
					let t1020: R<1> = R([vaddq_u32(x33[0], t146[0])]);
					let t1021: R<1> = R([vmulq_u32(t148[0], t1020[0])]);
					let t1022: R<1> = R([vaddq_u32(x4[0], t1021[0])]);
					let t1023 = words1(t1022);
					stj_u32(live, t1019, |j| (x1 as *mut u8).add(t1023[j] as usize * 1));
					let t1024: R<1> = R([vaddq_u32(x33[0], t148[0])]);
					let t1025: R<1> = R([vmulq_u32(t148[0], t1024[0])]);
					let t1026: R<1> = R([vaddq_u32(x4[0], t1025[0])]);
					let t1027 = words1(t1026);
					stj_u32(live, t89, |j| (x1 as *mut u8).add(t1027[j] as usize * 1));
					let t1028 = splat(5u32);
					let t1029: R<1> = R([vaddq_u32(x33[0], t1028[0])]);
					let t1030: R<1> = R([vmulq_u32(t148[0], t1029[0])]);
					let t1031: R<1> = R([vaddq_u32(x4[0], t1030[0])]);
					let t1032 = words1(t1031);
					stj_u32(live, t89, |j| (x1 as *mut u8).add(t1032[j] as usize * 1));
					let t1033: R<1> = R([vaddq_u32(x33[0], t1007[0])]);
					let t1034: R<1> = R([vmulq_u32(t148[0], t1033[0])]);
					let t1035: R<1> = R([vaddq_u32(x4[0], t1034[0])]);
					let t1036 = words1(t1035);
					stj_u32(live, t89, |j| (x1 as *mut u8).add(t1036[j] as usize * 1));
					x97 = R([vbslq_u32(live[0], t90[0], x97[0])]);
					x98 = 0u32;
					let mut t1037 = live;
					loop {
						let t1038 = splat(x98);
						let t1039: R<1> = R([vcltq_u32(t1038[0], x14[0])]);
						t1037 = R([vandq_u32(t1037[0], t1039[0])]);
						if !any(&t1037) { break; }
						let t1040 = x8.as_mut_ptr() as *const u8;
						x100 = i6e23c816121d50bf(l, lid0, t1037, x0, x1, t1040, 0u32, x98, &mut x99);
						x101 = t90;
						let t1041: R<1> = R([vaddq_u32(x33[0], t164[0])]);
						let t1042 = splat(4u32.wrapping_mul(x98));
						x102 = R([vaddq_u32(t1041[0], t1042[0])]);
						let t1043: R<1> = R([vceqq_u32(x100[0], t127[0])]);
						let t1044: R<1> = R([vandq_u32(t1037[0], t1043[0])]);
						if any(&t1044) {
							let t1045: R<1>;
							let t1046 = bits(&t1044);
							if t1046.count_ones() <= 2 {
								let t1047 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
								let t1048 = core::mem::transmute::<R<1>, [u32; 8]>(x33);
								let t1049 = core::mem::transmute::<R<2>, [u32; 16]>(x99);
								let mut t1050 = [0u32; 8];
								let mut t1051 = t1046;
								while t1051 != 0 {
									let j = t1051.trailing_zeros() as usize;
									t1051 &= t1051 - 1;
									let t1052 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t1047[j], t1048[j], ((t1049[8 + j] as u64) << 32 | t1049[j] as u64) as i64);
									t1050[j] = t1052;
								}
								t1045 = core::mem::transmute::<[u32; 8], R<1>>(t1050);
							} else {
								t1045 = i942dc814623c258a(l, lid0, t1044, x1, x4, x33, x99);
							}
							x103 = t1045;
							let t1053: R<1> = R([vceqq_u32(x103[0], t89[0])]);
							let t1054 = eq64(x99, x19);
							let t1055: R<1> = R([vandq_u32(x20[0], t1054[0])]);
							let t1056: R<1> = R([vmvnq_u32(t1055[0])]);
							let t1057: R<1> = R([vandq_u32(t1053[0], t1056[0])]);
							let t1058: R<1> = R([vandq_u32(t1044[0], t1057[0])]);
							{
								res = R([vbslq_u32(t1058[0], t1007[0], res[0])]);
								live = R([vbicq_u32(live[0], t1058[0])]);
							}
							let t1059: R<1> = R([vandq_u32(t1044[0], live[0])]);
							if any(&t1059) {
								x100 = R([vbslq_u32(t1059[0], t132[0], x100[0])]);
								let t1060: R<1> = R([vcneq_u32(x103[0], t89[0])]);
								let mut t1061 = Z1;
								let t1062: R<1> = R([vandq_u32(t1059[0], t1060[0])]);
								let t1063: R<1> = R([vbicq_u32(t1059[0], t1060[0])]);
								if any(&t1062) {
									let t1064: R<1> = R([vaddq_u32(x103[0], t127[0])]);
									let t1065: R<1> = R([vmulq_u32(t148[0], t1064[0])]);
									let t1066: R<1> = R([vaddq_u32(x4[0], t1065[0])]);
									let t1067 = ix_on(t1062, t1066);
									let t1068 = ld_u32(x1 as *const u8, t1067, 1);
									t1061 = R([vbslq_u32(t1062[0], t1068[0], t1061[0])]);
								}
								if any(&t1063) {
									let t1069: R<1>;
									let t1070 = bits(&t1063);
									if t1070.count_ones() <= 2 {
										let mut t1071 = [0u32; 8];
										let mut t1072 = t1070;
										while t1072 != 0 {
											let j = t1072.trailing_zeros() as usize;
											t1072 &= t1072 - 1;
											let t1073 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
											t1071[j] = t1073;
										}
										t1069 = core::mem::transmute::<[u32; 8], R<1>>(t1071);
									} else {
										let t1074 = ia74b283322bfa4b0(l, lid0, t1063, 255u32, 255u32, 0u32);
										t1069 = splat(t1074);
									}
									t1061 = R([vbslq_u32(t1063[0], t1069[0], t1061[0])]);
								}
								x101 = R([vbslq_u32(t1059[0], t1061[0], x101[0])]);
							}
						}
						let t1075: R<1> = R([vbicq_u32(t1037[0], t1043[0])]);
						if any(&t1075) {
							let t1076: R<1> = R([vceqq_u32(x100[0], t1007[0])]);
							let t1077: R<1> = R([vandq_u32(t1075[0], t1076[0])]);
							{
								res = R([vbslq_u32(t1077[0], t1007[0], res[0])]);
								live = R([vbicq_u32(live[0], t1077[0])]);
							}
							let t1078: R<1> = R([vbicq_u32(t1075[0], t1076[0])]);
							if any(&t1078) {
								let t1079: R<1> = R([vceqq_u32(x100[0], t90[0])]);
								let t1080: R<1> = R([vandq_u32(t1078[0], t1079[0])]);
								{
									res = R([vbslq_u32(t1080[0], t164[0], res[0])]);
									live = R([vbicq_u32(live[0], t1080[0])]);
								}
							}
						}
						let t1081: R<1> = R([vandq_u32(t1037[0], live[0])]);
						if any(&t1081) {
							let t1082 = splat(1u32.wrapping_shl(x98 as u32));
							let t1083: R<1> = R([vorrq_u32(x97[0], t1082[0])]);
							x97 = R([vbslq_u32(t1081[0], t1083[0], x97[0])]);
							let t1084: R<1> = R([vmulq_u32(t148[0], x102[0])]);
							let t1085: R<1> = R([vaddq_u32(x4[0], t1084[0])]);
							let t1086 = words1(t1085);
							stj_u32(t1081, x100, |j| (x1 as *mut u8).add(t1086[j] as usize * 1));
							let t1087: R<1> = R([vaddq_u32(x102[0], t127[0])]);
							let t1088: R<1> = R([vmulq_u32(t148[0], t1087[0])]);
							let t1089: R<1> = R([vaddq_u32(x4[0], t1088[0])]);
							let t1090 = words1(t1089);
							stj_u32(t1081, x101, |j| (x1 as *mut u8).add(t1090[j] as usize * 1));
							let t1091: R<1> = R([x99[0]]);
							let t1092: R<1> = R([vaddq_u32(x102[0], t132[0])]);
							let t1093: R<1> = R([vmulq_u32(t148[0], t1092[0])]);
							let t1094: R<1> = R([vaddq_u32(x4[0], t1093[0])]);
							let t1095 = words1(t1094);
							stj_u32(t1081, t1091, |j| (x1 as *mut u8).add(t1095[j] as usize * 1));
							let t1096 = shr64(x99, 32u64 as u32);
							let t1097: R<1> = R([t1096[0]]);
							let t1098: R<1> = R([vaddq_u32(x102[0], t146[0])]);
							let t1099: R<1> = R([vmulq_u32(t148[0], t1098[0])]);
							let t1100: R<1> = R([vaddq_u32(x4[0], t1099[0])]);
							let t1101 = words1(t1100);
							stj_u32(t1081, t1097, |j| (x1 as *mut u8).add(t1101[j] as usize * 1));
						}
						let t1102: R<1> = R([vandq_u32(t1037[0], live[0])]);
						let t1103 = x98;
						x98 = x98.wrapping_add(1u32);
						t1037 = R([vandq_u32(t1037[0], live[0])]);
					}
					if any(&live) {
						let t1104 = splat(7u32);
						let t1105: R<1> = R([vaddq_u32(x33[0], t1104[0])]);
						let t1106: R<1> = R([vmulq_u32(t148[0], t1105[0])]);
						let t1107: R<1> = R([vaddq_u32(x4[0], t1106[0])]);
						let t1108 = words1(t1107);
						stj_u32(live, x97, |j| (x1 as *mut u8).add(t1108[j] as usize * 1));
						let t1109: R<1> = R([vaddq_u32(x4[0], t210[0])]);
						let t1110 = words1(t1109);
						stj_u32(live, x34, |j| (x1 as *mut u8).add(t1110[j] as usize * 1));
						res = R([vbslq_u32(live[0], t90[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaefc21e0dc26c606(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t1, 208);
	i7027bd2a5f43b330(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t3, 208);
	let t5: R<1> = R([vtstq_u32(t4[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7 = ix_on(t6, t0);
		let t8 = ld_u64(x0b as *const u8, t7, 208);
		let t9 = ix_on(t6, t0);
		let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 208);
		let t11: R<1> = R([vsubq_u32(x1[0], t10[0])]);
		let t12: R<2>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 16]>(t8);
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(t11);
			let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t17 = [0u32; 16];
			let mut t18 = t13;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
				let t20: u64 = t19 as u64;
				t17[j] = t20 as u32;
				t17[8 + j] = (t20 >> 32) as u32;
			}
			t12 = core::mem::transmute::<[u32; 16], R<2>>(t17);
		} else {
			t12 = ida10d64194e4ab8c(l, lid0, t6, t8, t11, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t6[0], t12[r], res[r])));
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t21, 208);
		let t23 = eq64(t22, splat64(0u64));
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = ix_on(t24, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 208);
			let t27: R<2>;
			let t28 = bits(&t24);
			if t28.count_ones() <= 2 {
				let t29 = core::mem::transmute::<R<2>, [u32; 16]>(t26);
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t32 = [0u32; 16];
				let mut t33 = t28;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j]);
					t32[j] = vgetq_lane_u32::<0>(t34[0]);
					t32[8 + j] = vgetq_lane_u32::<0>(t34[1]);
				}
				t27 = core::mem::transmute::<[u32; 16], R<2>>(t32);
			} else {
				t27 = i8662c43f4e55a1aa(l, lid0, t24, t26, x1, x2);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t24[0], t27[r], res[r])));
			live = R([vbicq_u32(live[0], t24[0])]);
		}
		if any(&live) {
			let t35 = ix_on(live, t0);
			let t36 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t35, 208);
			let t37 = splat(2u32);
			let t38: R<1> = R([vceqq_u32(t36[0], t37[0])]);
			let mut t39 = Z2;
			let t40: R<1> = R([vandq_u32(live[0], t38[0])]);
			let t41: R<1> = R([vbicq_u32(live[0], t38[0])]);
			if any(&t40) {
				let t42 = ix_on(t40, t0);
				let t43 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t42, 208);
				let t44 = ix_on(t40, t0);
				let t45 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t44, 208);
				let t46: R<1> = R([vsubq_u32(x1[0], t45[0])]);
				let t47: R<2>;
				let t48 = bits(&t40);
				if t48.count_ones() <= 2 {
					let t49 = core::mem::transmute::<R<2>, [u32; 16]>(t43);
					let t50 = core::mem::transmute::<R<1>, [u32; 8]>(t46);
					let t51 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t52 = [0u32; 16];
					let mut t53 = t48;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = i24e2a540df547c1d(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j]);
						let t55: u64 = t54 as u64;
						t52[j] = t55 as u32;
						t52[8 + j] = (t55 >> 32) as u32;
					}
					t47 = core::mem::transmute::<[u32; 16], R<2>>(t52);
				} else {
					t47 = i22e1dc45614ecf98(l, lid0, t40, t43, t46, x2);
				}
				t39 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t47[r], t39[r])));
			}
			if any(&t41) {
				let t56 = ix_on(t41, t0);
				let t57 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t56, 208);
				let t58 = ix_on(t41, t0);
				let t59 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t58, 208);
				let t60: R<1> = R([vsubq_u32(x1[0], t59[0])]);
				let t61: R<2>;
				let t62 = bits(&t41);
				if t62.count_ones() <= 2 {
					let t63 = core::mem::transmute::<R<2>, [u32; 16]>(t57);
					let t64 = core::mem::transmute::<R<1>, [u32; 8]>(t60);
					let t65 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t66 = [0u32; 16];
					let mut t67 = t62;
					while t67 != 0 {
						let j = t67.trailing_zeros() as usize;
						t67 &= t67 - 1;
						let t68 = i9eed04bc3e56aedf(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], t65[j]);
						let t69: u64 = t68 as u64;
						t66[j] = t69 as u32;
						t66[8 + j] = (t69 >> 32) as u32;
					}
					t61 = core::mem::transmute::<[u32; 16], R<2>>(t66);
				} else {
					t61 = i87ee83fcd475e0d9(l, lid0, t41, t57, t60, x2);
				}
				t39 = R(core::array::from_fn(|r| vbslq_u32(t41[0], t61[r], t39[r])));
			}
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t39[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `k0_walk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf26464f43d4df39(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 36], x1b: *const u8, x1i: u32, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x4: *const u8 = core::ptr::null();
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17] = [Z1; 12];
	let mut x8 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i3beb5c014bc79acd(l, lid0, live, &mut (*x0), x2);
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	if any(&t1) {
		let t2 = icc6f97ebada9bfa3(l, lid0, t1, &mut (*x0), x1b, x1i, x2, &mut (*x3));
		res = R([vbslq_u32(t1[0], t2[0], res[0])]);
		live = R([vbicq_u32(live[0], t1[0])]);
	}
	if any(&live) {
		let t3 = ie45fceed5208af2e(l, lid0, live, &mut (*x0), x2);
		let t4 = splat(21u32);
		let t5: R<1> = R([vcneq_u32(t3[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
		if any(&t6) {
			let mut t7 = t6;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t7[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
				let t8 = splat(4u32);
				res = R([vbslq_u32(t7[0], t8[0], res[0])]);
				live = R([vbicq_u32(live[0], t7[0])]);
				t7 = R([vandq_u32(t7[0], live[0])]);
				if any(&t7) {
					let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t7 = R([vandq_u32(t7[0], t9[0])]);
				}
				if !any(&t7) { break; }
			}
		}
		if any(&live) {
			let t10 = splat(4294967295u32);
			x5 = t10;
			let t11 = Z1;
			x6 = t11;
			x7 = i04b93537496dee10(l, lid0, live, &mut (*x0), x2);
			let mut t12 = live;
			loop {
				let t13: R<1> = R([vcneq_u32(x7[0], t10[0])]);
				t12 = R([vandq_u32(t12[0], t13[0])]);
				if !any(&t12) { break; }
				let t14 = i6ca197bd4c093e68(l, lid0, t12, &mut (*x0), x7);
				let t15 = splat(26u32);
				let t16: R<1> = R([vceqq_u32(t14[0], t15[0])]);
				let t17: R<1> = R([vandq_u32(t12[0], t16[0])]);
				{
					let t18: R<1> = R([vceqq_u32(x6[0], t11[0])]);
					let mut t19 = Z1;
					let t20: R<1> = R([vandq_u32(t17[0], t18[0])]);
					let t21: R<1> = R([vbicq_u32(t17[0], t18[0])]);
					{
						t19 = R([vbslq_u32(t20[0], x7[0], t19[0])]);
					}
					{
						t19 = R([vbslq_u32(t21[0], x5[0], t19[0])]);
					}
					x5 = R([vbslq_u32(t17[0], t19[0], x5[0])]);
					let t22 = x6;
					x6 = R([vsubq_u32(x6[0], t17[0])]);
				}
				let t23: R<1> = R([vandq_u32(t12[0], live[0])]);
				x7 = ic1436fe7db4e6b6f(l, lid0, t23, &mut (*x0), x2, x7);
			}
			let t24 = splat(1u32);
			let t25: R<1> = R([vcneq_u32(x6[0], t24[0])]);
			let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
			if any(&t26) {
				let mut t27 = t26;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t27[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
					let t28 = splat(5u32);
					res = R([vbslq_u32(t27[0], t28[0], res[0])]);
					live = R([vbicq_u32(live[0], t27[0])]);
					t27 = R([vandq_u32(t27[0], live[0])]);
					if any(&t27) {
						let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t27 = R([vandq_u32(t27[0], t29[0])]);
					}
					if !any(&t27) { break; }
				}
			}
			if any(&live) {
				let t30 = i6eb5371ad02ea953(l, lid0, live, &mut (*x0), x5, 29u32);
				let t31: R<1> = R([vcneq_u32(t30[0], t10[0])]);
				let t32: R<1> = R([vandq_u32(live[0], t31[0])]);
				if any(&t32) {
					let mut t33 = t32;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t33[0], x5[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t34 = splat(6u32);
						res = R([vbslq_u32(t33[0], t34[0], res[0])]);
						live = R([vbicq_u32(live[0], t33[0])]);
						t33 = R([vandq_u32(t33[0], live[0])]);
						if any(&t33) {
							let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t33 = R([vandq_u32(t33[0], t35[0])]);
						}
						if !any(&t33) { break; }
					}
				}
				if any(&live) {
					let t36 = i6eb5371ad02ea953(l, lid0, live, &mut (*x0), x2, 28u32);
					let t37: R<1> = R([vcneq_u32(t36[0], t10[0])]);
					let t38: R<1> = R([vandq_u32(live[0], t37[0])]);
					if any(&t38) {
						let mut t39 = t38;
						loop {
							(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t39[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
							let t40 = splat(7u32);
							res = R([vbslq_u32(t39[0], t40[0], res[0])]);
							live = R([vbicq_u32(live[0], t39[0])]);
							t39 = R([vandq_u32(t39[0], live[0])]);
							if any(&t39) {
								let t41 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								t39 = R([vandq_u32(t39[0], t41[0])]);
							}
							if !any(&t39) { break; }
						}
					}
					if any(&live) {
						let mut t42 = live;
						loop {
							x9 = i8f0f0b28f4d392dc(l, lid0, t42, &mut (*x0), x5, &mut x8, &mut (*x3));
							let t43: R<1> = R([vcneq_u32(x9[0], t10[0])]);
							let t44: R<1> = R([vandq_u32(t42[0], t43[0])]);
							{
								res = R([vbslq_u32(t44[0], x9[0], res[0])]);
								live = R([vbicq_u32(live[0], t44[0])]);
							}
							t42 = R([vandq_u32(t42[0], live[0])]);
							if any(&t42) {
								let t45 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								t42 = R([vandq_u32(t42[0], t45[0])]);
							}
							if !any(&t42) { break; }
						}
						if any(&live) {
							let t46 = cat_w(lo(x2), Z1);
							let t47 = splat64(0i64 as u64);
							id3fd4ead39d0f9ab(l, lid0, live, x1b, x1i, 0u32, (*x0)[22], t46, x8, t47, t47, t47);
							x10 = i6eb5371ad02ea953(l, lid0, live, &mut (*x0), x5, 30u32);
							let t48: R<1> = R([vcneq_u32(x10[0], t10[0])]);
							let t49: R<1> = R([vandq_u32(live[0], t48[0])]);
							if any(&t49) {
								let mut t50 = t49;
								loop {
									let t51 = splat((-1i32) as u32);
									let t52 = splat((-1i32) as u32);
									x11 = ic413d919c80d4902(l, lid0, t50, &mut (*x0), x1b, x1i, x2, t51, t52, x10, &mut (*x3));
									let t53: R<1> = R([vcneq_u32(x11[0], t10[0])]);
									let t54: R<1> = R([vandq_u32(t50[0], t53[0])]);
									{
										res = R([vbslq_u32(t54[0], x11[0], res[0])]);
										live = R([vbicq_u32(live[0], t54[0])]);
									}
									t50 = R([vandq_u32(t50[0], live[0])]);
									if any(&t50) {
										let t55 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
										t50 = R([vandq_u32(t50[0], t55[0])]);
									}
									if !any(&t50) { break; }
								}
							}
							if any(&live) {
								x12 = i6eb5371ad02ea953(l, lid0, live, &mut (*x0), x2, 27u32);
								let t56: R<1> = R([vceqq_u32(x12[0], t10[0])]);
								let t57: R<1> = R([vandq_u32(live[0], t56[0])]);
								{
									res = R([vbslq_u32(t57[0], t10[0], res[0])]);
									live = R([vbicq_u32(live[0], t57[0])]);
								}
								if any(&live) {
									let t58 = ie45fceed5208af2e(l, lid0, live, &mut (*x0), x12);
									let t59 = splat(23u32);
									let t60: R<1> = R([vcneq_u32(t58[0], t59[0])]);
									let t61: R<1> = R([vandq_u32(live[0], t60[0])]);
									if any(&t61) {
										let mut t62 = t61;
										loop {
											(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t62[0], x12[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
											let t63 = splat(8u32);
											res = R([vbslq_u32(t62[0], t63[0], res[0])]);
											live = R([vbicq_u32(live[0], t62[0])]);
											t62 = R([vandq_u32(t62[0], live[0])]);
											if any(&t62) {
												let t64 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												t62 = R([vandq_u32(t62[0], t64[0])]);
											}
											if !any(&t62) { break; }
										}
									}
									if any(&live) {
										x13 = splat(0i32 as u32);
										x14 = i04b93537496dee10(l, lid0, live, &mut (*x0), x12);
										let mut t65 = live;
										loop {
											let t66: R<1> = R([vcneq_u32(x14[0], t10[0])]);
											t65 = R([vandq_u32(t65[0], t66[0])]);
											if !any(&t65) { break; }
											let mut t67 = Z1;
											let t68 = i0dc6d326a02aa616(l, lid0, t65, &mut (*x0), x14);
											let t69: R<1> = R([vmvnq_u32(t68[0])]);
											let t70: R<1> = R([vandq_u32(t65[0], t69[0])]);
											if any(&t70) {
												t67 = R([vorrq_u32(t67[0], t70[0])]);
											}
											let t71: R<1> = R([vbicq_u32(vandq_u32(t65[0], live[0]), t67[0])]);
											if any(&t71) {
												let mut t72 = t71;
												loop {
													let t73 = splat((-1i32) as u32);
													x16 = i14d5390750a31dd9(l, lid0, t72, &mut (*x0), x1b, x1i, x2, x13, t73, x14, &mut x15, &mut (*x3));
													let t74: R<1> = R([vcneq_u32(x16[0], t10[0])]);
													let t75: R<1> = R([vandq_u32(t72[0], t74[0])]);
													{
														res = R([vbslq_u32(t75[0], x16[0], res[0])]);
														live = R([vbicq_u32(live[0], t75[0])]);
													}
													t72 = R([vandq_u32(t72[0], live[0])]);
													if any(&t72) {
														let t76 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t72 = R([vandq_u32(t72[0], t76[0])]);
													}
													if !any(&t72) { break; }
												}
												let t77: R<1> = R([vbicq_u32(vandq_u32(t71[0], live[0]), t67[0])]);
												if any(&t77) {
													let t78: R<1> = R([vcneq_u32(x15[0], t10[0])]);
													let t79: R<1> = R([vandq_u32(t77[0], t78[0])]);
													if any(&t79) {
														let mut t80 = t79;
														loop {
															x17 = i417d3345a6809891(l, lid0, t80, &mut (*x0), x1b, x1i, x2, x13, x15, &mut (*x3));
															let t81: R<1> = R([vcneq_u32(x17[0], t10[0])]);
															let t82: R<1> = R([vandq_u32(t80[0], t81[0])]);
															{
																res = R([vbslq_u32(t82[0], x17[0], res[0])]);
																live = R([vbicq_u32(live[0], t82[0])]);
															}
															t80 = R([vandq_u32(t80[0], live[0])]);
															if any(&t80) {
																let t83 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t80 = R([vandq_u32(t80[0], t83[0])]);
															}
															if !any(&t80) { break; }
														}
													}
													let t84: R<1> = R([vbicq_u32(vandq_u32(t77[0], live[0]), t67[0])]);
													if any(&t84) {
														let t85 = x13;
														x13 = R([vsubq_u32(x13[0], t84[0])]);
													}
												}
											}
											let t86: R<1> = R([vandq_u32(t65[0], live[0])]);
											let t87 = ic1436fe7db4e6b6f(l, lid0, t86, &mut (*x0), x12, x14);
											x14 = R([vbslq_u32(t86[0], t87[0], x14[0])]);
											t65 = R([vandq_u32(t65[0], live[0])]);
										}
										if any(&live) {
											res = R([vbslq_u32(live[0], t10[0], res[0])]);
											live = R([vbicq_u32(live[0], live[0])]);
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
	res
}

/// `wv_terms_from`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf5fc2e7cff61c76(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> u32 {
	let mut x2: bool = false;
	let mut x3: bool = false;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x1.wrapping_add(364usize) as *const u32).read_unaligned() == 1u32;
	x3 = 1i32 != 0;
	x4 = 0u32;
	loop {
		if !(x4 < 8u32) { break; }
		let t0: u32;
		if x2 {
			t0 = (x1.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned();
		} else {
			t0 = 0u32;
		}
		if ((((x1.wrapping_add((((384u32).wrapping_add((8u32).wrapping_mul(x4))) as u64) as usize) as *const u32).read_unaligned()).wrapping_add(t0)) < ((x1.wrapping_add(((((384u32).wrapping_add((8u32).wrapping_mul(x4))).wrapping_add(4u32)) as u64) as usize) as *const u32).read_unaligned())) {
			x3 = 0i32 != 0;
		}
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let mut t2: bool = (x1.wrapping_add(352usize) as *const u32).read_unaligned() == 1u32;
	if !t2 {
		t2 = x3;
	}
	let t3: u32;
	if t2 {
		t3 = (x0.wrapping_add(568usize) as *const u32).read_unaligned();
	} else {
		t3 = 0u32;
	}
	res = t3;
	return res;
}

/// `clif_rel_key_mix`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf83e601bf64e9f9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u64, x3: u64) -> u64 {
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut x7: u64 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x4 = 0u32;
	x5 = 0u64;
	x6 = 0u64;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = x5 ^ x6;
	x8 = x7.wrapping_mul(11400714819323198485u64);
	x9 = x8.wrapping_shr(29u64 as u32);
	x10 = x8 ^ x9;
	res = x10;
	return res;
}

/// `n_out`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafa774092d0910a3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(0u64);
	res = lda_u32(t3, live);
	return res;
}

/// `unheld_one`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafc50be540692ada(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: *const u8, x7: R<1>) -> R<1> {
	let mut x13: u32 = 0;
	let [mut x9, mut x10, mut x11] = [Z1; 3];
	let [mut x8, mut x12] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(x1);
	let t2 = iota(x2);
	let t3 = idef096152e91649b(l, lid0, live, t0, t1, t2);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t6 = Z1;
		res = R([vbslq_u32(t5[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t7 = splat64(arg0 as usize as u64);
		let t8 = splat(x1);
		let t9 = splat(x5);
		x8 = i726eb9c947aab882(l, lid0, live, t7, t8, t2, t9);
		let t10 = Z1;
		x9 = t10;
		let t11: R<1>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 8];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x3);
				t13[j] = t15;
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			let t16 = idb16c44b2d552bb4(l, lid0, live, x3);
			t11 = splat(t16);
		}
		x10 = t11;
		let mut t17 = live;
		let mut t18 = Z1;
		loop {
			let t19: R<1> = R([vcltq_u32(x9[0], x10[0])]);
			t17 = R([vandq_u32(vbicq_u32(t17[0], t18[0]), t19[0])]);
			if !any(&t17) { break; }
			let t20: R<1> = R([vaddq_u32(x9[0], x10[0])]);
			x11 = R([vshlq_u32(t20[0], vdupq_n_s32(-1))]);
			let t21: R<2>;
			let t22 = bits(&t17);
			if t22.count_ones() <= 2 {
				let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
				let mut t24 = [0u32; 16];
				let mut t25 = t22;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x3, t23[j], 0u32);
					let t27: u64 = t26 as u64;
					t24[j] = t27 as u32;
					t24[8 + j] = (t27 >> 32) as u32;
				}
				t21 = core::mem::transmute::<[u32; 16], R<2>>(t24);
			} else {
				let t28 = splat64(x3 as usize as u64);
				t21 = ida10d64194e4ab8c(l, lid0, t17, t28, x11, t10);
			}
			x12 = t21;
			let t29 = eq64(x12, x8);
			let t30: R<1> = R([vandq_u32(t17[0], t29[0])]);
			if any(&t30) {
				let t31: R<1>;
				let t32 = bits(&t30);
				if t32.count_ones() <= 2 {
					let t33 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
					let mut t34 = [0u32; 8];
					let mut t35 = t32;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), x3, t33[j]);
						t34[j] = t36 as u32;
					}
					t31 = core::mem::transmute::<[u32; 8], R<1>>(t34);
				} else {
					let t37 = splat64(x3 as usize as u64);
					t31 = i1c16358baa90b734(l, lid0, t30, t37, x11);
				}
				let t38 = splat(0i32 as u32);
				let t39: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(t31[0]), vreinterpretq_s32_u32(t38[0]))]);
				let t40: R<1> = R([vandq_u32(t30[0], t39[0])]);
				{
					res = R([vbslq_u32(t40[0], t10[0], res[0])]);
					live = R([vbicq_u32(live[0], t40[0])]);
				}
				let t41: R<1> = R([vbicq_u32(vandq_u32(t30[0], live[0]), t18[0])]);
				if any(&t41) {
					t18 = R([vorrq_u32(t18[0], t41[0])]);
				}
			}
			let t42: R<1> = R([vbicq_u32(vandq_u32(t17[0], live[0]), t18[0])]);
			if any(&t42) {
				let t43 = lt64s(x12, x8);
				let t44: R<1> = R([vandq_u32(t42[0], t43[0])]);
				{
					let t45 = splat(1u32);
					let t46: R<1> = R([vaddq_u32(x11[0], t45[0])]);
					x9 = R([vbslq_u32(t44[0], t46[0], x9[0])]);
				}
				let t47: R<1> = R([vbicq_u32(t42[0], t43[0])]);
				{
					x10 = R([vbslq_u32(t47[0], x11[0], x10[0])]);
				}
			}
			t17 = R([vandq_u32(t17[0], live[0])]);
		}
		if any(&live) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x13 = 0u32;
				loop {
					if !(x13 < x4) { break; }
					let t48 = splat64(arg0 as usize as u64);
					let t49 = splat(x1);
					let t50 = splat(x13);
					let t51 = i726eb9c947aab882(l, lid0, live, t48, t49, t2, t50);
					let t52 = bits(&live);
					if t52.count_ones() <= 2 {
						let t53 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let t54 = core::mem::transmute::<R<2>, [u32; 16]>(t51);
						let mut t55 = t52;
						while t55 != 0 {
							let j = t55.trailing_zeros() as usize;
							t55 &= t55 - 1;
							ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t53[j], x13, ((t54[8 + j] as u64) << 32 | t54[j] as u64) as i64);
						}
					} else {
						let t56 = splat64(x6 as usize as u64);
						let t57 = splat(x13);
						ieada0311f9031904(l, lid0, live, t56, x7, t57, t51);
					}
					let t58 = x13;
					x13 = x13.wrapping_add(1u32);
				}
				let t59 = splat64(x6 as usize as u64);
				let t60 = splat((-1i32) as u32);
				i1795bd3a2d78c4bf(l, lid0, live, t59, x7, t60);
			}
			let t61 = splat(1u32);
			res = R([vbslq_u32(live[0], t61[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `enc_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafca8c0ebc765a3d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8, x3b: *const u8, x3i: u32) -> [[u8; 192]; 8] {
	let mut x4 = [[0u8; 192]; 8];
	let mut live = k;
	let mut res: [[u8; 192]; 8] = [[0u8; 192]; 8];
	if !any(&live) { return res; }
	let t0 = i7f67053ae8df059c(l, lid0, live, x0b, x0i, x2);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(192)) as *mut u8, 80); } }
	let t2 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t2[j] != 0 { core::ptr::copy((x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(104)), ((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(192)) as *mut u8, 104); } }
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b as *const u8, t4, 64);
	let t6 = iota(x3i);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32(x3b.wrapping_add(24u64 as usize) as *const u8, t7, 104);
	let t9 = ix_on(live, t6);
	let t10 = ld_u32(x3b.wrapping_add(28u64 as usize) as *const u8, t9, 104);
	let t11 = i869658fcd4733343(l, lid0, live, t5, 32u32, t8, t10);
	let t12 = iota(0u32);
	let t13 = words1(t12);
	stj_u32(live, t11, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *mut u8).add(t13[j] as usize * 192));
	for j in 0..8 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(192)) as *const [u8; 192]).read_unaligned(); } }
	return res;
}

