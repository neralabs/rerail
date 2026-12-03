//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_xwalk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c6ea93be7b14782(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: bool, x3: R<2>, x4: R<1>) -> R<1> {
	let mut x14: u32 = 0;
	let mut x28: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x37: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x29, mut x30, mut x31, mut x32, mut x35, mut x36] = [Z1; 27];
	let mut x19 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 88);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 88);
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
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 88);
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
			let t23 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t22, 88);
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
			let t32 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t31, 88);
			let t33 = ix_on(t21, t0);
			let t34 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t33, 88);
			let t35 = ix_on(t21, t0);
			let t36 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t35, 88);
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
					let t54 = ic539ad46c1a64814(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t49[j], t50[j], t51[j] as i32);
					t52[j] = t54;
				}
				t47 = core::mem::transmute::<[u32; 16], R<1>>(t52);
			} else {
				t47 = i23753609bf7f5270(l, lid0, t21, x0b, x0i, x5, t24, t46);
			}
			x7 = t47;
			let t55 = ix_on(t21, t0);
			let t56 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t55, 88);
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
					let t63: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t64 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), ((t59[16 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t63, t60[j]);
					t61[j] = t64;
				}
				t57 = core::mem::transmute::<[u32; 16], R<1>>(t61);
			} else {
				t57 = i633422854b9495ab(l, lid0, t21, t56, x0b.wrapping_add(40u64 as usize), x0i, x5);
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
					let t71 = i228e917d454bb2ad(l, lid0, t69, x0b, x0i, x1, x8, x2, x3, x4, t6);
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
				let t74 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t73, 88);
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
				let t84 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t83, 88);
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
						let t100 = ld_u64(x0b as *const u8, t99, 88);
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
					let t109 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t108, 88);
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
							let t116: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t117 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), ((t112[16 + j] as u64) << 32 | t112[j] as u64) as usize as *const u8, t116, t113[j]);
							t114[j] = t117;
						}
						t110 = core::mem::transmute::<[u32; 16], R<1>>(t114);
					} else {
						t110 = i633422854b9495ab(l, lid0, t95, t109, x0b.wrapping_add(40u64 as usize), x0i, x5);
					}
					x12 = t110;
					let t118 = ix_on(t95, t0);
					let t119 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t118, 88);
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
						let t132 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t131, 88);
						let t133 = ix_on(t129, t0);
						let t134 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t133, 88);
						let t135 = ix_on(t129, t0);
						let t136 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t135, 88);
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
					let t149 = ife730ba28caf3409(l, lid0, t95, x0b, x0i, x1, x5, x7);
					x15 = i5605a1ae00724536(l, lid0, t95, t149.as_ptr() as *const u8, 0u32);
					let mut t150 = t95;
					loop {
						let t151: R<1> = R([vcneq_u32(x15[0], t7[0])]);
						t150 = R([vandq_u32(t150[0], t151[0])]);
						if !any(&t150) { break; }
						let mut t152 = Z1;
						let t153: R<1> = R([vandq_u32(t150[0], x9[0])]);
						let mut t154: R<1> = x9;
						if any(&t153) {
							let t155: R<1> = R([vcgeq_u32(x15[0], x11[0])]);
							let t156: R<1> = R([vbicq_u32(t153[0], t155[0])]);
							let mut t157: R<1> = t155;
							if any(&t156) {
								let t158 = ix_on(t156, t0);
								let t159 = ld_u64(x0b as *const u8, t158, 88);
								let t160 = i7bc7563cee853aa9(l, lid0, t156, t159, x10, x15);
								let t161: R<1> = R([vmvnq_u32(t160[0])]);
								t157 = R([vbslq_u32(t156[0], t161[0], t157[0])]);
							}
							t154 = R([vbslq_u32(t153[0], t157[0], t154[0])]);
						}
						let t162: R<1> = R([vandq_u32(t150[0], t154[0])]);
						if any(&t162) {
							t152 = R([vorrq_u32(t152[0], t162[0])]);
						}
						let t163: R<1> = R([vbicq_u32(vandq_u32(t150[0], live[0]), t152[0])]);
						if any(&t163) {
							let t164 = i706a9916185cf5eb(l, lid0, t163, x0b, x0i, x1, x5, x7, x15);
							let t165: R<1> = R([vmvnq_u32(t164[0])]);
							let t166: R<1> = R([vandq_u32(t163[0], t165[0])]);
							if any(&t166) {
								t152 = R([vorrq_u32(t152[0], t166[0])]);
							}
							let t167: R<1> = R([vbicq_u32(vandq_u32(t163[0], live[0]), t152[0])]);
							if any(&t167) {
								let t168: R<1> = R([vcneq_u32(x12[0], t7[0])]);
								let t169: R<1> = R([vandq_u32(t167[0], t168[0])]);
								let mut t170: R<1> = t168;
								if any(&t169) {
									let t171 = ix_on(t169, t0);
									let t172 = ld_u64(x0b as *const u8, t171, 88);
									let t173 = ix_on(t169, t0);
									let t174 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t173, 88);
									let t175 = i3d9ab8f2c7a0d52b(l, lid0, t169, t172, t174, x0b.wrapping_add(40u64 as usize), x0i, x5, x12, x7, x15, x13);
									let t176: R<1> = R([vmvnq_u32(t175[0])]);
									t170 = R([vbslq_u32(t169[0], t176[0], t170[0])]);
								}
								let t177: R<1> = R([vandq_u32(t167[0], t170[0])]);
								if any(&t177) {
									t152 = R([vorrq_u32(t152[0], t177[0])]);
								}
								let t178: R<1> = R([vbicq_u32(vandq_u32(t167[0], live[0]), t152[0])]);
								if any(&t178) {
									let t179: R<1>;
									let t180 = bits(&t178);
									if t180.count_ones() <= 2 {
										let t181 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
										let t182 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
										let t183 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
										let t184 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t185 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
										let mut t186 = [0u32; 16];
										let mut t187 = t180;
										while t187 != 0 {
											let j = t187.trailing_zeros() as usize;
											t187 &= t187 - 1;
											let t188 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t181[j], t182[j], 1i32, ((t183[16 + j] as u64) << 32 | t183[j] as u64) as usize as *const u8, t184[j], t185[j]);
											t186[j] = t188;
										}
										t179 = core::mem::transmute::<[u32; 16], R<1>>(t186);
									} else {
										let t189 = splat(1i32 as u32);
										t179 = i212f76536f2d5c7a(l, lid0, t178, x0b, x0i, x1, x15, t189, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t178[0], t179[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t178[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t178[0])]);
									}
								}
							}
						}
						let t190: R<1> = R([vandq_u32(t150[0], live[0])]);
						let t191 = i5605a1ae00724536(l, lid0, t190, t149.as_ptr() as *const u8, 0u32);
						x15 = R([vbslq_u32(t190[0], t191[0], x15[0])]);
						t150 = R([vandq_u32(t150[0], live[0])]);
					}
					let t192: R<1> = R([vandq_u32(t95[0], live[0])]);
					if any(&t192) {
						let t193: R<1> = R([vcneq_u32(x12[0], t7[0])]);
						let mut t194 = Z1;
						let t195: R<1> = R([vandq_u32(t192[0], t193[0])]);
						let t196: R<1> = R([vbicq_u32(t192[0], t193[0])]);
						if any(&t195) {
							let t197 = i228e917d454bb2ad(l, lid0, t195, x0b, x0i, x1, x12, x2, x3, x4, x6);
							t194 = R([vbslq_u32(t195[0], t197[0], t194[0])]);
						}
						{
							t194 = R([vbslq_u32(t196[0], x6[0], t194[0])]);
						}
						res = R([vbslq_u32(t192[0], t194[0], res[0])]);
						live = R([vbicq_u32(live[0], t192[0])]);
					}
				}
			}
		}
		if any(&live) {
			let t198 = ix_on(live, t0);
			let t199 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t198, 88);
			let t200: R<1>;
			let t201 = bits(&live);
			if t201.count_ones() <= 2 {
				let t202 = core::mem::transmute::<R<2>, [u32; 32]>(t199);
				let t203 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut t204 = [0u32; 16];
				let mut t205 = t201;
				while t205 != 0 {
					let j = t205.trailing_zeros() as usize;
					t205 &= t205 - 1;
					let t206: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t207 = icdb8a3469405e6fc(l, lid0, splat(u32::MAX), ((t202[16 + j] as u64) << 32 | t202[j] as u64) as usize as *const u8, t206, t203[j]);
					t204[j] = t207;
				}
				t200 = core::mem::transmute::<[u32; 16], R<1>>(t204);
			} else {
				t200 = ie2eafda16d6e3230(l, lid0, live, t199, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x16 = t200;
			let t208: R<1> = R([vcneq_u32(x16[0], t7[0])]);
			let t209: R<1> = R([vandq_u32(live[0], t208[0])]);
			if any(&t209) {
				let t210: R<1>;
				let t211 = bits(&t209);
				if t211.count_ones() <= 2 {
					let t212 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
					let mut t213 = [0u32; 16];
					let mut t214 = t211;
					while t214 != 0 {
						let j = t214.trailing_zeros() as usize;
						t214 &= t214 - 1;
						let t215: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t216 = i652e6620f433241a(l, lid0, splat(u32::MAX), t215, t212[j]);
						t213[j] = t216;
					}
					t210 = core::mem::transmute::<[u32; 16], R<1>>(t213);
				} else {
					t210 = i9f7bdbe58f46332b(l, lid0, t209, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x17 = t210;
				let t217: R<1>;
				let t218 = bits(&t209);
				if t218.count_ones() <= 2 {
					let t219 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
					let mut t220 = [0u32; 16];
					let mut t221 = t218;
					while t221 != 0 {
						let j = t221.trailing_zeros() as usize;
						t221 &= t221 - 1;
						let t222: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t223 = i3e0b48153e3edc2e(l, lid0, splat(u32::MAX), t222, t219[j]);
						t220[j] = t223;
					}
					t217 = core::mem::transmute::<[u32; 16], R<1>>(t220);
				} else {
					t217 = i96b5d874534095ab(l, lid0, t209, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x18 = t217;
				let t224: R<1> = R([vcgeq_u32(x17[0], x18[0])]);
				let t225: R<1> = R([vandq_u32(t209[0], t224[0])]);
				{
					res = R([vbslq_u32(t225[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t225[0])]);
				}
				let t226: R<1> = R([vandq_u32(t209[0], live[0])]);
				if any(&t226) {
					let t227 = ix_on(t226, t0);
					let t228 = ld_u64(x0b as *const u8, t227, 88);
					let t229: R<2>;
					let t230 = bits(&t226);
					if t230.count_ones() <= 2 {
						let t231 = core::mem::transmute::<R<2>, [u32; 32]>(t228);
						let t232 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
						let mut t233 = [0u32; 32];
						let mut t234 = t230;
						while t234 != 0 {
							let j = t234.trailing_zeros() as usize;
							t234 &= t234 - 1;
							let t235: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t236 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), ((t231[16 + j] as u64) << 32 | t231[j] as u64) as usize as *const u8, t235, t232[j]);
							let t237: u64 = t236 as usize as u64;
							t233[j] = t237 as u32;
							t233[16 + j] = (t237 >> 32) as u32;
						}
						t229 = core::mem::transmute::<[u32; 32], R<2>>(t233);
					} else {
						t229 = i38b11d8700c3f011(l, lid0, t226, t228, x0b.wrapping_add(40u64 as usize), x0i, x16);
					}
					x19 = t229;
					let t238 = addrs_w(x19, t226);
					x20 = x17;
					let mut t239 = t226;
					loop {
						let t240: R<1> = R([vcltq_u32(x20[0], x18[0])]);
						t239 = R([vandq_u32(t239[0], t240[0])]);
						if !any(&t239) { break; }
						let mut t241 = Z1;
						let t242 = i943a6f4f72106c7f(l, lid0, t239, x0b, x0i, x1, x19, x20);
						let t243: R<1> = R([vmvnq_u32(t242[0])]);
						let t244: R<1> = R([vandq_u32(t239[0], t243[0])]);
						if any(&t244) {
							t241 = R([vorrq_u32(t241[0], t244[0])]);
						}
						let t245: R<1> = R([vbicq_u32(vandq_u32(t239[0], live[0]), t241[0])]);
						if any(&t245) {
							let t246: R<1>;
							let t247 = bits(&t245);
							if t247.count_ones() <= 2 {
								let t248 = core::mem::transmute::<R<2>, [u32; 32]>(x19);
								let t249 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
								let mut t250 = [0u32; 16];
								let mut t251 = t247;
								while t251 != 0 {
									let j = t251.trailing_zeros() as usize;
									t251 &= t251 - 1;
									let t252 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t248[16 + j] as u64) << 32 | t248[j] as u64) as usize as *const u8, t249[j]);
									t250[j] = t252 as u32;
								}
								t246 = core::mem::transmute::<[u32; 16], R<1>>(t250);
							} else {
								t246 = i1c16358baa90b734(l, lid0, t245, x19, x20);
							}
							let t253: R<1>;
							let t254 = bits(&t245);
							if t254.count_ones() <= 2 {
								let t255 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
								let t256 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
								let t257 = core::mem::transmute::<R<1>, [u32; 16]>(t246);
								let t258 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
								let t259 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
								let t260 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
								let mut t261 = [0u32; 16];
								let mut t262 = t254;
								while t262 != 0 {
									let j = t262.trailing_zeros() as usize;
									t262 &= t262 - 1;
									let t263 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t255[j], t256[j], t257[j] as i32, ((t258[16 + j] as u64) << 32 | t258[j] as u64) as usize as *const u8, t259[j], t260[j]);
									t261[j] = t263;
								}
								t253 = core::mem::transmute::<[u32; 16], R<1>>(t261);
							} else {
								t253 = i212f76536f2d5c7a(l, lid0, t245, x0b, x0i, x1, x20, t246, x3, x4, x6);
							}
							x6 = R([vbslq_u32(t245[0], t253[0], x6[0])]);
							if x2 {
								res = R([vbslq_u32(t245[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t245[0])]);
							}
						}
						let t264: R<1> = R([vandq_u32(t239[0], live[0])]);
						let t265 = x20;
						x20 = R([vsubq_u32(x20[0], t264[0])]);
						t239 = R([vandq_u32(t239[0], live[0])]);
					}
					let t266: R<1> = R([vandq_u32(t226[0], live[0])]);
					if any(&t266) {
						res = R([vbslq_u32(t266[0], x6[0], res[0])]);
						live = R([vbicq_u32(live[0], t266[0])]);
					}
				}
			}
			if any(&live) {
				let t267: R<1>;
				let t268 = bits(&live);
				if t268.count_ones() <= 2 {
					let mut t269 = [0u32; 16];
					let mut t270 = t268;
					while t270 != 0 {
						let j = t270.trailing_zeros() as usize;
						t270 &= t270 - 1;
						let t271: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t272 = ic95fc8ed205069ce(l, lid0, splat(u32::MAX), t271);
						t269[j] = if t272 { u32::MAX } else { 0 };
					}
					t267 = core::mem::transmute::<[u32; 16], R<1>>(t269);
				} else {
					t267 = i8e38b58981893d2e(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t273: R<1> = R([vmvnq_u32(t267[0])]);
				let t274: R<1> = R([vandq_u32(live[0], t273[0])]);
				{
					res = R([vbslq_u32(t274[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t274[0])]);
				}
				if any(&live) {
					let t275 = ix_on(live, t0);
					let t276 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t275, 88);
					let t277: R<1>;
					let t278 = bits(&live);
					if t278.count_ones() <= 2 {
						let t279 = core::mem::transmute::<R<2>, [u32; 32]>(t276);
						let t280 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t281 = [0u32; 16];
						let mut t282 = t278;
						while t282 != 0 {
							let j = t282.trailing_zeros() as usize;
							t282 &= t282 - 1;
							let t283 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t279[16 + j] as u64) << 32 | t279[j] as u64) as usize as *const u8, t280[j], 2u32);
							t281[j] = t283;
						}
						t277 = core::mem::transmute::<[u32; 16], R<1>>(t281);
					} else {
						t277 = i5fc9e3d704c246fd(l, lid0, live, t276, x5, 2u32);
					}
					x21 = R([vbslq_u32(live[0], t277[0], x21[0])]);
					let t284 = ix_on(live, t0);
					let t285 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t284, 88);
					let t286: R<1>;
					let t287 = bits(&live);
					if t287.count_ones() <= 2 {
						let t288 = core::mem::transmute::<R<2>, [u32; 32]>(t285);
						let t289 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
						let mut t290 = [0u32; 16];
						let mut t291 = t287;
						while t291 != 0 {
							let j = t291.trailing_zeros() as usize;
							t291 &= t291 - 1;
							let t292 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t288[16 + j] as u64) << 32 | t288[j] as u64) as usize as *const u8, t289[j], 3u32);
							t290[j] = t292;
						}
						t286 = core::mem::transmute::<[u32; 16], R<1>>(t290);
					} else {
						t286 = i5fc9e3d704c246fd(l, lid0, live, t285, x5, 3u32);
					}
					x22 = t286;
					let t293 = ix_on(live, t0);
					let t294 = ld_u64(x0b as *const u8, t293, 88);
					let t295: R<1>;
					let t296 = bits(&live);
					if t296.count_ones() <= 2 {
						let t297 = core::mem::transmute::<R<2>, [u32; 32]>(t294);
						let t298 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
						let mut t299 = [0u32; 16];
						let mut t300 = t296;
						while t300 != 0 {
							let j = t300.trailing_zeros() as usize;
							t300 &= t300 - 1;
							let t301 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t297[16 + j] as u64) << 32 | t297[j] as u64) as usize as *const u8, t298[j]);
							t299[j] = vgetq_lane_u32::<0>(t301[0]);
						}
						t295 = core::mem::transmute::<[u32; 16], R<1>>(t299);
					} else {
						t295 = i1076c85d08a18ff8(l, lid0, live, t294, x21);
					}
					x23 = t295;
					let t302 = ix_on(live, t0);
					let t303 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t302, 88);
					let t304: R<1>;
					let t305 = bits(&live);
					if t305.count_ones() <= 2 {
						let t306 = core::mem::transmute::<R<2>, [u32; 32]>(t303);
						let t307 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
						let mut t308 = [0u32; 16];
						let mut t309 = t305;
						while t309 != 0 {
							let j = t309.trailing_zeros() as usize;
							t309 &= t309 - 1;
							let t310 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t306[16 + j] as u64) << 32 | t306[j] as u64) as usize as *const u8, t307[j]);
							t308[j] = if t310 { u32::MAX } else { 0 };
						}
						t304 = core::mem::transmute::<[u32; 16], R<1>>(t308);
					} else {
						t304 = i9b718872bf565273(l, lid0, live, t303, x1);
					}
					let mut t311 = Z1;
					let t312: R<1> = R([vandq_u32(live[0], t304[0])]);
					let t313: R<1> = R([vbicq_u32(live[0], t304[0])]);
					{
						let t314 = splat((-1i32) as u32);
						t311 = R([vbslq_u32(t312[0], t314[0], t311[0])]);
					}
					{
						let t315 = splat(1i32 as u32);
						t311 = R([vbslq_u32(t313[0], t315[0], t311[0])]);
					}
					x24 = t311;
					let t316: R<1>;
					let t317 = bits(&live);
					if t317.count_ones() <= 2 {
						let mut t318 = [0u32; 16];
						let mut t319 = t317;
						while t319 != 0 {
							let j = t319.trailing_zeros() as usize;
							t319 &= t319 - 1;
							let t320 = i01089102cb6f5ae7(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)));
							t318[j] = vgetq_lane_u32::<0>(t320[0]);
						}
						t316 = core::mem::transmute::<[u32; 16], R<1>>(t318);
					} else {
						t316 = ib4d838bf73f2190d(l, lid0, live, x0b, x0i);
					}
					x25 = R([vbslq_u32(live[0], t316[0], x25[0])]);
					let t321: R<1>;
					let t322 = bits(&live);
					if t322.count_ones() <= 2 {
						let t323 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
						let t324 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
						let mut t325 = [0u32; 16];
						let mut t326 = t322;
						while t326 != 0 {
							let j = t326.trailing_zeros() as usize;
							t326 &= t326 - 1;
							let t327: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t328 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t327, t323[j] as i32, t324[j] != 0);
							t325[j] = if t328 { u32::MAX } else { 0 };
						}
						t321 = core::mem::transmute::<[u32; 16], R<1>>(t325);
					} else {
						t321 = i88ad238efce0cfa7(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x24, x25);
					}
					x26 = t321;
					let t329: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
					let t330: R<1>;
					let t331 = bits(&live);
					if t331.count_ones() <= 2 {
						let t332 = core::mem::transmute::<R<1>, [u32; 16]>(t329);
						let t333 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
						let mut t334 = [0u32; 16];
						let mut t335 = t331;
						while t335 != 0 {
							let j = t335.trailing_zeros() as usize;
							t335 &= t335 - 1;
							let t336: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t337 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t336, t332[j] as i32, t333[j] != 0);
							t334[j] = if t337 { u32::MAX } else { 0 };
						}
						t330 = core::mem::transmute::<[u32; 16], R<1>>(t334);
					} else {
						t330 = i88ad238efce0cfa7(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t329, x25);
					}
					x27 = t330;
					let t338: R<1> = R([vceqq_u32(x22[0], t7[0])]);
					let t339: R<1> = R([vandq_u32(live[0], t338[0])]);
					if any(&t339) {
						let t340: R<1> = R([vceqq_u32(x21[0], t7[0])]);
						let t341: R<1> = R([vmvnq_u32(x27[0])]);
						let t342: R<1> = R([vorrq_u32(t340[0], t341[0])]);
						let t343: R<1> = R([vandq_u32(t339[0], t342[0])]);
						{
							res = R([vbslq_u32(t343[0], t6[0], res[0])]);
							live = R([vbicq_u32(live[0], t343[0])]);
						}
						let t344: R<1> = R([vandq_u32(t339[0], live[0])]);
						if any(&t344) {
							let t345 = ix_on(t344, t0);
							let t346 = ld_u64(x0b as *const u8, t345, 88);
							let t347 = i3eb5ce835ddec95b(l, lid0, t344, t346, x21);
							x29 = i5605a1ae00724536(l, lid0, t344, t347.as_ptr() as *const u8, 0u32);
							let mut t348 = t344;
							loop {
								let t349: R<1> = R([vcneq_u32(x29[0], t7[0])]);
								t348 = R([vandq_u32(t348[0], t349[0])]);
								if !any(&t348) { break; }
								let mut t350 = Z1;
								let t351 = i706a9916185cf5eb(l, lid0, t348, x0b, x0i, x1, x5, x21, x29);
								let t352: R<1> = R([vmvnq_u32(t351[0])]);
								let t353: R<1> = R([vbicq_u32(t348[0], t352[0])]);
								let mut t354: R<1> = t352;
								if any(&t353) {
									let t355 = i8a5ef8573d8f9e52(l, lid0, t353, x0b, x0i, x1, x5, x29, -1i32);
									let t356: R<1> = R([vmvnq_u32(t355[0])]);
									t354 = R([vbslq_u32(t353[0], t356[0], t354[0])]);
								}
								let t357: R<1> = R([vandq_u32(t348[0], t354[0])]);
								if any(&t357) {
									t350 = R([vorrq_u32(t350[0], t357[0])]);
								}
								let t358: R<1> = R([vbicq_u32(vandq_u32(t348[0], live[0]), t350[0])]);
								if any(&t358) {
									let t359: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
									let t360: R<1>;
									let t361 = bits(&t358);
									if t361.count_ones() <= 2 {
										let t362 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
										let t363 = core::mem::transmute::<R<1>, [u32; 16]>(x29);
										let t364 = core::mem::transmute::<R<1>, [u32; 16]>(t359);
										let t365 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
										let t366 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t367 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
										let mut t368 = [0u32; 16];
										let mut t369 = t361;
										while t369 != 0 {
											let j = t369.trailing_zeros() as usize;
											t369 &= t369 - 1;
											let t370 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t362[j], t363[j], t364[j] as i32, ((t365[16 + j] as u64) << 32 | t365[j] as u64) as usize as *const u8, t366[j], t367[j]);
											t368[j] = t370;
										}
										t360 = core::mem::transmute::<[u32; 16], R<1>>(t368);
									} else {
										t360 = i212f76536f2d5c7a(l, lid0, t358, x0b, x0i, x1, x29, t359, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t358[0], t360[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t358[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t358[0])]);
									}
								}
								let t371: R<1> = R([vandq_u32(t348[0], live[0])]);
								let t372 = i5605a1ae00724536(l, lid0, t371, t347.as_ptr() as *const u8, 0u32);
								x29 = R([vbslq_u32(t371[0], t372[0], x29[0])]);
								t348 = R([vandq_u32(t348[0], live[0])]);
							}
							let t373: R<1> = R([vandq_u32(t344[0], live[0])]);
							if any(&t373) {
								res = R([vbslq_u32(t373[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t373[0])]);
							}
						}
					}
					if any(&live) {
						x30 = R([vbslq_u32(live[0], x23[0], x30[0])]);
						let mut t374 = Z1;
						let t375: R<1> = R([vandq_u32(live[0], x26[0])]);
						let t376: R<1> = R([vbicq_u32(live[0], x26[0])]);
						if any(&t375) {
							let t377 = ix_on(t375, t0);
							let t378 = ld_u64(x0b as *const u8, t377, 88);
							let t379: R<1>;
							let t380 = bits(&t375);
							if t380.count_ones() <= 2 {
								let t381 = core::mem::transmute::<R<2>, [u32; 32]>(t378);
								let t382 = core::mem::transmute::<R<1>, [u32; 16]>(x22);
								let mut t383 = [0u32; 16];
								let mut t384 = t380;
								while t384 != 0 {
									let j = t384.trailing_zeros() as usize;
									t384 &= t384 - 1;
									let t385 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t381[16 + j] as u64) << 32 | t381[j] as u64) as usize as *const u8, t382[j]);
									t383[j] = vgetq_lane_u32::<0>(t385[0]);
								}
								t379 = core::mem::transmute::<[u32; 16], R<1>>(t383);
							} else {
								t379 = i1076c85d08a18ff8(l, lid0, t375, t378, x22);
							}
							t374 = R([vbslq_u32(t375[0], t379[0], t374[0])]);
						}
						{
							t374 = R([vbslq_u32(t376[0], x23[0], t374[0])]);
						}
						x31 = R([vbslq_u32(live[0], t374[0], x31[0])]);
						let mut t386 = live;
						loop {
							let t387: R<1> = R([vcltq_u32(x30[0], x31[0])]);
							t386 = R([vandq_u32(t386[0], t387[0])]);
							if !any(&t386) { break; }
							let mut t388 = Z1;
							let t389 = ix_on(t386, t0);
							let t390 = ld_u64(x0b as *const u8, t389, 88);
							let t391 = i7bc7563cee853aa9(l, lid0, t386, t390, x22, x30);
							let t392: R<1> = R([vmvnq_u32(t391[0])]);
							let t393: R<1> = R([vbicq_u32(t386[0], t392[0])]);
							let mut t394: R<1> = t392;
							if any(&t393) {
								let t395 = i706a9916185cf5eb(l, lid0, t393, x0b, x0i, x1, x5, x22, x30);
								let t396: R<1> = R([vmvnq_u32(t395[0])]);
								t394 = R([vbslq_u32(t393[0], t396[0], t394[0])]);
							}
							let t397: R<1> = R([vbicq_u32(t386[0], t394[0])]);
							let mut t398: R<1> = t394;
							if any(&t397) {
								let t399 = i8a5ef8573d8f9e52(l, lid0, t397, x0b, x0i, x1, x5, x30, 1i32);
								let t400: R<1> = R([vmvnq_u32(t399[0])]);
								t398 = R([vbslq_u32(t397[0], t400[0], t398[0])]);
							}
							let t401: R<1> = R([vandq_u32(t386[0], t398[0])]);
							if any(&t401) {
								t388 = R([vorrq_u32(t388[0], t401[0])]);
							}
							let t402: R<1> = R([vbicq_u32(vandq_u32(t386[0], live[0]), t388[0])]);
							if any(&t402) {
								let t403: R<1>;
								let t404 = bits(&t402);
								if t404.count_ones() <= 2 {
									let t405 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
									let t406 = core::mem::transmute::<R<1>, [u32; 16]>(x30);
									let t407 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
									let t408 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
									let t409 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t410 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
									let mut t411 = [0u32; 16];
									let mut t412 = t404;
									while t412 != 0 {
										let j = t412.trailing_zeros() as usize;
										t412 &= t412 - 1;
										let t413 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t405[j], t406[j], t407[j] as i32, ((t408[16 + j] as u64) << 32 | t408[j] as u64) as usize as *const u8, t409[j], t410[j]);
										t411[j] = t413;
									}
									t403 = core::mem::transmute::<[u32; 16], R<1>>(t411);
								} else {
									t403 = i212f76536f2d5c7a(l, lid0, t402, x0b, x0i, x1, x30, x24, x3, x4, x6);
								}
								x6 = R([vbslq_u32(t402[0], t403[0], x6[0])]);
								if x2 {
									res = R([vbslq_u32(t402[0], x6[0], res[0])]);
									live = R([vbicq_u32(live[0], t402[0])]);
								}
							}
							let t414: R<1> = R([vandq_u32(t386[0], live[0])]);
							let t415 = x30;
							x30 = R([vsubq_u32(x30[0], t414[0])]);
							t386 = R([vandq_u32(t386[0], live[0])]);
						}
						if any(&live) {
							let t416: R<1> = R([vceqq_u32(x21[0], t7[0])]);
							let t417: R<1> = R([vmvnq_u32(x27[0])]);
							let t418: R<1> = R([vorrq_u32(t416[0], t417[0])]);
							let t419: R<1> = R([vandq_u32(live[0], t418[0])]);
							{
								res = R([vbslq_u32(t419[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t419[0])]);
							}
							if any(&live) {
								x32 = R([vbslq_u32(live[0], x22[0], x32[0])]);
								let mut t420 = live;
								loop {
									let t421: R<1> = R([vcneq_u32(x32[0], t7[0])]);
									let t422: R<1> = R([vcneq_u32(x32[0], x21[0])]);
									let t423: R<1> = R([vandq_u32(t421[0], t422[0])]);
									t420 = R([vandq_u32(t420[0], t423[0])]);
									if !any(&t420) { break; }
									let t424 = ix_on(t420, t0);
									let t425 = ld_u64(x0b as *const u8, t424, 88);
									let t426 = i134db8613b1ab0de(l, lid0, t420, t425, x32);
									let t427 = iota(0u32);
									let t428 = ix_on(t420, t427);
									let t429 = ld_u32((t426.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t428, 80);
									x32 = R([vbslq_u32(t420[0], t429[0], x32[0])]);
								}
								let t430: R<1> = R([vceqq_u32(x32[0], x21[0])]);
								let t431: R<1> = R([vandq_u32(live[0], t430[0])]);
								if any(&t431) {
									x32 = x22;
									let mut t432 = t431;
									loop {
										let t433: R<1> = R([vcneq_u32(x32[0], x21[0])]);
										t432 = R([vandq_u32(t432[0], t433[0])]);
										if !any(&t432) { break; }
										let mut t434 = Z1;
										let t435 = ix_on(t432, t0);
										let t436 = ld_u64(x0b as *const u8, t435, 88);
										let t437 = i134db8613b1ab0de(l, lid0, t432, t436, x32);
										x34 = 0u32;
										let t438: R<1>;
										let t439 = bits(&t432);
										if t439.count_ones() <= 2 {
											let mut t440 = [0u32; 16];
											let mut t441 = t439;
											while t441 != 0 {
												let j = t441.trailing_zeros() as usize;
												t441 &= t441 - 1;
												let t442: *const u8 = ((t437.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t443 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t442);
												t440[j] = t443;
											}
											t438 = core::mem::transmute::<[u32; 16], R<1>>(t440);
										} else {
											t438 = i042de1e4b481dca5(l, lid0, t432, t437.as_ptr() as *const u8, 0u32);
										}
										x35 = t438;
										let mut t444 = t432;
										loop {
											let t445 = splat(x34);
											let t446: R<1> = R([vcltq_u32(t445[0], x35[0])]);
											t444 = R([vandq_u32(t444[0], t446[0])]);
											if !any(&t444) { break; }
											let mut t447 = Z1;
											let t448 = ix_on(t444, t0);
											let t449 = ld_u64(x0b as *const u8, t448, 88);
											let t450 = splat(x34);
											x36 = i153c5dcbe3832841(l, lid0, t444, t449, t437.as_ptr() as *const u8, 0u32, t450);
											let t451: R<1> = R([vceqq_u32(x36[0], t7[0])]);
											let t452: R<1> = R([vcgeq_u32(x36[0], x23[0])]);
											let t453: R<1> = R([vorrq_u32(t451[0], t452[0])]);
											let t454: R<1> = R([vbicq_u32(t444[0], t453[0])]);
											let mut t455: R<1> = t453;
											if any(&t454) {
												let t456 = ix_on(t454, t0);
												let t457 = ld_u64(x0b as *const u8, t456, 88);
												let t458 = iota(0u32);
												let t459 = ix_on(t454, t458);
												let t460 = ld_u32((t437.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t459, 80);
												let t461 = i7bc7563cee853aa9(l, lid0, t454, t457, t460, x36);
												let t462: R<1> = R([vmvnq_u32(t461[0])]);
												t455 = R([vbslq_u32(t454[0], t462[0], t455[0])]);
											}
											let t463: R<1> = R([vbicq_u32(t444[0], t455[0])]);
											let mut t464: R<1> = t455;
											if any(&t463) {
												let t465 = i706a9916185cf5eb(l, lid0, t463, x0b, x0i, x1, x5, x21, x36);
												let t466: R<1> = R([vmvnq_u32(t465[0])]);
												t464 = R([vbslq_u32(t463[0], t466[0], t464[0])]);
											}
											let t467: R<1> = R([vbicq_u32(t444[0], t464[0])]);
											let mut t468: R<1> = t464;
											if any(&t467) {
												let t469 = i8a5ef8573d8f9e52(l, lid0, t467, x0b, x0i, x1, x5, x36, -1i32);
												let t470: R<1> = R([vmvnq_u32(t469[0])]);
												t468 = R([vbslq_u32(t467[0], t470[0], t468[0])]);
											}
											let t471: R<1> = R([vandq_u32(t444[0], t468[0])]);
											if any(&t471) {
												t447 = R([vorrq_u32(t447[0], t471[0])]);
											}
											let t472: R<1> = R([vbicq_u32(vandq_u32(t444[0], live[0]), t447[0])]);
											if any(&t472) {
												let t473: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
												let t474: R<1>;
												let t475 = bits(&t472);
												if t475.count_ones() <= 2 {
													let t476 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
													let t477 = core::mem::transmute::<R<1>, [u32; 16]>(x36);
													let t478 = core::mem::transmute::<R<1>, [u32; 16]>(t473);
													let t479 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
													let t480 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
													let t481 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
													let mut t482 = [0u32; 16];
													let mut t483 = t475;
													while t483 != 0 {
														let j = t483.trailing_zeros() as usize;
														t483 &= t483 - 1;
														let t484 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t476[j], t477[j], t478[j] as i32, ((t479[16 + j] as u64) << 32 | t479[j] as u64) as usize as *const u8, t480[j], t481[j]);
														t482[j] = t484;
													}
													t474 = core::mem::transmute::<[u32; 16], R<1>>(t482);
												} else {
													t474 = i212f76536f2d5c7a(l, lid0, t472, x0b, x0i, x1, x36, t473, x3, x4, x6);
												}
												x6 = R([vbslq_u32(t472[0], t474[0], x6[0])]);
												if x2 {
													res = R([vbslq_u32(t472[0], x6[0], res[0])]);
													live = R([vbicq_u32(live[0], t472[0])]);
												}
											}
											let t485: R<1> = R([vandq_u32(t444[0], live[0])]);
											let t486 = x34;
											x34 = x34.wrapping_add(1u32);
											t444 = R([vandq_u32(t444[0], live[0])]);
										}
										let t487: R<1> = R([vbicq_u32(vandq_u32(t432[0], live[0]), t434[0])]);
										if any(&t487) {
											let t488 = iota(0u32);
											let t489 = ix_on(t487, t488);
											let t490 = ld_u32((t437.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t489, 80);
											x32 = R([vbslq_u32(t487[0], t490[0], x32[0])]);
										}
										let t491: R<1> = R([vandq_u32(t432[0], live[0])]);
										t432 = R([vandq_u32(t432[0], live[0])]);
									}
									let t492: R<1> = R([vandq_u32(t431[0], live[0])]);
									if any(&t492) {
										res = R([vbslq_u32(t492[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t492[0])]);
									}
								}
								if any(&live) {
									x37 = 0u32;
									let mut t493 = live;
									loop {
										let t494 = splat(x37);
										let t495: R<1> = R([vcltq_u32(t494[0], x23[0])]);
										t493 = R([vandq_u32(t493[0], t495[0])]);
										if !any(&t493) { break; }
										let mut t496 = Z1;
										let t497 = ix_on(t493, t0);
										let t498 = ld_u64(x0b as *const u8, t497, 88);
										let t499 = splat(x37);
										let t500 = i7bc7563cee853aa9(l, lid0, t493, t498, x21, t499);
										let t501: R<1> = R([vmvnq_u32(t500[0])]);
										let t502: R<1> = R([vbicq_u32(t493[0], t501[0])]);
										let mut t503: R<1> = t501;
										if any(&t502) {
											let t504 = ix_on(t502, t0);
											let t505 = ld_u64(x0b as *const u8, t504, 88);
											let t506 = splat(x37);
											let t507 = i7bc7563cee853aa9(l, lid0, t502, t505, x22, t506);
											t503 = R([vbslq_u32(t502[0], t507[0], t503[0])]);
										}
										let t508: R<1> = R([vbicq_u32(t493[0], t503[0])]);
										let mut t509: R<1> = t503;
										if any(&t508) {
											let t510 = splat(x37);
											let t511 = i706a9916185cf5eb(l, lid0, t508, x0b, x0i, x1, x5, x21, t510);
											let t512: R<1> = R([vmvnq_u32(t511[0])]);
											t509 = R([vbslq_u32(t508[0], t512[0], t509[0])]);
										}
										let t513: R<1> = R([vbicq_u32(t493[0], t509[0])]);
										let mut t514: R<1> = t509;
										if any(&t513) {
											let t515 = splat(x37);
											let t516 = i8a5ef8573d8f9e52(l, lid0, t513, x0b, x0i, x1, x5, t515, -1i32);
											let t517: R<1> = R([vmvnq_u32(t516[0])]);
											t514 = R([vbslq_u32(t513[0], t517[0], t514[0])]);
										}
										let t518: R<1> = R([vandq_u32(t493[0], t514[0])]);
										if any(&t518) {
											t496 = R([vorrq_u32(t496[0], t518[0])]);
										}
										let t519: R<1> = R([vbicq_u32(vandq_u32(t493[0], live[0]), t496[0])]);
										if any(&t519) {
											let t520: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
											let t521: R<1>;
											let t522 = bits(&t519);
											if t522.count_ones() <= 2 {
												let t523 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
												let t524 = core::mem::transmute::<R<1>, [u32; 16]>(t520);
												let t525 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
												let t526 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
												let t527 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
												let mut t528 = [0u32; 16];
												let mut t529 = t522;
												while t529 != 0 {
													let j = t529.trailing_zeros() as usize;
													t529 &= t529 - 1;
													let t530 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t523[j], x37, t524[j] as i32, ((t525[16 + j] as u64) << 32 | t525[j] as u64) as usize as *const u8, t526[j], t527[j]);
													t528[j] = t530;
												}
												t521 = core::mem::transmute::<[u32; 16], R<1>>(t528);
											} else {
												let t531 = splat(x37);
												t521 = i212f76536f2d5c7a(l, lid0, t519, x0b, x0i, x1, t531, t520, x3, x4, x6);
											}
											x6 = R([vbslq_u32(t519[0], t521[0], x6[0])]);
											if x2 {
												res = R([vbslq_u32(t519[0], x6[0], res[0])]);
												live = R([vbicq_u32(live[0], t519[0])]);
											}
										}
										let t532: R<1> = R([vandq_u32(t493[0], live[0])]);
										let t533 = x37;
										x37 = x37.wrapping_add(1u32);
										t493 = R([vandq_u32(t493[0], live[0])]);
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

/// `rr_leaf`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c74771390034355(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ibfe5968a097745a0(l, lid0, live, x0, x1);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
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
				let t8 = i83c2795d7adc6a05(l, lid0, splat(u32::MAX), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t4 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			t4 = i83c2795d7adc6a05(l, lid0, t2, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
		}
		let t9 = splat(4294967295u32);
		let t10: R<1> = R([vceqq_u32(t4[0], t9[0])]);
		t3 = R([vbslq_u32(t2[0], t10[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `house_hash_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8cb10c5fd6dfe133(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x15 = [[0u8; 32]; 16];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x17: u32 = 0;
	let mut x18: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x13, mut x14, mut x16] = [Z1; 3];
	let mut x12 = Z2;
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
		x11 = id6cb6480bc2e3961(l, lid0, live, arg1, arg0, arg2);
		let t11 = idb16c44b2d552bb4(l, lid0, live, x11);
		let t12 = splat(t11);
		let t13: R<1> = R([vcgeq_u32(t0[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		{
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		if any(&live) {
			let t15 = splat64(x11 as usize as u64);
			let t16 = Z1;
			let t17 = ida10d64194e4ab8c(l, lid0, live, t15, t0, t16);
			let t18: R<1> = R([t17[0]]);
			let t19 = splat64(arg0 as usize as u64);
			x12 = i24e21c856eda1733(l, lid0, live, t19, t18);
			let t20 = addrs_w(x12, live);
			let t21 = splat64(x11 as usize as u64);
			let t22 = splat(1u32);
			let t23 = ida10d64194e4ab8c(l, lid0, live, t21, t0, t22);
			x13 = R([t23[0]]);
			let t24 = splat64(x11 as usize as u64);
			let t25 = splat(2u32);
			let t26 = ida10d64194e4ab8c(l, lid0, live, t24, t0, t25);
			x14 = R([t26[0]]);
			let t27 = core::mem::transmute::<R<1>, [u32; 16]>(live);
			for j in 0..16 { if t27[j] != 0 { core::ptr::write_bytes(((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *mut u8, 0, 32); } }
			let t28 = splat(1779033703u32);
			let t29 = iota(0u32);
			let t30 = words1(t29);
			stj_u32(live, t28, |j| ((x15.as_mut_ptr() as *const u8) as *mut u8).add(t30[j] as usize * 32));
			let t31 = splat(3144134277u32);
			let t32 = words1(t29);
			stj_u32(live, t31, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t32[j] as usize * 32));
			let t33 = splat(1013904242u32);
			let t34 = words1(t29);
			stj_u32(live, t33, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t34[j] as usize * 32));
			let t35 = splat(2773480762u32);
			let t36 = words1(t29);
			stj_u32(live, t35, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t36[j] as usize * 32));
			let t37 = splat(1359893119u32);
			let t38 = words1(t29);
			stj_u32(live, t37, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t38[j] as usize * 32));
			let t39 = splat(2600822924u32);
			let t40 = words1(t29);
			stj_u32(live, t39, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u8).add(t40[j] as usize * 32));
			let t41 = splat(528734635u32);
			let t42 = words1(t29);
			stj_u32(live, t41, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t42[j] as usize * 32));
			let t43 = splat(1541459225u32);
			let t44 = words1(t29);
			stj_u32(live, t43, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u8).add(t44[j] as usize * 32));
			let t45 = splat(9u32);
			let t46: R<1> = R([vaddq_u32(x14[0], t45[0])]);
			let t47 = splat(63u32);
			let t48: R<1> = R([vaddq_u32(t46[0], t47[0])]);
			x16 = R([vshlq_u32(t48[0], vdupq_n_s32(-6))]);
			x17 = 0u32;
			let mut t49 = live;
			loop {
				let t50 = splat(x17);
				let t51: R<1> = R([vcltq_u32(t50[0], x16[0])]);
				t49 = R([vandq_u32(t49[0], t51[0])]);
				if !any(&t49) { break; }
				let t52 = bits(&t49);
				if t52.count_ones() <= 2 {
					let t53 = core::mem::transmute::<R<2>, [u32; 32]>(x12);
					let t54 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
					let t55 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
					let mut t56 = t52;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57: *const u8 = ((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						if797aa93273647d8(l, lid0, t57, ((t53[16 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, t54[j], t55[j], x17);
					}
				} else {
					ieac529df256aa0ed(l, lid0, t49, x15.as_mut_ptr() as *const u8, 0u32, x12, x13, x14, x17);
				}
				let t58: R<1> = R([vandq_u32(t49[0], live[0])]);
				let t59 = x17;
				x17 = x17.wrapping_add(1u32);
			}
			x18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x19 = 0u32;
			loop {
				if !(x19 < 8u32) { break; }
				x20 = 0u32;
				loop {
					if !(x20 < 4u32) { break; }
					let t60 = ix_on(live, t29);
					let t61 = ld_u32((x15.as_mut_ptr() as *const u8).wrapping_add((x19 as u64).wrapping_mul(4u64) as usize) as *const u8, t60, 32);
					let t62: R<1> = R([vshlq_u32(t61[0], vnegq_s32(vdupq_n_s32((24u32.wrapping_sub(8u32.wrapping_mul(x20)) & 31) as i32)))]);
					let t63: R<1> = R([vandq_u32(t62[0], vdupq_n_u32(255))]);
					let t64: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(4u32.wrapping_mul(x19)).wrapping_add(x20)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
					let t65 = words1(t64);
					stj_u8(live, t63, |j| (x18 as *mut u8).add(t65[j] as usize * 1));
					let t66 = x20;
					x20 = x20.wrapping_add(1u32);
				}
				let t67 = x19;
				x19 = x19.wrapping_add(1u32);
			}
		}
	}
}

/// `consolidate_encplan_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ce1e6db72af87c0(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_100: u32 = 0;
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
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		let t8: u32;
		if ((x9_100) != (0u32)) {
			t8 = 1u32;
		} else {
			t8 = 0u32;
		}
		t7 = t8;
	}
	res = t7;
	return res;
}

/// `order_fences_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8d88ab761830e461(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_112: u32 = 0;
	let mut x6_136: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ic2162f4df4cdfd21(l, lid0, live, arg0, x1, x2);
	x6_112 = (t0.as_ptr().wrapping_add(112) as *const u32).read_unaligned();
	x6_136 = (t0.as_ptr().wrapping_add(136) as *const bool).read_unaligned();
	x7 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_136 {
		t1 = 0u32;
	} else {
		t1 = x6_112;
	}
	res = t1;
	return res;
}

/// `layer_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8da124ecc0d6ebc5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a1: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a5: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	i64eda2be7e4e2e2d(l, lid0, live, a0, 1u32);
	if a1 {
		let t0 = splat(a3);
		let t1: R<1> = R([vsubq_u32(x1[0], t0[0])]);
		let t2 = splat64(a2 as usize as u64);
		res = ida10d64194e4ab8c(l, lid0, live, t2, t1, x2);
		return res;
	}
	if ((a4) == (((0u64) as u64 as usize as *const u8))) {
		let t3 = splat64(a2 as usize as u64);
		res = ibc61fadce402ebef(l, lid0, live, t3, x1, x2);
		return res;
	}
	let t4: i64;
	if ((a5) == (2u32)) {
		let t5 = splat(a3);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7 = splat64(a4 as usize as u64);
		let t8 = i6ad52e982079a00c(l, lid0, live, t7, t6, x2);
		let t9 = (bits(&live).trailing_zeros() as usize).min(15);
		let t10 = core::mem::transmute::<R<2>, [u32; 32]>(t8);
		t4 = { let j = t9; (((t10[16 + j] as u64) << 32 | t10[j] as u64) as i64) };
	} else {
		let t11 = splat(a3);
		let t12: R<1> = R([vsubq_u32(x1[0], t11[0])]);
		let t13 = splat64(a4 as usize as u64);
		let t14 = i1cdefd69e402f11b(l, lid0, live, t13, t12, x2);
		let t15 = (bits(&live).trailing_zeros() as usize).min(15);
		let t16 = core::mem::transmute::<R<2>, [u32; 32]>(t14);
		t4 = { let j = t15; (((t16[16 + j] as u64) << 32 | t16[j] as u64) as i64) };
	}
	res = splat64(t4 as u64);
	return res;
}

/// `wv_refuse`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8dc886d8eb193ee0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg5: *const u8, x2: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = ic79e5f9823173c29(l, lid0, live, x0.wrapping_add(324usize), 0u32, x2);
	(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | x2);
}

/// `k0_pass_count_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8dcf222387751c9a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ib9ef19a143871f0d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib9ef19a143871f0d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `fx_inputs`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e38b58981893d2e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t1, 88);
	let t3 = splat(1u32);
	let t4: R<1> = R([vcleq_u32(t2[0], t3[0])]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t5, 88);
	let t7 = splat(2u32);
	let t8: R<1> = R([vceqq_u32(t6[0], t7[0])]);
	res = R([vorrq_u32(t4[0], t8[0])]);
	return res;
}

/// `ukl_atomic_max`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e6f4c4acc0c6d63(l: &Launch, lid0: u32, k: R<1>, arg5_x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 16];
	for r in 0..1 { vst1q_u32(t0.as_mut_ptr().add(16 * r), live[r]); }
	let mut t1 = [0u32; 16];
	for j in 0..16 { if t0[j] != 0 { t1[j] = AtomicU32::from_ptr(arg5_x0 as *mut u32).fetch_max(x1, Relaxed); } }
	res = R([vld1q_u32(t1.as_ptr().add(0))]);
	return res;
}

/// `enc_bits`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e8c8f05a0dfba13(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i5923df5ac12442c6(l, lid0, live, x0);
	res = 64u32.wrapping_sub(t0);
	return res;
}

/// `layer_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ead7d10145e55ad(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t1, 184);
	i08f10f040bc01b3c(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t3, 184);
	let t5: R<1> = R([vtstq_u32(t4[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7 = ix_on(t6, t0);
		let t8 = ld_u64(x0b as *const u8, t7, 184);
		let t9 = ix_on(t6, t0);
		let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 184);
		let t11: R<1> = R([vsubq_u32(x1[0], t10[0])]);
		let t12: R<2>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 32]>(t8);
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
			t12 = ida10d64194e4ab8c(l, lid0, t6, t8, t11, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t6[0], t12[r], res[r])));
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t21, 184);
		let t23 = eq64(t22, splat64(0u64));
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = ix_on(t24, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 184);
			let t27: R<2>;
			let t28 = bits(&t24);
			if t28.count_ones() <= 2 {
				let t29 = core::mem::transmute::<R<2>, [u32; 32]>(t26);
				let t30 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t32 = [0u32; 32];
				let mut t33 = t28;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t29[16 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j]);
					t32[j] = vgetq_lane_u32::<0>(t34[0]);
					t32[16 + j] = vgetq_lane_u32::<0>(t34[1]);
				}
				t27 = core::mem::transmute::<[u32; 32], R<2>>(t32);
			} else {
				t27 = ifcc406ae282bdf4e(l, lid0, t24, t26, x1, x2);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t24[0], t27[r], res[r])));
			live = R([vbicq_u32(live[0], t24[0])]);
		}
		if any(&live) {
			let t35 = ix_on(live, t0);
			let t36 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t35, 184);
			let t37 = splat(2u32);
			let t38: R<1> = R([vceqq_u32(t36[0], t37[0])]);
			let mut t39 = Z2;
			let t40: R<1> = R([vandq_u32(live[0], t38[0])]);
			let t41: R<1> = R([vbicq_u32(live[0], t38[0])]);
			if any(&t40) {
				let t42 = ix_on(t40, t0);
				let t43 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t42, 184);
				let t44 = ix_on(t40, t0);
				let t45 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t44, 184);
				let t46: R<1> = R([vsubq_u32(x1[0], t45[0])]);
				let t47: R<2>;
				let t48 = bits(&t40);
				if t48.count_ones() <= 2 {
					let t49 = core::mem::transmute::<R<2>, [u32; 32]>(t43);
					let t50 = core::mem::transmute::<R<1>, [u32; 16]>(t46);
					let t51 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t52 = [0u32; 32];
					let mut t53 = t48;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = i24e2a540df547c1d(l, lid0, splat(u32::MAX), ((t49[16 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j]);
						let t55: u64 = t54 as u64;
						t52[j] = t55 as u32;
						t52[16 + j] = (t55 >> 32) as u32;
					}
					t47 = core::mem::transmute::<[u32; 32], R<2>>(t52);
				} else {
					t47 = i6a907a1fd05b018b(l, lid0, t40, t43, t46, x2);
				}
				t39 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t47[r], t39[r])));
			}
			if any(&t41) {
				let t56 = ix_on(t41, t0);
				let t57 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t56, 184);
				let t58 = ix_on(t41, t0);
				let t59 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t58, 184);
				let t60: R<1> = R([vsubq_u32(x1[0], t59[0])]);
				let t61: R<2>;
				let t62 = bits(&t41);
				if t62.count_ones() <= 2 {
					let t63 = core::mem::transmute::<R<2>, [u32; 32]>(t57);
					let t64 = core::mem::transmute::<R<1>, [u32; 16]>(t60);
					let t65 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t66 = [0u32; 32];
					let mut t67 = t62;
					while t67 != 0 {
						let j = t67.trailing_zeros() as usize;
						t67 &= t67 - 1;
						let t68 = i9eed04bc3e56aedf(l, lid0, splat(u32::MAX), ((t63[16 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], t65[j]);
						let t69: u64 = t68 as u64;
						t66[j] = t69 as u32;
						t66[16 + j] = (t69 >> 32) as u32;
					}
					t61 = core::mem::transmute::<[u32; 32], R<2>>(t66);
				} else {
					t61 = i3875a2bc9f07d6cd(l, lid0, t41, t57, t60, x2);
				}
				t39 = R(core::array::from_fn(|r| vbslq_u32(t41[0], t61[r], t39[r])));
			}
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t39[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `atoms_end`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8eaea66ddcbc26ce(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if4f8b1f886891105(l, lid0, live, x0, 64u32, 8u32);
	res = (a0.wrapping_add((t0.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_f16_view`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8efd9c99f6e4b838(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x1.wrapping_add((x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `enc_clear`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f08f289654886fb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32) {
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = 0u32;
	loop {
		if !(x3 < x2) { break; }
		let t0 = splat(x3);
		let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
		let t2 = Z1;
		let t3 = words1(t1);
		stj_u32(live, t2, |j| (x0 as *mut u8).add(t3[j] as usize * 1));
		x3 = x3.wrapping_add(4u32);
	}
}

/// `order_fences_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f12c4767b57705e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i8d88ab761830e461(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i8d88ab761830e461(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wave_retract_header_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f865e9d968ac0e6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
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
	let mut x26: u32 = 0;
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
			let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x11 = (t11.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(0u32)));
			x12 = 0u32;
			loop {
				if !(x12 < 32u32) { break; }
				let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t13.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x12)) as u64) as usize) as *mut u32).write_unaligned((t12.wrapping_add((x11.wrapping_add(4u32.wrapping_mul(x12)) as u64) as usize) as *const u32).read_unaligned());
				let t14 = x12;
				x12 = x12.wrapping_add(1u32);
			}
			let t15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t16 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t15, (t16.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((1u32) as u32)) & (1u32))) != 0) {
			let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x13 = (t17.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(1u32)));
			x14 = 0u32;
			loop {
				if !(x14 < 32u32) { break; }
				let t18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t19.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x14)) as u64) as usize) as *mut u32).write_unaligned((t18.wrapping_add((x13.wrapping_add(4u32.wrapping_mul(x14)) as u64) as usize) as *const u32).read_unaligned());
				let t20 = x14;
				x14 = x14.wrapping_add(1u32);
			}
			let t21 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t22 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t21, (t22.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((2u32) as u32)) & (1u32))) != 0) {
			let t23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = (t23.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(2u32)));
			x16 = 0u32;
			loop {
				if !(x16 < 32u32) { break; }
				let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t25.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x16)) as u64) as usize) as *mut u32).write_unaligned((t24.wrapping_add((x15.wrapping_add(4u32.wrapping_mul(x16)) as u64) as usize) as *const u32).read_unaligned());
				let t26 = x16;
				x16 = x16.wrapping_add(1u32);
			}
			let t27 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t28 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t27, (t28.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((3u32) as u32)) & (1u32))) != 0) {
			let t29 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x17 = (t29.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(3u32)));
			x18 = 0u32;
			loop {
				if !(x18 < 32u32) { break; }
				let t30 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t31 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t31.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x18)) as u64) as usize) as *mut u32).write_unaligned((t30.wrapping_add((x17.wrapping_add(4u32.wrapping_mul(x18)) as u64) as usize) as *const u32).read_unaligned());
				let t32 = x18;
				x18 = x18.wrapping_add(1u32);
			}
			let t33 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t34 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t33, (t34.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((4u32) as u32)) & (1u32))) != 0) {
			let t35 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x19 = (t35.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(4u32)));
			x20 = 0u32;
			loop {
				if !(x20 < 32u32) { break; }
				let t36 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t37 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t37.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *mut u32).write_unaligned((t36.wrapping_add((x19.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *const u32).read_unaligned());
				let t38 = x20;
				x20 = x20.wrapping_add(1u32);
			}
			let t39 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t40 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t39, (t40.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((5u32) as u32)) & (1u32))) != 0) {
			let t41 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x21 = (t41.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(5u32)));
			x22 = 0u32;
			loop {
				if !(x22 < 32u32) { break; }
				let t42 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t43 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t43.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x22)) as u64) as usize) as *mut u32).write_unaligned((t42.wrapping_add((x21.wrapping_add(4u32.wrapping_mul(x22)) as u64) as usize) as *const u32).read_unaligned());
				let t44 = x22;
				x22 = x22.wrapping_add(1u32);
			}
			let t45 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t46 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t45, (t46.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((6u32) as u32)) & (1u32))) != 0) {
			let t47 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x23 = (t47.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(6u32)));
			x24 = 0u32;
			loop {
				if !(x24 < 32u32) { break; }
				let t48 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t49.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x24)) as u64) as usize) as *mut u32).write_unaligned((t48.wrapping_add((x23.wrapping_add(4u32.wrapping_mul(x24)) as u64) as usize) as *const u32).read_unaligned());
				let t50 = x24;
				x24 = x24.wrapping_add(1u32);
			}
			let t51 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t52 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t51, (t52.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((7u32) as u32)) & (1u32))) != 0) {
			let t53 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x25 = (t53.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(7u32)));
			x26 = 0u32;
			loop {
				if !(x26 < 32u32) { break; }
				let t54 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t55 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t55.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x26)) as u64) as usize) as *mut u32).write_unaligned((t54.wrapping_add((x25.wrapping_add(4u32.wrapping_mul(x26)) as u64) as usize) as *const u32).read_unaligned());
				let t56 = x26;
				x26 = x26.wrapping_add(1u32);
			}
			let t57 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t58 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t57, (t58.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `sk_sign`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8fa391c66739d81b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(1u32);
	let t1: R<1> = R([vandq_u32(x0[0], t0[0])]);
	let t2 = eq64(cat_w(t1, Z1), splat64(0u64));
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6 = splat(1i32 as u32);
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0])]);
	}
	{
		let t7 = splat((-1i32) as u32);
		t3 = R([vbslq_u32(t5[0], t7[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `sk_group_add_own`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8fbfac1153aba9c2(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, arg8: *const u8) {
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
			let t6 = i4eacd5e1499c754b(l, lid0, t2, x1, t0, t5);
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
						let t16 = core::mem::transmute::<R<2>, [u32; 32]>(x10);
						let mut t17 = [0u32; 16];
						let mut t18 = t15;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19 = i59dd0bb06de017a5(l, lid0, splat(u32::MAX), x0, ((t16[16 + j] as u64) << 32 | t16[j] as u64) as i64);
							t17[j] = t19;
						}
						t14 = core::mem::transmute::<[u32; 16], R<1>>(t17);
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
		let t26 = i84c8f47fe652d41b(l, lid0, splat(u32::MAX), t22, x3, x4, arg8);
		let t27 = splat(t26);
		let t28 = i1f7bb67239c20698(l, lid0, splat(u32::MAX), t27, x3, arg8);
		x12 = t28 != 0u32;
		if x12 {
			let t29 = splat(x6);
			let t30: R<1> = R([vcltq_u32(t0[0], t29[0])]);
			let mut t31 = Z2;
			let t32: R<1> = R([vmvnq_u32(t30[0])]);
			if any(&t30) {
				let t33 = i67a33d1755c73771(l, lid0, t30, x0, x10);
				t31 = R(core::array::from_fn(|r| vbslq_u32(t30[0], t33[r], t31[r])));
			}
			{
				let t34 = splat64(0u64);
				t31 = R(core::array::from_fn(|r| vbslq_u32(t32[0], t34[r], t31[r])));
			}
			x13 = t31;
			let t35 = splat(65535u32);
			let t36: R<1> = R([vandq_u32(x13[0], t35[0])]);
			x14 = i1900aeba042390b3(l, lid0, splat(u32::MAX), t36, x3, x4, arg8);
			let t37 = shr64(x13, 16u64 as u32);
			let t38: R<1> = R([t37[0]]);
			x15 = i1900aeba042390b3(l, lid0, splat(u32::MAX), t38, x3, x4, arg8);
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
			x16 = i1900aeba042390b3(l, lid0, splat(u32::MAX), t40, x3, x4, arg8);
			if (((x3) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x3) as u64) || ((0u32) as u64) > ((x3) as u64 + 15))) {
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
				i4aed83168e9bdc00(l, lid0, t51, x0, x1, x2, x7, t52);
			}
		}
		i1524a186ede64168(l, lid0, splat(u32::MAX));
		x7 = x7.wrapping_add(x4);
	}
}

/// `wv_doc`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8fc8090cdaf019a9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: R<1>, x3: *const u8) -> [u8; 168] {
	let mut live = k;
	let mut res: [u8; 168] = [0u8; 168];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t2 = splat(1u32);
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmulq_u32(t0[0], t3[0])]);
	let t5 = splat(352u32);
	let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x1 as *const u8, t7, 1);
	let t9: R<1> = R([t8[0]]);
	let t10 = splat64(arg0 as usize as u64);
	let t11 = i24e21c856eda1733(l, lid0, live, t10, t9);
	let t12: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t13 = splat(4u32);
	let t14: R<1> = R([vaddq_u32(t12[0], t13[0])]);
	let t15: R<1> = R([vmulq_u32(t0[0], t14[0])]);
	let t16: R<1> = R([vaddq_u32(t5[0], t15[0])]);
	let t17 = ix_on(live, t16);
	let t18 = ld_u64(x1 as *const u8, t17, 1);
	let t19: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t20 = splat(2u32);
	let t21: R<1> = R([vaddq_u32(t19[0], t20[0])]);
	let t22: R<1> = R([vmulq_u32(t0[0], t21[0])]);
	let t23: R<1> = R([vaddq_u32(t5[0], t22[0])]);
	let t24 = ix_on(live, t23);
	let t25 = ld_u64(x1 as *const u8, t24, 1);
	let t26: R<1> = R([t25[0]]);
	let t27 = splat64(arg0 as usize as u64);
	let t28 = i24e21c856eda1733(l, lid0, live, t27, t26);
	let t29: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t30 = splat(6u32);
	let t31: R<1> = R([vaddq_u32(t29[0], t30[0])]);
	let t32: R<1> = R([vmulq_u32(t0[0], t31[0])]);
	let t33: R<1> = R([vaddq_u32(t5[0], t32[0])]);
	let t34 = ix_on(live, t33);
	let t35 = ld_u64(x1 as *const u8, t34, 1);
	let t36: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t37 = splat(7u32);
	let t38: R<1> = R([vaddq_u32(t36[0], t37[0])]);
	let t39: R<1> = R([vmulq_u32(t0[0], t38[0])]);
	let t40: R<1> = R([vaddq_u32(t5[0], t39[0])]);
	let t41 = ix_on(live, t40);
	let t42 = ld_u64(x1 as *const u8, t41, 1);
	let t43: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t44 = splat(3u32);
	let t45: R<1> = R([vaddq_u32(t43[0], t44[0])]);
	let t46: R<1> = R([vmulq_u32(t0[0], t45[0])]);
	let t47: R<1> = R([vaddq_u32(t5[0], t46[0])]);
	let t48 = ix_on(live, t47);
	let t49 = ld_u64(x1 as *const u8, t48, 1);
	let t50: R<1> = R([t49[0]]);
	let t51 = splat64(arg0 as usize as u64);
	let t52 = i24e21c856eda1733(l, lid0, live, t51, t50);
	let t53 = ibea41bb96d39ef7a(l, lid0, live, t11, t18, t28, t35, t42, t52, x3);
	res = (t53.as_ptr() as *const [u8; 168]).read_unaligned();
	return res;
}

