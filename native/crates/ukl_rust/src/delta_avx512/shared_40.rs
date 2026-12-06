//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_xwalk`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabbad06e864ffac1(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: bool, x3: R<2>, x4: R<1>) -> R<1> {
	let [mut x5, mut x6, mut x7, mut x8] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 144);
	let t3 = splat(12u32);
	let t4: R<1> = R([vaddq_u32(x1[0], t3[0])]);
	let t5: R<1> = R([t4[0]]);
	let t6 = t2 + cat_w(t5, Z1);
	let t7 = lda_u32(t6, live);
	let t8 = splat(536870912u32);
	let t9: R<1> = R([vandq_u32(t7[0], t8[0])]);
	let t10 = Z1;
	let t11: R<1> = R([vceqq_u32(t9[0], t10[0])]);
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	if any(&t12) {
		let t13 = i746ce0a589942106(l, lid0, t12, x0b, x0i, x1, x2, x3, x4, 0i32 != 0);
		res = R([vbslq_u32(t12[0], t13[0], res[0])]);
		live = R([vbicq_u32(live[0], t12[0])]);
	}
	if any(&live) {
		let t14 = ix_on(live, t0);
		let t15 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t14, 144);
		let t16: R<1>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 32]>(t15);
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t20 = [0u32; 16];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t18[16 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j]);
				t20[j] = t22;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t20);
		} else {
			t16 = i4e7f85ed6c92bde8(l, lid0, live, t15, x1);
		}
		x5 = t16;
		let t23 = ix_on(live, t0);
		let t24 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t23, 144);
		let t25 = ix_on(live, t0);
		let t26 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t25, 144);
		let t27: R<1>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = core::mem::transmute::<R<2>, [u32; 32]>(t26);
			let t30 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t31 = [0u32; 16];
			let mut t32 = t28;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), ((t29[16 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j]);
				t31[j] = t33;
			}
			t27 = core::mem::transmute::<[u32; 16], R<1>>(t31);
		} else {
			t27 = i7c06c1558ed043dc(l, lid0, live, t26, x1);
		}
		let t34: R<1>;
		let t35 = bits(&live);
		if t35.count_ones() <= 2 {
			let t36 = core::mem::transmute::<R<2>, [u32; 32]>(t24);
			let t37 = core::mem::transmute::<R<1>, [u32; 16]>(t27);
			let mut t38 = [0u32; 16];
			let mut t39 = t35;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = ia84cdeba6a5c086c(l, lid0, splat(u32::MAX), ((t36[16 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8, t37[j]);
				t38[j] = vgetq_lane_u32::<0>(t40[0]);
			}
			t34 = core::mem::transmute::<[u32; 16], R<1>>(t38);
		} else {
			t34 = id498eff907f92423(l, lid0, live, t24, t27);
		}
		x6 = t34;
		let t41 = splat(4294967295u32);
		let t42: R<1> = R([vceqq_u32(x6[0], t41[0])]);
		let t43: R<1> = R([vandq_u32(live[0], t42[0])]);
		{
			res = R([vbslq_u32(t43[0], t10[0], res[0])]);
			live = R([vbicq_u32(live[0], t43[0])]);
		}
		if any(&live) {
			let t44 = splat(2u32);
			let t45: R<1> = R([vceqq_u32(x5[0], t44[0])]);
			let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
			if any(&t46) {
				let t47 = i746ce0a589942106(l, lid0, t46, x0b, x0i, x1, x2, x3, x4, 1i32 != 0);
				res = R([vbslq_u32(t46[0], t47[0], res[0])]);
				live = R([vbicq_u32(live[0], t46[0])]);
			}
			if any(&live) {
				x7 = i746ce0a589942106(l, lid0, live, x0b, x0i, x1, x2, x3, x4, 0i32 != 0);
				let t48: R<1> = R([vcgtq_u32(x7[0], t10[0])]);
				let t49: R<1> = R([vandq_u32(vdupq_n_u32(if x2 { u32::MAX } else { 0 }), t48[0])]);
				let t50: R<1> = R([vbicq_u32(live[0], t49[0])]);
				let mut t51: R<1> = t49;
				if any(&t50) {
					let t52 = i50c4a9024b98e805(l, lid0, t50, x0b, x0i, x1);
					let t53: R<1> = R([vmvnq_u32(t52[0])]);
					t51 = R([vbslq_u32(t50[0], t53[0], t51[0])]);
				}
				let t54: R<1> = R([vandq_u32(live[0], t51[0])]);
				{
					res = R([vbslq_u32(t54[0], x7[0], res[0])]);
					live = R([vbicq_u32(live[0], t54[0])]);
				}
				if any(&live) {
					let t55 = splat(4u32);
					let t56: R<1> = R([vceqq_u32(x5[0], t55[0])]);
					let mut t57 = Z1;
					let t58: R<1> = R([vandq_u32(live[0], t56[0])]);
					let t59: R<1> = R([vbicq_u32(live[0], t56[0])]);
					if any(&t58) {
						let t60: R<1>;
						let t61 = bits(&t58);
						if t61.count_ones() <= 2 {
							let t62 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
							let mut t63 = [0u32; 16];
							let mut t64 = t61;
							while t64 != 0 {
								let j = t64.trailing_zeros() as usize;
								t64 &= t64 - 1;
								let t65 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t62[j], 1u32, 1i32);
								t63[j] = t65;
							}
							t60 = core::mem::transmute::<[u32; 16], R<1>>(t63);
						} else {
							let t66 = splat(1u32);
							let t67 = splat(1i32 as u32);
							t60 = ifb2ef948ef033061(l, lid0, t58, x0b, x0i, x6, t66, t67);
						}
						let t68 = i4a335086108f3383(l, lid0, t58, x0b, x0i, x1, x6, t60, t41, t41);
						let t69: R<1> = R([vmvnq_u32(t68[0])]);
						let t70: R<1> = R([vandq_u32(t58[0], t69[0])]);
						let mut t71: R<1> = t69;
						if any(&t70) {
							let t72: R<1>;
							let t73 = bits(&t70);
							if t73.count_ones() <= 2 {
								let t74 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
								let mut t75 = [0u32; 16];
								let mut t76 = t73;
								while t76 != 0 {
									let j = t76.trailing_zeros() as usize;
									t76 &= t76 - 1;
									let t77 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t74[j], 0u32, 1i32);
									t75[j] = t77;
								}
								t72 = core::mem::transmute::<[u32; 16], R<1>>(t75);
							} else {
								let t78 = splat(1i32 as u32);
								t72 = ifb2ef948ef033061(l, lid0, t70, x0b, x0i, x6, t10, t78);
							}
							let t79 = i4a335086108f3383(l, lid0, t70, x0b, x0i, x1, x6, t72, t41, t41);
							let t80: R<1> = R([vmvnq_u32(t79[0])]);
							t71 = R([vbslq_u32(t70[0], t80[0], t71[0])]);
						}
						let t81: R<1> = R([vshrq_n_u32::<31>(t71[0])]);
						t57 = R([vbslq_u32(t58[0], t81[0], t57[0])]);
					}
					if any(&t59) {
						let t82 = ix_on(t59, t0);
						let t83 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t82, 144);
						let t84 = ix_on(t59, t0);
						let t85 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t84, 144);
						let t86 = ix_on(t59, t0);
						let t87 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t86, 144);
						let t88: R<1>;
						let t89 = bits(&t59);
						if t89.count_ones() <= 2 {
							let t90 = core::mem::transmute::<R<2>, [u32; 32]>(t85);
							let t91 = core::mem::transmute::<R<1>, [u32; 16]>(t87);
							let mut t92 = [0u32; 16];
							let mut t93 = t89;
							while t93 != 0 {
								let j = t93.trailing_zeros() as usize;
								t93 &= t93 - 1;
								let t94 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t90[16 + j] as u64) << 32 | t90[j] as u64) as usize as *const u8, t91[j], 2u32);
								t92[j] = t94;
							}
							t88 = core::mem::transmute::<[u32; 16], R<1>>(t92);
						} else {
							t88 = i5eb6b67aede8ef98(l, lid0, t59, t85, t87, t44);
						}
						let t95: R<1> = R([t88[0]]);
						let t96 = t83 + cat_w(t95, Z1);
						let t97 = lda_u32(t96, t59);
						let t98: R<1>;
						let t99 = bits(&t59);
						if t99.count_ones() <= 2 {
							let t100 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
							let t101 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
							let t102 = core::mem::transmute::<R<1>, [u32; 16]>(t97);
							let mut t103 = [0u32; 16];
							let mut t104 = t99;
							while t104 != 0 {
								let j = t104.trailing_zeros() as usize;
								t104 &= t104 - 1;
								let t105 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t100[j], t101[j], t102[j] as i32);
								t103[j] = t105;
							}
							t98 = core::mem::transmute::<[u32; 16], R<1>>(t103);
						} else {
							t98 = ifb2ef948ef033061(l, lid0, t59, x0b, x0i, x6, x5, t97);
						}
						let t106 = i4a335086108f3383(l, lid0, t59, x0b, x0i, x1, x6, t98, t41, t41);
						let t107: R<1> = R([vmvnq_u32(t106[0])]);
						let t108: R<1> = R([vshrq_n_u32::<31>(t107[0])]);
						t57 = R([vbslq_u32(t59[0], t108[0], t57[0])]);
					}
					x8 = R([vtstq_u32(t57[0], t57[0])]);
					let mut t109 = Z1;
					let t110: R<1> = R([vandq_u32(live[0], x8[0])]);
					let t111: R<1> = R([vbicq_u32(live[0], x8[0])]);
					if any(&t110) {
						let t112: R<1>;
						let t113 = bits(&t110);
						if t113.count_ones() <= 2 {
							let t114 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
							let t115 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
							let t116 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
							let t117 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
							let mut t118 = [0u32; 16];
							let mut t119 = t113;
							while t119 != 0 {
								let j = t119.trailing_zeros() as usize;
								t119 &= t119 - 1;
								let t120 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t114[j], 2147483647u32, 1i32, ((t115[16 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], t117[j]);
								t118[j] = t120;
							}
							t112 = core::mem::transmute::<[u32; 16], R<1>>(t118);
						} else {
							let t121 = splat(2147483647u32);
							let t122 = splat(1i32 as u32);
							t112 = i87a2579a8ffd56c5(l, lid0, t110, x0b, x0i, x1, t121, t122, x3, x4, x7);
						}
						t109 = R([vbslq_u32(t110[0], t112[0], t109[0])]);
					}
					{
						t109 = R([vbslq_u32(t111[0], x7[0], t109[0])]);
					}
					res = R([vbslq_u32(live[0], t109[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `k0_places`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabd999a9a86e77a5(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 428u32.wrapping_add(4u32.wrapping_mul(x0.wrapping_add(1u32)));
	return res;
}

/// `wave_retract_scan_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabf9c24c955fa955(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `atom_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac1c2d6aa023604e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<2> {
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
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 24);
	let t3 = Z1;
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = i5dd5b04ed9453936(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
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

/// `src_rank`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac3454dc8211c3f2(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<1> {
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
			let t14 = i5ebcfb037262e0f8(l, lid0, t12, x0b, x0i, x6, t0);
			t13 = R([vbslq_u32(t12[0], t14[0], t13[0])]);
		}
		let mut t15 = Z1;
		let t16: R<1> = R([vandq_u32(t9[0], t13[0])]);
		let t17: R<1> = R([vbicq_u32(t9[0], t13[0])]);
		{
			let t18 = splat(1u32);
			t15 = R([vbslq_u32(t16[0], t18[0], t15[0])]);
		}
		{
			let t19 = Z1;
			t15 = R([vbslq_u32(t17[0], t19[0], t15[0])]);
		}
		let t20: R<1> = R([vaddq_u32(x5[0], t15[0])]);
		x5 = R([vbslq_u32(t9[0], t20[0], x5[0])]);
		let t21: R<1> = R([vandq_u32(t9[0], live[0])]);
		let t22 = splat(1u32);
		let t23: R<1> = R([vaddq_u32(x6[0], t22[0])]);
		let t24 = x6;
		x6 = t23;
	}
	res = x5;
	return res;
}

/// `state_count`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac62a02cc41ccba3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32, x3: R<2>, x4: &mut R<2>) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x5, mut x7, mut x8] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x5 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x5[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = splat64(x0 as usize as u64);
		let t4 = i134db8613b1ab0de(l, lid0, t0, t3, x5);
		let t5 = iota(0u32);
		let t6 = ix_on(t0, t5);
		let t7 = ld_u8((t4.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t6, 80);
		let t8: R<1> = R([vceqzq_u32(t7[0])]);
		let t9: R<1> = R([vandq_u32(t0[0], t8[0])]);
		if any(&t9) {
			let t10 = t4.as_ptr() as *const u8;
			let t11 = i70182bbd39eccf8d(l, lid0, t9, t10, 0u32, x2, &mut x7, &mut x8);
			let t12: R<1> = R([vandq_u32(t9[0], t11[0])]);
			let mut t13: R<1> = t11;
			if any(&t12) {
				let t14 = ix_on(t12, t5);
				let t15 = ld_u64((t4.as_ptr() as *const u8) as *const u8, t14, 80);
				let t16 = id84af425768c8bec(l, lid0, t12, t15, x7, x8, x3, &mut (*x4));
				t13 = R([vbslq_u32(t12[0], t16[0], t13[0])]);
			}
			res = R([vbslq_u32(t9[0], t13[0], res[0])]);
			live = R([vbicq_u32(live[0], t9[0])]);
		}
		let t17: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t17) {
			let t18 = ix_on(t17, t5);
			x5 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t18, 80);
		}
		let t19: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t20[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_srow`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac6e12d42582d9c4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<1>, x5: R<1>) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10] = [Z1; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(255u32);
	x6 = R([vandq_u32(x5[0], t0[0])]);
	let t1: R<1> = R([vshlq_u32(x5[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	x7 = R([vandq_u32(t1[0], t0[0])]);
	let t2 = Z1;
	let t3 = i5eb6b67aede8ef98(l, lid0, live, x3, x4, t2);
	let t4: R<1> = R([t3[0]]);
	let t5 = x3 + cat_w(t4, Z1);
	let t6 = lda_u32(t5, live);
	x8 = ib74f3c9ac866c9c7(l, lid0, live, x1, t6, x6);
	let t7 = i7c06c1558ed043dc(l, lid0, live, x1, x8);
	x9 = id498eff907f92423(l, lid0, live, x2, t7);
	let t8 = splat(4u32);
	let t9: R<1> = R([vaddq_u32(t8[0], x6[0])]);
	let t10 = i5eb6b67aede8ef98(l, lid0, live, x3, x4, t9);
	let t11: R<1> = R([t10[0]]);
	let t12 = x3 + cat_w(t11, Z1);
	x10 = lda_u32(t12, live);
	let t13 = splat(12u32);
	let t14: R<1> = R([vaddq_u32(x8[0], t13[0])]);
	let t15: R<1> = R([t14[0]]);
	let t16 = x1 + cat_w(t15, Z1);
	let t17 = lda_u32(t16, live);
	let t18 = splat(536870912u32);
	let t19: R<1> = R([vandq_u32(t17[0], t18[0])]);
	let t20: R<1> = R([vcneq_u32(t19[0], t2[0])]);
	let t21 = splat(1073741824u32);
	let t22: R<1> = R([vandq_u32(x10[0], t21[0])]);
	let t23: R<1> = R([vcneq_u32(t22[0], t2[0])]);
	let t24: R<1> = R([vandq_u32(t20[0], t23[0])]);
	let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
	if any(&t25) {
		let t26: R<1>;
		let t27 = bits(&t25);
		if t27.count_ones() <= 2 {
			let t28 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t30 = [0u32; 16];
			let mut t31 = t27;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t28[16 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j]);
				t30[j] = t32;
			}
			t26 = core::mem::transmute::<[u32; 16], R<1>>(t30);
		} else {
			t26 = i6b371e870e33c626(l, lid0, t25, x1, x8);
		}
		let t33 = splat(1u32);
		let t34: R<1> = R([vsubq_u32(t26[0], t33[0])]);
		let t35: R<1> = R([vceqq_u32(x7[0], t34[0])]);
		let t36 = splat(2147483647u32);
		let t37: R<1> = R([vceqq_u32(x10[0], t36[0])]);
		let t38: R<1> = R([vorrq_u32(t35[0], t37[0])]);
		let t39: R<1> = R([vandq_u32(t25[0], t38[0])]);
		{
			let t40 = splat64(0i64 as u64);
			res = R(core::array::from_fn(|r| vbslq_u32(t39[0], t40[r], res[r])));
			live = R([vbicq_u32(live[0], t39[0])]);
		}
		let t41: R<1> = R([vandq_u32(t25[0], live[0])]);
		if any(&t41) {
			let t42 = splat(1073741823u32);
			let t43: R<1> = R([vandq_u32(x10[0], t42[0])]);
			x10 = R([vbslq_u32(t41[0], t43[0], x10[0])]);
		}
	}
	if any(&live) {
		let t44: R<1>;
		let t45 = bits(&live);
		if t45.count_ones() <= 2 {
			let t46 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let t47 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
			let mut t48 = [0u32; 16];
			let mut t49 = t45;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t46[16 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], 3u32);
				t48[j] = t50;
			}
			t44 = core::mem::transmute::<[u32; 16], R<1>>(t48);
		} else {
			t44 = i5fc9e3d704c246fd(l, lid0, live, x2, x9, 3u32);
		}
		let t51 = i8397c2d7e5343f27(l, lid0, live, x0, x2, x9, t44, x10, x7);
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t51[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ch_agg_result`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac89ea73da467496(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>) -> R<1> {
	let mut x5 = [[0u8; 208]; 16];
	let [mut x6, mut x7] = [Z1; 2];
	let mut x8 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i9e732bb0c433a34c(l, lid0, live, x0, x2, x3);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	x6 = i73db4e1a9f328985(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vcneq_u32(x6[0], t3[0])]);
		t2 = R([vandq_u32(t2[0], t4[0])]);
		if !any(&t2) { break; }
		let mut t5 = Z1;
		let t6 = splat64(x1 as usize as u64);
		let t7 = ibb1f684c5def415d(l, lid0, t2, x0, t6, x6);
		let t8: R<1> = R([vmvnq_u32(t7[0])]);
		let t9: R<1> = R([vandq_u32(t2[0], t8[0])]);
		if any(&t9) {
			t5 = R([vorrq_u32(t5[0], t9[0])]);
		}
		let t10: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t5[0])]);
		if any(&t10) {
			let t11 = i7d19448374910ed6(l, lid0, t10, x0, x6);
			let t12 = splat64(((-1i32) as i64) as u64);
			let t13 = splat64(((-1i32) as i64) as u64);
			x7 = i9df262916e8be9a4(l, lid0, t10, x0, x2, x3, t11, t12, t13);
			let t14: R<1> = R([vcneq_u32(x7[0], t3[0])]);
			let t15: R<1> = R([vandq_u32(t10[0], t14[0])]);
			let mut t16: R<1> = t14;
			if any(&t15) {
				let t17 = cat_w(lo(x7), Z1);
				let t18 = ib50a72759a1b2530(l, lid0, t15, x0, x2, t17, &mut x8);
				let t19 = splat(1u32);
				let t20: R<1> = R([vceqq_u32(t18[0], t19[0])]);
				t16 = R([vbslq_u32(t15[0], t20[0], t16[0])]);
			}
			let t21 = eq64(x8, x4);
			let t22: R<1> = R([vandq_u32(t16[0], t21[0])]);
			let t23: R<1> = R([vandq_u32(t10[0], t22[0])]);
			{
				let t24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t23[0], t24[0], res[0])]);
				live = R([vbicq_u32(live[0], t23[0])]);
			}
		}
		let t25: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t26 = i73db4e1a9f328985(l, lid0, t25, x5.as_mut_ptr() as *const u8, 0u32);
		x6 = R([vbslq_u32(t25[0], t26[0], x6[0])]);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ch_agg_rel`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac93a5ecc9e9f7cf(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x0[0], vdupq_n_s32((8u32 & 31) as i32))]);
	let t1 = splat(2147483648u32);
	let t2: R<1> = R([vorrq_u32(t1[0], t0[0])]);
	let t3 = splat(4u32);
	let t4: R<1> = R([vmulq_u32(t3[0], x1[0])]);
	let t5: R<1> = R([vaddq_u32(t4[0], x2[0])]);
	res = R([vorrq_u32(t2[0], t5[0])]);
	return res;
}

/// `wv_end_rel`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac98eb167ddd3456(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<1> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ida1ddee9d697f8f3(l, lid0, live, x2, x3, 0u32);
	x5 = (x2.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned();
	x6 = i6c26bb9a131a7cc4(l, lid0, live, x0, x5, x4);
	let t1 = if14f6669d904bb9c(l, lid0, live, x0, x5);
	if ((t1) == (0u32)) {
		res = splat(4294967295u32);
		return res;
	}
	let t2 = ibd14fec1350702d3(l, lid0, live, x0, x6);
	let t3: u32;
	if t2 {
		let t4 = i45f0b33370fd0a0b(l, lid0, live, x0, x6);
		t3 = t4.wrapping_sub(1u32).wrapping_add(0u32);
	} else {
		t3 = i45f0b33370fd0a0b(l, lid0, live, x0, x6);
	}
	res = ia84cdeba6a5c086c(l, lid0, live, x1, t3);
	return res;
}

/// `ch_loc_col`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacc2235152d60125(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_shr(16u32 as u32) & 255u32;
	return res;
}

/// `atoms_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacfba33cefde65c7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<2>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ib4824771414547f4(l, lid0, live, x0, 0u32);
	let t0 = ib4824771414547f4(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = ib4824771414547f4(l, lid0, live, x0, 48u32);
	x6 = if4f8b1f886891105(l, lid0, live, x0, 80u32, 8u32);
	let t1 = shr64(x2, 32u64 as u32);
	x7 = R([t1[0]]);
	let t2: R<1> = R([x2[0]]);
	let t3 = splat(x5);
	x8 = R([vandq_u32(t2[0], t3[0])]);
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = R([vandq_u32(t4[0], t5[0])]);
		if !any(&t4) { break; }
		let t6 = splat(8u32);
		let t7: R<1> = R([vmulq_u32(t6[0], x8[0])]);
		let t8 = splat(x6);
		let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
		let t10 = ix_on(t4, t9);
		x9 = ld_u32(a0 as *const u8, t10, 1);
		let t11 = Z1;
		let t12: R<1> = R([vceqq_u32(x9[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(t4[0], t12[0])]);
		{
			let t14 = splat(4294967295u32);
			res = R([vbslq_u32(t13[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		let t15: R<1> = R([vandq_u32(t4[0], live[0])]);
		if any(&t15) {
			let t16 = splat(1u32);
			x10 = R([vsubq_u32(x9[0], t16[0])]);
			let t17: R<1> = R([vmulq_u32(t6[0], x8[0])]);
			let t18 = splat(x6);
			let t19: R<1> = R([vaddq_u32(t18[0], t17[0])]);
			let t20 = splat(4u32);
			let t21: R<1> = R([vaddq_u32(t19[0], t20[0])]);
			let t22 = ix_on(t15, t21);
			let t23 = ld_u32(a0 as *const u8, t22, 1);
			let t24: R<1> = R([vceqq_u32(t23[0], x7[0])]);
			let t25 = splat(x3);
			let t26: R<1> = R([vcgeq_u32(x10[0], t25[0])]);
			let t27: R<1> = R([vandq_u32(t24[0], t26[0])]);
			let t28 = splat(x4);
			let t29: R<1> = R([vcltq_u32(x10[0], t28[0])]);
			let t30: R<1> = R([vandq_u32(t27[0], t29[0])]);
			let t31: R<1> = R([vandq_u32(t15[0], t30[0])]);
			let mut t32: R<1> = t30;
			if any(&t31) {
				let t33 = splat(x3);
				let t34: R<1> = R([vsubq_u32(x10[0], t33[0])]);
				let t35: R<1>;
				let t36 = bits(&t31);
				if t36.count_ones() <= 2 {
					let t37 = core::mem::transmute::<R<1>, [u32; 16]>(t34);
					let mut t38 = [0u32; 16];
					let mut t39 = t36;
					while t39 != 0 {
						let j = t39.trailing_zeros() as usize;
						t39 &= t39 - 1;
						let t40 = ic09a807fc5542f37(l, lid0, splat(u32::MAX), x0, t37[j], x1);
						t38[j] = vgetq_lane_u32::<0>(t40[0]);
					}
					t35 = core::mem::transmute::<[u32; 16], R<1>>(t38);
				} else {
					t35 = i0231337b459376f0(l, lid0, t31, x0, t34, x1);
				}
				t32 = R([vbslq_u32(t31[0], t35[0], t32[0])]);
			}
			let t41: R<1> = R([vandq_u32(t15[0], t32[0])]);
			{
				res = R([vbslq_u32(t41[0], x10[0], res[0])]);
				live = R([vbicq_u32(live[0], t41[0])]);
			}
		}
		let t42: R<1> = R([vandq_u32(t4[0], live[0])]);
		let t43 = splat(1u32);
		let t44: R<1> = R([vaddq_u32(x8[0], t43[0])]);
		let t45 = splat(x5);
		x8 = R([vandq_u32(t44[0], t45[0])]);
		t4 = R([vandq_u32(t4[0], live[0])]);
	}
	res
}

/// `chains_scan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad5db479016d6daa(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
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
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i66cbcdea38c251b5(l, lid0, live, arg0, arg2);
		x13 = 0u32;
		x14 = 0u32;
		x15 = 0u32;
		x16 = 0u32;
		x17 = 0u32;
		loop {
			if !(x17 < x12) { break; }
			x18 = 2560u32.wrapping_add(24u32.wrapping_mul(x17));
			x19 = (x11.wrapping_add((x18.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			x20 = (x11.wrapping_add((x18.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
			x13 = x13.wrapping_add(x19);
			x14 = x14.wrapping_add(x19.wrapping_mul((x11.wrapping_add((x18 as u64) as usize) as *const u32).read_unaligned()));
			let mut t11: bool = x19 > 0u32;
			if t11 {
				t11 = (x20 & 65535u32) > x15;
			}
			if t11 {
				x15 = x20 & 65535u32;
			}
			x16 = x16.wrapping_add(x19.wrapping_mul(x20.wrapping_shr(16u32 as u32)));
			let t12 = x17;
			x17 = x17.wrapping_add(1u32);
		}
		x21 = 16u32;
		loop {
			if !(x21 < 2u32.wrapping_mul(x16.wrapping_add(x13))) { break; }
			x21 = x21.wrapping_mul(2u32);
		}
		x22 = (2560u32.wrapping_add(24u32.wrapping_mul(x12)).wrapping_add(7u32) & (!7u32)).wrapping_add(176u32.wrapping_mul((x11.wrapping_add(588usize) as *const u32).read_unaligned()));
		x23 = x22.wrapping_add(8u32.wrapping_mul(x21));
		x24 = x23.wrapping_add(4u32.wrapping_mul(x13));
		x25 = x24.wrapping_add(4u32.wrapping_mul(x13)).wrapping_add(7u32) & (!7u32);
		x26 = x25.wrapping_add(4u32.wrapping_mul(x14));
		let t13 = i13d2d51d43a9d28e(l, lid0, live, arg5, 11u32, x26 as u64);
		if !(t13) {
			return;
		}
		x27 = 0u32;
		x28 = x25;
		x29 = 0u32;
		loop {
			if !(x29 < x12) { break; }
			x30 = 2560u32.wrapping_add(24u32.wrapping_mul(x29));
			x31 = (x11.wrapping_add((x30 as u64) as usize) as *const u32).read_unaligned();
			x32 = (x11.wrapping_add((x30.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			(x11.wrapping_add((x30 as u64) as usize) as *mut u32).write_unaligned(x27);
			x33 = 0u32;
			loop {
				if !(x33 < x32) { break; }
				(x11.wrapping_add((x23.wrapping_add(4u32.wrapping_mul(x27)) as u64) as usize) as *mut u32).write_unaligned(x28);
				let t14 = x27;
				x27 = x27.wrapping_add(1u32);
				x28 = x28.wrapping_add(4u32.wrapping_mul(x31));
				let t15 = x33;
				x33 = x33.wrapping_add(1u32);
			}
			let t16 = x29;
			x29 = x29.wrapping_add(1u32);
		}
		x34 = 0u32;
		loop {
			if !(x34 < 2u32.wrapping_mul(x21)) { break; }
			(x11.wrapping_add((x22.wrapping_add(4u32.wrapping_mul(x34)) as u64) as usize) as *mut u32).write_unaligned(0u32);
			let t17 = x34;
			x34 = x34.wrapping_add(1u32);
		}
		(x11.wrapping_add(480usize) as *mut u32).write_unaligned(x12);
		(x11.wrapping_add(484usize) as *mut u32).write_unaligned(x13);
		(x11.wrapping_add(488usize) as *mut u32).write_unaligned(x15);
		(x11.wrapping_add(512usize) as *mut u32).write_unaligned(x21);
		(x11.wrapping_add(516usize) as *mut u32).write_unaligned(x22);
		(x11.wrapping_add(520usize) as *mut u32).write_unaligned(x23);
		(x11.wrapping_add(536usize) as *mut u32).write_unaligned(x24);
		(x11.wrapping_add(524usize) as *mut u32).write_unaligned(x26);
	}
}

/// `st_adds`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad5df55d7c5124bd(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(24u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	res = lda_u32(t3, live);
	return res;
}

/// `ch_view_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad5eb08a509cbcdc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x3 = 0u32;
	't0: loop {
		if !(x3 < 7u32) { break; }
		let t1 = i33c18fc931fb820f(l, lid0, live, x0, x3);
		let mut t2: bool = t1 != 0i64;
		if t2 {
			let t3 = i33c18fc931fb820f(l, lid0, live, x0, x3);
			t2 = t3 == x1;
		}
		let mut t4: bool = t2;
		if t4 {
			let t5 = ic77ae4622f2e0427(l, lid0, live, x3);
			t4 = t5 == x2;
		}
		if t4 {
			res = x3;
			return res;
		}
		let t6 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = 4294967295u32;
	return res;
}

/// `merge_rowsout_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad60479da8891f27(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t7 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t8 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		let t10 = i3587e9efd9ca59e9(l, lid0, live, t5, t9);
		let t11 = ic2fb3db72f4cba9e(l, lid0, live, (t0.as_ptr().wrapping_add(16usize) as *const *const u8).read_unaligned());
		let t12 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t13 = i05d2dbd38ed457a9(l, lid0, live, t12);
		t4 = i3587e9efd9ca59e9(l, lid0, live, t10, t11.wrapping_mul(t13));
	}
	res = t4;
	return res;
}

/// `sk_label_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad8f16fdb2e20327(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: u64) -> R<1> {
	let mut x3 = Z1;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ib7c24f594b631e17(l, lid0, live, x1);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let mut t4 = splat(if (x0.wrapping_add(56usize) as *const u64).read_unaligned() >= 1024u64 { u32::MAX } else { 0 });
		if ((((x0.wrapping_add(56usize) as *const u64).read_unaligned()) >= (1024u64))) {
			let t5: R<1>;
			let t6 = bits(&live);
			if t6.count_ones() <= 2 {
				let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let mut t8 = [0u32; 16];
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = if83b8e17a12650f2(l, lid0, splat(u32::MAX), x0, ((t7[16 + j] as u64) << 32 | t7[j] as u64) as i64);
					t8[j] = t10;
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t8);
			} else {
				t5 = iff4c754c44077276(l, lid0, live, x0, x1);
			}
			let t11 = ix_on(live, t5);
			let t12 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t11, 16);
			t4 = eq64(t12, splat64((-1i64) as u64));
		}
		let t13: R<1> = R([vandq_u32(live[0], t4[0])]);
		{
			let t14 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t13[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		if any(&live) {
			let t15 = bits(&live);
			if t15.count_ones() <= 2 {
				let mut t16 = t15;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					ia24cedc4624d8b5a(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				ia24cedc4624d8b5a(l, lid0, live, x0);
			}
			let t17: R<1>;
			let t18 = bits(&live);
			if t18.count_ones() <= 2 {
				let t19 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let mut t20 = [0u32; 16];
				let mut t21 = t18;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					let t22 = if83b8e17a12650f2(l, lid0, splat(u32::MAX), x0, ((t19[16 + j] as u64) << 32 | t19[j] as u64) as i64);
					t20[j] = t22;
				}
				t17 = core::mem::transmute::<[u32; 16], R<1>>(t20);
			} else {
				t17 = iff4c754c44077276(l, lid0, live, x0, x1);
			}
			x3 = t17;
			let t23 = ix_on(live, x3);
			let t24 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t23, 16);
			let t25 = eq64(t24, splat64((-1i64) as u64));
			let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
			{
				let t27 = words1(x3);
				stj_u64(t26, x1, |j| (x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut u8).add(t27[j] as usize * 16));
				let t28 = splat64(0i64 as u64);
				let t29 = words1(x3);
				stj_u64(t26, t28, |j| (x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u8).add(t29[j] as usize * 16));
				let t30 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
				if any(&t26) { (x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64)); }
			}
			let t31: R<1> = R([vbicq_u32(live[0], t25[0])]);
			if any(&t31) {
				let t32 = ix_on(t31, x3);
				let t33 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t32, 16);
				let t34 = eq64(t33, splat64(0i64 as u64));
				let t35: R<1> = R([vandq_u32(t31[0], t34[0])]);
				{
					let t36 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
					if any(&t35) { (x0.wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add(72usize) as *const u64).read_unaligned().wrapping_sub(1u64)); }
				}
			}
			let t37 = ix_on(live, x3);
			x4 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t37, 16);
			let t38 = splat64(2u64) * x4;
			let t39 = t38 * splat64(x2);
			let t40 = t39 + splat64(x2.wrapping_mul(x2));
			let t41 = splat64((x0.wrapping_add(64usize) as *const u64).read_unaligned()) + t40;
			let t42 = core::mem::transmute::<R<2>, [u32; 32]>(t41);
			let t43 = bits(&live);
			if t43 != 0 { let j = 31 - t43.leading_zeros() as usize; (x0.wrapping_add(64usize) as *mut u64).write_unaligned((t42[16 + j] as u64) << 32 | t42[j] as u64); }
			let t44 = ix_on(live, x3);
			let t45 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t44, 16);
			let t46 = t45 + splat64((x2 as i64) as u64);
			let t47 = words1(x3);
			stj_u64(live, t46, |j| (x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u8).add(t47[j] as usize * 16));
			let t48 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t48[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `rel_own_len`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae1f517d99912b43(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(40u32).wrapping_add(0u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `chains_finish_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae4bda76f6d9fe42(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `own_print`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae5623e79ae2db2a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = splat64(2685821657736338717u64);
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, t0);
		let t5 = i0f2e28f706a49eb1(l, lid0, t0, x0b, x0i, x1, t4);
		let t6 = x4 ^ t5;
		let t7 = t6 * splat64(15485907386658061715u64);
		x4 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t7[r], x4[r])));
		let t8: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t9 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t10 = shr64(x4, 56u64 as u32);
	res = R([t10[0]]);
	return res;
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae91517f75f7df19(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i785e2817ffd84874(l, lid0, live, x0, x1, x2);
	let t1 = splat64(x0 as usize as u64);
	let t2 = i134db8613b1ab0de(l, lid0, live, t1, t0);
	let t3 = splat(x2);
	let t4 = splat(x3);
	res = i034dcc8d62770ea2(l, lid0, live, t2.as_ptr() as *const u8, 0u32, t3, t4);
	return res;
}

/// `wv_view_step`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae936be207cd9ed6(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut x5: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	x4 = ic848a1b9e59e9e96(l, lid0, splat(u32::MAX), x0, x3);
	let mut t0: bool = x4 == 1u32;
	if !t0 {
		t0 = x4 == 2u32;
	}
	let mut t1: bool = t0;
	if !t1 {
		t1 = x4 == 3u32;
	}
	let mut t2: bool = t1;
	if !t2 {
		t2 = x4 == 4u32;
	}
	let mut t3: bool = t2;
	if t3 {
		let t4 = i2eefbc2c77567abc(l, lid0, splat(u32::MAX), x0, x3);
		t3 = t4 == 255u32;
	}
	x5 = t3;
	let t5 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x1, x2, 0u32);
	let t6 = i57b7276913479113(l, lid0, splat(u32::MAX), x0, (x1.wrapping_add((t5 as u64) as usize) as *const u32).read_unaligned());
	let mut t7: bool = t6;
	if t7 {
		t7 = !x5;
	}
	res = t7;
	return res;
}

/// `k0_reindex`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaeacf93e43525826(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	x4 = 384u32.wrapping_add((x0.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
	x5 = x2;
	let mut t0 = live;
	loop {
		let t1 = iota(x5);
		let t2 = splat(x1);
		let t3: R<1> = R([vcltq_u32(t1[0], t2[0])]);
		t0 = R([vandq_u32(t0[0], t3[0])]);
		if !any(&t0) { break; }
		let t4 = Z1;
		let t5: R<1> = R([vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32).wrapping_add(x4.wrapping_add(32u32))), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
		let t6 = words1(t5);
		stj_u32(t0, t4, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
		let t7: R<1> = R([vandq_u32(t0[0], live[0])]);
		x5 = x5.wrapping_add(x3);
	}
	i1524a186ede64168(l, lid0, live);
	let t8 = iota(x2);
	let t9 = Z1;
	let t10: R<1> = R([vceqq_u32(t8[0], t9[0])]);
	let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
	if any(&t11) {
		if any(&t11) { (x0.wrapping_add((x4 as u64) as usize) as *mut u32).write_unaligned(0u32); }
		if any(&t11) { (x0.wrapping_add((x4.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(5u32); }
		x6 = 0u32;
		loop {
			if !(x6 < 4u32) { break; }
			if any(&t11) { (x0.wrapping_add((x4 as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x6) as u64) as usize) as *mut u16).write_unaligned(0u16); }
			let t12 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		if any(&t11) { (x0.wrapping_add((x4.wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(x1); }
		if any(&t11) { (x0.wrapping_add((x4.wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(0u32); }
		if any(&t11) { (x0.wrapping_add(352usize) as *mut u64).write_unaligned(x4.wrapping_add(32u32).wrapping_add(4u32.wrapping_mul(x1)).wrapping_sub(384u32) as u64); }
		if any(&t11) { (x0.wrapping_add(360usize) as *mut u64).write_unaligned(x4 as u64); }
		if any(&t11) { (x0.wrapping_add(368usize) as *mut u64).write_unaligned(0u64); }
		x7 = splat(384u32);
		loop {
			let t13 = splat(x4);
			let t14: R<1> = R([vcltq_u32(x7[0], t13[0])]);
			let t15: R<1> = R([vandq_u32(t14[0], t11[0])]);
			if !any(&t15) { break; }
			let t16 = splat(4u32);
			let t17: R<1> = R([vaddq_u32(x7[0], t16[0])]);
			let t18 = ix_on(t11, t17);
			let t19 = ld_u32(x0 as *const u8, t18, 1);
			let t20: R<1> = R([vcleq_u32(t19[0], t16[0])]);
			let t21 = ix_on(t11, x7);
			let t22 = ld_u32(x0 as *const u8, t21, 1);
			let t23 = splat(4294967295u32);
			let t24: R<1> = R([vcneq_u32(t22[0], t23[0])]);
			let t25: R<1> = R([vandq_u32(t20[0], t24[0])]);
			let t26: R<1> = R([vandq_u32(t25[0], t11[0])]);
			if any(&t26) {
				let t27 = bits(&t11);
				let t28 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t29 = t27;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					i5603100753022c9b(l, lid0, splat(u32::MAX), x0, t28[j]);
				}
			}
			let t30: R<1>;
			let t31 = bits(&t11);
			let t32 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
			let mut t33 = [0u32; 16];
			let mut t34 = t31;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = icfbf9a2ce19e136f(l, lid0, splat(u32::MAX), x0, t32[j]);
				t33[j] = t35;
			}
			t30 = core::mem::transmute::<[u32; 16], R<1>>(t33);
			x7 = t30;
		}
	}
	i1524a186ede64168(l, lid0, live);
}

/// `k0_atom`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaeb9c22dc086bd16(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<1>, x5: R<2>, x6: R<1>, x7: &mut R<1>) -> R<1> {
	let [mut x9, mut x10] = [Z1; 2];
	let mut x8 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x9 = i9eb05621b6a40d21(l, lid0, t0, x0b, x0i, x6, &mut x8, &mut (*x7));
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x9[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(t0[0], t2[0])]);
		{
			res = R([vbslq_u32(t3[0], x9[0], res[0])]);
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		t0 = R([vandq_u32(t0[0], live[0])]);
		if any(&t0) {
			let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			t0 = R([vandq_u32(t0[0], t4[0])]);
		}
		if !any(&t0) { break; }
	}
	if any(&live) {
		let t5 = iota(x0i);
		let t6 = ix_on(live, t5);
		let t7 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t6, 288);
		let t8 = sx64(x3);
		let t9 = sx64(x4);
		let t10 = cat_w(lo(x2), Z1);
		i62d8f00039284d42(l, lid0, live, x1b, x1i, 1u32, t7, t10, t8, t9, x5, x8);
		let t11: R<1>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
			let mut t14 = [0u32; 16];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = icf57b15e9e57f911(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t13[j], 30u32);
				t14[j] = vgetq_lane_u32::<0>(t16[0]);
			}
			t11 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			let t17: R<1> = R([vmulq_u32(t5[0], vdupq_n_u32(288))]);
			let t18: R<1> = R([vmulhiq_u32(t5[0], vdupq_n_u32(288))]);
			let t19 = cat_w(lo(t17), lo(t18));
			let t20 = splat64(x0b as usize as u64) + t19;
			let t21 = cat_w(lo(t20), hi(t20));
			t11 = i407712e04a9c783a(l, lid0, live, t21, x6, 30u32);
		}
		x10 = t11;
		let t22 = splat(4294967295u32);
		let t23: R<1> = R([vceqq_u32(x10[0], t22[0])]);
		let mut t24 = Z1;
		let t25: R<1> = R([vandq_u32(live[0], t23[0])]);
		let t26: R<1> = R([vbicq_u32(live[0], t23[0])]);
		{
			t24 = R([vbslq_u32(t25[0], t22[0], t24[0])]);
		}
		if any(&t26) {
			let t27 = i1087f0cebe2c78ff(l, lid0, t26, x0b, x0i, x1b, x1i, x2, x3, x4, x10, &mut (*x7));
			t24 = R([vbslq_u32(t26[0], t27[0], t24[0])]);
		}
		res = R([vbslq_u32(live[0], t24[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `plan_lines_list_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaec554911fb81a44(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ie8546e0fa30e9f16(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie8546e0fa30e9f16(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `clif_f16_size`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf134c135859aca2(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 31], x2: R<1>) -> R<1> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	x3 = i5cec7ee857b7521b(l, lid0, live, x0, &mut (*x1), x2);
	let t0 = splat(1u32);
	let t1: R<1> = R([vandq_u32(x3[0], t0[0])]);
	let t2 = ne64(cat_w(t1, Z1), splat64(0u64));
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		t3 = R([vbslq_u32(t4[0], t0[0], t3[0])]);
	}
	if any(&t5) {
		let t6 = shr64(x3, 1u64 as u32);
		let t7: R<1> = R([t6[0]]);
		let t8: R<1>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(t7);
			let mut t11 = [0u32; 16];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ic4e8f11043595ce3(l, lid0, splat(u32::MAX), t10[j], 1u32);
				t11[j] = t13;
			}
			t8 = core::mem::transmute::<[u32; 16], R<1>>(t11);
		} else {
			t8 = i1ffe33dbef75b232(l, lid0, t5, t7, t0);
		}
		t3 = R([vbslq_u32(t5[0], t8[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `wv_terms_from`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf5fc2e7cff61c76(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> u32 {
	let mut x2: bool = false;
	let mut x3: bool = false;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x1.wrapping_add(364usize) as *const u32).read_unaligned() == 1u32;
	x3 = 1i32 != 0;
	x4 = 0u32;
	loop {
		if !(x4 < 8u32) { break; }
		let t0: u32;
		if x2 {
			t0 = (x1.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned();
		} else {
			t0 = 0u32;
		}
		if ((((x1.wrapping_add((((384u32).wrapping_add((8u32).wrapping_mul(x4))) as u64) as usize) as *const u32).read_unaligned()).wrapping_add(t0)) < ((x1.wrapping_add(((((384u32).wrapping_add((8u32).wrapping_mul(x4))).wrapping_add(4u32)) as u64) as usize) as *const u32).read_unaligned())) {
			x3 = 0i32 != 0;
		}
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let mut t2: bool = (x1.wrapping_add(352usize) as *const u32).read_unaligned() == 1u32;
	if !t2 {
		t2 = x3;
	}
	let t3: u32;
	if t2 {
		t3 = (x0.wrapping_add(568usize) as *const u32).read_unaligned();
	} else {
		t3 = 0u32;
	}
	res = t3;
	return res;
}

/// `ch_measure`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf63e12a30684410(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x7: bool = false;
	let mut x28: u32 = 0;
	let mut x30: u32 = 0;
	let [mut x3, mut x6, mut x8, mut x9, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x29, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x37, mut x38, mut x39] = [Z1; 29];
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
	let t12 = i2808d25ae45363b9(l, lid0, live, x0, t11);
	let t13 = splat(4294967295u32);
	let t14: R<1> = R([vceqq_u32(t12[0], t13[0])]);
	let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
	{
		live = R([vbicq_u32(live[0], t15[0])]);
	}
	if any(&live) {
		let t16 = splat64(a0 as usize as u64);
		let t17 = splat(a1);
		x4 = i35c2d45e0abb7129(l, lid0, live, t16, t17, t11, t0);
		let t18 = splat(1u32);
		x5 = i35c2d45e0abb7129(l, lid0, live, t16, t17, t11, t18);
		x6 = i1d33a09eb1e0495d(l, lid0, live, x0, x1, x4, x5);
		x7 = 1i32 != 0;
		x8 = t0;
		x9 = t0;
		let t19 = splat64(0i64 as u64);
		x10 = t19;
		x11 = t19;
		x12 = i8f0a5f94d9f4c15f(l, lid0, live, x0, x4, x5, 1i32 != 0, t19, t19);
		let mut t20 = live;
		loop {
			let t21: R<1> = R([vcneq_u32(x12[0], t13[0])]);
			t20 = R([vandq_u32(t20[0], t21[0])]);
			if !any(&t20) { break; }
			let mut t22 = Z1;
			x10 = i7d19448374910ed6(l, lid0, t20, x0, x12);
			x11 = i4482cd6f36c0d1a2(l, lid0, t20, x0, x12);
			x7 = 0i32 != 0;
			x13 = ibecb21b3fae94846(l, lid0, t20, x0, x4, x5, x10, x11);
			let t23 = splat(a2);
			x14 = i35c2d45e0abb7129(l, lid0, t20, t16, t23, x12, t2);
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
				let mut t33 = [0u32; 32];
				let mut t34 = t32;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 27u32);
					let t36: u64 = t35 as u64;
					t33[j] = t36 as u32;
					t33[16 + j] = (t36 >> 32) as u32;
				}
				t31 = core::mem::transmute::<[u32; 32], R<2>>(t33);
			} else {
				let t37 = i33c18fc931fb820f(l, lid0, t20, x1, 27u32);
				t31 = splat64(t37 as u64);
			}
			let t38 = eq64(x14, t31);
			let t39: R<1> = R([vandq_u32(t20[0], t38[0])]);
			if any(&t39) {
				let t40 = splat(5u32);
				let t41 = i35c2d45e0abb7129(l, lid0, t39, t16, t23, x12, t40);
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
					let t49 = core::mem::transmute::<R<2>, [u32; 32]>(t41);
					let t50 = core::mem::transmute::<R<1>, [u32; 16]>(t43);
					let mut t51 = [0u32; 16];
					let mut t52 = t48;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = i5b15aa6af28abf99(l, lid0, splat(u32::MAX), x1, ((t49[16 + j] as u64) << 32 | t49[j] as u64) as i64, t50[j]);
						t51[j] = t53;
					}
					t47 = core::mem::transmute::<[u32; 16], R<1>>(t51);
				} else {
					let t54 = splat64(x1 as usize as u64);
					t47 = ib3b2b71e0eb22857(l, lid0, t39, t54, t41, t43);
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
					let mut t63 = [0u32; 32];
					let mut t64 = t62;
					while t64 != 0 {
						let j = t64.trailing_zeros() as usize;
						t64 &= t64 - 1;
						let t65 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 26u32);
						let t66: u64 = t65 as u64;
						t63[j] = t66 as u32;
						t63[16 + j] = (t66 >> 32) as u32;
					}
					t61 = core::mem::transmute::<[u32; 32], R<2>>(t63);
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
						let mut t73 = [0u32; 32];
						let mut t74 = t72;
						while t74 != 0 {
							let j = t74.trailing_zeros() as usize;
							t74 &= t74 - 1;
							let t75 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 28u32);
							let t76: u64 = t75 as u64;
							t73[j] = t76 as u32;
							t73[16 + j] = (t76 >> 32) as u32;
						}
						t71 = core::mem::transmute::<[u32; 32], R<2>>(t73);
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
					let t82 = i35c2d45e0abb7129(l, lid0, t80, t16, t23, x12, t81);
					let t83: R<1>;
					let t84 = bits(&t80);
					if t84.count_ones() <= 2 {
						let t85 = core::mem::transmute::<R<2>, [u32; 32]>(t82);
						let t86 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
						let mut t87 = [0u32; 16];
						let mut t88 = t84;
						while t88 != 0 {
							let j = t88.trailing_zeros() as usize;
							t88 &= t88 - 1;
							let t89 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t85[16 + j] as u64) << 32 | t85[j] as u64) as i64, t86[j]);
							t87[j] = t89;
						}
						t83 = core::mem::transmute::<[u32; 16], R<1>>(t87);
					} else {
						let t90 = splat64(x1 as usize as u64);
						t83 = i038018cbe473ba35(l, lid0, t80, t90, t82, x13);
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
			let t102 = i8f0a5f94d9f4c15f(l, lid0, t101, x0, x4, x5, x7, x10, x11);
			x12 = R([vbslq_u32(t101[0], t102[0], x12[0])]);
		}
		let t103 = splat64(((-1i32) as i64) as u64);
		let t104 = splat64(((-1i32) as i64) as u64);
		x16 = ibecb21b3fae94846(l, lid0, live, x0, x4, x5, t103, t104);
		let t105 = splat(16u32);
		let t106: R<1> = R([vaddq_u32(x3[0], t105[0])]);
		let t107 = ix_on(live, t106);
		x17 = ld_u32(x1 as *const u8, t107, 1);
		let t108 = splat(20u32);
		let t109: R<1> = R([vaddq_u32(x3[0], t108[0])]);
		let t110 = ix_on(live, t109);
		let t111 = ld_u32(x1 as *const u8, t110, 1);
		let t112 = splat(176u32);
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
		}
		let t124: R<1> = R([vceqq_u32(x9[0], t0[0])]);
		let t125: R<1> = R([vcgtq_u32(x17[0], t0[0])]);
		let t126: R<1> = R([vandq_u32(t124[0], t125[0])]);
		let t127: R<1> = R([vandq_u32(live[0], t126[0])]);
		if any(&t127) {
			let t128 = ib5fd1d9351a2f030(l, lid0, t127, x0, x1, x18, x17, x4, x5, x6);
			x9 = R([vbslq_u32(t127[0], t128[0], x9[0])]);
		}
		let t129: R<1> = R([vcneq_u32(x9[0], t0[0])]);
		let t130: R<1> = R([vandq_u32(live[0], t129[0])]);
		if any(&t130) {
			let t131: R<1> = R([vaddq_u32(x3[0], t8[0])]);
			let t132 = words1(t131);
			stj_u32(t130, x9, |j| (x1 as *mut u8).add(t132[j] as usize * 1));
			live = R([vbicq_u32(live[0], t130[0])]);
		}
		if any(&live) {
			x22 = i23fed747c9010802(l, lid0, live, x0, x1, x4, x5, 0u32, t0, x18, x17, &mut x19, &mut x20, &mut x21);
			let mut t133 = Z1;
			let t134: R<1> = R([vandq_u32(live[0], x6[0])]);
			let t135: R<1> = R([vbicq_u32(live[0], x6[0])]);
			{
				t133 = R([vbslq_u32(t134[0], t0[0], t133[0])]);
			}
			{
				t133 = R([vbslq_u32(t135[0], t18[0], t133[0])]);
			}
			x23 = t133;
			let t136: R<1> = R([vaddq_u32(x22[0], x23[0])]);
			x24 = i3b1cda586e8d6a5b(l, lid0, live, t136, x19, x16);
			let mut t137 = Z1;
			let t138: R<1> = R([vandq_u32(live[0], x6[0])]);
			let t139: R<1> = R([vbicq_u32(live[0], x6[0])]);
			{
				t137 = R([vbslq_u32(t138[0], t18[0], t137[0])]);
			}
			{
				let t140 = splat(2u32);
				let t141: R<1> = R([vaddq_u32(t140[0], x21[0])]);
				t137 = R([vbslq_u32(t139[0], t141[0], t137[0])]);
			}
			x25 = t137;
			x26 = R([vaddq_u32(x22[0], x23[0])]);
			x27 = x20;
			x28 = 0u32;
			let mut t142 = live;
			loop {
				let t143 = splat(x28);
				let t144: R<1> = R([vcltq_u32(t143[0], x17[0])]);
				t142 = R([vandq_u32(t142[0], t144[0])]);
				if !any(&t142) { break; }
				let mut t145 = Z1;
				let t146 = splat(176u32.wrapping_mul(x28));
				x29 = R([vaddq_u32(x18[0], t146[0])]);
				x30 = 1u32;
				loop {
					if !(x30 <= 2u32) { break; }
					let mut t147 = Z1;
					let t148: R<1>;
					if ((x30) == (1u32)) {
						let t149: R<1>;
						let t150 = bits(&t142);
						if t150.count_ones() <= 2 {
							let t151 = core::mem::transmute::<R<1>, [u32; 16]>(x29);
							let mut t152 = [0u32; 16];
							let mut t153 = t150;
							while t153 != 0 {
								let j = t153.trailing_zeros() as usize;
								t153 &= t153 - 1;
								let t154 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t151[j], 32u32);
								t152[j] = t154;
							}
							t149 = core::mem::transmute::<[u32; 16], R<1>>(t152);
						} else {
							let t155 = splat64(x1 as usize as u64);
							t149 = ie9dee7158312ecf0(l, lid0, t142, t155, x29, 32u32);
						}
						t148 = t149;
					} else {
						let t156: R<1>;
						let t157 = bits(&t142);
						if t157.count_ones() <= 2 {
							let t158 = core::mem::transmute::<R<1>, [u32; 16]>(x29);
							let mut t159 = [0u32; 16];
							let mut t160 = t157;
							while t160 != 0 {
								let j = t160.trailing_zeros() as usize;
								t160 &= t160 - 1;
								let t161 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t158[j], 36u32);
								t159[j] = t161;
							}
							t156 = core::mem::transmute::<[u32; 16], R<1>>(t159);
						} else {
							let t162 = splat64(x1 as usize as u64);
							t156 = ie9dee7158312ecf0(l, lid0, t142, t162, x29, 36u32);
						}
						t148 = t156;
					}
					x31 = t148;
					let t163: R<1>;
					if ((x30) == (1u32)) {
						let t164: R<1>;
						let t165 = bits(&t142);
						if t165.count_ones() <= 2 {
							let t166 = core::mem::transmute::<R<1>, [u32; 16]>(x29);
							let mut t167 = [0u32; 16];
							let mut t168 = t165;
							while t168 != 0 {
								let j = t168.trailing_zeros() as usize;
								t168 &= t168 - 1;
								let t169 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t166[j], 16u32);
								t167[j] = t169;
							}
							t164 = core::mem::transmute::<[u32; 16], R<1>>(t167);
						} else {
							let t170 = splat64(x1 as usize as u64);
							t164 = ie9dee7158312ecf0(l, lid0, t142, t170, x29, 16u32);
						}
						let t171: R<1>;
						let t172 = bits(&t142);
						if t172.count_ones() <= 2 {
							let t173 = core::mem::transmute::<R<1>, [u32; 16]>(t164);
							let mut t174 = [0u32; 16];
							let mut t175 = t172;
							while t175 != 0 {
								let j = t175.trailing_zeros() as usize;
								t175 &= t175 - 1;
								let t176 = idcf82539536700f9(l, lid0, splat(u32::MAX), t173[j]);
								t174[j] = t176;
							}
							t171 = core::mem::transmute::<[u32; 16], R<1>>(t174);
						} else {
							t171 = i2b891e2335a1efd6(l, lid0, t142, t164);
						}
						t163 = t171;
					} else {
						let t177: R<1>;
						let t178 = bits(&t142);
						if t178.count_ones() <= 2 {
							let t179 = core::mem::transmute::<R<1>, [u32; 16]>(x29);
							let mut t180 = [0u32; 16];
							let mut t181 = t178;
							while t181 != 0 {
								let j = t181.trailing_zeros() as usize;
								t181 &= t181 - 1;
								let t182 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t179[j], 12u32);
								t180[j] = t182;
							}
							t177 = core::mem::transmute::<[u32; 16], R<1>>(t180);
						} else {
							let t183 = splat64(x1 as usize as u64);
							t177 = ie9dee7158312ecf0(l, lid0, t142, t183, x29, 12u32);
						}
						t163 = R([vaddq_u32(t177[0], t18[0])]);
					}
					x32 = t163;
					let t184: R<1> = R([vceqq_u32(x31[0], t0[0])]);
					let t185: R<1> = R([vandq_u32(t142[0], t184[0])]);
					if any(&t185) {
						t147 = R([vorrq_u32(t147[0], t185[0])]);
					}
					let t186: R<1> = R([vbicq_u32(vandq_u32(t142[0], live[0]), t147[0])]);
					if any(&t186) {
						x36 = i23fed747c9010802(l, lid0, t186, x0, x1, x4, x5, x30, x29, x18, x17, &mut x33, &mut x34, &mut x35);
						let t187: R<1>;
						let t188 = bits(&t186);
						if t188.count_ones() <= 2 {
							let t189 = core::mem::transmute::<R<1>, [u32; 16]>(x36);
							let t190 = core::mem::transmute::<R<1>, [u32; 16]>(x33);
							let t191 = core::mem::transmute::<R<1>, [u32; 16]>(x32);
							let mut t192 = [0u32; 16];
							let mut t193 = t188;
							while t193 != 0 {
								let j = t193.trailing_zeros() as usize;
								t193 &= t193 - 1;
								let t194 = i9e6586e8d9e5d107(l, lid0, splat(u32::MAX), t189[j], t190[j], t191[j]);
								t192[j] = t194;
							}
							t187 = core::mem::transmute::<[u32; 16], R<1>>(t192);
						} else {
							t187 = i3b1cda586e8d6a5b(l, lid0, t186, x36, x33, x32);
						}
						x37 = t187;
						let t195: R<1> = R([vcgtq_u32(x37[0], x24[0])]);
						let t196: R<1> = R([vandq_u32(t186[0], t195[0])]);
						{
							x24 = R([vbslq_u32(t196[0], x37[0], x24[0])]);
						}
						let t197: R<1> = R([vcgtq_u32(x36[0], x26[0])]);
						let t198: R<1> = R([vandq_u32(t186[0], t197[0])]);
						{
							x26 = R([vbslq_u32(t198[0], x36[0], x26[0])]);
						}
						let t199: R<1>;
						let t200 = bits(&t186);
						if t200.count_ones() <= 2 {
							let t201 = core::mem::transmute::<R<1>, [u32; 16]>(x29);
							let mut t202 = [0u32; 16];
							let mut t203 = t200;
							while t203 != 0 {
								let j = t203.trailing_zeros() as usize;
								t203 &= t203 - 1;
								let t204 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t201[j], 4u32);
								t202[j] = t204;
							}
							t199 = core::mem::transmute::<[u32; 16], R<1>>(t202);
						} else {
							let t205 = splat64(x1 as usize as u64);
							t199 = ie9dee7158312ecf0(l, lid0, t186, t205, x29, 4u32);
						}
						x38 = t199;
						let t206: R<1> = R([vmvnq_u32(x6[0])]);
						let t207: R<1> = R([vandq_u32(vdupq_n_u32(if x30 == 2u32 { u32::MAX } else { 0 }), t206[0])]);
						let t208 = splat(3u32);
						let t209: R<1> = R([vceqq_u32(x38[0], t208[0])]);
						let t210: R<1> = R([vceqq_u32(x38[0], t2[0])]);
						let t211: R<1> = R([vorrq_u32(t209[0], t210[0])]);
						let t212: R<1> = R([vandq_u32(t207[0], t211[0])]);
						let t213: R<1> = R([vandq_u32(t186[0], t212[0])]);
						{
							let t214: R<1> = R([vaddq_u32(x36[0], t18[0])]);
							let t215: R<1>;
							let t216 = bits(&t213);
							if t216.count_ones() <= 2 {
								let t217 = core::mem::transmute::<R<1>, [u32; 16]>(x29);
								let mut t218 = [0u32; 16];
								let mut t219 = t216;
								while t219 != 0 {
									let j = t219.trailing_zeros() as usize;
									t219 &= t219 - 1;
									let t220 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t217[j], 12u32);
									t218[j] = t220;
								}
								t215 = core::mem::transmute::<[u32; 16], R<1>>(t218);
							} else {
								let t221 = splat64(x1 as usize as u64);
								t215 = ie9dee7158312ecf0(l, lid0, t213, t221, x29, 12u32);
							}
							let t222: R<1> = R([vaddq_u32(x33[0], t215[0])]);
							let t223: R<1> = R([vaddq_u32(t222[0], t18[0])]);
							let t224: R<1>;
							let t225 = bits(&t213);
							if t225.count_ones() <= 2 {
								let t226 = core::mem::transmute::<R<1>, [u32; 16]>(t214);
								let t227 = core::mem::transmute::<R<1>, [u32; 16]>(t223);
								let t228 = core::mem::transmute::<R<1>, [u32; 16]>(x32);
								let mut t229 = [0u32; 16];
								let mut t230 = t225;
								while t230 != 0 {
									let j = t230.trailing_zeros() as usize;
									t230 &= t230 - 1;
									let t231 = i9e6586e8d9e5d107(l, lid0, splat(u32::MAX), t226[j], t227[j], t228[j]);
									t229[j] = t231;
								}
								t224 = core::mem::transmute::<[u32; 16], R<1>>(t229);
							} else {
								t224 = i3b1cda586e8d6a5b(l, lid0, t213, t214, t223, x32);
							}
							x39 = t224;
							let t232: R<1> = R([vcgtq_u32(x39[0], x24[0])]);
							let t233: R<1> = R([vandq_u32(t213[0], t232[0])]);
							{
								x24 = R([vbslq_u32(t233[0], x39[0], x24[0])]);
							}
							let t234: R<1> = R([vaddq_u32(x36[0], t18[0])]);
							let t235: R<1> = R([vcgtq_u32(t234[0], x26[0])]);
							let t236: R<1> = R([vandq_u32(t213[0], t235[0])]);
							{
								let t237: R<1> = R([vaddq_u32(x36[0], t18[0])]);
								x26 = R([vbslq_u32(t236[0], t237[0], x26[0])]);
							}
						}
						let t238: R<1> = R([vcgtq_u32(x34[0], x27[0])]);
						let t239: R<1> = R([vandq_u32(t186[0], t238[0])]);
						{
							x27 = R([vbslq_u32(t239[0], x34[0], x27[0])]);
						}
						let t240: R<1> = R([vaddq_u32(x25[0], x31[0])]);
						x25 = R([vbslq_u32(t186[0], t240[0], x25[0])]);
					}
					let t241 = x30;
					x30 = x30.wrapping_add(1u32);
				}
				let t242: R<1> = R([vandq_u32(t142[0], live[0])]);
				let t243 = x28;
				x28 = x28.wrapping_add(1u32);
			}
			let t244 = words1(x3);
			stj_u32(live, x24, |j| (x1 as *mut u8).add(t244[j] as usize * 1));
			let t245: R<1> = R([vaddq_u32(x3[0], t2[0])]);
			let t246 = words1(t245);
			stj_u32(live, x25, |j| (x1 as *mut u8).add(t246[j] as usize * 1));
			let t247: R<1> = R([vshlq_u32(x27[0], vdupq_n_s32((16u32 & 31) as i32))]);
			let t248: R<1> = R([vorrq_u32(x26[0], t247[0])]);
			let t249: R<1> = R([vaddq_u32(x3[0], t5[0])]);
			let t250 = words1(t249);
			stj_u32(live, t248, |j| (x1 as *mut u8).add(t250[j] as usize * 1));
		}
	}
}

