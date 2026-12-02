//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_xwalk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i849c0ed37fb454b6(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: bool, x3: R<2>, x4: R<1>) -> R<1> {
	let mut x11: u32 = 0;
	let mut x22: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x31: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x13, mut x14, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x23, mut x24, mut x25, mut x26, mut x29, mut x30] = [Z1; 21];
	let mut x16 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 72);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 72);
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
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 72);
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
			let t23 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t22, 72);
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
			let t32 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t31, 72);
			let t33 = ix_on(t21, t0);
			let t34 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t33, 72);
			let t35 = ix_on(t21, t0);
			let t36 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t35, 72);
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
					let t54 = if0d156c4a44d3917(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(72)), t49[j], t50[j], t51[j] as i32);
					t52[j] = t54;
				}
				t47 = core::mem::transmute::<[u32; 16], R<1>>(t52);
			} else {
				t47 = ida2012baccc4ea55(l, lid0, t21, x0b, x0i, x5, t24, t46);
			}
			x7 = t47;
			let t55: R<1> = R([vceqq_u32(x7[0], t7[0])]);
			let t56: R<1> = R([vandq_u32(t21[0], t55[0])]);
			{
				res = R([vbslq_u32(t56[0], t6[0], res[0])]);
				live = R([vbicq_u32(live[0], t56[0])]);
			}
			let t57: R<1> = R([vandq_u32(t21[0], live[0])]);
			if any(&t57) {
				let t58 = ix_on(t57, t0);
				let t59 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t58, 72);
				let t60: R<1>;
				let t61 = bits(&t57);
				if t61.count_ones() <= 2 {
					let t62 = core::mem::transmute::<R<2>, [u32; 32]>(t59);
					let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut t64 = [0u32; 16];
					let mut t65 = t61;
					while t65 != 0 {
						let j = t65.trailing_zeros() as usize;
						t65 &= t65 - 1;
						let t66 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t62[16 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j]);
						t64[j] = t66;
					}
					t60 = core::mem::transmute::<[u32; 16], R<1>>(t64);
				} else {
					t60 = i4e7f85ed6c92bde8(l, lid0, t57, t59, x1);
				}
				let t67 = splat(4u32);
				x8 = R([vceqq_u32(t60[0], t67[0])]);
				let t68 = ix_on(t57, t0);
				let t69 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t68, 72);
				let t70: R<1>;
				let t71 = bits(&t57);
				if t71.count_ones() <= 2 {
					let t72 = core::mem::transmute::<R<2>, [u32; 32]>(t69);
					let t73 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t74 = [0u32; 16];
					let mut t75 = t71;
					while t75 != 0 {
						let j = t75.trailing_zeros() as usize;
						t75 &= t75 - 1;
						let t76 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t72[16 + j] as u64) << 32 | t72[j] as u64) as usize as *const u8, t73[j], 2u32);
						t74[j] = t76;
					}
					t70 = core::mem::transmute::<[u32; 16], R<1>>(t74);
				} else {
					t70 = i5fc9e3d704c246fd(l, lid0, t57, t69, x5, 2u32);
				}
				x9 = t70;
				let t77: R<1> = R([vceqq_u32(x9[0], t7[0])]);
				let t78: R<1> = R([vandq_u32(x8[0], t77[0])]);
				let t79: R<1> = R([vandq_u32(t57[0], t78[0])]);
				{
					res = R([vbslq_u32(t79[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t79[0])]);
				}
				let t80: R<1> = R([vandq_u32(t57[0], live[0])]);
				if any(&t80) {
					let mut t81 = Z1;
					let t82: R<1> = R([vandq_u32(t80[0], x8[0])]);
					let t83: R<1> = R([vbicq_u32(t80[0], x8[0])]);
					if any(&t82) {
						let t84 = ix_on(t82, t0);
						let t85 = ld_u64(x0b as *const u8, t84, 72);
						let t86: R<1>;
						let t87 = bits(&t82);
						if t87.count_ones() <= 2 {
							let t88 = core::mem::transmute::<R<2>, [u32; 32]>(t85);
							let t89 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
							let mut t90 = [0u32; 16];
							let mut t91 = t87;
							while t91 != 0 {
								let j = t91.trailing_zeros() as usize;
								t91 &= t91 - 1;
								let t92 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t88[16 + j] as u64) << 32 | t88[j] as u64) as usize as *const u8, t89[j]);
								t90[j] = vgetq_lane_u32::<0>(t92[0]);
							}
							t86 = core::mem::transmute::<[u32; 16], R<1>>(t90);
						} else {
							t86 = i1076c85d08a18ff8(l, lid0, t82, t85, x9);
						}
						t81 = R([vbslq_u32(t82[0], t86[0], t81[0])]);
					}
					{
						t81 = R([vbslq_u32(t83[0], t6[0], t81[0])]);
					}
					x10 = t81;
					let t93 = ie5b0c4ba620cf365(l, lid0, t80, x0b, x0i, x1, x5, x7);
					x12 = i5605a1ae00724536(l, lid0, t80, t93.as_ptr() as *const u8, 0u32);
					let mut t94 = t80;
					loop {
						let t95: R<1> = R([vcneq_u32(x12[0], t7[0])]);
						t94 = R([vandq_u32(t94[0], t95[0])]);
						if !any(&t94) { break; }
						let mut t96 = Z1;
						let t97: R<1> = R([vandq_u32(t94[0], x8[0])]);
						let mut t98: R<1> = x8;
						if any(&t97) {
							let t99: R<1> = R([vcgeq_u32(x12[0], x10[0])]);
							let t100: R<1> = R([vbicq_u32(t97[0], t99[0])]);
							let mut t101: R<1> = t99;
							if any(&t100) {
								let t102 = ix_on(t100, t0);
								let t103 = ld_u64(x0b as *const u8, t102, 72);
								let t104 = i7bc7563cee853aa9(l, lid0, t100, t103, x9, x12);
								let t105: R<1> = R([vmvnq_u32(t104[0])]);
								t101 = R([vbslq_u32(t100[0], t105[0], t101[0])]);
							}
							t98 = R([vbslq_u32(t97[0], t101[0], t98[0])]);
						}
						let t106: R<1> = R([vandq_u32(t94[0], t98[0])]);
						if any(&t106) {
							t96 = R([vorrq_u32(t96[0], t106[0])]);
						}
						let t107: R<1> = R([vbicq_u32(vandq_u32(t94[0], live[0]), t96[0])]);
						if any(&t107) {
							let t108 = i340dcc0c154dc371(l, lid0, t107, x0b, x0i, x1, x5, x7, x12);
							let t109: R<1> = R([vmvnq_u32(t108[0])]);
							let t110: R<1> = R([vandq_u32(t107[0], t109[0])]);
							if any(&t110) {
								t96 = R([vorrq_u32(t96[0], t110[0])]);
							}
							let t111: R<1> = R([vbicq_u32(vandq_u32(t107[0], live[0]), t96[0])]);
							if any(&t111) {
								let t112: R<1>;
								let t113 = bits(&t111);
								if t113.count_ones() <= 2 {
									let t114 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
									let t115 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
									let t116 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
									let t117 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t118 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
									let mut t119 = [0u32; 16];
									let mut t120 = t113;
									while t120 != 0 {
										let j = t120.trailing_zeros() as usize;
										t120 &= t120 - 1;
										let t121 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(72)), t114[j], t115[j], 1i32, ((t116[16 + j] as u64) << 32 | t116[j] as u64) as usize as *const u8, t117[j], t118[j]);
										t119[j] = t121;
									}
									t112 = core::mem::transmute::<[u32; 16], R<1>>(t119);
								} else {
									let t122 = splat(1i32 as u32);
									t112 = ic24a8a17cbe4c0e3(l, lid0, t111, x0b, x0i, x1, x12, t122, x3, x4, x6);
								}
								x6 = R([vbslq_u32(t111[0], t112[0], x6[0])]);
								if x2 {
									res = R([vbslq_u32(t111[0], x6[0], res[0])]);
									live = R([vbicq_u32(live[0], t111[0])]);
								}
							}
						}
						let t123: R<1> = R([vandq_u32(t94[0], live[0])]);
						let t124 = i5605a1ae00724536(l, lid0, t123, t93.as_ptr() as *const u8, 0u32);
						x12 = R([vbslq_u32(t123[0], t124[0], x12[0])]);
						t94 = R([vandq_u32(t94[0], live[0])]);
					}
					let t125: R<1> = R([vandq_u32(t80[0], live[0])]);
					if any(&t125) {
						res = R([vbslq_u32(t125[0], x6[0], res[0])]);
						live = R([vbicq_u32(live[0], t125[0])]);
					}
				}
			}
		}
		if any(&live) {
			let t126 = ix_on(live, t0);
			let t127 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t126, 72);
			let t128: R<1>;
			let t129 = bits(&live);
			if t129.count_ones() <= 2 {
				let t130 = core::mem::transmute::<R<2>, [u32; 32]>(t127);
				let t131 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t132 = [0u32; 16];
				let mut t133 = t129;
				while t133 != 0 {
					let j = t133.trailing_zeros() as usize;
					t133 &= t133 - 1;
					let t134: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(72));
					let t135 = i33b384de85712bd4(l, lid0, splat(u32::MAX), ((t130[16 + j] as u64) << 32 | t130[j] as u64) as usize as *const u8, t134, t131[j]);
					t132[j] = t135;
				}
				t128 = core::mem::transmute::<[u32; 16], R<1>>(t132);
			} else {
				t128 = i2ac7179b37d85a71(l, lid0, live, t127, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x13 = t128;
			let t136: R<1> = R([vcneq_u32(x13[0], t7[0])]);
			let t137: R<1> = R([vandq_u32(live[0], t136[0])]);
			if any(&t137) {
				let t138: R<1>;
				let t139 = bits(&t137);
				if t139.count_ones() <= 2 {
					let t140 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
					let mut t141 = [0u32; 16];
					let mut t142 = t139;
					while t142 != 0 {
						let j = t142.trailing_zeros() as usize;
						t142 &= t142 - 1;
						let t143: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(72));
						let t144 = i652e6620f433241a(l, lid0, splat(u32::MAX), t143, t140[j]);
						t141[j] = t144;
					}
					t138 = core::mem::transmute::<[u32; 16], R<1>>(t141);
				} else {
					t138 = ida1a7c9da28caf1e(l, lid0, t137, x0b.wrapping_add(40u64 as usize), x0i, x13);
				}
				x14 = t138;
				let t145: R<1>;
				let t146 = bits(&t137);
				if t146.count_ones() <= 2 {
					let t147 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
					let mut t148 = [0u32; 16];
					let mut t149 = t146;
					while t149 != 0 {
						let j = t149.trailing_zeros() as usize;
						t149 &= t149 - 1;
						let t150: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(72));
						let t151 = i3e0b48153e3edc2e(l, lid0, splat(u32::MAX), t150, t147[j]);
						t148[j] = t151;
					}
					t145 = core::mem::transmute::<[u32; 16], R<1>>(t148);
				} else {
					t145 = i4262a83d4b51ccac(l, lid0, t137, x0b.wrapping_add(40u64 as usize), x0i, x13);
				}
				x15 = t145;
				let t152: R<1> = R([vcgeq_u32(x14[0], x15[0])]);
				let t153: R<1> = R([vandq_u32(t137[0], t152[0])]);
				{
					res = R([vbslq_u32(t153[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t153[0])]);
				}
				let t154: R<1> = R([vandq_u32(t137[0], live[0])]);
				if any(&t154) {
					let t155 = ix_on(t154, t0);
					let t156 = ld_u64(x0b as *const u8, t155, 72);
					let t157: R<2>;
					let t158 = bits(&t154);
					if t158.count_ones() <= 2 {
						let t159 = core::mem::transmute::<R<2>, [u32; 32]>(t156);
						let t160 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
						let mut t161 = [0u32; 32];
						let mut t162 = t158;
						while t162 != 0 {
							let j = t162.trailing_zeros() as usize;
							t162 &= t162 - 1;
							let t163: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(72));
							let t164 = i536039ef5d2c0a47(l, lid0, splat(u32::MAX), ((t159[16 + j] as u64) << 32 | t159[j] as u64) as usize as *const u8, t163, t160[j]);
							let t165: u64 = t164 as usize as u64;
							t161[j] = t165 as u32;
							t161[16 + j] = (t165 >> 32) as u32;
						}
						t157 = core::mem::transmute::<[u32; 32], R<2>>(t161);
					} else {
						t157 = i9acda291c615796e(l, lid0, t154, t156, x0b.wrapping_add(40u64 as usize), x0i, x13);
					}
					x16 = t157;
					let t166 = addrs_w(x16, t154);
					x17 = x14;
					let mut t167 = t154;
					loop {
						let t168: R<1> = R([vcltq_u32(x17[0], x15[0])]);
						t167 = R([vandq_u32(t167[0], t168[0])]);
						if !any(&t167) { break; }
						let mut t169 = Z1;
						let t170 = i2079fc074664b72b(l, lid0, t167, x0b, x0i, x1, x16, x17);
						let t171: R<1> = R([vmvnq_u32(t170[0])]);
						let t172: R<1> = R([vandq_u32(t167[0], t171[0])]);
						if any(&t172) {
							t169 = R([vorrq_u32(t169[0], t172[0])]);
						}
						let t173: R<1> = R([vbicq_u32(vandq_u32(t167[0], live[0]), t169[0])]);
						if any(&t173) {
							let t174: R<1>;
							let t175 = bits(&t173);
							if t175.count_ones() <= 2 {
								let t176 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
								let t177 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
								let mut t178 = [0u32; 16];
								let mut t179 = t175;
								while t179 != 0 {
									let j = t179.trailing_zeros() as usize;
									t179 &= t179 - 1;
									let t180 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t176[16 + j] as u64) << 32 | t176[j] as u64) as usize as *const u8, t177[j]);
									t178[j] = t180 as u32;
								}
								t174 = core::mem::transmute::<[u32; 16], R<1>>(t178);
							} else {
								t174 = i1c16358baa90b734(l, lid0, t173, x16, x17);
							}
							let t181: R<1>;
							let t182 = bits(&t173);
							if t182.count_ones() <= 2 {
								let t183 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
								let t184 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
								let t185 = core::mem::transmute::<R<1>, [u32; 16]>(t174);
								let t186 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
								let t187 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
								let t188 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
								let mut t189 = [0u32; 16];
								let mut t190 = t182;
								while t190 != 0 {
									let j = t190.trailing_zeros() as usize;
									t190 &= t190 - 1;
									let t191 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(72)), t183[j], t184[j], t185[j] as i32, ((t186[16 + j] as u64) << 32 | t186[j] as u64) as usize as *const u8, t187[j], t188[j]);
									t189[j] = t191;
								}
								t181 = core::mem::transmute::<[u32; 16], R<1>>(t189);
							} else {
								t181 = ic24a8a17cbe4c0e3(l, lid0, t173, x0b, x0i, x1, x17, t174, x3, x4, x6);
							}
							x6 = R([vbslq_u32(t173[0], t181[0], x6[0])]);
							if x2 {
								res = R([vbslq_u32(t173[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t173[0])]);
							}
						}
						let t192: R<1> = R([vandq_u32(t167[0], live[0])]);
						let t193 = x17;
						x17 = R([vsubq_u32(x17[0], t192[0])]);
						t167 = R([vandq_u32(t167[0], live[0])]);
					}
					let t194: R<1> = R([vandq_u32(t154[0], live[0])]);
					if any(&t194) {
						res = R([vbslq_u32(t194[0], x6[0], res[0])]);
						live = R([vbicq_u32(live[0], t194[0])]);
					}
				}
			}
			if any(&live) {
				let t195 = ix_on(live, t0);
				let t196 = ld_u32(x0b.wrapping_add(40u64 as usize).wrapping_add(24u64 as usize) as *const u8, t195, 72);
				let t197: R<1> = R([vcgeq_u32(t196[0], t19[0])]);
				let t198: R<1> = R([vandq_u32(live[0], t197[0])]);
				{
					res = R([vbslq_u32(t198[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t198[0])]);
				}
				if any(&live) {
					let t199 = ix_on(live, t0);
					let t200 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t199, 72);
					let t201: R<1>;
					let t202 = bits(&live);
					if t202.count_ones() <= 2 {
						let t203 = core::mem::transmute::<R<2>, [u32; 32]>(t200);
						let t204 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t205 = [0u32; 16];
						let mut t206 = t202;
						while t206 != 0 {
							let j = t206.trailing_zeros() as usize;
							t206 &= t206 - 1;
							let t207 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t203[16 + j] as u64) << 32 | t203[j] as u64) as usize as *const u8, t204[j], 2u32);
							t205[j] = t207;
						}
						t201 = core::mem::transmute::<[u32; 16], R<1>>(t205);
					} else {
						t201 = i5fc9e3d704c246fd(l, lid0, live, t200, x5, 2u32);
					}
					x18 = R([vbslq_u32(live[0], t201[0], x18[0])]);
					let t208 = ix_on(live, t0);
					let t209 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t208, 72);
					let t210: R<1>;
					let t211 = bits(&live);
					if t211.count_ones() <= 2 {
						let t212 = core::mem::transmute::<R<2>, [u32; 32]>(t209);
						let t213 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t214 = [0u32; 16];
						let mut t215 = t211;
						while t215 != 0 {
							let j = t215.trailing_zeros() as usize;
							t215 &= t215 - 1;
							let t216 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t212[16 + j] as u64) << 32 | t212[j] as u64) as usize as *const u8, t213[j], 3u32);
							t214[j] = t216;
						}
						t210 = core::mem::transmute::<[u32; 16], R<1>>(t214);
					} else {
						t210 = i5fc9e3d704c246fd(l, lid0, live, t209, x5, 3u32);
					}
					x19 = t210;
					let t217 = ix_on(live, t0);
					let t218 = ld_u64(x0b as *const u8, t217, 72);
					let t219: R<1>;
					let t220 = bits(&live);
					if t220.count_ones() <= 2 {
						let t221 = core::mem::transmute::<R<2>, [u32; 32]>(t218);
						let t222 = core::mem::transmute::<R<1>, [u32; 16]>(x18);
						let mut t223 = [0u32; 16];
						let mut t224 = t220;
						while t224 != 0 {
							let j = t224.trailing_zeros() as usize;
							t224 &= t224 - 1;
							let t225 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t221[16 + j] as u64) << 32 | t221[j] as u64) as usize as *const u8, t222[j]);
							t223[j] = vgetq_lane_u32::<0>(t225[0]);
						}
						t219 = core::mem::transmute::<[u32; 16], R<1>>(t223);
					} else {
						t219 = i1076c85d08a18ff8(l, lid0, live, t218, x18);
					}
					x20 = t219;
					let t226 = ix_on(live, t0);
					let t227 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t226, 72);
					let t228: R<1>;
					let t229 = bits(&live);
					if t229.count_ones() <= 2 {
						let t230 = core::mem::transmute::<R<2>, [u32; 32]>(t227);
						let t231 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let mut t232 = [0u32; 16];
						let mut t233 = t229;
						while t233 != 0 {
							let j = t233.trailing_zeros() as usize;
							t233 &= t233 - 1;
							let t234 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t230[16 + j] as u64) << 32 | t230[j] as u64) as usize as *const u8, t231[j]);
							t232[j] = if t234 { u32::MAX } else { 0 };
						}
						t228 = core::mem::transmute::<[u32; 16], R<1>>(t232);
					} else {
						t228 = i9b718872bf565273(l, lid0, live, t227, x1);
					}
					let mut t235 = Z1;
					let t236: R<1> = R([vandq_u32(live[0], t228[0])]);
					let t237: R<1> = R([vbicq_u32(live[0], t228[0])]);
					{
						let t238 = splat((-1i32) as u32);
						t235 = R([vbslq_u32(t236[0], t238[0], t235[0])]);
					}
					{
						let t239 = splat(1i32 as u32);
						t235 = R([vbslq_u32(t237[0], t239[0], t235[0])]);
					}
					x21 = t235;
					let t240: R<1> = R([vceqq_u32(x19[0], t7[0])]);
					let t241: R<1> = R([vandq_u32(live[0], t240[0])]);
					if any(&t241) {
						let t242: R<1> = R([vceqq_u32(x18[0], t7[0])]);
						let t243: R<1> = R([vandq_u32(t241[0], t242[0])]);
						{
							res = R([vbslq_u32(t243[0], t6[0], res[0])]);
							live = R([vbicq_u32(live[0], t243[0])]);
						}
						let t244: R<1> = R([vandq_u32(t241[0], live[0])]);
						if any(&t244) {
							let t245 = ix_on(t244, t0);
							let t246 = ld_u64(x0b as *const u8, t245, 72);
							let t247 = i3eb5ce835ddec95b(l, lid0, t244, t246, x18);
							x23 = i5605a1ae00724536(l, lid0, t244, t247.as_ptr() as *const u8, 0u32);
							let mut t248 = t244;
							loop {
								let t249: R<1> = R([vcneq_u32(x23[0], t7[0])]);
								t248 = R([vandq_u32(t248[0], t249[0])]);
								if !any(&t248) { break; }
								let mut t250 = Z1;
								let t251 = i340dcc0c154dc371(l, lid0, t248, x0b, x0i, x1, x5, x18, x23);
								let t252: R<1> = R([vmvnq_u32(t251[0])]);
								let t253: R<1> = R([vbicq_u32(t248[0], t252[0])]);
								let mut t254: R<1> = t252;
								if any(&t253) {
									let t255 = i3f0df6f4723f22f3(l, lid0, t253, x0b, x0i, x1, x5, x23, -1i32);
									let t256: R<1> = R([vmvnq_u32(t255[0])]);
									t254 = R([vbslq_u32(t253[0], t256[0], t254[0])]);
								}
								let t257: R<1> = R([vandq_u32(t248[0], t254[0])]);
								if any(&t257) {
									t250 = R([vorrq_u32(t250[0], t257[0])]);
								}
								let t258: R<1> = R([vbicq_u32(vandq_u32(t248[0], live[0]), t250[0])]);
								if any(&t258) {
									let t259: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x21[0])))]);
									let t260: R<1>;
									let t261 = bits(&t258);
									if t261.count_ones() <= 2 {
										let t262 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
										let t263 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
										let t264 = core::mem::transmute::<R<1>, [u32; 16]>(t259);
										let t265 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
										let t266 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t267 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
										let mut t268 = [0u32; 16];
										let mut t269 = t261;
										while t269 != 0 {
											let j = t269.trailing_zeros() as usize;
											t269 &= t269 - 1;
											let t270 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(72)), t262[j], t263[j], t264[j] as i32, ((t265[16 + j] as u64) << 32 | t265[j] as u64) as usize as *const u8, t266[j], t267[j]);
											t268[j] = t270;
										}
										t260 = core::mem::transmute::<[u32; 16], R<1>>(t268);
									} else {
										t260 = ic24a8a17cbe4c0e3(l, lid0, t258, x0b, x0i, x1, x23, t259, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t258[0], t260[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t258[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t258[0])]);
									}
								}
								let t271: R<1> = R([vandq_u32(t248[0], live[0])]);
								let t272 = i5605a1ae00724536(l, lid0, t271, t247.as_ptr() as *const u8, 0u32);
								x23 = R([vbslq_u32(t271[0], t272[0], x23[0])]);
								t248 = R([vandq_u32(t248[0], live[0])]);
							}
							let t273: R<1> = R([vandq_u32(t244[0], live[0])]);
							if any(&t273) {
								res = R([vbslq_u32(t273[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t273[0])]);
							}
						}
					}
					if any(&live) {
						x24 = R([vbslq_u32(live[0], x20[0], x24[0])]);
						let t274 = ix_on(live, t0);
						let t275 = ld_u64(x0b as *const u8, t274, 72);
						let t276: R<1>;
						let t277 = bits(&live);
						if t277.count_ones() <= 2 {
							let t278 = core::mem::transmute::<R<2>, [u32; 32]>(t275);
							let t279 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
							let mut t280 = [0u32; 16];
							let mut t281 = t277;
							while t281 != 0 {
								let j = t281.trailing_zeros() as usize;
								t281 &= t281 - 1;
								let t282 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t278[16 + j] as u64) << 32 | t278[j] as u64) as usize as *const u8, t279[j]);
								t280[j] = vgetq_lane_u32::<0>(t282[0]);
							}
							t276 = core::mem::transmute::<[u32; 16], R<1>>(t280);
						} else {
							t276 = i1076c85d08a18ff8(l, lid0, live, t275, x19);
						}
						x25 = R([vbslq_u32(live[0], t276[0], x25[0])]);
						let mut t283 = live;
						loop {
							let t284: R<1> = R([vcltq_u32(x24[0], x25[0])]);
							t283 = R([vandq_u32(t283[0], t284[0])]);
							if !any(&t283) { break; }
							let mut t285 = Z1;
							let t286 = ix_on(t283, t0);
							let t287 = ld_u64(x0b as *const u8, t286, 72);
							let t288 = i7bc7563cee853aa9(l, lid0, t283, t287, x19, x24);
							let t289: R<1> = R([vmvnq_u32(t288[0])]);
							let t290: R<1> = R([vbicq_u32(t283[0], t289[0])]);
							let mut t291: R<1> = t289;
							if any(&t290) {
								let t292 = i340dcc0c154dc371(l, lid0, t290, x0b, x0i, x1, x5, x19, x24);
								let t293: R<1> = R([vmvnq_u32(t292[0])]);
								t291 = R([vbslq_u32(t290[0], t293[0], t291[0])]);
							}
							let t294: R<1> = R([vbicq_u32(t283[0], t291[0])]);
							let mut t295: R<1> = t291;
							if any(&t294) {
								let t296 = i3f0df6f4723f22f3(l, lid0, t294, x0b, x0i, x1, x5, x24, 1i32);
								let t297: R<1> = R([vmvnq_u32(t296[0])]);
								t295 = R([vbslq_u32(t294[0], t297[0], t295[0])]);
							}
							let t298: R<1> = R([vandq_u32(t283[0], t295[0])]);
							if any(&t298) {
								t285 = R([vorrq_u32(t285[0], t298[0])]);
							}
							let t299: R<1> = R([vbicq_u32(vandq_u32(t283[0], live[0]), t285[0])]);
							if any(&t299) {
								let t300: R<1>;
								let t301 = bits(&t299);
								if t301.count_ones() <= 2 {
									let t302 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
									let t303 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
									let t304 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
									let t305 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
									let t306 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t307 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
									let mut t308 = [0u32; 16];
									let mut t309 = t301;
									while t309 != 0 {
										let j = t309.trailing_zeros() as usize;
										t309 &= t309 - 1;
										let t310 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(72)), t302[j], t303[j], t304[j] as i32, ((t305[16 + j] as u64) << 32 | t305[j] as u64) as usize as *const u8, t306[j], t307[j]);
										t308[j] = t310;
									}
									t300 = core::mem::transmute::<[u32; 16], R<1>>(t308);
								} else {
									t300 = ic24a8a17cbe4c0e3(l, lid0, t299, x0b, x0i, x1, x24, x21, x3, x4, x6);
								}
								x6 = R([vbslq_u32(t299[0], t300[0], x6[0])]);
								if x2 {
									res = R([vbslq_u32(t299[0], x6[0], res[0])]);
									live = R([vbicq_u32(live[0], t299[0])]);
								}
							}
							let t311: R<1> = R([vandq_u32(t283[0], live[0])]);
							let t312 = x24;
							x24 = R([vsubq_u32(x24[0], t311[0])]);
							t283 = R([vandq_u32(t283[0], live[0])]);
						}
						if any(&live) {
							let t313: R<1> = R([vceqq_u32(x18[0], t7[0])]);
							let t314: R<1> = R([vandq_u32(live[0], t313[0])]);
							{
								res = R([vbslq_u32(t314[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t314[0])]);
							}
							if any(&live) {
								x26 = R([vbslq_u32(live[0], x19[0], x26[0])]);
								let mut t315 = live;
								loop {
									let t316: R<1> = R([vcneq_u32(x26[0], t7[0])]);
									let t317: R<1> = R([vcneq_u32(x26[0], x18[0])]);
									let t318: R<1> = R([vandq_u32(t316[0], t317[0])]);
									t315 = R([vandq_u32(t315[0], t318[0])]);
									if !any(&t315) { break; }
									let t319 = ix_on(t315, t0);
									let t320 = ld_u64(x0b as *const u8, t319, 72);
									let t321 = i134db8613b1ab0de(l, lid0, t315, t320, x26);
									let t322 = iota(0u32);
									let t323 = ix_on(t315, t322);
									let t324 = ld_u32((t321.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t323, 80);
									x26 = R([vbslq_u32(t315[0], t324[0], x26[0])]);
								}
								let t325: R<1> = R([vceqq_u32(x26[0], x18[0])]);
								let t326: R<1> = R([vandq_u32(live[0], t325[0])]);
								if any(&t326) {
									x26 = x19;
									let mut t327 = t326;
									loop {
										let t328: R<1> = R([vcneq_u32(x26[0], x18[0])]);
										t327 = R([vandq_u32(t327[0], t328[0])]);
										if !any(&t327) { break; }
										let mut t329 = Z1;
										let t330 = ix_on(t327, t0);
										let t331 = ld_u64(x0b as *const u8, t330, 72);
										let t332 = i134db8613b1ab0de(l, lid0, t327, t331, x26);
										x28 = 0u32;
										let t333: R<1>;
										let t334 = bits(&t327);
										if t334.count_ones() <= 2 {
											let mut t335 = [0u32; 16];
											let mut t336 = t334;
											while t336 != 0 {
												let j = t336.trailing_zeros() as usize;
												t336 &= t336 - 1;
												let t337: *const u8 = ((t332.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t338 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t337);
												t335[j] = t338;
											}
											t333 = core::mem::transmute::<[u32; 16], R<1>>(t335);
										} else {
											t333 = i042de1e4b481dca5(l, lid0, t327, t332.as_ptr() as *const u8, 0u32);
										}
										x29 = t333;
										let mut t339 = t327;
										loop {
											let t340 = splat(x28);
											let t341: R<1> = R([vcltq_u32(t340[0], x29[0])]);
											t339 = R([vandq_u32(t339[0], t341[0])]);
											if !any(&t339) { break; }
											let mut t342 = Z1;
											let t343 = ix_on(t339, t0);
											let t344 = ld_u64(x0b as *const u8, t343, 72);
											let t345 = splat(x28);
											x30 = i153c5dcbe3832841(l, lid0, t339, t344, t332.as_ptr() as *const u8, 0u32, t345);
											let t346: R<1> = R([vceqq_u32(x30[0], t7[0])]);
											let t347: R<1> = R([vcgeq_u32(x30[0], x20[0])]);
											let t348: R<1> = R([vorrq_u32(t346[0], t347[0])]);
											let t349: R<1> = R([vbicq_u32(t339[0], t348[0])]);
											let mut t350: R<1> = t348;
											if any(&t349) {
												let t351 = ix_on(t349, t0);
												let t352 = ld_u64(x0b as *const u8, t351, 72);
												let t353 = iota(0u32);
												let t354 = ix_on(t349, t353);
												let t355 = ld_u32((t332.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t354, 80);
												let t356 = i7bc7563cee853aa9(l, lid0, t349, t352, t355, x30);
												let t357: R<1> = R([vmvnq_u32(t356[0])]);
												t350 = R([vbslq_u32(t349[0], t357[0], t350[0])]);
											}
											let t358: R<1> = R([vbicq_u32(t339[0], t350[0])]);
											let mut t359: R<1> = t350;
											if any(&t358) {
												let t360 = i340dcc0c154dc371(l, lid0, t358, x0b, x0i, x1, x5, x18, x30);
												let t361: R<1> = R([vmvnq_u32(t360[0])]);
												t359 = R([vbslq_u32(t358[0], t361[0], t359[0])]);
											}
											let t362: R<1> = R([vbicq_u32(t339[0], t359[0])]);
											let mut t363: R<1> = t359;
											if any(&t362) {
												let t364 = i3f0df6f4723f22f3(l, lid0, t362, x0b, x0i, x1, x5, x30, -1i32);
												let t365: R<1> = R([vmvnq_u32(t364[0])]);
												t363 = R([vbslq_u32(t362[0], t365[0], t363[0])]);
											}
											let t366: R<1> = R([vandq_u32(t339[0], t363[0])]);
											if any(&t366) {
												t342 = R([vorrq_u32(t342[0], t366[0])]);
											}
											let t367: R<1> = R([vbicq_u32(vandq_u32(t339[0], live[0]), t342[0])]);
											if any(&t367) {
												let t368: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x21[0])))]);
												let t369: R<1>;
												let t370 = bits(&t367);
												if t370.count_ones() <= 2 {
													let t371 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
													let t372 = core::mem::transmute::<R<1>, [u32; 16]>(x30);
													let t373 = core::mem::transmute::<R<1>, [u32; 16]>(t368);
													let t374 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
													let t375 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
													let t376 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
													let mut t377 = [0u32; 16];
													let mut t378 = t370;
													while t378 != 0 {
														let j = t378.trailing_zeros() as usize;
														t378 &= t378 - 1;
														let t379 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(72)), t371[j], t372[j], t373[j] as i32, ((t374[16 + j] as u64) << 32 | t374[j] as u64) as usize as *const u8, t375[j], t376[j]);
														t377[j] = t379;
													}
													t369 = core::mem::transmute::<[u32; 16], R<1>>(t377);
												} else {
													t369 = ic24a8a17cbe4c0e3(l, lid0, t367, x0b, x0i, x1, x30, t368, x3, x4, x6);
												}
												x6 = R([vbslq_u32(t367[0], t369[0], x6[0])]);
												if x2 {
													res = R([vbslq_u32(t367[0], x6[0], res[0])]);
													live = R([vbicq_u32(live[0], t367[0])]);
												}
											}
											let t380: R<1> = R([vandq_u32(t339[0], live[0])]);
											let t381 = x28;
											x28 = x28.wrapping_add(1u32);
											t339 = R([vandq_u32(t339[0], live[0])]);
										}
										let t382: R<1> = R([vbicq_u32(vandq_u32(t327[0], live[0]), t329[0])]);
										if any(&t382) {
											let t383 = iota(0u32);
											let t384 = ix_on(t382, t383);
											let t385 = ld_u32((t332.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t384, 80);
											x26 = R([vbslq_u32(t382[0], t385[0], x26[0])]);
										}
										let t386: R<1> = R([vandq_u32(t327[0], live[0])]);
										t327 = R([vandq_u32(t327[0], live[0])]);
									}
									let t387: R<1> = R([vandq_u32(t326[0], live[0])]);
									if any(&t387) {
										res = R([vbslq_u32(t387[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t387[0])]);
									}
								}
								if any(&live) {
									x31 = 0u32;
									let mut t388 = live;
									loop {
										let t389 = splat(x31);
										let t390: R<1> = R([vcltq_u32(t389[0], x20[0])]);
										t388 = R([vandq_u32(t388[0], t390[0])]);
										if !any(&t388) { break; }
										let mut t391 = Z1;
										let t392 = ix_on(t388, t0);
										let t393 = ld_u64(x0b as *const u8, t392, 72);
										let t394 = splat(x31);
										let t395 = i7bc7563cee853aa9(l, lid0, t388, t393, x18, t394);
										let t396: R<1> = R([vmvnq_u32(t395[0])]);
										let t397: R<1> = R([vbicq_u32(t388[0], t396[0])]);
										let mut t398: R<1> = t396;
										if any(&t397) {
											let t399 = ix_on(t397, t0);
											let t400 = ld_u64(x0b as *const u8, t399, 72);
											let t401 = splat(x31);
											let t402 = i7bc7563cee853aa9(l, lid0, t397, t400, x19, t401);
											t398 = R([vbslq_u32(t397[0], t402[0], t398[0])]);
										}
										let t403: R<1> = R([vbicq_u32(t388[0], t398[0])]);
										let mut t404: R<1> = t398;
										if any(&t403) {
											let t405 = splat(x31);
											let t406 = i340dcc0c154dc371(l, lid0, t403, x0b, x0i, x1, x5, x18, t405);
											let t407: R<1> = R([vmvnq_u32(t406[0])]);
											t404 = R([vbslq_u32(t403[0], t407[0], t404[0])]);
										}
										let t408: R<1> = R([vbicq_u32(t388[0], t404[0])]);
										let mut t409: R<1> = t404;
										if any(&t408) {
											let t410 = splat(x31);
											let t411 = i3f0df6f4723f22f3(l, lid0, t408, x0b, x0i, x1, x5, t410, -1i32);
											let t412: R<1> = R([vmvnq_u32(t411[0])]);
											t409 = R([vbslq_u32(t408[0], t412[0], t409[0])]);
										}
										let t413: R<1> = R([vandq_u32(t388[0], t409[0])]);
										if any(&t413) {
											t391 = R([vorrq_u32(t391[0], t413[0])]);
										}
										let t414: R<1> = R([vbicq_u32(vandq_u32(t388[0], live[0]), t391[0])]);
										if any(&t414) {
											let t415: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x21[0])))]);
											let t416: R<1>;
											let t417 = bits(&t414);
											if t417.count_ones() <= 2 {
												let t418 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
												let t419 = core::mem::transmute::<R<1>, [u32; 16]>(t415);
												let t420 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
												let t421 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
												let t422 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
												let mut t423 = [0u32; 16];
												let mut t424 = t417;
												while t424 != 0 {
													let j = t424.trailing_zeros() as usize;
													t424 &= t424 - 1;
													let t425 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(72)), t418[j], x31, t419[j] as i32, ((t420[16 + j] as u64) << 32 | t420[j] as u64) as usize as *const u8, t421[j], t422[j]);
													t423[j] = t425;
												}
												t416 = core::mem::transmute::<[u32; 16], R<1>>(t423);
											} else {
												let t426 = splat(x31);
												t416 = ic24a8a17cbe4c0e3(l, lid0, t414, x0b, x0i, x1, t426, t415, x3, x4, x6);
											}
											x6 = R([vbslq_u32(t414[0], t416[0], x6[0])]);
											if x2 {
												res = R([vbslq_u32(t414[0], x6[0], res[0])]);
												live = R([vbicq_u32(live[0], t414[0])]);
											}
										}
										let t427: R<1> = R([vandq_u32(t388[0], live[0])]);
										let t428 = x31;
										x31 = x31.wrapping_add(1u32);
										t388 = R([vandq_u32(t388[0], live[0])]);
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

