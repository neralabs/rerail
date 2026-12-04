//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_lower`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6d6f1301c172f5f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<1>, x5: *const u8, x6: R<1>, x7: bool) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x18: bool = false;
	let mut x29: u32 = 0;
	let mut x36: u32 = 0;
	let mut x39: u32 = 0;
	let mut x41: u32 = 0;
	let mut x43: u32 = 0;
	let mut x56: u32 = 0;
	let mut x65: u32 = 0;
	let mut x76: u32 = 0;
	let mut x84: u32 = 0;
	let [mut x11, mut x14, mut x15, mut x16, mut x17, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x30, mut x32, mut x33, mut x34, mut x35, mut x37, mut x38, mut x40, mut x44, mut x46, mut x51, mut x52, mut x53, mut x54, mut x55, mut x57, mut x59, mut x60, mut x61, mut x62, mut x63, mut x64, mut x66, mut x67, mut x68, mut x69, mut x70, mut x71, mut x73, mut x74, mut x75, mut x77, mut x79, mut x80, mut x81, mut x82, mut x83, mut x85, mut x87, mut x88, mut x89, mut x90] = [Z1; 54];
	let [mut x8, mut x9, mut x10, mut x12, mut x13, mut x19, mut x20, mut x27, mut x31, mut x42, mut x45, mut x47, mut x48, mut x49, mut x50, mut x58, mut x72, mut x78, mut x86] = [Z2; 19];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i2808d25ae45363b9(l, lid0, live, x0, x2);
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
		x8 = i35c2d45e0abb7129(l, lid0, live, t5, t6, x2, t7);
		let t8 = splat(1u32);
		x9 = i35c2d45e0abb7129(l, lid0, live, t5, t6, x2, t8);
		let t9 = splat(2u32);
		x10 = i35c2d45e0abb7129(l, lid0, live, t5, t6, x2, t9);
		x11 = i72ec1a76cf4045d7(l, lid0, live, x0, x1, x8, x9);
		let t10: R<2>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 32];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 26u32);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[16 + j] = (t15 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t12);
		} else {
			let t16 = i33c18fc931fb820f(l, lid0, live, x1, 26u32);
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
				let t21 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 25u32);
				let t22: u64 = t21 as u64;
				t19[j] = t22 as u32;
				t19[16 + j] = (t22 >> 32) as u32;
			}
			t17 = core::mem::transmute::<[u32; 32], R<2>>(t19);
		} else {
			let t23 = i33c18fc931fb820f(l, lid0, live, x1, 25u32);
			t17 = splat64(t23 as u64);
		}
		x13 = t17;
		x14 = t1;
		x15 = t1;
		x16 = t7;
		x17 = t7;
		x18 = 1i32 != 0;
		let t24 = splat64(0i64 as u64);
		x19 = t24;
		x20 = t24;
		x21 = if4652bc4cf01f9f1(l, lid0, live, x0, x8, x9, 1i32 != 0, t24, t24);
		let mut t25 = live;
		loop {
			let t26: R<1> = R([vcneq_u32(x21[0], t1[0])]);
			t25 = R([vandq_u32(t25[0], t26[0])]);
			if !any(&t25) { break; }
			x19 = i7d19448374910ed6(l, lid0, t25, x0, x21);
			x20 = i4482cd6f36c0d1a2(l, lid0, t25, x0, x21);
			x18 = 0i32 != 0;
			let t27 = splat(a2);
			let t28 = splat(4u32);
			let t29 = i35c2d45e0abb7129(l, lid0, t25, t5, t27, x21, t28);
			let t30 = ne64(t29, x12);
			let t31: R<1> = R([vandq_u32(t25[0], t30[0])]);
			{
				let t32 = x17;
				x17 = R([vsubq_u32(x17[0], t31[0])]);
				let t33: R<1> = R([vcgtq_u32(x3[0], t7[0])]);
				let t34: R<1> = R([vceqq_u32(x17[0], x3[0])]);
				let t35: R<1> = R([vandq_u32(t33[0], t34[0])]);
				let t36: R<1> = R([vandq_u32(t31[0], t35[0])]);
				{
					x14 = R([vbslq_u32(t36[0], x21[0], x14[0])]);
					x15 = R([vbslq_u32(t36[0], x16[0], x15[0])]);
				}
			}
			let t37 = x16;
			x16 = R([vsubq_u32(x16[0], t25[0])]);
			let t38: R<1> = R([vandq_u32(t25[0], live[0])]);
			x21 = if4652bc4cf01f9f1(l, lid0, t38, x0, x8, x9, x18, x19, x20);
		}
		let t39: R<1> = R([vmvnq_u32(x11[0])]);
		let t40: R<1> = R([vaddq_u32(x17[0], t8[0])]);
		let t41: R<1> = R([vceqq_u32(x3[0], t40[0])]);
		x22 = R([vandq_u32(t39[0], t41[0])]);
		let t42 = splat64(((-1i32) as i64) as u64);
		let t43 = splat64(((-1i32) as i64) as u64);
		x23 = i99e731213a8d11a0(l, lid0, live, x0, x8, x9, t42, t43);
		let t44: R<1> = R([x8[0]]);
		let t45: R<1> = R([vaddq_u32(x4[0], t7[0])]);
		let t46 = words1(t45);
		stj_u32(live, t44, |j| (x1 as *mut u8).add(t46[j] as usize * 1));
		let t47: R<1> = R([x9[0]]);
		let t48 = splat(4u32);
		let t49: R<1> = R([vaddq_u32(x4[0], t48[0])]);
		let t50 = words1(t49);
		stj_u32(live, t47, |j| (x1 as *mut u8).add(t50[j] as usize * 1));
		let t51: R<1> = R([x10[0]]);
		let t52 = splat(8u32);
		let t53: R<1> = R([vaddq_u32(x4[0], t52[0])]);
		let t54 = words1(t53);
		stj_u32(live, t51, |j| (x1 as *mut u8).add(t54[j] as usize * 1));
		let t55 = i3018b6c792a7354a(l, lid0, live, x0, x8);
		let t56 = splat(12u32);
		let t57: R<1> = R([vaddq_u32(x4[0], t56[0])]);
		let t58 = words1(t57);
		stj_u32(live, t55, |j| (x1 as *mut u8).add(t58[j] as usize * 1));
		let t59 = splat(16u32);
		let t60: R<1> = R([vaddq_u32(x4[0], t59[0])]);
		let t61 = words1(t60);
		stj_u32(live, x15, |j| (x1 as *mut u8).add(t61[j] as usize * 1));
		let mut t62 = Z1;
		let t63: R<1> = R([vandq_u32(live[0], x11[0])]);
		let t64: R<1> = R([vbicq_u32(live[0], x11[0])]);
		{
			t62 = R([vbslq_u32(t63[0], t7[0], t62[0])]);
		}
		{
			let mut t65 = Z1;
			let t66: R<1> = R([vandq_u32(t64[0], x22[0])]);
			let t67: R<1> = R([vbicq_u32(t64[0], x22[0])]);
			{
				t65 = R([vbslq_u32(t66[0], t9[0], t65[0])]);
			}
			{
				t65 = R([vbslq_u32(t67[0], t8[0], t65[0])]);
			}
			t62 = R([vbslq_u32(t64[0], t65[0], t62[0])]);
		}
		let t68 = splat(20u32);
		let t69: R<1> = R([vaddq_u32(x4[0], t68[0])]);
		let t70 = words1(t69);
		stj_u32(live, t62, |j| (x1 as *mut u8).add(t70[j] as usize * 1));
		let mut t71 = Z1;
		let t72: R<1> = R([vandq_u32(live[0], x22[0])]);
		let t73: R<1> = R([vbicq_u32(live[0], x22[0])]);
		{
			t71 = R([vbslq_u32(t72[0], t8[0], t71[0])]);
		}
		{
			t71 = R([vbslq_u32(t73[0], t7[0], t71[0])]);
		}
		let t74: R<1> = R([vaddq_u32(x16[0], t71[0])]);
		let t75 = splat(24u32);
		let t76: R<1> = R([vaddq_u32(x4[0], t75[0])]);
		let t77 = words1(t76);
		stj_u32(live, t74, |j| (x1 as *mut u8).add(t77[j] as usize * 1));
		let t78 = splat(28u32);
		let t79: R<1> = R([vaddq_u32(x4[0], t78[0])]);
		let t80 = words1(t79);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t80[j] as usize * 1));
		let t81 = splat(32u32);
		let t82: R<1> = R([vaddq_u32(x4[0], t81[0])]);
		let t83 = words1(t82);
		stj_u32(live, x23, |j| (x1 as *mut u8).add(t83[j] as usize * 1));
		let t84 = splat(36u32);
		let t85: R<1> = R([vaddq_u32(x4[0], t84[0])]);
		let t86 = words1(t85);
		stj_u32(live, x2, |j| (x1 as *mut u8).add(t86[j] as usize * 1));
		let t87 = splat(40u32);
		let t88: R<1> = R([vaddq_u32(x4[0], t87[0])]);
		let t89 = words1(t88);
		stj_u32(live, x3, |j| (x1 as *mut u8).add(t89[j] as usize * 1));
		let t90 = splat(44u32);
		let t91: R<1> = R([vaddq_u32(x4[0], t90[0])]);
		let t92 = words1(t91);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t92[j] as usize * 1));
		x24 = t56;
		x25 = t7;
		x26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x27 = splat64(0u64);
		let t93: R<1> = R([vandq_u32(live[0], x22[0])]);
		if any(&t93) {
			let t94: R<1> = R([vmulq_u32(t48[0], x24[0])]);
			let t95: R<1> = R([vaddq_u32(x4[0], t94[0])]);
			let t96 = splat(7u32);
			let t97 = words1(t95);
			stj_u32(t93, t96, |j| (x1 as *mut u8).add(t97[j] as usize * 1));
			let t98: R<1> = R([x10[0]]);
			let t99: R<1> = R([vaddq_u32(x24[0], t8[0])]);
			let t100: R<1> = R([vmulq_u32(t48[0], t99[0])]);
			let t101: R<1> = R([vaddq_u32(x4[0], t100[0])]);
			let t102 = words1(t101);
			stj_u32(t93, t98, |j| (x1 as *mut u8).add(t102[j] as usize * 1));
			let t103: R<1> = R([vaddq_u32(x24[0], t9[0])]);
			let t104: R<1> = R([vmulq_u32(t48[0], t103[0])]);
			let t105: R<1> = R([vaddq_u32(x4[0], t104[0])]);
			let t106 = words1(t105);
			stj_u32(t93, x23, |j| (x1 as *mut u8).add(t106[j] as usize * 1));
			let t107 = splat(3u32);
			let t108: R<1> = R([vaddq_u32(x24[0], t107[0])]);
			let t109: R<1> = R([vmulq_u32(t48[0], t108[0])]);
			let t110: R<1> = R([vaddq_u32(x4[0], t109[0])]);
			let t111 = splat(511u32);
			let t112 = words1(t110);
			stj_u32(t93, t111, |j| (x1 as *mut u8).add(t112[j] as usize * 1));
			let t113: R<1> = R([vaddq_u32(x24[0], t48[0])]);
			let t114: R<1> = R([vmulq_u32(t48[0], t113[0])]);
			let t115: R<1> = R([vaddq_u32(x4[0], t114[0])]);
			let t116 = words1(t115);
			stj_u32(t93, t1, |j| (x1 as *mut u8).add(t116[j] as usize * 1));
			let t117 = splat(5u32);
			let t118: R<1> = R([vaddq_u32(x24[0], t117[0])]);
			let t119: R<1> = R([vmulq_u32(t48[0], t118[0])]);
			let t120: R<1> = R([vaddq_u32(x4[0], t119[0])]);
			let t121 = words1(t120);
			stj_u32(t93, t1, |j| (x1 as *mut u8).add(t121[j] as usize * 1));
			let t122 = splat(6u32);
			let t123: R<1> = R([vaddq_u32(x24[0], t122[0])]);
			let t124: R<1> = R([vmulq_u32(t48[0], t123[0])]);
			let t125: R<1> = R([vaddq_u32(x4[0], t124[0])]);
			let t126 = words1(t125);
			stj_u32(t93, t7, |j| (x1 as *mut u8).add(t126[j] as usize * 1));
			x28 = t7;
			x29 = 0u32;
			let mut t127 = t93;
			loop {
				let t128 = splat(x29);
				let t129: R<1> = R([vcltq_u32(t128[0], x23[0])]);
				t127 = R([vandq_u32(t127[0], t129[0])]);
				if !any(&t127) { break; }
				let t130 = splat64(((-1i32) as i64) as u64);
				let t131 = splat64(((-1i32) as i64) as u64);
				let t132 = splat(x29);
				x30 = i1ac46c522e7e2786(l, lid0, t127, x0, x8, x9, t130, t131, t132);
				let t133: R<1> = R([vceqq_u32(x30[0], t1[0])]);
				let t134: R<1> = R([vandq_u32(t127[0], t133[0])]);
				{
					res = R([vbslq_u32(t134[0], t52[0], res[0])]);
					live = R([vbicq_u32(live[0], t134[0])]);
				}
				let t135: R<1> = R([vandq_u32(t127[0], live[0])]);
				if any(&t135) {
					let t136 = cat_w(lo(x30), Z1);
					x32 = i8fd512b52c413f74(l, lid0, t135, x0, x8, t136, &mut x31);
					x33 = t7;
					let t137: R<1> = R([vaddq_u32(x24[0], t52[0])]);
					let t138 = splat(4u32.wrapping_mul(x29));
					x34 = R([vaddq_u32(t137[0], t138[0])]);
					let t139: R<1> = R([vmulq_u32(t48[0], x34[0])]);
					let t140: R<1> = R([vaddq_u32(x4[0], t139[0])]);
					let t141 = words1(t140);
					stj_u32(t135, t7, |j| (x1 as *mut u8).add(t141[j] as usize * 1));
					let t142: R<1> = R([vceqq_u32(x32[0], t8[0])]);
					let t143: R<1> = R([vandq_u32(t135[0], t142[0])]);
					if any(&t143) {
						let t144: R<1>;
						let t145 = bits(&t143);
						if t145.count_ones() <= 2 {
							let t146 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
							let t147 = core::mem::transmute::<R<1>, [u32; 16]>(x34);
							let t148 = core::mem::transmute::<R<2>, [u32; 32]>(x31);
							let mut t149 = [0u32; 16];
							let mut t150 = t145;
							while t150 != 0 {
								let j = t150.trailing_zeros() as usize;
								t150 &= t150 - 1;
								let t151 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t146[j], t147[j], ((t148[16 + j] as u64) << 32 | t148[j] as u64) as i64);
								t149[j] = t151;
							}
							t144 = core::mem::transmute::<[u32; 16], R<1>>(t149);
						} else {
							t144 = ib4ba6d4e10d9f135(l, lid0, t143, x1, x4, x34, x31);
						}
						x35 = t144;
						let t152: R<1> = R([vcneq_u32(x35[0], t1[0])]);
						let t153: R<1> = R([vandq_u32(t143[0], t152[0])]);
						if any(&t153) {
							x32 = R([vbslq_u32(t153[0], t107[0], x32[0])]);
							let t154: R<1> = R([vaddq_u32(x35[0], t8[0])]);
							let t155: R<1> = R([vmulq_u32(t48[0], t154[0])]);
							let t156: R<1> = R([vaddq_u32(x4[0], t155[0])]);
							let t157 = ix_on(t153, t156);
							let t158 = ld_u32(x1 as *const u8, t157, 1);
							x33 = R([vbslq_u32(t153[0], t158[0], x33[0])]);
						}
						let t159: R<1> = R([vbicq_u32(t143[0], t152[0])]);
						{
							let t160: R<1>;
							let t161 = bits(&t159);
							if t161.count_ones() <= 2 {
								let mut t162 = [0u32; 16];
								let mut t163 = t161;
								while t163 != 0 {
									let j = t163.trailing_zeros() as usize;
									t163 &= t163 - 1;
									let t164 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 0u32, 254u32, x29);
									t162[j] = t164;
								}
								t160 = core::mem::transmute::<[u32; 16], R<1>>(t162);
							} else {
								let t165 = ia74b283322bfa4b0(l, lid0, t159, 0u32, 254u32, x29);
								t160 = splat(t165);
							}
							x33 = R([vbslq_u32(t159[0], t160[0], x33[0])]);
						}
					}
					let t166: R<1> = R([vbicq_u32(t135[0], t142[0])]);
					if any(&t166) {
						let t167: R<1> = R([vceqq_u32(x32[0], t122[0])]);
						let t168: R<1> = R([vandq_u32(t166[0], t167[0])]);
						{
							res = R([vbslq_u32(t168[0], t122[0], res[0])]);
							live = R([vbicq_u32(live[0], t168[0])]);
						}
						let t169: R<1> = R([vbicq_u32(t166[0], t167[0])]);
						if any(&t169) {
							let t170: R<1> = R([vceqq_u32(x32[0], t7[0])]);
							let t171: R<1> = R([vandq_u32(t169[0], t170[0])]);
							{
								res = R([vbslq_u32(t171[0], t52[0], res[0])]);
								live = R([vbicq_u32(live[0], t171[0])]);
							}
						}
					}
					let t172: R<1> = R([vandq_u32(t135[0], live[0])]);
					if any(&t172) {
						let t173: R<1> = R([vceqq_u32(x32[0], t48[0])]);
						let t174: R<1> = R([vceqq_u32(x32[0], t117[0])]);
						let t175: R<1> = R([vorrq_u32(t173[0], t174[0])]);
						let t176: R<1> = R([vandq_u32(t172[0], t175[0])]);
						{
							let t177 = splat(1u32.wrapping_shl(x29 as u32));
							let t178: R<1> = R([vorrq_u32(x28[0], t177[0])]);
							x28 = R([vbslq_u32(t176[0], t178[0], x28[0])]);
						}
						let t179: R<1> = R([vmulq_u32(t48[0], x34[0])]);
						let t180: R<1> = R([vaddq_u32(x4[0], t179[0])]);
						let t181 = words1(t180);
						stj_u32(t172, x32, |j| (x1 as *mut u8).add(t181[j] as usize * 1));
						let t182: R<1> = R([vaddq_u32(x34[0], t8[0])]);
						let t183: R<1> = R([vmulq_u32(t48[0], t182[0])]);
						let t184: R<1> = R([vaddq_u32(x4[0], t183[0])]);
						let t185 = words1(t184);
						stj_u32(t172, x33, |j| (x1 as *mut u8).add(t185[j] as usize * 1));
						let t186: R<1> = R([x31[0]]);
						let t187: R<1> = R([vaddq_u32(x34[0], t9[0])]);
						let t188: R<1> = R([vmulq_u32(t48[0], t187[0])]);
						let t189: R<1> = R([vaddq_u32(x4[0], t188[0])]);
						let t190 = words1(t189);
						stj_u32(t172, t186, |j| (x1 as *mut u8).add(t190[j] as usize * 1));
						let t191 = shr64(x31, 32u64 as u32);
						let t192: R<1> = R([t191[0]]);
						let t193: R<1> = R([vaddq_u32(x34[0], t107[0])]);
						let t194: R<1> = R([vmulq_u32(t48[0], t193[0])]);
						let t195: R<1> = R([vaddq_u32(x4[0], t194[0])]);
						let t196 = words1(t195);
						stj_u32(t172, t192, |j| (x1 as *mut u8).add(t196[j] as usize * 1));
					}
				}
				let t197: R<1> = R([vandq_u32(t127[0], live[0])]);
				let t198 = x29;
				x29 = x29.wrapping_add(1u32);
				t127 = R([vandq_u32(t127[0], live[0])]);
			}
			let t199: R<1> = R([vandq_u32(t93[0], live[0])]);
			if any(&t199) {
				let t200: R<1> = R([vaddq_u32(x24[0], t96[0])]);
				let t201: R<1> = R([vmulq_u32(t48[0], t200[0])]);
				let t202: R<1> = R([vaddq_u32(x4[0], t201[0])]);
				let t203 = words1(t202);
				stj_u32(t199, x28, |j| (x1 as *mut u8).add(t203[j] as usize * 1));
				let t204: R<1> = R([vmulq_u32(t48[0], x23[0])]);
				let t205: R<1> = R([vaddq_u32(t52[0], t204[0])]);
				let t206: R<1> = R([vaddq_u32(x24[0], t205[0])]);
				x24 = R([vbslq_u32(t199[0], t206[0], x24[0])]);
				x25 = R([vbslq_u32(t199[0], t8[0], x25[0])]);
				let t207 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x26 = R([vbslq_u32(t199[0], t207[0], x26[0])]);
			}
		}
		if any(&live) {
			x36 = 0u32;
			let mut t208 = live;
			loop {
				let t209 = splat(x36);
				let t210: R<1> = R([vcltq_u32(t209[0], x16[0])]);
				t208 = R([vandq_u32(t208[0], t210[0])]);
				if !any(&t208) { break; }
				x37 = t1;
				let t211: R<1> = R([vcneq_u32(x14[0], t1[0])]);
				let t212: R<1> = R([vandq_u32(vdupq_n_u32(if x36 == 0u32 { u32::MAX } else { 0 }), t211[0])]);
				let t213: R<1> = R([vandq_u32(t208[0], t212[0])]);
				{
					x37 = R([vbslq_u32(t213[0], x15[0], x37[0])]);
				}
				let t214: R<1> = R([vbicq_u32(t208[0], t212[0])]);
				if any(&t214) {
					let t215: R<1> = R([vcneq_u32(x14[0], t1[0])]);
					let t216: R<1> = R([vorrq_u32(vdupq_n_u32(if x36 > 0u32 { u32::MAX } else { 0 }), t215[0])]);
					x38 = R([vorrq_u32(t216[0], x22[0])]);
					x39 = 0u32;
					let mut t217 = t214;
					loop {
						let t218 = splat(x39);
						let t219: R<1> = R([vcltq_u32(t218[0], x16[0])]);
						let t220: R<1> = R([vceqq_u32(x37[0], t1[0])]);
						let t221: R<1> = R([vandq_u32(t219[0], t220[0])]);
						let t222: R<1> = R([vandq_u32(t221[0], x38[0])]);
						t217 = R([vandq_u32(t217[0], t222[0])]);
						if !any(&t217) { break; }
						let t223 = shr64(x27, (x39 as u64) as u32);
						let t224: R<1> = R([vandq_u32(t223[0], t8[0])]);
						let t225 = eq64(cat_w(t224, Z1), splat64(0u64));
						let t226: R<1> = R([vandq_u32(t217[0], t225[0])]);
						let mut t227: R<1> = t225;
						if any(&t226) {
							let t228 = splat(x39);
							let t229 = i1f6f9faa6080ea1b(l, lid0, t226, x0, x8, x9, t228);
							let t230 = i02cc857991aa74d6(l, lid0, t226, x0, x1, x4, x24, x8, x9, t229, x11, x22, x10);
							t227 = R([vbslq_u32(t226[0], t230[0], t227[0])]);
						}
						let t231: R<1> = R([vandq_u32(t217[0], t227[0])]);
						{
							let t232 = splat(x39);
							x37 = R([vbslq_u32(t231[0], t232[0], x37[0])]);
						}
						let t233: R<1> = R([vandq_u32(t217[0], live[0])]);
						let t234 = x39;
						x39 = x39.wrapping_add(1u32);
					}
					x40 = R([vcneq_u32(x37[0], t1[0])]);
					x41 = 0u32;
					let mut t235 = t214;
					loop {
						let t236 = bits(&t235);
						if t236.count_ones() <= 2 {
							let mut t237 = t236;
							while t237 != 0 {
								let j = t237.trailing_zeros() as usize;
								t237 &= t237 - 1;
								let t238 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
								let mut x16_j: u32 = t238[j];
								let t239 = core::mem::transmute::<R<2>, [u32; 32]>(x27);
								let mut x27_j: u64 = (t239[16 + j] as u64) << 32 | t239[j] as u64;
								let t240 = core::mem::transmute::<R<1>, [u32; 16]>(x37);
								let mut x37_j: u32 = t240[j];
								let mut x41_j: u32 = x41;
								loop {
									let mut t241: bool = x41_j < x16_j;
									if t241 {
										t241 = x37_j == 4294967295u32;
									}
									if !t241 { break; }
									if (((((x27_j).wrapping_shr((((x41_j) as u64)) as u32)) & (1u64))) == (0u64)) {
										x37_j = x41_j;
									}
									let t242 = x41_j;
									x41_j = x41_j.wrapping_add(1u32);
								}
								let mut t243 = words1(x37);
								t243[j] = x37_j as u32;
								x37 = regs1(t243);
							}
							break;
						}
						let t244 = splat(x41);
						let t245: R<1> = R([vcltq_u32(t244[0], x16[0])]);
						let t246: R<1> = R([vceqq_u32(x37[0], t1[0])]);
						let t247: R<1> = R([vandq_u32(t245[0], t246[0])]);
						t235 = R([vandq_u32(t235[0], t247[0])]);
						if !any(&t235) { break; }
						let t248 = shr64(x27, (x41 as u64) as u32);
						let t249: R<1> = R([vandq_u32(t248[0], t8[0])]);
						let t250 = eq64(cat_w(t249, Z1), splat64(0u64));
						let t251: R<1> = R([vandq_u32(t235[0], t250[0])]);
						{
							let t252 = splat(x41);
							x37 = R([vbslq_u32(t251[0], t252[0], x37[0])]);
						}
						let t253: R<1> = R([vandq_u32(t235[0], live[0])]);
						let t254 = x41;
						x41 = x41.wrapping_add(1u32);
					}
					let t255: R<1> = R([vcneq_u32(x37[0], t1[0])]);
					let t256 = splat(if x7 { u32::MAX } else { 0 });
					let t257: R<1> = R([vandq_u32(t255[0], t256[0])]);
					let t258: R<1> = R([vmvnq_u32(x40[0])]);
					let t259: R<1> = R([vandq_u32(t257[0], t258[0])]);
					let t260: R<1> = R([vandq_u32(t214[0], t259[0])]);
					if any(&t260) {
						let t261 = i1f6f9faa6080ea1b(l, lid0, t260, x0, x8, x9, x37);
						let t262 = splat(a2);
						x42 = i35c2d45e0abb7129(l, lid0, t260, t5, t262, t261, t48);
						let t263 = ne64(x42, x12);
						let t264 = ne64(x42, x13);
						let t265: R<1> = R([vandq_u32(t263[0], t264[0])]);
						let t266: R<1> = R([vandq_u32(t260[0], t265[0])]);
						if any(&t266) {
							x37 = R([vbslq_u32(t266[0], t1[0], x37[0])]);
							x43 = 0u32;
							let mut t267 = t266;
							loop {
								let t268: R<1> = R([vceqq_u32(x37[0], t1[0])]);
								let t269: R<1> = R([vandq_u32(vdupq_n_u32(if x43 < 64u32 { u32::MAX } else { 0 }), t268[0])]);
								t267 = R([vandq_u32(t267[0], t269[0])]);
								if !any(&t267) { break; }
								let t270 = splat(x43);
								let t271: R<1> = R([vaddq_u32(x6[0], t270[0])]);
								let t272 = ix_on(t267, t271);
								x44 = ld_u8(x5 as *const u8, t272, 1);
								let t273: R<1> = R([vcltq_u32(x44[0], x16[0])]);
								let mut t274 = Z2;
								let t275: R<1> = R([vandq_u32(t267[0], t273[0])]);
								let t276: R<1> = R([vbicq_u32(t267[0], t273[0])]);
								if any(&t275) {
									let t277 = i1f6f9faa6080ea1b(l, lid0, t275, x0, x8, x9, x44);
									let t278 = i35c2d45e0abb7129(l, lid0, t275, t5, t262, t277, t48);
									t274 = R(core::array::from_fn(|r| vbslq_u32(t275[0], t278[r], t274[r])));
								}
								{
									t274 = R(core::array::from_fn(|r| vbslq_u32(t276[0], x12[r], t274[r])));
								}
								x45 = t274;
								let t279: R<1> = R([vcltq_u32(x44[0], x16[0])]);
								let t280: R<1> = R([x44[0]]);
								let t281 = shrv64(x27, t280);
								let t282: R<1> = R([vandq_u32(t281[0], t8[0])]);
								let t283 = eq64(cat_w(t282, Z1), splat64(0u64));
								let t284: R<1> = R([vandq_u32(t279[0], t283[0])]);
								let t285 = ne64(x45, x12);
								let t286: R<1> = R([vandq_u32(t284[0], t285[0])]);
								let t287 = ne64(x45, x13);
								let t288: R<1> = R([vandq_u32(t286[0], t287[0])]);
								let t289: R<1> = R([vandq_u32(t267[0], t288[0])]);
								{
									x37 = R([vbslq_u32(t289[0], x44[0], x37[0])]);
								}
								let t290: R<1> = R([vandq_u32(t267[0], live[0])]);
								let t291 = x43;
								x43 = x43.wrapping_add(1u32);
							}
						}
					}
				}
				let t292: R<1> = R([x37[0]]);
				let t293 = shlv64(splat64(1u64), t292);
				x27 = x27 | t293;
				x46 = i1f6f9faa6080ea1b(l, lid0, t208, x0, x8, x9, x37);
				x47 = i7d19448374910ed6(l, lid0, t208, x0, x46);
				x48 = i4482cd6f36c0d1a2(l, lid0, t208, x0, x46);
				let t294 = splat(a2);
				x49 = i35c2d45e0abb7129(l, lid0, t208, t5, t294, x46, t48);
				let t295 = splat(5u32);
				x50 = i35c2d45e0abb7129(l, lid0, t208, t5, t294, x46, t295);
				x51 = i99e731213a8d11a0(l, lid0, t208, x0, x8, x9, x47, x48);
				let t296: R<1> = R([vcneq_u32(x14[0], t1[0])]);
				x52 = R([vandq_u32(vdupq_n_u32(if x36 == 0u32 { u32::MAX } else { 0 }), t296[0])]);
				let t297: R<1> = R([vceqq_u32(x14[0], t1[0])]);
				let t298 = eq64(x49, x12);
				let t299: R<1> = R([vorrq_u32(t297[0], t298[0])]);
				let mut t300 = Z1;
				let t301: R<1> = R([vandq_u32(t208[0], t299[0])]);
				let t302: R<1> = R([vbicq_u32(t208[0], t299[0])]);
				{
					t300 = R([vbslq_u32(t301[0], t7[0], t300[0])]);
				}
				{
					let mut t303 = Z1;
					let t304: R<1> = R([vandq_u32(t302[0], x52[0])]);
					let t305: R<1> = R([vbicq_u32(t302[0], x52[0])]);
					{
						t303 = R([vbslq_u32(t304[0], t9[0], t303[0])]);
					}
					{
						let t306: R<1> = R([vcltq_u32(x37[0], x15[0])]);
						let mut t307 = Z1;
						let t308: R<1> = R([vandq_u32(t305[0], t306[0])]);
						let t309: R<1> = R([vbicq_u32(t305[0], t306[0])]);
						{
							t307 = R([vbslq_u32(t308[0], t48[0], t307[0])]);
						}
						{
							let t310 = splat(3u32);
							t307 = R([vbslq_u32(t309[0], t310[0], t307[0])]);
						}
						t303 = R([vbslq_u32(t305[0], t307[0], t303[0])]);
					}
					t300 = R([vbslq_u32(t302[0], t303[0], t300[0])]);
				}
				x53 = t300;
				x54 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x55 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x56 = 0u32;
				let mut t311 = t208;
				loop {
					let t312 = splat(x56);
					let t313: R<1> = R([vcltq_u32(t312[0], x51[0])]);
					t311 = R([vandq_u32(t311[0], t313[0])]);
					if !any(&t311) { break; }
					let t314 = splat(x56);
					x57 = i1ac46c522e7e2786(l, lid0, t311, x0, x8, x9, x47, x48, t314);
					let t315: R<1> = R([vceqq_u32(x57[0], t1[0])]);
					let t316: R<1> = R([vandq_u32(t311[0], t315[0])]);
					{
						res = R([vbslq_u32(t316[0], t52[0], res[0])]);
						live = R([vbicq_u32(live[0], t316[0])]);
					}
					let t317: R<1> = R([vandq_u32(t311[0], live[0])]);
					if any(&t317) {
						let t318 = cat_w(lo(x57), Z1);
						x59 = i8fd512b52c413f74(l, lid0, t317, x0, x8, t318, &mut x58);
						let t319: R<1> = R([vceqq_u32(x59[0], t7[0])]);
						let t320: R<1> = R([vandq_u32(t317[0], t319[0])]);
						{
							res = R([vbslq_u32(t320[0], t52[0], res[0])]);
							live = R([vbicq_u32(live[0], t320[0])]);
						}
						let t321: R<1> = R([vandq_u32(t317[0], live[0])]);
						if any(&t321) {
							let t322: R<1> = R([vceqq_u32(x59[0], t8[0])]);
							let t323: R<1> = R([vandq_u32(t321[0], t322[0])]);
							let mut t324: R<1> = t322;
							if any(&t323) {
								let t325: R<1>;
								let t326 = bits(&t323);
								if t326.count_ones() <= 2 {
									let t327 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t328 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
									let t329 = core::mem::transmute::<R<2>, [u32; 32]>(x58);
									let mut t330 = [0u32; 16];
									let mut t331 = t326;
									while t331 != 0 {
										let j = t331.trailing_zeros() as usize;
										t331 &= t331 - 1;
										let t332 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t327[j], t328[j], ((t329[16 + j] as u64) << 32 | t329[j] as u64) as i64);
										t330[j] = t332;
									}
									t325 = core::mem::transmute::<[u32; 16], R<1>>(t330);
								} else {
									t325 = ib4ba6d4e10d9f135(l, lid0, t323, x1, x4, x24, x58);
								}
								let t333: R<1> = R([vceqq_u32(t325[0], t1[0])]);
								t324 = R([vbslq_u32(t323[0], t333[0], t324[0])]);
							}
							let t334: R<1> = R([vandq_u32(t321[0], t324[0])]);
							{
								let t335 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x54 = R([vbslq_u32(t334[0], t335[0], x54[0])]);
							}
							let t336 = splat(6u32);
							let t337: R<1> = R([vceqq_u32(x59[0], t336[0])]);
							let t338: R<1> = R([vandq_u32(t321[0], t337[0])]);
							{
								let t339 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x55 = R([vbslq_u32(t338[0], t339[0], x55[0])]);
							}
						}
					}
					let t340: R<1> = R([vandq_u32(t311[0], live[0])]);
					let t341 = x56;
					x56 = x56.wrapping_add(1u32);
					t311 = R([vandq_u32(t311[0], live[0])]);
				}
				let t342: R<1> = R([vandq_u32(t208[0], live[0])]);
				if any(&t342) {
					let t343 = eq64(x49, x12);
					let mut t344 = Z1;
					let t345: R<1> = R([vandq_u32(t342[0], t343[0])]);
					let t346: R<1> = R([vbicq_u32(t342[0], t343[0])]);
					{
						t344 = R([vbslq_u32(t345[0], t1[0], t344[0])]);
					}
					if any(&t346) {
						let t347: R<1>;
						let t348 = bits(&t346);
						if t348.count_ones() <= 2 {
							let t349 = core::mem::transmute::<R<2>, [u32; 32]>(x50);
							let t350 = core::mem::transmute::<R<1>, [u32; 16]>(x51);
							let mut t351 = [0u32; 16];
							let mut t352 = t348;
							while t352 != 0 {
								let j = t352.trailing_zeros() as usize;
								t352 &= t352 - 1;
								let t353 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t349[16 + j] as u64) << 32 | t349[j] as u64) as i64, t350[j]);
								t351[j] = t353;
							}
							t347 = core::mem::transmute::<[u32; 16], R<1>>(t351);
						} else {
							let t354 = splat64(x1 as usize as u64);
							t347 = i038018cbe473ba35(l, lid0, t346, t354, x50, x51);
						}
						t344 = R([vbslq_u32(t346[0], t347[0], t344[0])]);
					}
					x60 = t344;
					x63 = t7;
					let t355 = eq64(x49, x12);
					let t356: R<1> = R([vandq_u32(t342[0], t355[0])]);
					if any(&t356) {
						x64 = t1;
						x65 = 0u32;
						let mut t357 = t356;
						loop {
							let t358: R<1> = R([vceqq_u32(x64[0], t1[0])]);
							let t359: R<1> = R([vandq_u32(vdupq_n_u32(if x65 < 6u32 { u32::MAX } else { 0 }), t358[0])]);
							t357 = R([vandq_u32(t357[0], t359[0])]);
							if !any(&t357) { break; }
							let t360: R<2>;
							let t361 = bits(&t357);
							if t361.count_ones() <= 2 {
								let mut t362 = [0u32; 32];
								let mut t363 = t361;
								while t363 != 0 {
									let j = t363.trailing_zeros() as usize;
									t363 &= t363 - 1;
									let t364 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x65));
									let t365: u64 = t364 as u64;
									t362[j] = t365 as u32;
									t362[16 + j] = (t365 >> 32) as u32;
								}
								t360 = core::mem::transmute::<[u32; 32], R<2>>(t362);
							} else {
								let t366 = i33c18fc931fb820f(l, lid0, t357, x1, 7u32.wrapping_add(x65));
								t360 = splat64(t366 as u64);
							}
							let t367 = ne64(t360, splat64(0i64 as u64));
							let t368: R<1> = R([vandq_u32(t357[0], t367[0])]);
							let mut t369: R<1> = t367;
							if any(&t368) {
								let t370: R<2>;
								let t371 = bits(&t368);
								if t371.count_ones() <= 2 {
									let mut t372 = [0u32; 32];
									let mut t373 = t371;
									while t373 != 0 {
										let j = t373.trailing_zeros() as usize;
										t373 &= t373 - 1;
										let t374 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x65));
										let t375: u64 = t374 as u64;
										t372[j] = t375 as u32;
										t372[16 + j] = (t375 >> 32) as u32;
									}
									t370 = core::mem::transmute::<[u32; 32], R<2>>(t372);
								} else {
									let t376 = i33c18fc931fb820f(l, lid0, t368, x1, 7u32.wrapping_add(x65));
									t370 = splat64(t376 as u64);
								}
								let t377 = eq64(t370, x50);
								t369 = R([vbslq_u32(t368[0], t377[0], t369[0])]);
							}
							let t378: R<1> = R([vandq_u32(t357[0], t369[0])]);
							{
								let t379 = splat(x65);
								x64 = R([vbslq_u32(t378[0], t379[0], x64[0])]);
							}
							let t380: R<1> = R([vandq_u32(t357[0], live[0])]);
							let t381 = x65;
							x65 = x65.wrapping_add(1u32);
						}
						let t382: R<1> = R([vceqq_u32(x64[0], t1[0])]);
						let t383: R<1> = R([vandq_u32(t356[0], t382[0])]);
						{
							let t384 = splat(7u32);
							res = R([vbslq_u32(t383[0], t384[0], res[0])]);
							live = R([vbicq_u32(live[0], t383[0])]);
						}
						let t385: R<1> = R([vandq_u32(t356[0], live[0])]);
						if any(&t385) {
							let t386: R<1> = R([vorrq_u32(x54[0], x55[0])]);
							let t387: R<1> = R([vandq_u32(t385[0], t386[0])]);
							{
								res = R([vbslq_u32(t387[0], t295[0], res[0])]);
								live = R([vbicq_u32(live[0], t387[0])]);
							}
							let t388: R<1> = R([vandq_u32(t385[0], live[0])]);
							if any(&t388) {
								x61 = R([vbslq_u32(t388[0], t295[0], x61[0])]);
								x62 = R([vbslq_u32(t388[0], x64[0], x62[0])]);
							}
						}
					}
					let t389: R<1> = R([vbicq_u32(t342[0], t355[0])]);
					if any(&t389) {
						let t390 = eq64(x49, x13);
						let t391: R<1> = R([vandq_u32(t389[0], t390[0])]);
						if any(&t391) {
							let t392: R<1> = R([vmvnq_u32(x52[0])]);
							let t393: R<1> = R([vandq_u32(t392[0], x54[0])]);
							let t394: R<1> = R([vandq_u32(t391[0], t393[0])]);
							{
								res = R([vbslq_u32(t394[0], t48[0], res[0])]);
								live = R([vbicq_u32(live[0], t394[0])]);
							}
							let t395: R<1> = R([vandq_u32(t391[0], live[0])]);
							if any(&t395) {
								let mut t396 = Z1;
								let t397: R<1> = R([vandq_u32(t395[0], x52[0])]);
								let t398: R<1> = R([vbicq_u32(t395[0], x52[0])]);
								{
									t396 = R([vbslq_u32(t397[0], t8[0], t396[0])]);
								}
								{
									t396 = R([vbslq_u32(t398[0], t48[0], t396[0])]);
								}
								x61 = R([vbslq_u32(t395[0], t396[0], x61[0])]);
								let t399: R<1> = R([vceqq_u32(x60[0], t1[0])]);
								let mut t400 = Z1;
								let t401: R<1> = R([vandq_u32(t395[0], t399[0])]);
								let t402: R<1> = R([vbicq_u32(t395[0], t399[0])]);
								{
									let t403 = splat(255u32);
									t400 = R([vbslq_u32(t401[0], t403[0], t400[0])]);
								}
								{
									t400 = R([vbslq_u32(t402[0], x60[0], t400[0])]);
								}
								x62 = R([vbslq_u32(t395[0], t400[0], x62[0])]);
								x63 = R([vbslq_u32(t395[0], t8[0], x63[0])]);
							}
						}
						let t404: R<1> = R([vbicq_u32(t389[0], t390[0])]);
						if any(&t404) {
							let t405: R<1> = R([vmvnq_u32(x11[0])]);
							let t406: R<1> = R([vandq_u32(x55[0], t405[0])]);
							let t407: R<1> = R([vmvnq_u32(x22[0])]);
							let t408: R<1> = R([vandq_u32(t406[0], t407[0])]);
							let t409: R<1> = R([vorrq_u32(x54[0], t408[0])]);
							let t410: R<1> = R([vbicq_u32(t404[0], t409[0])]);
							let mut t411: R<1> = t409;
							if any(&t410) {
								let t412: R<1> = R([vmvnq_u32(x11[0])]);
								let t413: R<1> = R([vandq_u32(t410[0], t412[0])]);
								let mut t414: R<1> = t412;
								if any(&t413) {
									let t415 = eq64(x50, x10);
									let t416: R<1> = R([vbicq_u32(t413[0], t415[0])]);
									let mut t417: R<1> = t415;
									if any(&t416) {
										let t418 = ia1123f684fd932c7(l, lid0, t416, x0, x50);
										t417 = R([vbslq_u32(t416[0], t418[0], t417[0])]);
									}
									t414 = R([vbslq_u32(t413[0], t417[0], t414[0])]);
								}
								t411 = R([vbslq_u32(t410[0], t414[0], t411[0])]);
							}
							x66 = t411;
							let t419: R<1> = R([vandq_u32(x66[0], x26[0])]);
							let t420: R<1> = R([vorrq_u32(x52[0], t419[0])]);
							let mut t421 = Z1;
							let t422: R<1> = R([vandq_u32(t404[0], t420[0])]);
							let t423: R<1> = R([vbicq_u32(t404[0], t420[0])]);
							{
								t421 = R([vbslq_u32(t422[0], t8[0], t421[0])]);
							}
							{
								let mut t424 = Z1;
								let t425: R<1> = R([vandq_u32(t423[0], x66[0])]);
								let t426: R<1> = R([vbicq_u32(t423[0], x66[0])]);
								{
									t424 = R([vbslq_u32(t425[0], t9[0], t424[0])]);
								}
								{
									let t427 = splat(3u32);
									t424 = R([vbslq_u32(t426[0], t427[0], t424[0])]);
								}
								t421 = R([vbslq_u32(t423[0], t424[0], t421[0])]);
							}
							x61 = R([vbslq_u32(t404[0], t421[0], x61[0])]);
							let t428: R<1> = R([vceqq_u32(x60[0], t1[0])]);
							let mut t429 = Z1;
							let t430: R<1> = R([vandq_u32(t404[0], t428[0])]);
							let t431: R<1> = R([vbicq_u32(t404[0], t428[0])]);
							{
								let t432 = splat(255u32);
								t429 = R([vbslq_u32(t430[0], t432[0], t429[0])]);
							}
							{
								t429 = R([vbslq_u32(t431[0], x60[0], t429[0])]);
							}
							x62 = R([vbslq_u32(t404[0], t429[0], x62[0])]);
						}
					}
					let t433: R<1> = R([vandq_u32(t342[0], live[0])]);
					if any(&t433) {
						x67 = t1;
						x68 = splat(255u32);
						let t434: R<1> = R([vceqq_u32(x61[0], t8[0])]);
						let t435: R<1> = R([vceqq_u32(x61[0], t9[0])]);
						let t436: R<1> = R([vorrq_u32(t434[0], t435[0])]);
						let t437: R<1> = R([vandq_u32(t433[0], t436[0])]);
						if any(&t437) {
							let t438: R<1> = R([vceqq_u32(x60[0], t1[0])]);
							let mut t439 = Z1;
							let t440: R<1> = R([vandq_u32(t437[0], t438[0])]);
							let t441: R<1> = R([vbicq_u32(t437[0], t438[0])]);
							{
								t439 = R([vbslq_u32(t440[0], t1[0], t439[0])]);
							}
							if any(&t441) {
								let t442: R<1>;
								let t443 = bits(&t441);
								if t443.count_ones() <= 2 {
									let t444 = core::mem::transmute::<R<1>, [u32; 16]>(x60);
									let mut t445 = [0u32; 16];
									let mut t446 = t443;
									while t446 != 0 {
										let j = t446.trailing_zeros() as usize;
										t446 &= t446 - 1;
										let t447 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t444[j]);
										t445[j] = t447;
									}
									t442 = core::mem::transmute::<[u32; 16], R<1>>(t445);
								} else {
									t442 = i353605ab1b6da8e1(l, lid0, t441, x60);
								}
								t439 = R([vbslq_u32(t441[0], t442[0], t439[0])]);
							}
							x69 = t439;
							x70 = t1;
							let t448: R<1> = R([vcneq_u32(x69[0], t1[0])]);
							let t449: R<1> = R([vandq_u32(t437[0], t448[0])]);
							if any(&t449) {
								x71 = i1ac46c522e7e2786(l, lid0, t449, x0, x8, x9, x47, x48, x69);
								let t450: R<1> = R([vcneq_u32(x71[0], t1[0])]);
								let t451: R<1> = R([vandq_u32(t449[0], t450[0])]);
								let mut t452: R<1> = t450;
								if any(&t451) {
									let t453 = cat_w(lo(x71), Z1);
									let t454 = i8fd512b52c413f74(l, lid0, t451, x0, x8, t453, &mut x72);
									let t455: R<1> = R([vceqq_u32(t454[0], t8[0])]);
									t452 = R([vbslq_u32(t451[0], t455[0], t452[0])]);
								}
								let t456: R<1> = R([vandq_u32(t449[0], t452[0])]);
								if any(&t456) {
									let t457: R<1>;
									let t458 = bits(&t456);
									if t458.count_ones() <= 2 {
										let t459 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t460 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
										let t461 = core::mem::transmute::<R<2>, [u32; 32]>(x72);
										let mut t462 = [0u32; 16];
										let mut t463 = t458;
										while t463 != 0 {
											let j = t463.trailing_zeros() as usize;
											t463 &= t463 - 1;
											let t464 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t459[j], t460[j], ((t461[16 + j] as u64) << 32 | t461[j] as u64) as i64);
											t462[j] = t464;
										}
										t457 = core::mem::transmute::<[u32; 16], R<1>>(t462);
									} else {
										t457 = ib4ba6d4e10d9f135(l, lid0, t456, x1, x4, x24, x72);
									}
									x73 = t457;
									let t465: R<1> = R([vcneq_u32(x73[0], t1[0])]);
									let t466: R<1> = R([vandq_u32(t456[0], t465[0])]);
									if any(&t466) {
										let t467: R<1> = R([vaddq_u32(x73[0], t8[0])]);
										let t468: R<1> = R([vmulq_u32(t48[0], t467[0])]);
										let t469: R<1> = R([vaddq_u32(x4[0], t468[0])]);
										let t470 = ix_on(t466, t469);
										x74 = ld_u32(x1 as *const u8, t470, 1);
										let t471: R<1>;
										let t472 = bits(&t466);
										if t472.count_ones() <= 2 {
											let t473 = core::mem::transmute::<R<1>, [u32; 16]>(x74);
											let mut t474 = [0u32; 16];
											let mut t475 = t472;
											while t475 != 0 {
												let j = t475.trailing_zeros() as usize;
												t475 &= t475 - 1;
												let t476 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t473[j]);
												t474[j] = t476;
											}
											t471 = core::mem::transmute::<[u32; 16], R<1>>(t474);
										} else {
											t471 = i417e6678c131dda1(l, lid0, t466, x74);
										}
										let t477 = splat(6u32);
										let t478: R<1> = R([vcltq_u32(t471[0], t477[0])]);
										let t479: R<1> = R([vandq_u32(t466[0], t478[0])]);
										let mut t480: R<1> = t478;
										if any(&t479) {
											let t481: R<1>;
											let t482 = bits(&t479);
											if t482.count_ones() <= 2 {
												let t483 = core::mem::transmute::<R<1>, [u32; 16]>(x74);
												let mut t484 = [0u32; 16];
												let mut t485 = t482;
												while t485 != 0 {
													let j = t485.trailing_zeros() as usize;
													t485 &= t485 - 1;
													let t486 = iacc2235152d60125(l, lid0, splat(u32::MAX), t483[j]);
													t484[j] = t486;
												}
												t481 = core::mem::transmute::<[u32; 16], R<1>>(t484);
											} else {
												t481 = i8befe95a94bef25a(l, lid0, t479, x74);
											}
											let t487: R<1>;
											let t488 = bits(&t479);
											if t488.count_ones() <= 2 {
												let t489 = core::mem::transmute::<R<1>, [u32; 16]>(x74);
												let mut t490 = [0u32; 16];
												let mut t491 = t488;
												while t491 != 0 {
													let j = t491.trailing_zeros() as usize;
													t491 &= t491 - 1;
													let t492 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t489[j]);
													t490[j] = t492;
												}
												t487 = core::mem::transmute::<[u32; 16], R<1>>(t490);
											} else {
												t487 = i417e6678c131dda1(l, lid0, t479, x74);
											}
											let t493: R<1>;
											let t494 = bits(&t479);
											if t494.count_ones() <= 2 {
												let t495 = core::mem::transmute::<R<1>, [u32; 16]>(t487);
												let mut t496 = [0u32; 16];
												let mut t497 = t494;
												while t497 != 0 {
													let j = t497.trailing_zeros() as usize;
													t497 &= t497 - 1;
													let t498 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t495[j]);
													t496[j] = t498;
												}
												t493 = core::mem::transmute::<[u32; 16], R<1>>(t496);
											} else {
												t493 = i353605ab1b6da8e1(l, lid0, t479, t487);
											}
											let t499: R<1> = R([vceqq_u32(t481[0], t493[0])]);
											t480 = R([vbslq_u32(t479[0], t499[0], t480[0])]);
										}
										let t500: R<1> = R([vandq_u32(t466[0], t480[0])]);
										{
											x70 = R([vbslq_u32(t500[0], x74[0], x70[0])]);
										}
									}
								}
							}
							let t501: R<1> = R([vcneq_u32(x70[0], t1[0])]);
							let t502: R<1> = R([vandq_u32(t437[0], t501[0])]);
							{
								let t503: R<1>;
								let t504 = bits(&t502);
								if t504.count_ones() <= 2 {
									let t505 = core::mem::transmute::<R<1>, [u32; 16]>(x70);
									let mut t506 = [0u32; 16];
									let mut t507 = t504;
									while t507 != 0 {
										let j = t507.trailing_zeros() as usize;
										t507 &= t507 - 1;
										let t508 = i7e6f951f51af87ab(l, lid0, splat(u32::MAX), t505[j]);
										t506[j] = t508;
									}
									t503 = core::mem::transmute::<[u32; 16], R<1>>(t506);
								} else {
									t503 = iede3aa064b7dd162(l, lid0, t502, x70);
								}
								x68 = R([vbslq_u32(t502[0], t503[0], x68[0])]);
							}
							let t509: R<1> = R([vbicq_u32(t437[0], t501[0])]);
							{
								let t510 = splat(6u32);
								let t511: R<1> = R([vceqq_u32(x60[0], t510[0])]);
								let t512: R<1> = R([vandq_u32(x11[0], t511[0])]);
								let t513: R<1> = R([vmvnq_u32(t512[0])]);
								let t514: R<1> = R([vorrq_u32(t513[0], x52[0])]);
								let t515: R<1> = R([vandq_u32(t509[0], t514[0])]);
								{
									x67 = R([vbslq_u32(t515[0], x25[0], x67[0])]);
									x68 = R([vbslq_u32(t515[0], x25[0], x68[0])]);
									let t516 = x25;
									x25 = R([vsubq_u32(x25[0], t515[0])]);
								}
							}
						}
						let t517: R<1> = R([vmulq_u32(t48[0], x24[0])]);
						let t518: R<1> = R([vaddq_u32(x4[0], t517[0])]);
						let t519 = words1(t518);
						stj_u32(t433, x61, |j| (x1 as *mut u8).add(t519[j] as usize * 1));
						let t520: R<1> = R([x50[0]]);
						let t521: R<1> = R([vaddq_u32(x24[0], t8[0])]);
						let t522: R<1> = R([vmulq_u32(t48[0], t521[0])]);
						let t523: R<1> = R([vaddq_u32(x4[0], t522[0])]);
						let t524 = words1(t523);
						stj_u32(t433, t520, |j| (x1 as *mut u8).add(t524[j] as usize * 1));
						let t525: R<1> = R([vaddq_u32(x24[0], t9[0])]);
						let t526: R<1> = R([vmulq_u32(t48[0], t525[0])]);
						let t527: R<1> = R([vaddq_u32(x4[0], t526[0])]);
						let t528 = words1(t527);
						stj_u32(t433, x51, |j| (x1 as *mut u8).add(t528[j] as usize * 1));
						let t529: R<1> = R([vshlq_u32(x53[0], vdupq_n_s32((8u32 & 31) as i32))]);
						let t530: R<1> = R([vorrq_u32(x62[0], t529[0])]);
						let t531: R<1> = R([vshlq_u32(x63[0], vdupq_n_s32((16u32 & 31) as i32))]);
						let t532: R<1> = R([vorrq_u32(t530[0], t531[0])]);
						let t533 = splat(3u32);
						let t534: R<1> = R([vaddq_u32(x24[0], t533[0])]);
						let t535: R<1> = R([vmulq_u32(t48[0], t534[0])]);
						let t536: R<1> = R([vaddq_u32(x4[0], t535[0])]);
						let t537 = words1(t536);
						stj_u32(t433, t532, |j| (x1 as *mut u8).add(t537[j] as usize * 1));
						let t538: R<1> = R([x47[0]]);
						let t539: R<1> = R([vaddq_u32(x24[0], t48[0])]);
						let t540: R<1> = R([vmulq_u32(t48[0], t539[0])]);
						let t541: R<1> = R([vaddq_u32(x4[0], t540[0])]);
						let t542 = words1(t541);
						stj_u32(t433, t538, |j| (x1 as *mut u8).add(t542[j] as usize * 1));
						let t543: R<1> = R([x48[0]]);
						let t544: R<1> = R([vaddq_u32(x24[0], t295[0])]);
						let t545: R<1> = R([vmulq_u32(t48[0], t544[0])]);
						let t546: R<1> = R([vaddq_u32(x4[0], t545[0])]);
						let t547 = words1(t546);
						stj_u32(t433, t543, |j| (x1 as *mut u8).add(t547[j] as usize * 1));
						let t548 = splat(6u32);
						let t549: R<1> = R([vaddq_u32(x24[0], t548[0])]);
						let t550: R<1> = R([vmulq_u32(t48[0], t549[0])]);
						let t551: R<1> = R([vaddq_u32(x4[0], t550[0])]);
						let t552 = words1(t551);
						stj_u32(t433, x67, |j| (x1 as *mut u8).add(t552[j] as usize * 1));
						x75 = t7;
						x76 = 0u32;
						let mut t553 = t433;
						loop {
							let t554 = splat(x76);
							let t555: R<1> = R([vcltq_u32(t554[0], x51[0])]);
							t553 = R([vandq_u32(t553[0], t555[0])]);
							if !any(&t553) { break; }
							let t556 = splat(x76);
							x77 = i1ac46c522e7e2786(l, lid0, t553, x0, x8, x9, x47, x48, t556);
							let t557 = cat_w(lo(x77), Z1);
							x79 = i8fd512b52c413f74(l, lid0, t553, x0, x8, t557, &mut x78);
							x80 = t7;
							let t558: R<1> = R([vaddq_u32(x24[0], t52[0])]);
							let t559 = splat(4u32.wrapping_mul(x76));
							x81 = R([vaddq_u32(t558[0], t559[0])]);
							let t560: R<1> = R([vmulq_u32(t48[0], x81[0])]);
							let t561: R<1> = R([vaddq_u32(x4[0], t560[0])]);
							let t562 = words1(t561);
							stj_u32(t553, t7, |j| (x1 as *mut u8).add(t562[j] as usize * 1));
							let t563: R<1> = R([vceqq_u32(x79[0], t8[0])]);
							let t564: R<1> = R([vandq_u32(t553[0], t563[0])]);
							if any(&t564) {
								let t565: R<1>;
								let t566 = bits(&t564);
								if t566.count_ones() <= 2 {
									let t567 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t568 = core::mem::transmute::<R<1>, [u32; 16]>(x81);
									let t569 = core::mem::transmute::<R<2>, [u32; 32]>(x78);
									let mut t570 = [0u32; 16];
									let mut t571 = t566;
									while t571 != 0 {
										let j = t571.trailing_zeros() as usize;
										t571 &= t571 - 1;
										let t572 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t567[j], t568[j], ((t569[16 + j] as u64) << 32 | t569[j] as u64) as i64);
										t570[j] = t572;
									}
									t565 = core::mem::transmute::<[u32; 16], R<1>>(t570);
								} else {
									t565 = ib4ba6d4e10d9f135(l, lid0, t564, x1, x4, x81, x78);
								}
								x82 = t565;
								let t573: R<1> = R([vcneq_u32(x82[0], t1[0])]);
								let t574: R<1> = R([vcgeq_u32(x82[0], x24[0])]);
								let t575: R<1> = R([vandq_u32(t573[0], t574[0])]);
								let t576: R<1> = R([vandq_u32(t564[0], t575[0])]);
								if any(&t576) {
									x79 = R([vbslq_u32(t576[0], t533[0], x79[0])]);
									let t577: R<1> = R([vaddq_u32(x82[0], t8[0])]);
									let t578: R<1> = R([vmulq_u32(t48[0], t577[0])]);
									let t579: R<1> = R([vaddq_u32(x4[0], t578[0])]);
									let t580 = ix_on(t576, t579);
									let t581 = ld_u32(x1 as *const u8, t580, 1);
									x80 = R([vbslq_u32(t576[0], t581[0], x80[0])]);
								}
								let t582: R<1> = R([vbicq_u32(t564[0], t575[0])]);
								if any(&t582) {
									let t583: R<1> = R([vcneq_u32(x82[0], t1[0])]);
									let t584: R<1> = R([vandq_u32(t582[0], t583[0])]);
									if any(&t584) {
										x79 = R([vbslq_u32(t584[0], t9[0], x79[0])]);
										let t585: R<1> = R([vaddq_u32(x82[0], t8[0])]);
										let t586: R<1> = R([vmulq_u32(t48[0], t585[0])]);
										let t587: R<1> = R([vaddq_u32(x4[0], t586[0])]);
										let t588 = ix_on(t584, t587);
										let t589 = ld_u32(x1 as *const u8, t588, 1);
										x80 = R([vbslq_u32(t584[0], t589[0], x80[0])]);
									}
									let t590: R<1> = R([vbicq_u32(t582[0], t583[0])]);
									{
										let t591: R<1> = R([vcneq_u32(x60[0], t1[0])]);
										let t592: R<1> = R([vandq_u32(x11[0], t591[0])]);
										let t593 = splat(if x76 == 0u32 { u32::MAX } else { 0 });
										let t594: R<1> = R([vandq_u32(t592[0], t593[0])]);
										let t595: R<1> = R([vandq_u32(t590[0], t594[0])]);
										{
											let t596: R<1>;
											let t597 = bits(&t595);
											if t597.count_ones() <= 2 {
												let mut t598 = [0u32; 16];
												let mut t599 = t597;
												while t599 != 0 {
													let j = t599.trailing_zeros() as usize;
													t599 &= t599 - 1;
													let t600 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
													t598[j] = t600;
												}
												t596 = core::mem::transmute::<[u32; 16], R<1>>(t598);
											} else {
												let t601 = ia74b283322bfa4b0(l, lid0, t595, 255u32, 255u32, 0u32);
												t596 = splat(t601);
											}
											x80 = R([vbslq_u32(t595[0], t596[0], x80[0])]);
										}
										let t602: R<1> = R([vbicq_u32(t590[0], t594[0])]);
										{
											let t603: R<1> = R([vceqq_u32(x60[0], t1[0])]);
											let mut t604 = Z1;
											let t605: R<1> = R([vandq_u32(t602[0], t603[0])]);
											let t606: R<1> = R([vbicq_u32(t602[0], t603[0])]);
											{
												let t607 = splat(254u32);
												t604 = R([vbslq_u32(t605[0], t607[0], t604[0])]);
											}
											{
												t604 = R([vbslq_u32(t606[0], x60[0], t604[0])]);
											}
											let t608: R<1>;
											let t609 = bits(&t602);
											if t609.count_ones() <= 2 {
												let t610 = core::mem::transmute::<R<1>, [u32; 16]>(x68);
												let t611 = core::mem::transmute::<R<1>, [u32; 16]>(t604);
												let mut t612 = [0u32; 16];
												let mut t613 = t609;
												while t613 != 0 {
													let j = t613.trailing_zeros() as usize;
													t613 &= t613 - 1;
													let t614 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), t610[j], t611[j], x76);
													t612[j] = t614;
												}
												t608 = core::mem::transmute::<[u32; 16], R<1>>(t612);
											} else {
												t608 = i0ccbb6aa19eaf48c(l, lid0, t602, x68, t604, x76);
											}
											x80 = R([vbslq_u32(t602[0], t608[0], x80[0])]);
										}
									}
								}
							}
							let t615: R<1> = R([vceqq_u32(x79[0], t9[0])]);
							let t616: R<1> = R([vceqq_u32(x79[0], t48[0])]);
							let t617: R<1> = R([vorrq_u32(t615[0], t616[0])]);
							let t618: R<1> = R([vceqq_u32(x79[0], t295[0])]);
							let t619: R<1> = R([vorrq_u32(t617[0], t618[0])]);
							let t620: R<1> = R([vandq_u32(t553[0], t619[0])]);
							{
								let t621 = splat(1u32.wrapping_shl(x76 as u32));
								let t622: R<1> = R([vorrq_u32(x75[0], t621[0])]);
								x75 = R([vbslq_u32(t620[0], t622[0], x75[0])]);
							}
							let t623: R<1> = R([vmulq_u32(t48[0], x81[0])]);
							let t624: R<1> = R([vaddq_u32(x4[0], t623[0])]);
							let t625 = words1(t624);
							stj_u32(t553, x79, |j| (x1 as *mut u8).add(t625[j] as usize * 1));
							let t626: R<1> = R([vaddq_u32(x81[0], t8[0])]);
							let t627: R<1> = R([vmulq_u32(t48[0], t626[0])]);
							let t628: R<1> = R([vaddq_u32(x4[0], t627[0])]);
							let t629 = words1(t628);
							stj_u32(t553, x80, |j| (x1 as *mut u8).add(t629[j] as usize * 1));
							let t630: R<1> = R([x78[0]]);
							let t631: R<1> = R([vaddq_u32(x81[0], t9[0])]);
							let t632: R<1> = R([vmulq_u32(t48[0], t631[0])]);
							let t633: R<1> = R([vaddq_u32(x4[0], t632[0])]);
							let t634 = words1(t633);
							stj_u32(t553, t630, |j| (x1 as *mut u8).add(t634[j] as usize * 1));
							let t635 = shr64(x78, 32u64 as u32);
							let t636: R<1> = R([t635[0]]);
							let t637: R<1> = R([vaddq_u32(x81[0], t533[0])]);
							let t638: R<1> = R([vmulq_u32(t48[0], t637[0])]);
							let t639: R<1> = R([vaddq_u32(x4[0], t638[0])]);
							let t640 = words1(t639);
							stj_u32(t553, t636, |j| (x1 as *mut u8).add(t640[j] as usize * 1));
							let t641: R<1> = R([vandq_u32(t553[0], live[0])]);
							let t642 = x76;
							x76 = x76.wrapping_add(1u32);
						}
						let t643 = splat(7u32);
						let t644: R<1> = R([vaddq_u32(x24[0], t643[0])]);
						let t645: R<1> = R([vmulq_u32(t48[0], t644[0])]);
						let t646: R<1> = R([vaddq_u32(x4[0], t645[0])]);
						let t647 = words1(t646);
						stj_u32(t433, x75, |j| (x1 as *mut u8).add(t647[j] as usize * 1));
						let t648: R<1> = R([vmulq_u32(t48[0], x51[0])]);
						let t649: R<1> = R([vaddq_u32(t52[0], t648[0])]);
						let t650: R<1> = R([vaddq_u32(x24[0], t649[0])]);
						x24 = R([vbslq_u32(t433[0], t650[0], x24[0])]);
						let t651 = ne64(x49, x12);
						let t652: R<1> = R([vandq_u32(t433[0], t651[0])]);
						{
							let t653 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							x26 = R([vbslq_u32(t652[0], t653[0], x26[0])]);
						}
					}
				}
				let t654: R<1> = R([vandq_u32(t208[0], live[0])]);
				let t655 = x36;
				x36 = x36.wrapping_add(1u32);
				t208 = R([vandq_u32(t208[0], live[0])]);
			}
			if any(&live) {
				let t656: R<1> = R([vandq_u32(live[0], x22[0])]);
				if any(&t656) {
					let t657: R<1> = R([vmulq_u32(t48[0], x24[0])]);
					let t658: R<1> = R([vaddq_u32(x4[0], t657[0])]);
					let t659 = words1(t658);
					stj_u32(t656, t52, |j| (x1 as *mut u8).add(t659[j] as usize * 1));
					let t660: R<1> = R([x10[0]]);
					let t661: R<1> = R([vaddq_u32(x24[0], t8[0])]);
					let t662: R<1> = R([vmulq_u32(t48[0], t661[0])]);
					let t663: R<1> = R([vaddq_u32(x4[0], t662[0])]);
					let t664 = words1(t663);
					stj_u32(t656, t660, |j| (x1 as *mut u8).add(t664[j] as usize * 1));
					let t665: R<1> = R([vaddq_u32(x24[0], t9[0])]);
					let t666: R<1> = R([vmulq_u32(t48[0], t665[0])]);
					let t667: R<1> = R([vaddq_u32(x4[0], t666[0])]);
					let t668 = words1(t667);
					stj_u32(t656, t7, |j| (x1 as *mut u8).add(t668[j] as usize * 1));
					let t669 = splat(3u32);
					let t670: R<1> = R([vaddq_u32(x24[0], t669[0])]);
					let t671: R<1> = R([vmulq_u32(t48[0], t670[0])]);
					let t672: R<1> = R([vaddq_u32(x4[0], t671[0])]);
					let t673 = splat(255u32);
					let t674 = words1(t672);
					stj_u32(t656, t673, |j| (x1 as *mut u8).add(t674[j] as usize * 1));
					let t675: R<1> = R([vaddq_u32(x24[0], t48[0])]);
					let t676: R<1> = R([vmulq_u32(t48[0], t675[0])]);
					let t677: R<1> = R([vaddq_u32(x4[0], t676[0])]);
					let t678 = words1(t677);
					stj_u32(t656, t1, |j| (x1 as *mut u8).add(t678[j] as usize * 1));
					let t679 = splat(5u32);
					let t680: R<1> = R([vaddq_u32(x24[0], t679[0])]);
					let t681: R<1> = R([vmulq_u32(t48[0], t680[0])]);
					let t682: R<1> = R([vaddq_u32(x4[0], t681[0])]);
					let t683 = words1(t682);
					stj_u32(t656, t1, |j| (x1 as *mut u8).add(t683[j] as usize * 1));
					let t684 = splat(6u32);
					let t685: R<1> = R([vaddq_u32(x24[0], t684[0])]);
					let t686: R<1> = R([vmulq_u32(t48[0], t685[0])]);
					let t687: R<1> = R([vaddq_u32(x4[0], t686[0])]);
					let t688 = words1(t687);
					stj_u32(t656, t1, |j| (x1 as *mut u8).add(t688[j] as usize * 1));
					let t689 = splat(7u32);
					let t690: R<1> = R([vaddq_u32(x24[0], t689[0])]);
					let t691: R<1> = R([vmulq_u32(t48[0], t690[0])]);
					let t692: R<1> = R([vaddq_u32(x4[0], t691[0])]);
					let t693 = words1(t692);
					stj_u32(t656, t7, |j| (x1 as *mut u8).add(t693[j] as usize * 1));
					let t694: R<1> = R([vaddq_u32(x4[0], t78[0])]);
					let t695 = words1(t694);
					stj_u32(t656, x25, |j| (x1 as *mut u8).add(t695[j] as usize * 1));
					res = R([vbslq_u32(t656[0], t7[0], res[0])]);
					live = R([vbicq_u32(live[0], t656[0])]);
				}
				if any(&live) {
					let t696: R<1> = R([vmulq_u32(t48[0], x24[0])]);
					let t697: R<1> = R([vaddq_u32(x4[0], t696[0])]);
					let t698 = splat(6u32);
					let t699 = words1(t697);
					stj_u32(live, t698, |j| (x1 as *mut u8).add(t699[j] as usize * 1));
					let t700: R<1> = R([x10[0]]);
					let t701: R<1> = R([vaddq_u32(x24[0], t8[0])]);
					let t702: R<1> = R([vmulq_u32(t48[0], t701[0])]);
					let t703: R<1> = R([vaddq_u32(x4[0], t702[0])]);
					let t704 = words1(t703);
					stj_u32(live, t700, |j| (x1 as *mut u8).add(t704[j] as usize * 1));
					let t705: R<1> = R([vaddq_u32(x24[0], t9[0])]);
					let t706: R<1> = R([vmulq_u32(t48[0], t705[0])]);
					let t707: R<1> = R([vaddq_u32(x4[0], t706[0])]);
					let t708 = words1(t707);
					stj_u32(live, x23, |j| (x1 as *mut u8).add(t708[j] as usize * 1));
					let t709 = splat(3u32);
					let t710: R<1> = R([vaddq_u32(x24[0], t709[0])]);
					let t711: R<1> = R([vmulq_u32(t48[0], t710[0])]);
					let t712: R<1> = R([vaddq_u32(x4[0], t711[0])]);
					let t713 = splat(255u32);
					let t714 = words1(t712);
					stj_u32(live, t713, |j| (x1 as *mut u8).add(t714[j] as usize * 1));
					let t715: R<1> = R([vaddq_u32(x24[0], t48[0])]);
					let t716: R<1> = R([vmulq_u32(t48[0], t715[0])]);
					let t717: R<1> = R([vaddq_u32(x4[0], t716[0])]);
					let t718 = words1(t717);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t718[j] as usize * 1));
					let t719 = splat(5u32);
					let t720: R<1> = R([vaddq_u32(x24[0], t719[0])]);
					let t721: R<1> = R([vmulq_u32(t48[0], t720[0])]);
					let t722: R<1> = R([vaddq_u32(x4[0], t721[0])]);
					let t723 = words1(t722);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t723[j] as usize * 1));
					let t724: R<1> = R([vaddq_u32(x24[0], t698[0])]);
					let t725: R<1> = R([vmulq_u32(t48[0], t724[0])]);
					let t726: R<1> = R([vaddq_u32(x4[0], t725[0])]);
					let t727 = words1(t726);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t727[j] as usize * 1));
					x83 = t7;
					x84 = 0u32;
					let mut t728 = live;
					loop {
						let t729 = splat(x84);
						let t730: R<1> = R([vcltq_u32(t729[0], x23[0])]);
						t728 = R([vandq_u32(t728[0], t730[0])]);
						if !any(&t728) { break; }
						let t731 = splat64(((-1i32) as i64) as u64);
						let t732 = splat64(((-1i32) as i64) as u64);
						let t733 = splat(x84);
						x85 = i1ac46c522e7e2786(l, lid0, t728, x0, x8, x9, t731, t732, t733);
						let t734: R<1> = R([vceqq_u32(x85[0], t1[0])]);
						let t735: R<1> = R([vandq_u32(t728[0], t734[0])]);
						{
							res = R([vbslq_u32(t735[0], t52[0], res[0])]);
							live = R([vbicq_u32(live[0], t735[0])]);
						}
						let t736: R<1> = R([vandq_u32(t728[0], live[0])]);
						if any(&t736) {
							let t737 = cat_w(lo(x85), Z1);
							x87 = i8fd512b52c413f74(l, lid0, t736, x0, x8, t737, &mut x86);
							x88 = t7;
							let t738: R<1> = R([vaddq_u32(x24[0], t52[0])]);
							let t739 = splat(4u32.wrapping_mul(x84));
							x89 = R([vaddq_u32(t738[0], t739[0])]);
							let t740: R<1> = R([vceqq_u32(x87[0], t8[0])]);
							let t741: R<1> = R([vandq_u32(t736[0], t740[0])]);
							if any(&t741) {
								let t742: R<1>;
								let t743 = bits(&t741);
								if t743.count_ones() <= 2 {
									let t744 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t745 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
									let t746 = core::mem::transmute::<R<2>, [u32; 32]>(x86);
									let mut t747 = [0u32; 16];
									let mut t748 = t743;
									while t748 != 0 {
										let j = t748.trailing_zeros() as usize;
										t748 &= t748 - 1;
										let t749 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t744[j], t745[j], ((t746[16 + j] as u64) << 32 | t746[j] as u64) as i64);
										t747[j] = t749;
									}
									t742 = core::mem::transmute::<[u32; 16], R<1>>(t747);
								} else {
									t742 = ib4ba6d4e10d9f135(l, lid0, t741, x1, x4, x24, x86);
								}
								x90 = t742;
								let t750: R<1> = R([vceqq_u32(x90[0], t1[0])]);
								let t751: R<1> = R([vandq_u32(t741[0], t750[0])]);
								{
									res = R([vbslq_u32(t751[0], t698[0], res[0])]);
									live = R([vbicq_u32(live[0], t751[0])]);
								}
								let t752: R<1> = R([vandq_u32(t741[0], live[0])]);
								if any(&t752) {
									x87 = R([vbslq_u32(t752[0], t9[0], x87[0])]);
									let t753: R<1> = R([vaddq_u32(x90[0], t8[0])]);
									let t754: R<1> = R([vmulq_u32(t48[0], t753[0])]);
									let t755: R<1> = R([vaddq_u32(x4[0], t754[0])]);
									let t756 = ix_on(t752, t755);
									let t757 = ld_u32(x1 as *const u8, t756, 1);
									x88 = R([vbslq_u32(t752[0], t757[0], x88[0])]);
								}
							}
							let t758: R<1> = R([vbicq_u32(t736[0], t740[0])]);
							if any(&t758) {
								let t759: R<1> = R([vceqq_u32(x87[0], t698[0])]);
								let t760: R<1> = R([vandq_u32(t758[0], t759[0])]);
								{
									res = R([vbslq_u32(t760[0], t698[0], res[0])]);
									live = R([vbicq_u32(live[0], t760[0])]);
								}
								let t761: R<1> = R([vbicq_u32(t758[0], t759[0])]);
								if any(&t761) {
									let t762: R<1> = R([vceqq_u32(x87[0], t7[0])]);
									let t763: R<1> = R([vandq_u32(t761[0], t762[0])]);
									{
										res = R([vbslq_u32(t763[0], t52[0], res[0])]);
										live = R([vbicq_u32(live[0], t763[0])]);
									}
								}
							}
							let t764: R<1> = R([vandq_u32(t736[0], live[0])]);
							if any(&t764) {
								let t765 = splat(1u32.wrapping_shl(x84 as u32));
								let t766: R<1> = R([vorrq_u32(x83[0], t765[0])]);
								x83 = R([vbslq_u32(t764[0], t766[0], x83[0])]);
								let t767: R<1> = R([vmulq_u32(t48[0], x89[0])]);
								let t768: R<1> = R([vaddq_u32(x4[0], t767[0])]);
								let t769 = words1(t768);
								stj_u32(t764, x87, |j| (x1 as *mut u8).add(t769[j] as usize * 1));
								let t770: R<1> = R([vaddq_u32(x89[0], t8[0])]);
								let t771: R<1> = R([vmulq_u32(t48[0], t770[0])]);
								let t772: R<1> = R([vaddq_u32(x4[0], t771[0])]);
								let t773 = words1(t772);
								stj_u32(t764, x88, |j| (x1 as *mut u8).add(t773[j] as usize * 1));
								let t774: R<1> = R([x86[0]]);
								let t775: R<1> = R([vaddq_u32(x89[0], t9[0])]);
								let t776: R<1> = R([vmulq_u32(t48[0], t775[0])]);
								let t777: R<1> = R([vaddq_u32(x4[0], t776[0])]);
								let t778 = words1(t777);
								stj_u32(t764, t774, |j| (x1 as *mut u8).add(t778[j] as usize * 1));
								let t779 = shr64(x86, 32u64 as u32);
								let t780: R<1> = R([t779[0]]);
								let t781: R<1> = R([vaddq_u32(x89[0], t709[0])]);
								let t782: R<1> = R([vmulq_u32(t48[0], t781[0])]);
								let t783: R<1> = R([vaddq_u32(x4[0], t782[0])]);
								let t784 = words1(t783);
								stj_u32(t764, t780, |j| (x1 as *mut u8).add(t784[j] as usize * 1));
							}
						}
						let t785: R<1> = R([vandq_u32(t728[0], live[0])]);
						let t786 = x84;
						x84 = x84.wrapping_add(1u32);
						t728 = R([vandq_u32(t728[0], live[0])]);
					}
					if any(&live) {
						let t787 = splat(7u32);
						let t788: R<1> = R([vaddq_u32(x24[0], t787[0])]);
						let t789: R<1> = R([vmulq_u32(t48[0], t788[0])]);
						let t790: R<1> = R([vaddq_u32(x4[0], t789[0])]);
						let t791 = words1(t790);
						stj_u32(live, x83, |j| (x1 as *mut u8).add(t791[j] as usize * 1));
						let t792: R<1> = R([vaddq_u32(x4[0], t78[0])]);
						let t793 = words1(t792);
						stj_u32(live, x25, |j| (x1 as *mut u8).add(t793[j] as usize * 1));
						res = R([vbslq_u32(live[0], t7[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `runs_diff`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6fcc8334666a24c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(600u64);
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x1[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = t1 + cat_w(t4, Z1);
	let t6 = x0 + t5;
	sta_u32(t6, live, x2);
	i7fbe4308d7227cd6(l, lid0, live, x0, x1, x2);
}

/// `st_side`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7097213ed0d2a53(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned().wrapping_shr(8u32 as u32) & 255u32;
	return res;
}

/// `sk_group_emit`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if73bd9d42e478513(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, arg8: *const u8) -> R<1> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x25: bool = false;
	let mut x26: *const u8 = core::ptr::null();
	let mut x27: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x7, mut x16, mut x19, mut x23, mut x28, mut x30, mut x12_0, mut x24_0, mut x12_4, mut x24_4] = [Z1; 10];
	let mut x11 = Z2;
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	x6 = (x0.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
	let t0 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (x0 as *const u64).read_unaligned());
	x7 = splat(2u32.wrapping_add(t0));
	let t1 = iota(x3);
	let t2 = Z1;
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t3[0])]);
	{
		if any(&t4) { (x1.wrapping_add((x2 as u64) as usize) as *mut u8).write_unaligned(1u8); }
		if any(&t4) { (x1.wrapping_add((x2.wrapping_add(1u32) as u64) as usize) as *mut u8).write_unaligned(x6 as u8); }
		let t5: R<1>;
		let t6 = bits(&t4);
		let mut t7 = [0u32; 16];
		let mut t8 = t6;
		while t8 != 0 {
			let j = t8.trailing_zeros() as usize;
			t8 &= t8 - 1;
			let t9 = ic5de1b2bef998174(l, lid0, x1, x2.wrapping_add(2u32), (x0 as *const u64).read_unaligned());
			t7[j] = t9;
		}
		t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
	}
	if ((x1) != (((0u64) as u64 as usize as *const u8))) {
		x8 = x3;
		loop {
			let t10 = iota(x8);
			let t11 = splat(256u32);
			let t12: R<1> = R([vcltq_u32(t10[0], t11[0])]);
			if !all(&t12) { break; }
			let t13 = (x0.wrapping_add(80usize) as *const u8).add((x8 as usize) * 1);
			let t14: R<1> = R(core::array::from_fn(|r| vldw_u8((t13 as *const u8).add(16 * r))));
			let t15 = splat(x2);
			let t16: R<1> = R([vaddq_u32(t15[0], x7[0])]);
			let t17: R<1> = R([vaddq_u32(t16[0], t10[0])]);
			let t18 = words1(t17);
			stjf_u8(t14, |j| (x1 as *mut u8).add(t18[j] as usize * 1));
			x8 = x8.wrapping_add(x4);
		}
		let mut t19 = live;
		loop {
			let t20 = iota(x8);
			let t21 = splat(256u32);
			let t22: R<1> = R([vcltq_u32(t20[0], t21[0])]);
			t19 = R([vandq_u32(t19[0], t22[0])]);
			if !any(&t19) { break; }
			let t23 = (x0.wrapping_add(80usize) as *const u8).add((x8 as usize) * 1);
			let mut t24: R<1>;
			if all(&t19) {
				t24 = R(core::array::from_fn(|r| vldw_u8((t23 as *const u8).add(16 * r))));
			} else {
				let t25 = ix_on(t19, t20);
				t24 = ld_u8(x0.wrapping_add(80usize) as *const u8, t25, 1);
			}
			let t26 = splat(x2);
			let t27: R<1> = R([vaddq_u32(t26[0], x7[0])]);
			let t28: R<1> = R([vaddq_u32(t27[0], t20[0])]);
			let t29 = words1(t28);
			stj_u8(t19, t24, |j| (x1 as *mut u8).add(t29[j] as usize * 1));
			let t30: R<1> = R([vandq_u32(t19[0], live[0])]);
			x8 = x8.wrapping_add(x4);
		}
	}
	let t31 = splat(256u32);
	x7 = R([vaddq_u32(x7[0], t31[0])]);
	x9 = 0u32;
	loop {
		if !(x9 < 256u32) { break; }
		x10 = x3.wrapping_add(x9);
		let t32 = iota(x10);
		let t33: R<1> = R([vcltq_u32(t32[0], t31[0])]);
		let mut t34 = Z2;
		let t35: R<1> = R([vmvnq_u32(t33[0])]);
		if any(&t33) {
			let mut t36: R<1>;
			if all(&t33) {
				let t37 = (x0.wrapping_add(336usize) as *const u32).add(x10 as usize);
				t36 = R([vld1q_u32(t37.add(0))]);
			} else {
				let t38 = ix_on(t33, t32);
				let t39 = x0.wrapping_add(336usize) as *const u32;
				let mut t40 = Z1;
				let t41 = words1(t38);
				t40 = ldj_u32(|j| t39.add(t41[j] as usize) as *const u8);
				t36 = t40;
			}
			let t42 = sx64(t36);
			let t43: R<2>;
			let t44 = bits(&t33);
			if t44.count_ones() <= 2 {
				let t45 = core::mem::transmute::<R<2>, [u32; 32]>(t42);
				let mut t46 = [0u32; 32];
				let mut t47 = t44;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = i421b93e78ad0d1d4(l, lid0, ((t45[16 + j] as u64) << 32 | t45[j] as u64) as i64);
					let t49: u64 = t48;
					t46[j] = t49 as u32;
					t46[16 + j] = (t49 >> 32) as u32;
				}
				t43 = core::mem::transmute::<[u32; 32], R<2>>(t46);
			} else {
				t43 = i6754608daadf64a0(l, lid0, t33, t42);
			}
			t34 = R(core::array::from_fn(|r| vbslq_u32(t33[0], t43[r], t34[r])));
		}
		{
			let t50 = splat64(0u64);
			t34 = R(core::array::from_fn(|r| vbslq_u32(t35[0], t50[r], t34[r])));
		}
		x11 = t34;
		let t51: R<1> = R([vcltq_u32(t32[0], t31[0])]);
		let mut t52 = Z1;
		let t53: R<1> = R([vmvnq_u32(t51[0])]);
		if any(&t51) {
			let t54: R<1>;
			let t55 = bits(&t51);
			if t55.count_ones() <= 2 {
				let t56 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
				let mut t57 = [0u32; 16];
				let mut t58 = t55;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (t56[16 + j] as u64) << 32 | t56[j] as u64);
					t57[j] = t59;
				}
				t54 = core::mem::transmute::<[u32; 16], R<1>>(t57);
			} else {
				t54 = i90dca857219f549d(l, lid0, t51, x11);
			}
			t52 = R([vbslq_u32(t51[0], t54[0], t52[0])]);
		}
		{
			t52 = R([vbslq_u32(t53[0], t2[0], t52[0])]);
		}
		let t60 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t52, x3, x4, arg8);
		let t61 = iota(0u32);
		x12_0 = ld_u32((t60.as_ptr() as *const u8) as *const u8, t61, 8);
		x12_4 = ld_u32((t60.as_ptr() as *const u8).wrapping_add(4) as *const u8, t61, 8);
		let t62: R<1> = R([vcltq_u32(t32[0], t31[0])]);
		let t63: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t62[0])]);
		{
			let t64 = splat(x2);
			let t65: R<1> = R([vaddq_u32(t64[0], x7[0])]);
			let t66: R<1> = R([vaddq_u32(t65[0], x12_0[0])]);
			let t67: R<1>;
			let t68 = bits(&t63);
			if t68.count_ones() <= 2 {
				let t69 = core::mem::transmute::<R<1>, [u32; 16]>(t66);
				let t70 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
				let mut t71 = [0u32; 16];
				let mut t72 = t68;
				while t72 != 0 {
					let j = t72.trailing_zeros() as usize;
					t72 &= t72 - 1;
					let t73 = ic5de1b2bef998174(l, lid0, x1, t69[j], (t70[16 + j] as u64) << 32 | t70[j] as u64);
					t71[j] = t73;
				}
				t67 = core::mem::transmute::<[u32; 16], R<1>>(t71);
			} else {
				t67 = iea1ff49f07fdfdc2(l, lid0, t63, x1, t66, x11);
			}
		}
		x7 = R([vaddq_u32(x7[0], x12_4[0])]);
		x9 = x9.wrapping_add(x4);
	}
	if ((x6) == (0u32)) {
		x13 = (x0.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
		x14 = ib74f182592f6f703(l, lid0, splat(u32::MAX), x13 as u64);
		x15 = 0u32;
		loop {
			if !(x15 < x13) { break; }
			let t74: i64 = (x0.wrapping_add(1360usize).wrapping_add((x15 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
			let t75 = i421b93e78ad0d1d4(l, lid0, t74);
			let t76 = ib74f182592f6f703(l, lid0, splat(u32::MAX), t75);
			let t77: u64 = (x0.wrapping_add(1360usize).wrapping_add((x15 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
			let t78 = ib74f182592f6f703(l, lid0, splat(u32::MAX), t77);
			x14 = x14.wrapping_add(t76.wrapping_add(t78));
			let t79 = x15;
			x15 = x15.wrapping_add(1u32);
		}
		let t80: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t81: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t80[0])]);
		{
			let t82 = splat(x2);
			let t83: R<1> = R([vaddq_u32(t82[0], x7[0])]);
			let t84: R<1>;
			let t85 = bits(&t81);
			let t86 = core::mem::transmute::<R<1>, [u32; 16]>(t83);
			let mut t87 = [0u32; 16];
			let mut t88 = t85;
			while t88 != 0 {
				let j = t88.trailing_zeros() as usize;
				t88 &= t88 - 1;
				let t89 = ic5de1b2bef998174(l, lid0, x1, t86[j], x13 as u64);
				t87[j] = t89;
			}
			t84 = core::mem::transmute::<[u32; 16], R<1>>(t87);
			x16 = t84;
			x17 = 0u32;
			loop {
				if !(x17 < x13) { break; }
				let t90: R<2>;
				let t91 = bits(&t81);
				let mut t92 = [0u32; 32];
				let mut t93 = t91;
				while t93 != 0 {
					let j = t93.trailing_zeros() as usize;
					t93 &= t93 - 1;
					let t94: i64 = (x0.wrapping_add(1360usize).wrapping_add((x17 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t95 = i421b93e78ad0d1d4(l, lid0, t94);
					let t96: u64 = t95;
					t92[j] = t96 as u32;
					t92[16 + j] = (t96 >> 32) as u32;
				}
				t90 = core::mem::transmute::<[u32; 32], R<2>>(t92);
				let t97: R<1>;
				let t98 = bits(&t81);
				let t99 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
				let t100 = core::mem::transmute::<R<2>, [u32; 32]>(t90);
				let mut t101 = [0u32; 16];
				let mut t102 = t98;
				while t102 != 0 {
					let j = t102.trailing_zeros() as usize;
					t102 &= t102 - 1;
					let t103 = ic5de1b2bef998174(l, lid0, x1, t99[j], (t100[16 + j] as u64) << 32 | t100[j] as u64);
					t101[j] = t103;
				}
				t97 = core::mem::transmute::<[u32; 16], R<1>>(t101);
				let t104: R<1>;
				let t105 = bits(&t81);
				let t106 = core::mem::transmute::<R<1>, [u32; 16]>(t97);
				let mut t107 = [0u32; 16];
				let mut t108 = t105;
				while t108 != 0 {
					let j = t108.trailing_zeros() as usize;
					t108 &= t108 - 1;
					let t109: u64 = (x0.wrapping_add(1360usize).wrapping_add((x17 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					let t110 = ic5de1b2bef998174(l, lid0, x1, t106[j], t109);
					t107[j] = t110;
				}
				t104 = core::mem::transmute::<[u32; 16], R<1>>(t107);
				x16 = t104;
				let t111 = x17;
				x17 = x17.wrapping_add(1u32);
			}
		}
		let t112 = splat(x14);
		res = R([vaddq_u32(x7[0], t112[0])]);
		return res;
	}
	if ((x6) == (2u32)) {
		x18 = (x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32;
		x19 = t2;
		x20 = x3;
		loop {
			let t113 = iota(x20);
			let t114 = splat(x18);
			let t115: R<1> = R([vcltq_u32(t113[0], t114[0])]);
			if !all(&t115) { break; }
			let t116 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t113, 16);
			let t117 = ne64(t116, splat64((-1i64) as u64));
			let t118 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t113, 16);
			let t119 = lt64s(splat64(0i64 as u64), t118);
			let t120: R<1> = R([vandq_u32(t117[0], t119[0])]);
			let mut t121 = Z1;
			let t122: R<1> = R([vmvnq_u32(t120[0])]);
			{
				let t123 = splat(1u32);
				t121 = R([vbslq_u32(t120[0], t123[0], t121[0])]);
			}
			{
				t121 = R([vbslq_u32(t122[0], t2[0], t121[0])]);
			}
			x19 = R([vaddq_u32(x19[0], t121[0])]);
			x20 = x20.wrapping_add(x4);
		}
		let mut t124 = live;
		loop {
			let t125 = bits(&t124);
			if t125.count_ones() <= 2 {
				let mut t126 = t125;
				while t126 != 0 {
					let j = t126.trailing_zeros() as usize;
					t126 &= t126 - 1;
					let t127 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
					let mut x19_j: u32 = t127[j];
					let mut x20_j: u32 = x20.wrapping_add(j as u32);
					loop {
						if !(x20_j < x18) { break; }
						let mut t128: bool = (x0.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
						if t128 {
							t128 = (x0.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() > 0i64;
						}
						let t129: u32;
						if t128 {
							t129 = 1u32;
						} else {
							t129 = 0u32;
						}
						x19_j = x19_j.wrapping_add(t129);
						x20_j = x20_j.wrapping_add(x4);
					}
					let mut t130 = words1(x19);
					t130[j] = x19_j as u32;
					x19 = regs1(t130);
				}
				break;
			}
			let t131 = iota(x20);
			let t132 = splat(x18);
			let t133: R<1> = R([vcltq_u32(t131[0], t132[0])]);
			t124 = R([vandq_u32(t124[0], t133[0])]);
			if !any(&t124) { break; }
			let t134 = ix_on(t124, t131);
			let t135 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t134, 16);
			let t136 = ne64(t135, splat64((-1i64) as u64));
			let t137 = ix_on(t124, t131);
			let t138 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t137, 16);
			let t139 = lt64s(splat64(0i64 as u64), t138);
			let t140: R<1> = R([vandq_u32(t136[0], t139[0])]);
			let mut t141 = Z1;
			let t142: R<1> = R([vandq_u32(t124[0], t140[0])]);
			let t143: R<1> = R([vbicq_u32(t124[0], t140[0])]);
			{
				let t144 = splat(1u32);
				t141 = R([vbslq_u32(t142[0], t144[0], t141[0])]);
			}
			{
				t141 = R([vbslq_u32(t143[0], t2[0], t141[0])]);
			}
			let t145: R<1> = R([vaddq_u32(x19[0], t141[0])]);
			x19 = R([vbslq_u32(t124[0], t145[0], x19[0])]);
			let t146: R<1> = R([vandq_u32(t124[0], live[0])]);
			x20 = x20.wrapping_add(x4);
		}
		let t147 = i1900aeba042390b3(l, lid0, splat(u32::MAX), x19, x3, x4, arg8);
		x19 = splat(t147);
		let t148: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t149: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t148[0])]);
		{
			let t150 = splat(x2);
			let t151: R<1> = R([vaddq_u32(t150[0], x7[0])]);
			let t152: R<1>;
			let t153 = bits(&t149);
			let t154 = core::mem::transmute::<R<1>, [u32; 16]>(t151);
			let t155 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
			let mut t156 = [0u32; 16];
			let mut t157 = t153;
			while t157 != 0 {
				let j = t157.trailing_zeros() as usize;
				t157 &= t157 - 1;
				let t158 = ic5de1b2bef998174(l, lid0, x1, t154[j], (t155[j] as usize).wrapping_mul(1) as u64);
				t156[j] = t158;
			}
			t152 = core::mem::transmute::<[u32; 16], R<1>>(t156);
		}
		let t159 = cat_w(lo(x19), Z1);
		let t160 = i90dca857219f549d(l, lid0, splat(u32::MAX), t159);
		x7 = R([vaddq_u32(x7[0], t160[0])]);
		x21 = 0u32;
		loop {
			if !(x21 < x18) { break; }
			x22 = x3.wrapping_add(x21);
			let t161 = iota(x22);
			let t162 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t161, 16);
			let t163 = ne64(t162, splat64((-1i64) as u64));
			let t164 = splat(x18);
			let t165: R<1> = R([vcltq_u32(t161[0], t164[0])]);
			let t166: R<1> = R([vandq_u32(t165[0], t163[0])]);
			let t167 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t161, 16);
			let t168 = lt64s(splat64(0i64 as u64), t167);
			x23 = R([vandq_u32(t166[0], t168[0])]);
			let mut t169 = Z1;
			let t170: R<1> = R([vmvnq_u32(x23[0])]);
			if any(&x23) {
				let t171 = ix_on(x23, t161);
				let t172 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t171, 16);
				let t173: R<1>;
				let t174 = bits(&x23);
				if t174.count_ones() <= 2 {
					let t175 = core::mem::transmute::<R<2>, [u32; 32]>(t172);
					let mut t176 = [0u32; 16];
					let mut t177 = t174;
					while t177 != 0 {
						let j = t177.trailing_zeros() as usize;
						t177 &= t177 - 1;
						let t178 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (t175[16 + j] as u64) << 32 | t175[j] as u64);
						t176[j] = t178;
					}
					t173 = core::mem::transmute::<[u32; 16], R<1>>(t176);
				} else {
					t173 = i90dca857219f549d(l, lid0, x23, t172);
				}
				let t179 = ix_on(x23, t161);
				let t180 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t179, 16);
				let t181: R<1>;
				let t182 = bits(&x23);
				if t182.count_ones() <= 2 {
					let t183 = core::mem::transmute::<R<2>, [u32; 32]>(t180);
					let mut t184 = [0u32; 16];
					let mut t185 = t182;
					while t185 != 0 {
						let j = t185.trailing_zeros() as usize;
						t185 &= t185 - 1;
						let t186 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (t183[16 + j] as u64) << 32 | t183[j] as u64);
						t184[j] = t186;
					}
					t181 = core::mem::transmute::<[u32; 16], R<1>>(t184);
				} else {
					t181 = i90dca857219f549d(l, lid0, x23, t180);
				}
				let t187: R<1> = R([vaddq_u32(t173[0], t181[0])]);
				t169 = R([vbslq_u32(x23[0], t187[0], t169[0])]);
			}
			{
				t169 = R([vbslq_u32(t170[0], t2[0], t169[0])]);
			}
			let t188 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t169, x3, x4, arg8);
			let t189 = iota(0u32);
			x24_0 = ld_u32((t188.as_ptr() as *const u8) as *const u8, t189, 8);
			x24_4 = ld_u32((t188.as_ptr() as *const u8).wrapping_add(4) as *const u8, t189, 8);
			let t190: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), x23[0])]);
			if any(&t190) {
				let t191 = splat(x2);
				let t192: R<1> = R([vaddq_u32(t191[0], x7[0])]);
				let t193: R<1> = R([vaddq_u32(t192[0], x24_0[0])]);
				let t194 = ix_on(t190, t161);
				let t195 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t194, 16);
				let t196: R<1>;
				let t197 = bits(&t190);
				if t197.count_ones() <= 2 {
					let t198 = core::mem::transmute::<R<1>, [u32; 16]>(t193);
					let t199 = core::mem::transmute::<R<2>, [u32; 32]>(t195);
					let mut t200 = [0u32; 16];
					let mut t201 = t197;
					while t201 != 0 {
						let j = t201.trailing_zeros() as usize;
						t201 &= t201 - 1;
						let t202 = ic5de1b2bef998174(l, lid0, x1, t198[j], (t199[16 + j] as u64) << 32 | t199[j] as u64);
						t200[j] = t202;
					}
					t196 = core::mem::transmute::<[u32; 16], R<1>>(t200);
				} else {
					t196 = iea1ff49f07fdfdc2(l, lid0, t190, x1, t193, t195);
				}
				let t203 = ix_on(t190, t161);
				let t204 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t203, 16);
				let t205: R<1>;
				let t206 = bits(&t190);
				if t206.count_ones() <= 2 {
					let t207 = core::mem::transmute::<R<1>, [u32; 16]>(t196);
					let t208 = core::mem::transmute::<R<2>, [u32; 32]>(t204);
					let mut t209 = [0u32; 16];
					let mut t210 = t206;
					while t210 != 0 {
						let j = t210.trailing_zeros() as usize;
						t210 &= t210 - 1;
						let t211 = ic5de1b2bef998174(l, lid0, x1, t207[j], (t208[16 + j] as u64) << 32 | t208[j] as u64);
						t209[j] = t211;
					}
					t205 = core::mem::transmute::<[u32; 16], R<1>>(t209);
				} else {
					t205 = iea1ff49f07fdfdc2(l, lid0, t190, x1, t196, t204);
				}
			}
			x7 = R([vaddq_u32(x7[0], x24_4[0])]);
			x21 = x21.wrapping_add(x4);
		}
		res = x7;
		return res;
	}
	x25 = x6 == 1u32;
	let t212: *const u8;
	if x25 {
		t212 = x0.wrapping_add(2384usize);
	} else {
		t212 = x0.wrapping_add(51536usize);
	}
	x26 = t212;
	let t213: u32;
	if x25 {
		t213 = 4096u32;
	} else {
		t213 = 8192u32;
	}
	x27 = t213;
	x28 = t2;
	x29 = x3;
	loop {
		let t214 = iota(x29);
		let t215 = splat(x27);
		let t216: R<1> = R([vcltq_u32(t214[0], t215[0])]);
		if !all(&t216) { break; }
		let t217 = (x26 as *const u32).add(x29 as usize);
		let t218: R<1> = R([vld1q_u32(t217.add(0))]);
		let t219: R<1> = R([vcneq_u32(t218[0], t2[0])]);
		let mut t220 = Z1;
		let t221: R<1> = R([vmvnq_u32(t219[0])]);
		{
			let t222 = splat(1u32);
			t220 = R([vbslq_u32(t219[0], t222[0], t220[0])]);
		}
		{
			t220 = R([vbslq_u32(t221[0], t2[0], t220[0])]);
		}
		x28 = R([vaddq_u32(x28[0], t220[0])]);
		x29 = x29.wrapping_add(x4);
	}
	let mut t223 = live;
	loop {
		let t224 = bits(&t223);
		if t224.count_ones() <= 2 {
			let mut t225 = t224;
			while t225 != 0 {
				let j = t225.trailing_zeros() as usize;
				t225 &= t225 - 1;
				let t226 = core::mem::transmute::<R<1>, [u32; 16]>(x28);
				let mut x28_j: u32 = t226[j];
				let mut x29_j: u32 = x29.wrapping_add(j as u32);
				loop {
					if !(x29_j < x27) { break; }
					let t227: u32;
					if (((x26.wrapping_add((((x29_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
						t227 = 1u32;
					} else {
						t227 = 0u32;
					}
					x28_j = x28_j.wrapping_add(t227);
					x29_j = x29_j.wrapping_add(x4);
				}
				let mut t228 = words1(x28);
				t228[j] = x28_j as u32;
				x28 = regs1(t228);
			}
			break;
		}
		let t229 = iota(x29);
		let t230 = splat(x27);
		let t231: R<1> = R([vcltq_u32(t229[0], t230[0])]);
		t223 = R([vandq_u32(t223[0], t231[0])]);
		if !any(&t223) { break; }
		let mut t232: R<1>;
		if all(&t223) {
			let t233 = (x26 as *const u32).add(x29 as usize);
			t232 = R([vld1q_u32(t233.add(0))]);
		} else {
			let t234 = ix_on(t223, t229);
			let t235 = x26 as *const u32;
			let mut t236 = Z1;
			let t237 = words1(t234);
			t236 = ldj_u32(|j| t235.add(t237[j] as usize) as *const u8);
			t232 = t236;
		}
		let t238: R<1> = R([vcneq_u32(t232[0], t2[0])]);
		let mut t239 = Z1;
		let t240: R<1> = R([vandq_u32(t223[0], t238[0])]);
		let t241: R<1> = R([vbicq_u32(t223[0], t238[0])]);
		{
			let t242 = splat(1u32);
			t239 = R([vbslq_u32(t240[0], t242[0], t239[0])]);
		}
		{
			t239 = R([vbslq_u32(t241[0], t2[0], t239[0])]);
		}
		let t243: R<1> = R([vaddq_u32(x28[0], t239[0])]);
		x28 = R([vbslq_u32(t223[0], t243[0], x28[0])]);
		let t244: R<1> = R([vandq_u32(t223[0], live[0])]);
		x29 = x29.wrapping_add(x4);
	}
	let t245 = i1900aeba042390b3(l, lid0, splat(u32::MAX), x28, x3, x4, arg8);
	x28 = splat(t245);
	let t246: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t247: R<1> = R([vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t246[0])]);
	{
		let t248 = splat(x2);
		let t249: R<1> = R([vaddq_u32(t248[0], x7[0])]);
		let t250: R<1>;
		let t251 = bits(&t247);
		let t252 = core::mem::transmute::<R<1>, [u32; 16]>(t249);
		let t253 = core::mem::transmute::<R<1>, [u32; 16]>(x28);
		let mut t254 = [0u32; 16];
		let mut t255 = t251;
		while t255 != 0 {
			let j = t255.trailing_zeros() as usize;
			t255 &= t255 - 1;
			let t256 = ic5de1b2bef998174(l, lid0, x1, t252[j], (t253[j] as usize).wrapping_mul(1) as u64);
			t254[j] = t256;
		}
		t250 = core::mem::transmute::<[u32; 16], R<1>>(t254);
		x30 = t250;
		if x25 {
			let t257: R<2>;
			let t258 = bits(&t247);
			let mut t259 = [0u32; 32];
			let mut t260 = t258;
			while t260 != 0 {
				let j = t260.trailing_zeros() as usize;
				t260 &= t260 - 1;
				let t261 = i421b93e78ad0d1d4(l, lid0, (x0.wrapping_add(24usize) as *const i64).read_unaligned());
				let t262: u64 = t261;
				t259[j] = t262 as u32;
				t259[16 + j] = (t262 >> 32) as u32;
			}
			t257 = core::mem::transmute::<[u32; 32], R<2>>(t259);
			let t263: R<1>;
			let t264 = bits(&t247);
			let t265 = core::mem::transmute::<R<1>, [u32; 16]>(x30);
			let t266 = core::mem::transmute::<R<2>, [u32; 32]>(t257);
			let mut t267 = [0u32; 16];
			let mut t268 = t264;
			while t268 != 0 {
				let j = t268.trailing_zeros() as usize;
				t268 &= t268 - 1;
				let t269 = ic5de1b2bef998174(l, lid0, x1, t265[j], (t266[16 + j] as u64) << 32 | t266[j] as u64);
				t267[j] = t269;
			}
			t263 = core::mem::transmute::<[u32; 16], R<1>>(t267);
		}
	}
	let t270 = cat_w(lo(x28), Z1);
	let t271 = i90dca857219f549d(l, lid0, splat(u32::MAX), t270);
	let t272: u32;
	if x25 {
		let t273 = i421b93e78ad0d1d4(l, lid0, (x0.wrapping_add(24usize) as *const i64).read_unaligned());
		t272 = ib74f182592f6f703(l, lid0, splat(u32::MAX), t273);
	} else {
		t272 = 0u32;
	}
	let t274 = splat(t272);
	let t275: R<1> = R([vaddq_u32(t271[0], t274[0])]);
	x7 = R([vaddq_u32(x7[0], t275[0])]);
	res = ibabe63f1d019ea4c(l, lid0, x26, x27, x1, x2, x7, x3, x4, arg8);
	return res;
}

/// `merge_ranks_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if75c70fdfb518d91(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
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
		let t6: u32 = ((t2.as_ptr() as *const *const u8).read_unaligned().wrapping_add(20usize) as *const u32).read_unaligned();
		let t7 = i3587e9efd9ca59e9(l, lid0, live, t6, t5);
		let t8 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t9 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t10 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t11: u32 = (t8.as_ptr() as *const u32).read_unaligned().wrapping_add((t9.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t10);
		t4 = i3587e9efd9ca59e9(l, lid0, live, t7, t11);
	}
	res = t4;
	return res;
}

/// `phase_place`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7768fbeb63abe7e(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8, x3: u32, x4: u32, x5: u32, arg8: *const u8) {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x7, mut x8, mut x11, mut x14, mut x15, mut x16, mut x18, mut x12_0, mut x13_0, mut x12_4, mut x13_4] = [Z1; 11];
	let mut live = splat(u32::MAX);
	let t0 = iota(x1i);
	let t1 = ld_u64(x1b as *const u8, t0, 64);
	let t2 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t0, 64);
	let t3 = splat(4u32.wrapping_mul(x3));
	let t4: R<1> = R([vaddq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([t4[0]]);
	let t6 = t1 + cat_w(t5, Z1);
	x7 = lda_u32(t6, splat(u32::MAX));
	let t7 = ld_u64(x1b as *const u8, t0, 64);
	let t8 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t0, 64);
	let t9 = splat(4u32.wrapping_mul(x3));
	let t10: R<1> = R([vaddq_u32(t8[0], t9[0])]);
	let t11: R<1> = R([t10[0]]);
	let t12 = t7 + cat_w(t11, Z1);
	x8 = lda_u32(t12, splat(u32::MAX));
	x9 = 0u32;
	loop {
		if !(x9 < 64u32) { break; }
		x10 = x4.wrapping_add(x3.wrapping_mul(64u32).wrapping_add(x9));
		let t13 = iota(x0i);
		let t14 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t13, 48);
		let t15 = iota(x10);
		let t16: R<1> = R([vcltq_u32(t15[0], t14[0])]);
		let t17 = iota(x4.wrapping_add(x9));
		let t18 = splat(64u32);
		let t19: R<1> = R([vcltq_u32(t17[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(t19[0], t16[0])]);
		let mut t21 = Z1;
		let t22: R<1> = R([vmvnq_u32(t20[0])]);
		if any(&t20) {
			let t23 = ix_on(t20, t0);
			let t24 = ld_u64(x1b as *const u8, t23, 64);
			let t25 = ix_on(t20, t0);
			let t26 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t25, 64);
			let t27: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t28: R<1> = R([vaddq_u32(t26[0], t27[0])]);
			let t29: R<1> = R([t28[0]]);
			let t30 = t24 + cat_w(t29, Z1);
			let t31 = lda_u32(t30, t20);
			t21 = R([vbslq_u32(t20[0], t31[0], t21[0])]);
		}
		{
			let t32 = splat(0i32 as u32);
			t21 = R([vbslq_u32(t22[0], t32[0], t21[0])]);
		}
		x11 = t21;
		let t33 = splat(0i32 as u32);
		let t34: R<1> = R([vcneq_u32(x11[0], t33[0])]);
		let mut t35 = Z1;
		let t36: R<1> = R([vmvnq_u32(t34[0])]);
		{
			let t37 = splat(1u32);
			t35 = R([vbslq_u32(t34[0], t37[0], t35[0])]);
		}
		{
			let t38 = Z1;
			t35 = R([vbslq_u32(t36[0], t38[0], t35[0])]);
		}
		let t39 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t35, x4, x5, arg8);
		let t40 = iota(0u32);
		x12_0 = ld_u32((t39.as_ptr() as *const u8) as *const u8, t40, 8);
		x12_4 = ld_u32((t39.as_ptr() as *const u8).wrapping_add(4) as *const u8, t40, 8);
		let t41: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x11[0]), vreinterpretq_s32_u32(t33[0]))]);
		let mut t42 = Z1;
		let t43: R<1> = R([vmvnq_u32(t41[0])]);
		{
			let t44 = splat(1u32);
			t42 = R([vbslq_u32(t41[0], t44[0], t42[0])]);
		}
		{
			let t45 = Z1;
			t42 = R([vbslq_u32(t43[0], t45[0], t42[0])]);
		}
		let t46 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t42, x4, x5, arg8);
		x13_0 = ld_u32((t46.as_ptr() as *const u8) as *const u8, t40, 8);
		x13_4 = ld_u32((t46.as_ptr() as *const u8).wrapping_add(4) as *const u8, t40, 8);
		let t47: R<1> = R([vcneq_u32(x11[0], t33[0])]);
		if any(&t47) {
			x14 = R([vaddq_u32(x7[0], x12_0[0])]);
			x15 = R([vaddq_u32(x8[0], x13_0[0])]);
			let t48 = ix_on(t47, t0);
			let t49 = ld_u64(x1b as *const u8, t48, 64);
			let t50 = ix_on(t47, t0);
			let t51 = ld_u64(x1b as *const u8, t50, 64);
			let t52 = ix_on(t47, t0);
			let t53 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t52, 64);
			let t54 = ix_on(t47, t0);
			let t55 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t54, 64);
			let t56: R<1>;
			let t57 = bits(&t47);
			if t57.count_ones() <= 2 {
				let t58 = core::mem::transmute::<R<2>, [u32; 32]>(t51);
				let t59 = core::mem::transmute::<R<1>, [u32; 16]>(t53);
				let t60 = core::mem::transmute::<R<1>, [u32; 16]>(t55);
				let mut t61 = [0u32; 16];
				let mut t62 = t57;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = ied48224a11c59d7f(l, lid0, splat(u32::MAX), ((t58[16 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, 12u32, t59[j], t60[j]);
					t61[j] = t63;
				}
				t56 = core::mem::transmute::<[u32; 16], R<1>>(t61);
			} else {
				t56 = i869658fcd4733343(l, lid0, t47, t51, 12u32, t53, t55);
			}
			let t64: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t65: R<1> = R([vaddq_u32(t56[0], t64[0])]);
			let t66: R<1> = R([t65[0]]);
			let t67 = t49 + cat_w(t66, Z1);
			x16 = lda_u32(t67, t47);
			let t68 = ix_on(t47, t0);
			let t69 = ld_u64(x1b as *const u8, t68, 64);
			let t70 = ix_on(t47, t0);
			let t71 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t70, 64);
			let t72 = splat(4u32);
			let t73: R<1> = R([vmulq_u32(t72[0], x14[0])]);
			let t74: R<1> = R([vaddq_u32(t71[0], t73[0])]);
			let t75: R<1> = R([t74[0]]);
			let t76 = t69 + cat_w(t75, Z1);
			sta_u32(t76, t47, x16);
			let t77: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x11[0]), vreinterpretq_s32_u32(t33[0]))]);
			let mut t78 = Z1;
			let t79: R<1> = R([vandq_u32(t47[0], t77[0])]);
			let t80: R<1> = R([vbicq_u32(t47[0], t77[0])]);
			{
				let t81 = splat(1u32);
				t78 = R([vbslq_u32(t79[0], t81[0], t78[0])]);
			}
			{
				let t82 = splat(4294967295u32);
				t78 = R([vbslq_u32(t80[0], t82[0], t78[0])]);
			}
			let t83 = ix_on(t47, t0);
			let t84 = ld_u64(x1b as *const u8, t83, 64);
			let t85 = ix_on(t47, t0);
			let t86 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t85, 64);
			let t87: R<1> = R([vmulq_u32(t72[0], x14[0])]);
			let t88: R<1> = R([vaddq_u32(t86[0], t87[0])]);
			let t89: R<1> = R([t88[0]]);
			let t90 = t84 + cat_w(t89, Z1);
			sta_u32(t90, t47, t78);
			let t91 = ix_on(t47, t0);
			let t92 = ld_u64(x1b as *const u8, t91, 64);
			let t93 = ix_on(t47, t0);
			let t94 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t93, 64);
			let t95: R<1> = R([vmulq_u32(t72[0], x14[0])]);
			let t96: R<1> = R([vaddq_u32(t94[0], t95[0])]);
			let t97: R<1> = R([t96[0]]);
			let t98 = t92 + cat_w(t97, Z1);
			sta_u32(t98, t47, x15);
			let t99: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x11[0]), vreinterpretq_s32_u32(t33[0]))]);
			let t100 = ix_on(t47, t13);
			let t101 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t100, 48);
			let t102 = t101 + splat64(12u64);
			let t103 = lda_u32(t102, t47);
			let t104 = Z1;
			let t105: R<1> = R([vcneq_u32(t103[0], t104[0])]);
			let t106: R<1> = R([vandq_u32(t99[0], t105[0])]);
			let t107: R<1> = R([vandq_u32(t47[0], t106[0])]);
			if any(&t107) {
				let t108 = ix_on(t107, t0);
				let t109 = ld_u64(x1b as *const u8, t108, 64);
				let t110 = ix_on(t107, t0);
				let t111 = ld_u32(x1b.wrapping_add(60u64 as usize) as *const u8, t110, 64);
				let t112: R<1> = R([vmulq_u32(t72[0], x15[0])]);
				let t113: R<1> = R([vaddq_u32(t111[0], t112[0])]);
				let t114: R<1> = R([t113[0]]);
				let t115 = t109 + cat_w(t114, Z1);
				sta_u32(t115, t107, x16);
			}
			let t116: R<1> = R([vbicq_u32(t47[0], t106[0])]);
			if any(&t116) {
				let t117: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x11[0]), vreinterpretq_s32_u32(t33[0]))]);
				let t118: R<1> = R([vandq_u32(t116[0], t117[0])]);
				if any(&t118) {
					x17 = 0u32;
					let t119: R<1>;
					let t120 = bits(&t118);
					if t120.count_ones() <= 2 {
						let mut t121 = [0u32; 16];
						let mut t122 = t120;
						while t122 != 0 {
							let j = t122.trailing_zeros() as usize;
							t122 &= t122 - 1;
							let t123 = icc6aaa53443cdadb(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(48)));
							t121[j] = t123;
						}
						t119 = core::mem::transmute::<[u32; 16], R<1>>(t121);
					} else {
						t119 = i54ce8d1602b191d5(l, lid0, t118, x0b, x0i);
					}
					x18 = t119;
					let mut t124 = t118;
					loop {
						let t125 = splat(x17);
						let t126: R<1> = R([vcltq_u32(t125[0], x18[0])]);
						t124 = R([vandq_u32(t124[0], t126[0])]);
						if !any(&t124) { break; }
						let t127: R<1>;
						let t128 = bits(&t124);
						if t128.count_ones() <= 2 {
							let mut t129 = [0u32; 16];
							let mut t130 = t128;
							while t130 != 0 {
								let j = t130.trailing_zeros() as usize;
								t130 &= t130 - 1;
								let t131 = i5d1e6755a9f85b05(l, lid0, splat(u32::MAX), x2);
								t129[j] = t131;
							}
							t127 = core::mem::transmute::<[u32; 16], R<1>>(t129);
						} else {
							let t132 = i5d1e6755a9f85b05(l, lid0, t124, x2);
							t127 = splat(t132);
						}
						let t133 = splat(x17);
						let t134 = iaae0f4af55811534(l, lid0, t124, x0b, x0i, x16, t133);
						i86775277cdb3258d(l, lid0, t124, x2, t127, x15, x17, t134);
						let t135: R<1> = R([vandq_u32(t124[0], live[0])]);
						let t136 = x17;
						x17 = x17.wrapping_add(1u32);
					}
				}
			}
		}
		x7 = R([vaddq_u32(x7[0], x12_4[0])]);
		x8 = R([vaddq_u32(x8[0], x13_4[0])]);
		x9 = x9.wrapping_add(x5);
	}
}