/// `wn_rebuild`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf6cd94945876a9e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<1>, x5: R<1>, x6: R<1>) -> R<1> {
	let mut x7: u64 = 0;
	let mut x11: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x8, mut x9, mut x10, mut x13] = [Z1; 4];
	let mut x12 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i0d81873318838a68(l, lid0, live, x0, x3, x4);
	let t1 = splat(8u32);
	let t2: R<1> = R([vaddq_u32(x3[0], t1[0])]);
	let t3 = i10464fd7240d0ad5(l, lid0, live, x0, 0u32);
	let t4 = splat(8u32.wrapping_mul(t3));
	let t5: R<1> = R([vaddq_u32(t2[0], t4[0])]);
	let t6 = splat(20u32);
	let t7: R<1> = R([vaddq_u32(t5[0], t6[0])]);
	let t8 = ix_on(live, t7);
	x8 = ld_u32(x0 as *const u8, t8, 1);
	let t9 = Z1;
	x9 = t9;
	x10 = t9;
	x11 = 0u32;
	let mut t10 = live;
	loop {
		let t11 = splat(x11);
		let t12: R<1> = R([vcltq_u32(t11[0], x8[0])]);
		t10 = R([vandq_u32(t10[0], t12[0])]);
		if !any(&t10) { break; }
		let t13 = iota(0u32);
		let t14 = ix_on(t10, t13);
		let t15 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t14, 8);
		let t16 = splat(8u32.wrapping_mul(x11));
		let t17: R<1> = R([vaddq_u32(t15[0], t16[0])]);
		let t18 = ix_on(t10, t17);
		x12 = ld_u64(x0 as *const u8, t18, 1);
		let t19: R<1>;
		let t20 = bits(&t10);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
			let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
			let t24 = core::mem::transmute::<R<2>, [u32; 32]>(x12);
			let mut t25 = [0u32; 16];
			let mut t26 = t20;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = ic7eabcbec12d9eb2(l, lid0, x0, x1, t21[j], t22[j], t23[j], ((t24[16 + j] as u64) << 32 | t24[j] as u64) as i64);
				t25[j] = vgetq_lane_u32::<0>(t27[0]);
			}
			t19 = core::mem::transmute::<[u32; 16], R<1>>(t25);
		} else {
			let t28 = splat64(x0 as usize as u64);
			t19 = i673b64811a02beb8(l, lid0, t10, t28, x1, x2, x5, x6, x12);
		}
		x13 = t19;
		let t29: R<1> = R([vaddq_u32(x13[0], t1[0])]);
		let t30: R<1>;
		let t31 = bits(&t10);
		if t31.count_ones() <= 2 {
			let mut t32 = [0u32; 16];
			let mut t33 = t31;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x0, 0u32);
				t32[j] = t34;
			}
			t30 = core::mem::transmute::<[u32; 16], R<1>>(t32);
		} else {
			let t35 = i10464fd7240d0ad5(l, lid0, t10, x0, 0u32);
			t30 = splat(t35);
		}
		let t36 = splat(1u32);
		let t37: R<1> = R([vaddq_u32(t30[0], t36[0])]);
		let t38: R<1> = R([vmulq_u32(t1[0], t37[0])]);
		let t39: R<1> = R([vaddq_u32(t29[0], t38[0])]);
		let t40 = ix_on(t10, t39);
		let t41 = ld_u32(x0 as *const u8, t40, 1);
		let t42: R<1> = R([vcgtq_u32(t41[0], t9[0])]);
		let t43: R<1> = R([vandq_u32(t10[0], t42[0])]);
		if any(&t43) {
			let t44 = ix_on(t43, t13);
			let t45 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t44, 8);
			let t46 = x9;
			x9 = R([vsubq_u32(x9[0], t43[0])]);
			let t47: R<1> = R([vmulq_u32(t1[0], t46[0])]);
			let t48: R<1> = R([vaddq_u32(t45[0], t47[0])]);
			let t49 = words1(t48);
			stj_u64(t43, x12, |j| (x0 as *mut u8).add(t49[j] as usize * 1));
		}
		let t50: R<1> = R([vbicq_u32(t10[0], t42[0])]);
		{
			iaa9e96f521ce21b4(l, lid0, t50, x0, x13);
		}
		let t51: R<1> = R([vandq_u32(t10[0], live[0])]);
		let t52 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	x14 = 0u32;
	let mut t53 = live;
	loop {
		let t54 = splat(x14);
		let t55: R<1> = R([vcltq_u32(t54[0], x9[0])]);
		t53 = R([vandq_u32(t53[0], t55[0])]);
		if !any(&t53) { break; }
		let t56 = iota(0u32);
		let t57 = ix_on(t53, t56);
		let t58 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t57, 8);
		let t59 = splat(8u32.wrapping_mul(x14));
		let t60: R<1> = R([vaddq_u32(t58[0], t59[0])]);
		let t61 = ix_on(t53, t60);
		let t62 = ld_u64(x0 as *const u8, t61, 1);
		let t63: R<1>;
		let t64 = bits(&t53);
		if t64.count_ones() <= 2 {
			let t65 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
			let t66 = core::mem::transmute::<R<2>, [u32; 32]>(t62);
			let mut t67 = [0u32; 16];
			let mut t68 = t64;
			while t68 != 0 {
				let j = t68.trailing_zeros() as usize;
				t68 &= t68 - 1;
				let t69: *const u8 = ((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8));
				let t70 = if61dbf92631dc002(l, lid0, splat(u32::MAX), x0, t69, t65[j], ((t66[16 + j] as u64) << 32 | t66[j] as u64) as i64);
				t67[j] = t70;
			}
			t63 = core::mem::transmute::<[u32; 16], R<1>>(t67);
		} else {
			t63 = i62dba7958b5f03f5(l, lid0, t53, x0, t0.as_ptr() as *const u8, 0u32, x10, t62);
		}
		x10 = R([vbslq_u32(t53[0], t63[0], x10[0])]);
		let t71: R<1> = R([vandq_u32(t53[0], live[0])]);
		let t72 = x14;
		x14 = x14.wrapping_add(1u32);
	}
	let t73: R<1> = R([vaddq_u32(x3[0], t1[0])]);
	let t74 = i10464fd7240d0ad5(l, lid0, live, x0, 0u32);
	let t75 = splat(8u32.wrapping_mul(t74));
	let t76: R<1> = R([vaddq_u32(t73[0], t75[0])]);
	let t77: R<1> = R([vaddq_u32(t76[0], t6[0])]);
	let t78 = words1(t77);
	stj_u32(live, x10, |j| (x0 as *mut u8).add(t78[j] as usize * 1));
	res = x10;
	return res;
}

