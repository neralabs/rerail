//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_analyse`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29e8d100ea25ed61(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<2>, x5: R<2>, x6: R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x9 = [[0u8; 208]; 8];
	let mut x18 = [[0u8; 208]; 8];
	let mut x41 = [[0u8; 208]; 8];
	let mut x47 = [[0u8; 208]; 8];
	let mut x54 = [[0u8; 208]; 8];
	let mut x59 = [[0u8; 208]; 8];
	let mut x64 = [[0u8; 208]; 8];
	let mut x66 = [[0u8; 208]; 8];
	let mut x68 = [[0u8; 208]; 8];
	let mut x15: u32 = 0;
	let mut x23: u32 = 0;
	let mut x26: u32 = 0;
	let mut x33: u32 = 0;
	let mut x37: u32 = 0;
	let mut x39: u32 = 0;
	let mut x50: u32 = 0;
	let mut x56: u32 = 0;
	let mut x62: u32 = 0;
	let [mut x7, mut x8, mut x10, mut x11, mut x14, mut x16, mut x19, mut x22, mut x24, mut x27, mut x28, mut x30, mut x34, mut x36, mut x38, mut x40, mut x42, mut x44, mut x45, mut x46, mut x48, mut x52, mut x53, mut x55, mut x57, mut x60, mut x63, mut x65, mut x67, mut x69, mut x70] = [Z1; 31];
	let [mut x12, mut x13, mut x17, mut x20, mut x21, mut x25, mut x29, mut x31, mut x32, mut x35, mut x43, mut x49, mut x51, mut x58, mut x61] = [Z2; 15];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = Z1;
		return res;
	}
	let t0 = splat(32u32);
	let t1: R<1> = R([vcgtq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(1u32);
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = Z1;
		x7 = t4;
		x8 = t4;
		let t5 = if744221f5e55cc53(l, lid0, live, x0, x4, x5);
		let t6 = core::mem::transmute::<R<1>, [u32; 8]>(live);
		for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
		x10 = idbb6018b887d2e5d(l, lid0, live, x9.as_mut_ptr() as *const u8, 0u32);
		let mut t7 = live;
		loop {
			let t8 = splat(4294967295u32);
			let t9: R<1> = R([vcneq_u32(x10[0], t8[0])]);
			t7 = R([vandq_u32(t7[0], t9[0])]);
			if !any(&t7) { break; }
			let t10 = x8;
			x8 = R([vsubq_u32(x8[0], t7[0])]);
			let t11: R<1> = R([vandq_u32(t7[0], live[0])]);
			x10 = idbb6018b887d2e5d(l, lid0, t11, x9.as_mut_ptr() as *const u8, 0u32);
		}
		let t12 = splat(64u32);
		let t13: R<1> = R([vcgtq_u32(x8[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		{
			let t15 = splat(1u32);
			res = R([vbslq_u32(t14[0], t15[0], res[0])]);
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		if any(&live) {
			let t16 = splat64(0i64 as u64);
			x11 = ifcf376b0e11d9b4f(l, lid0, live, x0, x4, x5, 1i32 != 0, t16, t16);
			let mut t17 = live;
			loop {
				let t18 = splat(4294967295u32);
				let t19: R<1> = R([vcneq_u32(x11[0], t18[0])]);
				t17 = R([vandq_u32(t17[0], t19[0])]);
				if !any(&t17) { break; }
				let mut t20 = Z1;
				x12 = i28f2cc2fe7408237(l, lid0, t17, x0, x11);
				x13 = ia88efc4e3f2d8073(l, lid0, t17, x0, x11);
				let t21 = lt64s(x12, splat64(0i64 as u64));
				let t22 = ge64s(x12, splat64(64i64 as u64));
				let t23: R<1> = R([vorrq_u32(t21[0], t22[0])]);
				let t24 = ge64s(x13, splat64(64i64 as u64));
				let t25: R<1> = R([vorrq_u32(t23[0], t24[0])]);
				let t26: R<1> = R([vandq_u32(t17[0], t25[0])]);
				{
					let t27 = splat(1u32);
					res = R([vbslq_u32(t26[0], t27[0], res[0])]);
					live = R([vbicq_u32(live[0], t26[0])]);
				}
				let t28: R<1> = R([vbicq_u32(vandq_u32(t17[0], live[0]), t20[0])]);
				if any(&t28) {
					let t29 = splat64(x1 as usize as u64);
					let t30 = i8b940927d6db7cbc(l, lid0, t28, x0, t29, x11);
					let t31: R<1> = R([vmvnq_u32(t30[0])]);
					let t32: R<1> = R([vandq_u32(t28[0], t31[0])]);
					if any(&t32) {
						t20 = R([vorrq_u32(t20[0], t32[0])]);
					}
					let t33: R<1> = R([vbicq_u32(vandq_u32(t28[0], live[0]), t20[0])]);
					if any(&t33) {
						x14 = t18;
						x15 = 0u32;
						let mut t34 = t33;
						loop {
							let t35: R<1> = R([vceqq_u32(x14[0], t18[0])]);
							let t36: R<1> = R([vandq_u32(vdupq_n_u32(if x15 < 4u32 { u32::MAX } else { 0 }), t35[0])]);
							t34 = R([vandq_u32(t34[0], t36[0])]);
							if !any(&t34) { break; }
							let t37: R<2>;
							let t38 = bits(&t34);
							if t38.count_ones() <= 2 {
								let mut t39 = [0u32; 16];
								let mut t40 = t38;
								while t40 != 0 {
									let j = t40.trailing_zeros() as usize;
									t40 &= t40 - 1;
									let t41 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 29u32.wrapping_add(x15));
									let t42: u64 = t41 as u64;
									t39[j] = t42 as u32;
									t39[8 + j] = (t42 >> 32) as u32;
								}
								t37 = core::mem::transmute::<[u32; 16], R<2>>(t39);
							} else {
								let t43 = i33c18fc931fb820f(l, lid0, t34, x1, 29u32.wrapping_add(x15));
								t37 = splat64(t43 as u64);
							}
							let t44 = ne64(t37, splat64(0i64 as u64));
							let t45: R<1> = R([vandq_u32(t34[0], t44[0])]);
							let mut t46: R<1> = t44;
							if any(&t45) {
								let t47: R<2>;
								let t48 = bits(&t45);
								if t48.count_ones() <= 2 {
									let mut t49 = [0u32; 16];
									let mut t50 = t48;
									while t50 != 0 {
										let j = t50.trailing_zeros() as usize;
										t50 &= t50 - 1;
										let t51 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 29u32.wrapping_add(x15));
										let t52: u64 = t51 as u64;
										t49[j] = t52 as u32;
										t49[8 + j] = (t52 >> 32) as u32;
									}
									t47 = core::mem::transmute::<[u32; 16], R<2>>(t49);
								} else {
									let t53 = i33c18fc931fb820f(l, lid0, t45, x1, 29u32.wrapping_add(x15));
									t47 = splat64(t53 as u64);
								}
								let t54 = splat64(a1 as usize as u64);
								let t55 = splat(a0);
								let t56 = splat(5u32);
								let t57 = ie66e47c31f67939d(l, lid0, t45, t54, t55, x11, t56);
								let t58 = eq64(t47, t57);
								t46 = R([vbslq_u32(t45[0], t58[0], t46[0])]);
							}
							let t59: R<1> = R([vandq_u32(t34[0], t46[0])]);
							{
								let t60 = splat(x15);
								x14 = R([vbslq_u32(t59[0], t60[0], x14[0])]);
							}
							let t61: R<1> = R([vandq_u32(t34[0], live[0])]);
							let t62 = x15;
							x15 = x15.wrapping_add(1u32);
						}
						let t63: R<1> = R([vceqq_u32(x14[0], t18[0])]);
						let t64: R<1> = R([vandq_u32(t33[0], t63[0])]);
						{
							let t65 = splat(13u32);
							res = R([vbslq_u32(t64[0], t65[0], res[0])]);
							live = R([vbicq_u32(live[0], t64[0])]);
						}
						let t66: R<1> = R([vbicq_u32(vandq_u32(t33[0], live[0]), t20[0])]);
						if any(&t66) {
							let t67 = splat(176u32);
							let t68: R<1> = R([vmulq_u32(t67[0], x7[0])]);
							x16 = R([vaddq_u32(x2[0], t68[0])]);
							let t69: R<1> = R([x12[0]]);
							let t70: R<1> = R([vaddq_u32(x16[0], t4[0])]);
							let t71 = words1(t70);
							stj_u32(t66, t69, |j| (x1 as *mut u8).add(t71[j] as usize * 1));
							let t72 = splat(1u32);
							let t73: R<1> = R([vaddq_u32(x14[0], t72[0])]);
							let t74 = splat(4u32);
							let t75: R<1> = R([vaddq_u32(x16[0], t74[0])]);
							let t76 = words1(t75);
							stj_u32(t66, t73, |j| (x1 as *mut u8).add(t76[j] as usize * 1));
							let t77 = splat(8u32);
							let t78: R<1> = R([vaddq_u32(x16[0], t77[0])]);
							let t79 = words1(t78);
							stj_u32(t66, x7, |j| (x1 as *mut u8).add(t79[j] as usize * 1));
							let t80 = splat(12u32);
							let t81: R<1> = R([vaddq_u32(x16[0], t80[0])]);
							let t82 = words1(t81);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t82[j] as usize * 1));
							let t83 = splat(16u32);
							let t84: R<1> = R([vaddq_u32(x16[0], t83[0])]);
							let t85 = words1(t84);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t85[j] as usize * 1));
							let t86 = splat(20u32);
							let t87: R<1> = R([vaddq_u32(x16[0], t86[0])]);
							let t88 = words1(t87);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t88[j] as usize * 1));
							let t89: R<1> = R([vaddq_u32(x16[0], t0[0])]);
							let t90 = words1(t89);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t90[j] as usize * 1));
							let t91 = splat(36u32);
							let t92: R<1> = R([vaddq_u32(x16[0], t91[0])]);
							let t93 = words1(t92);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t93[j] as usize * 1));
							let t94 = splat(40u32);
							let t95: R<1> = R([vaddq_u32(x16[0], t94[0])]);
							let t96 = words1(t95);
							stj_u32(t66, t83, |j| (x1 as *mut u8).add(t96[j] as usize * 1));
							let t97 = splat(24u32);
							let t98: R<1> = R([vaddq_u32(x16[0], t97[0])]);
							let t99 = splat64(0u64);
							let t100 = words1(t98);
							stj_u64(t66, t99, |j| (x1 as *mut u8).add(t100[j] as usize * 1));
							let t101 = x7;
							x7 = R([vsubq_u32(x7[0], t66[0])]);
						}
					}
				}
				let t102: R<1> = R([vandq_u32(t17[0], live[0])]);
				let t103 = i28f2cc2fe7408237(l, lid0, t102, x0, x11);
				let t104 = ia88efc4e3f2d8073(l, lid0, t102, x0, x11);
				let t105 = ifcf376b0e11d9b4f(l, lid0, t102, x0, x4, x5, 0i32 != 0, t103, t104);
				x11 = R([vbslq_u32(t102[0], t105[0], x11[0])]);
				t17 = R([vandq_u32(t17[0], live[0])]);
			}
			if any(&live) {
				let t106 = splat64(0u64);
				x17 = R(core::array::from_fn(|r| vbslq_u32(live[0], t106[r], x17[r])));
				let t107 = if744221f5e55cc53(l, lid0, live, x0, x4, x5);
				let t108 = core::mem::transmute::<R<1>, [u32; 8]>(live);
				for j in 0..8 { if t108[j] != 0 { core::ptr::copy(((t107.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x18.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
				let t109 = idbb6018b887d2e5d(l, lid0, live, x18.as_mut_ptr() as *const u8, 0u32);
				x19 = R([vbslq_u32(live[0], t109[0], x19[0])]);
				let mut t110 = live;
				loop {
					let t111 = splat(4294967295u32);
					let t112: R<1> = R([vcneq_u32(x19[0], t111[0])]);
					t110 = R([vandq_u32(t110[0], t112[0])]);
					if !any(&t110) { break; }
					let mut t113 = Z1;
					x20 = i28f2cc2fe7408237(l, lid0, t110, x0, x19);
					x21 = ia88efc4e3f2d8073(l, lid0, t110, x0, x19);
					let t114 = ge64s(x21, splat64(0i64 as u64));
					let t115: R<1> = R([vbicq_u32(t110[0], t114[0])]);
					let mut t116: R<1> = t114;
					if any(&t115) {
						let t117 = splat64(x1 as usize as u64);
						let t118 = i8b940927d6db7cbc(l, lid0, t115, x0, t117, x19);
						t116 = R([vbslq_u32(t115[0], t118[0], t116[0])]);
					}
					let t119: R<1> = R([vandq_u32(t110[0], t116[0])]);
					if any(&t119) {
						t113 = R([vorrq_u32(t113[0], t119[0])]);
					}
					let t120: R<1> = R([vbicq_u32(vandq_u32(t110[0], live[0]), t113[0])]);
					if any(&t120) {
						x22 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x23 = 0u32;
						x24 = ie8e949bf2fc88d66(l, lid0, t120, x0, x4, x5, x20, x21);
						let mut t121 = t120;
						loop {
							let t122 = splat(x23);
							let t123: R<1> = R([vcltq_u32(t122[0], x24[0])]);
							let t124: R<1> = R([vandq_u32(t123[0], x22[0])]);
							t121 = R([vandq_u32(t121[0], t124[0])]);
							if !any(&t121) { break; }
							let t125 = splat64(x1 as usize as u64);
							let t126 = splat(x23);
							let t127 = ifeac7376d74af133(l, lid0, t121, x0, t125, x4, x5, x19, t126, &mut x25);
							let t128 = splat(1u32);
							let t129: R<1> = R([vceqq_u32(t127[0], t128[0])]);
							let t130: R<1> = R([vandq_u32(t121[0], t129[0])]);
							let mut t131: R<1> = t129;
							if any(&t130) {
								let t132 = id4f3d1922b628de7(l, lid0, t130, x0, x1, x4, x5, x25);
								t131 = R([vbslq_u32(t130[0], t132[0], t131[0])]);
							}
							let t133: R<1> = R([vandq_u32(t121[0], t131[0])]);
							{
								let t134 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								x22 = R([vbslq_u32(t133[0], t134[0], x22[0])]);
							}
							let t135: R<1> = R([vandq_u32(t121[0], live[0])]);
							let t136 = x23;
							x23 = x23.wrapping_add(1u32);
						}
						let t137: R<1> = R([vandq_u32(t120[0], x22[0])]);
						{
							let t138: R<1> = R([x20[0]]);
							let t139 = shlv64(splat64(1u64), t138);
							let t140 = x17 | t139;
							x17 = R(core::array::from_fn(|r| vbslq_u32(t137[0], t140[r], x17[r])));
						}
					}
					let t141: R<1> = R([vandq_u32(t110[0], live[0])]);
					let t142 = idbb6018b887d2e5d(l, lid0, t141, x18.as_mut_ptr() as *const u8, 0u32);
					x19 = R([vbslq_u32(t141[0], t142[0], x19[0])]);
				}
				x26 = 0u32;
				let mut t143 = live;
				loop {
					let t144 = splat(x26);
					let t145: R<1> = R([vcltq_u32(t144[0], x3[0])]);
					t143 = R([vandq_u32(t143[0], t145[0])]);
					if !any(&t143) { break; }
					let mut t146 = Z1;
					let t147 = splat(176u32.wrapping_mul(x26));
					x27 = R([vaddq_u32(x2[0], t147[0])]);
					x28 = t4;
					let t148: R<2>;
					let t149 = bits(&t143);
					if t149.count_ones() <= 2 {
						let t150 = core::mem::transmute::<R<1>, [u32; 8]>(x27);
						let mut t151 = [0u32; 16];
						let mut t152 = t149;
						while t152 != 0 {
							let j = t152.trailing_zeros() as usize;
							t152 &= t152 - 1;
							let t153 = ic749f2aafec7a6e5(l, lid0, splat(u32::MAX), x1, t150[j]);
							let t154: u64 = t153 as u64;
							t151[j] = t154 as u32;
							t151[8 + j] = (t154 >> 32) as u32;
						}
						t148 = core::mem::transmute::<[u32; 16], R<2>>(t151);
					} else {
						let t155 = splat64(x1 as usize as u64);
						t148 = i8349fdfae9a40bd4(l, lid0, t143, t155, x27);
					}
					x29 = t148;
					x30 = ifcf376b0e11d9b4f(l, lid0, t143, x0, x4, x5, 1i32 != 0, t16, t16);
					let mut t156 = t143;
					loop {
						let t157 = splat(4294967295u32);
						let t158: R<1> = R([vcneq_u32(x30[0], t157[0])]);
						t156 = R([vandq_u32(t156[0], t158[0])]);
						if !any(&t156) { break; }
						let mut t159 = Z1;
						x31 = i28f2cc2fe7408237(l, lid0, t156, x0, x30);
						x32 = ia88efc4e3f2d8073(l, lid0, t156, x0, x30);
						let t160 = ne64(x31, x29);
						let t161 = lt64s(x32, splat64(0i64 as u64));
						let t162: R<1> = R([vorrq_u32(t160[0], t161[0])]);
						let t163: R<1> = R([vandq_u32(t156[0], t162[0])]);
						if any(&t163) {
							t159 = R([vorrq_u32(t159[0], t163[0])]);
						}
						let t164: R<1> = R([vbicq_u32(vandq_u32(t156[0], live[0]), t159[0])]);
						if any(&t164) {
							x33 = 0u32;
							x34 = ie8e949bf2fc88d66(l, lid0, t164, x0, x4, x5, x31, x32);
							let mut t165 = t164;
							loop {
								let t166 = splat(x33);
								let t167: R<1> = R([vcltq_u32(t166[0], x34[0])]);
								t165 = R([vandq_u32(t165[0], t167[0])]);
								if !any(&t165) { break; }
								let mut t168 = Z1;
								let t169 = splat64(x1 as usize as u64);
								let t170 = splat(x33);
								let t171 = ifeac7376d74af133(l, lid0, t165, x0, t169, x4, x5, x30, t170, &mut x35);
								let t172 = splat(1u32);
								let t173: R<1> = R([vcneq_u32(t171[0], t172[0])]);
								let t174: R<1> = R([vandq_u32(t165[0], t173[0])]);
								if any(&t174) {
									t168 = R([vorrq_u32(t168[0], t174[0])]);
								}
								let t175: R<1> = R([vbicq_u32(vandq_u32(t165[0], live[0]), t168[0])]);
								if any(&t175) {
									x36 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									x37 = 0u32;
									let mut t176 = t175;
									loop {
										let t177 = splat(x37);
										let t178: R<1> = R([vcltq_u32(t177[0], x28[0])]);
										t176 = R([vandq_u32(t176[0], t178[0])]);
										if !any(&t176) { break; }
										let t179: R<1> = R([vbicq_u32(t176[0], x36[0])]);
										let mut t180: R<1> = x36;
										if any(&t179) {
											let t181: R<2>;
											let t182 = bits(&t179);
											if t182.count_ones() <= 2 {
												let t183 = core::mem::transmute::<R<1>, [u32; 8]>(x27);
												let mut t184 = [0u32; 16];
												let mut t185 = t182;
												while t185 != 0 {
													let j = t185.trailing_zeros() as usize;
													t185 &= t185 - 1;
													let t186 = ib6f5ad8b632b4f82(l, lid0, splat(u32::MAX), x1, t183[j], x37);
													let t187: u64 = t186 as u64;
													t184[j] = t187 as u32;
													t184[8 + j] = (t187 >> 32) as u32;
												}
												t181 = core::mem::transmute::<[u32; 16], R<2>>(t184);
											} else {
												let t188 = splat64(x1 as usize as u64);
												let t189 = splat(x37);
												t181 = if30d68ace53489cf(l, lid0, t179, t188, x27, t189);
											}
											let t190 = eq64(t181, x35);
											t180 = R([vbslq_u32(t179[0], t190[0], t180[0])]);
										}
										x36 = R([vbslq_u32(t176[0], t180[0], x36[0])]);
										let t191: R<1> = R([vandq_u32(t176[0], live[0])]);
										let t192 = x37;
										x37 = x37.wrapping_add(1u32);
									}
									let t193: R<1> = R([vbicq_u32(t175[0], x36[0])]);
									let mut t194: R<1> = x36;
									if any(&t193) {
										let t195 = ia86517c652823539(l, lid0, t193, x0, x4, x5, x29, x35);
										let t196: R<1> = R([vmvnq_u32(t195[0])]);
										t194 = R([vbslq_u32(t193[0], t196[0], t194[0])]);
									}
									let t197: R<1> = R([vandq_u32(t175[0], t194[0])]);
									if any(&t197) {
										t168 = R([vorrq_u32(t168[0], t197[0])]);
									}
									let t198: R<1> = R([vbicq_u32(vandq_u32(t175[0], live[0]), t168[0])]);
									if any(&t198) {
										let t199: R<1> = R([vaddq_u32(x28[0], t172[0])]);
										let t200 = splat(16u32);
										let t201: R<1> = R([vcgeq_u32(t199[0], t200[0])]);
										let t202: R<1> = R([vandq_u32(t198[0], t201[0])]);
										{
											let t203 = splat(2u32);
											res = R([vbslq_u32(t202[0], t203[0], res[0])]);
											live = R([vbicq_u32(live[0], t202[0])]);
										}
										let t204: R<1> = R([vbicq_u32(vandq_u32(t198[0], live[0]), t168[0])]);
										if any(&t204) {
											let t205 = splat(48u32);
											let t206: R<1> = R([vaddq_u32(x27[0], t205[0])]);
											let t207 = splat(8u32);
											let t208: R<1> = R([vmulq_u32(t207[0], x28[0])]);
											let t209: R<1> = R([vaddq_u32(t206[0], t208[0])]);
											let t210 = words1(t209);
											stj_u64(t204, x35, |j| (x1 as *mut u8).add(t210[j] as usize * 1));
											let t211 = x28;
											x28 = R([vsubq_u32(x28[0], t204[0])]);
										}
									}
								}
								let t212: R<1> = R([vandq_u32(t165[0], live[0])]);
								let t213 = x33;
								x33 = x33.wrapping_add(1u32);
								t165 = R([vandq_u32(t165[0], live[0])]);
							}
						}
						let t214: R<1> = R([vandq_u32(t156[0], live[0])]);
						let t215 = i28f2cc2fe7408237(l, lid0, t214, x0, x30);
						let t216 = ia88efc4e3f2d8073(l, lid0, t214, x0, x30);
						let t217 = ifcf376b0e11d9b4f(l, lid0, t214, x0, x4, x5, 0i32 != 0, t215, t216);
						x30 = R([vbslq_u32(t214[0], t217[0], x30[0])]);
						t156 = R([vandq_u32(t156[0], live[0])]);
					}
					let t218: R<1> = R([vbicq_u32(vandq_u32(t143[0], live[0]), t146[0])]);
					if any(&t218) {
						x38 = t4;
						x39 = 0u32;
						let mut t219 = t218;
						loop {
							let t220 = splat(x39);
							let t221: R<1> = R([vcltq_u32(t220[0], x28[0])]);
							t219 = R([vandq_u32(t219[0], t221[0])]);
							if !any(&t219) { break; }
							x40 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							let t222 = if744221f5e55cc53(l, lid0, t219, x0, x4, x5);
							let t223 = core::mem::transmute::<R<1>, [u32; 8]>(t219);
							for j in 0..8 { if t223[j] != 0 { core::ptr::copy(((t222.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x41.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							x42 = idbb6018b887d2e5d(l, lid0, t219, x41.as_mut_ptr() as *const u8, 0u32);
							let mut t224 = t219;
							loop {
								let t225 = splat(4294967295u32);
								let t226: R<1> = R([vcneq_u32(x42[0], t225[0])]);
								let t227: R<1> = R([vmvnq_u32(x40[0])]);
								let t228: R<1> = R([vandq_u32(t226[0], t227[0])]);
								t224 = R([vandq_u32(t224[0], t228[0])]);
								if !any(&t224) { break; }
								let t229 = i28f2cc2fe7408237(l, lid0, t224, x0, x42);
								let t230 = eq64(t229, x29);
								let t231: R<1> = R([vandq_u32(t224[0], t230[0])]);
								let mut t232: R<1> = t230;
								if any(&t231) {
									let t233 = ia88efc4e3f2d8073(l, lid0, t231, x0, x42);
									let t234 = ge64s(t233, splat64(0i64 as u64));
									t232 = R([vbslq_u32(t231[0], t234[0], t232[0])]);
								}
								let t235: R<1> = R([vandq_u32(t224[0], t232[0])]);
								let mut t236: R<1> = t232;
								if any(&t235) {
									let t237: R<2>;
									let t238 = bits(&t235);
									if t238.count_ones() <= 2 {
										let t239 = core::mem::transmute::<R<1>, [u32; 8]>(x27);
										let mut t240 = [0u32; 16];
										let mut t241 = t238;
										while t241 != 0 {
											let j = t241.trailing_zeros() as usize;
											t241 &= t241 - 1;
											let t242 = ib6f5ad8b632b4f82(l, lid0, splat(u32::MAX), x1, t239[j], x39);
											let t243: u64 = t242 as u64;
											t240[j] = t243 as u32;
											t240[8 + j] = (t243 >> 32) as u32;
										}
										t237 = core::mem::transmute::<[u32; 16], R<2>>(t240);
									} else {
										let t244 = splat64(x1 as usize as u64);
										let t245 = splat(x39);
										t237 = if30d68ace53489cf(l, lid0, t235, t244, x27, t245);
									}
									let t246 = splat64(x1 as usize as u64);
									let t247 = ib50f8edeeff91d75(l, lid0, t235, x0, t246, x4, x5, x42, t237);
									t236 = R([vbslq_u32(t235[0], t247[0], t236[0])]);
								}
								x40 = R([vbslq_u32(t224[0], t236[0], x40[0])]);
								let t248: R<1> = R([vandq_u32(t224[0], live[0])]);
								let t249 = idbb6018b887d2e5d(l, lid0, t248, x41.as_mut_ptr() as *const u8, 0u32);
								x42 = R([vbslq_u32(t248[0], t249[0], x42[0])]);
							}
							let t250: R<1> = R([vmvnq_u32(x40[0])]);
							let t251: R<1> = R([vandq_u32(t219[0], t250[0])]);
							{
								let t252 = splat(1u32.wrapping_shl(x39 as u32));
								let t253: R<1> = R([vorrq_u32(x38[0], t252[0])]);
								x38 = R([vbslq_u32(t251[0], t253[0], x38[0])]);
							}
							let t254: R<1> = R([vandq_u32(t219[0], live[0])]);
							let t255 = x39;
							x39 = x39.wrapping_add(1u32);
						}
						x43 = t106;
						x44 = t4;
						x45 = t4;
						let mut t256 = Z1;
						let t257: R<1> = R([vandq_u32(t218[0], x6[0])]);
						let t258: R<1> = R([vbicq_u32(t218[0], x6[0])]);
						{
							let t259 = splat(1u32);
							t256 = R([vbslq_u32(t257[0], t259[0], t256[0])]);
						}
						{
							let t260: R<1> = R([vcneq_u32(x38[0], t4[0])]);
							let mut t261 = Z1;
							let t262: R<1> = R([vandq_u32(t258[0], t260[0])]);
							let t263: R<1> = R([vbicq_u32(t258[0], t260[0])]);
							{
								let t264 = splat(1u32);
								t261 = R([vbslq_u32(t262[0], t264[0], t261[0])]);
							}
							{
								t261 = R([vbslq_u32(t263[0], t4[0], t261[0])]);
							}
							let t265 = splat(1u32);
							let t266: R<1> = R([vaddq_u32(t265[0], t261[0])]);
							t256 = R([vbslq_u32(t258[0], t266[0], t256[0])]);
						}
						x46 = t256;
						let t267: R<1> = R([vcneq_u32(x38[0], t4[0])]);
						let t268: R<1> = R([vandq_u32(t218[0], t267[0])]);
						if any(&t268) {
							let t269 = if744221f5e55cc53(l, lid0, t268, x0, x4, x5);
							let t270 = core::mem::transmute::<R<1>, [u32; 8]>(t268);
							for j in 0..8 { if t270[j] != 0 { core::ptr::copy(((t269.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x47.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							x48 = idbb6018b887d2e5d(l, lid0, t268, x47.as_mut_ptr() as *const u8, 0u32);
							let mut t271 = t268;
							loop {
								let t272 = splat(4294967295u32);
								let t273: R<1> = R([vcneq_u32(x48[0], t272[0])]);
								t271 = R([vandq_u32(t271[0], t273[0])]);
								if !any(&t271) { break; }
								let mut t274 = Z1;
								x49 = i28f2cc2fe7408237(l, lid0, t271, x0, x48);
								let t275: R<1> = R([x49[0]]);
								let t276 = shrv64(x17, t275);
								let t277 = splat(1u32);
								let t278: R<1> = R([vandq_u32(t276[0], t277[0])]);
								let t279 = eq64(cat_w(t278, Z1), splat64(0u64));
								let t280: R<1> = R([vandq_u32(t271[0], t279[0])]);
								if any(&t280) {
									t274 = R([vorrq_u32(t274[0], t280[0])]);
								}
								let t281: R<1> = R([vbicq_u32(vandq_u32(t271[0], live[0]), t274[0])]);
								if any(&t281) {
									x50 = 0u32;
									let mut t282 = t281;
									loop {
										let t283 = splat(x50);
										let t284: R<1> = R([vcltq_u32(t283[0], x28[0])]);
										t282 = R([vandq_u32(t282[0], t284[0])]);
										if !any(&t282) { break; }
										let t285: R<1> = R([vshlq_u32(x38[0], vnegq_s32(vdupq_n_s32((x50 & 31) as i32)))]);
										let t286: R<1> = R([vandq_u32(t285[0], t277[0])]);
										let t287: R<1> = R([vcneq_u32(t286[0], t4[0])]);
										let t288: R<1> = R([vandq_u32(t282[0], t287[0])]);
										let mut t289: R<1> = t287;
										if any(&t288) {
											let t290: R<2>;
											let t291 = bits(&t288);
											if t291.count_ones() <= 2 {
												let t292 = core::mem::transmute::<R<1>, [u32; 8]>(x27);
												let mut t293 = [0u32; 16];
												let mut t294 = t291;
												while t294 != 0 {
													let j = t294.trailing_zeros() as usize;
													t294 &= t294 - 1;
													let t295 = ib6f5ad8b632b4f82(l, lid0, splat(u32::MAX), x1, t292[j], x50);
													let t296: u64 = t295 as u64;
													t293[j] = t296 as u32;
													t293[8 + j] = (t296 >> 32) as u32;
												}
												t290 = core::mem::transmute::<[u32; 16], R<2>>(t293);
											} else {
												let t297 = splat64(x1 as usize as u64);
												let t298 = splat(x50);
												t290 = if30d68ace53489cf(l, lid0, t288, t297, x27, t298);
											}
											let t299 = splat64(x1 as usize as u64);
											let t300 = i3fa75f5a79b41341(l, lid0, t288, x0, t299, x4, x5, x48, t290);
											t289 = R([vbslq_u32(t288[0], t300[0], t289[0])]);
										}
										let t301: R<1> = R([vandq_u32(t282[0], t289[0])]);
										{
											let t302: R<1> = R([x49[0]]);
											let t303 = shlv64(splat64(1u64), t302);
											let t304 = x43 | t303;
											x43 = R(core::array::from_fn(|r| vbslq_u32(t301[0], t304[r], x43[r])));
										}
										let t305: R<1> = R([vandq_u32(t282[0], live[0])]);
										let t306 = x50;
										x50 = x50.wrapping_add(1u32);
									}
								}
								let t307: R<1> = R([vandq_u32(t271[0], live[0])]);
								let t308 = idbb6018b887d2e5d(l, lid0, t307, x47.as_mut_ptr() as *const u8, 0u32);
								x48 = R([vbslq_u32(t307[0], t308[0], x48[0])]);
							}
							x51 = t106;
							let mut t309 = t268;
							loop {
								let t310 = !x51;
								let t311 = x43 & t310;
								let t312 = ne64(t311, splat64(0u64));
								t309 = R([vandq_u32(t309[0], t312[0])]);
								if !any(&t309) { break; }
								let mut t313 = Z1;
								let t314 = !x51;
								let t315 = x43 & t314;
								let t316: R<1>;
								let t317 = bits(&t309);
								if t317.count_ones() <= 2 {
									let t318 = core::mem::transmute::<R<2>, [u32; 16]>(t315);
									let mut t319 = [0u32; 8];
									let mut t320 = t317;
									while t320 != 0 {
										let j = t320.trailing_zeros() as usize;
										t320 &= t320 - 1;
										let t321 = i5cdd584c9bcaa26f(l, lid0, splat(u32::MAX), (t318[8 + j] as u64) << 32 | t318[j] as u64);
										t319[j] = t321;
									}
									t316 = core::mem::transmute::<[u32; 8], R<1>>(t319);
								} else {
									t316 = i26bf56edfd41bef0(l, lid0, t309, t315);
								}
								x52 = t316;
								let t322: R<1> = R([x52[0]]);
								let t323 = shlv64(splat64(1u64), t322);
								let t324 = x51 | t323;
								x51 = R(core::array::from_fn(|r| vbslq_u32(t309[0], t324[r], x51[r])));
								let t325 = splat(4294967295u32);
								x53 = t325;
								let t326 = if744221f5e55cc53(l, lid0, t309, x0, x4, x5);
								let t327 = core::mem::transmute::<R<1>, [u32; 8]>(t309);
								for j in 0..8 { if t327[j] != 0 { core::ptr::copy(((t326.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x54.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
								x55 = idbb6018b887d2e5d(l, lid0, t309, x54.as_mut_ptr() as *const u8, 0u32);
								let mut t328 = t309;
								loop {
									let t329: R<1> = R([vcneq_u32(x55[0], t325[0])]);
									let t330: R<1> = R([vceqq_u32(x53[0], t325[0])]);
									let t331: R<1> = R([vandq_u32(t329[0], t330[0])]);
									t328 = R([vandq_u32(t328[0], t331[0])]);
									if !any(&t328) { break; }
									let t332 = i28f2cc2fe7408237(l, lid0, t328, x0, x55);
									let t333: R<1> = R([x52[0]]);
									let t334 = eq64(t332, cat_w(t333, Z1));
									let t335: R<1> = R([vandq_u32(t328[0], t334[0])]);
									let mut t336: R<1> = t334;
									if any(&t335) {
										let t337 = ia88efc4e3f2d8073(l, lid0, t335, x0, x55);
										let t338 = eq64(t337, splat64(((-1i32) as i64) as u64));
										t336 = R([vbslq_u32(t335[0], t338[0], t336[0])]);
									}
									let t339: R<1> = R([vandq_u32(t328[0], t336[0])]);
									{
										x53 = R([vbslq_u32(t339[0], x55[0], x53[0])]);
									}
									let t340: R<1> = R([vandq_u32(t328[0], live[0])]);
									let t341 = idbb6018b887d2e5d(l, lid0, t340, x54.as_mut_ptr() as *const u8, 0u32);
									x55 = R([vbslq_u32(t340[0], t341[0], x55[0])]);
								}
								let t342: R<1> = R([vceqq_u32(x53[0], t325[0])]);
								let t343: R<1> = R([vandq_u32(t309[0], t342[0])]);
								if any(&t343) {
									t313 = R([vorrq_u32(t313[0], t343[0])]);
								}
								let t344: R<1> = R([vbicq_u32(vandq_u32(t309[0], live[0]), t313[0])]);
								if any(&t344) {
									x56 = 0u32;
									let t345 = cat_w(lo(x52), Z1);
									let t346 = splat64(((-1i32) as i64) as u64);
									x57 = ie8e949bf2fc88d66(l, lid0, t344, x0, x4, x5, t345, t346);
									let mut t347 = t344;
									loop {
										let t348 = splat(x56);
										let t349: R<1> = R([vcltq_u32(t348[0], x57[0])]);
										t347 = R([vandq_u32(t347[0], t349[0])]);
										if !any(&t347) { break; }
										let mut t350 = Z1;
										let t351 = splat64(x1 as usize as u64);
										let t352 = splat(x56);
										let t353 = ifeac7376d74af133(l, lid0, t347, x0, t351, x4, x5, x53, t352, &mut x58);
										let t354 = splat(1u32);
										let t355: R<1> = R([vcneq_u32(t353[0], t354[0])]);
										let t356: R<1> = R([vandq_u32(t347[0], t355[0])]);
										if any(&t356) {
											t350 = R([vorrq_u32(t350[0], t356[0])]);
										}
										let t357: R<1> = R([vbicq_u32(vandq_u32(t347[0], live[0]), t350[0])]);
										if any(&t357) {
											let t358 = if744221f5e55cc53(l, lid0, t357, x0, x4, x5);
											let t359 = core::mem::transmute::<R<1>, [u32; 8]>(t357);
											for j in 0..8 { if t359[j] != 0 { core::ptr::copy(((t358.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x59.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
											x60 = idbb6018b887d2e5d(l, lid0, t357, x59.as_mut_ptr() as *const u8, 0u32);
											let mut t360 = t357;
											loop {
												let t361: R<1> = R([vcneq_u32(x60[0], t325[0])]);
												t360 = R([vandq_u32(t360[0], t361[0])]);
												if !any(&t360) { break; }
												x61 = i28f2cc2fe7408237(l, lid0, t360, x0, x60);
												let t362: R<1> = R([x61[0]]);
												let t363 = shrv64(x17, t362);
												let t364: R<1> = R([vandq_u32(t363[0], t354[0])]);
												let t365 = ne64(cat_w(t364, Z1), splat64(0u64));
												let t366: R<1> = R([x61[0]]);
												let t367 = shrv64(x43, t366);
												let t368: R<1> = R([vandq_u32(t367[0], t354[0])]);
												let t369 = eq64(cat_w(t368, Z1), splat64(0u64));
												let t370: R<1> = R([vandq_u32(t365[0], t369[0])]);
												let t371: R<1> = R([vandq_u32(t360[0], t370[0])]);
												let mut t372: R<1> = t370;
												if any(&t371) {
													let t373 = splat64(x1 as usize as u64);
													let t374 = i3fa75f5a79b41341(l, lid0, t371, x0, t373, x4, x5, x60, x58);
													t372 = R([vbslq_u32(t371[0], t374[0], t372[0])]);
												}
												let t375: R<1> = R([vandq_u32(t360[0], t372[0])]);
												{
													let t376: R<1> = R([x61[0]]);
													let t377 = shlv64(splat64(1u64), t376);
													let t378 = x43 | t377;
													x43 = R(core::array::from_fn(|r| vbslq_u32(t375[0], t378[r], x43[r])));
												}
												let t379: R<1> = R([vandq_u32(t360[0], live[0])]);
												let t380 = idbb6018b887d2e5d(l, lid0, t379, x59.as_mut_ptr() as *const u8, 0u32);
												x60 = R([vbslq_u32(t379[0], t380[0], x60[0])]);
											}
										}
										let t381: R<1> = R([vandq_u32(t347[0], live[0])]);
										let t382 = x56;
										x56 = x56.wrapping_add(1u32);
									}
								}
							}
							x62 = 0u32;
							let mut t383 = t268;
							loop {
								let t384 = splat(x62);
								let t385: R<1> = R([vcltq_u32(t384[0], x28[0])]);
								t383 = R([vandq_u32(t383[0], t385[0])]);
								if !any(&t383) { break; }
								x63 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								let t386 = if744221f5e55cc53(l, lid0, t383, x0, x4, x5);
								let t387 = core::mem::transmute::<R<1>, [u32; 8]>(t383);
								for j in 0..8 { if t387[j] != 0 { core::ptr::copy(((t386.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x64.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
								x65 = idbb6018b887d2e5d(l, lid0, t383, x64.as_mut_ptr() as *const u8, 0u32);
								let mut t388 = t383;
								loop {
									let t389 = splat(4294967295u32);
									let t390: R<1> = R([vcneq_u32(x65[0], t389[0])]);
									let t391: R<1> = R([vmvnq_u32(x63[0])]);
									let t392: R<1> = R([vandq_u32(t390[0], t391[0])]);
									t388 = R([vandq_u32(t388[0], t392[0])]);
									if !any(&t388) { break; }
									let t393 = ia88efc4e3f2d8073(l, lid0, t388, x0, x65);
									let t394 = lt64s(t393, splat64(0i64 as u64));
									let t395: R<1> = R([vandq_u32(t388[0], t394[0])]);
									let mut t396: R<1> = t394;
									if any(&t395) {
										let t397 = i28f2cc2fe7408237(l, lid0, t395, x0, x65);
										let t398: R<1> = R([t397[0]]);
										let t399 = shrv64(x43, t398);
										let t400 = splat(1u32);
										let t401: R<1> = R([vandq_u32(t399[0], t400[0])]);
										let t402 = ne64(cat_w(t401, Z1), splat64(0u64));
										t396 = R([vbslq_u32(t395[0], t402[0], t396[0])]);
									}
									let t403: R<1> = R([vandq_u32(t388[0], t396[0])]);
									let mut t404: R<1> = t396;
									if any(&t403) {
										let t405: R<2>;
										let t406 = bits(&t403);
										if t406.count_ones() <= 2 {
											let t407 = core::mem::transmute::<R<1>, [u32; 8]>(x27);
											let mut t408 = [0u32; 16];
											let mut t409 = t406;
											while t409 != 0 {
												let j = t409.trailing_zeros() as usize;
												t409 &= t409 - 1;
												let t410 = ib6f5ad8b632b4f82(l, lid0, splat(u32::MAX), x1, t407[j], x62);
												let t411: u64 = t410 as u64;
												t408[j] = t411 as u32;
												t408[8 + j] = (t411 >> 32) as u32;
											}
											t405 = core::mem::transmute::<[u32; 16], R<2>>(t408);
										} else {
											let t412 = splat64(x1 as usize as u64);
											let t413 = splat(x62);
											t405 = if30d68ace53489cf(l, lid0, t403, t412, x27, t413);
										}
										let t414 = splat64(x1 as usize as u64);
										let t415 = ib50f8edeeff91d75(l, lid0, t403, x0, t414, x4, x5, x65, t405);
										t404 = R([vbslq_u32(t403[0], t415[0], t404[0])]);
									}
									x63 = R([vbslq_u32(t388[0], t404[0], x63[0])]);
									let t416: R<1> = R([vandq_u32(t388[0], live[0])]);
									let t417 = idbb6018b887d2e5d(l, lid0, t416, x64.as_mut_ptr() as *const u8, 0u32);
									x65 = R([vbslq_u32(t416[0], t417[0], x65[0])]);
								}
								let t418: R<1> = R([vandq_u32(t383[0], x63[0])]);
								{
									let t419 = splat(1u32.wrapping_shl(x62 as u32));
									let t420: R<1> = R([vorrq_u32(x44[0], t419[0])]);
									x44 = R([vbslq_u32(t418[0], t420[0], x44[0])]);
								}
								let t421: R<1> = R([vandq_u32(t383[0], live[0])]);
								let t422 = x62;
								x62 = x62.wrapping_add(1u32);
							}
							let t423: R<1> = R([vmvnq_u32(x44[0])]);
							let t424: R<1> = R([vandq_u32(x38[0], t423[0])]);
							let t425: R<1> = R([vcneq_u32(t424[0], t4[0])]);
							let t426: R<1> = R([vandq_u32(t268[0], t425[0])]);
							{
								let t427 = splat(14u32);
								res = R([vbslq_u32(t426[0], t427[0], res[0])]);
								live = R([vbicq_u32(live[0], t426[0])]);
							}
							let t428: R<1> = R([vbicq_u32(vandq_u32(t268[0], live[0]), t146[0])]);
							if any(&t428) {
								let t429 = splat(1u32);
								x45 = R([vbslq_u32(t428[0], t429[0], x45[0])]);
								let t430: R<1> = R([vmvnq_u32(x6[0])]);
								let t431: R<1> = R([vandq_u32(t428[0], t430[0])]);
								if any(&t431) {
									let t432 = if744221f5e55cc53(l, lid0, t431, x0, x4, x5);
									let t433 = core::mem::transmute::<R<1>, [u32; 8]>(t431);
									for j in 0..8 { if t433[j] != 0 { core::ptr::copy(((t432.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x66.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
									x67 = idbb6018b887d2e5d(l, lid0, t431, x66.as_mut_ptr() as *const u8, 0u32);
									let mut t434 = t431;
									loop {
										let t435 = splat(4294967295u32);
										let t436: R<1> = R([vcneq_u32(x67[0], t435[0])]);
										t434 = R([vandq_u32(t434[0], t436[0])]);
										if !any(&t434) { break; }
										let t437 = ia88efc4e3f2d8073(l, lid0, t434, x0, x67);
										let t438 = lt64s(t437, splat64(0i64 as u64));
										let t439: R<1> = R([vandq_u32(t434[0], t438[0])]);
										let mut t440: R<1> = t438;
										if any(&t439) {
											let t441 = i28f2cc2fe7408237(l, lid0, t439, x0, x67);
											let t442: R<1> = R([t441[0]]);
											let t443 = shrv64(x43, t442);
											let t444: R<1> = R([vandq_u32(t443[0], t429[0])]);
											let t445 = ne64(cat_w(t444, Z1), splat64(0u64));
											t440 = R([vbslq_u32(t439[0], t445[0], t440[0])]);
										}
										let t446: R<1> = R([vandq_u32(t434[0], t440[0])]);
										let mut t447: R<1> = t440;
										if any(&t446) {
											let t448 = splat64(a1 as usize as u64);
											let t449 = splat(a0);
											let t450 = splat(4u32);
											let t451 = ie66e47c31f67939d(l, lid0, t446, t448, t449, x67, t450);
											let t452: R<1>;
											let t453 = bits(&t446);
											if t453.count_ones() <= 2 {
												let t454 = core::mem::transmute::<R<2>, [u32; 16]>(t451);
												let mut t455 = [0u32; 8];
												let mut t456 = t453;
												while t456 != 0 {
													let j = t456.trailing_zeros() as usize;
													t456 &= t456 - 1;
													let t457 = i2010b12be95456c5(l, lid0, splat(u32::MAX), x1, ((t454[8 + j] as u64) << 32 | t454[j] as u64) as i64);
													t455[j] = if t457 { u32::MAX } else { 0 };
												}
												t452 = core::mem::transmute::<[u32; 8], R<1>>(t455);
											} else {
												let t458 = splat64(x1 as usize as u64);
												t452 = idc24d06265ef9807(l, lid0, t446, t458, t451);
											}
											let t459: R<1> = R([vmvnq_u32(t452[0])]);
											t447 = R([vbslq_u32(t446[0], t459[0], t447[0])]);
										}
										let t460: R<1> = R([vandq_u32(t434[0], t447[0])]);
										{
											let t461 = x45;
											x45 = R([vsubq_u32(x45[0], t460[0])]);
										}
										let t462: R<1> = R([vandq_u32(t434[0], live[0])]);
										let t463 = idbb6018b887d2e5d(l, lid0, t462, x66.as_mut_ptr() as *const u8, 0u32);
										x67 = R([vbslq_u32(t462[0], t463[0], x67[0])]);
									}
								}
							}
						}
						let t464: R<1> = R([vbicq_u32(vandq_u32(t218[0], live[0]), t146[0])]);
						if any(&t464) {
							let t465 = if744221f5e55cc53(l, lid0, t464, x0, x4, x5);
							let t466 = core::mem::transmute::<R<1>, [u32; 8]>(t464);
							for j in 0..8 { if t466[j] != 0 { core::ptr::copy(((t465.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x68.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							let t467: R<1> = R([vmvnq_u32(x6[0])]);
							let t468: R<1> = R([vandq_u32(t464[0], t467[0])]);
							if any(&t468) {
								x69 = idbb6018b887d2e5d(l, lid0, t468, x68.as_mut_ptr() as *const u8, 0u32);
								let mut t469 = t468;
								loop {
									let t470 = splat(4294967295u32);
									let t471: R<1> = R([vcneq_u32(x69[0], t470[0])]);
									t469 = R([vandq_u32(t469[0], t471[0])]);
									if !any(&t469) { break; }
									let t472 = i28f2cc2fe7408237(l, lid0, t469, x0, x69);
									let t473 = eq64(t472, x29);
									let t474: R<1> = R([vandq_u32(t469[0], t473[0])]);
									let mut t475: R<1> = t473;
									if any(&t474) {
										let t476 = ia88efc4e3f2d8073(l, lid0, t474, x0, x69);
										let t477 = ge64s(t476, splat64(0i64 as u64));
										t475 = R([vbslq_u32(t474[0], t477[0], t475[0])]);
									}
									let t478: R<1> = R([vandq_u32(t469[0], t475[0])]);
									let mut t479: R<1> = t475;
									if any(&t478) {
										let t480 = splat64(a1 as usize as u64);
										let t481 = splat(a0);
										let t482 = splat(4u32);
										let t483 = ie66e47c31f67939d(l, lid0, t478, t480, t481, x69, t482);
										let t484: R<1>;
										let t485 = bits(&t478);
										if t485.count_ones() <= 2 {
											let t486 = core::mem::transmute::<R<2>, [u32; 16]>(t483);
											let mut t487 = [0u32; 8];
											let mut t488 = t485;
											while t488 != 0 {
												let j = t488.trailing_zeros() as usize;
												t488 &= t488 - 1;
												let t489 = i2010b12be95456c5(l, lid0, splat(u32::MAX), x1, ((t486[8 + j] as u64) << 32 | t486[j] as u64) as i64);
												t487[j] = if t489 { u32::MAX } else { 0 };
											}
											t484 = core::mem::transmute::<[u32; 8], R<1>>(t487);
										} else {
											let t490 = splat64(x1 as usize as u64);
											t484 = idc24d06265ef9807(l, lid0, t478, t490, t483);
										}
										let t491: R<1> = R([vmvnq_u32(t484[0])]);
										t479 = R([vbslq_u32(t478[0], t491[0], t479[0])]);
									}
									let t492: R<1> = R([vandq_u32(t469[0], t479[0])]);
									{
										let t493 = x46;
										x46 = R([vsubq_u32(x46[0], t492[0])]);
									}
									let t494: R<1> = R([vandq_u32(t469[0], live[0])]);
									let t495 = idbb6018b887d2e5d(l, lid0, t494, x68.as_mut_ptr() as *const u8, 0u32);
									x69 = R([vbslq_u32(t494[0], t495[0], x69[0])]);
								}
							}
							let t496: R<1>;
							let t497 = bits(&t464);
							if t497.count_ones() <= 2 {
								let t498 = core::mem::transmute::<R<1>, [u32; 8]>(x27);
								let mut t499 = [0u32; 8];
								let mut t500 = t497;
								while t500 != 0 {
									let j = t500.trailing_zeros() as usize;
									t500 &= t500 - 1;
									let t501 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t498[j], 4u32);
									t499[j] = t501;
								}
								t496 = core::mem::transmute::<[u32; 8], R<1>>(t499);
							} else {
								let t502 = splat64(x1 as usize as u64);
								t496 = ie9dee7158312ecf0(l, lid0, t464, t502, x27, 4u32);
							}
							x70 = t496;
							let t503: R<1> = R([vmvnq_u32(x6[0])]);
							let t504 = splat(3u32);
							let t505: R<1> = R([vceqq_u32(x70[0], t504[0])]);
							let t506 = splat(4u32);
							let t507: R<1> = R([vceqq_u32(x70[0], t506[0])]);
							let t508: R<1> = R([vorrq_u32(t505[0], t507[0])]);
							let t509: R<1> = R([vandq_u32(t503[0], t508[0])]);
							let t510: R<1> = R([vandq_u32(t464[0], t509[0])]);
							{
								let t511 = x46;
								x46 = R([vsubq_u32(x46[0], t510[0])]);
							}
							let t512 = splat(12u32);
							let t513: R<1> = R([vaddq_u32(x27[0], t512[0])]);
							let t514 = words1(t513);
							stj_u32(t464, x28, |j| (x1 as *mut u8).add(t514[j] as usize * 1));
							let t515 = splat(16u32);
							let t516: R<1> = R([vaddq_u32(x27[0], t515[0])]);
							let t517 = words1(t516);
							stj_u32(t464, x44, |j| (x1 as *mut u8).add(t517[j] as usize * 1));
							let t518 = splat(20u32);
							let t519: R<1> = R([vaddq_u32(x27[0], t518[0])]);
							let t520 = words1(t519);
							stj_u32(t464, x38, |j| (x1 as *mut u8).add(t520[j] as usize * 1));
							let t521: R<1> = R([vaddq_u32(x27[0], t0[0])]);
							let t522 = words1(t521);
							stj_u32(t464, x45, |j| (x1 as *mut u8).add(t522[j] as usize * 1));
							let t523 = splat(36u32);
							let t524: R<1> = R([vaddq_u32(x27[0], t523[0])]);
							let t525 = words1(t524);
							stj_u32(t464, x46, |j| (x1 as *mut u8).add(t525[j] as usize * 1));
							let t526 = splat(24u32);
							let t527: R<1> = R([vaddq_u32(x27[0], t526[0])]);
							let t528 = words1(t527);
							stj_u64(t464, x43, |j| (x1 as *mut u8).add(t528[j] as usize * 1));
						}
					}
					let t529: R<1> = R([vandq_u32(t143[0], live[0])]);
					let t530 = x26;
					x26 = x26.wrapping_add(1u32);
					t143 = R([vandq_u32(t143[0], live[0])]);
				}
				if any(&live) {
					res = R([vbslq_u32(live[0], t4[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `po_rows`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29ec5280f211c3c4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: u32) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x3, mut x4, mut x5] = [Z1; 3];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(x2);
	let t1 = i8bda7011fb24be45(l, lid0, live, x0, x1b, x1i, t0, &mut x3, &mut x4);
	let t2 = splat(4294967295u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = splat64(0u64);
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], t5[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6: R<1> = R([vcneq_u32(x4[0], t2[0])]);
		let mut t7 = Z1;
		let t8: R<1> = R([vandq_u32(live[0], t6[0])]);
		let t9: R<1> = R([vbicq_u32(live[0], t6[0])]);
		{
			t7 = R([vbslq_u32(t8[0], x4[0], t7[0])]);
		}
		{
			t7 = R([vbslq_u32(t9[0], x3[0], t7[0])]);
		}
		x5 = t7;
		let t10: R<1> = R([vceqq_u32(x5[0], t2[0])]);
		let mut t11 = Z2;
		let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
		let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
		{
			let t14 = splat64(0u64);
			t11 = R(core::array::from_fn(|r| vbslq_u32(t12[0], t14[r], t11[r])));
		}
		if any(&t13) {
			let t15: R<2>;
			let t16 = bits(&t13);
			if t16.count_ones() <= 2 {
				let t17 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t18 = [0u32; 16];
				let mut t19 = t16;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = i9b8d4633cf82c54d(l, lid0, splat(u32::MAX), a0, t17[j], 0u64, 0u32);
					t18[j] = vgetq_lane_u32::<0>(t20[0]);
					t18[8 + j] = vgetq_lane_u32::<0>(t20[1]);
				}
				t15 = core::mem::transmute::<[u32; 16], R<2>>(t18);
			} else {
				let t21 = splat64(0u64);
				let t22 = Z1;
				t15 = i3cb689788e56046e(l, lid0, t13, a0, x5, t21, t22);
			}
			t11 = R(core::array::from_fn(|r| vbslq_u32(t13[0], t15[r], t11[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t11[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `merge_count_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i29f883b640016010(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_12: u32 = 0;
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_44);
	x7_12 = (t2.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x7_12;
	return res;
}

/// `delta_batch_in_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a21cc93444b1078(l: &Launch, lid0: u32, x0: *const u8, arg1: *const u8, arg2: *const u8) {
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
			x4 = (arg2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
			if x4 {
				(arg2.wrapping_add((8u32.wrapping_add((x0.wrapping_add(8usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
			} else {
				(arg2.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((arg2.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
			}
			x5 = 0u32;
			loop {
				if !(x5 < (x0 as *const u32).read_unaligned()) { break; }
				x6 = arg1.wrapping_add((x5.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				if x4 {
					(x6.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
				}
				x7 = 0u32;
				loop {
					if !(x7 < (x0.wrapping_add(4usize) as *const u32).read_unaligned()) { break; }
					x8 = (arg2.wrapping_add(((x0.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_add(x5.wrapping_mul((x0.wrapping_add(4usize) as *const u32).read_unaligned())).wrapping_add(x7) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					if ((x8) != (4294967295u32)) {
						(x6.wrapping_add((60u32.wrapping_add(x7) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((arg2.wrapping_add((72u32.wrapping_add(x8) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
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

/// `po_bound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2a3e1b41756e1d31(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x6, mut x10] = [Z1; 3];
	let [mut x7, mut x11] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t1, 128);
	let t3 = Z1;
	let t4: R<1> = R([vcneq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = ix_on(t5, t0);
		let t7 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t6, 128);
		let t8 = ix_on(t5, t0);
		let t9 = ld_u64(x1b.wrapping_add(32u64 as usize) as *const u8, t8, 128);
		let t10 = splat64(((-1i32) as i64) as u64);
		let t11 = splat64(((-1i32) as i64) as u64);
		x4 = ie8e949bf2fc88d66(l, lid0, t5, x0, t7, t9, t10, t11);
		x5 = 0u32;
		let mut t12 = t5;
		loop {
			let t13 = splat(x5);
			let t14: R<1> = R([vcltq_u32(t13[0], x4[0])]);
			t12 = R([vandq_u32(t12[0], t14[0])]);
			if !any(&t12) { break; }
			let t15 = ix_on(t12, t0);
			let t16 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t15, 128);
			let t17 = ix_on(t12, t0);
			let t18 = ld_u64(x1b.wrapping_add(32u64 as usize) as *const u8, t17, 128);
			let t19 = splat64(((-1i32) as i64) as u64);
			let t20 = splat64(((-1i32) as i64) as u64);
			let t21 = splat64((x5 as i64) as u64);
			x6 = i8879e90130c64060(l, lid0, t12, x0, t16, t18, t19, t20, t21);
			let t22 = splat(4294967295u32);
			let t23: R<1> = R([vcneq_u32(x6[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(t12[0], t23[0])]);
			let mut t25: R<1> = t23;
			if any(&t24) {
				let t26 = ix_on(t24, t0);
				let t27 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t26, 128);
				let t28 = cat_w(lo(x6), Z1);
				let t29 = i3fa33d6c9ecdfd8b(l, lid0, t24, x0, t27, t28, &mut x7);
				let t30 = splat(1u32);
				let t31: R<1> = R([vceqq_u32(t29[0], t30[0])]);
				t25 = R([vbslq_u32(t24[0], t31[0], t25[0])]);
			}
			let t32 = eq64(x7, x2);
			let t33: R<1> = R([vandq_u32(t25[0], t32[0])]);
			let t34: R<1> = R([vandq_u32(t12[0], t33[0])]);
			{
				let t35 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t34[0], t35[0], res[0])]);
				live = R([vbicq_u32(live[0], t34[0])]);
			}
			let t36: R<1> = R([vandq_u32(t12[0], live[0])]);
			let t37 = x5;
			x5 = x5.wrapping_add(1u32);
			t12 = R([vandq_u32(t12[0], live[0])]);
		}
	}
	if any(&live) {
		x8 = 0u32;
		let mut t38 = live;
		loop {
			let t39 = ix_on(t38, t0);
			let t40 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t39, 128);
			let t41 = splat(x8);
			let t42: R<1> = R([vcltq_u32(t41[0], t40[0])]);
			t38 = R([vandq_u32(t38[0], t42[0])]);
			if !any(&t38) { break; }
			let mut t43 = Z1;
			let t44 = shr64(x3, (x8 as u64) as u32);
			let t45 = splat(1u32);
			let t46: R<1> = R([vandq_u32(t44[0], t45[0])]);
			let t47 = eq64(cat_w(t46, Z1), splat64(0u64));
			let t48: R<1> = R([vandq_u32(t38[0], t47[0])]);
			if any(&t48) {
				t43 = R([vorrq_u32(t43[0], t48[0])]);
			}
			let t49: R<1> = R([vbicq_u32(vandq_u32(t38[0], live[0]), t43[0])]);
			if any(&t49) {
				x9 = 0u32;
				let t50 = splat(x8);
				x10 = i7b01f2ac2bfbaf36(l, lid0, t49, x0, x1b, x1i, t50);
				let mut t51 = t49;
				loop {
					let t52 = splat(x9);
					let t53: R<1> = R([vcltq_u32(t52[0], x10[0])]);
					t51 = R([vandq_u32(t51[0], t53[0])]);
					if !any(&t51) { break; }
					let t54 = splat(x8);
					let t55 = icb81af459328f6f0(l, lid0, t51, x0, x1b, x1i, t54, x9, &mut x11);
					let t56: R<1> = R([vceqq_u32(t55[0], t45[0])]);
					let t57 = eq64(x11, x2);
					let t58: R<1> = R([vandq_u32(t56[0], t57[0])]);
					let t59: R<1> = R([vandq_u32(t51[0], t58[0])]);
					{
						let t60 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t59[0], t60[0], res[0])]);
						live = R([vbicq_u32(live[0], t59[0])]);
					}
					let t61: R<1> = R([vandq_u32(t51[0], live[0])]);
					let t62 = x9;
					x9 = x9.wrapping_add(1u32);
					t51 = R([vandq_u32(t51[0], live[0])]);
				}
			}
			let t63: R<1> = R([vandq_u32(t38[0], live[0])]);
			let t64 = x8;
			x8 = x8.wrapping_add(1u32);
			t38 = R([vandq_u32(t38[0], live[0])]);
		}
		if any(&live) {
			let t65 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t65[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `probe_open`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ad2d2cc4c6b9700(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x9: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x5, mut x10, mut x12, mut x13, mut x14, mut x19, mut x20, mut x21, mut x8_0, mut x8_4] = [Z1; 10];
	let [mut x7, mut x11, mut x16, mut x18] = [Z2; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iccf92246b536d40a(l, lid0, live, (x0 as *const *const u8).read_unaligned(), x1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), x0.wrapping_add(16usize) as *mut u8, 80); }
	(x0.wrapping_add(144usize) as *mut u32).write_unaligned(x1);
	(x0.wrapping_add(148usize) as *mut u32).write_unaligned((t0.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned());
	(x0.wrapping_add(160usize) as *mut u32).write_unaligned((t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	(x0.wrapping_add(164usize) as *mut u32).write_unaligned((t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned());
	(x0.wrapping_add(152usize) as *mut u32).write_unaligned(2u32);
	let mut t1: bool = (t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned() == (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned();
	if !t1 {
		let mut t2: bool = (x0.wrapping_add(136usize) as *const u32).read_unaligned() == 0u32;
		if t2 {
			t2 = (x0.wrapping_add(184usize) as *const u32).read_unaligned() == 4294967295u32;
		}
		t1 = t2;
	}
	if t1 {
		return;
	}
	if (t0.as_ptr().wrapping_add(64usize) as *const bool).read_unaligned() {
		if (((x0.wrapping_add(136usize) as *const u32).read_unaligned()) == (0u32)) {
			return;
		}
		let t3 = ia5c16cbc3ac1a6ed(l, lid0, live, x0, 0u32);
		let t4: u64;
		if ((t3) < (16u32)) {
			let t5 = ia5c16cbc3ac1a6ed(l, lid0, live, x0, 0u32);
			t4 = ((t0.as_ptr() as *const *const u8).read_unaligned().wrapping_add((648u32.wrapping_add(8u32.wrapping_mul(t5)) as u64) as usize) as *const u64).read_unaligned();
		} else {
			t4 = 0u64;
		}
		x3 = t4;
		if ((x3) == (0u64)) {
			return;
		}
		x4 = ((t0.as_ptr() as *const *const u8).read_unaligned().wrapping_add(632usize) as *const u32).read_unaligned();
		(x0.wrapping_add(152usize) as *mut u32).write_unaligned(3u32);
		let t6 = i76770aa9d4fe605b(l, lid0, live, x3, x4);
		(x0.wrapping_add(176usize) as *mut u64).write_unaligned(t6);
		let t7 = ibbf8b7bab701af3c(l, lid0, live, x0, 0u32);
		let t8 = i87318ad3e22927be(l, lid0, live, t7, x4);
		(x0.wrapping_add(160usize) as *mut u32).write_unaligned(((t0.as_ptr() as *const *const u8).read_unaligned().wrapping_add(x3.wrapping_add(4u32.wrapping_mul(t8) as u64) as usize) as *const u32).read_unaligned());
		(x0.wrapping_add(164usize) as *mut u32).write_unaligned(0u32);
		return;
	}
	let mut t9: bool = (x0.wrapping_add(136usize) as *const u32).read_unaligned() != 0u32;
	if t9 {
		let t10 = i97abe7a30354f859(l, lid0, live, x0, x1);
		t9 = !t10;
	}
	if t9 {
		(x0.wrapping_add(164usize) as *mut u32).write_unaligned((x0.wrapping_add(160usize) as *const u32).read_unaligned());
		return;
	}
	let t11 = if8032f9e9feb221d(l, lid0, live, x0, t0.as_ptr());
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	{
		live = R([vbicq_u32(live[0], t12[0])]);
	}
	if any(&live) {
		if (((x0.wrapping_add(136usize) as *const u32).read_unaligned()) == (0u32)) {
			return;
		}
		let t13 = Z1;
		x5 = t13;
		let mut t14 = live;
		loop {
			let t15 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
			let t16: R<1> = R([vcltq_u32(x5[0], t15[0])]);
			let t17 = splat((t0.as_ptr().wrapping_add(56usize) as *const u32).read_unaligned());
			let t18: R<1> = R([vcltq_u32(x5[0], t17[0])]);
			let t19: R<1> = R([vandq_u32(t16[0], t18[0])]);
			let t20: R<1> = R([vandq_u32(t14[0], t19[0])]);
			let mut t21: R<1> = t19;
			if any(&t20) {
				let t22 = ix_on(t20, x5);
				let t23 = ld_u8((t0.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned() as *const u8, t22, 1);
				let t24: R<1>;
				let t25 = bits(&t20);
				if t25.count_ones() <= 2 {
					let t26 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut t27 = [0u32; 8];
					let mut t28 = t25;
					while t28 != 0 {
						let j = t28.trailing_zeros() as usize;
						t28 &= t28 - 1;
						let t29 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, t26[j]);
						t27[j] = t29;
					}
					t24 = core::mem::transmute::<[u32; 8], R<1>>(t27);
				} else {
					let t30 = splat64(x0 as usize as u64);
					t24 = i046cb95311d890c8(l, lid0, t20, t30, x5);
				}
				let t31: R<1> = R([vceqq_u32(t23[0], t24[0])]);
				t21 = R([vbslq_u32(t20[0], t31[0], t21[0])]);
			}
			t14 = R([vandq_u32(t14[0], t21[0])]);
			if !any(&t14) { break; }
			let t32 = x5;
			x5 = R([vsubq_u32(x5[0], t14[0])]);
		}
		x6 = 0u32;
		let mut t33 = live;
		loop {
			let mut t34 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
			if (((x6) < (2u32))) {
				let t35 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
				t34 = R([vcltq_u32(x5[0], t35[0])]);
			}
			t33 = R([vandq_u32(t33[0], t34[0])]);
			if !any(&t33) { break; }
			let mut t36 = Z1;
			let mut t37: bool = x6 == 1u32;
			if t37 {
				t37 = (x0.wrapping_add(136usize) as *const u32).read_unaligned() == 1u32;
			}
			let mut t38: bool = t37;
			if t38 {
				t38 = (t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() != (0u64 as u64 as usize as *const u8);
			}
			let mut t39: bool = t38;
			if t39 {
				t39 = (t0.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned() != 2u32;
			}
			if t39 {
				let t40: R<1>;
				let t41 = bits(&t33);
				if t41.count_ones() <= 2 {
					let mut t42 = [0u32; 8];
					let mut t43 = t41;
					while t43 != 0 {
						let j = t43.trailing_zeros() as usize;
						t43 &= t43 - 1;
						let t44 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, 0u32);
						t42[j] = t44;
					}
					t40 = core::mem::transmute::<[u32; 8], R<1>>(t42);
				} else {
					let t45 = ia5c16cbc3ac1a6ed(l, lid0, t33, x0, 0u32);
					t40 = splat(t45);
				}
				let t46: R<2>;
				let t47 = bits(&t33);
				if t47.count_ones() <= 2 {
					let t48 = core::mem::transmute::<R<1>, [u32; 8]>(t40);
					let mut t49 = [0u32; 16];
					let mut t50 = t47;
					while t50 != 0 {
						let j = t50.trailing_zeros() as usize;
						t50 &= t50 - 1;
						let t51 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), (t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned(), t48[j]);
						let t52: u64 = t51 as usize as u64;
						t49[j] = t52 as u32;
						t49[8 + j] = (t52 >> 32) as u32;
					}
					t46 = core::mem::transmute::<[u32; 16], R<2>>(t49);
				} else {
					let t53 = splat64((t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() as usize as u64);
					t46 = i041a820f3f3153ad(l, lid0, t33, t53, t40);
				}
				x7 = t46;
				let t54 = addrs_w(x7, t33);
				let t55 = ne64(x7, splat64(0u64));
				let t56: R<1> = R([vandq_u32(t33[0], t55[0])]);
				if any(&t56) {
					let t57: R<2>;
					let t58 = bits(&t56);
					if t58.count_ones() <= 2 {
						let mut t59 = [0u32; 16];
						let mut t60 = t58;
						while t60 != 0 {
							let j = t60.trailing_zeros() as usize;
							t60 &= t60 - 1;
							let t61 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), x0, 0u32);
							let t62: u64 = t61 as u64;
							t59[j] = t62 as u32;
							t59[8 + j] = (t62 >> 32) as u32;
						}
						t57 = core::mem::transmute::<[u32; 16], R<2>>(t59);
					} else {
						let t63 = ibbf8b7bab701af3c(l, lid0, t56, x0, 0u32);
						t57 = splat64(t63 as u64);
					}
					let t64 = i76916c19f6a6947e(l, lid0, t56, x7, t57);
					let t65 = iota(0u32);
					let t66 = ix_on(t56, t65);
					let t67 = ld_u32((t64.as_ptr() as *const u8) as *const u8, t66, 8);
					x8_0 = R([vbslq_u32(t56[0], t67[0], x8_0[0])]);
					let t68 = ix_on(t56, t65);
					let t69 = ld_u32((t64.as_ptr() as *const u8).wrapping_add(4) as *const u8, t68, 8);
					x8_4 = R([vbslq_u32(t56[0], t69[0], x8_4[0])]);
					if any(&t56) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(5u32); }
					let t70 = x7 + splat64(136u64);
					let t71: [usize; 8] = core::array::from_fn(|j| t54[j].wrapping_add(136u64 as u64 as usize));
					let t72 = t70 - splat64(((t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() as usize as i64) as u64);
					let t73: u64 = 1i64 as u64;
					let t74 = splat(t73 as u32);
					let t75 = splat((t73 >> 32) as u32);
					let (mut t76xl, mut t76xh, mut t76yl, mut t76yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
					vst1q_u32(t76xl.as_mut_ptr().add(0), t72[0]); vst1q_u32(t76xh.as_mut_ptr().add(0), t72[1]); vst1q_u32(t76yl.as_mut_ptr().add(0), t74[0]); vst1q_u32(t76yh.as_mut_ptr().add(0), t75[0]);
					for j in 0..8 { let q = (((t76xh[j] as u64) << 32 | t76xl[j] as u64) as i64).checked_div(((t76yh[j] as u64) << 32 | t76yl[j] as u64) as i64).unwrap_or(0) as u64; t76xl[j] = q as u32; t76xh[j] = (q >> 32) as u32; }
					let t77: R<1> = R([vld1q_u32(t76xl.as_ptr().add(0))]);
					let t78: R<1> = R([vld1q_u32(t76xh.as_ptr().add(0))]);
					let t79 = cat_w(t77, t78);
					let t80: R<1> = R([t79[0]]);
					let t81 = bits(&t56);
					if t81 != 0 {
					    let j = 31 - t81.leading_zeros() as usize;
					    (x0.wrapping_add(172usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t80)[j]);
					}
					let t82 = bits(&t56);
					if t82 != 0 {
					    let j = 31 - t82.leading_zeros() as usize;
					    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x8_0)[j]);
					}
					let t83 = bits(&t56);
					if t83 != 0 {
					    let j = 31 - t83.leading_zeros() as usize;
					    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x8_4)[j]);
					}
					live = R([vbicq_u32(live[0], t56[0])]);
				}
			}
			let t84: R<1> = R([vbicq_u32(vandq_u32(t33[0], live[0]), t36[0])]);
			if any(&t84) {
				x9 = 0u32;
				let t85: R<1>;
				let t86 = bits(&t84);
				if t86.count_ones() <= 2 {
					let mut t87 = [0u32; 8];
					let mut t88 = t86;
					while t88 != 0 {
						let j = t88.trailing_zeros() as usize;
						t88 &= t88 - 1;
						let t89 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t0.as_ptr());
						t87[j] = t89;
					}
					t85 = core::mem::transmute::<[u32; 8], R<1>>(t87);
				} else {
					let t90 = id58af15ebada9a13(l, lid0, t84, t0.as_ptr());
					t85 = splat(t90);
				}
				x10 = t85;
				let mut t91 = t84;
				loop {
					let t92 = splat(x9);
					let t93: R<1> = R([vcltq_u32(t92[0], x10[0])]);
					t91 = R([vandq_u32(t91[0], t93[0])]);
					if !any(&t91) { break; }
					let mut t94 = Z1;
					let t95: R<2>;
					let t96 = bits(&t91);
					if t96.count_ones() <= 2 {
						let mut t97 = [0u32; 16];
						let mut t98 = t96;
						while t98 != 0 {
							let j = t98.trailing_zeros() as usize;
							t98 &= t98 - 1;
							let t99 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t0.as_ptr(), x9);
							let t100: u64 = t99 as usize as u64;
							t97[j] = t100 as u32;
							t97[8 + j] = (t100 >> 32) as u32;
						}
						t95 = core::mem::transmute::<[u32; 16], R<2>>(t97);
					} else {
						let t101 = i2c591d154bbbacce(l, lid0, t91, t0.as_ptr(), x9);
						t95 = splat64(t101 as usize as u64);
					}
					x11 = t95;
					let t102 = addrs_w(x11, t91);
					let t103 = x11 + splat64(0u64);
					let t104: [usize; 8] = core::array::from_fn(|j| t102[j].wrapping_add(0u64 as u64 as usize));
					x12 = ldj_u32(|j| (t104[j] as *const u8) as *const u8);
					let t105 = x11 + splat64(4u64);
					let t106: [usize; 8] = core::array::from_fn(|j| t102[j].wrapping_add(4u64 as u64 as usize));
					x13 = ldj_u32(|j| (t106[j] as *const u8) as *const u8);
					let t107: R<1>;
					if ((x6) == (0u32)) {
						let t108 = splat(2u32);
						let t109: R<1> = R([vceqq_u32(x13[0], t108[0])]);
						let t110 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
						let t111: R<1> = R([vcgeq_u32(x12[0], t110[0])]);
						let t112: R<1> = R([vandq_u32(t109[0], t111[0])]);
						t107 = R([vshrq_n_u32::<31>(t112[0])]);
					} else {
						let t113: R<1> = R([vceqq_u32(x13[0], t13[0])]);
						let t114 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
						let t115: R<1> = R([vceqq_u32(x12[0], t114[0])]);
						let t116: R<1> = R([vandq_u32(t113[0], t115[0])]);
						t107 = R([vshrq_n_u32::<31>(t116[0])]);
					}
					x14 = R([vtstq_u32(t107[0], t107[0])]);
					x15 = 0u32;
					let mut t117 = t91;
					loop {
						let t118: R<1> = R([vandq_u32(vdupq_n_u32(if x15 < (x0.wrapping_add(136usize) as *const u32).read_unaligned() { u32::MAX } else { 0 }), x14[0])]);
						t117 = R([vandq_u32(t117[0], t118[0])]);
						if !any(&t117) { break; }
						let t119: R<1>;
						let t120 = bits(&t117);
						if t120.count_ones() <= 2 {
							let t121 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
							let mut t122 = [0u32; 8];
							let mut t123 = t120;
							while t123 != 0 {
								let j = t123.trailing_zeros() as usize;
								t123 &= t123 - 1;
								let t124 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t121[8 + j] as u64) << 32 | t121[j] as u64) as usize as *const u8, x15);
								t122[j] = t124;
							}
							t119 = core::mem::transmute::<[u32; 8], R<1>>(t122);
						} else {
							let t125 = splat(x15);
							t119 = i71630803d8011a34(l, lid0, t117, x11, t125);
						}
						let t126: R<1>;
						let t127 = bits(&t117);
						if t127.count_ones() <= 2 {
							let mut t128 = [0u32; 8];
							let mut t129 = t127;
							while t129 != 0 {
								let j = t129.trailing_zeros() as usize;
								t129 &= t129 - 1;
								let t130 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, x15);
								t128[j] = t130;
							}
							t126 = core::mem::transmute::<[u32; 8], R<1>>(t128);
						} else {
							let t131 = ia5c16cbc3ac1a6ed(l, lid0, t117, x0, x15);
							t126 = splat(t131);
						}
						let t132: R<1> = R([vceqq_u32(t119[0], t126[0])]);
						x14 = R([vbslq_u32(t117[0], t132[0], x14[0])]);
						let t133: R<1> = R([vandq_u32(t117[0], live[0])]);
						let t134 = x15;
						x15 = x15.wrapping_add(1u32);
					}
					let t135: R<1> = R([vmvnq_u32(x14[0])]);
					let t136: R<1> = R([vandq_u32(t91[0], t135[0])]);
					if any(&t136) {
						t94 = R([vorrq_u32(t94[0], t136[0])]);
					}
					let t137: R<1> = R([vbicq_u32(vandq_u32(t91[0], live[0]), t94[0])]);
					if any(&t137) {
						if ((x6) == (0u32)) {
							if any(&t137) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(4u32); }
							let t138 = splat64(x0 as usize as u64);
							iaa884c4a758c8f56(l, lid0, t137, t138, x11);
							live = R([vbicq_u32(live[0], t137[0])]);
						}
						let t139: R<1> = R([vbicq_u32(vandq_u32(t137[0], live[0]), t94[0])]);
						if any(&t139) {
							x16 = splat64(2611923443488327891u64);
							x17 = 0u32;
							loop {
								if !(x17 < (x0.wrapping_add(136usize) as *const u32).read_unaligned()) { break; }
								let t140: R<2>;
								let t141 = bits(&t139);
								if t141.count_ones() <= 2 {
									let mut t142 = [0u32; 16];
									let mut t143 = t141;
									while t143 != 0 {
										let j = t143.trailing_zeros() as usize;
										t143 &= t143 - 1;
										let t144 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), x0, x17);
										let t145: u64 = t144 as u64;
										t142[j] = t145 as u32;
										t142[8 + j] = (t145 >> 32) as u32;
									}
									t140 = core::mem::transmute::<[u32; 16], R<2>>(t142);
								} else {
									let t146 = ibbf8b7bab701af3c(l, lid0, t139, x0, x17);
									t140 = splat64(t146 as u64);
								}
								let t147: R<2>;
								let t148 = bits(&t139);
								if t148.count_ones() <= 2 {
									let t149 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
									let t150 = core::mem::transmute::<R<2>, [u32; 16]>(t140);
									let mut t151 = [0u32; 16];
									let mut t152 = t148;
									while t152 != 0 {
										let j = t152.trailing_zeros() as usize;
										t152 &= t152 - 1;
										let t153 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), (t0.as_ptr() as *const *const u8).read_unaligned(), 0u32, (t149[8 + j] as u64) << 32 | t149[j] as u64, (t150[8 + j] as u64) << 32 | t150[j] as u64);
										let t154: u64 = t153;
										t151[j] = t154 as u32;
										t151[8 + j] = (t154 >> 32) as u32;
									}
									t147 = core::mem::transmute::<[u32; 16], R<2>>(t151);
								} else {
									let t155 = splat64((t0.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
									t147 = i9746db4fcee249a6(l, lid0, t139, t155, 0u32, x16, t140);
								}
								x16 = t147;
								let t156 = x17;
								x17 = x17.wrapping_add(1u32);
							}
							let t157: R<2>;
							let t158 = bits(&t139);
							if t158.count_ones() <= 2 {
								let t159 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
								let mut t160 = [0u32; 16];
								let mut t161 = t158;
								while t161 != 0 {
									let j = t161.trailing_zeros() as usize;
									t161 &= t161 - 1;
									let t162 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), (t0.as_ptr() as *const *const u8).read_unaligned(), 0u32, x9, (t159[8 + j] as u64) << 32 | t159[j] as u64);
									let t163: u64 = t162;
									t160[j] = t163 as u32;
									t160[8 + j] = (t163 >> 32) as u32;
								}
								t157 = core::mem::transmute::<[u32; 16], R<2>>(t160);
							} else {
								let t164 = splat64((t0.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
								t157 = ic27d7adb93d375ca(l, lid0, t139, t164, 0u32, x9, x16);
							}
							x18 = t157;
							if any(&t139) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(1u32); }
							if any(&t139) { (x0.wrapping_add(156usize) as *mut u32).write_unaligned(x9); }
							let t165 = shr64(x18, 32u64 as u32);
							let t166: R<1> = R([t165[0]]);
							let t167 = bits(&t139);
							if t167 != 0 {
							    let j = 31 - t167.leading_zeros() as usize;
							    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t166)[j]);
							}
							let t168: R<1> = R([x18[0]]);
							let t169 = splat((x0.wrapping_add(160usize) as *const u32).read_unaligned());
							let t170: R<1> = R([vaddq_u32(t169[0], t168[0])]);
							let t171 = bits(&t139);
							if t171 != 0 {
							    let j = 31 - t171.leading_zeros() as usize;
							    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t170)[j]);
							}
							live = R([vbicq_u32(live[0], t139[0])]);
						}
					}
					let t172: R<1> = R([vandq_u32(t91[0], live[0])]);
					let t173 = x9;
					x9 = x9.wrapping_add(1u32);
					t91 = R([vandq_u32(t91[0], live[0])]);
				}
			}
			let t174: R<1> = R([vandq_u32(t33[0], live[0])]);
			let t175 = x6;
			x6 = x6.wrapping_add(1u32);
			t33 = R([vandq_u32(t33[0], live[0])]);
		}
		if any(&live) {
			let t176: R<1> = R([vceqq_u32(x5[0], t13[0])]);
			let t177: R<1> = R([vandq_u32(live[0], t176[0])]);
			{
				live = R([vbicq_u32(live[0], t177[0])]);
			}
			if any(&live) {
				x19 = splat((t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
				x20 = splat((t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned());
				let mut t178 = live;
				loop {
					let t179: R<1> = R([vcltq_u32(x19[0], x20[0])]);
					t178 = R([vandq_u32(t178[0], t179[0])]);
					if !any(&t178) { break; }
					let t180: R<1> = R([vaddq_u32(x19[0], x20[0])]);
					x21 = R([vshlq_u32(t180[0], vdupq_n_s32(-1))]);
					let t181 = splat64(x0 as usize as u64);
					let t182 = icf35e8c172a72a50(l, lid0, t178, t181, t0.as_ptr(), x21, x5);
					let t183 = splat(0i32 as u32);
					let t184: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t182[0]), vreinterpretq_s32_u32(t183[0]))]);
					let t185: R<1> = R([vandq_u32(t178[0], t184[0])]);
					{
						let t186 = splat(1u32);
						let t187: R<1> = R([vaddq_u32(x21[0], t186[0])]);
						x19 = R([vbslq_u32(t185[0], t187[0], x19[0])]);
					}
					let t188: R<1> = R([vbicq_u32(t178[0], t184[0])]);
					{
						x20 = R([vbslq_u32(t188[0], x21[0], x20[0])]);
					}
				}
				(x0.wrapping_add(152usize) as *mut u32).write_unaligned(0u32);
				let t189 = bits(&live);
				if t189 != 0 {
				    let j = 31 - t189.leading_zeros() as usize;
				    (x0.wrapping_add(168usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x5)[j]);
				}
				let t190 = bits(&live);
				if t190 != 0 {
				    let j = 31 - t190.leading_zeros() as usize;
				    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x19)[j]);
				}
			}
		}
	}
}

/// `ch_maps_in`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ade6d11fee12c5d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = x1.wrapping_add(48u32);
	x3 = 0u32;
	x4 = 0u32;
	x5 = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	loop {
		if !(x4 < x5) { break; }
		if (((x0.wrapping_add(((x2) as u64) as usize) as *const u32).read_unaligned()) == (9u32)) {
			let t0 = x3;
			x3 = x3.wrapping_add(1u32);
		}
		x2 = x2.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x2.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = x3;
	return res;
}

/// `runs_first`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2af5ae17bf97d19d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i57147dbb4485bbdb(l, lid0, live, x0);
	let t1 = i115fef5e94801565(l, lid0, live, x0, x1);
	let t2: R<1> = R([vshlq_n_u32::<2>(t1[0])]);
	let t3: R<1> = R([vshrq_n_u32::<30>(t1[0])]);
	let t4 = cat_w(t2, t3);
	let t5 = t0 + t4;
	let t6 = i37864869d0862691(l, lid0, live, t5);
	let t7 = splat(1u32);
	let t8: R<1> = R([vaddq_u32(x1[0], t7[0])]);
	res = R([vceqq_u32(t6[0], t8[0])]);
	return res;
}

/// `probe_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b3b70dd274c23c8(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let [mut x1, mut x2, mut x3] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let mut t2 = Z1;
		let mut t3 = t0;
		loop {
			let t4 = iota(x0i);
			let t5 = ix_on(t3, t4);
			let t6 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t5, 208);
			let t7 = splat(3u32);
			let t8: R<1> = R([vceqq_u32(t6[0], t7[0])]);
			let t9 = ix_on(t3, t4);
			let t10 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t9, 208);
			let t11 = Z1;
			let t12: R<1> = R([vcneq_u32(t10[0], t11[0])]);
			let t13: R<1> = R([vandq_u32(t8[0], t12[0])]);
			t3 = R([vandq_u32(t3[0], t13[0])]);
			if !any(&t3) { break; }
			let mut t14 = Z1;
			let t15 = ix_on(t3, t4);
			let t16 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t15, 208);
			let t17 = splat(1u32);
			x1 = R([vsubq_u32(t16[0], t17[0])]);
			let t18 = ix_on(t3, t4);
			let t19 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t18, 208);
			x2 = R([vaddq_u32(t19[0], x1[0])]);
			let t20 = ix_on(t3, t4);
			let t21 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 208);
			let t22 = ix_on(t3, t4);
			let t23 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t22, 208);
			let t24 = splat(4u32);
			let t25: R<1> = R([vmulq_u32(t24[0], x1[0])]);
			let t26: R<1> = R([t25[0]]);
			let t27 = t23 + cat_w(t26, Z1);
			let t28 = t21 + t27;
			let t29 = lda_u32(t28, t3);
			let t30 = words1(t4);
			stj_u32(t3, t29, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t30[j] as usize * 208));
			let t31 = ix_on(t3, t4);
			let t32 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t31, 208);
			let t33: R<1> = R([vmulq_u32(t4[0], vdupq_n_u32(208))]);
			let t34: R<1> = R([vmulhiq_u32(t4[0], vdupq_n_u32(208))]);
			let t35 = cat_w(lo(t33), lo(t34));
			let t36 = splat64(x0b as usize as u64) + t35;
			let t37 = cat_w(lo(t36), hi(t36));
			let t38 = i42628a4df2f535b5(l, lid0, t3, t37, x0b.wrapping_add(16u64 as usize), x0i, x2, t32);
			let t39 = splat(0i32 as u32);
			let t40: R<1> = R([vcneq_u32(t38[0], t39[0])]);
			let t41: R<1> = R([vbicq_u32(t3[0], t40[0])]);
			let mut t42: R<1> = t40;
			if any(&t41) {
				let t43: R<1> = R([vmulq_u32(t4[0], vdupq_n_u32(208))]);
				let t44: R<1> = R([vmulhiq_u32(t4[0], vdupq_n_u32(208))]);
				let t45 = cat_w(lo(t43), lo(t44));
				let t46 = splat64(x0b as usize as u64) + t45;
				let t47 = cat_w(lo(t46), hi(t46));
				let t48 = iaa98174e930209b7(l, lid0, t41, t47, x0b.wrapping_add(16u64 as usize), x0i, x2);
				t42 = R([vbslq_u32(t41[0], t48[0], t42[0])]);
			}
			let t49: R<1> = R([vandq_u32(t3[0], t42[0])]);
			if any(&t49) {
				t14 = R([vorrq_u32(t14[0], t49[0])]);
			}
			let t50: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t14[0])]);
			if any(&t50) {
				let t51 = ix_on(t50, t4);
				let t52 = ld_u64(x0b as *const u8, t51, 208);
				let t53 = ix_on(t50, t4);
				let t54 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t53, 208);
				let t55 = ix_on(t50, t4);
				let t56 = ld_u32(x0b.wrapping_add(144u64 as usize) as *const u8, t55, 208);
				let t57 = i578af9ccf29b120d(l, lid0, t50, t52, t54, t56, x0b.wrapping_add(16u64 as usize), x0i, x2);
				let t58: R<1> = R([vandq_u32(t50[0], t57[0])]);
				if any(&t58) {
					let t59 = ix_on(t58, t4);
					let t60 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t59, 208);
					i7055dc65d8783df3(l, lid0, t58, t60, 1u32);
					res = R([vbslq_u32(t58[0], x2[0], res[0])]);
					live = R([vbicq_u32(live[0], t58[0])]);
				}
				let t61: R<1> = R([vbicq_u32(vandq_u32(t50[0], live[0]), t14[0])]);
				if any(&t61) {
					let t62 = ix_on(t61, t4);
					let t63 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t62, 208);
					i9205b4ae84eeac09(l, lid0, t61, t63, 1u32);
				}
			}
			t3 = R([vandq_u32(t3[0], live[0])]);
		}
		let t64: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t2[0])]);
		if any(&t64) {
			let mut t65 = t64;
			loop {
				let t66 = iota(x0i);
				let t67 = ix_on(t65, t66);
				let t68 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t67, 208);
				let t69 = ix_on(t65, t66);
				let t70 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t69, 208);
				let t71: R<1> = R([vcltq_u32(t68[0], t70[0])]);
				t65 = R([vandq_u32(t65[0], t71[0])]);
				if !any(&t65) { break; }
				let mut t72 = Z1;
				let t73 = ix_on(t65, t66);
				let t74 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t73, 208);
				let t75 = splat(1u32);
				let t76: R<1> = R([vceqq_u32(t74[0], t75[0])]);
				let mut t77 = Z1;
				let t78: R<1> = R([vandq_u32(t65[0], t76[0])]);
				let t79: R<1> = R([vbicq_u32(t65[0], t76[0])]);
				if any(&t78) {
					let t80 = ix_on(t78, t66);
					let t81 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t80, 208);
					let t82 = ix_on(t78, t66);
					let t83 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t82, 208);
					let t84 = ix_on(t78, t66);
					let t85 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t84, 208);
					let t86: R<1>;
					let t87 = bits(&t78);
					if t87.count_ones() <= 2 {
						let t88 = core::mem::transmute::<R<2>, [u32; 16]>(t81);
						let t89 = core::mem::transmute::<R<1>, [u32; 8]>(t83);
						let t90 = core::mem::transmute::<R<1>, [u32; 8]>(t85);
						let mut t91 = [0u32; 8];
						let mut t92 = t87;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = i865fa900732b7e2f(l, lid0, splat(u32::MAX), ((t88[8 + j] as u64) << 32 | t88[j] as u64) as usize as *const u8, 0u32, t89[j], t90[j]);
							t91[j] = t93;
						}
						t86 = core::mem::transmute::<[u32; 8], R<1>>(t91);
					} else {
						t86 = ibaa008ab1e0cd56f(l, lid0, t78, t81, 0u32, t83, t85);
					}
					t77 = R([vbslq_u32(t78[0], t86[0], t77[0])]);
				}
				if any(&t79) {
					let t94 = ix_on(t79, t66);
					let t95 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t94, 208);
					let t96 = splat(4u32);
					let t97: R<1> = R([vceqq_u32(t95[0], t96[0])]);
					let mut t98 = Z1;
					let t99: R<1> = R([vandq_u32(t79[0], t97[0])]);
					let t100: R<1> = R([vbicq_u32(t79[0], t97[0])]);
					if any(&t99) {
						let t101 = ix_on(t99, t66);
						let t102 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t101, 208);
						let t103: R<1>;
						let t104 = bits(&t99);
						if t104.count_ones() <= 2 {
							let t105 = core::mem::transmute::<R<1>, [u32; 8]>(t102);
							let mut t106 = [0u32; 8];
							let mut t107 = t104;
							while t107 != 0 {
								let j = t107.trailing_zeros() as usize;
								t107 &= t107 - 1;
								let t108 = i46bbd718f10b34e1(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t105[j]);
								t106[j] = t108;
							}
							t103 = core::mem::transmute::<[u32; 8], R<1>>(t106);
						} else {
							let t109: R<1> = R([vmulq_u32(t66[0], vdupq_n_u32(208))]);
							let t110: R<1> = R([vmulhiq_u32(t66[0], vdupq_n_u32(208))]);
							let t111 = cat_w(lo(t109), lo(t110));
							let t112 = splat64(x0b as usize as u64) + t111;
							let t113 = cat_w(lo(t112), hi(t112));
							t103 = i6f93f05bd9060bb2(l, lid0, t99, t113, t102);
						}
						t98 = R([vbslq_u32(t99[0], t103[0], t98[0])]);
					}
					if any(&t100) {
						let t114 = ix_on(t100, t66);
						let t115 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t114, 208);
						let t116 = splat(5u32);
						let t117: R<1> = R([vceqq_u32(t115[0], t116[0])]);
						let mut t118 = Z1;
						let t119: R<1> = R([vandq_u32(t100[0], t117[0])]);
						let t120: R<1> = R([vbicq_u32(t100[0], t117[0])]);
						if any(&t119) {
							let t121 = ix_on(t119, t66);
							let t122 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t121, 208);
							let t123 = ix_on(t119, t66);
							let t124 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(32u64 as usize) as *const u8, t123, 208);
							let t125 = ix_on(t119, t66);
							let t126 = ld_u32(x0b.wrapping_add(172u64 as usize) as *const u8, t125, 208);
							let t127: R<1> = R([t126[0]]);
							let t128 = t124 + cat_w(t127, Z1);
							let t129 = ix_on(t119, t66);
							let t130 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t129, 208);
							let t131: R<2>;
							let t132 = bits(&t119);
							if t132.count_ones() <= 2 {
								let t133 = core::mem::transmute::<R<2>, [u32; 16]>(t128);
								let t134 = core::mem::transmute::<R<1>, [u32; 8]>(t130);
								let mut t135 = [0u32; 16];
								let mut t136 = t132;
								while t136 != 0 {
									let j = t136.trailing_zeros() as usize;
									t136 &= t136 - 1;
									let t137 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t133[8 + j] as u64) << 32 | t133[j] as u64) as u64 as usize as *const u8, t134[j]);
									let t138: u64 = t137 as u64;
									t135[j] = t138 as u32;
									t135[8 + j] = (t138 >> 32) as u32;
								}
								t131 = core::mem::transmute::<[u32; 16], R<2>>(t135);
							} else {
								t131 = i2cab3e7538638aa3(l, lid0, t119, t128, t130);
							}
							let t139: R<1> = R([t131[0]]);
							let t140: R<1> = R([vaddq_u32(t122[0], t139[0])]);
							t118 = R([vbslq_u32(t119[0], t140[0], t118[0])]);
						}
						if any(&t120) {
							let t141 = ix_on(t120, t66);
							let t142 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t141, 208);
							t118 = R([vbslq_u32(t120[0], t142[0], t118[0])]);
						}
						t98 = R([vbslq_u32(t100[0], t118[0], t98[0])]);
					}
					t77 = R([vbslq_u32(t79[0], t98[0], t77[0])]);
				}
				x3 = t77;
				let t143 = ix_on(t65, t66);
				let t144 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t143, 208);
				let t145 = t144;
				let t146: R<1> = R([vaddq_u32(t144[0], t75[0])]);
				let t147 = words1(t66);
				stj_u32(t65, t146, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t147[j] as usize * 208));
				let t148 = ix_on(t65, t66);
				let t149 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t148, 208);
				let t150: R<1> = R([vcltq_u32(x3[0], t149[0])]);
				let t151 = ix_on(t65, t66);
				let t152 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(48u64 as usize) as *const u8, t151, 208);
				let t153: R<1> = R([vcgeq_u32(x3[0], t152[0])]);
				let t154: R<1> = R([vorrq_u32(t150[0], t153[0])]);
				let t155: R<1> = R([vandq_u32(t65[0], t154[0])]);
				if any(&t155) {
					t72 = R([vorrq_u32(t72[0], t155[0])]);
				}
				let t156: R<1> = R([vbicq_u32(vandq_u32(t65[0], live[0]), t72[0])]);
				if any(&t156) {
					let t157 = ix_on(t156, t66);
					let t158 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t157, 208);
					let t159 = Z1;
					let t160: R<1> = R([vceqq_u32(t158[0], t159[0])]);
					let t161: R<1> = R([vandq_u32(t156[0], t160[0])]);
					let mut t162: R<1> = t160;
					if any(&t161) {
						let t163 = ix_on(t161, t66);
						let t164 = ld_u32(x0b.wrapping_add(168u64 as usize) as *const u8, t163, 208);
						let t165: R<1> = R([vmulq_u32(t66[0], vdupq_n_u32(208))]);
						let t166: R<1> = R([vmulhiq_u32(t66[0], vdupq_n_u32(208))]);
						let t167 = cat_w(lo(t165), lo(t166));
						let t168 = splat64(x0b as usize as u64) + t167;
						let t169 = cat_w(lo(t168), hi(t168));
						let t170 = i42628a4df2f535b5(l, lid0, t161, t169, x0b.wrapping_add(16u64 as usize), x0i, x3, t164);
						let t171 = splat(0i32 as u32);
						let t172: R<1> = R([vcneq_u32(t170[0], t171[0])]);
						t162 = R([vbslq_u32(t161[0], t172[0], t162[0])]);
					}
					let t173: R<1> = R([vandq_u32(t156[0], t162[0])]);
					if any(&t173) {
						let t174 = ix_on(t173, t66);
						let t175 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t174, 208);
						let t176 = words1(t66);
						stj_u32(t173, t175, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t176[j] as usize * 208));
						t72 = R([vorrq_u32(t72[0], t173[0])]);
					}
					let t177: R<1> = R([vbicq_u32(vandq_u32(t156[0], live[0]), t72[0])]);
					if any(&t177) {
						let t178 = ix_on(t177, t66);
						let t179 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t178, 208);
						let t180: R<1> = R([vmulq_u32(t66[0], vdupq_n_u32(208))]);
						let t181: R<1> = R([vmulhiq_u32(t66[0], vdupq_n_u32(208))]);
						let t182 = cat_w(lo(t180), lo(t181));
						let t183 = splat64(x0b as usize as u64) + t182;
						let t184 = cat_w(lo(t183), hi(t183));
						let t185 = i42628a4df2f535b5(l, lid0, t177, t184, x0b.wrapping_add(16u64 as usize), x0i, x3, t179);
						let t186 = splat(0i32 as u32);
						let t187: R<1> = R([vcneq_u32(t185[0], t186[0])]);
						let t188: R<1> = R([vbicq_u32(t177[0], t187[0])]);
						let mut t189: R<1> = t187;
						if any(&t188) {
							let t190: R<1> = R([vmulq_u32(t66[0], vdupq_n_u32(208))]);
							let t191: R<1> = R([vmulhiq_u32(t66[0], vdupq_n_u32(208))]);
							let t192 = cat_w(lo(t190), lo(t191));
							let t193 = splat64(x0b as usize as u64) + t192;
							let t194 = cat_w(lo(t193), hi(t193));
							let t195 = iaa98174e930209b7(l, lid0, t188, t194, x0b.wrapping_add(16u64 as usize), x0i, x3);
							t189 = R([vbslq_u32(t188[0], t195[0], t189[0])]);
						}
						let t196: R<1> = R([vandq_u32(t177[0], t189[0])]);
						if any(&t196) {
							let t197 = ix_on(t196, t66);
							let t198 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t197, 208);
							i7055dc65d8783df3(l, lid0, t196, t198, 1u32);
							t72 = R([vorrq_u32(t72[0], t196[0])]);
						}
						let t199: R<1> = R([vbicq_u32(vandq_u32(t177[0], live[0]), t72[0])]);
						if any(&t199) {
							let t200 = ix_on(t199, t66);
							let t201 = ld_u64(x0b as *const u8, t200, 208);
							let t202 = ix_on(t199, t66);
							let t203 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t202, 208);
							let t204 = ix_on(t199, t66);
							let t205 = ld_u32(x0b.wrapping_add(144u64 as usize) as *const u8, t204, 208);
							let t206 = i578af9ccf29b120d(l, lid0, t199, t201, t203, t205, x0b.wrapping_add(16u64 as usize), x0i, x3);
							let t207: R<1> = R([vandq_u32(t199[0], t206[0])]);
							if any(&t207) {
								let t208 = ix_on(t207, t66);
								let t209 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t208, 208);
								i7055dc65d8783df3(l, lid0, t207, t209, 1u32);
								res = R([vbslq_u32(t207[0], x3[0], res[0])]);
								live = R([vbicq_u32(live[0], t207[0])]);
							}
							let t210: R<1> = R([vbicq_u32(vandq_u32(t199[0], live[0]), t72[0])]);
							if any(&t210) {
								let t211 = ix_on(t210, t66);
								let t212 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(72u64 as usize) as *const u8, t211, 208);
								i9205b4ae84eeac09(l, lid0, t210, t212, 1u32);
							}
						}
					}
				}
				t65 = R([vandq_u32(t65[0], live[0])]);
			}
			let t213: R<1> = R([vbicq_u32(vandq_u32(t64[0], live[0]), t2[0])]);
			if any(&t213) {
				let t214 = iota(x0i);
				let t215 = ix_on(t213, t214);
				let t216 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t215, 208);
				let t217 = splat(4294967295u32);
				let t218: R<1> = R([vceqq_u32(t216[0], t217[0])]);
				let t219: R<1> = R([vandq_u32(t213[0], t218[0])]);
				{
					res = R([vbslq_u32(t219[0], t217[0], res[0])]);
					live = R([vbicq_u32(live[0], t219[0])]);
				}
				let t220: R<1> = R([vbicq_u32(vandq_u32(t213[0], live[0]), t2[0])]);
				if any(&t220) {
					let t221 = ix_on(t220, t214);
					let t222 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t221, 208);
					i349e9928859bd0ca(l, lid0, t220, x0b, x0i, t222);
				}
			}
		}
		let t223: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	res
}

/// `ukl_popcount32`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b891e2335a1efd6(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	res = [vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[0]))))];
	return res;
}

/// `wn_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ba2c6f9d5e92f8a(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: &mut [R<2>; 17], x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x3 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(2654435769u32);
	x3 = R([veorq_u32(t0[0], x0[0])]);
	x4 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x4);
		let t3: R<1> = R([vcltq_u32(t2[0], x2[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4 = (x4 as u64).wrapping_mul(8u64) as usize / 8;
		x5 = (*x1)[t4];
		let t5: R<1> = R([x5[0]]);
		let t6: R<1> = R([veorq_u32(x3[0], t5[0])]);
		let t7 = splat(2246822519u32);
		let t8: R<1> = R([vmulq_u32(t6[0], t7[0])]);
		x3 = R([vbslq_u32(t1[0], t8[0], x3[0])]);
		let t9 = shr64(x5, 32u64 as u32);
		let t10: R<1> = R([t9[0]]);
		let t11: R<1> = R([veorq_u32(x3[0], t10[0])]);
		let t12 = splat(3266489917u32);
		let t13: R<1> = R([vmulq_u32(t11[0], t12[0])]);
		x3 = R([vbslq_u32(t1[0], t13[0], x3[0])]);
		let t14: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t15 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t16: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
	res = R([veorq_u32(x3[0], t16[0])]);
	return res;
}

/// `clif_f16_parent_step`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2bd28cdfa0766460(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut x3: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if ((x2) == (0u32)) {
		res = splat64(4294967295u64);
		return res;
	}
	x3 = x2.wrapping_sub(1u32);
	x4 = ib6bcd47123af6601(l, lid0, live, x0, x1, x3);
	let t0 = splat(1u32);
	let t1: R<1> = R([vandq_u32(x4[0], t0[0])]);
	let t2 = eq64(cat_w(t1, Z1), splat64(0u64));
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = splat64(x3 as u64);
		res = R(core::array::from_fn(|r| vbslq_u32(t3[0], t4[r], res[r])));
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = shr64(x4, 2u64 as u32);
		x5 = R([t5[0]]);
		let t6: R<1> = R([vsubq_u32(x5[0], t0[0])]);
		let t7 = splat(x2);
		let t8: R<1> = R([vcgeq_u32(t6[0], t7[0])]);
		let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
		{
			let t10 = splat64(4294967295u64);
			res = R(core::array::from_fn(|r| vbslq_u32(t9[0], t10[r], res[r])));
			live = R([vbicq_u32(live[0], t9[0])]);
		}
		if any(&live) {
			let t11 = splat(x2);
			x6 = R([vsubq_u32(t11[0], x5[0])]);
			let t12 = splat(2u32);
			let t13: R<1> = R([vandq_u32(x4[0], t12[0])]);
			let t14 = ne64(cat_w(t13, Z1), splat64(0u64));
			let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
			{
				let t16 = cat_w(lo(x6), Z1);
				res = R(core::array::from_fn(|r| vbslq_u32(t15[0], t16[r], res[r])));
				live = R([vbicq_u32(live[0], t15[0])]);
			}
			if any(&live) {
				let t17 = Z1;
				let t18: R<1> = R([vceqq_u32(x6[0], t17[0])]);
				let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
				{
					let t20 = splat64(4294967295u64);
					res = R(core::array::from_fn(|r| vbslq_u32(t19[0], t20[r], res[r])));
					live = R([vbicq_u32(live[0], t19[0])]);
				}
				if any(&live) {
					let t21: u64 = 1u64.wrapping_shl(32u64 as u32);
					let t22 = splat(t21 as u32);
					let t23 = splat((t21 >> 32) as u32);
					let t24: R<1> = R([vorrq_u32(t22[0], x6[0])]);
					let t25 = cat_w(t24, lo(t23));
					res = R(core::array::from_fn(|r| vbslq_u32(live[0], t25[r], res[r])));
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `probe_order`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2bf616801962a084(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) {
	let mut x14: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21] = [Z1; 17];
	let [mut x2, mut x13] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(16u64);
	x2 = lda_u64(t0, live);
	let t1 = addrs_w(x2, live);
	let t2 = x1 - x2;
	let t3: u64 = 1i64 as u64;
	let t4 = splat(t3 as u32);
	let t5 = splat((t3 >> 32) as u32);
	let (mut t6xl, mut t6xh, mut t6yl, mut t6yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	vst1q_u32(t6xl.as_mut_ptr().add(0), t2[0]); vst1q_u32(t6xh.as_mut_ptr().add(0), t2[1]); vst1q_u32(t6yl.as_mut_ptr().add(0), t4[0]); vst1q_u32(t6yh.as_mut_ptr().add(0), t5[0]);
	for j in 0..8 { let q = (((t6xh[j] as u64) << 32 | t6xl[j] as u64) as i64).checked_div(((t6yh[j] as u64) << 32 | t6yl[j] as u64) as i64).unwrap_or(0) as u64; t6xl[j] = q as u32; t6xh[j] = (q >> 32) as u32; }
	let t7: R<1> = R([vld1q_u32(t6xl.as_ptr().add(0))]);
	let t8: R<1> = R([vld1q_u32(t6xh.as_ptr().add(0))]);
	let t9 = cat_w(t7, t8);
	x3 = R([t9[0]]);
	let t10 = splat(40u32);
	let t11: R<1> = R([vaddq_u32(x3[0], t10[0])]);
	x4 = ia794f45399d118eb(l, lid0, live, x2, t11);
	let t12 = splat(56u32);
	let t13: R<1> = R([vaddq_u32(x3[0], t12[0])]);
	x5 = ia794f45399d118eb(l, lid0, live, x2, t13);
	let t14: R<1> = R([vaddq_u32(x3[0], t10[0])]);
	let t15 = i9b1c3f4b861184ea(l, lid0, live, x2, t14, 4u32);
	let t16 = x0 + splat64(172u64);
	sta_u32(t16, live, t15);
	let t17 = Z1;
	x6 = t17;
	x7 = x4;
	let t18: R<1> = R([vcneq_u32(x5[0], t17[0])]);
	let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
	{
		let t20: R<1> = R([vaddq_u32(x3[0], t12[0])]);
		let t21: R<1>;
		let t22 = bits(&t19);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let t24 = core::mem::transmute::<R<1>, [u32; 8]>(t20);
			let mut t25 = [0u32; 8];
			let mut t26 = t22;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j], 8u32);
				t25[j] = t27;
			}
			t21 = core::mem::transmute::<[u32; 8], R<1>>(t25);
		} else {
			t21 = i9b1c3f4b861184ea(l, lid0, t19, x2, t20, 8u32);
		}
		x8 = t21;
		x9 = t17;
		let mut t28 = t19;
		loop {
			let t29: R<1> = R([vcltq_u32(x9[0], x5[0])]);
			let t30: R<1> = R([vandq_u32(t28[0], t29[0])]);
			let mut t31: R<1> = t29;
			if any(&t30) {
				let t32 = splat(8u32);
				let t33: R<1> = R([vmulq_u32(t32[0], x9[0])]);
				let t34: R<1> = R([vaddq_u32(x8[0], t33[0])]);
				let t35: R<1> = R([t34[0]]);
				let t36 = x2 + cat_w(t35, Z1);
				let t37 = lda_u64(t36, t30);
				let t38: R<2>;
				let t39 = bits(&t30);
				if t39.count_ones() <= 2 {
					let t40 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let mut t41 = [0u32; 16];
					let mut t42 = t39;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						let t43 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), ((t40[8 + j] as u64) << 32 | t40[j] as u64) as usize as *const u8, 0u32);
						let t44: u64 = t43 as u64;
						t41[j] = t44 as u32;
						t41[8 + j] = (t44 >> 32) as u32;
					}
					t38 = core::mem::transmute::<[u32; 16], R<2>>(t41);
				} else {
					t38 = ib450a0b110bca58b(l, lid0, t30, x0, 0u32);
				}
				let t45 = lt64s(t37, t38);
				t31 = R([vbslq_u32(t30[0], t45[0], t31[0])]);
			}
			t28 = R([vandq_u32(t28[0], t31[0])]);
			if !any(&t28) { break; }
			let t46 = x9;
			x9 = R([vsubq_u32(x9[0], t28[0])]);
		}
		x10 = x9;
		let mut t47 = t19;
		loop {
			let t48: R<1> = R([vcltq_u32(x10[0], x5[0])]);
			let t49: R<1> = R([vandq_u32(t47[0], t48[0])]);
			let mut t50: R<1> = t48;
			if any(&t49) {
				let t51 = splat(8u32);
				let t52: R<1> = R([vmulq_u32(t51[0], x10[0])]);
				let t53: R<1> = R([vaddq_u32(x8[0], t52[0])]);
				let t54: R<1> = R([t53[0]]);
				let t55 = x2 + cat_w(t54, Z1);
				let t56 = lda_u64(t55, t49);
				let t57: R<2>;
				let t58 = bits(&t49);
				if t58.count_ones() <= 2 {
					let t59 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let mut t60 = [0u32; 16];
					let mut t61 = t58;
					while t61 != 0 {
						let j = t61.trailing_zeros() as usize;
						t61 &= t61 - 1;
						let t62 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, 0u32);
						let t63: u64 = t62 as u64;
						t60[j] = t63 as u32;
						t60[8 + j] = (t63 >> 32) as u32;
					}
					t57 = core::mem::transmute::<[u32; 16], R<2>>(t60);
				} else {
					t57 = ib450a0b110bca58b(l, lid0, t49, x0, 0u32);
				}
				let t64 = eq64(t56, t57);
				t50 = R([vbslq_u32(t49[0], t64[0], t50[0])]);
			}
			t47 = R([vandq_u32(t47[0], t50[0])]);
			if !any(&t47) { break; }
			let t65 = x10;
			x10 = R([vsubq_u32(x10[0], t47[0])]);
		}
		let t66: R<1> = R([vcgtq_u32(x9[0], t17[0])]);
		let mut t67 = Z1;
		let t68: R<1> = R([vandq_u32(t19[0], t66[0])]);
		let t69: R<1> = R([vbicq_u32(t19[0], t66[0])]);
		{
			let t70 = splat(1u32);
			let t71: R<1> = R([vsubq_u32(x9[0], t70[0])]);
			t67 = R([vbslq_u32(t68[0], t71[0], t67[0])]);
		}
		{
			t67 = R([vbslq_u32(t69[0], t17[0], t67[0])]);
		}
		let t72 = splat(64u32);
		let t73: R<1> = R([vmulq_u32(t67[0], t72[0])]);
		x6 = R([vbslq_u32(t19[0], t73[0], x6[0])]);
		let t74: R<1> = R([vmulq_u32(x10[0], t72[0])]);
		let t75: R<1> = R([vcltq_u32(t74[0], x4[0])]);
		let mut t76 = Z1;
		let t77: R<1> = R([vandq_u32(t19[0], t75[0])]);
		let t78: R<1> = R([vbicq_u32(t19[0], t75[0])]);
		{
			let t79: R<1> = R([vmulq_u32(x10[0], t72[0])]);
			t76 = R([vbslq_u32(t77[0], t79[0], t76[0])]);
		}
		{
			t76 = R([vbslq_u32(t78[0], x4[0], t76[0])]);
		}
		x7 = R([vbslq_u32(t19[0], t76[0], x7[0])]);
	}
	let t80 = x1 + splat64(0u64);
	x11 = lda_u32(t80, live);
	let t81 = splat(72u32);
	let t82: R<1> = R([vaddq_u32(x3[0], t81[0])]);
	x12 = ia794f45399d118eb(l, lid0, live, x2, t82);
	let t83: R<1> = R([vcneq_u32(x12[0], t17[0])]);
	let t84 = x0 + splat64(136u64);
	let t85 = lda_u32(t84, live);
	let t86: R<1> = R([vcgeq_u32(t85[0], x11[0])]);
	let t87: R<1> = R([vandq_u32(t83[0], t86[0])]);
	let t88: R<1> = R([vandq_u32(live[0], t87[0])]);
	if any(&t88) {
		x13 = splat64(2685821657736338717u64);
		x14 = 0u32;
		let mut t89 = t88;
		loop {
			let t90 = splat(x14);
			let t91: R<1> = R([vcltq_u32(t90[0], x11[0])]);
			t89 = R([vandq_u32(t89[0], t91[0])]);
			if !any(&t89) { break; }
			let t92: R<2>;
			let t93 = bits(&t89);
			if t93.count_ones() <= 2 {
				let t94 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let mut t95 = [0u32; 16];
				let mut t96 = t93;
				while t96 != 0 {
					let j = t96.trailing_zeros() as usize;
					t96 &= t96 - 1;
					let t97 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), ((t94[8 + j] as u64) << 32 | t94[j] as u64) as usize as *const u8, x14);
					let t98: u64 = t97 as u64;
					t95[j] = t98 as u32;
					t95[8 + j] = (t98 >> 32) as u32;
				}
				t92 = core::mem::transmute::<[u32; 16], R<2>>(t95);
			} else {
				t92 = ib450a0b110bca58b(l, lid0, t89, x0, x14);
			}
			let t99 = x13 ^ t92;
			let t100 = t99 * splat64(15485907386658061715u64);
			x13 = R(core::array::from_fn(|r| vbslq_u32(t89[0], t100[r], x13[r])));
			let t101: R<1> = R([vandq_u32(t89[0], live[0])]);
			let t102 = x14;
			x14 = x14.wrapping_add(1u32);
		}
		let t103: R<1> = R([vaddq_u32(x3[0], t81[0])]);
		let t104: R<1>;
		let t105 = bits(&t88);
		if t105.count_ones() <= 2 {
			let t106 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let t107 = core::mem::transmute::<R<1>, [u32; 8]>(t103);
			let mut t108 = [0u32; 8];
			let mut t109 = t105;
			while t109 != 0 {
				let j = t109.trailing_zeros() as usize;
				t109 &= t109 - 1;
				let t110 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), ((t106[8 + j] as u64) << 32 | t106[j] as u64) as usize as *const u8, t107[j], 1u32);
				t108[j] = t110;
			}
			t104 = core::mem::transmute::<[u32; 8], R<1>>(t108);
		} else {
			t104 = i9b1c3f4b861184ea(l, lid0, t88, x2, t103, 1u32);
		}
		x15 = t104;
		let t111 = shr64(x13, 56u64 as u32);
		x16 = R([t111[0]]);
		x17 = x7;
		x18 = x6;
		let mut t112 = t88;
		let mut t113 = Z1;
		loop {
			let t114: R<1> = R([vcltq_u32(x18[0], x7[0])]);
			t112 = R([vandq_u32(vbicq_u32(t112[0], t113[0]), t114[0])]);
			if !any(&t112) { break; }
			let t115: R<1> = R([vaddq_u32(x15[0], x18[0])]);
			let t116: R<1> = R([t115[0]]);
			let t117 = x2 + cat_w(t116, Z1);
			let t118 = lda_u8(t117, t112);
			let t119: R<1> = R([vceqq_u32(t118[0], x16[0])]);
			let t120: R<1> = R([vandq_u32(t112[0], t119[0])]);
			let mut t121: R<1> = t119;
			if any(&t120) {
				let t122 = iae006c7798e0aaf4(l, lid0, t120, x0, x18, x11);
				let t123 = splat(0i32 as u32);
				let t124: R<1> = R([vceqq_u32(t122[0], t123[0])]);
				t121 = R([vbslq_u32(t120[0], t124[0], t121[0])]);
			}
			let t125: R<1> = R([vandq_u32(t112[0], t121[0])]);
			if any(&t125) {
				x17 = R([vbslq_u32(t125[0], x18[0], x17[0])]);
				t113 = R([vorrq_u32(t113[0], t125[0])]);
			}
			let t126: R<1> = R([vbicq_u32(vandq_u32(t112[0], live[0]), t113[0])]);
			let t127 = splat(1u32);
			let t128: R<1> = R([vaddq_u32(x18[0], t127[0])]);
			let t129 = x18;
			x18 = t128;
		}
		x19 = x17;
		let t130: R<1> = R([vcltq_u32(x17[0], x7[0])]);
		let t131: R<1> = R([vandq_u32(t88[0], t130[0])]);
		{
			let t132 = splat(1u32);
			let t133: R<1> = R([vaddq_u32(x17[0], t132[0])]);
			x19 = R([vbslq_u32(t131[0], t133[0], x19[0])]);
			let mut t134 = t131;
			loop {
				let t135 = bits(&t134);
				if t135.count_ones() <= 2 {
					let mut t136 = t135;
					while t136 != 0 {
						let j = t136.trailing_zeros() as usize;
						t136 &= t136 - 1;
						let t137 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
						let mut x2_j: *const u8 = ((t137[8 + j] as u64) << 32 | t137[j] as u64) as usize as *const u8;
						let t138 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut x7_j: u32 = t138[j];
						let t139 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
						let mut x15_j: u32 = t139[j];
						let t140 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
						let mut x16_j: u32 = t140[j];
						let t141 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
						let mut x19_j: u32 = t141[j];
						loop {
							let mut t142: bool = x19_j < x7_j;
							if t142 {
								t142 = ((x2_j.wrapping_add((x15_j.wrapping_add(x19_j) as u64) as usize) as *const u8).read_unaligned() as u32) == x16_j;
							}
							if !t142 { break; }
							let t143 = x19_j;
							x19_j = x19_j.wrapping_add(1u32);
						}
						let mut t144 = words1(x19);
						t144[j] = x19_j as u32;
						x19 = regs1(t144);
					}
					break;
				}
				let t145: R<1> = R([vcltq_u32(x19[0], x7[0])]);
				let t146: R<1> = R([vaddq_u32(x15[0], x19[0])]);
				let t147: R<1> = R([t146[0]]);
				let t148 = x2 + cat_w(t147, Z1);
				let t149 = lda_u8(t148, t134);
				let t150: R<1> = R([vceqq_u32(t149[0], x16[0])]);
				let t151: R<1> = R([vandq_u32(t145[0], t150[0])]);
				t134 = R([vandq_u32(t134[0], t151[0])]);
				if !any(&t134) { break; }
				let t152 = x19;
				x19 = R([vsubq_u32(x19[0], t134[0])]);
			}
			let mut t153 = t131;
			loop {
				let t154: R<1> = R([vaddq_u32(x17[0], t132[0])]);
				let t155: R<1> = R([vcgtq_u32(x19[0], t154[0])]);
				let t156: R<1> = R([vandq_u32(t153[0], t155[0])]);
				let mut t157: R<1> = t155;
				if any(&t156) {
					let t158: R<1> = R([vsubq_u32(x19[0], t132[0])]);
					let t159 = iae006c7798e0aaf4(l, lid0, t156, x0, t158, x11);
					let t160 = splat(0i32 as u32);
					let t161: R<1> = R([vcneq_u32(t159[0], t160[0])]);
					t157 = R([vbslq_u32(t156[0], t161[0], t157[0])]);
				}
				t153 = R([vandq_u32(t153[0], t157[0])]);
				if !any(&t153) { break; }
				let t162 = x19;
				x19 = R([vaddq_u32(x19[0], t153[0])]);
			}
		}
		let t163 = x0 + splat64(160u64);
		sta_u32(t163, t88, x17);
		let t164 = x0 + splat64(164u64);
		sta_u32(t164, t88, x19);
		live = R([vbicq_u32(live[0], t88[0])]);
	}
	if any(&live) {
		let mut t165 = live;
		loop {
			let t166: R<1> = R([vcltq_u32(x6[0], x7[0])]);
			t165 = R([vandq_u32(t165[0], t166[0])]);
			if !any(&t165) { break; }
			let t167: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x20 = R([vshlq_u32(t167[0], vdupq_n_s32(-1))]);
			let t168 = x0 + splat64(136u64);
			let t169 = lda_u32(t168, t165);
			let t170 = iae006c7798e0aaf4(l, lid0, t165, x0, x20, t169);
			let t171 = splat(0i32 as u32);
			let t172: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t170[0]), vreinterpretq_s32_u32(t171[0]))]);
			let t173: R<1> = R([vandq_u32(t165[0], t172[0])]);
			{
				let t174 = splat(1u32);
				let t175: R<1> = R([vaddq_u32(x20[0], t174[0])]);
				x6 = R([vbslq_u32(t173[0], t175[0], x6[0])]);
			}
			let t176: R<1> = R([vbicq_u32(t165[0], t172[0])]);
			{
				x7 = R([vbslq_u32(t176[0], x20[0], x7[0])]);
			}
		}
		x21 = x6;
		let mut t177 = live;
		loop {
			let t178: R<1> = R([vcltq_u32(x21[0], x4[0])]);
			let t179: R<1> = R([vandq_u32(t177[0], t178[0])]);
			let mut t180: R<1> = t178;
			if any(&t179) {
				let t181 = x0 + splat64(136u64);
				let t182 = lda_u32(t181, t179);
				let t183 = iae006c7798e0aaf4(l, lid0, t179, x0, x21, t182);
				let t184 = splat(0i32 as u32);
				let t185: R<1> = R([vceqq_u32(t183[0], t184[0])]);
				t180 = R([vbslq_u32(t179[0], t185[0], t180[0])]);
			}
			t177 = R([vandq_u32(t177[0], t180[0])]);
			if !any(&t177) { break; }
			let t186 = x21;
			x21 = R([vsubq_u32(x21[0], t177[0])]);
		}
		let t187 = x0 + splat64(160u64);
		sta_u32(t187, live, x6);
		let t188 = x0 + splat64(164u64);
		sta_u32(t188, live, x21);
	}
}

