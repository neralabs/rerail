//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_analyse`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c69c6a8b0be4640(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<2>, x5: R<2>, x6: R<1>) -> R<1> {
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
	let [mut x7, mut x8, mut x10, mut x11, mut x14, mut x16, mut x19, mut x22, mut x24, mut x27, mut x28, mut x30, mut x34, mut x36, mut x38, mut x40, mut x42, mut x44, mut x45, mut x46, mut x48, mut x52, mut x53, mut x55, mut x57, mut x60, mut x63, mut x65, mut x67, mut x69, mut x70, mut x71] = [Z1; 32];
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
							let t67 = splat(184u32);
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
							let t97 = splat(44u32);
							let t98: R<1> = R([vaddq_u32(x16[0], t97[0])]);
							let t99 = words1(t98);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t99[j] as usize * 1));
							let t100 = splat(48u32);
							let t101: R<1> = R([vaddq_u32(x16[0], t100[0])]);
							let t102 = words1(t101);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t102[j] as usize * 1));
							let t103 = splat(24u32);
							let t104: R<1> = R([vaddq_u32(x16[0], t103[0])]);
							let t105 = splat64(0u64);
							let t106 = words1(t104);
							stj_u64(t66, t105, |j| (x1 as *mut u8).add(t106[j] as usize * 1));
							let t107 = x7;
							x7 = R([vsubq_u32(x7[0], t66[0])]);
						}
					}
				}
				let t108: R<1> = R([vandq_u32(t17[0], live[0])]);
				let t109 = i28f2cc2fe7408237(l, lid0, t108, x0, x11);
				let t110 = ia88efc4e3f2d8073(l, lid0, t108, x0, x11);
				let t111 = ifcf376b0e11d9b4f(l, lid0, t108, x0, x4, x5, 0i32 != 0, t109, t110);
				x11 = R([vbslq_u32(t108[0], t111[0], x11[0])]);
				t17 = R([vandq_u32(t17[0], live[0])]);
			}
			if any(&live) {
				let t112 = splat64(0u64);
				x17 = R(core::array::from_fn(|r| vbslq_u32(live[0], t112[r], x17[r])));
				let t113 = if744221f5e55cc53(l, lid0, live, x0, x4, x5);
				let t114 = core::mem::transmute::<R<1>, [u32; 8]>(live);
				for j in 0..8 { if t114[j] != 0 { core::ptr::copy(((t113.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x18.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
				let t115 = idbb6018b887d2e5d(l, lid0, live, x18.as_mut_ptr() as *const u8, 0u32);
				x19 = R([vbslq_u32(live[0], t115[0], x19[0])]);
				let mut t116 = live;
				loop {
					let t117 = splat(4294967295u32);
					let t118: R<1> = R([vcneq_u32(x19[0], t117[0])]);
					t116 = R([vandq_u32(t116[0], t118[0])]);
					if !any(&t116) { break; }
					let mut t119 = Z1;
					x20 = i28f2cc2fe7408237(l, lid0, t116, x0, x19);
					x21 = ia88efc4e3f2d8073(l, lid0, t116, x0, x19);
					let t120 = ge64s(x21, splat64(0i64 as u64));
					let t121: R<1> = R([vbicq_u32(t116[0], t120[0])]);
					let mut t122: R<1> = t120;
					if any(&t121) {
						let t123 = splat64(x1 as usize as u64);
						let t124 = i8b940927d6db7cbc(l, lid0, t121, x0, t123, x19);
						t122 = R([vbslq_u32(t121[0], t124[0], t122[0])]);
					}
					let t125: R<1> = R([vandq_u32(t116[0], t122[0])]);
					if any(&t125) {
						t119 = R([vorrq_u32(t119[0], t125[0])]);
					}
					let t126: R<1> = R([vbicq_u32(vandq_u32(t116[0], live[0]), t119[0])]);
					if any(&t126) {
						x22 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x23 = 0u32;
						x24 = ie8e949bf2fc88d66(l, lid0, t126, x0, x4, x5, x20, x21);
						let mut t127 = t126;
						loop {
							let t128 = splat(x23);
							let t129: R<1> = R([vcltq_u32(t128[0], x24[0])]);
							let t130: R<1> = R([vandq_u32(t129[0], x22[0])]);
							t127 = R([vandq_u32(t127[0], t130[0])]);
							if !any(&t127) { break; }
							let t131 = splat64(x1 as usize as u64);
							let t132 = splat(x23);
							let t133 = ifeac7376d74af133(l, lid0, t127, x0, t131, x4, x5, x19, t132, &mut x25);
							let t134 = splat(1u32);
							let t135: R<1> = R([vceqq_u32(t133[0], t134[0])]);
							let t136: R<1> = R([vandq_u32(t127[0], t135[0])]);
							let mut t137: R<1> = t135;
							if any(&t136) {
								let t138 = id4f3d1922b628de7(l, lid0, t136, x0, x1, x4, x5, x25);
								t137 = R([vbslq_u32(t136[0], t138[0], t137[0])]);
							}
							let t139: R<1> = R([vandq_u32(t127[0], t137[0])]);
							{
								let t140 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								x22 = R([vbslq_u32(t139[0], t140[0], x22[0])]);
							}
							let t141: R<1> = R([vandq_u32(t127[0], live[0])]);
							let t142 = x23;
							x23 = x23.wrapping_add(1u32);
						}
						let t143: R<1> = R([vandq_u32(t126[0], x22[0])]);
						{
							let t144: R<1> = R([x20[0]]);
							let t145 = shlv64(splat64(1u64), t144);
							let t146 = x17 | t145;
							x17 = R(core::array::from_fn(|r| vbslq_u32(t143[0], t146[r], x17[r])));
						}
					}
					let t147: R<1> = R([vandq_u32(t116[0], live[0])]);
					let t148 = idbb6018b887d2e5d(l, lid0, t147, x18.as_mut_ptr() as *const u8, 0u32);
					x19 = R([vbslq_u32(t147[0], t148[0], x19[0])]);
				}
				x26 = 0u32;
				let mut t149 = live;
				loop {
					let t150 = splat(x26);
					let t151: R<1> = R([vcltq_u32(t150[0], x3[0])]);
					t149 = R([vandq_u32(t149[0], t151[0])]);
					if !any(&t149) { break; }
					let mut t152 = Z1;
					let t153 = splat(184u32.wrapping_mul(x26));
					x27 = R([vaddq_u32(x2[0], t153[0])]);
					x28 = t4;
					let t154: R<2>;
					let t155 = bits(&t149);
					if t155.count_ones() <= 2 {
						let t156 = core::mem::transmute::<R<1>, [u32; 8]>(x27);
						let mut t157 = [0u32; 16];
						let mut t158 = t155;
						while t158 != 0 {
							let j = t158.trailing_zeros() as usize;
							t158 &= t158 - 1;
							let t159 = ic749f2aafec7a6e5(l, lid0, splat(u32::MAX), x1, t156[j]);
							let t160: u64 = t159 as u64;
							t157[j] = t160 as u32;
							t157[8 + j] = (t160 >> 32) as u32;
						}
						t154 = core::mem::transmute::<[u32; 16], R<2>>(t157);
					} else {
						let t161 = splat64(x1 as usize as u64);
						t154 = i8349fdfae9a40bd4(l, lid0, t149, t161, x27);
					}
					x29 = t154;
					x30 = ifcf376b0e11d9b4f(l, lid0, t149, x0, x4, x5, 1i32 != 0, t16, t16);
					let mut t162 = t149;
					loop {
						let t163 = splat(4294967295u32);
						let t164: R<1> = R([vcneq_u32(x30[0], t163[0])]);
						t162 = R([vandq_u32(t162[0], t164[0])]);
						if !any(&t162) { break; }
						let mut t165 = Z1;
						x31 = i28f2cc2fe7408237(l, lid0, t162, x0, x30);
						x32 = ia88efc4e3f2d8073(l, lid0, t162, x0, x30);
						let t166 = ne64(x31, x29);
						let t167 = lt64s(x32, splat64(0i64 as u64));
						let t168: R<1> = R([vorrq_u32(t166[0], t167[0])]);
						let t169: R<1> = R([vandq_u32(t162[0], t168[0])]);
						if any(&t169) {
							t165 = R([vorrq_u32(t165[0], t169[0])]);
						}
						let t170: R<1> = R([vbicq_u32(vandq_u32(t162[0], live[0]), t165[0])]);
						if any(&t170) {
							x33 = 0u32;
							x34 = ie8e949bf2fc88d66(l, lid0, t170, x0, x4, x5, x31, x32);
							let mut t171 = t170;
							loop {
								let t172 = splat(x33);
								let t173: R<1> = R([vcltq_u32(t172[0], x34[0])]);
								t171 = R([vandq_u32(t171[0], t173[0])]);
								if !any(&t171) { break; }
								let mut t174 = Z1;
								let t175 = splat64(x1 as usize as u64);
								let t176 = splat(x33);
								let t177 = ifeac7376d74af133(l, lid0, t171, x0, t175, x4, x5, x30, t176, &mut x35);
								let t178 = splat(1u32);
								let t179: R<1> = R([vcneq_u32(t177[0], t178[0])]);
								let t180: R<1> = R([vandq_u32(t171[0], t179[0])]);
								if any(&t180) {
									t174 = R([vorrq_u32(t174[0], t180[0])]);
								}
								let t181: R<1> = R([vbicq_u32(vandq_u32(t171[0], live[0]), t174[0])]);
								if any(&t181) {
									x36 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									x37 = 0u32;
									let mut t182 = t181;
									loop {
										let t183 = splat(x37);
										let t184: R<1> = R([vcltq_u32(t183[0], x28[0])]);
										t182 = R([vandq_u32(t182[0], t184[0])]);
										if !any(&t182) { break; }
										let t185: R<1> = R([vbicq_u32(t182[0], x36[0])]);
										let mut t186: R<1> = x36;
										if any(&t185) {
											let t187: R<2>;
											let t188 = bits(&t185);
											if t188.count_ones() <= 2 {
												let t189 = core::mem::transmute::<R<1>, [u32; 8]>(x27);
												let mut t190 = [0u32; 16];
												let mut t191 = t188;
												while t191 != 0 {
													let j = t191.trailing_zeros() as usize;
													t191 &= t191 - 1;
													let t192 = ic4ef5d8d53be0227(l, lid0, splat(u32::MAX), x1, t189[j], x37);
													let t193: u64 = t192 as u64;
													t190[j] = t193 as u32;
													t190[8 + j] = (t193 >> 32) as u32;
												}
												t187 = core::mem::transmute::<[u32; 16], R<2>>(t190);
											} else {
												let t194 = splat64(x1 as usize as u64);
												let t195 = splat(x37);
												t187 = i3fd641322d540b7c(l, lid0, t185, t194, x27, t195);
											}
											let t196 = eq64(t187, x35);
											t186 = R([vbslq_u32(t185[0], t196[0], t186[0])]);
										}
										x36 = R([vbslq_u32(t182[0], t186[0], x36[0])]);
										let t197: R<1> = R([vandq_u32(t182[0], live[0])]);
										let t198 = x37;
										x37 = x37.wrapping_add(1u32);
									}
									let t199: R<1> = R([vbicq_u32(t181[0], x36[0])]);
									let mut t200: R<1> = x36;
									if any(&t199) {
										let t201 = ia86517c652823539(l, lid0, t199, x0, x4, x5, x29, x35);
										let t202: R<1> = R([vmvnq_u32(t201[0])]);
										t200 = R([vbslq_u32(t199[0], t202[0], t200[0])]);
									}
									let t203: R<1> = R([vandq_u32(t181[0], t200[0])]);
									if any(&t203) {
										t174 = R([vorrq_u32(t174[0], t203[0])]);
									}
									let t204: R<1> = R([vbicq_u32(vandq_u32(t181[0], live[0]), t174[0])]);
									if any(&t204) {
										let t205: R<1> = R([vaddq_u32(x28[0], t178[0])]);
										let t206 = splat(16u32);
										let t207: R<1> = R([vcgeq_u32(t205[0], t206[0])]);
										let t208: R<1> = R([vandq_u32(t204[0], t207[0])]);
										{
											let t209 = splat(2u32);
											res = R([vbslq_u32(t208[0], t209[0], res[0])]);
											live = R([vbicq_u32(live[0], t208[0])]);
										}
										let t210: R<1> = R([vbicq_u32(vandq_u32(t204[0], live[0]), t174[0])]);
										if any(&t210) {
											let t211 = splat(56u32);
											let t212: R<1> = R([vaddq_u32(x27[0], t211[0])]);
											let t213 = splat(8u32);
											let t214: R<1> = R([vmulq_u32(t213[0], x28[0])]);
											let t215: R<1> = R([vaddq_u32(t212[0], t214[0])]);
											let t216 = words1(t215);
											stj_u64(t210, x35, |j| (x1 as *mut u8).add(t216[j] as usize * 1));
											let t217 = x28;
											x28 = R([vsubq_u32(x28[0], t210[0])]);
										}
									}
								}
								let t218: R<1> = R([vandq_u32(t171[0], live[0])]);
								let t219 = x33;
								x33 = x33.wrapping_add(1u32);
								t171 = R([vandq_u32(t171[0], live[0])]);
							}
						}
						let t220: R<1> = R([vandq_u32(t162[0], live[0])]);
						let t221 = i28f2cc2fe7408237(l, lid0, t220, x0, x30);
						let t222 = ia88efc4e3f2d8073(l, lid0, t220, x0, x30);
						let t223 = ifcf376b0e11d9b4f(l, lid0, t220, x0, x4, x5, 0i32 != 0, t221, t222);
						x30 = R([vbslq_u32(t220[0], t223[0], x30[0])]);
						t162 = R([vandq_u32(t162[0], live[0])]);
					}
					let t224: R<1> = R([vbicq_u32(vandq_u32(t149[0], live[0]), t152[0])]);
					if any(&t224) {
						x38 = t4;
						x39 = 0u32;
						let mut t225 = t224;
						loop {
							let t226 = splat(x39);
							let t227: R<1> = R([vcltq_u32(t226[0], x28[0])]);
							t225 = R([vandq_u32(t225[0], t227[0])]);
							if !any(&t225) { break; }
							x40 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							let t228 = if744221f5e55cc53(l, lid0, t225, x0, x4, x5);
							let t229 = core::mem::transmute::<R<1>, [u32; 8]>(t225);
							for j in 0..8 { if t229[j] != 0 { core::ptr::copy(((t228.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x41.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							x42 = idbb6018b887d2e5d(l, lid0, t225, x41.as_mut_ptr() as *const u8, 0u32);
							let mut t230 = t225;
							loop {
								let t231 = splat(4294967295u32);
								let t232: R<1> = R([vcneq_u32(x42[0], t231[0])]);
								let t233: R<1> = R([vmvnq_u32(x40[0])]);
								let t234: R<1> = R([vandq_u32(t232[0], t233[0])]);
								t230 = R([vandq_u32(t230[0], t234[0])]);
								if !any(&t230) { break; }
								let t235 = i28f2cc2fe7408237(l, lid0, t230, x0, x42);
								let t236 = eq64(t235, x29);
								let t237: R<1> = R([vandq_u32(t230[0], t236[0])]);
								let mut t238: R<1> = t236;
								if any(&t237) {
									let t239 = ia88efc4e3f2d8073(l, lid0, t237, x0, x42);
									let t240 = ge64s(t239, splat64(0i64 as u64));
									t238 = R([vbslq_u32(t237[0], t240[0], t238[0])]);
								}
								let t241: R<1> = R([vandq_u32(t230[0], t238[0])]);
								let mut t242: R<1> = t238;
								if any(&t241) {
									let t243: R<2>;
									let t244 = bits(&t241);
									if t244.count_ones() <= 2 {
										let t245 = core::mem::transmute::<R<1>, [u32; 8]>(x27);
										let mut t246 = [0u32; 16];
										let mut t247 = t244;
										while t247 != 0 {
											let j = t247.trailing_zeros() as usize;
											t247 &= t247 - 1;
											let t248 = ic4ef5d8d53be0227(l, lid0, splat(u32::MAX), x1, t245[j], x39);
											let t249: u64 = t248 as u64;
											t246[j] = t249 as u32;
											t246[8 + j] = (t249 >> 32) as u32;
										}
										t243 = core::mem::transmute::<[u32; 16], R<2>>(t246);
									} else {
										let t250 = splat64(x1 as usize as u64);
										let t251 = splat(x39);
										t243 = i3fd641322d540b7c(l, lid0, t241, t250, x27, t251);
									}
									let t252 = splat64(x1 as usize as u64);
									let t253 = ib50f8edeeff91d75(l, lid0, t241, x0, t252, x4, x5, x42, t243);
									t242 = R([vbslq_u32(t241[0], t253[0], t242[0])]);
								}
								x40 = R([vbslq_u32(t230[0], t242[0], x40[0])]);
								let t254: R<1> = R([vandq_u32(t230[0], live[0])]);
								let t255 = idbb6018b887d2e5d(l, lid0, t254, x41.as_mut_ptr() as *const u8, 0u32);
								x42 = R([vbslq_u32(t254[0], t255[0], x42[0])]);
							}
							let t256: R<1> = R([vmvnq_u32(x40[0])]);
							let t257: R<1> = R([vandq_u32(t225[0], t256[0])]);
							{
								let t258 = splat(1u32.wrapping_shl(x39 as u32));
								let t259: R<1> = R([vorrq_u32(x38[0], t258[0])]);
								x38 = R([vbslq_u32(t257[0], t259[0], x38[0])]);
							}
							let t260: R<1> = R([vandq_u32(t225[0], live[0])]);
							let t261 = x39;
							x39 = x39.wrapping_add(1u32);
						}
						x43 = t112;
						x44 = t4;
						x45 = t4;
						let mut t262 = Z1;
						let t263: R<1> = R([vandq_u32(t224[0], x6[0])]);
						let t264: R<1> = R([vbicq_u32(t224[0], x6[0])]);
						{
							let t265 = splat(1u32);
							t262 = R([vbslq_u32(t263[0], t265[0], t262[0])]);
						}
						{
							let t266: R<1> = R([vcneq_u32(x38[0], t4[0])]);
							let mut t267 = Z1;
							let t268: R<1> = R([vandq_u32(t264[0], t266[0])]);
							let t269: R<1> = R([vbicq_u32(t264[0], t266[0])]);
							{
								let t270 = splat(1u32);
								t267 = R([vbslq_u32(t268[0], t270[0], t267[0])]);
							}
							{
								t267 = R([vbslq_u32(t269[0], t4[0], t267[0])]);
							}
							let t271 = splat(1u32);
							let t272: R<1> = R([vaddq_u32(t271[0], t267[0])]);
							t262 = R([vbslq_u32(t264[0], t272[0], t262[0])]);
						}
						x46 = t262;
						let t273: R<1> = R([vcneq_u32(x38[0], t4[0])]);
						let t274: R<1> = R([vandq_u32(t224[0], t273[0])]);
						if any(&t274) {
							let t275 = if744221f5e55cc53(l, lid0, t274, x0, x4, x5);
							let t276 = core::mem::transmute::<R<1>, [u32; 8]>(t274);
							for j in 0..8 { if t276[j] != 0 { core::ptr::copy(((t275.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x47.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							x48 = idbb6018b887d2e5d(l, lid0, t274, x47.as_mut_ptr() as *const u8, 0u32);
							let mut t277 = t274;
							loop {
								let t278 = splat(4294967295u32);
								let t279: R<1> = R([vcneq_u32(x48[0], t278[0])]);
								t277 = R([vandq_u32(t277[0], t279[0])]);
								if !any(&t277) { break; }
								let mut t280 = Z1;
								x49 = i28f2cc2fe7408237(l, lid0, t277, x0, x48);
								let t281: R<1> = R([x49[0]]);
								let t282 = shrv64(x17, t281);
								let t283 = splat(1u32);
								let t284: R<1> = R([vandq_u32(t282[0], t283[0])]);
								let t285 = eq64(cat_w(t284, Z1), splat64(0u64));
								let t286: R<1> = R([vandq_u32(t277[0], t285[0])]);
								if any(&t286) {
									t280 = R([vorrq_u32(t280[0], t286[0])]);
								}
								let t287: R<1> = R([vbicq_u32(vandq_u32(t277[0], live[0]), t280[0])]);
								if any(&t287) {
									x50 = 0u32;
									let mut t288 = t287;
									loop {
										let t289 = splat(x50);
										let t290: R<1> = R([vcltq_u32(t289[0], x28[0])]);
										t288 = R([vandq_u32(t288[0], t290[0])]);
										if !any(&t288) { break; }
										let t291: R<1> = R([vshlq_u32(x38[0], vnegq_s32(vdupq_n_s32((x50 & 31) as i32)))]);
										let t292: R<1> = R([vandq_u32(t291[0], t283[0])]);
										let t293: R<1> = R([vcneq_u32(t292[0], t4[0])]);
										let t294: R<1> = R([vandq_u32(t288[0], t293[0])]);
										let mut t295: R<1> = t293;
										if any(&t294) {
											let t296: R<2>;
											let t297 = bits(&t294);
											if t297.count_ones() <= 2 {
												let t298 = core::mem::transmute::<R<1>, [u32; 8]>(x27);
												let mut t299 = [0u32; 16];
												let mut t300 = t297;
												while t300 != 0 {
													let j = t300.trailing_zeros() as usize;
													t300 &= t300 - 1;
													let t301 = ic4ef5d8d53be0227(l, lid0, splat(u32::MAX), x1, t298[j], x50);
													let t302: u64 = t301 as u64;
													t299[j] = t302 as u32;
													t299[8 + j] = (t302 >> 32) as u32;
												}
												t296 = core::mem::transmute::<[u32; 16], R<2>>(t299);
											} else {
												let t303 = splat64(x1 as usize as u64);
												let t304 = splat(x50);
												t296 = i3fd641322d540b7c(l, lid0, t294, t303, x27, t304);
											}
											let t305 = splat64(x1 as usize as u64);
											let t306 = i3fa75f5a79b41341(l, lid0, t294, x0, t305, x4, x5, x48, t296);
											t295 = R([vbslq_u32(t294[0], t306[0], t295[0])]);
										}
										let t307: R<1> = R([vandq_u32(t288[0], t295[0])]);
										{
											let t308: R<1> = R([x49[0]]);
											let t309 = shlv64(splat64(1u64), t308);
											let t310 = x43 | t309;
											x43 = R(core::array::from_fn(|r| vbslq_u32(t307[0], t310[r], x43[r])));
										}
										let t311: R<1> = R([vandq_u32(t288[0], live[0])]);
										let t312 = x50;
										x50 = x50.wrapping_add(1u32);
									}
								}
								let t313: R<1> = R([vandq_u32(t277[0], live[0])]);
								let t314 = idbb6018b887d2e5d(l, lid0, t313, x47.as_mut_ptr() as *const u8, 0u32);
								x48 = R([vbslq_u32(t313[0], t314[0], x48[0])]);
							}
							x51 = t112;
							let mut t315 = t274;
							loop {
								let t316 = !x51;
								let t317 = x43 & t316;
								let t318 = ne64(t317, splat64(0u64));
								t315 = R([vandq_u32(t315[0], t318[0])]);
								if !any(&t315) { break; }
								let mut t319 = Z1;
								let t320 = !x51;
								let t321 = x43 & t320;
								let t322: R<1>;
								let t323 = bits(&t315);
								if t323.count_ones() <= 2 {
									let t324 = core::mem::transmute::<R<2>, [u32; 16]>(t321);
									let mut t325 = [0u32; 8];
									let mut t326 = t323;
									while t326 != 0 {
										let j = t326.trailing_zeros() as usize;
										t326 &= t326 - 1;
										let t327 = i5cdd584c9bcaa26f(l, lid0, splat(u32::MAX), (t324[8 + j] as u64) << 32 | t324[j] as u64);
										t325[j] = t327;
									}
									t322 = core::mem::transmute::<[u32; 8], R<1>>(t325);
								} else {
									t322 = i26bf56edfd41bef0(l, lid0, t315, t321);
								}
								x52 = t322;
								let t328: R<1> = R([x52[0]]);
								let t329 = shlv64(splat64(1u64), t328);
								let t330 = x51 | t329;
								x51 = R(core::array::from_fn(|r| vbslq_u32(t315[0], t330[r], x51[r])));
								let t331 = splat(4294967295u32);
								x53 = t331;
								let t332 = if744221f5e55cc53(l, lid0, t315, x0, x4, x5);
								let t333 = core::mem::transmute::<R<1>, [u32; 8]>(t315);
								for j in 0..8 { if t333[j] != 0 { core::ptr::copy(((t332.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x54.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
								x55 = idbb6018b887d2e5d(l, lid0, t315, x54.as_mut_ptr() as *const u8, 0u32);
								let mut t334 = t315;
								loop {
									let t335: R<1> = R([vcneq_u32(x55[0], t331[0])]);
									let t336: R<1> = R([vceqq_u32(x53[0], t331[0])]);
									let t337: R<1> = R([vandq_u32(t335[0], t336[0])]);
									t334 = R([vandq_u32(t334[0], t337[0])]);
									if !any(&t334) { break; }
									let t338 = i28f2cc2fe7408237(l, lid0, t334, x0, x55);
									let t339: R<1> = R([x52[0]]);
									let t340 = eq64(t338, cat_w(t339, Z1));
									let t341: R<1> = R([vandq_u32(t334[0], t340[0])]);
									let mut t342: R<1> = t340;
									if any(&t341) {
										let t343 = ia88efc4e3f2d8073(l, lid0, t341, x0, x55);
										let t344 = eq64(t343, splat64(((-1i32) as i64) as u64));
										t342 = R([vbslq_u32(t341[0], t344[0], t342[0])]);
									}
									let t345: R<1> = R([vandq_u32(t334[0], t342[0])]);
									{
										x53 = R([vbslq_u32(t345[0], x55[0], x53[0])]);
									}
									let t346: R<1> = R([vandq_u32(t334[0], live[0])]);
									let t347 = idbb6018b887d2e5d(l, lid0, t346, x54.as_mut_ptr() as *const u8, 0u32);
									x55 = R([vbslq_u32(t346[0], t347[0], x55[0])]);
								}
								let t348: R<1> = R([vceqq_u32(x53[0], t331[0])]);
								let t349: R<1> = R([vandq_u32(t315[0], t348[0])]);
								if any(&t349) {
									t319 = R([vorrq_u32(t319[0], t349[0])]);
								}
								let t350: R<1> = R([vbicq_u32(vandq_u32(t315[0], live[0]), t319[0])]);
								if any(&t350) {
									x56 = 0u32;
									let t351 = cat_w(lo(x52), Z1);
									let t352 = splat64(((-1i32) as i64) as u64);
									x57 = ie8e949bf2fc88d66(l, lid0, t350, x0, x4, x5, t351, t352);
									let mut t353 = t350;
									loop {
										let t354 = splat(x56);
										let t355: R<1> = R([vcltq_u32(t354[0], x57[0])]);
										t353 = R([vandq_u32(t353[0], t355[0])]);
										if !any(&t353) { break; }
										let mut t356 = Z1;
										let t357 = splat64(x1 as usize as u64);
										let t358 = splat(x56);
										let t359 = ifeac7376d74af133(l, lid0, t353, x0, t357, x4, x5, x53, t358, &mut x58);
										let t360 = splat(1u32);
										let t361: R<1> = R([vcneq_u32(t359[0], t360[0])]);
										let t362: R<1> = R([vandq_u32(t353[0], t361[0])]);
										if any(&t362) {
											t356 = R([vorrq_u32(t356[0], t362[0])]);
										}
										let t363: R<1> = R([vbicq_u32(vandq_u32(t353[0], live[0]), t356[0])]);
										if any(&t363) {
											let t364 = if744221f5e55cc53(l, lid0, t363, x0, x4, x5);
											let t365 = core::mem::transmute::<R<1>, [u32; 8]>(t363);
											for j in 0..8 { if t365[j] != 0 { core::ptr::copy(((t364.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x59.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
											x60 = idbb6018b887d2e5d(l, lid0, t363, x59.as_mut_ptr() as *const u8, 0u32);
											let mut t366 = t363;
											loop {
												let t367: R<1> = R([vcneq_u32(x60[0], t331[0])]);
												t366 = R([vandq_u32(t366[0], t367[0])]);
												if !any(&t366) { break; }
												x61 = i28f2cc2fe7408237(l, lid0, t366, x0, x60);
												let t368: R<1> = R([x61[0]]);
												let t369 = shrv64(x17, t368);
												let t370: R<1> = R([vandq_u32(t369[0], t360[0])]);
												let t371 = ne64(cat_w(t370, Z1), splat64(0u64));
												let t372: R<1> = R([x61[0]]);
												let t373 = shrv64(x43, t372);
												let t374: R<1> = R([vandq_u32(t373[0], t360[0])]);
												let t375 = eq64(cat_w(t374, Z1), splat64(0u64));
												let t376: R<1> = R([vandq_u32(t371[0], t375[0])]);
												let t377: R<1> = R([vandq_u32(t366[0], t376[0])]);
												let mut t378: R<1> = t376;
												if any(&t377) {
													let t379 = splat64(x1 as usize as u64);
													let t380 = i3fa75f5a79b41341(l, lid0, t377, x0, t379, x4, x5, x60, x58);
													t378 = R([vbslq_u32(t377[0], t380[0], t378[0])]);
												}
												let t381: R<1> = R([vandq_u32(t366[0], t378[0])]);
												{
													let t382: R<1> = R([x61[0]]);
													let t383 = shlv64(splat64(1u64), t382);
													let t384 = x43 | t383;
													x43 = R(core::array::from_fn(|r| vbslq_u32(t381[0], t384[r], x43[r])));
												}
												let t385: R<1> = R([vandq_u32(t366[0], live[0])]);
												let t386 = idbb6018b887d2e5d(l, lid0, t385, x59.as_mut_ptr() as *const u8, 0u32);
												x60 = R([vbslq_u32(t385[0], t386[0], x60[0])]);
											}
										}
										let t387: R<1> = R([vandq_u32(t353[0], live[0])]);
										let t388 = x56;
										x56 = x56.wrapping_add(1u32);
									}
								}
							}
							x62 = 0u32;
							let mut t389 = t274;
							loop {
								let t390 = splat(x62);
								let t391: R<1> = R([vcltq_u32(t390[0], x28[0])]);
								t389 = R([vandq_u32(t389[0], t391[0])]);
								if !any(&t389) { break; }
								x63 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								let t392 = if744221f5e55cc53(l, lid0, t389, x0, x4, x5);
								let t393 = core::mem::transmute::<R<1>, [u32; 8]>(t389);
								for j in 0..8 { if t393[j] != 0 { core::ptr::copy(((t392.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x64.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
								x65 = idbb6018b887d2e5d(l, lid0, t389, x64.as_mut_ptr() as *const u8, 0u32);
								let mut t394 = t389;
								loop {
									let t395 = splat(4294967295u32);
									let t396: R<1> = R([vcneq_u32(x65[0], t395[0])]);
									let t397: R<1> = R([vmvnq_u32(x63[0])]);
									let t398: R<1> = R([vandq_u32(t396[0], t397[0])]);
									t394 = R([vandq_u32(t394[0], t398[0])]);
									if !any(&t394) { break; }
									let t399 = ia88efc4e3f2d8073(l, lid0, t394, x0, x65);
									let t400 = lt64s(t399, splat64(0i64 as u64));
									let t401: R<1> = R([vandq_u32(t394[0], t400[0])]);
									let mut t402: R<1> = t400;
									if any(&t401) {
										let t403 = i28f2cc2fe7408237(l, lid0, t401, x0, x65);
										let t404: R<1> = R([t403[0]]);
										let t405 = shrv64(x43, t404);
										let t406 = splat(1u32);
										let t407: R<1> = R([vandq_u32(t405[0], t406[0])]);
										let t408 = ne64(cat_w(t407, Z1), splat64(0u64));
										t402 = R([vbslq_u32(t401[0], t408[0], t402[0])]);
									}
									let t409: R<1> = R([vandq_u32(t394[0], t402[0])]);
									let mut t410: R<1> = t402;
									if any(&t409) {
										let t411: R<2>;
										let t412 = bits(&t409);
										if t412.count_ones() <= 2 {
											let t413 = core::mem::transmute::<R<1>, [u32; 8]>(x27);
											let mut t414 = [0u32; 16];
											let mut t415 = t412;
											while t415 != 0 {
												let j = t415.trailing_zeros() as usize;
												t415 &= t415 - 1;
												let t416 = ic4ef5d8d53be0227(l, lid0, splat(u32::MAX), x1, t413[j], x62);
												let t417: u64 = t416 as u64;
												t414[j] = t417 as u32;
												t414[8 + j] = (t417 >> 32) as u32;
											}
											t411 = core::mem::transmute::<[u32; 16], R<2>>(t414);
										} else {
											let t418 = splat64(x1 as usize as u64);
											let t419 = splat(x62);
											t411 = i3fd641322d540b7c(l, lid0, t409, t418, x27, t419);
										}
										let t420 = splat64(x1 as usize as u64);
										let t421 = ib50f8edeeff91d75(l, lid0, t409, x0, t420, x4, x5, x65, t411);
										t410 = R([vbslq_u32(t409[0], t421[0], t410[0])]);
									}
									x63 = R([vbslq_u32(t394[0], t410[0], x63[0])]);
									let t422: R<1> = R([vandq_u32(t394[0], live[0])]);
									let t423 = idbb6018b887d2e5d(l, lid0, t422, x64.as_mut_ptr() as *const u8, 0u32);
									x65 = R([vbslq_u32(t422[0], t423[0], x65[0])]);
								}
								let t424: R<1> = R([vandq_u32(t389[0], x63[0])]);
								{
									let t425 = splat(1u32.wrapping_shl(x62 as u32));
									let t426: R<1> = R([vorrq_u32(x44[0], t425[0])]);
									x44 = R([vbslq_u32(t424[0], t426[0], x44[0])]);
								}
								let t427: R<1> = R([vandq_u32(t389[0], live[0])]);
								let t428 = x62;
								x62 = x62.wrapping_add(1u32);
							}
							let t429: R<1> = R([vmvnq_u32(x44[0])]);
							let t430: R<1> = R([vandq_u32(x38[0], t429[0])]);
							let t431: R<1> = R([vcneq_u32(t430[0], t4[0])]);
							let t432: R<1> = R([vandq_u32(t274[0], t431[0])]);
							{
								let t433 = splat(14u32);
								res = R([vbslq_u32(t432[0], t433[0], res[0])]);
								live = R([vbicq_u32(live[0], t432[0])]);
							}
							let t434: R<1> = R([vbicq_u32(vandq_u32(t274[0], live[0]), t152[0])]);
							if any(&t434) {
								let t435 = splat(1u32);
								x45 = R([vbslq_u32(t434[0], t435[0], x45[0])]);
								let t436: R<1> = R([vmvnq_u32(x6[0])]);
								let t437: R<1> = R([vandq_u32(t434[0], t436[0])]);
								if any(&t437) {
									let t438 = if744221f5e55cc53(l, lid0, t437, x0, x4, x5);
									let t439 = core::mem::transmute::<R<1>, [u32; 8]>(t437);
									for j in 0..8 { if t439[j] != 0 { core::ptr::copy(((t438.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x66.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
									x67 = idbb6018b887d2e5d(l, lid0, t437, x66.as_mut_ptr() as *const u8, 0u32);
									let mut t440 = t437;
									loop {
										let t441 = splat(4294967295u32);
										let t442: R<1> = R([vcneq_u32(x67[0], t441[0])]);
										t440 = R([vandq_u32(t440[0], t442[0])]);
										if !any(&t440) { break; }
										let t443 = ia88efc4e3f2d8073(l, lid0, t440, x0, x67);
										let t444 = lt64s(t443, splat64(0i64 as u64));
										let t445: R<1> = R([vandq_u32(t440[0], t444[0])]);
										let mut t446: R<1> = t444;
										if any(&t445) {
											let t447 = i28f2cc2fe7408237(l, lid0, t445, x0, x67);
											let t448: R<1> = R([t447[0]]);
											let t449 = shrv64(x43, t448);
											let t450: R<1> = R([vandq_u32(t449[0], t435[0])]);
											let t451 = ne64(cat_w(t450, Z1), splat64(0u64));
											t446 = R([vbslq_u32(t445[0], t451[0], t446[0])]);
										}
										let t452: R<1> = R([vandq_u32(t440[0], t446[0])]);
										let mut t453: R<1> = t446;
										if any(&t452) {
											let t454 = splat64(a1 as usize as u64);
											let t455 = splat(a0);
											let t456 = splat(4u32);
											let t457 = ie66e47c31f67939d(l, lid0, t452, t454, t455, x67, t456);
											let t458: R<1>;
											let t459 = bits(&t452);
											if t459.count_ones() <= 2 {
												let t460 = core::mem::transmute::<R<2>, [u32; 16]>(t457);
												let mut t461 = [0u32; 8];
												let mut t462 = t459;
												while t462 != 0 {
													let j = t462.trailing_zeros() as usize;
													t462 &= t462 - 1;
													let t463 = i2010b12be95456c5(l, lid0, splat(u32::MAX), x1, ((t460[8 + j] as u64) << 32 | t460[j] as u64) as i64);
													t461[j] = if t463 { u32::MAX } else { 0 };
												}
												t458 = core::mem::transmute::<[u32; 8], R<1>>(t461);
											} else {
												let t464 = splat64(x1 as usize as u64);
												t458 = idc24d06265ef9807(l, lid0, t452, t464, t457);
											}
											let t465: R<1> = R([vmvnq_u32(t458[0])]);
											t453 = R([vbslq_u32(t452[0], t465[0], t453[0])]);
										}
										let t466: R<1> = R([vandq_u32(t440[0], t453[0])]);
										{
											let t467 = x45;
											x45 = R([vsubq_u32(x45[0], t466[0])]);
										}
										let t468: R<1> = R([vandq_u32(t440[0], live[0])]);
										let t469 = idbb6018b887d2e5d(l, lid0, t468, x66.as_mut_ptr() as *const u8, 0u32);
										x67 = R([vbslq_u32(t468[0], t469[0], x67[0])]);
									}
								}
							}
						}
						let t470: R<1> = R([vbicq_u32(vandq_u32(t224[0], live[0]), t152[0])]);
						if any(&t470) {
							let t471 = if744221f5e55cc53(l, lid0, t470, x0, x4, x5);
							let t472 = core::mem::transmute::<R<1>, [u32; 8]>(t470);
							for j in 0..8 { if t472[j] != 0 { core::ptr::copy(((t471.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x68.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							let t473: R<1> = R([vmvnq_u32(x6[0])]);
							let t474: R<1> = R([vandq_u32(t470[0], t473[0])]);
							if any(&t474) {
								x69 = idbb6018b887d2e5d(l, lid0, t474, x68.as_mut_ptr() as *const u8, 0u32);
								let mut t475 = t474;
								loop {
									let t476 = splat(4294967295u32);
									let t477: R<1> = R([vcneq_u32(x69[0], t476[0])]);
									t475 = R([vandq_u32(t475[0], t477[0])]);
									if !any(&t475) { break; }
									let t478 = i28f2cc2fe7408237(l, lid0, t475, x0, x69);
									let t479 = eq64(t478, x29);
									let t480: R<1> = R([vandq_u32(t475[0], t479[0])]);
									let mut t481: R<1> = t479;
									if any(&t480) {
										let t482 = ia88efc4e3f2d8073(l, lid0, t480, x0, x69);
										let t483 = ge64s(t482, splat64(0i64 as u64));
										t481 = R([vbslq_u32(t480[0], t483[0], t481[0])]);
									}
									let t484: R<1> = R([vandq_u32(t475[0], t481[0])]);
									let mut t485: R<1> = t481;
									if any(&t484) {
										let t486 = splat64(a1 as usize as u64);
										let t487 = splat(a0);
										let t488 = splat(4u32);
										let t489 = ie66e47c31f67939d(l, lid0, t484, t486, t487, x69, t488);
										let t490: R<1>;
										let t491 = bits(&t484);
										if t491.count_ones() <= 2 {
											let t492 = core::mem::transmute::<R<2>, [u32; 16]>(t489);
											let mut t493 = [0u32; 8];
											let mut t494 = t491;
											while t494 != 0 {
												let j = t494.trailing_zeros() as usize;
												t494 &= t494 - 1;
												let t495 = i2010b12be95456c5(l, lid0, splat(u32::MAX), x1, ((t492[8 + j] as u64) << 32 | t492[j] as u64) as i64);
												t493[j] = if t495 { u32::MAX } else { 0 };
											}
											t490 = core::mem::transmute::<[u32; 8], R<1>>(t493);
										} else {
											let t496 = splat64(x1 as usize as u64);
											t490 = idc24d06265ef9807(l, lid0, t484, t496, t489);
										}
										let t497: R<1> = R([vmvnq_u32(t490[0])]);
										t485 = R([vbslq_u32(t484[0], t497[0], t485[0])]);
									}
									let t498: R<1> = R([vandq_u32(t475[0], t485[0])]);
									{
										let t499 = x46;
										x46 = R([vsubq_u32(x46[0], t498[0])]);
									}
									let t500: R<1> = R([vandq_u32(t475[0], live[0])]);
									let t501 = idbb6018b887d2e5d(l, lid0, t500, x68.as_mut_ptr() as *const u8, 0u32);
									x69 = R([vbslq_u32(t500[0], t501[0], x69[0])]);
								}
							}
							let t502: R<1>;
							let t503 = bits(&t470);
							if t503.count_ones() <= 2 {
								let t504 = core::mem::transmute::<R<1>, [u32; 8]>(x27);
								let mut t505 = [0u32; 8];
								let mut t506 = t503;
								while t506 != 0 {
									let j = t506.trailing_zeros() as usize;
									t506 &= t506 - 1;
									let t507 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t504[j], 4u32);
									t505[j] = t507;
								}
								t502 = core::mem::transmute::<[u32; 8], R<1>>(t505);
							} else {
								let t508 = splat64(x1 as usize as u64);
								t502 = ie9dee7158312ecf0(l, lid0, t470, t508, x27, 4u32);
							}
							x70 = t502;
							let t509: R<1> = R([vmvnq_u32(x6[0])]);
							let t510 = splat(3u32);
							let t511: R<1> = R([vceqq_u32(x70[0], t510[0])]);
							let t512 = splat(4u32);
							let t513: R<1> = R([vceqq_u32(x70[0], t512[0])]);
							let t514: R<1> = R([vorrq_u32(t511[0], t513[0])]);
							let t515: R<1> = R([vandq_u32(t509[0], t514[0])]);
							let t516: R<1> = R([vandq_u32(t470[0], t515[0])]);
							{
								let t517 = x46;
								x46 = R([vsubq_u32(x46[0], t516[0])]);
							}
							x71 = id846d81a437b8c77(l, lid0, t470, x0, x1, x27, x4, x5, x28, x38, x44);
							let t518: R<1> = R([vcneq_u32(x71[0], t4[0])]);
							let t519: R<1> = R([vandq_u32(t470[0], t518[0])]);
							{
								x46 = R([vaddq_u32(x46[0], vandq_u32(t519[0], vdupq_n_u32(2)))]);
							}
							let t520 = splat(44u32);
							let t521: R<1> = R([vaddq_u32(x27[0], t520[0])]);
							let t522 = words1(t521);
							stj_u32(t470, x71, |j| (x1 as *mut u8).add(t522[j] as usize * 1));
							let t523: R<1> = R([vcneq_u32(x71[0], t4[0])]);
							let mut t524 = Z1;
							let t525: R<1> = R([vandq_u32(t470[0], t523[0])]);
							let t526: R<1> = R([vbicq_u32(t470[0], t523[0])]);
							{
								let t527 = splat(1u32);
								t524 = R([vbslq_u32(t525[0], t527[0], t524[0])]);
							}
							{
								t524 = R([vbslq_u32(t526[0], t4[0], t524[0])]);
							}
							let t528 = splat(48u32);
							let t529: R<1> = R([vaddq_u32(x27[0], t528[0])]);
							let t530 = words1(t529);
							stj_u32(t470, t524, |j| (x1 as *mut u8).add(t530[j] as usize * 1));
							let t531 = splat(12u32);
							let t532: R<1> = R([vaddq_u32(x27[0], t531[0])]);
							let t533 = words1(t532);
							stj_u32(t470, x28, |j| (x1 as *mut u8).add(t533[j] as usize * 1));
							let t534 = splat(16u32);
							let t535: R<1> = R([vaddq_u32(x27[0], t534[0])]);
							let t536 = words1(t535);
							stj_u32(t470, x44, |j| (x1 as *mut u8).add(t536[j] as usize * 1));
							let t537 = splat(20u32);
							let t538: R<1> = R([vaddq_u32(x27[0], t537[0])]);
							let t539 = words1(t538);
							stj_u32(t470, x38, |j| (x1 as *mut u8).add(t539[j] as usize * 1));
							let t540: R<1> = R([vaddq_u32(x27[0], t0[0])]);
							let t541 = words1(t540);
							stj_u32(t470, x45, |j| (x1 as *mut u8).add(t541[j] as usize * 1));
							let t542 = splat(36u32);
							let t543: R<1> = R([vaddq_u32(x27[0], t542[0])]);
							let t544 = words1(t543);
							stj_u32(t470, x46, |j| (x1 as *mut u8).add(t544[j] as usize * 1));
							let t545 = splat(24u32);
							let t546: R<1> = R([vaddq_u32(x27[0], t545[0])]);
							let t547 = words1(t546);
							stj_u64(t470, x43, |j| (x1 as *mut u8).add(t547[j] as usize * 1));
						}
					}
					let t548: R<1> = R([vandq_u32(t149[0], live[0])]);
					let t549 = x26;
					x26 = x26.wrapping_add(1u32);
					t149 = R([vandq_u32(t149[0], live[0])]);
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

/// `k_arity`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c6ac821d056dfff(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut x1 = [0u8; 36];
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if any(&live) { core::ptr::write_bytes((x1.as_mut_ptr() as *const u8) as *mut u8, 0, 36); }
	((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(6u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(6u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(3u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u32).write_unaligned(2u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u32).write_unaligned(2u32);
	((x1.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u32).write_unaligned(6u32);
	res = ((x1.as_mut_ptr() as *const u8).wrapping_add((x0 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `pl_fold`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c7acf2c03501f02(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32) {
	let mut x11: u32 = 0;
	let mut x16: u32 = 0;
	let mut x22: u32 = 0;
	let mut x25: u32 = 0;
	let mut x31: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x15, mut x21, mut x26, mut x27, mut x28, mut x29, mut x30, mut x37] = [Z1; 15];
	let [mut x13, mut x14, mut x17, mut x18, mut x19, mut x20, mut x23, mut x24, mut x32, mut x33, mut x34, mut x35, mut x36, mut x39, mut x40] = [Z2; 15];
	let mut live = k;
	if !any(&live) { return; }
	x5 = R([vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(1712u32).wrapping_add(336u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(1712u32))]);
	let t0: R<1>;
	if (4u32) == 4u32 && ((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x1 as *const u8).add((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned()) as usize) * 1);
		t0 = R(core::array::from_fn(|r| vld1q_u32((t1 as *const u32).add(8 * r))));
	} else {
		let mut t2 = Z1;
		if ((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t3 = (x1 as *const u8).add((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned()) as usize) * 1);
			let t4 = (4u32 as usize) * 1;
			t2 = ldj_u32(|j| t3.add(j * t4) as *const u8);
		} else {
			let t5: R<1> = R([vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t6 = ix_on(live, t5);
			t2 = ld_u32(x1 as *const u8, t6, 1);
		}
		t0 = t2;
	}
	x6 = t0;
	let t7 = splat(416u32);
	let t8: R<1> = R([vaddq_u32(x5[0], t7[0])]);
	let t9 = Z1;
	let t10 = words1(t8);
	stj_u32(live, t9, |j| (x3 as *mut u8).add(t10[j] as usize * 1));
	let t11 = splat(16u32);
	let t12: R<1> = R([vaddq_u32(x6[0], t11[0])]);
	let t13 = ix_on(live, t12);
	x7 = ld_u32(x1 as *const u8, t13, 1);
	let t14 = splat(20u32);
	let t15: R<1> = R([vaddq_u32(x6[0], t14[0])]);
	let t16 = ix_on(live, t15);
	x8 = ld_u32(x1 as *const u8, t16, 1);
	let t17 = splat(36u32);
	let t18: R<1> = R([vaddq_u32(x6[0], t17[0])]);
	let t19 = ix_on(live, t18);
	x9 = ld_u32(x1 as *const u8, t19, 1);
	let t20 = splat(24u32);
	let t21: R<1> = R([vaddq_u32(x6[0], t20[0])]);
	let t22 = ix_on(live, t21);
	x10 = ld_u32(x1 as *const u8, t22, 1);
	let t23 = i631489da2ee5162f(l, lid0, live, x8);
	let t24: R<1> = R([vmvnq_u32(t23[0])]);
	let t25: R<1> = R([vmulq_u32(t20[0], x9[0])]);
	let t26 = splat(2560u32);
	let t27: R<1> = R([vaddq_u32(t26[0], t25[0])]);
	let t28 = splat(12u32);
	let t29: R<1> = R([vaddq_u32(t27[0], t28[0])]);
	let t30 = ix_on(live, t29);
	let t31 = ld_u32(x1 as *const u8, t30, 1);
	let t32: R<1> = R([vcneq_u32(t31[0], t9[0])]);
	let t33: R<1> = R([vorrq_u32(t24[0], t32[0])]);
	let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
	{
		live = R([vbicq_u32(live[0], t34[0])]);
	}
	if any(&live) {
		let t35 = iota(x4);
		let t36 = i7af4fe25c3c521f2(l, lid0, live, x0, x1, x2, x3, t35, x6);
		let t37 = iota(0u32);
		let t38 = ix_on(live, t37);
		let t39 = ld_u32((t36.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t38, 128);
		let t40: R<1> = R([vceqq_u32(t39[0], t9[0])]);
		let t41: R<1> = R([vandq_u32(live[0], t40[0])]);
		{
			live = R([vbicq_u32(live[0], t41[0])]);
		}
		if any(&live) {
			let t42 = i7891e1f8175390e0(l, lid0, live, x3, x5, 0u32);
			x12 = ne64(t42, splat64(0u64));
			x13 = i7891e1f8175390e0(l, lid0, live, x3, x5, 1u32);
			x14 = splat64(0u64);
			let t43 = splat(48u32);
			x15 = R([vaddq_u32(x6[0], t43[0])]);
			x16 = 0u32;
			let mut t44 = live;
			loop {
				let t45 = splat(x16);
				let t46: R<1> = R([vcltq_u32(t45[0], x10[0])]);
				let t47 = splat(if x16 < 64u32 { u32::MAX } else { 0 });
				let t48: R<1> = R([vandq_u32(t46[0], t47[0])]);
				t44 = R([vandq_u32(t44[0], t48[0])]);
				if !any(&t44) { break; }
				let t49: R<2>;
				let t50 = bits(&t44);
				if t50.count_ones() <= 2 {
					let t51 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut t52 = [0u32; 16];
					let mut t53 = t50;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = i5d2c3ac378cf3c07(l, lid0, splat(u32::MAX), x3, t51[j], x16);
						let t55: u64 = t54;
						t52[j] = t55 as u32;
						t52[8 + j] = (t55 >> 32) as u32;
					}
					t49 = core::mem::transmute::<[u32; 16], R<2>>(t52);
				} else {
					t49 = i7891e1f8175390e0(l, lid0, t44, x3, x5, x16);
				}
				x17 = t49;
				let t56 = splat(680u32);
				let t57: R<1> = R([vaddq_u32(x5[0], t56[0])]);
				let t58 = splat(4u32.wrapping_mul(x16));
				let t59: R<1> = R([vaddq_u32(t57[0], t58[0])]);
				let t60 = ix_on(t44, t59);
				let t61 = ld_u32(x3 as *const u8, t60, 1);
				x18 = cat_w(lo(t61), Z1);
				let t62 = lt64(splat64(0u64), x17);
				let t63: R<1> = R([vandq_u32(t44[0], t62[0])]);
				if any(&t63) {
					let t64 = x17 + x18;
					let t65: R<2>;
					let t66 = bits(&t63);
					if t66.count_ones() <= 2 {
						let t67 = core::mem::transmute::<R<2>, [u32; 16]>(x14);
						let t68 = core::mem::transmute::<R<2>, [u32; 16]>(t64);
						let mut t69 = [0u32; 16];
						let mut t70 = t66;
						while t70 != 0 {
							let j = t70.trailing_zeros() as usize;
							t70 &= t70 - 1;
							let t71 = ic48619a771d6bc6f(l, lid0, splat(u32::MAX), (t67[8 + j] as u64) << 32 | t67[j] as u64, (t68[8 + j] as u64) << 32 | t68[j] as u64);
							let t72: u64 = t71;
							t69[j] = t72 as u32;
							t69[8 + j] = (t72 >> 32) as u32;
						}
						t65 = core::mem::transmute::<[u32; 16], R<2>>(t69);
					} else {
						t65 = ifb0ed58d024ed8fa(l, lid0, t63, x14, t64);
					}
					x14 = R(core::array::from_fn(|r| vbslq_u32(t63[0], t65[r], x14[r])));
					let t73: R<1> = R([vaddq_u32(x15[0], t11[0])]);
					let t74 = ix_on(t63, t73);
					let t75 = ld_u32(x1 as *const u8, t74, 1);
					x19 = sx64(t75);
					let t76: R<1> = R([vaddq_u32(x15[0], t14[0])]);
					let t77 = ix_on(t63, t76);
					let t78 = ld_u32(x1 as *const u8, t77, 1);
					x20 = sx64(t78);
					let t79 = splat(4294967295u32);
					x21 = t79;
					x22 = 0u32;
					let mut t80 = t63;
					loop {
						let t81 = ix_on(t80, t37);
						let t82 = ld_u32((t36.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t81, 128);
						let t83 = splat(x22);
						let t84: R<1> = R([vcltq_u32(t83[0], t82[0])]);
						let t85: R<1> = R([vceqq_u32(x21[0], t79[0])]);
						let t86: R<1> = R([vandq_u32(t84[0], t85[0])]);
						t80 = R([vandq_u32(t80[0], t86[0])]);
						if !any(&t80) { break; }
						let t87 = splat64(x1 as usize as u64);
						let t88 = splat(x22);
						let t89 = i2402dc71617e3cf6(l, lid0, t80, x0, t87, (t36.as_ptr() as *const u8).wrapping_add(72u64 as usize), 0u32, t88);
						let t90 = splat64(x1 as usize as u64);
						let t91 = (t36.as_ptr() as *const u8).wrapping_add(72u64 as usize);
						iac3cce3a38bdc323(l, lid0, t80, x0, t90, t91, 0u32, t89, &mut x23, &mut x24);
						let t92 = eq64(x23, x19);
						let t93 = eq64(x24, x20);
						let t94: R<1> = R([vandq_u32(t92[0], t93[0])]);
						let t95: R<1> = R([vandq_u32(t80[0], t94[0])]);
						{
							let t96 = splat(x22);
							x21 = R([vbslq_u32(t95[0], t96[0], x21[0])]);
						}
						let t97: R<1> = R([vandq_u32(t80[0], live[0])]);
						let t98 = x22;
						x22 = x22.wrapping_add(1u32);
					}
					let t99: R<1> = R([vcneq_u32(x21[0], t79[0])]);
					let t100: R<1> = R([vandq_u32(t63[0], t99[0])]);
					if any(&t100) {
						let t101: R<2>;
						let t102 = bits(&t100);
						if t102.count_ones() <= 2 {
							let t103 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
							let mut t104 = [0u32; 16];
							let mut t105 = t102;
							while t105 != 0 {
								let j = t105.trailing_zeros() as usize;
								t105 &= t105 - 1;
								let t106 = i5d2c3ac378cf3c07(l, lid0, splat(u32::MAX), x3, t103[j], x16.wrapping_add(1u32));
								let t107: u64 = t106;
								t104[j] = t107 as u32;
								t104[8 + j] = (t107 >> 32) as u32;
							}
							t101 = core::mem::transmute::<[u32; 16], R<2>>(t104);
						} else {
							t101 = i7891e1f8175390e0(l, lid0, t100, x3, x5, x16.wrapping_add(1u32));
						}
						let t108: R<2>;
						let t109 = bits(&t100);
						if t109.count_ones() <= 2 {
							let t110 = core::mem::transmute::<R<2>, [u32; 16]>(t101);
							let mut t111 = [0u32; 16];
							let mut t112 = t109;
							while t112 != 0 {
								let j = t112.trailing_zeros() as usize;
								t112 &= t112 - 1;
								let t113 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t110[8 + j] as u64) << 32 | t110[j] as u64, 65536u64);
								let t114: u64 = t113;
								t111[j] = t114 as u32;
								t111[8 + j] = (t114 >> 32) as u32;
							}
							t108 = core::mem::transmute::<[u32; 16], R<2>>(t111);
						} else {
							let t115 = splat64(65536u64);
							t108 = i10d091c8a05d7d02(l, lid0, t100, t101, t115);
						}
						let (mut t116xl, mut t116xh, mut t116yl, mut t116yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
						vst1q_u32(t116xl.as_mut_ptr().add(0), t108[0]); vst1q_u32(t116xh.as_mut_ptr().add(0), t108[1]); vst1q_u32(t116yl.as_mut_ptr().add(0), x17[0]); vst1q_u32(t116yh.as_mut_ptr().add(0), x17[1]);
						for j in 0..8 { let q = (((t116xh[j] as u64) << 32 | t116xl[j] as u64) as u64).checked_div(((t116yh[j] as u64) << 32 | t116yl[j] as u64) as u64).unwrap_or(0) as u64; t116xl[j] = q as u32; t116xh[j] = (q >> 32) as u32; }
						let t117: R<1> = R([vld1q_u32(t116xl.as_ptr().add(0))]);
						let t118: R<1> = R([vld1q_u32(t116xh.as_ptr().add(0))]);
						let t119 = cat_w(t117, t118);
						let t120 = splat(936u32);
						let t121: R<1> = R([vaddq_u32(x5[0], t120[0])]);
						let t122 = splat(8u32);
						let t123: R<1> = R([vmulq_u32(t122[0], x21[0])]);
						let t124: R<1> = R([vaddq_u32(t121[0], t123[0])]);
						let t125 = words1(t124);
						stj_u64(t100, t119, |j| (x3 as *mut u8).add(t125[j] as usize * 1));
						let t126 = splat(28u32);
						let t127: R<1> = R([vaddq_u32(x15[0], t126[0])]);
						let t128 = ix_on(t100, t127);
						let t129 = ld_u32(x1 as *const u8, t128, 1);
						let t130: R<1> = R([vaddq_u32(x15[0], t28[0])]);
						let t131 = ix_on(t100, t130);
						let t132 = ld_u32(x1 as *const u8, t131, 1);
						let t133 = splat(234881024u32);
						let t134: R<1> = R([vandq_u32(t132[0], t133[0])]);
						let t135: R<1> = R([vcneq_u32(t134[0], t9[0])]);
						let mut t136 = Z1;
						let t137: R<1> = R([vandq_u32(t100[0], t135[0])]);
						let t138: R<1> = R([vbicq_u32(t100[0], t135[0])]);
						{
							let t139 = splat(2147483648u32);
							t136 = R([vbslq_u32(t137[0], t139[0], t136[0])]);
						}
						{
							t136 = R([vbslq_u32(t138[0], t9[0], t136[0])]);
						}
						let t140: R<1> = R([vorrq_u32(t129[0], t136[0])]);
						let t141 = splat(1448u32);
						let t142: R<1> = R([vaddq_u32(x5[0], t141[0])]);
						let t143 = splat(4u32);
						let t144: R<1> = R([vmulq_u32(t143[0], x21[0])]);
						let t145: R<1> = R([vaddq_u32(t142[0], t144[0])]);
						let t146 = words1(t145);
						stj_u32(t100, t140, |j| (x3 as *mut u8).add(t146[j] as usize * 1));
					}
				}
				let t147 = splat(8u32);
				let t148: R<1> = R([vaddq_u32(x15[0], t147[0])]);
				let t149 = ix_on(t44, t148);
				let t150 = ld_u32(x1 as *const u8, t149, 1);
				let t151 = splat(4u32);
				let t152: R<1> = R([vmulq_u32(t151[0], t150[0])]);
				let t153: R<1> = R([vaddq_u32(t147[0], t152[0])]);
				let t154: R<1> = R([vmulq_u32(t151[0], t153[0])]);
				x15 = R([vaddq_u32(x15[0], t154[0])]);
				let t155: R<1> = R([vandq_u32(t44[0], live[0])]);
				let t156 = x16;
				x16 = x16.wrapping_add(1u32);
			}
			x25 = 0u32;
			let mut t157 = live;
			loop {
				let t158 = splat(1u32);
				let t159: R<1> = R([vaddq_u32(x10[0], t158[0])]);
				let t160 = splat(x25);
				let t161: R<1> = R([vcltq_u32(t160[0], t159[0])]);
				let t162 = splat(if x25 < 64u32 { u32::MAX } else { 0 });
				let t163: R<1> = R([vandq_u32(t161[0], t162[0])]);
				t157 = R([vandq_u32(t157[0], t163[0])]);
				if !any(&t157) { break; }
				let t164 = splat(424u32);
				let t165: R<1> = R([vaddq_u32(x5[0], t164[0])]);
				let t166 = splat(4u32.wrapping_mul(x25));
				let t167: R<1> = R([vaddq_u32(t165[0], t166[0])]);
				let t168 = words1(t167);
				stj_u32(t157, t9, |j| (x3 as *mut u8).add(t168[j] as usize * 1));
				let t169 = splat(680u32);
				let t170: R<1> = R([vaddq_u32(x5[0], t169[0])]);
				let t171 = splat(4u32.wrapping_mul(x25));
				let t172: R<1> = R([vaddq_u32(t170[0], t171[0])]);
				let t173 = words1(t172);
				stj_u32(t157, t9, |j| (x3 as *mut u8).add(t173[j] as usize * 1));
				let t174: R<1> = R([vandq_u32(t157[0], live[0])]);
				let t175 = x25;
				x25 = x25.wrapping_add(1u32);
			}
			let t176: R<1> = R([vandq_u32(live[0], x12[0])]);
			{
				let t177: R<1> = R([x13[0]]);
				let t178 = splat(420u32);
				let t179: R<1> = R([vaddq_u32(x5[0], t178[0])]);
				let t180 = words1(t179);
				stj_u32(t176, t177, |j| (x3 as *mut u8).add(t180[j] as usize * 1));
				let t181 = splat(408u32);
				let t182: R<1> = R([vaddq_u32(x5[0], t181[0])]);
				let t183 = words1(t182);
				stj_u64(t176, x14, |j| (x3 as *mut u8).add(t183[j] as usize * 1));
			}
			let t184: R<1> = R([vaddq_u32(x5[0], t11[0])]);
			let t185 = ix_on(live, t184);
			x26 = ld_u32(x3 as *const u8, t185, 1);
			x27 = t9;
			let t186: R<1> = R([vceqq_u32(x26[0], t9[0])]);
			let t187: R<1> = R([vandq_u32(live[0], t186[0])]);
			if any(&t187) {
				x28 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				let t188 = splat(4294967295u32);
				let t189: R<1> = R([vcneq_u32(x7[0], t188[0])]);
				let t190: R<1> = R([vandq_u32(t187[0], t189[0])]);
				if any(&t190) {
					let t191 = t36.as_ptr() as *const u8;
					let t192 = if515d2c7d84ff812(l, lid0, t190, x0, t191, 0u32, x7, &mut x29, &mut x30);
					let t193: R<1> = R([vcneq_u32(t192[0], t188[0])]);
					let t194: R<1> = R([vcneq_u32(x30[0], t188[0])]);
					let t195: R<1> = R([vandq_u32(t193[0], t194[0])]);
					let t196: R<1> = R([vcneq_u32(x30[0], x29[0])]);
					let t197: R<1> = R([vandq_u32(t195[0], t196[0])]);
					x28 = R([vbslq_u32(t190[0], t197[0], x28[0])]);
				}
				x31 = 0u32;
				let mut t198 = t187;
				loop {
					let t199 = ix_on(t198, t37);
					let t200 = ld_u32((t36.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t199, 128);
					let t201 = splat(x31);
					let t202: R<1> = R([vcltq_u32(t201[0], t200[0])]);
					let t203: R<1> = R([vmvnq_u32(x28[0])]);
					let t204: R<1> = R([vandq_u32(t202[0], t203[0])]);
					t198 = R([vandq_u32(t198[0], t204[0])]);
					if !any(&t198) { break; }
					let t205 = splat(x31);
					let t206: R<1> = R([vcneq_u32(t205[0], x7[0])]);
					let t207: R<1> = R([vandq_u32(t198[0], t206[0])]);
					let mut t208: R<1> = t206;
					if any(&t207) {
						let t209 = splat(x31);
						let t210 = ifa96581282ccd82c(l, lid0, t207, x0, t36.as_ptr() as *const u8, 0u32, t209);
						t208 = R([vbslq_u32(t207[0], t210[0], t208[0])]);
					}
					let t211: R<1> = R([vandq_u32(t198[0], t208[0])]);
					let mut t212: R<1> = t208;
					if any(&t211) {
						let t213 = i06d21ca2ded58e40(l, lid0, t211, x0, t36.as_ptr() as *const u8, 0u32, x31);
						let t214 = lt64(splat64(0u64), t213);
						t212 = R([vbslq_u32(t211[0], t214[0], t212[0])]);
					}
					x28 = R([vbslq_u32(t198[0], t212[0], x28[0])]);
					let t215: R<1> = R([vandq_u32(t198[0], live[0])]);
					let t216 = x31;
					x31 = x31.wrapping_add(1u32);
				}
				let t217: R<1> = R([vandq_u32(t187[0], x28[0])]);
				{
					let t218 = splat(1u32);
					x27 = R([vbslq_u32(t217[0], t218[0], x27[0])]);
				}
			}
			let t219: R<1> = R([vbicq_u32(live[0], t186[0])]);
			if any(&t219) {
				let t220 = splat(4u32);
				let t221: R<1> = R([vcneq_u32(x26[0], t220[0])]);
				let t222: R<1> = R([vandq_u32(t219[0], t221[0])]);
				if any(&t222) {
					let t223 = splat(408u32);
					let t224: R<1> = R([vaddq_u32(x5[0], t223[0])]);
					let t225 = ix_on(t222, t224);
					x32 = ld_u64(x3 as *const u8, t225, 1);
					let t226: R<1> = R([vaddq_u32(x5[0], t9[0])]);
					let t227 = ix_on(t222, t226);
					x33 = ld_u64(x3 as *const u8, t227, 1);
					let t228 = splat(420u32);
					let t229: R<1> = R([vaddq_u32(x5[0], t228[0])]);
					let t230 = ix_on(t222, t229);
					let t231 = ld_u32(x3 as *const u8, t230, 1);
					x34 = cat_w(lo(t231), Z1);
					let t232 = lt64(splat64(1u64), x34);
					let mut t233 = Z2;
					let t234: R<1> = R([vandq_u32(t222[0], t232[0])]);
					let t235: R<1> = R([vbicq_u32(t222[0], t232[0])]);
					{
						t233 = R(core::array::from_fn(|r| vbslq_u32(t234[0], x34[r], t233[r])));
					}
					{
						let t236 = splat64(1u64);
						t233 = R(core::array::from_fn(|r| vbslq_u32(t235[0], t236[r], t233[r])));
					}
					let t237: R<2>;
					let t238 = bits(&t222);
					if t238.count_ones() <= 2 {
						let t239 = core::mem::transmute::<R<2>, [u32; 16]>(x33);
						let t240 = core::mem::transmute::<R<2>, [u32; 16]>(t233);
						let mut t241 = [0u32; 16];
						let mut t242 = t238;
						while t242 != 0 {
							let j = t242.trailing_zeros() as usize;
							t242 &= t242 - 1;
							let t243 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t239[8 + j] as u64) << 32 | t239[j] as u64, (t240[8 + j] as u64) << 32 | t240[j] as u64);
							let t244: u64 = t243;
							t241[j] = t244 as u32;
							t241[8 + j] = (t244 >> 32) as u32;
						}
						t237 = core::mem::transmute::<[u32; 16], R<2>>(t241);
					} else {
						t237 = i10d091c8a05d7d02(l, lid0, t222, x33, t233);
					}
					x35 = t237;
					let t245 = lt64(splat64(1u64), x32);
					let mut t246 = Z2;
					let t247: R<1> = R([vandq_u32(t222[0], t245[0])]);
					let t248: R<1> = R([vbicq_u32(t222[0], t245[0])]);
					{
						t246 = R(core::array::from_fn(|r| vbslq_u32(t247[0], x32[r], t246[r])));
					}
					{
						let t249 = splat64(1u64);
						t246 = R(core::array::from_fn(|r| vbslq_u32(t248[0], t249[r], t246[r])));
					}
					x36 = t246;
					x37 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x38 = 0u32;
					let mut t250 = t222;
					loop {
						let t251 = ix_on(t250, t37);
						let t252 = ld_u32((t36.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t251, 128);
						let t253 = splat(x38);
						let t254: R<1> = R([vcltq_u32(t253[0], t252[0])]);
						t250 = R([vandq_u32(t250[0], t254[0])]);
						if !any(&t250) { break; }
						let mut t255 = Z1;
						let t256 = splat(x38);
						let t257 = ifa96581282ccd82c(l, lid0, t250, x0, t36.as_ptr() as *const u8, 0u32, t256);
						let t258: R<1> = R([vmvnq_u32(t257[0])]);
						let t259: R<1> = R([vandq_u32(t250[0], t258[0])]);
						if any(&t259) {
							t255 = R([vorrq_u32(t255[0], t259[0])]);
						}
						let t260: R<1> = R([vbicq_u32(vandq_u32(t250[0], live[0]), t255[0])]);
						if any(&t260) {
							let t261 = splat(152u32);
							let t262: R<1> = R([vaddq_u32(x5[0], t261[0])]);
							let t263 = splat(4u32.wrapping_mul(x38));
							let t264: R<1> = R([vaddq_u32(t262[0], t263[0])]);
							let t265 = ix_on(t260, t264);
							let t266 = ld_u32(x3 as *const u8, t265, 1);
							x39 = cat_w(lo(t266), Z1);
							x40 = i06d21ca2ded58e40(l, lid0, t260, x0, t36.as_ptr() as *const u8, 0u32, x38);
							let t267 = lt64(splat64(0u64), x39);
							let t268 = lt64(x39, x40);
							let t269: R<1> = R([vandq_u32(t267[0], t268[0])]);
							let t270: R<1> = R([vandq_u32(t260[0], t269[0])]);
							{
								let t271: R<2>;
								let t272 = bits(&t270);
								if t272.count_ones() <= 2 {
									let t273 = core::mem::transmute::<R<2>, [u32; 16]>(x36);
									let t274 = core::mem::transmute::<R<2>, [u32; 16]>(x40);
									let mut t275 = [0u32; 16];
									let mut t276 = t272;
									while t276 != 0 {
										let j = t276.trailing_zeros() as usize;
										t276 &= t276 - 1;
										let t277 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t273[8 + j] as u64) << 32 | t273[j] as u64, (t274[8 + j] as u64) << 32 | t274[j] as u64);
										let t278: u64 = t277;
										t275[j] = t278 as u32;
										t275[8 + j] = (t278 >> 32) as u32;
									}
									t271 = core::mem::transmute::<[u32; 16], R<2>>(t275);
								} else {
									t271 = i10d091c8a05d7d02(l, lid0, t270, x36, x40);
								}
								let (mut t279xl, mut t279xh, mut t279yl, mut t279yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
								vst1q_u32(t279xl.as_mut_ptr().add(0), t271[0]); vst1q_u32(t279xh.as_mut_ptr().add(0), t271[1]); vst1q_u32(t279yl.as_mut_ptr().add(0), x39[0]); vst1q_u32(t279yh.as_mut_ptr().add(0), x39[1]);
								for j in 0..8 { let q = (((t279xh[j] as u64) << 32 | t279xl[j] as u64) as u64).checked_div(((t279yh[j] as u64) << 32 | t279yl[j] as u64) as u64).unwrap_or(0) as u64; t279xl[j] = q as u32; t279xh[j] = (q >> 32) as u32; }
								let t280: R<1> = R([vld1q_u32(t279xl.as_ptr().add(0))]);
								let t281: R<1> = R([vld1q_u32(t279xh.as_ptr().add(0))]);
								let t282 = cat_w(t280, t281);
								x36 = R(core::array::from_fn(|r| vbslq_u32(t270[0], t282[r], x36[r])));
							}
							let t283 = eq64(x32, splat64(0u64));
							let t284 = splat(88u32);
							let t285: R<1> = R([vaddq_u32(x5[0], t284[0])]);
							let t286 = splat(x38);
							let t287: R<1> = R([vaddq_u32(t285[0], t286[0])]);
							let t288 = ix_on(t260, t287);
							let t289 = ld_u8(x3 as *const u8, t288, 1);
							let t290: R<1> = R([vcneq_u32(t289[0], t9[0])]);
							let t291: R<1> = R([vandq_u32(t283[0], t290[0])]);
							let t292 = lt64(splat64(1u64), x39);
							let mut t293 = Z2;
							let t294: R<1> = R([vandq_u32(t260[0], t292[0])]);
							let t295: R<1> = R([vbicq_u32(t260[0], t292[0])]);
							{
								t293 = R(core::array::from_fn(|r| vbslq_u32(t294[0], x39[r], t293[r])));
							}
							{
								let t296 = splat64(1u64);
								t293 = R(core::array::from_fn(|r| vbslq_u32(t295[0], t296[r], t293[r])));
							}
							let t297 = splat64(2u64) * t293;
							let t298 = ge64(x40, t297);
							let t299: R<1> = R([vandq_u32(t291[0], t298[0])]);
							let t300: R<1> = R([vandq_u32(t260[0], t299[0])]);
							{
								let t301 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x37 = R([vbslq_u32(t300[0], t301[0], x37[0])]);
							}
						}
						let t302: R<1> = R([vandq_u32(t250[0], live[0])]);
						let t303 = x38;
						x38 = x38.wrapping_add(1u32);
					}
					let t304: R<1> = R([vandq_u32(t222[0], x12[0])]);
					let mut t305: R<1> = x12;
					if any(&t304) {
						let t306 = lt64(x35, splat64(250u64));
						let t307 = ge64(x32, splat64(250u64));
						let t308: R<1> = R([vandq_u32(t306[0], t307[0])]);
						let t309: R<1> = R([vbicq_u32(t304[0], t308[0])]);
						let mut t310: R<1> = t308;
						if any(&t309) {
							let t311: R<2>;
							let t312 = bits(&t309);
							if t312.count_ones() <= 2 {
								let t313 = core::mem::transmute::<R<2>, [u32; 16]>(x35);
								let mut t314 = [0u32; 16];
								let mut t315 = t312;
								while t315 != 0 {
									let j = t315.trailing_zeros() as usize;
									t315 &= t315 - 1;
									let t316 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), 8u64, (t313[8 + j] as u64) << 32 | t313[j] as u64);
									let t317: u64 = t316;
									t314[j] = t317 as u32;
									t314[8 + j] = (t317 >> 32) as u32;
								}
								t311 = core::mem::transmute::<[u32; 16], R<2>>(t314);
							} else {
								let t318 = splat64(8u64);
								t311 = i10d091c8a05d7d02(l, lid0, t309, t318, x35);
							}
							let t319 = lt64(t311, x32);
							t310 = R([vbslq_u32(t309[0], t319[0], t310[0])]);
						}
						t305 = R([vbslq_u32(t304[0], t310[0], t305[0])]);
					}
					let t320: R<1> = R([vandq_u32(t222[0], t305[0])]);
					{
						let t321 = splat(2u32);
						x27 = R([vbslq_u32(t320[0], t321[0], x27[0])]);
					}
					let t322: R<1> = R([vbicq_u32(t222[0], t305[0])]);
					{
						let t323 = ge64(x36, splat64(250u64));
						let t324: R<1> = R([vorrq_u32(t323[0], x37[0])]);
						let t325: R<1> = R([vandq_u32(t322[0], t324[0])]);
						{
							let t326 = splat(1u32);
							x27 = R([vbslq_u32(t325[0], t326[0], x27[0])]);
						}
					}
				}
			}
			let t327: R<1> = R([vaddq_u32(x5[0], t7[0])]);
			let t328 = words1(t327);
			stj_u32(live, x27, |j| (x3 as *mut u8).add(t328[j] as usize * 1));
		}
	}
}

/// `state_first`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c94d58bc34f72eb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: R<2>) -> R<1> {
	let mut x4 = [[0u8; 208]; 8];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	let t1 = splat(x1);
	let t2 = i2f205a375607f2a6(l, lid0, live, t0, t1, x2, x3);
	let t3 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t3[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	res = idbb6018b887d2e5d(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
	return res;
}

/// `wv_mode`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ca75d114274558d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<1>) -> R<2> {
	let [mut x5, mut x6, mut x7, mut x8, mut x9] = [Z1; 5];
	let [mut x4, mut x10, mut x11] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 144);
	let t2 = addrs_w(x4, live);
	x5 = i1501218a68f73c85(l, lid0, live, x4, x3);
	x6 = i603cbd761f180792(l, lid0, live, x1);
	let t3 = Z1;
	x7 = i76407ef7fb0397e1(l, lid0, live, x3, t3);
	let t4 = i8923314ba697ade8(l, lid0, live, x4, x7);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	let mut t6: R<1> = t4;
	if any(&t5) {
		let t7 = i955b552218aee6a0(l, lid0, t5, x0b, x0i, x1, x2, x7);
		let t8 = ne64(t7, x2);
		t6 = R([vbslq_u32(t5[0], t8[0], t6[0])]);
	}
	let t9: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		let t10 = splat64(0u64.wrapping_shl(32u64 as u32));
		res = R(core::array::from_fn(|r| vbslq_u32(t9[0], t10[r], res[r])));
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		let t11 = splat(6u32);
		let t12: R<1> = R([vceqq_u32(x5[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(live[0], t12[0])]);
		{
			let t14 = splat64(1u64.wrapping_shl(32u64 as u32));
			res = R(core::array::from_fn(|r| vbslq_u32(t13[0], t14[r], res[r])));
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		if any(&live) {
			let t15 = splat(2u32);
			let t16: R<1> = R([vceqq_u32(x5[0], t15[0])]);
			let mut t17 = Z1;
			let t18: R<1> = R([vandq_u32(live[0], t16[0])]);
			let t19: R<1> = R([vbicq_u32(live[0], t16[0])]);
			{
				let t20 = splat(3u32);
				t17 = R([vbslq_u32(t18[0], t20[0], t17[0])]);
			}
			{
				let t21 = splat(3u32);
				let t22: R<1> = R([vceqq_u32(x5[0], t21[0])]);
				let mut t23 = Z1;
				let t24: R<1> = R([vandq_u32(t19[0], t22[0])]);
				let t25: R<1> = R([vbicq_u32(t19[0], t22[0])]);
				{
					t23 = R([vbslq_u32(t24[0], t15[0], t23[0])]);
				}
				{
					let t26 = splat(1u32);
					t23 = R([vbslq_u32(t25[0], t26[0], t23[0])]);
				}
				t17 = R([vbslq_u32(t19[0], t23[0], t17[0])]);
			}
			let t27: R<1>;
			let t28 = bits(&live);
			if t28.count_ones() <= 2 {
				let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(t17);
				let mut t31 = [0u32; 8];
				let mut t32 = t28;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t29[j], t30[j]);
					t31[j] = t33;
				}
				t27 = core::mem::transmute::<[u32; 8], R<1>>(t31);
			} else {
				t27 = i76407ef7fb0397e1(l, lid0, live, x3, t17);
			}
			x8 = t27;
			let t34: R<1>;
			let t35 = bits(&live);
			if t35.count_ones() <= 2 {
				let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t37 = [0u32; 8];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t36[j], 1u32);
					t37[j] = t39;
				}
				t34 = core::mem::transmute::<[u32; 8], R<1>>(t37);
			} else {
				let t40 = splat(1u32);
				t34 = i76407ef7fb0397e1(l, lid0, live, x3, t40);
			}
			x9 = t34;
			let t41: R<1>;
			let t42 = bits(&live);
			if t42.count_ones() <= 2 {
				let t43 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
				let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
				let mut t45 = [0u32; 8];
				let mut t46 = t42;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = id042711a209e12bd(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j]);
					t45[j] = if t47 { u32::MAX } else { 0 };
				}
				t41 = core::mem::transmute::<[u32; 8], R<1>>(t45);
			} else {
				t41 = i8923314ba697ade8(l, lid0, live, x4, x8);
			}
			let t48: R<1> = R([vandq_u32(live[0], t41[0])]);
			if any(&t48) {
				x10 = i955b552218aee6a0(l, lid0, t48, x0b, x0i, x1, x2, x8);
				let t49 = lt64s(x10, splat64(0i64 as u64));
				let t50: R<1> = R([x6[0]]);
				let t51 = ge64s(x10, cat_w(t50, Z1));
				let t52: R<1> = R([vorrq_u32(t49[0], t51[0])]);
				let t53: R<1> = R([vandq_u32(t48[0], t52[0])]);
				{
					let t54 = splat64(0u64.wrapping_shl(32u64 as u32));
					res = R(core::array::from_fn(|r| vbslq_u32(t53[0], t54[r], res[r])));
					live = R([vbicq_u32(live[0], t53[0])]);
				}
				let t55: R<1> = R([vandq_u32(t48[0], live[0])]);
				if any(&t55) {
					let t56 = splat64(1u64.wrapping_shl(32u64 as u32)) | x10;
					res = R(core::array::from_fn(|r| vbslq_u32(t55[0], t56[r], res[r])));
					live = R([vbicq_u32(live[0], t55[0])]);
				}
			}
			if any(&live) {
				let t57: R<1> = R([vceqq_u32(x5[0], t15[0])]);
				let t58 = splat(3u32);
				let t59: R<1> = R([vceqq_u32(x5[0], t58[0])]);
				let t60: R<1> = R([vorrq_u32(t57[0], t59[0])]);
				let t61: R<1> = R([vandq_u32(live[0], t60[0])]);
				let mut t62: R<1> = t60;
				if any(&t61) {
					let t63: R<1>;
					let t64 = bits(&t61);
					if t64.count_ones() <= 2 {
						let t65 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
						let t66 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
						let mut t67 = [0u32; 8];
						let mut t68 = t64;
						while t68 != 0 {
							let j = t68.trailing_zeros() as usize;
							t68 &= t68 - 1;
							let t69 = id042711a209e12bd(l, lid0, splat(u32::MAX), ((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j]);
							t67[j] = if t69 { u32::MAX } else { 0 };
						}
						t63 = core::mem::transmute::<[u32; 8], R<1>>(t67);
					} else {
						t63 = i8923314ba697ade8(l, lid0, t61, x4, x9);
					}
					t62 = R([vbslq_u32(t61[0], t63[0], t62[0])]);
				}
				let t70: R<1> = R([vandq_u32(live[0], t62[0])]);
				if any(&t70) {
					x11 = i955b552218aee6a0(l, lid0, t70, x0b, x0i, x1, x2, x9);
					let t71 = lt64s(x11, splat64(0i64 as u64));
					let t72: R<1> = R([x6[0]]);
					let t73 = ge64s(x11, cat_w(t72, Z1));
					let t74: R<1> = R([vorrq_u32(t71[0], t73[0])]);
					let t75: R<1> = R([vandq_u32(t70[0], t74[0])]);
					{
						let t76 = splat64(0u64.wrapping_shl(32u64 as u32));
						res = R(core::array::from_fn(|r| vbslq_u32(t75[0], t76[r], res[r])));
						live = R([vbicq_u32(live[0], t75[0])]);
					}
					let t77: R<1> = R([vandq_u32(t70[0], live[0])]);
					if any(&t77) {
						let t78 = splat64(2u64.wrapping_shl(32u64 as u32)) | x11;
						res = R(core::array::from_fn(|r| vbslq_u32(t77[0], t78[r], res[r])));
						live = R([vbicq_u32(live[0], t77[0])]);
					}
				}
				if any(&live) {
					let t79: R<1> = R([vceqq_u32(x6[0], t3[0])]);
					let mut t80 = Z1;
					let t81: R<1> = R([vandq_u32(live[0], t79[0])]);
					let t82: R<1> = R([vbicq_u32(live[0], t79[0])]);
					{
						t80 = R([vbslq_u32(t81[0], t3[0], t80[0])]);
					}
					{
						t80 = R([vbslq_u32(t82[0], t58[0], t80[0])]);
					}
					let t83: R<1> = R([t80[0]]);
					let t84 = shl64(cat_w(t83, Z1), 32u64 as u32);
					res = R(core::array::from_fn(|r| vbslq_u32(live[0], t84[r], res[r])));
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `wv_rhead`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4cc054573dd6d17e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(a0 as usize as u64);
	let t1 = i5fc9e3d704c246fd(l, lid0, live, t0, x1, 4u32);
	let t2 = splat(4294967295u32);
	let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5: R<1>;
		let t6 = bits(&t4);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t8 = [0u32; 8];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i096e30986a79374c(l, lid0, splat(u32::MAX), a0, t7[j], 2u32);
				t8[j] = t10;
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			t5 = i5fc9e3d704c246fd(l, lid0, t4, t0, x1, 2u32);
		}
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t11: R<1>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 8];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i1f502b1cead83b08(l, lid0, splat(u32::MAX), x0.wrapping_add(40usize));
				t13[j] = if t15 { u32::MAX } else { 0 };
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			let t16 = i1f502b1cead83b08(l, lid0, live, x0.wrapping_add(40usize));
			t11 = splat(if t16 { u32::MAX } else { 0 });
		}
		let t17: R<1> = R([vmvnq_u32(t11[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		if any(&t18) {
			let t19: R<1>;
			let t20 = bits(&t18);
			if t20.count_ones() <= 2 {
				let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t22 = [0u32; 8];
				let mut t23 = t20;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i096e30986a79374c(l, lid0, splat(u32::MAX), a0, t21[j], 3u32);
					t22[j] = t24;
				}
				t19 = core::mem::transmute::<[u32; 8], R<1>>(t22);
			} else {
				t19 = i5fc9e3d704c246fd(l, lid0, t18, t0, x1, 3u32);
			}
			res = R([vbslq_u32(t18[0], t19[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			let t25: R<1>;
			let t26 = bits(&live);
			if t26.count_ones() <= 2 {
				let t27 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let t28 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t30 = [0u32; 8];
				let mut t31 = t26;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = i470b51067f3ebedb(l, lid0, splat(u32::MAX), a0, t27[j], t28[j], t29[j] as i32);
					t30[j] = t32;
				}
				t25 = core::mem::transmute::<[u32; 8], R<1>>(t30);
			} else {
				t25 = i6f8c143ff36b8025(l, lid0, live, t0, x1, x2, x3);
			}
			res = R([vbslq_u32(live[0], t25[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `clif_f16_end_of`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ce7fc3f2b7fd128(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = iff269e26c8f9e34e(l, lid0, live, x0, x1, x2);
	res = iee3a3e14b9716773(l, lid0, live, x0, x1, x2, t0);
	return res;
}

/// `change_rows_change_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ce8aae76d67fdb1(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_f16_start`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ce8cec11fe88405(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i4f52d341ecedc41c(l, lid0, live, x0, x1, x2);
	let t1 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = lda_u32(t1, live);
	res = idac1e0f63776b4cc(l, lid0, live, t0, t2);
	return res;
}

/// `i128_max`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d053d48d59f3043(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 16]; 8] {
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	let t0 = i372f517e2ef7337d(l, lid0, live, x0b, x0i, x1b, x1i);
	let t1 = i927d5541c11323ba(l, lid0, live, t0, x1b, x1i, x0b, x0i);
	for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `rec_a`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d3fc0f9a8c091bd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(88usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(x1.wrapping_mul(a1).wrapping_add(x2).wrapping_mul(6u32).wrapping_add(x3).wrapping_mul(64u32));
	return res;
}

/// `ch_loc_src`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d7abf1f3b9c786e(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_shr(8u32 as u32) & 255u32;
	return res;
}

/// `clif_rows_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d811ae6bb673851(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13] = [Z1; 11];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x3 = t0;
	x4 = t0;
	x3 = x1;
	x4 = x2;
	let t1 = splat(24u32);
	let t2: R<1> = R([vaddq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([t2[0]]);
	let t4 = x0 + cat_w(t3, Z1);
	x5 = lda_u32(t4, live);
	x6 = x5;
	x7 = R([vaddq_u32(x3[0], t1[0])]);
	let t5 = splat(18446744073709551608u64 as u32);
	x8 = R([vandq_u32(x7[0], t5[0])]);
	let t6 = splat(8u32);
	x9 = R([vmulq_u32(x6[0], t6[0])]);
	x10 = R([vaddq_u32(x8[0], x9[0])]);
	x11 = x4;
	let t7 = splat(776u32);
	x12 = R([vmulq_u32(x11[0], t7[0])]);
	x13 = R([vaddq_u32(x10[0], x12[0])]);
	res = x13;
	return res;
}

/// `consolidate_stats_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d8159478b43d0c5(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i5a061f7614d159da(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i5a061f7614d159da(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wave_filter_write_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d8f865f7f255006(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = if352d85262c0d3d9(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if352d85262c0d3d9(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `plan_lines_fold_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d975ea4e7f4692f(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = (t0.wrapping_add(484usize) as *const u32).read_unaligned();
	return res;
}

/// `wv_within`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d9ba929ec6415ba(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<1>) {
	let [mut x5, mut x6, mut x7, mut x8] = [Z1; 4];
	let [mut x9, mut x10] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x4[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4: R<1>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
				let t9 = i007c3db79376a3eb(l, lid0, splat(u32::MAX), t8);
				t6[j] = if t9 { u32::MAX } else { 0 };
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			t4 = ieabbe3a138990a32(l, lid0, t2, x0b.wrapping_add(40u64 as usize), x0i);
		}
		t3 = R([vbslq_u32(t2[0], t4[0], t3[0])]);
	}
	let t10: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t10) {
		let t11 = iota(x0i);
		let t12 = ix_on(t10, t11);
		let t13 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t12, 144);
		let t14: R<1>;
		let t15 = bits(&t10);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<2>, [u32; 16]>(t13);
			let t17 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t18 = [0u32; 8];
			let mut t19 = t15;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t16[8 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, t17[j], 1u32);
				t18[j] = t20;
			}
			t14 = core::mem::transmute::<[u32; 8], R<1>>(t18);
		} else {
			t14 = i5fc9e3d704c246fd(l, lid0, t10, t13, x3, 1u32);
		}
		let t21 = splat(1u32);
		let t22: R<1> = R([vsubq_u32(t14[0], t21[0])]);
		let t23 = ix_on(t10, t11);
		let t24 = ld_u32(x0b.wrapping_add(40u64 as usize).wrapping_add(48u64 as usize) as *const u8, t23, 144);
		let t25 = bits(&t10);
		if t25.count_ones() <= 2 {
			let t26 = core::mem::transmute::<R<1>, [u32; 8]>(t22);
			let t27 = core::mem::transmute::<R<1>, [u32; 8]>(t24);
			let mut t28 = t25;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				i8c62707096ea8a73(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t26[j], 9223372036854775808u64 as i64, ((t27[j] as usize).wrapping_mul(1) as u64) as i64);
			}
		} else {
			let t29 = splat64((9223372036854775808u64 as i64) as u64);
			let t30 = cat_w(lo(t24), Z1);
			ia45b7671c8a4e10f(l, lid0, t10, x1b, x1i, t22, t29, t30);
		}
		live = R([vbicq_u32(live[0], t10[0])]);
	}
	if any(&live) {
		let t31 = iota(x0i);
		let t32 = ix_on(live, t31);
		let t33 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t32, 144);
		let t34 = ia6494cf3d58179a2(l, lid0, live, t33, x2, &mut x5, &mut x6, &mut x7);
		let t35: R<1> = R([vmvnq_u32(t34[0])]);
		let t36: R<1> = R([vandq_u32(live[0], t35[0])]);
		{
			live = R([vbicq_u32(live[0], t36[0])]);
		}
		if any(&live) {
			let t37 = ix_on(live, t31);
			let t38 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t37, 144);
			x8 = i7c5854f00846a4b7(l, lid0, live, t38, x3, x7);
			let t39: R<1> = R([vceqq_u32(x8[0], t0[0])]);
			let t40: R<1> = R([vandq_u32(live[0], t39[0])]);
			{
				live = R([vbicq_u32(live[0], t40[0])]);
			}
			if any(&live) {
				let t41 = ix_on(live, t31);
				let t42 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t41, 144);
				let t43 = splat(12u32);
				let t44: R<1> = R([vaddq_u32(x5[0], t43[0])]);
				let t45: R<1> = R([t44[0]]);
				let t46 = t42 + cat_w(t45, Z1);
				let t47 = lda_u32(t46, live);
				let t48 = splat(255u32);
				let t49: R<1> = R([vandq_u32(t47[0], t48[0])]);
				let t50 = Z1;
				let t51: R<1> = R([vceqq_u32(x6[0], t50[0])]);
				let t52 = splat(1u32);
				let t53: R<1> = R([vsubq_u32(t52[0], x6[0])]);
				let t54 = i76407ef7fb0397e1(l, lid0, live, x5, t53);
				let t55 = i10d413978a115913(l, lid0, live, x0b, x0i, t54);
				i3ad7537c39e82121(l, lid0, live, t49, t51, t55, &mut x9, &mut x10);
				ia45b7671c8a4e10f(l, lid0, live, x1b, x1i, x8, x9, x10);
			}
		}
	}
}

/// `src_item`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4de264f04be4aa27(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 80]; 8] {
	let mut x4 = [[0u8; 80]; 8];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 312);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t3, 312);
	let t5 = i8606449c724b172b(l, lid0, live, t2, t4);
	let t6 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t7 = live;
	loop {
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = R([vandq_u32(t7[0], t8[0])]);
		if !any(&t7) { break; }
		let t9 = iota(0u32);
		let t10 = ix_on(t7, t9);
		let t11 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t10, 80);
		let t12 = ix_on(t7, t9);
		let t13 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t12, 80);
		x6 = R([vsubq_u32(t11[0], t13[0])]);
		let t14: R<1>;
		let t15 = bits(&t7);
		if t15.count_ones() <= 2 {
			let mut t16 = [0u32; 8];
			let mut t17 = t15;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t19 = iee711960cdf35c4e(l, lid0, splat(u32::MAX), t18);
				t16[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 8], R<1>>(t16);
		} else {
			t14 = i509417f24d424a76(l, lid0, t7, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t14;
		let t20: R<1> = R([vaddq_u32(x6[0], x7[0])]);
		let t21: R<1> = R([vcltq_u32(x1[0], t20[0])]);
		let t22 = ix_on(t7, t0);
		let t23 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t22, 312);
		let t24 = splat(x5.wrapping_add(1u32));
		let t25: R<1> = R([vceqq_u32(t24[0], t23[0])]);
		let t26: R<1> = R([vorrq_u32(t21[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t7[0], t26[0])]);
		if any(&t27) {
			let t28: R<1> = R([vcgeq_u32(x1[0], x6[0])]);
			(*x3) = R([vbslq_u32(t27[0], t28[0], (*x3)[0])]);
			let mut t29 = Z1;
			let t30: R<1> = R([vandq_u32(t27[0], (*x3)[0])]);
			let t31: R<1> = R([vbicq_u32(t27[0], (*x3)[0])]);
			if any(&t30) {
				let t32 = ix_on(t30, t9);
				let t33 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t32, 80);
				let t34 = ix_on(t30, t9);
				let t35 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t34, 80);
				let t36: R<1>;
				let t37 = bits(&t30);
				if t37.count_ones() <= 2 {
					let t38 = core::mem::transmute::<R<2>, [u32; 16]>(t35);
					let mut t39 = [0u32; 8];
					let mut t40 = t37;
					while t40 != 0 {
						let j = t40.trailing_zeros() as usize;
						t40 &= t40 - 1;
						let t41 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8);
						t39[j] = t41;
					}
					t36 = core::mem::transmute::<[u32; 8], R<1>>(t39);
				} else {
					t36 = i802454d4e888592b(l, lid0, t30, t35);
				}
				let t42: R<1> = R([vaddq_u32(t36[0], x1[0])]);
				let t43: R<1> = R([vsubq_u32(t42[0], x6[0])]);
				let t44: R<2>;
				let t45 = bits(&t30);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<2>, [u32; 16]>(t33);
					let t47 = core::mem::transmute::<R<1>, [u32; 8]>(t43);
					let mut t48 = [0u32; 16];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], 1u32);
						t48[j] = vgetq_lane_u32::<0>(t50[0]);
						t48[8 + j] = vgetq_lane_u32::<0>(t50[1]);
					}
					t44 = core::mem::transmute::<[u32; 16], R<2>>(t48);
				} else {
					let t51 = splat(1u32);
					t44 = i8662c43f4e55a1aa(l, lid0, t30, t33, t43, t51);
				}
				let t52: R<1> = R([t44[0]]);
				t29 = R([vbslq_u32(t30[0], t52[0], t29[0])]);
			}
			if any(&t31) {
				let t53 = ix_on(t31, t9);
				let t54 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t53, 80);
				let t55: R<1> = R([vaddq_u32(t54[0], x1[0])]);
				t29 = R([vbslq_u32(t31[0], t55[0], t29[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t27[0], t29[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let t56 = core::mem::transmute::<R<1>, [u32; 8]>(t27);
			for j in 0..8 { if t56[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t27[0])]);
		}
		let t57: R<1> = R([vandq_u32(t7[0], live[0])]);
		if any(&t57) {
			let t58: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x1 = R([vsubq_u32(x1[0], t58[0])]);
			let t59 = ix_on(t57, t0);
			let t60 = ld_u64(x0b as *const u8, t59, 312);
			let t61 = ix_on(t57, t9);
			let t62 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t61, 80);
			let t63 = i8606449c724b172b(l, lid0, t57, t60, t62);
			let t64 = core::mem::transmute::<R<1>, [u32; 8]>(t57);
			for j in 0..8 { if t64[j] != 0 { core::ptr::copy(((t63.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t65: R<1> = R([vandq_u32(t7[0], live[0])]);
		let t66 = x5;
		x5 = x5.wrapping_add(1u32);
		t7 = R([vandq_u32(t7[0], live[0])]);
	}
	res
}

/// `house_probe_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e08250c9b31b211(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `own_live`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e0b300a0bb2f78c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3b: *const u8, x3i: u32, x4: R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x6 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i339977a5a530a9c8(l, lid0, live, x3b, x3i, x4);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x5 = i6916e5a333186ecc(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5: R<1> = R([vcneq_u32(x6[0], x2[0])]);
			t4 = R([vandq_u32(t4[0], t5[0])]);
			if !any(&t4) { break; }
			let t6 = i8606449c724b172b(l, lid0, t4, x0, x6);
			let t7 = ia78093b078aa8657(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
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

/// `sk_group_add_own`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e15ffb22f3a2fc5(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, arg8: *const u8) {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x12: bool = false;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x11 = Z1;
	let [mut x10, mut x13] = [Z2; 2];
	let mut live = splat(u32::MAX);
	x6 = i089732c819d78a5d(l, lid0, splat(u32::MAX), x1);
	x7 = 0u32;
	loop {
		if !(x7 < x6) { break; }
		x8 = x3.wrapping_add(x7);
		x9 = (x0.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
		let t0 = iota(x8);
		let t1 = splat(x6);
		let t2: R<1> = R([vcltq_u32(t0[0], t1[0])]);
		let mut t3 = Z2;
		let t4: R<1> = R([vmvnq_u32(t2[0])]);
		if any(&t2) {
			let t5 = splat(x2);
			let t6 = i0319e7a4dc5add49(l, lid0, t2, x1, t0, t5);
			t3 = R(core::array::from_fn(|r| vbslq_u32(t2[0], t6[r], t3[r])));
		}
		{
			let t7 = splat64(0i64 as u64);
			t3 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], t3[r])));
		}
		x10 = t3;
		let mut t8 = splat(if x9 == 3u32 { u32::MAX } else { 0 });
		if !(((x9) == (3u32))) {
			let mut t9 = splat(if x9 == 1u32 { u32::MAX } else { 0 });
			if (((x9) == (1u32))) {
				let t10 = splat(x6);
				let t11: R<1> = R([vcgeq_u32(t0[0], t10[0])]);
				let t12: R<1> = R([vmvnq_u32(t11[0])]);
				let mut t13: R<1> = t11;
				if any(&t12) {
					let t14: R<1>;
					let t15 = bits(&t12);
					if t15.count_ones() <= 2 {
						let t16 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
						let mut t17 = [0u32; 8];
						let mut t18 = t15;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19 = i59dd0bb06de017a5(l, lid0, splat(u32::MAX), x0, ((t16[8 + j] as u64) << 32 | t16[j] as u64) as i64);
							t17[j] = t19;
						}
						t14 = core::mem::transmute::<[u32; 8], R<1>>(t17);
					} else {
						t14 = ifc23fee657993e91(l, lid0, t12, x0, x10);
					}
					let t20 = splat(4294967295u32);
					let t21: R<1> = R([vcneq_u32(t14[0], t20[0])]);
					t13 = R([vbslq_u32(t12[0], t21[0], t13[0])]);
				}
				t9 = t13;
			}
			t8 = t9;
		}
		x11 = t8;
		let mut t22 = Z1;
		let t23: R<1> = R([vmvnq_u32(x11[0])]);
		{
			let t24 = splat(1u32);
			t22 = R([vbslq_u32(x11[0], t24[0], t22[0])]);
		}
		{
			let t25 = Z1;
			t22 = R([vbslq_u32(t23[0], t25[0], t22[0])]);
		}
		let t26 = i6bb0a54df7032608(l, lid0, splat(u32::MAX), t22, x3, x4, arg8);
		let t27 = splat(t26);
		let t28 = ia87517d7e8824567(l, lid0, splat(u32::MAX), t27, x3, arg8);
		x12 = t28 != 0u32;
		if x12 {
			let t29 = splat(x6);
			let t30: R<1> = R([vcltq_u32(t0[0], t29[0])]);
			let mut t31 = Z2;
			let t32: R<1> = R([vmvnq_u32(t30[0])]);
			if any(&t30) {
				let t33 = i20aac5d7a28eb9b8(l, lid0, t30, x0, x10);
				t31 = R(core::array::from_fn(|r| vbslq_u32(t30[0], t33[r], t31[r])));
			}
			{
				let t34 = splat64(0u64);
				t31 = R(core::array::from_fn(|r| vbslq_u32(t32[0], t34[r], t31[r])));
			}
			x13 = t31;
			let t35 = splat(65535u32);
			let t36: R<1> = R([vandq_u32(x13[0], t35[0])]);
			x14 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), t36, x3, x4, arg8);
			let t37 = shr64(x13, 16u64 as u32);
			let t38: R<1> = R([t37[0]]);
			x15 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), t38, x3, x4, arg8);
			let t39 = eq64(x13, splat64(1u64));
			let mut t40 = Z1;
			let t41: R<1> = R([vmvnq_u32(t39[0])]);
			{
				let t42 = splat(1u32);
				t40 = R([vbslq_u32(t39[0], t42[0], t40[0])]);
			}
			{
				let t43 = Z1;
				t40 = R([vbslq_u32(t41[0], t43[0], t40[0])]);
			}
			x16 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), t40, x3, x4, arg8);
			if (((x3) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x3) as u64) || ((0u32) as u64) > ((x3) as u64 + 7))) {
			} else {
				let t44 = iota(x3);
				let t45 = Z1;
				let t46: R<1> = R([vceqq_u32(t44[0], t45[0])]);
				let t47: R<1> = R([vandq_u32(live[0], t46[0])]);
				{
					let t48: u32;
					if (((x6).wrapping_sub(x7)) < (x4)) {
						t48 = x6.wrapping_sub(x7);
					} else {
						t48 = x4;
					}
					if any(&t47) { (x0 as *mut u64).write_unaligned((x0 as *const u64).read_unaligned().wrapping_add(t48 as u64)); }
					if ((x9) == (1u32)) {
						if any(&t47) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add((x14 as u64).wrapping_add((x15 as u64).wrapping_shl(16u64 as u32)))); }
						if any(&t47) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(x16 as u64)); }
					}
				}
			}
		} else {
			let t49 = iota(x3);
			let t50 = Z1;
			let t51: R<1> = R([vceqq_u32(t49[0], t50[0])]);
			if any(&t51) {
				let t52: u32;
				if (((x6).wrapping_sub(x7)) < (x4)) {
					t52 = x6;
				} else {
					t52 = x7.wrapping_add(x4);
				}
				i00f66dd1650e2dbe(l, lid0, t51, x0, x1, x2, x7, t52);
			}
		}
		i1524a186ede64168(l, lid0, splat(u32::MAX));
		x7 = x7.wrapping_add(x4);
	}
}

/// `k0_pass_docs_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e4e09772ec9ec45(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i57debe07090db760(l, lid0, live, arg0, x2);
	res = iedeb8262966b3b5c(l, lid0, live, t0);
	return res;
}

/// `fx_checked_here`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e503677a2c387a7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(52usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(5u32);
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4 = splat(4u32);
	let t5: R<1> = R([vmulq_u32(t4[0], t3[0])]);
	let t6 = splat(480u32);
	let t7: R<1> = R([vaddq_u32(t6[0], t5[0])]);
	let t8 = ix_on(live, t7);
	x2 = ld_u32(a0 as *const u8, t8, 1);
	let mut t9: bool = a1 == 4u32;
	if t9 {
		t9 = a2 == 1u32;
	}
	if t9 {
		let t10 = splat(1u32);
		let t11: R<1> = R([vceqq_u32(x2[0], t10[0])]);
		let t12: R<1> = R([vmulq_u32(t0[0], x1[0])]);
		let t13: R<1> = R([vaddq_u32(t12[0], t4[0])]);
		let t14: R<1> = R([vmulq_u32(t4[0], t13[0])]);
		let t15: R<1> = R([vaddq_u32(t6[0], t14[0])]);
		let t16 = ix_on(live, t15);
		let t17 = ld_u32(a0 as *const u8, t16, 1);
		let t18 = splat(a3);
		let t19: R<1> = R([vceqq_u32(t17[0], t18[0])]);
		res = R([vandq_u32(t11[0], t19[0])]);
		return res;
	}
	if ((a1) == (4u32)) {
		let t20 = splat(3u32);
		res = R([vceqq_u32(x2[0], t20[0])]);
		return res;
	}
	if ((a1) == (5u32)) {
		res = R([vceqq_u32(x2[0], t0[0])]);
		return res;
	}
	let t21 = Z1;
	res = R([vceqq_u32(x2[0], t21[0])]);
	return res;
}

/// `st_side`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e7f85ed6c92bde8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5: R<1> = R([vshlq_u32(t4[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t6 = splat(255u32);
	res = R([vandq_u32(t5[0], t6[0])]);
	return res;
}

