//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_xwalk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7766463478d1718b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: bool, x3: R<2>, x4: R<1>) -> R<1> {
	let mut x14 = [[0u8; 208]; 8];
	let mut x28 = [[0u8; 208]; 8];
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x29, mut x31, mut x32, mut x33, mut x36, mut x37] = [Z1; 27];
	let [mut x19, mut x30] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x1);
	x5 = id5731f759ce68c43(l, lid0, live, t2, t5);
	let t6 = Z1;
	x6 = t6;
	let t7 = splat(4294967295u32);
	let t8: R<1> = R([vceqq_u32(x5[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		res = R([vbslq_u32(t9[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 120);
		let t12: R<1>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 16]>(t11);
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = t18;
			}
			t12 = core::mem::transmute::<[u32; 8], R<1>>(t16);
		} else {
			t12 = i4e7f85ed6c92bde8(l, lid0, live, t11, x1);
		}
		let t19 = splat(2u32);
		let t20: R<1> = R([vcneq_u32(t12[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
		if any(&t21) {
			let t22 = ix_on(t21, t0);
			let t23 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t22, 120);
			let t24: R<1>;
			let t25 = bits(&t21);
			if t25.count_ones() <= 2 {
				let t26 = core::mem::transmute::<R<2>, [u32; 16]>(t23);
				let t27 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t28 = [0u32; 8];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = t30;
				}
				t24 = core::mem::transmute::<[u32; 8], R<1>>(t28);
			} else {
				t24 = i4e7f85ed6c92bde8(l, lid0, t21, t23, x1);
			}
			let t31 = ix_on(t21, t0);
			let t32 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t31, 120);
			let t33 = ix_on(t21, t0);
			let t34 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t33, 120);
			let t35 = ix_on(t21, t0);
			let t36 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t35, 120);
			let t37: R<1>;
			let t38 = bits(&t21);
			if t38.count_ones() <= 2 {
				let t39 = core::mem::transmute::<R<2>, [u32; 16]>(t34);
				let t40 = core::mem::transmute::<R<1>, [u32; 8]>(t36);
				let mut t41 = [0u32; 8];
				let mut t42 = t38;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t40[j], 2u32);
					t41[j] = t43;
				}
				t37 = core::mem::transmute::<[u32; 8], R<1>>(t41);
			} else {
				t37 = i5eb6b67aede8ef98(l, lid0, t21, t34, t36, t19);
			}
			let t44: R<1> = R([t37[0]]);
			let t45 = t32 + cat_w(t44, Z1);
			let t46 = lda_u32(t45, t21);
			let t47: R<1>;
			let t48 = bits(&t21);
			if t48.count_ones() <= 2 {
				let t49 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let t50 = core::mem::transmute::<R<1>, [u32; 8]>(t24);
				let t51 = core::mem::transmute::<R<1>, [u32; 8]>(t46);
				let mut t52 = [0u32; 8];
				let mut t53 = t48;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t49[j], t50[j], t51[j] as i32);
					t52[j] = t54;
				}
				t47 = core::mem::transmute::<[u32; 8], R<1>>(t52);
			} else {
				t47 = i4761ca19c80b7dfd(l, lid0, t21, x0b, x0i, x5, t24, t46);
			}
			x7 = t47;
			let t55 = ix_on(t21, t0);
			let t56 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t55, 120);
			let t57: R<1>;
			let t58 = bits(&t21);
			if t58.count_ones() <= 2 {
				let t59 = core::mem::transmute::<R<2>, [u32; 16]>(t56);
				let t60 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t61 = [0u32; 8];
				let mut t62 = t58;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t64 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t63, t60[j]);
					t61[j] = t64;
				}
				t57 = core::mem::transmute::<[u32; 8], R<1>>(t61);
			} else {
				t57 = i072e3a104ad87eb0(l, lid0, t21, t56, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x8 = t57;
			let t65: R<1> = R([vceqq_u32(x7[0], t7[0])]);
			let t66: R<1> = R([vandq_u32(t21[0], t65[0])]);
			if any(&t66) {
				let t67: R<1> = R([vcneq_u32(x8[0], t7[0])]);
				let mut t68 = Z1;
				let t69: R<1> = R([vandq_u32(t66[0], t67[0])]);
				let t70: R<1> = R([vbicq_u32(t66[0], t67[0])]);
				if any(&t69) {
					let t71 = i7a68797cd660de3d(l, lid0, t69, x0b, x0i, x1, x8, x2, x3, x4, t6);
					t68 = R([vbslq_u32(t69[0], t71[0], t68[0])]);
				}
				{
					t68 = R([vbslq_u32(t70[0], t6[0], t68[0])]);
				}
				res = R([vbslq_u32(t66[0], t68[0], res[0])]);
				live = R([vbicq_u32(live[0], t66[0])]);
			}
			let t72: R<1> = R([vandq_u32(t21[0], live[0])]);
			if any(&t72) {
				let t73 = ix_on(t72, t0);
				let t74 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t73, 120);
				let t75: R<1>;
				let t76 = bits(&t72);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<2>, [u32; 16]>(t74);
					let t78 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut t79 = [0u32; 8];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j]);
						t79[j] = t81;
					}
					t75 = core::mem::transmute::<[u32; 8], R<1>>(t79);
				} else {
					t75 = i4e7f85ed6c92bde8(l, lid0, t72, t74, x1);
				}
				let t82 = splat(4u32);
				x9 = R([vceqq_u32(t75[0], t82[0])]);
				let t83 = ix_on(t72, t0);
				let t84 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t83, 120);
				let t85: R<1>;
				let t86 = bits(&t72);
				if t86.count_ones() <= 2 {
					let t87 = core::mem::transmute::<R<2>, [u32; 16]>(t84);
					let t88 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut t89 = [0u32; 8];
					let mut t90 = t86;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t87[8 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j], 2u32);
						t89[j] = t91;
					}
					t85 = core::mem::transmute::<[u32; 8], R<1>>(t89);
				} else {
					t85 = i5fc9e3d704c246fd(l, lid0, t72, t84, x5, 2u32);
				}
				x10 = t85;
				let t92: R<1> = R([vceqq_u32(x10[0], t7[0])]);
				let t93: R<1> = R([vandq_u32(x9[0], t92[0])]);
				let t94: R<1> = R([vandq_u32(t72[0], t93[0])]);
				{
					res = R([vbslq_u32(t94[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t94[0])]);
				}
				let t95: R<1> = R([vandq_u32(t72[0], live[0])]);
				if any(&t95) {
					let mut t96 = Z1;
					let t97: R<1> = R([vandq_u32(t95[0], x9[0])]);
					let t98: R<1> = R([vbicq_u32(t95[0], x9[0])]);
					if any(&t97) {
						let t99 = ix_on(t97, t0);
						let t100 = ld_u64(x0b as *const u8, t99, 120);
						let t101: R<1>;
						let t102 = bits(&t97);
						if t102.count_ones() <= 2 {
							let t103 = core::mem::transmute::<R<2>, [u32; 16]>(t100);
							let t104 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
							let mut t105 = [0u32; 8];
							let mut t106 = t102;
							while t106 != 0 {
								let j = t106.trailing_zeros() as usize;
								t106 &= t106 - 1;
								let t107 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t103[8 + j] as u64) << 32 | t103[j] as u64) as usize as *const u8, t104[j]);
								t105[j] = vgetq_lane_u32::<0>(t107[0]);
							}
							t101 = core::mem::transmute::<[u32; 8], R<1>>(t105);
						} else {
							t101 = ia931b8b27c609d86(l, lid0, t97, t100, x10);
						}
						t96 = R([vbslq_u32(t97[0], t101[0], t96[0])]);
					}
					{
						t96 = R([vbslq_u32(t98[0], t6[0], t96[0])]);
					}
					x11 = t96;
					let t108 = ix_on(t95, t0);
					let t109 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t108, 120);
					let t110: R<1>;
					let t111 = bits(&t95);
					if t111.count_ones() <= 2 {
						let t112 = core::mem::transmute::<R<2>, [u32; 16]>(t109);
						let t113 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
						let mut t114 = [0u32; 8];
						let mut t115 = t111;
						while t115 != 0 {
							let j = t115.trailing_zeros() as usize;
							t115 &= t115 - 1;
							let t116: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t117 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), ((t112[8 + j] as u64) << 32 | t112[j] as u64) as usize as *const u8, t116, t113[j]);
							t114[j] = t117;
						}
						t110 = core::mem::transmute::<[u32; 8], R<1>>(t114);
					} else {
						t110 = i072e3a104ad87eb0(l, lid0, t95, t109, x0b.wrapping_add(40u64 as usize), x0i, x5);
					}
					x12 = t110;
					let t118 = ix_on(t95, t0);
					let t119 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t118, 120);
					let t120: R<1>;
					let t121 = bits(&t95);
					if t121.count_ones() <= 2 {
						let t122 = core::mem::transmute::<R<2>, [u32; 16]>(t119);
						let t123 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
						let mut t124 = [0u32; 8];
						let mut t125 = t121;
						while t125 != 0 {
							let j = t125.trailing_zeros() as usize;
							t125 &= t125 - 1;
							let t126 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t122[8 + j] as u64) << 32 | t122[j] as u64) as usize as *const u8, t123[j]);
							t124[j] = t126;
						}
						t120 = core::mem::transmute::<[u32; 8], R<1>>(t124);
					} else {
						t120 = i4e7f85ed6c92bde8(l, lid0, t95, t119, x1);
					}
					let t127 = splat(3u32);
					let t128: R<1> = R([vceqq_u32(t120[0], t127[0])]);
					let t129: R<1> = R([vandq_u32(t95[0], t128[0])]);
					let mut t130: R<1> = t128;
					if any(&t129) {
						let t131 = ix_on(t129, t0);
						let t132 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t131, 120);
						let t133 = ix_on(t129, t0);
						let t134 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t133, 120);
						let t135 = ix_on(t129, t0);
						let t136 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t135, 120);
						let t137: R<1>;
						let t138 = bits(&t129);
						if t138.count_ones() <= 2 {
							let t139 = core::mem::transmute::<R<2>, [u32; 16]>(t134);
							let t140 = core::mem::transmute::<R<1>, [u32; 8]>(t136);
							let mut t141 = [0u32; 8];
							let mut t142 = t138;
							while t142 != 0 {
								let j = t142.trailing_zeros() as usize;
								t142 &= t142 - 1;
								let t143 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t139[8 + j] as u64) << 32 | t139[j] as u64) as usize as *const u8, t140[j], 2u32);
								t141[j] = t143;
							}
							t137 = core::mem::transmute::<[u32; 8], R<1>>(t141);
						} else {
							t137 = i5eb6b67aede8ef98(l, lid0, t129, t134, t136, t19);
						}
						let t144: R<1> = R([t137[0]]);
						let t145 = t132 + cat_w(t144, Z1);
						let t146 = lda_u32(t145, t129);
						let t147 = splat(0i32 as u32);
						let t148: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t146[0]), vreinterpretq_s32_u32(t147[0]))]);
						t130 = R([vbslq_u32(t129[0], t148[0], t130[0])]);
					}
					x13 = t130;
					let t149 = if2f26bad4bb1bb4f(l, lid0, t95, x0b, x0i, x1, x5, x7);
					let t150 = core::mem::transmute::<R<1>, [u32; 8]>(t95);
					for j in 0..8 { if t150[j] != 0 { core::ptr::copy(((t149.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
					i4ee87300ff0442d6(l, lid0, t95, x0b, x0i, x14.as_mut_ptr() as *const u8, 0u32, x1, x5, x12);
					x15 = idbb6018b887d2e5d(l, lid0, t95, x14.as_mut_ptr() as *const u8, 0u32);
					let mut t151 = t95;
					loop {
						let t152: R<1> = R([vcneq_u32(x15[0], t7[0])]);
						t151 = R([vandq_u32(t151[0], t152[0])]);
						if !any(&t151) { break; }
						let mut t153 = Z1;
						let t154: R<1> = R([vandq_u32(t151[0], x9[0])]);
						let mut t155: R<1> = x9;
						if any(&t154) {
							let t156: R<1> = R([vcgeq_u32(x15[0], x11[0])]);
							let t157: R<1> = R([vbicq_u32(t154[0], t156[0])]);
							let mut t158: R<1> = t156;
							if any(&t157) {
								let t159 = ix_on(t157, t0);
								let t160 = ld_u64(x0b as *const u8, t159, 120);
								let t161 = i528d0ba5eb22eeb9(l, lid0, t157, t160, x10, x15);
								let t162: R<1> = R([vmvnq_u32(t161[0])]);
								t158 = R([vbslq_u32(t157[0], t162[0], t158[0])]);
							}
							t155 = R([vbslq_u32(t154[0], t158[0], t155[0])]);
						}
						let t163: R<1> = R([vandq_u32(t151[0], t155[0])]);
						if any(&t163) {
							t153 = R([vorrq_u32(t153[0], t163[0])]);
						}
						let t164: R<1> = R([vbicq_u32(vandq_u32(t151[0], live[0]), t153[0])]);
						if any(&t164) {
							let t165 = id0844bb25f5de140(l, lid0, t164, x0b, x0i, x1, x5, x7, x15);
							let t166: R<1> = R([vmvnq_u32(t165[0])]);
							let t167: R<1> = R([vandq_u32(t164[0], t166[0])]);
							if any(&t167) {
								t153 = R([vorrq_u32(t153[0], t167[0])]);
							}
							let t168: R<1> = R([vbicq_u32(vandq_u32(t164[0], live[0]), t153[0])]);
							if any(&t168) {
								let t169: R<1> = R([vcneq_u32(x12[0], t7[0])]);
								let t170: R<1> = R([vandq_u32(t168[0], t169[0])]);
								let mut t171: R<1> = t169;
								if any(&t170) {
									let t172 = ix_on(t170, t0);
									let t173 = ld_u64(x0b as *const u8, t172, 120);
									let t174 = ix_on(t170, t0);
									let t175 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t174, 120);
									let t176 = id7c4fcfb98981686(l, lid0, t170, t173, t175, x0b.wrapping_add(40u64 as usize), x0i, x5, x12, x7, x15, x13);
									let t177: R<1> = R([vmvnq_u32(t176[0])]);
									t171 = R([vbslq_u32(t170[0], t177[0], t171[0])]);
								}
								let t178: R<1> = R([vandq_u32(t168[0], t171[0])]);
								if any(&t178) {
									t153 = R([vorrq_u32(t153[0], t178[0])]);
								}
								let t179: R<1> = R([vbicq_u32(vandq_u32(t168[0], live[0]), t153[0])]);
								if any(&t179) {
									let t180: R<1>;
									let t181 = bits(&t179);
									if t181.count_ones() <= 2 {
										let t182 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
										let t183 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
										let t184 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
										let t185 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
										let t186 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
										let mut t187 = [0u32; 8];
										let mut t188 = t181;
										while t188 != 0 {
											let j = t188.trailing_zeros() as usize;
											t188 &= t188 - 1;
											let t189 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t182[j], t183[j], 1i32, ((t184[8 + j] as u64) << 32 | t184[j] as u64) as usize as *const u8, t185[j], t186[j]);
											t187[j] = t189;
										}
										t180 = core::mem::transmute::<[u32; 8], R<1>>(t187);
									} else {
										let t190 = splat(1i32 as u32);
										t180 = i44f6a453d4a45f6f(l, lid0, t179, x0b, x0i, x1, x15, t190, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t179[0], t180[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t179[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t179[0])]);
									}
								}
							}
						}
						let t191: R<1> = R([vandq_u32(t151[0], live[0])]);
						let t192 = idbb6018b887d2e5d(l, lid0, t191, x14.as_mut_ptr() as *const u8, 0u32);
						x15 = R([vbslq_u32(t191[0], t192[0], x15[0])]);
						t151 = R([vandq_u32(t151[0], live[0])]);
					}
					let t193: R<1> = R([vandq_u32(t95[0], live[0])]);
					if any(&t193) {
						let t194: R<1> = R([vcneq_u32(x12[0], t7[0])]);
						let mut t195 = Z1;
						let t196: R<1> = R([vandq_u32(t193[0], t194[0])]);
						let t197: R<1> = R([vbicq_u32(t193[0], t194[0])]);
						if any(&t196) {
							let t198 = i7a68797cd660de3d(l, lid0, t196, x0b, x0i, x1, x12, x2, x3, x4, x6);
							t195 = R([vbslq_u32(t196[0], t198[0], t195[0])]);
						}
						{
							t195 = R([vbslq_u32(t197[0], x6[0], t195[0])]);
						}
						res = R([vbslq_u32(t193[0], t195[0], res[0])]);
						live = R([vbicq_u32(live[0], t193[0])]);
					}
				}
			}
		}
		if any(&live) {
			let t199 = ix_on(live, t0);
			let t200 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t199, 120);
			let t201: R<1>;
			let t202 = bits(&live);
			if t202.count_ones() <= 2 {
				let t203 = core::mem::transmute::<R<2>, [u32; 16]>(t200);
				let t204 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t205 = [0u32; 8];
				let mut t206 = t202;
				while t206 != 0 {
					let j = t206.trailing_zeros() as usize;
					t206 &= t206 - 1;
					let t207: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t208 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), ((t203[8 + j] as u64) << 32 | t203[j] as u64) as usize as *const u8, t207, t204[j]);
					t205[j] = t208;
				}
				t201 = core::mem::transmute::<[u32; 8], R<1>>(t205);
			} else {
				t201 = i173f440489d068de(l, lid0, live, t200, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x16 = t201;
			let t209: R<1> = R([vcneq_u32(x16[0], t7[0])]);
			let t210: R<1> = R([vandq_u32(live[0], t209[0])]);
			if any(&t210) {
				let t211: R<1>;
				let t212 = bits(&t210);
				if t212.count_ones() <= 2 {
					let t213 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
					let mut t214 = [0u32; 8];
					let mut t215 = t212;
					while t215 != 0 {
						let j = t215.trailing_zeros() as usize;
						t215 &= t215 - 1;
						let t216: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t217 = i652e6620f433241a(l, lid0, splat(u32::MAX), t216, t213[j]);
						t214[j] = t217;
					}
					t211 = core::mem::transmute::<[u32; 8], R<1>>(t214);
				} else {
					t211 = i91ca01abcac2a8ea(l, lid0, t210, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x17 = t211;
				let t218: R<1>;
				let t219 = bits(&t210);
				if t219.count_ones() <= 2 {
					let t220 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
					let mut t221 = [0u32; 8];
					let mut t222 = t219;
					while t222 != 0 {
						let j = t222.trailing_zeros() as usize;
						t222 &= t222 - 1;
						let t223: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t224 = i7081941516efe9cd(l, lid0, splat(u32::MAX), t223, t220[j]);
						t221[j] = t224;
					}
					t218 = core::mem::transmute::<[u32; 8], R<1>>(t221);
				} else {
					t218 = iea8db5a70420b40d(l, lid0, t210, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x18 = t218;
				let t225: R<1> = R([vcgeq_u32(x17[0], x18[0])]);
				let t226: R<1> = R([vandq_u32(t210[0], t225[0])]);
				{
					res = R([vbslq_u32(t226[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t226[0])]);
				}
				let t227: R<1> = R([vandq_u32(t210[0], live[0])]);
				if any(&t227) {
					let t228 = ix_on(t227, t0);
					let t229 = ld_u64(x0b as *const u8, t228, 120);
					let t230: R<2>;
					let t231 = bits(&t227);
					if t231.count_ones() <= 2 {
						let t232 = core::mem::transmute::<R<2>, [u32; 16]>(t229);
						let t233 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
						let mut t234 = [0u32; 16];
						let mut t235 = t231;
						while t235 != 0 {
							let j = t235.trailing_zeros() as usize;
							t235 &= t235 - 1;
							let t236: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t237 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), ((t232[8 + j] as u64) << 32 | t232[j] as u64) as usize as *const u8, t236, t233[j]);
							let t238: u64 = t237 as usize as u64;
							t234[j] = t238 as u32;
							t234[8 + j] = (t238 >> 32) as u32;
						}
						t230 = core::mem::transmute::<[u32; 16], R<2>>(t234);
					} else {
						t230 = i47e8eb63fcaf4db5(l, lid0, t227, t229, x0b.wrapping_add(40u64 as usize), x0i, x16);
					}
					x19 = t230;
					let t239 = addrs_w(x19, t227);
					x20 = x17;
					let mut t240 = t227;
					loop {
						let t241: R<1> = R([vcltq_u32(x20[0], x18[0])]);
						t240 = R([vandq_u32(t240[0], t241[0])]);
						if !any(&t240) { break; }
						let mut t242 = Z1;
						let t243 = ix_on(t240, t0);
						let t244 = ld_u64(x0b as *const u8, t243, 120);
						let t245: R<2>;
						let t246 = bits(&t240);
						if t246.count_ones() <= 2 {
							let t247 = core::mem::transmute::<R<2>, [u32; 16]>(t244);
							let mut t248 = [0u32; 16];
							let mut t249 = t246;
							while t249 != 0 {
								let j = t249.trailing_zeros() as usize;
								t249 &= t249 - 1;
								let t250 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), ((t247[8 + j] as u64) << 32 | t247[j] as u64) as usize as *const u8);
								let t251: u64 = t250 as usize as u64;
								t248[j] = t251 as u32;
								t248[8 + j] = (t251 >> 32) as u32;
							}
							t245 = core::mem::transmute::<[u32; 16], R<2>>(t248);
						} else {
							t245 = i69fd804c4ed87f4a(l, lid0, t240, t244);
						}
						i452c62fb3619d241(l, lid0, t240, t245, 1u32);
						let t252 = i93d9a3900e0e6fd6(l, lid0, t240, x0b, x0i, x1, x19, x20);
						let t253: R<1> = R([vmvnq_u32(t252[0])]);
						let t254: R<1> = R([vandq_u32(t240[0], t253[0])]);
						if any(&t254) {
							t242 = R([vorrq_u32(t242[0], t254[0])]);
						}
						let t255: R<1> = R([vbicq_u32(vandq_u32(t240[0], live[0]), t242[0])]);
						if any(&t255) {
							let t256: R<1>;
							let t257 = bits(&t255);
							if t257.count_ones() <= 2 {
								let t258 = core::mem::transmute::<R<2>, [u32; 16]>(x19);
								let t259 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
								let mut t260 = [0u32; 8];
								let mut t261 = t257;
								while t261 != 0 {
									let j = t261.trailing_zeros() as usize;
									t261 &= t261 - 1;
									let t262 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t258[8 + j] as u64) << 32 | t258[j] as u64) as usize as *const u8, t259[j]);
									t260[j] = t262 as u32;
								}
								t256 = core::mem::transmute::<[u32; 8], R<1>>(t260);
							} else {
								t256 = i1c16358baa90b734(l, lid0, t255, x19, x20);
							}
							let t263: R<1>;
							let t264 = bits(&t255);
							if t264.count_ones() <= 2 {
								let t265 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
								let t266 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
								let t267 = core::mem::transmute::<R<1>, [u32; 8]>(t256);
								let t268 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
								let t269 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
								let t270 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
								let mut t271 = [0u32; 8];
								let mut t272 = t264;
								while t272 != 0 {
									let j = t272.trailing_zeros() as usize;
									t272 &= t272 - 1;
									let t273 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t265[j], t266[j], t267[j] as i32, ((t268[8 + j] as u64) << 32 | t268[j] as u64) as usize as *const u8, t269[j], t270[j]);
									t271[j] = t273;
								}
								t263 = core::mem::transmute::<[u32; 8], R<1>>(t271);
							} else {
								t263 = i44f6a453d4a45f6f(l, lid0, t255, x0b, x0i, x1, x20, t256, x3, x4, x6);
							}
							x6 = R([vbslq_u32(t255[0], t263[0], x6[0])]);
							if x2 {
								res = R([vbslq_u32(t255[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t255[0])]);
							}
						}
						let t274: R<1> = R([vandq_u32(t240[0], live[0])]);
						let t275 = x20;
						x20 = R([vsubq_u32(x20[0], t274[0])]);
						t240 = R([vandq_u32(t240[0], live[0])]);
					}
					let t276: R<1> = R([vandq_u32(t227[0], live[0])]);
					if any(&t276) {
						res = R([vbslq_u32(t276[0], x6[0], res[0])]);
						live = R([vbicq_u32(live[0], t276[0])]);
					}
				}
			}
			if any(&live) {
				let t277: R<1>;
				let t278 = bits(&live);
				if t278.count_ones() <= 2 {
					let mut t279 = [0u32; 8];
					let mut t280 = t278;
					while t280 != 0 {
						let j = t280.trailing_zeros() as usize;
						t280 &= t280 - 1;
						let t281: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t282 = i1f502b1cead83b08(l, lid0, splat(u32::MAX), t281);
						t279[j] = if t282 { u32::MAX } else { 0 };
					}
					t277 = core::mem::transmute::<[u32; 8], R<1>>(t279);
				} else {
					t277 = i7813a1234be5318a(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t283: R<1> = R([vmvnq_u32(t277[0])]);
				let t284: R<1> = R([vandq_u32(live[0], t283[0])]);
				{
					res = R([vbslq_u32(t284[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t284[0])]);
				}
				if any(&live) {
					let t285 = ix_on(live, t0);
					let t286 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t285, 120);
					let t287: R<1>;
					let t288 = bits(&live);
					if t288.count_ones() <= 2 {
						let t289 = core::mem::transmute::<R<2>, [u32; 16]>(t286);
						let t290 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
						let mut t291 = [0u32; 8];
						let mut t292 = t288;
						while t292 != 0 {
							let j = t292.trailing_zeros() as usize;
							t292 &= t292 - 1;
							let t293 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t289[8 + j] as u64) << 32 | t289[j] as u64) as usize as *const u8, t290[j], 2u32);
							t291[j] = t293;
						}
						t287 = core::mem::transmute::<[u32; 8], R<1>>(t291);
					} else {
						t287 = i5fc9e3d704c246fd(l, lid0, live, t286, x5, 2u32);
					}
					x21 = R([vbslq_u32(live[0], t287[0], x21[0])]);
					let t294 = ix_on(live, t0);
					let t295 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t294, 120);
					let t296: R<1>;
					let t297 = bits(&live);
					if t297.count_ones() <= 2 {
						let t298 = core::mem::transmute::<R<2>, [u32; 16]>(t295);
						let t299 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
						let mut t300 = [0u32; 8];
						let mut t301 = t297;
						while t301 != 0 {
							let j = t301.trailing_zeros() as usize;
							t301 &= t301 - 1;
							let t302 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t298[8 + j] as u64) << 32 | t298[j] as u64) as usize as *const u8, t299[j], 3u32);
							t300[j] = t302;
						}
						t296 = core::mem::transmute::<[u32; 8], R<1>>(t300);
					} else {
						t296 = i5fc9e3d704c246fd(l, lid0, live, t295, x5, 3u32);
					}
					x22 = t296;
					let t303 = ix_on(live, t0);
					let t304 = ld_u64(x0b as *const u8, t303, 120);
					let t305: R<1>;
					let t306 = bits(&live);
					if t306.count_ones() <= 2 {
						let t307 = core::mem::transmute::<R<2>, [u32; 16]>(t304);
						let t308 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
						let mut t309 = [0u32; 8];
						let mut t310 = t306;
						while t310 != 0 {
							let j = t310.trailing_zeros() as usize;
							t310 &= t310 - 1;
							let t311 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t307[8 + j] as u64) << 32 | t307[j] as u64) as usize as *const u8, t308[j]);
							t309[j] = vgetq_lane_u32::<0>(t311[0]);
						}
						t305 = core::mem::transmute::<[u32; 8], R<1>>(t309);
					} else {
						t305 = ia931b8b27c609d86(l, lid0, live, t304, x21);
					}
					x23 = t305;
					let t312 = ix_on(live, t0);
					let t313 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t312, 120);
					let t314: R<1>;
					let t315 = bits(&live);
					if t315.count_ones() <= 2 {
						let t316 = core::mem::transmute::<R<2>, [u32; 16]>(t313);
						let t317 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
						let mut t318 = [0u32; 8];
						let mut t319 = t315;
						while t319 != 0 {
							let j = t319.trailing_zeros() as usize;
							t319 &= t319 - 1;
							let t320 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t316[8 + j] as u64) << 32 | t316[j] as u64) as usize as *const u8, t317[j]);
							t318[j] = if t320 { u32::MAX } else { 0 };
						}
						t314 = core::mem::transmute::<[u32; 8], R<1>>(t318);
					} else {
						t314 = i9b718872bf565273(l, lid0, live, t313, x1);
					}
					let mut t321 = Z1;
					let t322: R<1> = R([vandq_u32(live[0], t314[0])]);
					let t323: R<1> = R([vbicq_u32(live[0], t314[0])]);
					{
						let t324 = splat((-1i32) as u32);
						t321 = R([vbslq_u32(t322[0], t324[0], t321[0])]);
					}
					{
						let t325 = splat(1i32 as u32);
						t321 = R([vbslq_u32(t323[0], t325[0], t321[0])]);
					}
					x24 = t321;
					let t326: R<1>;
					let t327 = bits(&live);
					if t327.count_ones() <= 2 {
						let mut t328 = [0u32; 8];
						let mut t329 = t327;
						while t329 != 0 {
							let j = t329.trailing_zeros() as usize;
							t329 &= t329 - 1;
							let t330 = i52f5e057e1108c9d(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)));
							t328[j] = vgetq_lane_u32::<0>(t330[0]);
						}
						t326 = core::mem::transmute::<[u32; 8], R<1>>(t328);
					} else {
						t326 = i9ff2b72a6705cdb7(l, lid0, live, x0b, x0i);
					}
					x25 = R([vbslq_u32(live[0], t326[0], x25[0])]);
					let t331: R<1>;
					let t332 = bits(&live);
					if t332.count_ones() <= 2 {
						let t333 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
						let t334 = core::mem::transmute::<R<1>, [u32; 8]>(x25);
						let mut t335 = [0u32; 8];
						let mut t336 = t332;
						while t336 != 0 {
							let j = t336.trailing_zeros() as usize;
							t336 &= t336 - 1;
							let t337: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t338 = if9baf0ef4d8a2ea8(l, lid0, splat(u32::MAX), t337, t333[j] as i32, t334[j] != 0);
							t335[j] = if t338 { u32::MAX } else { 0 };
						}
						t331 = core::mem::transmute::<[u32; 8], R<1>>(t335);
					} else {
						t331 = i92f50a85705ca457(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x24, x25);
					}
					x26 = t331;
					let t339: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
					let t340: R<1>;
					let t341 = bits(&live);
					if t341.count_ones() <= 2 {
						let t342 = core::mem::transmute::<R<1>, [u32; 8]>(t339);
						let t343 = core::mem::transmute::<R<1>, [u32; 8]>(x25);
						let mut t344 = [0u32; 8];
						let mut t345 = t341;
						while t345 != 0 {
							let j = t345.trailing_zeros() as usize;
							t345 &= t345 - 1;
							let t346: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t347 = if9baf0ef4d8a2ea8(l, lid0, splat(u32::MAX), t346, t342[j] as i32, t343[j] != 0);
							t344[j] = if t347 { u32::MAX } else { 0 };
						}
						t340 = core::mem::transmute::<[u32; 8], R<1>>(t344);
					} else {
						t340 = i92f50a85705ca457(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t339, x25);
					}
					x27 = t340;
					let t348: R<1> = R([vceqq_u32(x22[0], t7[0])]);
					let t349: R<1> = R([vandq_u32(live[0], t348[0])]);
					if any(&t349) {
						let t350: R<1> = R([vceqq_u32(x21[0], t7[0])]);
						let t351: R<1> = R([vmvnq_u32(x27[0])]);
						let t352: R<1> = R([vorrq_u32(t350[0], t351[0])]);
						let t353: R<1> = R([vandq_u32(t349[0], t352[0])]);
						{
							res = R([vbslq_u32(t353[0], t6[0], res[0])]);
							live = R([vbicq_u32(live[0], t353[0])]);
						}
						let t354: R<1> = R([vandq_u32(t349[0], live[0])]);
						if any(&t354) {
							let t355 = ix_on(t354, t0);
							let t356 = ld_u64(x0b as *const u8, t355, 120);
							let t357 = i759d10f533d75784(l, lid0, t354, t356, x21);
							let t358 = core::mem::transmute::<R<1>, [u32; 8]>(t354);
							for j in 0..8 { if t358[j] != 0 { core::ptr::copy(((t357.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							x29 = idbb6018b887d2e5d(l, lid0, t354, x28.as_mut_ptr() as *const u8, 0u32);
							let mut t359 = t354;
							loop {
								let t360: R<1> = R([vcneq_u32(x29[0], t7[0])]);
								t359 = R([vandq_u32(t359[0], t360[0])]);
								if !any(&t359) { break; }
								let mut t361 = Z1;
								let t362 = id0844bb25f5de140(l, lid0, t359, x0b, x0i, x1, x5, x21, x29);
								let t363: R<1> = R([vmvnq_u32(t362[0])]);
								let t364: R<1> = R([vbicq_u32(t359[0], t363[0])]);
								let mut t365: R<1> = t363;
								if any(&t364) {
									let t366 = i59be2b1a484bcae5(l, lid0, t364, x0b, x0i, x1, x5, x29, -1i32);
									let t367: R<1> = R([vmvnq_u32(t366[0])]);
									t365 = R([vbslq_u32(t364[0], t367[0], t365[0])]);
								}
								let t368: R<1> = R([vandq_u32(t359[0], t365[0])]);
								if any(&t368) {
									t361 = R([vorrq_u32(t361[0], t368[0])]);
								}
								let t369: R<1> = R([vbicq_u32(vandq_u32(t359[0], live[0]), t361[0])]);
								if any(&t369) {
									let t370: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
									let t371: R<1>;
									let t372 = bits(&t369);
									if t372.count_ones() <= 2 {
										let t373 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
										let t374 = core::mem::transmute::<R<1>, [u32; 8]>(x29);
										let t375 = core::mem::transmute::<R<1>, [u32; 8]>(t370);
										let t376 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
										let t377 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
										let t378 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
										let mut t379 = [0u32; 8];
										let mut t380 = t372;
										while t380 != 0 {
											let j = t380.trailing_zeros() as usize;
											t380 &= t380 - 1;
											let t381 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t373[j], t374[j], t375[j] as i32, ((t376[8 + j] as u64) << 32 | t376[j] as u64) as usize as *const u8, t377[j], t378[j]);
											t379[j] = t381;
										}
										t371 = core::mem::transmute::<[u32; 8], R<1>>(t379);
									} else {
										t371 = i44f6a453d4a45f6f(l, lid0, t369, x0b, x0i, x1, x29, t370, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t369[0], t371[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t369[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t369[0])]);
									}
								}
								let t382: R<1> = R([vandq_u32(t359[0], live[0])]);
								let t383 = idbb6018b887d2e5d(l, lid0, t382, x28.as_mut_ptr() as *const u8, 0u32);
								x29 = R([vbslq_u32(t382[0], t383[0], x29[0])]);
								t359 = R([vandq_u32(t359[0], live[0])]);
							}
							let t384: R<1> = R([vandq_u32(t354[0], live[0])]);
							if any(&t384) {
								res = R([vbslq_u32(t384[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t384[0])]);
							}
						}
					}
					if any(&live) {
						let t385 = ix_on(live, t0);
						let t386 = ld_u64(x0b as *const u8, t385, 120);
						let t387: R<2>;
						let t388 = bits(&live);
						if t388.count_ones() <= 2 {
							let t389 = core::mem::transmute::<R<2>, [u32; 16]>(t386);
							let mut t390 = [0u32; 16];
							let mut t391 = t388;
							while t391 != 0 {
								let j = t391.trailing_zeros() as usize;
								t391 &= t391 - 1;
								let t392 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), ((t389[8 + j] as u64) << 32 | t389[j] as u64) as usize as *const u8);
								let t393: u64 = t392 as usize as u64;
								t390[j] = t393 as u32;
								t390[8 + j] = (t393 >> 32) as u32;
							}
							t387 = core::mem::transmute::<[u32; 16], R<2>>(t390);
						} else {
							t387 = i69fd804c4ed87f4a(l, lid0, live, t386);
						}
						x30 = t387;
						let t394 = addrs_w(x30, live);
						x31 = R([vbslq_u32(live[0], x23[0], x31[0])]);
						let mut t395 = Z1;
						let t396: R<1> = R([vandq_u32(live[0], x26[0])]);
						let t397: R<1> = R([vbicq_u32(live[0], x26[0])]);
						if any(&t396) {
							let t398 = ix_on(t396, t0);
							let t399 = ld_u64(x0b as *const u8, t398, 120);
							let t400: R<1>;
							let t401 = bits(&t396);
							if t401.count_ones() <= 2 {
								let t402 = core::mem::transmute::<R<2>, [u32; 16]>(t399);
								let t403 = core::mem::transmute::<R<1>, [u32; 8]>(x22);
								let mut t404 = [0u32; 8];
								let mut t405 = t401;
								while t405 != 0 {
									let j = t405.trailing_zeros() as usize;
									t405 &= t405 - 1;
									let t406 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t402[8 + j] as u64) << 32 | t402[j] as u64) as usize as *const u8, t403[j]);
									t404[j] = vgetq_lane_u32::<0>(t406[0]);
								}
								t400 = core::mem::transmute::<[u32; 8], R<1>>(t404);
							} else {
								t400 = ia931b8b27c609d86(l, lid0, t396, t399, x22);
							}
							t395 = R([vbslq_u32(t396[0], t400[0], t395[0])]);
						}
						{
							t395 = R([vbslq_u32(t397[0], x23[0], t395[0])]);
						}
						x32 = R([vbslq_u32(live[0], t395[0], x32[0])]);
						let mut t407 = live;
						loop {
							let t408: R<1> = R([vcltq_u32(x31[0], x32[0])]);
							t407 = R([vandq_u32(t407[0], t408[0])]);
							if !any(&t407) { break; }
							let mut t409 = Z1;
							i452c62fb3619d241(l, lid0, t407, x30, 1u32);
							let t410 = ix_on(t407, t0);
							let t411 = ld_u64(x0b as *const u8, t410, 120);
							let t412 = i528d0ba5eb22eeb9(l, lid0, t407, t411, x22, x31);
							let t413: R<1> = R([vmvnq_u32(t412[0])]);
							let t414: R<1> = R([vbicq_u32(t407[0], t413[0])]);
							let mut t415: R<1> = t413;
							if any(&t414) {
								let t416 = id0844bb25f5de140(l, lid0, t414, x0b, x0i, x1, x5, x22, x31);
								let t417: R<1> = R([vmvnq_u32(t416[0])]);
								t415 = R([vbslq_u32(t414[0], t417[0], t415[0])]);
							}
							let t418: R<1> = R([vbicq_u32(t407[0], t415[0])]);
							let mut t419: R<1> = t415;
							if any(&t418) {
								let t420 = i59be2b1a484bcae5(l, lid0, t418, x0b, x0i, x1, x5, x31, 1i32);
								let t421: R<1> = R([vmvnq_u32(t420[0])]);
								t419 = R([vbslq_u32(t418[0], t421[0], t419[0])]);
							}
							let t422: R<1> = R([vandq_u32(t407[0], t419[0])]);
							if any(&t422) {
								t409 = R([vorrq_u32(t409[0], t422[0])]);
							}
							let t423: R<1> = R([vbicq_u32(vandq_u32(t407[0], live[0]), t409[0])]);
							if any(&t423) {
								let t424: R<1>;
								let t425 = bits(&t423);
								if t425.count_ones() <= 2 {
									let t426 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
									let t427 = core::mem::transmute::<R<1>, [u32; 8]>(x31);
									let t428 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
									let t429 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
									let t430 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let t431 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
									let mut t432 = [0u32; 8];
									let mut t433 = t425;
									while t433 != 0 {
										let j = t433.trailing_zeros() as usize;
										t433 &= t433 - 1;
										let t434 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t426[j], t427[j], t428[j] as i32, ((t429[8 + j] as u64) << 32 | t429[j] as u64) as usize as *const u8, t430[j], t431[j]);
										t432[j] = t434;
									}
									t424 = core::mem::transmute::<[u32; 8], R<1>>(t432);
								} else {
									t424 = i44f6a453d4a45f6f(l, lid0, t423, x0b, x0i, x1, x31, x24, x3, x4, x6);
								}
								x6 = R([vbslq_u32(t423[0], t424[0], x6[0])]);
								if x2 {
									res = R([vbslq_u32(t423[0], x6[0], res[0])]);
									live = R([vbicq_u32(live[0], t423[0])]);
								}
							}
							let t435: R<1> = R([vandq_u32(t407[0], live[0])]);
							let t436 = x31;
							x31 = R([vsubq_u32(x31[0], t435[0])]);
							t407 = R([vandq_u32(t407[0], live[0])]);
						}
						if any(&live) {
							let t437: R<1> = R([vceqq_u32(x21[0], t7[0])]);
							let t438: R<1> = R([vmvnq_u32(x27[0])]);
							let t439: R<1> = R([vorrq_u32(t437[0], t438[0])]);
							let t440: R<1> = R([vandq_u32(live[0], t439[0])]);
							{
								res = R([vbslq_u32(t440[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t440[0])]);
							}
							if any(&live) {
								x33 = R([vbslq_u32(live[0], x22[0], x33[0])]);
								let mut t441 = live;
								loop {
									let t442: R<1> = R([vcneq_u32(x33[0], t7[0])]);
									let t443: R<1> = R([vcneq_u32(x33[0], x21[0])]);
									let t444: R<1> = R([vandq_u32(t442[0], t443[0])]);
									t441 = R([vandq_u32(t441[0], t444[0])]);
									if !any(&t441) { break; }
									let t445 = ix_on(t441, t0);
									let t446 = ld_u64(x0b as *const u8, t445, 120);
									let t447 = i8606449c724b172b(l, lid0, t441, t446, x33);
									let t448 = iota(0u32);
									let t449 = ix_on(t441, t448);
									let t450 = ld_u32((t447.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t449, 80);
									x33 = R([vbslq_u32(t441[0], t450[0], x33[0])]);
								}
								let t451: R<1> = R([vceqq_u32(x33[0], x21[0])]);
								let t452: R<1> = R([vandq_u32(live[0], t451[0])]);
								if any(&t452) {
									x33 = x22;
									let mut t453 = t452;
									loop {
										let t454: R<1> = R([vcneq_u32(x33[0], x21[0])]);
										t453 = R([vandq_u32(t453[0], t454[0])]);
										if !any(&t453) { break; }
										let mut t455 = Z1;
										let t456 = ix_on(t453, t0);
										let t457 = ld_u64(x0b as *const u8, t456, 120);
										let t458 = i8606449c724b172b(l, lid0, t453, t457, x33);
										x35 = 0u32;
										let t459: R<1>;
										let t460 = bits(&t453);
										if t460.count_ones() <= 2 {
											let mut t461 = [0u32; 8];
											let mut t462 = t460;
											while t462 != 0 {
												let j = t462.trailing_zeros() as usize;
												t462 &= t462 - 1;
												let t463: *const u8 = ((t458.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t464 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t463);
												t461[j] = t464;
											}
											t459 = core::mem::transmute::<[u32; 8], R<1>>(t461);
										} else {
											t459 = i54e2521cc0e44927(l, lid0, t453, t458.as_ptr() as *const u8, 0u32);
										}
										x36 = t459;
										let mut t465 = t453;
										loop {
											let t466 = splat(x35);
											let t467: R<1> = R([vcltq_u32(t466[0], x36[0])]);
											t465 = R([vandq_u32(t465[0], t467[0])]);
											if !any(&t465) { break; }
											let mut t468 = Z1;
											i452c62fb3619d241(l, lid0, t465, x30, 1u32);
											let t469 = ix_on(t465, t0);
											let t470 = ld_u64(x0b as *const u8, t469, 120);
											let t471 = splat(x35);
											x37 = i9a1fe2a11c6bd03a(l, lid0, t465, t470, t458.as_ptr() as *const u8, 0u32, t471);
											let t472: R<1> = R([vceqq_u32(x37[0], t7[0])]);
											let t473: R<1> = R([vcgeq_u32(x37[0], x23[0])]);
											let t474: R<1> = R([vorrq_u32(t472[0], t473[0])]);
											let t475: R<1> = R([vbicq_u32(t465[0], t474[0])]);
											let mut t476: R<1> = t474;
											if any(&t475) {
												let t477 = ix_on(t475, t0);
												let t478 = ld_u64(x0b as *const u8, t477, 120);
												let t479 = iota(0u32);
												let t480 = ix_on(t475, t479);
												let t481 = ld_u32((t458.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t480, 80);
												let t482 = i528d0ba5eb22eeb9(l, lid0, t475, t478, t481, x37);
												let t483: R<1> = R([vmvnq_u32(t482[0])]);
												t476 = R([vbslq_u32(t475[0], t483[0], t476[0])]);
											}
											let t484: R<1> = R([vbicq_u32(t465[0], t476[0])]);
											let mut t485: R<1> = t476;
											if any(&t484) {
												let t486 = id0844bb25f5de140(l, lid0, t484, x0b, x0i, x1, x5, x21, x37);
												let t487: R<1> = R([vmvnq_u32(t486[0])]);
												t485 = R([vbslq_u32(t484[0], t487[0], t485[0])]);
											}
											let t488: R<1> = R([vbicq_u32(t465[0], t485[0])]);
											let mut t489: R<1> = t485;
											if any(&t488) {
												let t490 = i59be2b1a484bcae5(l, lid0, t488, x0b, x0i, x1, x5, x37, -1i32);
												let t491: R<1> = R([vmvnq_u32(t490[0])]);
												t489 = R([vbslq_u32(t488[0], t491[0], t489[0])]);
											}
											let t492: R<1> = R([vandq_u32(t465[0], t489[0])]);
											if any(&t492) {
												t468 = R([vorrq_u32(t468[0], t492[0])]);
											}
											let t493: R<1> = R([vbicq_u32(vandq_u32(t465[0], live[0]), t468[0])]);
											if any(&t493) {
												let t494: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
												let t495: R<1>;
												let t496 = bits(&t493);
												if t496.count_ones() <= 2 {
													let t497 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
													let t498 = core::mem::transmute::<R<1>, [u32; 8]>(x37);
													let t499 = core::mem::transmute::<R<1>, [u32; 8]>(t494);
													let t500 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
													let t501 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
													let t502 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
													let mut t503 = [0u32; 8];
													let mut t504 = t496;
													while t504 != 0 {
														let j = t504.trailing_zeros() as usize;
														t504 &= t504 - 1;
														let t505 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t497[j], t498[j], t499[j] as i32, ((t500[8 + j] as u64) << 32 | t500[j] as u64) as usize as *const u8, t501[j], t502[j]);
														t503[j] = t505;
													}
													t495 = core::mem::transmute::<[u32; 8], R<1>>(t503);
												} else {
													t495 = i44f6a453d4a45f6f(l, lid0, t493, x0b, x0i, x1, x37, t494, x3, x4, x6);
												}
												x6 = R([vbslq_u32(t493[0], t495[0], x6[0])]);
												if x2 {
													res = R([vbslq_u32(t493[0], x6[0], res[0])]);
													live = R([vbicq_u32(live[0], t493[0])]);
												}
											}
											let t506: R<1> = R([vandq_u32(t465[0], live[0])]);
											let t507 = x35;
											x35 = x35.wrapping_add(1u32);
											t465 = R([vandq_u32(t465[0], live[0])]);
										}
										let t508: R<1> = R([vbicq_u32(vandq_u32(t453[0], live[0]), t455[0])]);
										if any(&t508) {
											let t509 = iota(0u32);
											let t510 = ix_on(t508, t509);
											let t511 = ld_u32((t458.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t510, 80);
											x33 = R([vbslq_u32(t508[0], t511[0], x33[0])]);
										}
										let t512: R<1> = R([vandq_u32(t453[0], live[0])]);
										t453 = R([vandq_u32(t453[0], live[0])]);
									}
									let t513: R<1> = R([vandq_u32(t452[0], live[0])]);
									if any(&t513) {
										res = R([vbslq_u32(t513[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t513[0])]);
									}
								}
								if any(&live) {
									x38 = 0u32;
									let mut t514 = live;
									loop {
										let t515 = splat(x38);
										let t516: R<1> = R([vcltq_u32(t515[0], x23[0])]);
										t514 = R([vandq_u32(t514[0], t516[0])]);
										if !any(&t514) { break; }
										let mut t517 = Z1;
										i452c62fb3619d241(l, lid0, t514, x30, 1u32);
										let t518 = ix_on(t514, t0);
										let t519 = ld_u64(x0b as *const u8, t518, 120);
										let t520 = splat(x38);
										let t521 = i528d0ba5eb22eeb9(l, lid0, t514, t519, x21, t520);
										let t522: R<1> = R([vmvnq_u32(t521[0])]);
										let t523: R<1> = R([vbicq_u32(t514[0], t522[0])]);
										let mut t524: R<1> = t522;
										if any(&t523) {
											let t525 = ix_on(t523, t0);
											let t526 = ld_u64(x0b as *const u8, t525, 120);
											let t527 = splat(x38);
											let t528 = i528d0ba5eb22eeb9(l, lid0, t523, t526, x22, t527);
											t524 = R([vbslq_u32(t523[0], t528[0], t524[0])]);
										}
										let t529: R<1> = R([vbicq_u32(t514[0], t524[0])]);
										let mut t530: R<1> = t524;
										if any(&t529) {
											let t531 = splat(x38);
											let t532 = id0844bb25f5de140(l, lid0, t529, x0b, x0i, x1, x5, x21, t531);
											let t533: R<1> = R([vmvnq_u32(t532[0])]);
											t530 = R([vbslq_u32(t529[0], t533[0], t530[0])]);
										}
										let t534: R<1> = R([vbicq_u32(t514[0], t530[0])]);
										let mut t535: R<1> = t530;
										if any(&t534) {
											let t536 = splat(x38);
											let t537 = i59be2b1a484bcae5(l, lid0, t534, x0b, x0i, x1, x5, t536, -1i32);
											let t538: R<1> = R([vmvnq_u32(t537[0])]);
											t535 = R([vbslq_u32(t534[0], t538[0], t535[0])]);
										}
										let t539: R<1> = R([vandq_u32(t514[0], t535[0])]);
										if any(&t539) {
											t517 = R([vorrq_u32(t517[0], t539[0])]);
										}
										let t540: R<1> = R([vbicq_u32(vandq_u32(t514[0], live[0]), t517[0])]);
										if any(&t540) {
											let t541: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
											let t542: R<1>;
											let t543 = bits(&t540);
											if t543.count_ones() <= 2 {
												let t544 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
												let t545 = core::mem::transmute::<R<1>, [u32; 8]>(t541);
												let t546 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
												let t547 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
												let t548 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
												let mut t549 = [0u32; 8];
												let mut t550 = t543;
												while t550 != 0 {
													let j = t550.trailing_zeros() as usize;
													t550 &= t550 - 1;
													let t551 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t544[j], x38, t545[j] as i32, ((t546[8 + j] as u64) << 32 | t546[j] as u64) as usize as *const u8, t547[j], t548[j]);
													t549[j] = t551;
												}
												t542 = core::mem::transmute::<[u32; 8], R<1>>(t549);
											} else {
												let t552 = splat(x38);
												t542 = i44f6a453d4a45f6f(l, lid0, t540, x0b, x0i, x1, t552, t541, x3, x4, x6);
											}
											x6 = R([vbslq_u32(t540[0], t542[0], x6[0])]);
											if x2 {
												res = R([vbslq_u32(t540[0], x6[0], res[0])]);
												live = R([vbicq_u32(live[0], t540[0])]);
											}
										}
										let t553: R<1> = R([vandq_u32(t514[0], live[0])]);
										let t554 = x38;
										x38 = x38.wrapping_add(1u32);
										t514 = R([vandq_u32(t514[0], live[0])]);
									}
									if any(&live) {
										res = R([vbslq_u32(live[0], x6[0], res[0])]);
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
	res
}

/// `wave_gate_gate_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i777c9681163b4c6d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ic231b790186eee6d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ic231b790186eee6d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `square_map_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i779b8b49728da34b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u64 = 0;
	let mut x14 = Z2;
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = (x11.wrapping_add(328usize) as *const u64).read_unaligned();
		(x12.wrapping_add(320usize) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(x13)));
		(x12.wrapping_add(328usize) as *mut u64).write_unaligned(x13);
		let t11 = (x11.wrapping_add(336usize) as *const u8).add((x10 as usize) * 8);
		let mut t12: R<2>;
		if all(&live) {
			let t13 = vld2q_u32((t11 as *const u32).add(0));
			t12 = R([t13.0, t13.1]);
		} else {
			let t14 = ix_on(live, t0);
			t12 = ld_u64(x11.wrapping_add(336usize) as *const u8, t14, 8);
		}
		x14 = t12;
		let t15 = x14 * x14;
		let t16 = t15 * x14;
		let t17 = (x12.wrapping_add(336usize) as *const u8).add((x10 as usize) * 8);
		if all(&live) {
			vst2q_u32((t17 as *mut u32).add(0), Reg2(t16[0], t16[1]));
		} else {
			stj_u64(live, t16, |j| (t17 as *mut u64).add(j) as *mut u8);
		}
	}
}

/// `kill_less`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `probe_outside`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i77ba722b8d40a41b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(184u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4294967295u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = x0 + splat64(184u64);
		let t7 = lda_u32(t6, live);
		x3 = iaefc21e0dc26c606(l, lid0, live, x1b, x1i, x2, t7);
		let t8 = x0 + splat64(192u64);
		let t9 = lda_u64(t8, live);
		let t10 = lt64s(x3, t9);
		let t11 = x0 + splat64(200u64);
		let t12 = lda_u64(t11, live);
		let t13 = lt64s(t12, x3);
		let t14: R<1> = R([vorrq_u32(t10[0], t13[0])]);
		res = R([vbslq_u32(live[0], t14[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `fx_inputs`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7813a1234be5318a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t1, 120);
	let t3 = splat(1u32);
	let t4: R<1> = R([vcleq_u32(t2[0], t3[0])]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t5, 120);
	let t7 = splat(2u32);
	let t8: R<1> = R([vceqq_u32(t6[0], t7[0])]);
	res = R([vorrq_u32(t4[0], t8[0])]);
	return res;
}

/// `layer_part_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78259ec671f084b9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(60usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if ((a0) == (4294967295u32)) {
		t0 = splat64(0i64 as u64);
	} else {
		let t1 = splat(a0);
		t0 = i5ed71a725af5884e(l, lid0, live, x0, x1, t1);
	}
	res = t0;
	return res;
}

/// `pl_seen`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7891e1f8175390e0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if ((x2) < (64u32)) {
		let t1 = splat(424u32);
		let t2: R<1> = R([vaddq_u32(x1[0], t1[0])]);
		let t3 = splat(4u32.wrapping_mul(x2));
		let t4: R<1> = R([vaddq_u32(t2[0], t3[0])]);
		let t5 = ix_on(live, t4);
		let t6 = ld_u32(x0 as *const u8, t5, 1);
		t0 = cat_w(lo(t6), Z1);
	} else {
		t0 = splat64(0u64);
	}
	res = t0;
	return res;
}

/// `ch_perm`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78ce11b17dacbd26(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: bool) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let mut t0: bool = x1;
	if t0 {
		t0 = x0 < 2u32;
	}
	let t1: u32;
	if t0 {
		t1 = 1u32.wrapping_sub(x0);
	} else {
		t1 = x0;
	}
	res = t1;
	return res;
}

/// `ch_measure`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78f41f0d89f75e76(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x7: bool = false;
	let mut x27: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x3, mut x6, mut x8, mut x9, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36] = [Z1; 26];
	let [mut x4, mut x5, mut x10, mut x11, mut x14] = [Z2; 5];
	let mut live = k;
	if !any(&live) { return; }
	x3 = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(24u32).wrapping_add(2560u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(24u32))]);
	let t0 = Z1;
	let t1 = words1(x3);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t1[j] as usize * 1));
	let t2 = splat(4u32);
	let t3: R<1> = R([vaddq_u32(x3[0], t2[0])]);
	let t4 = words1(t3);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t4[j] as usize * 1));
	let t5 = splat(8u32);
	let t6: R<1> = R([vaddq_u32(x3[0], t5[0])]);
	let t7 = words1(t6);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t7[j] as usize * 1));
	let t8 = splat(12u32);
	let t9: R<1> = R([vaddq_u32(x3[0], t8[0])]);
	let t10 = words1(t9);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t10[j] as usize * 1));
	let t11 = iota(x2);
	let t12 = ibf5e303eb96b96e9(l, lid0, live, x0, t11);
	let t13 = splat(4294967295u32);
	let t14: R<1> = R([vceqq_u32(t12[0], t13[0])]);
	let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
	{
		live = R([vbicq_u32(live[0], t15[0])]);
	}
	if any(&live) {
		let t16 = splat64(a0 as usize as u64);
		let t17 = splat(a1);
		x4 = ie66e47c31f67939d(l, lid0, live, t16, t17, t11, t0);
		let t18 = splat(1u32);
		x5 = ie66e47c31f67939d(l, lid0, live, t16, t17, t11, t18);
		x6 = ic3c7275db1ca9f10(l, lid0, live, x0, x1, x4, x5);
		x7 = 1i32 != 0;
		x8 = t0;
		x9 = t0;
		let t19 = splat64(0i64 as u64);
		x10 = t19;
		x11 = t19;
		x12 = ifcf376b0e11d9b4f(l, lid0, live, x0, x4, x5, 1i32 != 0, t19, t19);
		let mut t20 = live;
		loop {
			let t21: R<1> = R([vcneq_u32(x12[0], t13[0])]);
			t20 = R([vandq_u32(t20[0], t21[0])]);
			if !any(&t20) { break; }
			let mut t22 = Z1;
			x10 = i28f2cc2fe7408237(l, lid0, t20, x0, x12);
			x11 = ia88efc4e3f2d8073(l, lid0, t20, x0, x12);
			x7 = 0i32 != 0;
			x13 = ie8e949bf2fc88d66(l, lid0, t20, x0, x4, x5, x10, x11);
			let t23 = splat(a2);
			x14 = ie66e47c31f67939d(l, lid0, t20, t16, t23, x12, t2);
			let t24 = x8;
			x8 = R([vsubq_u32(x8[0], t20[0])]);
			let t25 = splat(16u32);
			let t26: R<1> = R([vcgtq_u32(x13[0], t25[0])]);
			let t27: R<1> = R([vceqq_u32(x9[0], t0[0])]);
			let t28: R<1> = R([vandq_u32(t26[0], t27[0])]);
			let t29: R<1> = R([vandq_u32(t20[0], t28[0])]);
			{
				let t30 = splat(2u32);
				x9 = R([vbslq_u32(t29[0], t30[0], x9[0])]);
			}
			let t31: R<2>;
			let t32 = bits(&t20);
			if t32.count_ones() <= 2 {
				let mut t33 = [0u32; 16];
				let mut t34 = t32;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 27u32);
					let t36: u64 = t35 as u64;
					t33[j] = t36 as u32;
					t33[8 + j] = (t36 >> 32) as u32;
				}
				t31 = core::mem::transmute::<[u32; 16], R<2>>(t33);
			} else {
				let t37 = i33c18fc931fb820f(l, lid0, t20, x1, 27u32);
				t31 = splat64(t37 as u64);
			}
			let t38 = eq64(x14, t31);
			let t39: R<1> = R([vandq_u32(t20[0], t38[0])]);
			if any(&t39) {
				let t40 = splat(5u32);
				let t41 = ie66e47c31f67939d(l, lid0, t39, t16, t23, x12, t40);
				let t42: R<1> = R([vceqq_u32(x13[0], t0[0])]);
				let mut t43 = Z1;
				let t44: R<1> = R([vandq_u32(t39[0], t42[0])]);
				let t45: R<1> = R([vbicq_u32(t39[0], t42[0])]);
				{
					t43 = R([vbslq_u32(t44[0], t0[0], t43[0])]);
				}
				{
					let t46: R<1> = R([vsubq_u32(x13[0], t18[0])]);
					t43 = R([vbslq_u32(t45[0], t46[0], t43[0])]);
				}
				let t47: R<1>;
				let t48 = bits(&t39);
				if t48.count_ones() <= 2 {
					let t49 = core::mem::transmute::<R<2>, [u32; 16]>(t41);
					let t50 = core::mem::transmute::<R<1>, [u32; 8]>(t43);
					let mut t51 = [0u32; 8];
					let mut t52 = t48;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = i5b15aa6af28abf99(l, lid0, splat(u32::MAX), x1, ((t49[8 + j] as u64) << 32 | t49[j] as u64) as i64, t50[j]);
						t51[j] = t53;
					}
					t47 = core::mem::transmute::<[u32; 8], R<1>>(t51);
				} else {
					let t54 = splat64(x1 as usize as u64);
					t47 = ib78d51f9eb30ea9d(l, lid0, t39, t54, t41, t43);
				}
				let t55: R<1> = R([vceqq_u32(t47[0], t13[0])]);
				let t56: R<1> = R([vceqq_u32(x9[0], t0[0])]);
				let t57: R<1> = R([vandq_u32(t55[0], t56[0])]);
				let t58: R<1> = R([vandq_u32(t39[0], t57[0])]);
				{
					let t59 = splat(10u32);
					x9 = R([vbslq_u32(t58[0], t59[0], x9[0])]);
				}
				t22 = R([vorrq_u32(t22[0], t39[0])]);
			}
			let t60: R<1> = R([vbicq_u32(vandq_u32(t20[0], live[0]), t22[0])]);
			if any(&t60) {
				let t61: R<2>;
				let t62 = bits(&t60);
				if t62.count_ones() <= 2 {
					let mut t63 = [0u32; 16];
					let mut t64 = t62;
					while t64 != 0 {
						let j = t64.trailing_zeros() as usize;
						t64 &= t64 - 1;
						let t65 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 26u32);
						let t66: u64 = t65 as u64;
						t63[j] = t66 as u32;
						t63[8 + j] = (t66 >> 32) as u32;
					}
					t61 = core::mem::transmute::<[u32; 16], R<2>>(t63);
				} else {
					let t67 = i33c18fc931fb820f(l, lid0, t60, x1, 26u32);
					t61 = splat64(t67 as u64);
				}
				let t68 = eq64(x14, t61);
				let t69: R<1> = R([vbicq_u32(t60[0], t68[0])]);
				let mut t70: R<1> = t68;
				if any(&t69) {
					let t71: R<2>;
					let t72 = bits(&t69);
					if t72.count_ones() <= 2 {
						let mut t73 = [0u32; 16];
						let mut t74 = t72;
						while t74 != 0 {
							let j = t74.trailing_zeros() as usize;
							t74 &= t74 - 1;
							let t75 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 28u32);
							let t76: u64 = t75 as u64;
							t73[j] = t76 as u32;
							t73[8 + j] = (t76 >> 32) as u32;
						}
						t71 = core::mem::transmute::<[u32; 16], R<2>>(t73);
					} else {
						let t77 = i33c18fc931fb820f(l, lid0, t69, x1, 28u32);
						t71 = splat64(t77 as u64);
					}
					let t78 = eq64(x14, t71);
					t70 = R([vbslq_u32(t69[0], t78[0], t70[0])]);
				}
				let t79: R<1> = R([vandq_u32(t60[0], t70[0])]);
				if any(&t79) {
					t22 = R([vorrq_u32(t22[0], t79[0])]);
				}
				let t80: R<1> = R([vbicq_u32(vandq_u32(t60[0], live[0]), t22[0])]);
				if any(&t80) {
					let t81 = splat(5u32);
					let t82 = ie66e47c31f67939d(l, lid0, t80, t16, t23, x12, t81);
					let t83: R<1>;
					let t84 = bits(&t80);
					if t84.count_ones() <= 2 {
						let t85 = core::mem::transmute::<R<2>, [u32; 16]>(t82);
						let t86 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
						let mut t87 = [0u32; 8];
						let mut t88 = t84;
						while t88 != 0 {
							let j = t88.trailing_zeros() as usize;
							t88 &= t88 - 1;
							let t89 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t85[8 + j] as u64) << 32 | t85[j] as u64) as i64, t86[j]);
							t87[j] = t89;
						}
						t83 = core::mem::transmute::<[u32; 8], R<1>>(t87);
					} else {
						let t90 = splat64(x1 as usize as u64);
						t83 = if1a36b5535dd44a3(l, lid0, t80, t90, t82, x13);
					}
					x15 = t83;
					let t91: R<1> = R([vcneq_u32(x15[0], t13[0])]);
					let t92: R<1> = R([vmvnq_u32(x6[0])]);
					let t93: R<1> = R([vandq_u32(t91[0], t92[0])]);
					let t94 = splat(6u32);
					let t95: R<1> = R([vcneq_u32(x15[0], t94[0])]);
					let t96: R<1> = R([vandq_u32(t93[0], t95[0])]);
					let t97: R<1> = R([vceqq_u32(x9[0], t0[0])]);
					let t98: R<1> = R([vandq_u32(t96[0], t97[0])]);
					let t99: R<1> = R([vandq_u32(t80[0], t98[0])]);
					{
						let t100 = splat(3u32);
						x9 = R([vbslq_u32(t99[0], t100[0], x9[0])]);
					}
				}
			}
			let t101: R<1> = R([vandq_u32(t20[0], live[0])]);
			let t102 = ifcf376b0e11d9b4f(l, lid0, t101, x0, x4, x5, x7, x10, x11);
			x12 = R([vbslq_u32(t101[0], t102[0], x12[0])]);
		}
		let t103 = splat64(((-1i32) as i64) as u64);
		let t104 = splat64(((-1i32) as i64) as u64);
		x16 = ie8e949bf2fc88d66(l, lid0, live, x0, x4, x5, t103, t104);
		let t105 = splat(16u32);
		let t106: R<1> = R([vaddq_u32(x3[0], t105[0])]);
		let t107 = ix_on(live, t106);
		x17 = ld_u32(x1 as *const u8, t107, 1);
		let t108 = splat(20u32);
		let t109: R<1> = R([vaddq_u32(x3[0], t108[0])]);
		let t110 = ix_on(live, t109);
		let t111 = ld_u32(x1 as *const u8, t110, 1);
		let t112 = splat(168u32);
		let t113: R<1> = R([vmulq_u32(t112[0], t111[0])]);
		let t114 = splat((x1.wrapping_add(584usize) as *const u32).read_unaligned());
		x18 = R([vaddq_u32(t114[0], t113[0])]);
		let t115 = splat(64u32);
		let t116: R<1> = R([vcgtq_u32(x8[0], t115[0])]);
		let t117: R<1> = R([vandq_u32(live[0], t116[0])]);
		{
			x9 = R([vbslq_u32(t117[0], t18[0], x9[0])]);
		}
		let t118: R<1> = R([vbicq_u32(live[0], t116[0])]);
		{
			let t119: R<1> = R([vcgtq_u32(x16[0], t105[0])]);
			let t120: R<1> = R([vceqq_u32(x9[0], t0[0])]);
			let t121: R<1> = R([vandq_u32(t119[0], t120[0])]);
			let t122: R<1> = R([vandq_u32(t118[0], t121[0])]);
			{
				let t123 = splat(2u32);
				x9 = R([vbslq_u32(t122[0], t123[0], x9[0])]);
			}
			let t124: R<1> = R([vbicq_u32(t118[0], t121[0])]);
			{
				let t125: R<1> = R([vcgtq_u32(x17[0], t0[0])]);
				let t126: R<1> = R([vandq_u32(t125[0], x6[0])]);
				let t127: R<1> = R([vceqq_u32(x9[0], t0[0])]);
				let t128: R<1> = R([vandq_u32(t126[0], t127[0])]);
				let t129: R<1> = R([vandq_u32(t124[0], t128[0])]);
				{
					x9 = R([vbslq_u32(t129[0], t8[0], x9[0])]);
				}
			}
		}
		let t130: R<1> = R([vceqq_u32(x9[0], t0[0])]);
		let t131: R<1> = R([vcgtq_u32(x17[0], t0[0])]);
		let t132: R<1> = R([vandq_u32(t130[0], t131[0])]);
		let t133: R<1> = R([vandq_u32(live[0], t132[0])]);
		if any(&t133) {
			let t134 = i28246c1cfa5f1c22(l, lid0, t133, x0, x1, x18, x17, x4, x5);
			x9 = R([vbslq_u32(t133[0], t134[0], x9[0])]);
		}
		let t135: R<1> = R([vcneq_u32(x9[0], t0[0])]);
		let t136: R<1> = R([vandq_u32(live[0], t135[0])]);
		if any(&t136) {
			let t137: R<1> = R([vaddq_u32(x3[0], t8[0])]);
			let t138 = words1(t137);
			stj_u32(t136, x9, |j| (x1 as *mut u8).add(t138[j] as usize * 1));
			live = R([vbicq_u32(live[0], t136[0])]);
		}
		if any(&live) {
			x22 = i9a07324942149b32(l, lid0, live, x0, x1, x4, x5, 0u32, t0, x18, x17, &mut x19, &mut x20, &mut x21);
			let t139: R<1> = R([vandq_u32(live[0], x6[0])]);
			if any(&t139) {
				let t140: R<1>;
				let t141 = bits(&t139);
				if t141.count_ones() <= 2 {
					let t142 = core::mem::transmute::<R<1>, [u32; 8]>(x22);
					let t143 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
					let t144 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
					let mut t145 = [0u32; 8];
					let mut t146 = t141;
					while t146 != 0 {
						let j = t146.trailing_zeros() as usize;
						t146 &= t146 - 1;
						let t147 = i9e6586e8d9e5d107(l, lid0, splat(u32::MAX), t142[j], t143[j], t144[j]);
						t145[j] = t147;
					}
					t140 = core::mem::transmute::<[u32; 8], R<1>>(t145);
				} else {
					t140 = i3b1cda586e8d6a5b(l, lid0, t139, x22, x19, x16);
				}
				let t148 = words1(x3);
				stj_u32(t139, t140, |j| (x1 as *mut u8).add(t148[j] as usize * 1));
				let t149: R<1> = R([vaddq_u32(x3[0], t2[0])]);
				let t150 = words1(t149);
				stj_u32(t139, t18, |j| (x1 as *mut u8).add(t150[j] as usize * 1));
				let t151: R<1> = R([vshlq_u32(x20[0], vdupq_n_s32((16u32 & 31) as i32))]);
				let t152: R<1> = R([vorrq_u32(x22[0], t151[0])]);
				let t153: R<1> = R([vaddq_u32(x3[0], t5[0])]);
				let t154 = words1(t153);
				stj_u32(t139, t152, |j| (x1 as *mut u8).add(t154[j] as usize * 1));
				live = R([vbicq_u32(live[0], t139[0])]);
			}
			if any(&live) {
				let t155: R<1> = R([vaddq_u32(x22[0], t18[0])]);
				x23 = i3b1cda586e8d6a5b(l, lid0, live, t155, x19, x16);
				let t156 = splat(2u32);
				x24 = R([vaddq_u32(t156[0], x21[0])]);
				x25 = R([vaddq_u32(x22[0], t18[0])]);
				x26 = x20;
				x27 = 0u32;
				let mut t157 = live;
				loop {
					let t158 = splat(x27);
					let t159: R<1> = R([vcltq_u32(t158[0], x17[0])]);
					t157 = R([vandq_u32(t157[0], t159[0])]);
					if !any(&t157) { break; }
					let mut t160 = Z1;
					let t161 = splat(168u32.wrapping_mul(x27));
					x28 = R([vaddq_u32(x18[0], t161[0])]);
					x29 = 1u32;
					loop {
						if !(x29 <= 2u32) { break; }
						let mut t162 = Z1;
						let t163: R<1>;
						if ((x29) == (1u32)) {
							let t164: R<1>;
							let t165 = bits(&t157);
							if t165.count_ones() <= 2 {
								let t166 = core::mem::transmute::<R<1>, [u32; 8]>(x28);
								let mut t167 = [0u32; 8];
								let mut t168 = t165;
								while t168 != 0 {
									let j = t168.trailing_zeros() as usize;
									t168 &= t168 - 1;
									let t169 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t166[j], 32u32);
									t167[j] = t169;
								}
								t164 = core::mem::transmute::<[u32; 8], R<1>>(t167);
							} else {
								let t170 = splat64(x1 as usize as u64);
								t164 = ie9dee7158312ecf0(l, lid0, t157, t170, x28, 32u32);
							}
							t163 = t164;
						} else {
							let t171: R<1>;
							let t172 = bits(&t157);
							if t172.count_ones() <= 2 {
								let t173 = core::mem::transmute::<R<1>, [u32; 8]>(x28);
								let mut t174 = [0u32; 8];
								let mut t175 = t172;
								while t175 != 0 {
									let j = t175.trailing_zeros() as usize;
									t175 &= t175 - 1;
									let t176 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t173[j], 36u32);
									t174[j] = t176;
								}
								t171 = core::mem::transmute::<[u32; 8], R<1>>(t174);
							} else {
								let t177 = splat64(x1 as usize as u64);
								t171 = ie9dee7158312ecf0(l, lid0, t157, t177, x28, 36u32);
							}
							t163 = t171;
						}
						x30 = t163;
						let t178: R<1>;
						if ((x29) == (1u32)) {
							let t179: R<1>;
							let t180 = bits(&t157);
							if t180.count_ones() <= 2 {
								let t181 = core::mem::transmute::<R<1>, [u32; 8]>(x28);
								let mut t182 = [0u32; 8];
								let mut t183 = t180;
								while t183 != 0 {
									let j = t183.trailing_zeros() as usize;
									t183 &= t183 - 1;
									let t184 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t181[j], 16u32);
									t182[j] = t184;
								}
								t179 = core::mem::transmute::<[u32; 8], R<1>>(t182);
							} else {
								let t185 = splat64(x1 as usize as u64);
								t179 = ie9dee7158312ecf0(l, lid0, t157, t185, x28, 16u32);
							}
							let t186: R<1>;
							let t187 = bits(&t157);
							if t187.count_ones() <= 2 {
								let t188 = core::mem::transmute::<R<1>, [u32; 8]>(t179);
								let mut t189 = [0u32; 8];
								let mut t190 = t187;
								while t190 != 0 {
									let j = t190.trailing_zeros() as usize;
									t190 &= t190 - 1;
									let t191 = idcf82539536700f9(l, lid0, splat(u32::MAX), t188[j]);
									t189[j] = t191;
								}
								t186 = core::mem::transmute::<[u32; 8], R<1>>(t189);
							} else {
								t186 = i2b891e2335a1efd6(l, lid0, t157, t179);
							}
							t178 = t186;
						} else {
							let t192: R<1>;
							let t193 = bits(&t157);
							if t193.count_ones() <= 2 {
								let t194 = core::mem::transmute::<R<1>, [u32; 8]>(x28);
								let mut t195 = [0u32; 8];
								let mut t196 = t193;
								while t196 != 0 {
									let j = t196.trailing_zeros() as usize;
									t196 &= t196 - 1;
									let t197 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t194[j], 12u32);
									t195[j] = t197;
								}
								t192 = core::mem::transmute::<[u32; 8], R<1>>(t195);
							} else {
								let t198 = splat64(x1 as usize as u64);
								t192 = ie9dee7158312ecf0(l, lid0, t157, t198, x28, 12u32);
							}
							t178 = R([vaddq_u32(t192[0], t18[0])]);
						}
						x31 = t178;
						let t199: R<1> = R([vceqq_u32(x30[0], t0[0])]);
						let t200: R<1> = R([vandq_u32(t157[0], t199[0])]);
						if any(&t200) {
							t162 = R([vorrq_u32(t162[0], t200[0])]);
						}
						let t201: R<1> = R([vbicq_u32(vandq_u32(t157[0], live[0]), t162[0])]);
						if any(&t201) {
							x35 = i9a07324942149b32(l, lid0, t201, x0, x1, x4, x5, x29, x28, x18, x17, &mut x32, &mut x33, &mut x34);
							let t202: R<1>;
							let t203 = bits(&t201);
							if t203.count_ones() <= 2 {
								let t204 = core::mem::transmute::<R<1>, [u32; 8]>(x35);
								let t205 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
								let t206 = core::mem::transmute::<R<1>, [u32; 8]>(x31);
								let mut t207 = [0u32; 8];
								let mut t208 = t203;
								while t208 != 0 {
									let j = t208.trailing_zeros() as usize;
									t208 &= t208 - 1;
									let t209 = i9e6586e8d9e5d107(l, lid0, splat(u32::MAX), t204[j], t205[j], t206[j]);
									t207[j] = t209;
								}
								t202 = core::mem::transmute::<[u32; 8], R<1>>(t207);
							} else {
								t202 = i3b1cda586e8d6a5b(l, lid0, t201, x35, x32, x31);
							}
							x36 = t202;
							let t210: R<1> = R([vcgtq_u32(x36[0], x23[0])]);
							let t211: R<1> = R([vandq_u32(t201[0], t210[0])]);
							{
								x23 = R([vbslq_u32(t211[0], x36[0], x23[0])]);
							}
							let t212: R<1> = R([vcgtq_u32(x35[0], x25[0])]);
							let t213: R<1> = R([vandq_u32(t201[0], t212[0])]);
							{
								x25 = R([vbslq_u32(t213[0], x35[0], x25[0])]);
							}
							let t214: R<1> = R([vcgtq_u32(x33[0], x26[0])]);
							let t215: R<1> = R([vandq_u32(t201[0], t214[0])]);
							{
								x26 = R([vbslq_u32(t215[0], x33[0], x26[0])]);
							}
							let t216: R<1> = R([vaddq_u32(x24[0], x30[0])]);
							x24 = R([vbslq_u32(t201[0], t216[0], x24[0])]);
						}
						let t217 = x29;
						x29 = x29.wrapping_add(1u32);
					}
					let t218: R<1> = R([vandq_u32(t157[0], live[0])]);
					let t219 = x27;
					x27 = x27.wrapping_add(1u32);
				}
				let t220 = words1(x3);
				stj_u32(live, x23, |j| (x1 as *mut u8).add(t220[j] as usize * 1));
				let t221: R<1> = R([vaddq_u32(x3[0], t2[0])]);
				let t222 = words1(t221);
				stj_u32(live, x24, |j| (x1 as *mut u8).add(t222[j] as usize * 1));
				let t223: R<1> = R([vshlq_u32(x26[0], vdupq_n_s32((16u32 & 31) as i32))]);
				let t224: R<1> = R([vorrq_u32(x25[0], t223[0])]);
				let t225: R<1> = R([vaddq_u32(x3[0], t5[0])]);
				let t226 = words1(t225);
				stj_u32(live, t224, |j| (x1 as *mut u8).add(t226[j] as usize * 1));
			}
		}
	}
}