/// `sha_block`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if797aa93273647d8(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) {
	let mut x5 = [0u8; 256];
	let mut x6: [R<1>; 64] = [Z1; 64];
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x24: u32 = 0;
	let [mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x25, mut x26, mut x27, mut x28, mut x29] = [Z1; 15];
	let mut live = splat(u32::MAX);
	if true { core::ptr::write_bytes((x5.as_mut_ptr() as *const u8) as *mut u8, 0, 256); }
	((x5.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(1116352408u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(1899447441u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(3049323471u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(3921009573u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(961987163u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(1508970993u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u32).write_unaligned(2453635748u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u32).write_unaligned(2870763221u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u32).write_unaligned(3624381080u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(36) as *mut u32).write_unaligned(310598401u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u32).write_unaligned(607225278u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(44) as *mut u32).write_unaligned(1426881987u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(48) as *mut u32).write_unaligned(1925078388u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(52) as *mut u32).write_unaligned(2162078206u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(56) as *mut u32).write_unaligned(2614888103u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(60) as *mut u32).write_unaligned(3248222580u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u32).write_unaligned(3835390401u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(68) as *mut u32).write_unaligned(4022224774u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(72) as *mut u32).write_unaligned(264347078u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(76) as *mut u32).write_unaligned(604807628u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(80) as *mut u32).write_unaligned(770255983u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(84) as *mut u32).write_unaligned(1249150122u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(88) as *mut u32).write_unaligned(1555081692u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(92) as *mut u32).write_unaligned(1996064986u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(96) as *mut u32).write_unaligned(2554220882u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(100) as *mut u32).write_unaligned(2821834349u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(104) as *mut u32).write_unaligned(2952996808u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(108) as *mut u32).write_unaligned(3210313671u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(112) as *mut u32).write_unaligned(3336571891u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(116) as *mut u32).write_unaligned(3584528711u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(120) as *mut u32).write_unaligned(113926993u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(124) as *mut u32).write_unaligned(338241895u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u32).write_unaligned(666307205u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u32).write_unaligned(773529912u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(136) as *mut u32).write_unaligned(1294757372u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(140) as *mut u32).write_unaligned(1396182291u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(144) as *mut u32).write_unaligned(1695183700u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(148) as *mut u32).write_unaligned(1986661051u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(152) as *mut u32).write_unaligned(2177026350u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(156) as *mut u32).write_unaligned(2456956037u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(160) as *mut u32).write_unaligned(2730485921u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(164) as *mut u32).write_unaligned(2820302411u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(168) as *mut u32).write_unaligned(3259730800u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(172) as *mut u32).write_unaligned(3345764771u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(176) as *mut u32).write_unaligned(3516065817u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(180) as *mut u32).write_unaligned(3600352804u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(184) as *mut u32).write_unaligned(4094571909u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(188) as *mut u32).write_unaligned(275423344u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(192) as *mut u32).write_unaligned(430227734u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(196) as *mut u32).write_unaligned(506948616u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(200) as *mut u32).write_unaligned(659060556u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(204) as *mut u32).write_unaligned(883997877u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(208) as *mut u32).write_unaligned(958139571u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(212) as *mut u32).write_unaligned(1322822218u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(216) as *mut u32).write_unaligned(1537002063u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(220) as *mut u32).write_unaligned(1747873779u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(224) as *mut u32).write_unaligned(1955562222u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(228) as *mut u32).write_unaligned(2024104815u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(232) as *mut u32).write_unaligned(2227730452u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(236) as *mut u32).write_unaligned(2361852424u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(240) as *mut u32).write_unaligned(2428436474u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(244) as *mut u32).write_unaligned(2756734187u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(248) as *mut u32).write_unaligned(3204031479u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(252) as *mut u32).write_unaligned(3329325298u32);
	x7 = 0u32;
	loop {
		if !(x7 < 16u32) { break; }
		x8 = 0u32;
		x9 = 0u32;
		loop {
			if !(x9 < 4u32) { break; }
			x10 = 64u32.wrapping_mul(x4).wrapping_add(4u32.wrapping_mul(x7)).wrapping_add(x9);
			if ((x10) < (x3)) {
				x11 = (x1.wrapping_add((x2.wrapping_add(x10) as u64) as usize) as *const u8).read_unaligned() as u32;
			} else {
				if ((x10) == (x3)) {
					x11 = 128u32;
				} else {
					x11 = 0u32;
				}
			}
			x8 = x8.wrapping_shl(8u32 as u32) | x11;
			let t0 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t1 = (x7 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(x8);
		x6[t1] = t2;
		let t3 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x12 = x3.wrapping_add(9u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
	if (((x4).wrapping_add(1u32)) == (x12)) {
		let t4 = 14u64.wrapping_mul(4u64) as usize / 4;
		let t5 = splat(x3.wrapping_shr(29u32 as u32));
		x6[t4] = t5;
		let t6 = 15u64.wrapping_mul(4u64) as usize / 4;
		let t7 = splat(x3.wrapping_shl(3u32 as u32));
		x6[t6] = t7;
	}
	x13 = 16u32;
	loop {
		if !(x13 < 64u32) { break; }
		let t8 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t9 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x6[t8], 7u32);
		let t10 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t11 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x6[t10], 18u32);
		let t12: R<1> = R([veorq_u32(t9[0], t11[0])]);
		let t13 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t14: R<1> = R([vshlq_u32(x6[t13][0], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))]);
		x14 = R([veorq_u32(t12[0], t14[0])]);
		let t15 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t16 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x6[t15], 17u32);
		let t17 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t18 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x6[t17], 19u32);
		let t19: R<1> = R([veorq_u32(t16[0], t18[0])]);
		let t20 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t21: R<1> = R([vshlq_u32(x6[t20][0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
		x15 = R([veorq_u32(t19[0], t21[0])]);
		let t22 = (x13.wrapping_sub(16u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t23: R<1> = R([vaddq_u32(x6[t22][0], x14[0])]);
		let t24 = (x13.wrapping_sub(7u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t25: R<1> = R([vaddq_u32(t23[0], x6[t24][0])]);
		let t26: R<1> = R([vaddq_u32(t25[0], x15[0])]);
		let t27 = (x13 as u64).wrapping_mul(4u64) as usize / 4;
		x6[t27] = t26;
		let t28 = x13;
		x13 = x13.wrapping_add(1u32);
	}
	x16 = splat((x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = splat((x0.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = splat((x0.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = splat((x0.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x20 = splat((x0.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x21 = splat((x0.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x22 = splat((x0.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x23 = splat((x0.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x24 = 0u32;
	loop {
		if !(x24 < 64u32) { break; }
		let t29 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x20, 6u32);
		let t30 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x20, 11u32);
		let t31: R<1> = R([veorq_u32(t29[0], t30[0])]);
		let t32 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x20, 25u32);
		x25 = R([veorq_u32(t31[0], t32[0])]);
		let t33: R<1> = R([vandq_u32(x20[0], x21[0])]);
		let t34: R<1> = R([vmvnq_u32(x20[0])]);
		let t35: R<1> = R([vandq_u32(t34[0], x22[0])]);
		x26 = R([veorq_u32(t33[0], t35[0])]);
		let t36: R<1> = R([vaddq_u32(x23[0], x25[0])]);
		let t37: R<1> = R([vaddq_u32(t36[0], x26[0])]);
		let t38 = splat(((x5.as_mut_ptr() as *const u8).wrapping_add((x24 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t39: R<1> = R([vaddq_u32(t37[0], t38[0])]);
		let t40 = (x24 as u64).wrapping_mul(4u64) as usize / 4;
		x27 = R([vaddq_u32(t39[0], x6[t40][0])]);
		let t41 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x16, 2u32);
		let t42 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x16, 13u32);
		let t43: R<1> = R([veorq_u32(t41[0], t42[0])]);
		let t44 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x16, 22u32);
		x28 = R([veorq_u32(t43[0], t44[0])]);
		let t45: R<1> = R([vandq_u32(x16[0], x17[0])]);
		let t46: R<1> = R([vandq_u32(x16[0], x18[0])]);
		let t47: R<1> = R([veorq_u32(t45[0], t46[0])]);
		let t48: R<1> = R([vandq_u32(x17[0], x18[0])]);
		x29 = R([veorq_u32(t47[0], t48[0])]);
		x23 = x22;
		x22 = x21;
		x21 = x20;
		x20 = R([vaddq_u32(x19[0], x27[0])]);
		x19 = x18;
		x18 = x17;
		x17 = x16;
		let t49: R<1> = R([vaddq_u32(x27[0], x28[0])]);
		x16 = R([vaddq_u32(t49[0], x29[0])]);
		let t50 = x24;
		x24 = x24.wrapping_add(1u32);
	}
	let t51 = splat((x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t52: R<1> = R([vaddq_u32(t51[0], x16[0])]);
	(x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<15>(t52[0]));
	let t53 = splat((x0.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t54: R<1> = R([vaddq_u32(t53[0], x17[0])]);
	(x0.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<15>(t54[0]));
	let t55 = splat((x0.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t56: R<1> = R([vaddq_u32(t55[0], x18[0])]);
	(x0.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<15>(t56[0]));
	let t57 = splat((x0.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t58: R<1> = R([vaddq_u32(t57[0], x19[0])]);
	(x0.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<15>(t58[0]));
	let t59 = splat((x0.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t60: R<1> = R([vaddq_u32(t59[0], x20[0])]);
	(x0.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<15>(t60[0]));
	let t61 = splat((x0.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t62: R<1> = R([vaddq_u32(t61[0], x21[0])]);
	(x0.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<15>(t62[0]));
	let t63 = splat((x0.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t64: R<1> = R([vaddq_u32(t63[0], x22[0])]);
	(x0.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<15>(t64[0]));
	let t65 = splat((x0.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t66: R<1> = R([vaddq_u32(t65[0], x23[0])]);
	(x0.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<15>(t66[0]));
}

/// `wave_head_header_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7c87d6f09d6e60c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ia4360e3f4d00b0d2(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ia4360e3f4d00b0d2(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `killed_above`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if804f3aef80d692f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	let t0 = i8311b69d8a8d79a0(l, lid0, live, x0, x1, x3);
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
			let t7 = i290fa16bad31cb97(l, lid0, t4, x0.wrapping_add((x4 as u64).wrapping_mul(80u64) as usize), x0, x1, x2, x3);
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

