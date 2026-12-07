//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_outputs`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i070fe46b8ae13ed8(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<1>, x10: u32, x11: R<2>, x12: R<1>) -> R<1> {
    let a0: *const u8 = (x6.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x13: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x14, mut x17, mut x18, mut x20, mut x21, mut x22, mut x23, mut x25, mut x26, mut x27] = [Z1; 10];
	let [mut x16, mut x19, mut x24] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = ie3f59bb709e17b41(l, lid0, live, t0, x9);
	let t2 = i432ee795c44c84ee(l, lid0, live, t1);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4 = ne64(x11, splat64(0u64));
		let t5: R<1> = R([vandq_u32(t3[0], t4[0])]);
		{
			let t6 = bits(&t5);
			if t6.count_ones() <= 2 {
				let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
				let t8 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], 1i32, 4294967295u32, 0u32);
				}
			} else {
				let t10 = splat64(x7 as usize as u64);
				let t11 = iota(x8);
				let t12 = splat(1i32 as u32);
				let t13 = splat(4294967295u32);
				let t14 = Z1;
				i69f38b0511cbefe1(l, lid0, t5, t10, t11, x11, x12, t12, t13, t14);
			}
		}
		let t15 = splat(1u32);
		res = R([vbslq_u32(t3[0], t15[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t16 = splat64(x2 as usize as u64);
		let t17 = splat64(x3 as usize as u64);
		let t18 = splat64(x4 as usize as u64);
		let t19 = iota(x8);
		let t20 = id85e75270821c834(l, lid0, live, arg0, x1, t16, t17, t18, x6, x7, t19);
		let t21: R<1>;
		let t22 = bits(&live);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
			let mut t24 = [0u32; 8];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i3676fc6df2705439(l, lid0, x1, x7, x8.wrapping_add(j as u32), t23[j]);
				t24[j] = if t26 { u32::MAX } else { 0 };
			}
			t21 = core::mem::transmute::<[u32; 8], R<1>>(t24);
		} else {
			t21 = i3219960a3ffaeac8(l, lid0, live, x1, x7, x8, x9);
		}
		let t27: R<1> = R([vmvnq_u32(t21[0])]);
		let t28: R<1> = R([vandq_u32(live[0], t27[0])]);
		if any(&t28) {
			let t29 = i24c253d8b8289398(l, lid0, t28, t20.as_ptr() as *const u8, 0u32, x5, x9, x10, x11, x12);
			res = R([vbslq_u32(t28[0], t29[0], res[0])]);
			live = R([vbicq_u32(live[0], t28[0])]);
		}
		if any(&live) {
			let t30: R<1>;
			let t31 = bits(&live);
			if t31.count_ones() <= 2 {
				let mut t32 = [0u32; 8];
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
					t32[j] = t34;
				}
				t30 = core::mem::transmute::<[u32; 8], R<1>>(t32);
			} else {
				let t35 = splat64(x7 as usize as u64);
				let t36 = splat(1u32);
				t30 = i5eb6b67aede8ef98(l, lid0, live, t35, t19, t36);
			}
			let t37 = ix_on(live, t30);
			x14 = ld_u32(x7 as *const u8, t37, 1);
			let t38 = splat64(arg0 as usize as u64);
			let t39 = splat64(x2 as usize as u64);
			let t40 = splat64(x3 as usize as u64);
			let t41 = splat64(a0 as usize as u64);
			let t42 = i3a93a59dfc129fa1(l, lid0, live, t38, t39, x14, t40, t41);
			let t43: R<2>;
			let t44 = bits(&live);
			if t44.count_ones() <= 2 {
				let t45 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
				let mut t46 = [0u32; 16];
				let mut t47 = t44;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x2, t45[j]);
					let t49: u64 = t48 as u64;
					t46[j] = t49 as u32;
					t46[8 + j] = (t49 >> 32) as u32;
				}
				t43 = core::mem::transmute::<[u32; 16], R<2>>(t46);
			} else {
				let t50 = splat64(x2 as usize as u64);
				t43 = i075147a08bfd61a8(l, lid0, live, t50, x14);
			}
			x16 = t43;
			let t51 = Z1;
			x17 = t51;
			let mut t52: bool = x10 == 1u32;
			if !t52 {
				t52 = x10 == 2u32;
			}
			if t52 {
				let t53: R<1>;
				let t54 = bits(&live);
				if t54.count_ones() <= 2 {
					let t55 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
					let mut t56 = [0u32; 8];
					let mut t57 = t54;
					while t57 != 0 {
						let j = t57.trailing_zeros() as usize;
						t57 &= t57 - 1;
						let t58 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), x1, t55[j]);
						t56[j] = t58;
					}
					t53 = core::mem::transmute::<[u32; 8], R<1>>(t56);
				} else {
					let t59 = splat64(x1 as usize as u64);
					t53 = iad5df55d7c5124bd(l, lid0, live, t59, x9);
				}
				x18 = t53;
				let t60 = iota(0u32);
				let t61: R<1> = R([vmulq_u32(t60[0], vdupq_n_u32(176))]);
				let t62: R<1> = R([vmulhiq_u32(t60[0], vdupq_n_u32(176))]);
				let t63 = cat_w(lo(t61), lo(t62));
				let t64 = splat64((t42.as_ptr() as *const u8) as usize as u64) + t63;
				let t65 = cat_w(lo(t64), hi(t64));
				x19 = i4ca75d114274558d(l, lid0, live, t20.as_ptr() as *const u8, 0u32, t65, x16, x9);
				x20 = R([x19[0]]);
				let t66 = shr64(x19, 32u64 as u32);
				x21 = R([t66[0]]);
				let t67: R<1>;
				let t68 = bits(&live);
				if t68.count_ones() <= 2 {
					let t69 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
					let t70 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
					let mut t71 = [0u32; 8];
					let mut t72 = t68;
					while t72 != 0 {
						let j = t72.trailing_zeros() as usize;
						t72 &= t72 - 1;
						let t73: *const u8 = ((t42.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
						let t74 = i593b73a74dc2020d(l, lid0, splat(u32::MAX), t73, t69[j], t70[j]);
						t71[j] = vgetq_lane_u32::<0>(t74[0]);
					}
					t67 = core::mem::transmute::<[u32; 8], R<1>>(t71);
				} else {
					t67 = i56d3038266ff5ea4(l, lid0, live, t42.as_ptr() as *const u8, 0u32, x21, x20);
				}
				x22 = t67;
				let mut t75 = live;
				loop {
					let t76 = splat(4294967295u32);
					let t77: R<1> = R([vcneq_u32(x22[0], t76[0])]);
					t75 = R([vandq_u32(t75[0], t77[0])]);
					if !any(&t75) { break; }
					let t78: R<1> = R([vmulq_u32(t60[0], vdupq_n_u32(176))]);
					let t79: R<1> = R([vmulhiq_u32(t60[0], vdupq_n_u32(176))]);
					let t80 = cat_w(lo(t78), lo(t79));
					let t81 = splat64((t42.as_ptr() as *const u8) as usize as u64) + t80;
					let t82 = cat_w(lo(t81), hi(t81));
					let t83 = ibd43cacd30185062(l, lid0, t75, t20.as_ptr() as *const u8, 0u32, t82, x16, x9, x22);
					let t84: R<1> = R([vandq_u32(t75[0], t83[0])]);
					{
						let t85 = ne64(x11, splat64(0u64));
						let t86: R<1> = R([vandq_u32(t84[0], t85[0])]);
						{
							let t87: R<1> = R([vaddq_u32(x12[0], x17[0])]);
							let t88 = bits(&t86);
							if t88.count_ones() <= 2 {
								let t89 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
								let t90 = core::mem::transmute::<R<1>, [u32; 8]>(t87);
								let t91 = core::mem::transmute::<R<1>, [u32; 8]>(x18);
								let t92 = core::mem::transmute::<R<1>, [u32; 8]>(x22);
								let mut t93 = t88;
								while t93 != 0 {
									let j = t93.trailing_zeros() as usize;
									t93 &= t93 - 1;
									i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t89[8 + j] as u64) << 32 | t89[j] as u64) as usize as *const u8, t90[j], 1i32, t91[j], t92[j]);
								}
							} else {
								let t94 = splat64(x7 as usize as u64);
								let t95 = splat(1i32 as u32);
								i69f38b0511cbefe1(l, lid0, t86, t94, t19, x11, t87, t95, x18, x22);
							}
						}
						let t96 = x17;
						x17 = R([vsubq_u32(x17[0], t84[0])]);
					}
					let t97: R<1> = R([vandq_u32(t75[0], live[0])]);
					let t98: R<1>;
					let t99 = bits(&t97);
					if t99.count_ones() <= 2 {
						let t100 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
						let t101 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
						let t102 = core::mem::transmute::<R<1>, [u32; 8]>(x22);
						let mut t103 = [0u32; 8];
						let mut t104 = t99;
						while t104 != 0 {
							let j = t104.trailing_zeros() as usize;
							t104 &= t104 - 1;
							let t105: *const u8 = ((t42.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t106 = i163593fe71dde785(l, lid0, splat(u32::MAX), t105, t100[j], t101[j], t102[j]);
							t103[j] = vgetq_lane_u32::<0>(t106[0]);
						}
						t98 = core::mem::transmute::<[u32; 8], R<1>>(t103);
					} else {
						let t107: R<1> = R([vmulq_u32(t60[0], vdupq_n_u32(176))]);
						let t108: R<1> = R([vmulhiq_u32(t60[0], vdupq_n_u32(176))]);
						let t109 = cat_w(lo(t107), lo(t108));
						let t110 = splat64((t42.as_ptr() as *const u8) as usize as u64) + t109;
						let t111 = cat_w(lo(t110), hi(t110));
						t98 = if75fca6ecef52684(l, lid0, t97, t111, x21, x20, x22);
					}
					x22 = t98;
				}
				res = R([vbslq_u32(live[0], x17[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
			if any(&live) {
				if ((x10) == (3u32)) {
					x23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					let t112 = iota(0u32);
					let t113: R<1> = R([vmulq_u32(t112[0], vdupq_n_u32(176))]);
					let t114: R<1> = R([vmulhiq_u32(t112[0], vdupq_n_u32(176))]);
					let t115 = cat_w(lo(t113), lo(t114));
					let t116 = splat64((t42.as_ptr() as *const u8) as usize as u64) + t115;
					let t117 = cat_w(lo(t116), hi(t116));
					x24 = i4ca75d114274558d(l, lid0, live, t20.as_ptr() as *const u8, 0u32, t117, x16, x9);
					x25 = R([x24[0]]);
					let t118 = shr64(x24, 32u64 as u32);
					x26 = R([t118[0]]);
					let t119: R<1>;
					let t120 = bits(&live);
					if t120.count_ones() <= 2 {
						let t121 = core::mem::transmute::<R<1>, [u32; 8]>(x26);
						let t122 = core::mem::transmute::<R<1>, [u32; 8]>(x25);
						let mut t123 = [0u32; 8];
						let mut t124 = t120;
						while t124 != 0 {
							let j = t124.trailing_zeros() as usize;
							t124 &= t124 - 1;
							let t125: *const u8 = ((t42.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t126 = i593b73a74dc2020d(l, lid0, splat(u32::MAX), t125, t121[j], t122[j]);
							t123[j] = vgetq_lane_u32::<0>(t126[0]);
						}
						t119 = core::mem::transmute::<[u32; 8], R<1>>(t123);
					} else {
						t119 = i56d3038266ff5ea4(l, lid0, live, t42.as_ptr() as *const u8, 0u32, x26, x25);
					}
					x27 = t119;
					let mut t127 = live;
					loop {
						let t128 = splat(4294967295u32);
						let t129: R<1> = R([vcneq_u32(x27[0], t128[0])]);
						let t130: R<1> = R([vmvnq_u32(x23[0])]);
						let t131: R<1> = R([vandq_u32(t129[0], t130[0])]);
						t127 = R([vandq_u32(t127[0], t131[0])]);
						if !any(&t127) { break; }
						let t132: R<1> = R([vmulq_u32(t112[0], vdupq_n_u32(176))]);
						let t133: R<1> = R([vmulhiq_u32(t112[0], vdupq_n_u32(176))]);
						let t134 = cat_w(lo(t132), lo(t133));
						let t135 = splat64((t42.as_ptr() as *const u8) as usize as u64) + t134;
						let t136 = cat_w(lo(t135), hi(t135));
						let t137 = ibd43cacd30185062(l, lid0, t127, t20.as_ptr() as *const u8, 0u32, t136, x16, x9, x27);
						x23 = R([vbslq_u32(t127[0], t137[0], x23[0])]);
						let t138: R<1> = R([vandq_u32(t127[0], live[0])]);
						let t139: R<1>;
						let t140 = bits(&t138);
						if t140.count_ones() <= 2 {
							let t141 = core::mem::transmute::<R<1>, [u32; 8]>(x26);
							let t142 = core::mem::transmute::<R<1>, [u32; 8]>(x25);
							let t143 = core::mem::transmute::<R<1>, [u32; 8]>(x27);
							let mut t144 = [0u32; 8];
							let mut t145 = t140;
							while t145 != 0 {
								let j = t145.trailing_zeros() as usize;
								t145 &= t145 - 1;
								let t146: *const u8 = ((t42.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
								let t147 = i163593fe71dde785(l, lid0, splat(u32::MAX), t146, t141[j], t142[j], t143[j]);
								t144[j] = vgetq_lane_u32::<0>(t147[0]);
							}
							t139 = core::mem::transmute::<[u32; 8], R<1>>(t144);
						} else {
							let t148: R<1> = R([vmulq_u32(t112[0], vdupq_n_u32(176))]);
							let t149: R<1> = R([vmulhiq_u32(t112[0], vdupq_n_u32(176))]);
							let t150 = cat_w(lo(t148), lo(t149));
							let t151 = splat64((t42.as_ptr() as *const u8) as usize as u64) + t150;
							let t152 = cat_w(lo(t151), hi(t151));
							t139 = if75fca6ecef52684(l, lid0, t138, t152, x26, x25, x27);
						}
						x27 = t139;
					}
					let t153: R<1>;
					let t154 = bits(&live);
					if t154.count_ones() <= 2 {
						let t155 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
						let mut t156 = [0u32; 8];
						let mut t157 = t154;
						while t157 != 0 {
							let j = t157.trailing_zeros() as usize;
							t157 &= t157 - 1;
							let t158 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), x1, t155[j]);
							t156[j] = if t158 { u32::MAX } else { 0 };
						}
						t153 = core::mem::transmute::<[u32; 8], R<1>>(t156);
					} else {
						let t159 = splat64(x1 as usize as u64);
						t153 = i9b718872bf565273(l, lid0, live, t159, x9);
					}
					let t160: R<1> = R([vshrq_n_u32::<31>(x23[0])]);
					let t161: R<1> = R([vshrq_n_u32::<31>(t153[0])]);
					let t162: R<1> = R([vcneq_u32(t160[0], t161[0])]);
					let mut t163 = Z1;
					let t164: R<1> = R([vandq_u32(live[0], t162[0])]);
					let t165: R<1> = R([vbicq_u32(live[0], t162[0])]);
					{
						let t166 = splat(1u32);
						t163 = R([vbslq_u32(t164[0], t166[0], t163[0])]);
					}
					{
						t163 = R([vbslq_u32(t165[0], t51[0], t163[0])]);
					}
					x17 = t163;
				} else {
					let t167 = iota(0u32);
					let t168: R<1> = R([vmulq_u32(t167[0], vdupq_n_u32(176))]);
					let t169: R<1> = R([vmulhiq_u32(t167[0], vdupq_n_u32(176))]);
					let t170 = cat_w(lo(t168), lo(t169));
					let t171 = splat64((t42.as_ptr() as *const u8) as usize as u64) + t170;
					let t172 = cat_w(lo(t171), hi(t171));
					let t173 = ie0e8d0c2e018c8f0(l, lid0, live, t20.as_ptr() as *const u8, 0u32, t172, x16, x9);
					let mut t174 = Z1;
					let t175: R<1> = R([vandq_u32(live[0], t173[0])]);
					let t176: R<1> = R([vbicq_u32(live[0], t173[0])]);
					{
						let t177 = splat(1u32);
						t174 = R([vbslq_u32(t175[0], t177[0], t174[0])]);
					}
					{
						t174 = R([vbslq_u32(t176[0], t51[0], t174[0])]);
					}
					x17 = t174;
				}
				let t178 = splat(1u32);
				let t179: R<1> = R([vceqq_u32(x17[0], t178[0])]);
				let t180 = ne64(x11, splat64(0u64));
				let t181: R<1> = R([vandq_u32(t179[0], t180[0])]);
				let t182: R<1> = R([vandq_u32(live[0], t181[0])]);
				{
					let t183 = bits(&t182);
					if t183.count_ones() <= 2 {
						let t184 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
						let t185 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
						let mut t186 = t183;
						while t186 != 0 {
							let j = t186.trailing_zeros() as usize;
							t186 &= t186 - 1;
							i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t184[8 + j] as u64) << 32 | t184[j] as u64) as usize as *const u8, t185[j], 1i32, 4294967295u32, 0u32);
						}
					} else {
						let t187 = splat64(x7 as usize as u64);
						let t188 = splat(1i32 as u32);
						let t189 = splat(4294967295u32);
						i69f38b0511cbefe1(l, lid0, t182, t187, t19, x11, x12, t188, t189, t51);
					}
				}
				res = R([vbslq_u32(live[0], x17[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `ukl_fence_device`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i072aa7279677628a(l: &Launch, lid0: u32, k: R<1>) {
	let mut live = k;
	core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
}

/// `plan_order_patterns_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i072ef03725f435f8(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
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
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: bool = false;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u64 = 0;
	let mut x36: u32 = 0;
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		ie34eeefabad0d2de(l, lid0, live, x11, x12);
		x14 = (x11.wrapping_add(516usize) as *const u32).read_unaligned();
		x15 = (x11.wrapping_add(512usize) as *const u32).read_unaligned();
		x16 = 0u32;
		loop {
			if !(x16 < x15) { break; }
			(x11.wrapping_add((x14.wrapping_add(8u32.wrapping_mul(x16)) as u64) as usize) as *mut u32).write_unaligned(0u32);
			(x11.wrapping_add((x14.wrapping_add(8u32.wrapping_mul(x16)).wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
			let t11 = x16;
			x16 = x16.wrapping_add(1u32);
		}
		let t12 = i85914681fa19ffe0(l, lid0, live, x11, (x11.wrapping_add(480usize) as *const u32).read_unaligned());
		(x11.wrapping_add(508usize) as *mut u32).write_unaligned(t12);
		x17 = (x11.wrapping_add(528usize) as *const u32).read_unaligned();
		x18 = 0u32;
		x19 = (x11.wrapping_add(484usize) as *const u32).read_unaligned();
		't13: loop {
			if !(x18 < x19) { break; }
			't14: {
				if (((x12.wrapping_add(((((336u32).wrapping_add((1712u32).wrapping_mul(x18))).wrapping_add(16u32)) as u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
					break 't14;
				}
				x20 = (x11.wrapping_add(((x11.wrapping_add(((x11.wrapping_add(520usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(x18)) as u64) as usize) as *const u32).read_unaligned().wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
				if ((x20) > (x17)) {
					x17 = x20;
				}
			}
			let t15 = x18;
			x18 = x18.wrapping_add(1u32);
		}
		(x11.wrapping_add(528usize) as *mut u32).write_unaligned(x17);
		x21 = 336u32.wrapping_add(1712u32.wrapping_mul((x11.wrapping_add(484usize) as *const u32).read_unaligned())).wrapping_add(4u32.wrapping_mul((x11.wrapping_add(484usize) as *const u32).read_unaligned()));
		x22 = 0u32;
		x23 = 0u32;
		x24 = (x13.wrapping_add(320usize) as *const u32).read_unaligned();
		't16: loop {
			if !(x23 < x24) { break; }
			't17: {
				x25 = (x13.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x23).wrapping_add(0u32))) as u64) as usize) as *const u32).read_unaligned();
				x26 = (x13.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x23).wrapping_add(3u32))) as u64) as usize) as *const u32).read_unaligned();
				x27 = (x13.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x23).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned();
				let t18: u32;
				if ((x26) != (4294967295u32)) {
					t18 = x26;
				} else {
					t18 = x27;
				}
				x28 = t18;
				let mut t19: bool = x25 == 0u32;
				if !t19 {
					t19 = x28 == 4294967295u32;
				}
				if t19 {
					break 't17;
				}
				x29 = 0i32 != 0;
				x30 = 0u32;
				't20: loop {
					let mut t21: bool = x30 < x15;
					if t21 {
						t21 = !x29;
					}
					if !t21 { break; }
					't22: {
						if (((x11.wrapping_add((((x14).wrapping_add((8u32).wrapping_mul(x30))) as u64) as usize) as *const u32).read_unaligned()) != (x25)) {
							break 't22;
						}
						x31 = (x11.wrapping_add((x14.wrapping_add(8u32.wrapping_mul(x30)).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
						x32 = x31.wrapping_shr(16u32 as u32);
						x33 = x31.wrapping_shr(8u32 as u32) & 255u32;
						x34 = 0u32;
						x35 = 0u64;
						x36 = 0u32;
						loop {
							if !(x36 < 16u32) { break; }
							if (((((x32).wrapping_shr((x36) as u32)) & (1u32))) != (0u32)) {
								x35 = x35 | (x36 as u64).wrapping_shl((4u32.wrapping_mul(x34) as u64) as u32);
								let t23 = x34;
								x34 = x34.wrapping_add(1u32);
							}
							let t24 = x36;
							x36 = x36.wrapping_add(1u32);
						}
						if ((x33) != (0u32)) {
							x35 = x35 | (x33.wrapping_sub(1u32) as u64).wrapping_shl((4u32.wrapping_mul(x34) as u64) as u32);
							let t25 = x34;
							x34 = x34.wrapping_add(1u32);
						}
						let t26 = i9b383bed230ac782(l, lid0, live, arg0, x28, x35, x34);
						x29 = !t26;
					}
					let t27 = x30;
					x30 = x30.wrapping_add(1u32);
				}
				if x29 {
					(x12.wrapping_add((x21.wrapping_add(4u32.wrapping_mul(x22)) as u64) as usize) as *mut u32).write_unaligned(x25);
					let t28 = x22;
					x22 = x22.wrapping_add(1u32);
				}
			}
			let t29 = x23;
			x23 = x23.wrapping_add(1u32);
		}
		(x12.wrapping_add(324usize) as *mut u32).write_unaligned(x22);
	}
}

/// `ch_aggregates_own`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i073130b72c4c9f6b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x8, mut x10, mut x13, mut x14, mut x15, mut x16, mut x17, mut x19, mut x20, mut x21] = [Z1; 10];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = i60a2dbc96efbf7d7(l, lid0, live, x0, x2, x3);
	x5 = 2560u32.wrapping_add(24u32.wrapping_mul(x3));
	x6 = (x0.wrapping_add((x5 as u64) as usize) as *const u32).read_unaligned();
	x7 = (x0.wrapping_add((x5.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x9 = ia80f618f19906b5e(l, lid0, live, x0, x3, &mut x8);
	let t0 = ibf656b86d44ffbe5(l, lid0, live, x0, x9, x8);
	x10 = splat(x7.wrapping_sub(t0));
	x11 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x11);
		let t3: R<1> = R([vcltq_u32(t2[0], x8[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		x12 = x9.wrapping_add(184u32.wrapping_mul(x11));
		let t4: R<1>;
		let t5 = bits(&t1);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x0, x12, 32u32);
				t6[j] = t8;
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			let t9 = i364c5a67ee7f8991(l, lid0, t1, x0, x12, 32u32);
			t4 = splat(t9);
		}
		x13 = t4;
		let t10: R<1>;
		let t11 = bits(&t1);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 8];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x0, x12, 36u32);
				t12[j] = t14;
			}
			t10 = core::mem::transmute::<[u32; 8], R<1>>(t12);
		} else {
			let t15 = i364c5a67ee7f8991(l, lid0, t1, x0, x12, 36u32);
			t10 = splat(t15);
		}
		x14 = t10;
		let t16 = Z1;
		let t17: R<1> = R([vcgtq_u32(x13[0], t16[0])]);
		let mut t18 = Z1;
		let t19: R<1> = R([vandq_u32(t1[0], t17[0])]);
		let t20: R<1> = R([vbicq_u32(t1[0], t17[0])]);
		{
			t18 = R([vbslq_u32(t19[0], t16[0], t18[0])]);
		}
		{
			let t21 = splat(1u32);
			t18 = R([vbslq_u32(t20[0], t21[0], t18[0])]);
		}
		x15 = t18;
		let mut t22 = t1;
		loop {
			let t23 = splat(2u32);
			let t24: R<1> = R([vcltq_u32(x15[0], t23[0])]);
			t22 = R([vandq_u32(t22[0], t24[0])]);
			if !any(&t22) { break; }
			let t25 = splat(x6);
			let t26: R<1> = R([vaddq_u32(t25[0], x10[0])]);
			let t27: R<1> = R([vmulq_u32(x15[0], x13[0])]);
			let t28: R<1> = R([vaddq_u32(t26[0], t27[0])]);
			let t29 = splat(4u32);
			let t30: R<1> = R([vmulq_u32(t29[0], t28[0])]);
			let t31 = splat(x2);
			let t32: R<1> = R([vaddq_u32(t31[0], t30[0])]);
			let t33 = ix_on(t22, t32);
			x16 = ld_u32(x0 as *const u8, t33, 1);
			let t34 = splat(48u32);
			x17 = R([vaddq_u32(x16[0], t34[0])]);
			x18 = 0u32;
			let t35 = splat(24u32);
			let t36: R<1> = R([vaddq_u32(x16[0], t35[0])]);
			let t37 = ix_on(t22, t36);
			x19 = ld_u32(x0 as *const u8, t37, 1);
			let mut t38 = t22;
			loop {
				let t39 = splat(x18);
				let t40: R<1> = R([vcltq_u32(t39[0], x19[0])]);
				t38 = R([vandq_u32(t38[0], t40[0])]);
				if !any(&t38) { break; }
				let t41: R<1> = R([vaddq_u32(x17[0], t29[0])]);
				let t42 = ix_on(t38, t41);
				x20 = ld_u32(x0 as *const u8, t42, 1);
				let t43 = splat(12u32);
				let t44: R<1> = R([vaddq_u32(x17[0], t43[0])]);
				let t45 = ix_on(t38, t44);
				x21 = ld_u32(x0 as *const u8, t45, 1);
				let t46 = splat(255u32);
				let t47: R<1> = R([vandq_u32(x21[0], t46[0])]);
				let t48: R<1> = R([vceqq_u32(t47[0], t46[0])]);
				let t49 = splat(2147483648u32);
				let t50: R<1> = R([vandq_u32(x20[0], t49[0])]);
				let t51: R<1> = R([vceqq_u32(t50[0], t16[0])]);
				let t52: R<1> = R([vandq_u32(t48[0], t51[0])]);
				let t53: R<1> = R([vandq_u32(t38[0], t52[0])]);
				let mut t54: R<1> = t52;
				if any(&t53) {
					let t55 = splat(x4);
					let t56: R<1> = R([vceqq_u32(x20[0], t55[0])]);
					let t57: R<1> = R([vbicq_u32(t53[0], t56[0])]);
					let mut t58: R<1> = t56;
					if any(&t57) {
						let t59: R<1>;
						let t60 = bits(&t57);
						if t60.count_ones() <= 2 {
							let t61 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
							let mut t62 = [0u32; 8];
							let mut t63 = t60;
							while t63 != 0 {
								let j = t63.trailing_zeros() as usize;
								t63 &= t63 - 1;
								let t64 = i7fc969ddc5544bc4(l, lid0, splat(u32::MAX), x0, x1, x2, t61[j], x4);
								t62[j] = if t64 { u32::MAX } else { 0 };
							}
							t59 = core::mem::transmute::<[u32; 8], R<1>>(t62);
						} else {
							let t65 = i12b486cbf485d912(l, lid0, t57, x0, x1, x2, x20, x4);
							t59 = splat(if t65 { u32::MAX } else { 0 });
						}
						t58 = R([vbslq_u32(t57[0], t59[0], t58[0])]);
					}
					t54 = R([vbslq_u32(t53[0], t58[0], t54[0])]);
				}
				let t66: R<1> = R([vandq_u32(t54[0], t38[0])]);
				if any(&t66) {
					let t67 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t38[0], t67[0], res[0])]);
					live = R([vbicq_u32(live[0], t38[0])]);
				}
				let t68: R<1> = R([vandq_u32(t38[0], live[0])]);
				if any(&t68) {
					let t69 = splat(8u32);
					let t70: R<1> = R([vaddq_u32(x17[0], t69[0])]);
					let t71 = ix_on(t38, t70);
					let t72 = ld_u32(x0 as *const u8, t71, 1);
					let t73: R<1> = R([vmulq_u32(t29[0], t72[0])]);
					let t74: R<1> = R([vaddq_u32(t69[0], t73[0])]);
					let t75: R<1> = R([vmulq_u32(t29[0], t74[0])]);
					let t76: R<1> = R([vaddq_u32(x17[0], t75[0])]);
					x17 = R([vbslq_u32(t38[0], t76[0], x17[0])]);
				}
				let t77: R<1> = R([vandq_u32(t38[0], live[0])]);
				let t78 = x18;
				x18 = x18.wrapping_add(1u32);
				t38 = R([vandq_u32(t38[0], live[0])]);
			}
			let t79: R<1> = R([vandq_u32(t22[0], live[0])]);
			let t80 = x15;
			x15 = R([vsubq_u32(x15[0], t79[0])]);
			t22 = R([vandq_u32(t22[0], live[0])]);
		}
		let t81: R<1> = R([vandq_u32(t1[0], live[0])]);
		if any(&t81) {
			let t82: R<1> = R([vaddq_u32(x13[0], x14[0])]);
			x10 = R([vaddq_u32(x10[0], t82[0])]);
		}
		let t83: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t84 = x11;
		x11 = x11.wrapping_add(1u32);
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t85 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t85[0], res[0])]);
		return res;
	}
	res
}

