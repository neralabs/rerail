//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_lower`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7148e491e9cbd694(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x17: bool = false;
	let mut x28: u32 = 0;
	let mut x39: u32 = 0;
	let mut x48: u32 = 0;
	let mut x58: u32 = 0;
	let mut x66: u32 = 0;
	let [mut x8, mut x11, mut x12, mut x13, mut x16, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x29, mut x34, mut x35, mut x36, mut x37, mut x38, mut x40, mut x42, mut x43, mut x44, mut x45, mut x46, mut x47, mut x49, mut x50, mut x51, mut x52, mut x53, mut x55, mut x56, mut x57, mut x59, mut x61, mut x62, mut x63, mut x64, mut x65, mut x67, mut x69, mut x70, mut x71, mut x72] = [Z1; 43];
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x14, mut x15, mut x18, mut x19, mut x26, mut x27, mut x30, mut x31, mut x32, mut x33, mut x41, mut x54, mut x60, mut x68] = [Z2; 19];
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
		x8 = iec2ec8e54707aa58(l, lid0, live, x0, x1, x5, x6);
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
		let t25 = splat64(0i64 as u64);
		x14 = t25;
		x15 = t25;
		x16 = t8;
		x17 = 1i32 != 0;
		x18 = t25;
		x19 = t25;
		let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x20 = i51d611231c342a04(l, lid0, live, x0, x5, x6, t26, t25, t25);
		let mut t27 = live;
		loop {
			let t28: R<1> = R([vcneq_u32(x20[0], t1[0])]);
			t27 = R([vandq_u32(t27[0], t28[0])]);
			if !any(&t27) { break; }
			x18 = i7d19448374910ed6(l, lid0, t27, x0, x20);
			x19 = i4482cd6f36c0d1a2(l, lid0, t27, x0, x20);
			x17 = 0i32 != 0;
			let mut t29 = splat(if x3 > 0u32 { u32::MAX } else { 0 });
			if (((x3) > (0u32))) {
				let t30 = splat(a2);
				let t31 = splat(4u32);
				let t32 = i35c2d45e0abb7129(l, lid0, t27, t5, t30, x20, t31);
				t29 = ne64(t32, x9);
			}
			let t33: R<1> = R([vandq_u32(t27[0], t29[0])]);
			{
				let t34 = x16;
				x16 = R([vsubq_u32(x16[0], t33[0])]);
				let t35 = splat(x3);
				let t36: R<1> = R([vceqq_u32(x16[0], t35[0])]);
				let t37: R<1> = R([vandq_u32(t33[0], t36[0])]);
				{
					x11 = R([vbslq_u32(t37[0], x20[0], x11[0])]);
					x14 = R(core::array::from_fn(|r| vbslq_u32(t37[0], x18[r], x14[r])));
					x15 = R(core::array::from_fn(|r| vbslq_u32(t37[0], x19[r], x15[r])));
					x12 = R([vbslq_u32(t37[0], x13[0], x12[0])]);
				}
			}
			let t38 = x13;
			x13 = R([vsubq_u32(x13[0], t27[0])]);
			let t39: R<1> = R([vandq_u32(t27[0], live[0])]);
			let t40 = splat(if x17 { u32::MAX } else { 0 });
			x20 = i51d611231c342a04(l, lid0, t39, x0, x5, x6, t40, x18, x19);
		}
		let t41 = splat64(((-1i32) as i64) as u64);
		let t42 = splat64(((-1i32) as i64) as u64);
		x21 = ibc0de9185dc3a746(l, lid0, live, x0, x5, x6, t41, t42);
		let t43: R<1> = R([x5[0]]);
		let t44: R<1> = R([vaddq_u32(x4[0], t8[0])]);
		let t45 = words1(t44);
		stj_u32(live, t43, |j| (x1 as *mut u8).add(t45[j] as usize * 1));
		let t46: R<1> = R([x6[0]]);
		let t47 = splat(4u32);
		let t48: R<1> = R([vaddq_u32(x4[0], t47[0])]);
		let t49 = words1(t48);
		stj_u32(live, t46, |j| (x1 as *mut u8).add(t49[j] as usize * 1));
		let t50: R<1> = R([x7[0]]);
		let t51 = splat(8u32);
		let t52: R<1> = R([vaddq_u32(x4[0], t51[0])]);
		let t53 = words1(t52);
		stj_u32(live, t50, |j| (x1 as *mut u8).add(t53[j] as usize * 1));
		let t54 = ia5d4f8d59d0e9524(l, lid0, live, x0, x5);
		let t55 = splat(12u32);
		let t56: R<1> = R([vaddq_u32(x4[0], t55[0])]);
		let t57 = words1(t56);
		stj_u32(live, t54, |j| (x1 as *mut u8).add(t57[j] as usize * 1));
		let t58 = splat(16u32);
		let t59: R<1> = R([vaddq_u32(x4[0], t58[0])]);
		let t60 = words1(t59);
		stj_u32(live, x12, |j| (x1 as *mut u8).add(t60[j] as usize * 1));
		let mut t61 = Z1;
		let t62: R<1> = R([vandq_u32(live[0], x8[0])]);
		let t63: R<1> = R([vbicq_u32(live[0], x8[0])]);
		{
			t61 = R([vbslq_u32(t62[0], t8[0], t61[0])]);
		}
		{
			t61 = R([vbslq_u32(t63[0], t9[0], t61[0])]);
		}
		let t64 = splat(20u32);
		let t65: R<1> = R([vaddq_u32(x4[0], t64[0])]);
		let t66 = words1(t65);
		stj_u32(live, t61, |j| (x1 as *mut u8).add(t66[j] as usize * 1));
		let t67 = splat(24u32);
		let t68: R<1> = R([vaddq_u32(x4[0], t67[0])]);
		let t69 = words1(t68);
		stj_u32(live, x13, |j| (x1 as *mut u8).add(t69[j] as usize * 1));
		let t70 = splat(28u32);
		let t71: R<1> = R([vaddq_u32(x4[0], t70[0])]);
		let t72 = words1(t71);
		stj_u32(live, t8, |j| (x1 as *mut u8).add(t72[j] as usize * 1));
		let t73 = splat(32u32);
		let t74: R<1> = R([vaddq_u32(x4[0], t73[0])]);
		let t75 = words1(t74);
		stj_u32(live, x21, |j| (x1 as *mut u8).add(t75[j] as usize * 1));
		let t76 = splat(36u32);
		let t77: R<1> = R([vaddq_u32(x4[0], t76[0])]);
		let t78 = words1(t77);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t78[j] as usize * 1));
		let t79 = splat(40u32);
		let t80: R<1> = R([vaddq_u32(x4[0], t79[0])]);
		let t81 = splat(x3);
		let t82 = words1(t80);
		stj_u32(live, t81, |j| (x1 as *mut u8).add(t82[j] as usize * 1));
		let t83 = splat(44u32);
		let t84: R<1> = R([vaddq_u32(x4[0], t83[0])]);
		let t85 = words1(t84);
		stj_u32(live, t8, |j| (x1 as *mut u8).add(t85[j] as usize * 1));
		x22 = t55;
		x23 = t8;
		x24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x25 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x26 = t25;
		x27 = t25;
		x28 = 0u32;
		let mut t86 = live;
		loop {
			let t87 = splat(x28);
			let t88: R<1> = R([vcltq_u32(t87[0], x13[0])]);
			t86 = R([vandq_u32(t86[0], t88[0])]);
			if !any(&t86) { break; }
			let t89: R<1> = R([vcneq_u32(x11[0], t1[0])]);
			let t90: R<1> = R([vandq_u32(vdupq_n_u32(if x28 == 0u32 { u32::MAX } else { 0 }), t89[0])]);
			let t91: R<1> = R([vandq_u32(t86[0], t90[0])]);
			{
				x29 = R([vbslq_u32(t91[0], x11[0], x29[0])]);
			}
			let t92: R<1> = R([vbicq_u32(t86[0], t90[0])]);
			if any(&t92) {
				let t93 = i51d611231c342a04(l, lid0, t92, x0, x5, x6, x24, x26, x27);
				x29 = R([vbslq_u32(t92[0], t93[0], x29[0])]);
				let t94: R<1> = R([vceqq_u32(x29[0], x11[0])]);
				let t95: R<1> = R([vandq_u32(t92[0], t94[0])]);
				if any(&t95) {
					let t96 = i7d19448374910ed6(l, lid0, t95, x0, x29);
					x26 = R(core::array::from_fn(|r| vbslq_u32(t95[0], t96[r], x26[r])));
					let t97 = i4482cd6f36c0d1a2(l, lid0, t95, x0, x29);
					x27 = R(core::array::from_fn(|r| vbslq_u32(t95[0], t97[r], x27[r])));
					let t98 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x24 = R([vbslq_u32(t95[0], t98[0], x24[0])]);
					let t99 = i51d611231c342a04(l, lid0, t95, x0, x5, x6, x24, x26, x27);
					x29 = R([vbslq_u32(t95[0], t99[0], x29[0])]);
				}
				let t100 = i7d19448374910ed6(l, lid0, t92, x0, x29);
				x26 = R(core::array::from_fn(|r| vbslq_u32(t92[0], t100[r], x26[r])));
				let t101 = i4482cd6f36c0d1a2(l, lid0, t92, x0, x29);
				x27 = R(core::array::from_fn(|r| vbslq_u32(t92[0], t101[r], x27[r])));
				let t102 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x24 = R([vbslq_u32(t92[0], t102[0], x24[0])]);
			}
			x30 = i7d19448374910ed6(l, lid0, t86, x0, x29);
			x31 = i4482cd6f36c0d1a2(l, lid0, t86, x0, x29);
			let t103 = splat(a2);
			x32 = i35c2d45e0abb7129(l, lid0, t86, t5, t103, x29, t47);
			let t104 = splat(5u32);
			x33 = i35c2d45e0abb7129(l, lid0, t86, t5, t103, x29, t104);
			x34 = ibc0de9185dc3a746(l, lid0, t86, x0, x5, x6, x30, x31);
			let t105: R<1> = R([vcneq_u32(x11[0], t1[0])]);
			x35 = R([vandq_u32(vdupq_n_u32(if x28 == 0u32 { u32::MAX } else { 0 }), t105[0])]);
			let t106: R<1> = R([vceqq_u32(x11[0], t1[0])]);
			let t107 = eq64(x32, x9);
			let t108: R<1> = R([vorrq_u32(t106[0], t107[0])]);
			let mut t109 = Z1;
			let t110: R<1> = R([vandq_u32(t86[0], t108[0])]);
			let t111: R<1> = R([vbicq_u32(t86[0], t108[0])]);
			{
				t109 = R([vbslq_u32(t110[0], t8[0], t109[0])]);
			}
			if any(&t111) {
				let mut t112 = Z1;
				let t113: R<1> = R([vandq_u32(t111[0], x35[0])]);
				let t114: R<1> = R([vbicq_u32(t111[0], x35[0])]);
				{
					t112 = R([vbslq_u32(t113[0], t10[0], t112[0])]);
				}
				if any(&t114) {
					let t115: R<1>;
					let t116 = bits(&t114);
					if t116.count_ones() <= 2 {
						let t117 = core::mem::transmute::<R<2>, [u32; 32]>(x30);
						let t118 = core::mem::transmute::<R<2>, [u32; 32]>(x31);
						let t119 = core::mem::transmute::<R<2>, [u32; 32]>(x14);
						let t120 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
						let mut t121 = [0u32; 16];
						let mut t122 = t116;
						while t122 != 0 {
							let j = t122.trailing_zeros() as usize;
							t122 &= t122 - 1;
							let t123 = id7d7f69100d8cba3(l, lid0, splat(u32::MAX), ((t117[16 + j] as u64) << 32 | t117[j] as u64) as i64, ((t118[16 + j] as u64) << 32 | t118[j] as u64) as i64, ((t119[16 + j] as u64) << 32 | t119[j] as u64) as i64, ((t120[16 + j] as u64) << 32 | t120[j] as u64) as i64);
							t121[j] = if t123 { u32::MAX } else { 0 };
						}
						t115 = core::mem::transmute::<[u32; 16], R<1>>(t121);
					} else {
						t115 = i5a57ff17ddeab67d(l, lid0, t114, x30, x31, x14, x15);
					}
					let mut t124 = Z1;
					let t125: R<1> = R([vandq_u32(t114[0], t115[0])]);
					let t126: R<1> = R([vbicq_u32(t114[0], t115[0])]);
					{
						t124 = R([vbslq_u32(t125[0], t8[0], t124[0])]);
					}
					{
						t124 = R([vbslq_u32(t126[0], t9[0], t124[0])]);
					}
					t112 = R([vbslq_u32(t114[0], t124[0], t112[0])]);
				}
				t109 = R([vbslq_u32(t111[0], t112[0], t109[0])]);
			}
			x36 = t109;
			x37 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			x38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			x39 = 0u32;
			let mut t127 = t86;
			loop {
				let t128 = splat(x39);
				let t129: R<1> = R([vcltq_u32(t128[0], x34[0])]);
				t127 = R([vandq_u32(t127[0], t129[0])]);
				if !any(&t127) { break; }
				let t130 = splat(x39);
				x40 = ic410caec45c8c914(l, lid0, t127, x0, x5, x6, x30, x31, t130);
				let t131: R<1> = R([vceqq_u32(x40[0], t1[0])]);
				let t132: R<1> = R([vandq_u32(t127[0], t131[0])]);
				{
					res = R([vbslq_u32(t132[0], t51[0], res[0])]);
					live = R([vbicq_u32(live[0], t132[0])]);
				}
				let t133: R<1> = R([vandq_u32(t127[0], live[0])]);
				if any(&t133) {
					let t134 = cat_w(lo(x40), Z1);
					x42 = ia3b0d74f9fa584b0(l, lid0, t133, x0, x5, t134, &mut x41);
					let t135: R<1> = R([vceqq_u32(x42[0], t8[0])]);
					let t136: R<1> = R([vandq_u32(t133[0], t135[0])]);
					{
						res = R([vbslq_u32(t136[0], t51[0], res[0])]);
						live = R([vbicq_u32(live[0], t136[0])]);
					}
					let t137: R<1> = R([vandq_u32(t133[0], live[0])]);
					if any(&t137) {
						let t138: R<1> = R([vceqq_u32(x42[0], t9[0])]);
						let t139: R<1> = R([vandq_u32(t137[0], t138[0])]);
						let mut t140: R<1> = t138;
						if any(&t139) {
							let t141: R<1>;
							let t142 = bits(&t139);
							if t142.count_ones() <= 2 {
								let t143 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
								let t144 = core::mem::transmute::<R<1>, [u32; 16]>(x22);
								let t145 = core::mem::transmute::<R<2>, [u32; 32]>(x41);
								let mut t146 = [0u32; 16];
								let mut t147 = t142;
								while t147 != 0 {
									let j = t147.trailing_zeros() as usize;
									t147 &= t147 - 1;
									let t148 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t143[j], t144[j], ((t145[16 + j] as u64) << 32 | t145[j] as u64) as i64);
									t146[j] = t148;
								}
								t141 = core::mem::transmute::<[u32; 16], R<1>>(t146);
							} else {
								t141 = ib4ba6d4e10d9f135(l, lid0, t139, x1, x4, x22, x41);
							}
							let t149: R<1> = R([vceqq_u32(t141[0], t1[0])]);
							t140 = R([vbslq_u32(t139[0], t149[0], t140[0])]);
						}
						let t150: R<1> = R([vandq_u32(t137[0], t140[0])]);
						{
							let t151 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x37 = R([vbslq_u32(t150[0], t151[0], x37[0])]);
						}
						let t152 = splat(6u32);
						let t153: R<1> = R([vceqq_u32(x42[0], t152[0])]);
						let t154: R<1> = R([vandq_u32(t137[0], t153[0])]);
						{
							let t155 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x38 = R([vbslq_u32(t154[0], t155[0], x38[0])]);
						}
					}
				}
				let t156: R<1> = R([vandq_u32(t127[0], live[0])]);
				let t157 = x39;
				x39 = x39.wrapping_add(1u32);
				t127 = R([vandq_u32(t127[0], live[0])]);
			}
			let t158: R<1> = R([vandq_u32(t86[0], live[0])]);
			if any(&t158) {
				let t159 = eq64(x32, x9);
				let mut t160 = Z1;
				let t161: R<1> = R([vandq_u32(t158[0], t159[0])]);
				let t162: R<1> = R([vbicq_u32(t158[0], t159[0])]);
				{
					t160 = R([vbslq_u32(t161[0], t1[0], t160[0])]);
				}
				if any(&t162) {
					let t163: R<1>;
					let t164 = bits(&t162);
					if t164.count_ones() <= 2 {
						let t165 = core::mem::transmute::<R<2>, [u32; 32]>(x33);
						let t166 = core::mem::transmute::<R<1>, [u32; 16]>(x34);
						let mut t167 = [0u32; 16];
						let mut t168 = t164;
						while t168 != 0 {
							let j = t168.trailing_zeros() as usize;
							t168 &= t168 - 1;
							let t169 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t165[16 + j] as u64) << 32 | t165[j] as u64) as i64, t166[j]);
							t167[j] = t169;
						}
						t163 = core::mem::transmute::<[u32; 16], R<1>>(t167);
					} else {
						t163 = i7804de745f772c98(l, lid0, t162, x1, x33, x34);
					}
					t160 = R([vbslq_u32(t162[0], t163[0], t160[0])]);
				}
				x43 = t160;
				x46 = t8;
				let t170 = eq64(x32, x9);
				let t171: R<1> = R([vandq_u32(t158[0], t170[0])]);
				if any(&t171) {
					x47 = t1;
					x48 = 0u32;
					let mut t172 = t171;
					loop {
						let t173: R<1> = R([vceqq_u32(x47[0], t1[0])]);
						let t174: R<1> = R([vandq_u32(vdupq_n_u32(if x48 < 6u32 { u32::MAX } else { 0 }), t173[0])]);
						t172 = R([vandq_u32(t172[0], t174[0])]);
						if !any(&t172) { break; }
						let t175: R<2>;
						let t176 = bits(&t172);
						if t176.count_ones() <= 2 {
							let mut t177 = [0u32; 32];
							let mut t178 = t176;
							while t178 != 0 {
								let j = t178.trailing_zeros() as usize;
								t178 &= t178 - 1;
								let t179 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x48));
								let t180: u64 = t179 as u64;
								t177[j] = t180 as u32;
								t177[16 + j] = (t180 >> 32) as u32;
							}
							t175 = core::mem::transmute::<[u32; 32], R<2>>(t177);
						} else {
							let t181 = i33c18fc931fb820f(l, lid0, t172, x1, 7u32.wrapping_add(x48));
							t175 = splat64(t181 as u64);
						}
						let t182 = ne64(t175, splat64(0i64 as u64));
						let t183: R<1> = R([vandq_u32(t172[0], t182[0])]);
						let mut t184: R<1> = t182;
						if any(&t183) {
							let t185: R<2>;
							let t186 = bits(&t183);
							if t186.count_ones() <= 2 {
								let mut t187 = [0u32; 32];
								let mut t188 = t186;
								while t188 != 0 {
									let j = t188.trailing_zeros() as usize;
									t188 &= t188 - 1;
									let t189 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x48));
									let t190: u64 = t189 as u64;
									t187[j] = t190 as u32;
									t187[16 + j] = (t190 >> 32) as u32;
								}
								t185 = core::mem::transmute::<[u32; 32], R<2>>(t187);
							} else {
								let t191 = i33c18fc931fb820f(l, lid0, t183, x1, 7u32.wrapping_add(x48));
								t185 = splat64(t191 as u64);
							}
							let t192 = eq64(t185, x33);
							t184 = R([vbslq_u32(t183[0], t192[0], t184[0])]);
						}
						let t193: R<1> = R([vandq_u32(t172[0], t184[0])]);
						{
							let t194 = splat(x48);
							x47 = R([vbslq_u32(t193[0], t194[0], x47[0])]);
						}
						let t195: R<1> = R([vandq_u32(t172[0], live[0])]);
						let t196 = x48;
						x48 = x48.wrapping_add(1u32);
					}
					let t197: R<1> = R([vceqq_u32(x47[0], t1[0])]);
					let t198: R<1> = R([vandq_u32(t171[0], t197[0])]);
					{
						let t199 = splat(7u32);
						res = R([vbslq_u32(t198[0], t199[0], res[0])]);
						live = R([vbicq_u32(live[0], t198[0])]);
					}
					let t200: R<1> = R([vandq_u32(t171[0], live[0])]);
					if any(&t200) {
						let t201: R<1> = R([vorrq_u32(x37[0], x38[0])]);
						let t202: R<1> = R([vandq_u32(t200[0], t201[0])]);
						{
							res = R([vbslq_u32(t202[0], t104[0], res[0])]);
							live = R([vbicq_u32(live[0], t202[0])]);
						}
						let t203: R<1> = R([vandq_u32(t200[0], live[0])]);
						if any(&t203) {
							x44 = R([vbslq_u32(t203[0], t104[0], x44[0])]);
							x45 = R([vbslq_u32(t203[0], x47[0], x45[0])]);
						}
					}
				}
				let t204: R<1> = R([vbicq_u32(t158[0], t170[0])]);
				if any(&t204) {
					let t205 = eq64(x32, x10);
					let t206: R<1> = R([vandq_u32(t204[0], t205[0])]);
					if any(&t206) {
						let t207: R<1> = R([vmvnq_u32(x35[0])]);
						let t208: R<1> = R([vandq_u32(t207[0], x37[0])]);
						let t209: R<1> = R([vandq_u32(t206[0], t208[0])]);
						{
							res = R([vbslq_u32(t209[0], t47[0], res[0])]);
							live = R([vbicq_u32(live[0], t209[0])]);
						}
						let t210: R<1> = R([vandq_u32(t206[0], live[0])]);
						if any(&t210) {
							let mut t211 = Z1;
							let t212: R<1> = R([vandq_u32(t210[0], x35[0])]);
							let t213: R<1> = R([vbicq_u32(t210[0], x35[0])]);
							{
								t211 = R([vbslq_u32(t212[0], t9[0], t211[0])]);
							}
							{
								t211 = R([vbslq_u32(t213[0], t47[0], t211[0])]);
							}
							x44 = R([vbslq_u32(t210[0], t211[0], x44[0])]);
							let t214: R<1> = R([vceqq_u32(x43[0], t1[0])]);
							let mut t215 = Z1;
							let t216: R<1> = R([vandq_u32(t210[0], t214[0])]);
							let t217: R<1> = R([vbicq_u32(t210[0], t214[0])]);
							{
								let t218 = splat(255u32);
								t215 = R([vbslq_u32(t216[0], t218[0], t215[0])]);
							}
							{
								t215 = R([vbslq_u32(t217[0], x43[0], t215[0])]);
							}
							x45 = R([vbslq_u32(t210[0], t215[0], x45[0])]);
							x46 = R([vbslq_u32(t210[0], t9[0], x46[0])]);
						}
					}
					let t219: R<1> = R([vbicq_u32(t204[0], t205[0])]);
					if any(&t219) {
						let t220: R<1> = R([vandq_u32(x37[0], x25[0])]);
						let t221: R<1> = R([vorrq_u32(x35[0], t220[0])]);
						let mut t222 = Z1;
						let t223: R<1> = R([vandq_u32(t219[0], t221[0])]);
						let t224: R<1> = R([vbicq_u32(t219[0], t221[0])]);
						{
							t222 = R([vbslq_u32(t223[0], t9[0], t222[0])]);
						}
						{
							let mut t225 = Z1;
							let t226: R<1> = R([vandq_u32(t224[0], x37[0])]);
							let t227: R<1> = R([vbicq_u32(t224[0], x37[0])]);
							{
								t225 = R([vbslq_u32(t226[0], t10[0], t225[0])]);
							}
							{
								let t228 = splat(3u32);
								t225 = R([vbslq_u32(t227[0], t228[0], t225[0])]);
							}
							t222 = R([vbslq_u32(t224[0], t225[0], t222[0])]);
						}
						x44 = R([vbslq_u32(t219[0], t222[0], x44[0])]);
						let t229: R<1> = R([vceqq_u32(x43[0], t1[0])]);
						let mut t230 = Z1;
						let t231: R<1> = R([vandq_u32(t219[0], t229[0])]);
						let t232: R<1> = R([vbicq_u32(t219[0], t229[0])]);
						{
							let t233 = splat(255u32);
							t230 = R([vbslq_u32(t231[0], t233[0], t230[0])]);
						}
						{
							t230 = R([vbslq_u32(t232[0], x43[0], t230[0])]);
						}
						x45 = R([vbslq_u32(t219[0], t230[0], x45[0])]);
					}
				}
				let t234: R<1> = R([vandq_u32(t158[0], live[0])]);
				if any(&t234) {
					x49 = t1;
					x50 = splat(255u32);
					let t235: R<1> = R([vceqq_u32(x44[0], t9[0])]);
					let t236: R<1> = R([vceqq_u32(x44[0], t10[0])]);
					let t237: R<1> = R([vorrq_u32(t235[0], t236[0])]);
					let t238: R<1> = R([vandq_u32(t234[0], t237[0])]);
					if any(&t238) {
						let t239: R<1> = R([vceqq_u32(x43[0], t1[0])]);
						let mut t240 = Z1;
						let t241: R<1> = R([vandq_u32(t238[0], t239[0])]);
						let t242: R<1> = R([vbicq_u32(t238[0], t239[0])]);
						{
							t240 = R([vbslq_u32(t241[0], t1[0], t240[0])]);
						}
						if any(&t242) {
							let t243: R<1>;
							let t244 = bits(&t242);
							if t244.count_ones() <= 2 {
								let t245 = core::mem::transmute::<R<1>, [u32; 16]>(x43);
								let mut t246 = [0u32; 16];
								let mut t247 = t244;
								while t247 != 0 {
									let j = t247.trailing_zeros() as usize;
									t247 &= t247 - 1;
									let t248 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t245[j]);
									t246[j] = t248;
								}
								t243 = core::mem::transmute::<[u32; 16], R<1>>(t246);
							} else {
								t243 = i353605ab1b6da8e1(l, lid0, t242, x43);
							}
							t240 = R([vbslq_u32(t242[0], t243[0], t240[0])]);
						}
						x51 = t240;
						x52 = t1;
						let t249: R<1> = R([vcneq_u32(x51[0], t1[0])]);
						let t250: R<1> = R([vandq_u32(t238[0], t249[0])]);
						if any(&t250) {
							x53 = ic410caec45c8c914(l, lid0, t250, x0, x5, x6, x30, x31, x51);
							let t251: R<1> = R([vcneq_u32(x53[0], t1[0])]);
							let t252: R<1> = R([vandq_u32(t250[0], t251[0])]);
							let mut t253: R<1> = t251;
							if any(&t252) {
								let t254 = cat_w(lo(x53), Z1);
								let t255 = ia3b0d74f9fa584b0(l, lid0, t252, x0, x5, t254, &mut x54);
								let t256: R<1> = R([vceqq_u32(t255[0], t9[0])]);
								t253 = R([vbslq_u32(t252[0], t256[0], t253[0])]);
							}
							let t257: R<1> = R([vandq_u32(t250[0], t253[0])]);
							if any(&t257) {
								let t258: R<1>;
								let t259 = bits(&t257);
								if t259.count_ones() <= 2 {
									let t260 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t261 = core::mem::transmute::<R<1>, [u32; 16]>(x22);
									let t262 = core::mem::transmute::<R<2>, [u32; 32]>(x54);
									let mut t263 = [0u32; 16];
									let mut t264 = t259;
									while t264 != 0 {
										let j = t264.trailing_zeros() as usize;
										t264 &= t264 - 1;
										let t265 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t260[j], t261[j], ((t262[16 + j] as u64) << 32 | t262[j] as u64) as i64);
										t263[j] = t265;
									}
									t258 = core::mem::transmute::<[u32; 16], R<1>>(t263);
								} else {
									t258 = ib4ba6d4e10d9f135(l, lid0, t257, x1, x4, x22, x54);
								}
								x55 = t258;
								let t266: R<1> = R([vcneq_u32(x55[0], t1[0])]);
								let t267: R<1> = R([vandq_u32(t257[0], t266[0])]);
								if any(&t267) {
									let t268: R<1> = R([vaddq_u32(x55[0], t9[0])]);
									let t269: R<1> = R([vmulq_u32(t47[0], t268[0])]);
									let t270: R<1> = R([vaddq_u32(x4[0], t269[0])]);
									let t271 = ix_on(t267, t270);
									x56 = ld_u32(x1 as *const u8, t271, 1);
									let t272: R<1>;
									let t273 = bits(&t267);
									if t273.count_ones() <= 2 {
										let t274 = core::mem::transmute::<R<1>, [u32; 16]>(x56);
										let mut t275 = [0u32; 16];
										let mut t276 = t273;
										while t276 != 0 {
											let j = t276.trailing_zeros() as usize;
											t276 &= t276 - 1;
											let t277 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t274[j]);
											t275[j] = t277;
										}
										t272 = core::mem::transmute::<[u32; 16], R<1>>(t275);
									} else {
										t272 = i417e6678c131dda1(l, lid0, t267, x56);
									}
									let t278 = splat(6u32);
									let t279: R<1> = R([vcltq_u32(t272[0], t278[0])]);
									let t280: R<1> = R([vandq_u32(t267[0], t279[0])]);
									let mut t281: R<1> = t279;
									if any(&t280) {
										let t282: R<1>;
										let t283 = bits(&t280);
										if t283.count_ones() <= 2 {
											let t284 = core::mem::transmute::<R<1>, [u32; 16]>(x56);
											let mut t285 = [0u32; 16];
											let mut t286 = t283;
											while t286 != 0 {
												let j = t286.trailing_zeros() as usize;
												t286 &= t286 - 1;
												let t287 = iacc2235152d60125(l, lid0, splat(u32::MAX), t284[j]);
												t285[j] = t287;
											}
											t282 = core::mem::transmute::<[u32; 16], R<1>>(t285);
										} else {
											t282 = i8befe95a94bef25a(l, lid0, t280, x56);
										}
										let t288: R<1>;
										let t289 = bits(&t280);
										if t289.count_ones() <= 2 {
											let t290 = core::mem::transmute::<R<1>, [u32; 16]>(x56);
											let mut t291 = [0u32; 16];
											let mut t292 = t289;
											while t292 != 0 {
												let j = t292.trailing_zeros() as usize;
												t292 &= t292 - 1;
												let t293 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t290[j]);
												t291[j] = t293;
											}
											t288 = core::mem::transmute::<[u32; 16], R<1>>(t291);
										} else {
											t288 = i417e6678c131dda1(l, lid0, t280, x56);
										}
										let t294: R<1>;
										let t295 = bits(&t280);
										if t295.count_ones() <= 2 {
											let t296 = core::mem::transmute::<R<1>, [u32; 16]>(t288);
											let mut t297 = [0u32; 16];
											let mut t298 = t295;
											while t298 != 0 {
												let j = t298.trailing_zeros() as usize;
												t298 &= t298 - 1;
												let t299 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t296[j]);
												t297[j] = t299;
											}
											t294 = core::mem::transmute::<[u32; 16], R<1>>(t297);
										} else {
											t294 = i353605ab1b6da8e1(l, lid0, t280, t288);
										}
										let t300: R<1> = R([vceqq_u32(t282[0], t294[0])]);
										t281 = R([vbslq_u32(t280[0], t300[0], t281[0])]);
									}
									let t301: R<1> = R([vandq_u32(t267[0], t281[0])]);
									{
										x52 = R([vbslq_u32(t301[0], x56[0], x52[0])]);
									}
								}
							}
						}
						let t302: R<1> = R([vcneq_u32(x52[0], t1[0])]);
						let t303: R<1> = R([vandq_u32(t238[0], t302[0])]);
						{
							let t304: R<1>;
							let t305 = bits(&t303);
							if t305.count_ones() <= 2 {
								let t306 = core::mem::transmute::<R<1>, [u32; 16]>(x52);
								let mut t307 = [0u32; 16];
								let mut t308 = t305;
								while t308 != 0 {
									let j = t308.trailing_zeros() as usize;
									t308 &= t308 - 1;
									let t309 = i7e6f951f51af87ab(l, lid0, splat(u32::MAX), t306[j]);
									t307[j] = t309;
								}
								t304 = core::mem::transmute::<[u32; 16], R<1>>(t307);
							} else {
								t304 = iede3aa064b7dd162(l, lid0, t303, x52);
							}
							x50 = R([vbslq_u32(t303[0], t304[0], x50[0])]);
						}
						let t310: R<1> = R([vbicq_u32(t238[0], t302[0])]);
						{
							let t311 = splat(6u32);
							let t312: R<1> = R([vceqq_u32(x43[0], t311[0])]);
							let t313: R<1> = R([vandq_u32(x8[0], t312[0])]);
							let t314: R<1> = R([vmvnq_u32(t313[0])]);
							let t315: R<1> = R([vorrq_u32(t314[0], x35[0])]);
							let t316: R<1> = R([vandq_u32(t310[0], t315[0])]);
							{
								x49 = R([vbslq_u32(t316[0], x23[0], x49[0])]);
								x50 = R([vbslq_u32(t316[0], x23[0], x50[0])]);
								let t317 = x23;
								x23 = R([vsubq_u32(x23[0], t316[0])]);
							}
						}
					}
					let t318: R<1> = R([vmulq_u32(t47[0], x22[0])]);
					let t319: R<1> = R([vaddq_u32(x4[0], t318[0])]);
					let t320 = words1(t319);
					stj_u32(t234, x44, |j| (x1 as *mut u8).add(t320[j] as usize * 1));
					let t321: R<1> = R([x33[0]]);
					let t322: R<1> = R([vaddq_u32(x22[0], t9[0])]);
					let t323: R<1> = R([vmulq_u32(t47[0], t322[0])]);
					let t324: R<1> = R([vaddq_u32(x4[0], t323[0])]);
					let t325 = words1(t324);
					stj_u32(t234, t321, |j| (x1 as *mut u8).add(t325[j] as usize * 1));
					let t326: R<1> = R([vaddq_u32(x22[0], t10[0])]);
					let t327: R<1> = R([vmulq_u32(t47[0], t326[0])]);
					let t328: R<1> = R([vaddq_u32(x4[0], t327[0])]);
					let t329 = words1(t328);
					stj_u32(t234, x34, |j| (x1 as *mut u8).add(t329[j] as usize * 1));
					let t330: R<1> = R([vshlq_u32(x36[0], vdupq_n_s32((8u32 & 31) as i32))]);
					let t331: R<1> = R([vorrq_u32(x45[0], t330[0])]);
					let t332: R<1> = R([vshlq_u32(x46[0], vdupq_n_s32((16u32 & 31) as i32))]);
					let t333: R<1> = R([vorrq_u32(t331[0], t332[0])]);
					let t334 = splat(3u32);
					let t335: R<1> = R([vaddq_u32(x22[0], t334[0])]);
					let t336: R<1> = R([vmulq_u32(t47[0], t335[0])]);
					let t337: R<1> = R([vaddq_u32(x4[0], t336[0])]);
					let t338 = words1(t337);
					stj_u32(t234, t333, |j| (x1 as *mut u8).add(t338[j] as usize * 1));
					let t339: R<1> = R([x30[0]]);
					let t340: R<1> = R([vaddq_u32(x22[0], t47[0])]);
					let t341: R<1> = R([vmulq_u32(t47[0], t340[0])]);
					let t342: R<1> = R([vaddq_u32(x4[0], t341[0])]);
					let t343 = words1(t342);
					stj_u32(t234, t339, |j| (x1 as *mut u8).add(t343[j] as usize * 1));
					let t344: R<1> = R([x31[0]]);
					let t345: R<1> = R([vaddq_u32(x22[0], t104[0])]);
					let t346: R<1> = R([vmulq_u32(t47[0], t345[0])]);
					let t347: R<1> = R([vaddq_u32(x4[0], t346[0])]);
					let t348 = words1(t347);
					stj_u32(t234, t344, |j| (x1 as *mut u8).add(t348[j] as usize * 1));
					let t349 = splat(6u32);
					let t350: R<1> = R([vaddq_u32(x22[0], t349[0])]);
					let t351: R<1> = R([vmulq_u32(t47[0], t350[0])]);
					let t352: R<1> = R([vaddq_u32(x4[0], t351[0])]);
					let t353 = words1(t352);
					stj_u32(t234, x49, |j| (x1 as *mut u8).add(t353[j] as usize * 1));
					x57 = t8;
					x58 = 0u32;
					let mut t354 = t234;
					loop {
						let t355 = splat(x58);
						let t356: R<1> = R([vcltq_u32(t355[0], x34[0])]);
						t354 = R([vandq_u32(t354[0], t356[0])]);
						if !any(&t354) { break; }
						let t357 = splat(x58);
						x59 = ic410caec45c8c914(l, lid0, t354, x0, x5, x6, x30, x31, t357);
						let t358 = cat_w(lo(x59), Z1);
						x61 = ia3b0d74f9fa584b0(l, lid0, t354, x0, x5, t358, &mut x60);
						x62 = t8;
						let t359: R<1> = R([vaddq_u32(x22[0], t51[0])]);
						let t360 = splat(4u32.wrapping_mul(x58));
						x63 = R([vaddq_u32(t359[0], t360[0])]);
						let t361: R<1> = R([vmulq_u32(t47[0], x63[0])]);
						let t362: R<1> = R([vaddq_u32(x4[0], t361[0])]);
						let t363 = words1(t362);
						stj_u32(t354, t8, |j| (x1 as *mut u8).add(t363[j] as usize * 1));
						let t364: R<1> = R([vceqq_u32(x61[0], t9[0])]);
						let t365: R<1> = R([vandq_u32(t354[0], t364[0])]);
						if any(&t365) {
							let t366: R<1>;
							let t367 = bits(&t365);
							if t367.count_ones() <= 2 {
								let t368 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
								let t369 = core::mem::transmute::<R<1>, [u32; 16]>(x63);
								let t370 = core::mem::transmute::<R<2>, [u32; 32]>(x60);
								let mut t371 = [0u32; 16];
								let mut t372 = t367;
								while t372 != 0 {
									let j = t372.trailing_zeros() as usize;
									t372 &= t372 - 1;
									let t373 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t368[j], t369[j], ((t370[16 + j] as u64) << 32 | t370[j] as u64) as i64);
									t371[j] = t373;
								}
								t366 = core::mem::transmute::<[u32; 16], R<1>>(t371);
							} else {
								t366 = ib4ba6d4e10d9f135(l, lid0, t365, x1, x4, x63, x60);
							}
							x64 = t366;
							let t374: R<1> = R([vcneq_u32(x64[0], t1[0])]);
							let t375: R<1> = R([vcgeq_u32(x64[0], x22[0])]);
							let t376: R<1> = R([vandq_u32(t374[0], t375[0])]);
							let t377: R<1> = R([vandq_u32(t365[0], t376[0])]);
							if any(&t377) {
								x61 = R([vbslq_u32(t377[0], t334[0], x61[0])]);
								let t378: R<1> = R([vaddq_u32(x64[0], t9[0])]);
								let t379: R<1> = R([vmulq_u32(t47[0], t378[0])]);
								let t380: R<1> = R([vaddq_u32(x4[0], t379[0])]);
								let t381 = ix_on(t377, t380);
								let t382 = ld_u32(x1 as *const u8, t381, 1);
								x62 = R([vbslq_u32(t377[0], t382[0], x62[0])]);
							}
							let t383: R<1> = R([vbicq_u32(t365[0], t376[0])]);
							if any(&t383) {
								let t384: R<1> = R([vcneq_u32(x64[0], t1[0])]);
								let t385: R<1> = R([vandq_u32(t383[0], t384[0])]);
								if any(&t385) {
									x61 = R([vbslq_u32(t385[0], t10[0], x61[0])]);
									let t386: R<1> = R([vaddq_u32(x64[0], t9[0])]);
									let t387: R<1> = R([vmulq_u32(t47[0], t386[0])]);
									let t388: R<1> = R([vaddq_u32(x4[0], t387[0])]);
									let t389 = ix_on(t385, t388);
									let t390 = ld_u32(x1 as *const u8, t389, 1);
									x62 = R([vbslq_u32(t385[0], t390[0], x62[0])]);
								}
								let t391: R<1> = R([vbicq_u32(t383[0], t384[0])]);
								{
									let t392: R<1> = R([vcneq_u32(x43[0], t1[0])]);
									let t393: R<1> = R([vandq_u32(x8[0], t392[0])]);
									let t394 = splat(if x58 == 0u32 { u32::MAX } else { 0 });
									let t395: R<1> = R([vandq_u32(t393[0], t394[0])]);
									let t396: R<1> = R([vandq_u32(t391[0], t395[0])]);
									{
										let t397: R<1>;
										let t398 = bits(&t396);
										if t398.count_ones() <= 2 {
											let mut t399 = [0u32; 16];
											let mut t400 = t398;
											while t400 != 0 {
												let j = t400.trailing_zeros() as usize;
												t400 &= t400 - 1;
												let t401 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
												t399[j] = t401;
											}
											t397 = core::mem::transmute::<[u32; 16], R<1>>(t399);
										} else {
											let t402 = ia74b283322bfa4b0(l, lid0, t396, 255u32, 255u32, 0u32);
											t397 = splat(t402);
										}
										x62 = R([vbslq_u32(t396[0], t397[0], x62[0])]);
									}
									let t403: R<1> = R([vbicq_u32(t391[0], t395[0])]);
									{
										let t404: R<1> = R([vceqq_u32(x43[0], t1[0])]);
										let mut t405 = Z1;
										let t406: R<1> = R([vandq_u32(t403[0], t404[0])]);
										let t407: R<1> = R([vbicq_u32(t403[0], t404[0])]);
										{
											let t408 = splat(254u32);
											t405 = R([vbslq_u32(t406[0], t408[0], t405[0])]);
										}
										{
											t405 = R([vbslq_u32(t407[0], x43[0], t405[0])]);
										}
										let t409: R<1>;
										let t410 = bits(&t403);
										if t410.count_ones() <= 2 {
											let t411 = core::mem::transmute::<R<1>, [u32; 16]>(x50);
											let t412 = core::mem::transmute::<R<1>, [u32; 16]>(t405);
											let mut t413 = [0u32; 16];
											let mut t414 = t410;
											while t414 != 0 {
												let j = t414.trailing_zeros() as usize;
												t414 &= t414 - 1;
												let t415 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), t411[j], t412[j], x58);
												t413[j] = t415;
											}
											t409 = core::mem::transmute::<[u32; 16], R<1>>(t413);
										} else {
											t409 = i0ccbb6aa19eaf48c(l, lid0, t403, x50, t405, x58);
										}
										x62 = R([vbslq_u32(t403[0], t409[0], x62[0])]);
									}
								}
							}
						}
						let t416: R<1> = R([vceqq_u32(x61[0], t10[0])]);
						let t417: R<1> = R([vceqq_u32(x61[0], t47[0])]);
						let t418: R<1> = R([vorrq_u32(t416[0], t417[0])]);
						let t419: R<1> = R([vceqq_u32(x61[0], t104[0])]);
						let t420: R<1> = R([vorrq_u32(t418[0], t419[0])]);
						let t421: R<1> = R([vandq_u32(t354[0], t420[0])]);
						{
							let t422 = splat(1u32.wrapping_shl(x58 as u32));
							let t423: R<1> = R([vorrq_u32(x57[0], t422[0])]);
							x57 = R([vbslq_u32(t421[0], t423[0], x57[0])]);
						}
						let t424: R<1> = R([vmulq_u32(t47[0], x63[0])]);
						let t425: R<1> = R([vaddq_u32(x4[0], t424[0])]);
						let t426 = words1(t425);
						stj_u32(t354, x61, |j| (x1 as *mut u8).add(t426[j] as usize * 1));
						let t427: R<1> = R([vaddq_u32(x63[0], t9[0])]);
						let t428: R<1> = R([vmulq_u32(t47[0], t427[0])]);
						let t429: R<1> = R([vaddq_u32(x4[0], t428[0])]);
						let t430 = words1(t429);
						stj_u32(t354, x62, |j| (x1 as *mut u8).add(t430[j] as usize * 1));
						let t431: R<1> = R([x60[0]]);
						let t432: R<1> = R([vaddq_u32(x63[0], t10[0])]);
						let t433: R<1> = R([vmulq_u32(t47[0], t432[0])]);
						let t434: R<1> = R([vaddq_u32(x4[0], t433[0])]);
						let t435 = words1(t434);
						stj_u32(t354, t431, |j| (x1 as *mut u8).add(t435[j] as usize * 1));
						let t436 = shr64(x60, 32u64 as u32);
						let t437: R<1> = R([t436[0]]);
						let t438: R<1> = R([vaddq_u32(x63[0], t334[0])]);
						let t439: R<1> = R([vmulq_u32(t47[0], t438[0])]);
						let t440: R<1> = R([vaddq_u32(x4[0], t439[0])]);
						let t441 = words1(t440);
						stj_u32(t354, t437, |j| (x1 as *mut u8).add(t441[j] as usize * 1));
						let t442: R<1> = R([vandq_u32(t354[0], live[0])]);
						let t443 = x58;
						x58 = x58.wrapping_add(1u32);
					}
					let t444 = splat(7u32);
					let t445: R<1> = R([vaddq_u32(x22[0], t444[0])]);
					let t446: R<1> = R([vmulq_u32(t47[0], t445[0])]);
					let t447: R<1> = R([vaddq_u32(x4[0], t446[0])]);
					let t448 = words1(t447);
					stj_u32(t234, x57, |j| (x1 as *mut u8).add(t448[j] as usize * 1));
					let t449: R<1> = R([vmulq_u32(t47[0], x34[0])]);
					let t450: R<1> = R([vaddq_u32(t51[0], t449[0])]);
					let t451: R<1> = R([vaddq_u32(x22[0], t450[0])]);
					x22 = R([vbslq_u32(t234[0], t451[0], x22[0])]);
					let t452 = ne64(x32, x9);
					let t453: R<1> = R([vandq_u32(t234[0], t452[0])]);
					{
						let t454 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x25 = R([vbslq_u32(t453[0], t454[0], x25[0])]);
					}
				}
			}
			let t455: R<1> = R([vandq_u32(t86[0], live[0])]);
			let t456 = x28;
			x28 = x28.wrapping_add(1u32);
			t86 = R([vandq_u32(t86[0], live[0])]);
		}
		if any(&live) {
			let t457: R<1> = R([vmulq_u32(t47[0], x22[0])]);
			let t458: R<1> = R([vaddq_u32(x4[0], t457[0])]);
			let t459 = splat(6u32);
			let t460 = words1(t458);
			stj_u32(live, t459, |j| (x1 as *mut u8).add(t460[j] as usize * 1));
			let t461: R<1> = R([x7[0]]);
			let t462: R<1> = R([vaddq_u32(x22[0], t9[0])]);
			let t463: R<1> = R([vmulq_u32(t47[0], t462[0])]);
			let t464: R<1> = R([vaddq_u32(x4[0], t463[0])]);
			let t465 = words1(t464);
			stj_u32(live, t461, |j| (x1 as *mut u8).add(t465[j] as usize * 1));
			let t466: R<1> = R([vaddq_u32(x22[0], t10[0])]);
			let t467: R<1> = R([vmulq_u32(t47[0], t466[0])]);
			let t468: R<1> = R([vaddq_u32(x4[0], t467[0])]);
			let t469 = words1(t468);
			stj_u32(live, x21, |j| (x1 as *mut u8).add(t469[j] as usize * 1));
			let t470 = splat(3u32);
			let t471: R<1> = R([vaddq_u32(x22[0], t470[0])]);
			let t472: R<1> = R([vmulq_u32(t47[0], t471[0])]);
			let t473: R<1> = R([vaddq_u32(x4[0], t472[0])]);
			let t474 = splat(255u32);
			let t475 = words1(t473);
			stj_u32(live, t474, |j| (x1 as *mut u8).add(t475[j] as usize * 1));
			let t476: R<1> = R([vaddq_u32(x22[0], t47[0])]);
			let t477: R<1> = R([vmulq_u32(t47[0], t476[0])]);
			let t478: R<1> = R([vaddq_u32(x4[0], t477[0])]);
			let t479 = words1(t478);
			stj_u32(live, t1, |j| (x1 as *mut u8).add(t479[j] as usize * 1));
			let t480 = splat(5u32);
			let t481: R<1> = R([vaddq_u32(x22[0], t480[0])]);
			let t482: R<1> = R([vmulq_u32(t47[0], t481[0])]);
			let t483: R<1> = R([vaddq_u32(x4[0], t482[0])]);
			let t484 = words1(t483);
			stj_u32(live, t1, |j| (x1 as *mut u8).add(t484[j] as usize * 1));
			let t485: R<1> = R([vaddq_u32(x22[0], t459[0])]);
			let t486: R<1> = R([vmulq_u32(t47[0], t485[0])]);
			let t487: R<1> = R([vaddq_u32(x4[0], t486[0])]);
			let t488 = words1(t487);
			stj_u32(live, t1, |j| (x1 as *mut u8).add(t488[j] as usize * 1));
			x65 = t8;
			x66 = 0u32;
			let mut t489 = live;
			loop {
				let t490 = splat(x66);
				let t491: R<1> = R([vcltq_u32(t490[0], x21[0])]);
				t489 = R([vandq_u32(t489[0], t491[0])]);
				if !any(&t489) { break; }
				let t492 = splat64(((-1i32) as i64) as u64);
				let t493 = splat64(((-1i32) as i64) as u64);
				let t494 = splat(x66);
				x67 = ic410caec45c8c914(l, lid0, t489, x0, x5, x6, t492, t493, t494);
				let t495: R<1> = R([vceqq_u32(x67[0], t1[0])]);
				let t496: R<1> = R([vandq_u32(t489[0], t495[0])]);
				{
					res = R([vbslq_u32(t496[0], t51[0], res[0])]);
					live = R([vbicq_u32(live[0], t496[0])]);
				}
				let t497: R<1> = R([vandq_u32(t489[0], live[0])]);
				if any(&t497) {
					let t498 = cat_w(lo(x67), Z1);
					x69 = ia3b0d74f9fa584b0(l, lid0, t497, x0, x5, t498, &mut x68);
					x70 = t8;
					let t499: R<1> = R([vaddq_u32(x22[0], t51[0])]);
					let t500 = splat(4u32.wrapping_mul(x66));
					x71 = R([vaddq_u32(t499[0], t500[0])]);
					let t501: R<1> = R([vceqq_u32(x69[0], t9[0])]);
					let t502: R<1> = R([vandq_u32(t497[0], t501[0])]);
					if any(&t502) {
						let t503: R<1>;
						let t504 = bits(&t502);
						if t504.count_ones() <= 2 {
							let t505 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
							let t506 = core::mem::transmute::<R<1>, [u32; 16]>(x22);
							let t507 = core::mem::transmute::<R<2>, [u32; 32]>(x68);
							let mut t508 = [0u32; 16];
							let mut t509 = t504;
							while t509 != 0 {
								let j = t509.trailing_zeros() as usize;
								t509 &= t509 - 1;
								let t510 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t505[j], t506[j], ((t507[16 + j] as u64) << 32 | t507[j] as u64) as i64);
								t508[j] = t510;
							}
							t503 = core::mem::transmute::<[u32; 16], R<1>>(t508);
						} else {
							t503 = ib4ba6d4e10d9f135(l, lid0, t502, x1, x4, x22, x68);
						}
						x72 = t503;
						let t511: R<1> = R([vceqq_u32(x72[0], t1[0])]);
						let t512: R<1> = R([vandq_u32(t502[0], t511[0])]);
						{
							res = R([vbslq_u32(t512[0], t459[0], res[0])]);
							live = R([vbicq_u32(live[0], t512[0])]);
						}
						let t513: R<1> = R([vandq_u32(t502[0], live[0])]);
						if any(&t513) {
							x69 = R([vbslq_u32(t513[0], t10[0], x69[0])]);
							let t514: R<1> = R([vaddq_u32(x72[0], t9[0])]);
							let t515: R<1> = R([vmulq_u32(t47[0], t514[0])]);
							let t516: R<1> = R([vaddq_u32(x4[0], t515[0])]);
							let t517 = ix_on(t513, t516);
							let t518 = ld_u32(x1 as *const u8, t517, 1);
							x70 = R([vbslq_u32(t513[0], t518[0], x70[0])]);
						}
					}
					let t519: R<1> = R([vbicq_u32(t497[0], t501[0])]);
					if any(&t519) {
						let t520: R<1> = R([vceqq_u32(x69[0], t459[0])]);
						let t521: R<1> = R([vandq_u32(t519[0], t520[0])]);
						{
							res = R([vbslq_u32(t521[0], t459[0], res[0])]);
							live = R([vbicq_u32(live[0], t521[0])]);
						}
						let t522: R<1> = R([vbicq_u32(t519[0], t520[0])]);
						if any(&t522) {
							let t523: R<1> = R([vceqq_u32(x69[0], t8[0])]);
							let t524: R<1> = R([vandq_u32(t522[0], t523[0])]);
							{
								res = R([vbslq_u32(t524[0], t51[0], res[0])]);
								live = R([vbicq_u32(live[0], t524[0])]);
							}
						}
					}
					let t525: R<1> = R([vandq_u32(t497[0], live[0])]);
					if any(&t525) {
						let t526 = splat(1u32.wrapping_shl(x66 as u32));
						let t527: R<1> = R([vorrq_u32(x65[0], t526[0])]);
						x65 = R([vbslq_u32(t525[0], t527[0], x65[0])]);
						let t528: R<1> = R([vmulq_u32(t47[0], x71[0])]);
						let t529: R<1> = R([vaddq_u32(x4[0], t528[0])]);
						let t530 = words1(t529);
						stj_u32(t525, x69, |j| (x1 as *mut u8).add(t530[j] as usize * 1));
						let t531: R<1> = R([vaddq_u32(x71[0], t9[0])]);
						let t532: R<1> = R([vmulq_u32(t47[0], t531[0])]);
						let t533: R<1> = R([vaddq_u32(x4[0], t532[0])]);
						let t534 = words1(t533);
						stj_u32(t525, x70, |j| (x1 as *mut u8).add(t534[j] as usize * 1));
						let t535: R<1> = R([x68[0]]);
						let t536: R<1> = R([vaddq_u32(x71[0], t10[0])]);
						let t537: R<1> = R([vmulq_u32(t47[0], t536[0])]);
						let t538: R<1> = R([vaddq_u32(x4[0], t537[0])]);
						let t539 = words1(t538);
						stj_u32(t525, t535, |j| (x1 as *mut u8).add(t539[j] as usize * 1));
						let t540 = shr64(x68, 32u64 as u32);
						let t541: R<1> = R([t540[0]]);
						let t542: R<1> = R([vaddq_u32(x71[0], t470[0])]);
						let t543: R<1> = R([vmulq_u32(t47[0], t542[0])]);
						let t544: R<1> = R([vaddq_u32(x4[0], t543[0])]);
						let t545 = words1(t544);
						stj_u32(t525, t541, |j| (x1 as *mut u8).add(t545[j] as usize * 1));
					}
				}
				let t546: R<1> = R([vandq_u32(t489[0], live[0])]);
				let t547 = x66;
				x66 = x66.wrapping_add(1u32);
				t489 = R([vandq_u32(t489[0], live[0])]);
			}
			if any(&live) {
				let t548 = splat(7u32);
				let t549: R<1> = R([vaddq_u32(x22[0], t548[0])]);
				let t550: R<1> = R([vmulq_u32(t47[0], t549[0])]);
				let t551: R<1> = R([vaddq_u32(x4[0], t550[0])]);
				let t552 = words1(t551);
				stj_u32(live, x65, |j| (x1 as *mut u8).add(t552[j] as usize * 1));
				let t553: R<1> = R([vaddq_u32(x4[0], t70[0])]);
				let t554 = words1(t553);
				stj_u32(live, x23, |j| (x1 as *mut u8).add(t554[j] as usize * 1));
				res = R([vbslq_u32(live[0], t8[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `wave_head_claim_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71571d4eb1978dfc(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `replace_rows_replace_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71577964d38b7630(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15_0: u32 = 0;
	let mut x15_4: u32 = 0;
	let mut x15_8: u64 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let mut x15_24: u32 = 0;
	let mut x15_28: u32 = 0;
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
	x15_0 = (arg2 as *const u32).read_unaligned();
	x15_4 = (arg2.wrapping_add(4) as *const u32).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u64).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x15_24 = (arg2.wrapping_add(24) as *const u32).read_unaligned();
	x15_28 = (arg2.wrapping_add(28) as *const u32).read_unaligned();
	let mut t15 = [0u8; 32];
	(t15.as_mut_ptr().add(0) as *mut u32).write_unaligned(x15_0);
	(t15.as_mut_ptr().add(4) as *mut u32).write_unaligned(x15_4);
	(t15.as_mut_ptr().add(8) as *mut u64).write_unaligned(x15_8);
	(t15.as_mut_ptr().add(16) as *mut u32).write_unaligned(x15_16);
	(t15.as_mut_ptr().add(20) as *mut u32).write_unaligned(x15_20);
	(t15.as_mut_ptr().add(24) as *mut u32).write_unaligned(x15_24);
	(t15.as_mut_ptr().add(28) as *mut u32).write_unaligned(x15_28);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	id3ccbf101627488a(l, lid0, arg0, t15.as_ptr(), t16.wrapping_add(x15_8 as usize), t17, x9, x10, arg8, arg8_x7);
}

/// `consolidate_ranks_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i715b3cd9308ad984(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i2c9bed2bcd406934(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ifaf1a6fbb6f826b8(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = t21 + splat64(20u64);
		let t23 = lda_u32(t22, live);
		let t24: R<1> = R([vcltq_u32(t0[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
		if any(&t25) {
			i06e8b88b181df797(l, lid0, t25, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, x13, x10);
		}
		let t26 = iafa774092d0910a3(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t27: R<1> = R([vcltq_u32(t0[0], t26[0])]);
		let t28: R<1> = R([vandq_u32(live[0], t27[0])]);
		if any(&t28) {
			let t29 = ix_on(t28, t13);
			let t30 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t29, 64);
			let t31 = ix_on(t28, t13);
			let t32 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t31, 64);
			let t33 = i951cd31b1ec4a04a(l, lid0, t28, t16.as_ptr() as *const u8, 0u32);
			let t34: R<1>;
			let t35 = bits(&t28);
			if t35.count_ones() <= 2 {
				let mut t36 = [0u32; 16];
				let mut t37 = t35;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t39 = i31094903b6b44f74(l, lid0, splat(u32::MAX), t38);
					t36[j] = t39;
				}
				t34 = core::mem::transmute::<[u32; 16], R<1>>(t36);
			} else {
				t34 = iafa774092d0910a3(l, lid0, t28, t16.as_ptr() as *const u8, 0u32);
			}
			let t40: R<1>;
			let t41 = bits(&t28);
			if t41.count_ones() <= 2 {
				let t42 = core::mem::transmute::<R<1>, [u32; 16]>(t34);
				let mut t43 = [0u32; 16];
				let mut t44 = t41;
				while t44 != 0 {
					let j = t44.trailing_zeros() as usize;
					t44 &= t44 - 1;
					let t45: *const u8 = ((t33.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t46 = i722995c195125eb2(l, lid0, t45, t42[j], x10.wrapping_add(j as u32));
					t43[j] = t46;
				}
				t40 = core::mem::transmute::<[u32; 16], R<1>>(t43);
			} else {
				t40 = i720604735fbce147(l, lid0, t28, t33.as_ptr() as *const u8, 0u32, t34, x10);
			}
			let t47 = splat(4u32);
			let t48: R<1> = R([vmulq_u32(t47[0], t40[0])]);
			let t49: R<1> = R([vaddq_u32(t32[0], t48[0])]);
			let t50: R<1> = R([t49[0]]);
			let t51 = t30 + cat_w(t50, Z1);
			sta_u32(t51, t28, t0);
		}
		let t52 = i62c20ef25663bf5f(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t53 = ix_on(live, t13);
		let t54 = ld_u32((t52.as_ptr() as *const u8) as *const u8, t53, 216);
		let t55 = i62c20ef25663bf5f(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t56 = ix_on(live, t13);
		let t57 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t56, 216);
		let t58: R<1> = R([vaddq_u32(t54[0], t57[0])]);
		let t59 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t60: R<1> = R([vmulq_u32(t58[0], t59[0])]);
		let t61: R<1> = R([vcltq_u32(t0[0], t60[0])]);
		let t62: R<1> = R([vandq_u32(live[0], t61[0])]);
		if any(&t62) {
			let t63 = ix_on(t62, t13);
			let t64 = ld_u64((t19.as_ptr() as *const u8) as *const u8, t63, 104);
			let t65 = ix_on(t62, t13);
			let t66 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t65, 104);
			let t67 = i155971bb4d3d76a8(l, lid0, t62, t11.as_ptr() as *const u8, 0u32, x13);
			let t68 = if76647ba64daa2da(l, lid0, t62, t19.as_ptr() as *const u8, 0u32, t67.as_ptr() as *const u8, 0u32, x13);
			let t69 = i62c20ef25663bf5f(l, lid0, t62, t11.as_ptr() as *const u8, 0u32);
			let t70 = ix_on(t62, t13);
			let t71 = ld_u32((t69.as_ptr() as *const u8) as *const u8, t70, 216);
			let t72 = i62c20ef25663bf5f(l, lid0, t62, t11.as_ptr() as *const u8, 0u32);
			let t73 = ix_on(t62, t13);
			let t74 = ld_u32((t72.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t73, 216);
			let t75: R<1> = R([vaddq_u32(t71[0], t74[0])]);
			let t76: R<1>;
			let t77 = bits(&t62);
			if t77.count_ones() <= 2 {
				let mut t78 = [0u32; 16];
				let mut t79 = t77;
				while t79 != 0 {
					let j = t79.trailing_zeros() as usize;
					t79 &= t79 - 1;
					let t80: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t81 = ibb398414e703c345(l, lid0, splat(u32::MAX), t80);
					t78[j] = t81;
				}
				t76 = core::mem::transmute::<[u32; 16], R<1>>(t78);
			} else {
				t76 = iea67eccbc5506dda(l, lid0, t62, t16.as_ptr() as *const u8, 0u32);
			}
			let t82: R<1> = R([vmulq_u32(t75[0], t76[0])]);
			let t83 = i6b7a29ce3dcd6b14(l, lid0, t62, t68.as_ptr() as *const u8, 0u32, t82, x10);
			let t84 = splat(4u32);
			let t85: R<1> = R([vmulq_u32(t84[0], t83[0])]);
			let t86: R<1> = R([vaddq_u32(t66[0], t85[0])]);
			let t87: R<1> = R([t86[0]]);
			let t88 = t64 + cat_w(t87, Z1);
			sta_u32(t88, t62, t0);
		}
	}
}

/// `wave_source_write_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71958ba77005e306(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i45ec392597444c18(l, lid0, arg0);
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
							let t24 = ib8ac136404b55f68(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib8ac136404b55f68(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `runs_diff`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71ad8730d9fcc6f8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) {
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
	ib8755ce07427f821(l, lid0, live, x0, x1, x2);
}

/// `src_written`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71d79fde6fd70dcb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x1: bool = false;
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: bool = false;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x1 = 1i32 != 0;
	x2 = 0u32;
	loop {
		if !(x2 < (a0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		x3 = i369924d78e255c9f(l, lid0, live, a0, x2);
		let mut t0: bool = x1;
		if t0 {
			let mut t1: bool = x3 == 8u32;
			if !t1 {
				t1 = x3 == 16u32;
			}
			let mut t2: bool = t1;
			if !t2 {
				t2 = x3 == 32u32;
			}
			let mut t3: bool = t2;
			if !t3 {
				t3 = (x3 & (!6u32)) == 1u32;
			}
			t0 = t3;
		}
		x1 = t0;
		let t4 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	x4 = (a0.wrapping_add(12usize) as *const u32).read_unaligned();
	x5 = 0i32 != 0;
	x6 = 0u32;
	loop {
		if !(x6 < (a0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let mut t5: bool = x5;
		if !t5 {
			let t6 = i369924d78e255c9f(l, lid0, live, a0, x6);
			t5 = t6 == 32u32;
		}
		x5 = t5;
		let t7 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let mut t8: bool = x1;
	if t8 {
		t8 = x4 <= 3u32;
	}
	let mut t9: bool = t8;
	if t9 {
		let mut t10: bool = x4 == 2u32;
		if t10 {
			t10 = x5;
		}
		t9 = !t10;
	}
	let mut t11: bool = t9;
	if t11 {
		let t12 = icc6aaa53443cdadb(l, lid0, live, x0);
		t11 = t12 <= 16u32;
	}
	res = t11;
	return res;
}

/// `k0_pass_place_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71ec9021a5d1e54c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i45ec392597444c18(l, lid0, arg0);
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
							let t24 = iee4141e619e8a1aa(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iee4141e619e8a1aa(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `kill_rank`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i720604735fbce147(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<1> {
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
			let t14: R<1>;
			let t15 = bits(&t12);
			if t15.count_ones() <= 2 {
				let t16 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut t17 = [0u32; 16];
				let mut t18 = t15;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = i77a8abf871356497(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t16[j], x2.wrapping_add(j as u32));
					t17[j] = if t19 { u32::MAX } else { 0 };
				}
				t14 = core::mem::transmute::<[u32; 16], R<1>>(t17);
			} else {
				t14 = id6c3322b79c14b0c(l, lid0, t12, x0b, x0i, x6, t0);
			}
			t13 = R([vbslq_u32(t12[0], t14[0], t13[0])]);
		}
		let mut t20 = Z1;
		let t21: R<1> = R([vandq_u32(t9[0], t13[0])]);
		let t22: R<1> = R([vbicq_u32(t9[0], t13[0])]);
		{
			let t23 = splat(1u32);
			t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
		}
		{
			let t24 = Z1;
			t20 = R([vbslq_u32(t22[0], t24[0], t20[0])]);
		}
		let t25: R<1> = R([vaddq_u32(x5[0], t20[0])]);
		x5 = R([vbslq_u32(t9[0], t25[0], x5[0])]);
		let t26: R<1> = R([vandq_u32(t9[0], live[0])]);
		let t27 = splat(1u32);
		let t28: R<1> = R([vaddq_u32(x6[0], t27[0])]);
		let t29 = x6;
		x6 = t28;
	}
	res = x5;
	return res;
}

/// `clif_f16_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i721b5745c84d37b6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i5c23d1198a47a3cf(l, lid0, live, x0, &mut (*x1), x2);
	let t0 = i9aba771f305f991e(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = i1ffe33dbef75b232(l, lid0, live, t0, x3);
	let t2 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = idac1e0f63776b4cc(l, lid0, live, t1, *((*x1)[t2 / 8].as_mut_ptr().add((t2 % 8 / 4) * 1) as *mut R<1>));
	return res;
}

/// `kill_rank`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i722995c195125eb2(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x3 = x2 & (!63u32);
	let t0: u32;
	if (((x3).wrapping_add(64u32)) < (x1)) {
		t0 = x3.wrapping_add(64u32);
	} else {
		t0 = x1;
	}
	x4 = t0;
	x5 = x3;
	x6 = x3;
	loop {
		if !(x6 < x4) { break; }
		let mut t1: bool = x6 != x2;
		if t1 {
			t1 = i77a8abf871356497(l, lid0, splat(u32::MAX), x0, x6, x2);
		}
		let t2: u32;
		if t1 {
			t2 = 1u32;
		} else {
			t2 = 0u32;
		}
		x5 = x5.wrapping_add(t2);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `rr_counted`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i724363eeb1150a66(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i410d9ceae7187312(l, lid0, live, &mut (*x0), x1);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4 = i48ac1d62708cd6e7(l, lid0, t2, &mut (*x0), x1);
		let t5 = splat(51u32);
		let t6: R<1> = R([vcltq_u32(t4[0], t5[0])]);
		t3 = R([vbslq_u32(t2[0], t6[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `ukl_sg_shuffle_up_u64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i72b9daacfd9152c7(l: &Launch, lid0: u32, x0: R<2>, x1: u32) -> R<2> {
	let [mut x2, mut x3] = [Z1; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0: R<1> = R([x0[0]]);
	x2 = icf257d22f1f2ed3a(l, lid0, splat(u32::MAX), t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: R<1> = R([t1[0]]);
	x3 = icf257d22f1f2ed3a(l, lid0, splat(u32::MAX), t2, x1);
	let t3: R<1> = R([x3[0]]);
	let t4 = shl64(cat_w(t3, Z1), 32u64 as u32);
	let t5: R<1> = R([x2[0]]);
	res = t4 | cat_w(t5, Z1);
	return res;
}

/// `consolidate_segments_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73e1d13887504bd3(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_36);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x6_36;
	return res;
}

/// `wave_source_count_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73eb3fd03774fbb0(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `own_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73eec1ad99fb691c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3b: *const u8, x3i: u32, x4: R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x6 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = idf3148b26d149f48(l, lid0, live, x3b, x3i, x4);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x5 = i1c1d3c6607eb0156(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5: R<1> = R([vcneq_u32(x6[0], x2[0])]);
			t4 = R([vandq_u32(t4[0], t5[0])]);
			if !any(&t4) { break; }
			let t6 = i134db8613b1ab0de(l, lid0, t4, x0, x6);
			let t7 = i4e3a694d7d6e05b3(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
			let t8: R<1> = R([vandq_u32(t4[0], t7[0])]);
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t8[0], t9[0], res[0])]);
				live = R([vbicq_u32(live[0], t8[0])]);
			}
			let t10: R<1> = R([vandq_u32(t4[0], live[0])]);
			if any(&t10) {
				let t11 = iota(0u32);
				let t12 = ix_on(t10, t11);
				x6 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t12, 80);
			}
			let t13: R<1> = R([vandq_u32(t4[0], live[0])]);
			t4 = R([vandq_u32(t4[0], live[0])]);
		}
		if any(&live) {
			let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `merge_places_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i743553fade9d434b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x15 = Z1;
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
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = ix_on(live, t13);
		let t23 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t22, 104);
		let t24 = ix_on(live, t13);
		let t25 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t24, 104);
		x15 = i869658fcd4733343(l, lid0, live, t21, 32u32, t23, t25);
		let t26 = ix_on(live, t13);
		let t27 = ld_u64((t11.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t26, 40);
		let t28 = i74984a7de449e320(l, lid0, live, t27);
		let t29 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t30: R<1> = R([vmulq_u32(t28[0], t29[0])]);
		let t31: R<1> = R([vcltq_u32(t0[0], t30[0])]);
		let t32: R<1> = R([vandq_u32(live[0], t31[0])]);
		if any(&t32) {
			let t33 = i155971bb4d3d76a8(l, lid0, t32, t11.as_ptr() as *const u8, 0u32, x13);
			i5d5533e93a7a17e1(l, lid0, t32, t11.as_ptr() as *const u8, 0u32, x13, t33.as_ptr() as *const u8, 0u32, x10);
		}
		let t34 = iafa774092d0910a3(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t35: R<1> = R([vcltq_u32(t0[0], t34[0])]);
		let t36: R<1> = R([vandq_u32(live[0], t35[0])]);
		if any(&t36) {
			i67edf65a05b437e5(l, lid0, t36, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, x10);
		}
		let t37 = i62c20ef25663bf5f(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t38 = ix_on(live, t13);
		let t39 = ld_u32((t37.as_ptr() as *const u8) as *const u8, t38, 216);
		let t40 = i62c20ef25663bf5f(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t41 = ix_on(live, t13);
		let t42 = ld_u32((t40.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t41, 216);
		let t43: R<1> = R([vaddq_u32(t39[0], t42[0])]);
		let t44 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t45: R<1> = R([vmulq_u32(t43[0], t44[0])]);
		let t46: R<1> = R([vcltq_u32(t0[0], t45[0])]);
		let t47: R<1> = R([vandq_u32(live[0], t46[0])]);
		if any(&t47) {
			let t48 = i155971bb4d3d76a8(l, lid0, t47, t11.as_ptr() as *const u8, 0u32, x13);
			i2f73bddec5be57b1(l, lid0, t47, x13, t19.as_ptr() as *const u8, 0u32, t48.as_ptr() as *const u8, 0u32, x15, x10);
		}
		let t49 = i62c20ef25663bf5f(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t50 = ix_on(live, t13);
		let t51 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 216);
		let t52 = i155971bb4d3d76a8(l, lid0, live, t11.as_ptr() as *const u8, 0u32, x13);
		let t53 = ix_on(live, t13);
		let t54 = ld_u32((t52.as_ptr() as *const u8).wrapping_add(228u64 as usize) as *const u8, t53, 304);
		let t55 = splat(1u32);
		let t56: R<1> = R([vaddq_u32(t54[0], t55[0])]);
		let t57: R<1> = R([vmulq_u32(t51[0], t56[0])]);
		let t58: R<1> = R([vcltq_u32(t0[0], t57[0])]);
		let t59: R<1> = R([vandq_u32(live[0], t58[0])]);
		if any(&t59) {
			let t60 = i155971bb4d3d76a8(l, lid0, t59, t11.as_ptr() as *const u8, 0u32, x13);
			let t61 = bits(&t59);
			if t61.count_ones() <= 2 {
				let t62 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64: *const u8 = ((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104));
					let t65: *const u8 = ((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(304));
					ie8b46ff15853b96b(l, lid0, x13, t64, t65, t62[j], x10.wrapping_add(j as u32));
				}
			} else {
				if9b9070f606326e6(l, lid0, t59, x13, t19.as_ptr() as *const u8, 0u32, t60.as_ptr() as *const u8, 0u32, x15, x10);
			}
		}
	}
}

/// `blooms_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74984a7de449e320(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut x2: u32 = 0;
	let mut x1 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x1 = t0;
	x2 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = x0 + splat64(24u64);
		let t3 = lda_u32(t2, t1);
		let t4 = splat(x2);
		let t5: R<1> = R([vcltq_u32(t4[0], t3[0])]);
		t1 = R([vandq_u32(t1[0], t5[0])]);
		if !any(&t1) { break; }
		let t6: R<1>;
		let t7 = bits(&t1);
		if t7.count_ones() <= 2 {
			let t8 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t9 = [0u32; 16];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i369924d78e255c9f(l, lid0, splat(u32::MAX), ((t8[16 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, x2);
				t9[j] = t11;
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t9);
		} else {
			t6 = ib506404988dba191(l, lid0, t1, x0, x2);
		}
		let t12 = splat(16u32);
		let t13: R<1> = R([vceqq_u32(t6[0], t12[0])]);
		let mut t14 = Z1;
		let t15: R<1> = R([vandq_u32(t1[0], t13[0])]);
		let t16: R<1> = R([vbicq_u32(t1[0], t13[0])]);
		{
			let t17 = splat(1u32);
			t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
		}
		{
			t14 = R([vbslq_u32(t16[0], t0[0], t14[0])]);
		}
		let t18: R<1> = R([vaddq_u32(x1[0], t14[0])]);
		x1 = R([vbslq_u32(t1[0], t18[0], x1[0])]);
		let t19: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t20 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `src_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74bcc09541c91d47(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 304);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 304);
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(t6);
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t12 = [0u32; 32];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[16 + j] = (t15 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 32], R<2>>(t12);
		} else {
			t7 = ida10d64194e4ab8c(l, lid0, t4, t6, x1, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t16 = i3fa94271c3808dcf(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 304);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t22, 304);
			let t24 = i35c2d45e0abb7129(l, lid0, t18, t21, t23, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t24[r], t17[r])));
		}
		if any(&t19) {
			let t25 = i034dcc8d62770ea2(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t25[r], t17[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `chunk_rows`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75b98f2d17020c08(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<1> = R([vshlq_u32(x0[0], vdupq_n_s32(-2))]);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2 = splat(2u32);
	let t3: R<1> = R([vsubq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([t3[0]]);
	res = shlv64(splat64(1u64), t4);
	return res;
}

/// `st_col`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76407ef7fb0397e1(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(8u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4: R<1> = R([vmulq_u32(t0[0], t3[0])]);
	res = R([vaddq_u32(x0[0], t4[0])]);
	return res;
}

/// `ch_pattern_insert`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i764692aa7deb6730(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) -> bool {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ie46e91091797adb7(l, lid0, live, x3, x4);
	x5 = t0 & x2.wrapping_sub(1u32);
	't1: loop {
		if !true { break; }
		x6 = x1.wrapping_add(8u32.wrapping_mul(x5));
		x7 = (x0.wrapping_add((x6 as u64) as usize) as *const u32).read_unaligned();
		x8 = (x0.wrapping_add((x6.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		if ((x7) == (0u32)) {
			(x0.wrapping_add((x6 as u64) as usize) as *mut u32).write_unaligned(x3);
			(x0.wrapping_add((x6.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x4);
			res = 1i32 != 0;
			return res;
		}
		let mut t2: bool = x7 == x3;
		if t2 {
			t2 = x8 == x4;
		}
		if t2 {
			res = 0i32 != 0;
			return res;
		}
		x5 = x5.wrapping_add(1u32) & x2.wrapping_sub(1u32);
	}
	res
}

/// `drop_parts_header_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7648485110443d8e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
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
			let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg2.wrapping_add(0usize) as *const u64).read_unaligned() as u32);
			i8173ce7b6f0c2fdd(l, lid0, live, t11, t12);
			let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t14 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t13, (t14.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `delta_key_next_at`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76770aa9d4fe605b(l: &Launch, lid0: u32, k: R<1>, x0: u64, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = i6d83eb77cf3ec40b(l, lid0, live, x0.wrapping_add(4u64.wrapping_mul((x1 as u64).wrapping_add(1u64))));
	return res;
}

/// `bloom_word_at`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76862d642ca070be(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0x = [0u32; 16];
	let mut t0y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t0x.as_mut_ptr().add(16 * r), x3[r]); vst1q_u32(t0y.as_mut_ptr().add(16 * r), x2[r]); }
	for j in 0..16 { t0x[j] = (t0x[j] as u32).checked_div(t0y[j] as u32).unwrap_or(0) as u32; }
	let t1: R<1> = R([vld1q_u32(t0x.as_ptr().add(0))]);
	let t2 = i2e7ff3d92a83bab7(l, lid0, live, x1, t1);
	let t3 = splat(8u32);
	let t4: R<1> = R([vmulq_u32(t3[0], t2[0])]);
	let t5 = splat(400u32);
	let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x0 as *const u8, t7, 1);
	x4 = R([t8[0]]);
	let t9 = splat64(x0 as usize as u64);
	let t10 = i9b1c3f4b861184ea(l, lid0, live, t9, x4, 8u32);
	let mut t11x = [0u32; 16];
	let mut t11y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t11x.as_mut_ptr().add(16 * r), x3[r]); vst1q_u32(t11y.as_mut_ptr().add(16 * r), x2[r]); }
	for j in 0..16 { t11x[j] = (t11x[j] as u32).checked_rem(t11y[j] as u32).unwrap_or(0) as u32; }
	let t12: R<1> = R([vld1q_u32(t11x.as_ptr().add(0))]);
	let t13: R<1> = R([vmulq_u32(t3[0], t12[0])]);
	res = R([vaddq_u32(t10[0], t13[0])]);
	return res;
}

/// `i128_min`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76a092ae3b243bfd(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 16]; 16] {
	let mut live = k;
	let mut res: [[u8; 16]; 16] = [[0u8; 16]; 16];
	let t0 = i372f517e2ef7337d(l, lid0, live, x1b, x1i, x0b, x0i);
	let t1 = ibd10874c239b7478(l, lid0, live, t0, x1b, x1i, x0b, x0i);
	for j in 0..16 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `cache_col`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76a13cc84f2dae8f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	res = ld_u16(x0.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x2) as u64) as usize) as *const u8, t0, 1);
	return res;
}

/// `parts_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76edd25a652fc16c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if (8u32) == 8u32 && ((x1.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 15 * ((8u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x0 as *const u8).add((x1.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
		let t2 = vld2q_u32((t1 as *const u32).add(0));
		t0 = R([t2.0, t2.1]);
	} else {
		let mut t3 = Z2;
		if ((x1.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 15 * ((8u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t4 = (x0 as *const u8).add((x1.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
			let t5 = (8u32 as usize) * 1;
			t3 = ldj_u64(|j| t4.add(j * t5) as *const u8);
		} else {
			let t6: R<1> = R([vmlaq_u32(vdupq_n_u32(x1.wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
			let t7 = ix_on(live, t6);
			t3 = ld_u64(x0 as *const u8, t7, 1);
		}
		t0 = t3;
	}
	res = t0;
	return res;
}

/// `consolidate_enckeys_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i77562e6054d87e7f(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_76: u32 = 0;
	let mut x9_92: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = i8529fe52b165be2c(l, lid0, live, t3, t0.as_ptr(), t4);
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

/// `kill_less`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i77a8abf871356497(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> bool {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = (a0.wrapping_add((a1.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	x4 = (a0.wrapping_add((a1.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned();
	if ((x3) != (x4)) {
		res = x3 < x4;
		return res;
	}
	x5 = (a0.wrapping_add((a2.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	x6 = (a0.wrapping_add((a2.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned();
	if ((x5) != (x6)) {
		res = x5 < x6;
		return res;
	}
	res = x1 < x2;
	return res;
}

/// `ch_view_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7804de745f772c98(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<1>) -> R<1> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x3 < 7u32 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: R<2>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let mut t4 = [0u32; 32];
			let mut t5 = t3;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x0, x3);
				let t7: u64 = t6 as u64;
				t4[j] = t7 as u32;
				t4[16 + j] = (t7 >> 32) as u32;
			}
			t2 = core::mem::transmute::<[u32; 32], R<2>>(t4);
		} else {
			let t8 = i33c18fc931fb820f(l, lid0, t0, x0, x3);
			t2 = splat64(t8 as u64);
		}
		let t9 = ne64(t2, splat64(0i64 as u64));
		let t10: R<1> = R([vandq_u32(t0[0], t9[0])]);
		let mut t11: R<1> = t9;
		if any(&t10) {
			let t12: R<2>;
			let t13 = bits(&t10);
			if t13.count_ones() <= 2 {
				let mut t14 = [0u32; 32];
				let mut t15 = t13;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x0, x3);
					let t17: u64 = t16 as u64;
					t14[j] = t17 as u32;
					t14[16 + j] = (t17 >> 32) as u32;
				}
				t12 = core::mem::transmute::<[u32; 32], R<2>>(t14);
			} else {
				let t18 = i33c18fc931fb820f(l, lid0, t10, x0, x3);
				t12 = splat64(t18 as u64);
			}
			let t19 = eq64(t12, x1);
			t11 = R([vbslq_u32(t10[0], t19[0], t11[0])]);
		}
		let t20: R<1> = R([vandq_u32(t0[0], t11[0])]);
		let mut t21: R<1> = t11;
		if any(&t20) {
			let t22: R<1>;
			let t23 = bits(&t20);
			if t23.count_ones() <= 2 {
				let mut t24 = [0u32; 16];
				let mut t25 = t23;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = ic77ae4622f2e0427(l, lid0, splat(u32::MAX), x3);
					t24[j] = t26;
				}
				t22 = core::mem::transmute::<[u32; 16], R<1>>(t24);
			} else {
				let t27 = ic77ae4622f2e0427(l, lid0, t20, x3);
				t22 = splat(t27);
			}
			let t28: R<1> = R([vceqq_u32(t22[0], x2[0])]);
			t21 = R([vbslq_u32(t20[0], t28[0], t21[0])]);
		}
		let t29: R<1> = R([vandq_u32(t0[0], t21[0])]);
		{
			let t30 = splat(x3);
			res = R([vbslq_u32(t29[0], t30[0], res[0])]);
			live = R([vbicq_u32(live[0], t29[0])]);
		}
		let t31: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t32 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t33 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t33[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `atom_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i783d2429b7b69dcf(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 56);
	let t3 = Z1;
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = i44ecaa5fe41c6be1(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6: R<1> = R([vcneq_u32(t5[0], t3[0])]);
		let t7 = splat(4294967295u32);
		let t8: R<1> = R([vcneq_u32(x5[0], t7[0])]);
		let t9: R<1> = R([vandq_u32(t6[0], t8[0])]);
		t4 = R([vandq_u32(t4[0], t9[0])]);
		if !any(&t4) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			let t11 = splat(x7);
			let t12: R<1> = R([vcltq_u32(t11[0], x5[0])]);
			t10 = R([vandq_u32(t10[0], t12[0])]);
			if !any(&t10) { break; }
			let t13: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))]);
			let t14 = splat(255u32);
			let t15: R<1> = R([vandq_u32(t13[0], t14[0])]);
			let t16: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
			let t17 = splat(8u32);
			let t18: R<1> = R([vmulq_u32(t17[0], t16[0])]);
			let t19: R<1> = R([t15[0]]);
			let t20: R<1> = R([t18[0]]);
			let t21 = shlv64(cat_w(t19, Z1), t20);
			let t22 = x2 | t21;
			x2 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t22[r], x2[r])));
			let t23: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
			let t24 = splat(7u32);
			let t25: R<1> = R([vceqq_u32(t23[0], t24[0])]);
			let t26: R<1> = R([vandq_u32(t10[0], t25[0])]);
			{
				let t27: R<2>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
					let t30 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
					let mut t31 = [0u32; 32];
					let mut t32 = t28;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t29[16 + j] as u64) << 32 | t29[j] as u64, (t30[16 + j] as u64) << 32 | t30[j] as u64);
						let t34: u64 = t33;
						t31[j] = t34 as u32;
						t31[16 + j] = (t34 >> 32) as u32;
					}
					t27 = core::mem::transmute::<[u32; 32], R<2>>(t31);
				} else {
					t27 = i611fd4470fc4c518(l, lid0, t26, x1, x2);
				}
				x1 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t27[r], x1[r])));
				x2 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t0[r], x2[r])));
			}
			let t35: R<1> = R([vandq_u32(t10[0], live[0])]);
			let t36 = x7;
			x7 = x7.wrapping_add(1u32);
			let t37 = x6;
			x6 = R([vsubq_u32(x6[0], t35[0])]);
		}
	}
	let t38: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(7u32))]);
	let t39: R<1> = R([vcneq_u32(t38[0], t3[0])]);
	let t40: R<1> = R([vandq_u32(live[0], t39[0])]);
	{
		let t41: R<2>;
		let t42 = bits(&t40);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t44 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let mut t45 = [0u32; 32];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t43[16 + j] as u64) << 32 | t43[j] as u64, (t44[16 + j] as u64) << 32 | t44[j] as u64);
				let t48: u64 = t47;
				t45[j] = t48 as u32;
				t45[16 + j] = (t48 >> 32) as u32;
			}
			t41 = core::mem::transmute::<[u32; 32], R<2>>(t45);
		} else {
			t41 = i611fd4470fc4c518(l, lid0, t40, x1, x2);
		}
		x1 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t41[r], x1[r])));
	}
	let t49 = cat_w(lo(x6), Z1);
	res = i611fd4470fc4c518(l, lid0, live, x1, t49);
	return res;
}

/// `state_owner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i785e2817ffd84874(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
	let [mut x3, mut x4_44, mut x4_48, mut x4_52] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat(x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = splat64(x0 as usize as u64);
		let t4 = i134db8613b1ab0de(l, lid0, t0, t3, x3);
		let t5 = iota(0u32);
		let t6 = ix_on(t0, t5);
		x4_44 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(44) as *const u8, t6, 80);
		let t7 = ix_on(t0, t5);
		x4_48 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(48) as *const u8, t7, 80);
		let t8 = ix_on(t0, t5);
		x4_52 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(52) as *const u8, t8, 80);
		let t9 = splat(x2);
		let t10: R<1> = R([vcgeq_u32(t9[0], x4_44[0])]);
		let t11: R<1> = R([vandq_u32(t0[0], t10[0])]);
		{
			let t12 = splat(x2);
			let t13: R<1> = R([vcltq_u32(t12[0], x4_48[0])]);
			let mut t14 = Z1;
			let t15: R<1> = R([vandq_u32(t11[0], t13[0])]);
			let t16: R<1> = R([vbicq_u32(t11[0], t13[0])]);
			{
				t14 = R([vbslq_u32(t15[0], x3[0], t14[0])]);
			}
			{
				t14 = R([vbslq_u32(t16[0], t1[0], t14[0])]);
			}
			res = R([vbslq_u32(t11[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], t11[0])]);
		}
		let t17: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t17) {
			x3 = x4_52;
		}
		let t18: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t19 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t19[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `intern_scan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i789cad75866df28f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i45ec392597444c18(l, lid0, arg0);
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

/// `sk_atomic_add`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78d3567123ae05ac(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>) {
	let mut live = k;
	let t0: R<1> = R([vshlq_n_u32::<2>(x0i[0])]);
	let t1: R<1> = R([vshrq_n_u32::<30>(x0i[0])]);
	let t2 = cat_w(t0, t1);
	let t3 = splat64(x0b as usize as u64) + t2;
	let t4 = cat_w(lo(t3), hi(t3));
	let t5 = id4b06221d51aeabb(l, lid0, live, t4, x1);
}

/// `ix_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78f67fed557d87ff(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> [u8; 304] {
	let mut x2 = [0u8; 304];
	let mut live = k;
	let mut res: [u8; 304] = [0u8; 304];
	if !any(&live) { return res; }
	let t0 = i7e18a80d14e51ea7(l, lid0, live, x0);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x2.as_mut_ptr() as *const u8) as *mut u8, 216); }
	let t1 = i5d1e6755a9f85b05(l, lid0, live, x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(216usize) as *mut u32).write_unaligned(t1);
	let t2 = i51ca57f8c0a59267(l, lid0, live, x0, x1);
	if any(&live) { core::ptr::copy(t2.as_ptr(), (x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *mut u8, 72); }
	let t3 = i089732c819d78a5d(l, lid0, live, (x2.as_mut_ptr() as *const u8).wrapping_add(232usize));
	((x2.as_mut_ptr() as *const u8).wrapping_add(220usize) as *mut u32).write_unaligned(t3);
	((x2.as_mut_ptr() as *const u8).wrapping_add(224usize) as *mut u32).write_unaligned((x1.wrapping_add((((x2.as_mut_ptr() as *const u8).wrapping_add(216usize) as *const u32).read_unaligned().wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(228usize) as *mut u32).write_unaligned(1u32);
	loop {
		if !(((x2.as_mut_ptr() as *const u8).wrapping_add(228usize) as *const u32).read_unaligned() < ((x2.as_mut_ptr() as *const u8).wrapping_add(220usize) as *const u32).read_unaligned()) { break; }
		((x2.as_mut_ptr() as *const u8).wrapping_add(228usize) as *mut u32).write_unaligned(((x2.as_mut_ptr() as *const u8).wrapping_add(228usize) as *const u32).read_unaligned().wrapping_mul(2u32));
	}
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 304]).read_unaligned();
	return res;
}

/// `runs_same`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i796fff9e652aac03(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	x3 = 0u32;
	x4 = i26a8d1968575724a(l, lid0, live, x0);
	't0: loop {
		if !(x3 < x4) { break; }
		let t1 = i4f183bad7316eb74(l, lid0, live, x0, x1, x3);
		let t2 = i4f183bad7316eb74(l, lid0, live, x0, x2, x3);
		if ((t1) != (t2)) {
			res = 0i32 != 0;
			return res;
		}
		let t3 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = 1i32 != 0;
	return res;
}

/// `sk_ranks_begin`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i799eab891560be4c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = 0u32;
	loop {
		if !(x1 < 8192u32) { break; }
		(x0.wrapping_add(51536usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
	}
}

/// `state_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79a67b89af92e6ed(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x1) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		let t1 = iccf92246b536d40a(l, lid0, live, x0, x1);
		t0 = (t1.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `text_char`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79dee5d0bcb56b80(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 < 55296u32;
	if !t0 {
		let mut t1: bool = x0 >= 57344u32;
		if t1 {
			t1 = x0 <= 1114111u32;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `probe_id`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a46617b6f20be98(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(168usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

