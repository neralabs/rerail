//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_xwalk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2b4bab48a2d54cd(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: bool, x3: R<2>, x4: R<1>) -> R<1> {
	let mut x14 = [[0u8; 200]; 16];
	let mut x28 = [[0u8; 200]; 16];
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
	x5 = id498eff907f92423(l, lid0, live, t2, t5);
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
			let t14 = core::mem::transmute::<R<2>, [u32; 32]>(t11);
			let t15 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t16 = [0u32; 16];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t14[16 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = t18;
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t16);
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
				let t26 = core::mem::transmute::<R<2>, [u32; 32]>(t23);
				let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut t28 = [0u32; 16];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t26[16 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = t30;
				}
				t24 = core::mem::transmute::<[u32; 16], R<1>>(t28);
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
				let t39 = core::mem::transmute::<R<2>, [u32; 32]>(t34);
				let t40 = core::mem::transmute::<R<1>, [u32; 16]>(t36);
				let mut t41 = [0u32; 16];
				let mut t42 = t38;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t39[16 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t40[j], 2u32);
					t41[j] = t43;
				}
				t37 = core::mem::transmute::<[u32; 16], R<1>>(t41);
			} else {
				t37 = i5eb6b67aede8ef98(l, lid0, t21, t34, t36, t19);
			}
			let t44: R<1> = R([t37[0]]);
			let t45 = t32 + cat_w(t44, Z1);
			let t46 = lda_u32(t45, t21);
			let t47: R<1>;
			let t48 = bits(&t21);
			if t48.count_ones() <= 2 {
				let t49 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let t50 = core::mem::transmute::<R<1>, [u32; 16]>(t24);
				let t51 = core::mem::transmute::<R<1>, [u32; 16]>(t46);
				let mut t52 = [0u32; 16];
				let mut t53 = t48;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t49[j], t50[j], t51[j] as i32);
					t52[j] = t54;
				}
				t47 = core::mem::transmute::<[u32; 16], R<1>>(t52);
			} else {
				t47 = ib7942784f7b0431c(l, lid0, t21, x0b, x0i, x5, t24, t46);
			}
			x7 = t47;
			let t55 = ix_on(t21, t0);
			let t56 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t55, 120);
			let t57: R<1>;
			let t58 = bits(&t21);
			if t58.count_ones() <= 2 {
				let t59 = core::mem::transmute::<R<2>, [u32; 32]>(t56);
				let t60 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t61 = [0u32; 16];
				let mut t62 = t58;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t64 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), ((t59[16 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t63, t60[j]);
					t61[j] = t64;
				}
				t57 = core::mem::transmute::<[u32; 16], R<1>>(t61);
			} else {
				t57 = i5729ddc6d5959468(l, lid0, t21, t56, x0b.wrapping_add(40u64 as usize), x0i, x5);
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
					let t71 = ieb86c2ebc4a10a28(l, lid0, t69, x0b, x0i, x1, x8, x2, x3, x4, t6);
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
					let t77 = core::mem::transmute::<R<2>, [u32; 32]>(t74);
					let t78 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut t79 = [0u32; 16];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t77[16 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j]);
						t79[j] = t81;
					}
					t75 = core::mem::transmute::<[u32; 16], R<1>>(t79);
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
					let t87 = core::mem::transmute::<R<2>, [u32; 32]>(t84);
					let t88 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t89 = [0u32; 16];
					let mut t90 = t86;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t87[16 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j], 2u32);
						t89[j] = t91;
					}
					t85 = core::mem::transmute::<[u32; 16], R<1>>(t89);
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
							let t103 = core::mem::transmute::<R<2>, [u32; 32]>(t100);
							let t104 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
							let mut t105 = [0u32; 16];
							let mut t106 = t102;
							while t106 != 0 {
								let j = t106.trailing_zeros() as usize;
								t106 &= t106 - 1;
								let t107 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t103[16 + j] as u64) << 32 | t103[j] as u64) as usize as *const u8, t104[j]);
								t105[j] = vgetq_lane_u32::<0>(t107[0]);
							}
							t101 = core::mem::transmute::<[u32; 16], R<1>>(t105);
						} else {
							t101 = i1076c85d08a18ff8(l, lid0, t97, t100, x10);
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
						let t112 = core::mem::transmute::<R<2>, [u32; 32]>(t109);
						let t113 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t114 = [0u32; 16];
						let mut t115 = t111;
						while t115 != 0 {
							let j = t115.trailing_zeros() as usize;
							t115 &= t115 - 1;
							let t116: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t117 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), ((t112[16 + j] as u64) << 32 | t112[j] as u64) as usize as *const u8, t116, t113[j]);
							t114[j] = t117;
						}
						t110 = core::mem::transmute::<[u32; 16], R<1>>(t114);
					} else {
						t110 = i5729ddc6d5959468(l, lid0, t95, t109, x0b.wrapping_add(40u64 as usize), x0i, x5);
					}
					x12 = t110;
					let t118 = ix_on(t95, t0);
					let t119 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t118, 120);
					let t120: R<1>;
					let t121 = bits(&t95);
					if t121.count_ones() <= 2 {
						let t122 = core::mem::transmute::<R<2>, [u32; 32]>(t119);
						let t123 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let mut t124 = [0u32; 16];
						let mut t125 = t121;
						while t125 != 0 {
							let j = t125.trailing_zeros() as usize;
							t125 &= t125 - 1;
							let t126 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t122[16 + j] as u64) << 32 | t122[j] as u64) as usize as *const u8, t123[j]);
							t124[j] = t126;
						}
						t120 = core::mem::transmute::<[u32; 16], R<1>>(t124);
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
							let t139 = core::mem::transmute::<R<2>, [u32; 32]>(t134);
							let t140 = core::mem::transmute::<R<1>, [u32; 16]>(t136);
							let mut t141 = [0u32; 16];
							let mut t142 = t138;
							while t142 != 0 {
								let j = t142.trailing_zeros() as usize;
								t142 &= t142 - 1;
								let t143 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t139[16 + j] as u64) << 32 | t139[j] as u64) as usize as *const u8, t140[j], 2u32);
								t141[j] = t143;
							}
							t137 = core::mem::transmute::<[u32; 16], R<1>>(t141);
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
					let t149 = ica08c27e9056cec3(l, lid0, t95, x0b, x0i, x1, x5, x7);
					let t150 = core::mem::transmute::<R<1>, [u32; 16]>(t95);
					for j in 0..16 { if t150[j] != 0 { core::ptr::copy(((t149.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
					let t151 = bits(&t95);
					if t151.count_ones() <= 2 {
						let t152 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let t153 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
						let mut t154 = t151;
						while t154 != 0 {
							let j = t154.trailing_zeros() as usize;
							t154 &= t154 - 1;
							let t155: *const u8 = ((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
							id0e1e64fd7711eec(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t155, t152[j], t153[j]);
						}
					} else {
						id5b9b72ea9850939(l, lid0, t95, x0b, x0i, x14.as_mut_ptr() as *const u8, 0u32, x5, x12);
					}
					x15 = i5141dd4792a2304b(l, lid0, t95, x14.as_mut_ptr() as *const u8, 0u32);
					let mut t156 = t95;
					loop {
						let t157: R<1> = R([vcneq_u32(x15[0], t7[0])]);
						t156 = R([vandq_u32(t156[0], t157[0])]);
						if !any(&t156) { break; }
						let mut t158 = Z1;
						let t159: R<1> = R([vandq_u32(t156[0], x9[0])]);
						let mut t160: R<1> = x9;
						if any(&t159) {
							let t161: R<1> = R([vcgeq_u32(x15[0], x11[0])]);
							let t162: R<1> = R([vbicq_u32(t159[0], t161[0])]);
							let mut t163: R<1> = t161;
							if any(&t162) {
								let t164 = ix_on(t162, t0);
								let t165 = ld_u64(x0b as *const u8, t164, 120);
								let t166 = ic8804ddb89aa1363(l, lid0, t162, t165, x10, x15);
								let t167: R<1> = R([vmvnq_u32(t166[0])]);
								t163 = R([vbslq_u32(t162[0], t167[0], t163[0])]);
							}
							t160 = R([vbslq_u32(t159[0], t163[0], t160[0])]);
						}
						let t168: R<1> = R([vandq_u32(t156[0], t160[0])]);
						if any(&t168) {
							t158 = R([vorrq_u32(t158[0], t168[0])]);
						}
						let t169: R<1> = R([vbicq_u32(vandq_u32(t156[0], live[0]), t158[0])]);
						if any(&t169) {
							let t170 = i0980346c5a5f5445(l, lid0, t169, x0b, x0i, x1, x5, x7, x15);
							let t171: R<1> = R([vmvnq_u32(t170[0])]);
							let t172: R<1> = R([vandq_u32(t169[0], t171[0])]);
							if any(&t172) {
								t158 = R([vorrq_u32(t158[0], t172[0])]);
							}
							let t173: R<1> = R([vbicq_u32(vandq_u32(t169[0], live[0]), t158[0])]);
							if any(&t173) {
								let t174: R<1> = R([vcneq_u32(x12[0], t7[0])]);
								let t175: R<1> = R([vandq_u32(t173[0], t174[0])]);
								let mut t176: R<1> = t174;
								if any(&t175) {
									let t177 = ix_on(t175, t0);
									let t178 = ld_u64(x0b as *const u8, t177, 120);
									let t179 = ix_on(t175, t0);
									let t180 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t179, 120);
									let t181 = i45e4635d86e4a57f(l, lid0, t175, t178, t180, x0b.wrapping_add(40u64 as usize), x0i, x5, x12, x7, x15, x13);
									let t182: R<1> = R([vmvnq_u32(t181[0])]);
									t176 = R([vbslq_u32(t175[0], t182[0], t176[0])]);
								}
								let t183: R<1> = R([vandq_u32(t173[0], t176[0])]);
								if any(&t183) {
									t158 = R([vorrq_u32(t158[0], t183[0])]);
								}
								let t184: R<1> = R([vbicq_u32(vandq_u32(t173[0], live[0]), t158[0])]);
								if any(&t184) {
									let t185: R<1>;
									let t186 = bits(&t184);
									if t186.count_ones() <= 2 {
										let t187 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
										let t188 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
										let t189 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
										let t190 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t191 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
										let mut t192 = [0u32; 16];
										let mut t193 = t186;
										while t193 != 0 {
											let j = t193.trailing_zeros() as usize;
											t193 &= t193 - 1;
											let t194 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t187[j], t188[j], 1i32, ((t189[16 + j] as u64) << 32 | t189[j] as u64) as usize as *const u8, t190[j], t191[j]);
											t192[j] = t194;
										}
										t185 = core::mem::transmute::<[u32; 16], R<1>>(t192);
									} else {
										let t195 = splat(1i32 as u32);
										t185 = i3ec39ff1abd81295(l, lid0, t184, x0b, x0i, x1, x15, t195, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t184[0], t185[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t184[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t184[0])]);
									}
								}
							}
						}
						let t196: R<1> = R([vandq_u32(t156[0], live[0])]);
						let t197 = i5141dd4792a2304b(l, lid0, t196, x14.as_mut_ptr() as *const u8, 0u32);
						x15 = R([vbslq_u32(t196[0], t197[0], x15[0])]);
						t156 = R([vandq_u32(t156[0], live[0])]);
					}
					let t198: R<1> = R([vandq_u32(t95[0], live[0])]);
					if any(&t198) {
						let t199: R<1> = R([vcneq_u32(x12[0], t7[0])]);
						let mut t200 = Z1;
						let t201: R<1> = R([vandq_u32(t198[0], t199[0])]);
						let t202: R<1> = R([vbicq_u32(t198[0], t199[0])]);
						if any(&t201) {
							let t203 = ieb86c2ebc4a10a28(l, lid0, t201, x0b, x0i, x1, x12, x2, x3, x4, x6);
							t200 = R([vbslq_u32(t201[0], t203[0], t200[0])]);
						}
						{
							t200 = R([vbslq_u32(t202[0], x6[0], t200[0])]);
						}
						res = R([vbslq_u32(t198[0], t200[0], res[0])]);
						live = R([vbicq_u32(live[0], t198[0])]);
					}
				}
			}
		}
		if any(&live) {
			let t204 = ix_on(live, t0);
			let t205 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t204, 120);
			let t206: R<1>;
			let t207 = bits(&live);
			if t207.count_ones() <= 2 {
				let t208 = core::mem::transmute::<R<2>, [u32; 32]>(t205);
				let t209 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t210 = [0u32; 16];
				let mut t211 = t207;
				while t211 != 0 {
					let j = t211.trailing_zeros() as usize;
					t211 &= t211 - 1;
					let t212: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t213 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), ((t208[16 + j] as u64) << 32 | t208[j] as u64) as usize as *const u8, t212, t209[j]);
					t210[j] = t213;
				}
				t206 = core::mem::transmute::<[u32; 16], R<1>>(t210);
			} else {
				t206 = i173f440489d068de(l, lid0, live, t205, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x16 = t206;
			let t214: R<1> = R([vcneq_u32(x16[0], t7[0])]);
			let t215: R<1> = R([vandq_u32(live[0], t214[0])]);
			if any(&t215) {
				let t216: R<1>;
				let t217 = bits(&t215);
				if t217.count_ones() <= 2 {
					let t218 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
					let mut t219 = [0u32; 16];
					let mut t220 = t217;
					while t220 != 0 {
						let j = t220.trailing_zeros() as usize;
						t220 &= t220 - 1;
						let t221: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t222 = i652e6620f433241a(l, lid0, splat(u32::MAX), t221, t218[j]);
						t219[j] = t222;
					}
					t216 = core::mem::transmute::<[u32; 16], R<1>>(t219);
				} else {
					t216 = i91ca01abcac2a8ea(l, lid0, t215, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x17 = t216;
				let t223: R<1>;
				let t224 = bits(&t215);
				if t224.count_ones() <= 2 {
					let t225 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
					let mut t226 = [0u32; 16];
					let mut t227 = t224;
					while t227 != 0 {
						let j = t227.trailing_zeros() as usize;
						t227 &= t227 - 1;
						let t228: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t229 = i7081941516efe9cd(l, lid0, splat(u32::MAX), t228, t225[j]);
						t226[j] = t229;
					}
					t223 = core::mem::transmute::<[u32; 16], R<1>>(t226);
				} else {
					t223 = iea8db5a70420b40d(l, lid0, t215, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x18 = t223;
				let t230: R<1> = R([vcgeq_u32(x17[0], x18[0])]);
				let t231: R<1> = R([vandq_u32(t215[0], t230[0])]);
				{
					res = R([vbslq_u32(t231[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t231[0])]);
				}
				let t232: R<1> = R([vandq_u32(t215[0], live[0])]);
				if any(&t232) {
					let t233 = ix_on(t232, t0);
					let t234 = ld_u64(x0b as *const u8, t233, 120);
					let t235: R<2>;
					let t236 = bits(&t232);
					if t236.count_ones() <= 2 {
						let t237 = core::mem::transmute::<R<2>, [u32; 32]>(t234);
						let t238 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
						let mut t239 = [0u32; 32];
						let mut t240 = t236;
						while t240 != 0 {
							let j = t240.trailing_zeros() as usize;
							t240 &= t240 - 1;
							let t241: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t242 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), ((t237[16 + j] as u64) << 32 | t237[j] as u64) as usize as *const u8, t241, t238[j]);
							let t243: u64 = t242 as usize as u64;
							t239[j] = t243 as u32;
							t239[16 + j] = (t243 >> 32) as u32;
						}
						t235 = core::mem::transmute::<[u32; 32], R<2>>(t239);
					} else {
						t235 = id493316f453e935e(l, lid0, t232, t234, x0b.wrapping_add(40u64 as usize), x0i, x16);
					}
					x19 = t235;
					let t244 = addrs_w(x19, t232);
					x20 = x17;
					let mut t245 = t232;
					loop {
						let t246: R<1> = R([vcltq_u32(x20[0], x18[0])]);
						t245 = R([vandq_u32(t245[0], t246[0])]);
						if !any(&t245) { break; }
						let mut t247 = Z1;
						let t248 = ix_on(t245, t0);
						let t249 = ld_u64(x0b as *const u8, t248, 120);
						let t250: R<2>;
						let t251 = bits(&t245);
						if t251.count_ones() <= 2 {
							let t252 = core::mem::transmute::<R<2>, [u32; 32]>(t249);
							let mut t253 = [0u32; 32];
							let mut t254 = t251;
							while t254 != 0 {
								let j = t254.trailing_zeros() as usize;
								t254 &= t254 - 1;
								let t255 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), ((t252[16 + j] as u64) << 32 | t252[j] as u64) as usize as *const u8);
								let t256: u64 = t255 as usize as u64;
								t253[j] = t256 as u32;
								t253[16 + j] = (t256 >> 32) as u32;
							}
							t250 = core::mem::transmute::<[u32; 32], R<2>>(t253);
						} else {
							t250 = i524ceb8a82eb5d04(l, lid0, t245, t249);
						}
						i17ff651b8f259c45(l, lid0, t245, t250, 1u32);
						let t257 = i2a97d1644d449c6d(l, lid0, t245, x0b, x0i, x1, x19, x20);
						let t258: R<1> = R([vmvnq_u32(t257[0])]);
						let t259: R<1> = R([vandq_u32(t245[0], t258[0])]);
						if any(&t259) {
							t247 = R([vorrq_u32(t247[0], t259[0])]);
						}
						let t260: R<1> = R([vbicq_u32(vandq_u32(t245[0], live[0]), t247[0])]);
						if any(&t260) {
							let t261: R<1>;
							let t262 = bits(&t260);
							if t262.count_ones() <= 2 {
								let t263 = core::mem::transmute::<R<2>, [u32; 32]>(x19);
								let t264 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
								let mut t265 = [0u32; 16];
								let mut t266 = t262;
								while t266 != 0 {
									let j = t266.trailing_zeros() as usize;
									t266 &= t266 - 1;
									let t267 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t263[16 + j] as u64) << 32 | t263[j] as u64) as usize as *const u8, t264[j]);
									t265[j] = t267 as u32;
								}
								t261 = core::mem::transmute::<[u32; 16], R<1>>(t265);
							} else {
								t261 = i1c16358baa90b734(l, lid0, t260, x19, x20);
							}
							let t268: R<1>;
							let t269 = bits(&t260);
							if t269.count_ones() <= 2 {
								let t270 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
								let t271 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
								let t272 = core::mem::transmute::<R<1>, [u32; 16]>(t261);
								let t273 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
								let t274 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
								let t275 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
								let mut t276 = [0u32; 16];
								let mut t277 = t269;
								while t277 != 0 {
									let j = t277.trailing_zeros() as usize;
									t277 &= t277 - 1;
									let t278 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t270[j], t271[j], t272[j] as i32, ((t273[16 + j] as u64) << 32 | t273[j] as u64) as usize as *const u8, t274[j], t275[j]);
									t276[j] = t278;
								}
								t268 = core::mem::transmute::<[u32; 16], R<1>>(t276);
							} else {
								t268 = i3ec39ff1abd81295(l, lid0, t260, x0b, x0i, x1, x20, t261, x3, x4, x6);
							}
							x6 = R([vbslq_u32(t260[0], t268[0], x6[0])]);
							if x2 {
								res = R([vbslq_u32(t260[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t260[0])]);
							}
						}
						let t279: R<1> = R([vandq_u32(t245[0], live[0])]);
						let t280 = x20;
						x20 = R([vsubq_u32(x20[0], t279[0])]);
						t245 = R([vandq_u32(t245[0], live[0])]);
					}
					let t281: R<1> = R([vandq_u32(t232[0], live[0])]);
					if any(&t281) {
						res = R([vbslq_u32(t281[0], x6[0], res[0])]);
						live = R([vbicq_u32(live[0], t281[0])]);
					}
				}
			}
			if any(&live) {
				let t282: R<1>;
				let t283 = bits(&live);
				if t283.count_ones() <= 2 {
					let mut t284 = [0u32; 16];
					let mut t285 = t283;
					while t285 != 0 {
						let j = t285.trailing_zeros() as usize;
						t285 &= t285 - 1;
						let t286: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t287 = i1f502b1cead83b08(l, lid0, splat(u32::MAX), t286);
						t284[j] = if t287 { u32::MAX } else { 0 };
					}
					t282 = core::mem::transmute::<[u32; 16], R<1>>(t284);
				} else {
					t282 = i7813a1234be5318a(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t288: R<1> = R([vmvnq_u32(t282[0])]);
				let t289: R<1> = R([vandq_u32(live[0], t288[0])]);
				{
					res = R([vbslq_u32(t289[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t289[0])]);
				}
				if any(&live) {
					let t290 = ix_on(live, t0);
					let t291 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t290, 120);
					let t292: R<1>;
					let t293 = bits(&live);
					if t293.count_ones() <= 2 {
						let t294 = core::mem::transmute::<R<2>, [u32; 32]>(t291);
						let t295 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t296 = [0u32; 16];
						let mut t297 = t293;
						while t297 != 0 {
							let j = t297.trailing_zeros() as usize;
							t297 &= t297 - 1;
							let t298 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t294[16 + j] as u64) << 32 | t294[j] as u64) as usize as *const u8, t295[j], 2u32);
							t296[j] = t298;
						}
						t292 = core::mem::transmute::<[u32; 16], R<1>>(t296);
					} else {
						t292 = i5fc9e3d704c246fd(l, lid0, live, t291, x5, 2u32);
					}
					x21 = R([vbslq_u32(live[0], t292[0], x21[0])]);
					let t299 = ix_on(live, t0);
					let t300 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t299, 120);
					let t301: R<1>;
					let t302 = bits(&live);
					if t302.count_ones() <= 2 {
						let t303 = core::mem::transmute::<R<2>, [u32; 32]>(t300);
						let t304 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t305 = [0u32; 16];
						let mut t306 = t302;
						while t306 != 0 {
							let j = t306.trailing_zeros() as usize;
							t306 &= t306 - 1;
							let t307 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t303[16 + j] as u64) << 32 | t303[j] as u64) as usize as *const u8, t304[j], 3u32);
							t305[j] = t307;
						}
						t301 = core::mem::transmute::<[u32; 16], R<1>>(t305);
					} else {
						t301 = i5fc9e3d704c246fd(l, lid0, live, t300, x5, 3u32);
					}
					x22 = t301;
					let t308 = ix_on(live, t0);
					let t309 = ld_u64(x0b as *const u8, t308, 120);
					let t310: R<1>;
					let t311 = bits(&live);
					if t311.count_ones() <= 2 {
						let t312 = core::mem::transmute::<R<2>, [u32; 32]>(t309);
						let t313 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
						let mut t314 = [0u32; 16];
						let mut t315 = t311;
						while t315 != 0 {
							let j = t315.trailing_zeros() as usize;
							t315 &= t315 - 1;
							let t316 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t312[16 + j] as u64) << 32 | t312[j] as u64) as usize as *const u8, t313[j]);
							t314[j] = vgetq_lane_u32::<0>(t316[0]);
						}
						t310 = core::mem::transmute::<[u32; 16], R<1>>(t314);
					} else {
						t310 = i1076c85d08a18ff8(l, lid0, live, t309, x21);
					}
					x23 = t310;
					let t317 = ix_on(live, t0);
					let t318 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t317, 120);
					let t319: R<1>;
					let t320 = bits(&live);
					if t320.count_ones() <= 2 {
						let t321 = core::mem::transmute::<R<2>, [u32; 32]>(t318);
						let t322 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let mut t323 = [0u32; 16];
						let mut t324 = t320;
						while t324 != 0 {
							let j = t324.trailing_zeros() as usize;
							t324 &= t324 - 1;
							let t325 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t321[16 + j] as u64) << 32 | t321[j] as u64) as usize as *const u8, t322[j]);
							t323[j] = if t325 { u32::MAX } else { 0 };
						}
						t319 = core::mem::transmute::<[u32; 16], R<1>>(t323);
					} else {
						t319 = i9b718872bf565273(l, lid0, live, t318, x1);
					}
					let mut t326 = Z1;
					let t327: R<1> = R([vandq_u32(live[0], t319[0])]);
					let t328: R<1> = R([vbicq_u32(live[0], t319[0])]);
					{
						let t329 = splat((-1i32) as u32);
						t326 = R([vbslq_u32(t327[0], t329[0], t326[0])]);
					}
					{
						let t330 = splat(1i32 as u32);
						t326 = R([vbslq_u32(t328[0], t330[0], t326[0])]);
					}
					x24 = t326;
					let t331: R<1>;
					let t332 = bits(&live);
					if t332.count_ones() <= 2 {
						let mut t333 = [0u32; 16];
						let mut t334 = t332;
						while t334 != 0 {
							let j = t334.trailing_zeros() as usize;
							t334 &= t334 - 1;
							let t335 = ic165b2e3fc651530(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)));
							t333[j] = vgetq_lane_u32::<0>(t335[0]);
						}
						t331 = core::mem::transmute::<[u32; 16], R<1>>(t333);
					} else {
						t331 = i0749f471acf54e40(l, lid0, live, x0b, x0i);
					}
					x25 = R([vbslq_u32(live[0], t331[0], x25[0])]);
					let t336: R<1>;
					let t337 = bits(&live);
					if t337.count_ones() <= 2 {
						let t338 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
						let t339 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
						let mut t340 = [0u32; 16];
						let mut t341 = t337;
						while t341 != 0 {
							let j = t341.trailing_zeros() as usize;
							t341 &= t341 - 1;
							let t342: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t343 = if9baf0ef4d8a2ea8(l, lid0, splat(u32::MAX), t342, t338[j] as i32, t339[j] != 0);
							t340[j] = if t343 { u32::MAX } else { 0 };
						}
						t336 = core::mem::transmute::<[u32; 16], R<1>>(t340);
					} else {
						t336 = i92f50a85705ca457(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x24, x25);
					}
					x26 = t336;
					let t344: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
					let t345: R<1>;
					let t346 = bits(&live);
					if t346.count_ones() <= 2 {
						let t347 = core::mem::transmute::<R<1>, [u32; 16]>(t344);
						let t348 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
						let mut t349 = [0u32; 16];
						let mut t350 = t346;
						while t350 != 0 {
							let j = t350.trailing_zeros() as usize;
							t350 &= t350 - 1;
							let t351: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
							let t352 = if9baf0ef4d8a2ea8(l, lid0, splat(u32::MAX), t351, t347[j] as i32, t348[j] != 0);
							t349[j] = if t352 { u32::MAX } else { 0 };
						}
						t345 = core::mem::transmute::<[u32; 16], R<1>>(t349);
					} else {
						t345 = i92f50a85705ca457(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t344, x25);
					}
					x27 = t345;
					let t353: R<1> = R([vceqq_u32(x22[0], t7[0])]);
					let t354: R<1> = R([vandq_u32(live[0], t353[0])]);
					if any(&t354) {
						let t355: R<1> = R([vceqq_u32(x21[0], t7[0])]);
						let t356: R<1> = R([vmvnq_u32(x27[0])]);
						let t357: R<1> = R([vorrq_u32(t355[0], t356[0])]);
						let t358: R<1> = R([vandq_u32(t354[0], t357[0])]);
						{
							res = R([vbslq_u32(t358[0], t6[0], res[0])]);
							live = R([vbicq_u32(live[0], t358[0])]);
						}
						let t359: R<1> = R([vandq_u32(t354[0], live[0])]);
						if any(&t359) {
							let t360 = ix_on(t359, t0);
							let t361 = ld_u64(x0b as *const u8, t360, 120);
							let t362 = i0533ed96cd310afb(l, lid0, t359, t361, x21);
							let t363 = core::mem::transmute::<R<1>, [u32; 16]>(t359);
							for j in 0..16 { if t363[j] != 0 { core::ptr::copy(((t362.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
							x29 = i5141dd4792a2304b(l, lid0, t359, x28.as_mut_ptr() as *const u8, 0u32);
							let mut t364 = t359;
							loop {
								let t365: R<1> = R([vcneq_u32(x29[0], t7[0])]);
								t364 = R([vandq_u32(t364[0], t365[0])]);
								if !any(&t364) { break; }
								let mut t366 = Z1;
								let t367 = i0980346c5a5f5445(l, lid0, t364, x0b, x0i, x1, x5, x21, x29);
								let t368: R<1> = R([vmvnq_u32(t367[0])]);
								let t369: R<1> = R([vbicq_u32(t364[0], t368[0])]);
								let mut t370: R<1> = t368;
								if any(&t369) {
									let t371 = if834c877b9120075(l, lid0, t369, x0b, x0i, x1, x5, x29, -1i32);
									let t372: R<1> = R([vmvnq_u32(t371[0])]);
									t370 = R([vbslq_u32(t369[0], t372[0], t370[0])]);
								}
								let t373: R<1> = R([vandq_u32(t364[0], t370[0])]);
								if any(&t373) {
									t366 = R([vorrq_u32(t366[0], t373[0])]);
								}
								let t374: R<1> = R([vbicq_u32(vandq_u32(t364[0], live[0]), t366[0])]);
								if any(&t374) {
									let t375: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
									let t376: R<1>;
									let t377 = bits(&t374);
									if t377.count_ones() <= 2 {
										let t378 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
										let t379 = core::mem::transmute::<R<1>, [u32; 16]>(x29);
										let t380 = core::mem::transmute::<R<1>, [u32; 16]>(t375);
										let t381 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
										let t382 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t383 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
										let mut t384 = [0u32; 16];
										let mut t385 = t377;
										while t385 != 0 {
											let j = t385.trailing_zeros() as usize;
											t385 &= t385 - 1;
											let t386 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t378[j], t379[j], t380[j] as i32, ((t381[16 + j] as u64) << 32 | t381[j] as u64) as usize as *const u8, t382[j], t383[j]);
											t384[j] = t386;
										}
										t376 = core::mem::transmute::<[u32; 16], R<1>>(t384);
									} else {
										t376 = i3ec39ff1abd81295(l, lid0, t374, x0b, x0i, x1, x29, t375, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t374[0], t376[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t374[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t374[0])]);
									}
								}
								let t387: R<1> = R([vandq_u32(t364[0], live[0])]);
								let t388 = i5141dd4792a2304b(l, lid0, t387, x28.as_mut_ptr() as *const u8, 0u32);
								x29 = R([vbslq_u32(t387[0], t388[0], x29[0])]);
								t364 = R([vandq_u32(t364[0], live[0])]);
							}
							let t389: R<1> = R([vandq_u32(t359[0], live[0])]);
							if any(&t389) {
								res = R([vbslq_u32(t389[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t389[0])]);
							}
						}
					}
					if any(&live) {
						let t390 = ix_on(live, t0);
						let t391 = ld_u64(x0b as *const u8, t390, 120);
						let t392: R<2>;
						let t393 = bits(&live);
						if t393.count_ones() <= 2 {
							let t394 = core::mem::transmute::<R<2>, [u32; 32]>(t391);
							let mut t395 = [0u32; 32];
							let mut t396 = t393;
							while t396 != 0 {
								let j = t396.trailing_zeros() as usize;
								t396 &= t396 - 1;
								let t397 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), ((t394[16 + j] as u64) << 32 | t394[j] as u64) as usize as *const u8);
								let t398: u64 = t397 as usize as u64;
								t395[j] = t398 as u32;
								t395[16 + j] = (t398 >> 32) as u32;
							}
							t392 = core::mem::transmute::<[u32; 32], R<2>>(t395);
						} else {
							t392 = i524ceb8a82eb5d04(l, lid0, live, t391);
						}
						x30 = t392;
						let t399 = addrs_w(x30, live);
						x31 = R([vbslq_u32(live[0], x23[0], x31[0])]);
						let mut t400 = Z1;
						let t401: R<1> = R([vandq_u32(live[0], x26[0])]);
						let t402: R<1> = R([vbicq_u32(live[0], x26[0])]);
						if any(&t401) {
							let t403 = ix_on(t401, t0);
							let t404 = ld_u64(x0b as *const u8, t403, 120);
							let t405: R<1>;
							let t406 = bits(&t401);
							if t406.count_ones() <= 2 {
								let t407 = core::mem::transmute::<R<2>, [u32; 32]>(t404);
								let t408 = core::mem::transmute::<R<1>, [u32; 16]>(x22);
								let mut t409 = [0u32; 16];
								let mut t410 = t406;
								while t410 != 0 {
									let j = t410.trailing_zeros() as usize;
									t410 &= t410 - 1;
									let t411 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t407[16 + j] as u64) << 32 | t407[j] as u64) as usize as *const u8, t408[j]);
									t409[j] = vgetq_lane_u32::<0>(t411[0]);
								}
								t405 = core::mem::transmute::<[u32; 16], R<1>>(t409);
							} else {
								t405 = i1076c85d08a18ff8(l, lid0, t401, t404, x22);
							}
							t400 = R([vbslq_u32(t401[0], t405[0], t400[0])]);
						}
						{
							t400 = R([vbslq_u32(t402[0], x23[0], t400[0])]);
						}
						x32 = R([vbslq_u32(live[0], t400[0], x32[0])]);
						let mut t412 = live;
						loop {
							let t413: R<1> = R([vcltq_u32(x31[0], x32[0])]);
							t412 = R([vandq_u32(t412[0], t413[0])]);
							if !any(&t412) { break; }
							let mut t414 = Z1;
							i17ff651b8f259c45(l, lid0, t412, x30, 1u32);
							let t415 = ix_on(t412, t0);
							let t416 = ld_u64(x0b as *const u8, t415, 120);
							let t417 = ic8804ddb89aa1363(l, lid0, t412, t416, x22, x31);
							let t418: R<1> = R([vmvnq_u32(t417[0])]);
							let t419: R<1> = R([vbicq_u32(t412[0], t418[0])]);
							let mut t420: R<1> = t418;
							if any(&t419) {
								let t421 = i0980346c5a5f5445(l, lid0, t419, x0b, x0i, x1, x5, x22, x31);
								let t422: R<1> = R([vmvnq_u32(t421[0])]);
								t420 = R([vbslq_u32(t419[0], t422[0], t420[0])]);
							}
							let t423: R<1> = R([vbicq_u32(t412[0], t420[0])]);
							let mut t424: R<1> = t420;
							if any(&t423) {
								let t425 = if834c877b9120075(l, lid0, t423, x0b, x0i, x1, x5, x31, 1i32);
								let t426: R<1> = R([vmvnq_u32(t425[0])]);
								t424 = R([vbslq_u32(t423[0], t426[0], t424[0])]);
							}
							let t427: R<1> = R([vandq_u32(t412[0], t424[0])]);
							if any(&t427) {
								t414 = R([vorrq_u32(t414[0], t427[0])]);
							}
							let t428: R<1> = R([vbicq_u32(vandq_u32(t412[0], live[0]), t414[0])]);
							if any(&t428) {
								let t429: R<1>;
								let t430 = bits(&t428);
								if t430.count_ones() <= 2 {
									let t431 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
									let t432 = core::mem::transmute::<R<1>, [u32; 16]>(x31);
									let t433 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
									let t434 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
									let t435 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t436 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
									let mut t437 = [0u32; 16];
									let mut t438 = t430;
									while t438 != 0 {
										let j = t438.trailing_zeros() as usize;
										t438 &= t438 - 1;
										let t439 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t431[j], t432[j], t433[j] as i32, ((t434[16 + j] as u64) << 32 | t434[j] as u64) as usize as *const u8, t435[j], t436[j]);
										t437[j] = t439;
									}
									t429 = core::mem::transmute::<[u32; 16], R<1>>(t437);
								} else {
									t429 = i3ec39ff1abd81295(l, lid0, t428, x0b, x0i, x1, x31, x24, x3, x4, x6);
								}
								x6 = R([vbslq_u32(t428[0], t429[0], x6[0])]);
								if x2 {
									res = R([vbslq_u32(t428[0], x6[0], res[0])]);
									live = R([vbicq_u32(live[0], t428[0])]);
								}
							}
							let t440: R<1> = R([vandq_u32(t412[0], live[0])]);
							let t441 = x31;
							x31 = R([vsubq_u32(x31[0], t440[0])]);
							t412 = R([vandq_u32(t412[0], live[0])]);
						}
						if any(&live) {
							let t442: R<1> = R([vceqq_u32(x21[0], t7[0])]);
							let t443: R<1> = R([vmvnq_u32(x27[0])]);
							let t444: R<1> = R([vorrq_u32(t442[0], t443[0])]);
							let t445: R<1> = R([vandq_u32(live[0], t444[0])]);
							{
								res = R([vbslq_u32(t445[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t445[0])]);
							}
							if any(&live) {
								x33 = R([vbslq_u32(live[0], x22[0], x33[0])]);
								let mut t446 = live;
								loop {
									let t447: R<1> = R([vcneq_u32(x33[0], t7[0])]);
									let t448: R<1> = R([vcneq_u32(x33[0], x21[0])]);
									let t449: R<1> = R([vandq_u32(t447[0], t448[0])]);
									t446 = R([vandq_u32(t446[0], t449[0])]);
									if !any(&t446) { break; }
									let t450 = ix_on(t446, t0);
									let t451 = ld_u64(x0b as *const u8, t450, 120);
									let t452 = i134db8613b1ab0de(l, lid0, t446, t451, x33);
									let t453 = iota(0u32);
									let t454 = ix_on(t446, t453);
									let t455 = ld_u32((t452.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t454, 80);
									x33 = R([vbslq_u32(t446[0], t455[0], x33[0])]);
								}
								let t456: R<1> = R([vceqq_u32(x33[0], x21[0])]);
								let t457: R<1> = R([vandq_u32(live[0], t456[0])]);
								if any(&t457) {
									x33 = x22;
									let mut t458 = t457;
									loop {
										let t459: R<1> = R([vcneq_u32(x33[0], x21[0])]);
										t458 = R([vandq_u32(t458[0], t459[0])]);
										if !any(&t458) { break; }
										let mut t460 = Z1;
										let t461 = ix_on(t458, t0);
										let t462 = ld_u64(x0b as *const u8, t461, 120);
										let t463 = i134db8613b1ab0de(l, lid0, t458, t462, x33);
										x35 = 0u32;
										let t464: R<1>;
										let t465 = bits(&t458);
										if t465.count_ones() <= 2 {
											let mut t466 = [0u32; 16];
											let mut t467 = t465;
											while t467 != 0 {
												let j = t467.trailing_zeros() as usize;
												t467 &= t467 - 1;
												let t468: *const u8 = ((t463.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t469 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t468);
												t466[j] = t469;
											}
											t464 = core::mem::transmute::<[u32; 16], R<1>>(t466);
										} else {
											t464 = i042de1e4b481dca5(l, lid0, t458, t463.as_ptr() as *const u8, 0u32);
										}
										x36 = t464;
										let mut t470 = t458;
										loop {
											let t471 = splat(x35);
											let t472: R<1> = R([vcltq_u32(t471[0], x36[0])]);
											t470 = R([vandq_u32(t470[0], t472[0])]);
											if !any(&t470) { break; }
											let mut t473 = Z1;
											i17ff651b8f259c45(l, lid0, t470, x30, 1u32);
											let t474 = ix_on(t470, t0);
											let t475 = ld_u64(x0b as *const u8, t474, 120);
											let t476 = splat(x35);
											x37 = ife8f2679c02595f8(l, lid0, t470, t475, t463.as_ptr() as *const u8, 0u32, t476);
											let t477: R<1> = R([vceqq_u32(x37[0], t7[0])]);
											let t478: R<1> = R([vcgeq_u32(x37[0], x23[0])]);
											let t479: R<1> = R([vorrq_u32(t477[0], t478[0])]);
											let t480: R<1> = R([vbicq_u32(t470[0], t479[0])]);
											let mut t481: R<1> = t479;
											if any(&t480) {
												let t482 = ix_on(t480, t0);
												let t483 = ld_u64(x0b as *const u8, t482, 120);
												let t484 = iota(0u32);
												let t485 = ix_on(t480, t484);
												let t486 = ld_u32((t463.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t485, 80);
												let t487 = ic8804ddb89aa1363(l, lid0, t480, t483, t486, x37);
												let t488: R<1> = R([vmvnq_u32(t487[0])]);
												t481 = R([vbslq_u32(t480[0], t488[0], t481[0])]);
											}
											let t489: R<1> = R([vbicq_u32(t470[0], t481[0])]);
											let mut t490: R<1> = t481;
											if any(&t489) {
												let t491 = i0980346c5a5f5445(l, lid0, t489, x0b, x0i, x1, x5, x21, x37);
												let t492: R<1> = R([vmvnq_u32(t491[0])]);
												t490 = R([vbslq_u32(t489[0], t492[0], t490[0])]);
											}
											let t493: R<1> = R([vbicq_u32(t470[0], t490[0])]);
											let mut t494: R<1> = t490;
											if any(&t493) {
												let t495 = if834c877b9120075(l, lid0, t493, x0b, x0i, x1, x5, x37, -1i32);
												let t496: R<1> = R([vmvnq_u32(t495[0])]);
												t494 = R([vbslq_u32(t493[0], t496[0], t494[0])]);
											}
											let t497: R<1> = R([vandq_u32(t470[0], t494[0])]);
											if any(&t497) {
												t473 = R([vorrq_u32(t473[0], t497[0])]);
											}
											let t498: R<1> = R([vbicq_u32(vandq_u32(t470[0], live[0]), t473[0])]);
											if any(&t498) {
												let t499: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
												let t500: R<1>;
												let t501 = bits(&t498);
												if t501.count_ones() <= 2 {
													let t502 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
													let t503 = core::mem::transmute::<R<1>, [u32; 16]>(x37);
													let t504 = core::mem::transmute::<R<1>, [u32; 16]>(t499);
													let t505 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
													let t506 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
													let t507 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
													let mut t508 = [0u32; 16];
													let mut t509 = t501;
													while t509 != 0 {
														let j = t509.trailing_zeros() as usize;
														t509 &= t509 - 1;
														let t510 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t502[j], t503[j], t504[j] as i32, ((t505[16 + j] as u64) << 32 | t505[j] as u64) as usize as *const u8, t506[j], t507[j]);
														t508[j] = t510;
													}
													t500 = core::mem::transmute::<[u32; 16], R<1>>(t508);
												} else {
													t500 = i3ec39ff1abd81295(l, lid0, t498, x0b, x0i, x1, x37, t499, x3, x4, x6);
												}
												x6 = R([vbslq_u32(t498[0], t500[0], x6[0])]);
												if x2 {
													res = R([vbslq_u32(t498[0], x6[0], res[0])]);
													live = R([vbicq_u32(live[0], t498[0])]);
												}
											}
											let t511: R<1> = R([vandq_u32(t470[0], live[0])]);
											let t512 = x35;
											x35 = x35.wrapping_add(1u32);
											t470 = R([vandq_u32(t470[0], live[0])]);
										}
										let t513: R<1> = R([vbicq_u32(vandq_u32(t458[0], live[0]), t460[0])]);
										if any(&t513) {
											let t514 = iota(0u32);
											let t515 = ix_on(t513, t514);
											let t516 = ld_u32((t463.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t515, 80);
											x33 = R([vbslq_u32(t513[0], t516[0], x33[0])]);
										}
										let t517: R<1> = R([vandq_u32(t458[0], live[0])]);
										t458 = R([vandq_u32(t458[0], live[0])]);
									}
									let t518: R<1> = R([vandq_u32(t457[0], live[0])]);
									if any(&t518) {
										res = R([vbslq_u32(t518[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t518[0])]);
									}
								}
								if any(&live) {
									x38 = 0u32;
									let mut t519 = live;
									loop {
										let t520 = splat(x38);
										let t521: R<1> = R([vcltq_u32(t520[0], x23[0])]);
										t519 = R([vandq_u32(t519[0], t521[0])]);
										if !any(&t519) { break; }
										let mut t522 = Z1;
										i17ff651b8f259c45(l, lid0, t519, x30, 1u32);
										let t523 = ix_on(t519, t0);
										let t524 = ld_u64(x0b as *const u8, t523, 120);
										let t525 = splat(x38);
										let t526 = ic8804ddb89aa1363(l, lid0, t519, t524, x21, t525);
										let t527: R<1> = R([vmvnq_u32(t526[0])]);
										let t528: R<1> = R([vbicq_u32(t519[0], t527[0])]);
										let mut t529: R<1> = t527;
										if any(&t528) {
											let t530 = ix_on(t528, t0);
											let t531 = ld_u64(x0b as *const u8, t530, 120);
											let t532 = splat(x38);
											let t533 = ic8804ddb89aa1363(l, lid0, t528, t531, x22, t532);
											t529 = R([vbslq_u32(t528[0], t533[0], t529[0])]);
										}
										let t534: R<1> = R([vbicq_u32(t519[0], t529[0])]);
										let mut t535: R<1> = t529;
										if any(&t534) {
											let t536 = splat(x38);
											let t537 = i0980346c5a5f5445(l, lid0, t534, x0b, x0i, x1, x5, x21, t536);
											let t538: R<1> = R([vmvnq_u32(t537[0])]);
											t535 = R([vbslq_u32(t534[0], t538[0], t535[0])]);
										}
										let t539: R<1> = R([vbicq_u32(t519[0], t535[0])]);
										let mut t540: R<1> = t535;
										if any(&t539) {
											let t541 = splat(x38);
											let t542 = if834c877b9120075(l, lid0, t539, x0b, x0i, x1, x5, t541, -1i32);
											let t543: R<1> = R([vmvnq_u32(t542[0])]);
											t540 = R([vbslq_u32(t539[0], t543[0], t540[0])]);
										}
										let t544: R<1> = R([vandq_u32(t519[0], t540[0])]);
										if any(&t544) {
											t522 = R([vorrq_u32(t522[0], t544[0])]);
										}
										let t545: R<1> = R([vbicq_u32(vandq_u32(t519[0], live[0]), t522[0])]);
										if any(&t545) {
											let t546: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
											let t547: R<1>;
											let t548 = bits(&t545);
											if t548.count_ones() <= 2 {
												let t549 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
												let t550 = core::mem::transmute::<R<1>, [u32; 16]>(t546);
												let t551 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
												let t552 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
												let t553 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
												let mut t554 = [0u32; 16];
												let mut t555 = t548;
												while t555 != 0 {
													let j = t555.trailing_zeros() as usize;
													t555 &= t555 - 1;
													let t556 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t549[j], x38, t550[j] as i32, ((t551[16 + j] as u64) << 32 | t551[j] as u64) as usize as *const u8, t552[j], t553[j]);
													t554[j] = t556;
												}
												t547 = core::mem::transmute::<[u32; 16], R<1>>(t554);
											} else {
												let t557 = splat(x38);
												t547 = i3ec39ff1abd81295(l, lid0, t545, x0b, x0i, x1, t557, t546, x3, x4, x6);
											}
											x6 = R([vbslq_u32(t545[0], t547[0], x6[0])]);
											if x2 {
												res = R([vbslq_u32(t545[0], x6[0], res[0])]);
												live = R([vbicq_u32(live[0], t545[0])]);
											}
										}
										let t558: R<1> = R([vandq_u32(t519[0], live[0])]);
										let t559 = x38;
										x38 = x38.wrapping_add(1u32);
										t519 = R([vandq_u32(t519[0], live[0])]);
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

/// `enc_choice`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2c16e48e902922f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [u8; 64] {
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	let t0 = ib58a6508ce371302(l, lid0, live, x0, x1);
	let t1 = i99ba57168d0dc66d(l, lid0, live, t0.as_ptr(), 4294967295u32);
	let t2 = i6a3b36628f030456(l, lid0, live, t1.as_ptr());
	res = (t2.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `chains_place_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2d0a0315839dc95(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i66cbcdea38c251b5(l, lid0, live, arg0, x2);
	return res;
}

/// `blooms_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2fb3db72f4cba9e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = 0u32;
	x2 = 0u32;
	loop {
		if !(x2 < (x0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let t0 = i369924d78e255c9f(l, lid0, live, x0, x2);
		let t1: u32;
		if ((t0) == (16u32)) {
			t1 = 1u32;
		} else {
			t1 = 0u32;
		}
		x1 = x1.wrapping_add(t1);
		let t2 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `text_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic32972c4114a8f9b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: &mut R<1>, x2: &mut R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 32);
	let t3: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = Z1;
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 32);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
		let t9 = splat(1u32);
		let t10: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t10[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t11: R<1> = R([t8[0]]);
		let t12 = t7 + cat_w(t11, Z1);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 32);
		let t15: R<1> = R([vceqzq_u32(t14[0])]);
		let t16 = splat(92u32);
		let t17: R<1> = R([vcneq_u32(x3[0], t16[0])]);
		let t18: R<1> = R([vorrq_u32(t15[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		if any(&t19) {
			let t20 = splat(128u32);
			let t21: R<1> = R([vcltq_u32(x3[0], t20[0])]);
			let mut t22 = Z1;
			let t23: R<1> = R([vandq_u32(t19[0], t21[0])]);
			let t24: R<1> = R([vbicq_u32(t19[0], t21[0])]);
			{
				t22 = R([vbslq_u32(t23[0], t9[0], t22[0])]);
			}
			{
				let t25 = splat(224u32);
				let t26: R<1> = R([vcltq_u32(x3[0], t25[0])]);
				let mut t27 = Z1;
				let t28: R<1> = R([vandq_u32(t24[0], t26[0])]);
				let t29: R<1> = R([vbicq_u32(t24[0], t26[0])]);
				{
					let t30 = splat(2u32);
					t27 = R([vbslq_u32(t28[0], t30[0], t27[0])]);
				}
				{
					let t31 = splat(240u32);
					let t32: R<1> = R([vcltq_u32(x3[0], t31[0])]);
					let mut t33 = Z1;
					let t34: R<1> = R([vandq_u32(t29[0], t32[0])]);
					let t35: R<1> = R([vbicq_u32(t29[0], t32[0])]);
					{
						let t36 = splat(3u32);
						t33 = R([vbslq_u32(t34[0], t36[0], t33[0])]);
					}
					{
						let t37 = splat(4u32);
						t33 = R([vbslq_u32(t35[0], t37[0], t33[0])]);
					}
					t27 = R([vbslq_u32(t29[0], t33[0], t27[0])]);
				}
				t22 = R([vbslq_u32(t24[0], t27[0], t22[0])]);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t19[0], x3[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40: R<1> = R([vcltq_u32(t39[0], x4[0])]);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 32);
				let t43: R<1> = R([vcltq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t42[0])]);
				let t44: R<1> = R([vandq_u32(t40[0], t43[0])]);
				t38 = R([vandq_u32(t38[0], t44[0])]);
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 32);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t48: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t48[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t49: R<1> = R([t47[0]]);
				let t50 = t46 + cat_w(t49, Z1);
				let t51 = lda_u8(t50, t38);
				let t52: R<1> = R([vshlq_u32(t51[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
				let t53: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0], t52[0])]);
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t53[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
				let t54: R<1> = R([vandq_u32(t38[0], live[0])]);
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = R([vbslq_u32(t19[0], x4[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 32);
			let t58: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t57[0])]);
			let t59: R<1> = R([vandq_u32(live[0], t58[0])]);
			if any(&t59) {
				let t60 = i7d881ea48724f194(l, lid0, t59, t16, &mut (*x2));
				res = R([vbslq_u32(t59[0], t60[0], res[0])]);
				live = R([vbicq_u32(live[0], t59[0])]);
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 32);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t64: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t64[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t65: R<1> = R([t63[0]]);
				let t66 = t62 + cat_w(t65, Z1);
				x6 = lda_u8(t66, live);
				let t67 = R([vdupq_n_u32(6)]);
				let t68: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[0])]);
				let t69: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[0])]);
				let t70: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[0])]);
				let t71: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[0])]);
				let t72: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[0])]);
				let t73: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t72[0])]);
				let t74 = t73;
				't75: {
					let t76: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], Z))]);
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = i7d881ea48724f194(l, lid0, t76, t77, &mut (*x2));
						res = R([vbslq_u32(t76[0], t78[0], res[0])]);
						live = R([vbicq_u32(live[0], t76[0])]);
					}
					let t79: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(1)))]);
					if any(&t79) {
						let t80 = i7d881ea48724f194(l, lid0, t79, t16, &mut (*x2));
						res = R([vbslq_u32(t79[0], t80[0], res[0])]);
						live = R([vbicq_u32(live[0], t79[0])]);
					}
					let t81: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(2)))]);
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = i7d881ea48724f194(l, lid0, t81, t82, &mut (*x2));
						res = R([vbslq_u32(t81[0], t83[0], res[0])]);
						live = R([vbicq_u32(live[0], t81[0])]);
					}
					let t84: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(3)))]);
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = i7d881ea48724f194(l, lid0, t84, t85, &mut (*x2));
						res = R([vbslq_u32(t84[0], t86[0], res[0])]);
						live = R([vbicq_u32(live[0], t84[0])]);
					}
					let t87: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(4)))]);
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = i7d881ea48724f194(l, lid0, t87, t88, &mut (*x2));
						res = R([vbslq_u32(t87[0], t89[0], res[0])]);
						live = R([vbicq_u32(live[0], t87[0])]);
					}
					let t90: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(5)))]);
					if any(&t90) {
						let t91 = ieb1b7bd2b85dd855(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = R([vbslq_u32(t90[0], t91[0], x7[0])]);
						let t92 = splat(4294967295u32);
						let t93: R<1> = R([vceqq_u32(x7[0], t92[0])]);
						let mut t94 = Z1;
						let t95: R<1> = R([vandq_u32(t90[0], t93[0])]);
						let t96: R<1> = R([vbicq_u32(t90[0], t93[0])]);
						{
							t94 = R([vbslq_u32(t95[0], t92[0], t94[0])]);
						}
						if any(&t96) {
							let t97 = i7d881ea48724f194(l, lid0, t96, x7, &mut (*x2));
							t94 = R([vbslq_u32(t96[0], t97[0], t94[0])]);
						}
						res = R([vbslq_u32(t90[0], t94[0], res[0])]);
						live = R([vbicq_u32(live[0], t90[0])]);
					}
					let t98: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(6)))]);
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
						let t100: R<1> = R([vsubq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t98[0], t100[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
						let t101 = i7d881ea48724f194(l, lid0, t98, t16, &mut (*x2));
						res = R([vbslq_u32(t98[0], t101[0], res[0])]);
						live = R([vbicq_u32(live[0], t98[0])]);
					}
				}
			}
		}
	}
	res
}

/// `live_row`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic32e75984ffe836d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 48);
		let t6 = i134db8613b1ab0de(l, lid0, t0, t5, x3);
		x5 = i8e72985f35d10e81(l, lid0, t0, x0b, x0i, t6.as_ptr() as *const u8, 0u32, x2);
		let t7: R<1> = R([vcneq_u32(x5[0], t1[0])]);
		let t8: R<1> = R([vandq_u32(t0[0], t7[0])]);
		let mut t9: R<1> = t7;
		if any(&t8) {
			let t10 = ix_on(t8, t3);
			let t11 = ld_u64(x0b as *const u8, t10, 48);
			let t12 = i7bc7563cee853aa9(l, lid0, t8, t11, x1, x5);
			t9 = R([vbslq_u32(t8[0], t12[0], t9[0])]);
		}
		let t13: R<1> = R([vandq_u32(t0[0], t9[0])]);
		{
			res = R([vbslq_u32(t13[0], x5[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		let t14: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t14) {
			let t15 = iota(0u32);
			let t16 = ix_on(t14, t15);
			x3 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t16, 80);
		}
		let t17: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t18 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t18[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `chains_place_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic33b0e329ad9ede6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ic2d0a0315839dc95(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ic2d0a0315839dc95(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `layer_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic34a0ae1053db426(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(72u64);
	let t1 = lda_u64(t0, live);
	i08f10f040bc01b3c(l, lid0, live, t1, 1u32);
	let t2 = x0 + splat64(64u64);
	let t3 = lda_u8(t2, live);
	let t4: R<1> = R([vtstq_u32(t3[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = addrs_w(x0, t5);
		let t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
		let t8 = x0 + splat64(44u64);
		let t9: [usize; 16] = core::array::from_fn(|j| t6[j].wrapping_add(44u64 as u64 as usize));
		let t10 = ldj_u32(|j| (t9[j] as *const u8) as *const u8);
		let t11: R<1> = R([vsubq_u32(x1[0], t10[0])]);
		let t12: R<2>;
		let t13 = bits(&t5);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 32]>(t7);
			let t15 = core::mem::transmute::<R<1>, [u32; 16]>(t11);
			let t16 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t17 = [0u32; 32];
			let mut t18 = t13;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t14[16 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
				let t20: u64 = t19 as u64;
				t17[j] = t20 as u32;
				t17[16 + j] = (t20 >> 32) as u32;
			}
			t12 = core::mem::transmute::<[u32; 32], R<2>>(t17);
		} else {
			t12 = ida10d64194e4ab8c(l, lid0, t5, t7, t11, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t5[0], t12[r], res[r])));
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t21 = x0 + splat64(32u64);
		let t22 = lda_u64(t21, live);
		let t23 = eq64(t22, splat64(0u64));
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = lda_u64(x0, t24);
			let t26: R<2>;
			let t27 = bits(&t24);
			if t27.count_ones() <= 2 {
				let t28 = core::mem::transmute::<R<2>, [u32; 32]>(t25);
				let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let t30 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t31 = [0u32; 32];
				let mut t32 = t27;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t28[16 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], t30[j]);
					t31[j] = vgetq_lane_u32::<0>(t33[0]);
					t31[16 + j] = vgetq_lane_u32::<0>(t33[1]);
				}
				t26 = core::mem::transmute::<[u32; 32], R<2>>(t31);
			} else {
				t26 = ifcc406ae282bdf4e(l, lid0, t24, t25, x1, x2);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t24[0], t26[r], res[r])));
			live = R([vbicq_u32(live[0], t24[0])]);
		}
		if any(&live) {
			let t34 = x0 + splat64(40u64);
			let t35 = lda_u32(t34, live);
			let t36 = splat(2u32);
			let t37: R<1> = R([vceqq_u32(t35[0], t36[0])]);
			let mut t38 = Z2;
			let t39: R<1> = R([vandq_u32(live[0], t37[0])]);
			let t40: R<1> = R([vbicq_u32(live[0], t37[0])]);
			if any(&t39) {
				let t41 = x0 + splat64(32u64);
				let t42 = lda_u64(t41, t39);
				let t43 = x0 + splat64(44u64);
				let t44 = lda_u32(t43, t39);
				let t45: R<1> = R([vsubq_u32(x1[0], t44[0])]);
				let t46: R<2>;
				let t47 = bits(&t39);
				if t47.count_ones() <= 2 {
					let t48 = core::mem::transmute::<R<2>, [u32; 32]>(t42);
					let t49 = core::mem::transmute::<R<1>, [u32; 16]>(t45);
					let t50 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t51 = [0u32; 32];
					let mut t52 = t47;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = i24e2a540df547c1d(l, lid0, splat(u32::MAX), ((t48[16 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], t50[j]);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[16 + j] = (t54 >> 32) as u32;
					}
					t46 = core::mem::transmute::<[u32; 32], R<2>>(t51);
				} else {
					t46 = i6a907a1fd05b018b(l, lid0, t39, t42, t45, x2);
				}
				t38 = R(core::array::from_fn(|r| vbslq_u32(t39[0], t46[r], t38[r])));
			}
			if any(&t40) {
				let t55 = x0 + splat64(32u64);
				let t56 = lda_u64(t55, t40);
				let t57 = x0 + splat64(44u64);
				let t58 = lda_u32(t57, t40);
				let t59: R<1> = R([vsubq_u32(x1[0], t58[0])]);
				let t60: R<2>;
				let t61 = bits(&t40);
				if t61.count_ones() <= 2 {
					let t62 = core::mem::transmute::<R<2>, [u32; 32]>(t56);
					let t63 = core::mem::transmute::<R<1>, [u32; 16]>(t59);
					let t64 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t65 = [0u32; 32];
					let mut t66 = t61;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = i9eed04bc3e56aedf(l, lid0, splat(u32::MAX), ((t62[16 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
						let t68: u64 = t67 as u64;
						t65[j] = t68 as u32;
						t65[16 + j] = (t68 >> 32) as u32;
					}
					t60 = core::mem::transmute::<[u32; 32], R<2>>(t65);
				} else {
					t60 = i3875a2bc9f07d6cd(l, lid0, t40, t56, t59, x2);
				}
				t38 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t60[r], t38[r])));
			}
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t38[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wave_join_scan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic34d137be48fd7e8(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ib23c8af41955c588(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib23c8af41955c588(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_cell`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3616cb1f627be53(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: i64, x3: u32, x4: u32, x5: u32) -> R<2> {
	let [mut x6, mut x7] = [Z1; 2];
	let mut x8 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((x5) == (0u32)) {
		res = splat64(x2 as u64);
		return res;
	}
	if ((x3) == (6u32)) {
		let t0: u32;
		if ((x5) == (1u32)) {
			t0 = 320u32;
		} else {
			t0 = 324u32;
		}
		res = splat64((((x1.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned() as i64) as u64);
		return res;
	}
	let mut t1: bool = x3 <= 1u32;
	if t1 {
		t1 = x5 == 2u32;
	}
	if t1 {
		let t2 = ib2b48bcbbde461c1(l, lid0, live, x1, x4);
		let t3 = splat(4u32);
		let t4: R<1> = R([vmulq_u32(t3[0], t2[0])]);
		let t5 = splat(576u32);
		let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
		let t7 = ix_on(live, t6);
		let t8 = ld_u32(x0 as *const u8, t7, 1);
		res = cat_w(lo(t8), Z1);
		return res;
	}
	let mut t9: bool = x3 == 0u32;
	if t9 {
		t9 = x5 == 3u32;
	}
	if t9 {
		let t10 = i5e202994b1a6b4eb(l, lid0, live, (x1.wrapping_add(8usize) as *const *const u8).read_unaligned(), x1.wrapping_add(40usize), x4);
		res = cat_w(lo(t10), Z1);
		return res;
	}
	let mut t11: bool = x3 == 0u32;
	if t11 {
		t11 = x5 == 4u32;
	}
	if t11 {
		let t12 = i7ac1909f15436403(l, lid0, live, (x1.wrapping_add(8usize) as *const *const u8).read_unaligned(), x1.wrapping_add(40usize), x4);
		res = cat_w(lo(t12), Z1);
		return res;
	}
	let mut t13: bool = x3 == 2u32;
	if !t13 {
		t13 = x3 == 3u32;
	}
	let mut t14: bool = t13;
	if t14 {
		t14 = x5 == 1u32;
	}
	if t14 {
		x6 = i2d2a447adb8deb8b(l, lid0, live, x1, x4);
		let t15 = splat(4294967295u32);
		let t16: R<1> = R([vceqq_u32(x6[0], t15[0])]);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], t16[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], t16[0])]);
		{
			let t20 = splat64(((-1i32) as i64) as u64);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t20[r], t17[r])));
		}
		{
			let t21 = cat_w(lo(x6), Z1);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t21[r], t17[r])));
		}
		res = t17;
		return res;
	}
	let mut t22: bool = x3 == 2u32;
	if t22 {
		t22 = x5 == 2u32;
	}
	if t22 {
		let t23 = i189c520515c550b7(l, lid0, live, x1, x4);
		let t24 = splat(111u32);
		let t25: R<1> = R([vaddq_u32(t24[0], t23[0])]);
		let t26 = splat(4u32);
		let t27: R<1> = R([vmulq_u32(t26[0], t25[0])]);
		let t28 = splat(576u32);
		let t29: R<1> = R([vaddq_u32(t28[0], t27[0])]);
		let t30 = ix_on(live, t29);
		let t31 = ld_u32(x0 as *const u8, t30, 1);
		res = cat_w(lo(t31), Z1);
		return res;
	}
	let mut t32: bool = x3 == 3u32;
	if t32 {
		t32 = x5 == 3u32;
	}
	if t32 {
		x7 = i2d2a447adb8deb8b(l, lid0, live, x1, x4);
		let t33 = splat(4294967295u32);
		let t34: R<1> = R([vceqq_u32(x7[0], t33[0])]);
		let mut t35 = Z2;
		let t36: R<1> = R([vandq_u32(live[0], t34[0])]);
		let t37: R<1> = R([vbicq_u32(live[0], t34[0])]);
		{
			let t38 = splat64(((-1i32) as i64) as u64);
			t35 = R(core::array::from_fn(|r| vbslq_u32(t36[0], t38[r], t35[r])));
		}
		if any(&t37) {
			let t39: R<2>;
			let t40 = bits(&t37);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t42 = [0u32; 32];
				let mut t43 = t40;
				while t43 != 0 {
					let j = t43.trailing_zeros() as usize;
					t43 &= t43 - 1;
					let t44 = i2427d80b1d72f8b1(l, lid0, splat(u32::MAX), x1, t41[j], x4);
					t42[j] = vgetq_lane_u32::<0>(t44[0]);
					t42[16 + j] = vgetq_lane_u32::<0>(t44[1]);
				}
				t39 = core::mem::transmute::<[u32; 32], R<2>>(t42);
			} else {
				let t45 = splat64(x1 as usize as u64);
				let t46 = splat(x4);
				t39 = ia46e7fd041c8b358(l, lid0, t37, t45, x7, t46);
			}
			t35 = R(core::array::from_fn(|r| vbslq_u32(t37[0], t39[r], t35[r])));
		}
		res = t35;
		return res;
	}
	let mut t47: bool = x3 == 4u32;
	if t47 {
		t47 = x5 == 2u32;
	}
	if t47 {
		let t48 = i1cba9b614f67d330(l, lid0, live, x1, x4);
		res = splat64((t48 as i64) as u64);
		return res;
	}
	let mut t49: bool = x3 == 5u32;
	if t49 {
		t49 = x5 == 2u32;
	}
	if t49 {
		x8 = splat64(0i64 as u64);
		let t50 = splat64(x1 as usize as u64);
		let t51 = splat(x4);
		let t52 = ic49c27649fa5046c(l, lid0, live, t50, t51, &mut x8);
		let t53: R<1> = R([vandq_u32(live[0], t52[0])]);
		{
			res = R(core::array::from_fn(|r| vbslq_u32(t53[0], x8[r], res[r])));
			live = R([vbicq_u32(live[0], t53[0])]);
		}
		if any(&live) {
			let t54: R<1>;
			let t55 = bits(&live);
			if t55.count_ones() <= 2 {
				let mut t56 = [0u32; 16];
				let mut t57 = t55;
				while t57 != 0 {
					let j = t57.trailing_zeros() as usize;
					t57 &= t57 - 1;
					let t58 = i32bf6400d51ced76(l, lid0, splat(u32::MAX), x1, x4);
					t56[j] = t58;
				}
				t54 = core::mem::transmute::<[u32; 16], R<1>>(t56);
			} else {
				let t59 = i32bf6400d51ced76(l, lid0, live, x1, x4);
				t54 = splat(t59);
			}
			let t60 = cat_w(lo(t54), Z1);
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t60[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	if any(&live) {
		let t61 = splat64((x4 as i64) as u64);
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t61[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `intern_made_scan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic36d44c390ed398c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x16 = [0u8; 24];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = i2854445ffed4a333(l, lid0, live, t11);
		x13 = (x11.wrapping_add(320usize) as *const u32).read_unaligned();
		x14 = (x11.wrapping_add(324usize) as *const u32).read_unaligned();
		't13: loop {
			if !(x14 < x13) { break; }
			't14: {
				x15 = 384u32.wrapping_add(16u32.wrapping_mul(x14));
				let mut t15: bool = (x11.wrapping_add((x15 as u64) as usize) as *const u64).read_unaligned() != 18446744073709551615u64;
				if !t15 {
					let t16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t17 = ifa4348aa083c0079(l, lid0, live, x11, t16, x14, x16.as_mut_ptr() as *const u8);
					t15 = !t17;
				}
				if t15 {
					break 't14;
				}
				let t18 = i1d53b0d4834a8952(l, lid0, live, t12.as_ptr(), x16.as_mut_ptr() as *const u8);
				let t19 = core::mem::transmute::<R<1>, [u32; 16]>(t18);
				let t20 = bits(&live);
				if t20 != 0 { let j = 31 - t20.leading_zeros() as usize; (x11.wrapping_add((x15 as u64) as usize) as *mut u64).write_unaligned((t19[j] as usize).wrapping_mul(1) as u64); }
			}
			let t21 = x14;
			x14 = x14.wrapping_add(1u32);
		}
		(x11.wrapping_add(324usize) as *mut u32).write_unaligned(x13);
	}
}

/// `kill_place_pass`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic391731326a70e7b(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ied48224a11c59d7f(l, lid0, splat(u32::MAX), x1, x2, x4, x5);
	x9 = icbb71b0266e4bfc8(l, lid0, splat(u32::MAX), x1, x2, x4, x5);
	let t0 = i0e2a76dc9c2b1481(l, lid0, x0, x3, x8, x6, (x1.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned(), x7);
	(x3.wrapping_add((x9.wrapping_add(4u32.wrapping_mul(t0)) as u64) as usize) as *mut u32).write_unaligned((x3.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(x7)) as u64) as usize) as *const u32).read_unaligned());
}

/// `clif_f16_parent_step`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic395575d6c67cf6b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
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
	x4 = id3957cb2441e3f89(l, lid0, live, x0, x1, x3);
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

/// `k0_pass_scan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3a81ab4c625eaa2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x24: [R<2>; 36] = [Z2; 36];
	let mut x28 = [[0u8; 152]; 16];
	let mut x29: [R<1>; 9] = [Z1; 9];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x37: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let [mut x25, mut x26, mut x27, mut x34, mut x36, mut x38, mut x35_0, mut x35_4] = [Z1; 8];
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
	x15 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = i57debe07090db760(l, lid0, splat(u32::MAX), arg0, arg2);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = iedeb8262966b3b5c(l, lid0, splat(u32::MAX), x16);
	x19 = i6fb247a44eee1e74(l, lid0, splat(u32::MAX), x15, x18);
	x20 = 4294967295u32;
	x21 = 0u32;
	loop {
		if !(x21 < x19) { break; }
		x22 = x9.wrapping_add(x21);
		let t15 = iota(x22);
		let t16 = splat(x19);
		let t17: R<1> = R([vcltq_u32(t15[0], t16[0])]);
		let mut t18: R<1> = t17;
		if any(&t17) {
			let t19: R<1>;
			let t20 = bits(&t17);
			if t20.count_ones() <= 2 {
				let mut t21 = [0u32; 16];
				let mut t22 = t20;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = iabd999a9a86e77a5(l, lid0, splat(u32::MAX), x18);
					t21[j] = t23;
				}
				t19 = core::mem::transmute::<[u32; 16], R<1>>(t21);
			} else {
				let t24 = iabd999a9a86e77a5(l, lid0, t17, x18);
				t19 = splat(t24);
			}
			let t25: R<1> = R([vmlaq_u32(vdupq_n_u32(x22.wrapping_mul(9u32).wrapping_add(0u32).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(9u32.wrapping_mul(4u32)))]);
			let t26: R<1> = R([vaddq_u32(t19[0], t25[0])]);
			let t27 = ix_on(t17, t26);
			let t28 = ld_u32(x15 as *const u8, t27, 1);
			let t29 = splat(4294967295u32);
			let t30: R<1> = R([vceqq_u32(t28[0], t29[0])]);
			t18 = R([vbslq_u32(t17[0], t30[0], t18[0])]);
		}
		let mut t31 = Z1;
		let t32: R<1> = R([vmvnq_u32(t18[0])]);
		{
			t31 = R([vbslq_u32(t18[0], t15[0], t31[0])]);
		}
		{
			let t33 = splat(4294967295u32);
			t31 = R([vbslq_u32(t32[0], t33[0], t31[0])]);
		}
		x23 = i84c8f47fe652d41b(l, lid0, splat(u32::MAX), t31, x9, x10, arg8);
		let t34: u32;
		if ((x23) < (x20)) {
			t34 = x23;
		} else {
			t34 = x20;
		}
		x20 = t34;
		x21 = x21.wrapping_add(x10);
	}
	if ((x20) != (4294967295u32)) {
		if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
			return;
		} else {
			let t35 = iota(x9);
			let t36 = Z1;
			let t37: R<1> = R([vcneq_u32(t35[0], t36[0])]);
			let t38: R<1> = R([vandq_u32(live[0], t37[0])]);
			{
				live = R([vbicq_u32(live[0], t38[0])]);
			}
			if any(&live) {
				x26 = splat(4294967295u32);
				let t39 = splat(x20);
				x27 = ifd1e4ebcb4c22d77(l, lid0, live, arg0, arg1, arg2, t39, &mut x24, &mut x25);
				let t40 = core::mem::transmute::<R<1>, [u32; 16]>(live);
				for j in 0..16 { if t40[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 152); } }
				let t41 = core::mem::transmute::<R<1>, [u32; 16]>(live);
				for j in 0..16 { if t41[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 36); } }
				let t42 = iota(0u32);
				let t43 = words1(t42);
				stj_u32(live, t36, |j| ((x28.as_mut_ptr() as *const u8) as *mut u8).add(t43[j] as usize * 152));
				let t44 = core::mem::transmute::<R<1>, [u32; 16]>(live);
				for j in 0..16 { if t44[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8).wrapping_add(36) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 36); } }
				let t45 = words1(t42);
				stj_u32(live, t36, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(36) as *mut u8).add(t45[j] as usize * 152));
				let t46 = core::mem::transmute::<R<1>, [u32; 16]>(live);
				for j in 0..16 { if t46[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8).wrapping_add(72) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 72); } }
				let t47 = splat64(0u64);
				let t48 = words1(t42);
				stj_u64(live, t47, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(72) as *mut u8).add(t48[j] as usize * 152));
				let t49 = splat(if 0i32 != 0 { 1 } else { 0 });
				let t50 = words1(t42);
				stj_u8(live, t49, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(144) as *mut u8).add(t50[j] as usize * 152));
				let t51 = splat(0i32 as u32);
				let t52 = words1(t42);
				stj_u32(live, t51, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(148) as *mut u8).add(t52[j] as usize * 152));
				let t53 = x28.as_mut_ptr() as *const u8;
				let t54 = i3c191f8b5228a940(l, lid0, live, &mut x24, t53, 0u32, x27, &mut x26);
				let t55 = bits(&live);
				if t55 != 0 {
				    let j = 31 - t55.leading_zeros() as usize;
				    (x15.wrapping_add(328usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t54)[j]);
				}
				let t56 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
				let t57 = bits(&live);
				if t57 != 0 { let j = 31 - t57.leading_zeros() as usize; (x15.wrapping_add(320usize) as *mut u64).write_unaligned((t56[j] as usize).wrapping_mul(1) as u64); }
				let t58 = bits(&live);
				if t58 != 0 {
				    let j = 31 - t58.leading_zeros() as usize;
				    (x15.wrapping_add(332usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x25)[j]);
				}
				let t59 = core::mem::transmute::<R<2>, [u32; 32]>(x24[22]);
				let t60 = bits(&live);
				if t60 != 0 { let j = 31 - t60.leading_zeros() as usize; (x15.wrapping_add(344usize) as *mut i64).write_unaligned(((t59[16 + j] as u64) << 32 | t59[j] as u64) as i64); }
				(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32);
				return;
			}
		}
	}
	if any(&live) {
		x30 = 0u32;
		loop {
			if !(x30 < 9u32) { break; }
			let t61 = (x30 as u64).wrapping_mul(4u64) as usize / 4;
			let t62 = Z1;
			x29[t61] = R([vbslq_u32(live[0], t62[0], x29[t61][0])]);
			let t63 = x30;
			x30 = x30.wrapping_add(1u32);
		}
		x31 = 0u32;
		loop {
			if !(x31 < x19) { break; }
			x32 = x9.wrapping_add(x31);
			x33 = 0u32;
			loop {
				if !(x33 < 9u32) { break; }
				let t64 = iota(x32);
				let t65 = splat(x19);
				let t66: R<1> = R([vcltq_u32(t64[0], t65[0])]);
				let mut t67 = Z1;
				let t68: R<1> = R([vandq_u32(live[0], t66[0])]);
				let t69: R<1> = R([vbicq_u32(live[0], t66[0])]);
				if any(&t68) {
					let t70: R<1>;
					let t71 = bits(&t68);
					if t71.count_ones() <= 2 {
						let mut t72 = [0u32; 16];
						let mut t73 = t71;
						while t73 != 0 {
							let j = t73.trailing_zeros() as usize;
							t73 &= t73 - 1;
							let t74 = iabd999a9a86e77a5(l, lid0, splat(u32::MAX), x18);
							t72[j] = t74;
						}
						t70 = core::mem::transmute::<[u32; 16], R<1>>(t72);
					} else {
						let t75 = iabd999a9a86e77a5(l, lid0, t68, x18);
						t70 = splat(t75);
					}
					let t76: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(9u32).wrapping_add(x33).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(9u32.wrapping_mul(4u32)))]);
					let t77: R<1> = R([vaddq_u32(t70[0], t76[0])]);
					let t78 = ix_on(t68, t77);
					let t79 = ld_u32(x15 as *const u8, t78, 1);
					t67 = R([vbslq_u32(t68[0], t79[0], t67[0])]);
				}
				{
					let t80 = Z1;
					t67 = R([vbslq_u32(t69[0], t80[0], t67[0])]);
				}
				x34 = t67;
				let t81 = ic28e8299ae6df8b2(l, lid0, live, x34, x9, x10, arg8);
				let t82 = iota(0u32);
				let t83 = ix_on(live, t82);
				x35_0 = ld_u32((t81.as_ptr() as *const u8) as *const u8, t83, 8);
				let t84 = ix_on(live, t82);
				x35_4 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(4) as *const u8, t84, 8);
				let t85 = splat(x19);
				let t86: R<1> = R([vcltq_u32(t64[0], t85[0])]);
				let t87: R<1> = R([vandq_u32(live[0], t86[0])]);
				{
					let t88 = (x33 as u64).wrapping_mul(4u64) as usize / 4;
					let t89: R<1> = R([vaddq_u32(x29[t88][0], x35_0[0])]);
					let t90: R<1>;
					let t91 = bits(&t87);
					if t91.count_ones() <= 2 {
						let mut t92 = [0u32; 16];
						let mut t93 = t91;
						while t93 != 0 {
							let j = t93.trailing_zeros() as usize;
							t93 &= t93 - 1;
							let t94 = iabd999a9a86e77a5(l, lid0, splat(u32::MAX), x18);
							t92[j] = t94;
						}
						t90 = core::mem::transmute::<[u32; 16], R<1>>(t92);
					} else {
						let t95 = iabd999a9a86e77a5(l, lid0, t87, x18);
						t90 = splat(t95);
					}
					let t96: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(9u32).wrapping_add(x33).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(9u32.wrapping_mul(4u32)))]);
					let t97: R<1> = R([vaddq_u32(t90[0], t96[0])]);
					let t98 = words1(t97);
					stj_u32(t87, t89, |j| (x15 as *mut u8).add(t98[j] as usize * 1));
				}
				let t99 = (x33 as u64).wrapping_mul(4u64) as usize / 4;
				let t100: R<1> = R([vaddq_u32(x29[t99][0], x35_4[0])]);
				x29[t99] = R([vbslq_u32(live[0], t100[0], x29[t99][0])]);
				let t101 = x33;
				x33 = x33.wrapping_add(1u32);
			}
			x31 = x31.wrapping_add(x10);
		}
		let t102 = iota(x9);
		let t103 = Z1;
		let t104: R<1> = R([vceqq_u32(t102[0], t103[0])]);
		let t105: R<1> = R([vandq_u32(live[0], t104[0])]);
		{
			x36 = t103;
			x37 = 0u32;
			loop {
				if !(x37 < 9u32) { break; }
				let t106 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
				let t107: R<1> = R([vceqq_u32(x29[t106][0], t103[0])]);
				let mut t108 = Z1;
				let t109: R<1> = R([vandq_u32(t105[0], t107[0])]);
				let t110: R<1> = R([vbicq_u32(t105[0], t107[0])]);
				{
					t108 = R([vbslq_u32(t109[0], t103[0], t108[0])]);
				}
				if any(&t110) {
					let t111: R<2>;
					let t112 = bits(&t110);
					let mut t113 = [0u32; 32];
					let mut t114 = t112;
					while t114 != 0 {
						let j = t114.trailing_zeros() as usize;
						t114 &= t114 - 1;
						let t115: u32 = (arg1.wrapping_add((4u32.wrapping_add(x37) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
						let t116 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t115);
						let t117: u64 = t116 as usize as u64;
						t113[j] = t117 as u32;
						t113[16 + j] = (t117 >> 32) as u32;
					}
					t111 = core::mem::transmute::<[u32; 32], R<2>>(t113);
					let t118 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
					let t119 = i5867f467bf142651(l, lid0, t110, t111, x29[t118]);
					t108 = R([vbslq_u32(t110[0], t119[0], t108[0])]);
				}
				x38 = t108;
				let t120 = bits(&t105);
				if t120 != 0 {
				    let j = 31 - t120.leading_zeros() as usize;
				    (arg8_x7.wrapping_add((x37 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x38)[j]);
				}
				let t121 = splat(4294967295u32);
				let t122: R<1> = R([vceqq_u32(x38[0], t121[0])]);
				let mut t123 = Z1;
				let t124: R<1> = R([vandq_u32(t105[0], t122[0])]);
				let t125: R<1> = R([vbicq_u32(t105[0], t122[0])]);
				{
					t123 = R([vbslq_u32(t124[0], t121[0], t123[0])]);
				}
				{
					let t126 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
					let t127: R<1> = R([vaddq_u32(x38[0], x29[t126][0])]);
					t123 = R([vbslq_u32(t125[0], t127[0], t123[0])]);
				}
				let t128 = bits(&t105);
				if t128 != 0 {
				    let j = 31 - t128.leading_zeros() as usize;
				    (x15.wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x37)) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t123)[j]);
				}
				let t129: R<1> = R([vceqq_u32(x38[0], t121[0])]);
				let mut t130 = Z1;
				let t131: R<1> = R([vandq_u32(t105[0], t129[0])]);
				let t132: R<1> = R([vbicq_u32(t105[0], t129[0])]);
				{
					t130 = R([vbslq_u32(t131[0], t103[0], t130[0])]);
				}
				{
					let t133 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
					t130 = R([vbslq_u32(t132[0], x29[t133][0], t130[0])]);
				}
				x36 = R([vaddq_u32(x36[0], t130[0])]);
				let t134 = x37;
				x37 = x37.wrapping_add(1u32);
			}
			let t135 = core::mem::transmute::<R<1>, [u32; 16]>(x36);
			let t136 = bits(&t105);
			if t136 != 0 { let j = 31 - t136.leading_zeros() as usize; (x15.wrapping_add(336usize) as *mut u64).write_unaligned((t135[j] as usize).wrapping_mul(1) as u64); }
		}
		i20df2760bcb5ce2d(l, lid0, live);
		x39 = x9;
		let mut t137 = live;
		loop {
			let t138 = iota(x39);
			let t139 = splat(x19);
			let t140: R<1> = R([vcltq_u32(t138[0], t139[0])]);
			t137 = R([vandq_u32(t137[0], t140[0])]);
			if !any(&t137) { break; }
			x40 = 0u32;
			loop {
				if !(x40 < 9u32) { break; }
				let t141: R<1>;
				if (((arg8_x7.wrapping_add((((x40) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
					t141 = splat(4294967295u32);
				} else {
					let t142: R<1>;
					let t143 = bits(&t137);
					if t143.count_ones() <= 2 {
						let mut t144 = [0u32; 16];
						let mut t145 = t143;
						while t145 != 0 {
							let j = t145.trailing_zeros() as usize;
							t145 &= t145 - 1;
							let t146 = iabd999a9a86e77a5(l, lid0, splat(u32::MAX), x18);
							t144[j] = t146;
						}
						t142 = core::mem::transmute::<[u32; 16], R<1>>(t144);
					} else {
						let t147 = iabd999a9a86e77a5(l, lid0, t137, x18);
						t142 = splat(t147);
					}
					let t148: R<1> = R([vmlaq_u32(vdupq_n_u32(x39.wrapping_mul(9u32).wrapping_add(x40).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(9u32.wrapping_mul(4u32)))]);
					let t149: R<1> = R([vaddq_u32(t142[0], t148[0])]);
					let t150 = ix_on(t137, t149);
					let t151 = ld_u32(x15 as *const u8, t150, 1);
					let t152 = splat((arg8_x7.wrapping_add((x40 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t141 = R([vaddq_u32(t152[0], t151[0])]);
				}
				let t153: R<1>;
				let t154 = bits(&t137);
				if t154.count_ones() <= 2 {
					let mut t155 = [0u32; 16];
					let mut t156 = t154;
					while t156 != 0 {
						let j = t156.trailing_zeros() as usize;
						t156 &= t156 - 1;
						let t157 = iabd999a9a86e77a5(l, lid0, splat(u32::MAX), x18);
						t155[j] = t157;
					}
					t153 = core::mem::transmute::<[u32; 16], R<1>>(t155);
				} else {
					let t158 = iabd999a9a86e77a5(l, lid0, t137, x18);
					t153 = splat(t158);
				}
				let t159: R<1> = R([vmlaq_u32(vdupq_n_u32(x39.wrapping_mul(9u32).wrapping_add(x40).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(9u32.wrapping_mul(4u32)))]);
				let t160: R<1> = R([vaddq_u32(t153[0], t159[0])]);
				let t161 = words1(t160);
				stj_u32(t137, t141, |j| (x15 as *mut u8).add(t161[j] as usize * 1));
				let t162 = x40;
				x40 = x40.wrapping_add(1u32);
			}
			let t163: R<1> = R([vandq_u32(t137[0], live[0])]);
			x39 = x39.wrapping_add(x10);
		}
	}
}

/// `rel_own`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3bf9e2590c16834(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(40u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	res = if8d8ed746820873a(l, lid0, live, x0, t1, x2, x3);
	return res;
}

/// `ukl_stc_u32`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3da5241ecad7a0d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: R<1>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat64(x0 as usize as u64) + x1;
	let t1 = splat(7u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = splat(3u32);
	let t4: R<1> = R([vandq_u32(t2[0], t3[0])]);
	let t5 = Z1;
	let t6: R<1> = R([vceqq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(vdupq_n_u32(if 1i32 != 0 { u32::MAX } else { 0 }), t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		let t9: R<1> = R([x2i[0]]);
		let t10 = splat64(x2b as usize as u64) + cat_w(t9, Z1);
		let t11: R<1> = R([t10[0]]);
		let t12: R<2> = R([t8[0], t8[0]]);
		let t13 = x1 & t12;
		let t14 = splat64(x0 as usize as u64) + t13;
		sta_u32(t14, t8, t11);
	}
	let t15: R<1> = R([vbicq_u32(live[0], t7[0])]);
	{
		let t16 = bits(&t15);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x2i);
			let mut t19 = t16;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				i61a0e71d612ff442(l, lid0, splat(u32::MAX), x0, (t17[16 + j] as u64) << 32 | t17[j] as u64, (x2b as *const u8).wrapping_add((t18[j] as usize).wrapping_mul(1)) as usize as u64, 32u32);
			}
		} else {
			let t20: R<1> = R([x2i[0]]);
			let t21 = splat64(x2b as usize as u64) + cat_w(t20, Z1);
			let t22 = cat_w(lo(t21), hi(t21));
			i7fb008987893e92e(l, lid0, t15, x0, x1, t22, 32u32);
		}
	}
}

/// `consolidate_count_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3f6b6bc04dfce27(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i5fd46182117becb4(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i5fd46182117becb4(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_owner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4560c54a33318fc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat64(x0 as usize as u64);
	let t1 = ie3f59bb709e17b41(l, lid0, live, t0, x1);
	let t2 = i432ee795c44c84ee(l, lid0, live, t1);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6 = splat(5u32);
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0])]);
	}
	if any(&t5) {
		let t7: R<1>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t10 = [0u32; 16];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ic848a1b9e59e9e96(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 16], R<1>>(t10);
		} else {
			let t13 = splat64(x0 as usize as u64);
			t7 = ie3f59bb709e17b41(l, lid0, t5, t13, x1);
		}
		let t14: R<1>;
		let t15 = bits(&t5);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<1>, [u32; 16]>(t7);
			let mut t17 = [0u32; 16];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = id46bae68a696b38f(l, lid0, splat(u32::MAX), t16[j]);
				t17[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 16], R<1>>(t17);
		} else {
			t14 = if6b32ef2b360713a(l, lid0, t5, t7);
		}
		t3 = R([vbslq_u32(t5[0], t14[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `sk_sat_add`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic48619a771d6bc6f(l: &Launch, lid0: u32, k: R<1>, x0: u64, x1: u64) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if (((x0).wrapping_add(x1)) < (x0)) {
		t0 = 18446744073709551615u64;
	} else {
		t0 = x0.wrapping_add(x1);
	}
	res = t0;
	return res;
}