/// `rr_sym_at`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8fda428490c5036f(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(328u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	res = cat_w(lo(t3), Z1);
	return res;
}

/// `entry_col`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9004e70e911332b5(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = t0 + splat64(2u32.wrapping_mul(x1) as u64);
	res = lda_u16(t1, live);
	return res;
}

/// `layer_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90696a57ba59257a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a1: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a5: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	i64eda2be7e4e2e2d(l, lid0, live, a0, 1u32);
	if a1 {
		let t0 = splat(a3);
		let t1: R<1> = R([vsubq_u32(x1[0], t0[0])]);
		let t2 = splat64(a2 as usize as u64);
		res = ida10d64194e4ab8c(l, lid0, live, t2, t1, x2);
		return res;
	}
	if ((a4) == (((0u64) as u64 as usize as *const u8))) {
		let t3 = splat64(a2 as usize as u64);
		res = id7cf5ced22079a49(l, lid0, live, t3, x1, x2);
		return res;
	}
	let t4: R<2>;
	if ((a5) == (2u32)) {
		let t5 = splat(a3);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7 = splat64(a4 as usize as u64);
		t4 = i6a907a1fd05b018b(l, lid0, live, t7, t6, x2);
	} else {
		let t8 = splat(a3);
		let t9: R<1> = R([vsubq_u32(x1[0], t8[0])]);
		let t10 = splat64(a4 as usize as u64);
		t4 = i3875a2bc9f07d6cd(l, lid0, live, t10, t9, x2);
	}
	res = t4;
	return res;
}