/// `consolidate_rowsout_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf785c79c3dd2efb(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ie4ffb1111e92134f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie4ffb1111e92134f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `clif_rel_key_mix`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf83e601bf64e9f9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u64, x3: u64) -> u64 {
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut x7: u64 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x4 = 0u32;
	x5 = 0u64;
	x6 = 0u64;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = x5 ^ x6;
	x8 = x7.wrapping_mul(11400714819323198485u64);
	x9 = x8.wrapping_shr(29u64 as u32);
	x10 = x8 ^ x9;
	res = x10;
	return res;
}

/// `n_out`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafa774092d0910a3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(0u64);
	res = lda_u32(t3, live);
	return res;
}

/// `member_serves`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib057a6b042aa3e15(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: u32) -> bool {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	if ((x2) == (0u32)) {
		res = 0i32 != 0;
		return res;
	}
	let t0: i32;
	if a0 {
		t0 = ((a1.wrapping_add((648u32.wrapping_add(8u32.wrapping_mul((x1 as u32) & 15u32)) as u64) as usize) as *const u64).read_unaligned() != 0u64) as i32;
	} else {
		let t1 = i1b7af77037dc3ee4(l, lid0, live, x0, x1, x2);
		t0 = t1 as i32;
	}
	res = t0 != 0;
	return res;
}