/// `wave_join_write_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c55cc5cea730e3f(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `layer_entry`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c591d154bbbacce(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> *const u8 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = idbd574e8f70b9cd0(l, lid0, live, a0, 112u32, 8u32);
	res = a0.wrapping_add((t0 as u64) as usize).wrapping_add((x1.wrapping_mul(120u32) as u64) as usize);
	return res;
}

/// `consolidate_ranks_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c6d546f6d2f3291(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = id8b14a66ad014a15(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id8b14a66ad014a15(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `fx_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c74bbbd1347262e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3 = splat(8u32);
	let t4: R<1> = R([vmulq_u32(t3[0], x1[0])]);
	let t5 = splat(384u32);
	let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
	let t7 = splat(4u32);
	let t8: R<1> = R([vaddq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([t8[0]]);
	let t10 = t2 + cat_w(t9, Z1);
	res = lda_u32(t10, live);
	return res;
}

/// `delta_start`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2caa2bd41f18fd1a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	x2 = 0u32;
	x3 = x1;
	't0: loop {
		if !(x3 != 4294967295u32) { break; }
		x4 = i23fa898e87babca6(l, lid0, live, x0, x3);
		let t1 = i9d717b69ec7f538a(l, lid0, live, x4);
		if !(t1) {
			let t2 = if298084b9426c423(l, lid0, live, x4);
			res = x2.wrapping_add(t2);
			return res;
		}
		let t3 = idb16c44b2d552bb4(l, lid0, live, x4);
		x2 = x2.wrapping_add(t3);
		x3 = i62d8bbccd25488cd(l, lid0, live, x4);
	}
	res = x2;
	return res;
}