/// `rr_counted`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84ba200539be6069(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ic43cbe625864fe42(l, lid0, live, x0, x1);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4: R<1>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t8 = [0u32; 16];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ic53750207a546cbd(l, lid0, splat(u32::MAX), ((t6[16 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, t7[j]);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
			}
			t4 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			t4 = i8617aed69e46bb67(l, lid0, t2, x0, x1);
		}
		let t11 = splat(51u32);
		let t12: R<1> = R([vcltq_u32(t4[0], t11[0])]);
		t3 = R([vbslq_u32(t2[0], t12[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `ukl_tg_min`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84c8f47fe652d41b(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, x2: u32, arg8: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x8 = Z1;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = x1 & 15u32;
	x5 = x1 >> 4;
	x6 = x2.checked_div(16u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		res = i6cee8e04eda75782(l, lid0, live, x0);
		return res;
	}
	x7 = i6cee8e04eda75782(l, lid0, live, x0);
	let t0 = iota(x4);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		if any(&t3) { (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x7); }
	}
	i20df2760bcb5ce2d(l, lid0, live);
	x8 = splat(4294967295u32);
	x9 = x4;
	let mut t4 = live;
	loop {
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let mut t6 = t5;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
				let mut x8_j: u32 = t7[j];
				let mut x9_j: u32 = x9.wrapping_add(j as u32);
				loop {
					if !(x9_j < x6) { break; }
					let t8: u32;
					if (((arg8.wrapping_add((((x9_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) < (x8_j)) {
						t8 = (arg8.wrapping_add((x9_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
					} else {
						t8 = x8_j;
					}
					x8_j = t8;
					x9_j = x9_j.wrapping_add(16u32);
				}
				let mut t9 = words1(x8);
				t9[j] = x8_j as u32;
				x8 = regs1(t9);
			}
			break;
		}
		let t10 = iota(x9);
		let t11 = splat(x6);
		let t12: R<1> = R([vcltq_u32(t10[0], t11[0])]);
		t4 = R([vandq_u32(t4[0], t12[0])]);
		if !any(&t4) { break; }
		let mut t13: R<1>;
		if all(&t4) {
			let t14 = (arg8 as *const u32).add(x9 as usize);
			t13 = R([vld1q_u32(t14.add(0))]);
		} else {
			let t15 = ix_on(t4, t10);
			let t16 = arg8 as *const u32;
			let mut t17 = Z1;
			let t18 = words1(t15);
			t17 = ldj_u32(|j| t16.add(t18[j] as usize) as *const u8);
			t13 = t17;
		}
		let t19: R<1> = R([vcltq_u32(t13[0], x8[0])]);
		let mut t20 = Z1;
		let t21: R<1> = R([vandq_u32(t4[0], t19[0])]);
		let t22: R<1> = R([vbicq_u32(t4[0], t19[0])]);
		if any(&t21) {
			let mut t23: R<1>;
			if all(&t21) {
				let t24 = (arg8 as *const u32).add(x9 as usize);
				t23 = R([vld1q_u32(t24.add(0))]);
			} else {
				let t25 = ix_on(t21, t10);
				let t26 = arg8 as *const u32;
				let mut t27 = Z1;
				let t28 = words1(t25);
				t27 = ldj_u32(|j| t26.add(t28[j] as usize) as *const u8);
				t23 = t27;
			}
			t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
		}
		{
			t20 = R([vbslq_u32(t22[0], x8[0], t20[0])]);
		}
		x8 = R([vbslq_u32(t4[0], t20[0], x8[0])]);
		let t29: R<1> = R([vandq_u32(t4[0], live[0])]);
		x9 = x9.wrapping_add(16u32);
	}
	x10 = i6cee8e04eda75782(l, lid0, live, x8);
	i20df2760bcb5ce2d(l, lid0, live);
	res = x10;
	return res;
}

/// `wave_seed_seed_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84d5db911d9b24a2(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i8968a910b5df57ab(l, lid0, live, t0, t1, t2, (x2.wrapping_add(8usize) as *const u32).read_unaligned());
	return res;
}

/// `runs_diff`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84f4132c5a021e4d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) {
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
	ie81b0fde03ec4810(l, lid0, live, x0, x1, x2);
}

/// `sw_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8529fe52b165be2c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> [u8; 104] {
    let a0: u32 = (x1.wrapping_add(36usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x1.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x3 = [0u8; 104];
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x4_0: u32 = 0;
	let mut x4_8: u32 = 0;
	let mut x4_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 104] = [0u8; 104];
	if !any(&live) { return res; }
	((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x0);
	let t0 = i7e18a80d14e51ea7(l, lid0, live, x1);
	x4_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x4_8 = (t0.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
	x4_12 = (t0.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x5 = a0;
	x6 = x4_0.wrapping_add(x4_8).wrapping_mul(x2);
	let t1 = i90a502af94061c4f(l, lid0, live, 320u32);
	x7 = t1.wrapping_add(4194304u32);
	x8 = x5.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut u32).write_unaligned(x7);
	x7 = i90a502af94061c4f(l, lid0, live, x7.wrapping_add(8u32.wrapping_mul(x5)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(12usize) as *mut u32).write_unaligned(x7);
	x7 = i90a502af94061c4f(l, lid0, live, x7.wrapping_add(8u32.wrapping_mul(x8.wrapping_add(1u32))));
	((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut u32).write_unaligned(x7);
	let t2 = iff5b739eb61316d8(l, lid0, live, x5);
	x7 = i90a502af94061c4f(l, lid0, live, x7.wrapping_add(16u32.wrapping_mul(t2)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(20usize) as *mut u32).write_unaligned(x7);
	x7 = i90a502af94061c4f(l, lid0, live, x7.wrapping_add(8u32.wrapping_mul(x6)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut u32).write_unaligned(x7);
	x7 = i90a502af94061c4f(l, lid0, live, x7.wrapping_add(4u32.wrapping_mul(x6)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(28usize) as *mut u32).write_unaligned(x7);
	x7 = i90a502af94061c4f(l, lid0, live, x7.wrapping_add(4u32.wrapping_mul(x6)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut u32).write_unaligned(x2);
	let t3 = icc6aaa53443cdadb(l, lid0, live, x1);
	((x3.as_mut_ptr() as *const u8).wrapping_add(68usize) as *mut u32).write_unaligned(t3);
	((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u32).write_unaligned((a1.wrapping_add(12usize) as *const u32).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(76usize) as *mut u32).write_unaligned(x4_12);
	((x3.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(x4_8);
	((x3.as_mut_ptr() as *const u8).wrapping_add(84usize) as *mut u32).write_unaligned(x4_0);
	((x3.as_mut_ptr() as *const u8).wrapping_add(88usize) as *mut u32).write_unaligned(x2.wrapping_add(128u32).wrapping_sub(1u32).checked_div(128u32).unwrap_or(0));
	((x3.as_mut_ptr() as *const u8).wrapping_add(92usize) as *mut u32).write_unaligned(x2.wrapping_add(128u32).checked_div(128u32).unwrap_or(0));
	let t4: u32;
	if ((((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u32).read_unaligned()) == (2u32)) {
		t4 = x2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
	} else {
		t4 = 1u32;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut u32).write_unaligned(t4);
	let t5: u32;
	if ((((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u32).read_unaligned()) == (0u32)) {
		t5 = 0u32;
	} else {
		t5 = ((x3.as_mut_ptr() as *const u8).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add(2u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned()));
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(100usize) as *mut u32).write_unaligned(t5);
	let t6: u32;
	if ((((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u32).read_unaligned()) == (2u32)) {
		t6 = 2u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(68usize) as *const u32).read_unaligned()).wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(96usize) as *const u32).read_unaligned());
	} else {
		t6 = 4u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(68usize) as *const u32).read_unaligned()).wrapping_add(6u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(76usize) as *const u32).read_unaligned()));
	}
	x9 = t6;
	((x3.as_mut_ptr() as *const u8).wrapping_add(36usize) as *mut u32).write_unaligned(x7);
	let t7: u32 = x7.wrapping_add(384u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned()).wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(88usize) as *const u32).read_unaligned()));
	x7 = i90a502af94061c4f(l, lid0, live, t7);
	((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(x7);
	let t8: u32 = x7.wrapping_add(768u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned()).wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(96usize) as *const u32).read_unaligned()));
	x7 = i90a502af94061c4f(l, lid0, live, t8);
	((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(x7);
	let t9: u32 = x7.wrapping_add(128u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(76usize) as *const u32).read_unaligned()).wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(92usize) as *const u32).read_unaligned()));
	x7 = i90a502af94061c4f(l, lid0, live, t9);
	((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(x7);
	let t10: u32 = x7.wrapping_add(256u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(76usize) as *const u32).read_unaligned()));
	x7 = i90a502af94061c4f(l, lid0, live, t10);
	((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(x7);
	let t11: u32 = x7.wrapping_add(4u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_mul(x2.wrapping_add(1u32)));
	x7 = i90a502af94061c4f(l, lid0, live, t11);
	((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(x7);
	let t12: u32 = x7.wrapping_add(8u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_mul(x2));
	x7 = i90a502af94061c4f(l, lid0, live, t12);
	((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(x7);
	x7 = i90a502af94061c4f(l, lid0, live, x7.wrapping_add(64u32).wrapping_add(32u32.wrapping_mul(x9)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut u32).write_unaligned(x7);
	res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 104]).read_unaligned();
	return res;
}

/// `merge_ranks_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8586bea2a01dec87(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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

/// `room_of_room_of_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85c291d689c0386b(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_f16_end_of`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85fc557365553277(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = if231fbe045eed7da(l, lid0, live, x0, x1, x2);
	let t1 = splat64(x0 as usize as u64);
	let t2 = splat64(x1 as usize as u64);
	let t3 = splat(x2);
	res = iee3a3e14b9716773(l, lid0, live, t1, t2, t3, t0);
	return res;
}

/// `delta_touch`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86173b322fc9a2a3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = splat(x1);
		let t3 = id4b06221d51aeabb(l, lid0, t1, x0, t2);
	}
}

/// `rr_kind`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8617aed69e46bb67(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i3634710536d86c54(l, lid0, live, x0, x1);
	let t1 = splat(65535u32);
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `clif_rel_group_row`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `rel_put`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86775277cdb3258d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: u32, x4: R<2>) {
	let mut live = k;
	let t0 = splat(40u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2 = ic099ede73981c644(l, lid0, live, x0, t1, x2, x3, x4);
}

/// `delta_sort_from`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `state_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86a88a7025391838(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = i322688e35896253d(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4 = i134db8613b1ab0de(l, lid0, t2, x0, x3);
		let t5 = i7f1d3f308074c023(l, lid0, t2, x0, x1, x3, t4.as_ptr() as *const u8, 0u32, x2);
		t3 = R([vbslq_u32(t2[0], t5[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `delta_key_slot`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87318ad3e22927be(l: &Launch, lid0: u32, k: R<1>, x0: i64, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ((x0 as u64).wrapping_mul(11400714819323198485u64).wrapping_shr(32u64 as u32) as u32) & x1;
	return res;
}

/// `runs_claim`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87f0f5f340af84f9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut x2: u32 = 0;
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x3 = i43c26d38fba320c6(l, lid0, live, x0.wrapping_add(336usize), x1);
	let t0 = splat(x1);
	let t1: R<1> = R([vaddq_u32(x3[0], t0[0])]);
	let t2 = splat(x2);
	let t3: R<1> = R([vcgtq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = splat(x1);
		let t6: R<1> = R([vaddq_u32(x3[0], t5[0])]);
		let t7 = splat(x2);
		let t8: R<1> = R([vcgtq_u32(x3[0], t7[0])]);
		let mut t9 = Z1;
		let t10: R<1> = R([vandq_u32(t4[0], t8[0])]);
		let t11: R<1> = R([vbicq_u32(t4[0], t8[0])]);
		{
			t9 = R([vbslq_u32(t10[0], x3[0], t9[0])]);
		}
		{
			let t12 = splat(x2);
			t9 = R([vbslq_u32(t11[0], t12[0], t9[0])]);
		}
		let t13: R<1> = R([vsubq_u32(t6[0], t9[0])]);
		let t14 = splat64(x0.wrapping_add(340usize) as usize as u64);
		let t15 = i0ea53484ad1218db(l, lid0, t4, t14, t13);
		let t16 = splat(4294967295u32);
		res = R([vbslq_u32(t4[0], t16[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x3[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `probe_open`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87f943e6039177d4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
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
	(x0.wrapping_add(140usize) as *mut u32).write_unaligned(x1);
	(x0.wrapping_add(144usize) as *mut u32).write_unaligned((t0.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned());
	(x0.wrapping_add(156usize) as *mut u32).write_unaligned((t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	(x0.wrapping_add(160usize) as *mut u32).write_unaligned((t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned());
	(x0.wrapping_add(148usize) as *mut u32).write_unaligned(2u32);
	let mut t1: bool = (t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned() == (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned();
	if !t1 {
		t1 = (x0.wrapping_add(132usize) as *const u32).read_unaligned() == 0u32;
	}
	if t1 {
		return;
	}
	if (t0.as_ptr().wrapping_add(64usize) as *const bool).read_unaligned() {
		let t2 = ia5c16cbc3ac1a6ed(l, lid0, live, x0, 0u32);
		let t3: u64;
		if ((t2) < (16u32)) {
			let t4 = ia5c16cbc3ac1a6ed(l, lid0, live, x0, 0u32);
			t3 = ((t0.as_ptr() as *const *const u8).read_unaligned().wrapping_add((648u32.wrapping_add(8u32.wrapping_mul(t4)) as u64) as usize) as *const u64).read_unaligned();
		} else {
			t3 = 0u64;
		}
		x3 = t3;
		if ((x3) == (0u64)) {
			return;
		}
		x4 = ((t0.as_ptr() as *const *const u8).read_unaligned().wrapping_add(632usize) as *const u32).read_unaligned();
		(x0.wrapping_add(148usize) as *mut u32).write_unaligned(3u32);
		let t5 = i76770aa9d4fe605b(l, lid0, live, x3, x4);
		(x0.wrapping_add(176usize) as *mut u64).write_unaligned(t5);
		let t6 = ic9d296e850b525cf(l, lid0, live, x0, 0u32);
		let t7 = i87318ad3e22927be(l, lid0, live, t6, x4);
		(x0.wrapping_add(156usize) as *mut u32).write_unaligned(((t0.as_ptr() as *const *const u8).read_unaligned().wrapping_add(x3.wrapping_add(4u32.wrapping_mul(t7) as u64) as usize) as *const u32).read_unaligned());
		(x0.wrapping_add(160usize) as *mut u32).write_unaligned(0u32);
		return;
	}
	let t8 = ifdb46eb232545f15(l, lid0, live, x0, x1);
	if !(t8) {
		(x0.wrapping_add(160usize) as *mut u32).write_unaligned((x0.wrapping_add(156usize) as *const u32).read_unaligned());
		return;
	}
	let t9 = Z1;
	x5 = t9;
	let mut t10 = live;
	loop {
		let t11 = splat((x0.wrapping_add(132usize) as *const u32).read_unaligned());
		let t12: R<1> = R([vcltq_u32(x5[0], t11[0])]);
		let t13 = splat((t0.as_ptr().wrapping_add(56usize) as *const u32).read_unaligned());
		let t14: R<1> = R([vcltq_u32(x5[0], t13[0])]);
		let t15: R<1> = R([vandq_u32(t12[0], t14[0])]);
		let t16: R<1> = R([vandq_u32(t10[0], t15[0])]);
		let mut t17: R<1> = t15;
		if any(&t16) {
			let t18 = ix_on(t16, x5);
			let t19 = ld_u8((t0.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned() as *const u8, t18, 1);
			let t20: R<1>;
			let t21 = bits(&t16);
			if t21.count_ones() <= 2 {
				let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t23 = [0u32; 16];
				let mut t24 = t21;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, t22[j]);
					t23[j] = t25;
				}
				t20 = core::mem::transmute::<[u32; 16], R<1>>(t23);
			} else {
				let t26 = splat64(x0 as usize as u64);
				t20 = i046cb95311d890c8(l, lid0, t16, t26, x5);
			}
			let t27: R<1> = R([vceqq_u32(t19[0], t20[0])]);
			t17 = R([vbslq_u32(t16[0], t27[0], t17[0])]);
		}
		t10 = R([vandq_u32(t10[0], t17[0])]);
		if !any(&t10) { break; }
		let t28 = x5;
		x5 = R([vsubq_u32(x5[0], t10[0])]);
	}
	x6 = 0u32;
	let mut t29 = live;
	loop {
		let mut t30 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
		if (((x6) < (2u32))) {
			let t31 = splat((x0.wrapping_add(132usize) as *const u32).read_unaligned());
			t30 = R([vcltq_u32(x5[0], t31[0])]);
		}
		t29 = R([vandq_u32(t29[0], t30[0])]);
		if !any(&t29) { break; }
		let mut t32 = Z1;
		let mut t33: bool = x6 == 1u32;
		if t33 {
			t33 = (x0.wrapping_add(132usize) as *const u32).read_unaligned() == 1u32;
		}
		let mut t34: bool = t33;
		if t34 {
			t34 = (t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() != (0u64 as u64 as usize as *const u8);
		}
		let mut t35: bool = t34;
		if t35 {
			t35 = (t0.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned() != 2u32;
		}
		if t35 {
			let t36: R<1>;
			let t37 = bits(&t29);
			if t37.count_ones() <= 2 {
				let mut t38 = [0u32; 16];
				let mut t39 = t37;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, 0u32);
					t38[j] = t40;
				}
				t36 = core::mem::transmute::<[u32; 16], R<1>>(t38);
			} else {
				let t41 = ia5c16cbc3ac1a6ed(l, lid0, t29, x0, 0u32);
				t36 = splat(t41);
			}
			let t42: R<2>;
			let t43 = bits(&t29);
			if t43.count_ones() <= 2 {
				let t44 = core::mem::transmute::<R<1>, [u32; 16]>(t36);
				let mut t45 = [0u32; 32];
				let mut t46 = t43;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), (t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned(), t44[j]);
					let t48: u64 = t47 as usize as u64;
					t45[j] = t48 as u32;
					t45[16 + j] = (t48 >> 32) as u32;
				}
				t42 = core::mem::transmute::<[u32; 32], R<2>>(t45);
			} else {
				let t49 = splat64((t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() as usize as u64);
				t42 = i227c51ba3514b5aa(l, lid0, t29, t49, t36);
			}
			x7 = t42;
			let t50 = addrs_w(x7, t29);
			let t51 = ne64(x7, splat64(0u64));
			let t52: R<1> = R([vandq_u32(t29[0], t51[0])]);
			if any(&t52) {
				let t53: R<2>;
				let t54 = bits(&t52);
				if t54.count_ones() <= 2 {
					let mut t55 = [0u32; 32];
					let mut t56 = t54;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), x0, 0u32);
						let t58: u64 = t57 as u64;
						t55[j] = t58 as u32;
						t55[16 + j] = (t58 >> 32) as u32;
					}
					t53 = core::mem::transmute::<[u32; 32], R<2>>(t55);
				} else {
					let t59 = ic9d296e850b525cf(l, lid0, t52, x0, 0u32);
					t53 = splat64(t59 as u64);
				}
				let t60 = icba029c2629288b7(l, lid0, t52, x7, t53);
				let t61 = iota(0u32);
				let t62 = ix_on(t52, t61);
				let t63 = ld_u32((t60.as_ptr() as *const u8) as *const u8, t62, 8);
				x8_0 = R([vbslq_u32(t52[0], t63[0], x8_0[0])]);
				let t64 = ix_on(t52, t61);
				let t65 = ld_u32((t60.as_ptr() as *const u8).wrapping_add(4) as *const u8, t64, 8);
				x8_4 = R([vbslq_u32(t52[0], t65[0], x8_4[0])]);
				if any(&t52) { (x0.wrapping_add(148usize) as *mut u32).write_unaligned(5u32); }
				let t66 = x7 + splat64(136u64);
				let t67: [usize; 16] = core::array::from_fn(|j| t50[j].wrapping_add(136u64 as u64 as usize));
				let t68 = t66 - splat64(((t0.as_ptr().wrapping_add(32usize) as *const *const u8).read_unaligned() as usize as i64) as u64);
				let t69: u64 = 1i64 as u64;
				let t70 = splat(t69 as u32);
				let t71 = splat((t69 >> 32) as u32);
				let (mut t72xl, mut t72xh, mut t72yl, mut t72yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
				vst1q_u32(t72xl.as_mut_ptr().add(0), t68[0]); vst1q_u32(t72xh.as_mut_ptr().add(0), t68[1]); vst1q_u32(t72yl.as_mut_ptr().add(0), t70[0]); vst1q_u32(t72yh.as_mut_ptr().add(0), t71[0]);
				for j in 0..16 { let q = (((t72xh[j] as u64) << 32 | t72xl[j] as u64) as i64).checked_div(((t72yh[j] as u64) << 32 | t72yl[j] as u64) as i64).unwrap_or(0) as u64; t72xl[j] = q as u32; t72xh[j] = (q >> 32) as u32; }
				let t73: R<1> = R([vld1q_u32(t72xl.as_ptr().add(0))]);
				let t74: R<1> = R([vld1q_u32(t72xh.as_ptr().add(0))]);
				let t75 = cat_w(t73, t74);
				let t76: R<1> = R([t75[0]]);
				let t77 = bits(&t52);
				if t77 != 0 {
				    let j = 31 - t77.leading_zeros() as usize;
				    (x0.wrapping_add(168usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t76)[j]);
				}
				let t78 = bits(&t52);
				if t78 != 0 {
				    let j = 31 - t78.leading_zeros() as usize;
				    (x0.wrapping_add(156usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x8_0)[j]);
				}
				let t79 = bits(&t52);
				if t79 != 0 {
				    let j = 31 - t79.leading_zeros() as usize;
				    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x8_4)[j]);
				}
				live = R([vbicq_u32(live[0], t52[0])]);
			}
		}
		let t80: R<1> = R([vbicq_u32(vandq_u32(t29[0], live[0]), t32[0])]);
		if any(&t80) {
			x9 = 0u32;
			let t81: R<1>;
			let t82 = bits(&t80);
			if t82.count_ones() <= 2 {
				let mut t83 = [0u32; 16];
				let mut t84 = t82;
				while t84 != 0 {
					let j = t84.trailing_zeros() as usize;
					t84 &= t84 - 1;
					let t85 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t0.as_ptr());
					t83[j] = t85;
				}
				t81 = core::mem::transmute::<[u32; 16], R<1>>(t83);
			} else {
				let t86 = id58af15ebada9a13(l, lid0, t80, t0.as_ptr());
				t81 = splat(t86);
			}
			x10 = t81;
			let mut t87 = t80;
			loop {
				let t88 = splat(x9);
				let t89: R<1> = R([vcltq_u32(t88[0], x10[0])]);
				t87 = R([vandq_u32(t87[0], t89[0])]);
				if !any(&t87) { break; }
				let mut t90 = Z1;
				let t91: R<2>;
				let t92 = bits(&t87);
				if t92.count_ones() <= 2 {
					let mut t93 = [0u32; 32];
					let mut t94 = t92;
					while t94 != 0 {
						let j = t94.trailing_zeros() as usize;
						t94 &= t94 - 1;
						let t95 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t0.as_ptr(), x9);
						let t96: u64 = t95 as usize as u64;
						t93[j] = t96 as u32;
						t93[16 + j] = (t96 >> 32) as u32;
					}
					t91 = core::mem::transmute::<[u32; 32], R<2>>(t93);
				} else {
					let t97 = i2c591d154bbbacce(l, lid0, t87, t0.as_ptr(), x9);
					t91 = splat64(t97 as usize as u64);
				}
				x11 = t91;
				let t98 = addrs_w(x11, t87);
				let t99 = x11 + splat64(0u64);
				let t100: [usize; 16] = core::array::from_fn(|j| t98[j].wrapping_add(0u64 as u64 as usize));
				x12 = ldj_u32(|j| (t100[j] as *const u8) as *const u8);
				let t101 = x11 + splat64(4u64);
				let t102: [usize; 16] = core::array::from_fn(|j| t98[j].wrapping_add(4u64 as u64 as usize));
				x13 = ldj_u32(|j| (t102[j] as *const u8) as *const u8);
				let t103: R<1>;
				if ((x6) == (0u32)) {
					let t104 = splat(2u32);
					let t105: R<1> = R([vceqq_u32(x13[0], t104[0])]);
					let t106 = splat((x0.wrapping_add(132usize) as *const u32).read_unaligned());
					let t107: R<1> = R([vcgeq_u32(x12[0], t106[0])]);
					let t108: R<1> = R([vandq_u32(t105[0], t107[0])]);
					t103 = R([vshrq_n_u32::<31>(t108[0])]);
				} else {
					let t109: R<1> = R([vceqq_u32(x13[0], t9[0])]);
					let t110 = splat((x0.wrapping_add(132usize) as *const u32).read_unaligned());
					let t111: R<1> = R([vceqq_u32(x12[0], t110[0])]);
					let t112: R<1> = R([vandq_u32(t109[0], t111[0])]);
					t103 = R([vshrq_n_u32::<31>(t112[0])]);
				}
				x14 = R([vtstq_u32(t103[0], t103[0])]);
				x15 = 0u32;
				let mut t113 = t87;
				loop {
					let t114: R<1> = R([vandq_u32(vdupq_n_u32(if x15 < (x0.wrapping_add(132usize) as *const u32).read_unaligned() { u32::MAX } else { 0 }), x14[0])]);
					t113 = R([vandq_u32(t113[0], t114[0])]);
					if !any(&t113) { break; }
					let t115: R<1>;
					let t116 = bits(&t113);
					if t116.count_ones() <= 2 {
						let t117 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
						let mut t118 = [0u32; 16];
						let mut t119 = t116;
						while t119 != 0 {
							let j = t119.trailing_zeros() as usize;
							t119 &= t119 - 1;
							let t120 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t117[16 + j] as u64) << 32 | t117[j] as u64) as usize as *const u8, x15);
							t118[j] = t120;
						}
						t115 = core::mem::transmute::<[u32; 16], R<1>>(t118);
					} else {
						t115 = i9004e70e911332b5(l, lid0, t113, x11, x15);
					}
					let t121: R<1>;
					let t122 = bits(&t113);
					if t122.count_ones() <= 2 {
						let mut t123 = [0u32; 16];
						let mut t124 = t122;
						while t124 != 0 {
							let j = t124.trailing_zeros() as usize;
							t124 &= t124 - 1;
							let t125 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), x0, x15);
							t123[j] = t125;
						}
						t121 = core::mem::transmute::<[u32; 16], R<1>>(t123);
					} else {
						let t126 = ia5c16cbc3ac1a6ed(l, lid0, t113, x0, x15);
						t121 = splat(t126);
					}
					let t127: R<1> = R([vceqq_u32(t115[0], t121[0])]);
					x14 = R([vbslq_u32(t113[0], t127[0], x14[0])]);
					let t128: R<1> = R([vandq_u32(t113[0], live[0])]);
					let t129 = x15;
					x15 = x15.wrapping_add(1u32);
				}
				let t130: R<1> = R([vmvnq_u32(x14[0])]);
				let t131: R<1> = R([vandq_u32(t87[0], t130[0])]);
				if any(&t131) {
					t90 = R([vorrq_u32(t90[0], t131[0])]);
				}
				let t132: R<1> = R([vbicq_u32(vandq_u32(t87[0], live[0]), t90[0])]);
				if any(&t132) {
					if ((x6) == (0u32)) {
						if any(&t132) { (x0.wrapping_add(148usize) as *mut u32).write_unaligned(4u32); }
						let t133 = splat64(x0 as usize as u64);
						i5cd22327c79c12d6(l, lid0, t132, t133, x11);
						live = R([vbicq_u32(live[0], t132[0])]);
					}
					let t134: R<1> = R([vbicq_u32(vandq_u32(t132[0], live[0]), t90[0])]);
					if any(&t134) {
						x16 = splat64(2611923443488327891u64);
						x17 = 0u32;
						loop {
							if !(x17 < (x0.wrapping_add(132usize) as *const u32).read_unaligned()) { break; }
							let t135: R<2>;
							let t136 = bits(&t134);
							if t136.count_ones() <= 2 {
								let mut t137 = [0u32; 32];
								let mut t138 = t136;
								while t138 != 0 {
									let j = t138.trailing_zeros() as usize;
									t138 &= t138 - 1;
									let t139 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), x0, x17);
									let t140: u64 = t139 as u64;
									t137[j] = t140 as u32;
									t137[16 + j] = (t140 >> 32) as u32;
								}
								t135 = core::mem::transmute::<[u32; 32], R<2>>(t137);
							} else {
								let t141 = ic9d296e850b525cf(l, lid0, t134, x0, x17);
								t135 = splat64(t141 as u64);
							}
							let t142: R<2>;
							let t143 = bits(&t134);
							if t143.count_ones() <= 2 {
								let t144 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
								let t145 = core::mem::transmute::<R<2>, [u32; 32]>(t135);
								let mut t146 = [0u32; 32];
								let mut t147 = t143;
								while t147 != 0 {
									let j = t147.trailing_zeros() as usize;
									t147 &= t147 - 1;
									let t148 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), (t0.as_ptr() as *const *const u8).read_unaligned(), 0u32, (t144[16 + j] as u64) << 32 | t144[j] as u64, (t145[16 + j] as u64) << 32 | t145[j] as u64);
									let t149: u64 = t148;
									t146[j] = t149 as u32;
									t146[16 + j] = (t149 >> 32) as u32;
								}
								t142 = core::mem::transmute::<[u32; 32], R<2>>(t146);
							} else {
								let t150 = splat64((t0.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
								t142 = i9746db4fcee249a6(l, lid0, t134, t150, 0u32, x16, t135);
							}
							x16 = t142;
							let t151 = x17;
							x17 = x17.wrapping_add(1u32);
						}
						let t152: R<2>;
						let t153 = bits(&t134);
						if t153.count_ones() <= 2 {
							let t154 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
							let mut t155 = [0u32; 32];
							let mut t156 = t153;
							while t156 != 0 {
								let j = t156.trailing_zeros() as usize;
								t156 &= t156 - 1;
								let t157 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), (t0.as_ptr() as *const *const u8).read_unaligned(), 0u32, x9, (t154[16 + j] as u64) << 32 | t154[j] as u64);
								let t158: u64 = t157;
								t155[j] = t158 as u32;
								t155[16 + j] = (t158 >> 32) as u32;
							}
							t152 = core::mem::transmute::<[u32; 32], R<2>>(t155);
						} else {
							let t159 = splat64((t0.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
							t152 = ic27d7adb93d375ca(l, lid0, t134, t159, 0u32, x9, x16);
						}
						x18 = t152;
						if any(&t134) { (x0.wrapping_add(148usize) as *mut u32).write_unaligned(1u32); }
						if any(&t134) { (x0.wrapping_add(152usize) as *mut u32).write_unaligned(x9); }
						let t160 = shr64(x18, 32u64 as u32);
						let t161: R<1> = R([t160[0]]);
						let t162 = bits(&t134);
						if t162 != 0 {
						    let j = 31 - t162.leading_zeros() as usize;
						    (x0.wrapping_add(156usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t161)[j]);
						}
						let t163: R<1> = R([x18[0]]);
						let t164 = splat((x0.wrapping_add(156usize) as *const u32).read_unaligned());
						let t165: R<1> = R([vaddq_u32(t164[0], t163[0])]);
						let t166 = bits(&t134);
						if t166 != 0 {
						    let j = 31 - t166.leading_zeros() as usize;
						    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t165)[j]);
						}
						live = R([vbicq_u32(live[0], t134[0])]);
					}
				}
				let t167: R<1> = R([vandq_u32(t87[0], live[0])]);
				let t168 = x9;
				x9 = x9.wrapping_add(1u32);
				t87 = R([vandq_u32(t87[0], live[0])]);
			}
		}
		let t169: R<1> = R([vandq_u32(t29[0], live[0])]);
		let t170 = x6;
		x6 = x6.wrapping_add(1u32);
		t29 = R([vandq_u32(t29[0], live[0])]);
	}
	if any(&live) {
		let t171: R<1> = R([vceqq_u32(x5[0], t9[0])]);
		let t172: R<1> = R([vandq_u32(live[0], t171[0])]);
		{
			live = R([vbicq_u32(live[0], t172[0])]);
		}
		if any(&live) {
			x19 = splat((t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
			x20 = splat((t0.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned());
			let mut t173 = live;
			loop {
				let t174: R<1> = R([vcltq_u32(x19[0], x20[0])]);
				t173 = R([vandq_u32(t173[0], t174[0])]);
				if !any(&t173) { break; }
				let t175: R<1> = R([vaddq_u32(x19[0], x20[0])]);
				x21 = R([vshlq_u32(t175[0], vdupq_n_s32(-1))]);
				let t176 = splat64(x0 as usize as u64);
				let t177 = i70cdc4b64460dd88(l, lid0, t173, t176, t0.as_ptr(), x21, x5);
				let t178 = splat(0i32 as u32);
				let t179: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t177[0]), vreinterpretq_s32_u32(t178[0]))]);
				let t180: R<1> = R([vandq_u32(t173[0], t179[0])]);
				{
					let t181 = splat(1u32);
					let t182: R<1> = R([vaddq_u32(x21[0], t181[0])]);
					x19 = R([vbslq_u32(t180[0], t182[0], x19[0])]);
				}
				let t183: R<1> = R([vbicq_u32(t173[0], t179[0])]);
				{
					x20 = R([vbslq_u32(t183[0], x21[0], x20[0])]);
				}
			}
			(x0.wrapping_add(148usize) as *mut u32).write_unaligned(0u32);
			let t184 = bits(&live);
			if t184 != 0 {
			    let j = 31 - t184.leading_zeros() as usize;
			    (x0.wrapping_add(164usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x5)[j]);
			}
			let t185 = bits(&live);
			if t185 != 0 {
			    let j = 31 - t185.leading_zeros() as usize;
			    (x0.wrapping_add(156usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x19)[j]);
			}
		}
	}
}

/// `k0_index_for`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i882a268fddb8d7ab(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = icdebbcf750390b4c(l, lid0, live, x0);
	x3 = (x0.wrapping_add(368usize) as *const u64).read_unaligned() as u32;
	let mut t0: bool = x1 == 0u32;
	if !t0 {
		t0 = 2u32.wrapping_mul(x3.wrapping_add(x1)) <= x2;
	}
	if t0 {
		res = x2;
		return res;
	}
	let t1: u32;
	if ((x2) > ((16u32).checked_div(2u32).unwrap_or(0))) {
		t1 = 2u32.wrapping_mul(x2);
	} else {
		t1 = 16u32;
	}
	x2 = t1;
	loop {
		if !(2u32.wrapping_mul(x3.wrapping_add(x1)) > x2) { break; }
		x2 = x2.wrapping_mul(2u32);
	}
	res = x2;
	return res;
}

/// `wv_val`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i884f2e91fec55859(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: *const u8, x4: R<1>, x5: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x5);
	let t1 = ld_u32(x0 as *const u8, t0, 1);
	let t2 = splat(2u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = splat(4u32);
		let t8: R<1> = R([vaddq_u32(x5[0], t7[0])]);
		let t9 = ix_on(t5, t8);
		let t10 = ld_u32(x0 as *const u8, t9, 1);
		let t11: R<2>;
		let t12 = bits(&t5);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t14 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let t15 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let t16 = core::mem::transmute::<R<1>, [u32; 16]>(t10);
			let mut t17 = [0u32; 32];
			let mut t18 = t12;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = iefa205f55347dfa4(l, lid0, splat(u32::MAX), x0, ((t13[16 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, ((t14[16 + j] as u64) << 32 | t14[j] as u64) as i64, x3, t15[j], t16[j]);
				t17[j] = vgetq_lane_u32::<0>(t19[0]);
				t17[16 + j] = vgetq_lane_u32::<0>(t19[1]);
			}
			t11 = core::mem::transmute::<[u32; 32], R<2>>(t17);
		} else {
			t11 = id17566fa036f6862(l, lid0, t5, x0, x1, x2, x3, x4, t10);
		}
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t11[r], t4[r])));
	}
	if any(&t6) {
		let t20: R<2>;
		let t21 = bits(&t6);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
			let mut t23 = [0u32; 32];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = idc02e0ed499a2234(l, lid0, splat(u32::MAX), x0, t22[j]);
				let t26: u64 = t25 as u64;
				t23[j] = t26 as u32;
				t23[16 + j] = (t26 >> 32) as u32;
			}
			t20 = core::mem::transmute::<[u32; 32], R<2>>(t23);
		} else {
			let t27 = splat64(x0 as usize as u64);
			t20 = i6b87902b078cd66c(l, lid0, t6, t27, x5);
		}
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t20[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `blob_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8863d677e9c682e4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: &mut [R<2>; 4], x3: &mut [R<1>; 3]) -> R<1> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = ia39f4ffb3f5259b3(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	x5 = i5605a1ae00724536(l, lid0, live, t1.as_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vcneq_u32(x5[0], t3[0])]);
		t2 = R([vandq_u32(t2[0], t4[0])]);
		if !any(&t2) { break; }
		let mut t5 = Z1;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t6 = t2;
		loop {
			let t7: R<1> = R([vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[0])]);
			t6 = R([vandq_u32(t6[0], t7[0])]);
			if !any(&t6) { break; }
			let t8 = splat(x7);
			let t9 = i35c2d45e0abb7129(l, lid0, t6, x0, x1, x5, t8);
			let t10 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t11 = eq64(t9, (*x2)[t10]);
			x6 = R([vbslq_u32(t6[0], t11[0], x6[0])]);
			let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
			let t13 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t14: R<1> = R([vmvnq_u32(x6[0])]);
		let t15: R<1> = R([vandq_u32(t2[0], t14[0])]);
		if any(&t15) {
			t5 = R([vorrq_u32(t5[0], t15[0])]);
		}
		let t16: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t5[0])]);
		if any(&t16) {
			let t17 = splat(4u32);
			let t18 = i35c2d45e0abb7129(l, lid0, t16, x0, x1, x5, t17);
			let t19: R<1> = R([t18[0]]);
			(*x3)[0] = R([vbslq_u32(t16[0], t19[0], (*x3)[0][0])]);
			let t20 = splat(5u32);
			let t21 = i35c2d45e0abb7129(l, lid0, t16, x0, x1, x5, t20);
			let t22: R<1> = R([t21[0]]);
			(*x3)[1] = R([vbslq_u32(t16[0], t22[0], (*x3)[1][0])]);
			let t23 = splat(6u32);
			let t24 = i35c2d45e0abb7129(l, lid0, t16, x0, x1, x5, t23);
			let t25: R<1> = R([t24[0]]);
			(*x3)[2] = R([vbslq_u32(t16[0], t25[0], (*x3)[2][0])]);
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t16[0], t26[0], res[0])]);
			live = R([vbicq_u32(live[0], t16[0])]);
		}
		let t27: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t28 = i5605a1ae00724536(l, lid0, t27, t1.as_ptr() as *const u8, 0u32);
		x5 = R([vbslq_u32(t27[0], t28[0], x5[0])]);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t29[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ic_mask`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i889334a4d0167dda(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) == (0u32)) {
		t0 = 0u64;
	} else {
		let t1: u64;
		if ((x0) >= (64u32)) {
			t1 = !0u64;
		} else {
			t1 = 1u64.wrapping_shl((x0 as u64) as u32).wrapping_sub(1u64);
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `wv_known`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8923314ba697ade8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1> = R([x1[0]]);
	let t1 = x0 + cat_w(t0, Z1);
	x2 = lda_u32(t1, live);
	let t2 = splat(2u32);
	let t3: R<1> = R([vceqq_u32(x2[0], t2[0])]);
	let t4 = splat(4u32);
	let t5: R<1> = R([vceqq_u32(x2[0], t4[0])]);
	let t6: R<1> = R([vorrq_u32(t3[0], t5[0])]);
	let t7 = splat(5u32);
	let t8: R<1> = R([vceqq_u32(x2[0], t7[0])]);
	res = R([vorrq_u32(t6[0], t8[0])]);
	return res;
}

/// `phase_ixmarks`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8934d3769965defa(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<1>, x4: u32) {
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x11, mut x12, mut x13] = [Z1; 8];
	let mut x9 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 304);
	let t3 = iota(x4);
	let mut t4x = [0u32; 16];
	let mut t4y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(16 * r), t2[r]); }
	for j in 0..16 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t5, 304);
	let mut t7x = [0u32; 16];
	let mut t7y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t7x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(16 * r), t6[r]); }
	for j in 0..16 { t7x[j] = (t7x[j] as u32).checked_rem(t7y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t7x.as_ptr().add(0))]);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x2b as *const u8, t8, 304);
	let t10: R<1> = R([vcgeq_u32(x5[0], t9[0])]);
	let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
	{
		live = R([vbicq_u32(live[0], t11[0])]);
	}
	if any(&live) {
		x7 = i65975e1788e362ae(l, lid0, live, x0, x2b, x2i, x5);
		let t12 = i3723ed3da87e0b22(l, lid0, live, x0, x2b, x2i, x5);
		let t13: R<1> = R([vandq_u32(live[0], t12[0])]);
		{
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		if any(&live) {
			let t14 = iota(x1i);
			let t15 = ix_on(live, t14);
			let t16 = ld_u64(x1b as *const u8, t15, 104);
			let t17: R<1> = R([vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t18: R<1> = R([vaddq_u32(x3[0], t17[0])]);
			let t19: R<1> = R([t18[0]]);
			let t20 = t16 + cat_w(t19, Z1);
			x8 = lda_u32(t20, live);
			let t21 = ix_on(live, t14);
			let t22 = ld_u64(x1b as *const u8, t21, 104);
			let t23 = ix_on(live, t14);
			let t24 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t23, 104);
			let t25 = splat(8u32);
			let t26: R<1> = R([vmulq_u32(t25[0], x8[0])]);
			let t27: R<1> = R([vaddq_u32(t24[0], t26[0])]);
			let t28: R<1> = R([t27[0]]);
			let t29 = t22 + cat_w(t28, Z1);
			x9 = lda_u64(t29, live);
			let t30 = splat(32u32);
			let t31: R<1> = R([vaddq_u32(x7[0], t30[0])]);
			let t32 = splat64(x0 as usize as u64);
			let t33 = i9b1c3f4b861184ea(l, lid0, live, t32, t31, 4u32);
			let t34: R<1> = R([x9[0]]);
			let t35 = ix_on(live, t0);
			let t36 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t35, 304);
			let t37 = splat(1u32);
			let t38: R<1> = R([vsubq_u32(t36[0], t37[0])]);
			let t39: R<1> = R([vandq_u32(t34[0], t38[0])]);
			let t40 = splat(4u32);
			let t41: R<1> = R([vmulq_u32(t40[0], t39[0])]);
			let t42: R<1> = R([vaddq_u32(t33[0], t41[0])]);
			let t43 = ix_on(live, t42);
			x10 = ld_u32(x0 as *const u8, t43, 1);
			let t44 = shr64(x9, 32u64 as u32);
			let t45: R<1> = R([t44[0]]);
			let t46 = splat(!1u32);
			x11 = R([vandq_u32(t45[0], t46[0])]);
			x12 = x6;
			let mut t47 = live;
			let mut t48 = Z1;
			loop {
				let t49: R<1> = R([vcgtq_u32(x12[0], x10[0])]);
				let t50: R<1> = R([vaddq_u32(x12[0], t25[0])]);
				let t51: R<1> = R([vcgtq_u32(t50[0], x6[0])]);
				let t52: R<1> = R([vandq_u32(t49[0], t51[0])]);
				t47 = R([vandq_u32(vbicq_u32(t47[0], t48[0]), t52[0])]);
				if !any(&t47) { break; }
				let mut t53 = Z1;
				let t54 = ix_on(t47, t14);
				let t55 = ld_u64(x1b as *const u8, t54, 104);
				let t56 = ix_on(t47, t0);
				let t57 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t56, 304);
				let t58: R<1> = R([vmulq_u32(x5[0], t57[0])]);
				let t59: R<1> = R([vaddq_u32(t58[0], x12[0])]);
				let t60: R<1> = R([vsubq_u32(t59[0], t37[0])]);
				let t61: R<1> = R([vmulq_u32(t40[0], t60[0])]);
				let t62: R<1> = R([vaddq_u32(x3[0], t61[0])]);
				let t63: R<1> = R([t62[0]]);
				let t64 = t55 + cat_w(t63, Z1);
				x13 = lda_u32(t64, t47);
				let t65 = ix_on(t47, t14);
				let t66 = ld_u64(x1b as *const u8, t65, 104);
				let t67 = ix_on(t47, t14);
				let t68 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t67, 104);
				let t69: R<1> = R([vmulq_u32(t25[0], x13[0])]);
				let t70: R<1> = R([vaddq_u32(t68[0], t69[0])]);
				let t71: R<1> = R([t70[0]]);
				let t72 = t66 + cat_w(t71, Z1);
				let t73 = lda_u64(t72, t47);
				let t74 = shr64(t73, 32u64 as u32);
				let t75: R<1> = R([t74[0]]);
				let t76 = splat(!1u32);
				let t77: R<1> = R([vandq_u32(t75[0], t76[0])]);
				let t78: R<1> = R([vcneq_u32(t77[0], x11[0])]);
				let t79: R<1> = R([vandq_u32(t47[0], t78[0])]);
				if any(&t79) {
					t53 = R([vorrq_u32(t53[0], t79[0])]);
				}
				let t80: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t47[0], live[0]), t48[0]), t53[0])]);
				if any(&t80) {
					let t81 = ix_on(t80, t0);
					let t82 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t81, 304);
					let mut t83x = [0u32; 16];
					let mut t83y = [0u32; 16];
					for r in 0..1 { vst1q_u32(t83x.as_mut_ptr().add(16 * r), x13[r]); vst1q_u32(t83y.as_mut_ptr().add(16 * r), t82[r]); }
					for j in 0..16 { t83x[j] = (t83x[j] as u32).checked_rem(t83y[j] as u32).unwrap_or(0) as u32; }
					let t84: R<1> = R([vld1q_u32(t83x.as_ptr().add(0))]);
					let t85 = ix_on(t80, t0);
					let t86 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t85, 304);
					let mut t87x = [0u32; 16];
					let mut t87y = [0u32; 16];
					for r in 0..1 { vst1q_u32(t87x.as_mut_ptr().add(16 * r), x8[r]); vst1q_u32(t87y.as_mut_ptr().add(16 * r), t86[r]); }
					for j in 0..16 { t87x[j] = (t87x[j] as u32).checked_rem(t87y[j] as u32).unwrap_or(0) as u32; }
					let t88: R<1> = R([vld1q_u32(t87x.as_ptr().add(0))]);
					let t89: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(304))]);
					let t90: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(304))]);
					let t91 = cat_w(lo(t89), lo(t90));
					let t92 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t91;
					let t93 = cat_w(lo(t92), hi(t92));
					let t94: R<1> = R([vshlq_n_u32::<5>(x5[0])]);
					let t95: R<1> = R([vshrq_n_u32::<27>(x5[0])]);
					let t96 = cat_w(t94, t95);
					let t97 = t93 + t96;
					let t98: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(304))]);
					let t99: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(304))]);
					let t100 = cat_w(lo(t98), lo(t99));
					let t101 = splat64(x2b.wrapping_add(16u64 as usize) as usize as u64) + t100;
					let t102 = cat_w(lo(t101), hi(t101));
					let t103: R<1> = R([vshlq_n_u32::<2>(x5[0])]);
					let t104: R<1> = R([vshrq_n_u32::<30>(x5[0])]);
					let t105 = cat_w(t103, t104);
					let t106 = t102 + t105;
					let t107 = lda_u32(t106, t80);
					let t108 = i112c2227cc37a012(l, lid0, t80, x2b.wrapping_add(232u64 as usize), x2i, t84, t88, t97, t107);
					let t109: R<1> = R([vandq_u32(t80[0], t108[0])]);
					if any(&t109) {
						let t110 = splat(48u32);
						let t111: R<1> = R([vaddq_u32(x7[0], t110[0])]);
						let t112: R<1>;
						let t113 = bits(&t109);
						if t113.count_ones() <= 2 {
							let t114 = core::mem::transmute::<R<1>, [u32; 16]>(t111);
							let mut t115 = [0u32; 16];
							let mut t116 = t113;
							while t116 != 0 {
								let j = t116.trailing_zeros() as usize;
								t116 &= t116 - 1;
								let t117 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, t114[j], 4u32);
								t115[j] = t117;
							}
							t112 = core::mem::transmute::<[u32; 16], R<1>>(t115);
						} else {
							let t118 = splat64(x0 as usize as u64);
							t112 = i9b1c3f4b861184ea(l, lid0, t109, t118, t111, 4u32);
						}
						let t119: R<1> = R([vmulq_u32(t40[0], x6[0])]);
						let t120: R<1> = R([vaddq_u32(t112[0], t119[0])]);
						let t121 = ix_on(t109, t120);
						let t122 = ld_u32(x0 as *const u8, t121, 1);
						let t123: R<1> = R([vorrq_u32(t122[0], t37[0])]);
						let t124 = words1(t120);
						stj_u32(t109, t123, |j| (x0 as *mut u8).add(t124[j] as usize * 1));
					}
					t48 = R([vorrq_u32(t48[0], t80[0])]);
				}
				let t125: R<1> = R([vbicq_u32(vandq_u32(t47[0], live[0]), t48[0])]);
				let t126 = x12;
				x12 = R([vaddq_u32(x12[0], t125[0])]);
			}
		}
	}
}