/// `delta_key_next_at`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib078bf246a262a09(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<1> = R([x1[0]]);
	let t1 = splat64((1u64 as usize as *const u8) as usize as u64) + cat_w(t0, Z1);
	let t2 = cat_w(lo(t1), hi(t1));
	let t3 = splat64(4u64) * t2;
	let t4 = x0 + t3;
	res = ie4051d8ded6a0e11(l, lid0, live, t4);
	return res;
}

/// `named_row`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib08b506fb3e60aac(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: R<1>, x3b: *const u8, x3i: u32) -> R<1> {
    let a0: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
    let a3: u64 = (x1 as *const u64).read_unaligned();
    let a4: u64 = (x1.wrapping_add(8usize) as *const u64).read_unaligned();
	let mut x4 = [0u8; 12];
	let mut x7: [R<2>; 4] = [Z2; 4];
	let mut x9: [R<1>; 3] = [Z1; 3];
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x5 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if any(&live) { core::ptr::write_bytes((x4.as_mut_ptr() as *const u8) as *mut u8, 0, 12); }
	((x4.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(a0);
	((x4.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(a1);
	((x4.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(a2);
	x5 = Z1;
	x6 = 0u32;
	loop {
		if !(x6 < 3u32) { break; }
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t0: u32 = ((x4.as_mut_ptr() as *const u8).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x8);
			let t1 = splat64(arg0 as usize as u64);
			let t2 = splat(a3 as u32);
			let t3 = splat(t0);
			let t4 = i35c2d45e0abb7129(l, lid0, live, t1, t2, x2, t3);
			let t5 = (x8 as u64).wrapping_mul(8u64) as usize / 8;
			x7[t5] = R(core::array::from_fn(|r| vbslq_u32(live[0], t4[r], x7[t5][r])));
			let t6 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t7 = splat64(arg0 as usize as u64);
		let t8 = splat(a4 as u32);
		let t9 = i549e82c984274429(l, lid0, live, t7, t8, &mut x7, &mut x9);
		let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
		{
			let t11 = splat(1u32.wrapping_shl(x6 as u32));
			let t12: R<1> = R([vorrq_u32(x5[0], t11[0])]);
			x5 = R([vbslq_u32(t10[0], t12[0], x5[0])]);
			let t13 = iota(x3i);
			let t14 = words1(t13);
			stj_u32(t10, x9[0], |j| (x3b.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t14[j] as usize * 12));
		}
		let t15 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `ch_head_at`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib0e24b87f2ca8428(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = x1.wrapping_add(48u32);
	x3 = 0u32;
	x4 = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	loop {
		if !(x3 < x4) { break; }
		x2 = x2.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x2.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
		let t0 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = x2;
	return res;
}

/// `wave_join_scan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1b65030ea962431(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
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
	let mut x23: *const u8 = core::ptr::null();
	let mut x24: *const u8 = core::ptr::null();
	let mut x25: *const u8 = core::ptr::null();
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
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
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i6c8e98bfafafbb28(l, lid0, live, x12);
		x14 = 0u32;
		x15 = 0u32;
		x16 = 0u32;
		x17 = i0062eac0917f9572(l, lid0, live, x11);
		x18 = (arg2 as *const u32).read_unaligned();
		x19 = 0u32;
		't11: loop {
			if !(x19 < x13) { break; }
			't12: {
				let t13 = ida1ddee9d697f8f3(l, lid0, live, x12, x19, 3u32);
				x20 = (x12.wrapping_add((t13 as u64) as usize) as *const u32).read_unaligned();
				if (((x20).wrapping_shr((28u32) as u32)) != (2u32)) {
					break 't12;
				}
				let t14 = i6f91336f2336839a(l, lid0, live, x11, x12, x19, x18);
				if t14 {
					x15 = x15.wrapping_add(x20 & 268435455u32);
				} else {
					x14 = x14.wrapping_add(x20 & 268435455u32);
					let t15 = x16;
					x16 = x16.wrapping_add(1u32);
				}
			}
			let t16 = x19;
			x19 = x19.wrapping_add(1u32);
		}
		let t17: u32;
		if (((arg2.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
			t17 = 0u32;
		} else {
			let t18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t17 = i6c8e98bfafafbb28(l, lid0, live, t18);
		}
		x21 = t17;
		let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x22 = i6c8e98bfafafbb28(l, lid0, live, t19);
		let t20: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x21.wrapping_add(x14))) as u64;
		let t21 = i13d2d51d43a9d28e(l, lid0, live, arg5, 4u32, t20);
		if !(t21) {
			return;
		}
		let t22: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x22.wrapping_add(x15))) as u64;
		let t23 = i13d2d51d43a9d28e(l, lid0, live, arg5, 7u32, t22);
		if !(t23) {
			return;
		}
		let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i4de660a89ca89e3f(l, lid0, live, x11, x12, t24, x13, x18, 2u32);
		x23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x26 = x21;
		x27 = x22;
		x28 = 0u32;
		't25: loop {
			if !(x28 < x13) { break; }
			't26: {
				let t27 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
				x29 = (x12.wrapping_add((t27 as u64) as usize) as *const u32).read_unaligned();
				if (((x29).wrapping_shr((28u32) as u32)) != (2u32)) {
					break 't26;
				}
				let t28 = i6f91336f2336839a(l, lid0, live, x11, x12, x28, x18);
				if t28 {
					let t29 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t29 as u64) as usize) as *mut u32).write_unaligned(536870912u32 | x27);
					x27 = x27.wrapping_add(x29 & 268435455u32);
				} else {
					let t30 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t30 as u64) as usize) as *mut u32).write_unaligned(536870912u32 | x26);
					x26 = x26.wrapping_add(x29 & 268435455u32);
				}
			}
			let t31 = x28;
			x28 = x28.wrapping_add(1u32);
		}
		(x23.wrapping_add(320usize) as *mut u32).write_unaligned(x26);
		(x23.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		(x24.wrapping_add(320usize) as *mut u32).write_unaligned(x27);
		(x24.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		let mut t32: bool = 2u32 == 1u32;
		if !t32 {
			t32 = 2u32 == 2u32;
		}
		let mut t33: bool = t32;
		if !t33 {
			t33 = 2u32 == 3u32;
		}
		if t33 {
			(x25.wrapping_add(336usize) as *mut u64).write_unaligned((x25.wrapping_add(336usize) as *const u64).read_unaligned().wrapping_add(x16 as u64));
		}
	}
}