/// `cache_commit_commit_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i909036fa5a199957(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i94de0586fcc07480(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i94de0586fcc07480(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ic_run_start`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9093d58b20966ed4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(12u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(16u64);
	let t2 = lda_u32(t1, live);
	let t3: R<1> = R([vcgeq_u32(x1[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7: R<1>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t10 = [0u32; 16];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ic222c997abfacc75(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 16], R<1>>(t10);
		} else {
			t7 = i2e9b44fd035b876b(l, lid0, t5, x0);
		}
		t4 = R([vbslq_u32(t5[0], t7[0], t4[0])]);
	}
	if any(&t6) {
		let t13: R<2>;
		let t14 = bits(&t6);
		if t14.count_ones() <= 2 {
			let t15 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t16 = [0u32; 32];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = ibe3b12774145c74b(l, lid0, splat(u32::MAX), ((t15[16 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8);
				let t19: u64 = t18 as usize as u64;
				t16[j] = t19 as u32;
				t16[16 + j] = (t19 >> 32) as u32;
			}
			t13 = core::mem::transmute::<[u32; 32], R<2>>(t16);
		} else {
			t13 = ibb3056cac68f2731(l, lid0, t6, x0);
		}
		let t20: R<1> = R([x1[0]]);
		let t21: R<1> = R([x2[0]]);
		let t22 = cat_w(t20, Z1) * cat_w(t21, Z1);
		let t23: R<2>;
		let t24 = bits(&t6);
		if t24.count_ones() <= 2 {
			let t25 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t26 = [0u32; 32];
			let mut t27 = t24;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t25[j]);
				let t29: u64 = t28;
				t26[j] = t29 as u32;
				t26[16 + j] = (t29 >> 32) as u32;
			}
			t23 = core::mem::transmute::<[u32; 32], R<2>>(t26);
		} else {
			t23 = i5ea57dfc800e1234(l, lid0, t6, x2);
		}
		let t30: R<2>;
		let t31 = bits(&t6);
		if t31.count_ones() <= 2 {
			let t32 = core::mem::transmute::<R<2>, [u32; 32]>(t13);
			let t33 = core::mem::transmute::<R<2>, [u32; 32]>(t22);
			let t34 = core::mem::transmute::<R<2>, [u32; 32]>(t23);
			let mut t35 = [0u32; 32];
			let mut t36 = t31;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t32[16 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, (t33[16 + j] as u64) << 32 | t33[j] as u64, (t34[16 + j] as u64) << 32 | t34[j] as u64);
				let t38: u64 = t37;
				t35[j] = t38 as u32;
				t35[16 + j] = (t38 >> 32) as u32;
			}
			t30 = core::mem::transmute::<[u32; 32], R<2>>(t35);
		} else {
			t30 = i800022d4b7c7e079(l, lid0, t6, t13, t22, t23);
		}
		let t39: R<1> = R([t30[0]]);
		t4 = R([vbslq_u32(t6[0], t39[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `r64`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90a502af94061c4f(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_add(63u32) & (!63u32);
	return res;
}

/// `sk_vlen`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90dca857219f549d(l: &Launch, lid0: u32, k: R<1>, mut x0: R<2>) -> R<1> {
	let mut x1 = Z1;
	let mut live = k;
	let mut res = Z1;
	x1 = splat(1u32);
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let mut x0_j: u64 = (t3[16 + j] as u64) << 32 | t3[j] as u64;
				let t4 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut x1_j: u32 = t4[j];
				loop {
					if !(x0_j >= 128u64) { break; }
					let t5 = x1_j;
					x1_j = x1_j.wrapping_add(1u32);
					x0_j = x0_j.wrapping_shr(7u64 as u32);
				}
				let mut t6 = words2(x0);
				t6[j] = x0_j as u32;
				t6[16 + j] = (x0_j as u64 >> 32) as u32;
				x0 = regs2(t6);
				let mut t7 = words1(x1);
				t7[j] = x1_j as u32;
				x1 = regs1(t7);
			}
			break;
		}
		let t8 = ge64(x0, splat64(128u64));
		t0 = R([vandq_u32(t0[0], t8[0])]);
		if !any(&t0) { break; }
		let t9 = x1;
		x1 = R([vsubq_u32(x1[0], t0[0])]);
		let t10: R<1> = R([vandq_u32(t0[0], live[0])]);
		x0 = shr64(x0, 7u64 as u32);
	}
	res = x1;
	return res;
}

/// `wv_run_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9140375daa475756(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i87df564d8dcf9441(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(268435455u32);
	let t2: R<1> = R([vandq_u32(x3[0], t1[0])]);
	res = ida10d64194e4ab8c(l, lid0, live, t0, t2, x4);
	return res;
}

/// `text_char`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i917c19a67cad7346(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(55296u32);
	let t1: R<1> = R([vcltq_u32(x0[0], t0[0])]);
	let t2 = splat(57344u32);
	let t3: R<1> = R([vcgeq_u32(x0[0], t2[0])]);
	let t4 = splat(1114111u32);
	let t5: R<1> = R([vcleq_u32(x0[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t3[0], t5[0])]);
	res = R([vorrq_u32(t1[0], t6[0])]);
	return res;
}