/// `wv_seeds`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8968a910b5df57ab(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let mut t0: bool = x3 != 3u32;
	if t0 {
		t0 = (x2.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = (x2.wrapping_add(356usize) as *const u32).read_unaligned() != 0u32;
	}
	if t1 {
		res = 0u32;
		return res;
	}
	if ((x3) == (0u32)) {
		let t2 = iedeb8262966b3b5c(l, lid0, live, x1);
		res = (x0.wrapping_add(500usize) as *const u32).read_unaligned().wrapping_mul(t2);
		return res;
	}
	if ((x3) == (1u32)) {
		res = (x0.wrapping_add(512usize) as *const u32).read_unaligned();
		return res;
	}
	if ((x3) == (2u32)) {
		res = (x0.wrapping_add(520usize) as *const u32).read_unaligned();
		return res;
	}
	let t3 = i95883d5f5c3defea(l, lid0, live, x2);
	res = (x0.wrapping_add(528usize) as *const u32).read_unaligned().wrapping_mul(t3);
	return res;
}

/// `src_item`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8970e159e4f70002(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 80]; 16] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(24usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x4 = [[0u8; 80]; 16];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 16] = [[0u8; 80]; 16];
	if !any(&live) { return res; }
	let t0 = idb9eb35dcb1b2178(l, lid0, live, a0, a1);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if true { u32::MAX } else { 0 });
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4 = iota(0u32);
		let t5 = ix_on(t2, t4);
		let t6 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t5, 80);
		let t7 = ix_on(t2, t4);
		let t8 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t7, 80);
		x6 = R([vsubq_u32(t6[0], t8[0])]);
		let t9: R<1>;
		let t10 = bits(&t2);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 16];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t14 = iee711960cdf35c4e(l, lid0, splat(u32::MAX), t13);
				t11[j] = t14;
			}
			t9 = core::mem::transmute::<[u32; 16], R<1>>(t11);
		} else {
			t9 = i80798cef8da89bec(l, lid0, t2, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t9;
		let t15: R<1> = R([vaddq_u32(x6[0], x7[0])]);
		let t16: R<1> = R([vcltq_u32(x1[0], t15[0])]);
		let t17 = splat(if x5.wrapping_add(1u32) == a2 { u32::MAX } else { 0 });
		let t18: R<1> = R([vorrq_u32(t16[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(t2[0], t18[0])]);
		if any(&t19) {
			let t20: R<1> = R([vcgeq_u32(x1[0], x6[0])]);
			(*x3) = R([vbslq_u32(t19[0], t20[0], (*x3)[0])]);
			let mut t21 = Z1;
			let t22: R<1> = R([vandq_u32(t19[0], (*x3)[0])]);
			let t23: R<1> = R([vbicq_u32(t19[0], (*x3)[0])]);
			if any(&t22) {
				let t24 = ix_on(t22, t4);
				let t25 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t24, 80);
				let t26 = ix_on(t22, t4);
				let t27 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t26, 80);
				let t28: R<1>;
				let t29 = bits(&t22);
				if t29.count_ones() <= 2 {
					let t30 = core::mem::transmute::<R<2>, [u32; 32]>(t27);
					let mut t31 = [0u32; 16];
					let mut t32 = t29;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t30[16 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8);
						t31[j] = t33;
					}
					t28 = core::mem::transmute::<[u32; 16], R<1>>(t31);
				} else {
					t28 = i802454d4e888592b(l, lid0, t22, t27);
				}
				let t34: R<1> = R([vaddq_u32(t28[0], x1[0])]);
				let t35: R<1> = R([vsubq_u32(t34[0], x6[0])]);
				let t36: R<2>;
				let t37 = bits(&t22);
				if t37.count_ones() <= 2 {
					let t38 = core::mem::transmute::<R<2>, [u32; 32]>(t25);
					let t39 = core::mem::transmute::<R<1>, [u32; 16]>(t35);
					let mut t40 = [0u32; 32];
					let mut t41 = t37;
					while t41 != 0 {
						let j = t41.trailing_zeros() as usize;
						t41 &= t41 - 1;
						let t42 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t38[16 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8, t39[j], 1u32);
						t40[j] = vgetq_lane_u32::<0>(t42[0]);
						t40[16 + j] = vgetq_lane_u32::<0>(t42[1]);
					}
					t36 = core::mem::transmute::<[u32; 32], R<2>>(t40);
				} else {
					let t43 = splat(1u32);
					t36 = ifcc406ae282bdf4e(l, lid0, t22, t25, t35, t43);
				}
				let t44: R<1> = R([t36[0]]);
				t21 = R([vbslq_u32(t22[0], t44[0], t21[0])]);
			}
			if any(&t23) {
				let t45 = ix_on(t23, t4);
				let t46 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t45, 80);
				let t47: R<1> = R([vaddq_u32(t46[0], x1[0])]);
				t21 = R([vbslq_u32(t23[0], t47[0], t21[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t19[0], t21[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let t48 = core::mem::transmute::<R<1>, [u32; 16]>(t19);
			for j in 0..16 { if t48[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		let t49: R<1> = R([vandq_u32(t2[0], live[0])]);
		if any(&t49) {
			let t50: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x1 = R([vsubq_u32(x1[0], t50[0])]);
			let t51 = ix_on(t49, t4);
			let t52 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t51, 80);
			let t53 = splat64(a0 as usize as u64);
			let t54 = i134db8613b1ab0de(l, lid0, t49, t53, t52);
			let t55 = core::mem::transmute::<R<1>, [u32; 16]>(t49);
			for j in 0..16 { if t55[j] != 0 { core::ptr::copy(((t54.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t56: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t57 = x5;
		x5 = x5.wrapping_add(1u32);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	res
}

/// `clif_f16_get`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i89862a7674892ff4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: u32, x3: R<1>) -> R<2> {
	let [mut x4, mut x5] = [Z1; 2];
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	x4 = ie7b0a19cc4546f6b(l, lid0, live, x0, x1, x2);
	let t0: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	x5 = id5fca817e27ac488(l, lid0, live, x0, x1, 1u32.wrapping_add(x2), t0);
	x6 = i021962cfc8765814(l, lid0, live, x4);
	let t1 = splat(1023u32);
	let t2: R<1> = R([vandq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([vmulq_u32(t2[0], x4[0])]);
	let t4 = id91c8f241d35c9b0(l, lid0, live, x0, x1, x5, t3, 8u32);
	x7 = t4 & x6;
	let t5 = eq64(x7, x6);
	let mut t6 = Z2;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	if any(&t7) {
		let t9: R<2>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t14 = [0u32; 32];
			let mut t15 = t10;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ibda2be0d5585d43e(l, lid0, ((t11[16 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x2.wrapping_add(1u32), t13[j]);
				let t17: u64 = t16;
				t14[j] = t17 as u32;
				t14[16 + j] = (t17 >> 32) as u32;
			}
			t9 = core::mem::transmute::<[u32; 32], R<2>>(t14);
		} else {
			t9 = ib940b9b5d8b706a0(l, lid0, t7, x0, x1, x2.wrapping_add(1u32), x3);
		}
		t6 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t9[r], t6[r])));
	}
	{
		t6 = R(core::array::from_fn(|r| vbslq_u32(t8[0], x7[r], t6[r])));
	}
	res = t6;
	return res;
}

/// `member_kill`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i899c7030f1a7dc40(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: *const u8, x2: R<1>) -> R<1> {
    let a0: bool = (x1.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x1.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a3: u32 = (x1.wrapping_add(52usize) as *const u32).read_unaligned();
    let a4: u32 = (x1.wrapping_add(56usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if !(a0) {
		let t0 = ie713fe6cb41d6eb5(l, lid0, live, a1);
		let t1 = splat(t0);
		let t2: R<1> = R([vaddq_u32(t1[0], x2[0])]);
		let t3 = splat64(a1 as usize as u64);
		let t4 = splat(1u32);
		let t5 = ifcc406ae282bdf4e(l, lid0, live, t3, t2, t4);
		res = R([t5[0]]);
		return res;
	}
	let t6 = splat64(a2 as usize as u64);
	let t7 = i2af5ae17bf97d19d(l, lid0, live, t6, x2);
	let t8: R<1> = R([vmvnq_u32(t7[0])]);
	let t9: R<1> = R([vbicq_u32(live[0], t8[0])]);
	let mut t10: R<1> = t8;
	if any(&t9) {
		let t11: R<1>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t14 = [0u32; 16];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ia71573b6ad53452b(l, lid0, splat(u32::MAX), a2, t13[j]);
				t14[j] = t16 as u32;
			}
			t11 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			t11 = i04388703f7e34912(l, lid0, t9, t6, x2);
		}
		let t17 = splat(0i32 as u32);
		let t18: R<1> = R([vcgeq_s32(vreinterpretq_s32_u32(t11[0]), vreinterpretq_s32_u32(t17[0]))]);
		t10 = R([vbslq_u32(t9[0], t18[0], t10[0])]);
	}
	let t19: R<1> = R([vandq_u32(live[0], t10[0])]);
	{
		let t20 = splat(4294967295u32);
		res = R([vbslq_u32(t19[0], t20[0], res[0])]);
		live = R([vbicq_u32(live[0], t19[0])]);
	}
	if any(&live) {
		let t21 = splat(a3);
		let t22 = splat(a4);
		let t23 = i9b9418494064fa5c(l, lid0, live, x0, t21, t6, x2, t22);
		x4 = i5605a1ae00724536(l, lid0, live, t23.as_ptr() as *const u8, 0u32);
		let mut t24 = live;
		loop {
			let t25 = splat(4294967295u32);
			let t26: R<1> = R([vcneq_u32(x4[0], t25[0])]);
			t24 = R([vandq_u32(t24[0], t26[0])]);
			if !any(&t24) { break; }
			x5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x6 = 0u32;
			let mut t27 = t24;
			loop {
				let t28: R<1> = R([vandq_u32(vdupq_n_u32(if x6 < a4 { u32::MAX } else { 0 }), x5[0])]);
				t27 = R([vandq_u32(t27[0], t28[0])]);
				if !any(&t27) { break; }
				let t29 = splat(x6);
				let t30 = i1346e6c4017cf77f(l, lid0, t27, (t23.as_ptr() as *const u8).wrapping_add(16u64 as usize), 0u32, x4, t29);
				let t31: R<2>;
				let t32 = bits(&t27);
				if t32.count_ones() <= 2 {
					let t33 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t34 = [0u32; 32];
					let mut t35 = t32;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), a2, t33[j], x6);
						let t37: u64 = t36 as u64;
						t34[j] = t37 as u32;
						t34[16 + j] = (t37 >> 32) as u32;
					}
					t31 = core::mem::transmute::<[u32; 32], R<2>>(t34);
				} else {
					let t38 = splat(x6);
					t31 = ida10d64194e4ab8c(l, lid0, t27, t6, x2, t38);
				}
				let t39 = eq64(t30, t31);
				x5 = R([vbslq_u32(t27[0], t39[0], x5[0])]);
				let t40: R<1> = R([vandq_u32(t27[0], live[0])]);
				let t41 = x6;
				x6 = x6.wrapping_add(1u32);
			}
			let t42: R<1> = R([vandq_u32(t24[0], x5[0])]);
			{
				res = R([vbslq_u32(t42[0], x4[0], res[0])]);
				live = R([vbicq_u32(live[0], t42[0])]);
			}
			let t43: R<1> = R([vandq_u32(t24[0], live[0])]);
			x4 = i5605a1ae00724536(l, lid0, t43, t23.as_ptr() as *const u8, 0u32);
			t24 = R([vandq_u32(t24[0], live[0])]);
		}
		if any(&live) {
			let t44 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t44[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `consolidate_encruns_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a38829f2287c30b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t20 = i32aaf0d32a4883b4(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		i68f488d688797766(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `delta_wide_grid`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a5db54fa690bdfb(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8) {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = splat(u32::MAX);
	x2 = i17446045e25d06db(l, lid0, arg5, x1);
	x3 = 0u32;
	x4 = 0u32;
	loop {
		if !(x4 < (x1.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
		(x2.wrapping_add((3u32.wrapping_add(x4) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
		x3 = x3.wrapping_add((arg5.wrapping_add((x4.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)).wrapping_add(137u32 & (!15u32)).wrapping_add(64u32).wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	(x2.wrapping_add((3u32.wrapping_add((x1.wrapping_add(8usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	(x2.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x2.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