/// `member_kills_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1c631c7e82f2595(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if a0 {
		t0 = a1.wrapping_sub(a2);
	} else {
		let t1 = i33913ec16f0e851f(l, lid0, live, a3);
		let t2 = ie713fe6cb41d6eb5(l, lid0, live, a3);
		t0 = t1.wrapping_sub(t2);
	}
	res = t0;
	return res;
}

/// `k0_is_statement`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1ce43698157b5a4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1);
	let t1 = Z1;
	let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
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
				let t9 = ifdd5201f30056a9e(l, lid0, splat(u32::MAX), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1.wrapping_add(j as u32));
				t7[j] = vgetq_lane_u32::<0>(t9[0]);
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
		} else {
			let t10 = splat64((x0.wrapping_add(8usize) as *const *const u8).read_unaligned() as usize as u64);
			let t11 = splat64(x0.wrapping_add(40usize) as usize as u64);
			t5 = i110fa4169e3edb82(l, lid0, t3, t10, t11, t0);
		}
		let t12: R<1> = R([vceqq_u32(t5[0], t1[0])]);
		t4 = R([vbslq_u32(t3[0], t12[0], t4[0])]);
	}
	let t13: R<1> = R([vandq_u32(live[0], t4[0])]);
	let mut t14: R<1> = t4;
	if any(&t13) {
		let t15: R<1>;
		let t16 = bits(&t13);
		if t16.count_ones() <= 2 {
			let mut t17 = [0u32; 16];
			let mut t18 = t16;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i37b98ec467f6fefb(l, lid0, splat(u32::MAX), x0, x1.wrapping_add(j as u32));
				t17[j] = vgetq_lane_u32::<0>(t19[0]);
			}
			t15 = core::mem::transmute::<[u32; 16], R<1>>(t17);
		} else {
			let t20 = splat64(x0 as usize as u64);
			t15 = i51349644ca46459e(l, lid0, t13, t20, t0);
		}
		t14 = R([vbslq_u32(t13[0], t15[0], t14[0])]);
	}
	res = t14;
	return res;
}

