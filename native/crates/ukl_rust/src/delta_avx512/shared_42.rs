//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_analyse`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5fd1d9351a2f030(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<2>, x5: R<2>, x6: R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x9 = [[0u8; 208]; 16];
	let mut x18 = [[0u8; 208]; 16];
	let mut x41 = [[0u8; 208]; 16];
	let mut x47 = [[0u8; 208]; 16];
	let mut x54 = [[0u8; 208]; 16];
	let mut x59 = [[0u8; 208]; 16];
	let mut x64 = [[0u8; 208]; 16];
	let mut x66 = [[0u8; 208]; 16];
	let mut x68 = [[0u8; 208]; 16];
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
		let t5 = i9e732bb0c433a34c(l, lid0, live, x0, x4, x5);
		let t6 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
		x10 = i73db4e1a9f328985(l, lid0, live, x9.as_mut_ptr() as *const u8, 0u32);
		let mut t7 = live;
		loop {
			let t8 = splat(4294967295u32);
			let t9: R<1> = R([vcneq_u32(x10[0], t8[0])]);
			t7 = R([vandq_u32(t7[0], t9[0])]);
			if !any(&t7) { break; }
			let t10 = x8;
			x8 = R([vsubq_u32(x8[0], t7[0])]);
			let t11: R<1> = R([vandq_u32(t7[0], live[0])]);
			x10 = i73db4e1a9f328985(l, lid0, t11, x9.as_mut_ptr() as *const u8, 0u32);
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
			x11 = i8f0a5f94d9f4c15f(l, lid0, live, x0, x4, x5, 1i32 != 0, t16, t16);
			let mut t17 = live;
			loop {
				let t18 = splat(4294967295u32);
				let t19: R<1> = R([vcneq_u32(x11[0], t18[0])]);
				t17 = R([vandq_u32(t17[0], t19[0])]);
				if !any(&t17) { break; }
				let mut t20 = Z1;
				x12 = i7d19448374910ed6(l, lid0, t17, x0, x11);
				x13 = i4482cd6f36c0d1a2(l, lid0, t17, x0, x11);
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
					let t30 = ibb1f684c5def415d(l, lid0, t28, x0, t29, x11);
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
								let mut t39 = [0u32; 32];
								let mut t40 = t38;
								while t40 != 0 {
									let j = t40.trailing_zeros() as usize;
									t40 &= t40 - 1;
									let t41 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 29u32.wrapping_add(x15));
									let t42: u64 = t41 as u64;
									t39[j] = t42 as u32;
									t39[16 + j] = (t42 >> 32) as u32;
								}
								t37 = core::mem::transmute::<[u32; 32], R<2>>(t39);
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
									let mut t49 = [0u32; 32];
									let mut t50 = t48;
									while t50 != 0 {
										let j = t50.trailing_zeros() as usize;
										t50 &= t50 - 1;
										let t51 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 29u32.wrapping_add(x15));
										let t52: u64 = t51 as u64;
										t49[j] = t52 as u32;
										t49[16 + j] = (t52 >> 32) as u32;
									}
									t47 = core::mem::transmute::<[u32; 32], R<2>>(t49);
								} else {
									let t53 = i33c18fc931fb820f(l, lid0, t45, x1, 29u32.wrapping_add(x15));
									t47 = splat64(t53 as u64);
								}
								let t54 = splat64(a1 as usize as u64);
								let t55 = splat(a0);
								let t56 = splat(5u32);
								let t57 = i35c2d45e0abb7129(l, lid0, t45, t54, t55, x11, t56);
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
				let t103 = i7d19448374910ed6(l, lid0, t102, x0, x11);
				let t104 = i4482cd6f36c0d1a2(l, lid0, t102, x0, x11);
				let t105 = i8f0a5f94d9f4c15f(l, lid0, t102, x0, x4, x5, 0i32 != 0, t103, t104);
				x11 = R([vbslq_u32(t102[0], t105[0], x11[0])]);
				t17 = R([vandq_u32(t17[0], live[0])]);
			}
			if any(&live) {
				let t106 = splat64(0u64);
				x17 = R(core::array::from_fn(|r| vbslq_u32(live[0], t106[r], x17[r])));
				let t107 = i9e732bb0c433a34c(l, lid0, live, x0, x4, x5);
				let t108 = core::mem::transmute::<R<1>, [u32; 16]>(live);
				for j in 0..16 { if t108[j] != 0 { core::ptr::copy(((t107.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x18.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
				let t109 = i73db4e1a9f328985(l, lid0, live, x18.as_mut_ptr() as *const u8, 0u32);
				x19 = R([vbslq_u32(live[0], t109[0], x19[0])]);
				let mut t110 = live;
				loop {
					let t111 = splat(4294967295u32);
					let t112: R<1> = R([vcneq_u32(x19[0], t111[0])]);
					t110 = R([vandq_u32(t110[0], t112[0])]);
					if !any(&t110) { break; }
					let mut t113 = Z1;
					x20 = i7d19448374910ed6(l, lid0, t110, x0, x19);
					x21 = i4482cd6f36c0d1a2(l, lid0, t110, x0, x19);
					let t114 = ge64s(x21, splat64(0i64 as u64));
					let t115: R<1> = R([vbicq_u32(t110[0], t114[0])]);
					let mut t116: R<1> = t114;
					if any(&t115) {
						let t117 = splat64(x1 as usize as u64);
						let t118 = ibb1f684c5def415d(l, lid0, t115, x0, t117, x19);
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
						x24 = ibecb21b3fae94846(l, lid0, t120, x0, x4, x5, x20, x21);
						let mut t121 = t120;
						loop {
							let t122 = splat(x23);
							let t123: R<1> = R([vcltq_u32(t122[0], x24[0])]);
							let t124: R<1> = R([vandq_u32(t123[0], x22[0])]);
							t121 = R([vandq_u32(t121[0], t124[0])]);
							if !any(&t121) { break; }
							let t125 = splat64(x1 as usize as u64);
							let t126 = splat(x23);
							let t127 = i64bc1c7bca73450e(l, lid0, t121, x0, t125, x4, x5, x19, t126, &mut x25);
							let t128 = splat(1u32);
							let t129: R<1> = R([vceqq_u32(t127[0], t128[0])]);
							let t130: R<1> = R([vandq_u32(t121[0], t129[0])]);
							let mut t131: R<1> = t129;
							if any(&t130) {
								let t132 = iac89ea73da467496(l, lid0, t130, x0, x1, x4, x5, x25);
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
					let t142 = i73db4e1a9f328985(l, lid0, t141, x18.as_mut_ptr() as *const u8, 0u32);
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
						let t150 = core::mem::transmute::<R<1>, [u32; 16]>(x27);
						let mut t151 = [0u32; 32];
						let mut t152 = t149;
						while t152 != 0 {
							let j = t152.trailing_zeros() as usize;
							t152 &= t152 - 1;
							let t153 = ic749f2aafec7a6e5(l, lid0, splat(u32::MAX), x1, t150[j]);
							let t154: u64 = t153 as u64;
							t151[j] = t154 as u32;
							t151[16 + j] = (t154 >> 32) as u32;
						}
						t148 = core::mem::transmute::<[u32; 32], R<2>>(t151);
					} else {
						let t155 = splat64(x1 as usize as u64);
						t148 = i8349fdfae9a40bd4(l, lid0, t143, t155, x27);
					}
					x29 = t148;
					x30 = i8f0a5f94d9f4c15f(l, lid0, t143, x0, x4, x5, 1i32 != 0, t16, t16);
					let mut t156 = t143;
					loop {
						let t157 = splat(4294967295u32);
						let t158: R<1> = R([vcneq_u32(x30[0], t157[0])]);
						t156 = R([vandq_u32(t156[0], t158[0])]);
						if !any(&t156) { break; }
						let mut t159 = Z1;
						x31 = i7d19448374910ed6(l, lid0, t156, x0, x30);
						x32 = i4482cd6f36c0d1a2(l, lid0, t156, x0, x30);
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
							x34 = ibecb21b3fae94846(l, lid0, t164, x0, x4, x5, x31, x32);
							let mut t165 = t164;
							loop {
								let t166 = splat(x33);
								let t167: R<1> = R([vcltq_u32(t166[0], x34[0])]);
								t165 = R([vandq_u32(t165[0], t167[0])]);
								if !any(&t165) { break; }
								let mut t168 = Z1;
								let t169 = splat64(x1 as usize as u64);
								let t170 = splat(x33);
								let t171 = i64bc1c7bca73450e(l, lid0, t165, x0, t169, x4, x5, x30, t170, &mut x35);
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
												let t183 = core::mem::transmute::<R<1>, [u32; 16]>(x27);
												let mut t184 = [0u32; 32];
												let mut t185 = t182;
												while t185 != 0 {
													let j = t185.trailing_zeros() as usize;
													t185 &= t185 - 1;
													let t186 = ib6f5ad8b632b4f82(l, lid0, splat(u32::MAX), x1, t183[j], x37);
													let t187: u64 = t186 as u64;
													t184[j] = t187 as u32;
													t184[16 + j] = (t187 >> 32) as u32;
												}
												t181 = core::mem::transmute::<[u32; 32], R<2>>(t184);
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
										let t195 = ia897256240629e25(l, lid0, t193, x0, x4, x5, x29, x35);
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
						let t215 = i7d19448374910ed6(l, lid0, t214, x0, x30);
						let t216 = i4482cd6f36c0d1a2(l, lid0, t214, x0, x30);
						let t217 = i8f0a5f94d9f4c15f(l, lid0, t214, x0, x4, x5, 0i32 != 0, t215, t216);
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
							let t222 = i9e732bb0c433a34c(l, lid0, t219, x0, x4, x5);
							let t223 = core::mem::transmute::<R<1>, [u32; 16]>(t219);
							for j in 0..16 { if t223[j] != 0 { core::ptr::copy(((t222.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x41.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							x42 = i73db4e1a9f328985(l, lid0, t219, x41.as_mut_ptr() as *const u8, 0u32);
							let mut t224 = t219;
							loop {
								let t225 = splat(4294967295u32);
								let t226: R<1> = R([vcneq_u32(x42[0], t225[0])]);
								let t227: R<1> = R([vmvnq_u32(x40[0])]);
								let t228: R<1> = R([vandq_u32(t226[0], t227[0])]);
								t224 = R([vandq_u32(t224[0], t228[0])]);
								if !any(&t224) { break; }
								let t229 = i7d19448374910ed6(l, lid0, t224, x0, x42);
								let t230 = eq64(t229, x29);
								let t231: R<1> = R([vandq_u32(t224[0], t230[0])]);
								let mut t232: R<1> = t230;
								if any(&t231) {
									let t233 = i4482cd6f36c0d1a2(l, lid0, t231, x0, x42);
									let t234 = ge64s(t233, splat64(0i64 as u64));
									t232 = R([vbslq_u32(t231[0], t234[0], t232[0])]);
								}
								let t235: R<1> = R([vandq_u32(t224[0], t232[0])]);
								let mut t236: R<1> = t232;
								if any(&t235) {
									let t237: R<2>;
									let t238 = bits(&t235);
									if t238.count_ones() <= 2 {
										let t239 = core::mem::transmute::<R<1>, [u32; 16]>(x27);
										let mut t240 = [0u32; 32];
										let mut t241 = t238;
										while t241 != 0 {
											let j = t241.trailing_zeros() as usize;
											t241 &= t241 - 1;
											let t242 = ib6f5ad8b632b4f82(l, lid0, splat(u32::MAX), x1, t239[j], x39);
											let t243: u64 = t242 as u64;
											t240[j] = t243 as u32;
											t240[16 + j] = (t243 >> 32) as u32;
										}
										t237 = core::mem::transmute::<[u32; 32], R<2>>(t240);
									} else {
										let t244 = splat64(x1 as usize as u64);
										let t245 = splat(x39);
										t237 = if30d68ace53489cf(l, lid0, t235, t244, x27, t245);
									}
									let t246 = splat64(x1 as usize as u64);
									let t247 = i8f395e3b5ec9b59a(l, lid0, t235, x0, t246, x4, x5, x42, t237);
									t236 = R([vbslq_u32(t235[0], t247[0], t236[0])]);
								}
								x40 = R([vbslq_u32(t224[0], t236[0], x40[0])]);
								let t248: R<1> = R([vandq_u32(t224[0], live[0])]);
								let t249 = i73db4e1a9f328985(l, lid0, t248, x41.as_mut_ptr() as *const u8, 0u32);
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
							let t269 = i9e732bb0c433a34c(l, lid0, t268, x0, x4, x5);
							let t270 = core::mem::transmute::<R<1>, [u32; 16]>(t268);
							for j in 0..16 { if t270[j] != 0 { core::ptr::copy(((t269.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x47.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							x48 = i73db4e1a9f328985(l, lid0, t268, x47.as_mut_ptr() as *const u8, 0u32);
							let mut t271 = t268;
							loop {
								let t272 = splat(4294967295u32);
								let t273: R<1> = R([vcneq_u32(x48[0], t272[0])]);
								t271 = R([vandq_u32(t271[0], t273[0])]);
								if !any(&t271) { break; }
								let mut t274 = Z1;
								x49 = i7d19448374910ed6(l, lid0, t271, x0, x48);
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
												let t292 = core::mem::transmute::<R<1>, [u32; 16]>(x27);
												let mut t293 = [0u32; 32];
												let mut t294 = t291;
												while t294 != 0 {
													let j = t294.trailing_zeros() as usize;
													t294 &= t294 - 1;
													let t295 = ib6f5ad8b632b4f82(l, lid0, splat(u32::MAX), x1, t292[j], x50);
													let t296: u64 = t295 as u64;
													t293[j] = t296 as u32;
													t293[16 + j] = (t296 >> 32) as u32;
												}
												t290 = core::mem::transmute::<[u32; 32], R<2>>(t293);
											} else {
												let t297 = splat64(x1 as usize as u64);
												let t298 = splat(x50);
												t290 = if30d68ace53489cf(l, lid0, t288, t297, x27, t298);
											}
											let t299 = splat64(x1 as usize as u64);
											let t300 = ia70887a74dee8d3e(l, lid0, t288, x0, t299, x4, x5, x48, t290);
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
								let t308 = i73db4e1a9f328985(l, lid0, t307, x47.as_mut_ptr() as *const u8, 0u32);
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
									let t318 = core::mem::transmute::<R<2>, [u32; 32]>(t315);
									let mut t319 = [0u32; 16];
									let mut t320 = t317;
									while t320 != 0 {
										let j = t320.trailing_zeros() as usize;
										t320 &= t320 - 1;
										let t321 = i5cdd584c9bcaa26f(l, lid0, splat(u32::MAX), (t318[16 + j] as u64) << 32 | t318[j] as u64);
										t319[j] = t321;
									}
									t316 = core::mem::transmute::<[u32; 16], R<1>>(t319);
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
								let t326 = i9e732bb0c433a34c(l, lid0, t309, x0, x4, x5);
								let t327 = core::mem::transmute::<R<1>, [u32; 16]>(t309);
								for j in 0..16 { if t327[j] != 0 { core::ptr::copy(((t326.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x54.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
								x55 = i73db4e1a9f328985(l, lid0, t309, x54.as_mut_ptr() as *const u8, 0u32);
								let mut t328 = t309;
								loop {
									let t329: R<1> = R([vcneq_u32(x55[0], t325[0])]);
									let t330: R<1> = R([vceqq_u32(x53[0], t325[0])]);
									let t331: R<1> = R([vandq_u32(t329[0], t330[0])]);
									t328 = R([vandq_u32(t328[0], t331[0])]);
									if !any(&t328) { break; }
									let t332 = i7d19448374910ed6(l, lid0, t328, x0, x55);
									let t333: R<1> = R([x52[0]]);
									let t334 = eq64(t332, cat_w(t333, Z1));
									let t335: R<1> = R([vandq_u32(t328[0], t334[0])]);
									let mut t336: R<1> = t334;
									if any(&t335) {
										let t337 = i4482cd6f36c0d1a2(l, lid0, t335, x0, x55);
										let t338 = eq64(t337, splat64(((-1i32) as i64) as u64));
										t336 = R([vbslq_u32(t335[0], t338[0], t336[0])]);
									}
									let t339: R<1> = R([vandq_u32(t328[0], t336[0])]);
									{
										x53 = R([vbslq_u32(t339[0], x55[0], x53[0])]);
									}
									let t340: R<1> = R([vandq_u32(t328[0], live[0])]);
									let t341 = i73db4e1a9f328985(l, lid0, t340, x54.as_mut_ptr() as *const u8, 0u32);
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
									x57 = ibecb21b3fae94846(l, lid0, t344, x0, x4, x5, t345, t346);
									let mut t347 = t344;
									loop {
										let t348 = splat(x56);
										let t349: R<1> = R([vcltq_u32(t348[0], x57[0])]);
										t347 = R([vandq_u32(t347[0], t349[0])]);
										if !any(&t347) { break; }
										let mut t350 = Z1;
										let t351 = splat64(x1 as usize as u64);
										let t352 = splat(x56);
										let t353 = i64bc1c7bca73450e(l, lid0, t347, x0, t351, x4, x5, x53, t352, &mut x58);
										let t354 = splat(1u32);
										let t355: R<1> = R([vcneq_u32(t353[0], t354[0])]);
										let t356: R<1> = R([vandq_u32(t347[0], t355[0])]);
										if any(&t356) {
											t350 = R([vorrq_u32(t350[0], t356[0])]);
										}
										let t357: R<1> = R([vbicq_u32(vandq_u32(t347[0], live[0]), t350[0])]);
										if any(&t357) {
											let t358 = i9e732bb0c433a34c(l, lid0, t357, x0, x4, x5);
											let t359 = core::mem::transmute::<R<1>, [u32; 16]>(t357);
											for j in 0..16 { if t359[j] != 0 { core::ptr::copy(((t358.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x59.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
											x60 = i73db4e1a9f328985(l, lid0, t357, x59.as_mut_ptr() as *const u8, 0u32);
											let mut t360 = t357;
											loop {
												let t361: R<1> = R([vcneq_u32(x60[0], t325[0])]);
												t360 = R([vandq_u32(t360[0], t361[0])]);
												if !any(&t360) { break; }
												x61 = i7d19448374910ed6(l, lid0, t360, x0, x60);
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
													let t374 = ia70887a74dee8d3e(l, lid0, t371, x0, t373, x4, x5, x60, x58);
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
												let t380 = i73db4e1a9f328985(l, lid0, t379, x59.as_mut_ptr() as *const u8, 0u32);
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
								let t386 = i9e732bb0c433a34c(l, lid0, t383, x0, x4, x5);
								let t387 = core::mem::transmute::<R<1>, [u32; 16]>(t383);
								for j in 0..16 { if t387[j] != 0 { core::ptr::copy(((t386.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x64.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
								x65 = i73db4e1a9f328985(l, lid0, t383, x64.as_mut_ptr() as *const u8, 0u32);
								let mut t388 = t383;
								loop {
									let t389 = splat(4294967295u32);
									let t390: R<1> = R([vcneq_u32(x65[0], t389[0])]);
									let t391: R<1> = R([vmvnq_u32(x63[0])]);
									let t392: R<1> = R([vandq_u32(t390[0], t391[0])]);
									t388 = R([vandq_u32(t388[0], t392[0])]);
									if !any(&t388) { break; }
									let t393 = i4482cd6f36c0d1a2(l, lid0, t388, x0, x65);
									let t394 = lt64s(t393, splat64(0i64 as u64));
									let t395: R<1> = R([vandq_u32(t388[0], t394[0])]);
									let mut t396: R<1> = t394;
									if any(&t395) {
										let t397 = i7d19448374910ed6(l, lid0, t395, x0, x65);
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
											let t407 = core::mem::transmute::<R<1>, [u32; 16]>(x27);
											let mut t408 = [0u32; 32];
											let mut t409 = t406;
											while t409 != 0 {
												let j = t409.trailing_zeros() as usize;
												t409 &= t409 - 1;
												let t410 = ib6f5ad8b632b4f82(l, lid0, splat(u32::MAX), x1, t407[j], x62);
												let t411: u64 = t410 as u64;
												t408[j] = t411 as u32;
												t408[16 + j] = (t411 >> 32) as u32;
											}
											t405 = core::mem::transmute::<[u32; 32], R<2>>(t408);
										} else {
											let t412 = splat64(x1 as usize as u64);
											let t413 = splat(x62);
											t405 = if30d68ace53489cf(l, lid0, t403, t412, x27, t413);
										}
										let t414 = splat64(x1 as usize as u64);
										let t415 = i8f395e3b5ec9b59a(l, lid0, t403, x0, t414, x4, x5, x65, t405);
										t404 = R([vbslq_u32(t403[0], t415[0], t404[0])]);
									}
									x63 = R([vbslq_u32(t388[0], t404[0], x63[0])]);
									let t416: R<1> = R([vandq_u32(t388[0], live[0])]);
									let t417 = i73db4e1a9f328985(l, lid0, t416, x64.as_mut_ptr() as *const u8, 0u32);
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
									let t432 = i9e732bb0c433a34c(l, lid0, t431, x0, x4, x5);
									let t433 = core::mem::transmute::<R<1>, [u32; 16]>(t431);
									for j in 0..16 { if t433[j] != 0 { core::ptr::copy(((t432.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x66.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
									x67 = i73db4e1a9f328985(l, lid0, t431, x66.as_mut_ptr() as *const u8, 0u32);
									let mut t434 = t431;
									loop {
										let t435 = splat(4294967295u32);
										let t436: R<1> = R([vcneq_u32(x67[0], t435[0])]);
										t434 = R([vandq_u32(t434[0], t436[0])]);
										if !any(&t434) { break; }
										let t437 = i4482cd6f36c0d1a2(l, lid0, t434, x0, x67);
										let t438 = lt64s(t437, splat64(0i64 as u64));
										let t439: R<1> = R([vandq_u32(t434[0], t438[0])]);
										let mut t440: R<1> = t438;
										if any(&t439) {
											let t441 = i7d19448374910ed6(l, lid0, t439, x0, x67);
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
											let t451 = i35c2d45e0abb7129(l, lid0, t446, t448, t449, x67, t450);
											let t452: R<1>;
											let t453 = bits(&t446);
											if t453.count_ones() <= 2 {
												let t454 = core::mem::transmute::<R<2>, [u32; 32]>(t451);
												let mut t455 = [0u32; 16];
												let mut t456 = t453;
												while t456 != 0 {
													let j = t456.trailing_zeros() as usize;
													t456 &= t456 - 1;
													let t457 = i2010b12be95456c5(l, lid0, splat(u32::MAX), x1, ((t454[16 + j] as u64) << 32 | t454[j] as u64) as i64);
													t455[j] = if t457 { u32::MAX } else { 0 };
												}
												t452 = core::mem::transmute::<[u32; 16], R<1>>(t455);
											} else {
												let t458 = splat64(x1 as usize as u64);
												t452 = iff1fc6988d50357f(l, lid0, t446, t458, t451);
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
										let t463 = i73db4e1a9f328985(l, lid0, t462, x66.as_mut_ptr() as *const u8, 0u32);
										x67 = R([vbslq_u32(t462[0], t463[0], x67[0])]);
									}
								}
							}
						}
						let t464: R<1> = R([vbicq_u32(vandq_u32(t218[0], live[0]), t146[0])]);
						if any(&t464) {
							let t465 = i9e732bb0c433a34c(l, lid0, t464, x0, x4, x5);
							let t466 = core::mem::transmute::<R<1>, [u32; 16]>(t464);
							for j in 0..16 { if t466[j] != 0 { core::ptr::copy(((t465.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x68.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							let t467: R<1> = R([vmvnq_u32(x6[0])]);
							let t468: R<1> = R([vandq_u32(t464[0], t467[0])]);
							if any(&t468) {
								x69 = i73db4e1a9f328985(l, lid0, t468, x68.as_mut_ptr() as *const u8, 0u32);
								let mut t469 = t468;
								loop {
									let t470 = splat(4294967295u32);
									let t471: R<1> = R([vcneq_u32(x69[0], t470[0])]);
									t469 = R([vandq_u32(t469[0], t471[0])]);
									if !any(&t469) { break; }
									let t472 = i7d19448374910ed6(l, lid0, t469, x0, x69);
									let t473 = eq64(t472, x29);
									let t474: R<1> = R([vandq_u32(t469[0], t473[0])]);
									let mut t475: R<1> = t473;
									if any(&t474) {
										let t476 = i4482cd6f36c0d1a2(l, lid0, t474, x0, x69);
										let t477 = ge64s(t476, splat64(0i64 as u64));
										t475 = R([vbslq_u32(t474[0], t477[0], t475[0])]);
									}
									let t478: R<1> = R([vandq_u32(t469[0], t475[0])]);
									let mut t479: R<1> = t475;
									if any(&t478) {
										let t480 = splat64(a1 as usize as u64);
										let t481 = splat(a0);
										let t482 = splat(4u32);
										let t483 = i35c2d45e0abb7129(l, lid0, t478, t480, t481, x69, t482);
										let t484: R<1>;
										let t485 = bits(&t478);
										if t485.count_ones() <= 2 {
											let t486 = core::mem::transmute::<R<2>, [u32; 32]>(t483);
											let mut t487 = [0u32; 16];
											let mut t488 = t485;
											while t488 != 0 {
												let j = t488.trailing_zeros() as usize;
												t488 &= t488 - 1;
												let t489 = i2010b12be95456c5(l, lid0, splat(u32::MAX), x1, ((t486[16 + j] as u64) << 32 | t486[j] as u64) as i64);
												t487[j] = if t489 { u32::MAX } else { 0 };
											}
											t484 = core::mem::transmute::<[u32; 16], R<1>>(t487);
										} else {
											let t490 = splat64(x1 as usize as u64);
											t484 = iff1fc6988d50357f(l, lid0, t478, t490, t483);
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
									let t495 = i73db4e1a9f328985(l, lid0, t494, x68.as_mut_ptr() as *const u8, 0u32);
									x69 = R([vbslq_u32(t494[0], t495[0], x69[0])]);
								}
							}
							let t496: R<1>;
							let t497 = bits(&t464);
							if t497.count_ones() <= 2 {
								let t498 = core::mem::transmute::<R<1>, [u32; 16]>(x27);
								let mut t499 = [0u32; 16];
								let mut t500 = t497;
								while t500 != 0 {
									let j = t500.trailing_zeros() as usize;
									t500 &= t500 - 1;
									let t501 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t498[j], 4u32);
									t499[j] = t501;
								}
								t496 = core::mem::transmute::<[u32; 16], R<1>>(t499);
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

/// `wv_grows`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib623840651d16e8c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = eq64(x0, x1);
	let mut t1 = Z1;
	let t2: R<1> = R([vandq_u32(live[0], t0[0])]);
	let t3: R<1> = R([vbicq_u32(live[0], t0[0])]);
	{
		let t4 = Z1;
		t1 = R([vbslq_u32(t2[0], t4[0], t1[0])]);
	}
	{
		let t5 = ne64(x0, splat64(0i64 as u64));
		let mut t6 = Z1;
		let t7: R<1> = R([vandq_u32(t3[0], t5[0])]);
		let t8: R<1> = R([vbicq_u32(t3[0], t5[0])]);
		{
			let t9 = splat(1u32);
			t6 = R([vbslq_u32(t7[0], t9[0], t6[0])]);
		}
		{
			let t10 = Z1;
			t6 = R([vbslq_u32(t8[0], t10[0], t6[0])]);
		}
		let t11 = ne64(x1, splat64(0i64 as u64));
		let mut t12 = Z1;
		let t13: R<1> = R([vandq_u32(t3[0], t11[0])]);
		let t14: R<1> = R([vbicq_u32(t3[0], t11[0])]);
		{
			let t15 = splat(1u32);
			t12 = R([vbslq_u32(t13[0], t15[0], t12[0])]);
		}
		{
			let t16 = Z1;
			t12 = R([vbslq_u32(t14[0], t16[0], t12[0])]);
		}
		let t17: R<1> = R([vaddq_u32(t6[0], t12[0])]);
		t1 = R([vbslq_u32(t3[0], t17[0], t1[0])]);
	}
	res = t1;
	return res;
}

/// `src_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib63875a79549801d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 48);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 48);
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
		let t16 = ie7fffb3046c57d9b(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 48);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t22, 48);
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

/// `phase_enc`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib64449562c6acc16(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32) {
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
	let t2 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(88u64 as usize) as *const u8, t1, 192);
	let t3 = iota(x1);
	let mut t4x = [0u32; 16];
	let mut t4y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(16 * r), t2[r]); }
	for j in 0..16 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x2 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(88u64 as usize) as *const u8, t5, 192);
	let mut t7x = [0u32; 16];
	let mut t7y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t7x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(16 * r), t6[r]); }
	for j in 0..16 { t7x[j] = (t7x[j] as u32).checked_rem(t7y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t7x.as_ptr().add(0))]);
	let t8 = ix_on(live, t0);
	let t9 = ld_u64(x0b.wrapping_add(32u64 as usize).wrapping_add(16u64 as usize) as *const u8, t8, 192);
	x4 = ibc7919842fe8f80f(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, t9, x2);
	let t10 = Z1;
	let t11: R<1> = R([vceqq_u32(x4[0], t10[0])]);
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	{
		live = R([vbicq_u32(live[0], t12[0])]);
	}
	if any(&live) {
		let t13 = ix_on(live, t0);
		let t14 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(72u64 as usize) as *const u8, t13, 192);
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
		let t23 = i38c7001976501ebb(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, x2, t10, t17);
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
		x19 = i9ba738eded492048(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t10);
		x20 = ibe1f146320daeb4e(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t10, x8);
		let t33 = ix_on(live, t26);
		let t34 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t33, 32);
		let t35 = splat(1u32);
		let t36: R<1> = R([vsubq_u32(t34[0], t35[0])]);
		x21 = i9ba738eded492048(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t36);
		let t37 = ix_on(live, t26);
		let t38 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t37, 32);
		let t39: R<1> = R([vsubq_u32(t38[0], t35[0])]);
		x22 = ibe1f146320daeb4e(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t39, x8);
		x23 = R([vcgtq_u32(x6[0], t10[0])]);
		x24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		let mut t40 = Z2;
		let t41: R<1> = R([vandq_u32(live[0], x23[0])]);
		let t42: R<1> = R([vbicq_u32(live[0], x23[0])]);
		if any(&t41) {
			let t43: R<1> = R([vsubq_u32(x6[0], t35[0])]);
			let t44 = i9ba738eded492048(l, lid0, t41, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t43);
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
			let t50 = ibe1f146320daeb4e(l, lid0, t47, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t49, x8);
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
				let t57 = core::mem::transmute::<R<2>, [u32; 32]>(x19);
				let t58 = core::mem::transmute::<R<2>, [u32; 32]>(x20);
				let mut t59 = [0u32; 32];
				let mut t60 = t56;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					let t61 = iefb0112ff9c6b25b(l, lid0, splat(u32::MAX), x27, ((t57[16 + j] as u64) << 32 | t57[j] as u64) as i64, ((t58[16 + j] as u64) << 32 | t58[j] as u64) as i64);
					let t62: u64 = t61 as u64;
					t59[j] = t62 as u32;
					t59[16 + j] = (t62 >> 32) as u32;
				}
				t55 = core::mem::transmute::<[u32; 32], R<2>>(t59);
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
				let t68 = core::mem::transmute::<R<2>, [u32; 32]>(x21);
				let t69 = core::mem::transmute::<R<2>, [u32; 32]>(x22);
				let mut t70 = [0u32; 32];
				let mut t71 = t67;
				while t71 != 0 {
					let j = t71.trailing_zeros() as usize;
					t71 &= t71 - 1;
					let t72 = iefb0112ff9c6b25b(l, lid0, splat(u32::MAX), x27, ((t68[16 + j] as u64) << 32 | t68[j] as u64) as i64, ((t69[16 + j] as u64) << 32 | t69[j] as u64) as i64);
					let t73: u64 = t72 as u64;
					t70[j] = t73 as u32;
					t70[16 + j] = (t73 >> 32) as u32;
				}
				t66 = core::mem::transmute::<[u32; 32], R<2>>(t70);
			} else {
				let t74 = splat(x27);
				t66 = ie95de5869cc4d87b(l, lid0, t52, t74, x21, x22);
			}
			let t75 = ix_on(t52, t26);
			let t76 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t75, 32);
			let t77: R<2>;
			let t78 = bits(&t52);
			if t78.count_ones() <= 2 {
				let t79 = core::mem::transmute::<R<2>, [u32; 32]>(x9[t65]);
				let t80 = core::mem::transmute::<R<2>, [u32; 32]>(t66);
				let t81 = core::mem::transmute::<R<1>, [u32; 16]>(t76);
				let mut t82 = [0u32; 32];
				let mut t83 = t78;
				while t83 != 0 {
					let j = t83.trailing_zeros() as usize;
					t83 &= t83 - 1;
					let t84 = i477b64830f37bf10(l, lid0, splat(u32::MAX), ((t79[16 + j] as u64) << 32 | t79[j] as u64) as i64, ((t80[16 + j] as u64) << 32 | t80[j] as u64) as i64, t81[j]);
					let t85: u64 = t84 as u64;
					t82[j] = t85 as u32;
					t82[16 + j] = (t85 >> 32) as u32;
				}
				t77 = core::mem::transmute::<[u32; 32], R<2>>(t82);
			} else {
				t77 = i183e8f1f6f98dd0f(l, lid0, t52, x9[t65], t66, t76);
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
				let t93 = core::mem::transmute::<R<2>, [u32; 32]>(x25);
				let t94 = core::mem::transmute::<R<2>, [u32; 32]>(x26);
				let mut t95 = [0u32; 32];
				let mut t96 = t92;
				while t96 != 0 {
					let j = t96.trailing_zeros() as usize;
					t96 &= t96 - 1;
					let t97 = iefb0112ff9c6b25b(l, lid0, splat(u32::MAX), x27, ((t93[16 + j] as u64) << 32 | t93[j] as u64) as i64, ((t94[16 + j] as u64) << 32 | t94[j] as u64) as i64);
					let t98: u64 = t97 as u64;
					t95[j] = t98 as u32;
					t95[16 + j] = (t98 >> 32) as u32;
				}
				t91 = core::mem::transmute::<[u32; 32], R<2>>(t95);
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
			x29 = i9ba738eded492048(l, lid0, t112, x0b, x0i, t23.as_ptr() as *const u8, 0u32, x28);
			x30 = ibe1f146320daeb4e(l, lid0, t112, x0b, x0i, t23.as_ptr() as *const u8, 0u32, x28, x8);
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
					let t125 = core::mem::transmute::<R<2>, [u32; 32]>(x29);
					let t126 = core::mem::transmute::<R<2>, [u32; 32]>(x30);
					let mut t127 = [0u32; 32];
					let mut t128 = t124;
					while t128 != 0 {
						let j = t128.trailing_zeros() as usize;
						t128 &= t128 - 1;
						let t129 = iefb0112ff9c6b25b(l, lid0, splat(u32::MAX), x32, ((t125[16 + j] as u64) << 32 | t125[j] as u64) as i64, ((t126[16 + j] as u64) << 32 | t126[j] as u64) as i64);
						let t130: u64 = t129 as u64;
						t127[j] = t130 as u32;
						t127[16 + j] = (t130 >> 32) as u32;
					}
					t123 = core::mem::transmute::<[u32; 32], R<2>>(t127);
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
				let t158 = i5e7c29f44399daed(l, lid0, t120, x33, x9[t156], x28, x10[t157]);
				let t159 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x35_0 = x14[t159];
				let t160 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x35_8 = x16[t160];
				let t161 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x36_0 = x15[t161];
				let t162 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x36_8 = x17[t162];
				let mut t163 = [[0u8; 16]; 16];
				let t164 = core::mem::transmute::<R<2>, [u32; 32]>(x35_0);
				let t165 = core::mem::transmute::<R<2>, [u32; 32]>(x35_8);
				for j in 0..16 { (t163[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t164[16 + j] as u64) << 32 | t164[j] as u64); (t163[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t165[16 + j] as u64) << 32 | t165[j] as u64) as i64); }
				let t166 = i76a092ae3b243bfd(l, lid0, t120, t163.as_ptr() as *const u8, 0u32, t158.as_ptr() as *const u8, 0u32);
				let t167 = ix_on(t120, t26);
				x35_0 = ld_u64((t166.as_ptr() as *const u8) as *const u8, t167, 16);
				let t168 = ix_on(t120, t26);
				x35_8 = ld_u64((t166.as_ptr() as *const u8).wrapping_add(8) as *const u8, t168, 16);
				let mut t169 = [[0u8; 16]; 16];
				let t170 = core::mem::transmute::<R<2>, [u32; 32]>(x36_0);
				let t171 = core::mem::transmute::<R<2>, [u32; 32]>(x36_8);
				for j in 0..16 { (t169[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t170[16 + j] as u64) << 32 | t170[j] as u64); (t169[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t171[16 + j] as u64) << 32 | t171[j] as u64) as i64); }
				let t172 = i651cdee9560b1fbb(l, lid0, t120, t169.as_ptr() as *const u8, 0u32, t158.as_ptr() as *const u8, 0u32);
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
				let t189 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let t190 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t191 = [0u32; 16];
				let mut t192 = t188;
				while t192 != 0 {
					let j = t192.trailing_zeros() as usize;
					t192 &= t192 - 1;
					let t193: *const u8 = (x0b.wrapping_add(80u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(192));
					let t194 = i4d3fc0f9a8c091bd(l, lid0, splat(u32::MAX), t193, t189[j], t190[j], x37);
					t191[j] = t194;
				}
				t187 = core::mem::transmute::<[u32; 16], R<1>>(t191);
			} else {
				let t195 = splat(x37);
				t187 = i10f917c933bdc701(l, lid0, t184, x0b.wrapping_add(80u64 as usize), x0i, x2, x3, t195);
			}
			x38 = t187;
			let t196 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t197 = ix_on(t184, t0);
			let t198 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t197, 192);
			let t199: R<1> = R([x38[0]]);
			let t200 = t198 + cat_w(t199, Z1);
			sta_u64(t200, t184, x11[t196]);
			let t201 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t202 = ix_on(t184, t0);
			let t203 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t202, 192);
			let t204 = splat(8u32);
			let t205: R<1> = R([vaddq_u32(x38[0], t204[0])]);
			let t206: R<1> = R([t205[0]]);
			let t207 = t203 + cat_w(t206, Z1);
			sta_u64(t207, t184, x12[t201]);
			let t208 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t209 = ix_on(t184, t0);
			let t210 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t209, 192);
			let t211 = splat(16u32);
			let t212: R<1> = R([vaddq_u32(x38[0], t211[0])]);
			let t213: R<1> = R([t212[0]]);
			let t214 = t210 + cat_w(t213, Z1);
			sta_u64(t214, t184, x14[t208]);
			let t215 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t216 = ix_on(t184, t0);
			let t217 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t216, 192);
			let t218 = splat(24u32);
			let t219: R<1> = R([vaddq_u32(x38[0], t218[0])]);
			let t220: R<1> = R([t219[0]]);
			let t221 = t217 + cat_w(t220, Z1);
			sta_u64(t221, t184, x16[t215]);
			let t222 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t223 = ix_on(t184, t0);
			let t224 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t223, 192);
			let t225 = splat(32u32);
			let t226: R<1> = R([vaddq_u32(x38[0], t225[0])]);
			let t227: R<1> = R([t226[0]]);
			let t228 = t224 + cat_w(t227, Z1);
			sta_u64(t228, t184, x15[t222]);
			let t229 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t230 = ix_on(t184, t0);
			let t231 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t230, 192);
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
			let t244 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t243, 192);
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

/// `wv_gscan`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib64ff2fd7cea63dd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: R<1>, x4: R<1>) -> R<1> {
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vbicq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4: R<1>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 16];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x1, x2, 3u32);
				t6[j] = t8;
			}
			t4 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			let t9 = ida1ddee9d697f8f3(l, lid0, t2, x1, x2, 3u32);
			t4 = splat(t9);
		}
		let t10 = ix_on(t2, t4);
		let t11 = ld_u32(x1 as *const u8, t10, 1);
		let t12 = splat(1610612737u32);
		let t13: R<1> = R([vcneq_u32(t11[0], t12[0])]);
		t3 = R([vbslq_u32(t2[0], t13[0], t3[0])]);
	}
	let t14: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t15 = Z1;
		res = R([vbslq_u32(t14[0], t15[0], res[0])]);
		live = R([vbicq_u32(live[0], t14[0])]);
	}
	if any(&live) {
		let t16: R<1>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t19 = [0u32; 16];
			let mut t20 = t17;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = ia9eea6f7ff942b5a(l, lid0, splat(u32::MAX), x0, t18[j]);
				t19[j] = t21;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t19);
		} else {
			t16 = ibd061457d81b382a(l, lid0, live, x0, x3);
		}
		let t22 = splat(8u32);
		let t23: R<1> = R([vmulq_u32(t22[0], x4[0])]);
		let t24: R<1> = R([vaddq_u32(t16[0], t23[0])]);
		let t25 = ix_on(live, t24);
		x5 = ld_u64(x0 as *const u8, t25, 1);
		let t26: R<2>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let t28 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t29 = [0u32; 32];
			let mut t30 = t27;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = i6b5f42f5580ce218(l, lid0, splat(u32::MAX), x0, t28[j]);
				let t32: u64 = t31 as u64;
				t29[j] = t32 as u32;
				t29[16 + j] = (t32 >> 32) as u32;
			}
			t26 = core::mem::transmute::<[u32; 32], R<2>>(t29);
		} else {
			t26 = i3428aa567cd1dffa(l, lid0, live, x0, x3);
		}
		let t33 = x5 + t26;
		let t34: R<1>;
		let t35 = bits(&live);
		if t35.count_ones() <= 2 {
			let t36 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
			let t37 = core::mem::transmute::<R<2>, [u32; 32]>(t33);
			let mut t38 = [0u32; 16];
			let mut t39 = t35;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = i1791c545340dcbe1(l, lid0, splat(u32::MAX), ((t36[16 + j] as u64) << 32 | t36[j] as u64) as i64, ((t37[16 + j] as u64) << 32 | t37[j] as u64) as i64);
				t38[j] = t40;
			}
			t34 = core::mem::transmute::<[u32; 16], R<1>>(t38);
		} else {
			t34 = ib623840651d16e8c(l, lid0, live, x5, t33);
		}
		res = R([vbslq_u32(live[0], t34[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `replace_rows_replace_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib665b3c1a3cb7416(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	i4a10d63a87ed7ff0(l, lid0, arg0, t15.as_ptr(), t16.wrapping_add(x15_8 as usize), t17, x9, x10, arg8, arg8_x7);
}

/// `consolidate_xpasses_again_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib68d3e86e93933b8(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			x7 = 0u32;
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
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
						t6 = t7;
					}
					let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
					if any(&t12) {
						let t13 = bits(&live);
						let mut t14 = t13;
						while t14 != 0 {
							let j = t14.trailing_zeros() as usize;
							t14 &= t14 - 1;
							i64171258a33c2bed(l, lid0, x8, x3, 0u32);
						}
						break 't5;
					}
					let t15: R<1>;
					let t16 = bits(&live);
					let mut t17 = [0u32; 16];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t20: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t21: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t22: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23 = i8e7294c6ff2b562b(l, lid0, arg0, t19, t20, x3, t21, t22);
						t17[j] = if t23 { u32::MAX } else { 0 };
					}
					t15 = core::mem::transmute::<[u32; 16], R<1>>(t17);
					x10 = t15;
					let mut t24 = Z1;
					let t25: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t26: R<1> = R([vbicq_u32(live[0], x10[0])]);
					{
						let t27 = splat(1u32);
						t24 = R([vbslq_u32(t25[0], t27[0], t24[0])]);
					}
					{
						t24 = R([vbslq_u32(t26[0], t1[0], t24[0])]);
					}
					let t28 = bits(&live);
					if t28 != 0 {
					    let j = 31 - t28.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t24)[j]);
					}
					let t29: R<1> = R([vandq_u32(x10[0], live[0])]);
					if any(&t29) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t30 = Z1;
					let t31: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t32: R<1> = R([vbicq_u32(live[0], x10[0])]);
					if any(&t31) {
						let t33: R<1>;
						let t34 = bits(&t31);
						if t34.count_ones() <= 2 {
							let mut t35 = [0u32; 16];
							let mut t36 = t34;
							while t36 != 0 {
								let j = t36.trailing_zeros() as usize;
								t36 &= t36 - 1;
								let t37: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t38: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t39: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t40: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41 = ie2f9603e21f5946c(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = core::mem::transmute::<[u32; 16], R<1>>(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = ie2f9603e21f5946c(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
							t33 = splat(t46);
						}
						t30 = R([vbslq_u32(t31[0], t33[0], t30[0])]);
					}
					{
						t30 = R([vbslq_u32(t32[0], t1[0], t30[0])]);
					}
					let t47 = bits(&live);
					let t48 = core::mem::transmute::<R<1>, [u32; 16]>(t30);
					let mut t49 = t47;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						i64171258a33c2bed(l, lid0, x8, x3, t48[j]);
					}
				}
				let t50 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t51 = bits(&live);
			let mut t52 = t51;
			while t52 != 0 {
				let j = t52.trailing_zeros() as usize;
				t52 &= t52 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `xt_full`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6a06f86d1c997e7(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<1>, x5b: *const u8, x5i: u32, x6: R<1>, x7: R<1>, x8: R<1>, x9: R<1>, x10: R<1>, x11: R<1>) -> [[u8; 120]; 16] {
	let mut x12 = [[0u8; 120]; 16];
	let mut live = k;
	let mut res: [[u8; 120]; 16] = [[0u8; 120]; 16];
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words1(t0);
	stj_u64(live, x0, |j| ((x12.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 120));
	let t2 = words1(t0);
	stj_u64(live, x1, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t2[j] as usize * 120));
	let t3 = words1(t0);
	stj_u64(live, x2, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t3[j] as usize * 120));
	let t4 = words1(t0);
	stj_u64(live, x3, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t4[j] as usize * 120));
	let t5 = words1(t0);
	stj_u32(live, x4, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t5[j] as usize * 120));
	let t6 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t6[j] != 0 { core::ptr::copy((x5b as *const u8).wrapping_add((x5i.wrapping_add(j as u32) as usize).wrapping_mul(56)), ((x12.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *mut u8, 56); } }
	let t7 = words1(t0);
	stj_u32(live, x6, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t7[j] as usize * 120));
	let t8 = words1(t0);
	stj_u32(live, x7, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t8[j] as usize * 120));
	let t9 = words1(t0);
	stj_u32(live, x8, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t9[j] as usize * 120));
	let t10 = words1(t0);
	stj_u32(live, x9, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *mut u8).add(t10[j] as usize * 120));
	let t11 = words1(t0);
	stj_u32(live, x10, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t11[j] as usize * 120));
	let t12 = words1(t0);
	stj_u32(live, x11, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(116u64 as usize) as *mut u8).add(t12[j] as usize * 120));
	for j in 0..16 { { res[j] = (((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *const [u8; 120]).read_unaligned(); } }
	return res;
}

/// `named_blocks_named_blocks_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6a6dd807867afa7(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x24 = [[0u8; 12]; 16];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x31: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: u32 = 0;
	let mut x15_12: u32 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let mut x15_24: u32 = 0;
	let mut x15_28: u32 = 0;
	let mut x15_32: u32 = 0;
	let mut x15_36: u32 = 0;
	let [mut x19, mut x20, mut x25, mut x26, mut x27, mut x28, mut x32, mut x29_0, mut x30_0, mut x29_4, mut x30_4] = [Z1; 11];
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
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x15_24 = (arg2.wrapping_add(24) as *const u32).read_unaligned();
	x15_28 = (arg2.wrapping_add(28) as *const u32).read_unaligned();
	x15_32 = (arg2.wrapping_add(32) as *const u32).read_unaligned();
	x15_36 = (arg2.wrapping_add(36) as *const u32).read_unaligned();
	x16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = x15_0 as u32;
	let t15 = Z1;
	x19 = t15;
	x20 = t15;
	x21 = 0u32;
	x22 = i7054678da36b5b17(l, lid0, splat(u32::MAX), arg0, x18);
	loop {
		if !(x21 < x22) { break; }
		x23 = x9.wrapping_add(x21);
		for j in 0..16 { { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(12)) as *mut u8, 0, 12); } }
		let t16 = iota(0u32);
		let t17 = words1(t16);
		stjf_u32(t15, |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t17[j] as usize * 12));
		let t18 = words1(t16);
		stjf_u32(t15, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t18[j] as usize * 12));
		let t19 = words1(t16);
		stjf_u32(t15, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t19[j] as usize * 12));
		x25 = t15;
		let t20 = iota(x23);
		let t21 = splat(x22);
		let t22: R<1> = R([vcltq_u32(t20[0], t21[0])]);
		let mut t23: R<1> = t22;
		if any(&t22) {
			let t24 = splat64(arg0 as usize as u64);
			let t25 = splat(x18);
			let t26 = i7bc7563cee853aa9(l, lid0, t22, t24, t25, t20);
			t23 = R([vbslq_u32(t22[0], t26[0], t23[0])]);
		}
		x26 = t23;
		if any(&x26) {
			let mut t27 = [0u8; 40];
			(t27.as_mut_ptr().add(0) as *mut u64).write_unaligned(x15_0);
			(t27.as_mut_ptr().add(8) as *mut u32).write_unaligned(x15_8);
			(t27.as_mut_ptr().add(12) as *mut u32).write_unaligned(x15_12);
			(t27.as_mut_ptr().add(16) as *mut u32).write_unaligned(x15_16);
			(t27.as_mut_ptr().add(20) as *mut u32).write_unaligned(x15_20);
			(t27.as_mut_ptr().add(24) as *mut u32).write_unaligned(x15_24);
			(t27.as_mut_ptr().add(28) as *mut u32).write_unaligned(x15_28);
			(t27.as_mut_ptr().add(32) as *mut u32).write_unaligned(x15_32);
			(t27.as_mut_ptr().add(36) as *mut u32).write_unaligned(x15_36);
			let t28 = ib08b506fb3e60aac(l, lid0, x26, arg0, t27.as_ptr(), t20, x24.as_mut_ptr() as *const u8, 0u32);
			x25 = R([vbslq_u32(x26[0], t28[0], x25[0])]);
		}
		let t29 = splat(1u32);
		let t30: R<1> = R([vandq_u32(x25[0], t29[0])]);
		let t31: R<1> = R([vshlq_u32(x25[0], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))]);
		let t32: R<1> = R([vandq_u32(t31[0], t29[0])]);
		let t33: R<1> = R([vaddq_u32(t30[0], t32[0])]);
		let t34: R<1> = R([vshlq_u32(x25[0], vnegq_s32(vdupq_n_s32((2u32 & 31) as i32)))]);
		let t35: R<1> = R([vandq_u32(t34[0], t29[0])]);
		x27 = R([vaddq_u32(t33[0], t35[0])]);
		let t36 = splat(3u32);
		let t37: R<1> = R([vandq_u32(x25[0], t36[0])]);
		let t38: R<1> = R([vcneq_u32(t37[0], t36[0])]);
		x28 = R([vandq_u32(x26[0], t38[0])]);
		let t39 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		x29_0 = ld_u32((t39.as_ptr() as *const u8) as *const u8, t16, 8);
		x29_4 = ld_u32((t39.as_ptr() as *const u8).wrapping_add(4) as *const u8, t16, 8);
		let mut t40 = Z1;
		let t41: R<1> = R([vmvnq_u32(x28[0])]);
		{
			t40 = R([vbslq_u32(x28[0], t29[0], t40[0])]);
		}
		{
			t40 = R([vbslq_u32(t41[0], t15[0], t40[0])]);
		}
		let t42 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t40, x9, x10, arg8);
		x30_0 = ld_u32((t42.as_ptr() as *const u8) as *const u8, t16, 8);
		x30_4 = ld_u32((t42.as_ptr() as *const u8).wrapping_add(4) as *const u8, t16, 8);
		x31 = 0u32;
		x32 = t15;
		loop {
			if !(x31 < 3u32) { break; }
			let t43: R<1> = R([vshlq_u32(x25[0], vnegq_s32(vdupq_n_s32((x31 & 31) as i32)))]);
			let t44: R<1> = R([vandq_u32(t43[0], t29[0])]);
			let t45: R<1> = R([vcneq_u32(t44[0], t15[0])]);
			if any(&t45) {
				let t46: R<1> = R([vaddq_u32(x19[0], x29_0[0])]);
				let t47 = x32;
				x32 = R([vsubq_u32(x32[0], t45[0])]);
				let t48: R<1> = R([vaddq_u32(t46[0], t47[0])]);
				let t49 = ix_on(t45, t16);
				let t50 = ld_u32((x24.as_mut_ptr() as *const u8).wrapping_add((x31 as u64).wrapping_mul(4u64) as usize) as *const u8, t49, 12);
				let t51 = bits(&t45);
				if t51.count_ones() <= 2 {
					let t52 = core::mem::transmute::<R<1>, [u32; 16]>(t48);
					let t53 = core::mem::transmute::<R<1>, [u32; 16]>(t50);
					let mut t54 = t51;
					while t54 != 0 {
						let j = t54.trailing_zeros() as usize;
						t54 &= t54 - 1;
						i80ebbc824f838156(l, lid0, splat(u32::MAX), x16, t52[j], ((t53[j] as usize).wrapping_mul(1) as u64) as i64);
					}
				} else {
					let t55 = cat_w(lo(t50), Z1);
					idd78f41517331159(l, lid0, t45, x16, t48, t55);
				}
			}
			let t56 = x31;
			x31 = x31.wrapping_add(1u32);
		}
		if any(&x28) {
			let t57: R<1> = R([vaddq_u32(x20[0], x30_0[0])]);
			let t58 = splat64(arg0 as usize as u64);
			let t59 = splat(x18);
			let t60 = splat(x15_20);
			let t61 = i35c2d45e0abb7129(l, lid0, x28, t58, t59, t20, t60);
			let t62 = bits(&x28);
			if t62.count_ones() <= 2 {
				let t63 = core::mem::transmute::<R<1>, [u32; 16]>(t57);
				let t64 = core::mem::transmute::<R<2>, [u32; 32]>(t61);
				let mut t65 = t62;
				while t65 != 0 {
					let j = t65.trailing_zeros() as usize;
					t65 &= t65 - 1;
					i80ebbc824f838156(l, lid0, splat(u32::MAX), x17, t63[j], ((t64[16 + j] as u64) << 32 | t64[j] as u64) as i64);
				}
			} else {
				idd78f41517331159(l, lid0, x28, x17, t57, t61);
			}
		}
		x19 = R([vaddq_u32(x19[0], x29_4[0])]);
		x20 = R([vaddq_u32(x20[0], x30_4[0])]);
		x21 = x21.wrapping_add(x10);
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
	let t66 = id9771dc483978ae8(l, lid0, x16, x19, x9, x10, arg8);
	let t67 = id9771dc483978ae8(l, lid0, x17, x20, x9, x10, arg8);
}

/// `rr_sym_value`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6ac208a007de605(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(16u64);
	let t1 = lda_u64(t0, live);
	let t2 = ie94bf0d23aeb4259(l, lid0, live, x0, x1);
	let t3 = t2 + splat64(4u64);
	let t4 = t1 + t3;
	res = lda_u32(t4, live);
	return res;
}

/// `semi_change_header_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6dea6191f6242a9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ch_ar_x`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6f5ad8b632b4f82(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(48u32).wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const i64).read_unaligned();
	return res;
}

/// `sk_vlen`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib74f182592f6f703(l: &Launch, lid0: u32, k: R<1>, mut x0: u64) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 1u32;
	loop {
		if !(x0 >= 128u64) { break; }
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
		x0 = x0.wrapping_shr(7u64 as u32);
	}
	res = x1;
	return res;
}

/// `wv_adder`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib74f3c9ac866c9c7(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i3efa102eeb2d1d20(l, lid0, live, x0, x1);
	let t1 = splat(24u32);
	let t2: R<1> = R([vaddq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([t2[0]]);
	let t4 = x0 + cat_w(t3, Z1);
	x3 = lda_u32(t4, live);
	x4 = 0u32;
	let mut t5 = live;
	loop {
		let t6 = splat(x4);
		let t7: R<1> = R([vcleq_u32(t6[0], x3[0])]);
		t5 = R([vandq_u32(t5[0], t7[0])]);
		if !any(&t5) { break; }
		let t8: R<1>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t12 = [0u32; 16];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i6c26bb9a131a7cc4(l, lid0, splat(u32::MAX), ((t10[16 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, t11[j], x4);
				t12[j] = t14;
			}
			t8 = core::mem::transmute::<[u32; 16], R<1>>(t12);
		} else {
			let t15 = splat(x4);
			t8 = i3268e3e4b94dcb0a(l, lid0, t5, x0, x1, t15);
		}
		x5 = t8;
		let t16: R<1>;
		let t17 = bits(&t5);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
			let mut t20 = [0u32; 16];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), ((t18[16 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j]);
				t20[j] = t22;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t20);
		} else {
			t16 = iad5df55d7c5124bd(l, lid0, t5, x0, x5);
		}
		let t23: R<1> = R([vceqq_u32(t16[0], x2[0])]);
		let t24: R<1> = R([vandq_u32(t5[0], t23[0])]);
		{
			res = R([vbslq_u32(t24[0], x5[0], res[0])]);
			live = R([vbicq_u32(live[0], t24[0])]);
		}
		let t25: R<1> = R([vandq_u32(t5[0], live[0])]);
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t5 = R([vandq_u32(t5[0], live[0])]);
	}
	if any(&live) {
		let t27 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `plan_order_patterns_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib75e9919879ca8e8(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = id5fcf8ed9112f9b0(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id5fcf8ed9112f9b0(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `phase_bloom_clear`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib772f7f6ddff1bdd(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) {
	let mut live = splat(u32::MAX);
	let t0 = i05d2dbd38ed457a9(l, lid0, splat(u32::MAX), (x2.wrapping_add(220usize) as *const u32).read_unaligned());
	let t1 = ib4adb661bec0d8ed(l, lid0, splat(u32::MAX), x1, (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), t0, x3);
	(x1.wrapping_add((t1 as u64) as usize) as *mut u64).write_unaligned(0u64);
}

/// `ukl_sg_inclusive_sum_ref`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib77537da819f33f2(l: &Launch, lid0: u32, k: R<1>, mut x0: R<1>, x1: R<1>) -> R<1> {
	let mut x2: u32 = 0;
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x2 = 1u32;
	loop {
		if !(x2 < 16u32) { break; }
		x3 = icf257d22f1f2ed3a(l, lid0, live, x0, x2);
		let t0 = splat(x2);
		let t1: R<1> = R([vcgeq_u32(x1[0], t0[0])]);
		let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
		{
			let t3: R<1> = R([vaddq_u32(x0[0], x3[0])]);
			x0 = R([vbslq_u32(t2[0], t3[0], x0[0])]);
		}
		x2 = x2.wrapping_shl(1u32 as u32);
	}
	res = x0;
	return res;
}

/// `po_new_col`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib77b1365879897e7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<2>, x4: R<2>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x6 = Z1;
	let mut x7 = Z2;
	let mut live = k;
	let mut res = Z1;
	let t0 = icb2a7bd4739093e6(l, lid0, live, x0, x1b, x1i, x3, x4);
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = splat(4294967295u32);
		res = R([vbslq_u32(t1[0], t2[0], res[0])]);
		live = R([vbicq_u32(live[0], t1[0])]);
	}
	if any(&live) {
		x5 = 0u32;
		x6 = ibf8e5319919cdf3e(l, lid0, live, x0, x1b, x1i, x2);
		let mut t3 = live;
		loop {
			let t4 = splat(x5);
			let t5: R<1> = R([vcltq_u32(t4[0], x6[0])]);
			t3 = R([vandq_u32(t3[0], t5[0])]);
			if !any(&t3) { break; }
			let t6 = iecc8cf5aa9996767(l, lid0, t3, x0, x1b, x1i, x2, x5, &mut x7);
			let t7 = splat(1u32);
			let t8: R<1> = R([vceqq_u32(t6[0], t7[0])]);
			let t9 = eq64(x7, x3);
			let t10: R<1> = R([vandq_u32(t8[0], t9[0])]);
			let t11: R<1> = R([vandq_u32(t3[0], t10[0])]);
			{
				let t12 = splat(x5);
				res = R([vbslq_u32(t11[0], t12[0], res[0])]);
				live = R([vbicq_u32(live[0], t11[0])]);
			}
			let t13: R<1> = R([vandq_u32(t3[0], live[0])]);
			let t14 = x5;
			x5 = x5.wrapping_add(1u32);
			t3 = R([vandq_u32(t3[0], live[0])]);
		}
		if any(&live) {
			let t15 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t15[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `i128_max`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7941644cf46671e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 16]; 16] {
	let mut live = k;
	let mut res: [[u8; 16]; 16] = [[0u8; 16]; 16];
	let t0 = if634d5080aaf3d46(l, lid0, live, x0b, x0i, x1b, x1i);
	let t1 = i04fd684fac7dfa1c(l, lid0, live, t0, x1b, x1i, x0b, x0i);
	for j in 0..16 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `wv_rhead`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7942784f7b0431c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = i5fc9e3d704c246fd(l, lid0, live, t2, x1, 4u32);
	let t4 = splat(4294967295u32);
	let t5: R<1> = R([vcneq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7 = ix_on(t6, t0);
		let t8 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t7, 120);
		let t9: R<1>;
		let t10 = bits(&t6);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 32]>(t8);
			let t12 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t13 = [0u32; 16];
			let mut t14 = t10;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t11[16 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j], 2u32);
				t13[j] = t15;
			}
			t9 = core::mem::transmute::<[u32; 16], R<1>>(t13);
		} else {
			t9 = i5fc9e3d704c246fd(l, lid0, t6, t8, x1, 2u32);
		}
		res = R([vbslq_u32(t6[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t16: R<1>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 16];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
				let t21 = i1f502b1cead83b08(l, lid0, splat(u32::MAX), t20);
				t18[j] = if t21 { u32::MAX } else { 0 };
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
		} else {
			t16 = i7813a1234be5318a(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
		}
		let t22: R<1> = R([vmvnq_u32(t16[0])]);
		let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
		if any(&t23) {
			let t24 = ix_on(t23, t0);
			let t25 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t24, 120);
			let t26: R<1>;
			let t27 = bits(&t23);
			if t27.count_ones() <= 2 {
				let t28 = core::mem::transmute::<R<2>, [u32; 32]>(t25);
				let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t30 = [0u32; 16];
				let mut t31 = t27;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t28[16 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], 3u32);
					t30[j] = t32;
				}
				t26 = core::mem::transmute::<[u32; 16], R<1>>(t30);
			} else {
				t26 = i5fc9e3d704c246fd(l, lid0, t23, t25, x1, 3u32);
			}
			res = R([vbslq_u32(t23[0], t26[0], res[0])]);
			live = R([vbicq_u32(live[0], t23[0])]);
		}
		if any(&live) {
			let t33 = ix_on(live, t0);
			let t34 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t33, 120);
			let t35: R<1>;
			let t36 = bits(&live);
			if t36.count_ones() <= 2 {
				let t37 = core::mem::transmute::<R<2>, [u32; 32]>(t34);
				let t38 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let t39 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let t40 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t41 = [0u32; 16];
				let mut t42 = t36;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = i470b51067f3ebedb(l, lid0, splat(u32::MAX), ((t37[16 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8, t38[j], t39[j], t40[j] as i32);
					t41[j] = t43;
				}
				t35 = core::mem::transmute::<[u32; 16], R<1>>(t41);
			} else {
				t35 = i4513f9771e8a7a63(l, lid0, live, t34, x1, x2, x3);
			}
			res = R([vbslq_u32(live[0], t35[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wn_claim`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib79e10da88f656b5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<1>, x3b: *const u8, x3i: u32, x4: R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x8, mut x10] = [Z1; 2];
	let mut x11 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i53c0e79bb0082c87(l, lid0, live, x0, x1);
	x5 = t0.wrapping_sub(1u32);
	x6 = i50dc967f3b286518(l, lid0, live, x0, x1);
	x7 = ibad98e62980ed6dd(l, lid0, live, x0, x1);
	let t1 = i196aa05f2bfab0e2(l, lid0, live, x2, x3b, x3i, x4);
	let t2 = splat(x5);
	x8 = R([vandq_u32(t1[0], t2[0])]);
	x9 = 0u32;
	let mut t3 = live;
	loop {
		let t4 = splat(if x9 <= x5 { u32::MAX } else { 0 });
		t3 = R([vandq_u32(t3[0], t4[0])]);
		if !any(&t3) { break; }
		let t5 = splat(x7);
		let t6: R<1> = R([vmulq_u32(x8[0], t5[0])]);
		let t7 = splat(x6);
		x10 = R([vaddq_u32(t7[0], t6[0])]);
		let t8: R<1> = R([x10[0]]);
		let t9 = splat64(x0 as usize as u64) + cat_w(t8, Z1);
		x11 = cat_w(lo(t9), hi(t9));
		let t10 = addrs_w(x11, t3);
		let t11: R<1>;
		let t12 = bits(&t3);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
			let mut t14 = [0u32; 16];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t13[16 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
				t14[j] = t16;
			}
			t11 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			t11 = i37864869d0862691(l, lid0, t3, x11);
		}
		let t17 = Z1;
		let t18: R<1> = R([vceqq_u32(t11[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(t3[0], t18[0])]);
		let mut t20: R<1> = t18;
		if any(&t19) {
			let t21 = splat(3u32);
			let t22 = i7de927e637aaac8c(l, lid0, t19, x11, t17, t21);
			let t23: R<1> = R([vceqq_u32(t22[0], t17[0])]);
			t20 = R([vbslq_u32(t19[0], t23[0], t20[0])]);
		}
		let t24: R<1> = R([vandq_u32(t3[0], t20[0])]);
		if any(&t24) {
			let t25 = splat(4u32);
			let t26: R<1> = R([vaddq_u32(x10[0], t25[0])]);
			let t27 = words1(t26);
			stj_u32(t24, x2, |j| (x0 as *mut u8).add(t27[j] as usize * 1));
			x12 = 0u32;
			let mut t28 = t24;
			loop {
				let t29 = splat(x12);
				let t30: R<1> = R([vcltq_u32(t29[0], x4[0])]);
				t28 = R([vandq_u32(t28[0], t30[0])]);
				if !any(&t28) { break; }
				let t31 = iota(x3i);
				let t32 = ix_on(t28, t31);
				let t33 = ld_u64(x3b.wrapping_add((x12 as u64).wrapping_mul(8u64) as usize) as *const u8, t32, 136);
				let t34 = splat(8u32);
				let t35: R<1> = R([vaddq_u32(x10[0], t34[0])]);
				let t36 = splat(8u32.wrapping_mul(x12));
				let t37: R<1> = R([vaddq_u32(t35[0], t36[0])]);
				let t38 = words1(t37);
				stj_u64(t28, t33, |j| (x0 as *mut u8).add(t38[j] as usize * 1));
				let t39: R<1> = R([vandq_u32(t28[0], live[0])]);
				let t40 = x12;
				x12 = x12.wrapping_add(1u32);
			}
			let t41 = bits(&t24);
			if t41.count_ones() <= 2 {
				let mut t42 = t41;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					i072aa7279677628a(l, lid0, splat(u32::MAX));
				}
			} else {
				i072aa7279677628a(l, lid0, t24);
			}
			let t43 = bits(&t24);
			if t43.count_ones() <= 2 {
				let t44 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
				let mut t45 = t43;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					i71baa845be572bd0(l, lid0, splat(u32::MAX), ((t44[16 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, 1u32);
				}
			} else {
				let t46 = splat(1u32);
				icd6747b5aa9dac9c(l, lid0, t24, x11, t46);
			}
			let t47: u32;
			if ((x1) == (0u32)) {
				t47 = 8u32;
			} else {
				t47 = 20u32;
			}
			let t48 = i43c26d38fba320c6(l, lid0, t24, x0.wrapping_add(384usize).wrapping_add((t47 as u64) as usize), 1u32);
			let t49: u32;
			if ((x1) == (0u32)) {
				t49 = 12u32;
			} else {
				t49 = 24u32;
			}
			let t50 = i43c26d38fba320c6(l, lid0, t24, x0.wrapping_add(384usize).wrapping_add((t49 as u64) as usize), 1u32);
			res = R([vbslq_u32(t24[0], x10[0], res[0])]);
			live = R([vbicq_u32(live[0], t24[0])]);
		}
		let t51: R<1> = R([vandq_u32(t3[0], live[0])]);
		if any(&t51) {
			let t52 = splat(1u32);
			let t53: R<1> = R([vaddq_u32(x8[0], t52[0])]);
			let t54 = splat(x5);
			x8 = R([vandq_u32(t53[0], t54[0])]);
		}
		let t55: R<1> = R([vandq_u32(t3[0], live[0])]);
		let t56 = x9;
		x9 = x9.wrapping_add(1u32);
		t3 = R([vandq_u32(t3[0], live[0])]);
	}
	if any(&live) {
		let t57 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t57[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `sk_labelled`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7c24f594b631e17(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ge64s(x0, splat64(0i64 as u64));
	let t1 = lt64(x0, splat64(4294967296u64));
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `wv_gcand`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7cd043709f96309(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<1> {
	let [mut x4, mut x5, mut x6] = [Z1; 3];
	let [mut x7, mut x8] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let t0 = splat(x1);
	let t1 = splat(x2);
	let t2 = splat(u32::MAX);
	let t3 = i6f829264230fdf43(l, lid0, t2, x0, t0, t1, x3, &mut x4, &mut x7, &mut x5, &mut x8, &mut x6);
	res = x6;
	return res;
}