/// `consolidate_sort_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i073bfd8321b13ed4(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i0e900f279c088b99(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i0e900f279c088b99(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `docs_module`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i075147a08bfd61a8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = Z1;
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmulq_u32(t0[0], t3[0])]);
	let t5 = splat(352u32);
	let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = x0 + cat_w(t7, Z1);
	res = lda_u64(t8, live);
	return res;
}

/// `delta_work_reset`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07c9c1b771c1a842(l: &Launch, lid0: u32, arg0: *const u8) {
	let mut x1: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	x1 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), arg0);
	if ((x1) != (((0u64) as u64 as usize as *const u8))) {
		(x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
		(x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
		(x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
	}
}

/// `enc_resid`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07eca2b3f0d3f7ef(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<2>) -> [[u8; 16]; 8] {
	let [mut x4_0, mut x5_0, mut x6_0, mut x4_8, mut x5_8, mut x6_8] = [Z2; 6];
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let t0 = i26eb9fbcfa37d8df(l, lid0, live, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x4_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 16);
	let t3 = ix_on(live, t1);
	x4_8 = ld_u64((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t3, 16);
	let t4 = i641311186bea05e9(l, lid0, live, x2, x3);
	let t5 = ix_on(live, t1);
	x5_0 = ld_u64((t4.as_ptr() as *const u8) as *const u8, t5, 16);
	let t6 = ix_on(live, t1);
	x5_8 = ld_u64((t4.as_ptr() as *const u8).wrapping_add(8) as *const u8, t6, 16);
	x6_0 = x4_0 + x5_0;
	let t7 = x4_8 + x5_8;
	let t8 = lt64(x6_0, x4_0);
	let mut t9 = Z1;
	let t10: R<1> = R([vandq_u32(live[0], t8[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
	{
		let t12 = splat(1u32);
		t9 = R([vbslq_u32(t10[0], t12[0], t9[0])]);
	}
	{
		let t13 = Z1;
		t9 = R([vbslq_u32(t11[0], t13[0], t9[0])]);
	}
	let t14: R<1> = R([t9[0]]);
	x6_8 = t7 + cat_w(t14, Z1);
	let t15 = i26eb9fbcfa37d8df(l, lid0, live, x0);
	let mut t16 = [[0u8; 16]; 8];
	let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x6_0);
	let t18 = core::mem::transmute::<R<2>, [u32; 16]>(x6_8);
	for j in 0..8 { (t16[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t17[8 + j] as u64) << 32 | t17[j] as u64); (t16[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t18[8 + j] as u64) << 32 | t18[j] as u64) as i64); }
	let t19 = iea16b1e97f0ac810(l, lid0, live, t15.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32);
	for j in 0..8 { { res[j] = (((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `wv_xv`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07fb24ee8ff9c334(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i76407ef7fb0397e1(l, lid0, live, x1, x2);
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 144);
	let t3: R<1> = R([x3[0]]);
	let t4 = t2 + cat_w(t3, Z1);
	let t5 = lda_u32(t4, live);
	let t6 = splat(1u32);
	let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	if any(&t8) {
		let t9 = ix_on(t8, t0);
		let t10 = ld_u64(x0b as *const u8, t9, 144);
		let t11 = ix_on(t8, t0);
		let t12 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t11, 144);
		let t13 = ix_on(t8, t0);
		let t14 = ld_u32(x0b.wrapping_add(104u64 as usize) as *const u8, t13, 144);
		let t15 = ix_on(t8, t0);
		let t16 = ld_u32(x0b.wrapping_add(108u64 as usize) as *const u8, t15, 144);
		let t17 = ix_on(t8, t0);
		let t18 = ld_u32(x0b.wrapping_add(112u64 as usize) as *const u8, t17, 144);
		let t19: R<1>;
		let t20 = bits(&t8);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t22 = [0u32; 8];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i88d618e5f0d8cef2(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t21[j]);
				t22[j] = vgetq_lane_u32::<0>(t24[0]);
			}
			t19 = core::mem::transmute::<[u32; 8], R<1>>(t22);
		} else {
			t19 = if23f5382fb408f90(l, lid0, t8, x0b, x0i, x2);
		}
		let t25 = ica9710b0a36b9977(l, lid0, t8, t10, t12, t14, t16, t18, t19);
		res = R(core::array::from_fn(|r| vbslq_u32(t8[0], t25[r], res[r])));
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t26 = i10d413978a115913(l, lid0, live, x0b, x0i, x3);
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t26[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rr_tape_u32`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0802e85d949ee57f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u64) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(x1);
	res = lda_u32(t0, live);
	return res;
}

/// `sk_labelled`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0811a12302195364(l: &Launch, lid0: u32, k: R<1>, x0: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 >= 0i64;
	if t0 {
		t0 = (x0 as u64) < 4294967296u64;
	}
	res = t0;
	return res;
}

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08122297cd4b3b1b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a1: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a5: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	i1f5086f597907bbb(l, lid0, live, a0, 1u32);
	if a1 {
		let t0 = i4f183bad7316eb74(l, lid0, live, a2, x1.wrapping_sub(a3), x2);
		res = splat64(t0 as u64);
		return res;
	}
	if ((a4) == (((0u64) as u64 as usize as *const u8))) {
		res = i3a417d984f1399d3(l, lid0, live, a2, x1, x2);
		return res;
	}
	let t1: i64;
	if ((a5) == (2u32)) {
		t1 = i24e2a540df547c1d(l, lid0, live, a4, x1.wrapping_sub(a3), x2);
	} else {
		t1 = i9eed04bc3e56aedf(l, lid0, live, a4, x1.wrapping_sub(a3), x2);
	}
	res = splat64(t1 as u64);
	return res;
}

/// `refuse`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0826f4db77f54f51(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let t0 = idf5b6583818d6bfe(l, lid0, live, a0.wrapping_add(8usize), 0u32, x1);
}

/// `ch_pv_of`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0868e3445518b373(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, mut x3: R<1>, x4: R<2>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x16 = [[0u8; 208]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x10, mut x11, mut x12, mut x13, mut x14, mut x17] = [Z1; 9];
	let mut x15 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ibf5e303eb96b96e9(l, lid0, live, x0, x2);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = splat(24u32);
		let t6: R<1> = R([vmulq_u32(t5[0], x2[0])]);
		let t7 = splat(2560u32);
		x5 = R([vaddq_u32(t7[0], t6[0])]);
		let t8 = splat64(a0 as usize as u64);
		let t9 = splat(a1);
		let t10 = Z1;
		let t11 = ie66e47c31f67939d(l, lid0, live, t8, t9, x2, t10);
		sta_u64(x4, live, t11);
		let t12 = splat(1u32);
		let t13 = ie66e47c31f67939d(l, lid0, live, t8, t9, x2, t12);
		let t14 = x4 + splat64(8u64);
		sta_u64(t14, live, t13);
		let t15 = splat(2u32);
		let t16 = ie66e47c31f67939d(l, lid0, live, t8, t9, x2, t15);
		let t17 = x4 + splat64(16u64);
		sta_u64(t17, live, t16);
		let t18 = x4 + splat64(24u64);
		sta_u32(t18, live, x2);
		let t19 = splat(16u32);
		let t20: R<1> = R([vaddq_u32(x5[0], t19[0])]);
		let t21 = ix_on(live, t20);
		let t22 = ld_u32(x1 as *const u8, t21, 1);
		let t23 = x4 + splat64(40u64);
		sta_u32(t23, live, t22);
		let t24 = splat(20u32);
		let t25: R<1> = R([vaddq_u32(x5[0], t24[0])]);
		let t26 = ix_on(live, t25);
		let t27 = ld_u32(x1 as *const u8, t26, 1);
		let t28 = splat(184u32);
		let t29: R<1> = R([vmulq_u32(t28[0], t27[0])]);
		let t30 = splat((x1.wrapping_add(584usize) as *const u32).read_unaligned());
		let t31: R<1> = R([vaddq_u32(t30[0], t29[0])]);
		let t32 = x4 + splat64(36u64);
		sta_u32(t32, live, t31);
		let t33 = x4 + splat64(28u64);
		sta_u32(t33, live, t10);
		let t34 = x4 + splat64(32u64);
		sta_u32(t34, live, t10);
		let t35 = splat(4u32);
		let t36: R<1> = R([vaddq_u32(x5[0], t35[0])]);
		let t37 = ix_on(live, t36);
		x6 = ld_u32(x1 as *const u8, t37, 1);
		x7 = t10;
		x8 = 0u32;
		let mut t38 = live;
		loop {
			let t39 = x4 + splat64(40u64);
			let t40 = lda_u32(t39, t38);
			let t41 = splat(x8);
			let t42: R<1> = R([vcltq_u32(t41[0], t40[0])]);
			t38 = R([vandq_u32(t38[0], t42[0])]);
			if !any(&t38) { break; }
			let t43 = x4 + splat64(36u64);
			let t44 = lda_u32(t43, t38);
			let t45 = splat(184u32.wrapping_mul(x8));
			let t46: R<1> = R([vaddq_u32(t44[0], t45[0])]);
			let t47: R<1>;
			let t48 = bits(&t38);
			if t48.count_ones() <= 2 {
				let t49 = core::mem::transmute::<R<1>, [u32; 8]>(t46);
				let mut t50 = [0u32; 8];
				let mut t51 = t48;
				while t51 != 0 {
					let j = t51.trailing_zeros() as usize;
					t51 &= t51 - 1;
					let t52 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t49[j], 32u32);
					t50[j] = t52;
				}
				t47 = core::mem::transmute::<[u32; 8], R<1>>(t50);
			} else {
				let t53 = splat64(x1 as usize as u64);
				t47 = ie9dee7158312ecf0(l, lid0, t38, t53, t46, 32u32);
			}
			let t54 = x4 + splat64(36u64);
			let t55 = lda_u32(t54, t38);
			let t56 = splat(184u32.wrapping_mul(x8));
			let t57: R<1> = R([vaddq_u32(t55[0], t56[0])]);
			let t58: R<1>;
			let t59 = bits(&t38);
			if t59.count_ones() <= 2 {
				let t60 = core::mem::transmute::<R<1>, [u32; 8]>(t57);
				let mut t61 = [0u32; 8];
				let mut t62 = t59;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t60[j], 36u32);
					t61[j] = t63;
				}
				t58 = core::mem::transmute::<[u32; 8], R<1>>(t61);
			} else {
				let t64 = splat64(x1 as usize as u64);
				t58 = ie9dee7158312ecf0(l, lid0, t38, t64, t57, 36u32);
			}
			let t65: R<1> = R([vaddq_u32(t47[0], t58[0])]);
			let t66: R<1> = R([vaddq_u32(x7[0], t65[0])]);
			x7 = R([vbslq_u32(t38[0], t66[0], x7[0])]);
			let t67: R<1> = R([vandq_u32(t38[0], live[0])]);
			let t68 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t69: R<1> = R([vsubq_u32(x6[0], x7[0])]);
		let t70: R<1> = R([vcgeq_u32(x3[0], t69[0])]);
		let t71: R<1> = R([vandq_u32(live[0], t70[0])]);
		if any(&t71) {
			let t72: R<1> = R([vsubq_u32(x6[0], x7[0])]);
			let t73: R<1> = R([vsubq_u32(x3[0], t72[0])]);
			x3 = R([vbslq_u32(t71[0], t73[0], x3[0])]);
			x9 = 0u32;
			let mut t74 = t71;
			let mut t75 = Z1;
			loop {
				let t76 = x4 + splat64(40u64);
				let t77 = lda_u32(t76, t74);
				let t78 = splat(x9);
				let t79: R<1> = R([vcltq_u32(t78[0], t77[0])]);
				t74 = R([vandq_u32(vbicq_u32(t74[0], t75[0]), t79[0])]);
				if !any(&t74) { break; }
				let t80 = x4 + splat64(36u64);
				let t81 = lda_u32(t80, t74);
				let t82 = splat(184u32.wrapping_mul(x9));
				x10 = R([vaddq_u32(t81[0], t82[0])]);
				let t83: R<1>;
				let t84 = bits(&t74);
				if t84.count_ones() <= 2 {
					let t85 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
					let mut t86 = [0u32; 8];
					let mut t87 = t84;
					while t87 != 0 {
						let j = t87.trailing_zeros() as usize;
						t87 &= t87 - 1;
						let t88 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t85[j], 32u32);
						t86[j] = t88;
					}
					t83 = core::mem::transmute::<[u32; 8], R<1>>(t86);
				} else {
					let t89 = splat64(x1 as usize as u64);
					t83 = ie9dee7158312ecf0(l, lid0, t74, t89, x10, 32u32);
				}
				x11 = t83;
				let t90: R<1>;
				let t91 = bits(&t74);
				if t91.count_ones() <= 2 {
					let t92 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
					let mut t93 = [0u32; 8];
					let mut t94 = t91;
					while t94 != 0 {
						let j = t94.trailing_zeros() as usize;
						t94 &= t94 - 1;
						let t95 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t92[j], 36u32);
						t93[j] = t95;
					}
					t90 = core::mem::transmute::<[u32; 8], R<1>>(t93);
				} else {
					let t96 = splat64(x1 as usize as u64);
					t90 = ie9dee7158312ecf0(l, lid0, t74, t96, x10, 36u32);
				}
				x12 = t90;
				let t97: R<1> = R([vcltq_u32(x3[0], x11[0])]);
				let t98: R<1> = R([vandq_u32(t74[0], t97[0])]);
				if any(&t98) {
					let t99 = x4 + splat64(28u64);
					sta_u32(t99, t98, t12);
					let t100 = x4 + splat64(32u64);
					sta_u32(t100, t98, x10);
					t75 = R([vorrq_u32(t75[0], t98[0])]);
				}
				let t101: R<1> = R([vbicq_u32(vandq_u32(t74[0], live[0]), t75[0])]);
				if any(&t101) {
					let t102: R<1> = R([vaddq_u32(x11[0], x12[0])]);
					let t103: R<1> = R([vcltq_u32(x3[0], t102[0])]);
					let t104: R<1> = R([vandq_u32(t101[0], t103[0])]);
					if any(&t104) {
						let t105 = x4 + splat64(28u64);
						sta_u32(t105, t104, t15);
						let t106 = x4 + splat64(32u64);
						sta_u32(t106, t104, x10);
						let t107: R<1> = R([vsubq_u32(x3[0], x11[0])]);
						x3 = R([vbslq_u32(t104[0], t107[0], x3[0])]);
						t75 = R([vorrq_u32(t75[0], t104[0])]);
					}
					let t108: R<1> = R([vbicq_u32(vandq_u32(t101[0], live[0]), t75[0])]);
					if any(&t108) {
						let t109: R<1> = R([vaddq_u32(x11[0], x12[0])]);
						let t110: R<1> = R([vsubq_u32(x3[0], t109[0])]);
						x3 = R([vbslq_u32(t108[0], t110[0], x3[0])]);
					}
				}
				let t111: R<1> = R([vbicq_u32(vandq_u32(t74[0], live[0]), t75[0])]);
				let t112 = x9;
				x9 = x9.wrapping_add(1u32);
			}
		}
		let t113 = x4 + splat64(44u64);
		sta_u32(t113, live, x3);
		let t114 = x4 + splat64(28u64);
		let t115 = lda_u32(t114, live);
		let t116: R<1> = R([vceqq_u32(t115[0], t15[0])]);
		let mut t117 = Z1;
		let t118: R<1> = R([vandq_u32(live[0], t116[0])]);
		let t119: R<1> = R([vbicq_u32(live[0], t116[0])]);
		if any(&t118) {
			let t120 = x4 + splat64(32u64);
			let t121 = lda_u32(t120, t118);
			let t122: R<1>;
			let t123 = bits(&t118);
			if t123.count_ones() <= 2 {
				let t124 = core::mem::transmute::<R<1>, [u32; 8]>(t121);
				let mut t125 = [0u32; 8];
				let mut t126 = t123;
				while t126 != 0 {
					let j = t126.trailing_zeros() as usize;
					t126 &= t126 - 1;
					let t127 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t124[j], 44u32);
					t125[j] = t127;
				}
				t122 = core::mem::transmute::<[u32; 8], R<1>>(t125);
			} else {
				let t128 = splat64(x1 as usize as u64);
				t122 = ie9dee7158312ecf0(l, lid0, t118, t128, t121, 44u32);
			}
			t117 = R([vbslq_u32(t118[0], t122[0], t117[0])]);
		}
		{
			t117 = R([vbslq_u32(t119[0], t10[0], t117[0])]);
		}
		x13 = t117;
		let t129 = x4 + splat64(28u64);
		let t130 = lda_u32(t129, live);
		let t131: R<1> = R([vceqq_u32(t130[0], t15[0])]);
		let mut t132 = Z1;
		let t133: R<1> = R([vandq_u32(live[0], t131[0])]);
		let t134: R<1> = R([vbicq_u32(live[0], t131[0])]);
		if any(&t133) {
			let t135 = x4 + splat64(32u64);
			let t136 = lda_u32(t135, t133);
			let t137: R<1>;
			let t138 = bits(&t133);
			if t138.count_ones() <= 2 {
				let t139 = core::mem::transmute::<R<1>, [u32; 8]>(t136);
				let mut t140 = [0u32; 8];
				let mut t141 = t138;
				while t141 != 0 {
					let j = t141.trailing_zeros() as usize;
					t141 &= t141 - 1;
					let t142 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t139[j], 36u32);
					t140[j] = t142;
				}
				t137 = core::mem::transmute::<[u32; 8], R<1>>(t140);
			} else {
				let t143 = splat64(x1 as usize as u64);
				t137 = ie9dee7158312ecf0(l, lid0, t133, t143, t136, 36u32);
			}
			t132 = R([vbslq_u32(t133[0], t137[0], t132[0])]);
		}
		{
			t132 = R([vbslq_u32(t134[0], t10[0], t132[0])]);
		}
		x14 = t132;
		let t144 = splat(7u32);
		let t145: R<1> = R([vandq_u32(x13[0], t144[0])]);
		let t146: R<1> = R([vceqq_u32(t145[0], t10[0])]);
		let mut t147 = Z1;
		let t148: R<1> = R([vandq_u32(live[0], t146[0])]);
		let t149: R<1> = R([vbicq_u32(live[0], t146[0])]);
		{
			t147 = R([vbslq_u32(t148[0], t10[0], t147[0])]);
		}
		{
			let t150: R<1> = R([vaddq_u32(x3[0], t15[0])]);
			let t151: R<1> = R([vceqq_u32(t150[0], x14[0])]);
			let mut t152 = Z1;
			let t153: R<1> = R([vandq_u32(t149[0], t151[0])]);
			let t154: R<1> = R([vbicq_u32(t149[0], t151[0])]);
			{
				t152 = R([vbslq_u32(t153[0], t12[0], t152[0])]);
			}
			{
				let t155: R<1> = R([vaddq_u32(x3[0], t12[0])]);
				let t156: R<1> = R([vceqq_u32(t155[0], x14[0])]);
				let mut t157 = Z1;
				let t158: R<1> = R([vandq_u32(t154[0], t156[0])]);
				let t159: R<1> = R([vbicq_u32(t154[0], t156[0])]);
				{
					t157 = R([vbslq_u32(t158[0], t15[0], t157[0])]);
				}
				{
					t157 = R([vbslq_u32(t159[0], t10[0], t157[0])]);
				}
				t152 = R([vbslq_u32(t154[0], t157[0], t152[0])]);
			}
			t147 = R([vbslq_u32(t149[0], t152[0], t147[0])]);
		}
		let t160 = x4 + splat64(52u64);
		sta_u32(t160, live, t147);
		let t161 = x4 + splat64(28u64);
		let t162 = lda_u32(t161, live);
		let t163: R<1> = R([vceqq_u32(t162[0], t15[0])]);
		let t164: R<1> = R([vandq_u32(live[0], t163[0])]);
		let mut t165: R<1> = t163;
		if any(&t164) {
			let t166 = x4 + splat64(32u64);
			let t167 = lda_u32(t166, t164);
			let t168: R<1>;
			let t169 = bits(&t164);
			if t169.count_ones() <= 2 {
				let t170 = core::mem::transmute::<R<1>, [u32; 8]>(t167);
				let mut t171 = [0u32; 8];
				let mut t172 = t169;
				while t172 != 0 {
					let j = t172.trailing_zeros() as usize;
					t172 &= t172 - 1;
					let t173 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t170[j], 20u32);
					t171[j] = t173;
				}
				t168 = core::mem::transmute::<[u32; 8], R<1>>(t171);
			} else {
				let t174 = splat64(x1 as usize as u64);
				t168 = ie9dee7158312ecf0(l, lid0, t164, t174, t167, 20u32);
			}
			let t175: R<1> = R([vcneq_u32(t168[0], t10[0])]);
			t165 = R([vbslq_u32(t164[0], t175[0], t165[0])]);
		}
		let t176 = x4 + splat64(52u64);
		let t177 = lda_u32(t176, live);
		let t178: R<1> = R([vcneq_u32(t177[0], t12[0])]);
		let t179: R<1> = R([vandq_u32(t165[0], t178[0])]);
		let mut t180 = Z1;
		let t181: R<1> = R([vandq_u32(live[0], t179[0])]);
		let t182: R<1> = R([vbicq_u32(live[0], t179[0])]);
		{
			t180 = R([vbslq_u32(t181[0], t12[0], t180[0])]);
		}
		{
			t180 = R([vbslq_u32(t182[0], t10[0], t180[0])]);
		}
		let t183 = x4 + splat64(48u64);
		sta_u32(t183, live, t180);
		let t184 = x4 + splat64(52u64);
		let t185 = lda_u32(t184, live);
		let t186: R<1> = R([vceqq_u32(t185[0], t15[0])]);
		let t187: R<1> = R([vandq_u32(live[0], t186[0])]);
		{
			let t188 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t187[0], t188[0], res[0])]);
			live = R([vbicq_u32(live[0], t187[0])]);
		}
		if any(&live) {
			let t189 = splat(1008u32);
			let t190: R<1> = R([vandq_u32(x13[0], t189[0])]);
			let t191: R<1> = R([vshlq_u32(t190[0], vnegq_s32(vdupq_n_s32((4u32 & 31) as i32)))]);
			x15 = cat_w(lo(t191), Z1);
			let t192 = addrs_w(x4, live);
			let t193 = ldj_u64(|j| (t192[j] as *const u8) as *const u8);
			let t194 = x4 + splat64(8u64);
			let t195: [usize; 8] = core::array::from_fn(|j| t192[j].wrapping_add(8u64 as u64 as usize));
			let t196 = ldj_u64(|j| (t195[j] as *const u8) as *const u8);
			let t197 = if744221f5e55cc53(l, lid0, live, x0, t193, t196);
			let t198 = core::mem::transmute::<R<1>, [u32; 8]>(live);
			for j in 0..8 { if t198[j] != 0 { core::ptr::copy(((t197.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x16.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
			x17 = idbb6018b887d2e5d(l, lid0, live, x16.as_mut_ptr() as *const u8, 0u32);
			let mut t199 = live;
			loop {
				let t200: R<1> = R([vcneq_u32(x17[0], t1[0])]);
				t199 = R([vandq_u32(t199[0], t200[0])]);
				if !any(&t199) { break; }
				let t201 = x4 + splat64(28u64);
				let t202: [usize; 8] = core::array::from_fn(|j| t192[j].wrapping_add(28u64 as u64 as usize));
				let t203 = ldj_u32(|j| (t202[j] as *const u8) as *const u8);
				let t204 = x4 + splat64(32u64);
				let t205: [usize; 8] = core::array::from_fn(|j| t192[j].wrapping_add(32u64 as u64 as usize));
				let t206 = ldj_u32(|j| (t205[j] as *const u8) as *const u8);
				let t207 = splat64(x1 as usize as u64);
				let t208 = i5f6f8f803e027156(l, lid0, t199, x0, t207, t203, t206, x17);
				let t209 = x4 + splat64(48u64);
				let t210: [usize; 8] = core::array::from_fn(|j| t192[j].wrapping_add(48u64 as u64 as usize));
				let t211 = ldj_u32(|j| (t210[j] as *const u8) as *const u8);
				let t212 = splat(64u32);
				let t213: R<1> = R([vcltq_u32(t211[0], t212[0])]);
				let t214: R<1> = R([vandq_u32(t208[0], t213[0])]);
				let t215: R<1> = R([vandq_u32(t199[0], t214[0])]);
				let mut t216: R<1> = t214;
				if any(&t215) {
					let t217 = x4 + splat64(52u64);
					let t218: [usize; 8] = core::array::from_fn(|j| t192[j].wrapping_add(52u64 as u64 as usize));
					let t219 = ldj_u32(|j| (t218[j] as *const u8) as *const u8);
					let t220: R<1> = R([vceqq_u32(t219[0], t12[0])]);
					let t221: R<1> = R([vandq_u32(t215[0], t220[0])]);
					let mut t222: R<1> = t220;
					if any(&t221) {
						let t223 = ia88efc4e3f2d8073(l, lid0, t221, x0, x17);
						let t224 = eq64(t223, x15);
						t222 = R([vbslq_u32(t221[0], t224[0], t222[0])]);
					}
					let t225: R<1> = R([vmvnq_u32(t222[0])]);
					t216 = R([vbslq_u32(t215[0], t225[0], t216[0])]);
				}
				let t226: R<1> = R([vandq_u32(t199[0], t216[0])]);
				{
					let t227 = x4 + splat64(48u64);
					let t228: [usize; 8] = core::array::from_fn(|j| t192[j].wrapping_add(48u64 as u64 as usize));
					let t229 = ldj_u32(|j| (t228[j] as *const u8) as *const u8);
					let t230 = t229;
					let t231: R<1> = R([vaddq_u32(t229[0], t12[0])]);
					sta_u32(t227, t226, t231);
				}
				let t232: R<1> = R([vandq_u32(t199[0], live[0])]);
				x17 = idbb6018b887d2e5d(l, lid0, t232, x16.as_mut_ptr() as *const u8, 0u32);
			}
			let t233 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t233[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `probe_cmp`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i086b432f25f1b3e0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			let t9 = splat(x4);
			t3 = i046cb95311d890c8(l, lid0, t0, x0, t9);
		}
		x5 = ie6dfbb56dc12d7be(l, lid0, t0, x1b, x1i, x2, t3);
		let t10: R<2>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 16], R<2>>(t13);
		} else {
			t10 = ib450a0b110bca58b(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18: R<1> = R([vandq_u32(t0[0], t17[0])]);
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z1;
			let t21: R<1> = R([vandq_u32(t18[0], t19[0])]);
			let t22: R<1> = R([vbicq_u32(t18[0], t19[0])]);
			{
				let t23 = splat((-1i32) as u32);
				t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = R([vbslq_u32(t22[0], t24[0], t20[0])]);
			}
			res = R([vbslq_u32(t18[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		let t25: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `runs_first`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08907385b38ebd81(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let t0 = i7c3f3de696de4968(l, lid0, live, x0);
	let t1 = i21437ad219764e5f(l, lid0, live, x0, x1);
	let t2 = ic6a60a85d1b7b2a5(l, lid0, live, t0.wrapping_add((t1 as u64).wrapping_mul(4u64) as usize));
	res = t2 == x1.wrapping_add(1u32);
	return res;
}

/// `own_len`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i089732c819d78a5d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: bool = (x0.wrapping_add(24usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if a0 {
		t0 = (a1.wrapping_add(4usize) as *const u32).read_unaligned();
	} else {
		t0 = iae1f517d99912b43(l, lid0, live, a2, a3);
	}
	res = t0;
	return res;
}

/// `ch_first2`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08b794828f300cb7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<2>, x3: R<2>) -> R<1> {
	let mut x4 = [[0u8; 208]; 8];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((x1) == (4294967295u32)) {
		res = splat(4294967295u32);
		return res;
	}
	let t0 = i6b67aabcebb81da9(l, lid0, live, x0, x1, 0u32, x2, 1u32, x3);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	res = idbb6018b887d2e5d(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
	return res;
}

/// `house_header_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0921e30f8d4a3b1e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = if4d426973962cfca(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if4d426973962cfca(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `layer_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0922cf7e065fdad3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut x2 = Z1;
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(336u64);
	let t1 = lda_u64(t0, live);
	x1 = x0 + t1;
	let t2 = addrs_w(x1, live);
	let t3 = x0 + splat64(444u64);
	x2 = lda_u32(t3, live);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(x2[0], t4[0])]);
	let t6 = x0 + splat64(392u64);
	let t7 = lda_u64(t6, live);
	let t8 = eq64(t7, splat64(0u64));
	let t9: R<1> = R([vorrq_u32(t5[0], t8[0])]);
	let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
	if any(&t10) {
		let t11: R<1>;
		let t12 = bits(&t10);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i33913ec16f0e851f(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
				t14[j] = t16;
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			t11 = i4ea0ba58beddf592(l, lid0, t10, x1);
		}
		res = R([vbslq_u32(t10[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], t10[0])]);
	}
	if any(&live) {
		let t17: R<1>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let mut t20 = [0u32; 8];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8);
				t20[j] = t22;
			}
			t17 = core::mem::transmute::<[u32; 8], R<1>>(t20);
		} else {
			t17 = i802454d4e888592b(l, lid0, live, x1);
		}
		let t23 = x0 + splat64(392u64);
		let t24 = lda_u64(t23, live);
		let t25 = x0 + t24;
		let t26 = splat(2u32);
		let t27: R<1> = R([vceqq_u32(x2[0], t26[0])]);
		let mut t28 = Z1;
		let t29: R<1> = R([vandq_u32(live[0], t27[0])]);
		let t30: R<1> = R([vbicq_u32(live[0], t27[0])]);
		{
			let t31 = splat(4u32);
			t28 = R([vbslq_u32(t29[0], t31[0], t28[0])]);
		}
		{
			let t32 = splat(4u32);
			t28 = R([vbslq_u32(t30[0], t32[0], t28[0])]);
		}
		let t33: R<1> = R([t28[0]]);
		let t34 = t25 + cat_w(t33, Z1);
		let t35 = lda_u32(t34, live);
		let t36: R<1> = R([vaddq_u32(t17[0], t35[0])]);
		res = R([vbslq_u32(live[0], t36[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ic_words`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0923fb02808295b1(l: &Launch, lid0: u32, k: R<1>, x0: u64, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = x0.wrapping_mul(x1 as u64).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
	return res;
}

/// `wv_is_end`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i094ffa6fb960e195(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 == 6u32;
	if !t0 {
		t0 = x0 == 8u32;
	}
	res = t0;
	return res;
}

/// `delta_below`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i096028717b329210(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(64u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(809911634u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t4 = x0 + splat64(68u64);
	let t5 = lda_u32(t4, live);
	let t6 = Z1;
	let t7: R<1> = R([vcgtq_u32(t5[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(t3[0], t7[0])]);
	let mut t9 = Z1;
	let t10: R<1> = R([vandq_u32(live[0], t8[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
	{
		let t12 = x0 + splat64(72u64);
		let t13 = lda_u32(t12, t10);
		t9 = R([vbslq_u32(t10[0], t13[0], t9[0])]);
	}
	{
		let t14 = splat(4294967295u32);
		t9 = R([vbslq_u32(t11[0], t14[0], t9[0])]);
	}
	res = t9;
	return res;
}

/// `rl`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i096e30986a79374c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x1).wrapping_add(x2))) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `cache_index_room`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09bfa32b7b3a4511(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = icdebbcf750390b4c(l, lid0, live, x0);
	x1 = 2u32.wrapping_mul(t0);
	let t1 = i12904d9fceec0513(l, lid0, live, x0);
	let t2: u32;
	if t1 {
		let t3: u32;
		if ((x1) > (16u32)) {
			t3 = x1;
		} else {
			t3 = 16u32;
		}
		t2 = 32u32.wrapping_add(4u32.wrapping_mul(t3));
	} else {
		t2 = 0u32;
	}
	res = t2;
	return res;
}

/// `wv_memo_counts`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a3059b8b2135902(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	if ((x4) >= (64u32)) {
		return;
	}
	x6 = 0u32;
	't0: loop {
		if !(x6 < x3) { break; }
		't1: {
			let t2 = ida1ddee9d697f8f3(l, lid0, live, x1, x6, 3u32);
			x7 = (x1.wrapping_add((t2 as u64) as usize) as *const u32).read_unaligned();
			let t3 = ida1ddee9d697f8f3(l, lid0, live, x1, x6, 0u32);
			x8 = (x1.wrapping_add((t3 as u64) as usize) as *const u32).read_unaligned();
			let mut t4: bool = x7.wrapping_shr(28u32 as u32) != x5;
			if !t4 {
				t4 = x8 == 4294967295u32;
			}
			if t4 {
				break 't1;
			}
			x9 = 336u32.wrapping_add(1712u32.wrapping_mul(x8)).wrapping_add(4u32.wrapping_mul(x4));
			x10 = (x2.wrapping_add((x9.wrapping_add(424u32) as u64) as usize) as *const u32).read_unaligned();
			let t5: u32;
			if ((x10) == (4294967295u32)) {
				t5 = x10;
			} else {
				t5 = x10.wrapping_add(1u32);
			}
			(x2.wrapping_add((x9.wrapping_add(424u32) as u64) as usize) as *mut u32).write_unaligned(t5);
			let t6 = i6f91336f2336839a(l, lid0, live, x0, x1, x6, x4);
			if !(t6) {
				x11 = ((x2.wrapping_add((x9.wrapping_add(680u32) as u64) as usize) as *const u32).read_unaligned() as u64).wrapping_add((x7 & 268435455u32) as u64);
				let t7: u32;
				if ((x11) > (4294967295u64)) {
					t7 = 4294967295u32;
				} else {
					t7 = x11 as u32;
				}
				(x2.wrapping_add((x9.wrapping_add(680u32) as u64) as usize) as *mut u32).write_unaligned(t7);
			}
		}
		let t8 = x6;
		x6 = x6.wrapping_add(1u32);
	}
}

/// `st_key_ar`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a7eb0a490c131f0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = iab2b78b9b400bc01(l, lid0, live, x0, x1);
	let t1 = i5b157b12ed25e48f(l, lid0, live, x0, x1);
	let t2: u32;
	if t1 {
		t2 = 1u32;
	} else {
		t2 = 0u32;
	}
	res = t0.wrapping_sub(t2);
	return res;
}

/// `clif_f16_first_child`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a8bb782f42a5648(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 31], x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i9ffee97708748c7e(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = splat(1u32);
	let t2: R<1> = R([vcgtq_u32(t0[0], t1[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6: R<1> = R([vaddq_u32(x2[0], t1[0])]);
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0])]);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = R([vbslq_u32(t5[0], t7[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `wave_head_room_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a90ee0f03119d68(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i1951da0f0550146c(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i1951da0f0550146c(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `enc_dict_limit`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ad452a6699a07a1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u64 {
    let a0: bool = (x0.wrapping_add(88usize) as *const bool).read_unaligned();
    let a1: u32 = (x0.wrapping_add(160usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(84usize) as *const u32).read_unaligned();
    let a3: u64 = (x0.wrapping_add(240usize) as *const u64).read_unaligned();
	let mut x1: u64 = 0;
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	if a0 {
		res = 0u64;
		return res;
	}
	x1 = 0u64;
	x2 = 1u32;
	't0: loop {
		let t1: u32;
		if ((a1) < (32u32)) {
			t1 = a1;
		} else {
			t1 = 32u32;
		}
		if !(x2 < t1) { break; }
		't2: {
			x3 = i0923fb02808295b1(l, lid0, live, a2 as u64, x2);
			if ((x3) >= (a3)) {
				break 't2;
			}
			x4 = a3.wrapping_sub(x3).wrapping_sub(1u64).wrapping_mul(64u64).checked_div(a1 as u64).unwrap_or(0);
			x5 = 1u64.wrapping_shl((x2 as u64) as u32);
			let t3: u64;
			if ((x5) < (x4)) {
				t3 = x5;
			} else {
				t3 = x4;
			}
			x4 = t3;
			let t4: u64;
			if ((x4) > (x1)) {
				t4 = x4;
			} else {
				t4 = x1;
			}
			x1 = t4;
		}
		let t5 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `ch_w64`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0adfd6447a528047(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (((x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned() as u64) | ((x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul(x2)).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32)) as i64;
	return res;
}

/// `delta_sort_again`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ae9de9c8bf4cb17(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> bool {
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	x3 = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned();
	if ((x3) >= (x2)) {
		res = 0i32 != 0;
		return res;
	}
	(x0.wrapping_add((x1 as u64) as usize) as *mut u32).write_unaligned(16u32.wrapping_mul(x3));
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() ^ 1u32);
	res = 16u32.wrapping_mul(x3) < x2;
	return res;
}

/// `wv_same`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0af771c78ddf0b8d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>, x10: R<1>, x11: u32, x12: u32) -> R<1> {
	let mut x15: u32 = 0;
	let [mut x13, mut x14] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z1;
	let t2 = i5eb6b67aede8ef98(l, lid0, live, t0, x10, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = splat64(x1 as usize as u64);
	let t6 = splat(x11);
	x13 = ibc0c30cbf3bd0e8e(l, lid0, live, t5, t4, t6);
	let t7 = ie54cba443f92a52b(l, lid0, live, x1, x4, x6, x10, x11, x12);
	let t8: R<1> = R([vceqq_u32(t7[0], x9[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	let mut t10: R<1> = t8;
	if any(&t9) {
		let t11: R<1>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i0a7eb0a490c131f0(l, lid0, splat(u32::MAX), x1, t13[j]);
				t14[j] = t16;
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			t11 = ifbdf1c5eaa55e07d(l, lid0, t9, x1, x13);
		}
		let t17: R<1>;
		let t18 = bits(&t9);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t20 = [0u32; 8];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i0a7eb0a490c131f0(l, lid0, splat(u32::MAX), x1, t19[j]);
				t20[j] = t22;
			}
			t17 = core::mem::transmute::<[u32; 8], R<1>>(t20);
		} else {
			t17 = ifbdf1c5eaa55e07d(l, lid0, t9, x1, x8);
		}
		let t23: R<1> = R([vceqq_u32(t11[0], t17[0])]);
		t10 = R([vbslq_u32(t9[0], t23[0], t10[0])]);
	}
	x14 = t10;
	x15 = 0u32;
	let mut t24 = live;
	loop {
		let t25: R<1>;
		let t26 = bits(&t24);
		if t26.count_ones() <= 2 {
			let t27 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t28 = [0u32; 8];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i0a7eb0a490c131f0(l, lid0, splat(u32::MAX), x1, t27[j]);
				t28[j] = t30;
			}
			t25 = core::mem::transmute::<[u32; 8], R<1>>(t28);
		} else {
			t25 = ifbdf1c5eaa55e07d(l, lid0, t24, x1, x8);
		}
		let t31 = splat(x15);
		let t32: R<1> = R([vcltq_u32(t31[0], t25[0])]);
		let t33: R<1> = R([vandq_u32(t32[0], x14[0])]);
		t24 = R([vandq_u32(t24[0], t33[0])]);
		if !any(&t24) { break; }
		let t34 = splat(x15);
		let t35 = ifddd3b488ff9518c(l, lid0, t24, arg0, x1, x2, x3, x4, x5, x6, x7, x8, t34);
		let t36 = splat(x15);
		let t37 = ifddd3b488ff9518c(l, lid0, t24, arg0, x1, x2, x3, x4, x5, x6, x10, x13, t36);
		let t38 = eq64(t35, t37);
		x14 = R([vbslq_u32(t24[0], t38[0], x14[0])]);
		let t39: R<1> = R([vandq_u32(t24[0], live[0])]);
		let t40 = x15;
		x15 = x15.wrapping_add(1u32);
	}
	res = x14;
	return res;
}

/// `ch_mark_groups`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b2abb4c495a2a9c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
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
	let mut live = k;
	if !any(&live) { return; }
	x2 = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x3 = x1.wrapping_add(48u32);
	x4 = 0u32;
	't0: loop {
		if !(x4 < x2) { break; }
		x5 = i5b5ab549180cda2f(l, lid0, live, x0, x3);
		if (((x0.wrapping_add(((x3) as u64) as usize) as *const u32).read_unaligned()) == (2u32)) {
			x6 = (x0.wrapping_add((x3.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
			x7 = (x0.wrapping_add((x3.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
			x8 = (x0.wrapping_add((x3.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
			x9 = 0u32;
			x10 = 0u32;
			x11 = 0u32;
			x12 = 0u32;
			loop {
				if !(x12 < x6) { break; }
				x13 = (x0.wrapping_add((x3.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x12)))) as u64) as usize) as *const u32).read_unaligned();
				if ((x13) == (6u32)) {
					x9 = 1u32;
				}
				if ((x13) == (1u32)) {
					x10 = x10 | 1u32.wrapping_shl(x12 as u32);
				}
				let t1 = x12;
				x12 = x12.wrapping_add(1u32);
			}
			let mut t2: bool = (x7 & 255u32) == 255u32;
			if t2 {
				t2 = x9 == 0u32;
			}
			let mut t3: bool = t2;
			if t3 {
				t3 = x10 != 0u32;
			}
			let mut t4: bool = t3;
			if t4 {
				t4 = x8 != 4294967295u32;
			}
			if t4 {
				x14 = x5;
				let t5: u32;
				if ((((x2).wrapping_sub(1u32)).wrapping_sub(x4)) < (8u32)) {
					t5 = x2.wrapping_sub(1u32).wrapping_sub(x4);
				} else {
					t5 = 8u32;
				}
				x15 = t5;
				x16 = 1u32;
				't6: loop {
					if !(x16 <= x15) { break; }
					x17 = (x0.wrapping_add((x14 as u64) as usize) as *const u32).read_unaligned();
					x18 = (x0.wrapping_add((x14.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
					let mut t7: bool = x17 != 3u32;
					if t7 {
						t7 = x17 != 4u32;
					}
					let mut t8: bool = t7;
					if t8 {
						t8 = x17 != 5u32;
					}
					if t8 {
						break 't6;
					}
					let t9 = id9dd9710a31bb56e(l, lid0, live, x0, x14, x8, 1u32);
					x19 = (x0.wrapping_add((x14.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned() & (!t9);
					let mut t10: bool = x17 == 3u32;
					if t10 {
						t10 = (x18.wrapping_shr(16u32 as u32) & 1u32) == 0u32;
					}
					let mut t11: bool = t10;
					if t11 {
						t11 = (x18 & 255u32) == 255u32;
					}
					let mut t12: bool = t11;
					if t12 {
						let t13 = i58156637776396cc(l, lid0, live, x0, x14);
						t12 = !t13;
					}
					let mut t14: bool = t12;
					if t14 {
						t14 = x19 != 0u32;
					}
					let mut t15: bool = t14;
					if t15 {
						let t16 = id9dd9710a31bb56e(l, lid0, live, x0, x14, x8, 0u32);
						t15 = (t16 & x10) == x10;
					}
					if t15 {
						x11 = x11 | 1u32.wrapping_shl(x16.wrapping_sub(1u32) as u32);
					}
					x14 = i5b5ab549180cda2f(l, lid0, live, x0, x14);
					let t17 = x16;
					x16 = x16.wrapping_add(1u32);
				}
			}
			(x0.wrapping_add((x3.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned((x7 & (!33423360u32)) | x11.wrapping_shl(17u32 as u32));
		}
		x3 = x5;
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
	}
}

/// `rr_sym_text`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b32efe96f34e31b(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 36], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i1cabb754ab9abeab(l, lid0, live, &mut (*x0), x1);
	let t1 = (*x0)[2] + t0;
	res = lda_u32(t1, live);
	return res;
}

/// `wv_holds`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b5c41269cd0e3d0(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x7 = Z1;
	let [mut x4, mut x5, mut x6] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 144);
	let t2 = addrs_w(x4, live);
	let t3 = Z1;
	let t4 = i76407ef7fb0397e1(l, lid0, live, x3, t3);
	x5 = i8e2827107af12bdb(l, lid0, live, x0b, x0i, x1, x2, t4);
	let t5 = splat(1u32);
	let t6 = i76407ef7fb0397e1(l, lid0, live, x3, t5);
	x6 = i8e2827107af12bdb(l, lid0, live, x0b, x0i, x1, x2, t6);
	x7 = i1501218a68f73c85(l, lid0, live, x4, x3);
	let t7: R<1> = R([vceqq_u32(x7[0], t3[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		let t9 = eq64(x5, x6);
		res = R([vbslq_u32(t8[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t10: R<1> = R([vceqq_u32(x7[0], t5[0])]);
		let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
		{
			let t12 = ne64(x5, x6);
			res = R([vbslq_u32(t11[0], t12[0], res[0])]);
			live = R([vbicq_u32(live[0], t11[0])]);
		}
		if any(&live) {
			let t13 = splat(2u32);
			let t14: R<1> = R([vceqq_u32(x7[0], t13[0])]);
			let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
			{
				let t16 = lt64s(x5, x6);
				res = R([vbslq_u32(t15[0], t16[0], res[0])]);
				live = R([vbicq_u32(live[0], t15[0])]);
			}
			if any(&live) {
				let t17 = splat(3u32);
				let t18: R<1> = R([vceqq_u32(x7[0], t17[0])]);
				let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
				{
					let t20 = ge64s(x6, x5);
					res = R([vbslq_u32(t19[0], t20[0], res[0])]);
					live = R([vbicq_u32(live[0], t19[0])]);
				}
				if any(&live) {
					let t21 = splat(4u32);
					let t22: R<1> = R([vceqq_u32(x7[0], t21[0])]);
					let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
					{
						let t24 = lt64s(x6, x5);
						res = R([vbslq_u32(t23[0], t24[0], res[0])]);
						live = R([vbicq_u32(live[0], t23[0])]);
					}
					if any(&live) {
						let t25 = ge64s(x5, x6);
						res = R([vbslq_u32(live[0], t25[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `layer_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b6c449cdedff4b9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [u8; 80] {
	let mut x3 = [0u8; 80];
	let mut x2 = Z2;
	let mut live = k;
	let mut res: [u8; 80] = [0u8; 80];
	if !any(&live) { return res; }
	x2 = i7a4c63131efe1362(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = i69fd804c4ed87f4a(l, lid0, live, x0);
	let t2 = core::mem::transmute::<R<2>, [u32; 16]>(t1);
	let t3 = bits(&live);
	if t3 != 0 { let j = 31 - t3.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut *const u8).write_unaligned(((t2[8 + j] as u64) << 32 | t2[j] as u64) as usize as *const u8); }
	let t4 = i4b7806d9e7fd4f05(l, lid0, live, x2);
	let t5: R<1> = R([vandq_u32(t4[0], live[0])]);
	if any(&t5) {
		((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(1i32 != 0);
		let t6 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
		let t7 = bits(&live);
		if t7 != 0 { let j = 31 - t7.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); }
		let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
		let t9 = bits(&live);
		if t9 != 0 { let j = 31 - t9.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8); }
		let t10 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
		let t11 = bits(&live);
		if t11 != 0 { let j = 31 - t11.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8); }
		let t12 = i096028717b329210(l, lid0, live, x2);
		let t13 = bits(&live);
		if t13 != 0 {
		    let j = 31 - t13.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t12)[j]);
		}
		let t14 = splat(((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
		let t15 = i39a3ed1c8250160c(l, lid0, live, x0, t14);
		let t16 = bits(&live);
		if t16 != 0 {
		    let j = 31 - t16.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t15)[j]);
		}
		let t17 = ifffd04008e69d207(l, lid0, live, x2);
		let t18 = splat(((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
		let t19: R<1> = R([vaddq_u32(t18[0], t17[0])]);
		let t20 = bits(&live);
		if t20 != 0 {
		    let j = 31 - t20.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t19)[j]);
		}
		let t21 = x2 + splat64(344u64);
		let t22: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t23 = ldj_u32(|j| (t22[j] as *const u8) as *const u8);
		let t24 = bits(&live);
		if t24 != 0 {
		    let j = 31 - t24.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t23)[j]);
		}
		let t25 = x2 + splat64(348u64);
		let t26: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(348u64 as u64 as usize));
		let t27 = ldj_u32(|j| (t26[j] as *const u8) as *const u8);
		let t28 = bits(&live);
		if t28 != 0 {
		    let j = 31 - t28.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t27)[j]);
		}
		let t29 = x2 + splat64(344u64);
		let t30: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t31 = t29 + splat64(48u64);
		let t32: [usize; 8] = core::array::from_fn(|j| t30[j].wrapping_add(48u64 as u64 as usize));
		let t33 = core::mem::transmute::<R<2>, [u32; 16]>(t31);
		let t34 = bits(&live);
		if t34 != 0 { let j = 31 - t34.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(((t33[8 + j] as u64) << 32 | t33[j] as u64) as u64 as usize as *const u8); }
		((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
		((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(0u32);
		res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
		return res;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(0i32 != 0);
	let t35 = x2 + splat64(336u64);
	let t36: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
	let t37 = ldj_u64(|j| (t36[j] as *const u8) as *const u8);
	let t38 = x2 + t37;
	let t39 = core::mem::transmute::<R<2>, [u32; 16]>(t38);
	let t40 = bits(&live);
	if t40 != 0 { let j = 31 - t40.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t39[8 + j] as u64) << 32 | t39[j] as u64) as u64 as usize as *const u8); }
	let t41 = x2 + splat64(344u64);
	let t42: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
	let t43 = ldj_u64(|j| (t42[j] as *const u8) as *const u8);
	let t44 = x2 + t43;
	let t45 = core::mem::transmute::<R<2>, [u32; 16]>(t44);
	let t46 = bits(&live);
	if t46 != 0 { let j = 31 - t46.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t45[8 + j] as u64) << 32 | t45[j] as u64) as u64 as usize as *const u8); }
	let t47 = x2 + splat64(352u64);
	let t48: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
	let t49 = ldj_u64(|j| (t48[j] as *const u8) as *const u8);
	let t50 = x2 + t49;
	let t51 = core::mem::transmute::<R<2>, [u32; 16]>(t50);
	let t52 = bits(&live);
	if t52 != 0 { let j = 31 - t52.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t51[8 + j] as u64) << 32 | t51[j] as u64) as u64 as usize as *const u8); }
	let t53 = ie713fe6cb41d6eb5(l, lid0, live, ((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(t53);
	let t54 = x2 + splat64(444u64);
	let t55: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(444u64 as u64 as usize));
	let t56 = ldj_u32(|j| (t55[j] as *const u8) as *const u8);
	let t57 = bits(&live);
	if t57 != 0 {
	    let j = 31 - t57.leading_zeros() as usize;
	    ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t56)[j]);
	}
	let mut t58 = splat(if ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
	if (((((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned()) != (0u32))) {
		let t59 = x2 + splat64(392u64);
		let t60: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
		let t61 = ldj_u64(|j| (t60[j] as *const u8) as *const u8);
		t58 = ne64(t61, splat64(0u64));
	}
	let mut t62 = Z2;
	let t63: R<1> = R([vandq_u32(live[0], t58[0])]);
	let t64: R<1> = R([vbicq_u32(live[0], t58[0])]);
	{
		let t65 = x2 + splat64(392u64);
		let t66: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
		let t67 = ldj_u64(|j| (t66[j] as *const u8) as *const u8);
		let t68 = x2 + t67;
		t62 = R(core::array::from_fn(|r| vbslq_u32(t63[0], t68[r], t62[r])));
	}
	{
		let t69 = splat64(0u64);
		t62 = R(core::array::from_fn(|r| vbslq_u32(t64[0], t69[r], t62[r])));
	}
	let t70 = core::mem::transmute::<R<2>, [u32; 16]>(t62);
	let t71 = bits(&live);
	if t71 != 0 { let j = 31 - t71.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(((t70[8 + j] as u64) << 32 | t70[j] as u64) as usize as *const u8); }
	let t72 = i26a900c89fcabc81(l, lid0, live, x2);
	let t73 = bits(&live);
	if t73 != 0 {
	    let j = 31 - t73.leading_zeros() as usize;
	    ((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t72)[j]);
	}
	let t74: u32;
	if (((((((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(4usize) as *const u32).read_unaligned()) & (64u32))) != (0u32)) {
		t74 = (((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(208usize) as *const u32).read_unaligned();
	} else {
		t74 = 4294967295u32;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(t74);
	let t75 = x2 + splat64(432u64);
	let t76: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
	let t77 = ldj_u32(|j| (t76[j] as *const u8) as *const u8);
	let t78 = bits(&live);
	if t78 != 0 {
	    let j = 31 - t78.leading_zeros() as usize;
	    ((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t77)[j]);
	}
	let t79 = x2 + splat64(436u64);
	let t80: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(436u64 as u64 as usize));
	let t81 = ldj_u32(|j| (t80[j] as *const u8) as *const u8);
	let t82 = bits(&live);
	if t82 != 0 {
	    let j = 31 - t82.leading_zeros() as usize;
	    ((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t81)[j]);
	}
	let t83 = x2 + splat64(432u64);
	let t84: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
	let t85 = t83 + splat64(48u64);
	let t86: [usize; 8] = core::array::from_fn(|j| t84[j].wrapping_add(48u64 as u64 as usize));
	let t87 = core::mem::transmute::<R<2>, [u32; 16]>(t85);
	let t88 = bits(&live);
	if t88 != 0 { let j = 31 - t88.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(((t87[8 + j] as u64) << 32 | t87[j] as u64) as u64 as usize as *const u8); }
	res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
	return res;
}

/// `phase_kill`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b75d94be9ee3ff3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32) {
	let [mut x3, mut x4, mut x5] = [Z1; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t3, 64);
	let t5: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t6: R<1> = R([vaddq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = t2 + cat_w(t7, Z1);
	x3 = lda_u32(t8, live);
	let t9 = iota(x0i);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t10, 48);
	x4 = i8c22d796d15d4f22(l, lid0, live, x0b, x0i, t11, x3);
	let t12 = ix_on(live, t0);
	let t13 = ld_u64(x1b as *const u8, t12, 64);
	let t14 = ix_on(live, t0);
	let t15 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t14, 64);
	let t16: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t17: R<1> = R([vaddq_u32(t15[0], t16[0])]);
	let t18: R<1> = R([t17[0]]);
	let t19 = t13 + cat_w(t18, Z1);
	let t20 = lda_u32(t19, live);
	let t21 = splat(1u32);
	x5 = R([vcneq_u32(t20[0], t21[0])]);
	let t22 = splat(4294967295u32);
	let t23: R<1> = R([vceqq_u32(x4[0], t22[0])]);
	let t24: R<1> = R([vandq_u32(x5[0], t23[0])]);
	let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
	if any(&t25) {
		i6eb83b63942a8c28(l, lid0, t25, x1b, x1i, 2u32);
	}
	let t26: R<1> = R([vmvnq_u32(x5[0])]);
	let t27: R<1> = R([vcneq_u32(x4[0], t22[0])]);
	let t28: R<1> = R([vandq_u32(t26[0], t27[0])]);
	let t29: R<1> = R([vandq_u32(live[0], t28[0])]);
	if any(&t29) {
		i6eb83b63942a8c28(l, lid0, t29, x1b, x1i, 3u32);
	}
	let t30: R<1> = R([vmvnq_u32(x5[0])]);
	let t31 = ix_on(live, t9);
	let t32 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t31, 48);
	let t33 = ne64(t32, splat64(0u64));
	let t34: R<1> = R([vandq_u32(t30[0], t33[0])]);
	let t35 = ix_on(live, t9);
	let t36 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t35, 48);
	let t37 = t36 + splat64(8u64);
	let t38 = lda_u32(t37, live);
	let t39 = Z1;
	let t40: R<1> = R([vcneq_u32(t38[0], t39[0])]);
	let t41: R<1> = R([vandq_u32(t34[0], t40[0])]);
	let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
	let mut t43: R<1> = t41;
	if any(&t42) {
		let t44 = i8e00a0422129104e(l, lid0, t42, x0b, x0i, x1b, x1i, x2);
		let t45: R<1> = R([vmvnq_u32(t44[0])]);
		t43 = R([vbslq_u32(t42[0], t45[0], t43[0])]);
	}
	let t46: R<1> = R([vandq_u32(live[0], t43[0])]);
	if any(&t46) {
		i6eb83b63942a8c28(l, lid0, t46, x1b, x1i, 4u32);
	}
	let mut t47 = Z1;
	let t48: R<1> = R([vandq_u32(live[0], x5[0])]);
	let t49: R<1> = R([vbicq_u32(live[0], x5[0])]);
	{
		t47 = R([vbslq_u32(t48[0], x4[0], t47[0])]);
	}
	{
		t47 = R([vbslq_u32(t49[0], t22[0], t47[0])]);
	}
	let t50 = ix_on(live, t0);
	let t51 = ld_u64(x1b as *const u8, t50, 64);
	let t52 = ix_on(live, t0);
	let t53 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t52, 64);
	let t54: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t55: R<1> = R([vaddq_u32(t53[0], t54[0])]);
	let t56: R<1> = R([t55[0]]);
	let t57 = t51 + cat_w(t56, Z1);
	sta_u32(t57, live, t47);
}

/// `wv_counts`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b88f9fb77be5704(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: u32) -> R<1> {
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x5 = i5d4b6f6fcc7c03a8(l, lid0, live, x0, x1, x2, x3, x4);
	let t0 = splat64(x2 as usize as u64);
	let t1 = Z1;
	let t2 = i5eb6b67aede8ef98(l, lid0, live, t0, x3, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x2 as *const u8, t3, 1);
	let t5 = splat64(x0 as usize as u64);
	let t6 = splat(x4);
	x6 = ibc0c30cbf3bd0e8e(l, lid0, live, t5, t4, t6);
	let t7 = splat(4294967295u32);
	let t8: R<1> = R([vceqq_u32(x5[0], t7[0])]);
	let t9: R<1> = R([vbicq_u32(live[0], t8[0])]);
	let mut t10: R<1> = t8;
	if any(&t9) {
		let t11: R<1>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = if0ed75b927b07bcc(l, lid0, splat(u32::MAX), x0, t13[j]);
				t14[j] = if t16 { u32::MAX } else { 0 };
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			let t17 = splat64(x0 as usize as u64);
			t11 = ie8d2e14df6c802c5(l, lid0, t9, t17, x6);
		}
		let t18: R<1> = R([vmvnq_u32(t11[0])]);
		t10 = R([vbslq_u32(t9[0], t18[0], t10[0])]);
	}
	let t19: R<1> = R([vbicq_u32(live[0], t10[0])]);
	let mut t20: R<1> = t10;
	if any(&t19) {
		let t21: R<1>;
		let t22 = bits(&t19);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
			let mut t24 = [0u32; 8];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = ibd14fec1350702d3(l, lid0, splat(u32::MAX), x0, t23[j]);
				t24[j] = if t26 { u32::MAX } else { 0 };
			}
			t21 = core::mem::transmute::<[u32; 8], R<1>>(t24);
		} else {
			t21 = id37f2151bf82602a(l, lid0, t19, x0, x6);
		}
		t20 = R([vbslq_u32(t19[0], t21[0], t20[0])]);
	}
	let t27: R<1> = R([vbicq_u32(live[0], t20[0])]);
	let mut t28: R<1> = t20;
	if any(&t27) {
		let t29: R<1>;
		let t30 = bits(&t27);
		if t30.count_ones() <= 2 {
			let t31 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t32 = [0u32; 8];
			let mut t33 = t30;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x2, t31[j], 0u32);
				t32[j] = t34;
			}
			t29 = core::mem::transmute::<[u32; 8], R<1>>(t32);
		} else {
			let t35 = splat64(x2 as usize as u64);
			t29 = i5eb6b67aede8ef98(l, lid0, t27, t35, x3, t1);
		}
		let t36 = ix_on(t27, t29);
		let t37 = ld_u32(x2 as *const u8, t36, 1);
		let t38: R<1>;
		let t39 = bits(&t27);
		if t39.count_ones() <= 2 {
			let t40 = core::mem::transmute::<R<1>, [u32; 8]>(t37);
			let mut t41 = [0u32; 8];
			let mut t42 = t39;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43 = ibb72e794eb1cf2e8(l, lid0, splat(u32::MAX), x0, t40[j]);
				t41[j] = if t43 { u32::MAX } else { 0 };
			}
			t38 = core::mem::transmute::<[u32; 8], R<1>>(t41);
		} else {
			t38 = i42fff55eda965c86(l, lid0, t27, x0, t37);
		}
		t28 = R([vbslq_u32(t27[0], t38[0], t28[0])]);
	}
	let t44: R<1> = R([vandq_u32(live[0], t28[0])]);
	{
		res = R([vbslq_u32(t44[0], t7[0], res[0])]);
		live = R([vbicq_u32(live[0], t44[0])]);
	}
	if any(&live) {
		let t45: R<1>;
		let t46 = bits(&live);
		if t46.count_ones() <= 2 {
			let t47 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
			let mut t48 = [0u32; 8];
			let mut t49 = t46;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t47[j], 7u32);
				t48[j] = t50;
			}
			t45 = core::mem::transmute::<[u32; 8], R<1>>(t48);
		} else {
			let t51 = splat64(x1 as usize as u64);
			t45 = i5fc9e3d704c246fd(l, lid0, live, t51, x5, 7u32);
		}
		res = R([vbslq_u32(live[0], t45[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rl_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b93bd43c346be7b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(320usize) as *const u32).read_unaligned();
	return res;
}

/// `px_at`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0bd1cdfa0cb3bdb2(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 328u32.wrapping_add(4u32.wrapping_mul(x0));
	return res;
}

/// `tr_pop`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0bd5379b4be2d611(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	x2 = 0u32;
	loop {
		if !(x2 < 32u32) { break; }
		x1 = x1.wrapping_add(x0.wrapping_shr(x2 as u32) & 1u32);
		let t0 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `rr_string`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0bf3681e3493935b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>) -> R<1> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z1; 4];
	let [mut x3_0, mut x4_0] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i48a411dc0a9644e7(l, lid0, live, x0, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = addrs_w(x3_0, live);
	let t4 = ix_on(live, t1);
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = ib8c1577fa9db923f(l, lid0, live, x0, x1);
	let t7 = splat(46u32);
	let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vsubq_u32(x3_12[0], x3_8[0])]);
	let t10 = splat(2u32);
	let t11: R<1> = R([vcltq_u32(t9[0], t10[0])]);
	let t12: R<1> = R([vorrq_u32(t8[0], t11[0])]);
	let t13: R<1> = R([x3_8[0]]);
	let t14 = x3_0 + cat_w(t13, Z1);
	let t15 = lda_u8(t14, live);
	let t16 = splat(34i32 as u32);
	let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
	let t18: R<1> = R([vorrq_u32(t12[0], t17[0])]);
	let t19 = splat(1u32);
	let t20: R<1> = R([vsubq_u32(x3_12[0], t19[0])]);
	let t21: R<1> = R([t20[0]]);
	let t22 = x3_0 + cat_w(t21, Z1);
	let t23 = lda_u8(t22, live);
	let t24: R<1> = R([vcneq_u32(t23[0], t16[0])]);
	let t25: R<1> = R([vorrq_u32(t18[0], t24[0])]);
	let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
	{
		let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t26[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], t26[0])]);
	}
	if any(&live) {
		x4_0 = splat64((0usize as *const u8) as usize as u64);
		let t28 = addrs_w(x4_0, live);
		let t29 = Z1;
		x4_8 = t29;
		x4_12 = t29;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t30 = addrs_w(x4_0, live);
		x4_8 = R([vaddq_u32(x3_8[0], t19[0])]);
		x4_12 = R([vsubq_u32(x3_12[0], t19[0])]);
		x4_16 = 1i32 != 0;
		sta_u64(x2, live, x4_0);
		let t31 = x2 + splat64(8u64);
		sta_u32(t31, live, x4_8);
		let t32 = x2 + splat64(12u64);
		sta_u32(t32, live, x4_12);
		let t33 = x2 + splat64(16u64);
		let t34 = core::mem::transmute::<R<2>, [u32; 16]>(t33);
		let t35 = core::mem::transmute::<R<1>, [u32; 8]>(live);
		for j in 0..8 { if t35[j] != 0 { ((((t34[8 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8) as *mut u8).write_unaligned(x4_16 as u8); } }
		let t36 = x2 + splat64(17u64);
		let t37 = splat(x4_17 as u32);
		sta_u8(t36, live, t37);
		let t38 = x2 + splat64(18u64);
		let t39 = splat(x4_18 as u32);
		sta_u16(t38, live, t39);
		let t40 = x2 + splat64(20u64);
		let t41 = splat(x4_20);
		sta_u32(t40, live, t41);
		let mut t42 = [[0u8; 24]; 8];
		let t43 = core::mem::transmute::<R<2>, [u32; 16]>(x4_0);
		let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x4_8);
		let t45 = core::mem::transmute::<R<1>, [u32; 8]>(x4_12);
		for j in 0..8 { (t42[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8); (t42[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t44[j]); (t42[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t45[j]); (t42[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t42[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t42[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t42[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t46: R<1>;
		let t47 = bits(&live);
		if t47.count_ones() <= 2 {
			let mut t48 = [0u32; 8];
			let mut t49 = t47;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50: *const u8 = ((t42.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t51 = i98c01bc4a4fca4f2(l, lid0, splat(u32::MAX), t50);
				t48[j] = vgetq_lane_u32::<0>(t51[0]);
			}
			t46 = core::mem::transmute::<[u32; 8], R<1>>(t48);
		} else {
			t46 = i302f6e1bb6f336e2(l, lid0, live, t42.as_ptr() as *const u8, 0u32);
		}
		res = R([vbslq_u32(live[0], t46[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `i128_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c3af27f6c67a55e(l: &Launch, lid0: u32, k: R<1>, x0: i64) -> [u8; 16] {
	let mut x1_0: u64 = 0;
	let mut x1_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x1_0 = x0 as u64;
	x1_8 = x0.wrapping_shr(63i64 as u32);
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut u64).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(8) as *mut i64).write_unaligned(x1_8);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `ukl_reduce64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c8f0abfc36d3c6c(l: &Launch, lid0: u32, x0: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z1;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	if ((x0) == (0u32)) {
		res = x1 + x2;
		return res;
	}
	x3 = lt64s(x1, x2);
	let t0: R<2>;
	if ((x0) == (1u32)) {
		let mut t1 = Z2;
		let t2: R<1> = R([vmvnq_u32(x3[0])]);
		{
			t1 = R(core::array::from_fn(|r| vbslq_u32(x3[0], x1[r], t1[r])));
		}
		{
			t1 = R(core::array::from_fn(|r| vbslq_u32(t2[0], x2[r], t1[r])));
		}
		t0 = t1;
	} else {
		let mut t3 = Z2;
		let t4: R<1> = R([vmvnq_u32(x3[0])]);
		{
			t3 = R(core::array::from_fn(|r| vbslq_u32(x3[0], x2[r], t3[r])));
		}
		{
			t3 = R(core::array::from_fn(|r| vbslq_u32(t4[0], x1[r], t3[r])));
		}
		t0 = t3;
	}
	res = t0;
	return res;
}