/// `chains_scan_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1e659193659b360(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `delta_sort_to`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1f0ea6a60d20ef6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>, x3: R<1>) -> R<1> {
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
		t4 = R([vbslq_u32(t5[0], x2[0], t4[0])]);
	}
	{
		t4 = R([vbslq_u32(t6[0], x3[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib237630f2c2650c3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = if5c15a5f41bac35a(l, lid0, live, x0, x1, x2);
	let t1 = i64c15a4f7fd4d551(l, lid0, live, x0, x1, x2);
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `wave_join_scan_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib23c8af41955c588(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `runs_set`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib268247b768f5e80(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<2>) {
	let mut x4 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t2 = splat(472u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	x4 = lda_u64(t5, live);
	let t6 = splat(376u32);
	let t7: R<1> = R([vaddq_u32(t6[0], x2[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = x0 + cat_w(t8, Z1);
	let t10 = lda_u8(t9, live);
	let t11 = Z1;
	let t12: R<1> = R([vcneq_u32(t10[0], t11[0])]);
	let t13: R<1> = R([vandq_u32(t12[0], live[0])]);
	if any(&t13) {
		let t14: R<1> = R([vmulq_u32(t0[0], x1[0])]);
		let t15: R<1> = R([t14[0]]);
		let t16 = x4 + cat_w(t15, Z1);
		let t17 = x0 + t16;
		sta_u64(t17, live, x3);
	} else {
		let t18: R<1> = R([x3[0]]);
		let t19 = splat(4u32);
		let t20: R<1> = R([vmulq_u32(t19[0], x1[0])]);
		let t21: R<1> = R([t20[0]]);
		let t22 = x4 + cat_w(t21, Z1);
		let t23 = x0 + t22;
		sta_u32(t23, live, t18);
	}
}

/// `sw_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib27b4457c0149f1e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>) -> [[u8; 104]; 16] {
	let mut x3 = [[0u8; 104]; 16];
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x4_0, mut x4_8, mut x4_12] = [Z1; 8];
	let mut live = k;
	let mut res: [[u8; 104]; 16] = [[0u8; 104]; 16];
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	let t1 = iota(0u32);
	let t2 = words1(t1);
	stj_u64(live, t0, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 104));
	let t3 = i73380b2fb1bbd127(l, lid0, live, x1b, x1i);
	let t4 = ix_on(live, t1);
	x4_0 = ld_u32((t3.as_ptr() as *const u8) as *const u8, t4, 216);
	let t5 = ix_on(live, t1);
	x4_8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(8) as *const u8, t5, 216);
	let t6 = ix_on(live, t1);
	x4_12 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(12) as *const u8, t6, 216);
	let t7 = iota(x1i);
	let t8 = ix_on(live, t7);
	x5 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t8, 48);
	let t9: R<1> = R([vaddq_u32(x4_0[0], x4_8[0])]);
	x6 = R([vmulq_u32(t9[0], x2[0])]);
	let t10 = i90a502af94061c4f(l, lid0, live, 320u32);
	x7 = splat(t10.wrapping_add(4194304u32));
	let t11 = splat(64u32);
	let t12: R<1> = R([vaddq_u32(x5[0], t11[0])]);
	let t13 = splat(1u32);
	let t14: R<1> = R([vsubq_u32(t12[0], t13[0])]);
	x8 = R([vshlq_u32(t14[0], vdupq_n_s32(-6))]);
	let t15 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t15[j] as usize * 104));
	let t16 = splat(8u32);
	let t17: R<1> = R([vmulq_u32(t16[0], x5[0])]);
	let t18: R<1> = R([vaddq_u32(x7[0], t17[0])]);
	x7 = icf62698554079511(l, lid0, live, t18);
	let t19 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *mut u8).add(t19[j] as usize * 104));
	let t20: R<1> = R([vaddq_u32(x8[0], t13[0])]);
	let t21: R<1> = R([vmulq_u32(t16[0], t20[0])]);
	let t22: R<1> = R([vaddq_u32(x7[0], t21[0])]);
	x7 = icf62698554079511(l, lid0, live, t22);
	let t23 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t23[j] as usize * 104));
	let t24 = i395bdb0745a0efda(l, lid0, live, x5);
	let t25 = splat(16u32);
	let t26: R<1> = R([vmulq_u32(t25[0], t24[0])]);
	let t27: R<1> = R([vaddq_u32(x7[0], t26[0])]);
	x7 = icf62698554079511(l, lid0, live, t27);
	let t28 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(20u64 as usize) as *mut u8).add(t28[j] as usize * 104));
	let t29: R<1> = R([vmulq_u32(t16[0], x6[0])]);
	let t30: R<1> = R([vaddq_u32(x7[0], t29[0])]);
	x7 = icf62698554079511(l, lid0, live, t30);
	let t31 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t31[j] as usize * 104));
	let t32 = splat(4u32);
	let t33: R<1> = R([vmulq_u32(t32[0], x6[0])]);
	let t34: R<1> = R([vaddq_u32(x7[0], t33[0])]);
	x7 = icf62698554079511(l, lid0, live, t34);
	let t35 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *mut u8).add(t35[j] as usize * 104));
	let t36: R<1> = R([vmulq_u32(t32[0], x6[0])]);
	let t37: R<1> = R([vaddq_u32(x7[0], t36[0])]);
	x7 = icf62698554079511(l, lid0, live, t37);
	let t38 = words1(t1);
	stj_u32(live, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t38[j] as usize * 104));
	let t39 = i54ce8d1602b191d5(l, lid0, live, x1b, x1i);
	let t40 = words1(t1);
	stj_u32(live, t39, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(68u64 as usize) as *mut u8).add(t40[j] as usize * 104));
	let t41 = ix_on(live, t7);
	let t42 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t41, 48);
	let t43 = t42 + splat64(12u64);
	let t44 = lda_u32(t43, live);
	let t45 = words1(t1);
	stj_u32(live, t44, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t45[j] as usize * 104));
	let t46 = words1(t1);
	stj_u32(live, x4_12, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(76u64 as usize) as *mut u8).add(t46[j] as usize * 104));
	let t47 = words1(t1);
	stj_u32(live, x4_8, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *mut u8).add(t47[j] as usize * 104));
	let t48 = words1(t1);
	stj_u32(live, x4_0, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(84u64 as usize) as *mut u8).add(t48[j] as usize * 104));
	let t49 = splat(128u32);
	let t50: R<1> = R([vaddq_u32(x2[0], t49[0])]);
	let t51: R<1> = R([vsubq_u32(t50[0], t13[0])]);
	let t52: R<1> = R([vshlq_u32(t51[0], vdupq_n_s32(-7))]);
	let t53 = words1(t1);
	stj_u32(live, t52, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(88u64 as usize) as *mut u8).add(t53[j] as usize * 104));
	let t54: R<1> = R([vaddq_u32(x2[0], t49[0])]);
	let t55: R<1> = R([vshlq_u32(t54[0], vdupq_n_s32(-7))]);
	let t56 = words1(t1);
	stj_u32(live, t55, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *mut u8).add(t56[j] as usize * 104));
	let t57 = ix_on(live, t1);
	let t58 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8, t57, 104);
	let t59 = splat(2u32);
	let t60: R<1> = R([vceqq_u32(t58[0], t59[0])]);
	let mut t61 = Z1;
	let t62: R<1> = R([vandq_u32(live[0], t60[0])]);
	let t63: R<1> = R([vbicq_u32(live[0], t60[0])]);
	{
		let t64 = splat(4096u32);
		let t65: R<1> = R([vaddq_u32(x2[0], t64[0])]);
		let t66: R<1> = R([vsubq_u32(t65[0], t13[0])]);
		let t67: R<1> = R([vshlq_u32(t66[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
		t61 = R([vbslq_u32(t62[0], t67[0], t61[0])]);
	}
	{
		t61 = R([vbslq_u32(t63[0], t13[0], t61[0])]);
	}
	let t68 = words1(t1);
	stj_u32(live, t61, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t68[j] as usize * 104));
	let t69 = ix_on(live, t1);
	let t70 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8, t69, 104);
	let t71 = Z1;
	let t72: R<1> = R([vceqq_u32(t70[0], t71[0])]);
	let mut t73 = Z1;
	let t74: R<1> = R([vandq_u32(live[0], t72[0])]);
	let t75: R<1> = R([vbicq_u32(live[0], t72[0])]);
	{
		t73 = R([vbslq_u32(t74[0], t71[0], t73[0])]);
	}
	if any(&t75) {
		let t76 = ix_on(t75, t1);
		let t77 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(68u64 as usize) as *const u8, t76, 104);
		let t78 = ix_on(t75, t1);
		let t79 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t78, 104);
		let t80: R<1> = R([vmulq_u32(t59[0], t79[0])]);
		let t81: R<1> = R([vaddq_u32(t77[0], t80[0])]);
		t73 = R([vbslq_u32(t75[0], t81[0], t73[0])]);
	}
	let t82 = words1(t1);
	stj_u32(live, t73, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t82[j] as usize * 104));
	let t83 = ix_on(live, t1);
	let t84 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *const u8, t83, 104);
	let t85: R<1> = R([vceqq_u32(t84[0], t59[0])]);
	let mut t86 = Z1;
	let t87: R<1> = R([vandq_u32(live[0], t85[0])]);
	let t88: R<1> = R([vbicq_u32(live[0], t85[0])]);
	if any(&t87) {
		let t89 = ix_on(t87, t1);
		let t90 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(68u64 as usize) as *const u8, t89, 104);
		let t91: R<1> = R([vmulq_u32(t59[0], t90[0])]);
		let t92 = ix_on(t87, t1);
		let t93 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *const u8, t92, 104);
		let t94: R<1> = R([vmulq_u32(t91[0], t93[0])]);
		t86 = R([vbslq_u32(t87[0], t94[0], t86[0])]);
	}
	if any(&t88) {
		let t95 = ix_on(t88, t1);
		let t96 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(68u64 as usize) as *const u8, t95, 104);
		let t97: R<1> = R([vmulq_u32(t32[0], t96[0])]);
		let t98 = ix_on(t88, t1);
		let t99 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(76u64 as usize) as *const u8, t98, 104);
		let t100 = splat(6u32);
		let t101: R<1> = R([vmulq_u32(t100[0], t99[0])]);
		let t102: R<1> = R([vaddq_u32(t97[0], t101[0])]);
		t86 = R([vbslq_u32(t88[0], t102[0], t86[0])]);
	}
	x9 = t86;
	let t103 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as *mut u8).add(t103[j] as usize * 104));
	let t104 = ix_on(live, t1);
	let t105 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t104, 104);
	let t106 = splat(384u32);
	let t107: R<1> = R([vmulq_u32(t106[0], t105[0])]);
	let t108 = ix_on(live, t1);
	let t109 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(88u64 as usize) as *const u8, t108, 104);
	let t110: R<1> = R([vmulq_u32(t107[0], t109[0])]);
	let t111: R<1> = R([vaddq_u32(x7[0], t110[0])]);
	x7 = icf62698554079511(l, lid0, live, t111);
	let t112 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t112[j] as usize * 104));
	let t113 = ix_on(live, t1);
	let t114 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t113, 104);
	let t115 = splat(768u32);
	let t116: R<1> = R([vmulq_u32(t115[0], t114[0])]);
	let t117 = ix_on(live, t1);
	let t118 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *const u8, t117, 104);
	let t119: R<1> = R([vmulq_u32(t116[0], t118[0])]);
	let t120: R<1> = R([vaddq_u32(x7[0], t119[0])]);
	x7 = icf62698554079511(l, lid0, live, t120);
	let t121 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t121[j] as usize * 104));
	let t122 = ix_on(live, t1);
	let t123 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(76u64 as usize) as *const u8, t122, 104);
	let t124: R<1> = R([vmulq_u32(t49[0], t123[0])]);
	let t125 = ix_on(live, t1);
	let t126 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t125, 104);
	let t127: R<1> = R([vmulq_u32(t124[0], t126[0])]);
	let t128: R<1> = R([vaddq_u32(x7[0], t127[0])]);
	x7 = icf62698554079511(l, lid0, live, t128);
	let t129 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t129[j] as usize * 104));
	let t130 = ix_on(live, t1);
	let t131 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(76u64 as usize) as *const u8, t130, 104);
	let t132 = splat(256u32);
	let t133: R<1> = R([vmulq_u32(t132[0], t131[0])]);
	let t134: R<1> = R([vaddq_u32(x7[0], t133[0])]);
	x7 = icf62698554079511(l, lid0, live, t134);
	let t135 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t135[j] as usize * 104));
	let t136 = ix_on(live, t1);
	let t137 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t136, 104);
	let t138: R<1> = R([vmulq_u32(t32[0], t137[0])]);
	let t139: R<1> = R([vaddq_u32(x2[0], t13[0])]);
	let t140: R<1> = R([vmulq_u32(t138[0], t139[0])]);
	let t141: R<1> = R([vaddq_u32(x7[0], t140[0])]);
	x7 = icf62698554079511(l, lid0, live, t141);
	let t142 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t142[j] as usize * 104));
	let t143 = ix_on(live, t1);
	let t144 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8, t143, 104);
	let t145: R<1> = R([vmulq_u32(t16[0], t144[0])]);
	let t146: R<1> = R([vmulq_u32(t145[0], x2[0])]);
	let t147: R<1> = R([vaddq_u32(x7[0], t146[0])]);
	x7 = icf62698554079511(l, lid0, live, t147);
	let t148 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t148[j] as usize * 104));
	let t149: R<1> = R([vaddq_u32(x7[0], t11[0])]);
	let t150 = splat(32u32);
	let t151: R<1> = R([vmulq_u32(t150[0], x9[0])]);
	let t152: R<1> = R([vaddq_u32(t149[0], t151[0])]);
	x7 = icf62698554079511(l, lid0, live, t152);
	let t153 = words1(t1);
	stj_u32(live, x7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t153[j] as usize * 104));
	for j in 0..16 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104)) as *const [u8; 104]).read_unaligned(); } }
	return res;
}

