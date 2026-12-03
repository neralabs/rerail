//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wv_outputs`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id87ac933e858b9ad(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<1>, x10: u32, x11: R<2>, x12: R<1>) -> R<1> {
	let mut x14: u32 = 0;
	let [mut x13, mut x16, mut x17, mut x19, mut x20, mut x21, mut x22, mut x24, mut x25, mut x26] = [Z1; 10];
	let [mut x15, mut x18, mut x23] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = ie3f59bb709e17b41(l, lid0, live, t0, x9);
	let t2 = i432ee795c44c84ee(l, lid0, live, t1);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4 = ne64(x11, splat64(0u64));
		let t5: R<1> = R([vandq_u32(t4[0], t3[0])]);
		if any(&t5) {
			let t6 = bits(&t3);
			if t6.count_ones() <= 2 {
				let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
				let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t7[16 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], 1i32, 4294967295u32, 0u32);
				}
			} else {
				let t10 = splat64(x7 as usize as u64);
				let t11 = iota(x8);
				let t12 = splat(1i32 as u32);
				let t13 = splat(4294967295u32);
				let t14 = Z1;
				i530c0a62a65041a1(l, lid0, t3, t10, t11, x11, x12, t12, t13, t14);
			}
		}
		let t15 = splat(1u32);
		res = R([vbslq_u32(t3[0], t15[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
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
				let t20 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 0u32);
				t18[j] = t20;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
		} else {
			let t21 = splat64(x7 as usize as u64);
			let t22 = iota(x8);
			let t23 = Z1;
			t16 = i5eb6b67aede8ef98(l, lid0, live, t21, t22, t23);
		}
		let t24 = ix_on(live, t16);
		let t25 = ld_u32(x7 as *const u8, t24, 1);
		let t26: R<1>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let t28 = core::mem::transmute::<R<1>, [u32; 16]>(t25);
			let mut t29 = [0u32; 16];
			let mut t30 = t27;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = i40d7fc972253f69e(l, lid0, splat(u32::MAX), x1, t28[j]);
				t29[j] = t31;
			}
			t26 = core::mem::transmute::<[u32; 16], R<1>>(t29);
		} else {
			t26 = ie87b9e27d1fb4d24(l, lid0, live, x1, t25);
		}
		let t32 = Z1;
		let t33: R<1> = R([vcneq_u32(t26[0], t32[0])]);
		let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
		if any(&t34) {
			let t35 = iota(x8);
			let t36 = i5e2fdd4b63d9a0fa(l, lid0, t34, x0, x1, x4, x7, t35, x6);
			let t37 = ibe13268671d0a098(l, lid0, t34, t36.as_ptr() as *const u8, 0u32, x5, x9, x11, x12);
			res = R([vbslq_u32(t34[0], t37[0], res[0])]);
			live = R([vbicq_u32(live[0], t34[0])]);
		}
		if any(&live) {
			let t38: R<1>;
			let t39 = bits(&live);
			if t39.count_ones() <= 2 {
				let mut t40 = [0u32; 16];
				let mut t41 = t39;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					let t42 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
					t40[j] = t42;
				}
				t38 = core::mem::transmute::<[u32; 16], R<1>>(t40);
			} else {
				let t43 = splat64(x7 as usize as u64);
				let t44 = iota(x8);
				let t45 = splat(1u32);
				t38 = i5eb6b67aede8ef98(l, lid0, live, t43, t44, t45);
			}
			let t46 = ix_on(live, t38);
			x13 = ld_u32(x7 as *const u8, t46, 1);
			let t47 = i81dbac7b9750223c(l, lid0, live, x0, x2, x13, x3);
			let t48: R<2>;
			let t49 = bits(&live);
			if t49.count_ones() <= 2 {
				let t50 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
				let mut t51 = [0u32; 32];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x2, t50[j]);
					let t54: u64 = t53 as u64;
					t51[j] = t54 as u32;
					t51[16 + j] = (t54 >> 32) as u32;
				}
				t48 = core::mem::transmute::<[u32; 32], R<2>>(t51);
			} else {
				t48 = iad27f547e8f12d89(l, lid0, live, x2, x13);
			}
			x15 = t48;
			x16 = t32;
			let mut t55: bool = x10 == 1u32;
			if !t55 {
				t55 = x10 == 2u32;
			}
			if t55 {
				let t56: R<1>;
				let t57 = bits(&live);
				if t57.count_ones() <= 2 {
					let t58 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let mut t59 = [0u32; 16];
					let mut t60 = t57;
					while t60 != 0 {
						let j = t60.trailing_zeros() as usize;
						t60 &= t60 - 1;
						let t61 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), x1, t58[j]);
						t59[j] = t61;
					}
					t56 = core::mem::transmute::<[u32; 16], R<1>>(t59);
				} else {
					let t62 = splat64(x1 as usize as u64);
					t56 = iad5df55d7c5124bd(l, lid0, live, t62, x9);
				}
				x17 = t56;
				let t63: R<2>;
				let t64 = bits(&live);
				if t64.count_ones() <= 2 {
					let t65 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
					let t66 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let mut t67 = [0u32; 32];
					let mut t68 = t64;
					while t68 != 0 {
						let j = t68.trailing_zeros() as usize;
						t68 &= t68 - 1;
						let t69: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
						let t70 = id563c0ab72dfbd04(l, lid0, x1, t69, ((t65[16 + j] as u64) << 32 | t65[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t66[j]);
						t67[j] = vgetq_lane_u32::<0>(t70[0]);
						t67[16 + j] = vgetq_lane_u32::<0>(t70[1]);
					}
					t63 = core::mem::transmute::<[u32; 32], R<2>>(t67);
				} else {
					let t71 = iota(0u32);
					let t72: R<1> = R([vmulq_u32(t71[0], vdupq_n_u32(168))]);
					let t73: R<1> = R([vmulhiq_u32(t71[0], vdupq_n_u32(168))]);
					let t74 = cat_w(lo(t72), lo(t73));
					let t75 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t74;
					let t76 = cat_w(lo(t75), hi(t75));
					t63 = i7d9242afd313fced(l, lid0, live, x1, t76, x15, x7, x8, x9);
				}
				x18 = t63;
				x19 = R([x18[0]]);
				let t77 = shr64(x18, 32u64 as u32);
				x20 = R([t77[0]]);
				let t78: R<1>;
				let t79 = bits(&live);
				if t79.count_ones() <= 2 {
					let t80 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
					let t81 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
					let mut t82 = [0u32; 16];
					let mut t83 = t79;
					while t83 != 0 {
						let j = t83.trailing_zeros() as usize;
						t83 &= t83 - 1;
						let t84: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
						let t85 = i4d3cd62bba24abb0(l, lid0, splat(u32::MAX), t84, t80[j], t81[j]);
						t82[j] = vgetq_lane_u32::<0>(t85[0]);
					}
					t78 = core::mem::transmute::<[u32; 16], R<1>>(t82);
				} else {
					let t86 = iota(0u32);
					let t87: R<1> = R([vmulq_u32(t86[0], vdupq_n_u32(168))]);
					let t88: R<1> = R([vmulhiq_u32(t86[0], vdupq_n_u32(168))]);
					let t89 = cat_w(lo(t87), lo(t88));
					let t90 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t89;
					let t91 = cat_w(lo(t90), hi(t90));
					t78 = i3cd0e574218f9581(l, lid0, live, t91, x20, x19);
				}
				x21 = t78;
				let mut t92 = live;
				loop {
					let t93 = splat(4294967295u32);
					let t94: R<1> = R([vcneq_u32(x21[0], t93[0])]);
					t92 = R([vandq_u32(t92[0], t94[0])]);
					if !any(&t92) { break; }
					let t95: R<1>;
					let t96 = bits(&t92);
					if t96.count_ones() <= 2 {
						let t97 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
						let t98 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let t99 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
						let mut t100 = [0u32; 16];
						let mut t101 = t96;
						while t101 != 0 {
							let j = t101.trailing_zeros() as usize;
							t101 &= t101 - 1;
							let t102: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t103 = i43491c64bb02e5f4(l, lid0, x1, t102, ((t97[16 + j] as u64) << 32 | t97[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t98[j], t99[j]);
							t100[j] = vgetq_lane_u32::<0>(t103[0]);
						}
						t95 = core::mem::transmute::<[u32; 16], R<1>>(t100);
					} else {
						let t104 = iota(0u32);
						let t105: R<1> = R([vmulq_u32(t104[0], vdupq_n_u32(168))]);
						let t106: R<1> = R([vmulhiq_u32(t104[0], vdupq_n_u32(168))]);
						let t107 = cat_w(lo(t105), lo(t106));
						let t108 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t107;
						let t109 = cat_w(lo(t108), hi(t108));
						t95 = i33655adef73685a8(l, lid0, t92, x1, t109, x15, x7, x8, x9, x21);
					}
					let t110: R<1> = R([vandq_u32(t92[0], t95[0])]);
					{
						let t111 = ne64(x11, splat64(0u64));
						let t112: R<1> = R([vandq_u32(t111[0], t110[0])]);
						if any(&t112) {
							let t113: R<1> = R([vaddq_u32(x12[0], x16[0])]);
							let t114 = bits(&t110);
							if t114.count_ones() <= 2 {
								let t115 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
								let t116 = core::mem::transmute::<R<1>, [u32; 16]>(t113);
								let t117 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
								let t118 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
								let mut t119 = t114;
								while t119 != 0 {
									let j = t119.trailing_zeros() as usize;
									t119 &= t119 - 1;
									i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t115[16 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], 1i32, t117[j], t118[j]);
								}
							} else {
								let t120 = splat64(x7 as usize as u64);
								let t121 = iota(x8);
								let t122 = splat(1i32 as u32);
								i530c0a62a65041a1(l, lid0, t110, t120, t121, x11, t113, t122, x17, x21);
							}
						}
						let t123 = x16;
						x16 = R([vsubq_u32(x16[0], t110[0])]);
					}
					let t124: R<1> = R([vandq_u32(t92[0], live[0])]);
					let t125: R<1>;
					let t126 = bits(&t124);
					if t126.count_ones() <= 2 {
						let t127 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
						let t128 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
						let t129 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
						let mut t130 = [0u32; 16];
						let mut t131 = t126;
						while t131 != 0 {
							let j = t131.trailing_zeros() as usize;
							t131 &= t131 - 1;
							let t132: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t133 = ibd95315d59153ef8(l, lid0, splat(u32::MAX), t132, t127[j], t128[j], t129[j]);
							t130[j] = vgetq_lane_u32::<0>(t133[0]);
						}
						t125 = core::mem::transmute::<[u32; 16], R<1>>(t130);
					} else {
						let t134 = iota(0u32);
						let t135: R<1> = R([vmulq_u32(t134[0], vdupq_n_u32(168))]);
						let t136: R<1> = R([vmulhiq_u32(t134[0], vdupq_n_u32(168))]);
						let t137 = cat_w(lo(t135), lo(t136));
						let t138 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t137;
						let t139 = cat_w(lo(t138), hi(t138));
						t125 = ibc3d14ae056469c3(l, lid0, t124, t139, x20, x19, x21);
					}
					x21 = t125;
				}
				res = R([vbslq_u32(live[0], x16[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
			if any(&live) {
				if ((x10) == (3u32)) {
					x22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					let t140: R<2>;
					let t141 = bits(&live);
					if t141.count_ones() <= 2 {
						let t142 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
						let t143 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let mut t144 = [0u32; 32];
						let mut t145 = t141;
						while t145 != 0 {
							let j = t145.trailing_zeros() as usize;
							t145 &= t145 - 1;
							let t146: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t147 = id563c0ab72dfbd04(l, lid0, x1, t146, ((t142[16 + j] as u64) << 32 | t142[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t143[j]);
							t144[j] = vgetq_lane_u32::<0>(t147[0]);
							t144[16 + j] = vgetq_lane_u32::<0>(t147[1]);
						}
						t140 = core::mem::transmute::<[u32; 32], R<2>>(t144);
					} else {
						let t148 = iota(0u32);
						let t149: R<1> = R([vmulq_u32(t148[0], vdupq_n_u32(168))]);
						let t150: R<1> = R([vmulhiq_u32(t148[0], vdupq_n_u32(168))]);
						let t151 = cat_w(lo(t149), lo(t150));
						let t152 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t151;
						let t153 = cat_w(lo(t152), hi(t152));
						t140 = i7d9242afd313fced(l, lid0, live, x1, t153, x15, x7, x8, x9);
					}
					x23 = t140;
					x24 = R([x23[0]]);
					let t154 = shr64(x23, 32u64 as u32);
					x25 = R([t154[0]]);
					let t155: R<1>;
					let t156 = bits(&live);
					if t156.count_ones() <= 2 {
						let t157 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
						let t158 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
						let mut t159 = [0u32; 16];
						let mut t160 = t156;
						while t160 != 0 {
							let j = t160.trailing_zeros() as usize;
							t160 &= t160 - 1;
							let t161: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t162 = i4d3cd62bba24abb0(l, lid0, splat(u32::MAX), t161, t157[j], t158[j]);
							t159[j] = vgetq_lane_u32::<0>(t162[0]);
						}
						t155 = core::mem::transmute::<[u32; 16], R<1>>(t159);
					} else {
						let t163 = iota(0u32);
						let t164: R<1> = R([vmulq_u32(t163[0], vdupq_n_u32(168))]);
						let t165: R<1> = R([vmulhiq_u32(t163[0], vdupq_n_u32(168))]);
						let t166 = cat_w(lo(t164), lo(t165));
						let t167 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t166;
						let t168 = cat_w(lo(t167), hi(t167));
						t155 = i3cd0e574218f9581(l, lid0, live, t168, x25, x24);
					}
					x26 = t155;
					let mut t169 = live;
					let mut t170 = Z1;
					loop {
						let t171 = splat(4294967295u32);
						let t172: R<1> = R([vcneq_u32(x26[0], t171[0])]);
						t169 = R([vandq_u32(vbicq_u32(t169[0], t170[0]), t172[0])]);
						if !any(&t169) { break; }
						let t173: R<1>;
						let t174 = bits(&t169);
						if t174.count_ones() <= 2 {
							let t175 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
							let t176 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
							let t177 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
							let mut t178 = [0u32; 16];
							let mut t179 = t174;
							while t179 != 0 {
								let j = t179.trailing_zeros() as usize;
								t179 &= t179 - 1;
								let t180: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
								let t181 = i43491c64bb02e5f4(l, lid0, x1, t180, ((t175[16 + j] as u64) << 32 | t175[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t176[j], t177[j]);
								t178[j] = vgetq_lane_u32::<0>(t181[0]);
							}
							t173 = core::mem::transmute::<[u32; 16], R<1>>(t178);
						} else {
							let t182 = iota(0u32);
							let t183: R<1> = R([vmulq_u32(t182[0], vdupq_n_u32(168))]);
							let t184: R<1> = R([vmulhiq_u32(t182[0], vdupq_n_u32(168))]);
							let t185 = cat_w(lo(t183), lo(t184));
							let t186 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t185;
							let t187 = cat_w(lo(t186), hi(t186));
							t173 = i33655adef73685a8(l, lid0, t169, x1, t187, x15, x7, x8, x9, x26);
						}
						let t188: R<1> = R([vandq_u32(t169[0], t173[0])]);
						if any(&t188) {
							let t189 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x22 = R([vbslq_u32(t188[0], t189[0], x22[0])]);
							t170 = R([vorrq_u32(t170[0], t188[0])]);
						}
						let t190: R<1> = R([vbicq_u32(vandq_u32(t169[0], live[0]), t170[0])]);
						let t191: R<1>;
						let t192 = bits(&t190);
						if t192.count_ones() <= 2 {
							let t193 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
							let t194 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
							let t195 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
							let mut t196 = [0u32; 16];
							let mut t197 = t192;
							while t197 != 0 {
								let j = t197.trailing_zeros() as usize;
								t197 &= t197 - 1;
								let t198: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
								let t199 = ibd95315d59153ef8(l, lid0, splat(u32::MAX), t198, t193[j], t194[j], t195[j]);
								t196[j] = vgetq_lane_u32::<0>(t199[0]);
							}
							t191 = core::mem::transmute::<[u32; 16], R<1>>(t196);
						} else {
							let t200 = iota(0u32);
							let t201: R<1> = R([vmulq_u32(t200[0], vdupq_n_u32(168))]);
							let t202: R<1> = R([vmulhiq_u32(t200[0], vdupq_n_u32(168))]);
							let t203 = cat_w(lo(t201), lo(t202));
							let t204 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t203;
							let t205 = cat_w(lo(t204), hi(t204));
							t191 = ibc3d14ae056469c3(l, lid0, t190, t205, x25, x24, x26);
						}
						x26 = t191;
					}
					let t206: R<1>;
					let t207 = bits(&live);
					if t207.count_ones() <= 2 {
						let t208 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let mut t209 = [0u32; 16];
						let mut t210 = t207;
						while t210 != 0 {
							let j = t210.trailing_zeros() as usize;
							t210 &= t210 - 1;
							let t211 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), x1, t208[j]);
							t209[j] = if t211 { u32::MAX } else { 0 };
						}
						t206 = core::mem::transmute::<[u32; 16], R<1>>(t209);
					} else {
						let t212 = splat64(x1 as usize as u64);
						t206 = i9b718872bf565273(l, lid0, live, t212, x9);
					}
					let t213: R<1> = R([vshrq_n_u32::<31>(x22[0])]);
					let t214: R<1> = R([vshrq_n_u32::<31>(t206[0])]);
					let t215: R<1> = R([vcneq_u32(t213[0], t214[0])]);
					let mut t216 = Z1;
					let t217: R<1> = R([vandq_u32(live[0], t215[0])]);
					let t218: R<1> = R([vbicq_u32(live[0], t215[0])]);
					{
						let t219 = splat(1u32);
						t216 = R([vbslq_u32(t217[0], t219[0], t216[0])]);
					}
					{
						t216 = R([vbslq_u32(t218[0], t32[0], t216[0])]);
					}
					x16 = t216;
				} else {
					let t220: R<1>;
					let t221 = bits(&live);
					if t221.count_ones() <= 2 {
						let t222 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
						let t223 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let mut t224 = [0u32; 16];
						let mut t225 = t221;
						while t225 != 0 {
							let j = t225.trailing_zeros() as usize;
							t225 &= t225 - 1;
							let t226: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t227 = ic4ed4784330e0ae0(l, lid0, x1, t226, ((t222[16 + j] as u64) << 32 | t222[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t223[j]);
							t224[j] = vgetq_lane_u32::<0>(t227[0]);
						}
						t220 = core::mem::transmute::<[u32; 16], R<1>>(t224);
					} else {
						let t228 = iota(0u32);
						let t229: R<1> = R([vmulq_u32(t228[0], vdupq_n_u32(168))]);
						let t230: R<1> = R([vmulhiq_u32(t228[0], vdupq_n_u32(168))]);
						let t231 = cat_w(lo(t229), lo(t230));
						let t232 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t231;
						let t233 = cat_w(lo(t232), hi(t232));
						t220 = i76bb8559bb921c4a(l, lid0, live, x1, t233, x15, x7, x8, x9);
					}
					let mut t234 = Z1;
					let t235: R<1> = R([vandq_u32(live[0], t220[0])]);
					let t236: R<1> = R([vbicq_u32(live[0], t220[0])]);
					{
						let t237 = splat(1u32);
						t234 = R([vbslq_u32(t235[0], t237[0], t234[0])]);
					}
					{
						t234 = R([vbslq_u32(t236[0], t32[0], t234[0])]);
					}
					x16 = t234;
				}
				let t238 = splat(1u32);
				let t239: R<1> = R([vceqq_u32(x16[0], t238[0])]);
				let t240 = ne64(x11, splat64(0u64));
				let t241: R<1> = R([vandq_u32(t239[0], t240[0])]);
				let t242: R<1> = R([vandq_u32(live[0], t241[0])]);
				{
					let t243 = bits(&t242);
					if t243.count_ones() <= 2 {
						let t244 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
						let t245 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
						let mut t246 = t243;
						while t246 != 0 {
							let j = t246.trailing_zeros() as usize;
							t246 &= t246 - 1;
							i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t244[16 + j] as u64) << 32 | t244[j] as u64) as usize as *const u8, t245[j], 1i32, 4294967295u32, 0u32);
						}
					} else {
						let t247 = splat64(x7 as usize as u64);
						let t248 = iota(x8);
						let t249 = splat(1i32 as u32);
						let t250 = splat(4294967295u32);
						i530c0a62a65041a1(l, lid0, t242, t247, t248, x11, x12, t249, t250, t32);
					}
				}
				res = R([vbslq_u32(live[0], x16[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `replace_rows_replace_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8d9f71e3c0a3b07(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37_0: u32 = 0;
	let mut x37_4: u32 = 0;
	let mut x37_8: u64 = 0;
	let mut x37_16: u32 = 0;
	let mut x37_20: u32 = 0;
	let mut x37_24: u32 = 0;
	let mut x37_28: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x33 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i4c2ae06c35142095(l, lid0, arg5, ph, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
	} else {
		let t1 = iota(x30);
		let t2 = Z1;
		let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<1>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 16];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
				t5 = t6;
			}
			let mut t11 = Z1;
			let t12: R<1> = R([vandq_u32(t4[0], t5[0])]);
			let t13: R<1> = R([vbicq_u32(t4[0], t5[0])]);
			{
				let t14 = splat(1u32);
				t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
			}
			{
				t11 = R([vbslq_u32(t13[0], t2[0], t11[0])]);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	x37_0 = (arg2 as *const u32).read_unaligned();
	x37_4 = (arg2.wrapping_add(4) as *const u32).read_unaligned();
	x37_8 = (arg2.wrapping_add(8) as *const u64).read_unaligned();
	x37_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x37_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x37_24 = (arg2.wrapping_add(24) as *const u32).read_unaligned();
	x37_28 = (arg2.wrapping_add(28) as *const u32).read_unaligned();
	let mut t16 = [0u8; 32];
	(t16.as_mut_ptr().add(0) as *mut u32).write_unaligned(x37_0);
	(t16.as_mut_ptr().add(4) as *mut u32).write_unaligned(x37_4);
	(t16.as_mut_ptr().add(8) as *mut u64).write_unaligned(x37_8);
	(t16.as_mut_ptr().add(16) as *mut u32).write_unaligned(x37_16);
	(t16.as_mut_ptr().add(20) as *mut u32).write_unaligned(x37_20);
	(t16.as_mut_ptr().add(24) as *mut u32).write_unaligned(x37_24);
	(t16.as_mut_ptr().add(28) as *mut u32).write_unaligned(x37_28);
	let t17 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i670d2e83003fb452(l, lid0, t0.as_ptr(), t16.as_ptr(), t17.wrapping_add(x37_8 as usize), t18, x30, x31, shared, shared_x28);
}

/// `ukl_tg_exclusive_sum`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8f6ecd9da71ea73(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, x2: u32, shared: *const u8) -> [[u8; 8]; 16] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x7_0, mut x7_4] = [Z1; 7];
	let mut live = k;
	let mut res: [[u8; 8]; 16] = [[0u8; 8]; 16];
	if !any(&live) { return res; }
	x4 = x1 & 15u32;
	x5 = x1 >> 4;
	x6 = x2.checked_div(16u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		x8 = Z1;
		let t0 = iota(x4);
		x9 = ie48d075a382fb305(l, lid0, live, x0, t0, &mut x8);
		x7_0 = R([vsubq_u32(x9[0], x0[0])]);
		x7_4 = x8;
		let mut t1 = [[0u8; 8]; 16];
		let t2 = core::mem::transmute::<R<1>, [u32; 16]>(x7_0);
		let t3 = core::mem::transmute::<R<1>, [u32; 16]>(x7_4);
		for j in 0..16 { (t1[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t2[j]); (t1[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t3[j]); }
		for j in 0..16 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		return res;
	}
	let t4 = iota(x4);
	x10 = icd8e507a95feb1e1(l, lid0, live, x0, t4);
	let t5 = splat(15u32);
	let t6: R<1> = R([vceqq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		let t8 = bits(&t7);
		if t8 != 0 {
		    let j = 31 - t8.leading_zeros() as usize;
		    (shared.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x10)[j]);
		}
	}
	i20df2760bcb5ce2d(l, lid0, live);
	if ((x6) <= (16u32)) {
		let t9 = splat(x6);
		let t10: R<1> = R([vcltq_u32(t4[0], t9[0])]);
		let mut t11 = Z1;
		let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
		let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
		if any(&t12) {
			let mut t14: R<1>;
			if all(&t12) {
				let t15 = (shared as *const u32).add(x4 as usize);
				t14 = R([vld1q_u32(t15.add(0))]);
			} else {
				let t16 = ix_on(t12, t4);
				let t17 = shared as *const u32;
				let mut t18 = Z1;
				let t19 = words1(t16);
				t18 = ldj_u32(|j| t17.add(t19[j] as usize) as *const u8);
				t14 = t18;
			}
			t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
		}
		{
			let t20 = Z1;
			t11 = R([vbslq_u32(t13[0], t20[0], t11[0])]);
		}
		x11 = t11;
		x12 = icd8e507a95feb1e1(l, lid0, live, x11, t4);
		let t21: R<1> = R([vsubq_u32(x12[0], x11[0])]);
		let t22 = splat(x5);
		let t23 = i598495a9c52a294f(l, lid0, live, t21, t22);
		let t24: R<1> = R([vaddq_u32(t23[0], x10[0])]);
		x7_0 = R([vsubq_u32(t24[0], x0[0])]);
		x7_4 = i598495a9c52a294f(l, lid0, live, x12, t5);
	} else {
		let t25 = iota(x1);
		let t26 = Z1;
		let t27: R<1> = R([vceqq_u32(t25[0], t26[0])]);
		let t28: R<1> = R([vandq_u32(live[0], t27[0])]);
		{
			x13 = 0u32;
			x14 = 0u32;
			loop {
				if !(x14 < x6) { break; }
				x15 = (shared.wrapping_add((x14 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				if any(&t28) { (shared.wrapping_add((x14 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
				x13 = x13.wrapping_add(x15);
				let t29 = x14;
				x14 = x14.wrapping_add(1u32);
			}
			if any(&t28) { (shared.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
		}
		i20df2760bcb5ce2d(l, lid0, live);
		let t30 = splat((shared.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t31: R<1> = R([vaddq_u32(t30[0], x10[0])]);
		x7_0 = R([vsubq_u32(t31[0], x0[0])]);
		x7_4 = splat((shared.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	}
	i20df2760bcb5ce2d(l, lid0, live);
	let mut t32 = [[0u8; 8]; 16];
	let t33 = core::mem::transmute::<R<1>, [u32; 16]>(x7_0);
	let t34 = core::mem::transmute::<R<1>, [u32; 16]>(x7_4);
	for j in 0..16 { (t32[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t33[j]); (t32[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t34[j]); }
	for j in 0..16 { { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `i128_line`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id92e22fd6f5adfee(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<2>) -> [[u8; 16]; 16] {
	let [mut x2, mut x3, mut x4_0, mut x4_8] = [Z2; 4];
	let mut live = k;
	let mut res: [[u8; 16]; 16] = [[0u8; 16]; 16];
	if !any(&live) { return res; }
	let t0: R<1> = R([x0[0]]);
	x2 = cat_w(t0, Z1) * x1;
	let t1 = cat_w(lo(x0), Z1);
	let t2 = core::mem::transmute::<[[u32; 16]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::ukl_umulhi64(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of64::<u64, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t1)), ::rerail_ukl_lanes::of64::<u64, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(x1)))));
	let t3 = lt64s(x1, splat64(0i64 as u64));
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		let t7 = cat_w(lo(x0), Z1);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t7[r], t4[r])));
	}
	{
		let t8 = splat64(0u64);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t8[r], t4[r])));
	}
	x3 = t2 - t4;
	let t9 = shr64(x2, 16u64 as u32);
	let t10 = shl64(x3, 48u64 as u32);
	x4_0 = t9 | t10;
	x4_8 = sar64(x3, 16i64 as u32);
	let mut t11 = [[0u8; 16]; 16];
	let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x4_0);
	let t13 = core::mem::transmute::<R<2>, [u32; 32]>(x4_8);
	for j in 0..16 { (t11[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t12[16 + j] as u64) << 32 | t12[j] as u64); (t11[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t13[16 + j] as u64) << 32 | t13[j] as u64) as i64); }
	for j in 0..16 { { res[j] = (((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `ch_recursive`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id96bed067b0d0a27(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	x4 = i6e8e0a5e0a7139d8(l, lid0, live, x0, x2, x3);
	res = i64636761eb6ea6c8(l, lid0, live, x0, x1, x2, x4, x4);
	return res;
}

/// `wave_filter_scan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id99342b30fe7f8c7(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: *const u8 = core::ptr::null();
	let mut x46: *const u8 = core::ptr::null();
	let mut x47: *const u8 = core::ptr::null();
	let mut x48: u32 = 0;
	let mut x49: u32 = 0;
	let mut x50: u32 = 0;
	let mut x51: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(16u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		x33 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = i6c8e98bfafafbb28(l, lid0, live, x34);
		x36 = 0u32;
		x37 = 0u32;
		x38 = 0u32;
		x39 = ibdb7485fa58ac7c8(l, lid0, live, x33);
		x40 = (arg2 as *const u32).read_unaligned();
		x41 = 0u32;
		't12: loop {
			if !(x41 < x35) { break; }
			't13: {
				let t14 = ida1ddee9d697f8f3(l, lid0, live, x34, x41, 3u32);
				x42 = (x34.wrapping_add((t14 as u64) as usize) as *const u32).read_unaligned();
				if (((x42).wrapping_shr((28u32) as u32)) != (5u32)) {
					break 't13;
				}
				let t15 = i72c8acca3779576b(l, lid0, live, x33, x34, x41, x40);
				if t15 {
					x37 = x37.wrapping_add(x42 & 268435455u32);
				} else {
					x36 = x36.wrapping_add(x42 & 268435455u32);
					let t16 = x38;
					x38 = x38.wrapping_add(1u32);
				}
			}
			let t17 = x41;
			x41 = x41.wrapping_add(1u32);
		}
		let t18: u32;
		if (((arg2.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
			t18 = 0u32;
		} else {
			let t19 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t18 = i6c8e98bfafafbb28(l, lid0, live, t19);
		}
		x43 = t18;
		let t20 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x44 = i6c8e98bfafafbb28(l, lid0, live, t20);
		let t21: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x39).wrapping_mul(x43.wrapping_add(x36))) as u64;
		let t22 = i9aee94724eddf553(l, lid0, live, arg5, 4u32, t21);
		if !(t22) {
			return;
		}
		let t23: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x39).wrapping_mul(x44.wrapping_add(x37))) as u64;
		let t24 = i9aee94724eddf553(l, lid0, live, arg5, 7u32, t23);
		if !(t24) {
			return;
		}
		x45 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x46 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x47 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x48 = x43;
		x49 = x44;
		x50 = 0u32;
		't25: loop {
			if !(x50 < x35) { break; }
			't26: {
				let t27 = ida1ddee9d697f8f3(l, lid0, live, x34, x50, 3u32);
				x51 = (x34.wrapping_add((t27 as u64) as usize) as *const u32).read_unaligned();
				if (((x51).wrapping_shr((28u32) as u32)) != (5u32)) {
					break 't26;
				}
				let t28 = i72c8acca3779576b(l, lid0, live, x33, x34, x50, x40);
				if t28 {
					let t29 = ida1ddee9d697f8f3(l, lid0, live, x34, x50, 3u32);
					(x34.wrapping_add((t29 as u64) as usize) as *mut u32).write_unaligned(1342177280u32 | x49);
					x49 = x49.wrapping_add(x51 & 268435455u32);
				} else {
					let t30 = ida1ddee9d697f8f3(l, lid0, live, x34, x50, 3u32);
					(x34.wrapping_add((t30 as u64) as usize) as *mut u32).write_unaligned(1342177280u32 | x48);
					x48 = x48.wrapping_add(x51 & 268435455u32);
				}
			}
			let t31 = x50;
			x50 = x50.wrapping_add(1u32);
		}
		(x45.wrapping_add(320usize) as *mut u32).write_unaligned(x48);
		(x45.wrapping_add(324usize) as *mut u32).write_unaligned(x39);
		(x46.wrapping_add(320usize) as *mut u32).write_unaligned(x49);
		(x46.wrapping_add(324usize) as *mut u32).write_unaligned(x39);
	}
}

/// `runs_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida10d64194e4ab8c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t2 = splat(472u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	x3 = lda_u64(t5, live);
	let t6 = splat(376u32);
	let t7: R<1> = R([vaddq_u32(t6[0], x2[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = x0 + cat_w(t8, Z1);
	let t10 = lda_u8(t9, live);
	let t11 = Z1;
	let t12: R<1> = R([vcneq_u32(t10[0], t11[0])]);
	let mut t13 = Z2;
	let t14: R<1> = R([vandq_u32(live[0], t12[0])]);
	let t15: R<1> = R([vbicq_u32(live[0], t12[0])]);
	{
		let t16: R<1> = R([vmulq_u32(t0[0], x1[0])]);
		let t17: R<1> = R([t16[0]]);
		let t18 = x3 + cat_w(t17, Z1);
		let t19 = x0 + t18;
		let t20 = lda_u64(t19, t14);
		t13 = R(core::array::from_fn(|r| vbslq_u32(t14[0], t20[r], t13[r])));
	}
	{
		let t21 = splat(4u32);
		let t22: R<1> = R([vmulq_u32(t21[0], x1[0])]);
		let t23: R<1> = R([t22[0]]);
		let t24 = x3 + cat_w(t23, Z1);
		let t25 = x0 + t24;
		let t26 = lda_u32(t25, t15);
		let t27 = sx64(t26);
		t13 = R(core::array::from_fn(|r| vbslq_u32(t15[0], t27[r], t13[r])));
	}
	res = t13;
	return res;
}

/// `ft_at`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida1ddee9d697f8f3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i50f14941f585e4f8(l, lid0, live, x0);
	res = 384u32.wrapping_add(4u32.wrapping_mul(t0.wrapping_mul(x1).wrapping_add(x2)));
	return res;
}

/// `clif_tape_start`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida31d86104a56292(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if (((x1.wrapping_add(((((12u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (17u32)) {
		res = i0174a8250d6d6b19(l, lid0, live, x0, x1, x2, x3);
		return res;
	}
	let t0 = i17e60bd85e07a556(l, lid0, live, x0, x1, x2, x3);
	res = splat(t0);
	return res;
}

/// `blk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida4573057e0cc25a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize).wrapping_add(160usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(8usize).wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(8usize).wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a5: *const u8 = (x0.wrapping_add(8usize).wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a6: *const u8 = (x0.wrapping_add(8usize).wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a7: *const u8 = (x0.wrapping_add(8usize).wrapping_add(40usize) as *const *const u8).read_unaligned();
    let a8: *const u8 = (x0.wrapping_add(8usize).wrapping_add(48usize) as *const *const u8).read_unaligned();
    let a9: *const u8 = (x0.wrapping_add(8usize).wrapping_add(56usize) as *const *const u8).read_unaligned();
    let a10: *const u8 = (x0.wrapping_add(8usize).wrapping_add(64usize) as *const *const u8).read_unaligned();
    let a11: *const u8 = (x0.wrapping_add(8usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a12: *const u8 = (x0.wrapping_add(8usize).wrapping_add(80usize) as *const *const u8).read_unaligned();
    let a13: *const u8 = (x0.wrapping_add(8usize).wrapping_add(88usize) as *const *const u8).read_unaligned();
    let a14: *const u8 = (x0.wrapping_add(8usize).wrapping_add(96usize) as *const *const u8).read_unaligned();
    let a15: *const u8 = (x0.wrapping_add(8usize).wrapping_add(104usize) as *const *const u8).read_unaligned();
    let a16: *const u8 = (x0.wrapping_add(8usize).wrapping_add(112usize) as *const *const u8).read_unaligned();
    let a17: *const u8 = (x0.wrapping_add(8usize).wrapping_add(120usize) as *const *const u8).read_unaligned();
    let a18: *const u8 = (x0.wrapping_add(8usize).wrapping_add(128usize) as *const *const u8).read_unaligned();
    let a19: *const u8 = (x0.wrapping_add(8usize).wrapping_add(136usize) as *const *const u8).read_unaligned();
    let a20: *const u8 = (x0.wrapping_add(8usize).wrapping_add(144usize) as *const *const u8).read_unaligned();
    let a21: *const u8 = (x0.wrapping_add(8usize).wrapping_add(152usize) as *const *const u8).read_unaligned();
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(a0 as usize as u64);
	let t1 = i02e5ae8359211b98(l, lid0, live, t0, x1);
	let t2 = t1 + splat64(16u64);
	x2 = lda_u64(t2, live);
	let t3 = shr64(x2, 32u64 as u32);
	let t4: R<1> = R([t3[0]]);
	let t5 = splat((a1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t6: R<1> = R([vceqq_u32(t5[0], t4[0])]);
	let mut t7 = Z2;
	let t8: R<1> = R([vandq_u32(live[0], t6[0])]);
	let t9: R<1> = R([vbicq_u32(live[0], t6[0])]);
	{
		let t10 = splat64(((a2 as usize).wrapping_sub((((a1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
		t7 = R(core::array::from_fn(|r| vbslq_u32(t8[0], t10[r], t7[r])));
	}
	{
		let t11: *const u8;
		if (((a1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
			t11 = 0u64 as u64 as usize as *const u8;
		} else {
			let t12 = shr64(x2, 32u64 as u32);
			let t13: R<1> = R([t12[0]]);
			let t14 = splat((a1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t15: R<1> = R([vceqq_u32(t14[0], t13[0])]);
			let mut t16 = Z2;
			let t17: R<1> = R([vandq_u32(t9[0], t15[0])]);
			let t18: R<1> = R([vbicq_u32(t9[0], t15[0])]);
			{
				let t19 = splat64(((a3 as usize).wrapping_sub((((a1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
				t16 = R(core::array::from_fn(|r| vbslq_u32(t17[0], t19[r], t16[r])));
			}
			{
				let t20: *const u8;
				if (((a1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
					t20 = 0u64 as u64 as usize as *const u8;
				} else {
					let t21 = shr64(x2, 32u64 as u32);
					let t22: R<1> = R([t21[0]]);
					let t23 = splat((a1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t24: R<1> = R([vceqq_u32(t23[0], t22[0])]);
					let mut t25 = Z2;
					let t26: R<1> = R([vandq_u32(t18[0], t24[0])]);
					let t27: R<1> = R([vbicq_u32(t18[0], t24[0])]);
					{
						let t28 = splat64(((a4 as usize).wrapping_sub((((a1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
						t25 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t28[r], t25[r])));
					}
					{
						let t29: *const u8;
						if (((a1.wrapping_add((4u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
							t29 = 0u64 as u64 as usize as *const u8;
						} else {
							let t30 = shr64(x2, 32u64 as u32);
							let t31: R<1> = R([t30[0]]);
							let t32 = splat((a1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t33: R<1> = R([vceqq_u32(t32[0], t31[0])]);
							let mut t34 = Z2;
							let t35: R<1> = R([vandq_u32(t27[0], t33[0])]);
							let t36: R<1> = R([vbicq_u32(t27[0], t33[0])]);
							{
								let t37 = splat64(((a5 as usize).wrapping_sub((((a1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
								t34 = R(core::array::from_fn(|r| vbslq_u32(t35[0], t37[r], t34[r])));
							}
							{
								let t38: *const u8;
								if (((a1.wrapping_add((6u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
									t38 = 0u64 as u64 as usize as *const u8;
								} else {
									let t39 = shr64(x2, 32u64 as u32);
									let t40: R<1> = R([t39[0]]);
									let t41 = splat((a1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t42: R<1> = R([vceqq_u32(t41[0], t40[0])]);
									let mut t43 = Z2;
									let t44: R<1> = R([vandq_u32(t36[0], t42[0])]);
									let t45: R<1> = R([vbicq_u32(t36[0], t42[0])]);
									{
										let t46 = splat64(((a6 as usize).wrapping_sub((((a1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
										t43 = R(core::array::from_fn(|r| vbslq_u32(t44[0], t46[r], t43[r])));
									}
									{
										let t47: *const u8;
										if (((a1.wrapping_add((8u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
											t47 = 0u64 as u64 as usize as *const u8;
										} else {
											let t48 = shr64(x2, 32u64 as u32);
											let t49: R<1> = R([t48[0]]);
											let t50 = splat((a1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
											let t51: R<1> = R([vceqq_u32(t50[0], t49[0])]);
											let mut t52 = Z2;
											let t53: R<1> = R([vandq_u32(t45[0], t51[0])]);
											let t54: R<1> = R([vbicq_u32(t45[0], t51[0])]);
											{
												let t55 = splat64(((a7 as usize).wrapping_sub((((a1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
												t52 = R(core::array::from_fn(|r| vbslq_u32(t53[0], t55[r], t52[r])));
											}
											{
												let t56: *const u8;
												if (((a1.wrapping_add((10u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
													t56 = 0u64 as u64 as usize as *const u8;
												} else {
													let t57 = shr64(x2, 32u64 as u32);
													let t58: R<1> = R([t57[0]]);
													let t59 = splat((a1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
													let t60: R<1> = R([vceqq_u32(t59[0], t58[0])]);
													let mut t61 = Z2;
													let t62: R<1> = R([vandq_u32(t54[0], t60[0])]);
													let t63: R<1> = R([vbicq_u32(t54[0], t60[0])]);
													{
														let t64 = splat64(((a8 as usize).wrapping_sub((((a1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
														t61 = R(core::array::from_fn(|r| vbslq_u32(t62[0], t64[r], t61[r])));
													}
													{
														let t65: *const u8;
														if (((a1.wrapping_add((12u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
															t65 = 0u64 as u64 as usize as *const u8;
														} else {
															let t66 = shr64(x2, 32u64 as u32);
															let t67: R<1> = R([t66[0]]);
															let t68 = splat((a1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
															let t69: R<1> = R([vceqq_u32(t68[0], t67[0])]);
															let mut t70 = Z2;
															let t71: R<1> = R([vandq_u32(t63[0], t69[0])]);
															let t72: R<1> = R([vbicq_u32(t63[0], t69[0])]);
															{
																let t73 = splat64(((a9 as usize).wrapping_sub((((a1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																t70 = R(core::array::from_fn(|r| vbslq_u32(t71[0], t73[r], t70[r])));
															}
															{
																let t74: *const u8;
																if (((a1.wrapping_add((14u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																	t74 = 0u64 as u64 as usize as *const u8;
																} else {
																	let t75 = shr64(x2, 32u64 as u32);
																	let t76: R<1> = R([t75[0]]);
																	let t77 = splat((a1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																	let t78: R<1> = R([vceqq_u32(t77[0], t76[0])]);
																	let mut t79 = Z2;
																	let t80: R<1> = R([vandq_u32(t72[0], t78[0])]);
																	let t81: R<1> = R([vbicq_u32(t72[0], t78[0])]);
																	{
																		let t82 = splat64(((a10 as usize).wrapping_sub((((a1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																		t79 = R(core::array::from_fn(|r| vbslq_u32(t80[0], t82[r], t79[r])));
																	}
																	{
																		let t83: *const u8;
																		if (((a1.wrapping_add((16u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																			t83 = 0u64 as u64 as usize as *const u8;
																		} else {
																			let t84 = shr64(x2, 32u64 as u32);
																			let t85: R<1> = R([t84[0]]);
																			let t86 = splat((a1.wrapping_add(18u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																			let t87: R<1> = R([vceqq_u32(t86[0], t85[0])]);
																			let mut t88 = Z2;
																			let t89: R<1> = R([vandq_u32(t81[0], t87[0])]);
																			let t90: R<1> = R([vbicq_u32(t81[0], t87[0])]);
																			{
																				let t91 = splat64(((a11 as usize).wrapping_sub((((a1.wrapping_add(19u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																				t88 = R(core::array::from_fn(|r| vbslq_u32(t89[0], t91[r], t88[r])));
																			}
																			{
																				let t92: *const u8;
																				if (((a1.wrapping_add((18u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																					t92 = 0u64 as u64 as usize as *const u8;
																				} else {
																					let t93 = shr64(x2, 32u64 as u32);
																					let t94: R<1> = R([t93[0]]);
																					let t95 = splat((a1.wrapping_add(20u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																					let t96: R<1> = R([vceqq_u32(t95[0], t94[0])]);
																					let mut t97 = Z2;
																					let t98: R<1> = R([vandq_u32(t90[0], t96[0])]);
																					let t99: R<1> = R([vbicq_u32(t90[0], t96[0])]);
																					{
																						let t100 = splat64(((a12 as usize).wrapping_sub((((a1.wrapping_add(21u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																						t97 = R(core::array::from_fn(|r| vbslq_u32(t98[0], t100[r], t97[r])));
																					}
																					{
																						let t101: *const u8;
																						if (((a1.wrapping_add((20u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																							t101 = 0u64 as u64 as usize as *const u8;
																						} else {
																							let t102 = shr64(x2, 32u64 as u32);
																							let t103: R<1> = R([t102[0]]);
																							let t104 = splat((a1.wrapping_add(22u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																							let t105: R<1> = R([vceqq_u32(t104[0], t103[0])]);
																							let mut t106 = Z2;
																							let t107: R<1> = R([vandq_u32(t99[0], t105[0])]);
																							let t108: R<1> = R([vbicq_u32(t99[0], t105[0])]);
																							{
																								let t109 = splat64(((a13 as usize).wrapping_sub((((a1.wrapping_add(23u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																								t106 = R(core::array::from_fn(|r| vbslq_u32(t107[0], t109[r], t106[r])));
																							}
																							{
																								let t110: *const u8;
																								if (((a1.wrapping_add((22u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																									t110 = 0u64 as u64 as usize as *const u8;
																								} else {
																									let t111 = shr64(x2, 32u64 as u32);
																									let t112: R<1> = R([t111[0]]);
																									let t113 = splat((a1.wrapping_add(24u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																									let t114: R<1> = R([vceqq_u32(t113[0], t112[0])]);
																									let mut t115 = Z2;
																									let t116: R<1> = R([vandq_u32(t108[0], t114[0])]);
																									let t117: R<1> = R([vbicq_u32(t108[0], t114[0])]);
																									{
																										let t118 = splat64(((a14 as usize).wrapping_sub((((a1.wrapping_add(25u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																										t115 = R(core::array::from_fn(|r| vbslq_u32(t116[0], t118[r], t115[r])));
																									}
																									{
																										let t119: *const u8;
																										if (((a1.wrapping_add((24u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																											t119 = 0u64 as u64 as usize as *const u8;
																										} else {
																											let t120 = shr64(x2, 32u64 as u32);
																											let t121: R<1> = R([t120[0]]);
																											let t122 = splat((a1.wrapping_add(26u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																											let t123: R<1> = R([vceqq_u32(t122[0], t121[0])]);
																											let mut t124 = Z2;
																											let t125: R<1> = R([vandq_u32(t117[0], t123[0])]);
																											let t126: R<1> = R([vbicq_u32(t117[0], t123[0])]);
																											{
																												let t127 = splat64(((a15 as usize).wrapping_sub((((a1.wrapping_add(27u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																												t124 = R(core::array::from_fn(|r| vbslq_u32(t125[0], t127[r], t124[r])));
																											}
																											{
																												let t128: *const u8;
																												if (((a1.wrapping_add((26u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																													t128 = 0u64 as u64 as usize as *const u8;
																												} else {
																													let t129 = shr64(x2, 32u64 as u32);
																													let t130: R<1> = R([t129[0]]);
																													let t131 = splat((a1.wrapping_add(28u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																													let t132: R<1> = R([vceqq_u32(t131[0], t130[0])]);
																													let mut t133 = Z2;
																													let t134: R<1> = R([vandq_u32(t126[0], t132[0])]);
																													let t135: R<1> = R([vbicq_u32(t126[0], t132[0])]);
																													{
																														let t136 = splat64(((a16 as usize).wrapping_sub((((a1.wrapping_add(29u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																														t133 = R(core::array::from_fn(|r| vbslq_u32(t134[0], t136[r], t133[r])));
																													}
																													{
																														let t137: *const u8;
																														if (((a1.wrapping_add((28u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																															t137 = 0u64 as u64 as usize as *const u8;
																														} else {
																															let t138 = shr64(x2, 32u64 as u32);
																															let t139: R<1> = R([t138[0]]);
																															let t140 = splat((a1.wrapping_add(30u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																															let t141: R<1> = R([vceqq_u32(t140[0], t139[0])]);
																															let mut t142 = Z2;
																															let t143: R<1> = R([vandq_u32(t135[0], t141[0])]);
																															let t144: R<1> = R([vbicq_u32(t135[0], t141[0])]);
																															{
																																let t145 = splat64(((a17 as usize).wrapping_sub((((a1.wrapping_add(31u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																																t142 = R(core::array::from_fn(|r| vbslq_u32(t143[0], t145[r], t142[r])));
																															}
																															{
																																let t146: *const u8;
																																if (((a1.wrapping_add((30u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																	t146 = 0u64 as u64 as usize as *const u8;
																																} else {
																																	let t147 = shr64(x2, 32u64 as u32);
																																	let t148: R<1> = R([t147[0]]);
																																	let t149 = splat((a1.wrapping_add(32u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																																	let t150: R<1> = R([vceqq_u32(t149[0], t148[0])]);
																																	let mut t151 = Z2;
																																	let t152: R<1> = R([vandq_u32(t144[0], t150[0])]);
																																	let t153: R<1> = R([vbicq_u32(t144[0], t150[0])]);
																																	{
																																		let t154 = splat64(((a18 as usize).wrapping_sub((((a1.wrapping_add(33u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																																		t151 = R(core::array::from_fn(|r| vbslq_u32(t152[0], t154[r], t151[r])));
																																	}
																																	{
																																		let t155: *const u8;
																																		if (((a1.wrapping_add((32u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																			t155 = 0u64 as u64 as usize as *const u8;
																																		} else {
																																			let t156 = shr64(x2, 32u64 as u32);
																																			let t157: R<1> = R([t156[0]]);
																																			let t158 = splat((a1.wrapping_add(34u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																																			let t159: R<1> = R([vceqq_u32(t158[0], t157[0])]);
																																			let mut t160 = Z2;
																																			let t161: R<1> = R([vandq_u32(t153[0], t159[0])]);
																																			let t162: R<1> = R([vbicq_u32(t153[0], t159[0])]);
																																			{
																																				let t163 = splat64(((a19 as usize).wrapping_sub((((a1.wrapping_add(35u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																																				t160 = R(core::array::from_fn(|r| vbslq_u32(t161[0], t163[r], t160[r])));
																																			}
																																			{
																																				let t164: *const u8;
																																				if (((a1.wrapping_add((34u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																					t164 = 0u64 as u64 as usize as *const u8;
																																				} else {
																																					let t165 = shr64(x2, 32u64 as u32);
																																					let t166: R<1> = R([t165[0]]);
																																					let t167 = splat((a1.wrapping_add(36u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																																					let t168: R<1> = R([vceqq_u32(t167[0], t166[0])]);
																																					let mut t169 = Z2;
																																					let t170: R<1> = R([vandq_u32(t162[0], t168[0])]);
																																					let t171: R<1> = R([vbicq_u32(t162[0], t168[0])]);
																																					{
																																						let t172 = splat64(((a20 as usize).wrapping_sub((((a1.wrapping_add(37u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																																						t169 = R(core::array::from_fn(|r| vbslq_u32(t170[0], t172[r], t169[r])));
																																					}
																																					{
																																						let t173: *const u8;
																																						if (((a1.wrapping_add((36u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																							t173 = 0u64 as u64 as usize as *const u8;
																																						} else {
																																							let t174 = shr64(x2, 32u64 as u32);
																																							let t175: R<1> = R([t174[0]]);
																																							let t176 = splat((a1.wrapping_add(38u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																																							let t177: R<1> = R([vceqq_u32(t176[0], t175[0])]);
																																							let mut t178 = Z2;
																																							let t179: R<1> = R([vandq_u32(t171[0], t177[0])]);
																																							let t180: R<1> = R([vbicq_u32(t171[0], t177[0])]);
																																							{
																																								let t181 = splat64(((a21 as usize).wrapping_sub((((a1.wrapping_add(39u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																																								t178 = R(core::array::from_fn(|r| vbslq_u32(t179[0], t181[r], t178[r])));
																																							}
																																							{
																																								let t182: *const u8;
																																								if (((a1.wrapping_add((38u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																									t182 = 0u64 as u64 as usize as *const u8;
																																								} else {
																																									t182 = 0u64 as u64 as usize as *const u8;
																																								}
																																								let t183 = splat64(t182 as usize as u64);
																																								t178 = R(core::array::from_fn(|r| vbslq_u32(t180[0], t183[r], t178[r])));
																																							}
																																							let t184 = (bits(&t171).trailing_zeros() as usize).min(15);
																																							let t185 = core::mem::transmute::<R<2>, [u32; 32]>(t178);
																																							t173 = { let j = t184; (((t185[16 + j] as u64) << 32 | t185[j] as u64) as usize as *const u8) };
																																						}
																																						let t186 = splat64(t173 as usize as u64);
																																						t169 = R(core::array::from_fn(|r| vbslq_u32(t171[0], t186[r], t169[r])));
																																					}
																																					let t187 = (bits(&t162).trailing_zeros() as usize).min(15);
																																					let t188 = core::mem::transmute::<R<2>, [u32; 32]>(t169);
																																					t164 = { let j = t187; (((t188[16 + j] as u64) << 32 | t188[j] as u64) as usize as *const u8) };
																																				}
																																				let t189 = splat64(t164 as usize as u64);
																																				t160 = R(core::array::from_fn(|r| vbslq_u32(t162[0], t189[r], t160[r])));
																																			}
																																			let t190 = (bits(&t153).trailing_zeros() as usize).min(15);
																																			let t191 = core::mem::transmute::<R<2>, [u32; 32]>(t160);
																																			t155 = { let j = t190; (((t191[16 + j] as u64) << 32 | t191[j] as u64) as usize as *const u8) };
																																		}
																																		let t192 = splat64(t155 as usize as u64);
																																		t151 = R(core::array::from_fn(|r| vbslq_u32(t153[0], t192[r], t151[r])));
																																	}
																																	let t193 = (bits(&t144).trailing_zeros() as usize).min(15);
																																	let t194 = core::mem::transmute::<R<2>, [u32; 32]>(t151);
																																	t146 = { let j = t193; (((t194[16 + j] as u64) << 32 | t194[j] as u64) as usize as *const u8) };
																																}
																																let t195 = splat64(t146 as usize as u64);
																																t142 = R(core::array::from_fn(|r| vbslq_u32(t144[0], t195[r], t142[r])));
																															}
																															let t196 = (bits(&t135).trailing_zeros() as usize).min(15);
																															let t197 = core::mem::transmute::<R<2>, [u32; 32]>(t142);
																															t137 = { let j = t196; (((t197[16 + j] as u64) << 32 | t197[j] as u64) as usize as *const u8) };
																														}
																														let t198 = splat64(t137 as usize as u64);
																														t133 = R(core::array::from_fn(|r| vbslq_u32(t135[0], t198[r], t133[r])));
																													}
																													let t199 = (bits(&t126).trailing_zeros() as usize).min(15);
																													let t200 = core::mem::transmute::<R<2>, [u32; 32]>(t133);
																													t128 = { let j = t199; (((t200[16 + j] as u64) << 32 | t200[j] as u64) as usize as *const u8) };
																												}
																												let t201 = splat64(t128 as usize as u64);
																												t124 = R(core::array::from_fn(|r| vbslq_u32(t126[0], t201[r], t124[r])));
																											}
																											let t202 = (bits(&t117).trailing_zeros() as usize).min(15);
																											let t203 = core::mem::transmute::<R<2>, [u32; 32]>(t124);
																											t119 = { let j = t202; (((t203[16 + j] as u64) << 32 | t203[j] as u64) as usize as *const u8) };
																										}
																										let t204 = splat64(t119 as usize as u64);
																										t115 = R(core::array::from_fn(|r| vbslq_u32(t117[0], t204[r], t115[r])));
																									}
																									let t205 = (bits(&t108).trailing_zeros() as usize).min(15);
																									let t206 = core::mem::transmute::<R<2>, [u32; 32]>(t115);
																									t110 = { let j = t205; (((t206[16 + j] as u64) << 32 | t206[j] as u64) as usize as *const u8) };
																								}
																								let t207 = splat64(t110 as usize as u64);
																								t106 = R(core::array::from_fn(|r| vbslq_u32(t108[0], t207[r], t106[r])));
																							}
																							let t208 = (bits(&t99).trailing_zeros() as usize).min(15);
																							let t209 = core::mem::transmute::<R<2>, [u32; 32]>(t106);
																							t101 = { let j = t208; (((t209[16 + j] as u64) << 32 | t209[j] as u64) as usize as *const u8) };
																						}
																						let t210 = splat64(t101 as usize as u64);
																						t97 = R(core::array::from_fn(|r| vbslq_u32(t99[0], t210[r], t97[r])));
																					}
																					let t211 = (bits(&t90).trailing_zeros() as usize).min(15);
																					let t212 = core::mem::transmute::<R<2>, [u32; 32]>(t97);
																					t92 = { let j = t211; (((t212[16 + j] as u64) << 32 | t212[j] as u64) as usize as *const u8) };
																				}
																				let t213 = splat64(t92 as usize as u64);
																				t88 = R(core::array::from_fn(|r| vbslq_u32(t90[0], t213[r], t88[r])));
																			}
																			let t214 = (bits(&t81).trailing_zeros() as usize).min(15);
																			let t215 = core::mem::transmute::<R<2>, [u32; 32]>(t88);
																			t83 = { let j = t214; (((t215[16 + j] as u64) << 32 | t215[j] as u64) as usize as *const u8) };
																		}
																		let t216 = splat64(t83 as usize as u64);
																		t79 = R(core::array::from_fn(|r| vbslq_u32(t81[0], t216[r], t79[r])));
																	}
																	let t217 = (bits(&t72).trailing_zeros() as usize).min(15);
																	let t218 = core::mem::transmute::<R<2>, [u32; 32]>(t79);
																	t74 = { let j = t217; (((t218[16 + j] as u64) << 32 | t218[j] as u64) as usize as *const u8) };
																}
																let t219 = splat64(t74 as usize as u64);
																t70 = R(core::array::from_fn(|r| vbslq_u32(t72[0], t219[r], t70[r])));
															}
															let t220 = (bits(&t63).trailing_zeros() as usize).min(15);
															let t221 = core::mem::transmute::<R<2>, [u32; 32]>(t70);
															t65 = { let j = t220; (((t221[16 + j] as u64) << 32 | t221[j] as u64) as usize as *const u8) };
														}
														let t222 = splat64(t65 as usize as u64);
														t61 = R(core::array::from_fn(|r| vbslq_u32(t63[0], t222[r], t61[r])));
													}
													let t223 = (bits(&t54).trailing_zeros() as usize).min(15);
													let t224 = core::mem::transmute::<R<2>, [u32; 32]>(t61);
													t56 = { let j = t223; (((t224[16 + j] as u64) << 32 | t224[j] as u64) as usize as *const u8) };
												}
												let t225 = splat64(t56 as usize as u64);
												t52 = R(core::array::from_fn(|r| vbslq_u32(t54[0], t225[r], t52[r])));
											}
											let t226 = (bits(&t45).trailing_zeros() as usize).min(15);
											let t227 = core::mem::transmute::<R<2>, [u32; 32]>(t52);
											t47 = { let j = t226; (((t227[16 + j] as u64) << 32 | t227[j] as u64) as usize as *const u8) };
										}
										let t228 = splat64(t47 as usize as u64);
										t43 = R(core::array::from_fn(|r| vbslq_u32(t45[0], t228[r], t43[r])));
									}
									let t229 = (bits(&t36).trailing_zeros() as usize).min(15);
									let t230 = core::mem::transmute::<R<2>, [u32; 32]>(t43);
									t38 = { let j = t229; (((t230[16 + j] as u64) << 32 | t230[j] as u64) as usize as *const u8) };
								}
								let t231 = splat64(t38 as usize as u64);
								t34 = R(core::array::from_fn(|r| vbslq_u32(t36[0], t231[r], t34[r])));
							}
							let t232 = (bits(&t27).trailing_zeros() as usize).min(15);
							let t233 = core::mem::transmute::<R<2>, [u32; 32]>(t34);
							t29 = { let j = t232; (((t233[16 + j] as u64) << 32 | t233[j] as u64) as usize as *const u8) };
						}
						let t234 = splat64(t29 as usize as u64);
						t25 = R(core::array::from_fn(|r| vbslq_u32(t27[0], t234[r], t25[r])));
					}
					let t235 = (bits(&t18).trailing_zeros() as usize).min(15);
					let t236 = core::mem::transmute::<R<2>, [u32; 32]>(t25);
					t20 = { let j = t235; (((t236[16 + j] as u64) << 32 | t236[j] as u64) as usize as *const u8) };
				}
				let t237 = splat64(t20 as usize as u64);
				t16 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t237[r], t16[r])));
			}
			let t238 = (bits(&t9).trailing_zeros() as usize).min(15);
			let t239 = core::mem::transmute::<R<2>, [u32; 32]>(t16);
			t11 = { let j = t238; (((t239[16 + j] as u64) << 32 | t239[j] as u64) as usize as *const u8) };
		}
		let t240 = splat64(t11 as usize as u64);
		t7 = R(core::array::from_fn(|r| vbslq_u32(t9[0], t240[r], t7[r])));
	}
	let t241: R<1> = R([x2[0]]);
	let t242: R<1> = R([t241[0]]);
	res = t7 + cat_w(t242, Z1);
	return res;
}

/// `member_kill`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida9ad150f720ec3c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x3: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x1b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3: R<1> = R([vceqzq_u32(t2[0])]);
	let t4: R<1> = R([vandq_u32(t3[0], live[0])]);
	if any(&t4) {
		let t5 = ix_on(live, t0);
		let t6 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t5, 80);
		let t7 = ix_on(live, t0);
		let t8 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t7, 80);
		let t9 = i802454d4e888592b(l, lid0, live, t8);
		let t10: R<1> = R([vaddq_u32(t9[0], x2[0])]);
		let t11 = splat(1u32);
		let t12 = i2d573bf9f58babea(l, lid0, live, t6, t10, t11);
		res = R([t12[0]]);
		return res;
	}
	let t13 = ix_on(live, t0);
	let t14 = ld_u64(x1b as *const u8, t13, 80);
	let t15 = ia753b3d7000d7a5e(l, lid0, live, t14, x2);
	let t16: R<1> = R([vmvnq_u32(t15[0])]);
	let t17: R<1> = R([vbicq_u32(live[0], t16[0])]);
	let mut t18: R<1> = t16;
	if any(&t17) {
		let t19 = ix_on(t17, t0);
		let t20 = ld_u64(x1b as *const u8, t19, 80);
		let t21: R<1>;
		let t22 = bits(&t17);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<2>, [u32; 32]>(t20);
			let t24 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t25 = [0u32; 16];
			let mut t26 = t22;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = i25cb169f4e441ea2(l, lid0, splat(u32::MAX), ((t23[16 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j]);
				t25[j] = vgetq_lane_u32::<0>(t27[0]);
			}
			t21 = core::mem::transmute::<[u32; 16], R<1>>(t25);
		} else {
			t21 = ic058af8fee966a2d(l, lid0, t17, t20, x2);
		}
		let t28 = splat(0i32 as u32);
		let t29: R<1> = R([vcgeq_s32(vreinterpretq_s32_u32(t21[0]), vreinterpretq_s32_u32(t28[0]))]);
		t18 = R([vbslq_u32(t17[0], t29[0], t18[0])]);
	}
	let t30: R<1> = R([vandq_u32(live[0], t18[0])]);
	{
		let t31 = splat(4294967295u32);
		res = R([vbslq_u32(t30[0], t31[0], res[0])]);
		live = R([vbicq_u32(live[0], t30[0])]);
	}
	if any(&live) {
		let t32 = ix_on(live, t0);
		let t33 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t32, 80);
		let t34 = ix_on(live, t0);
		let t35 = ld_u64(x1b as *const u8, t34, 80);
		let t36 = ix_on(live, t0);
		let t37 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t36, 80);
		let t38 = i4edd2b09958ea7ad(l, lid0, live, x0, t33, t35, x2, t37);
		x4 = ic4212d2e419de5ad(l, lid0, live, t38.as_ptr() as *const u8, 0u32);
		let mut t39 = live;
		loop {
			let t40 = splat(4294967295u32);
			let t41: R<1> = R([vcneq_u32(x4[0], t40[0])]);
			t39 = R([vandq_u32(t39[0], t41[0])]);
			if !any(&t39) { break; }
			x5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x6 = 0u32;
			let mut t42 = t39;
			loop {
				let t43 = ix_on(t42, t0);
				let t44 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t43, 80);
				let t45 = splat(x6);
				let t46: R<1> = R([vcltq_u32(t45[0], t44[0])]);
				let t47: R<1> = R([vandq_u32(t46[0], x5[0])]);
				t42 = R([vandq_u32(t42[0], t47[0])]);
				if !any(&t42) { break; }
				let t48 = splat(x6);
				let t49 = ied96a5110da2f867(l, lid0, t42, (t38.as_ptr() as *const u8).wrapping_add(184u64 as usize), 0u32, x4, t48);
				let t50 = ix_on(t42, t0);
				let t51 = ld_u64(x1b as *const u8, t50, 80);
				let t52: R<2>;
				let t53 = bits(&t42);
				if t53.count_ones() <= 2 {
					let t54 = core::mem::transmute::<R<2>, [u32; 32]>(t51);
					let t55 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t56 = [0u32; 32];
					let mut t57 = t53;
					while t57 != 0 {
						let j = t57.trailing_zeros() as usize;
						t57 &= t57 - 1;
						let t58 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t54[16 + j] as u64) << 32 | t54[j] as u64) as usize as *const u8, t55[j], x6);
						let t59: u64 = t58 as u64;
						t56[j] = t59 as u32;
						t56[16 + j] = (t59 >> 32) as u32;
					}
					t52 = core::mem::transmute::<[u32; 32], R<2>>(t56);
				} else {
					let t60 = splat(x6);
					t52 = ida10d64194e4ab8c(l, lid0, t42, t51, x2, t60);
				}
				let t61 = eq64(t49, t52);
				x5 = R([vbslq_u32(t42[0], t61[0], x5[0])]);
				let t62: R<1> = R([vandq_u32(t42[0], live[0])]);
				let t63 = x6;
				x6 = x6.wrapping_add(1u32);
			}
			let t64: R<1> = R([vandq_u32(t39[0], x5[0])]);
			{
				res = R([vbslq_u32(t64[0], x4[0], res[0])]);
				live = R([vbicq_u32(live[0], t64[0])]);
			}
			let t65: R<1> = R([vandq_u32(t39[0], live[0])]);
			x4 = ic4212d2e419de5ad(l, lid0, t65, t38.as_ptr() as *const u8, 0u32);
			t39 = R([vandq_u32(t39[0], live[0])]);
		}
		if any(&live) {
			let t66 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t66[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