/// `wv_levelled`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i793a484afe7d18bd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(((x0.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul(x1)).wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `clif_f16_length`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79569cdd1e46beb2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ied1403fe4c287308(l, lid0, live, x0, x1, 2u32, x2);
	res = R([t0[0]]);
	return res;
}

/// `runs_same`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `consolidate_enckeys_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i798e8dcc9d78efcc(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i56621dd61f351bb8(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i56621dd61f351bb8(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `sk_ranks_begin`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `wv_key_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i799ee5f73faa8141(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: &mut [R<2>; 16], x2: R<1>) -> R<1> {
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

/// `delta_unfold`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79a4f6a8f7e73c5f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = ia580efaaa6ebae1e(l, lid0, live, x0.wrapping_add(2u64.wrapping_mul(4u64) as usize), x1);
	}
}

/// `state_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `replace_rows_header_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79cd15829eec79ae(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ife56772a4ee966b6(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ife56772a4ee966b6(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `k0_walk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79db2a9656e14446(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17] = [Z1; 12];
	let [mut x4, mut x8] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(288))]);
	let t2: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(288))]);
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	x4 = cat_w(lo(t4), hi(t4));
	let t5 = addrs_w(x4, live);
	let t6 = i512789404a0cbde1(l, lid0, live, x0b, x0i, x2);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = i4b7acbec9678ca9b(l, lid0, t7, x0b, x0i, x1b, x1i, x2, &mut (*x3));
		res = R([vbslq_u32(t7[0], t8[0], res[0])]);
		live = R([vbicq_u32(live[0], t7[0])]);
	}
	if any(&live) {
		let t9: R<1>;
		let t10 = bits(&live);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
			let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t13 = [0u32; 8];
			let mut t14 = t10;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = id93b383fcb895123(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j]);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			t9 = ib8c1577fa9db923f(l, lid0, live, x4, x2);
		}
		let t16 = splat(21u32);
		let t17: R<1> = R([vcneq_u32(t9[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		if any(&t18) {
			let mut t19 = t18;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t19[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
				let t20 = splat(4u32);
				res = R([vbslq_u32(t19[0], t20[0], res[0])]);
				live = R([vbicq_u32(live[0], t19[0])]);
				t19 = R([vandq_u32(t19[0], live[0])]);
				if any(&t19) {
					let t21 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t19 = R([vandq_u32(t19[0], t21[0])]);
				}
				if !any(&t19) { break; }
			}
		}
		if any(&live) {
			let t22 = splat(4294967295u32);
			x5 = t22;
			let t23 = Z1;
			x6 = t23;
			let t24: R<1>;
			let t25 = bits(&live);
			if t25.count_ones() <= 2 {
				let t26 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
				let t27 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t28 = [0u32; 8];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = i8b8f2f81eb506d91(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = vgetq_lane_u32::<0>(t30[0]);
				}
				t24 = core::mem::transmute::<[u32; 8], R<1>>(t28);
			} else {
				t24 = i48200f3fbc85d630(l, lid0, live, x4, x2);
			}
			x7 = t24;
			let mut t31 = live;
			loop {
				let t32: R<1> = R([vcneq_u32(x7[0], t22[0])]);
				t31 = R([vandq_u32(t31[0], t32[0])]);
				if !any(&t31) { break; }
				let t33: R<1>;
				let t34 = bits(&t31);
				if t34.count_ones() <= 2 {
					let t35 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
					let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut t37 = [0u32; 8];
					let mut t38 = t34;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39 = i36459058a5d01fbd(l, lid0, splat(u32::MAX), ((t35[8 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8, t36[j]);
						t37[j] = vgetq_lane_u32::<0>(t39[0]);
					}
					t33 = core::mem::transmute::<[u32; 8], R<1>>(t37);
				} else {
					t33 = ifafffa1b7f841489(l, lid0, t31, x4, x7);
				}
				let t40 = splat(26u32);
				let t41: R<1> = R([vceqq_u32(t33[0], t40[0])]);
				let t42: R<1> = R([vandq_u32(t31[0], t41[0])]);
				{
					let t43: R<1> = R([vceqq_u32(x6[0], t23[0])]);
					let mut t44 = Z1;
					let t45: R<1> = R([vandq_u32(t42[0], t43[0])]);
					let t46: R<1> = R([vbicq_u32(t42[0], t43[0])]);
					{
						t44 = R([vbslq_u32(t45[0], x7[0], t44[0])]);
					}
					{
						t44 = R([vbslq_u32(t46[0], x5[0], t44[0])]);
					}
					x5 = R([vbslq_u32(t42[0], t44[0], x5[0])]);
					let t47 = x6;
					x6 = R([vsubq_u32(x6[0], t42[0])]);
				}
				let t48: R<1> = R([vandq_u32(t31[0], live[0])]);
				let t49: R<1>;
				let t50 = bits(&t48);
				if t50.count_ones() <= 2 {
					let t51 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
					let t52 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let t53 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut t54 = [0u32; 8];
					let mut t55 = t50;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56 = i12baef0a07bfcedf(l, lid0, splat(u32::MAX), ((t51[8 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j], t53[j]);
						t54[j] = vgetq_lane_u32::<0>(t56[0]);
					}
					t49 = core::mem::transmute::<[u32; 8], R<1>>(t54);
				} else {
					t49 = iaac5add01b2a5aa3(l, lid0, t48, x4, x2, x7);
				}
				x7 = t49;
			}
			let t57 = splat(1u32);
			let t58: R<1> = R([vcneq_u32(x6[0], t57[0])]);
			let t59: R<1> = R([vandq_u32(live[0], t58[0])]);
			if any(&t59) {
				let mut t60 = t59;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t60[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
					let t61 = splat(5u32);
					res = R([vbslq_u32(t60[0], t61[0], res[0])]);
					live = R([vbicq_u32(live[0], t60[0])]);
					t60 = R([vandq_u32(t60[0], live[0])]);
					if any(&t60) {
						let t62 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t60 = R([vandq_u32(t60[0], t62[0])]);
					}
					if !any(&t60) { break; }
				}
			}
			if any(&live) {
				let t63: R<1>;
				let t64 = bits(&live);
				if t64.count_ones() <= 2 {
					let t65 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
					let t66 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut t67 = [0u32; 8];
					let mut t68 = t64;
					while t68 != 0 {
						let j = t68.trailing_zeros() as usize;
						t68 &= t68 - 1;
						let t69 = i3d0fc5d036c0fbdf(l, lid0, splat(u32::MAX), ((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j], 29u32);
						t67[j] = vgetq_lane_u32::<0>(t69[0]);
					}
					t63 = core::mem::transmute::<[u32; 8], R<1>>(t67);
				} else {
					t63 = i37e09437ae8703eb(l, lid0, live, x4, x5, 29u32);
				}
				let t70: R<1> = R([vcneq_u32(t63[0], t22[0])]);
				let t71: R<1> = R([vandq_u32(live[0], t70[0])]);
				if any(&t71) {
					let mut t72 = t71;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t72[0], x5[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t73 = splat(6u32);
						res = R([vbslq_u32(t72[0], t73[0], res[0])]);
						live = R([vbicq_u32(live[0], t72[0])]);
						t72 = R([vandq_u32(t72[0], live[0])]);
						if any(&t72) {
							let t74 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t72 = R([vandq_u32(t72[0], t74[0])]);
						}
						if !any(&t72) { break; }
					}
				}
				if any(&live) {
					let t75: R<1>;
					let t76 = bits(&live);
					if t76.count_ones() <= 2 {
						let t77 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
						let t78 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t79 = [0u32; 8];
						let mut t80 = t76;
						while t80 != 0 {
							let j = t80.trailing_zeros() as usize;
							t80 &= t80 - 1;
							let t81 = i3d0fc5d036c0fbdf(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j], 28u32);
							t79[j] = vgetq_lane_u32::<0>(t81[0]);
						}
						t75 = core::mem::transmute::<[u32; 8], R<1>>(t79);
					} else {
						t75 = i37e09437ae8703eb(l, lid0, live, x4, x2, 28u32);
					}
					let t82: R<1> = R([vcneq_u32(t75[0], t22[0])]);
					let t83: R<1> = R([vandq_u32(live[0], t82[0])]);
					if any(&t83) {
						let mut t84 = t83;
						loop {
							(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t84[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
							let t85 = splat(7u32);
							res = R([vbslq_u32(t84[0], t85[0], res[0])]);
							live = R([vbicq_u32(live[0], t84[0])]);
							t84 = R([vandq_u32(t84[0], live[0])]);
							if any(&t84) {
								let t86 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								t84 = R([vandq_u32(t84[0], t86[0])]);
							}
							if !any(&t84) { break; }
						}
					}
					if any(&live) {
						let mut t87 = live;
						loop {
							x9 = ie87abd58219ff83a(l, lid0, t87, x0b, x0i, x5, &mut x8, &mut (*x3));
							let t88: R<1> = R([vcneq_u32(x9[0], t22[0])]);
							let t89: R<1> = R([vandq_u32(t87[0], t88[0])]);
							{
								res = R([vbslq_u32(t89[0], x9[0], res[0])]);
								live = R([vbicq_u32(live[0], t89[0])]);
							}
							t87 = R([vandq_u32(t87[0], live[0])]);
							if any(&t87) {
								let t90 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								t87 = R([vandq_u32(t87[0], t90[0])]);
							}
							if !any(&t87) { break; }
						}
						if any(&live) {
							let t91 = ix_on(live, t0);
							let t92 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t91, 288);
							let t93 = cat_w(lo(x2), Z1);
							let t94 = splat64(0i64 as u64);
							id3fd4ead39d0f9ab(l, lid0, live, x1b, x1i, 0u32, t92, t93, x8, t94, t94, t94);
							let t95: R<1>;
							let t96 = bits(&live);
							if t96.count_ones() <= 2 {
								let t97 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
								let t98 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
								let mut t99 = [0u32; 8];
								let mut t100 = t96;
								while t100 != 0 {
									let j = t100.trailing_zeros() as usize;
									t100 &= t100 - 1;
									let t101 = i3d0fc5d036c0fbdf(l, lid0, splat(u32::MAX), ((t97[8 + j] as u64) << 32 | t97[j] as u64) as usize as *const u8, t98[j], 30u32);
									t99[j] = vgetq_lane_u32::<0>(t101[0]);
								}
								t95 = core::mem::transmute::<[u32; 8], R<1>>(t99);
							} else {
								t95 = i37e09437ae8703eb(l, lid0, live, x4, x5, 30u32);
							}
							x10 = t95;
							let t102: R<1> = R([vcneq_u32(x10[0], t22[0])]);
							let t103: R<1> = R([vandq_u32(live[0], t102[0])]);
							if any(&t103) {
								let mut t104 = t103;
								loop {
									let t105 = splat((-1i32) as u32);
									let t106 = splat((-1i32) as u32);
									x11 = i145c788f729b0f73(l, lid0, t104, x0b, x0i, x1b, x1i, x2, t105, t106, x10, &mut (*x3));
									let t107: R<1> = R([vcneq_u32(x11[0], t22[0])]);
									let t108: R<1> = R([vandq_u32(t104[0], t107[0])]);
									{
										res = R([vbslq_u32(t108[0], x11[0], res[0])]);
										live = R([vbicq_u32(live[0], t108[0])]);
									}
									t104 = R([vandq_u32(t104[0], live[0])]);
									if any(&t104) {
										let t109 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
										t104 = R([vandq_u32(t104[0], t109[0])]);
									}
									if !any(&t104) { break; }
								}
							}
							if any(&live) {
								let t110: R<1>;
								let t111 = bits(&live);
								if t111.count_ones() <= 2 {
									let t112 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
									let t113 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
									let mut t114 = [0u32; 8];
									let mut t115 = t111;
									while t115 != 0 {
										let j = t115.trailing_zeros() as usize;
										t115 &= t115 - 1;
										let t116 = i3d0fc5d036c0fbdf(l, lid0, splat(u32::MAX), ((t112[8 + j] as u64) << 32 | t112[j] as u64) as usize as *const u8, t113[j], 27u32);
										t114[j] = vgetq_lane_u32::<0>(t116[0]);
									}
									t110 = core::mem::transmute::<[u32; 8], R<1>>(t114);
								} else {
									t110 = i37e09437ae8703eb(l, lid0, live, x4, x2, 27u32);
								}
								x12 = t110;
								let t117: R<1> = R([vceqq_u32(x12[0], t22[0])]);
								let t118: R<1> = R([vandq_u32(live[0], t117[0])]);
								{
									res = R([vbslq_u32(t118[0], t22[0], res[0])]);
									live = R([vbicq_u32(live[0], t118[0])]);
								}
								if any(&live) {
									let t119: R<1>;
									let t120 = bits(&live);
									if t120.count_ones() <= 2 {
										let t121 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
										let t122 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
										let mut t123 = [0u32; 8];
										let mut t124 = t120;
										while t124 != 0 {
											let j = t124.trailing_zeros() as usize;
											t124 &= t124 - 1;
											let t125 = id93b383fcb895123(l, lid0, splat(u32::MAX), ((t121[8 + j] as u64) << 32 | t121[j] as u64) as usize as *const u8, t122[j]);
											t123[j] = vgetq_lane_u32::<0>(t125[0]);
										}
										t119 = core::mem::transmute::<[u32; 8], R<1>>(t123);
									} else {
										t119 = ib8c1577fa9db923f(l, lid0, live, x4, x12);
									}
									let t126 = splat(23u32);
									let t127: R<1> = R([vcneq_u32(t119[0], t126[0])]);
									let t128: R<1> = R([vandq_u32(live[0], t127[0])]);
									if any(&t128) {
										let mut t129 = t128;
										loop {
											(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t129[0], x12[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
											let t130 = splat(8u32);
											res = R([vbslq_u32(t129[0], t130[0], res[0])]);
											live = R([vbicq_u32(live[0], t129[0])]);
											t129 = R([vandq_u32(t129[0], live[0])]);
											if any(&t129) {
												let t131 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												t129 = R([vandq_u32(t129[0], t131[0])]);
											}
											if !any(&t129) { break; }
										}
									}
									if any(&live) {
										x13 = splat(0i32 as u32);
										let t132: R<1>;
										let t133 = bits(&live);
										if t133.count_ones() <= 2 {
											let t134 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
											let t135 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
											let mut t136 = [0u32; 8];
											let mut t137 = t133;
											while t137 != 0 {
												let j = t137.trailing_zeros() as usize;
												t137 &= t137 - 1;
												let t138 = i8b8f2f81eb506d91(l, lid0, splat(u32::MAX), ((t134[8 + j] as u64) << 32 | t134[j] as u64) as usize as *const u8, t135[j]);
												t136[j] = vgetq_lane_u32::<0>(t138[0]);
											}
											t132 = core::mem::transmute::<[u32; 8], R<1>>(t136);
										} else {
											t132 = i48200f3fbc85d630(l, lid0, live, x4, x12);
										}
										x14 = t132;
										let mut t139 = live;
										loop {
											let t140: R<1> = R([vcneq_u32(x14[0], t22[0])]);
											t139 = R([vandq_u32(t139[0], t140[0])]);
											if !any(&t139) { break; }
											let mut t141 = Z1;
											let t142: R<1>;
											let t143 = bits(&t139);
											if t143.count_ones() <= 2 {
												let t144 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
												let t145 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
												let mut t146 = [0u32; 8];
												let mut t147 = t143;
												while t147 != 0 {
													let j = t147.trailing_zeros() as usize;
													t147 &= t147 - 1;
													let t148 = ie2a2cba7e0a1fbb0(l, lid0, splat(u32::MAX), ((t144[8 + j] as u64) << 32 | t144[j] as u64) as usize as *const u8, t145[j]);
													t146[j] = vgetq_lane_u32::<0>(t148[0]);
												}
												t142 = core::mem::transmute::<[u32; 8], R<1>>(t146);
											} else {
												t142 = ic4129425cb16892e(l, lid0, t139, x4, x14);
											}
											let t149: R<1> = R([vmvnq_u32(t142[0])]);
											let t150: R<1> = R([vandq_u32(t139[0], t149[0])]);
											if any(&t150) {
												t141 = R([vorrq_u32(t141[0], t150[0])]);
											}
											let t151: R<1> = R([vbicq_u32(vandq_u32(t139[0], live[0]), t141[0])]);
											if any(&t151) {
												let mut t152 = t151;
												loop {
													let t153 = splat((-1i32) as u32);
													x16 = i05fda767a869e7dd(l, lid0, t152, x0b, x0i, x1b, x1i, x2, x13, t153, x14, &mut x15, &mut (*x3));
													let t154: R<1> = R([vcneq_u32(x16[0], t22[0])]);
													let t155: R<1> = R([vandq_u32(t152[0], t154[0])]);
													{
														res = R([vbslq_u32(t155[0], x16[0], res[0])]);
														live = R([vbicq_u32(live[0], t155[0])]);
													}
													t152 = R([vandq_u32(t152[0], live[0])]);
													if any(&t152) {
														let t156 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t152 = R([vandq_u32(t152[0], t156[0])]);
													}
													if !any(&t152) { break; }
												}
												let t157: R<1> = R([vbicq_u32(vandq_u32(t151[0], live[0]), t141[0])]);
												if any(&t157) {
													let t158: R<1> = R([vcneq_u32(x15[0], t22[0])]);
													let t159: R<1> = R([vandq_u32(t157[0], t158[0])]);
													if any(&t159) {
														let mut t160 = t159;
														loop {
															x17 = ie849479304e2e7ad(l, lid0, t160, x0b, x0i, x1b, x1i, x2, x13, x15, &mut (*x3));
															let t161: R<1> = R([vcneq_u32(x17[0], t22[0])]);
															let t162: R<1> = R([vandq_u32(t160[0], t161[0])]);
															{
																res = R([vbslq_u32(t162[0], x17[0], res[0])]);
																live = R([vbicq_u32(live[0], t162[0])]);
															}
															t160 = R([vandq_u32(t160[0], live[0])]);
															if any(&t160) {
																let t163 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t160 = R([vandq_u32(t160[0], t163[0])]);
															}
															if !any(&t160) { break; }
														}
													}
													let t164: R<1> = R([vbicq_u32(vandq_u32(t157[0], live[0]), t141[0])]);
													if any(&t164) {
														let t165 = x13;
														x13 = R([vsubq_u32(x13[0], t164[0])]);
													}
												}
											}
											let t166: R<1> = R([vandq_u32(t139[0], live[0])]);
											let t167: R<1>;
											let t168 = bits(&t166);
											if t168.count_ones() <= 2 {
												let t169 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
												let t170 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
												let t171 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
												let mut t172 = [0u32; 8];
												let mut t173 = t168;
												while t173 != 0 {
													let j = t173.trailing_zeros() as usize;
													t173 &= t173 - 1;
													let t174 = i12baef0a07bfcedf(l, lid0, splat(u32::MAX), ((t169[8 + j] as u64) << 32 | t169[j] as u64) as usize as *const u8, t170[j], t171[j]);
													t172[j] = vgetq_lane_u32::<0>(t174[0]);
												}
												t167 = core::mem::transmute::<[u32; 8], R<1>>(t172);
											} else {
												t167 = iaac5add01b2a5aa3(l, lid0, t166, x4, x12, x14);
											}
											x14 = R([vbslq_u32(t166[0], t167[0], x14[0])]);
											t139 = R([vandq_u32(t139[0], live[0])]);
										}
										if any(&live) {
											res = R([vbslq_u32(live[0], t22[0], res[0])]);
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

/// `text_char`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `blk`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a4c63131efe1362(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = id4e36aed394043d9(l, lid0, live, x0, x1);
	let t1 = t0 + splat64(16u64);
	res = lda_u64(t1, live);
	return res;
}

